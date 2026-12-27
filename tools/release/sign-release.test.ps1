# Runs sign-release.ps1 against a pretended GitHub in a temporary folder: no key, no compiler, no network.
#
# The functions git, gh and cargo below stand for the programs: PowerShell takes a function first. So this
# tests neither `tasklumen-release`, which has tests of its own, nor what GitHub really answers.
param([string] $Script = (Join-Path $PSScriptRoot 'sign-release.ps1'))
$ErrorActionPreference = 'Stop'

$hub = Join-Path ([IO.Path]::GetTempPath()) "tasklumen-hub-$([guid]::NewGuid())"
$releases, $run, $out = 'releases', 'run', 'out' |
    ForEach-Object { (New-Item -ItemType Directory (Join-Path $hub $_)).FullName }
$key = Join-Path $hub 'release.key'
Set-Content $key 'release'
Set-Content (Join-Path $hub 'stranger.key') 'stranger'

# What the pretended programs answer. A test changes one of these, and Restore-Hub takes it back.
$normal = @{
    Commit = 'c' * 40
    Head = 'c' * 40
    Changes = $null
    Place = 'behind'
    Twice = $null       # A tag that two releases have.
    NoDigest = $null    # A file without a SHA-256 on GitHub: its upload broke off.
    Damage = $null      # A file that arrives damaged.
    KeepLatest = $false
}
$state = $normal + @{ Releases = $releases; Run = $run; Tag = ''; Latest = ''; Attested = @() }
$state.Did = [Collections.Generic.List[string]]::new()
$global:hubState = $state

function global:git {
    $global:LASTEXITCODE = 0
    if ($args -contains 'rev-parse') { $global:hubState.Head } else { $global:hubState.Changes }
}

# `cargo run -p tasklumen-release`: the same words and names of files, and no real signature.
function global:cargo {
    $global:LASTEXITCODE = 0
    $words = $args[([array]::IndexOf($args, '--') + 1)..($args.Count - 1)]
    $value = @{}
    for ($i = 1; $i -lt $words.Count - 1; $i++) {
        if ($words[$i] -like '--*') { $value[$words[$i]] = $words[$i + 1] }
    }
    switch ($words[0]) {
        'draft' {
            @{
                version = $value['--version']
                epoch = [uint64] $value['--epoch']
                seq = [uint64] $value['--seq']
                # Two drafts are never the same file.
                published = [guid]::NewGuid()
            } | ConvertTo-Json | Set-Content $words[1]
        }
        'sign' {
            Set-Content $words[2] "signature of $((Get-FileHash $words[1]).Hash)"
            $kind = if ((Get-Content $value['--key']) -eq 'release') { 'the release key' } else { 'unknown' }
            "$($value['--key']) is $kind"
        }
        'package' {
            $release = Get-Content $words[2] -Raw | ConvertFrom-Json
            $kind = [IO.Path]::GetFileNameWithoutExtension($words[4])
            $name = "tasklumen-$($release.version)-$kind-$($release.epoch).$($release.seq).pkg"
            Get-Content $words[2], $words[3], $words[4] | Set-Content (Join-Path $words[1] $name)
        }
        'check' { (Get-ChildItem $words[1]).Name }
        default { throw "cargo $args" }
    }
}

