# Modelshot-Handbuch

Drücken Sie F1 oder klicken Sie in der App auf ein Fragezeichen, um den Abschnitt zu einem Bedienelement zu öffnen. Tastenkombinationen stehen hier mit Strg. Verwenden Sie unter macOS die Befehlstaste.

## Einstieg

### Überblick

Modelshot führt einen Benchmark mit einem Sprachmodell aus und speichert Fragen, Antworten und Scores in einem Snapshot. Ein erneuter Test zeigt, ob sich die Scores mit der Zeit ändern.

Ein Durchlauf hat zwei Gruppen von Fragen. **Wiederholte Fragen** sind bei jedem erneuten Test identisch, sodass jede Antwort mit einer früheren verglichen wird. **Neue Fragen** wechseln bei jedem Durchlauf. Benchmarks mit festen Fragen haben nur wiederholte Fragen.

Ein niedrigerer Score zeigt nicht, dass sich das Modell geändert hat. Auch Sampling, Einstellungen und fehlende Antworten beeinflussen Scores. Siehe [Aussagekraft des Vergleichs](#interpreting-score-changes).

Snapshots bleiben auf diesem Computer. Fragen verlassen ihn nur, wenn Sie ein Cloud-Modell oder einen lokalen Server verwenden, der sie weiterleitet. Siehe [An Anbieter gesendete Daten](#data-sent-to-providers).

### Schnellstart

Vergleichen Sie zwei simulierte Snapshots. Das Beispiel läuft offline, ohne Konto und ohne API-Schlüssel.

1. Wählen Sie **Neuer Snapshot**. Behalten Sie **Simulation**, **Alle richtig** und **Schnell** bei.
2. Wählen Sie **Snapshot erstellen**.
3. Wählen Sie **Erneut testen** und dann **Modell ändern**. Stellen Sie **Einige falsch** ein und wählen Sie **Snapshot erstellen**.
4. Wählen Sie **2 geänderte Antworten ansehen**, um jede Antwort mit der früheren zu vergleichen.

Beide Scores sinken von 100,0 % auf 66,7 %. Der exakte Test ergibt **Nicht eindeutig**, weil zwei verlorene Antworten von sechs Zufall sein können.

Um ein echtes Modell zu testen, wählen Sie einen [Anbieter](#provider) und [prüfen Sie die Anfragen](#review-requests). Durchläufe in der Cloud können in Rechnung gestellt werden.

Im Terminal: `modelshot demo`.

### Rundgang

Acht Schritte durch einen simulierten Vergleich. Der Rundgang sendet keine Anfragen.

Starten Sie ihn auf der Willkommensseite, im Menü **Extras** oder auf der [Seite „Einstellungen“](#settings-page). Blättern Sie mit den Pfeiltasten und beenden Sie ihn mit Esc. Danach sind der offene Snapshot, das Formular und die [Vergleichsbasis](#baseline) wieder da.

Die beiden Beispieldateien liegen unter `examples` im [Datenordner](#data-folder) und erscheinen nicht in Ihrer Liste der Snapshots.

Im Terminal: `modelshot demo` erstellt dasselbe Beispiel.

### Erste Schritte

Eine Checkliste auf der Seite „Snapshots“: Rundgang, erster Snapshot, erster erneuter Test und erster eigener Benchmark.

Sie verschwindet, wenn alle vier Schritte erledigt sind oder Sie den sechsten Snapshot speichern. **Ausblenden** entfernt sie früher. Um sie wieder anzuzeigen, aktivieren Sie **Erste Schritte** auf der [Seite „Einstellungen“](#settings-page).

Im Terminal: `modelshot snapshot`, `modelshot recheck latest` und `modelshot benchmark new --out quiz.json`.

### Benutzeroberfläche im Überblick

Die Seitenleiste führt zu allen Seiten und zeigt die neuesten Snapshots. Ein Lesezeichen markiert die Vergleichsbasis.

- **Zeitplan** zeigt **Aktiv**, solange ein Zeitplan wartet, und während eines Durchlaufs den Stand, zum Beispiel **3/12**.
- In schmalen Fenstern schrumpft die [Seitenleiste](#sidebar) auf Symbole. Zeigen Sie auf ein Symbol, um seinen Namen zu sehen.
- Während eines von Ihnen gestarteten Durchlaufs sind nur das Handbuch und die Schaltfläche zum Einklappen verfügbar. Geplante Durchläufe blockieren die App nicht.
- Nach dem Speichern einer Datei öffnet **Im Ordner anzeigen** ihren Speicherort.

Im Terminal: `modelshot --help` zeigt die Befehle. App und Terminal verwenden dieselben Dateien.

### Zurück und vorwärts

Führt durch die letzten 50 Seiten, Snapshots, Tabs und Handbuchabschnitte dieser Sitzung. Formulare und Filter bleiben erhalten.

Verwenden Sie die Pfeile neben Modelshot, Alt+Links und Alt+Rechts oder die Seitentasten der Maus. Unter macOS sind es Befehl+Links und Befehl+Rechts. In einem Textfeld bewegen sie den Cursor.

Zurückgehen startet nie einen Durchlauf und stellt nie eine Autorisierung wieder her. Während eines von Ihnen gestarteten Durchlaufs und bei geöffnetem Dialog ist die Navigation deaktiviert.

### Suche

Findet Seiten, Einstellungen, Snapshots, Modelle, Benchmarks, Handbuchabschnitte und die Antworten des offenen Snapshots. Die Suche funktioniert offline.

Drücken Sie Strg+K oder Strg+F, geben Sie einen Teil des Namens ein und drücken Sie die Eingabetaste. Eine ausgewählte Einstellung wird gezeigt, aber nicht geändert. Eine ausgewählte Aktion wird ausgeführt, doch die Suche sendet nie Fragen und autorisiert nie einen Durchlauf.

Antworten werden nur im offenen Snapshot durchsucht, ab zwei Buchstaben und mit höchstens 50 Treffern.

Im Terminal: `modelshot find SNAPSHOT WORDS` für Antworten, `modelshot history --search WORDS` für Snapshots, `modelshot manual WORDS` für die Hilfe.

### Kontexthilfe

Öffnet das Handbuch beim Abschnitt zu einem Bedienelement, ohne das Element auszulösen.

- Zeigen Sie für eine Zusammenfassung auf ein Fragezeichen oder klicken Sie darauf, um den Abschnitt zu öffnen.
- Halten Sie Strg gedrückt, um alle Elemente mit Hilfe zu umranden, und klicken Sie auf eines davon.
- Drücken Sie F1 für das aktive Element oder die aktuelle Seite.

Das Handbuch öffnet sich neben der Seite oder, wenn das Fenster schmaler als etwa 1.160 Punkte ist, darüber. **Ganzes Handbuch lesen** zeigt es als Seite und **Als PDF speichern…** exportiert es.

Im Terminal: `modelshot manual WORDS` oder `--help` nach jedem Befehl.

### Modelshot schließen

Beim Schließen erscheint eine Rückfrage, wenn ein Durchlauf, ein Zeitplan oder ungespeicherter Text verloren ginge.

Während eines Durchlaufs wartet Modelshot auf die laufende Anfrage und speichert ihre Antwort. **Jetzt schließen** beendet die App sofort. Bis dahin empfangene Antworten lassen sich beim nächsten Start [wiederherstellen](#interrupted-damaged-and-duplicate-files).

> Eine bereits an einen Cloud-Anbieter gesendete Anfrage kann trotzdem abgeschlossen und in Rechnung gestellt werden.

Das Schließen beendet den [Zeitplan](#schedule) und entfernt nicht gespeicherte [API-Schlüssel](#api-key) aus dem Speicher. Die Eingaben für einen neuen Snapshot bleiben nur mit [Als Standard speichern](#save-defaults) erhalten.

Unter macOS schließen Befehl+Q und das Abmelden die App ohne Rückfrage. Ein nicht gespeicherter Benchmark wird beim nächsten Start wiederhergestellt, Beurteilungen, Sternebewertungen und Meldungen nicht.

Im Terminal: Einmal Strg+C beendet die laufende Anfrage und speichert die Antworten. Zweimal beendet das Programm sofort.

### Glossar

Begriffe mit einer besonderen Bedeutung in Modelshot.

| Begriff | Bedeutung |
| --- | --- |
| Snapshot | Ein gespeicherter Durchlauf: Fragen, Antworten, Einstellungen und Bewertungen |
| [Vergleichsbasis](#baseline) | Der festgelegte Snapshot, mit dem andere verglichen werden |
| [Erneuter Test](#recheck) | Ein neuer Durchlauf mit den wiederholten Fragen eines gespeicherten Snapshots |
| [Wiederholte Fragen](#replay-score) | Fragen, die bei jedem erneuten Test wortgleich sind |
| [Neue Fragen](#fresh-score) | Fragen, die für jeden Durchlauf neu erzeugt oder ausgewählt werden |
| Volle Punktzahl | Alle Punkte einer Frage |
| [Anteil bewerteter Antworten](#graded-coverage) | Anteil der geplanten Antworten, die eine Bewertung haben |
| [Nur Formatfehler](#format-only-answers) | Richtiger Inhalt im falschen Format, als falsch gezählt |
| [Exakter Test, p](#interpreting-score-changes) | Wahrscheinlichkeit einer mindestens so ungleichen Aufteilung, wenn Gewinne und Verluste gleich wahrscheinlich wären |
| [Versuch](#attempts-per-task) | Eine Antwort auf eine Frage |
| [Judge-Modell](#ai-judge) | Ein Modell, das Freitextantworten beurteilt |
| [Neu bewerten](#regrade-offline) | Die automatischen Regeln erneut auf gespeicherte Antworten anwenden |
| [Seed](#seed) | Zahl, die die erzeugten Fragen bestimmt |
| [Variante einer Frage](#question-versions) | Eine von mehreren Fassungen derselben Frage |

## Gespeicherte Snapshots

### Seite „Snapshots“

Zeigt die gespeicherten Snapshots mit ihren Scores für wiederholte und neue Fragen. Zuerst kommt die Vergleichsbasis, dann die neuesten.

- Ein Score mit einem Zusatz wie **4/6 bewertet** ist unvollständig und umfasst nur die bewerteten Antworten. Ein Strich bedeutet, dass es keine solchen Fragen gibt.
- Das Lesezeichen legt eine [Vergleichsbasis](#baseline) fest. Alle anderen Zeilen bieten dann **Mit der Basis vergleichen** an.
- Das Ordnersymbol [öffnet eine Datei](#open-a-snapshot-file) aus einem anderen Ordner.

Um einen Snapshot zu löschen, löschen Sie seine Datei. **Details** zeigt den Pfad unter **Datei**. Modelshot kann gelöschte Dateien nicht wiederherstellen.

Im Terminal: `modelshot history` zeigt die Liste der Snapshots und `modelshot inspect SNAPSHOT` einen einzelnen.

### Snapshot-Datei öffnen

Öffnet einen Snapshot aus einem beliebigen Ordner. Die Datei wird zuerst geprüft und nie verändert.

Drücken Sie Strg+O, ziehen Sie die Datei auf das Fenster oder übergeben Sie ihren Pfad an `modelshot-desktop`. Unter Linux mit Wayland funktioniert das Ziehen von Dateien nicht. Das Limit liegt bei 64 MiB.

Geöffnete Dateien kommen nicht in die Liste. Um eine aufzunehmen, kopieren Sie sie nach `snapshots` im [Datenordner](#data-folder).

Die Prüfung erkennt geänderte Inhalte und berechnet die automatischen Bewertungen neu. Sie beweist weder, wer die Datei erstellt hat, noch, dass die Antworten von einem Modell stammen. Siehe [Datei lässt sich nicht öffnen](#a-file-does-not-open).

Im Terminal: `modelshot inspect FILE`.

### Score-Verlauf

Stellt die Scores für wiederholte und neue Fragen im Zeitverlauf dar. Nötig sind mindestens zwei vollständige, vergleichbare Snapshots.

Eine Reihe hat denselben Anbieter, dasselbe Modell und dieselben Einstellungen, denselben Benchmark, gleich viele Versuche und dieselben Bewertungsregeln. Ein anderes Zeitlimit oder Anfragelimit beginnt eine neue Reihe. Unvollständige, wiederhergestellte, beurteilte und neu bewertete Snapshots bleiben außen vor.

Die Punkte stehen in der Reihenfolge der Durchläufe mit gleichem Abstand, unabhängig von der verstrichenen Zeit. Wählen Sie einen Punkt, um seinen Snapshot zu öffnen.

Im Terminal: `modelshot trend` oder `modelshot trend SNAPSHOT` für eine andere Reihe.

### Vergleichsbasis

Der Snapshot, mit dem andere verglichen werden, und die Vorgabe für neue Zeitpläne. Das Festlegen ändert die Datei nicht.

Wählen Sie das Lesezeichen unter **Snapshots** oder über einem offenen Snapshot. Wer einen Snapshot [erneut testet](#recheck), legt ihn damit als Vergleichsbasis fest. Ein aktiver Zeitplan behält die Vergleichsbasis, mit der er begonnen hat.

- Eine unvollständige Vergleichsbasis kann jeden Vergleich verzerren. Verwenden Sie besser eine vollständige.
- Eine Datei außerhalb des Datenordners bleibt nur bis zum Schließen von Modelshot festgelegt.
- Wird die Datei verschoben, geändert oder gelöscht, ist keine Vergleichsbasis mehr festgelegt.

Im Terminal: `modelshot baseline SNAPSHOT` legt sie fest, `modelshot baseline` zeigt sie und `modelshot baseline --clear` entfernt sie.

### Kennzeichnungen „Simuliert“ und „Unvollständig“

Kennzeichnungen neben dem Modellnamen zeigen, woher die Antworten stammen und ob Bewertungen fehlen.

| Kennzeichnung | Bedeutung |
| --- | --- |
| **Simuliert** | Vorbereitete Antworten, kein echtes Modell. Nicht mit echten Durchläufen vergleichbar. |
| **Unvollständig** | Mindestens eine geplante Antwort hat keine Bewertung. Der Score umfasst die übrigen und kann in beide Richtungen verzerrt sein. |
| **Wiederhergestellt** | Aus einem unterbrochenen Durchlauf gespeichert, alle Antworten sind bewertet. |

Um Lücken zu finden, öffnen Sie **Antworten** und wählen Sie **Nicht bewertet**. Modelshot kann nicht nur die fehlenden Fragen erneut stellen. Beheben Sie die Ursache und erstellen Sie einen neuen Snapshot.

Im Terminal: Die Kennzeichnungen heißen dort `SIMULATED` und `PARTIAL`.

### Unterbrochene, beschädigte und doppelte Dateien

Die Seite „Snapshots“ meldet nicht beendete Durchläufe, Dateien mit fehlgeschlagener Prüfung und Kopien desselben Snapshots.

- **Ein Durchlauf wurde unterbrochen**: Die empfangenen Antworten liegen in einer Datei `.pending`. **Offline wiederherstellen** macht daraus einen Snapshot und sendet nichts. Die erste unbeantwortete Anfrage wurde möglicherweise in Rechnung gestellt.
- **Ungültiger Snapshot**: Die Datei ist beschädigt, wurde bearbeitet, ist größer als 64 MiB oder stammt von einer neueren Version. Sie bleibt auf dem Datenträger, steht aber nicht in der Liste. [Öffnen Sie sie](#a-file-does-not-open), um den genauen Fehler zu sehen.
- **Doppelte Dateien, einmal gezählt**: Klappen Sie die Zeile auf, um die Pfade zu sehen.

Läuft der Durchlauf noch in einem anderen Fenster oder Terminal, warten Sie sein Ende ab oder stoppen Sie ihn dort, bevor Sie ihn wiederherstellen.

Im Terminal: `modelshot history` zeigt diese Dateien und `modelshot recover FILE` stellt einen Durchlauf wieder her.

## Snapshot erstellen

### Neuer Snapshot

Führt einen Benchmark mit einem Modell aus und speichert das Ergebnis. Voreingestellt ist eine Simulation, offline und kostenlos.

1. Wählen Sie einen [Anbieter](#provider) und ein [Modell](#model-identifier).
2. Wählen Sie einen [Benchmark](#benchmark-size).
3. Passen Sie bei Bedarf die [erweiterten Einstellungen](#advanced-settings) an.
4. Wählen Sie **Plan prüfen**, prüfen Sie die [Limits](#review-requests) und starten Sie. Simulationen starten sofort mit **Snapshot erstellen**.

Setzen Sie [Max. Anfragen](#max-requests) für den ersten Test eines Cloud-Modells auf 2. Der Durchlauf sendet dann höchstens zwei Anfragen, die in Rechnung gestellt werden können, und der Snapshot ist **Unvollständig**.

Für den Vergleich mit einem früheren Ergebnis verwenden Sie stattdessen [Erneut testen](#recheck). Ein neuer Snapshot stellt andere Fragen.

Im Terminal: `modelshot snapshot`.

### Anbieter

Der Dienst oder das Programm, das das Modell ausführt. Davon hängt ab, wohin Fragen gesendet werden und wer sie abrechnen kann.

| Anbieter | Läuft | Benötigt |
| --- | --- | --- |
| **Anthropic** (Claude), **OpenAI**, **Google Gemini** | In der Cloud | [API-Schlüssel](#api-key) |
| **OpenRouter** | In der Cloud, auf Servern anderer Anbieter | [API-Schlüssel](#api-key) |
| **Ollama** | Auf diesem Computer | Einen laufenden Server und ein installiertes Modell |
| **Lokaler Server** | Auf diesem Computer | Einen Server mit OpenAI-kompatibler API, der Anfragen ohne Schlüssel annimmt |
| **Simulation** | Auf diesem Computer | Nichts. Die Antworten sind [vorbereitet](#simulated-responses). |
| **Manueller Import** | Überall | [Antworten, die Sie sammeln](#manual-import) |

Beim Wechsel des Anbieters bleiben Benchmark und Anfrageeinstellungen erhalten, die Autorisierung wird aufgehoben. Nur OpenRouter meldet die Kosten jeder Anfrage.

OpenRouter wurde mit echten Modellen getestet. Die direkten Verbindungen zu Anthropic, OpenAI und Google Gemini wurden nur mit vorbereiteten Antworten getestet.

Im Terminal: `modelshot snapshot --provider NAME` mit `ollama`, `compatible`, `openai`, `openrouter`, `anthropic`, `gemini` oder `mock`.

### API-Schlüssel

Authentifiziert Anfragen an einen Cloud-Anbieter. Modelshot sendet den Schlüssel nur an diesen Anbieter und schreibt ihn nie in eigene Dateien.

Wählen Sie **Schlüssel holen**, erstellen Sie einen Schlüssel beim Anbieter und fügen Sie ihn in das Feld ein. Ein Chat-Abo umfasst nicht immer den Zugriff auf die API. Der Schlüssel bleibt im Arbeitsspeicher, bis Sie **Schlüssel entfernen** wählen oder Modelshot schließen, sofern Sie ihn nicht [speichern](#remember-a-key).

Der Schlüssel kann auch aus einer Umgebungsvariable kommen: `ANTHROPIC_API_KEY`, `OPENAI_API_KEY`, `GEMINI_API_KEY` oder `OPENROUTER_API_KEY`. Ein Schlüssel im Feld hat Vorrang. Dateien vom Typ `.env` werden nicht gelesen.

**Schlüssel bereit** bedeutet, dass ein Schlüssel vorhanden ist. **Schlüssel akzeptiert** bedeutet, dass der Anbieter damit seine Modellliste geliefert hat.

> Geben Sie einen Schlüssel nirgendwo sonst ein. Modellnamen und System-Prompts werden im Snapshot gespeichert, und nicht jeder Schlüssel lässt sich erkennen.

Im Terminal: `modelshot snapshot --key-from ask` fragt nach dem Schlüssel. Sonst gilt zuerst die Umgebungsvariable, dann der gespeicherte Schlüssel.

### Schlüssel speichern

Speichert den Schlüssel im Passwortspeicher des Betriebssystems. Andernfalls geht er beim Schließen von Modelshot verloren.

| System | Speicher |
| --- | --- |
| Windows | Anmeldeinformationsverwaltung von Windows |
| Linux | GNOME Keyring, mit Passwort geschützt |
| macOS | Nicht unterstützt. Verwenden Sie eine Umgebungsvariable. |

Aktivieren Sie unter dem Schlüssel **Diesen Schlüssel sicher in … speichern**. In der App hat ein gespeicherter Schlüssel Vorrang vor einer Umgebungsvariable. Deaktivieren Sie das Kästchen, um die gespeicherte Kopie zu löschen.

> Programme, die unter Ihrem Konto laufen, können den Speicher möglicherweise lesen. Speichern Sie keine Schlüssel in einem gemeinsam genutzten Konto.

Unter Linux prüft Modelshot vor dem Speichern, ob die Schlüsselbunddatei verschlüsselt ist. Ist der Speicher gesperrt, wählen Sie **Entsperren**. Hat er kein Passwort oder ist er nicht verfügbar, gilt der Schlüssel nur für diese Sitzung.

Im Terminal: `modelshot key save PROVIDER`, `modelshot key list` und `modelshot key forget PROVIDER`.

### Modell-ID

Der genaue Name des Modells in der API des Anbieters. Er kann vom Namen in einer Chat-App abweichen.

- **OpenRouter** verwendet `VENDOR/MODEL`.
- **Google Gemini** verwendet den Namen ohne `models/`.
- **Ollama** und **Lokaler Server** verwenden den Namen des installierten Modells.

Wählen Sie **Modelle laden**, um ein Modell aus einer [Liste](#model-list) auszuwählen. Ein Name, der nicht in der Liste steht, wird wie eingegeben gesendet. Ist er falsch, erscheint **Fehler beim Anbieter**.

Ein Alias kann später auf ein neueres Modell verweisen. Der Snapshot hält auch das Modell und die Version fest, die der Anbieter meldet.

Länge: 1 bis 256 Byte.

Im Terminal: `modelshot snapshot --provider ollama --model llama3.2`.

### Modellliste

Lädt die Modelle des Anbieters. Bei einem Cloud-Anbieter wird der Schlüssel gesendet, aber keine Frage des Benchmarks.

Wählen Sie **Modelle laden**, filtern Sie durch Tippen und drücken Sie die Eingabetaste. Die Liste bleibt im Arbeitsspeicher, bis sich der Schlüssel oder die Adresse ändert.

- **Veraltet** und **Abschaltung** kennzeichnen Modelle, die möglicherweise bald nicht mehr antworten. Zeigen Sie darauf, um das Datum zu sehen.
- **Andere Zwecke (Bilder, Ton, Batches)** enthält Modelle, die wahrscheinlich nicht passen.
- Ein Schlüssel kann ein Modell ausführen dürfen, ohne die Liste abrufen zu dürfen. Geben Sie dann die Modell-ID ein.

Diese Anfrage zählt nicht zu [Max. Anfragen](#max-requests). Ob sie kostenlos ist, geben die Anbieter nicht an.

Im Terminal: `modelshot models --provider PROVIDER`, bei einem Cloud-Anbieter mit `--allow-remote`.

### Gespeicherte Modelle

Modelle, deren Anbieter, Modell-ID und Serveradresse Sie wiederverwenden möchten. API-Schlüssel sind nicht enthalten.

Wählen Sie **Dieses Modell speichern** unter der Modell-ID und **Gespeichertes Modell auswählen** über den Anbietern. **Verwalten…** öffnet die Liste zum Umbenennen und Löschen. Vorhandene Snapshots ändern sich nicht.

Die Liste fasst bis zu 200 Modelle und liegt als Klartext in `saved.json` im [Datenordner](#data-folder).

Im Terminal: `modelshot saved model list` und `modelshot snapshot --saved-model NAME`.

### Simulierte Antworten

Vorbereitete Antworten, die ohne Modell zeigen, wie die Bewertung funktioniert.

| Auswahl | Ergebnis | Name im Terminal |
| --- | --- | --- |
| **Alle richtig** | Jede Antwort erhält die volle Punktzahl | `mock:perfect` |
| **Einige falsch** | Zwei von sechs Antworten sind falsch | `mock:regressed` |
| **Einige fehlen** | Zwei von sechs Antworten fehlen, der Snapshot ist daher **Unvollständig** | `mock:flaky` |

Im Terminal: `modelshot snapshot --model mock:regressed`.

### Umfang des Benchmarks

Die Anzahl der Fragen. Mehr Fragen machen kleinere Änderungen erkennbar, dauern länger und können mehr kosten.

| Umfang | Wiederholte und neue Fragen | Eingabe, etwa |
| --- | --- | --- |
| **Schnell** | 6 und 6 | 14.000 Token |
| **Normal** | 25 und 25 | 95.000 Token |
| **Gründlich** | 50 und 50 | 240.000 Token |

**Schnell** eignet sich für Verbindungstests. Für ein 95-%-Intervall sind es zu wenige Fragen, und der exakte Test erreicht seine Schwelle nur, wenn sich alle sechs Antworten auf wiederholte Fragen in dieselbe Richtung ändern.

Die Fragen betreffen Programmierung, Mathematik, logisches Denken, das Befolgen von Anweisungen und Kontext. Sie werden auf diesem Computer aus einem [Seed](#seed) erzeugt.

**Eigener** verwendet einen Benchmark aus [Ihrer Bibliothek](#your-library) oder einer Datei. Ein erneuter Test behält den Umfang des ursprünglichen Durchlaufs.

Im Terminal: `modelshot snapshot --preset standard` oder `--pack NAME` für einen eigenen Benchmark.

### Erweiterte Einstellungen

Anfragelimits, Generierungseinstellungen und Optionen für die Fragen. Die Auswahl hängt von Anbieter und Benchmark ab.

[Zusatzaufgaben](#extra-tasks) und [Schwierigkeit](#difficulty) gelten für mitgelieferte Benchmarks, der [Reasoning-Aufwand](#reasoning-effort) für OpenAI, OpenRouter und den lokalen Server. Erneute Tests und Zeitpläne behalten die Fragen und zeigen daher nur Anfrageeinstellungen.

Ein roter Rahmen markiert einen ungültigen Wert. Dezimalzahlen können Punkt oder Komma enthalten.

Im Terminal: `modelshot snapshot --help` zeigt alle Einstellungen.

### Zusatzaufgaben

Ergänzt einen mitgelieferten Benchmark um eine wiederholte und eine neue Frage anderer Art.

| Aufgabe | Das Modell soll | Bewertet durch |
| --- | --- | --- |
| **Freitext nach Kriterien** | Eine Richtlinie in eigenen Worten erklären | [Eine Person oder ein Judge-Modell](#review-an-answer) |
| **Rust-Programm** | Ein Rust-Programm schreiben | Tests in einem [Container](#code-execution) |
| **Reparatur in mehreren Dateien** | Zwei Fehler in drei Dateien beheben | Automatische Regel, ohne Code auszuführen |

Bleibt eine Antwort unbewertet, ist der Snapshot **Unvollständig**. Eine bewertete Zusatzaufgabe hebt das Intervall für neue Fragen auf, weil sie eine Gruppe mit nur einer Frage bildet.

Im Terminal: Ergänzen Sie `modelshot snapshot` um `--writing`, `--code` oder `--repository`.

### Schwierigkeit

Höhere Stufen verwenden längere Listen, mehr Regeln und längere Dokumente.

**Gemischt** kombiniert die drei Stufen. Liegen die Scores nahe 0 % oder 100 %, wählen Sie eine andere Stufe, damit Änderungen sichtbar werden. Eine einzelne Frage der Stufe 3 kann 32.000 Eingabe-Token haben. Mit Stufe 3 umfasst **Schnell** etwa 64.000 statt 14.000.

Standard: **Gemischt**. Werte: **Gemischt**, 1, 2 oder 3. Nur Snapshots mit gleicher Schwierigkeit sind vergleichbar.

Im Terminal: `modelshot snapshot --difficulty 2`.

### Versuche pro Frage

Stellt jede Frage mehrmals in getrennten Anfragen. Der Score der Frage ist der Durchschnitt ihrer bewerteten Versuche.

Versuche zeigen, wie stark Antworten bei gleichen Einstellungen schwanken. Sie vervielfachen die Anfragen: Bei 3 Versuchen sendet **Schnell** 36 statt 12. Den exakten Test gibt es nur bei einem Versuch.

Standard: 1. Bereich: 1 bis 10.

Im Terminal: `modelshot snapshot --repeats 3`.

### Seed

Bestimmt die erzeugten Fragen. Der Seed wird nicht an das Modell gesendet und macht dessen Antworten nicht reproduzierbar.

Lassen Sie das Feld leer, um einen Seed aus der Uhrzeit abzuleiten. Derselbe Seed ergibt dieselben Fragen, wenn Umfang, Schwierigkeit, Zusatzaufgaben und der Generator von Modelshot übereinstimmen.

Bei einem erneuten Test wirkt **Seed für neue Fragen** nur auf die neuen Fragen. Würde er frühere Fragen wiederholen, verwendet Modelshot einen anderen Seed und hält beide fest.

Standard: **Automatisch**. Bereich: ganze Zahlen von 0 bis 18446744073709551615.

Im Terminal: `modelshot snapshot --seed 42`.

### Einstellungsprofile

Benannte Anfrageeinstellungen, die Sie mit anderen Modellen wiederverwenden können.

Ein Profil enthält [Max. Ausgabe-Token](#output-token-cap), [Max. Anfragen](#max-requests), [Retries](#retries), [Zeitlimit](#timeout), [Temperatur](#temperature), [Top-p](#top-p), [Reasoning-Aufwand](#reasoning-effort) und auf Wunsch den [System-Prompt](#system-prompt). Modell, Benchmark, Kostenstopp und Schlüssel gehören nicht dazu.

Wählen Sie **Als Profil speichern…**, um die aktuellen Einstellungen zu speichern. Beim Anwenden werden Einstellungen, die das Profil nicht festlegt, zurückgesetzt, ausgenommen der System-Prompt. Die Autorisierung wird aufgehoben.

> Enthält ein Profil Anweisungen für das Modell, werden sie mit jeder Anfrage gesendet und in jedem Snapshot gespeichert.

App und Terminal teilen sich bis zu 200 Profile in `saved.json`.

Im Terminal: `modelshot saved profile list` und `modelshot snapshot --saved-profile NAME`.

### Serveradresse

Die Adresse von Ollama oder Ihrem lokalen Server. Sie muss auf diesem Computer liegen.

Nur `http` ist erlaubt. Standard: `http://127.0.0.1:11434` für Ollama und `http://127.0.0.1:8080` für den lokalen Server. Geben Sie einen anderen Port in der Form `http://127.0.0.1:1234` an, ohne Pfad wie `/v1`. `localhost` und `[::1]` funktionieren ebenfalls.

Wählen Sie **Modelle laden**, um die Verbindung zu testen.

Im Terminal: `modelshot snapshot --endpoint URL`.

### Max. Ausgabe-Token

Die maximale Länge einer Antwort in Token. Eine Antwort, die das Limit erreicht, wird abgeschnitten und nicht bewertet.

Manche Anbieter zählen verborgenes Reasoning zur Ausgabe. Sind Antworten abgeschnitten oder leer, versuchen Sie es mit 4.096. Ein höheres Limit erhöht die möglichen Kosten jeder Anfrage.

Standard: 512. Bereich: 1 bis 32.768.

Im Terminal: `modelshot snapshot --max-output-tokens 2048`.

### Retries

Wiederholt eine Anfrage nach einem Verbindungsfehler, einer Zeitüberschreitung, einem Ratenlimit oder einem Serverfehler. Falsche Antworten werden nie wiederholt.

> Jeder Retry kann in Rechnung gestellt werden und zählt zu [Max. Anfragen](#max-requests).

Modelshot wartet 0,5, 1 und 2 Sekunden oder länger, wenn der Anbieter es verlangt. Verlangt er mehr als 30 Sekunden oder mehr als das [Zeitlimit](#timeout), stoppt der Durchlauf. [Stopp ab gemeldeten Kosten (USD)](#stop-after-reported-usd) schaltet Retries aus.

Standard: 0. Bereich: 0 bis 3.

Im Terminal: `modelshot snapshot --retries 2`.

### Zeitlimit

Die längste Wartezeit auf eine Antwort, in Sekunden. Eine Anfrage, die sie überschreitet, bleibt ohne Antwort und wird nicht bewertet.

Erhöhen Sie den Wert für langsame Reasoning-Modelle oder ein lokales Modell, das erst geladen werden muss. Der Anbieter kann eine hier abgelaufene Anfrage noch abschließen und in Rechnung stellen.

Standard: 90. Bereich: 1 bis 900.

Im Terminal: `modelshot snapshot --timeout-seconds 180`.

### Temperatur

Steuert, wie stark Antworten schwanken. Niedrige Werte sind beständiger, aber 0 garantiert keine identischen Antworten.

Lassen Sie das Feld leer, um den Standardwert des Anbieters zu verwenden. Manche Modelle lehnen diese Einstellung ab. Halten Sie sie zwischen Snapshots konstant, weil sie die Scores ändern kann.

Standard: nicht gesendet. Bereich: 0 bis 2, bei Anthropic 0 bis 1.

Im Terminal: `modelshot snapshot --temperature 0`.

### Top-p

Beschränkt das Sampling auf die wahrscheinlichsten Token, deren Wahrscheinlichkeiten zusammen diesen Wert ergeben.

Lassen Sie das Feld leer, um den Standardwert des Anbieters zu verwenden. Manche Modelle lehnen diese Einstellung oder ihre Kombination mit der [Temperatur](#temperature) ab.

Standard: nicht gesendet. Bereich: 0 bis 1.

Im Terminal: `modelshot snapshot --top-p 0.9`.

### Reasoning-Aufwand

Wie ausführlich ein Reasoning-Modell vor der Antwort überlegt. Höhere Stufen dauern länger und können mehr abrechenbare Token verbrauchen.

Die Einstellung wird nur an OpenAI, OpenRouter und den lokalen Server gesendet. Ein Modell kann eine Stufe ablehnen oder sie stillschweigend ignorieren. Sind Antworten abgeschnitten, erhöhen Sie [Max. Ausgabe-Token](#output-token-cap).

Standard: nicht gesendet. Werte: **minimal**, **low**, **medium**, **high** und **xhigh**.

Im Terminal: `modelshot snapshot --reasoning-effort low`.

### System-Prompt

Legt die Anweisungen fest, die vor jeder Frage gesendet werden. Mit denen Ihrer Anwendung testen Sie das Modell unter denselben Bedingungen.

Anweisungen können Scores ändern. Ein Prompt wie „Erkläre immer deine Antwort“ widerspricht Fragen, die nur eine Zahl verlangen. Außerdem kommen zu jeder Anfrage Eingabe-Token hinzu.

> Der Prompt wird vollständig im Snapshot gespeichert. Nehmen Sie keine Schlüssel oder privaten Daten auf.

Nach einem Wechsel des Anbieters wird diese Einstellung erst gesendet, wenn Sie **Auch hierher senden** wählen.

Standard: leer. Limit: 16 KiB.

Im Terminal: `modelshot snapshot --system TEXT` oder `--system-file FILE`.

### Als Standard speichern

Übernimmt die aktuelle Auswahl als Standard für neue Snapshots, in der App und im Terminal.

Gespeichert werden Anbieter, Modell, Serveradresse, Umfang des Benchmarks, Zusatzaufgaben, Versuche und das Limit für Ausgabe-Token.

Nicht gespeichert werden alle anderen Einstellungen, API-Schlüssel und Autorisierungen. Verwenden Sie für diese Einstellungen ein [Profil](#settings-profiles).

Im Terminal: `modelshot config --provider PROVIDER --model MODEL` speichert die Werte und `modelshot config` zeigt sie.

### Fragen eines Durchlaufs

Jede Anfrage enthält eine Frage ohne frühere Antworten. Zuerst werden die wiederholten Fragen gesendet, dann die neuen.

| Fähigkeit | Aufgabe |
| --- | --- |
| **Rust-Iteratoren** | Die Ausgabe eines Programms angeben |
| **Rechnen mit ganzen Zahlen** | Eine Zahl berechnen |
| **Reihenfolge** | Buchstaben nach Hinweisen ordnen |
| **JSON-Vorgaben** | Eine gefilterte und sortierte Liste als JSON liefern |
| **Suche in zwei Schritten** | Einen Wert über zwei Tabellen finden |
| **Erfundene Richtlinie** | Erfundene Regeln auf einen Fall anwenden |

**Fragen ansehen** zeigt vor einem Durchlauf die genauen Prompts. Erwartete Antworten bleiben verborgen. Ein Zeitplan kann nur die wiederholten Fragen zeigen, weil die neuen bei jedem Durchlauf ausgewählt werden.

Im Terminal: `modelshot snapshot --dry-run --show-questions`.

### An Anbieter gesendete Daten

Zeigt, wohin die Fragen gehen. Cloud-Anbieter erhalten sie erst, wenn Sie einen Durchlauf autorisiert haben.

| Ziel | Was geschieht |
| --- | --- |
| **Bleibt auf diesem Computer** | Simulation. Es wird nichts gesendet. |
| **Sie sammeln die Antworten** | Manueller Import. Modelshot sendet nichts. |
| **Geht an einen Server auf diesem Computer** | Ollama oder lokaler Server. Der Server kann die Fragen an einen Cloud-Dienst weiterleiten, ohne dass Modelshot davon erfährt. |
| **Geht an Anthropic** oder einen anderen Anbieter | Verschlüsselte Verbindung zum Anbieter. OpenRouter gibt die Fragen an einen weiteren Host weiter. |

Eine Anfrage enthält die Modell-ID, eine Frage, den System-Prompt und die Generierungseinstellungen. Erwartete Antworten, Bewertungsregeln und Seeds gehen nie an das getestete Modell. Das [Judge-Modell](#ai-judge) erhält die erwartete Antwort und die Kriterien.

Kein Server von Modelshot erhält Fragen, Antworten oder Schlüssel aus einem Durchlauf. Zu anderen Verbindungen siehe [Private Daten](#private-information).

Im Terminal: die Zeile, die in `modelshot snapshot --dry-run` mit `Goes to` beginnt.

### Codeausführung

Führt vom Modell geschriebene Rust-Programme aus, um sie zu bewerten. Jedes läuft in einem Docker-Container ohne Netzwerk und ohne Zugriff auf Ihre Dateien.

> Container teilen sich den Kernel des Systems und sind keine perfekte Barriere. Lassen Sie die Option deaktiviert, wenn Sie dieses Risiko nicht eingehen möchten.

Nötig ist Docker auf diesem Computer mit Linux-Containern. Modelshot lädt das Image nicht herunter. Unter Linux oder macOS:

```sh
digest=996ea1f6b13cbc7c6af06cca5e109a178aadc9717bfcd58ca64240f9bbc15e7c
docker pull rust@sha256:$digest
modelshot sandbox
```

Schreiben Sie unter Windows den Digest direkt hinter `sha256:`.

Aktivieren Sie vor jedem Durchlauf **Rust-Programme nur mit geprüften Docker-Limits ausführen**. Die Erlaubnis wird nie gespeichert. Ohne sie werden Programme gespeichert, aber nicht bewertet, und lassen sich später nicht ausführen.

Limits: 1 Prozessor, 768 MiB Arbeitsspeicher, 15 Sekunden zum Kompilieren und 3 Sekunden zum Ausführen. Programmfehler ergeben null Punkte. Bei einer Zeitüberschreitung oder einem Docker-Fehler bleibt die Antwort unbewertet.

Im Terminal: `modelshot sandbox` prüft Docker und `modelshot snapshot --execute-code` erlaubt die Ausführung für einen Durchlauf.

### Manueller Import

Bewertet Antworten, die Sie anderswo sammeln, zum Beispiel in einer Chat-App.

1. Wählen Sie **Manueller Import** und einen Benchmark, dann **Antwortbogen vorbereiten…**.
2. Senden Sie jeden `prompt` des Bogens in einer neuen Unterhaltung.
3. Ersetzen Sie `null` in `answer` durch die Antwort als JSON-Zeichenkette: `\n` für einen Zeilenumbruch, `\"` für ein Anführungszeichen und `\\` für einen umgekehrten Schrägstrich.
4. Geben Sie einen **Modellname** ein, wählen Sie **Antworten importieren…** und öffnen Sie den Bogen.

```json
{
  "task": "replay-001",
  "attempt": 1,
  "prompt": "The question, already filled in",
  "answer": "First line\nSecond \"quoted\" line"
}
```

> Lassen Sie die Datei `.private.json` neben dem Bogen liegen. Sie enthält die erwarteten Antworten. Geben Sie sie nicht an das Modell weiter.

Eine Antwort, die `null` bleibt, erhält den Status **Fehlt** und wird nicht bewertet. Eine leere Zeichenkette zählt als falsch. Ändern Sie weder andere Felder noch die Reihenfolge. Das Limit beträgt 32 KiB pro Antwort.

Manuelle Importe lassen sich nicht planen. [Erneut testen](#recheck) bereitet einen neuen Bogen vor.

Im Terminal: `modelshot prepare --out FILE` und `modelshot import FILE --model NAME`.

## Prüfen und starten

### Anfragen prüfen

Zeigt die Höchstzahl der Anfragen und Ausgabe-Token eines Durchlaufs und eine Schätzung der Eingabe-Token. Bis hierhin wurde nichts gesendet.

- **Anfragen**: Fragen × Versuche × (1 + Retries), begrenzt durch [Max. Anfragen](#max-requests).
- **Ausgabe-Token**: Anfragen × [Max. Ausgabe-Token](#output-token-cap).
- **Eingabe-Token**: Schätzung für den vollen Umfang mit allen Retries. Ein Anfragelimit senkt sie nicht.

Modelshot kennt keine Preise. Um die Kosten zu schätzen, multiplizieren Sie Eingabe- und Ausgabe-Token mit den Preisen des Anbieters. Bei einem Zeitplan gelten die Anfragen für alle Durchläufe, die Token für einen.

**Fragen und Details der Anfrage** zeigt die Einstellungen, die gesendet werden, und die vollständigen Prompts. **Nicht festgelegt** nennt Einstellungen, die der Anbieter bestimmt. Dessen Standardwerte können sich ändern.

Im Terminal: Ergänzen Sie `modelshot snapshot`, `modelshot recheck` oder `modelshot watch` um `--dry-run`. Mit `--show-questions` erscheinen auch die Prompts.

### Max. Anfragen

Die Höchstzahl der Anfragen eines Durchlaufs, einschließlich Retries. Die Kosten begrenzt sie nicht.

Fragen jenseits des Limits erhalten **Eigenes Limit erreicht**, und der Snapshot ist **Unvollständig**. Wiederholte Fragen werden zuerst gesendet, ein niedriges Limit kann daher alle neuen ausschließen. In einem Zeitplan gilt das Limit für jeden Durchlauf.

Erneute Tests und Zeitpläne übernehmen das Limit. Entfernen Sie es nach einem Testlauf.

Standard: leer, voller Umfang. Bereich: ganze Zahlen ab 1.

Im Terminal: `modelshot snapshot --max-requests 20`.

### Stopp ab gemeldeten Kosten (USD)

Stoppt den Durchlauf, sobald die von OpenRouter gemeldeten Kosten diesen Betrag erreichen. Die letzte Anfrage kann ihn überschreiten.

> Dies ist kein garantiertes Limit. Legen Sie in Ihrem Konto beim Anbieter ein Ausgabenlimit fest.

Der Durchlauf stoppt auch, wenn eine Kostenangabe fehlt, was bei jeder fehlgeschlagenen Anfrage der Fall ist, oder wenn OpenRouter meldet, dass ein verknüpftes Konto getrennt belastet wird. Die [Retries](#retries) sind ausgeschaltet.

In einem Zeitplan gilt der Betrag für alle Durchläufe zusammen. Ein erneuter Test beginnt mit dem Betrag des wiederholten Durchlaufs. Stammt dieser aus einem Zeitplan, ist es der damals verbliebene Rest.

Standard: leer, kein Stopp. Bereich: mehr als 0, mit bis zu 18 Dezimalstellen.

Im Terminal: `modelshot snapshot --stop-at 0.50`.

### Durchlauf autorisieren

Erlaubt, die Fragen an einen Cloud-Anbieter zu senden und für den Durchlauf zu zahlen. Die Erlaubnis wird nie gespeichert.

Geben Sie einen [API-Schlüssel](#api-key) ein und aktivieren Sie das Kästchen. In einem Zeitplan gilt eine Autorisierung für alle Durchläufe. Wenn Sie ein Limit oder den Schlüssel ändern oder die Seite verlassen, wird sie aufgehoben.

> Modelshot kann nicht zusagen, was ein Durchlauf kostet. Legen Sie vor dem Start in Ihrem Konto beim Anbieter ein Ausgabenlimit fest.

Nur OpenRouter meldet die Kosten jeder Anfrage, und die Angabe kann unvollständig sein. Sehen Sie bei anderen Anbietern in Ihrem Konto nach.

Lokale Server und Simulationen brauchen keine Autorisierung.

Im Terminal: `--allow-remote` autorisiert ein `modelshot snapshot` oder bei `modelshot watch` den ganzen Zeitplan.

### Fortschritt des Durchlaufs

Anfragen werden einzeln nacheinander gesendet. Sie können einen Durchlauf stoppen und die empfangenen Antworten behalten.

**Nach dieser Anfrage stoppen** wartet auf die laufende Anfrage, die in Rechnung gestellt werden kann, und kennzeichnet die übrigen mit **Abgebrochen**.

Ein Durchlauf stoppt von selbst, wenn

- drei Anfragen nacheinander auf dieselbe Weise fehlschlagen, Retries eingeschlossen
- der Anbieter den Schlüssel ablehnt oder eine Antwort ihn enthält
- der Anbieter eine längere Wartezeit verlangt, als [Retries](#retries) zulassen
- [Max. Anfragen](#max-requests) oder [Stopp ab gemeldeten Kosten (USD)](#stop-after-reported-usd) erreicht ist

Jede Antwort eines echten Modells wird beim Eintreffen auf den Datenträger geschrieben. Ein unterbrochener Durchlauf lässt sich deshalb [wiederherstellen](#interrupted-damaged-and-duplicate-files).

Im Terminal: Strg+C stoppt nach der laufenden Anfrage.

## Wiederholen und planen

### Erneut testen

Führt den Benchmark eines Snapshots erneut aus und vergleicht beide Ergebnisse. Die wiederholten Fragen sind identisch, die neuen wechseln.

1. Öffnen Sie den Snapshot und wählen Sie **Erneut testen**.
2. Um Modelle zu vergleichen, wählen Sie **Modell ändern**. Andernfalls behalten Sie Modell und Einstellungen bei.
3. Prüfen Sie die übernommenen Limits und starten Sie. Durchläufe in der Cloud brauchen eine neue Autorisierung.

Der wiederholte Snapshot wird zur [Vergleichsbasis](#baseline). Benchmark, Schwierigkeit, Zusatzaufgaben und Versuche bleiben gleich, weil ein Vergleich das voraussetzt.

Ein echter Durchlauf und eine Simulation lassen sich nicht vergleichen.

Im Terminal: `modelshot recheck SNAPSHOT`.

### Zeitplan

Wiederholt einen Snapshot in festen Abständen, solange Modelshot geöffnet ist. Jeder Durchlauf speichert einen Snapshot.

1. Wählen Sie unter **Zu wiederholender Snapshot** die Vergleichsbasis.
2. Legen Sie das [Intervall](#interval), die [Anzahl der Durchläufe](#number-of-runs) und den [ersten Durchlauf](#first-run) fest.
3. Wählen Sie **Zeitplan prüfen**, prüfen Sie die Limits und wählen Sie **Zeitplan starten**.

Eine Autorisierung gilt für alle Durchläufe. Der Schlüssel bleibt bis zum Ende des Zeitplans im Arbeitsspeicher.

> Das Schließen von Modelshot beendet den Zeitplan. Modelshot kann den Computer weder aufwecken noch am Ruhezustand hindern.

Simulierte und echte Antworten lassen sich nicht mischen. Um ein echtes Modell mit einer simulierten Vergleichsbasis zu planen, wählen Sie zuerst **Snapshot erstellen**. Manuelle Importe lassen sich nicht planen.

Im Terminal: `modelshot watch SNAPSHOT --every 6h`.

### Intervall

Die Zeit zwischen den Starts zweier Durchläufe. Durchläufe überschneiden sich nie.

Wählen Sie einen Vorschlag oder geben Sie eine ganze Zahl mit Einheit ein: `s`, `m`, `h`, `d` (Tage) oder `w` (Wochen), zum Beispiel `90m`. Starts, die in einen anderen Durchlauf fallen, werden ausgelassen. Nach einem Ruhezustand startet ein überfälliger Durchlauf, die übrigen entfallen.

Standard: `24h`. Bereich: 1 Sekunde bis 365 Tage.

Im Terminal: `modelshot watch SNAPSHOT --every 6h`.

### Anzahl der Durchläufe

Wie oft der Zeitplan ausgeführt wird, einschließlich eines sofortigen ersten Durchlaufs.

Sieben Durchläufe von **Schnell** senden ohne Retries bis zu 84 Anfragen. Die Prüfseite zeigt die Summe.

Standard: 7. Bereich: 1 bis 100.000.

Im Terminal: `modelshot watch SNAPSHOT --every 6h --runs 7`.

### Erster Durchlauf

Startet den ersten Durchlauf sofort statt nach einem Intervall.

Spätere Durchläufe richten sich nach der Uhrzeit, zu der Sie den Zeitplan starten.

Standard: aus.

Im Terminal: `modelshot watch SNAPSHOT --every 6h --start-now`.

### Aktiver Zeitplan

Zeigt den nächsten Start und den Fortschritt des Zeitplans. Der Rest der App bleibt verfügbar.

Der erste Durchlauf wird mit der Vergleichsbasis verglichen, jeder weitere mit dem vorherigen. Um einen Durchlauf mit der Vergleichsbasis zu vergleichen, öffnen Sie ihn und wählen Sie **Vergleichen**.

Ein geplanter Durchlauf wartet auf einen von Ihnen gestarteten. Es kann nur ein Zeitplan aktiv sein. **Zeitplan stoppen** beendet die laufende Anfrage und speichert ihre Antwort.

Der Zeitplan endet vorzeitig, wenn ein Durchlauf keine vollständige Antwort erhält, wenn Fragen nicht gesendet wurden oder wenn der [Kostenstopp](#stop-after-reported-usd) erreicht ist oder sich nicht prüfen lässt. Das Erreichen von [Max. Anfragen](#max-requests) beendet ihn nicht.

Im Terminal: `modelshot watch` zeigt den nächsten Start. Strg+C stoppt den Zeitplan.

## Ergebnisse

### Ergebnisseite

Zeigt einen Snapshot oder den Vergleich zweier Snapshots. Die Kopfzeile nennt Modell, Anbieter und Zeit in UTC.

- **Übersicht** (Taste 1): Scores, Antwortraster und Hinweise.
- **Antworten** (Taste 2): jede Frage mit Antwort und Bewertung.
- **Details** oder **Analyse** (Taste 3): Einstellungen und Scores nach Gruppe.

Wechseln Sie oben zwischen **Dieser Snapshot** und **Vergleichen**. Das Lesezeichen legt den offenen Snapshot als [Vergleichsbasis](#baseline) fest. **Teilen** erstellt ein [Bild](#share-an-image) und **Bericht exportieren** eine [Datei](#export-a-report).

Im Terminal: `modelshot inspect SNAPSHOT` oder `modelshot compare BASELINE LATEST`.

### Zwei Snapshots vergleichen

Vergleicht einen Snapshot mit einem früheren desselben Benchmarks. Modell und Anfrageeinstellungen dürfen abweichen.

Wählen Sie **Vergleichen** und dann die Snapshots unter **Vergleichsbasis** und **Aktuell**. Eine hier gewählte Vergleichsbasis wird festgelegt. Nach einem [erneuten Test](#recheck) öffnet sich dessen Vergleich von selbst.

Passen die beiden nicht zusammen, markiert eine Tabelle alles, was nicht übereinstimmt, mit **Weicht ab**:

| Zeile | Was übereinstimmen muss |
| --- | --- |
| **Antworten** | Beide simuliert oder beide echt |
| **Benchmark** | Benchmark und Version, Umfang, Schwierigkeit und Zusatzaufgaben |
| **Seed für wiederholte Fragen** | Der Seed der wiederholten Fragen |
| **Versuche** | Die Versuche pro Frage |
| **Bewertungsregeln** | Die Version der Bewertungsregeln |

Um ein passendes Paar zu erhalten, öffnen Sie den früheren Snapshot und wählen Sie **Erneut testen**.

Snapshots im ersten Dateiformat lassen sich nur untereinander vergleichen, über **Bericht exportieren**, und nicht erneut testen.

Im Terminal: `modelshot compare baseline latest`.

### Score für wiederholte Fragen

Der Durchschnitt über die Fragen, die bei jedem erneuten Test identisch sind. Diesen Score sollten Sie über die Zeit verfolgen.

Der Score einer Frage sind die erreichten geteilt durch die möglichen Punkte, gemittelt über ihre bewerteten Versuche. Alle bewerteten Fragen zählen gleich viel. Fragen ohne Bewertung bleiben außen vor. Lesen Sie den Score daher zusammen mit dem [Anteil bewerteter Antworten](#graded-coverage).

Ein Vergleich nutzt nur Versuche, die in beiden Durchläufen auf dieselbe Art bewertet wurden. **Alle bewerteten Antworten:** zeigt den Score jedes einzelnen Durchlaufs, wenn er davon abweicht.

Änderungen stehen in Prozentpunkten (**%-Punkte**). Bei sechs Fragen sinkt der Score um 16,7 %-Punkte, wenn eine Antwort alle Punkte verliert.

Im Terminal: `modelshot inspect SNAPSHOT` und `modelshot compare BASELINE LATEST`.

### Score für neue Fragen

Der Durchschnitt über die Fragen, die bei jedem Durchlauf wechseln. Er zeigt, ob eine Änderung auch jenseits der wiederholten Fragen besteht.

Zu neuen Antworten gibt es im früheren Durchlauf kein Gegenstück. Ein Vergleich gruppiert sie nach Kategorie, Fähigkeit und Schwierigkeit und gewichtet jede Gruppe nach der Zahl ihrer geplanten Fragen. Eine Gruppe zählt nur, wenn beide Durchläufe darin Bewertungen haben und alle auf dieselbe Art entstanden sind.

Einen exakten Test gibt es für neue Fragen nicht. Ein 95-%-Intervall setzt mindestens 12 bewertete Fragen pro Durchlauf voraus, mindestens zwei pro Gruppe und keine Frage, die in beiden Durchläufen vorkommt. **Gründlich** erfüllt das ohne Zusatzaufgaben, **Normal** nur mit einer festen [Schwierigkeit](#difficulty). Auch wenn die Scores kaum schwanken, gibt es kein Intervall.

Im Terminal: `modelshot compare BASELINE LATEST --fresh` zeigt auch die Antworten auf neue Fragen.

### Anteil bewerteter Antworten

Der Anteil der geplanten Antworten, die eine Bewertung haben. Antworten ohne Bewertung zählen nicht als falsch.

Bei **4/6 bewertet** und einem Score von 100,0 % sind zwei Ergebnisse unbekannt. Der Score kann in beide Richtungen verzerrt sein.

Häufige Ursachen sind [fehlgeschlagene Anfragen](#response-statuses), Freitextantworten, die auf eine [Beurteilung](#review-an-answer) warten, und Programme, die [nicht ausgeführt wurden](#code-execution).

Im Terminal: `modelshot inspect SNAPSHOT --only ungraded --list`.

### Reine Formatfehler

Zählt Antworten mit richtigem Inhalt im falschen Format. Sie gelten weiterhin als falsch.

Bei **Exakter Text** und **JSON-Felder** ermittelt Modelshot die endgültige Antwort, ohne die erwartete heranzuziehen, zum Beispiel aus fettem Text, einem Codeblock oder der letzten Zeile, und vergleicht danach beide.

- **Nur Formatfehler**: Die ermittelte Antwort stimmt überein.
- **Unklar**: Es ließ sich keine eindeutige endgültige Antwort ermitteln, etwa bei „42 oder 43“.

Steigt die Zahl zwischen zwei Durchläufen, prüfen Sie diese Antworten, bevor Sie den Rückgang als Verlust einer Fähigkeit deuten.

Im Terminal: `modelshot inspect SNAPSHOT` zeigt die Anzahl und `--skills` schlüsselt sie nach Fähigkeit auf.

### Aussagekraft des Vergleichs

Der exakte Test fragt, ob Gewinne und Verluste bei wiederholten Fragen Zufall sein können. Das 95-%-Intervall schätzt die Größe der Änderung.

**Exakter Test.** Der McNemar-Test zählt die Antworten, die die volle Punktzahl erreicht oder verloren haben. Der p-Wert ist die Wahrscheinlichkeit einer mindestens so ungleichen Aufteilung, in beide Richtungen, wenn Gewinne und Verluste gleich wahrscheinlich wären.

| Ergebnis | Bedeutung |
| --- | --- |
| **Unwahrscheinlich, falls sich nichts geändert hat** | p liegt auf oder unter der **5-%-Schwelle**. |
| **Nicht eindeutig** | p liegt darüber. Der Benchmark ist möglicherweise zu klein, um die Änderung zu erkennen. |
| **Nichts zu testen** | Keine Antwort hat die volle Punktzahl erreicht oder verloren. |
| **Kein exakter Test** | Mehrere Versuche pro Frage, keine vergleichbaren Antworten oder eine neu bewertete Kopie desselben Durchlaufs. |

Die kleinsten Aufteilungen, die die Schwelle erreichen, sind 6 zu 0, 8 zu 1 und 10 zu 2. Neun Verluste ohne Gewinn ergeben p = 0,0039.

**Exploratives 95-%-Intervall.** Es beruht auf 4.000 Bootstrap-Stichproben der wiederholten Fragen und berücksichtigt Teilpunkte. Enthält es die Null, ist die Richtung unsicher. Nötig sind mindestens 12 vergleichbare Fragen und eine gewisse Streuung zwischen ihnen.

Was das Ergebnis nicht zeigt:

- p ist nicht die Wahrscheinlichkeit, dass sich nichts geändert hat, und ein kleiner p-Wert beweist keine Änderung des Modells. Auch Einstellungen und Routing beeinflussen Antworten.
- **Nicht eindeutig** bedeutet nicht, dass sich nichts geändert hat.
- Die Schwelle gilt für einen einzelnen Vergleich. Bei vielen erneuten Tests liegen einige durch Zufall darunter.
- Fragen derselben Art können gemeinsam scheitern. Dadurch wirkt das Ergebnis belastbarer, als es ist.

Im Terminal: `modelshot compare BASELINE LATEST` zeigt das Ergebnis, die Anzahlen und p.

### Antwortraster

Eine Markierung für jede Antwort, zeilenweise nach Kategorie. Wählen Sie eine Markierung, um die Antwort zu öffnen.

| Markierung | Bedeutung |
| --- | --- |
| Rot mit Pfeil nach unten | **Score gesunken** als in der Vergleichsbasis |
| Grün mit Pfeil nach oben | **Score gestiegen** |
| Bernstein mit Strich | **Nicht mehr bewertet** |
| Grau mit Pluszeichen | **Jetzt bewertet** |
| Grau mit zwei Pfeilen | **Bewertungsart geändert**, die Scores werden daher nicht verglichen |
| Hellgrün mit Häkchen | **Volle Punktzahl** |
| Hellrot mit Kreuz | **Nicht alle Punkte** |
| Roter Umriss mit Linien | [Nur Formatfehler](#format-only-answers) |
| Gestrichelter Umriss | **Nicht bewertet** |

Die Legende zählt Versuche, die Zusammenfassung Fragen. Die Zahlen können daher abweichen. Verwenden Sie auf der Tastatur Tab, die Pfeiltasten und die Eingabetaste.

Im Terminal: `modelshot inspect SNAPSHOT --list`.

### Antworten

Zeigt die Antworten eines Snapshots oder bei einem Vergleich die auf wiederholte Fragen, mit Filtern nach Ergebnis.

**Geändert** zeigt Antworten, deren Score, Bewertung oder Bewertungsart sich geändert hat. **Antworten durchsuchen** durchsucht IDs, Kategorien und Fähigkeiten. Für den Text der Antworten verwenden Sie die [Suche](#search).

Bewegen Sie sich mit den Pfeiltasten nach oben und unten oder mit K und J. Ziehen Sie die Trennlinie, um die Breite der Liste zu ändern.

Im Terminal: `modelshot inspect SNAPSHOT --list`, mit `--only below` oder `--only ungraded`.

### Details einer Antwort

Die Frage, die erwartete Antwort, die erhaltene Antwort und der Grund für jeden verlorenen Punkt.

In einem Vergleich heben **Vorher** und **Nachher** die Unterschiede hervor. **Warum dieser Score** schlüsselt die Punkte nach Regel auf. Bei **Exakter Text** und **JSON-Felder** trennt es **Inhalt** und **Format**, und **Gelesen als** zeigt die ermittelte Antwort.

- **Metadaten der Antwort**: Status, gemeldetes Modell, Latenz, Token und Kosten.
- **Tests und Diagnose**: die Testfälle eines Programms und die Fehler der Sandbox.
- **Original und Verlauf der Beurteilungen**: frühere Bewertungen.

Eine vollständige Antwort ohne Score wartet auf eine [Beurteilung](#review-an-answer), oder ihr Programm wurde nicht [ausgeführt](#code-execution).

Im Terminal: `modelshot inspect SNAPSHOT --task ID`, mit `--text` für die vollständigen Texte.

### Status der Antworten

Was mit jeder Anfrage geschehen ist. Nur vollständige Antworten werden bewertet, fehlgeschlagene Anfragen zählen nicht als falsch.

| Status | Ursache |
| --- | --- |
| **Vollständig** | Die ganze Antwort ist angekommen. |
| **Fehlt** | Der Antwortbogen enthielt keine Antwort. |
| **Zeitüberschreitung** | Keine Antwort innerhalb des [Zeitlimits](#timeout). |
| **Ratenlimit** | Der Anbieter begrenzt die Anfragen. |
| **Übertragungsfehler** | Die Verbindung ist fehlgeschlagen. |
| **Fehler beim Anbieter** | Der Anbieter hat einen Fehler gemeldet. |
| **Antwort verweigert** | Der Anbieter hat eine Verweigerung oder einen Filter gemeldet. |
| **Abgeschnitten** | [Max. Ausgabe-Token](#output-token-cap) oder der Kontext des Modells ist ausgeschöpft. |
| **Eigenes Limit erreicht** | [Max. Anfragen](#max-requests) oder der [Kostenstopp](#stop-after-reported-usd) ist erreicht. |
| **Abgebrochen** | Sie haben den Durchlauf vor dieser Frage gestoppt. |
| **Unterbrochen** | Der Durchlauf endete, bevor die Antwort gespeichert war. |
| **Nicht gesendet** | Der Durchlauf stoppte nach vorherigen Fehlern. |
| **Verworfen** | Die Antwort enthielt Ihren API-Schlüssel. |
| **Nicht bestätigt** | Der Server hat nicht bestätigt, dass die Antwort vollständig ist. |
| **Ungültige Antwort** | Die Antwort war nicht lesbar oder größer als 32 KiB. |

> Eine fehlgeschlagene Anfrage wurde möglicherweise in Rechnung gestellt, vor allem nach **Zeitüberschreitung** oder **Unterbrochen**.

Lösungen finden Sie unter [Anfragen schlagen fehl](#requests-fail).

Im Terminal: `modelshot inspect SNAPSHOT --only ungraded`.

### Bewertung

Wie Punkte vergeben werden. Die meisten Antworten bewertet eine Regel, Freitextantworten eine Person oder ein Judge-Modell.

| Regel | Punkte |
| --- | --- |
| **Exakter Text** | 1, wenn jedes Zeichen übereinstimmt |
| **JSON-Felder** | 1 für die Menge der Schlüssel und 1 für jeden richtigen Wert |
| **Kurze Antwort** | 1, wenn die endgültige Antwort übereinstimmt |
| **Freitextantwort** | 1 für jedes erfüllte Kriterium |
| **Rust-Programm** | 1 für fehlerfreies Ausführen und 1 für jeden von 30 Tests |

Mitgelieferte Fragen zu JSON und Richtlinien verwenden **JSON-Felder**, die übrigen **Exakter Text**. Einzelheiten zu den Regeln stehen unter [Bewertungsart](#grading-method).

**Kurze Antwort (BBEH v1)** ist eine ältere Regel, die bestehende Benchmarks vergleichbar hält. Sie akzeptiert nur eine Antwort, die allein in der ersten Zeile oder nach den genauen Worten `The answer is` oder `The final answer is` steht, ohne Fettschrift.

Im Terminal: `modelshot inspect SNAPSHOT --task ID` zeigt die Punkte nach Regel.

### Antwort beurteilen

Bewertet eine Freitextantwort oder ersetzt eine automatische Bewertung. Die Beurteilung wird als neuer Snapshot gespeichert, das Original bleibt unverändert.

1. Wählen Sie unter **Antworten** eine Antwort mit dem Status **Vollständig**.
2. Wählen Sie **Antwort beurteilen**. Hat sie bereits eine Bewertung, heißt die Schaltfläche **Antwort beurteilen**.
3. Geben Sie Ihren Namen ein und für jedes Kriterium **Erfüllt** oder **Nicht erfüllt** mit einer Begründung.
4. Wählen Sie **Beurteilung speichern**.

Eine Antwort ohne Kriterien erhält alle Punkte oder keinen. Beurteilen Sie bei einem Vergleich dieselbe Frage in beiden Durchläufen, weil unterschiedlich entstandene Bewertungen nicht verglichen werden.

> Ihr Name und Ihre Begründungen werden im Snapshot gespeichert und erscheinen in vollständigen Berichten.

Im Terminal: `modelshot review SNAPSHOT` zeigt die wartenden Antworten und `--task ID` öffnet eine.

### Snapshot-Datei

Die Herkunft des Snapshots, die gemeldeten Kosten und die Prüfung seiner Datei.

- **Erstellt**: Zeitpunkt der Erstellung, Beurteilung oder Neubewertung in UTC.
- **Aufbau**: Fragen nach Art und Schwierigkeit. **6 wiederholt (2/2/2)** umfasst zwei Fragen pro Stufe.
- **Kosten**: die gemeldeten Kosten. Fehlen sie oder sind sie unvollständig, sehen Sie in Ihrem Konto beim Anbieter nach.
- **Art**: erster Durchlauf, erneuter Test, Beurteilung, Neubewertung oder Wiederherstellung.
- **Integrität**: **SHA-256 geprüft** bedeutet, dass der Inhalt zur Prüfsumme passt. Wer die Datei erstellt hat, zeigt das nicht.

Im Terminal: `modelshot inspect SNAPSHOT` zeigt diese Angaben und `modelshot verify SNAPSHOT` prüft die Datei.

### Offline neu bewerten

Wendet die automatischen Regeln erneut auf die gespeicherten Antworten an, ohne Anfragen zu senden oder Code auszuführen.

Ein neuer Snapshot wird nur gespeichert, wenn sich eine Bewertung ändert. Beurteilungen bleiben erhalten, fehlende Antworten bleiben ohne Bewertung.

Im Terminal: `modelshot regrade SNAPSHOT`.

### KI-Beurteilung

Ein zweites Modell, das Freitextantworten beurteilt. Es wird im Terminal gestartet, die App zeigt seine Urteile und Kosten.

```sh
modelshot judge FILE --task replay-007 \
    --provider ollama --model NAME
```

> Das Judge-Modell erhält die Frage, die erwartete Antwort, die Kriterien und die Antwort. In der Cloud braucht es `--allow-remote` und kann jede Anfrage in Rechnung stellen.

Der Text einer Antwort kann das Judge-Modell irreführen. Lesen Sie daher seine Begründungen unter **Warum dieser Score**. Ein unbrauchbares Urteil lässt die Bewertung unverändert. Die Kosten des Judge-Modells stehen getrennt von denen des Durchlaufs.

Im Terminal: `modelshot judge SNAPSHOT --task ID --provider PROVIDER --model MODEL`.

### Scores nach Fähigkeit

Score und Anteil bewerteter Antworten für jede Fähigkeit in einem Snapshot.

**Spannweite pro Frage** ist der mittlere Abstand zwischen dem besten und dem schlechtesten Versuch einer Frage. Dafür sind mehrere [Versuche](#attempts-per-task) nötig.

Bei **Schnell** steht jede Zeile für eine einzige Frage. Schließen Sie daraus nicht auf eine Fähigkeit.

**Möglicher Deckeneffekt · alle perfekt** und **Möglicher Bodeneffekt · alle null** markieren Fähigkeiten mit mindestens 12 Fragen, bei denen eine Änderung in eine Richtung nicht sichtbar wäre.

Im Terminal: `modelshot inspect SNAPSHOT --skills`.

### Modell und Einstellungen

Was vom Anbieter angefordert wurde und was er zurückgemeldet hat.

**Angefordert** zeigt die Einstellungen des Durchlaufs. **Nicht festgelegt** kennzeichnet Einstellungen, die dem Anbieter überlassen waren.

**Gemeldet** zeigt Modell, Version, Host und Token-Zahlen, die der Anbieter gemeldet hat. Bei Ollama kommen Digest und Quantisierung der Modelldatei hinzu. **Latenz** misst Modelshot selbst, Retries eingeschlossen. **Nicht gemeldet** bedeutet weder null noch ausgeschaltet.

Gleiche Namen und Versionen beweisen nicht, dass beide Durchläufe dasselbe Modell verwendet haben.

Im Terminal: `modelshot inspect SNAPSHOT`.

### Änderungen nach Fragengruppe

Vergleicht jede Kategorie der beiden Snapshots mit Änderung, Intervall und exaktem Test.

Eine Kategorie zählt nur vergleichbare Antworten. Ihr Score kann daher von dem des einzelnen Durchlaufs abweichen. Ein hohler Punkt hat kein Intervall. Zeigen Sie darauf, um den Grund zu sehen.

Verwenden Sie p für **Wiederholt, alle**. Für eine einzelne Kategorie gilt der Wert unter **Holm**, der das gleichzeitige Testen mehrerer Kategorien korrigiert. Wiederholte erneute Tests korrigiert er nicht.

Im Terminal: `modelshot compare BASELINE LATEST --details`.

### Grenzen eines Vergleichs

Nennt, was einen Vergleich verzerren kann: fehlende Bewertungen, abweichende Einstellungen und mehrfach vorkommende neue Fragen.

Bevor Sie eine Änderung melden, prüfen Sie den Anteil bewerteter Antworten, die abweichenden Einstellungen und die geänderten Antworten. Führen Sie später einen [erneuten Test](#recheck) durch, um zu sehen, ob sie bestehen bleibt.

| Hinweis | Bedeutung |
| --- | --- |
| **SIMULIERT** | Vorbereitete Antworten, kein echtes Modell. |
| **UNVOLLSTÄNDIG** | Antworten, die in der Vergleichsbasis bewertet waren, haben keine Bewertung mehr. |
| **ausgeschlossen** | Anzahl der Antworten, die nicht verglichen werden konnten. |
| **Umgekehrte Abfolge** | Vergleichsbasis und aktueller Snapshot sind vertauscht. |
| **Der zweite Durchlauf ist nicht direkt aus dem ersten entstanden** | Der aktuelle Snapshot ist kein erneuter Test dieser Vergleichsbasis. Die Fragen stimmen trotzdem überein. |
| **Beide Snapshots enthalten dieselben Antworten** | Einer ist eine neu bewertete oder beurteilte Kopie. Es gibt daher weder Test noch Intervall. |
| **Das Judge-Modell oder seine Einstellungen sind nicht in beiden Durchläufen gleich** | Verschiedene Judge-Modelle können dieselbe Antwort unterschiedlich bewerten. |
| **Die beiden Durchläufe wurden nicht von derselben Person beurteilt** | Verschiedene Personen können dieselbe Antwort unterschiedlich bewerten. |
| **Die Prompts der neuen Fragen überschneiden sich** | Einige neue Fragen kommen in beiden Durchläufen vor. Für neue Fragen gibt es daher kein Intervall. |
| **Die Zahl der Operationen in den neuen Fragen unterscheidet sich** | Die Mischung der neuen Fragen hat sich geändert. Orientieren Sie sich an den wiederholten. |
| **Die Scores für wiederholte und neue Fragen haben sich weiter voneinander entfernt** | Der Abstand ist um mindestens 5 Punkte gewachsen. Das allein zeigt nicht, dass das Modell die Fragen kannte. |

**Abweichende Einstellungen** zeigt die Werte beider Durchläufe. **Operationen der neuen Fragen nach Schwierigkeitsstufe** zählt die Arten neuer Fragen in jedem.

Im Terminal: `modelshot compare BASELINE LATEST --details`. Die Option `--method` vergleicht nur eine Bewertungsart.

### Bericht exportieren

Speichert einen Snapshot oder einen Vergleich als eine HTML-Datei, die sich offline in jedem Browser öffnen lässt.

| Option | Inhalt |
| --- | --- |
| **Alle Inhalte** | Fragen, Antworten, Einstellungen, Kosten und Beurteilungen |
| **Nur Gesamtwerte** | Scores, Anteil bewerteter Antworten und Hinweise, ohne Texte und Namen |

> Ein vollständiger Bericht enthält alles, was im Snapshot steht. Prüfen Sie ihn vor dem Weitergeben auf private Daten. Auch die Scores eines Berichts mit Gesamtwerten können einen Durchlauf erkennbar machen.

**Verlauf einschließen** ergänzt die Scores früherer vergleichbarer Snapshots. Ein Bericht lässt sich nicht erneut testen. Bewahren Sie den Snapshot auf.

Im Terminal: `modelshot export SNAPSHOT`, mit `--redact` für den Bericht mit Gesamtwerten.

### Bild teilen

Erstellt ein PNG des Ergebnisses, ohne Fragen und Antworten. Es wird nichts hochgeladen.

Wählen Sie **Teilen** und dann **Bild kopieren**, **Bild speichern…** oder **Text kopieren**. Das Bild zeigt die Scores, die Anzahl der Fragen, das Intervall, falls vorhanden, sowie Modell, Einstellungen und Zeit. Es ist immer auf Englisch.

- Ein simuliertes Ergebnis trägt den Vermerk **SIMULATED, NO REAL MODEL**.
- Der Name eines eigenen Benchmarks bleibt verborgen, solange Sie **Namen des Benchmarks anzeigen** nicht aktivieren.
- Serveradresse, Kosten und Namen der beurteilenden Personen fehlen.

Fügen Sie das Bild unter Linux ein, bevor Sie Modelshot schließen.

Im Terminal: `modelshot share SNAPSHOT`, mit `--baseline BASELINE` für einen Vergleich und `--copy` für die Zwischenablage.

## Benchmarks

### Seite „Benchmarks“

Zeigt die mitgelieferten Umfänge, Ihre Bibliothek und ein öffentliches Beispiel.

Wählen Sie einen Benchmark, um seine Fragen zu sehen. **Neuer Benchmark** öffnet den [Editor](#new-benchmark), **Benchmark importieren…** eine [Datei](#import-a-benchmark) und **Marketplace durchsuchen** zeigt [geteilte Benchmarks](#marketplace-page).

Im Terminal: `modelshot benchmark list`.

### Ihre Bibliothek

Die auf diesem Computer gespeicherten Benchmarks, mit einem Eintrag pro Version.

Wählen Sie einen Eintrag, um ihn anzusehen, auszuführen, zu bearbeiten oder zu exportieren. Zum Löschen entfernen Sie seine Datei `.modelshot-pack` aus `benchmarks` im [Datenordner](#data-folder). Snapshots behalten eine eigene Kopie der Fragen.

Im Terminal: `modelshot benchmark list` und `modelshot benchmark add FILE`.

### Benchmark importieren

Öffnet eine Benchmark-Datei oder eine Tabelle mit Fragen. Die Datei wird zuerst geprüft, enthaltener Code wird nicht ausgeführt.

| Datei | Ergebnis |
| --- | --- |
| `.modelshot-pack` | Öffnet eine [Vorschau](#preview-a-benchmark). **Zur Bibliothek hinzufügen** speichert eine Kopie. Limit: 4 MiB. |
| `.csv`, `.tsv`, `.txt` | [Importiert die Zeilen](#import-from-a-spreadsheet) als Fragen. Limit: 1 MiB. |
| `.xlsx`, `.ods`, `.numbers` | Nicht unterstützt. Speichern Sie die Tabelle zuerst als CSV. |

Eine fehlerhafte Datei wird mit Angabe des Grundes abgelehnt. **der SHA-256 der geteilten Benchmark-Datei stimmt nicht überein** bedeutet, dass die Datei nach dem Speichern geändert wurde. Bei **dieser Benchmark braucht eine neuere Version von Modelshot.** müssen Sie Modelshot aktualisieren.

Eine gültige Prüfsumme zeigt nicht, wer die Fragen geschrieben hat, ob die Antworten stimmen oder ob Sie sie weitergeben dürfen.

Im Terminal: `modelshot benchmark add FILE`.

### Öffentliches Beispiel

30 veröffentlichte Denkaufgaben aus BIG-Bench Extra Hard: mehrstufiges Rechnen, räumliches Denken und die Reihenfolge von Ereignissen.

Sie sind schwerer als die mitgelieferten Fragen. Ein Durchlauf verbraucht etwa 32.000 bis 36.000 Eingabe-Token. Die Fragen ändern sich nicht, einen Score für neue Fragen gibt es daher nicht.

- Bewertet wird mit [Kurze Antwort (BBEH v1)](#grading). Ergänzen Sie einen [System-Prompt](#system-prompt) wie `End your reply with one line in this form: The answer is: X` und behalten Sie ihn in jedem Durchlauf bei.
- Modelle haben diese Fragen möglicherweise im Training gesehen. Die Auswahl ist inoffiziell und klein, ihre Scores sind daher nicht mit veröffentlichten vergleichbar.

Lizenz: [CC BY 4.0](https://creativecommons.org/licenses/by/4.0/). Die räumlichen Fragen enthalten Text aus [SpatialEvalLLM](https://github.com/runopti/SpatialEvalLLM), Copyright (c) 2024 Yutaro Yamada, unter der [MIT-Lizenz](https://github.com/runopti/SpatialEvalLLM/blob/main/LICENSE). Behalten Sie beide Hinweise bei, wenn Sie die Fragen weitergeben.

Im Terminal: `modelshot snapshot --pack example`.

### Benchmark-Vorschau

Zeigt Fragen, erwartete Antworten, Bewertungsarten und Herkunftsangaben. Es wird nichts gesendet.

**In neuem Snapshot verwenden** wählt den Benchmark für einen Durchlauf und **Bearbeiten** öffnet eine Kopie im [Editor](#benchmark-editor). **Quelle und Prüfung** zeigt Herkunft und Prüfsumme.

Um nur einen Teil der Fragen auszuführen, wählen Sie **Bearbeiten**, deaktivieren Sie die übrigen und wählen Sie **Neue Version speichern**.

Im Terminal: `modelshot benchmark show NAME --questions`.

### Benchmark exportieren

Speichert einen Benchmark als Datei für einen anderen Computer. Es wird nichts hochgeladen.

Öffnen Sie die Vorschau und wählen Sie **Kopie weitergeben** › **Benchmark exportieren…**. Die andere Person wählt **Benchmark importieren…**.

> Die Datei enthält alle Fragen und erwarteten Antworten als Klartext. Prüfen Sie sie auf private Daten. Öffentlich gewordene Fragen können in die Trainingsdaten von Modellen gelangen.

Im Terminal: `modelshot benchmark export NAME --out FILE`.

## Marketplace

### Seite „Marketplace“

Zeigt Benchmarks, die andere geteilt haben. Ansehen und Herunterladen sind kostenlos und brauchen kein Konto.

Wählen Sie eine Zeile, um die Details zu sehen. **Downloads** zeigt die letzten 30 Tage. Eine Durchschnittsbewertung setzt mindestens fünf Bewertungen voraus. Beides sagt nichts darüber aus, ob die Antworten stimmen.

> Der Server `api.modelshot.dev` erhält Ihre Netzwerkadresse und die Anfragen nach Listen und Dateien. Er zählt Downloads pro Tag, ohne festzuhalten, von wem sie stammen. Es werden kein API-Schlüssel, kein Snapshot und kein Benchmark von Ihnen gesendet.

Die Liste wird für die Offline-Nutzung gespeichert und neu geladen, wenn sie älter als einen Tag ist. **Aktualisieren** lädt sie sofort. Vor dem Öffnen dieser Seite wird nichts abgerufen.

Um eine andere Liste zu verwenden, setzen Sie `MODELSHOT_MARKETPLACE` vor dem Start von Modelshot auf einen Ordner oder eine Adresse mit `https`. Siehe [Befehle für den Marketplace](#marketplace-commands).

Im Terminal: `modelshot marketplace list`.

### Geteilte Benchmarks suchen

Filtert die Liste auf diesem Computer nach Text, Sprache und Thema.

Durchsucht werden Titel, Beschreibung, Autor, Themen und Fähigkeiten, nicht aber die Fragen. Alle Wörter müssen vorkommen, Akzente spielen keine Rolle. Die Liste lässt sich nach Datum, Downloads oder Bewertung sortieren.

Im Terminal: `modelshot marketplace list --search WORDS`, mit `--topic NAME`, `--language en` oder `--sort recent-downloads`.

### Details zum Benchmark

Autor, Lizenz, Fähigkeiten und eine Beispielfrage eines geteilten Benchmarks.

- **Autor** ist der Name, den die veröffentlichende Person angegeben hat. **Veröffentlicht von** ist das GitHub-Konto.
- **Alle Fragen ansehen** zeigt sie mit ihren erwarteten Antworten. Lesen Sie sie, bevor Sie sich auf einen Score verlassen.
- **Früherer Autor** nennt die Quelle eines angepassten Benchmarks, dessen Lizenz weiterhin gilt.

Im Terminal: `modelshot marketplace show NAME`.

### Geteilten Benchmark herunterladen

Vergleicht die Datei mit der Liste und speichert sie in Ihrer Bibliothek.

Wählen Sie **Herunterladen** und dann **In neuem Snapshot verwenden**. Der Benchmark funktioniert danach auch offline. Eine neue Version wird neben der bisherigen gespeichert. Nur Snapshots derselben Version sind vergleichbar.

Weicht die Datei von der Liste ab, wird nichts gespeichert. Wählen Sie **Aktualisieren** und versuchen Sie es erneut. Weicht sie weiterhin ab, [melden Sie den Benchmark](#report-a-shared-benchmark).

Im Terminal: `modelshot marketplace get NAME`.

## Benchmarks veröffentlichen und bewerten

### Bei einem Marketplace anmelden

Anmeldung mit GitHub, um Benchmarks zu veröffentlichen und zu bewerten. Modelshot sieht Ihr Passwort nie.

1. Wählen Sie **Marketplace** › **Anmelden** › **Weiter mit GitHub**.
2. Wählen Sie **Code kopieren und GitHub öffnen** und fügen Sie den Code unter `https://github.com/login/device` ein.
3. Bestätigen Sie **Modelshot Marketplace** und kehren Sie zur App zurück.

> Geben Sie nur einen Code ein, den Sie selbst angefordert haben. Ein Code von jemand anderem gibt dieser Person Zugriff in Ihrem Namen.

Der Marketplace erhält Ihren GitHub-Namen, die Kontonummer und das Registrierungsdatum. App und Terminal teilen sich die Sitzung, die 90 Tage gilt. **Überall abmelden** beendet alle Sitzungen.

Im Terminal: `modelshot marketplace login` und `modelshot marketplace logout`.

### Marketplace-Konto

Ihre veröffentlichten Benchmarks, Bewertungen und namentlichen Meldungen mit ihrem Status.

- **Zurückziehen…** verhindert weitere Downloads einer Version. Bereits heruntergeladene Kopien bleiben bestehen, und die Versionsnummer kann nicht erneut verwendet werden.
- **Konto löschen** entfernt Ihren Namen, Ihre Bewertungen und Ihre veröffentlichten Benchmarks endgültig. Die Namen einmal öffentlicher Benchmarks bleiben reserviert. Dateien auf diesem Computer sind nicht betroffen.

Im Terminal: `modelshot marketplace account`, `modelshot marketplace withdraw NAME VERSION` und `modelshot marketplace delete-account`.

### Benchmark veröffentlichen

Macht einen Benchmark mit allen Fragen und erwarteten Antworten öffentlich. Gesendet wird er erst mit der Schaltfläche zum Veröffentlichen.

> Entfernen Sie vorher personenbezogene und vertrauliche Daten. Das Zurückziehen einer Version entfernt keine Kopien, die andere heruntergeladen haben.

1. Speichern Sie den Benchmark in [Ihrer Bibliothek](#your-library).
2. Öffnen Sie seine Vorschau und wählen Sie **Kopie weitergeben** › **Im Marketplace veröffentlichen…**.
3. Füllen Sie Titel, Beschreibung, Themen und Lizenz aus und bestätigen Sie beide Kästchen.
4. Wählen Sie **Veröffentlichen**.

| Lizenz | Bedingungen |
| --- | --- |
| `CC-BY-4.0` | Namensnennung. Voreinstellung. |
| `CC0-1.0` | Keine. |
| `CC-BY-SA-4.0` | Namensnennung und dieselbe Lizenz für Bearbeitungen. |
| `MIT` | Copyright- und Lizenzhinweis beibehalten. |
| `Apache-2.0` | Hinweise beibehalten. Enthält eine Patentlizenz. |

Veröffentlichen Sie nur, was Sie weitergeben dürfen. Frühere Autoren und Bedingungen bleiben in der Datei.

Ihre ersten Versionen warten auf die Freigabe durch die Moderation. Eine veröffentlichte Version lässt sich nicht ändern. Um sie zu korrigieren, veröffentlichen Sie eine höhere. Limits: 1 MB pro Datei, 10 MB pro Konto und 10 Versionen am Tag.

Im Terminal: `modelshot marketplace prepare` erstellt die Datei und `modelshot marketplace publish` sendet sie.

### Geteilten Benchmark bewerten

Ein bis fünf Sterne und ein optionaler Kommentar, öffentlich unter Ihrem GitHub-Namen.

Ihr GitHub-Konto muss mindestens 30 Tage alt sein, und eigene Benchmarks können Sie nicht bewerten. Sie können die Bewertung später ändern oder löschen. Neue Bewertungen erscheinen manchmal erst nach etwa zehn Minuten.

Im Terminal: `modelshot marketplace rate`, `modelshot marketplace unrate` und `modelshot marketplace ratings`.

### Geteilten Benchmark melden

Meldet der Moderation falsche Antworten, kopierte Inhalte, private Daten oder schädliche Inhalte. Ein Konto ist nicht nötig.

Wählen Sie **Problem melden** und einen Grund und nennen Sie die Frage. Die veröffentlichende Person sieht nicht, von wem die Meldung kommt. Wenn Sie angemeldet sind, deaktivieren Sie **Mit meinem GitHub-Namen senden**, um Ihren Namen wegzulassen. Meldungen ohne Namen lassen sich später nicht löschen.

Im Terminal: `modelshot marketplace report` und `modelshot marketplace unreport`.

### Seite „Moderation“

Dient der Freigabe neuer Benchmarks und der Bearbeitung von Meldungen. Nur die Moderation sieht sie.

- **Wartet auf Freigabe**: Lesen Sie alle Fragen, damit **Freigeben** verfügbar wird. Die Freigabe gilt nur für die gelesene Datei.
- **Meldungen**: **Ausblenden…** entfernt die Version und schließt ihre Meldungen. **Meldungen schließen** lässt sie öffentlich.
- **Konto schließen…** blendet alles aus, was das Konto veröffentlicht hat, und sperrt es.

> Diese Entscheidungen lassen sich nicht rückgängig machen. Die betroffene Person sieht den Grund, den Sie angeben.

Im Terminal: `modelshot marketplace moderate`.

## Benchmark erstellen

### Neuer Benchmark

Schreiben Sie eigene Fragen. Die Auswahl legt die Bewertungsart der ersten fest, jede Frage lässt sich später ändern.

| Auswahl | Für |
| --- | --- |
| **Kurze Antworten** | Wörter, Zahlen oder Auswahloptionen wie `Paris`, `85` oder `B` |
| **Freitextantworten** | Freitext, den eine Person oder ein Judge-Modell bewertet |
| **JSON-Antworten** | Mehrere Werte auf einmal |

**Fragen aus einer Tabelle einfügen** importiert eine [Tabelle](#import-from-a-spreadsheet). **Beispiel bearbeiten** öffnet drei fertige Fragen.

Im Terminal: `modelshot benchmark new --out quiz.json`.

### Benchmark-Editor

Zum Schreiben und Ändern von Fragen auf diesem Computer. Ein Benchmark enthält bis zu 50.

1. Geben Sie einen **Name** aus Buchstaben von A bis Z, Ziffern, Bindestrichen, Unterstrichen oder Punkten ein.
2. Schreiben Sie jede [Frage mit ihrer Antwort](#question-and-answer) und wählen Sie eine [Bewertungsart](#grading-method).
3. Testen Sie Antworten mit [Antwort ausprobieren](#test-an-answer).
4. Wählen Sie [Benchmark speichern](#save-a-benchmark).

Alle Fragen zählen gleich viel. Verwenden Sie mindestens 6 Fragen, damit der [exakte Test](#interpreting-score-changes) seine Schwelle erreichen kann, und mindestens 12 für ein 95-%-Intervall.

Der Entwurf übersteht einen Seitenwechsel, ist aber erst nach dem Speichern dauerhaft vorhanden. Nicht ausgewählte Fragen fehlen in der gespeicherten Version.

Im Terminal: `modelshot benchmark edit NAME --out quiz.json`, dann `modelshot benchmark save quiz.json`.

### Frage und Antwort

Der Text, den das Modell erhält, und die Antwort, die der Bewertung dient.

Das Modell sieht nur die Frage und den [System-Prompt](#system-prompt). Nennen Sie alle Angaben, die Einheit, die Rundung und die Form der Antwort.

| Unvollständig | Vollständig |
| --- | --- |
| `When does the parcel arrive?` | `A parcel leaves on Friday and arrives 3 working days later. Do not count the day it leaves. On which weekday does it arrive?` |

**Erklärung (optional)** erscheint in den Ergebnissen unter der erwarteten Antwort.

> Wer den Benchmark, einen Snapshot oder einen vollständigen Bericht hat, kann die Antworten und Erklärungen lesen.

Limits: 96 KiB für eine Frage, 8 KiB für eine Antwort und 4 KiB für eine Erklärung.

Im Terminal: die Felder `question`, `answer` und `explanation` des Bogens. Siehe [Befehle für Benchmarks](#benchmark-commands).

### Bewertungsart

Die Regel, nach der eine Frage bewertet wird. Jede Frage kann eine eigene haben, und alle zählen gleich viel.

**Kurze Antwort** sucht die endgültige Antwort und vergleicht sie. Erkannt werden `The answer is: 42`, `Answer: 42`, `\boxed{42}` und die Entsprechungen auf Spanisch, Französisch, Deutsch, Portugiesisch und Italienisch. Ohne eine solche Kennzeichnung muss die Antwort allein in der ersten oder letzten Zeile stehen oder in einem einfachen Satz wie `The capital of France is Paris.`

| Erwartet | Antwort | Punkt |
| --- | --- | --- |
| `Paris` | `It lies on the Seine. The answer is: paris.` | Ja |
| `Paris` | `The answer is: Paris, France` | Nein, ein Wort zu viel |
| `Velázquez` | `The answer is: Velazquez` | Nein, Akzent fehlt |
| `42` | `The answer is: 42 or 43` | Nein, zwei Antworten |
| `42` | `The answer is: 42. No, wait: 41` | Nein, zurückgenommen |
| `1000` | `The answer is: 1,000` | Ja |
| `0.25` | `The answer is: 1/4` | Ja, gleicher Wert |
| `08:30` | `The answer is: 8:30 AM` | Ja |
| `85 minutes` | `85` | Nein, außer die Frage nennt die Einheit |
| `85 minutes` | `1 hour 25 minutes` | Ja, außer die Frage verlangt Minuten |
| `B` | Der Text der Option B | Ja |
| `3.10` als Version | `3.1` | Nein |

Groß- und Kleinschreibung, ein Punkt am Ende, Fettschrift und das Format von Zahlen und Daten spielen keine Rolle. Verlangt die Frage eine Form wie `YYYY-MM-DD`, gilt nur diese. Schreiben Sie in der erwarteten Antwort Tausender ohne Trennzeichen und Dezimalzahlen mit Punkt.

**Modell auffordern, die Antwort mit „The answer is: …“ zu beenden** ergänzt die Frage um diese Anweisung auf Englisch. Deaktivieren Sie das Kästchen, wenn Ihre Frage den Schluss bereits vorgibt.

**Exakter Text** verlangt, dass jedes Zeichen übereinstimmt, auch Groß- und Kleinschreibung, Leerzeichen und Zeilenumbrüche. Weisen Sie das Modell an, nur mit der Antwort zu antworten.

**JSON-Felder** erwartet ein einzelnes JSON-Objekt ohne Codeblock und ohne weiteren Text. Die richtige Menge der Schlüssel ergibt einen Punkt, jeder richtige Wert einen weiteren. `135`, `135.0` und `"135"` sind verschiedene Werte, die Reihenfolge der Schlüssel ist beliebig. Ein Objekt hat 1 bis 12 Felder.

**Freitextantwort** wird später von einer [Person](#review-an-answer) oder einem [Judge-Modell](#ai-judge) bewertet. Formulieren Sie 1 bis 12 Kriterien, die sich mit Ja oder Nein beantworten lassen, etwa `Names the two causes`.

Im Terminal: das Feld `rule` des Bogens mit `short`, `exact`, `json` oder `written`.

### Antwort ausprobieren

Bewertet eine Beispielantwort nach der Regel der Frage. Das Beispiel wird weder gesendet noch gespeichert.

Testen Sie richtige Antworten in mehreren Schreibweisen und auch plausible falsche. Scheitert eine richtige, formulieren Sie die Frage genauer oder ändern Sie die [Bewertungsart](#grading-method).

Nicht verfügbar für **Freitextantwort**. Bei einer Frage mit mehreren Varianten wird **Variante 1** getestet.

Im Terminal: `modelshot benchmark try FILE --question 3 --answer TEXT`.

### Thema, Stufe und ID

Angaben, nach denen Fragen in den Ergebnissen gruppiert werden. Sie gehen nicht an das Modell und beeinflussen die Bewertung nicht.

| Feld | Zweck | Standard |
| --- | --- | --- |
| **Thema** | Gruppiert Scores nach Sachgebiet | `general` |
| **Fähigkeit** | Unterteilt ein Thema weiter | `general` |
| **Stufe** | Ihre Einschätzung: 1 leicht, 2 mittel, 3 schwer | 2 |
| **ID** | Bezeichnet die Frage in Dateien und Befehlen | `question-1` |

Im Terminal: die Felder `topic`, `skill`, `level` und `id` des Bogens.

### Aus einer Tabelle importieren

Übernimmt Fragen aus einer Tabelle, in der die Frage in einer Spalte und die Antwort in der nächsten steht.

1. Wählen Sie **Aus einer Tabelle einfügen** und fügen Sie beide Spalten ein, oder wählen Sie **CSV-Datei auswählen…**.
2. Prüfen Sie die Vorschau und wählen Sie **Hinzufügen**.

Eine dritte Spalte wird unabhängig von ihrer Überschrift als Erklärung gespeichert. Sie geht nicht an das Modell, Antwortoptionen müssen daher in der Frage stehen.

- Speichern Sie Dateien aus Excel, Numbers und OpenDocument zuerst als CSV in UTF-8.
- Überschriften wie `Question` und `Answer` oder `Pregunta` und `Respuesta` werden erkannt. Eine Spalte mit Zeilennummern wird ausgelassen.
- Setzen Sie eine Zelle in doppelte Anführungszeichen, wenn sie ein Trennzeichen oder einen Zeilenumbruch enthält.
- Zeilen ohne Frage oder Antwort werden ausgelassen und gezählt.

Bei **Freitextantwort** enthält die zweite Spalte die Kriterien, bei **JSON-Felder** das JSON-Objekt.

Im Terminal: `modelshot benchmark new --from FILE`.

### Varianten einer Frage

Mehrere Varianten jeder Frage, damit ein erneuter Test auch neue Fragen stellen kann.

Aktivieren Sie sie unter **Weitere Optionen** › **Mehrere Varianten jeder Frage schreiben**. Das gilt für den ganzen Benchmark. Eine Variante wird in jedem Durchlauf wiederholt, eine andere wechselt und zählt als [neue Frage](#fresh-score). Jeder Durchlauf sendet daher doppelt so viele Anfragen.

Schreiben Sie 3 bis 128 gleich schwere Varianten, die sich nur in den Angaben unterscheiden. Bei drei wechseln sich die beiden neuen ab.

Im Terminal: `modelshot benchmark new --rotating --out quiz.json`.

### Version und Herkunftsangaben

Die Versionsnummer sowie Autor, Quelle, Lizenz und Auswahlverfahren des Benchmarks.

Jede gespeicherte Änderung braucht eine neue **Version**, der Editor schlägt die nächste vor. Snapshots verschiedener Versionen sind nicht vergleichbar, auch wenn sich nur die Herkunftsangaben geändert haben.

Füllen Sie die Herkunftsangaben aus, bevor Sie den Benchmark weitergeben. Haben Sie Fragen angepasst, nennen Sie den ursprünglichen Autor und prüfen Sie, ob die Lizenz das erlaubt.

Im Terminal: die Felder `version`, `author`, `source`, `license` und `selection` des Bogens.

### Benchmark speichern

Prüft den Entwurf und speichert ihn als neue Version in Ihrer Bibliothek.

Fehlt etwas, markiert der Editor das Feld und **Zum Problem gehen** führt dorthin. Gespeicherte Versionen werden nie überschrieben.

- **Das Komma kann Tausender oder Dezimalstellen trennen. Schreiben Sie die Zahl ohne Komma, oder mit einem Punkt vor den Dezimalstellen.** Schreiben Sie `1234` oder `1.234` statt `1,234`.
- **Das kann nicht als kurze Antwort geprüft werden.** Verwenden Sie eine Zeile oder ändern Sie die [Bewertungsart](#grading-method).
- **Ein Benchmark enthält höchstens 50 Fragen. Entfernen Sie einige.** Teilen Sie die Fragen auf mehrere Benchmarks auf.

Geprüft wird die Form, nicht die Richtigkeit Ihrer Antworten. Korrigieren Sie sie, bevor Sie eine Reihe beginnen, denn mit einer neuen Version beginnt eine neue Reihe.

Im Terminal: `modelshot benchmark check FILE` und `modelshot benchmark save FILE`.

## Einstellungen und Extras

### Seite „Einstellungen“

Sprache, Darstellung und Startverhalten der App. Änderungen gelten sofort und wirken sich nicht auf Snapshots oder Anfragen aus.

Die Einstellungen eines Durchlaufs finden Sie unter [Neuer Snapshot](#new-snapshot). Mit [Als Standard speichern](#save-defaults) bleiben sie erhalten.

Im Terminal: `modelshot config` enthält die Standardwerte eines Durchlaufs. Die Einstellungen dieser Seite gelten nur für die App.

### Sprache

Die Sprache der App und des Handbuchs. Voreingestellt ist Englisch, unabhängig von der Systemsprache.

Fragen und Antworten bleiben in der Sprache, in der sie geschrieben wurden. Gespeicherte Dateien, Berichte und das Terminal sind auf Englisch. Die an ein Modell gesendeten Fragen ändern sich mit dieser Einstellung nicht.

### Textgröße

Vergrößert oder verkleinert Schrift und Bedienelemente, von 80 % bis 200 %. Der Standardwert ist 110 %.

Verwenden Sie Strg mit `+`, `-` oder dem Mausrad und Strg+`0` zum Zurücksetzen. **Automatisch** wählt eine Größe passend zur Höhe des Bildschirms.

### Design

Heller Modus, dunkler Modus oder das Design des Systems. Unter Linux verwendet die letzte Option immer helle Farben.

### Seitenleiste

Zeigt Namen neben den Symbolen, wenn Platz ist, oder nur Symbole. Strg+B wechselt zwischen beidem.

Kommen die Namen nicht zurück, verbreitern Sie das Fenster, verringern Sie die [Textgröße](#text-size) oder schließen Sie das Handbuch.

### Bewegung reduzieren

Schaltet Animationen aus. Die Option ist standardmäßig deaktiviert und folgt nicht der Einstellung des Systems.

### Startseite

Die Seite, die beim Start von Modelshot erscheint. Voreingestellt ist die Liste der Snapshots.

### Fenstergröße wiederherstellen

Öffnet das Fenster in seiner letzten Größe. Ist die Option aus, verwendet die App eine Standardgröße für den Bildschirm.

### Standard wiederherstellen

Setzt alle Einstellungen dieser Seite auf einmal zurück, ohne Rückfrage.

Snapshots, Benchmarks, Schlüssel, Vergleichsbasis, gespeicherte Modelle und Profile bleiben erhalten, ebenso die Standardwerte eines Durchlaufs.

Im Terminal: `modelshot config --reset` setzt dagegen die Standardwerte eines Durchlaufs zurück.

### Menü „Extras“

Öffnet Dateien, startet den Rundgang und das Offline-Beispiel, baut den Index neu auf und zeigt Version und Lizenz.

**Offline-Beispiel ausführen** vergleicht zwei simulierte Snapshots. Sie liegen unter `examples` im [Datenordner](#data-folder) und können gelöscht werden.

Im Terminal: `modelshot demo`, `modelshot history --rebuild` und `modelshot --version`.

### Tastenkombinationen

Tastenkombinationen richten sich nach dem Zeichen, das eine Taste schreibt, und funktionieren mit jeder Tastaturbelegung. Keine startet einen Durchlauf.

| Aktion | Tasten |
| --- | --- |
| Neuer Snapshot | Strg+N |
| Suche | Strg+K oder Strg+F |
| Snapshots, Benchmarks, Zeitplan, Marketplace | Strg+1 bis Strg+4 |
| Datei öffnen | Strg+O |
| Einstellungen | Strg+, |
| Zurück und vorwärts | Alt+Links und Alt+Rechts |
| Tabs eines Ergebnisses | 1, 2 und 3 |
| Nächste und vorherige Antwort | Unten oder J, Oben oder K |
| Seitenleiste | Strg+B |
| Textgröße | Strg+`+`, Strg+`-` und Strg+`0` |
| Hilfe zum aktiven Element | F1 |
| Liste der Tastenkombinationen | Strg+/ |

Verwenden Sie unter macOS die Befehlstaste, auch für zurück und vorwärts. Hat Ihre Tastatur keine eigene Taste für `/`, geben Sie das Zeichen wie gewohnt ein: Auf einer deutschen Tastatur ist die letzte Kombination Strg+Umschalt+7.

### Index neu aufbauen

Liest alle Snapshot-Dateien erneut und baut die Liste neu auf. Die Dateien werden nicht verändert.

Verwenden Sie dies, wenn ein Snapshot in der Liste fehlt oder die App **Index nicht verfügbar. Die lokalen Dateien werden direkt gelesen.** meldet. Aufgeführt werden nur Dateien mit der Endung `.modelshot`, die direkt in `snapshots` liegen.

Im Terminal: `modelshot history --rebuild`.

## Dateien und Datenschutz

### Datenordner

Hier speichert Modelshot Snapshots, Benchmarks und Einstellungen. Beim Deinstallieren der App bleibt der Ordner erhalten.

| System | Speicherort |
| --- | --- |
| Windows | `%LOCALAPPDATA%\Modelshot\data` |
| macOS | `~/Library/Application Support/io.github.occarjlg6.Modelshot` |
| Linux | `~/.local/share/modelshot` oder unter `XDG_DATA_HOME` |

| Name | Inhalt |
| --- | --- |
| `snapshots` | Eine Datei pro Snapshot |
| `benchmarks` | Ihre Bibliothek |
| `exports` | Berichte, Bilder und Antwortbögen |
| `examples`, `recovered` | Simulierte Beispiele und Dateien wiederhergestellter Durchläufe |
| `marketplace` | Gespeicherte Liste und Sitzung |
| `preferences.json`, `saved.json`, `interface.json` | Standardwerte, gespeicherte Modelle und Profile sowie Einstellungen der App |
| `history.sqlite3` | Index der Liste, der neu aufgebaut werden kann |

Um einen anderen Ordner zu verwenden, setzen Sie `MODELSHOT_HOME` auf einen vollständigen Pfad, bevor Sie die App oder einen Befehl starten:

```sh
export MODELSHOT_HOME="$HOME/modelshot-work"
modelshot-desktop
```

Verwenden Sie in PowerShell `$env:MODELSHOT_HOME = "$HOME\modelshot-work"`.

Im Terminal: `modelshot paths`.

### Daten sichern oder verschieben

Kopieren Sie den Datenordner, während Modelshot geschlossen ist. Eine automatische Sicherung gibt es nicht.

Für den Umzug auf einen anderen Computer installieren Sie dort dieselbe oder eine neuere Version, starten und schließen sie einmal und kopieren die Dateien in ihren Datenordner.

- Lassen Sie `marketplace` weg, weil die Sitzungsdatei Zugriff auf Ihr Konto gibt, ebenso `history.sqlite3`, das neu aufgebaut wird.
- Gespeicherte API-Schlüssel liegen im Passwortspeicher des Systems. Geben Sie sie auf dem neuen Computer erneut ein.
- Lassen Sie den Ordner auf einem lokalen Datenträger. Manche Netzlaufwerke unterstützen die Dateisperren nicht, die ein Durchlauf braucht.

> Die Dateien sind nicht verschlüsselt. Wer die Kopie lesen kann, kann auch die Fragen und Antworten lesen.

Im Terminal: `modelshot verify FILE` prüft einen kopierten Snapshot.

### Private Daten

Modelshot erhebt keine Nutzungsdaten. Ihre Daten bleiben bis auf die hier genannten Verbindungen auf diesem Computer.

| Aktion | Was gesendet wird |
| --- | --- |
| Durchlauf in der Cloud | Fragen, System-Prompt, Einstellungen und Schlüssel an den Anbieter |
| Lokaler Server | Fragen, System-Prompt und Einstellungen. Der Server kann sie weiterleiten. |
| **Modelle laden** | Eine Anfrage nach der Liste, bei Cloud-Anbietern mit Schlüssel |
| [Judge-Modell](#ai-judge) | Frage, erwartete Antwort, Kriterien und Antwort an den Anbieter des Judge-Modells |
| **Marketplace** | Anfragen nach Listen und Dateien und was Sie veröffentlichen, bewerten oder melden |

Snapshots, Berichte und Benchmarks sind unverschlüsselte Dateien. Ein Snapshot enthält Fragen, Antworten, System-Prompt, Einstellungen und Kosten. Nur ein [Bericht mit Gesamtwerten](#export-a-report) lässt sie weg.

Modelshot speichert oder sendet keinen Text, in dem es einen Ihrer API-Schlüssel erkennt, und verwirft Antworten, die einen enthalten. Es erkennt nur vollständige Schlüssel. Widerrufen Sie daher jeden Schlüssel, der bekannt geworden sein könnte.

Melden Sie Sicherheitslücken vertraulich über die [Sicherheitsseite](https://github.com/occarjlg6/modelshot/security).

### Beschädigte Einstellungen

Lässt sich eine Einstellungsdatei nicht lesen, behält Modelshot sie und startet mit Standardwerten. Snapshots sind nicht betroffen.

Wählen Sie für `preferences.json` **Alte Datei behalten und Standard wiederherstellen**, für `saved.json` **Details** › **Alte Datei behalten und neu beginnen**. Die alte Datei kommt in einen Ordner im [Datenordner](#data-folder), wo Sie sie mit einem Texteditor öffnen können. Eine beschädigte `interface.json` wird ohne Meldung ersetzt.

Im Terminal: `modelshot config --reset` und `modelshot saved reset`.

## Befehlszeile

### Grundlagen der Befehlszeile

Der Befehl modelshot führt Benchmarks aus und liest dieselben Dateien wie die App. Eine grafische Oberfläche ist nicht nötig.

```sh
modelshot demo
modelshot snapshot --model mock:perfect --seed 42
modelshot history
```

`modelshot COMMAND --help` erklärt alle Optionen eines Befehls. Derselbe Text steht in der [Befehlsreferenz](https://modelshot.dev/docs/command-line/reference/) auf Englisch.

**Namen von Snapshots.** Wo ein Befehl einen `SNAPSHOT` erwartet, geben Sie eine Datei, die ersten Zeichen einer ID (mindestens vier), `latest` oder `baseline` an.

**Erlaubnis.** Cloud-Anbieter verlangen `--allow-remote`. Befehle fragen nicht nach. Mit `--dry-run` sehen Sie die Anfragen vorab.

**Dateien.** Vorhandene Dateien werden nie überschrieben. Ohne `--out` landen Snapshots im [Datenordner](#data-folder).

**Exit-Codes**

| Code | Bedeutung |
| --- | --- |
| 0 | Erfolg. Ein Durchlauf gilt als erfolgreich, wenn mindestens eine Antwort vollständig ist. |
| 1 | Der Befehl oder eine verlangte Prüfung ist fehlgeschlagen. |
| 2 | Ungültige Argumente. |
| 130 | Mit Strg+C gestoppt, oder das lesende Programm wurde geschlossen. |

Ergebnisse gehen an die Standardausgabe, Fehler und Fortschritt an die Standardfehlerausgabe.

**Umgebungsvariablen**

| Variable | Zweck |
| --- | --- |
| `MODELSHOT_HOME` | Vollständiger Pfad des [Datenordners](#data-folder) |
| `MODELSHOT_MARKETPLACE` | Ordner oder Adresse mit `https` eines anderen [Marketplace](#marketplace-page) |
| `ANTHROPIC_API_KEY`, `OPENAI_API_KEY`, `GEMINI_API_KEY`, `OPENROUTER_API_KEY` | [API-Schlüssel](#api-key) |

### Befehle zum Einrichten

Richten den Datenordner ein, legen Standardwerte für neue Snapshots fest und zeigen das Handbuch.

| Befehl | Zweck |
| --- | --- |
| `init` | Erstellt den Datenordner und zeigt seinen Pfad |
| `paths` | Zeigt, wo Dateien liegen. `--only snapshots` gibt einen einzelnen Pfad aus. |
| `config` | Zeigt oder ändert die [Standardwerte](#save-defaults). `--reset` stellt sie wieder her. |
| `demo` | Erstellt und vergleicht zwei simulierte Snapshots |
| `manual` | Zeigt einen Abschnitt, durchsucht das Handbuch oder speichert es mit `--out FILE.pdf` |

```sh
modelshot config --provider ollama --model llama3.2
modelshot manual output token cap
```

### Befehle zum Erstellen und Wiederholen

Führen einen Benchmark einmal aus, wiederholen einen Snapshot oder wiederholen ihn nach Zeitplan.

| Befehl | Zweck |
| --- | --- |
| `snapshot` | Führt einen Benchmark aus und speichert das Ergebnis |
| `recheck SNAPSHOT` | Führt ihn erneut aus und zeigt den Vergleich |
| `watch SNAPSHOT` | Wiederholt ihn in festen Abständen, solange das Terminal geöffnet ist |
| `prepare` | Erstellt einen Antwortbogen für den [manuellen Import](#manual-import) |
| `import` | Bewertet einen ausgefüllten Bogen |

```sh
modelshot snapshot --provider openai --model MODEL_ID --dry-run
modelshot recheck latest --model mock:regressed
modelshot watch latest --every 6h --runs 7
```

> `--allow-remote` erlaubt, die Fragen an einen Cloud-Anbieter zu senden, der sie in Rechnung stellen kann. Bei `watch` gilt das für alle Durchläufe.

`recheck` und `watch` übernehmen Einstellungen und Limits des Snapshots. `--unset NAME` entfernt eine Einstellung. Wenn Sie den Anbieter wechseln, geben Sie auch `--model` an. Der System-Prompt entfällt dann, sofern Sie nicht `--keep-system-prompt` ergänzen.

`watch` braucht bei Cloud-Anbietern `--runs`. Der Befehl endet nach dem letzten Durchlauf, wenn `--stop-at` erreicht ist oder wenn ein Durchlauf fehlschlägt.

`prepare --baseline SNAPSHOT` übernimmt die wiederholten Fragen eines Snapshots. Lassen Sie die Datei `.private.json` neben dem Bogen liegen.

### Befehle zum Lesen

Zeigen, vergleichen, durchsuchen und prüfen Snapshots. Sie arbeiten offline und ändern nichts.

| Befehl | Zweck |
| --- | --- |
| `inspect SNAPSHOT` | Einstellungen, Scores und Antworten |
| `compare BASELINE LATEST` | Was sich geändert hat, mit exaktem Test |
| `find` | Durchsucht Fragen und Antworten |
| `verify` | Prüft Prüfsumme, Fragen und automatische Bewertungen |

```sh
modelshot inspect latest --only below --list
modelshot inspect latest --task replay-001 --text
modelshot compare baseline latest --details
```

Für Skripte endet `compare --fail-on-regression` mit dem Exit-Code 1, wenn eine wiederholte Frage einen niedrigeren Score hat, wenn keine vergleichbar ist oder wenn ein Snapshot eine neu bewertete Kopie des anderen ist. Eine einzige verlorene Antwort genügt, unabhängig vom p-Wert und von `--threshold`. Ohne diese Option endet der Befehl auch bei niedrigerem Score mit 0.

`--threshold` legt die kleinste Änderung fest, die für Sie zählt. Standard ist 0.05, also 5 Prozentpunkte.

### Befehle zum Bewerten und Beurteilen

Bewerten gespeicherte Antworten erneut, durch eine Regel, eine Person oder ein Judge-Modell. Das Ergebnis ist ein neuer Snapshot.

| Befehl | Zweck |
| --- | --- |
| `regrade` | Wendet die automatischen Regeln offline erneut an |
| `review SNAPSHOT` | Zeigt Antworten, die auf eine Person warten, öffnet eine oder bewertet sie |
| `judge` | Sendet eine Freitextantwort an ein [Judge-Modell](#ai-judge) |

```sh
modelshot review latest --task replay-007 --reviewer "Ana" \
    --mark "pass:Explains R1 correctly." \
    --mark "pass:Explains the hold under R2." \
    --mark "fail:Leaves out the limit in R3."
```

Geben Sie für jedes Kriterium ein `--mark` in der richtigen Reihenfolge an. `--verdict FILE` liest sie aus einer JSON-Datei.

> `judge` sendet die Frage, die erwartete Antwort, die Kriterien und die Antwort. Ein Judge-Modell in der Cloud braucht `--allow-remote` und kann die Anfrage in Rechnung stellen.

Ist das Urteil des Judge-Modells unbrauchbar, wird seine Antwort gespeichert, die Bewertung bleibt bestehen und der Exit-Code ist 1.

### Befehle für Export und Verlauf

Erstellen Berichte und Bilder, zeigen die Liste der Snapshots und stellen unterbrochene Durchläufe wieder her.

| Befehl | Zweck |
| --- | --- |
| `export SNAPSHOT` | Schreibt einen [Bericht](#export-a-report) als HTML oder JSON. `--redact` lässt Texte und Namen weg. |
| `share SNAPSHOT` | Erstellt ein [Bild](#share-an-image). `--copy` legt es in die Zwischenablage. |
| `history` | Zeigt die Liste der Snapshots. `--json` gibt vollständige IDs und Pfade aus. |
| `baseline` | Legt die [Vergleichsbasis](#baseline) fest |
| `trend` | Zeigt, wie sich der Score einer Reihe entwickelt hat |
| `recover` | Speichert die Antworten eines [unterbrochenen Durchlaufs](#interrupted-damaged-and-duplicate-files), ohne etwas zu senden |

```sh
modelshot history --since 7d --model llama3.2
modelshot export latest --baseline baseline --out report.html
modelshot share latest --baseline baseline --copy
```

`trend` braucht mindestens drei Durchläufe, um ein Muster zu beschreiben. Der Befehl nennt die Steigung pro Durchlauf, den größten Sprung und den größten Rückgang von einem früheren Höchstwert, jeweils in Prozentpunkten. Das sind Beschreibungen, keine Tests.

### Befehle für Benchmarks

Erstellen, prüfen und verwalten Benchmarks. Alle arbeiten offline.

| Befehl | Zweck |
| --- | --- |
| `benchmark list` | Zeigt die Bibliothek, die mitgelieferten Umfänge und das öffentliche Beispiel |
| `benchmark show NAME` | Beschreibt einen Benchmark. `--questions` zeigt die Fragen. |
| `benchmark new` | Legt einen Bogen an oder importiert mit `--from FILE` eine Tabelle |
| `benchmark edit NAME` | Beginnt eine neue Version |
| `benchmark check FILE` | Nennt, was fehlt |
| `benchmark try FILE` | Bewertet eine Beispielantwort |
| `benchmark save FILE` | Speichert einen Bogen in der Bibliothek |
| `benchmark add FILE` | Fügt der Bibliothek einen fertigen Benchmark hinzu |
| `benchmark export NAME` | Schreibt eine Kopie zum Weitergeben |

```sh
modelshot benchmark new --example --out quiz.json
modelshot benchmark check quiz.json
modelshot benchmark try quiz.json --question 1 --answer 85
modelshot benchmark save quiz.json
modelshot snapshot --model mock:perfect --pack Everyday-questions
```

Ein Bogen ist eine JSON-Datei, die Sie in einem Texteditor bearbeiten. Jede Frage braucht `question` und `answer` oder bei Freitextantworten `criteria`. `rule`, `explanation`, `topic`, `skill`, `level` und `id` sind optional.

`NAME` steht für die neueste Version. Schreiben Sie für eine andere `Quiz@2`.

### Befehle für den Marketplace

Zum Finden, Herunterladen, Veröffentlichen und Bewerten geteilter Benchmarks und zum Führen einer Liste für ein Team.

| Befehl | Zweck |
| --- | --- |
| `marketplace list`, `show`, `get` | Liste und Details ansehen und [herunterladen](#download-a-shared-benchmark). Ein Konto ist nicht nötig. |
| `marketplace login`, `logout`, `account` | [Anmelden](#sign-in-to-a-marketplace), abmelden und Konto anzeigen |
| `marketplace prepare`, `publish`, `withdraw` | Eine Version [veröffentlichen](#publish-a-benchmark) oder zurückziehen |
| `marketplace ratings`, `rate`, `unrate` | [Bewertungen](#rate-a-shared-benchmark) lesen, abgeben und löschen |
| `marketplace report`, `unreport` | Eine [Meldung](#report-a-shared-benchmark) senden und löschen |
| `marketplace delete-account` | Löscht das Konto und alles, was es veröffentlicht hat |
| `marketplace accept`, `index` | Führen eine Liste in einem Ordner |
| `marketplace moderate` | Für die Moderation: `list`, `read`, `approve`, `hide`, `ratings`, `hide-rating`, `close-reports` und `close-account` |

Zum Veröffentlichen bereiten Sie eine Datei vor und senden sie. Der erste Aufruf von `publish` zeigt Adresse und Datum der Bedingungen und sendet nichts. Wiederholen Sie ihn mit `--accept-terms DATE`, um sie zu akzeptieren und zu veröffentlichen.

```sh
modelshot marketplace prepare my-quiz \
    --title "Dates and calendars" \
    --summary "Counts days and compares time zones." \
    --author "Ana" --topics "dates, planning" --out dates.json
modelshot marketplace publish dates.json
```

> `moderate hide` und `moderate hide-rating` wirken sofort und lassen sich nicht rückgängig machen. `withdraw`, `delete-account` und `moderate close-account` zeigen nur, was sie tun würden, bis Sie `--yes` ergänzen.

**Eine Liste für ein Team.** Ein Marketplace kann ein Ordner auf einem gemeinsamen Laufwerk oder einem Webserver sein. Nehmen Sie vorbereitete Dateien darin auf und setzen Sie `MODELSHOT_MARKETPLACE` auf jedem Computer auf seinen Pfad oder seine Adresse mit `https`.

```sh
mkdir team-list
modelshot marketplace accept dates.json --catalog team-list
modelshot marketplace list --from team-list
```

### Befehle für Schlüssel und Modelle

Verwalten Schlüssel, Modelle und Profile im Terminal.

| Befehl | Zweck |
| --- | --- |
| `key list` | Zeigt, welcher Schlüssel für jeden Anbieter verwendet würde |
| `key save PROVIDER` | Speichert einen Schlüssel im [Passwortspeicher](#remember-a-key) |
| `key check PROVIDER` | Fragt den Anbieter, ob er den Schlüssel akzeptiert |
| `key unlock` | Entsperrt den Passwortspeicher |
| `key forget PROVIDER` | Löscht den gespeicherten Schlüssel. Ist er bekannt geworden, widerrufen Sie ihn beim Anbieter. |
| `models --provider PROVIDER` | Zeigt die Modelle eines Anbieters |
| `saved model` | `list`, `add`, `edit` und `delete` für [gespeicherte Modelle](#saved-models) |
| `saved profile` | `list`, `show`, `add`, `edit`, `copy` und `delete` für [Einstellungsprofile](#settings-profiles) |
| `saved reset` | Legt eine beschädigte `saved.json` beiseite |

`--key-from` wählt den Schlüssel eines Durchlaufs: `auto` (die Umgebungsvariable, dann der gespeicherte Schlüssel), `env`, `saved`, `ask` (verdeckte Eingabe) oder `stdin`.

Übergeben Sie einen Schlüssel nicht als Argument, weil die Shell ihn in ihrem Verlauf speichert.

```sh
modelshot key save anthropic
modelshot models --provider ollama --search llama
modelshot saved model add ollama llama3.2 --name home
modelshot saved profile add careful --temperature 0 --retries 2
modelshot snapshot --saved-model home --saved-profile careful
```

### Befehle für die Studienplanung

Helfen, die Anzahl der Fragen zu planen und die Schwierigkeitsstufen zu prüfen.

| Befehl | Zweck |
| --- | --- |
| `calibrate` | Scores für neue Fragen nach Fähigkeit und Stufe, um zu sehen, ob höhere Stufen schwerer waren |
| `power` | Wie oft ein Vergleich dieser Größe eine tatsächliche Änderung erkennen würde |
| `sandbox` | Prüft, ob Docker [Rust-Programme](#code-execution) ausführen kann |

```sh
modelshot power --pairs 50 --discordance 0.30 --effect 0.15
```

Bei 50 Fragen, 30 % geänderten Antworten und 15 Prozentpunkten zwischen Verlusten und Gewinnen beträgt die Teststärke 40,67 %. Eine Studie dieser Größe würde die Änderung in mehr als der Hälfte der Fälle übersehen. Die Berechnung setzt unabhängige Fragen mit je einem Versuch voraus.

## Fehlerbehebung

### App startet nicht

Starten Sie die App in einem Terminal und lesen Sie die letzte Zeile. Sie nennt die Ursache.

- Linux: `./modelshot-desktop`
- macOS: `./Modelshot.app/Contents/MacOS/modelshot-desktop`
- PowerShell: `.\modelshot-desktop.exe 2>&1 | ForEach-Object { "$_" }`

| Meldung | Lösung |
| --- | --- |
| **A graphical session is required.** | Starten Sie sie in einer grafischen Sitzung oder verwenden Sie die [Befehlszeile](#command-line-basics). |
| **Missing Linux keyboard libraries.** | Installieren Sie die unten genannten Pakete. |
| **MODELSHOT_HOME must be an absolute path** | Geben Sie einen vollständigen Pfad an oder entfernen Sie die Variable. |
| **cannot save a file in the folder** | Prüfen Sie die Berechtigungen und den freien Speicherplatz. |
| **winit** oder **glutin** | Aktualisieren Sie den Grafiktreiber. Installieren Sie unter Linux auch die unten genannten Pakete. |

Unter Debian oder Ubuntu:

```sh
sudo apt-get install libx11-6 libxcursor1 libxi6 libxrandr2 \
  libxcb1 libxkbcommon0 libxkbcommon-x11-0 libwayland-client0 \
  libegl1 libgl1 libgl1-mesa-dri
```

Windows benötigt Direct3D 12. Ohne Grafikkarte, zum Beispiel in einer virtuellen Maschine, reagiert das Fenster langsam.

Die Pakete sind nicht signiert. Warnt das System vor beschädigter oder schädlicher Software, übergehen Sie die Warnung nicht. Vergleichen Sie die Prüfsumme mit der auf der [Seite mit den Versionen](https://github.com/occarjlg6/modelshot/releases).

### Durchlauf startet nicht

Die Meldung unter der Schaltfläche oder im Terminal nennt, was fehlt. Es wurde keine Frage gesendet.

| Meldung | Lösung |
| --- | --- |
| **Ihr lokaler Server verlangt einen Schlüssel, aber Modelshot sendet keinen an lokale Server.** | Schalten Sie die Schlüsselabfrage des lokalen Servers aus. |
| **OpenAI war nicht erreichbar. Prüfen Sie die Internetverbindung und versuchen Sie es erneut.** | Setzen Sie hinter einem Proxy `HTTPS_PROXY`, zum Beispiel auf `http://proxy.example:8080`. Proxy-Skripte werden nicht unterstützt. |
| **Dateien auf diesem Datenträger können nicht gesperrt werden, sodass zwei Programme dieselbe Datei gleichzeitig ändern könnten.** | Verschieben Sie den [Datenordner](#data-folder) auf einen lokalen Datenträger. |
| **Daten, die Zugangsdaten eines Anbieters** | Entfernen Sie den API-Schlüssel aus der Frage, dem Namen oder dem System-Prompt. |
| **Vergleichsbasis und Modell müssen beide echt oder beide simuliert sein.** | Wählen Sie ein anderes Modell oder eine andere [Vergleichsbasis](#baseline). |
| **the key in OPENAI_API_KEY cannot be used** | Korrigieren oder entfernen Sie die Variable. Ein anderer Schlüssel wird nicht versucht. |
| **remote access requires explicit --allow-remote** | Ergänzen Sie `--allow-remote`, um die Anfragen und ihre Kosten zu autorisieren. |
| **a simulation sends no requests** | Wählen Sie ein echtes Modell oder entfernen Sie die Einstellung. |

Lässt sich ein Schlüssel nicht speichern, siehe [Schlüssel speichern](#remember-a-key).

### Anfragen schlagen fehl

Eine fehlgeschlagene Anfrage lässt ihre Frage unbewertet. Öffnen Sie eine nicht bewertete Antwort, um Status und HTTP-Code zu sehen.

| Code oder Status | Ursache und Lösung |
| --- | --- |
| HTTP 400 | Das Modell lehnt eine Einstellung ab oder sein Name ist falsch. Prüfen Sie die [Modell-ID](#model-identifier) und leeren Sie [Temperatur](#temperature), [Top-p](#top-p) und [Reasoning-Aufwand](#reasoning-effort). |
| HTTP 401 oder 403 | Der Schlüssel ist falsch, widerrufen oder hat keinen Zugriff auf das Modell. Ein lokaler Server muss Anfragen ohne Schlüssel annehmen. |
| HTTP 404 | Modell oder Adresse gibt es nicht. |
| HTTP 429, **Ratenlimit** | Warten Sie, oder prüfen Sie Kontingent und Guthaben Ihres Kontos. |
| HTTP 5xx | Fehler beim Anbieter. Versuchen Sie es später erneut oder lesen Sie das Protokoll des lokalen Servers. |
| **Zeitüberschreitung** | Erhöhen Sie das [Zeitlimit](#timeout). |
| **Übertragungsfehler** | Prüfen Sie die Verbindung oder ob der lokale Server unter der [Serveradresse](#server-address) läuft. |
| **Abgeschnitten** | Erhöhen Sie [Max. Ausgabe-Token](#output-token-cap). Ist der Kontext des Modells voll, vergrößern Sie ihn: bis zu 8.000 Token für **Schnell** und 35.000 für die anderen Umfänge und für Stufe 3. |
| **Verworfen** | Die Antwort enthielt Ihren Schlüssel. Ersetzen Sie ihn und überprüfen Sie den Server. |

Der Durchlauf stoppt nach drei gleichen Fehlern in Folge und sofort, wenn der Schlüssel abgelehnt wird. Empfangene Antworten bleiben erhalten. Ist das Problem behoben, führen Sie einen [erneuten Test](#recheck) durch oder erstellen Sie einen neuen Snapshot.

> Abgelaufene oder gestoppte Anfragen wurden möglicherweise in Rechnung gestellt. Sehen Sie in Ihrem Konto nach, bevor Sie einen Durchlauf wiederholen.

### Datei lässt sich nicht öffnen

Die Datei war nicht lesbar oder hat die Prüfung nicht bestanden. Modelshot ändert sie nicht und kann sie nicht reparieren.

| Meldung | Ursache und Lösung |
| --- | --- |
| **Der SHA-256 des Snapshots stimmt nicht überein.** | Der Inhalt wurde nach dem Speichern geändert. Kopieren Sie das Original erneut. |
| **Die Datei ist kein Snapshot, oder sie ist beschädigt.** | Eine andere Art von Datei oder eine unvollständige Kopie. |
| **Eine neuere Version von Modelshot hat diese Datei geschrieben. Aktualisieren Sie Modelshot.** | Installieren Sie die aktuelle Version. |
| **Antwortdaten, Testfälle, Einstellungen oder Bewertung sind widersprüchlich.** | Die Bewertungen ergeben sich nicht aus den Antworten. Verlassen Sie sich nicht auf die Scores. |
| **Die gespeicherten Fragen weichen von der Ausgabe des Generators ab.** | Die Fragen passen nicht zum Seed. Verlassen Sie sich nicht auf die Scores. |
| **Lesen oder Schreiben des Snapshots fehlgeschlagen** | Datenträger oder Berechtigungen. Die Meldung nennt den Grund. |
| **Daten, die Zugangsdaten eines Anbieters** | Die Datei enthält einen Ihrer API-Schlüssel. Widerrufen Sie ihn beim Anbieter. |

Lassen Sie bei einem Antwortbogen die Datei mit der Endung `.private.json` im selben Ordner und unter ihrem ursprünglichen Namen. Passt ein Eintrag nicht, stellen Sie Frage und Reihenfolge wieder her.
