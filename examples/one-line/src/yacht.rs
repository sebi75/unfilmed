//! The racing boat: hull, rig and sailor. All of its motion is in yacht.wgsl.
mod geometry;
mod racer;

use crate::mesh::Mesh;
use geometry::*;
use glam::{vec3, Vec3};
use std::f32::consts::{PI, TAU};

pub fn build(m: &mut Mesh) {
    hull(m);
    hardware(m);
    rig(m);
    rudder(m);
    racer::build(m);
}

/// Intentionally empty. Do not clear the shared dynamic mesh or apply CPU lift.
pub fn animate(_m: &mut Mesh, _t: f32) {}

fn hull(m: &mut Mesh) {
    // Fine wave-piercing stem, flared shoulders, broad low-drag planing stern.
    // Both halves use outward winding; deepest hull point is exactly -0.30 m.
    patch(m, 180, 64, 80, CARBON, |u, v| hull_point(-4.8 + 9.0 * u, v));
    patch(m, 64, 16, 80, CARBON, |u, v| {
        let p = hull_point(4.2, 1. - u);
        p.lerp(vec3(4.2, sheer(4.2), p.z), v)
    });
    // Deck strips preserve a genuinely open recessed cockpit, rather than a
    // black rectangle pasted onto a continuous deck surface.
    for (xa, xb) in [(-4.8, 0.30), (3.48, 4.2)] {
        patch(m, 72, 32, 81, CARBON, |u, v| {
            let x = xa + (xb - xa) * u;
            vec3(x, sheer(x) + 0.028 * (1. - (2. * v - 1.).powi(2)), width(x) * (1. - 2. * v))
        });
    }
    for side in [-1., 1.] {
        patch(m, 90, 14, 81, CARBON, |u, v| {
            let x = 0.30 + 3.18 * u;
            let across = if side > 0. { 1. - v } else { v };
            let z = side * (0.69 + (width(x) - 0.69) * across);
            vec3(x, sheer(x) + 0.016 * (1. - across), z)
        });
        let coaming: Vec<_> = (0..=70).map(|i| {
            let x = 0.32 + 3.14 * i as f32 / 70.;
            vec3(x, 0.65, side * 0.69)
        }).collect();
        tube(m, &coaming, 0.032, 10, 80, CARBON);
        panel(m, [vec3(0.31, 0.19, side * 0.55), vec3(3.47, 0.19, side * 0.55),
            vec3(3.47, 0.635, side * 0.69), vec3(0.31, 0.635, side * 0.69)], 80, CARBON);
        // Continuous orange razor stripe along the sheer, with white pinline.
        for (radius, drop, tag, color) in [(0.018, 0.037, 82, ORANGE), (0.005, 0.075, 83, WHITE)] {
            let points: Vec<_> = (0..=180).map(|i| {
                let x = -4.76 + 8.93 * i as f32 / 180.;
                vec3(x, sheer(x) - drop, side * (width(x) + 0.006))
            }).collect();
            tube(m, &points, radius, 8, tag, color);
        }
        // Restrained gunwale and toe stops. No decorative lifelines through racer.
        for i in 0..16 {
            let x = -2.5 + i as f32 * 0.40;
            block(m, vec3(x, 0.658, side * (width(x) - 0.075)), vec3(0.065, 0.020, 0.018), 94, CARBON);
        }
    }
    panel(m, [vec3(0.31, 0.19, -0.55), vec3(0.31, 0.19, 0.55), vec3(3.47, 0.19, 0.55), vec3(3.47, 0.19, -0.55)], 94, CARBON);
    for x in [0.30, 3.48] {
        panel(m, [vec3(x, 0.19, -0.55), vec3(x, 0.19, 0.55), vec3(x, 0.635, 0.69), vec3(x, 0.635, -0.69)], 80, CARBON);
    }
    // Sculpted, flush inspection hatch with perimeter seal and countersunk heads.
    block(m, vec3(-2.35, 0.663, 0.), vec3(0.43, 0.018, 0.33), 80, CARBON);
    block(m, vec3(-2.35, 0.684, 0.), vec3(0.39, 0.008, 0.29), 86, vec3(0.045, 0.065, 0.09));
    for x in [-2.72, -1.98] { for z in [-0.27, 0.27] {
        ellipsoid(m, vec3(x, 0.698, z), vec3(0.015, 0.006, 0.015), 84, METAL);
    }}
    // Foot straps have an actual raised bridge for each planted boot.
    for x in [0.83, 1.84] {
        let path = [vec3(x - 0.15, 0.65, 1.02), vec3(x - 0.10, 0.76, 1.02),
            vec3(x + 0.10, 0.76, 1.02), vec3(x + 0.15, 0.65, 1.02)];
        tube(m, &path, 0.026, 8, 94, CARBON);
    }
}

