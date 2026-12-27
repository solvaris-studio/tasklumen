# Makes two invented releases, 1.0.0 and the 1.0.1 after it, with keys that exist only for this run.
# lifecycle.ps1 then updates a published beta to the first one, and that one with the package of the
# second. No real copy takes either of them, and neither takes a real release: their product is
# `tasklumen-test`.
#
# It writes other versions into Cargo.toml and Cargo.lock, so it runs only on the throwaway machines of
# GitHub.
#
# In the new folder -To:
#   first\   setup and the portable ZIP of 1.0.0, and what xtask makes beside them
#   second\  the same for 1.0.1
#   stable\  release.json, release.sig and the packages of 1.0.1, as copies look for them
param(
    [Parameter(Mandatory)] [ValidateSet('x64', 'arm64')] [string] $Arch,
    [Parameter(Mandatory)] [string] $To,
    # Where the copies look for a new version. Without it, where every copy looks, and there they find
    # nothing that they accept.
    [string] $Repository
)
$ErrorActionPreference = 'Stop'
$PSNativeCommandUseErrorActionPreference = $false
if ($env:GITHUB_ACTIONS -ne 'true') { throw 'this changes the source: only on the machines of GitHub' }
if ($Repository -and $Repository -notmatch '^https://github\.com/[\w-]+/[\w.-]+$') {
    throw "not a repository on GitHub: $Repository"
}
Set-Location (Split-Path (Split-Path $PSScriptRoot))

function Invoke-Cargo {
    cargo @args
    if ($LASTEXITCODE -ne 0) { throw "cargo $($args[0..3] -join ' ') ended with $LASTEXITCODE" }
}
function Invoke-Release { Invoke-Cargo run --quiet --locked -p tasklumen-release '--' @args }

function Set-Source([string] $name, [string] $value) {
    $text = [IO.File]::ReadAllText("$PWD\Cargo.toml")
    $line = [regex] "(?m)^$name = `".*`"(?=\r?`$)"
    if ($line.Matches($text).Count -ne 1) { throw "Cargo.toml does not have one line for $name" }
    [IO.File]::WriteAllText("$PWD\Cargo.toml", $line.Replace($text, "$name = `"$value`""))
}

New-Item -ItemType Directory $To | Out-Null
$To = (Resolve-Path $To).Path
$secrets = Join-Path ([IO.Path]::GetTempPath()) "keys-$([guid]::NewGuid())"
New-Item -ItemType Directory $secrets | Out-Null
try {
    # The public halves go into every program that is built from here on, also into the tool that signs.
    $public = foreach ($name in 'release', 'recovery') { Invoke-Release new-key "$secrets\$name.key" }
    $env:TASKLUMEN_TEST_KEYS = $public -join ' '
    if ($env:TASKLUMEN_TEST_KEYS -notmatch '^[0-9a-f]{64} [0-9a-f]{64}$') { throw 'new-key printed something else' }

    if ($Repository) { Set-Source repository $Repository }
    $env:TASKLUMEN_EPOCH = 1
    $env:TASKLUMEN_SEQ = 0
    foreach ($release in @{ Folder = 'first'; Version = '1.0.0' }, @{ Folder = 'second'; Version = '1.0.1' }) {
        $env:TASKLUMEN_SEQ = 1 + $env:TASKLUMEN_SEQ
        Write-Host "`n== $($release.Version), number $env:TASKLUMEN_EPOCH.$env:TASKLUMEN_SEQ"
        Set-Source version $release.Version
        Invoke-Cargo update --workspace
        $made = Join-Path $To $release.Folder
        Invoke-Cargo xtask package --quick --arch $Arch --out $made
        $json, $sig = "$made\release.json", "$made\release.sig"
        $payloads = 'installed', 'portable' | ForEach-Object { "$made\$Arch-$_.bin" }
        Invoke-Release draft $json --version $release.Version --epoch $env:TASKLUMEN_EPOCH --seq $env:TASKLUMEN_SEQ `
            "--$Arch-installed" $payloads[0] "--$Arch-portable" $payloads[1]
        Invoke-Release sign $json $sig --key "$secrets\release.key"
        New-Item -ItemType Directory "$made\packages" | Out-Null
        foreach ($payload in $payloads) { Invoke-Release package "$made\packages" $json $sig $payload }
    }
} finally {
    Remove-Item $secrets -Recurse -Force
}

Write-Host "`n== What a copy says to the second one"
$installed = Get-ChildItem "$To\first\packages" -Filter "*-$Arch-installed-*.pkg"
Invoke-Release check "$To\second\packages" --over $installed.FullName
$stable = New-Item -ItemType Directory "$To\stable"
Copy-Item "$To\second\release.json", "$To\second\release.sig", "$To\second\packages\*.pkg" $stable
