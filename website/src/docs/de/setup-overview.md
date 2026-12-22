---
title: Modelshot installieren
description: Installieren Sie die Desktop-App und die Befehlszeile von Modelshot unter Linux, macOS und Windows.
---

Das Paket enthält die Desktop-App und den Befehl `modelshot`. Beide verwenden dieselben Dateien. Für die Installation sind weder ein Konto noch Administratorrechte erforderlich.

## Installationsskript

Unter Linux und macOS in einem Terminal ausführen:

```sh
curl -fsSL {site}/install.sh | sh
```

Unter Windows in PowerShell ausführen:

```powershell
irm {site}/install.ps1 | iex
```

Die App startet auf Englisch. Um [die Sprache zu ändern](#language), öffnen Sie **Settings**.

Um die Installation zu prüfen, öffnen Sie **Modelshot** und wählen Sie **Extras → Offline-Beispiel ausführen**. Es öffnet sich ein simulierter Vergleich, der weder API-Schlüssel noch Netzwerkverbindung benötigt. Wie Sie eigene Snapshots aufnehmen, zeigt der [Schnellstart](#quickstart).

Installierte Dateien, Optionen und die manuelle Installation sind auf den Seiten zu [Linux](page:setup-linux), [macOS](page:setup-macos) und [Windows](page:setup-windows) beschrieben.

## Ablauf der Installation

1. Das Skript sucht auf GitHub die neueste Version und lädt das Paket für Ihr System herunter.
2. Es vergleicht die SHA-256-Prüfsumme des Pakets mit dem veröffentlichten Wert. Bei einer Abweichung bricht die Installation ab.
3. Es führt die neue Version einmal aus, um zu prüfen, ob sie startet.
4. Es installiert die App für den aktuellen Benutzer, fügt einen Menüeintrag hinzu und stellt den Befehl `modelshot` in neuen Terminals bereit. Unter macOS liegt die App im Ordner „Programme“.

Schlägt ein Schritt fehl, bleibt eine vorhandene Installation unverändert. Zum [Aktualisieren](page:setup-update) führen Sie denselben Befehl erneut aus.

Der Quelltext beider Skripte ist öffentlich: [install.sh]({site}/install.sh) und [install.ps1]({site}/install.ps1).

> Die Prüfsumme bestätigt, dass der Download der veröffentlichten Datei entspricht. Sie weist den Herausgeber nicht nach. Die Pakete tragen noch keine verifizierte Signatur.

## Systemanforderungen

Modelshot belegt etwa 50 MB Speicherplatz. Die Befehlszeile läuft auch auf Servern ohne grafische Oberfläche.

| Betriebssystem | Anforderungen |
| --- | --- |
| Linux | 64-Bit-Prozessor von Intel oder AMD (x86-64) und glibc 2.35 oder neuer. Die Desktop-App erfordert außerdem X11 oder Wayland mit OpenGL |
| macOS | Prozessor mit Apple Silicon oder von Intel |
| Windows | 64-Bit-Windows auf einem Prozessor von Intel oder AMD. Die Desktop-App erfordert außerdem Direct3D 12 |

### Getestete Konfigurationen

Die Pakete werden unter Ubuntu 22.04, macOS 26 (Apple Silicon), macOS 15 (Intel) und Windows Server 2025 kompiliert und getestet.

### Optionale Abhängigkeiten

- **Docker**, um [von einem Modell erzeugten Rust-Code auszuführen](#code-execution).
- **Ein API-Schlüssel oder ein lokaler Modellserver**, um ein echtes Modell zu testen. Siehe [Anbieter](#provider).

Das Offline-Beispiel benötigt beides nicht.

## Weitere Installationsmethoden

- **Manuelle Installation.** Laden Sie ein Paket von der [Seite mit den Versionen]({repo}/releases) herunter, prüfen Sie die Prüfsumme und entpacken Sie es. Die Schritte stehen auf der Seite zum jeweiligen System.
- **Aus dem Quellcode.** Für andere Prozessoren und ältere Systeme. Siehe [Aus dem Quellcode kompilieren](page:setup-from-source).
- **Offline-Installation.** Laden Sie das Paket auf einem anderen Computer herunter und kopieren Sie es. Nach der Installation benötigen nur Cloud-Anbieter und der Marktplatz eine Netzwerkverbindung.
