# Guida di Modelshot

Riferimento per tutte le schermate, le opzioni e i comandi di Modelshot. Per aprire la sezione di un controllo dall’app, seleziona il “?” accanto oppure tieni premuto Ctrl e fai clic sul controllo.

## Per iniziare

### Panoramica

Modelshot esegue un benchmark su un modello di IA e salva domande, risposte e punteggi in uno snapshot. Esegui di nuovo il benchmark più avanti per confrontare i due snapshot risposta per risposta.

Un modello può rispondere in modo diverso alla stessa domanda in due esecuzioni, e un provider può cambiare senza preavviso un modello che ospita. Gli snapshot registrano i dati necessari per confrontare le esecuzioni.

1. **Crea uno snapshot.** Seleziona un modello e un benchmark. Modelshot invia le domande, valuta le risposte e salva tutto in un solo file. Vedi [Nuovo snapshot](#new-snapshot).
2. **Ripeti il test.** Modelshot ripete le domande dello snapshot. Con la maggior parte dei benchmark aggiunge anche domande nuove dello stesso tipo. Vedi [Ripeti il test](#recheck).
3. **Confronta.** Ogni risposta cambiata compare accanto a quella precedente, con il motivo del suo punteggio. Vedi [Pagina dei risultati](#results-page).

Ogni snapshot ha al massimo due punteggi. **Ripetute** riguarda le domande ripetute parola per parola, quindi ogni risposta si può abbinare a una precedente. **Nuove** riguarda domande nuove dello stesso tipo. I benchmark con domande fisse hanno solo il punteggio delle domande ripetute.

Limiti dei risultati:

- Un punteggio più basso non dimostra che il modello sia cambiato. Sul punteggio possono influire anche la variazione casuale, le impostazioni, le risposte mancanti e i cambiamenti nel servizio del provider. Vedi [Come interpretare le differenze di punteggio](#interpreting-score-changes).
- Un punteggio vale per le domande di quel benchmark. Non è un giudizio generale sul modello.

Puoi usare i benchmark integrati, [crearne uno tuo](#new-benchmark) o scaricarne uno dal [Marketplace](#marketplace-page).

I file sono salvati su questo computer. Le domande vengono inviate solo al provider cloud che autorizzi per un’esecuzione, oppure a un server locale, che può inoltrarle. Vedi [Dati inviati ai provider](#data-sent-to-providers) e [Informazioni private](#private-information).

Questa guida descrive l’app desktop. Le righe che cominciano con “Nel terminale” indicano il comando equivalente. Vedi [Uso della riga di comando](#command-line-basics).

### Guida rapida

Crea due snapshot simulati e confrontali. Non servono account, chiavi API né connessione di rete, e non viene addebitato nulla.

Finché non ci sono snapshot salvati, la pagina **Snapshot** mostra queste opzioni:

| Opzione | Risultato |
| --- | --- |
| **Fai il tour** | Mostra le schermate principali su un esempio simulato. Quando completi il tour, il testo diventa **Rifai il tour**. Vedi [Tour guidato](#guided-tour). |
| **Nuovo snapshot** | Apre il modulo per uno snapshot. |
| **Apri un file di snapshot…** | Apre un file esistente. Vedi [Apri file di snapshot](#open-a-snapshot-file). |
| **Scrivi le tue domande** | Crea un benchmark. Vedi [Nuovo benchmark](#new-benchmark). |

Per creare e confrontare due snapshot:

1. Seleziona **Nuovo snapshot**. In una nuova installazione sono selezionati **Simulazione**, **Tutte corrette** e **Rapido**.
2. Seleziona **Crea snapshot**. Il risultato mostra **Tutte e 12 le risposte hanno ottenuto il punteggio pieno**.
3. Seleziona **Ripeti il test**, apri **Cambia modello**, seleziona **Alcune errate** e poi **Crea snapshot**. Modelshot ripete le domande, salva un secondo snapshot e apre il confronto.
4. Controlla il risultato: **2 domande ripetute su 6 hanno un punteggio più basso**. Il punteggio **Ripetute** è sceso dal 100,0% al 66,7% sulle stesse domande. Il punteggio **Nuove** mostra gli stessi valori su domande diverse. **6/6 valutate in ogni esecuzione** significa che non mancano risposte.
5. Controlla **Test esatto**. Il risultato è **Non conclusivo**, perché due risposte perse sono troppo poche per escludere la variazione casuale.
6. Seleziona **Vedi 2 risposte cambiate**. Per ogni risposta vedi la domanda, la risposta attesa, le risposte **Prima** e **Dopo** e **Motivo del punteggio**. Premi Freccia giù per passare alla risposta successiva.
7. Seleziona **Analisi** per vedere i punteggi di ogni gruppo di domande.

Questi numeri sono simulati e non misurano un modello reale.

**Esegui esempio offline**, in **Strumenti**, apre un confronto simile senza che tu debba creare snapshot. Ogni volta salva due piccoli file nella cartella `examples` della [cartella dei dati](#data-folder). Non compaiono in **Snapshot**.

Per testare un modello reale, seleziona un [provider](#provider). Prima che venga inviato qualcosa, una pagina di verifica mostra il numero massimo di richieste. Le esecuzioni nel cloud richiedono anche la tua autorizzazione, perché possono comportare addebiti. Vedi [Verifica delle richieste](#review-requests).

Nel terminale, `modelshot demo` crea l’esempio e stampa il confronto.

### Tour guidato

Presentazione in otto passi delle parti principali dell’app, su un esempio simulato. Non invia richieste e non viene addebitato nulla.

Il tour si avvia:

- Con **Fai il tour** nella pagina di benvenuto, in **Strumenti** o nelle [Impostazioni](#settings-page).
- Con la voce omonima nell’elenco dei [primi passi](#first-steps).
- Con la voce omonima nella [ricerca](#search).

Ogni passo mette in evidenza una parte della finestra e oscura il resto. Il riquadro accanto la spiega e contiene questi controlli:

| Controllo | Tasto | Funzione |
| --- | --- | --- |
| **Avanti** | Freccia destra o Invio | Va al passo successivo. |
| **Indietro** | Freccia sinistra | Torna al passo precedente. Il primo passo non ha questo pulsante. |
| **Fine** | Freccia destra o Invio | Conclude il tour all’ultimo passo. |
| La X, **Termina il tour** | Esc | Termina il tour in anticipo. |

**1 di 8** indica il passo corrente. Durante il tour i clic fuori dal riquadro non hanno effetto. Il punto interrogativo sul riquadro, o F1, apre questa guida.

I passi da 1 a 4 spiegano un confronto: il risultato, i due punteggi, il test esatto e la mappa delle risposte. Il passo 5 apre una risposta. Il passo 6 mostra **Ripeti il test**. I passi 7 e 8 mostrano il modulo per un nuovo snapshot e le informazioni che compaiono prima dell’invio.

Dopo **Fine** resta aperto il modulo per un nuovo snapshot, con i dati che avevi inserito. L’esempio si chiude e ricompaiono lo snapshot e lo [snapshot di riferimento](#baseline) precedenti. Se termini il tour in anticipo, torni alla pagina in cui eri. Se non avevi nulla di aperto né di salvato, l’esempio resta aperto.

Il tour non crea snapshot tuoi e non autorizza richieste a un modello. A ogni avvio salva due piccoli file nella cartella `examples` della [cartella dei dati](#data-folder).

Se termini il tour in anticipo e avevi aperto il modulo per ripetere un test, torni allo snapshot e non al modulo. Il tour non si può avviare mentre è in corso un’esecuzione avviata da te. Se trascini un file sulla finestra, il tour termina e il file si apre.

Nel terminale il tour non è disponibile. `modelshot demo` crea lo stesso esempio simulato e indica il comando successivo.

### Primi passi

Elenco di quattro attività introduttive in alto nella pagina Snapshot. Ogni voce viene spuntata quando la completi.

| Passo | Funzione | È completato quando |
| --- | --- | --- |
| **Fai il tour** | Avvia il [tour guidato](#guided-tour). | Sei arrivato all’ultimo passo e hai scelto **Fine**. |
| **Crea uno snapshot** | Nessun’altra azione. L’elenco compare solo dopo il primo snapshot. | Uno snapshot è salvato. |
| **Ripeti il test** | Apre il modulo che ripete lo snapshot più recente. Nessuna domanda viene inviata finché non avvii lì l’esecuzione. | Uno snapshot salvato è un [nuovo test](#recheck), anche se creato da una pianificazione o da un terminale. |
| **Scrivi le tue domande** | Apre la pagina per un [nuovo benchmark](#new-benchmark). | Hai salvato un benchmark scritto o modificato da te nell’app. |

Un testo come **2 di 4 completati** conta i passi spuntati. Un passo completato resta nell’elenco, ma non si può più scegliere. Un benchmark solo importato o scaricato non conta come domande tue.

L’elenco è visibile finché hai da uno a cinque snapshot salvati. Scompare quando tutti e quattro i passi sono completati, oppure con il sesto snapshot.

Per nasconderlo prima, scegli **Nascondi**. Per rivederlo, apri le [Impostazioni](#settings-page) e attiva **Primi passi** in **Per iniziare**. Anche [Ripristina predefinite](#restore-defaults) lo fa ricomparire. Nascondere l’elenco non cambia nient’altro.

Nel terminale, i comandi per gli stessi passi sono `modelshot snapshot`, `modelshot recheck latest` e `modelshot benchmark new --out quiz.json`.

### Panoramica dell’interfaccia

La barra laterale apre le pagine dell’app. L’area principale mostra la pagina corrente, con titolo e azioni in alto.

La barra laterale contiene, dall’alto verso il basso:

| Voce | Che cosa apre |
| --- | --- |
| **Nuovo snapshot** | Il modulo per un [nuovo snapshot](#new-snapshot). |
| **Cerca…** | Un’unica ricerca per pagine, opzioni, snapshot e risposte. Vedi [Ricerca](#search). |
| **Snapshot** | I risultati salvati. Vedi [Pagina Snapshot](#snapshots-page). |
| **Benchmark** | Gli elenchi di domande. Vedi [Pagina Benchmark](#benchmarks-page). |
| **Pianificazione** | Test ripetuti a intervalli regolari. **Attiva** accanto alla voce indica che è impostata una [pianificazione](#active-schedule). Un conteggio come **3/12** indica le risposte dell’esecuzione in corso. |
| **Marketplace** | I benchmark condivisi da altre persone. Vedi [Pagina Marketplace](#marketplace-page). |
| **Recenti** | Gli snapshot più recenti, al massimo sette, meno in una finestra bassa. |
| **Guida** | Questa guida. Scegli di nuovo la voce per chiuderla. Vedi [Aiuto contestuale](#contextual-help). |
| **Impostazioni** | Dimensione del testo, colori e altro. Vedi [Pagina Impostazioni](#settings-page). |
| **Strumenti** | Un piccolo menu per i file, il tour e altre azioni. Vedi [Menu Strumenti](#tools-menu). |

Le frecce accanto al nome Modelshot portano [indietro e avanti](#back-and-forward) tra le schermate.

In **Recenti**, scegli uno snapshot per aprirlo. Quello aperto compare per primo se è meno recente o se il suo file è in un’altra cartella. Un segnalibro contrassegna lo [snapshot di riferimento](#baseline). A destra è indicata l’età, per esempio **ora**, **5 min** per i minuti, **3 h** per le ore, **2 g** per i giorni o **1 a** per gli anni. Passa il puntatore su una riga per vedere il benchmark, il provider e l’ora esatta in UTC.

In una finestra stretta la barra laterale si riduce a una striscia di icone. Succede quando la finestra, senza contare questa guida accanto alla pagina, è più stretta di 940 punti. Un punto è un’unità che cresce con la dimensione del testo, quindi un testo più grande richiede una finestra più larga. Passa il puntatore su un’icona per leggerne il nome e la scorciatoia. Un puntino indica una pianificazione attiva, e tra gli snapshot recenti compare solo quello aperto. Quando mostra i nomi, puoi anche ridurla tu, con il pulsante accanto al nome Modelshot o con Ctrl e B. Vedi [Barra laterale](#sidebar).

Per ingrandire o ridurre tutto, tieni premuto Ctrl e premi `+` o `-`. Vedi [Dimensione testo](#text-size). Su un Mac, premi Comando dove questa guida indica Ctrl. Per altri tasti, vedi [Scorciatoie da tastiera](#keyboard-shortcuts).

I messaggi hanno una posizione fissa:

- Problemi e avvisi compaiono sopra la pagina. Le conferme compaiono nell’angolo in basso a destra. Tutti restano visibili finché non scegli la X, **Chiudi**, o non fai qualcos’altro. Dopo il salvataggio di un file, **Mostra nella cartella**, nella conferma, apre la cartella che lo contiene.
- Se all’avvio non è possibile leggere le scelte salvate, un avviso propone **Conserva il vecchio file e ripristina le predefinite**. Vedi [Preferenze danneggiate](#damaged-preferences).

Un’esecuzione avviata da te prende il posto della pagina. Finché non termina, nella barra laterale funzionano solo **Guida** e il pulsante che la riduce, e anche la maggior parte delle scorciatoie è sospesa. Vedi [Avanzamento dell’esecuzione](#run-progress). Un’esecuzione pianificata procede in background e lascia la pagina com’è.

Nel terminale, scrivi `modelshot --help` per l’elenco dei comandi. Leggono e scrivono gli stessi file dell’app.

### Indietro e avanti

Torna alla schermata precedente o va avanti alla successiva. I risultati si aprono nella stessa scheda, con lo stesso filtro e la stessa risposta, e un modulo conserva ciò che hai scritto.

| Mezzo | Indietro | Avanti |
| --- | --- | --- |
| Frecce accanto al nome Modelshot | Freccia sinistra | Freccia destra |
| Tasti | Alt e Freccia sinistra | Alt e Freccia destra |
| Mouse con pulsanti laterali | Pulsante laterale posteriore | Pulsante laterale anteriore |

Su un Mac, premi Comando invece di Alt. Mentre scrivi in un campo, questi tasti spostano il cursore. I pulsanti del mouse e le frecce funzionano comunque, così come i tasti Indietro e Avanti presenti su alcune tastiere.

- Un’altra pagina, un altro snapshot, un altro benchmark, un’altra scheda o un’altra sezione della guida è un passo. Un filtro, una risposta o una ricerca non lo è.
- Tornare indietro non avvia né ripete mai un’esecuzione e non ripristina mai un’autorizzazione. Un modulo che ricompare richiede di nuovo le autorizzazioni, e il controllo prima di un’esecuzione non è un passo.
- Una bozza di benchmark modificata resta aperta finché non la salvi o la elimini.
- Sopra la guida, accanto a una pagina o davanti a essa, i pulsanti laterali portano alla sezione precedente e a quella successiva della guida, anche durante un’esecuzione. Accanto a una pagina, quando in quella direzione non restano sezioni, cambiano pagina, tranne durante un’esecuzione.
- Negli altri casi non succede nulla durante un’esecuzione che hai avviato o mentre è aperta una finestra di dialogo, la ricerca, il tour o il modulo **Valuta la risposta**. Un menu o un piccolo pannello aperto, come quello di **Esporta report**, si chiude.
- Gli ultimi 50 passi restano disponibili finché non chiudi l’app.

Nel terminale non ci sono pagine, né un comando corrispondente.

### Ricerca

Cerca tra pagine, impostazioni, snapshot, modelli, benchmark e risposte. Scrivi qualche lettera e premi Invio per aprire il risultato selezionato.

Scegli **Cerca…** nella barra laterale, oppure premi Ctrl e K, o Ctrl e F. Su un Mac, premi Comando invece di Ctrl. Sopra la pagina si apre un elenco con un campo di ricerca. Con il campo vuoto mostra le pagine, tutti gli snapshot salvati, le azioni più comuni, i temi di colore e la barra laterale. Mentre scrivi mostra solo le voci corrispondenti, a cominciare dai nomi che contengono le tue parole.

| Gruppo | Contenuto |
| --- | --- |
| **Vai a** | Tutte le pagine, un confronto e questa guida. |
| **Impostazioni** | Le opzioni di uno snapshot, di una pianificazione e della pagina delle impostazioni. Con uno snapshot aperto anche **Ripeti il test**, **Condividi**, **Esporta report** e le parti del suo risultato. |
| **Snapshot salvati** | Tutti gli snapshot elencati in **Snapshot**, dal più recente, con benchmark, provider ed età. |
| **Modelli salvati** | I modelli conservati in un elenco. Vedi [Modelli salvati](#saved-models). |
| **Profili di impostazioni** | I gruppi di opzioni salvati. Vedi [Profili di impostazioni](#settings-profiles). |
| **Benchmark** | Quelli integrati e la tua libreria. |
| **Azioni** | Comandi come **Nuovo benchmark**, **Apri snapshot…** e **Ricostruisci indice**. |
| **Aspetto** | **Tema chiaro**, **Tema scuro** e **Tema di sistema**, che cambiano subito i colori, e **Riduci barra laterale** o **Espandi barra laterale**. |
| **Nella guida** | Fino a cinque sezioni di questa guida che contengono il testo cercato. Puoi scrivere anche una domanda intera. Servono almeno tre lettere. |
| **Risposte nello snapshot aperto** | Fino a 50 risposte che contengono le tue parole. Servono almeno due lettere. |

Scrivi una parte di un nome. Se le parole sono più di una, ognuna deve corrispondere al nome o al testo grigio accanto. Le impostazioni e la pagina **Pianificazione** si trovano anche con parole affini: “denaro” trova **Arresta dopo costo comunicato (USD)**. **Nessun risultato.** significa che nessuna riga contiene tutte le tue parole.

Effetto della scelta di una riga:

- Una pagina o uno snapshot si apre. Un’azione viene eseguita come dal suo menu.
- Per un’impostazione si apre la pagina in cui si trova, che scorre fino al controllo e lo evidenzia per un momento. Il valore non cambia.
- Un’impostazione che non si applica indica il motivo in grigio, per esempio **Simulazione (offline) non invia richieste.** Se la scegli, si apre l’opzione da cambiare prima.
- Una risposta si apre con le tue parole evidenziate.

La ricerca tra le risposte legge le domande, le risposte attese e le risposte dello snapshot aperto per ultimo. In un confronto legge anche le risposte dell’esecuzione precedente alle domande poste in entrambe. Non legge le risposte degli altri snapshot salvati.

Freccia su e Freccia giù spostano la selezione, Invio sceglie la riga evidenziata. Esc, o un clic fuori dall’elenco, lo chiude senza altri effetti.

La ricerca lavora solo su questo computer. Non invia mai una domanda a un modello e non autorizza mai un’esecuzione. Non si apre mentre è in corso un’esecuzione avviata da te o mentre è aperta un’altra finestra di dialogo. Per cercare solo in questa guida, usa il suo campo **Cerca nella guida**.

Nel terminale, `modelshot find SNAPSHOT WORDS` cerca tra le risposte di uno snapshot, `modelshot history --search WORDS` tra gli snapshot, `modelshot benchmark list --search WORDS` tra i benchmark e `modelshot manual WORDS` in questa guida.

### Aiuto contestuale

Ogni controllo descritto in questa guida rimanda alla sua sezione. Aprire l’aiuto non attiva il controllo.

Puoi aprire l’aiuto in tre modi:

- Scegli il punto interrogativo accanto a un’opzione o a un titolo per aprire la sezione che lo spiega. Per leggere prima una risposta breve, passa il puntatore sul simbolo.
- Tieni premuto Ctrl, o Comando su un Mac, per un momento. Tutto ciò che ha una sezione viene contornato, e un’etichetta come **Guida: Provider** indica la sezione sotto il puntatore. Sempre con il tasto premuto, fai clic per aprirla. Il controllo non viene attivato, quindi puoi aprire l’aiuto di **Crea snapshot** senza avviare un’esecuzione.
- Premi F1. Si apre la sezione del controllo che ha il focus, oppure quella della pagina. Il tasto Tab sposta il focus al controllo successivo, e un contorno mostra dove si trova.

In una finestra larga, a partire da circa 1.160 punti, la guida si apre accanto alla pagina, che resta utilizzabile. In una finestra più stretta la copre: per chiuderla, fai clic fuori dalla guida. In entrambi i casi il modulo mantiene tutto quello che hai scritto o scelto. Un punto è un’unità che cresce con la dimensione del testo.

Per leggere tutta la guida, scegli **Guida** nella barra laterale. Si apre all’inizio, o alla sezione aperta per ultima, e prende il posto della pagina, con il sommario a sinistra. Durante un’esecuzione avviata da te si apre invece accanto all’esecuzione. Quando la chiudi, la pagina torna come l’avevi lasciata.

| Controllo nella guida | Funzione |
| --- | --- |
| **Cerca nella guida** | Trova le sezioni che contengono tutte le tue parole. Puoi anche scrivere una domanda o incollare un messaggio visualizzato. Invio apre il risultato migliore. |
| **Sommario** | Mostra l’elenco di tutte le sezioni. |
| **Indietro** | Torna alla sezione precedente. Compare dopo che hai seguito un link. |
| **Leggi tutta la guida** | Mostra la guida a pagina intera. |
| **Leggi accanto alla pagina** | La riporta in un pannello accanto alla pagina. |
| **Salva come PDF…** | Salva tutta la guida in un unico file da stampare o condividere. |
| **Chiudi la guida** | La chiude. Esc fa lo stesso, e anche F1 se la guida copre la pagina. |

**Leggi tutta la guida** e **Salva come PDF…** non sono disponibili mentre è in corso un’esecuzione, o mentre la guida è aperta sopra un pannello come **Valuta la risposta**.

La guida fa parte dell’app, quindi funziona senza rete. I link ai siti web non vengono aperti: Modelshot ne copia l’indirizzo, da incollare nel browser.

Per i termini, vedi [Glossario](#glossary). Per gli errori, vedi [Risoluzione dei problemi](#troubleshooting).

Nel terminale, `--help` dopo un comando ne spiega le opzioni, e `modelshot manual WORDS` stampa una sezione di questa guida.

### Chiusura di Modelshot

Modelshot chiede conferma se la chiusura terminerebbe un’esecuzione o una pianificazione, oppure eliminerebbe un benchmark o una valutazione non salvati, o una pubblicazione, una valutazione di un benchmark o una segnalazione non inviate. Negli altri casi si chiude subito.

La finestra di dialogo **Chiudere Modelshot?** elenca tutto ciò che terminerebbe o andrebbe perso.

- **Tieni aperto** torna alla pagina in cui eri, senza cambiare nulla. Esc fa lo stesso.
- **Chiudi** elimina ciò che la finestra di dialogo elenca e chiude la finestra. Ha lo stesso effetto chiudere la finestra una seconda volta, quando la domanda è visibile da almeno due secondi e mezzo. Un doppio clic sulla X o un tasto tenuto premuto non valgono come risposta.

Su un Mac, **Esci** e Comando con Q chiudono Modelshot senza questa domanda, e così la chiusura della sessione. Un benchmark non salvato si riapre al prossimo avvio di Modelshot senza un file, e le risposte ricevute da un’esecuzione si possono [recuperare](#interrupted-damaged-and-duplicate-files). Tutto il resto va perso.

**Una pianificazione attiva.** Una pianificazione funziona solo mentre Modelshot è aperto. La finestra di dialogo indica che cosa terminerebbe, per esempio **La chiusura termina la pianificazione. Restano 7 esecuzioni.** Gli snapshot già creati restano salvati. Per continuare un altro giorno, imposta di nuovo la [pianificazione](#schedule).

**Un’esecuzione in corso.** La finestra di dialogo dice **La chiusura arresta l’esecuzione. Le risposte già arrivate vengono salvate.** Per un’esecuzione pianificata dice **La chiusura termina la pianificazione e l’esecuzione in corso.** Dopo **Chiudi** il titolo diventa **Chiusura di Modelshot**, e la finestra si chiude quando la richiesta in corso è terminata e la sua risposta è salvata. Nel frattempo:

- **Tieni aperto** lascia aperta la finestra, ma l’esecuzione e la pianificazione sono terminate.
- **Chiudi ora** non aspetta quella risposta. Usalo se un server non risponde. Le risposte precedenti si possono recuperare all’avvio successivo. Vedi [File interrotti, danneggiati e duplicati](#interrupted-damaged-and-duplicate-files).

Se le risposte non si possono salvare, la finestra resta aperta e indica il motivo.

**Una valutazione non salvata.** La finestra di dialogo dice **Il tuo giudizio su una risposta non è ancora stato salvato.** Per salvarlo, scegli **Tieni aperto** e completa la [valutazione](#review-an-answer).

**Un benchmark non salvato.** La finestra di dialogo ne indica il nome, per esempio **Il tuo benchmark “Capitali” non è ancora stato salvato.** Vale anche per il testo non ancora aggiunto della pagina [Importa da foglio di calcolo](#import-from-a-spreadsheet). Per salvarlo, scegli **Tieni aperto** e apri **Benchmark**, dove la bozza è ancora aperta.

**Una pubblicazione non inviata.** La finestra di dialogo dice **Hai una pubblicazione non ancora inviata.** Per inviarla, scegli **Tieni aperto** e torna a [Pubblica benchmark](#publish-a-benchmark), dove il modulo è come l’avevi lasciato. Con **Chiudi** perdi quello che avevi scritto lì. Il benchmark resta nella tua libreria.

**Una valutazione o una segnalazione non inviata.** La finestra di dialogo dice **Hai una valutazione non ancora inviata.** o **Hai una segnalazione non ancora inviata.** La pagina di quel benchmark nel marketplace conserva il testo finché la finestra resta aperta. Lo stesso vale per un motivo che un [moderatore](#moderation-page) non ha inviato.

> Se chiudi la finestra durante un’esecuzione con un provider cloud, una richiesta già inviata può comunque arrivare a termine e costare denaro.

Che cosa resta e che cosa va perso:

- All’avvio successivo ritrovi gli snapshot, i benchmark salvati, le impostazioni, la dimensione del testo e lo [snapshot di riferimento](#baseline) impostato.
- Quello che hai scritto nel modulo per uno snapshot va perso, tranne le scelte principali se le hai conservate con [Ricorda scelte](#save-defaults).
- Le autorizzazioni a eseguire terminano sempre. Lo stesso vale per una chiave API che non hai salvato. Vedi [Salvataggio della chiave API](#remember-a-key).

Se il computer o l’app si arresta in modo anomalo durante un’esecuzione, le risposte già arrivate da un provider o da un server locale vengono conservate. Vedi [File interrotti, danneggiati e duplicati](#interrupted-damaged-and-duplicate-files).

Nel terminale, Ctrl e C arrestano un’esecuzione dopo la richiesta in corso e salvano le risposte. Se li premi due volte, il programma si chiude subito e l’ultima riga indica che cosa è stato conservato.

### Glossario

Definizioni dei termini usati nell’app e in questa guida. I termini con un link hanno una sezione propria.

| Termine | Definizione |
| --- | --- |
| [Benchmark](#benchmarks-page) | Un insieme di domande con le risposte attese. |
| [Cartella dei dati](#data-folder) | La cartella con tutto ciò che Modelshot salva. |
| Categoria, abilità | Etichette che raggruppano le domande nei risultati. |
| Criterio | Una regola di valutazione che vale un punto. |
| [Dimensione](#benchmark-size) | Una delle dimensioni integrate, come **Rapido**. |
| Domanda | Un prompt con le sue regole di valutazione. |
| [Endpoint](#server-address) | L’indirizzo a cui vengono inviate le richieste. |
| Esecuzione | Un singolo passaggio su tutte le domande. |
| [Famiglia](#question-versions) | Una domanda in una o più varianti. |
| [Giudice](#ai-judge) | Un modello che valuta le risposte a testo libero. |
| [Giudizio](#review-an-answer) | La valutazione che dai a una risposta. |
| [Griglia di valutazione](#grading-method) | Le regole per valutare una risposta. |
| Gruppo | Ripetute oppure Nuove. |
| Imposta come riferimento | Fare di uno snapshot lo snapshot di riferimento. |
| [Indice](#rebuild-index) | Un elenco ricostruibile degli snapshot. |
| [Intervallo](#interval) | Il tempo tra due esecuzioni pianificate. |
| [Intervallo di confidenza al 95%](#interpreting-score-changes) | Un intervallo stimato per una variazione. |
| [Libreria](#your-library) | I benchmark salvati su questo computer. |
| [Livello](#difficulty) | La difficoltà prevista, da 1 a 3. |
| [Marketplace](#marketplace-page) | Un sito web per benchmark condivisi. |
| [Modello salvato](#saved-models) | Un modello conservato nel tuo elenco. |
| [Nuove](#fresh-score) | Domande nuove dello stesso tipo. Nei file e nella riga di comando: Fresh. |
| [Nuovo test](#recheck) | La ripetizione di uno snapshot precedente. |
| [Pianificazione](#schedule) | Nuovi test a intervalli regolari. |
| [Profilo di impostazioni](#settings-profiles) | Un gruppo di opzioni salvato. |
| [Prova](#attempts-per-task) | Una delle risposte a una stessa domanda. |
| [Provider](#provider) | Il servizio o il programma che esegue il modello. |
| Punteggio | La quota media dei punti ottenuti. |
| Punteggio pieno | Tutti i punti disponibili. |
| Punto | Un’unità di lunghezza che cresce con la dimensione del testo. |
| Punto di salvataggio | Le risposte salvate di un’esecuzione non terminata. |
| [Recuperato](#simulated-and-partial-tags) | Salvato da un’esecuzione interrotta. |
| [Ripetute](#replay-score) | Domande ripetute parola per parola. Nei file e nella riga di comando: Replay. |
| [Risposta attesa](#evidence-for-one-answer) | La risposta nota, detta anche risposta corretta. |
| [Risposte valutate](#graded-coverage) | Quante delle risposte previste hanno una valutazione. |
| [Rivaluta](#regrade-offline) | Valutare di nuovo le risposte salvate. |
| [Seed](#seed) | Il numero che determina le domande generate. |
| Server locale | Un programma su questo computer che esegue modelli. |
| [Sforzo di ragionamento](#reasoning-effort) | Quanto a lungo ragionano alcuni modelli prima di rispondere. |
| [Simulato](#simulated-and-partial-tags) | Risposte prestabilite, senza un modello reale. |
| Snapshot | Un’esecuzione salvata con le sue valutazioni. |
| [Snapshot di riferimento](#baseline) | Lo snapshot con cui vengono confrontati gli altri. |
| [Solo formato](#right-answers-in-the-wrong-format) | Contenuto corretto nel formato sbagliato. |
| [Stato](#response-statuses) | L’esito di una richiesta. |
| [Test esatto, p](#interpreting-score-changes) | La probabilità di uno squilibrio almeno pari a questo per effetto del caso. |
| Ultimo | Lo snapshot confrontato con quello di riferimento. |
| Valutata, non valutata | Con un punteggio, o senza. |
| [Valutazione](#grading) | L’assegnazione dei punti a una risposta. |
| [Valutazione umana](#review-an-answer) | Una valutazione data da una persona. |
| [Variante](#question-versions) | Una versione di una domanda in una famiglia. |

## Snapshot salvati

### Pagina Snapshot

Elenca tutti gli snapshot salvati su questo computer, dal più recente, con i punteggi delle domande ripetute e nuove. Seleziona una riga per aprire lo snapshot.

Senza snapshot salvati, al suo posto compare una pagina di benvenuto. Vedi [Guida rapida](#quickstart).

In alto nella pagina:

| Controllo | Funzione |
| --- | --- |
| **3 su questo computer** | Indica quanti snapshot contiene l’elenco. Passa il puntatore sul testo per vedere la cartella. |
| **Cerca snapshot** | Cerca il testo nei nomi di modelli, provider e benchmark. Se non corrisponde nulla, **Cancella ricerca** ripristina l’elenco. |
| L’icona della cartella | Apre un file da qualsiasi cartella. Vedi [Apri file di snapshot](#open-a-snapshot-file). |
| **Confronta** | Mette due snapshot fianco a fianco. Vedi [Confronta due snapshot](#compare-two-snapshots). |
| **Nuovo snapshot** | Apre il modulo per uno snapshot. Il pulsante compare solo quando la barra laterale mostra le icone. |

Seguono gli avvisi su [file non terminati o danneggiati](#interrupted-damaged-and-duplicate-files), l’elenco dei [primi passi](#first-steps), la [cronologia dei punteggi](#score-history) e le righe, raggruppate in **Ultime 24 ore**, **Ultimi 7 giorni**, **Ultimi 30 giorni** e **Meno recenti**. Lo [snapshot di riferimento](#baseline), quello con cui vengono confrontati gli altri, ha un gruppo a parte in alto. Il gruppo si chiama **Riferimento, in un’altra cartella** quando il file non è tra quelli salvati, e **Riferimento, file non più presente** quando il file non esiste più.

Ogni riga mostra:

- Un simbolo per l’origine delle risposte. Due lettere indicano un provider, come **An** per Anthropic o **Ol** per Ollama. Un computer indica qualsiasi altro server su questo computer, una beuta una simulazione e un foglio le risposte importate.
- Il nome del modello, con le eventuali etichette **Simulato**, **Incompleto** o **Recuperato**. Vedi [Etichette Simulato e Incompleto](#simulated-and-partial-tags).
- Il benchmark, il provider e l’età, oppure la data dopo 30 giorni. Passa il puntatore su questi dati per l’ora esatta in UTC, che può essere diversa dall’ora locale.
- I punteggi **Ripetute** e **Nuove**. In una finestra larga una piccola barra mostra lo stesso valore. Il testo **6/6 valutate** indica su quante risposte si basa. Se mancano risposte, compare prima il conteggio, per esempio **4/6 valutate**, e sotto il punteggio di quelle valutate. Un trattino significa che lo snapshot non ha domande di quel tipo.

Alla fine di una riga, il segnalibro imposta lo snapshot come riferimento, e quello pieno rimuove l’impostazione. Le due frecce, **Confronta con il riferimento**, compaiono sulle altre righe quando è impostato uno snapshot di riferimento.

Nessuna funzione dell’app elimina uno snapshot. Per rimuoverne uno, aprilo, scegli **Dettagli** e leggi il percorso accanto a **File**. Elimina il file manualmente e lo snapshot scompare dall’elenco.

> Modelshot non può recuperare un file che hai eliminato. Conservane una copia se può servirti di nuovo.

Nel terminale, `modelshot history` elenca gli snapshot e `modelshot inspect SNAPSHOT` ne mostra uno.

### Apri file di snapshot

Apre un file di snapshot da qualsiasi cartella, per esempio un backup o il file di un collega. Il file viene letto e non modificato.

Per aprire un file:

- Usa **Apri snapshot…** in **Strumenti**, oppure Ctrl e O. Su un Mac, premi Comando e O.
- Usa l’icona della cartella nella [pagina Snapshot](#snapshots-page), oppure **Apri un file di snapshot…** nella pagina di benvenuto.
- Trascina il file sulla finestra. Se ne trascini più di uno, si apre solo il primo. In una sessione Wayland su Linux la finestra non riceve i file trascinati.
- Avvia l’app con il percorso del file, come in questa riga per il terminale.

```sh
modelshot-desktop before.modelshot
```

La finestra di selezione si apre nella cartella `snapshots` e mostra file di ogni tipo. I file di snapshot di solito terminano con `.modelshot`. Un file che termina con `.modelshot-pack` è un benchmark, non uno snapshot. Puoi sceglierlo o trascinarlo allo stesso modo, e si apre nella pagina **Benchmark**. Vedi [Importa benchmark](#import-a-benchmark).

Prima di mostrare qualcosa, Modelshot verifica che il file sia integro e ricalcola i punteggi automatici dalle risposte salvate. Non viene inviato nulla, e nessun programma contenuto nel file viene eseguito. Se una verifica non riesce, un messaggio sopra la pagina indica il motivo, e ciò che avevi aperto resta aperto. La dimensione massima è 64 MiB. Vedi [Il file non si apre](#a-file-does-not-open).

Una verifica superata significa che il file è integro e che i punteggi corrispondono alle risposte. Non dimostra chi ha creato il file, né che un modello abbia davvero dato quelle risposte.

Lo snapshot si apre in **Questo snapshot**. Se usi la finestra di selezione mentre è visualizzato un confronto, il file diventa invece lo snapshot successivo di quel confronto.

Il file resta dove si trova e non viene aggiunto all’elenco in **Snapshot**. Per aggiungerlo, copialo nella cartella `snapshots` della [cartella dei dati](#data-folder), con un nome non ancora usato che termini con `.modelshot`.

Non puoi trascinare un file mentre è in corso un’esecuzione avviata da te o mentre è aperta una [valutazione](#review-an-answer). Un messaggio ti chiede di trascinarlo di nuovo più tardi. Un’esecuzione pianificata non lo impedisce.

I file della prima versione di Modelshot si aprono in una visualizzazione più semplice. Puoi leggerli ed esportarli, ma non ripeterne il test.

Nel terminale, `modelshot inspect FILE` mostra un file. Anche i primi caratteri di un ID, `latest` e `baseline` indicano uno snapshot.

### Cronologia dei punteggi

Mostra i punteggi degli snapshot confrontabili nel tempo. Il grafico compare nella pagina Snapshot quando si possono confrontare almeno due snapshot completi.

Il titolo indica il modello e un conteggio come **2 snapshot confrontabili**. La linea continua con i punti pieni è **Ripetute**, il punteggio delle domande ripetute. La linea tratteggiata con i punti vuoti è **Nuove**, il punteggio delle domande nuove. A destra è riportato l’ultimo valore di ciascuna. Un benchmark che ripete tutte le sue domande non ha la linea delle domande nuove. Dove i due punteggi sono quasi uguali, il punto vuoto diventa un anello intorno a quello pieno.

La scala va da 0% a 100%. Le date in basso sono quelle della prima e dell’ultima esecuzione, in UTC.

Passa il puntatore su un punto per vedere i punteggi, il numero di risposte valutate e l’ora. Scegli il punto per aprire quello snapshot. Un alone chiaro contrassegna lo snapshot aperto. Il grafico richiede un puntatore. Con la tastiera, apri gli stessi snapshot dall’elenco sotto.

Gli snapshot sono confrontabili quando hanno in comune provider, modello, impostazioni del modello, benchmark, domande ripetute, numero di prove e regole di valutazione. Se uno di questi elementi cambia comincia una nuova serie, anche se cambia solo il timeout o il limite di richieste. Fa eccezione **Arresta dopo costo comunicato (USD)**.

Il grafico esclude:

- Gli snapshot incompleti e quelli recuperati, perché le risposte mancanti potrebbero spostare la linea.
- Gli snapshot creati da una [valutazione umana](#review-an-answer), da un [giudice](#ai-judge) o da una [nuova valutazione](#regrade-offline).
- I file della prima versione di Modelshot.

Il grafico segue lo snapshot più recente tra quelli non esclusi. Se è il primo del suo tipo, il grafico non compare, anche se altri snapshot meno recenti formano una serie. Per continuare una serie, [ripeti il test](#recheck) con le stesse impostazioni.

I punti sono equidistanti, nell’ordine delle esecuzioni. La distanza tra due punti non indica quanto tempo è passato. Una linea che scende non dimostra che il modello sia cambiato.

Nel terminale, `modelshot trend` elenca le esecuzioni confrontabili dello snapshot più recente, con i due punteggi e le variazioni da un’esecuzione all’altra. `modelshot trend SNAPSHOT` fa lo stesso per un altro snapshot.

### Snapshot di riferimento

Lo snapshot con cui vengono confrontati gli altri. Se ne può impostare uno solo alla volta, e impostarlo non modifica il file.

Scegli uno snapshot completo, senza l’etichetta **Incompleto**, del modello che vuoi seguire. Mantieni lo stesso finché vuoi misurare rispetto allo stesso punto di partenza.

Per impostare uno snapshot come riferimento puoi usare:

- Il segnalibro su una riga della [pagina Snapshot](#snapshots-page), o in alto in uno snapshot aperto.
- L’elenco **Riferimento** nel titolo di un confronto. Vedi [Confronta due snapshot](#compare-two-snapshots).
- La sezione **Snapshot da ripetere** nella pagina [Pianificazione](#schedule). Propone i 12 snapshot più recenti, e **Scegli file…** ne prende uno da qualsiasi cartella. Se è già impostato un riferimento, **Scegline un altro** mostra questo elenco, e **Mantieni quello attuale** lo lascia invariato.
- Un [nuovo test](#recheck). Lo snapshot in **Domande da ripetere** diventa il riferimento quando la nuova esecuzione è salvata, anche se l’hai arrestata in anticipo. Se esci dal modulo senza un’esecuzione, torna il riferimento precedente.

Un segnalibro pieno contrassegna lo snapshot di riferimento. Per rimuoverlo come riferimento, scegli il segnalibro pieno sulla sua riga in **Snapshot**. Lo stesso simbolo in alto in uno snapshot aperto indica soltanto lo stato.

Effetti dello snapshot di riferimento:

- **Confronta** mostra lo snapshot aperto accanto al riferimento, se entrambi hanno posto le stesse domande allo stesso modo.
- Una nuova pianificazione ripete le domande del riferimento. Una pianificazione attiva continua con lo snapshot con cui è cominciata.
- Il modulo per un nuovo snapshot mantiene i dati inseriti. Un’autorizzazione a eseguire già data lì viene revocata.

**Esegui esempio offline** imposta un proprio snapshot di riferimento. Quando apri un altro snapshot o vai a un’altra pagina della barra laterale, viene rimosso e torna il tuo, se ne avevi uno.

Messaggi sullo snapshot di riferimento:

| Messaggio | Significato |
| --- | --- |
| **Riferimento impostato. Apri un altro snapshot da confrontare o ripeti il test.** | Il riferimento è salvato e viene ripristinato all’avvio successivo. |
| **Riferimento impostato per questa sessione. Al riavvio vengono ripristinati solo i riferimenti scelti tra i tuoi snapshot.** | Il file non è nell’elenco salvato, quindi fa da riferimento solo finché non chiudi l’app. All’avvio successivo non ce n’è nessuno. |
| **Riferimento INCOMPLETO impostato. Le risposte mancanti possono falsare i confronti.** | Alcune risposte non hanno una valutazione. È preferibile uno snapshot completo. |
| **Lo snapshot di riferimento manca o è stato modificato, quindi ora non è impostato nessun riferimento. Scegline uno in Snapshot.** | Dopo l’ultimo avvio il file è stato spostato, eliminato o modificato. Imposta un altro riferimento. |
| **Il riferimento è stato modificato nel terminale o in un’altra finestra.** | Questa finestra ha ora lo stesso riferimento, o nessuno se lì è stato rimosso. Un modulo per un nuovo snapshot o per una pianificazione mantiene quello precedente finché non lo chiudi. |

Un file della prima versione di Modelshot si può impostare come riferimento, ma le sue domande non si possono porre di nuovo. Per ripetere un test o pianificarlo, scegli uno snapshot più recente.

Nel terminale, `modelshot baseline SNAPSHOT` imposta il riferimento, `modelshot baseline` lo mostra e `modelshot baseline --clear` lo rimuove. È lo stesso dell’app, e una finestra aperta si aggiorna da sola. Se lì ne imposti un altro durante un’esecuzione della finestra, il risultato viene comunque confrontato con lo snapshot che l’esecuzione ha ripetuto.

### Etichette Simulato e Incompleto

Simulato significa che le risposte sono prestabilite e che non è stato interrogato nessun modello. Incompleto significa che alcune risposte previste non hanno una valutazione.

Compaiono accanto al nome del modello negli elenchi, nei moduli e in alto in un risultato. In un confronto un’etichetta compare quando vale per almeno uno dei due snapshot. Passa il puntatore su un’etichetta per leggerne il significato.

**Simulato**

Le risposte sono prestabilite e provengono dal provider **Simulazione** o dall’esempio offline. Non misurano un modello reale. Uno snapshot simulato non si può confrontare con uno reale.

**Incompleto**

Alcune risposte previste mancano o non sono valutate. I motivi più comuni sono:

- Alcune richieste non sono riuscite, hanno superato il timeout o hanno ricevuto un rifiuto, oppure la risposta è stata troncata. Vedi [Stati delle risposte](#response-statuses).
- L’esecuzione è stata arrestata, oppure ha raggiunto il limite di richieste o la soglia di spesa.
- Una risposta importata è stata lasciata vuota.
- Una risposta a testo libero attende una valutazione tua o di un giudice. Vedi [Valuta una risposta](#review-an-answer).
- Un programma scritto dal modello è stato salvato senza essere eseguito, oppure ha superato il tempo massimo. Vedi [Esecuzione del codice](#code-execution).

Una risposta mancante non conta mai come sbagliata. È esclusa dal punteggio, quindi un punteggio incompleto può sembrare migliore o peggiore di quello completo. Prima di considerare il valore, leggi il conteggio accanto, per esempio **4/6 valutate**. Vedi [Risposte valutate](#graded-coverage).

Per trovare le risposte che mancano, apri lo snapshot, scegli **Risposte** e poi **Non valutate**. Modelshot non può porre solo le domande senza risposta. Se alcune richieste non sono riuscite, risolvi prima la causa. Poi ripeti il test dello snapshot di riferimento, oppure crea un nuovo snapshot se non hai ancora un riferimento.

**Recuperato**

Lo snapshot è stato ricomposto da un’esecuzione interrotta, e tutte le risposte hanno una valutazione. Puoi leggerlo e confrontarlo come qualsiasi altro. Se mancano valutazioni, l’etichetta è invece **Incompleto**.

Gli snapshot incompleti e quelli recuperati non compaiono nella [cronologia dei punteggi](#score-history).

Nel terminale, gli elenchi e i risultati riportano negli stessi punti le parole `SIMULATED` e `PARTIAL`.

### File interrotti, danneggiati e duplicati

Gli avvisi in alto nella pagina Snapshot elencano i file che richiedono attenzione. Modelshot non ne elimina nessuno.

**Un’esecuzione è stata interrotta**

L’app o il computer si è arrestato durante un’esecuzione. Il file indicato sotto, che termina con `.pending`, contiene tutte le risposte salvate prima dell’arresto. Lasciano un file di questo tipo solo le esecuzioni con un provider cloud o con un server su questo computer.

Scegli **Recupera offline**. Non invia richieste. Le risposte salvate diventano uno snapshot, che si apre, di solito con l’etichetta **Incompleto**. La prima domanda senza risposta riceve lo stato **Interrotta**, perché quella richiesta può essere stata addebitata. Le altre sono **Annullate**, perché non sono mai state inviate. Il file originale viene spostato nella cartella `recovered` della [cartella dei dati](#data-folder), e un messaggio ne indica la posizione.

Se il recupero non riesce, un messaggio indica il motivo:

| Messaggio | Significato |
| --- | --- |
| **Questa esecuzione non è più in attesa. È terminata o è stata recuperata in un’altra finestra, e ora l’elenco è aggiornato.** | Non serve nessun’altra azione. |
| **Questa esecuzione è ancora in corso. Attendi che finisca oppure arrestala.** | È in corso in un’altra finestra o in un terminale. |
| **Impossibile leggere le risposte in questo file.** | Il file è danneggiato o è stato creato da una versione più recente di Modelshot. Resta al suo posto. Aggiorna Modelshot, oppure sposta il file altrove. |

**Snapshot non valido**

Non è stato possibile verificare il file, quindi è escluso dall’elenco e resta al suo posto. Può essere troncato, modificato a mano, più grande di 64 MiB o creato da una versione più recente. Modelshot rifiuta anche un file che contiene una chiave di un provider impostata nell’ambiente di questo computer, cioè nelle impostazioni del sistema o del terminale.

Passa il puntatore sul nome del file per vederne il percorso completo. [Apri il file](#open-a-snapshot-file) per leggere il motivo esatto, e sostituiscilo con un backup, se ne hai uno.

**File duplicati contati una sola volta**

Due o più file contengono lo stesso snapshot. L’elenco lo mostra una volta sola. Il numero tra parentesi conta le copie in più. Apri la riga per vederne i percorsi. Puoi tenerle o eliminarle.

**Indice non disponibile. Lettura diretta dei file locali.**

L’elenco funziona ancora, ma il caricamento può richiedere più tempo. Gli snapshot non ne risentono. Vedi [Ricostruisci indice](#rebuild-index).

Gli avvisi si aggiornano quando sposti, sostituisci o elimini uno di questi file.

Nel terminale, `modelshot history` elenca questi file, e `modelshot recover FILE` salva le risposte di un’esecuzione interrotta.

## Crea uno snapshot

### Nuovo snapshot

Esegue un benchmark su un modello e salva domande, risposte e punteggi in uno snapshot. Nel modulo selezioni il modello, il benchmark e le impostazioni delle richieste.

Apri la pagina con **Nuovo snapshot** nella barra laterale, o con Ctrl e N. Su un Mac, premi Comando invece di Ctrl. Al primo avvio sono già scelti **Simulazione**, **Tutte corrette** e **Rapido**, quindi puoi creare uno snapshot senza account, senza rete e senza costi.

Parti del modulo:

- **Modello**: chi risponde. Vedi [Provider](#provider) e [ID modello](#model-identifier).
- **Benchmark**: le domande da porre. Vedi [Dimensione del benchmark](#benchmark-size).
- **Impostazioni avanzate**: tutto il resto. Per un primo snapshot puoi lasciarle chiuse. Vedi [Impostazioni avanzate](#advanced-settings).
- **Rivedi domande** mostra ogni domanda prima che venga posta. Per un provider cloud o un server locale con un benchmark integrato si trova invece nella pagina successiva. Vedi [Domande dell’esecuzione](#questions-in-a-run).

Il pannello accanto al modulo, o sotto in una finestra stretta, riassume le scelte.

- Il numero grande indica quante sono le domande. Una casella piena è una domanda che verrà **ripetuta a ogni nuovo test**. Una casella vuota è una domanda che sarà **nuova a ogni nuovo test**. Le risposte alle domande ripetute si possono confrontare una per una. Le altre mostrano se un risultato vale anche per domande che il modello non aveva ricevuto prima.
- Sotto le caselle è indicato chi riceve le domande. Vedi [Dati inviati ai provider](#data-sent-to-providers).
- Per alcune scelte compare qui la casella di controllo per i programmi scritti dal modello. Vedi [Esecuzione del codice](#code-execution).

Il pulsante in fondo al pannello dipende dal provider:

| Provider | Pulsante | Funzione |
| --- | --- | --- |
| Simulazione | **Crea snapshot** | Esegue subito, su questo computer |
| Cloud, Ollama o Server locale | **Rivedi snapshot** | Apre la pagina di verifica. Non viene ancora inviata nessuna domanda. |
| Importazione manuale | **Prepara foglio risposte…** e **Importa risposte…** | Vedi [Importazione manuale](#manual-import) |

Se il pulsante è grigio, una riga vicina indica che cosa manca:

- **Inserisci l’ID del modello per continuare.** Il nome del modello è vuoto.
- **Scrivi il nome di un modello invece di una chiave API per continuare.** La chiave è nel campo del nome.
- **Inserisci il nome di un modello per importare le risposte.** L’importazione manuale richiede un’etichetta per le risposte.
- **Correggi il problema qui sopra per continuare.** Il riquadro rosso lo descrive.
- Una frase in rosso indica un’impostazione che non si può usare, per esempio una temperatura superiore a 2.

Per ottenere le prime risposte reali da un provider cloud:

1. Scegli il provider in **Cloud** e incolla la chiave in **Chiave API**. Vedi [Chiave API](#api-key).
2. Scegli **Carica modelli** e seleziona un modello dall’elenco. Vedi [Elenco dei modelli](#model-list).
3. Lascia **Rapido** e scegli **Rivedi snapshot**.
4. Inserisci un numero piccolo, come 2, in [Max richieste](#max-requests), dai il consenso e avvia. Lo snapshot sarà **Incompleto**, ma con poca spesa mostra se la chiave, il modello e la connessione funzionano.
5. Crea uno snapshot senza quel limite e usalo per i test successivi.

Con **Ollama** o **Server locale** avvia prima quel programma. Il resto è uguale, ma senza chiave.

Uno snapshot simulato non si può confrontare con uno reale, quindi il primo snapshot reale comincia una serie separata. Se provi a pianificare nuovi test reali di uno snapshot simulato, la pagina Pianificazione propone **Crea questo snapshot**, che apre questo modulo con il provider, il modello e l’indirizzo del server inseriti lì. Le altre impostazioni non vengono riportate.

Il modulo mantiene i dati inseriti finché l’app è aperta. Un [nuovo test](#recheck) ha un modulo proprio, da cui **Creane uno nuovo** riporta a questo, com’era quando l’hai lasciato. Per ritrovare gli stessi dati anche la volta successiva, usa [Ricorda scelte](#save-defaults).

Al termine dell’esecuzione si apre il risultato. Il file è nella cartella `snapshots` della [cartella dei dati](#data-folder). Per misurare di nuovo il modello più avanti, scegli **Ripeti il test** nel risultato. Un secondo snapshot creato da questo modulo di norma contiene altre domande, e allora i due non sono confrontabili.

Nel terminale, `modelshot snapshot` ne crea uno con le impostazioni predefinite salvate. A ogni parte del modulo corrisponde un’opzione.

### Provider

Il servizio o il programma locale che esegue il modello. Dal provider dipende dove vengono inviate le domande e se le richieste possono essere addebitate.

I provider **Cloud** sono servizi online. Il modulo li contrassegna con **può addebitare costi sul tuo account**. Servono un account presso il provider e una [chiave API](#api-key).

- **Anthropic**, noto per Claude, **OpenAI**, noto per ChatGPT, e **Google Gemini** eseguono ciascuno i modelli della propria azienda.
- **OpenRouter** inoltra la richiesta a uno dei molti host. Lo snapshot registra quale host ha risposto, se OpenRouter lo comunica. OpenRouter è l’unico provider che può comunicare il costo di ogni richiesta, quindi solo qui puoi usare [Arresta dopo costo comunicato (USD)](#stop-after-reported-usd).

**Su questo computer** contiene quattro scelte che non richiedono una chiave API:

- **Simulazione** produce risposte prestabilite. Non viene interrogato nessun modello. Vedi [Risposte simulate](#simulated-responses).
- **Ollama** è un programma separato che esegue i modelli sul tuo computer. Prima installalo, scarica un modello e avvialo. Lo snapshot registra il digest, un’impronta del file del modello, e la quantizzazione, se Ollama indica lo stesso file prima e dopo una risposta. Una domanda lunga e la sua risposta richiedono più contesto di quello che Ollama dà di solito a un modello. In quel caso Modelshot ne chiede uno più lungo, e il modello caricato occupa più memoria.
- **Server locale** è qualsiasi altro programma su questo computer con un endpoint compatibile con OpenAI. Modelshot non gli invia mai una chiave, quindi un server che ne richiede una non si può usare.
- **Importazione manuale** serve per le risposte che raccogli tu, per esempio da una chat. Vedi [Importazione manuale](#manual-import).

Passa il puntatore su un riquadro per leggerne il significato. In un nuovo test, in una pianificazione e durante un’esecuzione, **Simulazione** si chiama **Simulazione (offline)**. Fuori dai riquadri, **Server locale** si chiama **Locale compatibile con OpenAI**.

Una chiave alla fine di un riquadro indica che Modelshot ha una [chiave API](#api-key) per quel provider. Un lucchetto indica che la chiave è salvata, ma non può ancora essere letta, per esempio perché l’archivio delle password è bloccato. Nessuno dei due indica che il provider ha accettato la chiave.

Modelshot invia solo testo. Non attiva strumenti, quindi un modello non può usarlo per cercare sul web o eseguire programmi.

Quando scegli un altro provider, alcuni dati cambiano e altri restano:

| Dato | Effetto |
| --- | --- |
| ID del modello, indirizzo del server, prompt di sistema | Appartengono al provider per cui li hai scritti. Escono dal modulo insieme al provider e ricompaiono quando lo scegli di nuovo, finché l’app è aperta. |
| Chiave API | Ogni provider ha la sua. Non viene inviata a nessun altro, e la ritrovi quando torni a quel provider. |
| Consenso a inviare e pagare, autorizzazione a eseguire codice | Rimossi. Devi darli di nuovo. |
| Benchmark, prove, seed, limiti, temperatura e le altre impostazioni | Restano. |

Un valore che resta può non essere valido per l’altro provider. Una temperatura di 1,5, per esempio, è troppo alta per **Anthropic**, e una frase in rosso lo segnala. Se usi un [profilo di impostazioni](#settings-profiles), vale anche per il provider successivo, con il proprio prompt di sistema se ne ha uno.

Le connessioni cloud sono state testate con risposte preparate, non con richieste a pagamento. Per la prima esecuzione nel cloud, imposta un valore basso in [Max richieste](#max-requests).

| Valore predefinito | Valori ammessi | Conservato da Ricorda scelte | Registrato nello snapshot |
| --- | --- | --- | --- |
| Simulazione | Uno degli otto | Sì | Sì |

Nel terminale, scrivi `--provider NAME` dopo `modelshot snapshot` o `modelshot recheck`. I nomi sono `ollama`, `compatible`, `openai`, `openrouter`, `anthropic`, `gemini` e `mock`.

### Chiave API

Autentica le richieste a un provider cloud. Modelshot invia la chiave solo a quel provider e non la scrive mai nei propri file.

La chiave si crea sul sito web del provider. **Ottieni una chiave** sopra il campo apre la pagina corrispondente nel browser. Un abbonamento a un servizio di chat non sempre include l’accesso all’API. Crea una chiave separata per Modelshot, così puoi revocarla in modo indipendente, e imposta un limite di spesa presso il provider.

Incollala nel campo **Chiave API**, che compare quando scegli un provider cloud. Al posto del testo mostra dei puntini. Il campo è presente anche nel modulo per un nuovo test o una pianificazione, e nella pagina di verifica. Ogni provider ha la propria chiave.

Uso della chiave:

| Posizione | Che cosa fa Modelshot con la chiave |
| --- | --- |
| Memoria dell’app | La conserva finché non scegli **Rimuovi chiave** o non chiudi Modelshot, anche dopo un’esecuzione. |
| Il provider a cui appartiene | La invia tramite una connessione cifrata con **Carica modelli**, con Invio nel campo della chiave del modulo e con ogni richiesta di un’esecuzione che hai autorizzato. Con **OpenRouter** anche per chiedere il costo di una richiesta. |
| Qualsiasi altro provider, o un server su questo computer | Non la invia mai. |
| Snapshot, report, preferenze, modelli e profili salvati | Non la scrive mai. |
| Archivio delle password del sistema | La conserva solo se spunti una casella. Vedi [Salvataggio della chiave API](#remember-a-key). |

Scrivere o incollare una chiave non invia nulla. Se la cambi o la rimuovi, devi dare di nuovo il consenso a un’esecuzione. Una pianificazione prende una propria copia della chiave all’avvio e la tiene in memoria finché non termina, anche se rimuovi la chiave dal campo. Le copie negli appunti sono fuori dal controllo di Modelshot.

Puoi anche impostare una variabile d’ambiente prima di avviare Modelshot. In questo caso il campo mostra dei puntini e la riga sotto dice, per esempio, **Viene usata la variabile d’ambiente OPENAI_API_KEY**. Con **Cambia** puoi incollare un’altra chiave per questa sessione. Un valore che contiene uno spazio, o che comincia come la chiave di un altro provider, non viene mai usato, e la riga lo segnala.

| Provider | Variabile d’ambiente |
| --- | --- |
| Anthropic | `ANTHROPIC_API_KEY` |
| OpenAI | `OPENAI_API_KEY` |
| Google Gemini | `GEMINI_API_KEY` |
| OpenRouter | `OPENROUTER_API_KEY` |

Una chiave nel campo ha la precedenza sulla variabile. Se cambi una variabile, riavvia Modelshot. I file `.env` non vengono letti.

La riga sotto il campo indica lo stato della chiave:

- **Ancora nessuna chiave.** Un’esecuzione con questo provider ne richiede una.
- **Chiave pronta**: un’esecuzione userebbe questa chiave. Modelshot non ha ancora caricato l’elenco dei modelli con essa. La riga può aggiungere da dove proviene: una variabile d’ambiente, l’archivio delle password o questa sessione.
- **Chiave accettata**: il provider ha inviato il suo elenco di modelli. Questo non dimostra che l’account abbia credito.
- **La chiave è incompleta o contiene spazi. Copiala di nuovo.** Ha meno di 8 caratteri o contiene uno spazio.
- **Sembra una chiave di Anthropic, non di OpenAI.** Scegli l’altro provider o incolla l’altra chiave.
- **OpenAI non ha accettato questa chiave. Copiala di nuovo o creane una nuova.** Il provider l’ha respinta.

Un’esecuzione si arresta subito se il provider respinge la chiave con il codice `HTTP 401` o `HTTP 403`, e le altre domande ricevono lo stato **Non inviata**. Di solito `401` indica una chiave sbagliata o revocata, `403` un’autorizzazione mancante. Google risponde invece con `HTTP 400 API_KEY_INVALID`, e l’esecuzione si arresta allo stesso modo. Un provider può respingere la chiave anche con un altro codice, e in quel caso l’esecuzione si arresta dopo tre errori.

> Incolla una chiave solo in questo campo. Non scriverla come ID del modello né in un prompt di sistema, perché questi vengono salvati nello snapshot. Modelshot rifiuta di salvare un testo che contiene una chiave che conosce, ma non può riconoscere tutte le chiavi.

Se una risposta ripete la chiave, Modelshot scarta la risposta e arresta l’esecuzione. Vedi anche [Richieste non riuscite](#requests-fail).

Nel terminale, un’esecuzione usa la chiave della variabile d’ambiente del provider oppure, se manca, quella salvata. `modelshot snapshot --key-from ask` ne chiede una e al termine la dimentica.

### Salvataggio della chiave API

Conserva una chiave API nell’archivio delle password del sistema operativo. La chiave non viene salvata se non selezioni questa opzione, e non viene mai scritta in un file di Modelshot.

Incolla prima una chiave. Poi spunta **Salva questa chiave in modo sicuro in GNOME Keyring** sotto il campo. In Windows la casella dice **Salva questa chiave in modo sicuro in Gestione credenziali di Windows**. È vuota finché non la spunti, e ogni provider ha la sua. La pagina di verifica mostra la chiave senza questa casella. All’avvio successivo Modelshot legge la chiave e la inserisce nel campo, dove ha la precedenza su una variabile d’ambiente. Finché non è spuntata nessuna casella, Modelshot non apre l’archivio delle password.

| Sistema | Dove viene conservata la chiave |
| --- | --- |
| Linux | In GNOME Keyring, se è configurato, in funzione e protetto da una password. Modelshot rifiuta qualsiasi altro archivio, come KWallet o KeePassXC, perché non può verificare come scrive i suoi file. |
| Windows | In Gestione credenziali di Windows, solo per questo computer. Non si sposta con un account di lavoro. |
| macOS | Da nessuna parte. La casella non è presente. Un Mac lega una chiave salvata alla firma del programma. La firma di Modelshot cambia a ogni versione, quindi ogni aggiornamento potrebbe chiedere di nuovo la password. |

Senza la casella, incolla la chiave una volta dopo ogni avvio oppure imposta una variabile d’ambiente. Vedi [Chiave API](#api-key).

L’archivio conserva la chiave cifrata. Chi ottiene il disco, un backup o una copia dei file non può leggerla senza la password. La sicurezza dipende da quella password, che di solito è quella di accesso al computer. In Windows un account senza password non protegge la chiave, e Modelshot non può rilevarlo.

L’archivio non protegge la chiave da un programma eseguito con il tuo stesso account, perché un programma di questo tipo può richiederla come fa Modelshot. Non la protegge nemmeno da un amministratore del computer.

> Lascia vuota la casella su un account che condividi con altri.

In Linux, Modelshot verifica l’archivio prima di ogni salvataggio. Salva prima un valore fittizio, esamina i file del portachiavi ed elimina il valore. La chiave viene salvata solo se è stato scritto un file cifrato in cui quel valore non è leggibile. Nell’elenco delle password la voce si chiama `Modelshot: Anthropic API key`, o allo stesso modo con un altro provider.

Per eliminare una chiave salvata:

- Togli la spunta alla casella. La copia salvata viene eliminata, e la chiave nel campo funziona finché non chiudi Modelshot.
- Scegli **Rimuovi ed elimina** accanto al campo. Così si svuota anche il campo.

Messaggi sotto la casella:

- **Facoltativo. Se non la salvi, la chiave va persa alla chiusura di Modelshot.** La casella è vuota e non è salvato nulla.
- **Salvata e cifrata. Togli la spunta per eliminarla.** L’archivio contiene la chiave presente nel campo.
- **Una chiave precedente è ancora salvata. Spunta la casella per sostituirla.** Hai scritto un’altra chiave. **Usala** ripristina quella salvata, **Eliminala** la elimina.
- **La chiave è salvata. L’archivio delle password è bloccato.** Scegli **Sblocca**. Il sistema può chiederti la password. Modelshot non apre mai di sua iniziativa un archivio bloccato.
- **Nessun archivio delle password disponibile su questo computer, quindi la chiave non è stata salvata.** Altre frasi con la stessa conclusione indicano un altro motivo. La chiave funziona finché non chiudi Modelshot, e non è stato salvato nulla.
- **L’archivio delle password non è protetto da una password, quindi conserverebbe la chiave come testo leggibile. La chiave non è stata salvata.** Assegna una password al portachiavi, poi spunta di nuovo la casella.
- **Nulla indica che l’archivio delle password cifri la chiave, quindi la chiave non è stata salvata. Modelshot può verificare solo GNOME Keyring.** Probabilmente usi un altro archivio.
- **L’archivio delle password non è più protetto da una password, quindi questa chiave è leggibile nel suo file. Togli la spunta per eliminarla.** La password è stata rimossa in seguito. Valuta anche se sostituire la chiave presso il provider.
- **Impossibile eliminare la copia salvata.** Il resto della frase indica dove eliminarla manualmente.
- **Un altro programma ha salvato una chiave più recente, quindi non è stato eliminato nulla.** Un terminale o un’altra finestra di Modelshot ha sostituito la chiave. Per eliminare la più recente, scegli **Eliminala**.

Il file `kept-keys.json` nella [cartella dei dati](#data-folder) elenca i provider per cui hai spuntato la casella. Non contiene chiavi.

Nel terminale, `modelshot key save PROVIDER` salva una chiave nello stesso archivio, `modelshot key list` elenca quelle salvate e `modelshot key forget PROVIDER` ne elimina una.

### ID modello

Il nome del modello richiesto dall’API del provider. Modelshot lo invia con ogni richiesta e lo registra nello snapshot.

Scrivilo oppure selezionalo dall’elenco inviato dal provider. Vedi [Elenco dei modelli](#model-list). Il nome mostrato in una chat è spesso diverso.

- **OpenRouter** usa nomi della forma `VENDOR/MODEL`.
- **Google Gemini** richiede solo il nome, senza `models/` davanti.
- **Ollama** e **Server locale** usano i nomi dei modelli installati lì.
- **Importazione manuale** chiama il campo **Nome del modello**. Va bene qualsiasi etichetta.

In un nuovo test o in una pianificazione è già inserito il nome dello snapshot precedente. **Cambia modello** apre il campo.

Senza l’elenco, Modelshot non verifica il nome prima di un’esecuzione. Un nome sbagliato di solito produce lo stato **Errore del provider**, e l’esecuzione si arresta dopo tre errori identici. Con l’elenco, un nome non presente mostra **Non è nell’elenco di OpenAI. Viene inviato esattamente come l’hai scritto.** Puoi usarlo comunque.

Alcuni nomi sono alias, che un provider può associare in qualsiasi momento a un modello più recente. Per questo Modelshot registra anche il nome e la versione comunicati con una risposta. Vedi [Modello e configurazione](#model-and-configuration).

Per riutilizzare lo stesso modello senza scriverne il nome, scegli **Salva questo modello** sotto il campo. Vedi [Modelli salvati](#saved-models).

> Non scrivere mai qui una chiave API, perché il nome viene inviato e salvato con lo snapshot. Un testo che comincia come una chiave nota viene rifiutato con **Sembra una chiave API.** Modelshot non può riconoscere tutte le chiavi.

Un nome che non si può usare mostra **Non è un ID di modello. È troppo lungo o contiene un carattere nascosto.** oppure, per Google, **Non è un ID di modello di Google Gemini.** con l’indicazione per correggerlo.

| Valore predefinito | Valori ammessi | Conservato da Ricorda scelte | Registrato nello snapshot |
| --- | --- | --- | --- |
| Vuoto | Da 1 a 256 byte, circa altrettante lettere | Sì | Sì |

Nel terminale, scrivilo dopo `--model`, come in `modelshot snapshot --provider ollama --model llama3.2`.

### Elenco dei modelli

Richiede al provider l’elenco dei modelli disponibili. Non viene inviata nessuna domanda del benchmark.

Scegli **Carica modelli** accanto all’ID del modello. Per un provider cloud serve prima una [chiave API](#api-key), e questa richiesta invia la chiave a quel provider. Invio nel campo della chiave ha lo stesso effetto. Modelshot non richiede mai l’elenco di sua iniziativa, né mentre scrivi né quando apri una pagina. **Annulla** interrompe l’attesa, e **Aggiorna** richiede di nuovo l’elenco.

L’elenco si apre sotto o sopra il campo. Scrivi una parte del nome per filtrarlo, spostati con i tasti freccia e premi Invio, oppure fai clic su una riga. La freccia a destra del campo lo riapre. Nessun modello viene scelto automaticamente.

Le informazioni in una riga e sotto il campo dipendono dal provider:

| Provider | Informazioni oltre all’ID |
| --- | --- |
| Anthropic | Nome, data di rilascio, token di input, data di ritiro |
| OpenAI | Data di rilascio, data di ritiro |
| Google Gemini | Nome, token di input |
| OpenRouter | Nome, data di rilascio, token di input, data di ritiro |
| Ollama e Server locale | Solo l’ID |

Ogni dato compare solo se il provider lo comunica. I token di input sono la dimensione della finestra di contesto. **In dismissione** o una data di ritiro significa che il provider intende rimuovere il modello, e allora un nuovo test successivo può non riuscire. Se in una riga non c’è spazio per la data, compare solo **Ritiro previsto**, e la data si vede passando il puntatore. Per seguire un modello a lungo, scegline un altro.

Quando il provider indica le date, i modelli più recenti compaiono per primi. I modelli che probabilmente non rispondono con un testo a una singola domanda sono in fondo, in **Altri usi (immagini, audio, batch)**. L’elenco ha al massimo 5.000 voci. Se è più lungo, puoi comunque scrivere il nome esatto di qualsiasi altro modello.

La richiesta non conta per [Max richieste](#max-requests). I provider non indicano se è gratuita. L’elenco resta solo in memoria e non fa parte di uno snapshot. Se modifichi la chiave o l’indirizzo del server, viene eliminato.

Se il caricamento non riesce:

- **OpenAI non ha accettato questa chiave. Copiala di nuovo o creane una nuova.** Correggi la chiave.
- **OpenAI non permette a questa chiave di elencare i modelli. Puoi comunque scrivere l’ID esatto.** La chiave può essere comunque valida per le domande.
- **OpenAI sta limitando le richieste. Attendi un momento e riprova.**
- **Impossibile raggiungere OpenAI. Verifica la connessione a Internet e riprova.**
- **OpenAI non ha risposto in tempo. Riprova.** Modelshot aspetta 20 secondi per un provider cloud e 5 secondi per un server locale.
- **Nessun server ha risposto all’indirizzo** seguito da un indirizzo significa che il server locale non è in funzione o usa un altro indirizzo. Vedi [Indirizzo del server](#server-address).
- **Il server locale richiede una chiave, ma Modelshot non invia chiavi ai server locali.** Disattiva questo requisito nel server.

Questi elenchi sono stati testati con server simulati, non con account reali.

Nel terminale, `modelshot models --provider PROVIDER` stampa lo stesso elenco.

### Modelli salvati

Elenco locale dei modelli usati di frequente. Selezionando una voce vengono inseriti il provider, l’ID del modello e l’indirizzo del server.

Inserisci un modello nel modulo, poi scegli **Salva questo modello** sotto l’ID. La riga diventa **Salvato su questo computer**, e **Modifica…** accanto apre la voce. Puoi salvare modelli di tutti i provider tranne **Simulazione** e **Importazione manuale**. Non viene salvata nessuna chiave.

Con almeno un modello salvato, sopra i provider compare un elenco. Indica il modello salvato presente nel modulo, oppure dice **Scegli un modello salvato**. Sceglierne uno non invia nulla. Cambia il provider, l’ID e l’indirizzo del server, e rimuove il consenso, quindi devi verificare di nuovo l’esecuzione. Il benchmark, il seed e le impostazioni restano. Un prompt di sistema scritto per un altro provider non viene riportato.

**Gestisci…** accanto all’elenco apre la finestra **Modelli salvati**. Puoi aprirla anche dalla [ricerca](#search).

- **Usa** inserisce il modello nel modulo. Quello già presente è contrassegnato con **Nel modulo**.
- **Modifica** apre la voce. **Alias (facoltativo)** è un nome breve scelto da te, lungo al massimo 80 caratteri, che l’elenco mostra davanti all’ID. Concludi con **Salva modifiche**.
- La X elimina subito la voce, senza chiedere conferma. **Annulla rimozione** la ripristina finché non fai qualcos’altro o non chiudi la finestra.

Puoi salvare fino a 200 modelli. Modificarne o eliminarne uno non cambia nessuno snapshot.

- **Questo modello è già salvato.** L’elenco contiene già lo stesso provider, lo stesso ID e lo stesso indirizzo.
- **Un altro modello di questo provider ha lo stesso alias.** Scegli un altro alias.
- **Questa voce è stata modificata in un altro programma. Riapri l’elenco.** Un altro processo di Modelshot ha modificato la voce.
- **Questo testo contiene quella che sembra una chiave API, che qui non viene mai conservata. Toglila.** Hai scritto una chiave come ID o alias. Non è stata salvata. Scrivi lì il nome del modello e la chiave nel [campo apposito](#api-key).
- **Impossibile salvare i modelli e i profili:** Il resto della riga indica il motivo, per esempio un disco pieno o un’autorizzazione mancante. Non è cambiato nulla.

Le voci sono nel file `saved.json` della [cartella dei dati](#data-folder), come testo leggibile. Il file contiene anche i [profili di impostazioni](#settings-profiles). La riga di comando usa lo stesso file.

Se il file è danneggiato, compare **Impossibile leggere i modelli e i profili salvati.** Tutto il resto funziona, e il file non viene sovrascritto. **Dettagli** descrive il problema. **Conserva il vecchio file e ricomincia** sposta il file in una cartella il cui nome comincia con `saved-before-reset-` e crea un elenco vuoto.

Nel terminale, `modelshot saved model list` elenca i modelli salvati, e `modelshot snapshot --saved-model NAME` ne usa uno.

### Risposte simulate

Seleziona le risposte prestabilite della simulazione. Non viene interrogato nessun modello, quindi i punteggi illustrano solo il funzionamento di Modelshot.

- **Tutte corrette** dà la risposta attesa a ogni domanda.
- **Alcune errate** dà una risposta sbagliata alla prima e alla terza di ogni sei domande. Con **Rapido**, 4 risposte su 12 sono sbagliate, e i due punteggi sono al 66,7%.
- **Alcune mancanti** non dà nessuna risposta alle prime due di ogni sei domande, che ricevono gli stati **Timeout** e **Limite del provider**. Il punteggio delle altre risposte è comunque del 100%, ma lo snapshot è **Incompleto**. Per questo accanto a un punteggio va letto anche il numero di risposte valutate.

Per vedere un confronto completo, crea uno snapshot con **Tutte corrette**, scegli **Ripeti il test** nel risultato e creane un altro con **Alcune errate**. L’opzione si trova in **Cambia modello**.

Due tipi di [domande aggiuntive](#extra-tasks) all’inizio non hanno una valutazione, nemmeno con **Tutte corrette**: richiedono una persona o un container.

Ogni snapshot di questo tipo ha l’etichetta **Simulato** e non si può confrontare con uno reale. I dettagli, i report e la riga di comando chiamano le tre scelte `perfect`, `regressed` e `flaky`.

| Valore predefinito | Valori ammessi | Conservato da Ricorda scelte | Registrato nello snapshot |
| --- | --- | --- | --- |
| Tutte corrette | Una delle tre scelte | Sì | Sì |

Nel terminale, usa `modelshot snapshot --model mock:perfect`, `mock:regressed` o `mock:flaky`.

### Dimensione del benchmark

Stabilisce il numero di domande dell’esecuzione. I benchmark più grandi richiedono più tempo, possono costare di più e possono rilevare variazioni più piccole.

| Scelta | Domande | Input, circa |
| --- | --- | --- |
| **Rapido** | 6 ripetute e 6 nuove | 14.000 token |
| **Standard** | 25 ripetute e 25 nuove | 95.000 token |
| **Approfondito** | 50 ripetute e 50 nuove | 240.000 token |

Le domande ripetute tornano in ogni nuovo test, quelle nuove sono diverse ogni volta. La stima vale per la difficoltà mista e una sola prova, senza le risposte. Le [domande aggiuntive](#extra-tasks) si sommano al numero indicato nel riquadro.

Usa **Rapido** per verificare una connessione, e una dimensione più grande per seguire un modello nel tempo. Con un numero sufficiente di domande, un confronto mostra anche un intervallo di incertezza. Con la difficoltà **Mista**, **Standard** può indicarlo per le domande ripetute e **Approfondito** anche per quelle nuove. **Rapido** non lo indica mai. Vedi [Come interpretare le differenze di punteggio](#interpreting-score-changes).

Scegli la dimensione prima del primo snapshot. Un [nuovo test](#recheck) mantiene la dimensione e le domande ripetute, così i due snapshot sono confrontabili.

**I tuoi** usa invece le tue domande. Il riquadro apre un elenco:

- Tutti i benchmark della [tua libreria](#your-library), con la versione e il numero di domande. Se due risultassero identici, ognuno indica anche ciò che lo distingue, per esempio l’autore o le condizioni. Scegline uno per usarlo.
- **Scrivi nuovo benchmark** apre la pagina Benchmark. Vedi [Nuovo benchmark](#new-benchmark).
- **Scegli file…** prende un file di benchmark da qualsiasi cartella. Il nome termina con `.modelshot-pack`. Il benchmark non viene aggiunto alla tua libreria.

Il riquadro mostra poi il nome e il numero di domande, e una riga sotto dice **Per non usarlo più, scegli una delle dimensioni integrate.** Se le domande hanno più varianti, la riga indica anche questo. Vedi [Varianti delle domande](#question-versions). [Domande aggiuntive](#extra-tasks), [Difficoltà](#difficulty) e [Ricorda scelte](#save-defaults) valgono solo per le dimensioni integrate e scompaiono. **Rivedi domande** nel modulo mostra tutte le domande del file, per qualsiasi provider.

Modelshot legge il file quando lo scegli. Se poi modifichi il file, sceglilo di nuovo.

| Valore predefinito | Valori ammessi | Conservato da Ricorda scelte | Registrato nello snapshot |
| --- | --- | --- | --- |
| Rapido | Una dimensione integrata o un tuo benchmark | Solo una dimensione integrata | Sì |

Nel terminale, usa `modelshot snapshot --preset quick`, `standard` o `thorough`. `--pack NAME` usa un tuo benchmark.

### Impostazioni avanzate

Domande aggiuntive, prove, limiti e impostazioni di generazione. I valori predefiniti sono adatti a un primo snapshot.

Le opzioni visibili dipendono dal provider e dal benchmark:

| Opzione | Quando compare |
| --- | --- |
| [Domande aggiuntive](#extra-tasks), [Difficoltà](#difficulty) | Nuovo snapshot con un benchmark integrato |
| [Prove per domanda](#attempts-per-task) | Nuovo snapshot |
| [Seed](#seed) | Nuovo snapshot, oppure nuovo test come **Seed domande nuove**, a meno che le domande del benchmark siano fisse |
| [Indirizzo del server](#server-address) | Ollama e Server locale |
| [Profilo di impostazioni](#settings-profiles), [Max token di output](#output-token-cap), [Nuovi tentativi](#retries), [Timeout](#timeout), [Temperatura](#temperature), [Top p](#top-p), [Prompt di sistema](#system-prompt) | Provider cloud, Ollama e Server locale |
| [Sforzo di ragionamento](#reasoning-effort) | OpenAI, OpenRouter e Server locale |
| [Ricorda scelte](#save-defaults) | Nuovo snapshot con un benchmark integrato |

Una pianificazione ripete le domande del suo snapshot di riferimento, quindi offre solo le impostazioni delle richieste. La riga non compare quando nessuna di queste opzioni è applicabile.

In un campo numerico, usa i pulsanti meno e più, fai clic per scrivere un valore, oppure trascina. Un testo che non è un numero intero, come `4k`, lascia il valore invariato. Un campo di testo con il contorno rosso contiene un valore che non si può usare.

Una riga chiusa può nascondere un valore non valido. In quel caso il pulsante è grigio, e un messaggio rosso vicino descrive il problema, per esempio **La temperatura deve essere compresa tra 0 e 2.** Apri la riga per correggerlo.

Nel terminale, `modelshot snapshot --help` mostra tutte le impostazioni.

### Domande aggiuntive

Aggiunge domande più lunghe a un benchmark integrato. Ogni tipo ne aggiunge due: una ripetuta e una nuova.

- **Testo libero con criteri** chiede una breve spiegazione in base a un regolamento aziendale inventato e vale 3 punti. Deve valutarla una persona o un secondo modello. Fino ad allora mostra **In attesa della valutazione di una persona o di un giudice IA.** Vedi [Valuta una risposta](#review-an-answer).
- **Programma in Rust** chiede un programma completo in Rust e vale 31 punti. Modelshot lo valuta solo se consenti di eseguirlo in un container. Vedi [Esecuzione del codice](#code-execution).
- **Patch su più file** mostra tre piccoli file in Rust con due errori e chiede le correzioni e i risultati. Vale 6 punti. Modelshot la valuta subito e non esegue codice.

Una risposta senza valutazione rende lo snapshot **Incompleto** e lo esclude dalla [cronologia dei punteggi](#score-history), anche se la valuti in seguito. Aggiungi i primi due tipi solo se intendi valutare le risposte.

Una domanda aggiuntiva valutata elimina anche l’intervallo di incertezza del punteggio delle domande nuove, perché non c’è una seconda domanda dello stesso tipo.

Con la difficoltà **Mista** sono tutte di livello 1 in **Rapido**, di livello 2 in **Standard** e di livello 3 in **Approfondito**. Una [difficoltà](#difficulty) fissa vale anche per queste domande.

Nell’elenco delle domande si chiamano **Spiegazione fondata sul testo**, **Rust con stdin** e **Correzione di un repository Rust**. Nel punteggio ognuna conta come una domanda, indipendentemente dai punti che vale.

| Valore predefinito | Valori ammessi | Conservato da Ricorda scelte | Registrato nello snapshot |
| --- | --- | --- | --- |
| Tutte disattivate | Attivata o disattivata, per ciascuna | Sì | Sì |

Nel terminale, aggiungi `--code`, `--writing` o `--repository` a `modelshot snapshot`.

### Difficoltà

Stabilisce la difficoltà delle domande di un benchmark integrato, da 1 a 3. I livelli più alti usano elenchi più lunghi, più regole e documenti più lunghi.

- **Mista** alterna i tre livelli. **Rapido** contiene in questo caso due domande di ogni livello tra quelle ripetute e due tra quelle nuove. Usala se non hai motivo di sceglierne un’altra.
- **1** è breve. Tutte le domande di **Rapido** insieme sono lunghe circa 2.500 token.
- **2** è intermedio, con circa 14.000 token.
- **3** contiene testi lunghi in cui cercare. Tutte le domande di **Rapido** insieme sono lunghe circa 64.000 token, e una sola può arrivare a 32.000. Richiede più tempo, costa di più con un provider a pagamento e deve rientrare nella finestra di contesto del modello.

Scegli un livello fisso se con la difficoltà **Mista** un modello risolve tutto, o quasi nulla. Un punteggio sempre pari al 100% o allo 0% non può mostrare un cambiamento.

I livelli descrivono come sono costruite le domande. La loro difficoltà per le persone o per i modelli non è stata misurata. Il livello 3 non è tre volte più difficile del livello 1.

Un [nuovo test](#recheck) mantiene la difficoltà. Gli snapshot con difficoltà diverse non sono confrontabili.

| Valore predefinito | Valori ammessi | Conservato da Ricorda scelte | Registrato nello snapshot |
| --- | --- | --- | --- |
| Mista | Mista, 1, 2 o 3 | No | Sì |

Nel terminale, usa `modelshot snapshot --difficulty 2`.

### Prove per domanda

Quante volte ogni domanda viene posta in un’esecuzione. Più prove mostrano quanto variano le risposte a parità di impostazioni.

Un modello può rispondere in modo diverso due volte alla stessa domanda. Con una sola prova non puoi distinguere un errore stabile da uno occasionale. Con più prove, il punteggio di una domanda è la media delle prove valutate, e i risultati mostrano lo scarto per domanda. Vedi [Punteggi per abilità](#scores-by-skill).

Il numero moltiplica le richieste, il tempo e l’eventuale costo. **Rapido** con 3 prove invia 36 richieste invece di 12. In quel caso il pannello dice **3 prove per domanda, 36 in totale.**

Ogni prova è una richiesta separata. Il modello non vede le sue risposte precedenti.

Per una prima verifica basta una prova. È anche l’unica impostazione con cui un confronto mostra il test esatto. Un nuovo test mantiene il numero, perché gli snapshot con numeri diversi non sono confrontabili.

| Valore predefinito | Valori ammessi | Conservato da Ricorda scelte | Registrato nello snapshot |
| --- | --- | --- | --- |
| 1 | Da 1 a 10 | Sì | Sì |

Nel terminale, usa `modelshot snapshot --repeats 3`.

### Seed

Determina quali domande vengono generate. Lo stesso seed produce le stesse domande.

Se lasci vuoto il campo, compare **Automatico** e come seed vengono usate la data e l’ora correnti.

Scrivi un numero se qualcun altro deve ricevere esattamente le stesse domande, o per testare due modelli con le stesse. Per esempio, `42` dà sempre le stesse domande a parità di dimensione, domande aggiuntive e difficoltà, finché la versione del generatore di domande è la stessa.

Il seed non viene mai inviato al modello e non rende ripetibili le risposte.

In un nuovo test il campo si chiama **Seed domande nuove**. Sceglie solo le domande nuove, perché quelle ripetute restano invariate. Se con quel seed si ripetesse una domanda precedente, Modelshot ne usa un altro, e un messaggio li indica entrambi.

Un tuo benchmark le cui domande hanno una sola variante non ha un seed. Lo snapshot riporta i suoi seed in [Modello e configurazione](#model-and-configuration).

Se il testo non si può usare, il campo ha un contorno rosso e il pannello mostra **Il seed deve essere un numero intero da 0 a 18446744073709551615.** Correggi il numero o svuota il campo.

| Valore predefinito | Valori ammessi | Conservato da Ricorda scelte | Registrato nello snapshot |
| --- | --- | --- | --- |
| Automatico | Vuoto, o un numero intero da 0 a 18446744073709551615 | No | Sì |

Nel terminale, usa `modelshot snapshot --seed 42`.

### Profili di impostazioni

Un insieme di limiti e impostazioni di generazione con un nome. Applica un profilo per usare le stesse impostazioni con modelli diversi.

Un profilo contiene questi valori:

- [Max token di output](#output-token-cap), [Max richieste](#max-requests), [Nuovi tentativi](#retries) e [Timeout](#timeout)
- [Temperatura](#temperature), [Top p](#top-p) e [Sforzo di ragionamento](#reasoning-effort)
- un [prompt di sistema](#system-prompt), se ne includi uno

Non contiene il modello, l’indirizzo del server, il benchmark, le prove, il seed, la soglia di spesa, chiavi o autorizzazioni.

Per crearne uno, imposta i valori nel modulo e scegli **Salva come profilo…** in **Impostazioni avanzate**. La finestra si apre con i valori del modulo. Inserisci un **Nome del profilo** lungo al massimo 80 caratteri, verifica i valori e scegli **Salva profilo**. Un campo svuotato usa il valore predefinito che mostra. **Includi un prompt di sistema** è inizialmente disattivato. Se lo attivi, il testo viene inviato con ogni richiesta che usa il profilo e salvato in ogni snapshot, quindi non inserirvi mai una chiave.

Per usarne uno, sceglilo nell’elenco **Profilo di impostazioni**. Vengono impostati tutti i valori del profilo, e ciò che il profilo non contiene torna al valore predefinito. Ci sono due eccezioni. Un prompt di sistema scritto da te resta, a meno che il profilo ne abbia uno proprio, e resta anche [Arresta dopo costo comunicato (USD)](#stop-after-reported-usd). Il consenso viene rimosso, e non viene inviato nulla.

L’elenco indica lo stato del modulo:

- **Impostazioni predefinite** significa che tutti i valori sono quelli predefiniti. Sceglilo per ripristinarli.
- **Le tue impostazioni** significa che hai cambiato dei valori senza un profilo.
- Un nome indica quel profilo. Se poi cambi un valore, il nome è seguito da **modificato**.

Le righe sotto l’elenco indicano gli effetti della scelta, per esempio **Esecuzione incompleta: pone al massimo 5 delle 12 domande e prove previste.** oppure **Anthropic non supporta lo sforzo di ragionamento, che viene escluso.** Leggile, perché un profilo può anche rimuovere o aumentare un limite che avevi impostato.

**Gestisci…** apre la finestra **Profili di impostazioni**. Puoi aprirla anche dalla [ricerca](#search). **Nuovo profilo** ne crea uno con i campi vuoti. Seleziona un profilo per vederne i valori. **Usa questo profilo** li inserisce nel modulo. Sono disponibili anche **Modifica**, **Duplica** ed **Elimina**. **Annulla rimozione** ripristina un profilo eliminato finché non fai qualcos’altro o non chiudi la finestra. Se modifichi un profilo in uso, il modulo si aggiorna.

Puoi salvare fino a 200 profili. Sono nel file `saved.json` della [cartella dei dati](#data-folder), come testo leggibile. La riga di comando usa gli stessi. [Ricorda scelte](#save-defaults) non registra quale profilo hai usato. **Simulazione** e **Importazione manuale** non inviano richieste, quindi un profilo non ha effetto.

Nel terminale, `modelshot saved profile list` elenca i profili, e `modelshot snapshot --saved-profile NAME` ne usa uno.

### Indirizzo del server

L’indirizzo di un server di modelli locale. Obbligatorio solo se il server non usa l’indirizzo predefinito.

Il campo **Indirizzo del server su questo computer** compare per **Ollama** e **Server locale**. Lascialo vuoto se l’indirizzo grigio al suo interno è corretto:

- `http://127.0.0.1:11434` per Ollama
- `http://127.0.0.1:8080` per Server locale

Il numero alla fine è la porta. Di solito il server la indica all’avvio. Se la porta è 1234, scrivi `http://127.0.0.1:1234`. Il server di llama.cpp usa 9931 dalla versione 0.7.0, LM Studio usa 1234 e vLLM 8000.

Sono ammesse tre forme. Sostituisci `PORT` con un numero da 1 a 65535:

- `http://127.0.0.1:PORT`
- `http://localhost:PORT`
- `http://[::1]:PORT`

Ometti qualsiasi percorso, come `/v1`, e la barra finale: il resto lo aggiunge Modelshot. Un indirizzo su un altro computer o su Internet viene rifiutato, e così anche `https`. In quel caso un messaggio che comincia con **L’indirizzo del server deve essere http://** mostra un esempio corretto.

Per verificare l’indirizzo, scegli **Carica modelli**. Se compare un elenco, il server risponde. Vedi [Elenco dei modelli](#model-list).

L’indirizzo appartiene al suo provider. Se scegli un altro provider, esce dal modulo e ricompare quando torni a quello.

| Valore predefinito | Valori ammessi | Conservato da Ricorda scelte | Registrato nello snapshot |
| --- | --- | --- | --- |
| L’indirizzo predefinito | Un indirizzo su questo computer | Sì | Solo se ne scrivi uno |

Nel terminale, usa `modelshot snapshot --endpoint URL`.

### Max token di output

Il numero massimo di token di output per ogni risposta. Una risposta che raggiunge il limite viene troncata.

Un token è una parola o una parte di parola. In inglese corrisponde a circa quattro lettere, quindi 512 token sono circa 2.000 lettere. La maggior parte delle risposte qui è molto più breve.

Una risposta che raggiunge il limite riceve lo stato **Troncata**. Modelshot conserva il testo ma non lo valuta.

Se vedi quello stato, aumenta il limite. Succede spesso con i modelli che ragionano prima di rispondere, perché molti provider contano come output anche il ragionamento nascosto. Un modello di questo tipo può consumare tutto il limite e non restituire testo. In quel caso prova con 4.096.

Un limite più alto aumenta anche il costo massimo di un’esecuzione. La pagina di verifica mostra il limite moltiplicato per il numero di richieste come **token di output al massimo**.

I pulsanti cambiano il valore a passi di 128.

| Valore predefinito | Valori ammessi | Conservato da Ricorda scelte | Registrato nello snapshot |
| --- | --- | --- | --- |
| 512 | Da 1 a 32.768 | Sì | Sì |

Nel terminale, usa `modelshot snapshot --max-output-tokens 2048`.

### Nuovi tentativi

Quante volte al massimo una richiesta viene ripetuta dopo un errore temporaneo. Una risposta sbagliata non dà mai luogo a un nuovo tentativo.

Un nuovo tentativo segue una connessione persa, un timeout, una risposta che segnala troppe richieste o un errore interno del server. Il primo aspetta mezzo secondo, il secondo un secondo e il terzo due secondi. Se il provider chiede una pausa più lunga, Modelshot la rispetta. Una pausa di oltre 30 secondi, o più lunga del [timeout](#timeout), termina invece l’esecuzione.

Usa 1 o 2 se la connessione o il provider presenta errori occasionali. Lascia 0 se preferisci una risposta mancante a una seconda richiesta. Il risultato mostra quanti nuovi tentativi sono stati fatti.

> Una richiesta non riuscita può comunque essere addebitata, e così anche ogni nuovo tentativo.

Anche i nuovi tentativi contano per [Max richieste](#max-requests).

Dopo tre errori identici di seguito, contando tutte le domande, l’esecuzione si arresta e le altre domande ricevono lo stato **Non inviata**. Contano anche i nuovi tentativi. Una risposta non valida, un rifiuto o una risposta troncata non contano. Quando è già arrivata una risposta, non conta nemmeno una domanda troppo lunga per il modello o per la memoria del tuo computer. Con 2 o 3 nuovi tentativi, basta una sola domanda che continua a fallire allo stesso modo per terminare l’esecuzione.

Un valore in [Arresta dopo costo comunicato (USD)](#stop-after-reported-usd) disattiva i nuovi tentativi.

| Valore predefinito | Valori ammessi | Conservato da Ricorda scelte | Registrato nello snapshot |
| --- | --- | --- | --- |
| 0 | Da 0 a 3 | No | Sì |

Nel terminale, usa `modelshot snapshot --retries 2`.

### Timeout

Quanti secondi attendere ogni risposta. Una risposta che supera il timeout viene registrata come mancante, non come sbagliata.

Il campo si chiama **Timeout (s)**. Modelshot richiede l’intera risposta in un unico blocco, quindi di solito i dati cominciano ad arrivare solo quando la risposta è completa. Se allo scadere del tempo non è arrivato nulla, o se i dati cominciano ad arrivare e poi si interrompono per lo stesso tempo, lo stato è **Timeout**. Anche un provider può segnalare un proprio timeout.

Aumentalo per un modello locale lento o per un modello che ragiona a lungo prima di rispondere. Se diverse risposte hanno lo stato **Timeout**, prova con 300. Un modello sul tuo computer può richiedere più tempo anche per la prima domanda, durante il caricamento.

Con un timeout lungo, un’esecuzione con una connessione interrotta dura di più. Dopo tre timeout di seguito l’esecuzione si arresta.

Un provider può completare e addebitare una risposta che non aspetti più.

I pulsanti cambiano il valore a passi di 10.

| Valore predefinito | Valori ammessi | Conservato da Ricorda scelte | Registrato nello snapshot |
| --- | --- | --- | --- |
| 90 | Da 1 a 900 secondi | No | Sì |

Nel terminale, usa `modelshot snapshot --timeout-seconds 180`.

### Temperatura

Regola la casualità dell’output del modello. Valori bassi producono risposte più uniformi, valori alti risposte più varie.

Se lasci vuoto il campo, compare **Predefinito**, Modelshot non invia la temperatura e decide il provider. È l’impostazione adatta per valutare il modello come viene usato di solito.

Scrivi `0` per ridurre al minimo la variazione delle risposte. Non è una garanzia: molti modelli possono rispondere in modo diverso anche con 0.

Alcuni modelli non accettano una temperatura. In quel caso le richieste non riescono, con lo stato **Errore del provider**. Modelshot non cambia mai il valore di sua iniziativa per evitarlo. Svuota il campo e ripeti l’esecuzione.

Mantieni lo stesso valore per gli snapshot da confrontare. Una temperatura diversa può cambiare il punteggio senza che il modello sia cambiato.

Scrivi i decimali con la virgola o con il punto, come in `0.7` o `0,7`. Un valore che non si può usare mostra uno di questi messaggi:

- **La temperatura deve essere un numero da 0 a 2.**
- **La temperatura deve essere compresa tra 0 e 2.**
- **Anthropic accetta una temperatura compresa tra 0 e 1.**

| Valore predefinito | Valori ammessi | Conservato da Ricorda scelte | Registrato nello snapshot |
| --- | --- | --- | --- |
| Predefinito, non inviata | Da 0 a 2, con Anthropic da 0 a 1 | No | Sì |

Nel terminale, usa `modelshot snapshot --temperature 0`.

### Top p

Limita la scelta ai token più probabili la cui probabilità complessiva raggiunge questo valore. Il valore 1 non applica restrizioni.

A ogni passo un modello ha un elenco di possibili parole successive, ognuna con una probabilità. Con `0.9` sceglie solo tra le parole più probabili che insieme arrivano al 90%.

Se lasci vuoto il campo, compare **Predefinito**, Modelshot non invia il valore e decide il provider.

Per influire sulla variabilità delle risposte, cambia la [temperatura](#temperature) o questo valore, ma non entrambi. Altrimenti non puoi sapere quale dei due ha avuto effetto. Alcuni modelli rifiutano uno dei due, o entrambi insieme, e in quel caso le richieste non riescono.

Mantieni lo stesso valore per gli snapshot da confrontare.

Scrivi i decimali con la virgola o con il punto. Un valore che non si può usare mostra **Top p deve essere un numero da 0 a 1.** oppure **Il valore top p deve essere compreso tra 0 e 1.**

| Valore predefinito | Valori ammessi | Conservato da Ricorda scelte | Registrato nello snapshot |
| --- | --- | --- | --- |
| Predefinito, non inviato | Da 0 a 1 | No | Sì |

Nel terminale, usa `modelshot snapshot --top-p 0.9`.

### Sforzo di ragionamento

Stabilisce quanto ragionano, prima di rispondere, i modelli che lo supportano. Valori più alti richiedono più tempo e di solito consumano più token a pagamento.

Il campo compare solo per **OpenAI**, **OpenRouter** e **Server locale**. Agli altri provider Modelshot non invia lo sforzo di ragionamento, anche se nel modulo c’è ancora un valore precedente o se un [profilo di impostazioni](#settings-profiles) ne contiene uno.

- **Predefinito** non invia nulla, e decide il provider.
- **minimal**, **low**, **medium**, **high** e **xhigh** richiedono un ragionamento via via maggiore.

Non tutti i modelli supportano questa impostazione, né tutti e cinque i valori. Se il modello non la supporta, il provider può rifiutare la richiesta o ignorare l’impostazione. Modelshot non può rilevare se è stata ignorata.

Il ragionamento nascosto può contare per il [limite di token di output](#output-token-cap). Se aumenti lo sforzo e alcune risposte diventano **Troncata**, aumenta quel limite. Se diventano **Timeout**, aumenta il [timeout](#timeout).

Due snapshot con uno sforzo diverso mostrano l’effetto dell’impostazione insieme a un eventuale cambiamento del modello. Per seguire un modello, mantienilo uguale.

| Valore predefinito | Valori ammessi | Conservato da Ricorda scelte | Registrato nello snapshot |
| --- | --- | --- | --- |
| Predefinito, non inviato | Predefinito o uno dei cinque livelli | No | Sì |

Nel terminale, usa `modelshot snapshot --reasoning-effort low`.

### Prompt di sistema

Un’istruzione inviata al modello con ogni domanda, per esempio un ruolo o una regola. Usala per testare un modello nelle condizioni della tua applicazione.

Lascialo vuoto per testare il modello senza istruzioni. Compilalo se la tua applicazione invia sempre la stessa istruzione e vuoi sapere come si comporta il modello in quel caso.

Un’istruzione può abbassare i punteggi senza che dipenda dal modello. Le domande richiedono formati precisi, per esempio solo un numero. Se il testo dice “spiega sempre la tua risposta”, risposte corrette possono non rispettare il formato richiesto.

Il testo viene inviato con ogni domanda e ogni volta si aggiunge ai token di input. Un’istruzione di 400 lettere aggiunge circa 100 token a ogni richiesta.

> Il testo completo viene salvato in ogni snapshot, ed è leggibile da chiunque riceva il file. Non inserirvi password, chiavi o dati privati.

La pagina di verifica lo riporta in **Prompt di sistema incluso**.

Un prompt di sistema viene inviato solo al provider per cui l’hai scritto. Se scegli un altro provider, il testo esce dal modulo, e una riga dice, per esempio, **Il prompt di sistema era per Anthropic. A OpenAI non viene inviato.** Scegli **Invialo anche qui** se l’altro provider può riceverlo. Se torni al primo provider, il testo ricompare.

Per conservare un prompt di sistema per esecuzioni successive, includilo in un [profilo di impostazioni](#settings-profiles).

Un testo troppo lungo mostra **Il prompt di sistema supera 16 KiB.** Un testo che contiene quella che sembra una chiave API viene rifiutato, perché il prompt viene inviato e salvato con lo snapshot.

| Valore predefinito | Valori ammessi | Conservato da Ricorda scelte | Registrato nello snapshot |
| --- | --- | --- | --- |
| Vuoto | Fino a 16 KiB, circa 16.000 lettere | No | Sì |

Nel terminale, usa `modelshot snapshot --system TEXT`, oppure `--system-file FILE` per un testo più lungo.

### Ricorda scelte

Salva le scelte principali di questo modulo come predefinite per i nuovi snapshot. Le chiavi API e le autorizzazioni non vengono mai salvate.

| Salvate | Non salvate |
| --- | --- |
| Provider e ID del modello | Difficoltà e seed |
| Dimensione del benchmark e domande aggiuntive | Nuovi tentativi e timeout |
| Prove per domanda | Temperatura, top p e sforzo di ragionamento |
| Max token di output | Prompt di sistema e profilo di impostazioni scelto |
| Indirizzo del server, per un server locale | Max richieste e soglia di spesa |

Un messaggio conferma il salvataggio: **Salvati modello, indirizzo del server, benchmark, domande aggiuntive, prove e limite di token. Le chiavi e le autorizzazioni non vengono mai salvate.**

L’ID del modello non deve essere vuoto. Altrimenti compare **Inserisci il nome di un modello prima di salvare queste impostazioni predefinite.** e non viene salvato nulla. **Impossibile salvare le impostazioni predefinite:** è seguito dal motivo, per esempio un disco pieno o un’autorizzazione mancante.

Per conservare più modelli, o impostazioni come la temperatura, usa [Modelli salvati](#saved-models) e [Profili di impostazioni](#settings-profiles). Una chiave API viene conservata solo con la sua casella. Vedi [Salvataggio della chiave API](#remember-a-key).

Le scelte vengono salvate nel file `preferences.json` della [cartella dei dati](#data-folder). La riga di comando usa lo stesso file.

Il pulsante è in fondo a **Impostazioni avanzate**. Non è disponibile quando usi un tuo benchmark, in un nuovo test o in una pianificazione, e finché il file delle preferenze è danneggiato. Vedi [Preferenze danneggiate](#damaged-preferences).

Nel terminale, `modelshot config --provider PROVIDER --model MODEL` le salva, e `modelshot config` le mostra.

### Domande dell’esecuzione

I benchmark integrati verificano sei abilità, e ogni domanda ha una sola risposta nota. Metà delle domande si ripete in ogni nuovo test, l’altra metà è nuova.

Quelle che si ripetono si chiamano **Ripetute**. Restano uguali parola per parola, quindi ogni risposta si può confrontare con quella precedente. Le altre si chiamano **Nuove**. Mostrano se un risultato vale anche per domande che non erano nello snapshot precedente. Il pannello accanto al modulo le rappresenta come caselle piene e vuote.

Le sei abilità si alternano:

- **Iteratori in Rust** chiede che cosa stampano poche righe di un programma.
- **Ragionamento con interi** chiede un calcolo. Al livello 3 si chiama **Flusso di magazzino** e segue le scorte di un magazzino per otto giorni.
- **Precedenze** chiede l’ordine di alcune lettere in base a degli indizi.
- **Vincoli JSON** chiede di filtrare e ordinare un elenco e di restituirlo in un formato preciso.
- **Ricerca in due passaggi** chiede di trovare un valore in un testo lungo, passando per una seconda tabella.
- **Regolamento immaginario** chiede di applicare a un caso delle regole inventate.

I numeri, i testi e le regole sono generati, quindi la conoscenza di fatti reali non aiuta.

Prima vengono poste tutte le domande ripetute, poi tutte quelle nuove. Modelshot invia una domanda alla volta e attende la risposta. Ogni richiesta contiene una sola domanda. Il modello non vede le altre domande né le sue risposte precedenti.

**Rivedi domande** apre l’elenco. Per un provider cloud o un server locale con un benchmark integrato si trova nella pagina di verifica, in **Dettagli della richiesta e domande**. La prima riga riassume il piano, per esempio **12 domande · livelli di difficoltà 1/2/3 · 6 ripetute (2/2/2) · 6 nuove (2/2/2) · 12 prove previste**. I numeri tra parentesi contano le domande dei livelli 1, 2 e 3.

Sotto compare ogni domanda con il suo nome, come `replay-001`, la sua abilità e il testo completo. **Mostra tutto il testo**, o un pulsante che indica il numero di righe, ne espande una lunga, e **Mostra meno** la riduce. Il testo mostrato è esattamente quello che verrà inviato. Se cambi il modulo, le domande possono cambiare. Le risposte attese non vengono mostrate.

Per una pianificazione l’elenco si chiama **Dettagli del benchmark**. Dice **Le domande ripetute restano uguali. Le domande nuove vengono scelte al momento dell’esecuzione.** Con un benchmark integrato mostra solo le domande ripetute. Con un tuo benchmark mostra tutte le varianti che un’esecuzione può porre.

Le domande di un tuo benchmark sono quelle contenute nel suo file. Vedi [Varianti delle domande](#question-versions).

Nel terminale, `modelshot snapshot --dry-run --show-questions` le stampa e non invia nulla.

### Dati inviati ai provider

Mostra la destinazione dei prompt prima di qualsiasi invio. La destinazione dipende solo dal provider selezionato.

Il modulo divide i provider in due gruppi. Quelli in **Cloud** sono servizi online e ognuno **può addebitare costi sul tuo account**. Quelli in **Su questo computer** non richiedono una chiave API. Il pannello accanto al modulo indica la destinazione per la tua scelta:

| Testo del pannello | Provider | Chi riceve le domande |
| --- | --- | --- |
| **Tutto resta su questo computer** | Simulazione | Nessuno. Le risposte sono prestabilite. Non viene inviato né addebitato nulla. |
| **Raccogli tu le risposte** | Importazione manuale | Chi le riceve da te. Modelshot non invia nulla. Quello che incolli in una chat va al servizio che la gestisce. |
| **Destinazione: server su questo computer** | Ollama, Server locale | Solo quel server. Potrebbe inoltrare il testo su Internet, per esempio se offre modelli cloud. Modelshot non può rilevarlo, quindi usa un server di cui ti fidi. |
| **Destinazione: Anthropic**, o il nome di un altro provider cloud | Cloud | Quell’azienda, tramite una connessione cifrata al suo indirizzo fisso. OpenRouter inoltra le domande a un altro host. |

Ogni richiesta a un modello contiene:

- l’ID del modello e il testo di una domanda
- il [prompt di sistema](#system-prompt), se ne hai inserito uno
- il limite di token di output, e temperatura, top p o sforzo di ragionamento se li hai impostati
- la [chiave API](#api-key), solo per i provider cloud e solo per il provider a cui appartiene

Le risposte attese, le regole di valutazione, i test nascosti e i seed non vengono mai inviati al modello in esame. Se in seguito avvii un [giudice IA](#ai-judge), quel secondo modello riceve una risposta a testo libero con la domanda, la risposta attesa e le regole. Nessun server di Modelshot riceve le domande, le risposte o le chiavi di un’esecuzione.

Altre richieste non contengono domande:

- **Carica modelli** chiede a un provider o a un server locale l’elenco dei suoi modelli. A un provider cloud invia la tua chiave. Vedi [Elenco dei modelli](#model-list).
- Per **OpenRouter**, Modelshot può chiedere una seconda volta il costo di una richiesta.
- Per **Ollama**, chiede l’elenco dei modelli installati prima e dopo una domanda. All’inizio di un’esecuzione, e dopo una domanda o una risposta che non ci stava, chiede anche il contesto del modello caricato.
- Il [Marketplace](#marketplace-page) carica il suo elenco pubblico, e un benchmark quando lo leggi o lo scarichi da lì. Queste richieste non contengono chiavi.
- Con un [account nel marketplace](#marketplace-account), ciò che pubblichi, valuti, scrivi o segnali viene inviato lì quando premi il pulsante di invio. Un benchmark pubblicato è pubblico con tutte le sue domande e risposte.

Nel terminale, aggiungi `--dry-run` a `modelshot snapshot` e leggi la riga che comincia con `Goes to`. Non viene inviato nulla.

### Esecuzione del codice

Esegue in un container isolato i programmi scritti dal modello, per valutarli. Se l’esecuzione del codice è disattivata, i programmi vengono salvati senza una valutazione.

Solo la domanda aggiuntiva **Programma in Rust** richiede programmi di questo tipo. Vedi [Domande aggiuntive](#extra-tasks). La casella è accanto al modulo per **Simulazione**, se il benchmark contiene quella domanda, e sempre per **Importazione manuale**, perché un foglio risposte può contenere programmi. Per gli altri provider, e per ogni pianificazione, si trova nella pagina di verifica se il benchmark contiene quella domanda.

La casella **Esegui i programmi in Rust solo con limiti Docker verificati** è vuota a ogni avvio. La spunta viene rimossa quando lasci la pagina, quando cambi un limite o la chiave e quando avvii un’esecuzione. Non viene mai salvata.

Un programma scritto da un modello può contenere qualsiasi cosa, quindi Modelshot non ne esegue mai uno direttamente sul computer. Richiede Docker, un programma separato che esegue software in container isolati dai tuoi file. Per prepararlo:

1. Installa Docker su questo computer, con i container Linux. Un Docker su un altro computer viene rifiutato.
2. Scarica l’unica immagine accettata da Modelshot. Un’immagine è il contenuto già pronto di un container. Modelshot non la scarica mai da solo.
3. Verifica il risultato con `modelshot sandbox`. Il comando indica l’immagine e poi `Docker is ready`, oppure `no Rust program can run here` con il motivo.

```sh
digest=996ea1f6b13cbc7c6af06cca5e109a178aadc9717bfcd58ca64240f9bbc15e7c
docker pull rust@sha256:$digest
modelshot sandbox
```

Queste righe valgono per un terminale in Linux o macOS. In Windows, scrivi il digest direttamente dopo `sha256:`.

Ogni programma ha il proprio container, senza rete e senza accesso ai tuoi file. Può usare un processore, 768 MiB di memoria, 15 secondi per la compilazione e 3 secondi per l’esecuzione.

- Un programma che non si compila, che termina con un errore o che stampa più di 16 KiB non ottiene punti.
- Un programma che supera il tempo massimo non riceve una valutazione. La risposta mostra **Tempo massimo della sandbox superato. Nessun punteggio di correttezza.**
- Se la casella era vuota, il programma viene salvato senza una valutazione. La risposta mostra **In questa esecuzione non era consentito eseguire codice, quindi questo programma è stato salvato ma non eseguito.**
- Se Docker non era pronto o ha avuto un errore, manca ugualmente una valutazione. La risposta mostra **La sandbox non era disponibile o ha avuto un errore, quindi questo programma non ha un punteggio. La diagnostica indica il motivo.**

**Test e diagnostica** sotto la risposta contiene i dettagli. Se Docker non era pronto, elenca i requisiti mancanti. Per un programma eseguito, contiene tutti i test. In quel caso Modelshot esegue il programma ancora una volta con input piccoli, per trovare un esempio semplice di un errore. Questo non cambia il punteggio. Se l’output o i messaggi superano 16 KiB, viene salvato solo l’inizio, e una riga lo indica.

Decidi prima dell’esecuzione. Un programma salvato senza essere stato eseguito non si può eseguire in seguito. Può ancora valutarlo solo una persona. Vedi [Valuta una risposta](#review-an-answer).

> Un container non è una barriera perfetta. Condivide il kernel del sistema con gli altri programmi, e questa protezione non ha una certificazione indipendente. In caso di dubbio, lascia vuota la casella.

Nel terminale, `modelshot sandbox` indica se qui si possono eseguire programmi, e `modelshot snapshot --execute-code` li esegue per un solo snapshot.

### Importazione manuale

Valuta le risposte raccolte fuori da Modelshot, per esempio in una chat. Modelshot esporta le domande in un file e importa il file compilato.

1. Scegli **Importazione manuale** e un benchmark. **Rapido** significa 12 risposte da raccogliere.
2. Scegli **Prepara foglio risposte…** e salva il file. La finestra di dialogo si apre nella cartella `exports` e propone il nome `answers.json`, o il primo libero, come `answers-2.json`. Accanto viene creato un secondo file, `answers.json.private.json`.
3. Apri `answers.json` in un editor di testo. Invia al modello un `prompt` alla volta, preferibilmente ognuno in una nuova chat, così le risposte precedenti non aiutano.
4. Inserisci ogni risposta al posto di `null`, tra virgolette doppie. Salva il file.
5. Torna al modulo, scegli **Importazione manuale**, inserisci un **Nome del modello** e scegli **Importa risposte…**. Seleziona `answers.json`.

Esempio di voce compilata:

```json
{
  "task": "replay-001",
  "attempt": 1,
  "prompt": "The question, already filled in",
  "answer": "First line\nSecond \"quoted\" line"
}
```

Scrivi un a capo come `\n`, le virgolette doppie come `\"` e una barra rovesciata come `\\`. Lascia `null` dove non hai una risposta: riceve lo stato **Mancante** e nessuna valutazione. Le virgolette vuote contano come una risposta e vengono valutate come sbagliate.

Non cambiare nient’altro nel file, né l’ordine né le domande. La lunghezza massima di una risposta è 32 KiB.

> Il file che termina con `.private.json` contiene le risposte attese. Tienilo nella stessa cartella del foglio, e non darlo mai al modello né a chi risponde.

Le domande provengono da questi due file, non da ciò che mostra il modulo al momento dell’importazione. Se il foglio contiene un programma da valutare, spunta la casella corrispondente prima dell’importazione. Vedi [Esecuzione del codice](#code-execution).

Messaggi possibili:

- **Foglio risposte salvato. Tieni il file abbinato .private.json su questo computer e condividi solo i singoli prompt.** Il foglio è pronto.
- **esiste già. Scegli un nuovo nome per conservare l’originale.** Non è stato scritto nulla.
- **ha una domanda, un prompt o una prova che non corrispondono, oppure una risposta di oltre 32 KiB.** L’inizio della frase indica la voce da correggere.
- **JSON non valido o tipo di campo imprevisto** e un numero di riga indicano un errore di sintassi, spesso una virgoletta doppia mancante o un a capo non scritto come `\n`.
- **Serve il file** e un nome che termina con `.private.json` significano che il secondo file non è nella stessa cartella del foglio.
- **il file privato nella stessa cartella non sono abbinati** significa che i due file provengono da fogli diversi. Usa i due che sono stati salvati insieme.
- **il numero di voci è 11 invece di 12** significa che una voce è stata rimossa o aggiunta.

Modelshot non può verificare chi ha dato le risposte. Per ripetere uno snapshot di questo tipo, scegli **Ripeti il test** e prepara lì un foglio. Una pianificazione non può farlo.

Nel terminale, `modelshot prepare --out FILE` scrive il foglio, e `modelshot import FILE --model NAME` lo legge.

## Verifica ed esecuzione

### Verifica delle richieste

Mostra il numero massimo di richieste e di token prima di un’esecuzione. Nessuna domanda viene inviata finché non avvii l’esecuzione.

Si apre con **Rivedi snapshot** o **Rivedi pianificazione**. La pagina compare per i provider cloud e i server locali, e per ogni pianificazione. Un singolo snapshot di una simulazione e l’[importazione manuale](#manual-import) partono senza questa pagina. In alto compare la nota **Ancora nessuna domanda inviata**. **Indietro** torna al modulo con tutti i dati inseriti.

Sotto il modello e il suo provider sono indicate tre quantità. Con **Rapido** sono:

- **12 richieste al massimo** è il numero di domande moltiplicato per le prove. Ogni nuovo tentativo consentito aggiunge ancora lo stesso numero, quindi con 1 nuovo tentativo sono 24. [Max richieste](#max-requests) può ridurlo.
- **6.144 token di output al massimo** è quel numero moltiplicato per il [limite di token di output](#output-token-cap). La maggior parte delle risposte è molto più breve.
- **token di input** è una stima di ciò che viene inviato, con il prompt di sistema e tutti i nuovi tentativi possibili. Conta un token per ogni cifra o segno, uno ogni sei lettere di una parola e uno ogni due lettere di un codice. Il numero reale è spesso un po’ più basso. La differenza è maggiore per il codice e per le lingue diverse dall’inglese. Un limite di richieste non riduce questo numero.

Una pianificazione mostra il numero di esecuzioni, le richieste di tutte le esecuzioni insieme e i token di output di una sola esecuzione. L’input stimato di un’esecuzione è in **Dettagli della richiesta e domande**. Una pianificazione simulata mostra **0 richieste**, perché non viene inviato nulla.

Modelshot non mostra un prezzo, perché non conosce le tariffe dei provider. Per una stima approssimativa del costo massimo, cerca presso il provider i prezzi dell’input e dell’output. Moltiplica ogni quantità di token per il suo prezzo e somma i due risultati. Per una pianificazione, moltiplica la somma per il numero di esecuzioni.

Altri elementi della pagina:

- **Destinazione** è l’indirizzo di un server locale.
- **Limiti** contiene [Max richieste](#max-requests) e, per OpenRouter, [Arresta dopo costo comunicato (USD)](#stop-after-reported-usd). Qui puoi cambiarli entrambi.
- **Prompt di sistema incluso** mostra l’istruzione per intero. La riga compare solo se ne hai scritta una.
- **Dettagli della richiesta e domande** mostra le impostazioni e tutte le domande. Vedi [Dettagli della richiesta](#request-details).

Il pannello accanto dipende dal provider:

- **Autorizza** è per i provider cloud. Chiede la chiave e il consenso. Vedi [Autorizzazione dell’esecuzione](#authorize-a-run).
- **Tutto pronto** è per i server locali e le simulazioni. Indica dove vanno le domande. Per un server locale dice anche **Il server locale non indica alcun costo.** Modelshot non può rilevare se quel server inoltra le domande a un servizio a pagamento.
- **Esecuzione del codice** compare se il benchmark contiene programmi. Vedi [Esecuzione del codice](#code-execution).

**Crea snapshot** avvia l’esecuzione, e **Avvia pianificazione** avvia una pianificazione. Se un riquadro rosso segnala un problema, il pannello dice **Correggi il problema accanto a questo pannello per continuare.** Correggi il limite in questa pagina, oppure scegli **Indietro** e correggi il modulo.

Nel terminale, aggiungi `--dry-run` a `modelshot snapshot`, `modelshot recheck` o `modelshot watch` per stampare la verifica senza inviare nulla.

### Max richieste

Il numero massimo di richieste in un’esecuzione, compresi i nuovi tentativi. Non è un limite di spesa, perché il costo di ogni richiesta varia.

Il campo si trova nella pagina di verifica, in **Limiti**. Se lo lasci vuoto vengono poste tutte le domande, e il campo mostra **Piano completo**.

Per una prima prova scrivi un numero piccolo. Con `2`, Modelshot invia due richieste, sufficienti per verificare la chiave, il modello e le impostazioni. Le altre domande hanno lo stato **Limite raggiunto**, e lo snapshot riceve l’etichetta **Incompleto**.

Se il numero è troppo piccolo per tutto il piano, un riquadro rosso indica fin dove arriva, per esempio **INCOMPLETO · Al massimo 2/12 domande (2 ripetute + 0 nuove), 2/12 prove. I nuovi tentativi consumano richieste. Un limite di richieste non limita il costo.** Puoi comunque avviare. Le domande ripetute, che tornano in ogni nuovo test, vengono poste per prime.

Ogni [nuovo tentativo](#retries) conta come una richiesta, quindi un’esecuzione può raggiungere il limite anche senza quel riquadro. In una pianificazione il numero vale per ciascuna esecuzione e non per tutte le esecuzioni insieme.

Un nuovo test e una pianificazione partono dal numero dello snapshot che ripetono. Dopo una prova, quindi, svuota il campo. Anche un [profilo di impostazioni](#settings-profiles) può contenere il numero. Una modifica nella pagina di verifica annulla il consenso.

Un valore non valido mostra **Il numero massimo di richieste deve essere un intero positivo.** oppure **Il limite di richieste deve essere almeno 1.**

| Valore predefinito | Valori ammessi | Conservato da Ricorda scelte | Registrato nello snapshot |
| --- | --- | --- | --- |
| Vuoto, il piano completo | Un numero intero a partire da 1 | No | Sì |

Nel terminale, usa `modelshot snapshot --max-requests 20`.

### Arresta dopo costo comunicato (USD)

Arresta l’esecuzione quando i costi comunicati da OpenRouter raggiungono questo importo in dollari USA. L’ultima richiesta può superarlo, quindi non è un limite garantito.

Il campo si trova nella pagina di verifica, in **Limiti**. È disponibile solo per **OpenRouter**, perché nessun altro provider comunica un costo per ogni richiesta.

Modelshot somma i costi dopo ogni risposta. Con `0.50` si arresta prima della domanda successiva quando sono stati comunicati 0,50 USD o più. Le domande rimanenti hanno lo stato **Limite raggiunto**.

L’esecuzione si arresta anche se manca un costo, o se OpenRouter indica che un altro tuo account ne paga una parte. Modelshot non stima gli importi. Una richiesta non riuscita non ha un costo comunicato, quindi un solo errore termina l’esecuzione. In quel caso un importo più alto non serve.

Un importo qui disattiva i [nuovi tentativi](#retries).

In una pianificazione l’importo vale per tutte le esecuzioni insieme, e la pagina dice **La soglia in USD vale per l’intera pianificazione.** Ogni esecuzione parte con l’importo lasciato dalle precedenti.

Un nuovo test parte dall’importo dello snapshot che ripete. Se quello proviene da una pianificazione, è l’importo residuo con cui era partita la sua esecuzione, che può essere molto piccolo. In quel caso la pagina dice **Questo importo proviene dallo snapshot di riferimento. In una pianificazione è l’importo residuo per la sua ultima esecuzione.** Verifica l’importo prima di avviare.

> Per un limite certo, impostane uno anche nell’account presso il provider.

Scrivi i centesimi con la virgola o con il punto, come in `0.05`. Un importo come `1.500` viene rifiutato, perché può avere due significati. Un valore non valido mostra **La soglia di spesa deve essere un importo positivo in USD, per esempio 0,05.** oppure **La soglia di spesa deve essere superiore a zero USD.** Una modifica annulla il consenso.

| Valore predefinito | Valori ammessi | Conservato da Ricorda scelte | Registrato nello snapshot |
| --- | --- | --- | --- |
| Vuoto, nessun arresto | Più di 0, con al massimo 18 decimali | No | Sì, come **Soglia di spesa** |

Nel terminale, usa `modelshot snapshot --stop-at 0.50`.

### Dettagli della richiesta

Elenca le impostazioni delle richieste, i limiti e tutte le domande dell’esecuzione.

Apri la riga **Dettagli della richiesta e domande** nella pagina di verifica:

- **Input** è la dimensione stimata di tutto ciò che può essere inviato, in token, con il prompt di sistema e tutti i nuovi tentativi possibili. La stima esclude il testo che un provider aggiunge intorno a ogni domanda.
- **Limiti** mostra il [timeout](#timeout), i [nuovi tentativi](#retries) e il limite di richieste.
- **Soglia di spesa** mostra l’importo a cui si arresta l’esecuzione, se ne hai impostato uno. L’importo viene verificato dopo ogni risposta.
- **Temperatura**, **Top p** e **Sforzo di ragionamento** compaiono se li hai impostati.
- **Limite di output** è il [limite di token di output](#output-token-cap).
- **Strumenti** dice **Disattivati**. Il modello non può usare Modelshot per cercare sul web o eseguire programmi.
- **Non impostate** elenca le impostazioni che non vengono inviate. Le decide il provider, che può cambiarle in seguito.

Per cambiare un’impostazione, scegli **Indietro**. In questa pagina si possono cambiare solo i valori in **Limiti**.

**Rivedi domande** mostra ogni domanda per intero. In una pianificazione si chiama **Dettagli del benchmark** e mostra solo ciò che è noto prima dell’esecuzione. Per un benchmark integrato sono le domande ripetute, perché le altre vengono generate a ogni esecuzione. Per un tuo benchmark sono tutte le varianti delle sue domande. Vedi [Domande dell’esecuzione](#questions-in-a-run).

Le stesse impostazioni vengono salvate insieme alle risposte. Vedi [Modello e configurazione](#model-and-configuration).

Nel terminale, `modelshot snapshot --dry-run --show-questions` le stampa.

### Autorizzazione dell’esecuzione

Il consenso a inviare le domande a un provider cloud e a pagare le risposte. È richiesto per ogni esecuzione o pianificazione e non viene mai salvato.

Il pannello **Autorizza** nella pagina di verifica richiede due cose:

1. Una chiave in **Chiave API**. Se per questo provider ne hai già scritta o salvata una, o se è impostata nell’ambiente, viene usata quella. La riga sotto il campo indica di quale chiave si tratta. Vedi [Chiave API](#api-key).
2. Una spunta a **Autorizzo l’invio di questi prompt e il pagamento di questa esecuzione.** Per una pianificazione il testo è **Autorizzo l’invio dei prompt e il pagamento di tutte le esecuzioni di questa pianificazione.** Un solo consenso vale allora per tutte le sue esecuzioni.

Il pulsante resta grigio finché manca una delle due. La riga sotto indica quale: **Manca ancora una chiave API.**, **Manca ancora la tua autorizzazione.** oppure **Mancano ancora una chiave API e la tua autorizzazione.**

La spunta viene rimossa quando cambi un limite o la chiave, o quando lasci la pagina. Aggiungila per ultima.

Una nota indica che cosa si sa del costo:

- Per Anthropic, OpenAI e Google Gemini comincia con **Spesa esatta non disponibile.** Questi provider non comunicano un costo per ogni richiesta, quindi controlla la pagina di fatturazione del tuo account.
- OpenRouter comunica un costo per ogni richiesta. Alcuni costi possono mancare, e gli account collegati presso altre aziende possono fatturare a parte.

> Modelshot non può garantire quanto costerà un’esecuzione. Prima di avviarla, imposta un limite di spesa nell’account presso il provider.

Se è attiva una pianificazione con lo stesso provider, il pannello dice **La pianificazione in corso usa una propria copia della chiave con cui è stata avviata, finché non la arresti.** Un cambio di chiave in questa pagina non ha effetto su quella pianificazione.

I server locali e le simulazioni non richiedono né chiave né consenso.

Nel terminale, `modelshot snapshot --allow-remote` dà l’autorizzazione solo per quell’esecuzione. Dopo `modelshot watch` vale per l’intera pianificazione.

### Avanzamento dell’esecuzione

Mostra l’avanzamento dell’esecuzione in corso. Se la arresti, le risposte ricevute fino a quel momento vengono conservate.

La pagina mostra il provider, il modello, una casella per ogni risposta, **Risposta 5 di 12** e il tempo trascorso. Le domande vengono inviate una alla volta. La barra laterale e le scorciatoie sono sospese fino alla fine dell’esecuzione, tranne **Guida** e F1, che aprono questa guida accanto all’esecuzione, e il pulsante e la scorciatoia che riducono la barra laterale. Puoi ridurre a icona la finestra.

**Arresta dopo la richiesta** termina l’esecuzione. Una richiesta già in corso può comunque arrivare a termine, e la sua risposta viene salvata. Con un provider cloud può costare denaro. Se Modelshot è in attesa prima di un nuovo tentativo, l’attesa finisce subito e non viene inviato altro. Le domande non poste ricevono lo stato **Annullata**, e compare **Esecuzione arrestata. Le risposte arrivate sono salvate in questo snapshot.** Se non ne era arrivata nessuna, il messaggio è **Esecuzione arrestata prima dell’arrivo di una risposta. Nello snapshot tutte le domande risultano senza risposta.**

Se chiudi la finestra, Modelshot chiede prima conferma. **Chiudi** arresta l’esecuzione come questo pulsante, termina anche una pianificazione attiva e chiude la finestra quando le risposte sono salvate. Vedi [Chiusura di Modelshot](#closing-modelshot).

Un’esecuzione si arresta da sola:

- dopo tre errori uguali di seguito, se sono **Timeout**, **Limite del provider**, **Errore di rete** o **Errore del provider**. Conta anche ogni nuovo tentativo. Quando è già arrivata una risposta, una domanda troppo lunga non conta.
- quando il provider respinge la chiave, o quando una risposta la contiene
- quando il provider chiede una pausa di oltre 30 secondi, o più lunga del tuo timeout
- al limite di [Max richieste](#max-requests) o di [Arresta dopo costo comunicato (USD)](#stop-after-reported-usd)

In ogni caso lo snapshot viene salvato, e ogni domanda senza risposta ha uno stato che spiega il motivo. Vedi [Stati delle risposte](#response-statuses).

Al termine dell’esecuzione si apre il risultato. Dopo un nuovo test si apre il confronto con lo snapshot precedente. Se nessuna risposta è arrivata per intero, un messaggio rosso dice **Non è stato possibile valutare nessuna risposta.** con il motivo, per esempio **Il provider non ha accettato la chiave API (HTTP 401).** Termina con **I dati raccolti sono salvati in Snapshot.** Se alcune risposte sono arrivate prima dell’arresto, il messaggio comincia invece con il motivo, come **L’esecuzione si è arrestata dopo errori precedenti**, e indica quante richieste non sono state inviate. Vedi [Richieste non riuscite](#requests-fail).

Con un provider cloud o un server locale, ogni risposta viene scritta subito in un file. Se manca la corrente, o se alla fine non è possibile salvare lo snapshot, puoi recuperare le risposte arrivate fino a quel momento. Vedi [File interrotti, danneggiati e duplicati](#interrupted-damaged-and-duplicate-files).

Un’esecuzione pianificata procede invece in background. Vedi [Pianificazione attiva](#active-schedule).

Nel terminale, ogni risposta stampa una riga, e Ctrl e C arrestano l’esecuzione dopo la richiesta in corso.

## Nuovi test e pianificazione

### Ripeti il test

Ripete le domande di uno snapshot salvato e confronta le risposte.

1. Apri uno snapshot e scegli **Ripeti il test** in alto.
2. Verifica **Modello da interrogare**. Di solito resta invariato.
3. Scegli **Rivedi snapshot** e continua come per un nuovo snapshot. Un provider cloud richiede di nuovo la chiave e il consenso. Una simulazione parte subito con **Crea snapshot**.
4. Al termine dell’esecuzione si apre il confronto. Vedi [Confronta due snapshot](#compare-two-snapshots).

Le [domande ripetute](#glossary) tornano parola per parola. Le domande nuove cambiano, e nessuna di loro era nello snapshot che ripeti. Un benchmark con domande fisse le ripete tutte.

La pagina **Ripeti il test** contiene:

- **Domande da ripetere** indica lo snapshot, con l’ora e le etichette **Incompleto** e **Simulato**.
- **Modello da interrogare** dice **Lo stesso modello dello snapshot di riferimento.** oppure **Non è il modello dello snapshot di riferimento. Il risultato confronterà due modelli.** Lo snapshot di riferimento è quello che ripeti. La riga indica anche se il suo prompt di sistema è escluso.
- **Cambia modello** permette di porre le stesse domande a un altro modello. Per un provider cloud, lì sotto si trova il campo **Chiave API**. Se scegli un altro provider, il nome del modello, l’[indirizzo del server](#server-address) e il [prompt di sistema](#system-prompt) dello snapshot precedente non vengono ripresi. Per usare il prompt anche con l’altro provider, scegli **Invialo anche qui**.
- **Impostazioni avanzate** parte dalle impostazioni dello snapshot precedente, compreso il prompt di sistema. Lasciale invariate se vuoi osservare i cambiamenti del modello e non quelli delle impostazioni. **Seed domande nuove** determina le domande nuove. Vedi [Seed](#seed).

La [pagina di verifica](#review-requests) riprende i limiti dello snapshot precedente, compreso un valore basso in [Max richieste](#max-requests) rimasto da una prova. Non puoi cambiare il benchmark, le domande aggiuntive, la difficoltà né il numero di prove, perché i due snapshot non sarebbero più confrontabili.

Al termine dell’esecuzione cambia lo snapshot di riferimento. Quello che hai ripetuto viene impostato come [riferimento](#baseline), anche se hai arrestato l’esecuzione in anticipo o se nessuna risposta è arrivata per intero. Un esempio o un file di un’altra cartella fa da riferimento solo finché non chiudi Modelshot. Se lasci questa pagina prima dell’esecuzione, con **Creane uno nuovo** o aprendo un’altra pagina, torna il riferimento precedente. Il modulo per un nuovo snapshot resta come l’avevi lasciato.

Se scegli **Ripeti il test** in un confronto, viene ripetuto lo snapshot **Ultimo**. Per misurare ogni volta rispetto allo stesso riferimento, apri quello snapshot e ripeti il test da lì.

**Una simulazione non può essere confrontata con un’esecuzione reale.** compare se combini le due cose. Puoi comunque avviare l’esecuzione, ma senza ottenere un confronto.

Per uno snapshot creato con l’[importazione manuale](#manual-import) ottieni un nuovo foglio risposte invece di un’esecuzione. Per i file della prima versione di Modelshot **Ripeti il test** non è disponibile.

Un solo nuovo test con un punteggio più basso non dimostra che il modello sia cambiato. Vedi [Avvertenze](#caveats).

Nel terminale, `modelshot recheck SNAPSHOT` ripete uno snapshot. Sono validi anche i nomi `latest` e `baseline`.

### Pianificazione

Ripete uno snapshot a intervalli regolari, per esempio una volta al giorno per una settimana. Modelshot deve restare aperto finché la pianificazione è attiva.

Una pianificazione è utile per un modello da cui dipendi, perché rileva una variazione senza che tu debba ricordarti di controllare. Apri **Pianificazione** nella barra laterale, oppure premi Ctrl e 3.

Se non è impostato un riferimento, la pagina mostra **Snapshot da ripetere**. Scegline uno dall’elenco, che contiene i 12 snapshot più recenti. Lo snapshot scelto viene impostato come [riferimento](#baseline). Per uno meno recente, impostalo prima come riferimento nella [pagina Snapshot](#snapshots-page). **Scegli file…** prende uno snapshot da un’altra cartella, che fa da riferimento finché non chiudi Modelshot. La stessa sezione compare se lo snapshot di riferimento proviene dalla prima versione di Modelshot, perché non si può ripetere. Senza snapshot salvati compare **Crea prima uno snapshot**.

Poi compila **Pianifica nuovi test** dall’alto verso il basso:

- **Domande da ripetere** mostra lo snapshot di riferimento. **Scegline un altro** riapre l’elenco, e **Mantieni quello attuale** lo chiude.
- **Modello da interrogare** e **Cambia modello** funzionano come in un [nuovo test](#recheck).
- **Tempi** ha tre opzioni: [Intervallo](#interval), [Numero di esecuzioni](#number-of-runs) e [Prima esecuzione](#first-run).
- **Impostazioni avanzate** contiene le impostazioni delle richieste, per i provider cloud e i server locali. Partono da quelle dello snapshot di riferimento.
- **Dettagli del benchmark** mostra le domande per una simulazione o per un tuo benchmark. Negli altri casi si trova nella pagina di verifica.

Il pannello conta le domande e mostra il piano, per esempio **7 esecuzioni, una ogni giorno** e **Prima esecuzione tra 1 giorno, ultima tra 7 giorni.** Scegli **Rivedi pianificazione**, verifica le quantità e scegli **Avvia pianificazione**. Per un provider cloud, un solo consenso e una sola chiave valgono per l’intera pianificazione. La pianificazione tiene in memoria una propria copia della chiave finché non si arresta. Se apri un’altra pagina prima dell’avvio, il modello e le impostazioni tornano a quelli dello snapshot di riferimento.

Ogni esecuzione ripete le domande ripetute e ne genera di nuove che non erano nell’esecuzione precedente. Viene salvata come qualsiasi altro snapshot. Lo snapshot di riferimento resta lo stesso, quindi puoi confrontarlo con ogni esecuzione.

Una pianificazione non può combinare risposte simulate e reali. In quel caso la pagina indica il motivo:

- **Lo snapshot di riferimento è una simulazione. Crea prima uno snapshot con il provider OpenAI, poi pianificalo.** Il nome è quello del tuo provider. **Crea questo snapshot** apre il modulo corrispondente, con il modello scelto.
- **Lo snapshot di riferimento ha risposte reali. Una simulazione non può ripeterlo.** Scegli un modello reale, oppure un altro snapshot da ripetere.

**Le importazioni manuali non si possono pianificare. Scegli un altro provider.** compare per l’[importazione manuale](#manual-import).

> Una pianificazione non continua dopo la chiusura dell’app. Modelshot non installa processi in background, non si avvia da solo e non impedisce la sospensione del computer. Disattiva la sospensione automatica se un’esecuzione deve essere puntuale.

Se una pianificazione è terminata mentre eri in un’altra pagina, questa pagina ne indica l’esito, finché non chiudi il messaggio o ne avvii un’altra. Vedi [Pianificazione attiva](#active-schedule).

Per ripetere uno snapshot senza la finestra, la riga di comando ha un comando simile. Vedi [Comandi per creare e ripetere snapshot](#capture-and-repeat-commands).

Nel terminale, `modelshot watch SNAPSHOT --every 6h` mantiene la pianificazione finché il comando è in funzione.

### Intervallo

Il tempo tra l’inizio di un’esecuzione pianificata e l’inizio della successiva. Intervalli più brevi inviano più richieste.

L’opzione si chiama **Ogni**. Scegli **Ora**, **6 ore**, **Giorno** o **Settimana**, oppure scrivi nel campo accanto un numero intero seguito, senza spazio, da una di queste lettere:

- `s` per i secondi
- `m` per i minuti
- `h` per le ore
- `d` per i giorni, nell’app anche g
- `w` per le settimane

Per esempio, `30m` significa ogni 30 minuti e `2d` ogni due giorni. `1.5h` non funziona, `90m` sì.

Per un modello a pagamento, un giorno è un buon punto di partenza. Con un’esecuzione ogni ora le richieste sono 24 volte tante.

Se un’esecuzione dura più dell’intervallo, gli orari mancati vengono saltati e non recuperati. L’esecuzione successiva parte al primo orario regolare. Due esecuzioni non si sovrappongono mai.

Mentre il computer è in sospensione non parte nessuna esecuzione. Se in quel periodo ne era prevista una, parte circa mezzo minuto dopo la riattivazione. Le altre mancate vengono saltate, e quelle successive mantengono l’orario previsto. Un’esecuzione prevista mentre un’altra era in corso viene saltata, anche se nel frattempo il computer era in sospensione. La pagina [Pianificazione](#active-schedule) mostra quando parte la prossima.

Un valore non valido mostra **Inserisci un intervallo tra 1 secondo e 365 giorni, ad esempio 30m, 6h o 7g.** Il pulsante resta grigio, e la riga sotto dice **Correggi l’intervallo per continuare.**

| Valore predefinito | Valori ammessi | Conservato da Ricorda scelte | Registrato nello snapshot |
| --- | --- | --- | --- |
| `24h` | Da 1 secondo a 365 giorni | No | No |

Nel terminale, usa `modelshot watch SNAPSHOT --every 6h`, con `s`, `m`, `h`, `d` o `w` dopo il numero.

### Numero di esecuzioni

Quanti snapshot crea la pianificazione prima di terminare. Determina il numero massimo di richieste che possono essere addebitate.

L’opzione si chiama **Esecuzioni**. La prima esecuzione è inclusa, anche con **Avvia subito**. Il pannello mostra un punto per ogni esecuzione, fino a 12, e un numero come **+18** per le altre.

Con **Ogni** su **Giorno** e 7 esecuzioni, la pianificazione dura una settimana. Con **Rapido** sono 7 volte 12, quindi 84 richieste al massimo senza nuovi tentativi. La pagina di verifica mostra questo totale prima dell’avvio.

Ogni pianificazione ha una fine. Per continuare dopo l’ultima esecuzione, avviane un’altra.

Bastano poche esecuzioni per vedere quanto varia il punteggio quando nulla è cambiato. Senza questo dato non puoi giudicare un calo successivo.

Dopo l’ultima esecuzione compare **Pianificazione completata. Le 7 esecuzioni sono salvate in Snapshot.** Questo non significa che tutte le risposte siano state valutate. Controlla se nell’elenco compare l’etichetta **Incompleto**.

| Valore predefinito | Valori ammessi | Conservato da Ricorda scelte | Registrato nello snapshot |
| --- | --- | --- | --- |
| 7 | Da 1 a 100.000 | No | No |

Nel terminale, usa `modelshot watch SNAPSHOT --every 6h --runs 7`.

### Prima esecuzione

Avvia la prima esecuzione subito o dopo un intervallo. In entrambi i casi la prima esecuzione è inclusa nel numero di esecuzioni.

- Se spunti **Avvia subito**, la prima esecuzione comincia quando scegli **Avvia pianificazione**. Usa questa opzione se lo snapshot di riferimento non è recente, o per verificare subito la connessione.
- Altrimenti la prima esecuzione comincia dopo un intervallo. Con **Ogni** su **Giorno** è il giorno dopo alla stessa ora. È la scelta adatta se hai appena creato lo snapshot di riferimento.

Il pannello mostra il risultato. Con 7 esecuzioni, una ogni giorno, dice **Prima esecuzione ora, ultima tra 6 giorni.** oppure **Prima esecuzione tra 1 giorno, ultima tra 7 giorni.**

Non è possibile indicare un’ora del giorno. Per un’esecuzione ogni mattina alle nove, avvia la pianificazione alle nove.

| Valore predefinito | Valori ammessi | Conservato da Ricorda scelte | Registrato nello snapshot |
| --- | --- | --- | --- |
| Disattivato | Attivato o disattivato | No | No |

Nel terminale, `modelshot watch SNAPSHOT --every 6h --start-now` comincia subito.

### Pianificazione attiva

Mostra l’ora di inizio della prossima esecuzione e il numero di esecuzioni avviate. Mentre la pianificazione è attiva puoi usare il resto dell’app.

Mentre è impostata una pianificazione, la pagina **Pianificazione** ha l’etichetta **Attiva** e mostra:

- **Prossima esecuzione**, per esempio **tra 5 h 59 min**, oppure **In corso** e **Risposta 4 di 12** durante un’esecuzione
- una fila di punti per le prime 12 esecuzioni, pieni per quelle già avviate
- il conteggio, per esempio **2 di 7 esecuzioni avviate, una ogni 6 ore**
- **Modello**, cioè il provider e il modello
- **Confronto con**, cioè lo snapshot ripetuto dall’esecuzione in corso o dalla prossima: all’inizio quello di riferimento, poi quello dell’esecuzione precedente
- **Chiave API**, se la pianificazione tiene una copia della chiave
- **Soglia di spesa**, cioè l’importo rimasto, se hai impostato [Arresta dopo costo comunicato (USD)](#stop-after-reported-usd)

Nella barra laterale, la parola accanto a **Pianificazione** indica lo stato da ogni pagina. **Attiva** significa che la pianificazione attende la prossima esecuzione. Un conteggio come **3/12** significa che è in corso un’esecuzione e che sono arrivate 3 risposte su 12. **Arresto** significa che hai arrestato la pianificazione e che l’ultima richiesta è ancora in corso. Se la barra laterale mostra solo le icone, al posto della parola c’è un punto.

I risultati vengono salvati in **Snapshot** e la pagina aperta non cambia. Per vedere le differenze, aprine uno e scegli **Confronta**. Viene confrontato con lo snapshot di riferimento.

**Arresta pianificazione** la termina in qualsiasi momento. Un’esecuzione in corso termina dopo la richiesta attuale, e le sue risposte vengono salvate in **Snapshot**. Per modificare una pianificazione, arrestala e avviane una nuova. Può essercene solo una alla volta.

Tra due esecuzioni puoi creare altri snapshot. Se uno è ancora in corso quando è prevista un’esecuzione pianificata, questa attende. Se ne avvii uno durante un’esecuzione pianificata, compare soltanto **Un’esecuzione è già in corso.** Se la tua esecuzione non riesce o viene arrestata, la pianificazione continua.

Se chiudi Modelshot, l’app chiede **Chiudere Modelshot?** e indica che cosa termina, per esempio il numero di esecuzioni rimaste. **Tieni aperto** torna indietro, e **Chiudi** termina la pianificazione. Se è in corso un’esecuzione, la finestra resta aperta finché le risposte arrivate non sono salvate, poi si chiude. Vedi [Chiusura di Modelshot](#closing-modelshot). La finestra si può ridurre a icona.

La pianificazione può anche terminare da sola. Il messaggio compare nella pagina **Pianificazione** e in quella aperta in quel momento.

- **Pianificazione completata. Le 7 esecuzioni sono salvate in Snapshot.** Tutte le esecuzioni sono state effettuate.
- **La pianificazione si è arrestata.** Si è verificato un problema, descritto dal resto del messaggio.

| Dopo “La pianificazione si è arrestata” | Significato |
| --- | --- |
| **I costi comunicati dal provider hanno raggiunto la soglia di spesa della sessione.** | L’importo in dollari USA è esaurito. |
| **Il provider non ha comunicato l’intero costo dell’ultima esecuzione, quindi la soglia di spesa non può funzionare.** | Mancava un costo, oppure un altro account ne paga una parte. Controlla il costo nell’account prima di ricominciare. |
| **La creazione dello snapshot non è riuscita o si è arrestata in anticipo. Verifica gli stati delle risposte e l’indirizzo del server prima di ricominciare.** | Nessuna risposta è arrivata completa, alcune domande non sono state inviate, oppure una risposta conteneva la chiave API ed è stata scartata. |
| **Non è stato possibile valutare nessuna risposta.** | L’intera esecuzione non è riuscita. Segue il motivo, per esempio una chiave respinta. |

Dopo gli ultimi due messaggi, apri lo snapshot più recente e controlla gli [stati](#response-statuses) delle risposte. Vedi anche [Richieste non riuscite](#requests-fail). Le domande escluse a causa di [Max richieste](#max-requests) non terminano una pianificazione.

Nel terminale, una riga indica quando è prevista la prossima esecuzione, e Ctrl e C terminano la pianificazione.

## Risultati

### Pagina dei risultati

Mostra i punteggi di uno snapshot o il confronto tra due, con accesso a ogni risposta.

Uno [snapshot](#glossary) è la registrazione salvata di un’esecuzione. Questa pagina si apre al termine di un’esecuzione che hai avviato, o quando apri uno snapshot. Se dice **Nessuno snapshot aperto**, scegli **Mostra snapshot** e selezionane uno.

In alto nella pagina:

- Il nome del modello, il provider e l’ora. L’ora è in UTC, quindi può essere diversa da quella del tuo orologio. Passa il puntatore sul nome per vederlo per intero.
- **Simulato** indica risposte prestabilite. **Incompleto** indica un’esecuzione con risposte mancanti o non valutate. **Recuperato** indica un’esecuzione ricomposta dopo un’interruzione, con tutte le valutazioni. Vedi [Etichette Simulato e Incompleto](#simulated-and-partial-tags).
- **Ripeti il test** apre il modulo per porre di nuovo le stesse domande. Vedi [Ripeti il test](#recheck).
- **Condividi** crea un’immagine per un post. Vedi [Condividi un’immagine](#share-an-image).
- **Esporta report** salva il risultato in un unico file. Vedi [Esporta report](#export-a-report).
- Il segnalibro imposta questo snapshot come [riferimento](#baseline). Se lo è già, sceglierlo non cambia nulla. Il riferimento si rimuove nella [pagina Snapshot](#snapshots-page).
- **Questo snapshot** e **Confronta** passano da uno a due snapshot e viceversa. Vedi [Confronta due snapshot](#compare-two-snapshots).

Sotto ci sono tre schede. Quando non stai scrivendo, premi `1`, `2` o `3` per passare dall’una all’altra.

- **Panoramica** contiene il risultato principale, i punteggi e una mappa di tutte le risposte.
- **Risposte** contiene i dati su cui si basa il risultato. Il numero accanto conta tutte le risposte, oppure quelle cambiate in un confronto. Vedi [Risposte](#answers).
- **Dettagli** contiene i dati e le impostazioni registrati. In un confronto si chiama **Analisi** e contiene i numeri di ogni categoria.

La prima riga di **Panoramica** è il risultato, per esempio **3 risposte su 12 sono sotto il punteggio pieno** oppure **Tutte e 12 le risposte hanno ottenuto il punteggio pieno**. Punteggio pieno significa tutti i punti. La riga conta solo le risposte con una valutazione. **Nessuna risposta ha ancora un punteggio** significa che nulla è stato valutato. **2 risposte da giudicare** significa che alcune risposte a testo libero richiedono una [valutazione](#review-an-answer). Il pulsante accanto alla riga, come **Vedi 3 risposte**, **Vedi 2 risposte non valutate** o **Giudica 2 risposte**, apre quelle da leggere per prime.

Sotto ci sono i due punteggi, quello delle [domande ripetute](#replay-score) e quello delle [domande nuove](#fresh-score), poi **Questa esecuzione** e la [mappa delle risposte](#answer-map).

**Questa esecuzione** indica il **Benchmark**, il numero di **Domande** e la **Spesa**. Per le esecuzioni simulate la spesa è **Nessuna, simulazione**. Solo OpenRouter comunica quanto è costata una richiesta. Con qualsiasi altro provider cloud compare **Spesa esatta non disponibile**. Questo non significa che l’esecuzione sia stata gratuita, quindi controlla il tuo account presso il provider. Con un server su questo computer compare **Il server locale non indica alcun costo**.

In un confronto, al posto di **Questa esecuzione** c’è [Test esatto](#interpreting-score-changes), e la pagina aggiunge le [Avvertenze](#caveats). **Ripeti il test** e il segnalibro si riferiscono allora all’ultimo snapshot.

Uno snapshot della prima versione di Modelshot non ha schede. Mostra le risposte e i **Dati del file** in un’unica pagina. Puoi leggerlo ed esportarlo, ma non ripeterlo.

Nel terminale, `modelshot inspect SNAPSHOT` mostra uno snapshot e `modelshot compare BASELINE LATEST` ne confronta due.

### Confronta due snapshot

Confronta due snapshot dello stesso benchmark. Uno fa da riferimento, e l’ultimo snapshot viene confrontato con quello.

Il modo più sicuro è [ripetere il test](#recheck). Le domande ripetute vengono poste di nuovo parola per parola, e se ne aggiungono di nuove. Il confronto si apre al termine dell’esecuzione. Se nessuna risposta è arrivata per intero, si apre solo il nuovo snapshot.

Per confrontare due snapshot già salvati:

1. Scegli **Confronta** nella [pagina Snapshot](#snapshots-page), oppure il selettore **Confronta** in un risultato aperto.
2. In **Riferimento**, apri l’elenco e scegli lo snapshot precedente. Questo lo imposta anche come riferimento.
3. In **Ultimo**, scegli quello più recente.

Ogni elenco comincia dallo snapshot più recente. Una riga indica il modello, il benchmark e l’ora, perché si possono confrontare solo due esecuzioni con le stesse domande. Due snapshot dello stesso secondo mostrano anche l’inizio dell’ID. Un campo dice **Seleziona uno snapshot salvato** finché non è scelto nulla, e un elenco vuoto dice **Ancora nessuno snapshot salvato.** Quando è impostato un riferimento, il simbolo **Confronta con il riferimento** in qualsiasi altra riga della pagina Snapshot apre subito il confronto.

Per cambiare in seguito uno dei due snapshot, scegli il titolo del confronto, che ha una piccola freccia accanto al nome del modello. I due elenchi si aprono sotto il titolo e si chiudono dopo la scelta, o quando fai clic altrove.

I pulsanti con la cartella, **Scegli file del riferimento…** e **Scegli file dell’ultimo snapshot…**, aprono un file che si trova altrove. Un file scelto come riferimento resta impostato solo finché non chiudi l’app.

La prima riga del confronto conta le domande ripetute, per esempio **2 domande ripetute su 6 hanno un punteggio più basso**. Se almeno una domanda ha un punteggio più basso, questa riga indica quelle, anche quando altre hanno un punteggio più alto. La riga successiva riporta il resto. Indica anche quante risposte sono escluse, perché attendono il tuo [giudizio](#review-an-answer), hanno perso la valutazione o sono state valutate in modo diverso da prima. Il pulsante apre le risposte cambiate. **Nessun punteggio confrontabile per le domande ripetute** significa che nessuna domanda ripetuta è stata valutata allo stesso modo in entrambi gli snapshot. **Le stesse risposte, valutate di nuovo** significa che uno snapshot è una copia dell’altro, rivalutata offline, da una persona o da un giudice. In quel caso il modello ha risposto una volta sola, quindi un punteggio diverso non dice nulla sul modello.

Un riquadro ambra segnala: **Le due selezioni corrispondono allo stesso snapshot.** oppure **Valutazione incompleta. Punteggi e variazioni si basano solo sulle risposte valutate in entrambe le esecuzioni. Le risposte mancanti possono falsarli.**

Puoi confrontare modelli e impostazioni diversi, ma le domande devono essere le stesse e poste allo stesso modo. Altrimenti compare **Questi snapshot non si possono abbinare, perché non contengono le stesse domande poste allo stesso modo.** Una tabella indica per ogni elemento **Uguale** o **Diverso**:

| Elemento | Che cosa deve coincidere |
| --- | --- |
| **Risposte** | Entrambe simulate o entrambe reali. |
| **Benchmark** | Dimensione, livello, domande aggiuntive, file di benchmark e generatore. |
| **Seed domande ripetute** | Il numero che ha determinato le domande ripetute. |
| **Numero di prove** | Quante volte è stata posta ogni domanda. |
| **Regole di valutazione** | La versione delle regole. |

Il generatore è la parte di Modelshot che scrive le domande integrate. Due testi in **Benchmark** possono sembrare uguali ed essere comunque diversi, per esempio nelle domande aggiuntive.

Nei file salvati una differenza di questo tipo non si può correggere. Apri uno dei due snapshot e scegli **Ripeti il test**. Vedi [Snapshot non confrontabili](#two-snapshots-cannot-be-compared).

Se la tabella non compare, uno dei file proviene dalla prima versione di Modelshot. Non si può confrontare con uno più recente, quindi crea un nuovo snapshot da cui partire. Per due file della prima versione, **Esporta report** salva il confronto in un file.

Nel terminale, usa `modelshot compare BASELINE LATEST`, per esempio `modelshot compare baseline latest`.

### Punteggio delle domande ripetute

Il punteggio medio delle domande che ogni nuovo test ripete parola per parola. È quello da confrontare nel tempo, perché ogni risposta è abbinata a una risposta precedente alla stessa domanda.

Il punteggio si calcola così:

- Una risposta ottiene una parte dei suoi punti. Con 3 punti su 4 ottiene il 75%.
- Una domanda posta più volte ottiene la media delle prove valutate.
- Il punteggio è la media di tutte le domande con una valutazione. Ogni domanda ha lo stesso peso.

Se un’esecuzione è incompleta, prima viene il conteggio e poi il punteggio: **4/6 valutate** in caratteri grandi e sotto, in ambra, **100,0% sulle risposte valutate**. La barra rappresenta allora solo la quota di risposte con una valutazione, e una linea tratteggiata indica il resto. **Nessun punteggio senza una risposta valutata** significa che non c’è nulla di cui calcolare la media. Vedi [Risposte valutate](#graded-coverage).

Un confronto tra due esecuzioni complete mostra anche:

- la variazione in punti percentuali, abbreviata in **pp**, con il segno più o meno. Da 100,0% a 64,0% è meno 36,0 pp.
- un simbolo: una freccia in basso per un punteggio più basso, una freccia in alto per uno più alto, un segno di uguale se è invariato
- il punteggio precedente, per esempio **Prima: 100,0%**, e una barra da 0 a 100% con un segno in quel punto. La parte persa è colorata di rosso, quella guadagnata di verde.

Se in una delle due esecuzioni manca qualche valutazione, in caratteri grandi compare la variazione. Sotto ci sono il punteggio prima e dopo e il numero di domande su cui si basano entrambi, per esempio **sulle 5 domande valutate allo stesso modo in entrambe le esecuzioni**. Se ogni domanda è stata posta più volte, la riga conta le prove. Ogni risposta valutata in una sola delle due esecuzioni resta esclusa. Se il punteggio di ogni singola esecuzione è diverso, lo indica **Tutte le risposte valutate:**. Per il confronto vale la prima coppia di valori.

Allo stesso modo resta esclusa una risposta valutata con un metodo diverso da prima, per esempio da una persona invece che dal controllo automatico.

In un benchmark piccolo il punteggio varia a grandi passi. Con sei domande ripetute, una domanda persa vale circa 17 punti. Leggi [Come interpretare le differenze di punteggio](#interpreting-score-changes) prima di fidarti di una differenza.

Nel terminale lo stampano `modelshot inspect SNAPSHOT` e `modelshot compare BASELINE LATEST`, sempre con il numero di risposte valutate.

### Punteggio delle domande nuove

Il punteggio medio delle domande generate o scelte da capo per ogni esecuzione. Mostra se un risultato vale anche per domande che non erano nello snapshot precedente.

Le domande nuove seguono gli stessi schemi di quelle ripetute, con numeri e parole diversi. In un benchmark che proviene da un file sono altre varianti delle sue domande. Il punteggio si calcola e si presenta come il [punteggio delle domande ripetute](#replay-score), anche quando mancano risposte.

Leggi i due punteggi insieme. Se calano entrambi, il calo non è limitato alle domande ripetute. Se ne cala uno solo, la causa può trovarsi in poche domande particolari, quindi leggi prima quelle risposte.

Le domande nuove di due esecuzioni sono di norma diverse, quindi per nessuna risposta ce n’è una corrispondente nell’altro snapshot. Il confronto usa invece gruppi della stessa categoria, abilità e livello, e dà più peso ai gruppi più grandi. Esclude un gruppo senza risposte valutate da una delle due parti, o valutato con metodi diversi. Se alcuni gruppi sono esclusi, compare **sulle abilità valutate allo stesso modo in entrambe le esecuzioni**. Se non ne resta nessuno, compare un trattino con **Nessuna abilità è valutata allo stesso modo in entrambe le esecuzioni**.

Tieni presente che:

- Per le domande nuove non esiste un test esatto, e spesso manca l’intervallo di incertezza. Per calcolarlo servono almeno 12 domande valutate da ogni parte e due in ogni gruppo. **Rapido** non ne ha mai così tante, e **Standard** solo con un [livello](#difficulty) fisso. Una [domanda aggiuntiva](#extra-tasks) valutata elimina l’intervallo con qualsiasi dimensione, perché è un gruppo di una sola domanda.
- Se i due snapshot hanno per caso alcune domande nuove in comune, i valori descrivono le esecuzioni e nient’altro.
- Un benchmark con domande fisse non ha domande nuove, quindi questo punteggio manca.

Senza domande aggiuntive, **Rapido** ha 6 domande nuove, **Standard** ne ha 25 e **Approfondito** ne ha 50. Vedi [Dimensione del benchmark](#benchmark-size).

Nel terminale, si trova sotto il punteggio delle domande ripetute. `modelshot compare BASELINE LATEST --fresh` mostra anche le risposte alle domande nuove.

### Risposte valutate

La quota di risposte previste che hanno una valutazione. Le risposte mancanti e quelle non valutate sono escluse dal punteggio, quindi un punteggio alto con poche risposte valutate può trarre in inganno.

Accanto a ogni punteggio può comparire:

| Testo | Significato |
| --- | --- |
| **25/25 valutate** | Ogni risposta prevista ha una valutazione. |
| **4/6 valutate** in caratteri grandi | Due su sei non hanno una valutazione. Il punteggio delle altre quattro è indicato sotto. |
| **6/6 valutate in ogni esecuzione** | In un confronto: entrambe le esecuzioni sono complete. |
| **6/6 valutate prima, 4/6 dopo** | In un confronto: nell’ultimo snapshot mancano due valutazioni. |

I numeri contano le risposte. Una domanda con tre prove conta tre volte. Un segnale di avviso e il testo color ambra significano che manca almeno una valutazione, e lo snapshot ha l’etichetta **Incompleto**.

Un esempio: erano previste 12 risposte, 8 sono giuste e 4 non sono mai arrivate. Il punteggio sulle risposte valutate è 100%. Con tutte e 12 le risposte avrebbe potuto essere un valore qualsiasi tra 67% e 100%.

Una risposta può non avere una valutazione per tre motivi:

- Non è arrivata, o non per intero. Vedi [Stati delle risposte](#response-statuses).
- È una risposta a testo libero che nessuno ha ancora giudicato. Vedi [Valuta una risposta](#review-an-answer).
- È un programma che non è stato eseguito, o che ha superato il tempo massimo. Vedi [Esecuzione del codice](#code-execution).

Le domande senza risposta non vengono poste di nuovo in seguito. Elimina la causa e crea un nuovo snapshot. Gli snapshot incompleti restano fuori dalla [cronologia dei punteggi](#score-history).

Nel terminale, accanto a ogni punteggio c’è il numero di risposte valutate e previste. `modelshot inspect SNAPSHOT --only ungraded --list` elenca le risposte senza una valutazione.

### Risposte giuste nel formato sbagliato

Il numero di risposte con il contenuto giusto che hanno perso punti solo per il formato, per esempio un numero in grassetto quando la domanda chiede soltanto il numero. Il punteggio non cambia.

Modelshot riesamina ogni risposta che ha perso punti con **Testo identico** o **Campi JSON**. Trova la risposta finale in grassetto, in un blocco di codice, dopo **The answer is** o nell’ultima riga di una spiegazione, senza usare la risposta attesa. Solo dopo confronta le due.

| Riga sotto il punteggio | Significato |
| --- | --- |
| **Risposte giuste nel formato sbagliato: 3** | In tre casi la risposta finale è quella attesa. Nella mappa e nell’elenco compaiono come **Solo formato**. |
| **Risposte poco chiare: 1** | In un caso non si può stabilire con certezza quale sia la risposta finale, come in **42 or 43**, **not 42**, **42 milliseconds** o **I do not know**, oppure la fine dà un valore diverso dall’inizio. Non conta mai come giusta. Nell’elenco compare come **Poco chiara**. |

Una riga compare solo se c’è qualcosa da contare. Una [risposta breve](#grading) non viene riesaminata, perché la sua forma non costa punti.

In un confronto ogni riga mostra i numeri delle due esecuzioni. Se il punteggio scende mentre il primo numero sale, i punti persi possono dipendere dal formato e non dal contenuto. Leggi quelle risposte prima di trarre conclusioni.

Le risposte poco chiare vengono contate solo nel benchmark integrato e con **Campi JSON**. Lì, tutte le altre risposte che hanno perso punti danno un altro risultato. In un benchmark letto da un file, Modelshot non sa quale formato abbia un testo identico, quindi una risposta che non viene contata può essere sbagliata o poco chiara.

Nel terminale, `modelshot inspect SNAPSHOT` mostra i due numeri accanto ai punteggi, per esempio **25/25 graded, 3 format-only misses, 1 unclear**, per l’intera esecuzione e per ogni categoria. `--skills` li mostra per ogni abilità e `modelshot compare BASELINE LATEST` per le due esecuzioni.

### Come interpretare le differenze di punteggio

Riporta un test esatto e un intervallo al 95% per le domande ripetute. Un valore p piccolo indica che uno squilibrio simile è improbabile per solo effetto del caso, non che il modello sia cambiato.

I modelli possono rispondere in modo diverso anche con impostazioni identiche. La sezione **Test esatto** si trova accanto ai punteggi di un confronto e riguarda solo le domande ripetute.

Il test esatto è il test di McNemar. Conta le risposte passate dal punteggio pieno a uno inferiore o viceversa e calcola p: la probabilità di uno squilibrio almeno pari a quello osservato, in una direzione o nell’altra, se perdite e guadagni fossero ugualmente probabili. Con nove perse e nessuna guadagnata p è 0,0039 e compare come **0,39% (p = 0,0039).** Con due perse e nessuna guadagnata p è 0,5. Il punto sulla scala indica p.

| Esito | Significato |
| --- | --- |
| **Improbabile se nulla è cambiato** | p è pari o inferiore al 5%, a sinistra della linea tratteggiata **Soglia del 5%**. |
| **Non conclusivo** | Non si può escludere una variazione casuale. |
| **Nulla da verificare** | Nessuna risposta è passata dal punteggio pieno a uno inferiore o viceversa. |
| **Nessun test esatto** | Ogni domanda è stata posta più volte, nessuna è stata valutata allo stesso modo in entrambe le esecuzioni, oppure i due snapshot contengono le stesse risposte. |

Gli squilibri più piccoli sotto la soglia sono 6 a 0, 8 a 1 e 10 a 2. Con sei domande ripetute devono quindi cambiare tutte e sei nella stessa direzione. Usa **Standard** o **Approfondito** per rilevare variazioni più piccole.

L’**Intervallo di confidenza esplorativo al 95%** stima quanto la variazione media dipende dalle domande scelte. È un intervallo bootstrap basato su 4.000 ricampionamenti delle domande confrontate. Se l’intervallo è interamente sotto lo zero, quasi tutti i ricampionamenti mostrano un calo. Se include lo zero, la direzione è incerta. **Nessun intervallo di confidenza al 95%** indica il motivo: meno di 12 domande confrontate, oppure variazioni troppo simili tra loro.

**Improbabile se nulla è cambiato** non significa:

- Che il modello sia stato modificato. Anche le impostazioni, il carico del provider e l’instradamento delle richieste possono influire sulle risposte.
- Che p sia la probabilità che nulla sia cambiato.
- Che la variazione sia grande o permanente.

**Non conclusivo** non significa che nulla sia cambiato. Il benchmark può essere troppo piccolo per rilevare il cambiamento.

Domande dello stesso tipo possono fallire insieme, quindi il test può sovrastimare la forza dei dati. Con confronti ripetuti, fino a uno su 20 finisce sotto la soglia anche se nulla è cambiato.

Il test ignora le variazioni tra punteggi parziali, per esempio dal 75% al 50%. L’intervallo le include, quindi i due possono non concordare.

Nel terminale, `modelshot compare BASELINE LATEST` stampa lo stesso esito con p e i conteggi su cui si basa.

### Mappa delle risposte

Mostra ogni risposta come un segno, raggruppato per categoria. Seleziona un segno per aprire la risposta.

Il riquadro si chiama **Tutte le risposte**. Ogni riga è una categoria, e le colonne sono **Ripetute** e **Nuove**. Prima dei segni c’è il punteggio, in un confronto quello precedente e quello successivo. Nei confronti, un segno pieno indica una differenza rispetto allo snapshot di riferimento.

| Segno | Aspetto | Significato |
| --- | --- | --- |
| **Punteggio più basso** | Rosso pieno, freccia in basso | Meno punti che nello snapshot di riferimento. |
| **Punteggio più alto** | Verde pieno, freccia in alto | Più punti che nello snapshot di riferimento. |
| **Ha perso la valutazione** | Ambra pieno, trattino | Valutata nello snapshot di riferimento, ora no. |
| **Ora valutata** | Grigio pieno, più | Non valutata nello snapshot di riferimento, ora sì. |
| **Valutata in altro modo** | Grigio pieno, due frecce | Valutata in entrambe le esecuzioni, ma con un altro metodo, per esempio prima da una regola e ora da una persona. I due punteggi non vengono confrontati. |
| **Punteggio pieno** | Verde chiaro, segno di spunta | Tutti i punti. |
| **Sotto il punteggio pieno** | Rosso chiaro, X | Almeno un punto perso. |
| **Solo formato** | Contorno rosso, righe di testo | Contenuto giusto nella forma sbagliata. Perde comunque punti. |
| **Non valutata** | Contorno ambra tratteggiato, trattino | Nessun punteggio. Non conta come sbagliata. Ha questo aspetto anche una risposta a testo libero che attende il tuo [giudizio](#review-an-answer), persino se nello snapshot di riferimento aveva una valutazione. |
| **Punteggio invariato** | Grigio, segno di uguale | Si trova accanto a un punteggio, mai nella mappa. |

Con molte risposte i segni si rimpiccioliscono e perdono le icone. In quel caso un triangolo rivolto in basso indica un punteggio più basso, uno rivolto in alto un punteggio più alto, un cerchio pieno una valutazione persa, un anello una risposta ora valutata e un rombo una risposta valutata con un altro metodo. Un quadrato chiaro indica il punteggio pieno, uno con il contorno un punteggio inferiore. Un contorno con una linea all’interno indica un errore solo di formato, uno tratteggiato una risposta non valutata.

La riga sopra la mappa spiega i segni presenti e li conta, per esempio **2 con punteggio più basso** o **2 hanno perso la valutazione**. Gli errori solo di formato vi compaiono come **giuste ma con formato sbagliato**, le risposte con un altro metodo come **valutate in altro modo**.

Passa il puntatore su un segno per leggere l’ID della domanda, l’abilità e il punteggio. Sceglilo per leggere la risposta. Con la tastiera, premi Tab finché un segno della mappa non ha un contorno, spostati con i tasti freccia e premi Invio.

In un confronto:

- Una risposta a una domanda ripetuta con lo stesso punteggio di prima ha un segno chiaro o con contorno, che mostra quel punteggio.
- La colonna delle domande nuove mostra solo l’**ultima esecuzione**. Un segno di questa colonna si apre in **Questo snapshot**, perché non ha una risposta precedente.
- La mappa conta le risposte, mentre la prima riga della pagina conta le domande. I numeri sono diversi quando le domande hanno più prove, o quando una risposta è stata valutata con un metodo diverso da prima.

Nel terminale, `modelshot inspect SNAPSHOT --list` stampa una riga per ogni risposta.

### Avvertenze

Elenca le avvertenze per il confronto aperto. Un punteggio più basso può avere varie cause e non dimostra che il modello sia cambiato.

L’elenco si trova accanto alla mappa delle risposte, o sotto in una finestra stretta. Contiene le condizioni rilevate in questi due file, per esempio dati simulati, risposte escluse o domande nuove presenti in entrambe le esecuzioni. [Limiti di un confronto](#limits-of-a-comparison) spiega ogni riga.

Un’avvertenza vale sempre: **Un solo confronto non basta a stabilire un cambiamento duraturo di un modello. Ripeti il test per vedere se si conferma.**

Se le impostazioni sono diverse, l’elenco contiene una riga come **2 impostazioni sono diverse tra le due esecuzioni.** Seleziona **Vedi impostazioni** per aprirle nella scheda **Analisi**, sotto **Impostazioni diverse**.

Per esaminare un punteggio più basso:

1. Controlla le [risposte valutate](#graded-coverage). Le risposte mancanti possono modificare un punteggio.
2. Controlla le impostazioni diverse. Un limite di output più basso può troncare le risposte.
3. Leggi le risposte cambiate. Un errore di formato non equivale a una risposta sbagliata.
4. Controlla il [test esatto](#interpreting-score-changes).
5. Verifica se il punteggio delle [domande nuove](#fresh-score) è cambiato nella stessa direzione.
6. Ripeti il test in un altro momento.

Riporta l’osservazione, non una causa. “Nove domande ripetute su 25 hanno avuto un punteggio più basso in questa data con queste impostazioni” trova riscontro nei file. “Il modello è peggiorato” no.

Nel terminale, `modelshot compare BASELINE LATEST` stampa gli stessi avvisi.

### Risposte

Elenca le risposte accanto a quella selezionata. Usa i filtri, la ricerca e i tasti freccia per passare da una risposta all’altra.

I filtri si trovano sotto il campo di ricerca, ognuno con il numero di risposte:

| Filtro | Mostra |
| --- | --- |
| **Cambiate** | Solo in un confronto: le risposte con un altro punteggio, una valutazione ottenuta o persa, o un altro metodo di valutazione. |
| **Sotto il punteggio pieno** | Le risposte che hanno perso almeno un punto. |
| **Non valutate** | Le risposte senza un punteggio. |
| **Tutte** | Ogni risposta. |

**Sotto il punteggio pieno** e **Non valutate** compaiono solo se esistono risposte di quel tipo. L’elenco si apre con il primo filtro di questa tabella che ne contiene. Se ne scegli un altro, resta attivo finché non apri un altro snapshot.

Un confronto elenca solo le risposte alle domande ripetute, perché le domande nuove cambiano da un’esecuzione all’altra. Per leggere le risposte alle domande nuove, scegli **Questo snapshot**.

**Cerca risposte** cerca negli ID delle domande, nelle categorie e nelle abilità, non nel testo delle risposte. In un tuo benchmark trova anche le prime parole di una domanda, che nell’elenco sono il suo nome. Il testo della ricerca resta finché non lo cancelli, non apri un altro snapshot o non scegli una risposta in **Panoramica**. Se nell’elenco manca una risposta che ti aspetti, controlla prima questo campo. Quando non corrisponde nulla, compare **Nessuna risposta trovata** e puoi scegliere **Cancella ricerca**. Se è solo il filtro a nascondere i risultati, compare **Nessuna risposta trovata con questo filtro** e puoi scegliere **Cerca in tutte le risposte**.

Ogni riga mostra il segno, l’abilità, il punteggio o **Non valutata**, e l’ID della domanda. Se le domande sono state poste più volte, dopo l’ID è indicata la prova, per esempio **prova 2**, oppure **2/3** in un elenco stretto. Una piccola nota segnala le particolarità: il punteggio precedente, come **prima: 100,0%**, **Non più valutata**, **Ora valutata**, **Valutata in altro modo**, **Solo formato**, **Poco chiara**, **Da giudicare**, **Non valutata** o uno [stato della risposta](#response-statuses). **Da giudicare** indica una risposta a testo libero che attende la tua [valutazione](#review-an-answer).

Per spostarti nell’elenco:

- Premi Freccia giù o J per la risposta successiva, Freccia su o K per la precedente. Mentre scrivi nel campo di ricerca funzionano solo le frecce.
- Oppure usa i due pulsanti con la freccia sopra la risposta, **Risposta successiva** e **Risposta precedente**. Il testo accanto, come **3 di 12**, è la posizione nell’elenco.

Trascina la linea tra l’elenco e la risposta per dare più spazio all’uno o all’altra. Modelshot ricorda la larghezza. Un doppio clic sulla linea ripristina quella iniziale. Con la tastiera, premi Tab finché la linea non è evidenziata, poi Freccia sinistra o Freccia destra.

Nel terminale, `modelshot inspect SNAPSHOT --list` le elenca, con `--only below` o `--only ungraded` per una parte. `modelshot compare BASELINE LATEST --only changed` mostra quelle cambiate.

### Una risposta nel dettaglio

Mostra la domanda, la risposta attesa, la risposta del modello e il motivo di ogni punto perso.

Le prime righe indicano l’abilità, la categoria, l’ID della domanda e, se sono più di una, la prova. Sotto ci sono:

- **Domanda** è il testo inviato al modello.
- **Risposta attesa** è la risposta giusta già nota. Il modello non l’ha mai ricevuta. Il testo grigio sotto la spiega.
- **Risposta del modello** è ciò che è arrivato, esattamente com’è stato registrato. I segni usati dal modello per il grassetto, i titoli o il codice restano semplici caratteri e non diventano formattazione. Se la finestra è troppo stretta, una riga lunga continua in quella successiva. **Testo vuoto** significa che la risposta non conteneva caratteri.
- **Motivo del punteggio** elenca ogni regola con i suoi punti, per esempio **1/1 Testo identico**. Per un punto perso mostra anche che cosa era atteso e che cosa è stato trovato.

Puoi selezionare qualsiasi parte di questi testi, e il pulsante su ognuno lo copia per intero. Un testo di oltre 24 righe o di circa 3.200 lettere viene abbreviato finché non scegli **Mostra tutte e 40 le righe** o **Mostra tutto il testo**. **Mostra meno** lo abbrevia di nuovo.

Accanto a **Motivo del punteggio** è indicato chi ha valutato: **Controllo automatico**, **Valutazione umana** o **Giudice IA**. Vedi [Valutazione delle risposte](#grading).

In un confronto, **Prima** e **Dopo** sono affiancati con i rispettivi punteggi, o uno sotto l’altro se c’è poco spazio. Le righe diverse sono colorate e hanno una barra a sinistra, e le parole diverse hanno un colore più intenso. Il colore non influisce sul punteggio. Se non cambia nulla, compare **Le due risposte sono identiche, carattere per carattere.** Un cambiamento invisibile è segnalato con una riga propria: **Le parole sono identiche. Cambiano solo gli a capo, per esempio uno alla fine.**

Se non è arrivato nulla, compaiono **Nessuna risposta** e lo [stato](#response-statuses). Una risposta troncata o non confermata viene mostrata, ma **Nessun punteggio** indica che è esclusa. Per una risposta completa, **Nessun punteggio** riporta uno di questi motivi:

| Messaggio | Significato |
| --- | --- |
| **In attesa della valutazione di una persona o di un giudice IA.** | Una risposta a testo libero richiede una [valutazione](#review-an-answer). |
| **In questa esecuzione non era consentito eseguire codice, quindi questo programma è stato salvato ma non eseguito.** | La casella per l’[esecuzione del codice](#code-execution) non era spuntata. |
| **La sandbox non era disponibile o ha avuto un errore, quindi questo programma non ha un punteggio. La diagnostica indica il motivo.** | L’ambiente protetto per i programmi, che richiede Docker, non era pronto o ha avuto un errore. Vedi [Esecuzione del codice](#code-execution). |
| **Tempo massimo della sandbox superato. Nessun punteggio di correttezza.** | Il programma ha impiegato troppo tempo. |

Alcune parti sono chiuse. Scegli una riga per aprirle:

- **Altri 28 criteri hanno perso punti** e **3 criteri hanno ottenuto tutti i punti** abbreviano un lungo elenco di regole.
- **Metadati della risposta** contiene lo stato, il nome del modello, la versione e il numero di richiesta restituiti, il tempo in millisecondi, i token, i tentativi precedenti non riusciti e l’eventuale costo comunicato. I token sono le parti di testo che i provider contano. **sconosciuto** significa che il provider non ha fornito il dato.
- **Test e diagnostica** contiene i test di un programma. Sopra c’è il caso più semplice non riuscito, come **Caso minimo di errore osservato, con punteggio** o **Caso minimo di errore osservato, diagnostico**. I casi diagnostici sono test aggiuntivi che non cambiano mai il punteggio.
- **Valutazione originale e successive** contiene tutte le valutazioni precedenti.
- **Risposte del giudice inutilizzabili (valutazione invariata)** contiene le risposte di un [giudice IA](#ai-judge) che non è stato possibile usare.

Una risposta completa che attende una valutazione ha il pulsante **Giudica questa risposta**. In **Questo snapshot**, una già valutata ha **Valuta la risposta**. Vedi [Valuta una risposta](#review-an-answer).

Nel terminale la mostra `modelshot inspect SNAPSHOT --task ID`. `--text` stampa la domanda e le risposte così come sono state scritte, `--field answer` solo uno di questi testi.

### Stati delle risposte

L’esito di ogni richiesta e il motivo per cui una risposta può non avere una valutazione. Una richiesta non riuscita non viene mai valutata come risposta sbagliata.

| Stato | Che cosa è successo | Che cosa puoi fare |
| --- | --- | --- |
| **Completa** | La risposta è arrivata per intero. | Nulla. Se non ha una valutazione, vedi [Una risposta nel dettaglio](#evidence-for-one-answer). |
| **Mancante** | Nel foglio risposte mancava questa risposta. | Compilalo e importalo di nuovo. Vedi [Importazione manuale](#manual-import). |
| **Timeout** | La risposta ha impiegato troppo tempo. | Aumenta il [Timeout](#timeout). |
| **Limite del provider** | Hai inviato più richieste di quante il provider ne consenta in un certo periodo. | Aspetta, oppure aumenta [Nuovi tentativi](#retries). |
| **Errore di rete** | La richiesta non è riuscita per un problema di trasmissione. | Verifica la rete o il server locale. |
| **Errore del provider** | Il provider ha restituito un errore. | Leggi il codice, per esempio `HTTP 500`, in **Metadati della risposta**. |
| **Rifiuto di rispondere** | Il provider ha segnalato un rifiuto o un filtro. | Leggi il testo, se c’è. |
| **Troncata** | Tagliata al raggiungimento del limite di output, o della dimensione che il modello può gestire. | Aumenta [Max token di output](#output-token-cap). Se sono arrivati meno token di quel valore, il modello ha bisogno di un contesto più lungo. |
| **Limite raggiunto** | Non inviata. L’esecuzione ha raggiunto un limite che hai impostato. | Aumenta [Max richieste](#max-requests) o il [limite in USD](#stop-after-reported-usd). |
| **Annullata** | L’esecuzione è stata arrestata prima di questa domanda. | Lascia terminare la prossima esecuzione. |
| **Interrotta** | L’esecuzione è terminata prima che la risposta fosse salvata. | Esegui di nuovo. |
| **Non inviata** | L’esecuzione si è arrestata dopo errori precedenti. | Cerca la causa nelle risposte non riuscite prima di questa. |
| **Scartata** | La risposta conteneva la tua chiave API e non è stata conservata. | Verifica il server e il prompt di sistema. Valuta se creare una nuova chiave. |
| **Non confermata** | Un server locale non ha indicato che la risposta era completa. | Leggi il testo. Viene conservato, ma non valutato. |
| **Risposta non valida** | La risposta non aveva un testo utilizzabile o superava 32 KiB, circa 32.000 lettere. Oppure un provider cloud l’ha terminata in un modo che Modelshot non conosce. | Leggi il testo, se c’è. Verifica l’[indirizzo](#server-address) di un server locale. |

Un limite in USD arresta l’esecuzione anche dopo una richiesta il cui costo non è stato comunicato, o è stato addebitato a un account collegato. In quel caso un limite più alto non serve. Il messaggio al termine dell’esecuzione indica quale dei due casi si è verificato. Un account collegato è una tua chiave che hai inserito nel sito di OpenRouter.

Il dettaglio di una risposta, **Metadati della risposta** e [Dati del file](#record) usano un nome più lungo per quattro stati: **Saltata per il limite di richieste o la soglia di spesa**, **Non inviata dopo errori precedenti**, **Bloccata la ripetizione di una credenziale (risposta scartata)** e **Motivo di fine sconosciuto (completamento non confermato)**.

L’esecuzione si arresta dopo una chiave respinta, una risposta scartata o tre errori uguali di seguito. Contano come errori solo **Timeout**, **Limite del provider**, **Errore di rete** ed **Errore del provider**. Dopo **Risposta non valida**, **Troncata** o **Rifiuto di rispondere** continua con la domanda successiva. Quando è già arrivata una risposta, continua anche dopo una domanda che supera il contesto del modello, o per la quale al computer manca memoria. Si arresta anche quando il provider chiede un’attesa di oltre 30 secondi, o più lunga del timeout. Le domande rimanenti ricevono lo stato **Non inviata**, anche quando la causa era un limite del provider.

> Una richiesta non riuscita può comunque essere stata addebitata. Questo riguarda soprattutto **Timeout** e **Interrotta**.

Lo stato in un file salvato non si può cambiare. Elimina la causa, poi ripeti il test o crea un nuovo snapshot. [Richieste non riuscite](#requests-fail) descrive le cause in dettaglio.

Nel terminale, `modelshot inspect SNAPSHOT --only ungraded` mostra lo stato di ogni risposta senza una valutazione e il motivo indicato dal provider.

### Valutazione delle risposte

Regole fisse valutano la maggior parte delle risposte, quindi la stessa risposta ottiene sempre lo stesso punteggio. Le risposte a testo libero vengono valutate da una persona o da un modello che fa da giudice.

Ogni domanda ha una di queste regole:

| Regola | Punti | Come si ottengono |
| --- | --- | --- |
| **Testo identico** | 1 | Gli stessi caratteri della risposta attesa. Uno spazio o una parola in più fa perdere il punto. |
| **Campi JSON** | 1 per la forma, 1 per ogni campo | Esattamente i campi richiesti, ognuno con il valore giusto. |
| **Risposta breve** | 1 | La risposta finale del modello è giusta, come in “The answer is: 42”. Senza parole del genere, la risposta deve essere da sola nella prima o nell’ultima riga, oppure in una frase che ripete la domanda. Le maiuscole e il formato di un numero non contano. L’unità indicata nella domanda può mancare, e un’opzione vale con la sua lettera o con il suo testo. |
| **Testo libero** | 1 per ogni criterio | Una persona o un modello giudice stabilisce che il criterio è soddisfatto. |
| **Programma in Rust** | 31 | Il programma viene eseguito, e ognuno dei 30 test dà il risultato giusto. |

JSON è un formato rigoroso per scrivere valori con un nome, per esempio `{"total": 7}`. Alcuni benchmark del marketplace usano **Risposta breve**, disponibile anche per [le tue domande](#grading-method). Rust è un linguaggio di programmazione. Un programma che non si compila, o che termina con un errore, non ottiene punti. Un programma che non è stato eseguito non ha una valutazione.

**Risposta breve (BBEH v1)** è la prima versione di questa regola. L’[esempio pubblico](#public-example) e le versioni precedenti dei benchmark condivisi la mantengono, così i loro punteggi restano confrontabili. Legge ciò che segue `The answer is` o `The final answer is`, con o senza due punti e scritto esattamente così, oppure una prima riga che contiene solo la risposta. Con questa versione `Answer: 42` e `**The answer is:** 42` non ottengono punti, e `1,000` è diverso da `1000`.

**Nessun punteggio** al posto dei punti significa che non c’era nulla da valutare, o che nessuno ha ancora giudicato la risposta. In questi casi la risposta è esclusa dalla media. Vedi [Risposte valutate](#graded-coverage).

Nel benchmark integrato, le domande su JSON e sul regolamento usano **Campi JSON**, le altre **Testo identico**. Le [domande aggiuntive](#extra-tasks) comprendono una correzione di codice con campi JSON, una risposta a testo libero e un programma in Rust. Il punteggio di una risposta è il numero di punti ottenuti diviso per quelli disponibili.

Una risposta può avere il contenuto giusto e perdere comunque punti per la forma, per esempio un numero giusto tra i segni che delimitano il codice. I punti restano persi, perché la domanda chiedeva quella forma. Per **Testo identico** e **Campi JSON**, una riga sotto **Motivo del punteggio** distingue le due cose, per esempio **Contenuto corretto · Formato non corretto**, e indica il motivo:

- **corretto** o **non corretto** dopo **Contenuto** indica se il contenuto era giusto.
- Dopo **Formato** indica se la forma era giusta.
- **poco chiaro** significa che la risposta non dà un unico risultato finale.
- **non verificato** significa che questo controllo non ha potuto stabilirlo.

**Letta come** cita la risposta finale trovata, se il testo contiene altro. Se il contenuto è giusto, la risposta è contrassegnata come **Solo formato** e [contata accanto al punteggio](#right-answers-in-the-wrong-format).

Una [valutazione umana o di un giudice](#review-an-answer) sostituisce quella automatica. L’originale resta nel file.

Nel terminale, `modelshot inspect SNAPSHOT --task ID` mostra ogni regola e i suoi punti.

### Valuta una risposta

Registra il tuo giudizio su una risposta. Usa questa funzione per le risposte a testo libero, che non hanno un punteggio automatico, o per sostituire una valutazione automatica.

1. Apri lo snapshot, scegli **Questo snapshot**, poi **Risposte**, e seleziona la risposta. In un confronto puoi giudicare anche una risposta che attende un giudizio. Quando salvi, il confronto si chiude e si apre il nuovo snapshot.
2. Scegli **Giudica questa risposta** se attende una valutazione, oppure **Valuta la risposta** se ne ha già una. Solo le risposte con lo stato **Completa** hanno questo pulsante. In una finestra larga il modulo mostra accanto la risposta del modello, la domanda e la risposta attesa.
3. Scrivi il tuo nome o le tue iniziali in **Nome del valutatore**.
4. Per ogni criterio scegli **Non soddisfatto** o **Soddisfatto**. All’inizio non è selezionato nulla.
5. Scrivi il motivo nel campo sotto, **Motivazione (obbligatoria)**, per esempio la frase decisiva.
6. Scegli **Salva valutazione**.

Una domanda a testo libero ha i propri criteri, che valgono un punto ciascuno. Qualsiasi altra domanda ne ha uno solo: **La risposta soddisfa completamente la domanda, compreso il formato richiesto?** Il tuo giudizio assegna allora il punteggio pieno o nessun punto.

Il salvataggio crea e apre un nuovo snapshot. Compare **Valutazione salvata in un nuovo snapshot. Quello precedente resta invariato.** La valutazione originale resta con la risposta, in **Valutazione originale e successive**. L’elenco mantiene il filtro e la ricerca. Con **Non valutate** passa alla prossima risposta in attesa, così puoi giudicarle una dopo l’altra. Ogni valutazione crea un altro snapshot, e il più recente le contiene tutte.

Il testo che scrivi non va perso per errore. Esc chiude il modulo solo finché è vuoto. Altrimenti il modulo resta aperto e dice **Salva questa valutazione, oppure scegli “Annulla” per eliminarla.** **Annulla** lo chiude ed elimina il testo. Se chiudi Modelshot, l’app chiede prima conferma.

> Il tuo nome e le motivazioni vengono salvati nello snapshot e compaiono nei report completi.

Se manca qualcosa, un messaggio lo indica: **Inserisci il nome del valutatore (massimo 256 byte).**, **Indica se la risposta soddisfa il criterio 1.** oppure **Scrivi la motivazione per il criterio 1 (massimo 2048 byte).** Un byte corrisponde circa a una lettera. Un nome o una motivazione che sembra una chiave API viene rifiutato, perché verrebbe salvato nello snapshot.

Un confronto abbina solo risposte valutate con lo stesso metodo. Se valuti una risposta in uno snapshot, valuta la stessa risposta nell’altro. Gli snapshot con una valutazione umana o di un giudice restano fuori dalla [cronologia dei punteggi](#score-history).

Nel terminale, `modelshot review SNAPSHOT` elenca le risposte che attendono il tuo giudizio, e `modelshot review SNAPSHOT --task ID` ne mostra una e come valutarla.

### Dati del file

I metadati dello snapshot: modello, data, numero di richieste e costo noto.

| Riga | Significato |
| --- | --- |
| **Provider** | Il servizio o il programma a cui sono state poste le domande. |
| **Creato il** | Quando è stato creato lo snapshot, in UTC. Dopo una valutazione di una persona o di un giudice, o dopo una nuova valutazione offline, è l’ora di quel passaggio. |
| **Risposte** | Quante risposte hanno ogni [stato](#response-statuses). |
| **Piano** | Le domande per gruppo e livello, e le risposte previste. |
| **Spesa** | Il costo, nella misura in cui è stato comunicato. |
| **Fatturazione** | Che cosa comunica questo provider e che cosa no. |
| **Tipo** | Come è stato creato lo snapshot. |
| **Integrità** | Se il contenuto corrisponde al checksum. |
| **File** | Dove si trova il file. |

**Piano** mostra il numero di domande. In **6 ripetute (2/2/2)**, i tre numeri sono le domande ai livelli 1, 2 e 3. **nessuna nuova · benchmark fisso** significa che il benchmark non ha domande nuove.

**Spesa** dice **Spesa esatta non disponibile** se un provider cloud non ha comunicato nulla, e **Il server locale non indica alcun costo** per un server su questo computer. Solo OpenRouter comunica quanto è costata una richiesta, per esempio **Costo comunicato da OpenRouter per 2 risposte: 0,0024 USD**. L’importo può essere una somma parziale. **totale non disponibile** significa che per alcune richieste non è stato comunicato un costo, o che un account collegato può fatturare a parte. Per un’esecuzione simulata dice **Nessuna. Le risposte simulate non vengono mai addebitate.**

**Tipo** ha uno di questi valori:

- **Prima esecuzione**: un primo snapshot, che non ne ripete uno precedente.
- **Nuovo test**: la ripetizione di uno snapshot precedente.
- **Valutazione umana**: almeno una risposta è stata giudicata da una persona o da un giudice IA.
- **Nuova valutazione**: le risposte salvate sono state valutate di nuovo.
- **Giudizio non riuscito**: un giudice IA non ha dato un giudizio utilizzabile.
- **Recupero**: salvato da un’esecuzione interrotta.
- **Esempio**: scritto dalla prima versione di Modelshot.

**SHA-256 verificato** significa che il contenuto corrisponde al checksum salvato nel file, quindi il file non è stato danneggiato né modificato per errore. Non prova chi ha scritto il file, né che le risposte siano reali. Chi altera un file di proposito può calcolare un nuovo checksum.

La scheda **Panoramica** riassume questi dati in **Questa esecuzione**, con il nome del **Benchmark** e il numero di **Domande**. Sotto l’elenco, **Rivaluta offline** verifica di nuovo i punteggi. Vedi [Rivaluta offline](#regrade-offline).

Nel terminale, `modelshot inspect SNAPSHOT` comincia con questi dati. `modelshot verify SNAPSHOT` verifica il contenuto e le valutazioni automatiche.

### Rivaluta offline

Valuta di nuovo le risposte salvate e confronta il risultato con i punteggi salvati. Non viene inviata nessuna richiesta.

Il pulsante si trova in **Dettagli**, sotto i [dati del file](#record). Di norma compare **La nuova valutazione offline ha verificato tutti i punteggi registrati. Nessuna modifica da salvare.** Significa che ogni punteggio automatico deriva dalla risposta salvata e dalle regole.

Un nuovo snapshot viene salvato solo se cambia un punteggio. Non dovrebbe succedere, perché Modelshot esegue la stessa verifica ogni volta che apre un file e rifiuta un file con punteggi diversi.

La nuova valutazione non serve a:

- interrogare di nuovo il modello
- eseguire di nuovo un programma salvato. Usa l’output registrato.
- cambiare una [valutazione umana](#review-an-answer) o interrogare un [giudice IA](#ai-judge)

Se una risposta non ha una valutazione, questa funzione non può fornirla. Vedi [Stati delle risposte](#response-statuses) e [Valuta una risposta](#review-an-answer).

Il comando `modelshot regrade` fa la stessa cosa. Salva un nuovo file se una valutazione è cambiata, o sempre con `--out`. Vedi [Comandi per la valutazione](#grading-and-review-commands).

Nel terminale, usa `modelshot regrade SNAPSHOT`.

### Giudice IA

Un secondo modello che valuta le risposte a testo libero. L’app mostra i suoi giudizi e il loro costo, ma un giudice si può avviare solo dalla riga di comando.

La sezione compare in **Dettagli** solo se è stato usato un giudice. Contiene queste righe:

- **Giudice** è il provider del giudice. Il nome del modello si trova con la risposta, in **Valutazione originale e successive**.
- **Risposte** conta le risposte del giudice, e quante sono arrivate **senza un giudizio utilizzabile**.
- **Spesa** è il costo comunicato, indicato come **Costo comunicato** con l’importo in USD. **(parziale)** significa che una parte non è nota. **Spesa esatta del giudice non disponibile** significa che non è stato comunicato nulla.
- **Fatturazione** indica che cosa comunica questo provider e che cosa no.

Questo costo è separato dalla spesa per il modello sottoposto al test. Uno snapshot giudicato contiene anche i costi precedenti del giudice dello snapshot da cui proviene, quindi non sommare i due importi.

Il comando giudica una risposta a testo libero alla volta:

```sh
modelshot judge FILE --task replay-007 \
    --provider ollama --model NAME
```

`FILE` è lo snapshot, e `replay-007` è l’ID della domanda preso dall’elenco in [Risposte](#answers). Il giudice riceve la domanda, la risposta attesa, i criteri e la risposta. Un provider cloud richiede anche `--allow-remote`. Il risultato è un nuovo snapshot. Vedi [Comandi per la valutazione](#grading-and-review-commands).

> Un giudice presso un provider cloud riceve la tua domanda e la risposta attesa, e il provider può addebitarti ogni richiesta.

Il giudizio è l’opinione di un altro modello. Può essere sbagliato, e il testo della risposta può trarlo in inganno. Leggi di persona alcune delle motivazioni. Si trovano sotto **Motivo del punteggio**, con l’indicazione **Giudice IA**.

Se la risposta del giudice non si può usare, resta la valutazione precedente e il comando termina con un errore. La risposta del giudice viene comunque salvata con quella del modello, in **Risposte del giudice inutilizzabili (valutazione invariata)**.

Nel terminale, `modelshot judge SNAPSHOT --task ID --provider PROVIDER --model MODEL` interroga un modello. Un giudice si può avviare solo da lì.

### Punteggi per abilità

Il punteggio di ogni abilità in uno snapshot. Mostra se i punti persi si concentrano in una sola abilità.

Fa parte della scheda **Dettagli**. In un confronto, al suo posto ci sono le [Variazioni per categoria](#changes-by-task-group).

| Colonna | Significato |
| --- | --- |
| **Abilità** | La categoria e l’abilità, per esempio Ragionamento / Precedenze. |
| **Gruppo** | **Ripetute** o **Nuove**. |
| **Punteggio** | La media delle domande valutate. Un trattino significa che non ce ne sono. |
| **Valutate** | Risposte valutate e previste. In ambra se ne manca qualcuna. |
| **Scarto per domanda** | Solo con più prove: quanto differiscono i punteggi di una stessa domanda. |

Dopo il conteggio può comparire **1 errore solo di formato** o **1 poco chiara**. Vedi [Risposte giuste nel formato sbagliato](#right-answers-in-the-wrong-format).

Per ogni domanda, Modelshot sottrae il punteggio più basso dal più alto e fa la media di queste differenze. Uno scarto dello 0,0% significa che ogni domanda posta più volte ha sempre ottenuto lo stesso punteggio. Uno scarto alto significa che le singole risposte di questo modello dicono poco. Un trattino significa che nessuna domanda ha due risposte valutate.

Con **Rapido**, ogni riga contiene una sola domanda. Un punteggio basso o pieno riguarda allora una singola risposta, non un’abilità. La nota **I punteggi estremi possono limitare la sensibilità.** sotto la tabella significa che un punteggio del 100% non può mostrare un miglioramento, e uno dello 0% non può mostrare un calo.

Sotto un’abilità con almeno 12 domande nello stesso gruppo, tutte valutate, possono comparire due note:

- **Possibile effetto soffitto · tutti perfetti**: le domande possono essere troppo facili per mostrare un miglioramento.
- **Possibile effetto pavimento · tutti a zero**: le domande possono essere troppo difficili per mostrare un calo.

Il benchmark integrato ha meno domande per abilità, quindi queste note compaiono solo con un benchmark che proviene da un file. In quel caso, domande più difficili o più facili nel file possono rilevare di più. Nelle esecuzioni simulate non compaiono mai.

Nel terminale, `modelshot inspect SNAPSHOT --skills` stampa questa tabella.

### Modello e configurazione

Le impostazioni richieste, e il modello e la versione comunicati dal provider. Qui puoi trovare le differenze di configurazione tra due esecuzioni.

Fa parte della scheda **Dettagli** e comprende due gruppi.

**Dati della richiesta** è ciò che hai scelto:

| Riga | Significato |
| --- | --- |
| **Modello** | L’[ID modello](#model-identifier) che hai scritto. |
| **Oggetto del test** | Che cosa è stato sottoposto al test: **API**, **Modello locale**, **Simulazione**, **Applicazione consumer**, **Agente** o **Sconosciuto**. |
| **Endpoint** | L’[indirizzo](#server-address) di un server locale, se ne hai impostato uno. |
| **Limiti** | Il [timeout](#timeout), i [nuovi tentativi](#retries) e il [limite di richieste](#max-requests). |
| **Soglia di spesa** | Il [costo comunicato in USD](#stop-after-reported-usd) dopo il quale l’esecuzione si arresta, se l’hai impostato. |
| **Temperatura**, **Top p**, **Sforzo di ragionamento** | Le impostazioni che hai scelto. |
| **Limite di output**, **Prompt di sistema** | La lunghezza massima consentita per una risposta, e il tuo testo prima di ogni domanda. |
| **Strumenti** | Se il modello poteva usare altri programmi. Modelshot non lo consente mai. |
| **Non impostate** | Le impostazioni che hai lasciato vuote, decise quindi dal provider. |
| **Numero di prove**, **Seed** | Quante volte è stata posta ogni domanda, e i numeri che hanno determinato le domande. |

Un benchmark che proviene da un file aggiunge **Benchmark** e, se il file li contiene, **Autore**, **Licenza**, **Fonte**, **Selezione** e **SHA-256**. I primi quattro sono dichiarazioni dell’autore. **SHA-256** è un checksum del contenuto del file, che Modelshot verifica.

**Dati della risposta** è ciò che ha comunicato il provider e ciò che ha misurato Modelshot:

| Riga | Significato |
| --- | --- |
| **Modello**, **Versione**, **Host** | Il modello che ha risposto, la sua versione e il servizio che l’ha eseguito, come li indica il provider. |
| **Impronta** | Un codice che alcuni provider inviano per la configurazione in uso. |
| **Digest locale** | Il checksum del file di un modello in Ollama. |
| **Quantizzazione** | Come è compresso il file del modello, per esempio `Q4_K_M`. La comunica solo Ollama. |
| **Latenza** | Il tempo per ogni risposta in millisecondi. |
| **Nuovi tentativi fatti** | Le richieste che è stato necessario ripetere. |
| **Token di input**, **Token di output**, **Token di ragionamento** | Le parti di testo contate dal provider, e in quante risposte. |
| **Non comunicati** | Tutti gli altri dati che nessuno ha indicato. Non significa zero o disattivato. |

Se le risposte provengono da più versioni o host, le righe corrispondenti si ripetono.

In **Latenza**, metà delle risposte ha impiegato al massimo la **mediana**, e 95 su 100 al massimo **p95**. Il tempo comprende i nuovi tentativi e le pause tra l’uno e l’altro.

Ogni impostazione ha una propria sezione: [Temperatura](#temperature), [Top p](#top-p), [Max token di output](#output-token-cap), [Sforzo di ragionamento](#reasoning-effort), [Prompt di sistema](#system-prompt) e [Seed](#seed).

In un confronto, la scheda **Analisi** indica le differenze in **Impostazioni diverse**. Vedi [Limiti di un confronto](#limits-of-a-comparison).

Un provider può mantenere il nome di un modello e cambiare ciò che c’è dietro. Se il nome, la versione o l’impronta sono uguali, questo non prova che abbia risposto lo stesso modello.

Nel terminale, `modelshot inspect SNAPSHOT` elenca che cosa è stato richiesto e che cosa ha comunicato il provider.

### Variazioni per categoria

I punteggi di ogni categoria prima e dopo, con tutte le variazioni su una scala comune. Mostra da quali categorie proviene una differenza.

È la parte principale della scheda **Analisi** in un confronto. **Ripetute, tutte** e **Nuove, tutte** riguardano l’intero benchmark, e sotto ciascuna si trovano le categorie.

| Colonna | Significato |
| --- | --- |
| **Prima**, **Dopo** | I due punteggi. I numeri piccoli sono le risposte valutate e previste, in ambra se ne manca qualcuna. |
| **Variazione** | La differenza in punti percentuali. |
| Il grafico | Un punto in corrispondenza della variazione. Una barra mostra l’intervallo al 95%. In una finestra molto stretta il grafico non compare. |
| **Test esatto** | p per le domande ripetute. Per una categoria c’è sotto anche **Holm**. |

**Prima** e **Dopo** usano solo ciò che è stato valutato con lo stesso metodo in entrambe le esecuzioni. Perciò possono essere diversi dai punteggi che ogni snapshot mostra da solo. Un trattino significa che nessuna domanda di questa categoria è stata valutata allo stesso modo in entrambe.

Un punto è rosso se il punteggio è più basso, verde se è più alto e grigio se è invariato. Un punto vuoto indica che manca l’intervallo. I motivi più comuni sono troppo poche domande, risposte quasi tutte uguali o domande nuove presenti in entrambe le esecuzioni. Passa il puntatore su una riga per leggere il motivo.

Il test esatto e l’intervallo sono spiegati in [Come interpretare le differenze di punteggio](#interpreting-score-changes). In statistica il test si chiama test esatto di McNemar. Conta le risposte passate dal punteggio pieno a uno inferiore o viceversa. Un trattino significa che il test non c’è. È così per tutte le domande nuove, per le domande poste più volte e per due snapshot con le stesse risposte.

Con più categorie, una può finire per caso sotto la soglia del 5%. **Holm** è p dopo una correzione per questo effetto, che porta il nome del suo autore. Non è mai più piccolo di p. Per una categoria, leggi **Holm**. Per **Ripetute, tutte**, leggi p.

Un esempio da un’esecuzione simulata con **Standard**: **Ripetute, tutte** è sceso di 36,0 pp con p = 0,0039. In Programmazione sono state perse tutte e cinque le domande, il che dà p = 0,0625 e Holm 0,3125. Il calo complessivo sarebbe quindi raro per effetto del caso, ma cinque domande sono troppo poche per dire qualcosa di certo sulla sola programmazione.

Decidi che cosa vuoi verificare prima di guardare i dati. Se scegli la variazione più grande tra molte righe, le attribuisci più peso statistico di quanto ne abbia.

Nel terminale, `modelshot compare BASELINE LATEST --skills` stampa i punteggi di ogni abilità nei due snapshot.

### Limiti di un confronto

Elenca le condizioni nei due file che possono falsare il confronto. Verificale una per una prima di interpretare una differenza.

Si trova nella scheda **Analisi** sotto **Interpretazione**, accanto alla tabella o, in una finestra non larga, sotto. All’inizio è indicato quante risposte sono state abbinate, per esempio **25/25 prove delle domande ripetute abbinate.**, e perché manca un intervallo. I motivi più comuni sono troppo poche domande, o risposte quasi tutte uguali. Una [dimensione](#benchmark-size) maggiore come **Approfondito** può fornire abbastanza domande. Non aiuta se sono valutate [domande aggiuntive](#extra-tasks), perché ognuna è un gruppo di domande nuove con una sola domanda.

Poi **Limiti di questo confronto** elenca le condizioni rilevate:

| Avviso | Significato |
| --- | --- |
| **SIMULATO** | Risposte prestabilite. I punteggi non misurano un modello reale. |
| **INCOMPLETO** | Alcune risposte prima avevano una valutazione e ora non l’hanno più. |
| **Escluse** | Il numero di risposte che non è stato possibile confrontare. |
| **Confronto con sé stesso** | Hai scelto due volte lo stesso snapshot. |
| **Ordine invertito** | Lo snapshot di riferimento e l’ultimo sono in ordine inverso. Scambiali. |
| **La seconda esecuzione non deriva direttamente** | L’ultimo snapshot non è stato creato ripetendo proprio questo snapshot di riferimento. Le domande corrispondono comunque. |
| **È presente una cronologia delle valutazioni** | In uno dei file, una persona o un giudice ha valutato una risposta. Controlla quelle risposte. |
| **I due snapshot contengono le stesse risposte** | Uno è una copia dell’altro, rivalutata offline, da una persona o da un giudice. Il modello ha risposto una volta sola, quindi non ci sono né test né intervallo. |
| **Il giudice IA o le sue impostazioni non sono gli stessi** | Un altro giudice, o lo stesso con altre impostazioni, può valutare diversamente la stessa risposta. |
| **Le due esecuzioni non sono state valutate dalla stessa persona** | Due persone possono valutare diversamente la stessa risposta. I nomi in **Nome del valutatore** sono diversi. |
| **Alcune domande nuove sono presenti in entrambi gli snapshot** | Alcune domande nuove erano in entrambe le esecuzioni, quindi per le domande nuove non c’è un intervallo. |
| **Il numero di operazioni delle domande nuove è diverso** | La composizione delle domande nuove è cambiata. Vedi [Operazioni delle domande nuove](#fresh-operations). |
| **I gruppi di domande nuove con metodi di valutazione misti** | I gruppi valutati in modi diversi sono stati esclusi. |
| **I punteggi delle domande ripetute e di quelle nuove si sono allontanati ancora di più** | Il divario tra i due punteggi è aumentato di 5 punti o più. |

L’ultima riga usa la parola contaminazione. Significa che un modello ha già visto le domande, per esempio durante l’addestramento. Un divario crescente, da solo, non lo dimostra.

Se alcuni gruppi sono stati esclusi, puoi confrontare in base a un solo metodo di valutazione con `modelshot compare` e la sua opzione `--method`. L’app non offre questa scelta.

Un’altra riga conta i punteggi più bassi in cui era sbagliata solo la forma, per esempio **Domande ripetute: 3/9 prove con punteggio più basso hanno il contenuto corretto e violano solo il formato. I punteggi rigorosi non cambiano.** Vedi [Risposte giuste nel formato sbagliato](#right-answers-in-the-wrong-format).

**Impostazioni diverse** elenca ogni impostazione con il suo valore nelle due esecuzioni, per esempio una temperatura che non era impostata e ora è 0,2. Un’impostazione cambiata può spiegare un punteggio cambiato. L’elenco esclude solo [Arresta dopo costo comunicato (USD)](#stop-after-reported-usd), che ogni snapshot mostra come **Soglia di spesa** se era impostato. Se sono diversi il prompt di sistema, la versione dell’app o il nome del modello restituito, l’elenco lo segnala senza indicare i valori. Se il provider non comunica nulla, Modelshot non può rilevare un cambiamento da parte sua.

**Operazioni delle domande nuove per livello di difficoltà** chiude l’elenco. Vedi [Operazioni delle domande nuove](#fresh-operations).

Un elenco vuoto non garantisce che il confronto sia attendibile. I file non mostrano tutto ciò che può essere diverso, per esempio il carico del servizio.

Nel terminale, `modelshot compare BASELINE LATEST --details` li elenca.

### Operazioni delle domande nuove

Conta le domande nuove di ogni tipo in entrambe le esecuzioni. Una composizione diversa può cambiare il punteggio delle domande nuove senza un cambiamento del modello.

Un’operazione è una varietà all’interno di un tipo di domanda. Le domande con numeri interi, per esempio, chiedono un’equazione, una mediana o un numero di coppie. L’elenco si trova in fondo alla scheda **Analisi**, sotto **Operazioni delle domande nuove per livello di difficoltà**, e si presenta così:

- **Ragionamento con interi L1 / mediana · da 1 a 1**

Significa: livello 1, una domanda di questo tipo nello snapshot di riferimento e una nell’ultimo. I [livelli](#difficulty) vanno da **L1** a **L3**.

Come leggere i numeri:

- Numeri uguali sono normali. Un nuovo test prevede le stesse varietà e cambia solo i numeri e le parole al loro interno.
- Numeri diversi possono comparire in snapshot di una versione precedente di Modelshot. In quel caso anche **Il numero di operazioni delle domande nuove è diverso all’interno dei livelli di difficoltà** compare tra i [limiti](#limits-of-a-comparison). Affidati allora soprattutto al punteggio delle domande ripetute.

Numeri uguali non provano che le domande fossero ugualmente difficili nelle due esecuzioni. L’elenco riguarda solo le domande integrate che hanno varietà. Con un benchmark che proviene da un file non compare.

Nel terminale, anche `modelshot compare BASELINE LATEST --details` stampa questi conteggi.

### Esporta report

Salva uno snapshot o un confronto in un unico file HTML autonomo. Scegli tu quanto testo privato contiene.

1. Apri il risultato e scegli **Esporta report**. Se due snapshot non si possono confrontare, il pulsante non c’è.
2. Scegli **Dati completi** o **Solo dati aggregati**.
3. Apri **Snapshot selezionati** per verificare che cosa viene incluso.
4. Scegli **Esporta snapshot in HTML…** o **Esporta confronto in HTML…**, poi una cartella e un nome. Entrambi sono già compilati, quindi puoi anche salvare subito.

La cartella proposta è `exports` nella [cartella dei dati](#data-folder). Il nome è l’ora dell’esportazione in UTC, per esempio `modelshot-2026-12-22T14-05-09.123Z.html`. Così ogni report ha un nome diverso, e i nomi seguono l’ordine cronologico. Puoi scriverne un altro. Se ometti `.html`, viene aggiunto.

Una conferma comincia con **Report salvato in** e indica il file. Un file esistente non viene mai sostituito. In quel caso scrivi un altro nome.

| Scelta | Contenuto del file |
| --- | --- |
| **Dati completi** | Domande, risposte attese, risposte, impostazioni, costo e valutazioni umane o di un giudice. |
| **Solo dati aggregati** | Punteggi, quota di risposte valutate, numero di risposte per stato e, per un confronto, le avvertenze e che cosa è cambiato tra le esecuzioni. |

All’inizio è selezionato **Dati completi**.

> Un report completo contiene dati privati: prompt, risposte, impostazioni e motivazioni delle valutazioni. Leggi il file di persona prima di inviarlo a qualcuno.

**Solo dati aggregati** esclude il modello, il costo e tutti i testi. Di un’impostazione cambiata riporta il nome e non i valori, per esempio **Changed between the runs: the model, the system prompt.** Per un benchmark che proviene da un file riporta solo i totali, senza i nomi delle categorie. I punteggi restano, e chi conosce il benchmark può comunque riconoscere l’esecuzione.

**Includi cronologia** è disponibile con **Dati completi** e all’inizio non è spuntata. Aggiunge i punteggi e le date degli snapshot completi precedenti con lo stesso benchmark, modello e impostazioni, ma non le loro risposte. Il report ne ricava un grafico. Se gli snapshot di questo tipo sono meno di due, la casella è grigia e dice **Non c’è ancora una cronologia da aggiungere.** Gli snapshot incompleti, recuperati, rivalutati o con una valutazione umana o di un giudice non hanno una cronologia.

Il report è un’unica pagina con **Overview**, **Metrics** ed **Evidence**, e un pulsante **Print report** per stamparlo. In **Evidence** puoi cercare e filtrare le risposte. Con **Solo dati aggregati** questa parte manca. Il report non carica nulla da Internet, ma richiede JavaScript, la parte di programma di una pagina web. Se manca, per esempio in alcune anteprime, compaiono una riga che chiede di attivarlo e titoli senza risultati. Salva il file e aprilo in un browser.

Un report serve solo per la lettura. Modelshot non può aprirlo né ripeterlo, quindi conserva anche lo snapshot. Per un file JSON, usa il comando `modelshot export`. Vedi [Comandi per esportazione e cronologia](#export-and-history-commands).

Nel terminale, `modelshot export SNAPSHOT` lo scrive, e `--redact` include solo i totali.

### Condividi un’immagine

Crea un’immagine di un risultato per un post. Mostra i punteggi e come sono stati misurati, mai le domande o le risposte. Non viene caricato nulla.

1. Apri uno snapshot o un confronto e scegli **Condividi**. L’anteprima corrisponde esattamente all’immagine.
2. Scegli **Chiaro** o **Scuro**. All’inizio l’immagine ha il tema della finestra.
3. Scegli **Copia immagine** e incollala nel post, oppure scegli **Salva immagine…** per ottenere un file PNG.

**Condividi** non compare se due snapshot non si possono confrontare, né per i file della prima versione. Almeno una risposta deve avere una valutazione. Uno snapshot e la sua copia rivalutata offline, da una persona o da un giudice non formano un confronto da condividere, perché il modello ha risposto una volta sola. Per un confronto, apri prima **Confronta**. **Questo snapshot** condivide solo quello aperto.

> In Linux, incolla l’immagine prima di chiudere Modelshot. Nella maggior parte dei sistemi viene persa alla chiusura della finestra.

Nei siti come Reddit un post con immagine parte da un file, quindi salva l’immagine e caricala lì. Lo stesso vale ovunque non si possa incollare un’immagine. Se il sistema non ha appunti per le immagini, una riga lo segnala, e **Salva immagine…** funziona comunque. Il nome del file è l’ora in UTC, e un file esistente non viene mai sostituito.

**Copia testo** copia lo stesso risultato in parole. Aggiungilo al post o a un commento, perché alcune persone non possono vedere le immagini.

| Parte dell’immagine | Contenuto |
| --- | --- |
| Frase in alto | Quante risposte hanno ottenuto il punteggio pieno e, sotto, quante altre erano [giuste nel formato sbagliato](#right-answers-in-the-wrong-format) o non hanno una valutazione. Per un confronto, il risultato del test. Dice **No clear difference** (nessuna differenza netta) quando il [test esatto](#interpreting-score-changes) non ne trova, **Same score** (stesso punteggio) quando nessuna domanda ha guadagnato o perso punti, e **not tested** (non verificato) quando ogni domanda è stata posta più volte. |
| Punteggio | La media, con il numero di risposte valutate. Per un solo snapshot con risposte non valutate è un intervallo, per esempio da 64 a 100%, perché quelle potrebbero essere giuste o sbagliate. Un confronto conta solo le risposte valutate allo stesso modo in entrambe le esecuzioni e ne indica il numero, per esempio **16 of 25 questions graded alike in both runs** (16 domande su 25). |
| Scala | La variazione e il suo intervallo al 95%, per un confronto con almeno 12 domande confrontate le cui variazioni non sono tutte uguali. |
| Quadrati | Uno per ogni risposta, con i segni della [mappa delle risposte](#answer-map). Un confronto mostra solo le domande ripetute, e un quadrato tratteggiato è una risposta esclusa perché non è stata valutata allo stesso modo nelle due esecuzioni. |
| Righe in basso | Il benchmark, per un solo snapshot il numero di domande, le prove, se ha valutato una regola, un giudice IA o una persona, il provider, le impostazioni del modello, la versione del modello comunicata dal server, la versione di Modelshot, la data e l’ora in UTC. Per un confronto, anche le risposte giuste nel formato sbagliato di ciascuna esecuzione, contate a parte per le domande ripetute e per quelle nuove, i punteggi delle domande nuove e che cos’altro è cambiato tra le due esecuzioni, per esempio il prompt di sistema o il giudice IA. |

Il numero di domande e l’intervallo non si possono nascondere, perché un’immagine circola spesso senza il post. Le risposte simulate hanno sempre l’etichetta **SIMULATED, NO REAL MODEL**. Se una persona o un giudice ha valutato le risposte di uno snapshot, o se lo hai rivalutato offline, la data e l’ora sono quelle delle nuove valutazioni e sono precedute da **graded**.

**Reported model version** (versione del modello comunicata) distingue due modelli con lo stesso nome. Per Ollama è l’inizio del digest, che `ollama list` mostra come ID, e la quantizzazione. Per gli altri server è il nome che arriva con le risposte. La riga manca se il server non comunica una versione o ripete solo il nome richiesto. In un confronto, **not recorded** (non registrata) sta al posto della versione che manca.

L’immagine non contiene mai domande, risposte, il testo di un prompt di sistema, indirizzi di server, cartelle, seed, costi o il nome di un valutatore o di un giudice IA. Se il nome di un modello è quello del suo file, compare solo il nome del file. I caratteri che mancano nel font dell’immagine, come quelli cinesi o giapponesi, sono sostituiti da **…**, e un nome di modello composto solo da questi diventa **Model name not displayable**. L’immagine è in inglese in tutte le lingue di Modelshot, come i report.

**Mostra il nome del benchmark** compare per un benchmark che proviene da un file. L’opzione è attiva per l’[esempio pubblico](#public-example) e per i benchmark del [marketplace](#find-a-shared-benchmark), se ne hai aperto l’elenco su questo computer. È disattivata per tutti gli altri, per esempio per uno scritto o modificato da te, e l’immagine riporta allora **A custom benchmark, name not shown**.

Nel terminale, `modelshot share SNAPSHOT` salva l’immagine, `--baseline BASELINE` mostra la variazione e `--copy` la mette negli appunti. `--text` stampa il testo.

## Benchmark

Un benchmark è un insieme di domande con le risposte attese. Questo capitolo tratta i benchmark integrati, la tua libreria e l’importazione e l’esportazione di file.

Per scrivere domande tue, vai a [Nuovo benchmark](#new-benchmark).

### Pagina Benchmark

Elenca i benchmark integrati, quelli nella tua libreria e un esempio pubblico. Consultarli non invia richieste.

Scegli **Benchmark** nella barra laterale, oppure premi Ctrl e 2. Operazioni comuni:

| Vuoi | Scegli |
| --- | --- |
| Misurare un modello senza scrivere nulla | **Rapido**, **Standard** o **Approfondito** |
| Porre domande sulla tua materia o sul tuo lavoro | **Nuovo benchmark** |
| Usare domande di un foglio di calcolo | **Nuovo benchmark**, poi **Incolla domande da un foglio di calcolo** |
| Aprire un file ricevuto da qualcuno | **Importa benchmark…** |
| Trovare benchmark condivisi da altre persone | **Esplora il marketplace** |
| Usare o modificare un benchmark salvato | La sua riga in **La tua libreria** |
| Vedere un benchmark completo | **BIG-Bench Extra Hard** |

La pagina contiene tre elenchi:

- **Integrati** contiene [domande generate da Modelshot](#built-in-benchmarks). Se scegli una riga, si apre un nuovo snapshot con quelle domande.
- **La tua libreria** contiene [i benchmark salvati su questo computer](#your-library). Se scegli una riga, [ne vedi il contenuto](#preview-a-benchmark).
- **Esempio pubblico** contiene [domande pubblicate, incluse nell’app](#public-example).

Puoi visitare altre pagine e tornare: un benchmark che stai leggendo o scrivendo resta aperto. Per chiuderne uno che stai solo leggendo, scegli **Indietro**, oppure di nuovo **Benchmark** nella barra laterale. Mentre scrivi un benchmark, questa pagina mostra la bozza al posto degli elenchi. Per uscirne scegli **Indietro**, che chiede conferma se qualcosa andrebbe perso.

Nel terminale li mostra `modelshot benchmark list`.

### Benchmark integrati

Tre serie di domande generate sul tuo computer: Rapido, Standard e Approfondito. Si distinguono solo per il numero di domande.

| Riga | Domande | Ripetute e nuove |
| --- | --- | --- |
| **Rapido** | 12 | 6 e 6 |
| **Standard** | 50 | 25 e 25 |
| **Approfondito** | 100 | 50 e 50 |

Le domande riguardano programmazione, matematica, ragionamento, istruzioni e contesto. Quelle ripetute sono le stesse in ogni [nuovo test](#recheck). Quelle nuove cambiano ogni volta, quindi un modello non può conoscerle a memoria. Vedi [Punteggio delle domande ripetute](#replay-score) e [Punteggio delle domande nuove](#fresh-score).

Se scegli una riga, si apre [Nuovo snapshot](#new-snapshot) con quella dimensione selezionata. Non viene avviato né inviato nulla. Se nel modulo era selezionato un tuo benchmark, viene sostituito da quello integrato. Le [domande aggiuntive](#extra-tasks) attivate nel modulo si sommano ai numeri indicati sopra.

Comincia con **Rapido** per vedere come funziona. Con più domande l’esecuzione dura di più, costa di più con un provider a pagamento e permette di notare più facilmente piccole variazioni. Per decidere, vedi [Dimensione del benchmark](#benchmark-size).

Queste domande non sono un file. Modelshot le genera da un numero chiamato [seed](#seed). Perciò in questa pagina non puoi aprirle, modificarle né esportarle. Puoi comunque leggere ogni domanda prima di un’esecuzione, nel modulo di un nuovo snapshot o nella pagina che chiede la tua autorizzazione. Vedi [Domande dell’esecuzione](#questions-in-a-run) e [Dettagli della richiesta](#request-details).

Nel terminale, `modelshot benchmark show quick`, `standard` o `thorough` ne descrive uno.

### La tua libreria

I benchmark salvati su questo computer. Selezionane uno per leggerne le domande, usarlo in uno snapshot, modificarlo o condividerlo.

Puoi aggiungere un benchmark in tre modi:

- Ne scrivi uno e scegli **Salva benchmark**. Vedi [Salva benchmark](#save-a-benchmark).
- Apri un file o l’esempio pubblico e scegli **Aggiungi alla libreria**. Il messaggio è **Salvato nella tua libreria.**
- Ne scarichi uno dal [marketplace](#marketplace-page).

Finché è vuoto, l’elenco dice **Ancora nessun benchmark nella tua libreria**.

Una riga mostra il nome, la versione, il numero di domande e da quanto tempo è stato scritto il file. Se due righe risultassero uguali, ognuna indica anche ciò che la distingue: l’autore, altrimenti le condizioni d’uso, altrimenti un contrassegno del file, cioè l’inizio dello SHA-256. L’anteprima riporta tutti questi dati, in **Fonte e verifica** o sotto l’avviso di un checksum mancante. In cima c’è il benchmark più recente. Lo seguono le altre versioni con lo stesso nome, che restano così insieme. Il salvataggio di una modifica non sostituisce mai la versione precedente, ma aggiunge un’altra riga.

| Controllo | Funzione |
| --- | --- |
| Una riga | Legge di nuovo il file, lo verifica e [ne mostra il contenuto](#preview-a-benchmark). |
| **Aggiorna** | Legge subito di nuovo la cartella. L’elenco segue anche da solo ogni modifica della cartella, come un benchmark scaricato dal terminale. |
| **Esplora il marketplace** | Apre l’[elenco pubblico](#marketplace-page) dei benchmark condivisi da altre persone. |

**Questo file non è leggibile** compare in una riga se il file è danneggiato o è stato modificato a mano. Nell’elenco c’è allora il nome del file. Scegli la riga per leggere il motivo, e cercalo in [Benchmark non accettato](#a-benchmark-is-not-accepted).

Ogni benchmark è un file nella sottocartella `benchmarks` della [cartella dei dati](#data-folder). La pagina non ha un pulsante per eliminarne uno. Elimina il file in quella cartella e il benchmark scompare dall’elenco. Un file `.modelshot-pack` copiato nella cartella compare nell’elenco.

Ogni snapshot conserva una propria copia delle domande e delle risposte usate. Perciò puoi eliminare qui un benchmark e continuare a leggere, confrontare e ripetere gli snapshot che lo hanno usato.

Nel terminale, `modelshot benchmark list` la mostra e `modelshot benchmark add FILE` aggiunge un benchmark.

### Importa benchmark

Apre un file di benchmark o un file CSV con domande. Vedi il contenuto prima che venga salvato qualcosa, e nessun codice viene eseguito.

1. Nella pagina **Benchmark** scegli **Importa benchmark…**. Puoi anche scrivere `import` nella [ricerca](#search) e premere Invio. Oppure trascina il file sulla finestra e continua dal passaggio 3, tranne che in una sessione Wayland su Linux.
2. La finestra **Importa benchmark** si apre nella cartella dei download, o nella tua cartella personale se quella manca. Dopo la prima volta si apre nell’ultima cartella usata, finché non chiudi Modelshot. Seleziona il file e scegli **Apri**.
3. Esamina il contenuto e decidi se vuoi conservarlo.

Che cosa si apre dipende dall’estensione del file:

| Estensione | Che cosa succede |
| --- | --- |
| `.modelshot-pack` | Si apre l’[anteprima](#preview-a-benchmark). Scegli **Aggiungi alla libreria** per conservare il benchmark, oppure **Usa in nuovo snapshot** per eseguirlo senza conservarlo. Se torni indietro senza fare nessuna delle due cose, non viene conservato nulla. |
| `.csv`, `.tsv` o `.txt` | Si apre la pagina [Importa da foglio di calcolo](#import-from-a-spreadsheet) con le domande trovate. Se stai scrivendo un benchmark, vengono proposte per quello. |
| `.xlsx`, `.xls`, `.ods` o `.numbers` | Questi file non si possono aprire. Il messaggio chiede di salvare il foglio di calcolo come CSV, oppure di copiarne le due colonne e incollarle. CSV è un formato di testo semplice disponibile in tutti i programmi per fogli di calcolo. |

La finestra elenca solo le cartelle e i file dei primi due tipi. Per vedere tutti i file, apri l’elenco in basso a destra e scegli **Tutti i file**.

Modelshot legge un file come testo e non esegue mai nulla di ciò che contiene. Un file di benchmark può arrivare a 4 MiB, circa quattro milioni di lettere, un file di testo a 1 MiB. Un file viene rifiutato se viola una regola, se è stato modificato dopo il salvataggio o se contiene una chiave API che Modelshot conosce in questa sessione. [Benchmark non accettato](#a-benchmark-is-not-accepted) spiega i messaggi.

Un file di benchmark contiene un checksum, un breve codice calcolato dal contenuto. Se il checksum corrisponde, il contenuto non è cambiato durante il trasferimento. Questo non prova chi ha scritto il file, né che le risposte siano giuste, né che tu possa cederlo ad altri.

Nel terminale, usa `modelshot benchmark add FILE`.

### Esempio pubblico

Un benchmark di 30 domande di ragionamento pubblicate, incluso nell’app. È più difficile dei benchmark integrati.

La riga è **BIG-Bench Extra Hard**. Se la scegli, si apre l’[anteprima](#preview-a-benchmark) e non viene scaricato nulla. Nell’anteprima, in un nuovo snapshot e nei risultati si chiama `BBEH-Modelshot-30`.

BIG-Bench Extra Hard, o BBEH, è una raccolta pubblica di domande difficili. Questa selezione ne comprende 10 di aritmetica in più passaggi, 10 sulle posizioni nello spazio e 10 sull’ordine nel tempo. Hanno tutte il livello 3 e vengono valutate con la prima versione della regola per le risposte brevi, [Risposta breve (BBEH v1)](#grading). Ogni snapshot pone le stesse 30 domande, e ognuna vale 3,33 punti di un punteggio su 100.

Prima di eseguirlo con un modello reale, tieni presente che:

- Le domande sono lunghe. Un’esecuzione invia da 32.000 a 36.000 [token](#glossary) di testo, senza contare le risposte. Il numero dipende dal modello. Un provider a pagamento li addebita.
- Per risolvere una domanda un modello può aver bisogno di una risposta lunga. Una risposta troncata non riceve una valutazione. In quel caso, aumenta il [limite di token di output](#output-token-cap).
- Le domande non chiedono una riga con `The answer is:`, ma la valutazione cerca proprio queste parole, senza grassetto. Se mancano, può essere giusta solo una risposta la cui prima riga contiene la soluzione e nient’altro. Inserisci `End your reply with one line in this form: The answer is: X` nel [prompt di sistema](#system-prompt), e mantienilo uguale in ogni esecuzione.
- Le domande sono pubbliche. Un modello può averle viste durante l’addestramento, quindi un punteggio alto può dipendere dalla memoria.
- La selezione è piccola e non ufficiale. Non confrontare il punteggio con risultati pubblicati, e non considerarlo una misura delle capacità generali.

Le domande appartengono ai loro autori e sono condivise con licenza [CC BY 4.0](https://creativecommons.org/licenses/by/4.0/). Se modifichi una copia o la cedi ad altri, conserva l’autore, la licenza e il testo sulla fonte. Le domande di ragionamento spaziale contengono testo di [SpatialEvalLLM](https://github.com/runopti/SpatialEvalLLM), Copyright (c) 2024 Yutaro Yamada, con [licenza MIT](https://github.com/runopti/SpatialEvalLLM/blob/main/LICENSE). Il benchmark non include questa licenza: aggiungi il suo testo alla copia che cedi. Il testo sulla fonte chiede di tenere le domande fuori dai dati di addestramento.

Nel terminale, `modelshot benchmark show example` lo descrive, e `modelshot snapshot --pack example` lo usa.

### Anteprima del benchmark

Mostra l’autore, tutte le domande, le risposte attese e i metodi di valutazione di un benchmark prima dell’uso. Non viene inviata nessuna richiesta.

La pagina **Benchmark** si apre quando scegli una riga della tua libreria o l’esempio pubblico, apri un file di benchmark o salvi un benchmark che hai scritto. Mostra anche le domande di un benchmark del marketplace.

| Pulsante | Funzione |
| --- | --- |
| **Usa in nuovo snapshot** | Apre [Nuovo snapshot](#new-snapshot) con questo benchmark selezionato. Non viene ancora avviato né inviato nulla. |
| **Aggiungi alla libreria** | Conserva una copia su questo computer. Il pulsante non compare se proprio questo benchmark è già nella [tua libreria](#your-library). |
| **Modifica** | Apre una copia nell’[editor](#benchmark-editor), per cambiarla o per usarne solo alcune domande. Questa versione resta invariata. |
| **Indietro** | Torna al marketplace, se provieni da lì. Altrimenti torna alla bozza che stai scrivendo o, se non ce n’è una, agli elenchi. |

La pagina mostra, dall’alto verso il basso:

- Il nome, la versione e il numero di domande.
- L’autore e la licenza.
- Se ogni snapshot pone le stesse domande, oppure ripete una variante di ogni domanda e ne pone un’altra che cambia. Vedi [Varianti delle domande](#question-versions).
- **Fonte e verifica**, chiuso all’inizio: da dove provengono le domande, come sono state selezionate, un numero chiamato **Seed di campionamento** e il checksum. Il seed è un numero che alcuni autori usano per scegliere le domande. Se manca, è **non specificato**. **SHA-256 verificato** significa che il contenuto corrisponde al checksum. Non prova chi l’ha scritto.
- **Condividi una copia**, chiuso all’inizio: il pulsante per [esportare](#export-a-benchmark) il benchmark e quello per [pubblicarlo](#publish-a-benchmark). Il secondo compare dopo una prima visita alla pagina **Marketplace**.
- **Domande**: una riga per ogni domanda, con la prima riga del testo e il metodo di valutazione della risposta. Scegli una riga per aprirla.

Una riga aperta mostra l’argomento, l’abilità, il livello e l’ID della domanda. L’abilità non compare se è uguale all’argomento. Seguono la domanda completa come la riceve il modello, la risposta corretta e la spiegazione. Il modello riceve solo la domanda. Per una domanda giudicata da una persona sono elencati anche i **Criteri**. I due pulsanti a destra copiano la domanda e la risposta. Un testo lungo viene abbreviato, con un link per mostrarlo tutto.

**Questo file non ha un proprio checksum. Verifica l’autore e la licenza.** compare per un file scritto da un altro programma senza riconoscimenti. Puoi usarlo così com’è. Se scegli **Modifica** e salvi, riceve riconoscimenti e un checksum. Compila prima i riconoscimenti, perché l’editor può inserirvi solo `Unknown` e `Check original terms`.

Dopo **Usa in nuovo snapshot**, il nome del benchmark compare nel quarto riquadro in **Benchmark** nel modulo. [Domande aggiuntive](#extra-tasks), [Difficoltà](#difficulty) e [Ricorda scelte](#save-defaults) riguardano le domande integrate, quindi sono nascoste. Per non usare più il tuo benchmark, scegli una dimensione integrata. Alla chiusura di Modelshot il modulo dimentica il benchmark, quindi aggiungilo alla libreria.

Per eseguire solo una parte di un benchmark grande, scegli **Modifica**, togli la spunta alle domande che non vuoi e scegli **Salva nuova versione**.

> Se stai scrivendo un altro benchmark non ancora salvato, **Modifica** non ne apre uno nuovo. Torna in primo piano la bozza non salvata, con la domanda **Eliminare le modifiche non salvate?** Se la bozza ti serve, scegli **Continua a modificare** e salvala prima.

Nel terminale, usa `modelshot benchmark show NAME --questions`.

### Esporta benchmark

Salva un benchmark in un file che si può importare su un altro computer. Il file non viene caricato in rete.

1. Apri l’[anteprima](#preview-a-benchmark) del benchmark. Una bozza va prima [salvata](#save-a-benchmark).
2. Apri **Condividi una copia** e scegli **Esporta benchmark…**.
3. La finestra **Esporta benchmark** propone la sottocartella `exports` della [cartella dei dati](#data-folder) e un nome formato dal nome e dalla versione del benchmark, per esempio `Capitals-1.modelshot-pack`. Puoi scriverne un altro. Se ometti l’estensione `.modelshot-pack`, Modelshot la aggiunge.
4. Scegli **Salva**. Il messaggio **Benchmark salvato in** indica dove si trova il file.

Decidi tu come trasmettere il file. L’altra persona lo apre con [Importa benchmark…](#import-a-benchmark). Per metterlo invece a disposizione di tutti, vedi [Condividi benchmark](#share-your-own-benchmark).

Un file esistente non viene mai sostituito. Se il nome è già in uso, **Salva** resta grigio, e se passi il puntatore sul pulsante compare **Esiste già un file con questo nome**. In quel caso scrivi un altro nome. Il nome proposto è sempre libero nella cartella `exports`. Se esporti di nuovo la stessa versione, viene aggiunto un numero, come in `Capitals-1-2.modelshot-pack`.

Se scrivi un nome già in uso senza l’estensione, la finestra si chiude e un messaggio sopra la pagina dice **esiste già. Scegli un nuovo nome per conservare l’originale.** Scegli di nuovo **Esporta benchmark…** e scrivi un altro nome.

> Il file contiene in testo leggibile ogni domanda, risposta corretta, spiegazione e criterio di giudizio, e i tuoi riconoscimenti. Verifica che non contenga informazioni private. Verifica anche di poter condividere ciò che hai copiato da altri.

Il file non contiene le tue chiavi API, le tue impostazioni, né risposte o risultati di un modello. Se il testo del benchmark contiene una chiave API che Modelshot conosce in questa sessione, l’esportazione viene rifiutata.

Quando un benchmark è pubblico, le risposte possono finire nell’addestramento di un modello. Se vuoi poterti fidare a lungo di un test, non condividerlo.

Nella riga di comando, `--pack` accetta lo stesso file. Vedi [Comandi per creare e ripetere snapshot](#capture-and-repeat-commands).

Nel terminale, usa `modelshot benchmark export NAME --out FILE`.

## Marketplace

### Pagina Marketplace

Un elenco pubblico di benchmark della community. Puoi leggerne le descrizioni e scaricarli nella tua libreria, gratis e senza un account.

Un benchmark è un insieme di domande con le risposte attese. Per aprire l’elenco, scegli **Marketplace** nella barra laterale o premi Ctrl e 4. Lo apre anche **Esplora il marketplace** nella pagina [Benchmark](#benchmarks-page).

Ogni riga mostra il titolo di un benchmark, l’autore, la data, la lingua e una breve descrizione. In un marketplace con account, accanto all’autore compare il nome GitHub di chi l’ha pubblicato, preceduto da una @, oppure solo questo se i due nomi coincidono. L’etichetta **Nella tua libreria** indica quelli che hai già. In cima ci sono le ultime aggiunte. Un benchmark con più versioni ha una sola riga, per la versione più recente. Mostra il giorno della prima versione e quello dell’aggiornamento. In una finestra stretta mostra solo l’aggiornamento, e l’altro giorno compare portandoci sopra il puntatore. Scegli una riga per aprirne i [dettagli](#benchmark-details).

| Colonna | Contenuto |
| --- | --- |
| **Domande** | Quante domande ha il benchmark, con un quadratino per ognuna. Un contorno è una domanda facile, un riempimento tenue una media e un riempimento intenso una difficile. In una finestra stretta compare solo il numero, accanto alla data. |
| **Download** | Quante volte è stato scaricato negli ultimi 30 giorni, con una barra per ogni giorno. Un giorno senza download mostra solo la linea, un giorno precedente alla pubblicazione solo un punto. Tutte le righe hanno la stessa scala, indicata sopra. Una barra che la supera ha un’interruzione vicino alla cima, e accanto o sopra compare il numero più alto. Porta il puntatore su una barra per leggere la data e il numero. |
| **Valutazione** | La media e il numero di valutazioni. La media compare quando ce ne sono almeno 5. |

Solo un marketplace con account conosce i download e le valutazioni. La colonna **Valutazione** manca finché nessuno ha valutato un benchmark. I download dicono quante volte un benchmark è stato scaricato, non quanto è buono.

| Pulsante | Funzione |
| --- | --- |
| **Aggiorna** | Legge subito di nuovo l’elenco pubblico. Dice **Caricamento…** finché l’elenco non è arrivato. |
| **Riprova** | Compare quando non è stato possibile leggere l’elenco, e lo richiede di nuovo. |
| **Mostra altri 60** | Compare sotto le righe se corrispondono più di 60 benchmark. Verso la fine il numero è più piccolo. |
| **Pubblica benchmark** | Apre il modulo per [pubblicarne uno tuo](#publish-a-benchmark). |
| **Accedi** o **Il tuo account** | Apre la pagina di [accesso](#sign-in-to-a-marketplace) o quella del [tuo account](#marketplace-account). |

Un [elenco tuo](#share-your-own-benchmark) non ha account, quindi lì mancano gli ultimi due.

Modelshot non legge nulla dal marketplace finché non apri questa pagina. A quel punto richiede l’elenco se non ne ha uno, o se l’ultimo risale a più di un giorno prima. Conserva l’ultimo elenco nella sottocartella `marketplace` della [cartella dei dati](#data-folder), quindi puoi leggere la pagina anche senza connessione. Puoi eliminare quella sottocartella in qualsiasi momento. Se hai effettuato l’accesso a un marketplace, l’eliminazione ti disconnette su questo computer.

> L’elenco, i file e le valutazioni provengono da `api.modelshot.dev`, il server del marketplace. Il server vede il tuo indirizzo di rete e che cosa richiedi, e conta, giorno per giorno, quante volte viene scaricato ogni benchmark, ma non da chi. La sola consultazione non invia nessuna chiave, nessuno snapshot e nessun benchmark tuo.

| Messaggio | Significato |
| --- | --- |
| **Il marketplace non è disponibile** | Non è stato possibile leggere l’elenco e non c’è una copia precedente. Il testo sotto indica il motivo. |
| **Verifica la connessione a Internet e riprova.** | L’indirizzo non ha risposto. Un elenco precedente resta nella pagina, con una frase come **Elenco aggiornato 1 giorno fa.** Dopo 30 giorni indica la data. |
| **Questo benchmark non è pubblicato o è stato rimosso.** | L’indirizzo ha risposto, ma il file non c’è. |
| **Il marketplace ha ricevuto troppe richieste. Riprova tra qualche minuto.** | Aspetta prima di scegliere di nuovo il pulsante. |
| **3 benchmark richiedono una versione più recente di Modelshot.** | Questi non compaiono. Gli altri funzionano normalmente. |
| **Ancora nessun benchmark** | L’elenco è stato letto, ma non contiene benchmark che questa versione possa mostrare. |

Un gruppo di lavoro può avere un proprio elenco. Prima di avviare l’app, imposta la variabile `MODELSHOT_MARKETPLACE` su un indirizzo `https` o su una cartella. Al posto di **api.modelshot.dev**, l’ultima riga della pagina indica allora il sito web, oppure dice che l’elenco proviene da una cartella su questo computer. [Condividi benchmark](#share-your-own-benchmark) spiega come creare una cartella di questo tipo.

Nel terminale, `modelshot marketplace list` mostra lo stesso elenco.

### Cerca benchmark condivisi

Filtra il marketplace per testo, lingua e argomento. I filtri agiscono sul tuo computer e non inviano richieste.

| Controllo | Funzione | All’inizio |
| --- | --- | --- |
| **Cerca benchmark** | Mostra solo i benchmark che contengono tutte le parole scritte | Vuoto |
| **Qualsiasi lingua** | Mostra solo le domande in una lingua | Tutte le lingue |
| **Qualsiasi argomento** | Mostra solo un argomento, per esempio **Pianificazione** | Tutti gli argomenti |
| **Più recenti** | Cambia l’ordine in **Più scaricati, 30 giorni**, **Più scaricati, totale** o **Valutazione più alta**. Compare solo in un marketplace con account, e **Valutazione più alta** solo quando ci sono valutazioni. | Più recenti |

La ricerca esamina il titolo, la descrizione, l’autore, la lingua in inglese, gli argomenti, le abilità e il nome breve di ogni benchmark. Non esamina le domande. L’ordine delle parole, le maiuscole e gli accenti non contano, e basta una parte di una parola. Per esempio, `sql english` trova un benchmark su SQL in inglese, e `comprension` trova un titolo con la parola spagnola “comprensión”.

Il numero dopo una lingua o un argomento indica quanti benchmark dell’intero elenco vi appartengono. Gli altri filtri non cambiano quel numero. Gli argomenti con più benchmark compaiono per primi, fino a un massimo di 40. Ogni elenco compare solo se c’è più di una lingua o più di un argomento tra cui scegliere.

I tre filtri agiscono insieme. Una riga resta visibile solo se li soddisfa tutti. **Nessun risultato** significa che nessun benchmark li soddisfa. Usa meno parole, oppure scegli **Rimuovi filtri** per vedere di nuovo tutto.

I filtri restano invariati mentre apri un benchmark e torni all’elenco. All’avvio successivo sono di nuovo vuoti.

Con l’ordine **Più scaricati, totale**, i numeri della colonna **Download** contano tutti i download. Le barre mostrano sempre gli ultimi 30 giorni.

Nel terminale, usa `modelshot marketplace list --search WORDS`, `--topic NAME`, `--language en` o `--sort recent-downloads`.

### Dettagli del benchmark

Mostra l’autore, il numero e la difficoltà delle domande, i download, le valutazioni, la licenza e una domanda di esempio di un benchmark prima di scaricarlo.

| Parte | Contenuto |
| --- | --- |
| **Autore** | Il nome indicato dall’autore. Nessuno l’ha verificato. |
| **Pubblicato da** | L’account GitHub di chi ha inviato il benchmark. |
| **Pubblicazione** | Il giorno della prima versione. |
| **Versione** | La versione più recente. Se ce n’era una precedente, accanto compare il giorno dell’aggiornamento. |
| **Domande** | Quante sono, e quante sono facili, medie e difficili secondo l’autore. Sono i [livelli](#difficulty) 1, 2 e 3. |
| **Download** | Quante volte il benchmark è stato scaricato negli ultimi 30 giorni e in totale. Ogni barra è un giorno. Portaci sopra il puntatore per leggere la data e il numero. |
| **Valutazione** | La media, se ci sono almeno 5 valutazioni, e quante persone hanno dato ogni numero di stelle. |
| **Abilità valutate** | Di che cosa trattano le domande, con le parole dell’autore. |
| **Esempio di domanda** | Una domanda come la riceve un modello, senza la risposta. Una domanda lunga viene abbreviata. Il pulsante accanto al titolo la copia. |
| **Valutazione risposte** | Come le risposte ottengono i punti. Un benchmark può usare più metodi. |

In **Dettagli** c’è il resto:

| Riga | Contenuto |
| --- | --- |
| **Autore** | Il testo completo, se è troppo lungo per lo spazio sotto il titolo. |
| **Lingua** | La lingua delle domande. |
| **Argomenti** | Fino a cinque parole scelte dall’autore. Servono a [filtrare](#find-a-shared-benchmark) l’elenco. |
| **Domande** | Una di queste due frasi. **Sono le stesse in ogni snapshot.** significa che un nuovo test ripete tutte le domande e non ne aggiunge di nuove. **Ognuna ha delle varianti, quindi un nuovo test può porne di nuove.** significa che ogni domanda esiste in più varianti, quindi ottieni anche un [punteggio delle domande nuove](#fresh-score). |
| **Licenza** | Che cosa puoi fare con il testo. Vedi [Condividi benchmark](#share-your-own-benchmark). Le condizioni che le domande avevano già restano valide e sono riportate anche qui. |
| **Autore precedente** | Chi ha scritto le domande in precedenza, se il file lo indica. |
| **Dimensione** | La dimensione del file. |

I metodi di valutazione sono quelli disponibili quando [scrivi un benchmark](#grading-method):

| In Valutazione risposte | Che cosa conta |
| --- | --- |
| **Testo identico** | L’intera risposta deve coincidere lettera per lettera con quella attesa. |
| **Campi JSON** | La risposta è un elenco di valori con un nome, e ogni valore conta. |
| **Risposta breve** | Conta solo la risposta finale, quindi un modello può prima ragionare. |
| **Testo libero** | Ogni risposta viene giudicata in base ai suoi criteri, da te o da un modello giudice. |

Le opinioni degli altri si trovano in **Valutazioni**. Con un account, lì puoi anche [valutare](#rate-a-shared-benchmark) il benchmark. Un [elenco tuo](#share-your-own-benchmark) non ha account, quindi mancano **Pubblicato da**, **Download**, **Valutazione** e **Valutazioni**.

- **Vedi tutte le domande** apre tutte le domande con le risposte attese nell’[anteprima](#preview-a-benchmark). Se il benchmark non è nella tua libreria, Modelshot scarica il file a questo scopo e non lo conserva. **Indietro** torna a questa pagina.
- **Scarica** aggiunge il benchmark alla tua libreria. Vedi [Scarica benchmark condivisi](#download-a-shared-benchmark).
- **Segnala un problema** segnala ai moderatori una risposta sbagliata, un testo copiato o dati privati. Vedi [Segnala benchmark condivisi](#report-a-shared-benchmark). In un elenco tuo il pulsante manca.
- **Indietro** torna all’elenco.

Modelshot verifica che il file sia integro. Non può verificare che ogni risposta sia giusta, che una domanda sia equa o che il testo appartenga all’autore. Leggi le domande prima di fare affidamento su un punteggio.

Nel terminale, usa `modelshot marketplace show NAME`, e `modelshot marketplace ratings NAME` per le stelle e i commenti.

### Scarica benchmark condivisi

Verifica che il file corrisponda all’elenco del marketplace e aggiunge il benchmark alla tua libreria. Il download non avvia un’esecuzione.

1. Apri il benchmark nel marketplace e scegli **Scarica**. Il pulsante dice **Download in corso…** finché il file non è arrivato. Nel frattempo puoi lasciare la pagina. Se poi il download non riesce, il messaggio indica il benchmark: **Salvataggio nella tua libreria non riuscito: Reading SQL queries.**
2. Attendi il messaggio **è nella tua libreria**, che comincia con il titolo del benchmark.
3. Scegli **Usa in nuovo snapshot**, che sostituisce **Scarica**. Si apre [Nuovo snapshot](#new-snapshot) con questo benchmark selezionato. Non viene scelto un modello, non viene data un’autorizzazione e non viene inviata nessuna domanda.

Da quel momento il benchmark funziona senza connessione. Si trova anche in [La tua libreria](#your-library).

Prima di salvare, Modelshot confronta il checksum del file con quello dell’elenco. Un checksum è un codice che rivela se un file è stato modificato. Il file può avere al massimo 4 MiB, deve corrispondere alla descrizione e deve superare le stesse verifiche di un [benchmark importato](#import-a-benchmark). Contiene domande, risposte e regole di valutazione, mai un programma.

Nella stessa pagina, **Comando per il terminale** è il comando che scarica questo benchmark in un terminale. Il pulsante accanto lo copia. Apri **Nome e verifica**, subito sotto, per vedere tre dettagli:

- Il nome breve, per esempio `read-sql`. Serve nella [riga di comando](#marketplace-commands), e compare al posto del titolo nella tua libreria e negli snapshot.
- La versione.
- **SHA-256**, il checksum riportato nell’elenco.

Il checksum rivela un file danneggiato o sostituito. Non prova chi ha scritto il benchmark.

Se l’autore pubblica una nuova versione, nella pagina torna il pulsante **Scarica**. La nuova versione diventa una seconda voce nella tua libreria, e quella vecchia resta. Due snapshot si possono confrontare solo se hanno usato la stessa versione, quindi conserva quella vecchia finché vuoi ripeterla.

| Messaggio | Che cosa fare |
| --- | --- |
| **è diverso da quello dell’elenco. Aggiorna l’elenco e riprova.** | Torna indietro, scegli **Aggiorna** e scarica di nuovo. Se il messaggio ricompare, il file non è quello descritto nell’elenco. Non usarlo. |
| **il contenuto non corrisponde alla descrizione.** | Non usarlo, e [segnalalo](#report-a-shared-benchmark). |
| **il file è più grande del previsto.** | Come sopra. Non è stato salvato nulla. |
| **richiede una versione più recente di Modelshot.** | Installa una versione più recente. |
| **Verifica la connessione a Internet e riprova.** | Non è stato salvato nulla. Scegli di nuovo **Scarica** più tardi. |

> Un’esecuzione con un provider cloud invia a quel provider le domande del benchmark e può costare denaro. Il download di per sé non fa né l’una né l’altra cosa.

Nel terminale, usa `modelshot marketplace get NAME`.

### Condividi benchmark

Condividi un tuo benchmark come file, oppure aggiungilo a un elenco letto da un gruppo di lavoro. Modelshot non lo pubblica mai al posto tuo, quindi nulla diventa pubblico senza una tua azione.

Ci sono tre modi:

- **Il marketplace.** Chiunque lo usi può trovare il tuo benchmark. La pubblicazione avviene dall’app. Vedi [Pubblica benchmark](#publish-a-benchmark).
- **Un file per persone che conosci.** Apri il benchmark in [La tua libreria](#your-library), poi scegli **Condividi una copia** ed **Esporta benchmark…**. Invia il file come preferisci. Gli altri lo aprono con **Importa benchmark…**. Vedi [Esporta benchmark](#export-a-benchmark).
- **Un elenco tuo.** Una cartella su un disco condiviso o su un server web funziona come un marketplace. Trovi i passaggi più avanti.

Per creare un elenco tuo serve la [riga di comando](#command-line-basics):

1. Esporta il benchmark. Rileggi tutte le domande, le risposte, le spiegazioni e i criteri.
2. Crea una cartella vuota per l’elenco, per esempio `my-marketplace`.
3. Descrivi il benchmark con `modelshot marketplace prepare`. Indica un titolo, un riassunto, gli argomenti, il tuo nome come autore e una licenza.
4. Aggiungi il file descritto con `modelshot marketplace accept`. A quel punto il benchmark è nell’elenco.
5. Chiedi agli altri di impostare `MODELSHOT_MARKETPLACE` sulla cartella o sul suo indirizzo `https`. Troveranno il benchmark in **Marketplace**.

[Comandi per il marketplace](#marketplace-commands) contiene un esempio e tutte le opzioni.

La licenza indica agli altri che cosa possono fare con il tuo testo. Scegline una di queste cinque:

| Licenza | Che cosa consente |
| --- | --- |
| `CC-BY-4.0` | Chiunque può usare e modificare il testo se cita l’autore. È la licenza predefinita. |
| `CC0-1.0` | Chiunque può usare e modificare il testo senza condizioni. |
| `CC-BY-SA-4.0` | Come la prima, ma le modifiche condivise richiedono la stessa licenza. |
| `MIT` | Pensata per il software. L’avviso di copyright deve restare. |
| `Apache-2.0` | Pensata per il software, con l’autorizzazione a usare i brevetti. |

Concedi una licenza solo per un testo che hai scritto tu o che puoi cedere ad altri. Se il file indica già un autore o una licenza, Modelshot li conserva accanto ai tuoi. **Uso privato** e **Verifica le condizioni originali** non sono licenze, quindi la tua ne prende il posto.

> Chiunque possa leggere l’elenco può leggere ogni domanda, risposta attesa, spiegazione e criterio, e anche il tuo nome come autore, la fonte e le condizioni. Le copie già scaricate restano a chi le ha scaricate anche quando rimuovi il benchmark.

Gli snapshot, i risultati, le chiavi e gli altri tuoi benchmark non fanno parte del file. `prepare` rifiuta un testo che sembra una chiave API e segnala indirizzi email e cartelle di un computer personale. Non può trovare tutto ciò che è privato, quindi leggi il testo di persona.

Prima di condividere, tieni presente che:

- Le risposte di un benchmark pubblico possono finire nell’addestramento di un modello. Il benchmark misura allora la memoria. Non pubblicare un test di cui vuoi poterti fidare a lungo.
- Se il nome dell’autore o le condizioni sono diversi, la copia condivisa è un benchmark a sé. I suoi snapshot non si possono confrontare con quelli del file iniziale. Scarica la copia condivisa e da quel momento usa quella.

Nel terminale, `modelshot marketplace prepare BENCHMARK` descrive un benchmark e scrive il file da pubblicare in un elenco. `modelshot marketplace accept` lo aggiunge a una cartella. `modelshot marketplace publish` lo invia a un marketplace con account, come spiega il prossimo capitolo.

## Pubblica e valuta benchmark

Con un account nel marketplace pubblichi i tuoi benchmark, valuti quelli degli altri e vedi le tue segnalazioni. Questo capitolo va dal primo accesso al lavoro di un moderatore. Per cercare, leggere e scaricare un benchmark non serve mai un account.

Un [elenco tuo](#share-your-own-benchmark) non ha account, quindi lì mancano i pulsanti descritti in questo capitolo. Puoi comunque cercarne e scaricarne i benchmark.

### Accedi al marketplace

Accedi con il tuo account GitHub, nella pagina di GitHub e con un breve codice. Modelshot non vede mai la tua password.

1. Nella pagina **Marketplace** scegli **Accedi**, poi **Continua con GitHub**. Compare un codice.
2. Scegli **Copia il codice e apri GitHub**. Il browser apre `https://github.com/login/device`. Incolla lì il codice.
3. GitHub mostra quale app fa la richiesta. Continua solo se è **Modelshot Marketplace** e se hai appena avviato tu l’accesso. L’app chiede soltanto i tuoi dati pubblici.
4. Torna a Modelshot. La pagina prosegue da sola.

> Non inserire mai un codice che ti è stato inviato da qualcuno. Quella persona otterrebbe l’accesso a tuo nome.

Il marketplace riceve il tuo nome GitHub, l’ID e la data di creazione del tuo account. Gli altri vedono il tuo nome accanto a ciò che pubblichi e valuti. Se GitHub rifiuta il codice, o se il codice è scaduto, scegli di nuovo **Continua con GitHub** per ottenerne un altro.

L’accesso resta attivo per 90 giorni, anche nel terminale sullo stesso computer. È conservato in un file privato nella sottocartella `marketplace` della [cartella dei dati](#data-folder), e viene inviato solo al marketplace che lo ha rilasciato. Dopo un accesso dal terminale, scegli **Accedi** o **Aggiorna** in una finestra aperta per usare lo stesso accesso.

**Disconnetti** in **Il tuo account** termina l’accesso su questo computer, anche senza connessione. Le pubblicazioni, le valutazioni e le segnalazioni non inviate vengono eliminate, dopo una richiesta di conferma se ce ne sono. Se l’accesso è attivo su più computer, la pagina lo indica e offre **Disconnetti ovunque**. Usalo se un computer è stato perso o è condiviso. Se non arriva una risposta, la pagina avverte che l’operazione potrebbe essere stata eseguita, e legge di nuovo il tuo account per mostrarne lo stato attuale.

Nel terminale: `modelshot marketplace login`, `modelshot marketplace logout` e `modelshot marketplace logout --everywhere`.

### Account del marketplace

La pagina del tuo account mostra i benchmark, le valutazioni e le segnalazioni che nel marketplace riportano il tuo nome, e permette di ritirarli.

Scegli **Il tuo account** nella pagina **Marketplace**. Contiene fino a tre elenchi:

- **I tuoi benchmark** contiene ogni versione che hai inviato, con il suo stato. **In attesa di approvazione** significa che una persona deve ancora leggerla. **Nascosto da un moderatore** è accompagnato dal motivo.
- **Le tue valutazioni** contiene le tue stelle e i tuoi commenti.
- **Le tue segnalazioni** contiene le segnalazioni che hai inviato con il tuo nome, e indica se un moderatore le ha chiuse.

**Elimina…** accanto a una valutazione o a una segnalazione chiede ancora conferma prima di eliminarla. Per una valutazione nascosta da un moderatore, al suo posto c’è **Elimina commento…**, che lascia le stelle nascoste.

**Ritira…** ritira una versione. Nessuno può più scaricarla, ma le copie già scaricate restano a chi le ha. Una versione che era pubblica resta nel tuo elenco e non si può riutilizzare, quindi una correzione richiede un numero di versione più alto, per esempio 1.1 dopo 1.0. Anche una valutazione nascosta da un moderatore resta nell’elenco dopo che l’hai eliminata.

**Elimina il tuo account** rimuove subito e definitivamente il tuo nome, le tue valutazioni e ogni benchmark che hai pubblicato nel marketplace. I nomi dei benchmark che erano pubblici restano occupati, anche per te, così nessuno può spacciarsi per te. Su questo computer non cambia nulla. **Dati conservati** apre la pagina del marketplace che elenca ciò che rimane. Se non arriva una risposta, Modelshot controlla di nuovo il tuo account. Se non esiste più, si apre la pagina **Accedi**, che avverte che un nuovo accesso creerebbe un nuovo account.

Se un moderatore ha chiuso il tuo account, puoi ancora vederlo ed eliminarne il contenuto. Non puoi più pubblicare né valutare. La pagina con le condizioni spiega come presentare un’obiezione.

Nel terminale: `modelshot marketplace account`, `modelshot marketplace withdraw NAME VERSION` e `modelshot marketplace delete-account`.

### Pubblica benchmark

La pubblicazione inserisce un tuo benchmark nel marketplace, dove chiunque può leggerne tutte le domande e le risposte, scaricarlo e valutarlo.

Nulla lascia questo computer finché, alla fine, non scegli **Pubblica**.

> Le copie già scaricate restano a chi le ha. Prima di pubblicare rileggi le domande, e cerca nomi, indirizzi e testi che appartengono al tuo datore di lavoro o ai tuoi clienti.

1. Salva il benchmark nella [tua libreria](#your-library).
2. Nella pagina **Marketplace** scegli **Pubblica benchmark**, e selezionalo dall’elenco. Lo stesso modulo si apre con **Pubblica nel marketplace…** in **Condividi una copia** di un benchmark.
3. Descrivilo. La ricerca usa il titolo, la frase su che cosa misura e gli argomenti.
4. Scegli che cosa possono farne gli altri, spunta entrambe le caselle e scegli **Pubblica**.

| Campo | Valori ammessi |
| --- | --- |
| **Titolo** | Da 3 a 80 caratteri, senza spazi all’inizio o alla fine. Nessun altro benchmark può avere lo stesso titolo. |
| **Descrizione** | Da 20 a 280 caratteri |
| **Argomenti, separati da virgole** | Da 1 a 5, per esempio `math, everyday life` |
| **Lingua delle domande** | La lingua in cui sono scritte. All’inizio è l’inglese. Chi cerca la usa come filtro. |
| **Autore, visibile a tutti** | Un nome a tua scelta. Il tuo nome GitHub compare in ogni caso come quello di chi pubblica. |
| **Licenza** | Che cosa possono fare gli altri con il testo. Vedi [le cinque licenze disponibili](#share-your-own-benchmark). |
| **Nome** e **Versione** | Lettere senza accenti, cifre, trattini, trattini bassi e punti. Dopo la pubblicazione, il nome appartiene a te. |

**Verifica quanto segue.** elenca indirizzi email, percorsi personali e testo che sembra una chiave. Una chiave blocca la pubblicazione. Lo stesso vale per una chiave API inserita dopo l’avvio di Modelshot, qualunque aspetto abbia. Il resto spetta al tuo giudizio. Nessuna verifica trova tutto.

Se il benchmark indica un altro autore o altre condizioni, quei riconoscimenti restano nel file, e il modulo lo segnala. Spunta **È opera mia** solo se anche il nome precedente è tuo.

Finché una persona non ha approvato un tuo benchmark, tutto ciò che invii resta in attesa, con un massimo di tre versioni alla volta. Trovi l’esito in **Il tuo account**. In seguito, i nuovi benchmark compaiono subito, a meno che un moderatore non abbia dovuto nascondere in precedenza qualcosa di tuo o le stesse domande.

Una versione pubblicata non cambia mai. Per correggerla, pubblicala di nuovo con lo stesso nome e un numero di versione più alto, per esempio 1.1 dopo 1.0. Un account può pubblicare 10 versioni al giorno e occupare 10 MB in tutto. Un singolo file può arrivare a 1 MB.

Nel terminale: `modelshot marketplace prepare` scrive il file e `modelshot marketplace publish` lo invia. Vedi [Comandi per l’account del marketplace](#marketplace-account-commands).

### Valuta benchmark condivisi

Assegna a un benchmark da una a cinque stelle, e scrivi in poche parole che cosa andava bene o male. La tua valutazione aiuta gli altri a scegliere, ed è pubblica con il tuo nome GitHub.

Apri un benchmark nella pagina **Marketplace** e scendi fino a **Valutazioni**. Scegli le stelle, scrivi se vuoi un commento di massimo 500 caratteri, e scegli **Pubblica valutazione**. Puoi modificarla in qualsiasi momento. **Elimina…** chiede ancora conferma prima di eliminarla.

- Valuta solo i benchmark che hai usato. Le stelle riguardano le domande, non il modello che ha risposto.
- Non puoi valutare un tuo benchmark.
- Il tuo account GitHub deve avere almeno 30 giorni.
- Un moderatore può nascondere un commento che viola le condizioni. Il motivo compare al suo posto e in **Il tuo account**.

Nell’elenco dei benchmark una nuova valutazione compare entro circa dieci minuti. La media richiede almeno 5 valutazioni, perché una sola dice poco. **Valutazione più alta** mette in fondo i benchmark che ne hanno meno di 5. Per gli altri tiene conto anche del numero di valutazioni, quindi poche ottime pesano meno di molte buone.

Le valutazioni sono opinioni. Leggi le domande di persona prima di fare affidamento su un punteggio.

Nel terminale: `modelshot marketplace rate`, `modelshot marketplace unrate` e `modelshot marketplace ratings`.

### Segnala benchmark condivisi

Segnala ai moderatori una risposta sbagliata, un’opera copiata, dati privati o contenuti dannosi. Puoi farlo senza un account, e chi ha pubblicato il benchmark non viene a sapere chi lo ha segnalato.

Apri il benchmark nella pagina **Marketplace**, scegli **Segnala un problema** in fondo, seleziona il motivo e scrivi che cosa non va. Indica la domanda, così è possibile trovarla. **Invia segnalazione** si attiva dopo 10 caratteri.

Se hai effettuato l’accesso, la segnalazione contiene il tuo nome GitHub, visibile solo ai moderatori. Per ometterlo, togli la spunta a **Inviala con il mio nome GitHub**. Puoi eliminare una segnalazione con il tuo nome in **Il tuo account**. Una segnalazione senza nome non si può eliminare, perché nessuno può sapere che è tua.

Ogni segnalazione viene letta da una persona. Una segnalazione che ha ricevuto risposta viene eliminata dopo 90 giorni.

Un elenco tuo non ha questo pulsante, quindi avvisa chi lo gestisce.

Nel terminale: `modelshot marketplace report` e `modelshot marketplace unreport`.

### Pagina Moderazione

I moderatori leggono i nuovi benchmark prima che vengano pubblicati, e rispondono alle segnalazioni degli altri. Nessun altro vede questa pagina.

Scegli **Moderazione** in **Il tuo account**. La pagina contiene due elenchi.

**In attesa di approvazione** contiene tutto ciò che proviene da account senza un benchmark approvato. I benchmark successivi di un account restano in attesa qui solo se un moderatore ha dovuto nascondere in precedenza qualcosa di quell’account o le stesse domande. **Vedi tutte le domande** ne apre uno, e solo allora puoi scegliere **Approva**. Viene pubblicato esattamente il file che hai letto. Se nel frattempo chi lo ha inviato lo ha modificato, la pagina lo segnala e devi leggerlo di nuovo. Non puoi approvare un benchmark se un altro benchmark pubblico ha già lo stesso titolo o le stesse domande. **Rifiuta…** chiede il motivo, e Modelshot non può annullare l’operazione.

**Segnalazioni** contiene le segnalazioni aperte, raggruppate per versione. **Nascondilo…** toglie il benchmark dal marketplace e chiude le segnalazioni aperte su ciò che nasconde. Scegli **Nascondi tutte le versioni** se il problema le riguarda tutte. **Chiudi segnalazioni** risponde alle segnalazioni e non cambia nient’altro.

Modelshot non può annullare questa operazione. Un benchmark nascosto torna visibile solo se chi lo ha pubblicato invia una versione corretta e tu la approvi.

**Nascondi…** accanto a una valutazione nel marketplace nasconde quella valutazione. Modelshot non può annullare nemmeno questa operazione.

Un motivo contiene almeno 10 caratteri e viene letto dalla persona interessata. Scrivi che cosa non va e come si può correggere.

**Chiudi account…** nasconde tutto ciò che un account ha pubblicato e valutato e chiude le segnalazioni aperte che lo riguardano. Quella persona non può più partecipare. Modelshot non può annullare questa operazione. Usala per abusi ripetuti o gravi. Qui non puoi chiudere il tuo account.

Nel terminale: `modelshot marketplace moderate`, con `list`, `read`, `approve`, `hide`, `ratings`, `hide-rating`, `close-reports` e `close-account`.

## Crea benchmark

Crea un benchmark con le tue domande e le risposte attese. Modelshot lo esegue, valuta le risposte e lo ripete a ogni nuovo test.

Bastano una domanda e la risposta. Tutto il resto ha un valore predefinito utilizzabile, che puoi cambiare in seguito. [Editor di benchmark](#benchmark-editor) spiega passo per passo come creare un primo benchmark.

### Nuovo benchmark

Seleziona il metodo di valutazione adatto alla maggior parte delle domande, importa domande da un foglio di calcolo o parti da un esempio.

La pagina si apre con **Nuovo benchmark** nella pagina [Benchmark](#benchmarks-page). Puoi aprirla anche in altri tre modi: con **Scrivi nuovo benchmark** in **I tuoi** in un nuovo snapshot, con **Scrivi le tue domande** nella pagina **Snapshot**, se è vuota, o nei [Primi passi](#first-steps), se sono aperti, e con **Nuovo benchmark** nella [ricerca](#search).

In **Metodo di valutazione** ci sono tre scelte:

| Scelta | Quando usarla | Come vengono valutate le risposte |
| --- | --- | --- |
| **Risposte brevi** | La risposta è una parola, un numero o una lettera, per esempio `Paris`, `85` o `B` | **Risposta breve** |
| **Risposte a testo libero** | Chiedi un tema, un riassunto, una traduzione o un’email | **Testo libero** |
| **Risposte JSON** | La risposta verrà letta da un altro programma, o vuoi più valori insieme | **Campi JSON** |

La prima opzione è adatta alla maggior parte delle domande. È quella che richiede meno lavoro, perché Modelshot valuta ogni risposta al posto tuo.

La scelta determina solo come viene valutata la prima domanda. Puoi cambiare metodo per ogni domanda con [Metodo di valutazione](#grading-method), che offre anche **Testo identico**.

In **Importazione o esempio** ce ne sono altre due:

| Scelta | Che cosa si apre |
| --- | --- |
| **Incolla domande da un foglio di calcolo** | Una pagina per due colonne, la domanda e la risposta, o per un file CSV. Vedi [Importa da foglio di calcolo](#import-from-a-spreadsheet). Le domande vengono valutate come risposta breve. |
| **Modifica un esempio** | Un benchmark con il nome **Everyday questions** e tre domande con le risposte. Leggile, sostituiscile con le tue, o salvale così come sono per vedere come funziona. |

Per incollare domande che vuoi giudicare tu, scegli prima **Risposte a testo libero**, e poi **Incolla da foglio di calcolo** nel modulo che si apre. La seconda colonna indica allora che cosa deve fare una buona risposta.

**Indietro** apre l’elenco dei benchmark. Se hai una bozza non ancora salvata, compare al posto di questa pagina. Salvala o abbandonala prima di cominciarne un’altra.

Nel terminale, `modelshot benchmark new --out quiz.json` scrive un foglio da compilare con il tuo editor.

### Editor di benchmark

Permette di modificare il nome, le domande, le risposte attese e i metodi di valutazione di un benchmark. Non viene inviato nulla a un modello.

Segui una volta questi passaggi con l’esempio. Non hanno alcun costo.

1. Nella pagina **Benchmark** scegli **Nuovo benchmark**, poi **Risposte brevi**.
2. Scrivi un **Nome**, per esempio `Delivery desk`.
3. In **Domanda**, incolla il primo testo riportato sotto. In **Risposta corretta**, scrivi `Wednesday`.
4. In **Prova una risposta**, scrivi `The answer is: wednesday.` Compare **Corretta. Punteggio pieno.**
5. Scegli **Aggiungi domanda**. Incolla il secondo testo riportato sotto, e scrivi `135` come risposta corretta.
6. Scegli **Salva benchmark**. Se manca qualcosa, la pagina [indica che cosa e ti porta lì](#save-a-benchmark).
7. Scegli **Usa in nuovo snapshot**. Seleziona **Simulazione** come provider e **Tutte corrette** in **Risposte simulate**. Poi scegli **Crea snapshot**. È gratuito e non invia nulla. Tutte le risposte sono giuste, perché la simulazione copia le tue. Questo prova che il benchmark funziona, non che le tue risposte siano giuste.
8. Per misurare un modello reale, crea un altro snapshot con un [provider](#provider) diverso. Vedi le domande prima che venga inviato qualcosa.

La prima domanda:

```
A parcel leaves on Friday and arrives 3 working days later.
The day it leaves does not count.
Saturday and Sunday are not working days.
On which weekday does it arrive?
```

La seconda domanda:

```
Ana orders 3 chairs at 40 euros each. Delivery costs 15 euros.
What does she pay in euros? Give the number without the unit.
```

La pagina si chiama **Nuovo benchmark** quando ne scrivi uno nuovo, e **Modifica benchmark** quando ne modifichi uno esistente. È composta da:

| Parte | Funzione |
| --- | --- |
| **Nome** | Il nome del benchmark nella tua libreria, in un nuovo snapshot e nei risultati. |
| **Domande** | Una riga per ogni domanda. Scegli una riga per aprirla o chiuderla. Il suo nome è la prima riga della domanda. |
| **Sposta su** | La freccia su una riga sposta la domanda di un posto verso l’alto. Uno snapshot pone le domande in quest’ordine. |
| **Rimuovi** | La X su una riga toglie la domanda. **Annulla rimozione** sotto l’elenco la riporta al suo posto. Puoi annullare più rimozioni, a partire dall’ultima. |
| **Aggiungi domanda** | Aggiunge in fondo una domanda vuota e la apre. Ha lo stesso metodo di valutazione della precedente. |
| **Incolla da foglio di calcolo** | Aggiunge [molte domande in una volta](#import-from-a-spreadsheet). |
| **Altre opzioni** | Contiene [Versione e riconoscimenti](#version-and-credits) e le [varianti delle domande](#question-versions). |

Nel file un nome può contenere lettere dalla A alla Z, cifre, trattini, trattini bassi e punti, fino a 64 caratteri in tutto. Puoi scrivere qualsiasi nome. Se nel file deve cambiare, la riga sotto mostra come, per esempio **Verrà mostrato come “Historia-de-Espana”.** per `Historia de España`.

Quando modifichi un benchmark con due o più domande, ogni riga ha una casella. Nella nuova versione entrano solo le domande con la spunta. **Seleziona tutte** e **Deseleziona tutte** cambiano tutte le caselle, e il conteggio accanto, per esempio **3 di 3 selezionate**, mostra il risultato. Una domanda senza spunta resta nella bozza e non viene verificata. Un messaggio indica quante domande mancano nella nuova versione. La versione precedente le mantiene tutte.

Un benchmark può contenere fino a 50 domande. A quel punto i pulsanti che ne aggiungono altre non compaiono più.

Quante domande servono? Ogni domanda ha lo stesso peso, quindi con 2 domande un errore costa metà del punteggio, e con 20 costa 5 punti su 100. Quando [confronti due snapshot](#interpreting-score-changes), meno di 6 domande non bastano mai a mostrare che una variazione è improbabile per solo effetto del caso. Per un intervallo di confidenza della variazione ne servono almeno 12. Prevedine quindi 12 o più.

> Una bozza non è salvata finché non salvi il benchmark. Se visiti altre pagine, la bozza resta. Se scegli **Indietro** con modifiche non salvate, compare **Eliminare le modifiche non salvate?** Scegli **Continua a modificare** per proseguire, o **Elimina bozza** per rinunciarvi. Anche se chiudi la finestra, Modelshot chiede conferma. Vedi [Chiusura di Modelshot](#closing-modelshot).

Nel terminale, `modelshot benchmark edit NAME --out quiz.json` scrive le domande in un foglio da modificare con il tuo editor, e `modelshot benchmark save quiz.json` lo salva.

### Domanda e risposta

Ogni domanda ha un prompt, una risposta attesa e una spiegazione facoltativa. Al modello viene inviato solo il prompt.

**Domanda** è tutto ciò che riceve il modello, insieme a un [prompt di sistema](#system-prompt) se ne hai impostato uno. Il modello non sa nulla di te, delle altre domande né delle esecuzioni precedenti. Perciò una buona domanda:

- Fornisce tutti i dati necessari, con le unità.
- Ha una sola risposta giusta, che hai verificato di persona.
- Indica come arrotondare, che cosa fare in caso di parità e in quale forma scrivere la risposta.
- Somiglia al lavoro che vuoi affidare al modello.
- È abbastanza difficile da far sbagliare alcuni modelli. Se tutte le risposte sono giuste, un modello migliore non può distinguersi.

Per esempio, `When does the parcel arrive?` è debole, perché il modello non sa quando il pacco è partito. `A parcel leaves on Friday and arrives 3 working days later. On which weekday does it arrive?` contiene invece ciò che serve per rispondere.

Il nome del secondo campo dipende dal [metodo di valutazione](#grading-method):

| Campo | Si usa con | Che cosa scrivere |
| --- | --- | --- |
| **Risposta corretta** | **Risposta breve** | Solo la risposta, su una riga, per esempio `Wednesday` o `135` |
| **Testo identico** | **Testo identico** | L’intera risposta, lettera per lettera |
| **Risposta corretta in formato JSON** | **Campi JSON** | Un oggetto JSON, per esempio `{"city": "Paris"}` |
| **Esempio di buona risposta (facoltativo)** | **Testo libero** | Un esempio che aiuta chi giudica |

Modelshot confronta ogni risposta con questo testo, tranne nell’ultimo caso, in cui decide una persona. Se il testo è sbagliato, risposte giuste risultano sbagliate, e Modelshot non può accorgersene. Risolvi la domanda due volte, oppure chiedi a un’altra persona.

**Spiegazione (facoltativa)** è una nota, per esempio `Monday is day 1, Tuesday is day 2, Wednesday is day 3.` I risultati la mostrano sotto la risposta attesa, così anche dopo mesi puoi capire perché una risposta era sbagliata senza risolvere di nuovo la domanda. Se la lasci vuota, i risultati riportano **L’autore non ha fornito una spiegazione.** al suo posto.

Una domanda può arrivare a 96 KiB, una risposta a 8 KiB e una nota a 4 KiB. Un KiB corrisponde a 1.024 byte. Una lettera semplice occupa un byte e una accentata due, quindi 96 KiB sono circa 98.000 lettere semplici. In un benchmark non possono esserci due domande uguali.

> Quando esegui il benchmark, ogni domanda viene inviata al provider che scegli. La risposta e la nota restano sul tuo computer, ma può leggerle chiunque riceva il file di benchmark, uno snapshot che lo ha usato o un report completo di quello snapshot. Non inserire nomi, password o altri dati privati.

C’è un’eccezione. Il [giudice IA](#ai-judge), che avvii tu dalla riga di comando, invia la domanda, la risposta del modello, la tua risposta e i criteri di giudizio al modello che giudica.

Nel terminale, il foglio ha i campi `question`, `answer` ed `explanation`. Vedi [Comandi per i benchmark](#benchmark-commands).

### Metodo di valutazione

Imposta come viene valutata la risposta: risposta breve, testo identico, campi JSON o testo libero. Ogni domanda può usare un metodo diverso.

| Scelta | Adatta a | Punti |
| --- | --- | --- |
| **Risposta breve** | Una parola, un numero o una lettera, anche dopo una lunga spiegazione | 1 o nessuno |
| **Testo identico** | Un codice o una frase fissa, quando il test riguarda proprio la forma | 1 o nessuno |
| **Campi JSON** | Più valori insieme | 1 per la forma e 1 per ogni valore giusto |
| **Testo libero** | Temi, riassunti, traduzioni e altri testi liberi | 1 per ogni criterio che elenchi |

I punti ottenuti in una domanda vengono divisi per quelli disponibili, quindi ogni domanda ha lo stesso peso. Un nuovo benchmark comincia con il metodo scelto in [Nuovo benchmark](#new-benchmark), e una nuova domanda con quello della domanda precedente. Verifica la scelta con [Prova una risposta](#test-an-answer).

**Risposta breve** legge la risposta finale del modello. Il modello può annunciarla, come in `The answer is: 42`, `Answer: 42`, `<answer>42</answer>` o `\boxed{42}`. Valgono anche le stesse parole in spagnolo, francese, tedesco, portoghese e italiano, per esempio `Respuesta: 42`. Se il modello non ne annuncia nessuna, la risposta deve essere da sola nella prima o nell’ultima riga, oppure in una frase che non dice altro o ripete soltanto la domanda, come `So it is 42.` o `The capital of France is Paris.` Conta anche ciò che il modello dice dopo la risposta. Una risposta nuova, come `Corrected answer: 43`, prende il posto della precedente. Se il modello la ritira soltanto, o ne dà due senza dire quale sia quella finale, non ne conta nessuna. Una risposta con una condizione, come in `If you count both days, the answer is 43`, conta solo se non ce n’è un’altra.

| Risposta corretta | Risposta del modello | Risultato |
| --- | --- | --- |
| `Paris` | `It lies on the Seine. The answer is: paris.` | Giusta |
| `Paris` | `Paris` | Giusta |
| `Paris` | `**Answer:** Paris` | Giusta |
| `Paris` | `Many people would say Paris` | Nessun punto, la soluzione non è isolata |
| `Paris` | `The answer is: Paris, France` | Nessun punto, c’è un’altra parola |
| `42` | `$\boxed{42}$` | Giusta, LaTeX indica così una risposta |
| `42` | `The answer is: 42 or 43` | Nessun punto, ci sono due risposte |
| `42` | `The answer is: 42. No, wait: 41` | Nessun punto, il modello ritira la risposta |
| `85` | `The answer is: 85.0` | Giusta, i numeri sono uguali |
| `1000` | `The answer is: 1,000` | Giusta, il separatore delle migliaia non conta |
| `10.5` | `The answer is: 10,5` | Giusta, il segno decimale non conta |
| `0.25` | `The answer is: 1/4` | Giusta, i valori sono uguali |
| `7` | `The answer is: seven` | Giusta, i numeri in lettere valgono fino a venti |
| `08:30` | `The answer is: 8:30` | Giusta, il primo zero non conta |
| `08:30` | `The answer is: 8:30 AM` | Giusta, è la stessa ora |
| `15 March 2024` | `The answer is: March 15, 2024` | Giusta, è la stessa data |
| `Ana, Ben, Eva` | `The answer is: Ana, Ben and Eva` | Giusta, è lo stesso elenco |
| `Velázquez` | `The answer is: Velazquez` | Nessun punto, manca l’accento |

Non contano le maiuscole, un punto finale, il grassetto, i segni di LaTeX, il formato di un numero e un `about` davanti. I numeri vengono confrontati in base al valore, quindi `1/4` e `25%` sono giusti per `0.25`. Un valore arrotondato è un altro valore, quindi `0.33` non è giusto per `1/3`. I numeri scritti in lettere valgono fino a venti: `seven` è giusto per `7`, ma `forty-two` non lo è per `42`. Le date e le ore valgono in qualsiasi forma comune, quindi `8:30 PM` è giusta per `20:30`. Se la domanda ne chiede una, come in `Use the form YYYY-MM-DD.`, vale solo quella. `5/4/2024` può essere in aprile o in maggio, quindi deve essere scritta allo stesso modo. Contano invece gli accenti e le parole in più, e `1:25` non è `85 minutes`. Indica nella domanda quale forma e quale lingua ti aspetti. `1,234` e `1.234` valgono più di mille in alcuni paesi e sono un numero decimale in altri, quindi una risposta del modello con uno dei due è giusta per `1234` e per `1.234`. Nella tua risposta scrivi le migliaia senza separatore e i decimali con un punto. Se la tua risposta è un numero come `1.234`, un messaggio avvisa che viene letto come un numero decimale.

Con le unità, le opzioni e le frasi intere conta anche la domanda:

| Domanda | Risposta corretta | Risposta del modello | Risultato |
| --- | --- | --- | --- |
| `How many minutes does it take?` | `85` | `85 minutes` | Giusta, la domanda indica l’unità |
| `How long does it take?` | `85` | `85 minutes` | Giusta, la tua risposta non ha unità, quindi decide il numero |
| `How long does it take?` | `85 minutes` | `85` | Nessun punto, la domanda non indica nessuna unità |
| `A car drives 150 km in 2 hours. What is its speed?` | `75` | `75 mph` | Nessun punto, la domanda usa i chilometri |
| `How long does it take?` | `85 minutes` | `1 hour 25 minutes` | Giusta, è la stessa quantità |
| `How many minutes does it take?` | `85 minutes` | `1 hour 25 minutes` | Nessun punto, la domanda chiede i minuti |
| `Which one is a mammal? A) Shark B) Dolphin` | `B` | `Dolphin` | Giusta, è il testo dell’opzione B |
| `Which one is a mammal? A) Shark B) Dolphin` | `B` | `A) Dolphin` | Nessun punto, A è un’altra opzione |
| `What is the capital of France?` | `Paris` | `The capital of France is Paris.` | Giusta, la frase ripete la domanda |
| `Where is the key?` | `kitchen` | `in the kitchen` | Giusta, le piccole parole davanti non contano |
| `What does print("Yes") show?` | `Yes` | `yes` | Nessun punto, nell’output di un programma le maiuscole contano |
| `Which version is installed?` | `3.10` | `3.1` | Nessun punto, una versione non è un numero decimale |
| `Solve x² − 5x + 6 = 0.` | `2, 3` | `x = 3 or x = 2` | Giusta, le soluzioni possono essere in qualsiasi ordine |

Per questo, indica l’unità nella domanda, come in `How many minutes?` o `Give the price in euros.` Se la domanda lascia aperta l’unità, scrivila nella tua risposta, perché altrimenti si controlla solo il numero. Scrivi le opzioni come elenco, ciascuna con la sua lettera o il suo numero, come `A) Shark`.

**Chiedi al modello di finire con “The answer is: …”** aggiunge una riga dopo la domanda: `End your reply with one line in this form: The answer is: X`. Il modello sa allora dove mettere la soluzione, e può spiegarla prima. Lascia la spunta, a meno che la domanda non lo chieda già. La riga fa parte della domanda, quindi viene inviata, salvata e mostrata nell’anteprima. È in inglese, anche quando la domanda non lo è. La casella è spuntata in una nuova domanda, e anche quando passi da un altro metodo a **Risposta breve**.

**Testo identico** richiede gli stessi caratteri e nient’altro, con le stesse maiuscole, gli stessi spazi e gli stessi a capo. Per `Wednesday`, la risposta `Wednesday` è giusta. `wednesday`, `Wednesday.`, `"Wednesday"` e `It is Wednesday` non ottengono punti. Termina la domanda con una frase come `Reply with the weekday and nothing else.` Se il tuo testo comincia o finisce con uno spazio o una riga vuota, un messaggio lo segnala, perché deve averli anche la risposta del modello.

**Campi JSON** serve per i dati. JSON è un modo di scrivere valori con un nome tra parentesi graffe, e ogni valore con un nome è un campo. Se la risposta corretta è `{"chairs": 3, "total": 135}`, la risposta di un modello può ottenere 3 punti:

| Risposta del modello | Punti | Motivo |
| --- | --- | --- |
| `{"total": 135, "chairs": 3}` | 3 su 3 | L’ordine non conta |
| `{"chairs": 3, "total": 120}` | 2 su 3 | Un valore è sbagliato |
| `{"chairs": 3, "total": "135"}` | 2 su 3 | Un numero tra virgolette è testo, non un numero |
| `{"chairs": 3, "total": 135.0}` | 2 su 3 | `135` e `135.0` contano come diversi |
| `{"chairs": 3, "total": 135, "currency": "EUR"}` | 2 su 3 | La forma ha un campo di troppo |
| `{"chairs": 3}` | 1 su 3 | Si perdono la forma e un valore |
| `The order is {"chairs": 3, "total": 135}` | 0 su 3 | C’è del testo intorno all’oggetto |

Anche tre accenti gravi intorno all’oggetto, che molti modelli aggiungono, fanno perdere tutti i punti. Perciò indica i campi nella domanda e terminala con `Return only the JSON object, without a code block.` Il testo di un valore deve corrispondere lettera per lettera, maiuscole comprese, e in un elenco conta l’ordine. La risposta corretta deve avere da 1 a 12 campi. I loro nomi possono contenere fino a 64 caratteri tra lettere dalla A alla Z, cifre, trattini, trattini bassi e punti.

**Testo libero** non assegna da solo un punteggio. Modelshot raccoglie le risposte, che poi valuti una per una con [Valuta una risposta](#review-an-answer), oppure con il [giudice IA](#ai-judge) dalla riga di comando. Fino ad allora la risposta non ha una valutazione ed è esclusa dalla media. In **Criteri**, scrivi un criterio in ogni campo, per esempio `Names the two causes` o `Has fewer than 100 words`. **Aggiungi criterio** aggiunge un campo, fino a 12, e la X ne rimuove uno. Ogni criterio può arrivare a 1 KiB. Scrivi criteri a cui si può rispondere con sì o no, così due persone arrivano allo stesso risultato.

Nel terminale, il metodo è indicato dal campo `rule` del foglio, con `short`, `exact`, `json` o `written`. `modelshot benchmark new --rule exact --out quiz.json` scrive un foglio con questa regola. Con `--from FILE` imposta la regola per tutte le domande del file.

### Prova una risposta

Valuta una risposta di prova con le stesse regole di un’esecuzione. La risposta di prova non viene inviata né salvata.

Il campo è presente per ogni domanda che Modelshot valuta da solo. Manca con **Testo libero**. Il risultato compare quando sono compilate sia la risposta corretta sia quella di prova.

| Messaggio | Significato |
| --- | --- |
| **Corretta. Punteggio pieno.** | Questa risposta ottiene tutti i punti. |
| **Nessun punto. La risposta finale è diversa.** | Modelshot ha letto una soluzione diversa dalla tua. Cerca una parola in più o un accento mancante. |
| **Nessun punto. Cambia solo l’unità.** e che cosa fare | Il numero è il tuo, ma solo una delle due risposte ha un’unità. Indica l’unità nella domanda. |
| **Nessun punto. Il modello dà più di una risposta finale.** | Il modello si corregge, come in `42. Actually, 41.`, e Modelshot non può sapere quale risposta conta. |
| **Nessun punto. Il testo deve contenere solo la risposta, oppure terminare con “The answer is: …”.** | La risposta è una frase, e Modelshot non può sapere quale parte è la soluzione. |
| **Nessun punto. Il testo è diverso. Contano anche gli spazi e i segni.** | Con **Testo identico** conta ogni carattere. |
| **Nessun punto. Deve essere un unico oggetto JSON con esattamente questi campi.** | Con **Campi JSON** c’è altro testo, oppure manca un campo o ce n’è uno di troppo. |
| **2 di 3 punti. total dovrebbe essere 135.** | Con **Campi JSON** questo valore è diverso. Gli altri ottengono i loro punti. |

Vedi [Metodo di valutazione](#grading-method) per i punti di ogni metodo.

Non provare solo la risposta perfetta. Prova per esempio:

- La tua risposta all’interno di una frase completa.
- La risposta con l’unità, o senza l’accento.
- Una risposta sbagliata ma simile. Non deve ottenere punti.

Se una buona risposta non ottiene punti, modifica la domanda in modo che richieda una forma più chiara, oppure scegli un altro metodo di valutazione.

Il campo accetta una risposta di più righe, quindi puoi incollarla così come l’ha scritta il modello. In un benchmark con [più varianti](#question-versions), la risposta di prova viene confrontata con quella della **Variante 1**.

Nel terminale, usa `modelshot benchmark try FILE --question 3 --answer TEXT`.

### Argomento, livello e ID

Etichette che raggruppano le domande nei risultati. Non vengono inviate al modello e non influiscono sulla valutazione.

Apri **Argomento, livello e ID** in fondo a una domanda. Puoi lasciare i valori iniziali. Le etichette sono utili quando un benchmark contiene domande di tipo diverso.

| Campo | A che cosa serve | All’inizio |
| --- | --- | --- |
| **Argomento** | La materia, per esempio `history`. I risultati mostrano il punteggio e le variazioni di ogni argomento. | `general` |
| **Abilità** | Che cosa deve fare il modello, per esempio `dates`. [Punteggi per abilità](#scores-by-skill) mostra una riga per ogni combinazione di argomento e abilità. | `general` |
| **ID** | Un nome per questa singola domanda nel file di benchmark e nell’anteprima. Due domande non possono avere lo stesso ID. | `question-1`, `question-2` e così via |
| **Livello** | Quanto ritieni difficile la domanda: 1 per facile, 2 per media, 3 per difficile. | 2 |

Assegna lo stesso argomento, scritto sempre allo stesso modo, alle domande che vanno insieme. Due o tre argomenti con più domande ciascuno sono più utili di dieci argomenti con una sola.

Nessuno verifica il livello. Una domanda di livello 3 vale quanto una di livello 1. In un benchmark con [più varianti di ogni domanda](#question-versions), le domande che cambiano e hanno argomento, abilità e livello uguali vengono confrontate come un unico gruppo.

È raro dover cambiare un ID. Una domanda lo mantiene quando modifichi il benchmark. Se rimuovi una domanda, una versione successiva può assegnare il suo ID a un’altra. L’elenco delle risposte mostra la prima riga di una domanda e non l’ID.

Argomento, abilità e ID possono contenere fino a 64 caratteri tra lettere dalla A alla Z, cifre, trattini, trattini bassi e punti. Puoi scrivere qualsiasi testo. Se un’etichetta deve cambiare, sotto il campo compare come viene scritta, per esempio **Viene salvato come Historia-de-Espana.**

Nel terminale, il foglio ha i campi `topic`, `skill`, `level` e `id`.

### Importa da foglio di calcolo

Importa domande e risposte da due colonne di un foglio di calcolo o da un file CSV. Vedi il risultato prima che le domande vengano aggiunte.

1. Nel foglio di calcolo, seleziona due colonne: la domanda e la risposta corretta. Una terza colonna può spiegare perché la risposta è giusta.
2. Copiale e incollale nel riquadro di questa pagina.
3. Controlla l’elenco sotto **3 domande trovate**, o il numero che compare. Mostra le prime cinque.
4. Scegli **Aggiungi 3 domande**. Il pulsante mostra quante ne verranno aggiunte.

La pagina si apre con **Incolla domande da un foglio di calcolo** quando cominci un benchmark, o con **Incolla da foglio di calcolo** sotto le domande. Questo secondo pulsante manca in un benchmark con [varianti delle domande](#question-versions). Anche un file CSV aperto in quel momento viene rifiutato, perché contiene una sola variante di ogni domanda.

**Scegli file CSV…** legge un file al posto del testo incollato. CSV è un formato di testo semplice in cui può salvare qualsiasi programma per fogli di calcolo. Sono ammessi i file che terminano con `.csv`, `.tsv` o `.txt`, fino a 1 MiB. Se il tuo programma offre CSV in UTF-8, scegli quello, così gli accenti restano corretti. Un file di Excel, Numbers o OpenDocument non si può leggere direttamente. Salvalo prima come CSV. Il testo del file compare nel riquadro, dove puoi correggerlo. Se nel riquadro hai scritto o incollato altro, prima aggiungilo o cancellalo. Fino ad allora non viene aperto nessun file, perché sostituirebbe il tuo testo.

Le righe vengono lette così:

- Una riga del foglio di calcolo è una domanda. Le righe vuote vengono saltate, come una prima riga del tipo `sep=;`, che alcuni programmi scrivono per Excel.
- Le colonne sono separate da tabulazioni, virgole o punti e virgola, con o senza uno spazio dopo. Se c’è una tabulazione, valgono le tabulazioni, a meno che una virgola o un punto e virgola non sia chiaramente più adatto, per esempio perché divide le intestazioni, o in un file `.csv` perché divide ogni riga e la tabulazione no. Se non ci sono tabulazioni, Modelshot sceglie il segno che divide la maggior parte delle righe in due o tre colonne.
- Una cella che contiene il segno di separazione o un a capo deve essere racchiusa tra virgolette doppie. I programmi per fogli di calcolo lo fanno automaticamente.
- La prima riga viene esclusa se le sue prime due celle sono intestazioni, come `Question` e `Answer`, `Prompt` ed `Expected`, o `Pregunta` e `Respuesta`. Se nelle intestazioni la risposta viene prima, come in `Answer` e `Question`, le due colonne vengono scambiate. Qualsiasi altra intestazione viene letta come una domanda, quindi rimuovila. Sopra le intestazioni vengono escluse e conteggiate fino a cinque righe con una sola cella, per esempio un titolo. Se una virgola o un punto e virgola produce più celle delle intestazioni, fa parte di una frase, quindi la riga viene esclusa e conteggiata.
- Una prima colonna che si limita a numerare le domande viene esclusa. La sua intestazione è `No`, `Nr`, `#`, `ID` o una parola simile, oppure ogni cella sotto un’altra intestazione è vuota o contiene un numero come `1` o `q-1`. Senza intestazioni deve contare le righe, come 1, 2 e 3. In quel caso compare **La prima colonna, “No”, è esclusa. Se è necessaria, aggiungine il contenuto alle domande.**
- Una terza colonna è la spiegazione del perché la risposta è giusta, qualunque sia l’intestazione. Con un’altra intestazione, come `Options` o `Topic`, compare **La colonna “Options” viene letta come spiegazione e non viene inviata al modello. Se le domande ne hanno bisogno, inseriscila nel loro testo.**
- Due colonne possono contenere la risposta, come `Solution` e `Answer`. In quel caso la soluzione diventa la spiegazione. Con `Answer` e `Correct answer` non è possibile distinguerle, quindi non viene presa nessuna riga.
- Non viene presa nessuna riga neppure se prima della domanda, o tra la domanda e la risposta, c’è una colonna con un’altra intestazione, come `Topic` o `Options`, che contiene testi. Modelshot non può sapere se le domande ne hanno bisogno. Lo stesso succede con `Input`, `Question` e `Answer`. Inserisci quel testo nelle domande e copia di nuovo le colonne.

Le nuove domande usano il metodo di valutazione dell’ultima domanda della bozza, o **Risposta breve** se non ce n’è nessuna. Con **Campi JSON**, la seconda colonna deve contenere oggetti JSON. Con **Testo libero**, la seconda colonna indica che cosa deve fare una buona risposta.

Per le risposte brevi, **Chiedi al modello di finire con “The answer is: …”** aggiunge una riga a ogni domanda, così Modelshot trova la soluzione in una risposta lunga. All’inizio è attiva. Disattivala se le domande lo chiedono già. Vedi [Metodo di valutazione](#grading-method).

| Messaggio | Significato |
| --- | --- |
| **Ogni riga deve avere una domanda e la sua risposta. Copia le due colonne insieme.** | Non è stata trovata nessuna domanda. Spesso è stata copiata una sola colonna. |
| **1 riga senza domanda o senza risposta è esclusa: “Capital?”.** | Una delle due celle è vuota, oppure la riga è un titolo sopra le intestazioni. Il messaggio cita la prima riga di questo tipo. |
| **1 riga con troppe colonne esclusa. Copia solo la domanda, la risposta e la spiegazione.** | Modelshot non prova a indovinare quale colonna contiene la risposta, né se la domanda ha bisogno di un’altra colonna. Una cella che contiene il segno di separazione deve essere racchiusa tra virgolette doppie. |
| **Un benchmark contiene al massimo 50 domande. Vengono aggiunte le prime 50.** | Le altre sono escluse. Il numero è più basso se la bozza contiene già domande. |

Quando aggiungi le domande non viene ancora salvato nulla. Le domande compaiono chiuse nell’elenco, dove puoi aprirle e modificarle una per una. Se il benchmark non ha un nome, riceve quello del file. Una domanda presente due volte viene aggiunta due volte, e il [salvataggio](#save-a-benchmark) indica poi quali sono uguali. **Indietro** torna al modulo senza aggiungere nulla e conserva il testo. Il modulo dice allora **3 domande incollate non sono ancora state aggiunte.** o, per un file, **3 domande del file non sono ancora state aggiunte.** Scegli **Mostra** per tornare alle domande o **Elimina** per scartarle. Il benchmark non viene salvato finché non hai deciso. Se hai cominciato da questa pagina, **Indietro** chiede conferma prima che il testo vada perso.

Nel terminale, `modelshot benchmark new --from FILE` legge un file CSV, e `modelshot benchmark new --from - --name NAME` le righe incollate. Entrambi salvano le domande nella tua libreria. Con `--out SHEET` scrivono un foglio che puoi ancora modificare.

### Varianti delle domande

Definisce tre o più varianti di ogni domanda con dati diversi. Ogni snapshot ripete una variante e ne aggiunge un’altra che cambia.

La casella **Scrivi più varianti di ogni domanda** si trova in **Altre opzioni**. All’inizio è disattivata e vale per l’intero benchmark.

| Che cosa cambia | Disattivata | Attivata |
| --- | --- | --- |
| Per ogni domanda scrivi | 1 variante | Da 3 a 128 varianti |
| Per ogni domanda uno snapshot pone | 1 variante | 2 varianti |
| Uguale in ogni nuovo test | Ogni domanda | Una variante di ogni domanda |
| Diverso in ogni nuovo test | Nulla | Un’altra variante di ogni domanda |

Per il primo benchmark lasciala disattivata. C’è meno da scrivere, l’esecuzione è più breve, e confronti sempre risposte alle stesse domande.

Attivala se misuri molte volte lo stesso modello e vuoi sapere se un buon punteggio vale anche per domande che non ha appena ricevuto. I risultati mostrano allora due punteggi. Il [punteggio delle domande ripetute](#replay-score) riguarda la variante che si ripete, il [punteggio delle domande nuove](#fresh-score) quella che cambia. In cambio c’è più da scrivere e serve il doppio delle richieste: con 10 domande, ogni snapshot ne pone 20.

Quando la attivi, il tuo testo diventa la **Variante 1**, e ogni domanda riceve altre due varianti vuote. **Aggiungi variante** ne aggiunge una. **Rimuovi variante** ne elimina subito una, senza possibilità di recuperarla, e non compare finché una domanda ne ha solo 3. Ogni variante ha una propria domanda, risposta e nota. Il metodo di valutazione, i criteri per chi giudica, l’argomento, l’abilità, il livello e l’ID sono in comune. Con **Campi JSON**, i nomi dei campi devono essere gli stessi in ogni variante.

Cambia i dati e mantieni lo stesso compito. Per esempio, con la domanda sul pacco che arriva 3 giorni lavorativi dopo:

| Variante | Il pacco parte di | Risposta corretta |
| --- | --- | --- |
| **Variante 1** | venerdì | `Wednesday` |
| **Variante 2** | lunedì | `Thursday` |
| **Variante 3** | giovedì | `Tuesday` |

Scrivi varianti di pari difficoltà. Se una è più difficile, il punteggio cambia anche se il modello non è cambiato, e Modelshot non può accorgersene.

Il [seed](#seed) del primo snapshot determina quale variante si ripete. Non è sempre la **Variante 1**. Un [nuovo test](#recheck) la pone di nuovo e sceglie, come variante che cambia, una che lo snapshot precedente non conteneva. Con 3 varianti, quella che cambia si alterna tra le altre due. Per una serie lunga scrivine di più.

Se disattivi di nuovo la casella, di ogni domanda viene salvata solo la **Variante 1**. Le altre varianti restano nella bozza finché non salvi o esci, nel caso cambi idea.

Nel terminale, `modelshot benchmark new --rotating --out quiz.json` scrive un foglio con le varianti.

### Versione e riconoscimenti

Il numero di versione e l’autore, la fonte, la selezione e la licenza di un benchmark. I riconoscimenti sono facoltativi finché non lo condividi.

Per vederli, apri **Altre opzioni** sotto le domande.

**Versione** è importante dopo una modifica. Un punteggio ha senso solo insieme alle domande su cui si basa, quindi ogni modifica salvata riceve una propria versione. Un nuovo benchmark comincia con `1`. Quando ne [modifichi](#preview-a-benchmark) uno, Modelshot inserisce la prossima versione libera nella tua libreria: `2` dopo `1`, `1.10` dopo `1.9`, e `beta-2` dopo `beta`. Puoi scriverne un’altra. Può contenere fino a 64 caratteri tra lettere dalla A alla Z, cifre, trattini, trattini bassi e punti. Se deve cambiare, la riga sotto dice **Viene scritta come** e mostra il risultato.

Le quattro note restano nel benchmark, anche quando lo condividi:

| Campo | Che cosa scrivere | All’inizio |
| --- | --- | --- |
| **Autore** | Chi ha scritto le domande. Se hai copiato qualcosa, indica anche il primo autore. | `Local author` |
| **Origine delle domande** | Un libro, un esame o un indirizzo web, oppure che le hai scritte tu | `Original` |
| **Licenza** | Che cosa possono farne gli altri, per esempio `Private` o il nome di una licenza come `CC BY 4.0` | `Private` |
| **Metodo di selezione** | Perché queste domande e non altre, per esempio `The ten we get most often` | `Manual` |

Le note non influiscono sul test di un modello. Compilale prima di condividere il benchmark, se possibile già prima del primo snapshot. Sono utili anche a te quando riapri il file dopo un anno.

**Licenza** è una nota e non un blocco. Non impedisce nulla a chi ha il file. Modelshot non può sapere se hai il diritto di condividere un testo, quindi verificalo tu.

Quando modifichi un benchmark, le prime tre note restano. **Metodo di selezione** diventa `Manual selection or edit from SHA-256` seguito da un codice lungo. Il codice è il checksum della versione di partenza, così chi legge può vedere da dove proviene la tua. Puoi aggiungere altro testo o sostituirlo.

Nessuna delle quattro note può essere vuota, e ognuna può avere fino a 4.096 byte, circa altrettante lettere. Non contengono a capo. Un a capo incollato diventa uno spazio. L’[anteprima](#preview-a-benchmark) mostra l’autore e la licenza sotto il nome, e le altre due note in **Fonte e verifica**.

Questa parte contiene anche la casella per le [varianti delle domande](#question-versions). Sono varianti di una domanda all’interno dello stesso benchmark. Non hanno relazione con il numero di versione.

Nel terminale, il foglio ha i campi `version`, `author`, `source`, `license` e `selection`.

### Salva benchmark

Verifica il benchmark e lo salva nella tua libreria. Se manca qualcosa, Modelshot elenca il problema con un link al campo.

Il pulsante in alto nella pagina è **Salva benchmark** per un benchmark nuovo e **Salva nuova versione** quando ne modifichi uno. Se non manca nulla, si apre l’[anteprima](#preview-a-benchmark) del benchmark completo con il messaggio **Salvato nella tua libreria.** Da lì puoi usarlo in un nuovo snapshot.

Se manca qualcosa, una riga in alto indica quanti problemi ci sono e qual è il primo. Per esempio: **3 problemi da correggere prima di salvare. Nome. Dai un nome al benchmark.** Ogni campo da correggere ha un contorno rosso con un messaggio sotto, e la domanda corrispondente ha un segnale di avviso nell’elenco. Nel primo campo puoi scrivere subito. Quando è corretto, il messaggio scompare, e **Vai al problema** porta al successivo. Quando compare **Non manca più nulla.**, scegli di nuovo il pulsante.

| Messaggio | Che cosa fare |
| --- | --- |
| **Dai un nome al benchmark.** | Scrivi un nome. |
| **Usa almeno una lettera dalla A alla Z o una cifra.** | Un nome, un argomento, un’abilità o un ID contiene solo segni, o lettere che il file non può contenere. Aggiungi una lettera semplice o una cifra. |
| **Scrivi la domanda.** | Una domanda è vuota. Compilala o rimuovila. |
| **Chiede la stessa cosa della domanda 1.** | Due domande sono uguali. Modificane o rimuovine una. |
| **Ripete un’altra variante della stessa domanda.** | Cambia i dati in una delle varianti. |
| **Aggiungi la risposta corretta.** | Solo una domanda che giudichi tu può farne a meno. |
| **Non è possibile controllarla come risposta breve.** e che cosa fare | La risposta contiene un a capo, oppure solo segni che la valutazione non confronta. Scrivila su una sola riga, o usa un altro [metodo di valutazione](#grading-method). |
| **Una risposta breve ha fino a 500 caratteri. Per una più lunga scegli “Testo identico”.** | Accorcia la risposta, o usa [Testo identico](#grading-method). |
| **La virgola può indicare le migliaia o i decimali. Scrivi il numero senza virgola, oppure con un punto per i decimali.** | `1,234` si può leggere in due modi. Scrivi `1234` o `1.234`. |
| **Scrivi solo la risposta, senza “The answer is”.** | Queste parole indicano la soluzione nella risposta del modello, quindi non possono farne parte. |
| **2 domande incollate non sono ancora state aggiunte.** | Hai lasciato la pagina [Importa da foglio di calcolo](#import-from-a-spreadsheet) senza aggiungerle. **Mostra** torna alle domande. **Elimina** le scarta. |
| **Scrivi la risposta in JSON, per esempio {"city": "Paris"}.** | Controlla le parentesi graffe, le virgolette e le virgole. |
| **Lo stesso campo compare due volte. Lasciane uno solo.** | Due campi hanno lo stesso nome, quindi solo uno potrebbe contare. |
| **Usa da 1 a 12 campi.** | Rimuovine alcuni, oppure chiedili in una seconda domanda. |
| **Rinomina il campo** e altro testo | Il nome di un campo contiene uno spazio, un accento o un altro segno, oppure è troppo lungo. |
| **Il numero in** un campo **è troppo lungo per un confronto esatto. Mettilo tra virgolette.** | Scrivilo come testo, e chiedi un testo anche al modello. |
| **Usa gli stessi nomi di campo in ogni variante.** | Confrontali con quelli della **Variante 1**. |
| **Scrivi da 3 a 128 varianti di questa domanda.** | La domanda ha troppo poche o troppe [varianti](#question-versions). Scegli **Aggiungi variante**, oppure rimuovine alcune. |
| **Aggiungi un criterio.** | Un criterio è vuoto. Compilalo, o rimuovilo con la sua X. |
| **La domanda 1 ha lo stesso ID.** | Cambia uno dei due in [Argomento, livello e ID](#topic-level-and-id). |
| **Seleziona almeno una domanda.** | Tutte le caselle sono vuote. Spuntane una. |
| **Aggiungi una domanda.** | L’elenco è vuoto. Scegli **Aggiungi domanda**. |
| **Un benchmark contiene al massimo 50 domande. Rimuovine alcune.** | Scrivi le altre in un secondo benchmark. |
| **Indica una versione, per esempio 1.** | La versione è vuota, oppure non contiene né una lettera semplice né una cifra. |
| **La tua libreria contiene già questa versione. Scrivine un’altra.** | Esiste già un benchmark con questo nome e questa versione. Cambia uno dei due. |
| **Compila i quattro campi dei riconoscimenti, ciascuno su una sola riga.** | Una delle [quattro note](#version-and-credits) è vuota o supera 4.096 byte. |
| **Accorcia** e una dimensione | Un testo è troppo lungo. I limiti sono 96 KiB per una domanda, 8 KiB per una risposta, 4 KiB per una nota e 1 KiB per un criterio. |

Sopra la pagina possono comparire in rosso altri due messaggi. **il file di benchmark supera 4 MiB** significa che l’intero benchmark contiene troppo testo, circa quattro milioni di lettere, quindi dividilo in due. **i dati contengono una credenziale del provider** significa che in qualche punto del testo c’è una delle tue chiavi API. Rimuovila.

Il salvataggio scrive un file nella sottocartella `benchmarks` della [cartella dei dati](#data-folder). Contiene in testo leggibile le domande, le risposte, le note, i criteri di giudizio, le etichette e i riconoscimenti. Non contiene il testo scritto in [Prova una risposta](#test-an-answer), né le domande senza spunta.

Una versione salvata non cambia mai. **Salva nuova versione** scrive un secondo file accanto al primo, anche se non hai cambiato nulla. Se la versione precedente usava [Risposta breve (BBEH v1)](#grading), quella nuova usa la regola attuale per le risposte brevi, e una riga sopra le domande lo dice. Se il modulo di un nuovo snapshot usava la versione precedente, passa a quella nuova, e il messaggio è **Salvato nella tua libreria. “Nuovo snapshot” ora usa questa versione.** Gli snapshot già creati mantengono le proprie domande.

Gli snapshot di due versioni diverse non si possono confrontare, per quanto piccola sia la modifica, anche solo in un riconoscimento. Perciò correggi le domande prima di cominciare una serie lunga. Vedi [Snapshot non confrontabili](#two-snapshots-cannot-be-compared).

Modelshot verifica la forma di ciò che hai scritto. Non può sapere se una risposta è sbagliata o una domanda poco chiara. Leggi ogni domanda nell’anteprima come se fossi il modello. Riesci a rispondere con il solo testo, e la tua risposta è quella indicata sotto?

Nel terminale, `modelshot benchmark check FILE` elenca tutto ciò che manca, e `modelshot benchmark save FILE` salva il benchmark.

## Impostazioni e strumenti

### Pagina Impostazioni

Imposta l’aspetto e il comportamento dell’app all’avvio. Queste impostazioni non influiscono sugli snapshot né sulle richieste.

Per aprirla, scegli **Impostazioni** nella parte bassa della barra laterale, oppure premi Ctrl e `,`. Su un Mac, premi Comando invece di Ctrl.

Ogni modifica ha effetto subito e viene salvata per il prossimo avvio. Non c’è un pulsante per salvare, come indica la nota accanto al titolo: **Salvate a ogni modifica**.

| Impostazione | Funzione |
| --- | --- |
| **Lingua** | La lingua dei menu, delle spiegazioni e dei risultati. Vedi [Lingua](#language). |
| **Dimensione testo** | La dimensione del testo e dei controlli. Vedi [Dimensione testo](#text-size). |
| **Tema** | Colori chiari o scuri. Vedi [Tema](#theme). |
| **Barra laterale** | Nomi o solo icone sul bordo sinistro. Vedi [Barra laterale](#sidebar). |
| **Riduci movimento** | Se i controlli hanno dissolvenze e scorrimenti. Vedi [Riduci movimento](#reduce-motion). |
| **Pagina di avvio** | La pagina che si apre all’avvio. Vedi [Pagina di avvio](#startup-page). |
| **Ripristina dimensioni finestra** | Se la finestra si apre con le ultime dimensioni. Vedi [Ripristina dimensioni finestra](#restore-window-size). |
| **Tour** | **Fai il tour** mostra l’app con un esempio simulato. Vedi [Tour guidato](#guided-tour). |
| **Primi passi** | Mostra o nasconde l’elenco introduttivo nella pagina Snapshot. Vedi [Primi passi](#first-steps). |
| **Cartella dei dati** | Mostra dove si trovano i tuoi file. **Copia percorso** copia quella posizione, da incollare in un gestore di file o in un terminale. Vedi [Cartella dei dati](#data-folder). |

**Ripristina predefinite** in alto a destra riporta l’aspetto e l’avvio dell’app allo stato iniziale. Vedi [Ripristina predefinite](#restore-defaults).

Il provider, il modello e le opzioni di un’esecuzione non si trovano in questa pagina. Si scelgono nel modulo per un [nuovo snapshot](#new-snapshot), dove **Ricorda scelte** ne conserva alcuni. Vedi [Ricorda scelte](#save-defaults). I comandi in un terminale non usano le impostazioni di questa pagina.

Durante un’esecuzione che hai avviato, **Impostazioni** e **Strumenti** non sono disponibili finché non termina. Puoi comunque cambiare la dimensione del testo da tastiera. Un’esecuzione pianificata non blocca la pagina.

Se un riquadro rosso dice **Queste impostazioni valgono fino alla chiusura di Modelshot. Non è stato possibile salvarle**, il resto della riga indica il motivo, per esempio un disco pieno o un’autorizzazione mancante. Risolvi il problema e cambia di nuovo una qualsiasi impostazione.

Nel terminale, `modelshot config` mostra e modifica i valori predefiniti di un’esecuzione. Le altre impostazioni riguardano solo l’aspetto della finestra.

### Lingua

La lingua dell’app: inglese, spagnolo, francese, tedesco, portoghese o italiano. Al primo avvio Modelshot è in inglese su ogni computer, qualunque sia la lingua del sistema.

Per sceglierne un’altra, apri **Impostazioni** e selezionala dall’elenco accanto a **Lingua**, in **Aspetto**. Finché non hai uno snapshot, le sei lingue si trovano anche in fondo alla pagina **Snapshot**. Ognuna è indicata con il nome che ha in quella lingua, così trovi la tua anche se non sai leggere il resto della pagina. La modifica ha effetto subito.

Cambiano i menu, i pulsanti, le spiegazioni, i messaggi e il modo di scrivere date e numeri. In un campo numerico, come **Temperatura**, puoi scrivere una virgola o un punto prima dei decimali. Restano invece invariati:

- Ciò che riceve un modello. Una domanda con parole diverse è un’altra domanda, e le risposte non sarebbero più confrontabili con quelle precedenti.
- Domande, risposte, valutazioni umane e nomi, che restano nella lingua in cui sono stati scritti.
- Snapshot e file esportati, le cui note sono in inglese. Così un file ha lo stesso significato su ogni computer.

Per interrogare un modello in italiano, o in un’altra lingua, [scrivi un benchmark](#new-benchmark) in quella lingua.

Nel terminale tutto è in inglese, così uno script legge le stesse parole su ogni computer. Non c’è un comando per cambiare lingua.

### Dimensione testo

Ridimensiona testo e controlli dall’80% al 200%. Il valore predefinito è 110%.

Ingrandisci il testo se devi avvicinarti allo schermo per leggerlo. Tutto il resto si ingrandisce in proporzione.

L’opzione si trova in **Aspetto** in **Impostazioni**:

- **Automatica** sceglie una dimensione in base all’altezza dello schermo. È disattivata per impostazione predefinita. Se togli la spunta, la dimensione resta sul valore mostrato.
- I pulsanti meno e più cambiano la dimensione di un passo del 10%. Disattivano anche **Automatica**.

Puoi cambiare la dimensione in ogni pagina, anche durante un’esecuzione:

| Azione | Comando |
| --- | --- |
| Cambiare la dimensione un passo alla volta | Tieni premuto Ctrl e gira la rotellina del mouse, oppure pizzica il touchpad |
| Ingrandire il testo | Ctrl e `+` |
| Rimpicciolire il testo | Ctrl e `-` |
| Tornare al 110% | Ctrl e `0` |

Su un Mac, premi Comando invece di Ctrl. Dopo ogni modifica, la nuova dimensione compare per un momento in alto nella finestra.

Con **Automatica**, la dimensione dipende dall’altezza dello schermo nelle unità usate dal sistema. Se il sistema ingrandisce i contenuti dello schermo, questo numero è minore del numero di pixel.

| Altezza dello schermo | Dimensione |
| --- | --- |
| Meno di 800 | 110% |
| Da 800 a 1299 | 120% |
| Da 1300 a 1899 | 140% |
| 1900 o più | 160% |

Conta lo schermo su cui si è aperta la finestra. Se sposti la finestra su un altro schermo e la dimensione del testo non è adatta, scegline una tu. Se il sistema non fornisce i dati dello schermo, **Automatica** significa 120%.

Un testo grande richiede più spazio. In una finestra piccola la barra laterale mostra solo le icone, e se lo spazio non basta ancora, le barre di scorrimento permettono di raggiungere il resto della pagina. Se vuoi un testo grande e i nomi nella barra laterale, allarga la finestra.

Nel terminale, il testo segue le impostazioni del terminale, quindi non c’è un comando.

### Tema

Imposta la modalità chiara, quella scura o quella del sistema operativo.

| Scelta | Risultato |
| --- | --- |
| **Sistema** | L’impostazione chiara o scura di Windows o macOS, anche quando cambia. È il valore predefinito. |
| **Chiaro** | Testo scuro su una pagina chiara. |
| **Scuro** | Testo chiaro su una pagina scura. |

In Linux l’app non riceve l’impostazione del sistema, quindi **Sistema** corrisponde sempre ai colori chiari. Per quelli scuri, scegli **Scuro**.

La modifica è visibile subito e resta per il prossimo avvio. Puoi farla in tre punti:

- **Impostazioni**, in **Aspetto**.
- **Strumenti**, sempre in **Aspetto**.
- La [ricerca](#search), dove le tre scelte si chiamano **Tema di sistema**, **Tema chiaro** e **Tema scuro**.

Nel terminale, i colori sono quelli del terminale, quindi non c’è un comando.

### Barra laterale

Mostra la barra laterale con nomi e icone, o solo con le icone per lasciare più spazio alla pagina.

| Scelta | Risultato |
| --- | --- |
| **Automatica** | Nomi e icone finché nella finestra c’è spazio per entrambi, solo icone in una finestra stretta. È il valore predefinito. |
| **Solo icone** | Sempre solo le icone. |

**Riduci barra laterale**, il pulsante accanto al nome Modelshot, sceglie **Solo icone**. **Espandi barra laterale**, sopra le icone, torna ad **Automatica**. Ctrl e B fanno lo stesso. Su un Mac, premi Comando invece di Ctrl. La scelta resta valida dopo un riavvio.

Con **Automatica**, occupano spazio anche una [dimensione del testo](#text-size) maggiore e questa guida accanto alla pagina. Perciò i nomi possono scomparire anche se la finestra è rimasta uguale. Per vederli di nuovo, allarga la finestra, scegli un testo più piccolo o chiudi la guida. Fino ad allora il pulsante non c’è, e Ctrl e B scelgono **Automatica** e mostrano che cosa serve.

Quando ci sono solo le icone:

- Passa il puntatore su un’icona per leggerne il nome.
- Le frecce per andare [indietro e avanti](#back-and-forward) non compaiono. I tasti e i pulsanti del mouse funzionano comunque.
- L’elenco **Recenti** degli ultimi snapshot si riduce a quello aperto. La [pagina Snapshot](#snapshots-page) li contiene sempre tutti.
- Una [pianificazione](#active-schedule) attiva è indicata da un punto sull’icona.

Scegli **Solo icone** se vuoi una pagina larga per le risposte lunghe e conosci già le icone.

Nel terminale non c’è una barra laterale, né un comando corrispondente.

### Riduci movimento

Disattiva le transizioni, come gli interruttori che scorrono e i pannelli in dissolvenza. All’inizio l’opzione è disattivata.

Attiva l’opzione se il movimento sullo schermo ti stanca o ti disturba. I controlli cambiano allora all’istante, e le caselle che mostrano l’avanzamento di un’esecuzione non pulsano più.

Non cambia nient’altro. Modelshot non legge l’impostazione equivalente del sistema operativo, quindi attiva questa anche se usi già quella.

Nel terminale non si muove nulla, quindi non c’è un comando.

### Pagina di avvio

La pagina che Modelshot apre all’avvio.

| Scelta | Adatta se di solito |
| --- | --- |
| **Snapshot** | Leggi e confronti risultati precedenti. È il valore predefinito. |
| **Nuovo snapshot** | Interroghi subito un modello. Si apre solo il modulo. Non viene inviato nulla finché non avvii un’esecuzione. |
| **Benchmark** | Scrivi o modifichi le tue domande. |

La scelta vale dal prossimo avvio. La pagina corrente resta aperta.

Se avvii Modelshot aprendo un file, compare quel file invece della pagina di avvio.

Nel terminale, ogni comando mostra direttamente il risultato, quindi non c’è una pagina di avvio.

### Ripristina dimensioni finestra

Apre la finestra con le dimensioni che aveva alla chiusura di Modelshot. All’inizio l’opzione è attiva.

Modelshot conserva la larghezza, l’altezza e se la finestra occupava tutto lo schermo. Non conserva la posizione, perché è il sistema a decidere dove compare una finestra. Se le ultime dimensioni superano quelle dello schermo, la finestra si apre più piccola.

Se disattivi l’opzione, le dimensioni conservate vengono eliminate. Da quel momento ogni avvio usa le dimensioni iniziali, ampie e adatte allo schermo.

Conviene disattivarla, per esempio, se condividi un computer o se passi spesso da uno schermo grande a uno piccolo.

Nel terminale, la finestra è gestita dal terminale, quindi non c’è un comando.

### Ripristina predefinite

Ripristina le impostazioni di aspetto e avvio. Gli snapshot, i benchmark e le chiavi API non vengono modificati.

Il pulsante si trova in alto a destra in **Impostazioni**. Ha effetto subito, senza chiedere conferma. Al termine compare **L’interfaccia è tornata alle impostazioni predefinite.** Non c’è un pulsante per annullare, ma puoi scegliere di nuovo ogni impostazione.

| Torna allo stato iniziale | Valore |
| --- | --- |
| [Lingua](#language) | Inglese |
| [Dimensione testo](#text-size) | 110% |
| [Tema](#theme) | **Sistema** |
| [Barra laterale](#sidebar) | **Automatica** |
| [Riduci movimento](#reduce-motion) | Disattivato |
| [Pagina di avvio](#startup-page) | **Snapshot** |
| [Ripristina dimensioni finestra](#restore-window-size) | Attivato |
| [Primi passi](#first-steps) | Visibili fino al quinto snapshot o finché tutti i passi non sono completati |
| Larghezza dell’elenco delle risposte | La larghezza iniziale |

Il pulsante non modifica gli snapshot e i benchmark, lo [snapshot di riferimento](#baseline) impostato, i [modelli salvati](#saved-models), i [profili di impostazioni](#settings-profiles), una chiave salvata, né le scelte conservate con [Ricorda scelte](#save-defaults).

Per riportare il modulo di un nuovo snapshot ai valori iniziali, reimpostali nel modulo e scegli di nuovo **Ricorda scelte**.

Nel terminale, `modelshot config --reset` ripristina i valori predefiniti di un’esecuzione. Per l’aspetto della finestra non c’è un comando.

### Menu Strumenti

Azioni che non appartengono a una singola pagina: aprire un file, avviare il tour, creare l’esempio offline, ricostruire l’indice e cambiare il tema.

Scegli **Strumenti** in fondo alla barra laterale.

| Voce | Funzione |
| --- | --- |
| **Apri snapshot…** | Apre uno snapshot da qualsiasi cartella. Lo stesso fa Ctrl e O. Qui puoi scegliere anche un file di benchmark. Vedi [Apri file di snapshot](#open-a-snapshot-file). |
| **Fai il tour** | Mostra in circa un minuto le parti principali dell’app, con un esempio simulato. Vedi [Tour guidato](#guided-tour). |
| **Esegui esempio offline** | Crea due snapshot simulati e li apre come confronto. |
| **Ricostruisci indice** | Legge di nuovo tutti gli snapshot salvati e ricrea l’elenco. Vedi [Ricostruisci indice](#rebuild-index). |
| **Sistema**, **Chiaro**, **Scuro** | Impostano i colori. Vedi [Tema](#theme). |
| **Scorciatoie da tastiera** | Mostra l’elenco delle scorciatoie. Vedi [Scorciatoie da tastiera](#keyboard-shortcuts). |
| **Informazioni su Modelshot** | Mostra la versione, il copyright e la licenza di Modelshot. **Licenza e codice sorgente** apre la sua pagina su GitHub nel browser. **Licenza del carattere** apre la licenza del carattere usato dall’app. |

**Esegui esempio offline** non richiede un account, una chiave API né una connessione di rete. I due snapshot hanno 12 domande ciascuno. Il primo contiene solo risposte corrette, il secondo alcune sbagliate, così puoi vedere come appare un calo. Le domande sono sempre le stesse.

Ogni esempio viene salvato in una propria cartella dentro `examples`, nella [cartella dei dati](#data-folder). Non viene aggiunto agli snapshot salvati. Per aprirne in seguito un file, scegli **Apri snapshot…**. Puoi eliminare queste cartelle in qualsiasi momento.

L’esempio ha un proprio [snapshot di riferimento](#baseline), che non è più attivo quando passi a un’altra pagina della barra laterale o apri un altro snapshot. Se ne avevi impostato uno tuo, a quel punto viene ripristinato.

Durante un’esecuzione che hai avviato, il menu non è disponibile finché non termina. Un’esecuzione pianificata non lo blocca.

Nel terminale, ogni voce ha un proprio comando, come `modelshot manual`, `modelshot paths` o `modelshot --version`.

### Scorciatoie da tastiera

Scorciatoie per aprire pagine, spostarsi tra i risultati e cambiare la dimensione del testo. Nessuna scorciatoia avvia un’esecuzione o concede un’autorizzazione.

Per vedere l’elenco nell’app, scegli **Strumenti** e **Scorciatoie da tastiera**, oppure premi Ctrl e `/`. Su un Mac, premi Comando invece di Ctrl.

| Ovunque | Tasti |
| --- | --- |
| Nuovo snapshot | Ctrl e N |
| Cercare ovunque | Ctrl e F, oppure Ctrl e K |
| Snapshot | Ctrl e 1 |
| Benchmark | Ctrl e 2 |
| Pianificazione | Ctrl e 3 |
| Marketplace | Ctrl e 4 |
| Aprire un file di snapshot | Ctrl e O |
| Indietro, avanti | Alt e Freccia sinistra, Alt e Freccia destra |

| Lettura dei risultati | Tasti |
| --- | --- |
| Panoramica, Risposte o l’ultima scheda | 1, 2 o 3 |
| Risposta successiva | Freccia giù o J |
| Risposta precedente | Freccia su o K |
| Spostarsi nella mappa delle risposte | I quattro tasti freccia |
| Aprire la risposta evidenziata nella mappa | Invio |

| Interfaccia | Tasti |
| --- | --- |
| Controllo successivo | Tab |
| Controllo precedente | Maiusc e Tab |
| Usare il controllo evidenziato | Spazio |
| Scorrere una pagina | PagSu, PagGiù, Home o Fine |
| Testo più grande, più piccolo o predefinito | Ctrl e `+`, `-` o `0` |
| Testo più grande o più piccolo | Ctrl e la rotellina del mouse |
| Ridurre o espandere la barra laterale | Ctrl e B |
| Impostazioni | Ctrl e `,` |
| Chiudere un pannello | Esc |
| Mostrare l’elenco delle scorciatoie | Ctrl e `/` |

| Aiuto | Tasti |
| --- | --- |
| Aiuto sul controllo in uso, o sulla pagina | F1 |
| Aiuto su un controllo | Ctrl e un clic sul controllo |

Un contorno indica il controllo attivo per la tastiera. Se tieni premuto Ctrl per un momento, tutti gli elementi con una spiegazione ricevono un contorno. Vedi [Aiuto contestuale](#contextual-help).

Tieni inoltre presente che:

- I tasti 1, 2, 3, J e K non hanno effetto mentre scrivi in un campo. Freccia su e Freccia giù spostano comunque la selezione nell’elenco delle risposte mentre fai una ricerca.
- Anche la linea tra l’elenco delle risposte e la risposta è un controllo. Raggiungila con Tab, poi premi Freccia sinistra o Freccia destra per cambiare la larghezza dell’elenco. Puoi anche trascinarla. Un doppio clic ripristina la larghezza iniziale.
- Per andare [indietro e avanti](#back-and-forward) su un Mac, premi Comando e un tasto freccia. In un campo questi tasti spostano il cursore.
- Su un Mac, Comando e W chiudono la finestra, e Comando e M la riducono nel Dock.
- I tasti della prima tabella, e quelli per **Impostazioni** e per l’elenco delle scorciatoie, sono sospesi durante un’esecuzione che hai avviato. Lo sono anche mentre è aperto il modulo **Valuta la risposta**, una finestra di dialogo per i file, la ricerca o un’altra finestra di dialogo, e mentre questa guida è aperta come pannello sopra la pagina. Ctrl e B sono sospesi negli stessi casi, tranne durante un’esecuzione.
- Una scorciatoia dipende dal carattere che il tasto scrive, qualunque sia il layout della tastiera. Su una tastiera spagnola, Ctrl e `/` equivale a Ctrl, Maiusc e 7. Con un altro alfabeto, come il greco o il russo, conta il tasto nella stessa posizione di una tastiera statunitense.
- I tasti da 1 a 4 e 0 valgono come cifre anche dove richiedono Maiusc, come in Francia. Se uno di essi scrive `+`, `-` o `/`, come in Cechia, usa il tastierino numerico per quel segno.
- Durante il [tour guidato](#guided-tour), Freccia sinistra e Freccia destra cambiano passo ed Esc lo termina.

Nel terminale, l’unica scorciatoia è Ctrl e C, che termina un’esecuzione in modo ordinato.

### Ricostruisci indice

Legge di nuovo tutti i file di snapshot e ricrea l’indice usato dall’elenco degli snapshot. Gli snapshot non vengono modificati.

L’elenco segue la cartella `snapshots` mentre l’app è aperta, compresi gli snapshot salvati da un comando in un terminale. Ricostruisci l’indice in due casi:

- L’elenco continua a non corrispondere ai file sul disco.
- La pagina Snapshot mostra **Indice non disponibile. Lettura diretta dei file locali.** L’indice è danneggiato o non si può aprire. L’elenco funziona comunque, ma può richiedere più tempo per il caricamento.

Scegli **Strumenti**, poi **Ricostruisci indice**. Con molti file o con file grandi può volerci un po’ di tempo. Al termine compare uno di questi due messaggi:

- **File di snapshot riletti e cronologia ricostruita.** L’elenco è aggiornato.
- **File di snapshot riletti. Non è stato possibile scrivere l’indice, quindi i file vengono letti ogni volta.** L’elenco è corretto, ma non è possibile scrivere nella [cartella dei dati](#data-folder). Verifica i permessi della cartella e lo spazio libero sul disco.

Modelshot legge la cartella anche a ogni avvio e dopo ogni modifica, quindi questa funzione serve di rado. L’elenco contiene solo i file che si trovano direttamente in `snapshots` e il cui nome termina con `.modelshot`.

Durante la lettura ogni file viene verificato. Un file che non supera la verifica compare come **Snapshot non valido** e resta dove si trova. Lo stesso snapshot con due nomi conta una volta sola. Vedi [File interrotti, danneggiati e duplicati](#interrupted-damaged-and-duplicate-files).

L’indice è il file `history.sqlite3` nella cartella dei dati. Contiene nomi di file, orari, provider, nomi di modelli, nomi di benchmark e punteggi, ma nessuna domanda né risposta. Un indice danneggiato non viene eliminato. Riceve un nuovo nome che comincia con `history-damaged`.

La ricostruzione non può recuperare uno snapshot il cui file non esiste più. In quel caso serve un [backup](#back-up-or-move-your-data).

Nel terminale, `modelshot history --rebuild` ricostruisce l’indice e stampa l’elenco.

## File e privacy

### Cartella dei dati

La cartella che contiene gli snapshot, i benchmark, i report e le impostazioni. La disinstallazione dell’app non la elimina.

Per sapere dove si trova, apri **Impostazioni** e cerca **Cartella dei dati** in **I tuoi file**. Lì c’è il percorso, e **Copia percorso** lo copia. Incollalo nella barra degli indirizzi di un gestore di file o in un terminale.

| Sistema | Posizione abituale |
| --- | --- |
| Windows | `%LOCALAPPDATA%\Modelshot\data` |
| macOS | `~/Library/Application Support/io.github.occarjlg6.Modelshot` |
| Linux | `~/.local/share/modelshot` |

In Linux la variabile `XDG_DATA_HOME` può spostarla. In Windows e macOS, se esiste la cartella di una delle prime versioni di anteprima, resta in uso quella.

| Nella cartella | Contenuto |
| --- | --- |
| `snapshots` | Gli snapshot, un file ciascuno. Un file che termina con `.pending` appartiene a un’esecuzione in corso o interrotta. |
| `benchmarks` | I benchmark della [tua libreria](#your-library), anche quelli scaricati. |
| `exports` | La posizione proposta per i report e gli altri file che salvi. |
| `examples` | Coppie di snapshot simulati create dal tour e da **Esegui esempio offline**. Puoi eliminarle. |
| `recovered` | I file di esecuzioni interrotte, conservati dopo **Recupera offline**. |
| `marketplace` | L’ultimo elenco del [marketplace](#marketplace-page) e il tuo [accesso](#sign-in-to-a-marketplace). L’eliminazione ti disconnette su questo computer. |
| `preferences.json` | I valori che [Ricorda scelte](#save-defaults) ha conservato per il modulo di un nuovo snapshot. |
| `saved.json` | I [modelli salvati](#saved-models) e i [profili di impostazioni](#settings-profiles). |
| `interface.json` | Le scelte della [pagina Impostazioni](#settings-page) e le dimensioni della finestra. |
| `kept-keys.json` | I nomi dei provider di cui il sistema conserva la chiave. Non contiene mai una chiave. |
| `baseline.id` | Quale snapshot è impostato come [riferimento](#baseline). |
| `unsaved-benchmark.json` | Il benchmark che stavi scrivendo quando Modelshot si è chiuso senza chiedere nulla. Si apre al prossimo avvio di Modelshot senza un altro file, e poi questo scompare. |
| `history.sqlite3` | L’[indice](#rebuild-index), un elenco che si può ricreare. |
| `.lock` | Un file vuoto. Grazie a questo file l’app e il terminale si alternano quando entrambi modificano qualcosa. |

Cartelle e file vengono creati quando servono per la prima volta, quindi alcuni possono mancare.

I file con un nome che comincia con `preferences-before-reset`, `saved-before-reset`, `interface-damaged`, `history-damaged` o `unreadable-benchmark` sono vecchie versioni che non è stato possibile leggere. Modelshot li conserva invece di eliminarli. Lo stesso vale per un file in `benchmarks` che termina con `.damaged`. Puoi eliminarli quando il contenuto non ti serve più.

In Linux e macOS, Modelshot crea le cartelle e i file in modo che solo il tuo account utente possa leggerli. In Windows valgono i permessi della cartella superiore.

Per usare un’altra cartella, imposta la variabile `MODELSHOT_HOME` su un percorso completo prima di avviare l’app o un comando. La usano entrambi. In questo modo puoi tenere separati progetti diversi:

```sh
export MODELSHOT_HOME="$HOME/modelshot-work"
modelshot-desktop
```

In PowerShell su Windows:

```powershell
$env:MODELSHOT_HOME = "$HOME\modelshot-work"
modelshot-desktop
```

Nel terminale, `modelshot paths` stampa le posizioni dei tuoi file, e `modelshot paths --only data` solo questa cartella.

### Backup e spostamento dei dati

Copia la cartella dei dati per creare un backup degli snapshot o per spostarli su un altro computer. Modelshot non crea backup.

Per creare un backup:

1. Attendi la fine di ogni esecuzione, poi chiudi l’app.
2. Trova la [cartella dei dati](#data-folder). **Copia percorso** in **Impostazioni** ne copia la posizione.
3. Copia l’intera cartella in un luogo privato, per esempio su un disco che usi solo tu.

I file salvati in altre cartelle non sono compresi. Copia anche quelli.

Se non vuoi copiare tutto, scegli da questo elenco:

| Copia | Per conservare |
| --- | --- |
| `snapshots` e `baseline.id` | I risultati e lo [snapshot di riferimento](#baseline) impostato |
| `benchmarks` | Le domande scritte da te e quelle scaricate |
| `exports` | I report e gli altri file che hai salvato lì |
| `preferences.json` e `saved.json` | Le impostazioni predefinite, i modelli e i profili di impostazioni salvati |
| `interface.json` | La dimensione del testo, il tema e le altre scelte in **Impostazioni** |

`history.sqlite3` e `marketplace` non servono mai. Modelshot ricrea il primo file e l’elenco, e puoi effettuare di nuovo l’accesso. Escludi `marketplace` da una copia che altri possono aprire, perché contiene il tuo [accesso](#sign-in-to-a-marketplace) per un massimo di 90 giorni.

Le chiavi API non si trovano nella cartella. Se hai [salvato una chiave](#remember-a-key), la conserva l’archivio delle password del sistema, e una copia della cartella non la comprende. Inserisci di nuovo le chiavi sull’altro computer.

Per passare a un altro computer o ripristinare un backup:

1. Installa Modelshot sull’altro computer e avvialo una volta, in modo che venga creata la cartella dei dati. Poi chiudilo.
2. Copia i tuoi file nelle stesse posizioni all’interno di quella cartella. Non sostituire un file che ti serve ancora.
3. Avvia l’app. Gli snapshot compaiono nell’elenco.

Lo stesso snapshot con due nomi conta una volta sola. Per verificare un file, indicane il percorso in questo comando:

```sh
modelshot verify before.modelshot
```

Una versione precedente di Modelshot può rifiutare i file di una versione più recente, quindi installa la stessa versione o una successiva.

Tieni la cartella dei dati su un disco di questo computer. Un’esecuzione con un modello reale deve bloccare un file in quella cartella, e alcuni dischi di rete non lo permettono. Se la cartella viene copiata in un servizio cloud, le tue domande e risposte vengono inviate a quel servizio.

> Un backup non è cifrato. Chiunque possa aprirlo può leggere tutte le domande e le risposte che contiene.

### Informazioni private

Descrive quali dati restano su questo computer, quali vengono inviati ad altri e che cosa possono rivelare i tuoi file. Modelshot non raccoglie dati di utilizzo.

Qualcosa lascia questo computer solo in questi casi:

| Quando | Che cosa viene inviato, e a chi |
| --- | --- |
| Un’esecuzione con un provider cloud | Le domande, il prompt di sistema, le impostazioni e la tua chiave API, a quel provider. A OpenRouter viene chiesto anche quanto è costata una risposta. |
| Un’esecuzione con un server su questo computer | Le domande, il prompt di sistema e le impostazioni, a quel server. Il server può inoltrare questi dati, e Modelshot non può rilevarlo. |
| **Carica modelli**, o Invio nel campo **Chiave API** | Una richiesta dell’elenco dei modelli, al provider o al server scelto. Un provider cloud riceve anche la tua chiave. Non viene inviata nessuna domanda. |
| Un giudice IA, avviato in un terminale | La domanda, la risposta attesa, i criteri e la risposta, al giudice che indichi |
| **Marketplace** | Una richiesta dell’elenco, oppure del file e delle valutazioni del benchmark scelto, a `api.modelshot.dev` o all’elenco che usi al suo posto. Il server vede il tuo indirizzo di rete. |
| Un account nel marketplace | Il tuo accesso, e ciò che pubblichi, valuti, scrivi o segnali quando premi il pulsante che lo invia, allo stesso server |
| Un link come **Ottieni una chiave** | Il browser apre la pagina. |

Nessuna domanda viene inviata a un provider cloud prima della tua autorizzazione. Vedi [Dati inviati ai provider](#data-sent-to-providers), [Giudice IA](#ai-judge) e [Pagina Marketplace](#marketplace-page). Un report salvato non carica nulla dalla rete quando lo apri.

I file non sono cifrati. Chiunque possa aprirli può leggerli, anche in un backup.

| File | Che cosa può rivelare |
| --- | --- |
| Snapshot, o un file che termina con `.pending` | Domande, risposte attese, risposte, prompt di sistema, impostazioni e costi comunicati |
| Benchmark | Domande, risposte attese e spiegazioni |
| `saved.json` | I nomi dei modelli, gli indirizzi dei server e i prompt di sistema dei profili |
| `preferences.json` e l’indice | Nomi di file, orari, punteggi, nomi di modelli e l’indirizzo del server |
| File di accesso in `marketplace` | Il tuo nome GitHub. Chi ha il file può usare il tuo account del marketplace finché non ti disconnetti, per un massimo di 90 giorni. |
| Foglio risposte | Le domande e le risposte inserite |
| File che termina con `.private.json` | Le risposte attese di un foglio risposte |
| Report completo | Quasi tutto il contenuto dello snapshot |

Un report con **Solo dati aggregati** esclude domande, risposte, nomi e impostazioni. Totali piccoli possono comunque rivelare qualcosa, quindi leggilo prima di condividerlo. Vedi [Esporta report](#export-a-report).

Una [chiave API](#api-key) non viene mai scritta in un file di Modelshot. Resta in memoria finché non chiudi l’app. Se spunti la casella per [salvare la chiave](#remember-a-key), la conserva l’archivio delle password del sistema. Questo protegge la chiave se qualcuno copia il disco, ma non da un altro programma eseguito con il tuo account. Vedi [Salvataggio della chiave API](#remember-a-key).

Modelshot cerca inoltre le chiavi che conosce nei tuoi testi e file:

- Se una risposta ripete la tua chiave, la risposta viene scartata.
- Un’esecuzione le cui domande o il cui prompt di sistema contengono la chiave non parte.
- Un benchmark, un modello salvato, un profilo di impostazioni o impostazioni predefinite salvate che contengono la chiave vengono rifiutati.
- Un report che contiene una chiave non viene salvato, sia che tu abbia scritto la chiave, sia che la conservi Modelshot, sia che si trovi in una [variabile d’ambiente](#api-key).
- Uno snapshot che contiene la chiave di una variabile d’ambiente non viene aperto. Le chiavi scritte da te o conservate da Modelshot non vengono cercate negli snapshot.

Questa ricerca trova solo una chiave completa di almeno 8 caratteri, non una parte o una forma modificata. Una chiave salvata non viene trovata finché l’archivio delle password è bloccato. Perciò non scrivere mai una chiave in una domanda, in un ID modello, in un prompt di sistema o in un comando. Se altri possono aver visto una chiave, revocala nel sito del provider.

Prima di rimuovere Modelshot da un computer, togli la spunta a **Salva questa chiave in modo sicuro in …** per ogni provider. Altrimenti l’archivio delle password continua a conservare le [chiavi salvate](#remember-a-key).

Un checksum in uno snapshot mostra che il file non è stato alterato per errore. Non prova chi l’ha scritto.

Se trovi un problema di sicurezza, non descriverlo nell’elenco pubblico dei problemi. Segnalalo tramite la [pagina della sicurezza](https://github.com/occarjlg6/modelshot/security).

### Preferenze danneggiate

Il file delle preferenze non si può leggere, e Modelshot usa le impostazioni predefinite offline. Gli snapshot non vengono modificati, e il file danneggiato viene conservato.

Sopra ogni pagina compare allora questo messaggio: **Impossibile leggere preferences.json. Avvio con le impostazioni predefinite offline.** Le cause più comuni sono una modifica a mano, un valore fuori dai limiti, un disco danneggiato o un file di una versione più recente.

Puoi continuare a lavorare. Il modulo per un nuovo snapshot parte con una simulazione, quindi non viene inviato nulla per errore. Finché non risolvi il problema, il modulo non mostra **Ricorda scelte**, e i comandi che usano le impostazioni predefinite, come `modelshot snapshot`, non riescono a leggere il file in modo sicuro e si arrestano con **cannot read preferences.json safely.**

Per risolvere il problema:

1. Se è attiva un’esecuzione o una pianificazione, arrestala. Il pulsante non è disponibile finché non termina.
2. Scegli **Conserva il vecchio file e ripristina le predefinite** nel messaggio.
3. Leggi la nota che compare. **Impostazioni predefinite offline ripristinate. Impostazioni precedenti salvate in** è seguito dalla posizione del vecchio file.
4. Compila di nuovo il modulo per un [nuovo snapshot](#new-snapshot) e scegli **Ricorda scelte**. Il pulsante si trova in **Impostazioni avanzate**.

Il vecchio file viene spostato in una cartella il cui nome comincia con `preferences-before-reset`, all’interno della [cartella dei dati](#data-folder). Puoi aprirlo con un editor di testo per ritrovare i valori precedenti. Anche il modulo torna allo stato iniziale, quindi completa uno snapshot in preparazione prima di scegliere il pulsante.

Le impostazioni predefinite offline sono:

| Impostazione | Valore |
| --- | --- |
| Provider e modello | Simulazione, tutte corrette |
| Dimensione del benchmark | Rapido |
| Prove per domanda | 1 |
| Max token di output | 512 |
| Domande aggiuntive e indirizzo del server | Nessuno |

Possono danneggiarsi allo stesso modo altri due file:

- Se il file danneggiato è `saved.json`, il modulo dice **Impossibile leggere i modelli e i profili salvati.** Scegli **Dettagli** e poi **Conserva il vecchio file e ricomincia**. Il vecchio file viene spostato in una cartella il cui nome comincia con `saved-before-reset`, e gli elenchi dei modelli e dei profili salvati sono di nuovo vuoti. Puoi scrivere un ID modello anche senza elenchi.
- Se è `interface.json`, le scelte in **Impostazioni** tornano ai valori predefiniti senza un messaggio. Impostale di nuovo. Il vecchio file viene conservato con un nome che comincia con `interface-damaged`.

Nel terminale, `modelshot config --reset` fa lo stesso per le preferenze, e `modelshot saved reset` per i modelli e i profili salvati. Se l’app è aperta, riavviala in seguito.

## Riga di comando

### Uso della riga di comando

Lo strumento da riga di comando offre le funzioni dell’app in un terminale. Usa gli stessi file e funziona anche su sistemi senza un ambiente grafico.

Il comando fa parte del pacchetto dell’app. In quella cartella, scrivi `./modelshot` in Linux e macOS o `.\modelshot.exe` in PowerShell invece di `modelshot`. Dal codice sorgente, esegui `cargo fetch --locked` e poi `cargo install --path crates/modelshot-cli --frozen`.

Per cominciare, scrivi questi comandi. Non richiedono una chiave e non inviano nulla:

```sh
modelshot demo
modelshot snapshot --model mock:perfect --seed 42
modelshot history
```

| Comando | Funzione |
| --- | --- |
| `init`, `config`, `paths` | [Preparano la cartella dei dati e le impostazioni predefinite](#setup-commands) |
| `demo` | Salva una coppia simulata di snapshot e li confronta |
| `manual` | Mostra questa guida |
| `snapshot`, `recheck`, `watch` | [Comandi per creare e ripetere snapshot](#capture-and-repeat-commands) |
| `prepare`, `import` | [Comandi per l’importazione manuale](#manual-answer-commands) |
| `inspect`, `compare`, `find`, `verify` | [Comandi di lettura](#reading-commands) |
| `regrade`, `review`, `judge` | [Comandi per la valutazione](#grading-and-review-commands) |
| `export`, `share`, `history`, `baseline`, `trend`, `recover` | [Comandi per esportazione e cronologia](#export-and-history-commands) |
| `benchmark` | [Comandi per i benchmark](#benchmark-commands) |
| `marketplace` | [Comandi per il marketplace](#marketplace-commands) |
| `key`, `models`, `saved` | [Comandi per chiavi e modelli](#key-and-model-commands) |
| `calibrate`, `power`, `sandbox` | [Comandi per progettare uno studio](#study-design-commands) |

`modelshot help` e `modelshot --help` elencano tutti i comandi in gruppi, con le variabili e i codici di uscita descritti più avanti. `modelshot snapshot --help` spiega le opzioni di un comando, e `modelshot --version` mostra la versione e la licenza.

Le parole in maiuscolo indicano valori da sostituire. Scrivi i decimali come `0.7` o `0,7`, e i numeri interi come `1000` o `1,000`. Un `\` alla fine di una riga significa che il comando continua nella riga successiva. In PowerShell omettilo, e scrivi l’intero comando su una sola riga.

**L’app e il terminale**

Le operazioni della finestra sono disponibili anche qui. La maggior parte delle sezioni di questa guida contiene una riga che comincia con “Nel terminale” e indica il comando. Gli snapshot, i benchmark, le impostazioni predefinite, i modelli salvati, i profili di impostazioni, le chiavi salvate e lo snapshot di riferimento sono in comune, quindi una modifica da una parte vale anche dall’altra. Una finestra già aperta riprende le impostazioni predefinite e le chiavi salvate solo al prossimo avvio.

**Autorizzazione e chiavi**

- Un’esecuzione parte appena premi Invio. Nessun comando chiede conferma, quindi funzionano tutti in uno script.
- Un provider cloud viene usato solo con `--allow-remote`. Per un server su questo computer l’opzione non serve.
- Non scrivere una chiave in un comando, perché i terminali conservano un elenco di ciò che scrivi. Se lo fai, il comando viene rifiutato o non trova nulla, e non ripete la chiave. In quel caso creane una nuova presso il provider. Solo un nome per `--out` non viene verificato. Una chiave proviene da una variabile d’ambiente o da quelle che hai [salvato](#key-and-model-commands).

**File**

- Un risultato non sostituisce mai un file. Se il nome è già in uso compare **already exists. Choose a new filename to preserve the original** (il file esiste già, scegli un altro nome).
- La cartella per un risultato deve già esistere. Solo `demo` crea la propria.
- Un nome con l’estensione di un altro tipo di file viene rifiutato, per esempio `answers.csv` per uno snapshot o `quiz.modelshot` per un foglio. L’estensione `.json` è ammessa per tutti, tranne che per una copia creata con `benchmark export` e per il PDF di `manual`. Un nome senza estensione resta invariato, oppure riceve quella abituale nei casi indicati in questo capitolo.
- `export` e `benchmark export` accettano anche una cartella e scelgono il nome. Qualsiasi altro comando che salva uno snapshot, un foglio o un benchmark segnala che il percorso **is a folder** (è una cartella) e mostra un nome completo.
- Senza `--out`, un nuovo snapshot viene salvato nella cartella `snapshots`. Se alla fine dell’esecuzione non è possibile scrivere il file, per esempio perché il nome è stato preso da un altro, le risposte restano accanto in un file che termina con `.pending`, e il messaggio indica il comando che le salva. Se manca anche quel file, lo snapshot viene salvato nella cartella `snapshots`, e il messaggio indica la posizione.

**Output e codici di uscita**

I risultati vengono scritti nell’output standard, il testo che uno script può salvare in un file con `>`. Il motivo di un errore e l’avanzamento di un’esecuzione reale vengono scritti nell’errore standard, che resta sullo schermo.

| Codice di uscita | Significato |
| --- | --- |
| 0 | Il comando è riuscito. Vale anche per un’esecuzione in cui mancano alcune risposte, purché almeno una sia arrivata completa. |
| 1 | Il comando non è riuscito, oppure una verifica richiesta non è stata superata. Il motivo comincia con `modelshot:`. |
| 2 | Il comando non è stato riconosciuto, per esempio a causa di un’opzione sbagliata. Il motivo comincia con `error:`, oppure con `modelshot:` se potresti aver scritto una chiave. |
| 130 | Hai arrestato un’esecuzione con Ctrl e C, oppure il programma che ne leggeva l’output si è chiuso. |

Un codice 1 non significa sempre che non sia stato salvato nulla. Se nessuna risposta di un modello reale è arrivata completa, o se un giudice non ha dato una valutazione utilizzabile, il risultato viene prima salvato e il messaggio ne indica il file.

**Arresto di un’esecuzione**

Ctrl e C terminano un’esecuzione dopo la richiesta in corso e salvano le risposte arrivate. Premili una seconda volta per uscire subito. L’ultima riga indica allora che cosa è rimasto:

- **The answers so far are kept.** (Le risposte arrivate sono conservate.) Il comando che segue, `modelshot recover` con un file, le salva.
- **No answer had arrived.** (Non era arrivata nessuna risposta.) Puoi eliminare il file indicato. L’ultima richiesta può comunque essere costata denaro.
- **Nothing was saved.** (Non è stato salvato nulla.) Era stato interrogato un giudice, e quella richiesta può comunque essere costata denaro.
- **The snapshot is saved in** e un file (lo snapshot è salvato in quel file). L’esecuzione era già terminata.

Se passi l’output a un altro programma, come `head`, e quel programma si chiude, l’esecuzione termina come dopo la prima pressione di Ctrl e C. In Windows un’esecuzione se ne accorge solo prima della prima richiesta.

In Windows, chiudere la finestra del terminale termina subito un’esecuzione. In seguito `modelshot recover` salva le risposte arrivate.

Per far continuare un `watch` di lunga durata dopo la chiusura del terminale, avvialo con `nohup` in Linux e macOS. In Linux, il comando `kill` con il numero del processo lo arresta e salva le risposte. In macOS termina subito, e le risposte si salvano con `modelshot recover`.

**Variabili per le cartelle**

| Variabile | Funzione |
| --- | --- |
| `MODELSHOT_HOME` | La [cartella dei dati](#data-folder). Richiede un percorso completo. Se manca, viene usata la cartella abituale del sistema. |
| `MODELSHOT_MARKETPLACE` | La posizione del [marketplace](#marketplace-page), un indirizzo `https` o una cartella. Se manca, Modelshot usa il proprio in `https://api.modelshot.dev/v1/`. |

Anche l’app legge entrambe le variabili. Impostale prima di avviarla. Per esempio, in Linux e macOS questo comando crea una seconda cartella dei dati, separata dalla tua:

```sh
MODELSHOT_HOME="$HOME/trial" modelshot init
```

### Indicazione degli snapshot

I comandi che leggono uno snapshot accettano un file, i primi caratteri dell’ID, lo snapshot più recente o quello di riferimento.

| Testo da scrivere | Snapshot indicato |
| --- | --- |
| `before.modelshot` | Quel file, ovunque si trovi |
| `63152ef1` | Quello nella cartella `snapshots` il cui ID comincia così. Bastano quattro caratteri se nessun altro ID comincia allo stesso modo. |
| `latest` | Il più recente nella cartella `snapshots` |
| `baseline` | Quello [impostato come riferimento](#baseline) |

`modelshot history` mostra l’ID di ogni snapshot. Scrivi `./` davanti a un file il cui nome comincia con un trattino. Un file con uno di questi nomi, nella cartella corrente del terminale, ha la precedenza su uno snapshot salvato. In questo capitolo e nell’aiuto, `SNAPSHOT` indica uno qualsiasi di questi nomi.

```sh
modelshot baseline latest
modelshot compare baseline latest
```

`modelshot baseline SNAPSHOT` imposta come riferimento uno snapshot della cartella `snapshots`, come fa nell’app il segnalibro accanto a ogni snapshot. Se un file si trova altrove, copialo prima lì. Senza un nome il comando mostra il riferimento attuale, e `--clear` lo rimuove.

### Comandi di configurazione

Creano la cartella dei dati, cambiano le impostazioni predefinite per i nuovi snapshot e mostrano questa guida. Questi comandi funzionano offline.

`init` crea la [cartella dei dati](#data-folder) e mostra dove si trova. Se manca, la crea anche ogni altro comando che ne ha bisogno. `paths` mostra solo le posizioni dei tuoi file. Per uno script, `modelshot paths --only snapshots` stampa un percorso e nient’altro. Gli altri nomi sono `data`, `preferences`, `index`, `benchmarks`, `saved` ed `exports`.

`config` mostra le impostazioni predefinite. Con un’opzione le cambia, anche per l’app:

```sh
modelshot config --provider ollama --model llama3.2
modelshot config --preset standard --writing true
```

| Opzione di `config` | All’inizio | Funzione |
| --- | --- | --- |
| `--provider NAME` | `mock` | [Provider](#provider). Quando cambia, indica anche `--model`. |
| `--model NAME` | `perfect` | [ID modello](#model-identifier) |
| `--saved-model NAME` | Nessuno | Un [modello salvato](#saved-models), al posto delle due opzioni precedenti. Il nome breve funziona solo qui e non dopo `--model`. |
| `--endpoint URL` | `usual` | [Indirizzo del server](#server-address) di Ollama o di un altro server su questo computer. `usual` ripristina quello abituale. |
| `--preset NAME` | `quick` | [Dimensione del benchmark](#benchmark-size): `quick`, `standard` o `thorough` |
| `--repeats N` | 1 | [Prove per domanda](#attempts-per-task), da 1 a 10 |
| `--max-output-tokens N` | 512 | [Max token di output](#output-token-cap), da 1 a 32768 |
| `--code`, `--writing`, `--repository` | `false` | Se i nuovi snapshot hanno queste [domande aggiuntive](#extra-tasks). Scrivi `true` o `false` dopo l’opzione. |
| `--reset` | Disattivata | Mette da parte il vecchio file e ripristina le impostazioni predefinite offline. Usala da sola. |

`mock` è il nome della [simulazione](#simulated-responses).

| Opzione di `demo` | Valore predefinito | Funzione |
| --- | --- | --- |
| `--out FOLDER` | Nuova cartella in `modelshot-runs` | La cartella per la coppia, che non deve ancora esistere. La coppia non viene aggiunta agli snapshot salvati. La posizione abituale è nella cartella corrente del terminale. |
| `--seed N` | 42 | Quali domande usare |
| `--legacy` | Disattivata | Crea l’esempio con tre domande della prima versione |

`manual` da solo elenca le sezioni di questa guida. `modelshot manual seed` stampa una sezione. Con altre parole il comando esegue una ricerca.

| Opzione di `manual` | Funzione |
| --- | --- |
| `--search` | Elenca le sezioni con queste parole, anche se una ha proprio quel nome |
| `--all` | Stampa l’intera guida |
| `--out FILE` | Salva l’intera guida come file PDF. Il nome deve terminare con `.pdf`. |

### Comandi per creare e ripetere snapshot

Eseguono un benchmark, ripetono una volta uno snapshot salvato, oppure lo ripetono a intervalli.

```sh
modelshot snapshot --model mock:perfect --seed 42
modelshot recheck latest --model mock:regressed
modelshot watch latest --every 1s --runs 2
```

Queste sono simulazioni. Prima di un’esecuzione reale, aggiungi `--dry-run`. Mostra a chi verrebbero poste le domande, le impostazioni, il numero massimo di richieste e se c’è una chiave. Non invia nulla. Con il nome del tuo modello:

```sh
modelshot snapshot --provider openai --model MODEL_ID --dry-run
```

> Con un provider cloud, `--allow-remote` al posto di `--dry-run` invia le domande e può costare denaro.

**Domande per uno snapshot**

I tuoi valori predefiniti sono quelli mostrati da `modelshot config`. Una domanda ripetuta torna invariata in ogni nuovo test, una nuova viene sostituita da un’altra dello stesso tipo.

| Opzione | Valore predefinito | Funzione |
| --- | --- | --- |
| `--preset NAME` | Il tuo | [Dimensione](#benchmark-size): `quick`, `standard` o `thorough` |
| `--seed N` | Dall’orologio | [Seed](#seed), un numero intero che determina le domande |
| `--repeats N` | Il tuo | [Prove](#attempts-per-task) per ogni domanda, da 1 a 10 |
| `--difficulty N` | Mista | [Livello](#difficulty) 1, 2 o 3 per tutte le domande |
| `--code` | Il tuo | Aggiunge due [programmi in Rust](#extra-tasks) da scrivere, uno tra le domande ripetute e uno tra quelle nuove. `--no-code` li esclude quando fanno parte dei tuoi valori predefiniti. |
| `--writing` | Il tuo | Aggiunge due [risposte a testo libero](#extra-tasks), che devono essere valutate da una persona o da un giudice. Il contrario è `--no-writing`. |
| `--repository` | Il tuo | Aggiunge due [correzioni di codice su più file](#extra-tasks). Il contrario è `--no-repository`. |
| `--pack NAME` | Nessuno | Usa un [benchmark](#benchmark-commands) della tua libreria, un file o `example` al posto delle domande integrate. Delle opzioni precedenti, si possono combinare con questa solo `--seed` e `--repeats`. `--benchmark` è la stessa opzione. |

**Modello, per tutti e tre i comandi**

`recheck` e `watch` usano i valori dello snapshot indicato invece dei tuoi valori predefiniti. Se cambi il provider, indica anche `--model`. Le impostazioni e i limiti passano al nuovo provider. Il prompt di sistema, l’importo di `--stop-at` e un’impostazione che il nuovo provider non conosce vengono esclusi, e il programma li elenca.

| Opzione | Valore predefinito | Funzione |
| --- | --- | --- |
| `--provider NAME` | Il tuo | `mock`, `ollama`, `compatible`, `openai`, `openrouter`, `anthropic` o `gemini` |
| `--model NAME` | Il tuo | [ID modello](#model-identifier). Una simulazione è `mock:perfect`, `mock:regressed` o `mock:flaky`. |
| `--saved-model NAME` | Nessuno | Un [modello salvato](#saved-models), al posto delle due opzioni precedenti. Il nome breve funziona solo qui e non dopo `--model`. |
| `--endpoint URL` | Il tuo | [Indirizzo del server](#server-address) per `ollama` e `compatible`. Un nuovo test chiede di ripetere un indirizzo che non è né quello abituale né il tuo predefinito. |
| `--saved-profile NAME` | Nessuno | Usa le impostazioni di un [profilo](#settings-profiles). Un’opzione scritta nel comando ha la precedenza sul profilo. |
| `--default-settings` | Disattivata | Usa le impostazioni abituali invece di quelle dello snapshot o dei tuoi valori predefiniti. Il prompt di sistema e l’importo di `--stop-at` restano. |
| `--system TEXT` | Nessuno | [Prompt di sistema](#system-prompt). Con un testo vuoto non ne viene inviato nessuno. |
| `--system-file FILE` | Nessuno | Lo stesso da un file di testo, fino a 16 KiB |
| `--temperature N` | Non inviata | [Temperatura](#temperature), da 0 a 2, oppure da 0 a 1 per `anthropic` |
| `--top-p N` | Non inviato | [Top p](#top-p), da 0 a 1 |
| `--reasoning-effort WORD` | Non inviato | [Sforzo di ragionamento](#reasoning-effort): `minimal`, `low`, `medium`, `high` o `xhigh`. Solo per `openai`, `openrouter` e `compatible`. |
| `--max-output-tokens N` | Il tuo | [Max token di output](#output-token-cap), da 1 a 32768 |
| `--timeout-seconds N` | 90 | [Timeout](#timeout) per ogni richiesta, da 1 a 900 secondi |
| `--retries N` | 0 | [Nuovi tentativi](#retries) dopo una richiesta non riuscita, da 0 a 3 |
| `--max-requests N` | Nessun limite | [Max richieste](#max-requests) per ogni snapshot, nuovi tentativi compresi |
| `--stop-at USD` | Nessuno | [Arresta dopo costo comunicato (USD)](#stop-after-reported-usd), solo per `openrouter`. Per `watch` vale per tutte le esecuzioni insieme. |
| `--budget USD` | Nessuno | Sempre rifiutata, perché nessun provider garantisce un limite fisso. Non viene inviato nulla. |
| `--allow-remote` | Disattivata | Autorizza un provider cloud |
| `--key-from WHERE` | `auto` | [Quale chiave usare](#key-and-model-commands): `auto`, `env`, `saved`, `ask` o `stdin`. Solo per un provider cloud. |

Una simulazione non accetta nessuna delle opzioni da `--endpoint` a `--stop-at`, tranne `--default-settings`.

**Solo per recheck e watch**

| Opzione | Valore predefinito | Funzione |
| --- | --- | --- |
| `--keep-system-prompt` | Disattivata | Invia il prompt di sistema dello snapshot anche a un altro provider |
| `--unset NAME` | Nessuno | Omette un’impostazione dello snapshot: `system`, `temperature`, `top-p`, `reasoning-effort`, `max-output-tokens`, `max-requests` o `stop-at`. Ripetila per più impostazioni. Ha la precedenza anche su un profilo, e non si può combinare con l’opzione che imposta lo stesso valore. |
| `--fresh-seed N` | Dall’orologio | Seed delle domande nuove, per `recheck`. Se ripete domande precedenti, ne viene usato e mostrato un altro. |
| `--every TIME` | Obbligatoria | [Intervallo](#interval) di `watch`, un numero intero con `s`, `m`, `h`, `d` o `w`, per esempio `30m`. Da `1s` a `365d`. |
| `--runs N` | Nessun limite | [Numero di esecuzioni](#number-of-runs) di `watch`. Obbligatoria per un provider cloud. |
| `--start-now` | Disattivata | Avvia subito la prima esecuzione di `watch` e non dopo il primo intervallo |

**Esecuzione e salvataggio**

| Opzione | Valore predefinito | Funzione |
| --- | --- | --- |
| `--dry-run` | Disattivata | Mostra il piano e termina |
| `--show-questions` | Disattivata | Con `--dry-run`, stampa il prompt di sistema e tutte le domande come le riceverebbe il modello. Per `watch` sono le domande ripetute, perché quelle nuove vengono scelte all’avvio di ogni esecuzione. |
| `--execute-code` | Disattivata | [Esegue i programmi in Rust ricevuti](#code-execution) in un container isolato |
| `--out FILE` | Cartella `snapshots` | Dove salvare. Non per `watch`, che usa sempre quella cartella. |

Dopo il salvataggio `recheck` stampa anche un confronto, tranne quando solo uno dei due snapshot è una simulazione. `watch` stampa una riga di confronto dopo ogni esecuzione.

`watch` funziona finché il terminale è aperto. Salta un’esecuzione che partirebbe mentre la precedente è ancora in corso. Termina dopo l’ultima esecuzione, quando viene raggiunto l’importo di `--stop-at`, o quando un’esecuzione non riesce o si arresta in anticipo.

### Comandi per l’importazione manuale

Creano un foglio risposte per un modello a cui Modelshot non può accedere e importano il foglio compilato per la valutazione.

1. Crea il foglio. Un secondo file, `sheet.json.private.json`, contiene le risposte attese. Tieni insieme i due file e non mostrare il secondo al modello.
2. Invia ogni `prompt` in una nuova conversazione e scrivi la risposta nel relativo `answer`, tra virgolette doppie. Al suo interno, scrivi un a capo come `\n`, le virgolette doppie come `\"` e una barra rovesciata come `\\`. Lascia `null` dove non hai una risposta.
3. Importa il foglio.

```sh
modelshot prepare --seed 42 --out sheet.json
modelshot import sheet.json --model "my chat" --subject consumer
```

`prepare` accetta le opzioni di [snapshot](#capture-and-repeat-commands) che riguardano le domande, come `--preset`, `--writing` e `--pack`, e queste:

| Opzione | Valore predefinito | Funzione |
| --- | --- | --- |
| `--out FILE` | Obbligatoria | Nome del nuovo foglio |
| `--baseline SNAPSHOT` | Nessuno | Ripete le domande di uno snapshot e ne aggiunge di nuove |

Con `--baseline`, l’opzione `--seed` determina solo le domande nuove. Le altre opzioni sulle domande vengono rifiutate.

| Opzione di `import` | Valore predefinito | Funzione |
| --- | --- | --- |
| `--model NAME` | Obbligatoria | Il nome da registrare per il modello. `--saved-model NAME` usa quello di un modello salvato. |
| `--subject NAME` | `unknown` | Da dove provengono le risposte: `consumer` per un’app di chat, `local` per un modello sul tuo computer, `agent` per un programma che lavora in più passaggi, `api` per una connessione diretta, oppure `unknown`. È una nota e non cambia le valutazioni. |
| `--execute-code` | Disattivata | [Esegue i programmi in Rust ricevuti](#code-execution) |
| `--out FILE` | Cartella `snapshots` | Dove salvare lo snapshot |

Una voce del foglio, qui abbreviata, ha questo aspetto. Cambia solo l’ultima riga:

```json
{
  "task": "replay-002",
  "attempt": 1,
  "prompt": "Solve 9 * (x + (40)) - (-15) = 141 for x...",
  "answer": "-26"
}
```

Una risposta può avere al massimo 32 KiB. Una risposta lasciata come `null` diventa **Mancante**, non sbagliata. Non cambiare l’ordine delle voci. Un foglio creato con `--baseline` viene importato come nuovo test, quindi puoi confrontarlo con quello snapshot, a meno che non sia una simulazione. Nell’app la stessa operazione si trova in [Importazione manuale](#manual-import).

Nessuno dei due comandi invia qualcosa. Ciò che scrivi nella pagina di un modello viene inviato al suo provider.

### Comandi di lettura

Mostrano uno snapshot, ne verificano l’integrità e confrontano due snapshot. Questi comandi non inviano richieste e non modificano file.

- `inspect` mostra le impostazioni, i punteggi e ogni domanda con risposta e valutazione.
- `compare` indica che cosa è cambiato tra due snapshot e con quale certezza. Quello più vecchio va scritto per primo. Mostra le risposte cambiate, e con `--details` anche il resto.
- `find` cerca parole nelle domande e nelle risposte.
- `verify` controlla il checksum, le domande e i punteggi automatici.

```sh
modelshot inspect latest --list
modelshot inspect latest --task replay-001 --text
modelshot compare baseline latest --only changed
modelshot find latest "train" --limit 5
modelshot verify latest
```

| Opzione di `inspect` e `compare` | Funzione |
| --- | --- |
| `--list` | Mostra una riga per ogni risposta, come la [mappa delle risposte](#answer-map) |
| `--task ID` | Mostra una domanda in base al suo ID nell’elenco, per esempio `replay-001`, oppure al suo ID o numero in un tuo benchmark. Un ID ha la precedenza su un numero. `--attempt N` ne mostra una sola prova. `--question` è la stessa opzione. |
| `--only KIND` | Mostra un solo tipo di risposte: `below` sotto il punteggio pieno, `ungraded` non valutate, `waiting` in attesa di una persona, `all` tutte, oppure `changed` in un confronto |
| `--failures` | Esclude le risposte con il punteggio pieno. In un confronto mostra le risposte alle domande ripetute sotto il punteggio pieno e quelle che hanno perso la valutazione. |
| `--search WORDS` | Mostra le domande con queste parole nell’ID, nella categoria, nell’abilità o nel titolo. Categoria e abilità funzionano anche insieme, per esempio `programming/rust-iterators`. |
| `--text` | Mostra domanda, risposta attesa e risposta come sono state scritte, con gli a capo |
| `--field PART` | Con `--task`, stampa un solo testo e nient’altro, per un file o un altro programma: `question`, `expected`, `answer`, oppure `before` in un confronto |
| `--skills` | Mostra il punteggio di ogni abilità invece delle risposte |
| `--method NAME` | Conta solo le valutazioni `deterministic`, `ai` o `human` |

`deterministic` indica le regole automatiche, `ai` un giudice e `human` una persona. Vedi [Valutazione delle risposte](#grading). In quel caso una risposta senza una valutazione di quel tipo conta come non valutata.

Se le domande di un tuo benchmark cambiano, ognuna ha una variante ripetuta e una nuova. Il numero le indica allora entrambe, quindi il programma chiede di sceglierne una, per esempio `replay-001` o `fresh-001`.

| Opzione di `compare` | Valore predefinito | Funzione |
| --- | --- | --- |
| `--details` | Disattivata | Mostra tutto: i punteggi e i [test](#changes-by-task-group) di ogni categoria, l’andamento di ogni esecuzione, le impostazioni diverse e le risposte rimaste uguali |
| `--diff` | Disattivata | Mostra riga per riga le differenze tra le due risposte a una domanda |
| `--fresh` | Disattivata | Mostra anche le risposte alle domande nuove dello snapshot più recente. Per queste non esiste una risposta precedente. |
| `--threshold N` | 0.05 | La variazione più piccola che per te conta, da 0 a 1. Il valore 0.05 corrisponde a 5 punti percentuali. |
| `--fail-on-regression` | Disattivata | Termina con il codice di uscita 1 se una domanda ripetuta ha ottenuto un punteggio più basso, se non se ne può confrontare nessuna o se i due snapshot contengono le stesse risposte |

`--fail-on-regression` serve per gli script. Basta una sola risposta con un punteggio più basso per attivarla, e questo può dipendere anche solo dal caso. Non prova che il modello sia cambiato. Vedi [Come interpretare le differenze di punteggio](#interpreting-score-changes). Senza questa opzione, anche un risultato negativo termina con 0.

`find` mostra le risposte che contengono tutte le parole, senza distinguere tra maiuscole e minuscole né tra lettere con e senza accento. Cerca anche nella domanda e nel suo nome, e basta una parte di una parola più lunga. Con `--baseline SNAPSHOT` cerca anche nelle risposte di uno snapshot precedente. `--limit N` cambia il numero di risposte mostrate, che è 50.

`verify` accetta uno o più snapshot. Per ognuno stampa una riga con **Verified** (verificato), oppure indica che cosa non va. Non può stabilire chi ha scritto il file.

`inspect` e `compare` leggono anche gli esempi della prima versione, cioè i file di `modelshot demo --legacy`. Per quelli non usare opzioni, tranne `--failures` e `--fail-on-regression` di `compare`.

Se compare **incompatible runs** (esecuzioni incompatibili), vedi [Snapshot non confrontabili](#two-snapshots-cannot-be-compared).

### Comandi per la valutazione

Valutano le risposte o ripetono una valutazione. Il risultato viene salvato come nuovo snapshot, e l’originale non viene modificato.

- `regrade` applica di nuovo le regole automatiche alle risposte salvate. Salva un nuovo file se una valutazione è cambiata, oppure sempre con `--out`. Vedi [Rivaluta offline](#regrade-offline).
- `review` aggiunge la valutazione di una persona. Vedi [Valuta una risposta](#review-an-answer).
- `judge` invia una risposta a testo libero a un secondo modello perché la valuti. Vedi [Giudice IA](#ai-judge).

`review` richiede tre passaggi. Elenca le risposte in attesa di una persona, ne mostra una con i relativi criteri e salva i tuoi giudizi:

```sh
modelshot snapshot --model mock:perfect --preset quick \
    --writing --seed 42
modelshot review latest
modelshot review latest --task replay-007
modelshot review latest --task replay-007 --reviewer "Ana" \
    --mark "pass:Explains R1 correctly." \
    --mark "pass:Explains the hold under R2." \
    --mark "fail:Leaves out the limit in R3."
```

Un giudizio è formato da `pass` o `fail`, due punti e il motivo, che può avere fino a 2048 byte, circa 2.000 lettere. Una risposta a testo libero richiede un giudizio per ogni criterio, nello stesso ordine. Qualsiasi altra risposta ne richiede uno solo in totale, che ha la precedenza sulla valutazione automatica. La risposta deve essere completa.

| Opzione | Valore predefinito | Funzione |
| --- | --- | --- |
| `--task ID` | Obbligatoria per `judge` | La domanda da leggere o da valutare, per `review` e `judge`. Accetta gli stessi nomi di `inspect`. |
| `--attempt N` | 1 | Quale prova, per `review` e `judge` |
| `--reviewer NAME` | Obbligatoria per una valutazione | Chi dà la valutazione, per `review`. Il nome viene salvato nello snapshot. |
| `--mark MARK` | Nessuno | Un giudizio, per `review`. Ripetila per ogni criterio. |
| `--verdict FILE` | Nessuno | In alternativa, i giudizi in un file, fino a 64 KiB, oppure `-` per l’input standard |
| `--offline` | Sempre attiva | Per `regrade`. Non ha effetto, perché `regrade` non invia mai nulla. |
| `--out FILE` | Cartella `snapshots` | Dove salvare il nuovo snapshot |

Un file per `--verdict` ha questo aspetto:

```json
{
  "marks": [
    { "pass": true, "evidence": "Explains R1 correctly." },
    { "pass": true, "evidence": "Explains the hold under R2." },
    { "pass": false, "evidence": "Leaves out the limit in R3." }
  ]
}
```

`judge` accetta solo una risposta completa a testo libero. Accetta anche le [opzioni sul modello](#capture-and-repeat-commands), da `--provider` a `--key-from`. Indica il giudice con `--provider` e `--model`, oppure con `--saved-model`. Una simulazione non può fare da giudice. Un provider cloud richiede `--allow-remote` e la relativa chiave. Con `--dry-run` il comando mostra che cosa verrebbe inviato e che cosa manca ancora, e non invia nulla.

> Un giudice riceve la domanda, le regole di valutazione, la risposta attesa e la risposta. Ogni richiesta a un provider cloud può costare denaro.

Se la risposta del giudice non è una valutazione utilizzabile, il nuovo snapshot conserva quella risposta e la valutazione precedente, e il comando termina con il codice di uscita 1.

### Comandi per esportazione e cronologia

Esportano report, creano un’immagine da pubblicare, elencano gli snapshot salvati e recuperano le risposte di un’esecuzione interrotta.

```sh
modelshot history --last 5
modelshot trend
modelshot export latest --baseline baseline --out report.html
modelshot share latest --baseline baseline --copy
```

| Opzione di `export` | Valore predefinito | Funzione |
| --- | --- | --- |
| `--baseline SNAPSHOT` | Nessuno | Aggiunge un confronto con questo snapshot precedente |
| `--format NAME` | Dal nome del file, oppure `html` | `html` per la lettura in un browser, `json` per altri programmi |
| `--redact` | Disattivata | Esclude domande, risposte, nomi e impostazioni |
| `--with-history` | Disattivata | Aggiunge i punteggi di snapshot precedenti confrontabili del tuo elenco. Non insieme a `--redact` o `--method`. |
| `--method NAME` | Valutazione valida più recente | Usa solo le valutazioni `deterministic`, `ai` o `human`. Con `ai` e `human` il report esclude le risposte che non hanno una valutazione di quel tipo. Un confronto elenca comunque le risposte che ne hanno una in una sola delle due esecuzioni. |
| `--out FILE` | Vedi sotto | Il nuovo report, o la cartella in cui salvarlo. A un nome senza `.html` o `.json` viene aggiunta l’estensione. |

Senza `--out`, il report di uno snapshot indicato tramite il suo file viene salvato accanto a quel file. Qualsiasi altro viene salvato nella cartella `exports` della cartella dei dati.

> Un report completo contiene tutte le domande e le risposte. Leggi [Informazioni private](#private-information) prima di condividerne uno.

`--with-history` richiede almeno due esecuzioni complete dello stesso modello e delle stesse domande nella cartella `snapshots`, compresa questa. Altrimenti il report viene salvato senza il grafico della cronologia, e un messaggio lo segnala.

`share` crea [l’immagine di un risultato](#share-an-image) da pubblicare. L’immagine non contiene domande né risposte.

| Opzione di `share` | Valore predefinito | Funzione |
| --- | --- | --- |
| `--baseline SNAPSHOT` | Nessuno | Mostra la variazione rispetto a questo snapshot precedente |
| `--copy` | Disattivata | Copia l’immagine, pronta da incollare |
| `--text` | Disattivata | Stampa lo stesso risultato come testo |
| `--dark` | Disattivata | Crea l’immagine su sfondo scuro |
| `--benchmark-name WHEN` | `show` per l’esempio e per i benchmark del marketplace, altrimenti `hide` | `show` inserisce nell’immagine il nome di un benchmark proveniente da un file, `hide` lo esclude |
| `--out FILE` | Vedi sotto | Il nuovo file PNG, o la cartella in cui salvarlo |

Senza `--out`, `--copy` e `--text`, l’immagine viene salvata nella stessa posizione di un report. In Linux, un’immagine copiata resta disponibile finché non copi qualcos’altro, anche dopo la fine del comando. Senza un ambiente grafico non ci sono appunti, e un messaggio lo segnala. In quel caso salva l’immagine in un file.

| Opzione di `history` | Valore predefinito | Funzione |
| --- | --- | --- |
| `--search WORDS` | Tutti | Elenca gli snapshot il cui modello, provider, benchmark, tipo e data contengono tutte queste parole |
| `--model NAME` | Tutti i modelli | Elenca un solo modello. Scrivi il nome esatto. |
| `--since TIME` | Tutti | Elenca gli snapshot salvati da allora: un periodo come `7d`, o una data come `2026-12-01` |
| `--last N` | Tutti | Elenca solo questo numero di snapshot, i più recenti |
| `--json` | Disattivata | Stampa l’elenco per altri programmi, con l’ID e il percorso completi di ogni snapshot |
| `--threshold N` | 0.05 | Di quanto deve spostarsi il punteggio delle domande ripetute per contare come variazione, da 0 a 1 |
| `--rebuild` | Disattivata | Prima [ricostruisce l’indice](#rebuild-index) |

L’elenco mostra gli snapshot della cartella `snapshots`, a partire dal più vecchio. Ognuno ha una riga con l’inizio dell’ID, l’ora, i punteggi e il modello. `inspect` e `--json` mostrano il percorso di un file. Uno snapshot salvato altrove con `--out` non compare. I file che non si possono leggere, le copie e le esecuzioni interrotte hanno righe proprie.

`trend` segue le esecuzioni con lo stesso modello, le stesse impostazioni e le stesse domande, e mostra come si è spostato il punteggio dall’una all’altra. Senza un nome usa l’esecuzione completa più recente. Ha le opzioni `--threshold` e `--json`. Non spiega perché un punteggio si è spostato. Con almeno tre esecuzioni, sotto l’elenco compaiono tre numeri in punti percentuali:

- **change per run** (variazione per esecuzione) indica di quanto si sposta in media il punteggio da un’esecuzione alla successiva, se si considerano tutte le esecuzioni come un’unica retta.
- **largest step** (spostamento massimo) è lo spostamento più grande tra due esecuzioni consecutive.
- **largest fall from an earlier high** (calo massimo da un picco precedente) è la distanza massima di un punteggio dal migliore che lo ha preceduto.

Le ultime parole confrontano questi numeri con `--threshold`, in quest’ordine. **abrupt change** (variazione brusca) significa che lo spostamento massimo raggiunge la soglia. **gradual change** (variazione graduale) significa che nessun singolo spostamento la raggiunge, ma la variazione per esecuzione, sommata dalla prima all’ultima, sì. **fall from an earlier high** (calo da un picco precedente) significa che la raggiunge solo il calo massimo. Altrimenti compare **below threshold** (sotto la soglia).

`recover` salva le risposte di un’esecuzione interrotta. Se il programma o il computer si ferma durante un’esecuzione con un modello reale, resta un file che termina con `.pending`, nella cartella `snapshots` o accanto al file indicato con `--out`. `modelshot recover` elenca quelli nella cartella. Con il nome di un file, o con il nome che hai dato a `--out`, ne crea uno snapshot:

```sh
modelshot recover capture-1700000000000-4242.pending
```

Non viene inviato di nuovo nulla. Il nuovo snapshot è incompleto. La prima domanda senza una risposta riceve lo stato **Interrotta**, le altre **Annullata**. Un file `.pending` della cartella `snapshots` viene spostato nella cartella `recovered`. Con `--keep` o `--out` resta dov’è, e `modelshot recover` continua a elencarlo. Un file accanto a quello di `--out` non viene spostato. Eliminalo dopo aver salvato le sue risposte, perché fino ad allora nessuna esecuzione può usare quel nome. `--out FILE` indica dove salvare lo snapshot. La richiesta ancora aperta al momento dell’interruzione può comunque essere addebitata. Un file danneggiato compare nell’elenco con il motivo e senza un comando. Vedi [File interrotti, danneggiati e duplicati](#interrupted-damaged-and-duplicate-files).

### Comandi per i benchmark

Servono a creare benchmark in un editor di testo, provare risposte e gestire i benchmark della tua libreria. Questi comandi non inviano richieste.

```sh
modelshot benchmark new --example --out quiz.json
modelshot benchmark check quiz.json
modelshot benchmark try quiz.json --question 1 --answer 85
modelshot benchmark save quiz.json
modelshot snapshot --model mock:perfect --pack Everyday-questions
```

`new` crea un foglio, un file `.json` con le tue domande. Aprilo in qualsiasi editor di testo, modificalo e salvalo. `check` indica tutto ciò che manca. `try` indica se una risposta conterebbe come giusta, e perché. `save` trasforma il foglio in un benchmark finito nella tua libreria.

| Comando | Funzione |
| --- | --- |
| `list` | Mostra le dimensioni integrate, l’esempio pubblico e [la tua libreria](#your-library) |
| `show NAME` | Descrive un benchmark. `--questions` stampa tutte le domande. |
| `new` | Crea un benchmark vuoto, dall’esempio o da un foglio di calcolo |
| `edit NAME` | Crea una nuova versione di un benchmark. Quella precedente resta. |
| `check FILE` | Elenca tutto ciò che manca o è sbagliato in un foglio, un benchmark o una tabella |
| `try FILE` | Prova una risposta a una domanda |
| `save SHEET` | Salva un foglio nella tua libreria |
| `add FILE` | [Aggiunge un benchmark finito](#import-a-benchmark) che qualcuno ti ha inviato |
| `export NAME --out FILE` | [Crea una copia da condividere](#export-a-benchmark) |

`NAME` è il nome nella tua libreria, un nome con la versione come `Quiz@2`, la parola `example`, oppure un file. Senza una versione indica la più recente. Se due benchmark diversi hanno lo stesso nome e la stessa versione, il nome non indica nessuno dei due. In quel caso scrivi il percorso del file, che trovi con `list`.

**Lettura di un benchmark**

`list` ha le opzioni `--search WORDS` e `--json`. Quelle di `show` sono queste:

| Opzione di `show` | Funzione |
| --- | --- |
| `--questions` | Stampa tutte le domande con le risposte |
| `--question N` | Stampa una domanda, in base al suo ID o al suo numero |
| `--version-of-question N` | Mostra solo questa variante di una domanda che ne ha più di una |
| `--field PART` | Stampa un solo testo della domanda e nient’altro: `question`, `answer` o `explanation` |
| `--hide-answers` | Esclude risposte, spiegazioni e criteri |
| `--seed N` | Quali domande di una dimensione integrata mostrare |

**Scrittura di un benchmark**

`new` può leggere le domande da una tabella salvata come CSV o TSV da un foglio di calcolo. La prima colonna contiene la domanda, la seconda la risposta, e una terza può contenere la spiegazione:

```sh
modelshot benchmark new --from questions.csv --out my-quiz.json
```

| Opzione di `new` ed `edit` | Funzione |
| --- | --- |
| `--out SHEET` | Crea un foglio da modificare. Senza questa opzione il benchmark viene aggiunto subito alla libreria, e per questo servono delle domande. |
| `--from FILE` | Prende le domande da una tabella. `-` le legge dall’input standard. |
| `--name TEXT` | Il nome del benchmark |
| `--rotating` | Dà a ogni domanda [più varianti](#question-versions) |
| `--no-finish` | Non aggiunge la riga che chiede al modello di terminare con “The answer is: X”. In `edit` si usa con `--from` e vale per quelle domande. Per le altre, cambia `ask_to_finish` nel foglio. |
| `--example` | Per `new`. Parte da tre domande finite. |
| `--rule RULE` | Per `new`. [Metodo di valutazione](#grading-method) delle risposte: `short`, `exact`, `json` o `written` |
| `--dry-run` | Per `new`. Mostra che cosa verrebbe creato e non scrive nulla. |
| `--only LIST` | Per `edit`. Mantiene solo alcune domande, per esempio `1-10,15`. Funzionano anche gli ID. |
| `--fixed` | Per `edit`. Mantiene solo la prima variante di ogni domanda. |

In `new` e `save`, `--next-version` usa la prossima versione libera quando la libreria contiene già quella indicata. Se dalla versione più recente non è cambiato nulla, non viene salvato nulla. In `add`, `--keep-both` aggiunge un benchmark anche se un altro ha lo stesso nome e la stessa versione. Da quel momento solo il percorso del file distingue i due, e il comando indica entrambi i percorsi. Se aggiungi una versione più alta, il nome da solo indica quella, e il comando spiega come raggiungere la precedente.

Per un benchmark che si chiama `quick`, `standard` o `thorough` come una dimensione integrata serve anche la versione, per esempio `quick@1`.

`try` richiede `--question N` e la risposta: `--answer TEXT`, oppure `--answer-file FILE` se è lunga. Per una domanda con più varianti puoi usare anche `--version-of-question N`.

Le prime righe di un foglio ne spiegano l’uso. Il foglio ha i campi `name`, `version`, `author`, `source` e `license` per l’intero benchmark, e un elenco di domande. Ogni domanda richiede `question` e `answer`. I campi `rule`, `ask_to_finish`, `explanation`, `topic`, `skill`, `level` e `id` si possono omettere.

### Comandi per il marketplace

Cercano e scaricano benchmark condivisi da altre persone, o creano un tuo elenco condiviso. Tre comandi leggono un elenco, e tre lavorano solo con file sul tuo computer.

```sh
modelshot marketplace list --search sql
modelshot marketplace show read-sql
modelshot marketplace get read-sql
```

- `list` mostra i benchmark disponibili, ognuno con nome breve, versione, titolo, riassunto, autore, data, numero di domande, lingua e licenza. In un marketplace con account mostra anche il nome GitHub di chi l’ha pubblicato, la valutazione e i download, e disegna gli ultimi 30 giorni come una riga di blocchi. Tutte le righe hanno la stessa scala, indicata sotto l’elenco.
- `show NAME` descrive un benchmark, con autore, versioni, abilità valutate e prima domanda. Disegna i download degli ultimi 30 giorni come una riga di blocchi con una scala propria. Un trattino è un giorno senza download, un punto è un giorno precedente alla pubblicazione. Indica un autore precedente o una licenza precedente quando il file li contiene.
- `get NAME` scarica un benchmark, lo verifica e lo aggiunge alla [tua libreria](#your-library), dove lo trova anche l’app. Ripetere il comando non cambia nulla.

`NAME` può includere una versione, per esempio `read-sql@1`. Senza una versione ottieni la più recente.

> Questi tre comandi leggono ogni volta l’elenco da `api.modelshot.dev`, a meno che tu non aggiunga `--offline` a `list` o `show`. Il server vede il tuo indirizzo di rete, come qualsiasi sito web. I comandi non inviano chiavi, snapshot o benchmark, e non costano nulla.

| Opzione | Valore predefinito | Funzione |
| --- | --- | --- |
| `--search WORDS` | Tutti | Per `list`. Mostra i benchmark la cui descrizione contiene tutte le parole. |
| `--language NAME` | Tutte | Per `list`. Mostra una sola lingua, in base al suo codice o al suo nome inglese, per esempio `es` o `Spanish`. |
| `--topic NAME` | Tutti | Per `list`. Mostra un solo argomento. Ripetila per più argomenti insieme. |
| `--topics` | Disattivata | Per `list`. Mostra le lingue e gli argomenti con il numero di benchmark. |
| `--sort ORDER` | `newest` | Per `list`. L’ordine: `newest` (i più recenti), `recent-downloads` (i più scaricati negli ultimi 30 giorni), `downloads` (i più scaricati in totale) o `rating` (quelli con la valutazione più alta, con in fondo quelli che hanno meno di 5 valutazioni). Tutti tranne `newest` richiedono un marketplace con account. |
| `--json` | Disattivata | Per `list`. Stampa l’elenco per altri programmi. |
| `--version V` | La più recente | Per `show` e `get`. Sceglie una versione precedente, come `NAME@V`. |
| `--questions` | Disattivata | Per `show`. Scarica il benchmark, stampa i riconoscimenti del file e ogni domanda con la risposta attesa, e non salva nulla. |
| `--offline` | Disattivata | Per `list` e `show`. Legge la copia dell’ultimo elenco e non contatta nessuno. |
| `--out FILE` | La tua libreria | Per `get`. Crea un nuovo file invece di aggiungere il benchmark alla libreria. |
| `--keep-both` | Disattivata | Per `get`. Aggiunge il benchmark anche se la libreria ne contiene un altro con questo nome e questa versione. In seguito solo il percorso del file distingue i due. |
| `--from PLACE` | Il marketplace di Modelshot | Per tutti e tre. Legge un altro marketplace, un indirizzo `https` o una cartella. Ha la precedenza sulla variabile `MODELSHOT_MARKETPLACE`. |

Prova un benchmark con una simulazione prima di interrogare un modello reale:

```sh
modelshot snapshot --model mock:perfect --pack read-sql
```

**Creazione di un tuo elenco**

Un marketplace è una cartella che contiene il file `index.json` e una cartella `listings` con un file per ogni benchmark. Può trovarsi su un disco condiviso o su un server web con un indirizzo `https`. Questi comandi la riempiono e non inviano nulla. Qui `my-quiz` è un benchmark della tua libreria:

```sh
mkdir my-marketplace
modelshot marketplace prepare my-quiz \
    --title "Dates and calendars" \
    --summary "Counts days and compares time zones." \
    --author "Ana" --topics "dates, planning" --out dates.json
modelshot marketplace accept dates.json --catalog my-marketplace
modelshot marketplace index --catalog my-marketplace --check
modelshot marketplace list --from my-marketplace
```

`prepare` prende un benchmark, aggiunge la descrizione e crea un nuovo file. Il benchmark originale resta invariato.

| Opzione di `prepare` | Valore predefinito | Significato |
| --- | --- | --- |
| `--title TEXT` | Obbligatoria | Il titolo nell’elenco, da 3 a 80 caratteri |
| `--summary TEXT` | Obbligatoria | Che cosa mette alla prova, da 20 a 280 caratteri |
| `--author NAME` | Dal benchmark | Il nome visibile a tutti, da 2 a 200 caratteri |
| `--topics LIST` | Obbligatoria | Da uno a cinque argomenti separati da virgole, ognuno da 2 a 24 caratteri tra lettere, cifre e trattini. Le maiuscole diventano minuscole, gli accenti vengono tolti e gli spazi diventano trattini. |
| `--language CODE` | `en` | La lingua delle domande, un codice di due o tre lettere minuscole. `mul` significa più lingue. |
| `--name NAME` | Quello del benchmark | Un altro nome breve |
| `--version V` | Quella del benchmark | Un’altra versione |
| `--own-work` | Disattivata | Omette un autore precedente indicato nel benchmark, perché eri tu |
| `--terms NAME` | Dal benchmark, oppure `CC-BY-4.0` | La [licenza](#share-your-own-benchmark): `CC-BY-4.0`, `CC0-1.0`, `CC-BY-SA-4.0`, `MIT` o `Apache-2.0`. Se il benchmark ne ha un’altra, questa resta nel file e nell’elenco, tranne `Private` e `Check original terms`. |
| `--out FILE` | Obbligatoria senza `--dry-run` | Nome del nuovo file |
| `--dry-run` | Disattivata | Controlla tutto e non scrive nulla |

`prepare` rifiuta un testo che sembra una chiave API. Una riga che comincia con **Check before you share it** (controlla prima di condividere) segnala un indirizzo email o una cartella di un computer personale, con il numero della domanda. Segnala anche un autore e una licenza che il benchmark aveva già. La licenza precedente vale ancora, quindi condividi il benchmark solo se lo consente. Il file viene salvato comunque. Se qualcosa non va, correggi il benchmark e preparalo di nuovo con un altro nome.

`accept FILE` verifica di nuovo il file preparato, lo copia nella cartella e aggiorna l’elenco. `index` ricrea l’elenco a partire dai file, per esempio dopo che ne hai eliminato uno.

| Opzione | Valore predefinito | Funzione |
| --- | --- | --- |
| `--catalog FOLDER` | Obbligatoria | La cartella del marketplace, per `accept` e `index`. Deve già esistere. |
| `--check` | Disattivata | Per `index`. Non cambia nulla e termina con il codice di uscita 1 se un file o l’elenco non è in ordine. |

Entrambi i comandi applicano queste regole:

- Una versione pubblicata non cambia mai. Per un benchmark corretto, indica una nuova versione nell’[editor](#version-and-credits).
- Un nome breve appartiene al suo primo autore.
- Due benchmark con nomi brevi diversi non possono avere lo stesso titolo, né le stesse domande e risposte nello stesso ordine.

> Un file pubblicato contiene tutte le domande e le risposte attese. Se lo rimuovi dalla cartella, le copie già scaricate da altre persone restano.

### Comandi per l’account del marketplace

Questi comandi svolgono nel terminale le operazioni che le pagine del marketplace offrono con un account. L’accesso è lo stesso dell’app, quindi basta effettuarlo una volta.

```sh
modelshot marketplace login
modelshot marketplace prepare my-quiz \
    --title "Dates and calendars" \
    --summary "Counts days, finds weekdays and compares time zones." \
    --author "Your name" --topics "dates, planning" --out dates.json
modelshot marketplace publish dates.json
```

L’ultimo comando non pubblica ancora nulla. Indica dove leggere le condizioni e la loro data. Ripetilo con quella data, come in `--accept-terms 2026-12-22`, per accettarle e per confermare che puoi condividere il file.

| Comando | Funzione |
| --- | --- |
| `login` | Mostra un codice per l’[accesso](#sign-in-to-a-marketplace) e aspetta |
| `logout` | Ti disconnette da questo computer, o da tutti i tuoi computer con `--everywhere` |
| `account` | Mostra benchmark, valutazioni e segnalazioni del [tuo account](#marketplace-account) |
| `publish FILE` | [Pubblica](#publish-a-benchmark) un file creato da `prepare` |
| `withdraw NAME VERSION` | Ritira una versione, con `--yes` |
| `ratings NAME` | Mostra quante persone hanno dato ogni numero di stelle, e le ultime valutazioni con i loro commenti |
| `rate NAME` | Lo [valuta](#rate-a-shared-benchmark) con `--stars N`, e con un commento in `--text`. Senza `--text` un commento precedente resta, e `--text ""` lo elimina. |
| `unrate NAME` | Elimina la tua valutazione. Se un moderatore l’ha nascosta, viene eliminato solo il testo. |
| `report NAME` | [Segnala](#report-a-shared-benchmark) un problema con `--reason` e `--detail` |
| `unreport NUMBER` | Elimina la tua segnalazione. `account` ne mostra il numero. |
| `delete-account` | Elimina l’account e ciò che ha pubblicato, con `--yes` |
| `moderate` | Il lavoro dei [moderatori](#moderation-page) |

| Opzione | Funzione |
| --- | --- |
| `--accept-terms DATE` | Accetta le condizioni di questa data in `publish` |
| `--accept-remarks` | Pubblica anche se sono stati trovati indirizzi email o percorsi personali. Una chiave blocca sempre la pubblicazione. |
| `--version VERSION` | Segnala o nasconde questa versione. Senza questa opzione, una segnalazione riguarda la più recente. |
| `--reason NAME` | `wrong`, `copied`, `private`, `harmful` o `other` |
| `--detail TEXT` | Che cosa dovrebbero sapere i moderatori, almeno 10 caratteri |
| `--nameless` | Omette il tuo nome GitHub dalla segnalazione |
| `--yes` | Conferma `withdraw`, `delete-account` e `moderate close-account`. Senza questa opzione i comandi indicano solo che cosa succederebbe. |
| `--from ADDRESS` | Usa un altro marketplace, in base al suo indirizzo `https`. L’indirizzo compare poi anche nei comandi suggeriti da un messaggio. |

I moderatori cominciano con `moderate list`. `moderate read NAME VERSION` stampa i riconoscimenti del file e tutte le domande, e alla fine il comando che approva esattamente quel file, con il suo `--sha256`. `moderate hide NAME` richiede `--version` o `--every-version`, e il motivo in `--note`. Chiude anche le segnalazioni aperte su ciò che nasconde. `moderate ratings NAME` mostra il numero di ogni account, da indicare in `--account` con `moderate hide-rating NAME`. Modelshot non può annullare queste due operazioni, e nessuno dei due comandi chiede conferma. `moderate close-reports NAME VERSION` chiude le segnalazioni fino al numero in `--report`. `moderate close-account NUMBER` richiede `--yes`.

> Se compare **The answer did not arrive, so this may have been done.** (la risposta non è arrivata, quindi l’operazione può essere stata eseguita), la connessione si è interrotta dopo l’invio della richiesta. Controlla con `account` prima di ripeterla. Dopo `delete-account` non effettuare l’accesso per controllare, perché creeresti un nuovo account.

### Comandi per chiavi e modelli

Salvano chiavi API, elencano i modelli di un provider e salvano modelli e profili con un nome.

**Quale chiave usa un’esecuzione**

Senza un’opzione, un’esecuzione usa la chiave della variabile d’ambiente del provider. Se la variabile manca, usa la chiave che hai salvato qui o nell’app. Le variabili sono `OPENAI_API_KEY`, `ANTHROPIC_API_KEY`, `GEMINI_API_KEY` e `OPENROUTER_API_KEY`.

> Una chiave salvata non dà nessuna autorizzazione. Un’esecuzione con un provider cloud richiede ogni volta `--allow-remote`.

| Valore di `--key-from` | Origine della chiave |
| --- | --- |
| `auto` | La variabile, altrimenti la chiave salvata |
| `env` | Solo la variabile |
| `saved` | Solo la chiave salvata |
| `ask` | La scrivi tu. Non viene mostrata né salvata. |
| `stdin` | Una riga dell’input standard |

**Salvataggio di una chiave**

`key` conserva una chiave nell’archivio delle password del sistema, lo stesso [usato dall’app](#remember-a-key). Funziona in Windows, e in Linux con GNOME Keyring. In macOS non viene salvato nulla, quindi usa la variabile o `--key-from ask`.

| Comando | Funzione |
| --- | --- |
| `key list` | Indica quale chiave userebbe un’esecuzione per ogni provider. Non apre l’archivio e non contatta nessuno. |
| `key save PROVIDER` | Chiede la chiave, non la mostra e la salva. `--stdin` la legge dall’input standard, e `--from-env` usa quella della variabile. |
| `key check PROVIDER` | Chiede al provider se accetta la chiave. Non viene inviata nessuna domanda di un benchmark. |
| `key unlock` | Apre l’archivio delle password, se il sistema l’aveva bloccato |
| `key forget PROVIDER` | Elimina la chiave salvata. L’archivio ne conserva una per ogni provider, quindi l’eliminazione vale anche per le altre tue cartelle dei dati. La chiave stessa resta valida finché non la elimini presso il provider. |

**Modelli di un provider**

```sh
modelshot models --provider ollama
```

`models` stampa l’[elenco](#model-list) fornito dal provider. `--search WORDS` ne mostra solo alcuni, `--model ID` indica se un modello è nell’elenco, e `--json` stampa l’elenco per altri programmi. `key check` e `models` contattano un provider cloud solo con `--allow-remote`. Inviano la chiave e nessuna domanda.

**Modelli salvati**

```sh
modelshot saved model add ollama llama3.2 --name home
modelshot snapshot --saved-model home
```

`saved model` ha i comandi `list`, `add`, `edit` e `delete`. Le modifiche valgono anche per i [modelli salvati](#saved-models) dell’app.

| Opzione | Funzione |
| --- | --- |
| `--name NAME` | Per `add` e `edit`. Un nome breve scelto da te. |
| `--endpoint URL` | Per `add` e `edit`. L’indirizzo di un server su questo computer. |
| `--from SNAPSHOT` | Per `add`. Salva il modello di uno snapshot. |
| `--id ID` | Per `edit`. Un altro ID modello. |
| `--unset WORD` | Per `edit`. Rimuove il nome, con `name`, o l’indirizzo, con `endpoint`. |
| `--provider NAME` | Per `list`. Solo i modelli di questo provider. |
| `--json` | Per `list`. Stampa l’elenco per altri programmi. |

**Profili di impostazioni**

```sh
modelshot saved profile add careful --temperature 0 --retries 2
modelshot snapshot --saved-profile careful --dry-run \
    --provider ollama --model llama3.2
```

`saved profile` ha i comandi `list`, `show`, `add`, `edit`, `copy` e `delete`. `add` e `edit` accettano le opzioni di uno [snapshot](#capture-and-repeat-commands) che riguardano le impostazioni, da `--system` a `--max-requests`. `edit` accetta anche `--name` per un nuovo nome e `--unset` per riportare un’impostazione al valore predefinito. `add` può partire da uno snapshot con `--from SNAPSHOT`, e `--with-system-prompt` ne prende anche il prompt di sistema. `show` con `--provider` e `--model`, oppure con `--saved-model`, indica che cosa chiederebbe un’esecuzione a quel modello.

Se un messaggio dice che `saved.json` non si può leggere, `modelshot saved reset` mette da parte il file e crea un elenco vuoto.

### Comandi per progettare uno studio

Verificano se i livelli di difficoltà si comportano come previsto, stimano quante domande servono e provano l’ambiente isolato per l’esecuzione del codice.

`calibrate` aiuta a capire se il livello 3 è davvero più difficile del livello 1. Raggruppa i punteggi delle domande nuove per abilità e livello. Indica più snapshot dello stesso modello con le stesse impostazioni e lo stesso numero di prove. Una domanda che compare due volte conta una volta sola.

```sh
modelshot calibrate latest
```

| Opzione di `calibrate` | Valore predefinito | Funzione |
| --- | --- | --- |
| `--method NAME` | `deterministic` | Quali valutazioni usare: `deterministic`, `ai` o `human` |
| `--json` | Disattivata | Stampa il punteggio di ogni domanda per altri programmi, senza il testo |

Un intervallo di confidenza al 95% compare solo per un gruppo con almeno 12 domande valutate i cui punteggi non sono tutti uguali. Altrimenti compare **95% interval unavailable** (intervallo al 95% non disponibile). Pochi snapshot dicono poco sui livelli in generale. Un benchmark con domande fisse non ha domande nuove, quindi non c’è nulla da raggruppare.

`power` aiuta a decidere quante domande servono. Stima quanto spesso un confronto rileverebbe una variazione reale. Indica che cosa ti aspetti:

| Opzione di `power` | Valore predefinito | Funzione |
| --- | --- | --- |
| `--pairs N` | Obbligatoria | Numero di domande ripetute, da 1 a 256 |
| `--discordance N` | Obbligatoria | Quota di domande che cambiano in una direzione o nell’altra, maggiore di 0 e fino a 1 |
| `--effect N` | Obbligatoria | Quota di domande perse meno quota di domande guadagnate, o il contrario. Non può superare la quota di domande che cambiano. |

```sh
modelshot power --pairs 50 --discordance 0.30 --effect 0.15
```

Qui cambia il 30% di 50 risposte, e una direzione prevale di 15 punti percentuali. Il risultato è 40,67%. A uno studio di queste dimensioni una variazione simile sfuggirebbe più spesso di quanto verrebbe rilevata. Un effetto negativo dà lo stesso risultato di uno positivo. La stima presuppone una sola prova per domanda, giusta o sbagliata, e domande indipendenti.

`sandbox` non ha opzioni. Verifica se questo computer può eseguire in un container isolato i programmi in Rust scritti da un modello. Per questo serve Docker con container Linux. Stampa il nome dell’immagine richiesta, cioè il sistema preparato all’interno del container. Modelshot non la scarica mai automaticamente. Se manca qualcosa, il comando lo indica e termina con il codice di uscita 1. Le esecuzioni senza `--execute-code` non ne hanno bisogno. Vedi [Esecuzione del codice](#code-execution).

## Risoluzione dei problemi

### L’app non si avvia

Cause e soluzioni se non compare nessuna finestra o se l’app si chiude subito. Gli snapshot salvati non ne risentono.

Avvia l’app da un terminale e leggi l’ultima riga. Indica che cosa manca.

```sh
modelshot-desktop
```

Se hai scaricato l’app come pacchetto, apri il terminale nella sua cartella. In Linux scrivi `./modelshot-desktop`, su un Mac `./Modelshot.app/Contents/MacOS/modelshot-desktop`. La riga comincia con `Modelshot desktop`. In Windows scrivi `.\modelshot-desktop.exe 2>&1 | ForEach-Object { "$_" }` in PowerShell. Senza l’ultima parte l’app non vi stampa nulla.

| La riga contiene | Soluzione |
| --- | --- |
| **A graphical session is required.** | Il terminale non ha uno schermo, per esempio su un computer remoto. Avvia l’app dal desktop, oppure usa la [riga di comando](#command-line-basics). |
| **Missing Linux keyboard libraries.** | Installa i pacchetti indicati sotto. |
| **MODELSHOT_HOME must be an absolute path** | La variabile contiene un percorso breve come `work`. Scrivilo per intero, per esempio `/home/ana/work`, oppure rimuovi la variabile. |
| **could not find a user data folder. Set MODELSHOT_HOME** | Il sistema non indica una cartella personale. Imposta la variabile. Vedi [Cartella dei dati](#data-folder). |
| **cannot save a file in the folder** | Non è possibile creare o leggere la cartella dei dati. Il resto della riga indica il motivo, per esempio un permesso mancante o un disco pieno. |
| **Failed to open connection to X server** | La variabile `DISPLAY` indica uno schermo che non risponde. Avvia l’app da un terminale aperto nel desktop. |
| Un altro testo con **winit** o **glutin** | Il driver grafico o la sessione del desktop ha un problema. Aggiorna il driver. In Linux installa anche i pacchetti indicati sotto. |

In Debian o Ubuntu:

```sh
sudo apt-get install libx11-6 libxcursor1 libxi6 libxrandr2 \
  libxcb1 libxkbcommon0 libxkbcommon-x11-0 libwayland-client0 \
  libegl1 libgl1 libgl1-mesa-dri
```

In Windows l’app richiede Direct3D 12. Se non compare nessuna finestra, aggiorna Windows e il driver grafico. Senza scheda grafica, come in molte macchine virtuali, la finestra è disegnata dal processore e una modifica può impiegare un secondo o più per comparire.

Se il sistema segnala che il programma non si può eseguire, il pacchetto può essere per un altro processore o sistema. Scarica quello adatto al tuo. I pacchetti non sono firmati da un editore verificato, quindi il sistema può mostrare un avviso. Lascia attiva la protezione del sistema, e non ignorare mai un avviso secondo cui l’app è danneggiata o dannosa. Confronta il pacchetto con il suo checksum nella [pagina Releases](https://github.com/occarjlg6/modelshot/releases), oppure compila l’app dal codice sorgente.

Se il testo è troppo grande o troppo piccolo, tieni premuto Ctrl e premi `-` o `+`. Ctrl e `0` ripristina la dimensione predefinita. Vedi [Dimensione testo](#text-size). Per riportare tutto l’aspetto allo stato iniziale, usa [Ripristina predefinite](#restore-defaults).

Se la finestra si apre con un messaggio, l’app funziona:

- **Lo snapshot di riferimento manca o è stato modificato, quindi ora non è impostato nessun riferimento. Scegline uno in Snapshot.** Il file è stato spostato, eliminato o modificato. Imposta un altro [riferimento](#baseline).
- **Impossibile leggere preferences.json. Avvio con le impostazioni predefinite offline.** Vedi [Preferenze danneggiate](#damaged-preferences).
- **Modelshot si è chiuso prima che salvassi questo benchmark. Eccolo di nuovo.** La bozza è aperta in **Benchmark**. Salvala o eliminala. Torna anche il testo che avevi incollato da un foglio di calcolo senza ancora aggiungerlo. Se può contenere una chiave API, Modelshot lo lascia fuori e te lo segnala.
- **Impossibile aprire**, seguito dal nome di un file che hai aperto insieme all’app. Vedi [Il file non si apre](#a-file-does-not-open).

### L’esecuzione non si avvia

Cause e soluzioni se il pulsante per l’esecuzione non è disponibile o se al posto di un’esecuzione compare un messaggio. Non è stata inviata nessuna domanda e non è stato addebitato nulla.

Se il pulsante principale è grigio, la riga sotto indica che cosa manca:

| Riga sotto il pulsante | Soluzione |
| --- | --- |
| **Inserisci l’ID del modello per continuare.** | Scrivi il [nome](#model-identifier) esatto usato dal provider, oppure sceglilo con **Carica modelli**. |
| **Inserisci il nome di un modello per importare le risposte.** | Scrivi il nome del modello che ha dato le risposte. |
| **Correggi il problema qui sopra per continuare.** | Il motivo è scritto in rosso nel modulo. |
| **Correggi il problema accanto a questo pannello per continuare.** | Il motivo è scritto in rosso accanto al pannello. |
| **Mancano ancora una chiave API e la tua autorizzazione.** | Inserisci la [chiave API](#api-key) e spunta la casella per [autorizzare l’esecuzione](#authorize-a-run). La riga indica solo ciò che manca. |
| **Correggi l’intervallo per continuare.** | Scrivi l’[intervallo](#interval) come un numero e un’unità, per esempio `30m`. |
| **Il riferimento e il modello devono essere entrambi reali o entrambi simulati.** | Una pianificazione confronta ogni esecuzione con lo snapshot di riferimento. Scegli un modello dello stesso tipo del [riferimento](#baseline), oppure un altro riferimento. |
| **Le importazioni manuali non si possono pianificare. Scegli un altro provider.** | Questo testo sostituisce il pulsante. Una pianificazione richiede un modello che risponda da solo. |

Se un testo in rosso indica un valore, quel valore è fuori dai limiti, come in **La temperatura deve essere compresa tra 0 e 2.** Per i decimali usa un punto o una virgola, come in `0.7` o `0,7`. I campi facoltativi possono restare vuoti. I valori si trovano in **Impostazioni avanzate** o nella pagina che precede l’esecuzione. Altri testi in rosso:

- Un testo che comincia con **L’indirizzo del server deve essere http://** significa che l’[indirizzo del server](#server-address) contiene un percorso come `/v1`, oppure indica un altro computer. Scrivilo come `http://127.0.0.1:8080`.
- **Il prompt di sistema supera 16 KiB.** Accorcia il [prompt di sistema](#system-prompt). 16 KiB sono circa 16.000 lettere semplici.
- **Il seed deve essere un numero intero da 0 a 18446744073709551615.** Puoi anche lasciare vuoto il [seed](#seed).
- **Non è un ID di modello di Google Gemini. Scrivilo senza "models/" davanti.** Scrivi solo il nome.
- **I dati contengono una credenziale del provider** significa che la tua chiave API si trova in una domanda, in un nome o in un prompt di sistema. Rimuovila.
- **Impossibile generare una domanda diversa** significa che da questo numero non è stato possibile ricavare un’altra domanda. Usa un altro [seed](#seed).

Se il messaggio riguarda la chiave API:

| Messaggio | Soluzione |
| --- | --- |
| **Sembra una chiave di OpenRouter, non di OpenAI.** | Scegli il provider a cui appartiene la chiave. |
| **La chiave è incompleta o contiene spazi. Copiala di nuovo.** | Manca una parte della chiave, oppure è stato copiato anche altro testo. |
| **OpenAI non ha accettato questa chiave. Copiala di nuovo o creane una nuova.** | Il provider ha rifiutato la chiave. Controlla nel tuo account se esiste ancora. |

Se l’elenco dei modelli non compare, puoi comunque avviare l’esecuzione. **Carica modelli** serve solo a scegliere un nome, e puoi scrivere direttamente quello esatto.

| Messaggio | Soluzione |
| --- | --- |
| **Nessun server ha risposto all’indirizzo http://127.0.0.1:8080. Avvia il server o cambia l’indirizzo in Impostazioni avanzate.** | Il [server](#server-address) su questo computer non è in funzione, oppure usa un’altra porta. |
| **Impossibile raggiungere OpenAI. Verifica la connessione a Internet e riprova.** | Verifica la connessione, ed eventualmente il firewall o il proxy. Modelshot usa il proxy indicato in `HTTPS_PROXY` o, in mancanza, quello inserito a mano in Windows o macOS. Non legge uno script di configurazione. Se la tua rete ne usa uno, imposta tu la variabile, per esempio su `http://proxy.example:8080`. |
| **OpenAI sta limitando le richieste. Attendi un momento e riprova.** | Attendi, oppure scrivi il nome. |
| **OpenAI non permette a questa chiave di elencare i modelli. Puoi comunque scrivere l’ID esatto.** | La chiave ha diritti limitati. Può comunque funzionare per un’esecuzione. |
| **Il server locale richiede una chiave, ma Modelshot non invia chiavi ai server locali.** | Disattiva la richiesta della chiave nelle impostazioni di quel server. |
| **L’elenco di Ollama è vuoto. Puoi comunque scrivere un ID esatto.** | Nel server non è installato nessun modello. Installane prima uno. |

Se non è possibile salvare la chiave, puoi usarla finché non chiudi l’app. Puoi quindi avviare l’esecuzione e risolvere il problema più tardi. Vedi [Salvataggio della chiave API](#remember-a-key).

| Messaggio | Soluzione |
| --- | --- |
| **La chiave è salvata. L’archivio delle password è bloccato.** | Scegli **Sblocca** e inserisci la password richiesta dal sistema, oppure scrivi la chiave per questa sessione. |
| **L’archivio delle password è rimasto bloccato, quindi la chiave non è stata salvata.** | Spunta di nuovo la casella e inserisci la password nella finestra del sistema. |
| **Nessun archivio delle password disponibile su questo computer, quindi la chiave non è stata salvata.** | In Linux, Modelshot richiede GNOME Keyring nella sessione del desktop. Se manca, inserisci la chiave dopo ogni avvio. |
| **L’archivio delle password non è protetto da una password, quindi conserverebbe la chiave come testo leggibile. La chiave non è stata salvata.** | Imposta una password per l’archivio nelle impostazioni del sistema, poi spunta di nuovo la casella. |
| **Impossibile leggere la chiave salvata.** | Inserisci di nuovo la chiave. |

Questi messaggi possono comparire dopo aver premuto il pulsante:

- **Impossibile inizializzare un client HTTPS verificato.** I certificati del sistema non si possono usare, quindi non è possibile una connessione sicura. Aggiorna il sistema.
- **I file su questo disco non possono essere bloccati, quindi due programmi potrebbero modificarne uno nello stesso momento.** Usa una [cartella dei dati](#data-folder) su un disco di questo computer, non su un disco di rete.
- **Un’esecuzione è già in corso.** Attendi che finisca, oppure arrestala.

Questi messaggi compaiono solo in un terminale:

- **remote access requires explicit --allow-remote** chiede la tua autorizzazione a inviare le domande e a pagare.
- **there is no key for OpenAI** e **OPENAI_API_KEY is set, but its text is too short to be a key** sono accompagnati dai modi per indicare una chiave. Vedi [Comandi per chiavi e modelli](#key-and-model-commands).
- **the key in OPENAI_API_KEY cannot be used**, seguito dal motivo, significa che la variabile contiene qualcos’altro. In quel caso non viene usata nessun’altra chiave. Correggi la variabile o rimuovila.
- **select --provider explicitly for this model** significa che il tuo valore predefinito è una simulazione. Indica anche il provider.
- **specify --model when switching providers** indica l’opzione da aggiungere. **this snapshot was taken at**, seguito da un indirizzo, chiede di indicare con `--endpoint` se deve rispondere di nuovo lo stesso server.
- **a simulation sends no requests**, insieme a un’opzione, significa che il tuo modello è una simulazione, che non accetta impostazioni. Scegli un modello reale, oppure ometti quell’opzione. Anche con **reasoning effort is unsupported by this provider** devi ometterla.
- **is the short name of a model you saved** richiede `--saved-model` al posto di `--model`. Se intendi un altro modello con esattamente questo ID, aggiungi anche `--provider`. Il messaggio indica allora il comando che lo salva.
- **this name is taken by**, seguito da un file che termina con `.pending`, significa che un’esecuzione precedente con questo nome è stata interrotta, oppure è ancora in corso. [Recuperala](#export-and-history-commands) ed elimina quel file, oppure scegli un altro nome.
- **cannot save a file in the folder**, con il motivo, compare spesso prima della prima richiesta, e in quel caso segue **Nothing was sent** (non è stato inviato nulla). Libera spazio, oppure scegli un’altra cartella. Dopo una richiesta, il messaggio indica che cosa è conservato e che cosa è andato perso.
- **The judge answered, but its verdict could not be kept.** Non è stato possibile scrivere il giudizio in nessun file, e la richiesta può essere costata denaro. **The last answer is lost** segnala lo stesso per l’ultima risposta di un’esecuzione, e il comando che segue salva le risposte precedenti. **no answer of this run is kept** significa che non resta nulla da salvare.
- **the output could not be written**, con un motivo come un disco pieno, significa che il testo per lo schermo o per il tuo file è stato troncato. Se il messaggio indica uno snapshot, quello è salvato. Altrimenti non è stato creato nessuno snapshot.
- **the snapshot could not be saved in the file you named, so it is in your history** significa che nessuna risposta è andata persa. Il messaggio indica il file.
- **the run ended early, because the file for its answers took no more** significa spesso che il disco è pieno. Le risposte già arrivate sono salvate. Libera spazio e crea un nuovo snapshot. Se il messaggio dice che uno snapshot contiene al massimo 64 MiB, usa meno domande o meno prove, perché le risposte sono troppo lunghe per un solo file.
- **the snapshot is saved in**, un file, e **but the file with the answers of its run could not be moved away** significano che non manca nulla. Elimina il file che termina con `.pending`.
- **the schedule ended after 1 of 3 runs**, con un motivo, compare quando `watch` termina in anticipo. Il messaggio indica allora il comando che continua con le esecuzioni rimaste. Aggiungi le altre opzioni che avevi usato. Se l’importo di `--stop-at` è esaurito, quel comando non c’è.

### Richieste non riuscite

Errori restituiti da un provider o da un server locale. Una richiesta non riuscita lascia la risposta senza valutazione, e la risposta non viene mai valutata come sbagliata.

Se non è arrivata completa nemmeno una risposta, il messaggio comincia con **Non è stato possibile valutare nessuna risposta.** e indica il motivo del primo errore:

| Motivo | Soluzione |
| --- | --- |
| **Il provider non ha accettato la chiave API (HTTP 401).** | La chiave è sbagliata o revocata, oppure non può usare questo modello. HTTP 403 e HTTP 400 API_KEY_INVALID hanno lo stesso significato. Inserisci un’altra [chiave API](#api-key). |
| **Il server locale richiede una password o una chiave (HTTP 401).** | Disattiva questa protezione nel server. Modelshot non invia nessuna chiave a un server su questo computer. |
| **Il provider ha respinto la richiesta per il suo limite di frequenza.** | È l’errore HTTP 429. Hai inviato troppe richieste in poco tempo, oppure la quota o il credito del tuo account è esaurito. Attendi, oppure controlla il tuo account. |
| **Modello o indirizzo non trovato (HTTP 404).** | Verifica l’[ID modello](#model-identifier) lettera per lettera. |
| **Il provider ha restituito un errore (HTTP 500).** | I numeri da 500 in su indicano un problema del provider. Riprova più tardi. Se si tratta di un server su questo computer, controlla i messaggi del server stesso. 400 significa che il modello non esiste con questo nome, oppure che non accetta un’opzione, per esempio la [temperatura](#temperature) o lo [sforzo di ragionamento](#reasoning-effort). Correggi l’[ID](#model-identifier), oppure lascia vuota l’opzione. |
| **La domanda e la risposta superano il contesto del modello.** | Il contesto è ciò che un modello può considerare in una volta. Scegli un modello con un contesto più lungo. Modelshot chiede da sé a Ollama un contesto sufficiente. Avvia qualsiasi altro server su questo computer con un contesto più lungo. Con difficoltà **Mista**, una domanda e la sua risposta richiedono fino a 8.000 token in **Rapido** e 35.000 in **Standard** e **Approfondito**. Al livello 3 tutte le dimensioni ne richiedono 35.000. Un limite di token di output superiore a 512 si aggiunge a questi valori. |
| **Impossibile raggiungere il provider.** | Verifica la connessione a Internet. |
| **Il server locale non ha risposto.** | Avvia il server su questo computer, e confronta la sua porta con l’[indirizzo del server](#server-address). |
| **Il modello non ha risposto in tempo.** | Aumenta il [timeout](#timeout), oppure verifica che il server non sia sovraccarico. |
| **Le risposte sono state troncate al limite di token di output.** | Aumenta [Max token di output](#output-token-cap). Un modello che ragiona prima di rispondere ha bisogno di più spazio. |
| **Le risposte sono state troncate perché il contesto del modello era pieno.** | La domanda ha lasciato troppo poco spazio per la risposta. Scegli un modello con un contesto più lungo, o avvia il server locale con un contesto più lungo. Aumentare «Max token di output» non serve. |
| **Il provider ha segnalato un rifiuto invece di una risposta.** | Il modello o un filtro ha rifiutato. Un altro modello può rispondere. |
| **I dati ricevuti non sono leggibili come risposta oppure superano i 32 KiB.** | Verifica di aver scelto il provider giusto per questo server. Se la risposta era troppo lunga, abbassa il valore di [Max token di output](#output-token-cap). |
| **Il provider non ha confermato che la sua risposta fosse completa.** | Leggi le risposte in **Risposte**. Il server le conclude in un modo insolito. |
| **La risposta ripeteva una credenziale, quindi è stata scartata.** | La risposta conteneva la tua chiave. Crea una nuova chiave e revoca quella vecchia. |

Se non sono riuscite solo alcune richieste, apri lo snapshot, scegli **Risposte** e poi **Non valutate**. Accanto a ogni risposta è indicato uno stato, per esempio **Timeout** o **Limite del provider**. [Stati delle risposte](#response-statuses) li spiega uno per uno. **Non valutate** elenca anche le risposte complete in attesa di una [valutazione](#review-an-answer).

Il numero HTTP è un codice nella risposta del server. Si trova in **Metadati della risposta** sotto una risposta, dopo la parola `finish`, come in `HTTP 429`.

L’esecuzione si arresta in anticipo quando altre richieste farebbero solo aumentare i costi. Le domande rimanenti sono allora indicate come **Non inviata**. Se erano arrivate alcune risposte, un messaggio comincia con **L’esecuzione si è arrestata dopo errori precedenti** e indica il numero di richieste non inviate e il motivo. Con un [limite in USD](#stop-after-reported-usd), un’esecuzione termina anche quando il costo della sua ultima richiesta non è noto. Il messaggio comincia allora con **L’ultima richiesta non è riuscita e il suo costo non è noto** o **Il provider non ha comunicato l’intero costo dell’ultima richiesta**. L’esecuzione si arresta:

- dopo HTTP 401, 403 o 400 API_KEY_INVALID
- dopo una risposta che ripete la tua chiave
- dopo lo stesso errore per tre volte di seguito, se è **Timeout**, **Limite del provider**, **Errore di rete** o **Errore del provider** (una domanda troppo lunga non conta quando un’altra ha già la sua risposta)
- se il provider chiede un’attesa più lunga di 30 secondi o del timeout impostato

Ciò che è arrivato prima dell’errore resta nello snapshot. Risolvi il problema e crea un nuovo snapshot, oppure [ripeti il test](#recheck) con lo stesso snapshot di riferimento. [Nuovi tentativi](#retries) ripete automaticamente una richiesta dopo un errore di breve durata, ma ogni tentativo può essere addebitato.

> Una richiesta andata in timeout o arrestata può comunque essere addebitata. Controlla la pagina dei consumi del provider prima di ripetere un’esecuzione.

Se un’esecuzione è terminata senza uno snapshot:

- **L’esecuzione non è stata salvata come snapshot. Risolvi il problema e scegli “Recupera offline” in Snapshot per salvare le risposte conservate.** La prima parte del messaggio indica il problema, per esempio un disco pieno, e segnala se l’ultima risposta è andata persa.
- **Un’esecuzione è stata interrotta** nella pagina Snapshot significa che l’app si è chiusa durante un’esecuzione. **Recupera offline** salva le risposte arrivate e non invia nulla. Vedi [File interrotti, danneggiati e duplicati](#interrupted-damaged-and-duplicate-files).

Se una pianificazione termina in anticipo, il messaggio comincia con **La pianificazione si è arrestata.** Le esecuzioni precedenti sono salvate.

| Motivo | Significato |
| --- | --- |
| **Non è stato possibile valutare nessuna risposta.** | Nell’ultima esecuzione nessuna risposta è arrivata completa. Subito dopo è indicato il motivo, spiegato nella tabella precedente. Risolvi il problema, poi avvia di nuovo la [pianificazione](#schedule). |
| **L’esecuzione si è arrestata dopo errori precedenti** o **La creazione dello snapshot non è riuscita o si è arrestata in anticipo.** | Nell’ultima esecuzione sono arrivate alcune risposte, ma l’esecuzione si è arrestata prima della fine. Apri il suo snapshot, risolvi il problema, poi avvia di nuovo la pianificazione. |
| **I costi comunicati dal provider hanno raggiunto la soglia di spesa della sessione.** | È stato raggiunto l’importo in [Arresta dopo costo comunicato (USD)](#stop-after-reported-usd). |
| **Il provider non ha comunicato l’intero costo dell’ultima esecuzione, quindi la soglia di spesa non può funzionare.** | Mancava un costo, oppure un altro account ne paga una parte. Controlla il costo nel tuo account prima di ricominciare. |

Se compare **Il marketplace non è disponibile**, non è stato possibile leggere l’elenco dei benchmark. L’elenco proviene da `api.modelshot.dev` e richiede una connessione a Internet. La pagina indica il motivo, per esempio **Verifica la connessione a Internet e riprova.** o **Il marketplace ha ricevuto troppe richieste. Riprova tra qualche minuto.** Scegli **Riprova** quando la causa è risolta. I benchmark già scaricati funzionano senza connessione. Vedi [Pagina Marketplace](#marketplace-page).

### Il file non si apre

Messaggi mostrati quando un file non si può verificare o leggere. Il file non viene modificato.

Nessuno strumento ripara uno snapshot danneggiato, quindi conserva un [backup](#back-up-or-move-your-data).

Il messaggio comincia con **Impossibile aprire** e il nome del file. In un terminale comincia con **cannot read** e indica il motivo con parole più brevi, per esempio **The file was changed or damaged after it was saved.** Per uno snapshot, l’app aggiunge uno di questi messaggi:

| Messaggio | Significato e soluzione |
| --- | --- |
| **Questo file non esiste.** | È stato spostato, rinominato o eliminato. Se l’elenco lo mostra ancora, scegli **Ricostruisci indice** in **Strumenti**. |
| **Lo SHA-256 dello snapshot non corrisponde.** | Il contenuto è cambiato dopo il salvataggio, per una modifica o per una copia danneggiata. Copia di nuovo il file dall’origine. |
| **Il file non è uno snapshot oppure è danneggiato.** | È un altro tipo di file, oppure ne manca una parte. |
| **JSON dello snapshot non valido** | Alcune parti del file mancano o sono sconosciute, quindi è stato modificato o danneggiato. Copialo di nuovo dall’origine. |
| **Questo file è di una versione più recente di Modelshot. Aggiorna Modelshot.** | Installa la versione più recente. Il file non è danneggiato. |
| **Dati raccolti, casi di esecuzione, configurazione o punteggi incoerenti.** | Le parti del file non sono coerenti tra loro. Non fidarti dei suoi punteggi. |
| **Le domande salvate sono diverse da quelle prodotte dal generatore.** | Le domande non sono quelle che produce questo seed. Non fidarti dei suoi punteggi. |
| **Lo snapshot supera il limite di 64 MiB.** | Il file è troppo grande per essere aperto. |
| **Errore di lettura o scrittura dello snapshot** | Il disco o il sistema ha impedito la lettura. Il resto della riga indica il motivo, per esempio un permesso mancante. |
| **I dati contengono una credenziale del provider** | Il file contiene una chiave API che usi su questo computer. Altri possono averla vista, quindi revocala presso il provider. |

Un file della cartella `snapshots` che non supera la verifica è indicato come **Snapshot non valido** nella pagina Snapshot. Vedi [File interrotti, danneggiati e duplicati](#interrupted-damaged-and-duplicate-files).

Se trascini un file sulla finestra, può comparire uno di questi messaggi:

- **Attendi la fine di questa esecuzione, poi trascina di nuovo il file.** È in corso un’esecuzione.
- **Salva o annulla la valutazione della risposta, poi trascina di nuovo il file.** È aperto il modulo **Valuta la risposta**.

Per un file di un’esecuzione interrotta:

- **Questa esecuzione è ancora in corso. Attendi che finisca oppure arrestala.** È in corso in un’altra finestra o in un terminale.
- **Impossibile leggere le risposte in questo file.** È danneggiato, oppure lo ha creato una versione più recente di Modelshot. Aggiorna Modelshot, oppure sposta il file altrove.
- **Questo è uno snapshot completato, quindi non c’è nulla da recuperare.** Aprilo come qualsiasi altro. In un terminale, leggilo con `modelshot inspect` e il suo nome.
- **Questa esecuzione non è più in attesa.** È terminata, oppure è già stata recuperata in un’altra finestra.

Un altro tipo di file è il foglio risposte. È il file da compilare per un’[importazione manuale](#manual-import). Accanto si trova un secondo file con lo stesso nome e l’estensione `.private.json`, chiamato file abbinato.

| Messaggio | Soluzione |
| --- | --- |
| **Serve il file**, poi un nome che termina con `.private.json` | Manca il file abbinato. Mettilo nella stessa cartella del foglio, con il nome completo del foglio all’inizio, per esempio `sheet.json.private.json`. |
| **il file privato nella stessa cartella non sono abbinati** | I due file provengono da fogli diversi. Usa la coppia salvata insieme. |
| **il numero di voci è 11 invece di 12** | Una voce è stata rimossa o aggiunta. Ripristina le voci originali. |
| **la voce 2 (replay-002) del foglio risposte ha una domanda, un prompt o una prova che non corrispondono, oppure una risposta di oltre 32 KiB** | Ripristina la domanda di questa voce e la sua posizione, oppure accorcia la risposta. |
| **campo sconosciuto** o un altro testo con una riga e una colonna | In quel punto c’è un errore di battitura, spesso una virgoletta o una virgola mancante. |

Se non riesci a riparare il foglio, preparane un altro. Lo stesso [seed](#seed) e le stesse impostazioni danno le stesse domande, quindi puoi copiare le risposte nel nuovo foglio.

Quando salvi un file, **esiste già. Scegli un nuovo nome per conservare l’originale** o **Il report esiste già. Scegli un altro nome per il file.** significa che il nome è già usato. Modelshot non sostituisce mai un file esistente con un risultato. **Impossibile salvare il report** è seguito dal motivo. In Windows, **Windows non può dare a un file il nome** significa che il nome contiene un carattere come `:` o `?`, oppure è riservato, come `CON`. Scegline un altro.

### Snapshot non confrontabili

Gli snapshot si possono confrontare solo se contengono le stesse domande con le stesse regole di valutazione. Altrimenti Modelshot elenca le differenze.

La pagina mostra allora **Questi snapshot non si possono abbinare, perché non contengono le stesse domande poste allo stesso modo.** La tabella sotto indica per ogni riga **Uguale** o **Diverso**:

| Riga | Che cosa deve coincidere |
| --- | --- |
| **Risposte** | Entrambe **Simulate** o entrambe **Reali** |
| **Benchmark** | Lo stesso benchmark con la stessa versione, dimensione, livello e domande aggiuntive |
| **Seed domande ripetute** | Lo stesso numero. Determina quali domande vengono poste. |
| **Numero di prove** | Lo stesso numero di prove per ogni domanda |
| **Regole di valutazione** | La stessa versione delle regole che assegnano i punti e gli stessi [metodi di valutazione](#grading-method) |

Soluzione:

- Se è diversa la riga **Risposte**, scegli due snapshot dello stesso tipo. Una simulazione non misura un modello reale.
- Se è diversa un’altra riga, apri lo snapshot più vecchio e scegli [Ripeti il test](#recheck). Vengono poste di nuovo le stesse domande, e lo snapshot che ottieni si può confrontare.

Il modello e le sue impostazioni possono essere diversi. Un confronto elenca queste differenze nella scheda **Analisi**, in **Impostazioni diverse**. Vedi [Limiti di un confronto](#limits-of-a-comparison).

Se non c’è nessuna tabella, uno dei file proviene dalla prima versione di Modelshot. Un file di questo tipo non ha **Ripeti il test**. Crea un nuovo snapshot e usalo come riferimento. Se entrambi i file provengono dalla prima versione, la pagina mostra **Apri “Esporta report” per confrontare offline i due esempi in formato precedente.** Il report confronta i due file. Vedi [Esporta report](#export-a-report). In un terminale li confronta anche `modelshot compare`.

In un modulo, prima di un’esecuzione, possono comparire questi messaggi:

- **Una simulazione non può essere confrontata con un’esecuzione reale.** Puoi comunque creare questo snapshot e leggerlo, ma non confrontarlo con il [riferimento](#baseline) impostato.
- **Lo snapshot di riferimento ha risposte reali. Una simulazione non può ripeterlo.** Scegli un modello reale per questa pianificazione.
- **Lo snapshot di riferimento è una simulazione. Crea prima uno snapshot con il provider OpenAI, poi pianificalo.** Il messaggio indica il provider che hai scelto. **Crea questo snapshot** apre il modulo con il tuo modello.

Questi messaggi compaiono solo in un terminale:

- **incompatible runs: simulation and real results cannot be combined** significa che uno dei due è una simulazione.
- **incompatible runs: use recheck to preserve replay seed, suite, repetitions and grader** ha la stessa causa e lo stesso rimedio della tabella precedente.
- **cannot compare different snapshot schemas** significa che uno dei due proviene dalla prima versione.
- **no comparable replay answers. Regression check is inconclusive.** Le domande coincidono, ma nessuna coppia ha due valutazioni.
- **both snapshots hold the same answers, and only the grades can differ. Regression check is inconclusive.** Uno è una copia dell’altro, rivalutata offline, da una persona o da un giudice. Confronta con uno snapshot di un’altra esecuzione.
- **observed a lower replay task score.** È il risultato richiesto con `--fail-on-regression`, non un difetto.

### Benchmark non accettato

Errori di verifica mostrati quando salvi, importi o scarichi un benchmark.

Mentre scrivi un benchmark, l’[editor di benchmark](#benchmark-editor) indica il problema accanto al campo o alla domanda:

| Messaggio | Soluzione |
| --- | --- |
| **Dai un nome al benchmark.** | Compila il nome. Richiede almeno una lettera dalla A alla Z o una cifra. |
| **Seleziona almeno una domanda.** o **Aggiungi una domanda.** | Spunta una domanda nell’elenco, oppure scrivine una. |
| **Un benchmark contiene al massimo 50 domande. Rimuovine alcune.** | Dividi le domande tra due benchmark. |
| **Chiede la stessa cosa della domanda 3.** | Cambia o rimuovi una delle due. |
| **Aggiungi la risposta corretta.** | Il [metodo di valutazione](#grading-method) richiede qualcosa con cui confrontare la risposta. |
| **Non è possibile controllarla come risposta breve.** e che cosa fare | Il metodo scelto legge una sola riga e non confronta la maggior parte dei segni, quindi non è adatto a una risposta formata solo da segni. Accorcia la risposta, oppure scegli un altro metodo. |
| **La virgola può indicare le migliaia o i decimali. Scrivi il numero senza virgola, oppure con un punto per i decimali.** | `1,234` vale più di mille in alcuni paesi ed è un numero decimale in altri. |
| **Accorcia la domanda a 96 KiB.** | Il testo è troppo lungo. I limiti sono 8 KiB per la risposta, 4 KiB per la spiegazione e 1 KiB per ogni criterio. |
| **Scrivi da 3 a 128 varianti di questa domanda.** | Vedi [Varianti delle domande](#question-versions). |
| **Aggiungi un criterio.** | Una domanda valutata da una persona o da un’IA richiede da 1 a 12 criteri. |
| **Scrivi la risposta in JSON, per esempio {"city": "Paris"}.** | Usa da 1 a 12 campi con un nome tra parentesi graffe. |
| **La tua libreria contiene già questa versione. Scrivine un’altra.** | Aumenta il numero. Vedi [Versione e riconoscimenti](#version-and-credits). |
| **Compila i quattro campi dei riconoscimenti, ciascuno su una sola riga.** | Autore, fonte, selezione e licenza. |

Un KiB corrisponde a 1.024 lettere semplici. Le lettere accentate e gli altri alfabeti occupano più spazio.

Per le domande provenienti da un foglio di calcolo:

- **Salva il foglio di calcolo come CSV e scegli quel file, oppure copia le due colonne e incollale in un nuovo benchmark.** Modelshot non legge direttamente i file dei programmi per fogli di calcolo. CSV è un formato di testo semplice che questi programmi possono salvare.
- **Ogni riga deve avere una domanda e la sua risposta. Copia le due colonne insieme.** Nessuna delle righe incollate le ha entrambe.
- **Questo file è più grande di 1 MiB. Un benchmark contiene al massimo 50 domande, quindi lascia solo le loro righe.**

Vedi [Importa da foglio di calcolo](#import-from-a-spreadsheet).

Per un file di benchmark, il messaggio indica il file, poi **benchmark non valido:** e il motivo. Queste parole significano solo che il benchmark non rispetta una regola. Chiedi all’autore un file corretto, oppure correggilo tu:

| Messaggio | Significato |
| --- | --- |
| **indica un nome, una versione e da 1 a 50 domande** | Il nome o la versione manca, supera i 64 segni o contiene segni diversi da lettere, cifre, `-`, `_` e `.`, oppure il numero di domande è sbagliato. Una domanda con le sue varianti conta una volta sola. |
| **servono lo schema 1 e un ID univoco per ogni domanda** | Due domande hanno lo stesso ID. |
| **questo benchmark richiede una versione più recente di Modelshot.** | Il file ha un formato più recente, che questa versione non conosce. Installa la versione più recente. |
| **indica autore, licenza, fonte e selezione, ciascuno su una sola riga** | Un campo dei riconoscimenti è vuoto o contiene un a capo. |
| **prompt duplicato, oppure campo vuoto o troppo grande** | Due domande sono uguali, un campo è vuoto, oppure un testo è troppo lungo. |
| **la difficoltà deve essere 1, 2 o 3** e messaggi simili sulla categoria, l’abilità o le varianti | Un’etichetta manca o non è ammessa. Usa da 1 a 64 lettere, cifre, trattini, trattini bassi o punti. Tutte le domande devono avere una sola variante, oppure tutte da 3 a 128. |
| **BBEH richiede un manifesto con versione** | Il file contiene una domanda con la regola [Risposta breve (BBEH v1)](#grading), ma nessun riconoscimento. |
| **una risposta breve ha una sola riga**, **una risposta breve ha fino a 500 caratteri**, **una virgola davanti a tre cifre può indicare le migliaia o i decimali** o **nessuna risposta di un modello potrebbe coincidere con questa risposta breve** | La risposta attesa di una domanda non è adatta alla [valutazione come risposta breve](#grading-method). |
| **le domande a testo libero richiedono da 1 a 12 criteri espliciti** | Una domanda per un giudice non ha criteri o ne ha troppi. |
| **json_fields richiede un oggetto che contenga da 1 a 12 campi, ciascuno con un nome** | La risposta attesa non è un elenco di valori con un nome. |
| **le varianti json_fields di una stessa domanda devono usare gli stessi nomi di campo** | Le varianti di una domanda hanno nomi di campo diversi nelle risposte attese. |
| **i contenuti eseguibili nei file di benchmark non sono supportati** | Un benchmark può contenere solo testo, mai un programma. |
| **lo SHA-256 del file di benchmark della community non corrisponde** | Il file è stato modificato dopo il salvataggio. Procurati di nuovo l’originale. |
| **Supera il limite di 4 MiB** | Il file è troppo grande. Dividilo in due benchmark. |

Un testo come **campo sconosciuto**, **campo mancante** o **JSON non valido o tipo di campo imprevisto** è accompagnato da una riga e una colonna. Indica un errore di battitura nel file. **Valore sconosciuto** può anche voler dire che il file è di una versione più recente di Modelshot, con una regola di valutazione che la tua non conosce. Viene rifiutato anche un file che contiene la tua chiave API.

Nella tua libreria e nel marketplace:

- **Questo file non è leggibile** indica un benchmark della [tua libreria](#your-library) danneggiato o modificato. Importalo o scaricalo di nuovo.
- **Questo benchmark non si può usare: è diverso da quello dell’elenco. Aggiorna l’elenco e riprova.** Il file è stato modificato dopo la lettura dell’elenco. Scegli **Aggiorna** nella [pagina Marketplace](#marketplace-page).
- **3 benchmark richiedono una versione più recente di Modelshot.** Sono esclusi dall’elenco. Gli altri funzionano normalmente.

Un benchmark accettato ha la forma corretta. Questo non significa che le risposte attese siano giuste, quindi [prova una risposta](#test-an-answer) e controlla un’[anteprima](#preview-a-benchmark) prima di usarlo.
