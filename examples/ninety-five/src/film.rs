//! Choreography. One clock, film seconds. The ship is the fixed frame and the world is moved around it.
use crate::{Shot, curve, hall, mesh::{Mesh, Rng, mat::*}, pad, ship, smooth};
use glam::{Mat3, Mat4, Quat, Vec3, vec3};

pub const RIDE: f32 = 46.0;
/// The big lock lets go and the first hall lamp strikes.
pub const STRIKE: f32 = 44.55;
pub const IGNITE: f32 = 57.0;
pub const LIFT: f32 = 58.5;
pub const CUT: f32 = 68.0;

#[derive(Clone, Copy, Default)]
pub struct Light { pub dir: Vec3, pub col: Vec3, pub outside: f32, pub center: Vec3, pub radius: f32, /** How far towards the light things still cast shadows. */ pub deep: f32 }
pub struct State {
    pub shot: Shot, pub a: Light, pub b: Light, pub p: [[f32; 4]; 16], pub ship: Mat4, pub parts: [Mat4; 64],
}

fn v4(v: Vec3, w: f32) -> [f32; 4] { [v.x, v.y, v.z, w] }
fn lin(a: f32, b: f32, t: f32) -> f32 { ((t - a) / (b - a)).clamp(0., 1.) }
fn mixc(a: Vec3, b: Vec3, t: f32) -> Vec3 { a.lerp(b, t.clamp(0., 1.)) }
fn dir(az: f32, el: f32) -> Vec3 { let (a, e) = (az.to_radians(), el.to_radians()); vec3(-a.cos() * e.cos(), e.sin(), a.sin() * e.cos()) }
fn wobble(t: f32, f: f32, s: f32) -> f32 {
    // Smooth value noise in time, -1..1.
    let h = |i: f32| { let x = ((i * 127.1 + s * 311.7).sin() * 43758.547).fract().abs(); x * 2. - 1. };
    let x = t * f; let (i, u) = (x.floor(), x.fract()); let u = u * u * (3. - 2. * u); h(i) + (h(i + 1.) - h(i)) * u
}

/// Height of the ship above where it stood, in metres. Interpolated in the logarithm so it only ever gathers.
pub fn altitude(t: f32) -> f32 {
    if t <= LIFT { return 0.; }
    let keys: [(f32, f32); 12] = [(58.5, 1.), (59.3, 3.2), (60.1, 12.), (61.0, 42.), (62.0, 170.), (63.0, 640.), (64.0, 2300.), (65.0, 7600.), (66.0, 21000.), (67.0, 48000.), (68.0, 92000.), (72.0, 99000.)];
    curve(t, &keys.map(|(a, b)| (a, b.ln()))).exp() - 1.
}

/// Ship frame to world frame.
pub fn pose(t: f32) -> Mat4 {
    let run = curve(t, &[(47.7, 0.), (49.2, -9.), (50.4, -52.), (51.4, -135.), (52.6, -300.), (53.7, -422.), (54.5, -447.5)]);
    let tip = curve(t, &[(53.6, 0.), (54.9, 52.), (55.9, 90.), (61.8, 90.), (63.4, 84.), (65.0, 62.), (66.6, 30.), (68.0, 9.), (72.0, 6.5)]);
    let lift = 4.6 * smooth(53.6, 55.6, t) + altitude(t);
    // Rolling and rocking come from the ground, so they belong to the world.
    let pivot = vec3(-38.5, ship::FLOOR, 0.);
    Mat4::from_translation(vec3(run, lift, 0.)) * Mat4::from_translation(pivot) * Mat4::from_rotation_z(tip.to_radians()) * Mat4::from_translation(-pivot)
}

pub fn at(t: f32) -> State {
    let ship = if t < RIDE { Mat4::IDENTITY } else { pose(t) };
    let world = ship.inverse(); let turn = Mat3::from_mat4(world);
    let mut s = State { shot: Shot::default(), a: Light::default(), b: Light::default(), p: [[0.; 4]; 16], ship, parts: [Mat4::IDENTITY; 64] };
    s.p[8] = [0.; 4];
    parts(t, world, &mut s.parts);
    if t > 62.7 { for m in &mut s.parts[1..] { *m = Mat4::from_scale(Vec3::ZERO); } }
    if t >= RIDE { ride(t, &mut s, turn); } else { crate::still::hall(t, &mut s); }
    s
}

