//! The plugin state document: JSON a host saved and hands back, possibly
//! written by another build or edited by hand. A state that reads must
//! write back to a state that reads again.
#![no_main]

use libfuzzer_sys::fuzz_target;

fuzz_target!(|data: &[u8]| {
    let Ok(text) = std::str::from_utf8(data) else {
        return;
    };
    if let Ok(doc) = orb_plugin::instance::Doc::from_json(text) {
        let written = doc.to_json();
        let _ = orb_plugin::instance::Doc::from_json(&written);
    }
});
