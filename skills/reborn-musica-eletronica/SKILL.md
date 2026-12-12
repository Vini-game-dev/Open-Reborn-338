# Electronic Music — Reborn 338 (synthesis, sound design and dancefloor mixing)

Theory applied to electronic music to create PERFECT mods and songs that LIFT THE DANCEFLOOR. This is the electronic-music sub-skill of the Reborn branch: the Samples-and-songs skill set is EXTENSIVE and covers all of music theory, electronic music and music psychology. The other two sub-skills (theory and psychology) live in the same branch. The base is `skills/reborn-samples/SKILL.md`: this skill does not repeat the 46-slot map, each sample type's frequency bands or the mod harmony rules. Read `skills/reborn-samples/SKILL.md` before building any kit.

## Demo specs (they hold for EVERY future RBS demo)

- LOW 303 basslines: the 303 bass in the demos is deep and low, never thin and high. A thin, high 303 in a demo is a defect and goes back for correction.
- 5 to 7 minutes per demo song.
- Hard techno: 159 to 160 BPM.
- DnB: inside the standard (170 to 176; classic jungle 160 to 170), VARYING between demos. Do not fix a single BPM for all of them.

## 1. Synthesis: how sound is born

### Subtractive: the base of almost everything in electronic music

- Start with a harmonically rich oscillator (saw or square) and take away what is extra with a filter. The final sound is what the filter lets through, not what the oscillator generates.
- Saw: bright and full, the raw material of the reese, the lead and the distorted bass. Square: hollow and low, the base of the 303 and the square sub. Sine: pure, no harmonics, the clean sub. Triangle: soft, between sine and square.
- The low-pass filter is electronic music's most important control: cutoff defines how far the sound goes, resonance reinforces the cutoff frequency and creates the screaming peak. Low cutoff with high resonance is the acid sound; open cutoff with low resonance is the full sound.
- The 303's ladder filter is a 4-pole low-pass (24 dB per octave) with a high-pass in the feedback path, in the Open303 model Reborn uses as its base (`skills/reborn-timbres/SKILL.md`, D-2). That high-pass in the feedback is what makes the 303's acid different from an ordinary low-pass: the low end does not vanish when resonance rises, the sound growls instead of sinking.
- Filter envelope: the envelope attack opens the cutoff and the decay closes it. Short filter decay is the bass "pluck"; long decay is the opening sweep. Amplitude envelope: attack defines whether the sound enters dry or soft, decay and sustain define whether it is short or long, release defines the tail.
- LFO: a slow oscillator that moves a parameter in a cycle. LFO on cutoff is wobble; LFO on pitch is vibrato; LFO on volume is tremolo. Tempo-synced LFO rate (1/4, 1/8, 1/16) keeps the movement glued to the groove; a free LFO detunes the movement from the rest of the music.
- Practical rule: one parameter moves at a time. Cutoff moving together with resonance and LFO at the same time becomes directionless noise. Choose the section's main movement and leave the rest still.

### FM: metal and bell

- FM uses one oscillator (modulator) to vibrate another's frequency (carrier). The result has harmonics subtractive synthesis cannot make: bell, metal, hollow bass and cold textures.
- High modulation index is a harsh, metallic sound; low index is almost sine-like. An envelope on the modulator makes the sound start metallic and end round, which is the FM bass and bell trick.
- FM demands exact tuning: a modulator-to-carrier ratio outside a whole number becomes dissonance. A 1:1 ratio is the hollow bass; 2:1 is the bell; 3:1 or more is aggressive metal.
- In the mod, FM serves for industrial sounds, bells, hollow bass and metallic effects. It is not the route for the clean sub or the reese: those are subtractive.

### Wavetable: movement inside the sound

- Wavetable scans a table of waveforms. The position in the table is a parameter that moves with an envelope or LFO, and the sound changes character without changing note.
- It serves for evolving pads, opening leads and basses that change texture over the note. A still position is a static sound; a slow scan is evolution; a fast scan is aggression.
- In the Reborn context, wavetable is a sound-design reference for choosing and designing samples: a good pad or lead sample already carries that evolution recorded. It is not a Reborn engine parameter.

