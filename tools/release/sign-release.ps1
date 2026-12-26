#Requires -Version 7
<#
.SYNOPSIS
Signs a release that the workflow has built, and publishes it. Only for the maintainer.

.DESCRIPTION
Two steps, see README.md in this folder:

  sign-release.ps1 -Version 1.0.0 -Folder D:\release-1.0.0 -Key K:\release.key
  sign-release.ps1 -Version 1.0.0 -Folder D:\release-1.0.0 -Publish

`gh` has to be signed in with an account that may change the repository.

The first one downloads what the workflow has built for the tag, checks that it comes from there,
writes and signs release.json, makes the packages and checks them as a copy of Tasklumen would. It
changes nothing on GitHub. In between, install and try the files in the folder "files".

The second one publishes the draft, then the packages, then release.json for each channel, and
compares what is there with what was made. It replaces no package and no newer beta.

It runs in a clean checkout of the tag, because the keys and the number of the release come from
there. It builds no program that is shipped.

.PARAMETER Version
Without "v".

.PARAMETER Folder
The first step makes it, outside of every repository. Keep it: the payloads in it are needed to sign
this version again after 60 days.

.PARAMETER Key
The file with the secret half of the release key. Only `tasklumen-release sign` reads it.

.PARAMETER Seq
To sign the same version again: the next number after the last one that was signed. Without it, the
number in order.toml.

.PARAMETER Payloads
To sign the same version again: the folder "payloads" of the first time. GitHub keeps them only for
some weeks. They are checked like downloaded ones.
#>
[CmdletBinding(DefaultParameterSetName = 'Sign')]
param(
    [Parameter(Mandatory)] [ValidatePattern('^\d+\.\d+\.\d+(-[0-9A-Za-z.-]+)?$')] [string] $Version,
    [Parameter(Mandatory)] [string] $Folder,
    [Parameter(Mandatory, ParameterSetName = 'Sign')] [string] $Key,
    [Parameter(ParameterSetName = 'Sign')] [uint64] $Seq,
    [Parameter(ParameterSetName = 'Sign')] [string] $Payloads,
    [Parameter(Mandatory, ParameterSetName = 'Publish')] [switch] $Publish,
    [string] $Repository = 'solvaris-studio/tasklumen'
)
$ErrorActionPreference = 'Stop'
$PSNativeCommandUseErrorActionPreference = $false

$root = Split-Path (Split-Path $PSScriptRoot)
$tag = "v$Version"
# The one that has the packages of a version.
function Get-Channel([string] $of) { if ($of.Contains('-')) { 'beta' } else { 'stable' } }
$channel = Get-Channel $Version
# A stable version is also the newest one for those who want beta versions, unless a beta is newer:
# see where $channels changes below.
$channels = @($channel, 'beta' | Select-Object -Unique)
$Folder = $ExecutionContext.SessionState.Path.GetUnresolvedProviderPathFromPSPath($Folder)
$files = Join-Path $Folder 'files'
$built = Join-Path $Folder 'payloads'
$unchecked = Join-Path $Folder 'unchecked'
$packages = Join-Path $Folder 'packages'
$json = Join-Path $Folder 'release.json'
$sig = Join-Path $Folder 'release.sig'
$kinds = 'x64-installed', 'x64-portable', 'arm64-installed', 'arm64-portable'

function Step([string] $text) { Write-Host "`n== $text" -ForegroundColor Cyan }

# Returns what the program prints. A program that fails ends this script.
function Invoke-Tool([string] $program, [string[]] $words) {
    $output = & $program @words
    if ($LASTEXITCODE -ne 0) { throw "$program $($words[0..1] -join ' ') ended with $LASTEXITCODE" }
    $output
}

function Invoke-Release([string[]] $words) {
    Push-Location $root
    try { Invoke-Tool cargo (@('run', '--quiet', '--locked', '-p', 'tasklumen-release', '--') + $words) }
    finally { Pop-Location }
}

# The commit of the tag. The tag of a release has a message, so it is an object of its own.
function Get-TagCommit {
    $object = (Invoke-Tool gh @('api', "repos/$Repository/git/ref/tags/$tag") | ConvertFrom-Json).object
    if ($object.type -eq 'tag') {
        $object = (Invoke-Tool gh @('api', "repos/$Repository/git/tags/$($object.sha)") | ConvertFrom-Json).object
    }
    if ($object.type -ne 'commit') { throw "$tag does not name a commit" }
    $object.sha
}

