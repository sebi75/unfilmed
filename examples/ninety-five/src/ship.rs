//! The orbiter. Ship frame: +x out of the nose, +y dorsal, +z starboard, metres, nose tip at the origin.
use crate::mesh::{Mesh, Rng, frame, mat::*};
use glam::{Vec2, Vec3, vec2, vec3};
use std::f32::consts::{PI, TAU};

pub const FLOOR: f32 = -6.0;
pub const TAIL: f32 = 34.0;

fn step(a: f32, b: f32, x: f32) -> f32 { crate::smooth(a, b, x) }
fn bow(s: f32, l: f32) -> f32 { let u = 1. - s.min(l) / l; (1. - u * u).max(0.).sqrt() }

// These four are repeated in g.wgsl for the dust and frost that hug the hull.
pub fn half(s: f32) -> f32 { 2.75 * bow(s, 10.) }
pub fn top(s: f32) -> f32 { -0.95 + 1.5 * bow(s, 5.5) + 1.72 * step(3.55, 6.7, s) + 0.33 * step(6.2, 11., s) }
pub fn belly(s: f32) -> f32 { -0.95 - 1.25 * bow(s, 6.) }
pub fn mid(s: f32) -> f32 { -0.95 + 0.75 * step(0., 10., s) }

/// Point on the skin at station s (metres aft of the nose) and angle th from the dorsal line.
pub fn hull(s: f32, th: f32) -> Vec3 {
    let (sn, cs) = th.sin_cos();
    let e = if cs >= 0. { 2. / (2.05 + 0.45 * step(6., 11., s)) } else { 2. / (2. + 2.2 * step(0.5, 9., s)) };
    let (y, h) = (mid(s), if cs >= 0. { top(s) - mid(s) } else { mid(s) - belly(s) });
    vec3(-s, y + h * cs.signum() * cs.abs().powf(e), half(s) * sn.signum() * sn.abs().powf(e))
}
pub fn normal(s: f32, th: f32) -> Vec3 {
    let e = 0.004;
    let n = (hull(s, th + e) - hull(s, th - e)).cross(hull(s + e, th) - hull((s - e).max(0.), th)).normalize_or(Vec3::X);
    if n.dot(hull(s, th) - vec3(-s, mid(s), 0.)) < 0. { -n } else { n }
}
fn on(s: f32, t: f32, off: f32) -> Vec3 { hull(s, t) + normal(s, t) * off }

/// Cockpit panes as corners in (station, angle): lower-inner, lower-outer, upper-outer, upper-inner.
pub const PANES: [[[f32; 2]; 4]; 4] = [
    [[4.02, 0.055], [4.12, 0.60], [5.12, 0.47], [5.20, 0.045]],
    [[4.16, 0.70], [4.55, 1.05], [5.40, 0.86], [5.16, 0.555]],
    [[4.68, 1.10], [5.55, 1.20], [5.90, 0.98], [5.52, 0.90]],
    [[6.30, 0.10], [6.30, 0.42], [7.00, 0.40], [7.00, 0.10]],
];
fn pane(q: &[[f32; 2]; 4], u: f32, v: f32, side: f32) -> Vec2 {
    let c = q.map(Vec2::from); let p = c[0].lerp(c[1], u).lerp(c[3].lerp(c[2], u), v); vec2(p.x, p.y * side)
}
fn inside(s: f32, th: f32) -> bool {
    let p = vec2(s, th.abs());
    PANES.iter().any(|q| {
        let e: Vec<f32> = (0..4).map(|i| { let (a, b) = (Vec2::from(q[i]), Vec2::from(q[(i + 1) % 4])); (b - a).normalize().perp_dot(p - a) }).collect();
        e.iter().all(|&d| d > -0.01) || e.iter().all(|&d| d < 0.01)
    })
}

pub fn wing(z: f32) -> (f32, f32, f32, f32) {
    // Station of the leading edge, of the trailing edge, thickness, height of the chord line.
    let le = if z < 5.2 { 12.5 + (z - 2.) * 3.2 } else { 22.74 + (z - 5.2) * 1.12 };
    (le, 33.2 - 0.10 * z, 1.25 - 0.085 * z, -1.55 + 0.045 * z)
}

