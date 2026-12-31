//! The launch pad, four hundred metres down the rails. Same world frame as the hall.
use crate::mesh::{Mesh, Rng, hang, mat::*};
use crate::ship::FLOOR;
use glam::{Vec3, vec2, vec3};

/// Point on the ground directly under the engines once the ship stands up.
pub const PAD: Vec3 = vec3(-486.0, FLOOR, 0.0);
pub const TABLE: f32 = 4.4;
pub const ARMS: u32 = 42;
/// Swing arms: height up the ship (metres above the pad), reach.
pub const ARM: [(f32, f32); 4] = [(32.0, 9.0), (25.0, 9.2), (17.0, 9.4), (10.0, 9.4)];
pub const TOWER: Vec3 = vec3(-487.0, FLOOR, -17.5);
const PAINT: [[f32; 3]; 3] = [[0.25, 0.105, 0.070], [0.36, 0.36, 0.34], [0.22, 0.23, 0.24]];

pub fn build(m: &mut Mesh) {
    let mut r = Rng(977);
    let g = |x: f32, y: f32, z: f32| PAD + vec3(x, y, z);
    // Slab with a hole for the flame, and the trench underneath running out both sides.
    m.set(1, GROUND, [0.24, 0.23, 0.215]);
    let hole = vec3(4.6, 0., 3.6);
    for (a, b, c, d) in [(-15f32, -hole.x, -11f32, 11f32), (hole.x, 15., -11., 11.), (-hole.x, hole.x, -11., -hole.z), (-hole.x, hole.x, hole.z, 11.)] { m.block(g(a, TABLE - 1.1, c), g(b, TABLE, d)); }
    for x in [-13f32, -7., 7., 13.] { for z in [-9.5f32, 9.5] { m.block(g(x - 0.8, -0.2, z - 0.8), g(x + 0.8, TABLE - 1.1, z + 0.8)); } }
    m.set(1, GROUND, [0.115, 0.105, 0.095]);
    for s in [-1f32, 1.] {
        m.quad(g(-7., -9., 0.), g(7., -9., 0.), g(7., 0.02, 46. * s), g(-7., 0.02, 46. * s));
        for x in [-7f32, 7.] { m.block(g(x.min(x * 1.12), -9., (6. * s).min(47. * s)), g(x.max(x * 1.12), 0.55, (6. * s).max(47. * s))); }
    }
    // Hardstanding in slabs, with a ring road.
    m.set(1, GROUND, [0.31, 0.30, 0.285]);
    let n = 26; for i in 0..n { for j in 0..n { let (x, z) = (-130. + 10. * i as f32, -130. + 10. * j as f32); if (x + 5.).hypot(z + 5.) > 104. + 14. * r.f() { continue; } if x.abs() < 7.5 && z.abs() < 47. || x == -10. && z.abs() < 47. { if x < -9. { m.quad(g(-10., 0., z), g(-10., 0., z + 10.), g(-7., 0., z + 10.), g(-7., 0., z)); m.quad(g(7., 0., z), g(7., 0., z + 10.), g(10., 0., z + 10.), g(10., 0., z)); } continue; } m.quad(g(x, 0., z), g(x, 0., z + 10.), g(x + 10., 0., z + 10.), g(x + 10., 0., z)); } }
    // Hold-down posts, nozzle surround, handrails on the table.
    m.set(1, METAL, [0.30, 0.28, 0.26]);
    for (x, z) in [(-3.6f32, -4.4f32), (3.6, -4.4), (-3.6, 4.4), (3.6, 4.4)] { m.block(g(x - 0.5, TABLE, z - 0.5), g(x + 0.5, TABLE + 1.4, z + 0.5)); m.bar(g(x, TABLE + 1.2, z), g(x * 0.7, TABLE + 2.0, z * 0.6), 0.3, 0.3, Vec3::Y); }
    // The edge of the table is a working edge: rail in short lengths, water mains with deluge nozzles,
    // stairs, junction boxes and catwalks hung at different depths. No straight line runs the whole way.
    let edges = [(vec3(-15., TABLE, -11.), vec3(15., TABLE, -11.), -Vec3::Z), (vec3(-15., TABLE, 11.), vec3(15., TABLE, 11.), Vec3::Z), (vec3(-15., TABLE, -11.), vec3(-15., TABLE, 11.), -Vec3::X), (vec3(15., TABLE, -11.), vec3(15., TABLE, 11.), Vec3::X)];
    for (a, b, out) in edges {
        let (a, b) = (PAD + a, PAD + b); let len = a.distance(b); let d = (b - a) / len; let mut x = 0.4;
        while x < len - 1.2 {
            let w = r.r(1.4, 4.2).min(len - x); let p = a + d * x; let k = r.f();
            if k < 0.34 { m.set(1, STEEL, [0.115, 0.10, 0.075]); let o = out * r.r(-0.5, 0.1); m.rail(p + o, p + o + d * w * 0.9, Vec3::Y); }
            else if k < 0.62 {
                // A catwalk below the lip, with its own rail and brackets.
                let (e, y) = (r.r(0.9, 2.2), -r.r(0.3, 1.6)); let q = p + Vec3::Y * y; m.set(1, RUBBER, [0.042, 0.040, 0.038]); m.slab(q + out * e * 0.5 + d * w * 0.5, d * w * 0.5, Vec3::Y * 0.05, out * e * 0.5); m.flag = 0;
                m.set(1, STEEL, [0.10, 0.09, 0.07]); m.rail(q + out * e, q + out * e + d * w, Vec3::Y); for u in [0.1f32, 0.9] { m.bar(q + d * w * u - Vec3::Y * 1.6, q + d * w * u + out * e, 0.12, 0.12, d); }
            } else if k < 0.86 {
                m.set(1, RUBBER, [0.050, 0.046, 0.042]); let (h, e) = (r.r(0.3, 1.4), r.r(0.2, 0.7)); m.slab(p + d * w * 0.4 + Vec3::Y * h * 0.5 - out * r.r(0.2, 1.4), d * w * r.r(0.18, 0.4), Vec3::Y * h * 0.5, out * e);
                m.bar(p + d * w * 0.4 + out * 0.3 - Vec3::Y * 3.2, p + d * w * 0.4 + out * 0.3 + Vec3::Y * 0.3, 0.25, 0.4, d);
            }
            if r.f() < 0.55 { m.set(1, RUBBER, [0.06, 0.055, 0.05]); let q = p + d * w * 0.8 - out * 0.9; let pts: Vec<Vec3> = (0..=8).map(|i| { let t = i as f32 / 8.; q + Vec3::Y * 2.6 * (t * 1.5).sin().min(1.) - out * 1.5 * t * t }).collect(); m.tube(&pts, 0.085, 10); }
            x += w + r.r(0., 0.9);
        }
        m.set(1, METAL, [0.13, 0.125, 0.12]); let q = out * 0.55 - Vec3::Y * 0.75; m.tube(&hang(a + q + d * 1.5, b + q - d * 2.5, 0.12, 12), 0.22, 10);
    }
    // Things standing about on the lips of the trench.
    for i in 0..46 { let s = if i % 2 == 0 { 1. } else { -1. }; let z = r.r(12., 45.) * if i % 4 < 2 { 1. } else { -1. }; let x = s * r.r(7.0, 9.6); let (w, h, l) = (r.r(0.1, 0.4), r.r(0.2, 0.9), r.r(0.2, 0.9));
        m.set(1, RUBBER, [0.045, 0.042, 0.038]); let t = r.r(-0.3, 0.3); m.slab(g(x, 0.5 + h * 0.5, z), vec3(w * t.cos(), 0., w * t.sin()), Vec3::Y * h * 0.5, vec3(-l * t.sin(), 0., l * t.cos())); }
    tower(m, &mut r);
    // Light masts, each with a bank of floods aimed at the ship.
    for i in 0..8 {
        let a = 0.42 + i as f32 / 8. * 6.283; let p = PAD + vec3(a.cos(), 0., a.sin()) * if i % 2 == 0 { 62. } else { 84. }; let h = 34.;
        m.set(1, STEEL, PAINT[2]); m.girder(p, p + Vec3::Y * h, 1.4, 1.4, Vec3::X, 20, 0.10);
        let to = (PAD + Vec3::Y * 18. - p - Vec3::Y * h).normalize(); let side = to.cross(Vec3::Y).normalize(); let up = side.cross(to);
        m.bar(p + Vec3::Y * h - side * 2.6, p + Vec3::Y * h + side * 2.6, 0.2, 2.4, up);
        for x in 0..5 { for y in 0..3 { let c = p + Vec3::Y * h + side * (x as f32 - 2.) * 1.05 + up * (y as f32 - 1.) * 0.85 + to * 0.2;
            m.set(1, METAL, [0.3, 0.3, 0.3]); m.lathe(c, to, &[vec2(0., 0.12), vec2(0.25, 0.36), vec2(0.27, 0.36), vec2(0.24, 0.33)], 14);
            m.set(1, LAMP, [1., 0.97, 0.90]); let b = m.verts.len(); m.lathe(c + to * 0.2, to, &[vec2(0., 0.32), vec2(0.03, 0.)], 14); for v in &mut m.verts[b..] { v.uv = [20., 0.]; } } }
    }
    // Propellant farm: white spheres and bullets on legs, lagged pipes on trestles.
    for (x, z, rad) in [(-52f32, 30f32, 5.5f32), (-66., 38., 5.5), (-50., -34., 4.6), (-62., -44., 4.6), (46., -52., 5.2)] {
        let c = g(x, rad + 1.8, z); m.set(1, METAL, [0.66, 0.66, 0.64]);
        m.sheet(40, 20, |u, v| { let (a, b) = (u * 6.2832, v * 3.1416); c + vec3(a.cos() * b.sin(), b.cos(), a.sin() * b.sin()) * rad }, |u, v| vec2(u * 20., v * 10.), |_, _| true, true);
        m.set(1, STEEL, PAINT[1]); for k in 0..8 { let a = k as f32 * 0.785; let d = vec3(a.cos(), 0., a.sin()) * rad * 0.95; m.rod(c + d, c + d - Vec3::Y * (rad + 1.8), 0.16, 8); }
        m.rail(c + vec3(-0.8, rad - 0.1, -0.8), c + vec3(0.8, rad - 0.1, -0.8), Vec3::Y);
    }
    for (x, z) in [(38f32, 34f32), (38., 40.), (38., 46.), (-34., 62.), (-34., 68.)] { m.set(1, METAL, [0.6, 0.6, 0.58]); m.lathe(g(x - 8., 2.6, z), Vec3::X, &[vec2(0., 0.), vec2(0.4, 1.1), vec2(1.4, 1.7), vec2(14.6, 1.7), vec2(15.6, 1.1), vec2(16., 0.)], 28); for d in [-5f32, 5.] { m.set(1, STEEL, PAINT[1]); m.block(g(x + d - 0.3, 0., z - 1.4), g(x + d + 0.3, 1.6, z + 1.4)); } }
    let runs = [[(-52f32, 30f32), (-24., 30.), (-24., 13.)], [(-50., -34.), (-26., -34.), (-26., -13.)], [(46., -52.), (24., -52.), (24., -14.)], [(38., 40.), (22., 40.), (22., 13.)], [(-34., 65.), (-20., 65.), (-20., 14.)]];
    for (i, run) in runs.iter().enumerate() { for k in 0..5 { let o = 0.55 * k as f32; let y = 2.3 + 0.3 * (k % 2) as f32; m.set(1, METAL, [[0.62, 0.62, 0.6], [0.4, 0.28, 0.12], [0.5, 0.5, 0.5]][(i + k) % 3]);
        let p: Vec<Vec3> = run.iter().map(|q| g(q.0 + o, y, q.1 + o)).collect(); for w in p.windows(2) { m.rod(w[0], w[1], 0.10 + 0.05 * (k % 3) as f32, 10); }
        if k == 0 { m.set(1, STEEL, PAINT[2]); for w in p.windows(2) { let c = (w[0].distance(w[1]) / 4.) as i32; for j in 0..=c { let q = w[0].lerp(w[1], j as f32 / c as f32); m.bar(q - Vec3::Y * y, q + Vec3::Y * 0.1, 0.14, 0.14, Vec3::X); } } } } }
    // Low buildings, trucks with their lights on, fence, poles, cable drums: the size of people.
    for _ in 0..26 { let a = r.r(0., 6.28); let d = r.r(56., 128.); let (x, z) = (a.cos() * d, a.sin() * d); if z.abs() < 9. || x.abs() < 10. { continue; }
        let (w, h, l) = (r.r(2., 6.), r.r(2.4, 5.), r.r(3., 11.)); m.set(1, GROUND, [0.34, 0.33, 0.31]); m.block(g(x - w, 0., z - l), g(x + w, h, z + l)); m.set(1, METAL, [0.3, 0.3, 0.3]); m.block(g(x - w * 0.4, h, z - 0.8), g(x + w * 0.2, h + 0.9, z + 0.8));
        m.set(1, LAMP, [1., 0.78, 0.45]); let b = m.verts.len(); m.block(g(x + w, h - 0.7, z - 0.3), g(x + w + 0.1, h - 0.4, z + 0.3)); for v in &mut m.verts[b..] { v.uv = [21., 0.]; } }
    for i in 0..13 { let a = r.r(0., 6.28); let d = r.r(26., 60.); let (x, z) = (a.cos() * d, a.sin() * d); let t = r.r(0., 3.1); if x < 12. || z.abs() < 8. { continue; } let (f, s) = (vec3(t.cos(), 0., t.sin()), vec3(-t.sin(), 0., t.cos())); let c = g(x, 0., z);
        m.set(1, METAL, [[0.32, 0.31, 0.28], [0.13, 0.16, 0.13], [0.30, 0.15, 0.09]][i % 3]); m.slab(c + Vec3::Y * 1.9 - f * 0.6, f * 2.6, Vec3::Y * 1.0, s * 1.2); m.slab(c + Vec3::Y * 1.7 + f * 2.9, f * 0.85, Vec3::Y * 0.9, s * 1.15);
        m.set(1, RUBBER, [0.03, 0.03, 0.03]); for (u, v) in [(-2.2f32, -1.1f32), (-2.2, 1.1), (-1., -1.1), (-1., 1.1), (2.8, -1.1), (2.8, 1.1)] { m.cylinder(c + f * u + s * (v - 0.15) + Vec3::Y * 0.52, c + f * u + s * (v + 0.15) + Vec3::Y * 0.52, 0.52, 14); }
        m.set(1, LAMP, [1., 0.93, 0.8]); let b = m.verts.len(); for q in [-0.8f32, 0.8] { m.slab(c + f * 3.77 + s * q + Vec3::Y * 1.1, f * 0.02, Vec3::Y * 0.12, s * 0.16); } for v in &mut m.verts[b..] { v.uv = [21., 0.]; } }
    m.set(1, STEEL, PAINT[1]); for i in 0..0 { let a = i as f32 / 120. * 6.283; let p = PAD + vec3(a.cos(), 0., a.sin()) * 134.; if p.z.abs() < 8. { continue; } m.rod(p, p + Vec3::Y * 2.4, 0.04, 5); }
    // Lamps along the track from the hall.
    for i in 0..22 { let x = -96. - 14.5 * i as f32; for z in [-9.5f32, 9.5] { let side = if z < 0. { 46 } else { 47 }; let p = vec3(x, FLOOR, z); m.set(side, STEEL, PAINT[2]); m.rod(p, p + Vec3::Y * 6.2, 0.05, 8); m.rod(p + Vec3::Y * 6.2, p + vec3(0., 6.6, -z.signum() * 1.4), 0.035, 6);
        m.set(side, LAMP, [1., 0.80, 0.50]); let b = m.verts.len(); m.block(p + vec3(-0.16, 6.52, -z.signum() * 1.4 - 0.3), p + vec3(0.16, 6.60, -z.signum() * 1.4 + 0.3)); for v in &mut m.verts[b..] { v.uv = [21., 0.]; } } }
    scrub(m, &mut r);
    // Concrete ties and ballast edge under the rails.
    m.set(1, GROUND, [0.27, 0.235, 0.19]); m.quad(vec3(-560., FLOOR + 0.01, -7.4), vec3(-560., FLOOR + 0.01, 7.4), vec3(-84., FLOOR + 0.01, 7.4), vec3(-84., FLOOR + 0.01, -7.4));
    m.set(1, GROUND, [0.24, 0.215, 0.18]); for i in 0..620 { let x = -84. - 0.62 * i as f32; m.block(vec3(x - 0.13, FLOOR - 0.05, -6.2), vec3(x + 0.13, FLOOR + 0.03, 6.2)); }
}

