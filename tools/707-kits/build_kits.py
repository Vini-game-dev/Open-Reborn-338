#!/usr/bin/env python3
"""Build the RBR 707 style kits (techno / hard techno / schranz / DnB).

Sources (already published by the author, never factory libraries):
  * ~/workspace/src/reborn-338-samples  (the author's sample library on
    GitHub: hard-techno one-shot pool + the per-style starter kits)
  * the author's DnB Drive pool is inventoried as candidates too;
    the first build needed none of it (all picks came from the
    published pool).

Selection is metric-driven per style (duration, RMS, spectral centroid,
low/high energy) following the ia-techno / ia-hard-techno /
ia-drum-and-bass / ia-estilos skills: techno = round kick, short tail;
hard techno = distorted long kick (kick is the bass), schranz = the
hardest loop kick; DnB = short punchy kick, dry bright snare, very
short hats. Every lane of every kit is a distinct source file (no
exact duplicate anywhere), processed to pure AIFF 16-bit stereo
44.1 kHz, trimmed, capped per lane with a fade, peak-normalized per
lane role. Alt variants (BD2/SD2/RS2/CP2) are catalogued for the
707's alternate sounds; the engine's Alt step is a strong hit on the
same lane today, so the alternates ship in the catalog, not embedded.

Output: assets/samples/kits/<kit>/<LANE>.aif + catalog.json.
Rerun reproduces the same kits (deterministic scoring, no randomness).
"""
import hashlib
import json
import math
import os
import re
import struct
import wave

import numpy as np

HOME = os.path.expanduser("~")
SAMPLES_REPO = os.path.join(HOME, "workspace/src/reborn-338-samples")
DNB_DRIVE = os.path.join(HOME, "workspace/tools/mods-elton-matic/dnb-drive")
OUT = os.path.join(os.path.dirname(__file__), "..", "..", "assets", "samples", "kits")
OUT = os.path.normpath(OUT)

LANES = ["BD", "SD", "LT", "MT", "HT", "RS", "CP", "CH", "OH", "CC", "RC"]
ALT_LANES = ["BD", "SD", "RS", "CP"]
# lane -> (max seconds kept, peak target dBFS)
LANE_CAP = {
    "BD": (0.80, -3.0), "SD": (0.80, -4.0), "LT": (1.20, -6.0),
    "MT": (1.00, -6.0), "HT": (0.80, -6.0), "RS": (0.50, -8.0),
    "CP": (0.80, -5.0), "CH": (0.25, -10.0), "OH": (0.80, -9.0),
    "CC": (2.50, -7.0), "RC": (2.00, -8.0),
}
# filename category per lane in the hard-techno pool
POOL_RE = {
    "BD": r"(kick|bd[-_])", "SD": r"snare", "LT": r"(kortex-)?tom",
    "MT": r"(kortex-)?tom", "HT": r"(kortex-)?tom",
    "RS": r"(rim|perc)", "CP": r"clap",
    "CH": r"closed-(hi-)?hat", "OH": r"(kortex-)?open-(hi-)?hat",
    "CC": r"crash", "RC": r"ride",
}
BAD_RE = re.compile(r"loop|reverse|triplet|bass|stab|screech|synth|vocal|fx-|texture|found|destroyer|fill|plus|kick.*clap|clap.*kick", re.I)

