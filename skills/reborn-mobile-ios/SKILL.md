# Mobile iOS (IPA) — Reborn 338

State of iOS/IPA in Reborn 338. Everything below was checked against the sources on 2026-12-06.

## The indicated repo — `tocolo/iOpenRB-338`: 404

- Verified with `gh repo view tocolo/iOpenRB-338` on 2026-12-06: **it does not exist** — `GraphQL: Could not resolve to a Repository with the name 'tocolo/iOpenRB-338'`.
- It was 404 on 2026-12-05 and **is still 404 on 2026-12-06**. There is no code, workflow, release, or artifact to reference. Do not invent that its code exists.

## What iOS exists in our repo: nothing

- Checked on 2026-12-06 (search for `ios`, `ipa`, `xcode`, `WKWebView`, `aarch64-apple-ios` in `.github/workflows/`, `scripts/`, `android/`, `.cargo/`, `Cargo.toml`): **no iOS target, no Xcode project, no IPA pipeline**.
- The only hits were false positives: `asiosdk` (the ASIO SDK, Windows) contains "ios", and `release.yml` mentions `pkgbuild/productbuild (Xcode)` for the **macOS desktop `.pkg`** — which is not iOS and does not serve as an IPA.
- `release.yml` builds 6 targets — Linux x64/arm64, Windows x64/arm64, macOS x64/arm64 — and none of them is iOS. The `.dmg` and `.pkg` are macOS desktop.

## What is missing for an IPA to exist (gap, to be created — none of this exists)

1. **Code — the iOS shell.** There is no iOS app. The shortest path, mirroring Android v1 (`skills/reborn-mobile-android/SKILL.md`), would be a shell with a full-screen `WKWebView` loading the published web app (`?skin=modern`), with the fallback screen when loading fails. The alternative (native Rust engine via FFI, as the Kyoaikun repo does on Android) has no code and no reference for iOS.
2. **Build — Xcode project + pipeline.** There is no Xcode project and no workflow that builds iOS. The project and a pipeline (a `macos-*` GitHub Actions runner, or local Xcode) that compiles the shell and produces the `.ipa` still need to be created.
3. **Signing.** There is no certificate, provisioning profile, bundle id, or registered Apple Developer account for the app. An installable IPA needs valid signing — without it there is only an unsigned build, which does not install on a regular iPhone.
4. **Distribution.** Nothing defined: TestFlight/App Store, ad-hoc distribution, or sideload — none of the routes was chosen, and there is no account or profile for any of them.
5. **Validation.** No test on a real iPhone was done (nor could it be: there is no IPA). The equivalent of what still needs validating on Android — installing and opening on the owner's device — is also pending here, one step earlier: first the IPA has to exist.

## Rule

- **Do not claim an iOS app, IPA, build, or repo exists.** Any request for "the IPA" comes back with this gap: the indicated repo has been 404 since 2026-12-05, and the work (shell + build + signing + distribution + validation) has not started. If another repo is indicated or the route is decided (WebView or native engine), re-verify the repo with `gh repo view` before writing anything about it.
