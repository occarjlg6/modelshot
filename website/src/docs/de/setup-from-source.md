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
| Windows | Visual Studio C++ Build Tools und ein Windows SDK, mit der MSVC-Toolchain von Rust |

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

## Installation prüfen

```sh
modelshot --version
modelshot demo
modelshot-desktop
```

`modelshot demo` erstellt offline ein simuliertes Beispiel und gibt den Vergleich aus.

## Aktualisieren oder deinstallieren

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
