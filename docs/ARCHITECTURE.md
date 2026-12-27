# Architecture

How the parts of Tasklumen fit together, and the rules they share. What is marked *planned* does not exist
yet.

## Parts

```
 apps/tasklumen ──► crates/ui ──► crates/core ◄── crates/probe
      window          views          types          reads Windows
        │                              ▲
        ├──► crates/history ───────────┤  30 days, one local file
        └──► crates/ipc ───────────────┘  one app per user, optional service
```

Today the window uses every crate in the picture. The command line, `apps/cli`, uses `crates/core`,
`crates/probe` and `crates/ipc`, and the same texts as the window.

| Part | Task | May not contain |
|---|---|---|
| `crates/core` | types; the rules that find the cause; a simulated PC | I/O, clocks, Windows |
| `crates/ui` | views; themes (*planned*) | Windows calls |
| `crates/probe` | reads processes, processor, memory, disks, network, graphics | views, network access |
| `crates/history` | local history | network access |
| `crates/i18n` | texts and numbers; more languages, right-to-left text (*planned*) | I/O |
| `crates/ipc` | messages between the app, the service and the helpers; the one app of a user | views |
| `crates/update` | signed updates: the check, the order of releases, the package; what a crash report holds, and sending it | views |
| `apps/tasklumen` | the app: the window, the icon in the tray and the widget | |
| `apps/cli` | the `tl` command | actions |
| `apps/service`, `apps/launcher`, `apps/elevate` | the parts with administrator rights, installed only on request | |
| `apps/setup` | installs, updates and removes | |
| `apps/web-demo` | the views with an invented PC, in a browser | Windows calls, network access |
| `worker` | the server that counts crash reports: a Cloudflare Worker, not a part of the app | the address of a sender, logs |

`core` has no I/O so that the rules can be tested with recorded data, and so that the app, the command
line and the browser demo cannot disagree.

## Shared rules

**Missing is never zero.** Every measured value is a `Sig<T>`: a value, or the reason why there is none.
It has no default. The screen shows a dash and the reason. A rule that needs a missing value does not
fire.

**A process is a `ProcId`:** the PID and the time of creation. Windows reuses PIDs, so a number from a
second ago may belong to another process now. Every action compares both right before it acts.

**One meaning of processor percent:** busy time divided by the time of all logical processors. The shares
of the processes then add up to the total.

**A driver that hangs stops only itself.** Every call that can take long has a name. If it does not come
back, another thread goes on with the rest and leaves out that one disk or card.

**The user decides.** Tasklumen never ends or changes anything on its own.
[PRIVACY.md](../PRIVACY.md) lists everything it sends.

**Whoever asks for a task manager gets one.** If the window is not there after 5 s, or cannot open at all,
Windows Task Manager opens instead. A start that still hangs after 30 s ends itself, so that the next one
begins from scratch.

**A crash leaves one small file.** It is written while the program ends. If there was no panic, our own code
takes no memory from the heap for it; Windows may, when it opens the file, and then a damaged heap can cost the
record. It holds only typed fields: no text of a panic, no path of the PC and no name fits into them. The next
start reads it once real data is on the screen, and then the setting decides. The app and the server check a
report with the same examples, `worker/test/reports.json`.

**A crash ends the app.** Windows can ask first what to do about a crash, as seen on a PC where a debugger is
installed for this, and the app stays until somebody answers. It would still be the one app of the user, and no
new one would open. So once the start is settled a thread waits for a crash, also without a server for reports,
and ends the app 15 s after one. If a debugger has the app by then, it ends once the debugger lets it go.

**One app per user.** A second start hands its request to the running app over a pipe and ends: the
window comes to the front with the page that was asked for. If the running app does not answer in 2 s,
the user gets Windows Task Manager, and nothing ends the app that hangs.

**One answer everywhere.** `tl why` asks the running app over that pipe, so it says what the window says.
Without an app it measures by itself, with the same rules. Only an app of the same version is asked,
because what the rules say gets new parts with every version.

