# Installs StoryLoom without questions, opens a book with the command that a double click on a
# .loom file runs, and removes it again.
#
#     packaging\windows\smoke-setup.ps1 <StoryLoom-windows-x64-setup.exe>
param([Parameter(Mandatory)][string]$Setup)
$ErrorActionPreference = "Stop"
$quiet = "/VERYSILENT /SUPPRESSMSGBOXES /NORESTART"
$classes = "HKCU:\Software\Classes"

$ran = Start-Process $Setup $quiet -PassThru -Wait
if ($ran.ExitCode -ne 0) { throw "The setup ended with $($ran.ExitCode)" }
$kind = (Get-Item "$classes\.loom").GetValue("")
$command = (Get-Item "$classes\$kind\shell\open\command").GetValue("")
if ($command -notmatch '^"([^"]+)" "%1"$') { throw "A double click runs: $command" }
$program = $Matches[1]
Write-Host "installed: $program"
& "$PSScriptRoot\smoke.ps1" $program

$ran = Start-Process (Join-Path (Split-Path $program) "unins000.exe") $quiet -PassThru -Wait
if ($ran.ExitCode -ne 0) { throw "Removing ended with $($ran.ExitCode)" }
$dictionaries = Join-Path (Split-Path $program) "dictionaries"
if ((Test-Path $program) -or (Test-Path $dictionaries) -or (Test-Path "$classes\$kind")) { throw "StoryLoom is still there after removing it" }
Write-Host "removed"
