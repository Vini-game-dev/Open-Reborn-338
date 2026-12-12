# Mistakes and Successes — Reborn 338 (what worked and what did not)

LIVING skill of what the project has already learned — the patterns that worked and the mistakes that must not repeat — fed during constant development. Created on 2026-12-10 00:18: "A mistakes-and-successes skill, what worked and what did not, that keeps being fed in constant development".

**Every entry here came from the project's real history** — memory, action plan, repo rules, dev/QC skills, and reports. Nothing here is an invented lesson: each entry cites the evidence (file, commit, report, date). If an entry has no evidence, it does not go in.

**How to use this skill:** before starting any front, read the section of the area you will touch and check whether the mistake you are about to make is already listed here. When finishing a front, record the new lesson (§1) BEFORE reporting "done". When a rule in this skill conflicts with what you were going to do, the rule wins — it was already paid for with lost time.

**Entry status:** ✅ WORKED (pattern that worked — repeat) · ❌ DID NOT WORK (mistake — do not repeat; the rule says what to do instead) · ⏳ OPEN (pending a decision, a fix, or verification — not a closed lesson, a reminder with an owner).

## 1. The feeding process (living skill)

This skill is only worth it if it is fed. The process is part of the work, not a "later".

### 1.1 When to record (triggers)

Record a new entry whenever one of these happens:

1. **Every front that finishes** — with merge or without. What worked in its flow and what got stuck.
2. **Every reviewer verdict (MERGE or SEND BACK) and QC verdict (PASS or REJECTED)** — the verdict itself is a lesson: what the reviewer found that the front did not see.
3. **Every failure, regression, or dead end** — including tool, VM, and browser failures.
4. **Every number or method proven to be an artifact** — a raw script number that did not survive validation (e.g. E-MOD-04), a discarded method (e.g. E-MOD-03).
5. **Every owner order that changes a process** — the order becomes a rule here, with the original quote.
6. **Every block** — permission, access, disk, API, account — and how it was worked around (or why it was not).

### 1.2 Record BEFORE reporting "done"

**Updating this skill is part of finishing the work.** The agent records the lesson here and only then writes the completion report. QC (`skills/qc-reborn-338/SKILL.md`) includes the item: "was this front's lesson recorded in `reborn-erros-acertos`?" — a front without a recorded lesson or without explicitly saying "there was no new lesson" is not ready.

### 1.3 Entry format

```markdown
### E-<AREA>-NN — Short title (✅ WORKED / ❌ DID NOT WORK / ⏳ OPEN)
**What happened:** what was tried, what actually happened, with numbers and dates.
**The standing rule:** what to do (or not do) next time — in one imperative sentence.
**Evidence:** file:line, commit, report, or memory entry — where to check.
```

- **IDs:** `E-<AREA>-NN`, sequential per area. Areas: `REV` review/QC · `ENG` engine · `VST` plugins · `WEB` webapp · `MOD` mods/samples · `SKL` skills/memory · `BKP` backup/GitHub · `VM` VM/processes.
- **One entry, one lesson.** If the lesson has two parts (e.g. the mistake and the fix), they are two linked entries (the mistake one cites the fix one).
- **Numbers, not adjectives.** "Gates take ~2h14m" counts; "gates take a long time" does not.

### 1.4 Where to record

- **In this skill, in the right area section.** This skill is the project's lesson index.
- **If the lesson belongs to another skill** (e.g. an engine rule goes to `skills/reborn-motor/SKILL.md`, a mod rule goes to `skills/reborn-criacao-mods-songs/SKILL.md`), record it here AND the detail there, cross-linked — here stays the lesson, there stays the procedure.
- **Never delete an entry.** A superseded lesson gets its status updated + the supersession date, it is not deleted — the old mistake keeps teaching. Append-only, like the project memory (E-SKL-03).
- **Every update of this skill is mirrored to the repository** (standing backup rule, E-BKP-08).

## 2. Review and QC — the flow that works

### E-REV-01 — Independent reviewer before merge ✅ WORKED
**What happened:** the lack of this step let the sampler without the MIX column pass (2026-12-05, read from upstream). Since then the supervisor NEVER self-reviews: an independent reviewer (read-only) checks the branch against the owner's ORIGINAL order, with evidence, and returns MERGE or SEND BACK with the defects (file:line). On Black Tie the reviewer SENT BACK with 2 defects (D1/D2) the front had not seen, and the re-reviewer gave MERGE with its own evidence.
**The standing rule:** no branch merges without an independent reviewer against the owner's original words.
**Evidence:** repo rules ("Independent reviewer before merge", 2026-12-05); action plan item 22 (review 20:48, re-review 21:45).

### E-REV-02 — Reviewer → QC → merge → deploy → live verification flow, one item at a time ✅ WORKED
**What happened:** the flow was followed on Black Tie (review 20:48 → fix → re-review 21:45 → QC PASS 21:54 → merge 22:05 → deploy run 48445741912 → live verification 22:19) and on F14, 909, cream transport, and mods by style — all with live verification OK. QC validates with the development skill (`skills/skill-master-desenvolvimento/SKILL.md`) in addition to `skills/qc-reborn-338/SKILL.md`.
**The standing rule:** one item at a time, in order; skipping a step (e.g. merge without live verification) does not save time, it transfers the defect to the owner.
**Evidence:** action plan items 3, 9, 10, 11, 22; repo rules ("QC validates with the dev skill", 2026-12-06).

### E-REV-03 — No parallel merges (exception only by explicit owner order) ✅ WORKED
**What happened:** Black Tie merged on 2026-12-09 22:05 only because the owner explicitly chose "Merge Black Tie now", despite the plugins being the first priority and no parallel merges being the rule.
**The standing rule:** no parallel merge; the only exception is a direct owner order at that moment.
**Evidence:** project memory (Black Tie — 22:05 decision).

