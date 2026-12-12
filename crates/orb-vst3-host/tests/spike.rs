//! Phase 0 — the VST3 host spike against a real plugin (Dexed 1.1.1, JUCE,
//! dual component), outside the app.
//!
//! The test plugin does not go into git: put the bundle in
//! `ORB_VST3_TEST_PLUGIN_DIR` (the default is `/tmp/vst3-spike`, where the
//! spike unpacked Dexed 1.1.1-lnx.zip from GitHub) or pass
//! `ORB_VST3_TEST_PLUGIN` with the `.vst3` path. Without it, the tests skip
//! with a message, like the tests that need `ORB_CD_ISO`.

use std::alloc::{GlobalAlloc, Layout, System};
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::{Mutex, OnceLock};
use std::time::{Duration, Instant};

use orb_vst3_host::{BLOCK_FRAMES, HostedVsti, discover, discover_in, discover_safe};
use vst3_host::midi::{MidiChannel, MidiEvent};

/// The spike tests load the same `.so` and run on parallel threads by
/// default; `SERIAL` queues them, like the `orb-plugin` tests'
/// `MAIN_THREAD` (VST3 instance creation does not like concurrency).
static SERIAL: Mutex<()> = Mutex::new(());

fn lock_serial() -> std::sync::MutexGuard<'static, ()> {
    SERIAL.lock().unwrap_or_else(|e| e.into_inner())
}

/// The realtime test's allocation counter (checklist 3): armed only around
/// the steady-state blocks, with the plugin already warmed up.
static ALLOC_ARMED: AtomicBool = AtomicBool::new(false);
static ALLOC_COUNT: AtomicUsize = AtomicUsize::new(0);

struct CountingAlloc;

unsafe impl GlobalAlloc for CountingAlloc {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        if ALLOC_ARMED.load(Ordering::Relaxed) {
            ALLOC_COUNT.fetch_add(1, Ordering::Relaxed);
        }
        unsafe { System.alloc(layout) }
    }

    unsafe fn dealloc(&self, ptr: *mut u8, layout: Layout) {
        unsafe { System.dealloc(ptr, layout) }
    }

    unsafe fn realloc(&self, ptr: *mut u8, layout: Layout, new_size: usize) -> *mut u8 {
        if ALLOC_ARMED.load(Ordering::Relaxed) {
            ALLOC_COUNT.fetch_add(1, Ordering::Relaxed);
        }
        unsafe { System.realloc(ptr, layout, new_size) }
    }
}

#[global_allocator]
static ALLOC: CountingAlloc = CountingAlloc;

/// The test's `.vst3` bundle, or `None` to skip with a message.
fn plugin_path() -> Option<PathBuf> {
    if let Some(p) = std::env::var_os("ORB_VST3_TEST_PLUGIN") {
        let p = PathBuf::from(p);
        return p.exists().then_some(p);
    }
    let dir = std::env::var_os("ORB_VST3_TEST_PLUGIN_DIR")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("/tmp/vst3-spike"));
    let p = dir.join("Dexed.vst3");
    p.exists().then_some(p)
}

fn plugin_dir() -> Option<PathBuf> {
    plugin_path().and_then(|p| p.parent().map(PathBuf::from))
}

/// The `vst3-host-probe`, built once per test process (the pattern of
/// `orb-plugin`'s `exports.rs`, which builds the library under test).
/// It is this crate's binary (`src/bin/probe.rs`), with the `vst3-host`
/// probe's protocol: without it `discover_safe` does not run — the test
/// says so instead of pretending there are no plugins.
fn probe_binary() -> Option<PathBuf> {
    static PROBE: OnceLock<Option<PathBuf>> = OnceLock::new();
    PROBE
        .get_or_init(|| {
            let root = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
                .parent()
                .unwrap()
                .parent()
                .unwrap()
                .to_path_buf();
            let mut cmd = std::process::Command::new(env!("CARGO"));
            cmd.args(["build", "-p", "orb-vst3-host", "--bin", "vst3-host-probe"])
                .current_dir(&root)
                .env("CARGO_INCREMENTAL", "0");
            if !cmd.status().map(|s| s.success()).unwrap_or(false) {
                return None;
            }
            let target = std::env::var_os("CARGO_TARGET_DIR")
                .map(PathBuf::from)
                .unwrap_or_else(|| root.join("target"));
            let probe = target.join("debug").join("vst3-host-probe");
            probe.exists().then_some(probe)
        })
        .clone()
}

