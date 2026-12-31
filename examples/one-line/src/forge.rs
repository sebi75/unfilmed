//! 6 to 21 s. Molten silicon, a rising crystal, one slice, and light sweeping over the wafer.
use crate::{mesh::Mesh, Shot};
use glam::{vec3, Mat3, Vec3};
use std::f32::consts::{PI, TAU};
mod geometry;
use geometry::*;

// These IDs are private to this scene and mirrored in forge.wgsl.
const GRAPHITE:u8=0; const STEEL:u8=1; const CERAMIC:u8=2;
const COPPER:u8=3; const COOL:u8=4;
const MELT:u8=6; const INGOT:u8=7; const MENISCUS:u8=8;
const HERO:u8=9; const DUST:u8=10; const SPARK:u8=11;
const STREAM:u8=12; const SEED:u8=13; const CHUCK:u8=14;
const WAFER:u8=15; const DIE:u8=16; const CONTACT:u8=17;
const CORE:u8=18; const EDGE:u8=19; const WIRE:u8=20;
const FORK:u8=21; const SCANNER:u8=22; const LASER:u8=23;
const ARM_A:u8=24; const ARM_B:u8=25; const CARRIER:u8=26;
const DECK:u8=27; const SAW_GUIDE:u8=28;

fn ease(a:f32,b:f32,t:f32)->f32 {
    let u=((t-a)/(b-a)).clamp(0.,1.); u*u*(3.-2.*u)
}
fn metal()->Vec3 { vec3(0.47,0.55,0.61) }
fn dark()->Vec3 { vec3(0.105,0.13,0.16) }
fn bolt(m:&mut Mesh,p:Vec3,axis:Vec3,r:f32) {
    rod(m,p,p+axis*0.045,r,6,metal(),STEEL);
    rod(m,p+axis*0.046,p+axis*0.048,r*0.42,6,dark(),GRAPHITE);
}
fn service_deck(m:&mut Mesh) {
    block(m,vec3(3.,-0.8,1.),vec3(10.,0.24,8.),0.12,dark(),DECK);
    // Removable graphite panels flank the left cooling riser. The lower slab
    // is visible in the gaps and between the return slots of the narrow grate.
    for column in [-5.63,-3.85] {
        for row in -3..=4 {
            let c=vec3(column,-0.54,0.68+row as f32*1.40);
            block(m,c,vec3(0.736,0.024,0.69),0.012,vec3(0.15,0.19,0.23),DECK);
            for dx in [-0.646,0.646] { for dz in [-0.60,0.60] {
                let socket=c+vec3(dx,0.024,dz);
                rod(m,socket,socket+Vec3::Y*0.004,0.043,12,dark(),DECK);
                rod(m,socket+Vec3::Y*0.004,socket+Vec3::Y*0.009,0.026,6,metal(),DECK);
            }}
        }
    }
    for j in 0..92 {
        block(m,vec3(-4.74,-0.542,-3.48+j as f32*0.121),
            vec3(0.134,0.022,0.034),0.008,vec3(0.22,0.27,0.31),DECK);
    }
    lathe(m,Vec3::ZERO,&[(-0.56,2.95),(-0.48,2.95),(-0.45,2.91),
        (-0.45,2.66),(-0.42,2.61),(-0.42,2.41)],160,dark(),DECK);
}

