//! Phase 0 (spike) — Reborn 338 as a VST3 host, outside the app.
//!
//! Base: the `vst3-host` crate 0.11.2 (MIT), over `vst3` 0.3.0, as the plan
//! decides (`memory/vst3-plano.md` §5, Phase 0). The spike proves, without
//! touching the rack:
//!
//! 1. scan without loading the DSP (`discover`, only `moduleinfo.json`);
//! 2. safe out-of-process scan (`discover_safe`, the `vst3-host-probe`);
//! 3. load an instrument and render offline at 44.1 kHz in blocks of 64 (`HostedVsti`), with MIDI
//!    and `sampleOffset`;
//! 4. the realtime path (`RealtimeVsti`, `vst3-host`'s `play_realtime`);
//! 5. state (`save_state` / `load_state`) and latency.
//!
//! What this crate does NOT do (Phases 1–4): UI, rack slot, persistence in
//! the `.rbse`, automation. The embedded editor is only proven here up to
//! `has_editor` / `editor_size` (the unattached `createView`); opening the
//! editor in a window needs a display and is Phase 2 work, on Windows and
//! macOS — on this display-less Linux VM there is no way to prove opening.

use std::fmt;
use std::path::{Path, PathBuf};
use std::time::Duration;

use serde::{Deserialize, Serialize};
use vst3_host::audio::AudioBuffers;
use vst3_host::discovery::{ModuleInfo, SafeDiscoveryReport};
use vst3_host::midi::MidiChannel;
use vst3_host::plugin::{Plugin, PluginInfo};
use vst3_host::realtime::{RealtimePluginRunner, RtControl};

pub use vst3_host::midi::MidiChannel as Channel;
pub use vst3_host::midi::NoteId;

/// The engine's rate (`docs/plugin.md` §4): the host runs the VSTi at
/// 44.1 kHz, with no resampling.
pub const SAMPLE_RATE: f64 = 44100.0;

/// The engine's block (`frame/mod.rs`): `[f32; 64]`.
pub const BLOCK_FRAMES: usize = 64;

/// The host error. `vst3-host` already types its own; here only the scan
/// without metadata and the instrument that is not an instrument are added.
#[derive(Debug)]
pub enum Error {
    /// `vst3-host` refused the operation (load, process, state, editor).
    Host(vst3_host::Error),
    /// I/O reading folders or `moduleinfo.json`.
    Io(std::io::Error),
    /// The bundle carries no `moduleinfo.json`, so there is no metadata without loading.
    NoModuleInfo(PathBuf),
    /// The bundle declares no instrument `Audio Module Class` class.
    NotAnInstrument(PathBuf),
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Error::Host(e) => write!(f, "vst3-host: {e}"),
            Error::Io(e) => write!(f, "io: {e}"),
            Error::NoModuleInfo(p) => {
                write!(f, "{}: no moduleinfo.json", p.display())
            }
            Error::NotAnInstrument(p) => {
                write!(f, "{}: no instrument class", p.display())
            }
        }
    }
}

impl std::error::Error for Error {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Error::Host(e) => Some(e),
            Error::Io(e) => Some(e),
            Error::NoModuleInfo(_) | Error::NotAnInstrument(_) => None,
        }
    }
}

impl From<vst3_host::Error> for Error {
    fn from(e: vst3_host::Error) -> Error {
        Error::Host(e)
    }
}

impl From<std::io::Error> for Error {
    fn from(e: std::io::Error) -> Error {
        Error::Io(e)
    }
}

/// The result of this crate's functions.
pub type Result<T> = std::result::Result<T, Error>;

/// An instrument's metadata, read from `moduleinfo.json` without loading
/// the library (Phase 0 checklist 1). `controller_class_id` is `Some` for
/// dual-component plugins (JUCE and most commercial ones): the controller
/// lives in another class and the host must resolve it through
/// `getControllerClassId` + factory + `IConnectionPoint` — never assume it
/// is in the component.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PluginMeta {
    /// The `.vst3` bundle's path.
    pub path: PathBuf,
    /// The instrument class's name.
    pub name: String,
    /// The factory's vendor.
    pub vendor: String,
    /// The instrument class's version.
    pub version: String,
    /// The instrument class's class ID (32 hex, uppercase).
    pub class_id: String,
    /// The declared subcategories (`Instrument`, `Synth`, ...).
    pub sub_categories: Vec<String>,
    /// `true` when `Instrument` is among the subcategories.
    pub is_instrument: bool,
    /// The `Component Controller Class` class's class ID, when there is one.
    pub controller_class_id: Option<String>,
}

