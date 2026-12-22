---
title: Remove Modelshot
description: Remove the program, and delete your snapshots only if you want to.
---

Removing the program never deletes your snapshots, your benchmarks or your settings. That is a separate step.

## Remove the program

On Linux and macOS:

```sh
curl -fsSL {site}/install.sh | sh -s -- --uninstall
```

This command removes the programs, the menu entry and the line that the installer added to the profile of your shell.

On Windows, open **Settings → Apps → Installed apps**, look for **Modelshot** and choose **Uninstall**.

If you extracted the package by hand, delete its folder. If you built it with Cargo, see [Build from the source code](page:setup-from-source#update-and-remove).

## Delete your data

This deletes every snapshot, benchmark and report in the data folder, and nothing can bring them back. [Make a backup](#back-up-or-move-your-data) first if you are not sure.

1. Find the folder. It is `~/.local/share/modelshot` on Linux, `~/Library/Application Support/io.github.occarjlg6.Modelshot` on macOS and `%LOCALAPPDATA%\Modelshot\data` on Windows. If you set `MODELSHOT_HOME`, it is the folder you chose.
2. Look inside for anything you want to keep.
3. Delete it as you delete any other folder.

If you ticked the box to remember an [API key](#api-key), the key is in the password store of your system and not in this folder. Remove it in the application before you uninstall. You can also delete it later. Look for **Modelshot** in **Credential Manager** on Windows, or in **Passwords and Keys** on Linux. On macOS, Modelshot never keeps the key.
