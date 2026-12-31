# One Line

A finger draws a curve in sand. It takes a furnace, a crystal and billions of switches to draw it a second time. Then someone asks more of it than a pencil can do. 65 seconds.

![A foiling sailboat](../../media/one-line.jpg)

```sh
cargo run --release -p one-line -- --out out/one-line.mp4
```

| Frames | Scene | What happens |
| --- | --- | --- |
| 0–143 | [sand](src/sand.rs) | A fingertip cuts a channel and frees one grain. |
| 144–503 | [forge](src/forge.rs) | The grain becomes a furnace. A crystal rises and gives up one slice. |
| 504–647 | [circuit](src/circuit.rs) | Copper layers close over the lens. A signal runs to a gold contact. |
| 648–815 | [studio](src/studio.rs) | A laptop forms around the chip. The same curve returns. |
| 816–1559 | [flight](src/flight.rs) | The curve becomes a wing, goes under water and lifts a boat. One unbroken shot. |

## Worth stealing

- The curve is one formula, used in the sand, on the screen, in the wing and in the wake.
- [ocean.wgsl](src/ocean.wgsl) is one water surface shaded from above and below, so the camera can pass through it.
- [hud.rs](src/flight/hud.rs) draws letters and graphs as geometry. No fonts.
- [circuit.rs](src/circuit.rs) flies down a canyon of copper while new layers land on the beat.

The factory, the flow around the wing and its lift readings are dramatised. The hands are the weakest part.

The original film also has voices and a score. They are not in this repository.
