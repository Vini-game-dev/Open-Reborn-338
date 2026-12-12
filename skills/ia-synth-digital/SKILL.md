# ia-synth-digital — Digital/FM synths on the TB-303 (Reborn AI)

Recipes to reproduce digital and FM timbres on the TB-303.

## Yamaha DX7 (FM bass / e.piano)

- Original: 6-operator FM — FM bass (firm, with a metallic attack) and e.piano.
- On the 303 (FM bass): SQUARE waveform, cutoff 50–70%, reso 30–40%, env mod 60%, decay 30–40% (short attack), accent on the beat notes, no slide. FX: no distortion.
- On the 303 (e.piano): SAW waveform, cutoff 60%, reso 10%, env mod 10%, decay 90%, no accent, long slide. FX: delay.

## Wavetable (PPG Wave / Waldorf)

- Original: wavetable scanning, a sound in motion.
- On the 303: SAW waveform, cutoff sweeping 30→80% over the track (automation), reso 40%, env mod 50%, decay 60%, rhythmic accent, medium slide. FX: delay.

## How to use

- Recipes: `synth:dx7-bass`, `synth:dx7-epiano`, `synth:wavetable`.
- The digital character comes from the short envelope + fixed cutoff; the movement comes from cutoff automation (not from the oscillator).
