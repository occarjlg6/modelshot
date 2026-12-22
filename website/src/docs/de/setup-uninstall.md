---
title: Modelshot entfernen
description: Entfernen Sie das Programm und löschen Sie Ihre Snapshots nur, wenn Sie das möchten.
---

Wenn Sie das Programm entfernen, werden Ihre Snapshots, Ihre Benchmarks und Ihre Einstellungen nie gelöscht. Das Löschen ist ein eigener Schritt.

## Programm entfernen

Unter Linux und macOS:

```sh
curl -fsSL {site}/install.sh | sh -s -- --uninstall
```

Dieser Befehl entfernt die Programme, den Menüeintrag und die Zeile, die das Installationsskript in das Profil Ihrer Shell geschrieben hat.

Unter Windows öffnen Sie **Einstellungen → Apps → Installierte Apps**, suchen Sie **Modelshot** und wählen Sie **Deinstallieren**.

Wenn Sie das Paket von Hand entpackt haben, löschen Sie seinen Ordner. Wenn Sie Modelshot mit Cargo kompiliert haben, lesen Sie [Aus dem Quellcode kompilieren](page:setup-from-source#update-and-remove).

## Ihre Daten löschen

Damit löschen Sie alle Snapshots, Benchmarks und Berichte im Datenordner. Sie lassen sich nicht wiederherstellen. [Legen Sie zuerst eine Sicherung an](#back-up-or-move-your-data), wenn Sie sich nicht sicher sind.

1. Suchen Sie den Ordner. Unter Linux ist es `~/.local/share/modelshot`, unter macOS `~/Library/Application Support/io.github.occarjlg6.Modelshot` und unter Windows `%LOCALAPPDATA%\Modelshot\data`. Wenn Sie `MODELSHOT_HOME` gesetzt haben, ist es der Ordner, den Sie gewählt haben.
2. Sehen Sie nach, ob Sie etwas darin behalten möchten.
3. Löschen Sie ihn wie jeden anderen Ordner.

Wenn Sie das Kästchen zum Merken eines [API-Schlüssels](#api-key) angekreuzt haben, liegt der Schlüssel im Passwortspeicher Ihres Systems und nicht in diesem Ordner. Entfernen Sie ihn in der Anwendung, bevor Sie sie deinstallieren. Sie können ihn auch später löschen. Suchen Sie dazu nach **Modelshot**, unter Windows in der **Anmeldeinformationsverwaltung** und unter Linux in **Passwörter und Schlüssel**. Unter macOS speichert Modelshot den Schlüssel nie.
