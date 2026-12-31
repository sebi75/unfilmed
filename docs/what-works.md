# What works

Notes from making more than ten short films this way. Each row is something that looked wrong in a rendered frame and the change that fixed it.

## Looks

| It looked like | Because | What fixed it |
| --- | --- | --- |
| Mountains made of crumpled paper | Too little erosion | Simulate uplift against rivers until erosion wins. Keep the hero above its neighbours. |
| Rock carved from timber | Level grain, curved cracks | Tilted, crossing beds. Thin, jagged cracks. |
| Marbled paper instead of whitewater | One size of pattern | Bubbles at eight depths |
| Garden sprinklers instead of bursting water | Thin, even jets | Broad, torn plumes with light raking across them |
| Brass that looked like porcelain | Wrong normals, nothing to reflect | A dark room with one bright window |
| Tissue that looked like varnished wood | Lines drawn on the surface | Light through thin parts. Soft veins inside, never on top. |
| Smoke in one flat cream | Its own fire lit all of it | A tenth of the firelight, bright faces, deep shadow |
| Frost that looked like camouflage | Strong colour, hard edges | Dull dust under one raking light |
| A fossil that looked like a coin | Perfect symmetry | Uneven petals, worn edge, stone lapping over one side |
| A model railway | Regular branches, flat paving | Uneven crowns, loose stones, litter, pools of light |
| Leaking light through solid buildings | Bloom on lines that should be hidden | Fix what hides what before adding glow |

## Motion

| Problem | Cause | Fix |
| --- | --- | --- |
| Streaming dust flickers | Distance was time × a changing speed | Add the speed up over time |
| Fast wings show repeated edges | Too few shutter samples | 32 to 48 samples for the fastest shots |
| A bird's-eye camera flips | It passed exactly over its target | Keep it to one side of vertical |
| Text doubles during a change | The change fell inside an open shutter | Snap text changes to whole frames |
| Two shots blend for one frame | A cut between frames | Put every cut on a whole frame |
| Repeating beats flash the whole picture | Every beat lit everything | Move the walls on each beat, light only every other one |
| An object appears from nowhere | It entered while the camera was slow | Bring it in from the edge, or while something covers the lens |

## Ideas worth reusing

- **Hero fixed, world moving.** Keep the subject at the origin and move everything else. Precision stays good and one shot can cover any distance.
- **One stack, two uses.** In Seabed the layers you sink through are the same layers that fold later. Viewers recognise them without being told.
- **Arrival times.** Store in each point when light, sound or force reaches it. Muscles then squeeze in order, and a signal can run through a machine.
- **One list of beats.** Light, motion, camera and sound read the same times. Nothing drifts out of sync, and moving a beat moves all of it.
- **Speed as meaning.** Slow where life is full, fast where it was empty.
- **Hide the swap.** A landscape can change while leaves or cloud cover the lens. Carry the light across.
- **A real silence.** Complete silence before the largest moment does more than any riser.
- **End where you began.** The last image should change how the first one looks.

## Time

On an M3 Pro a preview sheet takes seconds, and the starter (144 frames at 1280 × 640 with 24 samples) takes about 40 seconds. Heavy ray marching at 2560 × 1280 with 24 samples can take several seconds a frame.

Rendering was rarely the slow part. New scene code and polishing shots nobody had chosen cost far more. Show a rough cut early.
