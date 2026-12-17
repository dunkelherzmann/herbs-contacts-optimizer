# Program Files needs administrator rights. Only the verified executable is
# unblocked for SmartScreen. This installer changes no security settings.
# Keep this script ASCII for Windows PowerShell 5.1.
function Install-HerbsContactsOptimizer {
    param([string]$Version = '')
    $ErrorActionPreference = 'Stop'
    $releases = 'https://github.com/dunkelherzmann/herbs-contacts-optimizer/releases'
    if ($Version -and $Version -cnotmatch '\Av?[0-9]+(\.[0-9]+){1,3}\z') { throw 'Expected -Version 0.2.228' }
    $Version = $Version.TrimStart('v')
    $policy = Get-ItemProperty 'HKLM:\SYSTEM\CurrentControlSet\Control\CI\Policy' -ErrorAction SilentlyContinue
    if ($policy.VerifiedAndReputablePolicyState -eq 1) {
        throw 'Smart App Control is on and blocks this unsigned app. Nothing installed.'
    }
    $admin = ([Security.Principal.WindowsPrincipal][Security.Principal.WindowsIdentity]::GetCurrent()).IsInRole(
        [Security.Principal.WindowsBuiltInRole]::Administrator)
    if (-not $admin) {
        Write-Host 'Windows will ask for administrator rights to install in Program Files.'
        $pass = ''
        if ($Version) { $pass = "-Version $Version" }
        $command = "[Net.ServicePointManager]::SecurityProtocol = 'Tls12'; & ([scriptblock]::Create((irm '$releases/latest/download/install-windows.ps1'))) $pass"
        Start-Process powershell.exe -Verb RunAs -ArgumentList "-NoProfile -NoExit -Command `"$command`""
        return
    }

    [Net.ServicePointManager]::SecurityProtocol = [Net.ServicePointManager]::SecurityProtocol -bor [Net.SecurityProtocolType]::Tls12
    $base = "$releases/latest/download"
    if ($Version) { $base = "$releases/download/v$Version" }
    $dir = Join-Path $env:ProgramFiles "Herb's Contacts Optimizer"
    $target = Join-Path $dir 'HerbsContactsOptimizer.exe'
    $work = Join-Path $env:ProgramFiles ("Hco-" + [guid]::NewGuid())
    New-Item -ItemType Directory -Path $work | Out-Null
    $client = New-Object Net.WebClient
    try {
        $manifest = $client.DownloadString("$base/SHA256SUMS.txt")
        $rows = @($manifest -split '\r?\n' | Where-Object { $_ -cmatch '^\S+ +Herbs-Contacts-Optimizer-[0-9.]+-Windows\.zip$' })
        if ($rows.Count -ne 1) { throw 'Expected one Windows ZIP in SHA256SUMS.txt' }
        $expected, $asset = $rows[0] -split ' +'
        if ($asset -cnotmatch '^Herbs-Contacts-Optimizer-([0-9]+(\.[0-9]+)+)-Windows\.zip$') { throw 'Invalid version' }
        $found = $Matches[1]
        if ($Version -and $found -ne $Version) { throw "Expected $Version, found $found" }
        Write-Host "Downloading $asset"
        $zip = "$work\package.zip"
        $client.DownloadFile("$releases/download/v$found/$asset", $zip)
        if ((Get-FileHash -LiteralPath $zip -Algorithm SHA256).Hash -ne $expected) { throw "Checksum mismatch for $asset" }
        Write-Host "Verified $asset against SHA256SUMS.txt"
        Add-Type -AssemblyName System.IO.Compression.FileSystem
        $archive = [IO.Compression.ZipFile]::OpenRead($zip)
        $new = "$work\new.exe"
        try {
            $entry = $archive.GetEntry('HerbsContactsOptimizer.exe')
            if (!$entry -or !$entry.Length) { throw 'Missing executable in ZIP' }
            [IO.Compression.ZipFileExtensions]::ExtractToFile($entry, $new)
        } finally { $archive.Dispose() }
        Unblock-File -LiteralPath $new
        $running = @(Get-Process -Name HerbsContactsOptimizer -ErrorAction SilentlyContinue | Where-Object { $_.Path -eq $target })
        $session = [Diagnostics.Process]::GetCurrentProcess().SessionId
        if ($running | Where-Object { $_.SessionId -ne $session }) {
            throw 'Another session has Contacts Optimizer open. Try again after it closes.'
        }
        foreach ($app in $running) {
            Write-Host 'Closing Contacts Optimizer. Save any changes when prompted.'
            if (!$app.CloseMainWindow() -or !$app.WaitForExit(120000)) { throw 'Close the app and try again.' }
        }
        [IO.Directory]::CreateDirectory($dir) | Out-Null
        if ([IO.File]::Exists($target)) {
            [IO.File]::Replace($new, $target, "$work\previous.exe")
        } else {
            [IO.File]::Move($new, $target)
        }
        Unblock-File -LiteralPath $target
        Write-Host "Installed $found in $target"
        if ($running.Count) {
            Write-Host "Reopening $target"
            (New-Object -ComObject Shell.Application).ShellExecute($target)
        }
    } finally {
        $client.Dispose()
        Remove-Item -LiteralPath $work -Recurse -Force
    }
}
Install-HerbsContactsOptimizer @args
