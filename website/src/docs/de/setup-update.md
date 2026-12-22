---
title: Modelshot aktualisieren
description: So aktualisieren Sie Modelshot, kehren zu einer früheren Version zurück und behalten Ihre Snapshots.
---

Modelshot sucht nie nach Aktualisierungen und ändert sich nie von selbst. Sie bestimmen den Zeitpunkt.

## Aktualisieren

Führen Sie den Befehl aus, mit dem Sie Modelshot installiert haben. Er ersetzt das Programm. Ihre Snapshots, Benchmarks und Einstellungen bleiben erhalten.

Unter Linux und macOS:

```sh
curl -fsSL {site}/install.sh | sh
```

Unter Windows, nachdem Sie Modelshot geschlossen haben:

```powershell
irm {site}/install.ps1 | iex
```

Wenn der Download oder die Prüfung fehlschlägt, bleibt Ihre bisherige Kopie erhalten.

Wenn Sie das Paket von Hand installiert haben, entpacken Sie das neue in einen neuen Ordner und löschen Sie den alten Ordner. Ihre Daten liegen woanders, es geht also nichts verloren. Siehe [Datenordner](#data-folder).

## Installierte Version anzeigen

```sh
modelshot --version
```

Öffnen Sie in der Anwendung **Tools** (Extras) und wählen Sie **About Modelshot**. Was sich in jeder Version geändert hat, steht auf der [Seite mit den Versionen]({repo}/releases).

## Zu einer früheren Version zurückkehren

Unter Linux und macOS:

```sh
curl -fsSL {site}/install.sh | sh -s -- --version 0.3.0
```

Unter Windows:

```powershell
$env:MODELSHOT_VERSION = '0.3.0'
irm {site}/install.ps1 | iex
```

Eine frühere Version kann Dateien ablehnen, die eine neuere geschrieben hat. Sie ändert diese Dateien nie, deshalb lassen sie sich nach dem Aktualisieren wieder öffnen. [Legen Sie am besten eine Sicherung an](#back-up-or-move-your-data), bevor Sie zurückkehren.
