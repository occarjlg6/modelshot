---
title: Installa Modelshot
description: Un solo comando installa Modelshot su Linux, macOS e Windows, senza diritti di amministratore.
---

Modelshot è formato da un’applicazione desktop e da un comando, `modelshot`. Entrambi sono nello stesso pacchetto e usano gli stessi file. Non servono né un account né diritti di amministratore.

## Installa con un solo comando

Su Linux e macOS, incolla questo comando in un terminale:

```sh
curl -fsSL {site}/install.sh | sh
```

Su Windows, incolla questo comando in PowerShell:

```powershell
irm {site}/install.ps1 | iex
```

Poi apri **Modelshot** dal menu del sistema e scegli **Run offline example** (esegui l’esempio offline). Per ora l’applicazione è in inglese. L’esempio non richiede né una chiave né la rete. Vedi [Primi cinque minuti](#your-first-five-minutes).

Ogni sistema ha la propria pagina, che spiega che cosa modifica il programma di installazione e come installare manualmente: [Linux](page:setup-linux), [macOS](page:setup-macos) e [Windows](page:setup-windows).

## Che cosa fa il programma di installazione

1. Il programma cerca l’ultima versione su GitHub e scarica il pacchetto per il tuo sistema.
2. Confronta il pacchetto con il suo SHA-256. Se non corrispondono, si ferma e non apre nulla.
3. Avvia una volta il nuovo programma per verificare che funzioni su questo computer.
4. Mette l’applicazione in una cartella del tuo utente, o in Applicazioni su un Mac, la aggiunge al menu e rende disponibile il comando `modelshot` nei nuovi terminali.

Se un passaggio non riesce, non cambia nulla e una copia già installata continua a funzionare. Esegui di nuovo lo stesso comando per [aggiornare](page:setup-update).

Puoi leggere lo script prima di eseguirlo: [install.sh]({site}/install.sh) e [install.ps1]({site}/install.ps1).

> Il valore SHA-256 mostra che il download è completo e che non è stato alterato dopo la pubblicazione. Non dimostra chi lo ha pubblicato. I pacchetti non hanno ancora una firma verificata di chi li pubblica.

## Requisiti del computer

| Sistema | Che cosa serve |
| --- | --- |
| Linux | Un processore Intel o AMD a 64 bit (x86-64), glibc 2.35 o successiva, come in Ubuntu 22.04, e X11 o Wayland con OpenGL per la finestra |
| macOS | Processore Apple o Intel. I pacchetti sono compilati e testati su macOS 26 per i processori Apple e su macOS 15 per i processori Intel |
| Windows | Windows a 64 bit con Direct3D 12. Il pacchetto è testato su Windows Server 2025 |

Il programma occupa circa 50 MB. Il comando funziona anche senza schermo, per esempio su un server. Docker serve solo per [eseguire i programmi in Rust scritti da un modello](#code-execution).

Per fare domande a un modello reale ti serve anche un account presso un provider o un server di modelli sul tuo computer. Vedi [Provider](#provider).

## Altri modi per installare

- **Manualmente.** Scarica un pacchetto dalla [pagina delle versioni]({repo}/releases), confronta il suo checksum ed estrailo. La pagina di ogni sistema spiega come fare.
- **Dal codice sorgente.** Per altri processori e per sistemi meno recenti. Vedi [Compila dal codice sorgente](page:setup-from-source).
- **Su un computer senza internet.** Scarica il pacchetto su un altro computer e copialo su questo. In seguito Modelshot ha bisogno della rete solo per fare domande a un provider cloud o per aprire il marketplace.
