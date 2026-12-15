# AGENTS.md: the Open Reborn 338 repository

Open Reborn 338 (CLI `orb`, crates `orb-*`, environment variables `ORB_*`) is the open
continuation of [OpenRB-338](https://github.com/pingw33n/OpenRB-338) by pingw33n: a Rust
reimplementation of Propellerhead ReBirth RB-338 2.01 plus RBR 707/sampler, three skins,
Live PA, a VST3 suite and live playing. Read the [engineering manual](docs/engineering-manual.md)
first, then the [skill master](skills/skill-master-reborn/SKILL.md); the engineering skill
branches into the manual's chapters.

## Standing rules

- The rendered audio matches the original's "Export Loop as Audio File" byte for byte with
  new features inactive. Engine code computes in f64, rounds to f32 exactly where the
  original stores a float, uses no FMA, and keeps the original's operand order.
- An engine change is checked against the golden corpus
  (`cargo test -p orb-engine --test corpus_golden`).
- Saved `.rbs` files open in stock ReBirth with defaults and no error.
- Never commit an IDA database, the original exe/dll, secrets, personal paths/IDs or a
  personal controller configuration. No test may need the original's exe or dll: fixtures
  come from the CD image (`ORB_CD_ISO`) and skip with a message when unset.
- Facts about the original carry addresses, checked against the disassembly, and go into
  their home document in `docs/` in the same commit.
- No DJ mode or anything resembling it. Live features land in every app where they fit
  (plugin, standalone, Live PA) through shared code, tested on Linux; what cannot be
  tested there is declared untested.
- Plugin parameter IDs are append-only; old plugin state loads exactly as saved. Every
  wrapper declares its buses and calls the shared paths; silent suppression needs visible
  state.
- Everything learned becomes a branched, sanitized skill in `skills/`; credits name where
  functions/references came from.
- Spell "color" the American way. Rust lines ≤100 columns (nightly rustfmt). UI/docs text
  in this repository is English.
- **Operation manual is part of every deploy (Elton, 2026-12-14):** any deploy that adds
  or changes a user-facing function updates the complete operation manual
  (`docs/project-manual.md` — standalone, Live PA, plugins and web) in the same phase,
  before the deploy is reported done. The Portuguese development repository carries the
  same manual in Portuguese; both stay complete and in step.

## Process

- One commit per task/branch; review fixes amend it. Subject `<area>: <what>` ≤72 chars
  (engine, player, cli, ui, tools, tests, docs; comma-separated, no spaces). No `#<number>`
  unless it names a GitHub issue/PR.
- Independent read-only reviewer before merge (never self-review), then QC, merge, deploy,
  live verification — one integration at a time.
- Unresolved scope is a `Decide:` proposal, not a silent choice.

## Build and test

Toolchain pinned in `rust-toolchain.toml`; formatting needs nightly rustfmt
(`cargo +nightly-2026-10-18 fmt --all --check`).

- Build: `cargo build --release`
- Test: `cargo test` (optimized test profile; corpus runs full workloads)
- Lint: `cargo clippy --all-targets -- -D warnings` (scoped where known noise exists)
- Gates: `scripts/qc.sh`
- Packages: `scripts/package.sh TARGET`, `scripts/package-dmg.sh`; releases are built by
  `release.yml` from a `v*` tag as a draft — publishing is a human decision.
- Pages: `pages.yml` from `main`; download links come from the release tag and are
  HEAD-checked at build time.
- Details: [docs/building.md](docs/building.md).
