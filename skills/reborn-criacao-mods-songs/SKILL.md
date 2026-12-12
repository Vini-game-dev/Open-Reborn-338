# Creating mods and songs — Reborn 338 (the consolidated skill)

**The master skill for creating `.rbm` mods and `.rbs` demos the project way — all the information and all the requirements in one place.**

Format decision (recorded): ONE skill, not several. The problem it solves is exactly hunting rules across 6 skills and dozens of messages: here are ALL the actionable rules — slot map, correct slot, harmony, volume, no repetition, per-style specs, dual slots, covers/names, RBS demo, workflow and sample sources. Deep theory stays in the same branch's sub-skills and is NOT duplicated here: this skill says WHAT to do and HOW to verify; the sub-skill says WHY.

## How to use this skill (reading order)

1. **Read this skill first, from start to finish.** It is the complete roadmap and checklist.
2. Then read the sub-skill for the step you will execute (the list below). Do not skip reading the sub-skill to swap a sample for harmony or volume reasons: the "fits / does not fit" criterion lives there.
3. Listen to the mod's RBS demo before opening any file. The demo is the test; file analysis only confirms what the ear already found.

## The sub-skills (read before the step; not duplicated here)

- `skills/reborn-samples/SKILL.md` — sample types, frequency bands, harmony rules inside the mod, how to analyze a mod. It is the base.
- `skills/reborn-teoria-musical/SKILL.md` — scales and modes, chords and progressions, harmony, melody, rhythm, track structure, kit key.
- `skills/reborn-musica-eletronica/SKILL.md` — synthesis, sound design (kicks, basses, leads, pads, effects), basslines, breaks, automation and dancefloor mixing.
- `skills/reborn-psicologia-musical/SKILL.md` — tension and release, energy arc, expectation, drops, euphoria, psychology of repetition: WHEN and WHY to use each sound.
- `skills/ia-estilos/SKILL.md` — the per-style summary (BPM, bass, kick, 303) and the "Devastating bass" section (sub + reese).
- `skills/ia-techno/SKILL.md` — Techno deep dive (Detroit, Berlin, minimal, dub, industrial, acid; per-slot harmonization).
- `skills/ia-hard-techno/SKILL.md` — Hard Techno deep dive (hard techno, schranz, hardgroove, industrial hard techno, hardcore/gabber; the kick as bass + rumble; per-slot harmonization).
- `skills/ia-drum-and-bass/SKILL.md` — Drum and Bass deep dive (14 substyles of the 250 DnB mods; sub/reese/break sound design; harmony per substyle; per-slot checklist).

## Specs (they hold for EVERY mod and EVERY demo — non-negotiable)

- **LOW 303 in the demos:** the 303 bass is deep and low, never thin and high. A thin, high 303 in a demo is a defect and goes back for correction.
- **5 to 7 minutes per demo song.**
- **Hard techno: 159 to 160 BPM.** DnB: inside the standard (170 to 176; classic jungle 160 to 170), VARYING between demos. Do not fix a single BPM for all of them.
- **The ear is the final QC.** Nothing from metadata asserts that something "sounds good" or "sounds bad": that is judged only by listening to the demo. File analysis only confirms what the ear already found.

## 1. The 46-slot map and the CORRECT SLOT rule

The `.rbm` mod has 46 slots: 1 Startup + 24 from the TR-808 + 21 from the TR-909. The loader is in `crates/orb-engine/src/samples.rs`. The map below is transcribed so this skill does not depend on opening another file.

### Startup (1 slot)

| Slot | Expected type |
|---|---|
| `Startup.aif` | startup — short sample up to 0.5 s, representative of the kit's character, never a loop or a long sound |

### TR-808 (24 slots)

| Slot | Expected type | Slot | Expected type |
|---|---|---|---|
| `TR808BD.aif` | kick | `TR808N1.aif` | other (wildcard) |
| `TR808CB.aif` | cowbell | `TR808N2.aif` | other (wildcard) |
| `TR808CH.aif` | closed hihat | `TR808N3.aif` | percussion |
| `TR808CL.aif` | percussion (dual with RS) | `TR808N4.aif` | percussion |
| `TR808CP.aif` | clap (dual with MA) | `TR808OH.aif` | open hihat |
| `TR808CY.aif` | cymbal | `TR808RS.aif` | rim (dual with CL) |
| `TR808HC.aif` | clap (dual with HT) | `TR808SD1.aif` to `TR808SD5.aif` | snares |
| `TR808HT.aif` | high tom (dual with HC) | | |
| `TR808LC.aif` | percussion (dual with LT) — 2nd sound: riff/stab/industrial | | |
| `TR808LT.aif` | low tom (dual with LC) | | |
| `TR808MA.aif` | percussion (dual with CP) — 2nd sound: riff/stab/industrial | | |
| `TR808MC.aif` | percussion (dual with MT) — 2nd sound: riff/stab/industrial | | |
| `TR808MT.aif` | mid tom (dual with MC) | | |

### TR-909 (21 slots)

| Slot | Expected type | Slot | Expected type |
|---|---|---|---|
| `TR909BD1.aif` to `TR909BD4.aif` | kicks (4, distinct; the demo chooses by `bass_tune >> 5`) | `TR909OHH.aif` | open hihat |
| `TR909CCY.aif` | crash | `TR909RCY.aif` | ride |
| `TR909CHH.aif` | closed hihat | `TR909RS.aif` | rim |
| `TR909HC.aif` | clap | `TR909SD1.aif` to `TR909SD5.aif` | snares |
| `TR909HT.aif`, `TR909LT.aif`, `TR909MT.aif` | toms | `TR909SDN1.aif` to `TR909SDN3.aif` | snares with noise |

### CORRECT SLOT rule

