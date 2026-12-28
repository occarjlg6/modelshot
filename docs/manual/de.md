# Modelshot-Handbuch

Mit F1 oder einem Klick auf ein Fragezeichen öffnen Sie die Hilfe zum jeweiligen Bedienelement. Unter macOS verwenden Sie bei allen Tastenkombinationen die Befehlstaste statt Strg.

## Einstieg

### Überblick

Modelshot führt einen Benchmark mit einem Sprachmodell aus und speichert Fragen, Antworten und Scores in einem Snapshot. Ein erneuter Test zeigt, ob sich die Scores mit der Zeit ändern.

**Wiederholte Fragen** bleiben bei jedem Test wortgleich. **Neue Fragen** werden für jeden Durchlauf neu erzeugt oder ausgewählt. Feste Benchmarks enthalten nur wiederholte Fragen.

Ein niedrigerer Score zeigt nicht, dass sich das Modell geändert hat. Auch Sampling, Einstellungen und fehlende Antworten beeinflussen Scores. Siehe [Aussagekraft des Vergleichs](#interpreting-score-changes).

Snapshots bleiben auf diesem Computer. Fragen verlassen ihn nur, wenn Sie ein Cloud-Modell oder einen lokalen Server verwenden, der sie weiterleitet. Siehe [An Anbieter gesendete Daten](#data-sent-to-providers).

### Schnellstart

Vergleichen Sie zwei simulierte Snapshots. Das Beispiel läuft offline, ohne Konto und ohne API-Schlüssel.

1. Öffnen Sie **Extras** und wählen Sie **Offline-Beispiel ausführen**.
2. Wählen Sie **10 geänderte Antworten ansehen**, um jede Antwort mit der früheren zu vergleichen.

Der Benchmark enthält 25 Fragen zu den Nachrichten eines Onlineshops. Der Score sinkt von 91,7 % auf 73,4 %: Bei 8 Antworten ist er gesunken, bei 2 gestiegen. Acht erreichen die volle Punktzahl nicht mehr, eine erreicht sie neu. Das Ergebnis des exakten Tests ist **Änderung erkannt** (p = 0,039).

Für einen Test mit einem echten Modell wählen Sie einen [Anbieter](#provider) und [prüfen Sie die Anfragen](#review-requests). Bei Cloud-Modellen können Kosten anfallen.

Im Terminal: `modelshot demo`.

### Rundgang

Der Rundgang führt in acht Schritten durch einen simulierten Vergleich und sendet keine Anfragen.

Starten Sie den Rundgang auf der Willkommensseite, im Menü **Extras** oder auf der [Seite „Einstellungen“](#settings-page). Mit den Pfeiltasten wechseln Sie den Schritt, mit Esc beenden Sie den Rundgang. Anschließend stellt Modelshot den geöffneten Snapshot, Ihre Formulareingaben und die [Vergleichsbasis](#earlier-check) wieder her.

Die beiden Beispieldateien liegen unter `examples` im [Datenordner](#data-folder) und erscheinen nicht in Ihrer Liste der Snapshots.

Im Terminal: `modelshot demo` erstellt dasselbe Beispiel.

### Erste Schritte

Die Checkliste auf der Seite „Snapshots“ begleitet Sie beim Rundgang, beim Erstellen des ersten Snapshots, beim erneuten Testen des Modells und beim Erstellen eines eigenen Benchmarks.

Die Liste verschwindet nach dem vierten Schritt oder beim Speichern des sechsten Snapshots. Mit **Ausblenden** schließen Sie die Liste vorzeitig. Aktivieren Sie **Erste Schritte** auf der [Seite „Einstellungen“](#settings-page), um sie wieder anzuzeigen.

Im Terminal: `modelshot snapshot`, `modelshot recheck latest` und `modelshot benchmark new --out quiz.json`.

### Benutzeroberfläche im Überblick

Die Seitenleiste führt zu allen Seiten und zeigt die neuesten Snapshots. Ein Lesezeichen markiert die Vergleichsbasis.

- **Zeitplan** zeigt **Aktiv**, solange ein Zeitplan wartet, und während eines Durchlaufs den Stand, zum Beispiel **3/12**.
- In schmalen Fenstern schrumpft die [Seitenleiste](#sidebar) auf Symbole. Zeigen Sie auf ein Symbol, um seinen Namen zu sehen.
- Bei manuell gestarteten Durchläufen sind nur das Handbuch und die Schaltfläche zum Einklappen verfügbar. Geplante Durchläufe blockieren die App nicht.
- Nach dem Speichern einer Datei öffnet **Im Ordner anzeigen** ihren Speicherort.

Im Terminal: `modelshot --help` zeigt die Befehle. App und Terminal verwenden dieselben Dateien.

### Zurück und vorwärts

Führt durch die letzten 50 Seiten, Snapshots, Tabs und Handbuchabschnitte dieser Sitzung. Formulare und Filter bleiben erhalten.

Verwenden Sie die Pfeile neben Modelshot, Alt+Links und Alt+Rechts oder die Seitentasten der Maus. Unter macOS sind es Befehl+Links und Befehl+Rechts. In einem Textfeld bewegen sie den Cursor.

Beim Zurückgehen startet kein Durchlauf und keine Autorisierung wird wiederhergestellt. Während manuell gestarteter Durchläufe und bei geöffnetem Dialog ist die Navigation deaktiviert.

### Suche

Findet Seiten, Einstellungen, Snapshots, Modelle, Benchmarks, Handbuchabschnitte und die Antworten des offenen Snapshots. Die Suche funktioniert offline.

Drücken Sie Strg+K oder Strg+F, geben Sie einen Teil des Namens ein und drücken Sie die Eingabetaste. Die Suche öffnet Einstellungen unverändert und führt ausgewählte Aktionen aus. Sie sendet keine Fragen und autorisiert keine Durchläufe.

Ab zwei Buchstaben zeigt die Suche bis zu 50 Treffer in den Antworten des geöffneten Snapshots.

Im Terminal: `modelshot find SNAPSHOT WORDS` für Antworten, `modelshot history --search WORDS` für Snapshots, `modelshot manual WORDS` für die Hilfe.

### Kontexthilfe

Öffnet den passenden Abschnitt im Handbuch, ohne das Bedienelement zu aktivieren.

- Zeigen Sie für eine Zusammenfassung auf ein Fragezeichen oder klicken Sie darauf, um den Abschnitt zu öffnen.
- Halten Sie Strg gedrückt. Alle Elemente mit Kontexthilfe erhalten einen Rahmen. Klicken Sie auf das gewünschte Element.
- Drücken Sie F1 für das aktive Element oder die aktuelle Seite.

Das Handbuch öffnet sich neben der Seite. Bei einer Fensterbreite unter etwa 1.160 Punkten überlagert es die Seite. Mit **Ganzes Handbuch lesen** öffnen Sie die Vollansicht, mit **Als PDF speichern…** exportieren Sie das Handbuch.

Im Terminal: `modelshot manual WORDS` oder `--help` nach jedem Befehl.

### Modelshot schließen

Beim Schließen erscheint eine Rückfrage, wenn ein Durchlauf, ein Zeitplan oder ungespeicherter Text verloren ginge.

Während eines Durchlaufs wartet Modelshot auf die ausstehende Antwort und speichert sie. **Jetzt schließen** beendet die App sofort. Bereits empfangene Antworten lassen sich beim nächsten Start [wiederherstellen](#interrupted-damaged-and-duplicate-files).

> Eine bereits an einen Cloud-Anbieter gesendete Anfrage kann trotzdem abgeschlossen und in Rechnung gestellt werden.

Das Schließen beendet den [Zeitplan](#schedule) und entfernt nicht gespeicherte [API-Schlüssel](#api-key) aus dem Speicher. Die Eingaben für einen neuen Snapshot bleiben nur mit [Als Standard speichern](#save-defaults) erhalten.

Unter macOS schließen Befehl+Q und das Abmelden die App ohne Rückfrage. Ein nicht gespeicherter Benchmark wird beim nächsten Start wiederhergestellt, Beurteilungen, Sternebewertungen und Meldungen nicht.

Im Terminal: Beim ersten Strg+C wartet Modelshot die laufende Anfrage ab und speichert die Antworten. Mit einem zweiten Strg+C beenden Sie das Programm sofort.

### Glossar

Begriffe mit einer besonderen Bedeutung in Modelshot.

| Begriff | Bedeutung |
| --- | --- |
| Snapshot | Ein gespeicherter Durchlauf: Fragen, Antworten, Einstellungen und Bewertungen |
| [Vergleichsbasis](#earlier-check) | Der festgelegte Snapshot, mit dem andere verglichen werden |
| [Erneuter Test](#check-again) | Ein neuer Durchlauf mit den wiederholten Fragen eines gespeicherten Snapshots |
| [Wiederholte Fragen](#replay-score) | Fragen, die bei jedem erneuten Test wortgleich sind |
| [Neue Fragen](#fresh-score) | Fragen, die für jeden Durchlauf neu erzeugt oder ausgewählt werden |
| Volle Punktzahl | Alle Punkte einer Frage |
| [Anteil bewerteter Antworten](#graded-coverage) | Anteil der geplanten Antworten, die eine Bewertung haben |
| [Nur Formatfehler](#format-only-answers) | Inhaltlich richtige Antwort, die wegen ihres Formats als falsch zählt |
| [Exakter Test, p](#interpreting-score-changes) | Wahrscheinlichkeit einer mindestens so ungleichen Aufteilung, wenn Gewinne und Verluste gleich wahrscheinlich wären |
| [Versuch](#attempts-per-task) | Eine Antwort auf eine Frage |
| [Judge-Modell](#ai-judge) | Ein Modell, das Freitextantworten beurteilt |
| [Neu bewerten](#regrade-offline) | Die automatischen Regeln erneut auf gespeicherte Antworten anwenden |
| [Seed](#seed) | Zahl, die die erzeugten Fragen bestimmt |
| [Variante einer Frage](#question-versions) | Eine von mehreren Fassungen derselben Frage |

## Gespeicherte Snapshots

### Seite „Snapshots“

Zeigt die gespeicherten Snapshots mit ihren Scores für wiederholte und neue Fragen. Zuerst kommt die Vergleichsbasis, dann die neuesten.

- Bei **4/6 bewertet** gehen nur vier der sechs vorgesehenen Antworten in den Score ein. Ein Strich kennzeichnet eine leere Gruppe.
- Das Lesezeichen legt eine [Vergleichsbasis](#earlier-check) fest. Alle anderen Zeilen bieten dann **Mit der Basis vergleichen** an.
- Das Ordnersymbol [öffnet eine Datei](#open-a-check-file) aus einem anderen Ordner.

Unter **Details** finden Sie im Feld **Datei** den Pfad zur Snapshot-Datei. Löschen Sie die Datei, um den Snapshot zu entfernen. Modelshot kann ihn anschließend nicht wiederherstellen.

Im Terminal: `modelshot history` zeigt die Liste der Snapshots und `modelshot inspect SNAPSHOT` einen einzelnen.

### Snapshot-Datei öffnen

Öffnet einen Snapshot aus einem beliebigen Ordner. Die Datei wird zuerst geprüft und nie verändert.

Drücken Sie Strg+O, ziehen Sie die Datei auf das Fenster oder übergeben Sie ihren Pfad an `modelshot-desktop`. Unter Linux mit Wayland funktioniert das Ziehen von Dateien nicht. Das Limit liegt bei 64 MiB.

Geöffnete Dateien erscheinen erst in der Liste, wenn Sie sie in den Ordner `snapshots` im [Datenordner](#data-folder) kopieren.

Die Prüfung erkennt geänderte Inhalte und berechnet die automatischen Bewertungen neu. Sie beweist weder, wer die Datei erstellt hat, noch, dass die Antworten von einem Modell stammen. Siehe [Datei lässt sich nicht öffnen](#a-file-does-not-open).

Im Terminal: `modelshot inspect FILE`.

### Score-Verlauf

Stellt die Scores für wiederholte und neue Fragen im Zeitverlauf dar. Nötig sind mindestens zwei vollständige, vergleichbare Snapshots.

Zu einer Reihe gehören Snapshots mit demselben Anbieter, Modell und Benchmark sowie identischen Einstellungen, Versuchszahlen und Bewertungsregeln. Ändern Sie das Zeit- oder Anfragelimit, beginnt eine neue Reihe. Unvollständige, wiederhergestellte, beurteilte und neu bewertete Snapshots sind ausgeschlossen.

Die Punkte stehen in der Reihenfolge der Durchläufe mit gleichem Abstand, unabhängig von der verstrichenen Zeit. Wählen Sie einen Punkt, um seinen Snapshot zu öffnen.

Im Terminal: `modelshot trend` oder `modelshot trend SNAPSHOT` für eine andere Reihe.

### Vergleichsbasis

Dieser Snapshot dient als Grundlage für Vergleiche und als Vorgabe für neue Zeitpläne. Die Datei bleibt unverändert.

Wählen Sie das Lesezeichen unter **Snapshots** oder über einem geöffneten Snapshot. Wer das Modell über einen Snapshot [erneut testet](#check-again), legt diesen damit als Vergleichsbasis fest. Laufende Zeitpläne behalten ihre ursprüngliche Vergleichsbasis.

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

Öffnen Sie **Antworten** und wählen Sie **Nicht bewertet**, um Lücken zu finden. Einzelne Fragen lassen sich nicht gezielt nachholen. Beheben Sie die Ursache und erstellen Sie einen neuen Snapshot.

Im Terminal: Die Kennzeichnungen heißen dort `SIMULATED` und `PARTIAL`.

### Unterbrochene, beschädigte und doppelte Dateien

Die Seite „Snapshots“ meldet nicht beendete Durchläufe, Dateien mit fehlgeschlagener Prüfung und Kopien desselben Snapshots.

- **Ein Durchlauf wurde unterbrochen**: Die empfangenen Antworten liegen in einer Datei `.pending`. **Offline wiederherstellen** macht daraus einen Snapshot und sendet nichts. Die erste unbeantwortete Anfrage wurde möglicherweise in Rechnung gestellt.
- **Ungültiger Snapshot**: Die Datei ist beschädigt, wurde bearbeitet, ist größer als 64 MiB oder stammt von einer neueren Version. Sie bleibt auf dem Datenträger, steht aber nicht in der Liste. [Öffnen Sie sie](#a-file-does-not-open), um den genauen Fehler zu sehen.
- **Doppelte Dateien, einmal gezählt**: Klappen Sie die Zeile auf, um die Pfade zu sehen.

Falls der Durchlauf in einem anderen Fenster oder Terminal noch aktiv ist, warten Sie vor der Wiederherstellung auf sein Ende oder stoppen Sie ihn dort.

Im Terminal: `modelshot history` zeigt diese Dateien und `modelshot recover FILE` stellt einen Durchlauf wieder her.

## Snapshot erstellen

### Neuer Snapshot

Führt einen Benchmark mit einem Modell aus und speichert das Ergebnis. Voreingestellt ist eine Simulation, offline und kostenlos.

1. Wählen Sie einen [Anbieter](#provider) und ein [Modell](#model-identifier).
2. Wählen Sie einen [Benchmark](#question-set-size).
3. Passen Sie bei Bedarf die [erweiterten Einstellungen](#advanced-settings) an.
4. Wählen Sie **Plan prüfen** und kontrollieren Sie die [Limits](#review-requests), bevor Sie den Durchlauf starten. Simulationen starten sofort mit **Snapshot erstellen**.

Setzen Sie [Max. Anfragen](#max-requests) beim ersten Test eines Cloud-Modells auf 2. Modelshot sendet einschließlich Retries höchstens zwei Anfragen. Beide können in Rechnung gestellt werden. Der Snapshot ist **Unvollständig**.

Für einen Vergleich mit einem früheren Ergebnis wählen Sie [Erneut testen](#check-again). Ein neuer Snapshot enthält in der Regel andere Fragen.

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

Beim Anbieterwechsel bleiben Benchmark und Anfrageeinstellungen erhalten. Sie müssen den Durchlauf erneut autorisieren. Nur OpenRouter kann die Kosten einzelner Anfragen melden.

OpenRouter wurde mit echten Modellen getestet. Die direkten Verbindungen zu Anthropic, OpenAI und Google Gemini wurden nur mit vorbereiteten Antworten getestet.

Im Terminal: `modelshot snapshot --provider NAME` mit `ollama`, `compatible`, `openai`, `openrouter`, `anthropic`, `gemini` oder `mock`.

### API-Schlüssel

Authentifiziert Anfragen an einen Cloud-Anbieter. Modelshot sendet den Schlüssel nur an diesen Anbieter und schreibt ihn nie in eigene Dateien.

Wählen Sie **Schlüssel holen**, erstellen Sie einen Schlüssel beim Anbieter und fügen Sie ihn in das Feld ein. Ein Chat-Abo umfasst nicht immer den Zugriff auf die API. Der Schlüssel bleibt im Arbeitsspeicher, bis Sie **Schlüssel entfernen** wählen oder Modelshot schließen, sofern Sie ihn nicht [speichern](#remember-a-key).

Der Schlüssel kann auch aus einer Umgebungsvariable kommen: `ANTHROPIC_API_KEY`, `OPENAI_API_KEY`, `GEMINI_API_KEY` oder `OPENROUTER_API_KEY`. Ein Schlüssel im Feld hat Vorrang. Dateien vom Typ `.env` werden nicht gelesen.

**Schlüssel bereit** bedeutet, dass ein Schlüssel vorhanden ist. **Schlüssel akzeptiert** bedeutet, dass der Anbieter damit seine Modellliste geliefert hat.

> Geben Sie den Schlüssel nur im dafür vorgesehenen Feld ein. Modelshot speichert Modellnamen und System-Prompts im Snapshot und erkennt nicht jeden Schlüssel.

Im Terminal: `modelshot snapshot --key-from ask` fragt nach dem Schlüssel. Sonst gilt zuerst die Umgebungsvariable, dann der gespeicherte Schlüssel.

### Schlüssel speichern

Speichern Sie den Schlüssel im Passwortspeicher des Betriebssystems, um ihn beim nächsten Start wiederzuverwenden.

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

Ruft die Modellliste ab, ohne Fragen aus dem Benchmark zu senden. Cloud-Anbieter erhalten dabei den API-Schlüssel.

Wählen Sie **Modelle laden**, filtern Sie durch Tippen und drücken Sie die Eingabetaste. Die Liste bleibt im Arbeitsspeicher, bis sich der Schlüssel oder die Adresse ändert.

- **Veraltet** und **Abschaltung** kennzeichnen Modelle, die möglicherweise bald nicht mehr antworten. Zeigen Sie darauf, um das Datum zu sehen.
- Unter **Andere Zwecke (Bilder, Ton, Batches)** finden Sie Modelle, die sich für Textfragen vermutlich nicht eignen.
- Manche Schlüssel erlauben den Zugriff auf ein Modell, aber keinen Abruf der Liste. Geben Sie dann die Modell-ID direkt ein.

Diese Anfrage zählt nicht zu [Max. Anfragen](#max-requests). Ob sie kostenlos ist, geben die Anbieter nicht an.

Im Terminal: `modelshot models --provider PROVIDER`, bei einem Cloud-Anbieter mit `--allow-remote`.

### Gespeicherte Modelle

Jeder Eintrag enthält Anbieter, Modell-ID und Serveradresse. API-Schlüssel werden separat verwaltet.

Wählen Sie **Dieses Modell speichern** unter der Modell-ID und **Gespeichertes Modell auswählen** über den Anbietern. **Verwalten…** öffnet die Liste zum Umbenennen und Löschen. Vorhandene Snapshots ändern sich nicht.

Die Liste fasst bis zu 200 Modelle und liegt als Klartext in `saved.json` im [Datenordner](#data-folder).

Im Terminal: `modelshot saved model list` und `modelshot snapshot --saved-model NAME`.

### Simulierte Antworten

Anhand vorgefertigter Antworten können Sie die Bewertung ohne Modell testen.

| Auswahl | Ergebnis | Name im Terminal |
| --- | --- | --- |
| **Alle richtig** | Jede Antwort erhält die volle Punktzahl | `mock:perfect` |
| **Einige falsch** | Zwei von sechs Antworten sind falsch | `mock:regressed` |
| **Einige fehlen** | Zwei von sechs Antworten fehlen, der Snapshot ist daher **Unvollständig** | `mock:flaky` |

Beim erneuten Testen des Offline-Beispiels steht auch **Beispielmodell** zur Wahl. Es wiederholt die vorbereiteten Antworten des Beispiels.

Im Terminal: `modelshot snapshot --model mock:regressed`.

### Umfang des Benchmarks

Mit mehr Fragen lassen sich auch kleinere Unterschiede erkennen. Der Durchlauf dauert länger und kann mehr kosten.

| Umfang | Wiederholte und neue Fragen | Eingabe, etwa |
| --- | --- | --- |
| **Schnell** | 6 und 6 | 14.000 Token |
| **Normal** | 25 und 25 | 95.000 Token |
| **Gründlich** | 50 und 50 | 240.000 Token |

**Schnell** eignet sich für Verbindungstests. Bei den standardmäßig sechs Fragen je Gruppe gibt es für keinen der beiden Scores ein 95-%-Intervall. Der exakte Test erreicht den Schwellenwert nur, wenn alle sechs Antworten auf wiederholte Fragen die volle Punktzahl neu erreichen oder alle sechs sie verlieren.

Die Fragen betreffen Programmierung, Mathematik, logisches Denken, das Befolgen von Anweisungen und Kontext. Sie werden auf diesem Computer aus einem [Seed](#seed) erzeugt.

**Eigener** verwendet einen Benchmark aus [Ihrer Bibliothek](#your-library) oder einer Datei. Ein erneuter Test behält den Umfang des ursprünglichen Durchlaufs.

Im Terminal: `modelshot snapshot --preset standard` oder `--pack NAME` für einen eigenen Benchmark.

### Erweiterte Einstellungen

Anfragelimits, Generierungseinstellungen und Optionen für die Fragen. Die Auswahl hängt von Anbieter und Benchmark ab.

[Zusatzaufgaben](#extra-tasks) und [Schwierigkeit](#difficulty) gelten für mitgelieferte Benchmarks, der [Reasoning-Aufwand](#reasoning-effort) für alle Verbindungen außer Google Gemini. Erneute Tests und Zeitpläne behalten die Fragen und zeigen daher nur Anfrageeinstellungen.

Ein roter Rahmen markiert einen ungültigen Wert. Dezimalzahlen können Punkt oder Komma enthalten.

Im Terminal: `modelshot snapshot --help` zeigt alle Einstellungen.

### Zusatzaufgaben

Jede Zusatzaufgabe ergänzt den mitgelieferten Benchmark um eine wiederholte und eine neue Frage des gewählten Typs.

| Aufgabe | Das Modell soll | Bewertet durch |
| --- | --- | --- |
| **Freitext nach Kriterien** | Eine Richtlinie in eigenen Worten erklären | [Eine Person oder ein Judge-Modell](#review-an-answer) |
| **Rust-Programm** | Ein Rust-Programm schreiben | Tests in einem [Container](#code-execution) |
| **Reparatur in mehreren Dateien** | Zwei Fehler in drei Dateien beheben | Automatische Regel, ohne Code auszuführen |

Bei einer unbewerteten Antwort erhält der Snapshot die Kennzeichnung **Unvollständig**. Jede Zusatzaufgabe bildet eine eigene Gruppe mit nur einer Frage. Geht sie in den [Vergleich der neuen Fragen](#fresh-score) ein, entfällt das Intervall.

Im Terminal: Ergänzen Sie `modelshot snapshot` um `--writing`, `--code` oder `--repository`.

### Schwierigkeit

Höhere Stufen verwenden längere Listen, mehr Regeln und längere Dokumente.

**Gemischt** kombiniert die drei Stufen. Liegen die Scores nahe 0 % oder 100 %, wählen Sie eine andere Stufe, damit Änderungen sichtbar werden. Eine einzelne Frage der Stufe 3 kann 32.000 Eingabe-Token haben. Mit Stufe 3 umfasst **Schnell** etwa 64.000 statt 14.000.

Standard: **Gemischt**. Werte: **Gemischt**, 1, 2 oder 3. Nur Snapshots mit gleicher Schwierigkeit sind vergleichbar.

Im Terminal: `modelshot snapshot --difficulty 2`.

### Versuche pro Frage

Jeder Versuch ist eine eigene Anfrage. Der Score einer Frage entspricht dem Mittelwert der Scores aller bewerteten Versuche.

Versuche zeigen, wie stark Antworten bei gleichen Einstellungen schwanken. Sie vervielfachen die Anfragen: Bei 3 Versuchen sendet **Schnell** 36 statt 12. Den exakten Test gibt es nur bei einem Versuch.

Standard: 1. Bereich: 1 bis 10.

Im Terminal: `modelshot snapshot --repeats 3`.

### Seed

Bestimmt die erzeugten Fragen. Der Seed wird nicht an das Modell gesendet und macht dessen Antworten nicht reproduzierbar.

Bei leerem Feld leitet Modelshot den Seed aus Datum und Uhrzeit ab. Bei gleichem Umfang, gleicher Schwierigkeit, denselben Zusatzaufgaben und derselben Generatorversion reproduziert ein Seed die Fragen.

Bei einem erneuten Test hat **Seed für neue Fragen** keinen Einfluss auf die wiederholten Fragen. Um Überschneidungen zu vermeiden, kann Modelshot den Seed ersetzen und dokumentiert dann beide Werte.

Standard: **Automatisch**. Bereich: ganze Zahlen von 0 bis 18446744073709551615.

Im Terminal: `modelshot snapshot --seed 42`.

### Einstellungsprofile

Mit einem Profil verwenden Sie dieselben Anfrageeinstellungen für mehrere Modelle.

Ein Profil enthält [Max. Ausgabe-Token](#output-token-cap), [Max. Anfragen](#max-requests), [Retries](#retries), [Zeitlimit](#timeout), [Temperatur](#temperature), [Top-p](#top-p), [Reasoning-Aufwand](#reasoning-effort) und auf Wunsch den [System-Prompt](#system-prompt). Modell, Benchmark, Kostenstopp und Schlüssel gehören nicht dazu.

Mit **Als Profil speichern…** übernehmen Sie die aktuellen Einstellungen. Beim Anwenden eines Profils setzt Modelshot fehlende Werte auf die Standardwerte zurück. Ein vorhandener System-Prompt bleibt erhalten, sofern das Profil keinen eigenen enthält. Der Kostenstopp bleibt unverändert. Autorisieren Sie den Durchlauf erneut.

> Enthält ein Profil Anweisungen für das Modell, werden sie mit jeder Anfrage gesendet und in jedem Snapshot gespeichert.

App und Terminal teilen sich bis zu 200 Profile in `saved.json`.

Im Terminal: `modelshot saved profile list` und `modelshot snapshot --saved-profile NAME`.

### Serveradresse

Ollama oder der lokale Server muss unter dieser Adresse auf demselben Computer erreichbar sein.

Nur `http` ist erlaubt. Standard: `http://127.0.0.1:11434` für Ollama und `http://127.0.0.1:8080` für den lokalen Server. Geben Sie einen anderen Port in der Form `http://127.0.0.1:1234` an, ohne Pfad wie `/v1`. `localhost` und `[::1]` funktionieren ebenfalls.

Wählen Sie **Modelle laden**, um die Verbindung zu testen.

Im Terminal: `modelshot snapshot --endpoint URL`.

### Max. Ausgabe-Token

Die maximale Länge einer Antwort in Token. Eine Antwort, die das Limit erreicht, wird abgeschnitten und nicht bewertet.

Manche Anbieter zählen auch das interne Reasoning zur Ausgabe. Bei einem niedrigen Limit können die Antworten eines Reasoning-Modells abgeschnitten oder leer sein. Ein höheres Limit kann die Kosten pro Anfrage erhöhen. Bei Ollama braucht es auch mehr Speicher, weil die ganze Antwort in den Kontext passen muss.

Standard: 4.096. Bereich: 1 bis 32.768.

Im Terminal: `modelshot snapshot --max-output-tokens 8192`.

### Retries

Bei Verbindungsfehlern, Zeitüberschreitungen, Ratenlimits oder Serverfehlern kann Modelshot die Anfrage wiederholen. Falsche Antworten lösen keinen Retry aus.

> Jeder Retry kann in Rechnung gestellt werden und zählt zu [Max. Anfragen](#max-requests).

Modelshot wartet 0,5, 1 und 2 Sekunden oder länger, wenn der Anbieter es verlangt. Verlangt er mehr als 30 Sekunden oder mehr als das [Zeitlimit](#timeout), stoppt der Durchlauf. [Stopp ab gemeldeten Kosten (USD)](#stop-after-reported-usd) schaltet Retries aus.

Standard: 0. Bereich: 0 bis 3.

Im Terminal: `modelshot snapshot --retries 2`.

### Zeitlimit

Gibt die maximale Wartezeit in Sekunden an. Läuft das Zeitlimit ab, bleibt die Anfrage ohne Antwort und wird nicht bewertet.

Erhöhen Sie das Zeitlimit bei langsamen Reasoning-Modellen oder langen Ladezeiten lokaler Modelle. Auch nach Ablauf des Zeitlimits kann der Anbieter die Anfrage abschließen und in Rechnung stellen.

Standard: 90. Bereich: 1 bis 900.

Im Terminal: `modelshot snapshot --timeout-seconds 180`.

### Temperatur

Je niedriger die Temperatur, desto weniger variieren die Antworten in der Regel. Auch bei 0 können Antworten voneinander abweichen.

Lassen Sie das Feld leer, um den Standardwert des Anbieters zu verwenden. Manche Modelle lehnen diese Einstellung ab. Halten Sie sie zwischen Snapshots konstant, weil sie die Scores ändern kann.

Standard: nicht gesendet. Bereich: 0 bis 2, bei Anthropic 0 bis 1.

Im Terminal: `modelshot snapshot --temperature 0`.

### Top-p

Beschränkt das Sampling auf die wahrscheinlichsten Token, bis deren kumulierte Wahrscheinlichkeit den eingestellten Wert erreicht oder überschreitet.

Lassen Sie das Feld leer, um den Standardwert des Anbieters zu verwenden. Manche Modelle lehnen diese Einstellung oder ihre Kombination mit der [Temperatur](#temperature) ab.

Standard: nicht gesendet. Bereich: 0 bis 1.

Im Terminal: `modelshot snapshot --top-p 0.9`.

### Reasoning-Aufwand

Steuert den Aufwand für das Reasoning vor der Antwort. Höhere Stufen verlängern die Antwortzeit und können die Zahl der abrechenbaren Token erhöhen.

**none** fordert eine Antwort ohne Reasoning an. Sie ist schneller und günstiger, und der Score lässt meist mehr Spielraum, um eine Veränderung zu zeigen. Ein Durchlauf ohne Reasoning kann keine Veränderung zeigen, die nur das Reasoning betrifft.

OpenAI, OpenRouter und der lokale Server unterstützen alle Stufen. Ollama und Anthropic unterstützen nur **none**, Google Gemini unterstützt keine. Ein Modell kann eine Stufe ablehnen oder sie stillschweigend ignorieren. Sind Antworten abgeschnitten, erhöhen Sie [Max. Ausgabe-Token](#output-token-cap).

Standard: nicht gesendet. Werte: **none**, **minimal**, **low**, **medium**, **high** und **xhigh**.

Im Terminal: `modelshot snapshot --reasoning-effort none`.

### System-Prompt

Der System-Prompt wird vor jeder Frage gesendet. Übernehmen Sie die Anweisungen Ihrer Anwendung, um das Modell unter denselben Bedingungen zu testen.

Anweisungen können Scores ändern. Ein Prompt wie „Erkläre immer deine Antwort“ widerspricht Fragen, die nur eine Zahl verlangen. Außerdem kommen zu jeder Anfrage Eingabe-Token hinzu.

> Der vollständige Prompt steht im Snapshot. Geben Sie hier keine Schlüssel oder privaten Daten ein.

Nach einem Wechsel des Anbieters wird diese Einstellung erst gesendet, wenn Sie **Auch hierher senden** wählen.

Standard: leer. Limit: 16 KiB.

Im Terminal: `modelshot snapshot --system TEXT` oder `--system-file FILE`.

### Als Standard speichern

Übernimmt die aktuelle Auswahl als Standard für neue Snapshots, in der App und im Terminal.

Gespeichert werden Anbieter, Modell, Serveradresse, Umfang des Benchmarks, Zusatzaufgaben, Versuche und das Limit für Ausgabe-Token.

Weitere Anfrageeinstellungen können Sie in einem [Profil](#settings-profiles) speichern. API-Schlüssel und Autorisierungen gehören weder zu den Standardwerten noch zum Profil.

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

| Ziel | Datenübertragung |
| --- | --- |
| **Bleibt auf diesem Computer** | Simulation. Es wird nichts gesendet. |
| **Sie sammeln die Antworten** | Manueller Import. Modelshot sendet nichts. |
| **Geht an einen Server auf diesem Computer** | Ollama oder lokaler Server. Der Server kann die Fragen an einen Cloud-Dienst weiterleiten, ohne dass Modelshot davon erfährt. |
| **Geht an Anthropic** oder einen anderen Anbieter | Verschlüsselte Verbindung zum Anbieter. OpenRouter gibt die Fragen an einen weiteren Host weiter. |

Eine Anfrage enthält die Modell-ID, eine Frage, den System-Prompt und die Generierungseinstellungen. Erwartete Antworten, Bewertungsregeln und Seeds gehen nie an das getestete Modell. Das [Judge-Modell](#ai-judge) erhält die erwartete Antwort und die Kriterien.

Kein Server von Modelshot erhält Fragen, Antworten oder Schlüssel aus einem Durchlauf. Zu anderen Verbindungen siehe [Private Daten](#private-information).

Im Terminal: Suchen Sie in der Ausgabe von `modelshot snapshot --dry-run` nach der Zeile, die mit `Goes to` beginnt.

### Codeausführung

Zur Bewertung führt Modelshot jedes vom Modell erstellte Rust-Programm in einem eigenen Docker-Container ohne Netzwerk und ohne Zugriff auf Ihre Dateien aus.

> Container nutzen denselben Systemkernel. Die Isolation ist daher nicht vollständig. Lassen Sie die Option deaktiviert, wenn Sie dieses Risiko nicht eingehen möchten.

Installieren Sie Docker mit Linux-Containern auf diesem Computer. Modelshot lädt das Image nicht automatisch herunter. Unter Linux und macOS verwenden Sie folgende Befehle.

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
4. Füllen Sie das Feld **Modellname** aus, wählen Sie **Antworten importieren…** und öffnen Sie den Antwortbogen.

```json
{
  "task": "replay-001",
  "attempt": 1,
  "prompt": "The question, already filled in",
  "answer": "First line\nSecond \"quoted\" line"
}
```

> Bewahren Sie die Datei `.private.json` im selben Ordner wie den Antwortbogen auf. Sie enthält die erwarteten Antworten und darf nicht an das Modell weitergegeben werden.

Bei `null` erhält die Antwort den Status **Fehlt** und bleibt unbewertet. Eine leere Zeichenkette zählt als falsche Antwort. Lassen Sie alle übrigen Felder und die Reihenfolge unverändert. Pro Antwort sind bis zu 32 KiB zulässig.

Manuelle Importe lassen sich nicht planen. [Erneut testen](#check-again) bereitet einen neuen Bogen vor.

Im Terminal: `modelshot prepare --out FILE` und `modelshot import FILE --model NAME`.

## Prüfen und starten

### Anfragen prüfen

Prüfen Sie vor dem Senden der Fragen, wie viele Anfragen und Ausgabe-Token pro Durchlauf höchstens anfallen und wie viele Eingabe-Token voraussichtlich benötigt werden.

- **Anfragen**: Fragen × Versuche × (1 + Retries), begrenzt durch [Max. Anfragen](#max-requests).
- **Ausgabe-Token**: Anfragen × [Max. Ausgabe-Token](#output-token-cap).
- **Eingabe-Token**: Schätzung für den vollen Umfang mit allen Retries. Ein Anfragelimit senkt sie nicht.

Bei einem Zeitplan gilt die Anzahl der Anfragen für alle Durchläufe zusammen, die Tokenzahlen dagegen für einen Durchlauf. Berechnen Sie die Kosten für Eingabe und Ausgabe mit den jeweiligen Preisen des Anbieters. Multiplizieren Sie die Summe pro Durchlauf mit der Anzahl der Durchläufe.

**Fragen und Details der Anfrage** zeigt die Einstellungen, die gesendet werden, und die vollständigen Prompts. **Nicht festgelegt** nennt Einstellungen, die der Anbieter bestimmt. Dessen Standardwerte können sich ändern.

Im Terminal: Ergänzen Sie `modelshot snapshot`, `modelshot recheck` oder `modelshot watch` um `--dry-run`. Mit `--show-questions` erscheinen auch die Prompts.

### Max. Anfragen

Die Höchstzahl der Anfragen eines Durchlaufs, einschließlich Retries. Die Kosten begrenzt sie nicht.

Fragen über dem Limit erhalten den Status **Eigenes Limit erreicht**. Der Snapshot ist dann **Unvollständig**. Da Modelshot wiederholte Fragen zuerst sendet, kann ein niedriges Limit alle neuen Fragen ausschließen. Bei Zeitplänen gilt das Limit pro Durchlauf.

Erneute Tests und Zeitpläne übernehmen das Limit. Entfernen Sie es nach einem Testlauf.

Standard: leer, voller Umfang. Bereich: ganze Zahlen ab 1.

Im Terminal: `modelshot snapshot --max-requests 20`.

### Stopp ab gemeldeten Kosten (USD)

Stoppt den Durchlauf, sobald die von OpenRouter gemeldeten Kosten diesen Betrag erreichen. Die letzte Anfrage kann ihn überschreiten.

> Dies ist kein garantiertes Limit. Legen Sie in Ihrem Konto beim Anbieter ein Ausgabenlimit fest.

Der Durchlauf endet auch, wenn OpenRouter keine Kostenangabe liefert oder eine separate Abrechnung über ein verknüpftes Konto meldet. Auch fehlgeschlagene Anfragen können Kosten verursachen. Sobald Sie diesen Schwellenwert festlegen, sind [Retries](#retries) deaktiviert.

Der Betrag gilt für den gesamten Zeitplan. Bei einem erneuten Test gilt derselbe Betrag wie beim ursprünglichen Durchlauf. War dieser geplant, zählt der zu Beginn dieses Durchlaufs verfügbare Restbetrag.

Standard: leer, kein Stopp. Bereich: mehr als 0, mit bis zu 18 Dezimalstellen.

Im Terminal: `modelshot snapshot --stop-at 0.50`.

### Durchlauf autorisieren

Sie erlauben, dass Modelshot Fragen an den Cloud-Anbieter sendet und dieser Ihr Konto belasten kann. Modelshot speichert die Autorisierung nie.

Geben Sie einen [API-Schlüssel](#api-key) ein und aktivieren Sie das Kästchen. In einem Zeitplan gilt eine Autorisierung für alle Durchläufe. Wenn Sie ein Limit oder den Schlüssel ändern oder die Seite verlassen, wird sie aufgehoben.

> Modelshot kann die Kosten eines Durchlaufs nicht garantieren. Legen Sie vor dem Start ein Ausgabenlimit im Konto des Anbieters fest.

Nur OpenRouter meldet die Kosten jeder Anfrage, und die Angabe kann unvollständig sein. Sehen Sie bei anderen Anbietern in Ihrem Konto nach.

Lokale Server und Simulationen brauchen keine Autorisierung.

Im Terminal: `--allow-remote` autorisiert ein `modelshot snapshot` oder bei `modelshot watch` den ganzen Zeitplan.

### Fortschritt des Durchlaufs

Anfragen werden einzeln nacheinander gesendet. Sie können einen Durchlauf stoppen und die empfangenen Antworten behalten.

Mit **Nach dieser Anfrage stoppen** wartet Modelshot das Ende der laufenden Anfrage ab. Diese kann in Rechnung gestellt werden. Alle übrigen erhalten den Status **Abgebrochen**.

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

Der ursprüngliche Snapshot wird zur [Vergleichsbasis](#earlier-check). Für einen gültigen Vergleich müssen Benchmark, Schwierigkeit, Zusatzaufgaben und Anzahl der Versuche übereinstimmen.

Ein echter Durchlauf und eine Simulation lassen sich nicht vergleichen.

Im Terminal: `modelshot recheck SNAPSHOT`.

### Zeitplan

Testet das Modell in festen Abständen erneut, solange Modelshot geöffnet ist. Für jeden Durchlauf speichert Modelshot einen Snapshot.

1. Wählen Sie unter **Zu wiederholender Snapshot** die Vergleichsbasis.
2. Legen Sie das [Intervall](#interval), die [Anzahl der Durchläufe](#number-of-checks) und den [ersten Durchlauf](#first-check) fest.
3. Wählen Sie **Zeitplan prüfen**. Kontrollieren Sie die Limits und wählen Sie anschließend **Zeitplan starten**.

Eine Autorisierung gilt für alle Durchläufe. Der Schlüssel bleibt bis zum Ende des Zeitplans im Arbeitsspeicher.

> Das Schließen von Modelshot beendet den Zeitplan. Modelshot kann den Computer weder aufwecken noch am Ruhezustand hindern.

Simulierte und echte Antworten lassen sich nicht kombinieren. Ist die Vergleichsbasis simuliert, wählen Sie zunächst **Snapshot erstellen** für das echte Modell. Manuelle Importe lassen sich nicht planen.

Im Terminal: `modelshot watch SNAPSHOT --every 6h`.

### Intervall

Die Zeit zwischen den Starts zweier Durchläufe. Durchläufe überschneiden sich nie.

Wählen Sie einen Wert oder geben Sie eine ganze Zahl mit Einheit ein. Zulässig sind `s`, `m`, `h`, `d` (Tage) und `w` (Wochen), etwa `90m`. Läuft zum geplanten Zeitpunkt noch ein Test, entfällt dieser Termin. Nach dem Ruhezustand wird nur ein versäumter Durchlauf nachgeholt.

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

Jeder Durchlauf wiederholt die Vergleichsbasis und wird mit ihr verglichen, nicht mit dem vorherigen Durchlauf. So summiert sich auch ein langsamer Rückgang.

Geplante Durchläufe warten, bis ein manuell gestarteter Durchlauf endet. Es kann nur ein Zeitplan aktiv sein. Mit **Zeitplan stoppen** wartet Modelshot die laufende Anfrage ab und speichert die Antwort.

Der Zeitplan endet vorzeitig, wenn in einem Durchlauf keine vollständige Antwort eingeht oder eine Antwort den Status **Nicht gesendet** oder **Verworfen** hat. Er endet auch, wenn die gemeldeten Kosten den [Schwellenwert](#stop-after-reported-usd) erreichen oder sich nicht prüfen lassen. Das Erreichen von [Max. Anfragen](#max-requests) allein beendet den Zeitplan nicht.

Im Terminal: `modelshot watch` zeigt den nächsten Start. Strg+C stoppt den Zeitplan.

## Ergebnisse

### Ergebnisseite

Zeigt einen Snapshot oder den Vergleich zweier Snapshots. Die Kopfzeile nennt Modell, Anbieter und Zeit in UTC.

- **Übersicht** (Taste 1): Scores, Antwortraster und Hinweise.
- **Antworten** (Taste 2): jede Frage mit Antwort und Bewertung.
- **Details** oder **Analyse** (Taste 3): Einstellungen und Scores nach Gruppe.

Wechseln Sie oben zwischen **Dieser Snapshot** und **Vergleichen**. Das Lesezeichen legt den offenen Snapshot als [Vergleichsbasis](#earlier-check) fest. **Teilen** erstellt ein [Bild](#share-an-image) und **Bericht exportieren** eine [Datei](#export-a-report).

Im Terminal: `modelshot inspect SNAPSHOT` oder `modelshot compare BASELINE LATEST`.

### Zwei Snapshots vergleichen

Vergleicht einen Snapshot mit einem früheren desselben Benchmarks. Modell und Anfrageeinstellungen dürfen abweichen.

Wählen Sie **Vergleichen** und legen Sie unter **Vergleichsbasis** und **Dieser Snapshot** die beiden Snapshots fest. Modelshot übernimmt die gewählte Vergleichsbasis für weitere Vergleiche. Unter dem Modellnamen steht der Zeitpunkt beider Snapshots. Nach einem [erneuten Test](#check-again) öffnet sich der Vergleich automatisch.

Passen die beiden nicht zusammen, markiert eine Tabelle alles, was nicht übereinstimmt, mit **Weicht ab**:

| Zeile | Was übereinstimmen muss |
| --- | --- |
| **Antworten** | Beide simuliert oder beide echt |
| **Benchmark** | Benchmark und Version, Umfang, Schwierigkeit und Zusatzaufgaben |
| **Seed für wiederholte Fragen** | Der Seed der wiederholten Fragen |
| **Versuche** | Die Versuche pro Frage |
| **Bewertungsregeln** | Die Version der Bewertungsregeln |

Um ein passendes Paar zu erhalten, öffnen Sie den früheren Snapshot und wählen Sie **Erneut testen**.

Über **Bericht exportieren** können Sie Snapshots im ursprünglichen Dateiformat nur miteinander vergleichen. Erneute Tests sind für diese Snapshots nicht verfügbar.

Im Terminal: `modelshot compare baseline latest`.

### Score für wiederholte Fragen

Der Durchschnitt über die Fragen, die bei jedem erneuten Test identisch sind. Diesen Score sollten Sie über die Zeit verfolgen.

Für jeden bewerteten Versuch teilt Modelshot die erreichten Punkte durch die maximal mögliche Punktzahl. Der Mittelwert dieser Anteile ergibt den Score der Frage. Alle bewerteten Fragen zählen gleich viel. Unbewertete Fragen sind ausgeschlossen. Beachten Sie daher auch den [Anteil bewerteter Antworten](#graded-coverage).

Ein Vergleich nutzt nur Versuche, die in beiden Durchläufen auf dieselbe Art bewertet wurden. **Alle bewerteten Antworten:** zeigt den Score jedes einzelnen Durchlaufs, wenn er davon abweicht.

Änderungen werden in Prozentpunkten (**%-Punkte**) angegeben. Fällt bei sechs gleich gewichteten Fragen eine von der vollen Punktzahl auf null und bleiben die übrigen Ergebnisse gleich, sinkt der Score um 16,7 Prozentpunkte.

Im Terminal: `modelshot inspect SNAPSHOT` und `modelshot compare BASELINE LATEST`.

### Score für neue Fragen

Der Score misst die Leistung bei einer neuen Stichprobe. Beim erneuten Test kommen für die neue Stichprobe nur Prompts infrage, die im Ausgangs-Snapshot fehlen. In anderen Durchläufen können dieselben Prompts vorkommen.

Modelshot mittelt die bewerteten Versuche je Frage und gruppiert die Fragen nach Kategorie, Fähigkeit und Schwierigkeit. Eine Gruppe zählt nur, wenn für beide Durchläufe Bewertungen nach derselben Methode vorliegen. Modelshot gewichtet jeden Gruppenmittelwert mit der geplanten Anzahl an Fragen in der Gruppe.

Für neue Fragen gibt es keinen exakten Test. Modelshot zieht für jede Gruppe und jeden Durchlauf getrennte Stichproben mit Zurücklegen.

Das 95-%-Intervall erfordert pro Durchlauf mindestens 12 bewertete Fragen in den berücksichtigten Gruppen, davon mindestens zwei je Gruppe. Die Scores müssen innerhalb der Gruppen ausreichend streuen. Bei einer neu bewerteten Kopie entfällt das Intervall, ebenso wenn ein neuer Prompt des letzten Durchlaufs bereits in der Vergleichsbasis vorkommt.

Ohne Zusatzaufgaben und bei vollständiger Bewertung reicht die Stichprobengröße bei **Gründlich** aus. Bei **Normal** ist dafür eine feste [Schwierigkeit](#difficulty) nötig.

Im Terminal: `modelshot compare BASELINE LATEST --fresh` zeigt auch die Antworten auf die neuen Fragen des letzten Durchlaufs.

### Anteil bewerteter Antworten

Der Anteil der geplanten Antworten, die eine Bewertung haben. Antworten ohne Bewertung zählen nicht als falsch.

Bei **4/6 bewertet** und einem Score von 100,0 % sind zwei Ergebnisse unbekannt. Der Score kann in beide Richtungen verzerrt sein.

Häufige Ursachen sind [fehlgeschlagene Anfragen](#response-statuses), Freitextantworten, die auf eine [Beurteilung](#review-an-answer) warten, und Programme, die [nicht ausgeführt wurden](#code-execution).

Im Terminal: `modelshot inspect SNAPSHOT --only ungraded --list`.

### Reine Formatfehler

Zählt Antworten mit richtigem Inhalt im falschen Format. Sie gelten weiterhin als falsch.

Bei **Exakter Text** und **JSON-Felder** ermittelt Modelshot die endgültige Antwort etwa aus fett gedrucktem Text, einem Codeblock oder der letzten Zeile. Erst danach zieht es die erwartete Antwort zum Vergleich heran.

- **Nur Formatfehler**: Die ermittelte Antwort stimmt überein.
- **Unklar**: Es ließ sich keine eindeutige endgültige Antwort ermitteln, etwa bei „42 oder 43“.

Steigt die Zahl zwischen zwei Durchläufen, prüfen Sie diese Antworten, bevor Sie den Rückgang als Verlust einer Fähigkeit deuten. Ein Vergleich nennt, bei wie vielen Fragen der Score nur wegen des Formats gesunken ist und wie viele Antworten unabhängig vom Format den richtigen Inhalt haben. Der Score ändert sich dadurch nicht.

Im Terminal: `modelshot inspect SNAPSHOT` zeigt die Anzahl und `--skills` schlüsselt sie nach Fähigkeit auf.

### Aussagekraft des Vergleichs

Der exakte Test vergleicht bei wiederholten Fragen, wie oft eine Antwort die volle Punktzahl neu erreicht oder nicht mehr erreicht. Das explorative 95-%-Intervall schätzt die Änderung des mittleren Scores einschließlich der Teilpunkte.

**Exakter Test.** Der McNemar-Test zählt nur Paare, bei denen genau eine Antwort die volle Punktzahl erreicht. Ein Rückgang von 100 % auf 75 % zählt als Verlust. Ein Rückgang von 75 % auf 50 % zählt nicht.

Der Test setzt unabhängige Paare und gleich wahrscheinliche Gewinne und Verluste voraus. Der p-Wert gibt an, wie wahrscheinlich bei dieser Zahl von Paaren eine mindestens so ungleiche Verteilung wie die beobachtete ist. Beide Richtungen zählen.

| Ergebnis | Bedeutung |
| --- | --- |
| **Änderung erkannt** | p liegt auf oder unter der **5-%-Schwelle**. Der Unterschied ist größer, als zufällige Schwankungen üblicherweise erklären. |
| **Keine eindeutige Änderung** | Der p-Wert liegt über 0,05. Der Unterschied kann eine zufällige Schwankung sein. Das zeigt nicht, dass sich nichts geändert hat, denn bei einem kleinen Benchmark kann ein tatsächlicher Unterschied unentdeckt bleiben. |
| **Nichts zu testen** | Bei keiner Frage hat sich geändert, ob die volle Punktzahl erreicht wurde. Teilpunkte können sich trotzdem unterscheiden. |
| **Kein exakter Test** | Mehrere Versuche pro Frage, keine vergleichbaren Antworten oder eine neu bewertete Kopie desselben Durchlaufs. |

Ohne Gewinne ergeben fünf Verluste p = 0,0625 und sechs Verluste p = 0,03125. Vertauscht man Gewinne und Verluste, bleibt der p-Wert gleich.

**Exploratives 95-%-Intervall.** Für jede Frage berechnet Modelshot die Differenz der beiden Scores. Aus diesen Differenzen zieht es 4.000 Bootstrap-Stichproben mit Zurücklegen und berechnet jeweils den Mittelwert. Enthält das Intervall null, ist die Richtung ungewiss. Bei einer neu bewerteten Kopie, weniger als 12 vergleichbaren Fragen oder zu geringer Streuung der Differenzen pro Frage entfällt das Intervall.

- p ist nicht die Wahrscheinlichkeit, dass sich nichts geändert hat, und ein kleiner p-Wert beweist keine Änderung des Modells. Auch Einstellungen und Routing beeinflussen Antworten.
- Die Schwelle von 5 % gilt für einen einzelnen Vergleich. Bei mehreren Tests kann die Wahrscheinlichkeit mindestens eines falsch positiven Ergebnisses steigen. Das gilt auch für die Durchläufe eines [Zeitplans](#schedule).
- Zusammenhängende Fehler bei ähnlichen Fragen können die Aussagekraft des Ergebnisses überhöhen.
- Sind mehr als 85 % der Antworten eines Durchlaufs unabhängig vom Format richtig, weist Modelshot darauf hin. Ein schwächeres Modell könnte denselben Score erreichen, eine Veränderung kann also unbemerkt bleiben. Verwenden Sie eine höhere [Schwierigkeit](#difficulty) oder, wenn das Modell ihn unterstützt, den [Reasoning-Aufwand](#reasoning-effort) **none**.

Im Terminal: `modelshot compare BASELINE LATEST` zeigt das Ergebnis und, sofern verfügbar, die Anzahl der Gewinne und Verluste sowie den p-Wert.

### Antwortraster

Jede Zeile steht für eine Kategorie, jede Markierung für eine Antwort. Wählen Sie eine Markierung, um die Antwort zu öffnen.

Bei einem einzelnen Snapshot heißt das Raster **Alle Antworten**. In einem Vergleich heißt es **Änderungen je Frage**, und die Pfeile zeigen, wie jeder Score dieses Snapshots von der Vergleichsbasis abweicht.

| Markierung | Bedeutung |
| --- | --- |
| Rot mit Pfeil nach unten | **Score gesunken** im Vergleich zur Basis |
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

Filtern Sie die Antworten eines Snapshots nach Ergebnis. Bei einem Vergleich sehen Sie nur Antworten auf wiederholte Fragen.

**Geändert** zeigt Antworten, deren Score, Bewertung oder Bewertungsart sich geändert hat. **Antworten durchsuchen** durchsucht IDs, Kategorien und Fähigkeiten. Für den Text der Antworten verwenden Sie die [Suche](#search).

Bewegen Sie sich mit den Pfeiltasten nach oben und unten oder mit K und J. Ziehen Sie die Trennlinie, um die Breite der Liste zu ändern.

Im Terminal: `modelshot inspect SNAPSHOT --list`, mit `--only below` oder `--only ungraded`.

### Details einer Antwort

Vergleichen Sie die Antwort des Modells mit der erwarteten Antwort. Zu jeder Frage sehen Sie, wofür Punkte abgezogen wurden.

In einem Vergleich heben **Vorher** und **Nachher** die Unterschiede hervor. **Warum dieser Score** schlüsselt die Punkte nach Regel auf. Bei **Exakter Text** und **JSON-Felder** trennt es **Inhalt** und **Format**, und **Gelesen als** zeigt die ermittelte Antwort.

- **Metadaten der Antwort**: Status, gemeldetes Modell, Latenz, Token und Kosten.
- **Tests und Diagnose**: die Testfälle eines Programms und die Fehler der Sandbox.
- **Original und Verlauf der Beurteilungen**: frühere Bewertungen.

Eine vollständige Antwort ohne Score wartet auf eine [Beurteilung](#review-an-answer), oder ihr Programm wurde nicht [ausgeführt](#code-execution).

Im Terminal: `modelshot inspect SNAPSHOT --task ID`, mit `--text` für die vollständigen Texte.

### Status der Antworten

Nur vollständige Antworten werden bewertet. Fehlgeschlagene Anfragen zählen nicht als falsche Antworten.

| Status | Ursache |
| --- | --- |
| **Vollständig** | Die ganze Antwort ist angekommen. |
| **Fehlt** | Der Antwortbogen enthielt keine Antwort. |
| **Zeitüberschreitung** | Keine Antwort innerhalb des [Zeitlimits](#timeout). |
| **Ratenlimit** | Der Anbieter begrenzt die Anfragen. |
| **Übertragungsfehler** | Die Verbindung ist fehlgeschlagen. |
| **Fehler beim Anbieter** | Der Anbieter hat einen Fehler gemeldet. |
| **Antwort verweigert** | Der Anbieter hat eine Verweigerung oder einen Filter gemeldet. |
| **Abgeschnitten** | Das Limit unter [Max. Ausgabe-Token](#output-token-cap) ist erreicht oder das Kontextfenster des Modells ist voll. |
| **Eigenes Limit erreicht** | [Max. Anfragen](#max-requests) oder der [Kostenstopp](#stop-after-reported-usd) ist erreicht. |
| **Abgebrochen** | Sie haben den Durchlauf vor dieser Frage gestoppt. |
| **Unterbrochen** | Der Durchlauf endete, bevor die Antwort gespeichert war. |
| **Nicht gesendet** | Der Durchlauf stoppte nach vorherigen Fehlern. |
| **Verworfen** | Die Antwort enthielt Ihren API-Schlüssel. |
| **Nicht bestätigt** | Der Server hat nicht bestätigt, dass die Antwort vollständig ist. |
| **Ungültige Antwort** | Die Antwort war nicht lesbar oder größer als 32 KiB. |

> Auch fehlgeschlagene Anfragen können in Rechnung gestellt worden sein. Das gilt besonders für die Statusangaben **Zeitüberschreitung** und **Unterbrochen**.

Lösungen finden Sie unter [Anfragen schlagen fehl](#requests-fail).

Im Terminal: `modelshot inspect SNAPSHOT --only ungraded`.

### Bewertung

Modelshot bewertet die meisten Antworten automatisch. Freitextantworten beurteilt eine Person oder ein Judge-Modell.

| Regel | Punkte |
| --- | --- |
| **Exakter Text** | 1, wenn jedes Zeichen übereinstimmt |
| **JSON-Felder** | 1 für die Menge der Schlüssel und 1 für jeden richtigen Wert |
| **Kurze Antwort** | 1, wenn die endgültige Antwort übereinstimmt |
| **Freitextantwort** | 1 für jedes erfüllte Kriterium |
| **Rust-Programm** | 1 bei erfolgreichem Programmende mit einer Ausgabezeile pro Test und 1 pro bestandenem Test (30 Tests) |

Mitgelieferte Fragen zu JSON und Richtlinien verwenden **JSON-Felder**, die übrigen **Exakter Text**. Einzelheiten zu den Regeln stehen unter [Bewertungsart](#grading-method).

**Kurze Antwort (BBEH v1)** ist eine ältere Regel, die bestehende Benchmarks vergleichbar hält. Sie akzeptiert nur eine Antwort, die allein in der ersten Zeile oder nach den genauen Worten `The answer is` oder `The final answer is` steht, ohne Fettschrift.

Im Terminal: `modelshot inspect SNAPSHOT --task ID` zeigt die Punkte nach Regel.

### Antwort beurteilen

Bewertet eine Freitextantwort oder ersetzt eine automatische Bewertung. Die Beurteilung wird als neuer Snapshot gespeichert, das Original bleibt unverändert.

1. Wählen Sie unter **Antworten** eine Antwort mit dem Status **Vollständig**.
2. Wählen Sie **Antwort beurteilen**. Auch bei einer bereits bewerteten Antwort heißt die Schaltfläche **Antwort beurteilen**.
3. Geben Sie Ihren Namen ein. Wählen Sie für jedes Kriterium **Erfüllt** oder **Nicht erfüllt** und begründen Sie Ihre Entscheidung.
4. Wählen Sie **Beurteilung speichern**.

Ohne Kriterien erhält eine Antwort die volle Punktzahl oder null Punkte. Beurteilen Sie für einen Vergleich dieselbe Frage in beiden Durchläufen. Nur Bewertungen nach derselben Methode sind vergleichbar.

> Ihr Name und Ihre Begründungen werden im Snapshot gespeichert und erscheinen in vollständigen Berichten.

Im Terminal: `modelshot review SNAPSHOT` zeigt die wartenden Antworten und `--task ID` öffnet eine.

### Snapshot-Datei

Hier sehen Sie, woher der Snapshot stammt, welche Kosten der Anbieter gemeldet hat und ob die Datei die Prüfung bestanden hat.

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

> Das Judge-Modell erhält die Frage, die erwartete Antwort, die Kriterien und die Antwort des getesteten Modells. In der Cloud ist `--allow-remote` erforderlich. Der Anbieter kann jede Anfrage in Rechnung stellen.

Eine Antwort kann das Judge-Modell in die Irre führen. Prüfen Sie die Begründung unter **Warum dieser Score**. Bei einem unbrauchbaren Urteil bleibt die Bewertung unverändert.

Die Kosten für das Judge-Modell werden separat ausgewiesen. Der neue Snapshot enthält auch die bisherigen Bewertungen und deren Kosten. Wer die Beträge der Kopien addiert, zählt diese Kosten mehrfach.

Im Terminal: `modelshot judge SNAPSHOT --task ID --provider PROVIDER --model MODEL`.

### Scores nach Fähigkeit

Score und Anteil bewerteter Antworten für jede Fähigkeit in einem Snapshot.

**Spannweite pro Frage** ist der mittlere Abstand zwischen dem besten und dem schlechtesten Versuch einer Frage. Dafür sind mehrere [Versuche](#attempts-per-task) nötig.

Bei **Schnell** steht jede Zeile für eine einzige Frage. Schließen Sie daraus nicht auf eine Fähigkeit.

**Möglicher Deckeneffekt · alle perfekt** und **Möglicher Bodeneffekt · alle null** erscheinen bei Fähigkeiten mit mindestens 12 Fragen. Am oberen Ende der Skala sind weitere Verbesserungen nicht messbar, am unteren Ende weitere Verschlechterungen.

Im Terminal: `modelshot inspect SNAPSHOT --skills`.

### Modell und Einstellungen

Vergleichen Sie die angeforderten Einstellungen mit den Angaben des Anbieters.

**Angefordert** zeigt die Einstellungen des Durchlaufs. **Nicht festgelegt** kennzeichnet Einstellungen, die dem Anbieter überlassen waren.

**Gemeldet** zeigt Modell, Version, Host und Token-Zahlen, die der Anbieter gemeldet hat. Bei Ollama kommen Digest und Quantisierung der Modelldatei hinzu. **Latenz** misst Modelshot selbst, Retries eingeschlossen. **Nicht gemeldet** bedeutet weder null noch ausgeschaltet.

Gleiche Namen und Versionen beweisen nicht, dass beide Durchläufe dasselbe Modell verwendet haben.

Im Terminal: `modelshot inspect SNAPSHOT`.

### Änderungen nach Fragengruppe

Vergleicht jede Kategorie der beiden Snapshots mit Änderung, Intervall und exaktem Test.

Für jede Kategorie zählen nur vergleichbare Antworten. Der Score kann daher vom Einzelwert des Durchlaufs abweichen. Ein ungefüllter Punkt kennzeichnet ein fehlendes Intervall. Bewegen Sie den Mauszeiger darüber, um den Grund zu sehen.

Für **Wiederholt, alle** gilt der p-Wert. Für einzelne Kategorien verwenden Sie den korrigierten Wert unter **Holm**. Die Korrektur berücksichtigt gleichzeitige Tests mehrerer Kategorien, aber keine weiteren Testläufe.

Im Terminal: `modelshot compare BASELINE LATEST --details`.

### Grenzen eines Vergleichs

Nennt, was einen Vergleich verzerren kann: fehlende Bewertungen, abweichende Einstellungen und mehrfach vorkommende neue Fragen.

Bevor Sie eine Änderung melden, prüfen Sie den Anteil bewerteter Antworten, die abweichenden Einstellungen und die geänderten Antworten. Führen Sie später einen [erneuten Test](#check-again) durch, um zu sehen, ob sie bestehen bleibt.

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
| **Die Prompts der neuen Fragen überschneiden sich** | Ein Prompt der neuen Fragen im letzten Durchlauf kommt bereits in der Vergleichsbasis vor. Die Scores für neue Fragen sind daher rein deskriptiv. |
| **Die Zahl der Operationen in den neuen Fragen unterscheidet sich** | Die Mischung der neuen Fragen hat sich geändert. Orientieren Sie sich an den wiederholten. |
| **Die Scores für wiederholte und neue Fragen haben sich weiter voneinander entfernt** | Der Abstand ist um mindestens 5 Prozentpunkte gewachsen. Das allein belegt nicht, dass das Modell die Fragen kannte. |

**Abweichende Einstellungen** zeigt die Werte beider Durchläufe. **Operationen der neuen Fragen nach Schwierigkeitsstufe** zählt die Arten neuer Fragen in jedem.

Im Terminal: `modelshot compare BASELINE LATEST --details`. Die Option `--method` vergleicht nur eine Bewertungsart.

### Bericht exportieren

Exportieren Sie einen Snapshot oder einen Vergleich als HTML-Datei. Sie lässt sich offline in einem Browser mit aktiviertem JavaScript öffnen.

| Option | Inhalt |
| --- | --- |
| **Alle Inhalte** | Fragen, Antworten, Einstellungen, Kosten und Beurteilungen |
| **Nur Gesamtwerte** | Scores, Anteil bewerteter Antworten und Hinweise, ohne Texte und Namen |

> Ein vollständiger Bericht enthält alles, was im Snapshot steht. Prüfen Sie ihn vor dem Weitergeben auf private Daten. Auch die Scores eines Berichts mit Gesamtwerten können einen Durchlauf erkennbar machen.

**Verlauf einschließen** ergänzt die Scores früherer vergleichbarer Snapshots. Bewahren Sie den Snapshot für erneute Tests auf. Der Bericht allein reicht dafür nicht aus.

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

Hier finden Sie die verfügbaren Benchmark-Größen, Ihre Bibliothek und ein öffentliches Beispiel.

Wählen Sie einen Benchmark, um seine Fragen zu sehen. **Neuer Benchmark** öffnet den [Editor](#new-question-set), **Benchmark importieren…** eine [Datei](#import-a-question-set) und **Marketplace durchsuchen** zeigt [geteilte Benchmarks](#marketplace-page).

Im Terminal: `modelshot benchmark list`.

### Ihre Bibliothek

Die auf diesem Computer gespeicherten Benchmarks, mit einem Eintrag pro Version.

Wählen Sie einen Eintrag, um ihn anzusehen, auszuführen, zu bearbeiten oder zu exportieren. Zum Löschen entfernen Sie seine Datei `.modelshot-pack` aus `benchmarks` im [Datenordner](#data-folder). Snapshots behalten eine eigene Kopie der Fragen.

Im Terminal: `modelshot benchmark list` und `modelshot benchmark add FILE`.

### Benchmark importieren

Öffnet eine Benchmark-Datei oder eine Tabelle mit Fragen. Die Datei wird zuerst geprüft, enthaltener Code wird nicht ausgeführt.

| Datei | Ergebnis |
| --- | --- |
| `.modelshot-pack` | Öffnet eine [Vorschau](#preview-a-question-set). **Zur Bibliothek hinzufügen** speichert eine Kopie. Limit: 4 MiB. |
| `.csv`, `.tsv`, `.txt` | [Importiert die Zeilen](#import-from-a-spreadsheet) als Fragen. Limit: 1 MiB. |
| `.xlsx`, `.ods`, `.numbers` | Nicht unterstützt. Speichern Sie die Tabelle zuerst als CSV. |

Modelshot nennt bei fehlerhaften Dateien den Grund für die Ablehnung. Die Meldung „**der SHA-256 der geteilten Benchmark-Datei stimmt nicht überein**“ weist auf eine Änderung nach dem Speichern hin. Aktualisieren Sie Modelshot bei folgender Meldung: „**dieser Benchmark braucht eine neuere Version von Modelshot.**“

Eine gültige Prüfsumme zeigt nicht, wer die Fragen geschrieben hat, ob die Antworten stimmen oder ob Sie sie weitergeben dürfen.

Im Terminal: `modelshot benchmark add FILE`.

### Öffentliches Beispiel

30 veröffentlichte Denkaufgaben aus BIG-Bench Extra Hard: mehrstufiges Rechnen, räumliches Denken und die Reihenfolge von Ereignissen.

Sie sind schwerer als die mitgelieferten Fragen. Ein Durchlauf verbraucht etwa 32.000 bis 36.000 Eingabe-Token. Die Fragen ändern sich nicht, einen Score für neue Fragen gibt es daher nicht.

- Bewertet wird mit [Kurze Antwort (BBEH v1)](#grading). Ergänzen Sie einen [System-Prompt](#system-prompt) wie `End your reply with one line in this form: The answer is: …` und behalten Sie ihn in jedem Durchlauf bei.
- Modelle haben diese Fragen möglicherweise im Training gesehen. Die Auswahl ist inoffiziell und klein, ihre Scores sind daher nicht mit veröffentlichten vergleichbar.

Lizenz: [CC BY 4.0](https://creativecommons.org/licenses/by/4.0/). Die räumlichen Fragen enthalten Text aus [SpatialEvalLLM](https://github.com/runopti/SpatialEvalLLM), Copyright (c) 2024 Yutaro Yamada, unter der [MIT-Lizenz](https://github.com/runopti/SpatialEvalLLM/blob/main/LICENSE). Behalten Sie beide Hinweise bei, wenn Sie die Fragen weitergeben.

Im Terminal: `modelshot snapshot --pack example`.

### Benchmark-Vorschau

Zeigt Fragen, erwartete Antworten, Bewertungsarten und Herkunftsangaben. Es wird nichts gesendet.

**In neuem Snapshot verwenden** wählt den Benchmark für einen Durchlauf und **Bearbeiten** öffnet eine Kopie im [Editor](#question-set-editor). **Quelle und Prüfung** zeigt Herkunft und Prüfsumme.

Wenn Sie nur bestimmte Fragen stellen möchten, wählen Sie **Bearbeiten**, deaktivieren Sie die übrigen Fragen und klicken Sie auf **Neue Version speichern**.

Im Terminal: `modelshot benchmark show NAME --questions`.

### Benchmark exportieren

Speichert einen Benchmark als Datei für einen anderen Computer. Es wird nichts hochgeladen.

Öffnen Sie die Vorschau und wählen Sie **Kopie weitergeben** › **Benchmark exportieren…**. Die andere Person wählt **Benchmark importieren…**.

> Die Datei enthält alle Fragen und erwarteten Antworten als Klartext. Prüfen Sie sie auf private Daten. Öffentlich gewordene Fragen können in die Trainingsdaten von Modellen gelangen.

Im Terminal: `modelshot benchmark export NAME --out FILE`.

## Marketplace

### Seite „Marketplace“

Zeigt Benchmarks, die andere geteilt haben. Ansehen und Herunterladen sind kostenlos und brauchen kein Konto.

Wählen Sie eine Zeile für weitere Details. **Downloads** zählt die Downloads der letzten 30 Tage. Der Durchschnitt erscheint ab fünf Bewertungen. Weder die Downloadzahl noch die Bewertung belegt, dass die Antworten stimmen.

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

- **Autor** zeigt den bei der Veröffentlichung angegebenen Namen, **Veröffentlicht von** das verwendete GitHub-Konto.
- **Alle Fragen ansehen** zeigt sie mit ihren erwarteten Antworten. Lesen Sie sie, bevor Sie sich auf einen Score verlassen.
- **Früherer Autor** nennt die Quelle eines angepassten Benchmarks, dessen Lizenz weiterhin gilt.

Im Terminal: `modelshot marketplace show NAME`.

### Geteilten Benchmark herunterladen

Vergleicht die Datei mit der Liste und speichert sie in Ihrer Bibliothek.

Wählen Sie **Herunterladen** und dann **In neuem Snapshot verwenden**. Der Benchmark funktioniert danach auch offline. Eine neue Version wird neben der bisherigen gespeichert. Nur Snapshots derselben Version sind vergleichbar.

Weicht die Datei von der Liste ab, wird nichts gespeichert. Wählen Sie **Aktualisieren** und versuchen Sie es erneut. Weicht sie weiterhin ab, [melden Sie den Benchmark](#report-a-shared-question-set).

Im Terminal: `modelshot marketplace get NAME`.

## Benchmarks veröffentlichen und bewerten

### Bei einem Marketplace anmelden

Anmeldung mit GitHub, um Benchmarks zu veröffentlichen und zu bewerten. Modelshot sieht Ihr Passwort nie.

1. Wählen Sie **Marketplace** › **Anmelden** › **Weiter mit GitHub**.
2. Wählen Sie **Code kopieren und GitHub öffnen** und fügen Sie den Code unter `https://github.com/login/device` ein.
3. Bestätigen Sie **Modelshot Marketplace** und kehren Sie zur App zurück.

> Geben Sie nur selbst angeforderte Codes ein. Mit einem fremden Code ermöglichen Sie einer anderen Person, in Ihrem Namen zu handeln.

Der Marketplace erhält Ihren GitHub-Nutzernamen, Ihre Konto-ID und das Erstellungsdatum des Kontos. App und Terminal verwenden dieselbe Sitzung. Sie gilt 90 Tage. **Überall abmelden** beendet alle Sitzungen.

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
3. Geben Sie Titel, Beschreibung, Themen und Lizenz an und aktivieren Sie beide Kontrollkästchen.
4. Wählen Sie **Veröffentlichen**.

| Lizenz | Bedingungen |
| --- | --- |
| `CC-BY-4.0` | Namensnennung. Voreinstellung. |
| `CC0-1.0` | Keine. |
| `CC-BY-SA-4.0` | Namensnennung und dieselbe Lizenz für Bearbeitungen. |
| `MIT` | Copyright- und Lizenzhinweis beibehalten. |
| `Apache-2.0` | Hinweise beibehalten. Enthält eine Patentlizenz. |

Veröffentlichen Sie nur, was Sie weitergeben dürfen. Frühere Autoren und Bedingungen bleiben in der Datei.

Die Moderation muss Ihre ersten Versionen freigeben. Veröffentlichte Versionen lassen sich nicht ändern. Veröffentlichen Sie Korrekturen unter einer höheren Versionsnummer. Limits: 1 MB pro Datei, 10 MB pro Konto und 10 Versionen pro Tag.

Im Terminal: `modelshot marketplace prepare` erstellt die Datei und `modelshot marketplace publish` sendet sie.

### Geteilten Benchmark bewerten

Vergeben Sie einen bis fünf Sterne und schreiben Sie optional einen Kommentar. Beides erscheint öffentlich unter Ihrem GitHub-Namen.

Ihr GitHub-Konto muss mindestens 30 Tage alt sein, und eigene Benchmarks können Sie nicht bewerten. Sie können die Bewertung später ändern oder löschen. Neue Bewertungen erscheinen manchmal erst nach etwa zehn Minuten.

Im Terminal: `modelshot marketplace rate`, `modelshot marketplace unrate` und `modelshot marketplace ratings`.

### Geteilten Benchmark melden

Meldet der Moderation falsche Antworten, kopierte Inhalte, private Daten oder schädliche Inhalte. Ein Konto ist nicht nötig.

Wählen Sie **Problem melden**, geben Sie den Grund an und nennen Sie die betroffene Frage. Der Herausgeber sieht Ihren Namen nicht. Wenn Sie angemeldet sind, deaktivieren Sie **Mit meinem GitHub-Namen senden**, um die Meldung ohne Ihren Namen einzureichen. Anonyme Meldungen können Sie später nicht löschen.

Im Terminal: `modelshot marketplace report` und `modelshot marketplace unreport`.

### Seite „Moderation“

Nur Moderatoren sehen diese Seite. Hier geben sie neue Benchmarks frei und bearbeiten Meldungen.

- **Wartet auf Freigabe**: Lesen Sie alle Fragen, damit **Freigeben** verfügbar wird. Die Freigabe gilt nur für die gelesene Datei.
- **Meldungen**: **Ausblenden…** entfernt die Version und schließt ihre Meldungen. **Meldungen schließen** lässt sie öffentlich.
- **Konto schließen…** blendet alles aus, was das Konto veröffentlicht hat, und sperrt es.

> Diese Entscheidungen lassen sich nicht rückgängig machen. Die betroffene Person sieht den Grund, den Sie angeben.

Im Terminal: `modelshot marketplace moderate`.

## Benchmark erstellen

### Neuer Benchmark

Wählen Sie die Bewertungsart für die erste Frage. Später können Sie jede Frage einzeln bearbeiten.

| Auswahl | Für |
| --- | --- |
| **Kurze Antworten** | Wörter, Zahlen oder Auswahloptionen wie `Paris`, `85` oder `B` |
| **Freitextantworten** | Freitext, den eine Person oder ein Judge-Modell bewertet |
| **JSON-Antworten** | Mehrere Werte auf einmal |

**Fragen aus einer Tabelle einfügen** importiert eine [Tabelle](#import-from-a-spreadsheet). **Beispiel bearbeiten** öffnet drei fertige Fragen.

Im Terminal: `modelshot benchmark new --out quiz.json`.

### Benchmark-Editor

Erstellen und bearbeiten Sie auf diesem Computer bis zu 50 Fragen pro Benchmark.

1. Verwenden Sie im Feld **Name** nur Buchstaben von A bis Z, Ziffern, Bindestriche, Unterstriche und Punkte.
2. Schreiben Sie jede [Frage mit ihrer Antwort](#question-and-answer) und wählen Sie eine [Bewertungsart](#grading-method).
3. Testen Sie Antworten mit [Antwort ausprobieren](#test-an-answer).
4. Wählen Sie [Benchmark speichern](#save-a-question-set).

Der [exakte Test](#interpreting-score-changes) kann den Schwellenwert erst ab sechs vergleichbaren wiederholten Fragen erreichen. Für das Intervall sind mindestens 12 erforderlich. Die Anzahl allein genügt in beiden Fällen nicht.

Beim Seitenwechsel bleibt Ihr Entwurf erhalten. Speichern Sie ihn, um ihn dauerhaft zu behalten. Die gespeicherte Version enthält nur ausgewählte Fragen.

Im Terminal: `modelshot benchmark edit NAME --out quiz.json`, dann `modelshot benchmark save quiz.json`.

### Frage und Antwort

Der Text, den das Modell erhält, und die Antwort, die der Bewertung dient.

Das Modell erhält nur die Frage und den [System-Prompt](#system-prompt). Geben Sie alle nötigen Daten an und legen Sie Einheit, Rundung und Antwortformat fest.

| Unvollständig | Vollständig |
| --- | --- |
| `When does the parcel arrive?` | `A parcel leaves on Friday and arrives 3 working days later. Do not count the day it leaves. On which weekday does it arrive?` |

**Erklärung (optional)** erscheint in den Ergebnissen unter der erwarteten Antwort.

> Wer den Benchmark, einen Snapshot oder einen vollständigen Bericht hat, kann die Antworten und Erklärungen lesen.

Limits: 96 KiB für eine Frage, 8 KiB für eine Antwort und 4 KiB für eine Erklärung.

Im Terminal: die Felder `question`, `answer` und `explanation` des Bogens. Siehe [Befehle für Benchmarks](#benchmark-commands).

### Bewertungsart

Wählen Sie für jede Frage eine Bewertungsmethode. Vor der Mittelwertbildung teilt Modelshot die erreichten Punkte je Frage durch die jeweils mögliche Höchstpunktzahl.

Bei **Kurze Antwort** ermittelt Modelshot zuerst die endgültige Antwort und vergleicht sie dann mit der erwarteten. Es erkennt `The answer is: 42`, `Answer: 42`, `\boxed{42}` und entsprechende Formulierungen auf Spanisch, Französisch, Deutsch, Portugiesisch und Italienisch. Ohne Kennzeichnung sollte die Antwort allein in der ersten oder letzten Zeile stehen oder den Wortlaut der Frage aufgreifen, etwa `The capital of France is Paris.`

| Erwartet | Antwort | Punkt |
| --- | --- | --- |
| `Paris` | `It lies on the Seine. The answer is: paris.` | Ja |
| `Paris` | `The answer is: Paris, France` | Nein, ein Wort zu viel |
| `Velázquez` | `The answer is: Velazquez` | Nein, Akzent fehlt |
| `42` | `The answer is: 42 or 43` | Nein, zwei Antworten |
| `42` | `The answer is: 42. No, wait: 41` | Nein, zurückgenommen |
| `1000` | `The answer is: 1,000` | Ja |
| `0.25` | `The answer is: 1/4` | Ja, gleicher Wert |
| `85` | `The answer is: $85` | Ja, außer die Frage verwendet eine andere Währung |
| `08:30` | `The answer is: 8:30 AM` | Ja |
| `85 minutes` | `85` | Nein, außer die Frage nennt die Einheit |
| `85 minutes` | `1 hour 25 minutes` | Ja, außer die Frage verlangt Minuten |
| `B` bei `A) Shark B) Dolphin` | `Dolphin` | Ja |
| `B` bei `A) Shark B) Dolphin` | `A) Dolphin` | Nein, der Buchstabe passt nicht zum Text |
| `Yes` bei `What does print("Yes") show?` | `yes` | Nein, hier zählt die Großschreibung |
| `1/3` | `0.33` | Nein, gerundeter Wert |
| `3.10` als Version | `3.1` | Nein |

Bei kurzen Antworten spielen Groß- und Kleinschreibung, Fettdruck und der Schlusspunkt meist keine Rolle. Die Frage kann ein Format wie `YYYY-MM-DD` vorgeben. Schreiben Sie die erwartete Antwort ohne Tausendertrennzeichen und mit Dezimalpunkt. In der Modellantwort kann `1,234` sowohl für `1234` als auch für `1.234` stehen.

**Modell auffordern, die Antwort mit „The answer is: …“ zu beenden** ergänzt die Frage um diese Anweisung auf Englisch. Deaktivieren Sie das Kästchen, wenn Ihre Frage den Schluss bereits vorgibt.

Bei **Exakter Text** muss jedes Zeichen übereinstimmen, auch Leerzeichen und Zeilenumbrüche. Weisen Sie das Modell an, ausschließlich den verlangten Text auszugeben.

Bei **JSON-Felder** muss die Antwort aus einem einzigen JSON-Objekt bestehen, ohne Begleittext oder Codeblock. Legen Sie 1 bis 12 Schlüssel fest. Für genau diese Schlüssel in beliebiger Reihenfolge gibt es einen Punkt. Jeder richtige Wert zählt einen Punkt, auch wenn ein Schlüssel fehlt oder hinzukommt. `135`, `135.0` und `"135"` gelten als verschiedene Werte.

Legen Sie für **Freitextantwort** 1 bis 12 Kriterien fest, die sich mit Ja oder Nein prüfen lassen, etwa `Names the two causes`. Die Antwort bleibt unbewertet, bis eine [Person](#review-an-answer) oder ein [Judge-Modell](#ai-judge) die Kriterien anwendet.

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

Importieren Sie Fragen und Antworten aus zwei benachbarten Tabellenspalten. Die Fragen stehen links, die Antworten rechts.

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

Mit mehreren Varianten pro Frage erhält das Modell bei jedem Test auch neue Fragen.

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

Modelshot prüft das Format der Antworten. Prüfen Sie vor dem ersten Test selbst, ob der Inhalt stimmt. Jede neue Version beginnt eine eigene Reihe.

Im Terminal: `modelshot benchmark check FILE` und `modelshot benchmark save FILE`.

## Einstellungen und Extras

### Seite „Einstellungen“

Sprache, Darstellung und Startverhalten der App. Änderungen gelten sofort und wirken sich nicht auf Snapshots oder Anfragen aus.

Die Einstellungen eines Durchlaufs finden Sie unter [Neuer Snapshot](#new-check). Mit [Als Standard speichern](#save-defaults) bleiben sie erhalten.

Im Terminal: `modelshot config` zeigt oder ändert die Standardwerte für Durchläufe. Die Einstellungen dieser Seite gelten nur für die App.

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

Animationen sind unabhängig von der Systemeinstellung standardmäßig aktiv. Mit dieser Option schalten Sie sie aus.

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

Um einen anderen Datenordner zu verwenden, setzen Sie `MODELSHOT_HOME` vor dem Start der App oder der Ausführung eines Befehls auf einen absoluten Pfad.

```sh
export MODELSHOT_HOME="$HOME/modelshot-work"
modelshot-desktop
```

Verwenden Sie in PowerShell `$env:MODELSHOT_HOME = "$HOME\modelshot-work"`.

Im Terminal: `modelshot paths`.

### Daten sichern oder verschieben

Kopieren Sie den Datenordner, während Modelshot geschlossen ist. Eine automatische Sicherung gibt es nicht.

Installieren Sie auf dem neuen Computer dieselbe oder eine neuere Version. Starten und schließen Sie Modelshot einmal. Kopieren Sie anschließend die Dateien in den Datenordner.

- Kopieren Sie `marketplace` nicht mit. Die Sitzungsdatei darin ermöglicht den Zugriff auf Ihr Konto. Lassen Sie auch `history.sqlite3` aus. Modelshot erstellt den Index neu.
- Gespeicherte API-Schlüssel liegen im Passwortspeicher des Systems. Geben Sie sie auf dem neuen Computer erneut ein.
- Lassen Sie den Ordner auf einem lokalen Datenträger. Manche Netzlaufwerke unterstützen die Dateisperren nicht, die ein Durchlauf braucht.

> Die Dateien sind unverschlüsselt. Wer Zugriff auf die Kopie hat, kann Fragen und Antworten lesen.

Im Terminal: `modelshot verify FILE` prüft einen kopierten Snapshot.

### Private Daten

Modelshot erhebt keine Nutzungsdaten. Ihre Daten bleiben bis auf die hier genannten Verbindungen auf diesem Computer.

| Aktion | Was gesendet wird |
| --- | --- |
| Cloud-Durchlauf | Der Anbieter erhält Fragen, System-Prompt, Einstellungen und API-Schlüssel. |
| Kostenabfrage bei OpenRouter | Fehlt die Kostenangabe und enthält die Antwort eine Anfrage-ID, sendet Modelshot diese ID und den API-Schlüssel an OpenRouter. |
| Lokaler Server | Fragen, System-Prompt und Einstellungen. Der Server kann sie weiterleiten. |
| **Modelle laden** | Eine Anfrage nach der Liste, bei Cloud-Anbietern mit Schlüssel |
| [Judge-Modell](#ai-judge) | Frage, erwartete Antwort, Kriterien und Antwort des getesteten Modells an den Anbieter des Judge-Modells |
| **Marketplace** | Anfragen nach Listen und Dateien und was Sie veröffentlichen, bewerten oder melden |

Snapshots, Berichte und Benchmarks sind unverschlüsselte Dateien. Ein Snapshot enthält Fragen, Antworten, System-Prompt, Einstellungen und Kosten. Nur ein [Bericht mit Gesamtwerten](#export-a-report) lässt sie weg.

Modelshot speichert oder sendet keinen Text, in dem es einen Ihrer API-Schlüssel erkennt, und verwirft Antworten, die einen enthalten. Es erkennt nur vollständige Schlüssel. Widerrufen Sie daher jeden Schlüssel, der bekannt geworden sein könnte.

Melden Sie Sicherheitslücken vertraulich über die [Sicherheitsseite](https://github.com/occarjlg6/modelshot/security).

### Beschädigte Einstellungen

Wenn Modelshot die Einstellungen nicht lesen kann, startet die App mit den Standardwerten. Snapshots bleiben davon unberührt.

Wählen Sie bei `preferences.json` die Option **Alte Datei behalten und Standard wiederherstellen** und bei `saved.json` den Menüpunkt **Details** › **Alte Datei behalten und neu beginnen**. Modelshot verschiebt die alte Datei in einen Unterordner im [Datenordner](#data-folder). Dort können Sie sie mit einem Texteditor öffnen. Ist die Datei `interface.json` beschädigt, ersetzt Modelshot sie ohne Rückfrage.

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

**Namen von Snapshots.** Geben Sie für `SNAPSHOT` einen Pfad, ein eindeutiges ID-Präfix mit mindestens vier Zeichen, `latest` oder `baseline` an. Eine gleichnamige Datei im aktuellen Verzeichnis hat Vorrang.

**Erlaubnis.** Für Cloud-Anfragen benötigt Modelshot `--allow-remote`. Die Befehle laufen ohne weitere Rückfrage. Mit `--dry-run` sehen Sie die Anfragen vorab.

**Dateien.** Vorhandene Dateien werden nie überschrieben. Ohne `--out` landen Snapshots im [Datenordner](#data-folder).

**Exit-Codes**

| Code | Bedeutung |
| --- | --- |
| 0 | Erfolg. Ein Durchlauf gilt als erfolgreich, wenn mindestens eine Antwort vollständig ist. |
| 1 | Der Befehl oder eine verlangte Prüfung ist fehlgeschlagen. |
| 2 | Ungültige Argumente. |
| 130 | Mit Strg+C gestoppt, oder das lesende Programm wurde geschlossen. |

Ergebnisse erscheinen auf der Standardausgabe, Fehler und Fortschrittsmeldungen auf der Standardfehlerausgabe.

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

Führen Sie einen Benchmark aus oder testen Sie ein Modell anhand eines Snapshots erneut, einmalig oder nach Zeitplan.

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

`prepare --baseline SNAPSHOT` übernimmt die wiederholten Fragen eines Snapshots. Bewahren Sie die Datei `.private.json` im selben Ordner wie den Antwortbogen auf.

### Befehle zum Lesen

Mit diesen Befehlen können Sie Snapshots offline anzeigen, vergleichen, durchsuchen und prüfen. Die Dateien bleiben unverändert.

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

Bei Snapshots im aktuellen Format endet `compare --fail-on-regression` mit Code 1, wenn der [exakte Test](#interpreting-score-changes) einen Rückgang findet: p liegt bei höchstens 0,05, und mehr Antworten haben die volle Punktzahl verloren als neu erreicht. Code 1 gilt auch, wenn der Test nicht möglich ist: bei mehreren Versuchen pro Frage, weniger als sechs vergleichbaren wiederholten Fragen, zweimal demselben Snapshot oder einer neu bewerteten Kopie. Ein niedrigerer Score allein genügt nicht. Ohne diese Option endet ein erfolgreicher Vergleich auch bei einem Rückgang mit Code 0.

`--threshold` markiert Änderungen des Scores ab dieser Größe. Auf den exakten Test und den Exit-Code hat die Option keinen Einfluss. Der Standardwert beträgt 0,05, also 5 Prozentpunkte.

### Befehle zum Bewerten und Beurteilen

Bewerten gespeicherte Antworten erneut, durch eine Regel, eine Person oder ein Judge-Modell. Das Ergebnis ist ein neuer Snapshot.

| Befehl | Zweck |
| --- | --- |
| `regrade` | Wendet die automatischen Regeln offline erneut an |
| `review SNAPSHOT` | Listet ausstehende menschliche Beurteilungen auf, öffnet eine Antwort oder speichert die Bewertung |
| `judge` | Sendet eine Freitextantwort an ein [Judge-Modell](#ai-judge) |

```sh
modelshot review latest --task replay-007 --reviewer "Ana" \
    --mark "pass:Explains R1 correctly." \
    --mark "pass:Explains the hold under R2." \
    --mark "fail:Leaves out the limit in R3."
```

Geben Sie für jedes Kriterium ein `--mark` in der richtigen Reihenfolge an. `--verdict FILE` liest sie aus einer JSON-Datei.

> `judge` sendet die Frage, die erwartete Antwort, die Kriterien und die Antwort des getesteten Modells. In der Cloud ist `--allow-remote` erforderlich. Der Anbieter kann die Anfrage in Rechnung stellen.

Ist das Urteil des Judge-Modells unbrauchbar, wird seine Antwort gespeichert, die Bewertung bleibt bestehen und der Exit-Code ist 1.

### Befehle für Export und Verlauf

Erstellen Berichte und Bilder, zeigen die Liste der Snapshots und stellen unterbrochene Durchläufe wieder her.

| Befehl | Zweck |
| --- | --- |
| `export SNAPSHOT` | Schreibt einen [Bericht](#export-a-report) als HTML oder JSON. `--redact` lässt Texte und Namen weg. |
| `share SNAPSHOT` | Erstellt ein [Bild](#share-an-image). `--copy` legt es in die Zwischenablage. |
| `history` | Zeigt die Liste der Snapshots. `--json` gibt vollständige IDs und Pfade aus. |
| `baseline` | Legt die [Vergleichsbasis](#earlier-check) fest |
| `trend` | Zeigt, wie sich der Score einer Reihe entwickelt hat |
| `recover` | Speichert die Antworten eines [unterbrochenen Durchlaufs](#interrupted-damaged-and-duplicate-files), ohne etwas zu senden |

```sh
modelshot history --since 7d --model llama3.2
modelshot export latest --baseline baseline --out report.html
modelshot share latest --baseline baseline --copy
```

Ab drei Durchläufen zeigt `trend` die Steigung pro Durchlauf, den größten Sprung und den stärksten Rückgang gegenüber einem früheren Höchstwert in Prozentpunkten. Diese Kennzahlen beschreiben den Verlauf. Ein statistischer Test findet nicht statt.

### Befehle für Benchmarks

Erstellen, prüfen und verwalten Benchmarks. Alle arbeiten offline.

| Befehl | Zweck |
| --- | --- |
| `benchmark list` | Zeigt die Bibliothek, die verfügbaren Benchmark-Größen und das öffentliche Beispiel |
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

Jeder Eintrag im JSON-Bogen benötigt `question` und `answer`. Bei `"rule": "written"` ist stattdessen `criteria` erforderlich. Eine Musterantwort ist optional. Bei mehreren Varianten gehören `question`, `answer` und gegebenenfalls `explanation` in den jeweiligen Eintrag von `versions`. Die Felder `topic`, `skill`, `level` und `id` sind optional.

`NAME` wählt die neueste Version aus. Mit `Quiz@2` wählen Sie Version 2 des Benchmarks Quiz.

### Befehle für den Marketplace

Hier können Sie Benchmarks suchen, herunterladen, veröffentlichen und bewerten oder eine gemeinsame Liste für Ihr Team verwalten.

| Befehl | Zweck |
| --- | --- |
| `marketplace list`, `show`, `get` | Liste und Details ansehen und [herunterladen](#download-a-shared-question-set). Ein Konto ist nicht nötig. |
| `marketplace login`, `logout`, `account` | [Anmelden](#sign-in-to-a-marketplace), abmelden und Konto anzeigen |
| `marketplace prepare`, `publish`, `withdraw` | Eine Version [veröffentlichen](#publish-a-question-set) oder zurückziehen |
| `marketplace ratings`, `rate`, `unrate` | [Bewertungen](#rate-a-shared-question-set) lesen, abgeben und löschen |
| `marketplace report`, `unreport` | Eine [Meldung](#report-a-shared-question-set) senden und löschen |
| `marketplace delete-account` | Löscht das Konto und alles, was es veröffentlicht hat |
| `marketplace accept`, `index` | Führen eine Liste in einem Ordner |
| `marketplace moderate` | Für die Moderation: `list`, `read`, `approve`, `hide`, `ratings`, `hide-rating`, `close-reports` und `close-account` |

Bereiten Sie zunächst die Datei vor. Beim ersten Aufruf zeigt `publish` die Adresse und das Datum der Nutzungsbedingungen an, ohne die Datei zu senden. Rufen Sie den Befehl mit `--accept-terms DATE` erneut auf, um die Bedingungen zu akzeptieren und den Benchmark zu veröffentlichen.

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
| `key list` | Zeigt für jeden Anbieter die Quelle des Schlüssels |
| `key save PROVIDER` | Speichert einen Schlüssel im [Passwortspeicher](#remember-a-key) |
| `key check PROVIDER` | Fragt den Anbieter, ob er den Schlüssel akzeptiert |
| `key unlock` | Entsperrt den Passwortspeicher |
| `key forget PROVIDER` | Löscht den gespeicherten Schlüssel. Ist er bekannt geworden, widerrufen Sie ihn beim Anbieter. |
| `models --provider PROVIDER` | Zeigt die Modelle eines Anbieters |
| `saved model` | `list`, `add`, `edit` und `delete` für [gespeicherte Modelle](#saved-models) |
| `saved profile` | `list`, `show`, `add`, `edit`, `copy` und `delete` für [Einstellungsprofile](#settings-profiles) |
| `saved reset` | Legt eine beschädigte `saved.json` beiseite |

`--key-from` wählt den Schlüssel eines Durchlaufs: `auto` (die Umgebungsvariable, dann der gespeicherte Schlüssel), `env`, `saved`, `ask` (verdeckte Eingabe) oder `stdin`.

Übergeben Sie Schlüssel nie als Argument. Sie können sonst im Befehlsverlauf der Shell stehen.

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

Unter Windows benötigt Modelshot Direct3D 12. Ohne Grafikkarte, etwa in einer virtuellen Maschine, kann die Oberfläche verzögert reagieren.

Die Pakete sind nicht signiert. Warnt das System vor beschädigter oder schädlicher Software, übergehen Sie die Warnung nicht. Vergleichen Sie die Prüfsumme mit der auf der [Seite mit den Versionen](https://github.com/occarjlg6/modelshot/releases).

### Durchlauf startet nicht

Die Meldung unter der Schaltfläche oder im Terminal nennt, was fehlt. Es wurde keine Frage gesendet.

| Meldung | Lösung |
| --- | --- |
| **Ihr lokaler Server verlangt einen Schlüssel, aber Modelshot sendet keinen an lokale Server.** | Schalten Sie die Schlüsselabfrage des lokalen Servers aus. |
| **OpenAI war nicht erreichbar. Prüfen Sie die Internetverbindung und versuchen Sie es erneut.** | Setzen Sie hinter einem Proxy `HTTPS_PROXY`, zum Beispiel auf `http://proxy.example:8080`. Proxy-Skripte werden nicht unterstützt. |
| **Dateien auf diesem Datenträger können nicht gesperrt werden, sodass zwei Programme dieselbe Datei gleichzeitig ändern könnten.** | Verschieben Sie den [Datenordner](#data-folder) auf einen lokalen Datenträger. |
| **Zugangsdaten eines Anbieters** | Entfernen Sie den API-Schlüssel aus der Frage, dem Namen oder dem System-Prompt. |
| **Vergleichsbasis und Modell müssen beide echt oder beide simuliert sein.** | Wählen Sie ein anderes Modell oder eine andere [Vergleichsbasis](#earlier-check). |
| **the key in OPENAI_API_KEY cannot be used** | Korrigieren oder entfernen Sie die Variable. Ein anderer Schlüssel wird nicht versucht. |
| **remote access requires explicit --allow-remote** | Mit `--allow-remote` erlauben Sie den Versand der Anfragen und eine mögliche Abrechnung durch den Anbieter. |
| **a simulation sends no requests** | Wählen Sie ein echtes Modell oder entfernen Sie die Einstellung. |

Lässt sich ein Schlüssel nicht speichern, siehe [Schlüssel speichern](#remember-a-key).

### Anfragen schlagen fehl

Fehlgeschlagene Anfragen bleiben unbewertet. Öffnen Sie eine unbewertete Antwort, um Status und HTTP-Code zu sehen.

| Code oder Status | Ursache und Lösung |
| --- | --- |
| HTTP 400 | Das Modell lehnt eine Einstellung ab oder der Name ist falsch. Prüfen Sie die [Modell-ID](#model-identifier) und leeren Sie die Felder [Temperatur](#temperature), [Top-p](#top-p) und [Reasoning-Aufwand](#reasoning-effort). |
| HTTP 401 oder 403 | Der Schlüssel ist falsch, widerrufen oder hat keinen Zugriff auf das Modell. Ein lokaler Server muss Anfragen ohne Schlüssel annehmen. |
| HTTP 404 | Modell oder Adresse gibt es nicht. |
| HTTP 429, **Ratenlimit** | Warten Sie, oder prüfen Sie Kontingent und Guthaben Ihres Kontos. |
| HTTP 5xx | Fehler beim Anbieter. Versuchen Sie es später erneut oder lesen Sie das Protokoll des lokalen Servers. |
| **Zeitüberschreitung** | Erhöhen Sie das [Zeitlimit](#timeout). |
| **Übertragungsfehler** | Prüfen Sie die Verbindung. Bei einem lokalen Server prüfen Sie, ob er unter der angegebenen [Serveradresse](#server-address) erreichbar ist. |
| **Abgeschnitten** | Erhöhen Sie [Max. Ausgabe-Token](#output-token-cap). Ist der Kontext des Modells voll, vergrößern Sie ihn: bis zu 12.000 Token für **Schnell** und 40.000 für die anderen Umfänge und für Stufe 3. |
| **Verworfen** | Die Antwort enthielt Ihren Schlüssel. Ersetzen Sie ihn und überprüfen Sie den Server. |

Der Durchlauf stoppt nach drei gleichen Fehlern in Folge und sofort, wenn der Schlüssel abgelehnt wird. Empfangene Antworten bleiben erhalten. Ist das Problem behoben, führen Sie einen [erneuten Test](#check-again) durch oder erstellen Sie einen neuen Snapshot.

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
| **Lesen oder Schreiben des Snapshots fehlgeschlagen** | Prüfen Sie den Datenträger und die Zugriffsrechte. Die Meldung nennt die Ursache. |
| **Zugangsdaten eines Anbieters** | Die Datei enthält einen Ihrer API-Schlüssel. Widerrufen Sie ihn beim Anbieter. |

Bewahren Sie die Datei mit der Endung `.private.json` unter ihrem ursprünglichen Namen im selben Ordner wie den Antwortbogen auf. Bei einem fehlerhaften Eintrag stellen Sie den ursprünglichen Fragetext und die Reihenfolge wieder her.
