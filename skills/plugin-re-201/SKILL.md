# Plugin RE-201 — tape echo + spring reverb (Roland Cloud) — Reborn 338

> Reference notes on a Roland plugin, in our own words, from factual
> parameter data. Not affiliated with or endorsed by Roland; consult the
> official Roland manual/plugin. See `skills/roland-manuals/SKILL.md`.
> Project credit: Black Tie (Elton Matic).

Internal reference for bringing the tape-echo sound into Reborn's effects
rack. Everything here was gathered from the plugin's internal data (DSP class
names, Script UI, text tables and the preset bank) and rewritten in our own
words — no manual quotation and no copied code. The original material is
commercial and private: never commit it to this repository. Branched skin in
`skills/plugin-re-201/SKIN.md`.

## When to use

- To design or improve Reborn's Delay (`crates/orb-engine/src/delay.rs`,
  `rack.rs`): multi-tap modes, filter in the feedback, tape instability,
  note sync, spring reverb.
- To create echo presets in Reborn inspired by the plugin's 59 (§6).
- To design the UI of an echo module in `orb-ui-art` — see
  `skills/plugin-re-201/SKIN.md`.

## 0. What it is

An effect, not an instrument: it emulates a tape echo with three playback
heads plus a spring reverb, with an input preamp that is part of the sound.
It works both as an insert (dry mixed at the output) and as a send return
(wet only). Four DSP blocks in a chain: input → echo → output → spring.

## 1. Signal chain

1. **Input** — three inputs with their own gain: microphone (high gain), PA
   (for return use) and instrument (normal gain). A selector chooses which
   enters; a switch turns the echo on/off on the instrument input only.
2. **Echo** — the signal is recorded to tape (the VU shows that level) and
   read by up to three heads at different distances. Rate is the tape speed.
3. **Output** — mixes dry + echo, with output gain in three steps
   (low/medium/high) and a switch that cancels echo and reverb, leaving only
   the dry.
4. **Spring** — spring reverb in parallel, with its own volume; it joins in
   the modes that include it.

The flow diagram the plugin draws changes with mono or stereo track, chosen
input, mode and echo cancel.

## 2. Parameters — main panel (the original unit)

All audio values go from 0 to 255 (center 128, unless stated). Defaults in
parentheses.

| Parameter | Range | Default | What it does |
|---|---|---|---|
| Power | 0–1 | 1 | On/off; reproduces the original switch's behavior |
| Mic Volume | 0–255 | 0 | Microphone input recording level |
| PA Volume | 0–255 | 0 | PA input recording level |
| Instrument Volume | 0–255 | 0 | Instrument input recording level |
| Input Select | 0–2 | 0 | Mic / PA / Instrument |
| Instrument (ECHO/NORMAL) | 0–1 | 0 | Turns echo on/off on the instrument input |
| Output Gain (H/M/L) | 0–2 | 0 | Output gain; M is the standard |
| Echo Cancel | 0–1 | 0 | Cancels echo and reverb; only dry passes; the VU goes dark |
| Mode Selector | 0–11 | 0 | 12 head + reverb modes (§3) |
| Repeat Rate | 0–255 | 128 | Tape speed = interval between echoes; center is normal |
| Intensity | 0–255 | 128 | Number of repeats (feedback) |
| Echo Volume | 0–255 | 75 | Echo volume against the dry; does not touch the dry |
| Bass | 0–255 | 128 | Echo-only lows, never the dry's |
| Treble | 0–255 | 128 | Echo-only highs, never the dry's |
| Reverb Volume | 0–255 | 75 | Spring depth (only in modes with reverb) |

Meters: VU of the signal entering the record head (useful range between −3
and 0) and a peak lamp that lights with a strong signal and blinks nonstop in
overload. Adjust the three input volumes so the VU stays in range without the
lamp blinking constantly — that is how the point between preamp noise and
distortion is set.

## 3. The 12 modes (the heart of the sound)

Three heads at 0.5 / 1.0 / 1.5 of the base time. The mode chooses which sound
and whether the spring joins. Count: 4 echo-only, 7 echo-with-reverb, 1
reverb-only.