**An AI assistant gets the answers of the command line.** `tl mcp` is a server of the Model Context Protocol
over its input and output, started by the program of the assistant. It has no calls of its own into Windows:
each tool is `tl why`, `tl ps` or `tl history` with `--json`. It reads the switches of the user from the
settings file before each answer, never writes, never asks for administrator rights, and takes no paths.

**The icon in the tray has a thread of its own,** with a hidden window, so that its menu works also while
the thread of the window hangs. It reads nothing itself: every 2 s it looks at the newest snapshot. When
the window closes and the user wants Tasklumen to stay, the window is gone with all its pages, and the
probe reads at the slower pace for nobody watching; the next one is made from scratch, and is watched
like a start: if it does not come, Windows Task Manager opens. A program with neither a window nor an
icon ends after a minute.

**The quick view at the icon is a window of its own,** on the thread of the windows, and shares the rules
and the words of the page Now. The thread of the icon finds its place in pixels of the screen and sends it
along with the click. The window opens hidden, gets its size from what it has to say, and only then comes
to the screen. It is gone as soon as it loses the focus, and the probe goes back to the slower pace.

**The widget follows the settings.** Settings and its own menu only write the choice and wake the thread
of the windows, which opens, changes or closes it. It is there only together with the icon, because it
goes with the program. Its place is a corner of a screen and how far it is from there, so it grows away
from the edge and stays whole on a screen that got smaller. Windows moves it while the user drags it. The
thread of the icon hides it while another program fills its screen or the PC is locked; then the probe
reads nothing for it. It is drawn again only when something on it looks different.

**A slow window keeps a picture.** The setting "update speed" changes only what the window asks for; the
rules, the history and the icon go on as always. At Low and Paused the window draws one snapshot that it
keeps, and takes the next when it is time, when the user asks with F5 or does something such as ending a
task, or when a page that opens needs a value that the picture lacks. While it is paused, the probe reads
as at Low, so that such a page does not begin from nothing.

**A view has a start and an end, not a left and a right.** In a language that reads from right to left
the whole window is a mirror: the pages stand at the right, a row begins at the right, a menu opens to
the left. So the views in `crates/ui` write `ps`, `inset_s` and the other sides of `direction::Sides`,
and take their rows from `direction::h_flex`. Left and right stay only where they mean the same in every
language: time in a chart runs to the right, the cores count from the left, and numbers in a column stand
at its right so that the decimal points stand under each other.

**Marks of direction are for the screen.** Unicode isolates have no effect in the text engine, so in a
language from right to left `crates/i18n` begins every paragraph with U+200F and puts U+200E around every
value, such as a name in Latin letters or a number with its unit. Whatever leaves the window, the clipboard
and a saved copy, goes through `tasklumen_i18n::unmarked`. The command line, its JSON and MCP speak English,
which has no marks, and the history keeps a rule with its values, never a text.

**One choice of the language.** `tasklumen_core::language` takes the first display language of Windows that
Tasklumen has, for the window and for the programs around it. Setup and the launcher have their few texts
compiled in, one plain table for each language, and not the files and the parser of `crates/i18n`: what
runs with administrator rights stays small, and the launcher has to speak also when everything else fails.
The compiler asks for every text in every language, and the tests compare the words in braces. A copy for
one user removes itself with the texts of the window. The dialogs of Windows, unlike the text engine, know
embeddings, so in Hebrew a path stands there between U+202A and U+202C. They order each line by itself,
so the path also gets a line of its own. The service and `tasklumen-elevate` show nothing: they answer
with codes, and the window has the words.

**A name that somebody else chose is made fit to show.** A program, a service, a device or a user can be
called anything: with characters that nobody sees, that turn the text around them or that begin a new line.
Whatever shows, copies or answers with such a name takes it from `Texts::name` or `Texts::title`, which use
`tasklumen_core::shown`: one line, nothing hidden, and at most 64 characters. What a program reads, the JSON of
`tl` and a saved copy, has names that are not cut (`Texts::with_whole_names`), and so has a file on the page
Find. A filter looks into the whole name if the shown one does not have the letters. Calls to Windows, keys,
groups and the history use the name as it is.

