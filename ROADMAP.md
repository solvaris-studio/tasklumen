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
- [x] **1.0**: updates signed with our own key, which begin with this version; all nine languages in the
  window and in setup; the colours of a contrast theme of Windows, where a state is also a shape; and names and values for a
  screen reader on every page, in the questions, the menus, the quick view and the widget

## Next

Version 1.0 took only repairs at the end. What had to wait comes now:

1. **Updates.** A question inside the app for those who come from a beta or have the portable copy. Until
   then they turn the check on in Settings.
2. **App history and Look back.**
   - "Today" in App history begins at midnight where you are. In 1.0 it begins at midnight UTC.
   - Times from before a change to or from summer time are shown as the clock said then. In 1.0 they are an
     hour off.
   - "Nothing slowed your PC down" is not said about a time without a recording, or when something that began
     earlier was still going on.
   - The buttons that delete history come back sooner after two damaged files within a day, and "Last hour"
     is not forgotten if Tasklumen closes before it is done. Both are very rare.
   - A clock that is years ahead does not make old history go too early.
3. **Buttons.** "Ask to close" works for apps of the Microsoft Store too, such as Calculator.
4. **Screen reader and keyboard.** Groups on Processes open and close with the command of the reader, Find says
   the values of a row once, the quick view on a very small screen scrolls to the selected control, and the
   arrow keys on Now follow the direction of a language that reads from right to left.
5. **Look.** The accent colour of Windows, its Mica background, themes to choose from, a look for a row while it is
   pressed, and a clearer icon for emptying the search field in a contrast theme.
6. **A demo in the browser**, with a simulated PC.
7. **winget and a code signature.** Until the programs have a signature, Windows can warn about them.

Recordings of real PCs for the rules are still missing; `tl record` and "Record one minute on this PC" help
with them.

## Release gates

A release has to meet these on a real PC:

| What | Limit |
|---|---|
| Start until real data is on the screen | 0.5 s (median of 10) |
| Processor use with the window open | 1% of the whole processor |
| Processor use in the tray | 0.1% |
| Change of page | 50 ms (median) |
| Memory over 100 minutes | no steady growth after the first hour, in which the history fills |

Up to beta 8 this table asked for 8 hours of memory. For 1.0.0 it was a run of 106 minutes. A run of a beta
that was to last 8 hours ended after a little over 4, and its memory was flat until then: 100.4 MB after the first
minute, 101.8 MB in the last. What happens later is not measured.

## Not planned

- A driver. Some values, such as the processor temperature on many PCs, therefore stay unavailable.
- Accounts, ads or usage statistics.
- Ending or changing anything without being asked.
