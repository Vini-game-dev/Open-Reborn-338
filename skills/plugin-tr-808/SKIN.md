# SKIN.md — Branched TR-808 skin for Reborn

> Specification for `orb-ui-art` to redraw in vector form. An adaptation of
> the modern skin of Roland's TR-808 plugin for Reborn — layout, colors,
> controls and geometry measured in the plugin's Script UI. Roland's PNG
> images are REFERENCE only: never copy them into the repository, never
> redistribute them. Measurements in plugin-space pixels (1600 base); the
> vector redraw must preserve proportions, not copy the bitmaps. Not
> affiliated with or endorsed by Roland. See `skills/plugin-tr-808/SKILL.md`.

## 1. Adaptation principle

The plugin is a dark standalone window (1600×940); Reborn is a light rack
with 115 px-tall rows. The branched skin keeps the **plugin's visual
identity** (dark graphite background, white/orange rotary knobs, colored step
buttons, green/red A–H variations) and **Reborn's geometry** (a 518×115 row
per instrument, stacked rows, wood on the sides). In other words: the
plugin's colors and controls, Reborn's format. Where the two conflict,
Reborn's format wins and the plugin's color wins.

## 2. Palette (measured on the plugin panels)

| Use | Color | Note |
|---|---|---|
| Panel background | `#1D1E1E`–`#232424` (subtle grain) | almost black, not flat black; `#000000` only in the margins |
| Primary text | white `#FFFFFF` | voice labels and values |
| Secondary text | light gray `#B8B8B8` | small captions |
| Large rotary knob | white with orange marker | `knobWhite` / `knobOrange` |
| Medium rotary knob | white | `knobM` |
| Small rotary knob | white | `knobS` |
| 11-step rotary knob | white, 11 positions | `knob11steps` (for selectors) |
| Large editing rotary knob | white, larger | `knobL` |
| Active variation | green | A–H buttons (`buttonGreen*`) |
| Variation to record / current | red | A–H buttons (`buttonRed*`, `buttonRedCur`) |
| Lit step (weak) | soft white | step with a weak beat |
| Lit step (flam) | yellow | step with flam |
| Lit step (duplet sub-step) | light blue | |
| Lit step (triplet sub-step) | green | |
| Lit step (quadruplet sub-step) | dark blue | |
| Lit step (normal) | orange | `buttonStepOrange` / `buttonStepLightorange` |
| Lit step (white) | white | `buttonStepWhite` |
| Start button | red | `buttonStart` |
| Display (LCD) | dark background, light text | `displayNote` |
| Total accent | orange | its own line at the top of the grid |

Per-voice slider LED colors (12 colors, 0–11): the plugin lets each voice
have its own color. In the Reborn skin, use: BD red, SD orange, LT/MT/HT
yellow, RS pink, HC green, CH cyan, OH blue, CY violet, CB white. (The exact
per-voice assignment is configurable in the plugin; the list above is the
proposal for Reborn.)

## 3. Geometry — plugin window (reference)

| Screen | Size (px) |
|---|---|
| Main expanded | 1600 × 940 |
| Main compact | 1600 × 596 |
| Pattern editing | 1600 × 604 (panel) / 1600 × 1170 (window) |
| Memory list (modal) | 1328 × 1060 |
| Scale (auxiliary panel) | 1024 × 1748 |

The compact layout shrinks everything that is not a button/control; the
original shows everything. Zoom by dragging the bottom-right corner — in
Reborn, zoom is the app window's, not a control of its own.

## 4. Geometry — the 808 row in Reborn (where the skin lands)

Reborn's current row (`assets/ui/layout.tsv`): a 518×115 panel at (90,395) in
the 624×740 rack. 13×13 knobs, 22 px pitch between voices, three control
rows:

| Row | y | Controls |
|---|---|---|
| 1 (red) | 404 | each voice's level |
| 2 (white) | 426 | tone / tuning |
| 3 (white) | 449 | decay / snappy |
| switches | 450 | slot selectors (LT/LC, MT/MC, HT/HC, RS/CL, CP/MA) |

Columns (knob-center x, pitch 22): AC 104, BD 126, SD 148, LT 170, MT 192,
HT 214, RS 236, CP 258, CB 280, CY 302, OH 324, CH 346. Flip button at (102,
425.5), 17×14. Mute/solo LEDs 7×7 beside each column (x +14.5, y 403 and
410).

