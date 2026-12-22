---
title: Modelshot unter Linux
description: Wie Sie Modelshot unter Linux mit einem Befehl oder aus dem Paket installieren und welche Bibliotheken das Fenster braucht.
---

Das Paket ist für Systeme mit einem 64-Bit-Prozessor von Intel oder AMD (x86-64) und glibc 2.35 oder neuer. Ubuntu 22.04, Debian 12, Fedora 36 und alle neueren Versionen erfüllen das.

## Mit einem Befehl installieren

```sh
curl -fsSL {site}/install.sh | sh
```

Das Installationsskript braucht `curl` oder `wget` und zum Öffnen des Pakets `unzip` oder `python3`. Öffnen Sie danach ein neues Terminal, um den Befehl `modelshot` zu verwenden.

Das Skript schreibt Folgendes, alles in Ihren persönlichen Ordner:

| Ort | Was es ist |
| --- | --- |
| `~/.local/lib/modelshot` | Die Programme, die Anleitungen und die Lizenzen |
| `~/.local/bin/modelshot` und `modelshot-desktop` | Links auf die beiden Programme |
| `~/.local/share/applications` | Der Eintrag im Menü |
| `~/.local/share/icons` | Das Symbol |
| Das Profil Ihrer Shell | Eine Zeile, die `~/.local/bin` in den `PATH` aufnimmt, nur wenn der Ordner dort gefehlt hat |

Optionen schreiben Sie hinter `sh -s --`:

```sh
# Eine bestimmte Version statt der neuesten
curl -fsSL {site}/install.sh | sh -s -- --version 0.3.0

# Das Profil der Shell nicht ändern
curl -fsSL {site}/install.sh | sh -s -- --no-path
```

## Bibliotheken für das Fenster

Die meisten Desktop-Umgebungen haben sie schon. Das Installationsskript sagt Ihnen, wenn welche fehlen. Unter Debian und Ubuntu:

```sh
sudo apt-get install libx11-6 libxcursor1 libxi6 libxrandr2 \
  libxcb1 libxkbcommon0 libxkbcommon-x11-0 libwayland-client0 \
  libegl1 libgl1 libgl1-mesa-dri
```

Bei anderen Distributionen suchen Sie nach den Paketen, die `libxkbcommon-x11.so.0`, `libEGL.so.1` und `libGL.so.1` enthalten. Der Befehl `modelshot` braucht keine davon.

## Von Hand installieren

1. Laden Sie von der [Seite mit den Versionen]({repo}/releases) die Datei herunter, die auf `x86_64-unknown-linux-gnu.zip` endet, und die `.sha256`-Datei daneben.
2. Vergleichen Sie die beiden Dateien im Ordner des Downloads. Die Ausgabe muss auf `OK` enden:

   ```sh
   sha256sum -c modelshot-*-x86_64-unknown-linux-gnu.zip.sha256
   ```

3. Entpacken Sie das Paket und starten Sie die Anwendung:

   ```sh
   unzip modelshot-*-x86_64-unknown-linux-gnu.zip
   cd modelshot-*-x86_64-unknown-linux-gnu
   ./modelshot-desktop
   ```

Die Programme funktionieren in jedem Ordner. Wenn das Terminal `Permission denied` meldet (auf Deutsch `Keine Berechtigung`), führen Sie zuerst `chmod u+x modelshot modelshot-desktop` aus.

## Windows-Subsystem für Linux

Verwenden Sie denselben Befehl in der Linux-Distribution. Das Fenster braucht WSLg, das zu Windows 11 und zu aktuellen Versionen von WSL gehört. In einer frühen Vorabversion schloss sich das Fenster unter WSLg, wenn seine Größe geändert wurde. Bisher hat niemand geprüft, ob das noch passiert. Falls ja, verwenden Sie stattdessen das [Windows-Paket](page:setup-windows).

## Nächste Schritte

- [Ihre ersten fünf Minuten](#your-first-five-minutes)
- Modelshot [aktualisieren](page:setup-update) oder [entfernen](page:setup-uninstall)
- [Probleme bei der Installation](page:setup-problems)