- **Each sample goes to the right slot for its sound type.** See the sound types and where they are, and put each sample in the correct place. Kick in the kick slot, snare in the snare slot, tom in the tom slot, hat in the hat slot, riff/industrial only in the 5 dual slots (see "The 5 dual slots" below and §3).
- **A sample in the wrong place is a defect and goes for correction**, even if the sample is good: a bassline riff in the tom slot, or a tom in the snare slot, is an assembly error and the demo gives it away.
- **How to verify:** check each sample against the map above (is the sound type in the slot the type the slot expects?). Record each error with current slot → correct slot, and propose the fix: move the sample to the right slot, or swap it for a sample of the right type for that slot (same key, same style, clean, −6 dBFS ceiling).
- **Wildcard slots (`other`, `startup`) accept style intruders:** in the Black Tie (Elton Matic) run, 121 one-shots from other styles were all in wildcard slots and were kept — a 707 clap in a wildcard slot is a subtle character difference, not a style conflict. What cannot happen is an intruder in the kit CORE (kick, snare, sub, hats, toms).
- **Names are labels, not descriptions:** `Bass Crush`, `Bass Volcano` and `Bass Rocket` had 0 bass samples; `Acid Device`, `Acid War` and `Acid Sword` had 0 synth. The name never promised content — verify the slot, not the mod name.

### The 5 dual slots

- They are 5 buttons that hold two sounds, all on the 808: **LT with LC, MT with MC, HT with HC, RS with CL, CP with MA**. The first sound is the drum; the second sound (LC, MC, HC, CL, MA) is where the non-drums go: bassline synth riffs, stabs, industrial sounds and short effects.
- **Both sounds on the same button must match in key and style**, because the musician can trigger one or the other in the same place in the pattern. A riff out of tune with the tom on the same button is guaranteed dissonance.
- **A riff is at most 4 seconds.** A long loop does not fit the slot and is not a one-shot.
- **What goes in the dual slots by style (see §3):** hard techno — distorted bassline synth riffs, short and in the sub's key; DnB — short reese, synth stab or dry industrial sound, always with low-cut near 90 Hz.

## 2. Choosing the style, BPM and kit key

- Choose the style and BPM in `skills/ia-estilos/SKILL.md` before any sound. The style defines the role of bass, kick and 303, and the mod must serve that style, not the other way around. One substyle per mod: hard techno with a hardgroove kick and a hardstyle lead is a mix of three worlds.
- Choose the root note before building the kit. Prefer F, G, A and C for a dark dancefloor; avoid Eb for bass (the sub disappears in the sound system) and B upward (the bass loses weight). Detail in `skills/reborn-teoria-musical/SKILL.md` §8.
- Choose the mode after the root. Hard techno goes to Aeolian or Phrygian; DnB goes to Aeolian or Dorian; house goes to Ionian or Mixolydian; melodic trance goes to Ionian or Lydian. One mode per track and one key per mod and per demo.
- Write the full scale with its notes. Everything melodic the mod and demo use comes from this list; a note outside the list needs a written reason.
- Tune the sub and kick to the root note (or its octave). Only then tune synths, riffs and pads by the same root. The kit tuning reference is the sub and the kick (`skills/reborn-samples/SKILL.md` D-3).

### Per-style specs (summary — detail lives in `skills/ia-estilos/SKILL.md` + `skills/ia-techno/SKILL.md` / `skills/ia-hard-techno/SKILL.md` / `skills/ia-drum-and-bass/SKILL.md`)

| Style | BPM | Bass | Kick | 303 | What goes in the kit |
|---|---|---|---|---|---|
| Hard Techno | 140–160 (demos 159–160) | distorted, short aggressive notes over the clean sub | distorted four on the floor, kick as bass + rumble | fast acid lines on top, LOW | Distorted kick + rumble, reese, sixteenth hats, clap on 2 and 4, industrial as an accent. Substyles: modern hard techno, schranz, hardgroove, industrial hard techno, hardcore/gabber. Hardstyle is a neighbor, NOT techno (reverse bass + euphoric leads do not enter). |
| Drum and Bass | 170–180 (demos 170–176 varying; jungle 160–170) | long deep sub, few notes + reese as mid bass | broken break (not four on the floor), dry syncopated kick | rare; when it comes in, a short aggressive line | Long sub, reese, chopped break, dry present snare, hats, dual-slot riffs (short reese, stab, dry industrial, low-cut ~90 Hz). 14 substyles in the 250 mods: Jungle 60, Liquid 30, Neurofunk 30, Ragga Jungle 20, Jump Up 20, Rollers 20, Dancefloor 15, Deep 15, Halftime 10, Techstep 10, Darkstep 5, Drumfunk 5, Atmospheric 5, Hardstep 5. |
| Techno / Minimal | 125–140 | single repeated note (off-beat) or minimal line | four on the floor, heavy | texture/effect, few notes, lots of filter | Heavy kick, minimal bass, little industrial, no melodic lead. Substyles: Detroit, Berlin, minimal, dub, industrial, acid. |
| Acid House / Acid Techno | 120–135 | the 303 itself | four on the floor, round | lead, long slides, high resonance, rising cutoff | 303 as bass and melody; discreet hats. |
| House / Deep House | 120–126 | long round notes, few notes per bar | four on the floor + clap on 2 and 4 | support, short discreet lines | Soft warm samples; nothing distorted. |
| Tech House | 122–128 | repetitive groove, short syncopated notes | four on the floor, open hats on the off-beat | short percussive riffs | Groove and rolling percussion. |
| Trance / Goa | 135–150 | running sixteenth sequence (off-beat, "rolling bass") | four on the floor | fast hypnotic lines, arpeggio | Pads as a cushion, tuned to the bass. |
| Electro | 110–130 | funk lines with slides and marked accents | syncopated electro pattern | melodic lines with slides | Funk bass, electro hats and percussion. |

- **Devastating bass (sub + reese):** two layers. (1) Sub: clean mono sine on the low notes, high-cut ~125 Hz, ducking under the kick. (2) Mid bass: reese (two or more detuned saws, ±25–38 cents, beating that speeds up as the note rises), sweeping notch filter (200 Hz–2 kHz), 100–300 ms glide, mono voice, distortion only in the mids, low-cut ~90 Hz. In hard techno (159–160 BPM): the sub gives the weight, the reese gives the rolling growling movement, the 303 stays acid on top. Detail in `skills/ia-estilos/SKILL.md`, "Devastating bass" section.

