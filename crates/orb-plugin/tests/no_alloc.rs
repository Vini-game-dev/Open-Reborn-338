//! task-197 AC #7: the plugin's process side allocates, frees and locks nothing.
//!
//! As orb-player's `no_alloc`: this binary's allocator counts what a thread does while it is
//! armed, and the test arms itself only around `Core::process_with`, the whole of what the
//! plugin's `process` does besides reading the parameters' atomics and the transport and
//! draining the host's note events into a buffer reserved at construction (nice-plug's).
//! `process_host_does_not_allocate` arms itself around that whole host call instead
//! (`OrbPlugin::process_host`: event collection, audio, live MIDI output, under the
//! `catch_unwind` crash guard), so the guard is measured, not assumed free. The
//! simulated host plays, stops, jumps and changes its tempo, and sends pattern notes, note-offs
//! and Standard Mapping control changes (task-198). Between the calls, unarmed, the main thread
//! does what the editor and the host do: parameter changes of every kind, the mode off and on, a
//! song loaded over the playing one (pending, then switched by the mode), a mod change, pattern
//! edits, the Vintage switch, the garbage queue left full of uncollected edits in each mode
//! (task-225) and a state restore. At 44.1 kHz, at 48 kHz (the resampler's table)
//! and at 44101 Hz (its weights computed per frame), with buffers of 1 to 4096 frames.
//!
//! Locks: the process side's sources (`core.rs`, `resample.rs`, `params.rs`) name no lock type,
//! which `the_process_side_holds_no_lock` checks textually; orb-player's callback code is
//! checked by its own `no_alloc` test. The main-thread mutex (`instance.rs`) is never taken in
//! `process`.

mod common;

use std::alloc::{GlobalAlloc, Layout, System};
use std::cell::Cell;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Mutex, PoisonError};

use common::{activate, set, song_bytes, test_mod, with_song};
use nice_plug::prelude::Params;
use orb_engine::frame::OutputRouting;
use orb_engine::song::Device;
use orb_player::midi::Message;
use orb_player::{Command, GARBAGE_PER_COMMAND};
use orb_plugin::core::{AUX_OUTPUTS, AuxOut, Core, HostEvent, HostTransport};
use orb_plugin::instance::{Mode, OrbParams};

struct Counting;

static EVENTS: AtomicUsize = AtomicUsize::new(0);

thread_local! {
    static ARMED: Cell<bool> = const { Cell::new(false) };
}

fn note() {
    if ARMED.try_with(|a| a.get()).unwrap_or(false) {
        EVENTS.fetch_add(1, Ordering::Relaxed);
    }
}

unsafe impl GlobalAlloc for Counting {
    unsafe fn alloc(&self, l: Layout) -> *mut u8 {
        note();
        unsafe { System.alloc(l) }
    }
    unsafe fn alloc_zeroed(&self, l: Layout) -> *mut u8 {
        note();
        unsafe { System.alloc_zeroed(l) }
    }
    unsafe fn dealloc(&self, p: *mut u8, l: Layout) {
        note();
        unsafe { System.dealloc(p, l) }
    }
    unsafe fn realloc(&self, p: *mut u8, l: Layout, n: usize) -> *mut u8 {
        note();
        unsafe { System.realloc(p, l, n) }
    }
}

#[global_allocator]
static A: Counting = Counting;

/// One armed region at a time: the counter is global, and cargo runs the tests in parallel
/// threads, so two armed sessions would count each other's events (the resampling session's
/// "2 events" on the runner were the counter test's deliberate ones landing in its window).
static SERIAL: Mutex<()> = Mutex::new(());

fn armed(f: impl FnOnce()) -> usize {
    let _serial = SERIAL.lock().unwrap_or_else(PoisonError::into_inner);
    let before = EVENTS.load(Ordering::Relaxed);
    ARMED.with(|a| a.set(true));
    f();
    ARMED.with(|a| a.set(false));
    EVENTS.load(Ordering::Relaxed) - before
}

#[test]
fn the_counter_counts() {
    assert_eq!(armed(|| drop(std::hint::black_box(vec![1u8; 10]))), 2);
}

/// The simulated host (task-198): its frames and calls so far. It plays from frame 20000 on,
/// jumps back four beats every 30000 frames, stops between frames 60000 and 70000, changes its
/// tempo every 25000 frames, and sends in every call a note 0..31 on one of channels 1..5 (a
/// pattern in Latch Pattern Mode, a gate in Gate Pattern Mode, a note in note mode), a note 30..89
/// on a section's channel (a 303 note or a drum hit in note mode, task-200), a note-off, and a
/// master-level control change.
#[derive(Default)]
struct Host {
    frames: u64,
    calls: u64,
}

