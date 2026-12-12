# Open Reborn 338 — Engineering Manual

How the project is built, tested and extended. This manual is the technical source; the
[engineering skill](../skills/skill-master-desenvolvimento/SKILL.md) branches into its
chapters and summarizes procedures without duplicating them. User-facing behaviour is in the
[project manual](project-manual.md).

## 1. Architecture and crates

Rust workspace (edition 2024, toolchain pinned in `rust-toolchain.toml`). One engine, many
front-ends; behaviour shared by plugin, standalone and Live PA lives in shared crates, never
duplicated per app.

| Crate | Role |
|---|---|
| `rbs` / `rbm` | ReBirth file formats (song / mod), named after the formats |
| `orb-engine` | Bit-exact audio engine: devices, sequencer, song load, live control |
| `orb-player` | Real-time player, audio output, MIDI routing/learn/clock |
| `orb-ui` / `orb-ui-art` | Panel UI (egui) and vector artwork/layout |
| `orb-cli` / `orb-play` | `orb` command line and its headless player |
| `orb-plugin` / `orb-plugin-single` | VST3 rack and one-machine singles (nice-plug) |
| `orb-live-pa` / `orb-live` | Live PA: two instances, native and web |
| `orb-web` / `orb-worklet` / `orb-web-demo` | Browser app and AudioWorklet module |
| `orb-vst3-host` | Open-source VST3 host harness for plugin tests |
| `orb-testkit` | Shared test inputs (CD image fixtures, pinned hashes) |
| `xtask` | Bundler (`cargo xtask bundle orb-plugin --release`) |

Knowledge documents in `docs/` are edited like source: `initial_investigation.md` (engine
survey, [C] confirmed / [G] guessed), `song_load.md`, `export_state.md`, `rbm.md`,
`original_bugs.md`, `RBS42.txt` (official song format), `plugin.md`, `web.md`,
`building.md`, `standard_midi_mapping.md`. A new fact about the original goes into its home
document, with addresses, in the same commit.

## 2. Engine and formats

- Engine code computes in **f64**, rounds to f32 exactly where the original stores a float,
  uses **no FMA**, and keeps the original's operand order. These are not style rules: they
  are what makes renders byte-identical.
- Any engine change is checked against the **golden corpus**
  (`cargo test -p orb-engine --test corpus_golden`): diag, app and shipped songs rendered
  and compared; first difference reported per song. New features must be inert when inactive
  — corpus byte-identical with the feature off is the acceptance bar.
- `.rbs` saved by the app must open in stock ReBirth with defaults and no error; extensions
  (`.rbse`/`.rbsx`, sampler/master chunks) degrade gracefully. Never commit an IDA database
  or a reference render edited by hand; no test may require the original exe/dll — fixtures
  come from the CD image via `ORB_CD_ISO` and skip with a message when unset.
- Mods load only recrypted (`orb mod recrypt`); the VST3 plugin is the one exception that
  reads the key at runtime. The standard kit is embedded (`assets/Standard.rbm`).
- Facts about the original carry addresses and are checked against the disassembly, not only
  the decompiler output.

## 3. UI and skins

Vector panel (`orb-ui-art`: `panel.svg`, `layout.tsv`, parts) — never edit the SVG by hand;
regenerate from the layout sources. Three skins (Classic, Classic Modern, Modern) share the
control set with documented differences (Classic: no 707 row, no horizontal FX strip).
Rust lines ≤100 columns, nightly rustfmt (`rustfmt.toml`); spell "color" the American way.
UI text in this repository is English.

## 4. MIDI and live playing

- Standard Mapping table: `docs/standard_midi_mapping.md`. Section channels 1–5, remote
  channel configurable (default 16). Live behaviour (transpose, bend/mod/aftertouch/pedal,
  aliases, velocity) is implemented once in the shared live-control path and consumed by
  plugin, standalone and Live PA — a fix in one app must reflect in the others where it fits.
- MIDI Learn: bind CC → control, soft takeover, persistence, clear. Learned bindings must
  actually fire — a binding that saves but never acts is a bug class this project has hit;
  test bind → fire → save → reload → clear.
- Clock: master/slave in standalone; Live PA instances share one clock with tempo/phase
  lock and quantized start/stop. No dead SYNC button: if sync needs a button to recover, the
  lock is broken.
- Controller support grows through a hosted map library (device recognized, map downloaded,
  index file reads the folder — new controller without program changes). Personal controller
  configurations never enter the repository.

## 5. VST3 suite

nice-plug + egui editor; rack and singles share the engine and parameter IDs. Parameter
specs are append-only: never renumber existing IDs, regenerate `param_ids.txt`, update the
parameter tests. Old plugin state must load exactly as saved. Every wrapper (rack and each
single) must declare its buses (audio out, note out) and call the shared send path — a
feature is delivered only when every wrapper does. Silent suppression needs visible state
(the Send-notes status line is the pattern). Test with the open-source host harness
(`orb-vst3-host`, synthetic MIDI, fresh-phase audio comparisons) and on Linux standalone;
VM tests do not prove a DAW on another OS — say so in reports. Known: intermittent editor
panic in headless hosts (texture lifetime), tracked in `docs/plugin.md`.

