//! The chip and its board, exactly where the previous scene left them.
use crate::mesh::Mesh;
use glam::{Vec3, vec3};
#[path="board_geometry.rs"] mod geometry;
use geometry::*;
const BOARD:Vec3=vec3(0.,0.,-0.20);
const COPPER:Vec3=vec3(0.64,0.29,0.115);
const GOLD:Vec3=vec3(0.83,0.59,0.23);
const SILVER:Vec3=vec3(0.60,0.65,0.70);
const INK:Vec3=vec3(0.009,0.016,0.026);
const HERO:Vec3=vec3(0.10,-0.0255,-0.26);
fn passive(m:&mut Mesh,p:Vec3,size:Vec3) {
    block(m,p,size,0.003,vec3(0.07,0.075,0.085),44);
    for s in [-1.,1.] {
        block(m,p+Vec3::X*s*size.x*0.39,vec3(size.x*0.24,size.y*1.05,size.z*1.03),
            0.002,SILVER,43);
    }
}
fn motherboard(m:&mut Mesh) {
    block(m,BOARD+vec3(0.,0.102,-0.10),vec3(2.7,0.025,1.25),0.012,
        vec3(0.008,0.024,0.027),40);
    // Visible laminate edge plies with copper buried between charcoal layers.
    for k in 0..3 {
        block(m,BOARD+vec3(0.,0.093+k as f32*0.005,-0.10),
            vec3(2.694,0.001,1.244),0.0003,COPPER*0.22,41);
    }
    // Dense receiving pad field: gold balls touch these at local 5.6 exactly.
    for j in 0..16 {for i in 0..16 {
        let x=-0.30+i as f32*0.04;let z=-0.30+j as f32*0.04;
        rod(m,BOARD+vec3(x,0.115,z),BOARD+vec3(x,0.117,z),0.015,GOLD,42,10,0.,1.);
    }}
    for side in [-1.,1.] {for i in 0..18 {
        let z=-0.46+i as f32*0.038;
        let a=BOARD+vec3(side*0.46,0.117,z);
        let b=BOARD+vec3(side*(0.65+i as f32*0.016),0.117,z);
        let c=b+vec3(side*0.12,0.,-0.12);
        rod(m,a,b,0.0028,COPPER*0.6,41,6,0.,0.65);
        rod(m,b,c,0.0028,COPPER*0.6,41,6,0.65,1.);
    }}
    // Populated memory ranks and terminations correspond to the studio opener.
    for side in [-1.,1.] {for i in 0..4 {
        let p=BOARD+vec3(side*0.96,0.133,-0.50+i as f32*0.24);
        block(m,p,vec3(0.26,0.036,0.16),0.006,INK,44);
        for pin in 0..8 {
            let x=p.x-0.105+pin as f32*0.030;
            rod(m,vec3(x,0.127,p.z-0.10),vec3(x,0.127,p.z+0.10),0.004,SILVER,43,6,0.,1.);
        }
        for k in 0..4 {
            passive(m,p+vec3(-0.10+k as f32*0.066,-0.004,0.115),vec3(0.037,0.019,0.025));
        }
        let coil=BOARD+vec3(side*0.66,0.15,-0.49+i as f32*0.235);
        block(m,coil,vec3(0.11,0.064,0.125),0.009,INK,44);
        for k in 0..7 {
            rod(m,coil+vec3(-0.041+k as f32*0.013,0.035,-0.044),
                coil+vec3(-0.041+k as f32*0.013,0.035,0.044),0.004,COPPER,42,8,0.,1.);
        }
    }}
    for j in 0..3 {for i in 0..24 {
        let x=-1.21+i as f32*0.105;let z=-0.65+j as f32*0.041;
        passive(m,BOARD+vec3(x,0.124,z),vec3(0.050,0.018,0.023));
    }}
    for side in [-1.,1.] {
        for k in 0..30 {
            let z=-0.65+k as f32*0.039;
            block(m,BOARD+vec3(side*1.31,0.125,z),vec3(0.04,0.014,0.018),0.002,GOLD,42);
        }
        // Socket corner keys, grounded solder feet, milled screw annuli.
        for z in [-0.455,0.455] {
            block(m,BOARD+vec3(side*0.455,0.139,z),vec3(0.026,0.047,0.026),0.004,INK,44);
        }
        for z in [-0.66,0.45] {
            let p=BOARD+vec3(side*1.245,0.117,z);
            ring(m,p,0.029,0.004,SILVER,43);
            rod(m,p-Vec3::Y*0.014,p,0.018,INK,44,20,0.,1.);
        }
    }
}

fn package(m:&mut Mesh) {
    // Local origin becomes (12,.157,-.20) once seated. These dimensions exactly
    // match studio's substrate/cap; camera compensates only for world translation.
    block(m,Vec3::ZERO,vec3(0.88,0.025,0.88),0.004,INK,60);
    for k in 0..3 {for s in [-1.,1.] {
        block(m,vec3(0.,-0.008+k as f32*0.007,s*0.438),
            vec3(0.85,0.0015,0.002),0.0004,COPPER,61);
    }}
    block(m,vec3(0.,0.022,0.),vec3(0.58,0.020,0.58),0.003,vec3(0.025,0.065,0.14),64);
    for j in 0..16 {for i in 0..16 {
        if i==10 && j==1 {continue;}
        let p=vec3(-0.30+i as f32*0.04,-0.0255,-0.30+j as f32*0.04);
        rod(m,p+Vec3::Y*0.006,p+Vec3::Y*0.014,0.010,GOLD,62,10,0.,1.);
        sphere(m,p,vec3(0.0145,0.0145,0.0145),GOLD,62,12);
    }}
    // Single tracking contact is on the same matrix, not a detached floating dot.
    // HERO replaces row 1, column 10, with a higher resolution plated contact.
    rod(m,HERO+Vec3::Y*0.004,HERO+Vec3::Y*0.014,0.010,GOLD,62,24,0.,1.);
    sphere(m,HERO,Vec3::splat(0.0145),GOLD,65,48);
    for s in [-1.,1.] {for i in 0..12 {
        let d=-0.36+i as f32*0.065;
        for p in [vec3(s*0.412,0.023,d),vec3(d,0.023,s*0.412)] {
            block(m,p,vec3(0.026,0.023,0.030),0.003,vec3(0.14,0.16,0.17),60);
            rod(m,p-Vec3::X*0.016,p+Vec3::X*0.016,0.005,SILVER,66,6,0.,1.);
        }
    }}
    // Lapped cap closes onto a separate perimeter skirt; no solid intersecting die.
    block(m,vec3(0.,0.053,0.),vec3(0.72,0.036,0.72),0.006,SILVER,63);
    for s in [-1.,1.] {
        block(m,vec3(s*0.349,0.025,0.),vec3(0.020,0.022,0.69),0.003,SILVER,63);
        block(m,vec3(0.,0.025,s*0.349),vec3(0.69,0.022,0.020),0.003,SILVER,63);
    }
}

pub fn build(m:&mut Mesh) {
    motherboard(m);
    let start=m.verts.len();
    package(m);
    for vertex in &mut m.verts[start..] {
        vertex.p=(Vec3::from_array(vertex.p)+vec3(0.,0.157,-0.20)).to_array();
    }
}
