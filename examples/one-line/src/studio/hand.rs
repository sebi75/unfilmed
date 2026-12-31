//! Articulated right hand: tapered phalanges, compressed contact pad, nail bed,
//! low dorsal palm with metacarpal/tendon relief. All original procedural skin.
use crate::mesh::{Mesh, Vertex};
use glam::{Quat, Vec3, vec3};
use super::{geometry::*, arch, drawing, ease};
use std::f32::consts::{PI, TAU};

const SKIN:Vec3=vec3(0.30,0.18,0.125);
const CONTACT:f32=0.312;

fn spline(points:&[Vec3;5],u:f32)->Vec3 {
    let w=u.clamp(0.,1.)*4.;let i=(w.floor() as usize).min(3);let q=w-i as f32;
    let a=points[i.saturating_sub(1)];let b=points[i];
    let c=points[i+1];let d=points[(i+2).min(4)];
    0.5*((b*2.)+(-a+c)*q+(a*2.-b*5.+c*4.-d)*q*q+(-a+b*3.-c*3.+d)*q*q*q)
}

fn finger_point(points:&[Vec3;5],widths:&[f32;5],u:f32,angle:f32,contact:bool)->Vec3 {
    let w=u.clamp(0.,1.)*4.;let i=(w.floor() as usize).min(3);let q=w-i as f32;
    let blend=q*q*(3.-2.*q);
    let radius=widths[i]*(1.-blend)+widths[i+1]*blend;
    let end=(u/0.14).clamp(0.,1.);
    let tip=(1.-(1.-end)*(1.-end)).sqrt();
    let tangent=(spline(points,(u+0.002).min(1.))-spline(points,(u-0.002).max(0.))).normalize_or_zero();
    let right=(Vec3::X-tangent*tangent.x).normalize_or_zero();
    let up=tangent.cross(right).normalize_or_zero();
    let dorsal=angle.sin().max(0.);
    // DIP and PIP folds are shallow physical indentations with neighbouring
    // skin rolls; they respond to the practicals even without a painted crease.
    let mut crease=0.;
    for joint in [0.43,0.72] {for offset in [-0.017,0.,0.018] {
        let center=joint+offset+0.008*angle.cos();
        crease+=(-((u-center)/0.0045).powi(2)).exp()*0.0011;
    }}
    let oval=0.69+0.035*(u*PI).sin();
    let dorsal_shape=1.-0.10*dorsal.powi(6);
    let shape=right*angle.cos()+up*angle.sin()*oval*dorsal_shape;
    let mut p=spline(points,u)+shape*radius*tip-up*crease*dorsal.powi(4);
    if contact && p.y<CONTACT {p.y=CONTACT;}
    p
}

fn ring_point(points:&[Vec3;5],widths:&[f32;5],u:f32,angle:f32,contact:bool)->(Vec3,Vec3) {
    let p=finger_point(points,widths,u,angle,contact);
    let along=finger_point(points,widths,(u+0.0008).min(1.),angle,contact)
        -finger_point(points,widths,(u-0.0008).max(0.),angle,contact);
    let around=finger_point(points,widths,u,angle+0.003,contact)
        -finger_point(points,widths,u,angle-0.003,contact);
    // Surface derivatives include the fingertip's axial curvature. Radial-only
    // normals made the previous distal ends look like cut toy cylinders.
    let mut n=around.cross(along).normalize_or_zero();
    if n.length_squared()<0.1 {n=-along.normalize_or_zero();}
    if contact && p.y<=CONTACT+0.00001 {n=-Vec3::Y;}
    (p,n)
}

fn finger(m:&mut Mesh,points:[Vec3;5],widths:[f32;5],nail:bool,contact:bool) {
    let start=m.verts.len() as u32;let rings=80;let sides=40;
    for j in 0..=rings {for i in 0..=sides {
        let u=j as f32/rings as f32;let a=i as f32/sides as f32*TAU;
        let (p,n)=ring_point(&points,&widths,u,a,contact);
        let flush=1.+0.045*(-((u-0.44)/0.08).powi(2)).exp();
        m.verts.push(Vertex::new(p,n,SKIN*vec3(flush,1.,1.),15,i as f32/sides as f32,u,0.));
    }}
    for j in 0..rings {for i in 0..sides {
        let a=start+(j*(sides+1)+i) as u32;let b=a+(sides+1) as u32;
        m.idx.extend([a,a+1,b+1,a,b+1,b]);
    }}
    if nail {
        let point=|x:f32,y:f32| {
            let across=x*2.-1.;
            let width=0.64*(PI*y).sin().max(0.).powf(0.18);
            let (p,n)=ring_point(&points,&widths,0.075+y*0.205,PI*0.5+across*width,contact);
            (p+n*0.0015,n)
        };
        for j in 0..18 {for i in 0..14 {
            let a=point(i as f32/14.,j as f32/18.);
            let b=point((i+1) as f32/14.,j as f32/18.);
            let c=point((i+1) as f32/14.,(j+1) as f32/18.);
            let d=point(i as f32/14.,(j+1) as f32/18.);
            // A short desaturated free edge, rose nail bed and pale proximal moon.
            let (color,mat)=if j<2 {(vec3(0.47,0.38,0.30),21)}
                else if j>14 {(vec3(0.37,0.27,0.22),20)}
                else {(vec3(0.33,0.215,0.17),16)};
            tri(m,[a.0,b.0,c.0],[a.1,b.1,c.1],color,mat);
            tri(m,[a.0,c.0,d.0],[a.1,c.1,d.1],color,mat);
        }}
        // Skin-coloured lateral cuticle, not a bright outline glued onto the tip.
        for side in [0.,1.] {for j in 2..17 {
            let a=point(side,j as f32/18.);let b=point(side,(j+1) as f32/18.);
            tube(m,a.0,b.0,0.0011,SKIN*0.93,15,6);
        }}
    }
}

