//! Purpose-built mineral bed: shadow-casting coarse grains over the shader's
//! continuous fine mineral substrate, with retained grit and displaced crumbs.
use crate::mesh::{Mesh, Vertex};
use glam::{vec2, vec3, Quat, Vec2, Vec3};
use std::f32::consts::TAU;
use super::{curve, curve_side};

pub(super) fn random(seed: u32) -> f32 {
    let mut a = seed.wrapping_mul(747796405).wrapping_add(2891336453);
    a = ((a >> ((a >> 28) + 4)) ^ a).wrapping_mul(277803737);
    ((a >> 22) ^ a) as f32 / u32::MAX as f32
}

pub(super) fn vertex(m: &mut Mesh, p: Vec3, n: Vec3, c: Vec3, mat: u8, uv: Vec2) {
    m.verts.push(Vertex::new(p, n, c, mat, uv.x, uv.y, 0.));
}

pub(super) fn triangle(m: &mut Mesh, points: [Vec3; 3], outward: Vec3,
    c: Vec3, mat: u8, uv: [Vec2; 3]) {
    let mut n = (points[1] - points[0]).cross(points[2] - points[0]).normalize_or_zero();
    if n.dot(outward) < 0. { n = -n; }
    let k = m.verts.len() as u32;
    for i in 0..3 { vertex(m, points[i], n, c, mat, uv[i]); }
    m.idx.extend_from_slice(&[k, k + 1, k + 2]);
}

fn ground(m: &mut Mesh, xmin: f32, xmax: f32, zmin: f32, zmax: f32, nx: usize, nz: usize) {
    let k = m.verts.len() as u32;
    for j in 0..=nz { for i in 0..=nx {
        let p = vec3(xmin + (xmax-xmin)*i as f32/nx as f32, 0.,
            zmin + (zmax-zmin)*j as f32/nz as f32);
        vertex(m, p, Vec3::Y, vec3(0.62, 0.535, 0.405), 1, Vec2::ZERO);
    }}
    for j in 0..nz { for i in 0..nx {
        let a = k + (j*(nx+1)+i) as u32;
        let b = a + (nx+1) as u32;
        m.idx.extend_from_slice(&[a, b, a+1, a+1, b, b+1]);
    }}
}

fn grain(m: &mut Mesh, p: Vec3, size: f32, seed: u32, c: Vec3, mat: u8) {
    // One quantized pivot per grain, decoded identically for all its vertices.
    let uv = vec2(p.x / 0.4 + 0.5, p.z / 0.4 + 0.5);
    let angle = random(seed+1)*TAU;
    let tall = size * (0.46 + 0.42*random(seed+2));
    let sides = 6;
    let point = |ring: usize, j: usize| {
        let a = angle + (j%sides) as f32 * TAU / sides as f32;
        let radius = size * [0.78, 1., 0.49][ring]
            * (0.82 + 0.28*random(seed+3+(j%sides) as u32));
        p + vec3(a.cos()*radius, [-0.13, 0.15, 0.88][ring]*tall,
            a.sin()*radius*(0.72+0.35*random(seed+17)))
    };
    for j in 0..sides {
        for ring in 0..2 {
            let q = [point(ring,j), point(ring,j+1), point(ring+1,j+1), point(ring+1,j)];
            let out = (q[0]+q[1]+q[2]+q[3])*0.25-p;
            triangle(m, [q[0],q[1],q[2]], out, c, mat, [uv;3]);
            triangle(m, [q[0],q[2],q[3]], out, c, mat, [uv;3]);
        }
        triangle(m, [point(2,j),point(2,j+1),p+Vec3::Y*tall], Vec3::Y, c, mat, [uv;3]);
    }
}

