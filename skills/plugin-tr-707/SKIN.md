# SKIN — TR-707 branched for Reborn 338

> Adaptation specification for the TR-707 plugin's modern skin for Reborn.
> Roland's PNG images are REFERENCE only — never copy them into the
> repository. `orb-ui-art` redraws everything in vector form from this
> specification. Measurements in original-layout pixels (1600 px wide base);
> Reborn scales proportionally. Not affiliated with or endorsed by Roland.
> See `skills/plugin-tr-707/SKILL.md`.

## 1. Branching principle

- Keep the 707's identity: a light, warm, eighties panel — the opposite of
  Reborn's dark industrial 303/808/909 look. The 707 enters as the rack's
  "light" machine.
- Keep the original's geometry and hierarchy; change the rendering (bitmap →
  vector) and adapt to Reborn's skin system (one panel per machine, without
  the plugin's 4 layout variants).
- Do not copy: any image, any brand text, any proprietary font. Uppercase
  labels, condensed sans-serif font, as in the original.

## 2. Palette (sampled from the original panels)

| Use | Color | Note |
|---|---|---|
| Main panel background | `#D8D9D3` | light warm gray |
| Secondary background / soft shadows | `#D2D3CC` | |
| Light background / highlights | `#DFE0DB` / `#E3E4DF` | |
| Primary text | `#1A1A1A` (almost black) | labels in very dark gray in the original |
| Editing window background | `#9CA99E` | sage green |
| Editing window background (variant) | `#9DAA9E` / `#8B978C` | |
| Lit step button | white | lights white when playing |
| Weak step button (weak) | weak white / light gray | lights weakly |
| Alternate-sound indication | red (diagonal half of the step) | |
| Flam indication | yellow | FLAM button lit yellow |
| Duplet sub-step | light blue | |
| Triplet sub-step | green | |
| Quadruplet sub-step | dark blue | |
| Last step / divergent instrument | red outline | |
| Active LAST STEP button | purple (blinks) | |
| Active ALT button | red (diagonal half) | |
| LCD / display | dark background with light dots | dot-matrix style |
| Level meter | green → yellow → red | vertical bar |

Per-instrument slider colors (12 shades, 0–11; default per instrument):

| Instrument | Color (index) | Suggested shade |
|---|---|---|
| BD | 0 | orange/red |
| SD | 1 | yellow |
| LT / MT / HT | 3 | green |
| RS / HC | 1 | yellow |
| CH / OH / CC / RC | 2 | blue/cyan |

> The exact shades of the 12 colors can only be confirmed by seeing the skin
> live; the indexes above are the map — the vector uses Reborn's palette for
> each index.

## 3. Geometry — main window

