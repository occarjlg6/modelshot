---
title: Fehlerbehebung bei der Installation
description: Meldungen des Installationsskripts, Fehler beim Kompilieren, PATH-Fehler, Systemwarnungen und Anzeigeprobleme mit Lösungen.
---

Das Installationsskript ändert nichts, bis alle Prüfungen bestanden sind. Sie können es daher gefahrlos erneut ausführen.

## Meldungen des Installationsskripts

### There is no public release yet

Es sind noch keine Pakete veröffentlicht. [Kompilieren Sie aus dem Quellcode](page:setup-from-source).

### GitHub did not answer

Das Skript lädt die Pakete von `github.com` herunter. Prüfen Sie Ihre Verbindung und ob ein Proxy oder eine Firewall sie blockiert. Unter Linux und macOS verwendet das Skript den Proxy aus `https_proxy`. PowerShell verwendet die Proxy-Einstellungen von Windows.

### The package differs from its SHA-256

Die heruntergeladene Datei entspricht nicht der veröffentlichten Prüfsumme und wurde deshalb nicht geöffnet. Führen Sie das Skript erneut aus. Erscheint die Meldung wieder, installieren Sie das Paket nicht. Prüfen Sie, ob ein Proxy Downloads verändert, und [melden Sie das Problem]({repo}/issues/new?template=bug_report.yml).

### There is no package for this processor

Dazu gehören die Meldungen “There is no Linux package for the processor … yet”, “There is no package for a Mac with the processor …” und “Modelshot needs a 64-bit Windows”. Pakete gibt es für x86-64 unter Linux und Windows sowie für Apple Silicon und Intel unter macOS. Für andere Prozessoren [kompilieren Sie aus dem Quellcode](page:setup-from-source).

### The package needs glibc

Nennt die Meldung **2.35 or newer**, ist die installierte glibc zu alt. Aktualisieren Sie die Distribution oder [kompilieren Sie aus dem Quellcode](page:setup-from-source). Meldet das Skript, dass Ihr System glibc nicht verwendet (**does not use**), etwa unter Alpine Linux, kompilieren Sie aus dem Quellcode.

### Install the program unzip first

Die Meldung nennt das fehlende Programm. Das Skript benötigt `curl` oder `wget`, eines der Programme `sha256sum`, `shasum` oder `openssl` sowie `unzip` oder `python3`. Führen Sie unter Debian und Ubuntu `sudo apt-get install curl coreutils unzip` und danach das Skript erneut aus.

### … is not a version

Geben Sie die Version so an, wie sie auf der [Seite mit den Versionen]({repo}/releases) steht, zum Beispiel `0.3.0-alpha.1`.

### … could not be downloaded from the release

Wenn Sie eine bestimmte Version angefordert haben, prüfen Sie auf der [Seite mit den Versionen]({repo}/releases), ob es sie gibt. Die Pakete einer neuen Version erscheinen möglicherweise erst nach einigen Minuten.

### The package does not have the expected files

Das Paket ist unvollständig. Es wurde nichts geändert. [Melden Sie das Problem]({repo}/issues/new?template=bug_report.yml) und geben Sie die Version an.

### The program does not start on this system

