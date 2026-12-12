# RBR 707 style kits

Complete kits for the 707 sampler row, one per style, built by
`tools/707-kits/build_kits.py` (deterministic, rerun reproduces them):

| Kit | Style | Character |
|---|---|---|
| Techno 01 | techno 125–140 | round 909 kick, short tail, discreet hats |
| Hard Techno 01 | hard techno 145–160 | rumble kick is the bass, busy hats |
| Schranz 01 | schranz 150–160 | driven loop kick, factory texture |
| Drum and Bass 01 | DnB 170–176 | short punchy kick, dry bright snare, tight hats |

Each kit has the eleven lanes (BD SD LT MT HT RS CP CH OH CC RC) plus
alternate sounds (BD2 SD2 RS2 CP2) catalogued for the 707's Alt.
Selection is metric-driven (duration, RMS, spectral centroid, low/high
energy) from the author's sample library already published in
`reborn-338-samples` (the DnB kit is selected from the same published pool by DnB metrics; no Drive file was needed), following the
ia-techno / ia-hard-techno / ia-drum-and-bass skills. Every lane is a
distinct source file — no exact duplicate anywhere in the four kits.
Processing: pure AIFF 16-bit stereo 44.1 kHz, trimmed, capped per lane
with a fade, peak-normalized per lane role (BD −3 dBFS … CH −10 dBFS).

`catalog.json` is the loadable catalog: per kit and lane, the file,
source, source SHA-256, credit/license and the source file's measured metrics (the delivered AIFF is trimmed/capped and peak-normalized per lane role). The app
embeds the eleven lanes of each kit (`default_kit::KITS`, names in
`model::SAMPLER_KITS` before "User"); the kit bar's prev/next/list/LOAD
applies a whole kit. Only the author's own or free samples with credit
are committed — factory libraries (Ableton/Kontakt/BFD/Reason) are
never redistributed; they enter by local LOAD/drag-drop from the
user's own library.
