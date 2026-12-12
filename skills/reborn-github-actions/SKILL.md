# GitHub Actions — Reborn 338

Workflows of this repository (a fork of `pingw33n/OpenRB-338`), in `.github/workflows/`. Everything below was checked against the files on 2026-12-06.

## The 4 workflows

| Workflow | Triggers when | Does |
|---|---|---|
| `ci.yml` | push to `main` and PRs | fmt (nightly), clippy + tests on Linux/Windows/macOS, orb-cli without audio, plugin validators, wasm |
| `pages.yml` | **published** release or manual | Builds the site + web app and deploys to GitHub Pages |
| `release.yml` | `v*` tag, manual, or PR with the `build-release` label | Packages for the 6 targets + draft release |
| `standalone.yml` | every push to `main` (+ manual) | Windows/macOS standalone → rolling release `standalone-latest` |

### `ci.yml` — triggers and jobs

- `push: branches: [main]` + `pull_request`, both with `paths-ignore`: `backlog/**`, `docs/**`, `.claude/**`, `**.md`, `LICENSE`, `assets/readme/**`. A commit that only changes those files runs nothing.
- `permissions: contents: read`. `concurrency: ci-<ref>`, cancels the previous run of the same ref.
- Jobs: `fmt` (rustfmt with pinned nightly `nightly-2026-10-18`, `--check`); `test` (clippy `--workspace --all-targets --locked -- -D warnings` + `cargo test --workspace --locked --no-fail-fast` on `ubuntu-latest`, `windows-latest`, `macos-latest`; Linux installs `libasound2-dev`, Windows x64 installs LLVM via `scripts/install-llvm-windows.sh`, Linux frees disk by deleting dotnet/GHC/Android/CodeQL); `cli` (orb-cli without audio libraries, without `libasound2-dev`); `plugin` (`cargo xtask bundle orb-plugin --release` + `scripts/validate-plugin.sh`, Linux and macOS only — Windows has no validator script); `wasm` (wasm32 build + `scripts/wasm-check.sh`); `experimental` (all build flags on, Ubuntu only).
- Tests that need `ORB_CD_ISO`, `ORB_THIRDPARTY_MODS_DIR`, or `ORB_THIRDPARTY_SONGS_DIR` skip themselves when the variables do not exist — CI has no secret and no Propellerhead file.

### `pages.yml` — triggers and deploy

- `on: release: types: [published]` + `workflow_dispatch` (optional input `tag`: which release to use for the downloads; empty = the most recent published release).
- **Does not trigger on push.** A tag only creates a draft (assets not yet public); the deploy only happens when the release is **published**.
- `build` job (ubuntu-latest, 45 min timeout): picks the tag, builds the web app (with the tag version only when HEAD is the tag commit; otherwise version = build time, UTC — task-333), indexes the `rb-songs`/`rb-mods` collections (with cache; an entry unused for 7 days is discarded by GitHub), builds the site with `python3 tools/build_site.py --tag <TAG> --out _site --release-sizes --check-urls --web dist/web`, checks the size (< 400 MiB; Pages publishes at most 1 GB), and uploads the artifact.
- `deploy` job: `environment: name: github-pages`, `permissions: pages: write, id-token: write`, `actions/deploy-pages`.
- One-time prerequisites (file header): Settings > Pages > Source: **GitHub Actions** (without it the deploy fails with "Pages site not found / not enabled") and the `github-pages` environment must allow the `v*` tag rule (Settings > Environments).
- **`github-pages` environment branch policy (verified via API on 2026-12-06): only `main` deploys** — `deployment_branch_policies` has a single rule, branch `main`.

### `release.yml` — triggers and jobs

- `on: push: tags: ["v*"]` + `workflow_dispatch` (input `pr`: number of a PR to build its head) + `pull_request: types: [labeled]`.
- A PR is only built when it receives the `build-release` label (or via `workflow_dispatch` with `pr`); it is built from the head, never released.
- `permissions: contents: read` on the workflow; only the `release` job has `contents: write`.
- Jobs: `prepare` (one build time + main/non-main flag for all packages, via `scripts/release-env.sh`; **a tag that is not `v<YYYY.MMDD.HHMM>` or with a nonexistent date fails here and nothing is built**); `package` (6 targets on native runners — Linux x64/arm64 `ubuntu-22.04`, Windows x64 `windows-latest` / arm64 `windows-11-arm`, macOS x64 `macos-15-intel` / arm64 `macos-15`; `scripts/package.sh`); `dmg` (`.dmg` per architecture, ad-hoc signing, no Developer ID and no notarization); `installer` (NSIS, `makensis` on Linux, installers **unsigned**); `appimage` (Linux, with a smoke test in an `ubuntu:22.04` container); `release` (the draft).
- Intermediate artifacts `bin-<target>` (1-day retention) feed dmg/installer/appimage.

