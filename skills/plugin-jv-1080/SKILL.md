# plugin-jv-1080 — JV-1080 (Roland Cloud VST3)

> Reference notes on a Roland plugin, in our own words, from factual
> parameter data. Not affiliated with or endorsed by Roland; consult the
> official Roland manual/plugin. See `skills/roland-manuals/SKILL.md`.
> Project credit: Black Tie (Elton Matic).

Internal reference skill for the JV-1080 polyphonic synthesizer, gathered from
the plugin's internal data (parameter map, name tables and preset banks) and
its interface. All in our own words; nothing here is a manual quotation or
copied code. Source files are commercial and private — never commit them to
this repository.

## 1. What it is, in one sentence

A sample-based polyphonic synthesizer: each playable sound (patch) combines up
to 4 tones; each tone plays 1 or 2 PCM waves, passes through its own filter
and amplifier with envelopes, and adds effects. A second mode (rhythm set)
maps a different percussion sound to each key. Maximum polyphony: 128 voices,
counted as patches × tones × waves — a 4-tone stereo patch uses 8 voices per
note. Beyond 128, the lowest-priority note is cut first (priority is a patch
setting).

## 2. Sound architecture

### 2.1 Patch = up to 4 tones

- The patch is the playable unit. Each tone switches on/off by itself.
- Tones can cover different key and velocity ranges, with smooth transitions
  at the edges (key fade and velocity fade).
