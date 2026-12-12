# REBORN MASTER — branched map of the Reborn 338 skills

**Map of the Reborn skills published in this repository (`ia-*` + `qc-reborn-338` + development + development master + mod/song creation + Techno/Hard Techno/DnB) — one line per skill: what it covers, path, when to use it. Read this file first; after that, only the skill for what you are about to do.**

- Created on 2026-12-05; this is the public, English edition of the project's skill map.
- **Golden rule (2026-12-06):** every new lesson, discovery, decision, or procedure becomes a skill (or goes into an existing skill) in the right branch — nothing learned stays only in chat or buried in a note.
- **Skills rule (2026-12-10):** the project's skills must be well delineated, complete, and complex, and must talk to the other Reborn skills (referencing and being referenced, without duplicating content). The master skill may look up any information it needs to reach the goal; everything it researches that is relevant becomes a new mega skill, and skills already acquired are added to it. The development memory records and carries those skills.
- **Reborn AI hub:** `ia-master` routes any Reborn AI request to the right sub-skill (by link or slug) and creates new timbres. This file is the MAP (what exists, where it is, when to use it); `ia-master` is the ROUTER.
- **Maintenance rule:** when a Reborn skill changes, update its line here.

## 1 — Reborn AI: the engine (hub + core)

- **ia-master** — `skills/ia-master/SKILL.md` — **Reborn AI hub/router**; creates ANY NEW TIMBRE from the sub-skills. Use: when the request is "generate/build" and you do not know which skill to start with.
- **ia-patterns** — `skills/ia-patterns/SKILL.md` — **pattern generation engine and COMPLETE SONG generation** (303, 808, 909, sampler), offline-first. Use: to generate patterns or the whole track (patterns + arrangement).
- **ia-arquitetura** — `skills/ia-arquitetura/SKILL.md` — how Reborn AI is hosted, loaded, and run (skills on GitHub via jsDelivr, offline local cache, silent Python engine). Use: to decide where/how the engine runs.
- **ia-303-completa** — `skills/ia-303-completa/SKILL.md` — everything about the TB-303: synthesis, sequencer, and musical notation. Use: for the engine to generate and the user to program the 303.
- **ia-estilos** — `skills/ia-estilos/SKILL.md` — electronic music styles (BPM, bass, kick, 303 per style). Use: when generation needs a style (acid house, techno, deep house…).
- **ia-manual-rebirth** — `skills/ia-manual-rebirth/SKILL.md` — manual of the original ReBirth RB-338 (Propellerhead, 1998). Use: when the original behavior is in doubt.
- **ia-tb303-roland** — `skills/ia-tb303-roland/SKILL.md` — Roland's official TB-303 (Roland Cloud, 2019 manual). Use: as a reference for the official 303 sound/behavior.

## 2 — Reborn AI: synths (timbre recipes on the 303)

- **ia-synth-303** — `skills/ia-synth-303/SKILL.md` — the 303 reproducing itself and its acid variants. Use: for the reference acid timbre.
- **ia-synth-analog-mono** — `skills/ia-synth-analog-mono/SKILL.md` — analog mono synth recipes on the 303 (Minimoog, SH-101…). Use: to reproduce an analog mono bass on the 303.
- **ia-synth-analog-poly** — `skills/ia-synth-analog-poly/SKILL.md` — analog polyphonic synth recipes on the 303 (Juno-106, Prophet-5…). Use: to approximate poly pad/brass with 1 voice.
- **ia-synth-digital** — `skills/ia-synth-digital/SKILL.md` — digital and FM timbre recipes on the 303 (DX7, wavetable…). Use: to reproduce a digital/FM timbre on the 303.

## 3 — Reborn AI: input, output, and integrations

- **ia-mp3-midi** — `skills/ia-mp3-midi/SKILL.md` — MP3 → MIDI, remix, and inspired songs. Use: to transcribe a song and generate patterns inspired by it.
- **ia-mcps** — `skills/ia-mcps/SKILL.md` — MCPs integrated into the AI engine (engine as server and as client). Use: to expose the engine over MCP or widen what it reaches.
- **ia-apis-opcionais** — `skills/ia-apis-opcionais/SKILL.md` — optional free APIs (engine stays offline-first, no key). Use: when the user wants to enable API suggestions — keys only in the vault, never in a file.
- **ia-pattern-standalone** — `skills/ia-pattern-standalone/SKILL.md` — pattern generator in the standalone app (orb-ui + orb-player). Use: for the "Generate" button in the standalone pattern editor.
- **ia-pattern-web** — `skills/ia-pattern-web/SKILL.md` — pattern generator in the web app (orb-web, wasm). Use: for the "Generate" button in the web pattern editor.