- **Original**: 1600 × 930. **Compact**: 1600 × 740 (without the extended kit
  section's extra space). Reborn uses the compact proportion as the base and
  leaves the kit section collapsible (PANEL button: ORG / PANEL 1 / PANEL 2).
- Zoom by dragging the bottom-right corner (Reborn already has panel zoom;
  keep the behavior).
- Key positions (origin at the top-left corner, 1600 × 930 base):
  - Step LCD (dot matrix, 192 × 96): (412, 144)
  - Memory list (bank/pattern/kit): (310, 246)
  - Level meter: (691, 101)
  - Kit editing panel (812 × 266): (709, 104)
  - A–H variation buttons: top row, right of the pattern display
  - Instrument pads: bottom row, 11 pads in BD, SD, LT, MT, HT, RS, HC, CH, OH,
    CC, RC order
  - START/STOP: bottom-left corner of the transport section
  - Pattern name + kit name + bank name: central top strip, with prev/next
    (‹ ›) and save buttons beside each name

## 4. Kit editing panel (812 × 266)

Three tabs, same area:

- **ORG** — 11 vertical sliders (one per instrument: AC, BD, SD, LT, MT, HT,
  RIM/COW, HCP/TAMB, HH, CRASH, RIDE) + master VOLUME slider. Each slider in
  the instrument's color (see §2) with an uppercase label below.
- **PANEL 1 / PANEL 2** — knob grid 4 rows × 11 columns:
  - Rows (y): 24 / 85 / 146 / 207
  - Columns (x): 15 + 60·n (n = 0..10), 60 px pitch
  - Large knob (knobL) for main controls, small knob (knobS) for secondary
    ones; short label below each knob.
  - Row 1: TUNE per instrument. Row 2: DECAY per instrument. Row 3: LEVEL /
    PAN. Row 4: GAIN / sends (reverb, delay) — the exact split between PANEL
    1 and PANEL 2 follows the original: PANEL 1 = tuning/decay/level, PANEL 2
    = pan/sends/FX per instrument.
- **PCM CLK**: dedicated knob, outside the grid, with a center mark (original
  clock); turning left lowers the overall pitch, right raises it.

## 5. Pattern editing window (1600 × 612)

Two styles (switchable in OPTION → Edit Window):

- **Buttons**: physical step grid — 12 lines (TOTAL ACCENT on top + 11
  instruments) × 16 columns of square buttons, with vertical background
  stripes every quarter note. Lines with the instrument name on the left, M
  (mute) / S (solo) buttons and a shuffle slider per line. Per-instrument A–H
  variation indicator on the right.
- **LCD**: the same grid in dot-matrix display style (dark background, light
  dots), with the 192 × 96 step LCD per instrument.

Editing window elements:

- Edited-variation selector: A–H + CURRENT (the one playing).
- SCALE (cycles the division on each touch), LAST STEP (blinks purple; touch
  the final step per instrument), ALT, WEAK, FLAM (+ clickable TYPE text for 9
  types), SUB STEP (+ clickable TYPE text for 3 types).
- The lit step: full white (normal), weak white (weak), colored diagonal half
  (alternate), yellow (flam), light blue/green/dark blue (sub-step).
- The playing step lights white at the trigger moment.
- The playing variation blinks; an instrument with a divergent last step has
  its name outlined in red.

## 6. Controls — inventory (for the vector)

Count extracted from the Script UI (ScriptViewCommon.xml):

- 65 knobs (2 sizes), 25 sliders (3 styles: white, orange, small)
- 22 latching group buttons (A–H and mode groups), 22 labels
- 16 instrument preview buttons, 15 variation indicators
- 11 instrument buttons, 11 displays, 9 variation buttons
- 8 variation-selection buttons, 7 increment buttons (‹ › and lists)
- 6 non-latching buttons, 5 multi-state, 4 latching
- 3 step editors, 3 shuffle controls, 3 mute/solo, 3 instrument-name, 3
  function, 3 editing LCDs
- 2 last-step LCDs/buttons, 2 patch names, 2 LCD write buttons, 2 combos, 2
  bar meters, 1 start button, 1 accent label, 1 bank name

Top buttons (left to right): OPTION, HELP, ABOUT, EDIT, SHUFFLE (knob),
POSITION LOCK TO DAW, A–H, DRAG&DROP, SUB OUT, SCALE, M-64C cartridge (bank),
LIST, PTN (name/‹/›/save), KIT (name/‹/›/save), PANEL, START/STOP.

## 7. Layout variants

The plugin has 4: Original/Compact × Normal/Aged (worn panel, faded colors).
For Reborn:

- Implement **one** variant: Original Compact Normal (the cleanest).
- The Aged variant becomes a future "vintage" option in Reborn's skin
  selector — same vector, faded palette (warmer grays, lower contrast, light
  texture), without redrawing anything.

## 8. What the vector needs to draw (checklist)

- [ ] Base panel 1600 × 740 with a subtle light-metal texture
- [ ] Top strip: pattern/kit/bank displays + prev/next/save buttons
- [ ] Step LCD (dot matrix) + memory list + meter
- [ ] A–H row with the active variation blinking
- [ ] 11 instrument pads with labels
- [ ] Kit panel 812 × 266 in the 3 tabs (ORG sliders / PANEL 1 / PANEL 2
  knobs)
- [ ] L and S knobs with position indicator and center mark on PCM CLK
- [ ] Sliders colored per instrument
- [ ] Editing window 1600 × 612 (buttons + LCD) with a 12 × 16 grid
- [ ] Step states: off / lit / weak / alternate / flam / sub-step
- [ ] Mode buttons (ALT/WEAK/FLAM/SUB STEP/SCALE/LAST STEP) with active colors
- [ ] Icons: M-64C cartridge, SUB OUT, DRAG&DROP, POSITION LOCK, PANEL

## 9. References

Plugin panel/control images, interface XML and analysis notes are
commercial/private reference material and are not included in this
repository; this specification's measurements are the source for the redraw.
Sibling skill: `skills/plugin-tr-707/SKILL.md`.
