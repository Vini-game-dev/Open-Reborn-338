# ReBirth RB-338 1.1.0 — standalone, VST2 and VST3

Complete documentation of the three 1.1.0 builds sent by Elton on
December 10, 2026, gathered from the binaries (without installing or
running anything), plus the research on the Reborn-338 modern skin for
the requested interface swap. Nothing here was run: everything came
from `unzip -l`, `Info.plist`, `file`, `strings` and
`moduleinfo.json`. Where something could not be verified from the
binaries or the code, it is marked **unverified**.

Date of the investigation: December 11, 2026 (early morning, UTC-3).

## 0. Summary

- The three files are **ReBirth RB-338 1.1.0**, Propellerhead's
  classic ReBirth (1997) reimplemented in **C++ with JUCE 8.0.13**.
  They are **not** the Rust Reborn-338 builds: different code,
  different plugin format, different bundle id.
- There are three builds of the same program: standalone `.app`,
  VST2 plugin `.vst` and VST3 plugin `.vst3`. The engine, the
  interface and the MIDI functions are the same in all three; only
  the wrapper changes (JUCE standalone, VST2 wrapper, VST3 wrapper).
- The interface is the classic one, drawn in code (JUCE, with no
  image asset in the bundle). There is no skin system in 1.1.0.
- The Reborn-338 modern skin exists and is reusable **in part**:
  642 SVG files + TSV layout tables, but the renderer is Rust/egui
  code. Taking the skin to 1.1.0 requires rewriting the renderer in
  C++ on JUCE's SVG parser — and requires the 1.1.0 JUCE source code,
  which is in neither GitHub nor the zips (binaries only). See
  section 10.
- The complete MIDI inventory of 1.1.0 is in section 6. It is the
  basis for porting the MIDI functions to Reborn-338.

## 1. Identifying the files

Files received in `~/workspace/user/files/`:

| File | Size | Zip MD5 |
|---|---|---|
| `ReBirth_RB-338.app_0_cxwt.zip` | 12,470,632 bytes | `14ebcef3ae2f374b19992cbb56b14639` |
| `ReBirth_RB-338.vst_1_3gz7.zip` | 12,086,743 bytes | `03cc57a4cda5ef0deb1e92068df65e21` |
| `ReBirth_RB-338.vst3_2_b1sg.zip` | 12,196,525 bytes | `83e342bb39c19bee83b1f937e0b9b9e9` |
| `ReBirth_RB-338_3_7e2a.zip` | 12,471,513 bytes | `4510e65428813252e304344ae8702892` |

The fourth zip (`ReBirth_RB-338_3_7e2a.zip`, sent at 01:47) is a
**resend of the same `.app`**: the binary inside it has the same MD5
as the first (`da5dd8540a65ce88c51b5ee4166ee00f`). It is not a
different build.

Extracted binaries (in `/tmp/rb338-check/`):

| Build | Binary | Size | MD5 |
|---|---|---|---|
| Standalone | `ReBirth RB-338.app/Contents/MacOS/ReBirth RB-338` | 27,412,288 | `da5dd8540a65ce88c51b5ee4166ee00f` |
| VST2 | `ReBirth RB-338.vst/Contents/MacOS/ReBirth RB-338` | 26,389,744 | `5ce32cc027b66f3974c7db36eb5b72c3` |
| VST3 | `ReBirth RB-338.vst3/Contents/MacOS/ReBirth RB-338` | 26,698,800 | `1d00654ebdc57c854621de9ba646fba8` |

All three are **universal Mach-O 64-bit binaries with 2
architectures: x86_64 and arm64**. Dates in the zip: binaries from
October 11, 2026, 23:08–23:09; `Info.plist` from October 11, 2026,
22:10. In other words, builds from about 2 months before this
documentation.

Identity (the same in all three `Info.plist` files):

- `CFBundleName` / `CFBundleDisplayName`: `ReBirth RB-338`
- `CFBundleIdentifier`: `com.propellerhead.rebirthrb338`
- `CFBundleShortVersionString` / `CFBundleVersion`: `1.1.0`
- `CFBundleSignature`: `ReBi`
- `CFBundleExecutable`: `ReBirth RB-338`
- `NSHighResolutionCapable`: `true`
- `CFBundleIconFile`: empty (no icon in the bundle — see section 7)
- `NSHumanReadableCopyright`: empty

## 2. What 1.1.0 is (it is not the Rust Reborn)

1.1.0 is an implementation in **C++ with JUCE 8.0.13**
(`juce_version_8_0_13`, `JUCE v8.0.13` in the strings of all three
binaries). It is not Reborn-338 (Rust, `orb-*` crates): it is
another project, the classic ReBirth reimplemented on JUCE.

Evidence in the binaries:

- Its own C++ namespaces: `rb` (engine), `rb7`
  (window/session/mods), `rb10` (MIDI import/export, pattern
  devices), `rbmm` (mod building), `rbp` (preferences), `rbsa`
  (standalone application).
- Engine classes: `rb::Song` (`render64`), `rb::Tb303`,
  `rb::Tr808`, `rb::Tr909`, `rb::Mix`, `rb::Pcf`, `rb::Comp`,
  `rb::Dist`, `rb::FilterVoice`, `rb::PitchedVoice`,
  `rb::EngineShared`, `rb::MidiExport`, `rb::MidiImport`,
  `rb10::PatternDev<Tb303Dev/Tr808Dev/Tr909Dev>`,
  `rb10::k303Filter`, `rb10::k808SdTone`, `rb10::k909Attack`.
