---
title: Modelshot on Windows
description: Install Modelshot on Windows from PowerShell or from the package, without administrator rights.
---

The package is for 64-bit Windows with Direct3D 12. It includes everything it needs, so you do not have to install Visual C++, WSL or Rust.

## Install with one command

Open **PowerShell** from the Start menu and paste this:

```powershell
irm {site}/install.ps1 | iex
```

Then open **Modelshot** from the Start menu. The command `modelshot` works at once in the same terminal and in new ones.

What it writes, all inside your user:

| Place | What it is |
| --- | --- |
| `%LOCALAPPDATA%\Programs\Modelshot` | The programs, the guides and the licenses |
| The Start menu | One shortcut |
| The `PATH` of your user | The folder of the programs |
| **Settings → Apps** | One entry, to see the version and to remove it |

To install one version instead of the latest:

```powershell
$env:MODELSHOT_VERSION = '0.3.0'
irm {site}/install.ps1 | iex
```

> The programs do not carry a verified publisher signature yet. Windows checks files that a browser downloads, and PowerShell does not mark its downloads for that check. So the application opens without a question when you install it with the command above, and Windows may show a warning when you download the package with a browser. Use only the address on this page.

## Install by hand

1. Download the file that ends in `x86_64-pc-windows-msvc.zip` and the `.sha256` file beside it from the [releases page]({repo}/releases).
2. Compare the two values in PowerShell, in the folder of the download. They must be equal. Capital letters do not matter:

   ```powershell
   (Get-FileHash modelshot-*-windows-msvc.zip).Hash
   Get-Content modelshot-*-windows-msvc.zip.sha256
   ```

3. Right-click the ZIP, choose **Extract All** and open `modelshot-desktop.exe` in the new folder. `modelshot.exe` is the command, for a terminal.

Do not start the programs inside the ZIP without extracting it.

## Windows on Arm

There is no package for Arm processors. Windows 11 can run programs for Intel processors on them, and the installer uses the Intel package there. Nobody has tested Modelshot there yet.

## Next

- [Your first five minutes](#your-first-five-minutes)
- [Update](page:setup-update) or [remove](page:setup-uninstall) Modelshot
- [Installation problems](page:setup-problems)
