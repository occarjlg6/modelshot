---
title: Aggiorna Modelshot
description: Aggiorna Modelshot, controlla la versione installata o installane una precedente.
---

Modelshot non cerca né installa aggiornamenti automaticamente.

## Aggiorna

Esegui di nuovo lo script di installazione. Sostituisce i programmi e conserva test, set di domande e impostazioni. Su Windows, chiudi prima Modelshot.

```sh
curl -fsSL {site}/install.sh | sh
```

```powershell
irm {site}/install.ps1 | iex
```

Se il download o la verifica non riesce, la versione installata non viene modificata.

Dopo un’installazione manuale, estrai il nuovo pacchetto in un’altra cartella ed elimina quella vecchia. I dati sono salvati altrove. Vedi [Cartella dei dati](#data-folder).

## Controlla la versione installata

```sh
modelshot --version
```

Nell’app, apri **Menu → Impostazioni** e seleziona **Mostra versione**. Le novità di ogni versione sono nella [pagina delle versioni]({repo}/releases).

## Installa una versione precedente

Indica la versione quando esegui lo script di installazione:

```sh
curl -fsSL {site}/install.sh | sh -s -- --version 0.3.0-alpha.1
```

```powershell
$env:MODELSHOT_VERSION = '0.3.0-alpha.1'
irm {site}/install.ps1 | iex
```

Una versione precedente può rifiutare i file scritti da una più recente. Non li modifica. [Esegui un backup dei dati](#back-up-or-move-your-data) prima di installare una versione precedente.
