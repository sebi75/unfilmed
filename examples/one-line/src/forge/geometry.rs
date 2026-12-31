//! Shapes for the furnace and the wafer.
use crate::mesh::{Mesh, Vertex};
use glam::{vec3, Mat3, Vec3};
use std::f32::consts::TAU;

pub(super) fn vertex(m: &mut Mesh, p: Vec3, n: Vec3, color: Vec3, mat: u8, uv: [f32; 2]) -> u32 {
    m.push(Vertex::new(p, n.normalize_or_zero(), color, mat, uv[0], uv[1], 0.))
}

pub(super) fn face(m: &mut Mesh, p: [Vec3; 4], n: Vec3, color: Vec3, mat: u8) {
    let b = m.base();
    for (i, q) in p.into_iter().enumerate() {
        vertex(m, q, n, color, mat, [(i == 1 || i == 2) as u8 as f32, (i >= 2) as u8 as f32]);
    }
    m.quad(b, b + 1, b + 2, b + 3);
}

fn tri(m: &mut Mesh, p: [Vec3; 3], n: Vec3, color: Vec3, mat: u8, uv: [f32; 2]) {
    let b = m.base();
    for q in p { vertex(m, q, n, color, mat, uv); }
    m.idx.extend([b, b + 1, b + 2]);
}

/// Real planar chamfers, including the eight triangular corner facets.
pub(super) fn block(m: &mut Mesh, c: Vec3, h: Vec3, bevel: f32, color: Vec3, mat: u8) {
    let b = bevel.min(h.min_element() * 0.85).max(0.00001);
    let axes = [Vec3::X, Vec3::Y, Vec3::Z];
    for i in 0..3 {
        let j = (i + 1) % 3;
        let k = (i + 2) % 3;
        for s in [-1., 1.] {
            let q = c + axes[i] * h[i] * s;
            let a = axes[j] * (h[j] - b);
            let d = axes[k] * (h[k] - b);
            face(m, [q - a - d, q + a - d, q + a + d, q - a + d], axes[i] * s, color, mat);
        }
    }
    for i in 0..3 {
        for j in (i + 1)..3 {
            let k = 3 - i - j;
            for si in [-1., 1.] {
                for sj in [-1., 1.] {
                    let a = c + axes[i] * (si * h[i]) + axes[j] * (sj * (h[j] - b));
                    let d = c + axes[i] * (si * (h[i] - b)) + axes[j] * (sj * h[j]);
                    let e = axes[k] * (h[k] - b);
                    face(m, [a - e, a + e, d + e, d - e], (axes[i] * si + axes[j] * sj).normalize(), color, mat);
                }
            }
        }
    }
    for x in [-1., 1.] {
        for y in [-1., 1.] {
            for z in [-1., 1.] {
                let s = vec3(x, y, z);
                let p = [c + s * vec3(h.x, h.y - b, h.z - b),
                         c + s * vec3(h.x - b, h.y, h.z - b),
                         c + s * vec3(h.x - b, h.y - b, h.z)];
                tri(m, p, s.normalize(), color, mat, [0., 0.]);
            }
        }
    }
}

pub(super) fn rod(m: &mut Mesh, a: Vec3, b: Vec3, radius: f32, sides: usize, color: Vec3, mat: u8) {
    let axis = (b - a).normalize();
    let reference = if axis.y.abs() > 0.9 { Vec3::X } else { Vec3::Y };
    let u = axis.cross(reference).normalize();
    let v = axis.cross(u).normalize();
    let start = m.base();
    for p in [a, b] {
        for i in 0..sides {
            let th = TAU * i as f32 / sides as f32;
            let n = u * th.cos() + v * th.sin();
            vertex(m, p + n * radius, n, color, mat, [i as f32 / sides as f32, (p - a).length() / (b - a).length()]);
        }
    }
    for i in 0..sides {
        let j = (i + 1) % sides;
        m.quad(start + i as u32, start + j as u32, start + (sides + j) as u32, start + (sides + i) as u32);
    }
    for (p, n) in [(a, -axis), (b, axis)] {
        let c = vertex(m, p, n, color, mat, [0.5, 0.5]);
        let ring = m.base();
        for i in 0..sides {
            let th = TAU * i as f32 / sides as f32;
            vertex(m, p + (u * th.cos() + v * th.sin()) * radius, n, color, mat, [0.5 + th.cos() * 0.5, 0.5 + th.sin() * 0.5]);
        }
        for i in 0..sides { m.idx.extend([c, ring + i as u32, ring + ((i + 1) % sides) as u32]); }
    }
}

/// Each change of slope owns its normals: crisp shoulders, smooth round barrels.
pub(super) fn lathe(m: &mut Mesh, c: Vec3, profile: &[(f32, f32)], sides: usize, color: Vec3, mat: u8) {
    for pair in profile.windows(2) {
        let ((y0, r0), (y1, r1)) = (pair[0], pair[1]);
        let slope = vec3(y1 - y0, -(r1 - r0), 0.).normalize_or_zero();
        let start = m.base();
        for (y, r) in [(y0, r0), (y1, r1)] {
            for i in 0..=sides {
                let u = i as f32 / sides as f32;
                let th = TAU * u;
                vertex(m, c + vec3(r * th.cos(), y, r * th.sin()),
                    vec3(th.cos() * slope.x, slope.y, th.sin() * slope.x), color, mat, [u, y.clamp(0., 1.)]);
            }
        }
        let row = (sides + 1) as u32;
        for i in 0..sides as u32 { m.quad(start + i, start + i + 1, start + row + i + 1, start + row + i); }
    }
}

