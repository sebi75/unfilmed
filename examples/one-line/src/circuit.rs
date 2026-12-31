//! 21 to 27 s. Inside the chip. Layers land over the lens at 0.72, 1.50 and 2.24, and a signal runs
//! to a gold contact. The cut at 3.75 matches that contact with the same one underneath the package.
use crate::{mesh::Mesh, Shot};
use glam::{vec3, Quat, Vec3};
use std::f32::consts::{PI, TAU};
#[path="circuit/geometry.rs"] mod geometry;
use geometry::*;

const BOARD:Vec3=vec3(12.,0.,-0.20);
const COPPER:Vec3=vec3(0.64,0.29,0.115);
const GOLD:Vec3=vec3(0.83,0.59,0.23);
const SILVER:Vec3=vec3(0.60,0.65,0.70);
const INK:Vec3=vec3(0.009,0.016,0.026);
const CYAN:Vec3=vec3(0.13,0.65,0.92);
const CONTACT_CUT:f32=3.75;
const HERO:Vec3=vec3(0.10,-0.0255,-0.26);

fn ease(a:f32,b:f32,t:f32)->f32 {
    let u=((t-a)/(b-a)).clamp(0.,1.);u*u*(3.-2.*u)
}
fn seed(i:i32,j:i32)->f32 {
    let mut n=(i as u32).wrapping_mul(374761393)^(j as u32).wrapping_mul(668265263);
    n=(n^(n>>13)).wrapping_mul(1274126177);
    ((n^(n>>16))&0xffffff) as f32/16777215.
}
// Analytic curve and timing also live in circuit.wgsl. One connected conductor.
fn signal(u:f32)->Vec3 {
    let u=u.clamp(0.,1.);
    vec3(0.12*u*u*(3.-2.*u)+0.036*(TAU*u).sin(),
        0.19+0.015*(PI*u).sin(),0.63-1.35*u)
}
fn travel(t:f32)->f32 {
    if t<1.5 {0.31*ease(0.72,1.5,t)}
    else if t<2.24 {0.31+0.31*ease(1.5,2.24,t)}
    else {0.62+0.38*ease(2.24,3.48,t)}
}
fn package_pose(t:f32)->(Vec3,Quat) {
    let u=((t-4.65)/0.95).clamp(0.,1.);
    // Acceleration into contact, then a tiny positive elastic rebound. No sink.
    let lift=0.893*(1.-u*u);
    let settle=if t>5.6 {0.0025*(-32.*(t-5.6)).exp()*((t-5.6)*72.).sin().abs()} else {0.};
    let pitch=-0.42*(1.-ease(4.35,5.20,t));
    (BOARD+vec3(0.,0.157+lift+settle,0.),Quat::from_rotation_x(pitch))
}

