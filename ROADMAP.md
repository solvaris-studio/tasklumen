# Roadmap

What comes next, in order. Nothing here is a promise and there are no dates. This file is the only
roadmap: there is no separate project board.

## Done

- [x] Proof that the plan works: a window in about 0.1 s, Hebrew from right to left, a demo in the
  browser
- [x] Repository, and automated checks on x64 and ARM64
- [x] A first window. If it cannot open, Windows Task Manager opens instead
- [x] **Data engine.** Processes, processor, memory, disks, network and graphics, compared with the
  counters of Windows
- [x] **"Why is it slow?"** Twelve rules, each with evidence and a confidence, tested with a simulated
  PC, also a healthy one, so that it does not cry wolf
- [x] **Design** in light and dark, as Windows is set
- [x] **The Now screen and six pages of Task Manager:** processes, performance, startup apps, users,
  details and services
- [x] **Setup and a portable copy**, for x64 and ARM64
- [x] **First public beta**, 0.1.0-beta.1
- [x] **Second beta**, 0.1.0-beta.2: a history of 30 days, with App history, Look back and its
  settings
- [x] **Third beta**, 0.1.0-beta.3: the command palette, the search for who uses a file, a folder or
  a port, buttons on Now that work, and pages that fit a window of any size
- [x] **Fourth beta**, 0.1.0-beta.4: the icon in the tray with its quick view, the keyboard in the whole
  window, and the command line with `tl why`, `tl history` and `tl ps`
- [x] **Fifth beta**, 0.1.0-beta.5: the widget, the update speed of the window with F5, and `tl doctor`
- [x] **Sixth beta**, 0.1.0-beta.6: recordings for a report with `tl record` and `tl why --from`,
  `tl ps --tree`, hints on the widget, and `tl mcp` for AI assistants
- [x] **Seventh beta**, 0.1.0-beta.7: Start, Stop and Restart of services and the switches of apps that
  start for every user, through the Tasklumen service; an install only for you; and Ctrl+Shift+Esc for
  Tasklumen, if you want it
- [x] **Eighth beta**, 0.1.0-beta.8: Hebrew, from right to left, when it is the display language of Windows;
  and the group Updates in Settings, which waits for the keys

## Next

1. **History.** Done: the last 30 days on your PC, with app history, Look back and their settings. The
   first start says that a history is kept.
2. **More of the app.** The command palette (Ctrl+K), the search for who uses a file, a folder or a port,
   the icon in the tray with its quick view, the widget, and `tl why`, `tl history`, `tl ps`,
   `tl record` and `tl doctor` for the terminal are there, and `tl mcp` for AI assistants. Start, Stop
   and Restart of a service, and the switches of apps that start for every user, work through the
   Tasklumen service.
3. **An install for one user**, without an administrator. Done: setup offers it, and the copy removes
   itself in Settings > Apps.
4. **The optional service** for data that needs administrator rights, and the replacement of
   Ctrl+Shift+Esc. Both are off until you turn them on. Done: the switch for Ctrl+Shift+Esc in Settings.
5. **Updates** that install themselves, signed with our own key. Done: the check once a day and its switch
   in Settings, and Install in every copy but one of Scoop: through setup in the copy for all users, and by the
   app itself in a copy for one user and a portable copy. All of it starts with the first version that has the
   keys.
6. **Languages and accessibility.** Nine languages, keyboard, screen reader. High contrast and themes. Done:
   all nine languages, Hebrew from right to left, the keyboard in the whole window, for a screen reader
   the list of pages, the sentence on Now with its picture and readings, the questions, the tables of
   Processes, App history, Startup apps, Users, Details and Services, Performance, Settings, Look back, the
   search for a file or port, the command palette, the menu of a row and the small windows, and the colours
   of a contrast theme of Windows.
7. **1.0**, then winget and a code signature.

Recordings of real PCs for the rules are still missing; the betas, `tl record` and "Record one
minute on this PC" help with them.

## Release gates

A release has to meet these on a real PC:

| What | Limit |
|---|---|
| Start until real data is on the screen | 0.5 s (median of 10) |
| Processor use with the window open | 1% of the whole processor |
| Processor use in the tray | 0.1% |
| Change of page | 50 ms |
| Memory after 8 hours | no steady growth |

## Not planned

- A driver. Some values, such as the processor temperature on many PCs, therefore stay unavailable.
- Accounts, ads or usage statistics.
- Ending or changing anything without being asked.
