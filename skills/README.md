# Skills — Open Reborn 338

Branched, sanitized knowledge skills for this project: everything learned becomes a skill in its branch, cross-referenced, without duplicating content. Start with the [skill master](skill-master-reborn/SKILL.md); for code work, the [development master](skill-master-desenvolvimento/SKILL.md).

Manuals (the sources the skills point to):

- [Project manual](../docs/project-manual.md) — what the project is, its history, features, and credits.
- [Engineering manual](../docs/engineering-manual.md) — the branched technical manual; the development skill maps its branches to the manual's chapters and summarizes procedures, without duplicating them.

## Master and QC

- [skill-master-reborn](skill-master-reborn/SKILL.md) — branched map of all skills: what each covers, where it is, when to use it.
- [skill-master-desenvolvimento](skill-master-desenvolvimento/SKILL.md) — development master: codebases, by area, QC/process; fed by the engineering manual's chapters.
- [qc-reborn-338](qc-reborn-338/SKILL.md) — certifies a finished task against the roadmap and plan before it is reported ready.
- [reborn-qc-gates](reborn-qc-gates/SKILL.md) — gates, known failures, independent reviewer rule, commit/merge rules.
- [reborn-erros-acertos](reborn-erros-acertos/SKILL.md) — mistakes and successes: the living lesson index, fed during constant development.

## Engineering (code, engine, UI, deploy)

- [openrb-orb-acid](openrb-orb-acid/SKILL.md) — comparative map of the four codebases (Reborn, upstream, ORB-338X, Acid-Recall) and forks.
- [reborn-codigo-master](reborn-codigo-master/SKILL.md) — complete architecture of master + all branches: crates, connections, where each feature lives.
- [reborn-como-foi-feito](reborn-como-foi-feito/SKILL.md) — how each feature was developed, with files and commits.
- [reborn-motor](reborn-motor/SKILL.md) — bit-exact engine, `.rbs`/`.rbse`/`.rbsx` formats, golden corpus.
- [reborn-ui-arte](reborn-ui-arte/SKILL.md) — vector art pipeline, layout, geometry, skins.
- [reborn-midi](reborn-midi/SKILL.md) — standalone MIDI, MIDI → patterns, MIDI pattern editor, plugin MIDI.
- [reborn-controllers](reborn-controllers/SKILL.md) — controller library (205 maps), recognition/download, scanner and automatic map generator.
- [reborn-vst3-suite](reborn-vst3-suite/SKILL.md) — the suite of 5 VST3 plugins: interlinked racks, MIDI flows, phases.
- [reborn-plugins-opensource](reborn-plugins-opensource/SKILL.md) — open-source plugin state of the art 2026 and what to adopt.
- [reborn-bitcrusher-meters](reborn-bitcrusher-meters/SKILL.md) — F38-BCSH bitcrusher + meters with CLIP.
- [reborn-sampler-kit](reborn-sampler-kit/SKILL.md) — 3-M4T1C sampler + default 11-lane kit.
- [reborn-copiar-patterns](reborn-copiar-patterns/SKILL.md) — copying patterns and automation between RBS songs.
- [reborn-colecoes](reborn-colecoes/SKILL.md) — linked mods and RBS bank, collection index, rejected-`.rbs` diagnosis.
- [reborn-timbres](reborn-timbres/SKILL.md) — timbres in parallel GitHub projects and factory banks.
- [reborn-docs](reborn-docs/SKILL.md) — where each document lives and the repo rules.
- [reborn-deploy](reborn-deploy/SKILL.md) — build, packaging, release, and deploy.
- [reborn-github-actions](reborn-github-actions/SKILL.md) — the 4 workflows, triggers, deploys, version format.
- [reborn-mobile-android](reborn-mobile-android/SKILL.md) — hybrid WebView APK and the native-engine reference repo.
- [reborn-mobile-ios](reborn-mobile-ios/SKILL.md) — the iOS/IPA gap: what is missing for an IPA to exist.

## Reborn AI (`ia-*`)