### `standalone.yml` — triggers and jobs

- `on: push: branches: [main]` + `workflow_dispatch`. `permissions: contents: write`.
- `build` job: 3 targets — `x86_64-pc-windows-msvc` (windows-latest), `aarch64-apple-darwin` and `x86_64-apple-darwin` (macos-latest). Builds the 3 standalone binaries (`orb`, `orb-play`, `OpenRB-338`, no VST3 plugin) in the stable profile and then the app with all flags on (`-p orb-ui --features rack-modular,skin-nova,fx-dedicado,vst-host`) as an `-experimental` package. A single `SOURCE_DATE_EPOCH` so both profiles share the version.
- Windows x64 builds cpal with ASIO (`asio-sys` via bindgen → installs LLVM; SDK vendored in `third_party/asiosdk`); macOS and Windows arm64 do not need that.
- `release` job (always runs, `if: always()`): publishes to the rolling release **`standalone-latest`** — created with `--latest=false` (never takes the "latest" slot, so a future `v*` release can take it), assets replaced with `--clobber`, pruned to one asset per (target, profile); a failed target keeps its previous asset.
- The full release (6 targets, plugin, `.dmg`, NSIS) remains `release.yml` on the `v*` tag.

## Version format

- **Version = UTC build time, format `YYYY.MMDD.HHMM`** (`scripts/version.sh`, `SOURCE_DATE_EPOCH`). E.g. `2026.1028.1930`. The tag is `v` + version (`v2026.1028.1930`). The `Cargo.toml` `version` appears nowhere.
- `scripts/release-env.sh [TAG]`: with TAG, the epoch is the tag time (seconds 0); without TAG, the environment epoch or now. It also prints `ORB_BUILD_BRANCH=main` when HEAD is on `origin/main`, otherwise `other`.

## How to deploy each thing

- **Pages (manual):** `gh workflow run pages.yml --repo <owner>/Open-Reborn-338` (optional `-f tag=<tag>`). It also runs by itself when a release is published. Pages cache ~10 min.
- **Standalone:** automatic — every push to `main` republishes `standalone-latest`. Nothing to do by hand.
- **Full release:** create the tag and push it: `git tag vYYYY.MMDD.HHMM && git push origin vYYYY.MMDD.HHMM` (the tag date/time is the version; it must be a valid date). The workflow creates the release **always as DRAFT** (`gh release create "$TAG" --draft --verify-tag`); re-running replaces the tag's draft; an already-published release is **never touched** (the job fails instead of messing with it). **Publication only by hand, in the GitHub interface. Never publish by script.**
- **Do not trigger `release.yml` before the VST3 suite is ready** (see `memory/vst-plugin-suite-plano.md`, cited in `skills/reborn-deploy/SKILL.md`).

## Windows rustc OOM

- The Windows runner OOMs in rustc compiling `orb-engine` at opt-level 3: `rustc-LLVM ERROR: out of memory`, run `47661856098` (commit `a8bcec6`).
- Attempt 1 — serialize the Windows build (`CARGO_BUILD_JOBS=1` in both build steps): **still OOMed**, run `47663801923`. The log proves the OOM is **inside the single rustc process** (serial `Compiling` lines, `orb-engine` codegen alone for ~3.5 min before dying) — it is not parallel-build pressure.
- Attempt 2 — add `CARGO_PROFILE_RELEASE_CODEGEN_UNITS=256` (smaller LLVM modules; the release default is 16): fix in commit `2039baa`.
- **State on 2026-12-06: both commits are on the `standalone-windows-oom-fix` branch, NOT merged into `main`** (HEAD `4fc1405`; `git merge-base --is-ancestor 2039baa HEAD` = no). The current `main` `standalone.yml` has no OOM mitigation. macOS was never touched (parallel, 16 units).
- Companion VM rule: never two cargo builds in parallel (the VM kills by SIGTERM/OOM under load) — see `skills/reborn-deploy/SKILL.md`.

## Viewing / following

- `gh run list --repo <owner>/Open-Reborn-338 --workflow <file>` and `gh run view <id> --log --repo <owner>/Open-Reborn-338`.
- Source files: `.github/workflows/*.yml`, `scripts/release-env.sh`, `scripts/version.sh`, `scripts/package-standalone.sh`.
