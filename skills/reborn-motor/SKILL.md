# Reborn 338 engine (bit-exact engine)

Rules and files of the audio engine. The engine reimplements ReBirth RB-338 2.01 sample for sample — **never "improve" the DSP**: new features live beside the model, never inside it.

## Iron rules (`AGENTS.md` — Standing rules)

- The engine computes in **f64**, rounds to **f32 exactly where the original stores a float**, with **no FMA**, keeping the original's **operand order**.
- Every engine change is checked against the reference corpus.
- Facts about the original carry addresses and are checked against the disassembly, not only against Hex-Rays.
- American spelling ("color"). Rust lines at most 100 columns (nightly rustfmt).
- Never commit `Rebirth.exe` / `ReBirth.dll`, IDA databases, or the CD image. Tests that need them skip when `ORB_CD_ISO` is not set.

## Engine crates

| Crate | What it does |
|---|---|
| `crates/orb-engine` | Audio engine (TB-303 ×2, TR-808, TR-909, 3-M4T1C sampler, FX, mixer). |
| `crates/rbs` | RBS 4.2 format reader/writer; mirrors `tools/rbs.py`. |
| `crates/rbm` | `.rbm` mods: container, key table, descrambling, 46 sample slots; includes `recrypt`. |
| `crates/orb-player` | Real-time player (engine in the audio callback, 44.1 kHz); includes `midi.rs` / `midi_io.rs`. |
| `crates/orb-testkit` | External inputs of the gated tests: `ORB_CD_ISO`, `ORB_THIRDPARTY_MODS_DIR`, `ORB_THIRDPARTY_SONGS_DIR`. |

## Song formats

- **`.rbs` (RBS 4.2)** — official format, documented in `docs/RBS42.txt` (`CAT RB40` → `HEAD`, `GLOB`, `USRI`, `DEVL`, `TRKL`). Unknown chunks directly under `RB40` are preserved and rewritten — that is the extension hook. 32 pattern slots per device per song (`crates/orb-engine/src/song.rs`: `patterns: [Pattern303; 32]`, `[DrumPattern; 32]`); a 303 pattern = 98 bytes, a drum pattern = 194 bytes.
- **`.rbse`** — the `CAT RBSE` container (the same chunk sequence as RB40, only the four-byte catalog changes — `docs/rbse.md`): Reborn accepts RB40 and RBSE and parses the chunks identically; upstream rejects RBSE ("not an RB40 song"); format blocking, not DRM. Fork chunks: `RACK` (modules), `RFXD` (fixed FX), `SMPL` v1 (sampler: 32 patterns + parameters + embedded samples, 16 MiB ceiling). Bad parse → the chunk becomes `Unknown`, the song still opens. `Song.container` stores the loaded catalog and `write` emits it — a save never converts RBSE back to RB40. RB40 → RBSE conversion through the model: `orb convert --to-rbse IN.rbs -o OUT.rbse` (with validation re-parse). File > Export Standard `.rbs` exists to export without the chunks (RB40).
- **`.rbsx`** — `.rbs` + `OGEN` chunk (ORB GENERATE settings: scale/key per 303, GENERATE/ALTER/SHIFT, LFOs, SOLO/MUTE, FLIP/kits). Reborn has the GENERATE + LFOs + SOLO subset in the `RGEN` chunk (`crates/orb-ui/src/rgen.rs`); the rest travels verbatim in `Ogen::extra`. Code: `crates/orb-ui/src/rbsx.rs`.
- **Compatibility:** old songs open byte-identical; `.rbs` opens in stock ReBirth; the sampler lives ONLY in `.rbse` (`.rbs` has no slot for a 5th device).
- **Built-in kit:** `assets/Standard.rbm` (46 samples from `ReBirth.dll` + the CD panel) — the app needs no external kit.

## Golden corpus (the deciding test)

- `crates/orb-engine/tests/corpus_golden.rs` — renders each corpus entry (diag, app, shipped) and prints the first difference of each failing song.
- Manifest: `tests/refs/manifest.json` (+ `tests/refs/app/`, `diag/`, `modapp/`).
- Commands:
  - `cargo test -p orb-engine --test corpus_golden` (must stay 4/4 in the summary)
  - `cargo run --release -p orb-cli -- compare --manifest tests/refs/manifest.json` (per song: `EQUAL` or first difference)
- Other engine tests in `crates/orb-engine/tests/`: `corpus_effects.rs`, `corpus_frame.rs`, `corpus_pcf_comp.rs`, `corpus_seq.rs`, `corpus_tb303.rs`, `corpus_tr808.rs`, `corpus_tr909.rs`, `sampler_formats.rs`, `samples.rs`, `vsti_slot.rs`, `edit_init.rs`, `rb1x_messages.rs`, `rbsmsg_corpus.rs`.

## Engine docs (read before touching)

- `docs/initial_investigation.md` — engine survey; `[C]` items confirmed, `[G]` guessed.
- `docs/RBS42.txt` — official `.rbs` format.
- `docs/original_bugs.md` — defects of the original reproduced by orb (what, addresses, trigger, effect, corpus songs, orb's model).
- `docs/song_load.md` — `.rbs` loading → engine messages.
- `docs/export_state.md` — engine state at the start of export.
- `docs/rbm.md` — `.rbm` container, key table, recrypt (12.4), built-in kit (13).
- `docs/midi.md` + `docs/standard_midi_mapping.md` — MIDI in ReBirth 2.01 and in orb (m-7 scope).

## Commands

```sh
export PATH="$HOME/.cargo/bin:$PATH"
cargo build --release
cargo test -p orb-engine --test corpus_golden
cargo test -p orb-engine
cargo test -p rbs
cargo clippy --all-targets -- -D warnings
cargo +nightly-2026-10-18 fmt --all --check
```
