---
title: Aus dem Quellcode kompilieren
description: Kompilieren und installieren Sie Modelshot mit Rust, für Prozessoren und Systeme, für die es kein Paket gibt.
---

Kompilieren Sie Modelshot selbst, wenn es kein Paket für Ihr System gibt oder wenn Sie zuerst den Code lesen möchten. Dafür brauchen Sie ein paar Minuten und die aktuelle stabile Version von Rust.

## System vorbereiten

Installieren Sie Rust mit [rustup](https://rustup.rs/). Sie brauchen außerdem einen C-Compiler, weil der Index des Verlaufs SQLite verwendet.

| System | Zuerst installieren |
| --- | --- |
| Debian oder Ubuntu | `sudo apt-get install build-essential pkg-config` und die [Bibliotheken für das Fenster](page:setup-linux#libraries-for-the-window) |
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

`cargo fetch` lädt die Abhängigkeiten herunter. Die beiden Befehle danach brauchen keine Internetverbindung. Lassen Sie den letzten weg, wenn Sie nur den Befehl `modelshot` möchten.

Cargo legt beide Programme in `~/.cargo/bin` ab, unter Windows in `%USERPROFILE%\.cargo\bin`. Dieser Ordner muss in Ihrem `PATH` stehen. Dafür sorgt normalerweise rustup.

## Prüfen, ob es funktioniert

```sh
modelshot --version
modelshot demo
modelshot-desktop
```

`modelshot demo` führt ohne Internetverbindung ein simuliertes Beispiel aus und zeigt an, wie es zu lesen ist.

## Aktualisieren und entfernen

Zum Aktualisieren führen Sie diese Befehle im Ordner des Quellcodes aus:

```sh
git pull
cargo install --path crates/modelshot-cli --locked
cargo install --path crates/modelshot-desktop --locked
```

So entfernen Sie die Programme und behalten Ihre Daten:

```sh
cargo uninstall modelshot modelshot-desktop
```

Wenn Sie auch das Installationsskript dieser Website verwenden, gibt es zwei Kopien. Gestartet wird die Kopie, die in Ihrem `PATH` zuerst kommt.
