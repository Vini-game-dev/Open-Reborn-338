# Roland Manuals — hardware + Roland Cloud plugins — Reborn 338

> Reference notes documenting Roland hardware and Roland Cloud plugins as
> factual sources for this project. Roland, TR-808, TR-909, TR-707, TB-303,
> RE-201, JV-1080 and JUPITER-8 are trademarks of their respective owner.
> This project is not affiliated with or endorsed by Roland. Manual text is
> not reproduced here beyond short factual parameter data; consult the
> official Roland manuals and plugins for authoritative information.
> Project credit: Black Tie (Elton Matic).

Living reference for correcting the Reborn engine and machines from the
original Roland manuals (TR-909/TR-808/TB-303 hardware and Roland Cloud
plugins). Compare each function against the repository code and apply the
prioritized corrections.

## 0. Framing

- **ReBirth is a DEPRECATED application** (Propellerhead RB-338, 1997) — a
  dead historical reference, not a living product to copy. **Open-Reborn-338
  is its open-source continuation.**
- **The manuals are the living reference** (Roland hardware + Roland Cloud
  plugins): **cite and reference, do NOT reproduce** the manuals. The
  original program (`Rebirth.exe`/`ReBirth.dll`) never enters git
  (copyright); what is known about the engine lives in `docs/`.
- **The `.RBS`→MIDI conversion is the migration away from the deprecated
  app**: songs leave `.rbs` and live on as per-instrument MIDI in a DAW,
  played by separate VSTs. The `.rbs` **records live performance** (TRAK
  tracks with timestamps — see §6), not only static patterns.

## When to use

- To correct a machine's behavior (303, 808, 909, sampler) against the
  documented original — read the machine's table before touching the engine
  (`crates/orb-engine/src/`).
- To compare a Roland Cloud plugin parameter or function against our code —
  see §5 and the reference-material notes (§7).
- To convert `.rbs` to MIDI — see §6.

## 1. Sources

Sources were converted to Markdown before reading. The converted files are
private research notes and are not included in this repository; the table
below records which published sources each finding rests on.

| Source | Notes |
|---|---|
| TR-909 Owner's Manual (Roland, 1983) | hardware behavior |
| TR-909 Service Notes 1st ed. (1984-06-15) | circuit values |
| TR-909 circuit analysis (Gazillion, 2026-09-20) | third-party analysis |
| TR-909 per-voice table (Tapechild) | third-party table |
| TB-303 accent sweep (Robin Whittle, 1999) | accent circuit |
| TB-303 Software Bass Line — plugin manual | Roland Cloud plugin |
| TR-808 hardware — Service Notes 1st ed. (1981) + Owner's Manual (1980, via Simonklee transcription) + Gazillion + Werner (BD/cymbal) + Tonalux + Tapechild | hardware behavior and circuits |
| TB-303 hardware — Owner's Manual (1981) + Service Notes 1st ed. (1982) + Whittle (accent/slide) + Stinchcombe (diode ladder) + Tools on Tap + Rephlex + Apparat | hardware behavior and circuits |
| TR-808 Software — plugin manual (2018) | Roland Cloud plugin |
| TR-909 Software — plugin manual (2018) | Roland Cloud plugin |

## 2. TR-909 — canonical table (hardware)

| Voice | Source | Controls | Per-voice accent | Flam |
|---|---|---|---|---|
| Bass Drum | analog | Level, Tune, Attack, Decay | yes | yes |
| Snare Drum | analog | Level, Tune, Tone, Snappy | yes | yes |
| Low/Mid/Hi Tom | analog | Level, Tune, Decay (each) | yes | yes |
| Rim Shot | analog | Level | Total only | no |
| Hand Clap | analog | Level | Total only | no |
| Closed Hi-Hat | 6-bit sample | Level (shared), CH Decay | yes | no |
| Open Hi-Hat | 6-bit sample | Level (shared), OH Decay | Total only | no |
| Crash | 6-bit sample | Level, Tune | Total only | no |
| Ride | 6-bit sample | Level, Tune | Total only | no |

- **Retrigger = restart:** TRIG is a 5 V/2 ms pulse that resets counters
  (digital voices) and discharges VCO-1, locking phase (analog voices) —
  the sound restarts from zero.
