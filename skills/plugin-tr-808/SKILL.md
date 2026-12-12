# plugin-tr-808 — Roland TR-808 (plugin) — parameters, timbres, kits and rhythms

> Reference skill for the Roland TR-808 plugin, written in our own words from
> internal analysis of the binary and its parameter database. It quotes no
> manual and reproduces no code. Plugin files are private and never enter
> this repository. Not affiliated with or endorsed by Roland; consult the
> official Roland manual/plugin. See `skills/roland-manuals/SKILL.md`.
> Project credit: Black Tie (Elton Matic).

## 1. What the plugin is

An 11-voice drum machine with a step sequencer, in its own window (not in a
rack). Each voice chooses a timbre from an internal library and can use one
of three sound engines. A kit gathers the 11 voices with their effects; a
pattern gathers the step grid with 8 variations; a bank gathers 128 patterns
and 128 kits.

## 2. The 11 voices

Fixed order: bass drum (BD), snare drum (SD), low tom (LT), mid tom (MT),
high tom (HT), rim shot (RS), hand clap (HC), closed hi-hat (CH), open hi-hat
(OH), cymbal (CY), cowbell (CB). There is also the total accent line at the
top of the grid — the accent applies to every voice playing on that step.

Five voice pairs share the same physical slot (only one plays at a time):
LT/low conga, MT/mid conga, HT/high conga, RS/claves, HC/maracas. Switching
is done by one switch per pair.

## 3. Per-voice parameters (all 11)

Range 0–255 unless stated otherwise. Default in parentheses.

| Parameter | Range | Default | Note |
|---|---|---|---|
| Timbre | restricted per voice (see §4) | — | chooses the voice's sound |
| Tuning (TUNE) | 0–255 | 128 (center) | all voices, including hats and cowbell |
| Decay (DECAY) | 0–255 | 128 | all voices |
| Level (LEVEL) | 0–255 | 255 (maximum) | voice volume |
| Gain (GAIN) | 0–161 | 81 | ≈ 0 dB; scale from −INF to +40 dB in 0.5 dB steps |
| Pan (PAN) | 0–255 | 128 (center) | L128 … center … R127 |
| Reverb send | 0–255 | 0 | how much of the voice goes to the kit reverb |
| Delay send | 0–255 | 0 | how much of the voice goes to the kit delay |
| LFO on/off | 0–1 | 0 | enables the kit LFO on this voice |
| LFO destination | 0–62 | — | which parameter the LFO moves |
| LFO depth | 0–255 | 0 | how much the LFO moves |
| Category lock | 0–1 | 0 | keeps the timbre when switching kits |

Parameters on some voices only:

| Voice | Extra parameter | Range |
|---|---|---|
| BD | Attack (ATTACK) | 0–255 |
| BD | Coarse circuit tuning | 0–48 |
| SD | Snappy (snare wires) | 0–255 |
| LT/MT/HT | Color (COLOR) | 0–255 |

Kit-wide tuning (TOTAL TUNE, 0–255) moves all voices together.

## 4. Timbres — the three engines and the library

Each voice can sound through one of three engines, depending on the chosen
timbre:

- **Analog circuit**: oscillator with envelope, oscillator/noise mix,
  high-pass filter, filter with cutoff/resonance/envelope/attack/decay/key
  and velocity response, amplifier and modulation (5 shapes, rate, delay,
  destinations on oscillator, filter and amplifier).
- **FM**: modulation depth, ratio, decay and feedback, color, filters, pitch
  envelope, body and click.
- **PCM (sample)**: coarse tuning 0–48, rate 0–200, spread 0–100, bit
  reduction 0–12, attack, sustain (mode/time/step), filter with envelope and
  velocity response.

The timbre range is restricted per voice — the bass drum only accepts bass
drum timbres, the cymbal only cymbal timbres, and so on:

| Voice | Allowed timbres |
|---|---|
| BD | 0 |
| SD | 4 |
| LT | 6–9 |
| MT | 7–10 |
| HT | 8–11 |
| RS | 15–16 |
| HC | 17–18 |
| CH | 21 |
| OH | 22 |
| CY | 23 |
| CB | 25 |

### 4.1 The 26 808 timbres

Bass drum 1, bass drum 2, long bass drum 1, long bass drum 2, snare 1, snare
2, low tom, mid tom, high tom, low conga, mid conga, high conga, low/mid/high
noise tom, rim shot, claves, hand clap, maracas, finger snap, noise clap,
closed hi-hat, open hi-hat, cymbal, gated cymbal, cowbell. There are also
sustained and distorted bass drum variants.

