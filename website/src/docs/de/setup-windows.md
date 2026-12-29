---
title: Installation unter Windows
description: Installieren Sie Modelshot unter Windows über PowerShell oder aus dem Paket, ohne Administratorrechte.
---

Das Paket unterstützt 64-Bit-Windows. Die Desktop-App erfordert Direct3D 12. Visual C++, WSL und Rust sind nicht erforderlich.

## Installationsskript

In **PowerShell** ausführen:

```powershell
irm {site}/install.ps1 | iex
```

Öffnen Sie danach **Modelshot** über das Startmenü. Der Befehl `modelshot` ist im aktuellen und in neuen Terminals verfügbar.

Das Skript nimmt folgende Änderungen vor, alle für den aktuellen Benutzer:

| Ort | Inhalt |
| --- | --- |
| `%LOCALAPPDATA%\Programs\Modelshot` | Programme, Dokumentation und Lizenzen |
| Startmenü | Eine Verknüpfung |
| `PATH` des Benutzers | Der Programmordner |
| **Einstellungen → Apps** | Ein Eintrag, der die Version anzeigt und Modelshot deinstalliert |

So installieren Sie eine bestimmte Version:

```powershell
$env:MODELSHOT_VERSION = '0.3.0-alpha.1'
irm {site}/install.ps1 | iex
```

> Die Programme tragen noch keine verifizierte Signatur. Windows prüft Dateien, die ein Browser heruntergeladen hat, nicht aber Downloads aus PowerShell. Eine mit dem Skript installierte App öffnet sich deshalb ohne Warnung, während Windows bei einem im Browser heruntergeladenen Paket eine Warnung anzeigen kann. Führen Sie das Skript nur von der Adresse auf dieser Seite aus.

## Manuelle Installation

1. Laden Sie von der [Seite mit den Versionen]({repo}/releases) die Datei mit der Endung `x86_64-pc-windows-msvc.zip` und die zugehörige `.sha256`-Datei herunter.
2. Vergleichen Sie beide Werte in PowerShell im Download-Ordner. Sie müssen übereinstimmen, Groß- und Kleinschreibung spielt keine Rolle:

   ```powershell
   (Get-FileHash modelshot-*-windows-msvc.zip).Hash
   Get-Content modelshot-*-windows-msvc.zip.sha256
   ```

3. Klicken Sie mit der rechten Maustaste auf die ZIP-Datei, wählen Sie **Alle extrahieren** und öffnen Sie `modelshot-desktop.exe` im neuen Ordner. `modelshot.exe` ist das Befehlszeilenprogramm.
4. Beim ersten Start meldet Windows möglicherweise, dass es den Computer geschützt hat, weil es den Herausgeber nicht kennt. Wenn die beiden Werte übereinstimmten, wählen Sie **Weitere Informationen** und dann **Trotzdem ausführen**.

Entpacken Sie die ZIP-Datei, bevor Sie die Programme ausführen.

> [Smart App Control](https://support.microsoft.com/windows/security/threat-malware-protection/smart-app-control-frequently-asked-questions) in Windows 11 blockiert alle Apps ohne verifizierte Signatur und lässt keine Ausnahme für eine einzelne App zu. Ist es eingeschaltet, startet Modelshot nicht, unabhängig von der Art der Installation.

## Windows auf Arm

Es gibt kein Arm-Paket. Das Skript installiert das Intel-Paket, das Windows 11 per Emulation ausführt. Diese Konfiguration wurde nicht getestet.

## Nächste Schritte

- [Schnellstart](#quickstart)
- [Aktualisieren](page:setup-update) oder [deinstallieren](page:setup-uninstall)
- [Fehlerbehebung bei der Installation](page:setup-problems)