fn furnace(m:&mut Mesh) {
    service_deck(m);
    // Open pressure vessel: real nested refractory, water jacket and flange.
    lathe(m,Vec3::ZERO,&[(-0.56,2.18),(-0.38,2.57),(0.10,2.68),
        (0.43,2.72),(0.49,2.62),(0.44,2.40),(0.14,2.30)],192,dark(),GRAPHITE);
    lathe(m,Vec3::ZERO,&[(0.17,2.31),(0.39,2.39),(0.45,2.46),
        (0.46,2.56)],192,vec3(0.66,0.63,0.54),CERAMIC);
    for j in 0..5 {
        torus(m,vec3(0.,-0.38+j as f32*0.13,0.),2.68,0.036,160,
            vec3(0.58,0.31,0.15),COPPER);
    }
    torus(m,vec3(0.,0.49,0.),2.69,0.064,192,metal(),STEEL);
    for i in 0..64 {
        let a=TAU*i as f32/64.; let radial=vec3(a.cos(),0.,a.sin());
        bolt(m,radial*2.69+Vec3::Y*0.5,Vec3::Y,0.036);
        rod(m,radial*2.72-Vec3::Y*0.4,radial*2.72+Vec3::Y*0.2,
            0.017,8,metal(),STEEL);
    }
    let start=m.base(); let rings=48; let sides=192;
    for j in 0..=rings {
        let r=2.4*j as f32/rings as f32;
        for i in 0..=sides {
            let angle=TAU*i as f32/sides as f32;
            vertex(m,vec3(r*angle.cos(),0.36,r*angle.sin()),Vec3::Y,
                vec3(0.8,0.52,0.24),MELT,[i as f32/sides as f32,j as f32/rings as f32]);
        }
    }
    for j in 0..rings { for i in 0..sides {
        let a=start+(j*(sides+1)+i) as u32; let b=a+(sides+1) as u32;
        m.quad(a,a+1,b+1,b);
    }}
    lathe(m,Vec3::ZERO,&[(0.36,1.15),(0.38,1.09),(0.42,1.035),
        (0.49,1.015),(0.54,1.012)],192,vec3(1.,0.65,0.24),MENISCUS);
    // A white-hot, finite falling stream. Flow relief is animated in windPose.
    let stream_profile:Vec<_>=(0..=40).map(|j| {
        let u=j as f32/40.; (0.38+4.1*u,0.11+0.055*u+0.018*(u*17.).sin())
    }).collect();
    lathe(m,Vec3::ZERO,&stream_profile,48,vec3(1.,0.85,0.6),STREAM);
    hero_quartz(m,0.13,HERO);
    for i in 0..780 {
        crystal(m,0.003+0.018*(i as f32*2.17).sin().abs(),
            (i as f32+0.5)/780.,DUST);
    }
    for i in 0..240 {
        crystal(m,0.0015+0.004*(i as f32*1.81).sin().abs(),
            (i as f32+0.5)/240.,SPARK);
    }
    // Fully modeled growth body. y is growth fraction, never a texture card.
    lathe(m,Vec3::ZERO,&[(0.012,0.),(0.012,1.005),(0.022,1.015),
        (0.79,1.015),(0.85,1.005),(0.91,0.80),(0.975,0.24),
        (1.,0.105),(1.,0.)],192,vec3(0.25,0.32,0.41),INGOT);
    rod(m,Vec3::ZERO,Vec3::Y*0.43,0.063,24,metal(),SEED);
    lathe(m,Vec3::ZERO,&[(0.36,0.09),(0.4,0.18),(0.7,0.18),
        (0.77,0.25),(1.01,0.25),(1.06,0.12)],64,metal(),SEED);
    // Gripping chuck closes around the seed, then tilts on the trunnion.
    for i in 0..3 {
        let a=TAU*i as f32/3.;
        let start=m.verts.len();
        block(m,vec3(0.22,0.22,0.),vec3(0.07,0.25,0.12),0.025,metal(),CHUCK);
        transform(m,start,Mat3::from_rotation_y(a),Vec3::ZERO);
    }
    for x in [-3.25,3.25] {
        block(m,vec3(x,3.9,-0.7),vec3(0.28,4.2,0.31),0.06,dark(),GRAPHITE);
        rod(m,vec3(x,0.0,-0.30),vec3(x,8.1,-0.30),0.065,24,metal(),STEEL);
        for j in 0..56 {
            block(m,vec3(x,0.1+j as f32*0.14,-0.22),vec3(0.23,0.018,0.065),
                0.008,metal(),STEEL);
        }
        block(m,vec3(x,3.6,-0.34),vec3(0.027,3.4,0.025),0.01,
            vec3(0.45,0.75,1.),COOL);
        for z in [-1.1,-1.35,-1.6] {
            rod(m,vec3(x,-0.4,z),vec3(x,7.5,z),0.032,12,metal(),STEEL);
        }
    }
    // Behind the growing boule: curved feed lines, valves, heat exchanger fins.
    for band in 0..5 {
        let radius=3.8+band as f32*0.13;
        for k in 0..64 {
            let a=PI*k as f32/64.; let b=PI*(k+1) as f32/64.;
            rod(m,vec3(radius*a.cos(),2.+radius*a.sin(),-3.7),
                vec3(radius*b.cos(),2.+radius*b.sin(),-3.7),0.033,10,metal(),STEEL);
        }
    }
    for side in [-1.,1.] {
        block(m,vec3(side*2.9,2.,-2.6),vec3(0.45,1.6,0.33),0.08,dark(),GRAPHITE);
        for j in 0..32 {
            block(m,vec3(side*2.9,0.5+j as f32*0.09,-2.2),vec3(0.42,0.018,0.12),
                0.008,metal(),STEEL);
        }
        for k in 0..4 {
            let y=0.8+k as f32*0.72;
            rod(m,vec3(side*2.9,y,-2.05),vec3(side*2.9,y,-1.95),0.14,40,dark(),GRAPHITE);
            let s=m.verts.len(); torus(m,Vec3::ZERO,0.13,0.012,48,metal(),STEEL);
            transform(m,s,Mat3::from_rotation_x(PI*0.5),vec3(side*2.9,y,-1.93));
            bolt(m,vec3(side*2.9,y,-1.9),Vec3::Z,0.044);
        }
    }
    // Trunnion bearings and translating crosshead. All use the seed clock.
    for x in [-3.25,3.25] {
        block(m,vec3(x,0.65,0.),vec3(0.4,0.5,0.45),0.08,metal(),CARRIER);
        rod(m,vec3(x-0.30,0.3,0.),vec3(x+0.30,0.3,0.),0.35,64,dark(),CARRIER);
    }
    rod(m,vec3(-3.25,0.3,0.),vec3(3.25,0.3,0.),0.12,40,metal(),CARRIER);
}