pub fn build(m: &mut Mesh) {
    // Pressure hull and payload section. Fine cells at the cockpit, where the camera lives.
    m.set(0, HULL, [0.75, 0.75, 0.73]);
    for (a, b, n) in [(0f32, 0.6f32, 40), (0.6, 3.6, 60), (3.6, 7.4, 150), (7.4, 14., 70), (14., TAIL, 60)] {
        let st = move |u: f32| if a == 0. { b * u * u } else { a + (b - a) * u };
        let fine = a == 3.6; let first = m.verts.len();
        m.sheet(n, if fine { 420 } else { 180 }, |u, v| hull(st(u), (v * 2. - 1.) * PI), |u, v| vec2(st(u), (v * 2. - 1.) * PI),
            |u, v| !fine || !inside(st(u), (v * 2. - 1.) * PI), false);
        for v in &mut m.verts[first..] {
            let p = Vec3::from(v.p); let s = -p.x;
            v.outward(p - vec3(-s, mid(s), 0.) + Vec3::X * (0.4 - s).max(0.) * 4.);
        }
    }
    windows(m);
    m.flag = 512;
    wings(m);
    tail(m);
    m.flag = 0;
    trim(m);
    gear(m);
}

fn windows(m: &mut Mesh) {
    for side in [-1f32, 1.] { for q in &PANES {
        let at = |u: f32, v: f32, off: f32| { let p = pane(q, u, v, side); on(p.x, p.y, off) };
        // A rounded rectangle walked once round, as rings from the outer lip to the inner jamb.
        let n = 96usize; let round = 0.16f32;
        let edge = |i: usize| -> Vec2 {
            let t = (i % n) as f32 / n as f32 * 4.; let c = (t as usize).min(3);
            let k = [vec2(1., -1.), vec2(1., 1.), vec2(-1., 1.), vec2(-1., -1.)];
            let p = k[(c + 3) % 4].lerp(k[c], t - c as f32);
            p / (p.x.abs().powf(2. / round) + p.y.abs().powf(2. / round)).powf(round / 2.)
        };
        let point = |i: usize, grow: f32, off: f32| { let e = edge(i) * 0.5 * (1. + grow) + 0.5; at(e.x, e.y, off) };
        let ring = |m: &mut Mesh, a: (f32, f32), b: (f32, f32)| for i in 0..n {
            let (p, q, r, s) = (point(i, a.0, a.1), point(i + 1, a.0, a.1), point(i + 1, b.0, b.1), point(i, b.0, b.1));
            if side > 0. { m.quad(p, q, r, s) } else { m.quad(q, p, s, r) }
        };
        m.set(0, FRAME, [0.05, 0.05, 0.052]);
        let rings: [(f32, f32); 7] = [(0.128, -0.02), (0.123, 0.014), (0.108, 0.022), (0.05, 0.022), (0.012, 0.012), (0.0, -0.010), (-0.012, -0.13)];
        for w in rings.windows(2) { ring(m, w[0], w[1]); }
        // Retainer strip and its screws.
        m.set(0, METAL, [0.34, 0.33, 0.31]);
        ring(m, (0.050, 0.025), (0.018, 0.024));
        for i in (0..n).step_by(4) {
            let e = edge(i) * 0.5 * 1.034 + 0.5; let p = pane(q, e.x, e.y, side);
            m.bolt(at(e.x, e.y, 0.024), normal(p.x, p.y), 0.0065);
        }
    } }
    // Behind the glass: a coaming, an instrument panel, an overhead panel, a bulkhead, two seats.
    m.set(0, CABIN, [0.10, 0.10, 0.105]);
    m.slab(vec3(-5.30, 0.46, 0.), vec3(0.50, -0.06, 0.), vec3(0.02, 0.06, 0.), Vec3::Z * 1.22);
    m.slab(vec3(-6.0, 0.05, 0.), vec3(0.03, 0.55, 0.), vec3(-0.10, 0.02, 0.), Vec3::Z * 1.6);
    m.slab(vec3(-6.5, 1.58, 0.), vec3(0.36, 0.09, 0.), vec3(0.02, 0.05, 0.), Vec3::Z * 0.45);
    m.slab(vec3(-8.3, 0.0, 0.), Vec3::Y * 1.75, Vec3::X * 0.06, Vec3::Z * 1.55);
    m.slab(vec3(-6.8, -1.0, 0.), Vec3::X * 1.6, Vec3::Y * 0.05, Vec3::Z * 2.1);
    for z in [-0.82f32, 0.82] {
        m.set(0, CABIN, [0.17, 0.155, 0.13]);
        m.slab(vec3(-7.25, 0.55, z), vec3(0.09, 0.62, 0.), vec3(-0.07, 0.01, 0.), Vec3::Z * 0.27);
        m.slab(vec3(-7.18, 1.32, z), vec3(0.05, 0.14, 0.), vec3(-0.06, 0.01, 0.), Vec3::Z * 0.15);
        m.set(0, METAL, [0.3, 0.3, 0.3]);
        for d in [-0.24, 0.24] { m.rod(vec3(-7.38, -0.9, z + d), vec3(-7.30, 1.2, z + d), 0.018, 8); }
    }
    // Lamps. uv.x says which lamp it is, so each can be switched on its own.
    let mut r = Rng(7);
    for i in 0..46 {
        let z = (r.r(-1.35, 1.35) * 14.).round() / 14.; let row = (i % 4) as f32;
        m.set(0, LAMP, if i % 7 == 0 { [0.35, 1., 0.55] } else if i % 5 == 0 { [1., 0.95, 0.85] } else { [1., 0.52, 0.12] });
        let id = 3. + r.f() * 5.; let b = m.verts.len();
        m.slab(vec3(-5.83 + 0.012 * row, 0.12 + 0.11 * row, z), Vec3::X * 0.008, Vec3::Y * 0.011, Vec3::Z * 0.0165);
        for v in &mut m.verts[b..] { v.uv = [id, 0.]; }
    }
    // The panel just behind the glass: rows of switches, a few dials, three warning lamps.
    let n = vec3(1., 0.42, 0.).normalize(); let up = vec3(-0.42, 1., 0.).normalize(); let o = vec3(-4.66, 0.70, 0.);
    let on_panel = |z: f32, v: f32, lift: f32| o + up * v + n * lift + Vec3::Z * z;
    m.set(0, CABIN, [0.085, 0.088, 0.092]); m.slab(on_panel(0.40, 0., -0.012), Vec3::Z * 0.50, up * 0.19, n * 0.010);
    for z in [-0.10f32, 0.90] { m.slab(on_panel(z, 0., 0.0), Vec3::Z * 0.010, up * 0.19, n * 0.012); }
    m.set(0, METAL, [0.30, 0.29, 0.27]); for z in [-0.07f32, 0.27, 0.55, 0.87] { for v in [-0.176f32, 0.176] { m.bolt(on_panel(z, v, 0.), n, 0.005); } }
    let mut q = Rng(23);
    for row in 0..5 { for col in 0..15 {
        let (z, v) = (-0.04 + 0.0635 * col as f32, [-0.150f32, -0.095, 0.070, 0.112, 0.152][row]); let k = q.f(); if k < 0.12 { continue; }
        m.set(0, METAL, [0.22, 0.22, 0.21]); m.lathe(on_panel(z, v, -0.002), n, &[vec2(0., 0.0085), vec2(0.004, 0.0085), vec2(0.004, 0.005), vec2(0.009, 0.0045), vec2(0.009, 0.)], 14);
        let lean = if k > 0.72 { -0.5 } else { 0.55 }; let d = (n + up * lean).normalize(); let base = on_panel(z, v, 0.007);
        m.set(0, METAL, [0.40, 0.39, 0.36]); m.lathe(base, d, &[vec2(0., 0.0022), vec2(0.018, 0.0030), vec2(0.024, 0.0036), vec2(0.026, 0.0022), vec2(0.027, 0.)], 10);
        if k > 0.90 { m.set(0, CLOTH, [0.30, 0.045, 0.030]); for sd in [-1f32, 1.] { m.slab(on_panel(z + 0.013 * sd, v, 0.012), Vec3::Z * 0.0012, up * 0.016, n * 0.014); } }
    } }
    for (z, v, r0) in [(0.055f32, -0.01f32, 0.038f32), (0.34, -0.012, 0.034), (0.62, -0.012, 0.038)] {
        let c = on_panel(z, v, 0.); m.set(0, METAL, [0.20, 0.20, 0.19]); m.lathe(c, n, &[vec2(-0.004, r0), vec2(0.009, r0), vec2(0.011, r0 * 0.93), vec2(0.004, r0 * 0.86), vec2(0.002, r0 * 0.84)], 40);
        m.set(0, RUBBER, [0.012, 0.012, 0.013]); m.lathe(c, n, &[vec2(0.0025, r0 * 0.86), vec2(0.0025, 0.)], 40);
        m.set(0, METAL, [0.55, 0.53, 0.48]); for i in 0..11 { let a = (-130. + 26. * i as f32).to_radians(); let d = up * a.cos() + Vec3::Z * a.sin(); m.slab(c + d * r0 * 0.72 + n * 0.0032, d * r0 * 0.085, d.cross(n) * 0.0007, n * 0.0003); }
        let a = (-118f32).to_radians(); let d = up * a.cos() + Vec3::Z * a.sin(); m.slab(c + d * r0 * 0.30 + n * 0.0045, d * r0 * 0.36, d.cross(n) * 0.0010, n * 0.0004);
    }
    for (id, z) in [(0f32, 0.48f32), (1., 0.20), (2., 0.77)] {
        let c = on_panel(z, -0.008, 0.);
        m.set(0, METAL, [0.24, 0.235, 0.22]);
        m.lathe(c, n, &[vec2(-0.002, 0.040), vec2(0.006, 0.040), vec2(0.008, 0.035), vec2(0.026, 0.0335), vec2(0.029, 0.0305), vec2(0.026, 0.0265)], 40);
        for i in 0..20 { let a = i as f32 / 20. * TAU; let (u, w) = frame(n); let d = u * a.cos() + w * a.sin(); m.slab(c + d * 0.0345 + n * 0.017, d * 0.0012, d.cross(n) * 0.0022, n * 0.008); }
        m.set(0, LAMP, [1., 0.50, 0.10]); let b = m.verts.len();
        m.lathe(c, n, &(0..=9).map(|i| { let t = i as f32 / 9. * 1.5708; vec2(0.020 + 0.016 * t.sin(), 0.0268 * t.cos()) }).collect::<Vec<_>>(), 48);
        for v in &mut m.verts[b..] { let d = Vec3::from(v.p) - c; let (u, w) = frame(n); v.uv = [id + 0.02 + 0.4 * (d - n * d.dot(n)).length() / 0.0268, d.dot(w).atan2(d.dot(u))]; }
    }
}