## 3. Building the 46-slot kit (build order)

- **Build the kick, snare and sub trio first.** If the trio does not sound good alone, no synth saves the mod. The trio is the test: listen to just the three for 16 bars and decide whether the mod has a center.
- **Then hats and percussion come in:** closed hihat marking the sixteenths, open on the off-beat, percussion filling the holes between kick and snare without stealing the low end.
- **Then the character bass:** reese or 303, tuned to the kit root note, with low-cut near 90 Hz when it is mid bass so it does not fight the sub.
- **Last, riffs and effects, only in the 5 dual slots** (LT with LC, MT with MC, HT with HC, RS with CL, CP with MA): bassline synth riffs, stabs, industrial sounds and short effects, at most 4 seconds per riff, in the key of the sub and kick on the same button. Both sounds on the same button must match in key and style.
- **Last, the lead and pad, if the style asks:** one lead per mod, pad tuned to the bass, both in different roles.
- **Style coherence:** all samples belong to the mod's declared style. A distorted hard-techno kick with an acoustic jazz snare, or a DnB sub with house hats, leave the mod with no identity.
- **Kick rules:** the 5 kick slots (808 BD + 909 BD1 to BD4) must have the same style character and compatible tuning. In the snares (13 slots) there is no need to fill them all with different snares; subtle variations sound more cohesive than 13 unrelated snares. Startup is a short sample up to 0.5 s, representative of the kit's character.
- **Remember what the mod is:** a 46-slot drum kit. In hard techno, bass and melody come from the 303 and the song arrangement, not from the mod. In the Black Tie (Elton Matic) run, the 200 mods had 18 bass samples and 120 synth samples in 9,016 samples, and that is the style's character, not a defect. Mods with melodic bass and synth riffs are another run (rebuild with a bass/synth pool in the dual and `other` slots), not a correction.

## 4. Volume rules: ceiling, clipping and equal volume

### −6 dBFS ceiling per sample

- Each sample has a maximum peak of −6 dBFS, with gain equal to min(1.0, 16384 divided by the peak). A sample already below −6 dBFS is not touched, and the gain never amplifies.
- Measure each sample's source peak before applying gain. The final peak must be at most 16,384 in every mod sample.
- Samples quiet at the source (below −12 dBFS) are not a mod error: the sound is quiet at the source, and the gain never amplifies, so they stay quiet. In the Black Tie (Elton Matic) run there were 19 slots from 2 source files. Do not swap for this.
- Slots peaking at 32,767 (1 LSB below full scale) are borderline: 474 in the Black Tie (Elton Matic) bank. They were not swapped (see Decide D-6). Only the ear (or flat-top analysis) decides whether it is light clipping or just a loud normalized sample.

### A sample clipped at the source MUST be replaced

- Mark every sample peaking at 0 dBFS (32,768 in 16 bits) as clipped at the source. **That sample goes for REPLACEMENT, not gain adjustment: lowering the gain makes the sample quieter, but the recorded distortion stays.**
- In the Black Tie (Elton Matic) run, the true count was 885 slots clipped at the source in 9,200 slots (9.6%), and only 1 mod had 0 clipped. The initial inventory found only 197 because the rebuild report covered only 51 of the 200 mods: 197 was a floor, not the total. **Always measure the whole bank before asserting a total.**
- Replacement criteria, in this order (used in the Black Tie (Elton Matic) correction, 192 swaps in 27 mods, 0 failures): same slot and same slot category; same type inferred from the old sample's name (snare becomes snare, tom becomes tom, kick-rumble becomes kick-rumble); origin from the mod's style; source peak at most 32,766 (clean) and at least 16,384 (lands exactly on the ceiling after gain); not already in the mod (no repetition inside the mod); preference for a name sharing a distinctive word with the old one, tie broken by higher peak.
- If there is no substitute of the same subtype, the slot's right sound is worth more than the name subtype: in the Black Tie (Elton Matic) correction there was 1 such fallback (`Raw Explosion`, `TR909SD3`: a real snare entered in place of a snare-percussion).
- Record each swap with slot, old sample, new sample, the new one's source peak and applied gain, and the reason (always `clipped_at_source`). A correction with no recorded reason does not enter the mod.
- If the `.rbm` is truncated (the CAT header declares a size larger than the file on disk), redo the correction from the intact original in staging, never from the truncated file. In the Black Tie (Elton Matic) run, one correction pass truncated 4 mods (Pressure Wave, Psycho Avalanche, Psycho Storm, Pulse Volcano); all 4 were redone from staging with rebuild plus swaps and revalidated.

### Must NOT blow out

- **Mods must not come out blowing out (clipping).** Measure each sample's peak AND the mod as a whole (the sum of sounds at the same instant is the music's peak; if each is already near the ceiling, the sum clips).
- The per-sample ceiling exists for this, but it is not enough: a sample clipped at the source must be replaced, and a merely too-loud sample comes down to the ceiling. After the ceiling, check the demo render: clipping of 0.01 to 0.06% of samples (transients) is inaudible; above that, go back to the mod and hold the kick, snare and sub trio to account.

### Volume EQUAL to the ReBirth and community mods

- **The volume of new/corrected mod samples must be EQUAL to the volume of ReBirth (original) and community mod samples.** Neither louder nor quieter.
- How to measure: measure the peak and RMS of ReBirth and community mod samples (the reference set) and use that level as the reference; equalize new/corrected mod samples to the same reference level, always respecting the −6 dBFS ceiling (the ceiling is the maximum limit; equalization is the target level inside the ceiling).
- **Measurement made on the DnB mods: DnB RMS ALREADY EQUALS the classics'; recommendation of +1.5 dB on the peak. Do NOT match the 1.x mods (hot masters).** In other words: equalizing is not raising everything — it is measuring first and only correcting what is outside the reference.
- The Orbit/PBE + techno analysis run compares the analyzed mods' volume with the ReBirth/community mods and records the difference — use that measurement as a reference before equalizing a batch. A good reference measured there: Trancer, with kick at 16,417 (exactly the ceiling).