/// How much of the open steppe we are in: eased in while the hall is still beside us, out again in the dusk.
fn open_ground(t: f32) -> f32 { smooth(50.0, 50.7, t) * (1. - smooth(53.5, 54.3, t)) }

fn parts(t: f32, world: Mat4, out: &mut [Mat4; 64]) {
    out[1] = world;
    // Gear and cradle stay behind once the ship is upright.
    out[2] = if t > 55. { Mat4::from_scale(Vec3::ZERO) } else { Mat4::IDENTITY };
    let open = curve(t, &[(46.05, 0.), (46.3, 0.5), (46.9, 2.6), (48.0, 11.), (49.4, 21.8), (50.4, 23.4)]);
    let judder = 0.012 * (t * 37.).sin() * smooth(46., 46.1, t) * (1. - smooth(49., 50., t));
    out[3] = world * Mat4::from_translation(vec3(judder, 0., -open)); out[4] = world * Mat4::from_translation(vec3(-judder, 0., open));
    for (i, &(x, y)) in hall::WINGS.iter().enumerate() { for k in 0..2u32 {
        let side = if k == 0 { -1f32 } else { 1. };
        // One bank after another, nearest first. A small lift, a catch, then the swing.
        let t0 = 46.55 + 0.055 * -x + 0.07 * y.rem_euclid(3.1) + 0.05 * k as f32; let u = t - t0;
        let a = if u < 0. { 0. } else { 3.0 * smooth(0., 0.10, u) + 84. * (lin(0.14, 1.25, u).powf(1.9) - 0.055 * (lin(1.25, 1.45, u) * std::f32::consts::PI).sin()) };
        let hinge = vec3(0., y - 0.18, hall::hinge(x) * side);
        out[(hall::DECKS + 2 * i as u32 + k) as usize] = world * Mat4::from_translation(hinge) * Mat4::from_rotation_x((a * side).to_radians()) * Mat4::from_translation(-hinge);
    } }
    // The lamps along the track stand clear of the wings by the time we reach them. The scrub comes up with the ground.
    let clear = 7.5 * smooth(50.0, 50.6, t); let up = open_ground(t);
    out[46] = world * Mat4::from_translation(vec3(0., 0., -clear)); out[47] = world * Mat4::from_translation(vec3(0., 0., clear));
    out[48] = if up > 0. { world * Mat4::from_translation(vec3(0., ship::FLOOR, 0.)) * Mat4::from_scale(vec3(1., up, 1.)) } else { Mat4::from_scale(Vec3::ZERO) };
    for (i, top) in hall::LINE_TOPS.iter().enumerate() {
        let u = t - (46.95 + 0.16 * ((i * 5) % 6) as f32); let side = top.z.signum();
        // A pendulum that keeps some of its swing.
        let a = if u < 0. { 0. } else { side * (26. - 26. * (u * 2.2).cos() * (-u * 0.55).exp()) };
        let b = if u < 0. { 0. } else { 14. * (u * 1.9).sin() * (-u * 0.5).exp() };
        out[hall::LINES as usize + i] = world * Mat4::from_translation(*top) * Mat4::from_rotation_x((-a).to_radians()) * Mat4::from_rotation_z(f32::to_radians(b)) * Mat4::from_translation(-*top);
    }
    for i in 0..pad::ARM.len() {
        let u = t - (IGNITE - 0.75 + 0.10 * i as f32); let a = -78. * smooth(0., 1.25, u);
        let h = pad::TOWER + vec3(1.0, 0., 4.2);
        out[pad::ARMS as usize + i] = world * Mat4::from_translation(h) * Mat4::from_rotation_y(a.to_radians()) * Mat4::from_translation(-h);
    }
}

