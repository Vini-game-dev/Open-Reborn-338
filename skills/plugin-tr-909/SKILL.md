# Plugin TR-909 — Roland Cloud v1.1.3

> Reference notes on a Roland plugin, in our own words, from factual
> parameter data. Not affiliated with or endorsed by Roland; consult the
> official Roland manual/plugin. See `skills/roland-manuals/SKILL.md`.
> Project credit: Black Tie (Elton Matic).

Living reference for the TR-909 plugin, gathered by internal inspection of
the `.vst3`, the interface files (Script UI), the factory bank
(`1 Preset.bin`, decoded) and the launch-version manual. Everything here is
written in our own words; numeric values, ranges and defaults came from the
plugin's internal data (Script.xml and bank), not from manual text.

> **Attention:** the binary is version **1.1.3.22072** — newer than the 2018
> manual. What the manual describes is the launch version; 1.1.3 carries the
> TR-8S timbre engine (FM and modeled analog timbres, per-voice FX, Scatter,
> Motion, delay/reverb/MFX). Where the two diverge, the binary wins. Plugin
> files are commercial and private — never commit them to this repository.

## When to use

- To correct Reborn's 909 behavior against the living reference (engine
  `crates/orb-engine/src/tr909.rs`, panel `assets/ui/layout.tsv`).
- To import the factory kits/patterns as a sound and groove reference.
- To align Reborn's MIDI (notes, CCs, multi-out) with the plugin's.
- To draw the 909 skin — see `skills/plugin-tr-909/SKIN.md`.

## 1. The 11 voices

Fixed order on the panel and in MIDI: 1 BD (bass drum), 2 SD (snare), 3 LT,
4 MT, 5 HT (low/mid/high toms), 6 RS (rim), 7 HC (hand clap), 8 CH (closed
hi-hat), 9 OH (open hi-hat), 10 CC (crash), 11 RC (ride).

Each slot carries a timbre with a fixed ID: BD 27, SD 41, LT 31, MT 33, HT 34,
RS 35, HC 36, CH 37, OH 38, CC 39, RC 40. In the bank file the slots appear
ordered by ascending ID (SD comes last).

### 1.1 Per-voice controls (internal model — 0–255 scale unless stated)

| Control | Range | Default | On the classic panel |
|---|---|---|---|
| TUNE | 0–255 | 128 | BD, SD, LT, MT, HT, CC, RC |
| DECAY | 0–255 | 128 | BD, SD, LT, MT, HT, CH, OH |
| LEVEL | 0–255 | 255 | all |
| GAIN | 0–161 | 81 | model only (not a panel knob) |
| PAN | 0–255 | 128 | expanded view |
| REVERB SEND | 0–255 | 128 | model only |
| DELAY SEND | 0–255 | 224 | model only |
| LFO SWITCH | 0/1 | 1 | model only |
| LFO DEST | 0–62 | 1 | model only |
| LFO DEPTH | 0–255 | 128 | model only |
| BOOST | 0–255 | 128 | expanded view (see §1.3) |
| FX (send to the voice FX) | 0–255 | 0 in Script / 128 in factory kits | model only |

Each voice's third knob changes function by voice:

- **BD: ATTACK** (0–255, default 128) — the bass drum click/attack.
- **SD: SNAPPY** (0–255, default 128) — the snare-wire noise; to the left the
  sound is drier, to the right the decay extends.
- **Toms: COLOR** (0–255, default 128) — the tom's character.
- **CH/OH/CC/RC: PCM control** — Coarse Tune 0–48 (default 24), Rate 0–200
  (default 200), Spread 0–100 (default 50), Bit Reduce 0–12 (default 0),
  Attack, Hold (mode/time/step) and a filter with cutoff, resonance, attack,
  decay, envelope and velocity.

### 1.2 Timbre engines per slot

The slot is not just "the 909 sound": the plugin accepts three timbre
families per voice, inherited from the TR-8S engine:

