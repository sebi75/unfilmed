//! Seabed: a disc from a sea lily's stem sinks, turns to stone and ends up on top of the world. 75 seconds.
mod bottom;
mod ride;
mod star;
mod strata;
mod terrain;

use unfilmed::{Heights, Scene, Shot, curve, film, math, mesh, smooth};

/// First frame of each scene, and the end. Every scene reads the film's global clock.
const CUTS: [u32; 4] = [0, 216, 1104, 1800];

macro_rules! scene {
    ($name:ident, $module:ident, $index:expr, $shader:literal, { $($more:item)* }) => {
        struct $name;
        impl Scene for $name {
            fn frames(&self) -> u32 { CUTS[$index + 1] - CUTS[$index] }
            fn clock(&self) -> u32 { CUTS[$index] }
            fn camera(&self, t: f32) -> Shot { $module::camera(t) }
            fn params(&self, t: f32) -> [[f32; 4]; 8] { $module::params(t) }
            fn shader(&self) -> String { concat!(include_str!("star.wgsl"), "\n", include_str!($shader)).into() }
            fn trusted(&self) -> bool { true }
            $($more)*
        }
    };
}
scene!(Bottom, bottom, 0, "bottom.wgsl", {
    fn build(&self, m: &mut mesh::Mesh) { bottom::build(m) }
    fn animate(&self, m: &mut mesh::Mesh, t: f32) { bottom::animate(m, t) }
});
scene!(Strata, strata, 1, "strata.wgsl", {});
scene!(Ride, ride, 2, "ride.wgsl", {
    fn heights(&self) -> Option<Heights> { Some(Heights { size: terrain::N, layers: terrain::LAYERS, metres: terrain::heights() }) }
});

fn main() { film("seabed", &[("bottom", &Bottom), ("strata", &Strata), ("ride", &Ride)]); }
