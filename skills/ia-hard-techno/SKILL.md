# Hard Techno — Reborn 338 (substyles, sound design and harmonization)

A Hard Techno deep dive for perfect harmonization. This skill is the Hard Techno branch; the sibling Techno branch is `skills/ia-techno/SKILL.md`. The per-style summary (BPM, bass, kick, 303) stays in `skills/ia-estilos/SKILL.md`; this skill goes deeper into what the summary cannot hold: substyles, the kick as bass, harmony and melody at the extreme, arrangement and the per-slot harmonization checklist. It does not repeat what already exists: sample types and frequencies are in `skills/reborn-samples/SKILL.md`, scales and modes in `skills/reborn-teoria-musical/SKILL.md`, synthesis and mixing in `skills/reborn-musica-eletronica/SKILL.md`, the creation guide in `skills/reborn-criacao-mods-songs/SKILL.md`. Read those skills before building or fixing a hard techno kit.

## How to use this skill

- Before building a hard techno mod, choose the substyle (§1). The substyle decides the BPM, the kick character, whether there is melody, and what may enter the kit. A mod with no declared substyle mixes schranz with hardgroove and has no identity.
- Before swapping a sample for harmony reasons, read the checklist (§6). Each slot has a "fits / does not fit" criterion and what to swap in when it does not fit.
- Demo specs that hold for every hard techno demo: 159–160 BPM, 5–7 minutes, LOW 303. A thin, high 303 is a defect.
- The ear decides last: the RBS demo is the test. If it sounds wrong, this skill says where to look; if it sounds right, it needs to prove nothing.

## 1. Substyles: what changes in the kit

| Substyle | BPM | Origin | Character | What changes in the kit |
|---|---|---|---|---|
| Hard techno (modern) | 145–160 | Roots in 90s European hard; post-2020 warehouse wave (clubs reopening in 2021) | Relentless and industrial: distorted kick + rumble, busy off-beat percussion, metallic atmosphere, rave stabs | Distorted kick that does rhythm AND bass; rumble as harmonic glue; busy syncopated hats; stabs (hoover, siren, acid) as melody; short builds and abrupt drops |
| Schranz | 150–160 (170+ at peak) | Frankfurt, mid-90s; term credited to Chris Liebing (~1994, Omen club); Sven Wittekind | The factory extreme: looped kick, no melody, machine textures, hypnotic repetition | Almost nothing melodic: the saturated looped kick is the track; industrial as texture; no lead or pad; the harmony is the kick tuning and the loop texture |
| Hardgroove | 135–145 | United Kingdom, late 90s; credited to Ben Sims (Hardgroove label, 1996) and Mark Broom; 2020s resurgence | The most danceable hard: tribal groove, rolling percussion, swing back into hard techno | Kick with punch but not crushed; rolling percussion (toms, congas) as lead; swing and syncopation; short funky loops; less distortion, more groove |
| Industrial hard techno | 130–150 | Birmingham (Downwards: Regis, Surgeon) and Berlin | Metal as music: metallic textures, dissonance, abrasive atmosphere | Industrial as the main layer; hard kick; minimal bass; intentional dissonance in the metals; the kick root holds the center |
| Hardcore / gabber (border) | 160–200 | Rotterdam and Amsterdam, early 90s | The extreme: super-distorted tonal kick, maximum speed | Tonal, super-distorted kick; almost nothing beyond kick and percussion; it is the limit of the spectrum — above this it is no longer techno, it is hardcore |
| Hardstyle (neighbor, NOT techno) | 150–160 | Netherlands/Belgium/Italy, late 90s–2000s | Reverse bass, pitched kicks, melodic euphoria | Do NOT confuse: hard techno is kick + rumble (the kick is the bass); hardstyle is kick + reverse bass (the reverse bass is the melody) and euphoric leads. A hard techno mod with hardstyle reverse bass is a style mix |