fn palm_point(u:f32,angle:f32)->Vec3 {
    let centers=[vec3(0.20,0.485,1.22),vec3(0.21,0.505,1.43),
        vec3(0.20,0.505,1.67),vec3(0.18,0.495,1.94),vec3(0.17,0.50,2.21)];
    let widths=[0.22,0.285,0.272,0.205,0.185];
    let w=u.clamp(0.,1.)*4.;let i=(w.floor() as usize).min(3);let q=w-i as f32;
    let width=widths[i]*(1.-q)+widths[i+1]*q;
    let cap=((u/0.10).clamp(0.,1.)*PI*0.5).sin();
    let center=spline(&centers,u);
    let mut p=center+vec3(angle.cos()*width,angle.sin()*0.082,0.)*cap;
    let dorsal=angle.sin().max(0.).powi(4);
    // Four unequal metacarpal heads and the narrow tendons leading to the wrist.
    for (x,z,height) in [(0.025,1.38,0.027),(0.20,1.36,0.030),(0.365,1.43,0.025),(0.475,1.55,0.020)] {
        p.y+=height*(-((p.x-x)/0.067).powi(2)-((p.z-z)/0.090).powi(2)).exp()*dorsal;
        let travel=((p.z-z)/(2.14-z)).clamp(0.,1.);
        let tendon_x=x*(1.-travel)+0.17*travel;
        p.y+=0.007*(-((p.x-tendon_x)/0.021).powi(2)).exp()
            *(PI*travel).sin()*dorsal;
        let fold_z=z+0.055+0.015*((p.x-x)/0.06).powi(2);
        p.y-=0.0014*(-((p.z-fold_z)/0.006).powi(2)-((p.x-x)/0.068).powi(2)).exp()*dorsal;
    }
    return p;
}

fn palm(m:&mut Mesh) {
    let start=m.verts.len() as u32;let rings=72;let sides=64;
    for j in 0..=rings {for i in 0..=sides {
        let u=j as f32/rings as f32;let angle=i as f32/sides as f32*TAU;
        let p=palm_point(u,angle);
        let along=palm_point((u+0.001).min(1.),angle)-palm_point((u-0.001).max(0.),angle);
        let across=palm_point(u,angle+0.003)-palm_point(u,angle-0.003);
        let mut n=across.cross(along).normalize_or_zero();
        if n.length_squared()<0.1 {n=-Vec3::Z;}
        m.verts.push(Vertex::new(p,n,SKIN,22,i as f32/sides as f32,u,0.));
    }}
    for j in 0..rings {for i in 0..sides {
        let a=start+(j*(sides+1)+i) as u32;let b=a+(sides+1) as u32;
        m.idx.extend([a,a+1,b+1,a,b+1,b]);
    }}
}

pub fn build(m:&mut Mesh,t:f32) {
    if !(2.22..4.65).contains(&t) {return;}
    let draw=drawing(t);let arrive=1.-ease(2.22,2.62,t);let depart=ease(3.82,4.65,t);
    let start=m.verts.len();
    // The index is longer and slimmer than the curled neighbours. Its compliant
    // pad is the only part flattened against the existing .3115 trackpad surface.
    finger(m,[vec3(0.,0.347,0.46),vec3(-0.005,0.355,0.67),
        vec3(-0.008,0.397,0.92),vec3(0.005,0.455,1.16),vec3(0.025,0.505,1.40)],
        [0.060,0.065,0.071,0.076,0.084],true,true);
    palm(m);
    for (x,reach,width) in [(0.19,0.96,0.064),(0.355,1.05,0.061),(0.49,1.18,0.050)] {
        finger(m,[vec3(x,0.408,reach+0.16),vec3(x,0.445,reach),
            vec3(x,0.535,reach+0.12),vec3(x,0.55,1.38),vec3(x-0.035,0.505,1.65)],
            [width*0.80,width,width*1.07,width*1.10,width*1.12],true,false);
    }
    finger(m,[vec3(-0.20,0.422,1.32),vec3(-0.285,0.45,1.43),
        vec3(-0.24,0.49,1.59),vec3(-0.13,0.50,1.78),vec3(0.015,0.50,1.88)],
        [0.050,0.065,0.078,0.09,0.11],true,false);
    let cuff=m.verts.len();
    slab(m,Vec3::ZERO,vec3(0.47,0.275,0.28),0.10,0.022,vec3(0.025,0.029,0.035),17);
    transform(m,cuff,Vec3::ZERO,Quat::from_rotation_x(-0.07),vec3(0.17,0.51,2.20));
    ellipsoid(m,vec3(0.17,0.52,3.0),vec3(0.26,0.18,0.95),vec3(0.020,0.026,0.033),17,32);
    for z in [2.10,2.12] {
        tube(m,vec3(-0.025,0.63,z),vec3(0.365,0.63,z),0.0018,vec3(0.05,0.06,0.07),17,6);
    }
    let offset=vec3(-0.55+1.10*draw,0.23*arrive+0.24*depart,
        -arch(draw)*0.72+2.3*arrive+3.1*depart);
    transform(m,start,vec3(0.,CONTACT,0.59),Quat::from_rotation_y(-0.07+0.14*draw),offset);
}
