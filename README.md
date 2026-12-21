# Tasklumen

**A task manager for Windows that tells you why your PC is slow.**

[![CI](https://github.com/solvaris-studio/tasklumen/actions/workflows/ci.yml/badge.svg?branch=main)](https://github.com/solvaris-studio/tasklumen/actions/workflows/ci.yml)
[![License: MIT or Apache-2.0](https://img.shields.io/badge/license-MIT%20or%20Apache--2.0-blue)](#license)
![Platform: Windows 10 and 11](https://img.shields.io/badge/platform-Windows%2010%20%7C%2011-0078D6)

> **Public beta.** Version 0.1.0-beta.8 is the newest one to try:
> [download it](https://github.com/solvaris-studio/tasklumen/releases). It is not finished. The
> [roadmap](ROADMAP.md) says what comes next.

Tasklumen starts with a conclusion: one plain sentence about what is slowing the PC down, the evidence
for it, and what you can do. The numbers are one click away.

## What it does

- **Says what is going on.** Memory that is full, a disk that cannot keep up, a processor that slows
  down because of heat, an update in the background. When there is no clear cause, it says so.
- **The pages of Task Manager:** processes, performance, app history, startup apps, users, details
  and services. The history of 30 days stays on your PC, and Settings turns it off or deletes it.
- **Looks back.** What made the PC slow ten minutes ago, or last Tuesday? Look back shows each time
  something slowed it down, with what Tasklumen said then.
- **Finds the culprit** that keeps a file or a folder open, or that uses a network port.
- **Ctrl+K** finds an app, a page, a service or a command by a part of its name. Everything else in the
  window works with the keyboard too: Tab, the arrows and Enter.
- **Stands still when you want to read it.** Settings sets how often the numbers change, or pauses them;
  F5 measures at once.
- **Stays in the tray**, if you want it to: the icon shows how busy the processor is, and lights up when
  something slows the PC down. A click shows what it is, without the whole window. Ctrl+Alt+Esc opens
  that. It can also start with Windows.
- **A widget** shows the same on top of your other windows, if you turn it on: small, medium or large, and
  wherever you drag it.
- **Answers in a terminal too:** `tl why` prints the same sentence, `tl history` what slowed the PC down
  before, `tl ps` what uses the most now, and `--json` gives each to a script. `tl doctor` says what can
  be read on this PC, for a report about a problem, and `tl record` writes down two minutes without the names
  of your apps. See [the command line](docs/COMMAND_LINE.md).
- **Answers your AI assistant**, if you allow it: `tl mcp` connects one that speaks the Model Context
  Protocol, so that you can ask it why the PC is slow. It only reads, and it is off until you turn it on.
- **Records one minute** while the PC feels slow, if the reason is not clear. You save it as a file for
  whoever helps you; your apps have no names in it, and nothing is sent.
- **Asks before it ends anything.** "Ask to close" comes first; "End task" says what will be lost.
- **Starts and stops services**, and switches apps that start for every user, in the copy that setup
  installed for all users. That goes through the optional Tasklumen service, after one approval of Windows
  that lasts until Tasklumen quits.
- **Opens with Ctrl+Shift+Esc**, if you want: in the copy for all users, Settings > Task Manager lets Windows
  open Tasklumen in place of Task Manager. Ctrl+Alt+Esc needs no change in Windows.
- **Speaks English, Hebrew, German, Spanish, French, Portuguese and Russian**, as the display language of
  Windows is set. In Hebrew its windows read from right to left.

Tasklumen suggests and you decide: it never ends or changes anything on its own. A value it cannot read
is shown as missing, never as zero. It installs no driver.

## What comes next

- More commands for the command line.
- Chinese and Japanese, and updates that install themselves.

## Install

Download setup or the portable ZIP from the [releases](https://github.com/solvaris-studio/tasklumen/releases),
for x64 or ARM64. The programs have no code signature yet, so Windows warns at the first start: choose
*More info*, then *Run anyway*. The release says how to check a download. Setup installs Tasklumen for all
users, or only for you without an administrator.

## Build it

You need Windows 10 22H2 or Windows 11 (x64 or ARM64) and:

- [Rust](https://rustup.rs). The right version is installed on first use, see `rust-toolchain.toml`.
- Visual Studio Build Tools with the C++ workload and a Windows SDK. The build uses `fxc.exe` from the
  SDK to compile shaders.

```powershell
cargo run --profile quick -p tasklumen
```

## Documentation

- [The command line](docs/COMMAND_LINE.md): `tl why`, `tl history`, `tl ps`, `tl record`,
  `tl doctor` and `tl mcp`, also for scripts
- [Architecture](docs/ARCHITECTURE.md): the parts and the rules between them
- [Contributing](CONTRIBUTING.md)
- [Security](SECURITY.md) and [privacy](PRIVACY.md)

Tasklumen is made by Solvaris. Most of the code is written with AI tools. Every change has to pass
automated tests before it is merged.

## License

[MIT](LICENSE-MIT) or [Apache-2.0](LICENSE-APACHE), whichever you prefer. `vendor/` holds modified
copies of two crates of GPUI Fast, by Longbridge and Zed Industries, under Apache-2.0 with small parts
under MIT; see [vendor/README.md](vendor/README.md).

Tasklumen is an independent project, not affiliated with Microsoft. Microsoft and Windows are trademarks
of the Microsoft group of companies.
