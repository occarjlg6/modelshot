---
title: Installer sur Linux
description: Installez Modelshot sur Linux avec le script ou à partir du paquet, ainsi que les dépendances de l’interface graphique.
---

Le paquet prend en charge les processeurs Intel et AMD 64 bits (x86-64) avec glibc 2.35 ou ultérieure, notamment sur Ubuntu 22.04, Debian 12, Fedora 36 et leurs versions ultérieures.

## Script d’installation

```sh
curl -fsSL {site}/install.sh | sh
```

Le script nécessite `curl` ou `wget`, ainsi que `unzip` ou `python3`. Après l’installation, ouvrez un nouveau terminal pour utiliser la commande `modelshot`.

Il écrit les fichiers suivants, tous dans votre dossier personnel :

| Chemin | Contenu |
| --- | --- |
| `~/.local/lib/modelshot` | Programmes, documentation et licences |
| `~/.local/bin/modelshot` et `modelshot-desktop` | Liens vers les deux programmes |
| `~/.local/share/applications` | Entrée du menu |
| `~/.local/share/icons` | Icône |
| Profil de votre shell | Une ligne qui ajoute `~/.local/bin` au `PATH`, seulement si elle est absente. Avec Bash, la ligne est aussi ajoutée à un profil de connexion qui ne charge pas `~/.bashrc` |

Les options se placent après `sh -s --` :

```sh
# Installer une version précise
curl -fsSL {site}/install.sh | sh -s -- --version 0.3.0-alpha.1

# Ne pas modifier le profil du shell
curl -fsSL {site}/install.sh | sh -s -- --no-path
```

## Dépendances de l’interface graphique

La plupart des environnements de bureau incluent ces bibliothèques. Le script indique celles qui manquent. Sur Debian et Ubuntu :

```sh
sudo apt-get install libx11-6 libxcursor1 libxi6 libxrandr2 \
  libxcb1 libxkbcommon0 libxkbcommon-x11-0 libwayland-client0 \
  libegl1 libgl1 libgl1-mesa-dri
```

Sur les autres distributions, installez les paquets qui fournissent `libxkbcommon-x11.so.0`, `libEGL.so.1` et `libGL.so.1`. La commande `modelshot` n’en a pas besoin.

## Installation manuelle

1. Depuis la [page des versions]({repo}/releases), téléchargez le fichier dont le nom se termine par `x86_64-unknown-linux-gnu.zip` et son fichier `.sha256`.
2. Vérifiez la somme de contrôle dans le dossier de téléchargement. Le résultat doit se terminer par `OK` :

   ```sh
   sha256sum -c modelshot-*-x86_64-unknown-linux-gnu.zip.sha256
   ```

3. Extrayez le paquet et démarrez l’application :

   ```sh
   unzip modelshot-*-x86_64-unknown-linux-gnu.zip
   cd modelshot-*-x86_64-unknown-linux-gnu
   ./modelshot-desktop
   ```

Les programmes fonctionnent depuis n’importe quel dossier. Si le shell affiche `Permission denied`, exécutez d’abord `chmod u+x modelshot modelshot-desktop`.

## Windows Subsystem for Linux

Exécutez le script d’installation dans la distribution Linux. L’application de bureau nécessite WSLg, inclus dans Windows 11 et dans les versions actuelles de WSL.

Dans une version préliminaire, l’application se fermait lors du redimensionnement de la fenêtre avec WSLg. Ce cas n’a pas été retesté. S’il se produit, utilisez le [paquet pour Windows](page:setup-windows).

## Étapes suivantes

- [Démarrage rapide](#quickstart)
- [Mettre à jour](page:setup-update) ou [désinstaller](page:setup-uninstall)
- [Dépannage de l’installation](page:setup-problems)