## 4 — Reborn QC

- **qc-reborn-338** — `skills/qc-reborn-338/SKILL.md` — **certifies that a finished task complies with the roadmap and the plan, before it is reported as ready**. Use: ALWAYS when finishing a task — the agent runs it before reporting "done", and the lead runs it again before integrating.

## 5 — Project fronts (not skills — repo docs)

- **Roadmap** — `ROADMAP.md` — project phases and order. Use: to know what comes before/after.
- **Sequential queue** — `memory/plano-sequencial.md` — create → iterate → fix → iterate → deploy → next loop, and the order of the fronts. Use: to know what is in progress and what comes next.
- **Current state** — `memory/state.md` — state, decisions, and known reds. Use: before starting any front.
- **3-M4T1C sampler** — `memory/sampler-909-plano.md` + `memory/t8-sampler.md` — sampler as a 909 machine (samples, LOAD per lane, SMPL chunk). Use: for sampler work.
- **MIDI** — `memory/state.md` + `memory/plano-sequencial.md` (queue) — standalone MIDI, MIDI → patterns conversion, MIDI pattern editor. Use: for MIDI work.
- **VST** — `memory/vst3-plano.md` + `memory/vst-plugin-suite-plano.md` + `memory/vst3-host-pesquisa.md` + `memory/t10-daw.md` — VST3 host, suite of 5 plugins, DAW. Use: for VST/plugin work.
- **Skins and clones** — `memory/orb-303-clone-plano.md` + `memory/orb-808-909-clone-plano.md` + `memory/skin-topo-plano.md` — ORB 303/808/909 clones, skins per machine. Use: for visual work on the machines.
- **Modular rack** — `memory/t9-rack.md` + `memory/rack-interaction-plano.md` — rack, modules, dedicated FX. Use: for rack work.
- **ORB features** — `memory/orb-338x-features-plano.md` + `memory/orb-338x-features-plano-parte2.md` — GENERATE, LFO, LEDs, .rbsx, and the 10 features. Use: to bring in ORB-338X features.
- **Deploy** — `memory/deploy.md` — how the site is published (Pages, manual). Use: to deploy.
- **Samples (library)** — repo `esaaraujo-lab/reborn-338-samples`, `index.json` at the root — 3,709 files by style/type, without pack names. Use: to look up samples; the app reads `index.json` at runtime, with no new deploy.

## 6 — Development

