//! Athlete authored in bone coordinates. The shader owns every joint and the
//! sheet endpoints, so hands cannot slip off the rope between shutter samples.
mod helmet;

use crate::mesh::Mesh;
use super::geometry::*;
use glam::{vec3, Vec3};
use std::f32::consts::{PI, TAU};

fn limb(m: &mut Mesh, tag: u8, rx: f32, rz: f32, color: Vec3) {
    patch(m, 28, 26, tag, color, |u, v| {
        let a = u * TAU;
        let round = (PI * (0.0001 + v * 0.9998)).sin().max(0.).powf(0.32);
        let taper = 1.06 - 0.20 * v;
        // Overlap past the joint centers: knees/elbows remain volumes instead
        // of two tapered meshes touching at a skeletal pinprick.
        vec3(rx * round * taper * a.sin(), -0.08 + 1.16 * v, rz * round * taper * a.cos())
    });
}

// An impact vest fitted over the suit. The y coordinate follows hip-to-chest
// distance while widths and padding thicknesses are in metres.
fn vest_point(a: f32, height: f32, padding: f32) -> Vec3 {
    let profile = ((height + 0.08) / 1.16).clamp(0., 1.);
    let r = (PI * profile).sin().max(0.).powf(0.32) * (1.06 - 0.20 * profile);
    let broad = smooth(0.54, 0.90, height);
    vec3((0.240 * r + 0.037 * broad + padding) * a.sin(), height,
        (0.158 * r + 0.022 * broad + padding) * a.cos())
}

fn vest(m: &mut Mesh) {
    let suit = vec3(0.031, 0.049, 0.073);
    let webbing = vec3(0.011, 0.016, 0.022);
    // Trapezius yoke, neoprene storm collar, and rolled upper seal. The neck
    // starts inside this yoke and finishes inside the low skirt of the helmet.
    ellipsoid(m, vec3(0., 0.876, -0.008), vec3(0.230, 0.152, 0.132), 141, suit);
    patch(m, 52, 14, 140, webbing, |u, v| {
        let a = u * TAU;
        let radius = 0.142 - 0.031 * v;
        vec3(radius * a.sin(), 0.93 + 0.149 * v + 0.028 * v * a.cos(),
            -0.029 + radius * 0.92 * a.cos())
    });
    let lip: Vec<_> = (0..=52).map(|i| {
        let a = TAU * i as f32 / 52.;
        vec3(0.111 * a.sin(), 1.079 + 0.028 * a.cos(), -0.029 + 0.102 * a.cos())
    }).collect();
    tube(m, &lip, 0.009, 8, 140, webbing);

    for side in [-1., 1.] {
        // Four separate impact pads with chamfered corners and a spine channel.
        for (lo, hi) in [(0.22, 0.52), (0.54, 0.90)] {
            patch(m, 22, 16, 141, suit, |u, v| {
                let inset = 0.072 * (2. * v - 1.).powi(6);
                let a = side * (0.049 + inset + (1.19 - 2. * inset) * u);
                let bevel = ((PI * u).sin() * (PI * v).sin()).max(0.).powf(0.33);
                vest_point(a, lo + (hi - lo) * v, 0.005 + 0.021 * bevel)
            });
        }
        // The camera sees the windward shoulder and back. Carry the harness
        // continuously around the flank so the webbing reads from either side.
        patch(m, 12, 28, 129, ORANGE, |u, v| {
            vest_point(side * (1.25 + 0.62 * u), 0.20 + 0.69 * v, 0.014)
        });
        patch(m, 12, 32, 134, webbing, |u, v| {
            let a = side * (0.39 + 0.44 * v + (u - 0.5) * 0.224);
            vest_point(a, 0.13 + 0.775 * v, 0.028)
        });
        for edge in [-1., 1.] {
            let stitch: Vec<_> = (0..=26).map(|i| {
                let v = i as f32 / 26.;
                vest_point(side * (0.39 + 0.44 * v + 0.087 * edge), 0.13 + 0.775 * v, 0.029)
            }).collect();
            tube(m, &stitch, 0.0015, 5, 143, vec3(0.19, 0.22, 0.24));
        }
        // Over-shoulder return and retroreflective tab.
        let strap = |u: f32, v: f32| {
            let angle = PI * v;
            let back = vest_point(side * (0.83 + (u - 0.5) * 0.224), 0.905, 0.028);
            let front = vest_point(side * (2.42 - (u - 0.5) * 0.20), 0.90, 0.023);
            let p = back.lerp(front, 0.5 - 0.5 * angle.cos());
            let crest = 0.876 + 0.152 * (1. - (p.x / 0.230).powi(2)).max(0.).sqrt();
            p + Vec3::Y * (angle.sin() * (crest + 0.008 - p.y))
        };
        patch(m, 8, 28, 134, webbing, strap);
        patch(m, 6, 8, 135, WHITE, |u, v| {
            strap(0.09 + 0.82 * u, 0.035 + 0.22 * v) + vec3(0., 0.003, 0.003)
        });
        patch(m, 8, 20, 134, webbing, |u, v| {
            vest_point(side * (2.42 + 0.31 * v - 0.20 * (u - 0.5)), 0.90 - v * 0.78, 0.023)
        });
        // A two-slot adjuster follows the diagonal webbing over each pad.
        for v in [0.64, 0.70] {
            let anchor = |s: f32| vest_point(side * (0.39 + 0.44 * v + s), 0.13 + 0.775 * v, 0.032);
            rope(m, anchor(-0.12), anchor(0.12), 0.0038, 142, METAL);
        }
    }
    // Wide waist webbing and a low-profile quick-release plate.
    patch(m, 64, 8, 134, webbing, |u, v| vest_point(TAU * u, 0.119 + v * 0.093, 0.032));
    block(m, vec3(0., 0.165, 0.178), vec3(0.044, 0.039, 0.012), 142, METAL);
    block(m, vec3(0., 0.165, 0.191), vec3(0.026, 0.022, 0.004), 134, webbing);
}

