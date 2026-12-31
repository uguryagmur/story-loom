# Builds StoryLoom for Windows: an installer that also connects .loom files, and a .zip with
# the program, which runs from any folder. The website links to their names, so they have no
# version. Needs Inno Setup 6.3 or later.
#
#     packaging\windows\package.ps1 [folder]     the folder is target\packages if none is given
param([string]$Out = "target\packages")
$ErrorActionPreference = "Stop"
$PSNativeCommandUseErrorActionPreference = $true
Set-Location "$PSScriptRoot\..\.."
$root = (Get-Location).Path
$target = "x86_64-pc-windows-msvc"
$version = (Select-String -Path Cargo.toml -Pattern '^version = "(.*)"').Matches[0].Groups[1].Value
New-Item -ItemType Directory -Force $Out | Out-Null
$Out = (Resolve-Path $Out).Path

# With its own C library the program runs without the Visual C++ Redistributable.
$env:RUSTFLAGS = "-C target-feature=+crt-static"
cargo build --release --locked -p storyloom --target $target
$build = if ($env:CARGO_TARGET_DIR) { $env:CARGO_TARGET_DIR } else { "target" }
$program = "$build\$target\release\storyloom.exe"
$info = (Get-Item $program).VersionInfo
if ($info.ProductName -ne "StoryLoom") { throw "The program has no version information." }

$files = Join-Path ([IO.Path]::GetTempPath()) "StoryLoom-$version"
if (Test-Path $files) { Remove-Item -Recurse -Force $files }
New-Item -ItemType Directory $files | Out-Null
Copy-Item $program "$files\StoryLoom.exe"
Copy-Item -Recurse assets\dictionaries "$files\dictionaries"
python packaging\licences.py "$files\Licences" $target
Compress-Archive -Force -Path $files -DestinationPath "$Out\StoryLoom-windows-x64.zip"

$inno = @("${env:ProgramFiles(x86)}\Inno Setup 6\ISCC.exe", "$env:LOCALAPPDATA\Programs\Inno Setup 6\ISCC.exe")
$iscc = $inno | Where-Object { Test-Path $_ } | Select-Object -First 1
if (-not $iscc) { throw "Inno Setup 6 is missing, see https://jrsoftware.org/isinfo.php" }
& $iscc /Qp "/DVersion=$version" "/DRoot=$root" "/DFiles=$files" "/DOut=$Out" packaging\windows\storyloom.iss
Remove-Item -Recurse -Force $files
Get-ChildItem $Out
