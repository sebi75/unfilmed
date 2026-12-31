//! Shapes for the boat, in metres.
use crate::mesh::{Mesh, Vertex};
use glam::{vec3, Vec3};
use std::f32::consts::{PI, TAU};

pub(super) const CARBON: Vec3 = vec3(0.055, 0.065, 0.075);
pub(super) const ORANGE: Vec3 = vec3(1.0, 0.16, 0.008);
pub(super) const WHITE: Vec3 = vec3(0.91, 0.94, 0.96);
pub(super) const METAL: Vec3 = vec3(0.43, 0.47, 0.51);

pub(super) fn vertex(m: &mut Mesh, p: Vec3, n: Vec3, color: Vec3, mat: u8, uv: [f32; 2]) -> u32 {
    m.push(Vertex::new(p, n.normalize_or_zero(), color, mat, uv[0].clamp(0., 1.), uv[1].clamp(0., 1.), 0.))
}

pub(super) fn patch<F: Fn(f32, f32) -> Vec3>(m: &mut Mesh, nu: usize, nv: usize, mat: u8, color: Vec3, f: F) {
    let first = m.base();
    for j in 0..=nv {
        for i in 0..=nu {
            let u = i as f32 / nu as f32;
            let v = j as f32 / nv as f32;
            let d = 0.0002;
            let du = f((u + d).min(1.), v) - f((u - d).max(0.), v);
            let dv = f(u, (v + d).min(1.)) - f(u, (v - d).max(0.));
            let n = du.cross(dv).normalize_or_zero();
            vertex(m, f(u, v), if n.length_squared() > 0.1 { n } else { Vec3::Y }, color, mat, [u, v]);
        }
    }
    for j in 0..nv {
        for i in 0..nu {
            let a = first + (j * (nu + 1) + i) as u32;
            m.quad(a, a + 1, a + nu as u32 + 2, a + nu as u32 + 1);
        }
    }
}

pub(super) fn panel(m: &mut Mesh, corners: [Vec3; 4], mat: u8, color: Vec3) {
    patch(m, 1, 1, mat, color, |u, v| corners[0].lerp(corners[1], u).lerp(corners[3].lerp(corners[2], u), v));
}

pub(super) fn tube(m: &mut Mesh, points: &[Vec3], radius: f32, sides: usize, mat: u8, color: Vec3) {
    if points.len() < 2 { return; }
    let first = m.base();
    let mut previous = Vec3::ZERO;
    for (i, &p) in points.iter().enumerate() {
        let tangent = (points[(i + 1).min(points.len() - 1)] - points[i.saturating_sub(1)]).normalize_or_zero();
        let mut radial = tangent.cross(if tangent.y.abs() < 0.93 { Vec3::Y } else { Vec3::Z }).normalize_or_zero();
        let carried = previous - tangent * previous.dot(tangent);
        if carried.length_squared() > 0.001 { radial = carried.normalize(); }
        previous = radial;
        let other = tangent.cross(radial);
        for k in 0..=sides {
            let angle = k as f32 / sides as f32 * TAU;
            let n = radial * angle.cos() + other * angle.sin();
            vertex(m, p + n * radius, n, color, mat, [i as f32 / (points.len() - 1) as f32, k as f32 / sides as f32]);
        }
    }
    for j in 0..points.len() - 1 {
        for k in 0..sides {
            let a = first + (j * (sides + 1) + k) as u32;
            m.quad(a, a + 1, a + sides as u32 + 2, a + sides as u32 + 1);
        }
    }
    for (j, direction) in [(0, -1.), (points.len() - 1, 1.)] {
        let n = (points[(j + 1).min(points.len() - 1)] - points[j.saturating_sub(1)]).normalize_or_zero() * direction;
        let center = vertex(m, points[j], n, color, mat, [0.5, 0.5]);
        for k in 0..sides {
            let a = first + (j * (sides + 1) + k) as u32;
            if j == 0 { m.idx.extend([center, a + 1, a]); } else { m.idx.extend([center, a, a + 1]); }
        }
    }
}

pub(super) fn rope(m: &mut Mesh, a: Vec3, b: Vec3, radius: f32, mat: u8, color: Vec3) {
    tube(m, &[a, b], radius, 8, mat, color);
}

pub(super) fn ellipsoid(m: &mut Mesh, center: Vec3, radius: Vec3, mat: u8, color: Vec3) {
    patch(m, 32, 20, mat, color, |u, v| {
        let longitude = -TAU * u;
        let latitude = PI * (0.0001 + v * 0.9998);
        center + radius * vec3(longitude.sin() * latitude.sin(), latitude.cos(), longitude.cos() * latitude.sin())
    });
}

pub(super) fn ring(m: &mut Mesh, center: Vec3, a: Vec3, b: Vec3, radius: f32, thickness: f32, mat: u8, color: Vec3) {
    let path: Vec<_> = (0..=48).map(|i| {
        let theta = TAU * i as f32 / 48.;
        center + radius * (a * theta.cos() + b * theta.sin())
    }).collect();
    tube(m, &path, thickness, 8, mat, color);
}

pub(super) fn block(m: &mut Mesh, center: Vec3, half: Vec3, mat: u8, color: Vec3) {
    for (normal, a, b) in [(Vec3::X, Vec3::Y, Vec3::Z), (Vec3::Y, Vec3::Z, Vec3::X), (Vec3::Z, Vec3::X, Vec3::Y)] {
        for sign in [-1., 1.] {
            let c = center + normal * half * sign;
            panel(m, [c - a * half - b * half * sign, c + a * half - b * half * sign,
                c + a * half + b * half * sign, c - a * half + b * half * sign], mat, color);
        }
    }
}

pub(super) fn smooth(a: f32, b: f32, x: f32) -> f32 {
    let u = ((x - a) / (b - a)).clamp(0., 1.);
    u * u * (3. - 2. * u)
}

pub(super) fn width(x: f32) -> f32 {
    1.30 * smooth(-4.8, -1.1, x).powf(0.58) * (1. - 0.16 * smooth(0.6, 4.2, x))
}

pub(super) fn sheer(x: f32) -> f32 { 0.62 + 0.045 * (1. - smooth(-4.8, -2.0, x)) }

pub(super) fn hull_point(x: f32, angle: f32) -> Vec3 {
    let s = (PI * angle).sin().max(0.);
    let depth = (sheer(x) + 0.30) * (0.72 + 0.28 * smooth(-4.8, -2.3, x));
    vec3(x, sheer(x) - depth * s.powf(0.63), -width(x) * (PI * angle).cos())
}

pub(super) fn main_point(u: f32, v: f32, side: f32) -> Vec3 {
    let y = 1.46 + v * 10.37;
    let luff = -1.15 + 0.40 * (y - 0.64) / 11.36;
    let chord = 3.95 * (1. - 0.65 * v.powf(1.55));
    vec3(luff + chord * u, y + 0.10 * u * (1. - v),
        u * 0.30 + 0.29 * (PI * u).sin() * (0.30 + 0.70 * (PI * v).sin().max(0.).powf(0.4)) + side * 0.006)
}

pub(super) fn jib_point(u: f32, v: f32, side: f32) -> Vec3 {
    let y = 0.87 + 8.96 * v;
    let luff = -4.45 + 3.60 * v;
    let chord = 3.03 * (1. - v) + 0.018;
    vec3(luff + chord * u, y + 0.42 * u * (1. - v),
        -0.045 + u * 0.35 + 0.23 * (PI * u).sin() * (1. - 0.65 * v) + side * 0.005)
}
