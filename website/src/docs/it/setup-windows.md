---
title: Modelshot su Windows
description: Installa Modelshot su Windows da PowerShell o dal pacchetto, senza diritti di amministratore.
---

Il pacchetto è per Windows a 64 bit con Direct3D 12. Include tutto ciò che gli serve, quindi non devi installare Visual C++, WSL o Rust.

## Installa con un solo comando

Apri **PowerShell** dal menu Start e incolla questo comando:

```powershell
irm {site}/install.ps1 | iex
```

Poi apri **Modelshot** dal menu Start. Il comando `modelshot` funziona subito nello stesso terminale e in quelli nuovi.

Ecco che cosa scrive, tutto nel tuo profilo utente:

| Posizione | Che cos’è |
| --- | --- |
| `%LOCALAPPDATA%\Programs\Modelshot` | I programmi, le guide e le licenze |
| Il menu Start | Un collegamento |
| Il `PATH` del tuo utente | La cartella dei programmi |
| **Impostazioni → App** | Una voce, per vedere la versione e per rimuovere Modelshot |

Per installare una versione precisa invece dell’ultima:

```powershell
$env:MODELSHOT_VERSION = '0.3.0'
irm {site}/install.ps1 | iex
```

> I programmi non hanno ancora una firma verificata di chi li pubblica. Windows verifica i file scaricati con un browser, e PowerShell non contrassegna i suoi download per quella verifica. Per questo l’applicazione si apre senza domande quando la installi con il comando qui sopra, mentre Windows può mostrare un avviso quando scarichi il pacchetto con un browser. Usa solo l’indirizzo in questa pagina.

## Installa manualmente

1. Scarica dalla [pagina delle versioni]({repo}/releases) il file che termina con `x86_64-pc-windows-msvc.zip` e il file `.sha256` che lo accompagna.
2. Confronta i due valori in PowerShell, nella cartella del download. Devono essere uguali. La differenza tra maiuscole e minuscole non conta:

   ```powershell
   (Get-FileHash modelshot-*-windows-msvc.zip).Hash
   Get-Content modelshot-*-windows-msvc.zip.sha256
   ```

3. Fai clic con il pulsante destro sul file ZIP, scegli **Estrai tutto** e apri `modelshot-desktop.exe` nella nuova cartella. `modelshot.exe` è il comando, da usare in un terminale.

Non avviare i programmi dall’interno del file ZIP senza estrarlo.

## Windows su Arm

Non esiste un pacchetto per i processori Arm. Su questi processori Windows 11 può eseguire i programmi per processori Intel, e il programma di installazione usa il pacchetto per Intel. Nessuno ha ancora provato Modelshot su questi computer.

## Passi successivi

- [Primi cinque minuti](#your-first-five-minutes)
- [Aggiorna](page:setup-update) o [rimuovi](page:setup-uninstall) Modelshot
- [Problemi di installazione](page:setup-problems)
