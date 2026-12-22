---
title: Install on macOS
description: Install Modelshot on a Mac with Apple silicon or Intel, with the install script or from the package.
---

There are separate packages for Apple silicon and Intel. The install script selects the right one.

## Install script

Run in **Terminal**:

```sh
curl -fsSL {site}/install.sh | sh
```

Then open **Modelshot** from Applications or Spotlight. Open a new terminal to use the `modelshot` command.

The script writes these files:

| Path | Contents |
| --- | --- |
| `/Applications/Modelshot.app` | Desktop app. Installed in `~/Applications` if your user cannot write to `/Applications` |
| `~/.local/lib/modelshot` | Command, documentation and licenses |
| `~/.local/bin/modelshot` | Link to the command |
| Your shell profile | One line that adds `~/.local/bin` to `PATH`, only if it is missing |

Pass options after `sh -s --`:

```sh
# Install a specific version
curl -fsSL {site}/install.sh | sh -s -- --version 0.3.0

# Do not modify the shell profile
curl -fsSL {site}/install.sh | sh -s -- --no-path
```

> The app is not signed with an Apple Developer ID or notarized yet. macOS runs that check on files downloaded by a browser, but not on files downloaded from a terminal. An app installed with the script therefore opens without a warning, while macOS may block one from a package downloaded in a browser. Run the script only from the address on this page.

## Manual installation

1. From the [releases page]({repo}/releases), download the package for your Mac and its `.sha256` file: `aarch64-apple-darwin.zip` for Apple silicon, `x86_64-apple-darwin.zip` for Intel. **Apple menu → About This Mac** shows the processor.
2. Verify the checksum in the download directory. The output must end in `OK`:

   ```sh
   shasum -a 256 -c modelshot-*-apple-darwin.zip.sha256
   ```

3. Extract the package and drag **Modelshot.app** to **Applications**. The separate `modelshot` file is the command.
4. If macOS blocks the app, read the exact message. See Apple’s guide to [opening an app from an unknown developer](https://support.apple.com/102445). If the message says that the app is damaged or contains malware, delete it.

## Next steps

- [Quickstart](#your-first-five-minutes)
- [Update](page:setup-update) or [uninstall](page:setup-uninstall)
- [Installation troubleshooting](page:setup-problems)
