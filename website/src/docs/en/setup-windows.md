---
title: Install on Windows
description: Install Modelshot on Windows from PowerShell or from the package, without administrator rights.
---

The package supports 64-bit Windows. The desktop app requires Direct3D 12. Visual C++, WSL and Rust are not required.

## Install script

Run in **PowerShell**:

```powershell
irm {site}/install.ps1 | iex
```

Then open **Modelshot** from the Start menu. The `modelshot` command is available in the current terminal and in new ones.

The script makes these changes, all for the current user:

| Location | Contents |
| --- | --- |
| `%LOCALAPPDATA%\Programs\Modelshot` | Programs, documentation and licenses |
| Start menu | One shortcut |
| User `PATH` | The program folder |
| **Settings → Apps** | One entry that shows the version and uninstalls Modelshot |

To install a specific version:

```powershell
$env:MODELSHOT_VERSION = '0.3.0-alpha.1'
irm {site}/install.ps1 | iex
```

> The programs do not carry a verified publisher signature yet. Windows checks files downloaded by a browser, but not files downloaded by PowerShell. An app installed with the script therefore opens without a warning, while Windows may show one for a package downloaded in a browser. Run the script only from the address on this page.

## Manual installation

1. Download the file that ends in `x86_64-pc-windows-msvc.zip` and its `.sha256` file from the [releases page]({repo}/releases).
2. Compare the two values in PowerShell, in the download folder. They must be equal, ignoring case:

   ```powershell
   (Get-FileHash modelshot-*-windows-msvc.zip).Hash
   Get-Content modelshot-*-windows-msvc.zip.sha256
   ```

3. Right-click the ZIP file, select **Extract All** and open `modelshot-desktop.exe` in the new folder. `modelshot.exe` is the command line program.
4. The first time, Windows may show **Windows protected your PC**, because it does not know the publisher. If the two values were equal, select **More info** and then **Run anyway**.

Extract the ZIP file before running the programs.

> [Smart App Control](https://support.microsoft.com/windows/security/threat-malware-protection/smart-app-control-frequently-asked-questions) in Windows 11 blocks every app without a verified signature and allows no exception for a single app. Where it is on, Modelshot does not start, whichever way you install it.

## Windows on Arm

There is no Arm package. The script installs the Intel package, which Windows 11 runs through emulation. This configuration has not been tested.

## Next steps

- [Quickstart](#quickstart)
- [Update](page:setup-update) or [uninstall](page:setup-uninstall)
- [Installation troubleshooting](page:setup-problems)
