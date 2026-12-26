# The command line

`tl` is the command line of Tasklumen. Today it has six commands: [`tl why`](#tl-why),
[`tl history`](#tl-history), [`tl ps`](#tl-ps), [`tl record`](#tl-record), [`tl doctor`](#tl-doctor) and
[`tl mcp`](#tl-mcp).

Setup puts it at a path that stays the same after an update; in the portable copy it lies beside
`tasklumen.exe`. It is not in the `PATH`, so type the whole path:

```powershell
& "C:\Program Files\Tasklumen\tl.exe" why
```

Without a command, `tl` lists them and ends with 0.

**Names.** Whoever makes a program, a service or a device chooses its name. `tl` always prints a name on one
line, without characters that cannot be seen or that turn the direction of the text. In the tables, and in the
answers of `tl mcp`, a name has at most 64 characters: of a longer one the middle is left out, with "…" in its
place. With `--json` it is whole. Two programs can have the same name, or look as if they had, so go by the PID
and not by the name when you mean one process.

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
| `--from` | plays a recording instead of measuring, see [`tl record`](#playing-a-recording) |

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
| `measured_by` | `app`, or `command` if no Tasklumen of this version was running. `recording` with `--from` |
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

## `tl history`

Shows what slowed this PC down before, and which apps used the most:

```
Something slowed your PC down 2 times in the last 24 hours.

Yesterday
  23:03 to 11:16  12 h 14 min  Tasklumen was not running

Today
  18:47           14 min       Windows updates
  21:09           3 min        Processor busy: Lanternfish Video

Used the most of the processor, on average
  2%  Ironwren Build
  1%  Northwind Browser

Used the most memory, on average
  1.7 GB  Northwind Browser
  1.2 GB  Mossgate Code
```

It reads the history that Tasklumen keeps on this PC. Tasklumen writes it every minute, and every five
minutes while only its icon in the tray is there, so the newest minutes can be missing. The command changes
nothing and sends nothing.

| Option | Effect |
|---|---|
| `--last` | how far back: `1h`, `24h` (the default), `7d` or `30d` |
| `--metric` | shows one reading over time instead, such as `cpu`, `mem-available` or `disk-busy`. `tl history --help` lists all of them |
| `--json` | prints the answer as JSON |

| Exit code | Meaning |
|---|---|
| 0 | there is an answer |
| 1 | there is none: no history is kept on this PC, or its file could not be read |
| 2 | the command line was not understood |

### JSON

```powershell
$past = & "C:\Program Files\Tasklumen\tl.exe" history --last 7d --json | ConvertFrom-Json
$past.findings | Group-Object title | Sort-Object Count -Descending
```

Every time is in seconds since 1970, UTC.

| Field | Content |
|---|---|
| `format`, `version` | as in `tl why` |
| `start`, `end` | the time asked for |
| `recorded_since`, `recorded_until` | from when to when there is data, or null |
| `findings` | what slowed the PC down: `start`, `end`, the `rule`, the `variant` of its sentence, the `app` or null, a short `title`, what Tasklumen `said`, the `score` (how much it mattered), and what the `user` did then: `action-used`, `still-slow` or null |
| `gaps` | when nothing was recorded: `start`, `end` and `why` (`pc-off`, `asleep`, `not-running`, `paused` or `clock-set`) |
| `most_processor`, `most_memory` | up to 5 apps, each with its `name`, its `kind` and the `mean`: a share from 0 to 1, or bytes |

With `--metric` the fields are `format`, `version`, `recorded_until`, the `metric`, its `unit` (`share`, `bytes`,
`bytes/s`, `ms` or `1 is the limit`), `step_s` and `points`. A point has a `start` and the mean `value` of the
`step_s` seconds after it, or null if nothing was measured.

## `tl ps`

Lists the apps that use the most now, with the numbers of the page Processes:

```
Processor  Memory  Disk      Name
82.4%      1.2 GB  6 MB/s    Lanternfish Video (2)
1.1%       2.2 GB  199 KB/s  Northwind Browser (21)
0.6%       378 MB  0         Tambourelle Music (4)
0.3%       840 KB  182 KB/s  System

There are 130 more. Add --all to see them.
```

A number in brackets says how many processes an app has. "—" means that a value could not be read, and a
column that no line has a value for is left out: the network of an app needs the optional service. The command
always measures by itself, for 2 to 3 seconds, and writes no files.

| Option | Effect |
|---|---|
| `--sort` | what the order goes by: `cpu` (the default), `memory`, `disk`, `network` or `gpu` |
| `--top` | at most so many lines, 15 if you say nothing |
| `--all` | all of them |
| `--processes` | each process with its PID, instead of the apps |
| `--tree` | each process below the one that started it, all of them. The branch that uses the most comes first; each line has only its own numbers |
| `--json` | prints the answer as JSON |

The exit codes are those of `tl why`.

### JSON

```powershell
$now = & "C:\Program Files\Tasklumen\tl.exe" ps --processes --all --json | ConvertFrom-Json
$now.processes | Where-Object memory -gt 1GB
```

| Field | Content |
|---|---|
| `format`, `version` | as in `tl why` |
| `time` | when it was measured, in seconds since 1970, UTC |
| `more` | how many are left out |
| `apps` | each with its `name`, the `pids` of its processes, `cpu`, `memory`, `disk`, `network` and `gpu`. `partial` names those of which some processes could not be read, so the real value may be higher |
| `processes` | only with `--processes` or `--tree`, instead of `apps`: the same, with one `pid` and without `partial`. `parent` is the PID of the process that started it, or null if that one has ended |

`cpu` and `gpu` are shares from 0 to 1, `memory` is in bytes, `disk` and `network` in bytes per second.
A value is null if it could not be read.

## `tl record`

Records what is measured for two minutes, for somebody who wants to find out why Tasklumen said something
else than you expected:

```powershell
& "C:\Program Files\Tasklumen\tl.exe" record > recording.jsonl
```

Use the PC meanwhile as you did when it was slow. `--seconds` sets another length, up to 300. "Record one
minute on this PC" in the window, also in Ctrl+K, makes the same kind of file.

Nothing is sent. The text goes to the file that you name, and what happens to it is up to you. Have a look
before you give it to somebody:

- Apps are called App-A, App-B and so on, users and computers User-A and PC-A. Only the parts of Windows and
  Tasklumen itself keep their names.
- Titles of windows, paths, command lines, publishers, network addresses and ports are left out, and nobody
  can see at what time it was made.
- What stays are the numbers: how much of the processor, the memory, the disks, the network and the graphics
  card each app used, the size of the memory, the letters and sizes of the drives, and the version of Windows.

The file is large: about 12 MB for 15 seconds on a PC with more than a thousand processes, and a tenth of
that as a ZIP. Each line is JSON. The first has facts about the PC, and each other is one reading of
everything. The fields can change with every version; `format` in the first line gets a new number when older
recordings can no longer be read. If you stop the command early, what is in the file can still be used.

### Playing a recording

`tl why --from recording.jsonl` asks the rules of this version about a recording, of this PC or of another one.
It prints each moment at which the answer changed, with the seconds since the beginning:

```
60 seconds on a PC with Windows build 26200, 8 logical processors and 16.0 GB of
memory.

   0 s  Checking what your PC is doing…

  19 s  Your PC is low on memory: 540 MB of 16.0 GB is free.
        App-AL is using the most, 8.5 GB.
        Very sure, measured for 14 seconds.
```

If the Tasklumen that made the recording said something else, the first such moment stands below. It had other
rules then, or it had measured for longer. Nothing on the PC is measured.

With `--json` there are `recording` (its `seconds`, `os_build`, `processors` and `memory`), `moments`, each with
`at_s` and the fields of `tl why`, and `then`: the first other answer of the Tasklumen that made it, or null.
## `tl doctor`
Says what Tasklumen can read on this PC, and what not and why. It is meant for a report about a problem:

```
Tasklumen 0.1.0-beta.8
Windows 11, build 26200.7171, x64
Ferrowick K9 9700, 8 cores, 16 logical processors
32.0 GB of memory
Cobaltine V60, driver 12.4.310.77

Tasklumen is not running.
The optional service is not installed.
The disk counters of this version of Windows are right.

64 of 67 readings have a value.

Only the optional service can read it:
  proc.net

Windows has no value for it on this PC:
  thermal.limit, thermal.reason

Only the window asks a disk for its temperature, so nothing is said about that.

This names no app, no file and no user, so it can go into a report:
https://github.com/solvaris-studio/tasklumen/issues
```

A missing reading is often no mistake: many PCs do not say whether heat slows them down, and the fan of a
graphics card has no speed while it stands still. The command always measures by itself, for 3 to 10 seconds.
It writes no files and sends nothing; you decide what becomes of the answer. It is always in English. With
`--json` it prints the same as JSON. The exit codes are those of `tl why`.

| Field | Content |
|---|---|
| `format`, `version` | as in `tl why` |
| `windows`, `arch` | the `build` and `revision` of Windows, and `x64` or `ARM64` |
| `processor`, `memory`, `graphics` | the name and size of each, in bytes for the memory, and the `driver` of each graphics card |
| `app` | its `state`: `running`, `not_running` or `unreachable`, and the `version` that runs |
| `service` | `not_installed`, `not_needed`, `connected` or `failed` |
| `disk_counters_right` | whether Windows counts the disk of each process right, or null if nobody knows |
| `readings` | how many there are in `all`, how many are `working`, and those `missing` by reason: `failed`, `refused`, `needs_service`, `not_there`, `paused` or `no_value_yet`. `not_asked` are those that only the window reads |
| `problems` | the parts of Tasklumen that met an error, hang or were switched off: `part`, `state`, how many `times` in a row, and the number of the `error` |
| `took_ms` | how long it measured |

## `tl mcp`

Answers an AI assistant on this PC, so that you can ask it why the PC is slow. It is a local server of the
[Model Context Protocol](https://modelcontextprotocol.io). The program of the assistant starts the command itself
and talks to it over its input and output; in a terminal it only says so and ends.

1. Allow it in Tasklumen: Settings, AI assistants. Until then, every question gets the answer that you have not
   allowed it. The history has a switch of its own.
2. Add it to the assistant as a local server. Many programs take it in this form:

```json
{
  "mcpServers": {
    "tasklumen": {
      "command": "C:\\Program Files\\Tasklumen\\tl.exe",
      "args": ["mcp"]
    }
  }
}
```

For a portable copy, use the path of the `tl.exe` beside it. It follows the switches of that copy.

| Tool | What the assistant gets |
|---|---|
| `why_is_it_slow` | the fields of `tl why --json` |
| `list_apps` | the fields of `tl ps --json`, with `sort`, `top` (1 to 100, 15 if it is not given) and `processes` |
| `look_back` | the fields of `tl history --json`, with `last` (`1h`, `24h`, `7d` or `30d`) and `metric`; the readings come with fewer points, as in the terminal |

Unlike with `--json`, a name with more than 64 characters is cut in the middle here. The PID says which process
is meant: `list_apps` has it for each process, and the `pids` of each app.

The tools only read. None of them ends or changes anything, searches files or takes a path, and the command opens
no network connection. **The answers hold the names of your apps and processes, and most assistants send what they read to
their maker.** [PRIVACY.md](../PRIVACY.md) has the rules.

It speaks the version of the protocol from 2026-07-28, and with programs that begin with `initialize` also
2025-11-25, 2025-06-18 and 2024-11-05. The exit code is 0 when the assistant closes the connection.