## 2. Sound design: how to create each sound

### Kicks

- A kick is three parts: the attack click (2 to 4 kHz, short), the body (40 to 120 Hz, the punch) and the tail (the low-end decay). Click without body is an empty snap; body without click disappears in the mix.
- Synthesized kick: sine with fast-falling pitch (from 150 Hz to 50 Hz in a few milliseconds) plus a noise click on the attack. A fast pitch envelope is punch; a slow pitch envelope is round bass.
- Layered kick: sub layer (pure sine, the weight), body layer (the punch at 100 Hz) and click layer (short noise). Each layer has its role and its band; a layer with no role is a spare layer. Layering and distortion detail in section 4.
- Hard techno kick: distorted, with a long tail and saturated body. Distortion is born in the low-end saturation, not in the highs: distorting the click makes the kick harsh without weight.

### Basses

- Clean sub: pure sine, mono, 30 to 90 Hz, stable level, no stereo and high-cut near 125 Hz. It is the weight you feel. Any harmonic above that is another sound, not sub.
- Reese: two or more saws detuned by ±25 to 38 cents, beating against each other, with a notch filter sweeping 200 Hz to 2 kHz. The beating is the character; outside ±25 to 38 cents it becomes mistuning. Low-cut near 90 Hz so it does not fight the sub, 100 to 300 ms glide, mono voice, distortion only in the mids. Full detail in `skills/ia-estilos/SKILL.md`, "Devastating bass" section.
- Acid 303: square or saw, contained cutoff, resonance in service of weight, slides tying the notes and accents marking the groove. In the demos the 303 is LOW: low notes, cutoff not opening into the highs. A thin, high 303 is a defect.
- Mid bass: the character between sub and lead. Lives from 90 Hz up, with midrange distortion and a moving filter. It is the sound the listener remembers from the bass when the sub only weighs.

### Leads

- One lead per mod. Wide band, 200 Hz to 5 kHz, almost always mono and with presence in the mids. A lead is a melody that sticks in the head: few notes, short phrase, repetition with variation.
- A good lead has a defined attack and a release short enough not to smear the next note. Reverb on the lead is seasoning, not a bath: too much reverb pushes the lead away from the dancefloor.
- Two leads out of tune with each other become dissonance. If the mod needs two melodic sounds, one is the lead and the other is a riff or pad, in a different role.

### Pads

- Harmonic cushion: long notes, wide soft band, slow attack and long release. The pad fills the background and gives the section its key.
- A pad out of tune with the bass or the lead is the easiest dissonance to hear in a mod. Tune the pad to the kit root note before anything else.
- A stereo pad is allowed and desired, because it lives above 200 Hz. The pad's low end cuts below 200 Hz so it does not dirty the sub.

### Effects

- Riser: a sound that rises in pitch, volume or cutoff and announces the fill. Lasts 1 to 4 bars and ends at the impact.
- Downlifter: the opposite, it descends and empties into the break.
- Impact: a low thud with a long tail that marks the section entry. One impact per section entry is enough.
- Sting and industrial sound: a short accent, not a base. One or two per mod; too much industrial tires the ear and hides the drums.
- In the RBS demo, a transition effect comes in once per section, never in a loop. A looped effect becomes rhythm and loses its function.

## 3. Basslines: the bass that carries the dancefloor

