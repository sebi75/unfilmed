# Seabed

One disc from a sea lily's stem falls to the bottom of an ancient ocean, is buried, and turns to stone. Then something hits it. 75 seconds.

![Mountains above the cloud](../../media/seabed.jpg)

```sh
cargo run --release -p seabed -- --out out/seabed.mp4
```

The first render of the last scene simulates the mountains. That takes about a minute and is saved in `cache/` (235 MB, safe to delete).

| Frames | Scene | What happens |
| --- | --- | --- |
| 0–215 | [bottom](src/bottom.rs) | A garden of sea lilies. One disc comes loose, falls and is buried. |
| 216–1103 | [strata](src/strata.rs) | Down through the layers to a dead stop. At frame 893 the blow. Every layer we passed folds. |
| 1104–1799 | [ride](src/ride.rs) | Up through the sea, a storm and the cloud to a summit, then down to the fossil at our feet. |

## Worth stealing

- [terrain.rs](src/terrain.rs) grows a mountain range on a 2048 × 2048 grid: uplift, river erosion and landslides. It keeps 14 stages, and the film moves through the later ones so the range rises.
- [ride.wgsl](src/ride.wgsl) marches rock, cliff, sea, mountains, cloud, atmosphere and stars as one world. The slab you stand on is the origin.
- The disc in [star.wgsl](src/star.wgsl) is used at every scale, so the ending can be recognised.

## True and invented

The rock at the summit of Everest is marine limestone with sea lily fragments in it. The film squeezes hundreds of millions of years into seconds. The layers, the cliff, the neighbouring peaks and a fossil this large and clear are invented.

The original film also has a voice and a score. They are not in this repository.