- **Modeled analog (ACB):** VCO with envelope/attack/decay, oscillator/noise
  mix, high-pass, filter with type (6 options), cutoff, resonance, envelope,
  attack, decay, key follow and velocity, VCA with attack, and modulation
  (waveform, rate, delay, VCO/VCF/VCA destinations, trigger).
- **FM:** per voice, with depth, ratio/frequency, decay, feedback, high-pass
  and low-pass filters with resonance, pitch envelope; BD adds body and
  click; SD adds noise; toms add noise; hand clap has clap count, interval
  between them and nuance; percussion voices have harmonics; two voices have
  two operators.
- **PCM (sample):** address, size, start, end, maximum end, sample rate,
  channel (0–2) and gain (0–36, default 18). The audio data lives inside the
  binary and is not extractable by inspection — the bank stores only the
  parameters.

### 1.3 Per-voice FX + BOOST

Each voice has its own effect, with 17 types (the type is a number 0–16,
default 12 in Script; factory kits use type 0). Types present in the model:
Boost, Comp+Drive, Comp, Crusher (bit/rate reduction), Drive, envelope
filter, filter, Hi-Boost, high-pass, isolator, Lo-Boost, low-pass, ring mod,
saturator, Spread and Thru.

**Per-voice compressor** (the same block in Comp and Comp+Drive): Attack
default 158, Release 49, Threshold 0–40 (default 8), Gain 0–80 (default 47),
Ratio 0–13 (default 3), Knee 0–9 (default 0), Balance default 128.
Comp+Drive adds: Drive default 192, Level 45, HP 64, pre-EQ (freq 128, lows
214, highs 174) and post-EQ (freq 128, lows 214, highs 214).

**BOOST** (0–255, default 128, expanded-view knob): pushes the voice's sound.
In factory drive kits, BOOST rises and LEVEL falls with it to compensate (see
§4). What BOOST actually feeds (compressor gain, drive or volume) can only be
confirmed by running the plugin.

## 2. Kit

A kit gathers the 11 voices + the kit effects. Names up to 16 characters.

- **KIT LEVEL** 0–127, default 107 (factory kits: 108).
- **TOTAL TUNE** 0–255, default 128 — kit-wide tuning.
- **Groups:** kit and each voice belong to groups (bit masks) for switching
  kits by group; each voice has a slider color (0–11): BD 0, SD 1, LT/MT/HT
  3, RS/HC 1, CH/OH/CC/RC 2.
- **Kit delay:** type 0–3, tempo sync, level, time (default 104), feedback
  (default 120), high/low cut/damping, tap time; tape echo mode (mode 0–6,
  lows/highs 0–30, S/M/L pans, tape distortion 0–8, wow/flutter); pitch shift
  (coarse 201–237, default 224; fine 1–201, default 101).
- **Kit reverb:** type 0–6 (default 2), time (default 150), level (default
  0), pre-delay 0–100 (default 20), low cut 0–17 (default 2), high cut 0–14
  (default 11), density 0–10 (default 10).
- **Kit Multi-FX:** type 0–20 (default 11), on/off (default off). Each type
  has its parameters (comp, drive, filter, phaser, flanger etc.).
- **Kit LFO:** waveform 0–4, rate (default 128), tempo sync (default on).
- **External input:** gain 0–161 (default 81), pan, reverb/delay sends;
  sidechain with source 0–11, type 0–7 and depth.
- **Outputs:** each voice and the external input can go to one of 10 outputs
  (0–9) — main mix + 11 sub-outputs, one per voice (BD = sub 1 … RC = sub
  11).
- **Kit references:** each voice can reference another kit (KIT REF 1–11); in
  the factory kits only OH references (REF 9 = 8).

## 3. Pattern and sequencer

- **128 patterns × 8 variations (A–H) + 128 kits per bank; unlimited banks**
  (each bank is a file). Pattern and kit names up to 16 characters. No
  song/track mode — the arrangement is left to the DAW.
- **Tempo** 40.0–300.0 BPM (default 125.0). Each pattern points to a kit
  (reference 1–128).
