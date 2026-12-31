//! 0-9 s. A garden of sea lilies in the dark. One disc comes loose, falls, and is buried.
//! One unit is roughly a decimetre; the disc is 0.12 across the radius.
use crate::{Shot, curve, math::Rng, mesh::{Mesh, Vertex}, smooth, star};
use glam::{Quat, Vec2, Vec3, vec2, vec3};

const DISC: f32 = 0.12;
const LILY: u8 = 1;
const STAR_DISC: u8 = 2;
const STUB: Vec3 = Vec3::new(-0.62, 3.62, 1.15);
const REST: Vec3 = Vec3::new(0.10, 0.045, 2.25);
const LOOSE: f32 = 2.95;
const LAND: f32 = 5.95;

/// Tube along a path. `wind` is sway weight per point, `phase` is stored in v.
fn tube(m: &mut Mesh, path: &[(Vec3, f32, f32)], sides: u32, tint: Vec3, phase: f32) {
    let first = m.base();
    let along = (path[1].0 - path[0].0).normalize();
    let mut x = along.cross(if along.y.abs() > 0.9 { Vec3::X } else { Vec3::Y }).normalize();
    for (i, &(p, r, wind)) in path.iter().enumerate() {
        let d = (path[(i + 1).min(path.len() - 1)].0 - path[i.saturating_sub(1)].0).normalize();
        // Carry the frame along the curve so rings never flip against each other.
        x = (x - d * d.dot(x)).normalize();
        let y = d.cross(x);
        // Grooves between the discs hold shadow.
        let rim = path[i.saturating_sub(2)..(i + 3).min(path.len())].iter().map(|v| v.1).fold(0., f32::max);
        let tint = tint * (0.28 + 0.72 * (r / rim).powi(6));
        for k in 0..sides {
            let a = k as f32 / sides as f32 * std::f32::consts::TAU;
            let n = x * a.cos() + y * a.sin();
            m.push(Vertex::new(p + n * r, n, tint, LILY, i as f32 / path.len() as f32, phase, wind));
        }
    }
    for i in 0..path.len() as u32 - 1 { for k in 0..sides {
        let (a, b) = (first + i * sides, (k + 1) % sides);
        m.quad(a + k, a + b, a + b + sides, a + k + sides);
    } }
}

/// `top` lies on the stem; crowned lilies carry arms, a stub ends in a flat broken face.
fn lily(m: &mut Mesh, root: Vec3, height: f32, scale: f32, crown: bool, detail: bool, rng: &mut Rng) {
    let phase = rng.unit();
    let bend = vec3(rng.range(-0.5, 0.5), 0., rng.range(-0.35, 0.35)) * height * 0.18;
    let at = |h: f32| root + bend * (h / height).powi(2) + Vec3::Y * h;
    let bone = vec3(0.80, 0.70, 0.54) * rng.range(0.85, 1.05);
    let sway = |h: f32| ((h / 7.).clamp(0., 1.)).powf(1.6);
    // Stem: a stack of discs, each with a proud rim.
    let gap = if detail { 0.052 } else { 0.10 } * scale;
    let mut path = Vec::new();
    let mut h = -0.2;
    let mut n = 0;
    while h < height - if crown { 0.13 * scale } else { 0. } {
        let wide = if n % 6 == 0 { 1.22 } else { 1.0 };
        let r = DISC * scale * wide * if crown { 0.70 - 0.22 * h.max(0.) / height } else { 0.98 - 0.02 * h.max(0.) / height };
        for (dh, k) in [(0.0, 0.80), (0.28, 1.0), (0.72, 1.0), (0.98, 0.80)] {
            path.push((at(h + dh * gap), r * k, sway(h)));
        }
        h += gap; n += 1;
    }
    if !crown { let last = *path.last().unwrap(); path.push((last.0, 0.004, last.2)); }
    tube(m, &path, if detail { 20 } else { 8 }, bone, phase);
    if !crown { return; }
    let cup = at(height);
    let up = (Vec3::Y + bend * 0.25 / height + vec3(rng.range(-0.25, 0.25), 0., rng.range(-0.1, 0.35))).normalize();
    let turn = Quat::from_rotation_arc(Vec3::Y, up);
    tube(m, &[(cup - up * 0.10, 0.050 * scale, sway(height)), (cup - up * 0.04, 0.078 * scale, sway(height)), (cup + up * 0.07 * scale, 0.115 * scale, sway(height)),
        (cup + up * 0.17 * scale, 0.175 * scale, sway(height)), (cup + up * 0.24 * scale, 0.15 * scale, sway(height)), (cup + up * 0.27 * scale, 0.05 * scale, sway(height))], 16, bone * 0.42, phase);
    let arms = if detail { 34 } else { 20 };
    for k in 0..arms {
        let around = (k as f32 + rng.range(-0.25, 0.25)) / arms as f32 * std::f32::consts::TAU;
        let outer = if k % 2 == 0 { 1.0 } else { 0.72 };
        let out = turn * vec3(around.cos(), 0., around.sin());
        let long = scale * rng.range(2.0, 2.6) * (0.78 + 0.22 * outer);
        let steps = if detail { 104 } else { 40 };
        let mut p = cup + up * 0.18 * scale + out * 0.14 * scale;
        let curl = rng.range(0.85, 1.25);
        let twist = rng.range(-0.35, 0.35);
        let mut arm = Vec::new();
        for i in 0..=steps {
            let s = i as f32 / steps as f32;
            // Up out of the cup, open like a bowl, then the tips roll over.
            let pitch = 1.22 - 0.80 * outer * smooth(0., 0.42, s) - 4.6 * curl * (s - 0.50).max(0.).powf(1.5);
            let side = up.cross(out);
            let heading = (out + side * twist * s).normalize();
            let d = heading * pitch.cos() + up * pitch.sin();
            let w = sway(height + s * 1.2);
            let knot = if i % 2 == 0 { 1.12 } else { 0.92 };
            arm.push((p, (0.034 * (1. - s).powf(0.6) + 0.006) * scale * knot, w));
            if s > 0.07 && s < 0.985 {
                let reach = 0.34 * scale * (s * 4.).min(1.) * (1. - s * s).powf(0.5) + 0.02;
                let normal = side.cross(d).normalize();
                for hand in [-1f32, 1.] {
                    let tip = d * 0.62 + side * hand + normal * 0.22;
                    let first = m.base();
                    let bits = if detail { 5 } else { 3 };
                    for j in 0..=bits {
                        let u = j as f32 / bits as f32;
                        let c = p + (tip * u + d * 0.28 * u * u - normal * 0.20 * u * u) * reach;
                        let half = d * 0.0062 * scale * (1. - 0.75 * u) * if detail { 1. } else { 2.0 };
                        for (q, e) in [(c - half, -0.6f32), (c + half, 0.6)] {
                            m.push(Vertex::new(q, (normal + d * e).normalize(), bone * vec3(1.04, 0.98, 0.90), LILY, u, phase, w));
                        }
                    }
                    for j in 0..bits as u32 { let a = first + j * 2; m.quad(a, a + 1, a + 3, a + 2); }
                }
            }
            p += d * long / steps as f32;
        }
        tube(m, &arm, if detail { 7 } else { 4 }, bone * 1.02, phase);
    }
}

