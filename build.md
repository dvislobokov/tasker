# Build Tasker

[Tasker](README.md) · [Release workflow](.github/workflows/build.yml) · [User guide](docs/guide.md)

Use stable Rust 1.95 or newer and the checked-in `Cargo.lock`. Run commands from the repository root. The default `desktop` feature includes GPUI, fonts and icons. The application opens a native window and needs a graphical desktop. The `--version` option works without a display.

Packaging uses Python 3 (`python` on Windows, `python3` on Linux and macOS) with the standard library. The Windows ZIP and Linux tarball contain the native executable and `THIRD-PARTY-NOTICES.txt`. Tasker embeds its fonts and app icons. Documentation and screenshots stay in the repository.

## Windows x64

Install Visual Studio Build Tools with **Desktop development with C++** and a Windows SDK. Run these commands in PowerShell.

```powershell
rustup toolchain install stable-x86_64-pc-windows-msvc
cargo +stable-x86_64-pc-windows-msvc run --locked --release
.\scripts\build-windows.cmd
```

The script uses the MSVC toolchain and puts the portable ZIP and its unpacked directory in `dist`. Close a running copy from that directory before replacing it.

### Windows installers

For the optional installers, use [Inno Setup 6.7](https://jrsoftware.org/isinfo.php) and [WiX Toolset 3.14](https://github.com/wixtoolset/wix3/releases). The [Windows 2025 runner](https://github.com/actions/runner-images/blob/main/images/windows/Windows2025-Readme.md) includes both toolchains. Locally, install them in their default locations or add `ISCC.exe`, `candle.exe` and `light.exe` to `PATH`.

After building the ZIP, run the following command in PowerShell.

```powershell
.\scripts\package-windows.ps1
```

The script reads `Tasker.exe` and `THIRD-PARTY-NOTICES.txt` from `dist/Tasker-Windows-x86_64`. To package a trusted, extracted ZIP, pass its inner directory with `-SourceDir`. For older ZIPs the script combines the license texts from the archive. Both installers use the version reported by `Tasker.exe --version`.

| Output in `dist/` | Installation |
| --- | --- |
| `Tasker-Windows-x86_64-Setup.exe` | Current user, localized wizard, optional desktop shortcut |
| `Tasker-Windows-x86_64.msi` | All users, administrator privileges, suitable for managed deployments |

Keep the Inno Setup `AppId` and WiX `UpgradeCode` stable across releases. Both formats create a Start menu entry and support removal from Windows Settings. The packages are unsigned.

Use `-MsiOnly` to build just the MSI with WiX. Keep [DISABLEADVTSHORTCUTS](https://learn.microsoft.com/en-us/windows/win32/msi/disableadvtshortcuts) set in the package. Windows Installer then creates a direct link to `Tasker.exe` that uses the embedded icon. The installer test saves a copy of that link, upgrades to a different `ProductCode` and launches Tasker through the saved copy.

## Linux x86-64

On Ubuntu, install the build dependencies and the tools for all three packages.

```sh
sudo apt-get update
sudo apt-get install -y --no-install-recommends \
  build-essential clang cmake pkg-config libssl-dev libfontconfig1-dev \
  libxkbcommon-dev libxkbcommon-x11-dev libwayland-dev libvulkan-dev \
  libxcb1-dev libxcb-shape0-dev libxcb-xfixes0-dev libxcb-render0-dev \
  libx11-xcb-dev libzstd-dev libasound2-dev desktop-file-utils \
  dpkg-dev rpm cpio squashfs-tools patchelf curl ca-certificates python3
cargo run --locked --release
bash scripts/package-linux.sh
```

The script stages the executable, desktop entry, launcher icon and third-party notices. It computes the Debian shared library dependencies, builds the RPM, verifies the AppImage tools against pinned hashes and checks the resulting files. The [Debian dependency scanner](https://manpages.debian.org/bookworm/dpkg-dev/dpkg-shlibdeps.1.en.html) reads binaries from the build environment. Build on a system compatible with the intended runtime.

For a simple tar archive on the current architecture, run `sh scripts/package-unix.sh`. This path does not need the package creation tools.

## macOS

Use an Intel Mac for x86-64 or an Apple Silicon Mac for arm64. Install Xcode, select its command-line tools and check that the Metal compiler is available.

```sh
xcrun --sdk macosx --find metal
xcrun --sdk macosx --find metallib
cargo run --locked --release
sh scripts/package-unix.sh
```

If the compiler is missing in Xcode 26, install it with `xcodebuild -downloadComponent metalToolchain`. The script builds `dist/Tasker.app`, adds an icon and version metadata, applies an ad hoc signature and packages a ZIP and [disk image](https://keith.github.io/xcode-man-pages/hdiutil.1.html). The regular Build workflow produces a DMG for each architecture. The original v0.1.0 downloads use ad hoc signatures.

### Developer ID signing and notarization

1. Wait for **Build** to pass on the desired `main` commit. Run [Sign macOS](https://github.com/dvislobokov/tasker/actions/workflows/macos-signing.yml) manually from `main`. It selects the successful push build for that exact commit.
2. Check the commit and source run before approving the `macos-signing` environment. Only `main` is eligible. The signing jobs compare the original images with the build checksums and verify the bundle ID, version and CPU architecture.
3. Wait for both native runners to sign with Developer ID and the hardened runtime. They submit the app and then the signed disk image to [Apple's notary service](https://developer.apple.com/documentation/security/customizing-the-notarization-workflow). The final ZIP contains the app with its ticket attached.
4. Download the two `tasker-signed-macos-*` artifacts and `tasker-signed-checksums` after verification. Fresh runners check code signatures, tickets, Gatekeeper and the executable in each format. The artifacts expire after seven days. This workflow has read-only repository access and creates no tag or release.

Keep the six secrets in the protected environment. Use `APPLE_TEAM_ID`, `APPLE_DEVELOPER_ID_P12_BASE64` and `APPLE_DEVELOPER_ID_PASSWORD` for signing, and `APPLE_API_KEY_P8_BASE64`, `APPLE_API_KEY_ID` and `APPLE_API_ISSUER_ID` for notarization. Only the signing step receives their values. The temporary keychain and private files are removed when the step exits.

## Check a change

```sh
cargo fmt --package tasker -- --check
cargo clippy --locked --all-targets -- -D warnings
cargo test --locked --release --all-targets
cargo run --locked --example inspect
```

Keep the primary `README.md` in English and the translated pages in `README.<language>.md`. Run `python3 scripts/check-readmes.py` to check navigation, screenshots, local links and download parity across languages.

The process tests only control child processes they spawn. One ignored test is the child fixture. The socket test opens local connections. Linux startup tests use an isolated XDG directory. The read-only `inspect` example reports sensor availability.

Run the optional window test in an interactive Windows session with `cargo +stable-x86_64-pc-windows-msvc test --locked --release --test windows_chrome -- --ignored`. It opens its own window, checks the caption and buttons, then closes it.

### Optional integration checks

Use a local Docker context and set `TASKER_TEST_DOCKER_IMAGE` to an already cached Linux image with `/bin/sleep`. Run `cargo test --locked --test docker_environment -- --ignored`. This creates a disposable container with networking disabled, checks its statistics and processes, exercises start, restart and stop, then removes it.

For WSL, set `TASKER_TEST_WSL_DISTRO` to the name of a running distribution and run `cargo test --locked --lib inspect_active_wsl_distribution -- --ignored`. This reads its process list and listening ports.

To measure the memory used by 450 snapshots of 300 processes, run `cargo test --release --locked --lib profile_history_storage -- --ignored --nocapture`. The comparison covers the numeric process records only.

## Translations

Tasker detects the system language at launch and falls back to English. Run `cargo run --locked -- --language ja` to preview a translation or `cargo run --locked -- --print-language` to check detection without a desktop session.

Change the same key in all five UTF-8 files in `locales/`. Number arguments from `{0}` and keep each one exactly once, in the order the language requires. The build checks keys and placeholders and generates typed Rust functions. Translated strings require no runtime files.

After adding Japanese characters, regenerate the three embedded font weights from [Noto Sans JP](https://github.com/google/fonts/tree/main/ofl/notosansjp). Run `python scripts/subset-japanese.py 'NotoSansJP[wght].ttf'` with fontTools 4.69.1. The script checks that the subset covers the Japanese strings and printable ASCII.

## Repository layout

| Path | Responsibility |
| --- | --- |
| `src/ui/` | GPUI views, keyboard input, process tree and charts |
| `src/i18n.rs`, `locales/`, `build/locales.rs` | Language selection, translations and compile-time checks |
| `src/monitor.rs`, `src/monitor/apps.rs` | Snapshots, socket ownership, executable aliases and application icons |
| `src/gpu/`, `src/storage/`, `src/platform/` | Native sensors, process actions, services, startup and logs |
| `src/worker.rs`, `src/data.rs` | Background operations and up to 15 minutes of in-memory samples |
| `src/traffic.rs`, `src/traffic/` | Per-process throughput and OS counter readers |
| `src/inspect.rs`, `src/thermal.rs` | On-demand process details, file owners and temperatures |
| `src/environments.rs`, `src/probe.rs` | Docker, WSL and bounded CLI queries |
| `assets/`, `packaging/`, `scripts/` | Embedded assets, package metadata and distribution scripts |
| `vendor/` | [GPUI platform fixes](vendor/gpui/TASKER.md) and the Linux/Android errno compatibility patch for xattr |

## GitHub Actions

[Build](https://github.com/dvislobokov/tasker/actions/workflows/build.yml) runs for pushes to `main`, pull requests, manual runs and version tags. Each native runner tests the release profile before packaging. The Linux runner builds all three formats from one executable. A clean Windows runner builds both installers from the verified ZIP, installs each package, checks the installed files against the two expected files in the ZIP, checks the Start menu shortcut, tests the version and language, then uninstalls it. The verification job checks all eight packages and writes `SHA256SUMS.txt`.

To package an existing release without rebuilding Rust, run [Windows installers](https://github.com/dvislobokov/tasker/actions/workflows/windows-installers.yml) manually. Enter the version without `v` and the Windows ZIP digest from that release's checksum file. This read-only workflow verifies the archive before unpacking it and returns the two installers and `SHA256SUMS-Windows.txt` as Actions artifacts. It never publishes or replaces release files.

### Publish a version

1. Set the version in `Cargo.toml`, the Tasker entry in `Cargo.lock` and `packaging/Tasker.plist`. Add `docs/releases/<version>.md` and wait for **Build** to pass on `main`.
2. Run **Sign macOS** on that commit and review the protected environment as described above. Wait for signing and verification on both architectures.
3. Push `v<version>` on that exact commit while the signed artifacts are available. The tag job checks the version, retrieves the verified DMGs from **Sign macOS** on `main` for the same commit, checks the digests and repeats the Gatekeeper checks. Only the tag job can publish. It stops if the signed artifacts are missing or invalid.
4. After publication, run `python3 scripts/pin-downloads.py` and `python3 scripts/check-readmes.py`. Check the published downloads, then commit the updated links across all five READMEs and both guides.

All eight release packages share one `SHA256SUMS.txt`. The separate Windows checksum file covers the installers added to v0.1.0 after publication.
