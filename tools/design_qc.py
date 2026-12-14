#!/usr/bin/env python3
"""Reborn 338 design QC gate (item 8): measured contrast, computed minimum
target and screenshots at three sizes, with no display and no hardware.

Usage:
    python3 tools/design_qc.py [--shots DIR] [--root DIR] [--json]

What is measured from the real code (no hand-copied numbers):
  * WCAG 2.2 contrast of the text/background pairs the windows use, read from
    `crates/orb-ui/src/palette.rs` — text requires >= 4.5:1 (AA);
  * the smallest interactive target in `assets/ui/layout.tsv` (modern skin),
    converted to points at the real fit scale (`View::fit_size_margined`,
    app.rs) at the small (minimum window), medium (native) and large (2x)
    sizes;
  * with `--shots DIR`, the `menor.png`, `medio.png` and `maior.png` PNGs in
    that directory: exact expected size and non-blank content (distinct colors).

Hard criterion vs measurement: text contrast and target/screenshot integrity
fail (exit 1). The target size in points is REPORTED against the WCAG goal
of 24 pt (2.5.8) and locked by a floor (ratchet) equal to the smallest target
measured today: the gate is born green without normalizing a defect — if a
target shrinks below the floor, it fails; raising the floor is the fix, never
lowering it. Non-text pairs (outline/selection) are measured and reported as
a warning, without failing.

Capture (needs the binary; Xvfb is enough, no physical GPU in most cases):
    scripts/design-qc-shots.sh [BINARIO] [DIR_SAIDA]
With no binary or no display/Xvfb the capture exits 2 and the gate runs
without screenshots, saying it did not validate them; any other capture
failure exits 1 and fails. With `--json` stdout is only the JSON (verdict on
stderr), for piping straight into `json.tool`.
"""
import argparse
import csv
import json
import os
import re
import struct
import sys
import zlib

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))

# Real text/background pairs of the windows (palette.rs; used in error_box.rs,
# info.rs, drum_editor.rs, editor_frame.rs): (foreground, background, WCAG AA
# minimum for text).
TEXT_PAIRS = [
    ("INK", "BG", 4.5),
    ("INK_DIM", "BG", 4.5),
    ("INK", "SLATE_DARK", 4.5),
    ("INK_DIM", "SLATE_DARK", 4.5),
    ("AMBER", "BG", 4.5),
    ("AMBER", "SLATE_DARK", 4.5),
]
# Non-text (box outline, selection): measured and reported; goal 3:1 (1.4.11).
NONTEXT_PAIRS = [("SLATE_LINE", "BG", 3.0), ("SLATE_LINE", "SLATE_DARK", 3.0)]

# Kinds that only indicate state: they are not touch targets. This is exactly
# the display-only arm of `control` (controller.rs; the same in
# panel_input.rs), which returns false without registering a hit:
# area/steps/display/led/meter/modview/label/kit/lcd — `steps` (48 cells of
# the 808/909/707 steps) is only the step figure; the strip over it receives
# the click. `select`, on the other hand, is geometry in the table but a real
# hit area: it counts per cell (see select_cells).
# `wind`/`chanled`/`sololed`/`stepled` look like indicators but are clickable
# (controller.rs/panel_input.rs handle the click): they count as targets —
# 85 of the 662 on 2026-12-13. The test locks this set against the
# display-only arm of controller.rs and the count per kind, so no
# display-only kind counts as a target again.
INDICATOR_KINDS = {"led", "meter", "label", "display", "lcd", "area", "kit",
                   "steps", "modview"}

# Floor of the smallest interactive target, in panel units (measured on
# 2026-12-13: 7x7 sololed, 24x7 toggles). Ratchet: only goes up. The WCAG
# 24 pt goal is reported per size; today no size reaches it for the smallest
# target — see docs/design-qc.md.
TARGET_FLOOR_UNITS = 7.0
WCAG_TARGET_PT = 24.0


def read(root, rel):
    with open(os.path.join(root, rel), encoding="utf-8") as f:
        return f.read()


def parse_palette(root):
    src = read(root, "crates/orb-ui/src/palette.rs")
    colors = {}
    for name, r, g, b in re.findall(
            r"pub const (\w+): Color32 = Color32::from_rgb\(0x([0-9a-fA-F]+),"
            r" 0x([0-9a-fA-F]+), 0x([0-9a-fA-F]+)\)", src):
        colors[name] = (int(r, 16), int(g, 16), int(b, 16))
    return colors


