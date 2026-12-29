---
title: Modelshot aktualisieren
description: Aktualisieren Sie Modelshot, prüfen Sie die installierte Version oder installieren Sie eine ältere.
---

Modelshot sucht nicht automatisch nach Updates und installiert keine.

## Aktualisieren

Führen Sie das Installationsskript erneut aus. Es ersetzt die Programme und behält Tests, Fragenkataloge und Einstellungen bei. Schließen Sie unter Windows zuerst Modelshot.

```sh
curl -fsSL {site}/install.sh | sh
```

```powershell
irm {site}/install.ps1 | iex
```

Schlägt der Download oder die Prüfung fehl, bleibt die installierte Version unverändert.

Nach einer manuellen Installation entpacken Sie das neue Paket in einen neuen Ordner und löschen den alten. Ihre Daten liegen an einem anderen Ort. Siehe [Datenordner](#data-folder).

## Installierte Version prüfen

```sh
modelshot --version
```

Öffnen Sie in der App **Menü → Einstellungen** und wählen Sie **Version anzeigen**. Die Änderungen jeder Version stehen auf der [Seite mit den Versionen]({repo}/releases).

## Ältere Version installieren

Geben Sie die Version beim Ausführen des Installationsskripts an:

```sh
curl -fsSL {site}/install.sh | sh -s -- --version 0.3.0-alpha.1
```

```powershell
$env:MODELSHOT_VERSION = '0.3.0-alpha.1'
irm {site}/install.ps1 | iex
```

Eine ältere Version kann Dateien einer neueren möglicherweise nicht öffnen. Sie ändert diese Dateien nicht. [Sichern Sie Ihre Daten](#back-up-or-move-your-data), bevor Sie eine ältere Version installieren.
