//! 46-72 s. One unbroken climb from under the sea to the top of the world.
//! The slab is the origin. The world moves; the rock under our feet does not.
use crate::{Shot, curve, smooth};
use glam::{Vec3, vec3};

/// Where the star lies in the slab, just in front of our feet.
pub const STAR: Vec3 = Vec3::new(0.16, 0.0, -1.02);

pub fn altitude(t: f32) -> f32 {
    curve(t, &[(46.0, -30.), (47.0, -11.5), (47.65, -2.35), (47.95, -1.35), (48.25, 0.6), (48.75, 13.), (49.5, 75.),
        (50.5, 240.), (51.5, 560.), (52.5, 1100.), (53.4, 1900.), (54.3, 3000.), (55.2, 4150.),
        (56.5, 5000.), (58.5, 6300.), (60.5, 7450.), (62.3, 8350.), (63.6, 8790.), (64.0, 8848.)])
}

/// Sun elevation in degrees. It sets and rises as the days start to flash past.
fn sun_elevation(t: f32) -> f32 {
    curve(t, &[(46.0, 7.), (52.0, 8.5), (54.6, 5.), (55.4, 7.), (56.5, 15.), (57.6, 7.), (58.3, -5.), (58.8, -13.),
        (60.2, -13.), (60.8, -3.), (61.6, 12.), (62.4, 5.), (63.0, -4.), (64.0, -7.6), (75.0, -4.2)])
}
/// Which way the camera faces over the simulated range, in radians.
const FACE: f32 = 4.62;
fn sun_azimuth(t: f32) -> f32 {
    curve(t, &[(46.0, 34.), (52.0, 40.), (54.6, 46.), (55.4, 42.), (56.5, 8.), (57.6, -30.), (58.6, -52.), (59.4, 60.),
        (60.8, 42.), (61.6, 14.), (62.4, -22.), (63.0, -30.), (63.6, 14.), (64.0, 16.), (75.0, 13.)])
}
/// Azimuth from straight ahead (-Z), positive to the right.
fn direction(azimuth: f32, elevation: f32) -> Vec3 {
    let (a, e) = (azimuth.to_radians(), elevation.to_radians());
    vec3(a.sin() * e.cos(), e.sin(), -a.cos() * e.cos())
}

pub fn params(t: f32) -> [[f32; 4]; 8] {
    let a = altitude(t);
    let sun = direction(sun_azimuth(t), sun_elevation(t));
    let moon = direction(curve(t, &[(58.0, 75.), (61.0, -10.)]), 30.);
    let night = smooth(-2., -9., sun_elevation(t)) * (1. - smooth(60.6, 61.2, t));
    // Snapshot of the growing range, driven by the climb.
    // Growth stage of the simulated range, already sharp when we first see it.
    let grow = curve(t, &[(53.5, 8.6), (58.0, 11.0), (64.0, 13.0)]);
    let rise = curve(t, &[(54.6, 0.), (57.0, 0.42), (60.0, 0.80), (63.6, 1.2)]);
    let mountains = if t >= 53.55 { 1. } else { 0. };
    let base = curve(t, &[(50.0, 1450.), (54.0, 1500.), (57.0, 2600.), (64.0, 3900.)]);
    let top = curve(t, &[(50.0, 3500.), (54.0, 3700.), (57.0, 4350.), (64.0, 5300.)]);
    let cover = curve(t, &[(46.0, 0.80), (52.0, 0.86), (54.0, 0.92), (57.0, 0.86), (64.0, 0.83)]);
    // Weather runs fast while time does, then slows to a real morning.
    let drift = curve(t, &[(46.0, 0.), (54.0, 5.), (58.0, 26.), (63.0, 48.), (64.2, 51.), (72.0, 51.6)]);
    let wet = 1. - smooth(50.5, 55.5, t);
    let frost = smooth(56.5, 62.5, t);
    let falls = curve(t, &[(47.8, 1.0), (49.5, 0.92), (51.0, 0.70), (52.8, 0.48)]);
    // After the summit this slot is how far off the edge of the sunlight still is, in metres.
    let falls = if t < 60. { falls } else { curve(t, &[(66.0, 3.4), (67.0, 2.0), (67.9, 1.0), (68.8, 0.24), (69.5, -0.5)]) };
    let wheel = curve(t, &[(57.8, 0.), (58.6, 0.10), (60.6, 0.85), (61.2, 0.98), (63.0, 1.10), (64.0, 1.22), (75.0, 1.232)]);
    let snowline = curve(t, &[(54.0, 6800.), (56.5, 5200.), (60.0, 3900.), (64.0, 4100.)]);
    let bolt = |at: f32| if t < at { 0. } else { (1. - (-(t - at) * 60.).exp()) * (-(t - at) * 7.).exp() };
    // After the summit the same slot carries the first ray of sun.
    let flash = bolt(53.05) * 0.8 + bolt(53.28) * 1.0 + curve(t, &[(65.9, 0.), (66.5, 0.06), (69.3, 0.14), (70.2, 0.20), (71.3, 0.46), (72.6, 0.85), (75.0, 1.0)]);
    [
        [a, grow, mountains, cover],
        [sun.x, sun.y, sun.z, 20.],
        [moon.x, moon.y, moon.z, night],
        [base, top, drift, falls],
        [wet, frost, if t < 53.5 { smooth(47.8, 48.0, t) * (1. - smooth(48.1, 48.9, t)) } else { smooth(62.0, 64.5, t) }, snowline],
        [wheel, 1. - smooth(52.85, 54.25, t), (1. - smooth(45.95, 46.7, t)).max(0.50 * smooth(47.62, 47.92, t) * (1. - smooth(47.98, 48.35, t))), rise],
        [STAR.x, STAR.z, flash, FACE],
        [0.; 4],
    ]
}

