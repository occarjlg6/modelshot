---
title: Problemi di installazione
description: Che cosa significa ogni messaggio del programma di installazione e che cosa fare quando Modelshot non si apre.
---

Cerca il messaggio che vedi. Il programma di installazione non modifica nulla finché non sono riuscite tutte le verifiche, quindi puoi sempre eseguirlo di nuovo.

## Messaggi del programma di installazione

### There is no public release yet

Non c’è ancora una versione pubblica: i pacchetti non sono stati pubblicati. Nel frattempo puoi [compilare Modelshot dal codice sorgente](page:setup-from-source).

### GitHub did not answer

GitHub non ha risposto. Il programma di installazione legge i pacchetti da `github.com`. Verifica la connessione. In una rete aziendale, un proxy o un filtro può bloccare quell’indirizzo. Il programma di installazione per Linux e macOS usa il proxy nella variabile `https_proxy`. PowerShell usa il proxy di Windows.

### The package differs from its SHA-256

Il pacchetto non corrisponde al suo SHA-256. Il file è cambiato durante il trasferimento, quindi il programma di installazione non lo ha aperto. Esegui di nuovo il comando. Se il messaggio ricompare, non installare il pacchetto. Verifica se la tua rete sostituisce i download e [segnalacelo]({repo}/issues/new?template=bug_report.yml).

### There is no package for this processor

Questa voce riguarda i messaggi “There is no Linux package for the processor … yet”, “There is no package for a Mac with the processor …” e “Modelshot needs a 64-bit Windows”. I primi due dicono che non esiste un pacchetto per il tuo processore, il terzo che serve Windows a 64 bit. Esistono pacchetti per x86-64 su Linux e Windows, e per processori Apple e Intel su macOS. Con altri processori, [compila Modelshot dal codice sorgente](page:setup-from-source).

### The package needs glibc

Il pacchetto richiede glibc. Questo messaggio ha due forme. Se dice **2.35 or newer**, il tuo Linux è meno recente di quello su cui è stato compilato il pacchetto. Aggiorna il sistema o [compila dal codice sorgente](page:setup-from-source). Se dice che il sistema **does not use** glibc, come su Alpine, devi compilare Modelshot.

### Install the program unzip first

Sul tuo sistema manca un altro programma, che va installato prima. Il messaggio dice quale. Servono `curl` o `wget` per scaricare, `sha256sum`, `shasum` o `openssl` per confrontare e `unzip` o `python3` per aprire il pacchetto. Su Debian e Ubuntu, esegui `sudo apt-get install curl coreutils unzip`. Poi esegui di nuovo il programma di installazione.

### … is not a version

Non è una versione. Scrivila come appare nella [pagina delle versioni]({repo}/releases), per esempio `0.3.0`.

### … could not be downloaded from the release

Non è stato possibile scaricare un file di questa versione. Se hai chiesto una versione precisa, verifica il suo numero nella [pagina delle versioni]({repo}/releases). Dopo l’uscita di una nuova versione possono anche volerci alcuni minuti prima che ci sia il pacchetto per il tuo sistema.

### The package does not have the expected files

Il pacchetto non contiene i file previsti, quindi il programma di installazione non ha modificato nulla. [Dicci]({repo}/issues/new?template=bug_report.yml) di quale versione si tratta.

### The program does not start on this system

Il programma non si avvia su questo sistema. Il programma di installazione avvia una volta il nuovo programma prima di modificare qualsiasi cosa. In questo caso l’avvio non è riuscito, e le righe sopra il messaggio dicono perché. Di solito una libreria di sistema manca o è troppo vecchia. Confronta il tuo sistema con i [requisiti di Modelshot](page:setup-overview#what-your-computer-needs) e [segnalacelo]({repo}/issues/new?template=bug_report.yml) se dovrebbe funzionare.

### The folder … could not be written

Non è stato possibile scrivere in una cartella. Il tuo utente non può scrivere nella cartella indicata nel messaggio, oppure il disco è pieno. La copia installata in precedenza è ancora al suo posto. Recupera l’accesso alla cartella o libera un po’ di spazio, poi esegui di nuovo il programma di installazione.

### modelshot exists and does not belong to this installer

Esiste già un `modelshot` che non appartiene a questo programma di installazione. Qualcos’altro lo ha messo in `~/.local/bin`. Il programma di installazione non sostituisce ciò che non ha scritto. Sposta quel file altrove ed esegui di nuovo il programma di installazione.

### The installed copy is in use

La copia installata è in uso. Windows non può sostituire un programma in esecuzione. Chiudi Modelshot e tutti i terminali che eseguono `modelshot`, poi esegui di nuovo il programma di installazione.

## Comando non trovato

Se il terminale dice `modelshot: command not found`, `command not found: modelshot` o `modelshot: comando non trovato`, oppure che il termine non è riconosciuto:

1. Apri un nuovo terminale. Un terminale già aperto conserva il vecchio `PATH`.
2. Su Linux e macOS, guarda il tuo `PATH` con `echo $PATH`. Se non contiene `.local/bin`, aggiungi questa riga al profilo della shell, per esempio `~/.zprofile` o `~/.profile`:

   ```sh
   export PATH="$HOME/.local/bin:$PATH"
   ```

3. Su Linux, termina la sessione e accedi di nuovo se la voce del menu non avvia l’applicazione.

Se risponde la versione sbagliata, hai due copie. Questo comando mostra dove sono:

```sh
type -a modelshot
```

In PowerShell, usa `Get-Command modelshot -All`.

## Il sistema mostra un avviso

I pacchetti non hanno ancora una firma verificata di chi li pubblica, quindi il sistema può bloccare un pacchetto che hai scaricato con un browser. Il [programma di installazione](page:setup-overview) evita questo avviso, perché il contrassegno che avvia quella verifica viene dal browser. Confronta invece il valore SHA-256.

Non disattivare mai la protezione del sistema. Se un avviso dice che l’applicazione è danneggiata o contiene malware, elimina il pacchetto.

## La finestra non si apre

Avvia l’applicazione da un terminale per leggere il motivo:

```sh
modelshot-desktop
```

- **Su Linux**, installa le [librerie per la finestra](page:setup-linux#libraries-for-the-window). Un errore con **glutin** o **winit** fa pensare al driver grafico.
- **Su Windows**, la finestra richiede Direct3D 12. Aggiorna il driver grafico.
- **Senza schermo**, per esempio su un server, usa il [comando](#command-line-basics).

La guida spiega ogni messaggio: [L’applicazione non si avvia](#the-app-does-not-start).

## Se il problema persiste

[Apri una segnalazione]({repo}/issues/new?template=bug_report.yml) con il tuo sistema, la versione di Modelshot e il messaggio esatto. Non includere chiavi API, snapshot né percorsi personali, perché le segnalazioni sono pubbliche. Per un problema di sicurezza, usa invece la [pagina della sicurezza]({repo}/security).
