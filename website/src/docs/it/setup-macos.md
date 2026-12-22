---
title: Modelshot su macOS
description: Installa Modelshot su un Mac con processore Apple o Intel, con un solo comando o dal pacchetto.
---

C’è un pacchetto per i processori Apple e uno per quelli Intel. Il programma di installazione sceglie quello giusto.

## Installa con un solo comando

Apri **Terminale** e incolla questo comando:

```sh
curl -fsSL {site}/install.sh | sh
```

Poi apri **Modelshot** da Applicazioni o con Spotlight. Apri un nuovo terminale per usare il comando `modelshot`.

Ecco che cosa scrive:

| Posizione | Che cos’è |
| --- | --- |
| `/Applications/Modelshot.app` | L’applicazione. Va in `~/Applications` se il tuo utente non può scrivere nella prima cartella |
| `~/.local/lib/modelshot` | Il comando, le guide e le licenze |
| `~/.local/bin/modelshot` | Un collegamento al comando |
| Il profilo della shell | Una riga che aggiunge `~/.local/bin` al `PATH`, solo se mancava |

Aggiungi le opzioni dopo `sh -s --`:

```sh
# Una versione precisa invece dell’ultima
curl -fsSL {site}/install.sh | sh -s -- --version 0.3.0

# Non modificare il profilo della shell
curl -fsSL {site}/install.sh | sh -s -- --no-path
```

> L’applicazione non è ancora firmata con un Apple Developer ID né autenticata da Apple. macOS lo verifica per i file scaricati con un browser, e un terminale non contrassegna i suoi download per quella verifica. Per questo l’applicazione si apre senza domande quando la installi con il comando qui sopra, mentre macOS può bloccarla quando scarichi il pacchetto con un browser. Usa solo l’indirizzo in questa pagina.

## Installa manualmente

1. Apri **menu Apple → Informazioni su questo Mac**. Per un chip della serie M, scegli il file che termina con `aarch64-apple-darwin.zip`. Per un processore Intel, scegli `x86_64-apple-darwin.zip`. Entrambi sono nella [pagina delle versioni]({repo}/releases). Scarica anche il file `.sha256` che accompagna quello scelto.
2. Confronta il pacchetto con quel file, nella cartella del download. Il risultato deve terminare con `OK`:

   ```sh
   shasum -a 256 -c modelshot-*-apple-darwin.zip.sha256
   ```

3. Estrai il pacchetto e trascina **Modelshot.app** in **Applicazioni**. Il file separato `modelshot` è il comando.
4. Se macOS non ti permette di aprire l’applicazione, leggi il messaggio esatto. Apple spiega [come aprire un’app di uno sviluppatore non identificato](https://support.apple.com/102445). Se un avviso dice che l’applicazione è danneggiata o contiene malware, eliminala.

## Passi successivi

- [Primi cinque minuti](#your-first-five-minutes)
- [Aggiorna](page:setup-update) o [rimuovi](page:setup-uninstall) Modelshot
- [Problemi di installazione](page:setup-problems)
