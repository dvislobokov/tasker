<h1 align="center"><img src="assets/apps/tasker.png" width="44" height="44" alt="" align="absmiddle"> Tasker</h1>

<p align="center">
  <strong>English</strong> &nbsp;·&nbsp;
  <a href="README.ru.md">Русский</a> &nbsp;·&nbsp;
  <a href="README.es.md">Español</a> &nbsp;·&nbsp;
  <a href="README.it.md">Italiano</a> &nbsp;·&nbsp;
  <a href="README.ja.md">日本語</a>
</p>

<p align="center">
  A native task manager for Windows, Linux and macOS, built with Rust and <a href="https://www.gpui.rs/">GPUI</a>.<br>
  Find the process writing to disk, check its GPU usage or open a service’s logs in the same window.
</p>

<p align="center">
  <strong><a href="#download">Download</a></strong> &nbsp;·&nbsp;
  <a href="docs/guide.md#try-the-demo">Demo (RU)</a> &nbsp;·&nbsp;
  <a href="docs/guide.md">Guide</a> &nbsp;·&nbsp;
  <a href="build.md">Build</a>
</p>

<p align="center">
  <a href="docs/screenshots/processes.png"><img src="docs/screenshots/processes.png" width="890" alt="Tasker on Windows with Chrome and Docker grouped by application, pinned processes and resource usage by PID"></a>
</p>

## Download

<table>
  <tr>
    <td width="430"><img src="assets/apps/windows.png" width="24" height="24" alt="" align="absmiddle">&nbsp;&nbsp;<strong>Windows</strong> · AMD64<br><br>
      <a href="https://github.com/dvislobokov/tasker/releases/download/v0.2.1/Tasker-Windows-x86_64-Setup.exe">Setup EXE</a> &nbsp;·&nbsp;
      <a href="https://github.com/dvislobokov/tasker/releases/download/v0.2.1/Tasker-Windows-x86_64.msi">MSI</a> &nbsp;·&nbsp;
      <a href="https://github.com/dvislobokov/tasker/releases/download/v0.2.1/Tasker-Windows-x86_64.zip">Portable ZIP</a></td>
    <td width="430"><img src="assets/apps/linux.png" width="24" height="24" alt="" align="absmiddle">&nbsp;&nbsp;<strong>Linux</strong> · AMD64<br><br>
      <a href="https://github.com/dvislobokov/tasker/releases/download/v0.2.1/Tasker-Linux-x86_64.AppImage">AppImage</a> &nbsp;·&nbsp;
      <a href="https://github.com/dvislobokov/tasker/releases/download/v0.2.1/tasker_0.2.1_amd64.deb">DEB</a> &nbsp;·&nbsp;
      <a href="https://github.com/dvislobokov/tasker/releases/download/v0.2.1/tasker-0.2.1-1.x86_64.rpm">RPM</a></td>
  </tr>
  <tr>
    <td width="430"><img src="assets/apps/apple.png" width="24" height="24" alt="" align="absmiddle">&nbsp;&nbsp;<strong>macOS</strong> · Apple Silicon<br><br>
      <a href="https://github.com/dvislobokov/tasker/releases/download/v0.2.1/Tasker-macOS-arm64.dmg">ARM64 DMG</a></td>
    <td width="430"><img src="assets/apps/apple.png" width="24" height="24" alt="" align="absmiddle">&nbsp;&nbsp;<strong>macOS</strong> · Intel<br><br>
      <a href="https://github.com/dvislobokov/tasker/releases/download/v0.2.1/Tasker-macOS-x86_64.dmg">AMD64 DMG</a></td>
  </tr>
</table>

Choose **Setup EXE** for your Windows account or **MSI** for all users (administrator rights required). To run Tasker without installing it, extract the **ZIP** and open `Tasker.exe`.

[Release notes](docs/releases/0.2.1.md) · [Installation](docs/guide.md#install) · [GitHub Actions](https://github.com/dvislobokov/tasker/actions/workflows/build.yml)

SHA-256 · [SHA256SUMS.txt](https://github.com/dvislobokov/tasker/releases/download/v0.2.1/SHA256SUMS.txt)

The Windows packages are unsigned. Starting with v0.2.0, the macOS downloads are signed with Developer ID and notarized by Apple.

## Inside Tasker

- **[Processes](docs/guide.md#processes)** — Expand Chrome or Docker to see individual PIDs, switch to a parent–child tree and pin the programs you check most often. [Preview icons for editors, browsers and developer tools](docs/screenshots/tools.png).
- **[Performance](docs/guide.md#performance)** — Trace CPU, memory, disk, network and GPU activity over 1, 5 or 15 minutes. Select a process to follow its history.
- **[Services](docs/guide.md#services-and-logs)** — Review recent events, then start, stop or restart a service. Tasker requests administrator approval only when needed.
- **[Network](docs/guide.md#network-and-startup)** — Match TCP and UDP sockets to processes and compare transfer rates across interfaces.
- **[Startup](docs/guide.md#network-and-startup)** — See what runs at login and enable or disable supported entries.
- **[Logs](docs/guide.md#services-and-logs)** — Filter events by service, severity or text and export the results as UTF-8.

**[New in 1.0.0](docs/guide.md#environments)** — Search across Tasker with Ctrl/⌘ K, find processes using a file, inspect temperatures and compare network traffic. Open **Environments** for Docker and WSL. On Windows, use **Settings** to make Ctrl+Shift+Esc open Tasker.

<table>
  <tr>
    <td width="430"><a href="docs/screenshots/disk.png"><img src="docs/screenshots/disk.png" alt="Disk activity with separate read and write curves, process ranking, capacity and latency"></a></td>
    <td width="430"><a href="docs/screenshots/gpu.png"><img src="docs/screenshots/gpu.png" alt="GPU load, per-process usage, engine totals and video memory for the selected adapter"></a></td>
  </tr>
  <tr>
    <td><a href="docs/guide.md#disk"><strong>Disk activity</strong></a> · Read and write rates by process</td>
    <td><a href="docs/guide.md#gpu"><strong>GPU activity</strong></a> · Switch between adapters</td>
  </tr>
</table>

Screenshots show the desktop app with sample data. Hardware metrics depend on the operating system, driver and permissions.

## Appearance and language

Tasker follows the system appearance at launch and as it changes. Open [**Settings → Theme**](docs/guide.md#theme) to choose **System**, **Light** or **Dark**. Tasker remembers your choice. [Preview theme settings](docs/screenshots/settings.png).

Tasker follows your system language and supports English, Russian, Spanish, Italian and Japanese. It falls back to English if the language is unavailable or unsupported. Use `--language ja` to launch once in Japanese.

[Keyboard shortcuts](docs/guide.md#keyboard-shortcuts) · [Build from source](build.md) · [Report an issue](https://github.com/dvislobokov/tasker/issues)
