---
title: Modelshot on Linux
description: Install Modelshot on Linux with one command or from the package, and the libraries that its window needs.
---

The package is for 64-bit Intel and AMD processors (x86-64) with glibc 2.35 or newer. Ubuntu 22.04, Debian 12, Fedora 36 and everything newer have it.

## Install with one command

```sh
curl -fsSL {site}/install.sh | sh
```

The installer needs `curl` or `wget`, and `unzip` or `python3` to open the package. Open a new terminal afterwards to use the command `modelshot`.

What it writes, all inside your home folder:

| Place | What it is |
| --- | --- |
| `~/.local/lib/modelshot` | The programs, the guides and the licenses |
| `~/.local/bin/modelshot` and `modelshot-desktop` | Links to the two programs |
| `~/.local/share/applications` | The entry in the menu |
| `~/.local/share/icons` | The icon |
| The profile of your shell | One line that adds `~/.local/bin` to the `PATH`, only if it was missing |

Add options after `sh -s --`:

```sh
# One version instead of the latest
curl -fsSL {site}/install.sh | sh -s -- --version 0.3.0

# Leave the profile of the shell alone
curl -fsSL {site}/install.sh | sh -s -- --no-path
```

## Libraries for the window

Most desktops have them already. The installer tells you if some are missing. On Debian and Ubuntu:

```sh
sudo apt-get install libx11-6 libxcursor1 libxi6 libxrandr2 \
  libxcb1 libxkbcommon0 libxkbcommon-x11-0 libwayland-client0 \
  libegl1 libgl1 libgl1-mesa-dri
```

On other distributions, look for the packages with `libxkbcommon-x11.so.0`, `libEGL.so.1` and `libGL.so.1`. The command `modelshot` needs none of them.

## Install by hand

1. Download the file that ends in `x86_64-unknown-linux-gnu.zip` and the `.sha256` file beside it from the [releases page]({repo}/releases).
2. Compare the two in the folder of the download. The answer must end in `OK`:

   ```sh
   sha256sum -c modelshot-*-x86_64-unknown-linux-gnu.zip.sha256
   ```

3. Extract the package and start the application:

   ```sh
   unzip modelshot-*-x86_64-unknown-linux-gnu.zip
   cd modelshot-*-x86_64-unknown-linux-gnu
   ./modelshot-desktop
   ```

The programs work from any folder. If the terminal answers `Permission denied`, run `chmod u+x modelshot modelshot-desktop` first.

## Windows Subsystem for Linux

Use the same command inside the Linux distribution. The window needs WSLg, which comes with Windows 11 and current versions of WSL. In an early preview, the window closed when it was resized under WSLg. Nobody has checked yet whether that still happens. If it does, use the [Windows package](page:setup-windows) instead.

## Next

- [Your first five minutes](#your-first-five-minutes)
- [Update](page:setup-update) or [remove](page:setup-uninstall) Modelshot
- [Installation problems](page:setup-problems)
