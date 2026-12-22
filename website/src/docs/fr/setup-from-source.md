---
title: Compiler à partir du code source
description: Compilez et installez Modelshot avec Cargo, pour les processeurs et les systèmes sans paquet.
---

La compilation de Modelshot nécessite la version stable actuelle de Rust, un compilateur C et Git.

## Prérequis

Installez Rust avec [rustup](https://rustup.rs/), puis les dépendances de votre système :

| Système d’exploitation | Dépendances |
| --- | --- |
| Debian ou Ubuntu | `sudo apt-get install build-essential pkg-config` et les [dépendances de l’interface graphique](page:setup-linux#desktop-app-dependencies) |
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

`cargo fetch` télécharge les dépendances. Les deux commandes `cargo install` fonctionnent hors ligne. Omettez la dernière pour n’installer que la ligne de commande.

Cargo installe les deux programmes dans `~/.cargo/bin`, ou dans `%USERPROFILE%\.cargo\bin` sur Windows. rustup ajoute normalement ce dossier au `PATH`.

## Vérifier l’installation

```sh
modelshot --version
modelshot demo
modelshot-desktop
```

`modelshot demo` crée un exemple simulé hors ligne et affiche la comparaison.

## Mettre à jour ou désinstaller

Pour mettre à jour, exécutez dans le dossier du dépôt :

```sh
git pull
cargo install --path crates/modelshot-cli --locked
cargo install --path crates/modelshot-desktop --locked
```

Pour désinstaller les programmes et conserver vos données :

```sh
cargo uninstall modelshot modelshot-desktop
```

Si Modelshot est également installé à partir d’un paquet, le shell exécute la copie qui apparaît en premier dans le `PATH`.
