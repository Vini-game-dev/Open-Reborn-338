# Fuzzing the parsers and auditing the dependencies

Every byte the program reads from outside — a song file, a mod, a
controller map downloaded from GitHub, raw MIDI from a device, a sample
file, the plugin state a host hands back — goes through a parser. This
page is the standing check on those parsers and on the dependency
graph: fuzz targets with committed seed corpora, a dependency audit
with a written failure policy, and the CI jobs that run both. The
workflow is `.github/workflows/fuzz-audit.yml`; `scripts/qc.sh --full`
mirrors its Linux gates locally.

## The fuzz targets

The crate is `fuzz/` (its own workspace, never a member of the root
one, so the normal build never links libFuzzer); the plugin-state
target lives in `fuzz-state/`, because orb-plugin pulls the whole
editor graph (egui/wgpu) and the other targets should not pay that
build in every CI job. One target per parser of untrusted bytes:

| target | parser | invariant beyond "does not crash" |
| --- | --- | --- |
| `rbs_song` | `rbs::Song::parse` (`.rbs`/`.rbse`), `rbs::rb1x::Song1x::parse` | a parsed song loads in the engine, writes back, reparses, and the second write is byte-identical; the other container parses too |
| `song_json` | `rbs::json::song_from_json`, `read_clipboard`, `parse_strict` | a read song writes a document that reads again |
| `rbm_mod` | `rbm::Rbm::parse`, chunk payloads, `pack::unpack`, `Manifest::from_toml` | a read manifest writes TOML that reads again; mod samples parse as AIFF |
| `controller_map` | `ControllerMap::from_json` + `validate`, `Index::from_json` | a valid map is fed MIDI messages derived from the input |
| `midi_message` | `MidiMessage::parse` | — |
| `samples_aiff_pe` | `Sample::from_aiff`, `SampleSet::from_dll` (PE resources) | — |
| `plugin_state` | `orb_plugin::instance::Doc::from_json` | a read state writes back to a state that reads again |

Seeds live in `fuzz/corpus/<target>/` (the state seed in
`fuzz-state/corpus/plugin_state/`): the smallest valid input of
each format (the default song in both containers, a packed seed mod,
the smallest real controller map, a minimal state document), so a
run starts
inside the format. Regenerate them only when a format changes:

```sh
cargo run --manifest-path fuzz/Cargo.toml --example gen_seeds
cargo run --manifest-path fuzz-state/Cargo.toml --example gen_seed
```

A crash found by fuzzing is fixed in the parser, and the minimized
input is committed as a corpus seed (and a regression test when the
bug deserves one). Raw artifacts under `fuzz/artifacts/` are never
committed.

## Running locally

Needs cargo-fuzz and the pinned nightly (the same nightly CI pins for
rustfmt):

```sh
cargo install --locked cargo-fuzz@0.13.2
rustup toolchain install nightly-2026-10-18 --profile minimal
scripts/fuzz.sh            # every target, 30 seconds each
scripts/fuzz.sh 120        # every target, 120 seconds each
scripts/fuzz.sh 60 rbs_song  # one target
```

One input is bounded to 1 MiB and one execution to 10 seconds, so a
run cannot stall: a hang is reported as a crash with its input saved
under `fuzz/artifacts/<target>/` (or `fuzz-state/artifacts/`).
Reproduce and minimize with the usual cargo-fuzz commands, from
inside the target's crate folder:

```sh
cd fuzz
cargo +nightly-2026-10-18 fuzz run rbs_song artifacts/rbs_song/<file>
cargo +nightly-2026-10-18 fuzz tmin rbs_song artifacts/rbs_song/<file>
```

## The dependency audit

Two tools, one policy (`deny.toml` is the written form):

```sh
cargo install --locked cargo-audit@0.23.0
cargo install --locked cargo-deny@0.22.3
cargo audit -D yanked
cargo audit -D yanked --file fuzz/Cargo.lock
cargo audit -D yanked --file fuzz-state/Cargo.lock
cargo deny check -W unmaintained -W unsound -D yanked
cargo deny --manifest-path fuzz/Cargo.toml --config deny.toml check -W unmaintained -W unsound -D yanked
cargo deny --manifest-path fuzz-state/Cargo.toml --config deny.toml check -W unmaintained -W unsound -D yanked
```

The failure policy:

- **Fails the job:** a known vulnerability, a yanked crate version, a
  license not on the allowlist in `deny.toml`, an unlicensed crate, a
  wildcard version requirement, and any source that is not crates.io
  or the one git fork the workspace patches in (`egui-baseview`).
- **Warns, read at the weekly run:** unmaintained/unsound/notice
  advisories, copyleft licenses, duplicate versions of one crate, and
  allowlisted licenses nothing uses any more. A warning that stays is
  either fixed or recorded in `deny.toml` with the reason and a
  review date; there is no silent allowlist.
- The graphs audited are all three committed lockfiles: the shipped
  workspace and the `fuzz/` and `fuzz-state/` workspaces (their own
  lockfiles, so a fuzz-only dependency is audited too), each on every
  shipped platform (Linux, Windows, macOS, wasm32) with all features
  on, so a platform-only dependency is audited too. `-D yanked` on
  both tools is what makes a yanked version fail rather than warn.

Tool versions are pinned in the workflow; bump the pins here and there
together.

## CI

`.github/workflows/fuzz-audit.yml` runs apart from `ci.yml` so the
schedule never triggers the full test matrix:

- **Pull request and push to main:** the audit job, plus every fuzz
  target for 30 seconds. The fuzz job is its own job with a timeout,
  so it reports a crash without stalling the other gates.
- **Weekly schedule (and by hand):** the audit job again — a new
  advisory against an unchanged lockfile is caught here — plus every
  fuzz target for 10 minutes, with the corpus cached between runs so
  coverage accumulates.
- A crash uploads its input as a workflow artifact.

`scripts/qc.sh --full` mirrors the audit and a 30-second fuzz pass
locally; the default `qc.sh` commit gate is unchanged.
