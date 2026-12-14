#!/usr/bin/env sh
# Short fuzz runs of the parser targets (docs/fuzz-audit.md), the same
# runs CI makes on a pull request. The weekly scheduled CI run uses a
# longer budget per target; locally, pass seconds as the first argument.
#
# Usage:
#   scripts/fuzz.sh            every target, 30 seconds each
#   scripts/fuzz.sh 120        every target, 120 seconds each
#   scripts/fuzz.sh 60 rbs_song  one target
#
# Needs cargo-fuzz and the pinned nightly (docs/fuzz-audit.md). A crash
# writes its input under <crate>/artifacts/<target>/ and stops the
# script with a nonzero exit; reproduce it with
#   cargo +nightly-2026-10-18 fuzz run <target> <crate>/artifacts/<target>/<file>
# (with --fuzz-dir fuzz, or --fuzz-dir fuzz-state for plugin_state).
set -e
cd "$(dirname "$0")/.."

SECONDS_EACH=${1:-30}
ONLY=${2:-}
TARGETS="rbs_song song_json rbm_mod controller_map midi_message samples_aiff_pe plugin_state"

for target in $TARGETS; do
    if [ -n "$ONLY" ] && [ "$ONLY" != "$target" ]; then
        continue
    fi
    # plugin_state links orb-plugin (the editor graph), so it lives in
    # its own crate; the other targets stay in the small fuzz/ crate.
    crate=fuzz
    if [ "$target" = plugin_state ]; then
        crate=fuzz-state
    fi
    printf 'fuzz %-18s %ss\n' "$target" "$SECONDS_EACH"
    # -max_len bounds one input (the parsers read files, not streams);
    # -timeout catches a hang as a crash instead of stalling the run.
    cargo +nightly-2026-10-18 fuzz run --fuzz-dir "$crate" "$target" -- \
        -max_total_time="$SECONDS_EACH" -max_len=1048576 -timeout=10 \
        -artifact_prefix="$crate/artifacts/$target/"
done
printf 'fuzz: all targets clean\n'
