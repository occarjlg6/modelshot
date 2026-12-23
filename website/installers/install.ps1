# Installs or updates Modelshot for the current user on Windows.
#
#   irm {site}/install.ps1 | iex
#
# It downloads the package of the latest release from GitHub, compares it with
# its SHA-256 and puts the application in your user folder, with an entry in
# the Start menu. It never asks for administrator rights and never touches your
# snapshots. Run it again to update. Remove it under Settings > Apps.
#
# Set $env:MODELSHOT_VERSION = '1.2.3' first to install one version.
#
# Read more at {site}/docs/setup/windows/

# Written for Windows PowerShell 5.1, which every Windows has, and newer ones.
# Everything is inside functions and the last line starts it, so a download
# that breaks off in the middle does nothing.

# Saved beside the program, so that Windows can remove it later. It has to
# work alone.
function Remove-Modelshot {
    param([switch]$Quiet)
    $ErrorActionPreference = 'Stop'
    $failed = $false
    try {
        $folder = Join-Path $env:LOCALAPPDATA 'Programs\Modelshot'
        $running = Get-Process modelshot-desktop, modelshot -ErrorAction SilentlyContinue |
            Where-Object { $_.Path -and $_.Path.StartsWith($folder + '\', [StringComparison]::OrdinalIgnoreCase) }
        if ($running) { throw 'Close Modelshot first, then try again.' }
        # This script stays until the end, so that a removal that failed can be
        # tried again.
        if (Test-Path -LiteralPath $folder) {
            Get-ChildItem -LiteralPath $folder -Force | Where-Object Name -ne 'uninstall.ps1' |
                Remove-Item -Recurse -Force
        }

        $menu = Join-Path ([Environment]::GetFolderPath('Programs')) 'Modelshot.lnk'
        if (Test-Path -LiteralPath $menu) { Remove-Item -LiteralPath $menu }

        # Read and written without expanding variables such as %USERPROFILE%.
        $environment = [Microsoft.Win32.Registry]::CurrentUser.OpenSubKey('Environment', $true)
        $path = [string]$environment.GetValue('Path', '', 'DoNotExpandEnvironmentNames')
        $kept = @($path -split ';' | Where-Object { $_ -and $_.TrimEnd('\') -ne $folder }) -join ';'
        if ($kept -ne $path.TrimEnd(';')) { $environment.SetValue('Path', $kept, 'ExpandString') }
        $environment.Close()
        # Setting any variable this way tells open programs to read them again.
        [Environment]::SetEnvironmentVariable('MODELSHOT_INSTALLER', $null, 'User')

        $key = 'HKCU:\Software\Microsoft\Windows\CurrentVersion\Uninstall\Modelshot'
        if (Test-Path $key) { Remove-Item $key }
        Remove-Item -LiteralPath $folder -Recurse -Force -ErrorAction SilentlyContinue
        Write-Host 'Modelshot was removed.'
        $data = Join-Path $env:LOCALAPPDATA 'Modelshot\data'
        if (Test-Path -LiteralPath $data) {
            Write-Host "Your snapshots and benchmarks are still in $data"
            Write-Host 'Delete that folder yourself if you no longer want them.'
        }
    } catch {
        Write-Host $_.Exception.Message
        $failed = $true
    }
    # Settings opens a window for this script, which closes when it ends.
    if (-not $Quiet) {
        Write-Host 'Press Enter to close this window'
        [void](Read-Host)
    }
    if ($failed) { exit 1 }
}

function Install-Modelshot {
    $ErrorActionPreference = 'Stop'
    # The progress bar of Windows PowerShell makes downloads many times slower.
    $ProgressPreference = 'SilentlyContinue'
    $site = '{site}'
    $repo = if ($env:MODELSHOT_REPO) { $env:MODELSHOT_REPO } else { '{repo}' }
    if ($PSVersionTable.PSVersion.Major -lt 6) {
        [Net.ServicePointManager]::SecurityProtocol =
            [Net.ServicePointManager]::SecurityProtocol -bor [Net.SecurityProtocolType]::Tls12
    } elseif (-not $IsWindows) {
        throw "This installer is for Windows. For Linux and macOS, see $site/download/"
    }
    if (-not [Environment]::Is64BitOperatingSystem) { throw 'Modelshot needs a 64-bit Windows.' }
    $target = 'x86_64-pc-windows-msvc'

    $tag = $env:MODELSHOT_VERSION
    if (-not $tag) {
        # GitHub forwards releases/latest to the page of the newest release.
        try { $answer = Invoke-WebRequest "$repo/releases/latest" -Method Head -UseBasicParsing }
        catch { throw 'GitHub did not answer. Check your connection and try again.' }
        $page = if ($answer.BaseResponse.ResponseUri) { $answer.BaseResponse.ResponseUri.AbsoluteUri }
                else { $answer.BaseResponse.RequestMessage.RequestUri.AbsoluteUri }
        if ($page -notmatch '/releases/tag/') {
            # Without a final release, the feed names the newest preview.
            try { $feed = (Invoke-WebRequest "$repo/releases.atom" -UseBasicParsing).Content } catch { $feed = '' }
            if ($feed -is [byte[]]) { $feed = [Text.Encoding]::UTF8.GetString($feed) }
            if ($feed -match '/releases/tag/(v[0-9][A-Za-z0-9.-]*)"') { $page = "/releases/tag/$($Matches[1])" }
        }
        if ($page -match '/releases/tag/([^/?#]+)$') { $tag = $Matches[1] }
        else { throw "There is no public release yet. You can build it from the source code: $site/docs/setup/from-source/" }
    }
    $tag = 'v' + $tag.TrimStart('v')
    if ($tag -notmatch '^v[A-Za-z0-9.-]+$') { throw "$tag is not a version." }
    $version = $tag.Substring(1)
    $name = "modelshot-$($version.Split('-')[0])-$target"

    $work = Join-Path ([IO.Path]::GetTempPath()) ('modelshot-' + [Guid]::NewGuid())
    [void](New-Item -ItemType Directory $work)
    try {
        Write-Host "Downloading Modelshot $version for Windows"
        foreach ($file in "$name.zip", "$name.zip.sha256") {
            try { Invoke-WebRequest "$repo/releases/download/$tag/$file" -OutFile (Join-Path $work $file) -UseBasicParsing }
            catch { throw "$file could not be downloaded from the release $tag. See $repo/releases" }
        }
        $expected = ((Get-Content (Join-Path $work "$name.zip.sha256") -TotalCount 1) -split '\s+')[0]
        # Through .NET, because Windows PowerShell does not find Get-FileHash and
        # Expand-Archive when a program started from a newer PowerShell opens it.
        $stream = [IO.File]::OpenRead((Join-Path $work "$name.zip"))
        try { $actual = [BitConverter]::ToString([Security.Cryptography.SHA256]::Create().ComputeHash($stream)).Replace('-', '') }
        finally { $stream.Dispose() }
        if ($expected -ne $actual) {
            throw "The package differs from its SHA-256, so it was not opened. Expected $expected and received $actual"
        }
        Write-Host 'The SHA-256 matches.'
        Add-Type -AssemblyName System.IO.Compression.FileSystem
        [IO.Compression.ZipFile]::ExtractToDirectory((Join-Path $work "$name.zip"), (Join-Path $work 'open'))
        $new = Join-Path $work "open\$name"
        $program = Join-Path $new 'modelshot.exe'
        $window = Join-Path $new 'modelshot-desktop.exe'
        if (-not (Test-Path $program) -or -not (Test-Path $window)) { throw 'The package does not have the expected files.' }
        [void](& $program --version)
        if ($LASTEXITCODE -ne 0) { throw "The program does not start on this system. See $site/docs/setup/problems/" }

        $folder = Join-Path $env:LOCALAPPDATA 'Programs\Modelshot'
        $old = "$folder.old"
        if (Test-Path -LiteralPath $old) { Remove-Item -LiteralPath $old -Recurse -Force }
        if (Test-Path -LiteralPath $folder) {
            # Windows does not move a folder whose programs are running.
            try { Move-Item -LiteralPath $folder $old }
            catch { throw 'The installed copy is in use. Close Modelshot and run this again.' }
        }
        try {
            [void](New-Item -ItemType Directory (Split-Path $folder) -Force)
            Copy-Item -LiteralPath $new $folder -Recurse
        } catch {
            if (Test-Path -LiteralPath $folder) { Remove-Item -LiteralPath $folder -Recurse -Force }
            if (Test-Path -LiteralPath $old) { Move-Item -LiteralPath $old $folder }
            throw "The folder $folder could not be written. $_"
        }
        if (Test-Path -LiteralPath $old) { Remove-Item -LiteralPath $old -Recurse -Force }
    } finally {
        Remove-Item -LiteralPath $work -Recurse -Force -ErrorAction SilentlyContinue
    }

    $window = Join-Path $folder 'modelshot-desktop.exe'
    $shell = New-Object -ComObject WScript.Shell
    $link = $shell.CreateShortcut((Join-Path ([Environment]::GetFolderPath('Programs')) 'Modelshot.lnk'))
    $link.TargetPath = $window
    $link.WorkingDirectory = $folder
    $link.Description = 'Check whether an AI model still answers as well as before'
    $link.Save()

    # The entry under Settings > Apps.
    $remove = Join-Path $folder 'uninstall.ps1'
    Set-Content -LiteralPath $remove -Value ${function:Remove-Modelshot}.ToString() -Encoding UTF8
    $key = 'HKCU:\Software\Microsoft\Windows\CurrentVersion\Uninstall\Modelshot'
    [void](New-Item $key -Force)
    $size = [int]((Get-ChildItem -LiteralPath $folder -Recurse -File | Measure-Object Length -Sum).Sum / 1KB)
    # From the folder of Windows, because a program cannot remove the folder it runs in.
    $command = "cmd.exe /c cd /d `"%SystemRoot%`" & powershell.exe -NoProfile -ExecutionPolicy Bypass -File `"$remove`""
    foreach ($value in @{
        DisplayName = 'Modelshot'; DisplayVersion = $version; DisplayIcon = $window; Publisher = 'Modelshot'
        InstallLocation = $folder; UninstallString = $command; QuietUninstallString = "$command -Quiet"; URLInfoAbout = $site
    }.GetEnumerator()) { Set-ItemProperty $key $value.Key $value.Value }
    foreach ($value in @{ EstimatedSize = $size; NoModify = 1; NoRepair = 1 }.GetEnumerator()) {
        Set-ItemProperty $key $value.Key $value.Value -Type DWord
    }

    $environment = [Microsoft.Win32.Registry]::CurrentUser.OpenSubKey('Environment', $true)
    $path = [string]$environment.GetValue('Path', '', 'DoNotExpandEnvironmentNames')
    if (@($path -split ';' | ForEach-Object { $_.TrimEnd('\') }) -notcontains $folder) {
        $environment.SetValue('Path', (@($path.TrimEnd(';'), $folder) | Where-Object { $_ }) -join ';', 'ExpandString')
        # Setting any variable this way tells open programs to read them again.
        [Environment]::SetEnvironmentVariable('MODELSHOT_INSTALLER', $null, 'User')
    }
    $environment.Close()
    if (@($env:Path -split ';') -notcontains $folder) { $env:Path = "$($env:Path.TrimEnd(';'));$folder" }

    Write-Host ''
    Write-Host "Modelshot $version is installed."
    Write-Host 'Open Modelshot from the Start menu. The command modelshot works in this terminal and in new ones.'
    $found = Get-Command modelshot -CommandType Application -ErrorAction SilentlyContinue | Select-Object -First 1
    if ($found -and $found.Source -ne (Join-Path $folder 'modelshot.exe')) {
        Write-Host "Another copy at $($found.Source) comes first in your PATH. Remove it if you no longer need it."
    }
    Write-Host "Quickstart: $site/docs/start/quickstart/"
}

Install-Modelshot
