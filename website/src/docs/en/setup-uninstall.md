---
title: Uninstall Modelshot
description: Uninstall Modelshot and, optionally, delete its data.
---

Uninstalling Modelshot does not delete your snapshots, benchmarks or settings.

## Uninstall the programs

On Linux and macOS:

```sh
curl -fsSL {site}/install.sh | sh -s -- --uninstall
```

This removes the programs, the menu entry and the line added to your shell profile.

On Windows, open **Settings → Apps → Installed apps**, find **Modelshot** and select **Uninstall**.

After a manual installation, delete the extracted folder. For a Cargo installation, see [Build from source](page:setup-from-source#update-or-uninstall).

## Delete your data

This permanently deletes every snapshot, benchmark and report in the data folder. [Back up your data](#back-up-or-move-your-data) first if you may need it.

1. Locate the data folder: `~/.local/share/modelshot` on Linux, `~/Library/Application Support/io.github.occarjlg6.Modelshot` on macOS or `%LOCALAPPDATA%\Modelshot\data` on Windows. If `MODELSHOT_HOME` is set, the data is in that folder.
2. Copy any files that you want to keep.
3. Delete the folder.

A remembered [API key](#api-key) is stored in the system password store, not in this folder. Remove it in the app before you uninstall, or later by deleting the **Modelshot** entry in **Credential Manager** on Windows or in **Passwords and Keys** on Linux. On macOS, Modelshot does not store API keys.