/// The camera is bolted to the ship. It never moves relative to the cockpit; it only shakes.
pub const EYE: Vec3 = vec3(1.75, 3.85, 4.45);
pub const AIM: Vec3 = vec3(-7.6, 1.02, 0.86);
pub fn mount(t: f32) -> Shot {
    // How hard the frame is being shaken: rails, then engines, then the thick of the air.
    let k = curve(t, &[(46.0, 0.), (46.06, 0.9), (46.5, 0.12), (47.7, 0.10), (48.4, 0.30), (52.0, 0.42), (54.4, 0.25), (55.85, 0.12), (55.92, 1.0), (56.2, 0.0), (57.0, 0.0), (57.35, 0.55), (57.5, 1.5), (58.5, 1.15), (60.5, 0.9), (62.6, 1.25), (63.4, 2.5), (64.4, 1.7), (66.0, 1.3), (67.95, 2.1), (68.0, 0.)]);
    let k = if t >= CUT { 0. } else { k };
    let n = |f: f32, s: f32| wobble(t, f, s) * 0.6 + wobble(t, f * 2.7, s + 9.) * 0.4;
    let shift = vec3(n(13., 1.), n(15., 2.), n(12., 3.)) * 0.011 * k; let turn = vec3(n(11., 4.), n(12.5, 5.), n(9., 6.)) * 0.075 * k;
    let settle = 1. - smooth(CUT, CUT + 3.8, t);
    // When the engines stop, the camera is weightless too. It drifts towards the window.
    let ease = (1. - settle) * vec3(-2.35, -0.62, -1.15);
    Shot { eye: EYE + shift + ease, aim: AIM + shift + turn + (1. - settle) * vec3(0.9, -0.28, -0.12), fov: 47., bank: 0.004 * k * n(10., 7.), focus: 7.4 - 3.0 * (1. - settle), aperture: 0.007 - 0.0055 * smooth(CUT, CUT + 0.5, t), near: 0.12, far: 9000., exposure: 1., bloom: 1., ..Default::default() }
}

