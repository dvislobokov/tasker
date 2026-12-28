# Tasker guide

[Download Tasker](https://github.com/dvislobokov/tasker/releases/latest) · [Русская версия](guide.ru.md) · [Build from source](../build.md)

## Install

| System | Installation |
| --- | --- |
| Windows x64 | Run the Setup EXE for your account or the MSI for all users. For portable use, extract the ZIP and open `Tasker.exe`. The Windows packages are unsigned. |
| macOS | Choose the DMG for Apple Silicon or Intel, open it and drag Tasker into Applications. Starting with v0.2.0, Apple has notarized both the Developer ID–signed app and the disk image. |
| Linux x86-64 | Choose one of the formats below. You need a graphical desktop, X11 or Wayland, a Vulkan driver and XCB. The AppImage bundles the XKB keyboard libraries. |

On Windows, choose one installation method. Setup installs in `%LOCALAPPDATA%\Programs\Tasker` by default and offers a desktop shortcut. The MSI installs in `%ProgramFiles%\Tasker` and requires administrator rights. Both add a Start menu shortcut. To switch between them, uninstall Tasker in **Settings → Apps** first.

If an older taskbar pin stops working after an MSI update, unpin it. Open `%ProgramFiles%\Tasker\Tasker.exe`, right-click the running Tasker icon and choose **Pin to taskbar**.

For a portable Linux copy, make the AppImage executable.

```sh
chmod +x Tasker-Linux-x86_64.AppImage
./Tasker-Linux-x86_64.AppImage
```

If FUSE is unavailable, run `./Tasker-Linux-x86_64.AppImage --appimage-extract-and-run`. For a system installation, run the command matching your distribution from the download directory.

```sh
# Debian or Ubuntu
sudo apt install ./tasker_0.2.1_amd64.deb

# Fedora
sudo dnf install ./tasker-0.2.1-1.x86_64.rpm
```

Calculate the file's SHA-256 digest with `Get-FileHash` in PowerShell, `shasum -a 256` on macOS, or `sha256sum` on Linux. Compare it with the matching entry for your download. [SHA256SUMS.txt](https://github.com/dvislobokov/tasker/releases/download/v0.2.1/SHA256SUMS.txt).

## Language

Tasker uses the system language each time it starts. English, Russian, Spanish, Italian and Japanese are available, including regional variants such as `es-MX` or `ja_JP.UTF-8`. An unsupported or unavailable locale selects English. Process names, file paths and original log messages keep their source text.

For one session, pass `--language` followed by `en`, `ru`, `es`, `it` or `ja`. For example, run `.\Tasker.exe --language es` in PowerShell, `tasker --language it` on Linux or `/Applications/Tasker.app/Contents/MacOS/Tasker --language ja` on macOS. Use `--print-language` to check the selected code without opening a window.

## Theme

Open **Settings → Theme** with **Ctrl+,** on Windows or Linux, or **⌘+,** on macOS. Click a preview or press **←** and **→** to switch. The change is immediate and Tasker remembers your choice after restart.

- **System** follows the OS at launch and when the system appearance changes. This is the default for new and existing profiles. Linux uses the desktop portal. If no preference is available, Tasker uses light colors.
- **Light** and **Dark** stay fixed until you choose another mode.

Preview [Settings](screenshots/settings.png) or [Processes in dark mode](screenshots/processes.dark.png) with sample data.

## Processes

**Processes** opens first. Search for a name, PID or user. Click a heading to sort, or open **Columns** to change the columns. Use the context menu to pin a process to the sidebar.

Open **Groups** to change the list.

- **By application** combines related processes of an application owned by the same user. A collapsed row shows the combined load. Expand it to see each PID.
- **Process tree by PID** follows the parent process reported by the OS. A matching child remains visible even when a filter hides its parent.
- **Flat list** shows every matching PID separately.

Select an individual process before suspending or terminating it. Review the confirmation carefully. Normal exit resumes processes that Tasker itself suspended. Pausing the display only freezes the view.

The [application catalog](screenshots/tools.png) matches executable names, helper processes, installation paths and common desktop launchers. It includes over 500 icons, from Chromium and JetBrains IDEs to Godot, PowerToys, Cargo and command-line utilities. Windows can also read icons from installed executables. The catalog is embedded and works offline.

## Performance

Open **Performance** and choose a metric. The graph keeps up to 15 minutes of samples in memory starting when you open Tasker. Click a process in the ranking to follow its history.

### Disk

Under **Disk**, blue is read throughput and green is write throughput. Choose a device to check free space, active time, IOPS and latency where available. On Windows, drive letters that share a physical disk appear together. The health label comes from the OS.

Select **Read** or **Write** to sort processes by that rate. The process table covers all devices even while a single drive is selected. Windows process I/O can also include pipes and other non-disk operations. Its totals can differ from the physical disk graph.

### GPU

Select an adapter above the graph to switch its history. On Windows, Tasker shows the busiest engine on that adapter and reports dedicated and shared memory separately. The GPU column on the Processes page covers all adapters. Linux uses available DRM and NVIDIA data. On macOS, readings depend on the driver. A dash means no reading was available.

## Services and logs

Open **Services** to inspect a service, its status and recent events. Confirm a start, stop, restart or startup change in Tasker. If additional rights are needed, Windows uses UAC, Linux uses the desktop's polkit agent and macOS requests administrator approval for the selected user agent. Enter credentials only in the system dialog. Tasker refreshes the service list after the request, including when you cancel.

On macOS, a job configured with `KeepAlive` can start again after a stop. If Linux reports that interactive authentication is required, check that a polkit agent is running in your desktop session.

Open **Logs** to see up to 200 accessible events. Filter by service, severity or text, then export the selection as UTF-8. Windows reads the System and Application event logs. Linux uses systemd and journald. On macOS, Tasker reads the current user's launchd services and queries Unified Log.

## Network and startup

**Network** lists TCP and UDP sockets and their owners. Process rows show socket counts. Transfer rates are measured per network interface.

**Startup** lists Windows Run and Startup entries, Linux XDG entries or macOS LaunchAgents. A padlock marks entries that Tasker cannot change.

## Keyboard shortcuts

| Keys | Action |
| --- | --- |
| Ctrl/⌘ K | Search |
| Ctrl/⌘ Enter | Start a program |
| Alt/⌥ 1–6 | Switch views |
| ↑ / ↓ / Enter | Select and inspect a row |
| → / ← | Expand a group, move to a child, collapse or move to the parent |
| Shift F10 / Delete | Open the process menu or request termination |
| Space / F5 | Pause updates or refresh |
| Ctrl/⌘ , | Settings |
| F1 / Esc | Show shortcuts or dismiss the active panel |

## Try the demo

Save [index.html](https://raw.githubusercontent.com/dvislobokov/tasker/main/index.html) and open it locally in a browser. This Russian-language prototype uses simulated data and embedded assets. Switch between systems and try the controls without affecting your computer. Reload to reset the demo. The native app adds live hardware readings, process grouping and OS controls.
