# SKIN — RE-201 branched for Reborn

Specification for `orb-ui-art` to redraw in vector form. An adaptation of the
plugin's modern skin for Reborn — **Roland's PNG images are reference only:
never copy them into the repository**. Everything below comes from Script UI
measurements (`Script.xml`, `ScriptEdit.xml`, `ScriptResource.xml`) and from
images inspected by dimensions and palette. Parameters in
`skills/plugin-re-201/SKILL.md`. Not affiliated with or endorsed by Roland.

## 1. General format

- **Main panel**: 2342 × 1253 px (~1.87:1 ratio, very horizontal). Reference
  unit: divide by 2 for on-screen use (1171 × 627) or keep the original grid
  and scale — all positions below are on the 2342 × 1253 grid.
- **With the expanded panel open**: 2342 × 1973 px (the expanded panel is
  2342 × 720 and slides below the main one).
- **Window zoom**: 12–200%, default 37. The zoom grip sits at the bottom-right
  corner (2282, 1193, 40 × 40).
- **Two finish variants** (Pristine/Aged menu): clean and worn/faded. Same
  geometry, only the background art changes.
- **Header** (outside the panel, above it): patch name, previous/next, menu,
  undo/redo, A/B, IN/OUT meters, bypass. The main panel starts at y=142
  inside the editing window.

## 2. Palette (measured on the panel images)

| Use | Approximate color | Note |
|---|---|---|
| Panel background | black `#000000` and charcoal `#202020` / `#404040` | dark chassis, almost black |
| Highlight green | dark green `#206000`–`#2B6400` | selected jack rings, LEDs, details |
| Lettering / texts | silver `#A0A0A0`–`#E0E0E0` | light typography on the dark |
| Knobs | dark body with light marker | 101-frame filmstrips |
| VU | light background with dark needle | classic analog meter |

Typography: **Roboto Regular/Bold** (the same as the plugin UI). Uppercase,
small texts, silver on black. No vivid colors: the panel is black + silver +
dark green.

## 3. Main panel layout (x,y positions on the 2342×1253 grid)

Input volume row (y ≈ 698, 152×152 knobs):

| Control | Position |
|---|---|
| Mic Volume | 218, 698 |
| PA Volume | 439, 698 |
| Instrument Volume | 662, 698 |

Tone and echo block (152×152 knobs):

| Control | Position |
|---|---|
| Mode Selector (rotary, 185×185, 12 positions) | 920, 560 |
| Bass | 1240, 496 |
| Treble | 1428, 496 |
| Reverb Volume | 1644, 496 |
| Repeat Rate | 1240, 698 |
| Intensity | 1428, 698 |
| Echo Volume | 1644, 698 |

Meters and power switch (left and right sides):

| Element | Position / size |
|---|---|
| VU (needle) | 375, 439 — 286 × 158 |
| Peak (lamp) | 263, 472 — 62 × 62 |
| Power LED | 1886, 744 — 62 × 62 |
| Power (knob/switch) | 2027, 730 |

Bottom strip (y ≈ 898–1011):

| Control | Position |
|---|---|
| Input selector (3 latch buttons) | 249 / 471 / 695, 901 |
| Instrument switch (ECHO/NORMAL) | 903, 906 (+ display 903, 1011, 97 × 31) |
| Input Select slider | 1139, 898 — 85 × 90 |
| Output Gain (H/M/L) slider | 1517, 898 — 85 × 90 |
| Echo Cancel | 1870, 906 (+ display 1870, 1011, 97 × 31) |

Layout reading: inputs on the left, mode center-left, tone/echo in two rows
right of the mode, power at the right corner. The mode selector is the
panel's largest control (185×185) — it is the visual protagonist.

## 4. Controls — how to draw them in vector form

- **Main panel knobs**: **101-frame** filmstrip, each frame 152×152 (image
  15352×152). They rotate ~300° (minimum to maximum), with a light radial
  marker. Nine variants (S0–S8) + Power + levers.