- **openrb-orb-acid** — `skills/openrb-orb-acid/SKILL.md` — **comparative map of the 4 codebases** (Reborn, upstream, ORB-338X, Acid-Recall): what each one has, crates, the ORB's 10 features, Acid's Graphite/meters, when to use each as a reference. Use: before looking for anything in one of the repos.
- **reborn-deploy** — `skills/reborn-deploy/SKILL.md` — build, packaging, release, and deploy (scripts `build*.sh`, `package*.sh`, `qc.sh`, `validate-plugin.sh` + Actions `ci.yml`, `pages.yml`, `release.yml`, `standalone.yml`; Pages manual, release always DRAFT). Use: to build, package, validate the plugin, or deploy.
- **reborn-github-actions** — `skills/reborn-github-actions/SKILL.md` — the 4 workflows in detail (`ci.yml`, `pages.yml`, `release.yml`, `standalone.yml`): each one's triggers, how to deploy each thing (Pages manual, rolling standalone, release via tag always DRAFT), version format (UTC time), `github-pages` environment branch policy (only `main`), and the Windows rustc OOM. Use: to touch the workflows or deploy via Actions.
- **reborn-mobile-android** — `skills/reborn-mobile-android/SKILL.md` — Android APK: our hybrid WebView v1.0.2 (`android/build-apk.sh`, no Gradle, build-tools 34.0.0, JDK 17) + the `Kyoaikun/openrb-338-android` repo (native engine via JNI, 2 failed runs, APK never verified). Use: to build, install, or evolve the APK.
- **reborn-mobile-ios** — `skills/reborn-mobile-ios/SKILL.md` — iOS/IPA: the indicated repo `tocolo/iOpenRB-338` is **404** (re-confirmed on 2026-12-06) and there is nothing iOS in the repo — documents the gap and what is missing for an IPA to exist (shell, build, signing, distribution, validation). Use: before any iOS work.
- **reborn-motor** — `skills/reborn-motor/SKILL.md` — bit-exact engine (f64, no FMA, operand order), `.rbs`/`.rbse`/`.rbsx` formats, golden corpus. Use: when touching the engine, the formats, or the compatibility tests.
- **reborn-ui-arte** — `skills/reborn-ui-arte/SKILL.md` — vector art (`orb-ui-art`, `layout.tsv` 624×740, `panel.svg`, parts; never edit SVG by hand), geometry cloned from ORB, skins. Use: when touching visuals, panels, or controls.
- **reborn-docs** — `skills/reborn-docs/SKILL.md` — where each doc lives (`docs/`, `memory/`, `AGENTS.md`, `ROADMAP.md`). Use: to find (or write) documentation.
- **reborn-qc-gates** — `skills/reborn-qc-gates/SKILL.md` — gates (`qc.sh`, pinned fmt, clippy, corpus_golden), known failures (9 + `frame_cost`), the VM wall, the independent reviewer rule, commit/merge rules. Use: at the end of each task, before saying it is ready.
- **reborn-como-foi-feito** — `skills/reborn-como-foi-feito/SKILL.md` — **HOW each feature was developed** (the implementation path): sampler, `.rbse`/`.rbsx`, skins, ORB clones, MIDI, rack, VST3, and the ORB and Acid features, with files and commits. Use: to improve our repo knowing how each change was made.
- **reborn-codigo-master** — `skills/reborn-codigo-master/SKILL.md` — **complete architecture of master + ALL branches**: crates and modules, how they connect, where each feature lives, and the table of the 40 branches. Use: to quickly find where everything lives and what each branch did.
- **skill-master-desenvolvimento** — `skills/skill-master-desenvolvimento/SKILL.md` — **development master**: branched map of all dev skills (codebases, by area, QC/process), fed by `docs/engineering-manual.md`. Use: when the work involves touching code — read this master first.
- **reborn-vst3-suite** — `skills/reborn-vst3-suite/SKILL.md` — **the suite of 5 VST3 plugins** (full rack + 303/808/909/sampler, one installer): asks which 303, interlinked dedicated racks, MIDI flows (Convert to MIDI with automations, Import, drag), `.rbm` per instrument, phases and `Decide`s. Use: for work on the VST3 suite.
- **reborn-midi** — `skills/reborn-midi/SKILL.md` — **MIDI**: standalone (channels 1–5, Learn, slave clock — on main), MIDI → patterns conversion, MIDI pattern editor (smart import, mode, parts), MIDI in the plugin (note mode, Standard Mapping, clip/drag, 250 parameters, MIDI Learn). Use: for MIDI work.
- **reborn-controllers** — `skills/reborn-controllers/SKILL.md` — **controller library**: 205 maps, recognition + download/cache in standalone/Live PA, manual selection in the plugin, scanner, guided test and automatic map generator. Use: for controller support work.
- **reborn-plugins-opensource** — `skills/reborn-plugins-opensource/SKILL.md` — **open-source audio plugin state of the art in 2026** (JUCE/iPlug2/DPF/nice-plug frameworks, VST3/CLAP/AU/LV2/WAM formats and DAW adoption, egui/vizia/iced/webview UI, live MIDI: velocity→accent, legato→slide, bend/mod wheel, MIDI Learn, MPE/MIDI 2.0, pluginval/Steinberg validators, CI, signing/notarization, Surge XT/JC-303/Dexed/Cardinal/ChowDSP examples; P0/P1 synthesis of what to adopt without rewriting the plugin + Decides D-OSS-1..4). Use: before deciding a new format, framework/UI switch, MIDI Learn, CI validator, or release signing.
- **reborn-bitcrusher-meters** — `skills/reborn-bitcrusher-meters/SKILL.md` — **F38-BCSH bitcrusher + meters with CLIP** (3 modes, RATE/BITS/MIX/LEVEL, chunk `BCSH` v1; 6× 10 segments, release 24 dB/s, hold 1 s, latch 3 s). Use: for work on the Master Rack.
- **reborn-sampler-kit** — `skills/reborn-sampler-kit/SKILL.md` — **3-M4T1C sampler + default 11-lane kit** (909 engine, LOAD per lane, chunk `SMPL` v1, kit embedded in `App::fresh()`). Use: for work on the sampler or the kit.
- **roland-manuals** — `skills/roland-manuals/SKILL.md` — **Roland manuals (TR-909/TR-808/TB-303 hardware + Roland Cloud plugins)** as a living reference: tables per machine (voice, accent, flam, choke, decay, MIDI, pattern/song), comparison with the repo code, and prioritized fixes; `.RBS`→MIDI migration. Use: to fix a machine against the documented original or compare a Roland plugin parameter with our code.
- **plugin-tr-909** — `skills/plugin-tr-909/SKILL.md` (+ `SKIN.md`) — **Roland Cloud TR-909 Software (v1.1.3, TR-8S engine)**: all parameters, patches, samples, styles, rhythms, MIDI, flam in ms, COMP/BOOST per voice, LAST STEP/shuffle per voice; skin branched for Reborn. Use: to fix/implement any 909 feature against the plugin.
- **plugin-tr-808** — `skills/plugin-tr-808/SKILL.md` (+ `SKIN.md`) — **Roland Cloud TR-808 Software**: all parameters, patches, samples, styles, rhythms, MIDI, TUNE/DECAY/PAN/GAIN per voice, COMP per voice and per kit, rich sequencer; skin branched for Reborn. Use: to fix/implement any 808 feature against the plugin.
- **plugin-tb-303** — `skills/plugin-tb-303/SKILL.md` (+ `SKIN.md`) — **TB-303 Software Bass Line**: all parameters, patches, samples, styles, rhythms, MIDI, RANDOMIZE GENERATE/MODIFY, CONDITION/DRIVE/DELAY with TEMPO SYNC; skin branched for Reborn. Use: to fix/implement any 303 feature against the plugin and as a model for Reborn AI.
- **plugin-tr-707** — `skills/plugin-tr-707/SKILL.md` (+ `SKIN.md`) — **Roland Cloud TR-707 Software**: all parameters, patches, samples, styles, rhythms, MIDI, first PCM machine (8 variations A–H, last step per instrument); skin branched for Reborn. Use: to bring the 707 in as a new Reborn machine.
- **plugin-re-201** — `skills/plugin-re-201/SKILL.md` (+ `SKIN.md`) — **RE-201 Space Echo**: all parameters, patches, styles, modes, multi-tap (3 heads, 12 modes), filter in the feedback, spring, sync by note; skin branched for Reborn. Use: to bring the tape echo into the effects rack (Delay).
- **plugin-jv-1080** — `skills/plugin-jv-1080/SKILL.md` (+ `SKIN.md`) — **JV-1080 Software**: all parameters, patches (512 decoded), samples (1,083 waves), styles, rhythms, 4-tone × 142-param architecture, 79 MFX, rhythm kit per key; skin branched for Reborn. Use: for Reborn AI timbres and as a model for the sampler rhythm kit.
- **plugin-jupiter-8** — `skills/plugin-jupiter-8/SKILL.md` (+ `SKIN.md`) — **JUPITER-8 Software**: all parameters, patches, styles, rhythms, architecture (877 params, 43 blocks), CONDITION + CIRCUIT MOD, arpeggiator + sequencer; skin branched for Reborn. Use: for Reborn AI timbres (Jupiter-8 recipe) and a future instrument.
- **reborn-copiar-patterns** — `skills/reborn-copiar-patterns/SKILL.md` — **copy patterns from one RBS song to another** (File > Copy Patterns from Another Song...; pattern vs TRAK automation vs live sound; Decides D-CP-1..6 approved; `Engine::copy_machine`, tag 38 `COPY_MACHINE`). Use: for work on copying patterns between songs.
- **reborn-colecoes** — `skills/reborn-colecoes/SKILL.md` — **linked mods and RBS bank** (`orb web-index --owner/--exclude-dir`, 1999 folder excluded, Elton Matic first, diagnosis of the rejected `.rbs`). Use: for work on the collections (mods/songs) or on diagnosing an `.rbs` the app refuses.
- **reborn-timbres** — `skills/reborn-timbres/SKILL.md` — **timbres in parallel GitHub projects** (6 repos: Open303 MIT, jc303, ReplicantTr8s, Vinegar303, mpc-vst-open303, Replicant303Android; catalog of 81 timbres; Decides D-1/D-2/D-3 approved). Use: for the faithful 303 engine (RBR Phase 2) and factory banks.
- **reborn-erros-acertos** — `skills/reborn-erros-acertos/SKILL.md` — **mistakes and successes: what worked and what did not, fed during constant development** (97 entries with evidence — E-REV 8, E-ENG 10, E-VST 12, E-WEB 11, E-MOD 20, E-SKL 7, E-BKP 17, E-VM 12 — by area, with the standing rule; living-skill feeding process in §1: record BEFORE reporting "done"). Use: before starting any front (check whether the mistake is already listed) and when finishing (record the new lesson).