### Do NOT repeat samples between mods

- **No sample may repeat between the mods of a batch.** Each mod has unique samples.
- How to verify: check by AIFF content hash across the whole batch (not only inside the mod). A sample duplicated between two mods goes for replacement in one of them: a unique substitute, same type, same key, same style, clean, −6 dBFS ceiling.
- Inside the mod, the rule already held: a substitute cannot already be in the mod. The new rule extends uniqueness to the whole batch.
- In the Black Tie (Elton Matic) run, 1,909 distinct source samples served 9,016 slots (average reuse of 4.72 mods per sample); the most reused are toms (17 mods each). Reuse of toms and percussion between old mods exists and is not this rule's target — the target is the new/corrected batch (DnB and Black Tie (Elton Matic)), where each mod must have its own samples.

## 5. Harmony rules (what makes sounds fit together)

- **Separate the frequencies before anything else.** Kick and sub never occupy the same band at the same time: clean sub at 30 to 90 Hz, mid bass with low-cut near 90 Hz, kick with its body at 40 to 120 Hz. When two low sounds play together, one of them loses or both disappear.
- **Tune synth and bass to the same key.** Riff, lead, pad and reese must share the kit root note. The reese uses deliberately detuned saws, 25 to 38 cents to each side, and that beating is its character; detune outside that range becomes real mistuning.
- **Keep the low end mono below 200 Hz.** Kick, sub and reese in mono; stereo only above 200 Hz, in hats, pads and effects. Stereo low end disappears in mono and on a dancefloor.
- **Respect style coherence inside the mod.** Do not mix samples from incompatible styles in the same kit: a distorted hard-techno kick with an acoustic jazz snare, or a DnB sub with house hats, leave the mod with no identity. Each style has its kit, and the RBS demo reveals the mix on first listen.
- **Give each sample a role and hold it to that role in the demo.** Kick pulses, snare answers, hats mark the time, bass gives the weight, synth gives the melody. A sample with no clear role is a spare sample, and a mod with spare samples sounds random.
- **One lead per mod; two leads out of tune with each other become dissonance.** One crash per mod is enough; two different crashes fight. Clap and snare in the same mod need different character, otherwise one swallows the other.
- **What makes a mod random or dissonant:** kick and bass in the same band; synth out of tune with the rest of the kit (the most audible defect, and the first the demo gives away); a mix of incompatible styles; samples clipped at the source; dual slots with sounds that make no sense together; too many sounds in the same band; no reference sound (a mod with no strong kick, no sub or no defined snare has no center, and the demo sounds empty even with 46 samples).
- **Per-slot verification (checklist):** each slot has a "fits / does not fit" criterion and what to swap when it does not fit — the detailed per-style checklist lives in `skills/ia-techno/SKILL.md` §6, `skills/ia-hard-techno/SKILL.md` §6 and `skills/ia-drum-and-bass/SKILL.md` (per-slot checklist). Read the style checklist before swapping any sample for harmony reasons.
- **Metadata verifies:** peak and ceiling, sample type per slot, origin by style, riff duration (max. 4 s), Startup duration (max. 0.5 s). **Metadata does NOT verify:** synth, riff and industrial tuning (pitch) against the kick/sub key; whether two sounds fit by ear; whether a substitute has the same character as the old one; the relative weight between the 5 kicks and against the sub. Nothing from metadata asserts that something "sounds good" — only the ear judges that.

## 6. Mod covers, names and descriptions

- **Black Tie (Elton Matic) (200 hard techno mods):** name `Black Tie - <name>` in the file, in the internal INFO name and in the description. 1024×1024 cover: cartoon/avatar of a man in a black tie, with "Black Tie" and the mod name written on the cover. Each mod has its own cover.
- **DnB - Black Tie (250 mods):** name `DnB - Black Tie <Substyle> <Name>` (e.g. `DnB - Black Tie Jungle Fire`). Description: `DnB - Black Tie kit NNN/450. 46 samples: 11 Drum and Bass one-shots, bassline synth riffs on the dual-sound 808 buttons, and drums from the DnB packs. Peak ceiling -6 dBFS.` (N is the kit number in the 450-mod total: 200 Black Tie (Elton Matic) + 250 DnB.) Cover with the mod name, in the same visual pattern as the Black Tie (Elton Matic) covers.
- **mod.toml description:** name, version `1.0.0`, description (above), list of 46 files.
- **Do not invent a mod name that already exists:** check the name against the existing mod bank before creating (the DnB build asserts that no new name collides with the existing `Black Tie - ...` names).

## 7. Creating the RBS demo

- Tool: `rbs.py` (`build SPEC.json OUT` over the template `tests/songs/shipped/Silent Default Song.rbs`, RB40 4.2, stdlib only). Batch 1 generator: `gen_demos_lote1.py` (deterministic: seed `1000 + mod index`, same mod, same demo).
- The mod enters by name. The `.rbs` references the mod in `GLOB.mod_name` (65-byte string) with the `.rbm` INFO name (check with `rbm.py info` per mod). The engine resolves the mod by name, case-insensitively. The mod samples replace the 808/909 sounds: the demo plays the mod samples, not a generic kit.
- The mod's 909 kick is chosen by `bass_tune >> 5` (BD1 tune 0 to 31, BD2 32 to 63, BD3 64 to 95, BD4 96 to 127). Rotate the 4 kicks between demos (tune 16/48/80/112); all 4 are distinct files in each mod.
- The 808 dual slots enter by track automation on the selectors (`low_tom_selector`, `rim_shot_selector`), only in the industrial pattern's bars. In batch 1's 20, the second sound is percussion or industrial depending on the mod.
- Whole-demo loop on (`song_mode=1`, `loop=1`, `loop_start=0`, `loop_end=total_bars*768`). With loop off the engine plays to bar 999 repeating the last pattern; the loop covers the whole demo and it restarts at the end (DJ-friendly). One pass's duration is `bars × 240 / BPM`.
- USRI: title `Demo - <mod>`, text with mod, BPM, bars, structure and root.
- `rbs.py` does not know the fork's SMPL chunk: the demos use only classic 303/808/909, so `rbs.py` is enough; the Rust loader (`crates/rbs/src/lib.rs`, `Song::parse`, used by `orb`) handles SMPL and validates the demos.
- File name: `Demo - <mod>.rbs`. Destination: `songs/Black Tie Demos/` in the songs repository.