- **Accent — two kinds:** Total (per step, all voices, with intensity knob)
  + per voice (BD, SD, LT, MT, HT, CH only). Accent **lengthens decay**
  together with gain (it sends voltage to the envelopes) — it is not just
  volume. A step has 3 states: off / weak / strong (accent).
- **Flam:** only on the 5 voices (BD/SD/toms), 8 intervals, **absolute**
  time (does not scale with BPM), checked on the unshuffled tick. First hit
  on the step, second after it.
- **CH→OH choke — a single voice:** they share the same ROM and counters;
  any TRIG restarts the voice — CH cuts OH. Shared Level, separate decays.
- **Kick TUNE:** decay time of a descending pitch sweep (~30–120 ms), not
  base pitch. ATTACK = click level. On sampled voices, TUNE = ROM playback
  rate (pitch + duration together).
- **Pattern/song:** pattern change only at the start of the next bar
  (Manual p. 14); Track Play chains patterns (up to 896 bars/bank).
- **Original MIDI:** map 35–51 (BD 35/36, RS 37, SD 38/40, CP 39, LT
  41/43, CH 42/44, MT 45/47, OH 46, HT 48/50, CC 49, RC 51; rest ignored;
  duplicates = black/white key). Receive: Note On = trigger (velocity does
  NOT become volume or accent; Note Off and velocity 0 ignored). Transmit:
  velocity 64 (normal) / 96 (accented) — only 2 velocities. On power-up:
  receive Omni, transmit channel 11.
- **The manual does NOT give:** a numeric decay/accent table in dB, nor the
  8 flam intervals in ms — those are implementation decisions (measure on a
  real 909 or a reference emulation).

**In our code:** the 909 engine is in `crates/orb-engine/src/tr909.rs`
(KV_LT 1.2 / KV_MT 1.1 / KV_HT 1.4 / C_CP 2.3; DT table in
`tables::tr909_decay`, `dt()`; `simple()`/`pitched()`; `live_note_on`).
CH→OH choke exists in the 909 (OH multiplier 0.996 when CH plays). The
sampler uses the 909 step engine — see §4.

## 3. TB-303 — the filter is NOT the hardware's; the accent has no memory

Framing: the engine is a bit-exact clone of **ReBirth 2.01**, not of the
hardware — each divergence below is a maintainer decision (keep = fidelity
to ReBirth; fix = fidelity to the 303), never an automatic correction. The
two structural ones are **locked by the corpus**.

**VCF — the biggest divergence:** hardware = 4-pole diode ladder (no buffers
between stages; poles spread ~25:1; H(s) =
1/(s⁴+6.727s³+14.142s²+9.514s+1); top capacitor half the others, C18
0.18 µF vs 0.33 µF; ~150 Hz high-pass in the feedback; oscillation threshold
k = 17, knob stops at 17) — **a factory 303 never self-oscillates**; ~14 dB
falls in the first octave above cutoff (the "18 dB" figure is an
approximation); a resonant peak at ~8 Hz reinforces the lows. Engine =
**2-pole** resonant low-pass + 1-pole pre-filter + DC blocker, FILT table
8×1024×4 (`tb303.rs`, `tb303_filter()`), no HP in the feedback, no 8 Hz
peak, no k = 17 ceiling. Honest path to a "hardware mode": a
Stinchcombe/Open303 model, not a Moog ladder.

**Accent — two envelopes + sweep with memory:** VEG (volume, long fixed
decay) and MEG (filter, 200 ms–2 s via Decay; **~200 ms fixed** on accent).
On an accented note the MEG sums into the VCA (47 kΩ + 0.033 µF network) and
into the filter via the **Accent Sweep Circuit** (diode + 47 kΩ + 100 kΩ pot
+ **1 µF** capacitor; charge ~147 ms, discharge ~100 ms; the pot is the
second section of the Resonance pot). Smooth curve ("Wow"), and **repeated
accents climb higher** (the capacitor does not discharge between them).
Engine: accent uses a short fixed decay (`ACC_DECAY` 0.99969) and sums into
gain and cutoff — the structure exists, but `acc_env` is a per-block
one-pole **with no memory between notes: it does not stack**. Env Mod never
reaches zero (`em = envmod*0.00299 + 0.08`) — matching the hardware. **Only
one envelope in the engine:** there is no VEG and no MEG contribution to the
VCA — note endings, especially accented ones, die earlier than on hardware.
(Caveat: hardware VEG sources disagree, ~3–4 s per Whittle vs 1230 ms per
Open303 — do not choose without measuring.)

