# Open-source plugins today — state of the art and reading for Reborn 338

Research created on 2026-12-11 15:29 -03: *"How is open-source plugin development done these days?"* — in the context of improving our plugin to play live with a MIDI keyboard and knobs, like any virtual instrument.

**Our stack at the date:** Rust + nice-plug 0.4.2 (community fork of nih-plug), **VST3 only** (CLAP removed by an earlier decision), egui editor, rack + singles suite, live MIDI output on a single "Note Output" bus, GitHub releases (ad-hoc Mac dmg without notarization, unsigned Windows NSIS, Linux tar/AppImage), and Pages.

**How to use this skill:** before deciding a new format, framework/UI switch, MIDI Learn, CI validator, or release signing, read the matching section and check the source. This skill is **map and synthesis**, not implementation: what our plugin does today is in `skills/reborn-vst3-suite/SKILL.md` and `skills/reborn-midi/SKILL.md`; gates and process in `skills/reborn-qc-gates/SKILL.md`, `skills/reborn-deploy/SKILL.md`, `skills/reborn-github-actions/SKILL.md`, and `skills/skill-master-desenvolvimento/SKILL.md`; paid lessons in `skills/reborn-erros-acertos/SKILL.md` (§4, E-VST-*); Roland machine behavior in `skills/plugin-tb-303/SKILL.md`, `skills/plugin-tr-808/SKILL.md`, `skills/plugin-tr-909/SKILL.md`, `skills/plugin-tr-707/SKILL.md`, and `skills/roland-manuals/SKILL.md`.

**Source caveat:** the most complete framework/format comparison found is from a competing framework maker (Sonore/Sonorie, launched Oct/2026) — useful as a map, **interested** in its conclusions. The central claims were crossed with official pages/GitHub where possible. Below, **[Fact]** = supported by the cited source; **[Inference]** = our reading for Reborn. Prices, versions, and DAW support change: re-check at the source before spending money or promising compatibility.

---

## 1. Dominant frameworks and trade-offs

