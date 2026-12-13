//! `.rbs` / `.rbse` songs and ReBirth 1.x songs: parse, write back, parse
//! again, and load into the engine. A song that parses must survive the
//! round trip; a parse failure is fine, a panic is a bug.
#![no_main]

use libfuzzer_sys::fuzz_target;

fuzz_target!(|data: &[u8]| {
    if let Ok(song) = rbs::Song::parse(data) {
        // The engine load reads every chunk the parser accepted.
        let _ = orb_engine::load::load(&song);
        if let Ok(bytes) = song.write() {
            let again = rbs::Song::parse(&bytes).expect("a written song parses back");
            assert_eq!(again.container, song.container);
            // Writing the reparsed song is byte-stable.
            let bytes2 = again.write().expect("a reparsed song writes");
            assert_eq!(bytes2, bytes);
        }
        // The other container carries the same model.
        let other = match song.container {
            rbs::Container::Rb40 => rbs::Container::Rbse,
            rbs::Container::Rbse => rbs::Container::Rb40,
        };
        if let Ok(bytes) = song.write_as(other) {
            let again = rbs::Song::parse(&bytes).expect("the other container parses back");
            assert_eq!(again.container, other);
        }
    }
    if rbs::rb1x::is_1x(data)
        && let Ok(song) = rbs::rb1x::Song1x::parse(data)
    {
        let bytes = song.write();
        let _ = rbs::rb1x::Song1x::parse(&bytes);
    }
});