fn ride(t: f32, s: &mut State, turn: Mat3) {
    s.shot = mount(t);
    let alt = altitude(t); let v = (altitude(t + 0.02) - altitude(t - 0.02)) / 0.04;
    let run = pose(t).transform_point3(vec3(-36., 0., 0.)).x;
    let inside = 1. - smooth(-84., -118., run); let indoor = if t > 53. { 0. } else { inside };
    let on = t - IGNITE; let up = t - LIFT; let running = t >= IGNITE && t < CUT;

    // The sun: low in the doorway, down behind the pad as the clock runs, under the Earth all night, back at the end.
    let el = curve(t, &[(46.0, 17.), (49.8, 15.), (50.6, 9.5), (51.6, 6.2), (52.5, 2.4), (53.3, -5.), (54.6, -15.), (57., -16.), (63., -15.5), (65.5, -15.0), (68., -14.4), (69.0, -13.4), (72., -10.9)]);
    let az = curve(t, &[(46.0, 7.), (50., 9.), (51.0, 27.), (52.2, 36.), (53.4, 34.), (57., 14.), (66., 6.), (72., 5.6)]);
    let sun = dir(az, el);
    let low = smooth(-3., 9., el); let warm = mixc(vec3(1.0, 0.40, 0.14), vec3(1.0, 0.80, 0.56), smooth(1., 15., el));
    let day = if t < 55. { warm * 9.5 * smooth(-2.0, 7., el) } else { Vec3::ZERO };
    // Fire: light A comes up from the tail. It catches, stutters, then holds.
    let power = if running { curve(on, &[(0., 0.), (0.05, 0.35), (0.12, 0.12), (0.2, 0.55), (0.45, 0.5), (0.62, 1.0), (1.6, 1.15), (5., 1.0), (8., 0.72), (11., 0.45)]) } else { 0. };
    // From here the smoke rushes past. It gets longer and softer with speed, and the flame burns steadier.
    let soft = 0.62 * smooth(60.55, 61.55, t);
    let flick = 1. + (0.10 * wobble(t, 21., 3.) + 0.06 * wobble(t, 47., 5.)) * (1. - soft * (1. - smooth(63.0, 63.3, t)));
    let fire = power * flick;
    s.a = if t < 55. { Light { dir: turn * sun, col: day, outside: 1. - indoor, center: vec3(-26. , 2., 0.), radius: 46., deep: 0. } }
        else { Light { dir: vec3(-1., 0.10 + 0.02 * wobble(t, 9., 8.), 0.24).normalize(), col: vec3(1.0, 0.56, 0.24) * 15. * fire, outside: 1., center: vec3(-17., 1., 0.), radius: 26., deep: 60. } };
    // Floods in the night, then the first thin light of space.
    let bank = smooth(54.05, 54.1, t) * 0.4 + smooth(54.35, 54.4, t) * 0.35 + smooth(54.65, 54.7, t) * 0.25;
    let flood = bank * (1. - smooth(59.6, 62.2, t));
    let rise = smooth(69.0, 70.6, t);
    let twilight = smooth(60.6, 62.9, t) * (1. - 0.55 * smooth(66.0, 68.0, t)) * (1. - smooth(68.5, 70., t));
    let dawn = turn * dir(az + 38., 5.);
    s.b = if t < 62.2 { Light { dir: turn * vec3(-0.42, -0.10, 0.90).normalize(), col: vec3(0.93, 0.97, 1.0) * (4.4 + 2.2 * smooth(58.4, 59.6, t)) * flood, outside: 1., center: vec3(-14., 1., 0.), radius: 24., deep: 80. } }
        else if t < 68.9 { Light { dir: dawn, col: vec3(0.42, 0.62, 1.0) * 1.9 * twilight * smooth(62.2, 63.2, t) * (1. - smooth(68.0, 68.85, t)), outside: 1., center: vec3(-12., 1., 0.), radius: 24., deep: 60. } }
        else { Light { dir: (turn * sun + vec3(0., 0.05, 0.)).normalize(), col: vec3(1.0, 0.70, 0.42) * 13. * rise, outside: 1., center: vec3(-10., 1., 0.), radius: 20., deep: 60. } };

    let night = 1. - smooth(-9., -1., el); let space = smooth(9000., 60000., alt);
    let sky_up = mixc(mixc(vec3(0.018, 0.032, 0.068), vec3(0.17, 0.19, 0.30), smooth(-11., -1., el)), vec3(0.34, 0.44, 0.62), low) * (1. - 0.82 * space);
    let dn = mixc(vec3(0.012, 0.013, 0.017), vec3(0.24, 0.19, 0.13), low) + vec3(0.030, 0.028, 0.025) * flood;
    let gap = curve(t, &[(46.05, 0.), (46.5, 0.05), (48., 0.35), (49.8, 1.)]); let morning = 0.30 + 0.70 * smooth(46.0, 47.8, t);
    let hall_up = vec3(0.050, 0.056, 0.062) * morning; let hall_dn = vec3(0.034, 0.030, 0.025) * morning;
    let lamps = night * (1. - smooth(5000., 30000., alt));
    let glow = if t < 55. { vec3(1.0, 0.80, 0.58) * 0.85 * gap * indoor } else { vec3(1.0, 0.59, 0.25) * 1.5 * fire * (1. - 0.72 * smooth(61.4, 63.6, t)) };
    let speed = if t > LIFT { v.min(900.) } else { 0. };
    // Dust: hangs on through ignition, starts to lift at release, is gone in three seconds.
    let torn = curve(t, &[(57.6, 0.), (58.4, 0.04), (59.3, 0.28), (60.3, 0.62), (61.5, 1.05), (62.6, 1.5)]);
    let blown = curve(t, &[(57.35, 0.), (57.7, 0.5), (58.4, 0.45), (59.2, 2.3), (60.6, 2.6), (61.6, 1.0), (62.7, 0.05), (63.2, 0.)]);
    let frost = smooth(54.4, 56.2, t) * (1. - 0.9 * smooth(59.5, 62.5, t));
    let cone = curve(t, &[(62.08, 0.), (62.35, 0.62), (62.7, 0.80), (63.0, 0.50), (63.3, 0.05), (63.4, 0.)]);
    let wisps = curve(t, &[(63.3, 0.), (63.5, 1.), (63.95, 1.2), (64.25, 0.), (64.9, 0.), (65.1, 0.6), (65.35, 0.)]);
    let vapour = smooth(54.6, 56.0, t) * (1. - smooth(58.6, 60.4, t)) * 0.75;
    let wind = if t < LIFT { t } else { LIFT + up * (1. + up * 0.55) };
    // The old air of the hall blows out as the doors open.
    s.p[0] = [curve(t, &[(46.0, 0.012), (47.0, 0.0085), (48.4, 0.0046), (50.0, 0.0030), (52.0, 0.0024)]), curve(t, &[(46., 0.0005), (50.0, 0.0006), (50.9, 0.0019), (52.6, 0.0019), (53.6, 0.0009), (55., 0.0020), (59., 0.0020), (62., 0.0002), (63., 0.)]), indoor, 0.92];
    s.p[1] = v4(sun, 20.);
    s.p[2] = [alt, night, if indoor > 0. { smooth(46.0, 46.5, t) } else { 1. }, curve(t, &[(46., 0.), (50., 0.03), (54.6, 1.0), (57., 1.03), (72., 1.08)])];
    s.p[3] = [if running { on.max(0.001) } else { -1. }, up, fire * curve(t, &[(57., 1.), (64., 1.), (68., 0.30)]), curve(t, &[(57.0, 9.), (57.5, 34.), (59.5, 48.), (62., 95.), (68., 150.)])];
    s.p[4] = [torn, frost, speed, cone];
    s.p[5] = [1., 1., 1., curve(t, &[(46., 0.75), (48., 1.2)])];
    s.p[8] = [8. * (t - 57.) + 0.55 * alt.min(4000.), soft, smooth(61.5, 63.15, t), 0.];
    // How much of the open steppe we are in: eased in while the hall is still beside us, out again in the dusk.
    let wild = open_ground(t); s.p[9] = [twilight, wild, 0., 0.];
    let sky_up = sky_up + vec3(0.020, 0.042, 0.095) * twilight; let dn = dn + vec3(0.012, 0.026, 0.060) * twilight;
    s.p[10] = v4(mixc(sky_up, hall_up, indoor), if indoor > 0. { (0.55 * low + 0.05) * (0.18 + 0.82 * smooth(46.0, 47.6, t)) } else { 0. });
    s.p[11] = v4(mixc(dn, hall_dn, indoor), if t < 64. { flood } else { 0. });
    s.p[12] = v4(glow, lamps * smooth(52.6, 53.8, t));
    // One last grain, from behind the camera, past the glass.
    let (eye, fwd) = (s.shot.eye, (s.shot.aim - s.shot.eye).normalize()); let right = fwd.cross(Vec3::Y).normalize(); let k = (t - 68.4) / 3.2;
    s.p[13] = v4(eye + fwd * (1.15 - 0.10 * k) + right * (0.50 - 0.60 * k) + right.cross(fwd) * (0.02 - 0.05 * k + 0.012 * (k * 5.).sin()), smooth(68.4, 69.6, t));
    s.p[14] = [blown, wind, wisps, vapour];
    s.p[15] = [0.62, if indoor > 0. { t - STRIKE } else { -1. }, 0., 0.];
    // Exposure follows the light the way an operator would, a little late.
    let stop = curve(t, &[(46., 2.1), (47.2, 1.8), (48.2, 1.12), (49.6, 0.80), (51.4, 0.72), (52.6, 0.95), (53.6, 1.7), (55., 1.5), (57., 1.45), (57.45, 0.95), (58.6, 0.80), (61., 0.85), (63.4, 0.9), (66., 1.25), (68., 1.6), (69.4, 1.7), (71., 1.15), (72., 1.1)]);
    s.shot.exposure = if t < 71.5 { stop } else { 0. }; s.shot.bloom = 1.1;
}

