# Reborn 338 deploy

How to build, package, publish, and deploy Reborn. Repos and scripts are READ-ONLY for this skill — the deploy itself runs through the commands below.

## Environment rules (development VM)

- `export PATH="$HOME/.cargo/bin:$PATH"` — Cargo is not on PATH.
- `CARGO_INCREMENTAL=0` on long builds; **never two cargo builds in parallel** (the VM kills by SIGTERM/OOM under load).
- Toolchain pinned in `rust-toolchain.toml` (Rust 1.99.1); fmt uses the pinned nightly `nightly-2026-10-18` (CI).
- Version = UTC build time, format `YYYY.MMDD.HHMM` (`scripts/version.sh`, `SOURCE_DATE_EPOCH`).

## Scripts (`scripts/`)

| Script | What it does |
|---|---|
| `build.sh TARGET` | Build of one target into `dist/<target>/bin`. |
| `build-all.sh [targets...]` | All 6 targets (aarch64/x86_64 × darwin/windows-msvc/linux-gnu); Linux off Linux requires Docker, Windows off Windows requires `cargo-xwin`; lists the skipped ones. |
| `build-web.sh` | Web page into `dist/web/` (wasm32-unknown-unknown + wasm-bindgen 0.2.129 + wasm-opt binaryen v133). |
| `package.sh TARGET` | Calls `build.sh` and packages `dist/<target>/OpenRB-338-<version>-<target>.tar.gz` (`.zip` on Windows). |
| `package-dmg.sh TARGET` | macOS `.dmg` per architecture (via `hdiutil`). |
| `package-pkg.sh` | macOS `.pkg`. |
| `package-installer.sh` | Windows NSIS installer (`makensis`, `scripts/installer/openrb.nsi`). |
| `package-appimage.sh` / `appimage-pack.sh` | AppImage (appimagetool, base `scripts/docker/linux-build.Dockerfile`). |
| `package-standalone.sh TARGET` | Standalone archive; used by the fork CI. |
| `qc.sh [--ui]` | Gates (see `skills/reborn-qc-gates/SKILL.md`); writes `docs/status.json`. |
| `validate-plugin.sh [bundles]` | Validates the VST3 bundle with pinned pluginval 1.0.4 (SHA-256, strictness 5). |
| `wasm-check.sh` | wasm-vs-native check (task-169, downloads wasmtime v51.0.0). |
| `web-demo.sh` | Web demo build (`orb-worklet` + `orb-web-demo`). |
| `version.sh` | Version = build time (UTC). |
| `changelog.sh` | Changelog from commits by area. |
| `release-assets.sh DIR TAG` | Release assets (tag `vYYYY.MMDD.HHMM`). |
| `macos-app.sh` / `macos-dev-app.sh` | Packages `target/OpenRB-338.app`. |

## VST3 plugin — bundle and validation

- Bundle: `cargo xtask bundle orb-plugin --release` → `target/bundled/OpenRB-338.vst3` (names in `bundler.toml`).
- Stack: nice-plug 0.4.2, `vst3` 0.3.0, editor nice-plug-egui 0.6.0. CLAP was dropped on 2026-11-22 — VST3 only.
- Validation: `scripts/validate-plugin.sh` (default `target/bundled`); on Linux it runs under `xvfb-run`; on Windows, run pluginval by hand. It does not use Steinberg's VST3 validator.
- Docs: `docs/plugin.md` (decisions, parameters, editor, FX, drag-out) and `docs/plugin_usage.md` (use in the DAW).

## GitHub Actions (`.github/workflows/`)

| Workflow | Triggers | Does |
|---|---|---|
| `ci.yml` | push to `main` and PRs (ignores only `backlog/`/`docs/`) | nightly rustfmt, clippy, and tests on Linux/Windows/macOS. |
| `pages.yml` | published release or manual (`workflow_dispatch`) | Builds `site/` with `tools/build_site.py` + web app, deploys to GitHub Pages. |
| `release.yml` | `v*` tag, manual, or PR with the `build-release` label | Packages for the 6 targets on native runners + draft release, installers, `.dmg`, AppImages. |
| `standalone.yml` | every push to `main` (+ manual) | 3 standalone binaries (orb, orb-play, OpenRB-338) for Windows and macOS → rolling release `standalone-latest`. |

## Release model (inherited from upstream)

- Tag `v<YYYY.MMDD.HHMM>`; 6 targets (linux x64/arm64 `.tar.gz`+AppImage, windows x64/arm64 `.zip`, macOS x64/arm64 `.tar.gz`+`.dmg`); packages with `orb`, `orb-play`, `OpenRB-338`, plugin under `plugins/`.
- **Release always DRAFT** (`gh release create --draft --verify-tag`); re-running replaces the tag's draft; an already-published release is never touched; **manual publication**. Nothing signed (macOS ad hoc only).
- **Pages does NOT deploy on push** — manual: `gh workflow run pages.yml --repo <owner>/Open-Reborn-338`. Pages cache ~10 min.
- **The full plugin release waits for the VST3 suite** — do not trigger `release.yml` before it (see `memory/vst-plugin-suite-plano.md`).

## Android (APK)

- Manual build: `android/build-apk.sh` (Gradle daemon broken on the development VM; Android SDK with build-tools 34.0.0, JDK 17).
- Output: `android/app/build/outputs/apk/debug/app-debug.apk`. The APK is a WebView that loads the live web app (`?skin=modern`).
- Publication (when there is one): GitHub release with the 2 APKs (online + offline), no Play Store.

## Deploy order (project rule)

- One item at a time into main → deploy per item → live verification on the site before the next (see `memory/plano-sequencial.md`).
- Agents never trigger a Pages deploy; only the lead agent (or a direct owner order).
