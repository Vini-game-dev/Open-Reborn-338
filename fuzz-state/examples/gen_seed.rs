//! Writes the committed corpus seed under `fuzz-state/corpus/plugin_state/`:
//! a new song's full state document
//! (the committed seed is the minimal document; this regenerates the
//! full one). Run from the repository root:
//! `cargo run --manifest-path fuzz-state/Cargo.toml --example gen_seed`.
//! Regenerate only when the state format changes; the seed is committed.

fn main() {
    let state = orb_plugin::instance::Doc::new_song().to_json();
    assert!(orb_plugin::instance::Doc::from_json(&state).is_ok());
    let dir = std::path::Path::new("fuzz-state/corpus/plugin_state");
    std::fs::create_dir_all(dir).expect("corpus dir");
    std::fs::write(dir.join("new-song-state.json"), &state).expect("seed file");
    println!("plugin_state/new-song-state.json: {} bytes", state.len());
}
