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
curl -fsSL {site}/install.sh | sh -s -- --version 0.3.0-alpha.1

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
4. Apri **Modelshot**. La prima volta macOS blocca le app scaricate dal browser che non sono autenticate da Apple, come questa. Il messaggio indica che “Modelshot” non è stata aperta e che Apple non ha potuto verificare che sia priva di malware.

   Significa che Apple non ha controllato l’app, non che abbia trovato malware. Il testo esatto dipende dalla versione di macOS. Se il checksum corrisponde:

   1. Chiudi il messaggio senza scegliere il pulsante che sposta l’app nel Cestino.
   2. Apri **Impostazioni di Sistema → Privacy e sicurezza** e scorri fino a **Sicurezza**.
   3. Scegli **Apri comunque** e conferma. Il pulsante resta disponibile per circa un’ora dopo il blocco.

   Consulta la guida di Apple per [aprire le app in modo sicuro](https://support.apple.com/102445).

> Se macOS indica che l’app **è danneggiata** o che **danneggerà il computer**, non aprirla. Elimina l’app e il pacchetto.

## Passaggi successivi

- [Guida rapida](#quickstart)
- [Aggiorna](page:setup-update) o [disinstalla](page:setup-uninstall)
- [Problemi di installazione](page:setup-problems)
