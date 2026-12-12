# ia-arquitetura — Reborn AI architecture

How Reborn AI is hosted, loaded and run. Offline-first engine (`skills/ia-patterns/SKILL.md`).

## 1. Skills hosted on GitHub (jsDelivr, on demand, with cache)

- The skills live in a GitHub repository, one folder per skill with a `SKILL.md`.
- The AI embedded in Reborn fetches online via **jsDelivr** (`https://cdn.jsdelivr.net/gh/<owner>/<repo>@<tag>/<path>`), loading **on demand** as needed.
- **Offline local cache:** everything downloaded stays cached on disk (with a pinned version/tag); with no network, the engine uses the cache — it never stalls for lack of network.
- Updates: check for a new version only when there is a network; the old cache stays valid until then.

## 2. Silent AI engine (Python, background)

- A Python process running in the background, with no UI, that **creates and fetches skills**: generates new `SKILL.md` files from patterns/styles, searches the repository, updates the cache.
- Communicates with Reborn through files/local IPC; never blocks the UI or the audio.

## 3. AI engine as an .exe (like the audio engine)

- A complete AI executable (packaged, e.g. PyInstaller — a single `.exe`), which Reborn **loads and opens** as a child process, like the audio engine.
- It **creates prompts** based on the style, the BPM and the artists of that style; the prompts feed the local generator (and the optional APIs, if enabled).
- No mandatory network: the `.exe` carries the local generator + the skill cache; online it only fetches new skills.

## Rules

- Offline-first always: with no network, everything works with cache + local generator.
- No mandatory key; no skill disappears if GitHub goes down (cache).