/// The glass itself, drawn afterwards with blending.
pub fn glass(m: &mut Mesh) {
    m.set(0, GLASS, [0.02, 0.02, 0.022]);
    for side in [-1f32, 1.] { for q in &PANES {
        let first = m.verts.len();
        m.sheet(12, 12, |u, v| { let p = pane(q, u * 1.06 - 0.03, v * 1.06 - 0.03, side); on(p.x, p.y, -0.055) }, |u, v| vec2(u, v), |_, _| true, false);
        for v in &mut m.verts[first..] { let p = Vec3::from(v.p); v.outward(vec3(0.8, p.y, p.z)); }
    } }
}

fn wings(m: &mut Mesh) {
    for side in [-1f32, 1.] {
        m.set(0, HULL, [0.75, 0.75, 0.73]);
        for (lo, hi, n) in [(2.0f32, 5.2f32, 24), (5.2, 11.9, 40)] { for up in [1f32, -1.] {
            let first = m.verts.len();
            m.sheet(90, n, |u, v| {
                let z = lo + (hi - lo) * v; let (le, te, th, y) = wing(z);
                let c = u * u * (3. - 2. * u) * 0.35 + u * 0.65;
                let prof = 2.6 * (c.sqrt() * 0.62 * (1. - c) + 0.10 * c * (1. - c)) + 0.02;
                vec3(-(le + (te - le) * c), y + up * th * 0.5 * prof.min(1.) + if up < 0. { 0. } else { 0.06 * (1. - c) }, z * side)
            }, |u, v| vec2(u, v), |_, _| true, false);
            for v in &mut m.verts[first..] { v.outward(vec3(0.3, up, 0.)); }
        } }
        // Leading edge in separate carbon panels.
        m.set(0, FRAME, [0.085, 0.088, 0.092]);
        for i in 0..22 {
            let z0 = 3.0 + i as f32 * 0.405; let first = m.verts.len();
            m.sheet(12, 1, |u, v| {
                let z = z0 + 0.392 * v; let a = (u - 0.5) * 3.5; let (le, _, th, y) = wing(z); let r = 0.30 * th.max(0.3);
                vec3(-le - 0.22 + (r + 0.16) * a.cos() * 1.25, y + 0.03 + r * a.sin() * 1.15, z * side)
            }, |u, v| vec2(u, v), |_, _| true, false);
            for v in &mut m.verts[first..] { let p = Vec3::from(v.p); let w = wing(p.z.abs()); v.outward(p - vec3(-w.0 - 0.3, w.3, p.z)); }
        }
        // Wing tip and elevon gaps.
        let (le, te, th, y) = wing(11.9); m.set(0, HULL, [0.75, 0.75, 0.73]);
        m.slab(vec3(-(le + te) * 0.5 - 0.3, y, 11.95 * side), Vec3::X * (te - le) * 0.42, Vec3::Y * th * 0.22, Vec3::Z * 0.07);
        m.set(0, RUBBER, [0.02, 0.02, 0.02]);
        for z in [3.1f32, 7.4, 11.6] { let (_, te, _, y) = wing(z); m.slab(vec3(-te + 1.7, y + 0.05, z * side), Vec3::X * 1.7, Vec3::Y * 0.24, Vec3::Z * 0.02); }
        let (a, b) = (wing(3.1), wing(11.6));
        m.bar(vec3(-a.1 + 3.3, a.3 + 0.235, 3.1 * side), vec3(-b.1 + 2.6, b.3 + 0.20, 11.6 * side), 0.05, 0.03, Vec3::Y);
    }
}

