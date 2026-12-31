---
name: shape-sound
description: Plan and mix voice, music and effects for a rendered film and join them to the picture. Use for sound direction, sync, silence or a mix that feels weak.
---

# Shape the sound

Unfilmed renders picture. Make one WAV for the whole film with any tool, then pass it with `--audio mix.wav`. A partial render takes the matching part of the sound.

## Plan

1. Write a cue list in seconds from the same times the scene uses. If a beat drives the light, generate its sound from that list too.
2. If there is a voice, record it before the pictures. Ask for one performance with clean gaps, then place each line.
3. Give the film one real silence, digital zero, just before its largest moment. Then let picture and music tell that moment alone.

## Effects

- Name the physical event: "pawl catches, one dry tick, short spring tail". "Whoosh" is not a direction.
- Light arrives before sound when the source is far away. A short delay feels real. Zero feels like a cartoon.
- Small contacts can be synthesised in a few lines of NumPy: a filtered noise burst for a click, a decaying sine for a knock.
- Repeated steps or hits need different timing and tone each time.

## Mix

- Lower music and effects a little before each line and release them slowly after it.
- At 48 kHz each frame at 24 fps is 2,000 samples. Place hits on the frame where contact is visible.
- Aim for −14 to −16 LUFS and a true peak below −1 dBTP, measured on the encoded file. `tools/check.py` prints both.
- Listen to every line ending. One odd word is what people remember.

Record where each sound came from and its licence. If you can't listen, say so and ask someone who can.
