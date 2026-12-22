---
title: Aggiorna Modelshot
description: Come aggiornare Modelshot, tornare a una versione precedente e conservare i tuoi snapshot.
---

Modelshot non cerca mai aggiornamenti e non cambia mai da solo. Decidi tu quando aggiornarlo.

## Aggiorna

Esegui il comando che hai usato per installare Modelshot. Sostituisce il programma e conserva i tuoi snapshot, i benchmark e le impostazioni.

Su Linux e macOS:

```sh
curl -fsSL {site}/install.sh | sh
```

Su Windows, dopo aver chiuso Modelshot:

```powershell
irm {site}/install.ps1 | iex
```

Se il download o la verifica non riesce, la copia che hai resta al suo posto.

Se hai installato il pacchetto manualmente, estrai quello nuovo in una nuova cartella ed elimina la vecchia cartella. I tuoi dati sono altrove, quindi non si perde nulla. Vedi [Cartella dei dati](#data-folder).

## Vedi quale versione hai

```sh
modelshot --version
```

Nell’applicazione, apri **Strumenti** e scegli **Informazioni su Modelshot**. Le modifiche di ogni versione sono nella [pagina delle versioni]({repo}/releases).

## Torna a una versione precedente

Su Linux e macOS:

```sh
curl -fsSL {site}/install.sh | sh -s -- --version 0.3.0
```

Su Windows:

```powershell
$env:MODELSHOT_VERSION = '0.3.0'
irm {site}/install.ps1 | iex
```

Una versione precedente può rifiutare i file scritti da una più recente. Non li modifica mai, quindi si aprono di nuovo dopo l’aggiornamento. Per sicurezza, [fai un backup](#back-up-or-move-your-data) prima di tornare indietro.