### The demo template: intro, build, drop, breakdown, drop 2, outro

- Structure (`skills/reborn-psicologia-musical/SKILL.md` D-1/D-3/D-4, `skills/reborn-teoria-musical/SKILL.md` §7/§9): intro, build, first drop, breakdown, second build, second drop (the peak, with a new element), outro. The order never changes; what changes is each part's duration.
- Batch 1 size variants, all 5 to 7 minutes:

| Variant | intro | build1 | drop1 | break | build2 | drop2 | outro | Total |
|---|---|---|---|---|---|---|---|---|
| V208 | 16 | 16 | 56 | 16 | 16 | 72 | 16 | 208 (5:12 to 5:14) |
| V224 | 16 | 16 | 64 | 16 | 16 | 80 | 16 | 224 (5:36 to 5:38) |
| V240 | 24 | 16 | 64 | 24 | 16 | 80 | 16 | 240 (6:00 to 6:02) |

- Low 303 (non-negotiable). 303_1 is the acid motif (question and answer in 4-bar blocks, motif repeated 3 times and varied on the 4th); 303_2 is the sub pedal on the tonic (long notes, off-beat in the drops). Notes from 0 to 10 semitones from the root; the root is realized by `tune` (F1=20, G1=28, A1=36, C2=64; note 0 is C2 at tune 64). Contained cutoff (40 in the intro, 80 to 86 in the build, 72 to 80 in the drops, 40 in the outro, track-automated), resonance 60 to 92, saw on 303_1 and square on 303_2 (sub), decay 100/127.
- Drums. 909 is four-on-the-floor kick plus clap/snare on 2 and 4, CHH in sixteenths, OHH on the off-beat, crash at the turns and ride in drop 2. 808 is toms, rim, cowbell, cymbal and industrial accents (dual slots). 1-bar fill at the end of each drop and build. Breakdown with no kick (only CHH and clap). Outro takes apart down to kick only.
- Mix v3 (measured in the render): master 100, channels per section (909 95 to 110 in the drops, 303_1 88 to 102, 303_2 78 to 90, 808 82 to 97), delay 4 steps, 16ths mode, feedback 55 to 75, dist 45, comp 55, PCF off. Mix v1 clipped 14% of samples (25% in drop 2); v2 was too quiet (RMS 0.12); v3 is the balance.
- Per mod, what changes: style becomes root and mode (Phrygian is menacing, Aeolian is serious, Dorian is groovy); BPM 159 or 160 (hard techno) or 170 to 176 varying (DnB); variant; 909 kick (BD1 to BD4); 303 motif (seed); the mod's industrial dual slots.
- The euphoria peak sits at the second drop, never the first: the first drop delivers energy, the second delivers emotion. The saved surprise (dual-slot riff, low 303, character industrial sound) enters in the second drop's build or in the second drop, never before. Showing everything in the first drop removes the second's reason.

### Validating the demo: 20/20 with audio proof

- Per demo, two independent checks, and both must pass:
  1. `rbs.py check` (parse plus byte-identical rebuild of the RB40 model).
  2. `orb info --json --mod-dir <mod-folder>` (Rust loader `crates/rbs`, `Song::parse`): checks `format=rbs`, `version=4.2`, `mode=song`, `loop_on=true`, `loop_bars` equal to the demo bars, `tempo_bpm` equal to 159 or 160 (hard techno) or 170 to 176 (DnB), and `mod_resolution=file` with the right `.rbm`.
- Sampled audio proof: `orb render` of the whole loop with the mod. In batch 1, Acid Device (160 BPM, 224 bars) rendered an exact 336.0 s WAV and Final Comet (159 BPM, 208 bars) rendered an exact 313.96 s, with the measured arc (RMS per 10 s): intro 0.18, build 0.54, drop 1 0.34, breakdown 0.05, build 2 0.25 to 0.54, drop 2 0.37 (peak, higher than drop 1), outro 0.18. Clipping of 0.01 to 0.06% of samples (transients, inaudible) and at most 0.21% in Final Comet's drop 2.
- What validation does NOT prove: human listening (the ear decides whether the demo lifts the dancefloor) and opening in the app/standalone. The render proves the engine plays the whole demo with the right mod; the ear proves the rest.
- Batch 1: 20 of 20 demos validated, with per-demo detail in a validation report. All hard techno, mods with 0 `clipped_at_source` flags.

### Batches and scale: from the first batch to the 200 (and the 250 DnB)

- First batch of 20, then the remaining 176. Generate the batch, validate 20/20, listen, and only then scale: if a template change is requested (longer drop, another motif), change the generator and regenerate everything, because the demos are derived, not unique pieces.
- Of the remaining 176, 145 are already mapped as clean; the 51 with a `clipped_at_source` flag depend on the correction run: demo only after the mod is corrected, otherwise the demo shows the defect.
- Cost per batch of 20: about 2 minutes of generation plus `orb info`; the bottleneck is the checking render (about 12 s per demo, sampled only).
- DnB needs a `plan_dnb` before the DnB batch. Batch 1 is hard techno only; DnB mods use another template (broken break, long sub, rare short 303, BPM 170 to 176 varying).
- For 200 demos, also vary motif density and fills by style, otherwise 200 demos with the same skeleton sound identical. The generator already accepts this: just extend the table. Batch 1 uses 4 roots times 3 modes.

## 8. Workflow: from new mod to validated demo (and from correction to merge)