/// Loose dust as solid flakes, for the part of the storm that is close enough to be sharp.
pub fn flakes(m: &mut Mesh, t: f32, dt: f32) {
    if (57.4..63.2).contains(&t) {
        let mut r = Rng(5);
        for i in 0..5200 {
            let s0 = 0.4 + 24. * r.f().powf(1.6); let th = r.r(-1.9, 1.9); let jitter = r.f(); let size = 0.004 + 0.022 * r.f().powi(5); let spin = vec3(r.r(-1., 1.), r.r(-1., 1.), r.r(-1., 1.)) * 26.; let (a, b, c) = (r.f(), r.f(), r.f());
            // It leaves when the torn front reaches it, near enough.
            let t0 = 58.1 + 2.9 * (s0 / 32.) + 1.5 * jitter - if i % 9 == 0 { 0.7 } else { 0. }; let u = t - t0; if !(0. ..1.6).contains(&u) { continue; }
            let speed = 5. + 9. * (t0 - 58.).max(0.); let back = speed * u * (0.35 + u * 1.9) ; let lift = (0.10 + 0.85 * a) * (1. - (-u * 3.).exp()) + 0.5 * u * u * b;
            let s = s0 + back; if s > 60. { continue; }
            let q = ship::hull(s0.min(33.), th) + ship::normal(s0.min(33.), th) * lift; let w = 0.16 * u; let p = vec3(-s, q.y + w * (u * 7. + a * 9.).sin(), q.z + w * (u * 6. + b * 9.).cos());
            let rot = Quat::from_scaled_axis(spin * u); let vel = speed * (0.35 + 3.8 * u) * dt;
            let (x, y) = (rot * Vec3::X * size, rot * Vec3::Y * size * (0.3 + 0.6 * c)); let z = Vec3::X * (vel * 0.5);
            m.set(0, FLAKE, [0.42, 0.33, 0.23]); let n = (x.cross(y)).normalize_or(Vec3::Y);
            let v = [p - x - z, p + y - z * 0.2, p + x + z, p - y + z * 0.2]; let i0 = m.vert(v[0], n, Default::default()); for q in &v[1..] { m.vert(*q, n, Default::default()); }
            m.tri(i0, i0 + 1, i0 + 2); m.tri(i0, i0 + 2, i0 + 3);
        }
    }
    // Frost shaken loose in plates at ignition.
    if (57.2..61.).contains(&t) {
        let mut r = Rng(77);
        for _ in 0..900 {
            let s0 = r.r(5., 31.); let th = r.r(-1.8, 1.8); let u = t - 57.35 - 1.9 * r.f().powf(0.6); let size = 0.010 + 0.045 * r.f().powi(4); let k = r.f(); if !(0. ..1.5).contains(&u) { continue; }
            let fall = 4.9 * u * u * 1.4 + 1.2 * u; let q = ship::hull(s0, th) + ship::normal(s0, th) * (0.05 + 0.8 * u * k); let p = vec3(q.x - fall, q.y, q.z); let rot = Quat::from_scaled_axis(vec3(k - 0.5, r.f() - 0.5, r.f() - 0.5) * 17. * u);
            m.set(0, FLAKE, [0.62, 0.66, 0.70]); m.slab(p, rot * Vec3::X * size, rot * Vec3::Y * size * 0.7, rot * Vec3::Z * size * 0.12);
        }
    }
    // The last grain.
    if t > 68.4 {
        let s = at(t); let c = s.p[13]; let p = vec3(c[0], c[1], c[2]); let rot = Quat::from_scaled_axis(vec3(0.7, 1.1, 0.3) * (t - 68.) * 0.9);
        // A crumb of thirty years: a few clotted plates and one long fibre.
        m.set(0, FLAKE, [0.86, 0.70, 0.50]); let mut r = Rng(3);
        for _ in 0..11 { let d = vec3(r.r(-1., 1.), r.r(-1., 1.), r.r(-1., 1.)); let k = r.r(0.0015, 0.0048); let q = Quat::from_scaled_axis(d * 2.); m.slab(p + rot * (d * vec3(0.0085, 0.0035, 0.0045)), rot * q * Vec3::X * k, rot * q * Vec3::Y * k * 0.7, rot * q * Vec3::Z * k * 0.25); }
        let hair: Vec<Vec3> = (0..=14).map(|i| { let a = i as f32 / 14.; p + rot * vec3(-0.018 + 0.040 * a, 0.007 * (a * 7.).sin(), 0.006 * (a * 4.).cos()) }).collect(); m.tube(&hair, 0.00045, 5);
    }
}

pub fn shadow(l: &Light) -> Mat4 {
    // Narrow across, deep along: the roof has to be in it even for a close-up.
    let deep = if l.deep > 0. { l.deep } else { 170. }; let up = if l.dir.y.abs() > 0.98 { Vec3::X } else { Vec3::Y }; let d = l.dir.normalize_or(Vec3::Y);
    Mat4::orthographic_rh(-l.radius, l.radius, -l.radius, l.radius, deep * 0.01, deep * 2.) * Mat4::look_at_rh(l.center + d * deep, l.center, up)
}
