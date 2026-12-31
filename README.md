# Unfilmed

**Films made entirely of code.** Describe a shot to your coding agent. It writes Rust and WGSL, renders real frames, looks at them, and fixes what looks wrong.

[![A tiled spaceship lifts off at night, sheds thirty years of dust and climbs into orbit](media/launch.webp)](examples/ninety-five)

Nothing here was ever filmed. No AI-generated images or video, no 3D models, no textures, no fonts. Every tile, cloud and spark is geometry and maths in this repository, and you can render it yourself.

```sh
git clone https://github.com/sebi75/unfilmed && cd unfilmed
cargo run --release -p starter -- --out out/starter.mp4
```

You need [Rust](https://rustup.rs) and [FFmpeg](https://ffmpeg.org).

**This started with [Ravine](https://github.com/diffusionstudio/procedural-webgpu-vegitation) by [Konstantin Paulus](https://github.com/k9p5)** of [Diffusion Studio](https://www.diffusion.studio), a rainforest and waterfall made entirely in Rust and WebGPU. It showed us how far code alone can go. Unfilmed puts that approach into a framework for making films with agents. [Full credits](#credits)

## Make a film with an agent

Open the folder in Claude Code, Codex or any agent that reads `AGENTS.md`, and ask:

> Make a 10-second film: a lighthouse lamp turning in heavy fog. Start so close to the glass that I can't tell what it is.

The repository comes with six skills that tell the agent how to work: prove the hardest seconds first, look at rendered frames, name the three weakest things, fix them, repeat.

| Skill | What it knows |
| --- | --- |
| [direct-film](skills/direct-film/SKILL.md) | Finding an idea one object can carry, and the order of work |
| [build-scene](skills/build-scene/SKILL.md) | Growing mountains, veins and machines instead of drawing them |
| [light-scene](skills/light-scene/SKILL.md) | Why it looks like CGI, and what to change |
| [move-camera](skills/move-camera/SKILL.md) | Unbroken shots, scale changes, hidden swaps |
| [shape-sound](skills/shape-sound/SKILL.md) | One clock for picture and sound, and when to use silence |
| [review-film](skills/review-film/SKILL.md) | Judging frames, finding faults, finishing |

[What works](docs/what-works.md) is the part that took longest: a list of things that looked wrong and what fixed them. Mountains like crumpled paper. Brass like porcelain. Smoke like cream.

## The films

| | |
| --- | --- |
| [![Spaceship](media/ninety-five.jpg)](examples/ninety-five) | **[Ninety-Five Percent](examples/ninety-five)** · 72 s<br>A ship abandoned in 1993 finally flies. The ship never moves. The world does, from the hangar to orbit in one shot. |
| [![Mountains above cloud](media/seabed.jpg)](examples/seabed) | **[Seabed](examples/seabed)** · 75 s<br>The bottom of an ocean becomes the top of the world. The mountains are grown by simulated rivers. |
| [![Sailboat](media/one-line.jpg)](examples/one-line) | **[One Line](examples/one-line)** · 65 s<br>A curve drawn in sand becomes a microchip, then a wing under a boat. |
| [![Gyroscope](media/starter.jpg)](examples/starter) | **[Starter](examples/starter)** · 6 s<br>A gyroscope in a shaft of light. Copy this one. |

These films were written by AI coding agents and directed by a person. Their voices and music are not included.

## How it works

Most real-time renderers draw one sharp instant and fake the rest. Unfilmed draws the whole scene 16 to 48 times for each frame. Each time is a different moment while the shutter is open, seen from a different point on the lens. Averaged together, they give motion blur, focus and smooth edges that agree with each other, because they come from the same light. The technique is decades old. Rendering offline gives us time to use it.

Then comes the film: bloom, highlight rolloff, grain, and halation, the warm glow that bright light leaves on real film stock.

A scene is a Rust type and one shader:

```rust
impl Scene for Gyro {
    fn frames(&self) -> u32 { 144 }
    fn camera(&self, t: f32) -> Shot { /* where the lens is at t seconds */ }
    fn animate(&self, m: &mut Mesh, t: f32) { /* what has moved */ }
    fn shader(&self) -> String { include_str!("gyro.wgsl").into() }
}
```

[Writing a scene](docs/writing-a-scene.md) has the full contract. The core is about 1,700 lines and three dependencies: `wgpu`, `glam` and `bytemuck`.

## Useful commands

```sh
# A contact sheet in seconds, while you work
cargo run --release -p starter -- --select 0,36,72,108,143 --samples 4 --width 640 --out out/look.png

# Full quality, with sound
cargo run --release -p seabed -- --width 2560 --samples 16 --audio mix.wav --out out/seabed.mp4

# Cuts, pops, frozen frames, flashing and loudness in a finished file
uv run tools/check.py out/seabed.mp4
```

## Where it runs

Made and tested on Apple silicon with Metal. Vulkan and DirectX 12 are enabled through wgpu. Every change is compiled on macOS, Windows and Linux, and test frames are drawn on Linux with a software driver. If you try it on a real Windows or Linux GPU, please [tell us how it went](https://github.com/sebi75/unfilmed/issues).

## What it isn't

It is not real time, not an editor, and not a replacement for a camera. People and hands look artificial. Machines, landscapes, light and water look good.

## Credits

We didn't invent the methods here. We put them together, made films with them, and wrote down what worked.

- **[Ravine](https://github.com/diffusionstudio/procedural-webgpu-vegitation)** by [Konstantin Paulus](https://github.com/k9p5) and Diffusion Studio is where this began. Our first film was shot inside Ravine's world, with its cliffs, plants and water. The renderer grew out of that work and still uses parts of its maths, mesh and shader code, under the MIT licence. Go and fly through it.
- **Averaging many renders for blur and focus** is the [accumulation buffer](https://dl.acm.org/doi/10.1145/97879.97913), described by Paul Haeberli and Kurt Akeley in 1990.
- **Mountains shaped by rivers** in Seabed follow published stream-power erosion methods, including the [implicit solver](https://doi.org/10.1016/j.geomorph.2012.10.008) by Jean Braun and Sean Willett (2013).
- **The atmosphere** uses Christian Schüler's [approximation for light at grazing angles](http://www.gameenginegems.net/gemsdb/article.php?id=1133), from *GPU Pro 3* (2012).
- **[wgpu](https://wgpu.rs)** makes it possible to write this once for Metal, Vulkan and DirectX.

If we missed someone, please open an issue.

## Contributing

Films and field notes are as welcome as code. See [CONTRIBUTING.md](CONTRIBUTING.md).

## Licence

[MIT](LICENSE). Code adapted from others keeps its own notice in [THIRD-PARTY-NOTICES.md](THIRD-PARTY-NOTICES.md).
