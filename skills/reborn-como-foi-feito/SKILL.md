# How each feature was developed (OpenRB, ORB, Acid, Reborn)

The implementation path of each feature — which files, in what order, what came from where. Goal: knowing HOW each change was made, improve our repository. Basis: real code + `git log` + diffs. **Honest limit: the local ORB and Acid clones have their history squeezed into 1 single commit each — there is no `merge-base` and no introducing commit per feature in them.** The attribution below is by snapshot diff + `(this fork)` markers in the code + files that only exist in the fork. Where the log does not identify it, it says "not identifiable" — not invented.

## Reborn working pattern (ours)

Plan in `memory/*.md` → branch per front → commits with Change/Result/Testing sections → independent reviewer → merge into main (often as a merge commit). One commit per task; review fixes amend the same commit. See `skills/reborn-docs/SKILL.md` (repo rules) and `skills/reborn-qc-gates/SKILL.md` (reviewer).

## Reborn — how each big change was made

### 3-M4T1C sampler (T8)
- **Origin:** port of Acid-Recall's "Studio sampler" engine: `051ed06` (inert module), `8c36ff3` (core), `943bb83`/`105af8d` (Studio/bus wiring), `a67faa0` (AutoCut chop), row UI in `88f8c5b`/`ef6a230`. Files: `crates/orb-engine/src/studio/sampler.rs`, `studio/mod.rs`, `crates/orb-ui/src/app.rs`.
- **Formats:** `2787e38` — Symphonia (FLAC, OGG Vorbis, AIFF-C; `mp3.rs` becomes `symphonia.rs`, `studio/audio_file.rs`), 26 fixtures in `crates/orb-engine/tests/fixtures/sampler/`. REX2 remains unsupported (proprietary codec).
- **Rebuild on the 909 engine:** plan `memory/sampler-909-plano.md`, branch `sampler-909-engine`, steps 0–6: `962d5ef` (plan), `2787e38`, `c57086a` (rewrite: 11 lanes BD..RC + AC, 32×194-byte bank and 33-param block copied from `tr909.rs`, accent/flam mirroring `Tr909::step`; `markers.rs` and `warp.rs` deleted), `59a4547` (tick with shuffle), `e7f4d92` (row redesign), merged into main at **`2c919a1`** (2026-12-05). Persistence in the new `SMPL` chunk in `410e0db` (`crates/rbs/src/lib.rs`, `crates/orb-ui/src/document.rs`/`model.rs`/`menu.rs`); docs/save-reopen test in `b0aa861`.