- **Mode Selector**: **12-frame** filmstrip (one per mode), 185×185 (image
  2220×185). Each position has the mode number/mark; rotation is by clicks
  (12 detents), not continuous.
- **Repeat Rate with sync**: 4 visual states (no sync + Normal/Slow/Fast) —
  the readout changes to the note (e.g. 1/8D) when sync turns on.
- **Sliders**: 46×90 vertical track with a lever; two on the panel (input and
  output gain).
- **Latch buttons**: rectangular, with lit/unlit state; the LFO's 6 waveform
  buttons sit in a row in the expanded panel.
- **LEDs**: 32×32, green; the LFO's blinks in rhythm; the power one indicates
  on.
- **VU**: 286×158 analog display with needle; scale with the −3…0 zone marked;
  the peak lamp sits beside it.
- **Small displays** (97×31): show the Instrument and Echo Cancel switch
  states.

## 5. Expanded panel (2342×720, below the main one)

Top row — sync and rate range:

| Control | Position |
|---|---|
| Tempo Sync (latch button) | 1251, 110 |
| Rate Range (arcKnob + 3 Slow/Normal/Fast buttons) | 1566, 290 / buttons 1501–1634, 164–213 |

Tape character row (arcKnobs, y ≈ 510):

| Control | Position |
|---|---|
| Condition | 1272, 510 |
| W/F (wow/flutter) | 1418, 510 |
| Motor Torque | 1566, 510 |
| Low Cut | 1785, 510 |
| High Cut | 1931, 510 |
| Master | 2147, 510 |

LFO block (right corner, y ≈ 110–290):

| Control | Position |
|---|---|
| Waveform (6 buttons in a row) | 1853–2199, 162 |
| Waveform (arcKnob) | 1998, 290 |
| LFO Depth | 2147, 290 |
| LFO Rate | 1848, 242 — 126 × 276 |

**Flow diagram** (81, 62 — 1090×600): a drawing of the signal path that
changes with mono/stereo, input, mode and echo cancel. In Reborn, draw it as a
live vector diagram (not a fixed image): show dry → preamp → tape → heads →
spring → output, lighting only the active path.

## 6. Adaptation rules for Reborn

1. **Keep the identity**: dark horizontal panel, mode as protagonist, VU on
   the left, power on the right, silver + dark green. It is a tape echo — it
   must look like hardware, not a generic plugin.
2. **Change the art, not the geometry**: redraw everything in vector form at
   the positions above; reuse no Roland PNG.
3. **Simplify where Reborn lacks the feature**: if the implemented module does
   not have the 3 physical inputs, the input selector becomes Insert/Send (dry
   together / wet only); if there is no spring, the reverb knob and the
   reverb modes leave the selector (the selector then has only the implemented
   modes).
4. **Visible sync**: when sync turns on, the rate readout shows the note (1/4,
   1/8D, 1/16T…) and the mode selector shows the multipliers
   (x0.5/x1.0/x1.5) — like the plugin.
5. **Bipolars at center**: condition, wow/flutter, torque, cuts and bass/treble
   have the center marked (visual detent + 0 value on the display).
6. **Functional VU**: measure the signal entering the echo (not the output),
   with the −3…0 zone marked and the peak lamp — it is the preamp adjustment
   instrument.
7. **Aged as a variant**: the worn version is only a texture/color variation
   of the same vector (grayer/yellower background, dimmer letters), without
   changing any position.
8. **Responsive**: the 2342×1253 grid scales as a whole; on small screens,
   allow collapsing the expanded panel (the button sits at the main panel's
   bottom edge, 796, 1205 — 750×46).

## 7. What NOT to do

- Do not copy any Roland PNG, bitmap font or Script XML excerpt into the
  repository — only this spec's measurements and parameter names.
- Do not invent controls outside this spec without a maintainer decision.
- Do not use modern-plugin vivid green: the green here is dark and restrained.
- Do not make the mode selector small: it is the largest control and the
  center of interaction.
