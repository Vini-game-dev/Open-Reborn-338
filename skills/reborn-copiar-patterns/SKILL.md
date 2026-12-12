# Copying patterns between RBS songs — Reborn 338

File > Copy Patterns from Another Song... — load an `.rbs` song copying its patterns (and automation) into the open song. Owner request (2026-12-06 17:52): "do I take the patterns and automation of one 303 and throw all that automation onto the other 303 of another song?" — the idea is right, in two layers. Full design: `memory/rbs-copiar-patterns-design.md`.

## Pattern and automation are two different things

| Layer | What it copies | Semantics |
|---|---|---|
| **A — pattern slots** | The 32 source patterns → destination | No time; same struct, direct copy |
| **B — automation (TRAK)** | The source track events → destination | In ABSOLUTE time: a sweep at bar 17 lands at bar 17 of the destination |
| **C — live sound** | The source's current params | So the destination machine sounds like the source |

- **Pattern = the note slots (32 per machine, no knobs):** 303 = `Pattern303` (`song.rs:298`: shuffle, length, 16 steps of note/slide/accent/octave); 808/909 = `DrumPattern` (`song.rs:346`); sampler = 32 patterns in the `SMPL` chunk (`lib.rs:1374`).
- **Knobs = ONE set of live values per machine, not per pattern:** 303 = controllers 0..8 (enabled, pattern, tune, cutoff, resonance, envmod, decay, accent, waveform, `song.rs:317-330`).
- **Automation = TRAK events in absolute time:** 9 tracks (`TRACK_NAMES`, `lib.rs:39`); each event = `{pos in 32nds, ctrl, value}`. On the 303: **ctrl 1 = "pattern" (the pattern SELECTION — the arrangement IS those events; there is no separate arrangement list)**, ctrl 2–8 = tune/cutoff/resonance/envmod/decay/accent/waveform (`controller_name`, `lib.rs:1845`). The sequencer applies them as time passes (`seq.rs:904`).
- **Recommended strategy:** copy **1:1 by slot index + the whole track (ctrl 1..8) + the live params**. Zero remapping — patterns, arrangement, and automation stay consistent. Slot remapping is for a second phase.

## What happens to the open song

- Today, loading a song **replaces everything** (`Engine::load`, `frame/mod.rs:1865`). The new feature does **not** call `load` on the source: it runs `rbs::Song::parse` on the source and surgically copies the pieces.
- **Per copied machine:** the destination's 32 slots become the source's; the destination track is replaced by the source's; the destination knobs become the source's. **The other machines, the mixer, the FX, and the globals (BPM/shuffle/loop/mode) do not change** — they stay the destination's.
- **Nothing is saved by itself** — the destination song becomes "modified" and the normal save writes the result.
- **Undo:** via the Initialize commands' snapshot pattern (`Engine::undo_init`) — the copy is a whole-track operation.
- Copy/paste pattern **within** the open song already exists (text clipboard, `clipboard.rs`) — the new feature is **between songs**; the clipboard format does not carry TRAK events.

## Implementation (branch `rbs-copy-patterns`, commit `7fedb28`, 2026-12-06)

- **Engine** — `Sequencer::replace_track` (`seq.rs`): replaces the whole track (the entire old list, incl. tick-0; new events through the insert, like load). `Engine::copy_machine` (`frame/mod.rs`): pool guard before touching anything (a track that does not fit is refused whole, `load_refused`), then `device_data` + `replace_track` + `relocate()`.
- **Player** — `Command::CopyMachine` + `CopyMachine` (`lib.rs`): one command per machine, Undo snapshot only on the first; `send()` validates machine and payload; the drain returns at most 2 boxes, without allocating in the callback.
- **Web wire** — tag 38 `COPY_MACHINE` (`wire.rs`), snapshot becomes an empty `Pool` in the worklet; new case in `commands_round_trip`.
- **Test** — `tests/copy_machine.rs`: copying brings patterns + track + live params (oracle: engine loaded with the source); without a track, the track does not change; a track that does not fit is refused whole; Undo restores the tracks.
- **UI** — new dialog `copy_patterns.rs` (4 machines, sequence, 303 swap, **conflict preview**: overwritten patterns, events past the end, pool estimate — Copy disables without room); File > Copy Patterns from Another Song... (`Cmd::CopyPatterns`, native `Mode::CopyPatterns`, web `Pick::CopySong`); `Link::set_machine_payload`; `menu::Undo` with the previous blocks.
- **Gates NOT run** (busy VM, load 7–9) — no QC verdict, no merge: `cargo test -p orb-engine --test copy_machine`, `cargo test -p orb-player --lib`, `cargo test -p orb-ui --lib`, wasm lib check, clippy.
- **Caveat:** the engine Undo restores only the tracks (the snapshot is the pool's); patterns/params come back through `menu::Undo`'s `DeviceData` — documented in the test and in the code.

## Decides — APPROVED (2026-12-06 18:00, "Approve and implement")

- **D-CP-1 — replace or merge?** Replace per machine.
- **D-CP-2 — only 303 or 808/909 too in v1?** All 4 machines, same mechanism, the user checks which.
- **D-CP-3 — does the arrangement (ctrl=1 events) go along or only the patterns?** Along, with a separate checkbox ("copy the sequence").
- **D-CP-4 — source BPM/shuffle along?** No — the destination song's stay (they belong to the song, not the machine).
- **D-CP-5 — sampler in v1 or v2?** V2 — patterns + lanes/samples.
- **D-CP-6 — fixed 303-1→303-1 mapping or does the user choose?** The user chooses, with default 1→1 and 2→2.

## Where everything is

- Design: `memory/rbs-copiar-patterns-design.md` (§1–§5).
- Code: `crates/orb-engine/src/seq.rs` (`replace_track`), `crates/orb-engine/src/frame/mod.rs` (`copy_machine`, `undo_init`), `crates/orb-player/src/lib.rs` (`CopyMachine`), `crates/orb-player/src/wire.rs` (tag 38), `crates/orb-ui/src/copy_patterns.rs`.
- Test: `crates/orb-engine/tests/copy_machine.rs`.