# The files of a release by name, or $null if there is no release with this tag.
function Get-Assets([string] $of) {
    $releases = Invoke-Tool gh @('release', 'list', '--repo', $Repository, '--limit', '200', '--json', 'tagName,isDraft')
    $found = $releases | ConvertFrom-Json | Where-Object tagName -EQ $of
    if (-not $found) { return $null }
    # GitHub would show any one of them.
    if (@($found).Count -gt 1) {
        throw "$(@($found).Count) releases have the tag $of. Delete the drafts that earlier attempts have left"
    }
    $release = Invoke-Tool gh @('release', 'view', $of, '--repo', $Repository, '--json', 'assets') | ConvertFrom-Json
    $assets = @{}
    foreach ($asset in $release.assets) { $assets[$asset.name] = $asset }
    @{ IsDraft = $found.isDraft; Assets = $assets }
}

# Whether a release has this file, and whole. GitHub says the SHA-256 of each one.
function Test-Asset($release, [IO.FileInfo] $file) {
    $release.Assets[$file.Name].digest -eq 'sha256:' + (Get-FileHash $file.FullName).Hash.ToLowerInvariant()
}

# release.json as copies get it now, or $null.
function Get-Published([string] $of) {
    $release = Get-Assets $of
    if (-not $release -or -not $release.Assets.ContainsKey('release.json')) { return $null }
    $to = Join-Path ([IO.Path]::GetTempPath()) "tasklumen-$([guid]::NewGuid()).json"
    try {
        Invoke-Tool gh @('release', 'download', $of, '--repo', $Repository, '--pattern', 'release.json', '--output', $to) | Out-Null
        @{ Hash = (Get-FileHash $to).Hash; Release = Get-Content $to -Raw | ConvertFrom-Json }
    } finally { Remove-Item $to -ErrorAction Ignore }
}

