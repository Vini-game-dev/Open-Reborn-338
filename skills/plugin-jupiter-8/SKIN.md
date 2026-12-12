# SKIN.md — Branched JUPITER-8 skin for Reborn

Specification for `orb-ui-art` to redraw in **vector (SVG)** the JUPITER-8 skin
adapted to Reborn. Roland's PNGs are **reference only — never copy them into
the repository** (neither pixels nor files). Everything below was measured in
the Script UI (`Script.xml` + `ScriptEdit.xml`) and on the panel backgrounds.
Not affiliated with or endorsed by Roland. See
`skills/plugin-jupiter-8/SKILL.md`.

## 1. Canvas and scale

- Editing panel: **3940 × 1800 px** (Script UI coordinates, origin at the
  top-left corner).
- Inner usable area: **3780 × 1680**, origin at (80, 60).
- Header strip above the panel: the panel starts at y = 204 in the window.
- Window zoom: 12–200%.
- For Reborn: use the canvas as a proportional reference — divide all
  coordinates by 2 to work at 1970 × 900, or keep 3940 × 1800 and scale by
  SVG. Keep the 3940:1800 ratio (≈ 2.19:1).

## 2. Palette (measured on the backgrounds)

| Role | Measured color | Use |
|---|---|---|
| Panel background | #2A2A2A – #303030 (dark graphite) | base of all sections |
| Top strip / dividers | #363636 – #373737 | separators between sections |
| Text and labels | white/light gray on graphite | control labels |
| Main accent | orange, hue ≈ 19° (high saturation) | the hardware's classic orange: section strips, markers, LED |
| White keys | #E0E0E0 | keyboard |
| Black keys | #000000 | keyboard |
| Keyboard background | #131313 – #242424 | keyboard area |
| Buttons | 7 colors: blue, green, navy, orange, pale, white, yellow | mode/range selectors; each color has a "lit" variant (U) |
| LFO LED | red | blinks in the LFO rhythm |

Reborn adaptation rule: keep dark graphite + orange as the instrument's
identity (it is what distinguishes the Jupiter from the 303/808/909 in the
rack), but follow `orb-ui-art`'s typography and grid system — do not import
Roland's Roboto font; use Reborn's font.

## 3. Panel zones (JUPITER-8 layout, origin 80,60)

Main control row (y ≈ 512–700 in the inner area):

| Zone | X (inner area) | Content |
|---|---|---|
| LFO | 36–300 | LED, delay slider, waveform knob, key-trig, trig-env |
| VCO modulator | 400–600 | LFO-mod / ENV-mod sliders, VCO-1/VCO-2 selector |
| VCO-1 | 650–1250 | PWM, PWM source, cross-mod, octave, waveform |
| VCO-2 | 1300–1800 | low-freq, sync, octave, sub, fine, waveform |
| Mixer | 1900–2030 | VCO-1 / VCO-2 knobs |
| Filter | 2035–2700 | HPF, VCF, resonance, slope, env-mod, source, LFO-mod, key-follow |
| VCA | 2770–3050 | level, LFO-mod, tone, vel-sens |
| ENV-1 | 3055–3320 | ADSR in 4 sliders + key-follow |
| ENV-2 | 3404–3700 | ADSR in 4 sliders + key-follow |

Bottom row (y ≈ 819–1022): portamento (x 34–401), assign MONO/UNI/POLY-1/
POLY-2 (x 404–843), arpeggiator — 4 range buttons + 4 mode buttons (x
865–1450), key hold + octave shift (x 1449–1715), CIRCUIT MOD (x ≈ 1785),
patch/name strip and buttons (x 1922–3401).

Lowest strip (y ≈ 1153–1664): bend/mod sens on the left (x 17–514: per-VCO
bend switches, range, gain, 4 sensitivity sliders) and **keyboard** on the
right (x 517–3397, 2880 × 509).

Top strip (y ≈ 0–314): CONDITION and TUNE at the top right (x ≈ 2525 and
2673).

Effects (bottom-right corner of the main row, x ≈ 3423–3750, y ≈ 1248–1560):
three columns — EFFECT (type, control, level), DELAY (type, level) and REVERB
(type, time, level) — each column with a small text display (95 × 28) showing
the selected type.

