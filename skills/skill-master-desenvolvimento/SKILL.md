# DEVELOPMENT MASTER — branched map of the Reborn 338 development skills

**Map of the development skills (code, deploy, docs, QC, history) — one line per skill: what it covers, path, when to use it. Read this file first when the work involves touching Reborn code; after that, only the skill for what you are about to do.**

- Created on 2026-12-05, alongside the Reborn master (`skills/skill-master-reborn/SKILL.md`), which points here.
- **Golden rule (2026-12-06):** every new lesson, discovery, decision, or procedure becomes a skill (or goes into an existing skill) in the right branch — nothing learned stays only in chat or buried in a note.
- **Maintenance rule:** when a development skill changes, update its line here.

## 0 — Fed by the technical manual

This skill is fed by the branched technical manual, `docs/engineering-manual.md`. **The manual is the source; this skill points to chapters and summarizes procedures — no duplicated content.** When a procedure changes, the manual chapter is updated first and the branch summary here is adjusted to match.

| Branch of this skill | Manual chapter (`docs/engineering-manual.md`) |
|---|---|
| Codebases & architecture (§1: `openrb-orb-acid`, `reborn-como-foi-feito`, `reborn-codigo-master`) | 1 Architecture & crates |
| Engine & formats (`reborn-motor`) | 2 Engine & formats |
| UI & art (`reborn-ui-arte`) | 3 UI & skins |
| MIDI (`reborn-midi`) | 4 MIDI & live playing |
| VST3 suite & plugins (`reborn-vst3-suite`, `reborn-plugins-opensource`, `plugin-*`, `roland-manuals`) | 5 VST3 suite |
| Live performance & standalone parity (procedures in `reborn-midi` / `reborn-ui-arte`) | 6 Live PA & standalone parity |
| Web & Pages (`reborn-deploy`, `reborn-github-actions`, `reborn-mobile-android`, `reborn-mobile-ios`) | 7 Web & Pages |
| Collections & timbres (`reborn-colecoes`, `reborn-timbres`, `reborn-copiar-patterns`, `reborn-sampler-kit`) | 8 Collections & radio |
| Build, QC & release (`reborn-qc-gates`, `qc-reborn-338`, `reborn-deploy`, `reborn-github-actions`) | 9 Build/test/release |
| Process & repo rules (`qc-reborn-338`, `reborn-docs`, `reborn-erros-acertos`) | 10 Contributing & repo rules |
| Known failures & lessons (`reborn-qc-gates`, `reborn-erros-acertos`) | 11 Known issues |

## 1 — The codebases (what each one has)

- **openrb-orb-acid** — `skills/openrb-orb-acid/SKILL.md` — **comparative map of the 4 codebases** (Reborn, upstream, ORB-338X, Acid-Recall) + forks and extra repos (F38, WebBuild, re-rebirth, afterbirth, x0x…): what each one has, crates, the ORB's 10 features, Acid's Graphite/meters, origin of each useful item. Use: before looking for anything in one of the repos.
- **reborn-como-foi-feito** — `skills/reborn-como-foi-feito/SKILL.md` — **HOW each feature was developed** (the implementation path, not just the result): sampler, `.rbse`/`.rbsx`, skins, ORB clones, MIDI, rack, VST3, and the ORB and Acid features, with files and commits. Use: to improve our repo knowing how each change was made.
- **reborn-codigo-master** — `skills/reborn-codigo-master/SKILL.md` — **complete architecture of master + ALL branches**: crates and modules, how they connect (engine → player → UI → web/VST), where each feature lives, and the table of the 40 branches (integrated, queue, after the queue, unknown status). Use: to quickly find where everything lives and what each branch did.

## 2 — By area