- Rule: one substyle per mod. Hard techno with a hardgroove kick and a hardstyle lead is a mix of three worlds — the mod loses its identity and the demo gives it away on first listen.
- The border with techno is BPM and kick: below 140 BPM with a clean kick, it is techno (`skills/ia-techno/SKILL.md`). Above 145 BPM with a distorted kick, it is hard techno. Between 140 and 145, the declared substyle decides.

## 2. Sound design: the kick is the bass

### The distorted kick (the center of everything)

- In hard techno, the kick plays two roles: rhythm AND bass. The distorted kick carries the sub along with the pulse. That is why the kick is the mod's most important sound: if the kick is wrong, nothing else matters.
- A hard techno kick is three layers: the attack click (2–4 kHz, short, must survive the distortion), the body (40–120 Hz, the punch) and the long tail (the rumble, the distorted low end that sustains between kicks). Click without body is an empty snap; body without click disappears in the mix; too short a tail removes the weight.
- Distortion is born in the low-end saturation, not in the highs: distorting the click makes the kick harsh without weight. Too much distortion flattens the punch: the kick becomes continuous noise and loses the attack. The test is hearing the click: if the click vanished, you went past the distortion.
- The kick tunes to the kit root note (`skills/reborn-samples/SKILL.md` D-3). A distorted kick out of tune with the sub is the mod's gravest defect: distortion amplifies the mistuning, and the low end becomes mud.
- The mod's 5 kick slots (808 BD + 909 BD1–BD4) must have the same character and compatible tuning. A distorted hard-techno kick with a clean house kick in the same mod is a style mix.

### Rumble: the harmonic glue

- The rumble is the kick's distorted tail, sustained between kicks. It is what gives hard techno its continuous weight: the ear hears the kick as bass because the rumble fills the space between attacks.
- The rumble lives at 40–120 Hz, on the same root note as the kick. Rumble outside the kick's key is low-end dissonance — hard techno's most audible defect.
- Rumble is not reverse bass: hardstyle's reverse bass is a bass that swells after the kick and has its own melody; hard techno's rumble is the kick's own tail, with no melody. A hard techno mod with reverse bass is a mix with hardstyle.
- In mod practice: the rumble is recorded into the kick sample (the long tail). There is no separate rumble slot: the right kick already brings the right rumble.

### Bass: clean sub under the distorted kick

- The clean sub (pure sine, mono, 30–90 Hz, high-cut near 125 Hz) exists under the distorted kick to give the weight the ear feels. But sub and kick cannot occupy the same band at the same instant: bass notes off the kick's beat, short sub when the kick is long, and the −6 dBFS ceiling keeping the sum from clipping (`skills/reborn-musica-eletronica/SKILL.md` §4).
- In schranz, the sub is almost absent as a separate sound: the looped kick already is the bass. A melodic sub in schranz steals the kick's space.
- In hardgroove, the bass is more present and danceable: short syncopated notes, with the percussion groove. The hardgroove bass talks to the toms.

### Reese in hard techno

- The reese (two or more saws detuned by ±25–38 cents, beating against each other, with a notch filter sweeping 200 Hz to 2 kHz) is hard techno's mid bass: it gives the rolling, growling movement over the clean sub.
- Low-cut near 90 Hz so it does not fight the sub; 100–300 ms glide; mono voice; distortion only in the mids. Outside ±25–38 cents of detune, the beating becomes real mistuning.
- The reese tunes to the kit key. An out-of-key reese is the mod's second most audible defect, after the mistuned kick.

### 303: acid, fast and low

- The 303 in hard techno is acid and fast over the kick: short lines with slides and off-beat accents, cutoff rising over the phrase, high resonance.
- In the demos, the 303 is LOW: low notes, contained cutoff, resonance in service of weight. A thin, high 303 is a defect.
- In schranz, the 303 is rare or absent: the kick loop leaves no room for melody. When it comes in, it is a short stab, not a line.
- In hardgroove, the 303 can be funkier (Mixolydian), with short slides and groove.

### Hats, percussion and industrial

