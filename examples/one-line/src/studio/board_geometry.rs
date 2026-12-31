//! Shapes shared with the circuit scene.
use crate::mesh::{Mesh, Vertex};
use glam::{vec3, Vec3};
use std::f32::consts::{PI, TAU};

pub fn vertex(m:&mut Mesh,p:Vec3,n:Vec3,c:Vec3,mat:u8,u:f32,v:f32) {
    m.push(Vertex::new(p,n.normalize_or_zero(),c,mat,u.clamp(0.,1.),v.clamp(0.,1.),0.));
}

pub fn face(m:&mut Mesh,p:[Vec3;4],n:Vec3,c:Vec3,mat:u8) {
    let b=m.base();
    for (i,q) in p.into_iter().enumerate() {
        vertex(m,q,n,c,mat,if i==1 || i==2 {1.} else {0.},if i>1 {1.} else {0.});
    }
    m.quad(b,b+1,b+2,b+3);
}

/// Four octagonal rings make bevels real at macro distance, including the ends.
pub fn block(m:&mut Mesh,c:Vec3,size:Vec3,bevel:f32,color:Vec3,mat:u8) {
    let h=size*0.5;
    let w=bevel.min(h.min_element()*0.78).max(0.000001);
    let mut rings=[[Vec3::ZERO;8];4];
    for (j,y) in [-h.y,-h.y+w,h.y-w,h.y].into_iter().enumerate() {
        let cut=if j==0 || j==3 {w*0.7} else {0.};
        let x=h.x-cut; let z=h.z-cut;
        let k=w.min(x.min(z)*0.7);
        for (i,(a,b)) in [(-x+k,-z),(x-k,-z),(x,-z+k),(x,z-k),
            (x-k,z),(-x+k,z),(-x,z-k),(-x,-z+k)].into_iter().enumerate() {
            rings[j][i]=c+vec3(a,y,b);
        }
    }
    for j in 0..3 { for i in 0..8 {
        let k=(i+1)%8;
        let p=[rings[j][i],rings[j][k],rings[j+1][k],rings[j+1][i]];
        let mut n=(p[1]-p[0]).cross(p[3]-p[0]).normalize();
        if n.dot((p[0]+p[2])*0.5-c)<0. {n=-n;}
        face(m,p,n,color,mat);
    }}
    for j in [0usize,3] { for i in 1..7 {
        let b=m.base();
        for p in [rings[j][0],rings[j][i],rings[j][i+1]] {
            vertex(m,p,if j==0 {-Vec3::Y} else {Vec3::Y},color,mat,
                (p.x-c.x)/size.x+0.5,(p.z-c.z)/size.z+0.5);
        }
        m.idx.extend([b,b+1,b+2]);
    }}
}

pub fn rod(m:&mut Mesh,a:Vec3,b:Vec3,r:f32,c:Vec3,mat:u8,sides:usize,u0:f32,u1:f32) {
    let axis=(b-a).normalize_or_zero();
    if axis.length_squared()<0.5 {return;}
    let x=axis.cross(if axis.y.abs()>0.9 {Vec3::Z} else {Vec3::Y}).normalize();
    let y=axis.cross(x);
    let start=m.base();
    for i in 0..=sides {
        let f=i as f32/sides as f32;
        let n=x*(TAU*f).cos()+y*(TAU*f).sin();
        vertex(m,a+n*r,n,c,mat,u0,f);
        vertex(m,b+n*r,n,c,mat,u1,f);
        if i>0 {let q=start+2*i as u32;m.quad(q-2,q,q+1,q-1);}
    }
    for (p,n,u) in [(a,-axis,u0),(b,axis,u1)] {
        let q=m.base();vertex(m,p,n,c,mat,u,0.5);
        for i in 0..=sides {
            let f=i as f32/sides as f32;
            vertex(m,p+r*(x*(TAU*f).cos()+y*(TAU*f).sin()),n,c,mat,u,f);
            if i>0 {m.idx.extend([q,q+i as u32,q+i as u32+1]);}
        }
    }
}

pub fn sphere(m:&mut Mesh,p:Vec3,r:Vec3,c:Vec3,mat:u8,sides:usize) {
    let start=m.base();let rows=sides/2;
    for j in 0..=rows {for i in 0..=sides {
        let a=PI*j as f32/rows as f32;let b=TAU*i as f32/sides as f32;
        let n=vec3(a.sin()*b.cos(),a.cos(),a.sin()*b.sin());
        vertex(m,p+n*r,(n/r).normalize(),c,mat,i as f32/sides as f32,j as f32/rows as f32);
        if j>0 && i>0 {
            let q=start+(j*(sides+1)+i) as u32;
            m.quad(q-(sides+1) as u32-1,q-(sides+1) as u32,q,q-1);
        }
    }}
}

pub fn ring(m:&mut Mesh,c:Vec3,r:f32,tube:f32,color:Vec3,mat:u8) {
    let start=m.base();
    for i in 0..=48 {for j in 0..=8 {
        let a=TAU*i as f32/48.;let b=TAU*j as f32/8.;
        let n=vec3(a.cos()*b.cos(),b.sin(),a.sin()*b.cos());
        vertex(m,c+vec3(a.cos()*r,0.,a.sin()*r)+tube*n,n,color,mat,i as f32/48.,j as f32/8.);
        if i>0 && j>0 {let q=start+(i*9+j) as u32;m.quad(q-10,q-9,q,q-1);}
    }}
}