fn hardware(m: &mut Mesh) {
    for side in [-1., 1.] {
        for x in [-0.16, 2.30] {
            let c = vec3(x, 0.69, side * 0.84);
            // Flared base, ribbed drum, self-tailing jaws, polished central boss.
            for (y, radius, thick, tag) in [(0., 0.125, 0.027, 80), (0.13, 0.100, 0.025, 84), (0.18, 0.113, 0.018, 80)] {
                ring(m, c + Vec3::Y * y, Vec3::X, Vec3::Z, radius, thick, tag, if tag == 84 { METAL } else { CARBON });
            }
            rope(m, c, c + Vec3::Y * 0.17, 0.075, 84, METAL);
            for k in 0..20 {
                let a = k as f32 / 20. * TAU;
                rope(m, c + vec3(a.cos() * 0.081, 0.025, a.sin() * 0.081),
                    c + vec3(a.cos() * 0.081, 0.13, a.sin() * 0.081), 0.006, 80, CARBON);
            }
            let winding: Vec<_> = (0..=108).map(|k| {
                let theta = k as f32 / 108. * TAU * 3.;
                c + vec3(theta.cos() * 0.091, 0.037 + k as f32 / 108. * 0.075, theta.sin() * 0.091)
            }).collect();
            tube(m, &winding, 0.007, 6, 85, vec3(0.67, 0.70, 0.72));
        }
        // Jib sheets lead through an actual deck block to the loaded winch.
        let deck_block = vec3(-0.47, 0.72, side * 0.86);
        ring(m, deck_block, Vec3::X, Vec3::Y, 0.055, 0.017, 84, METAL);
        rope(m, jib_point(1., 0., 0.), deck_block, 0.008, 98, WHITE);
        rope(m, deck_block, vec3(-0.16, 0.77, side * 0.84), 0.008, 85, WHITE);
        for x in [-0.64, 2.75] {
            block(m, vec3(x, 0.665, side * 0.93), vec3(0.07, 0.022, 0.035), 84, METAL);
            for dx in [-0.043, 0.043] {
                ellipsoid(m, vec3(x + dx, 0.69, side * 0.93), vec3(0.009, 0.006, 0.009), 80, CARBON);
            }
        }
    }
    // Transverse mainsheet traveller and small car/sheaves.
    rope(m, vec3(1.92, 0.68, -1.04), vec3(1.92, 0.68, 1.04), 0.028, 84, METAL);
    block(m, vec3(1.92, 0.74, 0.31), vec3(0.095, 0.035, 0.08), 80, CARBON);
    for z in [0.25, 0.37] { ring(m, vec3(1.92, 0.83, z), Vec3::X, Vec3::Y, 0.062, 0.019, 84, METAL); }
    // Coiled spare line rests in cockpit, not floating above it.
    for k in 0..5 {
        ring(m, vec3(2.8, 0.205 + 0.007 * k as f32, -0.23), Vec3::X, Vec3::Z,
            0.125 + k as f32 * 0.011, 0.006, 85, vec3(0.49, 0.53, 0.56));
    }
}