impl Host {
    fn transport(&self, rate: u32) -> HostTransport {
        let f = self.frames;
        let tempo = 100.0 + (f / 25_000 % 4) as f64 * 17.5;
        let playing = f >= 20_000 && !(60_000..70_000).contains(&f);
        let beats = (f as f64 * tempo / 60.0 / rate as f64) - 4.0 * (f / 30_000) as f64;
        HostTransport {
            playing,
            tempo: Some(tempo),
            pos_beats: Some(beats),
        }
    }

    fn events(&self, k: usize) -> [HostEvent; 4] {
        let c = self.calls;
        let last = (k - 1) as u32;
        [
            HostEvent {
                frame: 0,
                message: Message::NoteOn {
                    channel: (c % 5) as u8,
                    note: (c % 32) as u8,
                    velocity: 100,
                },
            },
            // in note mode (task-200) a 303 note or a drum hit, overlapping the one before
            HostEvent {
                frame: last / 3,
                message: Message::NoteOn {
                    channel: (c % 4) as u8,
                    note: 30 + (c * 7 % 60) as u8,
                    velocity: 1 + (c % 127) as u8,
                },
            },
            HostEvent {
                frame: last / 2,
                message: Message::NoteOff {
                    channel: (c % 5) as u8,
                    note: (c % 32) as u8,
                    velocity: 0,
                },
            },
            HostEvent {
                frame: last,
                message: Message::ControlChange {
                    channel: 0,
                    controller: 7,
                    value: (c % 128) as u8,
                },
            },
        ]
    }
}

/// `frames` frames in calls of `buf`, armed; the events. The per-device outputs (task-256)
/// are connected in a pattern that changes with every call, from none to all 26 (task-300).
fn run(p: &OrbParams, core: &mut Core, h: &mut Host, frames: usize, buf: usize) -> usize {
    let (mut l, mut r) = (vec![0f32; buf], vec![0f32; buf]);
    let mut buses = vec![vec![0f32; buf]; 2 * AUX_OUTPUTS];
    let mut n = 0;
    let mut done = 0;
    while done < frames {
        let k = buf.min(frames - done);
        let t = h.transport(core.rate());
        let ev = h.events(k);
        let mask = match h.calls % 4 {
            0 => 0,
            1 => u32::MAX,
            _ => (h.calls as u32).wrapping_mul(0x9E37_79B9) >> 3,
        };
        let mut it = buses.iter_mut();
        let mut aux: AuxOut = std::array::from_fn(|c| {
            let (bl, br) = (it.next().unwrap(), it.next().unwrap());
            (mask >> c & 1 == 1).then_some([&mut bl[..k], &mut br[..k]])
        });
        // what the plugin's `process` does: read the parameters, then the core
        n += armed(|| {
            let values = p.values();
            core.process_aux(&mut l[..k], &mut r[..k], &mut aux, &values, &t, &ev)
        });
        done += k;
        h.frames += k as u64;
        h.calls += 1;
    }
    n
}

