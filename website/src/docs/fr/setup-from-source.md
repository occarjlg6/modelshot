---
title: Compiler à partir du code source
description: Comment compiler et installer Modelshot avec Rust, pour les processeurs et les systèmes qui n’ont pas de paquet.
---

Compilez Modelshot vous-même s’il n’existe pas de paquet pour votre système, ou si vous voulez d’abord lire le code. Il vous faut quelques minutes et la version stable actuelle de Rust.

## Préparer votre système

Installez Rust avec [rustup](https://rustup.rs/). Il vous faut aussi un compilateur C, car l’index de l’historique utilise SQLite.

| Système | À installer d’abord |
| --- | --- |
| Debian ou Ubuntu | `sudo apt-get install build-essential pkg-config`, et les [bibliothèques pour la fenêtre](page:setup-linux#libraries-for-the-window) |
| macOS | `xcode-select --install` |
| Windows | Visual Studio C++ Build Tools et un SDK Windows, avec la chaîne d’outils MSVC de Rust |

## Compiler et installer

```sh
git clone {repo}.git
cd modelshot
cargo fetch --locked
cargo install --path crates/modelshot-cli --frozen
cargo install --path crates/modelshot-desktop --frozen
```

La commande `cargo fetch` télécharge les dépendances, et les deux commandes suivantes n’ont pas besoin du réseau. N’exécutez pas la dernière si vous voulez seulement la commande `modelshot`.

Cargo place les deux programmes dans `~/.cargo/bin`, ou dans `%USERPROFILE%\.cargo\bin` sur Windows. Ce dossier doit figurer dans votre `PATH`, ce dont rustup se charge normalement.

## Vérifier que tout fonctionne

```sh
modelshot --version
modelshot demo
modelshot-desktop
```

`modelshot demo` lance un exemple simulé sans réseau et explique comment le lire.

## Mettre à jour et désinstaller

Pour mettre à jour Modelshot, exécutez ceci dans le dossier du code source :

```sh
git pull
cargo install --path crates/modelshot-cli --locked
cargo install --path crates/modelshot-desktop --locked
```

Pour désinstaller les programmes et garder vos données :

```sh
cargo uninstall modelshot modelshot-desktop
```

Si vous utilisez aussi le programme d’installation de ce site, vous avez deux copies. Celle qui vient en premier dans votre `PATH` est celle qui répond.
