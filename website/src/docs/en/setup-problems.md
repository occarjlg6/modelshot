---
title: Installation troubleshooting
description: Installer messages, build errors, PATH problems, system warnings and display errors, with their solutions.
---

The installer makes no changes until all checks pass, so it is safe to run it again.

## Installer messages

### There is no public release yet

No packages have been published. [Build from source](page:setup-from-source) instead.

### GitHub did not answer

The installer downloads the packages from `github.com`. Check your connection, and any proxy or firewall that may block it. On Linux and macOS, the installer uses the proxy set in `https_proxy`. PowerShell uses the Windows proxy settings.

### The package differs from its SHA-256

The downloaded file does not match the published checksum, so it was not opened. Run the installer again. If the message returns, do not install the package. Check whether a proxy modifies downloads, and [report the issue]({repo}/issues/new?template=bug_report.yml).

### There is no package for this processor

This covers “There is no Linux package for the processor … yet”, “There is no package for a Mac with the processor …” and “Modelshot needs a 64-bit Windows”. Packages are available for x86-64 on Linux and Windows, and for Apple silicon and Intel on macOS. For other processors, [build from source](page:setup-from-source).

### The package needs glibc

If the message says **2.35 or newer**, the installed glibc is too old. Upgrade the distribution or [build from source](page:setup-from-source). If it says that your system **does not use** glibc, as on Alpine Linux, build from source.

### Install the program unzip first

The message names the missing program. The installer requires `curl` or `wget`, one of `sha256sum`, `shasum` or `openssl`, and `unzip` or `python3`. On Debian and Ubuntu, run `sudo apt-get install curl coreutils unzip`, then run the installer again.

### … is not a version

Enter the version as shown on the [releases page]({repo}/releases), for example `0.3.0-alpha.1`.

### … could not be downloaded from the release

If you requested a specific version, check that it exists on the [releases page]({repo}/releases). Packages for a new release can take a few minutes to appear.

### The package does not have the expected files

The package is incomplete. The installer made no changes. [Report the issue]({repo}/issues/new?template=bug_report.yml) and include the version.

### The program does not start on this system

The installer runs the new version once before it changes anything. The lines above the message contain the error, usually a missing or outdated system library. Check the [system requirements](page:setup-overview#system-requirements). If your system meets them, [report the issue]({repo}/issues/new?template=bug_report.yml).

### The folder … could not be written

Your user has no write permission for the folder, or the disk is full. The previous installation is unchanged. Fix the permissions or free some space, then run the installer again.

### modelshot exists and does not belong to this installer

`~/.local/bin` contains a `modelshot` file from another source, and the installer does not overwrite it. Move the file, then run the installer again.

### The installed copy is in use

Windows cannot replace a running program. Close Modelshot and any terminal that is running `modelshot`, then run the installer again.

## Build errors on Windows

### `error calling dlltool 'dlltool.exe': program not found`

Rust is using the GNU toolchain, which needs `dlltool.exe` from MinGW-w64. Switch to the [MSVC toolchain](page:setup-from-source#windows-toolchain), then run the build again:

```powershell
rustup default stable-msvc
```

If `rustc -vV` still shows a `host` that ends in `windows-gnu`, another copy of Rust comes first in `PATH`. List all copies with `where.exe rustc`, then uninstall the other one or remove it from `PATH`. If `rustup` is not found, install Rust with [rustup](https://rustup.rs/).

### `` linker `link.exe` not found ``

The C++ tools of Visual Studio are missing. Install [Visual Studio Build Tools](https://visualstudio.microsoft.com/visual-cpp-build-tools/) with the **Desktop development with C++** workload, which includes the linker and the Windows SDK, then run the build again.

## Update and uninstall errors on Windows

### `Access is denied. (os error 5)`

Windows does not allow a running program to be replaced or deleted. While Modelshot is open, `cargo install` stops with `failed to move` and `cargo uninstall` with `failed to remove file`. Close Modelshot and any terminal that is running `modelshot`, then run the command again.

If `modelshot` was uninstalled and `modelshot-desktop` was not, uninstall only the desktop app:

```powershell
cargo uninstall modelshot-desktop
```

If the error persists, end `modelshot-desktop.exe` and `modelshot.exe` on the **Details** tab of Task Manager. The text before `(os error 5)` depends on the Windows language.

## Command not found

If the terminal reports `modelshot: command not found`, `command not found: modelshot` or that the term is not recognized:

1. Open a new terminal. Terminals that were already open keep the old `PATH`.
2. On Linux and macOS, run `echo $PATH`. If the output does not include `.local/bin`, add this line to your shell profile, such as `~/.zprofile` on macOS or `~/.bashrc` on Linux:

   ```sh
   export PATH="$HOME/.local/bin:$PATH"
   ```

3. On Linux, if the menu entry does not start the app, sign out and sign in again.

If the terminal runs the wrong version, two copies are installed. List them with:

```sh
type -a modelshot
```

In PowerShell, use `Get-Command modelshot -All`.

## Security warnings

The packages do not carry a verified publisher signature yet, so the system may block a package downloaded in a browser. The [install script](page:setup-overview) does not trigger this check, because only browsers mark downloaded files for it. The script verifies the SHA-256 checksum instead.

On a Mac, **Apple could not verify “Modelshot” is free of malware** means that Apple has not checked the app, not that it found malware. After verifying the checksum, you can [allow the app](page:setup-macos#manual-installation) in the system settings. On Windows, see the [first start](page:setup-windows#manual-installation).

Do not disable the security features of your system. If a warning says that the app is damaged or will damage your computer, delete the package.

## The desktop app does not open

Start it from a terminal to see the error:

```sh
modelshot-desktop
```

```powershell
modelshot-desktop 2>&1 | ForEach-Object { "$_" }
```

- **Linux:** install the [desktop app dependencies](page:setup-linux#desktop-app-dependencies). Errors that mention **glutin** or **winit** point to the graphics driver.
- **Windows:** the desktop app requires Direct3D 12. Update the graphics driver.
- **No graphical desktop:** use the [command line](#command-line-basics).

For individual messages, see [The app does not start](#the-app-does-not-start).

## Report an issue

[Open an issue]({repo}/issues/new?template=bug_report.yml) with your operating system, the Modelshot version and the exact message. Issues are public: do not include API keys, saved checks or personal paths. Report vulnerabilities through the [security page]({repo}/security).