impl PluginMeta {
    fn from_module_info(path: &Path, info: &ModuleInfo) -> Option<PluginMeta> {
        let class = info
            .classes
            .iter()
            .find(|c| c.category == "Audio Module Class")?;
        let controller = info
            .classes
            .iter()
            .find(|c| c.category == "Component Controller Class")
            .map(|c| c.class_id.clone());
        Some(PluginMeta {
            path: path.to_path_buf(),
            name: class.name.clone(),
            vendor: info.factory.vendor.clone(),
            version: class.version.clone(),
            class_id: class.class_id.clone(),
            is_instrument: class.sub_categories.iter().any(|s| s == "Instrument"),
            sub_categories: class.sub_categories.clone(),
            controller_class_id: controller,
        })
    }
}

/// The default VST3 folders per platform (plan §5, Phase 0).
pub fn default_scan_dirs() -> Vec<PathBuf> {
    let mut dirs = Vec::new();
    if let Some(home) = std::env::var_os("HOME").map(PathBuf::from) {
        #[cfg(target_os = "linux")]
        dirs.push(home.join(".vst3"));
        #[cfg(target_os = "macos")]
        dirs.push(home.join("Library/Audio/Plug-Ins/VST3"));
        #[cfg(target_os = "windows")]
        dirs.push(home.join("AppData/Roaming/VST3"));
    }
    #[cfg(target_os = "linux")]
    dirs.extend([
        PathBuf::from("/usr/lib/vst3"),
        PathBuf::from("/usr/local/lib/vst3"),
    ]);
    #[cfg(target_os = "macos")]
    dirs.push(PathBuf::from("/Library/Audio/Plug-Ins/VST3"));
    #[cfg(target_os = "windows")]
    dirs.push(PathBuf::from(r"C:\Program Files\Common Files\VST3"));
    dirs
}

/// Reads a `.vst3` bundle's metadata without loading the library: only
/// `moduleinfo.json` (SDK 3.7.9+). Without it, `Err(NoModuleInfo)` — the
/// scan never loads unknown code to find out what it is.
pub fn read_meta(path: &Path) -> Result<PluginMeta> {
    let info = vst3_host::discovery::read_module_info(path)?
        .ok_or_else(|| Error::NoModuleInfo(path.to_path_buf()))?;
    PluginMeta::from_module_info(path, &info)
        .ok_or_else(|| Error::NotAnInstrument(path.to_path_buf()))
}

/// Discovers a folder's instruments, from `moduleinfo.json` alone.
/// Bundles without `moduleinfo.json` or without an instrument class are
/// skipped — the scan lists what it knows without running anything.
pub fn discover_in(dir: &Path) -> Result<Vec<PluginMeta>> {
    let mut metas = Vec::new();
    for bundle in vst3_host::discovery::scan_directories(&[dir.to_path_buf()])? {
        if let Ok(meta) = read_meta(&bundle) {
            metas.push(meta);
        }
    }
    Ok(metas)
}

/// Discovers several folders' instruments, from `moduleinfo.json` alone.
pub fn discover(dirs: &[PathBuf]) -> Result<Vec<PluginMeta>> {
    let mut metas = Vec::new();
    for dir in dirs {
        metas.extend(discover_in(dir)?);
    }
    Ok(metas)
}

/// The safe scan: each `.vst3` is introspected in a disposable child
/// process (`vst3-host-probe`), so a plugin that aborts on startup kills
/// the child, not the app — and the report records it in `skipped` instead
/// of failing the whole scan.
///
/// The probe binary is looked for next to the current executable (or in
/// `target/{debug,release}` when running under cargo) or in
/// `VST3_HOST_PROBE_PATH`; it is this crate's binary
/// (`cargo build -p orb-vst3-host --bin vst3-host-probe`), with the
/// `vst3-host` probe's protocol. Without it the scan does not run and the
/// report carries `error: Some(..)` with `scan_ran() == false` — "did not
/// run" is not "there are no plugins".
pub fn discover_safe(dirs: &[PathBuf], timeout: Duration) -> SafeDiscoveryReport {
    vst3_host::discover_plugins_safe(dirs, timeout)
}

/// A plugin parameter, on the controller's 0..1 scale.
#[derive(Debug, Clone, PartialEq)]
pub struct ParamInfo {
    /// The parameter's id on the controller.
    pub id: u32,
    /// The display name.
    pub name: String,
    /// The current normalized value (0..1).
    pub value: f64,
}

