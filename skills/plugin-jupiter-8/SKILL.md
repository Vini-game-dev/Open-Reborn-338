# plugin-jupiter-8 — JUPITER-8 (Roland, VST3 plugin v2.0.3)

> Reference notes on a Roland plugin, in our own words, from factual
> parameter data. Not affiliated with or endorsed by Roland; consult the
> official Roland manual/plugin. See `skills/roland-manuals/SKILL.md`.
> Project credit: Black Tie (Elton Matic).

Internal reference for the JUPITER-8 polyphonic synthesizer in its plugin
version (PLUG-OUT, compatible with the SYSTEM-8 hardware). Everything here
was gathered from the plugin's own data model and its interface — in our own
words, with no manual quotation and no copied code. Original files are
commercial and private — never commit them to this repository.

## What this skill is for

- Looking up any JUPITER-8 parameter with range and initial value.
- Reproducing its timbres in Reborn AI (which approximates timbres on the
  TB-303) and planning a future polyphonic instrument in Reborn.
- Specifying the branched skin (`skills/plugin-jupiter-8/SKIN.md`).

## Architecture overview

Polyphonic, 2–8 voices (default 8). Each voice: 2 oscillators +
sub-oscillator + noise → mixer → high-pass → low-pass → amplifier. Two ADSR
envelopes (one for the filter, one for volume), one LFO with 6 shapes,
portamento, arpeggiator, chord memory, a 64-step step sequencer and three
effect blocks (distortion, delay/chorus/flanger, reverb) plus a multi-effect.

There are no samples: all sound is born from oscillators. There are no loops
or pre-recorded rhythms — rhythmic movement comes from the arpeggiator and the
sequencer.

## Oscillators

### VCO-1
| Parameter | Range | Default | Notes |
|---|---|---|---|
| Waveform | 0–5 | 0 (saw) | saw, asymmetric pulse, triangle, sine, square, noise |
| Octave | 0–5 | 3 (16′) | 64′, 32′, 16′, 8′, 4′, 2′ |
| Cross modulation (by VCO-2) | 0–255 | 0 | raising it makes the sound metallic/complex |
| Pulse width | 0–255 | 0 | manual or modulated (see below) |
| Pulse-width source | 0–5 | 0 (manual) | manual, LFO, ENV-1 (+), ENV-1 (−), ENV-2 (+), ENV-2 (−) |

### VCO-2
| Parameter | Range | Default | Notes |
|---|---|---|---|
| Waveform | 0–5 | 0 (saw) | same 6 as VCO-1 |
| Octave | 0–5 | 3 (16′) | 64′–2′ |
| Fine tuning | 0–255 | 128 (center) | detunes against VCO-1 — the sound's chorus |
| Sub-octave | 0–72 | 36 | in semitones |
| Sync | 0–1 | 0 (off) | restarts VCO-2's cycle together with VCO-1 — complex wave |
| LOW FREQ | 0–1 | 0 (off) | on, VCO-2 becomes a second LFO (free tuning, the same on any key) |

### Oscillator modulation
| Parameter | Range | Default |
|---|---|---|
| LFO depth on VCO | 0–255 | 128 (zero) |
| ENV-1 depth on VCO | 0–255 | 128 (zero) |
| Modulation target (VCO-1/VCO-2) | 0–8 | 0 |
| VCO-1 coarse tuning | 0–22 | 11 (center) |
| VCO-1 fine tuning | 0–255 | 128 (center) |
| OSC-3 waveform | 0–5 | 1 |
| OSC-3 tuning | 0–255 | 128 (center) |

### Mixer (4 sources, 0–255 each)
| Source | Default |
|---|---|
| VCO-1 | 128 |
| VCO-2 | 0 |
| Sub-oscillator / OSC-3 | 0 |
| Noise | 0 |

Sub type: 0–3 (default 0). Noise type: 0–3 (default 1).

## Filter

| Parameter | Range | Default | Notes |
|---|---|---|---|
| High-pass cutoff (HPF) | 0–255 | 0 | cuts lows below the cutoff |
| Low-pass cutoff (VCF) | 0–255 | 255 (open) | cuts highs above the cutoff |
| Resonance | 0–255 | 0 | emphasizes the cutoff region |
| Low-pass slope | 0–5 | 2 (−12 dB/oct) | −24, −18 or −12 dB per octave |
| Cutoff modulation by envelope | 0–255 | 128 (zero) | depth |
| Filter envelope source | 0–8 | 0 | ENV-1 (+/−), ENV-2 (+/−) and others |
| Cutoff modulation by LFO | 0–255 | 128 (zero) | |
| Key follow (key → cutoff) | 0–255 | 128 (center) | below center the cutoff falls on high notes |
| Velocity sensitivity (filter) | 0–255 | 0 | |

## Envelopes (ADSR, 0–255 per stage)

