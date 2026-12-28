---
title: Désinstaller Modelshot
description: Désinstallez Modelshot et, si vous le souhaitez, supprimez ses données.
---

La désinstallation de Modelshot ne supprime ni vos tests, ni vos jeux de questions, ni vos paramètres.

## Désinstaller les programmes

Sur Linux et macOS :

```sh
curl -fsSL {site}/install.sh | sh -s -- --uninstall
```

Cette commande supprime les programmes, l’entrée du menu et la ligne ajoutée au profil de votre shell.

Sur Windows, ouvrez **Paramètres → Applications → Applications installées**, recherchez **Modelshot** et sélectionnez **Désinstaller**.

Après une installation manuelle, supprimez le dossier extrait. Pour une installation avec Cargo, consultez [Compiler à partir du code source](page:setup-from-source#update-or-uninstall).

## Supprimer vos données

Cette opération supprime définitivement tous les tests, jeux de questions et rapports du dossier de données. [Sauvegardez d’abord vos données](#back-up-or-move-your-data) si vous pouvez en avoir besoin.

1. Localisez le dossier de données : `~/.local/share/modelshot` sur Linux, `~/Library/Application Support/io.github.occarjlg6.Modelshot` sur macOS ou `%LOCALAPPDATA%\Modelshot\data` sur Windows. Si `MODELSHOT_HOME` est définie, les données se trouvent dans ce dossier.
2. Copiez les fichiers que vous souhaitez conserver.
3. Supprimez le dossier.

Une [clé API](#api-key) mémorisée se trouve dans le trousseau de mots de passe du système, et non dans ce dossier. Supprimez-la dans l’application avant la désinstallation, ou plus tard en supprimant l’entrée **Modelshot** du **Gestionnaire d’identification** sur Windows ou de **Mots de passe et clés** sur Linux. Sur macOS, Modelshot n’enregistre aucune clé API.