**VCO:** thyristor sawtooth (S-curve, even harmonics) and a waveshaper-derived
square — note-dependent duty **~71% (65 Hz) → ~45% (660 Hz)**. Engine: linear
saw, square with fixed threshold (`SQ_THRESH` 0.0457 → fixed duty ≈ 47.7%).
TUNE: hardware ±500 cents (published) / ±700 cents (service); engine ±12
semitones.

**Slide:** gate high 3.5/6 pulses (**58.3%** duty); the slide on step N acts
on step N+1 (no retrigger, no anticipation); exponential glide τ ≈ 12 ms
(~60 ms to settle). Engine: semantics confirmed (flag on the previous step),
but gate **50%** (`gate_off = v + 24` of 48 ticks) and glide τ ≈ 17 ms
(1/12 of the remainder per block).

**Pattern/song:** hardware 64 patterns, 7 tracks × 64 bars, D.C. at track
end, transpose per pattern; track change = latch at **track end**. Engine:
32 patterns (.rbs format), pattern latch at the bar turn (909 behavior —
the 303 manual does not document a latch in PATTERN PLAY). Our note mode:
velocity ≥ 100 = accent (Sequentix uses 101 — cosmetic), a new note while
another is held = legato/slide.

**The manual does NOT give:** cutoff/resonance/env mod in Hz; slide in ms
(~60 ms comes from Devil Fish); accent in dB (only the circuit and RC
constants); a decay table in ms. **Caveats:** 303 Service Notes were read as
text; TUNING ±500 vs ±700 cents between the Roland documents.

## 4. TR-808 + 3-M4T1C sampler — restart and choke correct; two-voice BD is ReBirth

Fully analog, zero samples: the common block is the **bridged-T** network (a
filter that rings on a pulse and dies on its own). 11 voices + accent, tempo
40–300 BPM, 32 patterns, 12 tracks × 64 bars. **No MIDI** (DIN sync); no
shuffle and no flam in hardware (those are ReBirth/plugin additions).

**How each sound is generated:** BD = bridged-T with feedback + a frequency
jump at the attack (~4–6 ms, doubling frequency for half a cycle) and a slow
fall ("sigh"); ~56 Hz, decay 300–800 ms; TONE removes the click. SD = two
bridged-T + white noise (rejected 2SC828-R transistor); LEVEL/TONE/SNAPPY,
no DECAY/TUNE. Toms = same circuit as BD, higher (LT mixes pink noise);
LEVEL/TUNING, no decay. RS/CL = bridged-T + "swing" VCA; CP/MA = white
noise, sawtooth envelope (two offset claps), accent enters the VCA; CB = two
square oscillators 540 + 800 Hz; CY/OH/CH = six squares 205–800 Hz + two
band-passes ~3440/~7100 Hz — decays CY 350–1200 ms, OH 90–600 ms, CH 50 ms
fixed.

**Accent — one line per step** (AC, the same for all voices; there is NO
per-voice accent on the 808 — unlike the 909): COMMON TRIG amplitude 4 V
without accent, 4–14 V with accent (7–14 V on CB/CY/OH/CH); spec 0–10 dB
(×1–×3.16). Engine (`tr808.rs`, `set_accent`):
`accent = (AC * knob) * 0.03125 + 1.0`, knob 127 → **×4.97** (~+13.9 dB) —
**above the hardware ceiling**; semantics right, range to decide (clamp at
×3.16 or recalibrate).

**Per-voice controls (hardware — the engine reproduces them exactly):** BD
LEVEL/TONE/DECAY; SD LEVEL/TONE/SNAPPY; toms LEVEL/TUNING (+ switch →
conga); RS/CP/CB/CH LEVEL only (+ RS/CP switch); CY LEVEL/TONE/DECAY; OH
LEVEL/DECAY; CH LEVEL only. The 29 controllers in `tr808.rs` cover the table
— **nothing missing, nothing extra** (the plugin adds per-voice
TUNE/DECAY/COMP and SHUFFLE — copying that would diverge from the 808).

