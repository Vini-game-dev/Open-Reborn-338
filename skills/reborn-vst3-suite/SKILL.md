# VST3 plugin suite — Reborn 338

The suite of 5 VST3 plugins: the full rack + one plugin per instrument, all in a single installer. Full plan in `memory/vst-plugin-suite-plano.md` (queue item 13). **State: plan, nothing implemented.**

## The 5 products (one installer)

| Plugin (bundle) | Class ID | What is inside |
|---|---|---|
| **Reborn 338 Rack** (`Reborn-338-Rack.vst3`) | the current `EFAB08AF-B39D-4399-8A80-3DC1F84ED3D6` | The full rack: 2× 303, 808, 909, 3-M4T1C + modules + Master |
| **Reborn 338 TB-303** (`Reborn-338-303.vst3`) | new UUID | One 303 + Master |
| **Reborn 338 TR-808** (`Reborn-338-808.vst3`) | new UUID | One 808 + Master |
| **Reborn 338 TR-909** (`Reborn-338-909.vst3`) | new UUID | One 909 + Master |
| **Reborn 338 3-M4T1C** (`Reborn-338-3M4T1C.vst3`) | new UUID | The sampler (11 lanes + AC, 909 engine) + Master |

- **One code base:** the `orb-plugin` crate stays the full rack; a new `orb-plugin-single` crate with **one Cargo feature per instrument** (`303`, `808`, `909`, `sampler`) compiles the same crate into a different bundle (name + class ID + device + Master + filtered editor). Each new plugin needs its own class ID — never reuse the full rack's.
- **All include the Master rack** (Master + instrument Mixer + PCF + Delay + Distortion + Compressor), the same `orb-engine` DSPs.
- **INTERLINKED dedicated racks (2026-12-06 12:32):** each instrument's dedicated rack is the SAME in the full rack and in the separate plugin — read from the same `.rbse` (`RACK` v2 / `RFXD`) — the sound with FX is identical on both sides, and the FX travels in the module state file and comes back through Import. The Master remains each plugin's own (it does not travel — `Decide` D2).
- **Prerequisite:** the Studio path in the plugin (4-channel foundation, branch `vst-plugin-4-canais`, QC APPROVED, not integrated) — today the plugin engine has NO Studio, so the dedicated rack, the sampler, and `drum_gain_db` are unreachable in the plugin.

## Loading .rbs — asks which 303 (decided 2026-12-06)

- The separate module opens the same `.rbs`/`.rbse` and takes only its instrument (its 32 patterns, its controls, its kit/mod, its dedicated rack; the others are ignored, **not deleted** — saving preserves byte-for-byte the chunks and `RACK` entries that are not its own; test S-4).
- **If the song has two 303s and the open module is the TB-303, the plugin ASKS which to load** ("this song has 303-1 and 303-2 — which to load?"), with the first pre-selected. Opening a second 303 plugin and loading the same `.rbs` again, you pick the second 303. Same for 808 and 909 when the rack has two instances of the kind. It is ONE 303 plugin type, instantiated twice — not two different 303 bundles. Without two instances, it loads the single one directly.
- "Save as" in the separate one writes an `.rbse` with ONLY its instrument — it is the module state file.

## The MIDI flows

