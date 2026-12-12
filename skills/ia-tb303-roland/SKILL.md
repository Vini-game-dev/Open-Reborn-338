# ia-tb303-roland — Roland's official TB-303 (Reborn AI)

Roland's official software: TB-303 Software Bass Line (Roland Cloud, VST3/AU/AAX, 2019 manual), converted from the rolandcloud.com manual.

## What it is

- The official TB-303 as a plugin: Analog Circuit Behavior modeling of the 1981–1984 hardware. 1 voice, mono, 6 octaves (C0–C6).
- 64 patterns + 64 patches per bank; each pattern has 8 variations (buttons 1–8, switched by MIDI).

## Sound engine

- Oscillator: saw or square. TUNING, CUTOFF FREQ, RESONANCE, ENV MOD, DECAY, ACCENT, MASTER TUNE, VCF TRIM, CONDITION.
- Effects: DRIVE (OVERDRIVE, DISTORTION, METAL, FUZZ, DRIVE, COMPRESSOR) + DELAY (type, time, level, sync).
- SHUFFLE (swing) and SCALE (the sequencer's note range).

## Sequencer

- Pattern = 16 steps with pitch, slide and gate per step; EDIT opens the editor; LAST STEP sets the length.
- **PLAY MODE:** Forward, Reverse, FWD&REV, Invert, Random — 5 ways to play the pattern.
- **RANDOMIZE:** GENERATE (generates a random pattern from the parameters) and MODIFY (changes slides, accents and octaves of the current pattern), both with UNDO.
- **POSITION LOCK TO DAW:** syncs play/stop/position with the DAW transport.
- Drag-and-drop of the pattern's MIDI/audio into the DAW.

## MIDI

- **MIDI Learn:** right-click a knob → "Learn MIDI CC".
- CCs: 1 VCF BEND DOWN, 11 MASTER LEVEL, 12 ENV MOD (full table on p. 12 of the manual).
- Keyboard: plays notes (PREVIEW) or switches variations 1–8.

## For the engine (`skills/ia-patterns/SKILL.md`)

- The generator uses this manual as a sound and sequencing reference: 5 play modes, RANDOMIZE (generate/modify), variations 1–8, 16 steps with slide/gate.
- ORB-338X's GENERATE (`skills/ia-patterns/SKILL.md`) is the local equivalent of Roland's RANDOMIZE — same idea, without depending on Roland Cloud.
