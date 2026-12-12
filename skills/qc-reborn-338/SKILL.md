# QC Reborn 338

Certifies that a finished task/step complies with the roadmap and the implementation plan, before it is reported as ready. Use ALWAYS when finishing a task — the agent runs this skill before reporting "done", and the lead agent runs it again on the completion report before integrating.

## Sources (read before certifying)

- `ROADMAP.md` at the repo root (milestones, phases, order)
- `memory/state.md` (current state, decisions, known reds)
- The task plan: `memory/t9-rack.md` (T9 modular), `memory/rack-interaction-plano.md` (Module 5), `memory/vst3-plano.md` + `memory/vst3-host-pesquisa.md` (T10 VST3 host), `memory/vst-plugin-suite-plano.md` (T11 VST suite), `memory/t10-daw.md`
- The task's acceptance criteria (agent brief / backlog task)

## Checklist

1. **Roadmap:** the work matches the milestone/phase and order in `ROADMAP.md`; nothing from a later phase was smuggled in; nothing from the current phase is missing.
2. **Plan:** every acceptance criterion verified WITH EVIDENCE (command + output), not merely asserted. A criterion without evidence is an unmet criterion.
3. **Gates:** `scripts/qc.sh --ui` green except the 9 known pre-existing failures (1 `part_textures` 188 vs 189 + 2 `skin` + 6 `wired`); compare before/after with `--no-fail-fast` — the list must not grow. Formatting with the pinned nightly `nightly-2026-10-18`; clippy wasm; engine + orb-ui green.
4. **Compatibility:** old songs byte-identical (`corpus_golden` green); `.rbs` opens in stock ReBirth with defaults, no error; `.rbse` is the `CAT RBSE` container (same chunks as RB40, different catalog — Reborn accepts it, upstream rejects it with "not an RB40 song"; format blocking, not DRM, `docs/rbse.md`); a save never converts RBSE back to RB40 (Save As to `.rbs` is the way back); never save `.rbs` + `.rbse` side by side; an "Export standard .rbs" action exists (RB40, without the fork chunks).
5. **Skins:** only the modern one changes, unless the task says otherwise; the classic one stays frozen at `15b3197` (no sampler row); no stretched SVG; AI label errors in mockups NEVER go to the real screen; modern colors are the hex values extracted from the approved mockup.
6. **Repo rules:** one commit per task; subject `<area>: <what>` at most 72 characters, no `#N`; agents never push to main and never trigger Pages deploys; `memory/state.md` updated; docs updated where the plan requires.
7. **No regressions:** the list of 9 failures did not change; no new failure; no uncommitted file left behind (except those the task owns).
8. **Decisions:** any `Decide` recorded in `state.md` with context, options, and recommendation — the agent NEVER decides alone what belongs to the project owner.

## Verdict

- **APPROVED:** every item passes with evidence → the task may be reported as ready.
- **REJECTED:** list each defect with file:line and fix before reporting. A rejected task is not reported as ready.

## When to run

At the end of EACH task/step, before the completion report. It also applies to work done by the lead agent: run the skill before saying something is ready.
