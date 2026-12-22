---
title: Modelshot unter Windows
description: Installieren Sie Modelshot unter Windows mit PowerShell oder aus dem Paket, ohne Administratorrechte.
---

Das Paket ist für ein 64-Bit-Windows mit Direct3D 12. Es enthält alles Nötige. Sie müssen also weder Visual C++ noch WSL noch Rust installieren.

## Mit einem Befehl installieren

Öffnen Sie **PowerShell** über das Startmenü und fügen Sie diesen Befehl ein:

```powershell
irm {site}/install.ps1 | iex
```

Öffnen Sie danach **Modelshot** über das Startmenü. Der Befehl `modelshot` funktioniert sofort, im selben Terminal und in neuen.

Das Skript schreibt Folgendes, alles in Ihrem Benutzerkonto:

| Ort | Was es ist |
| --- | --- |
| `%LOCALAPPDATA%\Programs\Modelshot` | Die Programme, die Anleitungen und die Lizenzen |
| Das Startmenü | Eine Verknüpfung |
| Der `PATH` Ihres Benutzerkontos | Der Ordner der Programme |
| **Einstellungen → Apps** | Ein Eintrag, um die Version zu sehen und das Programm zu entfernen |

So installieren Sie eine bestimmte Version statt der neuesten:

```powershell
$env:MODELSHOT_VERSION = '0.3.0'
irm {site}/install.ps1 | iex
```

> Die Programme tragen noch keine Signatur eines verifizierten Herausgebers. Windows prüft Dateien, die ein Browser herunterlädt. PowerShell markiert seine Downloads nicht für diese Prüfung. Deshalb öffnet sich die Anwendung ohne Rückfrage, wenn Sie sie mit dem Befehl oben installieren. Wenn Sie das Paket mit einem Browser herunterladen, kann Windows eine Warnung anzeigen. Verwenden Sie nur die Adresse auf dieser Seite.

## Von Hand installieren

1. Laden Sie von der [Seite mit den Versionen]({repo}/releases) die Datei herunter, die auf `x86_64-pc-windows-msvc.zip` endet, und die `.sha256`-Datei daneben.
2. Vergleichen Sie die beiden Werte in PowerShell, im Ordner des Downloads. Sie müssen gleich sein. Groß- und Kleinschreibung spielt keine Rolle:

   ```powershell
   (Get-FileHash modelshot-*-windows-msvc.zip).Hash
   Get-Content modelshot-*-windows-msvc.zip.sha256
   ```

3. Klicken Sie mit der rechten Maustaste auf die ZIP-Datei, wählen Sie **Alle extrahieren** und öffnen Sie `modelshot-desktop.exe` im neuen Ordner. `modelshot.exe` ist der Befehl für ein Terminal.

Starten Sie die Programme nicht direkt in der ZIP-Datei. Entpacken Sie sie zuerst.

## Windows auf Arm

Für Arm-Prozessoren gibt es kein Paket. Windows 11 kann auf ihnen Programme für Intel-Prozessoren ausführen, und das Installationsskript verwendet dort das Paket für Intel. Bisher hat niemand Modelshot dort getestet.

## Nächste Schritte

- [Ihre ersten fünf Minuten](#your-first-five-minutes)
- Modelshot [aktualisieren](page:setup-update) oder [entfernen](page:setup-uninstall)
- [Probleme bei der Installation](page:setup-problems)