**Retrigger = re-excite (does not stack):** `Voice::trigger` zeroes `pos` —
restart, one voice per lane, correct and tested. **Exception — BD in two
voices:** the engine alternates BD A/B with a 0.99 fade (`BD_FADE`) —
faithful to ReBirth, but the hardware has **a single circuit** re-excited;
with dense BD the engine lets two tails sound together. **CH→OH choke
correct:** a CH trigger zeroes the SIMPLE `hold` (only OH carries hold) —
faithful to ReBirth and to the hardware.

**Pattern/song:** rhythm change only at the end of the playing bar (Owner's
Manual p. 13) — the engine latches pattern/enable at the turn (`s16 == 0`,
`pattern_gate.latch`), correct. **First-beat exception not modelled:** on
hardware, switching on beat 1 brings the new rhythm in on beat 2 of the
current bar. TAP = fill once in the next bar (or intro, when stopped); AUTO
FILL IN every 2/4/8/12/16 bars; PRE-SCALE changes step value (12/24/16/32
steps). **No DIN sync, trigger outs, fill/intro or pre-scale in the engine**
— correct: none of that exists in ReBirth (hardware trigger outs: +15 V,
20 ms, on CB / CP(MA) / AC steps).

**Outputs:** MULTI OUT 11 voices (BD, SD, LC, MC, HC, CL, MA, CB, CY, OH,
CH); plugging in a cable removes the voice from MASTER. Engine: 11 outputs
(`OUTPUTS`) + mix — functionally equivalent.

**Note map — GM vs Roland plugin (decision):** our map (`docs/midi.md`
§5.4, GM): 36 BD, 37 RS, 38 SD, 39 CP, 42 CH, 43/47/50 toms, 46 OH, 49 CY,
**56 CB, 62–64 congas, 70 MA, 75 CL** — no duplicates. Plugin: 35/36 BD,
37 RS/CL, 38/40 SD, 39 CP/MA, 42/44 CH, 41/43 LT, 46 OH, 45/47 MT, 49 CY,
48/50 HT, **51 CB**; 24–31 variations A–H (the 909 map applied to the 808).
The analysis recommends aligning with the plugin (living reference); the
hardware does not settle it (it has no MIDI).

**Caveats:** the per-voice amplitude table had scrambled OCR on the tom rows
(check the original before using a tom number); 1980 Owner's Manual via the
Simonklee transcription; engine decays frame the manual's but the OH shape
differs (hold + fast fall vs exponential decay) — measure by render.

**3-M4T1C sampler (909 engine, gaps from review):**
- A 4-voice pool per lane **drops** hits (the 909 restarts the voice) —
  with LT 3.44 s / CC 3.43 s at 160 BPM the pool runs out in ~0.4 s.
- No CH→OH choke; no song mode/pattern/enable latch; no MIDI (channel 5 has
  no destination); selected pattern does not persist (SMPL has no field);
  in the plugin SMPL is never applied; flam uses the shuffled tick.
- Unbalanced kit (toms ~24 dB below BD in RMS); hot gain + hard clip on the
  master with no limiter (accent reaches ×4.0); invented DECAY (τ
  0.02–2.02 s), not the 909 DT table.
- **NOT a bug (confirmed by the manual):** the 3-state step cycle; "missing"
  knobs (RS/CP without TUNE, CC/RC without DEC, SD without DEC, CH/OH
  sharing HH) are the 909's own layout; knobs respond to vertical drag only.

## 5. Roland Cloud plugins — TR-808 / TR-909 / TB-303 Software

Official manuals (2018/2019, launch version — a current VST3 install may
have more parameters).

**Common architecture:** patterns × variations + kits/patches, unlimited
banks exportable as files; 808/909: 128 patterns × 8 variations (A–H) + 128
kits; 303: 64 patterns + 64 patches, 8 variations per pattern.
**Pattern-only — no song/track mode** (the hardware composed tracks; the
arrangement is left to the DAW). Drag & drop a pattern as MIDI or audio;
Position Lock to DAW; MIDI Learn (right-click any knob); multi-out per
instrument in the DAW.