| Framework | Language | License | Formats | Built-in UI | State |
|---|---|---|---|---|---|
| **JUCE** | C++17 | AGPLv3 or commercial (Starter free up to US$ 20k/year revenue; Indie/Pro paid above) | VST3, AUv2, AUv3, AAX, LV2, standalone; CLAP only via a third-party extension (`clap-juce-extensions`) | Own Components + WebView since JUCE 8 | Incumbent, largest ecosystem |
| **iPlug2** | C++17 | zlib-like, permissive, free closed use | Native CLAP, VST3, AUv2, AUv3, AAX, WAM, standalone (VST2 only for old licenses) | IGraphics (NanoVG/Skia), optional WebView, HTML/CSS and SwiftUI examples | Active, no versioned releases (follow the repo); Linux emerging/not consolidated |
| **DPF (DISTRHO)** | C++11 | ISC | LADSPA, DSSI, LV2, VST2, VST3, CLAP + JACK standalone; no AAX; AU in progress since 2024 | DGL (OpenGL/Cairo/Vulkan), WebView, Dear ImGui via DPF-Widgets | Active, no release tags; born from Linux audio |
| **nih-plug → nice-plug** | Rust | ISC; nice-plug replaced nih-plug's GPLv3 VST3 bindings with MIT/Apache-2.0 | VST3 + CLAP + standalone; **no AU, AAX, or LV2** | egui and iced adapters; third-party vizia-plug and nice-plug-slint | nih-plug in maintenance mode since May/2026, pointing to the nice-plug fork (0.4.2, still labeled **experimental**) |
| **Direct CLAP + clap-wrapper** | C (MIT headers) + C++ in the wrapper | MIT | You write CLAP; the wrapper projects to VST3, AUv2, AUv3, AAX, standalone, and WebAssembly | None — UI is the author's job | Active; recent releases added AAX and AUv3 |
| **Direct VST3 SDK** | C++ | **MIT since VST 3.8 (Oct/2025)**, no agreement to sign | VST3 only (AU requires Apple's SDK separately) | Optional VSTGUI (BSD) | Official Steinberg |
| **CPLUG** | C99 | Public domain/MIT (except format headers) | VST3, AUv2, CLAP, standalone | None ("bring your own") | Small, minimal binaries; niche |

Sources: comparison (interested) https://sonore.dev/blog/audio-plugin-frameworks-compared/ · iPlug2 https://iPlug2.github.io/ · DPF https://raw.githubusercontent.com/DISTRHO/DPF/main/README.md · nice-plug https://fastly-app.crates.io/crates/nice-plug and https://codeberg.org/Sekwah/nice-plug · clap-wrapper https://github.com/free-audio/clap-wrapper/releases · VST3 MIT https://steinbergmedia.github.io/vst3_dev_portal/pages/VST+3+Licensing/VST3+License.html · CPLUG https://github.com/Tremus/CPLUG · JUCE https://en.wikipedia.org/wiki/JUCE

**[Inference]** JUCE is the de facto standard for commercial cross-platform products (ecosystem, AAX/AUv3/mobile), paid in license or copyleft. iPlug2 is the most complete permissive alternative in formats on Apple/Windows desktop. DPF is the Linux/LV2-first choice. Rust (nice-plug) is viable and active, but with narrow format coverage and an experimental label — **the risk is not the DSP, it is host/format coverage and fork maturity**. None of that, alone, justifies rewriting Reborn in C++: the gain would have to be named (AU/AAX/LV2) and weighed against losing the bit-exact Rust engine and the egui base already proven in hosts.

---

## 2. Formats and adoption today

- **[Fact] VST3** reaches more DAWs (Cubase, Ableton Live, FL Studio, Studio One, Bitwig, REAPER), but **not** Logic Pro or Pro Tools. SDK MIT since Oct/2025, no fee and no agreement. https://sonore.dev/blog/plugin-formats-clap-vst3-au-aax-lv2/
- **[Fact] CLAP** (MIT, Bitwig + u-he, 2022) loads in stable release in MultitrackStudio, Bitwig 4.3+, Qtractor, REAPER 6.71+, **FL Studio 2024+**, and Studio One Pro 7.0+. It does **not** load in Cubase/Nuendo, **Ableton Live**, Logic Pro, Pro Tools, Ardour, or Renoise (Oct/2026 picture in the source). Cited catalog: ~1,230 CLAP plugins vs. ~13,370 VST3. Technical advantages: per-note modulation/expression, host thread-pool, stable C ABI. Same source above.
- **[Fact] AUv2** is what Logic/GarageBand/MainStage load on Mac (Apple: "maintenance mode", not deprecated). **AUv3** is an app extension, mandatory on Logic iPad/iOS and recommended for new development; on macOS desktop, AUv2 remains the practical path. https://truce.audio/docs/formats/au/
- **[Fact] LV2** (ISC) is the base of Linux audio (Ardour, Carla, Qtractor, LMMS, Zrythm, Audacity); REAPER loads LV2 on all platforms since 6.24; Bitwig does not load LV2. https://en.wikipedia.org/wiki/LV2
- **[Fact] AAX** Pro Tools only; requires Avid license/approval + PACE/iLok signing on every build.
- **[Fact] WAM 2.0/web** is the plugin standard for browser DAWs (AudioWorklet), API still alpha since 2023 in the source; WebCLAP experimental. **A web DAW does not load native VST3** — that is why our plugin test used a local VST3 host (E-VST-20).
- **[Fact] VST2** has not been licensable for new products since Oct/2018.

**"Complete" open-source desktop matrix in 2026 [example + inference]:** Surge XT ships Windows: standalone + CLAP + VST3; universal macOS: standalone + AU + CLAP + VST3; Linux: standalone + CLAP + LV2 + VST3 (https://surge-synth-team.org/surge-xt/nightly/). In other words: VST3 everywhere, CLAP everywhere, AU Mac only, LV2 Linux only, standalone as a bonus; AAX and AUv3/iOS stay out of the typical open-source set (approval/signing and packaging cost).

**Reading for us [inference]:** VST3-only reaches the main target (Ableton) and also FL/Cubase/Studio One/Bitwig/REAPER — removing CLAP does **not exclude** Bitwig/REAPER/FL, it only gives up CLAP features and the audience that prefers it. The real exclusions are **Logic/GarageBand (AU) and Pro Tools (AAX)**, and AU is exactly what nice-plug does not generate. If AU ever becomes a requirement, the documented routes are clap-wrapper from a CLAP core (reintroducing CLAP) or a C++ framework (JUCE/iPlug2) — there is no AU path inside nice-plug today. CLAP back is "cheap to export, expensive to support": one more format to validate, package, and support in hosts. A product decision, not a quality prerequisite.

---

## 3. UI: toolkits and trends

- **[Fact] JUCE GUI:** mature Components; since JUCE 8, WebView as an alternative (WKWebView/WebView2/WebKitGTK). https://mediacoding.dev/library/build-plugin-uis-with-juce-webview
- **[Fact] egui:** pure-Rust immediate-mode, logical points × `pixels_per_point` (DPI), pre-1.0 with breaking changes between versions; limited accessibility vs native/web, with the Rust ecosystem converging on AccessKit (egui via eframe). https://rust.codeguides.io/desktop-gui/egui/ · https://goldstrikearch.github.io/rust-gui-desktop-ecosystem-state/
- **[Fact] vizia:** declarative/reactive, Skia, baseview backend designed for plugins (vizia-plug). https://codeberg.org/Sekwah/vizia-plug
- **[Fact] iced:** Elm architecture, wgpu/tiny-skia, pre-1.0; accessibility is the weak point (no AccessKit on the main line in the sources). https://goldstrikearch.github.io/rust-gui-desktop-ecosystem-state/
- **[Fact] WebView (choc/JUCE/DPF/iPlug2):** HTML/CSS/JS UI with a bridge to the DSP is a strong trend (choc: single-header ISC, embedded Edge on Windows). Documented costs: starts a browser engine per instance (slow, memory), keyboard focus can be captured by the page (space does not reach the transport), missing runtime = blank window with no fallback, never emit from the audio thread (meters via a timer on the message thread). https://github.com/Tracktion/choc · https://mediacoding.dev/library/build-plugin-uis-with-juce-webview
- **[Fact] baseview** (Rust plugin window): abstracts winapi/cocoa/xcb, host child window, DPI/scale factor with fallback where the platform does not report a precise scale.

**Cross-cutting risks [inference]:** (1) **UI thread** — the editor lives on the host's message thread; communication with the audio thread must be lock-free/atomics and never block on it (webview adds one more async bridge); (2) **resize/DPI** — hosts negotiate size/scale differently per format/OS, and a logical-points toolkit depends on the correct scale factor (error = shifted clicks/blurry text); (3) **accessibility** — webview inherits ARIA (best), egui/vizia depend on AccessKit + labeling widgets, iced behind, JUCE consolidated; (4) **trend** — two winning routes: native GPU UI (Skia/wgpu) for performance/identity and WebView for iteration speed/complex layout; immediate-mode (egui/ImGui) dominates tools and utilities.

**Reading for us:** egui is coherent with the stack and with the existing vector art (`skills/reborn-ui-arte/SKILL.md`); the points to watch are pre-1.0 breaking changes (pin the version, update with gates), accessibility (label what can be labeled, AccessKit when the path is ready), and the baseview/child-window layer as a sensitive point (the E-VST-20 texture panic lives on that border). Switching to webview only with a named gain — and paying keyboard focus, per-instance memory, and the async bridge.

---

## 4. Live MIDI in a virtual instrument (the heart of the request)

### 4.1 Keyboard on the 303: velocity→accent, legato→slide

- **[Fact]** There is no single threshold: JC-303 (Open303 open-source clone) records accent at velocity **≥100** and slide when playing the second note with the first held (legato). https://midilab.co/docs/dsp/jc303/
- **[Fact]** TT-303 uses default velocity **≥65** = accent, adjustable threshold in presets **65/80/100/120** (Devil Fish MIDI input convention): velocity ≥ threshold = accent, overlap of different pitches = slide, **last note wins** in a stack of up to ten notes, re-triggering the same sounding key is ignored, CC64 keeps the gate open; Slide knob **0–300 ms**. https://timtechlor.de/docs/TT-303_manual.html
- **[Fact]** The 303 slide is a pitch transition in ~fixed **~60 ms** time, independent of the interval, **without re-triggering the envelope** (gate stays open, filter decay continues); acid recipes on generic synths converge on legato glide of **50–100 ms** only on overlapped notes. https://sampledmusicblog.com/article/303-acid-sound-explained

**Proposal for us:** binary accent with adjustable threshold (default 100; presets 65/80/100/120 — covers light and heavy keyboards) + optional continuous velocity→cutoff/volume layer below the threshold; slide only on legato, default ~60 ms adjustable (e.g. 10–300 ms), no envelope re-trigger; last-note-priority stack returning to the previous note when the last is released.

### 4.2 Pitch bend, mod wheel, aftertouch, sustain

- **[Fact]** MIDI/GM standard: bend **±2 semitones**, changeable via RPN 0 (CC101=0, CC100=0, CC6=semitones); ±12 is common in guitar-type patches; ±48 is the MPE default. JC-303 breaks the standard: fixed **±12** bend and mod wheel (CC1) driving the first assignable modulable knob, with the on-screen knob following the wheel. https://midilab.co/docs/dsp/jc303/
- **[Fact]** CC1 is conventionally vibrato or filter sweep; CC64 is sustain (0–63 off, 64–127 on). https://inputconfig.com/tools/midi-cc
- **[Fact]** Surge XT treats velocity, release velocity, poly/channel aftertouch, bend, modwheel, breath, expression, sustain, and timbre (MPE) as modulation sources routable to any parameter.

**Proposal for us:** configurable bend ±2 (GM default) / ±12 (acid performance mode), respecting RPN 0 if the host passes it; mod wheel default → cutoff or env-mod, assignable; channel aftertouch → cutoff/env-mod with adjustable amount and a subtle/off default (cheap keyboards fire AT by accident); CC64 holds the 303 gate; poly AT accepted and treated as channel AT in mono.

### 4.3 Program change, transpose, channels, mono/poly

- **[Fact — critical for VST3]** VST3 does not deliver raw MIDI Program Change like VST2: preset switching belongs to the host, via the plugin's program list; hosts handle it inconsistently and there are reports of PC not reaching the plugin. https://forum.juce.com/t/midi-program-change-broken-solved/32266 · https://forum.juce.com/t/midi-program-change-forwarding-for-vst3/47161
- **[Fact]** JC-303: pattern transpose **−24 to +24 semitones**; sequencer notes go out to the host on channel 1. In GM, **channel 10 is drums** and the note picks the instrument (kick 36, snare 38, clap 39, closed hat 42, open hat 46, crash 49…), velocity = hit strength.

**Proposal for us:** do not depend on PC to switch pattern/preset in the plugin — expose pattern/preset as an **automatable parameter** (the host maps PC/button to it) and accept real PC in the standalone (0–127 → pattern/bank). Performance transpose ±24 per 303 as a non-destructive offset (do not rewrite the pattern). Channels: single = omni or configurable channel (default 1); rack = configurable fixed map (303-1 ch1, 303-2 ch2, drums ch10 with GM map or own channels per machine); omni as an option, never the only one. 303 always mono legato; drums polyphonic per voice with choke (closed cuts open hat).

### 4.4 MIDI Learn for knobs

- **[Fact]** Consolidated UX (Surge XT): **right-click the parameter → "MIDI Learn Parameter…" → move the physical knob**; again aborts; there is "Assign to MIDI CC" and "Clear learned MIDI"; named maps saved, a **default map for new instances**, show/clear current map, and optional **Soft Takeover** (the parameter does not change until the CC equals the current value). https://surge-synth-team.org/surge-xt/manual/main-menu/
- **[Fact]** In the host (Ableton), takeover: **None** (jumps), **Pick-Up** (takes over when crossing the value), **Value Scaling** (converges smoothly); a relative/endless encoder avoids the jump by nature. https://www.ableton.com/en/manual/midi-and-key-remote-control/
- **[Fact]** GM CC conventions: **CC74 cutoff, CC71 resonance, CC72 release, CC73 attack, CC75 decay, CC5 portamento time, CC7 volume, CC10 pan, CC11 expression, CC1 mod wheel, CC64 sustain, CC91 reverb send, CC93 chorus send, CC120 all sound off, CC123 all notes off**. Surge pre-maps macros 1–8 to **CC41–48**.
- **[Fact]** A few ms of CC smoothing avoids zipper noise (TT-303: 5 ms on the main knobs).

**Reading for us [inference]:** two levels coexist and do not replace each other — (a) **host learn** over automatable VST3 parameters (free if every knob is a real parameter; that is where pickup/value scaling and LED/motor feedback normally live, because the host is who talks to the controller) and (b) **internal learn** (right-click) with a map saved in the state + user default, needed in the standalone and for fixed keyboard CC. Plugin MIDI-out feedback for LED/motor is rare in VST3 and risks a loop with Note Output: **do not do it in the plugin**, document the path via the host. Default CC map per machine working without learn (74/71/75/5/1/7/10 + documented free ones for env-mod/accent/tuning), soft takeover on by default in internal learn (the cutoff jump mid-take is the defect felt first), ~5 ms smoothing.

### 4.5 MPE and MIDI 2.0 in 2026

- **[Fact]** MPE (2018, RP-053): one channel per note, per-note bend (default ±48 on member channels, ±2 on the manager), **CC74 = Slide (timbre)**, channel pressure = Press, velocity = Strike, release velocity = Lift; zones via RPN 6. https://midi.community/docs/mpe/
- **[Fact]** MIDI 2.0 ratified in 2020; in 2024 only Logic, Cubase, and MultitrackStudio had DAW support (often behind a preference); the path for plugins is the format owners' MIT open-source MIDI-CI translation library, still under construction. A 2026 synthesis reports Windows 11 with native MIDI 2.0 and automatic 1.0↔2.0 translation, concluding most creators still do not need to do anything. https://midi.org/tag/midi-apis

**Reading for us:** for mono 303 + drum machines, MPE is almost irrelevant (per-note expression presupposes polyphony; in mono, channel bend/pressure/CC74 already are "per note"). The real gain is only **not breaking** with an MPE controller — solved with omni + configurable bend range, without implementing zones. **MIDI 2.0: do not implement now** (the host delivers translated events; 16-bit velocity/32-bit CC do not change binary accent or a cutoff knob). Revisit when Ableton/Bitwig and the Rust ecosystem have a ready path.

---

## 5. Quality, CI, and release

### 5.1 Validators

- **[Fact] pluginval** (Tracktion): cross-platform, GUI or headless, validation in a separate process (a plugin crash does not take the validator down); covers VST/VST3/AU. Typical headless use `./pluginval --strictness-level 5 <plugin>`, exit 0/1 made for CI; strictness 1–10, **5 = generally recognized minimum for host compatibility**; high levels include parameter fuzz and multiple state restores. Options: `--skip-gui-tests`, `--timeout-ms`, `--repeat`, `--randomise`/`--seed`, `--sample-rates`, `--block-sizes`. At strictness ≥5 it also runs the Steinberg validator and, on macOS, auval. There are composite actions `Tracktion/pluginval/validate@v2`. https://github.com/tracktion/pluginval/blob/HEAD/CLAUDE.md
- **[Fact] Steinberg VST3 validator:** loads the plugin and checks it against the spec (factory, classes, buses, block sizes, state); `validator path/plugin.vst3`, `-e` extensive. SDK MIT since 3.8. https://dev.classmethod.jp/en/articles/vst3-ci-using-validator-on-github-actions/
- **[Fact] clap-validator** (free-audio): lifecycle/parameters/state/security, out-of-process, reproducible-seed fuzzer — only enters if CLAP enters. https://mediacoding.dev/library/validate-clap-plugins-with-clap-validator
- **[Fact] auval** is Apple's AU validator (by 4-character codes, system registration) — irrelevant without AU.

**Proposal for us:** pluginval **strictness 5 as a gate** for PR/release on the 3 OSes over rack + each single, fixed seed, `--skip-gui-tests` where headless egui is unstable, **pinned version** (a new test does not redden someone else's PR); **strictness 10 scheduled** weekly given the fuzz cost. Steinberg validator as diagnosis when pluginval fails (isolates spec violation vs. host behavior). This complements — does not replace — the local `vst3-host` harness (E-VST-20) and the owner's Ableton/Mac test, which remains the final routing proof.

### 5.2 CI: matrix, cache, artifacts

- **[Fact]** Mac runners: `macos-15`/`macos-26` = arm64; `macos-15-intel` = last standard Intel, until ~Aug/2027; `macos-latest` is a moving label — releases should pin an explicit label. https://github.com/swellweb/targetbridge/issues/14
- **[Fact]** Matrix pattern: one job per OS, `fail-fast: false`, artifacts per platform; Release on tag, Debug on push/PR (e.g. Dexed). Linux compatibility is a glibc decision: Dexed went back to ubuntu-22.04 "for older glibc"; Surge builds .deb on old Ubuntu to lower the libc requirement.
- **[Fact]** Rust in CI: `Swatinem/rust-cache` first (saves ~/.cargo and `target/` dependencies, excludes workspace crates, sets `CARGO_INCREMENTAL=0`, key by manifests/lock); sccache when many jobs build overlapping graphs. https://9apes.com/blog/speed-up-rust-ci/
- **[Fact]** Reference templates (copy the skeleton, do not adopt): pamplejuce (JUCE: Actions + pluginval + notarization + Azure Trusted Signing + `.pkg` per format), iPlug2OOS (CI/CD + installers + WAM on Pages), DPF (`dpf-makefile-action`: Linux/mac-universal/Windows cross matrix + pluginval job).

**Proposal for us:** pinned, 2027-proof matrix — `ubuntu-22.04` (old glibc runs on more distros), pinned Windows, `macos-15` arm + **universal via x86_64/aarch64 targets + `lipo`** instead of depending on the Intel runner; `fail-fast: false`; rust-cache with shared-key per OS/target and save only on main; final release job downloads artifacts, generates checksums, and publishes. Do not hand-cache the whole `target/`.

### 5.3 Signing and installers

- **[Fact] Mac:** Apple Developer Program = **US$ 99/year**; without it there is no Developer ID and no notarization. Two distinct certificates: `Developer ID Application` (binaries/plugins) and `Developer ID Installer` (`.pkg`). Notarization requires signing on every executable, hardened runtime (`--options runtime`), secure timestamp; CI flow: import `.p12` from secret → sign → `notarytool submit --wait` → `stapler staple` (only on dmg/pkg/app). Without notarization, the common OSS path is ad-hoc + instructing `xattr -dr com.apple.quarantine`. https://melatonin.dev/blog/how-to-code-sign-and-notarize-macos-audio-plugins-in-ci/
- **[Fact] Windows:** Azure Trusted/Artifact Signing ~US$ 9.99/month, but **eligibility is the bottleneck** (US/Canada/EU/UK organizations with history; individuals US/Canada only in the sources) — probably unfeasible for an individual in Brazil. **SignPath Foundation** signs **free for qualified OSS** (OSI license without dual commercial, public repo, verifiable CI build, team MFA, already-released project, published policy); displayed publisher = "SignPath Foundation", key in their HSM, per-release approval. SmartScreen: since 2024 not even EV gives instant reputation — reputation is volume/time; "signed = no warning on day 1" is false. https://seed-lang.com/docs/code-signing/
- **[Fact] Installers:** the job is putting the bundle where the DAW scans (Win `C:\Program Files\Common Files\VST3`; Mac `/Library/Audio/Plug-Ins/VST3`). Inno Setup and NSIS are the free Windows standards; Mac uses `.pkg` (pkgbuild/productbuild), often inside the dmg (Surge: Inno + universal dmg/pkg + deb/rpm). AppImage serves the standalone, not the plugin.

**Reading for us:** today we are ad-hoc/quarantine (Mac) and unsigned (Windows). Mac is an economic owner decision (US$ 99/year buys the end of the right-click/xattr ritual and enables a signed `.pkg`; note: hardened runtime can break unsigned/JIT code — test runtime-loaded mods/samples after enabling it). Windows: the realistic OSS route is SignPath Foundation. Keep NSIS and tar/AppImage; `.pkg` only together with notarization; a simple `.deb` is the highest-value Linux complement after the tar. **Do not promise** that signing eliminates Gatekeeper/SmartScreen on day 1.

### 5.4 OSS release/distribution

- **[Fact]** Stable on GitHub Releases + **nightly per commit** is the big projects' standard (Surge XT, Cardinal via Actions artifacts, ChowDSP, Dexed), with a risk warning.
- **[Fact]** `SHA256SUMS` + GitHub build provenance attestation (Sigstore, `gh attestation verify`) is current, cheap practice.
- **[Fact]** Factory content goes in the installer (presets/wavetables) and user content stays in a separate folder, never overwritten.
- **[Fact]** Versioned web manual alongside the product and/or per-release guide; telemetry: the defensible standard is **no telemetry** and opt-in, inspectable crash reports, without identifiers.

**Proposal for us:** SHA256SUMS + attestation on every release (~zero cost, partly offsets the lack of signing); manual embedded in the plugin (tutorial button, single source in `docs/*.md` — E-VST-19) and the same source on Pages versioned per release; factory (mods/songs) never overwrites the user folder; **no telemetry** — at most a local log + "export diagnostics" attached by hand to an issue; public nightly only with demand (manual draft→release already plays the role).

---

## 6. Notable examples (and each one's lesson)

| Project | License | What it teaches us |
|---|---|---|
| **Surge XT** | GPL-3.0 | Learn reference (right-click, saved/default maps, soft takeover), CC41–48 macros, MPE, complete format matrix, nightly vs. stable, Linux as a glibc/architecture matrix. https://surge-synth-team.org/surge-xt/nightly/ |
| **JC-303 / Open303** | GPLv3 | The direct mirror: ±12 bend, mod wheel→assignable knob, accent ≥100/legato-slide, JSON presets/banks, sequencer sending MIDI ch1 to the host. https://midilab.co/docs/dsp/jc303/ |
| **TT-303** (JSFX) | — | Devil Fish thresholds 65/80/100/120, last-note stack, CC64 gate, 0–300 ms slide, 5 ms smoothing. https://timtechlor.de/docs/TT-303_manual.html |
| **Dexed** | GPL-3.0 | Small/medium OSS **notarizes** on Mac — it is US$ 99/year + CI secrets, not team size; old glibc on Linux. https://github.com/asb2m10/dexed/releases |
| **Cardinal** (DPF) | GPL-3.0 | Many formats from one base — and the price of maintaining them all. VST3-only is a legitimate scope choice. https://raw.githubusercontent.com/DISTRHO/Cardinal/main/README.md |
| **ChowDSP** | GPL-3.0 | Shared release pipeline across products + pluginval in CI + nightlies with installer. https://chowdsp.com/nightly.html |
| **Vital** | GPLv3 (code; free presets under a separate license) | Real open-source with MPE; note content license ≠ code license. https://github.com/mtytel/vital/blob/main/README.md |
| **OB-Xd → OB-Xf** | GPL-3.0 | Preset/state compatibility with the predecessor is part of release quality — analogous to our `.rbs` commitment. |
| **Stochas** | GPL-3.0 | MIDI-out sequencer: pattern switching/mute mappable via live MIDI. |
| **Hydrogen / drumkv1 / Geonkick** | GPL-2.0/3.0 | Pattern drum machine (standalone), LV2 kit sampler, cross-platform VST3/LV2 drum synth. |
| **ADLplug/OPNplug** | mixed (Boost + GPL/LGPL) | Rigorous multi-channel MIDI/GM implementation as a model for taking channel/program seriously. https://github.com/jpcima/ADLplug |

---

## 7. Synthesis for Reborn: where we are and what is worth adopting

**Aligned with the state of the art:** Rust + plugin framework with license-clean bindings (ISC/MIT, no copyleft and no fee); VST3 as the widest-reach desktop format, including the Ableton target; immediate-mode editor coherent with our own art; rack+singles suite with one installer; live MIDI output with visible status (E-VST-18); single-source embedded manual (E-VST-19); GitHub releases with checksums and Pages updated every version.

**Behind / known cost:** no AU (Logic/GarageBand out), no AAX (Pro Tools out), no LV2 (Linux/Ardour ecosystem out), no CLAP extras (per-note modulation/thread-pool), experimental framework/young fork with little-tested macOS upstream, pre-1.0 egui, Mac without notarization and Windows unsigned (quarantine/SmartScreen ritual for every user), and — the request's point — **playing live is not yet "like any virtual instrument"** until keyboard/knobs follow §4's conventions.

**Adopt, in order (without rewriting the plugin):**

- **P0 — play for real:** 303 mono last-note-priority; velocity≥adjustable threshold (default 100; 65/80/100/120) = accent; legato = ~60 ms adjustable slide without re-trigger; bend ±2/±12 (+RPN 0); mod wheel→assignable env-mod/cutoff; CC64 holds the gate; drums on the GM ch10 map with velocity and hat choke; configurable channels + optional omni; ±24 performance transpose; CC120/CC123 and panic.
- **P0 — knobs:** every knob = automatable VST3 parameter (free host learn); default GM CC map (74/71/75/5/1/7/10) without learn; internal right-click learn with saved map + user default, soft takeover on, ~5 ms smoothing; pattern/preset as a parameter (do not depend on Program Change in VST3), PC accepted in the standalone.
- **P0 — measurable quality:** pluginval strictness 5 as a gate (3 OSes, rack+singles, fixed seed, pinned version) + scheduled strictness 10; Steinberg validator as diagnosis; pinned CI matrix (ubuntu-22.04, macos-15 + universal via lipo, rust-cache); SHA256SUMS + provenance attestation on every release.
- **P1 — expressiveness and trust:** aftertouch→cutoff with amount; optional continuous velocity beyond binary accent; Surge-style CC41–48 macros for rack "performance knobs"; MIDI map screen (show/clear); owner decisions: Apple Developer US$ 99/year (notarization) and applying to SignPath Foundation (Windows); simple `.deb` if there is Linux demand.
- **Not now:** full MPE and MIDI 2.0 (only do not break with an MPE controller via omni); LED/motor feedback through the plugin; CLAP/AU/AAX/LV2 without named demand that pays for the support; telemetry; swapping NSIS for Inno without a reason; JUCE/iPlug2/DPF templates as a base (CI skeleton only).

**Decides this research opens (for the owner, not decided here):** D-OSS-1 pay Apple Developer and notarize? · D-OSS-2 apply to SignPath Foundation? · D-OSS-3 any format beyond VST3 (CLAP back? AU via clap-wrapper?) with named demand? · D-OSS-4 live-mode accent threshold and bend default (proposal: 100 and ±2, with ±12 one click away).
