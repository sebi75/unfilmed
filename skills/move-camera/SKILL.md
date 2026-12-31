---
name: move-camera
description: Design camera moves, cuts, scale changes and transitions for a rendered film. Use for a weak opening, a jarring cut, a move that stutters, one unbroken shot, or a journey between very different places.
---

# Move the camera

Give each move a reason: something new comes into view because of it.

## Moves that work

- **Start on a surface, end on what it is.** Slide along black tiles, then pull back in one move until they are a ship in a hall.
- **Bolt the camera to the hero and move the world.** The subject stays fixed in frame while doors, ground, night and sky go past. One unbroken shot can then run from a hangar to orbit. See `examples/ninety-five/src/film.rs`.
- **Change speed, not direction.** Four centimetres a second in one place and five hundred metres a second in the next can be the whole meaning.
- **Stop dead.** A move that ends in stillness makes the next event land.

Use `curve` and `path` with keys in seconds. They never overshoot and never pause between keys.

## Joining two places

| Method | How |
| --- | --- |
| Hidden swap | Something fills the lens: leaves, cloud, silt, a wall. Change the world while it covers everything. Match the light on both sides. |
| Match cut | Same object, same place in frame, same size, same speed, on both sides. |
| Shared image | One object belongs to both scenes, such as an eyelid that closes one and opens the next. |
| Transformation | It happens on screen, with one edge the eye can follow all the way. A sketch that jumps to a finished object feels like a mistake. |

For each hard cut write down the last frame and the next one: where the eye is, how large the subject is, which way it moves, and what is new. Then render the four frames on each side and look at them in a row.

## When it feels static

Lock the camera in your head. Does anything still happen? If only the camera moves, add an action to the scene. If the shot is meant to be still, know what the viewer is waiting for.

## Other shapes

A vertical version needs its own cameras, not a crop. Set `--width 1080 --height 1920` and move things: use height, stack the subject and its light on one line, and look for missing ground and sky at the top and bottom.
