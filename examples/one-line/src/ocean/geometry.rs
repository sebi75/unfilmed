//! A continuous concentric square mesh: fine under the lens, vast at the horizon.
use crate::mesh::{Mesh, Vertex};
use glam::{Vec3, vec3};

const EDGE: usize = 80;
const RING: usize = EDGE * 4;

fn boundary(index: usize) -> (f32, f32) {
    let v = (index % EDGE) as f32 / EDGE as f32 * 2.0;
    match index / EDGE {
        0 => (-1.0 + v, -1.0),
        1 => (1.0, -1.0 + v),
        2 => (1.0 - v, 1.0),
        _ => (-1.0, 1.0 - v),
    }
}

pub(super) fn surface(m: &mut Mesh) {
    let center = m.push(Vertex::plain(Vec3::ZERO, Vec3::Y, Vec3::ONE, 160));
    let mut previous = None;
    // No overlapping patches, LOD cracks, or horizon cap. The exact same analytic
    // height is evaluated at every shared vertex by ocPose, including shadows.
    let radii = (1..=96).map(|i| i as f32 * 0.25)
        .chain((1..=104).map(|i| 24.0 + i as f32))
        .chain((1..=56).map(|i| 128.0 * (18000.0_f32 / 128.0).powf(i as f32 / 56.0)));
    for radius in radii {
        let base = m.base();
        for j in 0..RING {
            let (x, z) = boundary(j);
            m.push(Vertex::new(vec3(x * radius, 0.0, z * radius), Vec3::Y,
                Vec3::ONE, 160, j as f32 / RING as f32, 0.0, 0.0));
        }
        for j in 0..RING {
            let a = j as u32;
            let b = ((j + 1) % RING) as u32;
            if let Some(old) = previous {
                m.quad(old + a, old + b, base + b, base + a);
            } else {
                m.idx.extend([center, base + b, base + a]);
            }
        }
        previous = Some(base);
    }
}

fn particle(m: &mut Mesh, seed: f32, emitter: f32, side: f32, material: u8) {
    let base = m.base();
    for (u, v) in [(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0)] {
        // Position is an emitter descriptor, NOT a preposed world position.
        m.push(Vertex::new(vec3(seed, emitter, side), Vec3::Y, Vec3::ONE,
            material, u, v, 0.0));
    }
    m.quad(base, base + 1, base + 2, base + 3);
}

pub(super) fn spray(m: &mut Mesh) {
    for i in 0..3800 {
        let family = match i {
            0..=2099 => 0.0,      // Wet bow shoulders; stronger on chop impacts.
            2100..=2699 => 1.0,   // Strut collar; survives hull separation.
            2700..=3299 => 2.0,   // Transom rudder; a much finer rooster tail.
            _ => 3.0,            // Foil-tip entrained air, below the surface.
        };
        particle(m, i as f32 + 0.37, family,
            if i % 2 == 0 { -1.0 } else { 1.0 }, 162);
    }
    for i in 0..440 {
        particle(m, i as f32 + 4701.13, if i < 330 { 0.0 } else { 1.0 },
            if i % 2 == 0 { -1.0 } else { 1.0 }, 163);
    }
}
