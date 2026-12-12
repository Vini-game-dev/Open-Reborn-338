# MIDI — Reborn 338

Everything Reborn does with MIDI: playing live, converting MIDIs into patterns, editing patterns as MIDI, and MIDI in the VST3 plugin. Repo docs: `docs/midi.md`, `docs/standard_midi_mapping.md`.

## MIDI in the standalone (ON MAIN, merge `ad157d5` + hotfix `a39d37b`, 2026-12-06)

- **Channels 1–5** = 303-1, 303-2, 808, 909, sampler (`Device::midi_event` on the 303/808/909; delegates to `live_note_on/off`). **Gap: the sampler has NO `midi_event`** — channel 5 notes are discarded (the routing is ready); a future front of its own.
- **MIDI Learn + adaptive map** (`crates/orb-player/src/midi.rs`): anchor + contiguous range; automatic input port detection + re-scan + virtual fallback.
- **Slave clock:** slave 500 ms after the last clock, input offset ±1 s, output delay 0–1 s, tempo knob locked while syncing.
- **Options > MIDI window.** Desktop HAS MIDI (`cfg(not(target_arch = "wasm32"))`); the web (wasm) does NOT — `App::midi` does not exist on wasm (the merge broke the Pages deploy with one ungated line, `app.rs:2189`; hotfix with the gate — lesson: **every merge runs the lib's wasm32 check**).
- **Standalone vs plugin:** in the standalone, MIDI arrives directly from the device (connected keyboard/pads); in the plugin it arrives through the DAW, which routes the keyboard to the plugin track. Direct device detection is the standalone's job, not the plugin's.

## MIDI → patterns (branch, queue item 9)

- Branch `midi-to-303-patterns`, HEAD `7b7e3e5`. **COMPLETED 2026-12-05:** 1501/1501 MIDIs converted (1418 ok; 7 parse errors; 76 skipped — the converter only does 4/4): **7,354 303 patterns + 43 per drum machine**.
- Melodic → 303 (16 steps/bar, quantize to 16ths, transpose octaves into the 303's range, accent at velocity ≥ ~100, slide on legato). Drums (channel 10/GM) → 808, 909, and 3-M4T1C sampler (GM → lanes map; accent by velocity, flam on 909/sampler where it makes sense).
- Factory bank `assets/patterns/factory-bank.json` (**107 entries**: 303-1 32, **303-2 only 11** — there are only 11 bass patterns in the whole library, 808 32, 909 32) + complete bank (7,440 entries) with origin per pattern; new songs load the bank via `crates/orb-ui/src/template.rs`.
- Demo `assets/demo-hard-techno.rbse` (160 BPM, song mode, 32 bars, **PLAYS** — peak 0.698, RMS 0.0762, 59/59 windows with sound).
- QC REJECTED-incomplete ONLY on the gates (lib suite killed by SIGTERM ×3 on the VM) — gates on a quiet machine at integration. Open Decides: sampler bank in new songs, where the demo `.rbse` lives on the site, the 76 4/2 files + 7 parse errors (future front).

## MIDI pattern editor (branch, queue item 10)

- Branch `midi-pattern-editor`, WIP `dcc0714`. Import `.mid` into the current pattern, edit (303: piano-roll/steps with pitch/accent/slide; drums: per-lane grid with accent/flam), export the pattern as `.mid`.
- **Smart import (2026-12-05 15:45):** reads the file (type 0/1, tracks, channels, tempo, time signature, meta), classifies the parts (drums = channel 10/GM; melodic = pitched), CREATES the tracks and distributes (melody → 303-1, second melody → 303-2; drums → 808/909/sampler via the GM map), notes in the right place (quantize to 16ths at the MIDI's BPM).
- **Reads the MODE — yes:** from the key signature meta event, or without it, from the pitch-class histogram; the import PRESERVES the mode (only transposes octaves); shows key/mode in the UI; what does not classify goes to the 303 as melodic + a UI flag, never invents drums.
- **Part detection + total automation (2026-12-05 15:46):** the importer finds each part type (synth, melody, scratch…) and assembles each part on the 303s, automating everything (one click: read → classify → distribute → patterns created + summary). **There are only 2 303s:** the 2 main parts go to 303-1/303-2 (melody/lead first, then bass/synth); the rest become additional bank patterns (32 slots) — nothing discarded without a record.
- **Missing (follow-up, item 10):** fix the Purgatory 12 smart-import test (monophonic line fragmented by the split rule), remove 2 debug tests, mode-detection notes in `state.md`. Then: reviewer → merge + deploy.

## MIDI in the VST3 plugin (what already exists)

- **Note mode:** channels 1–4 = 303-1, 303-2, 808, 909; 303 pitch = note (36 = C), accent = velocity ≥ 100; drums on GM notes (36 BD, 38 SD, 42 CH…). A clip dropped on a track only sounds right if the track has the plugin (full or separate) in note mode.
- **Standard Mapping** (`docs/standard_midi_mapping.md`, the original ReBirth one): CC 7 Master level; CC 14–22 level/pan/delay per instrument; CC 23–36 the 303s (waveform, tune, cutoff, reso, env mod, decay, accent); CC 37–63 the 808; CC 65–82 the 909; CC 64 Instrument Selection; CC 120/123 All Sound/Notes Off. **Off by default** in the plugin; on, it listens on a remote channel. Remote notes only select patterns.
- **119 parameters as host automation** (`docs/plugin_usage.md`): every panel control is a VST3 parameter (automatable; moving the panel is recorded by the host as automation). **NOT parameters:** the mode, Preview and changes made there, and the pattern data (the steps) — the pattern is saved in the project, not automated.
- **Clip/drag-out** (`crates/orb-plugin/src/clip.rs`, task-203): pattern → type 0 MIDI, 192 ticks per quarter note, shuffle embedded, track name `303-1 A1` / `808 C2`; drag from the pattern button to the DAW track.
- **Convert to MIDI button (plan, not implemented):** the complete song as a type 1 file + CC lanes (song values + recorded performance) — see `skills/reborn-vst3-suite/SKILL.md` (§6.1 of the suite plan). Host automation is NOT exported (it belongs to the DAW); live performance needs an automation recorder (does not exist — `Decide` D9).

## MIDI library

- Repo `esaaraujo-lab/reborn-338-samples`: **1,514 MIDIs** (0.6 MB), by style/type, without pack names. `index.json` at the root, read by the app at runtime. The synth loops have their MIDIs paired by **key/mode, not by number** (MIDI 11 = E ↔ loop 12; MIDI 12 = D# Phrygian ↔ loop 13; MIDI 13 = D# minor ↔ loop 11).

## Where everything is

- Standalone: `crates/orb-player/src/midi.rs`, `crates/orb-ui/src/app.rs` (`App::midi`, `midi_event`), `docs/midi.md` §§3–4.3.
- Conversion: branch `midi-to-303-patterns` (`crates/orb-ui/src/template.rs`, `assets/patterns/factory-bank.json`, `assets/demo-hard-techno.rbse`).
- Editor: branch `midi-pattern-editor` (`crates/rbs/src/midi.rs`).
- Plugin: `crates/orb-plugin/src/clip.rs` + `drag.rs`, `docs/standard_midi_mapping.md`, `docs/plugin.md` §§8–9, 12.
- Suite/converter: `skills/reborn-vst3-suite/SKILL.md`; queue: `memory/plano-sequencial.md` (items 9, 10, 13).