fn slicing(m:&mut Mesh) {
    let origin=vec3(0.,5.95,4.74);
    for x in [-1.47,1.47] {
        rod(m,origin+vec3(x,-1.6,0.),origin+vec3(x,1.6,0.),0.047,24,metal(),STEEL);
        rod(m,origin+vec3(x*1.16,-1.6,-0.2),origin+vec3(x*1.16,1.6,-0.2),
            0.08,24,dark(),GRAPHITE);
        block(m,origin+vec3(x,1.15,-0.11),vec3(0.18,0.17,0.10),0.025,dark(),SAW_GUIDE);
        // Keep the guides separate from the filament so the passing glint
        // belongs to the wire, and the grooved roller faces stay in shadow.
        rod(m,origin+vec3(x,1.15,-0.18),origin+vec3(x,1.15,0.105),0.12,48,metal(),SAW_GUIDE);
        for j in 0..5 {
            rod(m,origin+vec3(x,1.15,-0.015+j as f32*0.023),
                origin+vec3(x,1.15,-0.005+j as f32*0.023),0.128,48,dark(),SAW_GUIDE);
        }
        rod(m,origin+vec3(x,1.15,0.105),origin+vec3(x,1.15,0.118),0.085,40,dark(),SAW_GUIDE);
        rod(m,origin+vec3(x,1.15,0.118),origin+vec3(x,1.15,0.134),0.038,6,metal(),SAW_GUIDE);
        block(m,origin+vec3(x*1.25,0.,-0.3),vec3(0.035,1.4,0.05),0.009,
            vec3(0.3,0.65,1.),COOL);
        for j in 0..24 {
            bolt(m,origin+vec3(x*1.16,-1.4+j as f32*0.12,-0.10),Vec3::Z,0.022);
        }
        rod(m,vec3(x*1.16,-0.4,4.54),origin+vec3(x*1.16,-1.6,-0.2),
            0.12,24,metal(),STEEL);
    }
    // The wire runs at the parting plane. The polished face picks up its
    // optical trace across the otherwise occluded span (see of_sawLight).
    rod(m,origin+vec3(-1.47,1.15,0.),origin+vec3(1.47,1.15,0.),
        0.006,16,metal(),WIRE);
}