# style -> lane -> (ideal duration s, ideal centroid Hz, keyword bonus regex)
STYLE = {
    "techno-01": {
        "name": "Techno 01", "style": "techno", "bpm": "125-140",
        "note": "round kick, short tail, discreet hats; the 303 carries",
        "ideal": {"BD": (0.40, 900), "SD": (0.35, 3500), "LT": (0.80, 300),
                  "MT": (0.60, 450), "HT": (0.45, 650), "RS": (0.20, 2500),
                  "CP": (0.40, 3000), "CH": (0.08, 9000), "OH": (0.45, 8000),
                  "CC": (1.60, 7000), "RC": (0.95, 7500)},
        "bonus": r"909|classic|round|deep",
        "avoid": r"schranz|hardstyle|rumble|distort|industrial",
    },
    "hard-techno-01": {
        "name": "Hard Techno 01", "style": "hard-techno", "bpm": "145-160",
        "note": "distorted long kick is the bass, busy hats, industrial accent",
        "ideal": {"BD": (0.65, 700), "SD": (0.45, 3200), "LT": (0.90, 280),
                  "MT": (0.70, 420), "HT": (0.50, 620), "RS": (0.25, 2800),
                  "CP": (0.45, 3200), "CH": (0.10, 9500), "OH": (0.50, 8500),
                  "CC": (2.00, 7200), "RC": (1.20, 7800)},
        "bonus": r"rumble|industrial|kortex|hard|punchy|distort",
        "avoid": r"schranz|hardstyle|soft|deep-house",
    },
    "schranz-01": {
        "name": "Schranz 01", "style": "schranz", "bpm": "150-160",
        "note": "loop kick saturated, factory texture, almost no melody",
        "ideal": {"BD": (0.75, 600), "SD": (0.40, 3400), "LT": (0.80, 260),
                  "MT": (0.60, 400), "HT": (0.45, 600), "RS": (0.22, 3000),
                  "CP": (0.60, 3400), "CH": (0.09, 10000), "OH": (0.50, 9000),
                  "CC": (1.60, 7500), "RC": (0.95, 8000)},
        "bonus": r"schranz|industrial|rumble|raw|hard",
        "avoid": r"hardstyle|soft|round",
    },
    "drum-and-bass-01": {
        "name": "Drum and Bass 01", "style": "drum-and-bass", "bpm": "170-176",
        "note": "short punchy kick, dry bright snare, very short hats, two-step",
        "ideal": {"BD": (0.32, 1100), "SD": (0.28, 4200), "LT": (0.70, 320),
                  "MT": (0.50, 480), "HT": (0.35, 700), "RS": (0.15, 3200),
                  "CP": (0.30, 3600), "CH": (0.06, 10000), "OH": (0.30, 9000),
                  "CC": (1.30, 7600), "RC": (0.70, 8200)},
        "bonus": r"punchy|tight|dry|crisp|dnb|drum",
        "avoid": r"schranz|rumble|hardstyle|industrial",
    },
}


def decode(path):
    """WAV -> float32 stereo 44.1k (linear resample), or None."""
    try:
        with wave.open(path) as w:
            n, ch, sw, fr = w.getnframes(), w.getnchannels(), w.getsampwidth(), w.getframerate()
            raw = w.readframes(n)
    except Exception:
        return None
    if n == 0 or ch not in (1, 2) or sw not in (2, 3, 4):
        return None
    if sw == 2:
        a = np.frombuffer(raw, dtype="<i2").astype(np.float32) / 32768.0
    elif sw == 3:
        b = np.frombuffer(raw, dtype=np.uint8).reshape(-1, 3)
        v = b[:, 0].astype(np.int32) | (b[:, 1].astype(np.int32) << 8) | (b[:, 2].astype(np.int32) << 16)
        v = np.where(v >= 1 << 23, v - (1 << 24), v)
        a = v.astype(np.float32) / 8388608.0
    else:
        a = np.frombuffer(raw, dtype="<i4").astype(np.float32) / 2147483648.0
    a = a.reshape(-1, ch)
    if ch == 1:
        a = np.repeat(a, 2, axis=1)
    if fr != 44100:
        m = int(round(len(a) * 44100 / fr))
        x = np.linspace(0, len(a) - 1, m)
        a = np.stack([np.interp(x, np.arange(len(a)), a[:, c]) for c in range(2)], axis=1).astype(np.float32)
    return a


def metrics(a):
    mono = a.mean(axis=1)
    peak = float(np.abs(a).max()) if len(a) else 0.0
    rms = float(np.sqrt((mono ** 2).mean())) if len(mono) else 0.0
    seg = mono[:8192] * np.hanning(min(len(mono), 8192))
    spec = np.abs(np.fft.rfft(seg, 16384))
    freqs = np.fft.rfftfreq(16384, 1 / 44100)
    centroid = float((spec * freqs).sum() / spec.sum()) if spec.sum() > 0 else 0.0
    low = float(spec[freqs < 150].sum() / spec.sum()) if spec.sum() > 0 else 0.0
    return {"duration_s": round(len(a) / 44100, 3), "peak": round(peak, 4),
            "rms": round(rms, 4), "centroid_hz": int(centroid), "low_ratio": round(low, 3)}


