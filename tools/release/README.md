# Making a release

`tasklumen-release` makes the files with which a copy of Tasklumen updates itself. It runs on the machines
that build a release and on the PC of the maintainer, does not use the network, and is never shipped.

| File | What it is | Command |
|---|---|---|
| a payload | all programs for one kind of PC and of copy, in one file | `pack` |
| `release.json` | the manifest: version, number, dates, and the size and SHA-256 of every payload | `draft` |
| `release.sig` | its signatures | `sign` |
| `tasklumen-*.pkg` | a package: manifest, signatures and one payload. A copy downloads it | `package` |

Every command reads its result back with the code of the app (`crates/update`), so a file that the app
would refuse is not written. No command replaces a file.

To run it: `cargo run -p tasklumen-release -- <command>`. `--help` explains each command.

## Keys

| Key | Signs | Its secret half |
|---|---|---|
| release key | every normal release | stays with the maintainer, encrypted. No workflow ever has it |
| recovery key | only after a key was lost or stolen | two encrypted copies in two places |

`new-key` writes the secret half to a new file, which must not be in a repository, and prints the public
half:

```text
tasklumen-release new-key release.key
tasklumen-release new-key recovery.key
```

Both public halves are in `crates/update/src/keys.rs`, the only place for them. Whoever changes them there
does not merge it before the maintainer has compared both with the output of `new-key`.

## One release

Two numbers give a release its place. The epoch is 1 until a key is lost or stolen. The other one, `seq`,
is higher than in every manifest that was signed before, for whichever channel. A version such as
`1.5.0-beta.1` belongs to the beta channel, every other one to the stable channel.

Both numbers are in [`order.toml`](order.toml), and only there: `cargo xtask package` builds them into every
program, and the maintainer signs them. A program without them would refuse every later release that the
release key signs, so xtask does not make a package with a 0. A package made with `--quick` has none: it is
no release.

Setup never goes back to an older epoch, so a quick setup refuses to go over an installed release. To try one
there, set `TASKLUMEN_EPOCH` and `TASKLUMEN_SEQ` to the numbers in `order.toml` before you make it, as the job
`Install and uninstall` of the tests does.

