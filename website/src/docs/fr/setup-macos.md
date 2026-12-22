---
title: Installer sur macOS
description: Installez Modelshot sur un Mac avec Apple Silicon ou Intel, avec le script ou à partir du paquet.
---

Il existe un paquet pour Apple Silicon et un autre pour Intel. Le script d’installation choisit le bon.

## Script d’installation

Exécutez dans **Terminal** :

```sh
curl -fsSL {site}/install.sh | sh
```

Ouvrez ensuite **Modelshot** depuis Applications ou Spotlight. Pour utiliser la commande `modelshot`, ouvrez un nouveau terminal.

Le script écrit les fichiers suivants :

| Chemin | Contenu |
| --- | --- |
| `/Applications/Modelshot.app` | Application de bureau. Installée dans `~/Applications` si votre utilisateur ne peut pas écrire dans `/Applications` |
| `~/.local/lib/modelshot` | Commande, documentation et licences |
| `~/.local/bin/modelshot` | Lien vers la commande |
| Profil de votre shell | Une ligne qui ajoute `~/.local/bin` au `PATH`, seulement si elle est absente |

Les options se placent après `sh -s --` :

```sh
# Installer une version précise
curl -fsSL {site}/install.sh | sh -s -- --version 0.3.0

# Ne pas modifier le profil du shell
curl -fsSL {site}/install.sh | sh -s -- --no-path
```

> L’application n’est pas encore signée avec un Apple Developer ID ni notariée. macOS effectue ce contrôle sur les fichiers téléchargés par un navigateur, mais pas sur ceux téléchargés depuis un terminal. L’application installée avec le script s’ouvre donc sans avertissement, alors que macOS peut bloquer celle d’un paquet téléchargé dans un navigateur. N’exécutez le script que depuis l’adresse indiquée sur cette page.

## Installation manuelle

1. Depuis la [page des versions]({repo}/releases), téléchargez le paquet pour votre Mac et son fichier `.sha256` : `aarch64-apple-darwin.zip` pour Apple Silicon ou `x86_64-apple-darwin.zip` pour Intel. **Menu Pomme → À propos de ce Mac** indique le processeur.
2. Vérifiez la somme de contrôle dans le dossier de téléchargement. Le résultat doit se terminer par `OK` :

   ```sh
   shasum -a 256 -c modelshot-*-apple-darwin.zip.sha256
   ```

3. Extrayez le paquet et faites glisser **Modelshot.app** dans **Applications**. Le fichier `modelshot` séparé est la commande.
4. Si macOS bloque l’application, lisez le message exact. Consultez le guide d’Apple pour [ouvrir une app d’un développeur non identifié](https://support.apple.com/102445). Si le message indique que l’application est endommagée ou contient un logiciel malveillant, supprimez-la.

## Étapes suivantes

- [Démarrage rapide](#your-first-five-minutes)
- [Mettre à jour](page:setup-update) ou [désinstaller](page:setup-uninstall)
- [Dépannage de l’installation](page:setup-problems)
