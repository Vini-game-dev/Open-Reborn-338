# 3-M4T1C sampler + default kit — Reborn 338

The Reborn sampler: a 909 machine of samples, with the default 11-lane kit that every new song already brings loaded. Plan: `memory/sampler-909-plano.md`.

## The 3-M4T1C machine (ON MAIN, merge `2c919a1`, 2026-12-05)

- **It is a sample 909:** 11 lanes + AC (BD, SD, LT, MT, HT, RS, CP, CH, OH, CC, RC), step engine identical to the 909's (accent 0.8/2.0, flam), LOAD per lane, knobs per lane (FLAM/TUNE/DEC), MIX column **without DELAY and without PCF** (only PAN, fader, DIST/COMP), and **without a wave window** (the space belongs to the buttons). Dark panel + green wave, a faithful copy of the 909 with our colors.
- **Loaders:** WAV PCM/float, AIFF, MP3, FLAC, OGG Vorbis, AIFF-C. **REX2 NOT supported.** Samples are loaded **MANUALLY**, lane by lane.
- **Persistence:** chunk `SMPL` v1 in `.rbse` (32 patterns + parameters + embedded samples, 16 MiB ceiling; bad parse → `Unknown`, the song opens anyway). **`.rbs` has no room for a 5th device** — the sampler lives only in `.rbse`. Compatibility A implemented (sampler only in `.rbse`); B (mirroring, sacrificing the 909 in the exported `.rbs`) remains an owner option. File > Export Standard `.rbs` exists.
- **Recorded gaps:** the selected pattern does not persist in SMPL v1; the plugin's `adopt_as` returns before applying SMPL; the sampler has no `midi_event` (channel 5); the plugin does not go through `App::fresh()` (see below).

## Default kit — 11 lanes (ON MAIN, merge `8403a3e`, 2026-12-06)

- **Owner rule (2026-12-05): "a new song opens with the kit already loaded, without LOAD".** The 11 WAVs in `assets/samples/default-kit/` (4.31 MiB), embedded by `include_bytes!` like `Standard.rbm`, and loaded in `App::fresh()` (`crates/orb-ui/src/default_kit.rs`, `load_default_kit` + `Link::flush_backlog`). Old songs without SMPL open with an empty sampler; new songs open with the kit.
- **The 11 lanes:** BD = Riemann Kollektion Hard Techno Kicks 2 `Kick_01` (0.41 s); SD/CP/CH/OH/CC/RC = Black Octopus Hard Groove Techno (Vresh snare 0.65 s; Formed clap 0.37 s; Faktum closed hat 0.14 s; Lampah open hat 0.51 s; Pret crash 3.43 s; Lettuce ride 1.71 s); LT/MT/HT = `kortex-tom-004/008/001` (3.44 s / 2.76 s / 1.55 s — chosen by **duration** (longer = lower), not by listening); RS = `rimshot-004` (1.28 s). All stereo 24-bit 44.1 kHz.
- **Verified live (2026-12-06 11:50):** all 11 lanes active, audible drums, no error. Note: the "HH" label read in the zoom is the header — in code CH and OH are separate lanes, both loaded (`default_kit.rs`: `CH.wav` and `OH.wav`).
- **Kit origin:** the project's initial hard techno kit notes ("11 of 11") + repo `esaaraujo-lab/reborn-338-samples` (3,709 files: 2,075 one-shots, 116 loops, 1,514 MIDIs; `kit.json` per folder; the app reads `index.json` at runtime). The kit can be swapped lane by lane.
- **Gap:** the VST3 plugin does NOT go through `App::fresh()` — it starts with an empty sampler until the VST3 front wires the kit there (extension of item 13).

## Sampler MIX LED — the polarity lesson (2026-12-06)

- **Symptom:** the sampler already starts open with the default kit (correct), but its indicator LED showed disabled while it was active and playing.
- **Location correction:** the dark LED was NOT the PATTERN column one (`pattern_s3m.on`, lit in the screenshot) — it was the MIX column activity one (`mixs3m.activity`), the little dot at the top of the sampler row's MIX column.
- **Cause:** `Panel::channel_active` (`crates/orb-ui/src/model.rs:1969`) read `toggle_on("mixer{c+1}.mute")` as "channel on" for every channel. For 1–4 that is right (the flag is born ON and comes from the engine's `enabled` byte). But the sampler has NO channel in the `.rbs` mixer (only 4 channels): `mixer5.mute` is a UI mute flag — with no control in `layout.tsv`, never set, with no engine source — and the real bus enable is `sampler_enabled && !toggle_on("mixer5.mute")` (`app.rs:1338`). `channel_active(4)` was always false → LED always dark. Worse: the polarity was inverted — pressing the LED flipped `mixer5.mute`, which in the old code would light the LED with the bus muted.
- **Fix (`model.rs` only):** channel 4 uses the real bus enable (`sampler_enabled && !toggle_on("mixer5.mute")`), keeping solo; channels 0–3 untouched. Regression test `the_sampler_mix_activity_led_follows_the_sampler_bus`. Branch `fix-sampler-led`, merged into main `e6f5ca4`, **live verification OK** (2026-12-06 18:03: MIX LED lit with the others, goes dark with PATTERN off, mutes on tap).
- **Standing rule:** `mixerN.mute` has two polarities under the same name — `mixer1-4.mute` = "channel on", `mixer5.mute` = "muted". Whoever reads `channel_active` must know that.

## Where everything is

- Kit: `crates/orb-ui/src/default_kit.rs`, `assets/samples/default-kit/`.
- Machine: `crates/orb-engine/src/` (909 engine), `crates/orb-ui/src/` (sampler panel), `SMPL` chunk in `crates/rbs/src/lib.rs`.
- Library: repo `esaaraujo-lab/reborn-338-samples` (`samples/<style>/<type>/`, `kit.json`, `index.json`).
- Plans: `memory/sampler-909-plano.md`, `memory/plano-sequencial.md` (items 1, 6, 12, 18 — Acid loop slicer / WARP).