## 4. Controls — measured geometry

| Type | Size (px) | Behavior |
|---|---|---|
| Large knob (`knL`) | 69 × 69 per frame, 6969 × 69 sprite with 101 frames | 120°–270° rotation, 101 states; blue, green and yellow variants for emphasis |
| Small knob (`knS`) | 49 × 49 per frame, 4949 × 49 sprite with 101 frames | same rotation, 101 states |
| Large slider (`slL`) | 59 × 177 track (vertical) | vertical drag; 59 × 52 cap |
| Small slider (`slS`) | 31 × 142/160 track | 31 × 52 cap |
| 4-state button (`bt4*`) | 268 × 101 sprite, 4 states side by side (67 × 101 each) | colors: blue, green, navy, orange, pale, white, yellow; U variant = lit |
| 2/3-state toggle | `knToggle2` (2 states), `knToggle3` (3 states) | 2–3 position rotary selectors (e.g. slope, PWM source) |
| Latch button | — | arpeggio mode, assign, key hold, tempo sync |
| LFO LED | 31 × 31, 744 × 31 sprite with 24 frames | animates in the LFO rhythm (red) |
| Text display | 95 × 28 (effects), 113 × 24 (SYSTEM-8 layout) | shows the selected type (e.g. effect name) |
| Patch name | 557 × 103 | editable field in the bottom strip |
| Keyboard | 2880 × 509 | click plays; click height = velocity (top = soft, bottom = strong); mouse wheel changes octave |

In vector form: knobs become a circle + radial marker with rotation by value
(101 steps → map 0–100%); sliders become a track + rectangular cap; 4-state
buttons become 4 cells in the family color with the lit state filled; the LED
becomes a circle with 24 brightness levels (or 2 states: lit/unlit with
pulsing).

## 5. Second layout (SYSTEM-8)

The plugin has a second arrangement of the **same controls** on the SYSTEM-8
hardware grid: everything in knobs (no long sliders), 3 knob rows (y ≈
447/584/721) + envelopes in 59 × 214 vertical sliders + compact arpeggiator.
For Reborn, the JUPITER-8 layout (§3) is the main one; the SYSTEM-8 layout
serves as a compact variant if the rack needs a uniform grid — do not draw
both, choose one per instrument.

## 6. Screens beyond the panel

- **BROWSE**: patch list (bank / name / rating / note), text filter, column
  sorting, bank list on the left (multi-selection). Background 3228 × 1436,
  graphite #312C2C.
- **TWEAK**: compact panel with 8 controls — VCF (cutoff/resonance), VCA
  (level), delay/chorus, reverb and amp ADSR. It is the instrument's "quick
  mode"; in Reborn it can become the instrument's summary view.
- **Header**: bank/patch, rating (stars), note, undo/redo, previous/next,
  output meter in 3 modes (digital bars, analog needle, oscilloscope),
  PLUG-OUT/SEND/GET buttons (only meaningful with the hardware — **do not**
  include in Reborn), EDIT/BROWSE, manager, menu.
- **Patch manager**: detail and list views, 64 patches per bank, import/export,
  write patch, rating and note per patch.

## 7. What to adapt (and what to discard)

Keep:
- Dark graphite panel + orange; control row in LFO → VCO-1 → VCO-2 → mixer →
  HPF/VCF → VCA → ENV-1 → ENV-2 → effects order.
- Large knobs for cutoff/resonance/levels; vertical sliders for ADSR.
- LFO LED, effect-type displays, keyboard with velocity by height.
- TWEAK as a summary view.

Discard / do not bring over:
- Everything PLUG-OUT/SYSTEM-8 (SEND/GET, authentication, hardware MIDI).
- Roland's PNGs (reference only).
- Roboto font (use Reborn's font).
- The plugin's menu buttons (About/Setup/Auth) — Reborn has its own.

## 8. File references

Plugin interface XML, panel backgrounds and control sprites are
commercial/private reference material and are not included in this repository;
this specification's measurements (complete geometry for all 169 controls,
panel proportions and colors, measured sprites) are the source for the redraw.
The keyboard geometry is already in §4.
