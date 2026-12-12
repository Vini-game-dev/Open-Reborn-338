# ia-mp3-midi — MP3 → MIDI, remixes and inspired tracks (Reborn AI)

Converts MP3 to MIDI, applies it in Reborn, remixes other artists' tracks and makes tracks inspired by them.

## Pipeline

1. **MP3 → MIDI (local, offline):** transcription by onset + pitch detection (e.g. Basic Pitch / librosa) — separates bass, drums and melody into MIDI tracks.
2. **Map to Reborn:** bass → TB-303 (notes + accent/slide by contour), kick/snare/hats → TR-808/909 (onsets by frequency band), the rest → sampler/ignore.
3. **Remix:** the transcription is the SEED, not the copy — apply the engine's ALTER/SHIFT (`skills/ia-patterns/SKILL.md`): change key, tempo, style and arrangement; generate new patterns inspired by the original.
4. **Apply in Reborn:** the MIDI becomes patterns (303/808/909) in the editor; the track can play and be edited like any song.

## Rules

- Inspired, not copied: the remix generates new patterns in the original's style/BPM; it never reproduces the original audio.
- Everything local and offline; transcription runs in the engine's `.exe`/Python, with no upload.
- The user chooses the source (local MP3); nothing is downloaded without them asking.