fn micro(m:&mut Mesh) {
    block(m,vec3(0.,0.074,0.),vec3(1.94,0.092,1.94),0.009,
        vec3(0.018,0.045,0.12),1);
    // A real tiled interposer with polished scribe channels: blue at the entry,
    // separating into copper, oxide and stacked silicon as the camera descends.
    for j in 0..16 {for i in 0..16 {
        let x=-0.9+i as f32*0.12;let z=-0.9+j as f32*0.12;
        block(m,vec3(x,0.125,z),vec3(0.108,0.010,0.108),0.002,
            vec3(0.018,0.055+0.02*seed(i,j),0.11),1);
        for k in 0..4 {
            let xx=x-0.038+k as f32*0.025;
            block(m,vec3(xx,0.132,z),vec3(0.004,0.004,0.080),0.0008,COPPER,3);
        }
        if (i+j)%3==0 {
            rod(m,vec3(x,0.13,z),vec3(x,0.154,z),0.007,SILVER,5,8,0.,1.);
        }
    }}
    for i in 0..17 {
        let x=-0.96+i as f32*0.12;
        rod(m,vec3(x,0.121,-0.96),vec3(x,0.121,0.96),0.0009,CYAN,2,4,0.,1.);
        rod(m,vec3(-0.96,0.121,x),vec3(0.96,0.121,x),0.0009,CYAN,2,4,0.,1.);
    }
    // The inner rank is OPEN: posts and individual laminations, never a broad
    // black slab next to the pupil. The extra lateral clearance also protects
    // the late receiver approach, whose optical axis moves to x=.12.
    for side in [-1.,1.] {for rank in 0..3 {for j in 0..12 {
        let x=side*(0.355+rank as f32*0.205);
        let z=-0.82+j as f32*0.147;
        let height=0.16+0.12*seed(j,rank+11);
        let center=vec3(x,0.14+height*0.5,z);
        if rank==0 {
            for dx in [-0.070,0.070] {for dz in [-0.038,0.038] {
                block(m,center+vec3(dx,0.,dz),vec3(0.014,height,0.014),0.003,COPPER,3);
            }}
        } else {
            block(m,center,vec3(0.122,height,0.072),0.006,INK,4);
        }
        for k in 0..7 {
            let y=0.145+height*k as f32/6.;
            // Split the inner lamination into two narrow rails so even its top
            // cannot become a large featureless silhouette during the macro.
            if rank==0 {
                for dz in [-0.042,0.042] {
                    block(m,vec3(x,y,z+dz),vec3(0.175,0.006,0.016),0.002,COPPER,3);
                }
            } else {
                block(m,vec3(x,y,z),vec3(0.175,0.007,0.100),0.002,SILVER*0.56,5);
            }
            for sign in [-1.,1.] {
                rod(m,vec3(x-0.084,y+0.005,z+sign*0.053),
                    vec3(x+0.084,y+0.005,z+sign*0.053),0.002,COPPER,3,6,0.,1.);
                block(m,vec3(x-side*0.091,y+0.014,z+sign*0.023),
                    vec3(0.002,0.003,0.010),0.0005,CYAN,9);
            }
        }
        for pin in 0..6 {
            let zz=z-0.043+pin as f32*0.0172;
            rod(m,vec3(x-side*0.082,0.14,zz),vec3(x-side*0.082,0.14+height,zz),
                0.0025,COPPER,3,6,0.,1.);
        }
        // Fine fanout leads make the building scale resolve into actual circuitry.
        for pin in 0..4 {
            let zz=z-0.033+pin as f32*0.022;
            rod(m,vec3(x-side*0.085,0.137,zz),vec3(side*0.13,0.137,zz),
                0.0012,COPPER,3,5,0.,1.);
        }
    }}}
    for layer in 0..3 {
        // Place the hero bridge ahead of the signal on its landing beat, rather
        // than stacking an entire roof beyond the top of the chase camera.
        // Centers/timing are shared with circuitBridge() in the shader.
        let (y,z)=match layer {0=>(0.318,0.310),1=>(0.302,-0.1085),_=>(0.307,-0.527)};
        let mat=20+layer as u8;
        // Two heavy bus bars, a recessed dielectric seam, a lapped top rib and
        // exposed shoulder collars read as one precision mechanical layer.
        for dz in [-0.025,0.025] {
            block(m,vec3(0.,y,z+dz),vec3(0.73,0.025,0.024),0.005,COPPER,mat);
            block(m,vec3(0.,y+0.015,z+dz),vec3(0.69,0.005,0.016),0.0015,COPPER*1.12,mat);
            // Practical light is on the UNDERSIDE, visible from the chase lane.
            block(m,vec3(0.,y-0.014,z+dz),vec3(0.59,0.003,0.004),0.0007,CYAN,26+layer as u8);
        }
        for side in [-1.,1.] {
            block(m,vec3(side*0.330,y,z),vec3(0.045,0.038,0.084),0.005,COPPER,mat);
            for dz in [-0.025,0.025] {
                rod(m,vec3(side*0.330,y-0.019,z+dz),vec3(side*0.330,y+0.030,z+dz),
                    0.013,GOLD,mat,16,0.,1.);
                ring(m,vec3(side*0.330,y+0.028,z+dz),0.014,0.002,COPPER,mat);
                rod(m,vec3(side*0.330,0.138,z+dz),vec3(side*0.330,y-0.020,z+dz),
                    0.009,SILVER,5,12,0.,1.);
            }
            // A staggered fan of real conductors attaches the bridge to the side
            // stack. Its center remains completely open for camera and signal.
            for k in 0..5 {
                let zz=z-0.040+k as f32*0.020;
                rod(m,vec3(side*0.35,y,zz),vec3(side*0.82,y,zz),0.0025,COPPER,mat,6,0.,1.);
            }
        }
    }
    for i in 0..192 {
        let u=i as f32/192.;let v=(i+1) as f32/192.;
        let a=signal(u);let b=signal(v);
        rod(m,a-Vec3::Y*0.006,b-Vec3::Y*0.006,0.008,COPPER,13,8,u,v);
        rod(m,a,b,0.0036,CYAN,7,8,u,v);
        if i%12==0 {
            rod(m,vec3(a.x,0.135,a.z),a-Vec3::Y*0.010,0.006,GOLD,6,10,u,v);
        }
    }
    let receiver=signal(1.);
    rod(m,receiver-Vec3::Y*0.034,receiver,0.027,GOLD,11,64,0.,1.);
    sphere(m,receiver-Vec3::Y*0.008,vec3(0.024,0.010,0.024),GOLD,11,48);
    ring(m,receiver+Vec3::Y*0.001,0.031,0.0026,GOLD,12);
    ring(m,receiver+Vec3::Y*0.002,0.021,0.0013,CYAN,10);
    // Nearby concentric etched features retain parallax right through the macro.
    for k in 0..4 {
        ring(m,receiver-Vec3::Y*0.026,0.042+k as f32*0.012,0.0013,SILVER,5);
    }
}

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

