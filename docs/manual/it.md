# Guida di Modelshot

Tutte le schermate, le opzioni e le impostazioni di Modelshot, e che cosa fa ognuna con i tuoi dati e il tuo denaro. Ogni opzione dell’applicazione apre qui la sua sezione. Tieni premuto Ctrl e fai clic sull’opzione, oppure scegli il “?” che si trova accanto a quasi tutte.

## Inizia da qui

### Che cosa fa Modelshot

Modelshot fa a un modello AI una serie di domande e salva ogni risposta su questo computer. Rifai le domande più avanti: vedrai quali risposte sono cambiate e perché ognuna ha perso o guadagnato punti.

Un modello è il programma che sta dietro una chat AI o un servizio simile. Gli invii un testo e lui risponde con un testo. L’azienda che lo offre può cambiarlo in qualsiasi momento, e uno stesso modello può anche rispondere in modo diverso due volte alla stessa domanda. L’impressione ricavata da una chat non permette di distinguere i due casi. Le stesse domande, poste due volte e registrate, ti danno qualcosa da verificare.

Il lavoro si divide in tre passi:

1. **Crea uno snapshot**: scegli un modello e un benchmark, cioè un elenco di domande di cui si conoscono le risposte. Modelshot pone le domande, valuta le risposte e salva tutto in un solo file. Vedi [Nuovo snapshot](#new-snapshot).
2. **Ricontrolla più avanti**: Modelshot pone di nuovo le stesse domande e, con la maggior parte dei benchmark, anche domande nuove dello stesso tipo. Vedi [Ricontrolla](#recheck).
3. **Leggi che cosa è cambiato**: ogni risposta cambiata sta accanto a quella precedente, con il motivo del suo punteggio. Vedi [Pagina dei risultati](#results-page).

I punteggi sono due e restano separati. **Ripetute** riguarda le domande che vengono ripetute parola per parola, quindi ogni risposta si può confrontare con quella precedente. **Nuove** riguarda le domande nuove dello stesso tipo. Un benchmark che ripete tutte le sue domande ha solo il primo punteggio.

Che cosa i risultati non possono dirti:

- Un punteggio più basso non prova che sia cambiato il modello stesso. Un punteggio può spostarsi per il caso, per le impostazioni, per le risposte mancanti e per cambiamenti dal lato del provider. Vedi [Quanto è certo un confronto](#how-sure-a-comparison-is).
- Un punteggio riguarda le domande di quel benchmark. Non dà un voto al modello in generale.

Puoi usare i benchmark inclusi nell’applicazione, [scrivere le tue domande](#new-benchmark) o scaricare un benchmark che qualcun altro ha condiviso nel [Marketplace](#marketplace-page).

I tuoi file restano su questo computer. Modelshot invia domande solo a un provider cloud che hai autorizzato per quell’esecuzione, oppure a un server su questo computer, che potrebbe inoltrarle. Non serve un account. A parte questo, lascia il computer solo ciò che scegli di [pubblicare](#publish-a-benchmark) nel marketplace. Vedi [Dove vanno i prompt](#where-prompts-go) e [Informazioni private](#private-information).

Questa guida descrive l’applicazione desktop. Tutto ciò che fa l’applicazione si può fare anche con un comando scritto. Una riga che comincia con “Nel terminale” indica il comando. Vedi [Nozioni di base sulla riga di comando](#command-line-basics).

### I tuoi primi cinque minuti

Un primo giro dell’applicazione con risposte simulate. Non servono account, chiavi o rete, e non costa nulla.

Finché non è salvato nulla, la pagina **Snapshot** è una pagina di benvenuto con la frase **Scopri quando un modello cambia**. Offre quattro modi per cominciare:

| Scelta | Che cosa succede |
| --- | --- |
| **Fai il tour** | Mostra le schermate principali su un esempio, in circa un minuto. Dopo che lo hai completato, il pulsante diventa **Rifai il tour**. Vedi [Il tour](#the-tour). |
| **Nuovo snapshot** | Apre il modulo per uno snapshot. Non parte ancora nulla. |
| **Apri un file di snapshot…** | Apre un file che hai già. Vedi [Apri un file di snapshot](#open-a-snapshot-file). |
| **Scrivi le tue domande** | Apre una pagina per iniziare un benchmark. Vedi [Nuovo benchmark](#new-benchmark). |

La pagina di benvenuto scompare quando è salvato il primo snapshot. Questi passi ti mostrano tutto il lavoro:

1. Scegli **Nuovo snapshot**. In una nuova installazione **Simulazione**, **Tutte corrette** e **Rapido** sono già selezionati.
2. Scegli **Crea snapshot**. Il risultato si apre con **Tutte e 12 le risposte hanno ottenuto il punteggio pieno**.
3. Scegli **Ricontrolla**, apri **Cambia modello**, scegli **Alcune errate** e poi **Crea snapshot**. Modelshot ripete le domande, salva un secondo snapshot e apre i due come confronto.
4. Leggi la prima riga: **2 domande ripetute su 6 hanno un punteggio più basso**. Sotto, **Ripetute** è al 66,7% e prima era al 100,0% sulle stesse domande. **Nuove** mostra gli stessi due punteggi su domande diverse. Il testo **6/6 valutate in ogni esecuzione** significa che non manca nessuna risposta.
5. Guarda **Quanto è certo?** Dice **Non conclusivo**. Due risposte perse sono troppo poche per escludere il caso.
6. Scegli **Leggi 2 risposte cambiate**. L’elenco è a sinistra. Accanto trovi la domanda, la risposta attesa, le risposte **Prima** e **Dopo**, e **Perché questo punteggio**. Premi Freccia giù per passare alla risposta successiva.
7. Scegli **Analisi** per vedere i numeri di ogni gruppo di domande.

I numeri di questi passi sono simulati. Non dicono nulla su un modello reale.

**Esegui esempio offline**, in **Strumenti** in fondo alla barra laterale, apre un confronto come questo senza creare snapshot tuoi. Ogni volta salva due piccoli file nella cartella `examples` della tua [cartella dei dati](#data-folder). Non compaiono nell’elenco di **Snapshot**.

Per interrogare un modello reale, comincia da [Provider](#provider). Prima che venga inviato qualsiasi cosa, una pagina di verifica mostra il numero massimo di richieste. Per un provider cloud devi anche autorizzare lì l’esecuzione, perché può costare denaro. Vedi [Verifica prima dell’invio](#review-before-sending).

Nel terminale, comincia con `modelshot demo`. Crea l’esempio e stampa il confronto.

### Il tour

Il tour mostra le parti principali di Modelshot in otto brevi passi, su un esempio simulato. Dura circa un minuto, non invia nulla e non costa nulla.

Puoi avviarlo in uno di questi modi:

- Con **Fai il tour** nella pagina di benvenuto, in **Strumenti** o nelle [Impostazioni](#settings-page).
- Con la voce dello stesso nome nell’elenco dei [primi passi](#first-steps).
- Con la voce dello stesso nome nella [ricerca](#find-anything).

Ogni passo mette in evidenza una parte della finestra e oscura il resto. Accanto, un riquadro spiega quello che vedi. Il riquadro ha questi controlli:

| Controllo | Tasto | Che cosa fa |
| --- | --- | --- |
| **Avanti** | Freccia destra o Invio | Va al passo successivo. |
| **Indietro** | Freccia sinistra | Torna indietro di un passo. Il primo passo non ha questo pulsante. |
| **Fine** | Freccia destra o Invio | Conclude il tour all’ultimo passo. |
| La X, **Termina il tour** | Esc | Termina il tour in anticipo. |

Un numero come **1 di 8** indica a che punto sei. Durante il tour i clic fuori dal riquadro non fanno nulla, quindi non puoi avviare o cambiare qualcosa per errore. Il punto interrogativo sul riquadro, o F1, apre questa guida.

I passi da 1 a 4 spiegano un confronto: il risultato in una frase, i due punteggi, il ruolo del caso e il simbolo di ogni risposta. Il passo 5 legge una risposta. Il passo 6 mostra **Ricontrolla**. I passi 7 e 8 mostrano il modulo per un nuovo snapshot e che cosa dice prima che venga inviato qualcosa.

Dopo **Fine** il modulo per un nuovo snapshot resta aperto, con quello che avevi inserito prima. L’esempio si chiude, e tornano lo snapshot e lo [snapshot di riferimento](#baseline) che avevi. Se termini il tour in anticipo, torni alla pagina in cui eri. Se non avevi nulla di aperto e nulla di salvato, l’esempio resta aperto così puoi guardarti intorno.

Il tour non crea nessuno snapshot tuo e non dà nessuna autorizzazione a interrogare un modello. Ogni volta che parte salva due piccoli file nella cartella `examples` della tua [cartella dei dati](#data-folder).

Se termini il tour in anticipo e avevi aperto un modulo per un nuovo controllo, torni allo snapshot e non al modulo. Il tour non può partire mentre è in corso un’esecuzione avviata da te. Se trascini un file sulla finestra, il tour termina e il file si apre.

Nel terminale il tour non c’è. `modelshot demo` crea lo stesso esempio simulato e dice quale comando eseguire dopo.

### Primi passi

Un breve elenco per chi comincia, in alto nella pagina Snapshot. Indica quattro cose che vale la pena provare una volta, e spunta ciascuna quando l’hai fatta.

| Passo | Che cosa fa | È completato quando |
| --- | --- | --- |
| **Fai il tour** | Avvia [il tour](#the-tour). | Sei arrivato all’ultimo passo e hai scelto **Fine**. |
| **Crea uno snapshot** | Non devi fare altro. L’elenco compare solo dopo il primo snapshot. | È salvato uno snapshot. |
| **Ricontrollalo** | Apre il modulo che ripete lo snapshot più recente. Non viene inviata nessuna domanda finché non avvii lì l’esecuzione. | Uno snapshot salvato è un [nuovo controllo](#recheck), anche creato da una pianificazione o da un terminale. |
| **Scrivi le tue domande** | Apre la pagina per un [nuovo benchmark](#new-benchmark). | Hai salvato un benchmark scritto o modificato da te nell’applicazione. |

Un testo come **2 di 4 completati** conta i passi spuntati. Un passo completato resta nell’elenco, ma non puoi più sceglierlo. Un benchmark che hai solo importato o scaricato non conta come domande tue.

L’elenco c’è finché hai da uno a cinque snapshot salvati. Scompare da solo quando tutti e quattro i passi sono completati, oppure con il sesto snapshot.

Per toglierlo prima, scegli **Nascondi**. Per rivederlo, apri le [Impostazioni](#settings-page) e attiva **Primi passi** in **Per iniziare**. Anche [Ripristina predefinite](#restore-defaults) lo fa ricomparire. Nascondere l’elenco non cambia nient’altro.

Nel terminale, gli stessi passi sono `modelshot snapshot`, `modelshot recheck latest` e `modelshot benchmark new --out quiz.json`.

### La finestra

La barra laterale a sinistra serve per passare da una pagina all’altra. Il grande riquadro accanto mostra una pagina, con il titolo e i pulsanti in alto.

La barra laterale contiene, dall’alto verso il basso:

| Voce | Che cosa apre |
| --- | --- |
| **Nuovo snapshot** | Il modulo per un [nuovo snapshot](#new-snapshot). |
| **Cerca…** | Un’unica ricerca per pagine, opzioni, snapshot e risposte. Vedi [Trova qualsiasi cosa](#find-anything). |
| **Snapshot** | I tuoi risultati salvati. Vedi [Pagina Snapshot](#snapshots-page). |
| **Benchmark** | Gli elenchi di domande. Vedi [Pagina Benchmark](#benchmarks-page). |
| **Pianificazione** | Controlli ripetuti a intervalli stabiliti. **Attiva** accanto alla voce significa che è impostata una [pianificazione](#active-schedule). Un conteggio come **3/12** indica le risposte di un’esecuzione in corso. |
| **Marketplace** | I benchmark condivisi da altre persone. Vedi [Pagina Marketplace](#marketplace-page). |
| **Recenti** | I tuoi snapshot più recenti, al massimo sette, meno in una finestra bassa. |
| **Guida** | Questa guida. Scegli di nuovo la voce per chiuderla. Vedi [Aiuto accanto a ogni opzione](#help-beside-every-option). |
| **Impostazioni** | Dimensione del testo, colori e altro. Vedi [Pagina Impostazioni](#settings-page). |
| **Strumenti** | Un piccolo menu per i file, il tour e altre azioni. Vedi [Menu Strumenti](#tools-menu). |

In **Recenti**, scegli uno snapshot per aprirlo. Quello aperto sta per primo quando è meno recente o il suo file è in un’altra cartella. Un segnalibro contrassegna lo [snapshot di riferimento](#baseline). La nota a destra è l’età, come **ora**, **5m** per i minuti, **3h** per le ore, **2g** per i giorni o **1a** per gli anni. Tieni il puntatore su una riga per vedere il benchmark, il provider e l’ora esatta in UTC, l’ora mondiale.

In una finestra stretta la barra laterale diventa una striscia di icone. Succede quando per la finestra restano meno di 940 punti, senza contare questa guida accanto alla pagina. Un punto è un’unità che cresce con la dimensione del testo, quindi un testo più grande richiede una finestra più larga. Tieni il puntatore su un’icona per leggerne il nome e i tasti. Un puntino indica una pianificazione attiva, e tra gli snapshot recenti compare solo quello aperto. Puoi anche scegliere la striscia per qualsiasi finestra. Vedi [Barra laterale](#sidebar).

Per ingrandire o ridurre tutto, tieni premuto Ctrl e premi `+` o `-`. Vedi [Dimensione testo](#text-size). Su un Mac, premi Comando ogni volta che questa guida dice Ctrl. Per altri tasti, vedi [Scorciatoie da tastiera](#keyboard-shortcuts).

I messaggi hanno posti fissi:

- Problemi e avvisi stanno sopra la pagina. Le conferme stanno nell’angolo in basso a destra. Gli uni e le altre restano finché non scegli la X, **Chiudi**, o non fai qualcos’altro.
- Se all’avvio non è possibile leggere le scelte salvate, un avviso propone **Conserva il vecchio file e ripristina le predefinite**. Vedi [Preferenze danneggiate](#damaged-preferences).

Un’esecuzione che avvii tu prende il posto della pagina. Finché non termina, nella barra laterale funziona solo **Guida**, e anche la maggior parte delle scorciatoie deve aspettare. Vedi [Un’esecuzione in corso](#a-run-in-progress). Un’esecuzione pianificata lavora in secondo piano e lascia la tua pagina com’è.

Nel terminale, scrivi `modelshot --help` per avere l’elenco dei comandi. Leggono e scrivono gli stessi file della finestra.

### Trova qualsiasi cosa

Un’unica ricerca per tutta l’applicazione: pagine, impostazioni, snapshot, modelli, benchmark e risposte. Scrivi qualche lettera e premi Invio per andarci.

Scegli **Cerca…** nella barra laterale, oppure premi Ctrl e K, o Ctrl e F. Su un Mac, premi Comando invece di Ctrl. Sopra la pagina si apre un elenco con un campo in cui scrivere. Con il campo vuoto mostra le pagine, tutti gli snapshot salvati, le azioni più comuni e i temi di colore. Mentre scrivi mostra solo ciò che corrisponde, e per primi i nomi che contengono le tue parole.

| Gruppo | Che cosa contiene |
| --- | --- |
| **Vai a** | Tutte le pagine, un confronto e questa guida. |
| **Impostazioni** | Le opzioni di uno snapshot, di una pianificazione e della pagina delle impostazioni. Con uno snapshot aperto anche **Ricontrolla**, **Esporta report** e le parti del suo risultato. |
| **Snapshot salvati** | Tutti gli snapshot dell’elenco di **Snapshot**, dal più recente, con il benchmark, il provider e l’età. |
| **Modelli salvati** | I modelli che tieni in un elenco. Vedi [Modelli salvati](#saved-models). |
| **Profili di impostazioni** | I tuoi gruppi di opzioni salvati. Vedi [Profili di impostazioni](#settings-profiles). |
| **Benchmark** | Quelli integrati e la tua libreria. |
| **Azioni** | Cose da fare, come **Nuovo benchmark**, **Apri snapshot…** e **Ricostruisci indice**. |
| **Aspetto** | **Tema chiaro**, **Tema scuro** e **Tema di sistema**, che cambiano subito i colori. |
| **Nella guida** | Fino a cinque sezioni di questa guida che contengono quello che hai scritto. Funziona anche una domanda intera. Scrivi almeno tre lettere. |
| **Risposte nello snapshot aperto** | Fino a 50 risposte che contengono le tue parole. Scrivi almeno due lettere. |

Scrivi una parte di un nome. Se le parole sono più di una, ognuna deve corrispondere al nome o al testo grigio accanto. Le impostazioni rispondono anche a parole affini: “denaro” trova **Arresta dopo costo comunicato (USD)**. **Nessun risultato.** significa che nessuna riga contiene tutte le tue parole.

Che cosa fa una riga quando la scegli:

- Una pagina o uno snapshot si apre. Un’azione viene eseguita, come se l’avessi scelta nel suo menu.
- Un’impostazione viene mostrata al suo posto. La sua pagina si apre, scorre fino a lei e la evidenzia per un momento. Il suo valore resta com’è.
- Un’impostazione che non si applica spiega il motivo in grigio, per esempio **Simulazione (offline) non invia richieste.** Se la scegli, ti porta all’opzione che dovresti cambiare prima.
- Una risposta si apre con le tue parole evidenziate.

La ricerca tra le risposte legge le domande, le risposte attese e le risposte dello snapshot che hai aperto per ultimo. In un confronto legge entrambe le esecuzioni. Non legge le risposte degli altri snapshot salvati.

Freccia su e Freccia giù spostano la selezione, e Invio sceglie la riga evidenziata. Esc, o un clic fuori dall’elenco, lo chiude senza fare nulla.

La ricerca lavora solo su questo computer. Non invia mai una domanda a un modello e non autorizza mai un’esecuzione. Non si apre mentre è in corso un’esecuzione avviata da te, né mentre è aperta un’altra finestra di dialogo. Per cercare solo in questa guida, usa il campo **Cerca nella guida** al suo interno.

Nel terminale, `modelshot find SNAPSHOT WORDS` cerca tra le risposte di uno snapshot, `modelshot history --search WORDS` tra gli snapshot, `modelshot benchmark list --search WORDS` tra i benchmark e `modelshot manual WORDS` in questa guida.

### Aiuto accanto a ogni opzione

Ogni opzione spiegata in questa guida può aprire la propria sezione. Così puoi leggere che cosa fa un controllo prima di usarlo.

Puoi chiedere aiuto in tre modi:

- Scegli il punto interrogativo accanto a un’opzione o a un titolo. Si apre la sezione che lo spiega. Per leggere prima una risposta breve, tieni il puntatore sul simbolo.
- Tieni premuto Ctrl, o Comando su un Mac, per un momento. Tutto ciò che sullo schermo ha una sezione viene contornato, e un’etichetta come **Guida: Provider** indica la sezione sotto il puntatore. Sempre con il tasto premuto, fai clic per aprirla. Il controllo non viene usato, quindi puoi chiedere aiuto su **Crea snapshot** senza avviare un’esecuzione.
- Premi F1. Si apre la sezione del controllo su cui si trova la tastiera, o quella della pagina. Il tasto Tab sposta la tastiera da un controllo al successivo, e un contorno mostra dove si trova.

In una finestra larga, a partire da circa 1.160 punti, la guida si apre accanto alla pagina, e lì puoi continuare a lavorare. In una finestra più stretta si apre sopra la pagina. Per chiuderla, fai clic fuori dalla guida. In entrambi i casi il modulo mantiene tutto quello che hai scritto o scelto. Un punto è un’unità che cresce con la dimensione del testo.

Per leggere tutta la guida, scegli **Guida** nella barra laterale. Si apre all’inizio, o alla sezione che hai aperto per ultima, e prende il posto della pagina, con il sommario a sinistra. Durante un’esecuzione avviata da te si apre invece accanto all’esecuzione. Quando la chiudi, la pagina torna come l’avevi lasciata.

| Controllo nella guida | Che cosa fa |
| --- | --- |
| **Cerca nella guida** | Trova le sezioni che contengono tutte le tue parole. Puoi anche scrivere una domanda o incollare un messaggio che hai visto. Invio apre il risultato migliore. |
| **Sommario** | Mostra l’elenco di tutte le sezioni. |
| **Indietro** | Torna alla sezione da cui provieni. Compare dopo che hai seguito un link. |
| **Leggi tutta la guida** | Dà alla guida tutta la pagina. |
| **Leggi accanto alla pagina** | La fa tornare un pannello accanto alla tua pagina. |
| **Salva come PDF…** | Salva tutta la guida in un unico file da stampare o condividere. |
| **Chiudi la guida** | La chiude. Esc fa lo stesso, e anche F1 se la guida copre la pagina. |

**Leggi tutta la guida** e **Salva come PDF…** non sono disponibili mentre è in corso un’esecuzione, o mentre la guida è aperta sopra un pannello come **Valuta la risposta**.

La guida fa parte dell’applicazione, quindi funziona senza rete. Un link a un sito web non viene aperto. Modelshot ne copia l’indirizzo, e tu lo incolli nel browser.

Se non conosci una parola, cercala in [Parole usate nell’app](#words-used-in-the-app). Se qualcosa non ha funzionato, guarda in [Quando qualcosa va storto](#when-something-goes-wrong).

Nel terminale, `--help` dopo un comando ne spiega le opzioni, e `modelshot manual WORDS` stampa una sezione di questa guida.

### Chiusura di Modelshot

Quando chiudi la finestra, Modelshot chiede prima conferma se così terminerebbe un’esecuzione o una pianificazione, o se un benchmark, una valutazione o una pubblicazione che hai scritto non è stata ancora salvata o inviata. Altrimenti si chiude subito.

La finestra di dialogo **Chiudere Modelshot?** elenca tutto ciò che terminerebbe o andrebbe perso.

- **Tieni aperto** torna alla pagina in cui eri, con tutto com’era. Esc fa lo stesso.
- **Chiudi** rinuncia a ciò che la finestra di dialogo elenca e chiude la finestra. Chiudere la finestra una seconda volta fa lo stesso, quando la domanda è visibile da due secondi e mezzo. Un doppio clic sulla X non è una risposta, e nemmeno un tasto tenuto premuto.

**Una pianificazione attiva.** Una pianificazione funziona solo mentre Modelshot è aperto. La finestra di dialogo dice quanto terminerebbe, per esempio **La chiusura termina la pianificazione. Restano 7 esecuzioni.** Gli snapshot già creati restano salvati. Per continuare un altro giorno, imposta di nuovo la [pianificazione](#schedule).

**Un’esecuzione in corso.** La finestra di dialogo dice **La chiusura arresta l’esecuzione. Le risposte già arrivate vengono salvate.** Per un’esecuzione di una pianificazione dice **La chiusura termina la pianificazione e la sua esecuzione in corso.** Dopo **Chiudi**, la finestra di dialogo diventa **Chiusura di Modelshot**, e la finestra si chiude da sola quando la richiesta in corso è terminata e la sua risposta è salvata. Nel frattempo:

- **Tieni aperto** lascia aperta la finestra, ma l’esecuzione e la pianificazione sono terminate.
- **Chiudi ora** non aspetta quella risposta. Usalo se un server non risponde. Le risposte arrivate prima si possono recuperare al prossimo avvio. Vedi [File interrotti, danneggiati e duplicati](#interrupted-damaged-and-duplicate-files).

Se le risposte non si possono salvare, la finestra resta aperta e ti spiega il motivo.

**Una valutazione che non hai salvato.** La finestra di dialogo dice **Il tuo giudizio su una risposta non è ancora salvato.** Per salvarlo, scegli **Tieni aperto** e completa la [valutazione](#review-an-answer).

**Un benchmark che non hai salvato.** La finestra di dialogo ne indica il nome, per esempio **Il tuo benchmark “Capitals” non è ancora salvato.** Vale anche per il testo della pagina [Domande da un foglio di calcolo](#questions-from-a-spreadsheet) che non hai aggiunto. Per salvarlo, scegli **Tieni aperto** e apri **Benchmark**, dove la tua bozza è ancora aperta.

**Una pubblicazione che non hai inviato.** La finestra di dialogo dice **Una pubblicazione che hai iniziato non è ancora stata inviata.** Per inviarla, scegli **Tieni aperto** e torna a [Pubblica un benchmark](#publish-a-benchmark), dove il modulo è come l’avevi lasciato. **Chiudi** fa perdere quello che avevi scritto lì. Il benchmark resta nella tua libreria.

> Se chiudi la finestra durante un’esecuzione con un provider cloud, una richiesta già inviata può comunque arrivare a termine e costare denaro.

Che cosa resta e che cosa no:

- Al prossimo avvio ritrovi i tuoi snapshot, i benchmark salvati, le impostazioni, la dimensione del testo e lo [snapshot di riferimento](#baseline) impostato.
- Quello che hai scritto nel modulo per uno snapshot va perso, tranne le scelte principali se le hai conservate con [Ricorda scelte](#save-defaults).
- Le autorizzazioni a eseguire terminano sempre. Lo stesso vale per una chiave API che non hai conservato con [Ricorda una chiave](#remember-a-key).

Se il computer o l’applicazione si ferma durante un’esecuzione senza una chiusura regolare, le risposte già arrivate da un provider o da un server locale sono conservate. Vedi [File interrotti, danneggiati e duplicati](#interrupted-damaged-and-duplicate-files).

Nel terminale, Ctrl e C terminano un’esecuzione dopo la richiesta in corso e salvano le risposte. Se li premi due volte il programma si chiude subito, e l’ultima riga dice che cosa è conservato.

### Parole usate nell’app

I termini delle schermate e di questa guida, ognuno in una breve frase. Un termine con un link ha una sezione propria.

| Parola | Significato |
| --- | --- |
| [Benchmark](#benchmarks-page) | Un elenco di domande con le risposte attese. |
| [Cartella dei dati](#data-folder) | La cartella con tutto ciò che Modelshot salva. |
| Categoria, abilità | Due etichette per il tipo di domanda. |
| Checksum | Un codice che rivela se un file è cambiato. |
| [Chiave API](#api-key) | Il codice segreto del tuo account presso un provider. |
| Criterio | Una regola di valutazione che vale un punto. |
| [Dimensione pronta](#benchmark-size) | Una dimensione integrata, come **Rapido**. |
| [Docker](#code-execution) | Un programma che esegue codice in isolamento. |
| Domanda | Una domanda con le sue regole di valutazione. |
| [Endpoint](#server-address) | L’indirizzo a cui vanno le richieste. |
| Esecuzione | Un passaggio attraverso le domande. |
| [Famiglia](#several-versions-of-a-question) | Una domanda in una o più varianti. |
| [Giudice](#ai-judge) | Un modello che valuta le risposte a testo libero. |
| [Giudizio](#review-an-answer) | La valutazione che dai tu a una risposta. |
| [Griglia di valutazione](#how-to-check-the-reply) | Le regole per valutare una risposta. |
| Gruppo | Ripetute oppure Nuove. |
| Imposta come riferimento | Fare di uno snapshot lo snapshot di riferimento. |
| [Indice](#rebuild-index) | Un elenco dei tuoi snapshot che si può ricostruire. |
| [Intervallo](#interval) | Il tempo tra due esecuzioni pianificate. |
| [Intervallo di confidenza al 95%](#how-sure-a-comparison-is) | Una stima dei valori possibili di un cambiamento. |
| [Libreria](#your-library) | I benchmark salvati su questo computer. |
| [Livello](#difficulty) | La difficoltà prevista, da 1 a 3. |
| [Marketplace](#marketplace-page) | Un luogo sul web per benchmark condivisi. |
| Modello | Il programma che risponde. |
| [Modello salvato](#saved-models) | Un modello conservato in un tuo elenco. |
| [Nuove](#fresh-score) | Domande nuove dello stesso tipo. Nei file e nella riga di comando: Fresh. |
| [Nuovo controllo](#recheck) | La ripetizione di uno snapshot precedente. |
| [Nuovo tentativo](#retries) | Una richiesta ripetuta dopo un errore. |
| [Pianificazione](#schedule) | Controlli ripetuti a intervalli stabiliti. |
| pp | Punti percentuali. Da 80% a 75% sono 5 pp in meno. |
| [Profilo di impostazioni](#settings-profiles) | Un gruppo di opzioni salvato. |
| Prompt | Il testo inviato a un modello. |
| [Prompt di sistema](#system-prompt) | Un’istruzione inviata con ogni domanda. |
| [Prova](#attempts-per-task) | Una delle diverse risposte a una stessa domanda. |
| [Provider](#provider) | Ciò che fa funzionare il modello. |
| Punteggio | La quota media dei punti ottenuti. |
| Punteggio pieno | Tutti i punti ottenuti. |
| Punto | Un’unità di lunghezza che cresce con la dimensione del testo. |
| Punto di salvataggio | Le risposte salvate di un’esecuzione non terminata. |
| [Recuperato](#simulated-and-partial-tags) | Salvato da un’esecuzione che si è interrotta. |
| [Ripetute](#replay-score) | Domande ripetute parola per parola. Nei file e nella riga di comando: Replay. |
| [Risposta attesa](#evidence-for-one-answer) | La risposta nota, detta anche risposta corretta. |
| [Risposte valutate](#graded-coverage) | Quante delle risposte previste hanno una valutazione. |
| [Rivaluta](#regrade-offline) | Valutare di nuovo le risposte salvate. |
| [Seed](#seed) | Il numero che decide quali domande vengono generate. |
| Server locale | Un programma su questo computer che fa funzionare i modelli. |
| [Sforzo di ragionamento](#reasoning-effort) | Quanto a lungo alcuni modelli riflettono prima di rispondere. |
| [Simulato](#simulated-and-partial-tags) | Risposte prestabilite, senza un modello reale. |
| Snapshot | Un’esecuzione salvata con le sue valutazioni. |
| [Snapshot di riferimento](#baseline) | Lo snapshot con cui si confrontano gli altri. |
| Solo formato | Contenuto giusto nella forma sbagliata. |
| [Stato](#response-statuses) | Che cosa è successo a una richiesta. |
| [Temperatura](#temperature) | Quanto un modello varia le parole. |
| Tempo di risposta | Quanto tempo è servito per una risposta. |
| [Test esatto, p](#how-sure-a-comparison-is) | Quanto spesso il solo caso produce uno squilibrio come questo. |
| [Timeout](#timeout) | Quanto tempo aspettare una risposta. |
| Token | Un pezzo di testo che i provider contano. |
| [Top p](#top-p) | Un limite alle parole insolite. |
| Ultimo | Lo snapshot che si confronta con quello di riferimento. |
| UTC | L’ora mondiale. Il tuo orologio può segnare un’altra ora. |
| Valutata, non valutata | Con un punteggio, o senza. |
| [Valutazione](#how-answers-are-graded) | L’assegnazione dei punti a una risposta. |
| [Valutazione umana](#review-an-answer) | Una valutazione data da una persona. |
| [Variante](#several-versions-of-a-question) | Una delle versioni di una domanda in una famiglia. |

## Snapshot salvati

### Pagina Snapshot

Questa pagina elenca tutti gli snapshot salvati su questo computer, dal più recente, con i loro due punteggi. Scegli una riga per aprire quello snapshot.

Senza snapshot salvati, al suo posto c’è una pagina di benvenuto. Vedi [I tuoi primi cinque minuti](#your-first-five-minutes).

In alto nella pagina:

| Controllo | Che cosa fa |
| --- | --- |
| **3 salvati su questo computer** | Indica quanti snapshot ci sono nell’elenco. Tieni il puntatore sul testo per vedere la cartella. |
| **Cerca snapshot** | Cerca il tuo testo nei nomi di modelli, provider e benchmark. Se non corrisponde nulla, **Cancella ricerca** fa tornare l’elenco. |
| L’icona della cartella | Apre un file da qualsiasi cartella. Vedi [Apri un file di snapshot](#open-a-snapshot-file). |
| **Confronta** | Mette due snapshot fianco a fianco. Vedi [Confronta due snapshot](#compare-two-snapshots). |
| **Nuovo snapshot** | Apre il modulo per uno snapshot. Il pulsante c’è solo mentre la barra laterale mostra le icone. |

Seguono gli avvisi su [file non terminati o danneggiati](#interrupted-damaged-and-duplicate-files), poi l’elenco dei [primi passi](#first-steps), la [cronologia dei punteggi](#score-history) e le righe. Le righe sono raggruppate in **Ultime 24 ore**, **Ultimi 7 giorni**, **Ultimi 30 giorni** e **Meno recenti**. Lo [snapshot di riferimento](#baseline), quello con cui si confrontano gli altri, ha un gruppo tutto suo in alto. Il gruppo si chiama **Riferimento, da un’altra cartella** quando il suo file non è tra quelli salvati, e **Riferimento, il suo file non è più qui** quando il file non c’è più.

Ogni riga mostra:

- Un simbolo per l’origine delle risposte. Due lettere indicano un provider, come **An** per Anthropic o **Ol** per Ollama. Un computer indica qualsiasi altro server su questo computer, un’ampolla una simulazione e un foglio le risposte importate.
- Il nome del modello, con le etichette **Simulato**, **Incompleto** o **Recuperato** quando valgono. Vedi [Etichette Simulato e Incompleto](#simulated-and-partial-tags).
- Il benchmark, il provider e l’età, oppure la data dopo 30 giorni. Tieni il puntatore su questi dati per vedere l’ora esatta in UTC, che può essere diversa dalla tua ora locale.
- I punteggi **Ripetute** e **Nuove**. In una finestra larga una piccola barra mostra lo stesso punteggio. Il testo **6/6 valutate** conta le risposte su cui si basa. Se mancano delle risposte, il conteggio viene per primo, come **4/6 valutate**, e sotto c’è il punteggio di quelle. Un trattino significa che lo snapshot non ha domande di quel tipo.

Alla fine di una riga, il segnalibro imposta lo snapshot come riferimento, e quello pieno lo rimuove come riferimento. Le due frecce, **Confronta con il riferimento**, compaiono sulle altre righe quando c’è uno snapshot di riferimento.

Nell’applicazione nulla elimina uno snapshot. Per toglierne uno, aprilo, scegli **Dettagli** e leggi il suo percorso accanto a **File**. Elimina tu quel file, poi scegli **Ricostruisci indice** in **Strumenti**.

> Modelshot non può recuperare un file che hai eliminato. Conservane una copia se può servirti ancora.

Nel terminale, `modelshot history` elenca gli snapshot e `modelshot inspect SNAPSHOT` ne mostra uno.

### Apri un file di snapshot

Uno snapshot è un solo file, quindi puoi aprirne uno da qualsiasi cartella, per esempio una copia di sicurezza o un file che ti ha inviato un collega. L’apertura si limita a leggere il file.

Puoi aprire un file in uno di questi modi:

- Con **Apri snapshot…** in **Strumenti**, o con Ctrl e O. Su un Mac, premi Comando e O.
- Con l’icona della cartella nella [Pagina Snapshot](#snapshots-page), o con **Apri un file di snapshot…** nella pagina di benvenuto.
- Trascinando il file sulla finestra. Se ne trascini più di uno, si apre solo il primo.
- Avviando l’applicazione con il percorso del file, come in questa riga per un terminale.

```sh
modelshot-desktop before.modelshot
```

La finestra per la scelta del file parte dalla tua cartella `snapshots` e mostra file di ogni tipo. I file di snapshot di solito finiscono in `.modelshot`. Un file che finisce in `.modelshot-pack` è un benchmark, non uno snapshot. Puoi sceglierlo o trascinarlo allo stesso modo, e si apre nella pagina **Benchmark**. Vedi [Importa un benchmark](#import-a-benchmark).

Prima di mostrare qualcosa, Modelshot controlla che il file sia integro e ricalcola i punteggi automatici dalle risposte salvate. Non viene inviato nulla, e nessun programma contenuto nel file viene eseguito. Se un controllo non riesce, un messaggio sopra la pagina spiega il motivo, e ciò che avevi aperto resta aperto. La dimensione massima è 64 MiB. Vedi [Un file non si apre](#a-file-does-not-open).

Un controllo superato significa che il file è integro e che i suoi punteggi corrispondono alle sue risposte. Non prova chi ha creato il file, né che un modello abbia davvero dato quelle risposte.

Lo snapshot si apre in **Questo snapshot**. Se usi la finestra per la scelta del file mentre sullo schermo c’è un confronto, il file diventa invece lo snapshot successivo di quel confronto.

Il file resta dove si trova e non viene aggiunto all’elenco in **Snapshot**. Per tenerlo lì, copialo nella cartella `snapshots` della tua [cartella dei dati](#data-folder), con un nome non ancora usato che finisca in `.modelshot`. Poi scegli **Ricostruisci indice** in **Strumenti**.

Non puoi trascinare un file mentre è in corso un’esecuzione avviata da te, o mentre è aperta una [valutazione](#review-an-answer). In quel caso un messaggio ti chiede di trascinarlo di nuovo più tardi. Un’esecuzione pianificata non è di ostacolo.

I file della prima versione di Modelshot si aprono in una visualizzazione più semplice. Puoi leggerli ed esportarli, ma non ricontrollarli.

Nel terminale, `modelshot inspect FILE` mostra un file. Anche i primi caratteri di un ID, `latest` e `baseline` indicano uno snapshot.

### Cronologia dei punteggi

Questo grafico mostra come si sono mossi nel tempo i punteggi di snapshot confrontabili. Compare nella pagina Snapshot quando hai due snapshot completi che si possono confrontare.

Il titolo indica il modello e un conteggio come **2 snapshot confrontabili**. La linea continua con i punti pieni è **Ripetute**, il punteggio delle domande che si ripetono. La linea tratteggiata con i punti vuoti è **Nuove**, il punteggio delle domande nuove. A destra c’è l’ultimo valore di ciascuna. Un benchmark che ripete tutte le sue domande non ha la linea delle domande nuove. Dove i due punteggi sono quasi uguali, il punto vuoto diventa un anello intorno a quello pieno.

La scala va da 0% a 100%. Le date in basso sono quelle della prima e dell’ultima esecuzione, in UTC.

Tieni il puntatore su un punto per vedere i punteggi, quante risposte sono valutate e l’ora. Scegli il punto per aprire quello snapshot. Un alone chiaro contrassegna lo snapshot aperto. Il grafico richiede un puntatore. Con la tastiera, apri gli stessi snapshot dall’elenco sotto.

Gli snapshot sono confrontabili quando hanno in comune il provider, il modello, le sue impostazioni, il benchmark, le domande ripetute, il numero di prove e le regole di valutazione. Se cambi una di queste cose comincia una nuova serie, anche se cambi solo il timeout o il limite di richieste. Se cambi **Arresta dopo costo comunicato (USD)**, invece, no.

Il grafico esclude:

- Gli snapshot incompleti e quelli recuperati, perché le risposte mancanti potrebbero spostare la linea.
- Gli snapshot creati da una [valutazione umana](#review-an-answer), da un [giudice](#ai-judge) o da una [nuova valutazione](#regrade-offline).
- I file della prima versione di Modelshot.

Il grafico segue il più recente dei tuoi snapshot che non sono esclusi. Se è il primo del suo tipo, non compare nessun grafico, anche se altri meno recenti possono appartenere alla stessa serie. Per continuare una serie, fai un [nuovo controllo](#recheck) con le stesse impostazioni.

I punti sono a distanza uguale, nell’ordine delle esecuzioni. La distanza tra due punti non indica quanto tempo è passato. Una linea che scende è un motivo per guardare meglio. Non è una prova che il modello sia cambiato.

Nel terminale, `modelshot trend` elenca le esecuzioni confrontabili dello snapshot più recente, con i due punteggi e che cosa è cambiato da un’esecuzione all’altra. `modelshot trend SNAPSHOT` lo fa per un altro.

### Snapshot di riferimento

Lo snapshot di riferimento è quello con cui si confrontano gli altri. Ne hai uno alla volta, e sceglierlo non cambia il suo file.

Scegli uno snapshot completo, senza l’etichetta **Incompleto**, del modello che vuoi seguire. Mantieni lo stesso finché vuoi misurare rispetto allo stesso punto.

Fare di uno snapshot lo snapshot di riferimento si dice anche impostarlo come riferimento. Puoi farlo in uno di questi modi:

- Con il segnalibro su una riga della [Pagina Snapshot](#snapshots-page), o in alto in uno snapshot aperto.
- Con l’elenco **Riferimento** nel titolo di un confronto. Vedi [Confronta due snapshot](#compare-two-snapshots).
- Con la domanda **Quale snapshot va ripetuto?** nella pagina [Pianificazione](#schedule). Propone i 12 snapshot più recenti, e **Scegli file…** ne prende uno da qualsiasi cartella. Se uno snapshot di riferimento è già impostato, **Scegline un altro** mostra questo elenco, e **Mantieni quello attuale** lo lascia com’è.
- Con un [nuovo controllo](#recheck). Lo snapshot in **Domande da ripetere** diventa lo snapshot di riferimento quando la nuova esecuzione è salvata, anche se l’hai arrestata in anticipo. Se lasci il modulo senza un’esecuzione, torna lo snapshot di riferimento di prima.

Un segnalibro pieno contrassegna lo snapshot di riferimento. Per rimuoverlo come riferimento, scegli il segnalibro pieno sulla sua riga in **Snapshot**. Lo stesso simbolo in alto in uno snapshot aperto indica soltanto lo stato.

A che cosa serve lo snapshot di riferimento:

- **Confronta** mette a confronto con lui lo snapshot aperto, se entrambi hanno posto le stesse domande allo stesso modo.
- Una nuova pianificazione ripete le sue domande. Una pianificazione attiva continua con lo snapshot con cui è cominciata.
- Il modulo per un nuovo snapshot mantiene quello che hai inserito. Un’autorizzazione a eseguire che avevi dato lì viene ritirata.

**Esegui esempio offline** porta con sé un proprio snapshot di riferimento. Scompare quando apri un altro snapshot o vai a un’altra pagina della barra laterale, e se ne avevi uno tuo, torna quello.

Messaggi sullo snapshot di riferimento:

| Messaggio | Che cosa significa |
| --- | --- |
| **Riferimento impostato. Apri un altro snapshot da confrontare o avvia un nuovo controllo.** | È salvato e torna al prossimo avvio. |
| **Riferimento impostato per questa sessione. Al riavvio vengono ripristinati solo i riferimenti scelti tra i tuoi snapshot.** | Il file non è nel tuo elenco salvato, quindi fa da riferimento solo finché non chiudi l’applicazione. Al prossimo avvio non ce n’è nessuno. |
| **Riferimento INCOMPLETO impostato. Le risposte mancanti possono falsare i confronti.** | Alcune risposte non hanno una valutazione. Uno snapshot completo è una scelta migliore. |
| **Lo snapshot di riferimento manca o è stato modificato, quindi ora non è impostato nessun riferimento. Scegline uno in Snapshot.** | Dopo l’ultimo avvio il file è stato spostato, eliminato o modificato. Imposta un altro snapshot come riferimento. |

Un file della prima versione di Modelshot si può impostare come riferimento, ma le sue domande non si possono porre di nuovo. Per un nuovo controllo o una pianificazione, scegli uno snapshot più recente.

Nel terminale, `modelshot baseline SNAPSHOT` ne imposta uno, `modelshot baseline` lo mostra e `modelshot baseline --clear` lo rimuove come riferimento. È lo stesso snapshot di riferimento dell’applicazione.

### Etichette Simulato e Incompleto

Queste etichette ti avvisano prima che tu legga un punteggio. Simulato significa che non ha risposto nessun modello reale. Incompleto significa che alcune risposte non hanno una valutazione.

Stanno accanto al nome del modello negli elenchi, nei moduli e in alto in un risultato. In un confronto un’etichetta compare quando vale per almeno uno dei due snapshot. Tieni il puntatore su un’etichetta per leggere che cosa significa.

**Simulato**

Le risposte erano prestabilite, prodotte dal provider **Simulazione** o dall’esempio offline. Mostrano come funziona l’applicazione e non dicono nulla su un modello reale. Uno snapshot simulato non si può confrontare con uno reale.

**Incompleto**

Alcune risposte previste mancano o non sono valutate. I motivi più comuni sono:

- Alcune richieste non sono riuscite, hanno superato il timeout, sono state rifiutate, oppure la risposta è stata troncata. Vedi [Stati delle risposte](#response-statuses).
- L’esecuzione è stata arrestata, oppure ha raggiunto il limite di richieste o la soglia di spesa.
- Una risposta importata è stata lasciata vuota.
- Una risposta a testo libero attende una valutazione da te o da un giudice. Vedi [Valuta una risposta](#review-an-answer).
- Un programma scritto dal modello è stato salvato senza essere eseguito, oppure ha superato il tempo massimo. Vedi [Esecuzione del codice](#code-execution).

Una risposta mancante non conta mai come sbagliata. Resta esclusa dal punteggio, quindi un punteggio incompleto può sembrare migliore o peggiore di quello che sarebbe se fosse completo. Prima di fidarti del numero, leggi il conteggio accanto, come **4/6 valutate**. Vedi [Risposte valutate](#graded-coverage).

Per trovare le risposte che mancano, apri lo snapshot, scegli **Risposte** e poi **Non valutate**. Modelshot non può porre solo le domande rimaste senza risposta. Se alcune richieste non sono riuscite, risolvi prima la causa. Poi ricontrolla di nuovo il tuo snapshot di riferimento, oppure crea un nuovo snapshot se non hai ancora un riferimento.

**Recuperato**

Lo snapshot è stato ricomposto da un’esecuzione che si è interrotta, e tutte le risposte hanno una valutazione. Puoi leggerlo e confrontarlo come qualsiasi altro. Se mancano delle valutazioni, l’etichetta è invece **Incompleto**.

Gli snapshot incompleti e quelli recuperati non compaiono nella [cronologia dei punteggi](#score-history).

Nel terminale, negli stessi punti degli elenchi e dei risultati compaiono le parole `SIMULATED` e `PARTIAL`.

### File interrotti, danneggiati e duplicati

Gli avvisi in alto nella pagina Snapshot segnalano i file che richiedono la tua attenzione. Modelshot non ne elimina mai nessuno.

**Un’esecuzione è stata interrotta**

L’applicazione o il computer si è fermato durante un’esecuzione. Il file indicato sotto, che finisce in `.pending`, contiene tutte le risposte salvate prima dell’interruzione. Solo le esecuzioni con un provider cloud o con un server su questo computer lasciano un file di questo tipo.

Scegli **Recupera offline**. Non invia nessuna richiesta e non costa nulla. Le risposte salvate diventano uno snapshot, che si apre, di solito con l’etichetta **Incompleto**. La prima domanda senza risposta riceve lo stato **Interrotta**, perché quella richiesta può essere stata addebitata. Le altre sono **Annullate**, perché non sono mai state inviate. Il file originale passa nella cartella `recovered` della tua [cartella dei dati](#data-folder), e un messaggio indica dove.

Se non funziona, un messaggio spiega il motivo:

| Messaggio | Che cosa significa |
| --- | --- |
| **Questa esecuzione non è più in attesa. È terminata o è stata recuperata in un’altra finestra, e ora l’elenco è aggiornato.** | Non resta nulla da fare. |
| **Questa esecuzione è ancora in corso. Attendi che finisca oppure arrestala.** | È in corso in un’altra finestra o in un terminale. |
| **Impossibile leggere le risposte in questo file.** | È danneggiato, oppure è stato creato da una versione più recente di Modelshot. Resta al suo posto. Aggiorna Modelshot, oppure sposta il file altrove. |

**Snapshot non valido**

Non è stato possibile verificare il file, quindi è escluso dall’elenco e resta al suo posto. Può essere troncato, modificato a mano, più grande di 64 MiB o scritto da una versione più recente. Modelshot rifiuta anche un file che contiene una chiave di un provider impostata nell’ambiente di questo computer, cioè una chiave conservata nelle impostazioni del sistema o del terminale.

Tieni il puntatore sul nome del file per vederne il percorso completo. [Apri il file](#open-a-snapshot-file) per leggere il motivo esatto, e sostituiscilo con una copia di sicurezza, se ne hai una.

**File duplicati contati una sola volta**

Due o più file contengono lo stesso snapshot. L’elenco lo mostra una volta sola. Il numero tra parentesi conta le copie in più. Apri la riga per vedere i loro percorsi. Puoi tenerle o eliminarle.

**Indice non disponibile. I file locali vengono letti direttamente.**

L’elenco funziona ancora, ma il caricamento può richiedere più tempo. I tuoi snapshot non ne risentono. Vedi [Ricostruisci indice](#rebuild-index).

Se hai spostato o sostituito tu dei file, scegli **Ricostruisci indice** in **Strumenti** per aggiornare questi avvisi.

Nel terminale, `modelshot history` indica questi file, e `modelshot recover FILE` salva le risposte di un’esecuzione interrotta.

## Crea uno snapshot

### Nuovo snapshot

Uno snapshot è una serie di domande, risposte e punteggi salvata per un modello. In questa pagina scegli il modello e le domande, e vedi subito quante sono e dove vanno.

Apri la pagina con **Nuovo snapshot** nella barra laterale, o con Ctrl e N. Su un Mac, premi Comando invece di Ctrl. Al primo avvio **Simulazione**, **Tutte corrette** e **Rapido** sono già scelti, quindi puoi creare uno snapshot senza account, senza rete e senza costi.

Il modulo ha queste parti:

- **Modello** è chi risponde. Vedi [Provider](#provider) e [ID modello](#model-identifier).
- **Benchmark** è ciò che viene chiesto. Vedi [Dimensione del benchmark](#benchmark-size).
- **Impostazioni avanzate** contiene tutto il resto. Per un primo snapshot puoi lasciarle chiuse. Vedi [Impostazioni avanzate](#advanced-settings).
- **Rivedi domande** mostra ogni domanda prima che venga posta. Per un provider cloud o un server locale con un benchmark integrato, lo trovi invece nella pagina successiva. Vedi [Domande di un’esecuzione](#questions-in-a-run).

Il pannello accanto al modulo, o sotto in una finestra stretta, riassume le tue scelte.

- Il numero grande conta le domande. Una casella piena è una domanda tra quelle che **si ripetono a ogni nuovo controllo**. Una casella vuota è una domanda tra quelle **nuove a ogni nuovo controllo**. Le risposte alle domande ripetute si possono confrontare una per una. Le altre mostrano se un risultato vale anche per domande che il modello non aveva ricevuto prima.
- Sotto le caselle vedi chi riceve le domande. Vedi [Dove vanno i prompt](#where-prompts-go).
- Per alcune scelte compare qui una casella di controllo per i programmi scritti dal modello. Vedi [Esecuzione del codice](#code-execution).

Il pulsante in fondo al pannello dipende dal provider:

| Provider | Pulsante | Che cosa fa |
| --- | --- | --- |
| Simulazione | **Crea snapshot** | Esegue subito, su questo computer |
| Cloud, Ollama o Server locale | **Rivedi snapshot** | Apre la pagina di verifica. Per ora non viene inviata nessuna domanda. |
| Importazione manuale | **Prepara foglio risposte…** e **Importa risposte…** | Vedi [Importazione manuale](#manual-import) |

Se il pulsante è grigio, una riga vicina dice che cosa manca:

- **Inserisci l’ID del modello per continuare.** Il nome del modello è vuoto.
- **Scrivi il nome di un modello invece di una chiave API per continuare.** La tua chiave è nel campo del nome.
- **Inserisci il nome di un modello per importare le risposte.** L’importazione manuale richiede un’etichetta per le risposte.
- **Correggi il problema qui sopra per continuare.** Il riquadro rosso lo spiega.
- Una frase in rosso indica un’impostazione che non si può usare, per esempio una temperatura superiore a 2.

Per ottenere le prime risposte reali da un provider cloud:

1. Scegli il provider in **Cloud** e incolla la tua chiave in **Chiave API**. Vedi [Chiave API](#api-key).
2. Scegli **Carica modelli** e prendi un modello dall’elenco. Vedi [Modelli di un provider](#models-of-a-provider).
3. Lascia **Rapido** e scegli **Rivedi snapshot**.
4. Inserisci un numero piccolo, come 2, in [Max richieste](#max-requests), dai il tuo consenso e avvia. Lo snapshot risulterà **Incompleto**, ma con poca spesa mostra se la chiave, il modello e la connessione funzionano.
5. Crea uno snapshot senza quel limite e usalo per i controlli successivi.

Con **Ollama** o **Server locale** avvia prima quel programma. Il resto è uguale, senza chiave.

Uno snapshot simulato non si può confrontare con uno reale, quindi il tuo primo snapshot reale è l’inizio di una serie separata. Se provi a pianificare controlli reali di uno snapshot simulato, la pagina Pianificazione propone **Crea quello snapshot**. Apre questo modulo con il provider, il modello e l’indirizzo del server che avevi inserito lì. Le altre impostazioni non vengono riportate.

Il modulo mantiene quello che hai inserito finché l’applicazione è aperta. Un [nuovo controllo](#recheck) ha un modulo proprio, e da lì **Creane uno nuovo** ti riporta a questo, com’era quando l’hai lasciato. Per ritrovare quello che hai inserito anche la prossima volta, usa [Ricorda scelte](#save-defaults).

Quando l’esecuzione termina, si apre il risultato. Il file è nella cartella `snapshots` della tua [cartella dei dati](#data-folder). Per misurare di nuovo il modello più avanti, scegli **Ricontrolla** nel risultato. Un secondo snapshot creato da questo modulo di norma riceve altre domande, e allora i due non si possono confrontare.

Nel terminale, `modelshot snapshot` ne crea uno con le tue scelte predefinite. Ogni parte del modulo ha lì un’opzione.

### Provider

Il provider è il servizio o il programma che fa funzionare il modello a cui vuoi fare le domande. Decide dove vanno le tue domande e se possono costare denaro.

Se non hai le idee chiare, comincia con **Simulazione**. Mostra come funziona tutto e non costa nulla.

I provider **Cloud** sono servizi online. Il modulo li contrassegna con **può addebitare costi sul tuo account**. Ti servono un account presso di loro e una [chiave API](#api-key).

- **Anthropic**, noto per Claude, **OpenAI**, noto per ChatGPT, e **Google Gemini** offrono ciascuno i modelli della propria azienda.
- **OpenRouter** inoltra la tua richiesta a uno dei molti host. Lo snapshot registra quale host ha risposto, se OpenRouter lo comunica. OpenRouter è l’unico provider che può comunicare il costo di ogni richiesta, quindi solo qui puoi usare [Arresta dopo costo comunicato (USD)](#stop-after-reported-usd).

**Su questo computer** contiene quattro scelte che non richiedono una chiave API:

- **Simulazione** produce risposte prestabilite. Non viene interrogato nessun modello. Vedi [Risposte simulate](#simulated-responses).
- **Ollama** è un programma separato che fa funzionare i modelli sul tuo computer. Prima installalo, scarica un modello e avvialo. Lo snapshot registra il digest, un’impronta del file del modello, se Ollama comunica lo stesso prima e dopo una risposta.
- **Server locale** è qualsiasi altro programma su questo computer che offre un indirizzo nel formato di OpenAI, detto endpoint compatibile con OpenAI. Modelshot non gli invia mai una chiave, quindi un server che ne esige una non si può usare.
- **Importazione manuale** serve per le risposte che raccogli tu, per esempio dalla finestra di una chat. Vedi [Importazione manuale](#manual-import).

Tieni il puntatore su un riquadro per leggere che cosa significa. In un nuovo controllo, in una pianificazione e durante un’esecuzione, **Simulazione** si chiama **Simulazione (offline)**. Fuori dai riquadri, **Server locale** si chiama **Locale compatibile con OpenAI**.

Modelshot invia solo testo. Non attiva nessuno strumento, quindi attraverso Modelshot un modello non può fare ricerche sul web né eseguire programmi.

Quando scegli un altro provider, alcuni dati se ne vanno e altri restano:

| Dato | Che cosa succede |
| --- | --- |
| ID del modello, indirizzo del server, prompt di sistema | Appartengono al provider per cui li hai scritti. Lasciano il modulo insieme a lui e ricompaiono quando torni a quel provider, finché l’applicazione è aperta. |
| Chiave API | Ogni provider ha la sua. Non viene inviata a nessun altro, e la ritrovi quando torni. |
| Consenso a inviare e pagare, autorizzazione a eseguire codice | Rimossi. Devi darli di nuovo. |
| Benchmark, prove, seed, limiti, temperatura e le altre impostazioni | Restano. |

Un valore che resta può non andare bene per l’altro provider. Una temperatura di 1,5, per esempio, è troppo alta per **Anthropic**, e in quel caso una frase rossa lo dice. Se usi un [profilo di impostazioni](#settings-profiles), vale anche per il provider successivo, con il proprio prompt di sistema se ne ha uno.

Le connessioni cloud sono state provate con risposte preparate, non con richieste a pagamento. Per la tua prima esecuzione nel cloud, un numero piccolo in [Max richieste](#max-requests) limita le conseguenze di un’eventuale sorpresa.

| Valore predefinito | Valori ammessi | Conservato da Ricorda scelte | Registrato nello snapshot |
| --- | --- | --- | --- |
| Simulazione | Uno degli otto | Sì | Sì |

Nel terminale, scrivi `--provider NAME` dopo `modelshot snapshot` o `modelshot recheck`. I nomi sono `ollama`, `compatible`, `openai`, `openrouter`, `anthropic`, `gemini` e `mock`.

### Chiave API

Il testo segreto che permette a Modelshot di usare il tuo account presso un provider cloud. Chi lo possiede può spendere il tuo denaro, quindi Modelshot lo invia solo a quel provider e non lo scrive mai in un proprio file.

Una chiave si crea sul sito web del provider. **Ottieni una chiave** sopra il campo apre la pagina giusta nel browser. Una chiave non è la tua password, e un abbonamento a un servizio di chat non ne include sempre una. Creane una solo per Modelshot, così puoi revocare soltanto quella, e imposta un limite di spesa presso il provider.

Incollala nel campo **Chiave API**, che compare appena scegli un provider cloud. Al posto del testo mostra dei puntini. Il campo c’è anche nel modulo per un nuovo controllo o una pianificazione, e nella pagina di verifica. Ogni provider ha la propria chiave.

Che cosa succede alla chiave:

| Luogo | Che cosa fa Modelshot con la chiave |
| --- | --- |
| Memoria dell’applicazione | La tiene finché non scegli **Rimuovi chiave** o non chiudi Modelshot, anche dopo un’esecuzione. |
| Il provider a cui appartiene | La invia tramite una connessione cifrata con **Carica modelli**, con Invio nel campo della chiave del modulo e con ogni richiesta di un’esecuzione che hai autorizzato. Con **OpenRouter** anche per chiedere il costo di una richiesta. |
| Qualsiasi altro provider, o un server su questo computer | Non la invia mai lì. |
| Snapshot, report, preferenze, modelli e profili salvati | Non la scrive mai lì. |
| Archivio delle password del sistema | Solo se spunti una casella. Vedi [Ricorda una chiave](#remember-a-key). |

Scrivere o incollare una chiave non invia nulla. Se la cambi o la rimuovi, devi dare di nuovo il consenso a un’esecuzione. Una pianificazione prende una propria copia della chiave quando parte e la tiene in memoria finché non termina, anche se rimuovi la chiave dal campo. Le copie negli appunti sono fuori dal controllo di Modelshot.

Puoi anche impostare una variabile d’ambiente prima di avviare Modelshot. È un valore con un nome, che il sistema passa ai programmi. Il campo dice allora, per esempio, **Viene usata la variabile d’ambiente OPENAI_API_KEY**. Un valore che contiene uno spazio, o che comincia come la chiave di un altro provider, non viene mai usato, e la riga sotto il campo lo dice.

| Provider | Variabile d’ambiente |
| --- | --- |
| Anthropic | `ANTHROPIC_API_KEY` |
| OpenAI | `OPENAI_API_KEY` |
| Google Gemini | `GEMINI_API_KEY` |
| OpenRouter | `OPENROUTER_API_KEY` |

Una chiave nel campo ha la precedenza sulla variabile. Se cambi una variabile, riavvia Modelshot. Modelshot non legge i file `.env`.

La riga sotto il campo ti dice a che punto sei:

- **Resta in memoria fino alla chiusura di Modelshot.** La chiave non è ancora stata provata. La riga c’è anche quando il campo è vuoto.
- **Anthropic ha accettato questa chiave.** Il provider ha inviato il suo elenco di modelli. Questo non prova che il tuo account abbia credito.
- **La tua chiave salvata. Viene inviata solo a questo provider.** La chiave proviene dall’archivio delle password del sistema.
- **La chiave non è completa. Copiala di nuovo, senza spazi.** Ha meno di 8 caratteri o contiene uno spazio.
- **Sembra una chiave di Anthropic, non di OpenAI.** Scegli l’altro provider o incolla l’altra chiave.
- **OpenAI non ha accettato questa chiave. Copiala di nuovo o creane una nuova.** Il provider l’ha respinta.

Un’esecuzione si arresta subito se il provider respinge la chiave con il numero `HTTP 401` o `HTTP 403`, e le altre domande ricevono lo stato **Non inviata**. Il primo numero di solito indica una chiave sbagliata o revocata, il secondo un permesso mancante. Google risponde invece con `HTTP 400 API_KEY_INVALID`, e anche allora l’esecuzione si arresta. Un provider può respingerla anche con un altro numero, e in quel caso l’esecuzione si arresta dopo tre errori.

> Incolla una chiave solo in questo campo. Non scriverla come ID del modello né in un prompt di sistema, perché questi vengono salvati nello snapshot. Modelshot rifiuta di salvare un testo che contiene una chiave che conosce, ma non può riconoscere tutte le chiavi.

Se una risposta ripete la tua chiave, Modelshot scarta la risposta e arresta l’esecuzione. Vedi anche [Le richieste non riescono](#requests-fail).

Nel terminale, un’esecuzione prende la chiave dalla variabile d’ambiente del provider, o altrimenti quella che hai salvato. `modelshot snapshot --key-from ask` ne chiede una e alla fine la dimentica.

### Ricorda una chiave

Conserva una chiave API dopo la chiusura di Modelshot, così non devi incollarla di nuovo. Finisce nell’archivio delle password del sistema, mai in un file di Modelshot, e solo se lo chiedi tu.

Incolla prima una chiave. Poi spunta **Salva questa chiave in modo sicuro in GNOME Keyring** sotto il campo. In Windows la casella dice **Salva questa chiave in modo sicuro in Gestione credenziali di Windows**. È vuota finché non la spunti, e ogni provider ha la sua. La pagina di verifica mostra la chiave senza questa casella. Al prossimo avvio Modelshot legge la chiave e la mette nel campo, dove ha la precedenza su una variabile d’ambiente. Finché non è spuntata nessuna casella, Modelshot non apre l’archivio delle password.

| Sistema | Dove viene conservata la chiave |
| --- | --- |
| Linux | In GNOME Keyring, se è configurato, in funzione e ha una password. Modelshot rifiuta qualsiasi altro archivio, come KWallet o KeePassXC, perché non può controllare come scrive i suoi file. |
| Windows | In Gestione credenziali di Windows, solo per questo computer. Non si sposta insieme a un account di lavoro. |
| macOS | Da nessuna parte. La casella non c’è. Un Mac lega una chiave salvata alla firma del programma. La firma di Modelshot cambia a ogni versione, quindi ogni aggiornamento potrebbe chiederti di nuovo la password. |

Senza la casella, incolla la chiave una volta dopo ogni avvio oppure imposta una variabile d’ambiente. Vedi [Chiave API](#api-key).

L’archivio conserva la chiave cifrata. Chi entra in possesso del tuo disco, di un backup o di una copia dei tuoi file non può leggerla senza la tua password. È sicura solo quanto quella password, che di solito è quella con cui accedi al computer. In Windows, un account senza password non protegge la chiave, e Modelshot non può accorgersene.

Non protegge la chiave da un programma che gira con il tuo stesso account, perché un programma così può chiederla all’archivio come fa Modelshot. Non protegge la chiave nemmeno da un amministratore del computer.

> Lascia vuota la casella su un account che condividi con altri.

In Linux, Modelshot mette alla prova l’archivio prima di ogni salvataggio. Salva prima un valore inventato, guarda i file del portachiavi ed elimina di nuovo il valore. La chiave viene salvata solo se è stato scritto un file cifrato e se il valore non vi è leggibile. Nel tuo elenco di password la voce si chiama `Modelshot: Anthropic API key`, o allo stesso modo con un altro provider.

Per eliminare una chiave salvata:

- Togli la spunta alla casella. La copia salvata viene eliminata, e la chiave nel campo funziona finché non chiudi Modelshot.
- Scegli **Rimuovi ed elimina** accanto al campo. Così si svuota anche il campo.

Che cosa puoi leggere sotto la casella:

- **Facoltativo. Se non lo fai, Modelshot dimentica la chiave alla chiusura.** La casella è vuota e non è salvato nulla.
- **Salvata e cifrata. Togli la spunta per eliminarla.** L’archivio contiene la chiave che è nel campo.
- **Una chiave precedente è ancora salvata. Spunta la casella per sostituirla.** Hai scritto un’altra chiave. **Usala** fa tornare quella salvata, ed **Eliminala** la elimina.
- **La tua chiave è salvata. L’archivio delle password è bloccato.** Scegli **Sblocca**. Il sistema può chiederti la password. Modelshot non apre mai di sua iniziativa un archivio bloccato.
- **Su questo computer non risponde nessun archivio delle password, quindi la chiave non è stata salvata.** Altre frasi con la stessa conclusione indicano un altro motivo. La chiave funziona finché non chiudi Modelshot, e non è stato salvato nulla.
- **Il tuo archivio delle password non ha una password, quindi conserverebbe la chiave come testo leggibile. La chiave non è stata salvata.** Assegna una password al tuo portachiavi, poi spunta di nuovo la casella.
- **Nulla indica che il tuo archivio delle password cifrerebbe la chiave, quindi non è stata salvata. Modelshot può verificare solo GNOME Keyring.** Probabilmente usi un altro archivio.
- **Il tuo archivio delle password non ha più una password, quindi il suo file mostra questa chiave. Togli la spunta per eliminarla.** La password è stata tolta in seguito. Valuta anche se sostituire la chiave presso il provider.
- **Impossibile eliminare la copia salvata.** Il resto della frase dice dove eliminarla a mano.

Il file `kept-keys.json` nella tua [cartella dei dati](#data-folder) elenca i provider per cui hai spuntato la casella. Non contiene nessuna chiave.

Nel terminale, `modelshot key save PROVIDER` conserva una chiave nello stesso posto, `modelshot key list` mostra quali sono conservate e `modelshot key forget PROVIDER` ne elimina una.

### ID modello

Il nome esatto con cui il provider conosce il modello. Modelshot lo invia con ogni domanda e lo salva insieme alle risposte.

Puoi scriverlo, oppure sceglierlo dall’elenco che invia il provider. Vedi [Modelli di un provider](#models-of-a-provider). Il nome che compare nella finestra di una chat è spesso diverso.

- **OpenRouter** usa nomi della forma `VENDOR/MODEL`.
- **Google Gemini** richiede solo il nome, senza `models/` davanti.
- **Ollama** e **Server locale** usano i nomi dei modelli che hai installato lì.
- **Importazione manuale** chiama il campo **Nome del modello**. Va bene qualsiasi etichetta.

In un nuovo controllo o in una pianificazione, il nome dello snapshot precedente è già inserito. **Cambia modello** apre il campo.

Senza l’elenco, Modelshot non controlla il nome prima di un’esecuzione. Un nome sbagliato di solito porta allo stato **Errore del provider**, e l’esecuzione si arresta dopo tre errori identici. Con l’elenco, un nome che non vi compare mostra **Non è nell’elenco di OpenAI. Viene inviato esattamente come l’hai scritto.** Puoi usarlo lo stesso.

Alcuni nomi sono alias, che un provider può spostare su un modello più recente in qualsiasi momento. Per questo Modelshot registra anche il nome e la versione comunicati con una risposta. Vedi [Modello e configurazione](#model-and-configuration).

Per usare di nuovo lo stesso modello senza scriverne il nome, scegli **Salva questo modello** sotto il campo. Vedi [Modelli salvati](#saved-models).

> Non scrivere mai qui una chiave API, perché il nome viene inviato e salvato con lo snapshot. Un testo che comincia come una chiave nota viene rifiutato con **Sembra una chiave API.** Modelshot non può riconoscere tutte le chiavi.

Un nome che non si può usare mostra **Non è un ID di modello. È troppo lungo o contiene un carattere nascosto.** oppure, per Google, **Non è un ID di modello di Google Gemini.** con il modo per correggerlo.

| Valore predefinito | Valori ammessi | Conservato da Ricorda scelte | Registrato nello snapshot |
| --- | --- | --- | --- |
| Vuoto | Da 1 a 256 byte, circa altrettante lettere | Sì | Sì |

Nel terminale, scrivilo dopo `--model`, come in `modelshot snapshot --provider ollama --model llama3.2`.

### Modelli di un provider

Chiede al provider quali modelli puoi usare e te ne fa scegliere uno, così non devi conoscerne il nome esatto. Per farlo non viene inviata nessuna domanda di un benchmark.

Scegli **Carica modelli** accanto all’ID del modello. Per un provider cloud ti serve prima una [chiave API](#api-key), e questa richiesta invia la chiave a quel provider. Premere Invio nel campo della chiave fa lo stesso. Modelshot non chiede mai l’elenco di sua iniziativa, né mentre scrivi né quando apri una pagina. **Annulla** smette di aspettare, e **Aggiorna** lo chiede di nuovo.

L’elenco si apre sotto o sopra il campo. Scrivi una parte del nome per accorciarlo, spostati con i tasti freccia e premi Invio, oppure fai clic su una riga. La freccia a destra del campo lo riapre. Nulla viene scelto al posto tuo.

Quello che una riga e la riga sotto il campo possono dirti dipende dal provider:

| Provider | Che cosa mostra oltre all’ID |
| --- | --- |
| Anthropic | Nome, giorno di rilascio, token di input, giorno di ritiro |
| OpenAI | Giorno di rilascio, giorno di ritiro |
| Google Gemini | Nome, token di input |
| OpenRouter | Nome, giorno di rilascio, token di input, giorno di ritiro |
| Ollama e Server locale | Solo l’ID |

Ogni dato compare solo se il provider lo comunica. I token di input sono la quantità massima di testo che il modello può leggere in una volta. **In dismissione** o un giorno di ritiro significano che il provider intende togliere il modello, e allora un controllo successivo può non riuscire. Se vuoi seguire un modello a lungo, scegline un altro.

Quando il provider indica le date, i modelli più recenti vengono per primi. I modelli che probabilmente non rispondono con un testo a una singola domanda stanno in fondo, in **Altri usi, come immagini, audio o batch**. L’elenco ha al massimo 5.000 voci. Se è più lungo, puoi comunque scrivere il nome esatto di qualsiasi altro modello.

La richiesta non conta per [Max richieste](#max-requests). I provider non dicono se è gratuita. L’elenco resta solo in memoria e non fa parte di uno snapshot. Se modifichi la chiave o l’indirizzo del server, viene scartato.

Se non funziona:

- **OpenAI non ha accettato questa chiave. Copiala di nuovo o creane una nuova.** Correggi la chiave.
- **OpenAI non permette a questa chiave di elencare i modelli. Puoi comunque scrivere l’ID esatto.** La chiave può essere comunque valida per le domande.
- **OpenAI sta limitando le richieste. Attendi un momento e riprova.**
- **Impossibile raggiungere OpenAI. Verifica la connessione a Internet e riprova.**
- **OpenAI non ha risposto in tempo. Riprova.** Modelshot aspetta 20 secondi per un provider cloud e 5 secondi per un server locale.
- **All’indirizzo** seguito da un indirizzo a cui non risponde nulla significa che il tuo server locale non è in funzione o usa un altro indirizzo. Vedi [Indirizzo del server](#server-address).
- **Il tuo server locale chiede una chiave, ma Modelshot non invia chiavi ai server locali.** Disattiva questa richiesta nel server.

Questi elenchi sono stati provati con server simulati, non con account reali.

Nel terminale, `modelshot models --provider PROVIDER` stampa lo stesso elenco.

### Modelli salvati

Un elenco dei modelli che usi spesso, conservato su questo computer. Quando ne scegli uno, vengono inseriti il provider, l’ID esatto e l’indirizzo del server, così non devi scriverli di nuovo.

Inserisci un modello nel modulo, poi scegli **Salva questo modello** sotto l’ID. La riga dice allora **Salvato su questo computer**, e **Modifica…** accanto apre la voce. Puoi salvare modelli di tutti i provider tranne **Simulazione**. Non viene salvata nessuna chiave.

Quando ne hai almeno uno, sopra i provider c’è un elenco. Indica il modello salvato che è nel modulo, oppure dice **Scegli un modello salvato**. Una scelta lì non invia nulla. Cambia il provider, l’ID e l’indirizzo del server, e rimuove il tuo consenso, quindi verifichi di nuovo l’esecuzione. Il benchmark, il seed e le impostazioni restano. Un prompt di sistema che avevi scritto per un altro provider non viene riportato.

**Gestisci…** accanto all’elenco apre la finestra **Modelli salvati**. Ci arrivi anche dalla [ricerca](#find-anything).

- **Usa** mette il modello nel modulo. Quello che c’è già è contrassegnato con **Nel modulo**.
- **Modifica** apre la voce. **Alias (facoltativo)** è un nome breve scelto da te, di al massimo 80 caratteri. L’elenco lo mostra poi davanti all’ID. Concludi con **Salva modifiche**.
- La X elimina subito la voce, senza chiedere conferma. **Annulla rimozione** la fa tornare finché non fai qualcos’altro o non chiudi la finestra.

Puoi conservare fino a 200 modelli. Modificarne o eliminarne uno non cambia nessuno snapshot.

- **Questo modello è già salvato.** Lo stesso provider, lo stesso ID e lo stesso indirizzo sono già nell’elenco.
- **Un altro modello di questo provider ha lo stesso alias.** Scegli un altro alias.
- **Nel frattempo questa voce è stata modificata altrove. Guarda di nuovo l’elenco.** Un secondo Modelshot l’ha modificata prima.

Le voci sono nel file `saved.json` della tua [cartella dei dati](#data-folder), come testo leggibile. Il file contiene anche i tuoi [profili di impostazioni](#settings-profiles). La riga di comando usa lo stesso file.

Se il file è danneggiato, vedi **Impossibile leggere i modelli e i profili salvati.** Tutto il resto funziona, e nulla viene scritto sopra il file. **Dettagli** spiega il problema. **Conserva il vecchio file e ricomincia** sposta il file in una cartella il cui nome comincia con `saved-before-reset-` e inizia un elenco vuoto.

Nel terminale, `modelshot saved model list` li mostra, e `modelshot snapshot --saved-model NAME` ne usa uno.

### Risposte simulate

Sceglie quali risposte prestabilite dà la simulazione. Non viene interrogato nessun modello, quindi i punteggi mostrano come funziona l’applicazione e nient’altro.

- **Tutte corrette** dà la risposta attesa a ogni domanda.
- **Alcune errate** dà una risposta sbagliata alla prima e alla terza di ogni sei domande. Con **Rapido**, 4 risposte su 12 sono sbagliate, e i due punteggi sono al 66,7%.
- **Alcune non disponibili** non dà nessuna risposta alle prime due di ogni sei domande. Queste ricevono gli stati **Timeout** e **Limite del provider**. Il punteggio delle risposte rimaste è comunque del 100%, ma lo snapshot è **Incompleto**. Questo mostra perché conviene leggere quante risposte sono valutate accanto a un punteggio.

Per vedere un confronto completo, crea uno snapshot con **Tutte corrette**, scegli **Ricontrolla** nel risultato e creane un altro con **Alcune errate**. Trovi la scelta in **Cambia modello**.

Due tipi di [domande aggiuntive](#extra-tasks) all’inizio non ricevono una valutazione, nemmeno con **Tutte corrette**. Serve una persona o un container.

Ogni snapshot di questo tipo porta l’etichetta **Simulato** e non si può confrontare con uno reale. I suoi dettagli, i suoi report e la riga di comando chiamano le tre scelte `perfect`, `regressed` e `flaky`.

| Valore predefinito | Valori ammessi | Conservato da Ricorda scelte | Registrato nello snapshot |
| --- | --- | --- | --- |
| Tutte corrette | Una delle tre scelte | Sì | Sì |

Nel terminale, usa `modelshot snapshot --model mock:perfect`, `mock:regressed` o `mock:flaky`.

### Dimensione del benchmark

Decide quante domande riceve il modello. Più domande richiedono più tempo e costano di più con un provider a pagamento, e permettono di distinguere meglio un piccolo cambiamento dal caso.

| Scelta | Domande | Input, circa |
| --- | --- | --- |
| **Rapido** | 6 ripetute e 6 nuove | 6.000 token |
| **Standard** | 25 ripetute e 25 nuove | 39.000 token |
| **Approfondito** | 50 ripetute e 50 nuove | 98.000 token |

Le domande ripetute tornano in ogni nuovo controllo, e quelle nuove sono diverse ogni volta. Un token è un pezzo di parola, l’unità che contano i provider. La stima considera quattro lettere per ogni token. Vale per la difficoltà mista e una sola prova, senza le risposte. Le [domande aggiuntive](#extra-tasks) si sommano al numero indicato nel riquadro.

Usa **Rapido** per verificare che una connessione funzioni, e una dimensione più grande per seguire un modello nel tempo. Con abbastanza domande, un confronto mostra anche un intervallo di incertezza. Con la difficoltà **Mista**, **Standard** può indicarlo per le domande ripetute e **Approfondito** anche per quelle nuove. **Rapido** non ne dà nessuno. Vedi [Quanto è certo un confronto](#how-sure-a-comparison-is).

Scegli prima del tuo primo snapshot. Un [nuovo controllo](#recheck) mantiene la dimensione e le domande ripetute, così i due si possono confrontare.

**I tuoi** pone invece le tue domande. Il riquadro apre un elenco:

- Tutti i benchmark della [tua libreria](#your-library), con la versione e il numero di domande. Se due avrebbero lo stesso aspetto, ognuno indica anche ciò che ha solo lui, per esempio l’autore o le condizioni. Scegline uno per usarlo.
- **Scrivi nuovo benchmark** porta alla pagina Benchmark. Vedi [Nuovo benchmark](#new-benchmark).
- **Scegli file…** prende un file di benchmark da qualsiasi cartella. Il suo nome finisce in `.modelshot-pack`. Così il benchmark non viene aggiunto alla tua libreria.

Il riquadro mostra poi il nome e il numero di domande, e una riga sotto dice **Per non usarlo più, scegli una delle dimensioni pronte.** Se le sue domande hanno più varianti, la riga dice anche questo. Vedi [Più varianti di una domanda](#several-versions-of-a-question). [Domande aggiuntive](#extra-tasks), [Difficoltà](#difficulty) e [Ricorda scelte](#save-defaults) valgono solo per le dimensioni pronte e scompaiono. **Rivedi domande** nel modulo mostra tutte le domande del file, per qualsiasi provider.

Modelshot legge il file quando lo scegli. Se poi modifichi il file, sceglilo di nuovo.

| Valore predefinito | Valori ammessi | Conservato da Ricorda scelte | Registrato nello snapshot |
| --- | --- | --- | --- |
| Rapido | Una dimensione pronta o un tuo benchmark | Solo una dimensione pronta | Sì |

Nel terminale, usa `modelshot snapshot --preset quick`, `standard` o `thorough`. `--pack NAME` usa un tuo benchmark.

### Impostazioni avanzate

Le impostazioni dietro questa riga hanno buoni valori predefiniti, quindi per un primo snapshot non ne serve nessuna. Aprila per aggiungere domande più lunghe, per porre ogni domanda più di una volta o per cambiare ciò che viene inviato con ogni domanda.

Quello che vedi dipende dal provider e dal benchmark:

| Opzione | Quando compare |
| --- | --- |
| [Domande aggiuntive](#extra-tasks), [Difficoltà](#difficulty) | Un nuovo snapshot con un benchmark integrato |
| [Prove per domanda](#attempts-per-task) | Un nuovo snapshot |
| [Seed](#seed) | Un nuovo snapshot, o un nuovo controllo come **Seed domande nuove**, a meno che le domande del benchmark siano fisse |
| [Indirizzo del server](#server-address) | Ollama e Server locale |
| [Profilo di impostazioni](#settings-profiles), [Max token di output](#output-token-cap), [Nuovi tentativi](#retries), [Timeout](#timeout), [Temperatura](#temperature), [Top p](#top-p), [Prompt di sistema](#system-prompt) | Provider cloud, Ollama e Server locale |
| [Sforzo di ragionamento](#reasoning-effort) | OpenAI, OpenRouter e Server locale |
| [Ricorda scelte](#save-defaults) | Un nuovo snapshot con un benchmark integrato |

Una pianificazione ripete le domande del suo snapshot di riferimento, quindi offre solo le impostazioni delle richieste. La riga manca quando non si applica nessuna di queste opzioni.

In un campo numerico, usa i pulsanti meno e più, fai clic per scrivere un valore, oppure trascina. Un campo di testo con il contorno rosso contiene un valore che non si può usare.

Una riga chiusa può nascondere un valore sbagliato. In quel caso il pulsante è grigio, e un messaggio rosso vicino dice che cosa non va, per esempio **La temperatura deve essere compresa tra 0 e 2.** Apri la riga per correggerlo.

Nel terminale non c’è nulla di nascosto. `modelshot snapshot --help` mostra tutte le impostazioni.

### Domande aggiuntive

Aggiunge domande più lunghe a un benchmark integrato. Ogni tipo ne aggiunge due, una che si ripete in ogni nuovo controllo e una che è diversa ogni volta.

- **Testo libero con criteri** chiede una breve spiegazione in base a un regolamento aziendale inventato e vale 3 punti. Deve valutarla una persona o un secondo modello. Fino ad allora mostra **In attesa della valutazione di una persona o di un giudice AI.** Vedi [Valuta una risposta](#review-an-answer).
- **Programma in Rust** chiede un programma completo nel linguaggio Rust e vale 31 punti. Modelshot lo valuta solo se permetti di eseguire il programma in un container. Vedi [Esecuzione del codice](#code-execution).
- **Patch su più file** mostra tre piccoli file in Rust con due errori e chiede le correzioni e i risultati. Vale 6 punti. Modelshot la valuta subito e non esegue nessun codice.

Una risposta senza valutazione rende lo snapshot **Incompleto** e lo tiene fuori dalla [cronologia dei punteggi](#score-history), anche se la valuti in seguito. Aggiungi le prime due solo se hai intenzione di valutarle.

Una domanda aggiuntiva valutata toglie anche l’intervallo di incertezza del punteggio delle domande nuove, perché non c’è una seconda domanda del suo tipo.

Con la difficoltà **Mista** sono tutte di livello 1 in **Rapido**, di livello 2 in **Standard** e di livello 3 in **Approfondito**. Una [difficoltà](#difficulty) fissa vale anche per loro.

Nell’elenco delle domande si chiamano **Spiegazione fondata sul testo**, **Rust con stdin** e **Correzione di un repository Rust**. Nel punteggio ognuna conta come una domanda, qualunque sia il numero dei suoi punti.

| Valore predefinito | Valori ammessi | Conservato da Ricorda scelte | Registrato nello snapshot |
| --- | --- | --- | --- |
| Tutte disattivate | Attivata o disattivata, per ciascuna | Sì | Sì |

Nel terminale, aggiungi `--code`, `--writing` o `--repository` a `modelshot snapshot`.

### Difficoltà

Stabilisce quanto sono difficili le domande di un benchmark integrato, da 1 a 3. I livelli più alti usano elenchi più lunghi, più regole e documenti più lunghi.

- **Mista** alterna i tre livelli. **Rapido** ha allora due domande di ogni livello tra quelle ripetute e due tra le altre. Lasciala se non hai un motivo per sceglierne un’altra.
- **1** è breve. Tutte le domande di **Rapido** insieme sono lunghe circa 1.400 token.
- **2** è una via di mezzo, con circa 5.900 token.
- **3** contiene testi lunghi in cui cercare. Tutte le domande di **Rapido** insieme sono lunghe circa 26.000 token, e una sola può averne 12.000. Richiede più tempo, costa di più con un provider a pagamento e deve stare in ciò che il tuo modello può leggere in una volta.

Scegli un livello fisso se con la difficoltà **Mista** un modello risolve tutto, o quasi nulla. Un punteggio che è sempre 100% o 0% non può mostrare un cambiamento.

I livelli sono gradini nel modo in cui sono costruite le domande. Nessuno ha misurato quanto siano difficili per le persone o per i modelli. Il livello 3 non è tre volte più difficile del livello 1.

Un [nuovo controllo](#recheck) mantiene la difficoltà. Gli snapshot con difficoltà diverse non si possono confrontare.

| Valore predefinito | Valori ammessi | Conservato da Ricorda scelte | Registrato nello snapshot |
| --- | --- | --- | --- |
| Mista | Mista, 1, 2 o 3 | No | Sì |

Nel terminale, usa `modelshot snapshot --difficulty 2`.

### Prove per domanda

Quante volte il modello risponde a ogni domanda in un’esecuzione. Più prove mostrano se dà ogni volta la stessa risposta.

Un modello può rispondere in modo diverso due volte alla stessa domanda. Con una sola prova non puoi distinguere un errore stabile da uno dovuto alla sfortuna. Con più prove, il punteggio di una domanda è la media delle sue prove valutate, e i risultati mostrano lo scarto all’interno di una domanda. Vedi [Punteggi per abilità](#scores-by-skill).

Il numero moltiplica le richieste, il tempo e l’eventuale costo. **Rapido** con 3 prove invia 36 richieste invece di 12. Il pannello dice allora **3 prove per domanda, 36 in totale.**

Ogni prova è una richiesta separata. Il modello non vede le sue risposte precedenti.

Per un primo sguardo basta una prova. È anche l’unica impostazione con cui un confronto mostra il test esatto. Un nuovo controllo mantiene il numero, perché gli snapshot con numeri diversi non si possono confrontare.

| Valore predefinito | Valori ammessi | Conservato da Ricorda scelte | Registrato nello snapshot |
| --- | --- | --- | --- |
| 1 | Da 1 a 10 | Sì | Sì |

Nel terminale, usa `modelshot snapshot --repeats 3`.

### Seed

Un numero che decide quali domande vengono generate. Lo stesso numero dà di nuovo le stesse domande, e un altro numero ne dà di diverse.

Lascia vuoto il campo. Mostra allora **Automatico**, e come seed vengono usate la data e l’ora attuali.

Scrivi un numero se qualcun altro deve ricevere esattamente le tue domande, o se vuoi provare due modelli con le stesse. Per esempio, `42` dà sempre le stesse domande a parità di dimensione, domande aggiuntive e difficoltà, finché la versione del generatore di domande è la stessa.

Il seed non arriva mai al modello e non fa sì che le risposte si ripetano.

In un nuovo controllo il campo si chiama **Seed domande nuove**. Sceglie solo le domande nuove, perché quelle ripetute restano come sono. Se il tuo numero ripeterebbe una domanda precedente, Modelshot ne prende un altro. Un messaggio che comincia con **Il seed** indica il tuo numero e quello che è stato usato.

Un tuo benchmark le cui domande hanno una sola variante non ha un seed. Lo snapshot mostra i suoi seed in [Modello e configurazione](#model-and-configuration).

Se il testo non si può usare, il campo prende un contorno rosso e il pannello mostra **Il seed deve essere un numero intero da 0 a 18446744073709551615.** Correggi il numero o svuota il campo.

| Valore predefinito | Valori ammessi | Conservato da Ricorda scelte | Registrato nello snapshot |
| --- | --- | --- | --- |
| Automatico | Vuoto, o un numero intero da 0 a 18446744073709551615 | No | Sì |

Nel terminale, usa `modelshot snapshot --seed 42`.

### Profili di impostazioni

Un profilo conserva sotto un nome una serie di limiti e di impostazioni di generazione. Con una sola scelta interroghi di nuovo qualsiasi modello con le stesse impostazioni, senza inserire ogni valore a mano.

Un profilo contiene questi valori:

- [Max token di output](#output-token-cap), [Max richieste](#max-requests), [Nuovi tentativi](#retries) e [Timeout](#timeout)
- [Temperatura](#temperature), [Top p](#top-p) e [Sforzo di ragionamento](#reasoning-effort)
- un [prompt di sistema](#system-prompt), se ne includi uno

Non contiene il modello, l’indirizzo del server, il benchmark, le prove, il seed, la soglia di spesa, una chiave né alcuna autorizzazione.

Per crearne uno, imposta i valori nel modulo e scegli **Salva come profilo…** in **Impostazioni avanzate**. La finestra si apre con i valori del modulo. Inserisci un **Nome del profilo** di al massimo 80 caratteri, verifica i valori e scegli **Salva profilo**. Un campo che svuoti mantiene il valore predefinito che mostra. **Includi un prompt di sistema** all’inizio è disattivato. Se lo attivi, il testo viene inviato con ogni richiesta che usa il profilo e salvato in ogni snapshot, quindi non inserirvi mai una chiave.

Per usarne uno, sceglilo nell’elenco **Profilo di impostazioni**. Imposta tutti i valori del profilo, e ciò che il profilo non contiene torna al valore predefinito. Ci sono due eccezioni. Un prompt di sistema che hai scritto resta, a meno che il profilo ne abbia uno proprio, e resta anche [Arresta dopo costo comunicato (USD)](#stop-after-reported-usd). Il tuo consenso viene rimosso, e non viene inviato nulla.

L’elenco indica che cosa c’è nel modulo:

- **Impostazioni predefinite** significa che tutti i valori sono quelli predefiniti. Sceglilo per tornare a quelli.
- **Le tue impostazioni** significa che hai cambiato dei valori senza un profilo.
- Un nome indica quel profilo. Se poi cambi un valore, il nome è seguito da **modificato**.

Le righe sotto l’elenco dicono che cosa comporta la scelta, per esempio **Esecuzione incompleta: pone al massimo 5 delle 12 domande e prove previste.** oppure **Anthropic non accetta lo sforzo di ragionamento, quindi è escluso.** Leggile, perché un profilo può anche togliere o aumentare un limite che avevi impostato.

**Gestisci…** apre la finestra **Profili di impostazioni**. Ci arrivi anche dalla [ricerca](#find-anything). **Nuovo profilo** ne inizia uno con i campi vuoti. Seleziona un profilo per vederne i valori. **Usa questo profilo** li mette nel modulo, e **Modifica**, **Duplica** ed **Elimina** fanno quello che dicono. **Annulla rimozione** fa tornare un profilo eliminato finché non fai qualcos’altro o non chiudi la finestra. Se modifichi un profilo in uso, il modulo si adegua.

Puoi conservare fino a 200 profili. Sono nel file `saved.json` della tua [cartella dei dati](#data-folder), come testo leggibile. La riga di comando usa gli stessi. [Ricorda scelte](#save-defaults) non ricorda quale profilo hai usato. **Simulazione** e **Importazione manuale** non inviano richieste, quindi lì un profilo non cambia nulla.

Nel terminale, `modelshot saved profile list` li mostra, e `modelshot snapshot --saved-profile NAME` ne usa uno.

### Indirizzo del server

Dice a Modelshot dove è in ascolto il tuo server di modelli locale. Ti serve solo se il server non usa il suo indirizzo abituale su questo computer.

Il campo **Indirizzo del server su questo computer** compare per **Ollama** e **Server locale**. Lascialo vuoto se l’indirizzo grigio al suo interno è giusto:

- `http://127.0.0.1:11434` per Ollama
- `http://127.0.0.1:8080` per Server locale

Il numero alla fine è la porta, simile al numero civico di una casa. Di solito il server indica la sua porta quando si avvia. Se il tuo dice 1234, scrivi `http://127.0.0.1:1234`.

Sono ammesse tre forme. Sostituisci `PORT` con un numero da 1 a 65535:

- `http://127.0.0.1:PORT`
- `http://localhost:PORT`
- `http://[::1]:PORT`

Ometti qualsiasi percorso, come `/v1`, e la barra finale. Modelshot aggiunge il resto. Un indirizzo su un altro computer o su Internet viene rifiutato, e così anche `https`. In quel caso un messaggio che comincia con **L’indirizzo del server deve essere http://** mostra un esempio di indirizzo giusto.

Per verificare l’indirizzo, scegli **Carica modelli**. Se compare un elenco, il server risponde. Vedi [Modelli di un provider](#models-of-a-provider).

L’indirizzo appartiene al suo provider. Se scegli un altro provider, lascia il modulo e ricompare quando torni.

| Valore predefinito | Valori ammessi | Conservato da Ricorda scelte | Registrato nello snapshot |
| --- | --- | --- | --- |
| L’indirizzo abituale | Un indirizzo su questo computer | Sì | Solo se ne scrivi uno |

Nel terminale, usa `modelshot snapshot --endpoint URL`.

### Max token di output

La lunghezza massima della risposta che il modello può dare a una domanda, contata in token. Limita quanto può costare ogni risposta e tronca una risposta che si dilunga troppo.

Un token è una parola o un pezzo di parola. In inglese corrisponde a circa quattro lettere, quindi 512 token sono circa 2.000 lettere. La maggior parte delle risposte qui è molto più breve.

Una risposta che raggiunge il limite riceve lo stato **Troncata**. Modelshot conserva il testo ma non lo valuta.

Aumenta il limite se vedi quello stato. Succede spesso con i modelli che ragionano prima di rispondere, perché molti provider contano come output il ragionamento nascosto. Un modello così può consumare tutto il limite e non restituire nessun testo. In quel caso prova con 4.096.

Un limite più alto aumenta anche il costo massimo che un’esecuzione può avere. La pagina di verifica mostra il limite moltiplicato per il numero di richieste come **token di output al massimo**.

I pulsanti cambiano il valore a passi di 128.

| Valore predefinito | Valori ammessi | Conservato da Ricorda scelte | Registrato nello snapshot |
| --- | --- | --- | --- |
| 512 | Da 1 a 32.768 | Sì | Sì |

Nel terminale, usa `modelshot snapshot --max-output-tokens 2048`.

### Nuovi tentativi

Quante volte Modelshot può porre di nuovo la stessa domanda dopo un errore temporaneo. Non ripete mai una domanda perché la risposta era sbagliata.

Un nuovo tentativo segue una connessione persa, un timeout, una risposta che segnala troppe richieste o un errore interno del server. Il primo aspetta mezzo secondo, il secondo un secondo e il terzo due secondi. Se il provider chiede una pausa più lunga, Modelshot aspetta quel tempo. Una pausa di oltre 30 secondi, o più lunga del tuo [timeout](#timeout), termina invece l’esecuzione.

Usa 1 o 2 per una connessione o un provider che ogni tanto non funziona. Lascia 0 se preferisci una risposta mancante a una seconda richiesta. Il risultato mostra quanti nuovi tentativi sono stati fatti.

> Una richiesta non riuscita può comunque essere addebitata, e così anche ogni nuovo tentativo.

Anche i nuovi tentativi contano per [Max richieste](#max-requests).

Dopo tre errori identici di seguito, contando tutte le domande, l’esecuzione si arresta e le altre risposte ricevono lo stato **Non inviata**. Contano anche i nuovi tentativi. Una risposta non valida, rifiutata o troncata non conta. Con 2 o 3 nuovi tentativi, una sola domanda che continua a fallire allo stesso modo termina l’esecuzione.

Un valore in [Arresta dopo costo comunicato (USD)](#stop-after-reported-usd) disattiva i nuovi tentativi.

| Valore predefinito | Valori ammessi | Conservato da Ricorda scelte | Registrato nello snapshot |
| --- | --- | --- | --- |
| 0 | Da 0 a 3 | No | Sì |

Nel terminale, usa `modelshot snapshot --retries 2`.

### Timeout

Quanti secondi Modelshot aspetta una risposta. Una risposta che impiega più tempo va persa e conta come mancante, non come sbagliata.

Il campo si chiama **Timeout (s)**. Modelshot chiede l’intera risposta in un unico blocco, quindi di solito i dati cominciano ad arrivare solo quando la risposta è completa. Se allo scadere del tempo non ha cominciato ad arrivare nulla, o se i dati cominciano ad arrivare e poi si interrompono per lo stesso tempo, lo stato è **Timeout**. Anche un provider può segnalare un proprio timeout.

Aumentalo per un modello locale lento, o per un modello che ragiona a lungo prima di rispondere. Se diverse risposte hanno lo stato **Timeout**, prova con 300. Un modello sul tuo computer può aver bisogno di più tempo anche per la prima domanda, mentre viene caricato.

Con un timeout lungo, un’esecuzione con una connessione caduta dura di più. Dopo tre timeout di seguito l’esecuzione si arresta.

Un provider può completare e addebitare una risposta che non aspetti più.

I pulsanti cambiano il valore a passi di 10.

| Valore predefinito | Valori ammessi | Conservato da Ricorda scelte | Registrato nello snapshot |
| --- | --- | --- | --- |
| 90 | Da 1 a 900 secondi | No | Sì |

Nel terminale, usa `modelshot snapshot --timeout-seconds 180`.

### Temperatura

Regola quanto un modello varia le parole. Con valori bassi le risposte alla stessa domanda sono più simili tra loro, e con valori alti sono più varie.

Lascia vuoto il campo. Mostra allora **Predefinito**, Modelshot non invia nessuna temperatura e decide il provider. È la scelta giusta se vuoi vedere il modello come lo usa la maggior parte delle persone.

Scrivi `0` se vuoi che le risposte varino il meno possibile per quel modello. Non è una garanzia. Molti modelli possono rispondere in modo diverso anche con 0.

Alcuni modelli rifiutano una temperatura. In quel caso le richieste non riescono e lo stato è **Errore del provider**. Modelshot non cambia mai il valore di sua iniziativa per evitarlo. Svuota il campo e ripeti l’esecuzione.

Mantieni lo stesso valore per gli snapshot che vuoi confrontare. Un cambio di temperatura può cambiare il punteggio senza che sia cambiato nulla nel modello.

Per i decimali usa un punto, come in `0.7`. Un valore che non si può usare mostra uno di questi messaggi:

- **La temperatura deve essere un numero da 0 a 2.**
- **La temperatura deve essere compresa tra 0 e 2.**
- **Anthropic accetta una temperatura compresa tra 0 e 1.**

| Valore predefinito | Valori ammessi | Conservato da Ricorda scelte | Registrato nello snapshot |
| --- | --- | --- | --- |
| Predefinito, non inviato | Da 0 a 2, con Anthropic da 0 a 1 | No | Sì |

Nel terminale, usa `modelshot snapshot --temperature 0`.

### Top p

Limita un modello alle sue parole più probabili. Un valore basso esclude le parole insolite, e 1 le permette tutte.

A ogni passo un modello ha un elenco di possibili parole successive, ognuna con una probabilità. Con `0.9`, sceglie solo tra le parole più probabili che insieme arrivano al 90%.

Lascia vuoto il campo. Mostra allora **Predefinito**, Modelshot non invia nessun valore e decide il provider.

Se vuoi influire su quanto variano le risposte, cambia la [temperatura](#temperature) o questo valore, ma non entrambi. Altrimenti non puoi sapere quale dei due ha avuto effetto. Alcuni modelli rifiutano uno dei due, o tutti e due insieme, e in quel caso le richieste non riescono.

Mantieni lo stesso valore per gli snapshot che vuoi confrontare.

Per i decimali usa un punto. Qualsiasi altra cosa mostra **Top p deve essere un numero da 0 a 1.** oppure **Il valore top p deve essere compreso tra 0 e 1.**

| Valore predefinito | Valori ammessi | Conservato da Ricorda scelte | Registrato nello snapshot |
| --- | --- | --- | --- |
| Predefinito, non inviato | Da 0 a 1 | No | Sì |

Nel terminale, usa `modelshot snapshot --top-p 0.9`.

### Sforzo di ragionamento

Dice ad alcuni modelli quanto a lungo riflettere prima di rispondere. Uno sforzo maggiore può risolvere domande più difficili, ma richiede più tempo e di solito consuma più token a pagamento.

Il campo compare solo per **OpenAI**, **OpenRouter** e **Server locale**. Per gli altri provider Modelshot non invia nessuno sforzo, anche se nel modulo c’è ancora un valore di prima o se un [profilo di impostazioni](#settings-profiles) ne contiene uno.

- **Predefinito** non invia nulla, e decide il provider.
- **minimal**, **low**, **medium**, **high** e **xhigh** chiedono una riflessione via via maggiore.

Non tutti i modelli conoscono questa impostazione, e non tutti conoscono tutte e cinque le parole. Se il tuo non le conosce, il provider può rifiutare la richiesta o ignorare l’impostazione. Modelshot non può sapere se è stata ignorata.

La riflessione nascosta può contare per il [limite di token di output](#output-token-cap). Se scegli uno sforzo maggiore e lo stato di alcune risposte diventa **Troncata**, aumenta quel limite. Se diventa **Timeout**, aumenta il [timeout](#timeout).

Due snapshot con uno sforzo diverso mostrano l’effetto dell’impostazione insieme a un eventuale cambiamento del modello. Se vuoi seguire un modello, mantienilo uguale.

| Valore predefinito | Valori ammessi | Conservato da Ricorda scelte | Registrato nello snapshot |
| --- | --- | --- | --- |
| Predefinito, non inviato | Predefinito o uno dei cinque livelli | No | Sì |

Nel terminale, usa `modelshot snapshot --reasoning-effort low`.

### Prompt di sistema

Un’istruzione che il modello riceve prima di ogni domanda, per esempio un ruolo o una regola. Ti permette di provare un modello nel modo in cui lo usi nel tuo lavoro.

Lascialo vuoto per provare il modello così com’è. Compilalo se la tua applicazione invia sempre la stessa istruzione e vuoi sapere come se la cava il modello con quella.

Un’istruzione può abbassare i punteggi senza che il modello ne abbia colpa. Le domande chiedono forme precise, per esempio solo un numero. Se il tuo testo dice “spiega sempre la tua risposta”, risposte corrette possono non avere la forma richiesta.

Il testo parte con ogni domanda e ogni volta si aggiunge ai token di input. Un’istruzione di 400 lettere aggiunge circa 100 token a ogni richiesta.

> Il testo completo viene salvato in ogni snapshot, leggibile da chiunque riceva il file. Non inserirvi password, chiavi o dati privati.

La pagina di verifica lo mostra di nuovo in **Prompt di sistema incluso**.

Un prompt di sistema va solo al provider per cui l’hai scritto. Se scegli un altro provider, il testo lascia il modulo, e una riga dice, per esempio, **Il prompt di sistema era per Anthropic. A OpenAI non viene inviato.** Scegli **Invialo anche qui** se l’altro provider può riceverlo. Se torni al primo provider, ritrovi il testo.

Per conservare un prompt di sistema per le prossime esecuzioni, includilo in un [profilo di impostazioni](#settings-profiles).

Un testo troppo lungo mostra **Il prompt di sistema supera 16 KiB.**

| Valore predefinito | Valori ammessi | Conservato da Ricorda scelte | Registrato nello snapshot |
| --- | --- | --- | --- |
| Vuoto | Fino a 16 KiB, circa 16.000 lettere | No | Sì |

Nel terminale, usa `modelshot snapshot --system TEXT`, oppure `--system-file FILE` per un testo più lungo.

### Ricorda scelte

Ricorda le scelte principali di questo modulo, così un nuovo snapshot parte da quelle la prossima volta che apri Modelshot. Non salva mai chiavi né autorizzazioni.

| Ricordato | Non ricordato |
| --- | --- |
| Provider e ID del modello | Difficoltà e seed |
| Dimensione del benchmark e domande aggiuntive | Nuovi tentativi e timeout |
| Prove per domanda | Temperatura, top p e sforzo di ragionamento |
| Max token di output | Prompt di sistema e profilo di impostazioni scelto |
| Indirizzo del server, per un server locale | Max richieste e soglia di spesa |

Dopo che l’hai scelto, un messaggio conferma: **Salvati modello, indirizzo del server, benchmark, domande aggiuntive, prove e limite di token. Le chiavi e le autorizzazioni non vengono mai salvate.**

L’ID del modello non deve essere vuoto. Altrimenti vedi **Inserisci il nome di un modello prima di salvare queste impostazioni predefinite.** e non viene salvato nulla.

Per conservare più modelli, o impostazioni come la temperatura, usa [Modelli salvati](#saved-models) e [Profili di impostazioni](#settings-profiles). Una chiave API viene conservata solo con la sua casella. Vedi [Ricorda una chiave](#remember-a-key).

Le scelte finiscono nel file `preferences.json` della tua [cartella dei dati](#data-folder). La riga di comando usa lo stesso file.

Il pulsante è in fondo a **Impostazioni avanzate**. Non c’è quando usi un tuo benchmark, in un nuovo controllo o in una pianificazione, e finché il file delle preferenze è danneggiato. Vedi [Preferenze danneggiate](#damaged-preferences).

Nel terminale, `modelshot config --provider PROVIDER --model MODEL` le salva, e `modelshot config` le mostra.

### Domande di un’esecuzione

Un benchmark integrato verifica sei abilità, e ogni domanda ha una sola risposta nota. Metà delle domande si ripete a ogni nuovo controllo, metà è nuova ogni volta, e puoi leggerle tutte prima di cominciare.

Quelle che si ripetono si chiamano **Ripetute**. Restano uguali parola per parola, quindi ogni risposta si può confrontare con quella precedente. Le altre si chiamano **Nuove**. Mostrano se un risultato vale anche per domande che non erano nello snapshot precedente. Il pannello accanto al modulo le disegna come caselle piene e vuote.

Le sei abilità si alternano:

- **Iteratori in Rust** chiede che cosa stampano poche righe di un programma.
- **Ragionamento sui numeri interi** chiede un calcolo. Al livello 3 si chiama **Flusso di magazzino** e segue le scorte di un magazzino per otto giorni.
- **Precedenze** chiede l’ordine di alcune lettere in base a degli indizi.
- **Vincoli JSON** chiede di filtrare e ordinare un elenco e di restituirlo in una forma esatta.
- **Ricerca in due passaggi** chiede di trovare un valore in un testo lungo, passando per una seconda tabella.
- **Regolamento immaginario** chiede di applicare a un caso delle regole inventate.

I numeri, i testi e le regole vengono generati, quindi conoscere fatti sul mondo non aiuta.

Prima vengono tutte le domande ripetute, poi tutte quelle nuove. Modelshot invia una domanda alla volta e aspetta la risposta. Ogni richiesta contiene una sola domanda. Il modello non vede le altre domande né le sue risposte precedenti.

**Rivedi domande** apre l’elenco. Per un provider cloud o un server locale con un benchmark integrato si trova nella pagina di verifica, dentro **Dettagli della richiesta e domande**. La prima riga riassume il piano, per esempio **12 domande · livelli di difficoltà 1/2/3 · 6 ripetute (2/2/2) · 6 nuove (2/2/2) · 12 prove previste**. I numeri tra parentesi contano le domande dei livelli 1, 2 e 3.

Sotto c’è ogni domanda con il suo nome, come `replay-001`, la sua abilità e il testo completo. **Mostra tutto il testo**, o un pulsante che indica il numero di righe, ne apre una lunga, e **Mostra meno** la chiude. Quello che vedi è esattamente quello che verrà chiesto. Se cambi il modulo, le domande possono cambiare. Le risposte attese non vengono mostrate.

Per una pianificazione l’elenco si chiama **Dettagli del benchmark**. Dice **Le domande ripetute restano uguali. Le domande nuove vengono scelte al momento dell’esecuzione.** Con un benchmark integrato mostra solo le domande ripetute. Con un tuo benchmark mostra tutte le varianti che un’esecuzione può porre.

Le domande di un tuo benchmark sono quelle contenute nel suo file. Vedi [Più varianti di una domanda](#several-versions-of-a-question).

Nel terminale, `modelshot snapshot --dry-run --show-questions` le stampa e non invia nulla.

### Dove vanno i prompt

Mostra chi riceve le tue domande, prima che venga inviato qualcosa. Un prompt è il testo inviato a un modello. La risposta dipende solo dal provider che scegli.

Il modulo divide i provider in due gruppi. Quelli in **Cloud** sono servizi online e ognuno **può addebitare costi sul tuo account**. Quelli in **Su questo computer** non richiedono una chiave API. Il pannello accanto al modulo lo indica poi per la tua scelta:

| Che cosa dice il pannello | Provider | Chi riceve le domande |
| --- | --- | --- |
| **Restano su questo computer** | Simulazione | Nessuno. Le risposte sono prestabilite. Non viene inviato né addebitato nulla. |
| **Le risposte le raccogli tu** | Importazione manuale | Chiunque a cui tu le dia. Modelshot non invia nulla. Quello che incolli in una chat va al servizio che la gestisce. |
| **Vanno a un server su questo computer** | Ollama, Server locale | Solo quel server. Potrebbe inoltrare il testo su Internet, per esempio se offre modelli cloud. Modelshot non può vederlo, quindi usa un server di cui ti fidi. |
| **Vanno a Anthropic**, o il nome di un altro provider cloud | Cloud | Quell’azienda, tramite una connessione cifrata al suo indirizzo fisso. OpenRouter inoltra le domande a un altro host. |

Ogni richiesta a un modello contiene:

- l’ID del modello e il testo di una domanda
- il tuo [prompt di sistema](#system-prompt), se ne hai inserito uno
- il limite di token di output, e temperatura, top p o sforzo di ragionamento se li hai impostati
- la tua [chiave API](#api-key), solo per i provider cloud e solo per il provider a cui appartiene

Le risposte attese, le regole di valutazione, i test nascosti e i seed non vengono mai inviati al modello che stai provando. Se più tardi avvii un [giudice AI](#ai-judge), quel secondo modello riceve una risposta a testo libero con la sua domanda, la risposta attesa e le regole. Nessun server di Modelshot riceve le domande, le risposte o le chiavi di un’esecuzione.

Altre richieste non contengono domande:

- **Carica modelli** chiede a un provider o a un server locale l’elenco dei suoi modelli. A un provider cloud invia la tua chiave. Vedi [Modelli di un provider](#models-of-a-provider).
- Per **OpenRouter**, Modelshot può chiedere una seconda volta il costo di una richiesta.
- Per **Ollama**, chiede l’elenco dei modelli installati prima e dopo una domanda.
- Il [Marketplace](#marketplace-page) carica il suo elenco pubblico, e un benchmark quando lì lo leggi o lo scarichi. Nessuna chiave parte con queste richieste.
- Con un [account nel marketplace](#marketplace-account), quello che pubblichi, voti, scrivi o segnali va lì quando premi il pulsante che lo invia. Un benchmark pubblicato è pubblico con tutte le sue domande e risposte.

Nel terminale, aggiungi `--dry-run` a `modelshot snapshot` e leggi la riga che comincia con `Goes to`. Non viene inviato nulla.

### Esecuzione del codice

Permette a Modelshot di eseguire i programmi scritti dal modello, dentro un container chiuso, così da poterli valutare. Senza questa autorizzazione, i programmi vengono salvati senza una valutazione.

Solo la domanda aggiuntiva **Programma in Rust** chiede programmi di questo tipo. Vedi [Domande aggiuntive](#extra-tasks). La casella sta accanto al modulo per **Simulazione**, se il benchmark contiene quella domanda, e sempre per **Importazione manuale**, perché un foglio risposte può contenere programmi così. Per gli altri provider, e per ogni pianificazione, è nella pagina di verifica se il benchmark contiene quella domanda.

La casella **Esegui i programmi in Rust solo con limiti Docker verificati** è vuota a ogni avvio. Si svuota di nuovo quando lasci la pagina, quando cambi un limite o la chiave, o quando avvii un’esecuzione. Non viene mai salvata.

Un programma scritto da un modello può contenere qualsiasi cosa, quindi Modelshot non ne esegue mai uno direttamente sul tuo computer. Serve Docker, un programma separato che esegue software in container isolati dai tuoi file. Per prepararlo:

1. Installa Docker su questo computer, con i container Linux. Un Docker su un altro computer viene rifiutato.
2. Scarica l’unica immagine che Modelshot accetta. Un’immagine è il contenuto già pronto di un container. Modelshot non la scarica mai da solo.
3. Verifica il risultato con `modelshot sandbox`. Il comando indica l’immagine e poi dice `Docker prerequisites available`, oppure `sandbox unavailable` con un elenco di ciò che serve.

```sh
digest=996ea1f6b13cbc7c6af06cca5e109a178aadc9717bfcd58ca64240f9bbc15e7c
docker pull rust@sha256:$digest
modelshot sandbox
```

Queste righe sono per un terminale in Linux o macOS. In Windows, scrivi il numero lungo subito dopo `sha256:`.

Ogni programma ha il proprio container, senza rete e senza accesso ai tuoi file. Può usare un processore, 768 MiB di memoria, 15 secondi per la compilazione e 3 secondi per l’esecuzione.

- Un programma che non si compila, o che si ferma con un errore, non ottiene punti.
- Un programma che impiega troppo tempo non riceve una valutazione. La risposta mostra **Tempo massimo della sandbox superato. Nessun punteggio di correttezza.**
- Se la casella era vuota, il programma viene salvato senza una valutazione. La risposta mostra **In questa esecuzione non era consentito eseguire codice, quindi questo programma è stato salvato ma non eseguito.**
- Anche se Docker non era pronto non c’è una valutazione. La risposta mostra **Non era disponibile una sandbox sicura, quindi questo programma non è stato eseguito. La diagnostica indica che cosa serve.**

**Test e diagnostica** sotto la risposta contiene i dettagli. Se Docker non era pronto, elenca ciò che serve a Modelshot. Per un programma che è stato eseguito, contiene tutti i test. In quel caso Modelshot esegue il programma ancora una volta con input piccoli, per trovare un esempio semplice di un errore. Questo non cambia il punteggio.

Decidi prima dell’esecuzione. Un programma salvato senza essere stato eseguito non si può eseguire in seguito. Solo una persona può ancora valutarlo. Vedi [Valuta una risposta](#review-an-answer).

> Un container non è una barriera perfetta. Condivide il nucleo del sistema con gli altri programmi, e nessuno ha certificato questa protezione in modo indipendente. Se hai dubbi, lascia vuota la casella.

Nel terminale, `modelshot sandbox` dice se qui si possono eseguire programmi, e `modelshot snapshot --execute-code` li esegue per un solo snapshot.

### Importazione manuale

Per le risposte che raccogli tu, per esempio da una chat o da un programma che Modelshot non può raggiungere. Modelshot scrive le domande in un file, tu inserisci le risposte e lui le valuta.

1. Scegli **Importazione manuale** e un benchmark. **Rapido** significa 12 risposte da raccogliere.
2. Scegli **Prepara foglio risposte…** e salva il file. La finestra di dialogo parte dalla cartella `exports` e propone il nome `answers.json`. Accanto compare un secondo file, `answers.json.private.json`.
3. Apri `answers.json` in un editor di testo. Dai al modello un `prompt` alla volta, meglio se ognuno in una nuova chat, così le risposte precedenti non aiutano.
4. Metti ogni risposta al posto di `null`, tra virgolette doppie. Salva il file.
5. Torna al modulo, scegli **Importazione manuale**, inserisci un **Nome del modello** e scegli **Importa risposte…**. Seleziona `answers.json`.

Una voce compilata si presenta così:

```json
{
  "task": "replay-001",
  "attempt": 1,
  "prompt": "The question, already filled in",
  "answer": "First line\nSecond \"quoted\" line"
}
```

Scrivi un a capo come `\n`, le virgolette doppie come `\"` e una barra inversa come `\\`. Lascia `null` dove non hai una risposta. Riceve lo stato **Mancante** e nessuna valutazione. Le virgolette vuote contano come una risposta e vengono valutate come sbagliate.

Non cambiare nient’altro nel file, né l’ordine né le domande. Una risposta può essere lunga fino a 32 KiB.

> Il file che finisce in `.private.json` contiene le risposte attese. Tienilo nella stessa cartella del foglio, e non darlo mai al modello né a chi risponde.

Le domande provengono da questi due file, non da ciò che mostra il modulo al momento dell’importazione. Se il foglio contiene un programma da valutare, spunta la casella corrispondente prima dell’importazione. Vedi [Esecuzione del codice](#code-execution).

Messaggi che puoi vedere:

- **Foglio risposte salvato. Tieni il file abbinato .private.json su questo computer e condividi solo i singoli prompt.** Il foglio è pronto.
- **esiste già. Scegli un nuovo nome per conservare l’originale.** Non è stato scritto nulla.
- **ha una domanda, un prompt o una prova che non corrispondono, oppure una risposta di oltre 32 KiB.** L’inizio della frase indica la voce da correggere.
- **JSON non valido o tipo di campo imprevisto** e un numero di riga indicano un errore di scrittura, spesso una virgoletta doppia mancante o un a capo che non è scritto come `\n`.
- **Serve il file** e un nome che finisce in `.private.json` significano che il secondo file non è nella stessa cartella del foglio.
- **il file privato nella stessa cartella non sono abbinati** significa che i due file provengono da fogli diversi. Usa i due che sono stati salvati insieme.
- **il numero di voci è 11 invece di 12** significa che una voce è stata rimossa o aggiunta.

Modelshot non può controllare chi ha dato le risposte. Per ripetere uno snapshot di questo tipo, scegli **Ricontrolla** e prepara lì un foglio. Una pianificazione non può farlo.

Nel terminale, `modelshot prepare --out FILE` scrive il foglio, e `modelshot import FILE --model NAME` lo legge.

## Verifica ed esegui

### Verifica prima dell’invio

L’ultima pagina prima di un’esecuzione. Mostra quante richieste e quanti token può usare al massimo l’esecuzione. Nessuna domanda lascia questo computer finché non scegli il pulsante in questa pagina.

Ci arrivi con **Rivedi snapshot** o **Rivedi pianificazione**. La pagina compare per i provider cloud e i server locali, e per ogni pianificazione. Un singolo snapshot di una simulazione parte senza questa pagina, e così anche l’[Importazione manuale](#manual-import). In alto c’è la nota **Ancora nessuna domanda inviata**. **Indietro** torna al modulo con tutto quello che avevi inserito.

Sotto il modello e il suo provider ci sono tre quantità. Ecco che cosa dicono con **Rapido**:

- **12 richieste al massimo** è il numero di domande moltiplicato per le prove. Ogni nuovo tentativo che permetti aggiunge ancora lo stesso numero, quindi con 1 nuovo tentativo sono 24. [Max richieste](#max-requests) può ridurlo.
- **6.144 token di output al massimo** è quel numero moltiplicato per il [limite di token di output](#output-token-cap). La maggior parte delle risposte è molto più breve.
- **token di input** è una stima di ciò che viene inviato, con il tuo prompt di sistema e tutti i nuovi tentativi possibili. Conta come un token quattro byte di testo, circa quattro lettere inglesi. Il numero reale può essere diverso, soprattutto per il codice e per altre lingue. Un limite di richieste non riduce questo numero.

Una pianificazione mostra il numero di esecuzioni, le richieste di tutte le esecuzioni insieme e i token di output di una sola esecuzione. L’input stimato di un’esecuzione è in **Dettagli della richiesta e domande**. Una pianificazione simulata mostra **0 richieste**, perché non viene inviato nulla.

Modelshot non mostra nessun prezzo, perché non conosce i prezzi di un provider. Per una stima approssimativa del costo massimo, cerca presso il provider i prezzi dell’input e dell’output. Moltiplica ogni quantità di token per il suo prezzo e somma i due risultati. Per una pianificazione, moltiplica la somma per il numero di esecuzioni.

Il resto della pagina:

- **Destinazione** è l’indirizzo di un server locale.
- **Limiti** contiene [Max richieste](#max-requests) e, per OpenRouter, [Arresta dopo costo comunicato (USD)](#stop-after-reported-usd). Qui puoi cambiarli entrambi.
- **Prompt di sistema incluso** mostra per intero la tua istruzione. La riga c’è solo se ne hai scritta una.
- **Dettagli della richiesta e domande** mostra le impostazioni e tutte le domande. Vedi [Dettagli della richiesta](#request-details).

Il pannello accanto dipende dal provider:

- **Autorizza** è per i provider cloud. Chiede la tua chiave e il tuo consenso. Vedi [Autorizza un’esecuzione](#authorize-a-run).
- **Tutto pronto** è per i server locali e le simulazioni. Dice dove vanno le domande. Per un server locale dice anche **Spesa esatta non disponibile.** Modelshot non può vedere se quel server inoltra le domande a un servizio a pagamento.
- **Esecuzione del codice** compare se il benchmark contiene programmi. Vedi [Esecuzione del codice](#code-execution).

**Crea snapshot** avvia l’esecuzione, e **Avvia pianificazione** avvia una pianificazione. Se un riquadro rosso spiega un problema, il pannello dice **Correggi il problema accanto a questo pannello per continuare.** Correggi il limite in questa pagina, oppure scegli **Indietro** e correggi il modulo.

Nel terminale, aggiungi `--dry-run` a `modelshot snapshot`, `modelshot recheck` o `modelshot watch`. Stampa la verifica e non invia nulla.

### Max richieste

Il numero massimo di richieste che una singola esecuzione può inviare. Quando viene raggiunto, l’esecuzione termina. Non limita la spesa, perché ogni richiesta può avere un costo diverso.

Il campo si trova nella pagina di verifica, in **Limiti**. Lascialo vuoto per porre tutte le domande. Mostra allora **Piano completo**.

Per una prima prova scrivi un numero piccolo. Con `2`, Modelshot invia due richieste, e così scopri se la chiave, il modello e le impostazioni funzionano. Le altre domande hanno lo stato **Limite raggiunto**, e lo snapshot riceve l’etichetta **Incompleto**.

Se il numero è troppo piccolo per tutto il piano, un riquadro rosso dice fin dove arriva, per esempio **INCOMPLETO · Al massimo 2/12 domande (2 ripetute + 0 nuove), 2/12 prove. I nuovi tentativi consumano richieste. Un limite di richieste non limita il costo.** Puoi comunque avviare. Le domande ripetute, che tornano in ogni nuovo controllo, vengono poste per prime.

Ogni [nuovo tentativo](#retries) conta come una richiesta, quindi un’esecuzione può raggiungere il limite anche senza quel riquadro. In una pianificazione il numero vale per ciascuna esecuzione e non per tutte le esecuzioni insieme.

Un nuovo controllo e una pianificazione partono dal numero dello snapshot che ripetono. Perciò, dopo una prova, svuota il campo. Anche un [profilo di impostazioni](#settings-profiles) può contenere il numero. Se cambi qualcosa nella pagina di verifica, il tuo consenso viene annullato.

Un valore sbagliato mostra **Il numero massimo di richieste deve essere un intero positivo.** oppure **Il limite di richieste deve essere almeno 1.**

| Valore predefinito | Valori ammessi | Conservato da Ricorda scelte | Registrato nello snapshot |
| --- | --- | --- | --- |
| Vuoto, il piano completo | Un numero intero a partire da 1 | No | Sì |

Nel terminale, usa `modelshot snapshot --max-requests 20`.

### Arresta dopo costo comunicato (USD)

Termina un’esecuzione quando i costi comunicati da OpenRouter raggiungono questo importo in dollari USA. L’ultima richiesta può superarlo, quindi è una soglia di arresto e non un limite garantito.

Il campo si trova nella pagina di verifica, in **Limiti**. Esiste solo per **OpenRouter**, perché nessun altro provider comunica un costo per ogni richiesta.

Modelshot somma i costi dopo ogni risposta. Con `0.50` si arresta prima della domanda successiva quando sono stati comunicati 0,50 USD o più. Le domande rimanenti hanno lo stato **Limite raggiunto**.

L’esecuzione si arresta anche se manca un costo, o se OpenRouter dice che un altro tuo account ne paga una parte. Modelshot non fa supposizioni su un importo. Una richiesta non riuscita non ha un costo comunicato, quindi un solo errore termina l’esecuzione. In quel caso un importo più alto non serve.

Un importo qui disattiva i [nuovi tentativi](#retries).

In una pianificazione l’importo copre tutte le esecuzioni insieme, e la pagina dice **La soglia in USD vale per l’intera pianificazione.** Ogni esecuzione parte con ciò che è rimasto dalle esecuzioni precedenti.

Un nuovo controllo parte dall’importo dello snapshot che ripete. Se quello proviene da una pianificazione, è l’importo residuo con cui era partita la sua esecuzione, che può essere molto piccolo. La pagina dice allora **Questo importo proviene dallo snapshot di riferimento. In una pianificazione è l’importo residuo per la sua ultima esecuzione.** Verifica l’importo prima di avviare.

> Per un limite certo, impostane uno anche nel tuo account presso il provider.

Un valore sbagliato mostra **La soglia di spesa deve essere un importo positivo in USD.** oppure **La soglia di spesa deve essere superiore a zero USD.** Una modifica annulla il tuo consenso.

| Valore predefinito | Valori ammessi | Conservato da Ricorda scelte | Registrato nello snapshot |
| --- | --- | --- | --- |
| Vuoto, nessun arresto | Più di 0, con al massimo 18 decimali | No | Sì, come **Soglia di spesa** |

Nel terminale, usa `modelshot snapshot --stop-at 0.50`.

### Dettagli della richiesta

Elenca le impostazioni e i limiti che accompagnano le richieste, e tutte le domande. Leggilo per essere sicuro che l’esecuzione usi quello che intendevi.

Apri la riga **Dettagli della richiesta e domande** nella pagina di verifica:

- **Input** è la dimensione stimata di tutto ciò che può essere inviato, in token, con il tuo prompt di sistema e tutti i nuovi tentativi possibili. “Esclusi quelli che racchiudono i messaggi” significa che non sono contate le piccole aggiunte di un provider intorno a ogni domanda.
- **Limiti** mostra il [timeout](#timeout), i [nuovi tentativi](#retries) e il limite di richieste.
- **Soglia di spesa** mostra l’importo a cui si arresta l’esecuzione, se ne hai impostato uno. “Verifica dopo ogni richiesta” significa che il controllo avviene dopo ogni risposta.
- **Temperatura**, **Top p** e **Sforzo di ragionamento** compaiono se li hai impostati.
- **Limite di output** è il [limite di token di output](#output-token-cap).
- **Strumenti** dice **Disattivati**. Attraverso Modelshot il modello non può fare ricerche sul web né eseguire programmi.
- **Non impostate** elenca le impostazioni che non vengono inviate. Le decide il provider, che in seguito può cambiare la sua scelta.

Per cambiare un’impostazione, scegli **Indietro**. In questa pagina si possono cambiare solo i valori in **Limiti**.

**Rivedi domande** mostra ogni domanda per intero. In una pianificazione si chiama **Dettagli del benchmark** e mostra solo ciò che si può sapere prima dell’esecuzione. Per un benchmark integrato sono le domande che si ripetono, perché per il resto ogni esecuzione ne sceglie di nuove. Per un tuo benchmark vedi tutte le varianti delle sue domande. Vedi [Domande di un’esecuzione](#questions-in-a-run).

Le stesse impostazioni vengono salvate insieme alle risposte. Vedi [Modello e configurazione](#model-and-configuration).

Nel terminale, `modelshot snapshot --dry-run --show-questions` le stampa.

### Autorizza un’esecuzione

Il tuo consenso a inviare le domande a un provider cloud e a pagare le risposte. Modelshot lo chiede prima di ogni esecuzione o pianificazione e non lo ricorda mai.

Il pannello **Autorizza** nella pagina di verifica richiede due cose:

1. Una chiave in **Chiave API**. Se per questo provider ne hai già scritta o salvata una, o se l’hai nell’ambiente, viene usata quella. La riga sotto il campo dice di quale chiave si tratta. Vedi [Chiave API](#api-key).
2. Una spunta a **Autorizzo l’invio di questi prompt e il pagamento di questa esecuzione.** Per una pianificazione dice **Autorizzo l’invio dei prompt e il pagamento di tutte le esecuzioni di questa pianificazione.** Un solo consenso vale allora per tutte le sue esecuzioni.

Il pulsante resta grigio finché non ci sono entrambe. La riga sotto indica che cosa manca: **Manca ancora una chiave API.**, **Manca ancora la tua autorizzazione.** oppure **Mancano ancora una chiave API e la tua autorizzazione.**

La casella si svuota quando cambi un limite o la chiave, o quando lasci la pagina. Perciò spuntala per ultima.

Una nota dice che cosa si sa del costo:

- Per Anthropic, OpenAI e Google Gemini comincia con **Spesa esatta non disponibile.** Non comunicano un costo per ogni richiesta, quindi guarda la pagina di fatturazione del tuo account.
- OpenRouter comunica un costo per ogni richiesta. Alcuni costi possono mancare, e gli account collegati presso altre aziende possono fatturare a parte.

> Modelshot non può promettere quanto costerà un’esecuzione. Prima di avviarla, imposta un limite di spesa nel tuo account presso il provider.

Se è attiva una pianificazione con lo stesso provider, il pannello dice **La pianificazione in corso usa una propria copia della chiave con cui è stata avviata, finché non la arresti.** Se cambi la chiave qui, la modifica non arriva a quella pianificazione.

I server locali e le simulazioni non richiedono né una chiave né un consenso.

Nel terminale, `modelshot snapshot --allow-remote` dà l’autorizzazione solo per quell’esecuzione. Dopo `modelshot watch` vale per l’intera pianificazione.

### Un’esecuzione in corso

Mostra a che punto è un’esecuzione mentre il modello risponde. Puoi arrestarla in qualsiasi momento e conservare tutte le risposte già arrivate.

La pagina mostra il provider, il modello, una casella per ogni risposta, **Risposta 5 di 12** e il tempo trascorso. Le domande partono una alla volta. La barra laterale e le scorciatoie aspettano la fine dell’esecuzione, tranne **Guida** e F1, che aprono questa guida accanto all’esecuzione. Puoi ridurre a icona la finestra.

**Arresta dopo la richiesta** termina l’esecuzione. Una richiesta già in corso può comunque arrivare a termine, e la sua risposta viene salvata. Con un provider cloud può costare denaro. Se Modelshot sta aspettando prima di un nuovo tentativo, l’attesa finisce subito e non viene inviato altro. Le domande che non sono state poste ricevono lo stato **Annullata**, e leggi **Esecuzione arrestata. Le risposte arrivate sono salvate in questo snapshot.** Se non ne era arrivata nessuna, dice **Esecuzione arrestata prima dell’arrivo di una risposta. Nello snapshot tutte le domande risultano senza risposta.**

Se chiudi la finestra, Modelshot chiede prima conferma. **Chiudi** arresta allora l’esecuzione come questo pulsante, termina anche una pianificazione attiva e chiude la finestra quando le risposte sono salvate. Vedi [Chiusura di Modelshot](#closing-modelshot).

Un’esecuzione termina in anticipo da sola anche:

- dopo tre errori uguali di seguito, se sono **Timeout**, **Limite del provider**, **Errore di rete** o **Errore del provider**. Conta anche ogni nuovo tentativo.
- quando il provider respinge la chiave, o quando una risposta la contiene
- quando il provider chiede una pausa di oltre 30 secondi, o più lunga del tuo timeout
- al limite di [Max richieste](#max-requests) o di [Arresta dopo costo comunicato (USD)](#stop-after-reported-usd)

In ogni caso lo snapshot viene salvato, e ogni domanda senza risposta ha uno stato che spiega il motivo. Vedi [Stati delle risposte](#response-statuses).

Quando l’esecuzione termina, si apre il suo risultato. Dopo un nuovo controllo si apre il confronto con lo snapshot precedente. Se nessuna risposta è arrivata per intero, un messaggio rosso dice **Non è stato possibile valutare nessuna risposta.** con il motivo, per esempio **Il provider non ha accettato la chiave API (HTTP 401).** Finisce con **I dati raccolti sono salvati in Snapshot.** Vedi [Le richieste non riescono](#requests-fail).

Con un provider cloud o un server locale, ogni risposta viene scritta subito in un file. Se manca la corrente, o se alla fine non è possibile salvare lo snapshot, puoi recuperare le risposte arrivate fino a quel punto. Vedi [File interrotti, danneggiati e duplicati](#interrupted-damaged-and-duplicate-files).

Un’esecuzione di una pianificazione lavora invece in secondo piano. Vedi [Pianificazione attiva](#active-schedule).

Nel terminale, ogni risposta stampa una riga, e Ctrl e C terminano l’esecuzione dopo la richiesta in corso.

## Ripeti e pianifica

### Ricontrolla

Pone di nuovo le domande di uno snapshot precedente e confronta le risposte. Così scopri se un modello risponde ancora come prima.

1. Apri uno snapshot e scegli **Ricontrolla** in alto.
2. Verifica **Modello da interrogare**. Di solito lo lasci com’è.
3. Scegli **Rivedi snapshot** e continua come per un nuovo snapshot. Un provider cloud richiede di nuovo la tua chiave e il tuo consenso. Una simulazione parte subito con **Crea snapshot**.
4. Quando l’esecuzione termina, si apre il confronto. Vedi [Confronta due snapshot](#compare-two-snapshots).

Le [domande ripetute](#words-used-in-the-app) tornano parola per parola. Le domande nuove cambiano, e nessuna di loro era nello snapshot che ripeti. Un benchmark con domande fisse le ripete tutte.

Che cosa mostra la pagina **Ricontrolla snapshot**:

- **Domande da ripetere** indica lo snapshot, con la sua ora e le etichette **Incompleto** e **Simulato**.
- **Modello da interrogare** dice **Lo stesso modello dello snapshot di riferimento.** oppure **Non è il modello dello snapshot di riferimento. Il risultato confronterà due modelli.** Lo snapshot di riferimento è quello che ripeti. La riga dice anche se hai tralasciato il suo prompt di sistema.
- **Cambia modello** ti permette di porre le stesse domande a un altro modello. Per un provider cloud, il campo **Chiave API** si trova lì sotto. Se scegli un altro provider, il nome del modello, l’[indirizzo del server](#server-address) e il [prompt di sistema](#system-prompt) dello snapshot precedente non vengono ripresi. Per usare il prompt anche con l’altro provider, scegli **Invialo anche qui**.
- **Impostazioni avanzate** parte dalle impostazioni dello snapshot precedente, compreso il suo prompt di sistema. Lascia tutto com’è se vuoi vedere cambiamenti del modello e non delle impostazioni. **Seed domande nuove** sceglie le domande nuove. Vedi [Seed](#seed).

I limiti dello snapshot precedente tornano nella [pagina di verifica](#review-before-sending), compreso un numero basso in [Max richieste](#max-requests) rimasto da una prova. Non puoi cambiare il benchmark, le domande aggiuntive, la difficoltà né il numero di prove. In quel caso i due snapshot non si potrebbero confrontare.

Il tuo snapshot di riferimento cambia quando l’esecuzione termina. Lo snapshot che hai ripetuto viene allora impostato come [riferimento](#baseline), anche se hai arrestato prima l’esecuzione o se nessuna risposta è arrivata per intero. Un esempio o un file di un’altra cartella prende quel posto solo finché non chiudi Modelshot. Se lasci questa pagina prima dell’esecuzione, con **Creane uno nuovo** o aprendo un’altra pagina, torna il tuo riferimento precedente. Il tuo modulo per un nuovo snapshot è come l’avevi lasciato.

Se scegli **Ricontrolla** in un confronto, viene ripetuto lo snapshot **Ultimo**. Per misurare ogni volta rispetto allo stesso riferimento, apri quello snapshot e ricontrollalo lì.

**Una simulazione non può essere confrontata con un’esecuzione reale.** compare se mescoli le due cose. Puoi comunque avviarla, ma non ottieni un confronto.

Uno snapshot creato con l’[Importazione manuale](#manual-import) ti dà un nuovo foglio risposte invece di un’esecuzione. I file della prima versione di Modelshot non hanno **Ricontrolla**.

Un solo nuovo controllo con un punteggio più basso non prova che il modello sia cambiato. Vedi [Prima di trarre conclusioni](#before-you-conclude).

Nel terminale, `modelshot recheck SNAPSHOT` ne ripete uno. Anche `latest` e `baseline` sono nomi validi.

### Pianificazione

Ripete uno snapshot a intervalli regolari, per esempio una volta al giorno per una settimana. Funziona solo finché Modelshot resta aperto.

Una pianificazione è utile per un modello da cui dipendi, perché un cambiamento emerge senza che tu debba ricordartene. Apri **Pianificazione** nella barra laterale, oppure premi Ctrl e 3.

Se non è impostato nessuno snapshot di riferimento, la pagina chiede **Quale snapshot va ripetuto?** Scegline uno dall’elenco. Contiene i tuoi 12 snapshot più recenti, e quello che scegli viene impostato come [riferimento](#baseline). Per uno più vecchio, impostalo prima come riferimento nella [pagina Snapshot](#snapshots-page). **Scegli file…** prende uno snapshot da un’altra cartella, che resta il riferimento finché non chiudi Modelshot. La stessa domanda compare se lo snapshot di riferimento proviene dalla prima versione di Modelshot, perché non si può ripetere. Se non c’è nessuno snapshot salvato, leggi **Crea prima uno snapshot**.

Poi compila **Ricontrolla regolarmente** dall’alto verso il basso:

- **Domande da ripetere** mostra lo snapshot di riferimento. **Scegline un altro** apre di nuovo l’elenco, e **Mantieni quello attuale** lo chiude.
- **Modello da interrogare** e **Cambia modello** funzionano come in un [nuovo controllo](#recheck).
- **Tempi** ha tre opzioni: [Intervallo](#interval), [Numero di esecuzioni](#number-of-runs) e [Prima esecuzione](#first-run).
- **Impostazioni avanzate** contiene le impostazioni delle richieste, per i provider cloud e i server locali. Partono da quelle dello snapshot di riferimento.
- **Dettagli del benchmark** mostra le domande per una simulazione o per un tuo benchmark. Negli altri casi si trova nella pagina di verifica.

Il pannello conta le domande e mostra il piano, per esempio **7 esecuzioni, una ogni giorno** e **Prima esecuzione tra 1 giorno, ultima tra 7 giorni.** Scegli **Rivedi pianificazione**, controlla le quantità e scegli **Avvia pianificazione**. Per un provider cloud, un solo consenso e una sola chiave valgono per l’intera pianificazione. La pianificazione tiene in memoria una propria copia della chiave finché non si arresta. Se apri un’altra pagina prima dell’avvio, il modello e le impostazioni tornano a quelli dello snapshot di riferimento.

Ogni esecuzione ripete le domande ripetute e ne sceglie di nuove che non erano nell’esecuzione precedente. Viene salvata come qualsiasi altro snapshot. Il tuo snapshot di riferimento resta lo stesso, quindi puoi confrontare con lui ogni esecuzione.

Una pianificazione non può mescolare risposte simulate e reali. In quel caso la pagina dice perché:

- **Lo snapshot di riferimento è una simulazione. Crea prima uno snapshot con il provider OpenAI, poi pianificalo.** Il nome è quello del tuo provider. **Crea quello snapshot** apre il modulo corrispondente, con il modello che hai scelto.
- **Lo snapshot di riferimento ha risposte reali. Una simulazione non può ripeterlo.** Scegli un modello reale, oppure un altro snapshot da ripetere.

**Le importazioni manuali non si possono pianificare. Scegli un altro provider.** compare per l’[Importazione manuale](#manual-import).

> Una pianificazione non continua dopo la chiusura dell’applicazione. Modelshot non installa nulla che lavori in secondo piano, non si avvia da solo e non tiene attivo il computer. Disattiva la sospensione automatica se un’esecuzione deve essere puntuale.

Se una pianificazione è finita mentre eri in un’altra pagina, questa pagina ti dice come, finché non chiudi il messaggio o ne avvii un’altra. Vedi [Pianificazione attiva](#active-schedule).

Per ripetere senza la finestra, la riga di comando ha un comando simile. Vedi [Comandi per creare e ripetere snapshot](#capture-and-repeat-commands).

Nel terminale, `modelshot watch SNAPSHOT --every 6h` mantiene la pianificazione finché il comando è in funzione.

### Intervallo

Il tempo dall’inizio di un’esecuzione pianificata all’inizio della successiva. Intervalli più brevi scoprono prima un cambiamento e inviano più richieste.

L’opzione si chiama **Ogni**. Scegli **Ora**, **6 ore**, **Giorno** o **Settimana**, oppure scrivi un tuo valore nel campo accanto. Scrivi un numero intero e una lettera, senza spazio:

- `s` per i secondi
- `m` per i minuti
- `h` per le ore
- `d` per i giorni
- `w` per le settimane

Per esempio, `30m` significa ogni 30 minuti e `2d` un giorno sì e uno no. `1.5h` non funziona, ma `90m` sì.

Un giorno è un buon inizio per un modello a pagamento. Un’esecuzione ogni ora invia 24 volte tante richieste.

Se un’esecuzione dura più dell’intervallo, gli orari mancati vengono saltati e non recuperati. L’esecuzione successiva parte al prossimo orario regolare. Due esecuzioni non si sovrappongono mai.

Mentre il computer è in sospensione non parte nessuna esecuzione. Se in quel periodo ne era prevista una, parte circa mezzo minuto dopo la riattivazione del computer. Le altre mancate vengono saltate, e quelle successive mantengono il loro orario abituale. La pagina [Pianificazione](#active-schedule) mostra quando parte la prossima.

Un valore sbagliato mostra **Inserisci un intervallo tra 1 secondo e 365 giorni, ad esempio 30m.** Il pulsante resta grigio, e la riga sotto dice **Correggi l’intervallo per continuare.**

| Valore predefinito | Valori ammessi | Conservato da Ricorda scelte | Registrato nello snapshot |
| --- | --- | --- | --- |
| `24h` | Da 1 secondo a 365 giorni | No | No |

Nel terminale, usa `modelshot watch SNAPSHOT --every 6h`, con `s`, `m`, `h`, `d` o `w` dopo il numero.

### Numero di esecuzioni

Quante volte la pianificazione crea uno snapshot prima di finire. Tutte insieme determinano il numero massimo di richieste che possono esserti addebitate.

L’opzione si chiama **Esecuzioni**. La prima esecuzione conta, anche con **Avvia subito**. Il pannello disegna un punto per ogni esecuzione, fino a 12, e un numero come **+18** per le altre.

Con **Ogni** su **Giorno** e 7 esecuzioni, la pianificazione dura una settimana. Con **Rapido** sono 7 volte 12, quindi 84 richieste al massimo senza nuovi tentativi. La pagina di verifica mostra questo totale prima dell’avvio.

Ogni pianificazione ha una fine. Per continuare dopo l’ultima esecuzione, avviane un’altra.

Già poche esecuzioni ti sono utili. Mostrano quanto varia il punteggio quando nulla è cambiato. Senza questo dato non puoi giudicare un calo successivo.

Dopo l’ultima esecuzione leggi **La pianificazione è completata. Le sue 7 esecuzioni sono salvate in Snapshot.** Questo non dice che ogni risposta sia stata valutata. Cerca l’etichetta **Incompleto** nell’elenco che trovi lì.

| Valore predefinito | Valori ammessi | Conservato da Ricorda scelte | Registrato nello snapshot |
| --- | --- | --- | --- |
| 7 | Da 1 a 100.000 | No | No |

Nel terminale, usa `modelshot watch SNAPSHOT --every 6h --runs 7`.

### Prima esecuzione

Decide se la pianificazione comincia subito o aspetta un intervallo. In entrambi i casi la prima esecuzione conta nel numero di esecuzioni.

- Se spunti **Avvia subito**, la prima esecuzione comincia appena scegli **Avvia pianificazione**. Usalo se lo snapshot di riferimento è vecchio, o per vedere subito se la connessione funziona.
- Altrimenti la prima esecuzione comincia dopo un intervallo. Con **Ogni** su **Giorno** è domani alla stessa ora. Fai così se hai appena creato lo snapshot di riferimento.

Il pannello mostra l’effetto. Con 7 esecuzioni, una ogni giorno, dice **Prima esecuzione ora, ultima tra 6 giorni.** oppure **Prima esecuzione tra 1 giorno, ultima tra 7 giorni.**

Non puoi inserire un’ora del giorno. Per un’esecuzione ogni mattina alle nove, avvia la pianificazione alle nove.

| Valore predefinito | Valori ammessi | Conservato da Ricorda scelte | Registrato nello snapshot |
| --- | --- | --- | --- |
| Disattivato | Attivato o disattivato | No | No |

Nel terminale, `modelshot watch SNAPSHOT --every 6h --start-now` comincia subito.

### Pianificazione attiva

Mostra quando parte la prossima esecuzione pianificata e quante ne sono già partite. Nel frattempo puoi lavorare in qualsiasi altra pagina, purché Modelshot resti aperto.

Finché è impostata una pianificazione, la pagina **Pianificazione** ha l’etichetta **In corso** e mostra:

- **Prossima esecuzione**, per esempio **tra 5 h 59 min**, oppure **In corso** e **Risposta 4 di 12** durante un’esecuzione
- una fila di punti per le prime 12 esecuzioni, pieni per quelle già partite
- il conteggio, per esempio **2 di 7 esecuzioni avviate, una ogni 6 ore**
- **Modello**, cioè il provider e il modello
- **Confronto con**, cioè lo snapshot che viene ripetuto dall’esecuzione in corso o dalla prossima: all’inizio lo snapshot di riferimento, poi l’esecuzione precedente
- **Chiave API**, se la pianificazione tiene una copia della tua chiave
- **Soglia di spesa**, cioè l’importo rimasto, se hai impostato [Arresta dopo costo comunicato (USD)](#stop-after-reported-usd)

Nella barra laterale, la parola accanto a **Pianificazione** ti dice lo stato da ogni pagina. **Attiva** significa che la pianificazione aspetta la prossima esecuzione. Un conteggio come **3/12** significa che c’è un’esecuzione in corso e che 3 risposte su 12 sono pronte. **Arresto** significa che hai arrestato la pianificazione e che la sua ultima richiesta è ancora in corso. Se la barra laterale mostra solo i simboli, un punto prende il posto della parola.

I risultati finiscono in **Snapshot** e non cambiano la pagina in cui ti trovi. Per vedere che cosa è cambiato, aprine uno e scegli **Confronta**. Viene allora confrontato con il tuo snapshot di riferimento.

**Arresta pianificazione** la termina in qualsiasi momento. Un’esecuzione in corso finisce dopo la richiesta attuale, e le sue risposte vengono salvate in **Snapshot**. Per cambiare qualcosa in una pianificazione, arrestala e avviane una nuova. Può essercene solo una alla volta.

Tra due esecuzioni puoi creare altri snapshot. Se uno è ancora in corso quando è prevista un’esecuzione pianificata, l’esecuzione pianificata aspetta. Se ne avvii uno durante un’esecuzione pianificata, leggi soltanto **Un’esecuzione è già in corso.** La tua esecuzione può non riuscire o essere arrestata senza terminare la pianificazione.

Se chiudi Modelshot, l’app chiede **Chiudere Modelshot?** e dice che cosa finisce, per esempio il numero di esecuzioni rimaste. **Tieni aperto** torna indietro, e **Chiudi** termina la pianificazione. Se c’è un’esecuzione in corso, la finestra resta aperta finché le risposte arrivate non sono salvate, e poi si chiude da sola. Vedi [Chiusura di Modelshot](#closing-modelshot). Ridurre a icona la finestra non crea problemi.

La pianificazione finisce anche da sola. Il messaggio si trova nella pagina **Pianificazione**. Se sei in un’altra pagina, compare anche lì.

- **La pianificazione è completata. Le sue 7 esecuzioni sono salvate in Snapshot.** Sono state fatte tutte le esecuzioni.
- **La pianificazione si è arrestata.** Qualcosa è andato storto, e le parole che seguono dicono che cosa.

| Dopo La pianificazione si è arrestata | Che cosa significa |
| --- | --- |
| **La spesa comunicata dal provider ha raggiunto la soglia di spesa della sessione.** | L’importo in dollari USA è esaurito. |
| **Il provider non ha comunicato l’intero costo dell’ultima esecuzione, quindi la soglia di spesa non può funzionare.** | Mancava un costo, oppure un altro account ne paga una parte. Controlla il costo nel tuo account prima di ricominciare. |
| **La creazione dello snapshot non è riuscita o si è fermata prima del previsto. Verifica gli stati delle risposte e l’endpoint prima di ricominciare.** | Nessuna risposta è arrivata completa, alcune domande non sono state inviate, oppure una risposta conteneva la tua chiave API ed è stata scartata. |
| **Non è stato possibile valutare nessuna risposta.** | L’intera esecuzione non è riuscita. Segue il motivo, per esempio una chiave respinta. |

Dopo le ultime due, apri lo snapshot più recente e leggi i suoi [stati](#response-statuses). Vedi anche [Le richieste non riescono](#requests-fail). Le domande tralasciate a causa di [Max richieste](#max-requests) non terminano una pianificazione.

Nel terminale, una riga mostra quando è prevista la prossima esecuzione, e Ctrl e C terminano la pianificazione.

## Leggi i risultati

### Pagina dei risultati

Mostra i punteggi di uno snapshot, o di due affiancati, e porta a ogni singola risposta. Parti da qui per vedere che cosa ha trovato un’esecuzione.

Uno [snapshot](#words-used-in-the-app) è la registrazione salvata di un’esecuzione. Questa pagina si apre quando termina un’esecuzione che hai avviato, o quando apri uno snapshot. Se dice **Nessuno snapshot aperto**, scegli **Mostra snapshot** e scegline uno.

In alto nella pagina:

- Il nome del modello, il provider e l’ora. L’ora è in UTC, quindi può essere diversa dal tuo orologio. Tieni il puntatore sul nome per vederlo per intero.
- **Simulato** indica risposte prestabilite. **Incompleto** indica un’esecuzione con risposte mancanti o non valutate. **Recuperato** indica un’esecuzione ricomposta dopo un’interruzione, con tutte le valutazioni. Vedi [Etichette Simulato e Incompleto](#simulated-and-partial-tags).
- **Ricontrolla** apre il modulo per porre di nuovo le stesse domande. Vedi [Ricontrolla](#recheck).
- **Esporta report** salva il risultato in un unico file. Vedi [Esporta un report](#export-a-report).
- Il segnalibro imposta questo snapshot come [riferimento](#baseline). Se è già lo snapshot di riferimento, sceglierlo non cambia nulla. Lo rimuovi come riferimento nella [pagina Snapshot](#snapshots-page).
- **Questo snapshot** e **Confronta** passano da uno a due snapshot e viceversa. Vedi [Confronta due snapshot](#compare-two-snapshots).

Sotto ci sono tre schede. Premi `1`, `2` o `3` per passare dall’una all’altra quando non stai scrivendo.

- **Panoramica** contiene il risultato principale, i punteggi e una mappa di tutte le risposte.
- **Risposte** contiene i dati su cui si basa il risultato. Il numero accanto conta tutte le risposte, oppure quelle cambiate in un confronto. Vedi [Risposte](#answers).
- **Dettagli** contiene i dati e le impostazioni registrati. In un confronto si chiama **Analisi** e contiene i numeri di ogni categoria.

La prima riga di **Panoramica** è il risultato, per esempio **3 risposte su 12 sono sotto il punteggio pieno** oppure **Tutte e 12 le risposte hanno ottenuto il punteggio pieno**. Punteggio pieno significa tutti i punti. La riga conta solo le risposte che hanno una valutazione. **Nessuna risposta ha ancora un punteggio** significa che non è valutato nulla. **2 risposte attendono il tuo giudizio** significa che delle risposte a testo libero richiedono una [valutazione](#review-an-answer). Il pulsante accanto alla riga, come **Leggi 3 risposte**, **Vedi 2 risposte non valutate** o **Giudica 2 risposte**, apre quelle da leggere per prime.

Sotto ci sono i due punteggi, quello delle [domande ripetute](#replay-score) e quello delle [domande nuove](#fresh-score), poi **Questa esecuzione** e la [mappa delle risposte](#answer-map).

**Questa esecuzione** indica il **Benchmark**, il numero di **Domande** e la **Spesa**. Le esecuzioni simulate dicono **Nessuna, simulazione**. Solo OpenRouter comunica quanto è costata una richiesta. Con qualsiasi altro provider leggi **Spesa esatta non disponibile**. Per un provider cloud questo non significa che l’esecuzione sia stata gratuita, quindi controlla il tuo account presso di lui.

In un confronto, al posto di **Questa esecuzione** c’è [Quanto è certo?](#how-sure-a-comparison-is), e la pagina aggiunge [Prima di trarre conclusioni](#before-you-conclude). **Ricontrolla** e il segnalibro usano allora l’ultimo snapshot.

Uno snapshot della prima versione di Modelshot non ha schede. Mostra le sue risposte e i suoi **Dati del file** in un’unica pagina. Puoi leggerlo ed esportarlo, ma non ricontrollarlo.

Nel terminale, `modelshot inspect SNAPSHOT` mostra uno snapshot e `modelshot compare BASELINE LATEST` due.

### Confronta due snapshot

Mostra quali risposte sono cambiate tra due snapshot dello stesso benchmark. Uno è lo snapshot di riferimento, cioè quello precedente, e l’altro è l’ultimo.

Il modo più sicuro è un [nuovo controllo](#recheck). Ripete parola per parola le domande ripetute e ne aggiunge di nuove. Il confronto si apre quando l’esecuzione termina. Se nessuna risposta è arrivata per intero, vedi solo il nuovo snapshot.

Per confrontare snapshot che hai già:

1. Scegli **Confronta** nella [pagina Snapshot](#snapshots-page), oppure il selettore **Confronta** in un risultato aperto.
2. In **Riferimento**, apri l’elenco e scegli lo snapshot precedente. Così lo imposti anche come riferimento.
3. In **Ultimo**, scegli quello più recente.

Ogni elenco comincia dallo snapshot più recente. Una riga indica il modello, il benchmark e l’ora, perché si possono confrontare solo due esecuzioni con le stesse domande. Un campo dice **Seleziona uno snapshot salvato** finché non è scelto nulla, e un elenco vuoto dice **Ancora nessuno snapshot salvato.** Quando c’è uno snapshot di riferimento, il simbolo **Confronta con il riferimento** in qualsiasi altra riga della pagina Snapshot apre subito la coppia.

Per cambiare in seguito uno dei due snapshot, scegli il titolo del confronto, che ha una piccola freccia accanto al nome del modello. Entrambi gli elenchi si aprono lì sotto. Si chiudono dopo la tua scelta, o quando fai clic altrove.

I pulsanti con la cartella, **Scegli file del riferimento…** e **Scegli file dell’ultimo snapshot…**, aprono un file che si trova altrove. Come riferimento resta impostato solo finché non chiudi l’applicazione.

La prima riga del confronto conta le domande ripetute, per esempio **2 domande ripetute su 6 hanno un punteggio più basso**. Se qualche domanda ha un punteggio più basso, questa riga indica quelle, anche quando altre hanno un punteggio più alto. La riga successiva dà il resto. Dice anche quante risposte sono escluse, perché hanno perso la valutazione o sono state valutate in modo diverso da prima. Il pulsante apre le risposte cambiate. **Nessun punteggio confrontabile per le domande ripetute** significa che nessuna domanda ripetuta è stata valutata allo stesso modo in entrambi.

Un riquadro ambra ti avvisa: **Entrambe le selezioni sono lo stesso snapshot.** oppure **Valutazione incompleta. Punteggi e variazioni usano solo ciò che è stato valutato in entrambe le esecuzioni. Le risposte mancanti possono falsarli.**

Puoi confrontare modelli e impostazioni diversi, ma le domande devono essere le stesse e poste nello stesso modo. Se non lo sono, leggi **Questi snapshot non si possono abbinare, perché non hanno posto le stesse domande allo stesso modo.** Una tabella segna allora ogni parte come **Stesso valore** o **Valore diverso**:

| Parte | Che cosa deve coincidere |
| --- | --- |
| **Risposte** | Entrambe simulate o entrambe reali. |
| **Benchmark** | Dimensione, livello, domande aggiuntive, file di benchmark e generatore. |
| **Seed domande ripetute** | Il numero che ha scelto le domande ripetute. |
| **Numero di prove** | Quante volte è stata posta ogni domanda. |
| **Regole di valutazione** | La versione delle regole di valutazione. |

Il generatore è la parte di Modelshot che scrive le domande integrate. Due testi in **Benchmark** possono sembrare uguali ed essere comunque diversi, per esempio nelle domande aggiuntive.

Non puoi rimediare a una differenza nei file salvati. Apri uno dei due e scegli **Ricontrolla**. Vedi [Due snapshot non si possono confrontare](#two-snapshots-cannot-be-compared).

Se non c’è una tabella, uno dei file proviene dalla prima versione di Modelshot. Non si può confrontare con uno più recente, quindi crea un nuovo snapshot da cui partire. Per due file della prima versione, **Esporta report** li confronta in un file.

Nel terminale, usa `modelshot compare BASELINE LATEST`, per esempio `modelshot compare baseline latest`.

### Punteggio delle domande ripetute

Il punteggio medio delle domande che ogni nuovo controllo ripete parola per parola. È il punteggio da confrontare nel tempo, perché ogni risposta ha una risposta precedente alla stessa identica domanda.

Il punteggio si calcola così:

- Una risposta ottiene una parte dei suoi punti. Con 3 punti su 4 ottiene il 75%.
- Una domanda posta più volte ottiene la media delle sue prove valutate.
- Il punteggio è la media di tutte le domande che hanno una valutazione. Ogni domanda conta allo stesso modo.

Se un’esecuzione è incompleta, prima viene il conteggio e poi il punteggio. Leggi **4/6 valutate** in caratteri grandi, e sotto, in ambra, **100,0% sulle risposte valutate**. La barra copre allora solo la parte di risposte con una valutazione, e una linea tratteggiata sta per il resto. Così nessuno scambia un punteggio su quattro risposte per il punteggio di sei. **Nessun punteggio senza una risposta valutata** significa che non c’è nulla di cui fare la media. Vedi [Risposte valutate](#graded-coverage).

In un confronto tra due esecuzioni complete vedi anche:

- la variazione in punti percentuali, scritta **pp**, con un segno più o meno. Da 100,0% a 64,0% è meno 36,0 pp.
- un simbolo: una freccia in basso se è più basso, una freccia in alto se è più alto, un segno di uguale se non c’è variazione
- il punteggio precedente, per esempio **Prima: 100,0%**, e una barra da 0 a 100% con un segno a quel punteggio. La parte persa è colorata di rosso, e quella guadagnata di verde.

Se una delle due esecuzioni ha delle lacune, in caratteri grandi c’è la variazione stessa. Sotto leggi il punteggio prima e dopo, e su quante domande si basano entrambi, per esempio **sulle 5 domande valutate in entrambe le esecuzioni**. Ogni domanda valutata in una sola delle due esecuzioni resta esclusa. Se le esecuzioni, prese da sole, hanno punteggi diversi da questi, li mostra **Tutte le risposte valutate:**. Per il confronto, affidati alla prima coppia.

Una risposta valutata con un metodo diverso da prima, per esempio da una persona invece che dal controllo automatico, viene esclusa allo stesso modo. Se non manca nient’altro, la riga finisce con **valutate allo stesso modo in entrambe le esecuzioni**.

Un benchmark piccolo si muove a grandi passi. Con sei domande ripetute, una domanda persa vale circa 17 punti. Leggi [Quanto è certo un confronto](#how-sure-a-comparison-is) prima di fidarti di una differenza.

Nel terminale, `modelshot inspect SNAPSHOT` e `modelshot compare BASELINE LATEST` lo stampano, ogni volta con il numero di risposte valutate.

### Punteggio delle domande nuove

Il punteggio medio di domande nuove dello stesso tipo, scelte di nuovo per ogni esecuzione. Mostra se un risultato vale anche per domande che non erano nello snapshot precedente.

Le domande nuove seguono gli stessi schemi di quelle ripetute, con altri numeri e altre parole. In un benchmark che proviene da un file sono altre varianti delle sue domande. Il punteggio si calcola e si mostra come il [Punteggio delle domande ripetute](#replay-score), anche quando mancano delle risposte.

Leggi i due punteggi insieme. Se calano entrambi, il calo non è limitato alle domande ripetute. Se ne cala solo uno, la causa può stare in poche domande particolari, quindi leggi prima quelle risposte.

Le domande nuove di due esecuzioni sono di norma diverse, quindi nessuna risposta ha una corrispondente con cui confrontarsi. Un confronto lavora invece con gruppi della stessa categoria, abilità e livello, e dà più peso ai gruppi più grandi. Esclude un gruppo che da una parte non ha risposte valutate, o che è stato valutato con metodi diversi. Se dei gruppi sono esclusi, leggi **sulle abilità valutate in entrambe le esecuzioni**. Se non ne resta nessuno, c’è un trattino con **Nessuna abilità è valutata in entrambe le esecuzioni**.

Che cosa aspettarsi:

- Per le domande nuove non c’è un test esatto, e l’intervallo di incertezza spesso manca. Richiede almeno 12 domande valutate da ogni parte e due in ogni gruppo. **Rapido** non ne ha mai così tante, e **Standard** solo con un [livello](#difficulty) fisso. Una [domanda aggiuntiva](#extra-tasks) valutata toglie l’intervallo in ogni dimensione, perché è un gruppo con una sola domanda.
- Se i due snapshot hanno per caso alcune domande nuove in comune, i valori descrivono le esecuzioni e nient’altro.
- Un benchmark con domande fisse non ha domande nuove, quindi questo punteggio manca.

Senza domande aggiuntive, **Rapido** ha 6 domande nuove, **Standard** ne ha 25 e **Approfondito** ne ha 50. Vedi [Dimensione del benchmark](#benchmark-size).

Nel terminale, si trova sotto il punteggio delle domande ripetute. `modelshot compare BASELINE LATEST --fresh` mostra anche le nuove risposte.

### Risposte valutate

Quante delle risposte previste hanno una valutazione. Le risposte che non ce l’hanno restano fuori dal punteggio e non contano mai come sbagliate, quindi un punteggio alto con poche risposte valutate può trarti in inganno.

Il testo accanto a ogni punteggio si presenta così:

| Testo | Significato |
| --- | --- |
| **25/25 valutate** | Ogni risposta prevista ha una valutazione. |
| **25/25 valutate, 1 errore solo di formato** | Una di loro ha il contenuto giusto nella forma sbagliata. |
| **4/6 valutate** in caratteri grandi | Due su sei non hanno una valutazione. Il punteggio delle altre quattro si trova sotto. |
| **6/6 valutate in ogni esecuzione** | In un confronto: entrambe le esecuzioni sono complete. |
| **6/6 valutate prima, 4/6 dopo** | In un confronto: all’ultimo snapshot mancano due valutazioni. |

I numeri contano le risposte. Una domanda con tre prove conta tre volte. Un segnale di avviso e il testo color ambra significano che manca almeno una valutazione, e lo snapshot ha l’etichetta **Incompleto**.

Un esempio: erano previste 12 risposte, 8 sono giuste e 4 non sono mai arrivate. Il punteggio delle risposte valutate è 100%. Con tutte e 12 le risposte avrebbe potuto essere un valore qualsiasi dal 67% al 100%.

Una risposta non ha una valutazione per uno di questi tre motivi:

- Non è arrivata, o non per intero. Vedi [Stati delle risposte](#response-statuses).
- È una risposta a testo libero che nessuno ha ancora giudicato. Vedi [Valuta una risposta](#review-an-answer).
- È un programma che non è stato eseguito, o che ha impiegato troppo tempo. Vedi [Esecuzione del codice](#code-execution).

Le risposte mancanti non vengono richieste di nuovo in seguito. Elimina la causa e crea un nuovo snapshot. Gli snapshot incompleti restano fuori dalla [cronologia dei punteggi](#score-history).

Nel terminale, accanto a ogni punteggio ci sono le sue risposte valutate e quelle previste. `modelshot inspect SNAPSHOT --only ungraded --list` indica le risposte senza una valutazione.

### Quanto è certo un confronto

Mostra quanto spesso il solo caso dividerebbe le domande ripetute in modo così squilibrato tra perse e guadagnate. Anche un numero molto piccolo non prova che il modello sia cambiato.

Le risposte variano per caso, anche quando non è cambiato nulla. **Quanto è certo?** si trova accanto ai punteggi di un confronto e riguarda solo le domande ripetute.

Il test esatto funziona come il lancio di una moneta, e il suo risultato si chiama p o valore p. Prende ogni risposta che è passata dal punteggio pieno a uno inferiore, o viceversa, e per ognuna lancia una moneta equa: persa o guadagnata. Quanto spesso la divisione è almeno così squilibrata, in una direzione o nell’altra? Per nove perse e nessuna guadagnata leggi **0,39% (p = 0,0039).** Per due perse e nessuna guadagnata è il 50%. Il punto sulla scala è p.

| Esito | Significato |
| --- | --- |
| **Improbabile se nulla è cambiato** | p è 5% o meno, a sinistra della linea tratteggiata **Soglia del 5%**. |
| **Non conclusivo** | Il solo caso lo produce troppo spesso per poterlo escludere. |
| **Nulla da verificare** | Nessuna risposta è passata dal punteggio pieno a uno inferiore, o viceversa. |
| **Nessun test esatto** | Ogni domanda è stata posta più volte, oppure nessuna è stata valutata allo stesso modo in entrambe le esecuzioni. |

Le divisioni più piccole che superano la soglia sono 6 a 0, 8 a 1 e 10 a 2. Con sei domande ripetute dovrebbero cambiare tutte e sei nella stessa direzione. Scegli **Standard** o **Approfondito** se per te contano variazioni più piccole.

L’**Intervallo di confidenza esplorativo al 95%** mostra quanto la variazione media dipende da quali domande sono state poste. Modelshot sceglie a caso lo stesso numero di domande 4.000 volte, quindi alcune compaiono due volte e altre mai. L’intervallo contiene il 95% centrale delle variazioni trovate. Se sta tutto sotto lo zero, quasi tutte le scelte mostrano un calo. Se include lo zero, la direzione resta aperta. **Nessun intervallo di confidenza al 95%** indica il motivo: meno di 12 domande confrontate, o variazioni quasi tutte uguali.

Dopo **Improbabile se nulla è cambiato** puoi dire che il solo caso produrrebbe raramente questa divisione. Non puoi concludere:

- Che il modello sia stato cambiato. Anche le impostazioni, un servizio molto occupato o il percorso di una richiesta possono spostare le risposte.
- Che p sia la probabilità che nulla sia cambiato.
- Che la variazione sia grande, o che durerà.

**Non conclusivo** non significa che nulla sia cambiato. Il benchmark può essere troppo piccolo per mostrarlo.

Domande dello stesso tipo possono fallire insieme, quindi il risultato può sembrare più certo di quanto sia. E se confronti spesso, fino a un confronto su 20 supera la soglia anche se nulla è cambiato.

Il test ignora gli spostamenti tra punteggi parziali, per esempio dal 75% al 50%. L’intervallo li conta, quindi i due possono non concordare.

Nel terminale, `modelshot compare BASELINE LATEST` stampa lo stesso esito con p e i conteggi su cui si basa.

### Mappa delle risposte

Ogni risposta è un piccolo segno, raggruppato per categoria. Con uno sguardo vedi dove le risposte hanno perso punti o sono cambiate, e se scegli un segno si apre la risposta corrispondente.

Il riquadro si chiama **Tutte le risposte**. Ogni riga è una categoria, e ogni colonna è **Ripetute** o **Nuove**. Il punteggio sta prima dei segni, in un confronto quello precedente e quello successivo. Lì un segno pieno indica una differenza rispetto allo snapshot di riferimento.

| Segno | Aspetto | Significato |
| --- | --- | --- |
| **Punteggio più basso** | Rosso pieno, freccia in basso | Meno punti che nello snapshot di riferimento. |
| **Punteggio più alto** | Verde pieno, freccia in alto | Più punti che nello snapshot di riferimento. |
| **Ha perso la valutazione** | Ambra pieno, trattino | Valutata nello snapshot di riferimento, ora no. |
| **Ora valutata** | Grigio pieno, più | Non valutata nello snapshot di riferimento, ora sì. |
| **Punteggio pieno** | Verde chiaro, segno di spunta | Tutti i punti. |
| **Sotto il punteggio pieno** | Rosso chiaro, X | Almeno un punto perso. |
| **Solo formato** | Contorno rosso, righe di testo | Contenuto giusto nella forma sbagliata. Perde comunque punti. |
| **Non valutata** | Contorno ambra tratteggiato, trattino | Nessun punteggio. Non conta come sbagliata. |
| **Punteggio invariato** | Grigio, segno di uguale | Si trova accanto a un punteggio, mai nella mappa. |

Con molte risposte i segni si rimpiccioliscono e perdono le icone. In quel caso un triangolo rivolto in basso è un punteggio più basso, uno rivolto in alto un punteggio più alto, un cerchio pieno ha perso la valutazione e un anello è una risposta ora valutata. Un quadrato chiaro ha il punteggio pieno, e uno con il contorno è sotto il punteggio pieno. Un contorno con una linea dentro è solo formato, e uno tratteggiato non è valutato.

La riga sopra la mappa spiega i segni presenti e li conta, per esempio **2 con punteggio più basso** o **2 hanno perso la valutazione**. Lì solo formato si chiama **giuste ma con formato sbagliato**.

Tieni il puntatore su un segno per leggere l’ID della domanda, l’abilità e il punteggio. Sceglilo per leggere la risposta. Con la tastiera, premi Tab finché un segno della mappa non è evidenziato da un contorno, spostati con i tasti freccia e premi Invio.

In un confronto:

- Una risposta a una domanda ripetuta con lo stesso punteggio di prima ha un segno chiaro o con contorno, che mostra quel punteggio. Conta comunque come cambiata se il metodo di valutazione è un altro.
- La colonna delle domande nuove mostra solo l’**ultima esecuzione**. Un segno di questa colonna si apre in **Questo snapshot**, perché non ha una risposta precedente.
- La mappa conta le risposte, mentre la prima riga della pagina conta le domande. I numeri sono diversi quando le domande hanno più prove, o quando una risposta è stata valutata con un metodo diverso da prima.

Nel terminale, `modelshot inspect SNAPSHOT --list` stampa una riga per ogni risposta.

### Prima di trarre conclusioni

Le cautele che valgono per questo confronto. Leggile prima di dire che un modello è migliorato o peggiorato, perché un punteggio più basso ha molte cause possibili.

L’elenco si trova accanto alla mappa delle risposte, o sotto in una finestra stretta. Indica che cosa Modelshot ha trovato in questi due file, per esempio dati simulati, risposte escluse o domande nuove presenti in entrambe le esecuzioni. [Limiti di un confronto](#limits-of-a-comparison) spiega ogni riga.

Una cautela c’è sempre: **Un solo confronto non può stabilire un cambiamento duraturo di un modello. Ricontrolla ancora per vedere se si conferma.**

Se delle impostazioni sono diverse, segue una riga come **2 impostazioni sono diverse tra le due esecuzioni.** **Vedi le differenze** apre la scheda **Analisi**, dove sono elencate in **Impostazioni diverse**.

Un buon ordine per verificare un calo:

1. Guarda le [risposte valutate](#graded-coverage). Le risposte mancanti possono spostare un punteggio.
2. Guarda le impostazioni diverse. Un limite di output più basso può troncare le risposte.
3. Leggi le risposte cambiate. Il contenuto giusto in una forma nuova non è la stessa cosa di una risposta sbagliata.
4. Leggi [quanto è certa](#how-sure-a-comparison-is) la differenza.
5. Verifica se le [domande nuove](#fresh-score) si sono mosse nello stesso modo.
6. Ricontrolla in un altro momento.

Poi di’ che cosa hai visto, non perché è successo. “Nove domande ripetute su 25 hanno avuto un punteggio più basso in questa data con queste impostazioni” è ciò che mostrano i file. “Il modello è stato peggiorato” non lo è.

Nel terminale, `modelshot compare BASELINE LATEST` stampa gli stessi avvisi.

### Risposte

L’elenco delle risposte a sinistra, con quella che stai leggendo a destra. I filtri e una ricerca accorciano l’elenco, e i tasti freccia ti portano da una risposta all’altra.

I filtri si trovano sotto il campo di ricerca, ognuno con il suo numero di risposte:

| Filtro | Mostra |
| --- | --- |
| **Cambiate** | Solo in un confronto: un altro punteggio, una valutazione guadagnata o persa, o un altro metodo di valutazione. |
| **Sotto il punteggio pieno** | Le risposte che hanno perso almeno un punto. |
| **Non valutate** | Le risposte senza un punteggio. |
| **Tutte** | Ogni risposta. |

**Sotto il punteggio pieno** e **Non valutate** compaiono solo quando ci sono risposte di quel tipo. L’elenco si apre con il primo filtro di questa tabella che ne contiene. Un’altra scelta resta finché non apri un altro snapshot.

Un confronto elenca solo le risposte alle domande ripetute, perché le domande nuove cambiano da un’esecuzione all’altra. Per leggere le risposte alle domande nuove, scegli **Questo snapshot**.

**Cerca risposte** cerca negli ID delle domande, nelle categorie e nelle abilità, non nel testo di una risposta. In un tuo benchmark trova anche le prime parole di una domanda, che sono il suo nome nell’elenco. Quello che hai scritto resta finché non lo cancelli, non apri un altro snapshot o non scegli una risposta in **Panoramica**. Se una risposta che ti aspetti non è nell’elenco, guarda prima questo campo. Quando non corrisponde nulla, leggi **Nessuna risposta trovata** e puoi scegliere **Cancella ricerca**.

Ogni riga mostra il segno, l’abilità, il punteggio o **Non valutata**, e l’ID della domanda. Se le domande sono state poste più volte, dopo l’ID c’è la prova, per esempio **prova 2**. Una piccola nota dice che cosa c’è di particolare: il punteggio precedente, come **prima: 100,0%**, **Non più valutata**, **Ora valutata**, **Valutata in altro modo**, **Solo formato**, **Da giudicare**, **Non valutata** o uno [stato della risposta](#response-statuses). **Da giudicare** indica una risposta a testo libero che attende la tua [valutazione](#review-an-answer).

Per spostarti nell’elenco:

- Premi Freccia giù o J per la risposta successiva, e Freccia su o K per la precedente. Mentre scrivi nel campo di ricerca, funzionano solo le frecce.
- Oppure usa i due pulsanti con la freccia sopra la risposta, **Risposta successiva** e **Risposta precedente**. **3 di 12** accanto a loro è la tua posizione nell’elenco.

Trascina la linea tra l’elenco e la risposta per dare più spazio a uno dei due. Modelshot ricorda la larghezza. Un doppio clic sulla linea ripristina quella iniziale. Con la tastiera, premi Tab finché la linea non è evidenziata, poi Freccia sinistra o Freccia destra.

Nel terminale, `modelshot inspect SNAPSHOT --list` le elenca, con `--only below` o `--only ungraded` per una parte. `modelshot compare BASELINE LATEST --only changed` mostra quelle cambiate.

### Esamina una risposta

La domanda, la risposta attesa, che cosa ha scritto il modello e il motivo di ogni punto perso. Leggi tutto questo prima di fidarti di un punteggio, perché mostra di che cosa è fatto il numero.

Le prime righe indicano l’abilità, la categoria, l’ID della domanda e, se ce ne sono più d’una, la prova. Sotto ci sono:

- **Domanda** è il testo che è stato chiesto al modello.
- **Risposta attesa** è la risposta giusta già nota. Il modello non l’ha mai ricevuta. Il testo grigio sotto la spiega.
- **Risposta del modello** è ciò che è arrivato, esattamente com’è stato registrato. I segni che il modello ha usato per il grassetto, i titoli o il codice sono mostrati come semplici segni e non trasformati in un’impaginazione. Una riga lunga continua in quella successiva se la finestra è troppo stretta. **Testo vuoto** significa che non conteneva nessun carattere.
- **Perché questo punteggio** elenca ogni regola con i suoi punti, per esempio **1/1 Testo identico**. Per un punto perso mostra anche che cosa era atteso e che cosa è stato trovato.

Puoi selezionare qualsiasi parte di questi testi, e un pulsante su ognuno lo copia tutto. Un testo di oltre 24 righe o di circa 3.200 lettere viene accorciato finché non scegli **Mostra tutte e 40 le righe** o **Mostra tutto il testo**. **Mostra meno** lo richiude.

Accanto a **Perché questo punteggio** è scritto chi ha valutato: **Controllo automatico**, **Valutazione umana** o **Giudice AI**. Vedi [Come vengono valutate le risposte](#how-answers-are-graded).

In un confronto, **Prima** e **Dopo** sono affiancati con i loro punteggi, o uno sotto l’altro se c’è poco spazio. Le righe diverse sono colorate e hanno una barra a sinistra, e le parole diverse sono colorate più intensamente. Il colore non influisce sul punteggio. Se non cambia nulla, leggi **Le due risposte sono identiche, carattere per carattere.** Un cambiamento che non si vede ha una riga propria: **Le parole sono identiche. Cambiano solo gli a capo, per esempio uno alla fine.**

Se non è arrivato nulla, leggi **Nessuna risposta** e lo [stato](#response-statuses). Una risposta troncata o non confermata viene mostrata, ma **Nessun punteggio** dice che è esclusa. Per una risposta completa, **Nessun punteggio** indica uno di questi motivi:

| Messaggio | Significato |
| --- | --- |
| **In attesa della valutazione di una persona o di un giudice AI.** | Una risposta a testo libero richiede una [valutazione](#review-an-answer). |
| **In questa esecuzione non era consentito eseguire codice, quindi questo programma è stato salvato ma non eseguito.** | La casella per l’[esecuzione del codice](#code-execution) non era spuntata. |
| **Non era disponibile una sandbox sicura, quindi questo programma non è stato eseguito. La diagnostica indica che cosa serve.** | Il luogo protetto per i programmi, che richiede Docker, non era pronto. Vedi [Esecuzione del codice](#code-execution). |
| **Tempo massimo della sandbox superato. Nessun punteggio di correttezza.** | Il programma ha impiegato troppo tempo. |

Alcune parti sono chiuse. Scegli una riga per aprirla:

- **Altri 28 criteri hanno perso punti** e **3 criteri hanno ottenuto tutti i punti** accorciano un lungo elenco di regole.
- **Metadati della risposta** contiene lo stato, il nome del modello, la versione e il numero di richiesta restituiti, il tempo in millisecondi, i token, i tentativi precedenti non riusciti e l’eventuale costo comunicato. I token sono i pezzi di testo che i provider contano. **sconosciuto** significa che il provider non l’ha detto.
- **Test e diagnostica** contiene i test di un programma. Sopra c’è il caso più semplice che non è riuscito, come **Errore più piccolo osservato, con punti** o **Errore più piccolo osservato, diagnostico**. I casi diagnostici sono test aggiuntivi che non cambiano mai il punteggio.
- **Valutazione originale e successive** contiene tutte le valutazioni precedenti.
- **Risposte del giudice inutilizzabili (valutazione invariata)** contiene le risposte di un [giudice AI](#ai-judge) che non è stato possibile usare.

In **Questo snapshot**, una risposta completa ha il pulsante **Valuta la risposta**, oppure **Giudica questa risposta** se attende una valutazione. Vedi [Valuta una risposta](#review-an-answer).

Nel terminale, `modelshot inspect SNAPSHOT --task ID` la mostra. `--text` stampa la domanda e le risposte così come sono state scritte, e `--field answer` solo uno di questi testi.

### Stati delle risposte

Indica che cosa è successo a una richiesta, e perché una risposta può non avere una valutazione. Una richiesta non riuscita non conta mai come una risposta sbagliata.

| Stato | Che cosa è successo | Che cosa puoi fare |
| --- | --- | --- |
| **Completa** | La risposta è arrivata per intero. | Nulla. Se non ha una valutazione, vedi [Esamina una risposta](#evidence-for-one-answer). |
| **Mancante** | Qui il foglio risposte non aveva una risposta. | Compilalo e importalo di nuovo. Vedi [Importazione manuale](#manual-import). |
| **Timeout** | La risposta ha impiegato troppo tempo. | Aumenta [Timeout](#timeout). |
| **Limite del provider** | Hai inviato richieste più spesso di quanto il provider consenta. | Aspetta, oppure aumenta [Nuovi tentativi](#retries). |
| **Errore di rete** | La richiesta non è riuscita lungo il percorso. | Verifica la rete o il tuo server locale. |
| **Errore del provider** | Il provider ha restituito un errore. | Leggi il suo codice, per esempio `HTTP 500`, in **Metadati della risposta**. |
| **Rifiuto di rispondere** | Il provider ha segnalato un rifiuto o un filtro. | Leggi il testo, se c’è. |
| **Troncata** | Interrotta al limite di output, o alla dimensione che il modello può gestire. | Aumenta [Max token di output](#output-token-cap). |
| **Limite raggiunto** | Non inviata. L’esecuzione ha raggiunto un limite che hai impostato. | Aumenta [Max richieste](#max-requests) o il [limite in USD](#stop-after-reported-usd). |
| **Annullata** | L’esecuzione è stata arrestata prima di questa domanda. | Lascia finire la prossima esecuzione. |
| **Interrotta** | L’esecuzione è finita prima che la risposta fosse salvata. | Eseguila di nuovo. |
| **Non inviata** | Modelshot ha rinunciato dopo errori precedenti. | Cerca la causa nelle risposte non riuscite prima di questa. |
| **Scartata** | La risposta conteneva la tua chiave API e non è stata conservata. | Verifica il server e il prompt di sistema. Valuta se creare una nuova chiave. |
| **Non confermata** | Un server locale non ha detto che la risposta era completa. | Leggi il testo. Viene conservato, ma non valutato. |
| **Risposta non valida** | La risposta non aveva un testo utilizzabile o superava 32 KiB, circa 32.000 lettere. Oppure un provider cloud l’ha terminata in un modo che Modelshot non conosce. | Leggi il testo, se c’è. Verifica l’[indirizzo](#server-address) di un server locale. |

Un limite in USD arresta l’esecuzione anche dopo una richiesta il cui costo non è stato comunicato, o è stato addebitato a un account collegato. In quel caso un limite più alto non serve.

La vista di una risposta, **Metadati della risposta** e [Dati del file](#record) usano un nome più lungo per quattro di questi stati: **Saltata per il limite di richieste o la soglia di spesa**, **Non inviata dopo errori precedenti**, **Bloccata la ripetizione di una credenziale (risposta scartata)** e **Motivo di fine sconosciuto (completamento non confermato)**.

Modelshot rinuncia dopo una chiave respinta, una risposta scartata o tre errori uguali di seguito. Contano come errori di questo tipo solo **Timeout**, **Limite del provider**, **Errore di rete** ed **Errore del provider**. Dopo **Risposta non valida**, **Troncata** o **Rifiuto di rispondere** continua con la domanda successiva. Rinuncia anche quando il provider chiede un’attesa di oltre 30 secondi, o più lunga del tuo timeout. Le domande rimanenti ricevono lo stato **Non inviata**, anche quando la causa era il limite di un provider.

> Una richiesta non riuscita può comunque essere stata addebitata. Questo vale soprattutto per **Timeout** e **Interrotta**.

Uno stato in un file salvato non si può cambiare. Elimina la causa, poi ricontrolla o crea un nuovo snapshot. [Le richieste non riescono](#requests-fail) esamina le cause in dettaglio.

Nel terminale, `modelshot inspect SNAPSHOT --only ungraded` mostra lo stato di ogni risposta senza una valutazione e il motivo indicato dal provider.

### Come vengono valutate le risposte

Regole fisse controllano la maggior parte delle risposte, quindi la stessa risposta ottiene sempre lo stesso punteggio. Solo le risposte a testo libero richiedono il giudizio di una persona o di un altro modello.

Ogni domanda ha una di queste regole:

| Regola | Punti | Che cosa li ottiene |
| --- | --- | --- |
| **Testo identico** | 1 | Gli stessi caratteri della risposta attesa. Uno spazio o una parola in più fa perdere il punto. |
| **Campi JSON** | 1 per la forma, 1 per ogni campo | Esattamente i campi richiesti, ognuno con il valore giusto. |
| **Risposta breve** | 1 | Il testo dopo “The answer is:” è giusto. Senza queste parole, la risposta deve essere la prima riga. Le maiuscole e una parte della formattazione non contano. |
| **Giudicata da una persona** | 1 per ogni criterio | Una persona o un giudice dice che è soddisfatto. |
| **Programma in Rust** | 31 | Il programma funziona, e ognuno dei 30 test è giusto. |

JSON è un modo rigoroso di scrivere valori con un nome, per esempio `{"total": 7}`. L’[Esempio pubblico](#public-example) e alcuni benchmark del marketplace usano **Risposta breve**, e possono usarla anche [le tue domande](#how-to-check-the-reply). Rust è un linguaggio di programmazione. Un programma che non si compila, o che si ferma con un errore, non ottiene nulla. Un programma che non è stato eseguito non ha una valutazione.

**Nessun punteggio** al posto dei punti significa che non c’era nulla da valutare, o che nessuno l’ha ancora giudicata. Una risposta così resta fuori dalla media. Vedi [Risposte valutate](#graded-coverage).

Nel benchmark integrato, le domande su JSON e sul regolamento usano **Campi JSON**, e le altre usano **Testo identico**. Le [domande aggiuntive](#extra-tasks) aggiungono una correzione di codice con campi JSON, una risposta a testo libero e un programma in Rust. Il punteggio di una risposta è il numero dei suoi punti diviso per i punti disponibili.

Una risposta può avere il contenuto giusto e perdere comunque punti per la forma, per esempio un numero giusto tra i segni che indicano il codice. I punti restano persi, perché la domanda chiedeva quella forma. Per **Testo identico** e **Campi JSON**, una riga sotto **Perché questo punteggio** distingue le due cose, per esempio **Contenuto corretto · Formato non corretto**, e indica il motivo:

- **corretto** o **non corretto** dopo **Contenuto** dice se la sostanza era giusta.
- Dopo **Formato** dice se la forma era giusta.
- **non verificato** significa che questo controllo non è riuscito a stabilirlo.

Modelshot segna una risposta come **Solo formato** quando riesce a stabilire che il contenuto è giusto. Riconosce solo casi semplici. Se il modello ha inserito una risposta giusta in un discorso, la riga può dire **non verificato**, e solo tu puoi accorgertene.

Una [valutazione umana](#review-an-answer) prende il posto di quella automatica. L’originale resta nel file.

Nel terminale, `modelshot inspect SNAPSHOT --task ID` mostra ogni regola e i suoi punti.

### Valuta una risposta

Giudica tu una risposta e annota il perché. Usalo per le risposte a testo libero, che non hanno un punteggio automatico, o quando non concordi con una valutazione automatica.

1. Apri lo snapshot, scegli **Questo snapshot**, poi **Risposte**, e seleziona la risposta.
2. Scegli **Giudica questa risposta** se attende una valutazione, oppure **Valuta la risposta** se ne ha già una. Solo le risposte con lo stato **Completa** hanno questo pulsante. In una finestra larga il modulo mostra accanto la risposta del modello, la domanda e la risposta attesa.
3. Scrivi il tuo nome o le tue iniziali in **Nome del valutatore**.
4. Per ogni criterio scegli **Non soddisfatto** o **Soddisfatto**. All’inizio non è selezionato nulla.
5. Scrivi il motivo nel campo sotto, per esempio la frase che è stata decisiva. È obbligatorio, quindi il campo dice **Motivazione (obbligatoria)**.
6. Scegli **Salva valutazione**.

Una domanda a testo libero ha i propri criteri, che valgono un punto ciascuno. Qualsiasi altra domanda ne ha uno solo: **La risposta soddisfa completamente la domanda, compreso il formato richiesto?** Il tuo giudizio dà allora il punteggio pieno o nessun punto.

Quando salvi, viene creato e aperto un nuovo snapshot. Leggi **Valutazione salvata in un nuovo snapshot. Quello precedente resta com’era.** La valutazione originale resta con la risposta, in **Valutazione originale e successive**. L’elenco mantiene il filtro e la ricerca. Con **Non valutate** passa alla prossima risposta in attesa, così puoi giudicarle una dopo l’altra. Ogni valutazione crea un altro snapshot, e il più recente contiene tutte le tue valutazioni.

Quello che hai scritto non va perso per errore. Esc chiude il modulo solo finché è vuoto. Dopo resta aperto e dice **Salva questa valutazione, oppure scegli “Annulla” per eliminarla.** **Annulla** lo chiude ed elimina quello che hai scritto. Se chiudi Modelshot, l’app chiede prima conferma.

> Il tuo nome e le tue motivazioni vengono salvati nello snapshot e compaiono nei report completi.

Se manca qualcosa, un messaggio lo indica: **Inserisci il nome del valutatore (massimo 256 byte).**, **Indica se la risposta soddisfa il criterio 1.** oppure **Scrivi la motivazione per il criterio 1 (massimo 2048 byte).** Un byte è circa una lettera.

Un confronto abbina solo risposte valutate con lo stesso metodo. Se valuti una risposta in uno snapshot, valuta la stessa risposta nell’altro. Gli snapshot con una valutazione umana restano fuori dalla [cronologia dei punteggi](#score-history).

Nel terminale, `modelshot review SNAPSHOT` elenca le risposte che ti aspettano, e `modelshot review SNAPSHOT --task ID` ne mostra una e come valutarla.

### Dati del file

I dati di base di uno snapshot: chi ha risposto, quando, quanto è stato chiesto e che cosa si sa del costo. È la prima parte della scheda Dettagli.

| Riga | Significato |
| --- | --- |
| **Provider** | Il servizio o il programma a cui sono state poste le domande. |
| **Creato il** | Quando è stato creato lo snapshot, in UTC. Dopo una valutazione umana o una nuova valutazione è l’ora di quel passaggio. |
| **Risposte** | Quante risposte hanno ogni [stato](#response-statuses). |
| **Piano** | Le domande per gruppo e livello, e le risposte previste. |
| **Spesa** | Il costo, per quanto è stato comunicato. |
| **Fatturazione** | Che cosa comunica questo provider e che cosa no. |
| **Tipo** | Come è nato lo snapshot. |
| **Integrità** | Se il contenuto corrisponde al suo checksum. |
| **File** | Dove si trova il file. |

**Piano** conta le domande. In **6 ripetute (2/2/2)**, i tre numeri sono le domande ai livelli 1, 2 e 3. **nessuna nuova · benchmark fisso** significa che il benchmark non ha domande nuove.

**Spesa** dice **Spesa esatta non disponibile** se non è stato comunicato nulla. Solo OpenRouter comunica quanto è costata una richiesta, per esempio **0,0024 USD comunicati da OpenRouter per 2 risposte**. L’importo può essere una somma parziale. **totale non disponibile** significa che per alcune prove non è stato comunicato un costo, o che un account collegato può fatturare a parte. Per un’esecuzione simulata dice **Nessuna. Le risposte simulate non vengono mai addebitate.**

**Tipo** è uno di questi:

- **Riferimento**: un primo snapshot. Non è per forza quello che hai impostato come riferimento.
- **Nuovo controllo**: la ripetizione di uno snapshot precedente.
- **Valutazione umana**: una risposta è stata giudicata da una persona o da un modello.
- **Nuova valutazione**: le risposte salvate sono state valutate di nuovo.
- **Giudizio non riuscito**: un giudice AI non ha dato un giudizio utilizzabile.
- **Recupero**: salvato da un’esecuzione interrotta.
- **Esempio**: scritto dalla prima versione di Modelshot.

**SHA-256 verificato** significa che il contenuto corrisponde al checksum salvato insieme a lui, quindi il file non è stato danneggiato né modificato per errore. Non prova chi ha scritto il file, né che le risposte siano reali. Chi altera un file di proposito può calcolare un nuovo checksum.

La scheda **Panoramica** mostra una forma breve di questi dati in **Questa esecuzione**, con il nome del **Benchmark** e il numero di **Domande**. Sotto l’elenco, **Rivaluta offline** controlla di nuovo i punteggi. Vedi [Rivaluta offline](#regrade-offline).

Nel terminale, `modelshot inspect SNAPSHOT` comincia con questi dati. `modelshot verify SNAPSHOT` controlla il contenuto e le valutazioni automatiche.

### Rivaluta offline

Valuta di nuovo su questo computer le risposte salvate e confronta il risultato con i punteggi salvati. Non invia nulla e non costa nulla.

Il pulsante si trova in **Dettagli**, sotto i [Dati del file](#record). Aspettati questo messaggio: **La nuova valutazione offline ha verificato tutti i punteggi registrati. Nessuna modifica da salvare.** Significa che ogni punteggio automatico deriva dalla risposta salvata e dalle regole.

Un nuovo snapshot viene salvato solo se cambia un punteggio. Non dovrebbe succedere, perché Modelshot fa lo stesso controllo ogni volta che apre un file e rifiuta un file con altri punteggi.

La nuova valutazione non serve a:

- interrogare di nuovo il modello
- eseguire di nuovo un programma salvato. Usa l’output che è stato registrato.
- cambiare una [valutazione umana](#review-an-answer) o interrogare un [giudice AI](#ai-judge)

Per ottenere una valutazione per una risposta che non ce l’ha, vedi [Stati delle risposte](#response-statuses) e [Valuta una risposta](#review-an-answer). La nuova valutazione non può fornirla.

Il comando `modelshot regrade` fa la stessa cosa, ma scrive sempre un nuovo file. Vedi [Comandi per la valutazione](#grading-and-review-commands).

Nel terminale, usa `modelshot regrade SNAPSHOT`.

### Giudice AI

Un secondo modello che valuta le risposte a testo libero. L’applicazione mostra i suoi giudizi e il loro costo, ma solo un comando scritto può avviare un giudice.

La sezione compare in **Dettagli** solo se è stato usato un giudice. Ha queste righe:

- **Giudice** è il provider del giudice. Il nome del modello è accanto alla risposta, in **Valutazione originale e successive**.
- **Risposte** conta le sue risposte, e quante sono arrivate **senza un giudizio utilizzabile**.
- **Spesa** è il costo comunicato, come **Costo comunicato** e l’importo in USD. **(parziale)** significa che una parte non è nota. **Spesa esatta del giudice non disponibile** significa che non è stato comunicato nulla.
- **Fatturazione** dice che cosa comunica questo provider e che cosa no.

Questo denaro è separato dalla spesa per il modello che provi. Uno snapshot giudicato contiene anche i costi precedenti del giudice dello snapshot da cui proviene, quindi non sommare gli importi dei due.

Il comando giudica una risposta a testo libero alla volta:

```sh
modelshot judge FILE --task replay-007 \
    --provider ollama --model NAME
```

`FILE` è lo snapshot, e `replay-007` è l’ID della domanda preso dall’elenco in [Risposte](#answers). Il giudice riceve la domanda, la risposta attesa, i criteri e la risposta. Un provider cloud richiede anche `--allow-remote`. Il risultato è un nuovo snapshot. Vedi [Comandi per la valutazione](#grading-and-review-commands).

> Un giudice presso un provider cloud riceve la tua domanda e la sua risposta attesa, e il provider può addebitarti ogni richiesta.

Il giudizio è l’opinione di un altro modello. Può essere sbagliato, e le parole contenute nella risposta possono trarlo in inganno. Leggi tu stesso alcune delle sue motivazioni. Si trovano sotto **Perché questo punteggio**, con l’indicazione **Giudice AI**.

Se la risposta del giudice non si può usare, resta la valutazione precedente e il comando termina con un errore. La sua risposta viene comunque salvata accanto alla risposta del modello, in **Risposte del giudice inutilizzabili (valutazione invariata)**.

Nel terminale, `modelshot judge SNAPSHOT --task ID --provider PROVIDER --model MODEL` interroga un modello. Solo il terminale può avviarlo.

### Punteggi per abilità

Il punteggio di ogni tipo di domanda in uno snapshot. Mostra se i punti persi si concentrano in un’abilità o sono distribuiti su tutte.

Fa parte della scheda **Dettagli**. Un confronto mostra al suo posto [Variazioni per categoria](#changes-by-task-group).

| Colonna | Significato |
| --- | --- |
| **Abilità** | La categoria e l’abilità, per esempio Ragionamento / Precedenze. |
| **Gruppo** | **Ripetute** o **Nuove**. |
| **Punteggio** | La media delle domande valutate. Un trattino significa nessuna. |
| **Valutate** | Risposte valutate e previste. In ambra se ne manca qualcuna. |
| **Scarto per domanda** | Solo con più prove: quanto differiscono i punteggi di una stessa domanda. |

Dopo il conteggio puoi leggere **1 errore solo di formato**: il contenuto giusto nella forma sbagliata.

Per lo scarto, Modelshot prende il punteggio più alto meno il più basso di ogni domanda e fa la media di queste differenze. Con 0,0% ogni domanda posta più volte ha ottenuto ogni volta lo stesso punteggio. Uno scarto alto significa che le singole risposte di questo modello dicono poco. Un trattino significa che nessuna domanda ha due risposte valutate.

Con **Rapido**, ogni riga contiene una sola domanda. Un punteggio basso o pieno lì è una singola risposta, non un’abilità. La nota **I punteggi estremi possono limitare la sensibilità.** sotto la tabella significa che un punteggio del 100% non può mostrare un miglioramento, e uno dello 0% un calo.

Sotto un’abilità con almeno 12 domande in un gruppo, tutte valutate, possono comparire due note:

- **Possibile effetto soffitto · tutti perfetti**: le domande possono essere troppo facili per mostrare un miglioramento.
- **Possibile effetto pavimento · tutti a zero**: le domande possono essere troppo difficili per mostrare un calo.

Il benchmark integrato ha meno domande per abilità, quindi incontri queste note solo con un benchmark che proviene da un file. Domande più difficili o più facili in quel file possono allora mostrare di più. Le esecuzioni simulate non le ricevono mai.

Nel terminale, `modelshot inspect SNAPSHOT --skills` stampa questa tabella.

### Modello e configurazione

Che cosa hai chiesto, chi ha risposto secondo il provider, e le impostazioni inviate con ogni richiesta. Guarda qui quando due esecuzioni sono diverse e vuoi sapere perché.

Fa parte della scheda **Dettagli** e ha due gruppi.

**Che cosa è stato richiesto** è quello che hai scelto:

| Riga | Significato |
| --- | --- |
| **Modello** | L’[ID del modello](#model-identifier) che hai scritto. |
| **Oggetto del test** | Che cosa è stato provato: **API**, **Modello locale**, **Simulazione**, **Applicazione per il pubblico**, **Agente** o **Sconosciuto**. |
| **Endpoint** | L’[indirizzo](#server-address) di un server locale, se ne hai impostato uno. |
| **Limiti** | Il [timeout](#timeout), i [nuovi tentativi](#retries) e il [limite di richieste](#max-requests). |
| **Soglia di spesa** | Il [costo comunicato in USD](#stop-after-reported-usd) dopo il quale l’esecuzione si arresta, se l’hai impostato. |
| **Temperatura**, **Top p**, **Sforzo di ragionamento** | Le impostazioni che hai scelto. |
| **Limite di output**, **Prompt di sistema** | La risposta più lunga che hai consentito, e il tuo testo prima di ogni domanda. |
| **Strumenti** | Se il modello poteva usare altri programmi. Modelshot stesso non lo consente mai. |
| **Non impostate** | Le impostazioni che hai lasciato vuote, quindi ha deciso il provider. |
| **Numero di prove**, **Seed** | Quante volte è stata posta ogni domanda, e i numeri che hanno scelto le domande. |

Un benchmark che proviene da un file aggiunge **Benchmark** e, se il file li contiene, **Autore**, **Licenza**, **Fonte**, **Selezione** e **SHA-256**. I primi quattro sono dichiarazioni del suo autore. **SHA-256** è un checksum del contenuto del file, che Modelshot controlla.

**Che cosa è stato ricevuto** è ciò che ha detto il provider e ciò che ha misurato Modelshot:

| Riga | Significato |
| --- | --- |
| **Modello**, **Versione**, **Host** | Il modello che ha risposto, la sua versione e il servizio che l’ha eseguito, con le parole del provider. |
| **Impronta** | Un codice che alcuni provider inviano per la loro configurazione attuale. |
| **Digest locale** | Il checksum del file di un modello in Ollama. |
| **Tempo di risposta** | Il tempo per ogni risposta in millisecondi. |
| **Nuovi tentativi fatti** | Le richieste che è stato necessario ripetere. |
| **Token di input**, **Token di output**, **Token di ragionamento** | I pezzi di testo contati dal provider, e in quante risposte. |
| **Non comunicati** | Tutto il resto, che nessuno ha indicato. Non significa zero o disattivato. |

Se le risposte provengono da più versioni o host, le loro righe si ripetono.

In **Tempo di risposta**, metà delle risposte ha impiegato al massimo la **mediana**, e 95 su 100 al massimo **p95**. Il tempo comprende i nuovi tentativi e le pause tra l’uno e l’altro.

Le impostazioni hanno sezioni proprie: [Temperatura](#temperature), [Top p](#top-p), [Max token di output](#output-token-cap), [Sforzo di ragionamento](#reasoning-effort), [Prompt di sistema](#system-prompt) e [Seed](#seed).

In un confronto, la scheda **Analisi** indica le differenze in **Impostazioni diverse**. Vedi [Limiti di un confronto](#limits-of-a-comparison).

Un provider può mantenere il nome di un modello e cambiare ciò che c’è dietro. Un nome, una versione o un’impronta uguali non provano che abbia risposto lo stesso modello.

Nel terminale, `modelshot inspect SNAPSHOT` elenca ciò che è stato richiesto e ciò che ha comunicato il provider.

### Variazioni per categoria

I punteggi prima e dopo per ogni categoria, con ogni variazione disegnata su un’unica scala. Mostra da quali tipi di domande proviene una differenza.

È la parte principale della scheda **Analisi** in un confronto. **Ripetute, tutte** e **Nuove, tutte** riguardano l’intero benchmark, e le categorie stanno sotto ciascuna delle due.

| Colonna | Significato |
| --- | --- |
| **Prima**, **Dopo** | I due punteggi. I numeri piccoli sono le risposte valutate e previste, in ambra se ne manca qualcuna. |
| **Variazione** | La differenza in punti percentuali. |
| Il grafico | Un punto in corrispondenza della variazione. Una barra mostra l’intervallo di confidenza al 95%. In una finestra molto stretta viene tralasciato. |
| **Test esatto** | p per le domande ripetute. Una categoria ha anche **Holm** lì sotto. |

**Prima** e **Dopo** usano solo ciò che entrambe le esecuzioni hanno valutato con lo stesso metodo. Perciò possono essere diversi dai punteggi che ogni snapshot mostra da solo. Un trattino significa che nessuna domanda di questa categoria è stata valutata allo stesso modo in entrambi.

Un punto è rosso se il punteggio è più basso, verde se è più alto e grigio se non è cambiato. Un punto vuoto non ha un intervallo. I motivi più comuni sono troppo poche domande, risposte quasi tutte uguali o domande nuove presenti in entrambe le esecuzioni. Tieni il puntatore su una riga per leggere il motivo.

Il test esatto e l’intervallo sono spiegati in [Quanto è certo un confronto](#how-sure-a-comparison-is). In statistica il test si chiama test esatto di McNemar. Conta le risposte che sono passate dal punteggio pieno a uno inferiore, o viceversa. Un trattino significa che non c’è un test. È così per tutte le domande nuove, e per le domande poste più volte.

Con più categorie, una di loro può superare per caso la soglia del 5%. **Holm** è p dopo una correzione per questo effetto, che porta il nome del suo autore. Non è mai più piccolo di p. Per una categoria, leggi **Holm**. Per **Ripetute, tutte**, leggi p.

Un esempio da un’esecuzione simulata con **Standard**: **Ripetute, tutte** è sceso di 36,0 pp con p = 0,0039. Programmazione ha perso tutte e cinque le sue domande, il che dà p = 0,0625 e Holm 0,3125. Quindi il calo complessivo sarebbe raro per effetto del caso, ma cinque domande sono troppo poche per una certezza sulla sola programmazione.

Scegli la tua domanda prima di guardare. Se cerchi tra molte righe la variazione più grande, spesso il solo caso te ne mostrerà una.

Nel terminale, `modelshot compare BASELINE LATEST --skills` stampa i punteggi di ogni abilità in entrambi gli snapshot.

### Limiti di un confronto

Elenca ciò che può rendere ingannevole questo confronto, così come è stato trovato nei due file. Ogni riga indica qualcosa da verificare prima di fidarti della differenza.

Si trova nella scheda **Analisi** in **Come leggere questi dati**, accanto alla tabella o, in una finestra non larga, sotto. Prima leggi quante risposte sono state abbinate, per esempio **25/25 prove delle domande ripetute abbinate.**, e perché manca un intervallo. I motivi più comuni sono troppo poche domande, o risposte quasi tutte uguali. Il consiglio **Prova la dimensione Approfondito** indica la dimensione **Approfondito**. Non aiuta se sono valutate delle [domande aggiuntive](#extra-tasks), perché ognuna è un gruppo di domande nuove con una sola domanda.

Poi **Limiti di questo confronto** elenca ciò che vale qui:

| Inizio della riga | Che cosa significa per te |
| --- | --- |
| **SIMULATO** | Risposte prestabilite. Qui nulla riguarda un modello reale. |
| **INCOMPLETO** | Alcune risposte prima avevano una valutazione e ora non ce l’hanno. |
| **Escluse** | Il numero di risposte che non è stato possibile confrontare. |
| **Confronto con sé stesso** | Hai scelto due volte lo stesso snapshot. |
| **Ordine invertito** | Lo snapshot di riferimento e l’ultimo sono scambiati. Invertili. |
| **La seconda esecuzione non deriva direttamente** | L’ultimo snapshot non è nato come nuovo controllo di questo preciso snapshot di riferimento. Le domande corrispondono comunque. |
| **È presente una cronologia delle valutazioni** | In uno dei file, una persona o un giudice ha valutato una risposta. Guarda quelle risposte. |
| **Alcune domande nuove sono presenti in entrambi gli snapshot** | Alcune domande nuove erano in entrambe le esecuzioni, quindi per le domande nuove non c’è un intervallo. |
| **Il numero di operazioni delle domande nuove è diverso** | La composizione delle domande nuove è cambiata. Vedi [Operazioni delle domande nuove](#fresh-operations). |
| **I gruppi di domande nuove con metodi di valutazione misti** | Sono stati esclusi i gruppi valutati in modi diversi. |
| **I punteggi delle domande ripetute e di quelle nuove si sono allontanati ancora di più** | Il divario tra i due punteggi è cresciuto di 5 punti o più. |

L’ultima riga usa la parola contaminazione. Significa che un modello ha già visto le domande, per esempio durante l’addestramento. Un divario crescente, da solo, non lo dimostra.

Se dei gruppi sono stati esclusi, puoi confrontare in base a un solo metodo di valutazione con `modelshot compare` e la sua opzione `--method`. L’applicazione non offre questa scelta.

Un’altra riga conta i punteggi più bassi in cui era sbagliata solo la forma, per esempio **Domande ripetute: 3/9 prove con punteggio più basso hanno il contenuto corretto e violano solo il formato.** Leggi quelle risposte prima di dire che sono sbagliate.

**Impostazioni diverse** elenca ogni impostazione con il suo valore nelle due esecuzioni, per esempio `temperature from unset to 0.2`. Un’impostazione cambiata può spiegare un punteggio cambiato. L’elenco tralascia solo [Arresta dopo costo comunicato (USD)](#stop-after-reported-usd), che ogni snapshot mostra come **Soglia di spesa** se era impostato. Un prompt di sistema, una versione dell’applicazione o un nome del modello restituito diversi vengono solo segnalati, senza i valori. Se il provider non comunica nulla, Modelshot non può vedere un cambiamento da parte sua.

**Operazioni delle domande nuove per livello** chiude l’elenco. Vedi [Operazioni delle domande nuove](#fresh-operations).

Un elenco vuoto non rende sicuro un confronto. I file non mostrano tutto ciò che può essere diverso, per esempio quanto era occupato il servizio.

Nel terminale, `modelshot compare BASELINE LATEST --details` li elenca.

### Operazioni delle domande nuove

Conta quante domande nuove di ogni varietà contenevano le due esecuzioni. Se la composizione è diversa, il punteggio delle domande nuove può spostarsi senza che il modello sia cambiato.

Un’operazione è una varietà di un tipo di domanda. Le domande sui numeri interi, per esempio, chiedono un’equazione, una mediana o un numero di coppie. L’elenco si trova in fondo alla scheda **Analisi**, in **Operazioni delle domande nuove per livello**, e si presenta così:

- **Ragionamento sui numeri interi L1 / mediana · da 1 a 1**

Significa: livello 1, una domanda di questo tipo nello snapshot di riferimento e una nell’ultimo. **L1** fino a **L3** sono i [livelli](#difficulty).

Che cosa farne:

- Numeri uguali sono normali. Un nuovo controllo prevede le stesse varietà e cambia solo i numeri e le parole al loro interno.
- Numeri diversi possono comparire in snapshot di una versione precedente di Modelshot. In quel caso anche **Il numero di operazioni delle domande nuove è diverso all’interno dei livelli di difficoltà** si trova tra i [limiti](#limits-of-a-comparison). Fidati allora di più del punteggio delle domande ripetute.

Numeri uguali non provano che i due gruppi di domande fossero ugualmente difficili. L’elenco riguarda solo le domande integrate che hanno delle varietà. Manca per un benchmark che proviene da un file.

Nel terminale, anche `modelshot compare BASELINE LATEST --details` stampa questi conteggi.

### Esporta un report

Salva uno snapshot o un confronto in un unico file, una pagina web che chiunque può aprire in un browser senza rete. Scegli tu quanto testo privato contiene.

1. Apri il risultato e scegli **Esporta report**. Il pulsante manca finché due snapshot non si possono confrontare.
2. Scegli **Dati completi** o **Solo dati aggregati**.
3. Apri **Snapshot selezionati** per verificare che cosa viene incluso.
4. Scegli **Esporta snapshot in HTML…** o **Esporta confronto in HTML…**, poi una cartella e un nome. Entrambi sono già compilati, quindi puoi anche salvare subito.

La cartella è `exports` nella tua [cartella dei dati](#data-folder). Il nome è l’ora dell’esportazione in UTC, per esempio `modelshot-2026-12-22T14-05-09.123Z.html`. Così ogni report ha un nome proprio, e i nomi sono in ordine di tempo. Puoi scriverne un altro. Se ometti `.html`, viene aggiunto.

Una conferma comincia con **Report salvato in** e indica il file. Un file esistente non viene mai sostituito. In quel caso scrivi un altro nome.

| Scelta | Che cosa contiene il file |
| --- | --- |
| **Dati completi** | Domande, risposte attese, risposte, impostazioni, costo e valutazioni umane. |
| **Solo dati aggregati** | Punteggi, risposte valutate, numero di risposte per stato e le cautele di un confronto. |

All’inizio è selezionato **Dati completi**.

> Un report completo contiene dati privati: prompt, risposte, impostazioni e motivazioni delle valutazioni. Leggi tu il file prima di inviarlo a qualcuno.

**Solo dati aggregati** tralascia il modello, il costo e tutti i testi. Per un benchmark che proviene da un file dà solo i totali, senza i nomi delle sue categorie. I punteggi restano, e chi conosce il benchmark può comunque riconoscere l’esecuzione.

**Includi cronologia** c’è con **Dati completi** e all’inizio non è spuntata. Aggiunge i punteggi e le date degli snapshot completi precedenti con lo stesso benchmark, modello e impostazioni, ma non le loro risposte. Il report ne ricava un grafico. La casella è grigia con **Non c’è ancora una cronologia da aggiungere.** se ci sono meno di due snapshot di questo tipo. Gli snapshot con una valutazione umana, rivalutati, recuperati o incompleti non hanno una cronologia.

Il report è un’unica pagina con **Overview**, **Metrics** ed **Evidence**, e un pulsante **Print report**. In **Evidence** puoi cercare e filtrare le risposte. **Solo dati aggregati** non ha questa parte. Il report non carica nulla da Internet, ma richiede JavaScript, la parte di una pagina web che è un programma. Senza, per esempio in alcune anteprime, vedi una riga che ti chiede di attivarlo, e titoli senza risultati. Salva il file e aprilo in un browser.

Un report serve per essere letto. Modelshot non può aprirlo né ricontrollarlo, quindi conserva anche lo snapshot. Per un file JSON, usa il comando `modelshot export`. Vedi [Comandi per esportazione e cronologia](#export-and-history-commands).

Nel terminale, `modelshot export SNAPSHOT` lo scrive, e `--redact` lascia solo i totali.

## Benchmark

Un benchmark è un elenco di domande con le loro risposte corrette. Ogni snapshot ne usa uno, e lo ripropone in seguito per mostrare che cosa è cambiato. Questo capitolo mostra quali benchmark hai, come guardarci dentro, e come importarne uno o passarlo ad altri.

Per scrivere domande tue, vai a [Nuovo benchmark](#new-benchmark).

### Pagina Benchmark

La pagina che contiene tutti i benchmark su questo computer: quelli forniti con Modelshot, quelli che hai scritto o salvato, e un esempio pubblico. Qui nulla contatta un modello né costa denaro.

Scegli **Benchmark** nella barra laterale, oppure premi Ctrl e 2. Se non sai da dove cominciare, cerca qui il tuo caso:

| Vuoi | Scegli |
| --- | --- |
| Misurare un modello senza scrivere nulla | **Rapido**, **Standard** o **Approfondito** |
| Fare domande sulla tua materia o sul tuo lavoro | **Nuovo benchmark** |
| Usare domande che sono in un foglio di calcolo | **Nuovo benchmark**, poi **Incolla domande da un foglio di calcolo** |
| Aprire un file che qualcuno ti ha inviato | **Importa benchmark…** |
| Trovare benchmark condivisi da altre persone | **Esplora il marketplace** |
| Usare o modificare un benchmark che hai salvato | La sua riga in **La tua libreria** |
| Vedere com’è un benchmark finito | **BIG-Bench Extra Hard** |

La pagina ha tre elenchi:

- **Integrati** contiene [domande che Modelshot crea da solo](#built-in-benchmarks). Se scegli una riga, si apre un nuovo snapshot con quelle domande.
- **La tua libreria** contiene [i benchmark che hai salvato su questo computer](#your-library). Se scegli una riga, [vedi che cosa c’è dentro](#preview-a-benchmark).
- **Esempio pubblico** contiene [domande pubblicate, fornite con l’applicazione](#public-example).

Puoi visitare altre pagine e tornare. Un benchmark che stai leggendo o scrivendo è ancora lì. Per lasciarne uno che stai solo leggendo, scegli **Indietro**, oppure scegli di nuovo **Benchmark** nella barra laterale. Mentre scrivi un benchmark, questa pagina mostra la tua bozza al posto degli elenchi. **Indietro** ne esce, e chiede prima conferma se qualcosa andrebbe perso.

Nel terminale, `modelshot benchmark list` li mostra.

### Benchmark integrati

Tre serie di domande pronte che Modelshot crea sul tuo computer. Ti permettono di misurare un modello senza scrivere nulla, e si distinguono solo per il numero di domande.

| Riga | Domande | Ripetute e nuove |
| --- | --- | --- |
| **Rapido** | 12 | 6 e 6 |
| **Standard** | 50 | 25 e 25 |
| **Approfondito** | 100 | 50 e 50 |

Le domande riguardano programmazione, matematica, ragionamento, istruzioni e contesto. Quelle ripetute sono le stesse in ogni [nuovo controllo](#recheck). Quelle nuove cambiano ogni volta, quindi un modello non può conoscerle a memoria. Vedi [Punteggio delle domande ripetute](#replay-score) e [Punteggio delle domande nuove](#fresh-score).

Se scegli una riga, si apre [Nuovo snapshot](#new-snapshot) con quella dimensione selezionata. Non viene avviato né inviato nulla. Se lì era selezionato un tuo benchmark, quello integrato prende il suo posto. Le [domande aggiuntive](#extra-tasks) attivate in quel modulo si sommano ai numeri indicati sopra.

Comincia con **Rapido** per vedere come funziona tutto. Più domande richiedono più tempo, costano di più con un provider a pagamento e rendono più facile notare piccole variazioni. [Dimensione del benchmark](#benchmark-size) ti aiuta a decidere.

Queste domande non sono un file. Modelshot le genera da un numero chiamato [seed](#seed). Perciò in questa pagina non puoi aprirle, modificarle né esportarle. Puoi comunque leggere ogni domanda prima di un’esecuzione, nel modulo di un nuovo snapshot o nella pagina che chiede la tua autorizzazione. Vedi [Domande di un’esecuzione](#questions-in-a-run) e [Dettagli della richiesta](#request-details).

Nel terminale, `modelshot benchmark show quick`, `standard` o `thorough` ne descrive uno.

### La tua libreria

L’elenco dei benchmark che hai salvato su questo computer. Scegline uno per leggere le sue domande, usarlo in uno snapshot, modificarlo o condividerlo.

Un benchmark arriva qui in tre modi:

- Ne scrivi uno e scegli **Salva benchmark**. Vedi [Salva un benchmark](#save-a-benchmark).
- Apri un file o l’esempio pubblico e scegli **Aggiungi alla libreria**. Il messaggio è **Salvato nella tua libreria.**
- Ne scarichi uno dal [marketplace](#marketplace-page).

Prima del primo, l’elenco dice **Non hai ancora benchmark tuoi**.

Una riga mostra il nome, la versione, il numero di domande e da quanto tempo è stato scritto il file. Se due sembrerebbero uguali, ogni riga dice anche che cosa ha solo quel benchmark: il suo autore, oppure le sue condizioni, oppure un contrassegno del file. Il benchmark più recente è il primo. Lo seguono le altre versioni con lo stesso nome, così restano insieme. Quando salvi una modifica, la versione precedente non viene mai sostituita. Si aggiunge un’altra riga.

| Controllo | Che cosa fa |
| --- | --- |
| Una riga | Legge di nuovo il file, lo controlla e [mostra che cosa c’è dentro](#preview-a-benchmark). |
| **Aggiorna** | Legge di nuovo la cartella. Usalo dopo aver aggiunto o rimosso un file fuori dall’applicazione. |
| **Esplora il marketplace** | Apre l’[elenco pubblico](#marketplace-page) dei benchmark condivisi da altre persone. |

**Questo file non è leggibile** compare in una riga se il file è danneggiato o è stato modificato a mano. Il suo nome nell’elenco è allora il nome del file. Scegli la riga per vedere il motivo, e cercalo in [Un benchmark non viene accettato](#a-benchmark-is-not-accepted).

Ogni benchmark è un file nella cartella `benchmarks` della tua [cartella dei dati](#data-folder). La pagina non ha un pulsante per eliminarne uno. Elimina il file in quella cartella, poi scegli **Aggiorna**. Un file `.modelshot-pack` che copi nella cartella compare nell’elenco allo stesso modo.

Ogni snapshot conserva una propria copia delle domande e delle risposte che ha usato. Perciò qui puoi eliminare un benchmark e continuare a leggere, confrontare e ricontrollare gli snapshot creati con quel benchmark.

Nel terminale, `modelshot benchmark list` la mostra e `modelshot benchmark add FILE` aggiunge un benchmark.

### Importa un benchmark

Apre un file di benchmark di un’altra persona o di un altro computer, o un file di testo con domande di un foglio di calcolo. Prima vedi tutto. Non viene salvato, inviato né eseguito nulla.

1. Nella pagina **Benchmark** scegli **Importa benchmark…**. Puoi anche scrivere `import` in [Trova qualsiasi cosa](#find-anything) e premere Invio. Oppure trascina il file sulla finestra e continua dal passaggio 3.
2. La finestra **Importa benchmark** si apre nella tua cartella dei download, o nella tua cartella personale se non c’è. Dopo la prima volta si apre nell’ultima cartella che hai usato, finché non chiudi Modelshot. Seleziona il file e scegli **Apri**.
3. Guarda che cosa si apre, e decidi lì se vuoi conservarlo.

Che cosa si apre dipende dalla fine del nome del file:

| Fine del nome | Che cosa succede |
| --- | --- |
| `.modelshot-pack` | Si apre l’[anteprima](#preview-a-benchmark). Scegli **Aggiungi alla libreria** per conservare il benchmark, oppure **Usa in nuovo snapshot** per eseguirlo senza conservarlo. Se torni indietro senza fare nessuna delle due cose, non viene conservato nulla. |
| `.csv`, `.tsv` o `.txt` | Si apre la pagina [Domande da un foglio di calcolo](#questions-from-a-spreadsheet) con le domande trovate. Se stai scrivendo un benchmark, sono per quello. |
| `.xlsx`, `.xls`, `.ods` o `.numbers` | Questi non si possono aprire. Il messaggio ti chiede di salvare il foglio di calcolo come CSV, o di copiare le sue due colonne e incollarle. CSV è un formato di testo semplice che ogni programma per fogli di calcolo sa scrivere. |

La finestra elenca solo le cartelle e i file dei primi due tipi. Per vedere ogni file, apri l’elenco in basso a destra e scegli **Tutti i file**.

Modelshot legge un file come testo e non esegue mai nulla di ciò che contiene. Un file di benchmark può arrivare a 4 MiB, circa quattro milioni di lettere, e un file di testo a 1 MiB. Un file viene rifiutato se viola una regola, se è stato modificato dopo il salvataggio, o se contiene una chiave API che Modelshot conosce in questa sessione. [Un benchmark non viene accettato](#a-benchmark-is-not-accepted) spiega i messaggi.

Un file di benchmark porta con sé un checksum, un breve codice calcolato dal suo contenuto. Un checksum corrispondente mostra che il contenuto non è cambiato lungo il percorso. Non prova chi l’ha scritto, né che le risposte siano giuste, né che tu possa passarlo ad altri.

Nel terminale, usa `modelshot benchmark add FILE`.

### Esempio pubblico

Un benchmark finito, con 30 domande di ragionamento pubblicate, fornito con l’applicazione. Aprilo per vedere un benchmark completo, oppure eseguilo per un test più difficile di quelli integrati.

La riga è **BIG-Bench Extra Hard**. Se la scegli, si apre l’[anteprima](#preview-a-benchmark) e non viene scaricato nulla. Il suo nome nell’anteprima, in un nuovo snapshot e nei risultati è `BBEH-Modelshot-30`.

BIG-Bench Extra Hard, o BBEH, è una raccolta pubblica di domande difficili. Questa selezione ne ha 10 di aritmetica in più passaggi, 10 sulle posizioni nello spazio e 10 sull’ordine nel tempo. Hanno tutte il livello 3 e sono controllate come [Risposta breve](#how-to-check-the-reply). Ogni snapshot pone le stesse 30 domande, e ognuna vale 3,33 punti di un punteggio su 100.

Che cosa sapere prima di eseguirlo con un modello reale:

- Le domande sono lunghe. Un’esecuzione invia circa 27.000 [token](#words-used-in-the-app) di testo, prima di qualsiasi risposta. È una stima con quattro lettere per ognuno. Un provider a pagamento li addebita.
- Un modello può aver bisogno di una risposta lunga per risolverne una. Una risposta troncata non riceve una valutazione. Se succede, aumenta il [limite di token di output](#output-token-cap).
- Le domande non chiedono una riga che dica `The answer is:`, ma il controllo ne cerca una. Senza quella riga, può essere giusta solo una risposta la cui prima riga contiene la risposta e nient’altro. Inserisci `End your reply with one line in this form: The answer is: X` nel [prompt di sistema](#system-prompt), e mantienilo uguale in ogni esecuzione.
- Le domande sono pubbliche. Un modello può averle viste durante l’addestramento, quindi un punteggio alto può essere memoria.
- La selezione è piccola e non ufficiale. Non confrontare il suo punteggio con risultati pubblicati, e non leggerlo come una misura di capacità generale.

Le domande appartengono ai loro autori e sono condivise con licenza [CC BY 4.0](https://creativecommons.org/licenses/by/4.0/). Se modifichi una copia o la passi ad altri, conserva l’autore, le condizioni di riutilizzo e il testo sulla fonte. Quel testo chiede di tenere le domande fuori dai dati di addestramento.

Nel terminale, `modelshot benchmark show example` lo descrive, e `modelshot snapshot --pack example` lo usa.

### Anteprima di un benchmark

Mostra tutto ciò che contiene un benchmark prima che tu lo usi: chi l’ha scritto, ogni domanda, ogni risposta corretta e come viene controllata una risposta. Leggerlo non invia nulla.

La pagina **Benchmark** si apre quando scegli una riga della tua libreria o l’esempio pubblico, apri un file di benchmark, o ne salvi uno che hai scritto. Mostra anche le domande di un benchmark del marketplace.

| Pulsante | Che cosa fa |
| --- | --- |
| **Usa in nuovo snapshot** | Apre [Nuovo snapshot](#new-snapshot) con questo benchmark selezionato. Non parte nulla e non viene ancora inviato nulla. |
| **Aggiungi alla libreria** | Conserva una copia su questo computer. Il pulsante manca quando questo preciso benchmark è già nella [tua libreria](#your-library). |
| **Modifica** | Apre una copia nell’[editor](#benchmark-editor), per modificarla o per prendere solo alcune delle sue domande. Questa versione resta com’è. |
| **Indietro** | Torna al marketplace se provieni da lì. Altrimenti torna alla tua bozza se ne stai scrivendo una, e agli elenchi in caso contrario. |

Dall’alto verso il basso vedi:

- Il nome, la versione e il numero di domande.
- L’autore e le condizioni di riutilizzo.
- Se ogni snapshot pone le stesse domande, oppure ripete una variante di ogni domanda e ne pone un’altra che cambia. Vedi [Più varianti di una domanda](#several-versions-of-a-question).
- **Fonte e verifica**, chiuso all’inizio: da dove provengono le domande, come sono state selezionate, un numero chiamato **Seed di campionamento** e il checksum. Il seed è un numero che alcuni autori usano per scegliere le domande. È **non specificato** se non ce n’è uno. **SHA-256 verificato** significa che il contenuto corrisponde al suo checksum. Non prova chi l’ha scritto.
- **Condividi una copia**, chiuso all’inizio: il pulsante per [esportare](#export-a-benchmark) il benchmark, e quello per [pubblicarlo](#publish-a-benchmark). Il secondo compare dopo che hai aperto la pagina **Marketplace**.
- **Domande**: una riga per ogni domanda, con la sua prima riga e come viene controllata una risposta. Scegli una riga per aprirla.

Una riga aperta mostra l’argomento, l’abilità, il livello e l’ID della domanda. L’abilità viene tralasciata se è uguale all’argomento. Seguono la domanda intera come la riceve il modello, la risposta corretta e la spiegazione. Il modello riceve solo la domanda. Una domanda giudicata da una persona elenca anche **Che cosa deve fare una buona risposta**. I due pulsanti a destra copiano la domanda e la risposta. Un testo lungo viene tagliato, con un link per mostrarlo tutto.

**Questo file non ha un proprio checksum. Verifica l’autore e le condizioni di riutilizzo.** compare per un file che un altro programma ha scritto senza riconoscimenti. Puoi usarlo com’è. Se scegli **Modifica** e salvi, riceve dei riconoscimenti e un checksum. Compila prima i riconoscimenti, perché l’editor può inserirvi solo `Unknown` e `Check original terms`.

Dopo **Usa in nuovo snapshot**, il nome del benchmark si trova nel quarto riquadro in **Benchmark** nel modulo. [Domande aggiuntive](#extra-tasks), [Difficoltà](#difficulty) e [Ricorda scelte](#save-defaults) riguardano le domande integrate, quindi sono nascoste. Per non usare più il tuo benchmark, scegli una delle dimensioni pronte. Il modulo dimentica il benchmark quando chiudi Modelshot, quindi aggiungilo alla tua libreria.

Per eseguire solo una parte di un benchmark grande, scegli **Modifica**, togli la spunta alle domande che non vuoi e scegli **Salva nuova versione**.

> Se stai scrivendo un altro benchmark e non l’hai salvato, **Modifica** non lo apre. La tua bozza non salvata torna sullo schermo e chiede **Uscire senza salvare? Quello che hai scritto andrà perso.** Se ti serve, scegli **Continua a modificare** e salva prima la bozza.

Nel terminale, usa `modelshot benchmark show NAME --questions`.

### Esporta un benchmark

Scrive un benchmark in un unico file, così un’altra persona o un altro computer può porre esattamente le stesse domande. Modelshot non invia il file da nessuna parte.

1. Apri l’[anteprima](#preview-a-benchmark) del benchmark. Una tua bozza va prima [salvata](#save-a-benchmark).
2. Apri **Condividi una copia** e scegli **Esporta benchmark…**.
3. La finestra **Esporta benchmark** propone la cartella `exports` della tua [cartella dei dati](#data-folder) e un nome formato dal nome e dalla versione del benchmark, per esempio `Capitals-1.modelshot-pack`. Puoi scriverne un altro. Se ometti la fine del nome `.modelshot-pack`, Modelshot la aggiunge.
4. Scegli **Salva**. Il messaggio **Benchmark salvato in** indica dove si trova il file.

Decidi tu come consegnare il file. L’altra persona lo apre con [Importa benchmark…](#import-a-benchmark). Per offrirlo invece a tutti, vedi [Condividi un tuo benchmark](#share-your-own-benchmark).

Un file esistente non viene mai sostituito. Se il nome è già in uso, **Salva** resta grigio, e **Esiste già un file con questo nome** compare quando tieni il puntatore sul pulsante. In quel caso scrivi un altro nome. Il nome proposto è sempre libero nella cartella `exports`. Se esporti di nuovo la stessa versione, riceve un numero, come in `Capitals-1-2.modelshot-pack`.

Se scrivi un nome già in uso senza la fine del nome, quella finestra si chiude e un messaggio sopra la pagina dice **esiste già. Scegli un nuovo nome per conservare l’originale.** Scegli di nuovo **Esporta benchmark…** e scrivi un altro nome.

> Il file contiene ogni domanda, risposta corretta, spiegazione e criterio di giudizio, e i tuoi riconoscimenti, in testo leggibile. Verifica che non contenga informazioni private. Verifica anche di poter condividere ciò che hai copiato da altri.

Il file non contiene le tue chiavi API, le tue impostazioni, né risposte o risultati di un modello. Se il testo del benchmark contiene una chiave API che Modelshot conosce in questa sessione, l’esportazione viene rifiutata.

Quando un benchmark è pubblico, le sue risposte possono finire nell’addestramento di un modello. Tieni un test per te se vuoi potertene fidare a lungo.

Nella riga di comando, `--pack` accetta lo stesso file. Vedi [Comandi per creare e ripetere snapshot](#capture-and-repeat-commands).

Nel terminale, usa `modelshot benchmark export NAME --out FILE`.

## Marketplace

### Pagina Marketplace

Un elenco pubblico di benchmark condivisi da altre persone. Puoi leggere che cosa verifica ognuno e scaricarlo nella tua libreria. È gratuito e non richiede un account.

Un benchmark è una serie di domande con le risposte attese. Per aprire l’elenco, scegli **Marketplace** nella barra laterale o premi Ctrl e 4. Anche **Esplora il marketplace** nella pagina [Benchmark](#benchmarks-page) porta qui.

Ogni riga mostra il titolo di un benchmark, una breve descrizione, quante domande ha, la loro lingua e l’autore. In un marketplace con account mostra anche il voto e il numero di download. L’etichetta **Nella tua libreria** indica quelli che hai già. Le ultime aggiunte sono le prime. Un benchmark con più versioni ha una sola riga, per la versione più recente. Scegli una riga per [guardarlo](#look-at-a-shared-benchmark).

| Pulsante | Che cosa fa |
| --- | --- |
| **Aggiorna** | Legge subito di nuovo l’elenco pubblico. Dice **Lettura…** finché l’elenco non è arrivato. |
| **Riprova** | Compare quando non è stato possibile leggere l’elenco, e lo richiede ancora una volta. |
| **Mostra altri 60** | Compare sotto le righe se corrispondono più di 60 benchmark. Verso la fine il numero è più piccolo. |
| **Pubblica benchmark** | Apre il modulo per [pubblicarne uno tuo](#publish-a-benchmark). |
| **Accedi** o **Il tuo account** | Apre la pagina per [accedere](#sign-in-to-a-marketplace), o [il tuo account](#marketplace-account). |

Un [elenco tuo](#share-your-own-benchmark) non ha account, quindi lì gli ultimi due mancano.

Modelshot non legge nulla dal marketplace prima che tu apra questa pagina. Allora richiede l’elenco se non ne ha uno, o se l’ultimo è vecchio di più di un giorno. Conserva l’ultimo elenco nella cartella `marketplace` della tua [cartella dei dati](#data-folder), quindi puoi leggere la pagina anche senza connessione. Puoi eliminare quella cartella in qualsiasi momento. Se hai effettuato l’accesso a un marketplace, così ti disconnetti su questo computer.

> L’elenco, i file e i voti provengono da `api.modelshot.dev`, il server del marketplace. Vede il tuo indirizzo di rete e che cosa richiedi, e conta quante volte viene scaricato ogni benchmark, ma non da chi. Mentre guardi, non viene inviata nessuna tua chiave, nessuno snapshot e nessun benchmark tuo.

| Messaggio | Che cosa significa |
| --- | --- |
| **Il marketplace non è disponibile** | Non è stato possibile leggere l’elenco e non c’è una copia precedente. Il testo sotto indica il motivo. |
| **Verifica la connessione a Internet e riprova.** | L’indirizzo non ha risposto. Un elenco precedente resta nella pagina, con una frase come **Questo elenco è stato letto 1 giorno fa.** Dopo 30 giorni indica la data. |
| **Al suo indirizzo non è ancora pubblicato nulla, oppure questo benchmark è stato rimosso.** | L’indirizzo ha risposto, ma il file non c’è. |
| **Ha ricevuto troppe richieste. Riprova tra qualche minuto.** | Aspetta prima di scegliere di nuovo il pulsante. |
| **3 benchmark richiedono una versione più recente di Modelshot.** | Questi vengono tralasciati. Gli altri funzionano come sempre. |
| **Qui non c’è ancora nulla** | L’elenco è stato letto, ma non contiene benchmark che questa versione possa mostrare. |

Un gruppo di lavoro può avere un proprio elenco. Imposta la variabile `MODELSHOT_MARKETPLACE` su un indirizzo `https` o su una cartella prima di avviare l’applicazione. Al posto di **api.modelshot.dev**, l’ultima riga della pagina indica allora il sito web, o dice che l’elenco proviene da una cartella su questo computer. [Condividi un tuo benchmark](#share-your-own-benchmark) spiega come creare una cartella di questo tipo.

Nel terminale, `modelshot marketplace list` mostra lo stesso elenco.

### Trova un benchmark condiviso

Un campo di ricerca e due elenchi riducono il marketplace ai benchmark che ti servono. Cambiano solo l’elenco sul tuo computer e non inviano nulla.

| Controllo | Che cosa fa | All’inizio |
| --- | --- | --- |
| **Cerca benchmark** | Mantiene i benchmark che contengono ogni parola che scrivi | Vuoto |
| **Qualsiasi lingua** | Mantiene una sola lingua delle domande | Tutte le lingue |
| **Qualsiasi argomento** | Mantiene un solo argomento, per esempio **Planning** | Tutti gli argomenti |
| **Più recenti** | Cambia l’ordine in **Più scaricati** o **Voto più alto**. Compare solo in un marketplace con account. | Più recenti |

La ricerca legge il titolo, la descrizione, l’autore, la lingua in inglese, gli argomenti, le abilità e il nome breve di ogni benchmark. Non legge le domande. L’ordine delle parole, le maiuscole e gli accenti non contano, e basta una parte di una parola. Per esempio, `sql english` trova un benchmark su SQL in inglese, e `comprension` trova un titolo con la parola spagnola “comprensión”.

Il numero dopo una lingua o un argomento dice quanti benchmark dell’intero elenco ce l’hanno. Gli altri filtri non cambiano quel numero. Gli argomenti con più benchmark sono i primi, e ne vengono offerti al massimo 40. Ogni elenco compare solo se c’è più di una lingua o più di un argomento tra cui scegliere.

I tre filtri agiscono insieme. Una riga resta solo se li soddisfa tutti. **Nessun risultato** significa che non lo fa nessun benchmark. Usa meno parole, oppure scegli **Rimuovi filtri** per vedere di nuovo tutto.

I filtri restano come sono mentre guardi un benchmark e torni. Dopo il prossimo avvio sono di nuovo vuoti.

Nel terminale, usa `modelshot marketplace list --search WORDS`, `--topic NAME` o `--language en`.

### Guarda un benchmark condiviso

La pagina di un benchmark condiviso dice che cosa verifica, come vengono valutate le sue risposte, chi l’ha scritto e qual è la sua prima domanda. Puoi leggerla prima di scaricare qualcosa.

| Riga | Che cosa dice |
| --- | --- |
| **Domande** | Quante sono, e quante l’autore definisce facili, medie e difficili. Sono i [livelli](#difficulty) 1, 2 e 3. |
| **Lingua** | La lingua delle domande. |
| **Valutazione** | Come le risposte ottengono i loro punti. Un benchmark può usare più di un modo. |
| **Autore** | Il nome indicato dall’autore. Nessuno l’ha verificato. |
| **Autore precedente** | Chi ha scritto le domande in origine, se il file lo dice. |
| **Condizioni di riutilizzo** | Che cosa puoi fare con il testo. Vedi [Condividi un tuo benchmark](#share-your-own-benchmark). Le condizioni che le domande avevano già valgono ancora e si trovano anche qui. |
| **Versione** | La versione, il giorno in cui è stata aggiunta all’elenco e la dimensione del file. |

Dopo il numero di domande leggi una di queste due frasi. **Sono le stesse in ogni snapshot.** significa che un nuovo controllo ripete tutte le domande e non ne aggiunge di nuove. **Ognuna ha delle varianti, quindi un nuovo controllo può porne di nuove.** significa che ogni domanda esiste in più varianti, quindi ottieni anche un [Punteggio delle domande nuove](#fresh-score).

I modi di valutare sono quelli che puoi scegliere quando [scrivi un benchmark](#how-to-check-the-reply):

| In Valutazione | Che cosa conta |
| --- | --- |
| **Testo identico** | L’intera risposta deve essere la risposta attesa, lettera per lettera. |
| **Campi JSON** | La risposta è un elenco di valori con un nome, e ogni valore conta. |
| **Risposta breve** | Conta solo la risposta finale, quindi un modello può prima ragionare e finire con “The answer is:”. |
| **Giudicata da una persona** | Ogni risposta viene giudicata in base ai suoi criteri, da te o da un modello che scegli tu. |

**Pubblicato da** indica la persona su GitHub che ha inviato il benchmark, e **Download** conta quante volte è stato scaricato. Che cosa ne pensano gli altri si trova sotto, in **Voti**. Un [elenco tuo](#share-your-own-benchmark) non ha account, quindi lì tutto questo manca. Con un account, in questa pagina puoi anche [votare](#rate-a-shared-benchmark) un benchmark.

Sotto le righe c’è **Prima domanda**, senza la sua risposta. Una domanda lunga viene tagliata. Il pulsante accanto al titolo la copia.

- **Leggi tutte le domande** apre ogni domanda con la sua risposta attesa nell’[anteprima](#preview-a-benchmark). Se il benchmark non è nella tua libreria, Modelshot scarica il file per questo e non lo conserva. **Indietro** torna a questa pagina.
- **Scarica** aggiunge il benchmark alla tua libreria. Vedi [Scarica un benchmark condiviso](#download-a-shared-benchmark).
- **Segnala un problema** avvisa i moderatori di una risposta sbagliata, di un testo copiato o di dati privati. Vedi [Segnala un benchmark condiviso](#report-a-shared-benchmark). Il pulsante manca in un elenco tuo.
- **Indietro** torna all’elenco.

Modelshot controlla che il file sia integro. Non può controllare che ogni risposta sia giusta, che una domanda sia equa o che il testo appartenga all’autore. Leggi le domande prima di fare affidamento su un punteggio.

Nel terminale, usa `modelshot marketplace show NAME`.

### Scarica un benchmark condiviso

Salva un benchmark condiviso nella tua libreria, dopo aver controllato che il file sia completo e sia quello descritto nell’elenco. È gratuito e non avvia nessuna esecuzione.

1. Apri il benchmark nel marketplace e scegli **Scarica**. Il pulsante dice **Download in corso…** finché il file non è arrivato. Nel frattempo puoi lasciare la pagina. Se poi il download non riesce, il messaggio indica il benchmark: **Salvataggio nella tua libreria non riuscito: Reading SQL queries.**
2. Leggi il messaggio **è nella tua libreria**, che comincia con il titolo del benchmark.
3. Scegli **Usa in nuovo snapshot**, che prende il posto di **Scarica**. Apre [Nuovo snapshot](#new-snapshot) con questo benchmark selezionato. Non sceglie un modello, non dà un’autorizzazione e non invia domande.

Il benchmark funziona poi senza connessione. Lo trovi anche in [La tua libreria](#your-library).

Prima di salvare qualcosa, Modelshot confronta il checksum del file con quello dell’elenco. Un checksum è un codice che rivela un file modificato. Il file può avere al massimo 4 MiB, deve corrispondere alla sua descrizione e deve superare gli stessi controlli di un [benchmark importato](#import-a-benchmark). Contiene domande, risposte e regole di valutazione, mai un programma.

Apri **Nome e verifica** in fondo alla pagina per vedere tre dettagli:

- Il nome breve, per esempio `read-sql`. Lo usa la [riga di comando](#marketplace-commands), e la tua libreria e i tuoi snapshot lo mostrano al posto del titolo.
- La versione.
- **SHA-256**, il checksum preso dall’elenco.

Il checksum scopre un file danneggiato o scambiato. Non prova chi ha scritto il benchmark.

Se l’autore pubblica una nuova versione, la pagina offre di nuovo **Scarica**. La nuova versione diventa una seconda voce nella tua libreria, e quella vecchia resta. Due snapshot si possono confrontare solo se entrambi hanno usato la stessa versione, quindi conserva quella vecchia finché vuoi ripeterla.

| Messaggio | Che cosa fare |
| --- | --- |
| **è diverso da quello dell’elenco. Aggiorna l’elenco e riprova.** | Torna indietro, scegli **Aggiorna** e scarica di nuovo. Se il messaggio si ripresenta, il file non è quello descritto nell’elenco. Non usarlo. |
| **il suo contenuto non corrisponde alla descrizione.** | Non usarlo, e [segnalalo](#report-a-shared-benchmark). |
| **il file è più grande del previsto.** | Come sopra. Non è stato salvato nulla. |
| **richiede una versione più recente di Modelshot.** | Installa una versione più recente. |
| **Verifica la connessione a Internet e riprova.** | Non è stato salvato nulla. Scegli di nuovo **Scarica** più tardi. |

> Un’esecuzione con un provider cloud invia a quel provider le domande del benchmark e può costare denaro. Il download, da solo, non fa nessuna delle due cose.

Nel terminale, usa `modelshot marketplace get NAME`.

### Condividi un tuo benchmark

Dai un tuo benchmark ad altre persone come file, oppure inseriscilo in un elenco che un gruppo di lavoro legge. Modelshot non lo pubblica mai al posto tuo, quindi nulla diventa pubblico senza un tuo passaggio.

Ci sono tre modi:

- **Il marketplace.** Chiunque lo usi può trovare il tuo benchmark, e lo pubblichi dall’applicazione. Vedi [Pubblica un benchmark](#publish-a-benchmark).
- **Un file per persone che conosci.** Apri il benchmark in [La tua libreria](#your-library), poi scegli **Condividi una copia** ed **Esporta benchmark…**. Invia il file come preferisci. Gli altri lo aprono con **Importa benchmark…**. Vedi [Esporta un benchmark](#export-a-benchmark).
- **Un elenco tuo.** Una cartella su un disco condiviso o su un server web funziona come un marketplace. I passaggi sono qui sotto.

Per creare un elenco tuo ti serve la [riga di comando](#command-line-basics):

1. Esporta il benchmark. Leggi ancora una volta tutte le sue domande, risposte, spiegazioni e criteri.
2. Crea una cartella vuota per l’elenco, per esempio `my-marketplace`.
3. Descrivi il benchmark con `modelshot marketplace prepare`. Gli dai un titolo, un riassunto, degli argomenti, il tuo nome come autore e le condizioni di riutilizzo.
4. Aggiungi il file descritto con `modelshot marketplace accept`. A quel punto il benchmark è nell’elenco.
5. Di’ agli altri di impostare `MODELSHOT_MARKETPLACE` sulla cartella o sul suo indirizzo `https`. Trovano il benchmark in **Marketplace**.

[Comandi per il marketplace](#marketplace-commands) contiene un esempio e tutte le opzioni.

Le condizioni di riutilizzo dicono agli altri che cosa possono fare con il tuo testo. Scegline una di queste cinque:

| Condizioni | Che cosa consentono |
| --- | --- |
| `CC-BY-4.0` | Chiunque può usarlo e modificarlo se cita l’autore. È il valore predefinito. |
| `CC0-1.0` | Chiunque può usarlo e modificarlo senza condizioni. |
| `CC-BY-SA-4.0` | Come la prima, e le modifiche condivise richiedono le stesse condizioni. |
| `MIT` | Condizioni pensate per il software. L’avviso di copyright deve restare. |
| `Apache-2.0` | Condizioni pensate per il software, con l’autorizzazione a usare i brevetti. |

Applica queste condizioni solo a un testo che hai scritto tu o che puoi passare ad altri. Se il file indica già un autore o altre condizioni, Modelshot li conserva accanto ai tuoi. **Uso privato** e **Verifica le condizioni originali** non sono condizioni di riutilizzo, quindi le tue prendono il loro posto.

> Chiunque possa leggere l’elenco può leggere ogni domanda, risposta attesa, spiegazione e criterio, e anche il tuo nome come autore, la fonte e le condizioni. Le copie che altre persone hanno scaricato restano a loro quando rimuovi il benchmark.

I tuoi snapshot, i risultati, le chiavi e gli altri benchmark non fanno parte del file. `prepare` rifiuta un testo che sembra una chiave API e segnala indirizzi email e cartelle di un computer personale. Non può trovare tutto ciò che è privato, quindi leggi tu stesso il testo.

Due cose da sapere prima di condividere:

- Le risposte di un benchmark pubblico possono finire nell’addestramento di un modello. Il benchmark misura allora la memoria. Non pubblicare un test di cui vuoi poterti fidare a lungo.
- Un nome d’autore diverso o altre condizioni rendono la copia condivisa un benchmark a sé. I suoi snapshot non si possono confrontare con quelli del tuo primo file. Scarica la copia condivisa e da quel momento usa quella.

Nel terminale, `modelshot marketplace prepare BENCHMARK` descrive un benchmark e scrive il file che un elenco pubblica. `modelshot marketplace accept` lo aggiunge a una cartella. `modelshot marketplace publish` lo invia a un marketplace con account, come spiega il prossimo capitolo.

## Pubblica e vota i benchmark

Con un account nel marketplace pubblichi i tuoi benchmark, voti quelli degli altri e vedi le tue segnalazioni. Questo capitolo segue questo percorso, dal primo accesso al lavoro di un moderatore. Per cercare, leggere e scaricare un benchmark non serve mai un account.

Un [elenco tuo](#share-your-own-benchmark) non ha account, quindi lì i pulsanti di questo capitolo mancano. Puoi comunque cercare e scaricare i suoi benchmark.

### Accedi a un marketplace

Accedi con il tuo account GitHub, sulla pagina di GitHub e con un breve codice. Modelshot non vede mai la tua password.

1. Nella pagina **Marketplace** scegli **Accedi**, e poi **Continua con GitHub**. Compare un codice.
2. Scegli **Copia il codice e apri GitHub**. Il tuo browser apre `https://github.com/login/device`. Incolla lì il codice.
3. GitHub mostra quale applicazione fa la richiesta. Continua solo se dice **Modelshot Marketplace** e se hai avviato tu stesso l’accesso poco fa. Chiede soltanto i tuoi dati pubblici.
4. Torna a Modelshot. La pagina continua da sola.

> Non inserire mai un codice che qualcuno ti ha inviato. Con quel codice, quella persona avrebbe accesso come se fosse te.

Il marketplace viene a sapere il tuo nome e il tuo numero GitHub, e la data in cui ti sei iscritto a GitHub. Gli altri vedono il tuo nome accanto a ciò che pubblichi e voti. Se GitHub rifiuta il codice, o se il codice è scaduto, scegli di nuovo **Continua con GitHub** per averne uno nuovo.

L’accesso resta attivo per 90 giorni, anche nel terminale sullo stesso computer. È un file privato nella cartella `marketplace` della tua [cartella dei dati](#data-folder), e viene inviato solo al marketplace che l’ha dato.

**Disconnetti** in **Il tuo account** lo termina su questo computer, anche senza connessione. Se l’accesso è attivo su più computer, la pagina lo dice e offre **Disconnetti ovunque**. Usalo quando un computer è stato perso o è condiviso. Se la risposta non arriva, la pagina dice che l’operazione potrebbe essere riuscita, e legge di nuovo il tuo account per mostrare com’è adesso.

Nel terminale: `modelshot marketplace login`, `modelshot marketplace logout` e `modelshot marketplace logout --everywhere`.

### Account del marketplace

La pagina del tuo account mostra i benchmark, i voti e le segnalazioni che nel marketplace portano il tuo nome, e ti permette di ritirarli.

Scegli **Il tuo account** nella pagina **Marketplace**. Ha fino a tre elenchi:

- **I tuoi benchmark** contiene ogni versione che hai inviato, con il suo stato. **In attesa di approvazione** significa che una persona deve ancora leggerla. **Nascosto da un moderatore** è accompagnato dal motivo.
- **I tuoi voti** contiene le tue stelle e i tuoi commenti.
- **Le tue segnalazioni** contiene le segnalazioni che hai inviato con il tuo nome, e dice se un moderatore le ha chiuse.

**Elimina…** accanto a un voto o a una segnalazione chiede ancora una volta conferma prima di eliminarli. Per un voto nascosto da un moderatore, al suo posto c’è **Elimina il testo…**, che lascia le stelle nascoste.

**Ritira…** ritira una versione. Nessuno può più scaricarla, ma le copie che le persone hanno già restano a loro. Una versione che era pubblica resta nel tuo elenco e non si può riutilizzare, quindi una correzione richiede un numero di versione più alto, per esempio 1.1 dopo 1.0. Anche un voto nascosto da un moderatore resta nell’elenco dopo che l’hai eliminato.

**Elimina il tuo account** rimuove il tuo nome, i tuoi voti e ogni benchmark che hai pubblicato lì, subito e per sempre. I nomi dei benchmark che erano pubblici restano occupati, anche per te, così nessuno può spacciarsi per te. Su questo computer non cambia nulla. **Che cosa resta dopo** apre la pagina del marketplace che elenca il resto. Se non arriva una risposta, Modelshot guarda di nuovo il tuo account. Se non c’è più, si apre la pagina **Accedi**, che avverte che con un accesso verrebbe creato un nuovo account.

Se un moderatore ha chiuso il tuo account, puoi ancora vederlo ed eliminare ciò che contiene. Non puoi più pubblicare né votare. La pagina con le condizioni dice come presentare un’obiezione.

Nel terminale: `modelshot marketplace account`, `modelshot marketplace withdraw NAME VERSION` e `modelshot marketplace delete-account`.

### Pubblica un benchmark

La pubblicazione inserisce uno dei tuoi benchmark nel marketplace, dove chiunque può leggere ogni domanda e risposta, scaricarlo e votarlo.

Nulla lascia questo computer finché alla fine non scegli **Pubblica**.

> Le copie che altri hanno scaricato restano a loro. Leggi ancora una volta le tue domande prima di pubblicare, e cerca nomi, indirizzi e testo che appartiene al tuo datore di lavoro o ai tuoi clienti.

1. Salva il benchmark nella [tua libreria](#your-library).
2. Nella pagina **Marketplace** scegli **Pubblica benchmark**, e selezionalo dall’elenco. **Pubblica nel marketplace…** in **Condividi una copia** di un benchmark porta allo stesso modulo.
3. Descrivilo. Le persone cercano nel titolo, nella frase su che cosa verifica e negli argomenti.
4. Scegli che cosa possono farne gli altri, spunta entrambe le caselle e scegli **Pubblica**.

| Campo | Che cosa accetta |
| --- | --- |
| **Titolo** | Da 3 a 80 caratteri, senza spazi all’inizio o alla fine. Nessun altro benchmark può avere lo stesso. |
| **Che cosa verifica, in una o due frasi** | Da 20 a 280 caratteri |
| **Argomenti, separati da virgole** | Da 1 a 5, per esempio `math, everyday life` |
| **Lingua delle domande** | La lingua in cui sono scritte. All’inizio è l’inglese, e le persone la usano come filtro. |
| **Autore, visibile a tutti** | Un nome a tua scelta. Il tuo nome GitHub compare in ogni caso come quello di chi pubblica. |
| **Che cosa possono farne gli altri** | Le condizioni di riutilizzo. Vedi [le cinque che puoi scegliere](#share-your-own-benchmark). |
| **Nome** e **Versione** | Lettere senza accenti, cifre, trattini, trattini bassi e punti. Una volta pubblicato, il nome è tuo. |

**Guarda prima questo** elenca indirizzi email, percorsi personali e testo che sembra una chiave. Una chiave blocca la pubblicazione. Lo stesso vale per una chiave API che hai inserito da quando hai avviato Modelshot, qualunque aspetto abbia. Il resto lo giudichi tu. Nessun controllo trova tutto.

Se il benchmark indica un altro autore o altre condizioni, quei riconoscimenti restano nel file, e il modulo lo dice. Spunta **È opera mia** solo se anche il nome precedente è tuo.

Finché una persona non ha approvato uno dei tuoi benchmark, tutto ciò che invii resta in attesa, al massimo tre versioni alla volta. Trovi la risposta in **Il tuo account**. Dopo, quelli nuovi compaiono subito, a meno che un moderatore non abbia dovuto nascondere in precedenza qualcosa di tuo o le stesse domande.

Una versione pubblicata non cambia mai. Per correggerla, pubblicala di nuovo con lo stesso nome e un numero di versione più alto, per esempio 1.1 dopo 1.0. Un account può pubblicare 10 versioni al giorno e avere 10 MB in tutto, e un singolo file può arrivare a 1 MB.

Nel terminale: `modelshot marketplace prepare` scrive il file e `modelshot marketplace publish` lo invia. Vedi [Comandi per l’account del marketplace](#marketplace-account-commands).

### Vota un benchmark condiviso

Dai a un benchmark da una a cinque stelle, e di’ in poche parole che cosa andava bene o male. Il tuo voto aiuta gli altri a scegliere, ed è pubblico con il tuo nome GitHub.

Apri un benchmark nella pagina **Marketplace** e scendi fino a **Voti**. Scegli le stelle, scrivi se vuoi un commento di al massimo 500 caratteri, e scegli **Pubblica il mio voto**. Puoi cambiarlo in qualsiasi momento. **Elimina…** chiede ancora una volta conferma prima di eliminarlo.

- Vota solo i benchmark che hai usato. Le stelle riguardano le domande, non il modello che ha risposto.
- Non puoi votare un tuo benchmark.
- Il tuo account GitHub deve avere almeno 30 giorni.
- Un moderatore può nascondere un commento che viola le condizioni. Vedi il motivo al suo posto, e in **Il tuo account**.

L’elenco dei benchmark mostra un nuovo voto entro circa dieci minuti. **Voto più alto** tiene conto anche di quanti voti ci sono, quindi un solo voto da cinque stelle pesa meno di molti voti buoni.

I voti sono opinioni. Leggi tu stesso le domande prima di fare affidamento su un punteggio.

Nel terminale: `modelshot marketplace rate`, `modelshot marketplace unrate` e `modelshot marketplace ratings`.

### Segnala un benchmark condiviso

Avvisa i moderatori di una risposta sbagliata, di un’opera copiata, di dati privati o di qualcosa di dannoso. Puoi farlo senza un account, e chi ha pubblicato il benchmark non viene a sapere chi l’ha segnalato.

Apri il benchmark nella pagina **Marketplace**, scegli **Segnala un problema** in fondo, seleziona il motivo e scrivi che cosa non va. Indica la domanda, così è possibile trovarla. **Invia segnalazione** è pronto dopo 10 caratteri.

Se hai effettuato l’accesso, la tua segnalazione porta il tuo nome GitHub, che vedono solo i moderatori. Togli la spunta a **Inviala con il mio nome GitHub** per ometterlo. Puoi eliminare una segnalazione con il tuo nome in **Il tuo account**. Una segnalazione senza nome non si può eliminare, perché nessuno può sapere che è tua.

Una persona legge ogni segnalazione. Una segnalazione che ha avuto risposta viene eliminata 90 giorni dopo.

Un elenco tuo non ha questo pulsante, quindi avvisa la persona che lo gestisce.

Nel terminale: `modelshot marketplace report` e `modelshot marketplace unreport`.

### Pagina Moderazione

I moderatori leggono i nuovi benchmark prima che compaiano, e rispondono alle segnalazioni degli altri. Nessun altro vede questa pagina.

Scegli **Moderazione** in **Il tuo account**. La pagina ha due elenchi.

**In attesa di approvazione** contiene tutto ciò che proviene da account senza un benchmark approvato. I benchmark successivi di un account aspettano qui solo se un moderatore ha dovuto nascondere in precedenza qualcosa di suo o le stesse domande. **Leggi tutte le domande** ne apre uno, e solo allora puoi scegliere **Approva**. Così viene pubblicato esattamente il file che hai letto. Se nel frattempo chi lo ha inviato lo ha cambiato, la pagina lo dice e lo leggi di nuovo. Non puoi approvarne uno se un altro benchmark pubblico ha già il suo titolo o le sue domande. **Rifiuta…** chiede il motivo, e Modelshot non può annullare l’operazione.

**Segnalazioni** contiene le segnalazioni aperte, con quelle sulla stessa versione raggruppate. **Nascondilo…** toglie il benchmark dal marketplace e chiude le segnalazioni aperte su ciò che nasconde. Scegli **Nascondi tutte le versioni** se il problema riguarda tutte. **Chiudi segnalazioni** risponde alle segnalazioni e non cambia nient’altro.

Modelshot non può annullare questa operazione. Un benchmark nascosto torna solo se chi lo ha pubblicato invia una versione corretta e tu la approvi.

**Nascondi…** accanto a un voto nel marketplace nasconde quel voto. Modelshot non può annullare nemmeno questo.

Un motivo ha almeno 10 caratteri, e la persona interessata lo legge. Di’ che cosa non va e che cosa lo sistemerebbe.

**Chiudi account…** nasconde tutto ciò che un account ha pubblicato e votato e chiude le segnalazioni aperte che lo riguardano. Quella persona non può più partecipare. Modelshot non può annullare questa operazione. Usala per abusi ripetuti o gravi. Qui non puoi chiudere il tuo account.

Nel terminale: `modelshot marketplace moderate`, con `list`, `read`, `approve`, `hide`, `ratings`, `hide-rating`, `close-reports` e `close-account`.

## Scrivi il tuo benchmark

Scrivi domande di cui conosci le risposte corrette. Modelshot le pone, controlla ogni risposta e pone di nuovo le stesse domande ogni volta che vuoi sapere se un modello risponde ancora altrettanto bene.

Bastano una domanda e la sua risposta. Tutto il resto ha un valore che funziona, e puoi cambiarlo più avanti. [Editor di benchmark](#benchmark-editor) ti guida passo per passo in un primo benchmark.

### Nuovo benchmark

La prima pagina chiede come si capisce se una risposta è giusta. La tua scelta apre un modulo adatto, oppure una pagina per inserire domande che hai già. Non viene ancora salvato né inviato nulla.

Ci arrivi con **Nuovo benchmark** nella pagina [Benchmark](#benchmarks-page). Portano qui anche altre tre strade: **Scrivi nuovo benchmark** in **I tuoi** in un nuovo snapshot, **Scrivi le tue domande** in una pagina **Snapshot** vuota o tra i [Primi passi](#first-steps) aperti, e **Nuovo benchmark** in [Trova qualsiasi cosa](#find-anything).

In **Come si capisce se una risposta è giusta?** ci sono tre scelte:

| Scelta | Sceglila quando | Come vengono controllate le risposte |
| --- | --- | --- |
| **Ogni domanda ha una sola risposta breve** | La risposta è una parola, un numero o una lettera, per esempio `Paris`, `85` o `B` | **Risposta breve** |
| **Giudicherò io le risposte** | Chiedi un tema, un riassunto, una traduzione o un’email | **Giudico io** |
| **La risposta è in formato JSON** | La risposta verrà letta da un altro programma, o vuoi più valori insieme | **Campi JSON** |

Se hai dubbi, scegli la prima. Richiede meno lavoro, perché Modelshot controlla ogni risposta al posto tuo.

La scelta decide solo come viene controllata la prima domanda. Più avanti ogni domanda può essere controllata a modo suo, con [Come controllare la risposta](#how-to-check-the-reply). Lì trovi anche un quarto modo, **Testo identico**.

In **Oppure parti da qualcosa di pronto** ce ne sono altre due:

| Scelta | Che cosa si apre |
| --- | --- |
| **Incolla domande da un foglio di calcolo** | Una pagina per due colonne, la domanda e la sua risposta, o per un file CSV. Vedi [Domande da un foglio di calcolo](#questions-from-a-spreadsheet). Le domande vengono controllate come risposta breve. |
| **Modifica un esempio già pronto** | Un benchmark con il nome **Everyday questions** e tre domande con le loro risposte. Leggile, sostituiscile con le tue, o salvale così come sono per vedere come funziona. |

Per incollare domande che vuoi giudicare tu, scegli prima **Giudicherò io le risposte**, e poi **Incolla da foglio di calcolo** nel modulo che si apre. La seconda colonna è allora ciò che deve fare una buona risposta.

**Indietro** porta all’elenco dei benchmark. Se hai una bozza non ancora salvata, compare al posto di questa pagina. Salvala o lasciala prima di cominciarne un’altra.

Nel terminale, `modelshot benchmark new --out quiz.json` scrive un foglio che compili con il tuo editor.

### Editor di benchmark

Il modulo in cui scrivi un benchmark: il suo nome, le sue domande con le risposte, e come viene controllata ogni risposta. Da qui non viene inviato nulla a un modello.

Segui una volta questi passaggi con l’esempio. Non costano nulla.

1. Nella pagina **Benchmark** scegli **Nuovo benchmark**, poi **Ogni domanda ha una sola risposta breve**.
2. Scrivi un **Nome**, per esempio `Delivery desk`.
3. In **Domanda**, incolla il primo testo qui sotto. In **Risposta corretta**, scrivi `Wednesday`.
4. In **Prova una risposta**, scrivi `The answer is: wednesday.` Leggi **Giusta. Ottiene il punteggio pieno.**
5. Scegli **Aggiungi domanda**. Incolla il secondo testo qui sotto, e scrivi `135` come risposta corretta.
6. Scegli **Salva benchmark**. Se manca qualcosa, la pagina [dice che cosa e ti porta lì](#save-a-benchmark).
7. Scegli **Usa in nuovo snapshot**. Scegli **Simulazione** come provider e **Tutte corrette** in **Risposte simulate**. Poi scegli **Crea snapshot**. È gratuito e non invia nulla. Ogni risposta è giusta, perché la simulazione copia le tue. Prova che il benchmark funziona, non che le tue risposte sono giuste.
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

La pagina si chiama **Nuovo benchmark** mentre ne scrivi uno nuovo, e **Modifica benchmark** quando ne cambi uno che hai. Ha queste parti:

| Parte | Che cosa fa |
| --- | --- |
| **Nome** | Dà il nome al benchmark nella tua libreria, in un nuovo snapshot e nei risultati. |
| **Domande** | Una riga per ogni domanda. Scegli una riga per aprirla o chiuderla. Il suo nome è la prima riga della domanda. |
| **Sposta su** | La freccia su una riga sposta la domanda di un posto verso l’alto. Uno snapshot pone le domande in quest’ordine. |
| **Rimuovi** | La X su una riga toglie la domanda. **Annulla rimozione** sotto l’elenco la rimette al suo posto. Puoi annullarne diverse, a partire dall’ultima. |
| **Aggiungi domanda** | Aggiunge una domanda vuota in fondo e la apre. Viene controllata come la domanda precedente. |
| **Incolla da foglio di calcolo** | Aggiunge [molte domande in una volta](#questions-from-a-spreadsheet). |
| **Altre opzioni** | Contiene [Versione e riconoscimenti](#version-and-credits) e [più varianti di una domanda](#several-versions-of-a-question). |

Un nome nel file può contenere lettere dalla A alla Z, cifre, trattini, trattini bassi e punti, fino a 64 in tutto. Puoi scrivere qualsiasi nome. Se deve essere scritto in un altro modo, la riga sotto mostra come, per esempio **Verrà mostrato come “Historia-de-Espana”.** per `Historia de España`.

Quando modifichi un benchmark con due o più domande, ogni riga ha una casella. Nella nuova versione entrano solo le domande con la spunta. **Seleziona tutte** e **Deseleziona tutte** cambiano tutte le caselle, e il conteggio accanto, per esempio **3 di 3 selezionate**, mostra il risultato. Una domanda senza spunta resta nella bozza e non viene controllata in cerca di errori. Un messaggio dice quante ne tralascia la nuova versione. La versione precedente mantiene ogni domanda.

Un benchmark contiene fino a 50 domande. A 50 spariscono i pulsanti che ne aggiungono altre.

Quante te ne servono? Ogni domanda ha lo stesso peso, quindi con 2 domande un errore costa metà del punteggio, e con 20 costa 5 punti su 100. Quando [confronti due snapshot](#how-sure-a-comparison-is), meno di 6 domande non possono mai mostrare che è improbabile che un cambiamento sia dovuto al caso. Un intervallo di confidenza per la variazione ne richiede almeno 12. Prevedine quindi 12 o più.

> Una bozza non è salvata finché non salvi il benchmark. Puoi visitare altre pagine e la bozza resta, ma va persa quando Modelshot si chiude. Se scegli **Indietro** con modifiche non salvate, leggi **Uscire senza salvare? Quello che hai scritto andrà perso.** Scegli **Continua a modificare** per proseguire, o **Elimina bozza** per rinunciarvi. Anche se chiudi la finestra, Modelshot chiede conferma. Vedi [Chiusura di Modelshot](#closing-modelshot).

Nel terminale, `modelshot benchmark edit NAME --out quiz.json` scrive le domande in un foglio da modificare con il tuo editor, e `modelshot benchmark save quiz.json` lo salva.

### Domanda e risposta

Ogni domanda ha un testo che il modello legge, la risposta corretta che conosci, e una nota per te che dice perché è giusta. Il modello non riceve mai le ultime due.

**Domanda** è tutto ciò che riceve il modello, insieme a un [prompt di sistema](#system-prompt) se ne hai impostato uno. Il modello non sa nulla di te, delle altre tue domande né delle esecuzioni precedenti. Perciò una buona domanda:

- Fornisce ogni dato che serve, con le sue unità.
- Ha una sola risposta corretta, che hai verificato tu stesso.
- Dice come arrotondare, che cosa fare in caso di parità, e in quale forma scrivere la risposta.
- Somiglia al lavoro che vuoi affidare al modello.
- È abbastanza difficile da far sbagliare alcuni modelli. Se ogni risposta è giusta, un modello migliore non può dimostrarlo.

Per esempio, `When does the parcel arrive?` è debole, perché il modello non sa quando il pacco è partito. A `A parcel leaves on Friday and arrives 3 working days later. On which weekday does it arrive?` si può rispondere.

Il nome del secondo campo dipende da [come viene controllata la risposta](#how-to-check-the-reply):

| Campo | Si usa con | Che cosa scrivere |
| --- | --- | --- |
| **Risposta corretta** | **Risposta breve** | Solo la risposta, su una riga, per esempio `Wednesday` o `135` |
| **Testo identico** | **Testo identico** | L’intera risposta, lettera per lettera |
| **Risposta corretta in formato JSON** | **Campi JSON** | Un oggetto JSON, per esempio `{"city": "Paris"}` |
| **Esempio di buona risposta per il confronto (facoltativo)** | **Giudico io** | Un esempio che aiuta chi giudica |

Modelshot confronta ogni risposta con questo testo, tranne nell’ultimo caso, dove decide una persona. Se il testo è sbagliato, risposte giuste sembrano sbagliate, e Modelshot non può accorgersene. Risolvi la domanda due volte, oppure chiedi a un’altra persona.

**Perché è giusta (facoltativo)** è una nota, per esempio `Monday is day 1, Tuesday is day 2, Wednesday is day 3.` I risultati la mostrano sotto la risposta attesa, così anche dopo mesi vedi perché una risposta era sbagliata senza risolvere di nuovo la domanda. Se la lasci vuota, al suo posto compare **L’autore non ha fornito una spiegazione.** nei risultati.

Una domanda può arrivare a 96 KiB, una risposta a 8 KiB e una nota a 4 KiB. Un KiB è 1.024 byte. Una lettera semplice occupa un byte e una accentata due, quindi 96 KiB sono circa 98.000 lettere semplici. In un benchmark non possono esserci due domande uguali.

> Quando esegui il benchmark, ogni domanda va al provider che scegli. La risposta e la nota restano sul tuo computer, ma chiunque riceva il file di benchmark, uno snapshot creato con quello o un report completo di quello snapshot può leggerle. Non inserire nomi, password e altri dati privati.

C’è un’eccezione. Il [giudice AI](#ai-judge), che avvii tu dalla riga di comando, invia al modello che giudica la domanda, la risposta del modello, la tua risposta e i criteri di giudizio.

Nel terminale, il foglio ha i campi `question`, `answer` ed `explanation`. Vedi [Comandi per i benchmark](#benchmark-commands).

### Come controllare la risposta

Decide come una risposta del modello viene confrontata con la tua. Ci sono quattro modi: una risposta breve, il testo identico, dei campi di dati o il tuo giudizio. Ogni domanda può averne uno diverso.

| Scelta | Adatta per | Punti |
| --- | --- | --- |
| **Risposta breve** | Una parola, un numero o una lettera, anche dopo una lunga spiegazione | 1 o nessuno |
| **Testo identico** | Un codice o una frase fissa, quando è proprio la forma a essere verificata | 1 o nessuno |
| **Campi JSON** | Più valori insieme | 1 per la forma e 1 per ogni valore giusto |
| **Giudico io** | Temi, riassunti, traduzioni e altri testi liberi | 1 per ogni criterio che elenchi |

I punti di una domanda vengono divisi per quelli che può ottenere, quindi ogni domanda ha lo stesso peso. Un nuovo benchmark comincia con il modo che hai scelto nella [prima pagina](#new-benchmark), e una nuova domanda con quello della domanda precedente. Verifica la tua scelta con [Prova una risposta](#try-an-answer).

**Risposta breve** cerca nella risposta l’ultimo `The answer is` o `The final answer is`, con o senza due punti, e legge la prima riga di testo che segue. Se queste parole mancano, la prima riga della risposta deve contenere la risposta e nient’altro.

| Risposta corretta | Risposta del modello | Risultato |
| --- | --- | --- |
| `Paris` | `It lies on the Seine. The answer is: paris.` | Giusta |
| `Paris` | `Paris` | Giusta |
| `Paris` | `The answer is: **Paris**` | Giusta |
| `Paris` | `**The answer is:** Paris` | Nessun punto, i segni del grassetto racchiudono le parole sbagliate |
| `Paris` | `The capital is Paris` | Nessun punto, la risposta non è da sola |
| `Paris` | `The answer is: Paris, France` | Nessun punto, c’è un’altra parola |
| `85` | `The answer is: 85.0` | Giusta, i numeri sono uguali |
| `85` | `The answer is: 85 minutes` | Nessun punto, c’è un’unità |
| `1000` | `The answer is: 1,000` | Nessun punto, scrivi i numeri senza separatore |
| `10.5` | `The answer is: 10,5` | Nessun punto, il segno decimale è diverso |
| `B` | `The answer is: (B)` | Giusta |
| `Velázquez` | `The answer is: Velazquez` | Nessun punto, manca l’accento |

Le maiuscole, un punto finale, i segni del grassetto intorno alla risposta e uno spazio dopo una virgola non contano. In `The answer is` conta invece la T maiuscola. Indica nella tua domanda quale unità, quale lingua e quale segno decimale ti aspetti.

**Chiedi al modello di finire con “The answer is: …”** aggiunge una riga dopo la tua domanda: `End your reply with one line in this form: The answer is: X`. Il modello sa allora dove mettere la risposta, e prima può spiegarsi. Lascia la spunta, a meno che la tua domanda non lo chieda già. La riga fa parte della domanda, quindi viene inviata, salvata e mostrata nell’anteprima. È in inglese, anche quando la tua domanda non lo è. La casella è spuntata in una nuova domanda, e anche in una che passi da un altro modo a **Risposta breve**.

**Testo identico** vuole gli stessi caratteri e nient’altro, con le stesse maiuscole, gli stessi spazi e gli stessi a capo. Per `Wednesday`, la risposta `Wednesday` è giusta. `wednesday`, `Wednesday.`, `"Wednesday"` e `It is Wednesday` non ottengono nulla. Finisci la tua domanda con una frase come `Reply with the weekday and nothing else.` Se il tuo testo comincia o finisce con uno spazio o una riga vuota, un messaggio lo dice, perché deve averli anche la risposta.

**Campi JSON** serve per i dati. JSON è un modo di scrivere tra parentesi graffe dei valori con un nome, e ogni valore con un nome è un campo. Se la risposta corretta è `{"chairs": 3, "total": 135}`, una risposta può ottenere 3 punti:

| Risposta del modello | Punti | Perché |
| --- | --- | --- |
| `{"total": 135, "chairs": 3}` | 3 su 3 | L’ordine non conta |
| `{"chairs": 3, "total": 120}` | 2 su 3 | Un valore è sbagliato |
| `{"chairs": 3, "total": "135"}` | 2 su 3 | Un numero tra virgolette è testo, non un numero |
| `{"chairs": 3, "total": 135.0}` | 2 su 3 | `135` e `135.0` contano come diversi |
| `{"chairs": 3, "total": 135, "currency": "EUR"}` | 2 su 3 | La forma ha un campo di troppo |
| `{"chairs": 3}` | 1 su 3 | Si perdono la forma e un valore |
| `The order is {"chairs": 3, "total": 135}` | 0 su 3 | C’è del testo intorno all’oggetto |

Anche tre accenti gravi intorno all’oggetto, che molti modelli aggiungono, fanno perdere tutti i punti. Perciò indica i campi nella tua domanda e finiscila con `Return only the JSON object, without a code block.` Il testo di un valore deve corrispondere lettera per lettera, maiuscole comprese, e l’ordine dentro un elenco conta. La tua risposta richiede da 1 a 12 campi. I loro nomi possono avere fino a 64 caratteri tra lettere dalla A alla Z, cifre, trattini, trattini bassi e punti.

**Giudico io** non dà da solo un punteggio. Modelshot raccoglie le risposte, e tu le valuti poi una per una con [Valuta una risposta](#review-an-answer), oppure con il [giudice AI](#ai-judge) dalla riga di comando. Fino ad allora la risposta non ha una valutazione e resta fuori dalla media. In **Che cosa deve fare una buona risposta**, scrivi un criterio in ogni campo, per esempio `Names the two causes` o `Has fewer than 100 words`. **Aggiungi criterio** aggiunge un campo, fino a 12, e la X ne rimuove uno. Ogni criterio può arrivare a 1 KiB. Scrivi criteri a cui una persona può rispondere con sì o no, così due persone arrivano allo stesso risultato.

Nel terminale, lo indica il campo `rule` del foglio, con `short`, `exact`, `json` o `written`. `modelshot benchmark new --rule exact --out quiz.json` scrive un foglio con questa regola. Con `--from FILE` imposta la regola per tutte le domande del file.

### Prova una risposta

Scrivi che cosa potrebbe rispondere un modello, e vedi subito se conterebbe come giusto. Usa lo stesso controllo di un’esecuzione reale. Non viene inviato nulla, e quello che scrivi qui non viene salvato.

Il campo c’è per ogni domanda che Modelshot controlla da solo. Manca con **Giudico io**. Il risultato compare quando sono compilate sia la tua risposta corretta sia la risposta che provi.

| Messaggio | Che cosa significa |
| --- | --- |
| **Giusta. Ottiene il punteggio pieno.** | Questa risposta ottiene tutti i punti. |
| **Nessun punto. La risposta finale è diversa.** | Modelshot ha letto una risposta che non è la tua. Cerca un’unità, una seconda parola, un accento mancante, i segni del grassetto intorno alle parole sbagliate, o una minuscola all’inizio di `The answer is`. |
| **Nessun punto. Il testo deve contenere solo la risposta, oppure terminare con “The answer is: …”.** | La risposta è una frase, e Modelshot non può sapere quale parte è la risposta. |
| **Nessun punto. Il testo è diverso. Contano anche gli spazi e i segni.** | Con **Testo identico** conta ogni carattere. |
| **Nessun punto. Deve essere un unico oggetto JSON con esattamente questi campi.** | Con **Campi JSON** c’è altro testo, oppure manca un campo o ce n’è uno di troppo. |
| **2 di 3 punti. total dovrebbe essere 135.** | Con **Campi JSON** questo valore è diverso. Gli altri ottengono i loro punti. |

Vedi [Come controllare la risposta](#how-to-check-the-reply) per i punti di ogni modo.

Non provare solo la risposta perfetta. Per esempio:

- La tua risposta con intorno una frase completa.
- La risposta con la sua unità, o senza il suo accento.
- Una risposta sbagliata che sembra simile. Non deve ottenere punti.

Se una buona risposta non ottiene punti, cambia la domanda in modo che chieda una forma più chiara, oppure scegli un altro modo di controllarla.

Il campo contiene una sola riga. Gli a capo di un testo che incolli diventano spazi. Perciò una risposta che continua su una nuova riga dopo la soluzione può non superare il controllo qui e superarlo in un’esecuzione. In un benchmark con [più varianti](#several-versions-of-a-question), la risposta che provi viene confrontata con quella della **Variante 1**.

Nel terminale, usa `modelshot benchmark try FILE --question 3 --answer TEXT`.

### Argomento, livello e ID

Etichette che ordinano le tue domande, così i risultati possono mostrare quale tipo di domanda un modello sbaglia. Non vengono inviate al modello e non cambiano il modo in cui viene controllata una risposta.

Apri **Argomento, livello e ID** in fondo a una domanda. Puoi lasciare tutto com’è. Diventa utile quando un benchmark ha domande di tipo diverso.

| Campo | A che cosa serve | All’inizio |
| --- | --- | --- |
| **Argomento** | La materia, per esempio `history`. I risultati mostrano il punteggio e le variazioni di ogni argomento. | `general` |
| **Abilità** | Che cosa chiede di fare la domanda al modello, per esempio `dates`. [Punteggi per abilità](#scores-by-skill) mostra una riga per ogni coppia di argomento e abilità. | `general` |
| **ID** | Un nome per questa singola domanda nel file di benchmark e nell’anteprima. Due domande non possono avere lo stesso. | `question-1`, `question-2` e così via |
| **Livello** | Quanto la ritieni difficile: 1 per facile, 2 per media, 3 per difficile. | 2 |

Dai lo stesso argomento alle domande che vanno insieme, scritto ogni volta allo stesso modo. Due o tre argomenti con più domande ciascuno dicono di più di dieci argomenti con una sola.

Nessuno controlla il livello. Una domanda di livello 3 vale quanto una di livello 1. In un benchmark con [più varianti di ogni domanda](#several-versions-of-a-question), le domande che cambiano e che hanno lo stesso argomento, la stessa abilità e lo stesso livello vengono confrontate come un unico gruppo.

Raramente serve cambiare un ID. Una domanda mantiene il suo ID quando modifichi il benchmark. Se rimuovi una domanda, una versione successiva può dare il suo ID a un’altra. L’elenco delle risposte mostra la prima riga di una domanda e non il suo ID.

Argomento, abilità e ID possono avere fino a 64 caratteri tra lettere dalla A alla Z, cifre, trattini, trattini bassi e punti. Puoi scrivere qualsiasi cosa. Se un’etichetta deve essere scritta in un altro modo, sotto il campo vedi come, per esempio **Salvato come Historia-de-Espana.**

Nel terminale, il foglio ha i campi `topic`, `skill`, `level` e `id`.

### Domande da un foglio di calcolo

Aggiunge molte domande in una volta da due colonne di un foglio di calcolo, o da un file CSV. Vedi che cosa è stato capito prima che venga aggiunto qualcosa al tuo benchmark.

1. Nel tuo foglio di calcolo, seleziona due colonne: la domanda e la sua risposta corretta. Una terza colonna può dire perché la risposta è giusta.
2. Copiale, e incollale nel riquadro di questa pagina.
3. Guarda l’elenco sotto **3 domande trovate**, o qualunque sia il numero. Mostra le prime cinque.
4. Scegli **Aggiungi 3 domande**. Il pulsante mostra quante ne verranno aggiunte.

La pagina si apre con **Incolla domande da un foglio di calcolo** quando cominci un benchmark, o con **Incolla da foglio di calcolo** sotto le tue domande. Quel pulsante manca in un benchmark con [più varianti di una domanda](#several-versions-of-a-question), e un file CSV che apri in quel momento viene rifiutato, perché ha una sola variante di ogni domanda.

**Scegli file CSV…** legge un file invece del testo incollato. CSV è un formato di testo semplice che ogni programma per fogli di calcolo sa salvare. Funzionano i file che finiscono in `.csv`, `.tsv` o `.txt`, fino a 1 MiB. Se il tuo programma offre CSV in UTF-8, scegli quello, così ogni accento arriva come l’hai scritto. Un file di Excel, Numbers o OpenDocument non si può leggere direttamente. Salvalo prima come CSV. Il testo del file compare nel riquadro, dove puoi correggerlo. Se lì hai scritto o incollato qualcos’altro, prima aggiungilo o cancellalo. Fino ad allora non viene aperto nessun file, perché sostituirebbe il tuo testo.

Come vengono lette le righe:

- Una riga del foglio di calcolo è una domanda. Le righe vuote vengono saltate.
- Le colonne sono separate da tabulazioni, virgole o punti e virgola, con o senza uno spazio dopo. Se c’è una tabulazione, contano le tabulazioni, a meno che una virgola o un punto e virgola non sia chiaramente più adatto, per esempio perché divide le intestazioni, o in un file `.csv` perché divide ogni riga e la tabulazione no. Senza tabulazioni, Modelshot sceglie il segno che divide la maggior parte delle righe in due o tre colonne.
- Una cella che contiene il segno di separazione o un a capo deve stare tra virgolette doppie. I programmi per fogli di calcolo lo fanno per te.
- La prima riga viene esclusa se le sue prime due celle sono intestazioni, come `Question` e `Answer`, `Prompt` ed `Expected`, o `Pregunta` e `Respuesta`. Se le intestazioni mettono prima la risposta, come `Answer` e `Question`, le due colonne si scambiano di posto. Qualsiasi altra intestazione viene presa per una domanda, quindi rimuovila.
- Una prima colonna che si limita a numerare le domande viene esclusa. La sua intestazione è `No`, `Nr`, `#`, `ID` o una parola simile, oppure ogni cella sotto un’altra intestazione è vuota o un numero come `1` o `q-1`. Senza intestazioni deve contare le righe, come 1, 2 e 3. In quel caso leggi **La prima colonna, “No”, è esclusa. Se le domande ne hanno bisogno, scrivine il contenuto nelle domande.**
- Se prima della domanda c’è una colonna con un’altra intestazione, come `Topic`, e contiene dei testi, non viene presa nessuna riga, perché Modelshot non può sapere se fanno parte della domanda. Lo stesso succede con intestazioni come `Input`, `Question` e `Answer`.

Le nuove domande vengono controllate come l’ultima domanda della tua bozza, e come **Risposta breve** se non ce n’è nessuna. Con **Campi JSON**, la seconda colonna deve contenere oggetti JSON. Con **Giudico io**, la seconda colonna è ciò che deve fare una buona risposta.

Per le risposte brevi, **Chiedi al modello di finire con “The answer is: …”** aggiunge una riga a ogni domanda, così Modelshot trova la risposta in un testo lungo. All’inizio è attivato. Disattivalo se le tue domande lo chiedono già. Vedi [Come controllare la risposta](#how-to-check-the-reply).

| Messaggio | Che cosa significa |
| --- | --- |
| **Ogni riga deve avere una domanda e la sua risposta. Copia le due colonne insieme.** | Non è stata trovata nessuna domanda. Spesso è stata copiata una sola colonna. |
| **1 riga senza domanda o senza risposta è esclusa: “Capital?”.** | Una delle due celle è vuota. Il messaggio cita la prima riga di questo tipo. |
| **1 riga con più di tre colonne esclusa. Copia solo la domanda, la risposta e il motivo.** | Modelshot non prova a indovinare quale colonna contiene la risposta. |
| **Un benchmark contiene al massimo 50 domande. Vengono aggiunte le prime 50.** | Il resto viene escluso. Il numero è più basso se la tua bozza contiene già delle domande. |

Quando aggiungi le domande, non viene ancora salvato nulla. Le domande sono chiuse nel tuo elenco, dove puoi aprire e modificare ognuna. Se il benchmark non ha un nome, riceve quello del file. Una domanda presente due volte viene aggiunta due volte, e il [salvataggio](#save-a-benchmark) ti dice poi quali sono uguali. **Indietro** torna senza aggiungere nulla e conserva il tuo testo. Il modulo dice allora **3 domande incollate non sono ancora state aggiunte.** Scegli **Mostra** per tornarci o **Elimina** per scartarle. Il benchmark non viene salvato prima della tua decisione. Se hai cominciato da questa pagina, **Indietro** chiede conferma prima che il tuo testo vada perso.

Nel terminale, `modelshot benchmark new --from FILE` legge un file CSV, e `modelshot benchmark new --from - --name NAME` le righe che incolli. Entrambi salvano le domande nella tua libreria. Con `--out SHEET` scrivono un foglio che puoi ancora modificare.

### Più varianti di una domanda

Ti permette di scrivere ogni domanda in tre o più varianti con altri dati. Ogni snapshot ripete una variante e ne pone anche un’altra che cambia, così un modello non può conoscerla a memoria.

Trovi la casella **Scrivi più varianti di ogni domanda** in **Altre opzioni**. All’inizio è disattivata e vale per l’intero benchmark.

| Che cosa cambia | Disattivata | Attivata |
| --- | --- | --- |
| Per ogni domanda scrivi | 1 variante | Da 3 a 128 varianti |
| Per ogni domanda uno snapshot pone | 1 variante | 2 varianti |
| Uguale in ogni nuovo controllo | Ogni domanda | Una variante di ogni domanda |
| Diverso in ogni nuovo controllo | Nulla | Un’altra variante di ogni domanda |

Lasciala disattivata per il tuo primo benchmark. C’è meno da scrivere, un’esecuzione è più breve, e confronti sempre risposte alle stesse domande.

Attivala se misuri molte volte lo stesso modello e vuoi sapere se un buon punteggio vale anche per domande che non ha appena visto. I risultati mostrano allora due punteggi. Il [Punteggio delle domande ripetute](#replay-score) è per la variante che si ripete, e il [Punteggio delle domande nuove](#fresh-score) per quella che cambia. In cambio c’è più da scrivere e servono il doppio delle richieste: 10 domande ne pongono 20 in ogni snapshot.

Quando la attivi, il tuo testo diventa la **Variante 1**, e ogni domanda riceve altre due varianti vuote. **Aggiungi variante** ne aggiunge una. **Rimuovi variante** ne toglie subito una, senza modo di recuperarla, e manca finché una domanda ne ha solo 3. Ogni variante ha la propria domanda, la propria risposta e la propria nota. Il modo di controllare la risposta, i criteri per chi giudica, l’argomento, l’abilità, il livello e l’ID sono in comune. Con **Campi JSON**, ogni variante richiede gli stessi nomi di campo.

Cambia i dati e mantieni il compito. Per esempio, con la domanda sul pacco che arriva 3 giorni lavorativi dopo:

| Variante | Il pacco parte di | Risposta corretta |
| --- | --- | --- |
| **Variante 1** | venerdì | `Wednesday` |
| **Variante 2** | lunedì | `Thursday` |
| **Variante 3** | giovedì | `Tuesday` |

Fai in modo che le varianti siano ugualmente difficili. Se una è più difficile, il punteggio si sposta anche se il modello non è cambiato, e Modelshot non può accorgersene.

Il [seed](#seed) del primo snapshot decide quale variante si ripete. Non è sempre la **Variante 1**. Un [nuovo controllo](#recheck) la ripropone, e sceglie una variante che cambia, diversa da quella posta nello snapshot precedente. Con 3 varianti, quella che cambia si alterna tra le altre due. Per una serie lunga scrivine di più.

Se disattivi di nuovo la casella, di ogni domanda viene salvata solo la **Variante 1**. Le altre varianti restano nella bozza finché non salvi o non esci, nel caso tu cambi idea.

Nel terminale, `modelshot benchmark new --rotating --out quiz.json` scrive un foglio con le varianti.

### Versione e riconoscimenti

Un numero di versione che distingue due stati del tuo benchmark, e quattro brevi note su chi ha scritto le sue domande e da dove provengono. Per una prima prova non te ne serve nessuna.

Apri **Altre opzioni** sotto le domande per vederle.

**Versione** è importante dopo una modifica. Un punteggio ha senso solo insieme alle domande su cui si basa, quindi ogni modifica salvata riceve una propria versione. Un nuovo benchmark comincia con `1`. Quando ne [modifichi](#preview-a-benchmark) uno, Modelshot inserisce la prossima libera nella tua libreria: `2` dopo `1`, `1.10` dopo `1.9`, e `beta-2` dopo `beta`. Puoi scriverne un’altra. Può avere fino a 64 caratteri tra lettere dalla A alla Z, cifre, trattini, trattini bassi e punti. Se deve essere scritta in un altro modo, la riga sotto dice **Viene scritta come** e mostra come.

Le quattro note restano con il benchmark, anche quando lo condividi:

| Campo | Che cosa scrivere | All’inizio |
| --- | --- | --- |
| **Autore** | Chi ha scritto le domande. Se hai copiato qualcosa, indica anche il primo autore. | `Local author` |
| **Da dove vengono le domande** | Un libro, un esame o un indirizzo web, oppure che le hai scritte tu | `Original` |
| **Condizioni di riutilizzo** | Che cosa possono farne gli altri, per esempio `Private` o il nome di una licenza come `CC BY 4.0` | `Private` |
| **Come sono state scelte** | Perché queste domande e non altre, per esempio `The ten we get most often` | `Manual` |

Non cambiano nulla nel modo in cui viene provato un modello. Compilale prima di condividere il benchmark, e meglio ancora prima del primo snapshot. Aiutano anche te quando apri il file un anno dopo.

**Condizioni di riutilizzo** è una nota e non un blocco. Non ferma nessuno che abbia il file. Modelshot non può sapere se hai il diritto di condividere un testo, quindi verificalo tu.

Quando modifichi un benchmark, le prime tre note restano. **Come sono state scelte** diventa `Manual selection or edit from SHA-256` seguito da un codice lungo. Il codice è il checksum della versione da cui sei partito, così chi legge può vedere da dove proviene la tua. Puoi aggiungere qualcosa o scrivere altro.

Nessuna delle quattro può essere vuota, e ognuna può avere fino a 4.096 byte, circa altrettante lettere. Non contengono a capo. Un a capo che incolli diventa uno spazio. L’[anteprima](#preview-a-benchmark) mostra l’autore e le condizioni sotto il nome, e le altre due in **Fonte e verifica**.

Questa parte contiene anche la casella per [più varianti di una domanda](#several-versions-of-a-question). È un’altra cosa: serve a scrivere una domanda in modi diversi dentro lo stesso benchmark.

Nel terminale, il foglio ha i campi `version`, `author`, `source`, `license` e `selection`.

### Salva un benchmark

Controlla quello che hai scritto e conserva il benchmark nella tua libreria su questo computer. Non viene inviato nulla. Se manca qualcosa, Modelshot dice che cos’è e ti porta lì.

Il pulsante in alto nella pagina è **Salva benchmark** per uno nuovo e **Salva nuova versione** quando ne modifichi uno. Se c’è tutto, si apre l’[anteprima](#preview-a-benchmark) del benchmark finito con il messaggio **Salvato nella tua libreria.** Da lì puoi usarlo in un nuovo snapshot.

Se manca qualcosa, una riga in alto dice quanto, e indica la prima cosa. Per esempio: **Mancano 3 cose per poterlo salvare. Nome: Dai un nome al benchmark.** Ogni campo che richiede il tuo intervento ha un contorno rosso con un messaggio sotto, e la sua domanda ha un segnale di avviso nell’elenco. Nel primo di questi campi puoi scrivere subito. Quando è corretto, il suo messaggio scompare, e **Portami lì** conduce al successivo. Poi scegli di nuovo il pulsante.

| Messaggio | Che cosa fare |
| --- | --- |
| **Dai un nome al benchmark.** | Scrivi un nome. |
| **Usa almeno una lettera dalla A alla Z o una cifra.** | Un nome, un argomento, un’abilità o un ID ha solo segni, o lettere che il file non può contenere. Aggiungi una lettera semplice o una cifra. |
| **Scrivi la domanda.** | Una domanda è vuota. Compilala o rimuovila. |
| **Chiede la stessa cosa della domanda 1.** | Due domande sono uguali. Cambiane o rimuovine una. |
| **Ripete un’altra variante della stessa domanda.** | Cambia i dati in una delle varianti. |
| **Aggiungi la risposta corretta.** | Solo una domanda che giudichi tu può farne a meno. |
| **Non è possibile controllarla come risposta breve. Scrivila su una sola riga.** | La risposta ha un a capo, oppure solo segni che il controllo toglie o trova in una risposta vuota. Accorciala, o usa un altro [modo di controllare la risposta](#how-to-check-the-reply). |
| **2 domande incollate non sono ancora state aggiunte.** | Hai lasciato la pagina [Domande da un foglio di calcolo](#questions-from-a-spreadsheet) senza aggiungerle. **Mostra** ci torna. **Elimina** le scarta. |
| **Scrivi la risposta in JSON, per esempio {"city": "Paris"}.** | Controlla le parentesi graffe, le virgolette e le virgole. |
| **Usa da 1 a 12 campi.** | Rimuovine alcuni, oppure chiedili in una seconda domanda. |
| **Rinomina il campo** e altro | Il nome di un campo ha uno spazio, un accento o un altro segno, oppure è troppo lungo. |
| **Il numero in** un campo **è troppo lungo per un confronto esatto. Mettilo tra virgolette.** | Scrivilo come testo, e chiedi un testo anche al modello. |
| **Usa gli stessi nomi di campo in ogni variante.** | Confrontali con la **Variante 1**. |
| **Scrivi da 3 a 128 varianti di questa domanda.** | La domanda ha troppo poche o troppe [varianti](#several-versions-of-a-question). Scegli **Aggiungi variante**, oppure rimuovine alcune. |
| **Indica che cosa deve fare una buona risposta.** | Un criterio è vuoto. Compilalo, o rimuovilo con la sua X. |
| **La domanda 1 ha lo stesso ID.** | Cambia uno dei due in [Argomento, livello e ID](#topic-level-and-id). |
| **Seleziona almeno una domanda.** | Tutte le caselle sono vuote. Metti una spunta. |
| **Un benchmark contiene al massimo 50 domande. Rimuovine alcune.** | Scrivi il resto come secondo benchmark. |
| **Indica una versione, per esempio 1.** | La versione è vuota, oppure non ha né una lettera semplice né una cifra. |
| **La tua libreria contiene già questa versione. Scrivine un’altra.** | Esiste un benchmark con questo nome e questa versione. Cambia uno dei due. |
| **Compila i quattro campi dei riconoscimenti, ciascuno su una sola riga.** | Una delle [quattro note](#version-and-credits) è vuota o supera 4.096 byte. |
| **Accorcia** e una dimensione | Un testo è troppo lungo. Le dimensioni sono 96 KiB per una domanda, 8 KiB per una risposta, 4 KiB per una nota e 1 KiB per un criterio. |

Sopra la pagina possono comparire in rosso altri due messaggi. **il file di benchmark supera 4 MiB** significa che l’intero benchmark ha troppo testo, circa quattro milioni di lettere, quindi dividilo in due. **i dati contengono una credenziale del provider** significa che da qualche parte nel testo c’è una delle tue chiavi API. Rimuovila.

Il salvataggio scrive un file nella cartella `benchmarks` della tua [cartella dei dati](#data-folder). Contiene le domande, le risposte, le note, i criteri di giudizio, le etichette e i riconoscimenti come testo leggibile. Non contiene quello che hai scritto in [Prova una risposta](#try-an-answer), né le domande senza spunta. Un punto alla fine di una risposta breve viene tralasciato, perché il controllo lo ignora.

Una versione salvata non cambia mai. **Salva nuova versione** scrive un secondo file accanto al primo, anche se non hai cambiato nulla. Se il modulo di un nuovo snapshot usava la versione precedente, prende quella nuova, e il messaggio è **Salvato nella tua libreria. “Nuovo snapshot” ora usa questa versione.** I tuoi snapshot mantengono le domande con cui sono stati creati.

Gli snapshot creati con due versioni non si possono confrontare, per quanto piccola sia la modifica, anche solo un riconoscimento. Perciò correggi le tue domande prima di cominciare una serie lunga. Vedi [Due snapshot non si possono confrontare](#two-snapshots-cannot-be-compared).

Modelshot controlla la forma di quello che hai scritto. Non può sapere se una risposta è sbagliata o se una domanda è poco chiara. Leggi ogni domanda nell’anteprima come se fossi il modello. Riesci a rispondere con il solo testo, e la tua risposta è quella che c’è sotto?

Nel terminale, `modelshot benchmark check FILE` indica tutto ciò che manca, e `modelshot benchmark save FILE` lo salva.

## Impostazioni e strumenti

### Pagina Impostazioni

La pagina in cui scegli l’aspetto di Modelshot e come si apre. Cambia solo l’applicazione stessa, mai i tuoi snapshot né il modo in cui viene interrogato un modello.

Per aprirla, scegli **Impostazioni** in fondo alla barra laterale, oppure premi Ctrl e `,`. Su un Mac, premi Comando invece di Ctrl.

Ogni modifica ha effetto subito e viene salvata per il prossimo avvio. Non c’è un pulsante per salvare, e la nota accanto al titolo lo dice: **Salvate a ogni modifica**.

| Impostazione | Che cosa cambia |
| --- | --- |
| **Lingua** | La lingua dei menu, delle spiegazioni e dei risultati. Vedi [Lingua](#language). |
| **Dimensione testo** | Quanto sono grandi il testo e i controlli. Vedi [Dimensione testo](#text-size). |
| **Tema** | Colori chiari o scuri. Vedi [Tema](#theme). |
| **Barra laterale** | Nomi o solo icone sul bordo sinistro. Vedi [Barra laterale](#sidebar). |
| **Riduci movimento** | Se i controlli sfumano e scorrono. Vedi [Riduci movimento](#reduce-motion). |
| **Pagina iniziale** | La pagina che vedi dopo un avvio. Vedi [Pagina iniziale](#first-page). |
| **Ricorda finestra** | Se la finestra si apre con la sua ultima dimensione. Vedi [Ricorda finestra](#remember-the-window). |
| **Tour** | **Fai il tour** mostra l’applicazione con un esempio simulato. Vedi [Il tour](#the-tour). |
| **Primi passi** | Mostra o nasconde un breve elenco per principianti nella pagina Snapshot. Vedi [Primi passi](#first-steps). |
| **Cartella dei dati** | Mostra dove si trovano i tuoi file. **Copia percorso** copia quella posizione, così puoi incollarla in un gestore di file o in un terminale. Vedi [Cartella dei dati](#data-folder). |

**Ripristina predefinite** in alto a destra riporta l’aspetto e l’avvio dell’applicazione allo stato iniziale. Vedi [Ripristina predefinite](#restore-defaults).

Il provider, il modello e le opzioni di un’esecuzione non sono in questa pagina. Li scegli nel modulo per un [nuovo snapshot](#new-snapshot), e lì **Ricorda scelte** ne conserva alcuni. Vedi [Ricorda scelte](#save-defaults). I comandi in un terminale non usano le impostazioni di questa pagina.

Mentre è in corso un’esecuzione che hai avviato, **Impostazioni** e **Strumenti** aspettano che finisca. Puoi comunque cambiare la dimensione del testo con i tasti. Un’esecuzione pianificata non blocca la pagina.

Se un riquadro rosso dice **Queste impostazioni valgono fino alla chiusura di Modelshot. Non è stato possibile salvarle**, il resto della riga indica il motivo, per esempio un disco pieno o un’autorizzazione mancante. Correggilo e cambia di nuovo un’impostazione qualsiasi.

Nel terminale, `modelshot config` mostra e cambia i valori predefiniti di un’esecuzione. Le altre impostazioni cambiano solo l’aspetto della finestra.

### Lingua

La lingua in cui parla l’applicazione: inglese, spagnolo, francese, tedesco, portoghese o italiano. Modelshot parte in inglese su ogni computer, qualunque sia la lingua del tuo sistema.

Per sceglierne un’altra, apri **Impostazioni** e selezionala dall’elenco accanto a **Lingua**, in **Aspetto**. Finché non hai uno snapshot, le sei lingue si trovano anche in fondo alla pagina **Snapshot**. Ognuna ha il nome che le dà chi la parla, così trovi la tua anche se non sai leggere il resto della pagina. La modifica ha effetto subito.

Cambiano i menu, i pulsanti, le spiegazioni, i messaggi e il modo di scrivere date e numeri. In un campo per un numero, come **Temperatura**, puoi scrivere una virgola o un punto prima dei decimali. Queste cose restano invece come sono:

- Ciò che riceve un modello. Una domanda con altre parole è un’altra domanda, e non potresti più confrontare le sue risposte con quelle precedenti.
- Domande, risposte, valutazioni umane e nomi, che restano nella lingua in cui qualcuno li ha scritti.
- Snapshot e file esportati, che contengono le loro note in inglese. Così un file ha lo stesso significato su ogni computer.

Per interrogare un modello nella tua lingua, [scrivi un benchmark](#new-benchmark) in quella lingua.

Nel terminale, tutto è in inglese, così uno script legge le stesse parole su ogni computer. Non c’è un comando per cambiarlo.

### Dimensione testo

Quanto sono grandi il testo e i controlli sullo schermo, dall’80% al 200%. La scelta automatica usa una dimensione adatta all’altezza del tuo schermo.

Ingrandisci le lettere se devi sporgerti in avanti per leggerle. Tutto il resto cresce con loro.

Scegli la dimensione in **Aspetto** in **Impostazioni**:

- **Automatica** è attivata per impostazione predefinita. Se togli la spunta, la dimensione resta al numero mostrato.
- I pulsanti meno e più portano la dimensione al passo successivo del 10%. Disattivano anche **Automatica**.

Puoi cambiare la dimensione in ogni pagina, anche durante un’esecuzione:

| Per fare questo | Usa |
| --- | --- |
| Cambiare la dimensione passo per passo | Tieni premuto Ctrl e gira la rotellina del mouse, oppure pizzica un touchpad |
| Ingrandire il testo | Ctrl e `+` |
| Rimpicciolire il testo | Ctrl e `-` |
| Tornare ad **Automatica** | Ctrl e `0` |

Su un Mac, premi Comando invece di Ctrl. Dopo ognuna di queste modifiche, la nuova dimensione compare per un momento in alto nella finestra.

Con **Automatica**, la dimensione dipende dall’altezza dello schermo nelle unità usate dal tuo sistema. Su uno schermo che il tuo sistema ingrandisce, questo numero è più piccolo del numero di pixel.

| Altezza dello schermo | Dimensione |
| --- | --- |
| Meno di 800 | 110% |
| Da 800 a 1299 | 120% |
| Da 1300 a 1899 | 140% |
| 1900 o più | 160% |

Conta lo schermo su cui si è aperta la finestra. Se sposti la finestra su un altro schermo e il testo non va bene lì, scegli tu una dimensione. Se il sistema non comunica i dati dello schermo, **Automatica** significa 120%.

Un testo grande richiede più spazio. In una finestra piccola la barra laterale passa alle icone, e se lo spazio è ancora troppo poco, le barre di scorrimento ti permettono di raggiungere il resto della pagina. Se preferisci un testo grande e i nomi nella barra laterale, allarga la finestra.

Nel terminale, le lettere sono quelle del tuo terminale, quindi non c’è un comando per questo.

### Tema

Se Modelshot usa colori chiari, colori scuri, o segue l’impostazione del tuo computer. I tuoi file e risultati restano uguali.

| Scelta | Che cosa vedi |
| --- | --- |
| **Sistema** | L’impostazione chiara o scura di Windows o macOS, anche quando cambia. È il valore predefinito. |
| **Chiaro** | Testo scuro su una pagina chiara. |
| **Scuro** | Testo chiaro su una pagina scura. |

In Linux l’applicazione non riceve l’impostazione del sistema, quindi lì **Sistema** significa sempre colori chiari. Se vuoi quelli scuri, scegli tu **Scuro**.

La modifica si vede subito e resta per il prossimo avvio. Puoi farla in tre posti:

- **Impostazioni**, in **Aspetto**.
- **Strumenti**, anche lì in **Aspetto**.
- La [ricerca](#find-anything), dove i tre si chiamano **Tema di sistema**, **Tema chiaro** e **Tema scuro**.

Nel terminale, i colori sono quelli del tuo terminale, quindi non c’è un comando per questo.

### Barra laterale

La barra laterale è la colonna sul bordo sinistro che porta a ogni pagina. Può mostrare le icone con i loro nomi, oppure solo le icone per lasciare più spazio alla pagina.

| Scelta | Che cosa vedi |
| --- | --- |
| **Automatica** | Nomi e icone finché la finestra ha spazio per entrambi, e solo icone in una finestra stretta. È il valore predefinito. |
| **Solo icone** | Sempre solo le icone. |

Con **Automatica**, occupano spazio anche una [dimensione del testo](#text-size) più grande e questa guida accanto alla pagina. Perciò i nomi possono scomparire anche se non hai cambiato la finestra. Per vederli di nuovo, allarga la finestra, scegli un testo più piccolo o chiudi la guida.

Finché vedi solo le icone:

- Tieni il puntatore su un’icona per leggere il suo nome.
- L’elenco **Recenti** dei tuoi ultimi snapshot si riduce allo snapshot aperto. La [pagina Snapshot](#snapshots-page) li contiene ancora tutti.
- Una [pianificazione](#active-schedule) attiva si vede come un punto sulla sua icona.

Scegli **Solo icone** se vuoi una pagina larga per risposte lunghe e conosci già le icone.

Nel terminale, non c’è una barra laterale né un comando per questo.

### Riduci movimento

Ferma i piccoli movimenti dell’applicazione, come gli interruttori che scorrono e i pannelli che compaiono in dissolvenza. È disattivato per impostazione predefinita.

Attivalo se il movimento sullo schermo ti stanca o ti disturba. I controlli cambiano allora di colpo, e le caselle che mostrano l’avanzamento di un’esecuzione non pulsano più.

Non cambia nient’altro. Modelshot non legge l’impostazione simile del tuo sistema operativo, quindi attiva tu questa anche se usi quella.

Nel terminale, non si muove nulla, quindi non c’è un comando per questo.

### Pagina iniziale

La pagina che Modelshot mostra dopo un avvio. Scegli quella da cui cominci di solito.

| Scelta | Adatta se di solito |
| --- | --- |
| **Snapshot** | Leggi e confronti risultati precedenti. È il valore predefinito. |
| **Nuovo snapshot** | Interroghi subito un modello. Apre solo il modulo. Non viene inviato nulla prima che tu avvii un’esecuzione. |
| **Benchmark** | Scrivi o modifichi le tue domande. |

La scelta vale dal prossimo avvio. La pagina in cui ti trovi resta aperta.

Se avvii Modelshot aprendo un file, viene mostrato quel file invece della pagina iniziale.

Nel terminale, ogni comando porta direttamente al suo risultato, quindi non c’è una pagina iniziale.

### Ricorda finestra

Apre Modelshot con la dimensione che aveva la finestra quando l’hai chiusa. È attivato per impostazione predefinita.

Modelshot conserva la larghezza, l’altezza e se la finestra occupava tutto lo schermo. Non conserva la posizione, perché è il tuo sistema a decidere dove compare una finestra. Se l’ultima dimensione non sta nello schermo, la finestra si apre più piccola.

Se lo disattivi, la dimensione conservata viene eliminata. Da quel momento ogni avvio usa la prima dimensione abituale, che è ampia e sta nel tuo schermo.

Disattivalo, per esempio, se condividi un computer o se passi spesso da uno schermo grande a uno piccolo.

Nel terminale, è il terminale a gestire la propria finestra, quindi non c’è un comando per questo.

### Ripristina predefinite

Riporta con un clic l’aspetto e l’avvio dell’applicazione allo stato iniziale. I tuoi snapshot, i benchmark e le chiavi restano come sono.

Il pulsante si trova in alto a destra in **Impostazioni**. Ha effetto subito, senza chiedere conferma. Il messaggio **L’interfaccia è tornata alle impostazioni predefinite.** lo conferma. Non c’è un pulsante per annullare, ma puoi scegliere di nuovo ogni impostazione.

| Torna allo stato iniziale | Valore |
| --- | --- |
| [Lingua](#language) | Inglese |
| [Dimensione testo](#text-size) | **Automatica** |
| [Tema](#theme) | **Sistema** |
| [Barra laterale](#sidebar) | **Automatica** |
| [Riduci movimento](#reduce-motion) | Disattivato |
| [Pagina iniziale](#first-page) | **Snapshot** |
| [Ricorda finestra](#remember-the-window) | Attivato |
| [Primi passi](#first-steps) | Visibili finché ogni passo non è completato |
| Larghezza dell’elenco delle risposte | La prima larghezza |

Il pulsante non tocca i tuoi snapshot e benchmark, lo [snapshot di riferimento](#baseline) impostato, i tuoi [modelli salvati](#saved-models), i tuoi [profili di impostazioni](#settings-profiles), una chiave ricordata, né quello che ha conservato [Ricorda scelte](#save-defaults).

Per riportare il modulo di un nuovo snapshot ai suoi primi valori, cambiali lì e scegli di nuovo **Ricorda scelte**.

Nel terminale, `modelshot config --reset` ripristina i valori predefiniti di un’esecuzione. Per l’aspetto della finestra non c’è un comando.

### Menu Strumenti

Un menu con azioni che non appartengono a una singola pagina. Apre un file, avvia il tour, crea un esempio, legge di nuovo l’elenco degli snapshot e cambia i colori.

Scegli **Strumenti** in fondo alla barra laterale.

| Voce | Che cosa fa |
| --- | --- |
| **Apri snapshot…** | Apre uno snapshot da qualsiasi cartella. Ctrl e O fanno la stessa cosa. Qui puoi scegliere anche un file di benchmark. Vedi [Apri un file di snapshot](#open-a-snapshot-file). |
| **Fai il tour** | Mostra in circa un minuto le parti principali dell’applicazione, con un esempio simulato. Vedi [Il tour](#the-tour). |
| **Esegui esempio offline** | Crea due snapshot simulati e li apre come confronto. |
| **Ricostruisci indice** | Legge di nuovo ogni snapshot salvato e crea un elenco nuovo. Vedi [Ricostruisci indice](#rebuild-index). |
| **Sistema**, **Chiaro**, **Scuro** | Scelgono i colori. Vedi [Tema](#theme). |
| **Scorciatoie da tastiera** | Mostra l’elenco dei tasti. Vedi [Scorciatoie da tastiera](#keyboard-shortcuts). |
| **Informazioni su Modelshot** | Mostra la versione. **Licenza del carattere** apre la licenza delle lettere sullo schermo. |

**Esegui esempio offline** non richiede un account, una chiave né la rete, e non costa nulla. I suoi due snapshot hanno 12 domande ciascuno. Il primo ha solo risposte corrette, il secondo ne ha alcune sbagliate, così puoi vedere che aspetto ha una perdita. Le domande sono le stesse ogni volta.

Ogni esempio viene salvato in una propria cartella dentro `examples`, nella tua [cartella dei dati](#data-folder). Non viene aggiunto ai tuoi snapshot salvati. Per vedere in seguito uno dei suoi file, scegli **Apri snapshot…**. Puoi eliminare queste cartelle in qualsiasi momento.

L’esempio porta con sé un proprio [snapshot di riferimento](#baseline). Sparisce quando passi a un’altra pagina della barra laterale o apri un altro snapshot. Se ne avevi impostato uno tuo, in quel momento torna.

Mentre è in corso un’esecuzione che hai avviato, il menu aspetta che finisca. Un’esecuzione pianificata non lo blocca.

Nel terminale, ogni voce è un comando a sé, come `modelshot manual`, `modelshot paths` o `modelshot --version`.

### Scorciatoie da tastiera

Tasti che aprono pagine, ti spostano tra i risultati e cambiano la dimensione del testo senza il puntatore. Nessuna scorciatoia avvia un’esecuzione né dà l’autorizzazione a inviare qualcosa.

Per vedere l’elenco nell’applicazione, scegli **Strumenti** e **Scorciatoie da tastiera**, oppure premi Ctrl e `/`. Su un Mac, premi Comando invece di Ctrl.

| Ovunque | Tasti |
| --- | --- |
| Nuovo snapshot | Ctrl e N |
| Cerca ovunque | Ctrl e F, oppure Ctrl e K |
| Snapshot | Ctrl e 1 |
| Benchmark | Ctrl e 2 |
| Pianificazione | Ctrl e 3 |
| Marketplace | Ctrl e 4 |
| Aprire un file di snapshot | Ctrl e O |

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
| Testo più grande, più piccolo o automatico | Ctrl e `+`, `-` o `0` |
| Testo più grande o più piccolo | Ctrl e la rotellina del mouse |
| Impostazioni | Ctrl e `,` |
| Chiudere un pannello | Esc |
| Mostrare l’elenco delle scorciatoie | Ctrl e `/` |

| Aiuto | Tasti |
| --- | --- |
| Aiuto sul controllo in uso, o sulla pagina | F1 |
| Aiuto su qualsiasi elemento dello schermo | Ctrl e un clic sull’elemento |

Un contorno indica il controllo su cui si trova la tastiera. Se tieni premuto Ctrl per un momento, tutto ciò che ha una spiegazione riceve un contorno. Vedi [Aiuto accanto a ogni opzione](#help-beside-every-option).

Che altro sapere:

- I tasti 1, 2, 3, J e K non fanno nulla mentre scrivi in un campo. Freccia su e Freccia giù spostano comunque l’elenco delle risposte mentre cerchi al suo interno.
- Anche la linea tra l’elenco delle risposte e la risposta è un controllo. Raggiungila con Tab, poi premi Freccia sinistra o Freccia destra per cambiare la larghezza dell’elenco. Puoi anche trascinarla. Un doppio clic la riporta alla prima larghezza.
- I tasti della prima tabella, e quelli per **Impostazioni** e per l’elenco delle scorciatoie, aspettano mentre è in corso un’esecuzione che hai avviato. Aspettano anche mentre è aperto il modulo **Valuta la risposta**, una finestra di dialogo per i file, la ricerca o un altro pannello, e mentre questa guida copre la pagina.
- Durante [il tour](#the-tour), Freccia sinistra e Freccia destra cambiano passo ed Esc lo termina.

Nel terminale, gli unici tasti sono Ctrl e C, che terminano un’esecuzione in modo ordinato.

### Ricostruisci indice

L’indice è un piccolo file che permette all’elenco degli snapshot di aprirsi in fretta. La ricostruzione legge di nuovo ogni file di snapshot e crea un nuovo indice. Non cambia nessuno snapshot.

Ricostruiscilo quando l’elenco non corrisponde ai file sul disco:

- Hai copiato, rinominato, sostituito o eliminato file nella cartella `snapshots` mentre l’applicazione era aperta.
- Un comando in un terminale ha salvato uno snapshot mentre l’applicazione era aperta.
- La pagina Snapshot mostra **Indice non disponibile. I file locali vengono letti direttamente.** L’indice è danneggiato o non si può aprire. L’elenco funziona comunque, ma può impiegare più tempo a caricarsi.

Scegli **Strumenti**, poi **Ricostruisci indice**. Con molti file o con file grandi può richiedere un po’ di tempo. Alla fine compare uno di questi due messaggi:

- **File di snapshot riletti e cronologia ricostruita.** L’elenco è aggiornato.
- **File di snapshot riletti. Non è stato possibile scrivere l’indice, quindi i file vengono letti ogni volta.** L’elenco è giusto, ma non è possibile scrivere nella [cartella dei dati](#data-folder). Verifica i permessi di quella cartella e lo spazio libero sul disco.

Modelshot legge la cartella anche a ogni avvio e dopo ogni esecuzione, quindi ne hai bisogno di rado. Vengono elencati solo i file che si trovano direttamente in `snapshots` e il cui nome finisce in `.modelshot`.

Lungo il percorso ogni file viene controllato. Un file che non supera il controllo viene mostrato come **Snapshot non valido** e resta dov’è. Lo stesso snapshot con due nomi conta una volta sola. Vedi [File interrotti, danneggiati e duplicati](#interrupted-damaged-and-duplicate-files).

L’indice è il file `history.sqlite3` nella cartella dei dati. Contiene nomi di file, orari, provider, nomi di modelli, nomi di benchmark e punteggi, ma nessuna domanda né risposta. Un indice danneggiato non viene eliminato. Riceve un nuovo nome che comincia con `history-damaged`.

La ricostruzione non può recuperare uno snapshot il cui file non c’è più. Per quello ti serve una [copia di sicurezza](#back-up-or-move-your-data).

Nel terminale, `modelshot history --rebuild` fa la stessa cosa e stampa l’elenco.

## File e privacy

### Cartella dei dati

Una cartella su questo computer contiene tutto ciò che Modelshot salva per te: snapshot, i tuoi benchmark, report e impostazioni. Se rimuovi l’applicazione, questa cartella resta al suo posto.

Per vedere dove si trova, apri **Impostazioni** e guarda **Cartella dei dati** in **I tuoi file**. Lì c’è il percorso, e **Copia percorso** lo copia. Incollalo nella barra dell’indirizzo di un gestore di file o in un terminale.

| Sistema | Posizione abituale |
| --- | --- |
| Windows | `%LOCALAPPDATA%\Modelshot\data` |
| macOS | `~/Library/Application Support/io.github.occarjlg6.Modelshot` |
| Linux | `~/.local/share/modelshot` |

In Linux la variabile `XDG_DATA_HOME` può spostarla. In Windows e macOS resta in uso la cartella di una delle prime versioni di anteprima, se ne hai una.

| Nella cartella | Che cosa contiene |
| --- | --- |
| `snapshots` | I tuoi snapshot, un file ciascuno. Un file che finisce in `.pending` appartiene a un’esecuzione in corso o a una interrotta. |
| `benchmarks` | I benchmark della [tua libreria](#your-library), anche quelli che hai scaricato. |
| `exports` | La posizione proposta per i report e gli altri file che salvi. |
| `examples` | Coppie di snapshot simulati create dal tour e da **Esegui esempio offline**. Puoi eliminarle. |
| `recovered` | I file di esecuzioni interrotte, conservati dopo **Recupera offline**. |
| `marketplace` | L’ultimo elenco del [Marketplace](#marketplace-page) e il tuo [accesso](#sign-in-to-a-marketplace). Se la elimini, ti disconnetti su questo computer. |
| `preferences.json` | Quello che [Ricorda scelte](#save-defaults) ha conservato per il modulo di un nuovo snapshot. |
| `saved.json` | I tuoi [modelli salvati](#saved-models) e i tuoi [profili di impostazioni](#settings-profiles). |
| `interface.json` | Le scelte della [pagina Impostazioni](#settings-page) e la dimensione della finestra. |
| `kept-keys.json` | I nomi dei provider di cui il tuo sistema ricorda la chiave. Non contiene mai una chiave. |
| `baseline.id` | Quale snapshot è impostato come [riferimento](#baseline). |
| `history.sqlite3` | L’[indice](#rebuild-index), un elenco che si può ricreare. |
| `.lock` | Un file vuoto. Serve perché l’applicazione e il terminale si alternino quando entrambi cambiano qualcosa. |

Cartelle e file compaiono quando servono per la prima volta, quindi i tuoi possono essere di meno.

I nomi che cominciano con `preferences-before-reset`, `saved-before-reset`, `interface-damaged` o `history-damaged` sono vecchi file che non è stato possibile leggere. Modelshot li conserva invece di eliminarli. Lo stesso vale per un file in `benchmarks` che finisce in `.damaged`. Puoi eliminarli quando non ti serve quello che contengono.

In Linux e macOS, Modelshot crea le sue cartelle e i suoi file in modo che solo il tuo account utente possa leggerli. In Windows valgono i permessi della cartella superiore.

Per usare un’altra cartella, imposta la variabile `MODELSHOT_HOME` su un percorso completo prima di avviare l’applicazione o un comando. La usano entrambi. Così tieni separati progetti diversi:

```sh
export MODELSHOT_HOME="$HOME/modelshot-work"
modelshot-desktop
```

In PowerShell in Windows:

```powershell
$env:MODELSHOT_HOME = "$HOME\modelshot-work"
modelshot-desktop
```

Nel terminale, `modelshot paths` stampa le posizioni dei tuoi file, e `modelshot paths --only data` solo questa cartella.

### Copia di sicurezza e spostamento dei dati

I tuoi snapshot esistono solo su questo computer finché non li copi. Una copia della cartella dei dati è una copia di sicurezza di tutti, e la stessa copia sposta il tuo lavoro su un altro computer.

Per creare una copia di sicurezza:

1. Lascia finire ogni esecuzione, poi chiudi l’applicazione.
2. Trova la [cartella dei dati](#data-folder). **Copia percorso** in **Impostazioni** ti dà la sua posizione.
3. Copia l’intera cartella in un luogo privato, per esempio su un disco che usi solo tu.

I file che hai salvato in altre cartelle non ne fanno parte. Copia anche quelli.

Se non vuoi copiare tutto, scegli da questo elenco:

| Copia | Per conservare |
| --- | --- |
| `snapshots` e `baseline.id` | I tuoi risultati e lo [snapshot di riferimento](#baseline) impostato |
| `benchmarks` | Le domande tue e quelle scaricate |
| `exports` | I report e gli altri file che hai salvato lì |
| `preferences.json` e `saved.json` | Le impostazioni predefinite, i modelli e i profili di impostazioni salvati |
| `interface.json` | La dimensione del testo, il tema e le altre scelte in **Impostazioni** |

Non ti servono mai `history.sqlite3` né `marketplace`. Modelshot ricrea il primo e l’elenco, e tu puoi effettuare di nuovo l’accesso. Escludi `marketplace` da una copia che altri possono aprire, perché contiene il tuo [accesso](#sign-in-to-a-marketplace) per un massimo di 90 giorni.

Le chiavi API non sono nella cartella. Se hai [salvato una chiave](#remember-a-key), la conserva l’archivio delle password del tuo sistema, e una copia della cartella non la comprende. Inserisci di nuovo le tue chiavi sull’altro computer.

Per passare a un altro computer o ripristinare una copia di sicurezza:

1. Installa lì Modelshot e avvialo una volta, in modo che la cartella dei dati esista. Poi chiudilo.
2. Copia i tuoi file nelle stesse posizioni dentro quella cartella. Non sostituire un file che ti serve ancora.
3. Avvia l’applicazione. Gli snapshot compaiono nell’elenco. Se l’applicazione era aperta mentre copiavi, scegli **Ricostruisci indice** in **Strumenti**.

Lo stesso snapshot con due nomi conta una volta sola. Per controllare un file, indica il suo percorso a questo comando:

```sh
modelshot verify before.modelshot
```

Una versione precedente di Modelshot può rifiutare file di una versione più recente, quindi installa la stessa versione o una più recente.

Tieni la cartella dei dati stessa su un disco di questo computer. Un’esecuzione con un modello reale deve bloccare un file lì, e alcuni dischi di rete non lo permettono. Una cartella che viene copiata in un servizio cloud invia lì le tue domande e risposte.

> Una copia di sicurezza non è cifrata. Chiunque possa aprirla può leggere ogni domanda e risposta che contiene.

### Informazioni private

Che cosa resta su questo computer, che cosa viene inviato ad altri, e che cosa possono rivelare i tuoi file. Modelshot funziona senza un account e non invia dati sull’utilizzo.

Qualcosa lascia questo computer solo in questi casi:

| Quando | Che cosa viene inviato, e a chi |
| --- | --- |
| Un’esecuzione con un provider cloud | Le domande, il tuo prompt di sistema, le impostazioni e la tua chiave API, a quel provider. A OpenRouter viene chiesto anche quanto è costata una risposta. |
| Un’esecuzione con un server su questo computer | Le domande, il tuo prompt di sistema e le impostazioni, a quel server. Il server può inoltrarli, e Modelshot non può vederlo. |
| **Carica modelli**, o Invio nel campo **Chiave API** | Una richiesta dell’elenco dei modelli, al provider o al server che hai scelto. Un provider cloud riceve anche la tua chiave. Non viene inviata nessuna domanda. |
| Un giudice AI, avviato in un terminale | La domanda, la risposta attesa, i criteri e la risposta, al giudice che indichi |
| **Marketplace** | Una richiesta dell’elenco, oppure del file e dei voti del benchmark che scegli, a `api.modelshot.dev` o all’elenco che usi al suo posto. Vede il tuo indirizzo di rete. |
| Un account nel marketplace | Il tuo accesso, e quello che pubblichi, voti, scrivi o segnali quando premi il pulsante che lo invia, allo stesso server |
| Un link come **Ottieni una chiave** | Il tuo browser web apre la pagina. |

Nessuna domanda va a un provider cloud prima che tu lo autorizzi. Vedi [Dove vanno i prompt](#where-prompts-go), [Giudice AI](#ai-judge) e [Pagina Marketplace](#marketplace-page). Un report salvato non carica nulla dalla rete quando lo apri.

I file non sono cifrati. Chiunque possa aprirli può leggerli, anche in una copia di sicurezza.

| File | Che cosa può rivelare |
| --- | --- |
| Snapshot, o un file che finisce in `.pending` | Domande, risposte attese, risposte, prompt di sistema, impostazioni e costi comunicati |
| Benchmark | Domande, risposte attese e spiegazioni |
| `saved.json` | I nomi dei tuoi modelli, gli indirizzi dei server e i prompt di sistema dei tuoi profili |
| `preferences.json` e l’indice | Nomi di file, orari, punteggi, nomi di modelli e l’indirizzo del server |
| File di accesso in `marketplace` | Il tuo nome GitHub. Chi ha il file può usare il tuo account del marketplace finché non ti disconnetti, per un massimo di 90 giorni. |
| Foglio risposte | Le domande e le risposte che hai scritto |
| File che finisce in `.private.json` | Le risposte attese di un foglio risposte |
| Report completo | Quasi tutto ciò che contiene lo snapshot |

Un report con **Solo dati aggregati** tralascia domande, risposte, nomi e impostazioni. Totali piccoli possono comunque rivelare qualcosa, quindi leggilo prima di condividerlo. Vedi [Esporta un report](#export-a-report).

Una [chiave API](#api-key) non viene mai scritta in un file di Modelshot. Resta in memoria finché non chiudi l’applicazione. Se spunti la casella per [ricordare la chiave](#remember-a-key), la conserva l’archivio delle password del tuo sistema. Questo protegge la chiave se qualcuno copia il tuo disco, ma non da un altro programma che funziona con il tuo account. Vedi [Ricorda una chiave](#remember-a-key).

Modelshot cerca anche nei tuoi testi e file le chiavi che conosce:

- Se una risposta ripete la tua chiave, la risposta viene scartata.
- Un’esecuzione non parte se le sue domande o il suo prompt di sistema contengono la chiave.
- Un benchmark, un modello salvato, un profilo di impostazioni o delle impostazioni predefinite che contengono la chiave vengono rifiutati.
- Un report che contiene una chiave non viene salvato, sia che tu abbia scritto la chiave, sia che la ricordi Modelshot, sia che si trovi in una [variabile d’ambiente](#api-key).
- Uno snapshot che contiene la chiave di una variabile d’ambiente non viene aperto. Una chiave che hai scritto o che Modelshot ricorda lì non viene cercata.

Questo trova solo una chiave completa di almeno 8 caratteri, non una sua parte o una forma modificata. Perciò non scrivere mai una chiave in una domanda, in un ID di modello, in un prompt di sistema o in un comando. Se altri possono aver visto una chiave, revocala sul sito web del provider.

Prima di rimuovere Modelshot da un computer, togli la spunta a **Salva questa chiave in modo sicuro in …** per ogni provider. Altrimenti l’archivio delle password continuerebbe a conservare le [chiavi salvate](#remember-a-key).

Un checksum in uno snapshot mostra che il file non è stato alterato per errore. Non prova chi l’ha scritto.

Se trovi un problema di sicurezza, non descriverlo nell’elenco pubblico dei problemi. Segnalalo tramite la [pagina di sicurezza](https://github.com/occarjlg6/modelshot/security).

### Preferenze danneggiate

Il file con le tue impostazioni predefinite salvate non si può leggere, quindi Modelshot è partito con quelle offline, che sono sicure. I tuoi snapshot non ne risentono, e il vecchio file viene conservato.

Sopra ogni pagina c’è allora questo messaggio: **Impossibile leggere preferences.json. Modelshot è partito con le impostazioni predefinite offline.** La causa più comune è una modifica a mano, un valore fuori dai suoi limiti, un disco danneggiato o un file di una versione più recente.

Puoi lavorare come al solito. Il modulo per un nuovo snapshot parte con una simulazione, quindi non viene inviato nulla per errore. Finché non risolvi il problema, il modulo non mostra **Ricorda scelte**, e i comandi che usano le impostazioni predefinite, come `modelshot snapshot`, si fermano con **cannot read preferences.json safely.**

Per risolverlo:

1. Arresta un’esecuzione o una pianificazione, se ce n’è una attiva. Il pulsante aspetta che finisca.
2. Scegli **Conserva il vecchio file e ripristina le predefinite** nel messaggio.
3. Leggi la nota che compare. **Impostazioni predefinite offline ripristinate. Impostazioni precedenti salvate in** è seguito dalla posizione del vecchio file.
4. Compila di nuovo il modulo per un [nuovo snapshot](#new-snapshot) e scegli **Ricorda scelte**. Il pulsante è in **Impostazioni avanzate**.

Il vecchio file finisce in una cartella il cui nome comincia con `preferences-before-reset`, dentro la [cartella dei dati](#data-folder). Puoi aprirlo con un editor di testo per cercare i tuoi valori precedenti. Anche il modulo torna allo stato iniziale, quindi finisci uno snapshot che stai preparando prima di scegliere il pulsante.

Le impostazioni predefinite offline sono:

| Impostazione | Valore |
| --- | --- |
| Provider e modello | Simulazione, tutte corrette |
| Dimensione del benchmark | Rapido |
| Prove per domanda | 1 |
| Max token di output | 512 |
| Domande aggiuntive e indirizzo del server | Nessuno |

Altri due file possono danneggiarsi allo stesso modo:

- Se è danneggiato `saved.json`, il modulo dice **Impossibile leggere i modelli e i profili salvati.** Scegli **Dettagli** e poi **Conserva il vecchio file e ricomincia**. Il vecchio file finisce in una cartella il cui nome comincia con `saved-before-reset`, e i tuoi elenchi di modelli e profili salvati sono di nuovo vuoti. Puoi scrivere un ID di modello anche senza.
- Se è danneggiato `interface.json`, le scelte in **Impostazioni** tornano ai valori predefiniti senza un messaggio. Sceglile di nuovo. Il vecchio file viene conservato con un nome che comincia con `interface-damaged`.

Nel terminale, `modelshot config --reset` fa la stessa cosa per le preferenze, e `modelshot saved reset` per i modelli e i profili salvati. Se l’applicazione è aperta, riavviala dopo.

## Riga di comando

### Nozioni di base sulla riga di comando

Il comando modelshot svolge il lavoro dell’applicazione da un terminale. È adatto a script e a computer senza schermo, e usa gli stessi file salvati.

Il comando fa parte del pacchetto con l’applicazione. In quella cartella, scrivi `./modelshot` in Linux e macOS o `.\modelshot.exe` in PowerShell invece di `modelshot`. Dal codice sorgente, esegui `cargo fetch --locked` e poi `cargo install --path crates/modelshot-cli --frozen`.

Per cominciare, scrivi questi comandi. Non richiedono una chiave e non inviano nulla:

```sh
modelshot demo
modelshot snapshot --model mock:perfect --seed 42
modelshot history
```

| Comando | Che cosa fa |
| --- | --- |
| `init`, `config`, `paths` | [Preparano la cartella dei dati e le tue impostazioni predefinite](#setup-commands) |
| `demo` | Salva una coppia simulata di snapshot e li confronta |
| `manual` | Mostra questa guida |
| `snapshot`, `recheck`, `watch` | [Comandi per creare e ripetere snapshot](#capture-and-repeat-commands) |
| `prepare`, `import` | [Comandi per l’importazione manuale](#manual-answer-commands) |
| `inspect`, `compare`, `find`, `verify` | [Comandi di lettura](#reading-commands) |
| `regrade`, `review`, `judge` | [Comandi per la valutazione](#grading-and-review-commands) |
| `export`, `history`, `baseline`, `trend`, `recover` | [Comandi per esportazione e cronologia](#export-and-history-commands) |
| `benchmark` | [Comandi per i benchmark](#benchmark-commands) |
| `marketplace` | [Comandi per il marketplace](#marketplace-commands) |
| `key`, `models`, `saved` | [Comandi per chiavi e modelli](#key-and-model-commands) |
| `calibrate`, `power`, `sandbox` | [Comandi per progettare uno studio](#study-design-commands) |

`modelshot help` e `modelshot --help` elencano tutti i comandi in gruppi, e le variabili e i codici di uscita qui sotto. `modelshot snapshot --help` spiega le opzioni di uno, e `modelshot --version` mostra la versione.

In questo capitolo, una parola in maiuscolo sta per un valore che scrivi tu. Un `\` alla fine di una riga significa che il comando continua nella riga successiva. In PowerShell, omettilo e scrivi l’intero comando su una sola riga.

**L’applicazione e il terminale**

Quello che puoi fare nella finestra, puoi farlo qui. La maggior parte delle sezioni di questa guida ha una riga che comincia con “Nel terminale” e indica il comando. Gli snapshot, i benchmark, le impostazioni predefinite, i modelli salvati, i profili di impostazioni, le chiavi ricordate e lo snapshot di riferimento sono in comune, quindi una modifica da una parte si vede anche dall’altra.

**Autorizzazione e chiavi**

- Un’esecuzione parte appena premi Invio. Nessun comando chiede “sei sicuro”, quindi funzionano tutti in uno script.
- Un provider cloud viene usato solo con `--allow-remote`. Un server su questo computer non richiede questa opzione.
- Non scrivere una chiave in un comando, perché i terminali conservano un elenco di ciò che hai scritto. Se lo fai, il comando viene rifiutato o non trova nulla, e non ripete la chiave. In quel caso creane una nuova presso il provider. Solo un nome per `--out` non viene controllato. Una chiave proviene da una variabile d’ambiente o da quelle che hai [salvato](#key-and-model-commands).

**File**

- Un risultato non sostituisce mai un file. Per un nome già in uso leggi **already exists. Choose a new filename to preserve the original**.
- La cartella per un risultato deve già esistere. Solo `demo` crea la propria cartella.
- Un nome con la fine di un altro tipo di file viene rifiutato, per esempio `answers.csv` per uno snapshot o `quiz.modelshot` per un foglio. La fine `.json` funziona per tutti, tranne una copia creata con `benchmark export` e il PDF di `manual`. Un nome senza una fine di questo tipo resta com’è, oppure riceve quella abituale dove lo dice questo capitolo.
- `export` e `benchmark export` accettano anche una cartella e scelgono il nome. Qualsiasi altro comando che salva uno snapshot, un foglio o un benchmark dice che **is a folder** e mostra un nome completo.
- Senza `--out`, un nuovo snapshot va nella tua cartella `snapshots`. Se alla fine dell’esecuzione non è possibile scrivere il file, per esempio perché un altro ha preso il suo nome, le risposte restano in un file accanto che finisce in `.pending`, e il messaggio indica il comando che le salva. Se anche quel file non c’è più, lo snapshot va nella tua cartella `snapshots`, e il messaggio indica la posizione.

**Output e codici di uscita**

I risultati vanno nell’output standard, il testo che uno script può salvare in un file con `>`. Il motivo di un errore e l’avanzamento di un’esecuzione reale vanno nell’errore standard, che resta sullo schermo.

| Codice di uscita | Significato |
| --- | --- |
| 0 | Il comando ha svolto il suo lavoro. Vale anche per un’esecuzione in cui mancano alcune risposte, purché una sia arrivata completa. |
| 1 | Il comando non è riuscito, oppure un controllo che hai chiesto non è stato superato. Il motivo comincia con `modelshot:`. |
| 2 | Il comando non è stato capito, per esempio a causa di un’opzione sbagliata. Il motivo comincia con `error:`, oppure con `modelshot:` se puoi aver scritto una chiave. |
| 130 | Hai arrestato un’esecuzione con Ctrl e C, oppure si è chiuso il programma che leggeva il suo output. |

Un codice 1 non significa sempre che non sia stato salvato nulla. Se nessuna risposta di un modello reale è arrivata completa, o se un giudice non ha dato una valutazione utilizzabile, prima viene salvato il risultato e viene indicato il suo file.

**Arrestare un’esecuzione**

Ctrl e C terminano un’esecuzione dopo la richiesta in corso e salvano le risposte arrivate. Premili una seconda volta per uscire subito. L’ultima riga dice allora che cosa è rimasto:

- **The answers so far are kept.** Il comando che segue, `modelshot recover` con un file, le salva.
- **No answer had arrived.** Puoi eliminare il file indicato. L’ultima richiesta può comunque essere costata denaro.
- **Nothing was saved.** È stato interrogato un giudice, e quella richiesta può comunque essere costata denaro.
- **The snapshot is saved in** e un file. L’esecuzione era già finita.

Se passi l’output a un altro programma, come `head`, e quel programma si chiude, l’esecuzione termina come dopo i primi Ctrl e C. In Windows un’esecuzione se ne accorge solo prima della sua prima richiesta.

Per far continuare un lungo `watch` dopo che hai chiuso il terminale, avvialo con `nohup` in Linux e macOS. In Linux, il comando `kill` con il numero del processo poi lo arresta e salva. In macOS termina subito, e `modelshot recover` salva le risposte.

**Variabili per le cartelle**

| Variabile | Che cosa cambia |
| --- | --- |
| `MODELSHOT_HOME` | La [cartella dei dati](#data-folder). Richiede un percorso completo. Senza, viene usata la cartella abituale del tuo sistema. |
| `MODELSHOT_MARKETPLACE` | La posizione del [marketplace](#marketplace-page), un indirizzo `https` o una cartella. Senza, Modelshot usa il proprio in `https://api.modelshot.dev/v1/`. |

Anche l’applicazione legge entrambe le variabili. Impostale prima di avviarla. Per esempio, questo comando crea in Linux e macOS una seconda cartella dei dati, separata dalla tua:

```sh
MODELSHOT_HOME="$HOME/trial" modelshot init
```

### Indica uno snapshot

Ogni comando che legge uno snapshot accetta gli stessi nomi. Puoi indicare un file, i primi caratteri del suo ID, lo snapshot più recente o quello di riferimento.

| Che cosa scrivi | Quale snapshot |
| --- | --- |
| `before.modelshot` | Quel file, ovunque si trovi |
| `63152ef1` | Quello nella tua cartella `snapshots` il cui ID comincia così. Bastano quattro caratteri se nessun altro ID comincia allo stesso modo. |
| `latest` | Il più recente nella tua cartella `snapshots` |
| `baseline` | Quello che hai [impostato come riferimento](#baseline) |

`modelshot history` mostra l’ID di ogni snapshot. Scrivi `./` davanti a un file il cui nome comincia con un trattino. Un file con uno di questi nomi, nella cartella in cui si trova il tuo terminale, ha la precedenza su uno snapshot salvato. In questo capitolo e nell’aiuto, `SNAPSHOT` sta per uno qualsiasi di questi nomi.

```sh
modelshot baseline latest
modelshot compare baseline latest
```

`modelshot baseline SNAPSHOT` imposta come riferimento uno snapshot della tua cartella `snapshots`, come fa nell’applicazione il segnalibro accanto a ogni snapshot. Copia prima lì un file che si trova altrove. Senza un nome mostra quello impostato, e `--clear` lo rimuove come riferimento.

### Comandi di configurazione

Preparano la cartella dei dati, scelgono le impostazioni predefinite dei nuovi snapshot e leggono questa guida. Questi comandi non richiedono una chiave e non inviano nulla.

`init` crea la [cartella dei dati](#data-folder) e mostra dove si trova. Anche ogni altro comando la crea quando gli serve. `paths` mostra solo le posizioni dei tuoi file. Per uno script, `modelshot paths --only snapshots` stampa un percorso e nient’altro. Gli altri nomi sono `data`, `preferences`, `index`, `benchmarks`, `saved` ed `exports`.

`config` mostra le tue impostazioni predefinite. Con un’opzione le cambia, anche per l’applicazione:

```sh
modelshot config --provider ollama --model llama3.2
modelshot config --preset standard --writing true
```

| Opzione di `config` | All’inizio | Che cosa fa |
| --- | --- | --- |
| `--provider NAME` | `mock` | [Provider](#provider). Quando cambia, indica anche `--model`. |
| `--model NAME` | `perfect` | [ID modello](#model-identifier) |
| `--saved-model NAME` | Nessuno | Un modello che hai [salvato](#saved-models), al posto delle due opzioni qui sopra. Il suo nome breve funziona solo qui e non dopo `--model`. |
| `--endpoint URL` | `usual` | [Indirizzo del server](#server-address) di Ollama o di un altro server su questo computer. `usual` torna a quello abituale. |
| `--preset NAME` | `quick` | [Dimensione del benchmark](#benchmark-size): `quick`, `standard` o `thorough` |
| `--repeats N` | 1 | [Prove per domanda](#attempts-per-task), da 1 a 10 |
| `--max-output-tokens N` | 512 | [Max token di output](#output-token-cap), da 1 a 32768 |
| `--code`, `--writing`, `--repository` | `false` | Se i nuovi snapshot hanno queste [domande aggiuntive](#extra-tasks). Scrivi `true` o `false` dopo l’opzione. |
| `--reset` | Disattivata | Mette da parte il vecchio file e ripristina le impostazioni predefinite offline. Usala da sola. |

`mock` è il nome della [simulazione](#simulated-responses).

| Opzione di `demo` | Predefinito | Che cosa fa |
| --- | --- | --- |
| `--out FOLDER` | Nuova cartella in `modelshot-runs` | La cartella per la coppia, che non deve ancora esistere. La coppia non viene aggiunta ai tuoi snapshot salvati. La posizione abituale è dentro la cartella in cui si trova il tuo terminale. |
| `--seed N` | 42 | Quali domande usare |
| `--legacy` | Disattivata | Crea l’esempio con tre domande della prima versione |

`manual` da solo elenca le sezioni di questa guida. `modelshot manual seed` stampa una sezione, e altre parole vengono cercate.

| Opzione di `manual` | Che cosa fa |
| --- | --- |
| `--search` | Elenca le sezioni con queste parole, anche se una ce le ha come nome |
| `--all` | Stampa l’intera guida |
| `--out FILE` | Salva l’intera guida come file PDF. Il nome deve finire in `.pdf`. |

### Comandi per creare e ripetere snapshot

Il comando snapshot pone le domande di un benchmark e salva le risposte. Il comando recheck ripete una volta uno snapshot salvato, e il comando watch lo ripete a un intervallo stabilito.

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

I tuoi valori predefiniti sono quelli mostrati da `modelshot config`. Una domanda ripetuta torna invariata in ogni nuovo controllo, e una nuova viene sostituita da un’altra dello stesso tipo.

| Opzione | Predefinito | Che cosa fa |
| --- | --- | --- |
| `--preset NAME` | Il tuo | [Dimensione](#benchmark-size): `quick`, `standard` o `thorough` |
| `--seed N` | Dall’orologio | [Seed](#seed), un numero intero che sceglie le domande |
| `--repeats N` | Il tuo | [Prove](#attempts-per-task) per ogni domanda, da 1 a 10 |
| `--difficulty N` | Mista | [Livello](#difficulty) 1, 2 o 3 per tutte le domande |
| `--code` | Il tuo | Aggiunge due [programmi in Rust](#extra-tasks) da scrivere, uno tra le domande ripetute e uno tra quelle nuove. `--no-code` li esclude quando li aggiungono i tuoi valori predefiniti. |
| `--writing` | Il tuo | Aggiunge due [risposte a testo libero](#extra-tasks), che una persona o un giudice deve valutare. Il contrario è `--no-writing`. |
| `--repository` | Il tuo | Aggiunge due [correzioni di codice su più file](#extra-tasks). Il contrario è `--no-repository`. |
| `--pack NAME` | Nessuno | Usa un [benchmark](#benchmark-commands) della tua libreria, un file o `example` al posto delle domande integrate. Delle opzioni qui sopra, si possono usare insieme solo `--seed` e `--repeats`. `--benchmark` è la stessa opzione. |

**Modello, per tutti e tre i comandi**

`recheck` e `watch` prendono i valori dello snapshot che indichi invece dei tuoi valori predefiniti. Se cambi il provider, indica anche `--model`. Le impostazioni e i limiti passano al nuovo provider. Il prompt di sistema, l’importo di `--stop-at` e un’impostazione che il nuovo provider non conosce vengono tralasciati, e il programma li indica.

| Opzione | Predefinito | Che cosa fa |
| --- | --- | --- |
| `--provider NAME` | Il tuo | `mock`, `ollama`, `compatible`, `openai`, `openrouter`, `anthropic` o `gemini` |
| `--model NAME` | Il tuo | [ID modello](#model-identifier). Una simulazione è `mock:perfect`, `mock:regressed` o `mock:flaky`. |
| `--saved-model NAME` | Nessuno | Un modello che hai [salvato](#saved-models), al posto delle due opzioni qui sopra. Il suo nome breve funziona solo qui e non dopo `--model`. |
| `--endpoint URL` | Il tuo | [Indirizzo del server](#server-address) per `ollama` e `compatible`. Un nuovo controllo ti chiede di ripetere un indirizzo che non è né quello abituale né il tuo predefinito. |
| `--saved-profile NAME` | Nessuno | Prende le impostazioni di un [profilo](#settings-profiles). Un’opzione che scrivi ha la precedenza sul profilo. |
| `--default-settings` | Disattivata | Prende le impostazioni abituali invece di quelle dello snapshot o dei tuoi valori predefiniti. Il prompt di sistema e l’importo di `--stop-at` restano. |
| `--system TEXT` | Nessuno | [Prompt di sistema](#system-prompt). Un testo vuoto non ne invia nessuno. |
| `--system-file FILE` | Nessuno | Lo stesso da un file di testo, fino a 16 KiB |
| `--temperature N` | Non inviata | [Temperatura](#temperature), da 0 a 2, oppure da 0 a 1 per `anthropic` |
| `--top-p N` | Non inviato | [Top p](#top-p), da 0 a 1 |
| `--reasoning-effort WORD` | Non inviato | [Sforzo di ragionamento](#reasoning-effort): `minimal`, `low`, `medium`, `high` o `xhigh`. Solo per `openai`, `openrouter` e `compatible`. |
| `--max-output-tokens N` | Il tuo | [Max token di output](#output-token-cap), da 1 a 32768 |
| `--timeout-seconds N` | 90 | [Timeout](#timeout) per ogni richiesta, da 1 a 900 secondi |
| `--retries N` | 0 | [Nuovi tentativi](#retries) dopo una richiesta non riuscita, da 0 a 3 |
| `--max-requests N` | Nessun limite | [Max richieste](#max-requests) per ogni snapshot, nuovi tentativi compresi |
| `--stop-at USD` | Nessuno | [Arresta dopo costo comunicato (USD)](#stop-after-reported-usd), solo per `openrouter`. Per `watch` conta tutte le esecuzioni insieme. |
| `--budget USD` | Nessuno | Sempre rifiutata, perché nessun provider garantisce un limite fisso. Non viene inviato nulla. |
| `--allow-remote` | Disattivata | Autorizza un provider cloud |
| `--key-from WHERE` | `auto` | [Quale chiave usare](#key-and-model-commands): `auto`, `env`, `saved`, `ask` o `stdin`. Solo per un provider cloud. |

Una simulazione non accetta nessuna delle opzioni da `--endpoint` a `--stop-at`, tranne `--default-settings`.

**Solo per recheck e watch**

| Opzione | Predefinito | Che cosa fa |
| --- | --- | --- |
| `--keep-system-prompt` | Disattivata | Invia il prompt di sistema dello snapshot anche a un altro provider |
| `--unset NAME` | Nessuno | Rinuncia a un’impostazione dello snapshot: `system`, `temperature`, `top-p`, `reasoning-effort`, `max-output-tokens`, `max-requests` o `stop-at`. Ripetila per più impostazioni. Ha la precedenza anche su un profilo, e non può stare accanto all’opzione che imposta lo stesso valore. |
| `--fresh-seed N` | Dall’orologio | Seed delle domande nuove, per `recheck`. Se ripete domande precedenti, ne viene usato e mostrato un altro. |
| `--every TIME` | Obbligatoria | [Intervallo](#interval) tra le esecuzioni, per `watch`. Un numero intero con `s`, `m`, `h`, `d` o `w`, per esempio `30m`. Da `1s` a `365d`. |
| `--runs N` | Nessun limite | [Numero di esecuzioni](#number-of-runs) di `watch`. Obbligatoria per un provider cloud. |
| `--start-now` | Disattivata | Avvia subito la prima esecuzione di `watch` e non dopo il primo intervallo |

**Eseguire e salvare**

| Opzione | Predefinito | Che cosa fa |
| --- | --- | --- |
| `--dry-run` | Disattivata | Mostra il piano e si ferma |
| `--show-questions` | Disattivata | Con `--dry-run`, stampa il prompt di sistema e ogni domanda come li riceverebbe il modello. Per `watch` sono le domande ripetute, perché quelle nuove vengono scelte quando parte ogni esecuzione. |
| `--execute-code` | Disattivata | [Esegue i programmi in Rust consegnati](#code-execution) in un container chiuso |
| `--out FILE` | Cartella `snapshots` | Dove salvare. Non per `watch`, che usa sempre quella cartella. |

Dopo il salvataggio `recheck` stampa anche un confronto, a meno che solo uno dei due sia una simulazione. `watch` stampa una riga di confronto dopo ogni esecuzione.

`watch` funziona finché il suo terminale è aperto. Salta un’esecuzione che partirebbe mentre quella precedente è ancora in corso. Finisce dopo l’ultima esecuzione, quando viene raggiunto l’importo di `--stop-at`, o quando un’esecuzione non riesce o si ferma prima del previsto.

### Comandi per l’importazione manuale

Usali quando puoi raggiungere un modello solo tramite la sua pagina o il suo programma. Un comando scrive un foglio di domande, e l’altro legge le risposte che vi inserisci.

1. Scrivi il foglio. Un secondo file, `sheet.json.private.json`, contiene le risposte attese. Tieni insieme i due file e non mostrare il secondo al modello.
2. Poni ogni `prompt` in una nuova conversazione e inserisci la risposta nel suo `answer`, tra virgolette doppie. Al suo interno, scrivi un a capo come `\n`, le virgolette doppie come `\"` e una barra inversa come `\\`. Lascia `null` dove non hai una risposta.
3. Importa il foglio.

```sh
modelshot prepare --seed 42 --out sheet.json
modelshot import sheet.json --model "my chat" --subject consumer
```

`prepare` accetta le opzioni sulle domande di [snapshot](#capture-and-repeat-commands), come `--preset`, `--writing` e `--pack`, e queste:

| Opzione | Predefinito | Che cosa fa |
| --- | --- | --- |
| `--out FILE` | Obbligatoria | Nome del nuovo foglio |
| `--baseline SNAPSHOT` | Nessuno | Ripete le domande di uno snapshot e ne aggiunge di nuove |

Con `--baseline`, l’opzione `--seed` sceglie solo le domande nuove. Le altre opzioni sulle domande vengono rifiutate.

| Opzione di `import` | Predefinito | Che cosa fa |
| --- | --- | --- |
| `--model NAME` | Obbligatoria | Il nome da registrare per il modello. `--saved-model NAME` lo prende da uno salvato. |
| `--subject NAME` | `unknown` | Da dove provengono le risposte: `consumer` per un’applicazione di chat, `local` per un modello sul tuo computer, `agent` per un programma che lavora in più passaggi, `api` per una connessione diretta, oppure `unknown`. È una nota e non cambia le valutazioni. |
| `--execute-code` | Disattivata | [Esegue i programmi in Rust consegnati](#code-execution) |
| `--out FILE` | Cartella `snapshots` | Dove salvare lo snapshot |

Una voce del foglio si presenta così, abbreviata. Cambia solo l’ultima riga:

```json
{
  "task": "replay-002",
  "attempt": 1,
  "prompt": "Solve 9 * (x + (40)) - (-15) = 141 for x...",
  "answer": "-26"
}
```

Una risposta può avere al massimo 32 KiB. Una risposta lasciata come `null` diventa **Mancante**, non sbagliata. Non cambiare l’ordine delle voci. Un foglio creato con `--baseline` viene importato come nuovo controllo, quindi puoi confrontarlo con quello snapshot, a meno che quello non sia una simulazione. L’applicazione fa lo stesso lavoro in [Importazione manuale](#manual-import).

Nessuno dei due comandi invia qualcosa. Quello che scrivi nella pagina di un modello va al suo provider.

### Comandi di lettura

Questi comandi mostrano che cosa contiene uno snapshot, controllano che il suo file sia integro e confrontano due snapshot. Non inviano nulla e non cambiano nulla.

- `inspect` mostra le impostazioni, i punteggi e ogni domanda con la sua risposta e la sua valutazione.
- `compare` dice che cosa è cambiato tra due snapshot e quanto è certo. Quello più vecchio viene per primo. Mostra le risposte cambiate, e `--details` mostra il resto.
- `find` cerca parole nelle domande e nelle risposte.
- `verify` controlla il checksum, le domande e i punteggi automatici.

```sh
modelshot inspect latest --list
modelshot inspect latest --task replay-001 --text
modelshot compare baseline latest --only changed
modelshot find latest "train" --limit 5
modelshot verify latest
```

| Opzione di `inspect` e `compare` | Che cosa fa |
| --- | --- |
| `--list` | Mostra una riga per ogni risposta, come la [mappa delle risposte](#answer-map) |
| `--task ID` | Mostra una domanda in base al suo ID nell’elenco, per esempio `replay-001`, oppure al suo ID o numero in un tuo benchmark. Un ID ha la precedenza su un numero. `--attempt N` ne mostra una prova. `--question` è la stessa opzione. |
| `--only KIND` | Mostra un solo tipo di risposte: `below` per quelle sotto il punteggio pieno, `ungraded`, `waiting` per quelle che aspettano una persona, `all`, oppure `changed` in un confronto |
| `--failures` | Tralascia le risposte con il punteggio pieno. In un confronto mostra le risposte alle domande ripetute sotto il punteggio pieno e quelle che hanno perso la valutazione. |
| `--search WORDS` | Mostra le domande con queste parole nell’ID, nella categoria, nell’abilità o nel titolo. Categoria e abilità funzionano anche insieme, per esempio `programming/rust-iterators`. |
| `--text` | Mostra domanda, risposta attesa e risposta così come sono state scritte, con i loro a capo |
| `--field PART` | Con `--task`, stampa un solo testo e nient’altro, per un file o un altro programma: `question`, `expected`, `answer`, oppure `before` in un confronto |
| `--skills` | Mostra il punteggio di ogni abilità invece delle risposte |
| `--method NAME` | Conta solo le valutazioni `deterministic`, `ai` o `human` |

`deterministic` indica le regole automatiche, `ai` un giudice e `human` una persona. Vedi [Come vengono valutate le risposte](#how-answers-are-graded). Una risposta che non ha una valutazione di quel tipo conta allora come non valutata.

Se le domande di un tuo benchmark cambiano, ognuna ha una variante ripetuta e una nuova. Il suo numero le indica allora entrambe, quindi il programma te ne chiede una, per esempio `replay-001` o `fresh-001`.

| Opzione di `compare` | Predefinito | Che cosa fa |
| --- | --- | --- |
| `--details` | Disattivata | Mostra tutto: i punteggi e i [test](#changes-by-task-group) di ogni categoria, com’è andata ogni esecuzione, le impostazioni diverse e le risposte rimaste uguali |
| `--diff` | Disattivata | Mostra riga per riga in che cosa differiscono le due risposte a una domanda |
| `--fresh` | Disattivata | Mostra anche le risposte alle domande nuove dello snapshot più recente. Non hanno una risposta precedente. |
| `--threshold N` | 0.05 | La variazione più piccola che ti interesserebbe, da 0 a 1. Il valore 0.05 corrisponde a 5 punti percentuali. |
| `--fail-on-regression` | Disattivata | Termina con il codice di uscita 1 se una domanda ripetuta ha un punteggio più basso, o se nessuna si può confrontare |

`--fail-on-regression` serve per gli script. Reagisce a una sola risposta persa, che può dipendere anche solo dal caso. Non prova che il modello sia cambiato. Vedi [Quanto è certo un confronto](#how-sure-a-comparison-is). Un risultato negativo senza questa opzione termina comunque con 0.

`find` mostra le risposte che contengono tutte le parole, in maiuscolo o minuscolo e con o senza accenti. Cerca anche nella domanda e nel suo nome, e basta una parte di una parola più lunga. Con `--baseline SNAPSHOT` cerca anche nelle risposte di uno snapshot precedente, e `--limit N` cambia quante ne mostra, cioè 50.

`verify` accetta uno o più snapshot. Per ognuno stampa una riga con **Verified**, oppure dice che cosa non va. Non può sapere chi ha scritto il file.

`inspect` e `compare` leggono anche gli esempi della prima versione, cioè i file di `modelshot demo --legacy`. Per quelli, ometti tutte le opzioni tranne `--failures` e `--fail-on-regression` di `compare`.

Se leggi **incompatible runs**, vedi [Due snapshot non si possono confrontare](#two-snapshots-cannot-be-compared).

### Comandi per la valutazione

Questi comandi aggiungono o ripetono una valutazione senza cambiare lo snapshot che indichi. Il risultato è un nuovo file, quindi la valutazione precedente si può sempre rileggere.

- `regrade` applica di nuovo le regole automatiche alle risposte salvate. Salva un nuovo file se una valutazione è cambiata, oppure sempre con `--out`. Vedi [Rivaluta offline](#regrade-offline).
- `review` aggiunge la valutazione di una persona. Vedi [Valuta una risposta](#review-an-answer).
- `judge` invia una risposta a testo libero a un secondo modello perché la valuti. Vedi [Giudice AI](#ai-judge).

`review` lavora in tre passaggi. Elenca le risposte che aspettano una persona, ne mostra una con i suoi criteri, e salva i tuoi giudizi:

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

Un giudizio è formato da `pass` o `fail`, due punti e il motivo, che può avere fino a 2048 byte, circa 2.000 lettere. Una risposta a testo libero ne richiede uno per ogni criterio, nello stesso ordine. Qualsiasi altra risposta ne richiede uno solo in tutto, che ha la precedenza sulla valutazione automatica. La risposta deve essere completa.

| Opzione | Predefinito | Che cosa fa |
| --- | --- | --- |
| `--task ID` | Obbligatoria per `judge` | La domanda da leggere o da valutare, per `review` e `judge`. Accetta gli stessi nomi di `inspect`. |
| `--attempt N` | 1 | Quale prova, per `review` e `judge` |
| `--reviewer NAME` | Obbligatoria per una valutazione | Chi dà la valutazione, per `review`. Il nome viene salvato nello snapshot. |
| `--mark MARK` | Nessuno | Un giudizio, per `review`. Ripetila per ogni criterio. |
| `--verdict FILE` | Nessuno | I giudizi in un file, invece, fino a 64 KiB, oppure `-` per l’input standard |
| `--offline` | Sempre attiva | Per `regrade`. Non ha effetto, perché `regrade` non invia mai nulla. |
| `--out FILE` | Cartella `snapshots` | Dove salvare il nuovo snapshot |

Un file per `--verdict` si presenta così:

```json
{
  "marks": [
    { "pass": true, "evidence": "Explains R1 correctly." },
    { "pass": true, "evidence": "Explains the hold under R2." },
    { "pass": false, "evidence": "Leaves out the limit in R3." }
  ]
}
```

`judge` accetta solo una risposta completa a testo libero. Accetta anche le [opzioni sul modello](#capture-and-repeat-commands), da `--provider` a `--key-from`. Indica il giudice con `--provider` e `--model`, oppure con `--saved-model`. Una simulazione non può fare da giudice. Un provider cloud richiede `--allow-remote` e la sua chiave. Con `--dry-run` mostra che cosa verrebbe inviato e che cosa manca ancora, e non invia nulla.

> Un giudice riceve la domanda, le regole di valutazione, la risposta attesa e la risposta. Ogni richiesta a un provider cloud può costare denaro.

Se la risposta del giudice non è una valutazione utilizzabile, il nuovo snapshot conserva quella risposta e la valutazione precedente, e il comando termina con il codice di uscita 1.

### Comandi per esportazione e cronologia

Scrivi un report che altri possono leggere senza Modelshot, elenca gli snapshot che hai salvato, e salva le risposte di un’esecuzione interrotta.

```sh
modelshot history --last 5
modelshot trend
modelshot export latest --baseline baseline --out report.html
```

| Opzione di `export` | Predefinito | Che cosa fa |
| --- | --- | --- |
| `--baseline SNAPSHOT` | Nessuno | Aggiunge un confronto con questo snapshot precedente |
| `--format NAME` | Dal nome del file, oppure `html` | `html` da leggere in un browser, `json` per altri programmi |
| `--redact` | Disattivata | Tralascia domande, risposte, nomi e impostazioni |
| `--with-history` | Disattivata | Aggiunge i punteggi di snapshot precedenti confrontabili del tuo elenco. Non insieme a `--redact` o `--method`. |
| `--method NAME` | Valutazione valida più recente | Usa solo le valutazioni `deterministic`, `ai` o `human`. Con `ai` e `human` il report tralascia le risposte che non hanno una valutazione di quel tipo. |
| `--out FILE` | Vedi sotto | Il nuovo report, o una cartella in cui metterlo. A un nome senza `.html` o `.json` viene aggiunta la fine. |

Senza `--out`, il report di uno snapshot che hai indicato con il suo file finisce accanto a quel file. Qualsiasi altro finisce nella cartella `exports` della tua cartella dei dati.

> Un report completo contiene tutte le domande e le risposte. Leggi [Informazioni private](#private-information) prima di condividerne uno.

`--with-history` richiede almeno due esecuzioni complete dello stesso modello e delle stesse domande nella tua cartella `snapshots`, compresa questa. Altrimenti il report viene salvato senza il grafico della cronologia, e un messaggio lo dice.

| Opzione di `history` | Predefinito | Che cosa fa |
| --- | --- | --- |
| `--search WORDS` | Tutti | Elenca gli snapshot il cui modello, provider, benchmark, tipo e data contengono tutte queste parole |
| `--model NAME` | Tutti i modelli | Elenca un solo modello. Scrivi il nome esatto. |
| `--since TIME` | Tutti | Elenca quelli salvati da allora: un’età come `7d`, o una data come `2026-12-01` |
| `--last N` | Tutti | Elenca solo i più recenti, in questo numero |
| `--json` | Disattivata | Stampa l’elenco per altri programmi, con l’ID e il percorso completi di ogni snapshot |
| `--threshold N` | 0.05 | Di quanto deve spostarsi il punteggio delle domande ripetute per essere considerato una variazione, da 0 a 1 |
| `--rebuild` | Disattivata | Prima [ricostruisce l’indice](#rebuild-index) |

L’elenco mostra gli snapshot nella tua cartella `snapshots`, a partire dal più vecchio. Ognuno ha una riga con l’inizio del suo ID, l’ora, i punteggi e il modello. `inspect` e `--json` mostrano il percorso di un file. Uno snapshot che hai salvato altrove con `--out` lì manca. I file che non si possono leggere, le copie e le esecuzioni interrotte hanno righe proprie.

`trend` segue le esecuzioni con lo stesso modello, le stesse impostazioni e le stesse domande, e mostra come si è spostato il punteggio dall’una all’altra. Senza un nome prende l’esecuzione completa più recente. Ha le opzioni `--threshold` e `--json`. Non spiega perché un punteggio si è spostato. A partire da tre esecuzioni, sotto l’elenco ci sono tre numeri in punti percentuali:

- **change per run** è quanto si sposta in media il punteggio da un’esecuzione all’altra, se si considerano tutte le esecuzioni come un’unica retta.
- **largest step** è lo spostamento più grande tra due esecuzioni consecutive.
- **largest fall from an earlier high** è la distanza massima di un punteggio sotto il migliore che lo ha preceduto.

Le ultime parole confrontano questi numeri con `--threshold`, in quest’ordine. **abrupt change** significa che lo raggiunge lo spostamento più grande. **gradual change** significa che non lo raggiunge nessun singolo spostamento, ma la variazione per esecuzione, sommata dalla prima all’ultima, sì. **fall from an earlier high** significa che lo raggiunge solo il calo più grande. Altrimenti leggi **below threshold**.

`recover` salva le risposte di un’esecuzione interrotta. Se il programma o il computer si ferma durante un’esecuzione con un modello reale, resta un file che finisce in `.pending`, nella cartella `snapshots` o accanto al file che hai indicato con `--out`. `modelshot recover` elenca quelli nella tua cartella. Con il nome di un file, o con il nome che hai dato a `--out`, ne crea uno snapshot:

```sh
modelshot recover capture-1700000000000-4242.pending
```

Non viene inviato di nuovo nulla. Il nuovo snapshot è incompleto. La prima domanda senza una risposta riceve lo stato **Interrotta**, le altre **Annullata**. Un file `.pending` della tua cartella `snapshots` passa alla cartella `recovered`. Con `--keep` o `--out` resta dov’è, e `modelshot recover` continua a elencarlo. Uno che si trova accanto a un file di `--out` resta lì. Eliminalo dopo aver salvato le sue risposte, perché prima nessuna esecuzione può usare quel nome. `--out FILE` sceglie dove salvare lo snapshot. La richiesta che alla fine era ancora aperta può comunque essere addebitata. Un file danneggiato è nell’elenco con il motivo e senza un comando. Vedi [File interrotti, danneggiati e duplicati](#interrupted-damaged-and-duplicate-files).

### Comandi per i benchmark

Scrivi le tue domande con qualsiasi editor di testo, prova delle risposte, e aggiungi, leggi o condividi i benchmark della tua libreria. Questi comandi non inviano nulla.

```sh
modelshot benchmark new --example --out quiz.json
modelshot benchmark check quiz.json
modelshot benchmark try quiz.json --question 1 --answer 85
modelshot benchmark save quiz.json
modelshot snapshot --model mock:perfect --pack Everyday-questions
```

`new` scrive un foglio, un file `.json` con le tue domande. Aprilo in qualsiasi editor di testo, modificalo e salvalo. `check` indica tutto ciò che manca. `try` dice se una risposta conterebbe come giusta, e perché. `save` trasforma il foglio in un benchmark finito nella tua libreria.

| Comando | Che cosa fa |
| --- | --- |
| `list` | Mostra le dimensioni pronte, l’esempio pubblico e [la tua libreria](#your-library) |
| `show NAME` | Descrive un benchmark. `--questions` stampa tutte le sue domande. |
| `new` | Comincia un benchmark, vuoto, dall’esempio o da un foglio di calcolo |
| `edit NAME` | Crea una nuova versione di un benchmark. Quella precedente resta. |
| `check FILE` | Elenca tutto ciò che manca o è sbagliato in un foglio, un benchmark o una tabella |
| `try FILE` | Prova una risposta a una domanda |
| `save SHEET` | Salva un foglio nella tua libreria |
| `add FILE` | [Aggiunge un benchmark finito](#import-a-benchmark) che qualcuno ti ha inviato |
| `export NAME --out FILE` | [Scrive una copia da condividere](#export-a-benchmark) |

`NAME` è il nome nella tua libreria, un nome con la sua versione come `Quiz@2`, la parola `example`, oppure un file. Senza una versione indica la più recente. Se due benchmark diversi hanno lo stesso nome e la stessa versione, il nome non indica nessuno dei due. In quel caso indica il percorso del file, che `list` mostra.

**Leggere un benchmark**

`list` ha `--search WORDS` e `--json`. Le opzioni di `show` sono queste:

| Opzione di `show` | Che cosa fa |
| --- | --- |
| `--questions` | Stampa ogni domanda con la sua risposta |
| `--question N` | Stampa una domanda, in base al suo ID o al suo numero |
| `--version-of-question N` | Solo questa variante di una domanda che ne ha più di una |
| `--field PART` | Stampa un solo testo della domanda e nient’altro: `question`, `answer` o `explanation` |
| `--hide-answers` | Tralascia risposte, spiegazioni e criteri |
| `--seed N` | Quali domande di una dimensione pronta mostrare |

**Scrivere un benchmark**

`new` può leggere le domande da una tabella che un foglio di calcolo ha salvato come CSV o TSV. La prima colonna è la domanda, la seconda la risposta, e una terza può dire il perché:

```sh
modelshot benchmark new --from questions.csv --out my-quiz.json
```

| Opzione di `new` ed `edit` | Che cosa fa |
| --- | --- |
| `--out SHEET` | Scrive un foglio da modificare. Senza, il benchmark va subito nella tua libreria, e per questo servono delle domande. |
| `--from FILE` | Prende le domande da una tabella. `-` le legge dall’input standard. |
| `--name TEXT` | Il nome del benchmark |
| `--rotating` | Dà a ogni domanda [più varianti](#several-versions-of-a-question) |
| `--no-finish` | Non aggiunge la riga che chiede al modello di finire con “The answer is: X”. In `edit` si usa con `--from` e vale per quelle domande. Per le altre, cambia `ask_to_finish` nel foglio. |
| `--example` | Per `new`. Parte da tre domande finite. |
| `--rule RULE` | Per `new`. [Come vengono controllate le risposte](#how-to-check-the-reply): `short`, `exact`, `json` o `written` |
| `--dry-run` | Per `new`. Mostra che cosa verrebbe creato e non scrive nulla. |
| `--only LIST` | Per `edit`. Mantiene alcune domande, per esempio `1-10,15`. Funzionano anche gli ID. |
| `--fixed` | Per `edit`. Mantiene solo la prima variante di ogni domanda. |

In `new` e `save`, `--next-version` prende la prossima versione libera quando la tua libreria contiene già questa. Se dalla versione più recente non è cambiato nulla, non viene salvato nulla. Per `add`, `--keep-both` aggiunge un benchmark anche se un altro ha lo stesso nome e la stessa versione. Da quel momento solo il percorso del file dice quale dei due intendi, e il comando indica entrambi i percorsi. Se aggiungi una versione più alta, il nome da solo porta a quella, e il comando indica come raggiungere quella precedente.

Anche un benchmark che si chiama `quick`, `standard` o `thorough` come una dimensione pronta richiede la sua versione, per esempio `quick@1`.

`try` richiede `--question N` e la risposta: `--answer TEXT`, oppure `--answer-file FILE` per una lunga. Una domanda con più varianti accetta anche `--version-of-question N`.

Un foglio si spiega da solo nelle sue prime righe. Ha i campi `name`, `version`, `author`, `source` e `license` per l’intero benchmark, e un elenco di domande. Ogni domanda richiede `question` e `answer`. I campi `rule`, `ask_to_finish`, `explanation`, `topic`, `skill`, `level` e `id` si possono omettere.

### Comandi per il marketplace

Cerca e scarica benchmark condivisi da altre persone, o crea un tuo elenco condiviso. Tre comandi leggono un elenco, e tre lavorano solo con file sul tuo computer.

```sh
modelshot marketplace list --search sql
modelshot marketplace show read-sql
modelshot marketplace get read-sql
```

- `list` mostra i benchmark disponibili, ognuno con nome breve, versione, titolo, riassunto, numero di domande, lingua, condizioni e autore.
- `show NAME` descrive un benchmark, con il suo autore, le sue versioni e la sua prima domanda. Indica un autore precedente o condizioni precedenti quando il file li contiene.
- `get NAME` scarica un benchmark, lo controlla e lo aggiunge alla [tua libreria](#your-library), dove lo trova anche l’applicazione. Farlo due volte non cambia nulla.

`NAME` può avere una versione, per esempio `read-sql@1`. Senza, ottieni la più recente.

> Questi tre leggono ogni volta l’elenco da `api.modelshot.dev`, a meno che tu non aggiunga `--offline` a `list` o `show`. Il server vede il tuo indirizzo di rete come qualsiasi sito web. Non inviano chiavi, snapshot o benchmark, e non costano nulla.

| Opzione | Predefinito | Che cosa fa |
| --- | --- | --- |
| `--search WORDS` | Tutti | Per `list`. Mantiene i benchmark la cui descrizione contiene ogni parola. |
| `--language NAME` | Tutte | Per `list`. Mantiene una sola lingua, in base al suo codice o al suo nome inglese, per esempio `es` o `Spanish`. |
| `--topic NAME` | Tutti | Per `list`. Mantiene un solo argomento. Ripetila per averne diversi insieme. |
| `--topics` | Disattivata | Per `list`. Mostra le lingue e gli argomenti con il numero di benchmark. |
| `--sort ORDER` | `newest` | Per `list`. Comincia dai più recenti con `newest`, oppure, in un marketplace con account, usa `downloads` o `rating`. |
| `--json` | Disattivata | Per `list`. Stampa l’elenco per altri programmi. |
| `--version V` | La più recente | Per `show` e `get`. Sceglie una versione precedente, come `NAME@V`. |
| `--questions` | Disattivata | Per `show`. Scarica il benchmark, stampa i riconoscimenti del file e ogni domanda con la sua risposta attesa, e non salva nulla. |
| `--offline` | Disattivata | Per `list` e `show`. Legge la copia dell’ultimo elenco e non contatta nessuno. |
| `--out FILE` | La tua libreria | Per `get`. Scrive un nuovo file invece di aggiungerlo alla libreria. |
| `--keep-both` | Disattivata | Per `get`. Lo aggiunge anche se la tua libreria contiene un altro benchmark con questo nome e questa versione. Solo il percorso del file dice allora quale intendi. |
| `--from PLACE` | Il marketplace di Modelshot | Per tutti e tre. Legge un altro marketplace, un indirizzo `https` o una cartella. Ha la precedenza sulla variabile `MODELSHOT_MARKETPLACE`. |

Prova un benchmark con una simulazione prima di interrogare un modello reale:

```sh
modelshot snapshot --model mock:perfect --pack read-sql
```

**Un elenco tuo**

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

`prepare` prende un benchmark, aggiunge la descrizione e scrive un nuovo file. Il benchmark resta com’è.

| Opzione di `prepare` | Predefinito | Che cos’è |
| --- | --- | --- |
| `--title TEXT` | Obbligatoria | Il titolo nell’elenco, da 3 a 80 caratteri |
| `--summary TEXT` | Obbligatoria | Che cosa verifica, da 20 a 280 caratteri |
| `--author NAME` | Dal benchmark | Il nome che vedono tutti, da 2 a 200 caratteri |
| `--topics LIST` | Obbligatoria | Da uno a cinque argomenti separati da virgole, ognuno da 2 a 24 caratteri tra lettere, cifre e trattini. Le maiuscole e gli accenti vengono cambiati in lettere semplici, e gli spazi in trattini. |
| `--language CODE` | `en` | La lingua delle domande, un codice di due o tre lettere minuscole. `mul` significa più lingue. |
| `--name NAME` | Quello del benchmark | Un altro nome breve |
| `--version V` | Quella del benchmark | Un’altra versione |
| `--own-work` | Disattivata | Omette un autore precedente indicato nel benchmark, perché eri tu |
| `--terms NAME` | Dal benchmark, oppure `CC-BY-4.0` | Le [condizioni di riutilizzo](#share-your-own-benchmark): `CC-BY-4.0`, `CC0-1.0`, `CC-BY-SA-4.0`, `MIT` o `Apache-2.0`. Se il benchmark ne ha altre, restano nel file e nell’elenco, tranne `Private` e `Check original terms`. |
| `--out FILE` | Obbligatoria senza `--dry-run` | Nome del nuovo file |
| `--dry-run` | Disattivata | Controlla tutto e non scrive nulla |

`prepare` rifiuta un testo che sembra una chiave API. Una riga che comincia con **Check before you share it** segnala un indirizzo email o una cartella di un computer personale, con il numero della domanda. Segnala anche un autore e delle condizioni che il benchmark aveva già. Le condizioni precedenti valgono ancora, quindi condividilo solo se lo consentono. Il file viene salvato lo stesso. Se qualcosa non va, correggi il benchmark e preparalo di nuovo con un altro nome.

`accept FILE` controlla di nuovo il file preparato, lo copia nella cartella e aggiorna l’elenco. `index` riscrive l’elenco a partire dai file, per esempio dopo che ne hai eliminato uno.

| Opzione | Predefinito | Che cosa fa |
| --- | --- | --- |
| `--catalog FOLDER` | Obbligatoria | La cartella del marketplace, per `accept` e `index`. Deve già esistere. |
| `--check` | Disattivata | Per `index`. Non cambia nulla e termina con il codice di uscita 1 se un file o l’elenco non è in ordine. |

Entrambi i comandi rispettano queste regole:

- Una versione pubblicata non cambia mai. Dai a un benchmark corretto una nuova versione nell’[editor](#version-and-credits).
- Un nome breve appartiene al suo primo autore.
- Due benchmark con nomi brevi diversi non possono avere lo stesso titolo, né le stesse domande e risposte nello stesso ordine.

> Un file pubblicato contiene ogni domanda e risposta attesa. Rimuoverlo dalla cartella non ha effetto sulle copie che altre persone hanno già.

### Comandi per l’account del marketplace

Questi comandi fanno nel terminale ciò che le pagine del marketplace fanno con un account. Condividono l’accesso con l’applicazione, quindi basta accedere una volta.

```sh
modelshot marketplace login
modelshot marketplace prepare my-quiz \
    --title "Dates and calendars" \
    --summary "Counts days, finds weekdays and compares time zones." \
    --author "Your name" --topics "dates, planning" --out dates.json
modelshot marketplace publish dates.json
```

L’ultimo comando non pubblica ancora nulla. Dice dove leggere le condizioni e quale data hanno. Ripetilo con quella data, come in `--accept-terms 2026-12-22`, per accettarle e per confermare che puoi condividere il file.

| Comando | Che cosa fa |
| --- | --- |
| `login` | Mostra un codice per [accedere](#sign-in-to-a-marketplace) e aspetta |
| `logout` | Ti disconnette qui, o su tutti i tuoi computer con `--everywhere` |
| `account` | Mostra i tuoi benchmark, voti e segnalazioni nel [tuo account](#marketplace-account) |
| `publish FILE` | [Pubblica](#publish-a-benchmark) un file scritto da `prepare` |
| `withdraw NAME VERSION` | Ritira una versione, con `--yes` |
| `ratings NAME` | Mostra i voti di un benchmark |
| `rate NAME` | Lo [vota](#rate-a-shared-benchmark) con `--stars N`, e con un commento in `--text`. Senza `--text` un commento precedente resta, e `--text ""` lo elimina. |
| `unrate NAME` | Elimina il tuo voto. Se un moderatore lo ha nascosto, viene eliminato solo il testo. |
| `report NAME` | [Segnala](#report-a-shared-benchmark) un problema con `--reason` e `--detail` |
| `unreport NUMBER` | Elimina la tua segnalazione. `account` ne mostra il numero. |
| `delete-account` | Elimina l’account e ciò che ha pubblicato, con `--yes` |
| `moderate` | Il lavoro dei [moderatori](#moderation-page) |

| Opzione | Che cosa fa |
| --- | --- |
| `--accept-terms DATE` | Accetta le condizioni di questa data in `publish` |
| `--accept-remarks` | Pubblica con gli indirizzi email o i percorsi personali che sono stati trovati. Una chiave blocca sempre la pubblicazione. |
| `--version VERSION` | Segnala o nasconde questa versione. Senza, una segnalazione riguarda la più recente. |
| `--reason NAME` | `wrong`, `copied`, `private`, `harmful` o `other` |
| `--detail TEXT` | Che cosa dovrebbero sapere i moderatori, almeno 10 caratteri |
| `--nameless` | Omette il tuo nome GitHub dalla segnalazione |
| `--yes` | Conferma `withdraw`, `delete-account` e `moderate close-account`. Senza, dicono solo che cosa succederebbe. |
| `--from ADDRESS` | Usa un altro marketplace, in base al suo indirizzo `https`. Lo contengono allora anche i comandi suggeriti da un messaggio. |

I moderatori usano prima `moderate list`. `moderate read NAME VERSION` stampa i riconoscimenti del file e ogni domanda, e alla fine il comando che approva esattamente quel file, con il suo `--sha256`. `moderate hide NAME` richiede `--version` o `--every-version`, e il motivo in `--note`. Chiude anche le segnalazioni aperte su ciò che nasconde. `moderate ratings NAME` mostra il numero di ogni account, che `moderate hide-rating NAME` prende in `--account`. Modelshot non può annullare queste due azioni che nascondono, e nessuno dei due comandi chiede conferma. `moderate close-reports NAME VERSION` chiude le segnalazioni fino al numero in `--report`. `moderate close-account NUMBER` richiede `--yes`.

> Se leggi **The answer did not arrive, so this may have been done.**, la connessione si è interrotta dopo l’invio della tua richiesta. Controlla con `account` prima di ripeterla. Dopo `delete-account` non accedere per controllare, perché creeresti un nuovo account.

### Comandi per chiavi e modelli

Conserva la chiave di un provider cloud, guarda quali modelli offre un provider, e dai un nome ai modelli e alle impostazioni che usi spesso.

**Quale chiave usa un’esecuzione**

Senza un’opzione, un’esecuzione prende la chiave dalla variabile d’ambiente del provider, un valore con un nome che il terminale passa ai programmi che avvia. Se non ce n’è una, prende la chiave che hai salvato qui o nell’applicazione. Le variabili sono `OPENAI_API_KEY`, `ANTHROPIC_API_KEY`, `GEMINI_API_KEY` e `OPENROUTER_API_KEY`.

> Una chiave salvata non dà nessuna autorizzazione. Un’esecuzione con un provider cloud richiede ogni volta `--allow-remote`.

| Valore di `--key-from` | Da dove viene la chiave |
| --- | --- |
| `auto` | La variabile, altrimenti la chiave salvata |
| `env` | Solo la variabile |
| `saved` | Solo la chiave salvata |
| `ask` | La scrivi tu. Non viene mostrata né salvata. |
| `stdin` | Una riga dell’input standard |

**Salvare una chiave**

`key` conserva una chiave nell’archivio delle password del tuo sistema, lo stesso posto che [usa](#remember-a-key) l’applicazione. Funziona in Windows, e in Linux con GNOME Keyring. In macOS non viene salvato nulla, quindi usa la variabile o `--key-from ask`.

| Comando | Che cosa fa |
| --- | --- |
| `key list` | Dice quale chiave userebbe un’esecuzione per ogni provider. Non apre e non contatta nulla. |
| `key save PROVIDER` | Chiede la chiave, non la mostra e la salva. `--stdin` la legge dall’input standard, e `--from-env` prende quella della variabile. |
| `key check PROVIDER` | Chiede al provider se accetta la chiave. Non viene inviata nessuna domanda di un benchmark. |
| `key unlock` | Apre l’archivio delle password, se il tuo sistema l’aveva bloccato |
| `key forget PROVIDER` | Elimina la chiave salvata. L’archivio ne ha una per ogni provider, quindi questo vale anche per le tue altre cartelle dei dati. La chiave in sé funziona ancora finché non la elimini presso il provider. |

**Modelli di un provider**

```sh
modelshot models --provider ollama
```

`models` stampa l’[elenco](#models-of-a-provider) che fornisce il provider. `--search WORDS` ne mantiene alcuni, `--model ID` dice se uno è nell’elenco, e `--json` lo stampa per altri programmi. `key check` e `models` contattano un provider cloud solo con `--allow-remote`. Inviano la chiave e nessuna domanda.

**Modelli salvati**

```sh
modelshot saved model add ollama llama3.2 --name home
modelshot snapshot --saved-model home
```

`saved model` ha `list`, `add`, `edit` e `delete`. Cambiano anche i [modelli salvati](#saved-models) dell’applicazione.

| Opzione | Che cosa fa |
| --- | --- |
| `--name NAME` | Per `add` e `edit`. Un nome breve scelto da te. |
| `--endpoint URL` | Per `add` e `edit`. L’indirizzo di un server su questo computer. |
| `--from SNAPSHOT` | Per `add`. Salva il modello di uno snapshot. |
| `--id ID` | Per `edit`. Un altro ID del modello. |
| `--unset WORD` | Per `edit`. Toglie il `name` o l’`endpoint`. |
| `--provider NAME` | Per `list`. Solo i modelli di questo provider. |
| `--json` | Per `list`. Stampa l’elenco per altri programmi. |

**Profili di impostazioni**

```sh
modelshot saved profile add careful --temperature 0 --retries 2
modelshot snapshot --saved-profile careful --dry-run \
    --provider ollama --model llama3.2
```

`saved profile` ha `list`, `show`, `add`, `edit`, `copy` e `delete`. `add` e `edit` accettano le opzioni delle impostazioni di uno [snapshot](#capture-and-repeat-commands), da `--system` a `--max-requests`. `edit` accetta anche `--name` per un nuovo nome e `--unset` per un’impostazione che torna al suo valore predefinito. `add` può partire da uno snapshot con `--from SNAPSHOT`, e `--with-system-prompt` ne prende anche il prompt di sistema. `show` con `--provider` e `--model`, oppure con `--saved-model`, dice che cosa chiederebbe un’esecuzione a quel modello.

Se leggi che `saved.json` non si può leggere, `modelshot saved reset` mette da parte il file e comincia un elenco vuoto.

### Comandi per progettare uno studio

Questi comandi ti aiutano a preparare uno studio accurato. Verificano se i livelli di difficoltà si comportano come previsto, stimano quante domande ti servono, e provano la protezione per i programmi consegnati.

`calibrate` ti aiuta a vedere se il livello 3 è davvero più difficile del livello 1. Raggruppa i punteggi delle domande nuove per abilità e livello. Indica più snapshot dello stesso modello con le stesse impostazioni e lo stesso numero di prove. Una domanda che compare due volte conta una volta sola.

```sh
modelshot calibrate latest
```

| Opzione di `calibrate` | Predefinito | Che cosa fa |
| --- | --- | --- |
| `--method NAME` | `deterministic` | Quali valutazioni usare: `deterministic`, `ai` o `human` |
| `--json` | Disattivata | Stampa il punteggio di ogni domanda per altri programmi, senza il suo testo |

Un intervallo di confidenza al 95% compare solo per un gruppo con almeno 12 domande valutate i cui punteggi non sono tutti uguali. Altrimenti leggi **95% interval unavailable**. Pochi snapshot dicono poco sui livelli in generale. Un benchmark con domande fisse non ha domande nuove, quindi non c’è nulla da raggruppare.

`power` ti aiuta a decidere quante domande ti servono. Stima quanto spesso un confronto si accorgerebbe di una variazione reale. Indichi tu che cosa ti aspetti:

| Opzione di `power` | Predefinito | Che cosa fa |
| --- | --- | --- |
| `--pairs N` | Obbligatoria | Numero di domande ripetute, da 1 a 256 |
| `--discordance N` | Obbligatoria | Quota di domande che cambiano in una direzione o nell’altra, sopra 0 e fino a 1 |
| `--effect N` | Obbligatoria | Quota di quelle perse meno quota di quelle guadagnate, o il contrario. Non può superare la quota di domande che cambiano. |

```sh
modelshot power --pairs 50 --discordance 0.30 --effect 0.15
```

Qui cambia il 30% di 50 risposte, e una direzione prevale di 15 punti percentuali. Il risultato è 40,67%. A uno studio di questa dimensione una variazione simile sfuggirebbe più spesso di quanto la troverebbe. Un effetto negativo dà lo stesso risultato di uno positivo. La stima presuppone una sola prova per domanda, giusta o sbagliata, e domande indipendenti.

`sandbox` non ha opzioni. Controlla se questo computer può eseguire in un container isolato i programmi in Rust scritti da un modello, per cui serve Docker in Linux. Stampa il nome dell’immagine richiesta, cioè il sistema già preparato dentro il container. Modelshot non la scarica mai di sua iniziativa. Se manca qualcosa, il comando lo indica e termina con il codice di uscita 1. Le esecuzioni senza `--execute-code` non ne hanno bisogno. Vedi [Esecuzione del codice](#code-execution).

## Quando qualcosa va storto

### L’app non si avvia

Che cosa fare se non compare nessuna finestra, o se l’applicazione si chiude subito. I tuoi snapshot salvati non ne risentono.

Avvia l’applicazione da un terminale e leggi l’ultima riga. Dice che cosa manca.

```sh
modelshot-desktop
```

Se hai l’applicazione come pacchetto, apri il terminale nella sua cartella. In Linux scrivi `./modelshot-desktop`, su un Mac `./Modelshot.app/Contents/MacOS/modelshot-desktop`. La riga comincia con `Modelshot desktop`. In Windows l’applicazione non stampa nulla, quindi esegui `.\modelshot.exe init` in PowerShell. Mostra i messaggi sulla cartella dei dati.

| La riga contiene | Che cosa fare |
| --- | --- |
| **A graphical session is required.** | Il terminale non ha uno schermo, per esempio su un computer remoto. Avvia l’applicazione dal desktop, oppure usa la [riga di comando](#command-line-basics). |
| **Missing Linux keyboard libraries.** | Installa i pacchetti indicati sotto. |
| **MODELSHOT_HOME must be an absolute path** | La variabile contiene un percorso breve come `work`. Scrivilo per intero, per esempio `/home/ana/work`, oppure rimuovi la variabile. |
| **could not find a user data folder. Set MODELSHOT_HOME** | Il sistema non indica una cartella personale. Imposta la variabile. Vedi [Cartella dei dati](#data-folder). |
| **local storage error** | Non è possibile creare o leggere la cartella dei dati. Il resto della riga dà il motivo, per esempio un permesso che manca o un disco pieno. |
| **Failed to open connection to X server** | La variabile `DISPLAY` indica uno schermo che non risponde. Avvia l’applicazione da un terminale all’interno del tuo desktop. |
| Un altro testo con **winit** o **glutin** | Il driver grafico o la sessione del desktop ha un problema. Aggiorna il driver. In Linux installa anche i pacchetti indicati sotto. |

In Debian o Ubuntu:

```sh
sudo apt-get install libx11-6 libxcursor1 libxi6 libxrandr2 \
  libxcb1 libxkbcommon0 libxkbcommon-x11-0 libwayland-client0 \
  libegl1 libgl1 libgl1-mesa-dri
```

In Windows l’applicazione richiede Direct3D 12. Se lì non compare nessuna finestra, aggiorna Windows e il driver grafico.

Se il sistema dice che il programma non si può eseguire, il pacchetto può essere per un altro processore o sistema. Prendi quello adatto al tuo. I pacchetti non sono firmati da un editore verificato, quindi il tuo sistema può avvisarti. Lascia attiva la sua protezione, e non ignorare mai un avviso che dice che l’applicazione è danneggiata o dannosa. Confronta il pacchetto con il suo checksum nella [pagina Releases](https://github.com/occarjlg6/modelshot/releases), oppure compila l’applicazione dal codice sorgente.

Se la finestra si apre ma ha un aspetto sbagliato, con un testo troppo grande o troppo piccolo, premi Ctrl e `0`. Vedi [Dimensione testo](#text-size). Per riportare tutto l’aspetto allo stato iniziale, usa [Ripristina predefinite](#restore-defaults).

Se la finestra si apre con un messaggio, l’applicazione funziona:

- **Lo snapshot di riferimento manca o è stato modificato, quindi ora non è impostato nessun riferimento. Scegline uno in Snapshot.** Il file è stato spostato, eliminato o modificato. Imposta un altro [riferimento](#baseline).
- **Impossibile leggere preferences.json. Modelshot è partito con le impostazioni predefinite offline.** Vedi [Preferenze danneggiate](#damaged-preferences).
- **Impossibile aprire**, seguito dal nome di un file che hai aperto insieme all’applicazione. Vedi [Un file non si apre](#a-file-does-not-open).

### Un’esecuzione non parte

Che cosa fare se il pulsante per un’esecuzione resta grigio, o se compare un messaggio invece di un’esecuzione. In entrambi i casi non è stata inviata nessuna domanda e non è stato addebitato nulla.

Se il pulsante principale è grigio, la riga sotto dice che cosa manca:

| Riga sotto il pulsante | Che cosa fare |
| --- | --- |
| **Inserisci l’ID del modello per continuare.** | Scrivi il [nome](#model-identifier) esatto che usa il provider, oppure sceglilo con **Carica modelli**. |
| **Inserisci il nome di un modello per importare le risposte.** | Scrivi il nome del modello che ha dato le risposte. |
| **Correggi il problema qui sopra per continuare.** | Il motivo è scritto in rosso nel modulo. |
| **Correggi il problema accanto a questo pannello per continuare.** | Il motivo è scritto in rosso accanto al pannello. |
| **Mancano ancora una chiave API e la tua autorizzazione.** | Inserisci la [chiave API](#api-key) e spunta la casella per [autorizzare l’esecuzione](#authorize-a-run). La riga indica solo ciò che manca. |
| **Correggi l’intervallo per continuare.** | Scrivi l’[intervallo](#interval) come un numero e un’unità, per esempio `30m`. |
| **Il riferimento e il modello devono essere entrambi reali o entrambi simulati.** | Una pianificazione confronta ogni esecuzione con lo snapshot di riferimento. Scegli un modello dello stesso tipo del [riferimento](#baseline), oppure un altro riferimento. |
| **Le importazioni manuali non si possono pianificare. Scegli un altro provider.** | Questo testo prende il posto del pulsante. Una pianificazione richiede un modello che risponda da solo. |

Se un testo in rosso indica un valore, quel valore è fuori dai suoi limiti, come in **La temperatura deve essere compresa tra 0 e 2.** Per i decimali usa un punto, come in `0.7`. I campi facoltativi possono restare vuoti. I valori sono in **Impostazioni avanzate** o nella pagina prima dell’esecuzione. Altri testi in rosso:

- Un testo che comincia con **L’indirizzo del server deve essere http://** significa che l’[indirizzo del server](#server-address) ha un percorso come `/v1`, oppure indica un altro computer. Scrivilo come `http://127.0.0.1:8080`.
- **Il prompt di sistema supera 16 KiB.** Accorcia il [prompt di sistema](#system-prompt). 16 KiB sono circa 16.000 lettere semplici.
- **Il seed deve essere un numero intero da 0 a 18446744073709551615.** Puoi anche lasciare vuoto il [seed](#seed).
- **Non è un ID di modello di Google Gemini. Scrivilo senza "models/" davanti.** Scrivi solo il nome.
- **I dati contengono una credenziale del provider** significa che la tua chiave API si trova in una domanda, in un nome o in un prompt di sistema. Toglila da lì.
- **Impossibile generare una domanda diversa** significa che da questo numero non è stato possibile ricavare un’altra domanda. Usa un altro [seed](#seed).

Se il messaggio riguarda la chiave API:

| Messaggio | Che cosa fare |
| --- | --- |
| **Sembra una chiave di OpenRouter, non di OpenAI.** | Scegli il provider a cui appartiene la chiave. |
| **La chiave non è completa. Copiala di nuovo, senza spazi.** | Manca una parte della chiave, oppure è stato copiato anche qualcos’altro. |
| **OpenAI non ha accettato questa chiave. Copiala di nuovo o creane una nuova.** | Il provider ha rifiutato la chiave. Controlla nel tuo account se esiste ancora. |

Se l’elenco dei modelli non compare, puoi comunque avviare l’esecuzione. **Carica modelli** ti aiuta solo a scegliere un nome, e al suo posto puoi scrivere il nome esatto.

| Messaggio | Che cosa fare |
| --- | --- |
| **All’indirizzo http://127.0.0.1:8080 non risponde nulla. Avvia il server, oppure cambia il suo indirizzo in Impostazioni avanzate.** | Il [server](#server-address) su questo computer non è in funzione, oppure usa un’altra porta. |
| **Impossibile raggiungere OpenAI. Verifica la connessione a Internet e riprova.** | Verifica la tua connessione, e un firewall o un proxy se ne hai uno. |
| **OpenAI sta limitando le richieste. Attendi un momento e riprova.** | Attendi, oppure scrivi il nome. |
| **OpenAI non permette a questa chiave di elencare i modelli. Puoi comunque scrivere l’ID esatto.** | La chiave ha diritti limitati. Può comunque funzionare per un’esecuzione. |
| **Il tuo server locale chiede una chiave, ma Modelshot non invia chiavi ai server locali.** | Disattiva la chiave nelle impostazioni di quel server. |
| **L’elenco di Ollama è vuoto. Puoi comunque scrivere un ID esatto.** | Lì non è installato nessun modello. Installane prima uno. |

Se la chiave non si può ricordare, resta utilizzabile finché non chiudi l’applicazione. Quindi puoi avviare l’esecuzione e occupartene più tardi. L’archivio delle password è il programma del tuo sistema che conserva le password. Vedi [Ricorda una chiave](#remember-a-key).

| Messaggio | Che cosa fare |
| --- | --- |
| **La tua chiave è salvata. L’archivio delle password è bloccato.** | Scegli **Sblocca** e inserisci la password che ti chiede il sistema, oppure scrivi la chiave per questa sessione. |
| **L’archivio delle password è rimasto bloccato, quindi la chiave non è stata salvata.** | Spunta di nuovo la casella e inserisci la password nella finestra del tuo sistema. |
| **Su questo computer non risponde nessun archivio delle password, quindi la chiave non è stata salvata.** | In Linux, Modelshot richiede GNOME Keyring nella tua sessione del desktop. Senza, inserisci la chiave dopo ogni avvio. |
| **Il tuo archivio delle password non ha una password, quindi conserverebbe la chiave come testo leggibile. La chiave non è stata salvata.** | Imposta una password per l’archivio nelle impostazioni del tuo sistema, poi spunta di nuovo la casella. |
| **Impossibile leggere la tua chiave salvata.** | Inserisci di nuovo la chiave. |

Questi messaggi possono comparire dopo che hai scelto il pulsante:

- **Impossibile inizializzare un client HTTPS verificato.** I certificati del tuo sistema non si possono usare, quindi non è possibile una connessione sicura. Aggiorna il sistema.
- **I file su questo disco non possono essere bloccati, quindi due programmi potrebbero modificarne uno nello stesso momento.** Usa una [cartella dei dati](#data-folder) su un disco di questo computer, non su un disco di rete.
- **Un’esecuzione è già in corso.** Attendi che finisca, oppure arrestala.

Questi messaggi compaiono solo in un terminale:

- **remote access requires explicit --allow-remote** ti chiede l’autorizzazione a inviare le domande e a pagare.
- **there is no key for OpenAI** e **OPENAI_API_KEY is set, but its text is too short to be a key** sono accompagnati dai modi per indicarne una. Vedi [Comandi per chiavi e modelli](#key-and-model-commands).
- **the key in OPENAI_API_KEY cannot be used** e il motivo significano che la variabile contiene qualcos’altro. In quel caso non viene usata nessun’altra chiave. Correggi la variabile o rimuovila.
- **select --provider explicitly for this model** significa che il tuo valore predefinito è una simulazione. Indica anche il provider.
- **specify --model when switching providers** indica l’opzione che devi aggiungere. **this snapshot was taken at** e un indirizzo ti chiedono di dire con `--endpoint` se deve rispondere di nuovo lo stesso server.
- **a simulation sends no requests** e un’opzione significano che il tuo modello è una simulazione, che non accetta impostazioni. Scegli un modello reale, oppure ometti quell’opzione. Anche **reasoning-effort is unsupported by this provider** ti chiede di ometterla.
- **is the short name of a model you saved** chiede `--saved-model` al posto di `--model`. Se intendi un altro modello con esattamente questo ID, aggiungi anche `--provider`. Il messaggio indica allora il comando che lo salva.
- **this name is taken by** e un file che finisce in `.pending` significano che un’esecuzione precedente con questo nome è stata interrotta, oppure è ancora in corso. [Recuperala](#export-and-history-commands) ed elimina quel file, oppure scegli un altro nome.
- **cannot save a file in the folder** e il motivo compaiono spesso prima della prima richiesta, e sono seguiti da **Nothing was sent**. Libera spazio, oppure scegli un’altra cartella. Dopo una richiesta, il messaggio dice che cosa è conservato e che cosa è andato perso.
- **The judge answered, but its verdict could not be kept.** Non è stato possibile scriverlo in nessun file, e la richiesta può essere costata denaro. **The last answer is lost** dice lo stesso dell’ultima risposta di un’esecuzione, e il comando che segue salva le risposte precedenti. **no answer of this run is kept** significa che non resta nulla da salvare.
- **the output could not be written** e un motivo, per esempio un disco pieno, significano che il testo per lo schermo o per il tuo file è stato troncato. Se il messaggio indica uno snapshot, quello è salvato. Se non ne indica nessuno, non è stato creato nessuno snapshot.
- **the snapshot could not be saved in the file you named, so it is in your history** significa che nessuna risposta è andata persa. Il messaggio indica il file.
- **the run ended early, because the file for its answers took no more** significa spesso che il disco è pieno. Le risposte già arrivate sono salvate. Libera spazio e crea un nuovo snapshot.
- **the snapshot is saved in** un file, **but the file with the answers of its run could not be moved away** significa che non manca nulla. Elimina il file che finisce in `.pending`.
- **the schedule ended after 1 of 3 runs** e un motivo compaiono quando `watch` finisce prima del previsto. Il messaggio indica allora il comando che continua con le esecuzioni rimaste. Aggiungi le altre opzioni che avevi indicato. Se l’importo di `--stop-at` è esaurito, quel comando non c’è.

### Le richieste non riescono

Che cosa significa se un provider o un server dà un errore invece di una risposta. Una richiesta non riuscita lascia una risposta senza valutazione, e non conta mai come sbagliata.

Se non è arrivata completa nemmeno una risposta, il messaggio comincia con **Non è stato possibile valutare nessuna risposta.** e dà il motivo del primo errore:

| Motivo | Che cosa fare |
| --- | --- |
| **Il provider non ha accettato la chiave API (HTTP 401).** | La chiave è sbagliata o revocata, oppure non può usare questo modello. HTTP 403 e HTTP 400 API_KEY_INVALID significano la stessa cosa. Inserisci un’altra [chiave API](#api-key). |
| **Il server locale chiede una password o una chiave (HTTP 401).** | Disattiva questa protezione nel server. Modelshot non invia nessuna chiave a un server su questo computer. |
| **Il provider ha respinto la richiesta per il suo limite di frequenza.** | È HTTP 429. Hai inviato troppe richieste in poco tempo, oppure la quota o il credito del tuo account è esaurito. Attendi, oppure controlla il tuo account. |
| **Modello o indirizzo non trovato (HTTP 404).** | Verifica l’[ID del modello](#model-identifier) lettera per lettera. |
| **Il provider ha restituito un errore (HTTP 500).** | I numeri da 500 in su indicano un problema del provider. Riprova più tardi. Se è un server su questo computer, guarda che cosa dice il server stesso. 400 significa spesso che il modello non supporta un’opzione, per esempio la [temperatura](#temperature) o lo [sforzo di ragionamento](#reasoning-effort). Lascia vuota l’opzione. |
| **Impossibile raggiungere il provider.** | Verifica la tua connessione a Internet. |
| **Il server locale non ha risposto.** | Avvia il server su questo computer, e confronta la sua porta con l’[indirizzo del server](#server-address). |
| **Il modello non ha risposto in tempo.** | Aumenta [Timeout](#timeout), oppure controlla che il server non sia sovraccarico. |
| **Le risposte sono state troncate al limite di token di output.** | Aumenta [Max token di output](#output-token-cap). Un modello che ragiona prima di rispondere ha bisogno di più spazio. |
| **Il provider ha segnalato un rifiuto invece di una risposta.** | Il modello o un filtro ha rifiutato. Un altro modello può rispondere. |
| **I dati ricevuti non sono leggibili come risposta.** | Controlla di aver scelto il provider giusto per questo server. |
| **Il provider non ha confermato che la sua risposta fosse completa.** | Leggi le risposte in **Risposte**. Il server le conclude in un modo insolito. |
| **La risposta ripeteva una credenziale, quindi è stata scartata.** | La risposta conteneva la tua chiave. Crea una nuova chiave e revoca quella vecchia. |

Se non sono riuscite solo alcune richieste, apri lo snapshot, scegli **Risposte** e poi **Non valutate**. Accanto a ogni risposta c’è uno stato, per esempio **Timeout** o **Limite del provider**. [Stati delle risposte](#response-statuses) li spiega uno per uno. **Non valutate** elenca anche le risposte complete che aspettano una [valutazione](#review-an-answer).

Il numero HTTP è un codice nella risposta del server. Lo trovi in **Metadati della risposta** sotto una risposta, dopo la parola `finish`, come in `HTTP 429`.

Modelshot rinuncia presto, così un problema non costa di più. Le domande rimanenti ricevono allora lo stato **Non inviata**. Un terminale dice anche **Modelshot gave up after earlier failures**, quante richieste non sono state inviate e perché. Con `--stop-at`, un’esecuzione finisce anche quando il costo della sua ultima richiesta non è noto, e la riga comincia con **The last request failed and its cost is not known** o **The provider did not report the whole cost of the last request**. Modelshot rinuncia:

- dopo HTTP 401, 403 o 400 API_KEY_INVALID
- dopo una risposta che ripete la tua chiave
- dopo lo stesso errore per tre volte di seguito, se è **Timeout**, **Limite del provider**, **Errore di rete** o **Errore del provider**
- se il provider chiede un’attesa più lunga di 30 secondi o del tuo timeout

Ciò che è arrivato prima dell’errore resta nello snapshot. Risolvi il problema e crea un nuovo snapshot, oppure [ricontrolla](#recheck) di nuovo lo stesso snapshot di riferimento. [Nuovi tentativi](#retries) ripete da solo una richiesta dopo un errore di breve durata, ma ogni tentativo può essere addebitato.

> Una richiesta andata in timeout o arrestata può comunque essere addebitata. Controlla la pagina dei consumi del tuo provider prima di ripetere un’esecuzione.

Se un’esecuzione è finita senza uno snapshot:

- **L’esecuzione non è stata salvata come snapshot. Risolvi il problema e scegli “Recupera offline” in Snapshot per salvare le risposte conservate.** La prima parte del messaggio indica il problema, per esempio un disco pieno, e dice se l’ultima risposta è andata persa.
- **Un’esecuzione è stata interrotta** nella pagina Snapshot significa che l’applicazione si è chiusa durante un’esecuzione. **Recupera offline** salva le risposte arrivate e non invia nulla. Vedi [File interrotti, danneggiati e duplicati](#interrupted-damaged-and-duplicate-files).

Se una pianificazione finisce prima del previsto, il messaggio comincia con **La pianificazione si è arrestata.** Le esecuzioni precedenti sono salvate.

| Motivo | Che cosa significa |
| --- | --- |
| **Non è stato possibile valutare nessuna risposta.** | Nell’ultima esecuzione nessuna risposta è arrivata completa. Il motivo segue queste parole ed è spiegato nella tabella qui sopra. Risolvi il problema, poi avvia di nuovo la [pianificazione](#schedule). |
| **La creazione dello snapshot non è riuscita o si è fermata prima del previsto.** | Nell’ultima esecuzione sono arrivate alcune risposte, ma Modelshot ha rinunciato prima della fine. Apri il suo snapshot, risolvi il problema, poi avvia di nuovo la pianificazione. |
| **La spesa comunicata dal provider ha raggiunto la soglia di spesa della sessione.** | È stato raggiunto l’importo in [Arresta dopo costo comunicato (USD)](#stop-after-reported-usd). |
| **Il provider non ha comunicato l’intero costo dell’ultima esecuzione, quindi la soglia di spesa non può funzionare.** | Mancava un costo, oppure un altro account ne paga una parte. Controlla il costo nel tuo account prima di ricominciare. |

Se leggi **Il marketplace non è disponibile**, non è stato possibile leggere l’elenco dei benchmark. Proviene da `api.modelshot.dev` e richiede una connessione a Internet. La pagina dà il motivo, per esempio **Verifica la connessione a Internet e riprova.** o **Ha ricevuto troppe richieste. Riprova tra qualche minuto.** Scegli **Riprova** quando la causa non c’è più. I benchmark che hai scaricato in precedenza funzionano senza connessione. Vedi [Pagina Marketplace](#marketplace-page).

### Un file non si apre

Che cosa significa il messaggio se Modelshot rifiuta un file. Controlla ogni file prima di mostrarlo, e il file stesso resta com’è.

Nessuno strumento ripara uno snapshot danneggiato, quindi tieni una [copia di sicurezza](#back-up-or-move-your-data).

Il messaggio comincia con **Impossibile aprire** e il nome del file. In un terminale comincia con **cannot read** e dà il motivo in parole più brevi, per esempio **The file was changed or damaged after it was saved.** Per uno snapshot, l’applicazione aggiunge uno di questi:

| Messaggio | Che cosa significa e che cosa fare |
| --- | --- |
| **Questo file non esiste.** | È stato spostato, rinominato o eliminato. Se l’elenco lo mostra ancora, scegli **Ricostruisci indice** in **Strumenti**. |
| **Lo SHA-256 dello snapshot non corrisponde.** | Il contenuto è cambiato dopo il salvataggio, per una modifica o per una copia danneggiata. Copia di nuovo il file dalla sua origine. |
| **Documento JSON non valido.** | Il file è troncato, oppure non è uno snapshot. |
| **JSON dello snapshot non valido** | Alcune parti del file mancano o sono sconosciute. Può provenire da una versione più recente di Modelshot. |
| **Schema o versione della valutazione non supportati.** o **Versione del benchmark non supportata.** | Lo ha scritto una versione più recente. Aggiorna Modelshot. |
| **Dati raccolti, casi di esecuzione, configurazione o punteggi incoerenti.** | Le parti del file non sono coerenti tra loro. Non fidarti dei suoi punteggi. |
| **Le domande salvate sono diverse da quelle prodotte dal generatore.** | Le domande non sono quelle che dà questo seed. Non fidarti dei suoi punteggi. |
| **Lo snapshot supera il limite di 64 MiB.** | Il file è troppo grande per essere aperto. |
| **Errore di lettura o scrittura dello snapshot** | Il disco o il sistema ha rifiutato di leggerlo. Il resto della riga dà il motivo, per esempio un permesso che manca. |
| **I dati contengono una credenziale del provider** | Il file contiene una chiave API che usi su questo computer. Altri possono averla vista, quindi revoca quella chiave presso il suo provider. |

Un file della tua cartella `snapshots` che non supera il controllo è indicato come **Snapshot non valido** nella pagina Snapshot. Vedi [File interrotti, danneggiati e duplicati](#interrupted-damaged-and-duplicate-files).

Se trascini un file sulla finestra, può comparire uno di questi messaggi:

- **Attendi la fine di questa esecuzione, poi trascina di nuovo il file.** C’è un’esecuzione in corso.
- **Salva o annulla questa valutazione, poi trascina di nuovo il file.** Il modulo **Valuta la risposta** è aperto.

Per il file di un’esecuzione interrotta:

- **Questa esecuzione è ancora in corso. Attendi che finisca oppure arrestala.** È in corso in un’altra finestra o in un terminale.
- **Impossibile leggere le risposte in questo file.** È danneggiato, oppure lo ha creato una versione più recente di Modelshot. Aggiorna Modelshot, oppure sposta il file altrove.
- **Questo è uno snapshot completato, quindi non c’è nulla da recuperare.** Aprilo come qualsiasi altro. In un terminale lo legge `modelshot inspect` con il suo nome.
- **Questa esecuzione non è più in attesa.** È terminata, oppure un’altra finestra l’ha già recuperata.

Un altro tipo di file è il foglio risposte. È il file che compili per un’[importazione manuale](#manual-import). Accanto c’è un secondo file con lo stesso nome e la fine `.private.json`, chiamato file abbinato.

| Messaggio | Che cosa fare |
| --- | --- |
| **Serve il file**, poi un nome che finisce in `.private.json` | Manca il file abbinato. Mettilo nella stessa cartella del foglio, con davanti il nome completo del foglio, per esempio `sheet.json.private.json`. |
| **il file privato nella stessa cartella non sono abbinati** | I due file provengono da fogli diversi. Usa la coppia che è stata salvata insieme. |
| **il numero di voci è 11 invece di 12** | Una voce è stata rimossa o aggiunta. Rimetti le voci originali. |
| **la voce 2 (replay-002) del foglio risposte ha una domanda, un prompt o una prova che non corrispondono, oppure una risposta di oltre 32 KiB** | Rimetti la domanda di questa voce e il suo posto, oppure accorcia la risposta. |
| **campo sconosciuto** o un altro testo con una riga e una colonna | In quel punto c’è un errore di battitura, spesso una virgoletta o una virgola mancante. |

Se non riesci a riparare il foglio, preparane un altro. Lo stesso [seed](#seed) e le stesse impostazioni danno le stesse domande, quindi puoi copiarci le tue risposte.

Quando salvi un file, **esiste già. Scegli un nuovo nome per conservare l’originale** o **Il report esiste già. Scegli un altro nome per il file.** significa che il nome è già usato. Modelshot non sostituisce mai un file esistente con un risultato. **Impossibile salvare il report** è seguito dal motivo.

### Due snapshot non si possono confrontare

Un confronto è corretto solo se entrambi gli snapshot hanno posto le stesse domande allo stesso modo. Altrimenti Modelshot lo rifiuta e mostra che cosa è diverso.

La pagina dice allora **Questi snapshot non si possono abbinare, perché non hanno posto le stesse domande allo stesso modo.** La tabella sotto segna ogni riga con **Stesso valore** o **Valore diverso**:

| Riga | Che cosa deve coincidere |
| --- | --- |
| **Risposte** | Entrambe **Simulate** o entrambe **Reali** |
| **Benchmark** | Lo stesso benchmark con la stessa versione, dimensione, livello e domande aggiuntive |
| **Seed domande ripetute** | Lo stesso numero. Decide quali domande vengono poste. |
| **Numero di prove** | Lo stesso numero di prove per ogni domanda |
| **Regole di valutazione** | La stessa versione delle regole che assegnano i punti |

Che cosa fare:

- Se il valore di **Risposte** è diverso, scegli due snapshot dello stesso tipo. Una simulazione non dice nulla su un modello reale.
- Se è diversa un’altra riga, apri lo snapshot più vecchio e scegli [Ricontrolla](#recheck). Pone di nuovo le stesse domande, e lo snapshot che ottieni si può confrontare.

Il modello e le sue impostazioni possono essere diversi. Un confronto elenca quelle differenze nella scheda **Analisi**, in **Impostazioni diverse**. Vedi [Limiti di un confronto](#limits-of-a-comparison).

Se non c’è nessuna tabella, uno dei file proviene dalla prima versione di Modelshot. Un file di questo tipo non ha **Ricontrolla**. Crea un nuovo snapshot e usalo come riferimento. Se entrambi i file provengono dalla prima versione, la pagina dice **Apri “Esporta report” per confrontare offline i due esempi in formato precedente.** Il report confronta i due file. Vedi [Esporta un report](#export-a-report). In un terminale li confronta anche `modelshot compare`.

In un modulo, prima di un’esecuzione, puoi leggere:

- **Una simulazione non può essere confrontata con un’esecuzione reale.** Puoi comunque creare questo snapshot e leggerlo, ma non confrontarlo con il [riferimento](#baseline) impostato.
- **Lo snapshot di riferimento ha risposte reali. Una simulazione non può ripeterlo.** Scegli un modello reale per questa pianificazione.
- **Lo snapshot di riferimento è una simulazione. Crea prima uno snapshot con il provider OpenAI, poi pianificalo.** Il messaggio indica il provider che hai scelto. **Crea quello snapshot** apre il modulo con il tuo modello.

Questi messaggi compaiono solo in un terminale:

- **incompatible runs: simulation and real results cannot be combined** significa che uno dei due è una simulazione.
- **incompatible runs: use recheck to preserve replay seed, suite, repetitions and grader** ha la stessa causa e lo stesso rimedio della tabella qui sopra.
- **cannot compare different snapshot schemas** significa che uno dei due proviene dalla prima versione.
- **no comparable replay answers. Regression check is inconclusive.** Le domande coincidono, ma nessuna coppia ha due valutazioni.
- **observed a lower replay task score.** È il risultato che hai chiesto con `--fail-on-regression`, non un difetto.

### Un benchmark non viene accettato

Che cosa correggere se Modelshot rifiuta un benchmark che scrivi, importi o scarichi. Un benchmark è un insieme di domande con le loro risposte attese.

Mentre scrivi un benchmark, l’[editor di benchmark](#benchmark-editor) indica il problema accanto al campo o alla domanda:

| Messaggio | Che cosa fare |
| --- | --- |
| **Dai un nome al benchmark.** | Compila il nome. Richiede almeno una lettera dalla A alla Z o una cifra. |
| **Seleziona almeno una domanda.** | Spunta una domanda nell’elenco, oppure scrivine una. |
| **Un benchmark contiene al massimo 50 domande. Rimuovine alcune.** | Dividi le domande tra due benchmark. |
| **Chiede la stessa cosa della domanda 3.** | Cambia o rimuovi una delle due. |
| **Aggiungi la risposta corretta.** | Il [controllo della risposta](#how-to-check-the-reply) ha bisogno di qualcosa con cui confrontarla. |
| **Non è possibile controllarla come risposta breve. Scrivila su una sola riga.** | Il controllo scelto legge una sola riga, e una risposta fatta solo di segni può corrispondere a una risposta vuota. Accorcia la risposta, oppure scegli un altro controllo. |
| **Accorcia la domanda a 96 KiB.** | Il testo è troppo lungo. I limiti sono 8 KiB per la risposta, 4 KiB per la spiegazione e 1 KiB per ogni criterio. |
| **Scrivi da 3 a 128 varianti di questa domanda.** | Vedi [Più varianti di una domanda](#several-versions-of-a-question). |
| **Indica che cosa deve fare una buona risposta.** | Una domanda giudicata da una persona o da un’AI richiede da 1 a 12 criteri. |
| **Scrivi la risposta in JSON, per esempio {"city": "Paris"}.** | Usa da 1 a 12 campi con un nome tra parentesi graffe. |
| **La tua libreria contiene già questa versione. Scrivine un’altra.** | Aumenta il numero. Vedi [Versione e riconoscimenti](#version-and-credits). |
| **Compila i quattro campi dei riconoscimenti, ciascuno su una sola riga.** | L’autore, la licenza, la fonte e come hai scelto le domande. |

Un KiB corrisponde a 1.024 lettere semplici. Le lettere accentate e altri alfabeti occupano più spazio.

Per le domande da un foglio di calcolo:

- **Salva il foglio di calcolo come CSV e scegli quel file, oppure copia le sue due colonne e incollale in un nuovo benchmark.** Modelshot non legge direttamente il file di un programma per fogli di calcolo. CSV è un formato di testo semplice che i programmi per fogli di calcolo possono salvare.
- **Ogni riga deve avere una domanda e la sua risposta. Copia le due colonne insieme.** Nessuna riga che hai incollato le ha entrambe.
- **Questo file è più grande di 1 MiB. Un benchmark contiene al massimo 50 domande, quindi lascia solo le loro righe.**

Vedi [Domande da un foglio di calcolo](#questions-from-a-spreadsheet).

Per il file di un benchmark, il messaggio indica il file, poi **benchmark non valido:** e il motivo. Queste parole significano solo che il benchmark non rispetta una regola. Chiedi al suo autore un file corretto, oppure correggilo tu:

| Messaggio | Che cosa significa |
| --- | --- |
| **indica un nome, una versione e da 1 a 50 domande (families)** | Il nome o la versione manca, supera i 64 segni o ha segni diversi da lettere, cifre, `-`, `_` e `.`, oppure il numero di domande è sbagliato. Una “family” è una domanda con le sue varianti. |
| **servono lo schema 1 e un ID univoco per ogni domanda** | Due domande hanno lo stesso ID, oppure ha scritto il file una versione più recente di Modelshot. |
| **indica autore, licenza, fonte e selezione, ciascuno su una sola riga** | Un riconoscimento è vuoto o contiene un a capo. |
| **prompt duplicato, oppure campo vuoto o troppo grande** | Due domande sono uguali, un campo è vuoto, oppure un testo è troppo lungo. |
| **la difficoltà deve essere 1, 2 o 3** e altro | L’argomento, l’abilità o il livello di una domanda manca o non è ammesso, oppure non lo è il numero delle sue varianti. Un livello è 1, 2 o 3. O tutte le domande hanno una sola variante, o tutte ne hanno da 3 a 128. |
| **BBEH richiede un manifesto con versione** | Il file ha una domanda che viene controllata come [risposta breve](#how-to-check-the-reply), ma nessun riconoscimento. |
| **le domande a testo libero richiedono da 1 a 12 criteri espliciti** | Una domanda per un giudice non ha criteri o ne ha troppi. |
| **json_fields richiede un oggetto che contenga da 1 a 12 campi, ciascuno con un nome** | La risposta attesa non è un elenco di valori con un nome. |
| **le varianti json_fields di una stessa domanda (family) devono usare gli stessi nomi di campo** | Le varianti di una domanda hanno nomi di campo diversi nelle loro risposte attese. |
| **i contenuti eseguibili nei file di benchmark non sono supportati** | Un benchmark può contenere solo testo, mai un programma. |
| **lo SHA-256 del file di benchmark della community non corrisponde** | Il file è stato modificato dopo il salvataggio. Procurati di nuovo l’originale. |
| **Supera il limite di 4 MiB** | Il file è troppo grande. Dividilo in due benchmark. |

Un testo come **campo sconosciuto**, **campo mancante** o **JSON non valido o tipo di campo imprevisto** è accompagnato da una riga e una colonna. Indica un errore di battitura nel file. Viene rifiutato anche un file che contiene la tua chiave API.

Nella tua libreria e nel marketplace:

- **Questo file non è leggibile** indica un benchmark della [tua libreria](#your-library) che è stato danneggiato o modificato. Importalo o scaricalo di nuovo.
- **Questo benchmark non si può usare: è diverso da quello dell’elenco. Aggiorna l’elenco e riprova.** Il file è stato cambiato dopo la lettura dell’elenco. Scegli **Aggiorna** nella [pagina Marketplace](#marketplace-page).
- **3 benchmark richiedono una versione più recente di Modelshot.** Sono esclusi dall’elenco. Gli altri funzionano come al solito.

Un benchmark accettato ha la forma giusta. Questo non significa che le sue risposte attese siano giuste, quindi [prova una risposta](#try-an-answer) e guarda un’[anteprima](#preview-a-benchmark) prima di usarlo.
