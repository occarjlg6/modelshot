---
title: Update Modelshot
description: How to update Modelshot, go back to an earlier version and keep your snapshots.
---

Modelshot never looks for updates and never changes by itself. You decide when.

## Update

Run the command that you used to install it. It replaces the program and keeps your snapshots, benchmarks and settings.

On Linux and macOS:

```sh
curl -fsSL {site}/install.sh | sh
```

On Windows, after you close Modelshot:

```powershell
irm {site}/install.ps1 | iex
```

If the download or the check fails, the copy you have stays in place.

If you installed the package by hand, extract the new one into a new folder and delete the old folder. Your data is somewhere else, so nothing is lost. See [Data folder](#data-folder).

## See which version you have

```sh
modelshot --version
```

In the application, open **Tools** and choose **About Modelshot**. What changed in each version is on the [releases page]({repo}/releases).

## Go back to an earlier version

On Linux and macOS:

```sh
curl -fsSL {site}/install.sh | sh -s -- --version 0.3.0
```

On Windows:

```powershell
$env:MODELSHOT_VERSION = '0.3.0'
irm {site}/install.ps1 | iex
```

An earlier version may refuse files that a newer one wrote. It never changes them, so they open again after you update. To be safe, [make a backup](#back-up-or-move-your-data) before you go back.