- **3-state step:** off / weak (WEAK, lights dimmer) / strong. Weak combines
  with flam and with sub-step. In the bank, normal step = value 80, weak =
  value 50.
- **Total accent, and only it:** the top line marks accented steps; every
  voice playing on that step receives the accent, at the strength of the
  TOTAL ACCENT knob (0–255, default 0). **There is no per-voice accent in the
  plugin** (the hardware has it, for 6 voices).
- **Flam:** 9 types per pattern (FLAM SPACING 0–8, default 1): TYPE1 = 0 ms;
  TYPE2–9 = 20–48 ms in 4 ms steps. Flam is per step, in absolute time (does
  not scale with BPM), and combines with weak.
- **Sub-step:** divides the step into 2 (duplet), 3 (triplet) or 4
  (quadruplet) repetitions; can differ on each step; combines with weak.
- **LAST STEP per voice and per variation** (default 16): each voice and each
  variation can have its own length — allows polyrhythm. When lengths differ,
  the marked voice (red outline) follows the TOTAL ACCENT accented steps;
  clicking another voice changes the marked one.
- **SCALE** common 0–3 (default 2) + per voice 0–4; the vertical background
  stripes mark the quarters.
- **Shuffle:** general 0–255 (default 128) **multiplied** by each voice's
  (0–255, default 255); if a voice's shuffle is 0, there is no shuffle on it
  even with the general high. There is also trigger shuffle.
- **MUTE/SOLO per voice** (solo takes priority).
- **Independent per-voice variation:** each voice can be playing a different
  variation; the indicator shows which variation each voice plays. Switching
  variation by MIDI note is immediate (does not wait for the bar turn) and
  locks the A–H buttons until stopped.
- **Scatter:** type 0–9, depth 0–9, with pattern and depth per step (16
  steps) — shuffles the rhythm.
- **Auto Fill In:** on/off, cycle 0–5 (default 4), selection 0–10 (default
  10), last step of fills 1 and 2.
- **Motion:** on/off — records parameter automation per step.
- **Master probability** 1–201 (default 101).
- **Variation editing:** copy/paste/clear/swap variations; per instrument:
  copy/paste/clear/invert/all on.
- **Drag & drop** the pattern to the DAW as MIDI or as audio; Position Lock
  (follows the DAW transport); MIDI Learn by right-clicking any knob;
  send/receive patterns with the TR-8S.

## 4. Factory kits and patterns (`1 Preset.bin` bank)

Bank with 128 kits (9 named, 119 empty) and 128 patterns (all with content,
generic names `Preset 001`–`Preset 128`).

Common base of the 9 kits: KIT LEVEL 108, reverb type 2 / time 150, delay 104
/ feedback 120, MFX type 11 off, GAIN 81 on all voices, reverb/delay sends 0,
per-voice FX type 0, ATTACK/SNAPPY/COLOR 128, TOTAL TUNE 128.

| Kit | What changes (TUNE/DECAY/LEVEL, 0–255 scale) |
|---|---|
| 909 Basic Kit | Everything 128/128; LEVEL BD 220, SD/LT/CH/OH/CC/RC 204, MT/HT/RS 180, HC 175; PAN BD 128, SD 98, LT 128, MT 98, HT 128, RS 158, HC 128, CH 128, OH 168, CC 168, RC 138 |
| 909 High Tuned | BD 180/173, SD 135, LT/MT/HT/RS 204, RC 135, LT DECAY 80 |
| 909 Low Tuned | BD 50, SD 80, LT 50, MT/HT/RS 70, RC 80; MT/HT/RS DECAY 180 |
| 909 Tight | BD 174/76, LT DECAY 73, MT/HT/RS DECAY 0, OH DECAY 45 LEVEL 230, CC DECAY 80 LEVEL 230 |
| 909 Long Decay | BD 100/220, SD 105, LT 101, MT/HT/RS DECAY 220, OH/CC DECAY 150, RC 105 |
| 909 Drive Kit 1–4 | BOOST 178→192→208→228 (BD/SD) with LEVEL falling (BD 100→80→69→60; SD 80→65→40→30; OH/CC 80→65→35→25) |