## 7 — Mod and song creation (Black Tie front — `.rbm` mods and `.rbs` demos by Black Tie (Elton Matic))

- **reborn-criacao-mods-songs** — `skills/reborn-criacao-mods-songs/SKILL.md` — **CONSOLIDATED SKILL (rewritten 2026-12-09): all information and requirements for creating mods and RBS music in one place** (map of the 46 slots + correct slot, harmony, volume — ceiling −6 dBFS, no clipping, volume equal to ReBirth/community — no repeated samples, specs per style, double slots, covers/names, demo RBS with intro→build→drop→breakdown→drop2→outro template and 20/20 validation, workflow, sample sources). Use: to create or fix a mod and its demo — read this skill first, then the sub-skill for the step.
- **reborn-samples** — `skills/reborn-samples/SKILL.md` — **sample types and harmony inside a mod** (what each sample does, which frequency it lives in, map of 46 slots and 5 double slots, −6 dBFS ceiling, Decides D-1 to D-4). Use: to analyze and fix a mod, before assembling any kit.
- **reborn-teoria-musical** — `skills/reborn-teoria-musical/SKILL.md` — **music theory for creating mods and demo songs** (scales and modes, chords and progressions, harmony, melody, rhythm, timbre and dynamics, track structure, kit key). Use: before writing a bass line or a 303 melody.
- **reborn-musica-eletronica** — `skills/reborn-musica-eletronica/SKILL.md` — **synthesis, sound design, and dancefloor mixing** (kicks, basses, leads, pads, effects, basslines, breaks, automation, mixing; project specs: deep 303, 5–7 min, hard techno 159–160 BPM, DnB 170–176 varying). Use: to design the mod sounds and mix the demo.
- **reborn-psicologia-musical** — `skills/reborn-psicologia-musical/SKILL.md` — **how music affects the listener and the dancefloor** (tension and release, energy arc, expectation, drops, euphoria, psychology of repetition; intro→build→drop→breakdown→drop→outro arc with the peak on the second drop). Use: to decide WHEN and WHY to use each sound in the demo arrangement.
- **ia-drum-and-bass** — `skills/ia-drum-and-bass/SKILL.md` — **Drum and Bass in depth** (14 substyles of the 250 Black Tie DnB mods with BPM/drums/bass/mood/kit, sub/reese/break/snare/303/riff sound design, harmony per substyle with scales and progressions, arrangement and per-slot harmonization checklist). Use: to harmonize or create a DnB mod and its demo — read this skill after `reborn-samples` and before swapping any sample.

## 8 — Techno and Hard Techno: deep dive for perfect harmonization (basis of the harmony check of the 200 Black Tie mods)

- **ia-techno** — `skills/ia-techno/SKILL.md` — **Techno in depth** (Detroit, Berlin, minimal, dub, industrial, acid substyles; sound design per substyle; harmony and melody — modes, intentional dissonance vs defect, intervals to avoid in the bass; arrangement and energy; references; per-slot harmonization checklist). Use: to build or fix a techno mod — read this skill after `ia-estilos`, before swapping any sample for harmony.
- **ia-hard-techno** — `skills/ia-hard-techno/SKILL.md` — **Hard Techno in depth** (hard techno, schranz, hardgroove, industrial hard techno, hardcore/gabber substyles; hardstyle as a neighbor — it is not techno; the kick as bass + rumble; harmony and melody at the extreme; arrangement and energy at 159–160 BPM; references; per-slot harmonization checklist). Use: to build or fix a hard techno mod — read this skill after `ia-estilos`, before swapping any sample for harmony.

> Not included in this public tree: the personal DJ/controller skills, the personal orders log, and the unimplemented mastering spec (see `skills/README.md`).
