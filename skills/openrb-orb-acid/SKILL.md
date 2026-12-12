# OpenRB + ORB + Acid — the three codebases

Comparative map of the three OpenRB-338 forks and Reborn. Use when you need to know where everything is, what each codebase has, and which to use as a reference. **All repos below other than this one are READ-ONLY — never edit, never commit in them.**

## The four repos (verified 2026-12-05)

| Repo | Origin | HEAD at verification |
|---|---|---|
| Reborn 338 (ours) | `esaaraujo-lab/Reborn-338` | `197b566` |
| Upstream OpenRB-338 | `pingw33n/OpenRB-338` | `3c5f82b` |
| ORB-338X | lovkov-ops fork of `pingw33n/OpenRB-338` | `a48b117` |
| Acid-Recall | `smldms/Acid-Recall` | `89e6057` |

## What each one is

- **Upstream (pingw33n/OpenRB-338):** the Rust reimplementation of the ReBirth RB-338 2.01 audio engine, bit-exact. It is the base of all the others. A single SVG panel set, faithful to the original. No sampler, no skins, no finished MIDI, no VST in the ORB fork.
- **ORB-338X:** upstream fork with extra features for the two 303s. It has no MIDI, VST, or ReWire ("standalone application only"). It has no skin system — a mod changes the sounds, not the visuals.
- **Acid-Recall:** performance-oriented upstream fork. Single Graphite (dark) interface, 8-lane sampler with WARP, 2 arpeggiators, pattern generator, MIDI Learn + Clock IN/OUT, TR patterns 16/32/64, `.recall` projects, DX12 default on Windows, ASIO/WASAPI. Stable 1.1.0 release on 2026-12-02.
- **Reborn 338:** our fork. Everything from upstream + 3-M4T1C sampler (909 engine), `.rbse`/`.rbsx` formats, two skins (classic/modern), ORB 303/808/909 clones, standalone MIDI, Reborn AI, sample library on GitHub.

## Crates — who has what

| Crate | Upstream | ORB | Acid | Reborn |
|---|---|---|---|---|
| `rbs` (`.rbs` 4.2 format) | yes | yes | yes | yes |
| `rbm` (`.rbm` mods) | yes | yes | yes | yes |
| `orb-engine` (bit-exact engine) | yes | yes | yes | yes |
| `orb-cli` (`orb` bin) | yes | yes | yes | yes |
| `orb-play` (plays without UI) | yes | — | — | yes |
| `orb-player` (real time) | yes | yes | yes | yes |
| `orb-ui` (egui desktop) | yes | yes | yes | yes |
| `orb-ui-art` (SVG generator) | yes | yes | yes | yes |
| `orb-plugin` (VST3) | yes | — | — | yes |
| `orb-testkit` (external inputs) | yes | yes | yes | yes |
| `orb-web` / `orb-worklet` / `orb-web-demo` / `orb-wasm-check` | yes | `orb-web` only | — | yes |
| `orb-fs` | — | yes | — | — |
| `orb-vst3-host` (VST3 host) | — | — | — | yes (spike) |

## ORB-338X's 10 features (README "New in ORB-338X")

