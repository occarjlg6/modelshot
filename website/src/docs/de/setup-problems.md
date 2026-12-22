---
title: Probleme bei der Installation
description: Was jede Meldung des Installationsskripts bedeutet und was Sie tun können, wenn sich Modelshot nicht öffnet.
---

Suchen Sie die Meldung, die Sie sehen. Das Installationsskript ändert nichts, bevor alle Prüfungen bestanden sind. Sie können es also jederzeit erneut ausführen.

## Meldungen des Installationsskripts

### There is no public release yet

Auf Deutsch: „Es gibt noch keine öffentliche Version.“ Die Pakete wurden noch nicht veröffentlicht. In der Zwischenzeit können Sie [Modelshot aus dem Quellcode kompilieren](page:setup-from-source).

### GitHub did not answer

Auf Deutsch: „GitHub hat nicht geantwortet.“ Das Installationsskript bezieht die Pakete von `github.com`. Prüfen Sie Ihre Verbindung. In einem Firmennetzwerk kann ein Proxy oder ein Filter den Zugriff blockieren. Das Installationsskript für Linux und macOS verwendet den Proxy aus der Variablen `https_proxy`. PowerShell verwendet den Proxy von Windows.

### The package differs from its SHA-256

Auf Deutsch: „Das Paket stimmt nicht mit seiner SHA-256-Prüfsumme überein.“ Die Datei hat sich auf dem Weg zu Ihnen verändert, deshalb hat das Installationsskript sie nicht geöffnet. Führen Sie den Befehl erneut aus. Wenn die Meldung wieder erscheint, installieren Sie das Paket nicht. Prüfen Sie, ob Ihr Netzwerk Downloads ersetzt, und [melden Sie es uns]({repo}/issues/new?template=bug_report.yml).

### There is no package for this processor

Auf Deutsch: „Für diesen Prozessor gibt es kein Paket.“ Gemeint sind die Meldungen „There is no Linux package for the processor … yet“, „There is no package for a Mac with the processor …“ und „Modelshot needs a 64-bit Windows“. Es gibt Pakete für x86-64 unter Linux und Windows und für Apple-Chips und Intel unter macOS. Für andere Prozessoren [kompilieren Sie Modelshot aus dem Quellcode](page:setup-from-source).

### The package needs glibc

Auf Deutsch: „Das Paket braucht glibc.“ Diese Meldung gibt es in zwei Formen. Steht dort **2.35 or newer**, ist Ihr Linux älter als das, auf dem das Paket kompiliert wurde. Aktualisieren Sie das System oder [kompilieren Sie Modelshot aus dem Quellcode](page:setup-from-source). Steht dort, dass Ihr System glibc nicht verwendet (**does not use**), wie bei Alpine, müssen Sie Modelshot kompilieren.

### Install the program unzip first

Auf Deutsch: „Installieren Sie zuerst das Programm unzip.“ Die Meldung nennt das Programm, das fehlt. Das Installationsskript braucht `curl` oder `wget` zum Herunterladen, `sha256sum`, `shasum` oder `openssl` zum Vergleichen und `unzip` oder `python3` zum Öffnen des Pakets. Unter Debian und Ubuntu führen Sie `sudo apt-get install curl coreutils unzip` aus. Führen Sie danach das Installationsskript erneut aus.

### … is not a version

Auf Deutsch: „… ist keine Version.“ Schreiben Sie die Version so, wie sie auf der [Seite mit den Versionen]({repo}/releases) steht, zum Beispiel `0.3.0`.

### … could not be downloaded from the release

Auf Deutsch: „Eine Datei dieser Version konnte nicht heruntergeladen werden.“ Wenn Sie eine bestimmte Version angefordert haben, prüfen Sie ihre Nummer auf der [Seite mit den Versionen]({repo}/releases). Bei einer neuen Version kann es auch einige Minuten dauern, bis das Paket für Ihr System bereitsteht.

### The package does not have the expected files

Auf Deutsch: „Das Paket enthält nicht die erwarteten Dateien.“ Das Paket wurde falsch zusammengestellt, deshalb hat das Installationsskript nichts geändert. [Melden Sie uns]({repo}/issues/new?template=bug_report.yml), welche Version es war.

### The program does not start on this system