fn rig(m: &mut Mesh) {
    // Aero-section mast, raked 400 mm over 11.36 m; remains attached to deck.
    patch(m, 40, 100, 89, CARBON, |u, v| {
        let angle = TAU * u;
        let taper = 1. - 0.52 * v;
        vec3(-1.15 + 0.40 * v + 0.125 * taper * angle.cos(), 0.64 + 11.36 * v, 0.074 * taper * angle.sin())
    });
    ellipsoid(m, vec3(-0.75, 12., 0.), vec3(0.06, 0.018, 0.038), 89, CARBON);
    for side in [-1., 1.] {
        // Continuous tension path through both spreader tips to the chainplate.
        tube(m, &[vec3(-0.86, 9.10, 0.),
            vec3(-1.15 + 0.40 * (7.80 - 0.64) / 11.36 + 0.12, 7.70, side * 0.52),
            vec3(-1.15 + 0.40 * (4.55 - 0.64) / 11.36 + 0.12, 4.45, side * 0.73),
            vec3(-0.63, 0.70, side * 1.04)], 0.007, 8, 85, METAL);
        rope(m, vec3(-0.97, 5.7, 0.), vec3(-0.63, 0.70, side * 1.04), 0.006, 85, METAL);
        for (y, reach) in [(4.55, 0.73), (7.80, 0.52)] {
            let x = -1.15 + 0.40 * (y - 0.64) / 11.36;
            rope(m, vec3(x, y, 0.), vec3(x + 0.12, y - 0.10, side * reach), 0.024, 89, CARBON);
        }
    }
    rope(m, jib_point(0., 0., 0.), jib_point(0., 1., 0.), 0.007, 85, METAL);
    for side in [-1., 1.] {
        // Shell thickness, independent outward normals on both sail faces.
        patch(m, 64, 130, 87, CARBON, |u, v| main_point(if side > 0. { u } else { 1. - u }, v, side));
        patch(m, 52, 100, 88, vec3(0.12, 0.14, 0.16), |u, v| jib_point(if side > 0. { u } else { 1. - u }, v, side));
        for j in 0..12 {
            let v = 0.055 + j as f32 * 0.082;
            let points: Vec<_> = (0..=48).map(|i| main_point(i as f32 / 48., v, side * 1.8)).collect();
            tube(m, &points, if j > 9 { 0.013 } else { 0.009 }, 7, 90, vec3(0.15, 0.17, 0.19));
        }
        // Radial load paths fan from the clew into the membrane.
        for j in 0..15 {
            let end_v = 0.12 + 0.85 * j as f32 / 14.;
            let points: Vec<_> = (0..=72).map(|i| {
                let q = i as f32 / 72.;
                main_point(1. - q, end_v * q.powf(0.85), side * 1.8)
            }).collect();
            tube(m, &points, 0.0035, 5, 91, vec3(0.31, 0.33, 0.35));
        }
        for j in 1..9 {
            let points: Vec<_> = (0..=48).map(|i| jib_point(i as f32 / 48., j as f32 / 10., side * 1.8)).collect();
            tube(m, &points, 0.006, 6, 92, vec3(0.20, 0.22, 0.24));
        }
    }
    // Bolt ropes on each sail boundary make the tapered square top legible.
    for edge in 0..4 {
        let points: Vec<_> = (0..=100).map(|i| {
            let a = i as f32 / 100.;
            let (u, v) = match edge { 0 => (0., a), 1 => (1., a), 2 => (a, 0.), _ => (a, 1.) };
            main_point(u, v, 0.)
        }).collect();
        tube(m, &points, 0.012, 8, 90, CARBON);
    }
    for edge in 0..3 {
        let points: Vec<_> = (0..=100).map(|i| {
            let q = i as f32 / 100.;
            match edge { 0 => jib_point(0., q, 0.), 1 => jib_point(1., q, 0.), _ => jib_point(q, 0., 0.) }
        }).collect();
        tube(m, &points, 0.009, 8, 92, CARBON);
    }
    // Boom follows the same main-sail pose. Vang and sheets follow endpoints.
    rope(m, main_point(0., 0., 0.) - Vec3::Y * 0.11,
        main_point(1., 0., 0.) - Vec3::Y * 0.11, 0.055, 90, CARBON);
    rope(m, vec3(-1.13, 0.76, 0.), main_point(0.35, 0., 0.) - Vec3::Y * 0.13, 0.017, 101, METAL);
    for offset in [-0.032, 0.032] {
        rope(m, vec3(1.92 + offset, 0.83, 0.31), main_point(0.77, 0., 0.) - Vec3::Y * 0.12 + Vec3::X * offset,
            0.009, 97, WHITE);
    }
    // Sail telltales stream aft (+X); per-vertex path parameter pins their roots.
    for (jib, u, v) in [(false, 0.42, 0.31), (false, 0.50, 0.59), (false, 0.72, 0.81), (true, 0.30, 0.36), (true, 0.36, 0.68)] {
        let start = if jib { jib_point(u, v, 3.) } else { main_point(u, v, 3.) };
        patch(m, 24, 1, if jib { 99 } else { 93 }, ORANGE, |s, across| {
            start + vec3(0.24 * s, (across - 0.5) * 0.018, 0.008 * (s * PI).sin())
        });
    }
}

fn rudder(m: &mut Mesh) {
    // The ONLY yacht geometry permitted beneath -0.30 m: transom rudder and T.
    // NACA-like closed thickness sections; the main lifting foil belongs to flight.
    for side in [-1., 1.] {
        patch(m, 40, 64, 95, CARBON, |u, v| {
            let chord = 0.37 - 0.12 * v;
            let thickness = 5. * 0.105 * chord * (0.2969 * u.sqrt() - 0.1260 * u - 0.3516 * u.powi(2)
                + 0.2843 * u.powi(3) - 0.1036 * u.powi(4));
            vec3(3.95 + 0.11 * v + chord * u, 0.53 - 2.08 * v, side * thickness)
        });
        patch(m, 40, 60, 95, CARBON, |u, v| {
            let z = -0.64 + 1.28 * v;
            let chord = 0.40 * (1. - 0.22 * (z / 0.64).abs().powi(2));
            let h = 5. * 0.10 * chord * (0.2969 * u.sqrt() - 0.126 * u - 0.3516 * u.powi(2)
                + 0.2843 * u.powi(3) - 0.1036 * u.powi(4));
            vec3(4.12 + (u - 0.5) * chord, -1.49 + side * h, z)
        });
    }
    for y in [0.30, 0.55] {
        block(m, vec3(4.16, y, 0.), vec3(0.10, 0.045, 0.11), 80, CARBON);
        rope(m, vec3(4.16, y - 0.05, 0.), vec3(4.16, y + 0.05, 0.), 0.027, 84, METAL);
    }
    tube(m, &[vec3(4.14, 0.55, 0.), vec3(4.14, 0.80, 0.), vec3(2.46, 0.88, 0.12)], 0.035, 12, 89, CARBON);
    rope(m, vec3(2.46, 0.88, 0.12), vec3(1.69, 0.90, 1.21), 0.016, 89, CARBON);
    rope(m, vec3(1.83, 0.90, 1.02), vec3(1.69, 0.90, 1.21), 0.023, 94, CARBON);
}