fn tail(m: &mut Mesh) {
    // Fin with a split rudder.
    m.set(0, HULL, [0.75, 0.75, 0.73]);
    let fin = |c: f32, h: f32, sd: f32| {
        let (le, te) = (24.6 + h * 8.2, 33.0 + h * 3.6);
        vec3(-(le + (te - le) * c), 2.45 + h * 7.8, sd * (0.42 - 0.22 * h) * (2.3 * c.sqrt() * (1. - c) + 0.10 * (1. - c)))
    };
    for sd in [-1f32, 1.] {
        let first = m.verts.len();
        m.sheet(50, 30, |u, v| fin(u, v, sd), |u, v| vec2(u, v), |_, _| true, false);
        for v in &mut m.verts[first..] { v.outward(vec3(0.25, 0.05, sd)); }
    }
    m.set(0, RUBBER, [0.02, 0.02, 0.02]);
    for sd in [-1f32, 1.] {
        m.bar(fin(0.72, 0.06, sd), fin(0.72, 0.98, sd), 0.05, 0.02, Vec3::Z);
        m.bar(fin(0.72, 0.5, sd), fin(0.99, 0.5, sd), 0.03, 0.03, Vec3::Z);
    }
    // Manoeuvring pods with their own small nozzles.
    for sd in [-1f32, 1.] {
        m.set(0, HULL, [0.75, 0.75, 0.73]); let first = m.verts.len();
        m.sheet(60, 64, |u, v| {
            let s = 26.2 + 8.6 * u; let r = (bow(s - 26.2, 4.2) * (1. - 0.30 * step(31., 34.8, s))).max(0.01); let a = v * TAU;
            vec3(-s, 1.75 + r * 1.18 * a.cos(), sd * (1.55 + r * 1.12 * a.sin()))
        }, |u, v| vec2(u, v), |_, _| true, false);
        for v in &mut m.verts[first..] { let p = Vec3::from(v.p); v.outward(vec3(0.15, p.y - 1.75, p.z - sd * 1.55)); }
        bell(m, vec3(-34.6, 2.35, 1.6 * sd), 0.30, 0.42, 0.95);
        m.set(0, METAL, [0.14, 0.13, 0.12]);
        for i in 0..4 { for k in 0..2 {
            m.lathe(vec3(-33.1 - 0.42 * k as f32, 1.35 + 0.36 * i as f32, sd * 2.45), vec3(0., 0.1, sd), &[vec2(-0.05, 0.05), vec2(0.17, 0.10), vec2(0.17, 0.115), vec2(-0.05, 0.115)], 18);
        } }
    }
    // Base heat shield, main engines, body flap.
    m.set(0, FRAME, [0.10, 0.10, 0.10]); let first = m.verts.len();
    m.sheet(12, 48, |u, v| { let h = hull(TAIL, (v * 2. - 1.) * PI); vec3(-TAIL - 0.05 * (1. - u), h.y * u, h.z * u) }, |u, v| vec2(u, v), |_, _| true, false);
    for v in &mut m.verts[first..] { v.outward(-Vec3::X); }
    for (y, z) in [(1.35f32, 0f32), (-0.55, 1.42), (-0.55, -1.42)] { bell(m, vec3(-34.2, y, z), 0.55, 1.18, 3.0); }
    m.set(0, HULL, [0.75, 0.75, 0.73]);
    m.slab(vec3(-35.2, -2.05, 0.), vec3(1.4, 0.08, 0.), Vec3::Y * 0.12, Vec3::Z * 2.3);
}