- The bass has two layers with separate roles: the sub gives the weight and the mid bass (reese or 303) gives the character and movement. A single layer doing both roles sounds thin or dirty.
- Sub: long, few notes, on the key root, clean mono sine. The sub does not play a complicated melody: it sustains. A sub note changing every sixteenth becomes low-end blur.
- Reese: notes with glide, the notch sweeping slowly, the saws' beating giving the rolling movement. The reese is DnB and jungle bass: few notes, lots of internal movement.
- Acid 303: short notes with slides tying some together, off-beat accents, cutoff rising over the phrase. The 303 phrase breathes: cutoff rises at the phrase's end, returns contained at the next phrase's start.
- Non-negotiable demo rule: LOW 303. Low notes, contained cutoff, resonance in service of weight. A high, thin 303 in a demo goes back for correction, in hard techno and in DnB.
- The bass tunes by the kit root note (`skills/reborn-samples/SKILL.md`, D-3). Riff, lead and pad tune by the bass, never the other way around.
- Hard techno bass (159 to 160 BPM): short aggressive distorted notes over the clean sub. The sub weighs, the mid bass growls, the acid 303 comes in on top, low.
- DnB bass (170 to 176, varying between demos): long deep sub with few notes, reese as mid bass. The space between bass notes is what lets the break breathe.
- Techno and minimal bass: a single repeated off-beat note or a minimal line. Less note, more weight.
- Trance and goa bass: running off-beat sixteenths, the "rolling bass". Running bass asks for a stable sub underneath, otherwise the low end becomes blur.

## 4. Kicks: the pulse and the fight with the bass

- The kick is the pulse: everything else in the mod organizes around it. If the kick, snare and sub trio does not sound good alone, no synth saves the mod.
- Four-on-the-floor kick: one kick per beat, even and firm. It is the pulse of hard techno, techno, house and trance. Regularity is the strength: kick variation on four on the floor is the exception, not the rule.
- Layering: sub (pure sine), body (punch at 100 Hz) and click (short noise at 2 to 4 kHz). The layers sum in the same time band, each in its piece of the spectrum. Two layers fighting at the same frequency cancel each other instead of summing.
- Distortion in hard techno: the distorted kick is low-end saturation with a long tail. Too much distortion flattens the punch: the kick becomes continuous noise and loses the attack. The test is hearing the click: if the click vanished, you went past the distortion.
- Kick and bass do not fight in the same band: clean sub at 30 to 90 Hz, mid bass with low-cut near 90 Hz, kick with its body at 40 to 120 Hz. When both play together at the same instant, one of them loses.
- Ducking and sidechain: the bass dips at the kick's instant and returns right after. It is what lets the kick punch and the bass weigh at the same time. Without ducking, kick and sub sum and the low end clips or disappears.
- In Reborn, ducking between kick and bass is an arrangement and sample-choice decision: bass notes off the kick's beat, short sub when the kick is long, and the minus 6 dBFS ceiling per sample (`skills/reborn-samples/SKILL.md`, D-1) keeping the sum from clipping. Before asserting that the engine applies automatic sidechain, measure in the app or the code.
- DnB kick: not four on the floor. The kick comes into the break, syncopated, and shares the pulse with the snare. A DnB kick is dry and short, so it does not smear the break.

## 5. Breaks: the chopped breakbeat (jungle and DnB)

- A break is an acoustic drum loop chopped and rearranged. The original break gives the swing and character; the cut gives the new energy.
- Cutting the break: divide the loop into slices per hit (kick, snare, hat) and reorder the slices. The new order keeps the original's swing and changes the rhythmic design.
- Cut rules: the break's snare stays in its place (2 and 4 of the bar) or the break loses the floor. The rearranged kick comes into the spaces between snares. Chopped hats mark the sixteenths and give the feeling of speed.
- The snare is the sound that defines the break in DnB: dry, present, on the off-beat. A break with no defined snare is a break with no face.
- The snare's role in the break: it answers the kick and marks the bar's return. In jungle, the snare chopped in short bursts is what speeds the music up without changing the BPM.
- Break and sub go together: a broken break asks for a long sub with few notes. A running sub over a chopped break becomes low-end blur.
- In the mod, the break lives in the drum slots (snares, hats, percussion) and the 5 dual slots take the stabs and riffs that answer the break. The slot map is in `skills/reborn-samples/SKILL.md`.
- Speed: DnB 170 to 176 BPM varying between demos, classic jungle 160 to 170. A break chopped at 174 BPM sounds fast because the slices are short, not because the BPM rose.

## 6. Automation: the movement that lifts the dancefloor