fn wafer(m:&mut Mesh) {
    let start=m.verts.len();
    // Canonical top is y=0; its normal faces the lens at the exposed ingot end.
    rod(m,vec3(0.,-0.055,0.),Vec3::ZERO,1.005,192,vec3(0.22,0.32,0.43),WAFER);
    torus(m,vec3(0.,-0.004,0.),1.005,0.004,192,metal(),EDGE);
    for ix in -4i32..=4 { for iz in -4i32..=4 {
        let x=ix as f32*0.22; let z=iz as f32*0.22;
        if (x.abs()+0.103).hypot(z.abs()+0.103)>0.98 { continue; }
        block(m,vec3(x,0.0035,z),vec3(0.099,0.0035,0.099),0.0015,
            vec3(0.16,0.30,0.42),DIE);
    }}
    for layer in 0..5 {
        block(m,vec3(0.,0.0078+layer as f32*0.0008,0.),
            vec3(0.023-layer as f32*0.0011,0.0004,0.032-layer as f32*0.0013),
            0.00025,vec3(0.12,0.22,0.27),CORE);
    }
    for side in [-1.,1.] {
        for bank in 0..4 { for row in 0..17 {
            let x=side*(0.037+bank as f32*0.012); let z=-0.072+row as f32*0.0088;
            block(m,vec3(x,0.0086,z),vec3(0.0042,0.0009,0.0024),0.00045,
                vec3(0.61,0.43,0.18),CONTACT);
            block(m,vec3(x+side*0.0049,0.008,z),vec3(0.00055,0.00045,0.0034),
                0.0002,metal(),CONTACT);
        }}
        for i in 0..19 {
            let x=-0.077+i as f32*0.00855; let length=0.015+(i%3) as f32*0.005;
            block(m,vec3(x,0.0083,side*(0.051+length*0.5)),
                vec3(0.00065,0.00055,length*0.5),0.00025,vec3(0.64,0.49,0.23),CONTACT);
        }
        block(m,vec3(side*0.087,0.009,0.),vec3(0.0007,0.0007,0.087),0.0003,metal(),CONTACT);
        block(m,vec3(0.,0.009,side*0.087),vec3(0.087,0.0007,0.0007),0.0003,metal(),CONTACT);
    }
    wafer_uv(m,start);
    // Edge vacuum fingers approach from the exposed face, never through the boule.
    for x in [-0.89,0.89] {
        block(m,vec3(x,0.10,-0.20),vec3(0.045,0.035,0.60),0.022,
            vec3(0.7,0.72,0.70),FORK);
        for z in [-0.28,0.28] {
            rod(m,vec3(x,0.011,z),vec3(x,0.065,z),0.037,24,dark(),FORK);
        }
    }
    block(m,vec3(0.,0.10,-0.83),vec3(0.94,0.035,0.065),0.025,metal(),FORK);
    block(m,vec3(0.,0.10,-0.94),vec3(0.12,0.06,0.12),0.025,metal(),FORK);
    // Canonical arm axes 0..1; the shader uses a constant-length two-link IK.
    for material in [ARM_A,ARM_B] {
        block(m,vec3(0.,0.5,0.),vec3(0.15,0.5,0.12),0.04,dark(),material);
        for x in [-0.19,0.19] {
            rod(m,vec3(x,0.05,0.),vec3(x,0.95,0.),0.037,16,metal(),material);
        }
        for y in [0.,1.] {
            let joint_start=m.verts.len();
            rod(m,vec3(-0.23,y,0.),vec3(0.23,y,0.),0.24,48,metal(),material);
            for x in [-0.245,0.245] {
                rod(m,vec3(x,y,0.),vec3(x+0.01,y,0.),0.17,48,dark(),material);
            }
            // The shader stretches only the link's longitudinal coordinate.
            // Precompensate round bearings so they remain circular in world space.
            for v in &mut m.verts[joint_start..] {
                v.p[1]=y+(v.p[1]-y)/4.2;
                let n=v.norm(); v.set_normal(vec3(n.x,n.y*4.2,n.z).normalize_or_zero());
            }
        }
    }
    rod(m,vec3(4.4,-0.55,2.4),vec3(4.4,1.,2.4),0.42,64,dark(),GRAPHITE);
    for y in [-0.5,0.6,0.9] { torus(m,vec3(4.4,y,2.4),0.43,0.045,64,metal(),STEEL); }
}

