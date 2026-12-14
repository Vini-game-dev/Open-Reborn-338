//! Web autosave record + GitHub save/contribution plan (pure, native-tested).
//! The page glue lives in `crate::web` (wasm32): IndexedDB + fetch.
//!
//! Cause of "Autosave falhou (armazenamento cheio?)" on every sample
//! change (Elton 14/12): the composed `.rbs` carries the 707 kit's
//! samples in its SMPL chunk (cap 16 MiB), base64-inflated into
//! `localStorage` (~5 MB quota) — any real kit overflowed it. Fix, two
//! belts: the record lives in IndexedDB (quota orders of magnitude
//! larger; full song, exact restore), and only the no-IndexedDB
//! fallback stores a named library kit BY REFERENCE (kit name only,
//! [`strip_kit_samples`]; restore re-downloads/loads it via
//! `App::kit_restore`) in localStorage. The legacy localStorage
//! record is migrated on read and deleted, freeing the quota it ate.

use serde::{Deserialize, Serialize};

pub const AUTOSAVE_KEY: &str = "/Reborn-338/autosave.json";
pub const GITHUB_KEY: &str = "/Reborn-338/github.json";
/// Contribution target: songs land here only through a reviewed pull request.
pub const CONTRIB_REPO: &str = "esaaraujo-lab/rb-songs";
pub const CONTRIB_DIR: &str = "songs/Contribuicoes";

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Autosave {
    pub v: u32,
    pub name: String,
    pub modified: bool,
    /// The composed `.rbs`, base64url without padding.
    pub song: String,
}

impl Autosave {
    pub fn encode(name: &str, modified: bool, bytes: &[u8]) -> String {
        let r = Autosave {
            v: 1,
            name: name.into(),
            modified,
            song: crate::collection::base64url(bytes),
        };
        serde_json::to_string(&r).unwrap_or_default()
    }
    pub fn decode(text: &str) -> Option<(String, bool, Vec<u8>)> {
        let r: Autosave = serde_json::from_str(text).ok()?;
        if r.v != 1 {
            return None;
        }
        Some((r.name, r.modified, crate::collection::unbase64url(&r.song)?))
    }
}

/// Restore only on a plain load: a `?song=`/`?mod=` link or radio wins over the autosave.
pub fn should_restore(has_link: bool, radio: bool) -> bool {
    !has_link && !radio
}

/// Autosave cadence: while modified, compose at most every 2 s and write
/// only when the bytes changed (hash); `ok` means the stored record holds
/// the current edits. An unmodified document never overwrites the record
/// (opening a link must not erase work in progress), except the
/// modified->saved transition, which writes the saved state once.
#[derive(Clone, Copy, Debug)]
pub struct AutosaveClock {
    pub last_write: f64,
    pub last_hash: u64,
    pub was_modified: bool,
    pub ok: bool,
    /// Hash of the write in flight (IndexedDB is async); 0 = none.
    pub pending_hash: u64,
    /// Hash whose write already failed: not retried (and not re-reported)
    /// until the bytes change.
    pub failed_hash: u64,
}
impl Default for AutosaveClock {
    fn default() -> Self {
        // first edit writes at once; the cadence only throttles later writes
        AutosaveClock {
            last_write: -10.0,
            last_hash: 0,
            was_modified: false,
            ok: false,
            pending_hash: 0,
            failed_hash: 0,
        }
    }
}
impl AutosaveClock {
    pub fn due(&self, modified: bool, now: f64) -> bool {
        (modified || self.was_modified) && now - self.last_write >= 2.0
    }
}
pub fn hash(bytes: &[u8]) -> u64 {
    // FNV-1a, enough to tell edits apart
    bytes.iter().fold(0xcbf29ce484222325u64, |h, b| {
        (h ^ u64::from(*b)).wrapping_mul(0x100000001b3)
    })
}

/// Store a named library kit BY REFERENCE in the autosave: drop the
/// SMPL lane/alternate sample bytes, keep patterns/params/song and the
/// kit NAME — restore re-loads the kit by name (`App::kit_restore`:
/// embedded at once, remote by verified download/cache). "User"
/// (imported samples, no library entry) and an unnamed sampler keep
/// their bytes; IndexedDB holds them. Returns bytes dropped. The
/// user's own Save is untouched: this only shapes the autosave copy.
pub fn strip_kit_samples(song: &mut rbs::Song) -> usize {
    let Some(smpl) = &mut song.smpl else { return 0 };
    if smpl.kit.is_empty() || smpl.kit == "User" {
        return 0;
    }
    let mut dropped = 0;
    for lane in smpl.lanes.iter_mut().chain(smpl.alt.iter_mut()) {
        if let Some(l) = lane.take() {
            dropped += l.bytes.len();
        }
    }
    dropped
}

