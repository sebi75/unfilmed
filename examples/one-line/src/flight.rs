//! 34 to 65 s, one unbroken camera move: the line on the screen becomes a wing section, the wing
//! goes under water, and the boat it carries rises out of the sea. Times are local seconds.
//!
//! Shared space: Y up, bow toward -X, the camera starts on +Z, still water at y = 0. The foil and the
//! boat rise only through `lift(t)` in flight.wgsl, so the picture and its shadow cannot disagree.
//! The camera breaks the surface at t = 20.6. The last frame looks down from 59 m, where the wake
//! repeats the curve from the first scene.

mod camera_path;
mod geometry;
mod hud;

use crate::{Shot, mesh::Mesh};

pub fn build(m: &mut Mesh) {
    geometry::build(m);
    crate::yacht::build(m);
    crate::ocean::build(m);
}

/// Engine supplies an empty dynamic mesh at EVERY physical shutter sample.
pub fn animate(m: &mut Mesh, t: f32) {
    hud::animate(m, t);
    crate::yacht::animate(m, t);
    crate::ocean::animate(m, t);
}

pub fn camera(t: f32) -> Shot {
    camera_path::camera(t)
}

pub(super) fn smooth(a: f32, b: f32, t: f32) -> f32 {
    let u = ((t - a) / (b - a)).clamp(0.0, 1.0);
    u * u * (3.0 - 2.0 * u)
}

/// Identical timing to flIteration in flight.wgsl. Trial 10 succeeds, 11 stalls.
pub(super) fn iteration(t: f32) -> usize {
    if t >= 9.65 { 10 } else { (((t - 3.0).max(0.0) * 2.4).floor() as usize).min(11) }
}