pub(super) fn build(m: &mut Mesh) {
    let suit = vec3(0.035, 0.043, 0.055);
    let rubber = vec3(0.016, 0.020, 0.024);
    limb(m, 112, 0.235, 0.155, suit); // Torso.
    limb(m, 113, 0.205, 0.145, suit); // Pelvis.
    limb(m, 116, 0.086, 0.081, rubber);
    for tag in [117, 119] { limb(m, tag, 0.115, 0.105, suit); }
    for tag in [118, 120] { limb(m, tag, 0.078, 0.079, suit); }
    for tag in [121, 123] { limb(m, tag, 0.073, 0.071, suit); }
    for tag in [122, 124] { limb(m, tag, 0.060, 0.059, suit); }
    for tag in [125, 126] { limb(m, tag, 0.049, 0.042, rubber); }
    for tag in [127, 128] { limb(m, tag, 0.078, 0.061, rubber); }

    vest(m);
    helmet::build(m);
    // Physical glove fingers wrap the same sheet bone; tiny articulated bands
    // read as a gripping hand rather than a sphere holding a floating line.
    for tag in [125, 126] {
        for k in 0..4 {
            let y = 0.20 + k as f32 * 0.18;
            ring(m, vec3(0., y, 0.), Vec3::X, Vec3::Z, 0.040, 0.007, tag, rubber);
        }
    }
    // Fixed fairlead -> right grip, then short visible tail from the left grip.
    // Bone y is normalized, so line ends are exactly the moving grip positions.
    rope(m, vec3(0., 0., 0.), vec3(0., 1., 0.), 0.008, 96, WHITE);
    rope(m, vec3(0., 0., 0.), vec3(0., 1., 0.), 0.008, 102, WHITE);
    let tail: Vec<_> = (0..=32).map(|i| {
        let q = i as f32 / 32.;
        vec3(0.05 * (q * PI).sin(), q, 0.)
    }).collect();
    tube(m, &tail, 0.007, 7, 100, vec3(0.65, 0.69, 0.72));
    // Sheet continuation across cockpit to the traveller purchase.
    rope(m, vec3(1.92, 0.83, 0.31), vec3(-0.16, 0.84, 0.84), 0.009, 85, WHITE);
}