// ---- GitHub -----------------------------------------------------------------

/// What the user typed in the dialog; the token is theirs, kept only in their
/// browser's localStorage, sent only to api.github.com. Never in code/chat.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct GithubForm {
    pub repo: String,   // owner/name, own repo for direct save
    pub path: String,   // path in repo, e.g. songs/Minha.rbs
    pub author: String, // credit name for contributions
    #[serde(default)]
    pub token: String,
    #[serde(default)]
    pub remember: bool,
}

/// Standard Base64 with padding (GitHub Contents API), unlike base64url.
pub fn base64_std(bytes: &[u8]) -> String {
    const A: &[u8] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = String::new();
    for c in bytes.chunks(3) {
        let n = c.iter().fold(0u32, |a, b| (a << 8) | u32::from(*b)) << (8 * (3 - c.len()));
        for i in 0..4 {
            out.push(if i <= c.len() {
                A[(n >> (18 - 6 * i)) as usize & 63] as char
            } else {
                '='
            });
        }
    }
    out
}
/// Percent-encode one URL path (segments keep their slashes).
pub fn encode_path(s: &str) -> String {
    s.bytes()
        .map(|b| match b {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' | b'/' => {
                (b as char).to_string()
            }
            _ => format!("%{b:02X}"),
        })
        .collect()
}
pub fn valid_repo(s: &str) -> bool {
    let mut it = s.trim().split('/');
    matches!((it.next(), it.next(), it.next()),
        (Some(o), Some(n), None) if !o.is_empty() && !n.is_empty()
            && o != "." && o != ".." && n != "." && n != ".."
            && s.chars().all(|c| c.is_ascii_alphanumeric() || "-_./".contains(c)))
}
pub fn valid_path(s: &str) -> bool {
    let s = s.trim();
    s.ends_with(".rbs") && !s.starts_with('/') && !s.contains("..") && !s.contains('\\')
}

/// One GitHub REST call of the plan.
#[derive(Clone, Debug, PartialEq)]
pub struct GhCall {
    pub method: &'static str,
    pub url: String,
    pub body: serde_json::Value,
}

/// Direct save to the user's own repo: create/update the file (Contents API).
/// `sha` is the existing file's blob sha when updating.
pub fn direct_save(form: &GithubForm, bytes: &[u8], sha: Option<&str>) -> Result<GhCall, String> {
    if !valid_repo(&form.repo) {
        return Err("Repositório no formato dono/nome.".into());
    }
    if !valid_path(&form.path) {
        return Err("Caminho deve terminar em .rbs, sem .. nem barra inicial.".into());
    }
    let mut body = serde_json::json!({
        "message": format!("Reborn 338: {}", form.path.trim()),
        "content": base64_std(bytes),
    });
    if let Some(sha) = sha {
        body["sha"] = sha.into();
    }
    Ok(GhCall {
        method: "PUT",
        url: format!(
            "https://api.github.com/repos/{}/contents/{}",
            form.repo.trim(),
            encode_path(form.path.trim())
        ),
        body,
    })
}