### 4.2 Other families in the library (307 names in total)

The internal library includes the 606, 626, 707, 727 and 909 families (bass
drums, snares, toms, hi-hats, cymbals, congas, agogôs, cabasa, quijada,
bells), plus synthesized sounds (saws, sines, squares, triangles, voice
formants, electric and acoustic pianos, strings, organs, basses), recorded
sounds (claps, shakers, tambourines, real claps, noises, vinyl), effects
(reverses, tape, modular, tube, ring) and style kits (EDM, hip hop, dubstep,
trap, big room, lo-fi, techno, samba, jazz).

## 5. Kit — structure and effects

A kit is: the 11 voices (§3) + kit level (0–127, default 107) + kit groups
(master/slave, to switch several kits together) + per-voice LED color (12
colors) + effects + LFO + assignable controls + outputs.

### 5.1 Kit reverb

7 types, time, level (default 0 = off), pre-delay 0–100 (20), low cut 0–17
(2), high cut 0–14 (11), density 0–10 (10).

### 5.2 Kit delay

4 types, tempo sync (on/off), level (0), time (104), feedback (120),
high/low damping, tap time (50), echo mode (7 modes, with short/medium/long
low/high/pan, tape distortion and wow/flutter), echo tuning (coarse 201–237,
fine 1–201).

### 5.3 Master effect (MFX) — 21 types

One effect per kit, type chosen among 21. Compressor, drive, overdrive,
distortion, fuzz, crusher, phaser, flanger, enhancer, filters (low-pass,
high-pass and general), low/high boosters, isolator, sub-bass, noise
suppressor, saturator, among others. The default type is 11.

**Compressor (on the kit and per voice — same 8 controls):** control,
balance, attack (10), release (20), threshold 0–40 (28), gain 0–80 (46),
ratio 0–13 (11), knee 0–9 (4).

### 5.4 Per-voice effects

Each voice can have its own effect, from the same set as the master effect —
including a per-voice compressor. The per-voice saturator has 20 parameters.

### 5.5 Kit LFO

Shape (5 options), rate, tempo sync. Each voice decides whether it uses the
LFO, where it goes and at what depth (§3).

### 5.6 Outputs

Main stereo mix + 11 sub-outputs, one per voice (BD, SD, LT/LC, MT/MC,
HT/HC, RS/CL, HC/MA, CH, OH, CY, CB). Each voice chooses its output.

## 6. Pattern — sequencer

- **Tempo:** 40.0–300.0 BPM (0.1 step). Internal source or DAW clock;
  position lock to transport.
- **Variations:** 8 per pattern (A–H). Each voice can be on a different
  variation at the same time; switching by MIDI note is immediate.
- **Scale:** common (4 options) + per voice (5 options).
- **Length:** per variation and per voice, 1–16 steps (default 16).
- **Shuffle (swing):** global multiplied by each voice's (0–255) — if the
  voice's is 0, it does not swing even with the global high.
- **Total accent:** its own line on the grid + level button; applies to every
  voice on the step.
- **Flam per step:** type 1 = 0 ms; types 2–9 = 20–48 ms in 4 ms steps.
- **Sub-steps per step:** duplets, triplets or quadruplets (each type with
  its own color on the grid).
- **Weak beats per step:** the step plays quieter (Shift+click shortcut).
- **Mute/solo per voice** (solo takes priority).
- **Scatter:** type (10) and depth (10), with its own pattern and depth per
  step.
- **Auto fill-in:** on/off, cycle, selection, length of the two fills.
- **Master probability:** 1–201.
- **Motion:** records control movement inside the pattern.
- **Kit reference:** each pattern points to a kit (1–128).
- **Export:** drag the pattern to the DAW as MIDI or as audio.
- **Editing:** copy/paste/clear/swap a whole variation; per voice:
  copy/paste/clear/invert/all.

## 7. Factory kits and presets (`PG-TR808` bank)

**10 user kits in the bank:**

| # | Kit |
|---|---|
| 1 | 808 Basic Kit 1 |
| 2 | 808 Basic Kit 2 |
| 3 | 808 Drive Kit 1 |
| 4 | 808 Drive Kit 2 |
| 5 | 808 Long BD |
| 6 | 808 HighTuned |
| 7 | 808 HighTunedCng |
| 8 | 808 LowTunedCng |
| 9 | 808 Drive Kit 3 |
| 10 | 808 Drive Kit 4 |

**32 presets** (`Preset 001`–`Preset 032`), with generic names — each one's
content can only be read by loading the bank in the plugin.

