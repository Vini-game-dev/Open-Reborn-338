# Samples — Reborn 338 (sample types and harmony inside a mod)

Reference for analyzing and fixing `.rbm` mods and for creating RBS demos of each mod. A mod is a complete kit of 46 samples that must sound like a single instrument, not like 46 loose files. This skill is the base of that analysis: create an RBS demo for each mod, analyze each mod and understand each sample type.

## Sample types: what each one does and where it lives

- Kick: the music's pulse. Lives at 40 to 120 Hz, with the attack (the "click") at 2 to 4 kHz. In hard techno and DnB it marks the beat and carries the weight; everything else in the mod organizes around it.

- Sub bass: the weight that is felt more than heard. Clean mono sine at 30 to 90 Hz, stable level, no stereo effects and high-cut near 125 Hz. It never shares the band with the kick.

- Snare: the snap on the off-beat. Body at 150 to 250 Hz plus noise at 2 to 5 kHz. In DnB it is the sound that defines the break; in hard techno it shares 2 and 4 with the clap.

- Closed hihat: the music's clock. Short metallic noise at 6 to 12 kHz, marks sixteenths and gives the feeling of speed. It never fights the kick because it lives in the highs.

- Open hihat: the same metal as the closed one, with a long decay. Comes in on the off-beat and in fills. If the open hat is too long, it dirties the next closed hat; in the mod, a short open hat fits the closed one.

- Clap: layered handclaps, body at 1 to 2 kHz plus noise. Reinforces 2 and 4 together with the snare or in its place. Clap and snare in the same mod need different character, otherwise one swallows the other.

- Percussion (rim, cowbell, maraca, conga, toms): the rhythmic spice. Toms live at 100 to 400 Hz depending on size; rim and cowbell at 800 Hz to 2 kHz; shaker and maraca at 5 to 10 kHz. They fill the holes between kick and snare without stealing the low end.

- Cymbal (crash and ride): brightness and section marking. Crash at 5 to 10 kHz with long decay marks a fill; ride at 3 to 8 kHz marks the pulse at high tempos. One crash per mod is enough; two different crashes fight.

- Mid bass (reese and mid bass): the low end's character. The reese is two or more detuned saws beating against each other, with a notch filter sweeping 200 Hz to 2 kHz. It lives above the sub, from 90 Hz up, and gives the rolling, growling movement. Full detail in `skills/ia-estilos/SKILL.md`, "Devastating bass" section.

- Synth lead: the melody that sticks in the head. Wide band, 200 Hz to 5 kHz, almost always mono and with presence in the mids. One lead per mod; two leads out of tune with each other become dissonance.

- Synth pad: the harmonic cushion. Long notes, wide soft band, fills the background. A pad out of tune with the bass or the lead is the easiest dissonance to hear in a mod.

- Bassline synth riff: a short repetitive low-synth phrase, used as melodic bass. Lives at 60 to 500 Hz and must be in the same key as the sub and kick.

- 303 bassline: in the demos, the 303 plays the deep, low bass, not the thin highs. The 303 is the demo's low character: low notes, contained cutoff, resonance in service of weight. A thin, high 303 in the demos is a defect, not a style. Holds for hard techno and DnB.

- Industrial: metallic noise, impact, siren, machine sound. Wide, harsh band, used as an accent, not as a base. One or two per mod; too much industrial tires the ear and hides the drums.

- Effects (riser, downlifter, impact, sting): transition sounds, not rhythm sounds. They mark section entries and exits. In the RBS demo they come in once per section, never in a loop.

- Startup: the short sample that plays when the mod loads. Must be short (up to 0.5 s) and representative of the kit's character, never a loop or a long sound.

## Harmony rules: what makes sounds fit together

- Separate the frequencies before anything else. Kick and sub never occupy the same band at the same time: clean sub at 30 to 90 Hz, mid bass with low-cut near 90 Hz, kick with its body at 40 to 120 Hz. When two low sounds play together, one of them loses or both disappear.

- Tune synth and bass to the same key. Riff, lead, pad and reese must share the kit root note. The reese uses deliberately detuned saws, 25 to 38 cents to each side, and that beating is its character; detune outside that range becomes real mistuning.

- Keep the low end mono below 200 Hz. Kick, sub and reese in mono; stereo only above 200 Hz, in hats, pads and effects. Stereo low end disappears in mono and on a dancefloor.