/// The result of rendering one note offline.
#[derive(Debug, Clone, PartialEq)]
pub struct RenderStats {
    /// The rendered samples (the blocks of 64, trimmed to the requested second).
    pub samples: usize,
    /// The blocks of 64 processed.
    pub blocks: usize,
    /// The absolute peak (0..1+) across both channels.
    pub peak: f32,
    /// The RMS of both channels.
    pub rms: f32,
    /// The index of the first non-silent sample, if any sounded.
    pub first_nonzero: Option<usize>,
}

/// A loaded VST3 instrument, at 44.1 kHz in blocks of 64.
///
/// `load` already leaves processing running (`start_processing`);
/// `vst3-host`'s `Drop` shuts the plugin down. The audio buffers are
/// reused between blocks: `process_block` does not allocate.
pub struct HostedVsti {
    plugin: Plugin,
    buffers: AudioBuffers,
}

impl HostedVsti {
    /// Loads the instrument at `path` and leaves it processing at 44.1 kHz
    /// in blocks of 64, with 0 audio inputs and 2 outputs. The controller
    /// is the one `vst3-host` resolves (single or dual component, through
    /// `getControllerClassId` + factory + `IConnectionPoint`).
    pub fn load(path: &Path) -> Result<HostedVsti> {
        let mut host = vst3_host::Vst3Host::builder()
            .sample_rate(SAMPLE_RATE)
            .block_size(BLOCK_FRAMES)
            .input_channels(0)
            .output_channels(2)
            .build()?;
        let mut plugin = host.load_plugin(path)?;
        plugin.start_processing()?;
        Ok(HostedVsti {
            plugin,
            buffers: AudioBuffers::new(0, 2, BLOCK_FRAMES, SAMPLE_RATE),
        })
    }

    /// The loaded plugin's identity (name, vendor, version, class ID).
    pub fn info(&self) -> &PluginInfo {
        self.plugin.info()
    }

    /// The controller's parameters (name + value 0..1). Empty here would be
    /// the symptom of the dual-component controller bug — the spike test
    /// requires a non-empty list on a real plugin.
    pub fn parameters(&self) -> Result<Vec<ParamInfo>> {
        Ok(self
            .plugin
            .get_parameters()?
            .iter()
            .map(|p| ParamInfo {
                id: p.id,
                name: p.name.clone(),
                value: p.value,
            })
            .collect())
    }

    /// One parameter by id, on the 0..1 scale.
    pub fn set_parameter(&mut self, id: u32, value: f64) -> Result<()> {
        Ok(self.plugin.set_parameter(id, value)?)
    }

    /// A note, on the given channel, sounding at the next block of 64's
    /// `sample_offset` (0..64). Returns the note's id, for `note_off`.
    pub fn note_on(
        &mut self,
        channel: MidiChannel,
        note: u8,
        velocity: u8,
        sample_offset: i32,
    ) -> Result<NoteId> {
        Ok(self
            .plugin
            .note_on_at(channel, note, velocity, sample_offset)?)
    }

    /// Releases the `note_on` note, at the next block's `sample_offset`.
    pub fn note_off(&mut self, id: NoteId, sample_offset: i32) -> Result<()> {
        Ok(self.plugin.note_off_at(id, sample_offset)?)
    }

    /// One block of 64 frames at 44.1 kHz: stereo out, in `left`/`right`.
    pub fn process_block(
        &mut self,
        left: &mut [f32; BLOCK_FRAMES],
        right: &mut [f32; BLOCK_FRAMES],
    ) -> Result<()> {
        self.buffers.clear();
        self.plugin.process_audio(&mut self.buffers)?;
        left.copy_from_slice(&self.buffers.outputs[0]);
        right.copy_from_slice(&self.buffers.outputs[1]);
        Ok(())
    }

    /// Renders `seconds` seconds offline with a note on at the start and
    /// off halfway. The note sounds from the first block's `sample_offset`,
    /// which proves the `sampleOffset` inside the block of 64.
    pub fn render_note(
        &mut self,
        note: u8,
        velocity: u8,
        seconds: f32,
        sample_offset: i32,
    ) -> Result<RenderStats> {
        let total = (seconds as f64 * SAMPLE_RATE).round() as usize;
        let blocks = total.div_ceil(BLOCK_FRAMES);
        let off_block = blocks / 2;
        let id = self.note_on(Channel::Ch1, note, velocity, sample_offset)?;
        let mut peak: f32 = 0.0;
        let mut sum_sq: f64 = 0.0;
        let mut counted: usize = 0;
        let mut first_nonzero = None;
        let mut left = [0.0f32; BLOCK_FRAMES];
        let mut right = [0.0f32; BLOCK_FRAMES];
        for block in 0..blocks {
            if block == off_block {
                self.note_off(id, 0)?;
            }
            self.process_block(&mut left, &mut right)?;
            for i in 0..BLOCK_FRAMES {
                let at = block * BLOCK_FRAMES + i;
                if at >= total {
                    break;
                }
                let a = left[i].abs().max(right[i].abs());
                if a > peak {
                    peak = a;
                }
                sum_sq += f64::from(left[i]) * f64::from(left[i]);
                sum_sq += f64::from(right[i]) * f64::from(right[i]);
                counted += 2;
                if first_nonzero.is_none() && a > 1e-6 {
                    first_nonzero = Some(at);
                }
            }
        }
        let rms = if counted > 0 {
            (sum_sq / counted as f64).sqrt() as f32
        } else {
            0.0
        };
        Ok(RenderStats {
            samples: total,
            blocks,
            peak,
            rms,
            first_nonzero,
        })
    }

