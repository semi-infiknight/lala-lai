# Releasing Lala Lai (Windows / macOS / Linux)

All release engineering lives in this repo and runs on GitHub-hosted runners —
no local Windows or macOS machine is needed to produce installers. This page is
the runbook; the authoritative details are in the workflow files themselves.

Releases are cut from **`semi-infiknight/lala-lai`** (`main` is canonical).
The in-app updater polls
`https://github.com/semi-infiknight/lala-lai/releases/latest/download/latest.json`
(`src-tauri/tauri.conf.json` → `plugins.updater.endpoints`), so publishing a
release on this repo is what makes updates go live.

## What CI already does

| Workflow | Trigger | What it does |
| --- | --- | --- |
| `.github/workflows/ci.yml` | every push / PR | `frontend`: pnpm build + vitest. `check-linux`: cargo check/test (+ workspace crates) + binary `--version` smoke + inspect-CLI run on the rehearsal show. `check-windows` (windows-latest): cargo check, **`cargo check --features asio-support`** (the release configuration), clippy, cargo test + the same two smokes. `check-macos` (macos-latest): clippy + test, **`cargo check --target x86_64-apple-darwin`** (the universal release compiles both slices), + the same two smokes. |
| `.github/workflows/release.yml` | tag `v[0-9]*` or manual dispatch | Builds all three platforms, smoke-runs each release binary (`--version`; macOS verifies the signature only when Developer ID secrets are set), verifies the draft's assets + `latest.json`, and creates a **draft** GitHub release with signed installers + `latest.json`. |
| `.github/workflows/test-build.yml` | manual dispatch (`gh workflow run test-build.yml --ref <branch>`) | Tester builds **without** a release: Linux AppImage (ubuntu-22.04), Windows NSIS `.exe` (windows-latest, pinned libmpv, ASIO, plus a **silent `/S` install → installed-exe `--version` → GUI launch → `/S` uninstall** smoke), macOS DMG (macos-latest, arm64, plus a **codesign verify → DMG mount → `--version`** smoke). Artifacts are SHA-stamped and downloadable from the run page for 14 days. |
| `.github/workflows/discord-release.yml` | release published | Posts the full release notes as a Discord embed (needs `DISCORD_RELEASE_WEBHOOK`). |

Per-platform build notes (all in `release.yml`):

- **Windows**: pinned shinchiro libmpv (`libmpv-2.dll`, SHA-256 verified) is
  extracted into `src-tauri/vendor/mpv/`; build.rs copies it next to the binary.
  ASIO is compiled in (`--features asio-support`, vendored Steinberg SDK at
  `vendor/asiosdk`, libclang from the runner image). NSIS installer is per-user
  (`bundle.windows.nsis.installMode = "currentUser"`) so operators don't need
  admin rights.
- **macOS**: an arm64 `macos-15` runner collects the x86_64 libmpv bundle by
  downloading the x86_64 Homebrew *bottles* (mpv + dependency closure) from
  ghcr.io at a pinned homebrew-core commit into `/usr/local`
  (`scripts/fetch_homebrew_bottles.py` — current Homebrew ships no x86_64
  macOS bottles and the deprecated `macos-15-intel` runner hangs), the arm64
  `macos-latest` runner builds with `brew install mpv`, and
  `scripts/merge_universal_macos_libs.sh` fuses a universal bundle.
  After the build, CI verifies the `.app` code signature and runs the bundled
  binary with `--version` as a launch smoke. `Info.plist` carries the LAN/camera/mic usage
  strings; `Entitlements.plist` + `hardenedRuntime` are ready for the day a
  Developer ID is configured (required for notarization).
- **Linux**: AppImage on ubuntu-22.04 (keeps the glibc floor low);
  `scripts/pipewire_headers.sh` supplies PipeWire 1.x headers against 22.04's
  0.3.48 library. `.deb` declares `libmpv2 | libmpv1`, pipewire, xkbcommon.

## Cutting a release

1. Bump the version in all four places: `package.json`,
   `src-tauri/Cargo.toml`, `src-tauri/Cargo.lock` (the `lala-lai` package entry),
   `src-tauri/tauri.conf.json` (keep them in sync —
   the updater and the app title both read them). Commit on `main`.
2. Write `docs/release-notes/<version>.md` (operator-facing: what is new, what
   is fixed, the download table, and the known limits of *this* release). The
   draft's release body is set from it — `tauri-action` opens the draft with no
   body, so paste it into the draft, or set it when publishing
   (`gh release edit v<version> --notes-file docs/release-notes/<version>.md`).
3. Tag **the commit that contains the bump** and push both:
   `git tag v1.4.46 && git push origin main v1.4.46`. (A tag created before the
   bump commit builds binaries that report the old version; if you must move a
   tag: `git tag -f v1.4.46 <sha> && git push -f origin v1.4.46`.)
4. `release.yml` builds Windows (msi+nsis), macOS (universal dmg+app) and
   Linux (AppImage+deb) and opens a **draft** release with `latest.json`
   signed by the updater key.
5. Smoke-check the draft artifacts (download links present, `latest.json`
   lists all platforms, versions match the tag).
6. Publish the release → installers become public, the updater starts serving
   them, `discord-release.yml` posts the notes.

## One-time secrets setup (Settings → Secrets → Actions)

Required today:

- `TAURI_SIGNING_PRIVATE_KEY` / `TAURI_SIGNING_PRIVATE_KEY_PASSWORD` — the
  updater signing key. `bundle.createUpdaterArtifacts` is on, so builds **fail
  without it**. The public half is `plugins.updater.pubkey` in
  `tauri.conf.json`. Never commit the private key.

Optional (macOS code signing + notarization — now wired):