pub(super) fn torus(m: &mut Mesh, c: Vec3, radius: f32, tube: f32, segments: usize, color: Vec3, mat: u8) {
    let start = m.base();
    let sides = 10;
    for i in 0..segments {
        let th = TAU * i as f32 / segments as f32;
        let radial = vec3(th.cos(), 0., th.sin());
        for j in 0..sides {
            let ph = TAU * j as f32 / sides as f32;
            let n = radial * ph.cos() + Vec3::Y * ph.sin();
            vertex(m, c + radial * radius + n * tube, n, color, mat, [i as f32 / segments as f32, j as f32 / sides as f32]);
        }
    }
    for i in 0..segments {
        for j in 0..sides {
            let a = start + (i * sides + j) as u32;
            let b = start + (((i + 1) % segments) * sides + j) as u32;
            let c1 = start + (((i + 1) % segments) * sides + (j + 1) % sides) as u32;
            let d = start + (i * sides + (j + 1) % sides) as u32;
            m.quad(a, b, c1, d);
        }
    }
}

/// Uneven six-sided quartz prism, with individually lit termination facets.
pub(super) fn crystal(m: &mut Mesh, radius: f32, seed: f32, mat: u8) {
    let mut low = [Vec3::ZERO; 6];
    let mut high = [Vec3::ZERO; 6];
    for i in 0..6 {
        let th = TAU * i as f32 / 6.;
        let r = radius * (1. + 0.1 * (i as f32 * 2.1 + seed * 13.).sin());
        low[i] = vec3(r * th.cos(), -radius * 0.56, r * th.sin());
        high[i] = vec3(r * th.cos() * 0.81, radius * 0.51, r * th.sin() * 0.81);
    }
    let top = vec3(radius * 0.09, radius * 1.48, -radius * 0.11);
    let bottom = vec3(-radius * 0.1, -radius * 1.15, radius * 0.08);
    for i in 0..6 {
        let j = (i + 1) % 6;
        let col = vec3(0.96, 0.62 + i as f32 * 0.025, 0.19);
        for p in [[low[i], low[j], high[j]], [low[i], high[j], high[i]], [high[i], high[j], top], [low[j], low[i], bottom]] {
            let mut n = (p[1] - p[0]).cross(p[2] - p[0]).normalize();
            if n.dot((p[0] + p[1] + p[2]) / 3.) < 0. { n = -n; }
            tri(m, p, n, col, mat, [seed, 0.]);
        }
    }
}

pub(super) fn wafer_uv(m: &mut Mesh, start: usize) {
    // Object coordinates survive the shader's rigid transfer and seating motion.
    for v in &mut m.verts[start..] {
        v.uv = [(v.p[0] / 3.4 + 0.5).clamp(0., 1.), (v.p[2] / 3.4 + 0.5).clamp(0., 1.)];
    }
}

pub(super) fn transform(m: &mut Mesh, start: usize, rotation: Mat3, translation: Vec3) {
    for v in &mut m.verts[start..] {
        v.p = (rotation * Vec3::from_array(v.p) + translation).to_array();
        v.set_normal(rotation * v.norm());
    }
}

/// Broken, asymmetric quartz habit: short stepped prism, chips and crown facets.
/// A stone rather than a perfect six-sided CAD jewel.
pub(super) fn hero_quartz(m: &mut Mesh, radius: f32, mat: u8) {
    let levels = [(-1.08, 0.20), (-0.63, 0.74), (-0.12, 1.0), (0.52, 0.80), (1.12, 0.31)];
    let mut rings = [[Vec3::ZERO; 9]; 5];
    for (j, &(y, scale)) in levels.iter().enumerate() {
        for i in 0..9 {
            let th = TAU * i as f32 / 9. + (j as f32 * 0.17).sin() * 0.08;
            let r = radius * scale * (0.9 + 0.14 * (i as f32 * 7.13 + j as f32).sin());
            rings[j][i] = vec3(r * th.cos() + y * radius * 0.13, y * radius,
                r * th.sin() + radius * 0.09 * (j as f32).sin());
        }
    }
    for j in 0..4 {
        for i in 0..9 {
            let k = (i + 1) % 9;
            for p in [[rings[j][i], rings[j][k], rings[j+1][k]],
                      [rings[j][i], rings[j+1][k], rings[j+1][i]]] {
                let mut n = (p[1]-p[0]).cross(p[2]-p[0]).normalize();
                if n.dot(p[0]+p[1]+p[2]) < 0. { n = -n; }
                tri(m, p, n, vec3(0.89, 0.69, 0.37), mat, [0.5, 0.]);
            }
        }
    }
    for (j, y, normal) in [(0, -1.16, -Vec3::Y), (4, 1.21, Vec3::Y)] {
        for i in 0..9 {
            tri(m, [rings[j][i], rings[j][(i+1)%9], vec3(0., y*radius, 0.)],
                normal, vec3(0.90, 0.72, 0.43), mat, [0.5, 0.]);
        }
    }
}
