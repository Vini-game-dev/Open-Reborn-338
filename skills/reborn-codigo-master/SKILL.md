# Reborn 338 master code + branches

Complete architecture of the code on main (`197b566`) and ALL of the repo's branches. Use when improving the repository: here you quickly find where each feature lives on master and what each branch did. Only assert what was read in the code — see `skills/reborn-motor/SKILL.md`, `skills/reborn-ui-arte/SKILL.md`, and `skills/reborn-docs/SKILL.md` for each area's detail.

## 1 — Master crates (16 members + `xtask`)

| Crate | Main modules | What it does |
|---|---|---|
| `rbs` | `lib.rs` (RBS 4.2 model), `json.rs` (song/pattern JSON), `rb1x.rs` (ReBirth 1.x via MIDI+sysex) | `.rbs` 4.2 song format, byte-exact parse/write. |
| `rbm` | `lib.rs` (IFF `PRBM` container, key table), `dat.rs`, `embedded.rs`, `recrypt.rs`, `pack.rs`, `standard.rs` | `.rbm` mods, 46 slots, recrypt, default kit (`assets/Standard.rbm`). |
| `orb-engine` | `lib.rs`, `song.rs`, `load.rs`, `seq.rs`, `frame/mod.rs` (+ `edit.rs`, `export.rs`), `process.rs`, `tb303.rs`, `tr808.rs`, `tr909.rs`, `drums.rs`, `delay.rs`, `dist.rs`, `pcf.rs`, `comp.rs`, `sidechain.rs`, `rack.rs`, `samples.rs`, `tables/`, `studio/` | Bit-exact engine (f64, no FMA), 64-frame block, devices, effects, rack, Studio/sampler. |
| `orb-cli` | `main.rs` (subcommands), `lib.rs`, `render.rs`, `compare.rs`, `encode.rs`, `info.rs`, `songjson.rs`, `mods.rs`, `recrypt.rs`, `cd.rs`, `webindex.rs` | `orb_cli` lib + `orb` binary (`render`, `play`, `info`, `to-json`, `compare`, `mod`). |
| `orb-player` | `lib.rs` (`Player`/`Audio`), `output.rs` (cpal), `control.rs`, `devices.rs`, `midi.rs` (Standard Mapping), `midi_io.rs` (midir), `remote.rs`, `worklet.rs`, `wire.rs`, `web/` | Real-time player, 44.1 kHz, lock/allocation-free callback, snapshot via triple_buffer. |
| `orb-play` | `main.rs` | `orb-play` binary: plays a song on the default output, no UI. |
| `orb-ui` | `main.rs`, `lib.rs` (~50 modules), `app.rs`, `model.rs`, `link.rs`, `controller.rs`, `session.rs`, `document.rs`, `layout.rs`, `skin/`, `art.rs`, `generate.rs`, `rgen.rs`, `rbsx.rs`, `midi.rs`, `rack_layout.rs`, `settings.rs` | `OpenRB-338` desktop app (egui/eframe). |
| `orb-ui-art` | `lib.rs` (`generate()`/`render()`), `parts.rs`, `layout.rs`, `svg.rs`, `text.rs`, `font.rs`, `main.rs` | Panel SVG art generator (`gen`/`check`/`iconset`/`ico`). |
| `orb-plugin` | `lib.rs`, `instance.rs`, `core.rs`, `params.rs`, `editor.rs`, `resample.rs`, `clip.rs`, `drag/`, `routing.rs` | "Reborn 338" VST3 (nice-plug), fixed `VST3_CLASS_ID`, pattern drag-out as a MIDI clip. |
| `orb-testkit` | `lib.rs` | External inputs via env: `ORB_CD_ISO`, `ORB_THIRDPARTY_MODS_DIR`, `ORB_THIRDPARTY_SONGS_DIR`. |
| `orb-web` | `lib.rs` | Web page (wasm32 only): `start(canvas, worklet_url)`. |
| `orb-web-demo` | `lib.rs` | Web test page: 3 corpus songs via `WebOutput`. |
| `orb-wasm-check` | `main.rs` | Renders the corpus and prints `SHA256 equal|DIFF` (native and wasm, identical outputs). |
| `orb-worklet` | `lib.rs` | C ABI without wasm-bindgen: `orb_init`, `orb_render`, `orb_outgoing`. |
| `orb-vst3-host` | `lib.rs`, `bin/probe.rs` | VST3 host spike (Phase 0) over `vst3-host` 0.11.2. |
| `xtask` | `main.rs` | `cargo xtask bundle orb-plugin` → `.vst3` in `target/bundled/`. |

## 2 — How they connect (dependencies read in the `Cargo.toml` files)

