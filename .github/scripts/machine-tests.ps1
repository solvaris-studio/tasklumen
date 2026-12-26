# Runs every test that changes the PC, one at a time, and fails if one of them did not run. They
# need a throwaway machine of GitHub and administrator rights: see `only_on_a_disposable_machine` in
# crates/ipc/src/win/testing.rs.
$ErrorActionPreference = 'Stop'

# What must run, out of the source: a test that is marked and that cargo does not find is a mistake.
$mark = '(?m)^\s*#\[ignore = "changes the PC"\]\s*(?:#\[.*\]\s*)*fn (\w+)'
$there = @(Get-ChildItem apps, crates -Recurse -Filter *.rs | ForEach-Object {
    [regex]::Matches((Get-Content $_ -Raw), $mark) | ForEach-Object { $_.Groups[1].Value }
})

# The name leaves out what is only a part of other tests and waits for them.
$packages = 'tasklumen-ipc', 'tasklumen-service', 'tasklumen-elevate', 'tasklumen-setup', 'tasklumen'
$words = @($packages | ForEach-Object { '-p', $_ })
cargo test @words --locked --no-fail-fast -- --ignored machine_ --test-threads=1 --show-output |
    Tee-Object -Variable lines | Out-Host
$code = $LASTEXITCODE

# Out of the lists at the end of each program: a program that a test starts can write into the line of
# that test.
$list = ''
$passed = @(foreach ($line in $lines) {
    if ($line -match '^(successes|failures):$') { $list = $Matches[1] }
    elseif ($list -eq 'successes' -and $line -match '^    (?:\w+::)*(machine_\w+)$') { $Matches[1] }
})
$missing = @($there | Where-Object { $_ -notin $passed })
# Which way an approval went: whether somebody sits in front of this machine.
$lines | Where-Object { $_ -match '^approval: ' } | Group-Object -NoElement | Format-Table Count, Name -AutoSize | Out-Host
$summary = "$($passed.Count) of $($there.Count) tests that change the PC have passed"
if ($missing) { $summary += ". Not: $($missing -join ', ')" }
Write-Host $summary
if ($env:GITHUB_STEP_SUMMARY) { Add-Content $env:GITHUB_STEP_SUMMARY $summary }
if ($code -ne 0 -or $missing -or $there.Count -eq 0) { exit 1 }
