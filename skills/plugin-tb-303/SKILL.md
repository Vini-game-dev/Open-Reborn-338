# plugin-tb-303 — Roland TB-303 Software Bass Line

> Reference notes on a Roland plugin, written in our own words from factual
> parameter data. Not affiliated with or endorsed by Roland; consult the
> official Roland manual/plugin for authoritative information. See also
> `skills/roland-manuals/SKILL.md`. Project credit: Black Tie (Elton Matic).

Reference skill for the Roland plugin (virtual-analog bass with a step
sequencer), gathered by internal inspection of the binary, the interface
file and the factory bank — written in our own words, without transcribing
the manual or copying plugin code. Plugin files are commercial and private:
never commit them to this repository.

## 1. The instrument in one sentence

A monophonic one-oscillator bass with a resonant low-pass filter and
envelope, played by a 16-step sequencer with 8 variations per pattern, plus
an effects block (saturation + delay) and a random pattern generator with
scale settings.

## 2. Memory architecture

- **Pattern**: 16 steps; each step stores note, velocity, gate (plays or
  not) and slide (tied). 8 variations per pattern. Adjustable length (LAST
  STEP, 1–16).
- **Patch**: all sound and effect settings. The pattern plays with the
  selected patch.
- **Bank**: 64 patterns + 64 patches. Unlimited banks; a whole bank is
  exportable as a file. Names up to 16 characters.
- No samples: the sound is pure synthesis (oscillator + filter + envelope +
  effects).

## 3. Sound parameters

Internal scale mostly 0–255; center 128. Default = empty initial patch.

| Parameter | Range | Default | What it does |
|---|---|---|---|
| Waveform | saw / square | saw | timbre base |
| Tuning (TUNING) | 0–255 | 128 | oscillator base pitch |
| Filter cutoff | 0–255 | 255 | brightness; fully open at start |
| Resonance | 0–255 | 0 | filter character, peak at the cutoff frequency |
| Envelope modulation | 0–255 | 0 | how much the envelope moves the filter |
| Filter decay | 0–255 | 0 | filter envelope fall time |
| Accent | 0–255 | 128 | strength of marked steps' accent |
| Volume | 0–255 | 128 | output level |
| Master tuning (MASTER TUNE) | 430.0–450.0 Hz, 0.1 step | 440.0 Hz | tuning reference |
| VCF TRIM | 0–255 | 128 | shifts the cutoff knob's whole range |
| CONDITION | 0–255 | 128 | simulated aging: slightly detunes octaves, alters the filter and low cut |
| TRANSPOSE | 0–11 | 0 | transposes the pattern in semitones |
| OCTAVE SHIFT | −2 to +3 | 0 | shifts octaves during playback |
| Tempo | 40.0–300.0 BPM, 0.1 step | 128.0 BPM | sequencer tempo |

Bend and modulation parameters (no on-screen knob, via MIDI): bend range
0–23 (default 11), bend sensitivity on the oscillator 0–255 (default 255)
and on the filter (default 0), mod sensitivity on the oscillator (default 0)
and on the filter (default 128).

## 4. Effects

**Saturation (DRIVE)** — type 0–5: overdrive, distortion, metal, fuzz, drive,
compressor. Tone 0–255 (default 128), depth 0–255 (default 0 = off).

**Delay (DELAY)** — type 0–5: simple delay, panning delay, chorus 1, chorus
2, flanger, delay + chorus. Time 0–255 (default 128), level 0–255 (default
0 = off).

**TEMPO SYNC (default on):** when on, delay time locks to the tempo and the
knob chooses among 16 rhythmic values: 1/32, 1/16 triplet, dotted 1/32,
1/16, 1/8 triplet, dotted 1/16, 1/8, 1/4 triplet, dotted 1/8, 1/4, 1/2
triplet, dotted 1/4, 1/2, 1/1 triplet, dotted 1/2, 1/1. When off, time is
free.

Internal delay details (no on-screen control): feedback 0–255 (default 120),
high cut 0–14 (default 7), direct level 0–255 (default 255), tap time 0–100
(default 50), low/high damping and their frequencies.

The plugin's data model still carries reverb, chorus, flanger, multi-effect
and chord-memory blocks inherited from other instruments in the same family —
they have no on-screen control on this 303 and were not confirmed to produce
sound here.

## 5. Sequencer