- Busy off-beat hats at 6–12 kHz: hard techno percussion is dense and syncopated against the kick. Straight, predictable hats sound like ordinary techno, not hard techno.
- Rolling percussion (toms, congas, rim) is hardgroove's mark: tribal percussion loops over the kick. In modern hard techno, percussion is more metallic and dry.
- Industrial (siren, hoover stab, metal, impact): in hard techno, rave stabs (hoover, siren) are the melody — 1 to 2 per mod, as an accent. In industrial hard techno, metal is the main texture. Too much industrial tires the ear and hides the drums; even in industrial, the metal needs silence around it to hit.

### Synths: stabs, not pads

- Hard techno uses stabs (short percussive chords), not long pads. One stab per mod, in the kit key, with a different role from the riff.
- Long melodic pads belong to melodic techno and trance, not hard techno. A melodic pad in a hard techno mod softens what should be hard.
- In schranz, there is not even a stab: the melody is the kick loop.

## 3. Harmony and melody

### Modes per substyle

- Modern hard techno: Aeolian (serious and stable) and Phrygian (menacing). Phrygian is hard techno's mode: the b2 (semitone above the tonic) is the bite that gives the style its tension.
- Schranz: Aeolian over a single chord (pedal), or no chord at all: the harmony is the kick tuning. The mode matters little because there is almost no melody.
- Hardgroove: Dorian (groovy minor, with the major 6th degree giving brightness) and Mixolydian (major with attitude, for the funky side). Hardgroove is the hard style that accepts major color most.
- Industrial hard techno: Phrygian and Locrian as color (the b2 and b5). The dissonance is intentional — but the kick and sub root hold the center.
- Hardcore/gabber: Aeolian and Phrygian at the extreme; melody, when there is any, is minimal.
- One mode per track and one key per mod and per demo. Changing mode in the middle is modulation and needs a reason; without a reason, it is out of tune.

### Kit key

- The tuning reference is the sub and the kick (`skills/reborn-samples/SKILL.md` D-3, `skills/reborn-teoria-musical/SKILL.md` §8). Every synth, riff and pad tunes to them. In hard techno this is even more critical than in ordinary techno, because kick distortion amplifies any mistuning.
- Prefer F, G, A and C; avoid Eb for bass (the sub disappears in the system) and B upward (the bass loses weight).
- Kick and sub tune to the same root note or its octave. The kick body can be on one note and the sub on another octave of the same note; what cannot happen is the kick in F and the sub in G.

### When dissonance is intentional (and when it is a defect)

- Intentional: the Phrygian b2 as color in the 303 or the metal (resolves right after, or stays as sustained tension in the breakdown); the industrial noise cluster (no defined pitch, so it does not clash with the bass); the 303's chromatic passing note (lasts less than a beat and resolves into the scale note); rave-stab dissonance (the hoover is dissonant by nature — it is the character, not the error).
- Defect: a riff, lead or pad outside the kit key with no resolution; kick out of tune with the sub; rumble outside the kick's key; two leads out of tune with each other; the b2 or tritone sustained in the BASS.
- Low-end rule: in the low end, only the tonic, the fifth and the octave are safe as sustained notes. The minor third and minor seventh pass as short color. The b2, the tritone and the major second sustained in the bass are a defect, not character — even in industrial and schranz. Distortion does not forgive: in the distorted low end, dissonance becomes mud.
- High-end rule: in the highs (303, stabs, metal), dissonance has more freedom, because the ear hears color, not foundation. But the out-of-tune note needs a reason (build tension, breakdown color) and a resolution in sight.

### Intervals to avoid in the bass

- Minor second (b2) against the tonic in the bass: guaranteed mud, worse with distortion. Use the b2 in the 303 or the metal, never in the sub.
- Tritone (b5) sustained in the bass: instability with no center. As a one-beat passing tone, acceptable; sustained, a defect.
- Major second (9th) sustained in the bass: sounds like a tuning error, not a chord extension.
- The bass moves by step (neighboring note) and octave jumps. Large jumps in the bass sound like errors, except the octave.

### The "no melody" rule (schranz)

