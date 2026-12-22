---
title: Installer Modelshot
description: Installez l’application de bureau et la ligne de commande de Modelshot sur Linux, macOS et Windows.
---

Le paquet contient l’application de bureau et la commande `modelshot`, qui utilisent les mêmes fichiers. L’installation ne nécessite ni compte ni droits d’administrateur.

## Script d’installation

Sur Linux et macOS, exécutez dans un terminal :

```sh
curl -fsSL {site}/install.sh | sh
```

Sur Windows, exécutez dans PowerShell :

```powershell
irm {site}/install.ps1 | iex
```

L’application démarre en anglais. Pour [changer de langue](#language), ouvrez **Settings**.

Pour vérifier l’installation, ouvrez **Modelshot** et sélectionnez **Outils → Lancer l’exemple hors ligne**. Une comparaison simulée s’ouvre, sans clé API ni connexion réseau. Pour prendre vos propres instantanés, suivez le [Démarrage rapide](#quickstart).

Les fichiers installés, les options et l’installation manuelle sont décrits dans les pages [Linux](page:setup-linux), [macOS](page:setup-macos) et [Windows](page:setup-windows).

## Étapes de l’installation

1. Le script recherche la dernière version sur GitHub et télécharge le paquet pour votre système.
2. Il compare la somme de contrôle SHA-256 du paquet à la valeur publiée. En cas de différence, l’installation s’arrête.
3. Il exécute une fois la nouvelle version pour vérifier qu’elle démarre.
4. Il installe l’application pour l’utilisateur actuel, ajoute une entrée au menu et rend la commande `modelshot` disponible dans les nouveaux terminaux. Sur macOS, l’application est placée dans Applications.

Si une étape échoue, l’installation existante reste inchangée. Pour [mettre à jour](page:setup-update) Modelshot, relancez la même commande.

Le code des deux scripts est public : [install.sh]({site}/install.sh) et [install.ps1]({site}/install.ps1).

> La somme de contrôle confirme que le téléchargement correspond au fichier publié. Elle n’identifie pas l’éditeur. Les paquets ne portent pas encore de signature vérifiée.

## Configuration requise

Modelshot occupe environ 50 Mo sur le disque. La ligne de commande fonctionne aussi sur un serveur sans environnement graphique.

| Système d’exploitation | Configuration requise |
| --- | --- |
| Linux | Processeur Intel ou AMD 64 bits (x86-64) et glibc 2.35 ou ultérieure. L’application de bureau nécessite aussi X11 ou Wayland avec OpenGL |
| macOS | Processeur Apple Silicon ou Intel |
| Windows | Windows 64 bits sur un processeur Intel ou AMD. L’application de bureau nécessite aussi Direct3D 12 |

### Configurations testées

Les paquets sont compilés et testés sur Ubuntu 22.04, macOS 26 (Apple Silicon), macOS 15 (Intel) et Windows Server 2025.

### Dépendances facultatives

- **Docker**, pour [exécuter du code Rust généré par un modèle](#code-execution).
- **Une clé API ou un serveur de modèles local**, pour tester un modèle réel. Consultez [Fournisseur](#provider).

L’exemple hors ligne ne nécessite ni l’un ni l’autre.

## Autres méthodes d’installation

- **Installation manuelle.** Téléchargez un paquet depuis la [page des versions]({repo}/releases), vérifiez sa somme de contrôle et extrayez-le. La page de chaque système indique les étapes.
- **Compilation à partir du code source.** Pour les autres processeurs et les systèmes plus anciens. Consultez [Compiler à partir du code source](page:setup-from-source).
- **Installation hors ligne.** Téléchargez le paquet sur un autre ordinateur, puis copiez-le. Une fois Modelshot installé, seuls les fournisseurs cloud et la marketplace nécessitent une connexion.