**MIDI — 808 and 909 share the same CC map** (one controller maps both
without reconfiguring): CC 9 SHUFFLE; 20–24 BD (TUNE/TONE/**COMP**/DECAY/
LEVEL); 25–29 SD (TONE/SNAPPY/**COMP**/DECAY/LEVEL); 46–57 LT/MT/HT/RS;
58–60 CP; 61–63 CH; **71 TOTAL ACCENT**; 80–82 OH; 83–85 CY (TONE/DECAY/
LEVEL on the 808; CC TONE on the 909); 86–88 CB (808) / RC TUNE/DECAY/LEVEL
(909). Notes 35–51 = the hardware 909's; plus 24–31 Variation Select A–H and
(909 only) 32 Start / 33 Stop.

**MIDI — TB-303 Software:** CC 1 VCF BEND DOWN, 11 MASTER LEVEL, 12 ENV MOD,
16 ACCENT, 17 DRIVE DEPTH, 18 DELAY TIME, 19 DELAY LEVEL, 64 HOLD, 71
RESONANCE, 74 CUT OFF, 75 DECAY, 104 TUNING ("for TB-3" map: DECAY on CC 13,
no delay). Notes with KEYBOARD OFF: 60–72 variations 1–8, 73 RUN, 75 STOP,
78 GENERATE, 80 MODIFY, 82 UNDO.

**Flam in ms (documented):** TYPE1 = 0 ms; TYPE2–9 = 20–48 ms in 4 ms steps
— a concrete value for calibrating our flam (the hardware manual only says
"absolute, 8 intervals", with no ms).

**Extras vs hardware:** WEAK, SUB STEP (duplet/triplet/quadruplet), LAST STEP
per instrument, shuffle per instrument, mute/solo per instrument, GAIN/PAN
per instrument, **COMP on BD and SD** (CC 22/27 — per-voice compressor, does
not exist in hardware), INVERT/ALL, visual editor; 303: **CONDITION**
(simulated age), **DRIVE** (type/tone/depth), **DELAY** + TEMPO SYNC, VCF
TRIM / MASTER TUNE, **RANDOMIZE GENERATE/MODIFY** with SCALE SETTING (root +
constituent notes), ROTATE/TRANSPOSE. What the plugin **loses**: track/song
mode, DIN sync, trigger outs, CV/gate (303), tape/cartridge (909).

**To confirm in a running VST3 (the manual does not say):** is 909 accent
TOTAL only or also per voice (and does it lengthen the hit?); flam — which
voices and real intervals; does CH→OH choke exist?; does the 3-state step
cycle exist?; BD/SD COMP — what it actually does; 303 CONDITION — what it
changes; RANDOMIZE distribution; installed version; parameter list the DAW
exposes; MIDI channel; whether the plugin sends CCs.

**Hands-on findings from inspecting licensed plugin installs** (confirmed via
strings/Script.xml/Preset.bin, without executing; see the per-plugin skills
`skills/plugin-tr-909/SKILL.md`, `skills/plugin-tr-808/SKILL.md`,
`skills/plugin-tb-303/SKILL.md`):
- **909 — accent is TOTAL only in the plugin** (no per-voice accent; our
  engine already does this). **Discrete flam in ms:** 9 types (0, 20–48 ms in
  4 ms steps) — mapping onto our 0–127 knob: 20→45, 24→54, 28→63, 32→72,
  36→81, 40→90, 44→99, 48→108. **Per-voice COMP/BOOST** with extracted
  defaults (Attack 158, Release 49, Thre 8/40, Gain 47/80, Ratio 3/13, Knee
  0/9; BOOST 128 neutral). **LAST STEP and shuffle per voice** (Preset 003
  is polyrhythmic from the factory); sub-step per step. **The 1.1.3 plugin
  is the TR-8S engine** (ACB/FM/PCM per slot, Scatter, Motion, delay/
  reverb/MFX, per-voice LFO, sidechain) — not the 2018 909. Factory bank
  decoded (nibbles): 9 kits with real values, 128 patterns. Our classic
  panel layout is already identical to the plugin's — nothing to change in
  the layout. Still to confirm by running it: CH→OH choke, does accent
  lengthen decay?, what BOOST does, FX names.
