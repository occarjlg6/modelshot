---
title: Problèmes d’installation
description: Ce que signifie chaque message du programme d’installation, et que faire quand Modelshot ne s’ouvre pas.
---

Cherchez le message qui s’affiche. Le programme d’installation ne change rien tant que tous les contrôles n’ont pas réussi. Vous pouvez donc toujours l’exécuter à nouveau.

## Messages du programme d’installation

### There is no public release yet

Il n’y a pas encore de version publique : les paquets n’ont pas été publiés. En attendant, vous pouvez [compiler Modelshot à partir du code source](page:setup-from-source).

### GitHub did not answer

GitHub n’a pas répondu. Le programme d’installation lit les paquets depuis `github.com`. Vérifiez votre connexion. Sur un réseau d’entreprise, un proxy ou un filtre peut bloquer l’accès. Le programme d’installation pour Linux et macOS utilise le proxy de la variable `https_proxy`. PowerShell utilise le proxy de Windows.

### The package differs from its SHA-256

Le paquet ne correspond pas à son SHA-256. Le fichier a changé en chemin, et le programme d’installation ne l’a donc pas ouvert. Exécutez à nouveau la commande. Si le message revient, n’installez pas le paquet. Vérifiez si votre réseau remplace les téléchargements, et [dites-le-nous]({repo}/issues/new?template=bug_report.yml).

### There is no package for this processor

Il n’y a pas de paquet pour ce processeur. Ce titre regroupe trois messages : « There is no Linux package for the processor … yet », « There is no package for a Mac with the processor … » et « Modelshot needs a 64-bit Windows ». Il existe des paquets pour x86-64 sur Linux et Windows, et pour les puces Apple et les processeurs Intel sur macOS. Pour les autres processeurs, [compilez Modelshot à partir du code source](page:setup-from-source).

### The package needs glibc

Le paquet a besoin de glibc. Ce message a deux formes. S’il indique **2.35 or newer**, votre Linux est plus ancien que celui sur lequel le paquet a été compilé. Mettez le système à jour ou [compilez Modelshot à partir du code source](page:setup-from-source). S’il indique que votre système **does not use** glibc, comme sur Alpine, vous devez compiler Modelshot vous-même.

### Install the program unzip first

Il manque un programme sur votre système, et le message indique lequel. Le programme d’installation a besoin de `curl` ou de `wget` pour télécharger le paquet, de `sha256sum`, de `shasum` ou d’`openssl` pour le comparer à son SHA-256, et d’`unzip` ou de `python3` pour l’ouvrir. Sur Debian et Ubuntu, exécutez `sudo apt-get install curl coreutils unzip`. Exécutez ensuite à nouveau le programme d’installation.

### … is not a version

Ce n’est pas un numéro de version. Écrivez-le comme sur la [page des versions]({repo}/releases), par exemple `0.3.0`.

### … could not be downloaded from the release

Un fichier de cette version n’a pas pu être téléchargé. Si vous avez demandé une version précise, vérifiez son numéro sur la [page des versions]({repo}/releases). Après la sortie d’une nouvelle version, il faut parfois aussi attendre quelques minutes que le paquet pour votre système soit disponible.

### The package does not have the expected files

Le paquet ne contient pas les fichiers attendus, et le programme d’installation n’a donc rien changé. [Dites-nous]({repo}/issues/new?template=bug_report.yml) de quelle version il s’agit.

### The program does not start on this system

Modelshot ne démarre pas sur ce système. Avant de changer quoi que ce soit, le programme d’installation démarre une fois la nouvelle version. Ici, elle n’a pas démarré, et les lignes au-dessus du message indiquent pourquoi. En général, une bibliothèque du système manque ou est trop ancienne. Comparez votre système à la [configuration requise](page:setup-overview#what-your-computer-needs) et, si Modelshot devrait y fonctionner, [dites-le-nous]({repo}/issues/new?template=bug_report.yml).

### The folder … could not be written

Le programme d’installation n’a pas pu écrire dans un dossier. Votre compte utilisateur n’a pas le droit d’écrire dans le dossier que le message indique, ou le disque est plein. La copie installée auparavant est toujours en place. Rétablissez vos droits sur ce dossier ou libérez de l’espace, puis exécutez à nouveau le programme d’installation.

### modelshot exists and does not belong to this installer

Il y a déjà dans `~/.local/bin` un fichier `modelshot` qui ne vient pas de ce programme d’installation. Le programme d’installation ne remplace pas ce qu’il n’a pas écrit. Déplacez ce fichier ailleurs et exécutez à nouveau le programme d’installation.

### The installed copy is in use

La copie installée est en cours d’utilisation. Windows ne peut pas remplacer un programme en cours d’exécution. Fermez Modelshot et tous les terminaux qui exécutent `modelshot`, puis exécutez à nouveau le programme d’installation.

## La commande est introuvable

Si le terminal affiche `modelshot: command not found` ou `command not found: modelshot` (« commande introuvable »), ou s’il indique que le terme n’est pas reconnu :

1. Ouvrez un nouveau terminal. Un terminal déjà ouvert garde l’ancien `PATH`.
2. Sur Linux et macOS, regardez votre `PATH` avec `echo $PATH`. Si `.local/bin` n’y figure pas, ajoutez cette ligne au profil de votre shell, par exemple `~/.zprofile` ou `~/.profile` :

   ```sh
   export PATH="$HOME/.local/bin:$PATH"
   ```

3. Sur Linux, fermez votre session puis ouvrez-la à nouveau si l’entrée du menu ne démarre pas l’application.

Si ce n’est pas la bonne version qui répond, vous avez deux copies. Cette commande montre où elles se trouvent :

```sh
type -a modelshot
```

Dans PowerShell, utilisez `Get-Command modelshot -All`.

## Votre système affiche un avertissement

Les paquets ne portent pas encore la signature d’un éditeur vérifié. Votre système peut donc bloquer un paquet que vous avez téléchargé avec un navigateur. Le [programme d’installation](page:setup-overview) évite cet avertissement, car la marque qui déclenche ce contrôle vient du navigateur. À la place, il compare le SHA-256.

Ne désactivez jamais la protection de votre système. Si un avertissement indique que l’application est endommagée ou qu’elle contient un logiciel malveillant, supprimez le paquet.

## La fenêtre ne s’ouvre pas

Démarrez l’application depuis un terminal pour lire la raison :

```sh
modelshot-desktop
```

- **Sur Linux**, installez les [bibliothèques pour la fenêtre](page:setup-linux#libraries-for-the-window). Une erreur qui mentionne **glutin** ou **winit** oriente vers le pilote graphique.
- **Sur Windows**, la fenêtre a besoin de Direct3D 12. Mettez à jour le pilote graphique.
- **Sans écran**, par exemple sur un serveur, utilisez la [commande](#command-line-basics).

Le guide explique chaque message : [L’application ne démarre pas](#the-app-does-not-start).

## Si le problème persiste

[Ouvrez un signalement]({repo}/issues/new?template=bug_report.yml) avec votre système, la version de Modelshot et le message exact. N’y mettez ni clés API, ni instantanés, ni chemins d’accès personnels, car les signalements sont publics. Pour un problème de sécurité, utilisez plutôt la [page de sécurité]({repo}/security).
