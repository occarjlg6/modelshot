---
title: Installer Modelshot
description: Une seule commande installe Modelshot sur Linux, macOS et Windows, sans droits d’administrateur.
---

Modelshot se compose d’une application de bureau et d’une commande, `modelshot`. Les deux se trouvent dans le même paquet et utilisent les mêmes fichiers. Vous n’avez pas besoin de créer un compte ni de disposer de droits d’administrateur.

## Installer avec une seule commande

Sur Linux et macOS, collez ceci dans un terminal :

```sh
curl -fsSL {site}/install.sh | sh
```

Sur Windows, collez ceci dans PowerShell :

```powershell
irm {site}/install.ps1 | iex
```

Ouvrez ensuite **Modelshot** depuis le menu de votre système et choisissez **Run offline example** (lancer l’exemple hors ligne). Pour le moment, l’application est en anglais. L’exemple n’a besoin ni de clé ni de réseau. Consultez [Vos cinq premières minutes](#your-first-five-minutes).

Chaque système a sa propre page, qui indique ce que le programme d’installation change et comment installer Modelshot à la main : [Linux](page:setup-linux), [macOS](page:setup-macos) et [Windows](page:setup-windows).

## Ce que fait le programme d’installation

1. Il cherche la dernière version sur GitHub et télécharge le paquet pour votre système.
2. Il compare le paquet à son SHA-256. En cas de différence, il s’arrête et n’ouvre rien.
3. Il démarre une fois le nouveau programme pour vérifier qu’il fonctionne sur votre ordinateur.
4. Il place l’application dans un dossier de votre compte utilisateur, ou dans Applications sur un Mac, l’ajoute au menu et rend la commande `modelshot` disponible dans les nouveaux terminaux.

Si une étape échoue, rien ne change, et une copie déjà installée continue de fonctionner. Exécutez à nouveau la même commande pour [mettre à jour](page:setup-update) Modelshot.

Vous pouvez lire le script avant de l’exécuter : [install.sh]({site}/install.sh) et [install.ps1]({site}/install.ps1).

> Le SHA-256 montre que le fichier téléchargé est complet et n’a pas été altéré depuis sa publication. Il ne prouve pas qui l’a publié. Les paquets ne portent pas encore la signature d’un éditeur vérifié.

## Configuration requise

| Système | Nécessaire |
| --- | --- |
| Linux | Un processeur Intel ou AMD 64 bits (x86-64), glibc 2.35 ou plus récente (comme dans Ubuntu 22.04), et X11 ou Wayland avec OpenGL pour la fenêtre |
| macOS | Une puce Apple ou un processeur Intel. Les paquets sont compilés et testés sur macOS 26 pour les puces Apple et sur macOS 15 pour les processeurs Intel |
| Windows | Windows 64 bits avec Direct3D 12. Le paquet est testé sur Windows Server 2025 |

Le programme occupe environ 50 MB. La commande fonctionne sans écran, par exemple sur un serveur. Docker n’est nécessaire que pour [exécuter les programmes Rust écrits par un modèle](#code-execution).

Pour poser des questions à un vrai modèle, il vous faut aussi un compte chez un fournisseur, ou un serveur de modèles sur votre ordinateur. Consultez [Fournisseur](#provider).

## Autres façons d’installer Modelshot

- **À la main.** Téléchargez un paquet depuis la [page des versions]({repo}/releases), vérifiez sa somme de contrôle et extrayez-le. La page de chaque système explique comment faire.
- **À partir du code source.** Pour les autres processeurs et les systèmes plus anciens. Consultez [Compiler à partir du code source](page:setup-from-source).
- **Sur un ordinateur sans internet.** Téléchargez le paquet sur un autre ordinateur, puis transférez-le. Ensuite, Modelshot n’a besoin du réseau que pour interroger un fournisseur dans le cloud ou pour ouvrir la marketplace.