- **808 — TUNE+DECAY on all 11 voices** (ours has level only on
  LT/MT/HT/RS/CP/CB/CH); **PAN (0–255) and GAIN (0–161) per voice**;
  **per-voice and per-kit COMP** (8 controls: attack 10, release 20,
  threshold 28, gain 46, ratio 11, knee 4); reverb (7 types), delay (4
  types), MFX (21 types) per kit + per-voice effect. Sequencer: global ×
  per-voice shuffle, **flam on the 808 (0–48 ms)**, sub-steps, weak beat,
  scatter, probability, motion, per-voice length and variation. **CC map
  differs from ReBirth** (CC 7/9/20–88, control notes 24–33) — the TR-8S
  family map; confirm whether the 909 shares the same map. Bank: 10 kits +
  32 presets.
- **303 — RANDOMIZE measured:** NOTE 50 / GATE 75 / ACCENT 50 / SLIDE 50,
  root E1 (28), range E1–B2 (28–47), note mask 2228; GENERATE creates,
  MODIFY preserves rhythm and pitch. **PLAY MODE** (forward/backward/
  ping-pong/inverted/random) and **SCALE** (1/8T, 1/16T, 1/16, 1/32) per
  pattern. **CONDITION / DRIVE (6 types) / DELAY with TEMPO SYNC** (16
  rhythmic values 1/32–1/1). Bank decoded: 64 patches × 4643 bytes + 64
  patterns × 560 bytes; 47 patches and 32 patterns named. Defaults diverge
  from ReBirth (0–255 vs 0–127) — importing a patch requires scale
  conversion. **Open divergence:** note transport — the converted manual
  says variations on notes 36–48 (RUN 49, STOP 51, GENERATE 54, MODIFY 56,
  UNDO 58); §5 above says 60–72 (73, 75, 78, 80, 82). Same design, 2 octaves
  apart; the binary does not settle it via strings — confirm by running it.
- **707 / RE-201 / JV-1080 / JUPITER-8:** their own skills
  (`skills/plugin-tr-707/SKILL.md`, `skills/plugin-re-201/SKILL.md`,
  `skills/plugin-jv-1080/SKILL.md`, `skills/plugin-jupiter-8/SKILL.md`).

