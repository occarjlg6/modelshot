---
title: Modelshot aktualisieren
description: Aktualisieren Sie Modelshot, prüfen Sie die installierte Version oder installieren Sie eine ältere.
---

Modelshot sucht nicht automatisch nach Updates und installiert keine.

## Aktualisieren

Führen Sie das Installationsskript erneut aus. Es ersetzt die Programme und behält Snapshots, Benchmarks und Einstellungen bei.

Unter Linux und macOS:

```sh
curl -fsSL {site}/install.sh | sh
```

Unter Windows, nachdem Sie Modelshot geschlossen haben:

```powershell
irm {site}/install.ps1 | iex
```

Schlägt der Download oder die Prüfung fehl, bleibt die installierte Version unverändert.

Nach einer manuellen Installation entpacken Sie das neue Paket in einen neuen Ordner und löschen den alten. Ihre Daten liegen an einem anderen Ort. Siehe [Datenordner](#data-folder).

## Installierte Version prüfen

```sh
modelshot --version
```

Wählen Sie in der App **Extras → Über Modelshot**. Die Änderungen jeder Version stehen auf der [Seite mit den Versionen]({repo}/releases).

## Ältere Version installieren

Unter Linux und macOS:

```sh
curl -fsSL {site}/install.sh | sh -s -- --version 0.3.0
```

Unter Windows:

```powershell
$env:MODELSHOT_VERSION = '0.3.0'
irm {site}/install.ps1 | iex
```

Eine ältere Version kann Dateien einer neueren möglicherweise nicht öffnen. Sie ändert diese Dateien nicht. [Sichern Sie Ihre Daten](#back-up-or-move-your-data), bevor Sie eine ältere Version installieren.
