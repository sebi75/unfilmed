//! Shapes for the workshop.
use crate::mesh::{Mesh, Vertex};
use glam::{Quat, Vec3, vec3};
use std::f32::consts::{PI, TAU};

pub fn tri(m: &mut Mesh, p: [Vec3; 3], n: [Vec3; 3], c: Vec3, mat: u8) {
    let b = m.verts.len() as u32;
    for i in 0..3 { m.verts.push(Vertex::plain(p[i], n[i], c, mat)); }
    m.idx.extend([b, b + 1, b + 2]);
}

pub fn quad(m: &mut Mesh, p: [Vec3; 4], n: Vec3, c: Vec3, mat: u8) {
    let b = m.verts.len() as u32;
    for (p, uv) in p.into_iter().zip([[0.,0.],[1.,0.],[1.,1.],[0.,1.]]) {
        m.verts.push(Vertex::new(p,n,c,mat,uv[0],uv[1],0.));
    }
    m.idx.extend([b,b+1,b+2,b,b+2,b+3]);
}

/// Rounded solid, with physically distinct rolled bevel and planar faces.
pub fn slab(m: &mut Mesh, p: Vec3, size: Vec3, radius: f32, bevel: f32, c: Vec3, mat: u8) {
    let radius = radius.min(size.x.min(size.z)*0.49).max(0.0001);
    let bevel = bevel.min(size.y*0.48).min(radius*0.8);
    let mut rings = [[Vec3::ZERO; 40]; 4];
    let mut norms = [[Vec3::ZERO; 40]; 4];
    for r in 0..4 {
        let y = [-size.y*0.5, -size.y*0.5+bevel, size.y*0.5-bevel, size.y*0.5][r];
        let inset = if r==0 || r==3 {bevel} else {0.};
        for corner in 0..4 {
            let sx = if corner==0 || corner==3 {1.} else {-1.};
            let sz = if corner<2 {1.} else {-1.};
            for j in 0..10 {
                let a = (corner as f32+j as f32/9.)*PI*0.5;
                let radial = vec3(a.cos(),0.,a.sin());
                let k = corner*10+j;
                rings[r][k] = p+vec3(sx*(size.x*0.5-radius),y,sz*(size.z*0.5-radius))+radial*(radius-inset);
                norms[r][k] = match r {0 => -Vec3::Y, 3 => Vec3::Y, _ => radial};
            }
        }
    }
    for r in 0..3 { for j in 0..40 {
        let k=(j+1)%40;
        tri(m,[rings[r][j],rings[r][k],rings[r+1][k]],
            [norms[r][j],norms[r][k],norms[r+1][k]],c,mat);
        tri(m,[rings[r][j],rings[r+1][k],rings[r+1][j]],
            [norms[r][j],norms[r+1][k],norms[r+1][j]],c,mat);
    }}
    for (r,sign) in [(0,-1.),(3,1.)] { for j in 0..40 {
        tri(m,[p+Vec3::Y*size.y*0.5*sign,rings[r][j],rings[r][(j+1)%40]],
            [Vec3::Y*sign;3],c,mat);
    }}
}

pub fn tube(m: &mut Mesh, a: Vec3, b: Vec3, radius: f32, c: Vec3, mat: u8, sides: usize) {
    let axis=(b-a).normalize_or_zero();
    let tangent=axis.cross(if axis.y.abs()>0.9 {Vec3::X} else {Vec3::Y}).normalize_or_zero();
    let bitangent=axis.cross(tangent);
    for i in 0..sides {
        let u=i as f32/sides as f32*TAU;
        let v=(i+1) as f32/sides as f32*TAU;
        let n0=tangent*u.cos()+bitangent*u.sin();
        let n1=tangent*v.cos()+bitangent*v.sin();
        tri(m,[a+n0*radius,a+n1*radius,b+n1*radius],[n0,n1,n1],c,mat);
        tri(m,[a+n0*radius,b+n1*radius,b+n0*radius],[n0,n1,n0],c,mat);
        tri(m,[a,a+n1*radius,a+n0*radius],[-axis;3],c,mat);
        tri(m,[b,b+n0*radius,b+n1*radius],[axis;3],c,mat);
    }
}

pub fn ellipsoid(m:&mut Mesh, p:Vec3, r:Vec3, c:Vec3, mat:u8, sides:usize) {
    let bands=sides/2;
    for j in 0..bands { for i in 0..sides {
        let point=|x:usize,y:usize| {
            let a=x as f32/sides as f32*TAU;
            let b=y as f32/bands as f32*PI;
            let unit=vec3(b.sin()*a.cos(),b.cos(),b.sin()*a.sin());
            (p+r*unit,(unit/r).normalize())
        };
        let a=point(i,j); let b=point(i+1,j); let d=point(i,j+1); let e=point(i+1,j+1);
        tri(m,[a.0,b.0,e.0],[a.1,b.1,e.1],c,mat);
        tri(m,[a.0,e.0,d.0],[a.1,e.1,d.1],c,mat);
    }}
}

pub fn transform(m:&mut Mesh, start:usize, pivot:Vec3, rotation:Quat, offset:Vec3) {
    for vertex in &mut m.verts[start..] {
        vertex.p=(pivot+rotation*(Vec3::from_array(vertex.p)-pivot)+offset).to_array();
        vertex.set_normal((rotation*vertex.norm()).normalize_or_zero());
    }
}

pub fn screw(m:&mut Mesh,p:Vec3,r:f32) {
    tube(m,p,p+Vec3::Y*0.008,r,vec3(0.34,0.38,0.42),2,16);
    for angle in [0.,PI*0.5] {
        let d=vec3(angle.cos(),0.,angle.sin())*r*0.62;
        tube(m,p-d+Vec3::Y*0.009,p+d+Vec3::Y*0.009,r*0.11,vec3(0.006,0.009,0.012),3,4);
    }
}

/// One continuous hollow perimeter. No pair of bevelled half-boxes on the front.
pub fn rim(m:&mut Mesh,p:Vec3,size:Vec3,r:f32,wall:f32,c:Vec3,mat:u8) {
    let point=|i:usize,inner:bool,top:bool| {
        let corner=(i%40)/10;let step=(i%40)%10;
        let angle=(corner as f32+step as f32/9.)*PI*0.5;
        let radial=vec3(angle.cos(),0.,angle.sin());
        let sx=if corner==0 || corner==3 {1.} else {-1.};
        let sz=if corner<2 {1.} else {-1.};
        let center=p+vec3(sx*(size.x*0.5-r),if top {size.y*0.5} else {-size.y*0.5},sz*(size.z*0.5-r));
        (center+radial*(r-if inner {wall} else {0.}),radial)
    };
    for i in 0..40 {
        let a=point(i,false,false);let b=point(i+1,false,false);
        let c0=point(i+1,false,true);let d=point(i,false,true);
        tri(m,[a.0,b.0,c0.0],[a.1,b.1,c0.1],c,mat);
        tri(m,[a.0,c0.0,d.0],[a.1,c0.1,d.1],c,mat);
        let ai=point(i,true,false);let bi=point(i+1,true,false);
        let ci=point(i+1,true,true);let di=point(i,true,true);
        tri(m,[ai.0,ci.0,bi.0],[-ai.1,-ci.1,-bi.1],c,mat);
        tri(m,[ai.0,di.0,ci.0],[-ai.1,-di.1,-ci.1],c,mat);
        quad(m,[d.0,c0.0,ci.0,di.0],Vec3::Y,c,mat);
        quad(m,[a.0,ai.0,bi.0,b.0],-Vec3::Y,c,mat);
    }
}