pub fn build(m: &mut Mesh) {
    let mut rng = Rng(0x5ea_11c5);
    // The one we meet, the broken one that gives up the disc, then the crowd.
    lily(m, vec3(1.35, 0., 0.05), 4.55, 1.12, true, true, &mut rng);
    lily(m, STUB - vec3(0.10, STUB.y, 0.06), STUB.y, 0.94, false, true, &mut rng);
    for (x, z, h, s) in [(-2.7, -2.4, 4.0, 0.95), (3.9, -2.9, 5.2, 0.95), (-0.9, -4.8, 5.6, 1.0), (-5.0, -5.4, 4.7, 1.1), (2.2, -6.6, 4.4, 1.1),
        (6.8, -6.8, 6.0, 1.2), (-3.0, -8.8, 6.2, 1.2), (0.8, -10.5, 5.4, 1.2), (-8.0, -9.6, 6.4, 1.2), (5.0, -11.5, 6.8, 1.3),
        (-1.7, -1.6, 1.5, 0.55), (2.5, -0.9, 1.9, 0.6), (-1.5, 0.2, 0.9, 0.42), (-3.6, -0.6, 2.4, 0.7)] {
        lily(m, vec3(x, 0., z), h, s, true, false, &mut rng);
    }
}

struct Disc { at: Vec3, turn: Quat }
fn disc(t: f32) -> Disc {
    // Slides off the break, flutters like a coin, lands with its star up.
    let u = ((t - LOOSE) / (LAND - LOOSE)).clamp(0., 1.);
    let f = (u * 0.35 + u * u * 0.65).min(1.);
    let start = STUB + vec3(0.02, 0.045, 0.02);
    let slip = smooth(LOOSE - 0.55, LOOSE + 0.25, t) * 0.17;
    let mut at = start.lerp(REST, smooth(0., 1., f * 0.5 + u * 0.5));
    at.y = start.y + (REST.y - start.y) * f;
    let swing = (u * 15.).sin() * (u * 6.).min(1.) * (1. - u * u);
    at.x += slip * (1. - u) + swing * 0.20;
    at.z += slip * 0.6 * (1. - u);
    let settle = smooth(LAND - 0.5, LAND + 0.05, t);
    let tilt = vec2(swing * 0.75 + slip * 1.6 * (1. - u), 0.40 * (u * 11.).cos() * (1. - u) * (u * 5.).min(1.)) * (1. - settle)
        + vec2(-0.05, 0.20) * settle;
    Disc { at, turn: Quat::from_rotation_z(-tilt.x) * Quat::from_rotation_x(tilt.y) * Quat::from_rotation_y(0.30 + u * 1.3 * (1. - settle) + settle * 1.3) }
}

