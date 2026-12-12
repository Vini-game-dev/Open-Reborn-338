# Mobile Android (APK) — Reborn 338

The Reborn 338 APK: ours (`android/` in the repo) and the Android repo indicated by the project owner. Everything below was checked against the sources on 2026-12-06.

## Our APK — `android/` in this repo

### What it is (v1, hybrid)

- Owner decision (2026-12-04): **mixed** version — the published web app inside a native Android shell (WebView), distributed as an APK to install directly on the phone. Neither a pure PWA nor fully native. The fully native app (eframe/NDK) comes later (ROADMAP Phase 9).
- `app/src/main/java/lab/esaaraujo/reborn338/MainActivity.java`: an `Activity` with a full-screen `WebView` that loads the live published app. No native audio engine: the sound comes from the web app itself (AudioWorklet) through the WebView.
- Loaded URL: the published web app with `?skin=modern` forced (the code default is Modern, but a saved theme or `?skin=classic` could leave the classic one active; the APK always opens the modern one).
- JavaScript and DOM storage on; `setMediaPlaybackRequiresUserGesture(false)` (audio starts on tap, no gesture lock); `FLAG_KEEP_SCREEN_ON`; no file access (`setAllowFileAccess(false)`).
- If the system WebView does not open or the page fails, it shows a fallback screen with the cause and two buttons: "Open in browser" and "Try again" (the v1.0.1 crash — `hideSystemBars` before `setContentView` — is fixed).
- Package `lab.esaaraujo.reborn338`; only the `INTERNET` permission; phoenix icon (`site/img/icon-fenix.webp`, `mipmap-*` densities + adaptive); `minSdk 24` (Android 7.0+), `compileSdk`/`targetSdk 34`.

### Build — no Gradle

- **Gradle does not work on the development VM**: the daemon talks to the client over TCP on `127.0.0.1` and the sandbox intercepts JVM process TCP ("Could not receive a message from the daemon", even with `--no-daemon`). The build is manual, with file tools only (`aapt2`, `javac`, `d8`, `zipalign`, `apksigner`) — see `android/build-apk.sh`.
- Prerequisites: JDK 17 Temurin and the Android SDK (`platforms;android-34`, `build-tools;34.0.0`). `sdkmanager` fails on the egress proxy and `apt-get update` hung 6+ min — the packages were downloaded by hand with `curl` + `unzip` (see `android/README.md`).
- Command:

```sh
export JAVA_HOME=$HOME/Android/jdk-17 ANDROID_HOME=$HOME/Android/Sdk
cd android
sh build-apk.sh
```

- Output: `android/app/build/outputs/apk/debug/app-debug.apk` — **version 1.0.2, version-code 3** (passed to `aapt2 link`: `--version-code 3 --version-name 1.0.2`). Note: `android/app/build.gradle.kts` still says `versionCode 1` / `versionName "1.0"` — that Gradle file is **not used** by the manual build; the real version is the one in `build-apk.sh`.
- The script generates a `debug.keystore` if none exists and signs the APK as debug; `apksigner verify` at the end. Debug APK, no release signing, no Play Store.
- The repo manifest has no `package` (AGP takes it from the namespace); the script generates a copy with the package injected, without touching the original.

### Installing (sideload)

1. Copy the `.apk` to the phone (USB or any other means).
2. Tap the file and allow "Install unknown apps" when Android asks.
3. Open the **Reborn 338** app. To update: install the new APK over it (same package, version goes up).

### Known limitations (v1)

- **Needs internet.** The wasm bundle is NOT embedded in the APK; without network the app shows the WebView error page. Offline mode with the embedded bundle is a recorded follow-up, **pending** (see `memory/state.md`).
- The WebView always loads the live published app, with no frozen copy — when a redesign lands on the site, the APK follows automatically in the same deploy (owner decision, 2026-12-04).
- **Installation and first use on the owner's phone have NOT been validated yet** (recorded in `android/README.md`): the APK is verified by `aapt dump badging` + manifest inspection. Validate after the first build.
- No emulator/device on the development VM in v1.

## The indicated Android repo — `Kyoaikun/openrb-338-android`

Verified with `gh repo view` / `gh api` on 2026-12-06. **It exists and has code — but it never produced a verified APK.**

- Created on 2026-11-07, single `main` branch, **only 1 commit**: `6a8e562` "Build OpenRB-338 Android APK in GitHub Actions" (2026-11-07 01:34). Last push on the same date. **0 releases.** Empty description.
- Contents: `README.md`, `.github/workflows/android.yml`, `android/` (Gradle app, package `org.openrb.mobile`), `crates/orb-android` (Rust crate).
- README (full text): "Experimental Android port build workspace. The upstream project is https://github.com/pingw33n/openrb-338. **The APK is not yet compiled or verified.**"
- Approach **different from ours**: native engine via JNI, not WebView. `MainActivity` loads `liborb_android` (`System.loadLibrary("orb_android")`), with native methods (`nativeInit`, `nativeCommand`, `nativeParam`, `nativeLoad`, `nativeRender`) and its own UI (Play/Stop buttons, open `.rbs`, tempo, shuffle, cutoff, resonance, and FX sliders).
- `android.yml` workflow (push to `main` + manual): checks out the port and upstream `pingw33n/openrb-338`, copies `android/` and `crates/orb-android` into upstream, builds `liborb_android.so` for `aarch64-linux-android` (NDK `27.2.12479018`, SDK `android-35`, build-tools `35.0.0`, Gradle `8.10.2`, JDK 17 Temurin), runs `gradle assembleDebug`, and publishes the `OpenRB-338-Android-arm64.apk` artifact.
- **Real state: the workflow's 2 runs (2026-11-07) ended in `failure`; there is no successful run and no artifact.** In other words: an approach reference (native engine via JNI), not a working APK. Do not treat it as a source of a ready APK.

## When to use each

- The APK to distribute today is ours (`android/build-apk.sh`, WebView, v1.0.2).
- The Kyoaikun repo serves as a reference for Phase 9 (native app with the Rust engine via JNI) — and as proof that nobody has validated that route yet.
