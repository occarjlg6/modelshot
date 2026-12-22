---
title: Modelshot on macOS
description: Install Modelshot on a Mac with Apple silicon or Intel, with one command or from the package.
---

There is one package for Apple silicon and one for Intel. The installer chooses the right one.

## Install with one command

Open **Terminal** and paste this:

```sh
curl -fsSL {site}/install.sh | sh
```

Then open **Modelshot** from Applications or with Spotlight. Open a new terminal to use the command `modelshot`.

What it writes:

| Place | What it is |
| --- | --- |
| `/Applications/Modelshot.app` | The application. It goes to `~/Applications` if your user cannot write in the first folder |
| `~/.local/lib/modelshot` | The command, the guides and the licenses |
| `~/.local/bin/modelshot` | A link to the command |
| The profile of your shell | One line that adds `~/.local/bin` to the `PATH`, only if it was missing |

Add options after `sh -s --`:

```sh
# One version instead of the latest
curl -fsSL {site}/install.sh | sh -s -- --version 0.3.0

# Leave the profile of the shell alone
curl -fsSL {site}/install.sh | sh -s -- --no-path
```

> The application is not yet signed with an Apple Developer ID or notarized. macOS checks that for files that a browser downloads, and a terminal does not mark its downloads for that check. So the application opens without a question when you install it with the command above, and macOS may stop it when you download the package with a browser. Use only the address on this page.

## Install by hand

1. Open **Apple menu → About This Mac**. For an M-series chip, take the file that ends in `aarch64-apple-darwin.zip`. For an Intel processor, take `x86_64-apple-darwin.zip`. They are on the [releases page]({repo}/releases), each with a `.sha256` file. Take that file too.
2. Compare the package with that file, in the folder of the download. The answer must end in `OK`:

   ```sh
   shasum -a 256 -c modelshot-*-apple-darwin.zip.sha256
   ```

3. Extract the package and drag **Modelshot.app** to **Applications**. The separate file `modelshot` is the command.
4. If macOS does not let you open it, read the exact message. Apple explains [how to open an app from an unknown developer](https://support.apple.com/102445). If a warning says that the application is damaged or contains malware, delete it.

## Next

- [Your first five minutes](#your-first-five-minutes)
- [Update](page:setup-update) or [remove](page:setup-uninstall) Modelshot
- [Installation problems](page:setup-problems)
