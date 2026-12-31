//! Where on the lens, where in the pixel and when in the shutter each sample is taken.
use crate::{Result, Shot};
use glam::{Mat4, Quat, Vec2, Vec3};

pub const FPS: f32 = 24.0;
const SHUTTER: f32 = 0.42;

pub struct Lens {
    pub shot: Shot,
    pub tan_half_fov: f32,
    pupil: Vec2,
}

fn axes(shot: &Shot) -> (Vec3, Vec3) {
    let forward = (shot.aim - shot.eye).normalize();
    let reference = if forward.dot(Vec3::Y).abs() > 0.999 { Vec3::Z } else { Vec3::Y };
    let up = Quat::from_axis_angle(forward, shot.bank) * reference;
    let right = forward.cross(up).normalize();
    (right, right.cross(forward).normalize())
}

// Antipodal equal-area strata: no pupil-centroid drift between frames.
fn pupil_disk(sample: u32, samples: u32) -> Vec2 {
    if samples == 1 || (!samples.is_multiple_of(2) && sample == samples - 1) {
        return Vec2::ZERO;
    }
    let pairs = samples / 2;
    let pair = sample / 2;
    let radius = ((pair as f32 + 0.5) / pairs as f32).sqrt();
    let angle = pair as f32 * 2.399_963_1 + std::f32::consts::FRAC_PI_6;
    let sign = if sample.is_multiple_of(2) { 1.0 } else { -1.0 };
    Vec2::new(angle.cos(), angle.sin()) * (radius * sign)
}

pub fn at_sample(mut shot: Shot, sample: u32, samples: u32) -> Result<Lens> {
    if !shot.eye.is_finite() || !shot.aim.is_finite() || !shot.light.is_finite()
        || !shot.center.is_finite() || shot.eye.distance_squared(shot.aim) < 1e-12
        || shot.light.length_squared() < 1e-12
        || ![shot.fov, shot.bank, shot.focus, shot.aperture, shot.radius,
            shot.near, shot.far, shot.exposure, shot.bloom].iter().all(|v| v.is_finite())
        || !(0.1..179.0).contains(&shot.fov) || shot.focus <= 0.0
        || shot.aperture < 0.0 || shot.radius <= 0.0 || shot.near <= 0.0
        || shot.far <= shot.near || shot.exposure < 0.0 || shot.bloom < 0.0 {
        return Err("invalid scene Shot: finite camera, positive focus/radius/frustum and nonnegative aperture/exposure/bloom required".into());
    }
    shot.light = shot.light.normalize();
    let pupil = pupil_disk(sample, samples) * shot.aperture;
    let (right, up) = axes(&shot);
    let shift = right * pupil.x + up * pupil.y;
    shot.eye += shift;
    shot.aim += shift;
    Ok(Lens { tan_half_fov: (shot.fov.to_radians() * 0.5).tan(), shot, pupil })
}

impl Lens {
    pub fn matrices(&self, width: u32, height: u32, jitter: Vec2) -> (Mat4, Mat4) {
        let (_, up) = axes(&self.shot);
        let s = self.shot;
        let view = Mat4::look_at_rh(s.eye, s.aim, up);
        let aspect = width as f32 / height as f32;
        let mut projection = Mat4::perspective_rh(s.fov.to_radians(), aspect, s.near, s.far);
        // Parallel displaced pupils; cancel parallax exactly on the axial focus plane.
        // Aperture is already a WORLD-UNIT radius; no image-space scaling is applied.
        projection.z_axis.x -= self.pupil.x / (s.focus * self.tan_half_fov * aspect);
        projection.z_axis.y -= self.pupil.y / (s.focus * self.tan_half_fov);
        projection.z_axis.x -= 2.0 * jitter.x / width as f32;
        projection.z_axis.y += 2.0 * jitter.y / height as f32;
        let vp = projection * view;
        (vp, vp.inverse())
    }
    pub fn sun_matrix(&self) -> Mat4 {
        let s = self.shot;
        let up = if s.light.dot(Vec3::Y).abs() > 0.999 { Vec3::Z } else { Vec3::Y };
        let view = Mat4::look_at_rh(s.center + s.light * (2.0 * s.radius), s.center, up);
        Mat4::orthographic_rh(-s.radius, s.radius, -s.radius, s.radius,
            s.radius * 0.001, s.radius * 4.0) * view
    }
}

fn radical_inverse(mut n: u32, base: u32) -> f32 {
    let mut result = 0.0;
    let mut scale = 1.0 / base as f32;
    while n > 0 { result += (n % base) as f32 * scale; n /= base; scale /= base as f32; }
    result
}

pub fn jitters(count: u32) -> Vec<Vec2> {
    if count == 1 { return vec![Vec2::ZERO]; }
    let mut points: Vec<Vec2> = (1..=count)
        .map(|i| Vec2::new(radical_inverse(i, 2), radical_inverse(i, 3))).collect();
    let mean = points.iter().copied().sum::<Vec2>() / count as f32;
    for point in &mut points { *point -= mean; }
    points
}

pub fn sample_time(frame: u32, sample: u32, samples: u32) -> f32 {
    let phase = (sample as f32 + 0.5) / samples as f32 - 0.5;
    // Each local FRAME owns its shutter. Never blend across an integer-frame cut.
    let fraction = (0.5 + phase * SHUTTER).clamp(0.0001, 0.9999);
    (frame as f32 + fraction) / FPS
}