pub fn camera(t: f32) -> Shot {
    // Standing height for the ride, then down to the rock at our feet.
    let down = smooth(65.0, 70.0, t);
    let shake = curve(t, &[(46.0, 0.6), (48.0, 1.), (50.0, 0.8), (54.0, 0.7), (60.0, 0.35), (63.8, 0.3), (64.05, 0.)]);
    let wobble = |f: f32, p: f32| (t * f + p).sin() * 0.6 + (t * f * 2.17 + p * 1.7).sin() * 0.4;
    let push = curve(t, &[(46.0, 0.), (54.0, 0.35), (64.0, 1.)]);
    let stand = vec3(0.35 - 0.25 * push, 1.72 - 0.18 * push, 0.7 - 0.5 * push);
    let near = STAR + vec3(-0.004, 0.105, 0.062);
    let mut eye = stand.lerp(near, down);
    eye.y = near.y + (stand.y - near.y) * (1. - down).powf(1.25);
    eye += vec3(wobble(23., 0.), wobble(31., 2.), wobble(19., 4.)) * 0.006 * shake;
    let pitch = curve(t, &[(46.0, 0.62), (47.1, 0.50), (47.75, 0.16), (48.3, -0.01), (49.2, -0.10), (51.0, -0.20), (52.5, -0.12),
        (54.0, 0.02), (56.0, -0.11), (59.0, -0.105), (61.0, -0.09), (64.0, -0.095)])
        + wobble(27., 1.) * 0.0035 * shake;
    let yaw = curve(t, &[(46.0, 0.10), (50.0, 0.16), (54.0, 0.05), (60.0, -0.08), (64.0, 0.0)])
        + wobble(21., 3.) * 0.003 * shake;
    let look = vec3(yaw.sin() * pitch.cos(), pitch.sin(), -yaw.cos() * pitch.cos());
    let to_star = (STAR + vec3(0., 0.002, 0.) - eye).normalize();
    let aim = eye + look.lerp(to_star, smooth(65.4, 69.4, t)).normalize();
    let fov = 47. - 12. * down;
    let gap = (STAR - eye).length();
    Shot { eye, aim, fov, focus: 9000f32.powf(1. - smooth(65.6, 69.0, t)) * gap.powf(smooth(65.6, 69.0, t)),
        blur: 0.0022 * smooth(66.2, 70.2, t),
        light: vec3(0., 1., 0.1), radius: 10., near: 0.02, far: 1000.,
        exposure: curve(t, &[(46.0, 1.0), (47.6, 1.0), (48.2, 0.60), (52.0, 0.70), (54.0, 0.62), (55.4, 0.52), (57.4, 0.60), (58.2, 1.4),
            (58.9, 3.4), (60.2, 3.4), (60.9, 1.3), (61.5, 0.56), (62.5, 0.72), (63.3, 2.4), (64.0, 3.4), (69.0, 3.0), (72.5, 2.3), (75.0, 2.2)]) * if t < 73.5 { 1. } else { 0. },
        bloom: 1., bank: 0.012 * wobble(1.1, 0.), ..Shot::default() }
}
