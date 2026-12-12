# ia-pattern-standalone — Pattern generator in the standalone (Reborn 338)

Integrates the `skills/ia-patterns/SKILL.md` engine into the standalone app (orb-ui + orb-player).

## Where it goes

- In the pattern editor (step 6: `plugin_editor.rs`, `PluginNote`/`PluginPattern`/`App.plugin_patterns`).
- A "Generate" button in the editor + controls: scale, density, seed, instrument (303/808/909/sampler).
- The generated pattern goes into `App.plugin_patterns` and plays through the slot (`Command::ModuleMidi`); UNDO restores the previous pattern.

## Complete track

- "Generate" has two modes: standalone pattern and COMPLETE TRACK — in complete mode, the engine generates the patterns + the arrangement (order, variation, fills) and builds the track in song mode, ready to play from start to finish.
- Arrangement controls: structure, duration in bars, fill frequency, seed.

## Local vs online

- Local in-process generator (native Rust) — the default, no network.
- Online suggestion (Pollinations text, no key) only behind an option that is off by default; with no network, the button generates locally without error.

## Acceptance

- "Generate" works with the network off and the pattern plays.
- Same seed, same pattern as on the web (for the same engine version).
- UNDO returns to the previous pattern; nothing is saved without the user confirming.
