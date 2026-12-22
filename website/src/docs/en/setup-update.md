---
title: Update Modelshot
description: Update Modelshot, check the installed version or install an earlier one.
---

Modelshot does not check for updates or install them automatically.

## Update

Run the install script again. It replaces the programs and keeps your snapshots, benchmarks and settings.

On Linux and macOS:

```sh
curl -fsSL {site}/install.sh | sh
```

On Windows, close Modelshot first:

```powershell
irm {site}/install.ps1 | iex
```

If the download or the verification fails, the installed version is left unchanged.

After a manual installation, extract the new package into a new folder and delete the old one. Your data is stored separately. See [Data folder](#data-folder).

## Check the installed version

```sh
modelshot --version
```

In the app, select **Tools → About Modelshot**. Release notes are on the [releases page]({repo}/releases).

## Install an earlier version

On Linux and macOS:

```sh
curl -fsSL {site}/install.sh | sh -s -- --version 0.3.0
```

On Windows:

```powershell
$env:MODELSHOT_VERSION = '0.3.0'
irm {site}/install.ps1 | iex
```

An earlier version may refuse to open files written by a later one. It does not modify them. [Back up your data](#back-up-or-move-your-data) before you downgrade.
