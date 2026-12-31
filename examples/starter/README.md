# Starter

A gyroscope spins up in a shaft of light. 6 seconds, about 200 lines.

![Gyroscope](../../media/starter.jpg)

```sh
cargo run --release -p starter -- --out out/starter.mp4
```

[main.rs](src/main.rs) has the geometry, the motion and the camera. [gyro.wgsl](src/gyro.wgsl) has the light.

Copy this folder to begin a film. Change `name` in its `Cargo.toml`, and the workspace picks it up.

Try these first:

- Set `KEY` to a cold colour and see how much of the mood was the light.
- Change `top_speed` in `turns`.
- Set `aperture` to 0. That is what a computer thinks a photograph is.