    /// The opaque state blob (`IComponent::getState`) — what Phase 3 stores
    /// in the `.rbse`.
    pub fn save_state(&self) -> Result<Vec<u8>> {
        Ok(self.plugin.save_state()?)
    }

    /// Restores the stored blob (`IComponent::setState`).
    pub fn load_state(&mut self, data: &[u8]) -> Result<()> {
        Ok(self.plugin.load_state(data)?)
    }

    /// The plugin's declared latency, in samples (Phase 4 compensates it).
    pub fn latency_samples(&self) -> u32 {
        self.plugin.latency_samples()
    }

    /// The output peaks the UI reads (the meter `process_audio` locks on
    /// every block — the contention the Phase 1 test measures). It does not
    /// exist on the realtime path, whose meter reads atomics without
    /// locking the audio thread.
    pub fn output_levels(&self) -> (f32, f32) {
        let levels = self.plugin.get_output_levels();
        let peak = |index: usize| {
            levels
                .channels
                .get(index)
                .map(|level| level.peak)
                .unwrap_or(0.0)
        };
        (peak(0), peak(1))
    }

    /// Whether the controller exposes an editor (`createView` returns a view).
    pub fn has_editor(&self) -> bool {
        self.plugin.has_editor()
    }

    /// The editor's preferred size, without attaching it to any window
    /// (creates and releases a temporary view). It is the size Phase 2
    /// gives the slot.
    pub fn editor_size(&self) -> Result<(i32, i32)> {
        Ok(self.plugin.get_editor_size()?)
    }

    /// Moves the plugin to the realtime path (`play_realtime`): the runner
    /// lives on the audio thread and `RtControl` receives MIDI from the
    /// control thread without locking. Processing is stopped here and
    /// restarted by `RealtimeVsti::start`.
    pub fn into_realtime(mut self) -> (RealtimeVsti, RtControl) {
        let _ = self.plugin.stop_processing();
        let HostedVsti { plugin, .. } = self;
        let (runner, control) = RealtimePluginRunner::new(plugin, 1024);
        (
            RealtimeVsti {
                runner,
                buffers: AudioBuffers::new(0, 2, BLOCK_FRAMES, SAMPLE_RATE),
            },
            control,
        )
    }
}

/// The instrument on `vst3-host`'s realtime path (`play_realtime`).
///
/// Caveat recorded by the crate itself (its `RealtimePluginRunner` doc):
/// the path is not yet fully lock-free — `process` takes a few short,
/// uncontended mutexes per block (the parameter/event queues and the level
/// meter; `Plugin::process_audio` locks `audio_levels` on every block).
/// None of them is taken by another thread while the runner owns the
/// plugin, except the UI's `get_output_levels`, which only reads the
/// meter. Phase 1 must measure the worst-case contention before putting
/// this in the app's audio callback; the spike test measures allocations
/// and time per block, and records the mutexes as a caveat, not as proof
/// of absence.
pub struct RealtimeVsti {
    runner: RealtimePluginRunner,
    buffers: AudioBuffers,
}

impl RealtimeVsti {
    /// Starts processing on the thread that calls `process_block`.
    pub fn start(&mut self) -> Result<()> {
        Ok(self.runner.start()?)
    }

    /// One block of 64 frames on the realtime path.
    pub fn process_block(
        &mut self,
        left: &mut [f32; BLOCK_FRAMES],
        right: &mut [f32; BLOCK_FRAMES],
    ) -> Result<()> {
        self.buffers.clear();
        self.runner.process(&mut self.buffers)?;
        left.copy_from_slice(&self.buffers.outputs[0]);
        right.copy_from_slice(&self.buffers.outputs[1]);
        Ok(())
    }

    /// Returns the underlying plugin (stops the runner).
    pub fn into_plugin(self) -> Plugin {
        self.runner.into_plugin()
    }
}
