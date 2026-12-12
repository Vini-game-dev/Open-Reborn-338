# ia-estilos — Electronic music styles (Reborn AI)

Styles the engine (`skills/ia-patterns/SKILL.md`) knows for generating bass lines, bass drum and patterns. Format per style: BPM, bass, kick, 303.

## Acid House / Acid Techno

- BPM 120–135. Bass: a 303 line with long slides and off-beat accents, cutoff rising. Kick: four on the floor. 303: the lead, high resonance.

## House / Deep House

- BPM 120–126. Bass: long, round notes, few notes per bar. Kick: four on the floor + clap on 2 and 4. 303: support, short and discreet lines.

## Tech House

- BPM 122–128. Bass: repetitive groove, short syncopated notes. Kick: four on the floor, open hats on the off-beat. 303: short, percussive riffs.

## Techno / Minimal

- BPM 125–140. Bass: a single repeated note (off-beat) or a minimal line. Kick: four on the floor, heavy. 303: texture/effect, few notes, lots of filter.
- Deep dive: `skills/ia-techno/SKILL.md` (Detroit, Berlin, minimal, dub, industrial and acid substyles; sound design per substyle; harmony and melody; per-slot harmonization checklist).

## Trance / Goa

- BPM 135–150. Bass: a running sixteenth-note sequence (off-beat, "rolling bass"). Kick: four on the floor. 303: fast, hypnotic lines, arpeggio.

## Drum & Bass / Breakbeat

- BPM 170–180 (174). Bass: long deep sub, few notes, reese. Kick: a broken break (not four on the floor). 303: rare; when it comes in, a short aggressive line.
- Deep dive: `skills/ia-drum-and-bass/SKILL.md` — the 14 substyles (Jungle, Liquid, Neurofunk, Ragga Jungle, Jump Up, Rollers, Dancefloor, Deep, Halftime, Techstep, Darkstep, Drumfunk, Atmospheric, Hardstep), sound design, harmony and the per-slot harmonization checklist of the 250 DnB mods.

## Electro

- BPM 110–130. Bass: funk lines with slides and marked accents. Kick: syncopated electro pattern. 303: melodic lines with slides.

## Hard Techno / Hardcore

- BPM 140–160. Bass: distorted, short aggressive notes. Kick: distorted four on the floor. 303: fast acid lines on top.
- Deep dive: `skills/ia-hard-techno/SKILL.md` (hard techno, schranz, hardgroove, industrial hard techno and hardcore/gabber substyles; the kick as bass + rumble; harmony and melody at the extreme; per-slot harmonization checklist).

### Devastating bass (from Drum and Bass)

The devastating weight comes from DnB: two layers. (1) Sub: a clean mono sine on the low notes — felt more than heard, stable level, no stereo effects, ducked under the kick; high-cut ~125 Hz. (2) Mid bass: the character — reese (two or more detuned saws, ±25–38 cents, beating against each other; the beating speeds up as the note rises), with a sweeping notch filter (200 Hz–2 kHz), 100–300 ms glide, mono voice, distortion only in the mids; low-cut ~90 Hz so it does not fight the sub; mono bass below 200 Hz. Origin: Kevin Saunderson, "Just Want Another Chance" (1988, alias Reese). In hard techno (160 BPM): the bass line uses short, aggressive distorted notes over the clean sub — the sub gives the weight, the reese gives the rolling, growling movement, the 303 stays acid on top.

## How the engine uses this

- Each style is a preset of (scale, density, swing, kick pattern, 303 role). The `.exe` creates the prompt with style + BPM + artists of the style (`skills/ia-arquitetura/SKILL.md`).