Factory patterns (variation A decoded; tempos: 112 at 125.0 BPM, 10 at 128.0,
2 at 130.0, 1 at 90.0, 1 at 142.0, 1 at 175.0, 1 at 127.0):

- **Preset 001** (125.0 BPM, shuffle 190): BD 0/4/8/12, SD 4/12 (+ weak
  11/15), CH in eighth notes, OH 2/6/10/14 — the classic four-on-the-floor
  groove.
- **Preset 002** (90.0 BPM, shuffle 163): BD 0/2/7/10/13, SD 4/12, CH
  0/1/4/5/8/9/12/13/14, OH 7/15.
- **Preset 003** (125.0 BPM, accent 50): different LAST STEPs per voice (BD 3,
  SD 10, LT 12, MT 6, HT 9, RS 8, HC 7, CH 11, OH 11, CC 15, RC 15) —
  polyrhythmic preset.

## 5. MIDI

- **Notes:** 24–31 variation A–H, 32 start, 33 stop, 35/36 BD, 37 RS, 38/40
  SD, 39 HC, 41/43 LT, 42/44 CH, 45/47 MT, 46 OH, 48/50 HT, 49 CC, 51 RC —
  the same map as the hardware. Pattern channel default 10; kit channel
  default 1; 23 assignable instrument notes (default off).
- **CCs (2018 map):** 7 VOLUME, 9 SHUFFLE, 20 BD TUNE, 21 BD ATTACK, 23 BD
  DECAY, 24 BD LEVEL, 25 SD TUNE, 26 SD SNAPPY, 28 SD TONE, 29 SD LEVEL, 46
  LT TUNE, 47 LT DECAY, 48 LT LEVEL, 49 MT TUNE, 50 MT DECAY, 51 MT LEVEL, 52
  HT TUNE, 53 HT DECAY, 54 HT LEVEL, 57 RS LEVEL, 60 CP LEVEL, 62 CH DECAY,
  63 CH LEVEL, 71 TOTAL ACCENT, 81 OH DECAY, 82 OH LEVEL, 83 CC TUNE, 85 CC
  LEVEL, 86 RC TUNE, 88 RC LEVEL. **CC 22 and 27 do not appear in the 2018
  table** — they are the holes in the shared 808/909 map, where COMP (BD/SD)
  sits. Confirm in 1.1.3 by running the plugin.
- **System:** Device ID 0–15, Omni, USB MIDI Thru, Soft Thru, send and receive
  of Program Change, Bank Select, Edit Data, Nudge, Shuffle and FA/FC.

## 6. What our code has / does not have (summary)

Matches: classic panel (same knobs), total accent with gains 0.8/2.0/1.5,
3-state step, CH→OH choke (0.996), 35–51 note map, retrigger = restart.

Missing or diverging (in order): flam calibrated in ms (our 0–127 knob gives
0–~57 ms linear, 0.446 ms per unit — the plugin's types are 0, 20, 24, 28,
32, 36, 40, 44, 48 ms → knob 0, 45, 54, 63, 72, 81, 90, 99, 108); LAST STEP
per voice/variation; per-voice shuffle; sub-step; COMP/BOOST + per-voice
GAIN/PAN; check whether accent lengthens decay (today ours only multiplies
gain).

Plugin extras that are new functions (not corrections): Scatter, Motion,
per-kit delay/reverb/MFX, per-voice LFO, sidechain, external input, per-voice
multi-out, probability, TOTAL TUNE, FM/ACB/PCM timbres.

## 7. What can only be confirmed by running the plugin

Does CH→OH choke exist? Does accent lengthen decay? What does BOOST actually
do, and what is FX Type 0? Which parameters does the DAW expose (names/
ranges)? Do CC 22/27 control COMP in 1.1.3? Does SD TONE (CC 28) still exist?
Names of the 17 per-voice FX and the 21 kit MFX. Real curves (decay in ms,
accent in dB, TUNE in cents). How the FM/ACB timbres sound.
