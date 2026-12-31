---
name: review-film
description: Judge a rendered film, find its weakest moments and check the finished file. Use after every render, before showing a cut, and before delivery.
---

# Review a film

## Look

1. Render a sheet across the whole film: `--select` with 12 to 25 frames, `--samples 4 --width 480 --out out/sheet.png`.
2. Describe what happens in each frame as a stranger would. Compare that with the script afterwards, not before.
3. Find the frame that looks cheapest beside its neighbours. That is your next job.
4. Open the closest and busiest shots at full size. Look for holes, floating parts, stripes, repeated props, shapes that look like letters or faces.
5. Shrink the sheet to phone size. Is the subject still clear?

Ask of any prop: could this be mistaken for something else? A seed read as a carrot. A fossil read as a coin. A valve read as varnished wood. Ask someone who hasn't seen the script.

## Check the joins

Render four frames on each side of every cut and every scene change. Most faults last one frame.

## Check the file

```sh
uv run tools/check.py out/film.mp4 --frames 1728
```

| It says | It may mean |
| --- | --- |
| A jump | A cut, a flash of light, or a prop that popped in |
| Frozen | A pause you planned, or a scene that stopped moving |
| Near black | A blackout, or a shot nobody can see on a phone |
| Flashing over 25% | Slow it, soften it or light fewer beats. Speed can stay; brightness must swing less. |

The flashing number follows broadcast guidance but is not a certified photosensitivity test.

## Finish

- Render long films in pieces with `--start` and `--frames`, then join them with FFmpeg's `concat` and `-c copy`. Pieces survive a crash. Check the frames on both sides of each join.
- After a change, render only the frames it touches and confirm the others still match.
- Watch the encoded file at normal speed, once muted and once with sound.
- Report the length and size, the best moment, the weakest thing left, and what nobody has checked.