**One writer of the history:** the one app of the user. It opens the file only after the first frame with
real data, on a thread of its own, and writes every minute while the window is open, every 5 minutes
without it, and before the PC sleeps or the app ends. Measurements, demos and tests write nothing.

## Start

The goal is real data on the screen within 0.5 s, also when the PC is busy.

1. The app starts without a graphics session, so that a failure to create one is an error it can handle.
2. The first frame is drawn by WARP, the software rasterizer of Windows. On the test PC it is ready in
   about 5 ms, while its two graphics drivers need 57 and 300 ms to load.
3. After the first frame a thread loads the driver. The window then moves to the graphics card, which
   takes about 10 ms and cannot be seen.
4. If the driver fails later, the window goes back to software after about 0.6 s (measured with a
   simulated failure) and tries the driver again after 2 s, 15 s and 2 min. Not covered is a driver that
   crashes: part of it runs inside the app and takes it along.

On one test PC (20 logical processors, NVIDIA card) the window, still without data, shows its first frame
after 0.15 s while the PC is 45% to 75% busy, and after 0.28 s (slowest 0.54 s) while every processor is in
use; each figure is the median of ten starts. In a direct comparison at about 65% load it took 0.12 to
0.13 s, against 0.48 to 0.68 s with the driver first: three rounds of six starts each, in turn. Loading the
driver at the same time as the first frame was tested in a prototype: it delayed that frame to a median of
256 ms, because Windows lets only one thread load libraries at a time.

Two patched crates make this possible: [vendor/README.md](../vendor/README.md).

## Administrator rights

The window runs without them, also when somebody starts the app as administrator: it then starts itself again
with the same arguments and the rights of the user who is signed in, and ends when the new one has taken
over. That user can be another one than the administrator whose name was given. The rights come from the
program that shows the desktop, or else from `sihost.exe` or `taskhostw.exe` of Windows in the same session.
The window keeps administrator rights only

- if none of these has fewer: UAC is off, or it is the built-in administrator,
- if none of them can be used, or the new one has not taken over within 5 seconds, because whoever asks for a
  task manager gets one. The new one is ended first, so there are never two windows,
- in a portable copy if that user cannot write to its folder, or cannot change the settings and the history
  that are there. If Windows does not let us find out, as with the account of another administrator, the new
  one runs with the rights of the user,
- and in the two measurements `--startup-bench` and `--page-bench`, which print to their terminal and end.

The reason goes to the error output: `tasklumen.exe 2> why.txt` in a terminal of an administrator.

Some data and actions need these rights, so they live in separate programs:

- They sit in `Program Files`, where normal programs cannot replace them.
- The service accepts a fixed list of requests, each with a checked format. It writes no files.
- An action on a service, an app that starts for every user, or a process of another user or of Windows,
  needs one approval by Windows (UAC) for each run of the app. Only the copy that setup installed can get one; a portable copy says so.
- These programs are built to stop at the first unexpected state (`panic = "abort"`). The app itself is
  built with unwinding, so that one failing reader does not close the window.

**The connection to the service has a thread of its own,** `service-client`. It starts with the first thing
a page asks of the service, never before the first frame, because connecting can start the service and
take seconds, and the question of Windows blocks while it is open. Every action is first a plan that the
service checks, and the window shows it before a second click carries it out, unless one service only
starts or one app is switched: both can be turned back. From the request for an approval until it ends, the connection stays open, also while Tasklumen is
only in the tray. A shield in the title bar, and a line and an entry in the menu of the icon, show it and
give it up.

**Ctrl+Shift+Esc opens Tasklumen** only after setup has set one registry value of Windows, which names the
launcher, and two scheduled tasks that remove it again if the launcher cannot run. Only setup writes it.
The switch in Settings first looks for what setup would refuse and a normal user can see, so that nobody
approves for nothing, then starts setup, which asks Windows for an administrator. While the value is ours,
every way of this app to Windows Task Manager goes through the launcher, which knows the way past it.