### E-REV-04 — Verify with independent evidence, do not accept the front's numbers ✅ WORKED
**What happened:** the Black Tie re-reviewer verified with its own evidence (unpack with `orb` + audio measured by autocorrelation/FFT, without accepting the front's numbers) and confirmed D1 (53.6 Hz measured) and D2 (48.2 Hz measured) fixed, exact scope (diff vs base 169 files, diff vs `692666da` exactly 36).
**The standing rule:** whoever reviews measures again; a report number without re-measurement is an assertion, not evidence.
**Evidence:** action plan item 22 (re-review 21:45).

### E-REV-05 — Non-blocking observations go to a list, they do not stall the merge ✅ WORKED
**What happened:** Psycho Storm and Rage Power (darker snares) and Pulse Crush (the weakest, hi5 0.052) went to the owner's listening list instead of blocking the merge; the non-equalized RMS volume became a follow-up, not a blocker.
**The standing rule:** a non-blocking observation becomes a list item with an owner and a date; it does not hold back what is already right.
**Evidence:** action plan item 22 (re-review and QC 21:45/21:54).

### E-REV-06 — Report prose vs JSON: the JSON is the authority ❌ DID NOT WORK
**What happened:** the Black Tie report said "VERKNIPT 30, BLACKWORKS 25" (of the 62 checked) while the 47 used snares were 16/16 — a wording imprecision; the JSON was consistent (377/377 distinct `novo_md5`, origins 330 bank + 47 external).
**The standing rule:** when prose and JSON diverge, the JSON wins; whoever writes the report checks the prose numbers against the JSON before delivering.
**Evidence:** action plan item 22 (re-review 21:45).

### E-REV-07 — The agent never decides what the task does not settle: it becomes a Decide ✅ WORKED
**What happened:** the Black Tie reviewer ACCEPTED 3 Decides (kicks without a common root — leave; 47 external snares — accept; 17 `fora_da_tonalidade` + 9 `dois_leads` — leave to the owner's ear) instead of deciding alone. The rule comes from upstream: the agent proposes, does not choose.
**The standing rule:** unsettled scope becomes a `Decide:` with context, options, and recommendation — never a silent agent choice.
**Evidence:** repo rules ("Independent reviewer before merge"); action plan item 22.

### E-REV-08 — The owner's ear is the final QC ✅ WORKED
**What happened:** audio analysis (autocorrelation, flat-top, FFT) decides what to swap, but the heard RBS demo is the test — "audio analysis does not replace listening". The 3 listening-list snares (Pulse Crush, Psycho Storm, Rage Power) are the final QC of the Black Tie replacements.
**The standing rule:** measure to swap, listen to approve; no audio report replaces listening.
**Evidence:** DnB harmony report §1; action plan item 22.

## 3. Engine

### E-ENG-01 — Bit-exact engine: f64, no FMA, operand order preserved ✅ WORKED
**What happened:** repo rule from the start — the engine uses f64 with exact f32 rounding points, no FMA, operand order preserved; engine changes are checked against the reference corpus (`corpus_golden` green). That is what keeps old songs byte-identical.
**The standing rule:** touching the engine without running `corpus_golden` is touching it in the dark.
**Evidence:** `skills/qc-reborn-338/SKILL.md` checklist item 4; `skills/skill-master-desenvolvimento/SKILL.md` (`reborn-motor`).

### E-ENG-02 — 707 automation does not exist in the live app ❌ DID NOT WORK
**What happened:** 707 automation recording only exists in the standard-707 front, not yet landed; the live app still has the sampler, which does not record automation. The fix is bringing the standard-707 front live — not trying to "fix" automation in the sampler.
**The standing rule:** before reporting that a feature "does not work", check whether it exists in the live app or only in a front.
**Evidence:** project memory (707 automation recording investigation, 2026-12-08).

### E-ENG-03 — LAST STEP, SCALE, and shuffle do not record by design ✅ WORKED
**What happened:** LAST STEP, SCALE, and shuffle do not record even in the new 707 front — they live per pattern, by design. Not a bug.
**The standing rule:** "does not record" is not always a defect — check whether it is by design before opening a fix front.
**Evidence:** project memory (2026-12-08).

### E-ENG-04 — CAT RBSE container: Reborn accepts, upstream rejects ✅ WORKED
**What happened:** CAT RBSE entered main (`294be09`), Pages deploy 47816153640, live verification OK. The 68 Elton Matic songs remain `.rbs`; conversion is pending a backup update.
**The standing rule:** compatibility has two sides — what Reborn accepts and what upstream/ReBirth accepts; document both.
**Evidence:** project memory (2026-12-07).

### E-ENG-05 — songjson regression: the front did not run `cargo test -p orb-cli` ❌ DID NOT WORK
**What happened:** the vst3-lacunas merge (`e562cb3`) left main red: `songjson the_track_ranges_are_the_loads` — the engine accepts reverb send on track 0 ctrl 10 (`load.rs:130-131`), but the JSON `controls(0)` table (`json.rs:401-429`) has no ctrl 10 (nor 16/22/28). The vst3-lacunas front did not run `cargo test -p orb-cli` in its gates. Found by the transport bar integration (2026-12-09 15:57Z), reproduces on main.
**The standing rule:** a front's gates cover ALL affected packages, not only the diff's — an untested package is a regression waiting.
**Evidence:** project memory; action plan item 15.

### E-ENG-06 — Row order changes per skin: the record must qualify the skin ❌ DID NOT WORK
**What happened:** the reviewer's geometry was right for Modern/base (303-1, 303-2, 808, 909, 707 — the 707 is the last row), but `state.md` did not qualify the skin — in Classic Modern the order is 303-1, 303-2, 707, 808, 909 (the 909 is last). Verified in the repo (`layout.rs:223-229`, `skin/mod.rs:20-22`).
**The standing rule:** every geometry/order record qualifies the skin; "the order is X" without naming the skin is wrong in 1 of 3 skins.
**Evidence:** action plan item 9 (2026-12-09 17:26 -03).

### E-ENG-07 — Classic skin frozen at `15b3197`; only the modern one changes ✅ WORKED
**What happened:** QC rule — the classic stays frozen (no sampler row); no stretched SVG; the cream FX strips (F14) and the cream transport bar changed only Modern and Classic Modern; Classic stayed intact in the live verifications.
**The standing rule:** touching Classic is the exception, not routine — and when touching it, say so explicitly.
**Evidence:** `skills/qc-reborn-338/SKILL.md` checklist item 5.

### E-ENG-08 — AI label errors in mockups NEVER go to the real screen ✅ WORKED
**What happened:** QC rule — the modern colors are the hex values extracted from the approved mockup, but the text/label errors the AI makes in mockups do not enter the product.
**The standing rule:** a mockup is a color and layout reference, not a text reference — all screen text comes from the code, never from the mockup.
**Evidence:** `skills/qc-reborn-338/SKILL.md` checklist item 5.

### E-ENG-09 — 909 black rectangle: fixed and verified live with zoom ✅ WORKED
**What happened:** the black rectangle covering the RC/CC knobs in Classic Modern was fixed (merge `1f595bf`, deploy run 48392462875) and verified live on 2026-12-09 17:06–17:12 -03: CC and RC on a light cream background, RC LEVEL and RC TUNE legible (checked zoomed in), the same in Modern and Classic; Play responds, Stop returns to the start.
**The standing rule:** a visual defect is verified zoomed in, not with a normal-size capture — and in all 3 skins.
**Evidence:** action plan item 9.

### E-ENG-10 — Skin hero: regenerate from current main; the `panel.svg` render does not show live Modern ❌ DID NOT WORK
**What happened:** the skin image integration (rack hero) needs a rebase over current main + REGENERATING the hero from the rebased tree (to pick up the 909 fix); the hero does NOT show the cream FX strips — a known limitation, the `panel.svg` render does not show live Modern. `og.jpg` and `index.html` line 89 do not change in that integration. The integration was paused midway (18:47) and the worktree persists.
**The standing rule:** an image generated from an old base is an old image — regenerate from current main; and do not promise in the image what the render does not show.
**Evidence:** action plan item 14.

### E-ENG-11 — Two `&mut` of distinct array elements through `self` do not compile (E0499) ❌ DID NOT WORK
**What happened:** in the mastering work (2026-12-10 19:xx -03), `self.sampler_strip.process_stereo(&s, &mut self.sampler_bus.dry[0], &mut self.sampler_bus.dry[1])` failed with E0499 ("cannot borrow `self.sampler_bus.dry[_]` as mutable more than once") — the borrow checker does not split two literal indices when both come as arguments of the same call through `self`.
**The standing rule:** to pass two array channels as two `&mut` in the same call, destructure first: `let [l, r] = &mut self.sampler_bus.dry;` and pass `l, r`. The same holds for `self.voice_strips[inst]` with `inst: &usize` (the index must be `*inst`, not `inst`).
**Evidence:** `cargo check -p orb-engine --lib` in the mastering front (2026-12-10 20:00 -03): E0499 in `studio/mod.rs:376` and E0277 in `frame/mod.rs:1391`, both fixed without changing behavior.

### E-ENG-12 — The voice-strip split path is only bit-identical if the sum follows the direct render order ✅ WORKED
**What happened:** in the mastering work, a drum channel with a voice strip on renders split (each voice in its buffer) and then sums the buffers into the bus. The sum is bit-identical to the direct render ONLY if (a) BD (two voices, BD A + BD B) accumulates in the same buffer in the same order and (b) the outputs are summed in voice order (BD, SD, LT, MT, HT, RS, CP, CB, OH, CH, CY) — the f64 sum with `st()` at each step equals the direct f32 sum (both round the exact sum to the nearest neighbor).
**The standing rule:** an alternative render path that "should" be identical needs a test with real drum audio (`tests/mastering_identity.rs`: bypassed `808_snare`/`808_bass`/`909_bass` bit-identical to the baseline) — and a test that PROVES the strip is in the path (a 500 Hz HPF on BD changes the audio), otherwise the identity is vacuous.
**Evidence:** `crates/orb-engine/tests/mastering_identity.rs` in the mastering front (2026-12-10 20:00 -03).

### E-ENG-13 — Nightly rustfmt reorders `pub mod` alphabetically and collapses short if/else ✅ WORKED
**What happened:** in the mastering work (2026-12-10 21:01 -03), `cargo +nightly-2026-10-18 fmt --all --check` complained about `pub mod mastering;` in `crates/orb-engine/src/lib.rs` — it had been added right after `pub mod bitcrush;`, but rustfmt moved it after `pub mod load;` (alphabetical position) and collapsed a one-line if/else in `mastering.rs` (`if x.abs() < 1e-18 { 0.0 } else { x }`).
**The standing rule:** a new module goes in the ALPHABETICAL position of the `pub mod` list, not at the end nor next to the module that inspired it; and run `fmt --all` before any gate — the check fails on formatting, not logic.
**Evidence:** `cargo +nightly-2026-10-18 fmt --all --check` in the mastering front (2026-12-10 21:01 -03): diff in `lib.rs:20/27` and `mastering.rs:36/66/211`; after `fmt --all`, `FMT_CLEAN`.

## 4. Plugins / VST

### E-VST-01 — Plugin gates take ~2h14m: run in a quiet window ✅ WORKED
**What happened:** the `single-303-preta` final gates ran 2026-12-09 20:45–22:59 UTC (~2h14m); the other fronts were paused to free the VM (load was at 8.35).
**The standing rule:** plugin gates are quiet-window work — pause the other fronts, do not run in parallel.
**Evidence:** action plan item 13.

### E-VST-02 — Tests assuming the wrong default ❌ DID NOT WORK
**What happened:** the default became Song, but the `exports`, `held_notes` (4/4), and `note_mode` (2) tests assumed "new instance (note mode, the default)". The fix is setting `Mode::Note` explicitly in the harnesses — not changing product behavior to satisfy the test.
**The standing rule:** when the product default changes, harnesses must declare the mode explicitly; a test depending on an implicit default breaks silently at the next change.
**Evidence:** action plan item 13 (final gates 20:15 -03); project memory.

### E-VST-03 — `first_note` unresolved: the default does not explain it ⏳ OPEN
**What happened:** the `a_note_at_an_unaligned_realtime_start_sounds_whole` test fails with onset 31 frames after the aligned one — and the test ALREADY sets `Mode::Note`, so the Song default does not explain it. Needs investigating on base `c71ee8d`. Fix front launched 2026-12-09 20:15 -03.
**The standing rule:** when the obvious explanation does not match the test code, do not force the explanation — investigate on the base.
**Evidence:** action plan item 13; project memory.

### E-VST-04 — Parameters 119→123 without updating tests or docs ❌ DID NOT WORK
**What happened:** vst3-lacunas raised the parameters from 119 to 123 without updating the tests or `docs/plugin.md` §3 — `continuous` (90.33 vs 86.33), `params` (`the_ids_do_not_change` 119 vs 123), `reaper`, and `no_alloc` (2 failures, exactly 409 events, same as baseline) failed. It is a regression of merge `e562cb3`, not of the single-303-preta front.
**The standing rule:** changing the parameter count = updating tests + docs + fixtures in the SAME commit; parameter count is a contract, not a detail.
**Evidence:** action plan item 29; project memory.

### E-VST-05 — Reaper fixtures never regenerated ❌ DID NOT WORK
**What happened:** `the_fixtures_are_current` fails because the fixtures were never regenerated — the diff brings the 4 reverb-send params + the LOAD persistence "sample" [11] field, which already exists on base `c71ee8d`.
**The standing rule:** a stale fixture is the fault of the front that changed the data, not of the test — regenerate the fixture together with the change.
**Evidence:** action plan item 29.

### E-VST-06 — Leftover "VST3" text on the plugin UI background ❌ DID NOT WORK
**What happened:** the owner noticed on 2026-12-09 21:41 -03: "the plugin has a leftover written VST3 on the plugin interface background. Remove that, it looks ugly." Addendum sent to the fix front: find where "VST3" is drawn on the UI background and remove ONLY the leftover — not from legitimate places (About/menu/docs/bundle names); if the host draws it, report and stop.
**The standing rule:** debug/leftover text in the UI is a visible defect — and removing it requires distinguishing leftover from legitimate occurrence.
**Evidence:** action plan item 13; project memory.

### E-VST-07 — Premature tag created and undone ❌ DID NOT WORK
**What happened:** tag `v2026.1209.2232` and workflow 48421437884 were created before the plugins were fixed and later completely undone by owner order (workflow canceled, tag deleted locally and remotely, no draft/release, nothing published).
**The standing rule:** wait to fix everything before launching the full release — no partial release first; tag only after the fixed plugins merge.
**Evidence:** project memory (unified installable packages, 2026-12-09 order).

### E-VST-08 — Unified installer: .dmg + NSIS, no .pkg, top-10 on first open ✅ WORKED
**What happened:** the unified installer was ready on main `8e4a9cb`: Mac `.dmg` (app + 5 VST3 bundles in `VST3/` + README, ad-hoc without notarization) and Windows NSIS (standalone + 5 VST3 plugins, unsigned); no active `.pkg`; the 10 default mods download on first open, not embedded; the pipeline requires a date tag (`vYYYY.MMDD.HHMM`); release title `0.0.1`; the workflow creates a draft only; Linux out.
**The standing rule:** the installer carries the FIXED plugins — an installer build with an old plugin is rework; and never reintroduce the `.pkg`.
**Evidence:** installer plan; project memory.

### E-VST-09 — Direct build links expire: keep a local copy ⏳ OPEN
**What happened:** the previous Mac test build (2026-12-08) has the bugs the owner reported; the direct `.pkg` links expire on 2026-12-10 21:42 UTC; local copies are kept. A new Mac test build is due after the fixed plugins merge.
**The standing rule:** a direct link expires — keep a local copy and never promise a permanent link.
**Evidence:** context summary (Mac test build, 2026-12-08).

### E-VST-10 — Apple Developer account awaiting an owner answer ⏳ OPEN
**What happened:** really signing the `.dmg` needs an Apple Developer Program account (US$ 99/year) + Developer ID certificates + a notarization profile. Without it, the maximum is ad-hoc without notarization. The owner has not answered (Decide D-DW303-2).
**The standing rule:** do not promise signing/notarization without the account — the ceiling without it is ad-hoc, and that must be said.
**Evidence:** project memory (DW-303 audit, 2026-12-09 21:42 -03).

### E-VST-11 — DW-303 audit: what can be copied and what cannot ✅ WORKED
**What happened:** read-only audit (420 lines): copying GPL-3.0-or-later code into a GPL-3.0-only project IS compatible (keep copyright/LICENSE, mark modified files, origin+license header per file; panel name/art NO); copyable core ~4,700 lines as a SECOND engine (does not touch `tb303.rs` or the corpus); Mac signing scripts copyable, certificate NO; DMG notarizes without `.pkg`. The owner approved copying the engine as a second engine (D-DW303-6, 2026-12-09 21:44) — front in the queue, AFTER plugins/installers.
**The standing rule:** audit before copying — license, what is copyable, what is not — and never copy someone else's panel art/name.
**Evidence:** DW-303 audit report; project memory.

### E-VST-13 — SPECS is a `const fn` table: runtime-curve defaults must be precomputed, and `param_ids.txt` is a committed golden ✅ WORKED
**What happened:** in the mastering work (2026-12-10 20:00 -03), the 167 new parameters (SPECS 123 → 290) have defaults that are the engine defaults' bytes — but `build()` is a `const fn` and cannot call `plain_to_byte` (f32 math with `ln`/`powf`). The defaults were computed in a standalone program with the SAME f32 math as `mastering.rs` (run with `rustc -O`, outside cargo) and pasted as `const` arrays (`MASTER_BUS_DEFAULTS`/`MACHINE_STRIP_DEFAULTS`/`VOICE_STRIP_DEFAULTS`, switches as 0/1, not 0/127). And `param_ids.txt` (119 committed lines, obsolete since 123) is a golden: the `the_ids_do_not_change` test fails when the list changes and prints the new one — regenerate the file from the test output, and update the `the_mode_is_no_host_parameter` `assert_eq!(COUNT, 119)` to the new COUNT. That CLOSES vst3-lacunas's 2 pre-existing `params` failures (item 29).
**The standing rule:** a SPECS default coming from a runtime curve is precomputed with the same arithmetic (f32, not f64 — rounding at .5 differs) and guarded by the `the_defaults_are_the_new_songs_values` test (which compares each default with a fresh engine's `engine_byte`). Adding a parameter = regenerating `param_ids.txt` + updating the test COUNT.
**Evidence:** `crates/orb-plugin/src/params.rs` (`mastering_spec`, default arrays) and `crates/orb-plugin/tests/param_ids.txt` (290 lines) in the mastering front (2026-12-10 20:00 -03).

### E-VST-12 — External GPL projects are behavior references, not code to copy ✅ WORKED
**What happened:** external GPL-2.0 projects are behavior references for live performance (decks, sync, waveform, equal-power crossfader, auto-mix) — reimplement in Rust, do not copy GPL C++. The rule holds for any audited external project: only confirmed malicious/obfuscated code blocks installation; mere suspicion does not block.
**The standing rule:** from an external project, copy behavior and ideas — code only with a compatible license and attribution.
**Evidence:** project skill map; external-project audit notes.

### E-VST-14 — The plugin reports fixed latency (64 frames, at activation): a DSP block that adds latency is NOT compensated by the host ⏳ OPEN
**What happened:** in the mastering work (2026-12-10 20:04 -03), the master bus on adds 71 samples of latency (limiter lookahead 65 + ~6 true-peak detector group delay) — but the plugin reports a fixed 64 frames (`core.rs::latency`, `context.set_latency_samples` once in `lib.rs:311`, at activation) and there is no dynamic-latency path (`restartComponent(kLatencyChanged)` does not appear in `orb-plugin`). Reborn audio with the bus on plays 71 samples (~1.6 ms) late relative to the host's compensation.
**The standing rule:** every DSP block with latency must enter the latency reported to the host — and if latency changes at runtime (bus on/off), the plugin must notify the host (`restartComponent(kLatencyChanged)`); unreported latency is silent misalignment, not a visible error. `MasterBus::latency_samples()` already exists in the engine to feed that path.
**Evidence:** `crates/orb-engine/src/mastering.rs::latency_samples` (doc with the follow-up) and `crates/orb-plugin/src/core.rs:979-985` / `lib.rs:311` in the mastering front (2026-12-10 20:04 -03).

### E-VST-15 — A raw pointer in a plugin struct breaks nice-plug's `Send` (E0277) ❌ DID NOT WORK
**What happened:** in the live MIDI output work (2026-12-10 23:45 -03), the scheduler stored `tracks_ptr: Option<*const LiveTracks>` (the tracks' identity to detect rebuild). `cargo test -p orb-plugin --test midi_out` failed with 3× E0277: `OrbPlugin` must implement nice-plug's `Plugin` trait, which requires `Send`, and a raw pointer is not `Send` (the chain `Option<*const LiveTracks>` → `LiveOut` → `Engine` → `Core` → `OrbPlugin`).
**The standing rule:** never store a raw pointer in a struct the plugin owns — store the address as `usize` (`t as *const LiveTracks as usize`), which is never dereferenced and is `Send`.
**Evidence:** `crates/orb-plugin/src/live_out.rs` (live MIDI-out front, 2026-12-10 23:45 -03; fix: `tracks_ptr: Option<usize>`).

### E-VST-16 — A note that turns on and off in the same scheduler span loses the off ❌ DID NOT WORK
**What happened:** in the live MIDI output work (2026-12-10), `emit_span` processed the offs (of already-on notes) BEFORE the ons. A note starting and ending inside the same span (long block, e.g. 48 ticks in the test) turned on but never off: the off was not emitted in that span, and in the next one the end was already before the span start (`end >= s` false), so the off was lost — the note stayed stuck in the DAW. Two unit tests (`song_span_emits_on_and_off`, `song_end_emits_the_last_notes`) failed because of this (lib 65/67).
**The standing rule:** when turning a note on in a span, if its end is inside the same span, emit the off right there and do not put it in `active` — a note's off can only be deferred to the next span if the end is outside this one.
**Evidence:** `crates/orb-plugin/src/live_out.rs::emit_span` (live MIDI-out front, 2026-12-10; fix + `seek_flushes_and_restarts` adjustment, which expected only the on; lib 67/67 after).

### E-VST-17 — "Live == export" includes the Master toggle notes (and the single keeps the Master) ✅ WORKED
**What happened:** in the live MIDI output work (2026-12-10), the initial `build_live_tracks` excluded the Master ("live sends notes, not toggles"). The `live_matches_export_in_song_mode` test failed with 14 fewer events (228 live vs 242 export) — exactly the Master's 7 toggle notes on the remote channel (ch 16, keys 74–76, tick 0), which `full_song` writes. `full_tracks` always returns 7 tracks ([0] conductor, [1–4] instruments, [5] empty sampler, [6] Master) and `full_song` with `only` keeps conductor + machine + Master.
**The standing rule:** when comparing live with export, compare against the whole `full_song` (including the Master) — and when building the live tracks, include the Master (index 6) in the rack and in the single, not only the instruments.
**Evidence:** `crates/orb-plugin/src/instance.rs::build_live_tracks` and `crates/orb-plugin/src/clip.rs::full_tracks`/`full_song` (live MIDI-out front, 2026-12-10; debug dump: Master ch=15, 7 notes at tick 0).

### E-VST-18 — A core/rack feature is not delivered in the singles without a bus + send call in each wrapper; silent suppression needs visible state ❌ DID NOT WORK
**What happened:** the owner tested the plugin (2026-12-11 01:53 -03) and "when I click send the notes nothing happens". Diagnosis found three silences: the panel Play (preview) suppresses sending by design without warning, without an `.rbs` song the empty tracks went silently, and the refused-events counter never appeared. Mapping the code for the fix, a fourth appeared: the single wrapper (`orb-plugin-single`) declared no `MIDI_OUTPUT` and never called the send — only the rack sent, although the chosen flow was one single per track, each with its "Note Output", and the docs asserted that. The `single_303_sends_only_its_channel` test passed because it exercises the core (`OrbParams`/core), not the wrapper.
**The standing rule:** a feature implemented in the shared core is only delivered when ALL wrappers declare the bus and call the send path — check wrapper by wrapper, with a declaration test. And every state that silently suppresses output (preview, host stopped, no song, host refusing) appears on screen with the reason and the prepared count.
**Evidence:** `crates/orb-plugin-single/src/lib.rs` (no `MIDI_OUTPUT`/send until the feedback front, 2026-12-11); diagnosis report.

### E-VST-19 — A manual outside the repo ages and diverges; the plugin guide is `docs/*.md` embedded with `include_str!` ✅ WORKED
**What happened:** the Ableton manual lived only outside the repo and, when the owner asked for the tutorial + plugin button (2026-12-11 14:54 -03), it was already outdated: it said the "Send notes to track" button was still being implemented and knew neither the status line nor that the singles now really send (release v2026.1211.1344). The pattern already in the repo solved it: Help > Plugin Usage embeds `docs/plugin_usage.md` with `include_str!` and draws a Markdown subset (`plugin_usage::parse`/`draw`), so page and file are one. The new tutorial followed the same pattern: single source `docs/tutorial_ableton.md`, scrollable window reusing `parse`/`draw`, and the outside manual became a refreshed mirror copy, never hand-edited.
**The standing rule:** a guide the plugin shows lives in `docs/*.md` and enters with `include_str!` — never duplicated text in code nor a loose manual outside the repo as the source. And the MD is written inside the drawn subset (headings, paragraphs, lists with one item per line without wrapping, tables, `**bold**`, `` `code` ``): blockquote, link, and a list item broken over two lines become literal text or a loose paragraph in the window — a test checks the whole page against the file.
**Evidence:** `crates/orb-ui/src/plugin_usage.rs` (precedent, task-221); `docs/tutorial_ableton.md` + `crates/orb-ui/src/ableton_tutorial.rs` (Ableton tutorial front, 2026-12-11).

### E-VST-20 — VST3 host test on this VM: `vst3-host` + Xvfb + llvmpipe proves sending; editor dies with a texture panic on close/interaction ⏳ OPEN
**What happened:** the owner suggested testing in a web DAW (2026-12-11 14:54 -03); a web DAW hosts WAM, not native VST3. The executable equivalent: a custom harness over the open-source `vst3-host` 0.11.2 crate (the same as `crates/orb-vst3-host`), debug Linux bundles from main `4b13584` (release v2026.1211.1344 code), `full_mix.rbs` song injected via plugin state (component JSON, `fields.orb.song` in base64), editor opened under Xvfb and the toggle enabled by a synthetic X11 click in the File menu. Without a graphics driver the editor does not open (`FailedToCreateSurfaceForAnyBackend`): `mesa-vulkan-drivers` (llvmpipe) + `libegl1` had to be installed via apt. Result: rack and single 303 declare the "Note Output" output bus; toggle off = 0 events; host stopped with toggle on = 0; host playing: single 126 events/8 s (channel 1: 49 on/off, channel 16 Master: 14/14), rack 340 events/8 s (channels 1/2: 49/49, 3: 34, 4: 24, 16: 14); panel Play with the host stopped plays audio (peak 0.336) and sends 0, with the status "but the panel Play does not send — press Play in Ableton". Caveat: the editor thread panics intermittently in this host (`epaint` "Dropped TexturesDelta with N unapplied deltas") and closing the editor aborts the process (`panic in a function that cannot unwind` in `IPlugView::removed`) — not observed in Ableton/Mac, but also not proven to be harness-only.
**The standing rule:** to prove plugin MIDI sending without a DAW, the path is `vst3-host` + injected state + Xvfb/llvmpipe + menu click (the toggle is runtime-only, it does not go in the state); a web DAW does not load VST3. And the editor texture panic under a headless host stays recorded as open until someone reproduces or dismisses it in a real host.
**Evidence:** harness, logs, and screenshots from the VST3 host test (inspect logs, screenshots; bundles assembled by hand: the xtask bundler failed on reflink, "Operation not permitted").

### E-VST-21 — Open-source state of the art: VST3-only is legitimate scope; the bottleneck is live playing and validate/sign, not switching frameworks ✅ WORKED
**What happened:** research requested on 2026-12-11 15:29 -03 ("how is open-source plugin development done these days?", in the context of playing live with keyboard/knobs) crossed frameworks (JUCE/iPlug2/DPF/nice-plug/clap-wrapper), formats (VST3/CLAP/AU/LV2/WAM), UI (egui/vizia/iced/webview), live MIDI (accent/slide/bend/learn/MPE/MIDI 2.0), validators/CI/signing, and examples (Surge XT, JC-303, Dexed, Cardinal, ChowDSP). Decision-changing findings: VST3-only already reaches Ableton/FL/Cubase/Studio One/Bitwig/REAPER (removing CLAP does not exclude Bitwig/REAPER/FL; the real exclusions are Logic/AU and Pro Tools/AAX, and nice-plug does not generate AU); raw Program Change does not reliably reach VST3 (pattern/preset must be an automatable parameter); pluginval strictness 5 is the recognized compatibility gate and also runs the Steinberg validator; Mac notarization is an economic decision (Apple Developer US$ 99/year) and realistic OSS Windows signing is SignPath Foundation (Azure Trusted Signing probably ineligible for an individual in Brazil), with no instant SmartScreen reputation.
**The standing rule:** do not rewrite the plugin in another framework without a named gain that pays for losing the proven Rust/egui engine; invest first in live-instrument conventions (adjustable accent threshold, ~60 ms legato slide, bend ±2/±12, GM CC map + learn with soft takeover), pluginval 5 as a gate, and owner signing decisions — detail and sources in `skills/reborn-plugins-opensource/SKILL.md`.
**Evidence:** `skills/reborn-plugins-opensource/SKILL.md` (research 2026-12-11, sources cited per claim; a competing maker's comparison marked as interested).

### E-VST-22 — DAW tutorial: every click checked against the host manual and against our own docs ❌ DID NOT WORK
**What happened:** the plugin-embedded Ableton tutorial (2026-12-11 front) passed the gates and page tests, but the independent reviewer SENT BACK with 4 false/incomplete instructions in the text: (1) it said you could separate by channel after recording the rack in Ableton — false, it records everything on channel 1 and the original channel is not preserved (and our own `docs/plugin.md` already said that); (2) it told you to arm several tracks without the Cmd/Ctrl modifier, which is what prevents disarming the others; (3) an outdated In/Out path for Live 12 (View > Mixer Controls > In/Out); (4) it said the walkthrough served Session and Arrangement without distinguishing Arrangement Record from Session Record/slot. A page test checks that the text appears, not that it is true.
**The standing rule:** a DAW click instruction is written by checking the current host version's official manual (menu, modifier, button name) and crossing it with what our docs already assert about the behavior — divergence between the tutorial and `docs/plugin.md` is a tutorial defect until proven otherwise. And the host screen/mode (Session vs Arrangement) is explicitly delimited in the walkthrough.
**Evidence:** reviewer send-back 2026-12-11 15:40 -03 (4 defects with lines); fix in the branch amend; sources: Ableton Live 12 manual, "Recording New Clips" and "Routing and I/O".

### E-VST-23 — Testing live playing in the host: CC at locate is overwritten by the song; sequential-segment hashing does not prove bend ✅ WORKED
**What happened:** in the P0+P1 front (2026-12-11), the `vst3-host` harness sent section CC74/CC7 before pressing Play with a position reset — the audio came out byte-identical to plain and it looked like the GM alias did not work in the host (in the integration test it worked). Cause: the song locate/load reapplies the song's knob values over the CC that landed in the same block. Sending the CC during playback (like a real controller), CC74 0 vs 127 and CC7 changed the audio. Second mistake of the same round: comparing hashes of sequential segments of the same note to prove bend/mod — the envelope changes over time, the hash differs anyway; the proof is a fresh instance per condition, same timing, byte-comparable capture (root 36 identical to plain, +12 different). Third: disk quota blew with 47 GB free in `df` (real headroom ~87 MB) — old targets from closed fronts summed to tens of GB.
**The standing rule:** a controller event in a host test lands during playback, never at locate; audio comparison between conditions requires a fresh instance and identical timing per condition; and free `df` is not headroom — quota rules, clean closed fronts' targets before big builds.
**Evidence:** live host test logs, branch `plugin-live-p0-p1`, 2026-12-11.

### E-VST-24 — New parameters only appended; a whole-replaced settings box erases automation; panel edits silently discarded ✅ WORKED
**What happened:** in the P2 front (2026-12-11, MIDI Learn + Studio parameters + automatable mode), three traps: (1) `SPECS` is permanent order/id — a new parameter only enters appended at the end (123 → 250), and the stalled mastering branch also expands `SPECS` (123→290) without a commit: its rebase must append after P2's (COUNT 417) and renumber the wire opcodes (40 was already LIVE_CONTROL, 41 became STUDIO_PARAM — it uses 42/43/44), documented in `state.md`. (2) `Main::send_studio()` runs after every Load/activate/restore and replaces the whole Studio settings with the document box — a Studio parameter value applied in the build would be erased by the box; the fix is overlaying the parameters' current values on the box before sending, with `set` a no-op when the settings already read as the value (default and song value never rewritten by the rounded form, dedicated rack only born outside the default — byte-identical corpus without automation). (3) Found while mapping: the panel's `StudioSettings` box fell into `PluginPort` and was discarded (`of_command` → `None`) — sampler/FX editing in the plugin panel never reached the engine, silently; now the box is diffed against the previous one and the changed parameters are set through the host (first box baseline only; the whole box never forwarded, or it would erase automation the panel does not show). And the mode became a parameter without breaking old state because only the value CHANGE applies: absent parameter = Song default, saved mode governs until automation/the selector moves it.
**The standing rule:** a new host parameter = append, never renumber/interleave, and record the reconciliation of any stalled branch that also expands the table; a path that replaces whole settings (box) must overlay the parameters' live values or it silently erases automation; a panel command with no destination is a silent defect — map where each panel command goes in the plugin before declaring a control "working"; a parameter mirroring a state setting only applies on change, so old state loads as saved.
**Evidence:** branch `plugin-live-p2` (base `bd32a8a`), `crates/orb-engine/src/studio/param.rs`, `crates/orb-plugin/src/learn.rs`, `tests/learn.rs`, `docs/plugin.md` §3/§5/§8.1, 2026-12-11.

## 5. Webapp

### E-WEB-01 — Download fallback with a `display: none` anchor ❌ DID NOT WORK
**What happened:** the webapp download fallback used a `display: none` anchor (`web.rs:85`) and removed it synchronously right after the `click()`. Safari and mobile browsers ignore clicks on hidden links — the download never starts, with no error at all. On the owner's phone there is no picker, so the fallback was the only path, and it silently delivered nothing. Perceived result: "it neither saves nor exports".
**The standing rule:** never trigger a download by clicking a hidden element — a hidden link is an ignored link in Safari and on phones.
**Evidence:** action plan item 32 (fix 2026-12-09 23:46 -03, commit `88250fc`).

### E-WEB-02 — Off-screen link + keep in DOM 1 s + honest status ✅ WORKED
**What happened:** the fix (commit `88250fc`, 3 files, +39/−15): off-screen link (`position: fixed; left: -10000px`), kept in the DOM for 1 s before removal (`web.rs` `download()` ~69–113); honest status in `menu.rs` `web_written()` (~1585–1628): "Downloaded ... (check Downloads)" when it is a download, "Saved"/"Exported" only with a handle write.
**The standing rule:** link download uses an off-screen link (not hidden) and stays in the DOM long enough for the browser to process the click.
**Evidence:** action plan item 32.

### E-WEB-03 — Misleading status: "Saved ... (downloaded: the browser's save picker failed)" ❌ DID NOT WORK
**What happened:** `download()` returned `Ok` whenever the DOM calls succeeded, so the status reported "Saved ... (downloaded: the browser's save picker failed)" — it reads as success with no file at all. The only failure signal was embedded in the "success" message.
**The standing rule:** the status says what REALLY happened; apparent success with an embedded failure is worse than an explicit error.
**Evidence:** action plan item 32 (live diagnosis 23:39 -03).

### E-WEB-04 — Code correct by static reading proves nothing: only live reproduction decides ✅ WORKED
**What happened:** the investigation read all the save/export plumbing in `8e4a9cb` and it was CORRECT by static reading (dispatch, `save()`/`web_save_as()`/`pick_save`, `web_export()` → FLAC via `poll_export`, Blob + anchor, no CSP) — and it worked on 2026-11-27. The cause only appeared in live browser reproduction (browser task, 23:34–23:39 -03): `showSaveFilePicker` failed and the fallback did not deliver.
**The standing rule:** "the code is right" is not a diagnosis — reproduce live before concluding.
**Evidence:** action plan item 32.

### E-WEB-05 — The VM's Chrome does not start via CLI ❌ DID NOT WORK
**What happened:** the VM's Chrome does not start via CLI ("Hatch WebGL domain policy is required for browser startup"); there is no `chromium`/`firefox` on PATH; a subagent has no browser control. Live reproduction needed a parent-agent browser task.
**The standing rule:** a front needing a browser does not try to open the VM Chrome via CLI — it asks the parent agent for a browser task.
**Evidence:** action plan item 32 (investigation 23:34 -03).

### E-WEB-06 — `showSaveFilePicker` failing headless is an artifact, not a bug ❌ DID NOT WORK
**What happened:** the picker failed in the cloud browser because there is no native dialog to show headless — and the code already skips the picker when the function does not exist (Firefox/Safari/phone → direct download), and the call runs in the same frame as the click (user-activation present). Diagnosis hypothesis (a) was discarded.
**The standing rule:** failure in a headless environment is not evidence of failure in the real browser — separate test artifact from product defect.
**Evidence:** action plan item 32 (fix 23:46 -03).

### E-WEB-07 — A disabled egui button does not fire `clicked()`: the "clickable Export" was an artifact ❌ DID NOT WORK
**What happened:** the browser task reported "Export Loop as Audio File" dimmed but clickable and Song mode that "does not toggle" — but the code is right: the item is `ui.add_enabled(song_mode && !exporting(), ...)` (`menu.rs:2837`) and the `Cmd::Export` dispatch has its own song-mode guard (`menu.rs:1790`); the observed export ran to the end, which requires `song_mode == true` at dispatch. Likely: the task clicked when it was enabled or read the LED wrong.
**The standing rule:** before opening a front for an observed defect, check whether the code allows the defect — a test observation without code backing is an artifact until proven otherwise.
**Evidence:** action plan item 32 (fix 23:46 -03).

### E-WEB-08 — Persistence after save-and-reload not verified (tool limit) ⏳ OPEN
**What happened:** in the Mix-automation verification (2026-12-09 14:06–14:17 -03), Save worked (download, title "Untitled*" → "Untitled.rbs"), but persistence after save-and-reload was NOT verified — the browser could not upload the downloaded file back (tool limit, not a product failure).
**The standing rule:** "not verified" is neither "verified OK" nor "failed" — record it as pending with the reason (tool), not as passed.
**Evidence:** action plan item 10.

### E-WEB-09 — Mod count: live index 845, Refresh List showed 836 ⏳ OPEN
**What happened:** the live index has 845 mods, but the webapp's "Refresh List" showed 836 (9 fewer). The 8 uppercase `.RBM` files explain 845 vs 837, not 836. Cause not established (app cache or different counting).
**The standing rule:** a count divergence without a cause is an open item with an owner — it does not leave the list because it "does not block".
**Evidence:** action plan item 11.

### E-WEB-10 — "cannot cache the mod" and "Downloading... 100%" for 15 s+ ✅ WORKED (resolved 2026-12-10)
**What happened:** in the Live PA live verification (desktop), the footer showed "cannot cache the mod (operation not supported on this platform)" and the initial "Downloading... 100%" screen stayed visible for over 15 s before leaving; the library A/B buttons did not respond to clicks in that session (loading only worked via the LOADs). None prevented loading/playing.
**Resolution (2026-12-10, `live-pa-no-sound-fix` front):** the root cause was `load_catalog_song` writing the downloaded mod to the disk cache (`std::fs`) — on wasm there is no filesystem, so the `?` failed the whole load and the instance stayed empty (reproduced in the browser 2026-12-10 16:08–16:13: .rbm fails 2x repeatably, .rbs loads). The original session's "did not prevent loading/playing" was wrong: only songs with the Standard kit loaded. Fix: `orb_cli::render::load_mod_bytes` (in-memory bytes on wasm; disk cache native only). See E-WEB-12.
**The standing rule:** a symptom that does not prevent use is still a symptom — record it with the session context, do not discard it because "it worked anyway".
**Evidence:** action plan item 1.

### E-WEB-11 — Radio: switching style stalls; song end does not advance by itself ⏳ OPEN
**What happened:** the owner tested the radio on 2026-12-09 afternoon: with the first style chosen, advancing works; on SWITCHING the style, it stalls — the screenshot shows "No song of the collection can be opened" (filtered collection empty or no song opens). Second bug (22:38): when the song ends, the radio does not go to the next by itself. `radio-next-fix` front launched 2026-12-09 22:11 -03.
**The standing rule:** a radio bug is reproduced on the full path (style → advance → song end), not only on the button — and the queue end needs clear behavior, not standing still.
**Evidence:** action plan item 31.

### E-WEB-12 — `std::fs` on the web path: the whole load fails because of the cache ✅ WORKED
**What happened:** in Live PA web, every song whose mod is not the embedded Standard failed to load — `load_catalog_song` downloaded the mod and tried to write it to the disk cache, and on wasm32 `std::fs::create_dir_all`/`write` fails with "operation not supported on this platform"; the `?` propagated and the whole load failed, leaving the instance empty and silent. Reproduced live 2026-12-10 16:08–16:13 (`.rbm` fails 2x repeatably; `.rbs` loads). The owner reported "no sound comes out" on PC and phone.
**The standing rule:** on the web path, nothing may depend on the filesystem — not even an "optional" cache: if the `fs` `?` fails the load, the cache is not optional, it is the load. Loading from memory (the already-downloaded bytes) is the web path; disk stays native-only. And an offline test (`both_instances_render_sound`) does not prove the browser path.
**Evidence:** branch `live-pa-no-sound-fix`, `orb_cli::render::load_mod_bytes` + `catalog.rs` (wasm uses bytes, native uses cache); `load_mod_bytes_*` tests in `render.rs`.

### E-WEB-13 — Master tempo collapses to 20 BPM on load (stale snapshot adopted) ✅ WORKED
**What happened:** loading a song in Live PA web, the master Tempo fell to 20.0 BPM (the floor) and Re-sync did not restore it — at 20 BPM playback is sparse and seems mute. Reproduced 2026-12-10 16:08–16:13. Mechanism: (1) the `frame()` drain sent `Command::Tempo(20000)` to EMPTY instances (effective BPM 0 → clamp to the floor) from the first frame, poisoning the empty engine; (2) on load, the snapshot read in the next frame was still the old engine's (the worklet applies Load asynchronously) and `frame()` adopted those 20 BPM as master tempo; (3) the next `Tempo(20000)` re-poisoned the new engine — stuck. `Link::follow` already had the staleness guard (`s.frames > mark && unapplied() == 0`); the `frame()` adoption did not.
**The standing rule:** never adopt the tempo (or any value) from a snapshot that may predate the load — the snapshot generation (`tracks_from`/`open_generation`) is the guard, not the tempo. And never send a tempo command to an instance without a song: the floor clamp turns "no tempo" into "20 BPM" and the 20 BPM becomes truth in the engine.
**Evidence:** branch `live-pa-no-sound-fix`, `Link::open_generation` + `Instance.loaded_generation` + gate in `frame()` + drain skip for an empty instance; test `loaded_song_keeps_its_tempo` (poisons the empty engine with 20000, loads the 120 BPM diag, `frame()` before render — stays 120.0, not 20.0).

### E-WEB-14 — eframe web follows the system theme; the root `Ui` has no background ✅ WORKED
**What happened:** in Live PA web, track names were invisible (dark text on a black background), BPM and style filters almost illegible — confirmed in the 2026-12-10 16:08–16:13 screenshots. Cause: the app draws directly on the root `Ui`, which has no background (the `App::ui` doc), and eframe web follows the system's `prefers-color-scheme` — on a light-mode system the text is dark over the page's dark `#141518` background.
**The standing rule:** a web app without a `CentralPanel` must pin the theme (`set_theme(Theme::Dark)` — preference, not only `set_visuals`, which only touches the current theme's style and a system theme change would revert it) AND paint its own background (`window_fill` at the start of `ui()`). Do not trust the page background or the system theme.
**Evidence:** branch `live-pa-no-sound-fix`, `orb-live/src/app.rs` (`new` + `ui()`); PLAY disabled on an empty instance in the same commit (Play without a song only renders silence looking like "no sound").

### E-WEB-15 — A new song in rb-songs enters the radio with null style: style data is a versioned file, not live classification ⚠️ PARTIAL
**What happened:** in the all-RBS-by-style analysis (2026-12-11), the live index had 23 songs with null style (20 Black Tie demos + 3 original Elton Matic, all playable): style comes from `assets/rbs-styles.json` (v2 catalog from 2026-12-06 + extra from SHA copies), and a song added to rb-songs after the catalog is not in the file — `orb web-index` writes null and the radio only reaches it in "All styles", even with "hard techno" written in the USRI. Fresh classification of the 13,403 files by the v2 rule matched the file in everything except those 23 and the 2 manual-correction copies.
**The standing rule:** every new song in rb-songs needs an entry in `assets/rbs-styles-extra.json` (classified by the current rule) + regeneration of `rbs-styles.json` with `tools/rbs_styles.py` — check nulls in the index after each song batch.
**Evidence:** branch `radio-estilos-2026-12-11`; radio styles report; main file regeneration reproduced byte-for-byte before the fix.
**Update (2026-12-11 night, approved proposal + "catalog completely"):** v3 rule in `assets/rbs-styles-overrides.json` (2,196 entries, generator refuses an override outside "no style"): Hard Techno Schranz folder + schranz keyword → hard techno, widened USRI/name vocabulary, named packs, SHA propagation (same bytes = same song, 1,057), and specific-mod signal (341) — no-style in the index 8,237→6,043; the residue is the truly signalless (a generic word like rave/club/dance does not classify). Radio draw now deduplicates by SHA (before: by row, a copy weighed double) and the Elton Matic collection left the radio by owner order (folder + byte-identical copies outside it; it stays in the catalog/Open). Branch `radio-proposta-2026-12-11` over `a6cb4bf`.

## 6. Mods and samples

### E-MOD-01 — Loose `candidate_audio_ok` let layers pass in the kick slot ❌ DID NOT WORK
**What happened:** the Black Tie reviewer found 2 defects, both in the main kick slot, confirmed by 2 methods + `.rbm` unpack: D1 `Black Tie - Blood Fire` TR909BD1 ← "tail crunch" layer (fundamental 333.8 Hz, le30-90 = 0.0); D2 `Black Tie - Black Earthquake` TR808BD ← "tail top noise" layer (fundamental 193.8 Hz, le30-90 = 0.0). Cause: `pick()` prefers the same family and `candidate_audio_ok` for kick was loose. The other 56 kicks were correct.
**The standing rule:** a loose selection predicate is a defect that passes in 56 of 58 — validate the predicate against the worst case, not the average.
**Evidence:** action plan item 22 (review 20:48 -03).

### E-MOD-02 — Hardened `candidate_audio_ok`: kick requires fundamental 30–130 Hz OR le30-90 ≥ 0.1 ✅ WORKED
**What happened:** D1 fixed (`Blood Fire` ← `industrial-kick-17.wav`, 56.1 Hz, le30-90 0.974); D2 fixed (`Black Earthquake` ← `hardstylekicks-15-160bpm.wav`, 46.0 Hz, le30-90 0.83). Re-check on the 58 kicks: only D1/D2 failed. The re-reviewer measured D1 53.6 Hz / le30-90 0.965 and D2 48.2 Hz / le30-90 0.929, with independent evidence.
**The standing rule:** harden the predicate AND re-check everything already swapped — hardening without re-checking lets the old ones pass.
**Evidence:** action plan item 22 (fix 21:39, re-review 21:45).

### E-MOD-03 — Measure pitch by autocorrelation; FFT and chroma discarded ✅ WORKED
**What happened:** in the DnB analysis, FFT-fundamental and chroma (own implementation) were TESTED and DISCARDED: FFT disagrees with autocorrelation 75% of the time; chroma recovers the key in only 2/35 (dominated by the click, not the fundamental). Autocorrelation was validated against unambiguous key names (`*-f-sharp`, `*-g-sharp`, ~30/35, high confidence).
**The standing rule:** a measurement method is validated against known truth before becoming a plan — an unvalidated method generates a wrong plan.
**Evidence:** DnB harmony report §1.

### E-MOD-04 — 192/250 out of key was a root-estimation artifact ❌ DID NOT WORK
**What happened:** the original script's raw numbers (192/250 out of key, 202/250 with clash) were an ARTIFACT of root estimation (tie on the most common pitch class). The real number, with a robust test (does SOME root exist whose scale contains the 5 riffs' pitch classes, conf ≥ 0.5): 23 mods with a pitch problem.
**The standing rule:** a raw script number without validation does not become a plan — validate the method before announcing the problem's size.
**Evidence:** DnB harmony report §1.

### E-MOD-05 — Peak flags are NOT reliable for clipping: measure flat-top ✅ WORKED
**What happened:** the owner was right about clipping: 249/250 DnB mods with truly clipped samples (138 distinct, 1,049 slots; ~60% of riffs). But the peak-based `clips_origin`/`clips` flags are NOT reliable — the 4 core one-shots (CH, OH, SD, CC) are NOT clipped (0 flat-tops; only a hot master) and the peak flag overestimates. Right method: flat-top (≥ 3 consecutive samples at the maximum = recorded distortion); a 0 dBFS peak without flat-top = only hot. Use `dnb-clipping.json`.
**The standing rule:** clipping is measured by flat-top, not by peak — a high peak without flat-top is hot, not distorted.
**Evidence:** DnB harmony report §4; action plan item 23.

### E-MOD-06 — Clipped at the source → SWAP; only hot → gain ✅ WORKED
**What happened:** DnB analysis rule — clipped at the source gets swapped (gain does not undo distortion); only loud (peak ≥ 0.99, no flat-top — 45 distinct) comes down to the ceiling with gain `min(1, 16384/peak)`.
**The standing rule:** recorded distortion is not fixed with volume — swap the sample; volume only fixes what is loud.
**Evidence:** DnB harmony report §4.

### E-MOD-07 — DnB RMS already equals the classics': do not equalize the hot 1.x masters ✅ WORKED
**What happened:** DnB RMS ALREADY EQUALS the classics' (−21.5 vs −21.6); recommendation +1.5 dB on the peak (~−5 dBFS). Do NOT equalize the 1.x (hot masters, +6.5 dB would blow the −6 dBFS ceiling).
**The standing rule:** equalizing volume is comparing with the right reference — a wrong reference (hot master) blows the ceiling.
**Evidence:** DnB harmony report §5 (via plan item 23).

### E-MOD-08 — 64.5% of DnB slots with hard techno samples: right type, wrong style ❌ DID NOT WORK
**What happened:** 7,421/11,500 slots (64.5%) of the DnB mods are `ht_*` (hard techno) samples — style mixing, against the `skills/reborn-samples/SKILL.md` rule. 3,000 slots 100% HT; only the 11 core slots are 100% DnB. The TYPE was right by construction (dealer by category); the problem is STYLE.
**The standing rule:** a correct slot is not enough — the sample must be of the mod's style; right type with wrong style is still a wrong mod.
**Evidence:** DnB harmony report §2.

### E-MOD-09 — 11 core one-shots in all 250 mods by design ✅ WORKED
**What happened:** the 11 core one-shots (BD, CH, OH, CP, HT, LT, MT, RS, SD, CC, RC) are in ALL 250 DnB mods by design (`DNB_CORE`) — deliberate repetition, not a defect. What needs uniqueness is the other slots (~10,343 new unique samples missing to zero repetition between mods).
**The standing rule:** repetition by design is not a defect — distinguish what is deliberate from what is accident before "fixing".
**Evidence:** DnB harmony report §3.

### E-MOD-10 — 47 external snares replaced by Hard-folder snares by owner order ✅ WORKED
**What happened:** the reviewer had accepted the 47 external snares, but the owner ordered (20:56): "Go to the Hard folder and get the snares there". The 47 were replaced by snares from the Hard Techno sample folder (68 subfolders), each unique in the batch, peak ≤ 16384, validated slot by slot; 0 external remaining. The order included the condition: if the folder did not have enough snares, the front reported and stopped — it did not use another source silently.
**The standing rule:** an owner order that changes the source changes the work — and the stop condition ("if there is not enough, report and stop") is part of the order.
**Evidence:** action plan item 22 (addendum 20:56, fix 21:39).

### E-MOD-11 — Hard folder inventory died by timeout; the partial cache saved it ✅ WORKED / ❌ DID NOT WORK
**What happened:** the Hard folder inventory (`hard-inventory.py`) died with a 120 s timeout on an API call, after ~36 min running — it did not write the final `hard-drive-inventory.json`. But the partial cache (506 entries) was preserved and the 62 verified snares came from it.
**The standing rule:** a long inventory writes a partial cache and resumes from it; never depend on a single long scan without a checkpoint.
**Evidence:** action plan item 22 (fix 21:39).

### E-MOD-12 — `aifc` fails on old AIFF: hand reader validated byte-for-byte ✅ WORKED
**What happened:** Python's `aifc` fails on old AIFF (12-byte COMM, truncated 80-bit rate) — a hand reader was written and validated byte-for-byte against `aifc` in the Orbit/PBE/Techno analysis.
**The standing rule:** a standard library failing on an old format is not a reason to stop — write the minimal reader and validate it against the library on the cases it covers.
**Evidence:** Orbit/PBE/Techno report §2.

### E-MOD-13 — Classifier caveats documented alongside the tables ✅ WORKED
**What happened:** the Orbit/PBE/Techno report documents the classifier caveats: a long, tuned 808/909 kick measures as "sub/bass" (artifact, NOT a slot error); an "out of scale" tom/snare is drum resonance, not a melodic note (weaker evidence); a 0.03 s rim does not fit the analysis window (2048 samples); "hat_closed" in an SDN slot is a noise burst (the SDN slot is "snare with noise" by design).
**The standing rule:** an analysis table without the classifier caveats becomes a false accusation — the caveats travel with the numbers.
**Evidence:** Orbit/PBE/Techno report §2.

### E-MOD-14 — Zenhiser `_F` suffix is a variant letter, not a key ❌ DID NOT WORK
**What happened:** the Zenhiser samples' `_F` suffixes were interpreted as key F — they are variant letters.
**The standing rule:** a pack naming convention is not musical data — confirm what the suffix means before using it as a key.
**Evidence:** DnB harmony report §1.

### E-MOD-15 — 1998 originals untouched; deliberate repetition is not "fixed" ✅ WORKED
**What happened:** the owner decided (20:05): "these original mods stay" — fix only the 2.0 versions. The mkII needs its own replacement for the clipped `TR808HC` (do not fix the original at the source). And the N1–N4 and SDN1–3 repetition in the 1998 originals was deliberate — not a defect.
**The standing rule:** a historical original is not touched; and an original's deliberate repetition is not a bug to fix.
**Evidence:** action plan item 22 (20:05 decision); Orbit/PBE/Techno report §7.

### E-MOD-16 — Move v1 to Rebirth 1.0 with the impact measured first ✅ WORKED
**What happened:** 60 `(1.x)` mods moved by `git mv` to `mods/Rebirth 1.0/` (pure renames, content intact, commit `bc124f7`, branch `reorganiza-rebirth-1.0`). Measured impact: 502 songs reference ONLY v1 mods and will fall to the Standard fallback; songs without a variant rise from 4,291 to 4,793. And the deep-scan only enters together with the Rebirth 1.0 exclusion — without it, the 60 v1 reappear.
**The standing rule:** move with the impact measured before, not after — and a migration depending on an exclusion only goes live together with the exclusion.
**Evidence:** project memory; action plan item 27.

### E-MOD-17 — Categorize by ORIGIN, not by style ✅ WORKED
**What happened:** the folder proposal (242 lines) categorizes by ORIGIN because style covers only 470/845 and would leave 375 in "No Style"; origin covers 845/845 (Rebirth 1.0/ 60 + Elton Matic/Black Tie/ 200 + Elton Matic/DnB/ 250 + Classicos/ 35 + Comunidade/ 300). Style remains as a filter inside the folders. Questions Q1–Q6 open for the owner — do not implement until approved.
**The standing rule:** categorize by the criterion covering 100%, not the one leaving a third out; proposal before implementation.
**Evidence:** project memory; mod folder proposal.

### E-MOD-18 — Style only from USRI + file name; BPM does NOT assign style ✅ WORKED
**What happened:** new owner rule (2026-12-06 21:28): style comes only from the song information (USRI + file name); BPM does NOT assign style (BPM fallback removed); no keyword → "No Style".
**The standing rule:** style is song data, not a BPM inference — a fallback inventing style is worse than "No Style".
**Evidence:** project memory.

### E-MOD-19 — Partial rb-mods clones: NEVER `git add`, use `mktree` + `commit-tree` + `update-ref` ✅ WORKED
**What happened:** partial clones (blob:none) of rb-mods do not take `git add -A`, `git add .`, or `git commit -a` — the established procedure is `git mktree --missing` + `commit-tree` + `update-ref`, without touching the working tree (see `commit_blacktie_harmonia_v2.sh:6-7`).
**The standing rule:** in a partial clone, `git add` is forbidden — the commit is built by tree, not by working tree.
**Evidence:** `commit_blacktie_harmonia_v2.sh:6-7,105-106,128-129`.

### E-MOD-20 — Python for mod analysis ✅ WORKED
**What happened:** mod harmony, clipping, and volume analyses are Python scripts (autocorrelation, flat-top, unpack with `orb`, `aifc`/hand reader) — reproducible, with detail JSON beside the report.
**The standing rule:** mod analysis is script + JSON + report — never just a chat assertion; the next person needs to run it again.
**Evidence:** mod analysis scripts and reports (`analyze_pitch.py`, `fix_blacktie_harmonia_v2.py`, DnB and Black Tie harmony reports).

### E-MOD-21 — Python's `aifc` module writes AIFC; ReBirth 1.1.0 refuses mods with AIFC samples ✅ WORKED
**What happened:** the 200 Hard Techno "Black Tie -" mods did not open in ReBirth 1.1.0 ("The Mod file could not be loaded."), while the 250 DnB opened. Root cause: the gain-fix passes (`fix_blacktie_v2.py`, `fix_blacktie_v3.py`, `fix_blacktie_harmonia_v2.py` `gain_aiff()`, `apply_hard_snares.py`) rewrote samples with `aifc.open(dst, 'wb')` — the `aifc` module writes FORM "AIFC" + FVER + extended COMM (38 bytes, "NONE"), not pure AIFF. Sweep of the 845 mods: exactly the 200 Hard Techno had AIFC (1,383 samples); 0 DnB. The `aiff-cache` (ffmpeg) had 0 AIFC. ReBirth 1.1.0's AIFF reader is stricter than the 2.01 DLL's (which never compares the FORM type) and refuses AIFC.
**The standing rule:** a mod sample is pure AIFF, always — never write a sample with `aifc.open(..., 'wb')` without converting after; every script rewriting a sample goes through `aifc_to_aiff.convert_file()` (only the header changes, the audio is byte-identical). And: sweeping AIFC in bulk is cheap without descrambling — the EMBF payload's first 1024 bytes are in clear, so FORM "AIFC" is readable directly in the .rbm.
**Evidence:** `hardtechno-aifc-fix` front (2026-12-10–11): `aifc_to_aiff.py`, `fix_ht_aifc.py` (200/200 OK, 1,383 samples), commit `84390e58` on branch `hardtechno-aifc-fix` (base `c995c68`); `gain_aiff()` fixed in the 3 scripts (test: peak 30000 → gain 0.5461 → peak 16384, FORM "AIFF").

### E-MOD-22 — AIFF with a 12-byte COMM (truncated 80-bit sample rate) is a valid 1.x variant, not a defect ✅ WORKED
**What happened:** in the 845-mod scan (2026-12-11), 1,048 samples from 48 1.x mods were flagged "short COMM" because the scanner required an 18-byte COMM. In fact those AIFF have a 12-byte COMM: channels (2) + frames (4) + sampleSize (2) + 4-byte sample rate — the significant bytes of the 80-bit float (e.g. `40 0E AC 44` = 44100; the float's 6 low bytes are zero for 44100). The 12-byte COMM is the variant the original 1.x mods use; ReBirth plays those mods normally.
**The standing rule:** when reading COMM, accept size 12 (4-byte rate, pad with 6 zeros and decode as 80-bit) and 18 (10-byte rate); only flag as bad what is not mono/16-bit/44100 after that decoding. Never "fix" those COMM — they are originals and they work.
**Evidence:** `dnb-dups-review` front (2026-12-11): `scan_mods.py` (48 1.x mods, 1,048 COMM-12 samples, all 44100 after padding); after the scanner fix, only 22 samples remained as real deviation (18 stereo + 4 at 22050 Hz, all in 1.x, originals untouched by owner order).

### E-MOD-23 — ReBirth 1.1.0 refuses a duplicate mod by INFO name; fix by renaming the secondary's INFO ✅ WORKED
**What happened:** ReBirth 1.1.0 compares the INFO name (offset 1003, 64 bytes) with exact `strcmp` and discards the second mod with the same name ("the same name is already installed"). A sweep of the 845 mods found 7 groups with the same INFO name and same version (BC 1.0.0 = same "signature"), all with different content (no byte-identical pair, so the "remove 1" case did not occur): AXIOM, AlpJunUV, Alpha 2.0, Polar [vx3], Polar [vx], dejenerate, whirlwind (3 files). The fix renamed the 8 secondaries' INFO in place (only the name field, 1–9 bytes, rest byte-identical, validated by `orb mod unpack`): the primary (first file name by bytes, orb's rule) kept the original name.
**The standing rule:** duplicate = same INFO name (exact); byte-identical → remove 1; different with same name/version → rename the secondary's INFO in place (64-byte field, zero and rewrite), without renaming the file and without touching the primary (songs resolve by name and keep finding the primary). Verify the new name collides with no existing INFO.
**Evidence:** `dnb-dups-review` front (2026-12-11): `scan_mods.py` (7 groups, 15 files), `fix_dups.py` (8 renamed), `validate_fix.py` (identical unpack except `mod.toml`, 0 duplicates in the simulated tree), commit `e89df67c` on branch `dnb-dups-review` (base `c995c68`, 8 files). Several songs reference duplicate names (AXIOM: 31 paths, AlpJunUV: 4 paths = 2 songs, dejenerate: 14 paths = 7 songs; Alpha 2.0, Polar [vx3], Polar [vx], and whirlwind: 0 exact references), but all resolve to the untouched primaries, so none breaks. (`Ambitious.rbs` references "AXIOM peace", not "AXIOM".)

### E-MOD-24 — Root `mktree` reading the `mods/` tree file puts the 1298 files at the root; diff verification catches it before push ✅ WORKED
**What happened:** in the duplicates commit (2026-12-11), the `commit_dnb_dups.sh` script had a copy-paste error: the root `mktree` line read the `mods/` tree file instead of the root tree file. `commit-tree` used the `mods/` tree as root and the commit ended up with the 1298 files at root level. The script's verification (expected 8 files, found 1298) aborted before `update-ref` and push; the bad commit (`7aef4864`) stayed a local orphan, never pushed. Path fixed and redone: commit `e89df67c`, 8 files.
**The standing rule:** in the `mktree`/`commit-tree` procedure, check each `mktree`'s input path (the root one reads the root file, the `mods/` one reads the `mods/` file); and never skip the diff count verification before `update-ref`/push — it is the guard preventing a wrong commit from going up.
**Evidence:** `dnb-dups-review` front (2026-12-11): `commit_dnb_dups.sh` (1st attempt commit `7aef4864`, 1298 files, aborted at verification; 2nd attempt commit `e89df67c`, 8 files, push OK).

### E-MOD-25 — A shared rb-mods clone changes HEAD with another front; isolate with a detached worktree on the base ✅ WORKED
**What happened:** the main rb-mods clone was on main `c995c68` when the front started, but the hardtechno QC (another, concurrent front) checked out branch `hardtechno-aifc-fix` in it — HEAD and the working tree took on the fixed content (0 AIFC), and the first scan read the wrong content (0 AIFC in Hard Techno instead of 1,383). The front created a detached worktree at `c995c68` and worked isolated from it; the commit used the plumbing (`mktree`/`commit-tree`/`update-ref`/push) from the worktree.
**The standing rule:** never assume the shared clone's HEAD is the base — check `git log -1` and a known file's blob before reading the working tree; if another front is using the clone, create a detached worktree on the base and work there; commit plumbing depends only on the base, not on HEAD.
**Evidence:** `dnb-dups-review` front (2026-12-11): main clone at `84390e5` (branch `hardtechno-aifc-fix`, concurrent QC); detached worktree at `c995c68` (845 .rbm, Hard Collision with 9 AIFC confirmed).

### E-MOD-26 — Reading 16-bit AIFF as little-endian generates a swapped spectrum (everything becomes noise); AIFF is big-endian ✅ WORKED
**What happened:** `dnb-measure-v2.py`'s `read_audio` read 16-bit AIFF as `'<i2'` (little-endian) — right for the DnB WAVs, wrong for AIFF. The first complete measurement of the 808 analysis (38,870 records) came out with high centroid and no pitch: everything looked like noise, and the conclusion "Acid Device BD is sustained noise" was a byte-swap artifact. With the correct reader (`read_aiff_fallback` in `medir_808.py`: big-endian, accepts 12-byte COMM and AIFC NONE/sowt/twos), the same BD measures as a real kick (f0 49 Hz, conf 0.986, centroid 234).
**The standing rule:** AIFF is big-endian, always; WAV is little-endian — the reader must choose by format, never assume. Before running a mass measurement, validate the reader on a known sample (e.g. a kick must measure low f0 and low centroid); if everything measures as noise, suspect byte order before any conclusion.
**Evidence:** 808 analysis (2026-12-11): first measurement 38,870 records with byte swap; re-measurement with `read_aiff_fallback` — Alien Birth TR808BD f0 49 Hz conf 0.986; 808 analysis report.

### E-MOD-27 — A shared-drive folder lookup 404s without the all-drives flag ✅ WORKED
**What happened:** a cloud-drive transport was broken from 2026-12-10 05:26 UTC and blocked the DnB rebuild; on 2026-12-11 01:46 -03 the CLI answered normally again. But the first test (a folder `files get`) returned 404 "File not found" — the folder exists, but it is in a Shared Drive and the call without `supportsAllDrives: true` cannot see it. With `"supportsAllDrives": true` the same call returned the folder correctly.
**The standing rule:** before downloading, test the CLI with a short call and a `timeout` (a sync runner without a timeout hangs). Every call on a Shared Drive folder carries `"supportsAllDrives": true` (and listings also `"includeItemsFromAllDrives": true`); a 404 without that flag does not mean the folder is gone.
**Evidence:** 808 mods fix (2026-12-11 01:46 -03): folder `files get` without the flag → 404; with the flag → the folder record.

### E-MOD-28 — A "long" file in the aiff-cache is not always long sound: measure eff_dur, not file duration ✅ WORKED
**What happened:** for the 808 fix subs/pads, the aiff-cache had 421 tonal 1.0–4.0 s files (measured pitch, prom ≥ 3) — but most are a stab/transient with a silence tail: `eff_dur` (last instant with RMS > 15% of max) ~0.09 s, with the whole file measuring 2–3 s. Only 106/421 are truly sustained (eff_dur ≥ 1.2 s). The final pool came from the reference mods (1.x + community): 291 sustained subs/pads extracted from the Startup/toms/CP/CB slots (sub/bass or pad/synth type, 1.5–4.5 s), measured with `analyze_sample` and deduplicated by md5.
**The standing rule:** when choosing a long sub/pad, filter by `eff_dur ≥ 1.2 s` (and `dur ≤ 4.5 s`, excluding the cache's 6–13 s loops) — file duration alone does not prove sustain. If the cache is not enough, the reference pool is the right source: it is the analysis's own target timbre.
**Evidence:** HT 808 fix (2026-12-11): `ht-subpad-pool.json` 419 tonal, only 106 with eff_dur ≥ 1.2 s; reference-pool extraction → 291 sustained (49 subs); final batch 296 unique swaps, dur 1.27–4.42 s, 241/296 on the kit's exact root.

### E-MOD-29 — A mod.toml INFO name is not always the file name ✅ WORKED
**What happened:** in the HT 808 fix, the "file name appears in mod.toml" check failed on "Black Tie - Pressure Wave.rbm": its INFO name is only "Pressure Wave" (without the prefix), while most carry "Black Tie - X" — a remnant of the duplicate-names fix (1971b96), which renamed files. The correct validation is comparing the original's INFO with the fixed one's (unpack both), accepting both forms.
**The standing rule:** never validate INFO against the file name; validate original-vs-fixed. The name in `mod.toml` is what ReBirth shows in the Mods menu.
**Evidence:** HT 808 fix (2026-12-11): Acid Device INFO "Black Tie - Acid Device" vs Pressure Wave INFO "Pressure Wave"; final validation: 197 mods, INFO identical to the original in all.

### E-MOD-30 — The rb-mods repo has 837 .rbm in git, not 845 (845 is the web index) ✅ WORKED
**What happened:** the HT 808 fix commit script aborted at the final verification because it expected 845 .rbm (`git ls-tree -r`) and the repo at 1971b96 has 837 — the reports' "845 mods" is the web index count, not `git ls-tree`'s. The commit was already created (a513e41d); fixing the assertion to 837 and pushing sufficed.
**The standing rule:** count assertions in a commit use git's own numbers (`git ls-tree -r <base>`), never the web index's or reports'.
**Evidence:** HT 808 fix (2026-12-11): base 1971b96 `git ls-tree -r --name-only | grep -c '\.rbm$'` = 837; commit a513e41d likewise 837; push OK.

### E-MOD-31 — Unpacking ~300 reference mods into /tmp blows the 512 MB tmpfs ✅ WORKED
**What happened:** `extrair_pool_referencia.py` unpacked the reference mods into `/tmp/ref-unpack` without cleaning between mods — midway, `orb mod unpack` failed with "No space left on device" (os error 28). /tmp is a 512 MB tmpfs (a lesson already recorded in the repo rules, recurrence). The fix was moving scratch to a workspace `_work/` folder and deleting each mod's directory right after processing it.
**The standing rule:** nothing accumulating hundreds of MB goes to /tmp — mod scratch goes to a workspace `_work/`, with per-mod cleanup; and the script resumes where it stopped (partial pool + done-mod list on disk).
**Evidence:** HT 808 fix (2026-12-11): failure on "Metallicon.rbm" from a full tmpfs; after the change, 299 mods processed, 291-file pool (29 MB).

### E-MOD-32 — An original mod already has a duplicated .aif in unswapped slots: "46 distinct" does not work as verification ✅ WORKED
**What happened:** in the DnB 808 fix, the "the mod's 46 .aif have distinct md5" verification failed 3 mods (Jungle Cinder, Jungle Pulse, Jungle Quartz) — but the duplicate is pre-existing in the original: TR808LT == TR909LT (Cinder), TR808LT == TR909HT (Pulse), TR808HT == TR909HT (Quartz). The DnB rebuild reused the same tom in the 808 and 909 slots in some mods; the swap had nothing to do with it.
**The standing rule:** uniqueness verification applies only to swapped slots (the new .aif cannot equal any other slot in the mod); a duplicate in an unswapped slot is pre-existing, out of scope, and is not "fixed" as a bonus.
**Evidence:** DnB 808 fix (2026-12-11): 3 mods failed for nothing; after the assertion fix, 209/209 processed, 0 errors; independent final validation 0 problems.

### E-MOD-33 — The `hat_closed` pool has mislabeled one-shots (BD/SD/HT/MT/RC/RS/CP) ✅ WORKED
**What happened:** in `dnb-pools-v2.json`, 10 of the 36 `hat_closed` entries are absolute paths in a samples one-shots folder (BD.wav, CC.wav, CH.wav, CP.wav, HT.wav, LT.wav, MT.wav, RC.wav, RS.wav, SD.wav) — the classifier labeled any short one-shot as `hat_closed`. Using one as a closed hat would swap the CHH for a kick, snare, or tom. The pool's only real closed hats are the 24 Zenhiser `hi_hat_closed` (0.34 s).
**The standing rule:** when choosing a hat from the pool, filter by path (`hi_hat_closed` in the path), not only by category; a pool category is no timbre guarantee.
**Evidence:** DnB 808 fix (2026-12-11): C2 used the 24 Zenhiser in a deterministic cycle over 136 mods; the planning script rejects the 10 mislabeled ones.

### E-MOD-34 — A pack's `hihat` folder is not a short closed; the good closed hats are in the other Hard Techno packs ✅ WORKED
**What happened:** in the HT hat variety retouch (2026-12-11), the 6 hats from a Bluezone `hihat/` folder measured 1.068–1.311 s of file (`eff_dur` 0.040–0.210 s; several with low centroid/HF) — they do not serve as a short closed without cutting. The good hats came from other Hard Techno packs with an explicit closed one-shot folder (Vortex Xtasis `Closed Hats`, Beatport Rage `Hat_Closed`, Riemann HT7 `Oneshots/HiHat`, SINEE `DRUM SHOTS/HATS`): 73 candidates, 44 approved with duration < 0.30 s, `eff_dur` 0.03–0.15 s, centroid ≥ 4500 Hz, HF ≥ 0.45, and LF ≤ 0.08.
**The standing rule:** a `hihat` folder name does not guarantee a short closed — always measure duration/`eff_dur`/timbre; for HT variety, look first in the Hard Techno packs' explicit `Closed Hats` folders and stratify the pool by pack (short half of each pack for 909 CHH, long half for 808 CH), instead of concentrating a slot in a single pack.
**Evidence:** `ht_hats_variedade.py` + `ht-hats-manifest.json` (2026-12-11): Bluezone 6/6 rejected; final pool 44 hats (22 TR808CH + 22 TR909CHH), validation 135 mods, 0 AIFC, 0 errors.

### E-MOD-35 — A pack WAV can end with the loop sample after the silence; a short fade-out avoids the click ✅ WORKED
**What happened:** several pack closed hats (e.g. Riemann HT7) have the last sample ≈ the first sample, after ~90 ms of silence — it is the WAV loop point. Converted straight to a mod AIFF, that isolated sample would become a click at the hat's end. Preparation applied a 2 ms fade-out to every pool hat, without changing the attack or body.
**The standing rule:** when converting a pack one-shot to a mod sample, check the file end (last samples) and always apply a short fade-out (2 ms); a normalized peak is not enough if the tail ends in a click.
**Evidence:** HT hat retouch (2026-12-11): `RK_HT7_HiHat_02.wav` last sample −0.340 after silence; pool prepared with a 2 ms fade-out, peak 16384, validation 0 errors.

### E-MOD-36 — Highest-energy window does not guarantee sustain; measure body (RMS/continuity) ✅ WORKED
**What happened:** in the DnB 808 fix, subs/pads were cut by the riff's highest-energy window; 64/282 ended with `eff_dur < 1.2 s` (34 below 1.0 s) — a stab with a short tail. In the retouch (2026-12-11), the 1.8 s window was chosen by sustain (active fraction + continuity) and the filter required `eff_dur ≥ 1.5 s`, active fraction ≥ 0.85, mean RMS ≥ 1200, and continuity ≥ 0.55: the 64 replacements closed with `eff_dur` 1.8 s, kit root 63/64 measured (+1 Am pad with dominant C), and 282 distinct final hashes. The Rafal Kulik Synth Vol.4/6/7/8 packs were in the cloud folder but had never been downloaded as usable WAV (only 0-byte `.part` locally) — downloading the 400 WAVs (768 MB, without the RARs) unlocked the pool.
**The standing rule:** for a sustained sub/pad, never cut by highest energy; choose the window by sustain and filter by `eff_dur` + mean RMS + continuity (a quiet tail passes relative `eff_dur` but does not sustain). Peak: apply the exact 16384 ceiling after gain (rounding generated 16385 in 19 swaps).
**Evidence:** DnB retouch (2026-12-11): planning script + plan JSON; validation 62 mods, 76 slots, 0 AIFC, INFO intact, max peak 16384.

## 7. Skills and memory

### E-SKL-01 — Golden rule: every lesson becomes a branched skill ✅ WORKED
**What happened:** owner rule (2026-12-06): each new lesson, discovery, decision, or procedure is saved as a skill (or added to an existing skill) in the right branch — separate masters per project, and the branches inside each. Nothing learned stays only in chat or buried in a note.
**The standing rule:** if it was learned, it becomes a skill in its branch — chat forgets, the skill does not.
**Evidence:** repo rules ("Golden rule — branched skills with everything we learn", 2026-12-06); `skills/skill-master-reborn/SKILL.md`.

### E-SKL-02 — Well-delineated, complete, complex skills, talking to each other ✅ WORKED
**What happened:** owner rule (2026-12-10 00:16): the projects' skills must be well delineated, complete, and complex, and talk to the other Reborn skills (referencing and being referenced, without duplicating content). The master skill may look up any information it needs to reach the goal; everything it researches that is relevant becomes a new mega skill, and skills already acquired are added to it. The development memory records and carries those skills.
**The standing rule:** a skill duplicating another's content is wrong — reference, do not copy; and relevant research becomes a new skill, not a note.
**Evidence:** repo rules ("Skills rule", 2026-12-10); `skills/skill-master-reborn/SKILL.md`.

### E-SKL-03 — Project memory is append-only: replacing an entry erases the fact ❌ DID NOT WORK
**What happened:** when recording a new fact in the project memory, replacing an existing entry's text with other content erases the old fact — it already happened 3 times in the same day and each time needed restoring. To update an entry, the `old_text` must be the very entry being updated, and the `new_text` must contain ITS updated version (not a different fact).
**The standing rule:** a new fact is APPENDED (anchored on the last line), never replacing an existing entry with other content.
**Evidence:** repo rules ("adding entries without deleting existing ones", 2026-12-09).

### E-SKL-04 — Wrong master count: check when registering a new skill ❌ DID NOT WORK
**What happened:** the Techno/Hard expansion front corrected the master count (60 → 59) — it counted `ia-drum-and-bass` twice. The same kind of error reappears when a new skill enters and only its line is updated.
**The standing rule:** when registering a new skill, check the master count — a skill number is data, not decoration.
**Evidence:** action plan item 22 (Techno/Hard expansion completed 20:12 -03).

### E-SKL-05 — Skill reorganization with backup and changelog ✅ WORKED
**What happened:** skill reorganization on 2026-12-03, executed by a coordinator with 3 auditors — backup first, 28 files changed, a changelog; stale data corrected.
**The standing rule:** a mass reorganization has a backup first, an audit, and a changelog — never touch 28 files with no way back.
**Evidence:** project memory (skill reorganization, 2026-12-03).

### E-SKL-06 — Token economy ✅ WORKED
**What happened:** standing owner rule (2026-12-04): short answers, without repeating what was already said; read files only when needed, and only the excerpt (grep/head/tail), never the whole file again; do not re-read agent state every turn; short agent briefs (only the essential + plan/skill reference); agents with short output (only the essential, commit early); never repeat a failed command without changing anything.
**The standing rule:** tokens spent without need are owner time spent without need.
**Evidence:** repo rules ("Token economy", 2026-12-04).

### E-SKL-07 — A skill grounded in real code: what exists and what is missing, with file:line ✅ WORKED
**What happened:** a spec skill (2026-12-10) mapped what exists and what is missing in the engine with file:line from the investigated code — and explicitly declared that nothing there asserts a DSP block already exists. It is the spec-skill model: researched, grounded, with Decides.
**The standing rule:** a spec skill cites the code it investigated; an assertion about the engine without a grep is a guess.
**Evidence:** spec skill §8.

## 8. Backup and GitHub

### E-BKP-01 — 512 MB /tmp tmpfs blew up in the backup ❌ DID NOT WORK
**What happened:** `build_backup.sh` assembled the backup tree in `mktemp -d` (/tmp, 512 MB tmpfs). With renders running in parallel /tmp filled and the sync failed with "No space left on device" (2026-12-03 09:54, exit 120) even with 147 GB free on disk.
**The standing rule:** nothing accumulating hundreds of MB goes to /tmp — renders and staging use the workspace.
**Evidence:** repo rules (the /tmp lesson).

### E-BKP-02 — Backup staging in the workspace, not in tmpfs ✅ WORKED
**What happened:** fixed — staging is now a `.stage-XXXXXX` folder in the workspace tools area (on disk, not in tmpfs).
**The standing rule:** backup staging is on the workspace disk, with an explicit, stable path.
**Evidence:** repo rules.

### E-BKP-03 — Cloud-drive "allow once": every access fires an approval card ❌ DID NOT WORK
**What happened:** every cloud-drive access fires an approval card — access is "allow once", with no durable grant. The owner complained on 2026-12-09 23:26 about being asked for permission over and over to read samples.
**The standing rule:** do not design a flow that accesses the cloud drive several times — every access is a card.
**Evidence:** project memory (2026-12-09 23:26 -03).

### E-BKP-04 — Bulk cloud-drive access: download everything at once, work local only ✅ WORKED
**What happened:** owner order (2026-12-09 23:27): "Access everything at once, download what you need here to the Sandbox". The DnB rebuild front was instructed: ONE bulk access (download ALL packs/samples at once), everything to the local sandbox, and then work ONLY with the local copies — without going back to the drive. If something is missing, gather it in a single list and report, instead of firing several cards.
**The standing rule:** the cloud drive is accessed once, in bulk — the work after that is local.
**Evidence:** project memory (23:27 -03 order).

### E-BKP-05 — A split script deletes its output folder: the stable clone lives elsewhere ❌ DID NOT WORK
**What happened:** a tree-split script writes into its own output folder — and a clone disappeared in a runtime restart because it lived there. Correct: the clone stays in a stable folder; the split writes into its output folder and is deleted by the script itself. Without the rsync from the split output to the clone, the commit says "nothing to commit" (discovered 2026-12-09).
**The standing rule:** a stable clone never lives inside a directory another script deletes; and the sequence is build → split → rsync → commit/push, without skipping the rsync.
**Evidence:** repo rules (private backup repo, 2026-12-06).

### E-BKP-06 — Split-script regex: check before pushing a new skill ❌ DID NOT WORK
**What happened:** the split classified new skills on the wrong side and discarded loose files — the branch regex did not include a new branch name (those skills went to the wrong project's folder), and loose files in `skills/` were discarded and were never in the GitHub backup. Fixed on 2026-12-09: the regex includes the branch; loose files go to a defined side.
**The standing rule:** when creating a skill in a new branch, check the split regex before pushing — and check what the split discarded.
**Evidence:** repo rules ("GitHub backup"); the split script's branch regex.

### E-BKP-07 — Zip scripts replaced: use the repo sync ✅ WORKED
**What happened:** since 2026-12-06 the cloud mirror works as a repository via `sync_repo.sh` (uploads only what is new or changed, no zip). The old scripts (`sync_drive.sh`, `build_backup.sh`) are REPLACED — kept for reference only, do not use.
**The standing rule:** a replaced script is not used "just this once" — the current one is `sync_repo.sh`.
**Evidence:** repo rules; backup tools README.

### E-BKP-08 — Keys NEVER go in the backup: vault only ✅ WORKED
**What happened:** standing rule — never put passwords, tokens, or keys in the backup (cloud or GitHub); they stay in the vault only. The master summary only records WHERE each key is, never the value.
**The standing rule:** a backup with a secret is a scheduled leak — the mirror excludes `.env`, `*secret*`, `*credential*`, `*.pem`, `*.key`, `id_rsa*`, `*.p12`, `*.pfx`.
**Evidence:** repo rules; backup tools README.

### E-BKP-09 — Cleaning history does not disable keys ❌ DID NOT WORK
**What happened:** cleaning the history of 3 public repos (2026-12-07 night) removed the secrets from history (gitleaks zero real secrets), but revoking the exposed keys and rotating an affected password remained pending — cleaning history does not disable keys.
**The standing rule:** history cleaning and revocation are two jobs — the second does not happen by itself.
**Evidence:** project memory (GitHub security audit, 2026-12-07).

### E-BKP-10 — Private repos untouched by owner order ✅ WORKED
**What happened:** the owner restricted history cleaning to the 3 PUBLIC repos; the private ones were NOT touched, stay private, and the keys in them remain.
**The standing rule:** security-cleaning scope is the owner's decision — do not widen it on your own.
**Evidence:** project memory (2026-12-07).

### E-BKP-11 — A Shared Drive needs `supportsAllDrives` + `includeItemsFromAllDrives` ✅ WORKED
**What happened:** a sample folder is a Shared Drive — access requires `supportsAllDrives=true` and `includeItemsFromAllDrives=true`.
**The standing rule:** Shared Drive access without those two flags returns empty — and empty is not "a folder with no files".
**Evidence:** context summary (DnB drive inventory, 2026-12-09).

### E-BKP-12 — Resumable cloud download ✅ WORKED
**What happened:** `dnb-download.py` is resumable: skips already-downloaded files with the right size, retries failures, extracts RARs, and cleans up after extraction. The DnB download paused at 687 files (3.8 GB) and resumed where it stopped.
**The standing rule:** a big download is resumable or it is not — and it retries what failed.
**Evidence:** `dnb-download.py`.

### E-BKP-13 — Progressive sandbox cleanup ✅ WORKED
**What happened:** owner order (2026-12-09 23:32): "As you use the samples, keep removing and cleaning the sandbox so it does not stall on a full disk". Operational: delete RARs after extraction; delete the WAV/AIFF source after measuring, dealing, and rebuilding/validating the `.rbm`; work in batches; check `df -h` periodically; preserve scripts, inventory, measured pools, log, and rebuilt `.rbm`.
**The standing rule:** a full disk stalls the work — clean while using, not when it stalls.
**Evidence:** context summary (owner order 2026-12-09 23:32 -03).

### E-BKP-14 — A remote server cleanup blocked without access ⏳ OPEN
**What happened:** the owner asked to clean a remote server (full disk) on 2026-12-07, but the cleanup was NOT done — no access (missing address + user and adding a public key to `authorized_keys`). Only this machine's disk was checked (95 GB free on 2026-12-08, after a 35 GB cleanup by owner order).
**The standing rule:** without access, do not promise a cleanup — report the block with what is missing.
**Evidence:** project memory.

### E-BKP-15 — A sync run stalls on a single cloud call, without a timeout ❌ DID NOT WORK
**What happened:** the 03:14 UTC run (mastering front) stalled 55+ min on a single cloud `files update` (7.8 KB file); the 04:56 run stalled ~1h48m the same way (log frozen since 05:26). The script's runner retries 3 times but has NO timeout — a stalled call never returns and the run never advances. Killing only the stalled CLI child unblocks the retry; if the parent shell is stuck in a `pipe read`, the whole run must be killed.
**The standing rule:** a sync log frozen for over 10 min with no CLI child progressing = a stalled run, not a slow one — kill the stalled call (then the run, if needed); the journal recovers progress on the next run, so killing does not lose what already uploaded.
**Evidence:** sync log (03:14 run, last line 03:44:01; 04:56 run, last line 05:26:16); stalled upload PIDs.

### E-BKP-16 — A CLI transport drops and stays down for hours ❌ DID NOT WORK
**What happened:** from ~05:26 UTC on 2026-12-10, EVERY cloud CLI call fails with a transport error (`Broken pipe (os error 32)` or `Connection reset by peer (os error 104)`) — even a status call fails after 5 internal retries. No worker process exists. A scoped run (31 files) failed 30/30. The CLI worked right after a VM restart (04:56–05:26, 392 files created) and broke again ~05:26. Unknown cause (runtime infrastructure); a VM restart restored it last time.
**The standing rule:** before launching any sync, test the CLI with a direct call; if the transport fails, do NOT launch the sync (it will burn 18+ min failing file by file) — report the drive as unavailable and try again after the transport returns.
**Evidence:** sync log (failures 07:29–07:41 UTC 2026-12-10, scoped run, 30 failures); direct test 07:42 UTC 2026-12-10.

### E-BKP-17 — Interrupted runs leave orphan staging folders and eat disk ❌ DID NOT WORK
**What happened:** 16 orphan `.stage-repo-*` directories in the backup tools folder (each a complete tree copy, ~14 thousand files) from interrupted/killed runs — the script's `trap` only removes the CURRENT run's staging. They accumulate silently and eat disk.
**The standing rule:** after killing a run, list `.stage-repo-*` and remove the orphans (they are staging copies, not source); never delete a running run's staging.
**Evidence:** `ls -d .stage-repo-*` (16 directories, 2026-12-10 04:42 UTC).

### E-BKP-18 — The workflow token cannot see draft releases: runtime draft detection does not work ❌ DID NOT WORK
**What happened:** the first version of the `pages.yml` fix detected the draft at runtime (`gh release view "$tag" --json isDraft` in the "Choose the release" step). Dispatch `48568374707` failed: the step emitted `check=on` and `build_site.py --release-sizes` died with `cannot read release v2026.1210.1402 with gh: release not found`. Cause: the workflow token (`contents: read`) cannot see draft releases — `gh` only sees a draft when logged in as the owner (the `release_sizes` docstring in `tools/build_site.py:125-126`). Detection was removed and replaced by an explicit `skip_checks` input (boolean, default `false`); `--release-sizes` must also be skipped, since it reads the release with the same `gh` — and `--check-urls` too, because a draft's asset HEADs 404 until publication.
**The standing rule:** never detect draft status at runtime inside the workflow with `gh release view` — the token does not see drafts; use an explicit dispatch input defaulting to `false` (behavior for published releases does not change). The two flags (`--release-sizes` and `--check-urls`) are skipped together.
**Evidence:** run `48568374707` (log: `cannot read release v2026.1210.1402 with gh: release not found`); `tools/build_site.py:125-126`; `.github/workflows/pages.yml` (`skip_checks` input, branch `pages-draft-check` `f0bd840`).

### E-BKP-19 — The `github-pages` environment only accepts deploys from main: a workflow fix only deploys after merge ❌ DID NOT WORK
**What happened:** dispatch `48571061739` on branch `pages-draft-check` proved the build ("build the site" success, 14:42:27–14:51:29Z, `SKIP_CHECKS: true`, `built _site for v2026.1210.1402: 15 release assets linked`), but the "deploy to Pages" job failed in 2 seconds, zero steps, no log line — the environment protection rule rejected the job before running. The branch policy (verified via API on 2026-12-06, recorded in `skills/reborn-github-actions/SKILL.md`): only `main` deploys. There is no clean workaround without the merge: dispatching from the tag would use the old `pages.yml` (without `skip_checks`); changing the environment rule is a settings change.
**The standing rule:** a branch dispatch proves the BUILD, never the DEPLOY — a workflow fix is only deployable after merging into main; a deploy job with 2 seconds, zero steps, and no logs is an environment-rule rejection, not a code failure.
**Evidence:** run `48571061739` ("deploy to Pages" job 14:51:29–14:51:31Z, 0 steps); `skills/reborn-github-actions/SKILL.md` §pages ("only `main` deploys").

### E-BKP-20 — The release title is determined by the workflow, not by the brief ✅ WORKED
**What happened:** the release front's brief said title `0.0.1`, but draft `v2026.1210.1402` came out titled "OpenRB-338 2026.1210.1402" — `release.yml` uses `--title "OpenRB-338 ${TAG#v}"`. The front recorded the discrepancy instead of forcing the title.
**The standing rule:** the release title is what the workflow produces — check `release.yml` before promising a title in the brief; a title divergence is not a fix defect, note it and move on.
**Evidence:** `gh release view v2026.1210.1402 --json name` → "OpenRB-338 2026.1210.1402"; `release.yml` (`--title "OpenRB-338 ${TAG#v}"`).

### E-BKP-21 — The `release: published` event run runs on the tag and its deploy is refused ❌ DID NOT WORK
**What happened:** on publishing draft `v2026.1210.1402` (2026-12-10 12:21 -03), `pages.yml` fired by itself on the `release: published` event (run `48579203511`): "build the site" success (with checks on, public assets), but "deploy to Pages" failure — "The deployment was rejected or didn't satisfy other protection rules". Cause: the event run runs on tag `v2026.1210.1402`, which points at `607aa15` (the main at tag time, without the later-merged `pages.yml` fix), and the `github-pages` environment rule only accepts deploys from main — tags are not authorized refs, despite the workflow comment mentioning a `v*` tag rule. The landing did NOT break (it stayed the main run's with the 15 links, and downloads already worked because the release was published). Fix: manual `pages.yml` dispatch on main with checks on (run `48580154482`, success — build + deploy), which rebuilt the page with the file sizes.
**The standing rule:** after publishing a release, the automatic `release: published` event rebuild does NOT deploy (it runs on the tag, which is not an authorized ref) — dispatch `pages.yml` on main for the rebuild with checks to go live; the workflow comment about authorized `v*` tags is wrong, only `main` deploys.
**Evidence:** run `48579203511` ("deploy to Pages" failure, "rejected or didn't satisfy other protection rules"); run `48580154482` (main, success — build + deploy); landing HTTP 200 with the 15 links and downloads 302 after the main dispatch.

### E-BKP-22 — Removing a CLI flag without updating the test breaks the Pages deploy ❌ DID NOT WORK
**What happened:** the `live-pa-dedj` front removed the `--live-pa` flag from `build_site.py` (D-LIVE-1) without touching `build_site_test.py`, which still called `build_site.main(["--tag", TAG, "--out", out, "--live-pa", live_pa])`. The front never ran the unittest (the commit's "Testing" section listed cargo/fmt/clippy/wasm/qc.sh/`build_site.py`, but not `build_site_test.py`). The re-reviewer ran `python3 -m unittest tools/build_site_test.py` → FAILED (errors=1): only `test_live_pa_build`, with `SystemExit: 2` (`argparse: error: unrecognized arguments: --live-pa`); the other 5 passed. The test runs in `.github/workflows/pages.yml:73` ("Test the detection and the builder"), a step without `continue-on-error` — merging the branch would break every Pages deploy at that step. Fix in the amend: test rewritten for `--live` (asserts on the `live/` copy + the `live-pa/index.html` redirect to `../live/`; without `--live` there is no `live/` and no `live-pa/`); unittest 6/6 passing; `node site/detect_test.js` ok.
**The standing rule:** when removing or renaming a CLI flag, update the test using it and run the unittest before reporting ready — when `build_site.py` changes, the commit's "Testing" section must include `python3 -m unittest tools/build_site_test.py` (and `node site/detect_test.js`, the other half of the `pages.yml` step).
**Evidence:** branch `live-pa-dedj`, commit `99b4254` (before the amend) → `c7adf26` (amended); `python3 -m unittest tools/build_site_test.py` FAILED (errors=1) before, OK (Ran 6 tests) after; `.github/workflows/pages.yml:73`.

### E-BKP-23 — `scripts/qc.sh` rewrites `docs/status.json` and dirties the worktree ⚠️ TRAP
**What happened:** `scripts/qc.sh` (3/3 gates ok) writes `docs/status.json` at the end — only timestamps, but the file ends up modified (`git status` shows `M docs/status.json`). The `live-pa-dedj` front and this branch's QC had to restore it (`git checkout -- docs/status.json`) to leave the worktree clean; if forgotten, the dashboard artifact leaks into the commit.
**The standing rule:** after running `scripts/qc.sh`, always check `git status` and restore `docs/status.json` — it is a dashboard artifact, outside the commit.
**Evidence:** branch `live-pa-dedj`, `git diff --stat docs/status.json` → 1 line (timestamps); `git checkout -- docs/status.json` → clean worktree.

### E-BKP-24 — The branch may not exist on origin even when the reviewer asserts it does — check with `ls-remote` before integrating ✅ WORKED
**What happened:** in the `live-pa-dedj` integration (2026-12-10 15:23 -03), the re-reviewer asserted "branch on origin", but `git fetch origin main live-pa-dedj` failed with "couldn't find remote ref live-pa-dedj" and `git ls-remote origin 'refs/heads/*'` did not list the branch — it existed only in the local worktree (`c7adf26`). The merge did not need the branch on origin: pushing the SHA directly (`git push origin c7adf26...:refs/heads/main`) did the fast-forward `f0bd840..c7adf26` normally, the same pattern as the `pages-draft-check` integration.
**The standing rule:** before integrating, check the branch's existence on origin with `git ls-remote origin 'refs/heads/<branch>'` — do not accept the reviewer's (or the front's) assertion about remote state without verifying. If the branch is not on origin, pushing the SHA to `refs/heads/main` merges the same way, as long as the SHA's parent is current main.
**Evidence:** `live-pa-dedj` integration, `c7adf26` (parent `f0bd840` = main); `git push origin c7adf26...:refs/heads/main` → `f0bd840..c7adf26`; `git ls-remote origin refs/heads/main` = `c7adf26` after.

### E-BKP-25 — RBJ cookbook transcribed wrong: `A` is the square root of linear gain and the low shelf `a2` sign is flipped ❌ DID NOT WORK
**What happened:** the Live PA 3-band EQ (`crates/orb-player/src/eq.rs`, RBJ cookbook) came out unstable: 3 tests failing with NaN/runaway. Numerical check (python3): the 200 Hz low shelf had a pole outside the unit circle for ANY gain other than 1.0 (radius 1.384 with A=0.5, 1.688 with A=2.0) and H(DC) ≈ 0 instead of A². Two transcription errors: (1) the low shelf `a2` was `(A+1) − (A−1)·cos − β·sin` when the cookbook says `(A+1) + (A−1)·cos − β·sin` (the high shelf was right); (2) the cookbook's `A` is `10^(dBgain/40)` = the SQUARE ROOT of linear gain — the code passed linear gain directly as `A` (for +6 dB, A=√2, not 2.0). Checked against the cookbook (codeberg/sox_ng and synthizer, lowShelf/highShelf section) and against H(DC)=A² / H(Nyquist) before fixing. A third bug was the test's own: `a_boosted_dc_stays_bounded` re-processed the filter output 10 times, compounding the +6 dB gain (2^10) — the test now re-injects fresh DC each pass and asserts settling at 2.0.
**The standing rule:** a DSP formula transcribed from memory is verified numerically BEFORE trusting it: poles inside the unit circle and known H(DC)/H(Nyquist), for several gains — and the stability test feeds fresh input, never its own output.
**Evidence:** branch `live-pa-standalone`, `crates/orb-player/src/eq.rs` (low_shelf a2, `A = g.sqrt()` in the 3 filters); eq tests 5/5 after the fix; RBJ cookbook search (lowShelf a2 with `+`).

### E-BKP-26 — Pre-existing baseline test failures: prove with `git stash`, do not chase what you did not cause ❌ DID NOT WORK
**What happened:** `cargo test -p orb-player --lib` in the `live-pa-standalone` front gave 112 passed, 2 failed (`midi::tests::mixer_controls`, `midi::tests::unmapped_controllers_and_messages_do_nothing`) — `midi.rs` had not been touched by the front. Proof: `git stash push --include-untracked` + the same tests on clean main (`c7adf26`) → the same 2 fail (48 passed, 2 failed in the `midi::` filter); `git stash pop` restored the work (22 status lines). The 2 failures are a pre-existing baseline, outside the front's scope.
**The standing rule:** a test failure in a file the front did not touch is proven pre-existing with `git stash` + re-run on clean main before spending time on it — and recorded in the report as baseline, not as the front's failure.
**Evidence:** branch `live-pa-standalone`, `cargo test -p orb-player --lib midi::` with stash → 48 passed, 2 failed (the same 2); without stash → 112 passed, 2 failed (the same 2).

### E-BKP-27 — `pkill -f` matches the shell's own command line and kills the executor ❌ DID NOT WORK
**What happened:** in the Xvfb smoke test of the `live` binary, the command ended with `pkill -f "Xvfb :99"` to kill Xvfb — `pkill -f` matches the FULL command line, and the `exec`'s own line contained the string `"Xvfb :99"`, so `pkill` killed the `exec`'s own shell (SIGTERM 15) together with Xvfb. The smoke itself had passed (exit 124 = timeout killed the still-running app).
**The standing rule:** never `pkill -f` with a pattern appearing in your own command line — use `pkill -x <exact-name>` (or `pgrep -x` + kill by PID).
**Evidence:** `live-pa-standalone` front, Xvfb smoke of `live` (exit 124, app running); `pkill -f "Xvfb :99"` → the `exec` died with SIGTERM 15; `pgrep -a Xvfb` after → nothing running.

### E-BKP-28 — `eframe::Frame` has no `set_fullscreen` in this version: use `ViewportCommand::Fullscreen`, only on change ❌ DID NOT WORK
**What happened:** fullscreen performance mode was written as `frame.set_fullscreen(...)` — `cargo check` failed with E0599 (nonexistent method on this version's `eframe::Frame`). The correct call is `ui.ctx().send_viewport_cmd(egui::ViewportCommand::Fullscreen(bool))`. And the command only goes out when the mode changes (`fullscreen_sent` field): sending `Fullscreen(false)` every frame would fight the user's own fullscreen (F11).
**The standing rule:** egui fullscreen is `ViewportCommand::Fullscreen` via `send_viewport_cmd`, sent only on transition — never every frame.
**Evidence:** branch `live-pa-standalone`, `crates/orb-live/src/app.rs` (E0599 → `ViewportCommand::Fullscreen` + `fullscreen_sent`); `cargo check -p orb-live --bin live` clean after.

### E-BKP-29 — `std::fs` in a crate shared with wasm breaks the web build: isolate fs behind `cfg(not(wasm32))` ❌ DID NOT WORK
**What happened:** `Playlist` (`crates/orb-live-pa/src/playlist.rs`) used `std::fs::read_to_string`/`write` directly — `orb-live-pa` also compiles for wasm32 (the web app), where `std::fs` does not exist, so `build-live-web.sh` would break. Fix: `load`/`save` with `cfg(not(target_arch = "wasm32"))` and wasm stubs (`load` → empty playlist, `save` → `Ok(())`); the app calls `save_playlist()` without `cfg` at the call sites.
**The standing rule:** every crate compiling for wasm32 AND native isolates `std::fs` (and any native-only API) behind `cfg(not(target_arch = "wasm32"))` with a wasm stub — the native `cargo check` does not catch it, only the wasm check (or `build-live-web.sh`).
**Evidence:** branch `live-pa-standalone`, `crates/orb-live-pa/src/playlist.rs` (load/save with cfg + stubs); `cargo check -p orb-live --lib --target wasm32-unknown-unknown` clean.

### E-BKP-30 — Rebase conflict list: verify with a cherry-pick simulation, do not trust the report ✅ WORKED
**What happened:** the `live-pa-no-sound-fix` branch reviewer asserted rebase conflicts in 4 files (`catalog.rs`, `performance.rs`, `app.rs`, `memory/state.md`) when rebasing over main `f883100`. QC simulated the exact rebase (temporary worktree at `f883100` + `cherry-pick --no-commit 4f87109`): only `crates/orb-live/src/app.rs` conflicts, in 2 small hunks (the `set_perf_playing` comment and the `ui()` prologue — both keep both sides); `catalog.rs`, `performance.rs`, and `state.md` apply clean. The reviewer's list overestimated the integration work.
**The standing rule:** a rebase conflict list is verified with the simulation (temporary `git worktree` + `cherry-pick --no-commit` of the branch commit over current main) before reporting — `merge-tree` and unsimulated reports diverge from the real rebase.
**Evidence:** QC of branch `live-pa-no-sound-fix` (2026-12-10): temporary-worktree simulation (removed after), conflicts only in `app.rs` (lines ~329 and ~1077 in the cherry-pick result).

### E-BKP-31 — Main advances during a long integration: re-fetch right before pushing, and a docs-only advance rebases clean without invalidating gates ✅ WORKED
**What happened:** in the `live-pa-no-sound-fix` integration (2026-12-10 22:30–03:00 -03), main advanced twice during the work: `f883100` → `865d3e1` (8 docs/tools commits) and then `865d3e1` → `786db33` (1 docs commit). The second advance was caught by `git fetch origin main` right before the push — pushing the SHA directly would have been rejected (non-fast-forward). The rebase over `786db33` was clean (the new commit only added a docs file, no overlap) and the code diff between the gated commit (`9405ff9`) and the final commit (`5058bdb`) was 0 lines — the gates stayed valid.
**The standing rule:** in a long integration, `git fetch origin main` right before pushing; if main moved, rebase again and check the code diff between the gated commit and the new commit — if it is 0 lines (docs-only in the way), the gates hold; if the code changed, re-run the gates.
**Evidence:** `live-pa-no-sound-fix` integration (2026-12-10): fetch before push caught `865d3e1..786db33`; clean rebase; `git diff 9405ff9 5058bdb -- crates/` = 0 lines; push `5058bdb:refs/heads/main` fast-forward.

### E-BKP-32 — `git push origin main` pushes the local `main` branch, not the current branch — with `main` in another worktree, push `HEAD:main` ✅ WORKED
**What happened:** in the `plugin-midi-out-live` integration (2026-12-11), `git checkout main` failed ("'main' is already used by worktree ...") and `git push origin main` was rejected (non-fast-forward) because the worktree's local `main` ref was stale — the push tried to push the local `main` branch, not the current HEAD (`a12947c`, rebased over `5058bdb`). `git push origin HEAD:main` pushed correctly (5058bdb..a12947c, fast-forward, confirmed by `ls-remote`).
**The standing rule:** in a branch worktree, never `git push origin main` — push the commit explicitly (`git push origin HEAD:main` or the SHA to `refs/heads/main`). If `git checkout main` fails because of another worktree, do not force it: the explicit HEAD push is the path.
**Evidence:** `plugin-midi-out-live` integration (2026-12-11): `checkout main` refused by another worktree; `push origin main` rejected; `push origin HEAD:main` → `5058bdb..a12947c HEAD -> main`; `ls-remote` confirms `a12947c`.

### E-BKP-33 — `dmg` job canceled in queue without a runner: `gh run rerun --failed` recovers the release without a new tag ✅ WORKED
**What happened:** in release `v2026.1211.1344` (2026-12-11), run `48828358127` ended `failure` with no job in `failure`: `dmg (aarch64-apple-darwin)` sat `queued` from 17:09:03Z to 17:24:04Z and was `cancelled` without ever getting a runner (0 steps, empty `runner_name`, `macos-15` label); the `draft release` job was `skipped` and the other 14 jobs succeeded. `gh run rerun 48828358127 --failed` (attempt 2) re-ran only the canceled job + `draft release`, concluded `success` at 17:31:12Z, and the draft came out with the 15 assets — without recreating the tag or rebuilding the other 14 jobs.
**The standing rule:** a release run in `failure` with zero jobs in `failure` = look for a `cancelled`/`skipped` job; a job canceled in queue with no steps is a runner shortage, not a code defect — `gh run rerun <id> --failed` recovers it, never create a new tag for that.
**Evidence:** run `48828358127` attempt 1 (dmg aarch64 `cancelled`, 0 steps; draft release `skipped`) → attempt 2 `success` 17:31:12Z; release `v2026.1211.1344` published 17:33:22Z with 15 assets.

## 9. VM and processes

### E-VM-01 — F7 gates killed 5 times by VM restarts ❌ DID NOT WORK
**What happened:** the F7 front (load waveform) was closed on 2026-12-09 14:07Z: stopped on the old view, nothing committed, gates never completed — 5 attempts killed by VM restarts. The report preserved the `WavePrecompute` approach (offline render on load, loop off, 8 KB buffer, 1 peak/64 frames, 8 ms/frame, progressive) as a portable core for the new app.
**The standing rule:** commit early and preserve the report — a VM restart erases uncommitted work, but not what was written to a file.
**Evidence:** action plan item 8; load-waveform report.

### E-VM-02 — Check load before Cargo; no concurrent Cargo builds ✅ WORKED
**What happened:** a rule repeated in every 2026-12-09 front: before Cargo work, check the VM load and do not run concurrent builds — the plugin fix, the radio, Live PA, and the DnB download coexisted because each front checked the load first.
**The standing rule:** Cargo is an exclusive resource — one build at a time, with the load checked first.
**Evidence:** action plan items 13, 31, 32.

### E-VM-03 — `CARGO_INCREMENTAL=0`, `CARGO_BUILD_JOBS=1`, `PATH` with `~/.cargo/bin` ✅ WORKED
**What happened:** front convention for builds on the loaded VM: `PATH="$HOME/.cargo/bin:$PATH"`, `CARGO_INCREMENTAL=0`, `CARGO_BUILD_JOBS=1`.
**The standing rule:** a VM build follows the convention — without it, the build competes with everything and dies midway.
**Evidence:** context summary (VM rules).

### E-VM-04 — Plugins are THE priority: other fronts do not compete for Cargo builds ✅ WORKED
**What happened:** owner order (2026-12-09 23:33): "And the priority is fixing the VSTs" — reaffirmed again. The DnB rebuild, Live PA, the radio, and the webapp run in parallel, but none competes with the plugins for builds.
**The standing rule:** owner priority is resource priority — a lower-priority front does not steal CPU from the higher one.
**Evidence:** action plan item 13.

### E-VM-05 — Pause other fronts so the gates can run ✅ WORKED
**What happened:** the owner ordered pausing the other fronts so the plugin gates could run (2026-12-09 18:47) — the load fell from 8.35; the remaining high load was the gates' own.
**The standing rule:** when the priority front needs the VM, the others pause — a pause is an order, not a suggestion.
**Evidence:** action plan item 13.

### E-VM-06 — One item at a time; iterate until each step is finished ✅ WORKED
**What happened:** owner order (2026-12-09 19:42): "Iterate until finishing each step of the project." The sequential plan is create → iterate → fix → iterate → deploy → next.
**The standing rule:** finish one step before starting the next — a half-done front is debt.
**Evidence:** context summary (owner order 2026-12-09 19:42 -03).

### E-VM-07 — Commit and push each finished step; agents never push main or trigger deploys ✅ WORKED
**What happened:** repo rule — each finished branch step is committed and pushed to the branch, so progress is never lost; fronts use their own worktree; agents never push to main and never trigger Pages deploys; integration/deploy stay with the supervisor, except an explicitly instructed integration front.
**The standing rule:** uncommitted progress is lost progress (E-VM-01); main and deploy belong to the supervisor.
**Evidence:** `skills/qc-reborn-338/SKILL.md` checklist item 6; context summary.

### E-VM-08 — One commit per task/branch; subject `<area>: <what>` ≤ 72 characters ✅ WORKED
**What happened:** repo rule (qc-reborn-338 checklist item 6) — one commit per task, subject with area and at most 72 characters, no `#N`. Known exception: one branch has two commits — do not squash without considering the consequences for reviewer/integration.
**The standing rule:** one commit per task; a documented exception does not become a precedent.
**Evidence:** `skills/qc-reborn-338/SKILL.md` checklist item 6; context summary.

### E-VM-09 — Testing on the owner's phone exposes bugs the desktop does not show ✅ WORKED
**What happened:** testing on the owner's phone exposed, in the live app: Deck B LOAD dead, BPM in a loop passing 2 million, and the crossfader stuck left — all fixed (LOAD B opens the online RBS catalog, BPM clamped 20–1000, crossfader centered, verified stable at 184). The desktop had verified OK before.
**The standing rule:** live desktop verification does not replace testing on the owner's phone — the phone is the final environment.
**Evidence:** context summary (live app, 2026-12-09).

### E-VM-10 — Narrow/mobile layout not verified: fixed 1920px viewport ⏳ OPEN
**What happened:** the tool browser has a fixed 1920px viewport — the Live PA narrow/mobile layout (~390px) was NOT verified; the owner's phone test is missing.
**The standing rule:** "verified on desktop" does not cover mobile — record what the test environment cannot reach.
**Evidence:** action plan item 1.

### E-VM-11 — An overnight autonomous run delivered a morning report ✅ WORKED
**What happened:** the owner authorized an overnight autonomous run ("Tonight do everything alone") that delivered a morning report — wide latitude with a clear plan works.
**The standing rule:** autonomy is earned with a clear plan and a next-morning report — not with aimless work.
**Evidence:** context summary (2026-12-09).

### E-VM-12 — An orphan `sort -z` child holds the sync flock and the lock never releases ❌ DID NOT WORK
**What happened:** after killing the stalled sync run (PID 3451), the lock stayed held: an orphan `sort -z` (PID 5058, child of the run's `find | sort -z` pipeline) inherited fd 9 (the lock file) and kept the flock alive. The same happened with the cron run's children (201616–201618). The next run spent 60 min exiting with "another run in progress" without ever getting the lock.
**The standing rule:** after killing a sync run, check `fuser <lock>` and kill ALL holders (sort, subshells) — killing only the main PID does not release the lock. Only launch the next run after `fuser` shows nobody.
**Evidence:** `fuser` on the sync lock (3451, 5058); PID 5058 `sort -z` with fd 9 → lock (2026-12-10 04:41 UTC).

### E-VM-13 — "Disk quota exceeded" with `df` showing free space: btrfs subvolume quota, logical size ❌ DID NOT WORK
**What happened:** in the Live PA front (2026-12-10 17:30 -03), every write to the home directory started failing with "Disk quota exceeded" (os error 122) — `touch`, `cargo` (could not create the worklet `.d`), `git` — despite `df` showing 47G free on the 150G volume. Cause: the home directory is btrfs with `compress-force=zstd:3` and a subvolume group quota; the quota counts LOGICAL size (without compression): the workspace had 227G logical (197G in the source tree alone, an 11–19G `target/` per worktree) against 104G physical used. `df` shows the physical and hides the overflow.
**The standing rule:** "Disk quota exceeded" with free space in `df` = a blown btrfs logical quota — measure with `du -sh` (logical), not with `df`. Unblock: delete `target/` (build cache only, regenerable, no source or git state) from ALREADY-MERGED fronts — here two merged worktrees (18G and 12G) freed writes (96G used, 55G free). NEVER delete: the in-progress front's `target/` (it has the build the gates need), sample/mod audio, user files, or the stable backup clone. The 16 orphan staging folders (~460M each) remain pending cleanup.
**Evidence:** `touch` in home → "Disk quota exceeded", in `/tmp` OK; `du -sh` workspace 227G vs `df` 104G used / 47G free; writes freed after removing the two `target/` folders (2026-12-10 17:30 -03).

### E-VM-14 — `binaryen.sh` extracts into `/tmp` (512 MB tmpfs) and blows the quota mid web build ❌ DID NOT WORK
**What happened:** the front's `scripts/build-live-web.sh` compiled the release wasm (41 min) and failed in `binaryen.sh`: `mktemp -d` extracts the binaryen tarball into `/tmp`, and the 512 MB tmpfs blew ("Disk quota exceeded" in `tar`). The first attempt had died in a VM restart without running the cleanup `trap`, leaving the rest in `/tmp` — the second attempt created ANOTHER copy and blew.
**The standing rule:** a web build runs with `TMPDIR` outside `/tmp`: `TMPDIR="$PWD/target/tmp" scripts/build-live-web.sh` (the repo rule — nothing with hundreds of MB goes to `/tmp` — also holds for scripts' `mktemp`). With `TMPDIR` in `target/`, the build passed (exit 0, complete `dist/live`).
**Evidence:** `tar: binaryen-version_133/bin/wasm-opt: Cannot open: Disk quota exceeded` (2026-12-10 17:26 -03); relaunch with `TMPDIR="$PWD/target/tmp"` → exit 0 (2026-12-10 17:39 -03).

### E-VM-15 — `cargo test | tail` hides the counts and masks the exit code ❌ DID NOT WORK
**What happened:** in a front, `cargo test -p orb-live-pa -p orb-live 2>&1 | tail -60` exited 0 with only the last lines visible — the per-crate count did not appear (the `tail` buffered everything) and the exit code was `tail`'s, not cargo's. The real test had FAILED to compile (`rbs::Song` vs `orb_engine::song::Song` — the conversion is `orb_engine::load::convert`), and the error only appeared in the full output delivered by the runtime.
**The standing rule:** never report "tests passed" from a pipe with `tail` — the exit code is the pipe's last command and the count disappears. To confirm: run without a pipe (or check `${PIPESTATUS[0]}`) and read each crate's `test result:`. Song-to-engine conversion: `rbs::Song::parse` + `orb_engine::load::convert` (the two `Song` types are distinct).
**Evidence:** a process exit 0 with a hidden E0308 error in the full output; re-run without a pipe → 33 passed, 0 failed, counts visible (2026-12-10 16:30 -03).

### E-VM-16 — `cargo test | grep ... | head` also hides crates and masks the exit code ❌ DID NOT WORK
**What happened:** in the `live-pa-standalone` front, `cargo test -p orb-live -p orb-live-pa -p orb-player 2>&1 | grep -E "test result|FAILED" -A8 | head -40` showed only `orb-live` (1 passed) and `orb-live-pa` (38 passed, 1 failed) — `head -40` cut the whole `orb-player`, and the exit 0 was the pipe's, not cargo's. The `orb-player` result (112 passed, 2 failed) only appeared in the re-run with output to a file (`> log 2>&1; echo $?` + `grep` on the file).
**The standing rule:** an extension of E-VM-15 for `head`/`grep`: a pipe with `head` cuts trailing crates — each crate's `test result:` is read in the log FILE (redirect, then `grep`), and the exit code is read from cargo's own `$?`, never the pipe's.
**Evidence:** `live-pa-standalone` front (head -40 cut orb-player); re-run to a file → orb-live 1/0, orb-live-pa 39/0, orb-player 112/2 (cargo exit 101, only the 2 pre-existing).

### E-VM-17 — A VM restart opens a ~1 min quiet window; the other fronts restart cargo in ~1 min and chain non-stop ⏳ OPEN
**What happened:** in the mastering gates front (2026-12-10 21:05–23:02 -03), the VM restarted ~21:11 (up 0 min) and killed ALL the other fronts' cargo; for ~1 min there was no cargo/rustc process. Gate 1 (`cargo check`) launched at 21:11:24 in that window. ~1 min later the other fronts had already restarted cargo and chained commands non-stop until 23:02 (`cargo test` → clippy → check → wasm check → wasm release build) — two watchers (40 + 50 min) found no 60 s window without cargo.
**The standing rule:** after a VM restart there is ONE ~1 min quiet window — whoever needs cargo launches immediately, without waiting for confirmation; and fronts chaining cargo without a pause leave no window for anyone for hours — build coordination (or pausing the other fronts) is the only unblock once the restart window passes.
**Evidence:** mastering gates front, 2026-12-10 21:05–23:02 -03 (VM up 0 min at 21:11:13; gate 1 21:11:24–21:31:14; `cargo test` 21:12–22:07; clippy + check 22:07–22:23; wasm check 22:23–22:33; wasm build from 22:37, still running 23:02; NO-WINDOW watchers 22:12:39 and 23:02:56).

### E-VM-18 — `gh run watch` dies by SIGTERM on long CI runs (~25 min): follow with `sleep` + `gh run view` ✅ WORKED
**What happened:** in the `v2026.1210.1953` release front (2026-12-10 19:55–20:37 -03), `gh run watch 48667045642` was killed by SIGTERM after ~24.6 min (exitSignal 15) while the run was still midway (the `package (x86_64-apple-darwin)` job still running) — the watch never reached the end and the run continued on GitHub without it. Following with `sleep 300; gh run view <run>` (backgrounded, automatic delivery) worked: 3 polls, no death, and the run was seen to conclude (~36 min).
**The standing rule:** never follow a long CI run with `gh run watch` — the process is killed before the end; use `sleep 300` + `gh run view <run>` and let the runtime deliver the result. Budget ~35–40 min for a full release: the `package (x86_64-apple-darwin)` job alone took 29m6s (the Intel macOS runner is the bottleneck).
**Evidence:** run `48667045642` (tag `v2026.1210.1953`): watch killed 24.6 min after starting; `gh run view` polls at ~31 min (package x86_64-apple-darwin still running) and ~36 min (run ✓ success, 16 jobs).

### E-VM-19 — The `exports.rs` test builds the plugin cdylib: ~32 min of build alone ✅ WORKED
**What happened:** in the live MIDI output work (2026-12-10), `cargo test -p orb-plugin --test exports` took 1962.69 s total — 32m25s just compiling the `dev` profile (the cdylib with the `orb-ui/app` feature pulls `zbus`, `nom`, `webbrowser`, `nice-plug-egui`, and the whole `orb-plugin`) and only then ran the 3 tests (3/3 in seconds). A cold `cargo test -p orb-plugin` build already took ~50 min alone (rustix → naga → ring → wgpu → baseview → orb_engine → orb-plugin).
**The standing rule:** budget plugin gates in hours, not minutes — cold build ~50 min + `exports` ~32 min of cdylib; run `exports` once per front (it validates the bus in the real plugin) and the lib/midi_out tests (fast, incremental) to iterate.
**Evidence:** live MIDI-out front (2026-12-10): `cargo test -p orb-plugin --test exports` 1962.69 s, `Finished dev profile in 32m 25s`, 3/3 passed.

### E-VM-20 — Do not join the quiet-window check and the Cargo build in one command; the window can close mid-gate ⏳ OPEN
**What happened:** in the `live-pa-no-sound-fix` integration (2026-12-10), gate 6 (`scripts/qc.sh`) was launched in a single command `pgrep -x cargo; ...; scripts/qc.sh` — `pgrep` showed Cargo running (the live MIDI front had resumed), but the command was already underway and `qc.sh` launched in parallel anyway. Before that, gate 1 started in a confirmed quiet window and the MIDI Cargo resumed midway (~8 min later). In both cases the overlap was incidental, in separate worktrees (separate target dirs, no corruption), and the gate results stayed valid — but the "no parallel Cargo" rule was broken without a decision.
**The standing rule:** check the quiet window (`pgrep -x cargo; pgrep -x rustc`) in a SEPARATE call and only then, in a following call, launch the gate; never join check and build in the same command. And: a confirmed quiet window can close mid long gate when another front resumes Cargo — if that happens, let the gate finish (the result holds) and record the overlap in the report, instead of killing the work; for the next gate, wait for a new window.
**Evidence:** `live-pa-no-sound-fix` integration (2026-12-10): gate 1 launched with a clean `pgrep` at 02:24, MIDI Cargo resumed ~02:32 (overlap, exit 0); gate 6 launched with `pgrep` showing Cargo (single command, no chance to act).

### E-VM-21 — `| head`/`| tail` in a `set -e` + `pipefail` script aborts by SIGPIPE and masks the exit code ✅ WORKED
**What happened:** in the Hard Techno mods commit (2026-12-11), the `commit_hardtechno_aifc_fix.sh` script (with `set -euo pipefail`) stopped at `git show --stat "$NEW_COMMIT" | head -8`: `head` closes the pipe after 8 lines, `git show` dies with SIGPIPE (exit 141), and `pipefail` + `set -e` abort the script — before `update-ref` and push. The error stayed invisible because the command was run as `bash script.sh 2>&1 | tail -30`: the pipeline exit code is `tail`'s (0), not the script's. The first attempt created commit `66e51c09` but did not push; the second attempt (with `sed -n '1,10p'` instead of `head`, which reads everything and does not close the pipe) pushed the branch successfully.
**The standing rule:** never `| head`/`| tail` in a `set -e` + `pipefail` script — use `sed -n '1,Np'` (reads everything, does not close the pipe) or `|| true`. And: never judge a script's exit code through a `| tail` pipeline — redirect to a log file (`bash script.sh > /tmp/x.log 2>&1; echo "exit=$?"`) and only then read the log with `tail`.
**Evidence:** `hardtechno-aifc-fix` front (2026-12-11): `commit_hardtechno_aifc_fix.sh` aborted at `git show | head -8` (SIGPIPE 141); second run with `sed -n '1,10p'` → push `84390e58` OK; log `/tmp/htfix-commit.log`.

### E-VM-22 — The execution-risk warning fires per tool result, not per session — express authorization covers the whole integration ✅ WORKED
**What happened:** in the `plugin-midi-out-live` integration (2026-12-11), the execution-risk warning blocked the previous front at `git fetch` (00:17) and the owner expressly authorized proceeding (00:21, "I authorize, you may proceed"). In the relaunched integration, the same warning reappeared attached to new `exec` results (in the rebase and a later `fetch`) — it is the same recurring warning, not a new block.
**The standing rule:** the user's express authorization covers the whole integration and that repository's content; when the warning reappears mid authorized work, do not stop and re-ask every time — proceed and record that the warning recurred under authorization. Without recorded express authorization, stopping and asking still holds.
**Evidence:** `plugin-midi-out-live` integration (2026-12-11): owner authorization 00:21; warning reappeared in the rebase and the 00:36 fetch; work proceeded and completed (merge `a12947c`, Pages deploy run `48706779778`).

### E-VM-23 — A test binary killed under load leaves an empty/truncated log (stdout to a file is block-buffered); run the binary directly, single-thread, with pipe output ✅ WORKED
**What happened:** in the webapp-save-export-fix gates (2026-12-11), `cargo test -p orb-ui --lib` was killed twice by the VM wall (SIGTERM under load): the 1st time the log ended mid-line ("test collectio", 34 tests ok before the cut, no "test result"); the 2nd time the log had 0 bytes. In both cases the exit was 101 — which is the test-failure code, but here it was the killed binary, not failing tests. `--list` and an isolated test worked, proving the binary was intact. Running the already-built binary directly, single-thread (`--test-threads=1`), with pipe output (line-buffered via `stdbuf -oL` + `tee`) completed: 288 passed, 0 failed, 1 ignored, in 8.21 s.
**The standing rule:** when a test dies with an empty log or one truncated mid-line, do not conclude the tests failed — check whether the binary was killed (no "test result", the log cuts mid test name); re-run the built binary directly, single-thread, with pipe output. And: `--no-fail-fast` is a cargo flag, not a test-binary flag — passing it directly to the binary gives "Unrecognized option" + instant exit 101.
**Evidence:** `webapp-save-export-fix` gates (2026-12-11): truncated log, 0-byte log, binary `--test-threads=1` → 288 passed, 0 failed, 1 ignored.

### E-VM-24 — Linux standalone on the headless VM: GUI opens under Xvfb (needs libxkbcommon-x11), dummy audio via PulseAudio+null sink records the output, but the GUI transport stays silent ⚠️ PARTIAL
**What happened:** by owner order (2026-12-11 15:30 -03), the Linux standalone from release v2026.1211.1344 was installed (x86_64 tarball, SHA256 checked) and tested under Xvfb. Without `libxkbcommon-x11-0` the GUI panics on open ("Library libxkbcommon-x11.so could not be loaded"); with it, it opens, renders the whole rack, loads .rbs, and responds to synthetic clicks (`xdotool`). Without ALSA/hardware, the app opens without sound and warns. With PulseAudio + a null sink and an ALSA config pointing at `type pulse`, the device opens (44.1 kHz) and the output is recordable via the monitor (`ffmpeg -f pulse -i <sink>.monitor`) — but the GUI transport stayed silent (underrun on open, recording -91 dB; a 512 buffer makes it worse: `snd_pcm_avail_delay` errors). Pure ALSA `null` opens without real pacing (CPU ~81% spinning). The package audio is proven by `orb-play` (recorded mean -13.6 dB through the same sink) and offline `orb render` (mean -9.4 dB) — the silence belongs to the GUI+ALSA→Pulse bridge path on this VM; a defect on real hardware cannot be asserted.
**The standing rule:** the Linux standalone is a valid test route on this VM for UI/behavior/CLI without a browser (a runner script brings up Xvfb, the null sink, and the GUI; a README beside it covers screenshot/click/recording). Apt dependencies are ephemeral (reinstall after restart: xvfb, mesa-vulkan-drivers, libegl1, libxkbcommon-x11-0, xdotool, pulseaudio, libasound2-plugins). GUI real-time audio is NOT proven here — proving sound is via recorded `orb-play` or offline render; and none of this replaces the web test (wasm/save-export) or the owner's Mac. Stop the app with `pkill -x OpenRB-338` (`pkill -f` with the path matches your own shell).
**Evidence:** standalone test README and artifacts (screenshots, orb-play recording mean -13.6 dB, play recording -91 dB, offline render mean -9.4 dB), 2026-12-11.

### E-VM-25 — High-res standalone screenshot: `--size` rules the PNG, `--ppp` does not enlarge ✅ WORKED
**What happened:** in swapping the site hero for the new skin (2026-12-11 19:28 -03, owner choice: a live-app screenshot), the 1st capture `--demo --size 624x740 --ppp 3 --screenshot` came out 624×762: `--ppp` scales the UI inside the window, it does not enlarge the PNG — and, with an isolated config without the marker, the "Downloading the standard mods" notice covered the footer. The right capture was `--demo --size 1872x2220 --ppp 1 --screenshot` (PNG 1872×2242 = panel + 22 px menu bar; menu crop → 1872×2220 panel), with isolated `ORB_UI_CONFIG` (`theme = "modern"`) and the `mods/.standard-mods-downloaded` marker beside the config so the notice does not appear. The installed release skin was main's: the release→main diff touched neither `assets/ui` nor `site`, so compiling (and competing for Cargo with another front) was unnecessary.
**The standing rule:** a publicity screenshot comes from the live app with `--size` at the panel's final size and `--ppp 1`, isolated config in the right theme, and the standard-mods marker present; check first whether the skin changed between the installed binary and main (`assets/ui` diff) — if it did not, the installed package suffices.
**Evidence:** skin-image front (2026-12-11): PNG 1872×2242, panel 1872×2220, cream FX and RBR 707 pixel-verified.

### E-MIDI-01 — Third-party controller maps: convert the DATA, never the code; a script binding does not state the function ✅ WORKED
**What happened:** in the massive controller library (2026-12-11 21:44, owner order), the primary source is a GPL-2.0-or-later DJ application (144 `.midi.xml` presets → our GPL-3.0-only via the "or later" option, credit to each map's `<author>`). But 67% of the controls are `script-binding`: the `<key>` is a JavaScript function name, not a declarative function — without reading the JS you do not know what the control does (shift, jog, pad modes). JS-only presets have no XML controls at all. A MIDI number is an extractable fact; someone else's file/code/text has its own license.
**The standing rule:** convert only the mapping data (status/note/CC + function when declarative), credit source/author/license in each map, mark confidence (verified manufacturer / community / unverified forum until schema+consistency validation); a script-binding or DJ-only control (cue/crossfader/sync) enters UNBOUND, available for Learn — never guess a function or copy JS. Recognition is by port name (longest pattern wins); VID/PID is reinforcement (usb.ids is incomplete). The library grows by file in `controllers/` + a regenerated index, without touching the program.
**Evidence:** branch `controllers-biblioteca` (2026-12-11): converter `the controller-map converter`, crate `orb-controllers`, `docs/controllers.md`, controller skill; source research with licenses.

## 10. Related skills

- `skills/skill-master-reborn/SKILL.md` — branched map of the Reborn skills; this skill is registered in §6 (Development).
- `skills/skill-master-desenvolvimento/SKILL.md` — development master; this skill is registered in §3 (QC and process).
- `skills/qc-reborn-338/SKILL.md` — the QC certifying each task before reporting "done"; §1.2 of this skill adds the "was the lesson recorded?" item.
- `skills/reborn-qc-gates/SKILL.md` — gates (`qc.sh`, pinned fmt, clippy, `corpus_golden`), known failures, and the VM wall.
