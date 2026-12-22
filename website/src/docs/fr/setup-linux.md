---
title: Modelshot sur Linux
description: Comment installer Modelshot sur Linux avec une seule commande ou à partir du paquet, et de quelles bibliothèques sa fenêtre a besoin.
---

Le paquet est destiné aux processeurs Intel et AMD 64 bits (x86-64), avec glibc 2.35 ou plus récente. Ubuntu 22.04, Debian 12, Fedora 36 et toutes les versions ultérieures ont une glibc assez récente.

## Installer avec une seule commande

```sh
curl -fsSL {site}/install.sh | sh
```

Le programme d’installation a besoin de `curl` ou de `wget`, et de `unzip` ou de `python3` pour ouvrir le paquet. Ouvrez ensuite un nouveau terminal pour utiliser la commande `modelshot`.

Voici ce que le programme d’installation écrit, uniquement dans votre dossier personnel :

| Emplacement | Contenu |
| --- | --- |
| `~/.local/lib/modelshot` | Les programmes, les guides et les licences |
| `~/.local/bin/modelshot` et `modelshot-desktop` | Des liens vers les deux programmes |
| `~/.local/share/applications` | L’entrée du menu |
| `~/.local/share/icons` | L’icône |
| Le profil de votre shell | Une ligne qui ajoute `~/.local/bin` au `PATH`, seulement si elle manquait |

Ajoutez les options après `sh -s --` :

```sh
# Une version précise au lieu de la dernière
curl -fsSL {site}/install.sh | sh -s -- --version 0.3.0

# Ne pas toucher au profil du shell
curl -fsSL {site}/install.sh | sh -s -- --no-path
```

## Bibliothèques pour la fenêtre

La plupart des environnements de bureau les ont déjà. Le programme d’installation vous indique s’il en manque. Sur Debian et Ubuntu :

```sh
sudo apt-get install libx11-6 libxcursor1 libxi6 libxrandr2 \
  libxcb1 libxkbcommon0 libxkbcommon-x11-0 libwayland-client0 \
  libegl1 libgl1 libgl1-mesa-dri
```

Sur les autres distributions, cherchez les paquets qui contiennent `libxkbcommon-x11.so.0`, `libEGL.so.1` et `libGL.so.1`. La commande `modelshot` n’a besoin d’aucune de ces bibliothèques.

## Installer à la main

1. Depuis la [page des versions]({repo}/releases), téléchargez le fichier qui se termine par `x86_64-unknown-linux-gnu.zip` et le fichier `.sha256` placé à côté.
2. Comparez les deux dans le dossier où vous les avez téléchargés. La réponse doit se terminer par `OK` :

   ```sh
   sha256sum -c modelshot-*-x86_64-unknown-linux-gnu.zip.sha256
   ```

3. Extrayez le paquet et démarrez l’application :

   ```sh
   unzip modelshot-*-x86_64-unknown-linux-gnu.zip
   cd modelshot-*-x86_64-unknown-linux-gnu
   ./modelshot-desktop
   ```

Les programmes fonctionnent depuis n’importe quel dossier. Si le terminal répond `Permission denied` (« Permission non accordée »), exécutez d’abord `chmod u+x modelshot modelshot-desktop`.

## Sous-système Windows pour Linux

Utilisez la même commande dans la distribution Linux. La fenêtre a besoin de WSLg, fourni avec Windows 11 et avec les versions actuelles de WSL. Dans l’une des premières versions préliminaires, la fenêtre se fermait quand on la redimensionnait sous WSLg. Personne n’a encore vérifié si c’est toujours le cas. Si cela vous arrive, utilisez plutôt le [paquet pour Windows](page:setup-windows).

## Étapes suivantes

- [Vos cinq premières minutes](#your-first-five-minutes)
- [Mettre à jour](page:setup-update) ou [désinstaller](page:setup-uninstall) Modelshot
- [Problèmes d’installation](page:setup-problems)
