//! Raw MIDI bytes from a device: one channel-voice message per three
//! bytes, plus the learn-binding capture shape (status, number, value).
#![no_main]

use libfuzzer_sys::fuzz_target;

fuzz_target!(|data: &[u8]| {
    for chunk in data.chunks(3) {
        let _ = orb_controllers::MidiMessage::parse(chunk);
    }
    let _ = orb_controllers::MidiMessage::parse(data);
});
