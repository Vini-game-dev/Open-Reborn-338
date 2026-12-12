# Branched skin — TR-909 (adaptation of the plugin's modern skin for Reborn)

Specification for `orb-ui-art` to redraw in vector form. Base: the Roland
Cloud v1.1.3 plugin interface (Script UI: `Script.xml` + `ScriptView*.xml` +
reference PNGs). **Roland's PNG images are REFERENCE only — never copy them
into the repository.** Everything here is geometry, measured color and
behavior, described in our own words. Not affiliated with or endorsed by
Roland. See `skills/plugin-tr-909/SKILL.md`.

## 1. Branching principles

- Keep the plugin's **geometry and hierarchy** (a 909 user recognizes the
  panel), but redraw everything in vector form in Reborn's style: dark
  metallic panels from Reborn's modern skin, not the plugin's light
  gray-beige.
- The plugin's palette becomes a **contrast and function reference**, not the
  final color: light background with dark text in the plugin → dark
  background with light text in Reborn, keeping the same roles (see §2).
- No Roland bitmap enters the repository: knobs, buttons and panels are
  redrawn as vector (shapes, gradients and shadows described here).

## 2. Palette measured in the plugin (reference)

Colors extracted from the interface PNGs (sampling, not copying):

| Role | Measured color | Use in the plugin |
|---|---|---|
| Panel base | `#d8d9d3` (varies `#d1d2cb`–`#e9e9e6`) | top and options panel background |
| Frame | `#6b6b52` / `#828263` / `#b9b98d` | borders and corners, grayish olive green |
| Step area | `#000000` / `#010101` | step grid background |
| Dark red accent | `#400000` | step-area details |
| Variation buttons (top) | orange | A–H on the main panel |
| Variation buttons (editor) | red | A–H + CUR in the pattern editor |
| Active FLAM button | yellow | on state |
| Sub-step | light blue (duplet) / green (triplet) / dark blue (quadruplet) | step color by type |
| Weak step (WEAK) | lights dimmer | reduced brightness, same color |
| Playing step | white | the step lights white when playing |
| Voice with different LAST STEP | red outline on the name | marks the voice following TOTAL ACCENT |

Per-voice slider colors (model indexes 0–11; the exact RGB values live in the
PNGs — `orb-ui-art` defines the shades): BD 0, SD 1, LT/MT/HT 3, RS/HC 1,
CH/OH/CC/RC 2.

**Translation for Reborn:** keep each color's *role* (e.g. variation always
orange at the top and red in the editor; flam always yellow; sub-step always
in the three blues/greens; playing step always white), but swap the light
backgrounds for dark metallic panels and dark text for light text. The
editor's lit-step/dark-background contrast is already the plugin's (`#000000`
with white steps) and can be kept almost as is.

## 3. Geometry — main window

- **Sizes (3):** 1600×940 (expanded), 1600×596 (compact), 1600×1170 (with
  the editor open). The window is resizable by zoom (drag the bottom-right
  corner).
- **Top panel:** occupies the whole window in compact mode (1600×596); in
  expanded mode (1600×940) the pattern editor occupies the bottom part.
- **Pattern editor:** 1600×592, docked at y=578.

### 3.1 Top (main panel)

- **Names:** bank (top line), pattern and kit (middle and bottom lines, 16
  characters each), with previous/next arrows and a WRITE button for each;
  level meter in a thin bar (232×3, two bars) below the bank name.
- **Variation A–H:** 8 orange buttons in 2 rows of 4 (81 px horizontal grid,
  ~2 rows); the playing variation's button blinks; Shift selects several.
- **TOTAL ACCENT:** 1 small knob.
- **KIT LEVEL:** 1 large knob (position ~965,327 in compact; ~964,564 in
  expanded). **General SHUFFLE:** 1 small knob (~1106,344 / ~1106,581).
- **START/STOP:** 2 large white buttons (~66,450 and ~147,450 in compact;
  ~66,797 and ~147,797 in expanded). **EDIT:** 1 button (~165,532 / ~165,879)
  that opens/closes the editor.
- **Functions:** OPTION button (opens the options panel), menu (setup, MIDI,
  DAW sync, drag&drop, auth, sub-out), HELP, ABOUT.
- **16 instrument preview pads** in a row (1316×80): clicking plays the voice.

### 3.2 Instrument section — classic view

Row of small knobs, 2 lines, 11 groups (one per voice), horizontal pitch
~81–84 px between groups (the BD group starts at x≈18):

