#!/usr/bin/env sh
# The QC gates (memory/qc.md), aligned with .github/workflows/ci.yml: the
# default run is the CI's Linux-relevant core with the same commands, so a
# green qc.sh means the same gates CI runs (fmt, workspace clippy and tests,
# wasm clippy) pass here. There is no known-red baseline: a red gate is a
# defect to fix, not a list to compare against.
#
# Usage:
#   scripts/qc.sh           the CI core gates (the commit gate)
#   scripts/qc.sh --full    plus the rest of CI's Linux jobs: experimental
#                           flags, the four singles, orb-cli without audio
#                           libraries, the wasm builds and renders, and the
#                           plugin bundle + validators
#   scripts/qc.sh --quick   iteration only (fmt, wasm clippy, engine tests);
#                           NOT the commit gate and not CI-aligned
#   scripts/qc.sh --ui      legacy alias of the default run (the workspace
#                           test gate already includes orb-ui)
#
# Writes docs/status.json for the dashboard and prints one line per gate,
# stopping at the first red (the status file is written either way).
# Needs: the pinned nightly for fmt (rustup toolchain install
# nightly-2026-10-18 --profile minimal --component rustfmt) and, for the
# native test gate, the ALSA and X11 headers CI installs (libasound2-dev
# libxcb1-dev libxrandr-dev libxi-dev libxcursor-dev libxinerama-dev).
set -e
cd "$(dirname "$0")/.."

# the same environment CI sets
export CARGO_INCREMENTAL=0

ems() { printf '{"gate":"%s","ok":%s,"at":"%s"}' "$1" "$2" "$(date -u +%FT%TZ)"; }
OUT="["
N=0

write_status() {
    printf '%s]\n' "$OUT" > docs/status.json
    printf 'wrote docs/status.json (%d gates)\n' "$N"
}

gate() {
    name=$1; shift
    printf 'gate %-22s ' "$name"
    if "$@" >/tmp/qc_$name.log 2>&1; then
        printf 'ok\n'
        o=true
    else
        printf 'RED (tail: /tmp/qc_%s.log)\n' "$name"
        tail -5 "/tmp/qc_$name.log"
        o=false
    fi
    [ "$N" -gt 0 ] && OUT="$OUT,"
    OUT="$OUT$(ems "$name" "$o")"
    N=$((N + 1))
    if [ "$o" != true ]; then
        write_status
        exit 1
    fi
}

# --- the CI core (ci.yml jobs: fmt, test, wasm clippy), same commands ---
# design: contraste medido, alvo mínimo calculado e (com --shots) screenshots
# em três tamanhos; só stdlib, sem display (docs/design-qc.md)
gate design python3 tools/design_qc.py

# rustfmt.toml uses unstable options, so formatting is checked with the
# pinned nightly, exactly as CI's fmt job does
gate fmt cargo +nightly-2026-10-18 fmt --all --check

case "${1:-}" in
    --quick)
        gate clippy_wasm cargo clippy --locked --target wasm32-unknown-unknown -p orb-web --all-targets -- -D warnings
        gate engine cargo test --locked -p orb-engine
        ;;
    "" | --ui | --full)
        # the workspace build excludes orb-plugin-single (both would define
        # GetPluginFactory); the singles get their own gates under --full
        gate clippy cargo clippy --workspace --exclude orb-plugin-single --all-targets --locked -- -D warnings
        gate test cargo test --workspace --exclude orb-plugin-single --locked --no-fail-fast
        gate clippy_wasm cargo clippy --locked --target wasm32-unknown-unknown -p orb-web --all-targets -- -D warnings
        ;;
    *)
        printf 'usage: scripts/qc.sh [--full|--quick|--ui]\n' >&2
        exit 2
        ;;
esac

if [ "${1:-}" = "--full" ]; then
    # ci.yml job: experimental flags (ubuntu)
    gate exp_clippy cargo clippy --locked -p orb-ui --all-targets --features rack-modular,skin-nova,fx-dedicado,vst-host -- -D warnings
    gate exp_test cargo test --locked --no-fail-fast -p orb-ui --features rack-modular,skin-nova,fx-dedicado,vst-host

    # ci.yml job: single (one build per feature)
    for f in 303 808 909 sampler; do
        gate single_${f}_clippy cargo clippy --locked -p orb-plugin-single --all-targets --features $f -- -D warnings
        gate single_${f}_test cargo test --locked --no-fail-fast -p orb-plugin-single --features $f
    done

    # ci.yml job: orb without audio libraries (orb-cli alone, no cpal)
    cli_no_cpal() {
        cargo tree -p orb-cli --locked --prefix none > /tmp/qc_cli_tree.txt &&
            ! grep -q '^cpal ' /tmp/qc_cli_tree.txt
    }
    gate cli_no_cpal cli_no_cpal
    gate cli_build cargo build --locked --release -p orb-cli
    gate cli_test cargo test --locked --no-fail-fast -p orb-cli
    cli_render() {
        target/release/orb render tests/songs/diag/songs/303_saw_lowcut.rbs -o /tmp/qc_cli_out.flac &&
            test -s /tmp/qc_cli_out.flac
    }
    gate cli_render cli_render

    # ci.yml job: wasm32 build and wasm-vs-native renders
    wasm_builds() {
        cargo build --locked --target wasm32-unknown-unknown -p orb-engine -p rbs -p rbm &&
            cargo build --locked --target wasm32-unknown-unknown -p orb-player -p orb-worklet &&
            cargo build --locked --target wasm32-unknown-unknown -p orb-web-demo &&
            cargo build --locked --target wasm32-unknown-unknown -p orb-web
    }
    gate wasm_builds wasm_builds
    gate wasm_check scripts/wasm-check.sh

    # ci.yml job: plugin validators (Steinberg validator + pluginval 5;
    # needs xvfb, git, cmake; downloads cached in target/validators)
    gate plugin_bundle scripts/bundle-plugin-suite.sh --release --features orb-ui/app
    gate plugin_validate scripts/validate-plugin.sh

    # fuzz-audit.yml jobs: the dependency audit and a short fuzz pass
    # (docs/fuzz-audit.md; needs cargo-audit, cargo-deny, cargo-fuzz and
    # the pinned nightly, versions pinned in the workflow)
    gate audit cargo audit -D yanked
    gate audit_fuzz cargo audit -D yanked --file fuzz/Cargo.lock
    gate audit_fuzz_state cargo audit -D yanked --file fuzz-state/Cargo.lock
    gate deny cargo deny check -W unmaintained -W unsound -D yanked
    gate deny_fuzz cargo deny --manifest-path fuzz/Cargo.toml --config deny.toml check -W unmaintained -W unsound -D yanked
    gate deny_fuzz_state cargo deny --manifest-path fuzz-state/Cargo.toml --config deny.toml check -W unmaintained -W unsound -D yanked
    gate fuzz scripts/fuzz.sh 30
fi

write_status
