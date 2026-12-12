# plugin-tr-707 — TR-707 (Roland) — skill

> Reference for the TR-707 in Reborn 338: parameters, patches, samples,
> styles, rhythms and MIDI. Written in our own words, from the plugin's
> internal data (parameter database, binary strings, preset bank). No manual
> quotation, no copied code. Plugin files are private and never enter this
> repository. Not affiliated with or endorsed by Roland; consult the official
> Roland manual/plugin. See `skills/roland-manuals/SKILL.md`.
> Project credit: Black Tie (Elton Matic).

## What it is

The TR-707 is a recorded-sample (PCM) drum machine, launched in the 1980s and
recreated as a plugin. In Reborn it does NOT exist today — only 303, 808, 909
and sampler. It is the set's first PCM machine: the sound comes from recorded
waves, not modeled analog circuits. Dry, precise, eighties timbre — the sound
of much pop, house and techno of the era.

## Instruments — 11 tracks, 15 sounds

Four tracks have two sounds (normal + alternate, switchable step by step):

| Track | Sound | Alternate | Individual output |
|---|---|---|---|
| BD | Bass Drum 1 | Bass Drum 2 | Sub 1 |
| SD | Snare Drum 1 | Snare Drum 2 | Sub 2 |
| LT | Low Tom | — | Sub 3 |
| MT | Mid Tom | — | Sub 4 |
| HT | High Tom | — | Sub 5 |
| RS | Rim Shot | Cowbell | Sub 6 |
| HC | Hand Clap | Tambourine | Sub 7 |
| CH | Closed Hihat | — | Sub 8 |
| OH | Open Hihat | — | Sub 9 |
| CC | Crash Cymbal | — | Sub 10 |
| RC | Ride Cymbal | — | Sub 11 |

## Per-instrument parameters

The same on all 11 tracks. Range 0–255 unless stated; default in parentheses.

- **Tune** (128): instrument tuning.
- **Decay** (128): sound duration; left drier, right longer.
- **Level** (255): instrument volume.
- **Gain** 0–161 (81): gain in dB (−40 to +40 dB in 0.5 dB steps).
- **Pan** (128): stereo position; center at 128.
- **Reverb Send** (128): how much of the instrument goes to the kit reverb.
- **Delay Send** (224): how much goes to the kit delay.
- **LFO Switch** (1, on), **LFO Dest** 0–62 (1), **LFO Depth** (128): the kit
  LFO modulates the chosen destination, at that depth.
- **Category Lock** (0): locks the tone category.

Per-family extras:

- **BD — Attack** 0–255 (128): bass drum attack.
- **SD — Snappy** 0–255 (128): snare-wire tension; left looser.
- **Toms — Color** 0–255 (128): tom color.

Per-instrument sample engine (when the instrument uses a recorded wave):

- Coarse Tune 0–48 (24), Rate 0–200 (200), Spread 0–100 (50), Bit Reduce 0–12
  (0), Attack 0–255 (0), Hold Mode 0–2 (1), Hold Time 0–255 (0), Hold Step
  0–255 (1), filter: type 0–1 (0), Cutoff 0–255 (255), Reso 0–255 (0), Attack
  0–255 (0), Decay 0–255 (32), Env 0–255 (0), Velo 0–255 (0).

## Kit parameters

- **Kit Level** 0–127 (107): overall kit volume.
- **PCM CLK**: wave playback clock; changes the pitch of the WHOLE machine at
  once. Center = original clock; counterclockwise lowers, clockwise raises.
- **Total Tune** 0–255 (128): overall kit tuning, saved per kit.
- **Per-instrument Boost** 0–255 (128) and **per-instrument FX** 0–255 (0,
  off), saved per kit.
- **Accent** (AC slider): total accent strength (CC 71).

### Kit reverb

Type 0–6 (default 2), time 0–255 (150), level 0–255 (0), pre-delay 0–100
(20), low cut 0–17 (2), high cut 0–14 (11), density 0–10 (10).

