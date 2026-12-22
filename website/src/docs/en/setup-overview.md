---
title: Install Modelshot
description: One command installs Modelshot on Linux, macOS and Windows, without administrator rights.
---

Modelshot is one desktop application and one command, `modelshot`. Both come in the same package and use the same files. You need no account and no administrator rights.

## Install with one command

On Linux and macOS, paste this into a terminal:

```sh
curl -fsSL {site}/install.sh | sh
```

On Windows, paste this into PowerShell:

```powershell
irm {site}/install.ps1 | iex
```

Then open **Modelshot** from the menu of your system and choose **Run offline example**. It needs no key and no network. See [Your first five minutes](#your-first-five-minutes).

Each system has its own page, with what the installer changes and how to install by hand: [Linux](page:setup-linux), [macOS](page:setup-macos) and [Windows](page:setup-windows).

## What the installer does

1. It looks up the latest release on GitHub and downloads the package for your system.
2. It compares the package with its SHA-256. If they differ, it stops and opens nothing.
3. It starts the new program once to check that it runs here.
4. It puts the application in a folder of your user, or in Applications on a Mac, adds it to the menu and makes the command `modelshot` available in new terminals.

If any step fails, nothing changes, and a copy that was already installed keeps working. Run the same command again to [update](page:setup-update).

You can read the script before you run it: [install.sh]({site}/install.sh) and [install.ps1]({site}/install.ps1).

> The SHA-256 shows that the download is complete and unaltered since it was published. It does not prove who published it. The packages do not carry a verified publisher signature yet.

## What your computer needs

| System | Needed |
| --- | --- |
| Linux | A 64-bit Intel or AMD processor (x86-64), glibc 2.35 or newer as in Ubuntu 22.04, and X11 or Wayland with OpenGL for the window |
| macOS | Apple silicon or Intel. The packages are built and tested on macOS 26 for Apple silicon and macOS 15 for Intel |
| Windows | A 64-bit Windows with Direct3D 12. The package is tested on Windows Server 2025 |

The program takes about 50 MB of space. The command works without a screen, for example on a server. Docker is needed only to [run Rust programs that a model writes](#code-execution).

To ask a real model you also need an account with a provider, or a model server on your computer. See [Provider](#provider).

## Other ways to install

- **By hand.** Download a package from the [releases page]({repo}/releases), compare its checksum and extract it. The page of each system explains how.
- **From the source code.** For other processors and older systems. See [Build from the source code](page:setup-from-source).
- **On a computer without internet.** Download the package on another computer and copy it over. After that, Modelshot needs the network only to ask a cloud provider or to open the marketplace.
