# Unfilmed

Films written in Rust and WGSL. When someone asks for a film, take it to a finished MP4 they can watch. A script or a plan is enough only if that is what they asked for.

Unfilmed builds on [Ravine](https://github.com/diffusionstudio/procedural-webgpu-vegitation) by Konstantin Paulus. Keep the credits in README.md and the notices in THIRD-PARTY-NOTICES.md.

## Commands

```sh
cargo run --release -p starter -- --out out/starter.mp4                                  # a film
cargo run --release -p starter -- --select 0,48,96,143 --samples 4 --width 640 --out out/look.png   # look at it
uv run tools/check.py out/starter.mp4                                                     # find faults
cargo test --release                                                                      # the core
```

You need Rust and FFmpeg. `tools/check.py` also needs [uv](https://docs.astral.sh/uv/). `--help` lists the rest.

## Read the skill for the step you are on

| Step | Skill |
| --- | --- |
| A new film, a story, an order of work | [direct-film](skills/direct-film/SKILL.md) |
| Geometry, simulation, motion, WGSL | [build-scene](skills/build-scene/SKILL.md) |
| It looks cheap, flat or plastic | [light-scene](skills/light-scene/SKILL.md) |
| Camera moves, speed, cuts, scale changes | [move-camera](skills/move-camera/SKILL.md) |
| Voice, music, effects, sync | [shape-sound](skills/shape-sound/SKILL.md) |
| Judging frames, finishing, delivery | [review-film](skills/review-film/SKILL.md) |

[docs/writing-a-scene.md](docs/writing-a-scene.md) is the reference for the scene contract. [docs/what-works.md](docs/what-works.md) lists what failed in our films and what fixed it. Read it before you invent a look.

## Rules

- Start by copying `examples/starter` to `examples/<your-film>` and renaming the package. The workspace finds it.
- **Prove the hardest few seconds first**, in motion, at low resolution. Build the rest after it works.
- **Look at rendered frames all the time.** Code that compiles says nothing about the picture. Open the sheet, name the three weakest things, fix them, render again.
- Every frame depends only on its time. No state carries over from the frame before, so any frame can be rendered alone and long films can be rendered in pieces.
- Drive picture, camera and sound from one list of times.
- Everything on screen is made in code. If a film needs footage, images or fonts, say so and record the licence.
- Preview with 1 to 4 samples at 480 to 640 wide. Finish with 16 to 48. One render at a time: they share the GPU.
- Say what you did not check. A contact sheet is not the same as watching the film with sound.
- Keep renders and recordings in `out/`. Git ignores it.