Das Skript führt die neue Version einmal aus, bevor es etwas ändert. Die Zeilen über der Meldung enthalten den Fehler, meist eine fehlende oder veraltete Systembibliothek. Prüfen Sie die [Systemanforderungen](page:setup-overview#system-requirements). Erfüllt Ihr System sie, [melden Sie das Problem]({repo}/issues/new?template=bug_report.yml).

### The folder … could not be written

Ihr Benutzer hat keine Schreibrechte für den Ordner, oder der Datenträger ist voll. Die bisherige Installation ist unverändert. Korrigieren Sie die Rechte oder geben Sie Speicherplatz frei und führen Sie das Skript erneut aus.

### modelshot exists and does not belong to this installer

In `~/.local/bin` liegt eine Datei `modelshot` aus einer anderen Quelle, die das Skript nicht überschreibt. Verschieben Sie die Datei und führen Sie das Skript erneut aus.

### The installed copy is in use

Windows kann ein laufendes Programm nicht ersetzen. Schließen Sie Modelshot und alle Terminals, in denen `modelshot` läuft, und führen Sie das Skript erneut aus.

## Fehler beim Kompilieren unter Windows

### `error calling dlltool 'dlltool.exe': program not found`

Rust verwendet die GNU-Toolchain, die `dlltool.exe` aus MinGW-w64 benötigt. Wechseln Sie zur [MSVC-Toolchain](page:setup-from-source#windows-toolchain) und kompilieren Sie erneut:

```powershell
rustup default stable-msvc
```

Zeigt `rustc -vV` weiterhin einen `host` an, der auf `windows-gnu` endet, steht eine andere Rust-Installation weiter vorn im `PATH`. Listen Sie alle Installationen mit `where.exe rustc` auf und deinstallieren Sie die andere oder entfernen Sie sie aus dem `PATH`. Wird `rustup` nicht gefunden, installieren Sie Rust mit [rustup](https://rustup.rs/).

### `` linker `link.exe` not found ``

Die C++-Tools von Visual Studio fehlen. Installieren Sie die [Visual Studio Build Tools](https://visualstudio.microsoft.com/visual-cpp-build-tools/) mit der Workload **Desktopentwicklung mit C++**, die den Linker und das Windows SDK enthält, und kompilieren Sie erneut.

## Fehler beim Aktualisieren oder Deinstallieren unter Windows

### `Access is denied. (os error 5)`

Unter Windows lässt sich ein laufendes Programm weder ersetzen noch löschen. Solange Modelshot geöffnet ist, bricht `cargo install` mit `failed to move` ab und `cargo uninstall` mit `failed to remove file`. Schließen Sie Modelshot und alle Terminals, in denen `modelshot` läuft, und führen Sie den Befehl erneut aus.

Wurde `modelshot` deinstalliert, `modelshot-desktop` aber nicht, deinstallieren Sie nur die Desktop-App:

```powershell
cargo uninstall modelshot-desktop
```

Tritt der Fehler weiterhin auf, beenden Sie `modelshot-desktop.exe` und `modelshot.exe` im Task-Manager auf der Registerkarte **Details**. Der Text vor `(os error 5)` hängt von der Sprache von Windows ab.

## Befehl nicht gefunden

Meldet das Terminal `modelshot: command not found`, `command not found: modelshot` oder dass der Begriff nicht erkannt wurde:

1. Öffnen Sie ein neues Terminal. Bereits geöffnete behalten den alten `PATH`.
2. Führen Sie unter Linux und macOS `echo $PATH` aus. Fehlt `.local/bin`, fügen Sie diese Zeile zum Profil Ihrer Shell hinzu, etwa `~/.zprofile` unter macOS oder `~/.bashrc` unter Linux:

   ```sh
   export PATH="$HOME/.local/bin:$PATH"
   ```

3. Startet der Menüeintrag unter Linux die App nicht, melden Sie sich ab und wieder an.

Führt das Terminal eine unerwartete Version aus, sind zwei Kopien installiert. So zeigen Sie beide an:

```sh
type -a modelshot
```

Verwenden Sie in PowerShell `Get-Command modelshot -All`.

## Sicherheitswarnungen

Die Pakete tragen noch keine verifizierte Signatur. Das System kann deshalb ein im Browser heruntergeladenes Paket blockieren. Das [Installationsskript](page:setup-overview) löst diese Prüfung nicht aus, weil nur Browser heruntergeladene Dateien dafür markieren. Es prüft stattdessen die SHA-256-Prüfsumme.

Auf einem Mac bedeutet die Meldung, Apple habe nicht überprüfen können, ob „Modelshot“ frei von Schadsoftware ist, dass Apple die App nicht geprüft hat, nicht, dass etwas gefunden wurde. Nach dem Prüfen der Prüfsumme können Sie [die App in den Systemeinstellungen zulassen](page:setup-macos#manual-installation). Unter Windows hilft der Abschnitt zum [ersten Start](page:setup-windows#manual-installation).

Deaktivieren Sie keine Schutzfunktionen Ihres Systems. Meldet eine Warnung, dass die App beschädigt ist oder Ihren Computer beschädigen wird, löschen Sie das Paket.

## Die Desktop-App öffnet sich nicht

Starten Sie sie in einem Terminal, um den Fehler zu sehen:

```sh
modelshot-desktop
```

```powershell
modelshot-desktop 2>&1 | ForEach-Object { "$_" }
```

- **Linux:** Installieren Sie die [Bibliotheken für die grafische Oberfläche](page:setup-linux#desktop-app-dependencies). Fehler mit **glutin** oder **winit** deuten auf den Grafiktreiber hin.
- **Windows:** Die Desktop-App erfordert Direct3D 12. Aktualisieren Sie den Grafiktreiber.
- **Ohne grafische Oberfläche:** Verwenden Sie die [Befehlszeile](#command-line-basics).

Einzelne Meldungen erklärt [Die App startet nicht](#the-app-does-not-start).

## Problem melden

[Öffnen Sie ein Issue]({repo}/issues/new?template=bug_report.yml) mit Betriebssystem, Modelshot-Version und der genauen Meldung. Issues sind öffentlich: Geben Sie keine API-Schlüssel, gespeicherten Tests oder persönlichen Pfade an. Sicherheitslücken melden Sie über die [Sicherheitsseite]({repo}/security).
