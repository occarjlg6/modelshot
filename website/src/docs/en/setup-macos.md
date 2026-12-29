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
curl -fsSL {site}/install.sh | sh -s -- --version 0.3.0-alpha.1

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
4. Open **Modelshot**. The first time, macOS blocks apps downloaded in a browser that are not notarized, like this one. The message has the title *“Modelshot” Not Opened* and says: *Apple could not verify “Modelshot” is free of malware that may harm your Mac or compromise your privacy.*

   This means that Apple has not checked the app, not that it found malware. The wording depends on the macOS version. If the checksum matched:

   1. Select **Done**, not **Move to Trash**.
   2. Open **System Settings → Privacy & Security** and scroll down to **Security**.
   3. Select **Open Anyway** and confirm. The button is available for about an hour after the app was blocked.

   See Apple’s guide to [opening apps safely](https://support.apple.com/102445).

> If macOS says that the app **is damaged** or **will damage your computer**, do not open it. Delete the app and the package.

## Next steps

- [Quickstart](#quickstart)
- [Update](page:setup-update) or [uninstall](page:setup-uninstall)
- [Installation troubleshooting](page:setup-problems)
