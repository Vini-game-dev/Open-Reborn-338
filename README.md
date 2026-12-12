<p align="center">
  <img src="assets/readme/logo.webp" alt="Open Reborn 338" width="378">
</p>

<div align="center">

# Open Reborn 338

**The open continuation of [OpenRB-338](https://github.com/pingw33n/OpenRB-338)**

[Project page](https://esaaraujo-lab.github.io/Open-Reborn-338/) ·
[Web app](https://esaaraujo-lab.github.io/Open-Reborn-338/web/) ·
[Live PA](https://esaaraujo-lab.github.io/Open-Reborn-338/live/) ·
[Download](https://github.com/esaaraujo-lab/Open-Reborn-338/releases)

</div>

Open Reborn 338 is a reimplementation and continuation of ReBirth RB-338, the 1997 software
synth with two TB-303 bass lines, a TR-808 and a TR-909 — rebuilt for today's macOS, Windows
and Linux, in the browser, and as a VST3 instrument suite for your DAW. The continuation is
developed by **Black Tie (Elton Matic)** on top of the original OpenRB-338 by **pingw33n**,
to which it owes its audio engine, UI and file formats (see [Credits](#credits)).

This repository is the public, English-language home of the project: the complete source,
the project and engineering manuals, and the branched skill library the project is developed
with.

## The machines

- **RBR 303** ×2 — the two bass lines, with accent, slide and the original filter behaviour.
- **RBR 808** and **RBR 909** — the drum machines, with per-voice level, pan and tuning.
- **RBR 707** — a PCM-style drum machine row with loadable samples per lane. In the Classic
  skin there is no 707 row and no horizontal FX strip; in Classic Modern the 707 sits between
  the second 303 and the 808; in Modern it sits below the 909. The sampler also ships as its
  own single plugin, **Reborn 3-M4T1C**.
- Mixer, delay, distortion, PCF and compressor, pattern and song mode, shuffle, recording,
  and audio export of the loop to WAV, FLAC or Ogg Vorbis.

The engine was rebuilt from ReBirth 2.01 to the bit: a song's exported loop equals the
original's "Export Loop as Audio File" byte for byte, tested on thousands of songs and mods.
Songs open from ReBirth 2.x (`.rbs` 4.0–4.2) and 1.x, and saved RBS 4.2 files open in the
original. Mods (`.rbm`) play with their drum samples and startup sound; the standard kit is
built in, so no file of the original program is needed.

## The apps

- **Standalone** for macOS, Windows and Linux, with a scalable vector panel in three skins
  (Classic, Classic Modern, Modern), MIDI Clock master/slave, the Standard MIDI Mapping,
  MIDI Learn, and live playing (below).
- **Live PA** — a live-performance app with two complete instances side by side, each side a
  full instrument, locked to the same tempo and sync. There is no DJ mode: it is built for
  playing the instruments live, together with the running patterns. In the browser it runs
  without MIDI (Web MIDI is not available there); the native app is where controllers and
  keyboards connect.
- **Web app** — the full instrument in the browser, with the song/mod catalog and radio.
- **VST3 suite** — the full rack plus focused one-machine singles (303, 808, 909, sampler),
  same engine, one installer. The rack has the Mix plus 26 aux outputs besides it (4
  per-device and 22 drum outputs). Singles are the way to give each machine its own DAW track.
  Each single opens with its own compact transport strip (preview play/stop, tempo, shuffle,
  mode) over the one machine — no rack leftovers.
- **`orb` CLI** — render a song's loop to audio far faster than real time, inspect songs
  (also as JSON), convert songs to/from editable JSON, and recrypt/unpack/pack mods.

## Playing live

The plugin, standalone and Live PA share the same live-playing behaviour, where it fits each
app:

- A new single plugin is born ready for the keyboard: Note mode, omni channel.
- Section channels accept the standard knobs of that machine plus the usual aliases
  (CC 71 resonance, CC 74 cutoff, CC 75 decay on a 303 section; CC 7 level, CC 10 pan on the
  mixer section), sustain pedal (CC 64), mod wheel and aftertouch assignable (cutoff by
  default), pitch bend (±2 semitones by default, ±12 optional).
- While a song plays, a held note on a 303 section transposes its pattern (±24 semitones);
  release returns to the written pitch. Drums and the other 303 are untouched.
- **MIDI Learn in the plugin**: right-click a knob or fader, choose Learn, move a controller
  CC — the binding is captured on its exact channel, with soft takeover, and saved in the
  plugin state. The Studio (707 patterns and knobs, per-machine FX racks, bitcrusher,
  reverb) and the Song/Latch/Gate/Note mode are host parameters too, so the DAW can automate
  them; parameter IDs are append-only, old projects load exactly as saved.
- **Send notes to track** streams the playing song's notes out of the plugin into your DAW
  while the host transport runs, with a visible status line. It covers 303-1, 303-2, 808 and
  909; the 707/sampler send no notes. In Ableton, use one single per track — the rack
  collapses to one clip; Reaper separates by channel. MIDI export writes a type-1 `.mid`
  with notes, velocities, CC automation, tempo and markers per machine (the sampler track
  in the export is empty).

## Controllers

A library of **205 controller maps** (old and new hardware) lives in
[`controllers/`](controllers/README.md), one JSON file per device with its source credit,
license and confidence. The standalone and Live PA recognize a connected device by its port
name, download its map from this repository (hash-checked, cached for offline use) and apply
it; an unknown device falls back to the generic path and MIDI Learn. In the plugin — where
the host hides which device sent a message — you pick the map manually in
Options > Controller, and it is embedded in the plugin state so the project reopens offline.
Precedence is always Learn > map > Standard Mapping, with soft takeover so a knob never
jumps. A built-in **device scanner** lists what is connected, tests a found map control by
control, and if the device is unknown or the map misbehaves, a guided generator walks you
through moving each control and produces a map file you can import anywhere and save in the
instance. Maps are data converted from credited sources (Mixxx, Ardour, manufacturer MIDI
charts, community maps); no foreign code is copied. Details: [docs/controllers.md](docs/controllers.md).

## Catalog and radio

The web app and Live PA browse a catalog of **11,508 songs** and **845 mods** from the
community collections (forks of pingw33n's originals: [rb-songs](https://github.com/esaaraujo-lab/rb-songs)
and [rb-mods](https://github.com/esaaraujo-lab/rb-mods)), classified by style. Radio mode
draws songs by style — Hard Techno (including schranz), Trance, Acid, House, Drum & Bass,
Electro, Goa/Psytrance, Hip-Hop, Dub, Detroit, Melodic and more — deduplicated so copies of
the same song don't weigh double. If a song's mod can't load, radio falls back to the
standard kit and keeps playing.

## Download

Installers and archives are on the [Releases](https://github.com/esaaraujo-lab/Open-Reborn-338/releases)
page: macOS `.dmg` (Apple silicon and Intel), Windows NSIS installer (x64 and ARM64), Linux
tarballs/AppImages and the Linux plugin tarball — standalone, Live PA and the five VST3
plugins together. The binaries are not notarized (macOS) / not signed (Windows), so the
first start needs your permission: macOS System Settings > Privacy & Security > Open Anyway;
Windows SmartScreen > More info > Run anyway.

Mods from the community collections work as they are. Other mods need one step first:
`orb mod recrypt` re-encrypts a mod's samples with the part of the key Reborn carries, so you
don't need the original CD file around (see `orb help mod`).

## Documentation

- [Project manual](docs/project-manual.md) — what it is, the apps, live MIDI, Send notes,
  radio, compatibility, known issues.
- [Engineering manual](docs/engineering-manual.md) — architecture, crates, engine rules,
  gates, building and testing on Linux/macOS/Windows, contributing.
- [Skill library](skills/README.md) — the branched skills this project is developed with:
  master, development/engineering, QC, Reborn AI, music creation, Roland references.
- [Building](docs/building.md), [plugin guide](docs/plugin_usage.md),
  [Standard MIDI Mapping](docs/standard_midi_mapping.md), [web](docs/web.md).

## Known issues

- The plugin editor can intermittently panic in some headless hosts (a texture-lifetime bug
  in the editor stack); in a DAW, reopening the editor recovers.
- The 707/sampler send no live or exported notes yet (see Playing live).
- macOS builds are ad-hoc signed, not notarized; Windows builds are unsigned.
- No ReWire, no AU/AAX/LV2 — VST3 only. No AIFF export (use WAV, FLAC or Ogg).

## Credits

- **[OpenRB-338](https://github.com/pingw33n/OpenRB-338) by pingw33n** — the original
  project this is a direct fork and continuation of: the audio engine, the UI, the file
  formats, and the original site. Collections [rb-songs](https://github.com/pingw33n/rb-songs)
  and [rb-mods](https://github.com/pingw33n/rb-mods) are also pingw33n's; this project uses
  forks of them with added Black Tie mods and demos.
- **Black Tie (Elton Matic)** — the continuation: RBR 707 and sampler, three skins, Live PA,
  the VST3 suite and singles, live playing, Send notes/MIDI export, catalog and radio,
  installers, and this documentation/skill library.
- **[nice-plug](https://github.com/robbert-vdh/nice-plug)** (and nice-plug-egui) — the plugin
  framework. **[egui](https://github.com/emilk/egui)** / eframe / egui-wgpu — the UI.
  [egui-baseview](https://github.com/pingw33n/egui-baseview) fork by pingw33n and vendored
  [raw-window-metal](vendor/raw-window-metal) (rust-windowing) carry small fixes documented
  in [docs/plugin.md](docs/plugin.md).
- **Mixxx** — behavioural reference only for live-performance ideas (sync, learn, library);
  reimplemented in Rust, no Mixxx code copied. Controller map data is converted from Mixxx,
  Ardour and open-audiovisual mapping data, manufacturer MIDI charts and community maps —
  each map in [`controllers/maps/`](controllers/maps) carries its own source, license and
  confidence; the BCD3000 Traktor variant comes from srDomoKun's map (via
  heritagelive/BCD3000TRAKTOR).
- **DW-303 by mo0kid** — audited as a circuit-modelled 303 reference; not part of the
  current engine.
- Rust ecosystem: cpal, midir, clap, serde, resvg, symphonia, rubato, rtrb, ureq, flacenc,
  vorbis_rs, wasm-bindgen and the rest of `Cargo.lock`, each under its own license.
- Steinberg's ASIO SDK under the GPLv3 option of its license
  ([third_party/asiosdk](third_party/asiosdk/README.md)); ASIO is a trademark of Steinberg.
- Panel labels are outlines of the Inter typeface (SIL Open Font License 1.1).

ReBirth RB-338 is a trademark of Propellerhead Software (now Reason Studios). This project
is not affiliated with or endorsed by them, nor by Roland. The built-in standard kit holds
ReBirth's own drum samples and panel pictures (see [assets/README.md](assets/README.md)).

## License

Free software under the [GNU General Public License v3.0](LICENSE) (GPL-3.0-only).
Copyright (C) 2026 Black Tie and the OpenRB-338 authors (pingw33n).
