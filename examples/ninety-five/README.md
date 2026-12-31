# Ninety-Five Percent

A spaceship was almost finished in 1993. It is still almost finished. Then it flies. 72 seconds.

![The ship above the Earth](../../media/ninety-five.jpg)

```sh
cargo run --release -p ninety-five -- --start 1104 --frames 528 --out out/launch.mp4   # the launch, 22 s
cargo run --release -p ninety-five -- --out out/ninety-five.mp4                         # all of it
```

| Seconds | What happens |
| --- | --- |
| 0–9 | Black heat tiles, each with a faded number. One move pulls back until they are a ship in a ruined hall. |
| 9–37 | Engines nobody lit. Tyres that never rolled. Boot prints in the dust. Black glass. |
| 37–46 | One amber lamp. Another. The hall lights strike from tail to nose. |
| 46–68 | The ship stays still in frame and the world moves: doors, steppe, night, upright, fire. Dust tears off and the ship is white. |
| 68–72 | The engines stop. The sun comes round the Earth. |

From 26.7 seconds to the end it is one unbroken shot.

## Worth stealing

- **The ship is the fixed frame.** [film.rs](src/film.rs) moves the hall, the pad and the planet around it, so the camera can stay bolted on from a doorway to orbit.
- [ship.rs](src/ship.rs), [hall.rs](src/hall.rs) and [pad.rs](src/pad.rs) build over a million vertices from boxes, bars, tubes and lathes.
- [surface.wgsl](src/surface.wgsl) lays the tiles, their numbers, thirty years of dust and the front along which it tears away.
- [air.wgsl](src/air.wgsl) holds everything that isn't solid: shafts of light, steam, flame, dust, cloud and the Earth.
- [render.rs](src/render.rs) shows how to outgrow the shared renderer: two shadow-casting lights, glass, and air in front of things.

## True and invented

The ship stands for the second Soviet Buran-class orbiter, stored unfinished at Baikonur since the programme was cancelled. The ship on screen is invented, and so is the launch. The real one had no main engines of its own.

The original film also has a voice and a score. They are not in this repository.
