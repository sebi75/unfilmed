//! 9-46 s. Down through the ages like floors in a lift shaft, a dead stop in black
//! stone, then the blow that folds every layer we came through and carries it up.
use crate::{Shot, curve, smooth};
use glam::vec3;

pub const TOP: f32 = 24.0;
pub const HIT: f32 = 37.2;

fn squeeze(t: f32) -> f32 {
    curve(t, &[(HIT + 0.36, 0.), (37.8, 0.05), (38.4, 0.12), (40.0, 0.30), (42.5, 0.58), (44.2, 0.80), (46.2, 1.12)])
}
/// Must match crest() in strata.wgsl: where the star's bed has been lifted to.
pub fn lift(t: f32) -> f32 { squeeze(t) * 6.4 }

pub fn params(t: f32) -> [[f32; 4]; 8] {
    let slip = curve(t, &[(37.52, 0.), (37.70, 0.5), (39.4, 0.7), (39.62, 1.5), (41.6, 1.7), (41.85, 2.7), (44.0, 3.1), (46.0, 4.4)]);
    let crack = ((t - HIT) / 0.30).clamp(0., 1.);
    // Light from the surface shrinks to a slot, then to nothing.
    let day = curve(t, &[(9.0, 1.0), (13.0, 0.86), (17.0, 0.62), (21.0, 0.40), (26.0, 0.17), (30.0, 0.035), (31.3, 0.0)]);
    let slot = curve(t, &[(9.0, 6.0), (13.0, 3.4), (18.0, 2.2), (24.0, 1.3), (30.0, 0.7)]);
    let edge = smooth(28.6, 31.0, t) * (1. - 0.62 * smooth(31.3, 34.2, t)) * (1. - smooth(HIT, HIT + 0.5, t));
    let key = smooth(37.46, 38.1, t) * curve(t, &[(HIT, 0.5), (38.2, 0.70), (41.0, 1.0), (44.0, 1.25), (46.0, 1.4)]);
    let burn = if t < HIT { 0. } else { (-(t - HIT) * 1.05).exp() };
    let jets = curve(t, &[(38.6, 0.), (40.5, 0.30), (43.0, 0.62), (45.0, 1.0), (45.9, 1.7)]);
    let dust = smooth(37.5, 38.0, t) * curve(t, &[(HIT, 1.0), (39.5, 0.34), (41.7, 0.30), (42.0, 0.62), (46.0, 0.45)]);
    [
        [squeeze(t), slip, crack, burn],
        [day, slot, edge, key],
        [jets, dust, smooth(45.05, 45.95, t), TOP],
        [0., lift(t), 0.17, 1. - smooth(9.02, 9.85, t)],
        [0.; 4], [0.; 4], [0.; 4], [0.; 4],
    ]
}

pub fn camera(t: f32) -> Shot {
    let y = curve(t, &[(8.9, 25.0), (9.7, 24.05), (10.7, 22.8), (12.9, 21.5), (14.2, 18.4), (16.3, 17.1), (17.4, 14.6),
        (19.0, 13.5), (20.4, 10.9), (23.5, 7.7), (27.7, 3.1), (30.3, 0.26), (31.25, 0.0)]);
    let mut d = curve(t, &[(9.0, 3.5), (12.9, 2.75), (20.0, 2.5), (27.0, 1.9), (31.25, 1.5)]);
    let x = curve(t, &[(9.0, -0.75), (12.9, -0.35), (16.3, 0.42), (19.0, 0.55), (24.0, -0.25), (30.6, 0.0)]);
    let mut eye = vec3(x, y + 0.10, d);
    let mut aim = vec3(x * 0.8, y, 0.);
    if t >= HIT {
        // Thrown back off the rock, then carried up with it.
        d = curve(t, &[(37.52, 1.5), (37.9, 3.2), (39.2, 9.5), (41.0, 14.5), (43.5, 17.0), (45.2, 14.0), (46.0, 10.5)]);
        let up = lift(t) + curve(t, &[(HIT, 0.), (41.0, 1.2), (44.0, 4.2), (46.0, 9.5)]);
        let side = curve(t, &[(HIT, 0.), (40.0, 1.3), (46.0, 0.2)]);
        eye = vec3(side * 1.6, up - 0.10 * d, d);
        aim = vec3(side * 0.6, up + curve(t, &[(HIT, 0.), (43.0, 0.6), (46.0, 4.0)]), 0.);
        let jolt = |at: f32, k: f32| if t < at { 0. } else { (-(t - at) * k).exp() };
        let a = 0.020 * jolt(HIT, 5.) + 0.085 * jolt(37.52, 3.4) + 0.030 * jolt(39.5, 3.) + 0.036 * jolt(41.72, 3.) + 0.0065;
        let n = |f: f32, p: f32| (t * f + p).sin() * 0.6 + (t * f * 1.73 + p * 2.1).sin() * 0.4;
        eye += vec3(n(61., 0.) * 0.8, n(73., 1.), 0.) * a * d * 0.5;
        aim += vec3(n(57., 2.), n(67., 3.), 0.) * a * d * 0.5;
    }
    Shot { eye, aim, fov: 36., focus: (eye - aim).length() - 0.1,
        blur: curve(t, &[(9.0, 0.012), (30.0, 0.010), (HIT, 0.010), (37.8, 0.0)]),
        bank: if t < HIT { 0. } else { 0.045 * smooth(37.5, 37.6, t) * (1. - smooth(37.6, 38.6, t)) * ((t - HIT) * 30.).sin() },
        light: vec3(0., 1., 0.2), radius: 10., near: 0.02, far: 1000., exposure: 1., bloom: 1., ..Shot::default() }
}