- In schranz, the absence of melody is the identity, not a lack. A schranz mod with a melodic lead stops being schranz.
- Schranz harmony is: the kick tuning + the loop texture + industrial as color. If those three fit, the mod is harmonious — even with no melodic note at all.
- In harmony verification, a schranz mod with no riff, lead or pad is NOT a defect: it is the substyle. The defect would be an out-of-tune riff or an out-of-style lead.

## 4. Arrangement and energy

- Structure (fixed arc, `skills/reborn-teoria-musical/SKILL.md` §7): intro (8–16 bars), build (8–16), drop (16–32), breakdown (8–16), second build and second drop (the peak, with a new element), outro (8–16). In hard techno, builds are short and drops are abrupt — there is no long gradual development like in melodic techno.
- How the harmony sustains 5–7 minutes at 159–160 BPM without tiring: the harmony barely moves (one chord, one mode, one key). What changes is the filter (cutoff opens in the build, closes in the breakdown), the density (layers come in and out) and the rhythm (the variation is rhythmic, not melodic). At 159 BPM, a 4-note loop holds 6 minutes because the sound around it changes — and because the body has no time to tire of the loop before the next layer comes in.
- Tension and release: tension lives in the short build (riser, snare roll, filter opening) and resolution lives in the abrupt drop (full kick, full rumble, firm tonic). In hard techno, tension is shorter and more intense than in techno: the build does not drag, it explodes.
- The second drop needs a difference the floor notices: a new layer (a stab, an industrial sound, a riff variation), or the kick with different distortion. A second drop identical to the first is repetition, not an arc.
- Per substyle: modern hard techno sustains with density (layers come in and out); schranz sustains with the loop (repetition is the trance); hardgroove sustains with groove (the percussion moves); industrial sustains with texture (the metal comes in and out); hardcore sustains with speed (there is no time to tire).

## 5. References per substyle

- Modern hard techno: the post-2020 warehouse wave (HÖR radio sets, Berlin). Starting point: distorted kick + rumble at 145–160 BPM.
- Schranz: Chris Liebing (the term, ~1994, Omen club, Frankfurt); Sven Wittekind. Starting point: the melody-free kick loop.
- Hardgroove: Ben Sims (Hardgroove label, 1996); Mark Broom. Starting point: tribal, percussive groove.
- Industrial hard techno: Regis, Surgeon (Downwards, Birmingham, 1993). Starting point: the Birmingham metal.
- Hardcore/gabber: the Rotterdam and Amsterdam scene, early 90s. Starting point: the super-distorted tonal kick.
- Reference rule: a reference is direction, not a copy. Listen to the artist to understand the substyle's character; the kit uses the character, not the artist's samples.

## 6. Per-slot harmonization checklist (Hard Techno)

Use this checklist when verifying a hard techno mod. "Fits" is the criterion; "does not fit" is the defect; "swap for" is the fix. The base (frequencies, 46-slot map, −6 dBFS ceiling) is in `skills/reborn-samples/SKILL.md`. In the Black Tie (Elton Matic) run, the 200 mods had 18 bass samples and 120 synth samples in 9,016 samples — and that is the style's character, not a defect: in hard techno, bass and melody come from the 303 and the arrangement, not from the mod.

