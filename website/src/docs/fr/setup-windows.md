---
title: Modelshot sur Windows
description: Comment installer Modelshot sur Windows depuis PowerShell ou à partir du paquet, sans droits d’administrateur.
---

Le paquet est destiné à Windows 64 bits avec Direct3D 12. Il contient tout ce dont il a besoin. Vous n’avez donc pas à installer Visual C++, WSL ni Rust.

## Installer avec une seule commande

Ouvrez **PowerShell** depuis le menu Démarrer et collez ceci :

```powershell
irm {site}/install.ps1 | iex
```

Ouvrez ensuite **Modelshot** depuis le menu Démarrer. La commande `modelshot` fonctionne tout de suite dans le même terminal, ainsi que dans les nouveaux.

Voici ce que le programme d’installation écrit, uniquement pour votre compte utilisateur :

| Emplacement | Contenu |
| --- | --- |
| `%LOCALAPPDATA%\Programs\Modelshot` | Les programmes, les guides et les licences |
| Le menu Démarrer | Un raccourci |
| Le `PATH` de votre compte utilisateur | Le dossier des programmes |
| **Paramètres → Applications** | Une entrée, pour voir la version et pour désinstaller Modelshot |

Pour installer une version précise au lieu de la dernière :

```powershell
$env:MODELSHOT_VERSION = '0.3.0'
irm {site}/install.ps1 | iex
```

> Les programmes ne portent pas encore la signature d’un éditeur vérifié. Windows contrôle les fichiers téléchargés avec un navigateur, et PowerShell ne marque pas ses téléchargements pour ce contrôle. L’application s’ouvre donc sans question si vous l’installez avec la commande ci-dessus, et Windows peut afficher un avertissement si vous téléchargez le paquet avec un navigateur. Utilisez uniquement l’adresse de cette page.

## Installer à la main

1. Depuis la [page des versions]({repo}/releases), téléchargez le fichier qui se termine par `x86_64-pc-windows-msvc.zip` et le fichier `.sha256` placé à côté.
2. Dans PowerShell, comparez les deux valeurs dans le dossier où vous avez téléchargé les fichiers. Elles doivent être identiques. La différence entre majuscules et minuscules n’a pas d’importance :

   ```powershell
   (Get-FileHash modelshot-*-windows-msvc.zip).Hash
   Get-Content modelshot-*-windows-msvc.zip.sha256
   ```

3. Faites un clic droit sur le fichier ZIP, choisissez **Extraire tout** et ouvrez `modelshot-desktop.exe` dans le nouveau dossier. `modelshot.exe` est la commande, pour un terminal.

Ne démarrez pas les programmes depuis le fichier ZIP sans l’avoir extrait.

## Windows sur Arm

Il n’existe pas de paquet pour les processeurs Arm. Windows 11 peut exécuter sur ces processeurs des programmes conçus pour Intel, et le programme d’installation utilise alors le paquet pour Intel. Personne n’a encore testé Modelshot sur un tel ordinateur.

## Étapes suivantes

- [Vos cinq premières minutes](#your-first-five-minutes)
- [Mettre à jour](page:setup-update) ou [désinstaller](page:setup-uninstall) Modelshot
- [Problèmes d’installation](page:setup-problems)
