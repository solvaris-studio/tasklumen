## Before you download

- **If Smart App Control is on, Tasklumen will probably not start**, because the programs have no code
  signature yet. Windows 11 has no exception for a single program. Please wait for a signed version, and do
  not turn the protection off for us. Whether it is on: Windows Security > App & browser control > Smart App
  Control settings.
- On other PCs Windows may show "Windows protected your PC", because it does not know the programs. If you
  got the file from here and want to go on, choose *More info*, then *Run anyway*.
- Tasklumen is made for Windows 11 and for Windows 10 22H2. The automated tests run on Windows 11 and on
  Windows Server 2025; on Windows 10 nobody has tested it yet.

## Download

| | x64 | ARM64 |
|---|---|---|
| Setup, for everybody on the PC (asks for an administrator) or only for you | `tasklumen-setup-x64.exe` | `tasklumen-setup-arm64.exe` |
| Portable: unpack and start `tasklumen.exe`, nothing is installed | `tasklumen-portable-x64.zip` | `tasklumen-portable-arm64.zip` |

Most PCs are x64; Settings > System > About says which kind yours is.

You can check a download first:

- `SHA256SUMS.txt` has the SHA-256 of each program: `Get-FileHash tasklumen-setup-x64.exe`
- GitHub built every program from this tag and says so in `tasklumen-attestation.json`. With the GitHub
  CLI, and without an account:
  `gh attestation verify tasklumen-setup-x64.exe --bundle tasklumen-attestation.json --repo solvaris-studio/tasklumen`

Versions before 1.0.0 do not look for new ones: install this one over them by hand, once. From then on
Tasklumen asks GitHub once a day, if you said yes to it, and installs a new version only when you press
Install. The releases of this repository are the only place where Tasklumen comes from. Each package has
the licenses of Tasklumen and of the libraries inside it.

[Install, check and remove](https://github.com/solvaris-studio/tasklumen/blob/main/docs/INSTALL.md) ·
[Code signing policy](https://github.com/solvaris-studio/tasklumen/blob/main/CODE_SIGNING.md) ·
[Privacy](https://github.com/solvaris-studio/tasklumen/blob/main/PRIVACY.md)