/// Contribution by any user, no write access to the main repo:
/// fork -> branch in the fork -> commit file -> pull request (moderation +
/// author credit in the PR body). `user` is the authenticated login.
pub fn contribution_plan(
    form: &GithubForm,
    user: &str,
    fork: &str,
    branch: &str,
    base_sha: &str,
    existing_sha: Option<&str>,
    bytes: &[u8],
) -> Result<Vec<GhCall>, String> {
    if user.is_empty() || branch.is_empty() {
        return Err("Usuário/branch vazios.".into());
    }
    let file = form.path.trim().rsplit('/').next().unwrap_or("musica.rbs");
    if !valid_path(file) {
        return Err("Nome do arquivo deve terminar em .rbs.".into());
    }
    let author = if form.author.trim().is_empty() {
        user
    } else {
        form.author.trim()
    };
    Ok(vec![
        GhCall {
            method: "POST",
            url: format!("https://api.github.com/repos/{CONTRIB_REPO}/forks"),
            body: serde_json::json!({}),
        },
        GhCall {
            method: "POST",
            url: format!("https://api.github.com/repos/{fork}/git/refs"),
            body: serde_json::json!({"ref": format!("refs/heads/{branch}"), "sha": base_sha}),
        },
        GhCall {
            method: "PUT",
            url: format!(
                "https://api.github.com/repos/{fork}/contents/{CONTRIB_DIR}/{}",
                encode_path(file)
            ),
            body: {
                let mut b = serde_json::json!({
                "message": format!("Contribuição Reborn 338: {file} (por {author})"),
                "content": base64_std(bytes),
                "branch": branch,
                });
                if let Some(sha) = existing_sha {
                    b["sha"] = sha.into();
                }
                b
            },
        },
        GhCall {
            method: "POST",
            url: format!("https://api.github.com/repos/{CONTRIB_REPO}/pulls"),
            body: serde_json::json!({
                "title": format!("Música: {file}"),
                "head": format!("{user}:{branch}"),
                "base": "main",
                "body": format!("Faixa feita na web do Reborn 338.\n\nAutor: {author} (@{user})\nArquivo: {CONTRIB_DIR}/{file}\n\nRevisão/moderação antes do merge."),
            }),
        },
    ])
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn autosave_round_trip_and_old_garbage() {
        let t = Autosave::encode("Minha.rbs", true, b"RB40bytes\x00\xff");
        assert_eq!(
            Autosave::decode(&t),
            Some(("Minha.rbs".into(), true, b"RB40bytes\x00\xff".to_vec()))
        );
        assert_eq!(Autosave::decode("lixo"), None);
        assert!(should_restore(false, false) && !should_restore(true, false));
    }
    #[test]
    fn debounce() {
        let c = AutosaveClock {
            last_write: 10.0,
            ..Default::default()
        };
        assert!(!c.due(false, 20.0)); // unmodified never overwrites
        assert!(c.due(true, 20.0));
        assert!(AutosaveClock::default().due(true, 0.5)); // first edit writes at once
        assert!(!c.due(true, 11.0));
        let saved = AutosaveClock {
            was_modified: true,
            ..c
        };
        assert!(saved.due(false, 20.0)); // saved transition writes once
        assert_ne!(hash(b"a"), hash(b"b"));
        assert_eq!(base64_std(&[0xfb, 0xff, 0xfe]), "+//+");
        assert_eq!(
            encode_path("songs/Minha Música.rbs"),
            "songs/Minha%20M%C3%BAsica.rbs"
        );
    }
    fn empty_smpl() -> rbs::Smpl {
        rbs::Smpl {
            patterns: [0; rbs::SMPL_PATTERNS_LEN],
            params: [0; rbs::SMPL_PARAMS_LEN],
            lanes: std::array::from_fn(|_| None),
            ext: std::array::from_fn(|_| rbs::SmplPatternExt::default()),
            song: Vec::new(),
            kit: String::new(),
            alt: std::array::from_fn(|_| None),
        }
    }
    #[test]
    fn named_kit_is_stored_by_reference_user_samples_keep_bytes() {
        let lane = |n: &str| {
            Some(rbs::SmplLane {
                name: n.into(),
                format: "wav".into(),
                bytes: vec![7u8; 100_000],
            })
        };
        let mut song = rbs::Song::empty();
        let mut smpl = empty_smpl();
        smpl.kit = "Techno 1A 01".into();
        smpl.lanes[0] = lane("BD");
        smpl.alt[0] = lane("BD2");
        song.smpl = Some(smpl);
        let full = song.write().unwrap().len();
        assert_eq!(strip_kit_samples(&mut song), 200_000);
        let smpl = song.smpl.as_ref().unwrap();
        assert_eq!(smpl.kit, "Techno 1A 01"); // the reference survives
        assert!(smpl.lanes.iter().all(|l| l.is_none()));
        assert!(
            song.write().unwrap().len() < full / 4,
            "sem os bytes do kit"
        );
        assert!(Autosave::encode("x.rbs", true, &song.write().unwrap()).len() < 100_000);
        // "User": imported samples exist nowhere else — bytes stay
        let mut song = rbs::Song::empty();
        let mut smpl = empty_smpl();
        smpl.kit = "User".into();
        smpl.lanes[0] = lane("mine");
        song.smpl = Some(smpl);
        assert_eq!(strip_kit_samples(&mut song), 0);
        assert!(song.smpl.unwrap().lanes[0].is_some());
    }
    #[test]
    fn github_plans() {
        let f = GithubForm {
            repo: "eu/minhas".into(),
            path: "songs/A.rbs".into(),
            author: "Eu".into(),
            token: String::new(),
            remember: false,
        };
        let d = direct_save(&f, b"x", None).unwrap();
        assert_eq!(d.method, "PUT");
        assert!(d.url.contains("eu/minhas/contents/songs/A.rbs"));
        let p = contribution_plan(&f, "eu", "eu/rb-songs", "contrib-a", "abc", None, b"x").unwrap();
        assert_eq!(p.len(), 4);
        assert!(p[3].url.ends_with("/pulls"));
        assert!(p[3].body["body"].as_str().unwrap().contains("Autor: Eu"));
        assert!(
            direct_save(
                &GithubForm {
                    repo: "sem-barra".into(),
                    ..f.clone()
                },
                b"x",
                None
            )
            .is_err()
        );
    }
}
