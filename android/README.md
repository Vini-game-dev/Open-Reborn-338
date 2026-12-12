# Open Reborn 338 — Android (hybrid APK, v1)

A hybrid build: the published web app inside a native Android shell (WebView), distributed
as an APK for direct install on a phone. Neither a pure PWA nor a full native app yet; a
full native app (eframe/NDK) is a later phase.

## What it is

- `app/` — a minimal Android app (Java, no Kotlin): one `Activity` with a full-screen
  `WebView` loading the published web app. No native audio engine: sound comes from the web
  app itself (AudioWorklet) through the WebView.
- The URL forces `?skin=modern`, so the APK always opens the Modern skin.
- Focus mode (double-tap a module) is the web app's own; the WebView passes touches through.
- App icon: the phoenix (`site/img/icon-fenix.webp`), generated for the `mipmap-*`
  densities plus an adaptive icon.

## Build

Manual build with file tools only (aapt2, javac, d8, zipalign, apksigner) — see
`build-apk.sh`. No Gradle/AGP in this build.

```sh
export JAVA_HOME=$HOME/Android/jdk-17 ANDROID_HOME=$HOME/Android/Sdk
cd android
sh build-apk.sh
# APK: app/build/outputs/apk/debug/app-debug.apk
```

Prerequisites: JDK 17 (Temurin) and the Android SDK packages `platforms;android-34`,
`build-tools;34.0.0`, `platform-tools`. Versions: build-tools 34.0.0,
compileSdk/targetSdk 34, minSdk 24 (Android 7.0+).

## Install on a phone (sideload)

1. Copy `app/build/outputs/apk/debug/app-debug.apk` to the phone.
2. Tap the `.apk` and allow "Install unknown apps" when Android asks.
3. Open **Reborn 338**: the web app full-screen, Modern skin, with sound. Internet is
   required — the published app loads from the network on every start.
4. To update, install the new APK over the old one (same package
   `lab.esaaraujo.reborn338`).

## Known limitations (v1)

- **Internet required.** The wasm bundle is not embedded; offline mode with an embedded
  bundle is a recorded follow-up.
- The WebView always loads the live published app, so web deploys reach the APK
  automatically.
- Debug APK, no release signing, no Play Store.

## Follow-ups

- Embedded wasm bundle (offline mode) + bundle updates.
- Signed release APK + Play Store publication.
- Full native app (eframe/NDK).