### Kit delay

Type 0–3 (0), tempo sync 0–1 (0), level 0–255 (0), time 0–255 (104),
feedback 0–255 (120), high cut 0–14 (7), high/low damping 0–81 (0) with their
own frequencies, tap time 0–100 (50), echo mode 0–6 (1), echo lows/highs 0–30
(15), S/M/L pan 0–255 (128), tape distortion 0–8 (4), wow-flutter rate/depth
0–255 (128), delay→reverb send 0–255 (0), coarse pitch 201–237 (224), fine
pitch 1–201 (101).

### Master effect (MFX)

Type 0–20 (default 11), with on/off. Available families: compressor, drive,
overdrive, distortion, fuzz, crusher (sample-rate reduction), phaser,
flanger, envelope filter (2 variants), low-pass, high-pass, filter, low
boost, high boost, boost, 3-band isolator, band filter and noise suppressor.
Each type has its own controls (threshold, gain, ratio, attack, release, rate,
depth, resonance, etc.).

### Per-instrument effect

Same set as the MFX, plus dual compressor, thru, saturator, frequency, ring
and spread. Default off.

### Kit LFO

Shape 0–4 (0), rate 0–255 (128), tempo sync 0–1 (1, on).

### Outputs

Main stereo mix + 11 individual outputs (one per instrument group, see the
instrument table). Each instrument chooses its output (0–9).

## Patterns and variations

- **Bank**: 128 patterns + 128 kits; unlimited banks, saved as files.
- **Tempo**: 40.0–300.0 BPM (default 125.0). Each pattern points to a kit
  (reference 1–128, with an on/off switch).
- **Variations A–H**: 8 per pattern. Real-time, immediate switching, without
  waiting for the bar; A–H buttons, Shift for multi-selection, or MIDI note.
- **Scale**: common 0–3 (default 2) + per instrument 0–4 (default 0 =
  inherits the common).
- **Last Step**: per variation AND per instrument (0–15, default 15 = 16
  steps). Instruments with different lengths play in polyrhythm; the marked
  instrument follows the total accent on accented steps.
- **Shuffle**: the global knob (default 128) MULTIPLIES each instrument's
  shuffle (0–255, default 255). Instrument shuffle at 0 = no swing, even with
  the global high. There is also trigger shuffle.
- **Total Accent**: its own 16-step line; an accented step sounds stronger on
  every instrument playing on it. Strength on the AC slider.
- **Weak**: weak beat — the step lights weakly and sounds quieter. Shortcut:
  Shift+click, without enabling the button.
- **Alt**: alternate sound on the step (BD, SD, RS/CB, HC/TB only). Entry is a
  cycle: alternate → normal → off. Half the step lights in color.
- **Flam**: 9 types per pattern. Type 1 = 0 ms; types 2–9 = 20–48 ms in 4 ms
  steps. Combines with Weak. Right-click toggles between flam and sub-step.
- **Sub Step**: divides the step — type 1 duplets, type 2 triplets, type 3
  quadruplets; different type per step; light blue, green and dark blue
  colors. For rolls and repetitions.
- **Scatter**: type 0–9 (0), depth 0–9 (0), 16-step pattern + per-step depth
  0–5 (0). Shuffles/repeats the pattern live.
- **Auto Fill In**: on/off (0), cycle 0–5 (4), selection 0–10 (10), last step
  of fills 1 and 2 (15).
- **Motion**: on/off (0) — per-step parameter automation, 16 values per
  instrument (+ a 16-step trigger track).
- **Master Probability**: 1–201 (default 101) — master step probability.
- **Editing**: copy/paste/clear/swap variation; per instrument
  copy/paste/clear/invert/all on. Mute/solo per instrument (solo takes
  priority).

## Factory patches (bank `1 Preset.bin` — 43 kits + 43 patterns)

7 genres, with BPM in the pattern name:

