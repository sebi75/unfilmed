---
name: light-scene
description: Make a rendered scene look photographed instead of computer-generated. Use when frames look flat, plastic, milky, evenly lit or cheap, or when setting light, haze, materials, focus and exposure.
---

# Light a scene

Most frames that look cheap have a lighting problem, not a detail problem.

## Start from black

1. One hard key light, usually behind or beside the subject. Rims and shadows give shape.
2. Let the rest fall to black. Add fill only until the shape can be read on a phone.
3. Put something in the air. Haze separates near from far and makes light visible. March through it and test `shadow` at each step, so objects cut shafts out of it. `haze` in `examples/starter/src/gyro.wgsl` does this in ten lines.
4. Add one small source of the opposite colour: a lamp, an ember, a window.
5. Turn the haze down. Then turn it down again. Milky pictures come from too much.

## Materials

- Metal is what it reflects. Give it a room: one tall window, one dim warm patch, a dark floor. A plain sky makes brass look like porcelain.
- Vary roughness more than colour. Wear, dust and fingerprints live in roughness.
- For wax, petals, leaves and flesh, let light through by thickness. Thin parts glow and thick edges stay dark.
- Dust should be dull. If frost looks like camouflage, its edges are too sharp and its colour too strong.

## Lens and shutter

- Halation takes many full pictures per frame, each at its own moment and its own point on the lens. Blur and focus are real, so don't fake them in the shader.
- `aperture` is a radius in metres. On macro shots 1 to 12 mm is a lot. Ease it toward zero for wide views.
- Put focus on the exact feature you want read, then check it at full size.
- Bright small sources need values of 4 or more to bloom. White at 1.0 stays paper.

## Exposure

- Check every frame at 500 pixels wide. A night scene that works on a monitor is often black on a phone.
- A held near-black needs one thing that stays lit.
- When two scenes meet, match brightness at the cut to within a step or it will read as a flash.
- Fire lit fully by its own flame goes to one flat cream. Cut its light on nearby smoke to about a tenth, and let shadow back in.
