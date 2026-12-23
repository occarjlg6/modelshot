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
| Windows | [Visual Studio Build Tools](https://visualstudio.microsoft.com/visual-cpp-build-tools/) avec la charge de travail **Développement Desktop en C++**, et la [chaîne d’outils MSVC](page:setup-from-source#windows-toolchain) |

### Chaîne d’outils sur Windows

Utilisez la chaîne d’outils MSVC, celle que rustup choisit par défaut sur Windows. La chaîne d’outils GNU nécessite MinGW-w64 et n’est pas testée avec Modelshot. Vérifiez laquelle est active :

```powershell
rustc -vV
```

La ligne `host` doit se terminer par `windows-msvc`. Si elle se termine par `windows-gnu`, changez de chaîne d’outils :

```powershell
rustup default stable-msvc
```

`rustup default` s’applique à tous vos projets. Pour n’en changer que dans le dossier du dépôt, exécutez-y `rustup override set stable-msvc` après le clonage.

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

Si la compilation échoue sur Windows, consultez [Erreurs de compilation sur Windows](page:setup-problems#build-errors-on-windows).

## Vérifier l’installation

```sh
modelshot --version
modelshot demo
modelshot-desktop
```

`modelshot demo` crée un exemple simulé hors ligne et affiche la comparaison.

## Mettre à jour ou désinstaller

Sur Windows, fermez d’abord Modelshot. Cargo ne peut ni remplacer ni supprimer un programme en cours d’exécution et s’arrête avec [`Access is denied. (os error 5)`](page:setup-problems#access-is-denied-os-error-5).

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
