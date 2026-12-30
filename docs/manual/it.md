# Guida di Modelshot

Premi F1 o fai clic su un punto interrogativo dell’app per consultare la guida del controllo corrispondente. Le scorciatoie sono indicate con Ctrl. Su macOS usa Command.

## Per iniziare

### Panoramica

Modelshot pone le tue domande a un modello linguistico, valuta le risposte e le salva come test. Ripetere il test un altro giorno mostra se il modello risponde peggio e a quali domande.

Le tue domande sono le stesse in ogni test. Nel terminale e nei file un test si chiama snapshot e un set di domande, benchmark.

Un punteggio più basso non prova che il modello sia cambiato. Contano anche il campionamento, le impostazioni e le risposte mancanti. Vedi [Come interpretare le differenze di punteggio](#interpreting-score-changes).

Modelshot misura il modello tramite l’API di un provider o un server locale. Non vede un cambiamento che riguarda solo un’app, come Claude Code, Codex o Antigravity, o solo il suo abbonamento.

I test restano su questo computer. Le domande vengono inviate all’esterno solo se testi un modello nel cloud o usi un server locale che le inoltra. Vedi [Dati inviati ai provider](#data-sent-to-providers).

### Guida rapida

Confronta due test simulati. L’esempio funziona offline, senza account e senza chiave API.

1. Seleziona **Vedi un esempio** nella pagina iniziale o in **Menu**.
2. Leggi la prima riga: **È peggiorato**. Prima erano giuste 22 risposte su 25, adesso 15.
3. Seleziona una domanda per confrontare le due risposte con quella giusta.

Le 25 domande riguardano i messaggi di un negozio online. **Statistiche** mostra lo stesso risultato nel dettaglio: il punteggio scende dal 91,7% al 73,4%, otto risposte giuste sono diventate sbagliate e una sbagliata è diventata giusta, e il test esatto indica **Cambiamento rilevato** (p = 0,039).

Per testare un modello reale, seleziona **Aggiungi un modello** e segui i [tre passi](#new-check). I provider nel cloud possono addebitare il test.

Nel terminale: `modelshot demo`.

### Tour guidato

Il tour illustra un confronto simulato in otto passaggi, senza inviare richieste.

Avvialo dalla pagina iniziale, da **Menu** o dalla [pagina Impostazioni](#settings-page). Avanza con i tasti freccia ed esci con Esc. Alla fine vengono ripristinati il test aperto, il modulo e il [test precedente](#earlier-check).

I due file di esempio vengono salvati in `examples`, nella [cartella dei dati](#data-folder), e non compaiono nell’elenco dei test.

Nel terminale: `modelshot demo` crea lo stesso esempio.

### Primi passi

Un elenco nella pagina con tutti i test: tour, primo test, prima ripetizione e primo set di domande tuo.

L’elenco scompare quando completi le quattro attività o quando salvi il sesto test. Per nasconderlo prima, seleziona **Nascondi**. Per mostrarlo di nuovo, attiva **Primi passi** nella [pagina Impostazioni](#settings-page).

Nel terminale: `modelshot snapshot`, `modelshot recheck latest` e `modelshot benchmark new --out quiz.json`.

### I tuoi modelli

La pagina iniziale mostra ogni modello che hai testato, con il suo ultimo risultato.

Una scheda confronta il primo test del modello con l’ultimo: quante risposte erano giuste **Prima** e quante lo sono **Adesso**, e se il [test esatto](#interpreting-score-changes) trova un cambiamento. Seleziona la scheda per aprire il [risultato](#result), o il suo cestino per [eliminare il modello](#delete-a-model).

**Aggiungi un modello** inizia un [nuovo test](#new-check). Il pulsante sotto le schede porta a [Tutti i test](#all-checks). I test dello stesso modello con altre domande hanno una scheda propria.

Nel terminale: `modelshot history`.

### Menu

Porta a tutto ciò che non è nella pagina attuale: ricerca, tutti i test, set di domande, marketplace, pianificazione, tour, guida e impostazioni.

Durante un test avviato da te è disponibile solo la guida. I test pianificati non bloccano l’app e la barra accanto al menu ne mostra l’avanzamento.

Se preferisci una barra laterale sempre visibile, cambia la [navigazione](#navigation).

Nel terminale: `modelshot --help` elenca i comandi. L’app e il terminale usano gli stessi file.

### Panoramica dell’interfaccia

La barra in alto contiene il nome dell’app, che porta ai tuoi modelli, le frecce per andare indietro e avanti e il menu.

Ciò che serve meno spesso resta chiuso finché non lo apri:

- **Altre opzioni**, in un [nuovo test](#new-check), contiene i limiti, le impostazioni delle richieste e altre domande.
- **Altro**, in un [risultato](#result), contiene la pianificazione, le statistiche, le immagini e i report.
- Dopo il salvataggio di un file, **Mostra nella cartella** ne apre la posizione.

Con la [barra laterale](#navigation) attiva, un segnalibro indica il [test precedente](#earlier-check) e **Pianificazione** mostra **Attiva** finché una pianificazione è in corso.

Nel terminale: `modelshot --help` elenca i comandi. L’app e il terminale usano gli stessi file.

### Indietro e avanti

La cronologia conserva le ultime 50 voci della sessione tra pagine, test, schede e sezioni della guida. Moduli e filtri vengono ripristinati.

Usa le frecce accanto a Modelshot, Alt+Sinistra e Alt+Destra o i pulsanti laterali del mouse. Su macOS i tasti sono Command+Sinistra e Command+Destra. In un campo di testo questi tasti spostano il cursore.

Tornare indietro non avvia mai un test né ripristina un’autorizzazione. La navigazione è disattivata durante un test avviato da te e finché è aperta una finestra di dialogo.

### Ricerca

Trova pagine, impostazioni, test, modelli, set di domande, sezioni della guida e le risposte del test aperto. Funziona offline.

Premi Ctrl+K o Ctrl+F, scrivi parte del nome e premi Invio. Se scegli un’impostazione, la apri senza modificarla. Se scegli un’azione, la esegui. La ricerca non invia mai domande e non autorizza test.

Le risposte vengono cercate solo nel test aperto, da due lettere in su e con un massimo di 50 risultati.

Nel terminale: `modelshot find SNAPSHOT WORDS` per le risposte, `modelshot history --search WORDS` per i test, `modelshot manual WORDS` per la guida.

### Aiuto contestuale

Apre la guida alla sezione del controllo selezionato, senza attivarlo.

- Passa il mouse su un punto interrogativo per un riepilogo o fai clic per aprire la sezione.
- Tieni premuto Ctrl per evidenziare i controlli che hanno una spiegazione, poi fai clic su uno di essi.
- Premi F1 per il controllo attivo o per la pagina corrente.

La guida si apre accanto alla pagina, o sopra di essa nelle finestre larghe meno di circa 1.160 punti. Seleziona **Leggi tutta la guida** per aprirla in una pagina dedicata o **Salva come PDF…** per esportarla.

Nel terminale: `modelshot manual WORDS`, oppure `--help` dopo qualsiasi comando.

### Chiusura di Modelshot

Modelshot chiede conferma prima di chiudersi se rischi di interrompere un test o una pianificazione o di perdere testo non salvato.

Durante un test attende la richiesta in corso e ne salva la risposta. **Chiudi ora** chiude subito l’app. Le risposte già ricevute si possono [recuperare](#interrupted-damaged-and-duplicate-files) all’avvio successivo.

> Una richiesta già inviata a un provider nel cloud può comunque essere completata e addebitata.

La chiusura termina la [pianificazione](#schedule) ed elimina dalla memoria le [chiavi API](#api-key) non salvate. Il modulo di un test viene conservato solo con [Ricorda scelte](#save-defaults).

Su macOS, Command+Q e la chiusura della sessione terminano l’app senza chiedere conferma. Un set di domande non salvato viene ripristinato all’avvio successivo, mentre le valutazioni delle risposte e i moduli di valutazione e segnalazione del marketplace non lo sono.

Nel terminale: premi Ctrl+C una volta per completare la richiesta in corso e salvare le risposte. Premilo due volte per uscire subito.

### Glossario

Termini che in Modelshot hanno un significato specifico.

| Termine | Significato |
| --- | --- |
| Test | Le domande, le risposte, le impostazioni e le valutazioni di un giorno. Nel terminale, snapshot. |
| Set di domande | Un elenco di domande con le loro risposte. Nel terminale, benchmark. |
| [Prima](#earlier-check) | Il test con cui si confronta un risultato. Nel terminale, baseline. |
| Giusta | La risposta ha ottenuto tutti i punti della domanda, ciò che il terminale chiama full credit |
| Sbagliata | La risposta ha ottenuto meno punti, anche se una parte è giusta |
| [Ripetute](#replay-score) | Domande ripetute parola per parola in ogni test |
| [Nuove](#fresh-score) | Domande diverse in ogni test |
| [Copertura](#graded-coverage) | Quota delle risposte previste che hanno una valutazione |
| [Solo di formato](#format-only-answers) | Contenuto giusto nel formato sbagliato, conteggiato come sbagliato |
| [Test esatto, p](#interpreting-score-changes) | Probabilità di una ripartizione almeno altrettanto sbilanciata se guadagni e perdite fossero equiprobabili |
| [Prova](#attempts-per-task) | Una risposta a una domanda |
| [Giudice](#ai-judge) | Un modello che valuta le risposte a testo libero |
| [Rivalutare](#regrade-offline) | Applicare di nuovo le regole automatiche alle risposte salvate |
| [Seed](#seed) | Numero che determina le domande generate |
| [Variante di una domanda](#question-versions) | Una delle forme dello stesso problema |

## Test salvati

### Tutti i test

Elenca i test salvati con i punteggi delle domande ripetute e nuove, dal più recente al più vecchio.

- Un punteggio come **4/6 valutate** è incompleto e riguarda solo le risposte valutate. Un trattino indica che non ci sono domande di quel gruppo.
- Il segnalibro sceglie il test con cui [si confrontano i prossimi](#earlier-check). Passa in cima all’elenco e le altre righe offrono **Confronta con il test precedente**.
- L’icona della cartella [apre un file](#open-a-check-file) da un’altra cartella.

Per eliminare un solo test, eliminane il file. **Dettagli** mostra il percorso alla voce **File**. Per eliminare tutti i test di un modello, vedi [Elimina un modello](#delete-a-model). Modelshot non può ripristinare i file eliminati.

Nel terminale: `modelshot history` elenca i test e `modelshot inspect SNAPSHOT` ne mostra uno.

### Elimina un modello

Rimuove un modello dalla pagina iniziale ed elimina i file di tutti i test della sua scheda.

Seleziona il cestino della scheda, oppure apri il risultato e scegli **Altro** › **Elimina modello…**. Una finestra di dialogo indica quanti test verranno eliminati. L’operazione non può essere annullata e i file non passano dal cestino del sistema.

- I test dello stesso modello con altre domande sono su un’altra scheda e restano.
- Restano anche i [modelli salvati](#saved-models), i set di domande, le chiavi API e i report esportati.
- Un modello con una [pianificazione attiva](#active-schedule) non può essere eliminato. Prima arresta la pianificazione.

Nel terminale: `modelshot delete MODEL` elenca i test del modello con tutti i set di domande. Aggiungi `--yes` per eliminarli, o `--benchmark NAME` per scegliere un set.

### Apri un file di test

Apre un test da qualsiasi cartella. Il file viene prima verificato e non viene mai modificato.

Premi Ctrl+O, trascina il file nella finestra o passane il percorso a `modelshot-desktop`. Su Linux con Wayland il trascinamento non funziona. Il limite è di 64 MiB.

I file aperti non vengono aggiunti all’elenco. Per aggiungerne uno, copialo in `snapshots`, nella [cartella dei dati](#data-folder).

La verifica rileva le modifiche al contenuto e ricalcola le valutazioni automatiche. Non prova chi ha creato il file né che le risposte vengano da un modello. Vedi [Il file non si apre](#a-file-does-not-open).

Nel terminale: `modelshot inspect FILE`.

### Cronologia dei punteggi

Mostra in un grafico l’andamento dei punteggi delle domande ripetute e nuove. Servono almeno due test completi e confrontabili.

In una stessa serie devono coincidere provider, modello, impostazioni, set di domande, numero di prove e regole di valutazione. Cambiare il timeout o il limite di richieste ne avvia un’altra. I test incompleti, recuperati, rivalutati o con valutazioni umane sono esclusi.

I punti hanno distanza uguale, nell’ordine dei test, senza tenere conto del tempo trascorso. Seleziona un punto per aprirne il test.

Nel terminale: `modelshot trend`, oppure `modelshot trend SNAPSHOT` per un’altra serie.

### Test precedente

Il test con cui si confrontano quelli nuovi. È anche quello che una nuova pianificazione ripete.

In un risultato si chiama **Prima**. Modelshot lo sceglie da solo: [Ripeti il test](#check-again) confronta con il test che ripete. Per sceglierne un altro, seleziona il segnalibro in **Tutti i test** o sopra un test aperto. La scelta non modifica il file e una pianificazione attiva mantiene il test con cui è iniziata.

- Un test incompleto può falsare ogni confronto. È preferibile uno completo.
- Un file fuori dalla cartella dei dati resta scelto solo finché non chiudi Modelshot.
- Se il file viene spostato, modificato o eliminato, nessun test resta scelto.

Nel terminale: `modelshot baseline SNAPSHOT` lo sceglie, `modelshot baseline` lo mostra e `modelshot baseline --clear` non ne lascia nessuno.

### Etichette Simulato e Incompleto

Scrivi le tue domande e la risposta che conta come giusta per ciascuna. Ogni test fa le stesse.

| Etichetta | Significato |
| --- | --- |
| **Simulato** | Risposte preparate, non di un modello reale. Non è confrontabile con test reali. |
| **Incompleto** | Almeno una risposta prevista non è valutata. Il punteggio tiene conto solo delle risposte valutate e può risultare troppo alto o troppo basso. |
| **Recuperato** | Salvato da un test interrotto, con tutte le risposte valutate. |

Per trovare ciò che manca, apri **Risposte** e seleziona **Non valutate**. Modelshot non può ripetere solo quelle domande. Risolvi la causa e ripeti il test.

Nel terminale: le etichette sono `SIMULATED` e `PARTIAL`.

### Test interrotti e file danneggiati o duplicati

La pagina con tutti i test segnala quelli non conclusi, i file che non superano la verifica e le copie dello stesso test.

- **Un test è stato interrotto**: le risposte ricevute sono in un file `.pending`. **Recupera offline** le salva in un test senza inviare nulla. La prima richiesta senza risposta può essere stata addebitata.
- **File danneggiato**: il file è danneggiato, è stato modificato, supera 64 MiB o viene da una versione più recente. Resta sul disco ma non nell’elenco. [Apri il file](#a-file-does-not-open) per vedere l’errore esatto.
- **File duplicati contati una sola volta**: apri la riga per vedere i percorsi.

Se il test è ancora attivo in un’altra finestra o in un terminale, attendi o arrestalo lì prima di recuperarlo.

Nel terminale: `modelshot history` elenca questi file e `modelshot recover FILE` recupera un test.

## Testa un modello

### Nuovo test

Pone le tue domande a un modello e salva le risposte. Ha tre passi.

1. **Modello**: scegli il [provider](#provider) e il [modello](#model-identifier) e incolla la [chiave API](#api-key), se serve.
2. **Domande**: scrivi [le tue domande](#your-questions) con le risposte giuste, o scegline altre in **Altre opzioni**.
3. **Test**: accetta ciò che viene inviato e quanto può costare, poi seleziona **Avvia il test**.

Nulla viene inviato prima dell’ultimo passo. **Altre opzioni** contiene i [limiti](#review-requests), le [impostazioni delle richieste](#advanced-settings) e [Ricorda scelte](#save-defaults). I numeri in alto riportano a un passo.

Per la prima prova di un modello nel cloud, imposta [Max richieste](#max-requests) su 2. Modelshot invia al massimo due richieste, che possono essere addebitate, e il test risulta **Incompleto**.

Per ripetere un test precedente, usa invece [Ripeti il test](#check-again).

Nel terminale: `modelshot snapshot`.

### Le tue domande

Le domande che Modelshot pone e la risposta che conta come giusta per ciascuna. Ogni test pone le stesse.

Scrivi una domanda e la risposta in ogni riga, oppure copia due colonne da un foglio di calcolo e incollale nel primo campo. **Usa 25 domande di esempio** riempie l’elenco con domande per provare. Un set di domande ne contiene al massimo 50.

- Chiedi una sola risposta breve: un numero, una parola o un’opzione. La confronta la regola [Risposta breve](#grading-method).
- Includi tutte le informazioni che servono al modello. Vede solo la domanda.
- Con meno di 6 domande, qualsiasi cambiamento può essere un caso. Con 25 si notano solo i cali grandi.

Le domande vengono salvate nella [tua libreria](#your-library) quando il test inizia. Per cambiarle dopo, apri il risultato e seleziona **Altro** › **Cambia le domande**. Domande modificate iniziano una nuova serie, perché si possono confrontare solo test con le stesse domande.

Per domande con più valori, risposte a testo libero o più varianti, usa l’[editor dei set di domande](#question-set-editor).

Nel terminale: `modelshot benchmark new --out quiz.json`, poi `modelshot benchmark save quiz.json`.

### Provider

Il servizio o il programma che esegue il modello. Determina dove vengono inviate le domande e chi può addebitarle.

| Provider | Dove viene eseguito | Requisiti |
| --- | --- | --- |
| **Anthropic** (Claude), **OpenAI**, **Google Gemini** | Cloud | [Chiave API](#api-key) |
| **OpenRouter** | Cloud, su server di altri provider | [Chiave API](#api-key) |
| **Ollama** | Questo computer | Server avviato e un modello installato |
| **Server locale** | Questo computer | Server con API compatibile con OpenAI che accetti richieste senza chiave |
| **Simulazione** | Questo computer | Nessuno. Le risposte sono [preparate](#simulated-responses). |
| **Importazione manuale** | Ovunque | [Risposte raccolte da te](#manual-import) |

Se cambi provider, Modelshot revoca l’autorizzazione ma mantiene il set di domande e le impostazioni delle richieste. Solo OpenRouter comunica il costo di ogni richiesta.

OpenRouter è stato provato con modelli reali. Le connessioni dirette ad Anthropic, OpenAI e Google Gemini sono state provate solo con risposte preparate.

Nel terminale: `modelshot snapshot --provider NAME`, con `ollama`, `compatible`, `openai`, `openrouter`, `anthropic`, `gemini` o `mock`.

### Chiave API

Autentica le richieste a un provider nel cloud. Modelshot invia la chiave solo a quel provider e non la scrive mai nei propri file.

Per impostare una chiave, seleziona **Ottieni una chiave**, creane una sul sito del provider e incollala nel campo. L’abbonamento a una chat può non includere l’accesso all’API. La chiave resta in memoria finché non selezioni **Rimuovi chiave** o chiudi Modelshot, a meno che tu non la [salvi](#remember-a-key).

La chiave può venire anche da una variabile d’ambiente: `ANTHROPIC_API_KEY`, `OPENAI_API_KEY`, `GEMINI_API_KEY` o `OPENROUTER_API_KEY`. La chiave inserita nel campo ha la precedenza. I file `.env` non vengono letti.

**Chiave pronta** significa che è presente una chiave. **Chiave accettata** significa che il provider ha restituito l’elenco dei modelli con quella chiave.

> Non inserire chiavi in nessun altro campo. I nomi dei modelli e i prompt di sistema vengono salvati nel test e Modelshot non riconosce tutte le chiavi.

Nel terminale: `modelshot snapshot --key-from ask` chiede la chiave. Senza questa opzione viene usata prima la variabile d’ambiente, poi la chiave salvata.

### Salvataggio della chiave API

Conserva la chiave nell’archivio delle password del sistema operativo. Altrimenti viene eliminata alla chiusura di Modelshot.

| Sistema | Archivio |
| --- | --- |
| Windows | Gestione credenziali di Windows |
| Linux | GNOME Keyring, protetto da password |
| macOS | Non supportato. Usa una variabile d’ambiente. |

Seleziona **Salva questa chiave in modo sicuro in …** sotto la chiave. Nell’app una chiave salvata ha la precedenza su una variabile d’ambiente. Deseleziona la casella per eliminare la copia salvata.

> I programmi eseguiti con il tuo account potrebbero leggere l’archivio. Non salvare chiavi in un account condiviso.

Su Linux, Modelshot verifica che il file dell’archivio sia cifrato prima di salvare. Se l’archivio è bloccato, seleziona **Sblocca**. Se non ha una password o non è disponibile, la chiave vale solo per questa sessione.

Nel terminale: `modelshot key save PROVIDER`, `modelshot key list` e `modelshot key forget PROVIDER`.

### ID modello

Il nome esatto del modello nell’API del provider. Può essere diverso da quello mostrato in un’app di chat.

- **OpenRouter** usa `VENDOR/MODEL`.
- **Google Gemini** usa il nome senza `models/`.
- **Ollama** e **Server locale** usano il nome del modello installato.

Seleziona **Carica modelli** per scegliere da un [elenco](#model-list). Un nome che non è nell’elenco viene inviato così com’è e, se è sbagliato, produce un **Errore del provider**.

Un alias può puntare in seguito a un modello più recente. Il test registra anche il modello e la versione comunicati dal provider.

Lunghezza: da 1 a 256 byte.

Nel terminale: `modelshot snapshot --provider ollama --model llama3.2`.

### Elenco dei modelli

Richiede al provider l’elenco dei modelli. Per i provider nel cloud invia la chiave API. Non invia nessuna domanda del set.

Seleziona **Carica modelli**, scrivi per filtrare e premi Invio. L’elenco resta in memoria finché la chiave o l’indirizzo non cambiano.

- **In dismissione** e **Ritiro previsto** indicano modelli che potrebbero smettere di rispondere. Passa il mouse per vedere la data.
- **Altri usi (immagini, audio, batch)** raccoglie i modelli che probabilmente non sono adatti.
- Una chiave può avere accesso a un modello ma non all’elenco. In questo caso scrivi l’ID.

Questa richiesta non rientra in [Max richieste](#max-requests). I provider non dichiarano se sia gratuita.

Nel terminale: `modelshot models --provider PROVIDER`, con `--allow-remote` per un provider nel cloud.

### Modelli salvati

Per ogni modello, Modelshot salva il provider, l’ID e l’indirizzo del server. Le chiavi API sono escluse.

Seleziona **Salva questo modello** sotto l’ID e **Scegli un modello salvato** sopra i provider. **Gestisci…** apre l’elenco per rinominare o eliminare le voci. I test esistenti non cambiano.

L’elenco contiene al massimo 200 modelli e si trova in `saved.json`, nella [cartella dei dati](#data-folder), come testo non cifrato.

Nel terminale: `modelshot saved model list` e `modelshot snapshot --saved-model NAME`.

### Risposte simulate

Risposte preparate che mostrano come funziona il punteggio senza usare un modello.

| Opzione | Risultato | Nome nel terminale |
| --- | --- | --- |
| **Tutte corrette** | Ogni risposta è giusta | `mock:perfect` |
| **Alcune errate** | Due risposte su sei sono sbagliate | `mock:regressed` |
| **Alcune mancanti** | Due risposte su sei mancano e il test è **Incompleto** | `mock:flaky` |

Quando ripeti l’esempio offline, **Modello di esempio** dà di nuovo le risposte preparate dell’esempio.

Nel terminale: `modelshot snapshot --model mock:regressed`.

### Dimensione del set di domande

Il numero di domande integrate. Con più domande puoi rilevare variazioni più piccole. Il test richiede più tempo e può costare di più.

| Dimensione | Ripetute e nuove | Input approssimativo |
| --- | --- | --- |
| **Rapido** | 6 e 6 | 14.000 token |
| **Standard** | 25 e 25 | 95.000 token |
| **Approfondito** | 50 e 50 | 240.000 token |

Usa **Rapido** per provare una connessione. Con le sei domande per gruppo predefinite, nessun punteggio ha un intervallo al 95%. Il test esatto raggiunge la soglia solo se tutte e sei le risposte ripetute passano da giuste a sbagliate, o tutte e sei al contrario.

Le domande riguardano programmazione, matematica, ragionamento, rispetto delle istruzioni e contesto, e vengono generate su questo computer a partire da un [seed](#seed).

Scegli la dimensione in **Altre opzioni**, nel secondo passo di un [nuovo test](#new-check). Un test ripetuto mantiene la dimensione del primo.

Nel terminale: `modelshot snapshot --preset standard`, oppure `--pack NAME` per un set di domande personale.

### Impostazioni avanzate

Limiti delle richieste, parametri di generazione e opzioni delle domande. L’elenco dipende dal provider e dal set di domande.

[Domande aggiuntive](#extra-tasks) e [Difficoltà](#difficulty) valgono per le domande integrate. [Sforzo di ragionamento](#reasoning-effort) vale per tutte le connessioni tranne Google Gemini. I test ripetuti e pianificati mantengono le domande, quindi mostrano solo le impostazioni delle richieste.

Un contorno rosso indica un valore non valido. Come separatore decimale puoi usare la virgola o il punto.

Nel terminale: `modelshot snapshot --help` elenca tutte le impostazioni.

### Domande aggiuntive

Aggiunge alle domande integrate una domanda ripetuta e una nuova di un altro tipo.

| Domanda | Il modello deve | Valutazione |
| --- | --- | --- |
| **Testo libero con criteri** | Spiegare un regolamento a testo libero | [Una persona o un giudice IA](#review-an-answer) |
| **Programma in Rust** | Scrivere un programma in Rust | Test in un [container](#code-execution) |
| **Patch su più file** | Correggere due errori in tre file | Regola automatica, senza eseguire codice |

Se manca una valutazione, il test è contrassegnato come **Incompleto**. Ogni domanda aggiuntiva forma un gruppo a sé. Se il gruppo rientra nel [confronto delle domande nuove](#fresh-score), l’intervallo non è disponibile.

Nel terminale: aggiungi `--writing`, `--code` o `--repository` a `modelshot snapshot`.

### Difficoltà

I livelli più alti usano elenchi più grandi, più regole e documenti più lunghi.

**Mista** combina i tre livelli. Se il punteggio è vicino allo 0% o al 100%, scegli un altro livello per rilevare meglio le variazioni. Una sola domanda di livello 3 può richiedere 32.000 token di input. Con il livello 3, **Rapido** arriva a circa 64.000 anziché 14.000.

Valore predefinito: **Mista**. Valori: **Mista**, 1, 2 o 3. Si possono confrontare solo test con la stessa difficoltà.

Nel terminale: `modelshot snapshot --difficulty 2`.

### Prove per domanda

Pone ogni domanda più volte, in richieste separate. Il punteggio della domanda è la media delle prove valutate.

Le prove mostrano quanto variano le risposte con impostazioni identiche. Moltiplicano le richieste: con 3 prove, **Rapido** ne invia 36 anziché 12. Il test esatto è disponibile solo con una prova.

Valore predefinito: 1. Intervallo: da 1 a 10.

Nel terminale: `modelshot snapshot --repeats 3`.

### Seed

Determina le domande generate. Il seed non viene inviato al modello e non rende riproducibili le risposte.

Lascia il campo vuoto per generare il seed in base all’ora di sistema. Lo stesso seed genera le stesse domande se dimensione, difficoltà, domande aggiuntive e generatore di Modelshot sono gli stessi.

Quando ripeti il test, **Seed domande nuove** riguarda solo le domande nuove. Se il seed genera domande già usate, Modelshot ne sceglie un altro e registra entrambi i seed.

Valore predefinito: **Automatico**. Intervallo: numeri interi da 0 a 18446744073709551615.

Nel terminale: `modelshot snapshot --seed 42`.

### Profili di impostazioni

Salva le impostazioni delle richieste in un profilo per riutilizzarle con altri modelli.

Un profilo contiene [Max token di output](#output-token-cap), [Max richieste](#max-requests), [Nuovi tentativi](#retries), [Timeout](#timeout), [Temperatura](#temperature), [Top p](#top-p), [Sforzo di ragionamento](#reasoning-effort) e, se lo includi, il [prompt di sistema](#system-prompt). Non contiene il modello, il set di domande, la soglia di spesa né alcuna chiave.

Seleziona **Salva come profilo…** per conservare le impostazioni attuali. Quando applichi un profilo, Modelshot revoca l’autorizzazione e ripristina i valori predefiniti per le impostazioni non specificate, tranne il prompt di sistema.

> Se un profilo include istruzioni per il modello, queste vengono inviate con ogni richiesta e salvate in ogni test.

L’app e il terminale condividono fino a 200 profili in `saved.json`.

Nel terminale: `modelshot saved profile list` e `modelshot snapshot --saved-profile NAME`.

### Indirizzo del server

L’indirizzo di Ollama o del tuo server locale. Deve trovarsi su questo computer.

È accettato solo `http`. Valori predefiniti: `http://127.0.0.1:11434` per Ollama e `http://127.0.0.1:8080` per il server locale. Indica un’altra porta come in `http://127.0.0.1:1234`, senza un percorso come `/v1`. Funzionano anche `localhost` e `[::1]`.

Seleziona **Carica modelli** per verificare la connessione.

Nel terminale: `modelshot snapshot --endpoint URL`.

### Max token di output

La lunghezza massima di una risposta, in token. Una risposta che raggiunge il limite viene troncata e non è valutata.

Alcuni provider contano come output il ragionamento nascosto. Con un limite basso, le risposte di un modello che ragiona possono essere troncate o vuote. Un limite più alto può aumentare il costo di ogni richiesta. Con Ollama serve anche più memoria, perché il contesto deve contenere l’intera risposta.

Valore predefinito: 4.096. Intervallo: da 1 a 32.768.

Nel terminale: `modelshot snapshot --max-output-tokens 8192`.

### Nuovi tentativi

Ripete una richiesta dopo un errore di connessione, un timeout o un errore del server. Una risposta errata non comporta mai un nuovo tentativo.

> Ogni nuovo tentativo può essere addebitato e rientra in [Max richieste](#max-requests).

Modelshot attende 0,5, 1 e 2 secondi, o di più se lo chiede il provider. Se il provider chiede più di 30 secondi o più del [timeout](#timeout), il test termina. [Arresta dopo costo comunicato (USD)](#stop-after-reported-usd) disattiva i nuovi tentativi.

Un limite del provider non richiede nuovi tentativi, perché il test [attende e poi continua](#check-progress).

Valore predefinito: 0. Intervallo: da 0 a 3.

Nel terminale: `modelshot snapshot --retries 2`.

### Timeout

L’attesa massima per una risposta, in secondi. Una richiesta che la supera resta senza risposta e senza valutazione.

Aumentalo per i modelli di ragionamento lenti o per un modello locale che deve essere caricato. Il provider può completare e addebitare una richiesta anche dopo la scadenza del timeout in Modelshot.

Valore predefinito: 90. Intervallo: da 1 a 900.

Nel terminale: `modelshot snapshot --timeout-seconds 180`.

### Temperatura

Controlla quanto variano le risposte. Valori bassi riducono la variabilità, ma 0 non garantisce risposte identiche.

Lascia il campo vuoto per usare il valore del provider. Alcuni modelli rifiutano questa impostazione. Mantieni lo stesso valore tra un test e l’altro, perché può influire sul punteggio.

Valore predefinito: non inviato. Intervallo: da 0 a 2, o da 0 a 1 per Anthropic.

Nel terminale: `modelshot snapshot --temperature 0`.

### Top p

Il modello considera i token in ordine di probabilità decrescente fino a raggiungere la soglia cumulativa e campiona solo tra questi.

Lascia il campo vuoto per usare il valore del provider. Alcuni modelli rifiutano questa impostazione o la sua combinazione con la [temperatura](#temperature).

Valore predefinito: non inviato. Intervallo: da 0 a 1.

Nel terminale: `modelshot snapshot --top-p 0.9`.

### Sforzo di ragionamento

Regola lo sforzo di ragionamento del modello prima della risposta. I livelli più alti richiedono più tempo e possono usare più token a pagamento.

**none** chiede una risposta senza ragionamento. È più veloce ed economica, e il punteggio lascia di solito più margine per mostrare un cambiamento. Un test senza ragionamento non può mostrare un cambiamento che riguarda solo il ragionamento.

OpenAI, OpenRouter e il server locale supportano tutti i livelli. Ollama e Anthropic supportano solo **none**, Google Gemini nessuno. Un modello può rifiutare un livello o ignorarlo senza avvisare. Se le risposte sono troncate, aumenta il [limite di token di output](#output-token-cap).

Valore predefinito: non inviato. Valori: **none**, **minimal**, **low**, **medium**, **high** e **xhigh**.

Nel terminale: `modelshot snapshot --reasoning-effort none`.

### Prompt di sistema

Imposta le istruzioni inviate prima di ogni domanda. Usa quelle della tua applicazione per provare il modello nelle stesse condizioni.

Le istruzioni possono influire sul punteggio. Un prompt come “spiega sempre la risposta” è in conflitto con le domande che chiedono solo un numero. Il prompt aggiunge inoltre token di input a ogni richiesta.

> Il prompt viene salvato per intero nel test. Non inserire chiavi né dati privati.

Quando cambi provider, questa impostazione viene inviata solo dopo aver selezionato **Invialo anche qui**.

Valore predefinito: vuoto. Limite: 16 KiB.

Nel terminale: `modelshot snapshot --system TEXT` o `--system-file FILE`.

### Ricorda scelte

Conserva le scelte attuali come valori predefiniti dei nuovi test, nell’app e nel terminale.

Vengono salvati: provider, modello, indirizzo del server, dimensione del set di domande, domande aggiuntive, prove e limite di token di output.

Modelshot non salva le chiavi API, le autorizzazioni né le altre impostazioni. Per riutilizzare altre impostazioni delle richieste, usa un [profilo](#settings-profiles).

Nel terminale: `modelshot config --provider PROVIDER --model MODEL` salva i valori predefiniti e `modelshot config` li mostra.

### Domande di un test

Ogni richiesta contiene una sola domanda, senza le risposte precedenti. Le domande ripetute vengono inviate per prime, poi le nuove.

| Abilità | Compito |
| --- | --- |
| **Iteratori in Rust** | Indicare l’output di un programma |
| **Ragionamento con interi** | Calcolare un numero |
| **Precedenze** | Ordinare lettere in base a indizi |
| **Vincoli JSON** | Restituire in JSON un elenco filtrato e ordinato |
| **Ricerca in due passaggi** | Trovare un valore passando per due tabelle |
| **Regolamento immaginario** | Applicare regole inventate a un caso |

**Altre opzioni** › **Dettagli della richiesta e domande** mostra i prompt esatti prima di un test. Le risposte attese restano nascoste. Una pianificazione può mostrare solo le domande ripetute, perché le nuove vengono scelte a ogni test.

Nel terminale: `modelshot snapshot --dry-run --show-questions`.

### Dati inviati ai provider

Mostra dove vengono inviate le domande. I provider nel cloud le ricevono solo dopo che hai autorizzato un test.

| Destinazione | Che cosa succede |
| --- | --- |
| **Tutto resta su questo computer** | Simulazione. Non viene inviato nulla. |
| **Raccogli tu le risposte** | Importazione manuale. Modelshot non invia nulla. |
| **Destinazione: server su questo computer** | Ollama o server locale. Il server può inoltrare le domande a un servizio nel cloud senza che Modelshot possa rilevarlo. |
| **Destinazione: Anthropic** o un altro provider | Connessione cifrata al provider. OpenRouter inoltra le domande a un altro server. |

Una richiesta contiene l’ID del modello, una domanda, il prompt di sistema e i parametri di generazione. Le risposte attese, le regole di valutazione e i seed non vengono mai inviati al modello in esame. Un [giudice IA](#ai-judge) riceve invece la risposta attesa e i criteri.

Nessun server di Modelshot riceve domande, risposte o chiavi di un test. Per le altre connessioni vedi [Informazioni private](#private-information).

Nel terminale: la riga che inizia con `Goes to` in `modelshot snapshot --dry-run`.

### Esecuzione del codice

Esegue i programmi in Rust scritti dal modello per valutarli. Ogni programma viene eseguito in un container Docker senza accesso alla rete né ai tuoi file.

> I container condividono il kernel del sistema e non garantiscono un isolamento completo. Lascia disattivata questa opzione se non accetti il rischio.

Richiede Docker su questo computer, con container Linux. Modelshot non scarica l’immagine. Su Linux o macOS:

```sh
digest=996ea1f6b13cbc7c6af06cca5e109a178aadc9717bfcd58ca64240f9bbc15e7c
docker pull rust@sha256:$digest
modelshot sandbox
```

Su Windows, scrivi il digest direttamente dopo `sha256:`.

Seleziona **Esegui i programmi in Rust solo con limiti Docker verificati** prima di ogni test. Il permesso non viene mai salvato. Senza permesso, i programmi vengono salvati senza valutazione e non si possono eseguire in seguito.

Limiti: 1 processore, 768 MiB di memoria, 15 secondi per compilare e 3 secondi per l’esecuzione. Gli errori del programma valgono zero punti. Un timeout o un errore di Docker lascia la risposta non valutata.

Nel terminale: `modelshot sandbox` verifica Docker e `modelshot snapshot --execute-code` consente l’esecuzione per un test.

### Importazione manuale

Valuta risposte raccolte altrove, per esempio in un’app di chat.

1. Scegli **Importazione manuale** e un set di domande, poi seleziona **Prepara foglio risposte…**.
2. Invia ogni `prompt` del foglio in una nuova conversazione.
3. Sostituisci `null` in `answer` con la risposta come stringa JSON: `\n` per un’interruzione di riga, `\"` per le virgolette e `\\` per una barra rovesciata.
4. Scrivi un **Nome del modello**, seleziona **Importa risposte…** e scegli il foglio.

```json
{
  "task": "replay-001",
  "attempt": 1,
  "prompt": "The question, already filled in",
  "answer": "First line\nSecond \"quoted\" line"
}
```

> Conserva il file `.private.json` nella stessa cartella del foglio. Contiene le risposte attese, quindi non inviarlo al modello.

Se lasci il valore `null`, la risposta risulta **Mancante** e non è valutata. Una stringa vuota conta come sbagliata. Non modificare gli altri campi né l’ordine. Il limite è di 32 KiB per risposta.

Le importazioni manuali non si possono pianificare. [Ripeti il test](#check-again) prepara un nuovo foglio.

Nel terminale: `modelshot prepare --out FILE` e `modelshot import FILE --model NAME`.

## Controlla e avvia

### Verifica delle richieste

Quanto può inviare al massimo un test: richieste, token di output e una stima dei token di input. Si trova tra le opzioni dell’ultimo passo, e una pianificazione lo mostra prima di iniziare.

- **Richieste**: domande × prove × (1 + nuovi tentativi), fino a [Max richieste](#max-requests).
- **Token di output**: richieste × [limite di token di output](#output-token-cap).
- **Token di input**: stima del piano completo con tutti i nuovi tentativi. Un limite di richieste non la riduce.

In una pianificazione le richieste riguardano tutti i test, mentre i token riguardano un solo test. Applica separatamente le tariffe di input e di output del provider, poi moltiplica il costo stimato di un test per il numero di test.

**Dettagli della richiesta e domande** mostra le impostazioni che verranno inviate e i prompt completi. **Non impostate** indica le impostazioni lasciate al provider, i cui valori predefiniti possono cambiare.

Nel terminale: aggiungi `--dry-run` a `modelshot snapshot`, `modelshot recheck` o `modelshot watch`. Con `--show-questions` vengono mostrati anche i prompt.

### Max richieste

Il numero massimo di richieste di un test, compresi i nuovi tentativi. Non limita il costo.

Le domande oltre il massimo risultano **Limite raggiunto** e il test **Incompleto**. Le domande ripetute vengono inviate per prime, quindi un limite basso può escludere tutte le nuove. In una pianificazione il limite vale per ogni test.

I test ripetuti e pianificati ereditano il limite. Rimuovilo dopo una prova.

Valore predefinito: vuoto, il piano completo. Intervallo: numeri interi da 1 in su.

Nel terminale: `modelshot snapshot --max-requests 20`.

### Arresta dopo costo comunicato (USD)

Arresta un test quando gli addebiti comunicati da OpenRouter raggiungono questo importo. L’ultima richiesta può superarlo.

> Non è un limite garantito. Imposta un limite di spesa nel tuo account del provider.

Modelshot interrompe il test se OpenRouter non comunica l’importo o segnala un addebito separato su un account collegato. Anche una richiesta non riuscita può comportare un addebito. Impostando la soglia si disattivano i [nuovi tentativi](#retries).

In una pianificazione l’importo vale per tutti i test insieme. Un test ripetuto parte dall’importo di quello precedente. Se quest’ultimo era pianificato, è il saldo rimasto in quel momento.

Valore predefinito: vuoto, nessun arresto. Intervallo: più di 0, con al massimo 18 decimali.

Nel terminale: `modelshot snapshot --stop-at 0.50`.

### Autorizzazione di un test

Autorizza l’invio delle domande a un provider nel cloud e l’addebito del costo del test. Il permesso non viene mai salvato.

Inserisci una [chiave API](#api-key), seleziona la casella e poi **Avvia il test**. La casella è vuota a ogni visita. In una pianificazione, una sola autorizzazione vale per tutti i test. Se cambi un limite o la chiave, o esci dalla pagina, la casella si deseleziona.

> Modelshot non può garantire quanto costerà un test. Imposta un limite di spesa nel tuo account del provider prima di iniziare.

Solo OpenRouter comunica il costo di ogni richiesta, e il dato può essere incompleto. Per gli altri provider controlla il tuo account.

I server locali e le simulazioni non richiedono autorizzazione.

Nel terminale: `--allow-remote` autorizza un `modelshot snapshot`, o l’intera pianificazione con `modelshot watch`.

### Avanzamento del test

Le richieste vengono inviate una alla volta. Puoi arrestare un test e conservare le risposte ricevute.

**Arresta** attende la richiesta in corso, che può essere addebitata, e segna le altre come **Annullata**.

Quando il provider limita le richieste, il test attende il tempo che il provider indica, oppure da 5 a 60 secondi, e invia di nuovo la domanda. La pagina mostra il tempo rimanente. Le richieste respinte non rientrano in [Max richieste](#max-requests).

Un test si arresta da solo quando:

- tre richieste di seguito non riescono allo stesso modo, compresi i nuovi tentativi
- il provider rifiuta la chiave o una risposta contiene la chiave
- la quota è esaurita, o una domanda dovrebbe attendere più di cinque minuti per un limite del provider
- dopo un altro errore, il provider chiede un’attesa più lunga di quella consentita in [Nuovi tentativi](#retries)
- raggiunge [Max richieste](#max-requests) o [Arresta dopo costo comunicato (USD)](#stop-after-reported-usd)

Ogni risposta di un modello reale viene scritta sul disco appena arriva, quindi un test interrotto si può [recuperare](#interrupted-damaged-and-duplicate-files).

Nel terminale: Ctrl+C arresta il test dopo la richiesta in corso.

## Nuovi test e pianificazione

### Ripeti il test

Pone le stesse domande un altro giorno e confronta i due risultati.

1. Apri il risultato e seleziona **Ripeti il test**.
2. Accetta di inviare le domande e di pagare le risposte, se il provider lo richiede.
3. Seleziona **Avvia il test**.

Il modello, le impostazioni e i limiti sono quelli del test precedente. **Cambia modello o impostazioni** permette di modificarli. Per porre le stesse domande a un altro modello, apri **Altro** nel risultato e seleziona **Prova un altro modello**.

Il test che ripeti diventa il [test precedente](#earlier-check). Una simulazione non si può confrontare con un test reale.

Nel terminale: `modelshot recheck SNAPSHOT`.

### Pianificazione

Ripete un test a intervalli fissi finché Modelshot è aperto. Ripete il test precedente che scegli.

1. In un risultato, apri **Altro** e seleziona **Testa ogni giorno**. Oppure apri la pagina e scegli un test in **Test da ripetere**.
2. Imposta l’[intervallo](#interval), il [numero di test](#number-of-checks) e il [primo test](#first-check).
3. Seleziona **Rivedi pianificazione**, controlla i limiti e seleziona **Avvia pianificazione**.

Una sola autorizzazione vale per tutti i test. La chiave resta in memoria fino alla fine della pianificazione.

> Quando chiudi Modelshot, la pianificazione termina. L’app non può riattivare il computer né impedirne la sospensione.

Risposte simulate e reali non si possono mescolare. Per pianificare un modello reale partendo da un test simulato, seleziona prima **Prepara quel test**. Le risposte importate non si possono pianificare.

Nel terminale: `modelshot watch SNAPSHOT --every 6h`.

### Intervallo

Il tempo tra l’inizio di due test. Non si sovrappongono mai.

Scegli un valore predefinito o scrivi un numero intero con l’unità: `s`, `m`, `h`, `d` o `w` (settimane), per esempio `90m`. Se all’ora prevista è ancora in corso il test precedente, Modelshot salta quello successivo. Quando il computer si riattiva, Modelshot recupera uno solo dei test in ritardo.

Valore predefinito: `24h`. Intervallo: da 1 secondo a 365 giorni.

Nel terminale: `modelshot watch SNAPSHOT --every 6h`.

### Numero di test

Quanti test fa la pianificazione, compreso il primo se è immediato.

Sette test di **Rapido** inviano fino a 84 richieste senza nuovi tentativi. La pagina di controllo mostra il totale.

Valore predefinito: 7. Intervallo: da 1 a 100.000.

Nel terminale: `modelshot watch SNAPSHOT --every 6h --runs 7`.

### Primo test

Avvia subito il primo test invece di attendere un intervallo.

Gli orari successivi si calcolano a partire dall’avvio della pianificazione.

Valore predefinito: disattivato.

Nel terminale: `modelshot watch SNAPSHOT --every 6h --start-now`.

### Pianificazione attiva

Mostra l’avanzamento della pianificazione e l’orario del prossimo test. Puoi continuare a usare l’app.

Ogni test ripete quello con cui la pianificazione è iniziata e viene confrontato con esso, non con l’ultimo. Un peggioramento lento quindi si accumula.

Un test pianificato attende quello avviato da te. Può esserci una sola pianificazione attiva. **Arresta pianificazione** completa la richiesta in corso e ne salva la risposta.

La pianificazione termina se un test non riceve risposte complete o se una risposta ha lo stato **Non inviata** o **Scartata**. Termina anche se la spesa comunicata raggiunge la [soglia impostata](#stop-after-reported-usd) o non è verificabile. Il solo raggiungimento di [Max richieste](#max-requests) non interrompe la pianificazione.

Nel terminale: `modelshot watch` mostra il prossimo inizio. Ctrl+C lo arresta.

## Risultati

### Risultato

Che cosa dice un test sul modello: se risponde peggio di prima, quante risposte sono giuste e quali no.

| Prima riga | Quando |
| --- | --- |
| **È peggiorato**, **È migliorato** | Il [test esatto](#interpreting-score-changes) trova un cambiamento in quella direzione |
| **Nessun cambiamento chiaro** | La differenza è così piccola che può essere un caso, o le domande sono troppo poche |
| **22 giuste su 25** | Non c’è un test precedente con cui confrontare |

**È peggiorato** riguarda le risposte, non la causa. Anche le impostazioni, l’instradamento e il caso possono farle cambiare.

Sotto ci sono le domande che prima erano giuste e adesso sono sbagliate, poi quelle cambiate al contrario. Seleziona una domanda per leggere la risposta giusta e che cosa ha detto il modello ogni volta. Una risposta mancante o non valutata non viene contata. Un avviso dice quante risposte sono sbagliate [solo per il formato](#format-only-answers).

**Ripeti il test** ripete le domande. **Altro** contiene il resto: la pianificazione, altre domande o altri modelli, le immagini, i report e le altre schede.

Nel terminale: `modelshot compare BASELINE LATEST`, oppure `modelshot inspect SNAPSHOT` per un solo test.

### Statistiche e dettagli

Le schede dietro il risultato. Le apre il pulsante Altro, come pure i tasti da 1 a 4.

- **Statistiche** (tasto 2): punteggi, mappa delle risposte e avvertenze.
- **Risposte** (tasto 3): ogni domanda con la risposta e la valutazione.
- **Dettagli** o **Analisi** (tasto 4): impostazioni e punteggi per gruppo.

Passa da **Questo test** a **Confronta** in alto. Il segnalibro confronta i [prossimi test](#earlier-check) con quello aperto. **Condividi** crea un’[immagine](#share-an-image) ed **Esporta report** un [file](#export-a-report).

Nel terminale: `modelshot inspect SNAPSHOT` o `modelshot compare BASELINE LATEST`.

### Confronta due test

Confronta un test con uno precedente dello stesso set di domande. Il modello e le impostazioni delle richieste possono essere diversi.

Seleziona **Confronta** e scegli i test in **Prima** e **Adesso**. La riga sotto il nome del modello indica quando sono stati fatti. Un test che [ripeti](#check-again) viene confrontato da solo.

Se i due test non sono confrontabili, una tabella segna con **Diverso** ciò che non coincide:

| Riga | Che cosa deve coincidere |
| --- | --- |
| **Risposte** | Tutte simulate o tutte reali |
| **Set di domande** | Il set e la versione, la dimensione, la difficoltà e le domande aggiuntive |
| **Seed domande ripetute** | Il seed delle domande ripetute |
| **Numero di prove** | Il numero di prove per domanda |
| **Regole di valutazione** | La versione delle regole di valutazione |

Per ottenere una coppia valida, apri il test precedente e seleziona **Ripeti il test**.

I test nel primo formato di file si possono confrontare solo tra loro, con **Esporta report**, e non si possono ripetere.

Nel terminale: `modelshot compare baseline latest`.

### Punteggio delle domande ripetute

Il punteggio medio delle domande identiche in ogni test. È quello da seguire nel tempo.

Per ogni prova valutata, Modelshot divide i punti ottenuti per il massimo possibile. Il punteggio della domanda è la media di questi rapporti. Ogni domanda valutata ha lo stesso peso. Quelle non valutate sono escluse, quindi leggi il punteggio insieme alla [copertura](#graded-coverage).

Un confronto usa solo le prove valutate con lo stesso metodo in entrambi i test. **Tutte le risposte valutate:** mostra il punteggio di ogni test preso da solo, se è diverso.

Le variazioni si esprimono in punti percentuali (**pp**). Se una domanda su sei di pari peso passa dal punteggio pieno a zero e gli altri punteggi restano invariati, la media scende di 16,7 pp.

Nel terminale: `modelshot inspect SNAPSHOT` e `modelshot compare BASELINE LATEST`.

### Punteggio delle domande nuove

Misura i risultati su domande nuove. Quando ripeti il test, il campione di domande nuove esclude tutti i prompt del test precedente. Altri test possono avere prompt in comune.

Modelshot calcola la media delle prove valutate per ogni domanda, poi raggruppa le domande per categoria, abilità e difficoltà. Il confronto include solo i gruppi con risposte valutate in entrambi i test con un unico metodo. Il peso della media di ciascun gruppo è pari al numero di domande previste per quel gruppo.

Per le domande nuove non è previsto un test esatto. Modelshot ricampiona le domande separatamente per ogni gruppo e per ogni test.

Per l’intervallo al 95% servono, in ogni test, almeno 12 domande valutate nell’insieme dei gruppi inclusi e almeno due per gruppo. I punteggi devono variare a sufficienza all’interno dei gruppi. Modelshot non calcola l’intervallo per le copie rivalutate o se il testo di una domanda nuova dell’ultimo test compare già nel test precedente.

Se tutte le risposte sono valutate e non ci sono domande aggiuntive, il campione di **Approfondito** è sufficiente. Con **Standard** occorre fissare la [difficoltà](#difficulty).

Nel terminale: `modelshot compare BASELINE LATEST --fresh` mostra anche le risposte alle domande nuove dell’ultimo test.

### Risposte valutate

La quota delle risposte previste che è stata valutata. Le risposte non valutate non contano come sbagliate.

Con **4/6 valutate**, il 100,0% riguarda solo quattro risposte. Per le altre due l’esito è ignoto. In generale, una copertura incompleta può far sovrastimare o sottostimare il punteggio.

Le cause più comuni sono [richieste non riuscite](#response-statuses), risposte a testo libero in attesa di una [valutazione umana](#review-an-answer) e programmi che [non sono stati eseguiti](#code-execution).

Nel terminale: `modelshot inspect SNAPSHOT --only ungraded --list`.

### Errori solo di formato

Conta le risposte corrette nel contenuto ma in un formato diverso da quello richiesto. Ai fini del punteggio sono errate.

Per **Testo identico** e **Campi JSON**, Modelshot estrae la risposta finale dal testo in grassetto, da un blocco di codice o dall’ultima riga, per esempio. Solo dopo l’estrazione la confronta con la risposta attesa.

- **Solo formato**: la risposta estratta coincide con quella attesa.
- **Poco chiara**: non è stato possibile estrarre un’unica risposta finale, come in “42 o 43”.

Se il numero cresce tra due test, esamina queste risposte prima di interpretare il calo come una perdita di capacità. Un confronto indica quante domande hanno un punteggio più basso solo per il formato e quante risposte hanno il contenuto corretto in qualsiasi formato. Il punteggio non cambia.

Nel terminale: `modelshot inspect SNAPSHOT` mostra i conteggi e `--skills` li divide per abilità.

### Come interpretare le differenze di punteggio

Il test esatto confronta quante risposte sono passate da giuste a sbagliate con quante sono cambiate al contrario. L’intervallo esplorativo al 95% stima la variazione del punteggio medio, compresi i punteggi parziali.

**Test esatto.** Il test di McNemar conta solo le risposte cambiate tra giusta e sbagliata, e una risposta è giusta solo con il punteggio pieno. Un calo dal 100% al 75% conta come una perdita. Un calo dal 75% al 50% non conta.

A parità di numero di questi cambiamenti, il valore p è la probabilità di una ripartizione almeno altrettanto sbilanciata di quella osservata, in una direzione o nell’altra, se le coppie sono indipendenti e guadagni e perdite sono equiprobabili.

| Esito | Significato |
| --- | --- |
| **Cambiamento rilevato** | p è minore o uguale alla **Soglia del 5%**. La differenza è più grande di quanto spieghi di solito la variazione casuale. Il [risultato](#result) indica allora **È peggiorato** o **È migliorato**. |
| **Nessun cambiamento chiaro** | p supera 0,05. La differenza può essere casuale. Questo non prova che nulla sia cambiato, perché un set di domande piccolo può non rilevare una differenza reale. |
| **Nulla da verificare** | Nessuna risposta è cambiata tra giusta e sbagliata. I punteggi parziali possono essere cambiati. |
| **Nessun test esatto** | Più prove per domanda, nessuna risposta confrontabile o una copia rivalutata dello stesso test. |

Con cinque risposte diventate sbagliate e nessuna al contrario, p = 0,0625. Con sei, p = 0,03125. Invertendo i due numeri il valore p non cambia.

**Intervallo esplorativo al 95%.** Modelshot calcola la differenza di punteggio per ogni domanda. Da queste differenze estrae con reinserimento 4.000 campioni bootstrap e calcola la media di ciascuno. Se l’intervallo comprende lo zero, la direzione della variazione è incerta. L’intervallo non è disponibile per copie rivalutate, con meno di 12 domande confrontabili o se le differenze per domanda variano troppo poco.

- p non è la probabilità che nulla sia cambiato, e un p piccolo non prova che il modello sia cambiato. Anche le impostazioni e l’instradamento influiscono sulle risposte.
- La soglia del 5% vale per un solo confronto. Ripetere il test può aumentare la probabilità di ottenere almeno un falso positivo. Questo include i test di una [pianificazione](#schedule).
- Se gli errori su domande simili sono correlati, il risultato può sembrare più solido di quanto sia.
- Se più dell’85% delle risposte di un test è corretto, qualunque sia il formato, Modelshot lo segnala. Un modello più debole potrebbe ottenere lo stesso punteggio, quindi un cambiamento può passare inosservato. Usa una [difficoltà](#difficulty) maggiore o, se il modello lo supporta, lo [sforzo di ragionamento](#reasoning-effort) **none**.

Nel terminale: `modelshot compare BASELINE LATEST` mostra l’esito e, se disponibili, i conteggi e il valore p.

### Cambi di modello e di ragionamento

Due avvisi sotto un risultato: il server ha indicato un altro modello, oppure il modello ha ragionato molto meno o di più. Aiutano a spiegare un cambiamento e non contano nel risultato.

| Avviso | Quando compare |
| --- | --- |
| Altro modello | Hai chiesto lo stesso modello e in alcune risposte il server ha dato un nome o una versione diversi da prima. L’avviso le conta e mostra i nomi. |
| Meno o più ragionamento | La richiesta è la stessa e i token di ragionamento delle stesse domande sono cambiati di almeno il 10%. In quella direzione sono cambiate più domande di quante ne spieghi di solito la variazione casuale. |

Ragionare meno non significa rispondere peggio, e un modello più piccolo può ragionare più di uno grande. Leggi le domande cambiate prima di trarre conclusioni.

I nomi e i token sono quelli comunicati dal provider. Ollama e alcuni server locali non comunicano i token di ragionamento. Con Anthropic, l’avviso richiede due test fatti con una versione successiva alla 0.3.0-alpha.1.

Nel terminale: `modelshot compare BASELINE LATEST`.

### Mappa delle risposte

Ogni simbolo rappresenta una risposta e ogni riga una categoria. Seleziona un simbolo per aprire la risposta.

Per un solo test la mappa si chiama **Tutte le risposte**. In un confronto si chiama **Cambiamenti per domanda** e le frecce mostrano la differenza di ogni punteggio rispetto al precedente.

| Simbolo | Significato |
| --- | --- |
| Rosso con freccia in giù | **Punteggio più basso** rispetto a prima |
| Verde con freccia in su | **Punteggio più alto** |
| Ambra con trattino | **Ha perso la valutazione** |
| Grigio con segno più | **Ora valutata** |
| Grigio con due frecce | **Valutata in altro modo**, quindi i punteggi non vengono confrontati |
| Verde chiaro con segno di spunta | **Giusta** |
| Rosso chiaro con croce | **Sbagliata** |
| Contorno rosso con righe | [Solo di formato](#format-only-answers) |
| Contorno tratteggiato | **Non valutate** |

La legenda conta le prove e il riepilogo conta le domande, quindi i numeri possono differire. Con la tastiera usa Tab, i tasti freccia e Invio.

Nel terminale: `modelshot inspect SNAPSHOT --list`.

### Risposte

Elenca le risposte di un test, o quelle ripetute di un confronto, con filtri per risultato.

Il filtro **Cambiate** mostra le risposte per cui è cambiato il punteggio, la valutazione o il metodo. Con **Cerca risposte** puoi filtrare per ID, categoria e abilità. Per cercare nel testo delle risposte usa la [ricerca](#search).

Spostati con Freccia su e Freccia giù, oppure con K e J. Trascina il divisore per ridimensionare l’elenco.

Nel terminale: `modelshot inspect SNAPSHOT --list`, con `--only below` o `--only ungraded`.

### Dettagli di una risposta

La domanda, la risposta attesa, la risposta ricevuta e il motivo di ogni punto perso.

In un confronto, **Prima** e **Adesso** evidenziano le differenze. **Motivo del punteggio** elenca i punti per regola. Per **Testo identico** e **Campi JSON** distingue **Contenuto** da **Formato**, e **Letta come** mostra la risposta estratta.

- **Metadati della risposta**: stato, modello comunicato, latenza, token e costo.
- **Test e diagnostica**: i casi di test di un programma e gli errori della sandbox.
- **Valutazione originale e successive**: le valutazioni precedenti.

Una risposta completa senza punteggio attende una [valutazione umana](#review-an-answer), oppure il suo programma non è stato [eseguito](#code-execution).

Nel terminale: `modelshot inspect SNAPSHOT --task ID`, con `--text` per i testi completi.

### Stati delle risposte

Lo stato indica l’esito della richiesta. Solo le risposte complete possono essere valutate. Le richieste non riuscite non contano come risposte errate.

| Stato | Causa |
| --- | --- |
| **Completa** | La risposta è arrivata per intero. |
| **Mancante** | Il foglio risposte non conteneva questa risposta. |
| **Timeout** | Nessuna risposta entro il [timeout](#timeout). |
| **Limite del provider** | Il provider limita le richieste. |
| **Errore di rete** | La connessione non è riuscita. |
| **Errore del provider** | Il provider ha restituito un errore. |
| **Rifiuto di rispondere** | Il provider ha segnalato un rifiuto o un filtro. |
| **Troncata** | È stato raggiunto il [limite di token di output](#output-token-cap) o il limite della finestra di contesto del modello. |
| **Limite raggiunto** | È stato raggiunto il [massimo di richieste](#max-requests) o la [soglia di spesa](#stop-after-reported-usd). |
| **Annullata** | Hai arrestato il test prima di questa domanda. |
| **Interrotta** | Il test è terminato prima che la risposta venisse salvata. |
| **Non inviata** | Il test si è arrestato dopo errori precedenti. |
| **Scartata** | La risposta conteneva la tua chiave API. |
| **Non confermata** | Il server non ha confermato che la risposta fosse completa. |
| **Risposta non valida** | La risposta non era leggibile o superava 32 KiB. |

> Una richiesta non riuscita può essere stata addebitata, soprattutto dopo **Timeout** o **Interrotta**.

Per le soluzioni vedi [Richieste non riuscite](#requests-fail).

Nel terminale: `modelshot inspect SNAPSHOT --only ungraded`.

### Valutazione delle risposte

Modelshot applica regole automatiche alla maggior parte delle risposte. Una persona o un giudice IA valuta quelle a testo libero.

| Regola | Punti |
| --- | --- |
| **Testo identico** | 1 se ogni carattere coincide |
| **Campi JSON** | 1 per l’insieme delle chiavi e 1 per ogni valore corretto |
| **Risposta breve** | 1 se la risposta finale coincide |
| **Testo libero** | 1 per ogni criterio soddisfatto |
| **Programma in Rust** | 1 se il programma termina senza errori e produce una riga per test, più 1 per ogni test superato su 30 |

Le domande integrate su JSON e regolamenti usano **Campi JSON**, le altre **Testo identico**. Le regole sono descritte in dettaglio in [Metodo di valutazione](#grading-method).

**Risposta breve (BBEH v1)** è una regola più vecchia, mantenuta perché i set di domande esistenti restino confrontabili. Accetta solo una risposta da sola sulla prima riga, o dopo le parole esatte `The answer is` o `The final answer is`, senza grassetto.

Nel terminale: `modelshot inspect SNAPSHOT --task ID` mostra i punti per regola.

### Valuta una risposta

Valuta una risposta a testo libero o sostituisce una valutazione automatica. La valutazione viene salvata in un nuovo test e l’originale non cambia.

1. Seleziona in **Risposte** una risposta **Completa**.
2. Seleziona **Giudica questa risposta**, oppure **Valuta la risposta** se è già valutata.
3. Inserisci il tuo nome e, per ogni criterio, seleziona **Soddisfatto** o **Non soddisfatto** e motiva la scelta.
4. Seleziona **Salva valutazione**.

Una risposta senza criteri è giusta o sbagliata. In un confronto, valuta la stessa domanda in entrambi i test, perché le valutazioni date con metodi diversi non vengono confrontate.

> Il tuo nome e le motivazioni vengono salvati nel test e compaiono nei report completi.

Nel terminale: `modelshot review SNAPSHOT` elenca le risposte in attesa e `--task ID` ne apre una.

### File del test

L’origine del test, il costo comunicato e la verifica del file.

- **Creato il**: quando è stato creato, valutato da una persona o rivalutato, in UTC.
- **Piano**: domande per gruppo e difficoltà. **6 ripetute (2/2/2)** ne ha due per ogni livello.
- **Spesa**: il costo comunicato. Se non è disponibile o è incompleto, controlla il tuo account del provider.
- **Tipo**: primo test, test ripetuto, valutazione umana, rivalutazione o recupero.
- **Integrità**: **SHA-256 verificato** significa che il contenuto corrisponde al checksum. Non mostra chi ha creato il file.

Nel terminale: `modelshot inspect SNAPSHOT` mostra questi dati e `modelshot verify SNAPSHOT` verifica il file.

### Rivaluta offline

Applica di nuovo le regole automatiche alle risposte salvate. Non invia richieste e non esegue codice.

Un nuovo test viene salvato solo se cambia una valutazione. Le valutazioni umane restano invariate e le risposte mancanti restano non valutate.

Nel terminale: `modelshot regrade SNAPSHOT`.

### Giudice IA

Un secondo modello che valuta le risposte a testo libero. Si usa dal terminale, e l’app mostra i verdetti e il costo.

```sh
modelshot judge FILE --task replay-007 \
    --provider ollama --model NAME
```

> Il giudice riceve la domanda, la risposta attesa, i criteri e la risposta del modello. Per un giudice nel cloud è necessario `--allow-remote` e il provider può addebitare ogni richiesta.

Una risposta può trarre in inganno il giudice IA. Verifica la motivazione in **Motivo del punteggio**. Se il verdetto non è utilizzabile, la valutazione resta invariata.

Il costo del giudice è indicato separatamente da quello del test. Il nuovo test include i verdetti precedenti e i relativi addebiti. Sommando i totali delle copie conteresti più volte gli stessi addebiti.

Nel terminale: `modelshot judge SNAPSHOT --task ID --provider PROVIDER --model MODEL`.

### Punteggi per abilità

Il punteggio e la copertura di ogni abilità in un test.

**Scarto per domanda** è la differenza media tra la prova migliore e la peggiore di una domanda. Richiede più [prove](#attempts-per-task).

In **Rapido** ogni riga è una sola domanda. Non trarne conclusioni su un’abilità.

**Possibile effetto soffitto · tutti perfetti** e **Possibile effetto pavimento · tutti a zero** segnalano abilità con almeno 12 domande in cui una variazione in una delle due direzioni non sarebbe visibile.

Nel terminale: `modelshot inspect SNAPSHOT --skills`.

### Modello e configurazione

Confronta i parametri inviati al provider con i dati restituiti.

**Dati della richiesta** elenca le impostazioni del test. **Non impostate** indica quelle lasciate al provider.

**Dati della risposta** elenca il modello, la versione, il server e il numero di token comunicati dal provider. Per Ollama include il digest e la quantizzazione del file del modello. **Latenza** è misurata da Modelshot e comprende i nuovi tentativi, ma non l’attesa per un limite del provider. **Non comunicati** non significa zero né disattivato.

Nomi e versioni identici non provano che lo stesso modello abbia risposto in entrambi i test.

Nel terminale: `modelshot inspect SNAPSHOT`.

### Variazioni per categoria

Confronta ogni categoria dei due test, con la variazione, l’intervallo di confidenza e il test esatto.

Una categoria conta solo le risposte confrontabili, quindi il suo punteggio può differire da quello di ciascun test. Un punto vuoto non ha intervallo. Passa il mouse per vederne il motivo.

Usa p per **Ripetute, tutte**. Per una singola categoria usa invece il valore in **Holm**, che tiene conto dei confronti simultanei tra più categorie. La correzione non si applica ai test ripetuti nel tempo.

Nel terminale: `modelshot compare BASELINE LATEST --details`.

### Limiti di un confronto

Elenca ciò che può falsare un confronto: valutazioni mancanti, impostazioni diverse e domande del gruppo delle nuove presenti in entrambi i test.

Prima di riferire una variazione, controlla la copertura, le impostazioni diverse e le risposte cambiate. Poi [ripeti il test](#check-again) in un altro momento per vedere se persiste.

| Avviso | Significato |
| --- | --- |
| **SIMULATO** | Risposte preparate, non di un modello reale. |
| **INCOMPLETO** | Alcune risposte valutate nel test precedente ora sono prive di valutazione. |
| **Escluse** | Numero di risposte che non è stato possibile confrontare. |
| **Ordine invertito** | Il test precedente e quello più recente sono invertiti. |
| **Il secondo test non è stato creato direttamente** | Non ha ripetuto questo. Le domande coincidono comunque. |
| **I due test contengono le stesse risposte** | Uno è una copia dell’altro con valutazioni umane o rivalutata, quindi non ci sono né test né intervallo. |
| **Il giudice IA o le sue impostazioni non sono gli stessi** | Giudici diversi possono valutare in modo diverso la stessa risposta. |
| **I due test non sono stati valutati dalla stessa persona** | Persone diverse possono valutare in modo diverso la stessa risposta. |
| **Alcune domande nuove sono presenti in entrambi i test** | Il testo di una domanda nuova dell’ultimo test compare già nel test precedente. I punteggi di questo gruppo hanno solo valore descrittivo. |
| **Il numero di operazioni delle domande nuove è diverso** | La composizione delle domande nuove è cambiata. Basati sulle ripetute. |
| **I punteggi delle domande ripetute e di quelle nuove si sono allontanati ancora di più** | Il divario è cresciuto di almeno 5 punti percentuali. Da solo non mostra che il modello conoscesse già le domande. |

**Impostazioni diverse** mostra i valori di entrambi i test. **Operazioni delle domande nuove per livello di difficoltà** conta i tipi di domande nuove in ognuno.

Nel terminale: `modelshot compare BASELINE LATEST --details`. L’opzione `--method` confronta un solo metodo di valutazione.

### Esporta report

Esporta un test o un confronto in un file HTML. Per consultarlo offline, aprilo in un browser con JavaScript attivo.

| Opzione | Contenuto |
| --- | --- |
| **Dati completi** | Domande, risposte, impostazioni, costi e valutazioni umane |
| **Solo dati aggregati** | Punteggi, copertura e avvisi, senza testi né nomi |

> Un report completo contiene tutto ciò che è nel test. Controlla che non ci siano dati privati prima di condividerlo. I punteggi di un report aggregato possono comunque identificare un test.

**Includi cronologia** aggiunge i punteggi di test precedenti confrontabili. Un report non si può ripetere, quindi conserva il test.

Nel terminale: `modelshot export SNAPSHOT`, con `--redact` per il report aggregato.

### Condividi un’immagine

Crea un PNG del risultato, senza domande né risposte. Nulla viene caricato in rete.

Seleziona **Condividi**, poi **Copia immagine**, **Salva immagine…** o **Copia testo**. L’immagine mostra i punteggi, il numero di domande, il modello, le impostazioni, l’ora e, se disponibile, l’intervallo di confidenza. È sempre in inglese.

- Un risultato simulato riporta la dicitura **SIMULATED, NO REAL MODEL**.
- Il nome del tuo set di domande è nascosto, a meno che tu non selezioni **Mostra il nome del set di domande**.
- L’indirizzo del server, i costi e i nomi dei valutatori sono esclusi.

Su Linux, incolla l’immagine prima di chiudere Modelshot.

Nel terminale: `modelshot share SNAPSHOT`, con `--baseline BASELINE` per un confronto e `--copy` per gli appunti.

## Set di domande

### Pagina Set di domande

Mostra i set di domande integrati nelle varie dimensioni, la tua libreria e un esempio pubblico.

Seleziona un set di domande per vederne le domande. **Nuovo set di domande** apre l’[editor](#new-question-set), **Importa set di domande…** apre un [file](#import-a-question-set) e **Esplora il marketplace** elenca i [set di domande condivisi](#marketplace-page).

Nel terminale: `modelshot benchmark list`.

### La tua libreria

I set di domande salvati su questo computer, con una voce per versione.

Seleziona un set di domande per vederne l’anteprima, usarlo, modificarlo o esportarlo. Per rimuoverlo dalla libreria, elimina il file `.modelshot-pack` da `benchmarks`, nella [cartella dei dati](#data-folder). I test mantengono una propria copia delle domande.

Nel terminale: `modelshot benchmark list` e `modelshot benchmark add FILE`.

### Importa un set di domande

Apre un file di set di domande o una tabella di domande. Modelshot verifica il file prima di aprirlo e non esegue il codice che contiene.

| File | Risultato |
| --- | --- |
| `.modelshot-pack` | Apre un’[anteprima](#preview-a-question-set). **Aggiungi alla libreria** ne salva una copia. Limite: 4 MiB. |
| `.csv`, `.tsv`, `.txt` | [Importa le righe](#import-from-a-spreadsheet) come domande. Limite: 1 MiB. |
| `.xlsx`, `.ods`, `.numbers` | Non supportati. Salva prima la tabella come CSV. |

Se rifiuta il file, Modelshot ne indica il motivo. Il messaggio **lo SHA-256 del file di domande della community non corrisponde** indica che il file è cambiato dopo il salvataggio. Aggiorna Modelshot se compare il messaggio **questo set di domande richiede una versione più recente di Modelshot.**

Un checksum valido non mostra chi ha scritto le domande, se le risposte sono giuste né se puoi condividerle.

Nel terminale: `modelshot benchmark add FILE`.

### Esempio pubblico

30 domande di ragionamento pubblicate in BIG-Bench Extra Hard: aritmetica in più passaggi, ragionamento spaziale e ordine degli eventi.

Sono più difficili delle domande integrate. Un test usa circa 32.000-36.000 token di input. Le domande non cambiano, quindi non c’è un punteggio delle nuove.

- La valutazione segue la regola [Risposta breve (BBEH v1)](#grading). Aggiungi un [prompt di sistema](#system-prompt) come `End your reply with one line in this form: The answer is: …` e mantienilo in tutti i test.
- I modelli possono aver visto queste domande durante l’addestramento. La selezione è piccola e non ufficiale, quindi i punteggi non sono confrontabili con quelli pubblicati.

Licenza: [CC BY 4.0](https://creativecommons.org/licenses/by/4.0/). Le domande spaziali includono testo di [SpatialEvalLLM](https://github.com/runopti/SpatialEvalLLM), Copyright (c) 2024 Yutaro Yamada, con [licenza MIT](https://github.com/runopti/SpatialEvalLLM/blob/main/LICENSE). Conserva entrambi gli avvisi se condividi le domande.

Nel terminale: `modelshot snapshot --pack example`.

### Anteprima di un set di domande

Mostra le domande, le risposte attese, i metodi di valutazione e i riconoscimenti. Non viene inviato nulla.

**Usa in un nuovo test** sceglie il set di domande per un test e **Modifica** ne apre una copia nell’[editor](#question-set-editor). **Fonte e verifica** mostra l’origine e il checksum.

Per porre solo alcune domande, seleziona **Modifica**, deseleziona le altre e seleziona **Salva nuova versione**.

Nel terminale: `modelshot benchmark show NAME --questions`.

### Esporta un set di domande

Salva un set di domande come file da usare su un altro computer. Nulla viene caricato in rete.

Apri l’anteprima e seleziona **Condividi una copia** › **Esporta set di domande…**. L’altra persona seleziona **Importa set di domande…**.

> Il file contiene tutte le domande e le risposte attese come testo non cifrato. Controlla che non ci siano dati privati. Le domande che diventano pubbliche possono finire nei dati di addestramento dei modelli.

Nel terminale: `modelshot benchmark export NAME --out FILE`.

## Marketplace

### Pagina Marketplace

Elenca i set di domande condivisi da altre persone. Consultarli e scaricarli è gratuito e non richiede un account.

Seleziona una riga per i dettagli. **Download** mostra il grafico degli ultimi 30 giorni. La media compare dopo almeno cinque valutazioni. Né il numero di download né la media garantiscono che le risposte siano corrette.

> Il server `api.modelshot.dev` riceve il tuo indirizzo di rete e le richieste di elenchi e file. Conta i download al giorno senza registrare chi li ha fatti. Non vengono inviati chiavi API, test né set di domande tuoi.

L’elenco viene conservato per l’uso offline e ricaricato quando ha più di un giorno. **Aggiorna** lo ricarica subito. Finché non apri questa pagina non viene richiesto nulla.

Per usare un altro elenco, imposta `MODELSHOT_MARKETPLACE` su una cartella o su un indirizzo `https` prima di avviare Modelshot. Vedi [Comandi per il marketplace](#marketplace-commands).

Nel terminale: `modelshot marketplace list`.

### Cerca un set di domande condiviso

Filtra l’elenco per testo, lingua e argomento, su questo computer.

La ricerca comprende titolo, descrizione, autore, argomenti e abilità, ma non le domande. Tutte le parole devono coincidere e gli accenti non contano. L’elenco si può ordinare per data, download o valutazione.

Nel terminale: `modelshot marketplace list --search WORDS`, con `--topic NAME`, `--language en` o `--sort recent-downloads`.

### Dettagli del set di domande

L’autore, la licenza, le abilità e una domanda di esempio di un set di domande condiviso.

- **Autore** è il nome indicato da chi pubblica. **Pubblicato da** è l’account GitHub.
- **Vedi tutte le domande** mostra le domande con le risposte attese. Leggile prima di fidarti di un punteggio.
- **Autore precedente** indica l’origine di un set di domande adattato, la cui licenza resta valida.

Nel terminale: `modelshot marketplace show NAME`.

### Scarica un set di domande condiviso

Confronta il file con l’elenco e lo salva nella tua libreria.

Seleziona **Scarica** e poi **Usa in un nuovo test**. Da quel momento il set di domande funziona anche offline. Una nuova versione viene salvata accanto alla precedente. Si possono confrontare solo test della stessa versione.

Se il file non corrisponde all’elenco, non viene salvato nulla. Seleziona **Aggiorna** e riprova. Se continua a non corrispondere, [segnala il set di domande](#report-a-shared-question-set).

Nel terminale: `modelshot marketplace get NAME`.

## Pubblica e valuta set di domande

### Accedi al marketplace

Accedi con GitHub per pubblicare e valutare set di domande. Modelshot non ha mai accesso alla tua password.

1. Seleziona **Marketplace** › **Accedi** › **Continua con GitHub**.
2. Seleziona **Copia il codice e apri GitHub** e incolla il codice su `https://github.com/login/device`.
3. Approva **Modelshot Marketplace** e torna all’app.

> Inserisci solo un codice che hai richiesto tu. Se inserisci un codice richiesto da un’altra persona, le consenti di accedere a tuo nome.

Il marketplace riceve il tuo nome GitHub, il numero dell’account e la data di creazione. L’app e il terminale condividono la sessione, che dura 90 giorni. **Disconnetti ovunque** termina tutte le sessioni.

Nel terminale: `modelshot marketplace login` e `modelshot marketplace logout`.

### Account del marketplace

Mostra lo stato dei set di domande che hai pubblicato, delle tue valutazioni e delle segnalazioni che hai inviato a tuo nome.

- **Ritira…** impedisce nuovi download di una versione. Le copie già scaricate restano e il numero di versione non si può riutilizzare.
- **Elimina il tuo account** rimuove definitivamente il tuo nome, le valutazioni e i set di domande pubblicati. I nomi di quelli che sono stati pubblici restano riservati. I file su questo computer non cambiano.

Nel terminale: `modelshot marketplace account`, `modelshot marketplace withdraw NAME VERSION` e `modelshot marketplace delete-account`.

### Pubblica set di domande

Rende pubblico un set di domande, con tutte le domande e le risposte attese. Viene caricato solo quando selezioni il pulsante per pubblicare.

> Rimuovi prima i dati personali e riservati. Ritirare una versione non rimuove le copie scaricate da altri.

1. Salva il set di domande nella [tua libreria](#your-library).
2. Apri l’anteprima e seleziona **Condividi una copia** › **Pubblica nel marketplace…**.
3. Compila titolo, descrizione, argomenti e licenza, e seleziona le due caselle.
4. Seleziona **Pubblica**.

| Licenza | Condizioni |
| --- | --- |
| `CC-BY-4.0` | Attribuzione. È la scelta predefinita. |
| `CC0-1.0` | Nessuna. |
| `CC-BY-SA-4.0` | Attribuzione e stessa licenza per gli adattamenti. |
| `MIT` | Conservare l’avviso di copyright e di licenza. |
| `Apache-2.0` | Conservare gli avvisi. Include una concessione sui brevetti. |

Pubblica solo ciò che hai il diritto di condividere. Gli autori e le condizioni precedenti restano nel file.

Le tue prime versioni attendono l’approvazione di un moderatore. Una versione pubblicata non si può modificare. Per correggerla, pubblica una versione con un numero più alto. Limiti: 1 MB per file, 10 MB per account e 10 versioni al giorno.

Nel terminale: `modelshot marketplace prepare` crea il file e `modelshot marketplace publish` lo carica.

### Valuta un set di domande condiviso

Assegna da una a cinque stelle e, se vuoi, aggiungi un commento. La valutazione e il commento sono pubblici e riportano il tuo nome GitHub.

Il tuo account GitHub deve avere almeno 30 giorni e non puoi valutare il tuo lavoro. La valutazione si può modificare o eliminare in seguito. Le nuove valutazioni possono comparire dopo una decina di minuti.

Nel terminale: `modelshot marketplace rate`, `modelshot marketplace unrate` e `modelshot marketplace ratings`.

### Segnala un set di domande condiviso

Avvisa i moderatori di risposte sbagliate, lavoro copiato, dati privati o contenuti dannosi. Non serve un account.

Seleziona **Segnala un problema**, scegli un motivo e indica la domanda. Chi ha pubblicato non vede chi ha inviato la segnalazione. Se hai effettuato l’accesso, deseleziona **Inviala con il mio nome GitHub** per non indicare il tuo nome. Le segnalazioni senza nome non si possono eliminare in seguito.

Nel terminale: `modelshot marketplace report` e `modelshot marketplace unreport`.

### Pagina Moderazione

Serve ad approvare i nuovi set di domande e a gestire le segnalazioni. È riservata ai moderatori.

- **In attesa di approvazione**: leggi tutte le domande per attivare **Approva**. L’approvazione vale solo per il file che hai letto.
- **Segnalazioni**: **Nascondilo…** rimuove la versione e chiude le sue segnalazioni. **Chiudi segnalazioni** la lascia pubblica.
- **Chiudi account…** nasconde tutto ciò che l’account ha pubblicato e lo blocca.

> Queste decisioni non si possono annullare. La persona interessata vede il motivo che scrivi.

Nel terminale: `modelshot marketplace moderate`.

## Scrivi un set di domande

### Nuovo set di domande

Apre l’editor per domande con altri tipi di risposta. Per le risposte brevi basta il secondo passo di un test.

La scelta stabilisce come viene valutata la prima domanda. Ogni domanda si può cambiare dopo.

| Opzione | Per |
| --- | --- |
| **Risposte brevi** | Parole, numeri o scelte, come `Paris`, `85` o `B` |
| **Risposte a testo libero** | Testo libero valutato da una persona o da un giudice IA |
| **Risposte JSON** | Più valori in una volta |

**Incolla domande da un foglio di calcolo** importa una [tabella](#import-from-a-spreadsheet). **Modifica un esempio** apre tre domande già pronte.

Nel terminale: `modelshot benchmark new --out quiz.json`.

### Editor dei set di domande

Permette di scrivere e modificare domande su questo computer. Un set di domande ne contiene al massimo 50.

1. Inserisci un **Nome** con lettere dalla A alla Z, cifre, trattini, trattini bassi o punti.
2. Scrivi ogni [domanda con la risposta](#question-and-answer) e scegli un [metodo di valutazione](#grading-method).
3. Controlla risposte di esempio in [Prova una risposta](#test-an-answer).
4. Seleziona [Salva set di domande](#save-a-question-set).

Perché il [test esatto](#interpreting-score-changes) possa raggiungere la soglia servono almeno sei domande ripetute confrontabili. Per l’intervallo ne servono almeno 12. Questi minimi da soli non bastano.

Puoi cambiare pagina senza perdere la bozza. Per conservarla, salvala. Le domande deselezionate non rientrano nella versione salvata.

Nel terminale: `modelshot benchmark edit NAME --out quiz.json`, poi `modelshot benchmark save quiz.json`.

### Domanda e risposta

Il testo inviato al modello e la risposta usata per la valutazione.

Il modello vede solo la domanda e il [prompt di sistema](#system-prompt). Inserisci tutti i dati, l’unità, l’arrotondamento e la forma della risposta.

| Incompleta | Completa |
| --- | --- |
| `When does the parcel arrive?` | `A parcel leaves on Friday and arrives 3 working days later. Do not count the day it leaves. On which weekday does it arrive?` |

**Spiegazione (facoltativa)** compare nei risultati sotto la risposta attesa.

> Chiunque abbia il set di domande, un test o un report completo può leggere le risposte e le spiegazioni.

Limiti: 96 KiB per domanda, 8 KiB per risposta e 4 KiB per spiegazione.

Nel terminale: i campi `question`, `answer` ed `explanation` del foglio. Vedi [Comandi per i benchmark](#benchmark-commands).

### Metodo di valutazione

Scegli un metodo di valutazione per ogni domanda. Prima di calcolare la media, Modelshot divide i punti ottenuti in ogni domanda per il massimo previsto.

Con **Risposta breve**, Modelshot estrae la risposta finale e la confronta con quella attesa. Riconosce `The answer is: 42`, `Answer: 42`, `\boxed{42}` e formule equivalenti in spagnolo, francese, tedesco, portoghese e italiano. Senza queste indicazioni, scrivi la risposta da sola nella prima o nell’ultima riga oppure riprendi le parole della domanda, come in `The capital of France is Paris.`

| Attesa | Risposta | Vale? |
| --- | --- | --- |
| `Paris` | `It lies on the Seine. The answer is: paris.` | Sì |
| `Paris` | `The answer is: Paris, France` | No, una parola in più |
| `Velázquez` | `The answer is: Velazquez` | No, manca l’accento |
| `42` | `The answer is: 42 or 43` | No, due risposte |
| `42` | `The answer is: 42. No, wait: 41` | No, è stata ritirata |
| `1000` | `The answer is: 1,000` | Sì |
| `0.25` | `The answer is: 1/4` | Sì, stesso valore |
| `85` | `The answer is: $85` | Sì, a meno che la domanda usi un’altra valuta |
| `08:30` | `The answer is: 8:30 AM` | Sì |
| `85 minutes` | `85` | No, a meno che la domanda non indichi l’unità |
| `85 minutes` | `1 hour 25 minutes` | Sì, a meno che la domanda non chieda i minuti |
| `B` per `A) Shark B) Dolphin` | `Dolphin` | Sì |
| `B` per `A) Shark B) Dolphin` | `A) Dolphin` | No, la lettera non corrisponde al testo |
| `Yes` per `What does print("Yes") show?` | `yes` | No, qui conta la maiuscola |
| `1/3` | `0.33` | No, valore arrotondato |
| `3.10` come versione | `3.1` | No |

Per le risposte brevi, di norma Modelshot ignora le differenze tra maiuscole e minuscole, il grassetto e il punto finale. La domanda può imporre un formato come `YYYY-MM-DD`. Nella risposta attesa ometti il separatore delle migliaia e usa il punto decimale. Nella risposta del modello, `1,234` può corrispondere sia a `1234` sia a `1.234`.

**Chiedi al modello di finire con “The answer is: …”** aggiunge questa istruzione alla domanda, in inglese. Deselezionala se la domanda indica già come concludere.

Con **Testo identico** devono coincidere tutti i caratteri, compresi spazi e interruzioni di riga. Chiedi al modello di restituire il testo esatto senza commenti.

Con **Campi JSON**, la risposta deve contenere un solo oggetto JSON, senza testo aggiuntivo né delimitatori di blocco di codice. Definisci da 1 a 12 chiavi. Se le chiavi corrispondono esattamente, in qualsiasi ordine, la risposta ottiene un punto. Ogni valore corretto vale un punto, anche se manca una chiave o ce n’è una in più. `135`, `135.0` e `"135"` sono valori distinti.

Per **Testo libero**, definisci da 1 a 12 criteri a cui si possa rispondere con un sì o un no, come `Names the two causes`. La risposta rimane senza voto finché una [persona](#review-an-answer) o un [giudice IA](#ai-judge) non applica i criteri.

Nel terminale: il campo `rule` del foglio, con `short`, `exact`, `json` o `written`.

### Prova una risposta

Valuta una risposta di esempio con la regola della domanda. L’esempio non viene inviato né salvato.

Prova più formulazioni della risposta corretta e alcune risposte errate ma plausibili. Se una risposta corretta viene rifiutata, precisa la domanda o cambia il [metodo di valutazione](#grading-method).

Non è disponibile per **Testo libero**. Per una domanda con varianti, verifica la **Variante 1**.

Nel terminale: `modelshot benchmark try FILE --question 3 --answer TEXT`.

### Argomento, livello e ID

Etichette che raggruppano le domande nei risultati. Non vengono inviate al modello e non influiscono sulla valutazione.

| Campo | Uso | Predefinito |
| --- | --- | --- |
| **Argomento** | Raggruppa i punteggi per materia | `general` |
| **Abilità** | Suddivide un argomento | `general` |
| **Livello** | La tua stima: 1 facile, 2 medio, 3 difficile | 2 |
| **ID** | Identifica la domanda in file e comandi | `question-1` |

Nel terminale: i campi `topic`, `skill`, `level` e `id` del foglio.

### Importa da foglio di calcolo

Importa da una tabella le domande e le relative risposte, disposte in due colonne consecutive.

1. Seleziona **Incolla da foglio di calcolo** e incolla entrambe le colonne, oppure seleziona **Scegli file CSV…**.
2. Controlla l’anteprima e seleziona **Aggiungi**.

La terza colonna viene salvata come spiegazione, qualunque sia l’intestazione. Non viene inviata al modello, quindi le opzioni di risposta devono far parte della domanda.

- I file di Excel, Numbers e OpenDocument vanno prima salvati come CSV in UTF-8.
- Le intestazioni come `Question` e `Answer`, o `Pregunta` e `Respuesta`, vengono riconosciute. Una colonna con i numeri di riga viene ignorata.
- Racchiudi una cella tra virgolette doppie se contiene un separatore o un’interruzione di riga.
- Le righe senza domanda o senza risposta vengono saltate e contate.

Per **Testo libero** la seconda colonna contiene i criteri. Per **Campi JSON** contiene l’oggetto JSON.

Nel terminale: `modelshot benchmark new --from FILE`.

### Varianti delle domande

Più varianti di ogni domanda, perché un nuovo test possa porre anche domande nuove.

Attivale in **Altre opzioni** › **Scrivi più varianti di ogni domanda**. L’opzione vale per tutto il set di domande. Una variante si ripete a ogni test e un’altra cambia e conta come [nuova](#fresh-score), quindi ogni test invia il doppio delle richieste.

Scrivi da 3 a 128 varianti di pari difficoltà, cambiando solo i dati. Con tre, le due nuove si alternano.

Nel terminale: `modelshot benchmark new --rotating --out quiz.json`.

### Versione e riconoscimenti

Il numero di versione e l’autore, la fonte, la licenza e il metodo di selezione del set di domande.

Ogni modifica salvata richiede una nuova **Versione**, e l’editor propone la successiva. I test di versioni diverse non si possono confrontare, anche se sono cambiati solo i riconoscimenti.

Compila i riconoscimenti prima di condividere il set di domande. Se hai adattato domande altrui, indica l’autore originale e verifica che la licenza lo consenta.

Nel terminale: i campi `version`, `author`, `source`, `license` e `selection` del foglio.

### Salva un set di domande

Verifica la bozza e la salva nella tua libreria come nuova versione.

Se manca qualcosa, l’editor evidenzia il campo da compilare. Seleziona **Vai al problema** per raggiungerlo. Le versioni salvate non vengono mai sovrascritte.

- **La virgola può indicare le migliaia o i decimali. Scrivi il numero senza virgola, oppure con un punto per i decimali.** Scrivi `1234` o `1.234` anziché `1,234`.
- **Non è possibile controllarla come risposta breve.** Usa una sola riga o cambia il [metodo di valutazione](#grading-method).
- **Un set di domande contiene al massimo 50 domande. Rimuovine alcune.** Dividilo in più set.

Modelshot verifica la forma, non se le tue risposte sono giuste. Correggile prima di iniziare una serie, perché una nuova versione ne inizia un’altra.

Nel terminale: `modelshot benchmark check FILE` e `modelshot benchmark save FILE`.

## Impostazioni e strumenti

### Pagina Impostazioni

Lingua, aspetto e avvio dell’app. Le modifiche hanno effetto subito e non influiscono su test né richieste.

Le impostazioni di un test si trovano in [Nuovo test](#new-check). Per conservarle usa [Ricorda scelte](#save-defaults).

Nel terminale: `modelshot config` contiene i valori predefiniti di un test. Le impostazioni di questa pagina valgono solo per l’app.

### Lingua

La lingua dell’app e della guida. La lingua predefinita è l’inglese, qualunque sia quella del sistema.

Domande e risposte restano nella lingua in cui sono state scritte. I file salvati, i report e il terminale usano l’inglese. Le domande inviate a un modello non cambiano con questa impostazione.

### Dimensione testo

Ingrandisce o riduce testo e controlli, dall’80% al 200%. Il valore predefinito è 110%.

Usa Ctrl con `+`, `-` o la rotellina del mouse, e Ctrl+`0` per ripristinare. **Automatica** sceglie una dimensione in base all’altezza dello schermo.

### Tema

Tema chiaro, tema scuro o quello del sistema. Su Linux quest’ultima opzione usa sempre i colori chiari.

### Navigazione

Mostra le pagine in un menu in alto o in una barra laterale sempre visibile. Il valore predefinito è il menu.

La barra laterale elenca anche gli ultimi test e contiene il menu **Strumenti**.

### Barra laterale

Mostra i nomi accanto alle icone, se c’è spazio, o solo le icone. Ctrl+B passa dall’uno all’altro e attiva la barra laterale se è in uso il menu.

La barra laterale appare se la [navigazione](#navigation) è impostata su **Barra laterale**. Se i nomi non tornano, allarga la finestra, riduci la [dimensione del testo](#text-size) o chiudi la guida.

### Riduci movimento

Attiva questa opzione per disabilitare le animazioni. Per impostazione predefinita le animazioni sono attive, indipendentemente dalle preferenze di sistema.

### Pagina di avvio

La pagina che si apre all’avvio di Modelshot. Per impostazione predefinita è quella dei tuoi modelli.

### Ripristina dimensioni finestra

Apre la finestra con l’ultima dimensione usata. Se è disattivata, l’app usa una dimensione predefinita per lo schermo.

### Ripristina predefinite

Ripristina in una volta tutte le impostazioni di questa pagina, senza chiedere conferma.

Il ripristino non modifica test, set di domande, chiavi, la scelta del test precedente, modelli e profili salvati né i valori predefiniti dei test.

Nel terminale: `modelshot config --reset` ripristina invece i valori predefiniti di un test.

### Menu Strumenti

Un menu della barra laterale che apre file, avvia il tour e l’esempio offline, ricostruisce l’indice e mostra la versione e la licenza.

Senza la barra laterale, le stesse azioni si trovano nel [menu](#menu), in [Tutti i test](#all-checks) e nella [pagina Impostazioni](#settings-page).

**Vedi un esempio** confronta due test simulati. Vengono salvati in `examples`, nella [cartella dei dati](#data-folder), e si possono eliminare.

Nel terminale: `modelshot demo`, `modelshot history --rebuild` e `modelshot --version`.

### Scorciatoie da tastiera

Le scorciatoie seguono il carattere prodotto dal tasto, quindi funzionano con qualsiasi layout di tastiera. Nessuna avvia un test.

| Azione | Tasti |
| --- | --- |
| Nuovo test | Ctrl+N |
| Cerca | Ctrl+K o Ctrl+F |
| I tuoi modelli, Tutti i test, Set di domande, Pianificazione, Marketplace | da Ctrl+1 a Ctrl+5 |
| Apri un file | Ctrl+O |
| Impostazioni | Ctrl+, |
| Indietro e avanti | Alt+Sinistra e Alt+Destra |
| Schede di un risultato | da 1 a 4 |
| Risposta successiva e precedente | Freccia giù o J, Freccia su o K |
| Barra laterale | Ctrl+B |
| Dimensione del testo | Ctrl+`+`, Ctrl+`-` e Ctrl+`0` |
| Guida del controllo attivo | F1 |
| Elenco delle scorciatoie | Ctrl+/ |

Su macOS usa Command, anche per tornare indietro e andare avanti. Se il layout non ha un tasto per `/`, scrivi il carattere come di consueto: su una tastiera italiana l’ultima scorciatoia è Ctrl+Maiusc+7.

### Ricostruisci indice

Rilegge tutti i file dei test e ricostruisce l’elenco. I file non vengono modificati.

Usalo se manca un test nell’elenco o se l’app mostra **Indice non disponibile. Lettura diretta dei file locali.** Compaiono solo i file `.modelshot` che si trovano direttamente in `snapshots`.

Nel terminale: `modelshot history --rebuild`.

## File e privacy

### Cartella dei dati

Modelshot salva in questa cartella i test, i set di domande e le impostazioni. La cartella rimane anche dopo la disinstallazione.

| Sistema | Posizione |
| --- | --- |
| Windows | `%LOCALAPPDATA%\Modelshot\data` |
| macOS | `~/Library/Application Support/io.github.occarjlg6.Modelshot` |
| Linux | `~/.local/share/modelshot`, o in `XDG_DATA_HOME` |

| Nome | Contenuto |
| --- | --- |
| `snapshots` | Un file per test |
| `benchmarks` | La tua libreria |
| `exports` | Report, immagini e fogli risposte |
| `examples`, `recovered` | Esempi simulati e file di test recuperati |
| `marketplace` | Copia locale dell’elenco e dati della sessione |
| `preferences.json`, `saved.json`, `interface.json` | Valori predefiniti, modelli e profili salvati, impostazioni dell’app |
| `history.sqlite3` | Indice dell’elenco, che si può ricostruire |

Per usare un’altra cartella, imposta `MODELSHOT_HOME` su un percorso completo prima di avviare l’app o un comando:

```sh
export MODELSHOT_HOME="$HOME/modelshot-work"
modelshot-desktop
```

In PowerShell usa `$env:MODELSHOT_HOME = "$HOME\modelshot-work"`.

Nel terminale: `modelshot paths`.

### Backup e spostamento dei dati

Copia la cartella dei dati con Modelshot chiuso. Non esiste un backup automatico.

Per passare a un altro computer, installa la stessa versione o una più recente, avviala una volta, chiudila e copia i file nella sua cartella dei dati.

- Non copiare `marketplace`, che contiene il file di sessione con cui si accede al tuo account. Escludi anche `history.sqlite3`, che viene ricostruito.
- Le chiavi API salvate si trovano nell’archivio delle password del sistema. Inseriscile di nuovo sull’altro computer.
- Tieni la cartella su un disco locale. Alcune unità di rete non supportano il blocco dei file necessario per eseguire il test.

> I file non sono cifrati. Chi può leggere la copia può leggere le domande e le risposte.

Nel terminale: `modelshot verify FILE` verifica un test copiato.

### Informazioni private

Modelshot non raccoglie dati di utilizzo. I tuoi dati restano su questo computer, tranne che per le connessioni elencate qui.

| Azione | Che cosa viene inviato |
| --- | --- |
| Test nel cloud | Il provider riceve domande, prompt di sistema, impostazioni e chiave API. |
| Verifica del costo su OpenRouter | Se la risposta contiene l’ID della richiesta ma non il costo, Modelshot invia l’ID e la chiave API a OpenRouter. |
| Server locale | Domande, prompt di sistema e impostazioni. Il server può inoltrarli. |
| **Carica modelli** | Una richiesta dell’elenco, con la chiave di un provider nel cloud |
| [Giudice IA](#ai-judge) | Domanda, risposta attesa, criteri e risposta, al provider del giudice |
| **Marketplace** | Richieste di elenchi e file, e ciò che pubblichi, valuti o segnali |

Test, report e set di domande sono file non cifrati. Un test contiene le domande, le risposte, il prompt di sistema, le impostazioni e i costi. Solo un [report aggregato](#export-a-report) li omette.

Modelshot non salva e non invia testi in cui riconosce una delle tue chiavi API, e scarta le risposte che ne contengono una. Riconosce solo chiavi complete, quindi revoca qualsiasi chiave che possa essere stata esposta.

Segnala le vulnerabilità in privato dalla [pagina sulla sicurezza](https://github.com/occarjlg6/modelshot/security).

### Preferenze danneggiate

Se un file di impostazioni non è leggibile, Modelshot lo conserva e si avvia con i valori predefiniti. I test non cambiano.

Per `preferences.json`, seleziona **Conserva il vecchio file e ripristina le predefinite**. Per `saved.json`, seleziona **Dettagli** › **Conserva il vecchio file e ricomincia**. Il vecchio file viene spostato in una cartella dentro la [cartella dei dati](#data-folder), dove puoi aprirlo con un editor di testo. Un `interface.json` danneggiato viene sostituito senza avviso.

Nel terminale: `modelshot config --reset` e `modelshot saved reset`.

## Riga di comando

### Uso della riga di comando

Il comando modelshot pone le stesse domande e legge gli stessi file dell’app. Non richiede un ambiente grafico.

Usa le parole dei file: uno `snapshot` è un test, un `benchmark` è un set di domande e la `baseline` è il test precedente.

```sh
modelshot demo
modelshot snapshot --model mock:perfect --seed 42
modelshot history
```

`modelshot COMMAND --help` spiega ogni opzione di un comando. Lo stesso testo si trova nel [riferimento dei comandi](https://modelshot.dev/docs/command-line/reference/), in inglese.

**Nomi dei test.** Per `SNAPSHOT`, indica un percorso, un prefisso univoco dell’ID di almeno quattro caratteri, `latest` o `baseline`. Un file con lo stesso nome nella directory corrente ha la precedenza.

**Permesso.** I provider nel cloud richiedono `--allow-remote`. I comandi non chiedono conferma. Usa `--dry-run` per vedere prima le richieste.

**File.** I file esistenti non vengono mai sovrascritti. Senza `--out`, i test vengono salvati nella [cartella dei dati](#data-folder).

**Codici di uscita**

| Codice | Significato |
| --- | --- |
| 0 | Riuscito. Un test riesce se almeno una risposta è completa. |
| 1 | Errore nel comando o in una verifica richiesta. |
| 2 | Argomenti non validi. |
| 130 | Arrestato con Ctrl+C, o è stato chiuso il programma che leggeva l’output. |

I risultati vanno sullo standard output, gli errori e l’avanzamento sullo standard error.

**Variabili d’ambiente**

| Variabile | Uso |
| --- | --- |
| `MODELSHOT_HOME` | Percorso completo della [cartella dei dati](#data-folder) |
| `MODELSHOT_MARKETPLACE` | Cartella o indirizzo `https` di un altro [marketplace](#marketplace-page) |
| `ANTHROPIC_API_KEY`, `OPENAI_API_KEY`, `GEMINI_API_KEY`, `OPENROUTER_API_KEY` | [Chiavi API](#api-key) |

### Comandi di configurazione

Preparano la cartella dei dati, impostano i valori predefiniti dei nuovi test e mostrano la guida.

| Comando | Uso |
| --- | --- |
| `init` | Crea la cartella dei dati e ne mostra il percorso |
| `paths` | Mostra dove si trovano i file. `--only snapshots` mostra un solo percorso. |
| `config` | Mostra o modifica i [valori predefiniti](#save-defaults). `--reset` li ripristina. |
| `demo` | Crea e confronta due test simulati |
| `manual` | Mostra una sezione, cerca nella guida o la salva con `--out FILE.pdf` |

```sh
modelshot config --provider ollama --model llama3.2
modelshot manual output token cap
```

### Comandi per testare e ripetere

Testa un modello una volta, ripeti un test o ripetilo in modo pianificato.

| Comando | Uso |
| --- | --- |
| `snapshot` | Pone le domande e salva le risposte |
| `recheck SNAPSHOT` | Le pone di nuovo e mostra il confronto |
| `watch SNAPSHOT` | Le ripete a intervalli finché il terminale è aperto |
| `prepare` | Crea un foglio risposte per l’[importazione manuale](#manual-import) |
| `import` | Valuta un foglio compilato |

```sh
modelshot snapshot --provider openai --model MODEL_ID --dry-run
modelshot recheck latest --model mock:regressed
modelshot watch latest --every 6h --runs 7
```

> `--allow-remote` permette di inviare le domande a un provider nel cloud, che può addebitarle. Per `watch` vale per tutti i test.

`recheck` e `watch` ereditano le impostazioni e i limiti del test. `--unset NAME` rimuove l’impostazione o il limite indicato. Quando cambi provider, indica anche `--model`. Il prompt di sistema viene scartato, a meno che tu non aggiunga `--keep-system-prompt`.

`watch` richiede `--runs` con un provider nel cloud. Il comando termina dopo l’ultimo test, quando si raggiunge `--stop-at` o quando un test non riesce.

`prepare --baseline SNAPSHOT` ripropone le domande ripetute di un test. Conserva il file `.private.json` nella stessa cartella del foglio.

### Comandi di lettura

Mostrano, confrontano, cercano e verificano test. Funzionano offline e non modificano nulla.

| Comando | Uso |
| --- | --- |
| `inspect SNAPSHOT` | Impostazioni, punteggi e risposte |
| `compare BASELINE LATEST` | Che cosa è cambiato, con il test esatto |
| `find` | Cerca in domande e risposte |
| `verify` | Verifica il checksum, le domande e le valutazioni automatiche |

```sh
modelshot inspect latest --only below --list
modelshot inspect latest --task replay-001 --text
modelshot compare baseline latest --details
```

Per i test nel formato attuale, `compare --fail-on-regression` restituisce 1 se il [test esatto](#interpreting-score-changes) rileva un calo: p è minore o uguale a 0,05 e le risposte passate da giuste a sbagliate sono più di quelle cambiate al contrario. Restituisce 1 anche se il test non è possibile: più prove per domanda, meno di sei domande ripetute confrontabili, lo stesso test due volte o una copia rivalutata. Un punteggio più basso non basta. Senza questa opzione, un confronto riuscito restituisce 0 anche se il punteggio scende.

`--threshold` segnala le variazioni di punteggio che raggiungono questa dimensione. Non influisce sul test esatto né sul codice di uscita. Il valore predefinito è 0.05, cioè 5 punti percentuali.

### Comandi per la valutazione

Rivalutano le risposte salvate tramite regole automatiche, valutazione umana o giudice IA. Il risultato è un nuovo test.

| Comando | Uso |
| --- | --- |
| `regrade` | Applica di nuovo le regole automatiche, offline |
| `review SNAPSHOT` | Elenca le risposte in attesa di valutazione umana e permette di esaminarle e valutarle |
| `judge` | Invia una risposta a testo libero a un [giudice IA](#ai-judge) |

```sh
modelshot review latest --task replay-007 --reviewer "Ana" \
    --mark "pass:Explains R1 correctly." \
    --mark "pass:Explains the hold under R2." \
    --mark "fail:Leaves out the limit in R3."
```

Indica un `--mark` per criterio, nell’ordine. `--verdict FILE` li legge da un file JSON.

> `judge` invia la domanda, la risposta attesa, i criteri e la risposta del modello. Per un giudice nel cloud è necessario `--allow-remote` e il provider può addebitare la richiesta.

Se il verdetto del giudice non è utilizzabile, la sua risposta viene salvata, la valutazione non cambia e il codice di uscita è 1.

### Comandi per esportazione e cronologia

Creano report e immagini, elencano i test e recuperano i test interrotti.

| Comando | Uso |
| --- | --- |
| `export SNAPSHOT` | Crea un [report](#export-a-report) HTML o JSON. `--redact` omette testi e nomi. |
| `share SNAPSHOT` | Crea un’[immagine](#share-an-image). `--copy` la copia negli appunti. |
| `history` | Elenca i test. `--json` mostra ID e percorsi completi. |
| `delete MODEL` | Elenca i test di un [modello](#delete-a-model). `--yes` li elimina. |
| `baseline` | Sceglie il [test precedente](#earlier-check) |
| `trend` | Mostra l’andamento del punteggio di una serie |
| `recover` | Salva le risposte di un’[test interrotto](#interrupted-damaged-and-duplicate-files), senza inviare nulla |

```sh
modelshot history --since 7d --model llama3.2
modelshot export latest --baseline baseline --out report.html
modelshot share latest --baseline baseline --copy
```

`trend` richiede almeno tre test per descrivere un andamento. Indica la pendenza per test, il salto più grande e il calo più grande da un massimo precedente, in punti percentuali. Queste statistiche descrittive non costituiscono un test di ipotesi.

### Comandi per i benchmark

Creano, verificano e conservano set di domande. Funzionano tutti offline.

| Comando | Uso |
| --- | --- |
| `benchmark list` | Elenca la libreria, le dimensioni integrate e l’esempio pubblico |
| `benchmark show NAME` | Descrive un set di domande. `--questions` mostra le domande. |
| `benchmark new` | Crea un foglio, o importa una tabella con `--from FILE` |
| `benchmark edit NAME` | Inizia una nuova versione |
| `benchmark check FILE` | Elenca ciò che manca |
| `benchmark try FILE` | Valuta una risposta di esempio |
| `benchmark save FILE` | Salva un foglio nella libreria |
| `benchmark add FILE` | Aggiunge alla libreria un set di domande già pronto |
| `benchmark export NAME` | Crea una copia da condividere |

```sh
modelshot benchmark new --example --out quiz.json
modelshot benchmark check quiz.json
modelshot benchmark try quiz.json --question 1 --answer 85
modelshot benchmark save quiz.json
modelshot snapshot --model mock:perfect --pack Everyday-questions
```

Ogni voce del foglio JSON richiede `question` e `answer`. Con `"rule": "written"` indica `criteria` al posto della risposta. Puoi aggiungere una risposta di riferimento. Se la domanda ha più versioni, inserisci `question`, `answer` e l’eventuale `explanation` in ogni elemento di `versions`. I campi `topic`, `skill`, `level` e `id` sono facoltativi.

`NAME` indica la versione più recente. Per un’altra scrivi `Quiz@2`.

### Comandi per il marketplace

Servono a trovare, scaricare, pubblicare e valutare set di domande condivisi, o a tenere un elenco per un team.

| Comando | Uso |
| --- | --- |
| `marketplace list`, `show`, `get` | Consultare l’elenco, leggere i dettagli e [scaricare](#download-a-shared-question-set). Non serve un account. |
| `marketplace login`, `logout`, `account` | [Accedere](#sign-in-to-a-marketplace), disconnettersi e vedere il proprio account |
| `marketplace prepare`, `publish`, `withdraw` | [Pubblicare](#publish-a-question-set) una versione o ritirarla |
| `marketplace ratings`, `rate`, `unrate` | Leggere, inviare ed eliminare [valutazioni](#rate-a-shared-question-set) |
| `marketplace report`, `unreport` | Inviare ed eliminare una [segnalazione](#report-a-shared-question-set) |
| `marketplace delete-account` | Elimina l’account e tutto ciò che ha pubblicato |
| `marketplace accept`, `index` | Gestiscono un elenco in una cartella |
| `marketplace moderate` | Per i moderatori: `list`, `read`, `approve`, `hide`, `ratings`, `hide-rating`, `close-reports` e `close-account` |

Per pubblicare, prepara un file e poi caricalo. Il primo `publish` mostra l’indirizzo e la data dei termini e non invia nulla. Ripetilo con `--accept-terms DATE` per accettarli e pubblicare.

```sh
modelshot marketplace prepare my-quiz \
    --title "Dates and calendars" \
    --summary "Counts days and compares time zones." \
    --author "Ana" --topics "dates, planning" --out dates.json
modelshot marketplace publish dates.json
```

> `moderate hide` e `moderate hide-rating` hanno effetto immediato e non si possono annullare. `withdraw`, `delete-account` e `moderate close-account` mostrano solo che cosa farebbero finché non aggiungi `--yes`.

**Un elenco per un team.** Un marketplace può essere una cartella su un’unità condivisa o su un server web. Aggiungi i file preparati e imposta `MODELSHOT_MARKETPLACE` sul percorso o sull’indirizzo `https` in ogni computer.

```sh
mkdir team-list
modelshot marketplace accept dates.json --catalog team-list
modelshot marketplace list --from team-list
```

### Comandi per chiavi e modelli

Gestiscono chiavi, modelli e profili dal terminale.

| Comando | Uso |
| --- | --- |
| `key list` | Indica quale chiave userebbe Modelshot per ciascun provider |
| `key save PROVIDER` | Salva una chiave nell’[archivio delle password](#remember-a-key) |
| `key check PROVIDER` | Chiede al provider se accetta la chiave |
| `key unlock` | Sblocca l’archivio delle password |
| `key forget PROVIDER` | Elimina la chiave salvata. Se è stata esposta, revocala sul sito del provider. |
| `models --provider PROVIDER` | Elenca i modelli di un provider |
| `saved model` | `list`, `add`, `edit` e `delete` per i [modelli salvati](#saved-models) |
| `saved profile` | `list`, `show`, `add`, `edit`, `copy` e `delete` per i [profili di impostazioni](#settings-profiles) |
| `saved reset` | Sposta il file `saved.json` danneggiato |

`--key-from` sceglie la chiave di un test: `auto` (la variabile d’ambiente, poi la chiave salvata), `env`, `saved`, `ask` (inserimento nascosto) o `stdin`.

Non scrivere una chiave come argomento, perché la shell la conserva nella cronologia.

```sh
modelshot key save anthropic
modelshot models --provider ollama --search llama
modelshot saved model add ollama llama3.2 --name home
modelshot saved profile add careful --temperature 0 --retries 2
modelshot snapshot --saved-model home --saved-profile careful
```

### Comandi per progettare uno studio

Aiutano a pianificare il numero di domande e a verificare i livelli di difficoltà.

| Comando | Uso |
| --- | --- |
| `calibrate` | Punteggi delle domande nuove per abilità e livello, per vedere se i livelli più alti sono stati più difficili |
| `power` | Con quale frequenza un confronto di queste dimensioni rileverebbe una variazione reale |
| `sandbox` | Verifica se Docker può eseguire [programmi in Rust](#code-execution) |

```sh
modelshot power --pairs 50 --discordance 0.30 --effect 0.15
```

Con 50 domande, il 30% di risposte che passano al punteggio pieno o lo perdono e uno scarto di 15 punti percentuali tra perdite e guadagni, la potenza statistica è del 40,67%. Uno studio di queste dimensioni non rileverebbe la variazione in più della metà dei casi. Il calcolo presuppone domande indipendenti con una prova ciascuna.

## Risoluzione dei problemi

### L’app non si avvia

Avvia l’app da un terminale e leggi l’ultima riga, che indica la causa.

- Linux: `./modelshot-desktop`
- macOS: `./Modelshot.app/Contents/MacOS/modelshot-desktop`
- PowerShell: `.\modelshot-desktop.exe 2>&1 | ForEach-Object { "$_" }`

| Messaggio | Soluzione |
| --- | --- |
| **A graphical session is required.** | Avviala in una sessione grafica o usa la [riga di comando](#command-line-basics). |
| **Missing Linux keyboard libraries.** | Installa i pacchetti indicati sotto. |
| **MODELSHOT_HOME must be an absolute path** | Imposta un percorso assoluto o rimuovi la variabile. |
| **cannot save a file in the folder** | Controlla i permessi e lo spazio libero. |
| **winit** o **glutin** | Aggiorna il driver grafico. Su Linux installa anche i pacchetti indicati sotto. |

Su Debian o Ubuntu:

```sh
sudo apt-get install libx11-6 libxcursor1 libxi6 libxrandr2 \
  libxcb1 libxkbcommon0 libxkbcommon-x11-0 libwayland-client0 \
  libegl1 libgl1 libgl1-mesa-dri
```

Windows richiede Direct3D 12. Senza scheda grafica, per esempio in una macchina virtuale, la finestra risponde lentamente.

I pacchetti non sono firmati. Prima di aprirne uno, confronta il checksum con quello della [pagina delle versioni](https://github.com/occarjlg6/modelshot/releases). Su Mac, il messaggio secondo cui Apple non ha potuto verificare che “Modelshot” sia priva di malware significa che Apple non ha controllato l’app. Se il checksum corrisponde, chiudi il messaggio senza spostare l’app nel Cestino e scegli **Apri comunque** in **Impostazioni di Sistema › Privacy e sicurezza**. Se il sistema indica che l’app è danneggiata o che danneggerà il computer, eliminala.

### Un test non si avvia

Il messaggio sotto il pulsante o nel terminale indica che cosa manca. Non è stata inviata alcuna domanda.

| Messaggio | Soluzione |
| --- | --- |
| **Il server locale richiede una chiave, ma Modelshot non invia chiavi ai server locali.** | Disattiva la chiave del server locale. |
| **Impossibile raggiungere OpenAI. Verifica la connessione a Internet e riprova.** | Se usi un proxy, imposta `HTTPS_PROXY`, per esempio su `http://proxy.example:8080`. Gli script proxy non sono supportati. |
| **I file su questo disco non possono essere bloccati, quindi due programmi potrebbero modificarne uno nello stesso momento.** | Sposta la [cartella dei dati](#data-folder) su un disco locale. |
| **I dati contengono una credenziale del provider** | Rimuovi la chiave API dalla domanda, dal nome o dal prompt di sistema. |
| **Il test precedente e il modello devono essere entrambi reali o entrambi simulati.** | Scegli un altro modello o un altro [test precedente](#earlier-check). |
| **the key in OPENAI_API_KEY cannot be used** | Correggi o rimuovi la variabile. Non viene provata un’altra chiave. |
| **remote access requires explicit --allow-remote** | Aggiungi `--allow-remote` per autorizzare le richieste e il loro costo. |
| **a simulation sends no requests** | Scegli un modello reale o rimuovi l’impostazione. |

Se non si riesce a salvare una chiave, vedi [Salvataggio della chiave API](#remember-a-key).

### Richieste non riuscite

Una richiesta non riuscita lascia la domanda senza valutazione. Apri una risposta non valutata per vedere lo stato e il codice HTTP.

| Codice o stato | Causa e soluzione |
| --- | --- |
| HTTP 400 | Il modello rifiuta un’impostazione o il suo nome è sbagliato. Controlla l’[ID](#model-identifier) e svuota [temperatura](#temperature), [top p](#top-p) e [sforzo di ragionamento](#reasoning-effort). |
| HTTP 401 o 403 | La chiave è sbagliata, revocata o non ha accesso al modello. Un server locale deve accettare richieste senza chiave. |
| HTTP 404 | Il modello o l’indirizzo non esiste. |
| HTTP 429, **Limite del provider** | La quota è esaurita, o il limite dura più di [cinque minuti](#check-progress). Controlla la quota e il credito del tuo account, o riprova più tardi. |
| HTTP 5xx | Errore del provider. Riprova più tardi o leggi il log del server locale. |
| **Timeout** | Aumenta il [timeout](#timeout). |
| **Errore di rete** | Controlla la connessione, o che il server locale sia avviato all’[indirizzo del server](#server-address). |
| **Troncata** | Aumenta il [limite di token di output](#output-token-cap). Se il contesto è esaurito, scegli un modello con una finestra di contesto più ampia: fino a 12.000 token per **Rapido** e 40.000 per le altre dimensioni e per il livello 3. |
| **Scartata** | La risposta conteneva la tua chiave. Sostituiscila e controlla il server. |

Un test termina dopo tre errori uguali di seguito, e subito se la chiave viene rifiutata. Le risposte ricevute restano. Risolto il problema, [ripeti il test](#check-again) o inizia un nuovo test.

> Le richieste arrestate o scadute possono essere state addebitate. Controlla il tuo account prima di ripetere un test.

### Il file non si apre

Il file non è leggibile o non ha superato la verifica. Modelshot non lo modifica e non può ripararlo.

| Messaggio | Causa e soluzione |
| --- | --- |
| **Lo SHA-256 del test non corrisponde.** | Il contenuto è cambiato dopo il salvataggio. Copia di nuovo l’originale. |
| **Il file non è un test di Modelshot oppure è danneggiato.** | Un altro tipo di file o una copia incompleta. |
| **Questo file è di una versione più recente di Modelshot. Aggiorna Modelshot.** | Installa la versione attuale. |
| **Dati raccolti, casi di test, configurazione o punteggi incoerenti.** | Le valutazioni non corrispondono alle risposte. Non fidarti dei punteggi. |
| **Le domande salvate sono diverse da quelle prodotte dal generatore.** | Le domande non corrispondono al seed. Non fidarti dei punteggi. |
| **Errore di lettura o scrittura del test** | Controlla il disco e i permessi di accesso. Il messaggio indica la causa. |
| **I dati contengono una credenziale del provider** | Il file contiene una delle tue chiavi API. Revocala sul sito del provider. |

Per un foglio risposte, tieni il file che termina in `.private.json` nella stessa cartella e con il nome originale. Se una voce non corrisponde, ripristina la domanda e l’ordine originali.
