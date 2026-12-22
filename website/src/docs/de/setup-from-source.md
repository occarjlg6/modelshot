---
title: Aus dem Quellcode kompilieren
description: Kompilieren und installieren Sie Modelshot mit Cargo, für Prozessoren und Systeme ohne Paket.
---

Zum Kompilieren benötigen Sie die aktuelle stabile Version von Rust, einen C-Compiler und Git.

## Voraussetzungen

Installieren Sie Rust mit [rustup](https://rustup.rs/) und anschließend die Abhängigkeiten für Ihr System:

| Betriebssystem | Abhängigkeiten |
| --- | --- |
| Debian oder Ubuntu | `sudo apt-get install build-essential pkg-config` und die [Bibliotheken für die grafische Oberfläche](page:setup-linux#desktop-app-dependencies) |
| macOS | `xcode-select --install` |
| Windows | [Visual Studio Build Tools](https://visualstudio.microsoft.com/visual-cpp-build-tools/) mit der Workload **Desktopentwicklung mit C++** und die [MSVC-Toolchain](page:setup-from-source#windows-toolchain) |

### Toolchain unter Windows

Verwenden Sie die MSVC-Toolchain, die Voreinstellung von rustup unter Windows. Die GNU-Toolchain benötigt MinGW-w64, und Modelshot wird damit nicht getestet. Prüfen Sie, welche aktiv ist:

```powershell
rustc -vV
```

Die Zeile `host` muss auf `windows-msvc` enden. Endet sie auf `windows-gnu`, wechseln Sie die Toolchain:

```powershell
rustup default stable-msvc
```

`rustup default` gilt für alle Ihre Projekte. Um die Toolchain nur für das Verzeichnis des Repositorys zu wechseln, führen Sie dort nach dem Klonen `rustup override set stable-msvc` aus.

## Kompilieren und installieren

```sh
git clone {repo}.git
cd modelshot
cargo fetch --locked
cargo install --path crates/modelshot-cli --frozen
cargo install --path crates/modelshot-desktop --frozen
```

`cargo fetch` lädt die Abhängigkeiten herunter. Die beiden Befehle `cargo install` funktionieren offline. Lassen Sie den letzten weg, um nur die Befehlszeile zu installieren.

Cargo installiert beide Programme in `~/.cargo/bin`, unter Windows in `%USERPROFILE%\.cargo\bin`. rustup fügt dieses Verzeichnis normalerweise zum `PATH` hinzu.

Wenn das Kompilieren unter Windows fehlschlägt, lesen Sie [Fehler beim Kompilieren unter Windows](page:setup-problems#build-errors-on-windows).

## Installation prüfen

```sh
modelshot --version
modelshot demo
modelshot-desktop
```

`modelshot demo` erstellt offline ein simuliertes Beispiel und gibt den Vergleich aus.

## Aktualisieren oder deinstallieren

Schließen Sie unter Windows zuerst Modelshot. Cargo kann ein laufendes Programm weder ersetzen noch löschen und bricht mit [`Access is denied. (os error 5)`](page:setup-problems#access-is-denied-os-error-5) ab.

Zum Aktualisieren im Verzeichnis des Repositorys ausführen:

```sh
git pull
cargo install --path crates/modelshot-cli --locked
cargo install --path crates/modelshot-desktop --locked
```

So deinstallieren Sie die Programme und behalten Ihre Daten:

```sh
cargo uninstall modelshot modelshot-desktop
```

Ist Modelshot zusätzlich aus einem Paket installiert, führt die Shell die Kopie aus, die im `PATH` zuerst steht.