- Respect style coherence inside the mod. Do not mix samples from incompatible styles in the same kit: a distorted hard-techno kick with an acoustic jazz snare, or a DnB sub with house hats, leave the mod with no identity. Each style has its kit, and the RBS demo reveals the mix on first listen.

- Apply the per-sample dynamics ceiling. Each sample has a maximum peak of minus 6 dBFS, with gain equal to min(1.0, 16384 divided by the peak). A sample already below minus 6 dBFS is not touched. The ceiling keeps the sum of sounds from clipping, but does not undo distortion recorded at the source.

- Give each sample a role and hold it to that role in the demo. Kick pulses, snare answers, hats mark the time, bass gives the weight, synth gives the melody. A sample with no clear role is a spare sample, and a mod with spare samples sounds random.

## What makes a mod random or dissonant

- Kick and bass in the same band: both disappear or one swallows the other, and the low end loses definition.

- Synth out of tune with the rest of the kit: riff, lead or pad outside the bass key. It is a mod's most audible defect and the first the RBS demo gives away.

- A mix of incompatible styles: samples from two worlds in the same kit, with no dominant style.

- Samples clipped at the source: the peak hit 0 dBFS in recording and the wave was cut. Lowering the gain makes the sample quieter, but the recorded distortion stays. In the Black Tie (Elton Matic) run, 339 samples clipped at the source; the fix is replacing the sample, not just lowering the gain.

- Dual slots with sounds that make no sense together: both sounds on the same button must belong to the same universe. A low tom with a high synth riff on the same button sounds like an assembly error.

- Too many sounds in the same band: two snares, two claps or two leads with similar character fight each other and neither stands out.

- No reference sound: a mod with no strong kick, no sub or no defined snare has no center, and the demo sounds empty even with 46 samples.

## How to choose samples for a mod by style

- Consult `skills/ia-estilos/SKILL.md` before building the kit. Each style defines BPM, bass role, kick pattern and 303 role; the mod must serve that style, not the other way around.

- Hard techno, 140 to 160 BPM: distorted heavy four-on-the-floor kick, bass with short aggressive notes over the clean sub, fast acid 303 on top. Closed hats in sixteenths, clap on 2 and 4, industrial as an accent. Riffs in the dual slots: distorted bassline synth, short and in the sub's key.

- Drum and Bass and Jungle, 160 to 180 BPM (174 reference): long deep sub with few notes, reese as mid bass, broken break instead of four on the floor, dry present snare. The 303 is rare; when it comes in, it is a short aggressive line. Riffs in the dual slots: short reese, synth stab or dry industrial sound, always with low-cut near 90 Hz. Substyle deep dive (14 substyles, harmony, per-slot checklist): `skills/ia-drum-and-bass/SKILL.md`.

- Techno and minimal, 125 to 140 BPM: heavy four-on-the-floor kick, single repeated off-beat bass note or minimal line, 303 as texture with few notes and lots of filter. Little industrial, no melodic lead.

- Acid house and acid techno, 120 to 135 BPM: 303 as lead with long slides, high resonance and rising cutoff; the bass is the 303 itself. Round four-on-the-floor kick, discreet hats.

- House and deep house, 120 to 126 BPM: bass with long round notes, few notes per bar, clap on 2 and 4. Soft, warm samples; nothing distorted.

- Trance and goa, 135 to 150 BPM: running off-beat sixteenth bass, four-on-the-floor kick, 303 in fast hypnotic lines. Pads come in as a cushion, tuned to the bass.

- In any style, build the kick, snare and sub trio first. If the trio does not sound good alone, no synth saves the mod. Then hats and percussion come in, and only at the end riffs and effects.

## The 46-slot map and the 5 dual slots

- The `.rbm` mod has 46 slots: 1 Startup plus 24 from the TR-808 plus 21 from the TR-909. The loader is in `crates/orb-engine/src/samples.rs`.

- Startup: `Startup.aif`, a short sample up to 0.5 s.

- TR-808, 24 slots: BD (kick), CB (cowbell), CH (closed hihat), CL (dual slot), CP (clap), CY (cymbal), HC (dual slot), HT (high tom), LC (dual slot), LT (low tom), MA (dual slot), MC (dual slot), MT (mid tom), N1 and N2 (other), N3 and N4 (percussion), OH (open hihat), RS (rim), SD1 to SD5 (snares).

