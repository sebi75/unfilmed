//! One Line: a curve drawn in sand becomes a chip, then a wing under a boat. 65 seconds.
mod circuit;
mod flight;
mod forge;
mod ocean;
mod sand;
mod studio;
mod yacht;

use unfilmed::{Scene, Shot, film, mesh};

/// Each scene is a module with `build`, `animate` and `camera`, and a WGSL file. Clocks are local.
macro_rules! scene {
    ($name:ident, $module:ident, $frames:expr, $($shader:literal),+) => {
        struct $name;
        impl Scene for $name {
            fn frames(&self) -> u32 { $frames }
            fn build(&self, m: &mut mesh::Mesh) { $module::build(m) }
            fn animate(&self, m: &mut mesh::Mesh, t: f32) { $module::animate(m, t) }
            fn camera(&self, t: f32) -> Shot { $module::camera(t) }
            fn shader(&self) -> String { concat!($(include_str!($shader), "\n"),+).into() }
        }
    };
}
scene!(Sand, sand, 144, "sand.wgsl");
scene!(Forge, forge, 360, "forge.wgsl");
scene!(Circuit, circuit, 144, "circuit.wgsl");
scene!(Studio, studio, 168, "studio.wgsl");
scene!(Flight, flight, 744, "flight.wgsl", "yacht.wgsl", "ocean.wgsl");

fn main() {
    film("one-line", &[("sand", &Sand), ("forge", &Forge), ("circuit", &Circuit), ("studio", &Studio), ("flight", &Flight)]);
}
