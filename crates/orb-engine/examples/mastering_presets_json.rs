//! Generates the online mastering preset library files: the 14 built-in
//! style presets as JSON plus `mastering/index.json`, for the
//! `reborn-338-samples` repository.
//!
//! Usage: `cargo run -p orb-engine --example mastering_presets_json -- <dir>`
//! writes `<dir>/mastering/presets/<id>.json` and `<dir>/mastering/index.json`.
//! The generated names are the built-in presets' on purpose: in the app,
//! a remote preset with the same name replaces the built-in (override),
//! so republishing this index updates the style presets of every
//! installed app. New preset: add the file and the index entry in the
//! repository (SHA-256 + size) — no app changes. Names are at most 64
//! bytes (the song's `MBUS` chunk limit).

use orb_engine::mastering::MasterBusSettings;
use sha2::{Digest, Sha256};

fn slug(name: &str) -> String {
    name.to_lowercase().replace(' ', "-")
}

fn main() {
    let dir = std::env::args()
        .nth(1)
        .expect("usage: mastering_presets_json <samples-repo-dir>");
    let presets_dir = std::path::Path::new(&dir).join("mastering/presets");
    std::fs::create_dir_all(&presets_dir).unwrap();
    let mut entries = Vec::new();
    for preset in MasterBusSettings::PRESETS {
        let name = preset.name();
        assert!(
            name.len() <= 64,
            "preset \"{name}\": name with {} bytes exceeds the 64-byte limit \
             do chunk MBUS; encurte o nome",
            name.len()
        );
        let id = slug(name);
        let body = serde_json::json!({
            "format": "reborn-mastering-preset",
            "version": 1,
            "id": id,
            "name": name,
            "style": id,
            "master_bus": MasterBusSettings::preset(preset),
        });
        let text = serde_json::to_string_pretty(&body).unwrap() + "\n";
        std::fs::write(presets_dir.join(format!("{id}.json")), &text).unwrap();
        let sha256: String = Sha256::digest(text.as_bytes())
            .iter()
            .map(|b| format!("{b:02x}"))
            .collect();
        entries.push(serde_json::json!({
            "id": id,
            "name": name,
            "style": id,
            "file": format!("mastering/presets/{id}.json"),
            "sha256": sha256,
            "size": text.len(),
        }));
        println!("{id}: {} bytes", text.len());
    }
    let index = serde_json::json!({
        "format": "reborn-mastering-preset-index",
        "version": 1,
        "presets": entries,
    });
    let index_path = std::path::Path::new(&dir).join("mastering/index.json");
    std::fs::write(
        &index_path,
        serde_json::to_string_pretty(&index).unwrap() + "\n",
    )
    .unwrap();
    println!("index: {}", index_path.display());
}
