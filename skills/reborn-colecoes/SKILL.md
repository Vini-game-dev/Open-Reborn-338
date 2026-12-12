# Collections: linked mods and RBS bank — Reborn 338

The mods and the `.rbs` song bank linked into the system: the app lists and opens everything without copying the files in bulk. Owner request (2026-12-06 17:27): "link the mods and the RBS bank from my repository... list all the RBS in the system except the 1999 folder; the others can be listed".

## The repositories and the counts

- **Mods:** `esaaraujo-lab/rb-mods` — **395 `.rbm`**, `mods/` folder.
- **RBS bank:** `esaaraujo-lab/rb-songs` — **6,496 `.rbs`**, `songs/` folder. **Listed: 6,392 RBS + 395 mods.**
- **Elton Matic:** Black Tie (Elton Matic)'s 19 personal `.rbs` go to `songs/Elton Matic/` in rb-songs (with the push: **6,411 listed**). **Elton Matic must be the FIRST choice** (2026-12-06 18:31) — in the song/SONGS collection list, it appears first, before the other folders.

## How they stay linked (the usual mechanism)

- `orb web-index` generates `index.json` at deploy (Pages) and the page downloads **only the used file** from `raw.githubusercontent.com`, with the pinned commit. No bulk copying (shallow clone of one commit, only on cache miss).
- New `--owner` on `orb web-index` (default `pingw33n`); `pages.yml` now clones the owner's forks and combines with `--owner esaaraujo-lab`; `clone-collection.sh` accepts the owner as an optional 1st arg.
- Docs: `docs/web.md` §8 and `docs/ui_spec.md`. Workflow: see `skills/reborn-github-actions/SKILL.md` (the `build` job indexes `rb-songs`/`rb-mods`).

## The excluded folder: 1999

- **Excluded: `songs/propellerheads.se/1999`** (104 files) via the new `--exclude-dir` (repeatable). The folder is not walked and the run **fails if it disappears**, so a rename never silently lists it again.
- **Caveat:** nothing named "Steinberg" exists in the repos (0 paths with "steinberg" in rb-songs) — the 1999 folder is the only plausible interpretation; if another one was meant, it needs pointing out. `propellerheads.se/` has the year folders 1999–2004, and only 1999 is out.

## Elton Matic — state (2026-12-06 18:41)

- **19 of 19 VALID** (CAT RB40) — none refused. **IN THE REPO:** commit `f79013b` (main `4dd959d..f79013b`, verified via API: 19 files in `songs/Elton Matic/`, 767,538 bytes). Total `.rbs` 6,515, **listable 6,411** (1999 with 104 stays excluded).
- **Ordering:** Elton Matic has to be the FIRST choice, but today it would be the SECOND folder (`CaveysRebirthStuff` comes first in both orders — web-index by bytes and browser by lowercase name). Minimal change identified: pin "Elton Matic" first in `browser.rs:401` — front launched, through the normal flow (branch, gates, reviewer, QC, merge).

## MethodintheMad → Elton Matic — pending (2026-12-06 18:57–18:58)

- A search in rb-songs found **19 "MethodintheMad\*" files in 6 folders** (5 in `propellerheads.se/1999/12`, 6 in `2000/1`, 3 in `2000/4`, 2 in `2000/5`, 2 in `2000/6`, 1 in `2000/7`). The 5 from the 1999 folder are today **excluded from the index** and would appear in the app when moved.
- Request: move the 19 to Elton Matic in the repo. The 5 from 1999 go in too (18:58, "Copy those too").
- **Naming decision DECIDED (2026-12-06 18:59, "Black Tie - remix" + "Remove only the Remix"):** the 19 become "Black Tie - \<suffix\>" dropping the trailing RMX (e.g. FremdlingRMX → Fremdling, CarChaseRMX → CarChase; the other suffixes unchanged). Front launched: `git mv` of the 19 to `songs/Elton Matic/` with the new names + commit/push in rb-songs. Expected counts: repo stays at 6,515 `.rbs`; 1999 goes to 99 (104 − 5), listable 6,411 → 6,416; Elton Matic with 38 in the repo.
- **Remove the info too (2026-12-06 19:00):** besides the rename, clear the information fields inside each `.rbs` (title, author, comments — e.g. USRI), leaving them empty, with everything else byte-identical (patterns, TRAK, BPM, SMPL). Verify after cleaning that each file is still valid RB40 with no title/author, with BPM/patterns intact; if where the info lives cannot be determined safely, **stop and report without guessing**.

## Diagnosis: `.rbs` rejected by the app ("not an RB40 song")

Two cases on 2026-12-06, same error — and in both the file was **valid**:

| File | Size | Verified |
|---|---|---|
| `MethodintheMad-FremdlingRMX.rbs` | 24,186 bytes | CAT + RB40 + HEAD + "1997 Propellerhead"; 142 BPM, shuffle 44, song mode |
| `songs/mEHO-XENOVOLT.rbs` | 18,160 bytes | CAT + RB40 + HEAD + "1997 Propellerhead Software" |

- **Diagnosis:** the file is right; the app **did not receive those bytes at offset 0** — another copy on the phone, or build/cache. The error is about what reached the app, not the file.
- **Fix:** refresh the page and open again from the collection; if it persists, ask for the exact file being opened and inspect that copy.
- **Tool trap:** `tools/rbs.py` fails on the SMPL chunk (it does not know the fork chunk) — a tool limitation, not the file's; the Rust loader (`crates/rbs/src/lib.rs`, `Song::parse`) handles SMPL.

## State (2026-12-06)

- Branch `collections-elton-repos`, commit `c42422d` (7 files) → rebase `3233e8f` → **merged into main `2f8bd4d`** (fast-forward, 2 commits). Gates: `cargo test -p orb-cli` 109/109 (includes the new `owner_and_excluded_dir`), clippy clean, pinned fmt OK. QC **APPROVED**, reviewer **MERGE, no defect**. Pages deploy done.
- **Live verification COMPLETED (2026-12-06 18:34, webapp main `2f8bd4d`) — all 3 checks passed:** (1) SONGS loads from the owner's repo (File > Open from Collection, `/rb-songs/songs`, `Altax.rbs` opened with patterns on screen); (2) the 1999 folder does NOT appear (`propellerheads.se` only has 2000–2004); (3) mods appear and load (Use Collection checked, DR-330 and Dr110 loaded; the 395 counter not visually confirmable — scrollable list A to Y). **Item closed.**

## Catalog by style — front launched (2026-12-06 19:03)

- Request: "Fetch the whole RBS library from my GitHub to move everything. You will also read all the RBS and catalog them by style". Front launched: read the **6,515 `.rbs`** from the local clone, extract BPM/title/author/machines, classify by style, deliver `catalogo.md` + `catalogo.json` in the project research notes.
- **Destination of the "move everything" PENDING an answer** (options: Elton Matic in the repo, a cloud folder, both) — moving all 6,515 to Elton Matic would flatten the bank's folder structure and change the index (the 1999 exclusion would have no effect), so it was asked before executing.

## Related skills

- `skills/reborn-criacao-mods-songs/SKILL.md` for the practical guide to creating a harmonious mod and its RBS demo, from zero to validation, and for where the bank's mods and demos live.

## Where everything is

- Code: `crates/orb-cli/src/webindex.rs` (`--owner`, `--exclude-dir`), `crates/orb-cli/src/main.rs`, `crates/orb-cli/tests/web_index.rs`, `scripts/clone-collection.sh`, `.github/workflows/pages.yml`.
- Repos: `esaaraujo-lab/rb-mods`, `esaaraujo-lab/rb-songs`.