- TR-909, 21 slots: BD1 to BD4 (kicks), CCY (crash), CHH (closed hihat), HC (clap), HT, LT and MT (toms), OHH (open hihat), RCY (ride), RS (rim), SD1 to SD5 (snares) and SDN1 to SDN3 (snares with noise).

- The 5 dual slots are buttons that hold two sounds, all on the 808: LT with LC, MT with MC, HT with HC, RS with CL and CP with MA. The first sound is the drum; the second sound (LC, MC, HC, CL, MA) is where the non-drums go: bassline synth riffs, stabs, industrial sounds and short effects.

- Dual-slot rule: both sounds on the same button must match in key and style, because the musician can trigger one or the other in the same place in the pattern. A riff out of tune with the tom on the same button is guaranteed dissonance.

- Riff rule: a riff sample is at most 4 seconds. A long loop does not fit the slot and is not a one-shot.

- Kick rule: the mod has 5 kick slots (808 BD plus 909 BD1 to BD4). All 5 must have the same style character and compatible tuning; a hard techno kick with a house kick in the same mod is a style mix.

- Snare rule: the mod has 13 snare slots (808 SD1 to SD5 plus 909 SD1 to SD5 and SDN1 to SDN3). There is no need to fill them all with different snares; repeated slots with the same snare or subtle variations sound more cohesive than 13 unrelated snares.

## How to analyze a mod with this skill

- Listen to the mod's RBS demo and note what sounds wrong before opening any file. The demo is the test; file analysis only confirms what the ear already found.

- Check each sample against the slot map: is the sound in the slot the type the slot expects, or is it an intruder?

- Measure each sample's peak and check the minus 6 dBFS ceiling. Mark every sample peaking at 0 dBFS as clipped at the source; that sample goes for replacement, not gain adjustment.

- Check synth and riff tuning against the kit root note. An out-of-tune riff is a defect, not character, except the reese's 25 to 38 cent beating.

- Check style coherence: do all samples belong to the mod's declared style, or are there intruders from another style?

- Record each defect with slot, sample and reason, and propose the fix: replace the sample, lower the gain, retune or remove. A fix with no recorded reason does not enter the mod.

## Decides

- D-1: minus 6 dBFS ceiling per sample, with gain equal to min(1.0, 16384 divided by the peak). Black Tie (Elton Matic) strategy. A sample clipped at the source is not fixed with gain; it goes for replacement.

- D-2: riffs and non-drums only in the 5 dual slots (LC, MC, HC, CL, MA). The other drum slots receive drums.

- D-3: the kit tuning reference is the sub and the kick. Every synth and riff in the mod tunes to them.

- D-4: LOW 303 basslines in the demos. The 303 bass must be deep and low, never thin and high. A high 303 in a demo is a defect and goes back for correction.

## What was left out (Decide)

- This skill's frequency bands are typical music-production values, not measurements of a specific sample bank. If a real sample measures outside its type's typical band, the measurement wins, not the band written here.

- It was not verified whether the Reborn engine applies choke between closed and open hihat, nor how a dual slot's two sounds behave when triggered together. Before asserting either, measure in the app or in the code in `crates/orb-engine/src/samples.rs`.

- The count of 339 samples clipped at the source came from the Black Tie (Elton Matic) correction run and was not recounted here. The recount is left for the analysis of the 200 mods.

- The other demo specs (5 to 7 minutes per demo, hard techno 159 to 160 BPM, DnB 170 to 176 varying between demos) do not enter this skill. They belong to the mod-and-song creation skill and the demo work.

## Related skills

- `skills/reborn-timbres/SKILL.md` for the 808, 909 and 707 timbre catalog and the factory values extracted from the Roland plugins.

- `skills/ia-estilos/SKILL.md` for BPM and the role of bass, kick and 303 in each style, including the "Devastating bass" section on sub and reese.
- `skills/ia-techno/SKILL.md` and `skills/ia-hard-techno/SKILL.md` for the Techno and Hard Techno deep dives (substyles, sound design, harmony and melody, per-slot harmonization checklist) — read before swapping any techno/hard techno mod sample for harmony reasons.

- `skills/reborn-colecoes/SKILL.md` for the mod and RBS bank repositories and how they are listed in the app.

- `skills/reborn-criacao-mods-songs/SKILL.md` for the practical guide to creating a harmonious mod and its RBS demo, from zero to validation (uses this skill as its base).