fn session(rate: u32) {
    let p = with_song("full_mix");
    let mut core = activate(&p, rate);
    let mut h = Host::default();
    let mut events = run(&p, &mut core, &mut h, 20_000, 512);
    for (k, buf) in [1, 63, 64, 4096, 333].into_iter().enumerate() {
        events += run(&p, &mut core, &mut h, 5000, buf);
        // a change of every kind of target
        set(&p, "d1c3", 30 + k as i32);
        set(&p, "d3c11", (k % 2) as i32);
        set(&p, "d4c1", k as i32);
        set(&p, "d0c0", 90 - k as i32);
        set(&p, "d0c1", (k % 6) as i32);
        set(&p, "d0c2", (k % 5) as i32);
        set(&p, "d0c11", (k % 2) as i32);
        set(&p, "d0c12", 50 + k as i32);
        set(&p, "g20", 10 * k as i32);
        set(&p, "d5c1", 1 + k as i32);
        set(&p, "d7c6", (k % 2) as i32);
        // task-300: Options > Output Routing, a device out of the Mix and drums off their bus
        p.set_routing(OutputRouting::from_bits(!(0b1001_0000_0101 << k)));
        events += run(&p, &mut core, &mut h, 3000, buf);
    }
    // Gate Pattern Mode (task-218) from frame 60000: the gates open, switch and close with the
    // host stopped (until frame 70000), then playing and jumping
    assert_eq!(h.frames, 60_000);
    p.set_mode(Mode::Gate);
    events += run(&p, &mut core, &mut h, 40_000, 256);
    // the other modes
    p.set_mode(Mode::Note);
    events += run(&p, &mut core, &mut h, 5000, 256);
    p.set_mode(Mode::Latch);
    events += run(&p, &mut core, &mut h, 5000, 256);
    // the preview (task-217): entered, changed, host changes ignored, left, entered again
    p.set_preview(true);
    events += run(&p, &mut core, &mut h, 5000, 256);
    p.set_preview_value(5, 40).unwrap();
    p.set_preview_value(20, 3).unwrap();
    set(&p, "d1c3", 77);
    events += run(&p, &mut core, &mut h, 5000, 333);
    p.set_preview(false);
    events += run(&p, &mut core, &mut h, 5000, 256);
    p.set_preview(true);
    events += run(&p, &mut core, &mut h, 5000, 64);
    p.set_preview(false);
    // the editor's calls: pattern edits, Vintage, a mod, a song over the playing one
    p.edit(Command::StepField {
        device: Device::Tb303_1,
        pattern: 0,
        step: 1,
        field: 0,
        value: 5,
    })
    .unwrap();
    p.edit(Command::Pattern {
        device: Device::Tr808,
        pattern: 0,
        bytes: vec![1u8; 194].into_boxed_slice(),
    })
    .unwrap();
    p.set_vintage(true).unwrap();
    events += run(&p, &mut core, &mut h, 5000, 100);
    p.set_mod(Some(test_mod())).unwrap();
    events += run(&p, &mut core, &mut h, 5000, 100);
    for (id, v) in p.load_song(song_bytes("delay_automated")).unwrap() {
        set(&p, &id, v);
    }
    events += run(&p, &mut core, &mut h, 10_000, 700);
    p.set_mod(None).unwrap();
    events += run(&p, &mut core, &mut h, 5000, 100);
    // task-225: in each mode, the garbage queue full of 128 pattern edits the main thread does
    // not collect, while the host plays, stops and sends its notes
    for mode in [Mode::Song, Mode::Latch, Mode::Gate, Mode::Note] {
        p.set_mode(mode);
        for k in 0..128 {
            p.edit(Command::Pattern {
                device: Device::Tr909,
                pattern: k % 32,
                bytes: vec![k; 194].into_boxed_slice(),
            })
            .unwrap();
        }
        events += run(&p, &mut core, &mut h, 5000, 256);
        assert!(core.audio().garbage_room() < GARBAGE_PER_COMMAND);
    }
    p.set_mode(Mode::Latch);
    p.set_routing(OutputRouting::default());
    // a state restore while running
    let saved = p.serialize_fields();
    p.deserialize_fields(&saved);
    events += run(&p, &mut core, &mut h, 10_000, 4096);
    assert_eq!(core.dropped_events(), 0);
    assert_eq!(
        events, 0,
        "process allocated or freed {events} times at {rate} Hz"
    );
}

#[test]
fn process_does_not_allocate_at_44100() {
    session(44_100);
}

#[test]
fn process_does_not_allocate_when_resampling() {
    session(48_000);
    session(44_101);
}

#[test]
fn the_process_side_holds_no_lock() {
    let src = common::root().join("crates/orb-plugin/src");
    let mut bad = Vec::new();
    for f in ["core.rs", "resample.rs", "params.rs"] {
        let text = std::fs::read_to_string(src.join(f)).unwrap();
        for w in [
            "Mutex",
            "RwLock",
            "Condvar",
            "Barrier",
            "Once",
            "mpsc",
            "parking_lot",
        ] {
            if text.contains(w) {
                bad.push(format!("{f}: {w}"));
            }
        }
    }
    assert!(bad.is_empty(), "{bad:?}");
}