def parse_const(root, rel, name):
    m = re.search(rf"pub const {name}: f32 = ([\d.]+);", read(root, rel))
    if not m:
        raise ValueError(f"constant {name} not found in {rel}")
    return float(m.group(1))


def luminance(rgb):
    def lin(v):
        v = v / 255.0
        return v / 12.92 if v <= 0.03928 else ((v + 0.055) / 1.055) ** 2.4
    r, g, b = rgb
    return 0.2126 * lin(r) + 0.7152 * lin(g) + 0.0722 * lin(b)


def contrast(a, b):
    la, lb = luminance(a), luminance(b)
    return (max(la, lb) + 0.05) / (min(la, lb) + 0.05)


def geometry_kinds(root):
    src = read(root, "crates/orb-ui/src/skin/table.rs")
    m = re.search(r"GEOMETRY_KINDS: \[&str; \d+\] = \[(.*?)\];", src, re.S)
    if not m:
        raise ValueError("GEOMETRY_KINDS not found in skin/table.rs")
    return set(re.findall(r'"(\w+)"', m.group(1)))


def select_cells(row):
    """The target cells of a `select` row: [(index, x, width)].

    Mirrors `Ctl::segments`/`select_area` (skin/table.rs) and `select_hit`
    (behavior.rs): `cells=x0:w:first,...` defines segments of cells of width
    w starting at index first, `count` is the total number of instruments.
    Only a cell whose start falls inside the row counts — the 808 `upper`
    row covers slots 3..7, not the 12 of count. Exception `open=1` (909):
    cell 0 extends to the left of the row and stays clickable (`open_left`).
    """
    params = dict(kv.split("=", 1) for kv in (row.get("params") or "").split()
                  if "=" in kv)
    segments = []
    for part in params.get("cells", "").split(","):
        fields = part.split(":")
        if len(fields) == 3:
            segments.append((float(fields[0]), float(fields[1]), int(fields[2])))
    count = int(float(params.get("count", "12")))
    row_x, row_w = float(row["x"]), float(row["w"])
    cells = []
    for i in range(count):
        seg = [s for s in segments if s[2] <= i]
        if not seg:
            continue
        x0, w, first = seg[-1]
        x = x0 + (i - first) * w
        if x < row_x + row_w - 0.01 and (x >= row_x - 0.01
                                         or params.get("open") == "1"):
            cells.append((i, x, w))
    return cells


def layout_rows(root):
    path = os.path.join(root, "assets/ui/layout.tsv")
    with open(path, encoding="utf-8", newline="") as f:
        return list(csv.DictReader(f, delimiter="\t"))


def fit_scale(win_w, win_h, menu_h, panel_w, panel_h, margin):
    """The View::fit_size_margined scale (app.rs): proportional margin in a
    small area, whole panel inside the area, same scale on both axes."""
    avail_w, avail_h = win_w, win_h - menu_h
    m = max(0.0, min(margin, avail_w / 8.0, avail_h / 8.0))
    return min((avail_w - 2 * m) / panel_w, (avail_h - 2 * m) / panel_h)


