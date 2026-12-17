$ErrorActionPreference = 'Stop'
$source = Get-Content -Raw windows/install-windows.ps1
$root = Join-Path $env:TEMP ([guid]::NewGuid().ToString())
$env:ProgramFiles = "$root\Programs"
$env:APPDATA = "$root\Data"
$env:LOCALAPPDATA = "$root\Local"
$dir = "$env:ProgramFiles\Herb's Contacts Optimizer"
$target = "$dir\HerbsContactsOptimizer.exe"
$asset = 'Herbs-Contacts-Optimizer-1.2.3-Windows.zip'
try {
    New-Item -Type Directory -Path $dir,"$root\latest\download","$root\download\v1.2.3",$env:APPDATA | Out-Null
    Set-Content "$env:APPDATA\settings" saved
    Set-Content $target old
    Set-Content "$root\HerbsContactsOptimizer.exe" new
    Compress-Archive "$root\HerbsContactsOptimizer.exe" "$root\download\v1.2.3\$asset"
    $source = $source.Replace('https://github.com/dunkelherzmann/herbs-contacts-optimizer/releases',([uri]$root).AbsoluteUri)
    $source = $source.Replace('if (-not $admin)', 'if ($false)')
    if ($source.Contains('https:') -or !$source.Contains('file:')) { throw 'Fixture URL missing' }
    Set-Content "$root\latest\download\SHA256SUMS.txt" "bad  $asset"
    try { Invoke-Expression $source; throw 'Accepted bad checksum' }
    catch { if ($_ -notlike '*Checksum mismatch*') { throw } }
    if ((Get-Content $target) -ne 'old') { throw 'Bad checksum modified target' }
    $hash = (Get-FileHash "$root\download\v1.2.3\$asset").Hash
    Set-Content "$root\latest\download\SHA256SUMS.txt" "$hash  $asset"
    Copy-Item "$root\latest\download\SHA256SUMS.txt" "$root\download\v1.2.3"
    & {
        function Get-Process {
            $session = [Diagnostics.Process]::GetCurrentProcess().SessionId
            [pscustomobject]@{ Path = $target; SessionId = $session }
            [pscustomobject]@{ Path = $target; SessionId = $session + 1 }
        }
        try { Invoke-Expression $source; throw 'Ignored another session' }
        catch { if ($_ -notlike '*another session*open*') { throw } }
        if ((Get-Content $target) -ne 'old') { throw 'Another session lost its copy' }
        'Stopped before closing either session'
    }
    Invoke-Expression $source
    if ((Get-Content $target) -ne 'new') { throw 'Upgrade failed' }
    & ([scriptblock]::Create($source)) -Version 1.2.3
    if ((Get-Content "$env:APPDATA\settings") -ne 'saved') { throw 'Settings lost' }
    if (Get-Item $target -Stream Zone.Identifier -ErrorAction SilentlyContinue) { throw 'Marked' }
    "PowerShell $($PSVersionTable.PSVersion) upgrade, checksum rejection, mark and settings passed"
} finally {
    Remove-Item -LiteralPath $root -Recurse -Force
}
