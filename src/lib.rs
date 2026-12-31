//! Unfilmed renders films written in code. It grew out of Ravine by Konstantin Paulus; see the README for credits.
//!
//! A film is a list of [`Scene`]s. A scene supplies geometry, a camera and one WGSL file.
//! [`film`] turns them into a command that writes stills, contact sheets, MP4s or raw frames.
//! Every output frame is the average of many full renders, each at its own moment inside the
//! open shutter and its own point on the lens. Blur and focus come from that average.
pub mod lens;
pub mod math;
pub mod mesh;
pub mod render;
mod run;

pub use glam;
pub use run::{Draw, Options, block_on, film, run};

pub type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;
pub const FPS: u32 = 24;
pub const NOTICES: &str = include_str!("../THIRD-PARTY-NOTICES.md");

use glam::{Vec3, vec3};

/// The camera and the key light for one instant. Metres, seconds, right-handed, Y up.
#[derive(Clone, Copy, Debug)]
pub struct Shot {
    pub eye: Vec3,
    pub aim: Vec3,
    /// Vertical field of view in degrees.
    pub fov: f32,
    /// Roll in radians.
    pub bank: f32,
    /// Distance to the plane in focus, along the lens axis.
    pub focus: f32,
    /// Lens radius in metres. 0 is a pinhole. Used for meshes.
    pub aperture: f32,
    /// Lens radius for scenes ray-marched in `sky`, sampled per pixel.
    pub blur: f32,
    /// Direction TO the key light.
    pub light: Vec3,
    /// Centre and radius of the sphere the shadow map covers. Smaller is sharper.
    pub center: Vec3,
    pub radius: f32,
    pub near: f32,
    pub far: f32,
    pub exposure: f32,
    pub bloom: f32,
}
impl Default for Shot {
    fn default() -> Self {
        Self { eye: vec3(0., 1., 5.), aim: Vec3::ZERO, fov: 40., bank: 0., focus: 5., aperture: 0., blur: 0.,
            light: vec3(-0.4, 0.8, 0.5).normalize(), center: Vec3::ZERO, radius: 10., near: 0.01, far: 1000.,
            exposure: 1., bloom: 1. }
    }
}

/// Height fields for a scene's shader, bound as `heights`. `size * size * layers` metres, row by row.
pub struct Heights { pub size: usize, pub layers: usize, pub metres: Vec<f32> }

/// One place in a film. Times are seconds on the scene's own clock; see [`Scene::clock`].
pub trait Scene {
    /// How many frames the scene lasts, at 24 fps.
    fn frames(&self) -> u32;
    /// The camera at `t`.
    fn camera(&self, t: f32) -> Shot;
    /// WGSL with `shade` and `sky`, and optionally `windPose` and `frameLight`. See docs/writing-a-scene.md.
    fn shader(&self) -> String;
    /// The frame this scene's clock starts at. Leave it at 0 for local time, or return the
    /// scene's first film frame so every scene reads one global clock.
    fn clock(&self) -> u32 { 0 }
    /// Geometry that never changes on the CPU. Called once.
    fn build(&self, _m: &mut mesh::Mesh) {}
    /// Geometry rebuilt for every shutter sample. Receives an empty mesh.
    fn animate(&self, _m: &mut mesh::Mesh, _t: f32) {}
    /// Eight vectors for the shader, as `g.p`. The renderer overwrites the last one.
    fn params(&self, _t: f32) -> [[f32; 4]; 8] { [[0.; 4]; 8] }
    fn heights(&self) -> Option<Heights> { None }
    /// Skip WebGPU's bounds and loop guards. Faster for heavy ray marching. Only for shaders
    /// whose every index is in range and every loop ends.
    fn trusted(&self) -> bool { false }
}

