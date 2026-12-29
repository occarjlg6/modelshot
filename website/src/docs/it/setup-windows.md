---
title: Installa su Windows
description: Installa Modelshot su Windows da PowerShell o dal pacchetto, senza diritti di amministratore.
---

Il pacchetto supporta Windows a 64 bit. L’app desktop richiede Direct3D 12. Visual C++, WSL e Rust non sono necessari.

## Script di installazione

Esegui in **PowerShell**:

```powershell
irm {site}/install.ps1 | iex
```

Poi apri **Modelshot** dal menu Start. Il comando `modelshot` è disponibile nel terminale corrente e in quelli nuovi.

Lo script apporta queste modifiche, tutte per l’utente corrente:

| Posizione | Contenuto |
| --- | --- |
| `%LOCALAPPDATA%\Programs\Modelshot` | Programmi, documentazione e licenze |
| Menu Start | Un collegamento |
| `PATH` dell’utente | La cartella dei programmi |
| **Impostazioni → App** | Una voce che mostra la versione e disinstalla Modelshot |

Per installare una versione specifica:

```powershell
$env:MODELSHOT_VERSION = '0.3.0-alpha.1'
irm {site}/install.ps1 | iex
```

> I programmi non hanno ancora una firma verificata. Windows controlla i file scaricati da un browser, ma non quelli scaricati da PowerShell. Un’app installata con lo script si apre quindi senza avvisi, mentre Windows può mostrarne uno per un pacchetto scaricato dal browser. Esegui lo script solo dall’indirizzo indicato in questa pagina.

## Installazione manuale

1. Dalla [pagina delle versioni]({repo}/releases), scarica il file che termina con `x86_64-pc-windows-msvc.zip` e il relativo file `.sha256`.
2. Confronta i due valori in PowerShell, nella cartella del download. Devono essere uguali, senza distinzione tra maiuscole e minuscole:

   ```powershell
   (Get-FileHash modelshot-*-windows-msvc.zip).Hash
   Get-Content modelshot-*-windows-msvc.zip.sha256
   ```

3. Fai clic con il pulsante destro sul file ZIP, seleziona **Estrai tutto** e apri `modelshot-desktop.exe` nella nuova cartella. `modelshot.exe` è il programma a riga di comando.
4. La prima volta Windows può segnalare di aver protetto il PC, perché non conosce l’autore. Se i due valori erano uguali, seleziona **Ulteriori informazioni** e poi **Esegui comunque**.

Estrai il file ZIP prima di eseguire i programmi.

> [Controllo intelligente delle app](https://support.microsoft.com/windows/security/threat-malware-protection/smart-app-control-frequently-asked-questions) di Windows 11 blocca tutte le app senza una firma verificata e non ammette eccezioni per una singola app. Se è attivo, Modelshot non si avvia, in qualunque modo sia installato.

## Windows su Arm

Non esiste un pacchetto per Arm. Lo script installa il pacchetto per Intel, che Windows 11 esegue tramite emulazione. Questa configurazione non è stata testata.

## Passaggi successivi

- [Guida rapida](#quickstart)
- [Aggiorna](page:setup-update) o [disinstalla](page:setup-uninstall)
- [Problemi di installazione](page:setup-problems)
