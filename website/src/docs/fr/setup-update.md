---
title: Mettre à jour Modelshot
description: Comment mettre à jour Modelshot, revenir à une version antérieure et garder vos instantanés.
---

Modelshot ne cherche jamais de mises à jour et ne change jamais de lui-même. C’est vous qui décidez quand le mettre à jour.

## Mettre à jour

Exécutez la commande que vous avez utilisée pour l’installer. Elle remplace le programme et garde vos instantanés, vos benchmarks et vos paramètres.

Sur Linux et macOS :

```sh
curl -fsSL {site}/install.sh | sh
```

Sur Windows, après avoir fermé Modelshot :

```powershell
irm {site}/install.ps1 | iex
```

Si le téléchargement ou le contrôle échoue, la copie que vous avez reste en place.

Si vous avez installé le paquet à la main, extrayez le nouveau dans un autre dossier et supprimez l’ancien dossier. Vos données se trouvent ailleurs. Rien n’est donc perdu. Consultez [Dossier de données](#data-folder).

## Savoir quelle version vous avez

```sh
modelshot --version
```

Dans l’application, ouvrez **Tools** (outils) et choisissez **About Modelshot**. La [page des versions]({repo}/releases) indique ce qui a changé dans chaque version.

## Revenir à une version antérieure

Sur Linux et macOS :

```sh
curl -fsSL {site}/install.sh | sh -s -- --version 0.3.0
```

Sur Windows :

```powershell
$env:MODELSHOT_VERSION = '0.3.0'
irm {site}/install.ps1 | iex
```

Une version antérieure peut refuser des fichiers écrits par une version plus récente. Elle ne les modifie jamais. Ils s’ouvrent donc à nouveau après une mise à jour. Par précaution, [faites une sauvegarde](#back-up-or-move-your-data) avant de revenir en arrière.
