# Build Tasker

[Tasker](README.md) · [Release workflow](.github/workflows/build.yml) · [User guide](docs/guide.md)

Use stable Rust 1.95 or newer and the checked-in `Cargo.lock`. Run commands from the repository root. The default `desktop` feature includes GPUI, fonts and icons. The application opens a native window and needs a graphical desktop. The `--version` option works without a display.

## Windows x64

Install Visual Studio Build Tools with **Desktop development with C++** and a Windows SDK. Run these commands in PowerShell.

```powershell
rustup toolchain install stable-x86_64-pc-windows-msvc
cargo +stable-x86_64-pc-windows-msvc run --locked --release
.\scripts\build-windows.cmd
```

The script uses the MSVC toolchain and puts the portable ZIP and its unpacked directory in `dist`. Close a running copy from that directory before replacing it.

## Linux x86-64

On Ubuntu, install the build dependencies and the tools for all three packages.

```sh
sudo apt-get update
sudo apt-get install -y --no-install-recommends \
  build-essential clang cmake pkg-config libssl-dev libfontconfig1-dev \
  libxkbcommon-dev libxkbcommon-x11-dev libwayland-dev libvulkan-dev \
  libxcb1-dev libxcb-shape0-dev libxcb-xfixes0-dev libxcb-render0-dev \
  libx11-xcb-dev libzstd-dev libasound2-dev desktop-file-utils \
  dpkg-dev rpm cpio squashfs-tools patchelf curl ca-certificates
cargo run --locked --release
bash scripts/package-linux.sh
```

The script stages one executable, desktop entry, icon and license directory. It computes the Debian shared library dependencies, builds the RPM, verifies the AppImage tools against pinned hashes and checks the resulting files. The [Debian dependency scanner](https://manpages.debian.org/bookworm/dpkg-dev/dpkg-shlibdeps.1.en.html) reads binaries from the build environment. Build on a system compatible with the intended runtime.

For a simple tar archive on the current architecture, run `sh scripts/package-unix.sh`. This path does not need the package creation tools.

## macOS

Use an Intel Mac for x86-64 or an Apple Silicon Mac for arm64. Install Xcode, select its command-line tools and check that the Metal compiler is available.

```sh
xcrun --sdk macosx --find metal
xcrun --sdk macosx --find metallib
cargo run --locked --release
sh scripts/package-unix.sh
```

If the compiler is missing in Xcode 26, install it with `xcodebuild -downloadComponent metalToolchain`. The script builds `dist/Tasker.app`, adds an icon and version metadata, applies an ad hoc signature and packages a ZIP and [disk image](https://keith.github.io/xcode-man-pages/hdiutil.1.html). The GitHub workflow publishes the DMG for each architecture. Public Developer ID signing and notarization are not configured.

## Check a change

```sh
cargo fmt --package tasker -- --check
cargo clippy --locked --all-targets -- -D warnings
cargo test --locked --release --all-targets
cargo run --locked --example inspect
```

The process tests only control child processes they spawn. One ignored test is the child fixture. The socket test opens local connections. Linux startup tests use an isolated XDG directory. The read-only `inspect` example reports sensor availability.

Run the optional window test in an interactive Windows session with `cargo +stable-x86_64-pc-windows-msvc test --locked --release --test windows_chrome -- --ignored`. It opens its own window, checks the caption and buttons, then closes it.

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
| `src/worker.rs`, `src/data.rs` | Background operations and time series |
| `assets/`, `packaging/`, `scripts/` | Embedded assets, package metadata and distribution scripts |
| `vendor/` | [GPUI platform fixes](vendor/gpui/TASKER.md) and the Linux/Android errno compatibility patch for xattr |

## GitHub Actions

[Build](https://github.com/dvislobokov/tasker/actions/workflows/build.yml) runs for code pushes to `main`, pull requests, manual runs and version tags. Each native runner tests the release profile before packaging. The Linux runner builds all three formats from one executable. The last verification job checks the six artifacts and writes `SHA256SUMS.txt`.

For a release, update the version in `Cargo.toml` and the lockfile, add `docs/releases/<version>.md` and verify the build on `main`. Push a tag matching `v<version>` on that commit. Only the tag job can create a release. A version mismatch or a failed build stops publication.