## 8. MIDI

### 8.1 Received notes

| Notes | Function |
|---|---|
| 24–31 | Select variation A–H (immediate switch) |
| 32 | Start the sequencer |
| 33 | Stop the sequencer |
| 35, 36 | Bass drum |
| 37 | Rim shot / claves |
| 38, 40 | Snare drum |
| 39 | Hand clap / maracas |
| 41, 43 | Low tom / low conga |
| 42, 44 | Closed hi-hat |
| 45, 47 | Mid tom / mid conga |
| 46 | Open hi-hat |
| 48, 50 | High tom / high conga |
| 49 | Cymbal |
| 51, 56 | Cowbell |
| 62 / 63 / 64 / 70 / 75 | High tom / mid tom / low tom / hand clap / rim (mirrored high range) |

### 8.2 CCs (default)

| CC | Parameter | CC | Parameter |
|---|---|---|---|
| 7 | Master volume | 52 | HT tuning |
| 9 | Shuffle | 54 | HT level |
| 20 | BD tuning | 57 | RS level |
| 21 | BD tone | 60 | CP level |
| 23 | BD decay | 63 | CH level |
| 24 | BD level | 71 | Total accent |
| 25 | SD tone | 81 | OH decay |
| 26 | SD snappy | 82 | OH level |
| 29 | SD level | 83 | CY tone |
| 46 | LT tuning | 84 | CY decay |
| 48 | LT level | 85 | CY level |
| 49 | MT tuning | 86 | CB tuning |
| 51 | MT level | 88 | CB level |

**MIDI Learn:** right-click a control → learn CC (one CC per control; the
most recent wins). The map can be reset to default or cleared in the options
menu.

### 8.3 MIDI system

Device ID 0–15, omni mode, separate channels for pattern and kit, 23
configurable voice notes, USB and software thru, send and receive of program
change, bank select, edit data and transport messages.

## 9. Integration and options

- **TR-8S:** send and receive user patterns and kits over MIDI.
- **DAW:** position lock to transport; drag pattern as MIDI or audio; reduced
  CPU mode.
- **Window:** two layouts (Original and Compact); zoom by dragging the
  corner.
- **Bank:** 128 patterns + 128 kits per bank, unlimited banks, import/export
  as a file; names up to 16 characters.
- **System:** display contrast, LED brightness, button mode, HH Link (closed
  hi-hat cuts the open one), startup pattern/kit, pattern lock, slider
  colors, auto-save.

## 10. Differences from our 808 (what is missing / diverges)

Read in `crates/orb-engine/src/tr808.rs`, `docs/standard_midi_mapping.md`
§2.3 and `assets/ui/layout.tsv`. Summary only:

1. **Per-voice TUNE and DECAY** — ours only has tuning on the ReBirth toms
   (which does not even exist on the panel: LT/MT/HT have level only); the
   plugin gives tuning and decay to all 11 voices.
2. **Per-voice PAN and GAIN** — do not exist in ours; the plugin has both.
3. **BD ATTACK and tom COLOR** — do not exist in ours.
4. **Effects** — our 808 has no reverb, delay, MFX or compressor (neither
   per voice nor per kit); the plugin has all three levels.
5. **Per-voice shuffle** — ours is on/off per pattern only; the plugin
   multiplies global × per voice.
6. **Flam on the 808, sub-steps, weak beat, scatter, probability, motion** —
   do not exist in our 808 (flam exists only in our 909).
7. **Per-voice length and per-voice variation** — ours has one length per
   pattern and one active variation; the plugin has both per voice.
8. **Different CC and note map** from ReBirth (see §8 against
   `standard_midi_mapping.md` §2.3); the plugin's map is the TR-8S family
   map — confirm against the 909 analysis whether 808 and 909 share the map
   (`skills/plugin-tr-909/SKILL.md`).
9. **ACB/FM/PCM timbres** — ours uses samples + synthesized bass drum/cymbal;
   the plugin synthesizes or samples per slot, with 307 timbres.
10. **Per-voice sub-outputs** — ours has only the mix; the plugin has 11
    outputs.

## 11. What can only be confirmed by running the plugin

- Real curves (Hz, ms, seconds, dB) behind the 0–255 ranges.
- Names of the 21 MFX types, 7 reverb types and 4 delay types (only the
  indexes were in the parameter database).
- Content of the 32 presets and exact values of the 10 kits.
- Sound of the ACB × FM × PCM engines per slot.
- Whether the 909 shares this CC map.
- Scatter, auto fill-in and motion behavior during playback.