/// Rocket nozzle: wall, stiffening hoops, lip.
fn bell(m: &mut Mesh, o: Vec3, r0: f32, r1: f32, l: f32) {
    m.set(0, METAL, [0.38, 0.34, 0.30]);
    let r = |t: f32| r0 * 0.55 + (r1 - r0 * 0.55) * t.powf(0.62);
    let mut p: Vec<Vec2> = vec![vec2(-0.15 * l, r0 * 1.2), vec2(-0.02 * l, r0 * 1.2), vec2(0., r(0.))];
    p.extend((1..=20).map(|i| { let t = i as f32 / 20.; vec2(l * t, r(t)) }));
    p.push(vec2(l, r1 - 0.03));
    p.extend((0..=14).rev().map(|i| { let t = i as f32 / 14.; vec2(l * t, r(t) - 0.035) }));
    p.push(vec2(0., 0.));
    m.lathe(o, -Vec3::X, &p, 72);
    m.set(0, METAL, [0.30, 0.27, 0.24]);
    for i in 1..=7 { let t = i as f32 / 7.2; let (q, x) = (r(t), l * t); m.lathe(o, -Vec3::X, &[vec2(x - 0.02, q), vec2(x - 0.02, q + 0.045), vec2(x + 0.02, q + 0.045), vec2(x + 0.02, q)], 72); }
    m.lathe(o, -Vec3::X, &(0..=10).map(|i| { let a = i as f32 / 10. * PI; vec2(l - 0.10 - 0.08 * a.cos(), r1 + 0.07 * a.sin()) }).collect::<Vec<_>>(), 72);
}

