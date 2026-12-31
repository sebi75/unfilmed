//! An articulated index finger, partial palm and two curled adjacent digits.
//! The distal pad has physical whorl relief; the parent hand exits the frame.
use crate::mesh::Mesh;
use glam::{vec2, vec3, Vec3};
use std::f32::consts::{FRAC_PI_2, PI, TAU};
use super::{base, curve, ease, geometry::{vertex, triangle}, progress, relief};

const TIP: f32 = 0.0082;
const WIDTH: f32 = 0.0073;
const DEPTH: f32 = 0.0057;

fn profile(s: f32) -> (f32, f32) {
    if s < 0. {
        let r = (1.-(s/TIP).powi(2)).max(0.).sqrt();
        (WIDTH*r,DEPTH*r)
    } else {
        let distal = (-((s-0.018)/0.0038).powi(2)).exp();
        let proximal = (-((s-0.040)/0.0055).powi(2)).exp();
        let neck = (-((s-0.029)/0.006).powi(2)).exp();
        let palm = ease(0.046,0.077,s);
        (WIDTH*(1.-0.13*ease(0.,0.014,s)+0.13*distal+0.24*proximal-0.09*neck)+0.022*palm,
            DEPTH*(1.-0.12*ease(0.,0.012,s)+0.16*distal+0.31*proximal)+0.0048*palm)
    }
}

fn sculpt(s: f32, angle: f32) -> Vec3 {
    let (rx,ry) = profile(s);
    let x = rx*angle.cos();
    let pad = (1.-ease(0.004,0.019,s))*ease(0.05,0.8,-angle.sin());
    let wx = x*1.10;
    let wz = (s+0.003)*0.82;
    let radius = (wx*wx+wz*wz+0.00000003).sqrt();
    let phase = radius*19000.+0.45*(wz.atan2(wx)*2.).sin();
    let ridge = 0.000032*phase.cos()*pad;
    let dorsal = angle.sin().max(0.);
    let volar = (-angle.sin()).max(0.);
    let bow = 0.0012*(x/WIDTH).powi(2);
    let crease = 0.00017*(-((s-0.018-bow)/0.00048).powi(2)).exp()
        +0.00012*(-((s-0.0205-bow)/0.00038).powi(2)).exp()
        +0.00016*(-((s-0.039-bow)/0.00055).powi(2)).exp();
    let wrinkle = 0.000065*(s*8700.+1.6*(x*900.).sin()).sin()
        * (-((s-0.040)/0.004).powi(2)).exp()*dorsal*dorsal;
    let tendon = 0.00060*(-(x/0.0022).powi(2)).exp()
        * ease(0.024,0.037,s)*(1.-ease(0.055,0.078,s))*dorsal*dorsal;
    let bend = 0.0017*ease(0.007,0.029,s)-0.0023*ease(0.041,0.059,s);
    vec3(x+0.0007*ease(0.018,0.046,s),
        (ry+ridge-crease*(0.5+0.5*volar)+wrinkle)*angle.sin()+bend+tendon,s)
}

