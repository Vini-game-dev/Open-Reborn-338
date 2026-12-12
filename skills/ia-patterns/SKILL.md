# ia-patterns — Pattern and FULL TRACK generation engine (Reborn 338)

Generates patterns AND a complete track for the pattern editor (step 6 of the interaction plan) — 303, 808, 909 and sampler. It does not generate only a standalone pattern: it generates the whole track — patterns + their ALTERNATION (order, variation, fills, arrangement).

## Principle: OFFLINE-FIRST

- The base is the LOCAL generator (native Rust and/or Python, no API): it works with no network, no login, no key.
- A free no-login API (e.g. Pollinations text, no key) is only an optional online SUGGESTION, behind an option that is off by default. It is never mandatory.
- Nothing that requires a login or a key. The engine is for standalone and web only — the VST has NO AI (project rule).

## The local generator

- **Markov:** a chain trained on the patterns of the track itself + corpus; generates probable notes/steps, not purely random ones.
- **Euclidean rhythms (Bjorklund):** distributes k hits over n steps — for 808/909 (kick, snare, hats).
- **Scales:** 37 scales (like the ORB-338X GENERATE) + all keys; generated notes are always inside the chosen scale.
- **GENERATE / ALTER / SHIFT (like ORB-338X):** GENERATE writes a new pattern in the scale (down, up, accent, slide, note, with rests); ALTER changes the existing pattern; SHIFT moves it by -2/-1/random/+1/+2 steps. RESET returns to the start; UNDO/REDO walk through the changes.
- **Deterministic seed:** same seed → same pattern. Mandatory for tests.

## Complete track (arrangement), not just a standalone pattern

- The engine generates the WHOLE TRACK: patterns for each instrument + their ALTERNATION — pattern order, variation at each repetition (light ALTER), a fill at the end of 4/8 bars, structure (intro / development / break / ending).
- Output: a chain of patterns (song mode) with variations and fills, ready to play from start to finish.
- Controls: structure, duration (bars), variation density, fill frequency, seed.

## Reference: Meggy (Reborn AI)

- "Reborn AI" takes Meggy as a reference (`gdi-meggy.js`, ApiService, desktop/native builds, evolution plan) — whoever implements the engine reads that reference before designing the integration.
- The local engine (Markov / Euclidean / scales) is the base; Meggy is an architecture/service reference, not a dependency — the generator works without it and without a network.

- `PluginPattern` (303 notes) / drum steps (808/909) / sampler slices. Always valid: 16 steps, notes in scale, values within the instrument's limits.
- Never invents an instrument, mod or parameter outside the pattern.

## Acceptance

- Generates a valid pattern offline (network off) for 303, 808 and 909.
- Same seed, same pattern (fixed-seed test).
- Online suggestion only with the option on and with a network; with no network it falls back to local without error.
