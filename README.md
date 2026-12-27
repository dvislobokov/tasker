<h1 align="center"><img src="assets/apps/tasker.png" width="44" height="44" alt="" align="absmiddle"> Tasker</h1>

<p align="center">
  A native task manager for Windows, Linux and macOS, built with Rust and <a href="https://www.gpui.rs/">GPUI</a>.<br>
  Find the process writing to disk, see which GPU it uses, or open a service’s logs in the same window.
</p>

<p align="center">
  <strong><a href="#download">Download</a></strong> &nbsp;·&nbsp;
  <a href="docs/guide.md#try-the-demo">Demo</a> &nbsp;·&nbsp;
  <a href="docs/guide.md">Guide</a> &nbsp;·&nbsp;
  <a href="build.md">Build</a> &nbsp;·&nbsp;
  <a href="docs/guide.ru.md">По-русски</a>
</p>

<p align="center">
  <a href="docs/screenshots/processes.png"><img src="docs/screenshots/processes.png" width="890" alt="Tasker on Windows with Chrome and Docker grouped by application, pinned processes and CPU, memory, disk, network and GPU columns"></a>
</p>

## Download

<table>
  <tr>
    <td width="430"><img src="assets/apps/windows.png" width="24" height="24" alt="" align="absmiddle">&nbsp;&nbsp;<strong>Windows</strong> · AMD64<br><br>
      <a href="https://github.com/dvislobokov/tasker/releases/download/v0.1.0/Tasker-Windows-x86_64.zip">Portable ZIP</a></td>
    <td width="430"><img src="assets/apps/linux.png" width="24" height="24" alt="" align="absmiddle">&nbsp;&nbsp;<strong>Linux</strong> · AMD64<br><br>
      <a href="https://github.com/dvislobokov/tasker/releases/download/v0.1.0/Tasker-Linux-x86_64.AppImage">AppImage</a> &nbsp;·&nbsp;
      <a href="https://github.com/dvislobokov/tasker/releases/download/v0.1.0/tasker_0.1.0_amd64.deb">DEB</a> &nbsp;·&nbsp;
      <a href="https://github.com/dvislobokov/tasker/releases/download/v0.1.0/tasker-0.1.0-1.x86_64.rpm">RPM</a></td>
  </tr>
  <tr>
    <td width="430"><img src="assets/apps/apple.png" width="24" height="24" alt="" align="absmiddle">&nbsp;&nbsp;<strong>macOS</strong> · Apple Silicon<br><br>
      <a href="https://github.com/dvislobokov/tasker/releases/download/v0.1.0/Tasker-macOS-arm64.dmg">ARM64 DMG</a></td>
    <td width="430"><img src="assets/apps/apple.png" width="24" height="24" alt="" align="absmiddle">&nbsp;&nbsp;<strong>macOS</strong> · Intel<br><br>
      <a href="https://github.com/dvislobokov/tasker/releases/download/v0.1.0/Tasker-macOS-x86_64.dmg">AMD64 DMG</a></td>
  </tr>
</table>

[Release notes](docs/releases/0.1.0.md) · [SHA-256 checksums](https://github.com/dvislobokov/tasker/releases/download/v0.1.0/SHA256SUMS.txt) · [Installation](docs/guide.md#install) · [GitHub Actions](https://github.com/dvislobokov/tasker/actions/workflows/build.yml)

Tasker follows your [system language](docs/guide.md#language) and defaults to English if it cannot find a match. Preview the interface in [English](docs/screenshots/processes.png), [Русский](docs/screenshots/processes.ru.png), [Español](docs/screenshots/processes.es.png), [Italiano](docs/screenshots/processes.it.png) or [日本語](docs/screenshots/processes.ja.png).

The Windows build is unsigned. Mac builds use ad hoc signatures and have not been notarized.

## Inside Tasker

- **[Processes](docs/guide.md#processes)** — expand Chrome or Docker into individual PIDs, switch to a parent–child tree, and pin the programs you check most often. [Recognize editors, browsers and developer tools by their icons](docs/screenshots/tools.png).
- **[Performance](docs/guide.md#performance)** — trace CPU, memory, disk, network and GPU activity over 1, 5 or 15 minutes. Click a process to follow its history.
- **[Services](docs/guide.md#services-and-logs)** — read the latest events before starting, stopping or restarting a service.
- **[Network](docs/guide.md#network-and-startup)** — match TCP and UDP sockets to processes and compare transfer rates across interfaces.
- **[Startup](docs/guide.md#network-and-startup)** — see which programs run at login and toggle supported entries.
- **[Logs](docs/guide.md#services-and-logs)** — filter events by service, severity or text and export the result as UTF-8.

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

Screenshots show the native desktop app with sample data. Hardware metrics depend on the operating system, driver and permissions.

[Keyboard shortcuts](docs/guide.md#keyboard-shortcuts) · [Build from source](build.md) · [Report an issue](https://github.com/dvislobokov/tasker/issues)
