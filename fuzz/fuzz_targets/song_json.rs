//! The song JSON document (`orb from-json`) and the clipboard pattern
//! document (Edit > Paste Pattern): both read text the user pasted or a
//! file someone else wrote.
#![no_main]

use libfuzzer_sys::fuzz_target;

fuzz_target!(|data: &[u8]| {
    let Ok(text) = std::str::from_utf8(data) else {
        return;
    };
    let _ = rbs::json::parse_strict(text);
    let base = rbs::json::default_song();
    if let Ok(song) = rbs::json::song_from_json(text, &base) {
        // A read song writes back to a document that reads again.
        if let Ok(doc) = rbs::json::song_to_json(&song) {
            let _ = rbs::json::song_from_json(&doc, &base);
        }
        let _ = song.write();
    }
    for device in rbs::json::DEVICES {
        let _ = rbs::json::read_clipboard(text, device);
    }
});