/// The conditional paths the session above does not reach
/// (task-409): a chosen controller map (seed/refresh/feed, the
/// capture ring armed), a Learn binding driving its knob, the
/// live MIDI output sending into a reused buffer, a module
/// single's notes, and StudioParam automation creating the
/// dedicated racks and moving the bitcrusher. None of them may
/// allocate or free in `process`.
#[test]
fn conditional_paths_do_not_allocate() {
    use orb_plugin::instance::ControllerChoice;

    let p = with_song("full_mix");
    let json = std::fs::read_to_string(
        common::root().join("controllers/maps/behringer-bcd3000-reborn.json"),
    )
    .unwrap();
    p.set_controller(Some(ControllerChoice {
        id: "behringer-bcd3000-reborn".into(),
        name: "Behringer BCD3000 (Reborn)".into(),
        sha256: orb_plugin::instance::sha256_hex(json.as_bytes()),
        json,
    }));
    p.set_controller_capture(true);
    p.set_midi_out(true);
    // a Learn binding on the 303-1 cutoff, channel 16 CC 20
    let cutoff = orb_plugin::params::SPECS
        .iter()
        .position(|s| orb_plugin::params::id(s.target) == "d1c3")
        .unwrap();
    p.learn_arm(cutoff);
    let mut core = activate(&p, 44_100);
    let mut h = Host::default();
    let (mut l, mut r) = (vec![0f32; 512], vec![0f32; 512]);
    let mut due = Vec::with_capacity(1024);
    let mut events = 0;
    // capture the learn binding first (unarmed: the editor's call)
    let capture = [HostEvent {
        frame: 0,
        message: Message::ControlChange {
            channel: 15,
            controller: 20,
            value: 64,
        },
    }];
    core.process_with(&mut l, &mut r, &p.values(), &h.transport(44_100), &capture);
    for k in 0..200u8 {
        // the map's EQ sweep (CC 5), the learned CC, a note, and
        // StudioParam automation through the parameter values
        let ev = [
            HostEvent {
                frame: 0,
                message: Message::ControlChange {
                    channel: 0,
                    controller: 5,
                    value: k % 128,
                },
            },
            HostEvent {
                frame: 128,
                message: Message::ControlChange {
                    channel: 15,
                    controller: 20,
                    value: ((u16::from(k) * 3) % 128) as u8,
                },
            },
            HostEvent {
                frame: 256,
                message: Message::NoteOn {
                    channel: 0,
                    note: 36 + k % 24,
                    velocity: 100,
                },
            },
        ];
        if k % 10 == 0 {
            // dedicated FX + bitcrusher knobs move (ids by target)
            for (id, v) in [
                ("fx0k1", i32::from(k % 128)),
                ("fx1k6", i32::from(k % 100)),
                ("bc1", i32::from(k % 2)),
                ("bc3", 1 + i32::from(k % 16)),
            ] {
                set(&p, id, v);
            }
        }
        let t = h.transport(44_100);
        events += armed(|| {
            let values = p.values();
            core.process_with(&mut l, &mut r, &values, &t, &ev);
            core.take_midi_out_into(core.frames(), &mut due);
        });
        h.frames += 512;
        h.calls += 1;
    }
    assert_eq!(
        events, 0,
        "conditional paths allocated or freed {events} times"
    );

    // a module single: notes ride Command::ModuleMidi inline
    p.shared().set_single_module(Some(7));
    let mut events = 0;
    for k in 0..100u8 {
        let ev = [HostEvent {
            frame: 0,
            message: Message::NoteOn {
                channel: 0,
                note: 36 + k % 24,
                velocity: 100,
            },
        }];
        let t = h.transport(44_100);
        events += armed(|| {
            let values = p.values();
            core.process_with(&mut l, &mut r, &values, &t, &ev);
            core.take_midi_out_into(core.frames(), &mut due);
        });
        h.frames += 512;
        h.calls += 1;
    }
    assert_eq!(events, 0, "module single allocated or freed {events} times");
}

