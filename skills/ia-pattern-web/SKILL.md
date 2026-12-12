# ia-pattern-web — Pattern generator on the web (Reborn 338)

Integrates the `skills/ia-patterns/SKILL.md` engine into the web app (orb-web, wasm).

## Where it goes

- The same Rust core as the standalone, compiled to wasm — the same "Generate" button in the pattern editor, the same controls (scale, density, seed).
- Runs in the browser, with no server of its own.

## Complete track

- "Generate" has two modes: standalone pattern and COMPLETE TRACK — in complete mode, the engine generates the patterns + the arrangement (order, variation, fills) and builds the track in song mode, ready to play from start to finish.
- Arrangement controls: structure, duration in bars, fill frequency, seed.

## Local vs online

- Offline-first: generates locally in wasm, with no network. Works with the network off (test with the browser offline).
- Online suggestion (Pollinations text, no key) only with the option on and with a network; with no network, it falls back to local without error.
- Mind the wasm size: the engine must not inflate the bundle beyond the web build budget.

## Acceptance

- "Generate" works with the browser offline.
- Same seed, same pattern as in the standalone.
- No regression in the web app's loading time.