- UI/session: `rb7::SongWin`, `rb7::ModFile`, `rb7::ModList`,
  `rb7::ModPack`, `rb7::Session`, `rb7::CompDev`, `rb7::DistDev`,
  `rb7::MixXDev`, `rb7::SmfFile`, `rbp::Prefs`,
  `rbsa::RbController`, `rbsa::RbSongWindow`, `rbsa::SystemFontLook`.
- Mods: `rbmm::Project`, `rbmm::Slot`, `rbmm::build`,
  `rbmm::fillFromFolder`, `rbmm::canUseCdKeys`, `rbmm::to44100`
  (resamples to 44,100 Hz).
- Marks of the original: `(c)1997 Propellerhead Software, all rights
  reserved`, `ReBirth RB-338 2.0 key data`, `RB20FUL.DAT`,
  `Demo.rbs`, `Welcome to ReBirth 2.0`.
- Linked macOS frameworks (framework names in the strings):
  Accelerate, AppKit, ApplicationServices, AudioToolbox, Cocoa,
  CoreAudio, CoreAudioKit, CoreFoundation, CoreGraphics, CoreImage,
  CoreMIDI, CoreServices, CoreText, CoreVideo, DiscRecording,
  Foundation, IOKit, ImageIO, Metal, MetalKit, QuartzCore, Security,
  WebKit.

## 3. Bundle structure

The three `Info.plist` files are **identical** except
`CFBundlePackageType` (`APPL` in the standalone, `BNDL` in the
plugins).

### 3.1 Standalone `ReBirth RB-338.app`

```
ReBirth RB-338.app/
  Contents/
    Info.plist            (3,361 bytes)
    PkgInfo               ("APPL????")
    MacOS/ReBirth RB-338  (27,412,288 bytes, universal)
    Resources/
      RecentFilesMenuTemplate.nib   (only file; JUCE recents-menu artifact)
    _CodeSignature/CodeResources    (2,476 bytes)
```

### 3.2 VST2 plugin `ReBirth RB-338.vst`

```
ReBirth RB-338.vst/
  Contents/
    Info.plist            (3,361 bytes, same as the .app's)
    PkgInfo               ("BNDL????")
    MacOS/ReBirth RB-338  (26,389,744 bytes, universal)
    _CodeSignature/CodeResources    (2,200 bytes)
```

No `Resources` folder. The wrapper is JUCE VST2
(`JuceVSTWrapper`, `VSTPluginMain`, `_VSTPluginMain`,
`pluginEntryPoint`, `Vst2::AEffect`).

### 3.3 VST3 plugin `ReBirth RB-338.vst3`

```
ReBirth RB-338.vst3/
  Contents/
    Info.plist            (3,361 bytes, same as the .app's)
    PkgInfo               ("BNDL????")
    MacOS/ReBirth RB-338  (26,698,800 bytes, universal)
    Resources/
      moduleinfo.json     (1,034 bytes)
    _CodeSignature/CodeResources    (2,452 bytes)
```

The wrapper is JUCE VST3 (`JuceVST3Component`,
`JuceVST3EditController`, `Steinberg::IPluginFactory`,
`GetPluginFactory`). `moduleinfo.json` (full content):

```json
{
  "Name": "ReBirth RB-338",
  "Version": "1.1.0",
  "Factory Info": {
    "Vendor": "Propellerhead",
    "URL": "",
    "E-Mail": "",
    "Flags": { "Unicode": true, "Classes Discardable": false,
               "Component Non Discardable": false }
  },
  "Classes": [
    { "CID": "ABCDEF019182FAEB50726F7052623338",
      "Category": "Audio Module Class",
      "Name": "ReBirth RB-338", "Vendor": "Propellerhead",
      "Version": "1.1.0", "SDKVersion": "VST 3.8.0",
      "Sub Categories": ["Instrument"], "Class Flags": 2,
      "Cardinality": 2147483647, "Snapshots": [] },
    { "CID": "ABCDEF011234ABCD50726F7052623338",
      "Category": "Component Controller Class",
      "Name": "ReBirth RB-338", "Vendor": "Propellerhead",
      "Version": "1.1.0", "SDKVersion": "VST 3.8.0",
      "Sub Categories": ["Instrument"], "Class Flags": 2,
      "Cardinality": 2147483647, "Snapshots": [] }
  ]
}
```

In other words: VST3 SDK 3.8.0, one instrument class + one
controller class, no snapshots. Audio parameters exposed to the
host: the `juce::AudioParameterFloat/Int/Bool/Choice` symbols are
present (304 occurrences of `AudioParameter*` in the VST3 strings)
and parameter names (`tune`, `cutoff`, `envmod`, `decay`, `accent`,
`level`, `tempo`) appear as strings. **Unverified**: the exact list
of parameters and their IDs — that would require inspecting the
running `AudioProcessor` or the source code.

### 3.4 Document types (all three bundles)

`CFBundleDocumentTypes` (identical in all three):