```
rbs            (serde/serde_json only — base, no internal deps)
rbm            → orb-engine, rbs
orb-engine     → rbs; [opt] orb-vst3-host; dev: rbm, orb-testkit
orb-cli        → rbs, orb-engine, rbm
orb-player     → orb-engine (+ cpal/rubato/rtrb/triple_buffer; feature midi→midir; feature web→wasm)
orb-play       → orb-cli, orb-engine, orb-player
orb-ui         → orb-engine, orb-player, rbs, rbm, orb-cli; [non-wasm] orb-player[midi], orb-vst3-host [opt]; [wasm] orb-player[web]
orb-ui-art     (resvg/image/base64 only — no internal deps)
orb-plugin     → orb-engine, orb-player, rbs, rbm, orb-ui, orb-cli; nice-plug 0.4.2
orb-worklet    → orb-player
orb-web        → orb-ui [wasm32 only]
orb-web-demo   → orb-player[web], orb-engine, rbs, rbm [wasm32 only]
orb-wasm-check → orb-engine, rbs, rbm
orb-testkit    → orb-cli, rbm
orb-vst3-host  (vst3-host/serde only — no internal deps)
xtask          → nice-plug-xtask
```

Data path: `orb-engine` (`frame::Engine`, 64 block) → `orb-player` (`Player`/`Audio`, cpal 1024-frame callback) → `orb-ui` (`model::Panel` → `link::Link` → `Command`s; `Snapshot` back) → web: `orb-ui::web` + `orb-web::start`, audio in `orb-worklet` (`orb_player::worklet::Host`) → VST: `orb-plugin` (`instance::OrbParams` ↔ `core::Core`, editor = `orb-ui` via `embed.rs`).

## 3 — Where each feature lives on master

- **Song/pattern:** `crates/orb-engine/src/song.rs`, `crates/rbs/src/json.rs`, `crates/orb-ui/src/pattern_json.rs`, `crates/orb-ui/src/document.rs`.
- **Sampler:** engine `crates/orb-engine/src/studio/sampler.rs` (+ `studio/mod.rs::Settings`); persistence in the `SMPL` chunk (`document.rs:263,306,487`, `app.rs:403,1254`).
- **MIDI:** player `crates/orb-player/src/midi.rs` + `midi_io.rs`; UI `crates/orb-ui/src/midi.rs` (Options > MIDI); the plugin receives host MIDI in `crates/orb-plugin/src/core.rs`.
- **FX/rack:** `RACK`/`RKIT` in `crates/orb-engine/src/rack.rs`; `RFXD` in `document.rs:188,213`; `RGEN` in `rgen.rs`; dedicated FX in `studio/dedicated.rs`.
- **GENERATE/LFO:** UI `generate.rs`, `random.rs`, `rgen.rs` (`RGEN` chunk: scale/key, LFOs `LfoState {rate, amount, mode}`, `LFO_PARAMS = [cutoff, reso, envmod, decay, accent]`); ORB `OGEN` chunk in `rbsx.rs`.
- **SOLO/MUTE:** UI only — `model.rs:405–413` (`solo: [bool; 4]`, `drum_mute/drum_solo: [[bool;12];2]`, "engine has no per-sound mute"); engine MIX in `song.rs:162–193`.
- **FLIP:** `model.rs:628` (`FLIP_FACES = [tr808f, tr909f]`); state in `generate.rs:429–515` / `rgen.rs`.
- **Skins:** `settings::Theme::{Modern, Classic}` (`settings.rs:147`); renderers `skin::svg::{modern, classic}`; art in `crates/orb-ui-art` → `assets/ui`. (There is no `Theme` type in `skin/`.)
- **Default kit:** `rbm::standard` (`assets/Standard.rbm`), `session.rs:124`.
- **`.rbse`/`.rbsx`:** `.rbsx` in `rbsx.rs` (`OGEN` chunk, v2). `.rbse` is the `CAT RBSE` container (the same chunks as RB40, a different catalog — Reborn accepts it, upstream rejects it): `Container::{Rb40, Rbse}` in `crates/rbs/src/lib.rs`, `orb convert --to-rbse` in `crates/orb-cli/src/convert.rs`, fork chunks `RACK`/`RKIT`/`RFXD`/`RGEN`/`SMPL`/`OGEN`.

## 4 — Branches (inventory 2026-12-05 ~22:40, main `197b566`)

40 local branches (incl. main), 36 remote. Locals without a remote: `integrate-303`, `web-mobile-fit`, `web-panel-fit`, `web-wide-plates`. Old bases (40–53 commits behind) need a rebase before any merge.

