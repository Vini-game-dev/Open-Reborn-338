# Timbres — Reborn 338 (faithful engine and RBR)

Timbres in parallel GitHub projects + ready-made offsets from the Roland plugins — the raw material of the faithful 303 engine (Phase 2 of the parallel RBR project) and of the factory banks.

## The 6 cloned repos (read-only)

Verification completed 2026-12-06 ~17:30. Read-only + data extraction; no code executed.

| Repo | License | Verified / extracted |
|---|---|---|
| RobinSchmidt/Open303 | **MIT, © 2009 Robin Schmidt** (`License.txt`) | Ladder filter: `Source/DSPCode/rosic_TeeBeeFilter.cpp/.h` — Moog ladder variation with a highpass in the feedback (Stinchcombe model). SourceForge origin confirmed + downstream corroboration (jc303 docs, VCV, Modded-Cycles). Caveat: the SourceForge page does not show the license field — confirmation is the clone's `License.txt` + origin + downstream |
| midilab/jc303 | GPL-3.0 | **18 factory presets in JSON** (`src/presets/factory/*.json`): init, dice_acid, floppy_drop, formant_talk, hoover, hornet_morph, mind_bender, miss_scream, muff_stomp, rail_crusher, ripple_lead, spicy_devil, squelch, stiff_spring, sub_tracker, super_jp, vowel_sync, wasp_sting — named parameters in 0–1 |
| DanimanX/ReplicantTr8s | MIT © 2026 DanimanX | **The most complete parallel:** 128 factory kits (808/909/707/727/606/626/CR-78/FM) + 128 factory patterns (variations A–H) + **522 factory tones** (ACB + FM 2-op + PCM/sampler); data in `Source/Firmware/TR8SFirmwareData.h` |
| santscho/Vinegar303 | MIT © 2026 | **CORRECTION: ZERO `.v303preset` files in the repo** — only the documented format + Swift schema + 16 factory patterns in the plugin state. Reusable format, no preset to extract |
| saustin2010/mpc-vst-open303 | GPL-3.0 | **13 confirmed presets** in `presets.json`: Init, Classic Acid, Squelch Lead, Deep Sub, Rubber Square, Plucky Saw, Long Sweep, Rat Acid, Distorted Square, Acid Screamer, Devilfish Snap, Devilfish Growl, Soft Attack Bass — 0–1 values mappable directly to an RBR 303 patch |
| DanimanX/Replicant303Android | MIT © 2026 DanimanX | **NUANCE on the "512 vault":** 8 banks × 64 slots, but **only slot 0 of each bank is curated** (Amber Line, Sub Level, Neon Run, Acid Rain, Blade Pulse, Rooftop Chase, Off World, Last Replicant); the remaining 504 are procedurally generated (SplitMix32 PRNG). C++ `Preset` struct + 80-integer wire format |

## Factory values already extracted (no need to measure)

- **`timbre-catalog-full.json` (81 timbres**, byte-identical in the 3 drum binaries: 808 idx 0–25, 909 26–41, 707 42–56, 727 57–71, 606 72–80) + factory kits/patterns in the 4 `*-koabank.json` files (909: 9 kits + 50 patterns; 808: 10+32; 707: 43+43; 303: 48 patches + 32 patterns). Each kit voice carries `timbre_id` + TUNE/DECAY/LEVEL/GAIN/PAN (0–255). A KoaBank→RBR converter reads the JSONs; `decode_koabank.py` is the base.
- **"Offset" as a SOUND parameter only exists in the JV-1080 and the JUPITER-8** (CUTOFF/RESONANCE/ATTACK/RELEASE/VELOCITY SENSE OFFSET, addresses `00 22`–`26`, 1–127, default 64; `lfoOffset[0]/[1]`; JUPITER-8: CHORUS/FLANGER/MFX LFO EXT OFFSET, 0–255, default 128) — verified in the `Script.xml` files. **303/808/909/707 only have UI offsets** (`onStateOffset`/`offStateOffset`/`buttonOffset`, sprite offsets).

## Decides — DECIDED (2026-12-06 17:33, "All three approved")

- **D-1 — 727/606 as extra timbres** (not machines): the catalog's 727 and 606 timbres (indices 57–80) enter RBR as extra timbres of the drum machines. Dedicated 727/606 machines only later, if wanted.
- **D-2 — Open303 as the code base** of the faithful 303 engine (TeeBee filter + oscillators/envelopes), **with MIT attribution** (keep `License.txt` + Robin Schmidt copyright in any copy). Before copying code, confirm the same license on the original SourceForge.
- **D-3 — the 512 as a factory bank in generator form:** the 8 legacy patterns + the SplitMix32 procedural generator with the names — **not as 512 curated presets, because only 8 are curated** and 504 are generated.

## What can only be measured with the plugins running

Hz/ms/dB curves behind the 0–255 ranges; names of the JV-1080's 21 MFX / 7 reverbs / 4 delays; what BOOST does per voice (808/909); the sound of the JV-1080's 512 presets and the JUPITER-8 patches; CH→OH choke and the accent that lengthens decay on the 909; CONDITION/CIRCUIT MOD on the JUPITER-8; RE-201 `repeatRate` in ms + spring decay; 303 VEG (3–4 s vs 1230 ms — the sources diverge); the exact sound of the 707's features.

## Related skills

- `skills/reborn-criacao-mods-songs/SKILL.md` for the practical guide to creating a harmonious mod and its RBS demo, from zero to validation (uses this timbre catalog as a starting point).

## Where everything is

- Clones (read-only, never execute without auditing): Open303, jc303, ReplicantTr8s, Vinegar303, mpc-vst-open303, Replicant303Android.
- Roland plugin extraction: `decode_koabank.py` + JSONs (project research notes).
- Staging/RBR plan: `memory/plugins-roland-plano.md` §6.