function global:gh {
    $words = @($args)
    $state = $global:hubState
    $global:LASTEXITCODE = 0
    function Get-Word([string] $name) {
        $i = [array]::IndexOf($words, $name)
        if ($i -ge 0) { $words[$i + 1] }
    }
    $release = Join-Path $state.Releases "$($words[2])"
    switch -Wildcard ("$($words[0]) $($words[1])") {
        'api *git/ref/tags/*' { return '{"object":{"type":"tag","sha":"tagobject"}}' }
        'api *git/tags/tagobject' {
            return @{ object = @{ type = 'commit'; sha = $state.Commit } } | ConvertTo-Json
        }
        'api *compare/main...*' { return $state.Place }
        'api *releases/latest' { return $state.Latest }
        'release list' {
            $tags = @((Get-ChildItem $state.Releases -Directory).Name) + $state.Twice | Where-Object { $_ }
            return ConvertTo-Json @($tags | ForEach-Object {
                @{ tagName = $_; isDraft = Test-Path (Join-Path $state.Releases "$_.draft") }
            })
        }
        'release view' {
            $assets = Get-ChildItem $release -File | ForEach-Object {
                $digest = "sha256:$((Get-FileHash $_.FullName).Hash.ToLowerInvariant())"
                @{ name = $_.Name; digest = if ($_.Name -ne $state.NoDigest) { $digest } else { '' } }
            }
            return @{ assets = @($assets) } | ConvertTo-Json -Depth 4
        }
        'release download' {
            $pattern = (Get-Word '--pattern') ?? '*'
            Copy-Item (Join-Path $release $pattern) ((Get-Word '--output') ?? (Get-Word '--dir'))
            return
        }
        'release upload' {
            foreach ($file in $words[3..($words.Count - 1)] | Where-Object { Test-Path $_ -PathType Leaf }) {
                $name = Split-Path $file -Leaf
                $to = Join-Path $release $name
                if ((Test-Path $to) -and $words -notcontains '--clobber') {
                    $global:LASTEXITCODE = 1
                    return
                }
                Copy-Item $file $to -Force
                if ($name -eq $state.Damage) { Add-Content $to 'x' }
                $state.Did.Add("$($words[2]) $name")
            }
            return
        }
        'release edit' {
            Remove-Item "$release.draft"
            if ($words -contains '--latest' -and -not $state.KeepLatest) { $state.Latest = $words[2] }
            $state.Did.Add("published $($words[2])")
            return
        }
        'run list' { return ConvertTo-Json @(@{ databaseId = 7; headBranch = $state.Tag }) }
        'run download' {
            $arch = (Get-Word '--name') -replace '^payload-'
            Copy-Item (Join-Path $state.Run "$arch-*.bin") (Get-Word '--dir')
            return
        }
        'attestation verify' {
            if ((Get-FileHash $words[2]).Hash -notin $state.Attested) { $global:LASTEXITCODE = 1 }
            return
        }
        default { throw "gh $words" }
    }
}

# What the workflow has made for a tag: a draft, and the payloads as artifacts of its run.
function New-Draft([string] $version) {
    $folder = (New-Item -ItemType Directory "$releases/v$version").FullName
    Set-Content "$folder.draft" ''
    $names = 'tasklumen-setup-x64.exe', 'tasklumen-setup-arm64.exe', 'tasklumen-portable-x64.zip',
        'tasklumen-portable-arm64.zip'
    foreach ($name in $names) { Set-Content "$folder/$name" "$name $version" }
    $names | ForEach-Object { "$((Get-FileHash "$folder/$_").Hash.ToLowerInvariant())  $_" } |
        Set-Content "$folder/SHA256SUMS.txt"
    Set-Content "$folder/tasklumen-attestation.json" '{}'
    foreach ($kind in 'x64-installed', 'x64-portable', 'arm64-installed', 'arm64-portable') {
        Set-Content "$run/$kind.bin" "$kind $version"
    }
    $files = @($names | ForEach-Object { "$folder/$_" }) + @((Get-ChildItem $run).FullName)
    $state.Attested += @($files | ForEach-Object { (Get-FileHash $_).Hash })
    $state.Tag = "v$version"
}

# GitHub as it is now, and back to it.
function Save-Hub {
    if (Test-Path "$hub/kept") { Remove-Item "$hub/kept" -Recurse -Force }
    Copy-Item $releases "$hub/kept" -Recurse
    $script:latest = $state.Latest
}
function Restore-Hub {
    Remove-Item $releases -Recurse -Force
    Copy-Item "$hub/kept" $releases -Recurse
    foreach ($name in $normal.Keys) { $state[$name] = $normal[$name] }
    $state.Latest = $script:latest
}

$bad = 0
function Say([bool] $ok, [string] $what, [string] $text) {
    if ($ok) { Write-Host "ok    $what" } else { $script:bad++; Write-Host "FAIL  $what  -> $text" }
}
# Returns the first line of the error, or nothing. What the script printed is in $said.
function Invoke-Script([hashtable] $words) {
    $state.Did.Clear()
    $script:said = ''
    try { $script:said = & $Script @words *>&1 | Out-String } catch { "$_".Split("`n")[0] }
}
function Works([string] $what, [hashtable] $words) {
    $e = Invoke-Script $words
    Say (-not $e) $what $e
    Save-Hub
}
# Whoever refuses must have left GitHub alone, unless it can be seen only afterwards.
function Refuses([string] $what, [string] $like, [hashtable] $words, [switch] $Afterwards) {
    $e = Invoke-Script $words
    $alone = $Afterwards -or $state.Did.Count -eq 0
    Say ($e -like $like -and $alone) "refuses $what" "$e; done on GitHub: $($state.Did -join ', ')"
    Restore-Hub
}
# The words for each step. The folders have the names of the numbers.
function Sign([string] $version, [string] $folder, [uint64] $seq, [string] $payloadsOf) {
    $words = @{ Version = $version; Folder = "$out/$folder"; Key = $key }
    if ($seq) { $words.Seq = $seq }
    if ($payloadsOf) { $words.Payloads = "$out/$payloadsOf/payloads" }
    $words
}
function Publish([string] $version, [string] $folder) {
    @{ Version = $version; Folder = "$out/$folder"; Publish = $true }
}
function Test-Now([string] $what, [string] $stable, [string] $beta) {
    $now = foreach ($of in 'stable', 'beta') {
        $release = Get-Content "$releases/$of/release.json" -Raw | ConvertFrom-Json
        "$($release.version) $($release.seq)"
    }
    Say ($now[0] -eq $stable -and $now[1] -eq $beta) $what "stable $($now[0]), beta $($now[1])"
}

