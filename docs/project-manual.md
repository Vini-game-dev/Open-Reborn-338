# Open Reborn 338 — Project Manual

What Open Reborn 338 is, how its apps work, and how to play it live. For building and
developing, see the [engineering manual](engineering-manual.md). For the full MIDI tables,
see the [Standard MIDI Mapping](standard_midi_mapping.md) and the
[plugin guide](plugin_usage.md).

## 1. What it is

Open Reborn 338 is the open continuation of [OpenRB-338](https://github.com/pingw33n/OpenRB-338)
by pingw33n, itself a reimplementation of Propellerhead's ReBirth RB-338 (1997): two TB-303
bass lines, a TR-808 and a TR-909 in one rack, with mixer, delay, distortion, PCF and
compressor. The continuation, by Black Tie (Elton Matic), adds the RBR 707 drum row and
sampler, three skins, the Live PA live-performance app, a VST3 suite (full rack + one-machine
singles), live playing from keyboard and controllers, note streaming and MIDI export to a
DAW, a catalog of 11,508 songs and 845 mods with style radio, and installers for macOS,
Windows and Linux.

The audio engine is bit-exact against ReBirth 2.01: exporting a song's loop produces the
same bytes as the original's "Export Loop as Audio File", verified by a golden corpus over
thousands of songs and mods. Everything else — new machines, skins, live features — is built
so that, with the new features inactive, rendering stays byte-identical.

## 2. The machines and skins

- **RBR 303-1 / 303-2**: pattern sequencer with accent and slide, cutoff/resonance/env-mod/
  decay/accent knobs, tuning and waveform switch.
- **RBR 808 / 909**: 16-step drum sequencers, per-voice level/pan (and tuning/decay where
  the originals have them), accent row, shuffle.
- **RBR 707**: PCM-style row; each lane loads a sample. The sampler single plugin is called
  **Reborn 3-M4T1C**.
- **Mixer + FX**: per-channel level/pan, delay, distortion, PCF (pattern-controlled filter)
  and compressor, master level.

Skins: **Classic** is the original layout (no 707 row, no horizontal FX strip — the loaded
mod's panel art can show), **Classic Modern** stacks 303-1, 303-2, 707, 808, 909, and
**Modern** stacks 303-1, 303-2, 808, 909, 707 with cream FX strips. The panel is vector
artwork and scales to any window size.

## 3. Songs, mods and compatibility

- Opens ReBirth 2.x songs (`.rbs`, format 4.0–4.2) and ReBirth 1.x songs; saves RBS 4.2
  files the original ReBirth opens with defaults and no error. Extensions used by this
  project (`.rbse`/`.rbsx` containers, sampler chunks) degrade gracefully in the original.
- Mods (`.rbm`) replace the drum samples and panel art per song. The standard kit is built
  in. Community-collection mods work as they are; other mods first need
  `orb mod recrypt` (see `orb help mod`), which re-encrypts samples with the key part the
  app carries — no original CD file needed afterwards.
- File > Info edits title, text, web page and copyright. Pattern commands (cut/copy/paste/
  duplicate, one undo level) live in the Edit menu. The computer keyboard plays and programs
  (Help > Keyboard Shortcuts).
- Audio export: loop to WAV, FLAC or Ogg Vorbis. No AIFF export.

## 4. The apps

### Standalone (macOS / Windows / Linux)
The full rack, three skins, catalog browsing, MIDI Clock master/slave, Standard MIDI
Mapping, MIDI Learn, live playing. This is where keyboards and controllers connect.

### Live PA
Two complete instances side by side inside one window — left side instance A, right side
instance B, each a full Classic-skin rack with a compact 707 strip, its own song, mod and
controls — locked to the same tempo and sync, for playing live together with the running
patterns. One thin neutral strip on top carries tempo, sync, the master instance and device
status. Loading a song works exactly as in the standalone (each instance's File menu).
There is deliberately **no DJ mode** (no decks, crossfader, cue, waveform or Auto Mix) and
no black DJ-style theme. On a phone, pinch to zoom, drag to pan, double-tap an instrument
to focus it. The browser version at `/live/` plays both instances but has no MIDI (Web MIDI
is unavailable there); use the native app for controllers and keyboards, where the focused
instrument per side switches from the controller or by touch.

### Web app
The instrument in the browser (`/web/`), with catalog and radio, save/export of songs. No
MIDI in the browser.

### VST3 suite
Five plugins from one installer: the full rack and four focused singles (303, 808, 909,
sampler/Reborn 3-M4T1C), same engine. The rack exposes the Mix plus 26 aux outputs besides
it (4 per-device + 22 drum). A single shows only its machine, with a compact transport strip
on top (preview play/stop, tempo, shuffle, mode selector) and no rack leftovers; the picked
303 instance is saved in the state. For one DAW track per
machine, load singles — in Ableton a rack recording collapses to a single clip; Reaper can
separate the rack by MIDI channel. Ableton hides multiple plugin windows by default:
Settings > Plug-Ins > Plug-In Windows — Multiple Plug-In Windows On, Auto-Hide Off.

### `orb` CLI
`orb render` (song loop to WAV/FLAC/Ogg, far faster than real time), `orb play`, `orb info`
(also `--json`), `orb to-json` / `from-json`, `orb mod` (recrypt, unpack, pack). `orb` itself
uses no audio output, so it runs on servers and in containers.

## 5. Playing live (MIDI)

Shared behaviour across plugin, standalone and Live PA, where it fits each app:

- **Modes**: Song (patterns play as written), Latch, Gate and Note (keyboard plays the
  machine). A new single plugin starts in Note mode on the omni channel, ready to play; the
  rack starts in Song mode.
- **Transpose while playing**: in Song mode, holding a note on a 303 section channel
  transposes that 303's pattern by the note's distance from the root (note 36), ±24
  semitones, last note wins; releasing returns to the written pitch (optional latch keeps
  it). In Latch/Gate, notes above 31 transpose. Drums and the other 303 keep playing as
  written. No transpose held = byte-identical render.
- **Knobs**: each section channel accepts that machine's Standard Mapping knobs plus common
  aliases — CC 71 resonance, CC 74 cutoff, CC 75 decay on a 303 section; CC 7 level and
  CC 10 pan on the mixer section. A remote channel (default 16, configurable) carries the
  full Standard Mapping. On the 909 channel CC 71/74/75 keep their Standard meaning.
- **Wheels and pedal**: pitch bend ±2 semitones by default (±12 in the menu), mod wheel and
  aftertouch assignable to a target (cutoff by default), sustain pedal CC 64 holds the
  gate, CC 120/123 clears a section. These act even with remote control switched off.
- **Velocity**: accent threshold at velocity 100 by default; optional continuous velocity.
  Very high notes fold down by octaves instead of going silent.
- **MIDI Learn**: in the standalone/Live PA, bind a controller CC or note/pad to a panel
  control; in the plugin, right-click a knob or fader and choose Learn. Bindings capture the
  exact channel, use soft takeover so values don't jump, persist (in the plugin state, in
  the standalone/Live profile), and can be removed one by one or cleared. The Studio (707,
  per-machine FX racks, bitcrusher, reverb) and the mode are plugin host parameters, so the
  DAW automates them like any other knob; parameter IDs are append-only.
- **Clock**: standalone and Live PA follow or send MIDI Clock; two instances sync over
  MIDI, and Live PA's two instances are locked internally.

### Controllers: library, scanner and map generator

205 controller maps ship in [`controllers/`](../controllers/README.md), one JSON per device
with source credit, license and confidence. The standalone and Live PA recognize a connected
device by port name, download its map from this repository (SHA-256 checked, cached offline)
and apply it per source and instance; unknown devices fall back to generic + Learn. The
plugin cannot see which device sent a message (VST3 events carry no origin), so there you
pick the map manually in Options > Controller; it is embedded in the plugin state and
reopens offline, and actions with no plugin equivalent are listed as having no function
there. Precedence everywhere: Learn > map > Standard Mapping/aliases, exact channel, soft
takeover, ~5 ms smoothing. The **device scanner** (Options > Controller) lists connected
devices and their map state, tests a found map control by control, and — for an unknown
device or a misbehaving map — opens a guided generator: move each control when asked and it
writes a validated map file, saved in the instance/profile and exportable/importable in any
app. Nothing is uploaded; offering a generated map to the public library is your move.
Format and rules: [docs/controllers.md](controllers.md).

## 6. Send notes to track and MIDI export

**Send notes to track** (plugin Options menu) streams the loaded song's notes to the DAW
while the host transport plays, so you can record them into clips and edit. The status line
always says what is happening: waiting for the host Play, panel preview suppressing sending
(press the DAW's Play, not the panel preview), no song loaded, or how many notes are
prepared/sending. It covers 303-1, 303-2, 808 and 909; the 707/sampler send no notes.
Live sending carries notes only; **MIDI export** writes a type-1 `.mid` with per-machine
tracks, velocities (accent = 127, slide = legato overlap), CC automation, tempo and markers
(the sampler track is empty).

## 7. Catalog and radio

11,508 songs and 845 mods, classified by style from song metadata, file names, folders,
named packs, identical-file propagation and mod identity — never from tempo alone. Radio
draws by style (Hard Techno including schranz, Trance, Acid, House, Drum & Bass, Electro,
Goa/Psytrance, Hip-Hop, Dub, Detroit, Melodic, Ambient, Hardcore, Techno family, All),
deduplicated by file hash so copies don't weigh double, and never repeating the open song.
If a drawn song's mod fails to load, the standard kit loads instead and playing continues.
Collections: [rb-songs](https://github.com/esaaraujo-lab/rb-songs) and
[rb-mods](https://github.com/esaaraujo-lab/rb-mods), forks of pingw33n's originals.

## 8. Installing

From [Releases](https://github.com/esaaraujo-lab/Open-Reborn-338/releases): macOS `.dmg`
(Apple silicon / Intel), Windows NSIS installer (x64 / ARM64), Linux tarballs/AppImages and
the Linux plugin tarball. Standalone, Live PA and the five VST3 plugins ship together.
Builds are ad-hoc signed (macOS, not notarized) and unsigned (Windows): first launch needs
Privacy & Security > Open Anyway on macOS, SmartScreen > More info > Run anyway on Windows.
If the Windows app exits silently on an Intel GPU, set `WGPU_BACKEND=dx12`.

## 9. Known issues

- Plugin editor can intermittently panic in some headless hosts (texture lifetime in the
  editor stack); reopening the editor in a DAW recovers.
- 707/sampler: no live or exported notes yet.
- VST3 only — no AU (Logic), AAX (Pro Tools), LV2 or ReWire.
- Mod panel art is drawn as-is; no higher-resolution theme sets.

## 10. Credits

OpenRB-338 by **pingw33n** (engine, UI, formats, original site, rb-songs/rb-mods
collections); continuation by **Black Tie (Elton Matic)**; nice-plug and egui frameworks;
Mixxx as behavioural reference (reimplemented, no code copied); DW-303 by mo0kid audited as
reference only. Full credits in the [README](../README.md#credits). ReBirth RB-338 is a
trademark of Reason Studios; this project is not affiliated with or endorsed by them or by
Roland. GPL-3.0-only.
