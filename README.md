<p align="center"><img src="assets/logo/app.svg" width="96" height="96" alt="Tasklumen logo"></p>

<h1 align="center">Tasklumen</h1>

<p align="center"><b>A task manager for Windows that tells you why your PC is slow.</b></p>

<p align="center">
  <a href="https://github.com/solvaris-studio/tasklumen/releases/latest"><img src="https://img.shields.io/badge/Download-for_Windows-5CC8FF?style=for-the-badge&logoColor=black" alt="Download for Windows"></a>
  <a href="https://tasklumen.pages.dev/"><img src="https://img.shields.io/badge/Website-tasklumen.pages.dev-434F48?style=for-the-badge" alt="Website: tasklumen.pages.dev"></a>
</p>

<p align="center">
  <a href="https://github.com/solvaris-studio/tasklumen/actions/workflows/ci.yml"><img src="https://github.com/solvaris-studio/tasklumen/actions/workflows/ci.yml/badge.svg?branch=main" alt="CI"></a>
  <a href="https://github.com/solvaris-studio/tasklumen/releases/latest"><img src="https://img.shields.io/github/v/release/solvaris-studio/tasklumen?label=version" alt="Newest version"></a>
  <img src="https://img.shields.io/badge/platform-Windows%2011%20%7C%2010%20(not%20tested%20yet)-0078D6" alt="Windows 11, and Windows 10, which is not tested yet">
  <a href="#license"><img src="https://img.shields.io/badge/license-MIT%20or%20Apache--2.0-blue" alt="MIT or Apache 2.0 license"></a>
</p>

<p align="center"><b>English</b> · <a href="README.de.md">Deutsch</a> · <a href="README.es.md">Español</a> · <a href="README.fr.md">Français</a> · <a href="README.pt-BR.md">Português</a> · <a href="README.ru.md">Русский</a> · <a href="README.he.md">עברית</a> · <a href="README.zh-CN.md">简体中文</a> · <a href="README.ja.md">日本語</a></p>

<p align="center"><img src="docs/images/now.webp" width="800" alt="The first page: 'The processor is 88% busy. Lanternfish Video is using 82%', with a button that asks the app to close"></p>

Tasklumen starts with a conclusion: one plain sentence about what is slowing the PC down, the evidence for it, and what you can do. The numbers are one click away. It suggests and you decide: it never ends or changes anything on its own.

