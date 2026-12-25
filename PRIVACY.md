# Privacy

**Today:** the app sends nothing. It stores two files in `%LOCALAPPDATA%\Tasklumen`, or next to the
program in the portable version: the history and the settings. The history holds the numbers of the PC
and of each app, with the name of the app, and the sentences that the app showed, with a note if you
used the button under one or said that the PC still feels slow; never file paths or user names. If you let
Tasklumen stay in the tray, the history goes on while the window is closed. If you turn on the start with
Windows, it also writes one entry into the registry of your account, which goes when you turn it off or
remove Tasklumen. The settings hold only what you chose in Settings or answered to a question of the app,
that the app told you about the history, where you put the widget on each screen, and the names of the
apps that you chose not to record: those apps are kept in the history only in the sum of all others. In Settings you can turn the history off,
which deletes its file, keep it for 1, 7 or 30 days, pause it, or delete the last hour, the last day or
all of it. "Save a copy" writes the history to a file you choose, and nowhere else. `tl history` shows it in
your terminal when you ask for it. `tl record` prints what it measures, without the names of your apps,
files and users, for a file of yours; it sends nothing either. "Record one minute on this PC" in the window
does the same: the recording is in the memory of the window, and reaches the disk only if you save it. If you
let AI assistants ask Tasklumen, which is off until you turn it on in Settings, `tl mcp` answers an assistant
on this PC that you connected yourself: with what `tl why` and `tl ps` say, so also with the names of your apps
and processes, and after a second switch with the history. Version 0.1.0-beta.1 stored nothing but what setup installs. Settings has the switch for the update check:
until a version has the keys to check a new one with, it asks nobody, whatever the switch says. The settings
for crash reports come in a later version.

These rules apply to every release:

- **No account, no ads, no usage statistics.**
- **What the app sees stays on your PC.** Tasklumen never sends the names of processes, files and windows
  anywhere.
- **An AI assistant** reads something only if you allow it in Settings and connect it yourself. Tasklumen
  answers the program of the assistant on this PC and opens no network connection. What that program does with the
  answer is up to it: most assistants send what they read to their maker. Turn the switch off, and the next
  question gets no answer.
- **History** is a file in your user folder, or next to the program in the portable version. It is kept for
  30 days unless you choose otherwise, and you can turn it off or delete it. When you remove Tasklumen, it
  asks whether the history and your settings should go too; the folder `update`, see below, goes with them.
  If the settings cannot be read, nothing is recorded. A damaged settings file is kept as
  `settings.bad-` with a number, next to the new one, and nothing is recorded until the window has told you
  again that a history is kept.
- **Find** keeps nothing of what you look for. If the path leads to another computer, the app asks you
  first, each time. Only after your yes does Windows open the path there, and it signs in to that
  computer with your name, as Explorer does.
- **Update check:** once a day, and only after you said yes in setup or in Settings, the app asks GitHub for
  the newest version. GitHub sees your IP address, as with any download. The app keeps the date of the last
  answer in its settings, and what that answer said in a folder `update` next to them. You can turn the check
  off. Only when you press Install does the app download the new version from GitHub, into the same folder;
  setup checks it again before it installs it, or in a copy for one user or a portable copy the app itself. The app
  deletes it once it is not newer than the version you have.
- **Crash reports** are sent only after you agree, each time or always. They contain the version, the
  version of Windows and the place in the code, and no names of processes, files or users.

If a release ever needs something else, this file changes first and the changelog says so.
