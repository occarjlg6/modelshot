---
title: Installation unter Linux
description: Installieren Sie Modelshot unter Linux mit dem Skript oder aus dem Paket, einschließlich der Bibliotheken für die grafische Oberfläche.
---

Das Paket unterstützt 64-Bit-Prozessoren von Intel und AMD (x86-64) mit glibc 2.35 oder neuer. Dazu gehören Ubuntu 22.04, Debian 12, Fedora 36 und neuere Versionen.

## Installationsskript

```sh
curl -fsSL {site}/install.sh | sh
```

Das Skript benötigt `curl` oder `wget` sowie `unzip` oder `python3`. Öffnen Sie nach der Installation ein neues Terminal, um den Befehl `modelshot` zu verwenden.

Es schreibt folgende Dateien, alle in Ihrem Home-Verzeichnis:

| Pfad | Inhalt |
| --- | --- |
| `~/.local/lib/modelshot` | Programme, Dokumentation und Lizenzen |
| `~/.local/bin/modelshot` und `modelshot-desktop` | Verknüpfungen zu beiden Programmen |
| `~/.local/share/applications` | Menüeintrag |
| `~/.local/share/icons` | Symbol |
| Profil Ihrer Shell | Eine Zeile, die `~/.local/bin` zum `PATH` hinzufügt, sofern sie fehlt. Bei Bash erhält auch ein Login-Profil, das `~/.bashrc` nicht lädt, die Zeile |

Optionen stehen nach `sh -s --`:

```sh
# Eine bestimmte Version installieren
curl -fsSL {site}/install.sh | sh -s -- --version 0.3.0-alpha.1

# Das Shell-Profil nicht ändern
curl -fsSL {site}/install.sh | sh -s -- --no-path
```

## Bibliotheken für die grafische Oberfläche

Die meisten Desktop-Umgebungen enthalten diese Bibliotheken bereits. Fehlende nennt das Skript. Unter Debian und Ubuntu:

```sh
sudo apt-get install libx11-6 libxcursor1 libxi6 libxrandr2 \
  libxcb1 libxkbcommon0 libxkbcommon-x11-0 libwayland-client0 \
  libegl1 libgl1 libgl1-mesa-dri
```

Installieren Sie unter anderen Distributionen die Pakete mit `libxkbcommon-x11.so.0`, `libEGL.so.1` und `libGL.so.1`. Der Befehl `modelshot` benötigt keine davon.

## Manuelle Installation

1. Laden Sie von der [Seite mit den Versionen]({repo}/releases) die Datei mit der Endung `x86_64-unknown-linux-gnu.zip` und die zugehörige `.sha256`-Datei herunter.
2. Prüfen Sie die Prüfsumme im Download-Verzeichnis. Die Ausgabe muss auf `OK` enden:

   ```sh
   sha256sum -c modelshot-*-x86_64-unknown-linux-gnu.zip.sha256
   ```

3. Entpacken Sie das Paket und starten Sie die App:

   ```sh
   unzip modelshot-*-x86_64-unknown-linux-gnu.zip
   cd modelshot-*-x86_64-unknown-linux-gnu
   ./modelshot-desktop
   ```

Die Programme laufen aus jedem Verzeichnis. Meldet die Shell `Permission denied`, führen Sie zuerst `chmod u+x modelshot modelshot-desktop` aus.

## Windows Subsystem for Linux

Führen Sie das Installationsskript innerhalb der Linux-Distribution aus. Die Desktop-App erfordert WSLg, das in Windows 11 und aktuellen WSL-Versionen enthalten ist.

Eine frühe Vorabversion wurde unter WSLg beim Ändern der Fenstergröße beendet. Das wurde nicht erneut getestet. Verwenden Sie in diesem Fall das [Windows-Paket](page:setup-windows).

## Nächste Schritte

- [Schnellstart](#quickstart)
- [Aktualisieren](page:setup-update) oder [deinstallieren](page:setup-uninstall)
- [Fehlerbehebung bei der Installation](page:setup-problems)