/// Smooth curve through (seconds, value) keys. It never overshoots a key and never stops between two.
pub fn curve(t: f32, keys: &[(f32, f32)]) -> f32 {
    let n = keys.len();
    if t <= keys[0].0 { return keys[0].1; }
    if t >= keys[n - 1].0 { return keys[n - 1].1; }
    let i = keys.partition_point(|k| k.0 <= t) - 1;
    let slope = |j: usize| (keys[j + 1].1 - keys[j].1) / (keys[j + 1].0 - keys[j].0);
    let tangent = |j: usize| if j == 0 || j == n - 1 { 0. } else {
        let (a, b) = (slope(j - 1), slope(j));
        if a * b <= 0. { 0. } else { 2. * a * b / (a + b) }
    };
    let (h, u) = (keys[i + 1].0 - keys[i].0, (t - keys[i].0) / (keys[i + 1].0 - keys[i].0));
    let (u2, u3) = (u * u, u * u * u);
    (2. * u3 - 3. * u2 + 1.) * keys[i].1 + (u3 - 2. * u2 + u) * h * tangent(i)
        + (3. * u2 - 2. * u3) * keys[i + 1].1 + (u3 - u2) * h * tangent(i + 1)
}
/// [`curve`] for positions.
pub fn path(t: f32, keys: &[(f32, Vec3)]) -> Vec3 {
    let axis = |k: usize| curve(t, &keys.iter().map(|(t, v)| (*t, v[k])).collect::<Vec<_>>());
    vec3(axis(0), axis(1), axis(2))
}
/// 0 before `a`, 1 after `b`, eased between.
pub fn smooth(a: f32, b: f32, t: f32) -> f32 {
    let x = ((t - a) / (b - a)).clamp(0., 1.);
    x * x * (3. - 2. * x)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn curve_hits_its_keys_and_never_overshoots() {
        let keys = [(0., 0.), (1., 1.), (1.2, 5.), (3., 5.), (4., 2.)];
        for (t, v) in keys { assert!((curve(t, &keys) - v).abs() < 1e-5); }
        for i in 0..400 { let v = curve(i as f32 * 0.01, &keys); assert!((-1e-4..=5.0001).contains(&v)); }
    }

    #[test]
    fn lens_and_pixel_samples_are_centred() {
        for n in [2, 7, 16] {
            let mean = lens::jitters(n).iter().sum::<glam::Vec2>() / n as f32;
            assert!(mean.length() < 1e-5);
            let drift = (0..n).map(|i| lens::at_sample(Shot { aperture: 0.1, ..Default::default() }, i, n).unwrap().shot.eye)
                .sum::<Vec3>() / n as f32;
            assert!(drift.distance(Shot::default().eye) < 1e-4, "{n}: {drift}");
        }
    }

    #[test]
    fn a_frame_never_borrows_time_from_its_neighbours() {
        for s in 0..16 {
            let t = lens::sample_time(10, s, 16) * FPS as f32;
            assert!(t > 10. && t < 11.);
        }
    }

    #[test]
    fn an_impossible_lens_is_an_error() {
        for shot in [Shot { focus: -1., ..Default::default() }, Shot { aperture: f32::NAN, ..Default::default() },
            Shot { aim: Shot::default().eye, ..Default::default() }] {
            assert!(lens::at_sample(shot, 0, 1).is_err());
        }
    }

    #[test]
    fn meshes_have_valid_triangles_and_unit_normals() {
        let mut m = mesh::Mesh::default();
        m.block(Vec3::ZERO, Vec3::ONE);
        m.tube(&[Vec3::ZERO, Vec3::X, vec3(1., 1., 0.)], 0.1, 8);
        m.lathe(Vec3::ZERO, Vec3::Y, &[glam::vec2(0., 0.), glam::vec2(0., 1.), glam::vec2(1., 1.), glam::vec2(1., 0.)], 12);
        m.ring(Vec3::ZERO, Vec3::Z, 1., 0.1, 24, 8);
        m.sheet(4, 4, |u, v| vec3(u, 0., v), |_, _| true);
        assert_eq!(m.idx.len() % 3, 0);
        assert!(m.idx.iter().all(|&i| (i as usize) < m.verts.len()));
        assert!(m.verts.iter().all(|v| (v.norm().length() - 1.).abs() < 0.03));
    }
}
