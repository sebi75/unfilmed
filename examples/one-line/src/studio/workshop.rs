//! The room and the tools on the bench.
use crate::mesh::Mesh;
use glam::{Quat, Vec3, vec3};
use super::{geometry::*, GRAPHITE, INK, SILVER};

pub fn build(m:&mut Mesh) {
    let stone=vec3(0.115,0.125,0.135);
    let brass=vec3(0.36,0.22,0.095);
    // Asymmetric cantilevered work island; visible cut edge and rebate.
    slab(m,vec3(0.,-0.19,-0.35),vec3(9.8,0.38,5.6),0.065,0.018,stone,1);
    slab(m,vec3(0.,-0.405,-0.35),vec3(9.5,0.048,5.3),0.04,0.012,INK,3);
    for x in [-3.9,3.9] {
        slab(m,vec3(x,-1.45,-0.5),vec3(0.18,2.1,3.8),0.025,0.016,GRAPHITE,2);
    }
    slab(m,vec3(0.,-2.55,-1.),vec3(40.,0.2,35.),0.1,0.025,vec3(0.018,0.022,0.028),1);
    // Rear architectural pleats catch separate stripes of light, never a blank void.
    for i in 0..39 {
        let x=-11.4+i as f32*0.6;
        let start=m.verts.len();
        slab(m,vec3(x,2.7,-6.0),vec3(0.14,10.5,0.55),0.018,0.010,
            vec3(0.105,0.12,0.145),2);
        transform(m,start,vec3(x,2.7,-6.0),Quat::from_rotation_y(-0.24),Vec3::ZERO);
    }
    slab(m,vec3(0.,2.5,-6.4),vec3(29.,11.,0.18),0.03,0.01,INK,3);
    for x in [-7.0,-4.8,4.2,7.3] {
        tube(m,vec3(x,-1.8,-5.65),vec3(x,6.8,-5.65),0.012,
            vec3(0.12,0.42,0.75),6,8);
    }
    // Etched slit along the island's rear, separated from the glowing source by a lip.
    slab(m,vec3(0.,0.025,-2.82),vec3(8.9,0.05,0.075),0.02,0.008,INK,3);
    tube(m,vec3(-4.35,0.036,-2.775),vec3(4.35,0.036,-2.775),0.008,
        vec3(0.13,0.36,0.58),6,8);
    // Off-axis mechanical drafting arm and two physical pivot drums.
    let joints=[vec3(-4.0,0.09,-1.8),vec3(-3.3,0.18,-0.6),vec3(-2.3,0.18,-1.6)];
    for pair in joints.windows(2) {
        for d in [-0.07,0.07] {
            tube(m,pair[0]+Vec3::X*d,pair[1]+Vec3::X*d,0.025,SILVER*0.55,2,10);
        }
    }
    for p in joints {
        tube(m,p-Vec3::Y*0.035,p+Vec3::Y*0.035,0.09,GRAPHITE,2,24);
        screw(m,p+Vec3::Y*0.039,0.025);
    }
    // Brushed T-rule, fifty graduation grooves (no lettering).
    let ruler=m.verts.len();
    slab(m,vec3(-2.8,0.025,0.5),vec3(0.23,0.032,2.15),0.025,0.006,SILVER*0.64,2);
    slab(m,vec3(-2.8,0.048,-0.51),vec3(0.75,0.055,0.13),0.025,0.009,GRAPHITE,2);
    for i in 0..51 {
        let z=-0.48+i as f32*0.04;
        let length=if i%5==0 {0.11} else {0.055};
        tube(m,vec3(-2.91,0.042,z),vec3(-2.91+length,0.042,z),0.0018,INK,3,4);
    }
    transform(m,ruler,vec3(-2.8,0.,0.5),Quat::from_rotation_y(-0.37),Vec3::ZERO);
    // Caliper, real open jaws, slider and knurled adjustment wheel.
    slab(m,vec3(2.95,0.048,0.8),vec3(1.48,0.055,0.10),0.018,0.008,SILVER,2);
    for (x,z) in [(2.28,0.62),(3.05,0.62)] {
        slab(m,vec3(x,0.070,z),vec3(0.07,0.075,0.45),0.015,0.007,SILVER,2);
    }
    slab(m,vec3(3.05,0.08,0.81),vec3(0.24,0.11,0.20),0.025,0.009,GRAPHITE,2);
    tube(m,vec3(3.05,0.13,0.81),vec3(3.05,0.16,0.81),0.065,brass,7,32);
    for i in 0..24 {
        let a=i as f32/24.*std::f32::consts::TAU;
        let d=vec3(a.cos(),0.,a.sin())*0.065;
        tube(m,vec3(3.05,0.131,0.81)+d,vec3(3.05,0.158,0.81)+d,0.0025,INK,3,4);
    }
    // Dividers are separate tapered metal legs joined by a single hinge.
    let hub=vec3(2.8,0.09,-0.2);
    for tip in [vec3(2.47,0.028,-1.19),vec3(3.15,0.028,-1.12)] {
        tube(m,hub,hub.lerp(tip,0.85),0.024,brass,7,12);
        tube(m,hub.lerp(tip,0.82),tip,0.011,SILVER,2,8);
    }
    screw(m,hub,0.055);
    tube(m,vec3(2.65,0.1,-0.65),vec3(2.99,0.1,-0.65),0.012,SILVER,2,12);
    // Paper signatures and tactile material library, confined to the sides.
    for i in 0..7 {
        let start=m.verts.len();
        slab(m,vec3(-3.6,0.011+i as f32*0.003,1.15),vec3(0.83,0.002,1.2),0.004,0.0004,
            vec3(0.37,0.39,0.36),10);
        transform(m,start,vec3(-3.6,0.,1.15),Quat::from_rotation_y(0.15+i as f32*0.006),Vec3::ZERO);
    }
    for i in 0..4 {
        slab(m,vec3(3.75,0.05+i as f32*0.064,-1.7+i as f32*0.035),
            vec3(0.72,0.06,0.9),0.012,0.004,vec3(0.17+i as f32*0.04,0.18,0.17),1);
    }
    // Architectural mass study on a black plinth; blocks have thickness and contact.
    slab(m,vec3(-3.35,0.08,-2.15),vec3(1.25,0.12,0.8),0.025,0.012,INK,3);
    for i in 0..5 {
        let h=0.17+(i as f32*0.9).sin().abs()*0.4;
        slab(m,vec3(-3.8+i as f32*0.22,0.14+h*0.5,-2.15),vec3(0.16,h,0.43),
            0.008,0.003,vec3(0.36,0.38,0.37),10);
    }
    // Tiny amber practicals, shielded by dark metal housings.
    for p in [vec3(4.1,0.25,-2.1),vec3(-4.2,0.18,-2.0)] {
        slab(m,p,vec3(0.20,0.30,0.20),0.03,0.012,GRAPHITE,2);
        tube(m,p+vec3(-0.065,0.13,0.105),p+vec3(0.065,0.13,0.105),0.012,
            vec3(1.,0.26,0.035),8,12);
    }
    // Warm diffused task strips: visible practicals, matched by area sources in
    // the material shader. Their wide emitters give graduated highlights.
    for (x,y) in [(-3.15,1.55),(3.25,1.90)] {
        slab(m,vec3(x,0.055,-1.65),vec3(0.52,0.11,0.48),0.06,0.012,GRAPHITE,2);
        tube(m,vec3(x,0.10,-1.65),vec3(x,y,-1.65),0.026,SILVER*0.5,2,12);
        slab(m,vec3(x,y,-0.05),vec3(0.105,0.065,3.30),0.035,0.012,GRAPHITE,2);
        slab(m,vec3(x,y-0.037,-0.05),vec3(0.075,0.012,3.18),0.025,0.004,
            vec3(1.0,0.79,0.56),23);
        // Side-facing diffuser edge stays visible from the established camera.
        tube(m,vec3(x,y-0.025,-1.62),vec3(x,y-0.025,1.52),0.013,
            vec3(1.0,0.79,0.56),23,12);
    }
    slab(m,vec3(0.,1.19,-5.57),vec3(10.,0.095,0.075),0.025,0.012,GRAPHITE,2);
    tube(m,vec3(-4.95,1.16,-5.52),vec3(4.95,1.16,-5.52),0.016,
        vec3(1.,0.73,0.47),23,10);
}