#[test]
fn scan_reads_moduleinfo_without_loading() {
    let Some(dir) = plugin_dir() else {
        println!("SKIP: no test plugin (ORB_VST3_TEST_PLUGIN_DIR)");
        return;
    };
    let _serial = lock_serial();
    let metas = discover_in(&dir).expect("the folder scan");
    println!("scan of {}: {} bundle(s)", dir.display(), metas.len());
    for m in &metas {
        println!(
            "  {} {} ({}) classes: instrument {} controller {:?}",
            m.name, m.version, m.vendor, m.class_id, m.controller_class_id
        );
    }
    let dexed = metas
        .iter()
        .find(|m| m.name == "Dexed")
        .expect("Dexed in the scan");
    assert_eq!(dexed.vendor, "Digital Suburban");
    assert_eq!(dexed.version, "1.1.1");
    assert!(dexed.is_instrument, "Dexed is an instrument");
    assert_eq!(
        dexed.class_id, "ABCDEF019182FAEB4447534244657864",
        "the module class ID, equal to moduleinfo.json"
    );
    // Dual component (JUCE): the controller is another class — what the
    // host must resolve through getControllerClassId (checklist 5).
    assert_eq!(
        dexed.controller_class_id.as_deref(),
        Some("ABCDEF011234ABCD4447534244657864")
    );

    // The same, read directly from the file: the scan invents no metadata.
    // Dexed's `moduleinfo.json` carries trailing commas (JSON5), so the
    // text is compared instead of parsing it as strict JSON.
    let text = std::fs::read_to_string(
        dir.join("Dexed.vst3")
            .join("Contents/Resources/moduleinfo.json"),
    )
    .unwrap();
    assert!(
        text.contains(&dexed.class_id),
        "the scan class ID is in moduleinfo.json"
    );
    let _ = discover(&[dir]).expect("the several-folders scan");
}

#[test]
fn safe_scan_runs_out_of_process() {
    let Some(dir) = plugin_dir() else {
        println!("SKIP: no test plugin (ORB_VST3_TEST_PLUGIN_DIR)");
        return;
    };
    let Some(probe) = probe_binary() else {
        println!("SKIP: the vst3-host-probe did not build");
        return;
    };
    println!("probe: {}", probe.display());
    let _serial = lock_serial();
    let report = discover_safe(&[dir], Duration::from_secs(30));
    assert!(
        report.scan_ran(),
        "the safe scan ran (probe next to the target)"
    );
    assert!(report.error.is_none(), "no scan error: {:?}", report.error);
    println!(
        "safe scan: {} plugin(s), {} skipped",
        report.plugins.len(),
        report.skipped.len()
    );
    for p in &report.plugins {
        println!("  {} {} ({})", p.info.name, p.info.version, p.info.vendor);
    }
    assert!(report.skipped.is_empty(), "skipped: {:?}", report.skipped);
    assert!(
        report.plugins.iter().any(|p| p.info.name == "Dexed"),
        "Dexed in the safe scan"
    );
}