## 6. Live PA and standalone parity

Live PA is a live-performance app: two complete instances, one per side, Classic skin,
playing live together with the running patterns. **No DJ mode or anything resembling it**
(no decks, crossfader, cue/pre-listen, Auto Mix, DJ EQ, pitch/nudge/scratch, DJ waveform,
set playlist, booth fullscreen — not even renamed). Every Live PA function that fits one
instance also exists in the standalone, and corrections/improvements reflect across apps
through shared code paths, tested on both sides.

## 7. Web and Pages

`scripts/build-web.sh` (web app) and `scripts/build-live-web.sh` (Live PA) build the wasm
apps; `tools/build_site.py` builds the landing with download links from the release tag and
HEAD-checks every link. Pages deploys from `main` via `pages.yml` (also on published
release). The browser has no Web MIDI: never promise MIDI/Learn/recording on web. The
catalog index is generated from the rb-songs/rb-mods forks at deploy time
(`orb web-index`), with style classification from `assets/rbs-styles.json` +
`assets/rbs-styles-overrides.json` (overrides may only fill "no style"; the generator
refuses anything else; tempo never assigns style; new songs need an entry + regeneration,
and null styles are checked after every batch).

## 8. Collections and radio

Songs/mods live in the rb-songs/rb-mods forks of pingw33n's collections. Radio draws are
deduplicated by file hash, exclude the open song (and its copies), and fall back to the
standard kit when a mod fails to load. Style signals, in order: explicit metadata/name,
folder, keywords (whole-word), named packs, identical-file propagation, mod identity.
Generic words (rave/club/dance/deep/dark/groove) and same-name-without-identical-bytes are
refused signals — false positives cost more than unstyled residue.

## 9. Build, test, release

- Build: `cargo build --release`. Test: `cargo test` (optimized test profile; corpus runs
  full workloads). Lint: `cargo clippy --all-targets -- -D warnings` (scoped per crate where
  the workspace-wide run has known noise). Format: pinned nightly rustfmt
  (`cargo +nightly-2026-10-18 fmt --all --check`).
- Gates: `scripts/qc.sh` (fmt, clippy_wasm, engine) plus crate tests for the touched area.
  Known-failure baselines must not grow; a gate is only green with evidence, and functions
  are tested on Linux (synthetic MIDI in-process, standalone under Xvfb, screenshots) —
  what cannot be tested there is declared untested, never assumed.
- Packages: `scripts/package.sh TARGET` (six targets), `scripts/package-dmg.sh`,
  NSIS installer, AppImages; `release.yml` builds everything on native runners from a `v*`
  tag and creates a **draft** release — publishing is a human decision. Version format is
  UTC build time (`vYYYY.MMDD.HHMM`). macOS ad-hoc signed, not notarized; Windows unsigned.
- CI: `ci.yml` (fmt, clippy, tests on Linux/Windows/macOS), `pages.yml`, `release.yml`,
  `standalone.yml`. One Cargo build at a time on small machines
  (`CARGO_INCREMENTAL=0`, `CARGO_BUILD_JOBS=1`); nothing accumulating hundreds of MB in
  `/tmp`.

## 10. Contributing and repo rules

- One commit per task/branch; review fixes amend it. Subject `<area>: <what>` ≤72 chars
  (areas: engine, player, cli, ui, tools, tests, docs; comma-separated without spaces).
  No `#<number>` in subjects unless it names a GitHub issue/PR.
- An independent read-only reviewer checks every branch against the original request with
  evidence before merge; the author never self-reviews. Then QC (dev skill + QC skill),
  merge, deploy, live verification — one integration at a time.
- Unresolved scope becomes a `Decide:` proposal, never a silent choice by the implementer.
- Everything learned becomes a branched skill in `skills/` (master → branches), sanitized:
  no secrets, no personal IDs/paths, no personal controller configuration. Skills reference
  each other and this manual instead of duplicating content.
- Credits are part of the work: where a function or reference came from another repository,
  name it (README Credits). Behavioural references are reimplemented, not copied, unless the
  license clearly allows it with attribution.

## 11. Known issues

- Plugin editor intermittent panic in headless hosts (texture lifetime; `docs/plugin.md`).
- 707/sampler send no live/exported notes yet.
- No AU/AAX/LV2/ReWire; macOS not notarized, Windows unsigned.
- Live PA/standalone MIDI parity and Learn robustness are active work; see the skill
  library's errors-and-lessons branch (`skills/reborn-erros-acertos/`) for the running list
  with evidence.
