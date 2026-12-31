---
name: build-scene
description: Write the geometry, simulation, motion and WGSL for an Unfilmed scene. Use when creating or changing anything that appears on screen.
---

# Build a scene

Read [docs/writing-a-scene.md](../../docs/writing-a-scene.md) for the contract. Start from [the starter](../../examples/starter/src/main.rs).

## Mesh or ray-march?

| Subject | Method | See |
| --- | --- | --- |
| Machines, buildings, plants, anything with edges | Triangles in `build` and `animate` | `examples/ninety-five/src/ship.rs` |
| Terrain, sea, cloud, fog, sky | Ray-march in `sky` | `examples/seabed/src/ride.wgsl` |
| Both together | Meshes in front, a marched world behind | `examples/seabed/src/bottom.wgsl` |

## Grow it, don't draw it

Shapes that come from a process look right in ways noise never does.

- **Mountains:** raise the land and let rivers cut it. Fractal noise looks like crumpled paper. `examples/seabed/src/terrain.rs` simulates this in about a minute and keeps the stages of growth, so the range can rise on screen.
- **Veins, roots, deltas, lightning:** find shortest paths over a surface with uneven cost, from many ends to one source. Where paths share a route, thicken them. Store the distance along the path, and light can travel down it.
- **Rock:** blocks inside blocks, with tilted beds and jagged thin cracks. Level grain with curved cracks reads as wood.
- **Foam:** several sizes at once, with dark water between. One size reads as marble.
- **Trees and plants:** uneven crowns, several species, varied height. Repeat nothing at the same angle.

## Motion

- `animate` runs again for **every shutter sample**. Put moving things at their exact place for `t` and motion blur is free and correct.
- **Add up speed; never multiply time by a changing speed.** `position = t * speed(t)` makes streams jump back and flicker. Integrate it, or use a formula for distance.
- Keep one list of event times. Light, squeeze, camera kick and sound all read it.
- Give a blow a lead-in, a peak, an overshoot and a decay. Stagger parts that share a cause.
- Moving a vertex in `windPose` also moves its shadow. Moving it anywhere else doesn't.

## Detail

- Break every edge. A small bevel that catches light does more than a texture.
- Add things of known size: bolts, rails, ladders, lamps. They set the scale.
- Fade fine pattern by its size in pixels, or it will shimmer.
- Seed `Rng` with a constant so the film is the same every time.

## Traps

- A focus distance or lens radius that dips below zero stops the render. Clamp it.
- The camera flips if it passes straight over its target. Move the target aside or use `bank`.
- Two surfaces at the same depth flicker. Separate them.
- Numbers near the camera must stay small. For a huge journey, keep the hero at the origin and move the world.
- Mark a scene `trusted` only when it is slow and you are sure every loop ends and every index is in range.