pub(super) fn build(m: &mut Mesh) {
    ground(m,-0.13,0.13,-0.08,0.08,520,320);
    // Coarse continuation beyond the macro set; shared boundary coordinates
    // keep the horizon continuous without tessellating unseen metres of sand.
    ground(m,-0.13,0.13,-1.,-0.08,520,32);
    ground(m,-0.13,0.13,0.08,1.,520,32);
    ground(m,-1.,-0.13,-1.,1.,24,160);
    ground(m,0.13,1.,-1.,1.,24,160);
    for i in 0..42000_u32 {
        let seed = 1000+i*23;
        let mut p;
        let size;
        if i < 20000 {
            p = vec3((random(seed)-0.5)*0.248,0.,(random(seed+1)-0.5)*0.148);
            size = 0.000095+random(seed+2).powf(2.8)*0.00036;
        } else if i < 36000 {
            let u = random(seed);
            p = curve(u)+curve_side(u)*((random(seed+1)-0.5)*0.028);
            size = 0.000075+random(seed+2).powf(2.)*0.00023;
        } else {
            // Damp crumbs start inside the contact band and are pushed into
            // uneven banks by the same arrival clock as the finer minerals.
            let u = random(seed);
            let side = if random(seed+1)>0.5 {1.} else {-1.};
            p = curve(u)+curve_side(u)*side*(0.0014+0.0025*random(seed+3));
            size = 0.00011+random(seed+2).powf(2.)*0.00031;
        }
        p.y = size*0.08;
        let r = random(seed+5);
        let tint = if r<0.27 { vec3(0.79,0.74,0.61) }
            else if r<0.43 { vec3(0.59,0.45,0.365) }
            else if r<0.49 { vec3(0.25,0.245,0.22) }
            else { vec3(0.66,0.54,0.345)*(0.82+0.27*random(seed+8)) };
        // One quarter stays crushed into the groove; a real finger does not
        // vacuum every last mineral from a perfectly clean strip.
        let mat = if r>0.95 {3} else if random(seed+12)<0.24 {8} else {2};
        grain(m,p,size,seed+9,tint,mat);
    }
}

/// Match the original forge hero's habit at 1:100 scale. The two cap tips are
/// included in support/framing, preserving its angular silhouette at the join.
pub(super) fn crystal_points() -> [Vec3; 47] {
    std::array::from_fn(|i| {
        if i==45 { return vec3(0.,-1.16*0.0013,0.); }
        if i==46 { return vec3(0.,1.21*0.0013,0.); }
        let ring = i/9;
        let j = i%9;
        let (y,scale) = [(-1.08,0.20),(-0.63,0.74),(-0.12,1.),(0.52,0.80),(1.12,0.31)][ring];
        let angle = j as f32*TAU/9.+(ring as f32*0.17).sin()*0.08;
        let radius = 0.0013*scale*(0.9+0.14*(j as f32*7.13+ring as f32).sin());
        vec3(radius*angle.cos()+y*0.0013*0.13,y*0.0013,
            radius*angle.sin()+0.0013*0.09*(ring as f32).sin())
    })
}

pub(super) fn hero(m: &mut Mesh, center: Vec3, rotation: Quat) {
    let local = crystal_points();
    let p: [Vec3;47] = std::array::from_fn(|i| center+rotation*local[i]);
    // Store rest-space position in raw RGB for a continuous volumetric core;
    // material 6 decodes this instead of using RGB as a flat amber paint.
    let emit = |m:&mut Mesh, ids:[usize;3], out:Vec3| {
        let mut n=(p[ids[1]]-p[ids[0]]).cross(p[ids[2]]-p[ids[0]]).normalize_or_zero();
        if n.dot(out)<0. {n = -n;}
        let k=m.verts.len() as u32;
        for i in ids {
            let packed=local[i]/vec3(0.0032,0.0036,0.0032)+Vec3::splat(0.5);
            vertex(m,p[i],n,packed,6,vec2(packed.x,packed.y));
        }
        m.idx.extend_from_slice(&[k,k+1,k+2]);
    };
    for ring in 0..4 { for j in 0..9 {
        let a = ring*9+j; let b = ring*9+(j+1)%9;
        let c = b+9; let d = a+9;
        let out = (p[a]+p[b]+p[c]+p[d])*0.25-center;
        emit(m,[a,b,c],out);
        emit(m,[a,c,d],out);
    }}
    for ring in [0,4] { for j in 0..9 {
        let ids = [ring*9+j,ring*9+(j+1)%9,if ring==0 {45} else {46}];
        let out = rotation * Vec3::Y * if ring==0 {-1.} else {1.};
        emit(m,ids,out);
    }}
}
