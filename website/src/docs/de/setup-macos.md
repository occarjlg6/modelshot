---
title: Modelshot unter macOS
description: Installieren Sie Modelshot auf einem Mac mit Apple-Chip oder Intel-Prozessor, mit einem Befehl oder aus dem Paket.
---

Es gibt ein Paket für Macs mit Apple-Chip und eines für Macs mit Intel-Prozessor. Das Installationsskript wählt das richtige.

## Mit einem Befehl installieren

Öffnen Sie das **Terminal** und fügen Sie diesen Befehl ein:

```sh
curl -fsSL {site}/install.sh | sh
```

Öffnen Sie danach **Modelshot** im Ordner „Programme“ oder mit Spotlight. Öffnen Sie ein neues Terminal, um den Befehl `modelshot` zu verwenden.

Das Skript schreibt Folgendes:

| Ort | Was es ist |
| --- | --- |
| `/Applications/Modelshot.app` | Die Anwendung. Sie kommt nach `~/Applications`, wenn Ihr Benutzerkonto nicht in den ersten Ordner schreiben darf |
| `~/.local/lib/modelshot` | Der Befehl, die Anleitungen und die Lizenzen |
| `~/.local/bin/modelshot` | Ein Link auf den Befehl |
| Das Profil Ihrer Shell | Eine Zeile, die `~/.local/bin` in den `PATH` aufnimmt, nur wenn der Ordner dort gefehlt hat |

Optionen schreiben Sie hinter `sh -s --`:

```sh
# Eine bestimmte Version statt der neuesten
curl -fsSL {site}/install.sh | sh -s -- --version 0.3.0

# Das Profil der Shell nicht ändern
curl -fsSL {site}/install.sh | sh -s -- --no-path
```

> Die Anwendung ist noch nicht mit einer Apple Developer ID signiert und noch nicht von Apple beglaubigt. macOS prüft das bei Dateien, die ein Browser herunterlädt. Ein Terminal markiert seine Downloads nicht für diese Prüfung. Deshalb öffnet sich die Anwendung ohne Rückfrage, wenn Sie sie mit dem Befehl oben installieren. Wenn Sie das Paket mit einem Browser herunterladen, kann macOS sie blockieren. Verwenden Sie nur die Adresse auf dieser Seite.

## Von Hand installieren

1. Öffnen Sie **Apple-Menü → Über diesen Mac**. Bei einem Chip der M-Serie nehmen Sie die Datei, die auf `aarch64-apple-darwin.zip` endet. Bei einem Intel-Prozessor nehmen Sie `x86_64-apple-darwin.zip`. Beide liegen auf der [Seite mit den Versionen]({repo}/releases). Laden Sie auch die `.sha256`-Datei daneben herunter.
2. Vergleichen Sie das Paket mit dieser Datei, im Ordner des Downloads. Die Ausgabe muss auf `OK` enden:

   ```sh
   shasum -a 256 -c modelshot-*-apple-darwin.zip.sha256
   ```

3. Entpacken Sie das Paket und ziehen Sie **Modelshot.app** in den Ordner **Programme**. Die separate Datei `modelshot` ist der Befehl.
4. Wenn macOS die Anwendung blockiert, lesen Sie die Meldung genau. Apple erklärt, [wie Sie eine App von einem unbekannten Entwickler öffnen](https://support.apple.com/102445). Wenn eine Warnung sagt, dass die Anwendung beschädigt ist oder Schadsoftware enthält, löschen Sie sie.

## Nächste Schritte

- [Ihre ersten fünf Minuten](#your-first-five-minutes)
- Modelshot [aktualisieren](page:setup-update) oder [entfernen](page:setup-uninstall)
- [Probleme bei der Installation](page:setup-problems)
