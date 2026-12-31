//! Ninety-Five Percent: a ship that was almost finished in 1993 finally flies. 72 seconds.
mod bake;
mod film;
mod hall;
mod mesh;
mod pad;
mod render;
mod ship;
mod still;

use halation::{Draw, Options, Result, Shot, block_on, curve, lens, smooth};
use std::io::Write;

const FRAMES: u32 = 72 * halation::FPS;

struct Take { renderer: render::Renderer, options: Options, jitters: Vec<glam::Vec2>, dynamic: mesh::Mesh }
impl Draw for Take {
    fn draw(&mut self, frame: u32, out: &mut dyn Write) -> Result<()> {
        self.renderer.render(&self.options, frame, &self.jitters, &mut self.dynamic, out)
    }
}

fn build(m: &mut mesh::Mesh) { ship::build(m); hall::build(m); pad::build(m); }

fn main() {
    halation::run("ninety-five", FRAMES, "  one world, no scene list", |o, first| {
        let options = Options { width: o.width, height: o.height, samples: o.samples, frames: vec![] };
        let renderer = block_on(render::Renderer::new(&options, first))?;
        Ok((0..FRAMES, Box::new(Take { renderer, jitters: lens::jitters(options.samples), options, dynamic: Default::default() })))
    });
}
