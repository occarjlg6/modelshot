---
title: Problemi di installazione
description: Messaggi del programma di installazione, errori di compilazione e del PATH, avvisi del sistema e problemi dell’interfaccia grafica, con le soluzioni.
---

Il programma di installazione non modifica nulla finché tutti i controlli non sono superati, quindi puoi eseguirlo di nuovo senza rischi.

## Messaggi del programma di installazione

### There is no public release yet

Non ci sono ancora pacchetti pubblicati. [Compila dal codice sorgente](page:setup-from-source).

### GitHub did not answer

Il programma di installazione scarica i pacchetti da `github.com`. Controlla la connessione e che un proxy o un firewall non la blocchi. Su Linux e macOS, usa il proxy impostato in `https_proxy`. PowerShell usa le impostazioni del proxy di Windows.

### The package differs from its SHA-256

Il file scaricato non corrisponde al checksum pubblicato e non è stato aperto. Esegui di nuovo il programma di installazione. Se il messaggio ricompare, non installare il pacchetto. Controlla se un proxy modifica i download e [segnala il problema]({repo}/issues/new?template=bug_report.yml).

### There is no package for this processor

Comprende i messaggi “There is no Linux package for the processor … yet”, “There is no package for a Mac with the processor …” e “Modelshot needs a 64-bit Windows”. Sono disponibili pacchetti per x86-64 su Linux e Windows, e per Apple Silicon e Intel su macOS. Per altri processori, [compila dal codice sorgente](page:setup-from-source).

### The package needs glibc

Se il messaggio indica **2.35 or newer**, la versione installata di glibc è troppo vecchia. Aggiorna la distribuzione o [compila dal codice sorgente](page:setup-from-source). Se indica che il tuo sistema **does not use** glibc, come Alpine Linux, compila dal codice sorgente.

### Install the program unzip first

Il messaggio indica il programma mancante. L’installazione richiede `curl` o `wget`, uno tra `sha256sum`, `shasum` e `openssl`, e `unzip` o `python3`. Su Debian e Ubuntu, esegui `sudo apt-get install curl coreutils unzip`, poi di nuovo il programma di installazione.

### … is not a version

Indica la versione come appare nella [pagina delle versioni]({repo}/releases), per esempio `0.3.0-alpha.1`.

### … could not be downloaded from the release

Se hai richiesto una versione specifica, verifica che esista nella [pagina delle versioni]({repo}/releases). I pacchetti di una nuova versione possono richiedere qualche minuto per comparire.

### The package does not have the expected files

Il pacchetto è incompleto e nulla è stato modificato. [Segnala il problema]({repo}/issues/new?template=bug_report.yml) indicando la versione.

### The program does not start on this system

