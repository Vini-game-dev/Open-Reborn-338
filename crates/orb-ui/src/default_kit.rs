//! The 707's default kit: the hard-techno one-shots a new song opens with,
//! so the 707 is never silent on a fresh song (Elton's order, 2026-12-05:
//! "a new song opens with the kit already loaded, no LOAD").
//!
//! The eleven WAVs are the starter kit the kit front delivered
//! (`~/workspace/samples/kit-inicial-hard-techno/`, KIT.md), except BD: the
//! 707's own kick from the 707 pack (`reborn-338-samples`, samples/707) —
//! 0.23 s, RMS 0.35, crest 2.6, almost no sub tail — lighter than the old
//! Riemann Hard Techno kick (0.41 s, RMS 0.51, crest 1.9), by Elton's order
//! (2026-12-07: kicks not so heavy for the default bank). SD/CP/CH/OH/CC/RC
//! are Black Octopus Hard Groove (snare Vresh, clap Formed, closed hat
//! Faktum, open hat Lampah, crash Pret, ride Lettuce); LT/MT/HT are
//! kortex-tom-004/008/001 and RS is rimshot-004, all from the
//! reborn-338-samples repo — the toms were chosen by duration (longest =
//! lowest), not by listening, as recorded in KIT.md. All stereo
//! 44.1 kHz — the eleven lanes 24-bit, the alternates below
//! 24/16/24/16-bit in BD2/SD2/RS2/CP2 order — ~4.8 MiB in total, well
//! under the 16 MiB SMPL cap, so a new song saves byte-identically to a
//! song whose samples were LOADed by hand.
//!
//! The alternate samples (BD2/SD2/RS2/CP2, the ALT step's sound) are
//! kortex-punch-kick-006, kortex-snare-007, kortex-percussion-079 and
//! kortex-clap-032 from the same reborn-338-samples hard-techno pool,
//! copied byte for byte: the kortex family of the toms, peaks ~0.89 like
//! the lanes they alternate with, and no source any embedded kit already
//! uses. A fresh song's ALT is a different sound, not a louder hit, on
//! the default kit too.
//!
//! The kit is embedded like the standard mod (`assets/Standard.rbm` via
//! `include_bytes!` in `crates/rbm/src/standard.rs`) and loaded in
//! [`App::fresh`](crate::app::App::fresh) only: a new song's panel gets the
//! kit, a song opened afterwards replaces the panel through its own SMPL chunk
//! or `clear_sampler`, so old songs stay byte-identical.

use std::sync::Arc;

use orb_engine::tr909::{BD, CC, CH, CP, HT, LT, MT, OH, RC, RS, SD};

use crate::model::SampleRef;

/// The kit's lanes, in lane order: (lane 0..=10, file name, WAV bytes).
/// Lane is the 909 column minus one (`sampler_samples` is indexed 0..=10).
pub const KIT: [(usize, &str, &[u8]); 11] = [
    (
        BD - 1,
        "BD.wav",
        include_bytes!("../../../assets/samples/default-kit/BD.wav"),
    ),
    (
        SD - 1,
        "SD.wav",
        include_bytes!("../../../assets/samples/default-kit/SD.wav"),
    ),
    (
        LT - 1,
        "LT.wav",
        include_bytes!("../../../assets/samples/default-kit/LT.wav"),
    ),
    (
        MT - 1,
        "MT.wav",
        include_bytes!("../../../assets/samples/default-kit/MT.wav"),
    ),
    (
        HT - 1,
        "HT.wav",
        include_bytes!("../../../assets/samples/default-kit/HT.wav"),
    ),
    (
        RS - 1,
        "RS.wav",
        include_bytes!("../../../assets/samples/default-kit/RS.wav"),
    ),
    (
        CP - 1,
        "CP.wav",
        include_bytes!("../../../assets/samples/default-kit/CP.wav"),
    ),
    (
        CH - 1,
        "CH.wav",
        include_bytes!("../../../assets/samples/default-kit/CH.wav"),
    ),
    (
        OH - 1,
        "OH.wav",
        include_bytes!("../../../assets/samples/default-kit/OH.wav"),
    ),
    (
        CC - 1,
        "CC.wav",
        include_bytes!("../../../assets/samples/default-kit/CC.wav"),
    ),
    (
        RC - 1,
        "RC.wav",
        include_bytes!("../../../assets/samples/default-kit/RC.wav"),
    ),
];

