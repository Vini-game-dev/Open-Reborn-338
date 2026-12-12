# Reborn 338 QC and gates

How to verify that a piece of work is ready to integrate. Run at the end of EACH task, before the completion report (see also the `skills/qc-reborn-338/SKILL.md` skill, which certifies against roadmap + plan).

## The gate script

- `scripts/qc.sh [--ui]` — runs the gates and writes `docs/status.json` (see `docs/dashboard.html`).
- What it runs: `cargo fmt --all --check`, `cargo clippy --target wasm32-unknown-unknown -p orb-web --all-targets -- -D warnings`, `cargo test -p orb-engine` (+ `cargo test -p orb-ui` with `--ui`).
- **`scripts/qc.sh --ui` does NOT run on the development VM** (no ALSA headers). The `orb-ui` gates need a quiet machine or re-running target by target.

## Gate commands (one at a time, quiet machine)

```sh
export PATH="$HOME/.cargo/bin:$PATH"
export CARGO_INCREMENTAL=0
cargo +nightly-2026-10-18 fmt --all --check   # CI-pinned nightly; stable does not enforce 100 columns
cargo clippy --all-targets -- -D warnings
cargo check -p orb-ui
cargo test -p orb-engine --test corpus_golden  # must stay 4/4
cargo test -p rbs
CARGO_BUILD_JOBS=1 cargo test -p orb-ui --lib <target>  # the UI lib suite is the one that suffers SIGTERM most
```

## Known failures (baseline — the list must NOT grow)

- **9 pre-existing failures on main:** 1 `part_textures` + 2 `skin` + 6 `wired` (in `cargo test -p orb-ui`).
- **`frame_cost`** became the 10th after the 303 clone (panel with 805–846 shapes vs a 680/650 ceiling from 2026-10-30). Pending owner Decide: raise the ceiling or reduce shapes.
- Rule: the work must NOT increase this list. Compare before/after with `--no-fail-fast`.

## The VM wall (known limit, not a code defect)

- Full `orb-ui` test builds are killed by SIGTERM/SIGKILL under load (1.5 shared CPUs, ~6 GB RAM). Mitigation: quiet machine, `CARGO_BUILD_JOBS=1`, one target at a time, resume from the warm cache.
- **Never two cargo builds in parallel.** `scripts/qc.sh --ui` does not run there (no ALSA).

## Reviewer rule (non-negotiable)

- The supervisor NEVER self-reviews. Before offering a merge, an **independent reviewer (read-only)** re-checks the branch against the **project owner's ORIGINAL order (their words)**, WITH EVIDENCE, and returns a merge/send-back verdict with the defects (file:line).
- An agent never decides what the task does not settle — it becomes a proposed decision (`Decide`), not the agent's choice.
- Nothing enters integration without reviewer MERGE + QC APPROVED.
- **QC validates with the development skill (2026-12-06):** QC uses `skills/skill-master-desenvolvimento/SKILL.md` as a reference, in addition to `skills/qc-reborn-338/SKILL.md` (build, tests, gates). The verdict must CITE the development skill — it is not enough for the substance of the gates to match its list. Reviewer observation (2026-12-06, focus fix): QC cited only `qc-reborn-338`, with no mention of the development skill — the substance was right, but the citation was missing; noted in `state.md` as a process observation, not a defect.

## Commit and merge rules

- One commit per task; subject `<area>: <what>`, ≤72 characters; areas `engine,player,cli,ui,tools,tests,docs,backlog`; no `#N`; body Change / Result / Testing / `Task: task-NNN` / attribution.
- Agents never push to main and never trigger Pages deploys. Commit + push on the branch after each step, so progress is not lost if the machine resets.
- Integration: one item at a time into main → deploy per item → live verification on the site before the next (see `memory/plano-sequencial.md`).

## Compatibility (part of QC)

- Old songs byte-identical (`corpus_golden` green).
- `.rbs` opens in stock ReBirth, with no error. `.rbse` is the `CAT RBSE` container (the same chunks as RB40, a different catalog — Reborn accepts it, upstream rejects it; format blocking, not DRM). A save never converts RBSE back to RB40; Save As to `.rbs` is the way back. An "Export standard `.rbs`" action exists (RB40, without the fork chunks).
- Skins: only the modern one changes (classic frozen at `15b3197`); no stretched SVG.