Auf Deutsch: „Das Programm startet auf diesem System nicht.“ Das Installationsskript startet das neue Programm einmal, bevor es etwas ändert. Hier ist es nicht gestartet, und die Zeilen über der Meldung nennen den Grund. Meistens fehlt eine Systembibliothek oder sie ist zu alt. Vergleichen Sie Ihr System mit dem, [was Modelshot braucht](page:setup-overview#what-your-computer-needs), und [melden Sie es uns]({repo}/issues/new?template=bug_report.yml), wenn es funktionieren müsste.

### The folder … could not be written

Auf Deutsch: „In den Ordner … konnte nicht geschrieben werden.“ Ihr Benutzerkonto darf nicht in den Ordner schreiben, den die Meldung nennt, oder der Datenträger ist voll. Die bisher installierte Kopie ist noch an ihrem Platz. Geben Sie Ihrem Benutzerkonto wieder Zugriff auf den Ordner oder schaffen Sie Speicherplatz. Führen Sie danach das Installationsskript erneut aus.

### modelshot exists and does not belong to this installer

Auf Deutsch: „modelshot ist schon vorhanden und gehört nicht zu diesem Installationsskript.“ In `~/.local/bin` liegt bereits ein `modelshot`, das nicht von diesem Skript stammt. Das Installationsskript ersetzt nichts, was es nicht selbst geschrieben hat. Verschieben Sie diese Datei an einen anderen Ort und führen Sie das Installationsskript erneut aus.

### The installed copy is in use

Auf Deutsch: „Die installierte Kopie wird gerade verwendet.“ Windows kann ein laufendes Programm nicht ersetzen. Schließen Sie Modelshot und jedes Terminal, in dem `modelshot` läuft, und führen Sie dann das Installationsskript erneut aus.

## Der Befehl wird nicht gefunden

Das Terminal meldet `modelshot: command not found` oder `command not found: modelshot`, auf Deutsch `Kommando nicht gefunden` oder `Befehl nicht gefunden`. PowerShell meldet, dass die Benennung „modelshot“ nicht erkannt wurde. Gehen Sie dann so vor:

1. Öffnen Sie ein neues Terminal. Ein Terminal, das schon offen war, behält den alten `PATH`.
2. Unter Linux und macOS sehen Sie sich Ihren `PATH` mit `echo $PATH` an. Wenn `.local/bin` nicht darin steht, fügen Sie diese Zeile in das Profil Ihrer Shell ein, zum Beispiel in `~/.zprofile` oder `~/.profile`:

   ```sh
   export PATH="$HOME/.local/bin:$PATH"
   ```

3. Unter Linux melden Sie sich ab und wieder an, wenn der Menüeintrag die Anwendung nicht startet.

Wenn die falsche Version startet, haben Sie zwei Kopien. So sehen Sie, wo sie liegen:

```sh
type -a modelshot
```

In PowerShell verwenden Sie `Get-Command modelshot -All`.

## Ihr System warnt Sie

Die Pakete tragen noch keine Signatur eines verifizierten Herausgebers. Deshalb kann Ihr System ein Paket blockieren, das Sie mit einem Browser heruntergeladen haben. Mit dem [Installationsskript](page:setup-overview) passiert das nicht, denn die Prüfung wird durch eine Markierung ausgelöst, die vom Browser stammt. Das Skript vergleicht stattdessen die SHA-256-Prüfsumme.

Schalten Sie den Schutz Ihres Systems nie aus. Wenn eine Warnung sagt, dass die Anwendung beschädigt ist oder Schadsoftware enthält, löschen Sie das Paket.

## Das Fenster öffnet sich nicht

Starten Sie die Anwendung in einem Terminal, um den Grund zu sehen:

```sh
modelshot-desktop
```

- **Unter Linux** installieren Sie die [Bibliotheken für das Fenster](page:setup-linux#libraries-for-the-window). Ein Fehler mit **glutin** oder **winit** deutet auf den Grafiktreiber hin.
- **Unter Windows** braucht das Fenster Direct3D 12. Aktualisieren Sie den Grafiktreiber.
- **Ohne Bildschirm**, zum Beispiel auf einem Server, verwenden Sie den [Befehl](#command-line-basics).

Das Handbuch erklärt jede Meldung: [Die Anwendung startet nicht](#the-app-does-not-start).

## Wenn nichts davon hilft

[Melden Sie das Problem]({repo}/issues/new?template=bug_report.yml) und nennen Sie dabei Ihr System, die Version von Modelshot und den genauen Text der Meldung. Lassen Sie API-Schlüssel, Snapshots und persönliche Dateipfade weg, denn diese Berichte sind öffentlich. Für ein Sicherheitsproblem verwenden Sie stattdessen die [Sicherheitsseite]({repo}/security).
