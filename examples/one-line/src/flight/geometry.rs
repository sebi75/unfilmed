//! The foil, its strut and the flow lines. The shader moves them.
use crate::mesh::{Mesh, Vertex};
use glam::{Vec3, vec3};

pub(super) fn quad(m: &mut Mesh, p: [Vec3;4], n: Vec3, tint: Vec3, mat: u8) {
    let base=m.verts.len() as u32;
    for (q,uv) in p.into_iter().zip([[0.,0.],[1.,0.],[1.,1.],[0.,1.]]) {
        m.verts.push(Vertex::new(q,n,tint,mat,uv[0],uv[1],0.));
    }
    m.idx.extend_from_slice(&[base,base+1,base+2,base,base+2,base+3]);
}

fn arch(u: f32) -> f32 { 4.*u*(1.-u)*(1.28-0.56*u)*0.135*1.5 }

fn wing(u: f32, span: f32, lower: bool) -> Vec3 {
    let thickness=if lower { 0.13*(std::f32::consts::PI*u).sin().max(0.).powf(0.72) } else { 0. };
    vec3(-0.75+1.5*u, -2.36+arch(u)-thickness, -2.5+5.*span)
}

fn foil(m: &mut Mesh) {
    const NX: usize=160;
    const NZ: usize=160;
    for lower in [false,true] {
        let base=m.verts.len() as u32;
        for j in 0..=NZ { for i in 0..=NX {
            let u=i as f32/NX as f32;
            let z=j as f32/NZ as f32;
            let a=wing((u-0.0005).max(0.),z,lower);
            let b=wing((u+0.0005).min(1.),z,lower);
            let tangent=(b-a).normalize();
            let n=if lower { tangent.cross(Vec3::Z) } else { Vec3::Z.cross(tangent) };
            m.verts.push(Vertex::new(wing(u,z,lower),n,Vec3::ONE,2,u,z,0.));
        }}
        for j in 0..NZ { for i in 0..NX {
            let a=base+(j*(NX+1)+i) as u32;
            let b=a+(NX+1) as u32;
            m.idx.extend_from_slice(&[a,a+1,b+1,a,b+1,b]);
        }}
    }
    // Closed physical end caps, including the signature near-tip profile.
    for z in [0.,1.] { for i in 0..NX {
        let a=i as f32/NX as f32;
        let b=(i+1) as f32/NX as f32;
        quad(m,[wing(a,z,false),wing(b,z,false),wing(b,z,true),wing(a,z,true)],
            vec3(0.,0.,if z>0. {1.} else {-1.}),Vec3::ONE,2);
    }}
    // The opening stroke is the upper edge of THIS mesh, not another model.
    // +/-0.0028 metres gives exactly 0.005 frame HEIGHT in the initial camera.
    for i in 0..NX {
        let u=i as f32/NX as f32;
        let v=(i+1) as f32/NX as f32;
        let a=wing(u,1.,false)+vec3(0.,0.,0.005);
        let b=wing(v,1.,false)+vec3(0.,0.,0.005);
        let side=vec3(-(b.y-a.y),b.x-a.x,0.).normalize()*0.0028;
        quad(m,[a-side,b-side,b+side,a+side],Vec3::Z,Vec3::ONE,1);
    }
}

fn strut(m: &mut Mesh) {
    // Closed symmetric foil section, with a rounded nose and razor trailing edge.
    let around=96;
    let levels=72;
    let base=m.verts.len() as u32;
    for iy in 0..=levels { for j in 0..=around {
        let v=iy as f32/levels as f32;
        let angle=j as f32/around as f32*std::f32::consts::TAU;
        let u=(1.-angle.cos())*0.5;
        let x=-0.23+0.46*u;
        let half=0.072*(angle.sin())*(1.-0.55*u);
        let n=vec3(-angle.cos()*0.31,0.,angle.sin()).normalize();
        m.verts.push(Vertex::new(vec3(x,-2.36+3.04*v,half),n,Vec3::ONE,4,u,v,0.));
    }}
    for iy in 0..levels { for j in 0..around {
        let a=base+(iy*(around+1)+j) as u32;
        let b=a+(around+1) as u32;
        m.idx.extend_from_slice(&[a,a+1,b+1,a,b+1,b]);
    }}
}

fn flow(m: &mut Mesh) {
    // Designed flow: 40 separated paths, 320 short tracer heads. The old dense
    // white sheet is deliberately gone. Finer tessellation prevents chords
    // cutting through the curved leading edge during the orbit.
    for lane in 0..40 {
        let seed=(lane as f32+0.5)/40.;
        for seg in 0..192 {
            let a=seg as f32/192.;
            let b=(seg+1) as f32/192.;
            quad(m,[vec3(a,seed,-1.),vec3(b,seed,-1.),vec3(b,seed,1.),vec3(a,seed,1.)],
                Vec3::Z,vec3(seed,0.,0.),6);
        }
    }
    for i in 0..320 {
        let seed=(i as f32+0.5)/320.;
        quad(m,[vec3(seed,0.,0.);4],Vec3::Z,vec3(seed,0.,0.),7);
    }
    for i in 0..384 {
        let seed=(i as f32+0.5)/384.;
        quad(m,[vec3(seed,0.,0.);4],Vec3::Z,Vec3::ONE,8);
    }
    // Three coherent tip-vortex filaments become the same spiralling bubbles.
    for band in 0..3 {
        for seg in 0..256 {
            let a=seg as f32/256.;
            let b=(seg+1) as f32/256.;
            let seed=band as f32/3.;
            quad(m,[vec3(a,seed,-1.),vec3(b,seed,-1.),vec3(b,seed,1.),vec3(a,seed,1.)],
                Vec3::Z,vec3(seed,0.,0.),9);
        }
    }
    for i in 0..96 {
        let seed=(i as f32+0.5)/96.;
        quad(m,[vec3(seed,0.,0.);4],Vec3::Z,Vec3::ONE,10);
    }
    // A curved, finite-width sheet crosses left-to-right in the first 0.5s of
    // simulation. This is an original simulated-fluid front, not the ocean.
    for y in 0..64 {
        for x in 0..24 {
            let a=x as f32/24.; let b=(x+1) as f32/24.;
            let c=y as f32/64.; let d=(y+1) as f32/64.;
            quad(m,[vec3(a,c,0.),vec3(b,c,0.),vec3(b,d,0.),vec3(a,d,0.)],
                Vec3::Z,Vec3::ONE,11);
        }
    }
}

pub(super) fn build(m: &mut Mesh) {
    foil(m);
    strut(m);
    flow(m);
}