- **SCALE** (each step's duration): 1/8 triplet, 1/16 triplet, 1/16, 1/32.
  Default 1/16.
- **SHUFFLE**: 0–255, default 128 (center = straight). Delays even steps.
- **PLAY MODE**: forward, backward, ping-pong, inverted, random. Default
  forward.
- **Variations 1–8**: on-screen buttons, multi-select with Shift; the playing
  variation's button blinks. Also switchable by MIDI note (see §7).
- **Step editing**: toggle each step's sound, mark accent and slide per step,
  drag the bass line to change pitch, octave per step, rotate the pattern
  (ROTATE, ±1 step), transpose (±1 semitone), set the last step. Copy /
  paste / delete / swap variations.
- **Position lock with the DAW**: on (default), the pattern follows the DAW's
  play/stop; off, the pattern only plays when triggered (useful for playing
  the sound from the DAW's MIDI track).
- **Drag to the DAW**: drag the variation onto the track as MIDI (default) or
  as rendered audio.

## 6. RANDOMIZE (pattern generator)

Two buttons, with right-click undo:

- **GENERATE**: creates a new pattern in the variation being edited, per 4
  rates (0–100): note 50, gate 75, accent 50, slide 50. Each rate has its
  own on/off.
- **MODIFY**: touches only accent, slide and octave of steps that already
  have gate on — the original pattern's rhythm and tonality are kept.
- **PITCH**: 0 = root only; 100 = only the notes chosen in the scale; 1–99 =
  a mix of the two.
- **SCALE SETTING**: defines the root (factory E1), the low limit (E1) and
  the high limit (B2) and which note classes enter the draw. Factory
  default: classes D, E, F, G and B (internal mask 2228). The open pattern's
  notes can be copied into the scale by right-clicking the keyboard.

## 7. MIDI

**Controls (CC):** 1 filter bend down, 11 master level, 12 envelope
modulation, 16 accent, 17 saturation depth, 18 delay time, 19 delay level,
64 sustain pedal, 71 resonance, 74 filter cutoff, 75 decay, 104 tuning.
TB-3 controller variant: no 18/19, and decay moves to CC 13. Any knob accepts
MIDI Learn (right-click → learn; one CC per control).

**Notes with the internal keyboard off** (white keys = variations 1–8, black
keys = transport and randomize): the plugin manual indicates the range from
C2 (variations 36–48; RUN 49, STOP 51, GENERATE 54, MODIFY 56, UNDO 58), but
another internal Roland source indicates the same sequence two octaves higher
(60–72; 73, 75, 78, 80, 82). **The design is certain; the base octave can
only be confirmed by running the plugin** — do not assume either without
testing.

With the internal keyboard on, notes play the sound engine (with accent from
high velocity and slide per step).

## 8. Factory patches and patterns

Factory bank (`1 Preset.bin`): 47 named patches + 17 empty; 32 named patterns
+ 32 empty.

**Patches (47):** 90's AcidDistSqr, Acid Clean Saw, Comp Square, OverDrive
Saw, Delay Sawz, LongDcy Cho Saw, OD+Dly Square, Acid WideOD Saw, Simple Saw,
Simple Square, Comp Saw, Dist+Dly Saw, Chorus Square, PanDly Saw, Comp Cho
Saw, OD+Dly Saw, Acid Clean Sqr, Acid ClnCho Saw, Acid ClnCho Sqr, LongDcy
Cho Sqr, Delay Squarz, Bossa303, OD+PanDly Saw, OD+PanDly Sqr, MetalAtk
Square, OverDrive Square, Acid Dist Saw, Acid Dist Square, Acid PanDly Saw,
Acid PanDly Sqr, Acid WideOD Sqr, Wanderer, FullDriveCho Sqr, Split303, 90's
AcidDistSaw, Mini 303 DistSaw, Mini 303 DistSqr, Drive Saw, Drive Square,
Tailspin 303, Acid Metal Saw, Acid Metal Sqr, Metal+Cho Sqr, Fuzz Saw, Fuzz
Square, Bathroom 303 Sqr, OD+Flangr Saw, Flyby303.

The names tell the recipe: "Acid" = high resonance with accent;
"OD/Dist/Fuzz/Metal" = saturation type; "Dly/PanDly/Cho/Flangr" = delay type;
"Saw/Sqr" = waveform; "LongDcy" = long decay; "Clean/Simple" = no effect.

**Patterns (32):** Preset 001–017, Preset TB-3 A–H, Preset TB-03 A–G.

The exact values of each factory patch were not extracted from the bank file
(the records' internal layout was not decoded) — only the names.

## 9. For Reborn — what to adopt and what to correct

1. **RANDOMIZE with SCALE SETTING is the model to copy**: 4 rates + root +
   low/high range + note mask; GENERATE creates, MODIFY preserves rhythm and
   pitch. Our engine has none of this.
2. **PLAY MODE** (forward/backward/ping-pong/inverted/random) and **SCALE**
   (1/8T, 1/16T, 1/16, 1/32) per pattern do not exist in our sequencer.
3. **CONDITION, DRIVE (6 types) and DELAY with TEMPO SYNC** (16 rhythmic
   values) are the "extras" block missing from our 303.
4. **Variation + transport note map** (variations, RUN/STOP,
   GENERATE/MODIFY/UNDO by note) is the behavior to mirror in keyboard-off
   mode — resolve the base octave before implementing.
5. **Scales and defaults diverge from ReBirth**: plugin 0–255 (cutoff default
   255, resonance 0, decay 0, accent 128, tempo 128 BPM); our engine 0–127
   (cutoff 20, resonance 90, decay 100, accent 64, tempo 120 BPM). When
   importing plugin patches, convert the scale and do not copy the defaults.
6. Do not confuse the plugin's CCs (§7) with the original ReBirth map (CCs
   23–36 on our 303s) — they are two different maps.
