# Starts StoryLoom with a long novel, as a double click on the file does, and checks that it opens
# it, finds its dictionaries and keeps running.
#
#     packaging\windows\smoke.ps1 <StoryLoom.exe>
param([Parameter(Mandatory)][string]$Program)
$ErrorActionPreference = "Stop"
$work = Join-Path ([IO.Path]::GetTempPath()) "storyloom-smoke-$PID"
New-Item -ItemType Directory $work | Out-Null
$env:STORYLOOM_DATA = "$work\data"
$env:STORYLOOM_CHECK = "$work\dictionaries.txt"
$settings = "$work\data\settings.json"
python "$PSScriptRoot\..\long-book.py" "$work\Uzun Roman.loom"

$app = Start-Process $Program "`"$work\Uzun Roman.loom`"" -PassThru -RedirectStandardError "$work\errors.txt"
try {
    $open = $false
    foreach ($i in 1..60) {
        if ($app.HasExited) { break }
        $open = (Test-Path $settings) -and (Get-Content -Raw -Encoding utf8 $settings).Contains("Uzun Roman.loom")
        if ($open) { break }
        Start-Sleep -Milliseconds 500
    }
    if ($open) { Start-Sleep 2 }
    if (-not $open -or $app.HasExited) {
        Get-Content "$work\errors.txt" | Write-Host
        Get-WinEvent -MaxEvents 5 -FilterHashtable @{ LogName = "Application"; Level = 2 } -ErrorAction Ignore |
            Format-List TimeCreated, Message | Out-String | Write-Host
        throw "StoryLoom has not opened the book. Ended: $($app.HasExited)"
    }
    $app.Refresh()
    Write-Host "opened: Uzun Roman"
    python "$PSScriptRoot\..\dictionaries.py" $env:STORYLOOM_CHECK
    if ($LASTEXITCODE -ne 0) { throw "The dictionaries are missing or damaged." }
    Write-Host ("resident: {0:n0} MB, private: {1:n0} MB" -f ($app.WorkingSet64 / 1MB), ($app.PrivateMemorySize64 / 1MB))
} finally {
    if (-not $app.HasExited) { $app.Kill(); $app.WaitForExit() }
    Remove-Item -Recurse -Force $work -ErrorAction Ignore
}
