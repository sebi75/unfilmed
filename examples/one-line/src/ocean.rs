//! The sea. One surface, shaded on both sides, plus droplets and torn sheets of spray. All of its
//! motion is in ocean.wgsl, so shadow, shutter and lens samples agree. Hidden until t = 15.
mod geometry;

use crate::mesh::Mesh;

pub fn build(m: &mut Mesh) {
    geometry::surface(m);
    geometry::spray(m);
}

pub fn animate(_m: &mut Mesh, _t: f32) {
    // Static packed vertices carry emitter seeds; ocPose evaluates subframe time.
}
