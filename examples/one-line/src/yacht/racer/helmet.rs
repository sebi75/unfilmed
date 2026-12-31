//! Helmet and face use metres throughout. The origin is under the jaw, with
//! the brow toward local -Z. All parts share one rigid, animated head frame.
use super::super::geometry::*;
use crate::mesh::Mesh;
use glam::{Vec3, vec3};
use std::f32::consts::{FRAC_PI_2, PI, TAU};

const NAVY: Vec3 = vec3(0.016, 0.036, 0.076);
const SEAL: Vec3 = vec3(0.012, 0.016, 0.021);

// The brow clears the lens, the sides cover the temples, and the low rear
// skirt overlaps the nape. A flattened crown rolls into the longer rear shell.
fn shell(a: f32, v: f32) -> Vec3 {
    let c = a.cos();
    let rim = 0.048 + 0.036 * smooth(-1., 0.10, c) + 0.077 * smooth(0.21, 0.70, c);
    let angle = FRAC_PI_2 * v;
    let radius = angle.cos().max(0.).powf(0.78) * (0.945 + 0.064 * smooth(0., 0.30, v));
    let rear = 0.012 * (1. - smooth(-0.95, 0.35, c)) * (1. - v);
    vec3(0.113 * radius * a.sin(), rim + (0.257 - rim) * angle.sin(),
        0.005 + rear - (0.138 + 0.011 * smooth(0.5, 1., c)) * radius * c)
}

// Wraparound shield with a nose cutout and a rolled lower edge.
fn lens(a: f32, v: f32) -> Vec3 {
    let side = (a / 1.34).abs();
    let bottom = 0.088 + 0.018 * side.powi(2) + 0.014 * (1. - smooth(0., 0.28, a.abs()));
    let top = 0.168 - 0.025 * side.powi(3);
    let r = 1. + 0.036 * (PI * v).sin() - 0.026 * (1. - v);
    vec3(0.113 * a.sin() * r, bottom + (top - bottom) * v, -0.145 * a.cos() * r - 0.003)
}

fn face(m: &mut Mesh) {
    // Width, plane of the cheekbones, jaw taper and chin projection change
    // independently. The crown of the head continues inside the helmet.
    patch(m, 52, 32, 133, vec3(0.48, 0.249, 0.145), |u, v| {
        let a = (u - 0.5) * TAU;
        let width = 0.038 + 0.050 * smooth(0., 0.43, v);
        let jaw = 0.035 * (1. - smooth(0., 0.38, v));
        let cheek = 0.008 * (1. - smooth(0., 0.26, (v - 0.39).abs()))
            * (1. - smooth(0., 0.56, (a.abs() - 0.65).abs()));
        vec3((width + cheek) * a.sin(), 0.003 + 0.210 * v,
            -0.012 - jaw - (0.074 + 0.023 * smooth(0.08, 0.4, v) + cheek) * a.cos())
    });
    ellipsoid(m, vec3(0., 0.022, -0.093), vec3(0.041, 0.022, 0.030), 133, vec3(0.41, 0.204, 0.125));
    // Narrow nose bridge under the visor, a warmer tip, nostrils and lips.
    patch(m, 24, 14, 133, vec3(0.55, 0.266, 0.154), |u, v| {
        let a = (u - 0.5) * PI;
        let width = 0.019 - 0.009 * v;
        vec3(width * a.sin(), 0.069 + 0.058 * v, -0.103 - (0.036 - 0.016 * v) * a.cos())
    });
    ellipsoid(m, vec3(0., 0.074, -0.130), vec3(0.018, 0.012, 0.014), 133, vec3(0.52, 0.234, 0.135));
    for side in [-1., 1.] {
        ellipsoid(m, vec3(0.011 * side, 0.066, -0.133), vec3(0.0045, 0.0025, 0.004), 139, SEAL);
    }
    let mouth: Vec<_> = (0..=16).map(|i| {
        let k = i as f32 / 8. - 1.;
        vec3(0.027 * k, 0.044 - 0.002 * k * k, -0.113 + 0.009 * k * k)
    }).collect();
    tube(m, &mouth, 0.0020, 6, 139, vec3(0.14, 0.046, 0.030));
}

pub(super) fn build(m: &mut Mesh) {
    face(m);
    patch(m, 88, 32, 114, NAVY, |u, v| shell((u - 0.5) * TAU, v));
    let edge: Vec<_> = (0..=100).map(|i| shell((i as f32 / 100. - 0.5) * TAU, 0.)).collect();
    tube(m, &edge, 0.0055, 9, 131, SEAL);
    // A short, swept peak throws a physical shadow across the visor.
    patch(m, 40, 6, 137, NAVY, |u, v| {
        let a = (u - 0.5) * 1.75;
        let extension = (1. - (a / 0.875).powi(2)) * v;
        shell(a, 0.018) + vec3(0.008 * a.sin(), -0.006 * extension, -0.031 * extension)
    });
    patch(m, 56, 18, 115, vec3(0.012, 0.042, 0.060), |u, v| lens((u - 0.5) * 2.68, v));
    for v in [0., 1.] {
        let rim: Vec<_> = (0..=56).map(|i| lens((i as f32 / 56. - 0.5) * 2.68, v)).collect();
        tube(m, &rim, 0.0035, 8, 131, SEAL);
    }
    for side in [-1., 1.] {
        // Ear coverage continues the silhouette down to the webbing anchors.
        ellipsoid(m, vec3(0.089 * side, 0.093, 0.012), vec3(0.020, 0.054, 0.052), 137, NAVY);
        let pin = vec3(0.109 * side, 0.117, -0.033);
        rope(m, pin - Vec3::X * side * 0.007, pin + Vec3::X * side * 0.005, 0.011, 138, METAL);
        rope(m, pin + Vec3::X * side * 0.005, pin + Vec3::X * side * 0.007, 0.005, 131, SEAL);
        // Low-profile inset channels follow the shell all the way over the crown.
        for offset in [0., 0.30] {
            let channel: Vec<_> = (0..=16).map(|i| {
                let q = i as f32 / 16.;
                shell(side * (0.76 + offset + 1.08 * q), 0.58 + 0.11 * q)
            }).collect();
            tube(m, &channel, 0.004, 7, 131, SEAL);
        }
        // Forked webbing from the ear cup to a single load-bearing chin cup.
        let fork = vec3(0.076 * side, 0.047, -0.053);
        for anchor in [vec3(0.105 * side, 0.112, -0.037), vec3(0.099 * side, 0.088, 0.051)] {
            patch(m, 5, 10, 131, SEAL, |u, v| {
                let p = anchor.lerp(fork, v);
                p + vec3(0.007 * side * (PI * v).sin(), 0., 0.015 * (u - 0.5))
            });
        }
        patch(m, 6, 14, 131, SEAL, |u, v| {
            let p = fork.lerp(vec3(0., -0.004, -0.090), v);
            p + vec3(0.012 * side * (PI * v).sin(), -0.015 * (PI * v).sin(), 0.021 * (u - 0.5))
        });
        block(m, fork, vec3(0.006, 0.009, 0.012), 138, METAL);
    }
    ellipsoid(m, vec3(0., 0.001, -0.086), vec3(0.040, 0.009, 0.030), 131, SEAL);
}
