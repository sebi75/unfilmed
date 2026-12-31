//! CPU copy of the disc in star.wgsl without its grain, used only to displace the mesh.
use glam::{Vec2, vec2};

const TURN: [f32; 5] = [1.601, 2.777, 4.129, 5.321, 6.657];
const LONG: [f32; 5] = [1.00, 0.93, 1.05, 0.97, 0.91];
const FAT: [f32; 5] = [1.00, 1.09, 0.93, 1.05, 0.96];

/// Distance from the centre to the edge in direction `a`.
pub fn rim(a: f32) -> f32 {
    0.918 + 0.044 * (5. * a).sin() + 0.017 * (2. * a + 1.1).sin() + 0.013 * (3. * a + 4.).sin()
        + 0.007 * (8. * a + 0.6).sin() + 0.005 * (13. * a + 2.).sin()
}
pub fn relief(q: Vec2) -> f32 {
    let s = |a: f32, b: f32, x: f32| { let t = ((x - a) / (b - a)).clamp(0., 1.); t * t * (3. - 2. * t) };
    let f = (0..5).map(|k| {
        let d = Vec2::from_angle(TURN[k]);
        let u = q.dot(d) / LONG[k] - 0.45;
        vec2(u / 0.335, q.dot(vec2(-d.y, d.x)) / FAT[k] / (0.196 + 0.27 * u).max(0.05)).length()
    }).fold(9., f32::min);
    let (r, a) = (q.length(), q.y.atan2(q.x));
    let h = 0.33 - 0.11 * (-((f - 1.05) / 0.10).powi(2)).exp() * s(0.10, 0.30, r) + (1. - (f / 1.10).powi(2)).max(0.).powf(0.72) * 0.50
        + 0.05 * (-((r - 0.125) / 0.035).powi(2)).exp() - 0.52 * s(0.095, 0.040, r * (1. + 0.13 * (5. * a).sin()));
    let shoulder = ((1. - r / rim(a)) / 0.15).clamp(0., 1.);
    h.max(0.) * (shoulder * (2. - shoulder)).sqrt()
}
