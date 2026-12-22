---
title: Disinstalla Modelshot
description: Disinstalla Modelshot e, se vuoi, elimina i suoi dati.
---

La disinstallazione di Modelshot non elimina snapshot, benchmark o impostazioni.

## Disinstalla i programmi

Su Linux e macOS:

```sh
curl -fsSL {site}/install.sh | sh -s -- --uninstall
```

Il comando rimuove i programmi, la voce del menu e la riga aggiunta al profilo della tua shell.

Su Windows, apri **Impostazioni → App → App installate**, cerca **Modelshot** e seleziona **Disinstalla**.

Dopo un’installazione manuale, elimina la cartella estratta. Per un’installazione con Cargo, vedi [Compila dal codice sorgente](page:setup-from-source#update-or-uninstall).

## Elimina i dati

Questa operazione elimina definitivamente tutti gli snapshot, i benchmark e i report nella cartella dei dati. [Esegui prima un backup](#back-up-or-move-your-data) se potrebbero servirti.

1. Individua la cartella dei dati: `~/.local/share/modelshot` su Linux, `~/Library/Application Support/io.github.occarjlg6.Modelshot` su macOS o `%LOCALAPPDATA%\Modelshot\data` su Windows. Se `MODELSHOT_HOME` è impostata, i dati sono in quella cartella.
2. Copia i file che vuoi conservare.
3. Elimina la cartella.

Una [chiave API](#api-key) memorizzata si trova nell’archivio delle password del sistema e non in questa cartella. Rimuovila nell’app prima di disinstallare oppure, in seguito, elimina la voce **Modelshot** in **Gestione credenziali** su Windows o in **Password e chiavi** su Linux. Su macOS, Modelshot non salva chiavi API.
