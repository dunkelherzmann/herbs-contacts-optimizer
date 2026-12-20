# Builds Herb's Contacts Optimizer for Windows: one static, portable .exe.
#   powershell -File windows\scripts\build.ps1 [-NoDesktop] [-Version 0.1.25]
# Puts it in dist\ and, unless -NoDesktop, on the Desktop, then runs its --self-check.
# Needs Rust (rustup, per user) and the Visual Studio Build Tools. -Version is for a copy of the files
# without git history; otherwise the version is counted as scripts/version.sh counts it.
param([switch]$NoDesktop, [string]$Version = '')
$ErrorActionPreference = 'Stop'
$root = Resolve-Path (Join-Path $PSScriptRoot '..\..')
$env:Path = "$env:USERPROFILE\.cargo\bin;$env:Path"
if (-not $Version) {
    $base = (Get-Content (Join-Path $root 'VERSION') -Raw).Trim()
    $since = git -C $root log -1 --format=%H -- VERSION 2>$null
    $patch = if ($since) { (git -C $root rev-list --count "$since..HEAD").Trim() } else { '0' }
    $Version = "$base.$patch"
}
Set-Content -Path (Join-Path $root 'version.txt') -Value $Version -NoNewline
# Panic messages keep the source paths: name the toolchain and this checkout without the home folder.
# RUSTFLAGS replaces .cargo/config.toml's target rustflags, so the static C runtime is named here again.
$cargoHome = if ($env:CARGO_HOME) { $env:CARGO_HOME } else { "$env:USERPROFILE\.cargo" }
$rustupHome = if ($env:RUSTUP_HOME) { $env:RUSTUP_HOME } else { "$env:USERPROFILE\.rustup" }
$rustflags = $env:RUSTFLAGS
$env:RUSTFLAGS = "$rustflags -C target-feature=+crt-static --remap-path-prefix=$cargoHome=/cargo --remap-path-prefix=$rustupHome=/rustup --remap-path-prefix=$root=/build".Trim()
Push-Location $root
try {
    cargo build --release -p herbs-contacts-optimizer
    if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }
} finally { Pop-Location; $env:RUSTFLAGS = $rustflags }
$target = if ($env:CARGO_TARGET_DIR) { $env:CARGO_TARGET_DIR } else { Join-Path $root 'target' }
$exe = Join-Path $target 'release\herbs-contacts-optimizer.exe'
$dist = Join-Path $root 'dist'
New-Item -ItemType Directory -Force $dist | Out-Null
$out = Join-Path $dist 'HerbsContactsOptimizer.exe'
Copy-Item $exe $out -Force
# A public build must not carry this PC's home folder, which holds a user name, nor need the C runtime installed.
# Look for it without the drive letter, in either slash and any case, as Latin-1 so each byte is one character.
$homeTail = $env:USERPROFILE.Substring(2).TrimEnd('\')
$text = [Text.Encoding]::GetEncoding(28591).GetString([IO.File]::ReadAllBytes($out))
foreach ($needle in @("$homeTail\", (($homeTail -replace '\\', '/') + '/'))) {
    if ($text.IndexOf($needle, [StringComparison]::OrdinalIgnoreCase) -ge 0) {
        Remove-Item $out
        Write-Error "build.ps1: the program still names $env:USERPROFILE; the paths are not remapped"; exit 1
    }
}
if ($text.IndexOf('VCRUNTIME140.dll', [StringComparison]::OrdinalIgnoreCase) -ge 0) {
    Remove-Item $out
    Write-Error 'build.ps1: the program needs the C runtime installed; it is not linked statically'; exit 1
}
# A windowed program prints nothing to this console; its exit code tells.
$check = Start-Process -FilePath $out -ArgumentList '--self-check' -Wait -PassThru
if ($check.ExitCode -ne 0) { Write-Error 'build.ps1: the self-check failed'; exit 1 }
if (-not $NoDesktop) {
    Copy-Item $out (Join-Path ([Environment]::GetFolderPath('Desktop')) 'Herbs Contacts Optimizer.exe') -Force
    Write-Host 'Copied to the Desktop'
}
Write-Host "Built dist\HerbsContactsOptimizer.exe $Version ($((Get-Item $out).Length / 1MB -as [int]) MB), self-check passed"