try {
    Write-Host '== The first step'
    New-Draft '1.0.0'
    Save-Hub
    $zip = "$releases/v1.0.0/tasklumen-portable-x64.zip"
    $state.Head = 'd' * 40
    Refuses 'another commit than the one of the tag' 'this checkout is at*' (Sign '1.0.0' 'no')
    foreach ($place in 'ahead', 'diverged') {
        $state.Place = $place
        Refuses "a commit that is $place" '*is not on main' (Sign '1.0.0' 'no')
    }
    $state.Changes = ' M x'
    Refuses 'a checkout with changes' 'this checkout has changes*' (Sign '1.0.0' 'no')
    $words = Sign '1.0.0' 'stranger'
    $words.Key = "$hub/stranger.key"
    Refuses 'another key' 'this is not the release key*' $words
    $all = $state.Attested
    $state.Attested = $all[0..($all.Count - 2)]
    Refuses 'a payload without provenance' 'gh attestation verify ended*' (Sign '1.0.0' 'no-provenance')
    $state.Attested = $all
    Add-Content $zip 'x'
    Refuses 'a file that does not fit the checksums' '*has another SHA-256' (Sign '1.0.0' 'damaged')
    Works 'signs 1.0.0' (Sign '1.0.0' '1')
    Say ($state.Did.Count -eq 0) 'and changes nothing on GitHub' "$($state.Did)"
    Refuses 'to write over an earlier result' '*exists already*' (Sign '1.0.0' '1')

    Write-Host '== The second step'
    Refuses 'to publish without the channels' 'there is no release with the tag*' (Publish '1.0.0' '1')
    New-Item -ItemType Directory "$releases/stable", "$releases/beta" | Out-Null
    $state.Latest = 'v0.9.0'
    Save-Hub
    Refuses 'a first step that failed' 'the first step has not passed*' (Publish '1.0.0' 'stranger')
    Add-Content $zip 'x'
    Refuses 'a draft that has changed since' '*is not the file that was tried' (Publish '1.0.0' '1')
    $state.KeepLatest = $true
    Refuses 'to go on if the latest release is another one' `
        'a link to the latest release leads to v0.9.0*' (Publish '1.0.0' '1') -Afterwards
    Works 'publishes 1.0.0' (Publish '1.0.0' '1')
    $steps = @($state.Did | ForEach-Object { $_ -replace ' .*\.pkg$', ' package' } | Get-Unique) -join ', '
    $right = 'published v1.0.0, stable package, stable release.json, stable release.sig, ' +
        'beta release.json, beta release.sig'
    Say ($steps -eq $right) 'in the right order' $steps
    Say ($state.Latest -eq 'v1.0.0' -and -not (Test-Path "$releases/v1.0.0.draft")) 'it is the latest release'
    Say (@(Get-ChildItem "$releases/*/*.pkg").Count -eq 4) 'the four packages are only in stable'

    Write-Host '== The same version again'
    Refuses 'a number that is used' '1 is not above 1' (Sign '1.0.0' 'no')
    Works 'signs 1.0.0 again with the kept payloads' (Sign '1.0.0' '2' 2 '1')
    Works 'and publishes it' (Publish '1.0.0' '2')
    Test-Now 'both channels have it' '1.0.0 2' '1.0.0 2'
    Works 'takes the same folder once more' (Publish '1.0.0' '2')
    Say (-not ($state.Did -like '*.pkg')) 'and uploads no package twice' "$($state.Did)"

    Write-Host '== Two results with one number, and uploads that break'
    Works 'signs 1.0.0 with 3' (Sign '1.0.0' '3' 3 '1')
    Works 'and once more' (Sign '1.0.0' '3-again' 3 '1')
    $package = @(Get-ChildItem "$out/3/packages")[0]
    Copy-Item $package.FullName "$releases/stable"
    Refuses 'a package of an earlier attempt with the same name' `
        'stable has another file with the name *-Seq 4 -Payloads*' (Publish '1.0.0' '3-again')
    Copy-Item $package.FullName "$releases/stable"
    $state.NoDigest = $package.Name
    Refuses 'a package whose upload broke off, and says that it can go' `
        'stable has another file with the name *delete it there and run this again*' (Publish '1.0.0' '3')
    $state.Twice = 'stable'
    Refuses 'two releases with one tag' '2 releases have the tag stable*' (Publish '1.0.0' '3')
    $state.Damage = $package.Name
    $e = Invoke-Script (Publish '1.0.0' '3')
    Say ($e -like 'stable does not have * as it was made*') 'sees a package that arrived damaged' $e
    Test-Now 'and no release.json names it' '1.0.0 2' '1.0.0 2'
    Restore-Hub
    $state.Damage = 'release.sig'
    Refuses 'a release.sig that arrived damaged' 'stable does not have this release.sig' `
        (Publish '1.0.0' '3') -Afterwards
    Works 'publishes the first one with 3' (Publish '1.0.0' '3')
    Refuses 'the second one with 3' 'stable has another release.json with the number 1.3. *-Seq 4 *' `
        (Publish '1.0.0' '3-again')
    Refuses 'a lower number' 'stable has the number 1.3 already. *-Seq 4 *' (Publish '1.0.0' '2')

    Write-Host '== A beta beside a stable version'
    Works 'signs 1.0.0 with 4' (Sign '1.0.0' '4' 4 '1')
    New-Draft '1.1.0-beta.1'
    Works 'signs a beta with 4 too' (Sign '1.1.0-beta.1' '4-beta' 4)
    Works 'publishes 1.0.0' (Publish '1.0.0' '4')
    Refuses 'a beta with the number of a stable version' `
        'stable has another release.json with the number 1.4. *' (Publish '1.1.0-beta.1' '4-beta')
    Works 'signs the beta with 5' (Sign '1.1.0-beta.1' '5' 5)
    Works 'publishes it' (Publish '1.1.0-beta.1' '5')
    Test-Now 'only to beta' '1.0.0 4' '1.1.0-beta.1 5'
    Say ($state.Latest -eq 'v1.0.0') 'and it is not the latest release' $state.Latest
    Works 'signs 1.0.0 with 6' (Sign '1.0.0' '6' 6 '1')
    Works 'publishes it' (Publish '1.0.0' '6')
    Test-Now 'the newer beta stays in beta' '1.0.0 6' '1.1.0-beta.1 5'
    Say ($said -like '*beta keeps 1.1.0-beta.1, which is newer than 1.0.0*Every 60 days*') 'and it says so' $said
    Works 'signs the beta with 7' (Sign '1.1.0-beta.1' '7' 7 '5')
    Works 'publishes it' (Publish '1.1.0-beta.1' '7')
    Test-Now 'only to beta' '1.0.0 6' '1.1.0-beta.1 7'

    Write-Host '== An older version with a higher number'
    Works 'signs the beta with 9' (Sign '1.1.0-beta.1' '9' 9 '5')
    New-Draft '1.1.0'
    Works 'signs 1.1.0 with 8' (Sign '1.1.0' '8' 8)
    Works 'publishes 1.1.0' (Publish '1.1.0' '8')
    Test-Now 'to both channels' '1.1.0 8' '1.1.0 8'
    Refuses 'the beta over it' 'beta has 1.1.0 already, which is newer than 1.1.0-beta.1' `
        (Publish '1.1.0-beta.1' '9')
    New-Draft '1.1.1'
    Works 'signs 1.1.1 with 10' (Sign '1.1.1' '10' 10)
    Works 'signs 1.1.0 with 11' (Sign '1.1.0' '11' 11 '8')
    Works 'publishes 1.1.1' (Publish '1.1.1' '10')
    Refuses '1.1.0 over it' 'stable has 1.1.1 already, which is newer than 1.1.0' (Publish '1.1.0' '11')
} finally {
    Remove-Item $hub -Recurse -Force
    Remove-Item function:git, function:gh, function:cargo
    Remove-Variable hubState -Scope Global
}
Write-Host "`nfailures: $bad"
exit [int] ($bad -gt 0)