pub fn build(m:&mut Mesh) {micro(m);motherboard(m);package(m);}
pub fn animate(m:&mut Mesh,t:f32) {
    if (0.72..CONTACT_CUT).contains(&t) {
        let u=travel(t);
        sphere(m,signal(u)+Vec3::Y*0.002,Vec3::splat(0.0085),vec3(0.10,0.70,1.),8,24);
        for k in 1..7 {
            sphere(m,signal((u-k as f32*0.006).max(0.))+Vec3::Y*0.001,
                Vec3::splat(0.0055-k as f32*0.00055),CYAN,8,12);
        }
    }
}

pub fn camera(t:f32)->Shot {
    let t=t.clamp(0.,6.);
    let head=signal(travel(t));
    let final_aim=BOARD+vec3(0.,0.228,0.);
    let final_distance=0.72/(0.21*4.*(34_f32.to_radians()*0.5).tan());
    let final_eye=final_aim+vec3(0.,55_f32.to_radians().sin(),55_f32.to_radians().cos())*final_distance;
    let (eye,aim,fov,aperture,focus)=if t<CONTACT_CUT {
        let dive=ease(0.,1.13,t);
        let close_eye=head+vec3(-0.012,0.057,0.175);
        let close_aim=head;
        let direction=vec3(0.00785,0.963,0.267).normalize()
            .lerp((close_eye-close_aim).normalize(),dive).normalize();
        let distance=(6.25_f32.ln()*(1.-dive)+(close_eye-close_aim).length().ln()*dive).exp();
        let target=vec3(0.,0.12,0.).lerp(close_aim,dive);
        let mut eye=target+direction*distance;
        let mut aim=target;
        // Enter through the shared open slot between z=.654 and z=.84, then
        // release into the aisle only once the pupil is below all three lattices.
        let slot=ease(0.48,0.68,t)*(1.-ease(0.94,1.13,t));
        eye.z=eye.z*(1.-slot)+0.745*slot;
        // Preserve the opening dive. Once inside, put the rail below center so
        // the upper field can show the underside of each arriving copper bridge.
        let canopy=ease(1.10,1.35,t)*(1.-ease(3.00,3.18,t));
        aim.y+=0.046*canopy;
        let contact=ease(3.18,3.68,t);
        let receiver=signal(1.);
        eye=eye.lerp(receiver+vec3(0.,0.105,0.125),contact);
        aim=aim.lerp(receiver,contact);
        let axial=(head-eye).dot((aim-eye).normalize());
        let focus=eye.distance(aim)*(1.-canopy)+axial*canopy;
        (eye,aim,32.,0.010*(1.-dive)+(0.00115-0.00035*canopy)*dive,focus)
    } else {
        let (origin,q)=package_pose(t);
        let escape=ease(CONTACT_CUT+0.08,4.42,t);
        // Both ends are below the contacts. Only after leaving the footprint does
        // the camera rise around the FRONT edge, keeping Y up and bank at zero.
        // Match the OUTER gold-ring silhouette, including sphere tangency, not
        // just the smaller cylinder radius. FOV and screen center remain shared.
        let outgoing=vec3(0.,0.105,0.125).length();
        let ball_distance=0.0145*((outgoing/0.0336).powi(2)+1.).sqrt();
        let start=HERO+vec3(0.,-0.105,0.125).normalize()*ball_distance;
        let under_eye=start.lerp(vec3(0.,-0.25,0.98),escape);
        let under_aim=HERO.lerp(vec3(0.,-0.018,0.),escape);
        let eye0=origin+q*under_eye;let aim0=origin+q*under_aim;
        let rise=ease(4.42,5.94,t);
        let eye=eye0.lerp(final_eye,rise);
        let aim=aim0.lerp(final_aim,rise);
        (eye,aim,32.+2.*ease(3.75,4.65,t),
            0.0005+0.0005*ease(3.84,4.1,t)+0.0025*ease(4.1,5.9,t),eye.distance(aim))
    };
    let macro_weight=ease(0.3,1.1,t)*(1.-ease(3.75,4.55,t));
    let last=ease(5.55,5.95,t);
    Shot {eye,aim,fov,bank:0.,blur:0.,focus,aperture,
        light:vec3(-0.38,0.86,0.48).normalize()
            .lerp(vec3(-0.22,0.47,-0.85).normalize(),macro_weight)
            .lerp(vec3(-0.62,0.62,-0.48).normalize(),last).normalize(),
        center:if t<CONTACT_CUT {head} else {BOARD+Vec3::Y*0.35},
        radius:if t<CONTACT_CUT {1.65} else {2.5},
        near:0.0008,far:40.,exposure:1.02+0.12*macro_weight-0.02*last,
        bloom:0.59+0.04*macro_weight-0.21*last}
}