**Proposed adaptation (to draw in vector form):**

1. Keep the 12-column × 3-row grid and the 22 px pitch — it is the Reborn
   rack's identity.
2. Replace the row's light background with the plugin's graphite (`#202121`
   with subtle grain), with voice labels in white.
3. Rotary knobs: redraw in vector form in the plugin's design — white body,
   orange marker, 65 rotation frames (the plugin uses 65-frame strips: large
   8710×134, medium 5980×92, small 3250×50). In vector form, a 270° arc with
   the marker rotating; on-screen size stays 13×13 in the rack row.
4. Level in red (row 1), tone/tuning/decay in white (rows 2–3), as today —
   but in the plugin's design, not Reborn's current design.
5. Slot switches: redraw like the plugin's (11×17, two positions).
6. Mute/solo: 7×7 LEDs, mute red, solo yellow.
7. Total accent: keep the red AC knob in the first column.

## 5. Step grid (editing screen — new in Reborn)

The plugin has its own pattern-editing screen; Reborn today edits steps on
the row buttons. The branched skin specifies the grid as an **expandable
panel** below the row, in the proportions of the plugin's editing panel
(1600×604 → 2.65:1 ratio; in the rack, 518×195):

- 12 lines (total accent on top + 11 voices in BD, SD, LT, MT, HT, RS, HC,
  CH, OH, CY, CB order) × 16 step columns.
- Step button 48×48 in plugin space (22 animation frames); in vector form, a
  square with slightly rounded corners, lit per §2.
- Vertical background stripes every 4 steps (quarter-note interval).
- Left column with the voice name + M (mute) and S (solo) buttons per voice.
- Per-voice variation indicator (A–H) on each voice's line.
- Controls at the top of the grid: scale, last step, weak, flam (+ type),
  sub-step (+ type), per-voice shuffle (vertical slider per voice).
- The currently playing step lights up white.

## 6. Display and meter

- Two-line display (bank on the top line; pattern and kit below), dark
  background, light text — in Reborn it goes on the transport panel or above
  the 808 row, with the same sans-serif typography as the plugin.
- Output level meter: thin horizontal bar (the plugin uses a 249×3 px strip
  as the meter base); in Reborn, a vertical bar in the mixer.

## 7. Transport and variation buttons

- Variation A–H: 48×132 buttons in the plugin (3-state strip: off, green,
  red). In Reborn, a row of 8 small buttons under the grid; the playing one
  blinks; Shift+click selects several.
- Start/stop: large red button (134×192 in the plugin → 17×14 in the rack
  row, or its own button in the transport).
- Edit / List / Write: 48×88 action buttons in the plugin; in Reborn, text
  buttons in the grid header.

## 8. Memory list (banks)

1328×1060 modal window in the plugin: bank name, list of 128 patterns and 128
kits, read/write/rename/new/delete buttons, import/export bank. In Reborn,
adapt as a side panel or its own dialog, with the same dark skin and the same
buttons — without copying the background bitmap.

## 9. What NOT to copy

- No Roland PNG enters the repository — everything is redrawn in vector form
  from this specification's measurements.
- Do not copy the logo or the "TR-808" name as a brand on the Reborn panel;
  the row stays called 808 as today.
- Do not copy the 1600×940 standalone-window layout — Reborn is a rack; the
  skin lands on the 518×115 row and the expandable grid panel.
- Do not copy manual texts; labels follow the names Reborn already uses (BD,
  SD, LT, MT, HT, RS, CP, CB, CY, OH, CH, AC).

## 10. Implementation checklist (for the UI front)

1. [ ] Graphite `#202121` background on the 808 row + white labels.
2. [ ] Vector rotary knobs (white/orange, 270°, 3 sizes).
3. [ ] Redesigned slot switches (11×17).
4. [ ] Per-voice mute/solo LEDs (7×7).
5. [ ] Expandable 12×16 step grid with flam/sub-step/weak colors.
6. [ ] Per-voice variation indicator on the grid.
7. [ ] Bank/pattern/kit display + level meter.
8. [ ] A–H buttons with green/red states.
9. [ ] Memory list (banks) panel in the dark skin.
10. [ ] Visual review against this specification (without comparing against
    Roland's PNGs side by side in the repository — the reference stays
    outside the repository).
