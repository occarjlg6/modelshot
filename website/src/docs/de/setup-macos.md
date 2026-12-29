---
title: Installation unter macOS
description: Installieren Sie Modelshot auf einem Mac mit Apple Silicon oder Intel-Prozessor, mit dem Skript oder aus dem Paket.
---

Für Apple Silicon und Intel gibt es getrennte Pakete. Das Installationsskript wählt das passende aus.

## Installationsskript

Im **Terminal** ausführen:

```sh
curl -fsSL {site}/install.sh | sh
```

Öffnen Sie danach **Modelshot** über „Programme“ oder Spotlight. Für den Befehl `modelshot` öffnen Sie ein neues Terminal.

Das Skript schreibt folgende Dateien:

| Pfad | Inhalt |
| --- | --- |
| `/Applications/Modelshot.app` | Desktop-App. Liegt in `~/Applications`, wenn Ihr Benutzer nicht in `/Applications` schreiben darf |
| `~/.local/lib/modelshot` | Befehl, Dokumentation und Lizenzen |
| `~/.local/bin/modelshot` | Verknüpfung zum Befehl |
| Profil Ihrer Shell | Eine Zeile, die `~/.local/bin` zum `PATH` hinzufügt, sofern sie fehlt |

Optionen stehen nach `sh -s --`:

```sh
# Eine bestimmte Version installieren
curl -fsSL {site}/install.sh | sh -s -- --version 0.3.0-alpha.1

# Das Shell-Profil nicht ändern
curl -fsSL {site}/install.sh | sh -s -- --no-path
```

> Die App ist noch nicht mit einer Apple Developer ID signiert und nicht notarisiert. macOS prüft das bei Dateien, die ein Browser heruntergeladen hat, nicht aber bei Downloads aus dem Terminal. Eine mit dem Skript installierte App öffnet sich deshalb ohne Warnung, während macOS eine App aus einem im Browser heruntergeladenen Paket blockieren kann. Führen Sie das Skript nur von der Adresse auf dieser Seite aus.

## Manuelle Installation

1. Laden Sie von der [Seite mit den Versionen]({repo}/releases) das Paket für Ihren Mac und die zugehörige `.sha256`-Datei herunter: `aarch64-apple-darwin.zip` für Apple Silicon, `x86_64-apple-darwin.zip` für Intel. Den Prozessor zeigt **Apple-Menü → Über diesen Mac**.
2. Prüfen Sie die Prüfsumme im Download-Ordner. Die Ausgabe muss auf `OK` enden:

   ```sh
   shasum -a 256 -c modelshot-*-apple-darwin.zip.sha256
   ```

3. Entpacken Sie das Paket und ziehen Sie **Modelshot.app** in den Ordner **Programme**. Die separate Datei `modelshot` ist der Befehl.
4. Öffnen Sie **Modelshot**. macOS blockiert im Browser heruntergeladene Apps ohne Notarisierung beim ersten Start, so auch diese. Die Meldung besagt, dass „Modelshot“ nicht geöffnet wurde und Apple nicht überprüfen konnte, ob die App frei von Schadsoftware ist.

   Das bedeutet, dass Apple die App nicht geprüft hat, nicht, dass Schadsoftware gefunden wurde. Der genaue Wortlaut hängt von der macOS-Version ab. Wenn die Prüfsumme stimmt:

   1. Schließen Sie die Meldung, ohne die App in den Papierkorb zu legen.
   2. Öffnen Sie **Systemeinstellungen → Datenschutz & Sicherheit** und scrollen Sie zu **Sicherheit**.
   3. Wählen Sie **Dennoch öffnen** und bestätigen Sie. Die Taste ist nach dem Blockieren etwa eine Stunde lang verfügbar.

   Siehe Apples Anleitung zum [sicheren Öffnen von Apps](https://support.apple.com/102445).

> Meldet macOS, dass die App **beschädigt ist** oder **Ihren Computer beschädigen wird**, öffnen Sie sie nicht. Löschen Sie die App und das Paket.

## Nächste Schritte

- [Schnellstart](#quickstart)
- [Aktualisieren](page:setup-update) oder [deinstallieren](page:setup-uninstall)
- [Fehlerbehebung bei der Installation](page:setup-problems)