def candidates():
    """lane -> [(path, origin)] from the published pool + starter kits + DnB pool."""
    pool = {lane: [] for lane in LANES}
    hard = os.path.join(SAMPLES_REPO, "samples/hard-techno/one-shots")
    for f in sorted(os.listdir(hard)):
        if not f.lower().endswith(".wav") or BAD_RE.search(f):
            continue
        for lane, rx in POOL_RE.items():
            if re.search(rx, f, re.I):
                pool[lane].append((os.path.join(hard, f), "reborn-338-samples/samples/hard-techno/one-shots"))
    for style in ("techno", "schranz", "drum-and-bass", "707", "acid", "electro", "house"):
        d = os.path.join(SAMPLES_REPO, "samples", style, "one-shots")
        if not os.path.isdir(d):
            continue
        for lane in LANES:
            p = os.path.join(d, lane + ".wav")
            if os.path.exists(p):
                pool[lane].append((p, f"reborn-338-samples/samples/{style}/one-shots"))
    # DnB Drive pool: drum one-shots by folder name (author's library)
    for dp, _dn, fn in os.walk(DNB_DRIVE):
        low = dp.lower()
        lane = None
        if "hi_hat_closed" in low or "closed" in low and "hat" in low:
            lane = "CH"
        elif "hi_hat_open" in low or "open" in low and "hat" in low:
            lane = "OH"
        elif os.path.basename(low) in ("kick", "kicks"):
            lane = "BD"
        elif os.path.basename(low) in ("snare", "snares"):
            lane = "SD"
        elif os.path.basename(low) in ("clap", "claps"):
            lane = "CP"
        elif "crash" in low:
            lane = "CC"
        elif "ride" in low:
            lane = "RC"
        elif os.path.basename(low) in ("tom", "toms"):
            lane = "MT"
        elif "rim" in low or "perc" in low:
            lane = "RS"
        if lane:
            for f in sorted(fn):
                if f.lower().endswith(".wav"):
                    pool[lane].append((os.path.join(dp, f), "author Drive library (DnB pool)"))
    return pool


def score(style, lane, path, m):
    ideal_d, ideal_c = STYLE[style]["ideal"][lane]
    d, c = m["duration_s"], max(m["centroid_hz"], 1)
    s = -abs(math.log2(max(d, 0.01) / ideal_d)) * 2.0
    s += -abs(math.log2(c / ideal_c)) * 1.5
    s += min(m["rms"] * 4, 1.0)  # present, not silent
    if m["peak"] >= 0.999:
        s -= 0.3  # clipped at origin: usable after gain, but prefer clean
    name = os.path.basename(path).lower()
    if re.search(STYLE[style]["bonus"], name):
        s += 1.0
    if re.search(STYLE[style]["avoid"], name):
        s -= 1.2
    if lane == "BD":
        s += m["low_ratio"] * 1.5
    if lane in ("CH", "OH", "CC", "RC", "CP", "SD", "RS"):
        s -= m["low_ratio"] * 2.0
    return s


def process(a, lane):
    cap_s, peak_db = LANE_CAP[lane]
    mono = np.abs(a).max(axis=1)
    idx = np.where(mono > 0.001)[0]
    if len(idx):
        a = a[max(idx[0] - 64, 0):]
    a = a[: int(cap_s * 44100)]
    fade = min(len(a), int(0.005 * 44100))
    if fade:
        a[-fade:] *= np.linspace(1, 0, fade, dtype=np.float32)[:, None]
    peak = float(np.abs(a).max()) or 1.0
    a = a * (10 ** (peak_db / 20) / peak)
    return np.clip(a, -1, 1)