#[test]
fn load_and_render_one_second() {
    let Some(path) = plugin_path() else {
        println!("SKIP: no test plugin (ORB_VST3_TEST_PLUGIN)");
        return;
    };
    let _serial = lock_serial();
    let mut vsti = HostedVsti::load(&path).expect("Dexed loads");
    println!(
        "loaded: {} {} ({}) uid {} latency {} samples",
        vsti.info().name,
        vsti.info().version,
        vsti.info().vendor,
        vsti.info().uid,
        vsti.latency_samples()
    );
    let params = vsti.parameters().expect("the controller parameters");
    println!("controller parameters: {}", params.len());
    for p in params.iter().take(5) {
        println!("  #{} {} = {:.3}", p.id, p.name, p.value);
    }
    assert!(
        !params.is_empty(),
        "the controller answers (dual component resolved)"
    );

    // 1 s offline, note 60 at velocity 100, sounding at offset 32 of the
    // first block of 64 (checklists 2 and 7).
    let stats = vsti.render_note(60, 100, 1.0, 32).expect("the 1 s render");
    println!(
        "render 1 s: {} samples in {} blocks, peak {:.3}, rms {:.4}, \
         first non-silent sample: {:?}",
        stats.samples, stats.blocks, stats.peak, stats.rms, stats.first_nonzero
    );
    assert_eq!(stats.samples, 44100);
    assert_eq!(stats.blocks, 44100_usize.div_ceil(BLOCK_FRAMES));
    assert!(stats.peak > 0.01, "the note sounds (peak {})", stats.peak);
    let first = stats.first_nonzero.expect("there is sound in the render");
    assert!(
        first >= 32,
        "nothing sounds before sampleOffset 32 (first sound at {first})"
    );
    assert!(
        first < 32 + 4410,
        "the sound starts within 100 ms after the offset (at {first})"
    );

    // The state round-trips (what Phase 3 stores in the `.rbse`).
    let state = vsti.save_state().expect("the save_state");
    println!("stored state: {} bytes", state.len());
    assert!(!state.is_empty());
    vsti.load_state(&state).expect("the load_state");
    let again = vsti.render_note(60, 100, 1.0, 0).expect("the re-render");
    assert!(
        again.peak > 0.01,
        "the plugin sounds again after load_state"
    );
}

#[test]
fn realtime_path_renders_without_allocating() {
    let Some(path) = plugin_path() else {
        println!("SKIP: no test plugin (ORB_VST3_TEST_PLUGIN)");
        return;
    };
    let _serial = lock_serial();
    let vsti = HostedVsti::load(&path).expect("Dexed loads");
    let (mut rt, mut control) = vsti.into_realtime();
    rt.start().expect("the runner starts");
    let mut left = [0.0f32; BLOCK_FRAMES];
    let mut right = [0.0f32; BLOCK_FRAMES];
    assert!(
        control.send_midi_at(
            MidiEvent::NoteOn {
                channel: MidiChannel::Ch1,
                note: 60,
                velocity: 100,
            },
            0,
        ),
        "the note enters the realtime queue"
    );
    // Warm-up: the first note and the first blocks may allocate in the
    // plugin; what is measured is the steady state.
    for _ in 0..20 {
        rt.process_block(&mut left, &mut right)
            .expect("the realtime block");
    }
    let warm_peak = left
        .iter()
        .chain(right.iter())
        .fold(0.0f32, |m, &s| m.max(s.abs()));
    ALLOC_COUNT.store(0, Ordering::Relaxed);
    ALLOC_ARMED.store(true, Ordering::Relaxed);
    let mut worst = Duration::ZERO;
    let mut total = Duration::ZERO;
    let mut peak: f32 = 0.0;
    for _ in 0..200 {
        let t0 = Instant::now();
        rt.process_block(&mut left, &mut right)
            .expect("the realtime block");
        let dt = t0.elapsed();
        worst = worst.max(dt);
        total += dt;
        peak = peak.max(
            left.iter()
                .chain(right.iter())
                .fold(0.0f32, |m, &s| m.max(s.abs())),
        );
    }
    ALLOC_ARMED.store(false, Ordering::Relaxed);
    let allocs = ALLOC_COUNT.load(Ordering::Relaxed);
    println!(
        "realtime: 200 blocks of 64 at 44.1 kHz, warm-up peak {:.3}, \
         steady peak {:.3}, {} allocations, mean block {:?}, worst {:?}",
        warm_peak,
        peak,
        allocs,
        total / 200,
        worst
    );
    assert!(peak > 0.01, "the realtime runner sounds");
    assert_eq!(
        allocs, 0,
        "the realtime path does not allocate in steady state"
    );
    // 64 frames at 44.1 kHz are 1.45 ms per block: the MEAN block must fit
    // in them with room to spare, or the callback cannot keep up. The WORST
    // block is not a criterion — on this shared VM (1.5 CPU, no realtime) a
    // single block measures scheduler noise, not the host's cost (the worst
    // has varied between 30 µs and 2.3 ms across runs, with the mean always
    // below 25 µs); the worst is only recorded above for Phase 1 to measure
    // on the target.
    assert!(
        total / 200 < Duration::from_micros(500),
        "the mean block ({:?}) fits in the block's 1.45 ms",
        total / 200
    );
    let _ = control.send_midi_at(
        MidiEvent::NoteOff {
            channel: MidiChannel::Ch1,
            note: 60,
            velocity: 0,
        },
        0,
    );
    let _ = rt.into_plugin();
}