| Envelope | Attack | Decay | Sustain | Release | Use |
|---|---|---|---|---|---|
| ENV-1 | 0 | 0 | 255 | 0 | filter |
| ENV-2 | 0 | 0 | 255 | 0 | volume |

Factory default: attack and decay at zero, full sustain, zero release (the
note sustains while the key is pressed and cuts on release).

Key follow on/off per envelope: on, attack/decay/release lengthen on low
notes and shorten on high ones (like a decaying instrument).

## Amplifier (VCA)

| Parameter | Range | Default |
|---|---|---|
| Level | 0–255 | 128 |
| LFO modulation (tremolo) | 0–255 | 128 (zero) |
| Tone | 0–255 | 128 (center) |
| Velocity sensitivity | 0–255 | 0 |
| Fixed level (switch) | 0–1 | 1 (on) |

## LFO

| Parameter | Range | Default | Notes |
|---|---|---|---|
| Waveform | 0–5 | 0 (sine) | sine, triangle, saw, square, random 1, random 2 |
| Rate | 0–255 | 175 | tempo-syncable |
| Fade-in delay | 0–255 | 0 | time to reach maximum amplitude |
| Key trigger | 0–1 | 0 | on: the cycle restarts on each note |
| Repeated envelope trigger | 0–1 | 0 | on: the envelope retriggers on each LFO cycle |
| LFO variation | 0–8 | 0 | |
| Depth on VCO / VCF / VCA | 0–255 | 128 (zero) | one per destination |

## Performance

| Parameter | Range | Default | Notes |
|---|---|---|---|
| Portamento (time) | 0–255 | 0 | pitch glide between notes |
| Portamento type | 0–1 | 0 | 1 = fixed time per jump; 2 = fixed rate per jump |
| Legato | 0–1 | 0 | portamento only when playing legato |
| Assign mode | 0–3 | 0 | MONO, UNI (unison), POLY-1, POLY-2 |
| Bend range | 0–23 | 2 | semitones |
| Bend gain (multiplier) | 0–3 | 0 | x1, x2, x3, x4 |
| Bend on/off per VCO | 0–1 | 1 | one per oscillator |
| Bend sensitivity (VCO / VCF) | 0–255 | 255 | one per destination |
| Modulation sensitivity (VCO / VCF) | 0–255 | 128 | one per destination |
| Master tuning | 0–200 | 100 | 430.0–450.0 Hz in 0.1 steps (440.0 at center) |
| Transpose | 0–11 | 0 | semitones |
| Tempo | 0–2600 | 880 | 40.0–300.0 BPM (88.0 by default) |
| Tempo sync | 0–1 | 0 | locks LFO and delay to the tempo |
| Key hold | 0–1 | 0 | holds the notes |
| Octave shift | −3…+3 | 0 | keyboard octave buttons |
| Master volume | 0–255 | 128 | |

## Analog aging (CONDITION + CIRCUIT MOD)

Two controls only this plugin has, and they are the heart of its character:

- **CONDITION (0–255, center 128)**: simulates analog-circuit degradation over
  decades. Below center the sound is more "ideal" and precise; above, warmer
  and more imprecise.
- **CIRCUIT MOD (0–255, default 0)**: simulates the board's calibration
  trimpot. The higher it is, the more calibration difference **between
  voices** — each voice detunes and responds a little differently, giving
  irregularity and expression. Its zero point changes with CONDITION.

For Reborn: CONDITION becomes global detuning + slight instability; CIRCUIT
MOD becomes per-voice/note variation (slightly different detune and filter on
each voice).

## Arpeggiator, scatter, chord memory

| Feature | Parameters |
|---|---|
| Arpeggiator | on/off; UP, DOWN, UP&DOWN, RANDOM modes; 1–4 octave range; source and destination |
| Scatter | 10 types; depth −5…+5 — remixes the phrasing in real time |
| Chord memory | on/off; 11 formats; up to 16 notes per chord (default: C/E/G on voices 1–3) |

## Step sequencer

- 64 steps × 8 voices. Per step and per voice: note (0–127, default 36),
  velocity (0–127) and gate (0–99, default 49) + note flag.
- Global controls: length (0–63, default 15), first and last step, scale
  (0–5), playback mode (0–5), gate ratio (0–255, default 128), shuffle
  (0–255, default 128), smoothing (0–2).

## Effects

### EFFECT (distortion) — 6 types
Overdrive, distortion, metal, fuzz, crusher, phaser. Controls: type, character
(0–255, default 128) and level (0–255, default 0).

### DELAY — 6 types
Delay, pan-delay, chorus 1, chorus 2, flanger, delay+chorus. Controls: type,
time (0–255, default 128, syncable), level, feedback (0–255, default 120), tap
time (0–100, default 50), pre-delay, low/high cut, low/high damping with its
own frequency.

