---
title: Rimuovi Modelshot
description: Rimuovi il programma ed elimina i tuoi snapshot solo se vuoi farlo.
---

La rimozione del programma non elimina mai i tuoi snapshot, i tuoi benchmark o le tue impostazioni. Eliminarli è un passaggio separato.

## Rimuovi il programma

Su Linux e macOS:

```sh
curl -fsSL {site}/install.sh | sh -s -- --uninstall
```

Questo comando rimuove i programmi, la voce del menu e la riga che il programma di installazione aveva aggiunto al profilo della shell.

Su Windows, apri **Impostazioni → App → App installate**, cerca **Modelshot** e scegli **Disinstalla**.

Se hai estratto il pacchetto manualmente, elimina la sua cartella. Se hai compilato Modelshot con Cargo, vedi [Compila dal codice sorgente](page:setup-from-source#update-and-remove).

## Elimina i tuoi dati

Questa operazione elimina tutti gli snapshot, i benchmark e i report nella cartella dei dati, e non c’è modo di recuperarli. Nel dubbio, prima [fai un backup](#back-up-or-move-your-data).

1. Trova la cartella. È `~/.local/share/modelshot` su Linux, `~/Library/Application Support/io.github.occarjlg6.Modelshot` su macOS e `%LOCALAPPDATA%\Modelshot\data` su Windows. Se hai impostato `MODELSHOT_HOME`, è la cartella che hai scelto.
2. Guarda se contiene qualcosa che vuoi conservare.
3. Eliminala come elimini qualsiasi altra cartella.

Se hai selezionato la casella per ricordare una [chiave API](#api-key), la chiave si trova nell’archivio delle password del sistema e non in questa cartella. Rimuovila nell’applicazione prima di disinstallare. Puoi anche eliminarla più tardi. Cerca **Modelshot** in **Gestione credenziali** su Windows o in **Password e chiavi** su Linux. Su macOS Modelshot non salva mai la chiave.
