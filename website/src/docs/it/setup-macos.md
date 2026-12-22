---
title: Installa su macOS
description: Installa Modelshot su un Mac con Apple Silicon o Intel, con lo script o dal pacchetto.
---

Esistono pacchetti separati per Apple Silicon e Intel. Lo script di installazione seleziona quello corretto.

## Script di installazione

Esegui in **Terminale**:

```sh
curl -fsSL {site}/install.sh | sh
```

Poi apri **Modelshot** da Applicazioni o Spotlight. Per usare il comando `modelshot`, apri un nuovo terminale.

Lo script scrive questi file:

| Percorso | Contenuto |
| --- | --- |
| `/Applications/Modelshot.app` | App desktop. Installata in `~/Applications` se il tuo utente non può scrivere in `/Applications` |
| `~/.local/lib/modelshot` | Comando, documentazione e licenze |
| `~/.local/bin/modelshot` | Collegamento al comando |
| Profilo della tua shell | Una riga che aggiunge `~/.local/bin` al `PATH`, solo se manca |

Le opzioni vanno dopo `sh -s --`:

```sh
# Installare una versione specifica
curl -fsSL {site}/install.sh | sh -s -- --version 0.3.0

# Non modificare il profilo della shell
curl -fsSL {site}/install.sh | sh -s -- --no-path
```

> L’app non è ancora firmata con un Apple Developer ID né autenticata da Apple. macOS esegue questo controllo sui file scaricati da un browser, ma non su quelli scaricati da un terminale. Un’app installata con lo script si apre quindi senza avvisi, mentre macOS può bloccare quella di un pacchetto scaricato dal browser. Esegui lo script solo dall’indirizzo indicato in questa pagina.

## Installazione manuale

1. Dalla [pagina delle versioni]({repo}/releases), scarica il pacchetto per il tuo Mac e il relativo file `.sha256`: `aarch64-apple-darwin.zip` per Apple Silicon o `x86_64-apple-darwin.zip` per Intel. **Menu Apple → Informazioni su questo Mac** mostra il processore.
2. Verifica il checksum nella cartella del download. L’output deve terminare con `OK`:

   ```sh
   shasum -a 256 -c modelshot-*-apple-darwin.zip.sha256
   ```

3. Estrai il pacchetto e trascina **Modelshot.app** in **Applicazioni**. Il file separato `modelshot` è il comando.
4. Se macOS blocca l’app, leggi il messaggio esatto. Consulta la guida di Apple per [aprire un’app di uno sviluppatore sconosciuto](https://support.apple.com/102445). Se il messaggio indica che l’app è danneggiata o contiene malware, eliminala.

## Passaggi successivi

- [Guida rapida](#your-first-five-minutes)
- [Aggiorna](page:setup-update) o [disinstalla](page:setup-uninstall)
- [Problemi di installazione](page:setup-problems)