/// One embedded kit of the 707's kit bar: a name and its eleven lanes.
/// Style kits (techno, hard techno, schranz, drum and bass) are built by
/// `tools/707-kits/build_kits.py` from the author's sample library
/// (reborn-338-samples + Drive pool), pure AIFF, unique source per lane;
/// provenance per sample is in `assets/samples/kits/catalog.json`. Only
/// own or free samples with credit are embedded — factory libraries
/// (Ableton/Kontakt/BFD/Reason) stay in the user's local library and
/// enter by LOAD/drag-drop, never in the repository.
pub struct KitDef {
    pub name: &'static str,
    pub lanes: &'static [(usize, &'static str, &'static [u8])],
    /// The alternate samples (BD2/SD2/RS2/CP2), (alt slot, name, bytes)
    /// in `rbs::SMPL_ALT_LANES` order; every embedded kit carries all
    /// four, so its ALT steps play the alternate, not a strong hit.
    pub alt: &'static [(usize, &'static str, &'static [u8])],
}

const DEFAULT_KIT_ALT: [(usize, &str, &[u8]); 4] = [
    (
        0,
        "BD2.wav",
        include_bytes!("../../../assets/samples/default-kit/BD2.wav"),
    ),
    (
        1,
        "SD2.wav",
        include_bytes!("../../../assets/samples/default-kit/SD2.wav"),
    ),
    (
        2,
        "RS2.wav",
        include_bytes!("../../../assets/samples/default-kit/RS2.wav"),
    ),
    (
        3,
        "CP2.wav",
        include_bytes!("../../../assets/samples/default-kit/CP2.wav"),
    ),
];

const TECHNO_01: [(usize, &str, &[u8]); 11] = [
    (
        0,
        "BD.aif",
        include_bytes!("../../../assets/samples/kits/techno-01/BD.aif"),
    ),
    (
        1,
        "SD.aif",
        include_bytes!("../../../assets/samples/kits/techno-01/SD.aif"),
    ),
    (
        2,
        "LT.aif",
        include_bytes!("../../../assets/samples/kits/techno-01/LT.aif"),
    ),
    (
        3,
        "MT.aif",
        include_bytes!("../../../assets/samples/kits/techno-01/MT.aif"),
    ),
    (
        4,
        "HT.aif",
        include_bytes!("../../../assets/samples/kits/techno-01/HT.aif"),
    ),
    (
        5,
        "RS.aif",
        include_bytes!("../../../assets/samples/kits/techno-01/RS.aif"),
    ),
    (
        6,
        "CP.aif",
        include_bytes!("../../../assets/samples/kits/techno-01/CP.aif"),
    ),
    (
        7,
        "CH.aif",
        include_bytes!("../../../assets/samples/kits/techno-01/CH.aif"),
    ),
    (
        8,
        "OH.aif",
        include_bytes!("../../../assets/samples/kits/techno-01/OH.aif"),
    ),
    (
        9,
        "CC.aif",
        include_bytes!("../../../assets/samples/kits/techno-01/CC.aif"),
    ),
    (
        10,
        "RC.aif",
        include_bytes!("../../../assets/samples/kits/techno-01/RC.aif"),
    ),
];

const HARD_TECHNO_01: [(usize, &str, &[u8]); 11] = [
    (
        0,
        "BD.aif",
        include_bytes!("../../../assets/samples/kits/hard-techno-01/BD.aif"),
    ),
    (
        1,
        "SD.aif",
        include_bytes!("../../../assets/samples/kits/hard-techno-01/SD.aif"),
    ),
    (
        2,
        "LT.aif",
        include_bytes!("../../../assets/samples/kits/hard-techno-01/LT.aif"),
    ),
    (
        3,
        "MT.aif",
        include_bytes!("../../../assets/samples/kits/hard-techno-01/MT.aif"),
    ),
    (
        4,
        "HT.aif",
        include_bytes!("../../../assets/samples/kits/hard-techno-01/HT.aif"),
    ),
    (
        5,
        "RS.aif",
        include_bytes!("../../../assets/samples/kits/hard-techno-01/RS.aif"),
    ),
    (
        6,
        "CP.aif",
        include_bytes!("../../../assets/samples/kits/hard-techno-01/CP.aif"),
    ),
    (
        7,
        "CH.aif",
        include_bytes!("../../../assets/samples/kits/hard-techno-01/CH.aif"),
    ),
    (
        8,
        "OH.aif",
        include_bytes!("../../../assets/samples/kits/hard-techno-01/OH.aif"),
    ),
    (
        9,
        "CC.aif",
        include_bytes!("../../../assets/samples/kits/hard-techno-01/CC.aif"),
    ),
    (
        10,
        "RC.aif",
        include_bytes!("../../../assets/samples/kits/hard-techno-01/RC.aif"),
    ),
];