| Type | Role | UTI |
|---|---|---|
| ReBirth Song | Editor (Owner) | `com.propellerhead.rebirthrb338.song` |
| ReBirth Mod | Viewer (Owner) | `com.propellerhead.rebirthrb338.mod` |
| MIDI File | Viewer (Alternate) | `public.midi-audio` |

`UTExportedTypeDeclarations`:

- Song: extension `.rbs`, OSType `TSSQ`, conforms to
  `public.data`, `public.content`.
- Mod: extension `.rbm`, OSType `RBM `, conforms to `public.data`.

## 4. File formats

- **`.rbs` (ReBirth Song)**: song format. The app is `Owner` and
  editor. There is a `Demo.rbs` referenced in the binary (an
  embedded demo song, or one expected in the installation).
- **`.rbm` (ReBirth Mod)**: mod format. The app is `Owner` and
  viewer; mods live in the `Mods` folder inside the ReBirth folder
  (`ModList::scan`, `ModFile::open/parse/scanChunks`,
  `ModFile::keysFrom(Rb20Ful)`).
- **Key data 2.0 / `RB20FUL.DAT`**: the program needs the key data
  from the ReBirth RB-338 2.0 CD. Strings: `This file holds no
  ReBirth RB-338 2.0 key data`, `Locate the ReBirth RB-338 2.0 CD
  image (.bin / .iso) or RB20FUL.DAT`, `The ReBirth CD
  (RB20FUL.DAT) was not found`, `The ReBirth CD (RB20FUL.DAT) could
  not be read`. `RbController::firstSetup` asks for the CD or the
  DAT on first run.
- **`.mid` / `.midi` / `.rmi`**: Standard MIDI File, import and
  export (filters `*.mid`, `*.midi`, `*.rmi` in the strings). See
  section 6.
- **Audio export**: `Export Loop as AIFF File`, `Export Loop as
  Wave File`, `Export Loop as Audio File` (`rbExportLoop`,
  `ExportPage`, `Bars left to render`, `Export audio as:`).
  Output formats: AIFF and WAV. **Unverified**: the export sample
  rates and bit depth.
