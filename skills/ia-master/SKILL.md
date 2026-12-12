# ia-master — Reborn AI: master skill (MEGA SKILL)

Routes any Reborn AI request to the right sub-skill — by direct link or by slug — and lets you create ANY NEW TIMBRE from the sub-skills.

## How to create a new timbre

1. Choose the **instrument** (`instrument:tb-303`, `instrument:tr-808`, `instrument:tr-909`, `instrument:sampler`).
2. Choose the **style** (`style:acid-house`, `style:techno`, ...) — see `skills/ia-estilos/SKILL.md`.
3. Choose the **synth recipe** (`synth:minimoog`, `synth:sh-101`, ...) — see `skills/ia-synth-*/SKILL.md`: each recipe maps the original timbre to the 303 knobs (waveform, cutoff, reso, env mod, decay, accent, slide) + FX.
4. Generate the pattern/arrangement with the engine (`skills/ia-patterns/SKILL.md`): notes in the style's scale, variation and fills.
5. Consult the right **manual** (`manual:rebirth-rb338`, `manual:tb-303-roland`) when the original behavior is in doubt.

## Sub-skills (direct links)

- Engine: `skills/ia-patterns/SKILL.md` (local generator + arrangement), `skills/ia-pattern-standalone/SKILL.md`, `skills/ia-pattern-web/SKILL.md`.
- Architecture: `skills/ia-arquitetura/SKILL.md` (GitHub + jsDelivr + cache, silent Python engine, `.exe`), `skills/ia-mcps/SKILL.md`, `skills/ia-apis-opcionais/SKILL.md`.
- Knowledge: `skills/ia-estilos/SKILL.md` (electronic styles), `skills/ia-303-completa/SKILL.md` (303 + notation), `skills/ia-manual-rebirth/SKILL.md` (ReBirth 2.0.1 manual), `skills/ia-tb303-roland/SKILL.md` (Roland Cloud TB-303).
- Synths (timbre recipes on the 303): `skills/ia-synth-analog-mono/SKILL.md`, `skills/ia-synth-analog-poly/SKILL.md`, `skills/ia-synth-digital/SKILL.md`, `skills/ia-synth-303/SKILL.md`.
- Pipeline: `skills/ia-mp3-midi/SKILL.md` (MP3 → MIDI → remix/inspired track).

## Slugs (index in `index.json`)

Pattern: `<type>:<name>` — `style:acid-house`, `artist:...`, `instrument:tb-303`, `manual:rebirth-rb338`, `sample:...`, `synth:minimoog`, `skill:ia-patterns`. `index.json` resolves each slug to the sub-skill file (repo-relative path). New slugs enter the index without changing the master.

## Rules

- Offline-first: the master and sub-skills work from the local cache; GitHub/jsDelivr only brings new skills.
- The VST has no AI. The engine is standalone + web.
- No mandatory key; APIs are optional only (`skills/ia-apis-opcionais/SKILL.md`).
