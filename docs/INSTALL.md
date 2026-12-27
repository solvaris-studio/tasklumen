# Install, check and remove

## Where to get it

Tasklumen comes from one place: the [releases](https://github.com/solvaris-studio/tasklumen/releases) of
this repository. A page elsewhere that offers a download of its own is not ours. Nobody from the project
will contact you first and ask you to paste a command or to turn off a protection of Windows.

| | x64 | ARM64 |
|---|---|---|
| Setup | `tasklumen-setup-x64.exe` | `tasklumen-setup-arm64.exe` |
| Portable | `tasklumen-portable-x64.zip` | `tasklumen-portable-arm64.zip` |

Most PCs are x64; Settings > System > About says which kind yours is. Tasklumen is made for Windows 11 and
for Windows 10 22H2. The automated tests run on Windows 11 (ARM64) and on Windows Server 2025 (x64). On
Windows 10 nobody has tested it yet; if you try it there, please
[tell us](https://github.com/solvaris-studio/tasklumen/issues) how it went.

- **Setup** installs it for everybody on the PC, which needs an administrator, or only for you.
- **Portable** installs nothing: unpack the ZIP into a folder of its own and start `tasklumen.exe`. Your
  settings and the history are then files in that folder.

## The first start

The files of Tasklumen have no code signature yet. Windows does not know them, so it may warn you.

- Your browser may say that the file is not commonly downloaded.
- Windows may show "Windows protected your PC". If you got the file from our releases and want to go on,
  choose *More info*, then *Run anyway*.
- **If Smart App Control is on, Tasklumen will probably not start.** Windows 11 has no exception for a
  single program. Please wait for a signed version, and do not turn the protection off for us. Whether it is
  on: Windows Security > App & browser control > Smart App Control settings.

The [code signing policy](../CODE_SIGNING.md) says how the files are made and who answers for them.

We have applied to [SignPath Foundation](https://signpath.org) for free code signing for open source.

## Check a download

Each release has `SHA256SUMS.txt`, with the SHA-256 of every program in it. Compare it with yours:

```powershell
Get-FileHash .\tasklumen-setup-x64.exe
```

GitHub also signs a statement that its own machines built these files from this source code. The
[GitHub CLI](https://cli.github.com) checks it:

```powershell
gh attestation verify tasklumen-setup-x64.exe --repo solvaris-studio/tasklumen
```

That needs an account on GitHub. Releases from 1.0.0 on also have the statement as a file,
`tasklumen-attestation.json`, and with it no account is needed: add `--bundle tasklumen-attestation.json`.

Both say where a file comes from. They do not prove that a program is harmless; for that, the source code
is public.

## New versions

If you said yes in setup or in Settings, Tasklumen asks GitHub once a day for a new version. It installs one
only when you press Install, and takes only what is signed with the update key of this project. You can also
start the setup of the new version: it takes the place of the old one, and your settings and the history stay.

Versions before 1.0.0 do not look for new ones. Install 1.0.0 over them by hand, once.

## Install without questions

For scripts and for tools that install programs:

```powershell
.\tasklumen-setup-x64.exe --silent --user
```

| Word | Meaning |
|---|---|
| `--silent` | no window and no question. It needs one of the next two words |
| `--user` | only for you, in `%LOCALAPPDATA%\Programs\Tasklumen`. Start it without administrator rights |
| `--machine` | for everybody, in `Program Files`. Start it as an administrator |
| `--no-update-check` | at a first install: Tasklumen does not look for new versions. Without this word it does not either, until you turn it on in Settings. A copy that is there already keeps its answer |

Setup never replaces Windows Task Manager and does not make Tasklumen start with Windows. Both are choices
in the settings of the app. The service, which only the copy for everybody has, does not run until
Tasklumen needs it.

| Exit code | Meaning |
|---|---|
| 0 | done. Also if the copy for everybody is there already, and `--user` has nothing to do |
| 1 | it failed. Almost always everything is as it was before; if not, start setup again, and it goes on where it stopped |
| 2 | another copy of Tasklumen, or another setup, is running |
| 3 | this needs administrator rights |

PowerShell does not wait for a program with a window: `Start-Process -Wait -PassThru` does, and gives you the
exit code.

## Remove it

- **Installed by setup:** Settings > Apps > Installed apps > Tasklumen > Uninstall. It asks whether your
  settings and the history should go too. If Tasklumen opened in place of Windows Task Manager, that is
  undone first.
- **Portable:** if you let it start with Windows, turn that off in Settings. Then close Tasklumen, also its
  icon beside the clock, and delete the folder.

### By hand

If an antivirus program has deleted a part of Tasklumen, start the newest setup again. It puts back what is
missing, and then you can remove Tasklumen as above. If that is not possible either, this is what setup has
made for the copy for everybody. An administrator can delete it:

1. **Windows Task Manager.** If nothing opens with Ctrl+Shift+Esc any more: in the Registry Editor, under
   `HKEY_LOCAL_MACHINE\SOFTWARE\Microsoft\Windows NT\CurrentVersion\Image File Execution Options\taskmgr.exe`,
   delete the value `Debugger`, but only if it names `tasklumen-launcher.exe`. Do this first.
2. The service: `sc.exe delete TasklumenSvc` in a terminal of an administrator.
3. The folder `Tasklumen` in the Task Scheduler, if there is one.
4. The folder `C:\Program Files\Tasklumen`.
5. `Tasklumen.lnk` in `C:\ProgramData\Microsoft\Windows\Start Menu\Programs`.
6. The keys `Tasklumen` under `HKEY_LOCAL_MACHINE\SOFTWARE`, under
   `HKEY_LOCAL_MACHINE\SOFTWARE\Microsoft\Windows\CurrentVersion\Uninstall` and under
   `HKEY_LOCAL_MACHINE\SYSTEM\CurrentControlSet\Services\EventLog\Application`.

The copy for one user has only the folder `%LOCALAPPDATA%\Programs\Tasklumen`, its entry in the Start menu,
and the key `Tasklumen` under `HKEY_CURRENT_USER\SOFTWARE\Microsoft\Windows\CurrentVersion\Uninstall`.
For both kinds: settings and history are in `%LOCALAPPDATA%\Tasklumen`. If you let Tasklumen start with
Windows, there is also the value `Tasklumen` under
`HKEY_CURRENT_USER\SOFTWARE\Microsoft\Windows\CurrentVersion\Run`.

## If your antivirus program reports it

Some of them report every program that is new and that few people have. Others report the setting that lets
Tasklumen open in place of Windows Task Manager, whichever program uses it, because malware uses it too.

1. [Check the download](#check-a-download). If its SHA-256 is another one, delete the file and
   [tell us](https://github.com/solvaris-studio/tasklumen/security/advisories/new).
2. If it is ours, please [report the alarm](https://github.com/solvaris-studio/tasklumen/issues/new?template=antivirus_alarm.yml)
   with the name of the antivirus program, the name it gives the find, the version and the SHA-256. We ask
   its maker to look at it.

You do not have to turn off your protection, and we will not ask you to.