- **reborn-motor** — `skills/reborn-motor/SKILL.md` — bit-exact engine (f64, no FMA, operand order), `.rbs`/`.rbse`/`.rbsx` formats, golden corpus. Use: when touching the engine, the formats, or the compatibility tests.
- **reborn-ui-arte** — `skills/reborn-ui-arte/SKILL.md` — vector art (`orb-ui-art`, `layout.tsv` 624×740, `panel.svg`, parts; never edit SVG by hand), geometry cloned from ORB, skins. Use: when touching visuals, panels, or controls.
- **reborn-deploy** — `skills/reborn-deploy/SKILL.md` — build, packaging, release, and deploy (scripts `build*.sh`, `package*.sh`, `qc.sh`, `validate-plugin.sh` + Actions `ci.yml`, `pages.yml`, `release.yml`, `standalone.yml`; Pages manual, release always DRAFT). Use: to build, package, validate the plugin, or deploy.
- **reborn-docs** — `skills/reborn-docs/SKILL.md` — where each doc lives (`docs/`, `memory/`, `AGENTS.md`, `ROADMAP.md`) and the fact that **there is no dedicated user manual**. Use: to find (or write) documentation.
- **reborn-qc-gates** — `skills/reborn-qc-gates/SKILL.md` — gates (`qc.sh`, pinned fmt, clippy, corpus_golden), known failures (9 + `frame_cost`), the VM wall, the independent reviewer rule, commit/merge rules. Use: at the end of each task, before saying it is ready.
- **reborn-github-actions** — `skills/reborn-github-actions/SKILL.md` — the 4 workflows (`ci`, `pages`, `release`, `standalone`), triggers, deploys (Pages manual, rolling `standalone-latest`, release via tag always DRAFT), UTC version, `github-pages` branch policy, Windows OOM. Use: to deploy.
- **reborn-mobile-android** — `skills/reborn-mobile-android/SKILL.md` — hybrid APK v1.0.2 (`build-apk.sh` without Gradle), online + offline pending, Kyoaikun repo. Use: for work on the Android APK.
- **reborn-mobile-ios** — `skills/reborn-mobile-ios/SKILL.md` — iOS/IPA: iPad repo 404, total gap (no pipeline, no code). Use: to know what is missing for an IPA to exist.
- **reborn-vst3-suite** — `skills/reborn-vst3-suite/SKILL.md` — the suite of 5 VST3 plugins (asks which 303, interlinked racks, Convert to MIDI with automations). Use: for work on the VST3 suite.
- **reborn-midi** — `skills/reborn-midi/SKILL.md` — MIDI in the standalone, MIDI → patterns conversion, MIDI pattern editor, MIDI in the plugin. Use: for MIDI work.
- **reborn-plugins-opensource** — `skills/reborn-plugins-opensource/SKILL.md` — open-source state of the art 2026 (frameworks, formats, UI, live MIDI/learn, validators/CI/signing) and what to adopt in our plugin without rewriting. Use: before deciding format/framework/UI/learn/validator/signing.
- **reborn-bitcrusher-meters** — `skills/reborn-bitcrusher-meters/SKILL.md` — F38-BCSH bitcrusher + meters with CLIP (chunk `BCSH` v1). Use: for work on the Master Rack.
- **reborn-sampler-kit** — `skills/reborn-sampler-kit/SKILL.md` — 3-M4T1C sampler + default 11-lane kit (chunk `SMPL` v1). Use: for work on the sampler or the kit.
- **roland-manuals** — `skills/roland-manuals/SKILL.md` — Roland manuals (TR-909/TR-808/TB-303 hardware + Roland Cloud plugins) as a living reference: tables per machine, comparison with the code, and prioritized fixes; `.RBS`→MIDI migration. Use: to fix a machine against the documented original.
- **plugin-tr-909** — `skills/plugin-tr-909/SKILL.md` (+ `SKIN.md`) — TR-909 Software (v1.1.3, TR-8S engine): parameters, patches, samples, styles, rhythms, MIDI, flam in ms, COMP/BOOST per voice, LAST STEP/shuffle per voice; branched skin. Use: for work on the 909 against the plugin.
- **plugin-tr-808** — `skills/plugin-tr-808/SKILL.md` (+ `SKIN.md`) — TR-808 Software: parameters, patches, samples, styles, rhythms, MIDI, TUNE/DECAY/PAN/GAIN per voice, COMP per voice and per kit; branched skin. Use: for work on the 808 against the plugin.
- **plugin-tb-303** — `skills/plugin-tb-303/SKILL.md` (+ `SKIN.md`) — TB-303 Software Bass Line: parameters, patches, samples, styles, rhythms, MIDI, RANDOMIZE GENERATE/MODIFY, CONDITION/DRIVE/DELAY; branched skin. Use: for work on the 303 against the plugin and as a model for Reborn AI.
- **plugin-tr-707** — `skills/plugin-tr-707/SKILL.md` (+ `SKIN.md`) — TR-707 Software: parameters, patches, samples, styles, rhythms, MIDI, first PCM machine (8 variations A–H, last step per instrument); branched skin. Use: to bring the 707 in as a new machine.
- **plugin-re-201** — `skills/plugin-re-201/SKILL.md` (+ `SKIN.md`) — RE-201 Space Echo: parameters, patches, styles, modes, multi-tap (3 heads, 12 modes), filter in the feedback, spring, sync by note; branched skin. Use: for the tape echo in the effects rack.
- **plugin-jv-1080** — `skills/plugin-jv-1080/SKILL.md` (+ `SKIN.md`) — JV-1080 Software: parameters, patches (512 decoded), samples (1,083 waves), styles, rhythms, 4-tone architecture, 79 MFX, rhythm kit per key; branched skin. Use: for Reborn AI timbres and as a model for the rhythm kit.
- **plugin-jupiter-8** — `skills/plugin-jupiter-8/SKILL.md` (+ `SKIN.md`) — JUPITER-8 Software: parameters, patches, styles, rhythms, architecture (877 params), CONDITION + CIRCUIT MOD, arpeggiator + sequencer; branched skin. Use: for Reborn AI timbres and a future instrument.
- **reborn-copiar-patterns** — `skills/reborn-copiar-patterns/SKILL.md` — **copy patterns from one RBS song to another** (File > Copy Patterns from Another Song...; pattern vs TRAK automation vs live sound; Decides D-CP-1..6 approved; `Engine::copy_machine`, tag 38 `COPY_MACHINE`). Use: for work on copying patterns between songs.
- **reborn-colecoes** — `skills/reborn-colecoes/SKILL.md` — **linked mods and RBS bank** (`orb web-index --owner/--exclude-dir`, 1999 folder excluded, Elton Matic first, diagnosis of the rejected `.rbs`). Use: for work on the collections (mods/songs) or on diagnosing an `.rbs` the app refuses.
- **reborn-timbres** — `skills/reborn-timbres/SKILL.md` — **timbres in parallel GitHub projects** (6 repos: Open303 MIT, jc303, ReplicantTr8s, Vinegar303, mpc-vst-open303, Replicant303Android; catalog of 81 timbres; Decides D-1/D-2/D-3 approved). Use: for the faithful 303 engine (RBR Phase 2) and factory banks.

## 3 — QC and process

- **qc-reborn-338** — `skills/qc-reborn-338/SKILL.md` — **certifies that a finished task complies with the roadmap and the plan, before it is reported as ready**. Use: ALWAYS when finishing a task.
- **reborn-erros-acertos** — `skills/reborn-erros-acertos/SKILL.md` — **mistakes and successes: what worked and what did not, fed during constant development** (97 entries with evidence by area + the living-skill feeding process: record the lesson BEFORE reporting "done"). Use: before starting any front and when finishing — QC checks whether the lesson was recorded.
- **Sequential plan** — `memory/plano-sequencial.md` — create → iterate → fix → iterate → deploy → next loop, and the order of the fronts. Use: to know what is in progress and what comes next.
- **Fork analysis** — internal research notes (42 forks, 20 P0/P1/P2 items, 2026-12-05, updated 2026-12-06: F38, ORB web, non-fork repos). Use: to look for what to bring in from the forks.

> Not included in this public tree: the personal DJ/controller skill, the personal orders log, and the unimplemented mastering spec (see `skills/README.md`).