1. **GENERATE** — menu on each 303's RNDM: 37 scales, GENERATE/ALTER/SHIFT/RESET, UNDO/REDO. `crates/orb-ui/src/generate.rs`, `scale.rs`, `random.rs`.
2. **LFO** — on CUTOFF, RESO, ENV MOD, DECAY, ACCENT: RATE/AMOUNT, sync, sine/random sine. `crates/orb-ui/src/lfo.rs`.
3. **Step LEDs** — 16 LEDs: green edits, red inside the length, yellow playing. Parts `assets/ui/step*led_*.svg`.
4. **Waveform as 2 images** — clickable saw/square under TUNE. `switch_wave_0/1.svg`.
5. **Pitch preview** — a key in pitch mode plays the note (0.5 s render on a second engine). `crates/orb-ui/src/audition.rs`.
6. **`.rbsx`** — `.rbs` + `OGEN` chunk (GENERATE/LFO/FLIP/effects). `crates/orb-ui/src/rbsx.rs`.
7. **Inter** — labels, logo, and windows. `assets/fonts/Inter-Medium.ttf`, `crates/orb-ui/src/fonts.rs`.
8. **Volumes** — new song: 808 +5 dB, 909 +3.2 dB. `crates/orb-engine/src/frame/mod.rs` (`DRUM_GAINS`).
9. **SOLO/MUTE** — per mixer channel and per drum lane. `crates/orb-ui/src/model.rs:358-369`.
10. **Unified pattern/song settings** — knobs/faders/EQ do not change when switching mode. (Exact code location not pinpointed.)
- Extras in the same README: pattern copy/cut/paste, 4-effect rack (RVRB, DELAY, DIST, PCF, CHO, FLA, PHA, COMP), per-channel EQ + LIMIT on the master, FLIP on 808/909, KIT menu.
- **Not implemented in ORB:** MIDI, VST, ReWire.

## Acid — what only it has

- **Graphite:** the single, dark, built-in interface. `docs/graphite.md`; `crates/orb-ui-art/src/graphite.rs`; colors `BACKGROUND #0e0e10`, `SURFACE #202023`, `ACCENT #d5e786` (lime green).
- **Meters:** `crates/orb-engine/src/studio/meter.rs` — per-sample peak, release 24 dB/s, peak-hold 1 s, CLIP latch 3 s, clip ≥ 1.0. Frames `assets/ui/meter_15x56_0..10.svg`.
- **8-lane sampler + WARP** (up to 16 anchors, snap, 16× zoom, ANALYZE BPM/TRANSIENTS), GATER/SIDECHAIN, 2 arpeggiators (`crates/orb-ui/src/arpeggiator/`), pattern generator (`crates/orb-ui/src/generator/`, `docs/pattern-generator.md`), TRIM ±12 dB on the TRs, UNDO/REDO in the sampler, `.recall` projects.
- **Important correction — "Pitch Black Edition" is NOT an Acid skin.** It is a mod of the original ReBirth (`PBE2.rbm`, 3,623,024 bytes, sha256 `797ea0f74d6f…`): `docs/rbm.md:212`. There is no skin file with that name in Acid.
- **Does not have:** VST, web, Android, `.rbse`/`.rbsx`, classic/modern skins.

## Upstream — what only it has (and Reborn did not bring in)

- Its own backlog system (`backlog/` + CLI/MCP, milestones m-0…m-7, `Decide:` tasks) and the 4 `.claude/agents/` agents (chore, complex, worker, reviewer — read-only).
- Bit-exact test corpus + `orb-testkit` + Windows test machine (`docs/test_machine.md`).
- `docs/original_bugs.md`, `docs/rewire.md`, `docs/RBS42.txt`.
- Mature release: 6 targets, `.dmg`, AppImage, installers, portable mode (`.portable`), build-time version, draft release.
- Plugin: 4 effects as their own plugins, 22 drum outputs, pattern drag-out as a MIDI clip.

## Reborn — what only it has

- 3-M4T1C sampler (909 engine, 11 lanes + AC, SMPL v1 chunk in `.rbse`).
- `.rbse` formats (`CAT RBSE` container — the same chunks as RB40, a different catalog; Reborn accepts it, upstream rejects it) and `.rbsx` (`OGEN` chunk; GENERATE+LFO+SOLO subset in the `RGEN` chunk).
- Two skins (classic frozen at `15b3197`, modern default), industrial panels, ORB 303/808/909 clones.
- Standalone MIDI (sync master/slave, MIDI Learn, adaptive map, channels 1–5), MIDI → patterns conversion, MIDI pattern editor.
- Reborn AI (`ia-*` skills, offline-first complete-song generation).
- Sample library: repo `esaaraujo-lab/reborn-338-samples` (3,709 files, `index.json` read at runtime).

## When to use each as a reference

