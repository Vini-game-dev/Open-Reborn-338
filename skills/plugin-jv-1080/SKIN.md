# SKIN — JV-1080 branched for Reborn

Specification for `orb-ui-art` to redraw in vector form. An adaptation of the
JV-1080 plugin's modern interface for Reborn — layout, colors, controls and
geometry gathered from the Script UI (`Script.xml` + PNGs). Roland's PNG
images are REFERENCE only: never copy them into the repository, never
redistribute them; everything here is a vector redraw with our measurements.
Not affiliated with or endorsed by Roland. See `skills/plugin-jv-1080/SKILL.md`.

## 1. General structure (XML measurements)

- Total window: 1976 × 1380.
- Top strip (base): 1976 × 260 — main bar with patch name, master level,
  memory navigation, effects and mode buttons.
- Navigation column: 396 × 1120, on the left, below the top strip.
- Editing area: 1580 × 1120, right of the navigation, at (396, 260).
- Virtual keyboard: 1976 × 152 strip at the base (optional in Reborn).
- Memory window (banks): 1329 × 1120; patch list 1329 × 1060.
- Editing panels: almost all 1580 wide; typical heights 184 (envelopes),
  234–268 (tone, LFO, MFX), 324, 564 (patch common), up to 1120 (full
  editing).
- Setup panel: 1976 × 1380 (full screen).

## 2. Palette (XML colors + checked against the images)

- Panel background: near-black — `#151515` to `#1C1C1C`, with a light vertical
  brushed texture (thin, almost invisible lines).
- Dividers and group lines: dark gray `#404040`.
- Primary text: white/light gray `#E8E8E8`; secondary labels `#B0B0B0`.
- Value and selection fields: deep blue `#1B2A8C` (background) with white text
  — it is the interface's highlight color, used in patch name, category, L/R
  wave and numeric values.
- Interface accents: medium blue `#2060A0` and light blue `#55AECF`
  (indicators, selections, help links).
- Knob indicator: orange `#F5A623` (dot on the rotary knob).
- Active toggle buttons: light gray with a border; inactive: black.
- Red only for active-tone selection and warnings (the selected tone's button
  lights red).

## 3. Typography

- Condensed sans-serif font, uppercase, tracked, white on black. Large panel
  titles (e.g. "PATCH COMMON", ~28 px at 1580 width); small control labels
  (~11–13 px).
- Control groups have a centered title with side brackets (e.g. ┌ TUNE ┐,
  ┌ PITCH BEND RANGE ┐, ┌ OFFSET ┐, ┌ LEGATO ┐, ┌ PORTAMENTO ┐) — a thin
  gray line with the name in the middle.
- Numeric values inside blue fields, left- or center-aligned depending on the
  control.

## 4. Controls (types and counts in the XML)

- Vertical slider (1015 occurrences): thin vertical track with side scale
  marks (short ticks), blue value field below.
- Knob (98): dark round knob with a top highlight, orange dot indicating the
  position; sizes: large (master level, pan) and small (tuning, master tune).
- Latching button (163): small square, gray when on, black when off; state
  label below (e.g. LOUDEST/LAST, POLY/MONO, LEGATO/NORMAL).
- Display (263): rectangular blue field with white text; increment arrows at
  the edges for lists (name, category, wave).
- Combo (75): blue field with a dropdown arrow on the right.
- Envelope editor (15): 5-point graph (T1–T4, L0–L4) over a grid, with
  draggable handles; one per envelope (pitch, filter, volume).
- Tone 1–4 selector: four square buttons; the tone being edited lights red;
  Shift selects several, Ctrl/Cmd selects all.
- Key/velocity ranges: horizontal bars with lower/upper limit handles and edge
  fades.
- Level meter: thin vertical bar (10 × 154) with a gradient.
- Navigation buttons: memory previous/next (H/I), EDIT, UTILITY, KEYBOARD,
  OPTION, HELP, ABOUT.

## 5. Screens (what each shows)

1. **Main**: patch name + category, master level, memory buttons, effects
   (MFX/chorus/reverb) on/off, mono/poly, legato, portamento, level meter,
   tone 1–4 switch.
2. **Patch Common**: name, category, level, pan, output, octave, tuning
   (coarse/fine), stretch, bend up/down, master tune, keyshift, offsets
   (cutoff, resonance, attack, release, velocity), priority, mono/poly,
   legato, analog feel, portamento.
3. **WG + Pitch (per tone)**: L/R wave with number and name, gain, FXM
   (on/color/depth), tempo sync, tone delay, tuning, pitch KF.
4. **TVF (per tone)**: filter type, cutoff, resonance, filter envelope
   (graph), bias, velocity sensitivity.
5. **TVA (per tone)**: level, pan, volume envelope (graph), sends
   (dry/chorus/reverb), output.
6. **LFO 1/2 (per tone)**: waveform, rate, delay, fade, depth for
   pitch/filter/volume/pan, steps 1–16.
7. **TMT / structure**: diagram of the 4 tones (structure type 01–10,
   booster), per-tone key and velocity ranges with fades.
8. **Control matrix**: 4 matrices, each with a source + 4 destinations with
   sensitivity.
9. **Effects**: MFX type selector (79 types) with its own panel per type;
   chorus (3 modes); reverb (5 modes); send routing.
10. **Rhythm**: grid of 64 keys with name, wave, level, tuning, pan, mute
    group and per-key envelope.
11. **Bank/memory**: grid of 128 memories with name, category and number;
    reorder by dragging; rename; read/write.
12. **Setup**: full screen with master tuning, per-note scale, MIDI channels
    and system control sources.

## 6. Adaptation for Reborn (what changes)

- Reborn has neither 4 tones nor 1,083 waves: the JV skin becomes a future
  **"polyphonic" mode**, not the 303's skin. For the 303, adopt only the
  visual vocabulary (black panel, blue field, knob with orange dot, bracketed
  groups) — it is already the dark industrial style Reborn uses.
- Keep the 1580-wide grid as a proportion reference (wide 16:9), but Reborn
  can cut the 396 px navigation column when there is only one instrument.
- Envelopes: the JV's 5-point graph is the model for our envelope editors
  (today we only have sliders); adopt the same design when the engine gains
  filter/volume envelopes.
- The tone 1–4 selector becomes an instance/part selector in multi-instrument
  Reborn.
- Do not copy: logo, "JV-1080" name, background images, proprietary icons or
  the plugin's exact font. Everything redrawn.

## 7. Checklist for `orb-ui-art`

- [ ] Black `#151515` panel with `#404040` divider and blue `#1B2A8C` field as
  color tokens.
- [ ] Vector knob with orange dot + top highlight.
- [ ] Vertical slider with scale marks + blue value field.
- [ ] Bracketed-title group (line + centered text).
- [ ] 5-point envelope editor with grid.
- [ ] 128-memory grid with name + category.
- [ ] Layout at 1976 × 1380 with 260 / 1120 / 152 strips.
