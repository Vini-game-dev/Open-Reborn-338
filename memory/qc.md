# qc — the gates (low-token)

The point: verify a change with the fewest commands that still prove it, and
the commit gate is the same set CI runs. `scripts/qc.sh` mirrors
`.github/workflows/ci.yml` with the same commands and writes
`docs/status.json` for the dashboard. There is no known-red baseline: a red
gate is a defect to fix, never a list to compare against (the two stale
player tests and the three environment-stale ones that used to be the
baseline were fixed 2026-12-13, item 10). Commit only after the gates pass;
push right away (golden rule 1).

## How to run

```sh
export PATH="$HOME/.cargo/bin:$PATH"
scripts/qc.sh           # the commit gate: CI's Linux core (below)
scripts/qc.sh --full    # plus every other Linux job of ci.yml
scripts/qc.sh --quick   # iteration only; NOT the commit gate
scripts/qc.sh --ui      # legacy alias of the default run
```

Needs: the pinned nightly for fmt (`rustup toolchain install
nightly-2026-10-18 --profile minimal --component rustfmt`) and the ALSA/X11
headers CI installs (`libasound2-dev libxcb1-dev libxrandr-dev libxi-dev
libxcursor-dev libxinerama-dev`). One Cargo at a time on this VM.

## Standard gates (in order, stop at the first red)

The default run, identical commands to ci.yml:

| gate | command | ci.yml job |
| --- | --- | --- |
| design | `python3 tools/design_qc.py` (docs/design-qc.md) | design-qc |
| fmt | `cargo +nightly-2026-10-18 fmt --all --check` | fmt |
| clippy | `cargo clippy --workspace --exclude orb-plugin-single --all-targets --locked -- -D warnings` | test |
| test | `cargo test --workspace --exclude orb-plugin-single --locked --no-fail-fast` | test |
| clippy_wasm | `cargo clippy --locked --target wasm32-unknown-unknown -p orb-web --all-targets -- -D warnings` | wasm |

`--full` adds, also identical to ci.yml: experimental-flags clippy+test
(`-p orb-ui --features rack-modular,skin-nova,fx-dedicado,vst-host`), the
four singles (`-p orb-plugin-single --features 303|808|909|sampler`, clippy
and test each), orb-cli without audio libraries (tree has no cpal, release
build, tests, render), the wasm builds and `scripts/wasm-check.sh`, and the
plugin bundle + `scripts/validate-plugin.sh` (the official gate: Steinberg
validator built from the pinned SDK + pluginval strictness 5; needs xvfb,
git, cmake and a C++ compiler, downloads cached in `target/validators/`).
The release level (`--strictness 10 --extensive`) runs in `release.yml`,
not in qc.sh. What qc.sh cannot mirror: the
Windows/macOS legs of the test job — those stay CI-only.

`--quick` is the old iteration set (fmt, clippy_wasm, `cargo test --locked
-p orb-engine`); a green --quick proves nothing about CI.

Targeted first when iterating: `cargo test -p orb-ui --test classic -- the_failing_one` runs
one test in seconds; the full qc.sh run is the commit gate. After any
`orb-ui-art` edit also run `cargo run -p orb-ui-art -- check`, then `-- gen`.

## Sandbox recipes

- Disk: keep `CARGO_INCREMENTAL=0` (qc.sh and CI both set it); when the cap
  nears, delete `target/debug/incremental` first.
- Formatting is the pinned nightly (`wrap_comments`, 100 columns); plain
  stable `cargo fmt` does not enforce it and is not the gate.
- Web build: `scripts/build-web.sh` (wasm32); orb-player's `web` feature only on wasm32.
- The audio tests accept a resampling ALSA default (plug/dummy) opening an
  unlisted rate: that is the device honoring the request, not a fallback.

## CI on GitHub

`ci.yml` (fmt, clippy+tests on three OSes, experimental flags, singles,
orb-cli without audio libraries, wasm renders, plugin validators),
`fuzz-audit.yml` (cargo-audit + cargo-deny, and the parser fuzz targets
of `fuzz/`: 30 s each on PR/push, 10 min weekly; docs/fuzz-audit.md) and
`standalone.yml` (release assets). `--full` mirrors the audit and a
30-second fuzz pass too (needs cargo-audit, cargo-deny, cargo-fuzz). After a push, check the run (API or the
web) before calling work done; a red CI is a bug to fix before anything
else. When a gate changes, change ci.yml and scripts/qc.sh together.