- **Bit-exact engine/DSP, `.rbs` format, corpus:** upstream (`docs/initial_investigation.md`, `docs/RBS42.txt`, `docs/original_bugs.md`).
- **303 features (GENERATE, LFO, LEDs, pitch preview, .rbsx):** ORB (`crates/orb-ui/src/generate.rs`, `lfo.rs`, `audition.rs`, `rbsx.rs`).
- **Panel geometry and art (SVG, layout, Inter):** ORB (`assets/ui/`, `assets/mockup/`) — Reborn cloned from here.
- **Meters, sampler with WARP, arpeggiators, pattern generator, Graphite:** Acid (`crates/orb-engine/src/studio/meter.rs`, `crates/orb-ui/src/generator/`, `docs/graphite.md`).
- **Deploy/release/plugin (mature model):** upstream (`docs/building.md`, `release.yml`, `scripts/validate-plugin.sh`).
- **Everything Reborn (rack, sampler, MIDI, skins, AI):** `memory/` + `ROADMAP.md` in this repo.

## Forks and extra repos (update 2026-12-05 13:12 → 2026-12-06 00:15)

Base: internal fork research notes (42 forks, 20 P0/P1/P2 items). **No new fork created since 2026-12-05 13:12** (the total went 42 → 43 by counting, with no new `created_at`; upstream with no new commits in the period).

### Updates in the known forks
- **deenbee/OpenRB-338 (F38)** — push 2026-12-06 00:11, 5 commits (evolution of item P0-1 ORB-TKR): 7-segment displays + transport + Maximize/Fullscreen + per-channel VU + page-follow (`6638c1f`); Song view with 4/8/16/All pages (`aa41c87`); updated README (`7124997`); snaps out of the GitHub release (`c24e75c`, `9e75651` — partially revokes P2-20).
- **lovkov-ops/OpenRB-338x (ORB)** — push 2026-12-05 22:48, 11 commits (almost all web): LTO in the web build, download 9.4 → 6.7 MB gzip (`edaf3e0`); portrait web app (`a27a17a`); sound on tap (`9d23fe3`); web Save `.rbsx` + Export `.rbs` (`269fe96`, `58f661c`); OTT THRES→MIX (`b8de3b2`); automation lamp; Rename/Delete/Share dialogs.

### Related repos that are NOT forks (origin of each item)
| Useful item | Origin |
|---|---|
| wasm MOD LAB → OpenRB engine bridge (303 pattern + knobs via AudioWorklet) | Marcoticx/OpenRB-338-WebBuild (created 2026-12-05 13:27, non-fork) |
| PATTERNS/ARRANGE/AUTOMATE/MIX stages + per-machine rail with meters | varyform/re-rebirth (20★, Web Audio, opens `.rbs`) |
| Web+native in Rust, WAV samples per voice, native MIDI | IvRogoz/rb-338-Craft (Rust+WASM) |
| 606 as 3rd drums; song in JSON | verytired/afterbirth (TS+Vite, Web Audio) |
| VST3 with `.rbs` import + MIDI export | Yakobo1970/x0x (VST3+standalone Windows) |
| Zero-build web deploy; accessible keyboard | mattohara42/squelch (pure JS, GitHub Pages) |
| Measured C++ engine, its own `.rbsx`, headless render (stalled project) | ljferdinand/reborn338 (C++17, `docs/HANDOVER.md`) |
| Mod bank for testing | peffre/ReBirth-RB-338 (30★, mod collection) |
| Physical MIDI mapping | gh0stless/Rebirth-RB338-Controller |
| Win64 installer of the original ReBirth 2.0.1 (+ NOCD patch) | VitalOverdose/Rebirth-Rebirthed_2026 |
| iPad / Android / PCF / Distort / Delay / ModLoader | tocoloro/iOpenRB-338, Kyoaikun/openrb-338-android (empty), gitribs/OpenRB-PCF/Distort/Delay/ModLoader (already known) |

No code was read beyond the listed READMEs and commit messages — to use any item above, read the origin repo first.