### Chorus / flanger (details)
Pre-delay (0–80, default 20), low cut (0–17, default 2) and high cut (0–14,
default 13); internal or external LFO source, external LFO gain and offset.
Flanger: manual (0–255, default 128), resonance (0–255, default 230), stereo
separation (0–255, default 128).

### REVERB — 6 types
Ambience, room, hall 1, hall 2, plate, modulation. Controls: type (default
hall 1), time (0–255, default 128), level, pre-delay (0–100, default 20),
low/high cuts, density (0–10, default 10), direct level (0–255, default 255).

### MFX (generic multi-effect)
Type (0–255) + 16 free parameters (0–255) + 2 assignments (target 0–15 with
minimum/maximum range) + external LFO source with gain/offset.

### Modulation matrix (virtual patch bay)
14 inputs × 13 outputs. Inputs: LFO (CV, ring, pitch, filter, amp), OSC-1
cross-mod, OSC-2 sync and ring, OSC-3 external input, gates and outputs of the
3 envelopes (pitch, filter, amp). Outputs: CV, gate, LFO and LFO A/B, outputs
of the 3 envelopes, OSC-1 (and sync), OSC-2, OSC-3 and mix.

## Patches and banks

- **Bank = 64 patches**. Patch name with 64 characters; each patch stores a
  rating (0–3 stars) and a text note (up to 40 characters).
- Bank format: `KoaBankFile` v3, model `PG-JP8`; patch record with 236 bytes.
  User banks inspected were almost empty (most slots carried only placeholder
  characters).
- Factory presets live inside the DLL — the names are not readable without
  running the plugin.
- The interface has a patch manager (detail and list views), bank
  import/export, sending/receiving the 64 patches to/from the SYSTEM-8,
  edit undo/redo and text search with column sorting.

## Timbre families (for Reborn AI)

The instrument is famous for bright, open pads, full-bodied brass, strings and
round basses. Since the 303 engine is mono, each polyphonic timbre becomes a
**line** (lowest note or chord melody) + filter character.

| Family | Recipe in the plugin | On the 303 (Reborn AI) |
|---|---|---|
| Bright pad | 2 oscillators (saw + square), slight fine detuning, high cutoff, low resonance, soft filter envelope, chorus 1/2 | SQUARE, cutoff 70–90%, reso 10%, env mod 20%, decay 80%, no accent, long slides, long delay |
| Brass | 2 saws, medium cutoff, high env mod, short attack, full sustain | SAW, cutoff 50–70%, reso 20%, env mod 50%, decay 60%, accent at the chord entry, short slide, delay |
| Soft strings | 1 oscillator + chorus, slow attack, filter almost open | SAW, cutoff 40–60%, reso 10–20%, env mod 20%, decay 80–90%, chorus |
| Round bass | square + sub-oscillator, HPF cutting sub-lows, medium filter | SQUARE, cutoff 40–60%, reso 15%, env mod 30%, decay 50%, light accent |
| Portamento solo | saw, type-2 portamento, legato, bend x2, slow LFO on VCO | SAW, cutoff 60–80%, slide between notes, accent on entry notes |
| Metallic effect | high cross-mod, sync on, high resonance | SAW, cutoff 80%+, reso 40–60%, high env mod, short decay, strong accent |
| "Aged" sound | CONDITION above center + high CIRCUIT MOD | per-note detuning + per-note cutoff variation (small, random) |

Translation rules (always):
- 2 detuned oscillators → 1 line with slide + external chorus/delay.
- Plugin PWM → vary cutoff or env mod along the phrase.
- Plugin HPF → cut the pad's lows (do not let the filter close too much).
- −12 slope (plugin default) → the 303 filter is already soft; do not force
  high resonance to imitate brightness — open the cutoff.
- CONDITION/CIRCUIT MOD → never tune everything the same: vary detuning and
  cutoff slightly between notes.

## What the plugin has that Reborn does not yet (idea queue)

1. Second oscillator with fine detuning, sync and cross-mod.
2. High-pass before the low-pass + selectable slope (−24/−18/−12).
3. 2–8 voice polyphony with per-voice variation (CIRCUIT MOD).
4. Chorus / delay / reverb as engine effects (today there is only delay in the
   studio).
5. Arpeggiator (UP/DOWN/U&D/RND, 1–4 octaves) + scatter.
6. 64 × 8 voice step sequencer with per-step gate and velocity.
7. CONDITION (global aging) as a timbre parameter.
8. Chord memory (1 key → chord of up to 16 notes).

## Known limits (only confirmed by running it)

- Factory preset names and sound; cutoff mapping in Hz; whether resonance
  self-oscillates; exact sound of CONDITION/CIRCUIT MOD, cross-mod, sync,
  chorus 1 vs 2 and plate/modulation reverb; CPU per voice; content of the
  encrypted sound-engine data blobs (only the plugin decodes them).
