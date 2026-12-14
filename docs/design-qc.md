# Design QC gate

Measures, from the real code, three things that used to be eyeballed only:
contrast, target size and screenshots at three sizes. Runs on Linux and in
CI without a display or hardware; screenshot capture is the only part that
uses the binary (Xvfb is enough). With no binary or no display/Xvfb, capture
exits 2 and the gate runs without screenshots, saying it did not validate
them; any other capture failure (crash, PNG not written) exits 1 and fails —
never masked as "unavailable".

## How to run

```sh
python3 tools/design_qc.py                 # contrast + targets (stdlib only)
python3 -m unittest tools/design_qc_test.py  # green in the repo, red on a bad fixture
cargo build -p orb-ui --bin OpenRB-338     # for the screenshots
scripts/design-qc-shots.sh                 # captures small/medium/large in /tmp/design-qc-shots
python3 tools/design_qc.py --shots /tmp/design-qc-shots
python3 tools/design_qc.py --json          # machine report: stdout is JSON only
python3 tools/design_qc.py --json | python3 -m json.tool  # verdict goes to stderr
```

The gate also runs inside `scripts/qc.sh` (gate `design`) and in the CI
`design-qc` job (`.github/workflows/ci.yml`), where screenshots are captured
under Xvfb; there the no-screenshots fallback applies only to capture exit 2
(no binary/display) — any other exit fails the job.

## What is measured

- **WCAG 2.2 contrast** of the text/background pairs the windows use, read
  from `crates/orb-ui/src/palette.rs` (`INK`, `INK_DIM` and `AMBER` over `BG`
  and `SLATE_DARK`). Text fails below 4.5:1 (AA, criterion 1.4.3). Non-text
  pairs (`SLATE_LINE` over `BG`/`SLATE_DARK`, outline and selection) are
  measured against the 3:1 goal (1.4.11) and reported as warnings.
- **Computed minimum target**: the interactive controls in
  `assets/ui/layout.tsv` (modern skin; geometry and the display-only kinds
  of the `control` arm in `controller.rs` are out — `area`, `steps` (the 48
  808/909/707 step figures), `display`, `led`, `meter`, `modview`, `label`,
  `kit` and `lcd` return `false` without registering a hit; `select`, which
  is geometry in the table but an instrument-selection hit area, counts
  **per cell**: 41 cells on 2026-12-13 — 808 legend 12 + upper 5, 909 legend
  12 + names 12. `wind`, `chanled`, `sololed` and `stepled` look like
  indicators but are clickable in `controller.rs`/`panel_input.rs` and
  count: 4 + 5 + 44 + 32 = 85 targets. Total: **662 targets** on
  2026-12-13, with the per-kind count in the report), converted to points by
  the real fit scale (`View::fit_size_margined`) at the **small** (minimum
  window 536×485), **medium** (native 624×762 with the menu bar) and
  **large** (1248×1502) sizes. The report gives the smallest target and how
  many fall below the WCAG 24 pt goal (2.5.8) at each size: on 2026-12-13,
  **662/662** at small, **645/662** at medium and **364/662** at large.
- **Screenshots** (`--shots DIR`): `menor.png`, `medio.png` and `maior.png`
  with the exact window size and non-blank content (distinct colors sampled
  from the PNG, decoded with the stdlib only).

## Criterion: green without normalizing defects

The gate is born green on the current code with no red baseline: nothing is
marked a "known failure". What fails today is regression — text contrast
below 4.5:1, a target outside the panel or with non-positive size, a missing,
wrong-size or blank screenshot, and the smallest target shrinking below the
floor (`TARGET_FLOOR_UNITS` in `tools/design_qc.py`, the smallest target
measured on 2026-12-13: 7 units — `sololed` at 7×7 and 24×7 toggles). The
floor is a ratchet: it only rises, as targets grow; lowering it to fit a
smaller target is forbidden — that would normalize the defect.

What still does **not** meet the goal stays measured and visible in the
report, not hidden: on 2026-12-13 the smallest target is 4.2 pt at the small
size, 6.8 pt at medium and 13.8 pt at large (goal: 24 pt; below it: 662/662,
645/662 and 364/662 targets), and `SLATE_LINE` measures 2.69:1 over `BG` and
2.06:1 over `SLATE_DARK` (non-text goal: 3:1). Closing those gaps is separate
design work; when it closes, the floor rises and the warnings disappear on
their own.
