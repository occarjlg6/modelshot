---
title: Dépannage de l’installation
description: Messages du programme d’installation, erreurs de compilation et de PATH, avertissements du système et problèmes d’affichage, avec leurs solutions.
---

Le programme d’installation ne modifie rien tant que toutes les vérifications n’ont pas réussi. Vous pouvez donc le relancer sans risque.

## Messages du programme d’installation

### There is no public release yet

Aucun paquet n’est encore publié. [Compilez à partir du code source](page:setup-from-source).

### GitHub did not answer

Le programme d’installation télécharge les paquets depuis `github.com`. Vérifiez votre connexion et l’éventuel blocage par un proxy ou un pare-feu. Sur Linux et macOS, il utilise le proxy défini dans `https_proxy`. PowerShell utilise les paramètres de proxy de Windows.

### The package differs from its SHA-256

Le fichier téléchargé ne correspond pas à la somme de contrôle publiée et n’a donc pas été ouvert. Relancez le programme d’installation. Si le message réapparaît, n’installez pas le paquet. Vérifiez si un proxy modifie les téléchargements et [signalez le problème]({repo}/issues/new?template=bug_report.yml).

### There is no package for this processor

Cette section couvre les messages “There is no Linux package for the processor … yet”, “There is no package for a Mac with the processor …” et “Modelshot needs a 64-bit Windows”. Des paquets existent pour x86-64 sur Linux et Windows, et pour Apple Silicon et Intel sur macOS. Pour les autres processeurs, [compilez à partir du code source](page:setup-from-source).

### The package needs glibc

Si le message indique **2.35 or newer**, la version installée de glibc est trop ancienne. Mettez à niveau la distribution ou [compilez à partir du code source](page:setup-from-source). S’il indique que votre système **does not use** glibc, comme Alpine Linux, compilez à partir du code source.

### Install the program unzip first

Le message indique le programme manquant. L’installation nécessite `curl` ou `wget`, l’un des programmes `sha256sum`, `shasum` ou `openssl`, ainsi que `unzip` ou `python3`. Sur Debian et Ubuntu, exécutez `sudo apt-get install curl coreutils unzip`, puis relancez le programme d’installation.

### … is not a version

Saisissez la version telle qu’elle figure sur la [page des versions]({repo}/releases), par exemple `0.3.0-alpha.1`.

### … could not be downloaded from the release

Si vous avez demandé une version précise, vérifiez qu’elle existe sur la [page des versions]({repo}/releases). Les paquets d’une nouvelle version peuvent mettre quelques minutes à apparaître.

### The package does not have the expected files

Le paquet est incomplet et rien n’a été modifié. [Signalez le problème]({repo}/issues/new?template=bug_report.yml) en indiquant la version.

### The program does not start on this system