- Automation is a parameter changing over time: cutoff rising, resonance opening, volume growing, filter sweeping. Without automation the music is static; with too much automation it has no direction.
- Filter sweeps: electronic music's most important movement. Cutoff rising over 4 to 8 bars and opening at the fill is what lifts the dancefloor. Cutoff descending empties into the break. One sweep per section is enough; two sweeps together fight.
- Parameter automation in Reborn: recorded control movements live in the TRAK track, and the recorded control returns to the track's automation at the end of the recorded stretch. Tempo is global to the song and has no tempo automation. Verified in the code in `crates/orb-engine/src/song.rs` and `crates/orb-engine/src/compare.rs`.
- How automation creates movement: it turns a still sound into a traveling sound. A bass with a still cutoff is a bass; the same bass with cutoff rising over 8 bars is a climb. Automation is the section's arc.
- Where to automate: 303 cutoff, resonance, section volume, pad filter opening, reverb decay. One parameter at a time, with a clear start and end.
- Where not to automate: sub tuning, kick level, BPM. A sub that changes tuning detunes the kit; a kick that changes level loses the pulse; a tempo that changes mid-track breaks the DJ.
- Automation and MIX: Reborn's MIX column controls the per-step level on the machines. Before asserting how automation interacts with the MIX column, measure in the app or the code.
- In the demo, automation marks the structure: intro with filter closed, development opening, break emptying, ending closing. Someone listening to the demo without looking at the screen must feel where they are in the music from the automation alone.

## 7. Dancefloor mixing: the sound that works on a big system

- Frequency separation: each sound has its band and does not invade another's. Kick and sub in the low end, snare and clap in the mids, hats and cymbals in the highs, lead in the upper mids. Two sounds in the same band at the same time is a fight, and the fight is resolved by removing one of them, not by raising both volumes.
- Mono low end below 200 Hz: kick, sub and reese in mono. Stereo only above 200 Hz, in hats, pads and effects. Stereo low end disappears in mono and disappears on the dancefloor, which is mono on most systems.
- Minus 6 dBFS ceiling per sample, with gain equal to min(1.0, 16384 divided by the peak). A sample already below minus 6 dBFS is not touched. The ceiling keeps the sum of sounds from clipping, but does not undo distortion recorded at the source: a sample clipped at the source goes for replacement, not gain adjustment. (`skills/reborn-samples/SKILL.md`, D-1.)
- Loudness: the demo must sound strong without clipping. Volume comes from the controlled sum of sounds, not from one sound at maximum. If a sound needs to be at maximum to appear, the problem is frequency separation, not volume.
- Headroom: leave space at the top. The sum of kick, sub, snare and hats at the same instant is the music's peak; if each is already near the ceiling, the sum clips. The per-sample ceiling exists for this.
- DJ-minded arrangement: intro with few elements for mixing in, main section with everything, break with room to breathe, outro with few elements for mixing out. A 5 to 7 minute demo has an intro and outro of at least 16 bars each.
- Dancefloor-minded arrangement: energy rises and falls in arcs. Long climb, short peak, break, climb again. A peak all the time is not a peak, it is fatigue. Silence and the space between sounds are part of the music.
- Dancefloor test: listen to the demo at low volume and in mono. If kick and bass disappear at low volume, the low end is weak. If the sound disappears in mono, the low end is stereo. Both defects are fixed in frequency separation, not in volume.

## 8. How to build a cohesive electronic mod and its demo