fn tower(m: &mut Mesh, r: &mut Rng) {
    let (w, h) = (3.4f32, 50f32); let t = |x: f32, y: f32, z: f32| TOWER + vec3(x, y, z);
    m.set(1, STEEL, PAINT[0]);
    for (x, z) in [(-w, -w), (w, -w), (w, w), (-w, w)] { m.ibeam(t(x, 0., z), t(x, h, z), 0.5, 0.5, Vec3::X); }
    let floors = 13; let dy = h / floors as f32;
    for i in 0..=floors {
        let y = dy * i as f32; m.set(1, STEEL, PAINT[0]);
        for (a, b) in [((-w, -w), (w, -w)), ((w, -w), (w, w)), ((w, w), (-w, w)), ((-w, w), (-w, -w))] {
            m.ibeam(t(a.0, y, a.1), t(b.0, y, b.1), 0.26, 0.36, Vec3::Y);
            if i < floors { let c = ((a.0 + b.0) * 0.5, (a.1 + b.1) * 0.5); m.bar(t(a.0, y, a.1), t(c.0, y + dy, c.1), 0.16, 0.16, Vec3::Y); m.bar(t(b.0, y, b.1), t(c.0, y + dy, c.1), 0.16, 0.16, Vec3::Y); }
        }
        if i == 0 { continue; }
        m.set(1, STEEL, [0.24, 0.22, 0.20]); m.flag = 256; m.block(t(-w - 1.2, y, -w - 1.2), t(w + 1.2, y + 0.05, w + 1.2)); m.flag = 0;
        m.set(1, STEEL, [0.30, 0.235, 0.11]); let q = w + 1.2; for (a, b) in [((-q, -q), (q, -q)), ((q, -q), (q, q)), ((q, q), (-q, q)), ((-q, q), (-q, -q))] { m.rail(t(a.0, y + 0.05, a.1), t(b.0, y + 0.05, b.1), Vec3::Y); }
        // Stairs, zigzag up the side away from the ship.
        m.set(1, STEEL, PAINT[2]); let s = if i % 2 == 0 { 1. } else { -1. }; m.bar(t(-2.4 * s, y - dy, -w - 0.5), t(2.4 * s, y, -w - 0.5), 0.7, 0.08, Vec3::Y);
        // A lamp at each corner of each landing.
        for (x, z) in [(q, q), (-q, q), (-q, -q)] { m.set(1, LAMP, [1., 0.82, 0.55]); let b = m.verts.len(); m.block(t(x - 0.12, y - 0.32, z - 0.12), t(x + 0.12, y - 0.12, z + 0.12)); for v in &mut m.verts[b..] { v.uv = [21., 0.]; } }
        for _ in 0..3 { let (x, z) = (r.r(-2.6, 2.6), r.r(-2.6, 2.6)); let k = r.r(0.25, 0.6); m.set(1, STEEL, PAINT[1]); m.block(t(x - k, y + 0.05, z - k), t(x + k, y + 0.05 + 2. * k, z + k)); }
    }
    for k in 0..7 { m.set(1, METAL, [[0.6, 0.6, 0.58], [0.45, 0.42, 0.36]][k % 2]); let x = -1.8 + 0.6 * k as f32; m.rod(t(x, 0., w + 0.45), t(x, h - 3. - 2. * k as f32, w + 0.45), 0.09 + 0.05 * (k % 3) as f32, 10); }
    m.set(1, STEEL, PAINT[0]); m.girder(t(0., h, 0.), t(0., h + 13., 0.), 1.0, 1.0, Vec3::X, 9, 0.09); m.rod(t(0., h + 13., 0.), t(0., h + 19., 0.), 0.05, 6);
    // Swing arms, one part each, hinged on the tower corner nearest the ship.
    for (i, &(y, reach)) in ARM.iter().enumerate() {
        let part = ARMS + i as u32; let a = t(1.0, y, w + 0.8); let b = a + Vec3::Z * reach;
        m.set(part, STEEL, PAINT[0]); m.girder(a, b, 1.7, 2.2, Vec3::Y, 7, 0.11);
        m.set(part, STEEL, [0.24, 0.22, 0.20]); m.flag = 256; m.block(a + vec3(-0.8, -1.05, 0.), b + vec3(0.8, -1.0, 0.)); m.flag = 0;
        for k in 0..5 { m.set(part, METAL, [[0.62, 0.62, 0.6], [0.12, 0.12, 0.12]][k % 2]); let o = vec3(-0.7 + 0.35 * k as f32, 1.35, 0.); m.tube(&hang(a + o, b + o + vec3(0., -0.3, 0.9), 0.35, 14), 0.07 + 0.03 * (k % 3) as f32, 10); }
        m.set(part, METAL, [0.5, 0.48, 0.44]); m.block(b + vec3(-0.9, -0.9, 0.), b + vec3(0.9, 0.9, 0.5)); m.set(part, RUBBER, [0.05, 0.05, 0.05]); m.block(b + vec3(-0.7, -0.7, 0.5), b + vec3(0.7, 0.7, 0.95));
        m.set(part, LAMP, [1., 0.82, 0.55]); let c = m.verts.len(); m.block(b + vec3(-0.1, 1.1, -0.4), b + vec3(0.1, 1.25, -0.1)); for v in &mut m.verts[c..] { v.uv = [21., 0.]; }
    }
}

