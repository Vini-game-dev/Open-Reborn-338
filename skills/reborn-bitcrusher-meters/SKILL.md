# Bitcrusher + meters — Reborn 338

The Master Rack bitcrusher (F38-BCSH) + the meters with CLIP. Queue item 8 (best-of-three Phase 2, P0-7/P0-8). Branch `bestofthree-p0-bitcrusher-meters`, HEAD `e6ad877`.

## Bitcrusher (F38-BCSH)

- **3 modes** (`crates/orb-engine/src/bitcrush.rs:18-32`, `CrushMode::ALL`): `Bitcrush` (the whole signal: sample-and-hold at RATE, hard staircase of 2^BITS steps — the default), `HighCrush` (only what is above 250 Hz — the bass stays clean and solid), `SineCrush` (rounded staircase, `x - sin(2πx/step)·step/2π` — smoother, fewer harsh harmonics).
- **Controls:** RATE 44.1 kHz → 1 kHz exponential (`rate_hz()`, test `rate_spans_44k1_to_1k_exponentially`); BITS 1–16 (`levels = 2^bits`); MIX 0–1; LEVEL −24..+6 dB (`level_gain()`). HighCrush only above 250 Hz (`HIGH_CRUSH_HZ: f64 = 250.0`, one-pole split; test `high_crush_leaves_the_bass_clean`).
- **Window:** Options > Master (`master_window.rs`): On, 3 mode radios, RATE/BITS/MIX/LEVEL sliders, 8-LED CRUSH display.
- **Behavior:** default **off** (`enabled: false`); with it off, `process()` returns the block untouched, and the frame only calls it with `enabled` (after the master gain). **Old songs byte-identical** (the frame test asserts `plain == off` byte for byte).
- **Persistence:** chunk `BCSH` v1 in `.rbse` (`crates/rbs/src/lib.rs`, `SIZE: 20`); absent → `bcsh: None`; invalid version or mode → kept as `Unknown` (the song opens, the chunk survives the save).

## Meters

- **6 columns × 10 segments, −60..0 dB** (`master_window.rs`, `METER_SEGMENTS = 10`): L, R, 303-1, 303-2, 808, 909. Red top, −6 dB orange. **+ CLIP per column.**
- **Engine** (`crates/orb-engine/src/studio/meter.rs`): release 24 dB/s (`RELEASE` per 64-frame block), hold 1 s (44100 frames), CLIP latch 3 s (3×44100). Display only (`sample`/`finish`) — **never touches the audio**. Frame test `meters_clip_and_release` checks CLIP/hold/latch over time.
- `lit_segments(peak)`: 0 below −60 dB, 10 at 0 dB (formula `ceil((db + 60) / 6)`, clamp 0..10).

## Master dialog meters on the web — the wire lesson (2026-12-06)

- **Symptom:** the Options > Master dialog meters read zero on the web (only on the web — on desktop they worked).
- **Cause:** the worklet format (`crates/orb-player/src/wire.rs`, `write_snapshot`/`read_snapshot`) never carried the three fields item 8 added to `Snapshot`: `crush_peak`, `master_peak`, and `channel_peak`. `read_snapshot` fills the rest with `..Snapshot::default()`, so on the web (remote player) the three are always zero: the Meters section read zeroed `s.master_peak` / `s.channel_peak` (`master_window.rs:105,162-199`) and the CRUSH LED read a zeroed `s.crush_peak` (`master_window.rs:104`). The top MASTER meters worked because they use `master_meters`/`channel_meters` (u8 bytes), which the wire already transmitted.
- **Fix (`wire.rs`, +45):** `write_reading`/`read_reading` (peak/hold/clip) and the three fields in `write_snapshot`/`read_snapshot`, in the same order; the `snapshot_round_trip` test now uses non-default values in the three fields. Merged into main `52ac32d`, **live verification OK** (2026-12-06 17:39: all 6 light per segment, CLIP lights, CRUSH varies with the bitcrusher on).
- **Standing rule:** every new `Snapshot` field must travel on the wire — `read_snapshot` with `..Default::default()` hides the forgotten field (it silently becomes zero). The `snapshot_round_trip` test must use non-default values in ALL fields.
- **Open observation:** in the live verification, L, R, 303-1, 303-2, and 909 stayed pinned at the top of the scale in every frame (only the 808 varied) — it may be the song volume or the meter scale; worth checking the calibration.

## State and gates (verified 2026-12-06)

- Gates on a quiet machine (`CARGO_BUILD_JOBS=1`): fmt/check/wasm lib/clippy clean, art 405 parts × 3 scales 0 problems, orb-ui lib **241/0/1**, `master_window` **4/4**, bitcrush **9/9** + meters **1/1**, `corpus_golden` **4/4**, menu **80/80**, interaction **23/23**, rbsx **2/2**, classic **9/9**, 9 known failures not growing. QC **APPROVED**, reviewer **MERGE, no defect**. Integration into main in progress (item 8).
- **4 defects found by the gates and fixed:** Master slider fmt; blank line in `orb-ui-art/layout.rs:838`; 6 `compose` call sites in `tests/menu.rs` without the 9th `bcsh` arg — the menu target DID NOT EVEN COMPILE (`None` in the 6, the unit off in those tests); excessive-precision f32 literal in `bitcrush.rs:331` + meter test boundary (f32 0.001 is above −60 dB, `lit_segments` returns 1, not 0).
- **Caveats:** `scripts/qc.sh --ui` does not run on the development VM (no ALSA headers); `frame_cost` fails with 1018 shapes — **pre-existing on base `197b566`**, open owner `Decide` (raise the ceiling or reduce shapes); main already has the raised ceilings, the rebase reconciles.

## Where everything is

- Engine: `crates/orb-engine/src/bitcrush.rs`, `crates/orb-engine/src/studio/meter.rs`.
- UI: `crates/orb-ui/src/master_window.rs` (window + CRUSH display + meters).
- Format: `crates/rbs/src/lib.rs` (chunk `BCSH` v1).
- Origin: best-of-three plan (`memory/best-of-three-plano.md`, P0-7/P0-8); queue: `memory/plano-sequencial.md` (item 8).
