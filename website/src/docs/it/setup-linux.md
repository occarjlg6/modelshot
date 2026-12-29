---
title: Installa su Linux
description: Installa Modelshot su Linux con lo script o dal pacchetto, con le librerie per l’interfaccia grafica.
---

Il pacchetto supporta i processori Intel e AMD a 64 bit (x86-64) con glibc 2.35 o successiva, inclusi Ubuntu 22.04, Debian 12, Fedora 36 e versioni successive.

## Script di installazione

```sh
curl -fsSL {site}/install.sh | sh
```

Lo script richiede `curl` o `wget`, e `unzip` o `python3`. Dopo l’installazione, apri un nuovo terminale per usare il comando `modelshot`.

Scrive questi file, tutti nella tua cartella home:

| Percorso | Contenuto |
| --- | --- |
| `~/.local/lib/modelshot` | Programmi, documentazione e licenze |
| `~/.local/bin/modelshot` e `modelshot-desktop` | Collegamenti ai due programmi |
| `~/.local/share/applications` | Voce del menu |
| `~/.local/share/icons` | Icona |
| Profilo della tua shell | Una riga che aggiunge `~/.local/bin` al `PATH`, solo se manca. Con Bash, la riga viene aggiunta anche a un profilo di login che non carica `~/.bashrc` |

Le opzioni vanno dopo `sh -s --`:

```sh
# Installare una versione specifica
curl -fsSL {site}/install.sh | sh -s -- --version 0.3.0-alpha.1

# Non modificare il profilo della shell
curl -fsSL {site}/install.sh | sh -s -- --no-path
```

## Librerie per l’interfaccia grafica

La maggior parte degli ambienti desktop include già queste librerie. Lo script indica quelle mancanti. Su Debian e Ubuntu:

```sh
sudo apt-get install libx11-6 libxcursor1 libxi6 libxrandr2 \
  libxcb1 libxkbcommon0 libxkbcommon-x11-0 libwayland-client0 \
  libegl1 libgl1 libgl1-mesa-dri
```

Su altre distribuzioni, installa i pacchetti che forniscono `libxkbcommon-x11.so.0`, `libEGL.so.1` e `libGL.so.1`. Il comando `modelshot` non ne richiede nessuna.

## Installazione manuale

1. Dalla [pagina delle versioni]({repo}/releases), scarica il file che termina con `x86_64-unknown-linux-gnu.zip` e il relativo file `.sha256`.
2. Verifica il checksum nella cartella del download. L’output deve terminare con `OK`:

   ```sh
   sha256sum -c modelshot-*-x86_64-unknown-linux-gnu.zip.sha256
   ```

3. Estrai il pacchetto e avvia l’app:

   ```sh
   unzip modelshot-*-x86_64-unknown-linux-gnu.zip
   cd modelshot-*-x86_64-unknown-linux-gnu
   ./modelshot-desktop
   ```

I programmi funzionano da qualsiasi cartella. Se la shell mostra `Permission denied`, esegui prima `chmod u+x modelshot modelshot-desktop`.

## Windows Subsystem for Linux

Esegui lo script di installazione all’interno della distribuzione Linux. L’app desktop richiede WSLg, incluso in Windows 11 e nelle versioni attuali di WSL.

In una versione di anteprima, l’app si chiudeva quando si ridimensionava la finestra con WSLg. Il caso non è stato testato di nuovo. Se si verifica, usa il [pacchetto per Windows](page:setup-windows).

## Passaggi successivi

- [Guida rapida](#quickstart)
- [Aggiorna](page:setup-update) o [disinstalla](page:setup-uninstall)
- [Problemi di installazione](page:setup-problems)