fn trim(m: &mut Mesh) {
    // Forward thrusters: round openings with a bolted flange and a throat.
    for (s, t) in [(2.05f32, 0.0f32), (2.05, 0.30), (2.05, -0.30), (2.75, 0.95), (3.15, 0.98), (2.75, -0.95), (3.15, -0.98), (2.95, 1.25), (2.95, -1.25)] {
        let (p, n) = (on(s, t, 0.), normal(s, t)); let (u, v) = frame(n);
        m.set(0, FRAME, [0.07, 0.07, 0.07]); m.lathe(p, n, &[vec2(-0.01, 0.150), vec2(0.007, 0.147), vec2(0.009, 0.130), vec2(0.004, 0.124)], 48);
        m.set(0, RUBBER, [0.004, 0.004, 0.004]); m.lathe(p, n, &[vec2(0.0045, 0.125), vec2(0.0035, 0.0)], 48);
        m.set(0, METAL, [0.32, 0.31, 0.30]);
        for i in 0..12 { let a = i as f32 / 12. * TAU; m.bolt(p + (u * a.cos() + v * a.sin()) * 0.138 + n * 0.008, n, 0.0055); }
    }
    // A hatch on each side of the cockpit, never opened: ring, port, bolts, old tape.
    for side in [-1f32, 1.] {
        let (p, n) = (on(6.6, 1.62 * side, 0.), normal(6.6, 1.62 * side)); let (u, v) = frame(n);
        m.set(0, METAL, [0.34, 0.33, 0.32]); m.lathe(p, n, &[vec2(-0.01, 0.60), vec2(0.022, 0.595), vec2(0.022, 0.545), vec2(-0.01, 0.54)], 72);
        m.lathe(p, n, &[vec2(-0.01, 0.17), vec2(0.03, 0.165), vec2(0.03, 0.135), vec2(-0.02, 0.13)], 40);
        m.set(0, RUBBER, [0.012, 0.012, 0.014]); m.lathe(p, n, &[vec2(0.006, 0.135), vec2(0.004, 0.)], 40);
        m.set(0, METAL, [0.36, 0.35, 0.33]);
        for i in 0..24 { let a = i as f32 / 24. * TAU; m.bolt(p + (u * a.cos() + v * a.sin()) * 0.57 + n * 0.022, n, 0.010); }
        m.set(0, CLOTH, [0.62, 0.50, 0.24]);
        for a in [0.4f32, 1.5, 2.7, 3.9, 5.2] { let c = u * a.cos() + v * a.sin(); m.slab(p + c * 0.60 + n * 0.026, c * 0.13, c.cross(n) * 0.032, n * 0.002); }
    }
    // Grab rails beside the windscreen and along the shoulder.
    m.set(0, METAL, [0.55, 0.53, 0.48]);
    for side in [-1f32, 1.] { for (a, b, t) in [(6.3f32, 7.1f32, 0.75f32), (8.2, 9.4, 0.78), (10.4, 11.8, 0.80), (3.1, 3.7, 0.72)] {
        let pts: Vec<Vec3> = (0..=12).map(|i| { let u = i as f32 / 12.; on(a + (b - a) * u, t * side, 0.07 * (1. - (2. * u - 1.).abs().powi(8))) }).collect();
        m.tube(&pts, 0.012, 10);
        for e in [a, b] { m.lathe(on(e, t * side, 0.), normal(e, t * side), &[vec2(0.0, 0.035), vec2(0.008, 0.035), vec2(0.012, 0.0)], 16); }
    } }
    // Payload doors: centre joint, hinge lines, cross seams, hinges and latches.
    m.set(0, RUBBER, [0.03, 0.03, 0.03]);
    for (t, w) in [(0f32, 0.03f32), (1.22, 0.035), (-1.22, 0.035)] {
        let pts: Vec<Vec3> = (0..=40).map(|i| on(9.6 + 16.4 * i as f32 / 40., t, 0.004)).collect();
        for q in pts.windows(2) { m.bar(q[0], q[1], w, 0.012, normal(12., t)); }
    }
    for s in [9.6f32, 14., 18., 22., 26.] { for i in 0..40 { let w = -1.22 + 0.061 * i as f32; m.bar(on(s, w, 0.004), on(s, w + 0.063, 0.004), 0.03, 0.012, normal(s, w)); } }
    m.set(0, METAL, [0.33, 0.32, 0.30]);
    for i in 0..32 { let s = 9.9 + i as f32 * 0.5; for t in [-1.225f32, 1.225] { let n = normal(s, t); m.slab(on(s, t, 0.012), Vec3::X * 0.075, n * 0.014, n.cross(Vec3::X) * 0.045); } }
    for i in 0..8 { m.slab(on(10.4 + i as f32 * 2.05, 0., 0.01), Vec3::X * 0.12, Vec3::Y * 0.018, Vec3::Z * 0.06); }
    // Louvred vents along the flanks, blade aerials behind the cockpit.
    for side in [-1f32, 1.] { for i in 0..5 {
        let (s, t) = (9.0 + i as f32 * 3.6, 1.50 * side); let (p, n) = (on(s, t, 0.), normal(s, t)); let up = n.cross(Vec3::X);
        m.set(0, FRAME, [0.06, 0.06, 0.06]); m.slab(p, Vec3::X * 0.36, up * 0.15, n * 0.012);
        m.set(0, METAL, [0.28, 0.27, 0.26]);
        for k in 0..7 { m.slab(p + up * (-0.12 + 0.04 * k as f32) + n * 0.016, Vec3::X * 0.33, (up + n) * 0.008, n * 0.003); }
    } }
    m.set(0, FRAME, [0.5, 0.49, 0.46]);
    for (s, t) in [(7.7f32, 0.0f32), (8.35, 0.22), (8.35, -0.22)] {
        let (p, n) = (on(s, t, 0.), normal(s, t));
        for z in [-0.006f32, 0.006] { let p = p + Vec3::Z * z; m.quad(p + Vec3::X * 0.10, p + Vec3::X * 0.02 + n * 0.17, p - Vec3::X * 0.07 + n * 0.17, p - Vec3::X * 0.12); }
    }
}