/// The whole host process call under the crash guard allocates and frees
/// nothing on the happy path (task-341): `OrbPlugin::process_host` as the
/// rack and the singles call it — collecting the host's events into the
/// reserved buffer, the audio half over main and every aux bus, and the
/// live MIDI output sending through the context — inside `catch_unwind`.
/// The host is faked here (nice-plug's `Buffer`s over owned channels, a
/// `ProcessContext` handing out two events a call and counting the sends);
/// only the `process_host` call itself is armed, the buffer plumbing is
/// the host's and stays unarmed.
#[test]
fn process_host_does_not_allocate() {
    use nice_plug::context::process::SendEventError;
    use nice_plug::midi::{Channel, Key, VoiceID};
    use nice_plug::prelude::{
        AuxiliaryBuffers, Buffer, NoteEvent, PluginApi, ProcessContext, ProcessStatus, Transport,
    };
    use orb_plugin::OrbPlugin;

    struct HostContext {
        transport: Transport,
        events: Vec<NoteEvent<()>>,
        next: usize,
        sent: usize,
    }

    impl ProcessContext<OrbPlugin> for HostContext {
        fn plugin_api(&self) -> PluginApi {
            PluginApi::Vst3
        }
        fn execute_background(&self, _task: ()) {}
        fn execute_gui(&self, _task: ()) {}
        fn transport(&self) -> &Transport {
            &self.transport
        }
        fn next_event(&mut self) -> Option<NoteEvent<()>> {
            let event = self.events.get(self.next).copied();
            self.next += usize::from(event.is_some());
            event
        }
        fn try_send_event(
            &mut self,
            _event: NoteEvent<()>,
        ) -> Result<(), (NoteEvent<()>, SendEventError)> {
            self.sent += 1;
            Ok(())
        }
        fn set_latency_samples(&self, _samples: u32) {}
        fn request_restart(&self) {}
        fn set_current_voice_capacity(&self, _capacity: u32) {}
    }

    let mut plugin = OrbPlugin::default();
    for (id, v) in plugin
        .orb_params()
        .load_song(song_bytes("full_mix"))
        .unwrap()
    {
        set(plugin.orb_params(), &id, v);
    }
    plugin.orb_params().set_mode(Mode::Song);
    plugin.orb_params().set_midi_out(true);
    assert!(plugin.activate_guarded(44_100).is_some());

    let mut transport = Transport::new(44_100.0);
    transport.playing = true;
    transport.tempo = Some(120.0);
    let mut context = HostContext {
        transport,
        events: Vec::with_capacity(4),
        next: 0,
        sent: 0,
    };
    let mut main = vec![vec![0f32; 512]; 2];
    let mut aux_channels = vec![vec![0f32; 512]; 2 * AUX_OUTPUTS];
    let mut events = 0;
    let mut peak = 0f32;
    // the first calls unarmed (any lazy first-call work), then armed
    for call in 0..220u32 {
        context.next = 0;
        context.transport.pos_beats = Some(f64::from(call) * 512.0 * 2.0 / 44_100.0);
        context.events.clear();
        context.events.push(NoteEvent::NoteOn {
            timing: 0,
            voice_id: VoiceID::Wildcard,
            channel: Channel::Number(0),
            key: Key::Number(36 + (call % 24) as u8),
            velocity: 0.8,
        });
        context.events.push(NoteEvent::MidiCC {
            timing: 128,
            channel: 0,
            cc: 7,
            value: 0.5,
        });
        let mut buffer = Buffer::default();
        // SAFETY: the slices point into `main`, alive for the whole call
        unsafe {
            buffer.set_slices(512, |v| v.extend(main.iter_mut().map(|c| &mut c[..])));
        }
        let mut aux_buffers: Vec<Buffer> = Vec::with_capacity(AUX_OUTPUTS);
        let mut channels = aux_channels.iter_mut();
        for _ in 0..AUX_OUTPUTS {
            let (l, r) = (channels.next().unwrap(), channels.next().unwrap());
            let mut bus = Buffer::default();
            // SAFETY: the slices point into `aux_channels`, alive for the call
            unsafe {
                bus.set_slices(512, |v| {
                    v.push(&mut l[..]);
                    v.push(&mut r[..]);
                });
            }
            aux_buffers.push(bus);
        }
        let mut no_inputs: [Buffer; 0] = [];
        let mut aux = AuxiliaryBuffers {
            inputs: &mut no_inputs,
            outputs: &mut aux_buffers,
        };
        if call < 20 {
            assert!(matches!(
                plugin.process_host(&mut buffer, &mut aux, &mut context),
                ProcessStatus::KeepAlive
            ));
        } else {
            events += armed(|| {
                assert!(matches!(
                    plugin.process_host(&mut buffer, &mut aux, &mut context),
                    ProcessStatus::KeepAlive
                ));
            });
        }
        peak = main.iter().flatten().fold(peak, |p, s| p.max(s.abs()));
    }
    assert_eq!(
        events, 0,
        "process_host allocated or freed {events} times under the guard"
    );
    // the armed calls really processed: the song sounded and the live
    // MIDI output sent through the context
    assert!(peak > 0.0, "the playing song stayed silent");
    assert!(context.sent > 0, "the live MIDI output sent nothing");
}
