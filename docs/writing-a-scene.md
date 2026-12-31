# Writing a scene

A film is a list of scenes. A scene is a Rust type with a camera, some geometry and one WGSL file. [The starter](../examples/starter) is a complete one.

```rust
impl Scene for Gyro {
    fn frames(&self) -> u32 { 144 }                                  // 6 s at 24 fps
    fn shader(&self) -> String { include_str!("gyro.wgsl").into() }
    fn build(&self, m: &mut Mesh) { /* once: what never changes */ }
    fn animate(&self, m: &mut Mesh, t: f32) { /* every shutter sample: what moves */ }
    fn camera(&self, t: f32) -> Shot { /* where, how wide, how sharp, how bright */ }
}
fn main() { film("starter", &[("gyro", &Gyro)]); }
```

Units are metres and seconds. Y is up. Only `frames`, `camera` and `shader` are required.

## How a frame is made

For each of `--samples` moments while the shutter is open (0.42 of a frame):

1. `camera(t)` and `animate(t)` run for that exact moment.
2. The camera shifts to a new point on the lens and a new point inside the pixel.
3. Meshes are drawn into a 4096 × 4096 shadow map, then into a linear HDR picture. `sky` fills the rest.
4. The picture is added to the average.

The average gets bloom, halation, highlight rolloff and grain, then goes to FFmpeg. Motion blur, depth of field and antialiasing all come from the same samples, so they agree with each other.

## The camera

`Shot` holds everything. The fields people get wrong:

| Field | Meaning |
| --- | --- |
| `fov` | Vertical, in degrees |
| `focus` | Distance to the sharp plane. Use `eye.distance(aim)` to start. |
| `aperture` | Lens radius in metres, for meshes. 0 is sharp everywhere. |
| `blur` | The same thing for scenes ray-marched in `sky` |
| `light` | Direction **to** the key light |
| `center`, `radius` | The sphere covered by the shadow map. Keep it tight around the subject. |

## Geometry

`Mesh` has `block`, `slab`, `bar`, `tube`, `rod`, `ring`, `lathe`, `cylinder`, `sphere` and `sheet`. `paint(material, tint)` applies to everything you add next. To move a group, remember where it started:

```rust
let first = m.base();
m.paint(BRASS, [0.8, 0.6, 0.3]).cylinder(a, b, 0.02, 24);
m.place(first, Affine3A::from_rotation_y(angle));
```

For anything else, push a `Vertex` and add indices.

## The shader

Your WGSL is appended to [common.wgsl](../src/common.wgsl). Define what you need:

| Function | |
| --- | --- |
| `sky(ro:vec3f, rd:vec3f)->vec3f` | **Required.** Colour behind the meshes. |
| `shade(a:Varying, n:vec3f, v:vec3f, visibility:f32)->vec3f` | Colour of a surface. `a.mat` is the material, `a.p` the position, `n` the normal, `v` the direction to the eye. |
| `windPose(a:Vertex)->Pose` | Move a vertex. Its shadow moves too. |
| `frameLight()->FrameLight` | Two colours worked out once per frame. Read them in `sky` as `FRAME.a` and `FRAME.b`. |

Return linear light. 0.18 is middle grey, 1 is bright, 4 and up blooms.

Already there for you:

| | |
| --- | --- |
| `g.eye.xyz`, `g.eye.w` | Camera position, time in seconds |
| `g.light.xyz` | Direction to the key light |
| `g.p[0]` to `g.p[6]` | Whatever `Scene::params` returns |
| `shadow(p, n)` | 0 in shadow, 1 in light |
| `noise`, `fbm`, `hash` | Computed noise |
| `tex3`, `soft3`, `fine3` | Tiling noise volume, much cheaper for ray marching |
| `jitter2(k)` | Two random numbers per pixel and sample. In `shade`, set `seed=a.pos.xy;` first. |
| `heights` | Your `Scene::heights`, as a texture array |

## Clocks

By default each scene starts at `t = 0`. If your scenes share one timeline, return the scene's first film frame from `clock`, and `t` becomes film time everywhere. `seabed` does this.

## When the core isn't enough

Copy `src/render.rs` into your film, change the passes, and hand it to `unfilmed::run`. [Ninety-Five Percent](../examples/ninety-five) does this for two lights, glass, smoke that fills the space in front of things, and rigid moving parts. You keep the command line, the lens and the encoder.