Il programma di installazione esegue una volta la nuova versione prima di modificare qualcosa. Le righe sopra il messaggio contengono l’errore, di solito una libreria di sistema mancante o obsoleta. Controlla i [requisiti di sistema](page:setup-overview#system-requirements). Se il tuo sistema li soddisfa, [segnala il problema]({repo}/issues/new?template=bug_report.yml).

### The folder … could not be written

Il tuo utente non ha i permessi di scrittura per la cartella, oppure il disco è pieno. L’installazione precedente non è stata modificata. Correggi i permessi o libera spazio, poi esegui di nuovo il programma di installazione.

### modelshot exists and does not belong to this installer

In `~/.local/bin` c’è un file `modelshot` di altra origine, che il programma di installazione non sovrascrive. Sposta il file ed esegui di nuovo il programma di installazione.

### The installed copy is in use

Windows non può sostituire un programma in esecuzione. Chiudi Modelshot e i terminali che stanno eseguendo `modelshot`, poi esegui di nuovo il programma di installazione.

## Errori di compilazione su Windows

### `error calling dlltool 'dlltool.exe': program not found`

Rust sta usando la toolchain GNU, che richiede `dlltool.exe` di MinGW-w64. Passa alla [toolchain MSVC](page:setup-from-source#windows-toolchain) e compila di nuovo:

```powershell
rustup default stable-msvc
```

Se `rustc -vV` mostra ancora un `host` che termina con `windows-gnu`, un’altra copia di Rust viene prima nel `PATH`. Elenca tutte le copie con `where.exe rustc`, poi disinstalla l’altra o rimuovila dal `PATH`. Se `rustup` non viene trovato, installa Rust con [rustup](https://rustup.rs/).

### `` linker `link.exe` not found ``

Mancano gli strumenti C++ di Visual Studio. Installa [Visual Studio Build Tools](https://visualstudio.microsoft.com/visual-cpp-build-tools/) con il carico di lavoro **Sviluppo di applicazioni desktop con C++**, che include il linker e l’SDK di Windows, poi compila di nuovo.

## Errori di aggiornamento o disinstallazione su Windows

### `Access is denied. (os error 5)`

Windows non consente di sostituire o eliminare un programma in esecuzione. Con Modelshot aperto, `cargo install` si interrompe con `failed to move` e `cargo uninstall` con `failed to remove file`. Chiudi Modelshot e i terminali che stanno eseguendo `modelshot`, poi esegui di nuovo il comando.

Se `modelshot` è stato disinstallato ma `modelshot-desktop` no, disinstalla solo l’app desktop:

```powershell
cargo uninstall modelshot-desktop
```

Se l’errore persiste, termina `modelshot-desktop.exe` e `modelshot.exe` nella scheda **Dettagli** di Gestione attività. Il testo che precede `(os error 5)` dipende dalla lingua di Windows.

## Comando non trovato

Se il terminale mostra `modelshot: command not found`, `command not found: modelshot` o che il termine non è riconosciuto:

1. Apri un nuovo terminale. Quelli già aperti mantengono il vecchio `PATH`.
2. Su Linux e macOS, esegui `echo $PATH`. Se `.local/bin` non compare, aggiungi questa riga al profilo della tua shell, per esempio `~/.zprofile` su macOS o `~/.bashrc` su Linux:

   ```sh
   export PATH="$HOME/.local/bin:$PATH"
   ```

3. Su Linux, se la voce del menu non avvia l’app, termina la sessione e accedi di nuovo.

Se il terminale esegue una versione inattesa, sono installate due copie. Per elencarle:

```sh
type -a modelshot
```

In PowerShell, usa `Get-Command modelshot -All`.

## Avvisi di sicurezza

I pacchetti non hanno ancora una firma verificata, quindi il sistema può bloccare un pacchetto scaricato dal browser. Lo [script di installazione](page:setup-overview) non attiva questo controllo, perché solo i browser contrassegnano i file scaricati. Verifica invece il checksum SHA-256.

Su Mac, il messaggio secondo cui Apple non ha potuto verificare che “Modelshot” sia priva di malware significa che Apple non ha controllato l’app, non che abbia trovato qualcosa. Dopo aver verificato il checksum, puoi [consentire l’app](page:setup-macos#manual-installation) nelle impostazioni di sistema. Su Windows, consulta il [primo avvio](page:setup-windows#manual-installation).

Non disattivare le protezioni del sistema. Se un avviso indica che l’app è danneggiata o che danneggerà il computer, elimina il pacchetto.

## L’app desktop non si apre

Avviala da un terminale per vedere l’errore:

```sh
modelshot-desktop
```

```powershell
modelshot-desktop 2>&1 | ForEach-Object { "$_" }
```

- **Linux:** installa le [librerie per l’interfaccia grafica](page:setup-linux#desktop-app-dependencies). Gli errori che citano **glutin** o **winit** riguardano il driver grafico.
- **Windows:** l’app desktop richiede Direct3D 12. Aggiorna il driver grafico.
- **Senza interfaccia grafica:** usa la [riga di comando](#command-line-basics).

I singoli messaggi sono spiegati in [L’app non si avvia](#the-app-does-not-start).

## Segnala un problema

[Apri una issue]({repo}/issues/new?template=bug_report.yml) con il sistema operativo, la versione di Modelshot e il messaggio esatto. Le issue sono pubbliche: non includere chiavi API, test salvati o percorsi personali. Per le vulnerabilità, usa la [pagina sulla sicurezza]({repo}/security).