> **Not signed yet.** The programs have no code signature yet: if Smart App Control is on in your Windows 11, Tasklumen will probably [not start](docs/INSTALL.md#the-first-start).

## What it does

- **Says what is going on.** Memory that is full, a disk that cannot keep up, a processor that slows down because of heat, an update in the background. When there is no clear cause, it says so.
- **Looks back.** What made the PC slow ten minutes ago, or last Tuesday? It shows each time something slowed it down, with what Tasklumen said then.
- **Has every page of Task Manager:** processes, performance, app history, startup apps, users, details and services.
- **Finds the culprit** that keeps a file or a folder open, or that uses a network port.
- **Asks before it ends anything.** "Ask to close" comes first; "End task" says what will be lost.
- **Stays on your PC.** The history of 30 days is yours: Settings turns it off or deletes it. A value it cannot read is shown as missing, never as zero, and it installs no driver.

<p align="center">
  <img src="docs/images/processes.webp" width="32%" alt="Processes, with the memory of each app as a bar">
  <img src="docs/images/performance.webp" width="32%" alt="Performance over the last minute">
  <img src="docs/images/history.webp" width="32%" alt="What each app used in the last seven days">
</p>
<p align="center"><sub>The pictures show the demo mode: a made-up PC with made-up apps.<br><a href="https://tasklumen.pages.dev/#demo">Try it in the browser</a></sub></p>

<details>
<summary><b>Everything else it can do</b></summary>

- **Ctrl+K** finds an app, a page, a service or a command by a part of its name. Everything else in the window works with the keyboard too: Tab, the arrows and Enter.
- **Stands still when you want to read it.** Settings sets how often the numbers change, or pauses them; F5 measures at once.
- **Stays in the tray**, if you want it to: the icon shows how busy the processor is, and lights up when something slows the PC down. A click shows what it is, without the whole window. Ctrl+Alt+Esc opens that. It can also start with Windows.
- **A widget** shows the same on top of your other windows, if you turn it on: small, medium or large, and wherever you drag it.
- **Answers in a terminal too:** `tl why` prints the same sentence, `tl history` what slowed the PC down before, `tl ps` what uses the most now, and `--json` gives each to a script. `tl doctor` says what can be read on this PC, for a report about a problem, and `tl record` writes down two minutes without the names of your apps. See [the command line](docs/COMMAND_LINE.md).
- **Answers your AI assistant**, if you allow it: `tl mcp` connects one that speaks the Model Context Protocol, so that you can ask it why the PC is slow. It only reads, and it is off until you turn it on.
- **Records one minute** while the PC feels slow, if the reason is not clear. You save it as a file for whoever helps you; your apps have no names in it, and nothing is sent.
- **Starts and stops services**, and switches apps that start for every user, in the copy that setup installed for all users. That goes through the optional Tasklumen service, after one approval of Windows that lasts until Tasklumen quits.
- **Opens with Ctrl+Shift+Esc**, if you want: in the copy for all users, Settings > Task Manager lets Windows open Tasklumen in place of Task Manager. Ctrl+Alt+Esc needs no change in Windows.
- **Speaks English, Hebrew, German, Spanish, French, Portuguese, Russian, Chinese and Japanese**, as the display language of Windows is set. In Hebrew its windows read from right to left.

</details>

## Install

Tasklumen is made for Windows 11 and for Windows 10 22H2, x64 and ARM64. The automated tests run on Windows 11 and on Windows Server 2025. On Windows 10 nobody has tested it yet; if you try it there, please [tell us](https://github.com/solvaris-studio/tasklumen/issues) how it went.

**If Smart App Control is on, Tasklumen will probably not start**, because the programs have no code signature yet. Windows 11 has no exception for a single program. Please wait for a signed version, and do not turn the protection off for us. On other PCs Windows warns at [the first start](docs/INSTALL.md#the-first-start).

Download setup or the portable ZIP from the [newest release](https://github.com/solvaris-studio/tasklumen/releases/latest). Setup installs Tasklumen for all users, or only for you without an administrator. If you say yes to it, Tasklumen looks for a new version once a day, and installs one only when you press Install. [Install, check and remove](docs/INSTALL.md) says how to [check a download](docs/INSTALL.md#check-a-download) and how to [remove Tasklumen](docs/INSTALL.md#remove-it). [Code signing policy](CODE_SIGNING.md).

## Build it

You need Windows 10 22H2 or Windows 11 (x64 or ARM64) and:

- [Rust](https://rustup.rs). The right version is installed on first use, see `rust-toolchain.toml`.
- Visual Studio Build Tools with the C++ workload and a Windows SDK. The build uses `fxc.exe` from the SDK to compile shaders.

```powershell
cargo run --profile quick -p tasklumen
```

## Documentation

- [The command line](docs/COMMAND_LINE.md), also for scripts
- [Architecture](docs/ARCHITECTURE.md): the parts and the rules between them
- [Contributing](CONTRIBUTING.md), [security](SECURITY.md) and [privacy](PRIVACY.md)

Most of the code is written with AI tools. One person decides what goes in and answers for it. Every change has to pass automated tests before it is merged.

## License

[MIT](LICENSE-MIT) or [Apache-2.0](LICENSE-APACHE), whichever you prefer. `vendor/` holds modified copies of two crates of GPUI Fast, by Longbridge and Zed Industries, under Apache-2.0 with small parts under MIT; see [vendor/README.md](vendor/README.md).

Tasklumen is an independent project, not affiliated with Microsoft. Microsoft and Windows are trademarks of the Microsoft group of companies.

<!-- solvaris-links:start -->

---

<p align="center">
  <b>Made by Solvaris</b><br>
  <a href="https://solvaris-website.pages.dev/">More apps, games and extensions</a>
</p>

<p align="center">
  <a href="https://www.youtube.com/@solvaris-studio"><img src="https://img.shields.io/badge/YouTube-FF0000?logo=youtube&amp;logoColor=white" alt="YouTube"></a>
  <a href="https://www.instagram.com/sol.varis/"><img src="https://img.shields.io/badge/Instagram-E4405F?logo=instagram&amp;logoColor=white" alt="Instagram"></a>
  <a href="https://www.tiktok.com/@solvaris1"><img src="https://img.shields.io/badge/TikTok-000000?logo=tiktok&amp;logoColor=white" alt="TikTok"></a>
</p>

<p align="center">
  This project is free. If it helps you, you can support its development:
</p>

<p align="center">
  <a href="https://ko-fi.com/solvaris1"><img src="https://img.shields.io/badge/Ko--fi-FF5E5B?logo=kofi&amp;logoColor=white" alt="Ko-fi"></a>
  <a href="https://buymeacoffee.com/solvaris"><img src="https://img.shields.io/badge/Buy%20Me%20a%20Coffee-FFDD00?logo=buymeacoffee&amp;logoColor=black" alt="Buy Me a Coffee"></a>
  <a href="https://www.patreon.com/c/Solvaris"><img src="https://img.shields.io/badge/Patreon-FF424D?logo=patreon&amp;logoColor=white" alt="Patreon"></a>
</p>

<!-- solvaris-links:end -->