| # | Without sync (heads) | With sync (multipliers) |
|---|---|---|
| 0 | Head 1 | x0.5 |
| 1 | Head 2 | x1.0 |
| 2 | Head 3 | x1.5 |
| 3 | Heads 2 + 3 | x1.0 + x1.5 |
| 4 | Head 1 + reverb | x0.5 + reverb |
| 5 | Head 2 + reverb | x1.0 + reverb |
| 6 | Head 3 + reverb | x1.5 + reverb |
| 7 | Heads 1 + 2 + reverb | x0.5 + x1.0 + reverb |
| 8 | Heads 2 + 3 + reverb | x1.0 + x1.5 + reverb |
| 9 | Heads 1 + 3 + reverb | x0.5 + x1.5 + reverb |
| 10 | Heads 1 + 2 + 3 + reverb | x0.5 + x1.0 + x1.5 + reverb |
| 11 | Reverb only | Reverb only |

The most-used mode in the factory presets is 2 (third head only); reverb-only
appears in 6 of the 59.

## 4. Parameters — expanded panel (plugin only)

| Parameter | Range | Default | What it does |
|---|---|---|---|
| Tempo Sync | 0–1 | 0 | Locks repeat rate and LFO rate to the host tempo |
| Rate Range | 0–2 | 1 | Slow / Normal / Fast — shifts the time grid (§5) |
| Stereo Mode | 0–1 | 0 | Single (like the original) / Dual (independent L and R) |
| Condition | 0–255 | 128 | Unit age: one way more degraded/warm/imprecise, the other more ideal and clean |
| W/F (wow/flutter) | 0–255 | 128 | Motor rotation instability; positive accentuates, negative softens |
| Motor Torque | 0–255 | 128 | Motor response when turning rate: positive slower, negative faster; at minimum it turns off (changes instantly) |
| Low Cut | 0–255 | 128 | Low cut at the heads' output; positive cuts more |
| High Cut | 0–255 | 128 | High cut at the heads' output; positive cuts more |
| LFO Waveform | 0–5 | 0 | SINE, TRIANGLE, SAWTOOTH, SAWTOOTH (INV), SAMPLE & HOLD, RANDOM |
| LFO Rate | 0–255 | 0 | Tape-speed modulation rate (with sync it becomes a note) |
| LFO Depth | 0–255 | 0 | Modulation depth; at minimum the LFO turns off |
| Master | 0–255 | 128 | Overall volume |

The tone controls (bass, treble, cuts, condition, wow/flutter, torque) are
bipolar around center 128: the display value is `value − 128` (e.g. torque
shows OFF / −127…+127). The LFO has its own LED blinking in rhythm.

## 5. Note sync

With sync on, the repeat rate (and LFO rate) stops being continuous and
follows a host note grid, from 2/1 to 1/128, with dotted (D) and triplet (T)
variants. Three ranges:

- **Slow**: 2/1 → 1/8
- **Normal**: 1/1 → 1/16
- **Fast**: 1/2 → 1/32

Each range is the same grid shifted one time octave. The mode with sync shows
multipliers (x0.5 / x1.0 / x1.5) instead of heads.

## 6. Factory presets (59, decoded from the bank)

Format: header with signature and counter (59) + 1024 bytes per patch (name
in 16 characters + 128 values, in §2/§4 order). Families:

- **Base** (5): Default Setting, RE-201 ECHO, RE-201 ECHO+REV, RE-201 REVERB,
  RE-201 PREAMP.
- **PA: (wet only, for return)** (10): PA:ECHO (Wet), PA:ECHO+REV(Wet),
  PA:REVERB (Wet), PA:Dub Plate/16D, PA:UK Mod Echo, PA:Self Lp Echo, PA:Snare
  Fun /8D, PA:DrRefractor/8, PA:MelodicEcho/4, PA:MaximumReverb.
- **Drums/rhythm** (11): Snare Fun /8D, Percussion /8, Drm Refractor /8, Bts
  Dissector/16, Drum Echo /16D, Cloud Cover /8T, Rhythm Echo /16, Hi Hat Dance
  /32, Stereo Run /16D, Amb LoFi Echo/8D, Loop Berserker/4.
- **Melodic** (13): Melodic Echo /4, Cinematic Amb /4, Synth Bass /4, Dirty
  Synth Bass, Guitar Solo Echo, OD Guitar Delay, Amb Guitar World, Magnetic
  Lead, EP Wash Out, Crystalized Keys, Slap Back, Plucker, Cosmic Strings.
