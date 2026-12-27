<h1 align="center"><img src="assets/apps/tasker.png" width="44" height="44" alt="" align="absmiddle"> Tasker</h1>

<p align="center">
  A native task manager for Windows, Linux and macOS, built with Rust and <a href="https://www.gpui.rs/">GPUI</a>.<br>
  Find the process writing to disk, check which GPU it uses, or open a service’s logs in the same window.
</p>

<p align="center">
  <strong><a href="#get-tasker">Get Tasker</a></strong> &nbsp;·&nbsp;
  <a href="#try-the-demo">Demo</a> &nbsp;·&nbsp;
  <a href="#explore-your-system">Features</a> &nbsp;·&nbsp;
  <a href="docs/guide.ru.md">Руководство на русском</a>
</p>

## Explore your system

| View | What you can do |
| --- | --- |
| **Processes** | Collapse Chrome or Docker into one row. Expand it to see each PID, or switch to the parent–child tree. |
| **Performance** | Follow CPU, memory, disk, network and GPU activity over 1, 5 or 15 minutes. Select a process to trace it on the chart. |
| **Services** | Check a service’s state and recent events before starting, stopping or restarting it. |
| **Network** | Match TCP and UDP sockets to processes and compare traffic across interfaces. |
| **Startup** | Review login items and toggle supported entries. Protected entries stay locked. |
| **Journal** | Filter events by service, severity or text and export the results as UTF-8. |

## Get Tasker

Install stable Rust 1.95 or newer and the [platform build tools](docs/guide.ru.md#быстрый-запуск), then run the native desktop app from the repository root.

```sh
cargo run --locked --release
```

Tasker currently uses a Russian interface. Hardware counters and service controls depend on the operating system, driver and permissions.

## Try the demo

Download [index.html](https://raw.githubusercontent.com/dvislobokov/tasker/main/index.html) and open it locally. The self-contained demo uses simulated data, so you can switch operating systems and try process controls without changing your computer.

[Keyboard shortcuts](docs/guide.ru.md#сочетания-клавиш) · [Window support](vendor/gpui/TASKER.md) · [Report an issue](https://github.com/dvislobokov/tasker/issues)
