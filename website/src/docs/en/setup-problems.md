---
title: Installation problems
description: What each message of the installer means, and what to do when Modelshot does not open.
---

Look for the message you see. The installer changes nothing until every check has passed, so you can always run it again.

## Messages of the installer

### There is no public release yet

The packages have not been published. You can [build Modelshot from the source code](page:setup-from-source) in the meantime.

### GitHub did not answer

The installer reads the packages from `github.com`. Check your connection. On a company network, a proxy or a filter may block it. The installer for Linux and macOS uses the proxy in the variable `https_proxy`. PowerShell uses the proxy of Windows.

### The package differs from its SHA-256

The file changed on its way to you, so the installer did not open it. Run the command again. If the message returns, do not install the package. Check whether your network replaces downloads, and [tell us]({repo}/issues/new?template=bug_report.yml).

### There is no package for this processor

This stands for “There is no Linux package for the processor … yet”, “There is no package for a Mac with the processor …” and “Modelshot needs a 64-bit Windows”. There are packages for x86-64 on Linux and Windows, and for Apple silicon and Intel on macOS. On other processors, [build Modelshot from the source code](page:setup-from-source).

### The package needs glibc

This message comes in two forms. If it says **2.35 or newer**, your Linux is older than the one the package was built on. Update the system or [build from the source code](page:setup-from-source). If it says that your system **does not use** glibc, as on Alpine, you have to build it.

### Install the program unzip first

The message names the program that is missing. The installer needs `curl` or `wget` to download, `sha256sum`, `shasum` or `openssl` to compare, and `unzip` or `python3` to open the package. On Debian and Ubuntu, run `sudo apt-get install curl coreutils unzip`. Then run the installer again.

### … is not a version

Write the version as the [releases page]({repo}/releases) shows it, for example `0.3.0`.

### … could not be downloaded from the release

If you asked for one version, check its number on the [releases page]({repo}/releases). A new release can also need a few minutes until its package for your system is there.

### The package does not have the expected files

The package was not put together correctly, so the installer changed nothing. [Tell us]({repo}/issues/new?template=bug_report.yml) which version it was.

### The program does not start on this system

The installer starts the new program once before it changes anything. Here it did not start, and the lines above the message say why. Usually a system library is missing or too old. Compare your system with [what Modelshot needs](page:setup-overview#what-your-computer-needs) and [tell us]({repo}/issues/new?template=bug_report.yml) if it should work.

### The folder … could not be written

Your user cannot write in the folder that the message names, or the disk is full. The copy that was installed before is still in place. Make the folder writable for your user again or free some space, and run the installer again.

### modelshot exists and does not belong to this installer

Something else already put a `modelshot` in `~/.local/bin`. The installer does not replace what it did not write. Move that file away and run the installer again.

### The installed copy is in use

Windows cannot replace a program that is running. Close Modelshot and every terminal that runs `modelshot`, then run the installer again.

## The command is not found

If the terminal says `modelshot: command not found`, `command not found: modelshot` or that the term is not recognized:

1. Open a new terminal. One that was already open keeps the old `PATH`.
2. On Linux and macOS, look at your `PATH` with `echo $PATH`. If `.local/bin` is not in it, add this line to the profile of your shell, such as `~/.zprofile` or `~/.profile`:

   ```sh
   export PATH="$HOME/.local/bin:$PATH"
   ```

3. On Linux, sign out and in again if the menu entry does not start the application.

If the wrong version answers, you have two copies. This shows where they are:

```sh
type -a modelshot
```

In PowerShell, use `Get-Command modelshot -All`.

## Your system warns you

The packages do not carry a verified publisher signature yet, so your system may stop a package that you downloaded with a browser. The [installer](page:setup-overview) avoids the question, because the mark that starts that check comes from the browser. It compares the SHA-256 instead.

Never turn off the protection of your system. If a warning says that the application is damaged or contains malware, delete the package.

## The window does not open

Start it from a terminal to read the reason:

```sh
modelshot-desktop
```

- **On Linux**, install the [libraries for the window](page:setup-linux#libraries-for-the-window). An error with **glutin** or **winit** points to the graphics driver.
- **On Windows**, the window needs Direct3D 12. Update the graphics driver.
- **Without a screen**, for example on a server, use the [command](#command-line-basics).

The manual explains every message: [The app does not start](#the-app-does-not-start).

## Still stuck

[Open a report]({repo}/issues/new?template=bug_report.yml) with your system, the version of Modelshot and the exact message. Leave out API keys, snapshots and personal paths, because reports are public. For a security problem, use the [security page]({repo}/security) instead.