- **Flow A — "Convert to MIDI" button (full rack):** generates a type 1 MIDI file (one track per instrument + a `Master` track) and starts the OS drag; dropping it in the DAW creates the tracks with the items drawn. **With the automations (NEW 2026-12-06):** the notes walk the song arrangement bar by bar (in pattern mode, the selected pattern) and each track carries CC lanes — the song's control values at tick 0 + the recorded performance, if any. The CC map is the Standard Mapping one (`docs/standard_midi_mapping.md`): CC 7 Master; 14–22 level/pan/delay; 23–36 the 303s; 37–63 the 808; 65–82 the 909; CC 64 Instrument Selection; CC 120/123 reserved. The dedicated FX and Master FX CCs do not exist in the original map — they need new CCs (`Decide` D10).
- **Flow B — one-click Import (separate):** with the `.rbs` loaded, one click on the Import button generates the selected pattern's MIDI clip (`clip.rs`, type 0) and starts the drag; the drop draws the item on the track.
- **Flow C — drag the instrument from the full rack:** carries TWO files (the instrument's `.mid` + the single-module `.rbse`, with patterns, kit by reference, dedicated FX, and level/pan); then one click on the separate plugin's Import on that track restores everything. **Two gestures, not one.**

## Technical honesty (do not promise the impossible)

- A VST3 plugin **does not create tracks, does not insert plugins, does not write MIDI items on the DAW's tracks**. The button generates the file and starts the drag; track creation belongs to the host. The drag alone does not configure the destination track's plugin — the Import click is needed.
- `.rbs` **has no per-step automation lanes** — it has patterns + control values (static). "Complete automations" = song values as CCs + recorded performance, if any. **Live performance only becomes CC if there is an automation recorder in the plugin — there is none** (`Decide` D9: build the recorder, or export only the static values?).
- **Host automations are not exported:** the lanes the DAW recorded from the 119 VST3 parameters belong to the DAW. The plugin exports only what it knows.
- Kits/mods **do not travel in MIDI** (only by INFO name + SHA-256 reference in the `.rbse`, with Standard fallback + warning). Pattern data is not automatable (not VST3 parameters).

## .rbm per instrument

- Each separate plugin loads its `.rbm` (mod selector per instrument); the full rack loads one per instrument (`RKIT`/`RACK`). The selector accepts ANY valid `.rbm` (decision 2026-12-03) — reference by INFO name + SHA-256, resolved in the plugin's mods folder (new setting), Standard fallback + visible warning if it is not on the machine. A missing mod degrades to Standard, never prevents opening.

## Single installer

- **Windows:** NSIS (one component per plugin, all on by default) → `%COMMONPROGRAMFILES%\VST3`. **macOS:** `.pkg` with the 5 bundles + the standalone in the `.dmg` (deletes the old CLAP). **Linux:** AppImage standalone only; bundles install by manual copy (`~/.vst3`).
- Validation: each bundle passes `pluginval` (`scripts/validate-plugin.sh`).
- Single version for the suite (`YYYY.MMDD.HHMM (<hash>)`).

## Phases (acceptance criteria in the plan)

0. Spike: a separate one plays (`808` feature) — decides feature-gating or 4 crates.
1. The 4 separate ones + full rack side by side, no regressions.
2. Load `.rbs` in the separate ones + one-click Import (test S-4).
3. Drag the instrument from the full rack (attached FX travels).
4. The complete MIDI button (with automations — depends on `Decide`s D9/D10).
5. The single installer (NSIS + `.pkg` with the 5).
6. `.rbm` end to end (mods folder + SHA + fallback).
7. Future instruments (+1 feature + 1 class ID + 1 installer entry).

## Open Decides (for the owner)

- **D9 — automation recorder:** build before Phase 4, or does the button export only the static values? (Recommendation: Phase 4 with the statics + the recorder as Phase 4b.)
- **D10 — dedicated FX and Master FX CCs:** which CCs, without colliding with the original map or with 120/123? (Recommendation: free range above 82, record in `docs/midi.md` §5.)
- D1 (Import source), D2 (does the Master travel?), D3 (two gestures), D4 (file names), D6 (VSTi as separate — only after the T10 host) — in the plan.
- **Decided:** D7 (asks which 303 — 2026-12-06), D8 (SHA reference; loads any `.rbm` — 2026-12-03).

## Where everything is

- Plan: `memory/vst-plugin-suite-plano.md` (§§0–15).
- 4-channel foundation: `memory/vst-4canais-plano.md` (branch `vst-plugin-4-canais`).
- Current plugin: `crates/orb-plugin/` (`clip.rs`, `drag.rs`, `instance.rs`, `params.rs` — 119 parameters), `docs/plugin.md`, `docs/plugin_usage.md`.
- MIDI: `docs/midi.md`, `docs/standard_midi_mapping.md`, `skills/reborn-midi/SKILL.md`.
- Deploy/installers: `skills/reborn-deploy/SKILL.md` (`release.yml`, `package-*.sh`).
