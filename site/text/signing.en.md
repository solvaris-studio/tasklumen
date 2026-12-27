## Code signing policy

The files are not signed with a code signing certificate yet, so Windows may warn about them. Until a release says otherwise, no file of Tasklumen carries a code signature. This page changes on the day that is no longer true.

We have applied to [SignPath Foundation](https://signpath.org) for free code signing for open source.

What Windows may show, and what we ask you not to turn off, is under [Before the first start](/#first-start).

## Check a download

You can check that you have the file we published. Compare its SHA-256 with the one on the [home page](/#check) or in `SHA256SUMS.txt` beside the file on the release page:

```
Get-FileHash .\tasklumen-setup-x64.exe
```

GitHub builds every program from the public source, and keeps a record of which file came from which source. With the GitHub command line you can ask for it:

```
gh attestation verify tasklumen-setup-x64.exe --repo solvaris-studio/tasklumen
```

Both show where the file comes from. They do not prove that a program is harmless. [The source code is public]({repo}).

## What the programs send

Nothing without your yes. The page [Privacy](/privacy/) has the details.