const SCHRANZ_01: [(usize, &str, &[u8]); 11] = [
    (
        0,
        "BD.aif",
        include_bytes!("../../../assets/samples/kits/schranz-01/BD.aif"),
    ),
    (
        1,
        "SD.aif",
        include_bytes!("../../../assets/samples/kits/schranz-01/SD.aif"),
    ),
    (
        2,
        "LT.aif",
        include_bytes!("../../../assets/samples/kits/schranz-01/LT.aif"),
    ),
    (
        3,
        "MT.aif",
        include_bytes!("../../../assets/samples/kits/schranz-01/MT.aif"),
    ),
    (
        4,
        "HT.aif",
        include_bytes!("../../../assets/samples/kits/schranz-01/HT.aif"),
    ),
    (
        5,
        "RS.aif",
        include_bytes!("../../../assets/samples/kits/schranz-01/RS.aif"),
    ),
    (
        6,
        "CP.aif",
        include_bytes!("../../../assets/samples/kits/schranz-01/CP.aif"),
    ),
    (
        7,
        "CH.aif",
        include_bytes!("../../../assets/samples/kits/schranz-01/CH.aif"),
    ),
    (
        8,
        "OH.aif",
        include_bytes!("../../../assets/samples/kits/schranz-01/OH.aif"),
    ),
    (
        9,
        "CC.aif",
        include_bytes!("../../../assets/samples/kits/schranz-01/CC.aif"),
    ),
    (
        10,
        "RC.aif",
        include_bytes!("../../../assets/samples/kits/schranz-01/RC.aif"),
    ),
];

const DRUM_AND_BASS_01: [(usize, &str, &[u8]); 11] = [
    (
        0,
        "BD.aif",
        include_bytes!("../../../assets/samples/kits/drum-and-bass-01/BD.aif"),
    ),
    (
        1,
        "SD.aif",
        include_bytes!("../../../assets/samples/kits/drum-and-bass-01/SD.aif"),
    ),
    (
        2,
        "LT.aif",
        include_bytes!("../../../assets/samples/kits/drum-and-bass-01/LT.aif"),
    ),
    (
        3,
        "MT.aif",
        include_bytes!("../../../assets/samples/kits/drum-and-bass-01/MT.aif"),
    ),
    (
        4,
        "HT.aif",
        include_bytes!("../../../assets/samples/kits/drum-and-bass-01/HT.aif"),
    ),
    (
        5,
        "RS.aif",
        include_bytes!("../../../assets/samples/kits/drum-and-bass-01/RS.aif"),
    ),
    (
        6,
        "CP.aif",
        include_bytes!("../../../assets/samples/kits/drum-and-bass-01/CP.aif"),
    ),
    (
        7,
        "CH.aif",
        include_bytes!("../../../assets/samples/kits/drum-and-bass-01/CH.aif"),
    ),
    (
        8,
        "OH.aif",
        include_bytes!("../../../assets/samples/kits/drum-and-bass-01/OH.aif"),
    ),
    (
        9,
        "CC.aif",
        include_bytes!("../../../assets/samples/kits/drum-and-bass-01/CC.aif"),
    ),
    (
        10,
        "RC.aif",
        include_bytes!("../../../assets/samples/kits/drum-and-bass-01/RC.aif"),
    ),
];

const TECHNO_01_ALT: [(usize, &str, &[u8]); 4] = [
    (
        0,
        "BD2.aif",
        include_bytes!("../../../assets/samples/kits/techno-01/BD2.aif"),
    ),
    (
        1,
        "SD2.aif",
        include_bytes!("../../../assets/samples/kits/techno-01/SD2.aif"),
    ),
    (
        2,
        "RS2.aif",
        include_bytes!("../../../assets/samples/kits/techno-01/RS2.aif"),
    ),
    (
        3,
        "CP2.aif",
        include_bytes!("../../../assets/samples/kits/techno-01/CP2.aif"),
    ),
];

