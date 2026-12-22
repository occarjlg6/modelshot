---
title: Modelshot sur macOS
description: Comment installer Modelshot sur un Mac à puce Apple ou à processeur Intel, avec une seule commande ou à partir du paquet.
---

Il existe un paquet pour les puces Apple et un autre pour les processeurs Intel. Le programme d’installation choisit le bon.

## Installer avec une seule commande

Ouvrez **Terminal** et collez ceci :

```sh
curl -fsSL {site}/install.sh | sh
```

Ouvrez ensuite **Modelshot** depuis Applications ou avec Spotlight. Ouvrez un nouveau terminal pour utiliser la commande `modelshot`.

Voici ce que le programme d’installation écrit :

| Emplacement | Contenu |
| --- | --- |
| `/Applications/Modelshot.app` | L’application. Elle va dans `~/Applications` si votre compte utilisateur ne peut pas écrire dans le premier dossier |
| `~/.local/lib/modelshot` | La commande, les guides et les licences |
| `~/.local/bin/modelshot` | Un lien vers la commande |
| Le profil de votre shell | Une ligne qui ajoute `~/.local/bin` au `PATH`, seulement si elle manquait |

Ajoutez les options après `sh -s --` :

```sh
# Une version précise au lieu de la dernière
curl -fsSL {site}/install.sh | sh -s -- --version 0.3.0

# Ne pas toucher au profil du shell
curl -fsSL {site}/install.sh | sh -s -- --no-path
```

> L’application n’est pas encore signée avec un Developer ID d’Apple, ni notarisée. macOS contrôle ces deux points pour les fichiers téléchargés avec un navigateur, et un terminal ne marque pas ses téléchargements pour ce contrôle. L’application s’ouvre donc sans question si vous l’installez avec la commande ci-dessus, et macOS peut la bloquer si vous téléchargez le paquet avec un navigateur. Utilisez uniquement l’adresse de cette page.

## Installer à la main

1. Ouvrez **menu Pomme → À propos de ce Mac**. Pour une puce de la série M, prenez le fichier qui se termine par `aarch64-apple-darwin.zip`. Pour un processeur Intel, prenez `x86_64-apple-darwin.zip`. Les deux se trouvent sur la [page des versions]({repo}/releases). Téléchargez aussi le fichier `.sha256` placé à côté.
2. Comparez le paquet à ce fichier, dans le dossier où vous les avez téléchargés. La réponse doit se terminer par `OK` :

   ```sh
   shasum -a 256 -c modelshot-*-apple-darwin.zip.sha256
   ```

3. Extrayez le paquet et faites glisser **Modelshot.app** vers **Applications**. L’autre fichier, `modelshot`, est la commande.
4. Si macOS ne vous laisse pas ouvrir l’application, lisez exactement ce que dit le message. Apple explique [comment ouvrir une application d’un développeur inconnu](https://support.apple.com/102445). Si un avertissement indique que l’application est endommagée ou qu’elle contient un logiciel malveillant, supprimez-la.

## Étapes suivantes

- [Vos cinq premières minutes](#your-first-five-minutes)
- [Mettre à jour](page:setup-update) ou [désinstaller](page:setup-uninstall) Modelshot
- [Problèmes d’installation](page:setup-problems)
