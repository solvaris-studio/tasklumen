## Download and first start

### Which file do I need? {#which-file}

Most PCs are x64. Settings > System > About says which kind yours is. Setup installs Tasklumen for everybody on the PC, which asks for an administrator, or only for you, which does not. The portable copy is a ZIP file: unpack it and start `tasklumen.exe`. The files are on the [home page](/#download).

### Which versions of Windows does it need? {#windows}

Windows 10 22H2 or Windows 11, x64 or ARM64. It has not been tested on Windows 10 yet, so a [report]({repo}/issues/new/choose) from there helps, also a good one.

### Windows says "Windows protected your PC" {#smartscreen}

The files are not signed yet, so Windows does not know them. If you downloaded the file from this site or from our [release page]({repo}/releases) and want to go on, choose *More info*, then *Run anyway*. On a PC of a company, the company can forbid that.

The [Code signing policy](/code-signing-policy/) says how to check that you have the file we published.

### Tasklumen does not start, and Smart App Control is on {#smart-app-control}

Smart App Control is a part of Windows 11 that blocks programs without a signature that it does not know. It has no exception for a single program. Please wait for a signed version. Do not turn the protection off for us.

### My antivirus program reports Tasklumen {#antivirus}

New programs that few people have are sometimes reported by mistake. Do not turn the antivirus program off for us. Please [tell us]({repo}/issues/new/choose) its name, the name of the detection and the version of Tasklumen.

### Somebody asks me to paste a command {#commands}

That is not us. Nobody from the project will contact you first and ask you to paste a command, to turn off a protection of Windows or to install a certificate. Tasklumen is published in one place: the [releases on GitHub]({repo}/releases).

## Every day

### How do I open it quickly? {#shortcut}

When you close the window for the first time, Tasklumen asks whether it should stay in the tray. While it is there, Ctrl+Alt+Esc opens it, and nothing changes in Windows.

### Can it open instead of Windows Task Manager? {#instead}

Yes, in the copy that setup installs for everybody. In Settings, under Task Manager, turn on "Open Tasklumen instead". Then Ctrl+Shift+Esc and the menu of the taskbar open Tasklumen. Windows asks for an administrator first.

For this, one value in the registry changes, and two scheduled tasks bring Windows Task Manager back if Tasklumen is damaged. Windows Task Manager itself does not change. Malware uses that value too, so some security programs report or remove it. You can turn it off again at any time.

### It says that my PC runs normally, but it feels slow {#still-slow}

Tasklumen names a cause only when it can measure one. Choose "It still feels slow" on the page Now. "Record one minute on this PC" then makes a recording that you can save and attach to a [report]({repo}/issues/new/choose). In it, your apps are called App-A, App-B and so on.

### Why is the processor temperature missing? {#temperature}

On many PCs only a driver can read it, and Tasklumen installs none. A value that it cannot read is shown as missing, never as zero.

### Which languages does it speak? {#languages}

The display language of Windows, if Tasklumen knows it, and otherwise English. Version 0.1.0-beta.8 knows English and Hebrew. Later versions also know German, Spanish, French, Portuguese, Russian, Chinese and Japanese.

### Does it work with a screen reader? {#screen-reader}

Not in version 0.1.0-beta.8. Later versions work with Narrator on the page Now, in questions, in the list of pages and in the table of Processes, and they follow the contrast themes of Windows. [What is new](/whats-new/) has the details.

## Update and remove

### How do I update it? {#update}

Download the new setup and start it. It puts the new version in the place of the old one, also while Tasklumen is open, and your settings and the history stay. For a portable copy, download the new ZIP file. Version {version} does not look for new versions by itself.

### How do I remove it? {#remove}

In Windows, open Settings > Apps and remove Tasklumen. It asks whether your settings and the history should go too. For a portable copy, turn off "Start with Windows" in its Settings if you had turned it on, quit it, and delete its folder.

## Your data

### Does it send anything? {#sends}

No. Version {version} sends nothing. The page [Privacy](/privacy/) says what later versions may ask GitHub, and only after your yes.

### Where is the history? {#history}

In `%LOCALAPPDATA%\Tasklumen`, or next to the program in a portable copy. In Settings you can turn it off, pause it, keep it for 1, 7 or 30 days, or delete it.

## Something is wrong

### Where do I report a problem? {#report}

[On GitHub]({repo}/issues/new/choose). The form asks for the version, which stands in Settings, and for what `tl doctor` says. Issues are public, so leave out names of files and people. For a security problem, use the [private form]({repo}/security/advisories/new).
