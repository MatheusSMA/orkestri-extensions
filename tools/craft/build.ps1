# Builds one ArtCraft app (github.com/storytold, MIT OR Apache-2.0) for Windows x64 with Orkestri's theme
# change (patch.ps1), the way the app's packaging/windows/package.ps1 builds its release, and packs it as
# <app>-<version>-orkestri-windows-x64-portable.zip: the app's official portable zip of that version (same
# folders, licences and portable marker) with its two programs replaced by these. Run by
# .github/workflows/build-craft.yml; locally:
#   pwsh tools/craft/build.ps1 -App figcraft -Version 0.20.0 -Source <checkout at v0.20.0> -Out <folder>
# Needs Rust stable with the x86_64-pc-windows-msvc target, and CRAFT_FONTS_DIR (storytold/craft-fonts at
# the ref the app's release workflow pins) as the official build.
param(
    [Parameter(Mandatory = $true)] [string]$App,
    [Parameter(Mandatory = $true)] [string]$Version,
    [Parameter(Mandatory = $true)] [string]$Source,
    [Parameter(Mandatory = $true)] [string]$Out,
    # Extra cargo arguments of the app's package.ps1, e.g. '--features heif'.
    [string]$Features = ''
)
$ErrorActionPreference = 'Stop'
$ProgressPreference = 'SilentlyContinue'
$Out = (New-Item -ItemType Directory -Force -Path $Out).FullName
$Target = 'x86_64-pc-windows-msvc'
Set-Location $Source

& "$PSScriptRoot\patch.ps1" -App $App

# As package.ps1 and the release workflow: version, commit and date of the build, the stable channel, the
# icon and VERSIONINFO required, and the C runtime linked statically (no VC++ redistributable).
$prefix = $App.ToUpperInvariant()
[Environment]::SetEnvironmentVariable("${prefix}_VERSION", $Version)
[Environment]::SetEnvironmentVariable("${prefix}_BUILD_SHA", (git rev-parse HEAD))
[Environment]::SetEnvironmentVariable("${prefix}_BUILD_DATE", (Get-Date).ToUniversalTime().ToString('yyyy-MM-dd'))
[Environment]::SetEnvironmentVariable("${prefix}_BUILD_CHANNEL", 'stable')
[Environment]::SetEnvironmentVariable("${prefix}_REQUIRE_WINRES", '1')
$env:CARGO_TARGET_X86_64_PC_WINDOWS_MSVC_RUSTFLAGS = '-C target-feature=+crt-static'
$extra = @($Features -split ' ' | Where-Object { $_ })
cargo build --release --locked -p $App -p "$App-cli" @extra --target $Target
if ($LASTEXITCODE) { throw "cargo build failed: $LASTEXITCODE" }
$bin = (Resolve-Path "target\$Target\release").Path
& "$bin\$App-cli.exe" --version | Out-Host
if ($LASTEXITCODE) { throw "$App-cli --version failed: $LASTEXITCODE" }

# The official portable zip, its programs swapped for these.
$work = Join-Path ([IO.Path]::GetTempPath()) "craft-$App-$Version"
Remove-Item -Recurse -Force $work -ErrorAction SilentlyContinue
$official = "$App-$Version-windows-x64-portable.zip"
New-Item -ItemType Directory -Force -Path "$work\x" | Out-Null
Invoke-WebRequest "https://github.com/storytold/$App/releases/download/v$Version/$official" -OutFile "$work\$official"
Expand-Archive "$work\$official" -DestinationPath "$work\x"
foreach ($exe in "$App.exe", "$App-cli.exe") {
    $found = @(Get-ChildItem -Recurse -File -LiteralPath "$work\x" -Filter $exe)
    if ($found.Count -ne 1) { throw "$official holds $($found.Count) copies of $exe, expected 1" }
    Copy-Item -Force "$bin\$exe" $found[0].FullName
}
$top = @(Get-ChildItem -LiteralPath "$work\x")
$zip = "$Out\$App-$Version-orkestri-windows-x64-portable.zip"
Remove-Item -Force $zip -ErrorAction SilentlyContinue
if ($top.Count -eq 1 -and $top[0].PSIsContainer) {
    Compress-Archive -Path $top[0].FullName -DestinationPath $zip
    $layout = "wrapped in $($top[0].Name)/"
} else {
    Compress-Archive -Path "$work\x\*" -DestinationPath $zip
    $layout = 'files at the root'
}
$item = Get-Item $zip
"$($item.Name) $($item.Length) $((Get-FileHash $zip -Algorithm SHA256).Hash.ToLower()) ($layout)"