- Two tones can be combined in 10 ways (structures): in parallel with separate
  filters, in series (one tone feeds the other's filter), or with a booster
  that distorts the signal between them. The booster has its own level and
  exists only in some structures.
- Patch tuning: coarse (±4 octaves in semitones), fine (±50 cents), octave,
  stretch tuning (4 levels) and "analog feel" (slight random detuning between
  voices, 0–127).
- Mono/poly mode, legato (with or without retrigger), portamento (2 modes, 2
  start types, time 0–127), bend up and down (0–48 semitones each), voice
  priority.
- Four whole-patch offset adjustments: cutoff, resonance, attack and release
  (each shifts the tones' values, center at 64).

### 2.2 Tone = wave + filter + amplifier + 2 LFOs

Each tone has 142 parameters. The chain is:

**WG (wave generator)**
- Chooses the PCM wave (1–1083, stereo in L/R pairs) and input gain
  (−6/0/+6/+12 dB).
- Own tuning (coarse, fine, random 0–30), pitch key follow (−200% to +200%,
  center 64) and pan key follow, random and alternate pan.
- Tone start delay (0–149, or tempo-synced) and 4 delay modes.
- FXM (frequency cross modulation): on/off, 4 colors, depth 0–16 — uses one
  wave to modulate the other's frequency, metallic sound.
- Own pitch envelope: depth (−12 to +12 semitones), 4 times (T1–T4) and 5
  levels (L0–L4), with velocity and per-key time sensitivity.

**TVF (time-variant filter)**
- 7 filter types (including low-pass, band-pass, high-pass and peaking).
- Cutoff 0–127 (default 127, open), resonance 0–127, cutoff key follow, 8
  velocity curves, velocity sensitivity.
- Filter envelope: depth, 4 times, 5 levels, velocity and per-key time
  sensitivity.
- Bias: shifts cutoff according to the key (position and direction).

**TVA (time-variant amplifier)**
- Tone level 0–127, pan, 8 velocity curves, sensitivity 0–127.
- Volume envelope: 4 times, 3 sustain levels (L1–L3); fast default attack (T1
  0, T2/T3 10, release 10).
- Per-tone sends to dry, chorus and reverb, separate for when the
  multi-effect is on or off; assignable output (14 destinations).

**LFO 1 and LFO 2 (identical)**
- 13 waveforms (including sine, triangle, saw, square, random and step), rate
  0–149 (or tempo-synced), delay, fade-in (4 modes), key-triggered or free,
  rate detuning.
- Separate depth for pitch, filter, volume and pan (center 64).
- Step LFO: 16 steps with a level each (28–100), in 2 types.

### 2.3 Control matrix (MIDI modulation)

- 4 matrices in the patch, each with 1 source and 4 destinations with
  sensitivity.
- Sources: pitch wheel, aftertouch, pedals, CCs (109 listed sources).
- Destinations: 34 targets (pitch, cutoff, resonance, envelope levels, pan,
  effect sends, LFO rate etc.).
- 4 system control sources, independent of the patch.
- Each tone also has per-control on/off switches (4 controls × 4 tones).

## 3. Wave library: 1,083 PCM waves

Exact count from the plugin's name table. Families (approximate):

- Piano and keys: layered stereo grand piano (soft/loud × 3 takes × L/R),
  electric pianos (several period brands), harpsichord, clavinet, celesta,
  music box, organs (jazz, rock, church, slow/fast rotary).
- Strings and orchestra: violins, violas, cellos, double bass, sections,
  pizzicato, orchestral brass, harp.
- Winds and brass: trumpet, trombone, sax (alto/tenor/soprano), flute, oboe,
  clarinet, bassoon, horn, harmonica, accordion.
- Bass and guitar: electric/acoustic/synth bass, nylon/steel acoustic guitar,
  clean/distorted guitar, with picking and harmonics.
- Voice and pads: choirs, loose voices, bright and soft pads.
- Synthesis: saws, squares, pulses, digital waves, sweeps, noise, "wave
  table" and effect waves.
- Drums and percussion: bass drums (acoustic, 808, hybrid, with reverb),
  snares (natural, 808, roll), open/closed hi-hat, toms, cymbals (crash,
  ride, china), congas, bongos, timbales, agogô, cabasa, maracas, cuíca,
  claves, triangle, tambourine, claps, metronome, machine clicks (R8) — dozens
  of tom and hi-hat variants.
- Effect and ambience: spectrum, wind chimes, rain, processed voices.

Each stereo wave uses 2 polyphony voices; mono waves, 1.

## 4. Rhythm set (drum kit): 64 keys

- Each key (note 35–98) is an instrument with its own 12-letter name.
- Each key has 4 wave generators (each with L/R wave, gain, FXM, tuning, pan,
  level and its own velocity range) — in other words, a drum sound can stack
  up to 4 velocity-switched samples.
- No LFO on the keys; with their own pitch, filter and volume envelopes,
  one-shot mode and relative level.
- Mute group (0–31): open hi-hat cuts the closed one, etc.
- 149 parameters per key; level, tuning, pan and sends as in the tone.
- Factory bank key map (64 names): bass drum with reverb, hybrid bass drum,
  side stick, natural snare, 808 claps, snare roll, toms with reverb,
  closed/open hi-hat, crash, ride, china, ride bell, tambourine, cowbell,
  congas, timbales, agogô, cabasa, maracas, whistles, güiro, claves, blocks,
  cuíca, triangle, spectrum, wind chimes, metronome 1/2, R8 click.

## 5. Effects — 3 blocks per patch

### 5.1 Multi-effect (MFX): 79 types

Type 0 is direct pass-through. Families:

- EQ and filter: Equalizer, Spectrum, Isolator, Low Boost, Super Filter, Step
  Filter.
- Dynamics: Compressor, Limiter, Gate.
- Modulation: Phaser (4 types), Chorus (8 types, including 3D and 2-band),
  Flanger (5 types), Tremolo, Auto Pan, Step Pan, Rotary (2 types), Slicer,
  Ring Modulator (2 types), Auto Wah, Humanizer, Enhancer, Speaker Simulator.
- Distortion: Overdrive, Distortion, VS Overdrive, VS Distortion, Guitar Amp
  Simulator.
- Delay: Delay, Long Delay, Serial Delay, Modulation Delay, 3/4-tap, Multi
  Tap, Reverse, Shuffle, 3D, Time Ctrl (2), Tape Echo.
- Lo-fi: Noise, Compress, Radio, Telephone, Phonograph.
- Pitch: Pitch Shifter, 2-voice, Step Pitch Shifter.
- Reverb inside the MFX: Reverb, Gated Reverb.
- Series combinations (12): Overdrive/Distortion/Enhancer → Chorus, Flanger
  or Delay; Chorus → Delay; Flanger → Delay; Chorus → Flanger; plus
  Sympathetic Resonance.
- Each type has 4–34 parameters of its own; the patch stores 32 generic
  parameter slots + 4 external controls with sensitivity.
- MFX sends to chorus and reverb, and assignable output.

### 5.2 Dedicated chorus: 3 modes

Chorus (9 params), Delay (14 params) and GM2 Chorus (7 params). Level 0–127,
assignable output and output selector.

### 5.3 Dedicated reverb: 5 modes

Reverb (4 params), SRV Room, SRV Hall and SRV Plate (10 params each) and GM2
Reverb (5 params). Level 0–127.

## 6. System and memories

- Master tuning (24–2024, center 1024 = 440 Hz), key transposition, master
  level 0–127, per-note scale tuning (12 notes, temperaments including just
  and Arabic), performance/patch/rhythm MIDI channels, receive program change
  and bank select.
- Memory: 128 memories per bank; 5 banks in the plugin — PR-A to PR-D with
  factory presets (512 in total) and PR-E empty (user bank).
- Patch name with 12 characters; category in 38 classes (piano, EP, keyboards,
  bell, organ, guitar, bass, strings, brass, sax, lead, pads, voice, ethnic,
  percussion, drums, combination etc.).
- Factory bank by theme: PR-A opens with pianos; PR-B opens with distorted
  guitars; PR-C opens with brass and winds; PR-D opens with electric pianos
  and closes with ambiences.
- `Initial.bin` is the initial bank (same format as the PR-x banks).

## 7. What to bring to Reborn and Reborn AI

### 7.1 Reborn AI: JV timbres → 303 parameters

Reborn AI generates timbre only with what the 303 has: wave (saw/square),
cutoff, resonance, envelope modulation, decay, accent and slide. The JV serves
as a reference vocabulary — map the family, do not copy:

- JV synth bass (round bass, sub): saw, cutoff 30–50%, low resonance, medium
  env mod, medium decay. It is the 303's closest relative.
- Soft lead / flute / voice: square, cutoff 40–60%, low resonance, low env
  mod, long decay, little accent.
- Hard lead / techno / distorted: saw, high cutoff, high resonance, high env
  mod, short decay, accent on almost everything + distortion (the JV uses
  booster and overdrive for the same end).
- Bright pad / strings: out of the 303's reach (needs 4 detuned tones +
  chorus + reverb); in the AI, approximate with long decay, medium cutoff and
  low resonance — and flag that it is an approximation.
- Piano/EP/acoustic brass: out of reach (they are PCM samples, not synthesis);
  the AI must not promise those timbres on the 303.
- Reference effect: chorus + short delay + room reverb is the "glue" of
  almost every JV patch; on the 303, the practical equivalent is decay +
  accent + an external delay.

### 7.2 Architecture applicable to our engine

- Stacking tones with key/velocity ranges and edge fades is the cheapest
  mechanism to enrich timbre without new waves.
- FXM (cross modulation between two waves) and booster (distortion between
  tones) are two ways to "dirty" the sound that our engine does not have yet;
  the booster is the simplest to prototype (gain + fold).
- Control matrix (source → up to 4 destinations with sensitivity) is the model
  to follow when Reborn gains CC modulation.
- A 79-type MFX is a catalog reference, not an implementation one: the types
  worth doing first are compressor, tempo delay, chorus and room reverb — the
  same ones the JV treats as separate, reusable blocks.
- Per-key rhythm kit (4 velocity-switched waves per key + mute group) is the
  right model for our sampler/drum kit.

### 7.3 What cannot be brought over

- The 1,083 PCM waves are recorded samples; they do not exist in our system
  and cannot be extracted from the plugin (they stay inside the .vst3 / banks,
  with no access). Only the names and organization are ours.
- 128-voice polyphony and 4 tones per patch do not fit the 303's current model
  (monophonic per instance); they serve as a reference for a future
  instrument, not for the 303.

## 8. What can only be confirmed by running it

- How the 512 presets and waves sound (real timbre, not just names).
- Latency, CPU use and real-time MFX behavior.
- Whether the PR-A..E banks load as on the hardware (order, categories).
- UI details the XML does not store (exact rendered colors, zoom and virtual
  keyboard behavior).
