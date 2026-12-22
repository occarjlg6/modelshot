---
title: Modelshot deinstallieren
description: Deinstallieren Sie Modelshot und löschen Sie auf Wunsch die zugehörigen Daten.
---

Beim Deinstallieren bleiben Snapshots, Benchmarks und Einstellungen erhalten.

## Programme deinstallieren

Unter Linux und macOS:

```sh
curl -fsSL {site}/install.sh | sh -s -- --uninstall
```

Der Befehl entfernt die Programme, den Menüeintrag und die Zeile im Profil Ihrer Shell.

Öffnen Sie unter Windows **Einstellungen → Apps → Installierte Apps**, suchen Sie **Modelshot** und wählen Sie **Deinstallieren**.

Nach einer manuellen Installation löschen Sie den entpackten Ordner. Für eine Installation mit Cargo siehe [Aus dem Quellcode kompilieren](page:setup-from-source#update-or-uninstall).

## Daten löschen

Dieser Schritt löscht alle Snapshots, Benchmarks und Berichte im Datenordner endgültig. [Sichern Sie Ihre Daten](#back-up-or-move-your-data) vorher, falls Sie sie noch benötigen.

1. Suchen Sie den Datenordner: `~/.local/share/modelshot` unter Linux, `~/Library/Application Support/io.github.occarjlg6.Modelshot` unter macOS oder `%LOCALAPPDATA%\Modelshot\data` unter Windows. Ist `MODELSHOT_HOME` gesetzt, liegen die Daten in diesem Ordner.
2. Kopieren Sie die Dateien, die Sie behalten möchten.
3. Löschen Sie den Ordner.

Ein gespeicherter [API-Schlüssel](#api-key) liegt im Passwortspeicher des Systems und nicht in diesem Ordner. Entfernen Sie ihn vor dem Deinstallieren in der App oder später, indem Sie den Eintrag **Modelshot** in der **Anmeldeinformationsverwaltung** (Windows) oder in **Passwörter und Verschlüsselung** (Linux) löschen. Unter macOS speichert Modelshot keine API-Schlüssel.