- `APPLE_CERTIFICATE`, `APPLE_CERTIFICATE_PASSWORD`, `APPLE_SIGNING_IDENTITY`,
  `APPLE_ID`, `APPLE_PASSWORD`, `APPLE_TEAM_ID` — Developer ID Application
  cert + app-specific password. The `Expose Apple signing secrets` step in
  `release.yml` forwards them to tauri-action only when set, so unsigned
  builds keep working. One-time setup: `docs/APPLE_SIGNING.md` +
  `scripts/apple_secrets.sh`.
- Windows code signing (now wired): `WINDOWS_CERTIFICATE` (base64 .pfx) +
  `WINDOWS_CERTIFICATE_PASSWORD`. The `Expose Windows signing secrets` step in
  `release.yml` forwards them only when set, so unsigned builds keep working;
  when set, tauri-bundler signs the exe and the NSIS/MSI installers via
  signtool with a timestamp, clearing SmartScreen. Without a cert the release
  stays unsigned and SmartScreen shows a first-run warning.
- `DISCORD_RELEASE_WEBHOOK` — for the release-notes Discord post.

## Install-time behavior per platform

- `.lalalai` show files are associated with Lala Lai (`bundle.fileAssociations`; legacy `.inkue` still opens positionally):
  double-click opens the show. macOS delivers this as an Apple event
  (`RunEvent::Opened`, handled in `lib.rs`); Windows/Linux via argv, and a
  second launch while Lala Lai is running is forwarded to the existing instance
  (`tauri-plugin-single-instance` on both). Only `.lalalai` is associated —
  `.qlab4`/`.qlab5`/`.wincue` are deliberately left to QLab; import them from
  inside Lala Lai instead.
- macOS: not sandboxed; `NSLocalNetworkUsageDescription` etc. in
  `src-tauri/Info.plist`. Until signing is configured, Gatekeeper will block
  the download — right-click → Open, or `xattr -dr com.apple.quarantine`.
- Windows: per-user NSIS install, WebView2 bootstrapper embedded (default
  `webviewInstallMode`); nothing else to install — libmpv is bundled.

## Windows tester smoke checklist (run on a real Windows 10/11 box)

Use a `test-build.yml` `windows-nsis` artifact (unsigned — expect the
SmartScreen "Windows protected your PC" prompt; More info → Run anyway):

1. Install per-user (no admin prompt expected with `installMode: currentUser`),
   Start-menu shortcut + desktop icon if offered, uninstall cleanly from
   Settings → Apps.
2. Launch from the shortcut; double-click a `.lalalai` file in Explorer → the
   show opens; with Lala Lai already running, double-clicking another `.lalalai`
   focuses the running instance and opens the show there (single-instance
   forwarding) — no second Lala Lai process in Task Manager.
3. `.qlab5`/`.qlab4` files must NOT open in Lala Lai by default (import from
   inside the app instead).
4. Preferences → Audio: WASAPI devices listed; with the release build (ASIO
   enabled) ASIO drivers registered under `HKLM\SOFTWARE\ASIO` appear too —
   pick one, run a GO with a sound cue, confirm audio on the interface.
5. Video cue on the main output and on a second screen (monitor enumeration
   via `EnumDisplayMonitors`); projector mask/blend modes render.
6. Bundled 7-segment font renders in the float timer without installing
   anything; survives a reboot (HKCU per-user font entry).
7. OSC receive (allowlist) and the web remote (Preferences → Network) work
   from another machine on the LAN.
8. Updater: with a published release newer than the test build's version, the
   app offers the update and installs it (`installMode: passive`).

## macOS tester smoke checklist (run on a real Mac, macOS 12+)

Use a `test-build.yml` `macos-dmg` artifact (arm64) or the universal DMG from
a release draft. Unsigned/notarized builds are blocked by Gatekeeper:
right-click → Open, or `xattr -dr com.apple.quarantine Lala Lai.app`.

1. Mount the DMG, drag to Applications, launch. First run asks for Local
   Network (OSC/Art-Net/sACN) — allow; Camera and Microphone prompts appear
   only when those cue types are used.
2. Double-click a `.lalalai` file in Finder → the show opens in the running
   instance (macOS Apple-event open; no second Lala Lai process in Activity
   Monitor). `.qlab5`/`.qlab4` stay with QLab.
3. Preferences → Audio: CoreAudio devices listed; GO a sound cue, confirm on
   the interface; unplug/replug the interface and confirm recovery.
4. Video cue on the built-in output and on an external projector (NSScreen
   enumeration via the output window); the output window is a real NSWindow —
   check Mission Control / Spaces behavior and fullscreen toggle.
5. Camera cue with a USB camera (AVFoundation enumeration) and with an
   `http://192.168.x.x` stream URL (ATS exception in Info.plist).
6. Bundled 7-segment font renders in the float timer (~/Library/Fonts
   per-user install); survives reboot.
7. Web remote (Preferences → Network) reachable from a phone on the LAN;
   OSC allowlist enforced for non-loopback peers.
8. Universal build: `lipo -info` on `Contents/MacOS/Lala Lai` shows both
   x86_64 and arm64; `Contents/Resources/libmpv.dylib` is universal and the
   app plays video on both archs.
9. Updater: with a newer published release, the app offers the update
   (signed `latest.json` + `.app.zip`).

## What CI cannot verify (needs real machines — do not claim from CI green)

- Actually installing and launching on Windows 10/11 and macOS 12+ (Gatekeeper,
  SmartScreen, per-user install paths, double-click `.lalalai` open).
- ASIO/WASAPI/CoreAudio device enumeration and a rehearsal on a real audio
  interface; the Linux release gate (installed-binary endurance run) is the
  production-approval bar — see `docs/operator-guide/qualification/README.md`.
- Signed + notarized macOS build behavior (requires the Apple secrets above).
