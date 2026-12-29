---
title: Installer sur Windows
description: Installez Modelshot sur Windows depuis PowerShell ou à partir du paquet, sans droits d’administrateur.
---

Le paquet prend en charge Windows 64 bits. L’application de bureau nécessite Direct3D 12. Visual C++, WSL et Rust ne sont pas nécessaires.

## Script d’installation

Exécutez dans **PowerShell** :

```powershell
irm {site}/install.ps1 | iex
```

Ouvrez ensuite **Modelshot** depuis le menu Démarrer. La commande `modelshot` est disponible dans le terminal actuel et dans les nouveaux.

Le script effectue les modifications suivantes, toutes pour l’utilisateur actuel :

| Emplacement | Contenu |
| --- | --- |
| `%LOCALAPPDATA%\Programs\Modelshot` | Programmes, documentation et licences |
| Menu Démarrer | Un raccourci |
| `PATH` de l’utilisateur | Le dossier des programmes |
| **Paramètres → Applications** | Une entrée qui indique la version et permet de désinstaller Modelshot |

Pour installer une version précise :

```powershell
$env:MODELSHOT_VERSION = '0.3.0-alpha.1'
irm {site}/install.ps1 | iex
```

> Les programmes ne portent pas encore de signature vérifiée. Windows contrôle les fichiers téléchargés par un navigateur, mais pas ceux téléchargés par PowerShell. L’application installée avec le script s’ouvre donc sans avertissement, alors que Windows peut en afficher un pour un paquet téléchargé dans un navigateur. N’exécutez le script que depuis l’adresse indiquée sur cette page.

## Installation manuelle

1. Depuis la [page des versions]({repo}/releases), téléchargez le fichier dont le nom se termine par `x86_64-pc-windows-msvc.zip` et son fichier `.sha256`.
2. Comparez les deux valeurs dans PowerShell, dans le dossier de téléchargement. Elles doivent être identiques, sans tenir compte de la casse :

   ```powershell
   (Get-FileHash modelshot-*-windows-msvc.zip).Hash
   Get-Content modelshot-*-windows-msvc.zip.sha256
   ```

3. Faites un clic droit sur le fichier ZIP, sélectionnez **Extraire tout** et ouvrez `modelshot-desktop.exe` dans le nouveau dossier. `modelshot.exe` est le programme en ligne de commande.
4. La première fois, Windows peut indiquer qu’il a protégé votre ordinateur, car il ne connaît pas l’éditeur. Si les deux valeurs étaient identiques, sélectionnez **Informations complémentaires**, puis **Exécuter quand même**.

Extrayez le fichier ZIP avant d’exécuter les programmes.

> [Smart App Control](https://support.microsoft.com/windows/security/threat-malware-protection/smart-app-control-frequently-asked-questions), dans Windows 11, bloque toutes les applications sans signature vérifiée et n’accepte aucune exception pour une seule application. S’il est activé, Modelshot ne démarre pas, quelle que soit la méthode d’installation.

## Windows sur Arm

Il n’existe pas de paquet pour Arm. Le script installe le paquet pour Intel, que Windows 11 exécute par émulation. Cette configuration n’a pas été testée.

## Étapes suivantes

- [Démarrage rapide](#quickstart)
- [Mettre à jour](page:setup-update) ou [désinstaller](page:setup-uninstall)
- [Dépannage de l’installation](page:setup-problems)