const HARD_TECHNO_01_ALT: [(usize, &str, &[u8]); 4] = [
    (
        0,
        "BD2.aif",
        include_bytes!("../../../assets/samples/kits/hard-techno-01/BD2.aif"),
    ),
    (
        1,
        "SD2.aif",
        include_bytes!("../../../assets/samples/kits/hard-techno-01/SD2.aif"),
    ),
    (
        2,
        "RS2.aif",
        include_bytes!("../../../assets/samples/kits/hard-techno-01/RS2.aif"),
    ),
    (
        3,
        "CP2.aif",
        include_bytes!("../../../assets/samples/kits/hard-techno-01/CP2.aif"),
    ),
];

const SCHRANZ_01_ALT: [(usize, &str, &[u8]); 4] = [
    (
        0,
        "BD2.aif",
        include_bytes!("../../../assets/samples/kits/schranz-01/BD2.aif"),
    ),
    (
        1,
        "SD2.aif",
        include_bytes!("../../../assets/samples/kits/schranz-01/SD2.aif"),
    ),
    (
        2,
        "RS2.aif",
        include_bytes!("../../../assets/samples/kits/schranz-01/RS2.aif"),
    ),
    (
        3,
        "CP2.aif",
        include_bytes!("../../../assets/samples/kits/schranz-01/CP2.aif"),
    ),
];

const DRUM_AND_BASS_01_ALT: [(usize, &str, &[u8]); 4] = [
    (
        0,
        "BD2.aif",
        include_bytes!("../../../assets/samples/kits/drum-and-bass-01/BD2.aif"),
    ),
    (
        1,
        "SD2.aif",
        include_bytes!("../../../assets/samples/kits/drum-and-bass-01/SD2.aif"),
    ),
    (
        2,
        "RS2.aif",
        include_bytes!("../../../assets/samples/kits/drum-and-bass-01/RS2.aif"),
    ),
    (
        3,
        "CP2.aif",
        include_bytes!("../../../assets/samples/kits/drum-and-bass-01/CP2.aif"),
    ),
];

/// Every embedded kit, in kit-bar order (append-only; names mirror
/// `model::SAMPLER_KITS` before "User").
pub const KITS: &[KitDef] = &[
    KitDef {
        name: "Kit Padrão 01",
        lanes: &KIT,
        alt: &DEFAULT_KIT_ALT,
    },
    KitDef {
        name: "Techno 01",
        lanes: &TECHNO_01,
        alt: &TECHNO_01_ALT,
    },
    KitDef {
        name: "Hard Techno 01",
        lanes: &HARD_TECHNO_01,
        alt: &HARD_TECHNO_01_ALT,
    },
    KitDef {
        name: "Schranz 01",
        lanes: &SCHRANZ_01,
        alt: &SCHRANZ_01_ALT,
    },
    KitDef {
        name: "Drum and Bass 01",
        lanes: &DRUM_AND_BASS_01,
        alt: &DRUM_AND_BASS_01_ALT,
    },
];

/// The embedded kit of that name, if any ("User" has none: it keeps the
/// lanes as they are).
pub fn kit_by_name(name: &str) -> Option<&'static KitDef> {
    KITS.iter().find(|k| k.name == name)
}

impl KitDef {
    /// The kit as the panel's lane map: (lane, [`SampleRef`]).
    pub fn samples(&self) -> Vec<(usize, SampleRef)> {
        sample_refs(self.lanes)
    }

    /// The kit's alternate samples as the panel's alt map:
    /// (alt slot, [`SampleRef`]).
    pub fn alt_samples(&self) -> Vec<(usize, SampleRef)> {
        sample_refs(self.alt)
    }
}

fn sample_refs(lanes: &[(usize, &'static str, &'static [u8])]) -> Vec<(usize, SampleRef)> {
    lanes
        .iter()
        .map(|(lane, name, bytes)| {
            (
                *lane,
                SampleRef {
                    name: (*name).into(),
                    format: name
                        .rsplit('.')
                        .next()
                        .unwrap_or("wav")
                        .to_ascii_lowercase(),
                    bytes: Arc::new(bytes.to_vec()),
                },
            )
        })
        .collect()
}