- **Voice/pad/ambience** (13): Pad Zone, LoFi Space Flute, Vocal Madness,
  Choir Space, Junkyard Crushr, Direct Dimension, Space Jet, Mod Ghost, Fast
  Echo Reverb, Warm Echo Reverb, OD Vocal Reverb, Self Loop Reverb, Maximum
  Reverb.
- **Extreme effects** (7): Dub Plate /16D, UK Mod Echo, Mid Short, Self Loop
  Echo, Fade Echo, FX Generater, FX CrazyFeedback.

Recipes the numbers reveal (0–255 values):

- **Classic tape echo**: mode 2, rate at center, intensity ~160, echo 75,
  reverb 90, everything else at center.
- **Synced dub**: sync on, mode 2, high rate (~244), intensity ~221, echo
  ~239, low condition (~68, new unit), low wow/flutter.
- **Heavy modulation** (`UK Mod Echo`): condition 154, wow/flutter 206, torque
  178, LFO at maximum, Fast range, lows cut (40), highs at maximum (255).
- **Heavy reverb only** (`Maximum Reverb`): mode 11, condition/wow/torque at
  maximum (255), bass and treble at maximum, reverb 217, Dual stereo.
- **Self-oscillation** (`FX CrazyFeedback`): mode 4, intensity 254, low echo
  (65), wow/flutter and torque at 192, LFO depth 220.
- **Slapback**: low rate (~82), intensity zeroed (a single repeat), echo ~69.
- Reverb has two dominant plateaus: 90 (a touch of spring, 20 patches) and 217
  (heavy reverb, 8 patches). Typical intensity sits between 150 and 221.

## 7. What Reborn already has and what is missing

Today (`crates/orb-engine/src/delay.rs`, `rack.rs`, `dist.rs`, `comp.rs`,
`docs/standard_midi_mapping.md`):

- A **single-tap** Delay, send, 5 controls: enable, steps 1–32, triplet/
  sixteenth mode, feedback, pan. Defaults `[1, 3, 1, 80, 64, 0]`. Feedback
  with 1/127 scale and smoothing; length limited to 0x1FFFF samples; MIDI CC
  100–103 (steps, triplet, pan, feedback) and CC 75 (enable); per-instrument
  send on CC 11–22.
- Dist (enable/amount/shape) and Comp (enable/amount/threshold + meters) as
  per-instrument inserts; Delay as a send.

Missing, in order of impact on the sound:

1. **Multi-tap**: 3 heads (0.5 / 1.0 / 1.5) with the 12 modes — that is what
   gives the echo its rhythm.
2. **Filter in the feedback**: bass/treble + cuts at the heads, so the echo
   darkens with each repeat instead of repeating clean.
3. **Instability**: wow/flutter + speed LFO (6 shapes) + motor slew when
   changing rate.
4. **Spring**: spring reverb in the same module (or a spring send in the rack)
   — half the modes depend on it.
5. **Note sync** with dotted/triplets + Slow/Normal/Fast range — today we only
   have steps.
6. **Preamp with per-input gain + recording VU** — input saturation is part of
   the sound.
7. **Condition as a macro** — one knob pushing degradation, instability and
   tone together.

## 8. Header and extras (for the UI)

- Patch name, previous/next, menu, undo/redo, **A/B** (two complete settings
  with copy between them), input/output meters, bypass.
- Menu: Pristine (clean) / Aged (worn) appearance, save as default, MIDI CC
  mapping, clear mapping, help, about, authentication.
- Window with 12–200% zoom (default 37); main panel 2342×1253 px; with the
  expanded panel, 2342×1973 px.
- UI fonts: Roboto Regular/Bold.

## 9. What can only be confirmed by running it

- The rate in milliseconds per repeatRate value and the low/high cut
  frequencies.
- How much wow/flutter and the LFO detune (in cents or ms) and the motor slew
  time.
- The preamp saturation curve and the spring decay.
- The exact sync-grid limits (which value becomes each note).
- The VST3 parameter order exposed to the host (automation) and the factory
  MIDI CC map.
- How each of the 59 presets sounds — the numbers above describe the
  settings, not the sound.