| Genre | Kits | Patterns (BPM) |
|---|---|---|
| 80s Pop | 1–8 | 1: 120, 2: 125, 3: 100, 4: 113, 5: 118, 6: 117, 7: 115, 8: 117 |
| House | 1–4 | 1: 125, 2: 120, 3: 122, 4: 127 |
| Techno | 1–7 | 1: 123, 2: 122, 3: 120, 4: 130, 5: 128, 6: 127, 7: 122 |
| Reggaeton | 1–4 | 1: 90, 2: 95, 3: 100, 4: 100 |
| Afrobeats | 1–4 | 1: 104, 2: 100, 3: 104, 4: 102 |
| New Wave | 1–8 | 1: 120, 2: 131, 3: 122, 4: 120, 5: 122, 6: 123, 7: 122, 8: 106 |
| Hi-NRG | 1–8 | 1: 128, 2: 138, 3: 125, 4: 130, 5: 130, 6: 126, 7: 130, 8: 135 |

The bank's other 85 kit and pattern slots come empty.

## Samples

- The sound is PCM: recorded waves loaded from external files in the
  installation (there are no waves inside the plugin binary). Each tone has
  its own address, size, start, end, sample rate, channel and gain; 53 tone
  categories.
- The playback clock (PCM CLK) changes everything's pitch at once — it is the
  707's "detune the whole machine".

## MIDI

### Notes

| Note | Function | Note | Function |
|---|---|---|---|
| 24–31 | Variation A–H | 41, 43 | Low Tom |
| 32 | Start sequencer | 42, 44 | Closed Hihat |
| 33 | Stop sequencer | 45, 47 | Mid Tom |
| 35 | Bass Drum 1 | 46 | Open Hihat |
| 36 | Bass Drum 2 | 48, 50 | High Tom |
| 37 | Rim Shot | 49 | Crash Cymbal |
| 38 | Snare Drum 1 | 51 | Ride Cymbal |
| 39 | Hand Clap | 54 | Tambourine |
| 40 | Snare Drum 2 | 56 | Cowbell |

Default pattern channel 10; kit channel 1. Variation switching by note is
immediate and locks the variation buttons until playback stops.

### CCs (factory default)

| CC | Parameter | CC | Parameter |
|---|---|---|---|
| 7 | Volume | 58–60 | HC/TB tune, decay, level |
| 9 | Shuffle | 62 | HH closed decay |
| 19 | PCM CLK | 71 | Accent |
| 20–24 | BD tune, attack, decay, level | 80–82 | HH tune, open decay, level |
| 25–29 | SD tune, snappy, decay, level | 83–85 | Crash tune, decay, level |
| 46–48 | LT tune, decay, level | 86–88 | Ride tune, decay, level |
| 49–51 | MT tune, decay, level | 96–97 | BD FX, SD FX |
| 52–54 | HT tune, decay, level | 102–104 | LT, MT, HT FX |
| 55–57 | RS/CB tune, decay, level | 105–106 | RS/CB, HC/TB FX |
| | | 108–110 | HH, crash, ride FX |

MIDI Learn: right-click the control → learn CC; one CC per control, the most
recent wins. The map can be reset or cleared.

### Integration

- Drag a pattern to the DAW as MIDI or as audio.
- Send/receive patterns and kits to/from the TR-8S over MIDI.
- Position Lock to DAW: on, the pattern follows the DAW transport; off, sounds
  are triggered by the DAW track.

## What remains to confirm by running it

- List names: 21 MFX types, 7 reverb, 4 delay, 6 echo modes, 5 LFO shapes, 53
  categories, 12 slider colors.
- Real curves and extremes: PCM CLK in semitones, tune/decay in Hz/ms, flam in
  ms.
- Scatter, auto fill-in, probability and motion behavior.
- Whether the parameter database's alternative synthesis engines are reachable
  on the 707 or only remains of the platform shared with the TR-8S.
- Where the wave files live and each one's rate/duration.

## Reference material

Plugin binaries, wave files, manuals and extracted parameter databases are
commercial/private and are not included in this repository. This skill records
only the factual parameter data above.