**Caveats:** the manuals give no numeric knob ranges and no DSP internals;
the 909 manual has copy-and-paste errors (it cites "TR-808" in two options;
the SNAPPY description is a copy of DECAY's) — do not trust the text blindly.

## 6. .RBS→MIDI — the migration

- **Correction to an earlier premise:** the `.rbs` **records live
  performance** — TRAK tracks with timestamps (e.g. a 140 BPM, 177-bar song:
  3,656 events; 303-1 cutoff with 916 events). The missing recorder is only
  for **new performance inside Reborn**.
- **Converts:** 303 patterns → notes (key 36+note, accent velocity 127, slide
  legato); 808/909 → GM notes with velocity bands; bar-by-bar arrangement;
  `enabled` → gate; statics → CCs at tick 0 (**use TRAK tick 0, not DEVL**);
  TRAK → CC lanes; master FX CC 94–107; shuffle CC 108; tempo = Set Tempo
  meta. Output: type-1 MIDI, 192 PPQ, tracks 303-1/303-2/808/909/3-M4T1C
  (empty)/Master.
- **Does not convert:** vintage, mod kits/samples, dedicated FX racks (only
  in `.rbse`), sampler, host automation, new performance in Reborn.
- **Gaps in the conversion flow:** tick-0 initial state, TRAK→CCs, tempo in
  the file, dist/pcf/comp/enabled, flam grace-note vs velocity-band, Master
  track + empty sampler track, verification in a DAW.

## 7. Reference material

- **Roland plugins:** the seven plugins documented here (TR-909, TR-808,
  TB-303, TR-707, RE-201, JV-1080, JUPITER-8) are commercial products. Use
  only licensed installs for inspection, and **never commit plugin binaries,
  images, scripts or patch data to this repository**. Honest limit: on Linux
  it is **not possible to EXECUTE** Windows/macOS VST3 plugins (you cannot
  hear or live-test them); you can inspect structure/parameters/resources
  and compare against our code.
- **Hands-on analysis:** 7 per-plugin skills
  (`skills/plugin-tr-909/SKILL.md`, `skills/plugin-tr-808/SKILL.md`,
  `skills/plugin-tb-303/SKILL.md`, `skills/plugin-tr-707/SKILL.md`,
  `skills/plugin-re-201/SKILL.md`, `skills/plugin-jv-1080/SKILL.md`,
  `skills/plugin-jupiter-8/SKILL.md`) + 7 branched skins (`SKIN.md` beside
  each). Findings in §5 above.
- **Legacy `.RBS` songs:** validate the §6 spec against real song files when
  they are available (the format is the same; values, patterns and TRAK
  density change). Personal song files are not part of this repository.

## 8. Prioritized corrections (what to apply first)

1. **Sampler retrigger = restart** (one voice per lane; a pool of 4 becomes a
   ceiling, never a drop) — ends disappearing hits.
2. **CH→OH choke in the sampler** (a single voice, like the 909).
3. **Accent lengthens decay + Total vs per-voice** (only 6 voices have their
   own accent) — the 909's accented groove.
4. **Absolute flam, 5 voices only, on the unshuffled tick.**
5. **Pattern latch at the bar turn** (+ song mode in the sampler).
6. **MIDI channel 5 with the original 35–51 map** — decide: align, or keep
   the sampler's 36+i (today: 36..46, AC = accent).
7. **Per-lane trim + limiter/soft-clip on the master** (measure by solo
   render, not by duration).
8. **303: verify the Accent Sweep with repeated accents** (climbing like the
   capacitor) and Env Mod never reaching zero.
9. **MIDI conversion flow:** bar-by-bar arrangement, TRAK→CCs, tick-0, tempo
   in the file, verify in a DAW (§6 gaps).
10. **Flam calibrated in ms** (plugin: TYPE1 0 ms, TYPE2–9 20–48 ms in 4 ms
    steps) — apply to our 8 flam intervals.
11. **Shared 808/909 plugin CC map** (CC 9, 20–29, 46–63, 71, 80–88) as the
    Reborn MIDI reference — one controller maps both.
12. **COMP on BD/SD (CC 22/27) and plugin extras** — investigate in the VST3;
    303 RANDOMIZE with SCALE SETTING as a model for Reborn AI pattern
    generation.
13. **303 filter (hardware mode?)** — the biggest structural divergence,
    locked by the bit-exact corpus; its own front with a maintainer decision.
14. **303 accent with memory (1 µF capacitor)** — measure 4 accents in a row
    (hardware/Open303 vs engine) before deciding.
15. **808 BD in two voices** — measure with dense BD; decide whether
    diverging from ReBirth is worth it (hardware has a single re-excited
    circuit).
16. **808 accent above the ceiling (+13.9 dB vs +10 dB)** — measure and decide
    whether to clamp at ×3.16.
17. **808 note map: GM vs Roland plugin** — decision (recommendation: the
    plugin, the living reference).
18. **303: gate 50% vs 58.3%, glide ~17 ms vs ~12 ms, square duty** — measure
    before touching; TUNE ±12 vs ±5–7 semitones is a "hardware mode"
    decision.
19. **Discrete plugin flam** (0, 20–48 ms) — map onto the 0–127 knob (909:
    20→45 … 48→108); apply to the 808 too (flam 0–48 ms in the plugin).
20. **Per-voice COMP/BOOST on the 909 and COMP on the 808** (defaults
    extracted in §5) — first as parameter/CC (CC 22/27 are the map's holes),
    DSP afterwards.
21. **303 RANDOMIZE with SCALE SETTING** (measured rates) — model for Reborn
    AI pattern generation; PLAY MODE + SCALE per pattern.
22. **LAST STEP + per-voice shuffle + sub-step** (909/808/707) — the
    sequencer needs to grow (per-voice length, polyrhythm).
23. **Per-voice TUNE/DECAY/PAN/GAIN on the 808** (11 voices) — the hardware
    did not have them; they are plugin functions, decide whether they enter a
    "plugin mode".
24. **RE-201 multi-tap in the Delay** (3 heads 0.5/1.0/1.5, 12 modes, filter
    in the feedback, spring) — the rack Delay becomes a tape echo.
25. **TR-707 as a new machine** (first PCM machine; needs a sample engine or
    reuse of the sampler + original samples) — its own front, after the VST3
    suite.

## 9. What NOT to do

- **Do not reproduce the manuals** — cite and reference (source + section).
- **Do not download pirated/cracked binaries** — the plugins are commercial;
  use licensed originals.
- **Do not commit plugin installs** — they stay private, outside the
  repository.
- **Do not invent values** the manual does not give (decay/accent in dB, flam
  intervals in ms) — those are implementation decisions; measure on a real
  909 or a reference emulation.