/// Dry grass and wormwood, thickest beside the track, all leaning with the wind. Part 48, ground level at zero.
fn scrub(m: &mut Mesh, r: &mut Rng) {
    for i in 0..15000 {
        let near = r.f().powf(2.2); let z = (7.3 + 150. * near) * if i % 2 == 0 { 1. } else { -1. }; let x = r.r(-590., -88.);
        if (x - PAD.x).hypot(z) < 121. { continue; }
        // It grows in drifts.
        let drift = (x * 0.043 + (z * 0.09).sin() * 2.).sin() * (z * 0.061 + x * 0.013).cos(); if r.f() > 0.55 + 0.5 * drift { continue; }
        let bush = r.f() < 0.09; let (blades, h, spread) = if bush { (30, r.r(0.45, 1.0), 0.55) } else { (7, r.r(0.16, 0.48), 0.20) }; let k = r.f();
        let tint = if bush { [0.10 + 0.05 * k, 0.095 + 0.04 * k, 0.062 + 0.03 * k] } else { [0.27 + 0.10 * k, 0.215 + 0.08 * k, 0.125 + 0.05 * k] }; m.set(48, CLOTH, tint);
        for _ in 0..blades {
            let a = r.r(0., 6.283); let q = r.f().sqrt() * spread; let (c, s) = (a.cos(), a.sin()); let foot = vec3(x + c * q, 0., z + s * q); let h = h * r.r(0.6, 1.1);
            let tip = foot + vec3(c * h * 0.42, h, s * h * 0.42 + h * 0.30); let w = vec3(-s, 0., c) * r.r(0.012, 0.030) * if bush { 1.8 } else { 1. };
            let n = vec3(c * 0.35, 0.9, s * 0.35).normalize(); let i = [m.vert(foot - w, n, vec2(0., 0.)), m.vert(foot + w, n, vec2(0., 0.)), m.vert(tip, n, vec2(0., 0.))]; m.tri(i[0], i[1], i[2]);
        }
    }
}
