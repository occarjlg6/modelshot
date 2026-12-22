---
title: Désinstaller Modelshot
description: Désinstallez le programme, et supprimez vos instantanés seulement si vous le voulez.
---

Désinstaller le programme ne supprime jamais vos instantanés, vos benchmarks ni vos paramètres. Les supprimer est une étape distincte.

## Désinstaller le programme

Sur Linux et macOS :

```sh
curl -fsSL {site}/install.sh | sh -s -- --uninstall
```

Cette commande retire les programmes, l’entrée du menu et la ligne que le programme d’installation a ajoutée au profil de votre shell.

Sur Windows, ouvrez **Paramètres → Applications → Applications installées**, cherchez **Modelshot** et choisissez **Désinstaller**.

Si vous avez extrait le paquet à la main, supprimez son dossier. Si vous avez compilé Modelshot avec Cargo, consultez [Compiler à partir du code source](page:setup-from-source#update-and-remove).

## Supprimer vos données

Cette opération supprime tous les instantanés, benchmarks et rapports du dossier de données, et rien ne permet de les récupérer. En cas de doute, [faites d’abord une sauvegarde](#back-up-or-move-your-data).

1. Trouvez le dossier. C’est `~/.local/share/modelshot` sur Linux, `~/Library/Application Support/io.github.occarjlg6.Modelshot` sur macOS et `%LOCALAPPDATA%\Modelshot\data` sur Windows. Si vous avez défini `MODELSHOT_HOME`, c’est le dossier que vous avez choisi.
2. Regardez s’il contient quelque chose que vous voulez garder.
3. Supprimez-le comme n’importe quel autre dossier.

Si vous avez coché la case pour mémoriser une [clé API](#api-key), la clé se trouve dans le trousseau de mots de passe de votre système et non dans ce dossier. Retirez-la dans l’application avant de désinstaller Modelshot. Vous pouvez aussi la supprimer plus tard. Cherchez alors **Modelshot** dans **Gestionnaire d’identification** sur Windows, ou dans **Mots de passe et clés** sur Linux. Sur macOS, Modelshot n’enregistre jamais la clé.