pub(super) fn build(m: &mut Mesh, t: f32) {
    let contact = curve(progress(t));
    let release = ease(3.58,4.12,t);
    let axis = vec3(0.10,0.66,0.75).normalize();
    let right = Vec3::Y.cross(axis).normalize();
    let up = axis.cross(right).normalize();
    let min_height = ((DEPTH*up.y).powi(2)+(TIP*axis.y).powi(2)).sqrt();
    let bottom = up*(-DEPTH.powi(2)*up.y/min_height)
        + axis*(-TIP.powi(2)*axis.y/min_height);
    let pressure = ease(0.,0.28,t)*(1.-release);
    let offset = contact-bottom+vec3(0.,base(contact)-0.00086*pressure,0.)
        + vec3(0.006*release,0.032*release+0.00045*(1.-ease(0.,0.18,t)),0.16*release);
    let world = |local:Vec3| offset+right*local.x+up*local.y+axis*local.z;
    let deform = |local:Vec3| {
        let mut p = world(local);
        // A compressed wet pad rests on the actual evolving trough. Flatten
        // the last 60 microns smoothly instead of driving a sphere through it.
        if pressure>0. {
            let floor = relief(p,t)+0.000015;
            let delta = p.y-floor;
            p.y = floor+0.5*(delta+(delta*delta+0.0000000036).sqrt());
        }
        p
    };
    let ring_s = |i:usize| {
        if i<=64 { -TIP*(i as f32/64.*FRAC_PI_2).cos() }
        else if i<=192 { (i-64) as f32/128.*0.080 }
        else { 0.080+(i-192) as f32/16.*0.160 }
    };
    const AROUND: usize = 192;
    const RINGS: usize = 208;
    let k = m.verts.len() as u32;
    for i in 0..=RINGS { for j in 0..=AROUND {
        let s = ring_s(i);
        let a = j as f32/AROUND as f32*TAU;
        let local = sculpt(s,a);
        let p = deform(local);
        let ds = deform(sculpt((s+0.000025).min(0.24),a))
            -deform(sculpt((s-0.000025).max(-TIP+0.0000001),a));
        let da = deform(sculpt(s,a+0.002))-deform(sculpt(s,a-0.002));
        let mut n = da.cross(ds).normalize_or_zero();
        let outward = right*local.x+up*local.y;
        if n.dot(outward)<0. {n = -n;}
        if n.length_squared()<0.1 { n = -axis; }
        let tint = vec3(0.57,0.355,0.295)*(1.+0.018*(s*750.).sin());
        vertex(m,p,n,tint,4,vec2(local.x/0.022+0.5,(s+0.009)/0.25));
    }}
    for i in 0..RINGS { for j in 0..AROUND {
        let a = k+(i*(AROUND+1)+j) as u32;
        let b = a+(AROUND+1) as u32;
        if i>0 {m.idx.extend_from_slice(&[a,a+1,b]);}
        m.idx.extend_from_slice(&[a+1,b+1,b]);
    }}

    // Two curled adjacent digits emerge from the same metacarpal mass, with
    // closed rounded tips tucked beneath it. Their roots overlap inside the
    // palm; this is a partial human hand, never an isolated capped cylinder.
    for digit in 0..2 {
        let dx = digit as f32*0.014;
        let controls = [vec3(-0.010-dx,-0.0005,0.070+dx*0.3),
            vec3(-0.024-dx,0.003,0.047+dx*0.4),
            vec3(-0.024-dx,-0.015,0.022+dx*0.7),
            vec3(-0.016-dx,-0.016,0.047+dx*0.6)];
        let centerline = |u:f32| {
            let v=1.-u;
            controls[0]*v*v*v+controls[1]*3.*v*v*u+controls[2]*3.*v*u*u+controls[3]*u*u*u
        };
        let dk=m.verts.len() as u32;
        const LONG:usize=88;
        const ROUND:usize=64;
        for i in 0..=LONG { for j in 0..=ROUND {
            let u=i as f32/LONG as f32;
            let a=j as f32/ROUND as f32*TAU;
            let along=(centerline((u+0.001).min(1.))-centerline((u-0.001).max(0.))).normalize();
            let across=along.cross(Vec3::X).normalize();
            let other=along.cross(across);
            let normal=across*a.cos()+other*a.sin();
            let cap=(1.-ease(0.80,1.,u)).sqrt();
            let radius=(0.0065-digit as f32*0.0006)*(1.+0.13*(-((u-0.42)/0.12).powi(2)).exp())*cap;
            let crease=0.00013*(-((u-0.45)/0.018).powi(2)).exp();
            let local=centerline(u)+normal*(radius-crease*cap);
            let wn=(right*normal.x+up*normal.y+axis*normal.z).normalize();
            vertex(m,world(local),wn,vec3(0.55,0.335,0.285),9,vec2(j as f32/ROUND as f32,u));
        }}
        for i in 0..LONG { for j in 0..ROUND {
            let a=dk+(i*(ROUND+1)+j) as u32; let b=a+(ROUND+1) as u32;
            m.idx.extend_from_slice(&[a,a+1,b,a+1,b+1,b]);
        }}
    }

    // Convex nail plate with a real free edge, sidewall depth and cuticle rim.
    let nk = m.verts.len() as u32;
    const NAIL_LONG: usize = 56;
    const NAIL_WIDE: usize = 32;
    let nail_local = |u:f32,v:f32| {
        let s=-0.0053+v*0.0162+0.00035*(u*2.-1.).powi(2);
        let width=0.0052*(0.62+0.38*(PI*v).sin().max(0.).sqrt());
        let x=(u*2.-1.)*width;
        let (rx,ry)=profile(s);
        let y=ry*(1.-(x/rx).powi(2)).max(0.).sqrt()+0.00022
            +0.00013*(PI*u).sin()*(PI*v).sin()
            +0.0017*ease(0.007,0.029,s);
        vec3(x,y,s)
    };
    for i in 0..=NAIL_LONG { for j in 0..=NAIL_WIDE {
        let v = i as f32/NAIL_LONG as f32;
        let u = j as f32/NAIL_WIDE as f32;
        let local=nail_local(u,v);
        let du=world(nail_local((u+0.001).min(1.),v))-world(nail_local((u-0.001).max(0.),v));
        let dv=world(nail_local(u,(v+0.001).min(1.)))-world(nail_local(u,(v-0.001).max(0.)));
        let n=dv.cross(du).normalize_or_zero();
        vertex(m,world(local),n,vec3(0.69,0.445,0.405),5,vec2(u,v));
    }}
    for i in 0..NAIL_LONG { for j in 0..NAIL_WIDE {
        let a = nk+(i*(NAIL_WIDE+1)+j) as u32;
        let b = a+(NAIL_WIDE+1) as u32;
        m.idx.extend_from_slice(&[a,a+1,b,a+1,b+1,b]);
    }}
    // Close all plate edges. The distal ivory wall catches a tiny highlight;
    // the proximal and lateral lips disappear into the cuticle, not open air.
    for edge in 0..4 { for j in 0..64 {
        let parameter=|q:f32| match edge {0=>vec2(q,0.),1=>vec2(1.,q),2=>vec2(1.-q,1.),_=>vec2(0.,1.-q)};
        let ua=parameter(j as f32/64.); let ub=parameter((j+1) as f32/64.);
        let a=nail_local(ua.x,ua.y); let b=nail_local(ub.x,ub.y);
        let p=[world(a),world(b),world(b-Vec3::Y*0.00023),world(a-Vec3::Y*0.00023)];
        let outward=right*(a.x+b.x)+axis*(a.z+b.z-0.005);
        let tint=if edge==0 {vec3(0.87,0.81,0.67)} else {vec3(0.60,0.37,0.31)};
        triangle(m,[p[0],p[1],p[2]],outward,tint,5,[ua,ub,ub]);
        triangle(m,[p[0],p[2],p[3]],outward,tint,5,[ua,ub,ua]);
        if edge!=0 {
            let ck=m.verts.len() as u32;
            for point in [a,b] {for k in 0..8 {
                let theta=k as f32/8.*TAU;
                let tangent=(b-a).normalize();
                let side=tangent.cross(Vec3::Y).normalize();
                let normal=side*theta.cos()+Vec3::Y*theta.sin();
                let local=point-Vec3::Y*0.00011+normal*0.00019;
                let wn=(right*normal.x+up*normal.y+axis*normal.z).normalize();
                vertex(m,world(local),wn,vec3(0.63,0.385,0.315),4,
                    vec2(local.x/0.022+0.5,(local.z+0.009)/0.25));
            }}
            for k in 0..8_u32 {
                let next=(k+1)%8;
                m.idx.extend_from_slice(&[ck+k,ck+next,ck+8+k,ck+next,ck+8+next,ck+8+k]);
            }
        }
    }}
}
