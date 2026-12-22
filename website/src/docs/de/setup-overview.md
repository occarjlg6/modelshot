---
title: Modelshot installieren
description: Ein einziger Befehl installiert Modelshot unter Linux, macOS und Windows, ohne Administratorrechte.
---

Modelshot besteht aus einer Desktop-Anwendung und dem Befehl `modelshot`. Beide sind im selben Paket enthalten und verwenden dieselben Dateien. Sie brauchen kein Konto und keine Administratorrechte.

## Mit einem Befehl installieren

Unter Linux und macOS fügen Sie diesen Befehl in ein Terminal ein:

```sh
curl -fsSL {site}/install.sh | sh
```

Unter Windows fügen Sie diesen Befehl in PowerShell ein:

```powershell
irm {site}/install.ps1 | iex
```

Öffnen Sie danach **Modelshot** über das Menü Ihres Systems und wählen Sie **Run offline example** (Offline-Beispiel ausführen). Die Anwendung gibt es vorerst nur auf Englisch. Das Beispiel braucht keinen Schlüssel und keine Internetverbindung. Siehe [Ihre ersten fünf Minuten](#your-first-five-minutes).

Jedes System hat eine eigene Seite. Dort steht, was das Installationsskript ändert und wie Sie Modelshot von Hand installieren: [Linux](page:setup-linux), [macOS](page:setup-macos) und [Windows](page:setup-windows).

## Was das Installationsskript tut

1. Es sucht auf GitHub die neueste Version und lädt das Paket für Ihr System herunter.
2. Es vergleicht das Paket mit seiner SHA-256-Prüfsumme. Wenn die beiden nicht übereinstimmen, bricht es ab und öffnet nichts.
3. Es startet das neue Programm einmal, um zu prüfen, ob es auf Ihrem System läuft.
4. Es legt die Anwendung in einem Ordner Ihres Benutzerkontos ab (auf einem Mac im Ordner „Programme“), fügt sie dem Menü hinzu und macht den Befehl `modelshot` in neuen Terminals verfügbar.

Wenn ein Schritt fehlschlägt, ändert sich nichts, und eine bereits installierte Kopie funktioniert weiter. Zum [Aktualisieren](page:setup-update) führen Sie denselben Befehl erneut aus.

Sie können das Skript lesen, bevor Sie es ausführen: [install.sh]({site}/install.sh) und [install.ps1]({site}/install.ps1).

> Die SHA-256-Prüfsumme zeigt, dass der Download vollständig und seit seiner Veröffentlichung unverändert ist. Sie beweist nicht, wer ihn veröffentlicht hat. Die Pakete tragen noch keine Signatur eines verifizierten Herausgebers.

## Was Ihr Computer braucht

| System | Voraussetzung |
| --- | --- |
| Linux | Ein 64-Bit-Prozessor von Intel oder AMD (x86-64), glibc 2.35 oder neuer wie in Ubuntu 22.04, für das Fenster außerdem X11 oder Wayland mit OpenGL |
| macOS | Ein Apple-Chip oder ein Intel-Prozessor. Die Pakete werden für Apple-Chips unter macOS 26 und für Intel unter macOS 15 kompiliert und getestet |
| Windows | Ein 64-Bit-Windows mit Direct3D 12. Das Paket wird unter Windows Server 2025 getestet |

Das Programm belegt etwa 50 MB Speicherplatz. Der Befehl funktioniert auch ohne Bildschirm, zum Beispiel auf einem Server. Docker ist nur nötig, um [Rust-Programme auszuführen, die ein Modell schreibt](#code-execution).

Um ein echtes Modell zu befragen, brauchen Sie außerdem ein Konto bei einem Anbieter oder einen Modellserver auf Ihrem Computer. Siehe [Anbieter](#provider).

## Andere Möglichkeiten der Installation

- **Von Hand.** Laden Sie ein Paket von der [Seite mit den Versionen]({repo}/releases) herunter, vergleichen Sie seine Prüfsumme und entpacken Sie es. Die Seite zu jedem System erklärt, wie das geht.
- **Aus dem Quellcode.** Für andere Prozessoren und ältere Systeme. Siehe [Aus dem Quellcode kompilieren](page:setup-from-source).
- **Auf einem Computer ohne Internet.** Laden Sie das Paket auf einem anderen Computer herunter und kopieren Sie es herüber. Danach braucht Modelshot eine Internetverbindung nur, um ein Modell bei einem Cloud-Anbieter zu befragen oder den Marktplatz zu öffnen.
