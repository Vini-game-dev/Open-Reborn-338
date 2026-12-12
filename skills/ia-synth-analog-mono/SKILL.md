# ia-synth-analog-mono — Analog mono synths on the TB-303 (Reborn AI)

Recipes to reproduce analog mono synthesizer timbres on the TB-303 — waveform, cutoff, reso, env mod, decay, accent, slide + FX. Each recipe: the original sound → the 303 knobs.

## Minimoog (fat bass)

- Original: 3 saw oscillators, 24 dB filter, round and heavy bass.
- On the 303: SAW waveform, cutoff 30–50%, reso 20–30%, env mod 40%, decay 60–70%, accent on the strong-beat notes, slide between neighboring notes. FX: light drive. Long notes, few per bar.

## Roland SH-101 (acid/clean bass)

- Original: 1 oscillator, acid filter, clean and cutting bass.
- On the 303: SAW waveform (or SQUARE for the hollower sound), cutoff 50–70%, reso 40–60%, env mod 50%, decay 40%, accent on 2–3 steps, short slide. FX: short delay.

## Korg MS-20 (aggressive bass)

- Original: a filter with an aggressive peak, torn sound.
- On the 303: SAW waveform, cutoff 40–60%, reso 70–90% (high peak), env mod 70%, decay 30%, accent on almost every note, long slide. FX: light distortion.

## ARP Odyssey (lead/bass)

- Original: 2 oscillators, bright and present sound.
- On the 303: SQUARE waveform, cutoff 60–80%, reso 30%, env mod 30%, decay 50%, accent on the long notes, little slide. FX: delay.

## How to use

- Choose the recipe (`synth:minimoog`, `synth:sh-101`, `synth:ms-20`, `synth:odyssey`), apply the knobs, generate the pattern in the style (`skills/ia-estilos/SKILL.md`) with the engine (`skills/ia-patterns/SKILL.md`).
