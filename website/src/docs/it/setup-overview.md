---
title: Installa Modelshot
description: Installa l’app desktop e la riga di comando di Modelshot su Linux, macOS e Windows.
---

Il pacchetto contiene l’app desktop e il comando `modelshot`, che usano gli stessi file. L’installazione non richiede un account né diritti di amministratore.

## Script di installazione

Su Linux e macOS, esegui in un terminale:

```sh
curl -fsSL {site}/install.sh | sh
```

Su Windows, esegui in PowerShell:

```powershell
irm {site}/install.ps1 | iex
```

L’app si avvia in inglese. Per [cambiare lingua](#language), apri **Settings**.

Per verificare l’installazione, apri **Modelshot** e seleziona **Strumenti → Esegui esempio offline**. Si apre un confronto simulato, senza chiave API né connessione di rete. Per creare i tuoi snapshot, segui la [Guida rapida](#quickstart).

I file installati, le opzioni e l’installazione manuale sono descritti nelle pagine di [Linux](page:setup-linux), [macOS](page:setup-macos) e [Windows](page:setup-windows).

## Fasi dell’installazione

1. Lo script cerca l’ultima versione su GitHub e scarica il pacchetto per il tuo sistema.
2. Confronta il checksum SHA-256 del pacchetto con il valore pubblicato. Se sono diversi, l’installazione si interrompe.
3. Esegue una volta la nuova versione per verificare che si avvii.
4. Installa l’app per l’utente corrente, aggiunge una voce al menu e rende disponibile il comando `modelshot` nei nuovi terminali. Su macOS, l’app viene copiata in Applicazioni.

Se una fase non riesce, l’installazione esistente non viene modificata. Per [aggiornare](page:setup-update), esegui di nuovo lo stesso comando.

Il codice dei due script è pubblico: [install.sh]({site}/install.sh) e [install.ps1]({site}/install.ps1).

> Il checksum conferma che il download corrisponde al file pubblicato. Non identifica chi lo ha pubblicato. I pacchetti non hanno ancora una firma verificata.

## Requisiti di sistema

Modelshot occupa circa 50 MB su disco. La riga di comando funziona anche su server senza interfaccia grafica.

| Sistema operativo | Requisiti |
| --- | --- |
| Linux | Processore Intel o AMD a 64 bit (x86-64) e glibc 2.35 o successiva. L’app desktop richiede anche X11 o Wayland con OpenGL |
| macOS | Processore Apple Silicon o Intel |
| Windows | Windows a 64 bit su processore Intel o AMD. L’app desktop richiede anche Direct3D 12 |

### Configurazioni testate

I pacchetti sono compilati e testati su Ubuntu 22.04, macOS 26 (Apple Silicon), macOS 15 (Intel) e Windows Server 2025.

### Dipendenze facoltative

- **Docker**, per [eseguire codice Rust generato da un modello](#code-execution).
- **Una chiave API o un server di modelli locale**, per testare un modello reale. Vedi [Provider](#provider).

L’esempio offline non richiede nessuno dei due.

## Altri metodi di installazione

- **Installazione manuale.** Scarica un pacchetto dalla [pagina delle versioni]({repo}/releases), verificane il checksum ed estrailo. La pagina di ogni sistema elenca i passaggi.
- **Compilazione dal codice sorgente.** Per altri processori e sistemi meno recenti. Vedi [Compila dal codice sorgente](page:setup-from-source).
- **Installazione offline.** Scarica il pacchetto su un altro computer e copialo. Dopo l’installazione, solo i provider cloud e il marketplace richiedono una connessione di rete.