def write_aiff(path, a):
    """Pure AIFF (FORM/COMM/SSND), 16-bit big-endian stereo 44.1 kHz."""
    pcm = (a * 32767).astype(">i2").tobytes()
    frames = len(a)

    def chunk(tag, body):
        return tag + struct.pack(">I", len(body)) + body + (b"\0" if len(body) % 2 else b"")

    # 44100 as 80-bit IEEE extended
    rate = bytes.fromhex("400eac44000000000000")
    comm = struct.pack(">hIh", 2, frames, 16) + rate
    ssnd = struct.pack(">II", 0, 0) + pcm
    form_body = b"AIFF" + chunk(b"COMM", comm) + chunk(b"SSND", ssnd)
    with open(path, "wb") as f:
        f.write(b"FORM" + struct.pack(">I", len(form_body)) + form_body)


def main():
    pool = candidates()
    inventory = {lane: len(pool[lane]) for lane in LANES}
    print("inventory per lane:", inventory)
    cache = {}
    durations = {}
    used_hashes = set()
    catalog = {"format": "reborn-707-kits", "version": 1,
               "lanes": LANES, "alt_lanes": ALT_LANES,
               "inventory_per_lane": inventory, "kits": []}
    for kit_id, spec in STYLE.items():
        kit_dir = os.path.join(OUT, kit_id)
        os.makedirs(kit_dir, exist_ok=True)
        entry = {"id": kit_id, "name": spec["name"], "style": spec["style"],
                 "bpm": spec["bpm"], "note": spec["note"], "lanes": {}, "alt": {}}
        picks = {}
        for lane in LANES + [l + "2" for l in ALT_LANES]:
            base = lane.rstrip("2")
            # prefilter by header duration + keywords; decode only the shortlist
            ideal_d = STYLE[kit_id]["ideal"][base][0]
            pre = []
            for path, origin in pool[base]:
                if path not in durations:
                    try:
                        with wave.open(path) as w:
                            durations[path] = w.getnframes() / w.getframerate()
                    except Exception:
                        durations[path] = None
                dur = durations[path]
                if dur is None:
                    continue
                if not (0.03 <= dur <= 4.0):
                    continue
                name = os.path.basename(path).lower()
                v = -abs(__import__("math").log2(max(dur, 0.01) / ideal_d))
                if re.search(STYLE[kit_id]["bonus"], name):
                    v += 0.6
                if re.search(STYLE[kit_id]["avoid"], name):
                    v -= 1.2
                pre.append((v, path, origin))
            pre.sort(key=lambda t: (-t[0], t[1]))
            ranked = []
            for _v, path, origin in pre[:40]:
                if path not in cache:
                    a = decode(path)
                    cache[path] = (a, metrics(a) if a is not None else None,
                                   hashlib.sha256(open(path, "rb").read()).hexdigest())
                a, m, h = cache[path]
                if a is None or h in used_hashes:
                    continue
                if not (0.03 <= m["duration_s"] <= 4.0) or m["rms"] < 0.01:
                    continue
                ranked.append((score(kit_id, base, path, m), path, origin, m, h))
            ranked.sort(key=lambda t: (-t[0], t[1]))
            if not ranked:
                raise SystemExit(f"no candidate for {kit_id} {lane}")
            _s, path, origin, m, h = ranked[0]
            used_hashes.add(h)
            picks[lane] = (path, origin, m, h)
            out_name = lane + ".aif"
            write_aiff(os.path.join(kit_dir, out_name), process(cache[path][0].copy(), base))
            rec = {"file": out_name, "source": origin + "/" + os.path.basename(path),
                   "source_sha256": h, "credit": "author sample library (Elton), via reborn-338-samples"
                   if "reborn-338-samples" in origin else "author sample library (Elton), Drive pool",
                   "license": "author's own library; no factory library content",
                   **m}
            if lane.endswith("2"):
                entry["alt"][base] = rec
            else:
                entry["lanes"][lane] = rec
            print(kit_id, lane, os.path.basename(path), m)
        catalog["kits"].append(entry)
    with open(os.path.join(OUT, "catalog.json"), "w") as f:
        json.dump(catalog, f, indent=2, ensure_ascii=False)
        f.write("\n")
    print("catalog written:", os.path.join(OUT, "catalog.json"))


if __name__ == "__main__":
    main()
