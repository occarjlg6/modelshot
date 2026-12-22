---
title: Modelshot su Linux
description: Installa Modelshot su Linux con un solo comando o dal pacchetto, e scopri quali librerie servono alla finestra.
---

Il pacchetto è per processori Intel e AMD a 64 bit (x86-64) con glibc 2.35 o successiva. Ubuntu 22.04, Debian 12, Fedora 36 e tutte le versioni successive la includono.

## Installa con un solo comando

```sh
curl -fsSL {site}/install.sh | sh
```

Il programma di installazione richiede `curl` o `wget`, e `unzip` o `python3` per aprire il pacchetto. Dopo l’installazione, apri un nuovo terminale per usare il comando `modelshot`.

Ecco che cosa scrive, tutto nella tua cartella home:

| Posizione | Che cos’è |
| --- | --- |
| `~/.local/lib/modelshot` | I programmi, le guide e le licenze |
| `~/.local/bin/modelshot` e `modelshot-desktop` | Collegamenti ai due programmi |
| `~/.local/share/applications` | La voce nel menu |
| `~/.local/share/icons` | L’icona |
| Il profilo della shell | Una riga che aggiunge `~/.local/bin` al `PATH`, solo se mancava |

Aggiungi le opzioni dopo `sh -s --`:

```sh
# Una versione precisa invece dell’ultima
curl -fsSL {site}/install.sh | sh -s -- --version 0.3.0

# Non modificare il profilo della shell
curl -fsSL {site}/install.sh | sh -s -- --no-path
```

## Librerie per la finestra

La maggior parte degli ambienti desktop le ha già. Il programma di installazione ti avvisa se ne manca qualcuna. Su Debian e Ubuntu:

```sh
sudo apt-get install libx11-6 libxcursor1 libxi6 libxrandr2 \
  libxcb1 libxkbcommon0 libxkbcommon-x11-0 libwayland-client0 \
  libegl1 libgl1 libgl1-mesa-dri
```

Su altre distribuzioni, cerca i pacchetti che contengono `libxkbcommon-x11.so.0`, `libEGL.so.1` e `libGL.so.1`. Il comando `modelshot` non richiede nessuna di queste librerie.

## Installa manualmente

1. Scarica dalla [pagina delle versioni]({repo}/releases) il file che termina con `x86_64-unknown-linux-gnu.zip` e il file `.sha256` che lo accompagna.
2. Confronta i due file nella cartella del download. Il risultato deve terminare con `OK`:

   ```sh
   sha256sum -c modelshot-*-x86_64-unknown-linux-gnu.zip.sha256
   ```

3. Estrai il pacchetto e avvia l’applicazione:

   ```sh
   unzip modelshot-*-x86_64-unknown-linux-gnu.zip
   cd modelshot-*-x86_64-unknown-linux-gnu
   ./modelshot-desktop
   ```

I programmi funzionano da qualsiasi cartella. Se il terminale risponde `Permission denied` o `Permesso negato`, esegui prima `chmod u+x modelshot modelshot-desktop`.

## Sottosistema Windows per Linux

Usa lo stesso comando all’interno della distribuzione Linux. La finestra richiede WSLg, incluso in Windows 11 e nelle versioni attuali di WSL. In una delle prime versioni di anteprima, la finestra si chiudeva quando veniva ridimensionata con WSLg. Nessuno ha ancora verificato se succede tuttora. Se ti succede, usa invece il [pacchetto per Windows](page:setup-windows).

## Passi successivi

- [Primi cinque minuti](#your-first-five-minutes)
- [Aggiorna](page:setup-update) o [rimuovi](page:setup-uninstall) Modelshot
- [Problemi di installazione](page:setup-problems)