1. In a pull request: the version in `Cargo.toml`, `Cargo.lock` and `fuzz/Cargo.lock`, its section in
   `CHANGELOG.md`, and `seq` in `order.toml` above the last one that was signed. The workflow of the release
   compares it with the published ones. For 1.0.0 also the [texts below](#texts-that-change-with-100).
2. After the merge, a trial: `gh workflow run release.yml --ref main`, or **Actions**, **Release**, **Run
   workflow** on the website. It does everything that the tag starts, and stops before the release. The run
   keeps the files with their checksums and provenance as `release` and the text as `notes`, and its job
   `Version` says whether it would be a pre-release or a draft. GitHub records in public where these files
   come from too, but from `main` and not from a tag, so the script below does not take them.
3. Push the tag `v1.4.0` for that commit of `main`. The workflow stops for a commit that is not on `main`. It
   builds everything on machines of GitHub, tests setup, and says where each file comes from.
   The release stays a draft, because `keys.rs` has keys, and the rest is up to the maintainer.
4. On the PC of the maintainer, in a clean checkout of the tag:

   ```powershell
   tools\release\sign-release.ps1 -Version 1.4.0 -Folder D:\release-1.4.0 -Key K:\release.key
   ```

   It downloads the draft and the payloads, checks that this workflow made them from this tag, writes and
   signs `release.json`, makes the packages, and checks whether a copy with the release before would take
   them. It changes nothing on GitHub.
5. Install and try the files in `D:\release-1.4.0\files`.
6. Publish them. This needs no key. A stable version then is the one to which a link to the latest release
   leads:

   ```powershell
   tools\release\sign-release.ps1 -Version 1.4.0 -Folder D:\release-1.4.0 -Publish
   ```

7. Ask for updates in a copy with an older version.

Keep the folder `payloads`. `cargo xtask package` makes a payload like the first of these commands, and the
script runs the others. They also work by hand:

```text
tasklumen-release pack x64-installed.bin tasklumen.exe tl.exe
tasklumen-release draft release.json --version 1.4.0 --epoch 1 --seq 7 --x64-installed x64-installed.bin --x64-portable x64-portable.bin --arm64-installed arm64-installed.bin --arm64-portable arm64-portable.bin
tasklumen-release sign release.json release.sig --key release.key
tasklumen-release package packages release.json release.sig x64-installed.bin
tasklumen-release check packages --over tasklumen-1.3.0-x64-installed-1.6.pkg
```

### Texts that change with 1.0.0

1.0.0 is the first version with keys and also the first one that is no beta. From then on, what these files
say about a beta or about updates that do not come by themselves is wrong.

- **In the pull request of the version**, because the tag and the notes of the release have them: `README.md`,
  `README.*.md`, `docs/INSTALL.md`, `docs/COMMAND_LINE.md`, `SECURITY.md`, `PRIVACY.md` ("Today"),
  `ROADMAP.md`, `AGENTS.md`, `.github/ISSUE_TEMPLATE/antivirus_alarm.yml`, and in this folder `download.md`.
  Setup asks about updates at a first install. Who was never asked, because the copy comes from a beta or is a
  portable one, turns the check on in Settings: the app has no question of its own for them yet.
- **After it is published**, because until then the website offers the version before: `MEASURED` in
  `site/config.mjs`, and in `site/text` the files of every language: `en.mjs`, `help.en.md`, `privacy.he.md` and
  so on.
- **Then the tests**, because until then the way from the last beta counts: `EARLIER` and its checksums in
  `.github/workflows/ci.yml` and `.github/workflows/update-rehearsal.yml`. The invented versions of
  `.github/scripts/update-rehearsal.ps1` have to be higher than that one.

## Tests

Two scripts try what cannot be tried on GitHub without a release. They need no key, no compiler and no network,
and CI runs both:

```text
pwsh tools/release/sign-release.test.ps1
bash .github/scripts/release-steps.test.sh
```

The first one runs `sign-release.ps1` against a pretended GitHub in a folder, with a stand-in for
`tasklumen-release`. The second one takes the steps out of `release.yml` and runs them. It needs `jq` and
`python3`.

## Where the files go

Copies ask an address that never changes. So each channel has a GitHub release of its own, with the tag
`stable` or `beta`, whose files are replaced. These two releases must not be immutable, and they are marked
as pre-releases, because a link to the latest release must not lead there. Somebody makes them once, by hand,
before the first release with keys. Until a release is in its channel, a copy that asks finds nothing there,
says so in Settings, and asks again a day later:

```text
gh release create stable --prerelease --title "Updates: stable" --notes "Copies of Tasklumen look here for new versions."
gh release create beta --prerelease --title "Updates: beta" --notes "Copies of Tasklumen look here for new versions."
```

| Order | Files | To |
|---|---|---|
| 1 | setup, portable copies and the notes | the release `v1.4.0`. The manifest has a link to it |
| 2 | the packages | the release of their own channel |
| 3 | `release.json` and `release.sig` | the release of their own channel. For a stable version also `beta`, unless a newer beta is there |

The script replaces no package. If one with the same name is there and is another file, or if another
`release.json` has the same number, it stops and says with which number to sign again: a copy refuses both. A
package whose upload broke off can be deleted instead. A version older than the one in its channel is refused,
whatever its number.

A copy that asks between the two small files refuses both and asks again later. Packages of older manifests
can go a few days later, but those that `recovery.json` names must stay.

## A version is bad

A copy never goes back by itself, and nobody can take back a file that somebody has.

1. Put the last good source under a higher version, with the next `seq`, and release it. Copies take it like
   every other version.
2. Say in the notes of the bad version, first line, what is wrong and which version to take. Do not delete it:
   people may have links to it, and its checksums prove what it was.
3. A hole in the security also gets an advisory, see [SECURITY.md](../../SECURITY.md).

## Every 60 days

A manifest is good for 90 days. After that every copy says that it cannot tell whether it has the newest
version. So sign the current version again in time, in a checkout of its tag, with the next number and the
payloads that you kept, because GitHub deletes them after some weeks. Users notice nothing:

```powershell
tools\release\sign-release.ps1 -Version 1.4.0 -Folder D:\release-1.4.0-again -Key K:\release.key -Seq 8 -Payloads D:\release-1.4.0\payloads
tools\release\sign-release.ps1 -Version 1.4.0 -Folder D:\release-1.4.0-again -Publish
```

The next version then needs a `seq` above 8.

If a newer beta is in `beta`, the script leaves that channel alone and says so. Sign that beta again right after
the stable version, in a checkout of its tag and with one more number. A copy remembers one number for both
channels: one that has seen the new stable manifest and then asks `beta` finds a lower number there, and refuses
it as old until the beta is signed again. The manifest of the beta also ends after 90 days, like the other one.

## A key is lost or stolen

| What | What to do |
|---|---|
| The release key is lost | Put a new one into `keys.rs`. Make a higher version in the next epoch: `epoch = 2` and `seq = 1` in `order.toml`, and the same in `draft`. Sign it with the recovery key |
| The release key is stolen | The same, and `--revoke <public half of the stolen key>` |
| The recovery key is lost | Put a new one into `keys.rs` and make a normal release |
| The recovery key is stolen | The same at once, and tell everybody: until a copy has that release, the thief can sign anything for it |
| Both are lost | No update reaches the copies any more. They say so after 90 days at the latest, and people have to install by hand |

`sign-release.ps1` refuses a new epoch, so this release is signed by hand with the commands above.

A release that the recovery key has signed is a stable version, and its two small files are published twice:
also as `recovery.json` and `recovery.sig`. These stay there when the next normal release comes. A copy that
does not know the new release key installs that version first and the newest one afterwards, also after 90
days.

`check` uses the keys of the source from which this tool was built. After a change of the keys, build it from
the source of an older version, to see what the copies of that version do.

## Rehearsal

Programs and this tool trust other keys if two public halves, with a blank between them, are in
`TASKLUMEN_TEST_KEYS` when they are built. Then their product is `tasklumen-test`, so they take no real
release, and no real copy takes theirs. `cargo xtask package` makes such programs only with `--quick`.

The workflow `Update rehearsal` does this for every change of setup or of the updates. It makes such keys,
builds an invented 1.0.0 and 1.0.1 with them, installs the published beta, and updates it to the first one
with its setup and then to the second one with its package. The keys go with the machine.

It cannot press Install in the app: the programs there run with administrator rights, and an app with them
does not change its own files. For that, make a repository for the test and start the workflow by hand with
its address. The run then keeps the first version, and what belongs into a release `stable` of that
repository. Install the first version on a PC that nobody needs, and update it from there.

A workflow that needs the same keys twice can have the secret half in its secrets. The tool then refuses a key
that real copies trust:

```text
tasklumen-release sign release.json release.sig --key-env TEST_RELEASE_KEY
```
