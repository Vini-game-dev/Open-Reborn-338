//! Writes the committed corpus seeds under `fuzz/corpus/<target>/`.
//! Run from the repository root: `cargo run --manifest-path fuzz/Cargo.toml
//! --example gen_seeds`. Every seed is a small valid input (or the smallest
//! shape a parser accepts), so a fuzz run starts inside the format instead
//! of spending its budget finding the magic bytes. Regenerate only when a
//! format changes; the seeds are committed.

use std::fs;
use std::path::PathBuf;

fn seed(target: &str, name: &str, bytes: &[u8]) {
    let dir = PathBuf::from("fuzz/corpus").join(target);
    fs::create_dir_all(&dir).expect("corpus dir");
    fs::write(dir.join(name), bytes).expect("seed file");
    println!("{target}/{name}: {} bytes", bytes.len());
}

fn main() {
    // rbs_song: the default song in both containers.
    let song = rbs::json::default_song();
    seed("rbs_song", "default.rbs", &song.write().expect("write"));
    seed(
        "rbs_song",
        "default.rbse",
        &song.write_as(rbs::Container::Rbse).expect("write rbse"),
    );

    // song_json: the default song document and a clipboard pattern.
    seed(
        "song_json",
        "default-song.json",
        rbs::json::song_to_json(&song)
            .expect("song json")
            .as_bytes(),
    );
    let clip =
        rbs::json::clipboard_text("303-1", &rbs::json::Pattern::Tb303(rbs::json::empty_303()))
            .expect("clipboard");
    seed("song_json", "clipboard-303.json", clip.as_bytes());

    // rbm_mod: a packed mod with one small embedded file, and its manifest.
    let manifest = rbm::pack::Manifest {
        info: rbm::Info {
            text: "fuzz seed".into(),
            ftp: String::new(),
            web: String::new(),
            name: "Fuzz Seed".into(),
            version: Some((2, 0, 1)),
        },
        info_raw: None,
        head: None,
        files: vec![rbm::pack::Entry {
            name: "BD".into(),
            path: "BD.aif".into(),
        }],
    };
    let packed = rbm::pack::pack(&manifest, &[aiff_seed()]).expect("pack");
    assert!(rbm::Rbm::parse(packed.clone()).is_ok());
    seed("rbm_mod", "seed.rbm", &packed);
    seed("rbm_mod", "mod.toml", manifest.to_toml().as_bytes());

    // controller_map: the smallest real map of the library, and a minimal
    // index in the library's shape.
    let map = fs::read("controllers/maps/roland-a-30.json").expect("real map");
    seed("controller_map", "roland-a-30.json", &map);
    seed(
        "controller_map",
        "index.json",
        concat!(
            r#"{"format":"reborn-controller-index","version":1,"maps":[{"id":"fuzz","#,
            r#""name":"Fuzz","manufacturer":"Fuzz","model":"Seed","kind":"pads","#,
            r#""port_patterns":["fuzz seed"],"file":"maps/fuzz.json","sha256":"00","#,
            r#""controls":1,"confidence":"community"}]}"#,
        )
        .as_bytes(),
    );

    // midi_message: note on/off, control change and pitch bend, channel 1.
    seed(
        "midi_message",
        "channel-voice.bin",
        &[0x90, 60, 100, 0x80, 60, 0, 0xB0, 74, 64, 0xE0, 0, 64],
    );

    // samples_aiff_pe: a minimal AIFF (pick byte even) and a bare MZ/PE
    // header shape (pick byte odd).
    let mut aiff = vec![0u8];
    aiff.extend_from_slice(&aiff_seed());
    assert!(orb_engine::samples::Sample::from_aiff(&aiff[1..]).is_ok());
    seed("samples_aiff_pe", "minimal.aiff", &aiff);
    let mut pe = vec![1u8];
    pe.extend_from_slice(b"MZ");
    pe.resize(1 + 0x80, 0);
    pe.extend_from_slice(b"PE\0\0");
    pe.resize(1 + 0x200, 0);
    seed("samples_aiff_pe", "minimal-pe.bin", &pe);
}

/// A minimal valid AIFF: mono, 16-bit, four frames.
fn aiff_seed() -> Vec<u8> {
    let mut comm = Vec::new();
    comm.extend_from_slice(&1u16.to_be_bytes()); // channels
    comm.extend_from_slice(&4u32.to_be_bytes()); // frames
    comm.extend_from_slice(&16u16.to_be_bytes()); // bits
    comm.extend_from_slice(&[0x40, 0x0E, 0xAC, 0x44, 0, 0, 0, 0, 0, 0]); // 44100 Hz
    let mut ssnd = Vec::new();
    ssnd.extend_from_slice(&0u32.to_be_bytes()); // offset
    ssnd.extend_from_slice(&0u32.to_be_bytes()); // block size
    for s in [0i16, 1000, -1000, 0] {
        ssnd.extend_from_slice(&s.to_be_bytes());
    }
    let body = 4 + (8 + comm.len()) + (8 + ssnd.len());
    let mut out = Vec::new();
    out.extend_from_slice(b"FORM");
    out.extend_from_slice(&(body as u32).to_be_bytes());
    out.extend_from_slice(b"AIFF");
    out.extend_from_slice(b"COMM");
    out.extend_from_slice(&(comm.len() as u32).to_be_bytes());
    out.extend_from_slice(&comm);
    out.extend_from_slice(b"SSND");
    out.extend_from_slice(&(ssnd.len() as u32).to_be_bytes());
    out.extend_from_slice(&ssnd);
    out
}