- **Tempo**: 20 to 500 BPM (help text: "The range is 20 to 500
  bpm (80 to 160 is a 'normal' range of tempos)"). Error messages:
  `The MIDI file changes tempo; the song keeps … BPM throughout.`
  and `The MIDI file counts in SMPTE time; it is read at 120 BPM.`

## 5. Audio

- Audio output via JUCE `AudioDeviceManager` + CoreAudio
  (`CoreAudioIODevice`, `CoreAudioIODeviceType`,
  `AudioIODeviceCombiner`). The standalone has JUCE's audio device
  selector (`AudioDeviceSelectorComponent`,
  `AudioDeviceSettingsPanel` with sample rate, buffer size, inputs
  and outputs) and the `StandalonePluginHolder`
  (`juce::AudioProcessorPlayer`).
- Mod samples are resampled to 44,100 Hz (`rbmm::to44100`).
  **Unverified**: the engine's internal rate and the
  rates/buffers offered in the selector (they depend on the device).
- Rendering: `rb::Song::render64` (64-bit render), `rb::Tb303`,
  `rb::Tr808`, `rb::Tr909` with `render`. Loop export with progress
  (`Bars left to render`).
- Audio preferences (strings from the Preferences dialog):
  `Audio Driver`, `Driver Type:`, `Play ahead: 70ms`, `Under-runs:`
  (counter), `Fast response` / `Less CPU`, `Adjust Sync: 999ms`.
  Exact buffer/latency values **unverified** (they are UI labels,
  not measurements).
- First run: `RbController::firstSetup` shows `Welcome to
  ReBirth 2.0` and offers the **Benchmark Test** (`Run Benchmark
  Test...`, menu 110) to measure the computer's performance.
- **ReWire**: no support. The only 2 occurrences of `ReWire` in the
  strings are alert texts: `You must enable ReBirth channels in
  Cubase VST:s ReWire panel before starting ReBirth.` In other
  words, the program only knows how to warn when ReWire is not set
  up in Cubase; there is no ReWire implementation in the binary.

## 6. MIDI — complete inventory

This section is the inventory of 1.1.0's MIDI functions, gathered
from the strings of all three binaries + the embedded help text.
The MIDI Learn, export and import functions exist **in all three
builds**: the strings `MIDI Control ID` (6 occurrences),
`Export MIDI as` (2), `MidiImportPage` (440), `MidiExportPage`
(1170), `Quick Setup` (6) and `Sync to MIDI Clock` (8) appear in
equal numbers in the `.vst` and the `.vst3`. On macOS it uses
CoreMIDI (`CoreMIDI.framework`, `MIDIInputPortCreateWithProtocol`,
`juce::MidiInput/MidiOutput`, `MidiMessageCollector`).

### 6.1 Sync to MIDI Clock

- Menu/action **400**: `Sync to MIDI Clock=400?103000;`.
- Embedded help, section `t32`: "When this is activated, ReBirth
  RB-338 will synchronize its playback to incoming MIDI Clock."
  "When synchronized to MIDI Clock, the tempo is determined by the
  other device or application, the tempo on the ReBirth transport
  bar is of no relevance."
- Clock source: the **Sync Input** setting in Preferences. Help
  text: "To decide which MIDI source to synchronize to, open the
  Preferences dialog and use the Sync Input setting." There is also
  the `Adjust Sync: 999ms` setting in the Preferences dialog.
- Sync LED: "This 'LED' indicates incoming MIDI sync. It blinks
  red on the downbeat and green on all other beats. Use this as an
  indication that the master device (the one transmitting the MIDI
  Clock messages) is actually started and the MIDI setup is done
  correctly." (help text, Sync section).
- Related error: `Failed opening MIDI input. No MIDI will be
  available. Please select another MIDI port or re-check your MIDI
  interface installation.`

### 6.2 MIDI mapping (MIDI Learn / Quick Setup)

- **Quick Setup** dialog (embedded help, section `t53`): "This
  dialog is used for 'mapping' incoming MIDI Controller messages to
  controls on the ReBirth front panel, in Quick Setup mode."
- Dialog fields (strings): `Remote MIDI Control`,
  `MIDI Control ID:`, `Received MIDI Control ID to Learn:`.
- Rule (alert 22 in the binary): "Please make sure that each
  ReBirth knob only appears once in the dialog, and that no two
  knobs use the same MIDI Control ID." In other words: **one MIDI
  Control ID per knob, no repeats**.
- Remote MIDI Control preferences (dialog strings):
  `MIDI Channel`, `Use ReBirth's Standard Mapping`,
  `Use Quick Mapping`, `Edit...`. In other words, there are two
  mapping modes — ReBirth's Standard Mapping and Quick Mapping
  (editable through the Quick Setup dialog) — and the MIDI channel
  choice.
- **Unverified**: the exact list of mappable controls, the format
  in which the mapping is saved (preferences file? per song?), and
  whether the mapping applies to notes (Note On/Off) or only to
  Control Change. The help text speaks of "MIDI Controller
  messages", and the field is "MIDI Control ID".

### 6.3 MIDI inputs, outputs and settings

Labels present in the binary (standalone and plugins):

- `MIDI Input`, `MIDI Out`, `Host MIDI input`, `MIDI Channel`,
  `Active MIDI inputs:`, `No MIDI inputs available`,
  `Audio/MIDI Settings...`, `MIDI Input` (in the Preferences
  dialog, next to `Input` and `Sync to MIDI Clock`).
- `Host MIDI input` appears in the plugin binary next to
  `Separate Outputs` / `Cascade Outputs` (audio output modes),
  `Name in the Mod` and `Current patterns` — it is a plugin setting
  label. **Unverified**: the exact function of this setting (its
  position in the strings suggests a host MIDI input source in the
  plugin, but the behavior was not verified without running it).
- Legacy errors about **OMS (Open MIDI System) 2.0** — legacy text,
  **not** a current function on modern macOS:
  - Alert 64: `ReBirth RB-338 requires OMS (Open MIDI System)
    version 2.0 or later. Continuing without MIDI...`
  - Alert 65: `An error occured while initializing OMS (Open MIDI
    System). Continuing without MIDI...`
  - OMS was classic Mac OS's MIDI system (1990s). On current macOS
    the program uses CoreMIDI; these alerts are text inherited from
    the original and do not describe the MIDI path used today.

### 6.4 Received-MIDI indicator LED

- Embedded help, section `t59` ("MIDI"): "This 'LED' lights up to
  indicate incoming MIDI messages. It reacts on all MIDI messages
  except System Exclusive. Use this as a visual indication that
  your MIDI setup is done correctly."
- In other words: the LED (on the transport panel, artwork
  `12041.jpg` — see section 7) lights up on **any received MIDI
  message except SysEx**. It is an activity indicator, not a clock
  one (the sync LED is a different one, see 6.1).

### 6.5 MIDI export

- Label `Export MIDI as:` and text `Export MIDI.` (menu function).
- Code: `rbExportMidi(RbProcessor)`
  (`__Z12rbExportMidiR11RbProcessor`) and the `MidiExportPage` UI
  page (with checkboxes and text fields — `MidiExportPage` with
  `Check` and `TextEditor`).
- Engine: `rb::MidiExport` (`MidiExport::Rec` with `drum`, `tbOn`,
  `tbOff`, `tbVel`, `meta`, `chunk`; `MidiExport::Track` with `cc`,
  `on`, `off`, `bend`).
- Output formats: `.mid` / `.midi` / `.rmi` (filters `*.mid`,
  `*.midi`, `*.rmi` in the strings).
- **Unverified**: what exactly is exported (which tracks, whether
  it includes knob automation as CC, whether it includes
  tempo/shuffle) — `MidiExport::Track` with `cc/on/off/bend`
  suggests notes, CCs and pitch bend per track, but the details
  were not verified.

### 6.6 MIDI import

- Code: `rbImportMidi(Component, RbProcessor, File, ...)`
  (`__Z12rbImportMidiPN4juce9ComponentER11RbProcessorRKNS_4FileEbNSt3__18functionIFvPN2rb7SongWinEEEE`)
  and the `MidiImportPage` UI page (with `MidiImportOptions`,
  numeric fields).
- Engine: `rb10::MidiImport` (`plan`, `track`, `drums`,
  `patterns`, `readTrak`, `writeTrak`, `tuneKnob`, `fmtBpm`,
  `defaultTargets`, `find`, `cat`, `put32`) over `rb7::SmfFile`
  (Standard MIDI File).
- Input formats: `.mid` / `.midi` / `.rmi`.
- Tempo behavior (error/warning strings):
  - `The MIDI file changes tempo; the song keeps … BPM throughout.`
  - `The MIDI file counts in SMPTE time; it is read at 120 BPM.`
  - `The MIDI file … BPM is outside ReBirth's 20..500 BPM; the song
    uses … BPM.`
- **Unverified**: how the MIDI tracks are distributed among
  303/808/909, how the patterns are generated, and what
  `MidiImportOptions` offers exactly.

### 6.7 Computer keyboard (not MIDI)

- Menu/action **401**: `Program Synth from Keyboard#F=401?103010;`.
- Help, section `t33`: "When this is activated, the computer
  keyboard is used to program the synthesizer that currently has
  the focus." And: "When this is activated, the computer keyboard
  is used for selecting Patterns."
- In other words: the computer keyboard plays/programs the focused
  synthesizer and switches patterns. **It is not MIDI input** — it
  is a computer-keyboard mode, distinct from the MIDI functions
  above.
- The focus bar (`Focus Bar`) moves by clicking a section or with
  the keyboard arrows.

### 6.8 What does NOT exist in 1.1.0

- **Radio**: there is no radio function in 1.1.0. The only
  occurrences of "radio" in the strings of all three binaries are
  `NSAccessibilityRadioButtonRole` (4 occurrences: AppKit's "radio
  button" accessibility role, a macOS UI element). There is no
  radio, streaming, or network audio reception.
- **ReWire**: only the two alert texts about the Cubase VST ReWire
  panel (see section 5). No implementation.
- **Triggering notes by MIDI**: there is no evidence in the
  strings that received MIDI notes play the instruments (MIDI input
  serves clock sync, section 6.1, and control mapping, section
  6.2). **Unverified** — definitive confirmation would require
  running the program or reading the source.

## 7. Classic interface

### 7.1 Menus (strings with IDs, format `label=ID?map;`)

File (100–110):

| Item | ID | Shortcut |
|---|---|---|
| New | 100 | N |
| Open... | 101 | O |
| Close | 102 | W |
| Save | 103 | S |
| Save As... | 104 | — |
| Song Information... | 105 | I |
| Export Loop as AIFF File... | 106 | — |
| Export Loop as Wave File... | 107 | — |
| Export Loop as Audio File... | 108 | — |
| Run Benchmark Test... | 110 | — |

Edit (301–323): Cut (X), Copy (C), Paste (V), Paste Replace,
Clear, Initialize Loop from Pattern Mode, Initialize Song from
Pattern Mode, Copy Touched Controls to Loop (L), Copy Touched
Controls to Song (T), Shift Pattern Left (J), Shift Pattern Right
(K), Shift Drum Left, Shift Drum Right, Transpose..., Randomize
Pattern, Randomize Accents etc. (R), Randomize Drum, Randomize
Pitches, Alter Pattern (Y), Alter Drum, Alter Pitches, Alter
Accents etc. (U), Vintage ReBirth Synth Sound.

Options/Mod/MIDI (400–404): Sync to MIDI Clock (400), Program Synth
from Keyboard (401, F), Select Mod... (403, M), Update Mod List
(404).

Help (98, 500–505): Contents (98), Go to the Propellerhead
Homepage... (500), Download ReBirth Songs... (502), Download
ReBirth Mods... (503), ReBirth Tech Info and Support... (504),
Order ReBirth Now... (505).

The windows are `rbsa::RbSongWindow` (with `RackConstrainer`) and
`rb7::SongWin`. The panel includes: Transport Panel (with shuffle
and Bar Display), two TB-303s, TR-808, TR-909, PCF, Dist
(Distortion), Comp (Compressor), Delay sections, Mixer (channels
with fader, pan, send, level), Master Section, Mod List / Mod
Selector, Focus Bar. The exact section names are in the embedded
help (148 sections, see 7.2).

### 7.2 Embedded help (148 HTML sections)

The binary carries complete embedded HTML help (sections
`t10`–`t146` and others, 148 `<section>` elements counted in the
strings), including the Panel Reference for each control (Cutoff,
Decay, Env. Mod, Accent, Flam, Pan, Fader, Feedback, Ratio, etc.),
the MIDI sections (t32 Sync to MIDI Clock, t33 Program Synth from
Keyboard, t53 Quick Setup, t56 Transport Panel, t59 MIDI, t60
Sync), the file sections (t10 Export Loop as Audio File, t42
Download ReBirth Songs, t43 Download ReBirth Mods) and the mod
sections (Mod List, Mod Selector). The text is the original ReBirth
2.0 manual's, with references to Windows 95 and DirectX preserved
(e.g.: "If you use DirectX under Windows 95, you will normally be
able to trim the buffer sizes down to between 40 and 90
milliseconds").

### 7.3 How the GUI is drawn (no image assets)

- **There are no image assets in the bundles.** The only file in
  the `.app`'s `Resources` is `RecentFilesMenuTemplate.nib`; the
  `.vst` has no `Resources`; the `.vst3` has only
  `moduleinfo.json`. There is no `.png`, `.jpg`, `.icns` or `.svg`
  in the bundles (`CFBundleIconFile` empty).
- In the binary there is **1** occurrence of the PNG signature (the
  4×8 spacer embedded in base64 in the help HTML:
  `iVBORw0KGgoAAAANSUhEUgAAAAQAAAAICAIAAABRUclS...`) and 4
  occurrences of `<svg` (JUCE internal strings, not assets). The
  2,131 occurrences of the `FF D8 FF` bytes are false positives
  (byte sequences in code/data, not JPEGs).
- The GUI is drawn **in code**, with its own JUCE components and
  its own LookAndFeel: `rbsa::SystemFontLook` (subclass of
  `juce::LookAndFeel_V4`), `juce::LowLevelGraphicsSoftwareRenderer`
  / `CoreGraphics Renderer`, `juce::Component`, `juce::Graphics`.
- The binary references the original artwork by **numbered names**
  (`12041.jpg — Tempo LED and MIDI-in LED`, `12057.jpg — Transport
  background`, `12060.jpg — Mixer channel background`,
  `12062.jpg — Wood side panel`, `12500.jpg — 303 panel
  background`, `12501.jpg — 303 white keys and step buttons`,
  `12505.jpg — 303 LEDs`, `12507.jpg — 303 knobs`, etc.). These are
  the original ReBirth 2.0 bitmap names, listed as a name table in
  the binary; the `.jpg` files themselves are **not** in the bundle
  (the artwork is redrawn in code or embedded some other way —
  **unverified** which of the two).
- There is no skin/theme system at all in 1.1.0: the only
  occurrences of "theme" are
  `AppleInterfaceThemeChangedNotification` (a macOS notification)
  and the `juce::LookAndFeel_V2/V3/V4` classes. There is no "skin",
  "modern" or "nova" as a program function.

## 8. URLs and download menus

URLs present in the binaries (strings):

| URL | Used by |
|---|---|
| `http://www.propellerheads.se` | Go to the Propellerhead Homepage... (500) |
| `http://www.propellerheads.se/songs/` | Download ReBirth Songs... (502) |
| `http://www.propellerheads.se/mods/` | Download ReBirth Mods... (503) |
| `http://www.propellerheads.se/rbtech/` | ReBirth Tech Info and Support... (504) |
| `http://www.propellerheads.se/shop/` | Order ReBirth Now... (505) |
| `ftp.propellerheads.se` | no visible associated path in the strings |

Menu behavior (help text + alerts):

- `Download ReBirth Songs...` / `Download ReBirth Mods...` open
  the browser on the Propellerhead site (`/songs/` and `/mods/`).
  The Propellerhead site (the company is gone; the domain is no
  longer Propellerhead's today) is dead for this purpose — the
  links are from 1997/2.0 and do **not** point to any current
  repository.
- After the download, the program warns to put the file in the
  Mods folder: alert 30 (`Your Internet browser will now download
  the Mod file. Make sure it's placed in your Mods folder. Then
  quit the browser.`), alert 31 (`Make sure the Mod file (.rbm) is
  now in your Mods folder. If not, move it there.`), alert 38
  (`The Mod file could not be found. Please reinstall it into the
  Mods folder.`), alert 40 (`This is a Mod file. Put in the Mods
  folder in your ReBirth folder.`).
- If the song uses a missing mod: alert 28/29 (`This song was made
  using the "…" Mod that can't be found in your Mods folder.` with
  Cancel / Standard / Download buttons).
- **Unverified**: whether the menus open the system browser or an
  internal browser (the binary links WebKit, but the exact path
  was not verified).

## 9. Differences among the three builds

| Aspect | Standalone `.app` | VST2 `.vst` | VST3 `.vst3` |
|---|---|---|---|
| Type | Application | VST2 plugin | VST3 plugin |
| Wrapper | `RbStandaloneApp`, `StandalonePluginHolder` | `JuceVSTWrapper`, `VSTPluginMain` | `JuceVST3Component`, `JuceVST3EditController`, `GetPluginFactory` |
| Entry | JUCE standalone `main` | `VSTPluginMain` | `GetPluginFactory` |
| Own audio | Yes (AudioDeviceManager, device selector) | No (uses the host) | No (uses the host) |
| Resources | `RecentFilesMenuTemplate.nib` | none | `moduleinfo.json` |
| Strings | 196,522 lines | 190,561 lines | 192,851 lines |
| Strings only in it | 13,304 (vs VST3) | 10,412 (vs VST3) | 11,422 (vs app) |

The engine, the UI, the help and the MIDI functions are the same in
all three (the MIDI Learn, export/import and sync strings appear in
equal numbers in all three binaries; the string-count differences
are the wrapper code). The VST3 is the only one with
`moduleinfo.json` (VST SDK 3.8.0). The VST2 is the only one with
JUCE's VST2 wrapper (`AEffect`, `pluginEntryPoint`).

## 10. The Reborn-338 modern skin (research in the repo)

### 10.1 What `skin::svg::modern` is

In Reborn-338 (Rust, `crates/orb-ui/src/skin/`, task-266,
`docs/ui_spec.md` section 22), a skin is a look for the main
window's panel. It provides a `Layout` (panel size, controls with
the ids all skins share, focus areas, strips and hit areas) and a
renderer (`Skin::paint`) that draws the panel state (`Frame`). A
single controller (`controller.rs`) runs all input over the current
skin's layout; the skin has no input code — it can move controls,
add some and not have others.

There are **three** skins, all on the same generic SVG renderer
(`SvgSkin`, `crates/orb-ui/src/skin/svg.rs`):

| Skin (function) | Layout table | Parts | Panel | Description |
|---|---|---|---|---|
| `modern()` | `assets/ui/layout.tsv` (879 lines) | embedded `assets/ui` | 624×740 | The fork's modern skin: unification — the sampler row with the 707 look, the 909 with the 909 look, the two 303s with the 303 look, all at once; the 808 row stays the modern row. 5 rows: 303-1, 303-2, 808, 909, 707/sampler + effects strip at the top. |
| `classic()` | `assets/ui/classic.tsv` (429 lines) | embedded `assets/ui-classic` | 624×510 | **The upstream OpenRB-338 modern panel, Reborn-branded**: the upstream layout exactly, with no horizontal effects strip and no sampler row. |
| `classic_modern()` | `assets/ui/classic-modern.tsv` (581 lines) | `assets/ui` (modern) | 624×625 | The classic layout with our skin: the classic places + a 707 row last, below the 909 (303-1, 303-2, 808, 909, 707), drawn with the modern parts. |

Important detail for Elton's request ("take the openrb-338 skin,
the modern skin"): in the repo, **the upstream OpenRB-338 modern
skin is `classic()`** — "the upstream OpenRB-338's modern panel,
Reborn-branded" (`svg.rs`, `settings.rs`). `modern()` is the Reborn
fork's own skin (the unification, with sampler and FX strip). Both
exist; which one to take to 1.1.0 is Elton's decision (see 10.4).

### 10.2 What the skin is made of (reusable assets?)

- **SVG parts**: `assets/ui/` has 642 `.svg` files (648 entries in
  the directory, with `README.md` and others);
  `assets/ui-classic/` has 257 `.svg`. They are ordinary SVG files
  (vector), with `viewBox` — `PartSet` reads the rectangle and the
  bleed from the `viewBox` (`crates/orb-ui/src/art.rs`,
  `PartSet::from_svgs`).
- **Layout tables**: TSV (`layout.tsv`, `classic.tsv`,
  `classic-modern.tsv`) with columns `id, section, kind, part, x,
  y, w, h, params`. The renderer knows no part by name: everything
  comes from the table or from the set's naming rules
  (`assets/ui/README.md`): `on/off`, `rest/pressed`, `lit` states,
  values `0..n`; a knob is `<part>_body` + `<part>_pointer` rotated
  about the center; a fader is the track + `<family>handle`; a
  display is `<prefix>0..9,<blank>`; a meter maps state 0..=10 via
  `map=`.
- **Embedding**: `crates/orb-ui/build.rs` embeds every SVG from
  `assets/ui` and `assets/ui-classic` into the binary (`PARTS` /
  `PARTS_CLASSIC` in `parts_gen.rs`, via `include_bytes` per file).
  The art generator is the `orb-ui-art` crate (which also keeps the
  sections and the layout in step with the tests).
- **The renderer's own colors**: only the mod name in the window
  (the `ink` color and `font` size come from the table).
- **Selection**: the default skin is the modern one (`app.rs`:
  `skin: crate::skin::svg::modern()`; `settings.rs`:
  `Theme::Modern` is the default). The user switches in **View >
  Classic / Classic Modern / Modern** (task-267; `menu.rs` lines
  2865–2867) and the choice is saved in `settings.rs` (`Theme`:
  `Modern` / `Classic` / `ClassicModern`). There is a crossfade
  between skins (`skin::fade`, task-268) and a per-row focus mode
  (`SvgSkin::focused_skin` — the classic, bitmap one does not
  focus; the SVG one does).
- **Coverage test**: `svg.rs` has tests ensuring every part named
  by a table exists in its part set.

### 10.3 The real state of the `skin-nova` feature

- `crates/orb-ui/Cargo.toml` line 30: `skin-nova = []` — an
  **empty feature, with no code**.
- `docs/building.md` (build flags table, ~line 793): `skin-nova` |
  the new skin | **not yet: declared, wired when the feature
  lands**.
- CI (`ci.yml`, `experimental` job) builds and tests with
  `--features rack-modular,skin-nova,fx-dedicado,vst-host`, but the
  flag changes nothing today: with all flags off the build behaves
  like the stable one ("old rack, old skin").
- In other words: **the "new skin" as a feature does not exist** —
  what exists are the three SVG skins above (`modern`, `classic`,
  `classic_modern`), which already work and are already selectable.
  `skin-nova` is a placeholder for a future fourth skin, with no
  content. Do not confuse them: the modern skin Elton asked for is
  already in the repo as `svg::classic` (upstream) / `svg::modern`
  (fork).

### 10.4 Honest assessment: taking the skin to 1.1.0 (JUCE C++)

**What is reusable:**

- The **SVG assets** (`assets/ui/*.svg`,
  `assets/ui-classic/*.svg`) are ordinary vector files and can be
  loaded by JUCE: JUCE has an SVG parser
  (`juce::Drawable::createFromSVG`, `juce::SVGParser`). The TSV
  tables are also ordinary data and can be read by any program.
- The state naming rules (`on/off`, `rest/pressed`, `lit`,
  `<part>_body`/`_pointer`, `<prefix><digit>`) are documented in
  `svg.rs` and in `assets/ui/README.md` — they can be
  reimplemented.

**What is NOT reusable:**

- The **renderer** (`SvgSkin::paint`, `paint_control`,
  `paint_display`, `paint_mark`, `paint_mod_view`, the
  `paint_over` crossfade) is Rust code on egui (`egui::Ui`,
  `egui::Painter`, `TextureHandle`, `Color32`, `Image`). It would
  have to be rewritten in C++ on JUCE (`juce::Graphics`,
  `juce::Drawable`, pointer rotation, opacity).
- The **model** the renderer draws (`Panel`, `Frame`, `pressed`,
  `lit`, `hidden`, `logo_t`, `mod_name`, `splash`) is the Rust
  model of `orb-ui`/`orb-player` — the control ids (`tb303_1.tune`,
  `tr808.bd_level`, `pattern1.steps`...) are the fork's, not
  1.1.0's. 1.1.0 has its own controls and its own JUCE component
  hierarchy; connecting the two models is integration work, not
  just drawing.
- The repo's skins have **5 rows** (with 707/sampler and FX strip)
  or the upstream layout (624×510, no sampler or FX); 1.1.0's panel
  is the classic ReBirth 2.0 one (two 303s, 808, 909, PCF, Dist,
  Comp, Delay, mixer, master). The control positions do not match
  1:1 — the table would need adapting (a new TSV) or the upstream
  layout accepting.
- The repo's classic skin (`classic`) uses redrawn vector SVG
  parts; 1.1.0 today uses its own artwork (the original's numbered
  `.jpg` names, redrawn in code). Swapping the artwork means
  swapping the whole LookAndFeel (`SystemFontLook` and the custom
  components), not just the colors.

**Main blocker:** 1.1.0's JUCE source code is **not available** —
it is in neither Elton's GitHub nor the zips (binaries only).
Without the source, there is no way to swap 1.1.0's interface: a
binary cannot be re-edited to change its skin. The real options
are:

1. **Get the 1.1.0 source** (the C++/JUCE project these builds came
   from) and then implement the skin in it — porting work for the
   SVG renderer + adapting the layout table to 1.1.0's controls.
2. **Apply the skin in Reborn-338** (where there is source): the
   modern skin already exists and is already selectable there
   (`View > Classic / Modern`). This does not change 1.1.0, but it
   delivers the requested interface in Elton's product.
3. **Nothing to do in the 1.1.0 binary**: extracting the list of
   functions, menus, formats and URLs (this document) is already
   the most the binary allows — enough to reimplement in Reborn,
   not to modify 1.1.0.

## 11. Blockers and unverified items

- **1.1.0 source missing**: without the JUCE source code, no fix
  or skin swap can be applied to 1.1.0. Only Reborn-338 (Rust,
  with source in the repo) can receive the fixes.
- **Radio**: it does not exist in 1.1.0 (see 6.8). If Elton wants
  radio in Reborn, he needs to say what "radio" means to him (a
  stream receiver? an internal pattern radio? something else) —
  there is no reference in 1.1.0 to copy.
- **Mod downloads**: 1.1.0's menus point to
  `http://www.propellerheads.se/mods/` and `/songs/`, which are
  dead. For Reborn, Elton still needs to say which repository/URL
  holds his mods.
- **Unverified from the binaries** (would require running the
  program or reading the source): the exact list of VST3
  parameters and their IDs; audio selector and export
  rates/buffers; what MIDI export includes per track; how MIDI
  import distributes tracks and generates patterns; the exact
  function of the `Host MIDI input` setting in the plugin; whether
  received MIDI notes play the instruments; whether the download
  menus open the system browser or an internal WebKit; how the
  numbered `.jpg` artwork is used by the renderer (redrawn in code
  vs. embedded bitmap).

## 12. Method and references

- Files: `~/workspace/user/files/ReBirth_RB-338.app_0_cxwt.zip`,
  `ReBirth_RB-338.vst_1_3gz7.zip`,
  `ReBirth_RB-338.vst3_2_b1sg.zip`, `ReBirth_RB-338_3_7e2a.zip`
  (resend of the `.app`, same MD5).
- Extracted in `/tmp/rb338-check/` (and `/tmp/rb338-check4/` for
  the fourth zip). Nothing was installed or run.
- Tools: `unzip -l`, `plistlib` (full Info.plist), `file`
  (universal Mach-O x86_64+arm64), `strings` (app: 196,522 lines;
  vst: 190,561; vst3: 192,851), `md5sum`, direct reading of
  `moduleinfo.json`.
- Repo code (skin): `crates/orb-ui/src/skin/mod.rs`,
  `crates/orb-ui/src/skin/svg.rs`,
  `crates/orb-ui/src/skin/table.rs`, `crates/orb-ui/src/art.rs`,
  `crates/orb-ui/build.rs`, `crates/orb-ui/src/app.rs`,
  `crates/orb-ui/src/settings.rs`, `crates/orb-ui/src/menu.rs`,
  `crates/orb-ui/Cargo.toml` (line 30), `docs/building.md` (build
  flags table), `assets/ui/` (642 SVG, `layout.tsv` 879 lines),
  `assets/ui-classic/` (257 SVG, `classic.tsv` 429 lines),
  `assets/ui/classic-modern.tsv` (581 lines).
- House rules read before writing: `AGENTS.md` (the repo is
  OpenRB-338; docs in `docs/*.md` are knowledge documents; this
  file was created without a commit, as the task required).