pub fn animate(m: &mut Mesh, t: f32) {
    let d = disc(t);
    const RINGS: usize = 96;
    const SIDES: usize = 264;
    // Top face from the star relief, then a rounded edge and a plain underside.
    // Side wall: height, reach, and how far the surface faces up. Worn round, never straight.
    const WALL: [(f32, f32, f32); 7] = [(-0.03, 1.008, 0.45), (-0.10, 1.022, 0.15), (-0.19, 1.018, -0.05), (-0.27, 0.99, -0.35), (-0.335, 0.93, -0.65), (-0.375, 0.80, -0.92), (-0.39, 0.0, -1.0)];
    for i in 0..=RINGS + WALL.len() { for k in 0..SIDES {
        let a = k as f32 / SIDES as f32 * std::f32::consts::TAU;
        let r = (i as f32 / RINGS as f32).min(1.);
        let q = Vec2::from_angle(a) * r * star::rim(a);
        let y = if i <= RINGS { star::relief(q) * 0.25 } else { WALL[i - RINGS - 1].0 + 0.018 * (3. * a + 1.).sin() };
        let r = if i <= RINGS { r } else { WALL[i - RINGS - 1].1 * (1. + 0.010 * (9. * a + i as f32 * 0.8).sin()) } * star::rim(a);
        let p = d.at + d.turn * (vec3(q.normalize_or(Vec2::X).x * r, y, q.normalize_or(Vec2::X).y * r) * DISC);
        let n = d.turn * if i <= RINGS { Vec3::Y } else { vec3(a.cos(), WALL[i - RINGS - 1].2, a.sin()).normalize() };
        m.push(Vertex::new(p, n, Vec3::splat(if i <= RINGS { 1. } else { 0. }), STAR_DISC, q.x * 0.5 + 0.5, q.y * 0.5 + 0.5, 0.));
    } }
    for i in 0..RINGS + WALL.len() { for k in 0..SIDES {
        let (a, b) = ((i * SIDES) as u32, ((i + 1) * SIDES) as u32);
        let (k, n) = (k as u32, ((k + 1) % SIDES) as u32);
        m.quad(a + k, a + n, b + n, b + k);
    } }
}

pub fn params(t: f32) -> [[f32; 4]; 8] {
    let d = disc(t);
    let up = d.turn * Vec3::Y;
    let x = d.turn * Vec3::X;
    // Silt level over the resting disc, in units of the disc's relief.
    let cover = curve(t, &[(6.9, 0.), (7.6, 0.16), (8.3, 0.62), (8.75, 1.0)]);
    [
        [d.at.x, d.at.y, d.at.z, DISC],
        [up.x, up.y, up.z, cover],
        [x.x, x.y, x.z, curve(t, &[(LAND - 0.02, 0.), (LAND + 0.16, 1.), (LAND + 1.6, 0.0)])],
        // Current: a slow breath, then the pulse that shakes the disc loose.
        [0.30 + 0.75 * smooth(1.5, 2.8, t) - 0.5 * smooth(3.6, 6.5, t), smooth(6.7, 8.4, t), smooth(8.3, 8.98, t), 0.],
        [0.; 4], [0.; 4], [0.; 4], [0.; 4],
    ]
}

pub fn camera(t: f32) -> Shot {
    let d = disc(t);
    // Down with the disc, a little behind it, then over the star.
    let y = curve(t, &[(0.0, 4.75), (2.2, 4.52), (3.1, 4.05), (4.0, 3.05), (5.0, 1.75), (5.8, 1.03), (6.6, 0.98), (7.6, 0.84), (9.0, 0.80)]);
    let z = curve(t, &[(0.0, 4.75), (2.4, 4.55), (4.0, 4.3), (5.6, 3.45), (6.6, 2.98), (7.6, 2.74), (9.0, 2.70)]);
    let x = curve(t, &[(0.0, -0.35), (2.6, -0.22), (4.5, 0.05), (6.4, 0.16), (9.0, 0.12)]);
    let eye = vec3(x, y, z);
    let wide = vec3(0.62, 5.12 - 0.10 * t, 0.);
    let follow = d.at + vec3(0.25, 0.35, 0.) * (1. - smooth(4.6, 6.2, t));
    let aim = wide.lerp(follow, smooth(2.1, 3.9, t));
    let focus = (eye - vec3(1.2, 5.3, 0.9)).length() * (1. - smooth(2.0, 3.0, t)) + (eye - d.at).length() * smooth(2.0, 3.0, t);
    Shot { eye, aim, fov: 36., focus, aperture: curve(t, &[(0.0, 0.030), (3.0, 0.028), (6.5, 0.012), (9.0, 0.012)]), blur: 0.,
        light: vec3(-0.42, 1.0, -0.40).normalize(), center: vec3(0., 3.2, 0.), radius: 6.5, near: 0.05, far: 60.,
        exposure: 1., bloom: 1.2, ..Shot::default() }
}