### Integrated into main (diff 0) — 10
| Branch | HEAD | What it was |
|---|---|---|
| `android-hybrid-apk` | `141a4a0` | Hybrid APK (WebView of the live app) |
| `integrate-303` / `web-303-wide` | `39c7554` / `ff4db6e` | Widening the 303 plates (same content) |
| `orb-303-clone` | `2b83396` | ORB-303 clone; merge `f2315ee` |
| `orb-338x-features` | `49e1727` | 10 ORB features (.rbsx, GENERATE/LFO) |
| `orb-808-909-clone` | `a890dfc` | ORB-808/909 clone; merge `2c919a1` |
| `sampler-909-engine` | `b0aa861` | 3-M4T1C sampler on the 909 engine |
| `web-mobile-fit` | `8592e15` | Web mobile adjustment (local-only) |
| `web-panel-fit` | `b16b953` | Panels fill a tall window (local-only) |
| `web-wide-plates` | `b56052d` | Modern rack mockup as target (local-only) |

### Integration queue (plano-sequencial.md)
| Branch | HEAD | What it changes | Status |
|---|---|---|---|
| `sampler-mix-column` | `bde7af0` | MIX on the sampler, faithful 909 copy | Integrating — reviewer MERGE, QC APPROVED |
| `midi-standalone` | `2d54b5e` | Standalone MIDI (sync, keyboards, Learn) | Certified — QC APPROVED, owner-approved 21:24; next after the sampler |
| `303-fundo-industrial` | `1e5b3f3` | 303 industrial background | Certified — QC APPROVED, reviewer MERGE 22:17 |
| `sampler-default-kit` | `919f9ab` | Embedded 11-lane kit | Certified — QC APPROVED, reviewer MERGE 22:36 |
| `fix-808-placa` | `6f413b9` | Removes the 808 mod window | Awaiting reviewer — QC APPROVED 22:42 |
| `layout-review-sampler-909` | `679e27b` | 909/808 voids, sampler faithful to the 909 | In progress |
| `808-skin-acid` | `e00bd4d` | 808 MIX-only | In progress |
| `fullscreen-no-deform` | `793f4f7` | Fullscreen without deforming | In progress (high priority) |
| `bestofthree-p0-bitcrusher-meters` | `cbe4816` | Bitcrusher + meters | Awaiting gates (VM) |
| `midi-to-303-patterns` | `7b7e3e5` | MIDI → patterns (1501 MIDIs) | Awaiting gates (VM) |
| `midi-pattern-editor` | `dcc0714` | MIDI pattern import/export core | In progress (1 test to fix) |

### After the queue / plan
| Branch | HEAD | What it changes | Status |
|---|---|---|---|
| `best-of-three` | `4252d87` | Best-of-three spec (docs only) | Plan item 12 (Phase 2) |
| `vst-plugin-4-canais` | `e04b115` | 4-channel VST3 suite | Awaiting queue (item 13) |
| `skills-from-forks` | `0e5fac7` | `release` skill from the WebBuild fork | Awaiting — merge to offer |
| `android-offline-apk` | `e20d5fd` | Offline APK + downloads | Awaiting — resume and release |
| `eng-plan` | `2623a90` | Engineering review plan | Awaiting — verify and integrate |
| `web-radio-fix` | `392fef0` | Radio advances on sparse frames | Awaiting — QC REJECTED (incomplete) |
| `web-front` | `2cf45ce` | Reborn plate on the logo line | Awaiting — QC REJECTED (incomplete) |
| `web-focus-fullscreen` | `133a726` | Fullscreen with focus on a module | Awaiting — verify and integrate |

### Unknown status (no verdict in the plan or in `state.md`)
| Branch | HEAD | What it changes |
|---|---|---|
| `ai-engine` | `9d12d47` | Reborn AI 303 track generator |
| `plan-deploy-revisao` | `4b5fd92` | Revised deploy plan (docs only) |
| `sampler-formats` | `72c4c99` | Sampler loads FLAC/OGG/AIFF-C |
| `web-303-mockup-fix` | `a6df823` | 303 mockup fix |
| `web-808-wide` | `8cfa0e8` | Widening the 808 plate |
| `web-909-wide` | `7a6b968` | Widening the 909 plate |
| `web-classic-wide` | `90c2e56` | Classic wide/modular/landscape skin |
| `web-fx-wide` | `ffe1e6d` | FX strip on top, modern skin |
| `web-modern-landscape` | `1b987ce` | Modern skin landscape pager |
| `web-sampler-load` | `384cd30` | Sampler plate in the dark v2 mockup |

Caveat: the `web-*` worktrees' `state.md` files are copies of main's `state.md` (same "Round 5" text), with no verdict of their own — that is why those branches stay "unknown status". The status source is `memory/plano-sequencial.md`.