fn lithography(m:&mut Mesh) {
    let c=vec3(8.,0.,4.8);
    block(m,c+Vec3::Y*0.53,vec3(2.25,0.65,2.3),0.14,dark(),GRAPHITE);
    block(m,c+Vec3::Y*1.19,vec3(1.75,0.05,1.75),0.035,metal(),STEEL);
    lathe(m,c,&[(1.22,1.18),(1.25,1.18),(1.28,0.99),(1.275,0.)],160,dark(),GRAPHITE);
    for j in 0..6 {
        torus(m,c+Vec3::Y*1.278,0.20+j as f32*0.14,0.006,120,metal(),STEEL);
    }
    for side in [-1.,1.] {
        for z in [-1.55,1.55] {
            rod(m,c+vec3(side*1.50,0.90,z),c+vec3(side*1.5,1.30,z),0.065,24,metal(),STEEL);
            bolt(m,c+vec3(side*1.50,1.31,z),Vec3::Y,0.08);
        }
        block(m,c+vec3(side*1.85,2.1,-0.8),vec3(0.16,0.95,0.16),0.045,metal(),STEEL);
        rod(m,c+vec3(side*1.85,3.,-2.),c+vec3(side*1.85,3.,2.),0.060,32,metal(),STEEL);
        for j in 0..40 {
            block(m,c+vec3(side*1.85,2.91,-1.9+j as f32*0.096),vec3(0.12,0.015,0.025),
                0.006,dark(),GRAPHITE);
        }
        for j in 0..36 {
            let z=-1.7+j as f32*0.097;
            block(m,c+vec3(side*1.95,0.55,z),vec3(0.16,0.34,0.018),0.008,metal(),STEEL);
            bolt(m,c+vec3(side*1.55,1.26,z),Vec3::Y,0.022);
        }
        block(m,c+vec3(side*2.15,2.1,-1.8),vec3(0.024,0.6,0.035),0.008,
            vec3(0.4,0.72,1.),COOL);
        // Braided cooling loom, with separate strand geometry and saddles.
        for strand in 0..3 { for j in 0..40 {
            let point=|k:usize| {
                let u=k as f32/40.; let a=u*TAU*7.+strand as f32*TAU/3.;
                c+vec3(side*(2.2+0.045*a.cos()),0.8+0.045*a.sin(),-1.8+3.6*u)
            };
            rod(m,point(j),point(j+1),0.018,8,dark(),GRAPHITE);
        }}
    }
    // Optical head is on the rear side of the fan; it never crosses the final lens.
    block(m,vec3(0.,3.,-0.65),vec3(1.98,0.12,0.24),0.05,metal(),SCANNER);
    block(m,vec3(0.,2.75,-0.65),vec3(0.32,0.24,0.28),0.055,dark(),SCANNER);
    lathe(m,vec3(0.,0.,-0.65),&[(2.40,0.14),(2.48,0.23),(2.66,0.23),
        (2.72,0.29)],64,metal(),SCANNER);
    for j in 0..10 { torus(m,vec3(0.,2.48+j as f32*0.022,-0.65),0.24,0.009,64,dark(),SCANNER); }
    block(m,vec3(0.,2.40,-0.65),vec3(0.10,0.008,0.018),0.004,
        vec3(0.15,0.5,1.),LASER);
}

