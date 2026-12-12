# ia-303-completa — The complete TB-303 (Reborn AI)

Everything about the TB-303 for the engine to generate and the user to program: synthesis, sequencer and musical notation.

## Synthesis (the sound)

- Oscillator: saw or square, 1 voice, mono.
- Filter: 18 dB/octave low-pass with resonance (CUTOFF = brightness, RESO = filter peak, the acid "scream").
- Envelope: ENV MOD (how much the envelope opens the filter), DECAY (fall time).
- ACCENT: an accented note — more volume, filter more open, shorter decay. SLIDE: ties two notes together (portamento, no new attack).

## Sequencer (the pattern)

- 16 steps per pattern; each step has: note (pitch), gate (plays or rests), accent (yes/no), slide (ties into the next).
- Pattern banks; each pattern has its own patch (TUNING, CUTOFF, RESO, ENV MOD, DECAY, ACCENT, WAVEFORM).
- Notes: 6 octaves (C0–C6 in the Roland software); the classic 303 covers ~C2–C5.

## Musical notation (how to read and write it)

- Note = letter + octave: `C2 D2 D#2 E2 F2 G2 A2 B2 C3` (sharp `#`, flat `b`).
- Step = position 1–16; `-` = rest (gate off); `>` after the note = accent; `~` after the note = slide to the next.
- Example (minor acid, 16 steps): `C2 - D#2 > F2 ~ G2 - D#2 - C2 > D#2 - F2 ~ G2 - A#2 -`
- Useful scales: natural minor (C D D# F G G# A#), minor pentatonic (C D# F G A#), Dorian, Phrygian (acid sound).
- Golden rules of acid: slides on the off-beats, accents on the strong beat, cutoff rising over the track, few different notes (3–5) with lots of filter.

## Classic programming

- Start with 3–5 notes from the minor scale; place slides between neighboring notes; accent 2–3 steps per bar.
- Vary only the filter (CUTOFF/RESO) between repetitions — the pattern can stay the same, the sound changes.
