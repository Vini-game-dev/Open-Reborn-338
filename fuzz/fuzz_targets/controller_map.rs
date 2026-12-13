//! Controller maps and the library index: JSON downloaded from GitHub or
//! written by hand. A map that parses and validates is then fed MIDI
//! messages derived from the tail of the input, as a device would send.
#![no_main]

use libfuzzer_sys::fuzz_target;

fuzz_target!(|data: &[u8]| {
    let Ok(text) = std::str::from_utf8(data) else {
        return;
    };
    if let Ok(index) = orb_controllers::Index::from_json(text) {
        let _ = orb_controllers::identify(&index, "fuzz device");
    }
    let Ok(map) = orb_controllers::ControllerMap::from_json(text) else {
        return;
    };
    if map.validate().is_err() {
        return;
    }
    let mut runtime = orb_controllers::MapRuntime::new(map);
    for chunk in data.chunks(3) {
        if let Some(msg) = orb_controllers::MidiMessage::parse(chunk) {
            let _ = runtime.feed(msg);
        }
    }
});