- [ia-master](ia-master/SKILL.md) — Reborn AI hub/router; creates any new timbre from the sub-skills.
- [ia-patterns](ia-patterns/SKILL.md) — pattern generation engine and complete-song generation, offline-first.
- [ia-arquitetura](ia-arquitetura/SKILL.md) — how Reborn AI is hosted, loaded, and run.
- [ia-303-completa](ia-303-completa/SKILL.md) — everything about the TB-303: synthesis, sequencer, notation.
- [ia-estilos](ia-estilos/SKILL.md) — electronic music styles (BPM, bass, kick, 303 per style).
- [ia-manual-rebirth](ia-manual-rebirth/SKILL.md) — the original ReBirth RB-338 manual.
- [ia-tb303-roland](ia-tb303-roland/SKILL.md) — Roland's official TB-303 as a sound/behavior reference.
- [ia-synth-303](ia-synth-303/SKILL.md) — the 303 reproducing itself and its acid variants.
- [ia-synth-analog-mono](ia-synth-analog-mono/SKILL.md) — analog mono synth recipes on the 303.
- [ia-synth-analog-poly](ia-synth-analog-poly/SKILL.md) — analog polyphonic synth recipes on the 303.
- [ia-synth-digital](ia-synth-digital/SKILL.md) — digital and FM timbre recipes on the 303.
- [ia-mp3-midi](ia-mp3-midi/SKILL.md) — MP3 → MIDI, remix, and inspired songs.
- [ia-mcps](ia-mcps/SKILL.md) — MCPs integrated into the AI engine.
- [ia-apis-opcionais](ia-apis-opcionais/SKILL.md) — optional free APIs; the engine stays offline-first.
- [ia-pattern-standalone](ia-pattern-standalone/SKILL.md) — pattern generator in the standalone app.
- [ia-pattern-web](ia-pattern-web/SKILL.md) — pattern generator in the web app.
- [ia-techno](ia-techno/SKILL.md) — Techno in depth: substyles, sound design, harmony, arrangement.
- [ia-hard-techno](ia-hard-techno/SKILL.md) — Hard Techno in depth, including schranz and hardgroove.
- [ia-drum-and-bass](ia-drum-and-bass/SKILL.md) — Drum and Bass in depth: substyles, sound design, harmony.

## Roland plugins and manuals (`plugin-*`)

- [roland-manuals](roland-manuals/SKILL.md) — Roland hardware and Roland Cloud plugin manuals as a living reference.
- [plugin-tb-303](plugin-tb-303/SKILL.md) — TB-303 Software Bass Line: parameters, patches, MIDI, skin.
- [plugin-tr-808](plugin-tr-808/SKILL.md) — TR-808 Software: parameters, patches, MIDI, skin.
- [plugin-tr-909](plugin-tr-909/SKILL.md) — TR-909 Software: parameters, patches, MIDI, skin.
- [plugin-tr-707](plugin-tr-707/SKILL.md) — TR-707 Software: the first PCM machine, skin.
- [plugin-re-201](plugin-re-201/SKILL.md) — RE-201 Space Echo: multi-tap tape echo and spring, skin.
- [plugin-jv-1080](plugin-jv-1080/SKILL.md) — JV-1080 Software: 4-tone architecture, patches, MFX, skin.
- [plugin-jupiter-8](plugin-jupiter-8/SKILL.md) — JUPITER-8 Software: architecture, CONDITION + CIRCUIT MOD, skin.

## Music creation (mods and songs)

- [reborn-criacao-mods-songs](reborn-criacao-mods-songs/SKILL.md) — consolidated guide to creating mods and RBS demo songs.
- [reborn-samples](reborn-samples/SKILL.md) — sample types and harmony inside a mod; the 46-slot map.
- [reborn-teoria-musical](reborn-teoria-musical/SKILL.md) — music theory for mods and demo songs.
- [reborn-musica-eletronica](reborn-musica-eletronica/SKILL.md) — synthesis, sound design, and dancefloor mixing.
- [reborn-psicologia-musical](reborn-psicologia-musical/SKILL.md) — how music affects the listener and the dancefloor.

## Not included

Deliberately excluded from this public tree:

- **Personal DJ/controller skills** — a personal controller configuration and DJ-mode research; this project has no DJ mode, and personal setup does not belong in a public repository.
- **Personal orders log** — a private record of the owner's requests and their status.
- **Unimplemented mastering spec** — a specification/tutorial for a mastering feature that is not implemented in the engine; it returns when the feature does.