- Kick (808 BD + 909 BD1–BD4, 5 slots): FITS when all 5 have the same distorted substyle character, the same root (or octave) and an audible click. DOES NOT FIT when a clean house kick sits with a distorted kick, a kick is out of tune with the sub, or a kick has no click (too much distortion). SWAP FOR a distorted kick from the same substyle, same root, with click.
- Sub / bass: FITS when the sub is at 30–90 Hz, mono, on the root note, and does not occupy the same band as the kick at the same instant. DOES NOT FIT when kick and sub disappear together or one swallows the other. SWAP FOR a clean sub on the kit root. In schranz, the absence of a separate sub FITS (the looped kick already is the bass).
- Reese / mid bass: FITS when the reese has the ±25–38 cent beating, low-cut near 90 Hz, 100–300 ms glide and is in the kit key. DOES NOT FIT when the reese is out of key or has no low-cut (fights the sub). SWAP FOR a tuned reese with low-cut.
- Riff (dual slots LC, MC, HC, CL, MA — bassline synth): FITS when the riff is a short distorted bassline synth, in the key of the sub and kick on the same button, at most 4 s. DOES NOT FIT when the riff is out of tune with the tone on the same button, out of style, or too long. SWAP FOR a bassline-synth riff from the same substyle, in the same key. In schranz, the absence of a riff FITS.
- Lead / stab (1 per mod): FITS when there is a single stab/lead, in the kit key, with a different role from the riff (hoover, siren, acid). DOES NOT FIT when there are two leads out of tune with each other or a lead out of key. SWAP FOR a single tuned stab, or remove the second. In schranz, the absence of a lead FITS.
- Pad: FITS when it is rare and short, tuned to the kit key, with the low end cut below 200 Hz. DOES NOT FIT when the pad is melodic and long (softens the hard techno) or is in a different chord from the bass. SWAP FOR a short tuned pad, or remove it. In most hard techno mods, the absence of a pad FITS.
- Industrial (1–2 per mod as an accent; texture in industrial hard techno): FITS when it is a short accent, in the mod's style, with silence around it. DOES NOT FIT when the industrial sound is too long, out of style, or in excess (hides the drums). SWAP FOR a short industrial sound from the same substyle, or remove the excess.
- Dual slots (LT/LC, MT/MC, HT/HC, RS/CL, CP/MA): FITS when both sounds on the same button belong to the same universe (key and style) — e.g. low tom with a bassline-synth riff in the same key. DOES NOT FIT when the second sound is from another style or out of tune with the first. SWAP FOR a second sound from the same substyle and key.
- Hats and percussion: FITS when the hats are busy and off-beat (6–12 kHz) and the percussion fills without stealing the low end. DOES NOT FIT when the hats are straight and predictable (sounds like ordinary techno) or the percussion lives in the kick's band. SWAP FOR hats/percussion from the same substyle, in the right band.

## Decides

- D-1: one substyle per mod. Mixing substyles in the same kit is an identity defect, not variety.
- D-2: the kick is the bass in hard techno. A kick out of tune with the sub is the mod's gravest defect, because distortion amplifies the mistuning.
- D-3: in schranz, the absence of melody is the identity. A schranz mod with no riff, lead or pad is NOT a defect.
- D-4: dissonance in the low end is a defect; in the highs it can be color — as long as it has a reason and a resolution. The b2 and tritone sustained in the bass are always a defect.

## What was left out (Decide)

- The exact BPMs per style and the role of bass, kick and 303 per style are in `skills/ia-estilos/SKILL.md`, not here.
- The frequency bands of each sample type and the 46-slot map are in `skills/reborn-samples/SKILL.md`, not here.
- Synthesis (how to design each sound) and mixing are in `skills/reborn-musica-eletronica/SKILL.md`, not here.
- The techno side of the spectrum (Detroit, Berlin, minimal, dub, industrial, acid) is in `skills/ia-techno/SKILL.md`, not here.
- References are direction, not a copy: no referenced artist's sample enters a mod without a license and a clean origin.
- Hardstyle is a neighbor, not techno: hardstyle reverse bass does not enter a hard techno mod.

## Related skills

- `skills/ia-estilos/SKILL.md` for the BPM, bass, kick and 303 summary per style (the quick map; this skill is the deep dive).
- `skills/ia-techno/SKILL.md` for the techno side of the spectrum (techno below 140 BPM with a clean kick).
- `skills/reborn-samples/SKILL.md` for sample types, the harmony rules inside the mod, the 46-slot map and Decides D-1 to D-4.
- `skills/reborn-teoria-musical/SKILL.md` for scales and modes, chords and progressions, harmony, melody, rhythm and kit key.
- `skills/reborn-musica-eletronica/SKILL.md` for synthesis, sound design (kicks, basses, leads, pads, effects), basslines and mixing.
- `skills/reborn-criacao-mods-songs/SKILL.md` for the practical guide to creating a harmonious mod and its RBS demo, from zero to validation.
