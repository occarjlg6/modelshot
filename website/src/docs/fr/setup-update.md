---
title: Mettre à jour Modelshot
description: Mettez à jour Modelshot, consultez la version installée ou installez une version antérieure.
---

Modelshot ne recherche et n’installe aucune mise à jour automatiquement.

## Mettre à jour

Relancez le script d’installation. Il remplace les programmes et conserve vos instantanés, vos benchmarks et vos paramètres.

Sur Linux et macOS :

```sh
curl -fsSL {site}/install.sh | sh
```

Sur Windows, fermez d’abord Modelshot :

```powershell
irm {site}/install.ps1 | iex
```

Si le téléchargement ou la vérification échoue, la version installée reste inchangée.

Après une installation manuelle, extrayez le nouveau paquet dans un autre dossier et supprimez l’ancien. Vos données sont stockées séparément. Consultez [Dossier de données](#data-folder).

## Consulter la version installée

```sh
modelshot --version
```

Dans l’application, sélectionnez **Outils → À propos de Modelshot**. Les nouveautés de chaque version figurent sur la [page des versions]({repo}/releases).

## Installer une version antérieure

Sur Linux et macOS :

```sh
curl -fsSL {site}/install.sh | sh -s -- --version 0.3.0
```

Sur Windows :

```powershell
$env:MODELSHOT_VERSION = '0.3.0'
irm {site}/install.ps1 | iex
```

Une version antérieure peut refuser d’ouvrir les fichiers écrits par une version plus récente. Elle ne les modifie pas. [Sauvegardez vos données](#back-up-or-move-your-data) avant de revenir à une version antérieure.
