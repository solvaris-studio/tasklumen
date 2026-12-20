# The command line

`tl` is the command line of Tasklumen. Today it has one command.

Setup puts it at a path that stays the same after an update; in the portable copy it lies beside
`tasklumen.exe`. It is not in the `PATH`, so type the whole path:

```powershell
& "C:\Program Files\Tasklumen\tl.exe" why
```

## `tl why`

Says what is slowing this PC down, in the same words as the page Now:

```
Your PC is low on memory: 540 MB of 16.0 GB is free.
Northwind Browser is using the most, 8.5 GB.

Windows has to read from the disk instead of memory 1300 times a second. On
this PC, memory counts as low when 1.6 GB or less is free.
Very sure, measured for 35 seconds.
```

While Tasklumen is running, also as an icon in the tray, the answer is the one that its window shows, and
it comes at once. Otherwise the command measures by itself, which takes 10 to 20 seconds. It changes
nothing, writes no files and sends nothing.

| Option | Effect |
|---|---|
| `--details` | adds a table of what was measured, with the limits |
| `--json` | prints the answer as JSON |

| Exit code | Meaning |
|---|---|
| 0 | there is an answer, whether something slows the PC down or not |
| 1 | there is none: the PC could not be measured |
| 2 | the command line was not understood |

### JSON

```powershell
$why = & "C:\Program Files\Tasklumen\tl.exe" why --json | ConvertFrom-Json
if ($why.state -eq 'finding') { $why.sentence.text }
```

| Field | Content |
|---|---|
| `format` | 1. It gets a new number when a field changes its meaning or goes. New fields can come at any time |
| `version` | the version of Tasklumen |
| `measured_by` | `app`, or `command` if no Tasklumen of this version was running |
| `state` | `calm`, `finding`, `unsure` or `checking` (no answer yet) |
| `unsure` | only with `unsure`: `missing` (too little could be read), `busy` (no single reason stands out) or `normal` |
| `early` | true: the finding has not been there for long enough to be sure |
| `ended` | true: the finding was there until a moment ago |
| `measured_s` | for how many seconds, or null if Windows reported it |
| `sentence`, `reason` | `text` for people, `name` for scripts, and the `values` in the text |
| `how_sure` | the line about it, or null |
| `headline` | what was found: the `rule`, its `confidence` (`high` or `medium`), the `action` that the app offers, and the `evidence`. Null if nothing was found |
| `also` | less important findings, each with a text of its own |
| `missing` | readings that a rule wanted and that could not be read |

A value has a `text`, such as `540 MB`, and for a number also `number` and `unit`: `bytes`, `bytes/s`,
`bits/s`, `share` (from 0 to 1), `ms`, `count`, `seconds`, `minutes` or `hours`. A row of `evidence` has a `kind`:
`limit` (a `reading` beyond its limit), `app` or `process`.
