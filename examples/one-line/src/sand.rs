//! 0 to 6 s. A fingertip cuts the curve into sand and frees one grain. The furrow and the grains move
//! in the vertex shader. The finger and the hero crystal are rebuilt for every shutter sample.

mod geometry;
mod hand;

use crate::{mesh::Mesh, Shot};
use glam::{vec3, Mat3, Quat, Vec3};

pub(super) const LENGTH: f32 = 0.15;

pub(super) fn ease(a: f32, b: f32, t: f32) -> f32 {
    let u = ((t - a) / (b - a)).clamp(0., 1.);
    u * u * (3. - 2. * u)
}

fn glide(a: f32, b: f32, t: f32) -> f32 {
    let u = ((t - a) / (b - a)).clamp(0., 1.);
    u * u * u * (u * (u * 6. - 15.) + 10.)
}

pub(super) fn progress(t: f32) -> f32 { ease(0.18, 3.58, t) }

pub(super) fn curve(u: f32) -> Vec3 {
    vec3((u - 0.5) * LENGTH, 0.,
        -4. * u * (1. - u) * (1.28 - 0.56 * u) * 0.135 * LENGTH)
}

pub(super) fn curve_side(u: f32) -> Vec3 {
    let slope = -0.135 * (5.12 - 14.72 * u + 6.72 * u * u);
    vec3(-slope, 0., 1.).normalize()
}

// Keep base() and relief() identical to sandBase / sandRelief in sand.wgsl.
pub(super) fn base(p: Vec3) -> f32 {
    0.00015 * (p.x * 89. + p.z * 33.).sin()
        + 0.00009 * (p.z * 167. - p.x * 21.).sin()
        + 0.000035 * (p.x * 713. + p.z * 529.).sin()
        + 0.000017 * (p.x * 1731. - p.z * 1217.).cos()
}

pub(super) fn closest(p: Vec3, front: f32) -> f32 {
    let mut u = (p.x / LENGTH + 0.5).clamp(0., front);
    for _ in 0..3 {
        let q = curve(u) - vec3(p.x, 0., p.z);
        let tangent = vec3(LENGTH, 0., -LENGTH * 0.135 * (5.12 - 14.72*u + 6.72*u*u));
        let bend = vec3(0., 0., -LENGTH * 0.135 * (-14.72 + 13.44*u));
        u = (u - q.dot(tangent) / (tangent.length_squared() + q.dot(bend)).max(0.008))
            .clamp(0., front);
    }
    u
}

pub(super) fn relief(p: Vec3, t: f32) -> f32 {
    let u = closest(p, progress(t));
    let d = (vec3(p.x, 0., p.z) - curve(u)).length();
    // A shallow finger furrow in damp granular sand, not a machined slot.
    // The centerline stays exact; only the banks and compressed bed vary.
    let broken = 0.55*(u*217.+p.z*613.).sin()+0.30*(u*593.-p.z*431.).sin();
    let width = 0.00265*(1.+0.105*broken);
    let trough = -0.00086 * (-(d / width).powi(2)).exp();
    let berm = 0.00069 * (-((d - width - 0.00105 - 0.00022*broken) / 0.00112).powi(2)).exp()
        * (0.82+0.18*(u*367.+p.z*811.).sin());
    let torn = 0.000075*(u*881.+p.z*1800.).sin()*(u*337.-p.z*970.).cos()
        * (-((d-width-0.0008)/0.0018).powi(2)).exp();
    base(p) + (trough + berm + torn) * ease(0.08, 0.28, t)
}