### `.rbse` format
- `.rbse` = RBS 4.2 in the `RBSE` catalog instead of `RB40` (the same chunks, in the same order — only the four catalog bytes change; `docs/rbse.md`, branch `rbse-container`, commit `a630730`, merge pending): Reborn accepts both catalogs and parses the chunks identically; upstream rejects RBSE. Before (until 2026-12-06) `.rbse` was the RB40 `.rbs` + fork chunks directly under `RB40` — and that did NOT block upstream, which stores unknown chunks and plays the song (evidence in the project research notes). The fork chunks (documented in the `crates/rbs/src/lib.rs` header): `RGEN` (GENERATE, `098de50`), `RKIT`/`RACK` (rack and per-instance kits, `feace3a`), `RFXD` (dedicated FX, `1d0cfc5`), `SMPL` (sampler, `410e0db`). Tolerant parse: an unknown chunk is preserved; an old song without the chunks rewrites byte-identical. `6f57514` adds File > Export Standard .rbs (`document::standard_rbs` removes the fork's 6 chunks). The exact commit that introduced the `.rbse` extension **was not identified** (the chunks arrived one by one).
- The container lives in the code: `Container::{Rb40, Rbse}` in `crates/rbs/src/lib.rs` (`Song.container`, `parse` records, `write` emits the recorded one, `write_as` writes the other) + `orb convert --to-rbse` in `crates/orb-cli/src/convert.rs`.

### `.rbsx` + GENERATE (ORB-338X port)
- Plan `memory/orb-338x-features-plano.md` and `orb-338x-features-plano-parte2.md` (items 1–10 of the ORB README); owner decision on 2026-12-04 22:08 reversing the earlier "no-.rbsx".
- `098de50`: GENERATE port — `crates/orb-ui/src/generate.rs` (994 lines), `random.rs`, `scale.rs` (37 scales), `rng.rs`, `rgen.rs` (`RGEN` chunk), menu in `menu.rs`/`app.rs`.
- `49e1727`: open/save `.rbsx` — new `crates/orb-ui/src/rbsx.rs` (`OGEN` chunk; what Reborn does not have yet — LFO, sub, limit, mixer_fx, FLIP, lanes, solo/mute — travels verbatim in `Ogen.extra`); merged into main at **`f2315ee`** (2026-12-04 23:25), together with GENERATE.

### Two skins (classic / modern)
- `7bd18f7`: classic = the frozen panel from commit `15b3197` (624×625, no sampler row), SVGs in `assets/ui-classic` + table `assets/ui/classic.tsv`, via `skin::svg::classic`; the old classic bitmap was removed. Modern: mockup as layout target in `b56052d`/`907465d`/`a31af68`, plan in `memory/skin-topo-plano.md`.
- Build flags in `4514cb2`: Cargo features `rack-modular`, `skin-nova`, `fx-dedicado`, `vst-host` in `crates/orb-ui/Cargo.toml` + experimental CI job.

### ORB 303 / 808 / 909 clones
- Plans: `memory/orb-303-clone-plano.md`, `memory/orb-808-909-clone-plano.md`. Path repeated in all three: art in the generator (`crates/orb-ui-art/src/`, SVGs `assets/ui/bg_tr808.svg`, `bg_tr909.svg`, `bg_mix*.svg`, FLIP faces) → layout (`assets/ui/layout.tsv`, `rack_layout.rs`) → control wiring in the UI (`crates/orb-ui/src/app.rs`, `controller.rs`).
- 303: branch `orb-303-clone`, merge **`0d7d8ea`** (2026-12-05, 9 commits; includes LFO and mixer SOLO persistence in `GenState`/RGEN/OGEN). 808/909: branch `orb-808-909-clone`, merge **`197b566`** = current main (FLIP faces in `285067e`, wiring in `4d62e37`, persistence in `2618e37`).

### Standalone MIDI (off main)
- Branch `midi-standalone`, 9 commits, HEAD `2d54b5e`. Plan `90b75ab`; `2708114` (MIDI queue in the modules), `104e011` (device-channel notes → live play), `f4b468e` (MIDI Learn + adaptive map), `7c19d54` (port auto-detect), `8be1490` (slave clock: stops after 500 ms without clock, offset/delay), `0bc8d40` (Options > MIDI window), doc in `docs/midi.md` (`804c3b8`). Files: `crates/orb-player/src/`, `crates/orb-ui/src/app.rs`, `crates/orb-engine/src/`. Owner-approved 21:24 — next after the sampler.

### Modular rack + dedicated FX per instrument
- Plan: `memory/t9-rack.md` and `memory/rack-interaction-plano.md` (decision 2026-12-03). Module 5, Steps 1–5: `b5032a5` (dynamic layout, `rack_layout::build`), `34096b2` (menus), `b4f9d32` (collapse), `c0ad9da` (generic MIDI/audio slot: `ModuleSlot`, `MidiEvent`, `VstiDevice` over `orb-vst3-host`, `RACK` kind byte 8), `1d0cfc5` (dedicated PCF→Delay→Dist→Comp FX per instrument, `DedicatedFxState`, chunks `RACK` v2 + `RFXD` v1, 592×115 band). Per-instance kits: `f504d95` + `feace3a`.

### VST3 host (spike, T10)
- Research `memory/vst3-host-pesquisa.md` → plan `memory/vst3-plano.md` → spike outside the app in a separate worktree (branch `vst3-host-spike`): `7813924` creates the new crate `crates/orb-vst3-host` over `vst3-host` 0.11.2 (`HostedVsti`, `RealtimeVsti`, scan via `moduleinfo.json`, its own out-of-process probe; Dexed 1.1.1 renders 1 s offline); merged into main at **`7f2c4a0`** (2026-12-03, GO verdict). Phases 1–4 pending.

### VST3 plugin suite (T11) — plan + branch only
- Plan `memory/vst-plugin-suite-plano.md`. Unmerged `vst-plugin-4-canais` branch (e.g. `3968d7d` dedicated FX band per channel in the MIX column, `b162262` `.rbsx` in the plugin). The `crates/orb-plugin` crate itself comes from upstream (milestone m-7).

### Sample library and Reborn AI (off main)
- Default kit: branch `sampler-default-kit` HEAD `919f9ab` (11 WAVs in `assets/samples/default-kit/` via `include_bytes!`; reviewer MERGE 22:36). The complete library lives in the `esaaraujo-lab/reborn-338-samples` repo, not on main.
- Reborn AI: branch `ai-engine`, a single commit `9d12d47` (2026-12-04): dual engine — Python `tools/ai_engine.py` (5 styles, 12 scales, Markov walk, A/B/F arrangement, writes a complete `.rbs`) and Rust `crates/orb-engine/src/ai.rs` (same rules, its own xorshift64 RNG, wasm-safe); screen in `crates/orb-ui/src/ai_screen.rs`, mockup `site/img/ai-screen-mockup.jpg`. Phase 2 (808/909) pending.

## ORB-338X — how each feature was made

Pattern: **new module in `orb-ui`/`orb-engine` + UI wiring + `.rbsx` persistence + art cut from the mockup + test**.

- **GENERATE:** new `generate.rs` (menu), `scale.rs` (37 scales, KORG Gadget set), `random.rs` (xorshift64* RNG, `alter`/`rotate` = SHIFT). Wiring on the RNDM button (`app.rs`/`model.rs`/`layout.rs`); art cut from `assets/mockup/randomizer.svg`; test `crates/orb-ui/tests/generate_menu.rs`. Nuance: upstream ALREADY had a randomizer (`randomizer.rs`, task-379, 11 scales) — GENERATE is a reformulation of it, not an addition over a randomizer-less upstream.
- **LFO:** new `lfo.rs` (`PARAMS=[cutoff,reso,envmod,decay,accent]`, RATE/AMOUNT, SYNC_BEATS, sine vs random sine). **There is no LFO DSP in the engine** — the modulated value is computed in the UI and sent as the knob's live value via `link.rs`; comment in `frame/mod.rs:588`. Persistence in `rbsx.rs` (`GenState.lfo`). Test `crates/orb-ui/tests/lfo.rs`.
- **Step LEDs:** new `kind="stepled"` — `app.rs:1080`, `model.rs:2267` (`stepled_sel`/`stepled_play`/`stepled_on`), test in `model.rs:2386`. Art `stepled_*`/`stepnum_*`.
- **Clickable waveform:** slider replaced by two figures — `app.rs:1166`, `cuts.rs:797-839`, `parts.rs:541`, `layout.rs:316`. The controller is the original switch (`behavior.rs:151`).
- **Pitch preview:** new `audition.rs` — its own second engine: loads the song as the panel shows it, puts the note on the 1st step, silences the other channels, renders 0.5 s (`FRAMES=26_460`), and plays it as a preview. Same mechanism for clicking the drum name (`render_drum`).
- **`.rbsx`:** new `rbsx.rs` — `OGEN` chunk (`TAG=b"OGEN"`, header `"ORB-338X GENERATE 2"`), body in `name=value` text per line. `GenState` stores: scale/key, LFOs, SOLO/MUTE, FLIP, `step_own`, sub-oscillator, limiter, `mixer_fx`, automation lanes. A saved `.rbs` stays pure RBS 4.2. Test `crates/orb-ui/tests/rbsx.rs`.
- **Inter:** double path — `fonts.rs` (Inter-Medium via `include_bytes!` for menus/dialogs) + `orb-ui-art/src/font.rs` (Inter-SemiBold as outlines in the labels, no `<text>` in the SVG).
- **Volumes:** `frame/mod.rs:2420-2430` — `DRUM_GAINS=[1.79, 1.44]`, flag `FORK_DRUM_GAIN`, applied in `frame/mod.rs:2240`. **It is not an engine default:** enabled by the app (`main.rs:229`, `web.rs:924`); with the flag off, the sound is bit-for-bit the original.
- **SOLO/MUTE:** `model.rs:358-369` (`solo/mute: [bool;4]`, `drum_solo/drum_mute: [[bool;12];2]`), `apply_channels` (`:672-688`), `clear_channels` (`:723-728`). Persistence in `rbsx.rs`. Art: mockups `solo_808.svg`/`solo_909.svg`.
- **Unified settings:** `frame/mod.rs:1396-1398,2444-2454,2997` — flag `FORK_SHARED_MODES` / `set_fork_shared_modes(on)`, enabled in `main.rs:231` and `web.rs:925`. Not to be confused with `settings.rs` (app preferences TOML).
- **4-effect rack:** `frame/mod.rs:541-688` — `slots: [u8;4]`, `DEFAULT_SLOTS=[DELAY,DIST,PCF,RVRB]`. New DSP (ORB only): `reverb.rs` (Freeverb), `modfx.rs` (CHO/FLA/PHA), `dist_kinds.rs` (8 kinds), `tape.rs` (TAPE in the delay), `ott.rs` (OTT in COMP). UI: slot menu per section + faces in `assets/mockup/panel_fx.svg`.
- **Per-channel EQ + LIMIT:** `eq.rs` (RBJ biquads, LO 100 Hz / MID 2.5 kHz / HI 8 kHz, ±12 dB; neutral = bit-for-bit original), `limiter.rs` (look-ahead, −0.3 dB ceiling).
- **FLIP 808/909:** `model.rs:12,1355-1470` — `tr808f`/`tr909f` sections, `flipped()`, `flip_lamp()`, PAN per sound; engine `voices.rs` (`VoiceMix`/`GroupChain`) + `step_own.rs`. Art: `flip_808.svg`/`flip_909.svg`.
- **KIT menu:** `kit_menu.rs` — its own kit per drum machine; persisted in `rbsx.rs` (`kits: [Option<String>;2]`).
- **Pattern Copy/Cut/Paste:** `pattern_clip.rs` — `"ORB-338X pattern 1"` text on the system clipboard; wiring in `cell_menu.rs` + Edit menu + Cmd/Ctrl+C/X/V shortcuts. Tests `pattern_clip.rs`, `pattern_clipboard.rs`.
- **Art (mockups → SVG):** source `assets/mockup/` (user drawings, 624×510); cut in `mockup.rs` (`Mockup::shapes`) + `cuts.rs` (control = group by child-index chain; section background = what is left); generation in `orb-ui-art/src/lib.rs::generate()`. The logo stays generated (`parts.rs`), not cut.
- **Web (two things):** (1) sound test `crates/orb-web` — WASM without glue (`orb_alloc`/`orb_load`/`orb_render`), `www/worklet.js`, build `scripts/web-build.sh`; (2) complete web app (`orb-ui/web` + `web.rs`) via Trunk (`web/Trunk.toml`), sound via `web/fifo-worklet.js` (70 ms FIFO), packaged by `scripts/web-app.sh` → `dist/web/ORB-338X-web.zip`.
- **2026-12-05 22:48 update (11 commits, almost all web):** web build with LTO (download 9.4 → 6.7 MB gzip, `edaf3e0`); portrait web app (`a27a17a`); sound on tap (`9d23fe3`); web Save as `.rbsx` / Export `.rbs` (`269fe96`, `58f661c`); OTT: THRES becomes MIX (`b8de3b2`); green lamp on an automated parameter; Rename/Delete/Share dialogs.

## Acid-Recall — how each feature was made

Recurring pattern: **new module in `orb-engine`/`orb-ui` (or `orb-player`) + UI/rack wiring + Studio project persistence + tests + matching `docs:` commit**. Introducing commit not identifiable for Graphite, GATER/SIDECHAIN, arpeggiators, generator, and TRIM (consolidated before the log's 60-commit cut, probably in squashed history) — not invented.

- **Graphite:** `graphite.rs:recolor()` replaces `#hex` tokens exactly once; `surface_colors()` maps 17 legacy colors to Graphite; `flatten_headers()` removes overlay/bevel; `knob()`/`steps()` redraw knobs and steps. It enters the binary via `build.rs`: calls `graphite::all()`, writes each part to `$OUT_DIR/graphite/<name>.svg`, and generates `parts_gen.rs` with `PARTS` via `include_bytes!`.
- **Meters:** `studio/meter.rs` — display only, no DSP/allocation in the callback: `Meter::sample()` (non-finite becomes 2.0, lights overload), `finish()` every 64 frames — release 24 dB/s, peak-hold 1 s, CLIP latch 3 s. Commits `14bba15`, `508a561`.
- **8-lane sampler + WARP:** `studio/sampler.rs` (`LANES: 8`, OneShot/AutoCut/Gate/Loop modes, `warp`, `warp_bpm`, `warp_markers`), `sampler/warp.rs` (WSOLA — waveform-similarity overlap-add), `markers.rs`, UI in `studio/warp_editor.rs`, `transients.rs`, `history.rs` (load/unload undo/redo). Commits: `de59dfb` (Warp), `4b6aad2`, `0a30647` (markers), `049b8b6`, `74723a4`, `26662db` (BPM), `218d95a` (playheads).
- **GATER/SIDECHAIN:** `sidechain.rs` (`Config { enabled, source Tr808/Tr909/Both, instrument 1–11 }`, `Ducker` attack 1 ms / hold 10 ms / slew 2 ms; outside RBS), `orb-ui/src/sidechain.rs`, per-lane `gater_*` fields in the sampler. Path: ducking by TR trigger counters, without changing the original instruments' DSP.
- **Arpeggiators:** `arpeggiator.rs` (+ `ui.rs`) — non-destructive previews applied as ordinary TB patterns, 9 chords, one per TB.
- **Pattern generator:** `generator.rs` (+ `rhythms.rs`, `ui.rs`) — seeded, deterministic generator; only pattern data changes, synthesis stays in the engine. Minor/Dorian/Phrygian/Pentatonic/Major scales.
- **MIDI Learn + Clock:** `midi.rs` (Windows WinMM backend, no extra dependency), `midi/context.rs`, `midi/preset.rs`, `midi/sync.rs` (`Mode { Off, Master, Slave }`, `Config { output_delay_ms: 30, input_offset_ms: 0 }`, 24 PPQN, SPP), `orb-player/src/clock.rs`. Learn: right-click → learn/remove, MAX 0–127, soft takeover. Commits `575b8b9`, `f995e38`, `859029d`.
- **TR patterns 16/32/64:** `studio/drums.rs` — "Studio-only drum pattern tails. The native first sixteen steps and RBS bytes stay intact": `Pattern { length: 0|32|64, steps: Vec<[u8; 12]> }`, `EXTRA_STEPS: 48`. UI with pages + COPY/PASTE/DUP/FOLLOW. Commits `a2ac5a9`, `6d366b0`.
- **TRIM:** not pinpointed precisely — partial evidence `studio/mod.rs:Settings.drum_gain_db: [f64; 2]` and commits `dff46ec`, `ef93c3a`. Do not invent the location.
- **`.recall` projects:** `studio/project.rs` — versioned container, `MAGIC b"ORB338S2"`, 256 MiB ceiling, FNV checksum per section; accepts `.recall` and `.orb338`; embeds song + 8 samples + IR + `Settings` (never external paths). Commits `0f1080c`, `3e59057`.
- **DX12 on Windows (1.1.0):** `graphics.rs:selected_backends()` picks the backend BEFORE creating the wgpu instance: `--graphics dx12|vulkan|auto` > `WGPU_BACKEND` > default (on Windows, DX12; Vulkan is not even enumerated — avoids the `igvk64.dll` crash). HEAD `89e6057` (PR #10 merge).
- **ASIO/WASAPI:** `orb-player/src/output.rs` (cpal) + `output/preferences.rs` (`Config { backend, device, sample_rate, buffer_frames, output_pair }`); UI in `audio.rs` (Preferences / Audio). ASIO arrives as a cpal host; `scripts/setup-asio.ps1`.
- **1.1.0 release:** `scripts/publish-acid-release.sh` — requires `GH_REPO` and `BUILD_SHA`; tag `acid-recall-v<version>`; asset `ACID-RECALL-Windows-x64.zip`; if the numbered release already exists, **never overwrites** — only recovers a failed upload of the same SHA; then updates the rolling `windows-preview` release.

## Upstream — how it organizes its own development

- `backlog/` with 341 tasks, milestones m-0–m-9, `backlog/docs/doc-001` (agent brief), governed by `backlog/config.yml` and `AGENTS.md`; work via the `backlog` MCP server or `backlog` CLI in the worktree — never editing `backlog/` by hand.
- Four agents in `.claude/agents/`: `agent-worker` (Sonnet, bounded work), `agent-complex` (Opus, IDA reverse engineering + bit-exact DSP), `agent-chore` (Haiku, mechanical), `agent-reviewer` (Haiku, read-only, merge/send-back verdict).
- The `@supervisor` orchestrates: each task becomes **a single commit** on its own branch/worktree, mandatorily passes the independent reviewer (never self-review), and only then enters main via `merge --squash`/fast-forward. A decision the task does not settle becomes a proposed `Decide:` task (16 occurrences in Reborn's `memory/state.md`).
- The engine is validated against renders of the original ReBirth run on a Windows test machine, and facts about the original go into `docs/`.
