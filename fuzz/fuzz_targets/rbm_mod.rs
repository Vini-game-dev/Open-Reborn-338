//! `.rbm` mods: parse the container, read every chunk payload through the
//! embedded key table when there is one, and unpack. The `mod.toml`
//! manifest of an unpacked mod is parsed from the same bytes as text.
#![no_main]

use libfuzzer_sys::fuzz_target;

fuzz_target!(|data: &[u8]| {
    if let Ok(text) = std::str::from_utf8(data)
        && let Ok(manifest) = rbm::pack::Manifest::from_toml(text)
    {
        // The manifest writes back to TOML that reads again.
        let written = manifest.to_toml();
        let _ = rbm::pack::Manifest::from_toml(&written);
    }
    let Ok(mod_file) = rbm::Rbm::parse(data.to_vec()) else {
        return;
    };
    let _ = mod_file.info();
    let _ = mod_file.key_sums();
    let _ = mod_file.key_pages();
    if let Some(table) = rbm::KeyTable::embedded(&mod_file) {
        for chunk in mod_file.chunks() {
            let _ = mod_file.payload(chunk, &table);
            let _ = mod_file.file(chunk, &table);
        }
        let _ = rbm::pack::unpack(&mod_file, &table);
        // The mod's samples parsed as AIFF, over an empty built-in set.
        static BUILTIN: std::sync::OnceLock<orb_engine::samples::SampleSet> =
            std::sync::OnceLock::new();
        let builtin = BUILTIN.get_or_init(|| {
            orb_engine::samples::SampleSet::from_samples(
                (0..orb_engine::samples::COUNT)
                    .map(|_| orb_engine::samples::Sample::from_audio(&[]))
                    .collect(),
            )
        });
        let _ = mod_file.load_samples(&table, builtin);
    }
});