def png_info(path):
    """(width, height, sampled distinct colors) of a PNG, stdlib only."""
    with open(path, "rb") as f:
        data = f.read()
    if data[:8] != b"\x89PNG\r\n\x1a\n":
        raise ValueError(f"{path}: not a PNG")
    pos, idat, w = 8, b"", None
    h = depth = ctype = None
    while pos < len(data):
        (length,) = struct.unpack(">I", data[pos:pos + 4])
        kind = data[pos + 4:pos + 8]
        chunk = data[pos + 8:pos + 8 + length]
        if kind == b"IHDR":
            w, h, depth, ctype = struct.unpack(">IIBB", chunk[:10])
        elif kind == b"IDAT":
            idat += chunk
        pos += 12 + length
    if w is None or depth != 8 or ctype not in (2, 6):
        raise ValueError(f"{path}: unexpected PNG (depth={depth} type={ctype})")
    bpp = 3 if ctype == 2 else 4
    raw = zlib.decompress(idat)
    stride = w * bpp + 1
    if len(raw) < stride * h:
        raise ValueError(f"{path}: truncated PNG")
    colors, prev = set(), bytearray(w * bpp)
    for y in range(h):
        line = bytearray(raw[y * stride + 1:(y + 1) * stride])
        filt = raw[y * stride]
        for i in range(len(line)):
            a = line[i - bpp] if i >= bpp else 0
            b = prev[i]
            c = prev[i - bpp] if i >= bpp else 0
            if filt == 1:
                line[i] = (line[i] + a) & 0xFF
            elif filt == 2:
                line[i] = (line[i] + b) & 0xFF
            elif filt == 3:
                line[i] = (line[i] + (a + b) // 2) & 0xFF
            elif filt == 4:
                p = a + b - c
                pa, pb, pc = abs(p - a), abs(p - b), abs(p - c)
                pred = a if pa <= pb and pa <= pc else b if pb <= pc else c
                line[i] = (line[i] + pred) & 0xFF
        if y % 7 == 0:  # sample: enough to prove it is not a blank screen
            for x in range(0, w, 5):
                colors.add(bytes(line[x * bpp:x * bpp + 3]))
        prev = line
    return w, h, len(colors)


def check(root, shots_dir=None):
    """Run the gate; return (report dict, list of hard failures)."""
    failures, warnings = [], []
    report = {"contraste": [], "tamanhos": [], "screenshots": []}

    colors = parse_palette(root)
    for pairs, hard in ((TEXT_PAIRS, True), (NONTEXT_PAIRS, False)):
        for fg, bg, minimum in pairs:
            if fg not in colors or bg not in colors:
                failures.append(f"color {fg}/{bg} gone from palette.rs")
                continue
            ratio = contrast(colors[fg], colors[bg])
            ok = ratio >= minimum
            report["contraste"].append(
                {"par": f"{fg} on {bg}", "razao": round(ratio, 2),
                 "minimo": minimum, "ok": ok, "texto": hard})
            if not ok:
                msg = (f"contrast {fg} on {bg}: {ratio:.2f}:1 < {minimum}:1")
                (failures if hard else warnings).append(msg)

    panel_w = parse_const(root, "crates/orb-ui/src/layout.rs", "PANEL_W")
    panel_h = parse_const(root, "crates/orb-ui/src/layout.rs", "PANEL_H")
    min_w = parse_const(root, "crates/orb-ui/src/layout.rs", "MIN_WINDOW_W")
    min_h = parse_const(root, "crates/orb-ui/src/layout.rs", "MIN_WINDOW_H")
    menu_h = parse_const(root, "crates/orb-ui/src/menu.rs", "MENU_H")
    margin = parse_const(root, "crates/orb-ui/src/app.rs", "PANEL_MARGIN")

    geo = geometry_kinds(root)
    targets = []

    def add_target(tid, kind, x, y, w, h):
        if w <= 0 or h <= 0:
            failures.append(f"target {tid} with size {w}x{h}")
        if x < 0 or y < 0 or x + w > panel_w + 0.01 or y + h > panel_h + 0.01:
            failures.append(f"target {tid} outside the panel ({x},{y} {w}x{h})")
        targets.append((min(w, h), tid, kind, w, h))

    for row in layout_rows(root):
        if row["kind"] == "select":
            # Instrument-selection hit area: one target per cell, not the
            # whole row (433 wide is not a single target).
            cells = select_cells(row)
            if not cells:
                failures.append(f"select {row['id']} with no cells in layout.tsv")
            for i, x, w in cells:
                add_target(f"{row['id']}[{i}]", "select", x, float(row["y"]),
                           w, float(row["h"]))
            continue
        if row["kind"] in geo or row["kind"] in INDICATOR_KINDS:
            continue
        add_target(row["id"], row["kind"], float(row["x"]), float(row["y"]),
                   float(row["w"]), float(row["h"]))
    if not targets:
        failures.append("no interactive target in layout.tsv")
        return report, failures
    smallest = min(targets)
    por_kind = {}
    for t in targets:
        por_kind[t[2]] = por_kind.get(t[2], 0) + 1
    report["alvos"] = {"interativos": len(targets),
                       "por_kind": dict(sorted(por_kind.items())),
                       "menor": {"id": smallest[1], "kind": smallest[2],
                                 "w": smallest[3], "h": smallest[4]}}
    if smallest[0] < TARGET_FLOOR_UNITS:
        failures.append(
            f"smallest target {smallest[1]} ({smallest[3]}x{smallest[4]}) below "
            f"the floor of {TARGET_FLOOR_UNITS} units — target shrank")

    sizes = [("menor", min_w, min_h),
             ("medio", panel_w, panel_h + menu_h),
             ("maior", panel_w * 2, panel_h * 2 + menu_h)]
    for name, win_w, win_h in sizes:
        scale = fit_scale(win_w, win_h, menu_h, panel_w, panel_h, margin)
        if scale <= 0:
            failures.append(f"size {name}: non-positive fit scale")
        below = sum(1 for t in targets if t[0] * scale < WCAG_TARGET_PT)
        report["tamanhos"].append(
            {"nome": name, "janela": [win_w, win_h], "escala": round(scale, 3),
             "menor_alvo_pt": round(smallest[0] * scale, 1),
             "abaixo_de_24pt": below, "total": len(targets)})

    if shots_dir:
        for name, win_w, win_h in sizes:
            path = os.path.join(shots_dir, f"{name}.png")
            if not os.path.isfile(path):
                failures.append(f"screenshot {name}.png missing in {shots_dir}")
                continue
            try:
                w, h, distinct = png_info(path)
            except (ValueError, zlib.error) as e:
                failures.append(str(e))
                continue
            entry = {"nome": name, "dimensao": [w, h],
                     "esperado": [int(win_w), int(win_h)],
                     "cores_amostradas": distinct}
            report["screenshots"].append(entry)
            if (w, h) != (int(win_w), int(win_h)):
                failures.append(
                    f"screenshot {name}: {w}x{h}, expected {int(win_w)}x{int(win_h)}")
            if distinct < 16:
                failures.append(
                    f"screenshot {name}: only {distinct} colors — blank screen?")
    report["avisos"] = warnings
    return report, failures


def main(argv=None):
    ap = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    ap.add_argument("--root", default=ROOT, help="repo root (fixture in the tests)")
    ap.add_argument("--shots", help="directory with menor.png/medio.png/maior.png")
    ap.add_argument("--json", action="store_true", help="report as JSON")
    args = ap.parse_args(argv)
    # With --json stdout is ONLY the JSON (pipe into json.tool); the human
    # verdict goes to stderr. Without --json, everything on stdout as before.
    status_out = sys.stderr if args.json else sys.stdout
    try:
        report, failures = check(args.root, args.shots)
    except (OSError, ValueError) as e:
        if args.json:
            print(json.dumps({"falhas": [str(e)]}, ensure_ascii=False, indent=1))
        print(f"design-qc: FAILED — {e}", file=status_out)
        return 1
    if args.json:
        print(json.dumps({**report, "falhas": failures}, ensure_ascii=False, indent=1))
    else:
        for c in report["contraste"]:
            tag = "ok  " if c["ok"] else ("FAIL" if c["texto"] else "warning")
            print(f"[{tag}] contrast {c['par']}: {c['razao']}:1 (min {c['minimo']}:1)")
        a = report.get("alvos", {})
        if a:
            m = a["menor"]
            print(f"interactive targets: {a['interativos']}; smallest: {m['id']} "
                  f"({m['kind']}) {m['w']}x{m['h']} units (floor {TARGET_FLOOR_UNITS})")
        for t in report["tamanhos"]:
            print(f"size {t['nome']}: window {t['janela'][0]:.0f}x{t['janela'][1]:.0f} "
                  f"scale {t['escala']} smallest target {t['menor_alvo_pt']} pt; "
                  f"{t['abaixo_de_24pt']}/{t['total']} below the WCAG 24 pt goal")
        for s in report["screenshots"]:
            print(f"screenshot {s['nome']}: {s['dimensao'][0]}x{s['dimensao'][1]} "
                  f"({s['cores_amostradas']} sampled colors)")
        if not args.shots:
            print("screenshots: not validated (no --shots; see scripts/design-qc-shots.sh)")
        for w in report["avisos"]:
            print(f"[warning] {w} (non-text, goal 3:1 — does not fail)")
    if failures:
        for f in failures:
            print(f"design-qc: FAILED — {f}", file=status_out)
        return 1
    print("design-qc: green", file=status_out)
    return 0


if __name__ == "__main__":
    sys.exit(main())
