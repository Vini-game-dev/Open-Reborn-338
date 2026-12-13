//! Sample files: an AIFF (a mod's or a kit's sample) and the PE resources
//! of a DLL carrying AIFF samples. The first byte picks the parser.
#![no_main]

use libfuzzer_sys::fuzz_target;

fuzz_target!(|data: &[u8]| {
    let Some((&pick, rest)) = data.split_first() else {
        return;
    };
    if pick % 2 == 0 {
        if let Ok(sample) = orb_engine::samples::Sample::from_aiff(rest) {
            let _ = sample.frames();
            let _ = sample.audio();
            let _ = sample.padded();
        }
    } else {
        let _ = orb_engine::samples::SampleSet::from_dll(rest);
    }
});