| Voice | Line 1 | Line 2 |
|---|---|---|
| BD | TUNE, LEVEL | ATTACK, DECAY |
| SD | TUNE, LEVEL | DECAY, SNAPPY |
| LT / MT / HT | TUNE, LEVEL | DECAY |
| RS | LEVEL | — |
| HC | LEVEL | — |
| CH | LEVEL | DECAY |
| OH | LEVEL | DECAY |
| CC | LEVEL | TUNE |
| RC | LEVEL | TUNE |

The plugin's small knob is 50 px in diameter with 65 rotation frames; the
large one, 84 px and 65 frames. In vector form: a circular knob with a
position indicator and value arc; ~270° rotation.

### 3.3 Instrument section — expanded view (PANEL button)

Switches the section to, per voice: **BOOST (line 1) + PAN (line 2)**. The
groups keep the same x positions as the classic view; RS and HC, which only
had LEVEL, gain BOOST+PAN like the others.

### 3.4 Pattern editor (1600×592)

- **Step grid:** 1024×420 at (534,125). 16 step columns (64 px each) × 12
  lines (35 px each).
- **Lines, top to bottom:** TOTAL ACCENT (y≈147), RC, CC, OH, CH, HC, RS, HT,
  MT, LT, SD, BD (BD at the bottom, y≈532). Each line has a voice-name button
  on the left (x=44, 184×26).
- **Per line, right of the name:** MUTE button (x=367) and SOLO (x=397), and
  a horizontal SHUFFLE slider (106×32, x=427).
- **Per-voice variation indicator:** 122×411 column at (233,147) — 12
  indicators (26 px tall, 35 px pitch) showing which variation each voice
  plays.
- **Editor variation selector:** 344×110 at (58,12) — red A–H buttons in 2
  rows + CUR button (current variation).
- **Entry modes (top of the editor):** LAST STEP, WEAK, FLAM buttons + FLAM
  SPACING combo (9 types) + SUB STEP (on/off + type combo:
  duplet/triplet/quadruplet) + SCALE display with increment button.
- **Step button:** 48×22 px, 22 visual states (off, lit, weak, flam,
  sub-step ×3, playing, last step, beyond length). A step beyond the voice's
  LAST STEP stays dimmed/disabled.

### 3.5 Secondary panels

- **Memory Select (banks/patterns/kits):** 1328×1060, modal; bank list on the
  left with NEW/DELETE/IMPORT/EXPORT; kit and pattern lists (1020×928) with
  SAVE/RENAME/LOAD; KIT/PATTERN tabs (514×92); full keyboard shortcuts
  (copy/paste/cut/paste-insert, undo/redo, rename, etc.).
- **SUB OUTPUT:** 1207×220, modal; 11 buttons in a row (100 px pitch), one per
  voice, with the name below in 3 lines.
- **Setup:** 800×700, modal, `#202020` background; MIDI in/out, audio, ASIO
  (Windows) and wheel-inversion (Mac) buttons.
- **Authentication:** 380×226, modal, `#202020` background; sign-in
  fields.

## 4. Components (vector specification)

- **Small/large knob:** circle with value ring and pointer; 65 positions;
  vertical drag (Reborn's standard) and mouse wheel; right-click = MIDI Learn
  (in the future VST).
- **Step button:** 48×22 rectangle with states by color/brightness (see §2);
  the "playing" state is pure white over the state.
- **Variation button (top):** orange 28×28 rectangle with an A–H letter; lit
  = strong orange, off = dark orange, playing = blinks.
- **Variation button (editor):** red rectangle, same design; CUR is a separate
  button.
- **Shuffle slider:** 106×32 horizontal track with a handle.
- **MUTE/SOLO buttons:** 22×22, MUTE and SOLO with labels; solo has visual
  priority (lit over mute).
- **Name display:** uppercase text, condensed font, 16 characters; navigation
  arrows beside it.
- **Level meter:** 2 thin horizontal bars (232×3).

## 5. What NOT to copy

- No Roland PNG (background panels, knobs, buttons) enters the repository —
  only the measurements and colors above.
- Do not reproduce manual texts or the interface code; this specification is
  the source for the redraw.
- The plugin's compact/expanded layout is a display option; Reborn may
  implement only expanded + editor if compact does not fit the plan — a
  maintainer decision.

## 6. Verification (skin QC checklist)

1. The classic view's 11 knob groups match the §3.2 table.
2. The expanded view shows BOOST+PAN at the same x positions.
3. The grid has 16 columns × 12 lines, BD at the bottom, TOTAL ACCENT at the
   top.
4. MUTE/SOLO and shuffle per line; per-voice variation indicator.
5. Yellow flam, sub-step in the three shades, weak dimmer, playing step
   white, voice with a different LAST STEP with a red outline.
6. No Roland `.png` file in the repository (vector only).
