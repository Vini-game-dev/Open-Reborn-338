# Roadmap — Open Reborn 338

Current state: complete instrument (RBR 303×2, 808, 909, 707/sampler), three skins,
standalone + Live PA + web app + VST3 suite (rack + singles), live playing with transpose,
Send notes to track and MIDI export, catalog of 11,508 songs / 845 mods with style radio,
installers for macOS, Windows and Linux. Engine renders byte-identical to ReBirth 2.01
with new features inactive.

## Next

- Live PA / standalone MIDI parity hardening: source-aware routing per instrument,
  MIDI Learn that always fires and persists, continuous tempo/phase lock between the
  two Live PA instances, playing live over running patterns in both instances.
- Plugin live playing, next phase: MIDI Learn in the plugin, more host parameters
  (append-only IDs), mode as a host parameter, pattern selection by Program Change.
- Controller map library: hosted maps + index, device recognized and map downloaded,
  new controllers without program changes.
- 707/sampler note output (live and MIDI export).
- Signing: macOS notarization and Windows signing decisions.
- Editor texture-lifetime panic in headless hosts: root-cause and fix.

## Rules that shape the roadmap

- No DJ mode or anything resembling it; Live PA is live performance.
- Live features land in every app where they fit (plugin, standalone, Live PA), through
  shared code paths, tested on Linux.
- Compatibility first: saved songs open in stock ReBirth; corpus stays byte-identical
  with new features off.

See the [engineering manual](docs/engineering-manual.md) and the
[skill library](skills/README.md).