- **Creating a new mod:** choose style and substyle (§2) → choose root and mode → build the kit in §3 order → measure peak and apply the ceiling (§4) → verify correct slot (§1) and harmony (§5) → verify no repetition (§4) → verify equal volume (§4) → rebuild with `orb mod pack` → recrypt → validate (`orb mod unpack`: 46 AIFFs + `mod.toml`, maximum peak 16,384, zero clipped) → create the demo (§7) → validate the demo → the ear.
- **Correcting an existing mod:** listen to the demo and note what sounds wrong before opening any file → programmatic analysis (peak, slot, key, duplicate, volume) → swap ONLY the flagged samples (same slot/type, same key, same style, clean, −6 dBFS ceiling, no repetition) → rebuild → recrypt → validate → commit on a branch (e.g. `blacktie-harmonia-v2`, `dnb-harmonia-v2`) → independent review → merge → deploy → the ear. **Never commit a correction straight to main; never merge without independent review.**
- **Do not recreate the mod from zero to correct it:** swap only the flagged slots. The other slots keep their already-corrected AIFFs.
- **Iterate until each step is finished:** do not stop at the first result. Each step (analysis → swap → rebuild → validation → review → merge → listening) is iterated until FINISHED, with focus only on the project. If validation fails, go back to the failed step and iterate; if review sends it back, fix and iterate; if the ear rejects it, go back to analysis with what was heard.
- **In a partial clone of the mods repository, NEVER use `git add -A` / `git add .` / `git commit -a`:** commit with the standard surgical commands (`git mktree --missing` + `commit-tree` + `update-ref` when needed) and push with `-c pack.window=0 -c pack.compression=0` when needed.
- **Before heavy CPU work, check `ps`/`uptime`:** plugin gates and other runs share the machine; do not run heavy analysis in parallel with the gates if load is high.

## 9. Sample sources (where to get substitutes)

- **Existing pools:** the Black Tie (Elton Matic) AIFF cache and build pools (distinct measured AIFFs) and the sample-pool repository (hard-techno, techno, 707, schranz, acid, electro, house, drum-and-bass).
- **DnB sample packs:** a clean DnB pack library, unpacked for use as a source of unique, clean DnB substitutes. **Before using a pack sample, verify it is clean (peak < 32,768) and at the right volume; a pack sample can also be clipped at the source.**
- **Do not invent a new sample without a source.** A substitute always comes from an existing pool or pack library, with its origin recorded.
- **Tools:** `build_mods.py` (builder and `SLOTS` constant), `build_dnb_mods.py` (DnB builder, names and descriptions), `inventory_blacktie.py` (inventory and peak measurement), `fix_blacktie_v2.py` (rebuild plus swaps), `gen_demos_lote1.py` (demo generator), `measure_cache_peaks.py` and `analyze_harmonia.py` (source peaks and harmony analysis).

## 10. Recorded lessons (Black Tie (Elton Matic) and DnB runs)