#[test]
fn editor_probe_without_attaching() {
    let Some(path) = plugin_path() else {
        println!("SKIP: no test plugin (ORB_VST3_TEST_PLUGIN)");
        return;
    };
    let _serial = lock_serial();
    let vsti = HostedVsti::load(&path).expect("Dexed loads");
    assert!(vsti.has_editor(), "Dexed exposes an editor");
    let (w, h) = vsti.editor_size().expect("the editor size");
    println!("Dexed editor: {w}x{h} (temporary view, unattached)");
    assert!(w > 0 && h > 0, "the editor has a size ({w}x{h})");
    // Opening the editor needs a native window with a display; this VM has
    // no display, so opening is left for Phase 2 (Windows/macOS).
    if std::env::var_os("DISPLAY").is_none() && std::env::var_os("WAYLAND_DISPLAY").is_none() {
        println!("SKIP: opening the editor needs a display (Phase 2, Windows/macOS)");
    }
}

/// Phase 1 — the worst-case contention of the `HostedVsti` path: the audio
/// thread processes 200 blocks while the UI thread hammers the meter
/// (`output_levels`, the same mutex `process_audio` locks on every block).
/// It is an upper bound — in the slot design the UI never reads the
/// plugin's meter (the frame reads the bus peak), so the real contention
/// is lower — and the mean must fit in the spike criterion's 500 us.
#[test]
fn block_time_under_meter_contention() {
    let Some(path) = plugin_path() else {
        println!("SKIP: no test plugin (ORB_VST3_TEST_PLUGIN)");
        return;
    };
    let _serial = lock_serial();
    let mut vsti = HostedVsti::load(&path).expect("Dexed loads");
    vsti.note_on(MidiChannel::Ch1, 60, 100, 0)
        .expect("the note turns on");
    // Warm-up: 10 blocks, so the plugin's lazy initialization stays out of
    // the measurement.
    let mut left = [0.0f32; BLOCK_FRAMES];
    let mut right = [0.0f32; BLOCK_FRAMES];
    for _ in 0..10 {
        vsti.process_block(&mut left, &mut right)
            .expect("the warm-up");
    }
    let shared = std::sync::Arc::new(Mutex::new(vsti));
    let stop = std::sync::Arc::new(AtomicBool::new(false));
    let meter = {
        let shared = shared.clone();
        let stop = stop.clone();
        std::thread::spawn(move || {
            let mut reads = 0u64;
            while !stop.load(Ordering::Relaxed) {
                let _ = shared
                    .lock()
                    .unwrap_or_else(|poisoned| poisoned.into_inner())
                    .output_levels();
                reads += 1;
            }
            reads
        })
    };
    let mut total = Duration::ZERO;
    let mut worst = Duration::ZERO;
    for _ in 0..200 {
        let start = Instant::now();
        shared
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
            .process_block(&mut left, &mut right)
            .expect("the block");
        let took = start.elapsed();
        total += took;
        worst = worst.max(took);
    }
    stop.store(true, Ordering::Relaxed);
    let reads = meter.join().expect("the meter thread");
    let mean = total / 200;
    println!(
        "block under meter contention: mean {mean:?}, worst {worst:?}, {reads} reads \
         (200 blocks, Dexed)"
    );
    assert!(
        mean < Duration::from_micros(500),
        "the mean {mean:?} exceeds 500 us"
    );
}
