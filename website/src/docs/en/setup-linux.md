---
title: Install on Linux
description: Install Modelshot on Linux with the install script or from the package, and its desktop dependencies.
---

The package supports 64-bit Intel and AMD processors (x86-64) with glibc 2.35 or later, which includes Ubuntu 22.04, Debian 12, Fedora 36 and later releases.

## Install script

```sh
curl -fsSL {site}/install.sh | sh
```

The script requires `curl` or `wget`, and `unzip` or `python3`. After the installation, open a new terminal to use the `modelshot` command.

It writes these files, all in your home directory:

| Path | Contents |
| --- | --- |
| `~/.local/lib/modelshot` | Programs, documentation and licenses |
| `~/.local/bin/modelshot` and `modelshot-desktop` | Links to the two programs |
| `~/.local/share/applications` | Menu entry |
| `~/.local/share/icons` | Icon |
| Your shell profile | One line that adds `~/.local/bin` to `PATH`, only if it is missing. With Bash, a login profile that does not load `~/.bashrc` gets the line too |

Pass options after `sh -s --`:

```sh
# Install a specific version
curl -fsSL {site}/install.sh | sh -s -- --version 0.3.0-alpha.1

# Do not modify the shell profile
curl -fsSL {site}/install.sh | sh -s -- --no-path
```

## Desktop app dependencies

Most desktop environments include these libraries. The script lists any that are missing. On Debian and Ubuntu:

```sh
sudo apt-get install libx11-6 libxcursor1 libxi6 libxrandr2 \
  libxcb1 libxkbcommon0 libxkbcommon-x11-0 libwayland-client0 \
  libegl1 libgl1 libgl1-mesa-dri
```

On other distributions, install the packages that provide `libxkbcommon-x11.so.0`, `libEGL.so.1` and `libGL.so.1`. The `modelshot` command requires none of them.

## Manual installation

1. Download the file that ends in `x86_64-unknown-linux-gnu.zip` and its `.sha256` file from the [releases page]({repo}/releases).
2. Verify the checksum in the download directory. The output must end in `OK`:

   ```sh
   sha256sum -c modelshot-*-x86_64-unknown-linux-gnu.zip.sha256
   ```

3. Extract the package and start the app:

   ```sh
   unzip modelshot-*-x86_64-unknown-linux-gnu.zip
   cd modelshot-*-x86_64-unknown-linux-gnu
   ./modelshot-desktop
   ```

The programs run from any directory. If the shell reports `Permission denied`, run `chmod u+x modelshot modelshot-desktop` first.

## Windows Subsystem for Linux

Run the install script inside the Linux distribution. The desktop app requires WSLg, which is included in Windows 11 and in current versions of WSL.

An early preview closed when its window was resized under WSLg. This has not been retested. If it happens, use the [Windows package](page:setup-windows).

## Next steps

- [Quickstart](#quickstart)
- [Update](page:setup-update) or [uninstall](page:setup-uninstall)
- [Installation troubleshooting](page:setup-problems)