Le programme d’installation exécute une fois la nouvelle version avant toute modification. Les lignes qui précèdent le message contiennent l’erreur, le plus souvent une bibliothèque système absente ou trop ancienne. Consultez la [configuration requise](page:setup-overview#system-requirements). Si votre système y répond, [signalez le problème]({repo}/issues/new?template=bug_report.yml).

### The folder … could not be written

Votre utilisateur n’a pas le droit d’écrire dans le dossier, ou le disque est plein. L’installation précédente est inchangée. Corrigez les droits ou libérez de l’espace, puis relancez le programme d’installation.

### modelshot exists and does not belong to this installer

`~/.local/bin` contient un fichier `modelshot` d’une autre provenance, que le programme d’installation n’écrase pas. Déplacez ce fichier, puis relancez l’installation.

### The installed copy is in use

Windows ne peut pas remplacer un programme en cours d’exécution. Fermez Modelshot et tout terminal qui exécute `modelshot`, puis relancez le programme d’installation.

## Erreurs de compilation sur Windows

### `error calling dlltool 'dlltool.exe': program not found`

Rust utilise la chaîne d’outils GNU, qui a besoin du fichier `dlltool.exe` de MinGW-w64. Passez à la [chaîne d’outils MSVC](page:setup-from-source#windows-toolchain), puis relancez la compilation :

```powershell
rustup default stable-msvc
```

Si `rustc -vV` affiche toujours un `host` qui se termine par `windows-gnu`, une autre copie de Rust est prioritaire dans le `PATH`. Affichez toutes les copies avec `where.exe rustc`, puis désinstallez l’autre ou retirez-la du `PATH`. Si `rustup` est introuvable, installez Rust avec [rustup](https://rustup.rs/).

### `` linker `link.exe` not found ``

Les outils C++ de Visual Studio sont absents. Installez [Visual Studio Build Tools](https://visualstudio.microsoft.com/visual-cpp-build-tools/) avec la charge de travail **Développement Desktop en C++**, qui inclut l’éditeur de liens et le SDK Windows, puis relancez la compilation.

## Erreurs de mise à jour ou de désinstallation sur Windows

### `Access is denied. (os error 5)`

Windows ne permet ni de remplacer ni de supprimer un programme en cours d’exécution. Tant que Modelshot est ouvert, `cargo install` s’arrête avec `failed to move` et `cargo uninstall` avec `failed to remove file`. Fermez Modelshot et tout terminal qui exécute `modelshot`, puis relancez la commande.

Si `modelshot` a été désinstallé mais pas `modelshot-desktop`, désinstallez uniquement l’application de bureau :

```powershell
cargo uninstall modelshot-desktop
```

Si l’erreur persiste, mettez fin aux processus `modelshot-desktop.exe` et `modelshot.exe` dans l’onglet **Détails** du Gestionnaire des tâches. Le texte qui précède `(os error 5)` dépend de la langue de Windows.

## Commande introuvable

Si le terminal affiche `modelshot: command not found`, `command not found: modelshot` ou indique que le terme n’est pas reconnu :

1. Ouvrez un nouveau terminal. Ceux qui étaient déjà ouverts conservent l’ancien `PATH`.
2. Sur Linux et macOS, exécutez `echo $PATH`. Si `.local/bin` n’y figure pas, ajoutez cette ligne au profil de votre shell, par exemple `~/.zprofile` sur macOS ou `~/.bashrc` sur Linux :

   ```sh
   export PATH="$HOME/.local/bin:$PATH"
   ```

3. Sur Linux, si l’entrée du menu ne démarre pas l’application, fermez puis rouvrez votre session.

Si le terminal exécute une version inattendue, deux copies sont installées. Pour les afficher :

```sh
type -a modelshot
```

Dans PowerShell, utilisez `Get-Command modelshot -All`.

## Avertissements de sécurité

Les paquets ne portent pas encore de signature vérifiée. Le système peut donc bloquer un paquet téléchargé dans un navigateur. Le [script d’installation](page:setup-overview) ne déclenche pas ce contrôle, car seuls les navigateurs marquent les fichiers téléchargés. Il vérifie à la place la somme de contrôle SHA-256.

Sur Mac, le message selon lequel Apple n’a pas pu vérifier que « Modelshot » ne contient pas de logiciel malveillant signifie qu’Apple n’a pas contrôlé l’application, et non qu’un problème a été détecté. Après avoir vérifié la somme de contrôle, vous pouvez [autoriser l’application](page:setup-macos#manual-installation) dans les réglages du système. Sous Windows, consultez le [premier démarrage](page:setup-windows#manual-installation).

Ne désactivez pas les protections de votre système. Si un avertissement indique que l’application est endommagée ou qu’elle endommagera votre ordinateur, supprimez le paquet.

## L’application de bureau ne s’ouvre pas

Démarrez-la depuis un terminal pour afficher l’erreur :

```sh
modelshot-desktop
```

```powershell
modelshot-desktop 2>&1 | ForEach-Object { "$_" }
```

- **Linux :** installez les [dépendances de l’interface graphique](page:setup-linux#desktop-app-dependencies). Les erreurs qui mentionnent **glutin** ou **winit** sont liées au pilote graphique.
- **Windows :** l’application de bureau nécessite Direct3D 12. Mettez à jour le pilote graphique.
- **Sans environnement graphique :** utilisez la [ligne de commande](#command-line-basics).

Les messages sont détaillés dans [L’application ne démarre pas](#the-app-does-not-start).

## Signaler un problème

[Ouvrez un ticket]({repo}/issues/new?template=bug_report.yml) en indiquant le système d’exploitation, la version de Modelshot et le message exact. Les tickets sont publics : n’y incluez ni clé API, ni test enregistré, ni chemin personnel. Pour les vulnérabilités, utilisez la [page de sécurité]({repo}/security).
