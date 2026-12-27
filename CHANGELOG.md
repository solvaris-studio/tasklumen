# Changelog

All notable changes are listed here. The format follows
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and versions follow
[Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [1.0.0] - 2026-12-26

This version is no longer a beta. If you have one, start the new setup: it puts this version in its place, also
while Tasklumen is open or in the tray, and your settings and the history stay. For a portable copy, download the
new ZIP. The betas do not look for new versions, so this has to be done by hand once. From then on Tasklumen asks
GitHub once a day, if you say yes to it: setup asks at a first install, and everybody else finds the switch in
Settings, under Updates. The programs have no code signature yet. The
[roadmap](https://github.com/solvaris-studio/tasklumen/blob/main/ROADMAP.md) says what comes next.

Measured on one PC with Windows 11 x64 that was in normal use, with a release build of this version, as a portable
copy. Real data is on the screen 0.24 s after the start (median of 10 warm starts, 0.22 to 0.30 s), and a page
changes in 8 ms (median of 54 changes, at most 56 ms). The open window, keeping its history, uses 0.10% of the
processor (5 minutes, with the PC at 47% load), and the icon in the tray alone 0.03% (2 minutes, at 48% load). An
earlier build of this version, measured while the PC had less to do, needed 0.22 s, 4.8 ms, 0.07% at 22% load and
0.01% at 10% load. Memory was 105 MB after the first minute and 111 MB after 106 minutes, 112 MB at most. It rises
while the first hour of history fills: from minute 71 to the end it went from 110.2 to 110.5 MB (means of 10 and 6
minutes). The window was minimized from minute 14 to 62. What happens over days is not measured.

### Added

- When the display language of Windows is German, Tasklumen speaks German and writes numbers as German does:
  4,1 GB and 25 %. The German was written with the help of AI, so corrections in an issue are welcome.
- Settings has a group for crash reports: never, ask each time, or always, and "never" until you change it. A
  report holds the version, the version of Windows and the place in the code, no names, and the question shows
  it as it would be sent. This version does not have an address for reports yet, so it writes, asks and sends
  nothing about a crash, and Settings says so.
- Tasklumen also speaks Spanish, French, Portuguese (of Brazil) and Russian, as Windows does, each with its
  own numbers: a decimal comma, and in French and Russian a space before "%". These were also written with
  the help of AI, and corrections are welcome.
- Tasklumen also speaks Simplified Chinese and Japanese, in the faces Windows uses for them,
  Microsoft YaHei UI and Yu Gothic UI. A Windows set to Chinese in traditional letters gets the next
  language of its list instead. These were also written with the help of AI.
- Setup, the questions when Tasklumen is removed, and the message for the case that no task manager opens
  speak all nine languages too, and choose among them as the window does. In Hebrew they read from right
  to left, and a path keeps its order also if a folder in it has a Hebrew name. The names of programs that
  setup asks you to close are shown on one line, without hidden characters. The new texts were written with
  the help of AI, and corrections are welcome.
- Tasklumen can update itself. Setup asks at a first install whether it may look once a day for a new version,
  with a box that is empty until you tick it, and Settings has the same switch. A silent install answers
  nothing, and then Tasklumen does not look. Every copy takes only releases that are signed with our key, and
  installs one only when you press Install. While GitHub has no signed release, Settings says so.
- If an update that Settings started does not work, the window of setup says why.
- A screen reader such as Narrator finds the list of pages as tabs, the sentence on Now as a heading and the
  five readings under it as meters. It says a new finding once by itself, with its reason, but not the
  numbers that change every second, and nothing while another window is in front.
- A screen reader finds Settings with its groups, switches and choices and why something is off, Look back
  with its findings as a list and its picture in words, the search for who uses a file or port as a table,
  the command palette, the menu of a row, the note at the first start, the small window at the tray and the
  widget. It says once what came of a click, how a search ended, and which entry of the palette is chosen. On
  these pages it can also press what is scrolled out of view, but nothing that lies under an open question.
- On Settings and Look back each choice is one stop of the Tab key, and the arrows choose in it. On "Keep for"
  and the crash reports each entry is a stop of its own and waits for Enter, because a shorter time deletes and
  "Always" sends. The list of apps on Settings, the findings of Look back and every link and word in the small
  window at the tray work without a mouse too.
- In a contrast theme of Windows the window takes its colours from Windows: grounds, text, lines, links,
  disabled text, and a frame in the colour of highlight around the open page.
- In a contrast theme of Windows a state is a shape and not only a colour. The selected row, the chosen
  range, and a button or an entry of a menu under the pointer are filled with highlight and take its text.
  Only the line of a text field under the pointer changes nothing but its colour. Quiet columns and bars are
  outlines, free memory is only a line at its height, and the column that the sentence names is solid. A
  switch that cannot be used is a gray outline, and there are no shadows and no grid lines.
- In every theme the search field, the scroll bars and the hints now have the colours of the window, and the
  hints have the corners of its buttons. A text field in use has a line of 2 pixels, and the logo has its
  light only while something slows the PC down.
- A screen reader says a question as an alert, with its reason, and the name of every button in it. On
  Now it finds the picture as a figure whose columns say the app and the amount, and which of them the
  sentence names, and the main button and the link under the reason by their words.
- A screen reader finds the tables of App history, Startup apps, Users, Details and Services as grids, as
  it does that of Processes, and hears the values with their units in words, "412 megabytes". A dash says
  what cannot be read and why. On all of them but App history, the arrow keys tell it the selected row
  with its values, and new numbers change the words of that row at most every 5 seconds. The switches on
  Startup apps say whether they are on and what they need, the buttons on Services and Users name the
  service or the person, and the search field says how many it found when the typing rests.
- A screen reader finds the table of Processes as a tree grid: the heads, with the sorted one said in
  words, and rows that say their level, their place among the rows beside them, whether they are open
  or selected, and that the sentence names their app. In the picture on Now the bundle is "All others
  together" and free memory "Free".
- A screen reader finds the page Performance: the devices as a list that says each reading and which one
  is open, every chart as one item, such as "Processor in the last minute. Now 62%, lowest 60%, highest
  100%. The mark is at 85%.", the cores, the map of the memory, the busiest apps, and the facts. A device
  or a fact without a value says why, as "Temperature cannot be read, not available on this PC". The
  picture on Now has a name, "Memory by app", or says a minute in the same words as a chart.
- A screen reader hears where the words of the sentence lead, as "memory, show in Performance", finds
  the list of pages in the landmark of the navigation, and hears the memory under the sentence as
  "Memory, 97%, 15.5 GB of 16.0 GB".

### Fixed

- Setup for everybody works on a PC where it could not stop the service that it had just tried, because Windows
  refused ("open a process: error 5"). All betas have this fault. If one of them stopped there, start this setup:
  it removes what that one left and installs this version.
- "Last hour", "Last day", "Stop recording" for an app and a shorter "Keep for" now also delete a damaged
  history file that was set aside. If another program has it open, Tasklumen tries again, also after its next
  start. Before, only "Delete all" and turning off the history did, or the file went by itself after 7 days.
- What is older than "Keep for" is now also deleted at the start. Before, Tasklumen had to run for about two minutes
  first, so whoever only looked for a moment kept more than they had chosen. After more than a day without a run,
  Tasklumen first makes sure that the clock of the PC is right, and then some of it can stay for another day or until
  a later start.
- If Windows is so busy at the sign-in that the first reading takes longer than ten seconds, the history is still
  kept. Before, that run recorded nothing, although Settings showed the history as on.
- A drive without any free space no longer makes the weekly check set a good history aside and begin an empty one.
- "Last hour" and "Last day" now say before the deletion that App history loses every day that this time touches.
- When the sentence on Now is about the memory, the map of the memory frames the app that it names.
- On the page Performance the light is on the device that Now is about, also when another one that a rule
  reports stands above it in the list.
- The last hour of the history, which is kept second by second, needs less memory. Each second held the room
  for every app on the PC and not only for the rows that are kept: 10.6 KB, and now 0.3 KB. That is about 36 MB
  less after an hour. Measured on one PC for five minutes before and after the change; the hour is calculated.
- In the sentence on Now, a number no longer stands at the end of a line with its unit on the next one,
  as "16.0" and "GB".
- While the PC is very busy, the picture on Now and the column Processor of Processes no longer go empty for a
  moment when two readings come close together, and the sentence no longer says for that reason that it
  cannot see which app is using the most.
- When the app that the sentence on Now names has closed, the sentence says at once that this was a moment ago.
  For some seconds it said that all the other apps share the work. The button under it also stays when the
  app was asked to close from there.
- On Processes, the line "Asked. … may be waiting for your answer." says that the app has closed once it has.
- In a chart on Now, the line for a processor that is held back says "Normal speed", and the one for lost network
  packets "Unreliable from here". Both said "Very busy from here".
- When the processor, the memory or the disk cannot be read, the line under the sentence names it, on Now, in
  the quick view, for a screen reader and in `tl why`. It said "Missing: {$names}."
- "Graphics" under the sentence shows the graphics card alone. It also counted a processor for AI (NPU), and
  showed a dash when only that one could not be read.
- An app that copies on another disk is no longer named as the one that keeps the disk of Windows busy. The name
  stays with a copy from one of the two to the other, also if it writes much more there than it reads here, as
  when it unpacks.
- When you end an app that is not responding, the sentence ends at once. For about five seconds it said "1 app is
  not responding", without a name.
- That several apps "share most of the work" no longer changes to and fro with "Right now we can't see which app is using
  the most" while the apps together make about 80% of the load.
- The note that an app uses the full graphics card, which is normal for games and video work, stays while you look
  at Tasklumen. After ten minutes there it goes away, and you are not asked to close the app.
- After a reading that came late, the next one no longer follows within milliseconds. A disk could look fully busy
  over so short a time.
- With the service connected, Tasklumen no longer keeps the traffic of short processes that have ended, so its
  memory does not grow with them.
- In Hebrew every column in the picture on Now stands over its own words. Before, it stood over those of its
  neighbour and seemed to belong to another app. On Performance the number of a core stands under its columns.
- The figures under the memory map stand in one column when the window is narrow, so they no longer cover each other.
- In Hebrew the words that the sentence marks have their lines under them, also a name in Latin letters
  or a number among them. The same goes for a Hebrew name in the list of Processes or in Ctrl+K whose letters
  match what you typed. The frame that shows where the keyboard is stands around the same letters.
- On Users and Details, the total of a column that cannot be read is a dash. It was 0.
- On Details, the number in the search field counts the rows that this page found. It counted those of
  Processes.
- The name of an app, a process, a service, a device or a user is always shown on one line, without
  characters that cannot be seen or that turn the direction of the text around them: in the window, in what
  you copy, and in the answers of `tl`. Of a name with more than 64 characters the middle is left out, and
  the filters and Ctrl+K still find what stands there. The JSON of `tl` and the copy that Settings saves have
  the whole name. Names in Hebrew, Arabic, Persian and the scripts of India keep the joiners between their
  letters. If a name has nothing to see, Tasklumen says so.
- The question before a single process is ended shows its PID, because two programs can have the same name.
- On Startup apps, two entries that start the same command have a switch of their own each. Before, a click
  on one could show the other as switched too.
- In the table that Settings saves, a name that looks like a formula stays a text also in a spreadsheet that
  splits at semicolons. Several findings in one row now stand with " / " between them.
- Find answers quickly for a port with thousands of connections. It shows the first 500, and at least one
  of every program, and says how many more there are.
- A program that gives its windows the name of another app for the taskbar is no longer counted as a part of
  that app. Its folder has to fit too, as with a launcher, an updater or a second version of the same app.
- A program is an app in the list also if its window is called like the ones that Windows shows around a Store
  app or in place of a window that hangs. If it is called like the taskbar, it can be the app in front.
- Started with "Run as administrator", Tasklumen starts itself again with the rights of the user who is signed
  in, so neither the window nor the icon in the tray keeps administrator rights. Before, a portable copy and one
  for a single user kept them until they ended. If there are no lower rights, as with UAC off, or the second
  start fails, the window opens as before. So does a portable copy if only an administrator can write to its
  folder or change the settings and history there. With the rights of the user, a portable copy cannot end
  programs of other users, or programs that run as administrator.
- Opened with Ctrl+Shift+Esc or from the Start menu, Tasklumen has high priority only until its window is there.
  Before, it kept it until it ended. A high priority that you chose yourself stays.
- `tl why` no longer says that Tasklumen is not running when another version runs or it does not answer.
- A settings file that another program has open at the start is read a moment later. If it still cannot be read,
  Tasklumen leaves it alone, records nothing and says so in Settings. Until now the defaults took its place, and
  with them a history that was turned off came back.
- A damaged settings file is kept under another name when a new one takes its place. Tasklumen says that it uses
  the defaults again and that the list of apps that are not recorded is empty, and records nothing before that.
  The update check stays off until you turn it on again, and crash reports are "Never" again. A new settings file
  is on the disk before it replaces the old one.
- While the history is off, nothing is recorded, also not in memory. Until now, turning it on again wrote what
  had happened meanwhile into the file. A finding that says how much an app has grown is not recorded either if
  it reaches back to a time when the history was off or paused, or that was deleted. Now still shows it.
- A change in Settings that could not be saved, because another program had the file open, is tried again when
  Tasklumen ends. Before, a history that was turned off could be on again at the next start.
- While the settings cannot be read, Look back says so, and no longer that it needs the history.
- Removing Tasklumen with your settings and the history also removes a damaged settings file that was kept, and
  what the update check stored.
- The icon in the tray also comes back when Explorer starts again while the menu of the icon is open.
- A download can be checked without an account on GitHub: each release has the statement of where its files
  come from as a file, `tasklumen-attestation.json`. [Install, check and
  remove](https://github.com/solvaris-studio/tasklumen/blob/main/docs/INSTALL.md) says how, and what to do if
  Windows or an antivirus program objects. The README and each release now say before the download that
  Tasklumen will probably not start if Smart App Control is on, and that nobody has tested it on Windows 10
  yet. `tl` without a command lists its commands and ends with 0.
- If Tasklumen crashes after its start and Windows asks what to do, for example whether to open a debugger, it
  ends after 15 seconds. Before, no new Tasklumen opened until somebody had answered. If you do open a
  debugger in that time, Tasklumen stays until the debugger lets it go.
- A question that was left open on a page, such as the one before a task is ended, is taken back when you open
  another page or when a question for an administrator comes over it. Before, the next Enter could answer it
  although nobody saw it, and ask that app to close.
- "End task and everything it started" says how many processes end and that unsaved work in them is lost, and
  its main button is "Cancel". Tasklumen itself is never among them, and no longer makes it look as if the end
  had failed.
- If the finding on Now or the list of Ctrl+K changes while you press, the press does not go to another app than
  the one you pressed.
- After a right click on a row of Processes, the arrow keys move in its menu. They moved the row under it, and
  the menu then acted on another app.
- On Details, "End task", Delete and Ctrl+C do nothing for a selected process that the search field hides.

## [0.1.0-beta.8] - 2026-12-21

The eighth beta. If you have an earlier one, start the new setup: it puts this version in its place, also while
Tasklumen is open or in the tray. If you remove beta 3 or an older one instead, close the Tasklumen window that
opens, because removing it waits for that. New: when the display language of Windows is Hebrew, Tasklumen speaks
Hebrew, and its windows read from right to left. The Hebrew was written with the help of AI, so corrections in an
issue are welcome. Settings has a new group, Updates: a check once a day after a yes, and Install for a newer
version. This beta does not have the keys to check a new version with yet, so it asks nothing and says so; until a
version has them, the setup of the next one installs it, as before. Other languages, the screen reader and high
contrast come in later versions; the [roadmap](https://github.com/solvaris-studio/tasklumen/blob/main/ROADMAP.md)
has the order.

Measured on one PC with Windows 11 x64 in Hebrew, so Tasklumen spoke Hebrew, and a release build of this version, as a
portable copy. Other programs used 15% to 29% of the processor. Real data is on the screen 249 ms after the start
(median of 10 warm starts), and a page changes in 5 ms (median of 54 changes, at most 40 ms). The open window,
keeping its history, uses 0.11% of the processor (5 minutes), and the icon in the tray alone 0.03% to 0.04%
(2 minutes, and three turns of 30 seconds beside beta 7, which used 0.03% to 0.06%). The release gate asks for
8 hours of memory without growth; that run comes before 1.0.

### Added

- Settings has a group Updates: a switch for the check once a day, a button that checks at once, and the page of
  the releases. A version asks only after a yes, and only once it has the keys to check a new version with.
- In the copy that setup installs for all users, Install in Settings downloads a newer version and lets setup put it
  in place, after the approval of Windows.
- In a copy for one user and in a portable copy, Install in Settings downloads a newer version and puts it in
  place of the old files, without an administrator. The new version starts and has to show real data within
  30 seconds; otherwise its files go again, and the old version comes back with its window and says so.
- When the display language of Windows is Hebrew, Tasklumen speaks Hebrew and its windows read from right to
  left. The Hebrew was written with the help of AI, so corrections in an issue are welcome.

### Fixed

- A copy for one user and a portable copy tidy up at their start after setup has changed their files: what is left
  of the version before goes, and after a change that was interrupted the old files come back. A copy for one user
  also corrects the version that Settings > Apps shows, if setup could not.

## [0.1.0-beta.7] - 2026-12-21

The seventh beta. If you have an earlier one, start the new setup: it puts this version in its place, also while
Tasklumen is open or in the tray. If you remove beta 3 or an older one instead, close the Tasklumen window that
opens, because removing it waits for that. New, in the copy that setup installs for all users, are actions that
need an administrator: Start, Stop and Restart on Services, and the switches of apps that start for every user,
through the optional Tasklumen service and after one approval of Windows until Tasklumen quits. There, Settings
can also let Ctrl+Shift+Esc open Tasklumen in place of Windows Task Manager. And setup can install Tasklumen only
for you, without an administrator. Other languages and updates that install themselves come in later versions;
the [roadmap](https://github.com/solvaris-studio/tasklumen/blob/main/ROADMAP.md) has the order.

Measured on one PC with Windows 11 x64 and a release build of this version, as a portable copy. Other programs
used 13% to 27% of the processor. Real data is on the screen 250 ms after the start (median of 10 warm starts),
and a page changes in 3 ms (median of 54 changes, at most 47 ms). The open window, keeping its history, uses
0.10% of the processor (5 minutes), and the icon in the tray alone 0.02% to 0.03% (2 minutes, and three turns of
30 seconds beside beta 6, which used 0.02% to 0.04%). The release gate asks for 8 hours of memory without growth;
that run comes before 1.0.

### Added

- On Services, Start, Stop and Restart work in the copy that setup installed, through the Tasklumen
  service. The first click says why Windows asks for an administrator and what that allows; Windows then
  asks once until Tasklumen quits. Stop and Restart first name the services that stop with it, and
  nothing changes before a second click. While the approval lasts, a shield in the title bar and a line
  and an entry in the menu of the icon in the tray give it up. A portable copy says why it cannot.
- On Startup apps, the switches of apps that start for every user work too, through the same service and
  the same approval. Like the apps of the user, they switch at once and can be turned back.
- Setup can install Tasklumen only for you, without an administrator. That copy removes itself in
  Settings > Apps: it asks whether your settings and the history go too, lets its open window save and
  end first, and changes nothing while another program uses one of its files.
- Settings has a group Task Manager. In the copy that setup installed, its switch lets Ctrl+Shift+Esc and
  the taskbar open Tasklumen in place of Windows Task Manager. It asks first: Ctrl+Alt+Esc changes nothing
  in Windows, some security programs remove the change, and Settings > Apps takes it back without
  Tasklumen. Then Windows asks for an administrator. Its other row opens Windows Task Manager itself.

## [0.1.0-beta.6] - 2026-12-20

The sixth beta. If you have an earlier one, start the new setup: it puts this version in its place, also while
Tasklumen is open or in the tray. If you remove beta 3 or an older one instead, close the Tasklumen window
that opens, because removing it waits for that. New are recordings for a report that Tasklumen said the wrong
thing, with `tl record` or in the window, and `tl why --from` to play one back; `tl ps --tree`; hints on the
tubes of the widget; and `tl mcp`, which lets an AI assistant on this PC read what slows it down, off until
you allow it. Other languages and updates that install themselves come in later versions; the
[roadmap](https://github.com/solvaris-studio/tasklumen/blob/main/ROADMAP.md) has the order.

Measured on one PC with Windows 11 x64 and a release build of this version before its last change, the hints
of the widget, which do nothing until the pointer rests on a tube. Other programs used a fifth to a half of
the processor. Real data is on the screen 254 ms after the start (median of 10 warm starts), and a page
changes in 6 ms (median of 72 changes, at most 39 ms). The open window, keeping its history, uses 0.14% of the
processor (5 minutes, while other programs used about two fifths), and the icon in the tray alone 0.03% to
0.05% (2 minutes, and three turns of 30 seconds beside beta 5, which used the same). The release gate asks for
8 hours of memory without growth; that run comes before 1.0.

### Added

- `tl ps --tree` shows each process below the one that started it, and the branch that uses the most first.
  With `--json` each process now has the PID of its `parent`.
- `tl record` writes down what is measured for two minutes, for a report that Tasklumen said the wrong thing.
  Your apps are called App-A, App-B and so on in it, and titles, paths, users and addresses are left out.
- `tl why --from` plays such a recording: what the rules of this version say about it, and when.
- "Record one minute on this PC" does the same in the window. Now offers it when no reason is clear, the
  command palette always. The recording stays in the memory of the window until you save it.
- `tl mcp` answers an AI assistant on this PC, over the Model Context Protocol: what slows the PC down, what
  the apps use, and what was recorded before. It only reads. It is off until you allow it in Settings, with a
  switch of its own for the history. [PRIVACY.md](PRIVACY.md) says what an assistant gets.
- In the small and the medium widget, a tube says what it is and its value when the pointer rests on it.

### Fixed

- Setup could stop with an error if an update had been interrupted and files of both versions were missing, for
  example because an antivirus had removed them. Only a second start repaired it; now the first one does.
- `tl history` of a portable copy without a history showed the history of an installed Tasklumen.
- Started by a program that hands over only a few environment variables, Tasklumen and `tl` left a folder named
  `%ProgramData%` where they ran. Windows Update made it, when it was asked whether a restart is due.

## [0.1.0-beta.5] - 2026-12-20

The fifth beta. If you have an earlier one, start the new setup: it puts this version in its place, also while
Tasklumen is open or in the tray. If you remove beta 3 or an older one instead, close the Tasklumen window that
opens, because removing it waits for that. New are the floating widget, the update speed of the window with F5
to measure at once, and `tl doctor`. Other languages and updates that install themselves come in later
versions; the [roadmap](https://github.com/solvaris-studio/tasklumen/blob/main/ROADMAP.md) has the order.

Measured on one PC with Windows 11 x64 and the release build, while other programs used a fifth to a half of
the processor: real data is on the screen 254 ms after the start (median of 10 warm starts), and a page
changes in 6 ms (median of 72 changes, at most 36 ms). The open window, keeping its history, uses 0.09% of
the processor (5 minutes), and the icon in the tray alone 0.04% (2 minutes). The widget adds 0.03% to 0.05% of
the processor and about 60 MB of memory (1 minute, in a test build). The release gate asks for 8 hours of
memory without growth; that run comes before 1.0.

### Added

- A widget, if you turn it on in Settings: a small window that stays on top of the others. Small has five
  tubes and a few words, Medium the whole sentence, Large also the five readings. Drag it where you want
  it; it keeps its place on each screen. A click opens Tasklumen, and the right button has its menu. It is
  there while the icon is in the tray, never takes the focus, and makes room for a program that fills the
  screen.
- Settings has the update speed of the window: High (twice a second), Normal (every second), Low (every 4
  seconds) and Paused. While the numbers stand still, the title bar of every page says since when, with
  "Go on" beside it. The sentence, the history and the icon in the tray go on as before. "Paused" ends with
  the window; the other speeds are kept.
- F5 measures at once, also while the numbers stand still. Ctrl+K can measure, pause and go on too.
- `tl doctor` says in a terminal what Tasklumen can read on this PC, and what not and why. It names no app, no
  file and no user, so the answer can go into a report about a problem.

### Fixed

- The quick view at the icon read from right to left on a Windows in Hebrew or Arabic, although its texts
  are in English, as long as the main window had not been open.

## [0.1.0-beta.4] - 2026-12-20

The fourth beta. If you have an earlier one, start the new setup: it puts this version in its place. If you
remove an earlier one instead, close the Tasklumen window that opens, because removing it waits for that. New
are the icon in the tray with its quick view, the start with Windows, the keyboard in the whole window, and
the command line with `tl why`, `tl history` and `tl ps`. Other languages and updates that install themselves
come in later versions; the
[roadmap](https://github.com/solvaris-studio/tasklumen/blob/main/ROADMAP.md) has the order.

Measured on one PC with Windows 11 x64 and the release build, while other programs used a fifth to a half of
the processor: real data is on the screen 248 ms after the start (median of 10 warm starts), and a page
changes in 5.5 ms (median of 108 changes, at most 45 ms). The open window, keeping its history, uses 0.13% of
the processor, and the icon in the tray alone 0.03% (5 minutes each). The release gate asks for 8 hours of
memory without growth; that run comes before 1.0.

### Added

- The switches on Startup apps work for what you added yourself: the entries of your own account and of
  your own Startup folder. A click, or the space bar on the selected row, switches one at once, and the
  next one turns it back. For the others a tooltip says where they are switched.
- An icon in the tray. It shows how busy the processor is, and lights up when Tasklumen is sure what
  slows the PC down; the sentence is its tooltip. The first time you close the window, Tasklumen asks
  whether it should stay there, and Settings changes it. A double click on the icon, or Ctrl+Alt+Esc on
  every screen, opens the window again. Its menu also opens Windows Task Manager and quits, even if the
  window hangs. While Tasklumen stays in the tray, the history goes on.
- A click on the icon opens a quick view: the sentence of Now with its button, the five readings, and on
  a calm PC the last thing that slowed it down in this hour. It closes when you click somewhere else.
- Settings can start Tasklumen with Windows. It is off until you turn it on, and brings only the icon.
- The first start says that a history is kept on this PC, and for how long, with a button that turns it
  off. If you had a version before this one, you see it once too.
- A click on how sure Tasklumen is, below the sentence on Now, shows what was measured: each reading with its
  limit and how long it lasted, and the apps that use the most.
- More on Now leads somewhere: a click on one of the five readings opens its device on Performance, a click on
  a column of the picture opens its app, and the words in the other findings lead to the same places as those
  in the sentence.
- Everything in the window works with the keyboard. Tab and Shift+Tab go through the page from top to bottom,
  Enter or the space bar presses what has the frame, and the arrows move in the list of pages, in the tables,
  in the list of devices and in the picture on Now. Page Up and Page Down scroll. The frame is there only
  while you use the keyboard.
- `tl why` says in a terminal what is slowing the PC down, in the words of the page Now. While Tasklumen is
  running, the answer comes at once; otherwise the command measures for 10 to 20 seconds. `--details` adds
  what was measured, and `--json` is for scripts.
- `tl history` shows in a terminal what slowed the PC down in the last hour, the last 24 hours, 7 days or 30
  days, and which apps used the most. `--metric` shows one reading over time, such as the processor, and
  `--json` is for scripts. See [the command line](https://github.com/solvaris-studio/tasklumen/blob/main/docs/COMMAND_LINE.md).
- `tl ps` lists in a terminal the apps that use the most now, or with `--processes` each process and its PID.

### Fixed

- While Windows installed an update or Windows Security scanned files, words like "processor" in the sentence
  had the line of a link, but a click did nothing. Now each of them opens its page.
- On Startup apps, Users and App history the rows moved closer together when the list was longer than the
  window. Now they keep their height and the list scrolls.
- Removing Tasklumen in Settings > Apps opened its window and waited until somebody closed it. Now it asks
  whether your settings and the history should be deleted too, and goes on. In the versions before this
  one, close the window that opens.

## [0.1.0-beta.3] - 2026-12-20

The third beta. If you have an earlier one, please change to this one: in both of them the main
button on Now did nothing, unless it opened the settings of Windows. New are the command palette and
Find, which says what keeps a file open or uses a port. The tray, other languages and updates that
install themselves come in later versions; the
[roadmap](https://github.com/solvaris-studio/tasklumen/blob/main/ROADMAP.md) has the order.

Measured on one PC with Windows 11 x64 and the release build, while other programs used a fifth to a
quarter of the processor: real data is on the screen 243 ms after the start (median of 10 warm
starts), a page changes in 5 ms (median of 108 changes, at most 44 ms), and the open window, keeping
its history, uses 0.09% of the processor (5 minutes). The release gate asks for 8 hours of memory
without growth; that run comes before 1.0.

### Added

- The command palette: Ctrl+K on every page finds an app, a page, a command of the history or a
  service by a part of its name. An app comes first with what can be done to it; "End …" opens the
  same question as the menu of its row, and the palette itself ends nothing.
- Find: which app keeps a file or a folder open, and which app uses a port. It opens from Processes,
  from the command palette with a path or a port number, or with a file dropped on Processes. For a
  path that leads to another computer it asks before anything goes there, each time.

### Changed

- Now uses the room of its window. The sentence is larger in a large window and smaller in a small one,
  and the picture reaches down to the readings.
- The list of pages has icons. In a window less than 1000 px wide it shows only the icons, with the names
  as tooltips, so the page keeps its room.

### Fixed

- The main button on Now did nothing, unless it opened the settings of Windows, and neither did the link
  under it. Now "Ask … to close" asks the app and says under the button what came of it, the others open
  their page sorted by what is busy, and "It still feels slow" is heard.
- The name of the app and the word for the resource in the sentence open their pages.
- "Record one minute on this PC" is not shown until it exists.
- In a small window the names of the apps disappeared on Processes, the button on Now could stand outside
  the window, and words on Performance were cut or lay on each other.
- When an update did not work, setup could stop on its way back to the old version, if a Tasklumen or `tl`
  ended at the same moment.

## [0.1.0-beta.2] - 2026-12-19

The second beta: a history of the last 30 days, kept only on this PC. App history and Look back
show it, and Settings turns it off, pauses it, leaves apps out, saves a copy or deletes it. The tray,
the command palette, other languages and updates that install themselves come in later versions; the
[roadmap](https://github.com/solvaris-studio/tasklumen/blob/main/ROADMAP.md) has the order.

Measured on one PC with Windows 11 x64 and the release build, while another program used about a
quarter of the processor: real data is on the screen 279 ms after the start (median of 10 warm
starts), a page changes in 5 ms (median of 108 changes, at most 40 ms), and the open window, keeping
its history, uses 0.11% of the processor (5 minutes). In four runs right after a long build, 5 of 72
changes of page took 52 to 127 ms. The release gate asks for 8 hours of memory without growth; that
run comes before 1.0.

### Added

- Tasklumen keeps a history of the last 30 days in `%LOCALAPPDATA%\Tasklumen\history.db`, or
  beside a portable copy. It writes once a minute while the window is open, and before the PC
  sleeps or Tasklumen ends.
- The page App history, after Performance: what each app used today, in 7 days or in 30 days,
  the largest first. Processor time with a ruler, what was read and written, and the network
  where the Tasklumen service measured it. The apps after the twentieth add up in one row, and
  the page says since when anything was recorded. "Clear history" asks first. Days begin at
  midnight UTC, as the history keeps them. `--page history` opens it.
- Look back, a page behind Now: how often something slowed the PC down in the last hour, 24 hours,
  7 days or 30 days, and how close each part of that time came to slow, as columns below and above a
  line. Times without data stay empty and say why: the PC was off or asleep, the history was paused,
  or Tasklumen was not running. The list names each finding with its app and length, newest first,
  and longer gaps as quiet rows. A finding shows what Tasklumen said then, when and how long, and a
  link to its app if it still runs. Left and Right go from one finding to the next. Esc, Alt+Left
  and the back button of the mouse return to Now. `--page look-back` opens it.
- On a calm PC, Now shows the last hour minute by minute, with its last finding as a link. A click
  on the picture opens Look back over the hour.
- Settings, at the bottom of the list of pages, with the group History: keep a history or not,
  keep it for 1, 7 or 30 days, and delete the last hour, the last day or all of it. Every deletion
  asks first, with "Cancel" as the main button, and turning the history off deletes its file. A
  change works at once and is kept in `settings.json` beside the history. Ctrl+Tab reaches
  Settings as the last page.
- Settings can pause the history for an hour or until tomorrow. Nothing is recorded meanwhile,
  Look back shows the gap as "The history was paused", and the row says until when, with "Go on".
  The pause lasts when Tasklumen starts again, and ends by itself.
- "Save a copy" in Settings writes the history to a file the user chooses, and nowhere else. It
  is a table (CSV) with a row for each minute of the last 7 days and each 5 minutes before, with
  what was found then. A name that ends in .json gets everything for a program: the readings, the
  findings with what Tasklumen said, the gaps and why, and what each app used on each day.
- "Apps that are not recorded" in Settings: an app chosen there, after a question, is kept only
  in the sum of all other apps, also for what it used before, and what Tasklumen found about it is
  deleted from the history. Its name stays only in the settings file. "Record again" takes it off
  the list; its past stays with the others.

### Changed

- There is one Tasklumen for each user. Starting it again brings the open window to the front,
  restores it if it was minimized, and opens the page that was asked for, instead of opening a
  second window.

### Fixed

- After an installation for all users, opening Tasklumen from the Start menu, or with
  Ctrl+Shift+Esc once it replaces Windows Task Manager, also opened Windows Task Manager 5 seconds
  later.
- On a PC whose graphics card counts its busy time from below zero, such as one NVIDIA GeForce RTX
  4070 SUPER, the load of the engine that draws was shown as missing.

## [0.1.0-beta.1] - 2026-12-19

The first public beta: the Now screen and six of the pages of Task Manager. App history, the tray,
the widget, the command palette, other languages and updates that install themselves come in later
versions; the [roadmap](https://github.com/solvaris-studio/tasklumen/blob/main/ROADMAP.md) has the
order.

Measured on one PC with Windows 11 x64 and the release build: real data is on the screen 228 ms
after the start (median of 10 warm starts), a page changes in 7 ms (median of 42 changes, at most
17 ms), the open window uses 0.07% of the processor, and memory stayed at about 100 MB for 4 hours
without growing. The release gate asks for 8 hours; that run comes before 1.0.

### Added

- The window shows what the PC is doing: one sentence that says what slows it down, and the load of the
  processor, memory, disk, network and graphics.
- Under the sentence: why it is true, how sure Tasklumen is, one button with what it does, and a
  picture of the apps or of the last minute. The app the sentence names is lit.
- The colours and type of the design, in light and dark as Windows is set.
- `--demo <story>` shows a simulated PC instead of this one, for pictures that show nothing private.
- A list of pages at the start of the window, and the page Processes: the apps by section, sorted by any
  column with bars, the app of the finding lit, and an app's processes one click away.
- `--page processes` opens the window on Processes.
- On Processes, "Ask to close" and "End task" for the selected app or process. "End task" asks first,
  with the way that loses nothing as the main button. For a part of Windows the button row shows
  why it stays; the menu and Delete still ask, with a warning of what Windows may do.
- The window has its own title bar: the finding in a few words, which leads to Now, the search
  field and the buttons of Windows. Ctrl+F or typing filters Processes by name, publisher or PID;
  Esc clears it.
- The window is laid out in the direction of its texts, not of the language of Windows.
- Keys on Processes: arrows, Home, End and Page up/down move the selection; the arrow to the right
  opens an app, the arrow to the left closes it; letters start the filter; Delete asks before
  "End task"; Ctrl+C copies the name and the PID. In the question, Enter presses the button that
  loses nothing and Esc closes it. Ctrl+Tab and Ctrl+Shift+Tab turn the pages.
- A menu on each row of Processes, from a right click or Shift+F10: "Ask to close", "End task", "End
  task and everything it started", efficiency mode on or off, "Open file location" and "Copy name
  and PID". What cannot be done for the row is greyed out, not hidden.
- `--demo-keys "down shift-f10"` presses keys in a demo by itself, for pictures of what they open.
- The page Performance: every processor, memory, disk, adapter and graphics card with its reading
  and the sentence about it, the last minute as a chart with the line from which a rule counts,
  its facts with the reason for each one that cannot be read, the busiest apps, the cores, and the
  memory map. Only the last minute for now: the longer times come with the history.
- The page Services: every service of Windows by name, with what it does, its state, how it starts
  and its PID, and a title about the selected one. Start, Stop and Restart are shown but off until
  the Tasklumen service is connected.
- The page Details: one row for each process with its PID, status, user, processor, memory and
  processor time, sorted by a click on a head, with the totals above. The search field filters it
  by name, description or PID, and End task asks first, as on Processes.
- The page Users: one row for each person who is signed in, and one for Windows and services, with
  processor, memory on a ruler, disk and network; together they add up to the PC. An opened person
  shows their apps, largest first. Disconnect and Sign out are shown but off for now.
- The page Startup apps: the apps that start with Windows, then those that do not, each with how
  much it slows the start, its publisher and whether it starts. The list is read again each time
  the page opens. The switches are shown but off for now.
- Setup and the portable ZIP for x64 and ARM64, each with the licenses of Tasklumen and of the
  libraries inside it. Setup installs for everybody on the PC; an install for one user only comes
  when the app can remove that copy again. It does not ask about updates yet, because the app does
  not look for them yet.
- `--page-bench` turns every page twice with Ctrl+Tab once real data is on the screen, and prints
  how long each change took until its frame was drawn.