/// Release comes after the finger stops. Distance drives rotation, rather than
/// a decorative spin independent of the ridge. The body always rests on relief.
pub(super) fn crystal(t: f32) -> (Vec3, Quat) {
    let age = (t - 4.4).max(0.);
    let distance = 0.0078 * (1. - (-2.2 * age * age).exp());
    let side = curve_side(0.975);
    let mut center = curve(0.975) + side * (0.00465 + distance);
    let axis = Vec3::Y.cross(side).normalize();
    let outgoing = vec3(0.12, 0.29, 1.).normalize();
    let right = Vec3::Y.cross(outgoing).normalize();
    let up = outgoing.cross(right);
    // Same original nine-sided habit and terminal view as forge's hero.
    // Pick the INITIAL roll phase to land here; never morph or snap at the cut.
    let forge_orientation = Quat::from_mat3(&Mat3::from_cols(right,up,outgoing))
        * Quat::from_rotation_x(0.2) * Quat::from_rotation_y(0.15);
    let terminal_distance = 0.0078*(1.-(-2.2_f32*1.6*1.6).exp());
    let rotation = Quat::from_axis_angle(axis,(distance-terminal_distance)/0.0013)
        * forge_orientation;
    let points = geometry::crystal_points();
    // Support against every vertex of the actual slope, not a bounding sphere
    // or a flat plane: the last supporting facet becomes the next pivot.
    let support = points.iter().map(|p| {
        let offset = rotation * *p;
        relief(center + offset, t) - offset.y
    }).fold(f32::NEG_INFINITY, f32::max);
    center.y = support + 0.000012;
    (center, rotation)
}

pub fn build(m: &mut Mesh) { geometry::build(m); }

pub fn animate(m: &mut Mesh, t: f32) {
    hand::build(m, t);
    let (center, rotation) = crystal(t);
    geometry::hero(m, center, rotation);
}

pub fn camera(t: f32) -> Shot {
    let tip = curve(progress(t));
    let rise = glide(1.05, 3.80, t);
    let dive = glide(4.35, 6., t);
    let macro_aim = tip + vec3(-0.0021, 0.0002, 0.0007);
    let macro_eye = tip + vec3(-0.0128, 0.0049, 0.0164);

    // 2:1 framing: a .15 m curve spans .67 of screen width. The baseline
    // lands at y=.59. Stay six degrees off vertical to avoid the host's
    // near-pole up-axis switch and preserve left-to-right screen orientation.
    let overview_aim = vec3(0., 0., -0.01012);
    let overview_distance = (LENGTH / 0.67 / 2.) / (2. * 16_f32.to_radians().tan());
    let overview_eye = overview_aim
        + vec3(0., 6_f32.to_radians().cos(), 6_f32.to_radians().sin()) * overview_distance;
    let (hero, spin) = crystal(t);
    let outgoing = vec3(0.12, 0.29, 1.).normalize();
    let screen_right = Vec3::Y.cross(outgoing).normalize();
    let screen_up = outgoing.cross(screen_right).normalize();
    let (mut low, mut high) = (f32::INFINITY, f32::NEG_INFINITY);
    for p in geometry::crystal_points() {
        let projected = (spin * p).dot(screen_up);
        low = low.min(projected); high = high.max(projected);
    }
    let final_aim = hero + screen_up * ((low + high) * 0.5);
    // Forge 144 occupies ~47% frame height in the reviewed cut02.
    let close_distance = (high - low) / (2.*0.47*16_f32.to_radians().tan());
    let close_eye = final_aim + outgoing * close_distance;
    let aim = macro_aim.lerp(overview_aim, rise).lerp(final_aim, dive);
    let eye = macro_eye.lerp(overview_eye, rise).lerp(close_eye, dive);
    let aperture = (0.00125 * (1. - rise) + 0.00022 * rise) * (1. - dive)
        + 0.00085 * dive;
    Shot {
        eye, aim, fov: 38. - 6. * rise, bank: 0., blur: 0., focus: eye.distance(aim), aperture,
        light: vec3(-0.30, 0.34, -0.89).normalize(),
        center: (tip+vec3(0.,0.016,0.)).lerp(vec3(0.,0.016,-0.007),rise).lerp(hero,dive),
        radius: (0.09*(1.-rise)+0.155*rise)*(1.-dive)+0.024*dive,
        near: 0.00015, far: 3., exposure: 1.08, bloom: 0.16,
    }
}