- Build the kick, snare and sub trio first. If the trio does not sound good alone, no synth saves the mod. The trio is the test: listen to just the three for 16 bars and decide whether the mod has a center.
- Then hats and percussion come in: closed hihat marking the sixteenths, open on the off-beat, percussion filling the holes between kick and snare without stealing the low end.
- Then the character bass: reese or 303, tuned to the kit root note, with low-cut near 90 Hz when it is mid bass so it does not fight the sub.
- Then riffs and effects: bassline synth riffs, stabs and industrial sounds only in the 5 dual slots (LC, MC, HC, CL, MA), at most 4 seconds per riff, in the key of the sub and kick on the same button.
- Last, the lead and pad, if the style asks: one lead per mod, pad tuned to the bass, both in different roles.
- Style coherence: all samples belong to the mod's declared style. A distorted hard-techno kick with an acoustic jazz snare, or a DnB sub with house hats, leave the mod with no identity. Consult `skills/ia-estilos/SKILL.md` before building the kit: each style defines BPM, bass role, kick pattern and 303 role.
- The RBS demo: 5 to 7 minutes, hard techno 159 to 160 BPM, DnB 170 to 176 varying between demos. Structure intro, development, break, ending, with automation marking each section and transition effects once per section.
- The demo is the mod's test: listen to the demo and note what sounds wrong before opening any file. An out-of-tune sample, a kick with no punch, fighting low end, mixed style: everything shows on the demo's first listen.
- Timbre catalog: the machines' factory values (808, 909, 707) and the 303 presets are in `skills/reborn-timbres/SKILL.md`. Use the presets as a starting point and adjust for the style, instead of starting from zero.
- The generation engine (`skills/ia-patterns/SKILL.md`) generates patterns and the complete track offline: Markov, Euclidean rhythms, 37 scales, GENERATE, ALTER and SHIFT, with a deterministic seed. The engine generates the skeleton; the ear and this skill decide whether the result lifts the dancefloor.

## Decides

- D-1: demo specs: LOW 303, 5 to 7 minutes per demo, hard techno 159 to 160 BPM, DnB 170 to 176 varying between demos.
- D-2: the sub is a clean mono sine at 30 to 90 Hz, and the reese uses saws detuned by ±25 to 38 cents with a notch sweeping 200 Hz to 2 kHz. Values inherited from `skills/reborn-samples/SKILL.md` and `skills/ia-estilos/SKILL.md`, "Devastating bass" section.
- D-3: recorded automation lives in the TRAK track and the control returns to the track's automation at the end of the recorded stretch; tempo is global and has no automation. Verified in the code in `crates/orb-engine/src/song.rs` and `crates/orb-engine/src/compare.rs`.
- D-4: minus 6 dBFS ceiling per sample, with gain equal to min(1.0, 16384 divided by the peak). Inherited from `skills/reborn-samples/SKILL.md`, D-1, Black Tie (Elton Matic) strategy.

## What was left out (Decide)

- This skill's frequency bands are typical music-production values, not measurements of a specific sample bank. If a real sample measures outside its type's typical band, the measurement wins, not the band written here.
- It was not verified how automation interacts with Reborn's MIX column, nor whether the engine applies automatic sidechain between kick and bass. Before asserting either, measure in the app or in the code in `crates/orb-engine/src/`.
- It was not verified whether the Reborn engine applies choke between closed and open hihat, nor how a dual slot's two sounds behave when triggered together. Before asserting either, measure in the app or in the code in `crates/orb-engine/src/samples.rs`. Inherited from `skills/reborn-samples/SKILL.md`.
- The FM details (modulation ratios) and wavetable are general synthesis theory, not Reborn engine parameters. They serve to choose and design samples, not to adjust the engine.

## Related skills

- `skills/reborn-samples/SKILL.md` for sample types, mod harmony rules, the 46-slot map and how to analyze a mod. It is the base; this skill does not repeat what is there.
- `skills/ia-estilos/SKILL.md` for BPM and the role of bass, kick and 303 in each style, including the "Devastating bass" section on sub and reese.
- `skills/reborn-timbres/SKILL.md` for the 808, 909 and 707 timbre catalog, the 303 factory presets and the values extracted from the Roland plugins.
- `skills/ia-patterns/SKILL.md` for the pattern and complete-track generation engine (Markov, Euclidean, scales, GENERATE, ALTER, SHIFT).

- `skills/reborn-criacao-mods-songs/SKILL.md` for the practical guide to creating a harmonious mod and its RBS demo, from zero to validation (uses this skill as its base).
