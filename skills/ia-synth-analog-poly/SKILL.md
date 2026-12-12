# ia-synth-analog-poly — Analog poly synths on the TB-303 (Reborn AI)

Recipes to reproduce analog polyphonic synthesizer timbres on the TB-303 (1 voice — approximated with line + filter).

## Roland Juno-106 (soft pad/brass)

- Original: 1 oscillator + chorus, warm and round sound.
- On the 303: SAW waveform, cutoff 40–60%, reso 10–20%, env mod 20%, decay 80–90% (long notes), no strong accent, slide between chord notes. FX: chorus/delay.

## Sequential Prophet-5 (brass/pad)

- Original: 2 oscillators, 24 dB filter, full-bodied brass.
- On the 303: SAW waveform, cutoff 50–70%, reso 20%, env mod 50%, decay 60%, accent on the chord-entry notes, short slide. FX: delay.

## Roland Jupiter-8 (bright pad)

- Original: 2 oscillators, open and bright sound.
- On the 303: SQUARE waveform, cutoff 70–90%, reso 10%, env mod 20%, decay 80%, no accent, long slides. FX: long delay.

## How to use

- The 303 is mono: the poly timbre becomes a LINE (the lowest note or the chord melody) + the filter character. Recipes: `synth:juno-106`, `synth:prophet-5`, `synth:jupiter-8`.
- Combine with the style (`skills/ia-estilos/SKILL.md`) and the engine (`skills/ia-patterns/SKILL.md`).