/// The default kit as the panel's lane map: (lane, [`SampleRef`]).
pub fn samples() -> [(usize, SampleRef); 11] {
    KIT.map(|(lane, name, bytes)| {
        (
            lane,
            SampleRef {
                name: name.into(),
                format: "wav".into(),
                bytes: Arc::new(bytes.to_vec()),
            },
        )
    })
}

#[cfg(test)]
mod tests {
    use orb_engine::studio::audio_file::Wave;

    use super::*;

    #[test]
    fn kit_has_eleven_lanes_on_the_right_columns() {
        let lanes: Vec<usize> = KIT.iter().map(|(lane, _, _)| *lane).collect();
        assert_eq!(
            lanes,
            vec![0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10],
            "BD SD LT MT HT RS CP CH OH CC RC"
        );
        let names: Vec<&str> = KIT.iter().map(|(_, name, _)| *name).collect();
        assert_eq!(
            names,
            [
                "BD.wav", "SD.wav", "LT.wav", "MT.wav", "HT.wav", "RS.wav", "CP.wav", "CH.wav",
                "OH.wav", "CC.wav", "RC.wav"
            ]
        );
    }

    #[test]
    fn kit_samples_decode_and_fit_the_smpl_cap() {
        let mut total = 0usize;
        for (lane, name, bytes) in KIT {
            assert!(!bytes.is_empty(), "{name} is empty");
            let wave = Wave::decode(bytes).unwrap_or_else(|e| panic!("{name}: {e}"));
            // decode resamples to stereo f32 frames at 44.1 kHz; the source
            // format (stereo 24-bit 44.1 kHz) was verified with python `wave`
            assert!(!wave.frames.is_empty(), "{name}: no frames");
            assert!(lane < 11, "{name}: lane {lane} out of range");
            total += bytes.len();
        }
        assert!(
            total <= crate::model::SAMPLE_TOTAL_CAP,
            "kit {total} bytes over the {} byte SMPL cap",
            crate::model::SAMPLE_TOTAL_CAP
        );
    }

    #[test]
    fn style_kits_are_complete_unique_and_decode() {
        use std::collections::HashSet;
        assert_eq!(KITS.len(), 5);
        let mut seen: HashSet<&[u8]> = HashSet::new();
        for kit in KITS {
            assert_eq!(kit.lanes.len(), 11, "{}", kit.name);
            let mut total = 0usize;
            for (i, (lane, name, bytes)) in kit.lanes.iter().enumerate() {
                assert_eq!(*lane, i, "{} {name}", kit.name);
                assert!(
                    seen.insert(bytes),
                    "{} {name} duplicates another lane",
                    kit.name
                );
                let wave =
                    Wave::decode(bytes).unwrap_or_else(|e| panic!("{} {name}: {e}", kit.name));
                assert!(!wave.frames.is_empty(), "{} {name}", kit.name);
                total += bytes.len();
            }
            // the alternate samples: every embedded kit, the default
            // included, carries BD2/SD2/RS2/CP2 whole (the ALT step's
            // sound), each a distinct source from every lane and alt
            assert_eq!(kit.alt.len(), 4, "{}", kit.name);
            for (i, (slot, name, bytes)) in kit.alt.iter().enumerate() {
                assert_eq!(*slot, i, "{} {name}", kit.name);
                assert_eq!(
                    name.split('.').next(),
                    Some(["BD2", "SD2", "RS2", "CP2"][i]),
                    "{} {name}",
                    kit.name
                );
                assert!(
                    seen.insert(bytes),
                    "{} {name} duplicates another lane",
                    kit.name
                );
                let wave =
                    Wave::decode(bytes).unwrap_or_else(|e| panic!("{} {name}: {e}", kit.name));
                assert!(!wave.frames.is_empty(), "{} {name}", kit.name);
                total += bytes.len();
            }
            assert!(total <= crate::model::SAMPLE_TOTAL_CAP, "{}", kit.name);
            assert_eq!(kit_by_name(kit.name).unwrap().name, kit.name);
            assert_eq!(kit.samples().len(), 11);
            assert_eq!(kit.alt_samples().len(), kit.alt.len());
        }
        assert!(kit_by_name("User").is_none());
    }
}
