# Code signing policy

The files of Tasklumen are not signed with a code signing certificate yet, so Windows may warn about them:
see [the first start](docs/INSTALL.md#the-first-start). Until a release says otherwise, no file of Tasklumen
carries a code signature. If you find a signed one, it is not from us, so please
[tell us](https://github.com/solvaris-studio/tasklumen/security/advisories/new).

We have applied to [SignPath Foundation](https://signpath.org) for free code signing for open source.

## How the files are made

- The [release workflow](.github/workflows/release.yml) builds every program on machines of GitHub from the
  public source code of the tag, from nothing and without a cache.
- Each release has the SHA-256 of its programs, and GitHub signs a statement which commit and which workflow
  they come from. [Check a download](docs/INSTALL.md#check-a-download) says how to compare them.
- Every change reaches `main` through a pull request that has passed the automated tests.

## Who does what

- Committers and reviewers: [DrummingBird1](https://github.com/DrummingBird1)
- Approvers of a release: [DrummingBird1](https://github.com/DrummingBird1)

Privacy policy: [PRIVACY.md](PRIVACY.md)

## Something is wrong with a file

Report a file that does harm, or that says it is Tasklumen and is not, through the
[private form](https://github.com/solvaris-studio/tasklumen/security/advisories/new), with its SHA-256 and
where you got it. For a warning of an antivirus program there is
[a form of its own](https://github.com/solvaris-studio/tasklumen/issues/new?template=antivirus_alarm.yml).
