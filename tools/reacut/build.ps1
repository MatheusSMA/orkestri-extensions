# Builds ReaCut (github.com/Xiangyu-CAS/ReaCut, MIT) for Windows x64 with Orkestri's theme change (patch.mjs)
# the way its .github/workflows/windows.yml builds the installer, but as electron-builder's unpacked app folder,
# packed as reacut-<version>-orkestri-windows-x64.zip with ReaCut.exe at the root of the zip. FFmpeg and
# FFprobe (resources\media-tools) are the ones of the official installer of that version, checked by
# sha256 and by ReaCut's own beforePack hook. Run by .github/workflows/build-reacut.yml; locally:
#   pwsh tools/reacut/build.ps1 -Version 0.9.1 -Source <checkout at v0.9.1> -Out <folder>
# Needs Node.js 24 x64 and 7-Zip's 7z.exe.
param(
    [Parameter(Mandatory = $true)] [string]$Version,
    [Parameter(Mandatory = $true)] [string]$Source,
    [Parameter(Mandatory = $true)] [string]$Out,
    # sha256 of ReaCut-<version>-x64-Setup.exe of the upstream release (also in its SHA256SUMS-windows.txt).
    [string]$SetupSha256 = '3ccda03a8445dc51a26892e835d42f746bcde7dda37f54998b61787e71d74a9b'
)
$ErrorActionPreference = 'Stop'
$ProgressPreference = 'SilentlyContinue'
function Invoke-Native([string]$What, [scriptblock]$Run) {
    & $Run
    if ($LASTEXITCODE) { throw "$What failed: $LASTEXITCODE" }
}
$Out = (New-Item -ItemType Directory -Force -Path $Out).FullName
Set-Location $Source
if ((node -p "require('./package.json').version") -ne $Version) { throw "the checkout is not ReaCut $Version" }

Invoke-Native 'check.mjs' { node "$PSScriptRoot\check.mjs" }
Invoke-Native 'patch.mjs' { node "$PSScriptRoot\patch.mjs" }
Invoke-Native 'npm ci' { npm ci }
Invoke-Native 'electron install' { node node_modules/electron/install.js }

# The official installer's media tools: its NSIS payload is a 7z archive 7-Zip finds inside the setup.
$work = Join-Path ([IO.Path]::GetTempPath()) "reacut-$Version"
Remove-Item -Recurse -Force $work -ErrorAction SilentlyContinue
New-Item -ItemType Directory -Force -Path $work | Out-Null
$setup = "$work\ReaCut-$Version-x64-Setup.exe"
Invoke-WebRequest "https://github.com/Xiangyu-CAS/ReaCut/releases/download/v$Version/ReaCut-$Version-x64-Setup.exe" -OutFile $setup
$hash = (Get-FileHash $setup -Algorithm SHA256).Hash.ToLower()
if ($hash -ne $SetupSha256) { throw "ReaCut-$Version-x64-Setup.exe sha256 $hash, expected $SetupSha256" }
Invoke-Native '7z x' { 7z x -t7z -y -bd "-o$work\x" $setup 'resources\media-tools' | Out-Null }
Remove-Item -Recurse -Force media-tools\win32-x64 -ErrorAction SilentlyContinue
New-Item -ItemType Directory -Force -Path media-tools | Out-Null
Move-Item "$work\x\resources\media-tools" media-tools\win32-x64

Invoke-Native 'npm run licenses' { npm run licenses }
Invoke-Native 'npm run build' { npm run build }
foreach ($built in 'dist-electron\main.cjs', 'dist-electron\preload.cjs') {
    if (-not (Select-String -Quiet -SimpleMatch 'orkestri-file' $built)) { throw "$built lacks Orkestri's theme" }
}
if (-not (Select-String -Quiet -SimpleMatch 'ORKESTRI_SCALE_FILE' 'dist-electron\main.cjs')) { throw "main.cjs lacks Orkestri's interface size" }
if (-not (Select-String -Quiet -SimpleMatch '--ok-' (Get-ChildItem dist\assets\*.css))) { throw "dist CSS lacks Orkestri's variables" }
if (-not (Select-String -Quiet -SimpleMatch 'orkestri-waiting' (Get-ChildItem dist\assets\*.js))) { throw "dist JS lacks Orkestri's result view" }
Invoke-Native 'electron-builder' { npx electron-builder --win dir --x64 --config.electronDist=node_modules/electron/dist --publish never }

$app = (Resolve-Path release\win-unpacked).Path
foreach ($f in 'ReaCut.exe', 'resources\app.asar', 'resources\media-tools\ffmpeg.exe', 'resources\media-tools\ffprobe.exe') {
    if (-not (Test-Path -LiteralPath "$app\$f")) { throw "win-unpacked lacks $f" }
}
$zip = "$Out\reacut-$Version-orkestri-windows-x64.zip"
Remove-Item -Force $zip -ErrorAction SilentlyContinue
Invoke-Native '7z a' { 7z a -tzip -mx=5 -bd $zip "$app\*" | Out-Null }
$item = Get-Item $zip
"$($item.Name) $($item.Length) $((Get-FileHash $zip -Algorithm SHA256).Hash.ToLower()) (ReaCut.exe at the root)"