- 885 slots clipped at the source in the whole Black Tie (Elton Matic) bank (9.6% of 9,200), not 197: the inventory saw only the floor because the rebuild report covered 51 of 200 mods. Measure the whole bank before asserting a total.
- 4 truncated mods redone from staging (Pressure Wave, Psycho Avalanche, Psycho Storm, Pulse Volcano): one correction pass wrote truncated files. Check the on-disk size against the CAT header's declared size before trusting a corrected `.rbm`.
- 693 clipped slots remain in 173 Black Tie (Elton Matic) mods, outside the correction scope (27 mods, 192 swaps). Full correction needs another run with the same script and `all` scope, estimated at about 700 swaps.
- 474 borderline slots at 32,767 (1 LSB below full scale) were not swapped; only the ear or flat-top analysis decides.
- 121 style intruders (707, acid, house, DnB, electro, techno and schranz one-shots in the `other` and `startup` slots) were kept: a 707 clap in a wildcard slot is a subtle character difference, not a metadata-audible style conflict. Swapping 121 samples for folder purity would be excess without listening.
- 19 samples quiet at the source (2 files) stay quiet after the ceiling, because the gain never amplifies.
- 0 samples above the −6 dBFS ceiling in everything measured in the bank (maximum peak 16,384), before and after the correction.
- 1,909 distinct source samples for 9,016 slots (average reuse of 4.72 mods per sample); the most reused are toms (17 mods each).
- DnB: 250 mods merged, −6.5 dBFS ceiling (worst peak 15,503, zero above 16,384), bassline synth riffs in the 808's 5 dual slots, `kit N/450` description. **But listening showed all or almost all DnB mods blow out** — the per-sample ceiling is not enough when the sum blows out or the sample already comes clipped from the source; see §4 (must not blow out, equal volume).
- **DnB harmony — report ready, nothing committed at report time:** (1) Harmony: only 23 mods with a pitch problem (23 riffs), 222/250 consistent — swap plan ready with 23 unique clean substitutes. (2) Slot/style: right type, but 64.5% of slots (7,421/11,500) are hard techno samples inside DnB mods — style mix. (3) Repetition: only 1,157 distinct for 11,500 slots; zeroing it needs ~10,343 new unique samples (48 packs + 1 RAR in the pack library, only 712 WAVs extracted at the time). (4) Clipping: 249/250 mods with truly clipped samples (138 distinct, 1,049 slots; riffs ~60%); peak flags are not reliable. (5) Volume: DnB RMS ALREADY EQUALS the classics'; recommendation +1.5 dB on the peak; do NOT match the 1.x mods (hot masters). **Decision: OPTION B — complete rebuild of the 250 mods.** Rebuild run launched: extract the 48 packs, measure (flat-top for clipping, autocorrelation for key), categorize by type/substyle, deal with no repetition (46 unique per mod, 11,500 unique in total — including the core's 11 one-shots), volume +1.5 dB on the peak, rebuild + validation, on a branch, no merge. If a unique sample of some type is missing, report and stop (do not repeat silently). Option A is subsumed.
- **Black Tie (Elton Matic) harmony — COMPLETED, no merge at completion time:** 200 mods verified (15 with no flag, 16 "review" only, 169 with swaps); **377 swaps, 0 remaining failures** — 330 from the bank (311 `wrong_slot` + 19 `grave_defect`) + 47 one-shot snares from outside the bank (audio-verified as real snares; the bank had only 175 unique clean snares and needed ~212). `clipped` 0; −6 dBFS ceiling confirmed (maximum peak 16,384). 169 `.rbm`-only Black Tie (Elton Matic) files, covers intact. **Independent reviewer SENT IT BACK — 2 defects:** D1 `Black Tie - Blood Fire` TR909BD1 ← "tail crunch" layer (fundamental 333.8 Hz); D2 `Black Tie - Black Earthquake` TR808BD ← "tail top noise" layer (fundamental 193.8 Hz) — both in the main kick slot, confirmed by 2 methods + `.rbm` unpack. Cause: the kick `candidate_audio_ok` check was loose, layers passed. Fix: swap both for real kicks (fundamental 30–130 Hz, low-band ratio ≥ 0.1) + harden `candidate_audio_ok`. The other 56 kicks are correct. The reviewer ACCEPTED the 3 Decides: (1) kicks with no common root — leave; (2) 47 external snares — accept; (3) 17 `out_of_key` + 9 `two_leads` — leave for the ear. **Addendum on the 47 snares' origin: take snares from the Hard pack library instead — the 47 external snares do NOT stay; the correction run replaces them with Hard-pack snares (real snares by audio, hard-techno, clean, unique in the batch). If the Hard pack does not have enough snares, the run reports and stops.** Observation (non-blocking): RMS volume not equalized — follow-up. **Correction run launched:** swap the 2 layers, harden `candidate_audio_ok`, revalidate only the 2 mods. Then: re-review → QC → merge → deploy.
- **Orbit/PBE + techno analysis — report ready, nothing committed at report time:** "Orbit PBE" is TWO mods (Orbit 2.0 and PBE 2.0); techno = 4 mods. (1) Volume/clipping: PBE2 is the worst — median 0.00 dBFS, 38/46 above −6 dB, 22 clipped (TR909BD3 with 1,035 samples at 32,767); Techno −2.81 (9 clipped, TR909HT = 7.23 s clipped pad); TechnoBox mkII −3.42 (TR808HC 3,286, inherited from the 1998 original which is already clipped); Millennium (community) −1.01 (14 clipped); Trancer is the best reference (kick 16,417 = ceiling). (2) Samples in the wrong place: Orbit 2.0 has no real snare (SD1–SD5 are pads/synths), Startup = 2.49 s sub; PBE2 with no real snare/clap/toms/crash/ride, N1–N4 ~10 dB below; Techno with a 7.23 s pad in the tom slot. (3) Harmony: consistent roots (Orbit2 D#, PBE2 G#, Techno F#, Box II G, mkII G#), but synths/pads out of scale and dissonant dual pairs. (4) Duplicates: 43 groups (N1–N4 and SDN1–3 repeat in all; Orbit2 shares 9 808 samples with the (1.x) orbit; the TechnoBox family shares everything) — in the 1998 originals repetition was deliberate. **Decision: KEEP the 1998 originals as they are — do not correct at the source, correct only the 2.0 mods.** Still pending: (2) snares — keep the original character or put real snares?; (3) repeated filler — keep or fill with distinct sounds?; (4) do PBE2 and Millennium enter the correction now?
- **Moving the v1 mods to "Rebirth 1.0" + categorizing by folder:** (1) move the v1 mods to a "Rebirth 1.0" folder; at first they do not appear in the webapp or the installer — **COMPLETED, nothing merged at completion time: 60 mods moved (pure renames, content intact), push confirmed. Regenerated index: 785 mods, 0 `(1.x)`, 0 errors. Discovered: 8 uppercase `.RBM` files explain the 845 vs 837 difference. Impact: 502 songs reference ONLY v1 mods and will fall to the Standard fallback until the deep scan (top: `(1.x) TechnoBox` 111, `(1.x) pbe` 111, `(1.x) orbit` 45); 4,291 songs already have no variant today (4,291 → 4,793). Next: review + QC → merge → deploy.** (2) Review the hard techno ones too — the Black Tie (Elton Matic) harmony run is already reviewing the 200 (harmony + correct slot + volume/clipping). (3) Next update: categorize mods by folder — **proposal ready, nothing implemented or moved at proposal time: categorize by ORIGIN (not by style — style covers only 470/845; origin covers 845/845; style stays as a filter inside the folders). Tree: `Rebirth 1.0/` 60 + `Black Tie (Elton Matic)/` 200 + `DnB - Black Tie/` 250 + `Classics/` 35 + `Community/` 300 = 845. Migration in phases 0–6; the deep scan only enters together with the Rebirth 1.0 exclusion.** Open questions: Q1 right tree?; Q2 `Community` or `Community.Mods`?; Q3 Black Tie (Elton Matic) in 2 subfolders or 450 loose?; Q4 right list of 35 Classics?; Q5 Rebirth 1.0 hidden forever or only at first?; Q6 migration order? For approval before implementing. (4) Adapt Reborn to read and load mods by folder, not all in a single root folder — implementation waits for proposal approval.
- **The ear is everything's final QC:** only listening judges whether the 885 substitutes sound good, whether the 250 DnB mods sound good and whether the demos lift the dancefloor.

## Decides

- D-1: −6 dBFS ceiling per sample, with gain equal to min(1.0, 16384 divided by the peak). A sample clipped at the source is not fixed with gain; it goes for replacement. Black Tie (Elton Matic) strategy. Inherited from `skills/reborn-samples/SKILL.md` D-1.
- D-2: LOW 303 in the demos, 5 to 7 minutes per demo, hard techno 159 to 160 BPM, DnB 170 to 176 varying between demos. Inherited from `skills/reborn-samples/SKILL.md` D-4 and `skills/reborn-musica-eletronica/SKILL.md` D-1.
- D-3: whole-demo loop on (`loop=1`, `loop_start=0`, `loop_end=N*768`), following the shipped looped songs' convention. Without it the engine plays to bar 999 repeating the last pattern.
- D-4: mix v3 (master 100, comp 55, dist 45), measured in the render: drop RMS 0.34 to 0.37, clipping at most 0.21%. If it sounds quiet or loud, adjust only the generator and regenerate.
- D-5: Black Tie (Elton Matic) correction scope: 27 mods (union of the inventory top-10 with the mods with 8 or more clipped, plus the 4 truncated), 192 swaps. 693 clipped slots remain in 173 mods.
- D-6: does a 32,767 peak count as clipped? No, by the current criterion: only 32,768 was swapped. 474 borderline slots await the ear or flat-top analysis.
- D-7: mods with real bass and synth? Today the mod is drums only; melodic bass and synth riffs do not exist in the design (only industrial in the dual slots). Is a variant of mods with bass/synth in the dual and `other` slots wanted, or is the drum kit right as is? Only the owner resolves this.
- D-8: demo destination in the repository plus the final name (`Demo - <mod>.rbs`): RESOLVED — demos in `songs/Black Tie Demos/` in the songs repository.
- D-9: destination of the 27 corrected `.rbm` files: RESOLVED — harmony merged into the mods repository main.
- D-10: are style intruders worth swapping? 121 one-shots from other packs in the wildcard slots were kept by this run; if QC finds any clashing, the swap is trivial (list in the harmony analysis report).
- D-11: **CORRECT SLOT:** each sample in the right slot for its sound type. A sample in the wrong place goes for correction, even if the sample is good. See §1.
- D-12: **Do NOT repeat samples between a batch's mods:** each mod has unique samples; a duplicate between mods goes for replacement. See §4.
- D-13: **Must not blow out + EQUAL volume:** mods must not come out blowing out; sample volume must equal ReBirth and community mod volume. See §4.
- D-14: **Iterate until each step is finished:** do not stop at the first result; each step is iterated until finished, with focus only on the project. See §8.
- D-15: **This skill is the consolidated one:** a single skill with all the information and requirements; deep theory stays in the branch sub-skills, without duplication. If a new rule appears, it enters HERE first, and the branch sub-skill only if it is deep theory.
- D-16: **1998 originals stay as they are:** do not correct at the source; correct only the 2.0 mods (Orbit 2.0, PBE 2.0). The originals' deliberate repetition (N1–N4, SDN1–3) is not a defect.
- D-17: **v1 mods go to the "Rebirth 1.0" folder:** at first they do not appear in the webapp or the installer. Folder change only, content intact. See §10.
- D-18: **Categorize mods by folder:** the next update categorizes by folder, but the categorization form depends on the approved proposal; then Reborn reads and loads mods by folder, not all in a single root folder. See §10.

## What was left out (Decide)

- The count of 339 samples clipped at the source that appears in `skills/reborn-samples/SKILL.md` was superseded by the harmony run's recount: 885 slots, measured by the source peak of all 2,073 distinct AIFFs in the cache. 885 stands.
- Frequency bands per sample type belong to `skills/reborn-samples/SKILL.md`; scales, chords, progressions and track structure belong to `skills/reborn-teoria-musical/SKILL.md`; synthesis, sound design, breaks, automation and mixing belong to `skills/reborn-musica-eletronica/SKILL.md`; tension, drops, euphoria and the energy arc belong to `skills/reborn-psicologia-musical/SKILL.md`. This skill does not repeat their content — it consolidates the RULES.
- It was not verified whether the Reborn engine applies choke between closed and open hihat, how a dual slot's two sounds behave when triggered together, whether the engine applies automatic sidechain between kick and bass, or how automation interacts with the MIX column. Before asserting any of the four, measure in the app or in the code in `crates/orb-engine/src/`. Inherited from `skills/reborn-samples/SKILL.md` and `skills/reborn-musica-eletronica/SKILL.md`.
- It was not verified how the Reborn engine executes section transitions (riser, filter, automation) inside an RBS file, nor which automations the format supports. Before asserting how to automate a build in RBS, check `skills/ia-patterns/SKILL.md` and the engine code. Inherited from `skills/reborn-psicologia-musical/SKILL.md`.
- The sub-skills' working numbers (16-bar build, 32-bar drop, repetition limits) are music-production values, not demo measurements. If a real demo proves another size works better for a style, the demo wins, not the number written here.

## Related skills

- `skills/reborn-samples/SKILL.md` for sample types, harmony rules inside the mod and how to analyze a mod. It is the base; this skill consolidates its rules.
- `skills/reborn-teoria-musical/SKILL.md` for scales, chords, harmony, melody, rhythm, track structure and kit key.
- `skills/reborn-musica-eletronica/SKILL.md` for synthesis, sound design, basslines, kicks, breaks, automation and dancefloor mixing.
- `skills/reborn-psicologia-musical/SKILL.md` for tension and release, energy arc, drops, euphoria and how to lift the dancefloor.
- `skills/ia-estilos/SKILL.md` for the per-style summary (BPM, bass, kick, 303) and the "Devastating bass" section (sub + reese).
- `skills/ia-techno/SKILL.md` for the Techno deep dive (Detroit, Berlin, minimal, dub, industrial, acid; per-slot harmonization).
- `skills/ia-hard-techno/SKILL.md` for the Hard Techno deep dive (schranz, hardgroove, industrial, hardcore; kick as bass + rumble; per-slot harmonization).
- `skills/ia-drum-and-bass/SKILL.md` for the Drum and Bass deep dive (14 substyles of the 250 DnB mods; harmony per substyle; per-slot checklist).
- `skills/ia-patterns/SKILL.md` for the pattern and complete-track generation engine (Markov, Euclidean, scales, GENERATE, ALTER, SHIFT).
- `skills/reborn-timbres/SKILL.md` for the 808, 909 and 707 timbre catalog and the factory values extracted from the Roland plugins.
- `skills/reborn-colecoes/SKILL.md` for the mod and RBS bank repositories and how they are listed in the app.
