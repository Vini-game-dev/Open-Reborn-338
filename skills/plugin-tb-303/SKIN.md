# SKIN — TB-303 plugin, branched for Reborn

Specification for `orb-ui-art` to redraw in vector form. An adaptation of the
Roland plugin's interface for our 303 — same organization, our geometry.
**Roland's PNG images are reference only: never copy any file into the
repository.** Everything here is measured from the interface file
(`Script.xml`) and image dimensions — no image was reused. Not affiliated
with or endorsed by Roland. See `skills/plugin-tb-303/SKILL.md`.

## 1. Visual character

- **Two tones, no warm color:** light silver top, very dark gray, almost
  black, editing area. No red/orange — emphasis comes from silver × black
  contrast and the LEDs.
- Palette measured on the base panel: silver `#b7b5bb`, light silver
  `#caccd6`, dark gray `#303030` / `#2e2e2e`, black `#000000`. Dark text on
  silver, light text on dark.
- Finish: flat panels, square corners, rectangular buttons with a letter
  (A–H) or symbol, round knobs with a position indicator.

## 2. Window and grid

- Plugin window: 1600×690 (details closed) / 1600×1140 (details open), zoom
  25–200% (default 62%). **Do not copy the dimensions** — our 303 lives in a
  518×115 panel per instance in the rack; use the grid below as proportion.
- Plugin grid (origin at the top-left corner, in px, 1600×1140 base):
  - Sound strip: y 0–200 (wave, tuning, 6 filter knobs, volume).
  - Sequence strip: y 200–390 (variations, shuffle/scale/mode, displays,
    preview keyboard, randomize buttons).
  - Editing strip: y 690–1140 (step grid, editing keyboard).
  - Details panel: 511×145 at the top-right corner (x 1080–1591, y 0–145),
    opens/closes with the PANEL button.

## 3. Controls — type, size, position (1600×1140 base)

Knobs are 61-state sprites (~270° rotation): large 86×86, medium 60×60, small
48×48. 8-state selectors, 86×86.

**Sound row (medium 60×60 knobs, y=54, horizontal pitch 103):**

| x | Control |
|---|---|
| 165 | Wave selector (small vertical slider) |
| 474 | Tuning (TUNING) |
| 577 | Filter cutoff |
| 680 | Resonance |
| 783 | Envelope modulation |
| 886 | Decay |
| 989 | Accent |
| 1442 | Volume (large 86×86 knob, y=215) |

**Sequence:**

| Position | Control |
|---|---|
| (314,215) | SHUFFLE, large 86×86 knob |
| (447,215) | SCALE, 86×86 selector (4 positions) |
| (580,215) | PLAY MODE, 86×86 selector (5 positions) |
| (33–222, 241 and 276) | Variations 1–8, 366×33 buttons in two rows of 4, lettered A–H; the playing variation blinks |
| (755,220) and (755,279) | Pattern display (top row) and patch display (bottom row), 225×42, with previous/next arrows beside them |
| (755,325) and (755,333) | Level meter, two 337×8 bars |
| (362,391) | Preview keyboard 688×204 |
| (1070,373) | Scale display 329×74 |
| (1083,523) / (1169,523) | Preview Accent and Slide (vertical buttons) |
| (1255,523) / (1341,523) | Preview octave − / + |
| (67,492) | RUN/STOP, large button |
| (81,425) | Position lock with the DAW |
| (247,425) | Keyboard on/off (notes play × notes switch variation) |
| (1454,425) | GENERATE; (1440,524) MODIFY (randomize buttons) |
| (142, 849/879/909/939) | Randomize rate bars (note, gate, accent, slide), 140×16, with on/off at x=105 |

**Details panel (511×145, relative to (1080,0), small 48×48 knobs):**

| Relative position | Control |
|---|---|
| (0,60) | VCF TRIM |
| (76,28) | MASTER TUNE |
| (76,89) | CONDITION |
| (166,28) | DRIVE TYPE (selector, with short label beside it: OD/DS/MT/FZ/DRV/COMP) |
| (283,28) | DRIVE TONE |
| (352,28) | DRIVE DEPTH |
| (166,89) | DELAY TYPE (short label: DLY/PAN/CH1/CH2/FL/DL+CH) |
| (283,89) | DELAY TIME (with SYNC on it shows the rhythmic value; off, just the knob) |
| (352,89) | DELAY LEVEL |
| (443,89) | TEMPO SYNC (switch) |

**Editing (bottom strip, y 690–1140):**

| Position | Control |
|---|---|
| (44–315, 698 and 733) | Edited-variation selection (A–H + CURRENT) |
| (521,725) | Step grid 1024×287 (draggable bass line) |
| (591,697) / (655,697) | ROTATE − / + |
| (847,697) / (911,697) | TRANSPOSE − / + |
| (1423,697) / (1487,697) | LAST STEP − / + |
| (25,1016) | Editing keyboard / SCALE SETTING 1548×103 |

## 4. What to adapt (not copy)

1. **Scale:** the plugin is a large window (1600 px); our 303 is a rack
   module. Keep the order — sound on top, sequence in the middle, editing at
   the bottom, details at the top-right corner — and remap to our grid.
2. **Collapsible details:** the details panel (master tuning, condition,
   saturation, delay) opens/closes; in our rack it becomes the 303's
   expandable section.
3. **Variations A–H always visible**, with the playing one blinking — our
   panel does not show the 8 variations today.
4. **Pattern/patch displays + arrows** in place of our numeric selector.
5. **Level meter** in two thin bars under the displays.
6. **Preview keyboard** with accent/slide/octave beside it — does not exist
   on our 303 today.
7. Do not bring over: the authentication window, Memory Select (our bank
   management is different), or the plugin's heavy-shadow button style — use
   our rack button system.