/// Landing gear, down, on tyres that have only ever stood here. Part 2: it is left behind at the pad.
fn gear(m: &mut Mesh) {
    for (x, z, r, y) in [(-5.6f32, 0f32, 0.45f32, -2.0f32), (-23.5, 3.6, 0.62, -1.7), (-23.5, -3.6, 0.62, -1.7)] {
        let hub = vec3(x, FLOOR + r, z);
        m.set(2, METAL, [0.52, 0.52, 0.50]);
        m.cylinder(hub + Vec3::Y * 0.5, vec3(x - 0.2, y, z), 0.13, 20); m.cylinder(hub - Vec3::Y * 0.05, hub + Vec3::Y * 1.5, 0.08, 20);
        m.rod(hub + Vec3::Y * 1.1, vec3(x + 1.6, y, z), 0.05, 12); m.rod(hub - Vec3::Z * 0.55, hub + Vec3::Z * 0.55, 0.07, 14);
        m.rod(hub + vec3(0.13, 0.4, 0.), hub + vec3(0.33, 0.95, 0.), 0.03, 10); m.rod(hub + vec3(0.33, 0.95, 0.), hub + vec3(0.1, 1.5, 0.), 0.03, 10);
        // Brake and steering lines, clamps, a tie-down ring, and a red ribbon nobody ever came back to remove.
        m.set(2, CABLE, [0.035, 0.033, 0.03]);
        for k in 0..3 { let o = 0.04 * k as f32; let pts: Vec<Vec3> = (0..=18).map(|i| { let t = i as f32 / 18.; hub + vec3(0.15 + 0.02 * (t * 9. + k as f32).sin(), 0.12 + 2.6 * t, -0.07 + o + 0.05 * (t * 6. + k as f32).sin()) }).collect(); m.tube(&pts, 0.012 - 0.002 * k as f32, 8); }
        m.set(2, METAL, [0.30, 0.30, 0.29]);
        for y in [0.62f32, 1.0, 1.35, 1.52] { m.lathe(hub + Vec3::Y * y, Vec3::Y, &[vec2(0., 0.136), vec2(0.0, 0.15), vec2(0.045, 0.15), vec2(0.045, 0.136)], 28); m.bolt(hub + vec3(0.15, y + 0.022, 0.03), Vec3::X, 0.010); }
        m.set(2, CLOTH, [0.42, 0.035, 0.028]);
        let mut last = hub + vec3(0.10, 0.92, 0.14 * z.signum().max(0.1)); let s0 = vec3(0.02, 0., 0.036);
        for i in 1..=9 { let t = i as f32 / 9.; let q = hub + vec3(0.10 + 0.07 * t + 0.015 * (t * 9.).sin(), 0.92 - 0.50 * t, 0.14 * z.signum().max(0.1) + 0.05 * t); for f in [1f32, -1.] { let e = Vec3::X * 0.001 * f; m.quad(last - s0 + e, last + s0 + e, q + s0 + e, q - s0 + e); } last = q; }
        for sd in [-1f32, 1.] {
            let c = hub + Vec3::Z * sd * 0.18; let w = 0.34; let z = Vec3::Z * sd;
            m.set(2, RUBBER, [0.035, 0.034, 0.033]);
            // Tread with four grooves, moulded rings on the wall, and the rubber hairs a tyre loses on its first landing.
            let mut p = vec![vec2(0., r * 0.55), vec2(-0.012, r * 0.60), vec2(-0.016, r * 0.66), vec2(-0.012, r * 0.67), vec2(-0.012, r * 0.71), vec2(-0.017, r * 0.72), vec2(-0.017, r * 0.735), vec2(-0.012, r * 0.745), vec2(-0.006, r * 0.83), vec2(0.004, r * 0.89), vec2(0.018, r * 0.935), vec2(0.040, r * 0.970), vec2(0.066, r * 0.988)];
            for g in 0..4 { let x = 0.088 + 0.055 * g as f32; let h = |x: f32| r * (0.992 + 0.008 * (1. - ((x - w * 0.5) / 0.10).powi(2)));
                p.extend([vec2(x - 0.007, h(x)), vec2(x - 0.005, h(x) - 0.011), vec2(x + 0.005, h(x) - 0.011), vec2(x + 0.007, h(x))]); }
            let half: Vec<Vec2> = p[..13].iter().rev().map(|q| vec2(w - q.x, q.y)).collect(); p.extend(half);
            m.lathe(c, z, &p, 160);
            for i in 0..150 { let a = i as f32 * 2.399; let x = 0.03 + 0.28 * ((i * 37 % 150) as f32 / 150.); let d = vec3(a.cos(), a.sin(), 0.); let q = c + z * x + d * r * if x < 0.05 || x > 0.29 { 0.962 } else { 0.996 }; m.rod(q, q + d * 0.013 + vec3(-d.y, d.x, 0.) * 0.004, 0.0009, 4); }
            m.set(2, METAL, [0.42, 0.42, 0.41]);
            m.lathe(c, z, &[vec2(w, r * 0.55), vec2(w - 0.06, r * 0.5), vec2(w - 0.10, r * 0.2), vec2(w + 0.03, r * 0.17), vec2(w + 0.03, 0.)], 48);
            for i in 0..10 { let a = i as f32 / 10. * TAU; m.bolt(c + vec3(a.cos(), a.sin(), 0.) * r * 0.36 + z * (w - 0.08), z, 0.022); }
        }
    }
}