pub fn build(m:&mut Mesh) { furnace(m); slicing(m); wafer(m); lithography(m); }
pub fn animate(_m:&mut Mesh,_t:f32) { /* Absolute-time windPose drives both passes. */ }

fn wafer_center(t:f32)->Vec3 {
    let u=ease(10.08,11.45,t);
    vec3(0.,5.95,4.8).lerp(vec3(8.,1.33,4.8),u)
        +vec3(0.,0.65,1.15)*(PI*u).sin()
}

pub fn camera(t:f32)->Shot {
    let t=t.clamp(0.,15.);
    let (eye,aim,fov,aperture)=if t<2.95 {
        let drop=2.94*ease(0.48,2.62,t);
        let hero=vec3(0.,3.30-drop,0.);
        let pull=ease(0.32,2.95,t);
        let aim=hero.lerp(vec3(0.,0.72,0.),ease(1.55,2.95,t));
        (vec3(0.02,3.3,1.17).lerp(vec3(3.7,2.65,6.2),pull),aim,
            30.+5.*pull,0.034+0.026*pull)
    } else if t<7.45 {
        let u=ease(2.95,7.45,t);
        let angle=0.54+0.15*u;
        let distance=7.22+4.3*u;
        (vec3(angle.sin()*distance,2.65+2.85*u,angle.cos()*distance),
            vec3(0.,0.72+2.1*u,0.),35.,0.06+0.015*u)
    } else if t<9. {
        let u=ease(7.45,9.,t);
        let angle=0.69*(1.-u)+0.063*u;
        let aim=vec3(0.,2.82,0.).lerp(vec3(0.,5.95,4.8),u);
        let eye=vec3(angle.sin()*11.52,5.5+1.20*u,angle.cos()*11.52);
        (eye,aim,35.-4.*u,0.075-0.025*u)
    } else if t<10.08 {
        let u=ease(9.,10.08,t);
        (vec3(0.725,6.7,11.497).lerp(vec3(0.38,6.45,10.9),u),
            vec3(0.,5.95,4.8),31.,0.05)
    } else if t<11.45 {
        let u=ease(10.08,11.45,t); let center=wafer_center(t);
        let aim=center+Vec3::Y*(0.007*u);
        (center+vec3(0.38,0.5,6.10).lerp(vec3(2.5,4.0,5.4),u),aim,31.+u,0.05)
    } else {
        let u=ease(11.45,359./24.,t);
        let aim=vec3(8.,1.337,4.8);
        // Same die size, lens, view direction, scale and center as the prior join.
        let matched=vec3(0.00785,0.963,0.267).normalize()*(6.25*0.198/1.94);
        let start=vec3(2.5,3.993,5.4);
        let direction=start.normalize().lerp(matched.normalize(),u).normalize();
        // Exponential dolly crosses scales without a last-second speed explosion.
        let distance=(start.length().ln()*(1.-u)+matched.length().ln()*u).exp();
        (aim+direction*distance,aim,32.,0.05*(1.-u)+0.004*u)
    };
    let cool=ease(10.7,12.,t); let handoff=ease(14.,359./24.,t);
    Shot { eye,aim,fov,bank:0.,blur:0.,focus:eye.distance(aim),aperture,
        light:vec3(-0.71,0.48,-0.32).normalize()
            .lerp(vec3(-0.72,0.43,0.38).normalize(),cool)
            .lerp(vec3(-0.38,0.86,0.48).normalize(),handoff).normalize(),
        center:if t<9. { vec3(0.,3.3,1.) } else { wafer_center(t) },
        radius:if t<11.45 { 11.5 } else { 8.5-6.8*ease(12.8,359./24.,t) },
        near:0.008,far:80.,exposure:0.9+0.20*cool-0.08*handoff,
        bloom:0.67+0.15*cool-0.23*handoff }
}