function Assert-Source([string] $commit) {
    $head = Invoke-Tool git @('-C', $root, 'rev-parse', 'HEAD')
    if ($head -ne $commit) { throw "this checkout is at $head, and $tag is $commit. Check out $tag first" }
    $changes = Invoke-Tool git @('-C', $root, 'status', '--porcelain')
    if ($changes) { throw "this checkout has changes:`n$($changes -join "`n")" }
}

$commit = Get-TagCommit
Assert-Source $commit
$place = Invoke-Tool gh @('api', "repos/$Repository/compare/main...$commit", '--jq', '.status')
if ($place -notin 'behind', 'identical') { throw "$commit is not on main" }
Write-Host "$tag is $commit"

if (-not $Publish) {
    if (Test-Path $Folder) { throw "$Folder exists already. Nothing is written over an earlier result" }
    $keyFile = (Resolve-Path $Key).Path
    $order = @{}
    foreach ($line in Get-Content (Join-Path $PSScriptRoot 'order.toml')) {
        if ($line -match '^(epoch|seq) = (\d+)$') { $order[$Matches[1]] = [uint64] $Matches[2] }
    }
    if ($order.Count -ne 2) { throw 'order.toml needs epoch and seq' }
    if ($Seq) {
        if ($Seq -le $order.seq) { throw "$Seq is not above $($order.seq), the number of this version" }
        $order.seq = $Seq
    }

    Step "The number $($order.epoch).$($order.seq) is new"
    foreach ($of in 'stable', 'beta') {
        $published = Get-Published $of
        if (-not $published) { Write-Host "$of has no release yet"; continue }
        $theirs = $published.Release
        Write-Host "$of has $($theirs.version), number $($theirs.epoch).$($theirs.seq)"
        if ($order.epoch -ne $theirs.epoch) {
            throw 'another epoch needs the recovery key: see "A key is lost or stolen" in README.md'
        }
        if ($order.seq -le $theirs.seq) { throw "$($order.seq) is not above $($theirs.seq)" }
    }

    Step 'Download what the workflow has built'
    New-Item -ItemType Directory $files, $built, $unchecked | Out-Null
    if ($Payloads) {
        foreach ($kind in $kinds) { Copy-Item (Join-Path $Payloads "$kind.bin") $built }
    } else {
        $runs = Invoke-Tool gh @('run', 'list', '--repo', $Repository, '--workflow', 'release.yml', '--commit', $commit,
            '--event', 'push', '--status', 'success', '--json', 'databaseId,headBranch')
        $run = @($runs | ConvertFrom-Json | Where-Object headBranch -EQ $tag)
        if ($run.Count -ne 1) { throw "$($run.Count) finished runs of the release workflow for $tag, and not one" }
        foreach ($arch in 'x64', 'arm64') {
            Invoke-Tool gh @('run', 'download', "$($run[0].databaseId)", '--repo', $Repository, '--name', "payload-$arch", '--dir', $built) | Out-Host
        }
    }
    Invoke-Tool gh @('release', 'download', $tag, '--repo', $Repository, '--dir', $files) | Out-Host

    Step 'Check that they come from there'
    $sums = @{}
    foreach ($line in Get-Content (Join-Path $files 'SHA256SUMS.txt')) {
        if ($line -notmatch '^([0-9a-f]{64})  (\S+)$') { throw "SHA256SUMS.txt: $line" }
        $sums[$Matches[2]] = $Matches[1]
    }
    $programs = @(Get-ChildItem $files -File | Where-Object Name -NotIn 'SHA256SUMS.txt', 'tasklumen-attestation.json')
    if (Compare-Object @($programs.Name) @($sums.Keys)) { throw 'SHA256SUMS.txt names other files than the release has' }
    foreach ($file in $programs) {
        if ((Get-FileHash $file.FullName).Hash -ne $sums[$file.Name]) { throw "$($file.Name) has another SHA-256" }
    }
    foreach ($file in $programs + @($kinds | ForEach-Object { Get-Item (Join-Path $built "$_.bin") })) {
        Invoke-Tool gh @('attestation', 'verify', $file.FullName, '--repo', $Repository,
            '--signer-workflow', "$Repository/.github/workflows/release.yml",
            '--source-ref', "refs/tags/$tag", '--source-digest', $commit, '--deny-self-hosted-runners') | Out-Null
        Write-Host "ok  $($file.Name)"
    }

    Step 'Sign'
    $words = @('draft', $json, '--version', $Version, '--epoch', "$($order.epoch)", '--seq', "$($order.seq)")
    foreach ($kind in $kinds) { $words += "--$kind", (Join-Path $built "$kind.bin") }
    Invoke-Release $words
    $signed = Invoke-Release @('sign', $json, $sig, '--key', $keyFile)
    Write-Host $signed
    # With another key no copy would accept the release.
    if ("$signed" -notlike '* is the release key') { throw 'this is not the release key of this source' }

    Step 'Make the packages, and check them as a copy of Tasklumen does'
    foreach ($kind in $kinds) { Invoke-Release @('package', $unchecked, $json, $sig, (Join-Path $built "$kind.bin")) | Out-Null }
    $check = @('check', $unchecked)
    $before = Get-Published $channel
    if ($before) {
        $of = Get-Channel $before.Release.version
        $end = "-$($before.Release.version)-x64-installed-$($before.Release.epoch).$($before.Release.seq).pkg"
        $name = (Get-Assets $of).Assets.Keys | Where-Object { $_.EndsWith($end) }
        if (-not $name) { throw "$of does not have the package of $($before.Release.version)" }
        Invoke-Tool gh @('release', 'download', $of, '--repo', $Repository, '--pattern', $name, '--dir', $Folder) | Out-Host
        $check += '--over', (Join-Path $Folder $name)
        Write-Host "A copy with $($before.Release.version) takes them if this passes:"
    }
    Invoke-Release $check | ForEach-Object { Write-Host "ok  $_" }
    # Only what has passed everything gets the name that -Publish looks for.
    Rename-Item $unchecked 'packages'

    Write-Host "`nNothing is published yet. Install and try the files in $files, then run this with -Publish."
    return
}

if (-not (Test-Path $packages)) { throw "the first step has not passed in $Folder" }
$made = @(Get-ChildItem $packages -File)
if ($made.Count -ne $kinds.Count) { throw "$packages has $($made.Count) packages and not $($kinds.Count)" }

Step 'Check everything again'
Invoke-Release @('check', $packages) | ForEach-Object { Write-Host "ok  $_" }
$ours = Get-Content $json -Raw | ConvertFrom-Json
if ($ours.version -ne $Version) { throw "$json is for $($ours.version)" }
$now = [ordered]@{}
foreach ($of in 'stable', 'beta') {
    $published = Get-Published $of
    if ($published) { $now[$of] = $published }
}
$highest = (@($now.Values | ForEach-Object { $_.Release.seq }) + $ours.seq | Measure-Object -Maximum).Maximum
$again = "Sign this version again into a new folder, with -Seq $($highest + 1) -Payloads '$built'"
# An older version can have the higher number, if it was signed again after the newer one. No number
# helps it, so this comes first.
if ($now[$channel]) {
    $newest = $now[$channel].Release.version
    if ([semver] $newest -gt [semver] $Version) { throw "$channel has $newest already, which is newer than $Version" }
}
# A copy remembers one number for both channels, and refuses another release.json with the same one.
foreach ($of in $now.Keys) {
    $theirs = $now[$of].Release
    $number = "$($theirs.epoch).$($theirs.seq)"
    if ($theirs.epoch -ne $ours.epoch) {
        throw "$of has the number $number. For another epoch see `"A key is lost or stolen`" in README.md"
    }
    if ($theirs.seq -gt $ours.seq) { throw "$of has the number $number already. $again" }
    if ($theirs.seq -eq $ours.seq -and $now[$of].Hash -ne (Get-FileHash $json).Hash) {
        throw "$of has another release.json with the number $number. $again"
    }
}
if ($now['beta']) {
    $newest = $now['beta'].Release.version
    if ([semver] $newest -gt [semver] $Version) {
        $channels = @('stable')
        Write-Host "beta keeps $newest, which is newer than $Version. Right after this it needs a new" -ForegroundColor Yellow
        Write-Host 'signature of its own: see "Every 60 days" in README.md' -ForegroundColor Yellow
    }
}
foreach ($of in $channels) {
    if (-not (Get-Assets $of)) { throw "there is no release with the tag $of. README.md says how to make it" }
}
# A package holds the release.json with which it was made, so one of an earlier attempt is another file.
$there = Get-Assets $channel
foreach ($file in $made) {
    if ($there.Assets.ContainsKey($file.Name) -and -not (Test-Asset $there $file)) {
        throw "$channel has another file with the name $($file.Name). If its upload broke off, delete it there and run this again. Otherwise: $again"
    }
}
# The draft could have changed since the files were tried.
$release = Get-Assets $tag
if (-not $release) { throw "there is no release $tag" }
$tried = @(Get-ChildItem $files -File)
foreach ($file in $tried) {
    if (-not (Test-Asset $release $file)) { throw "$($file.Name) is not the file that was tried" }
}
if ($release.Assets.Count -ne $tried.Count) { throw "$tag has other files than $files" }

if ($release.IsDraft) {
    Step "Publish $tag"
    $words = @('release', 'edit', $tag, '--repo', $Repository, '--draft=false')
    # The links in README.md and on the website lead to the latest release, and that is never a beta.
    if ($channel -eq 'stable') { $words += '--latest' }
    Invoke-Tool gh $words | Out-Host
    if ($channel -eq 'stable') {
        $latest = Invoke-Tool gh @('api', "repos/$Repository/releases/latest", '--jq', '.tag_name')
        if ($latest -ne $tag) { throw "a link to the latest release leads to $latest and not to $tag" }
    }
}

Step "The packages, to $channel"
foreach ($file in $made) {
    if ($there.Assets.ContainsKey($file.Name)) { Write-Host "there already: $($file.Name)"; continue }
    Invoke-Tool gh @('release', 'upload', $channel, $file.FullName, '--repo', $Repository) | Out-Host
}
# No copy looks for them before release.json is there.
$there = Get-Assets $channel
foreach ($file in $made) {
    if (-not (Test-Asset $there $file)) {
        throw "$channel does not have $($file.Name) as it was made. Delete it there and run this again"
    }
}

foreach ($of in $channels) {
    Step "release.json and release.sig, to $of"
    Invoke-Tool gh @('release', 'upload', $of, $json, $sig, '--repo', $Repository, '--clobber') | Out-Host
    if ((Get-Published $of).Hash -ne (Get-FileHash $json).Hash) { throw "$of does not have this release.json" }
    if (-not (Test-Asset (Get-Assets $of) $sig)) { throw "$of does not have this release.sig" }
}
Write-Host "`nPublished. Now ask for updates in a copy with an older version."
