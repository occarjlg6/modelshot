# Modelshot-Handbuch

Referenz zu allen Ansichten, Optionen und Befehlen von Modelshot. Um in der App den Abschnitt zu einem Bedienelement zu öffnen, wählen Sie das „?“ daneben oder klicken Sie bei gedrückter Strg-Taste auf das Element.

## Einstieg

### Überblick

Modelshot führt einen Benchmark mit einem KI-Modell aus und speichert Fragen, Antworten und Scores als Snapshot. Wiederholen Sie den Benchmark später, um beide Snapshots Antwort für Antwort zu vergleichen.

Ein Modell kann dieselbe Frage in zwei Durchläufen unterschiedlich beantworten, und ein Anbieter kann ein gehostetes Modell ohne Ankündigung ändern. Snapshots halten die Daten fest, die zum Vergleichen von Durchläufen nötig sind.

1. **Snapshot erstellen.** Wählen Sie ein Modell und einen Benchmark. Modelshot sendet die Fragen, bewertet die Antworten und speichert alles in einer Datei. Siehe [Neuer Snapshot](#new-snapshot).
2. **Erneut testen.** Modelshot wiederholt die Fragen des Snapshots. Bei den meisten Benchmarks kommen neue Fragen derselben Art hinzu. Siehe [Erneut testen](#recheck).
3. **Vergleichen.** Jede geänderte Antwort steht neben der früheren, mit der Begründung ihres Scores. Siehe [Ergebnisseite](#results-page).

Jeder Snapshot hat bis zu zwei Scores. **Wiederholte Fragen** umfasst die Fragen, die Wort für Wort wiederholt werden, sodass sich jede Antwort einer früheren zuordnen lässt. **Neue Fragen** umfasst andere Fragen derselben Art. Benchmarks mit festen Fragen haben nur den Score für wiederholte Fragen.

Grenzen der Ergebnisse:

- Ein niedrigerer Score beweist nicht, dass sich das Modell geändert hat. Auch zufällige Schwankungen, Einstellungen, fehlende Antworten und Änderungen am Dienst des Anbieters können einen Score beeinflussen. Siehe [Aussagekraft des Vergleichs](#interpreting-score-changes).
- Ein Score gilt für die Fragen des jeweiligen Benchmarks. Er ist keine allgemeine Bewertung des Modells.

Sie können die mitgelieferten Benchmarks verwenden, [eigene erstellen](#new-benchmark) oder Benchmarks aus dem [Marketplace](#marketplace-page) herunterladen.

Dateien werden auf diesem Computer gespeichert. Fragen werden nur an den Cloud-Anbieter gesendet, den Sie für einen Durchlauf autorisieren, oder an einen lokalen Server, der sie weiterleiten kann. Siehe [An Anbieter gesendete Daten](#data-sent-to-providers) und [Private Daten](#private-information).

Dieses Handbuch beschreibt die Desktop-App. Zeilen, die mit „Im Terminal“ beginnen, nennen den entsprechenden Befehl. Siehe [Grundlagen der Befehlszeile](#command-line-basics).

### Schnellstart

Erstellen Sie zwei simulierte Snapshots und vergleichen Sie sie. Dafür sind weder Konto noch API-Schlüssel oder Netzwerkverbindung erforderlich, und es wird nichts in Rechnung gestellt.

Solange kein Snapshot gespeichert ist, zeigt die Seite **Snapshots** diese Optionen:

| Option | Ergebnis |
| --- | --- |
| **Rundgang starten** | Zeigt die wichtigsten Ansichten an einem simulierten Beispiel. Nach dem Ende des Rundgangs heißt die Schaltfläche **Rundgang erneut starten**. Siehe [Rundgang](#guided-tour). |
| **Neuer Snapshot** | Öffnet das Formular für einen Snapshot. |
| **Snapshot-Datei öffnen…** | Öffnet eine vorhandene Datei. Siehe [Snapshot-Datei öffnen](#open-a-snapshot-file). |
| **Eigene Fragen schreiben** | Erstellt einen Benchmark. Siehe [Neuer Benchmark](#new-benchmark). |

So erstellen und vergleichen Sie zwei Snapshots:

1. Wählen Sie **Neuer Snapshot**. Bei einer Neuinstallation sind **Simulation**, **Alle richtig** und **Schnell** ausgewählt.
2. Wählen Sie **Snapshot erstellen**. Das Ergebnis zeigt **Alle 12 Antworten haben die volle Punktzahl erreicht**.
3. Wählen Sie **Erneut testen**, öffnen Sie **Modell ändern**, wählen Sie **Einige falsch** und dann **Snapshot erstellen**. Modelshot wiederholt die Fragen, speichert einen zweiten Snapshot und öffnet den Vergleich.
4. Prüfen Sie das Ergebnis: **Bei 2 von 6 wiederholten Fragen ist der Score gesunken**. Der Score für **Wiederholte Fragen** ist bei denselben Fragen von 100,0 % auf 66,7 % gesunken. Der Score für **Neue Fragen** zeigt dieselben Werte bei anderen Fragen. **6/6 in jedem Durchlauf bewertet** heißt, dass keine Antwort fehlt.
5. Prüfen Sie **Exakter Test**. Das Ergebnis lautet **Nicht eindeutig**, weil zwei verlorene Antworten zu wenige sind, um zufällige Schwankungen auszuschließen.
6. Wählen Sie **2 geänderte Antworten ansehen**. Zu jeder Antwort sehen Sie die Frage, die erwartete Antwort, die Antworten **Vorher** und **Nachher** sowie **Warum dieser Score**. Mit der Pfeiltaste nach unten gelangen Sie zur nächsten Antwort.
7. Wählen Sie **Analyse**, um die Scores der einzelnen Fragengruppen zu sehen.

Diese Zahlen sind simuliert und sagen nichts über ein echtes Modell aus.

**Offline-Beispiel ausführen** im Menü **Extras** öffnet einen ähnlichen Vergleich, ohne dass Sie eigene Snapshots erstellen. Dabei werden jedes Mal zwei kleine Dateien im Ordner `examples` im [Datenordner](#data-folder) gespeichert. Unter **Snapshots** erscheinen sie nicht.

Um ein echtes Modell zu testen, wählen Sie einen [Anbieter](#provider). Bevor etwas gesendet wird, zeigt eine Prüfseite die Höchstzahl der Anfragen. Durchläufe in der Cloud erfordern außerdem Ihre Autorisierung, weil sie in Rechnung gestellt werden können. Siehe [Anfragen prüfen](#review-requests).

Im Terminal erstellt `modelshot demo` das Beispiel und gibt den Vergleich aus.

### Rundgang

Eine Einführung in die wichtigsten Teile der App in acht Schritten, anhand eines simulierten Beispiels. Der Rundgang sendet keine Anfragen, und es wird nichts in Rechnung gestellt.

So starten Sie ihn:

- **Rundgang starten** auf der Begrüßungsseite, im Menü **Extras** oder auf der [Seite „Einstellungen“](#settings-page).
- Derselbe Eintrag in der Liste [Erste Schritte](#first-steps).
- Derselbe Eintrag in der [Suche](#search).

Jeder Schritt umrandet einen Teil des Fensters und dunkelt den Rest ab. Eine Karte daneben erklärt ihn. Sie hat diese Bedienelemente:

| Bedienelement | Taste | Funktion |
| --- | --- | --- |
| **Weiter** | Pfeiltaste nach rechts oder Eingabetaste | Geht zum nächsten Schritt. |
| **Zurück** | Pfeiltaste nach links | Geht einen Schritt zurück. Fehlt beim ersten Schritt. |
| **Fertig** | Pfeiltaste nach rechts oder Eingabetaste | Beendet den Rundgang beim letzten Schritt. |
| Das Kreuz, **Rundgang beenden** | Esc | Beendet den Rundgang vorzeitig. |

**1 von 8** zeigt den aktuellen Schritt. Klicks außerhalb der Karte haben während des Rundgangs keine Wirkung. Das Fragezeichen auf der Karte oder F1 öffnet dieses Handbuch.

Die Schritte 1 bis 4 erklären einen Vergleich: das Ergebnis, die beiden Scores, den exakten Test und das Antwortraster. Schritt 5 öffnet eine Antwort. Schritt 6 zeigt **Erneut testen**. Die Schritte 7 und 8 zeigen das Formular für einen neuen Snapshot und die Angaben, die dort vor dem Senden stehen.

Nach **Fertig** bleibt das Formular für einen neuen Snapshot mit Ihren früheren Eingaben geöffnet. Das Beispiel wird geschlossen, und Ihr vorheriger Snapshot und Ihre [Vergleichsbasis](#baseline) sind wieder da. Wenn Sie den Rundgang vorzeitig beenden, kehren Sie zur vorherigen Seite zurück. War nichts geöffnet und nichts gespeichert, bleibt das Beispiel geöffnet.

Der Rundgang erstellt keinen eigenen Snapshot für Sie und erteilt keine Erlaubnis, Fragen an ein Modell zu senden. Bei jedem Start speichert er zwei kleine Dateien im Ordner `examples` im [Datenordner](#data-folder).

War beim Start das Formular für einen erneuten Test geöffnet, führt ein vorzeitiges Ende zum Snapshot zurück und nicht zum Formular. Während eines Durchlaufs, den Sie gestartet haben, lässt sich der Rundgang nicht starten. Eine Datei, die Sie auf das Fenster ziehen, beendet den Rundgang und wird geöffnet.

Im Terminal gibt es keinen Rundgang. `modelshot demo` erstellt dasselbe simulierte Beispiel und nennt die nächsten Befehle.

### Erste Schritte

Eine Checkliste mit vier einführenden Aufgaben oben auf der Seite „Snapshots“. Jeder Eintrag wird abgehakt, sobald Sie ihn erledigt haben.

| Schritt | Funktion | Erledigt, wenn |
| --- | --- | --- |
| **Rundgang starten** | Startet den [Rundgang](#guided-tour). | Sie am Ende **Fertig** gewählt haben. |
| **Snapshot erstellen** | Keine. Die Liste erscheint erst nach Ihrem ersten Snapshot. | ein Snapshot gespeichert ist. |
| **Erneut testen** | Öffnet das Formular, das den neuesten Snapshot wiederholt. Es wird keine Frage gesendet, bis Sie dort den Durchlauf starten. | ein [erneuter Test](#recheck) gespeichert ist, auch aus einem Zeitplan oder Terminal. |
| **Eigene Fragen schreiben** | Öffnet die Seite für einen [neuen Benchmark](#new-benchmark). | Sie einen Benchmark gespeichert haben, den Sie in der App geschrieben oder geändert haben. |

Ein Text wie **2 von 4 erledigt** zählt die Häkchen. Ein erledigter Schritt bleibt in der Liste, lässt sich aber nicht mehr auswählen. Benchmarks, die Sie nur importiert oder heruntergeladen haben, zählen nicht als eigene Fragen.

Die Liste ist sichtbar, solange ein bis fünf Snapshots gespeichert sind. Sie verschwindet, wenn alle vier Schritte erledigt sind oder der sechste Snapshot gespeichert wird.

Mit **Ausblenden** entfernen Sie die Liste früher. Um sie wieder anzuzeigen, schalten Sie auf der [Seite „Einstellungen“](#settings-page) unter **Einstieg** die Option **Erste Schritte** ein. Auch [Standard wiederherstellen](#restore-defaults) bringt sie zurück. Sonst ändert das Ausblenden nichts.

Im Terminal entsprechen `modelshot snapshot`, `modelshot recheck latest` und `modelshot benchmark new --out quiz.json` diesen Schritten.

### Benutzeroberfläche im Überblick

Die Seitenleiste öffnet die Seiten der App. Der Hauptbereich zeigt die aktuelle Seite, oben mit Titel und Aktionen.

Die Seitenleiste enthält von oben nach unten:

| Eintrag | Öffnet |
| --- | --- |
| **Neuer Snapshot** | Das Formular für einen [neuen Snapshot](#new-snapshot). |
| **Suchen…** | Die Suche nach Seiten, Optionen, Snapshots und Antworten. Siehe [Suche](#search). |
| **Snapshots** | Ihre gespeicherten Ergebnisse. Siehe [Seite „Snapshots“](#snapshots-page). |
| **Benchmarks** | Die Fragensätze. Siehe [Seite „Benchmarks“](#benchmarks-page). |
| **Zeitplan** | Wiederholungen in einem festen Intervall. **Aktiv** daneben heißt, dass ein [Zeitplan](#active-schedule) eingerichtet ist. Eine Angabe wie **3/12** zählt die Antworten seines laufenden Durchlaufs. |
| **Marketplace** | Benchmarks, die andere geteilt haben. Siehe [Seite „Marketplace“](#marketplace-page). |
| **Zuletzt** | Bis zu sieben Ihrer neuesten Snapshots, in einem niedrigen Fenster weniger. |
| **Handbuch** | Dieses Handbuch. Wählen Sie den Eintrag noch einmal, um es zu schließen. Siehe [Kontexthilfe](#contextual-help). |
| **Einstellungen** | Textgröße, Farben und mehr. Siehe [Seite „Einstellungen“](#settings-page). |
| **Extras** | Ein Menü für Dateien, den Rundgang und andere Aktionen. Siehe [Menü „Extras“](#tools-menu). |

Die Pfeile neben dem Namen Modelshot führen zwischen den Ansichten [zurück und vorwärts](#back-and-forward).

Unter **Zuletzt** öffnen Sie einen Snapshot mit einem Klick. Der geöffnete steht zuerst, wenn er älter ist oder seine Datei in einem anderen Ordner liegt. Ein Lesezeichen kennzeichnet die [Vergleichsbasis](#baseline). Rechts steht das Alter, etwa **jetzt**, **5 min**, **3 h**, **2 d** für Tage oder **1 J** für Jahre. Zeigen Sie mit der Maus auf eine Zeile, um den Benchmark, den Anbieter und den genauen Zeitpunkt in UTC zu sehen.

In einem schmalen Fenster wird die Seitenleiste zu einer Symbolleiste. Das geschieht, wenn das Fenster weniger als 940 Punkte breit ist. Steht dieses Handbuch neben der Seite, zählt seine Breite nicht mit. Ein Punkt ist eine Einheit, die mit der Textgröße wächst, daher braucht größerer Text ein breiteres Fenster. Zeigen Sie mit der Maus auf ein Symbol, um seinen Namen und seine Tasten zu sehen. Ein kleiner Kreis kennzeichnet einen aktiven Zeitplan, und von den letzten Snapshots wird nur der geöffnete angezeigt. Zeigt sie die Namen, können Sie sie auch selbst einklappen, mit der Schaltfläche neben dem Namen Modelshot oder mit Strg+B. Siehe [Seitenleiste](#sidebar).

Um die Oberfläche zu vergrößern oder zu verkleinern, halten Sie Strg gedrückt und drücken Sie `+` oder `-`. Siehe [Textgröße](#text-size). Auf einem Mac verwenden Sie überall die Befehlstaste, wo in diesem Handbuch Strg steht. Weitere Tasten finden Sie unter [Tastenkombinationen](#keyboard-shortcuts).

Meldungen erscheinen an festen Stellen:

- Probleme und Warnungen stehen über der Seite, Bestätigungen unten rechts. Beide bleiben sichtbar, bis Sie das Kreuz, **Schließen**, wählen oder etwas anderes tun. Nachdem Sie eine Datei gespeichert haben, öffnet **Im Ordner anzeigen** in der Bestätigung den Ordner mit der Datei.
- Können Ihre gespeicherten Einstellungen beim Start nicht gelesen werden, bietet ein Hinweis **Alte Datei behalten und Standard wiederherstellen** an. Siehe [Beschädigte Einstellungen](#damaged-preferences).

Ein Durchlauf, den Sie starten, tritt an die Stelle der Seite. Bis er endet, funktionieren in der Seitenleiste nur **Handbuch** und die Schaltfläche zum Einklappen, und auch die meisten Tastenkombinationen sind so lange unwirksam. Siehe [Fortschritt des Durchlaufs](#run-progress). Ein geplanter Durchlauf läuft im Hintergrund, und Ihre Seite bleibt unverändert.

Im Terminal listet `modelshot --help` die Befehle auf. Sie lesen und schreiben dieselben Dateien wie die App.

### Zurück und vorwärts

Kehrt zur vorherigen Ansicht zurück und geht wieder vorwärts. Ergebnisse öffnen sich im selben Tab mit demselben Filter und derselben Antwort, ein Formular mit Ihren Eingaben.

| Bedienung | Zurück | Vorwärts |
| --- | --- | --- |
| Pfeile neben dem Namen Modelshot | Linker Pfeil | Rechter Pfeil |
| Tasten | Alt+Pfeiltaste nach links | Alt+Pfeiltaste nach rechts |
| Maus mit Seitentasten | Hintere Seitentaste | Vordere Seitentaste |

Auf einem Mac drücken Sie statt Alt die Befehlstaste. Während Sie in einem Feld tippen, bewegen diese Tasten den Cursor. Die Maustasten und die Pfeile funktionieren weiterhin, ebenso die Tasten „Zurück“ und „Vorwärts“, die manche Tastaturen haben.

- Eine andere Seite, ein anderer Snapshot, ein anderer Benchmark, ein anderer Tab oder ein anderer Abschnitt des Handbuchs ist ein Schritt. Ein Filter, eine Antwort oder eine Suche ist keiner.
- Der Weg zurück startet oder wiederholt nie einen Durchlauf und stellt nie eine Erlaubnis wieder her. Ein Formular, das wieder erscheint, braucht seine Erlaubnisse erneut, und die Prüfung vor einem Durchlauf ist kein Schritt.
- Ein geänderter Entwurf eines Benchmarks bleibt offen, bis Sie ihn speichern oder verwerfen.
- Über dem Handbuch, das neben oder auf einer Seite liegt, führen die Seitentasten zum vorherigen und nächsten Abschnitt des Handbuchs, auch während eines Durchlaufs. Neben einer Seite wechseln sie die Seite, wenn in dieser Richtung kein Abschnitt mehr übrig ist, außer während eines Durchlaufs.
- Sonst geschieht während eines von Ihnen gestarteten Durchlaufs nichts, und auch nicht, solange ein Dialog, die Suche, der Rundgang oder das Formular **Antwort beurteilen** offen ist. Ein offenes Menü oder ein kleiner Bereich wie der von **Bericht exportieren** wird geschlossen.
- Die letzten 50 Schritte bleiben erhalten, bis Sie die App schließen.

Im Terminal gibt es keine Seiten und keinen Befehl dafür.

### Suche

Durchsucht Seiten, Einstellungen, Snapshots, Modelle, Benchmarks und Antworten. Geben Sie einige Buchstaben ein und drücken Sie die Eingabetaste, um den ausgewählten Treffer zu öffnen.

Wählen Sie **Suchen…** in der Seitenleiste oder drücken Sie Strg+K oder Strg+F. Auf einem Mac drücken Sie statt Strg die Befehlstaste. Über der Seite öffnet sich eine Liste mit einem Eingabefeld. Ist das Feld leer, zeigt sie die Seiten, alle gespeicherten Snapshots, häufige Aktionen, die Farbdesigns und die Seitenleiste. Während der Eingabe zeigt sie nur passende Einträge, zuerst die mit Ihren Wörtern im Namen.

| Gruppe | Inhalt |
| --- | --- |
| **Gehe zu** | Alle Seiten, ein Vergleich und dieses Handbuch. |
| **Einstellungen** | Die Optionen eines Snapshots, eines Zeitplans und der Seite „Einstellungen“. Bei geöffnetem Snapshot auch **Erneut testen**, **Teilen**, **Bericht exportieren** und die Teile seines Ergebnisses. |
| **Gespeicherte Snapshots** | Alle Snapshots, die unter **Snapshots** stehen, die neuesten zuerst, mit Benchmark, Anbieter und Alter. |
| **Gespeicherte Modelle** | Die Modelle in Ihrer Liste. Siehe [Gespeicherte Modelle](#saved-models). |
| **Einstellungsprofile** | Ihre gespeicherten Gruppen von Optionen. Siehe [Einstellungsprofile](#settings-profiles). |
| **Benchmarks** | Die mitgelieferten und die in Ihrer Bibliothek. |
| **Aktionen** | Befehle wie **Neuer Benchmark**, **Snapshot öffnen…** und **Index neu aufbauen**. |
| **Darstellung** | **Helles Design**, **Dunkles Design** und **Design des Systems**. Sie ändern die Farben sofort. Außerdem **Seitenleiste einklappen** oder **Seitenleiste ausklappen**. |
| **Im Handbuch** | Bis zu fünf Abschnitte dieses Handbuchs, die Ihre Eingabe enthalten. Auch eine ganze Frage ist möglich. Geben Sie mindestens drei Buchstaben ein. |
| **Antworten im geöffneten Snapshot** | Bis zu 50 Antworten, die Ihre Wörter enthalten. Geben Sie mindestens zwei Buchstaben ein. |

Geben Sie einen Teil des Namens ein. Bei mehreren Wörtern muss jedes Wort im Namen oder im grauen Text daneben vorkommen. Einstellungen und die Seite **Zeitplan** lassen sich auch über verwandte Wörter finden: „Geld“ führt zu **Stopp ab gemeldeten Kosten (USD)**. **Keine Treffer.** heißt, dass keine Zeile alle Wörter enthält.

Das geschieht, wenn Sie eine Zeile auswählen:

- Eine Seite oder ein Snapshot wird geöffnet. Eine Aktion wird ausgeführt wie bei der Auswahl im Menü.
- Eine Einstellung wird an ihrer Stelle auf ihrer Seite angezeigt und kurz markiert. Ihr Wert ändert sich nicht.
- Eine Einstellung, die gerade nicht gilt, nennt in Grau den Grund, etwa **Simulation (offline) sendet keine Anfragen.** Die Auswahl führt zu der Option, die Sie zuerst ändern müssen.
- Eine Antwort wird geöffnet, und Ihre Suchwörter sind darin markiert.

Die Suche nach Antworten umfasst die Fragen, die erwarteten Antworten und die Antworten des Modells im zuletzt geöffneten Snapshot. In einem Vergleich umfasst sie auch die früheren Antworten auf die Fragen, die in beiden Durchläufen gestellt wurden. Antworten anderer gespeicherter Snapshots durchsucht sie nicht.

Mit den Pfeiltasten nach oben und unten bewegen Sie die Markierung, mit der Eingabetaste wählen Sie die markierte Zeile aus. Esc oder ein Klick neben die Liste schließt sie, ohne etwas auszuführen.

Die Suche arbeitet nur auf diesem Computer. Sie sendet nie eine Frage an ein Modell und autorisiert nie einen Durchlauf. Sie lässt sich nicht öffnen, während ein von Ihnen gestarteter Durchlauf läuft oder ein anderer Dialog geöffnet ist. Um nur dieses Handbuch zu durchsuchen, verwenden Sie dort das Feld **Handbuch durchsuchen**.

Im Terminal durchsucht `modelshot find SNAPSHOT WORDS` die Antworten eines Snapshots, `modelshot history --search WORDS` die Snapshots, `modelshot benchmark list --search WORDS` die Benchmarks und `modelshot manual WORDS` dieses Handbuch.

### Kontexthilfe

Jedes Bedienelement, das dieses Handbuch dokumentiert, ist mit seinem Abschnitt verknüpft. Das Öffnen der Hilfe löst das Bedienelement nicht aus.

So öffnen Sie die Hilfe:

- Wählen Sie das Fragezeichen neben einer Option oder einem Titel. Der passende Abschnitt öffnet sich. Wenn Sie nur mit der Maus darauf zeigen, erscheint eine Kurzfassung.
- Halten Sie Strg kurz gedrückt, auf einem Mac die Befehlstaste. Alle Elemente mit einem eigenen Abschnitt werden umrandet, und ein Schild wie **Handbuch: Anbieter** nennt den Abschnitt unter dem Mauszeiger. Klicken Sie bei gedrückter Taste, um ihn zu öffnen. Das Bedienelement selbst wird dabei nicht ausgelöst. So können Sie zu **Snapshot erstellen** nachlesen, ohne einen Durchlauf zu starten.
- Drücken Sie F1. Damit öffnen Sie den Abschnitt zu dem Bedienelement, das den Tastaturfokus hat, oder zur Seite. Die Tabulatortaste bewegt den Fokus zum nächsten Bedienelement, ein Rahmen zeigt ihn an.

Ab einer Fensterbreite von etwa 1.160 Punkten öffnet sich das Handbuch neben der Seite, und Sie können dort weiterarbeiten. In einem schmaleren Fenster liegt es über der Seite und lässt sich mit einem Klick daneben schließen. In beiden Fällen behält das Formular alle Eingaben. Ein Punkt ist eine Einheit, die mit der Textgröße wächst.

Um das ganze Handbuch zu lesen, wählen Sie **Handbuch** in der Seitenleiste. Es öffnet sich am Anfang oder beim zuletzt geöffneten Abschnitt und ersetzt die Seite, mit dem Inhaltsverzeichnis links. Während eines Durchlaufs, den Sie gestartet haben, steht es stattdessen neben dem Durchlauf. Nach dem Schließen erscheint die Seite wieder so, wie Sie sie verlassen haben.

| Bedienelement im Handbuch | Funktion |
| --- | --- |
| **Handbuch durchsuchen** | Findet die Abschnitte, die alle Ihre Wörter enthalten. Sie können auch eine Frage eingeben oder eine Meldung einfügen. Die Eingabetaste öffnet den besten Treffer. |
| **Inhalt** | Zeigt die Liste aller Abschnitte. |
| **Zurück** | Kehrt zum vorherigen Abschnitt zurück. Erscheint, nachdem Sie einem Link gefolgt sind. |
| **Ganzes Handbuch lesen** | Zeigt das Handbuch auf der ganzen Seite. |
| **Neben der Seite lesen** | Zeigt es wieder als Bereich neben Ihrer Seite. |
| **Als PDF speichern…** | Speichert das ganze Handbuch als eine Datei zum Drucken oder Weitergeben. |
| **Handbuch schließen** | Schließt es. Esc bewirkt dasselbe, ebenso F1, wenn das Handbuch die Seite verdeckt. |

**Ganzes Handbuch lesen** und **Als PDF speichern…** sind nicht verfügbar, während ein Durchlauf läuft oder das Handbuch über einem Bereich wie **Antwort beurteilen** liegt.

Das Handbuch ist Teil der App und funktioniert daher ohne Netzwerk. Links zu Websites werden nicht geöffnet. Modelshot kopiert die Adresse, und Sie fügen sie in Ihren Browser ein.

Begriffe erklärt das [Glossar](#glossary). Zu Fehlern siehe [Fehlerbehebung](#troubleshooting).

Im Terminal erklärt `--help` nach einem Befehl dessen Optionen, und `modelshot manual WORDS` gibt einen Abschnitt dieses Handbuchs aus.

### Modelshot schließen

Modelshot fragt vor dem Schließen nach, wenn dadurch ein Durchlauf oder ein Zeitplan enden oder etwas verloren gehen würde: ein nicht gespeicherter Benchmark, eine nicht gespeicherte Beurteilung oder eine nicht gesendete Veröffentlichung, Bewertung oder Meldung. Andernfalls schließt es sich sofort.

Der Dialog **Modelshot schließen?** nennt alles, was enden oder verloren gehen würde.

- **Geöffnet lassen** führt zur vorherigen Seite zurück und ändert nichts. Esc bewirkt dasselbe.
- **Schließen** verwirft, was der Dialog nennt, und schließt das Fenster. Dasselbe geschieht, wenn Sie das Fenster ein zweites Mal schließen, sofern die Frage bereits zweieinhalb Sekunden lang angezeigt wurde. Ein Doppelklick auf das Kreuz und eine gedrückt gehaltene Taste gelten nicht als Antwort.

Auf einem Mac beenden **Beenden** und Befehl+Q Modelshot ohne diese Frage, ebenso das Abmelden. Ein nicht gespeicherter Benchmark öffnet sich wieder, wenn Sie Modelshot das nächste Mal ohne Datei starten, und die eingegangenen Antworten eines Durchlaufs lassen sich [wiederherstellen](#interrupted-damaged-and-duplicate-files). Alles andere geht verloren.

**Ein aktiver Zeitplan.** Ein Zeitplan läuft nur, solange Modelshot geöffnet ist. Der Dialog gibt an, wie viele Durchläufe entfallen, zum Beispiel **Damit endet der Zeitplan. 7 Durchläufe sind noch übrig.** Bereits erstellte Snapshots bleiben gespeichert. Um an einem anderen Tag fortzufahren, richten Sie den [Zeitplan](#schedule) neu ein.

**Ein laufender Durchlauf.** Der Dialog zeigt **Damit wird der Durchlauf gestoppt. Die eingetroffenen Antworten werden gespeichert.** Bei einem Durchlauf eines Zeitplans zeigt er **Damit enden der Zeitplan und sein laufender Durchlauf.** Nach **Schließen** wechselt der Dialog zu **Modelshot wird geschlossen**, und das Fenster schließt sich, sobald die laufende Anfrage beendet und ihre Antwort gespeichert ist. Bis dahin:

- **Geöffnet lassen** lässt das Fenster offen, aber der Durchlauf und der Zeitplan sind beendet.
- **Jetzt schließen** wartet nicht auf diese Antwort. Verwenden Sie es, wenn ein Server nicht antwortet. Die Antworten davor können Sie beim nächsten Start wiederherstellen. Siehe [Unterbrochene, beschädigte und doppelte Dateien](#interrupted-damaged-and-duplicate-files).

Können die Antworten nicht gespeichert werden, bleibt das Fenster geöffnet und nennt den Grund.

**Eine nicht gespeicherte Beurteilung.** Der Dialog zeigt **Ihre Beurteilung einer Antwort ist noch nicht gespeichert.** Um sie zu speichern, wählen Sie **Geöffnet lassen** und schließen Sie die Beurteilung ab. Siehe [Antwort beurteilen](#review-an-answer).

**Ein nicht gespeicherter Benchmark.** Der Dialog nennt seinen Namen, zum Beispiel **Ihr Benchmark „Hauptstädte“ ist noch nicht gespeichert.** Das gilt auch für Text auf der Seite [Aus einer Tabelle importieren](#import-from-a-spreadsheet), den Sie noch nicht hinzugefügt haben. Um den Benchmark zu speichern, wählen Sie **Geöffnet lassen** und öffnen Sie **Benchmarks**, wo Ihr Entwurf noch geöffnet ist.

**Eine nicht gesendete Veröffentlichung.** Der Dialog zeigt **Eine Veröffentlichung ist noch nicht gesendet.** Um sie zu senden, wählen Sie **Geöffnet lassen** und kehren Sie zu [Benchmark veröffentlichen](#publish-a-benchmark) zurück. Dort ist das Formular so, wie Sie es verlassen haben. Mit **Schließen** gehen Ihre Eingaben in diesem Formular verloren. Der Benchmark selbst bleibt in Ihrer Bibliothek.

**Eine nicht gesendete Bewertung oder Meldung.** Der Dialog zeigt **Eine Bewertung ist noch nicht gesendet.** oder **Eine Meldung ist noch nicht gesendet.** Die Seite dieses Benchmarks im Marketplace behält den Text, bis das Fenster geschlossen wird. Dasselbe gilt für eine Begründung, die in der [Moderation](#moderation-page) noch nicht gesendet wurde.

> Wenn Sie das Fenster während eines Durchlaufs mit einem Cloud-Anbieter schließen, kann eine bereits gesendete Anfrage noch abgeschlossen werden und Geld kosten.

Was erhalten bleibt und was nicht:

- Snapshots, gespeicherte Benchmarks, Einstellungen, Textgröße und die festgelegte [Vergleichsbasis](#baseline) sind beim nächsten Start wieder vorhanden.
- Eingaben im Formular für einen Snapshot gehen verloren, außer den wichtigsten Angaben, wenn Sie sie mit [Als Standard speichern](#save-defaults) gespeichert haben.
- Autorisierungen für Durchläufe enden immer. Dasselbe gilt für einen API-Schlüssel, den Sie nicht gespeichert haben. Siehe [Schlüssel speichern](#remember-a-key).

Wird der Computer oder die App während eines Durchlaufs unerwartet beendet, bleiben die Antworten erhalten, die bis dahin von einem Anbieter oder lokalen Server eingetroffen sind. Siehe [Unterbrochene, beschädigte und doppelte Dateien](#interrupted-damaged-and-duplicate-files).

Im Terminal beendet Strg+C einen Durchlauf nach der laufenden Anfrage und speichert die Antworten. Zweimal gedrückt, beendet es das Programm sofort, und die letzte Zeile nennt, was erhalten bleibt.

### Glossar

Definitionen der Begriffe in der App und in diesem Handbuch. Verlinkte Begriffe haben einen eigenen Abschnitt.

| Begriff | Definition |
| --- | --- |
| [95-%-Intervall](#interpreting-score-changes) | Ein geschätzter Bereich für eine Änderung. |
| Aktueller Snapshot | Der Snapshot, der mit der Vergleichsbasis verglichen wird. |
| Als Vergleichsbasis festlegen | Einen Snapshot zur Vergleichsbasis machen. |
| [Anbieter](#provider) | Führt das Modell aus. |
| [Anteil bewerteter Antworten](#graded-coverage) | Wie viele der geplanten Antworten bewertet sind. |
| [Benchmark](#benchmarks-page) | Ein Satz von Fragen mit erwarteten Antworten. |
| [Beurteilung](#review-an-answer) | Eine Bewertung durch eine Person. |
| Bewertet, nicht bewertet | Mit oder ohne Score. |
| [Bewertung](#grading) | Die Vergabe von Punkten für eine Antwort. |
| [Bewertungsraster](#grading-method) | Die Regeln, nach denen eine Antwort bewertet wird. |
| [Bibliothek](#your-library) | Die auf diesem Computer gespeicherten Benchmarks. |
| [Datenordner](#data-folder) | Der Ordner mit allem, was Modelshot speichert. |
| Durchlauf | Ein Durchgang durch alle Fragen. |
| [Einstellungsprofil](#settings-profiles) | Eine gespeicherte Gruppe von Optionen. |
| [Endpunkt](#server-address) | Die Adresse, an die Anfragen gehen. |
| [Erneuter Test](#recheck) | Die Wiederholung eines früheren Snapshots. |
| [Erwartete Antwort](#evidence-for-one-answer) | Die bekannte Antwort, auch Referenzantwort genannt. |
| [Exakter Test, p](#interpreting-score-changes) | Die Wahrscheinlichkeit, dass allein durch Zufall eine mindestens so ungleiche Aufteilung auftritt. |
| [Familie](#question-versions) | Eine Frage in einer oder mehreren Varianten. |
| Frage | Eine Aufgabe für das Modell mit ihren Bewertungsregeln. |
| Fragen, als Spalte | Entweder wiederholt oder neu. |
| [Gespeichertes Modell](#saved-models) | Ein Modell in Ihrer eigenen Liste. |
| [Index](#rebuild-index) | Eine Liste Ihrer Snapshots, die sich neu aufbauen lässt. |
| [Intervall](#interval) | Die Zeit zwischen geplanten Durchläufen. |
| [Judge-Modell](#ai-judge) | Ein Modell, das Freitextantworten beurteilt. |
| Kategorie, Fähigkeit | Angaben, nach denen Fragen in den Ergebnissen gruppiert werden. |
| Kriterium | Eine Regel der Bewertung, einen Punkt wert. |
| Lokaler Server | Ein Programm für Modelle auf diesem Computer. |
| [Marketplace](#marketplace-page) | Ein Ort im Web für geteilte Benchmarks. |
| [Neu bewerten](#regrade-offline) | Gespeicherte Antworten noch einmal bewerten. |
| [Neue Fragen](#fresh-score) | Andere Fragen derselben Art, in Dateien und Befehlen „Fresh“ genannt. |
| [Nur Formatfehler](#right-answers-in-the-wrong-format) | Richtiger Inhalt im falschen Format. |
| Punkt | Eine Längeneinheit, die mit der Textgröße wächst. |
| [Reasoning-Aufwand](#reasoning-effort) | Wie lange manche Modelle nachdenken, bevor sie antworten. |
| Score | Der durchschnittliche Anteil der erreichten Punkte. |
| [Seed](#seed) | Die Zahl, die festlegt, welche Fragen erzeugt werden. |
| [Simuliert](#simulated-and-partial-tags) | Vorgefertigte Antworten, ohne echtes Modell. |
| Snapshot | Ein gespeicherter Durchlauf mit seinen Bewertungen. |
| [Status](#response-statuses) | Was mit einer Anfrage geschehen ist. |
| [Stufe](#difficulty) | Die geplante Schwierigkeit, von 1 bis 3. |
| [Urteil](#review-an-answer) | Die Bewertung, die Sie einer Antwort geben. |
| [Variante](#question-versions) | Eine von mehreren Formen einer Frage in einer Familie. |
| [Vergleichsbasis](#baseline) | Der Snapshot, mit dem andere verglichen werden. |
| [Versuch](#attempts-per-task) | Eine von mehreren Antworten auf eine Frage. |
| Volle Punktzahl | Alle Punkte erreicht. |
| [Vorgegebener Umfang](#benchmark-size) | Eine mitgelieferte Größe, etwa **Schnell**. |
| [Wiederhergestellt](#simulated-and-partial-tags) | Aus einem unterbrochenen Durchlauf gespeichert. |
| [Wiederholte Fragen](#replay-score) | Wort für Wort wiederholte Fragen, in Dateien und Befehlen „Replay“ genannt. |
| [Zeitplan](#schedule) | Erneute Tests in einem festen Intervall. |
| Zwischenstand | Die gespeicherten Antworten eines unfertigen Durchlaufs. |

## Gespeicherte Snapshots

### Seite „Snapshots“

Listet alle auf diesem Computer gespeicherten Snapshots auf, die neuesten zuerst, mit ihren Scores für wiederholte und neue Fragen. Wählen Sie eine Zeile, um den Snapshot zu öffnen.

Ohne gespeicherte Snapshots erscheint stattdessen eine Begrüßungsseite. Siehe [Schnellstart](#quickstart).

Oben auf der Seite:

| Bedienelement | Funktion |
| --- | --- |
| **3 auf diesem Computer** | Zeigt die Anzahl der Snapshots. Zeigen Sie mit der Maus darauf, um den Ordner zu sehen. |
| **Snapshots durchsuchen** | Sucht in den Namen von Modellen, Anbietern und Benchmarks. Ohne Treffer bringt **Suche löschen** die Liste zurück. |
| Das Ordnersymbol | Öffnet eine Datei aus einem beliebigen Ordner. Siehe [Snapshot-Datei öffnen](#open-a-snapshot-file). |
| **Vergleichen** | Stellt zwei Snapshots nebeneinander. Siehe [Zwei Snapshots vergleichen](#compare-two-snapshots). |
| **Neuer Snapshot** | Öffnet das Formular für einen Snapshot. Die Schaltfläche steht nur hier, solange die Seitenleiste nur Symbole zeigt. |

Darunter folgen Hinweise auf [unfertige oder beschädigte Dateien](#interrupted-damaged-and-duplicate-files), die Liste [Erste Schritte](#first-steps), der [Score-Verlauf](#score-history) und die Zeilen. Die Zeilen sind nach **Letzte 24 Stunden**, **Letzte 7 Tage**, **Letzte 30 Tage** und **Älter** gruppiert. Die [Vergleichsbasis](#baseline), also der Snapshot, mit dem andere verglichen werden, hat oben eine eigene Gruppe. Diese heißt **Vergleichsbasis, aus einem anderen Ordner**, wenn ihre Datei nicht zu den gespeicherten gehört, und **Vergleichsbasis, Datei nicht mehr vorhanden**, wenn die Datei fehlt.

Jede Zeile zeigt:

- Ein Symbol für die Herkunft der Antworten. Zwei Buchstaben stehen für einen Anbieter, etwa **An** für Anthropic oder **Ol** für Ollama. Ein Computer steht für jeden anderen Server auf diesem Computer, ein Laborkolben für eine Simulation und ein Blatt für importierte Antworten.
- Den Namen des Modells, gegebenenfalls mit den Kennzeichnungen **Simuliert**, **Unvollständig** oder **Wiederhergestellt**. Siehe [Kennzeichnungen „Simuliert“ und „Unvollständig“](#simulated-and-partial-tags).
- Den Benchmark, den Anbieter und das Alter, nach 30 Tagen das Datum. Zeigen Sie mit der Maus darauf, um den genauen Zeitpunkt in UTC zu sehen. Er kann von Ihrer Ortszeit abweichen.
- Die Scores für **Wiederholte Fragen** und **Neue Fragen**. In einem breiten Fenster stellt ein kleiner Balken denselben Score dar. Der Text **6/6 bewertet** zählt die Antworten, auf denen er beruht. Fehlen Antworten, steht die Anzahl zuerst, etwa **4/6 bewertet**, und darunter der Score dieser Antworten. Ein Strich heißt, dass der Snapshot keine solchen Fragen hat.

Das Lesezeichen am Ende einer Zeile legt den Snapshot als Vergleichsbasis fest. Das gefüllte Lesezeichen hebt das wieder auf. Die beiden Pfeile, **Mit der Basis vergleichen**, erscheinen in den anderen Zeilen, sobald es eine Vergleichsbasis gibt.

Die App hat keine Funktion zum Löschen von Snapshots. Um einen zu entfernen, öffnen Sie ihn, wählen Sie **Details** und lesen Sie neben **Datei** seinen Pfad ab. Löschen Sie diese Datei selbst, und der Snapshot verschwindet aus der Liste.

> Modelshot kann gelöschte Dateien nicht zurückholen. Behalten Sie eine Kopie, wenn Sie die Datei möglicherweise noch brauchen.

Im Terminal listet `modelshot history` die Snapshots auf, und `modelshot inspect SNAPSHOT` zeigt einen davon.

### Snapshot-Datei öffnen

Öffnet eine Snapshot-Datei aus einem beliebigen Ordner, etwa eine Sicherung oder eine Datei von anderen. Die Datei wird gelesen, aber nicht verändert.

So öffnen Sie eine Datei:

- Mit **Snapshot öffnen…** im Menü **Extras** oder mit Strg+O. Auf einem Mac drücken Sie Befehlstaste-O.
- Mit dem Ordnersymbol auf der [Seite „Snapshots“](#snapshots-page) oder mit **Snapshot-Datei öffnen…** auf der Begrüßungsseite.
- Durch Ziehen der Datei auf das Fenster. Bei mehreren Dateien wird nur die erste geöffnet. In einer Wayland-Sitzung unter Linux nimmt das Fenster keine gezogenen Dateien an.
- Durch Starten der App mit dem Pfad der Datei, wie in dieser Zeile für ein Terminal.

```sh
modelshot-desktop before.modelshot
```

Der Dateidialog beginnt im Ordner `snapshots` und zeigt Dateien aller Typen. Snapshot-Dateien enden normalerweise auf `.modelshot`. Eine Datei mit der Endung `.modelshot-pack` ist ein Benchmark, kein Snapshot. Sie können sie genauso auswählen oder auf das Fenster ziehen, und sie öffnet sich auf der Seite **Benchmarks**. Siehe [Benchmark importieren](#import-a-benchmark).

Bevor etwas angezeigt wird, prüft Modelshot, ob die Datei unversehrt ist, und berechnet die automatischen Scores aus den gespeicherten Antworten neu. Es wird nichts gesendet, und kein Programm in der Datei wird ausgeführt. Schlägt eine Prüfung fehl, nennt eine Meldung über der Seite den Grund, und der bisherige Inhalt bleibt geöffnet. Die Datei darf höchstens 64 MiB groß sein. Siehe [Datei lässt sich nicht öffnen](#a-file-does-not-open).

Eine bestandene Prüfung heißt, dass die Datei unversehrt ist und ihre Scores zu ihren Antworten passen. Sie beweist nicht, von wem die Datei stammt oder dass ein Modell diese Antworten wirklich gegeben hat.

Der Snapshot wird unter **Dieser Snapshot** geöffnet. Verwenden Sie den Dialog, während ein Vergleich angezeigt wird, wird die Datei stattdessen zum späteren Snapshot dieses Vergleichs.

Die Datei bleibt an ihrem Ort und erscheint nicht in der Liste unter **Snapshots**. Um sie aufzunehmen, kopieren Sie sie in den Ordner `snapshots` im [Datenordner](#data-folder), unter einem noch freien Namen mit der Endung `.modelshot`.

Sie können keine Datei auf das Fenster ziehen, während ein von Ihnen gestarteter Durchlauf läuft oder eine [Beurteilung](#review-an-answer) geöffnet ist. Eine Meldung fordert Sie dann auf, die Datei später erneut auf das Fenster zu ziehen. Geplante Durchläufe schränken das nicht ein.

Dateien aus der ersten Version von Modelshot werden in einer einfacheren Ansicht geöffnet. Sie können sie lesen und exportieren, aber keinen erneuten Test damit starten.

Im Terminal zeigt `modelshot inspect FILE` eine Datei. Auch die ersten Zeichen einer ID, `latest` und `baseline` bezeichnen einen Snapshot.

### Score-Verlauf

Zeigt die Scores vergleichbarer Snapshots im Zeitverlauf. Das Diagramm erscheint auf der Seite „Snapshots“, wenn sich mindestens zwei vollständige Snapshots vergleichen lassen.

Der Titel nennt das Modell und eine Anzahl wie **2 vergleichbare Snapshots**. Die durchgezogene Linie mit gefüllten Punkten ist **Wiederholte Fragen**, die gestrichelte Linie mit offenen Punkten **Neue Fragen**. Der letzte Wert steht jeweils rechts. Ein Benchmark, der alle seine Fragen wiederholt, hat keine Linie für neue Fragen. Wo beide Scores fast gleich sind, wird der offene Punkt zu einem Ring um den gefüllten.

Die Skala reicht von 0 % bis 100 %. Darunter stehen die Daten des ersten und des letzten Durchlaufs, in UTC.

Zeigen Sie mit der Maus auf einen Punkt, um die Scores, die Zahl der bewerteten Antworten und den Zeitpunkt zu sehen. Ein Klick auf den Punkt öffnet den Snapshot. Ein blasser Kreis kennzeichnet den geöffneten Snapshot. Das Diagramm lässt sich nur mit der Maus bedienen. Mit der Tastatur öffnen Sie dieselben Snapshots in der Liste darunter.

Snapshots sind vergleichbar, wenn Anbieter, Modell und dessen Einstellungen, Benchmark, wiederholte Fragen, Zahl der Versuche und Bewertungsregeln übereinstimmen. Jede Änderung daran beginnt eine neue Reihe, auch eine Änderung am Zeitlimit oder am Anfragelimit. Eine Änderung an **Stopp ab gemeldeten Kosten (USD)** nicht.

Nicht im Diagramm enthalten sind:

- Unvollständige und wiederhergestellte Snapshots, weil fehlende Antworten die Linie verschieben könnten.
- Snapshots, die durch eine [Beurteilung](#review-an-answer), ein [Judge-Modell](#ai-judge) oder eine [Neubewertung](#regrade-offline) entstanden sind.
- Dateien aus der ersten Version von Modelshot.

Das Diagramm richtet sich nach Ihrem neuesten Snapshot, der nicht ausgenommen ist. Ist er der erste seiner Art, erscheint kein Diagramm, auch wenn ältere zusammengehören. Um eine Reihe fortzusetzen, [testen Sie das Modell erneut](#recheck), und zwar mit denselben Einstellungen.

Die Punkte stehen in gleichen Abständen in der Reihenfolge der Durchläufe. Ihr Abstand zeigt nicht, wie viel Zeit vergangen ist. Eine fallende Linie beweist nicht, dass sich das Modell geändert hat.

Im Terminal listet `modelshot trend` die vergleichbaren Durchläufe des neuesten Snapshots auf, mit beiden Scores und den Änderungen von Durchlauf zu Durchlauf. `modelshot trend SNAPSHOT` tut das für einen anderen Snapshot.

### Vergleichsbasis

Der Snapshot, mit dem andere Snapshots verglichen werden. Es ist immer nur eine Vergleichsbasis festgelegt, und das Festlegen ändert die Datei nicht.

Wählen Sie einen vollständigen Snapshot des Modells, das Sie beobachten, also einen ohne die Kennzeichnung **Unvollständig**. Behalten Sie ihn, solange Sie mit demselben Ausgangspunkt vergleichen wollen.

So legen Sie einen Snapshot als Vergleichsbasis fest:

- Mit dem Lesezeichen in einer Zeile der [Seite „Snapshots“](#snapshots-page) oder oben in einem geöffneten Snapshot.
- Mit der Liste **Vergleichsbasis** im Titel eines Vergleichs. Siehe [Zwei Snapshots vergleichen](#compare-two-snapshots).
- Unter **Zu wiederholender Snapshot** auf der Seite [Zeitplan](#schedule). Dort stehen die 12 neuesten Snapshots, und **Datei auswählen…** nimmt einen aus einem beliebigen Ordner. Ist bereits eine Vergleichsbasis festgelegt, zeigt **Anderen auswählen** diese Liste, und **Aktuellen behalten** ändert nichts.
- Mit einem [erneuten Test](#recheck). Der Snapshot unter **Zu wiederholende Fragen** wird zur Vergleichsbasis, sobald der neue Durchlauf gespeichert ist, auch wenn Sie diesen vorzeitig gestoppt haben. Verlassen Sie das Formular ohne Durchlauf, gilt wieder die frühere Vergleichsbasis.

Ein gefülltes Lesezeichen kennzeichnet die Vergleichsbasis. Um sie zu entfernen, wählen Sie das gefüllte Lesezeichen in ihrer Zeile unter **Snapshots**. Dasselbe Symbol oben in einem geöffneten Snapshot zeigt nur den Zustand an.

Auswirkungen der Vergleichsbasis:

- **Vergleichen** zeigt den geöffneten Snapshot im Vergleich mit ihr, wenn in beiden dieselben Fragen auf dieselbe Weise gestellt wurden.
- Ein neuer Zeitplan wiederholt ihre Fragen. Ein aktiver Zeitplan verwendet weiterhin den Snapshot, mit dem er gestartet wurde.
- Das Formular für einen neuen Snapshot behält seine Eingaben. Eine dort erteilte Autorisierung für einen Durchlauf wird zurückgenommen.

**Offline-Beispiel ausführen** legt eine eigene Vergleichsbasis fest. Sobald Sie einen anderen Snapshot öffnen oder zu einer anderen Seite wechseln, gilt wieder Ihre bisherige, falls Sie eine hatten.

Meldungen zur Vergleichsbasis:

| Meldung | Bedeutung |
| --- | --- |
| **Vergleichsbasis festgelegt. Öffnen Sie zum Vergleichen einen anderen Snapshot oder testen Sie das Modell erneut.** | Sie ist gespeichert und gilt auch nach dem nächsten Start. |
| **Für diese Sitzung festgelegt. Nach einem Neustart wird nur eine Vergleichsbasis aus Ihren eigenen Snapshots wiederhergestellt.** | Die Datei gehört nicht zu Ihren gespeicherten Snapshots und ist deshalb nur bis zum Schließen der App die Vergleichsbasis. Nach dem nächsten Start ist keine festgelegt. |
| **UNVOLLSTÄNDIGE Vergleichsbasis festgelegt. Fehlende Antworten können Vergleiche verzerren.** | Einige Antworten sind nicht bewertet. Ein vollständiger Snapshot eignet sich besser. |
| **Die Vergleichsbasis fehlt oder wurde geändert, daher ist jetzt keine festgelegt. Wählen Sie eine unter „Snapshots“.** | Die Datei wurde seit dem letzten Start verschoben, gelöscht oder geändert. Legen Sie einen anderen Snapshot fest. |
| **Die Vergleichsbasis wurde im Terminal oder in einem anderen Fenster geändert.** | Dieses Fenster hat jetzt dieselbe Vergleichsbasis, oder keine, wenn sie dort entfernt wurde. Ein Formular für einen neuen Snapshot oder einen Zeitplan behält die frühere, bis Sie es verlassen. |

Eine Datei aus der ersten Version von Modelshot lässt sich als Vergleichsbasis festlegen, aber ihre Fragen können nicht erneut gestellt werden. Wählen Sie für einen erneuten Test oder einen Zeitplan einen neueren Snapshot.

Im Terminal legt `modelshot baseline SNAPSHOT` eine Vergleichsbasis fest, `modelshot baseline` zeigt sie an und `modelshot baseline --clear` entfernt sie. Es ist dieselbe Vergleichsbasis wie in der App, und ein offenes Fenster übernimmt sie. Wenn Sie dort während eines Durchlaufs im Fenster eine andere festlegen, wird das Ergebnis weiterhin mit dem Snapshot verglichen, den der Durchlauf wiederholt hat.

### Kennzeichnungen „Simuliert“ und „Unvollständig“

„Simuliert“ heißt, dass die Antworten vorgefertigt sind und kein Modell getestet wurde. „Unvollständig“ heißt, dass einige geplante Antworten nicht bewertet sind.

Die Kennzeichnungen stehen in Listen, in Formularen und oben in einem Ergebnis neben dem Modellnamen. In einem Vergleich erscheint eine Kennzeichnung, wenn sie für einen der beiden Snapshots gilt. Zeigen Sie mit der Maus darauf, um ihre Bedeutung zu lesen.

**Simuliert**

Die Antworten stammen vom Anbieter **Simulation** oder vom Offline-Beispiel und sind vorgefertigt. Sie sagen nichts über ein echtes Modell aus. Ein simulierter Snapshot kann nicht mit einem echten verglichen werden.

**Unvollständig**

Einige geplante Antworten fehlen oder sind nicht bewertet. Häufige Gründe:

- Anfragen sind fehlgeschlagen oder haben das Zeitlimit überschritten, oder die Antwort wurde verweigert oder abgeschnitten. Siehe [Status der Antworten](#response-statuses).
- Der Durchlauf wurde gestoppt oder hat sein Anfragelimit oder seinen Kostenstopp erreicht.
- Eine importierte Antwort war leer.
- Eine Freitextantwort wartet auf eine Bewertung durch Sie oder ein Judge-Modell. Siehe [Antwort beurteilen](#review-an-answer).
- Ein vom Modell geschriebenes Programm wurde gespeichert, aber nicht ausgeführt, oder hat sein Zeitlimit überschritten. Siehe [Codeausführung](#code-execution).

Eine fehlende Antwort zählt nie als falsch. Sie fließt nicht in den Score ein, daher kann der Score eines unvollständigen Snapshots höher oder niedriger sein als der eines vollständigen. Beachten Sie die Anzahl daneben, etwa **4/6 bewertet**, bevor Sie sich auf den Score verlassen. Siehe [Anteil bewerteter Antworten](#graded-coverage).

Um die Lücken zu finden, öffnen Sie den Snapshot, wählen Sie **Antworten** und dann **Nicht bewertet**. Modelshot kann nicht nur die fehlenden Fragen senden. Wenn Anfragen fehlgeschlagen sind, beheben Sie zuerst die Ursache. Starten Sie dann einen weiteren erneuten Test mit Ihrer Vergleichsbasis, oder erstellen Sie einen neuen Snapshot, wenn Sie noch keine haben.

**Wiederhergestellt**

Der Snapshot wurde aus einem unterbrochenen Durchlauf zusammengestellt, und alle Antworten sind bewertet. Sie können ihn wie jeden anderen lesen und vergleichen. Fehlen Bewertungen, steht dort stattdessen **Unvollständig**.

Unvollständige und wiederhergestellte Snapshots erscheinen nicht im [Score-Verlauf](#score-history).

Im Terminal stehen in Listen und Ergebnissen an denselben Stellen die Wörter `SIMULATED` und `PARTIAL`.

### Unterbrochene, beschädigte und doppelte Dateien

Hinweise oben auf der Seite „Snapshots“ nennen Dateien, die Ihre Aufmerksamkeit erfordern. Modelshot löscht keine davon.

**Ein Durchlauf wurde unterbrochen**

Die App oder der Computer wurde während eines Durchlaufs beendet. Die darunter genannte Datei mit der Endung `.pending` enthält alle Antworten, die bis dahin gespeichert wurden. Nur Durchläufe mit einem Cloud-Anbieter oder einem Server auf diesem Computer hinterlassen eine solche Datei.

Wählen Sie **Offline wiederherstellen**. Dabei werden keine Anfragen gesendet. Aus den gespeicherten Antworten entsteht ein Snapshot, der sich öffnet, meist mit der Kennzeichnung **Unvollständig**. Die erste unbeantwortete Frage erhält den Status **Unterbrochen**, weil diese Anfrage möglicherweise in Rechnung gestellt wurde. Die übrigen erhalten **Abgebrochen**, weil sie nie gesendet wurden. Die ursprüngliche Datei wird in den Ordner `recovered` im [Datenordner](#data-folder) verschoben, und eine Meldung nennt den Ort.

Schlägt das fehl, nennt eine Meldung den Grund:

| Meldung | Bedeutung |
| --- | --- |
| **Dieser Durchlauf steht nicht mehr aus. Er wurde beendet oder in einem anderen Fenster wiederhergestellt. Die Liste ist jetzt aktuell.** | Es ist nichts mehr zu tun. |
| **Dieser Durchlauf läuft noch. Warten Sie, bis er endet, oder stoppen Sie ihn.** | Er läuft in einem anderen Fenster oder in einem Terminal. |
| **Die Antworten in dieser Datei können nicht gelesen werden.** | Sie ist beschädigt oder stammt von einer neueren Version von Modelshot. Sie bleibt an ihrem Ort. Aktualisieren Sie Modelshot oder verschieben Sie die Datei. |

**Ungültiger Snapshot**

Die Datei konnte nicht geprüft werden. Sie erscheint deshalb nicht in der Liste und bleibt an ihrem Ort. Möglicherweise ist sie abgeschnitten, von Hand bearbeitet, größer als 64 MiB oder von einer neueren Version geschrieben. Modelshot lehnt auch Dateien ab, die einen Anbieterschlüssel enthalten, der auf diesem Computer in einer Umgebungsvariablen steht, also in den Einstellungen Ihres Systems oder Terminals.

Zeigen Sie mit der Maus auf den Dateinamen, um den vollständigen Pfad zu sehen. [Öffnen Sie die Datei](#open-a-snapshot-file), um den genauen Grund zu erfahren, und ersetzen Sie sie aus einer Sicherung, falls vorhanden.

**Doppelte Dateien, einmal gezählt**

Mehrere Dateien enthalten denselben Snapshot. Die Liste zeigt ihn einmal. Die Zahl in Klammern zählt die zusätzlichen Kopien. Öffnen Sie die Zeile, um deren Pfade zu sehen. Sie können sie behalten oder löschen.

**Index nicht verfügbar. Die lokalen Dateien werden direkt gelesen.**

Die Liste funktioniert weiterhin, lädt aber möglicherweise langsamer. Ihre Snapshots sind nicht betroffen. Siehe [Index neu aufbauen](#rebuild-index).

Die Hinweise werden aktualisiert, wenn Sie eine dieser Dateien verschieben, ersetzen oder löschen.

Im Terminal nennt `modelshot history` diese Dateien, und `modelshot recover FILE` speichert die Antworten eines unterbrochenen Durchlaufs.

## Snapshot erstellen

### Neuer Snapshot

Führt einen Benchmark mit einem Modell aus und speichert Fragen, Antworten und Scores als Snapshot. Im Formular wählen Sie das Modell, den Benchmark und die Anfrageeinstellungen.

Öffnen Sie die Seite mit **Neuer Snapshot** in der Seitenleiste oder mit Strg+N, auf einem Mac mit Befehlstaste-N. Beim ersten Start sind **Simulation**, **Alle richtig** und **Schnell** ausgewählt. Damit erstellen Sie einen Snapshot ohne Konto, Netzwerk oder Kosten.

Das Formular besteht aus diesen Teilen:

- **Modell** legt fest, wer antwortet. Siehe [Anbieter](#provider) und [Modell-ID](#model-identifier).
- **Benchmark** legt fest, welche Fragen gestellt werden. Siehe [Umfang des Benchmarks](#benchmark-size).
- **Erweiterte Einstellungen** enthält alles Weitere und kann für einen ersten Snapshot geschlossen bleiben. Siehe [Erweiterte Einstellungen](#advanced-settings).
- **Fragen ansehen** zeigt jede Frage, bevor sie gestellt wird. Bei einem Cloud-Anbieter oder einem lokalen Server mit einem mitgelieferten Benchmark steht es stattdessen auf der nächsten Seite. Siehe [Fragen eines Durchlaufs](#questions-in-a-run).

Der Bereich neben dem Formular, in einem schmalen Fenster darunter, fasst Ihre Auswahl zusammen.

- Die große Zahl zählt die Fragen. Jede Zelle ist eine Frage. Gefüllte **werden jedes Mal wiederholt**, leere **sind jedes Mal neu**. Antworten auf wiederholte Fragen lassen sich einzeln vergleichen. Die neuen zeigen, ob ein Ergebnis auch bei Fragen gilt, die das Modell zuvor nicht erhalten hat.
- Unter den Zellen steht, wer die Fragen erhält. Siehe [An Anbieter gesendete Daten](#data-sent-to-providers).
- Bei manchen Einstellungen erscheint hier ein Kontrollkästchen für Programme, die das Modell schreibt. Siehe [Codeausführung](#code-execution).

Die Schaltfläche am Ende des Bereichs hängt vom Anbieter ab:

| Anbieter | Schaltfläche | Funktion |
| --- | --- | --- |
| Simulation | **Snapshot erstellen** | Startet sofort, auf diesem Computer |
| Cloud, Ollama oder lokaler Server | **Plan prüfen** | Öffnet die Prüfung. Noch wird keine Frage gesendet. |
| Manueller Import | **Antwortbogen vorbereiten…** und **Antworten importieren…** | Siehe [Manueller Import](#manual-import) |

Ist die Schaltfläche grau, nennt eine Zeile in der Nähe, was fehlt:

- **Geben Sie eine Modell-ID ein, um fortzufahren.** Das Feld für das Modell ist leer.
- **Geben Sie statt eines API-Schlüssels den Namen eines Modells ein, um fortzufahren.** Im Feld für den Namen steht Ihr Schlüssel.
- **Geben Sie einen Modellnamen ein, um Antworten zu importieren.** Der manuelle Import braucht einen Namen für die Antworten.
- **Beheben Sie das Problem oben, um fortzufahren.** Das rote Feld erklärt es.
- Ein roter Satz nennt eine Einstellung, die nicht verwendet werden kann, zum Beispiel eine Temperatur über 2.

So erhalten Sie die ersten echten Antworten von einem Cloud-Anbieter:

1. Wählen Sie den Anbieter unter **Cloud** und fügen Sie Ihren Schlüssel unter **API-Schlüssel** ein. Siehe [API-Schlüssel](#api-key).
2. Wählen Sie **Modelle laden** und dann ein Modell aus der Liste. Siehe [Modellliste](#model-list).
3. Behalten Sie **Schnell** bei und wählen Sie **Plan prüfen**.
4. Geben Sie unter [Max. Anfragen](#max-requests) eine kleine Zahl wie 2 ein, erteilen Sie Ihre Autorisierung und starten Sie. Der Snapshot ist dann **Unvollständig**, zeigt aber für wenig Geld, ob Schlüssel, Modell und Verbindung funktionieren.
5. Erstellen Sie einen Snapshot ohne dieses Limit und verwenden Sie ihn für spätere erneute Tests.

Bei **Ollama** oder **Lokaler Server** starten Sie zuerst das jeweilige Programm. Die übrigen Schritte sind dieselben, nur ohne Schlüssel.

Ein simulierter Snapshot kann nicht mit einem echten verglichen werden, daher beginnt mit Ihrem ersten echten Snapshot eine eigene Reihe. Wenn Sie versuchen, für einen simulierten Snapshot echte Testläufe zu planen, bietet die Seite „Zeitplan“ **Snapshot erstellen** an. Damit öffnet sich dieses Formular mit dem Anbieter, dem Modell und der Serveradresse, die Sie dort eingegeben haben. Die anderen Einstellungen werden nicht übernommen.

Das Formular behält Ihre Eingaben, solange die App geöffnet ist. Ein [erneuter Test](#recheck) hat ein eigenes Formular, und **Neuen Snapshot beginnen** führt von dort zu diesem zurück, so wie Sie es verlassen haben. Um beim nächsten Start mit Ihren Eingaben zu beginnen, verwenden Sie [Als Standard speichern](#save-defaults).

Nach dem Durchlauf öffnet sich das Ergebnis. Die Datei liegt im Ordner `snapshots` im [Datenordner](#data-folder). Um das Modell später zum Vergleich zu testen, wählen Sie im Ergebnis **Erneut testen**. Ein zweiter Snapshot aus diesem Formular erhält normalerweise andere Fragen, und dann lassen sich die beiden nicht vergleichen.

Im Terminal erstellt `modelshot snapshot` einen Snapshot mit Ihren Standardeinstellungen. Für jeden Teil des Formulars gibt es dort eine Option.

### Anbieter

Der Dienst oder das lokale Programm, das das Modell ausführt. Der Anbieter bestimmt, wohin die Fragen gesendet werden und ob Anfragen in Rechnung gestellt werden können.

Anbieter unter **Cloud** sind Online-Dienste. Das Formular kennzeichnet sie mit **kann Ihr Konto belasten**. Sie erfordern ein Konto beim Anbieter und einen [API-Schlüssel](#api-key).

- **Anthropic** (Claude), **OpenAI** (ChatGPT) und **Google Gemini** führen jeweils die Modelle des eigenen Unternehmens aus.
- **OpenRouter** leitet Ihre Anfrage an einen von vielen Hosts weiter. Der Snapshot hält fest, welcher Host geantwortet hat, wenn OpenRouter das meldet. OpenRouter ist der einzige Anbieter, der die Kosten jeder Anfrage melden kann. Nur dort können Sie deshalb [Stopp ab gemeldeten Kosten (USD)](#stop-after-reported-usd) verwenden.

**Auf diesem Computer** enthält vier Optionen, die keinen API-Schlüssel brauchen:

- **Simulation** erzeugt vorgefertigte Antworten. Es wird kein Modell getestet. Siehe [Simulierte Antworten](#simulated-responses).
- **Ollama** ist ein eigenes Programm, das Modelle auf Ihrem Computer ausführt. Installieren und starten Sie es zuerst und laden Sie ein Modell herunter. Der Snapshot speichert den Digest, einen Fingerabdruck der Modelldatei, und die Quantisierung, wenn Ollama vor und nach einer Antwort dieselbe Datei meldet. Eine lange Frage und ihre Antwort brauchen mehr Kontext, als Ollama einem Modell üblicherweise gibt. Modelshot fordert dann einen längeren an, und das geladene Modell belegt mehr Arbeitsspeicher.
- **Lokaler Server** ist jedes andere Programm auf diesem Computer mit einem OpenAI-kompatiblen Endpunkt. Modelshot sendet ihm nie einen Schlüssel. Ein Server, der einen verlangt, lässt sich deshalb nicht verwenden.
- **Manueller Import** ist für Antworten, die Sie selbst sammeln, zum Beispiel aus einem Chatfenster. Siehe [Manueller Import](#manual-import).

Zeigen Sie mit der Maus auf eine Kachel, um ihre Beschreibung zu lesen. Bei einem erneuten Test, bei einem Zeitplan und während eines Durchlaufs heißt **Simulation** stattdessen **Simulation (offline)**. Außerhalb der Kacheln heißt **Lokaler Server** auch **Lokal (OpenAI-kompatibel)**.

Ein Schlüssel am Ende einer Kachel bedeutet, dass Modelshot einen [API-Schlüssel](#api-key) für diesen Anbieter hat. Ein Schloss bedeutet, dass der Schlüssel gespeichert ist, aber noch nicht gelesen werden kann, zum Beispiel weil der Passwortspeicher gesperrt ist. Keines der beiden Zeichen bedeutet, dass der Anbieter den Schlüssel akzeptiert hat.

Modelshot sendet nur Text und aktiviert keine Tools. Ein Modell kann darüber also weder im Web suchen noch Programme ausführen.

Beim Wechsel des Anbieters geschieht Folgendes mit Ihren Eingaben:

| Eingabe | Wirkung |
| --- | --- |
| Modell-ID, Serveradresse, System-Prompt | Gehören zu dem Anbieter, für den Sie sie eingegeben haben. Sie verschwinden mit ihm aus dem Formular und erscheinen wieder, wenn Sie zu ihm zurückkehren, solange die App geöffnet ist. |
| API-Schlüssel | Jeder Anbieter hat einen eigenen. Er wird an keinen anderen gesendet und ist wieder da, wenn Sie zurückkehren. |
| Autorisierung zum Senden und Zahlen, Erlaubnis zum Ausführen von Code | Werden entfernt. Sie erteilen sie neu. |
| Benchmark, Versuche, Seed, Limits, Temperatur und die anderen Einstellungen | Bleiben erhalten. |

Ein beibehaltener Wert kann für den anderen Anbieter ungeeignet sein. Eine Temperatur von 1,5 ist zum Beispiel für **Anthropic** zu hoch. Darauf weist dann ein roter Satz hin. Ein verwendetes [Einstellungsprofil](#settings-profiles) gilt auch für den nächsten Anbieter, mit seinem eigenen System-Prompt, falls es einen hat.

Die Verbindungen zu Cloud-Anbietern wurden mit vorbereiteten Antworten getestet, nicht mit bezahlten Anfragen. Geben Sie für den ersten Durchlauf in der Cloud unter [Max. Anfragen](#max-requests) einen niedrigen Wert ein.

| Standard | Zulässig | Mit „Als Standard speichern“ gespeichert | Im Snapshot gespeichert |
| --- | --- | --- | --- |
| Simulation | Einer der acht | Ja | Ja |

Im Terminal geben Sie `--provider NAME` nach `modelshot snapshot` oder `modelshot recheck` an. Die Namen sind `ollama`, `compatible`, `openai`, `openrouter`, `anthropic`, `gemini` und `mock`.

### API-Schlüssel

Authentifiziert Anfragen an einen Cloud-Anbieter. Modelshot sendet den Schlüssel nur an diesen Anbieter und schreibt ihn nie in eigene Dateien.

Einen Schlüssel erstellen Sie auf der Website des Anbieters. **Schlüssel holen** über dem Feld öffnet die passende Seite in Ihrem Browser. Ein Chat-Abonnement enthält nicht immer API-Zugriff. Erstellen Sie einen eigenen Schlüssel für Modelshot, damit Sie ihn unabhängig widerrufen können, und legen Sie beim Anbieter ein Ausgabenlimit fest.

Fügen Sie ihn in das Feld **API-Schlüssel** ein. Es erscheint, sobald Sie einen Cloud-Anbieter wählen, und zeigt Punkte statt des Textes. Das Feld steht auch im Formular für einen erneuten Test oder einen Zeitplan und auf der Prüfseite. Jeder Anbieter hat einen eigenen Schlüssel.

Verwendung des Schlüssels:

| Ort | Umgang mit dem Schlüssel |
| --- | --- |
| Arbeitsspeicher der App | Modelshot behält ihn, bis Sie **Schlüssel entfernen** wählen oder Modelshot schließen, auch nach einem Durchlauf. |
| Der Anbieter, zu dem er gehört | Modelshot sendet ihn über eine verschlüsselte Verbindung: bei **Modelle laden**, bei der Eingabetaste im Schlüsselfeld des Formulars und mit jeder Anfrage eines von Ihnen autorisierten Durchlaufs. Bei **OpenRouter** auch, um die Kosten einer Anfrage abzurufen. |
| Jeder andere Anbieter oder ein Server auf diesem Computer | Wird nie dorthin gesendet. |
| Snapshots, Berichte, Einstellungen, gespeicherte Modelle und Profile | Wird nie dorthin geschrieben. |
| Passwortspeicher Ihres Systems | Nur, wenn Sie ein Häkchen setzen. Siehe [Schlüssel speichern](#remember-a-key). |

Beim Eintippen oder Einfügen eines Schlüssels wird nichts gesendet. Wenn Sie ihn ändern oder entfernen, müssen Sie einen Durchlauf erneut autorisieren. Ein Zeitplan erstellt beim Start eine eigene Kopie des Schlüssels und behält sie bis zu seinem Ende im Arbeitsspeicher, auch wenn Sie den Schlüssel aus dem Feld entfernen. Kopien in der Zwischenablage kann Modelshot nicht kontrollieren.

Alternativ setzen Sie vor dem Start von Modelshot eine Umgebungsvariable. Das Feld zeigt dann Punkte, und in der Zeile darunter steht zum Beispiel **Umgebungsvariable OPENAI_API_KEY wird verwendet**. Mit **Ändern** fügen Sie für diese Sitzung einen anderen Schlüssel ein. Ein Wert, der ein Leerzeichen enthält oder wie der Schlüssel eines anderen Anbieters beginnt, wird nie verwendet. Darauf weist die Zeile hin.

| Anbieter | Umgebungsvariable |
| --- | --- |
| Anthropic | `ANTHROPIC_API_KEY` |
| OpenAI | `OPENAI_API_KEY` |
| Google Gemini | `GEMINI_API_KEY` |
| OpenRouter | `OPENROUTER_API_KEY` |

Ein Schlüssel im Feld hat Vorrang vor der Variablen. Nach einer Änderung der Variablen starten Sie Modelshot neu. Dateien mit dem Namen `.env` werden nicht gelesen.

Die Zeile unter dem Feld zeigt den Zustand des Schlüssels:

- **Noch kein Schlüssel.** Ein Durchlauf mit diesem Anbieter braucht einen.
- **Schlüssel bereit**: Ein Durchlauf würde diesen Schlüssel verwenden. Modelshot hat die Modellliste noch nicht mit ihm geladen. Die Zeile kann ergänzen, woher er stammt: aus einer Umgebungsvariablen, aus dem Passwortspeicher oder aus dieser Sitzung.
- **Schlüssel akzeptiert**: Der Anbieter hat seine Modellliste gesendet. Das beweist nicht, dass Ihr Konto Guthaben hat.
- **Der Schlüssel ist unvollständig oder enthält Leerzeichen. Kopieren Sie ihn erneut.** Er ist kürzer als 8 Zeichen oder enthält ein Leerzeichen.
- **Das sieht wie ein Schlüssel für Anthropic aus, nicht für OpenAI.** Wählen Sie den anderen Anbieter oder fügen Sie den anderen Schlüssel ein.
- **OpenAI hat diesen Schlüssel nicht akzeptiert. Kopieren Sie ihn erneut oder erstellen Sie einen neuen.** Der Anbieter hat ihn abgelehnt.

Lehnt der Anbieter den Schlüssel mit `HTTP 401` oder `HTTP 403` ab, stoppt der Durchlauf sofort, und die restlichen Fragen werden als **Nicht gesendet** aufgeführt. `401` steht meist für einen falschen oder widerrufenen Schlüssel, `403` für eine fehlende Berechtigung. Google meldet stattdessen `HTTP 400 API_KEY_INVALID`, und der Durchlauf stoppt ebenfalls. Lehnt ein Anbieter den Schlüssel mit einem anderen Code ab, stoppt der Durchlauf nach drei Fehlern.

> Fügen Sie einen Schlüssel nur in dieses Feld ein. Geben Sie ihn nicht als Modell-ID oder in einem System-Prompt ein, denn beide werden im Snapshot gespeichert. Modelshot speichert keinen Text, der einen ihm bekannten Schlüssel enthält, kann aber nicht jeden Schlüssel erkennen.

Wenn eine Antwort Ihren Schlüssel wiederholt, verwirft Modelshot die Antwort und stoppt den Durchlauf. Siehe auch [Anfragen schlagen fehl](#requests-fail).

Im Terminal verwendet ein Durchlauf den Schlüssel aus der Umgebungsvariablen des Anbieters, andernfalls den gespeicherten. `modelshot snapshot --key-from ask` fragt nach einem Schlüssel und verwirft ihn am Ende.

### Schlüssel speichern

Speichert einen API-Schlüssel im Passwortspeicher des Betriebssystems. Der Schlüssel wird nur gespeichert, wenn Sie diese Option auswählen, und nie in eine Datei von Modelshot geschrieben.

Fügen Sie zuerst einen Schlüssel ein und setzen Sie dann unter dem Feld das Häkchen bei **Diesen Schlüssel sicher in GNOME Keyring speichern**. Unter Windows steht dort **Diesen Schlüssel sicher in der Anmeldeinformationsverwaltung von Windows speichern**. Das Kästchen ist leer, bis Sie es aktivieren, und jeder Anbieter hat ein eigenes. Die Prüfseite zeigt den Schlüssel ohne dieses Kästchen. Beim nächsten Start liest Modelshot den Schlüssel und setzt ihn in das Feld ein, wo er Vorrang vor einer Umgebungsvariablen hat. Solange kein Häkchen gesetzt ist, öffnet Modelshot den Passwortspeicher nicht.

| System | Speicherort des Schlüssels |
| --- | --- |
| Linux | GNOME Keyring, wenn es eingerichtet ist, läuft und ein Passwort hat. Modelshot lehnt jeden anderen Speicher ab, etwa KWallet oder KeePassXC, weil es nicht prüfen kann, wie diese ihre Dateien schreiben. |
| Windows | Die Anmeldeinformationsverwaltung von Windows, nur für diesen Computer. Der Schlüssel wird nicht mit einem Arbeitskonto übertragen. |
| macOS | Keiner, das Kästchen fehlt. Ein Mac bindet einen gespeicherten Schlüssel an die Signatur des Programms. Die Signatur von Modelshot ändert sich mit jeder Version, daher könnte jede Aktualisierung erneut nach Ihrem Passwort fragen. |

Ohne diese Option fügen Sie den Schlüssel nach jedem Start einmal ein oder setzen eine Umgebungsvariable. Siehe [API-Schlüssel](#api-key).

Der Speicher bewahrt den Schlüssel verschlüsselt auf. Wer an Ihre Festplatte, eine Sicherung oder eine Kopie Ihrer Dateien gelangt, kann ihn ohne Ihr Passwort nicht lesen. Der Schlüssel ist nur so sicher wie dieses Passwort, meist dasselbe wie für die Anmeldung. Unter Windows schützt ein Konto ohne Passwort den Schlüssel nicht, und Modelshot kann das nicht erkennen.

Der Speicher schützt den Schlüssel nicht vor einem Programm, das unter Ihrem Konto läuft, denn es kann ihn genauso anfordern wie Modelshot. Er schützt ihn auch nicht vor den Administratoren des Computers.

> Lassen Sie das Kästchen leer, wenn Sie das Konto mit anderen teilen.

Unter Linux testet Modelshot den Speicher vor jedem Speichern. Es speichert zuerst einen erfundenen Wert, untersucht die Dateien des Schlüsselbunds und löscht den Wert wieder. Der Schlüssel folgt nur, wenn eine verschlüsselte Datei geschrieben wurde und der Wert darin nicht lesbar ist. In Ihrer Passwortliste heißt der Eintrag `Modelshot: Anthropic API key`, bei anderen Anbietern entsprechend.

So löschen Sie einen gespeicherten Schlüssel:

- Entfernen Sie das Häkchen. Die gespeicherte Kopie wird gelöscht, und der Schlüssel im Feld funktioniert, bis Sie Modelshot schließen.
- Wählen Sie **Entfernen und löschen** neben dem Feld. Damit wird auch das Feld geleert.

Mögliche Meldungen unter dem Kästchen:

- **Optional. Ein nicht gespeicherter Schlüssel geht verloren, wenn Modelshot geschlossen wird.** Das Kästchen ist leer, und nichts ist gespeichert.
- **Gespeichert und verschlüsselt. Entfernen Sie das Häkchen, um den Schlüssel zu löschen.** Der Speicher enthält den Schlüssel, der im Feld steht.
- **Ein früherer Schlüssel ist noch gespeichert. Setzen Sie das Häkchen, um ihn zu ersetzen.** Sie haben einen anderen Schlüssel eingegeben. **Verwenden** setzt den gespeicherten wieder ein, **Löschen** löscht ihn.
- **Ihr Schlüssel ist gespeichert. Der Passwortspeicher ist gesperrt.** Wählen Sie **Entsperren**. Ihr System kann nach Ihrem Passwort fragen. Modelshot öffnet einen gesperrten Speicher nie von selbst.
- **Auf diesem Computer ist kein Passwortspeicher verfügbar, deshalb wurde der Schlüssel nicht gespeichert.** Andere Sätze mit diesem Ende nennen einen anderen Grund. Der Schlüssel funktioniert, bis Sie Modelshot schließen, und wurde nicht gespeichert.
- **Ihr Passwortspeicher hat kein Passwort und würde den Schlüssel deshalb als lesbaren Text aufbewahren. Der Schlüssel wurde nicht gespeichert.** Legen Sie für den Schlüsselbund ein Passwort fest und setzen Sie das Häkchen erneut.
- **Es gibt keinen Hinweis darauf, dass Ihr Passwortspeicher den Schlüssel verschlüsseln würde, deshalb wurde der Schlüssel nicht gespeichert. Modelshot kann nur GNOME Keyring prüfen.** Sie verwenden wahrscheinlich einen anderen Speicher.
- **Ihr Passwortspeicher hat kein Passwort mehr, deshalb ist dieser Schlüssel in seiner Datei lesbar. Entfernen Sie das Häkchen, um den Schlüssel zu löschen.** Das Passwort wurde nachträglich entfernt. Erwägen Sie auch, den Schlüssel beim Anbieter zu ersetzen.
- **Die gespeicherte Kopie konnte nicht gelöscht werden.** Der Rest der Meldung nennt, wo Sie sie von Hand löschen.
- **Ein anderes Programm hat einen neueren Schlüssel gespeichert, daher wurde nichts gelöscht.** Ein Terminal oder ein anderes Fenster von Modelshot hat den Schlüssel ersetzt. Um den neueren zu löschen, wählen Sie **Löschen**.

Die Datei `kept-keys.json` im [Datenordner](#data-folder) listet die Anbieter auf, bei denen Sie das Häkchen gesetzt haben. Sie enthält keinen Schlüssel.

Im Terminal speichert `modelshot key save PROVIDER` einen Schlüssel am selben Ort, `modelshot key list` zeigt die gespeicherten an und `modelshot key forget PROVIDER` löscht einen.

### Modell-ID

Der Modellname, den die API des Anbieters erwartet. Modelshot sendet ihn mit jeder Anfrage und hält ihn im Snapshot fest.

Geben Sie ihn ein oder wählen Sie ihn aus der Liste des Anbieters. Siehe [Modellliste](#model-list). In einem Chatfenster heißt das Modell oft anders.

- **OpenRouter** verwendet Namen der Form `VENDOR/MODEL`.
- **Google Gemini** braucht den reinen Namen, ohne `models/` am Anfang.
- **Ollama** und **Lokaler Server** verwenden die Namen der dort installierten Modelle.
- **Manueller Import** nennt das Feld **Modellname**. Der Name ist frei wählbar.

Bei einem erneuten Test oder einem Zeitplan ist der Name aus dem früheren Snapshot eingetragen. **Modell ändern** öffnet das Feld.

Ohne die Liste prüft Modelshot den Namen vor einem Durchlauf nicht. Ein falscher Name führt meist zum Status **Fehler beim Anbieter**, und der Durchlauf stoppt nach drei gleichen Fehlern. Ist die Liste geladen und fehlt der Name darin, erscheint **Nicht in der Liste von OpenAI. Die ID wird genau wie eingegeben gesendet.** Sie können ihn trotzdem verwenden.

Manche Namen sind Aliasnamen, die ein Anbieter jederzeit auf ein neueres Modell umstellen kann. Deshalb speichert Modelshot auch den Namen und die Version, die eine Antwort meldet. Siehe [Modell und Einstellungen](#model-and-configuration).

Um dasselbe Modell ohne erneute Eingabe zu verwenden, wählen Sie **Dieses Modell speichern** unter dem Feld. Siehe [Gespeicherte Modelle](#saved-models).

> Geben Sie hier nie einen API-Schlüssel ein, denn der Name wird gesendet und mit dem Snapshot gespeichert. Ein Text, der wie ein bekannter Schlüssel beginnt, wird mit **Das sieht wie ein API-Schlüssel aus.** abgelehnt. Modelshot kann nicht jeden Schlüssel erkennen.

Bei einem unzulässigen Namen erscheint **Keine Modell-ID. Die Eingabe ist zu lang oder enthält ein unsichtbares Zeichen.** oder, bei Google, **Keine Modell-ID von Google Gemini.** mit einem Hinweis zur Korrektur.

| Standard | Zulässig | Mit „Als Standard speichern“ gespeichert | Im Snapshot gespeichert |
| --- | --- | --- | --- |
| Leer | 1 bis 256 Byte, etwa ebenso viele Zeichen | Ja | Ja |

Im Terminal geben Sie die ID nach `--model` an, wie in `modelshot snapshot --provider ollama --model llama3.2`.

### Modellliste

Ruft die Liste der verfügbaren Modelle vom Anbieter ab. Es werden keine Fragen eines Benchmarks gesendet.

Wählen Sie **Modelle laden** neben der Modell-ID. Bei einem Cloud-Anbieter brauchen Sie zuerst einen [API-Schlüssel](#api-key), und diese Anfrage sendet den Schlüssel an diesen Anbieter. Die Eingabetaste im Schlüsselfeld bewirkt dasselbe. Modelshot ruft die Liste nie von selbst ab, weder während der Eingabe noch beim Öffnen einer Seite. **Abbrechen** beendet das Warten, **Aktualisieren** ruft die Liste erneut ab.

Die Liste öffnet sich unter oder über dem Feld. Geben Sie einen Teil des Namens ein, um sie zu filtern. Wählen Sie mit den Pfeiltasten und der Eingabetaste oder klicken Sie auf eine Zeile. Der Pfeil rechts im Feld öffnet die Liste wieder. Es wird nichts automatisch ausgewählt.

Welche Angaben eine Zeile und der Text unter dem Feld enthalten, hängt vom Anbieter ab:

| Anbieter | Angaben außer der ID |
| --- | --- |
| Anthropic | Name, Tag der Veröffentlichung, Eingabe-Token, Tag der Abschaltung |
| OpenAI | Tag der Veröffentlichung, Tag der Abschaltung |
| Google Gemini | Name, Eingabe-Token |
| OpenRouter | Name, Tag der Veröffentlichung, Eingabe-Token, Tag der Abschaltung |
| Ollama und lokaler Server | Nur die ID |

Jede Angabe erscheint nur, wenn der Anbieter sie meldet. Die Eingabe-Token geben die Größe des Kontextfensters an. **Veraltet** oder ein Tag der Abschaltung heißt, dass der Anbieter das Modell entfernen will. Ein späterer erneuter Test kann dann fehlschlagen. Wo eine Zeile keinen Platz für den Tag hat, steht dort nur **Abschaltung**, und der Tag erscheint, wenn Sie mit der Maus darauf zeigen. Für eine längere Beobachtung wählen Sie ein anderes Modell.

Nennt der Anbieter Daten, stehen die neuesten Modelle zuerst. Modelle, die eine einzelne Frage wahrscheinlich nicht mit Text beantworten, stehen am Ende unter **Andere Zwecke (Bilder, Ton, Batches)**. Die Liste hat höchstens 5.000 Einträge. Ist sie länger, können Sie trotzdem den genauen Namen jedes anderen Modells eingeben.

Die Anfrage zählt nicht zu [Max. Anfragen](#max-requests). Die Anbieter geben nicht an, ob sie kostenlos ist. Die Liste bleibt nur im Arbeitsspeicher und ist nicht Teil eines Snapshots. Wenn Sie den Schlüssel oder die Serveradresse ändern, wird sie verworfen.

Mögliche Fehler:

- **OpenAI hat diesen Schlüssel nicht akzeptiert. Kopieren Sie ihn erneut oder erstellen Sie einen neuen.** Korrigieren Sie den Schlüssel.
- **OpenAI erlaubt diesem Schlüssel nicht, Modelle aufzulisten. Sie können trotzdem die genaue ID eingeben.** Für Fragen kann der Schlüssel dennoch gültig sein.
- **OpenAI begrenzt die Anfragen. Warten Sie einen Moment und versuchen Sie es erneut.**
- **OpenAI war nicht erreichbar. Prüfen Sie die Internetverbindung und versuchen Sie es erneut.**
- **OpenAI hat nicht rechtzeitig geantwortet. Versuchen Sie es erneut.** Modelshot wartet bei einem Cloud-Anbieter 20 Sekunden und bei einem lokalen Server 5 Sekunden.
- Ein Satz mit einer Adresse und **hat kein Server geantwortet** heißt, dass Ihr lokaler Server nicht läuft oder eine andere Adresse verwendet. Siehe [Serveradresse](#server-address).
- **Ihr lokaler Server verlangt einen Schlüssel, aber Modelshot sendet keinen an lokale Server.** Schalten Sie diese Abfrage im Server aus.

Diese Listen wurden mit simulierten Servern getestet, nicht mit echten Konten.

Im Terminal gibt `modelshot models --provider PROVIDER` dieselbe Liste aus.

### Gespeicherte Modelle

Eine lokale Liste häufig verwendeter Modelle. Die Auswahl eines Eintrags füllt Anbieter, Modell-ID und Serveradresse aus.

Geben Sie im Formular ein Modell ein und wählen Sie dann **Dieses Modell speichern** unter der ID. Danach steht dort **Auf diesem Computer gespeichert**, und **Bearbeiten…** daneben öffnet den Eintrag. Sie können Modelle aller Anbieter außer **Simulation** und **Manueller Import** speichern. Es wird kein Schlüssel gespeichert.

Sobald ein Modell gespeichert ist, steht über den Anbietern eine Liste. Sie nennt das gespeicherte Modell im Formular oder zeigt **Gespeichertes Modell auswählen**. Eine Auswahl dort sendet nichts. Sie ändert Anbieter, ID und Serveradresse und entfernt Ihre Autorisierung, sodass Sie den Durchlauf erneut prüfen. Benchmark, Seed und Einstellungen bleiben erhalten. Ein System-Prompt, den Sie für einen anderen Anbieter eingegeben haben, wird nicht übernommen.

**Verwalten…** neben der Liste öffnet das Fenster **Gespeicherte Modelle**. Sie erreichen es auch über die [Suche](#search).

- **Verwenden** setzt das Modell in das Formular ein. Das bereits eingesetzte ist mit **Im Formular** gekennzeichnet.
- **Bearbeiten** öffnet den Eintrag. **Alias (optional)** ist ein eigener kurzer Name mit höchstens 80 Zeichen. Die Liste zeigt ihn dann vor der ID. Schließen Sie mit **Änderungen speichern** ab.
- Das Kreuz löscht den Eintrag sofort und ohne Rückfrage. **Rückgängig** stellt ihn wieder her, bis Sie etwas anderes tun oder das Fenster schließen.

Sie können bis zu 200 Modelle speichern. Das Bearbeiten oder Löschen eines Modells ändert keinen Snapshot.

- **Dieses Modell ist bereits gespeichert.** Anbieter, ID und Adresse stehen bereits so in der Liste.
- **Ein anderes Modell dieses Anbieters hat denselben Alias.** Wählen Sie einen anderen Alias.
- **Dieser Eintrag wurde in einem anderen Programm geändert. Öffnen Sie die Liste erneut.** Ein anderer Prozess von Modelshot hat den Eintrag geändert.
- **Die Eingabe enthält etwas, das wie ein API-Schlüssel aussieht. So etwas wird hier nie gespeichert. Entfernen Sie es.** Sie haben einen Schlüssel als ID oder Alias eingegeben. Er wurde nicht gespeichert. Geben Sie dort den Namen des Modells ein und den Schlüssel in [seinem eigenen Feld](#api-key).
- **Ihre Modelle und Profile konnten nicht gespeichert werden:** Der Rest der Zeile nennt den Grund, etwa einen vollen Datenträger oder eine fehlende Berechtigung. Es wurde nichts geändert.

Die Einträge stehen als lesbarer Text in der Datei `saved.json` im [Datenordner](#data-folder). Sie enthält auch Ihre [Einstellungsprofile](#settings-profiles). Die Befehlszeile verwendet dieselbe Datei.

Ist die Datei beschädigt, erscheint **Die gespeicherten Modelle und Profile können nicht gelesen werden.** Alles andere funktioniert, und die Datei wird nicht überschrieben. **Details** erklärt das Problem. **Alte Datei behalten und neu beginnen** verschiebt die Datei in einen Ordner, dessen Name mit `saved-before-reset-` beginnt, und legt eine leere Liste an.

Im Terminal zeigt `modelshot saved model list` die Modelle, und `modelshot snapshot --saved-model NAME` verwendet eines.

### Simulierte Antworten

Wählt die vorgefertigten Antworten der Simulation aus. Es wird kein Modell getestet, daher veranschaulichen die Scores nur die Funktionsweise von Modelshot.

- **Alle richtig** gibt auf jede Frage die erwartete Antwort.
- **Einige falsch** beantwortet von je sechs Fragen die erste und die dritte falsch. Mit **Schnell** sind 4 von 12 Antworten falsch, und beide Scores liegen bei 66,7 %.
- **Einige fehlen** beantwortet die ersten beiden von je sechs Fragen nicht. Sie erhalten die Status **Zeitüberschreitung** und **Ratenlimit**. Der Score der übrigen Antworten beträgt trotzdem 100 %, aber der Snapshot ist **Unvollständig**. Das zeigt, warum die Zahl der bewerteten Antworten neben einem Score wichtig ist.

Um einen vollständigen Vergleich zu sehen, erstellen Sie einen Snapshot mit **Alle richtig**, wählen Sie im Ergebnis **Erneut testen** und erstellen Sie einen weiteren mit **Einige falsch**. Diese Auswahl finden Sie unter **Modell ändern**.

Zwei Arten von [Zusatzaufgaben](#extra-tasks) werden zunächst nicht bewertet, auch nicht mit **Alle richtig**. Dafür ist eine Person oder ein Container nötig.

Jeder Snapshot dieser Art trägt die Kennzeichnung **Simuliert** und kann nicht mit einem echten verglichen werden. In seinen Details, seinen Berichten und der Befehlszeile heißen die drei Optionen `perfect`, `regressed` und `flaky`.

| Standard | Zulässig | Mit „Als Standard speichern“ gespeichert | Im Snapshot gespeichert |
| --- | --- | --- | --- |
| Alle richtig | Eine der drei | Ja | Ja |

Im Terminal verwenden Sie `modelshot snapshot --model mock:perfect`, `mock:regressed` oder `mock:flaky`.

### Umfang des Benchmarks

Legt die Zahl der Fragen im Durchlauf fest. Umfangreichere Benchmarks dauern länger und können mehr kosten, aber auch kleinere Änderungen erkennen.

| Auswahl | Fragen | Eingabe, etwa |
| --- | --- | --- |
| **Schnell** | 6 wiederholte und 6 neue | 14.000 Token |
| **Normal** | 25 wiederholte und 25 neue | 95.000 Token |
| **Gründlich** | 50 wiederholte und 50 neue | 240.000 Token |

Wiederholte Fragen kommen in jedem erneuten Test wieder vor, neue Fragen sind jedes Mal andere. Die Schätzung gilt für gemischte Schwierigkeit und einen Versuch, ohne die Antworten. [Zusatzaufgaben](#extra-tasks) kommen zur Zahl auf der Kachel hinzu.

Verwenden Sie **Schnell**, um eine Verbindung zu prüfen, und einen größeren Umfang, um ein Modell über längere Zeit zu beobachten. Bei genügend Fragen zeigt ein Vergleich auch einen Unsicherheitsbereich. Bei der Schwierigkeit **Gemischt** ist das mit **Normal** für die wiederholten Fragen möglich und mit **Gründlich** auch für die neuen. **Schnell** liefert keinen. Siehe [Aussagekraft des Vergleichs](#interpreting-score-changes).

Wählen Sie den Umfang vor Ihrem ersten Snapshot. Ein [erneuter Test](#recheck) behält ihn und die wiederholten Fragen bei, damit sich beide Snapshots vergleichen lassen.

**Eigener** stellt stattdessen Ihre eigenen Fragen. Die Kachel öffnet eine Liste:

- Jeden Benchmark in [Ihrer Bibliothek](#your-library), mit Version und Zahl der Fragen. Würden zwei gleich aussehen, steht bei jedem auch ein Unterscheidungsmerkmal, etwa der Autor oder die Lizenz. Wählen Sie einen aus, um ihn zu verwenden.
- **Neuen Benchmark erstellen** führt zur Seite „Benchmarks“. Siehe [Neuer Benchmark](#new-benchmark).
- **Datei auswählen…** nimmt eine Benchmark-Datei mit der Endung `.modelshot-pack` aus einem beliebigen Ordner. Sie wird dadurch nicht zu Ihrer Bibliothek hinzugefügt.

Die Kachel zeigt danach den Namen und die Zahl der Fragen. In einer Zeile darunter steht **Wählen Sie einen vorgegebenen Umfang, um diesen Benchmark abzuwählen.** Hat der Benchmark mehrere Varianten seiner Fragen, steht das ebenfalls dort. Siehe [Varianten einer Frage](#question-versions). [Zusatzaufgaben](#extra-tasks), [Schwierigkeit](#difficulty) und [Als Standard speichern](#save-defaults) gibt es nur für die vorgegebenen Umfänge, daher verschwinden sie. **Fragen ansehen** im Formular zeigt jede Frage der Datei, bei jedem Anbieter.

Modelshot liest die Datei beim Auswählen. Wenn Sie sie danach ändern, wählen Sie sie erneut aus.

| Standard | Zulässig | Mit „Als Standard speichern“ gespeichert | Im Snapshot gespeichert |
| --- | --- | --- | --- |
| Schnell | Ein vorgegebener Umfang oder Ihr eigener Benchmark | Nur ein vorgegebener Umfang | Ja |

Im Terminal verwenden Sie `modelshot snapshot --preset quick`, `standard` oder `thorough`. `--pack NAME` verwendet einen eigenen Benchmark.

### Erweiterte Einstellungen

Zusatzaufgaben, Versuche, Limits und Generierungseinstellungen. Die Standardwerte eignen sich für einen ersten Snapshot.

Welche Optionen erscheinen, hängt vom Anbieter und vom Benchmark ab:

| Option | Erscheint bei |
| --- | --- |
| [Zusatzaufgaben](#extra-tasks), [Schwierigkeit](#difficulty) | Neuer Snapshot mit einem mitgelieferten Benchmark |
| [Versuche pro Frage](#attempts-per-task) | Neuer Snapshot |
| [Seed](#seed) | Neuer Snapshot, bei einem erneuten Test als **Seed für neue Fragen**, außer bei einem Benchmark mit festen Fragen |
| [Serveradresse](#server-address) | Ollama und lokaler Server |
| [Einstellungsprofil](#settings-profiles), [Max. Ausgabe-Token](#output-token-cap), [Retries](#retries), [Zeitlimit](#timeout), [Temperatur](#temperature), [Top-p](#top-p), [System-Prompt](#system-prompt) | Cloud-Anbieter, Ollama und lokaler Server |
| [Reasoning-Aufwand](#reasoning-effort) | OpenAI, OpenRouter und lokaler Server |
| [Als Standard speichern](#save-defaults) | Neuer Snapshot mit einem mitgelieferten Benchmark |

Ein Zeitplan wiederholt die Fragen seiner Vergleichsbasis und bietet deshalb nur die Anfrageeinstellungen an. Die Zeile fehlt, wenn keine dieser Optionen zutrifft.

Zahlenfelder ändern Sie mit den Schaltflächen für Minus und Plus, durch Ziehen oder durch Klicken und Eingeben eines Werts. Eine Eingabe, die keine ganze Zahl ist, etwa `4k`, lässt den Wert unverändert. Ein Textfeld mit rotem Rand enthält einen Wert, der nicht verwendet werden kann.

Ein ungültiger Wert kann in einem geschlossenen Abschnitt verborgen sein. Die Schaltfläche ist dann grau, und eine rote Meldung in der Nähe nennt das Problem, zum Beispiel **Die Temperatur muss zwischen 0 und 2 liegen.** Öffnen Sie den Abschnitt, um den Wert zu korrigieren.

Im Terminal listet `modelshot snapshot --help` alle Einstellungen auf.

### Zusatzaufgaben

Fügt einem mitgelieferten Benchmark längere Aufgaben hinzu. Jede Aufgabe ergänzt zwei Fragen: eine wiederholte und eine neue.

- **Freitext nach Kriterien** verlangt eine kurze Erklärung nach einer erfundenen Unternehmensrichtlinie und ist 3 Punkte wert. Eine Person oder ein zweites Modell muss sie bewerten. Bis dahin steht dort **Wartet auf eine Beurteilung nach Kriterien durch eine Person oder eine KI.** Siehe [Antwort beurteilen](#review-an-answer).
- **Rust-Programm** verlangt ein vollständiges Programm in Rust und ist 31 Punkte wert. Modelshot bewertet es nur, wenn Sie die Ausführung in einem Container erlauben. Siehe [Codeausführung](#code-execution).
- **Reparatur in mehreren Dateien** zeigt drei kleine Rust-Dateien mit zwei Fehlern und verlangt die Korrekturen und die Ergebnisse. Die Aufgabe ist 6 Punkte wert. Modelshot bewertet sie sofort und führt keinen Code aus.

Eine nicht bewertete Antwort macht den Snapshot **Unvollständig** und schließt ihn vom [Score-Verlauf](#score-history) aus, auch wenn Sie die Antwort später beurteilen. Fügen Sie die ersten beiden nur hinzu, wenn Sie sie bewerten wollen.

Mit einer bewerteten Zusatzaufgabe entfällt außerdem der Unsicherheitsbereich für den Score für neue Fragen, weil es zu ihr keine zweite Frage derselben Art gibt.

Bei der Schwierigkeit **Gemischt** haben alle mit **Schnell** Stufe 1, mit **Normal** Stufe 2 und mit **Gründlich** Stufe 3. Eine feste [Schwierigkeit](#difficulty) gilt auch für sie.

In der Fragenliste heißen sie **Belegte Erklärung**, **Rust-Standardeingabe** und **Reparatur eines Rust-Projekts**. Im Score zählt jede als eine Frage, unabhängig von ihren Punkten.

| Standard | Zulässig | Mit „Als Standard speichern“ gespeichert | Im Snapshot gespeichert |
| --- | --- | --- | --- |
| Alle aus | Jede ein oder aus | Ja | Ja |

Im Terminal fügen Sie `modelshot snapshot` die Optionen `--code`, `--writing` oder `--repository` hinzu.

### Schwierigkeit

Legt die Schwierigkeit der Fragen in einem mitgelieferten Benchmark fest, von 1 bis 3. Höhere Stufen verwenden längere Listen, mehr Regeln und längere Dokumente.

- **Gemischt** wechselt zwischen den drei Stufen. **Schnell** hat dann von jeder Stufe zwei wiederholte und zwei neue Fragen. Behalten Sie diese Einstellung bei, wenn nichts für eine andere spricht.
- **1** ist kurz. Alle Fragen von **Schnell** umfassen zusammen etwa 2.500 Token.
- **2** liegt dazwischen, mit etwa 14.000 Token.
- **3** enthält lange Texte, die durchsucht werden müssen. Alle Fragen von **Schnell** umfassen zusammen etwa 64.000 Token, eine einzelne bis zu 32.000. Das dauert länger, kostet bei einem kostenpflichtigen Anbieter mehr und muss in das Kontextfenster Ihres Modells passen.

Wählen Sie eine feste Stufe, wenn ein Modell bei **Gemischt** alles oder fast nichts löst. Ein Score, der immer 100 % oder 0 % beträgt, kann keine Änderung zeigen.

Die Stufen beschreiben den Aufbau der Fragen. Wie schwer sie für Menschen oder Modelle sind, wurde nicht gemessen. Stufe 3 ist nicht dreimal so schwer wie Stufe 1.

Ein [erneuter Test](#recheck) behält die Schwierigkeit bei. Snapshots mit unterschiedlicher Schwierigkeit lassen sich nicht vergleichen.

| Standard | Zulässig | Mit „Als Standard speichern“ gespeichert | Im Snapshot gespeichert |
| --- | --- | --- | --- |
| Gemischt | Gemischt, 1, 2 oder 3 | Nein | Ja |

Im Terminal verwenden Sie `modelshot snapshot --difficulty 2`.

### Versuche pro Frage

Wie oft jede Frage in einem Durchlauf gestellt wird. Mehrere Versuche zeigen, wie stark die Antworten bei identischen Einstellungen schwanken.

Ein Modell kann dieselbe Frage zweimal unterschiedlich beantworten. Mit einem Versuch lässt sich ein beständiger Fehler nicht von einem zufälligen unterscheiden. Bei mehreren ist der Score einer Frage der Durchschnitt ihrer bewerteten Versuche, und die Ergebnisse zeigen die Spannweite pro Frage. Siehe [Scores nach Fähigkeit](#scores-by-skill).

Die Zahl vervielfacht die Anfragen, die Dauer und die möglichen Kosten. **Schnell** mit 3 Versuchen sendet 36 statt 12 Anfragen. Im Bereich daneben steht dann **3 Versuche pro Frage, insgesamt 36.**

Jeder Versuch ist eine eigene Anfrage. Das Modell sieht seine früheren Antworten nicht.

Für einen ersten Eindruck genügt ein Versuch. Nur mit dieser Einstellung zeigt ein Vergleich außerdem den exakten Test. Ein erneuter Test behält die Zahl bei, denn Snapshots mit unterschiedlicher Zahl von Versuchen lassen sich nicht vergleichen.

| Standard | Zulässig | Mit „Als Standard speichern“ gespeichert | Im Snapshot gespeichert |
| --- | --- | --- | --- |
| 1 | 1 bis 10 | Ja | Ja |

Im Terminal verwenden Sie `modelshot snapshot --repeats 3`.

### Seed

Legt fest, welche Fragen erzeugt werden. Derselbe Seed ergibt dieselben Fragen.

Bleibt das Feld leer, zeigt es **Automatisch**, und Datum und Uhrzeit des Starts werden zum Seed.

Geben Sie eine Zahl ein, wenn andere genau Ihre Fragen erhalten sollen oder wenn Sie zwei Modelle mit denselben Fragen testen wollen. `42` ergibt zum Beispiel bei gleichem Umfang, gleichen Zusatzaufgaben und gleicher Schwierigkeit immer dieselben Fragen, solange die Version des Fragengenerators gleich ist.

Der Seed wird nie an das Modell gesendet und macht dessen Antworten nicht wiederholbar.

Bei einem erneuten Test heißt das Feld **Seed für neue Fragen**. Er bestimmt nur die neuen Fragen, denn die wiederholten bleiben unverändert. Würde Ihr Seed eine frühere Frage wiederholen, verwendet Modelshot einen anderen, und eine Meldung nennt beide Seeds.

Ein eigener Benchmark mit nur einer Variante pro Frage hat keinen Seed. Der Snapshot zeigt seine Seeds unter [Modell und Einstellungen](#model-and-configuration).

Bei einer unzulässigen Eingabe erhält das Feld einen roten Rand, und im Bereich daneben steht **Der Seed muss eine ganze Zahl von 0 bis 18446744073709551615 sein.** Korrigieren Sie die Zahl oder leeren Sie das Feld.

| Standard | Zulässig | Mit „Als Standard speichern“ gespeichert | Im Snapshot gespeichert |
| --- | --- | --- | --- |
| Automatisch | Leer oder eine ganze Zahl von 0 bis 18446744073709551615 | Nein | Ja |

Im Terminal verwenden Sie `modelshot snapshot --seed 42`.

### Einstellungsprofile

Eine benannte Gruppe von Anfragelimits und Generierungseinstellungen. Mit einem Profil verwenden Sie dieselben Einstellungen für verschiedene Modelle.

Ein Profil enthält diese Werte:

- [Max. Ausgabe-Token](#output-token-cap), [Max. Anfragen](#max-requests), [Retries](#retries) und [Zeitlimit](#timeout)
- [Temperatur](#temperature), [Top-p](#top-p) und [Reasoning-Aufwand](#reasoning-effort)
- einen [System-Prompt](#system-prompt), sofern eingeschlossen

Nicht enthalten sind Modell, Serveradresse, Benchmark, Versuche, Seed, Kostenstopp, Schlüssel und Autorisierungen.

Um ein Profil anzulegen, stellen Sie die Werte im Formular ein und wählen Sie **Als Profil speichern…** unter **Erweiterte Einstellungen**. Das Fenster öffnet sich mit den Werten des Formulars. Geben Sie unter **Profilname** höchstens 80 Zeichen ein, prüfen Sie die Werte und wählen Sie **Profil speichern**. Ein geleertes Feld behält den Standardwert, der darin angezeigt wird. **System-Prompt einschließen** ist anfangs ausgeschaltet. Wenn Sie es einschalten, wird der Text mit jeder Anfrage gesendet, die das Profil verwendet, und in jedem Snapshot gespeichert. Geben Sie darin deshalb nie einen Schlüssel ein.

Um ein Profil zu verwenden, wählen Sie es in der Liste **Einstellungsprofil** aus. Dadurch werden alle Werte des Profils gesetzt, und was es nicht enthält, kehrt zum Standard zurück. Es gibt zwei Ausnahmen: Ein von Ihnen eingegebener System-Prompt bleibt erhalten, sofern das Profil keinen eigenen hat, und [Stopp ab gemeldeten Kosten (USD)](#stop-after-reported-usd) bleibt ebenfalls erhalten. Ihre Autorisierung wird entfernt, und es wird nichts gesendet.

Die Liste zeigt den Zustand des Formulars:

- **Standardeinstellungen** heißt, dass alle Werte auf dem Standard stehen. Wählen Sie den Eintrag, um dorthin zurückzukehren.
- **Eigene Einstellungen** heißt, dass Sie Werte ohne ein Profil geändert haben.
- Ein Name steht für das jeweilige Profil. Wenn Sie danach einen Wert ändern, folgt auf den Namen **geändert**.

Die Zeilen unter der Liste nennen die Auswirkungen, zum Beispiel **Unvollständig: Höchstens 5 der 12 geplanten Fragen und Versuche werden gesendet.** oder **Anthropic unterstützt keinen Reasoning-Aufwand, deshalb wird diese Einstellung weggelassen.** Lesen Sie sie, denn ein Profil kann auch ein von Ihnen gesetztes Limit entfernen oder erhöhen.

**Verwalten…** öffnet das Fenster **Einstellungsprofile**. Sie erreichen es auch über die [Suche](#search). **Neues Profil** beginnt mit leeren Feldern. Wählen Sie ein Profil aus, um seine Werte zu sehen. **Dieses Profil verwenden** setzt sie in das Formular ein. Mit **Bearbeiten**, **Duplizieren** und **Löschen** verwalten Sie es. **Rückgängig** stellt ein gelöschtes Profil wieder her, bis Sie etwas anderes tun oder das Fenster schließen. Wenn Sie ein Profil bearbeiten, das gerade verwendet wird, ändert sich das Formular mit.

Sie können bis zu 200 Profile speichern. Sie stehen als lesbarer Text in der Datei `saved.json` im [Datenordner](#data-folder). Die Befehlszeile verwendet dieselben Profile. [Als Standard speichern](#save-defaults) hält nicht fest, welches Profil Sie verwendet haben. **Simulation** und **Manueller Import** senden keine Anfragen, daher ändert ein Profil dort nichts.

Im Terminal zeigt `modelshot saved profile list` die Profile, und `modelshot snapshot --saved-profile NAME` verwendet eines.

### Serveradresse

Die Adresse eines lokalen Modellservers. Nur erforderlich, wenn der Server nicht seine Standardadresse verwendet.

Das Feld **Serveradresse auf diesem Computer** erscheint bei **Ollama** und **Lokaler Server**. Lassen Sie es leer, wenn die grau angezeigte Adresse stimmt:

- `http://127.0.0.1:11434` für Ollama
- `http://127.0.0.1:8080` für einen lokalen Server

Die Zahl am Ende ist der Port. Der Server nennt ihn meist beim Start. Lautet er 1234, geben Sie `http://127.0.0.1:1234` ein. Der Server von llama.cpp verwendet seit Version 0.7.0 den Port 9931, LM Studio 1234 und vLLM 8000.

Drei Formen sind zulässig. Ersetzen Sie `PORT` durch eine Zahl von 1 bis 65535:

- `http://127.0.0.1:PORT`
- `http://localhost:PORT`
- `http://[::1]:PORT`

Lassen Sie Pfade wie `/v1` und den Schrägstrich am Ende weg. Modelshot ergänzt den Rest. Adressen auf einem anderen Computer oder im Internet werden abgelehnt, ebenso `https`. Eine Meldung, die mit **Die Serveradresse muss aus http://** beginnt, zeigt dann ein gültiges Beispiel.

Um die Adresse zu prüfen, wählen Sie **Modelle laden**. Erscheint eine Liste, antwortet der Server. Siehe [Modellliste](#model-list).

Die Adresse gehört zu ihrem Anbieter. Wenn Sie zu einem anderen Anbieter wechseln, verschwindet sie aus dem Formular und erscheint wieder, wenn Sie zurückkehren.

| Standard | Zulässig | Mit „Als Standard speichern“ gespeichert | Im Snapshot gespeichert |
| --- | --- | --- | --- |
| Die Standardadresse des Servers | Eine Adresse auf diesem Computer | Ja | Nur, wenn Sie eine eingeben |

Im Terminal verwenden Sie `modelshot snapshot --endpoint URL`.

### Max. Ausgabe-Token

Die Höchstzahl der Ausgabe-Token pro Antwort. Eine Antwort, die dieses Limit erreicht, wird abgeschnitten.

Ein Token ist ein Wort oder ein Teil davon, im Englischen etwa vier Zeichen. 512 Token entsprechen also etwa 2.000 Zeichen. Die meisten Antworten hier sind viel kürzer.

Eine Antwort, die das Ausgabelimit erreicht, erhält den Status **Abgeschnitten**. Modelshot speichert den Text, bewertet ihn aber nicht.

Erhöhen Sie das Limit, wenn dieser Status auftritt. Das kommt oft bei Modellen vor, die vor dem Antworten nachdenken, weil viele Anbieter das verborgene Reasoning als Ausgabe zählen. Ein solches Modell kann das ganze Limit verbrauchen und keinen Text zurückgeben. Versuchen Sie es in diesem Fall mit 4096.

Ein höheres Limit erhöht auch die möglichen Höchstkosten eines Durchlaufs. Die Prüfseite zeigt das Limit, multipliziert mit der Zahl der Anfragen, als **max. Ausgabe-Token**.

Die Schaltflächen ändern den Wert in Schritten von 128.

| Standard | Zulässig | Mit „Als Standard speichern“ gespeichert | Im Snapshot gespeichert |
| --- | --- | --- | --- |
| 512 | 1 bis 32.768 | Ja | Ja |

Im Terminal verwenden Sie `modelshot snapshot --max-output-tokens 2048`.

### Retries

Wie oft eine Anfrage nach einem vorübergehenden Fehler höchstens wiederholt wird. Eine falsche Antwort führt nie zu einem Retry.

Ein Retry folgt auf eine unterbrochene Verbindung, eine Zeitüberschreitung, eine Ablehnung wegen zu vieler Anfragen oder einen Fehler im Server. Vor dem ersten wartet Modelshot eine halbe Sekunde, vor dem zweiten eine Sekunde und vor dem dritten zwei Sekunden. Verlangt der Anbieter eine längere Pause, wartet Modelshot so lange. Eine Pause von mehr als 30 Sekunden oder eine, die Ihr [Zeitlimit](#timeout) überschreitet, beendet stattdessen den Durchlauf.

Verwenden Sie 1 oder 2, wenn die Verbindung oder der Anbieter gelegentlich ausfällt. Behalten Sie 0 bei, wenn Ihnen eine fehlende Antwort lieber ist als eine zweite Anfrage. Das Ergebnis zeigt, wie viele Retries verwendet wurden.

> Eine fehlgeschlagene Anfrage kann trotzdem in Rechnung gestellt werden, ebenso jeder Retry.

Retries zählen auch zu [Max. Anfragen](#max-requests).

Nach drei gleichen Fehlern in Folge, über alle Fragen hinweg, stoppt der Durchlauf, und die restlichen Fragen werden als **Nicht gesendet** aufgeführt. Retries zählen dabei mit, ungültige, verweigerte oder abgeschnittene Antworten nicht. Sobald eine Antwort eingegangen ist, zählt auch eine Frage nicht mit, die für das Modell oder für den Arbeitsspeicher Ihres Computers zu lang ist. Bei 2 oder 3 Retries beendet also eine einzige Frage, die wiederholt auf dieselbe Weise fehlschlägt, den Durchlauf.

Ein Wert unter [Stopp ab gemeldeten Kosten (USD)](#stop-after-reported-usd) schaltet Retries aus.

| Standard | Zulässig | Mit „Als Standard speichern“ gespeichert | Im Snapshot gespeichert |
| --- | --- | --- | --- |
| 0 | 0 bis 3 | Nein | Ja |

Im Terminal verwenden Sie `modelshot snapshot --retries 2`.

### Zeitlimit

Wie viele Sekunden auf jede Antwort gewartet wird. Eine Antwort, die das Zeitlimit überschreitet, wird als fehlend erfasst, nicht als falsch.

Das Feld heißt **Zeitlimit (s)**. Modelshot fordert die Antwort in einem Stück an, daher trifft sie meist erst ein, wenn sie vollständig ist. Hat die Antwort bis zum Ablauf der Zeit nicht begonnen oder stockt sie nach dem Beginn so lange, ist der Status **Zeitüberschreitung**. Auch ein Anbieter kann selbst eine Zeitüberschreitung melden.

Erhöhen Sie den Wert für ein langsames lokales Modell oder für ein Modell, das vor dem Antworten lange nachdenkt. Haben mehrere Antworten den Status **Zeitüberschreitung**, versuchen Sie es mit 300. Ein Modell auf Ihrem Computer kann auch für die erste Frage mehr Zeit brauchen, während es geladen wird.

Bei einem langen Zeitlimit dauert ein Durchlauf ohne funktionierende Verbindung länger. Nach drei Zeitüberschreitungen in Folge stoppt er.

Ein Anbieter kann eine Antwort, auf die Sie nicht mehr warten, trotzdem fertigstellen und in Rechnung stellen.

Die Schaltflächen ändern den Wert in Schritten von 10.

| Standard | Zulässig | Mit „Als Standard speichern“ gespeichert | Im Snapshot gespeichert |
| --- | --- | --- | --- |
| 90 | 1 bis 900 Sekunden | Nein | Ja |

Im Terminal verwenden Sie `modelshot snapshot --timeout-seconds 180`.

### Temperatur

Steuert die Zufälligkeit der Ausgabe des Modells. Niedrige Werte liefern einheitlichere Antworten, hohe Werte vielfältigere.

Bleibt das Feld leer, zeigt es **Standard**, Modelshot sendet keine Temperatur, und der Anbieter entscheidet. Das ist richtig, wenn Sie das Modell so testen wollen, wie die meisten es verwenden.

Geben Sie `0` ein, wenn die Antworten so wenig schwanken sollen, wie das Modell es zulässt. Das ist keine Garantie. Viele Modelle können auch bei 0 unterschiedlich antworten.

Manche Modelle lehnen eine Temperatur ab. Die Anfragen schlagen dann mit **Fehler beim Anbieter** fehl. Modelshot ändert den Wert nie von selbst, um das zu vermeiden. Leeren Sie das Feld und starten Sie den Durchlauf erneut.

Behalten Sie für Snapshots, die Sie vergleichen wollen, denselben Wert bei. Eine andere Temperatur kann den Score ändern, ohne dass sich das Modell geändert hat.

Dezimalzahlen können Sie mit Punkt oder Komma eingeben, wie in `0.7` oder `0,7`. Bei einem unzulässigen Wert erscheint eine dieser Meldungen:

- **Die Temperatur muss eine Zahl von 0 bis 2 sein.**
- **Die Temperatur muss zwischen 0 und 2 liegen.**
- **Anthropic akzeptiert eine Temperatur zwischen 0 und 1.**

| Standard | Zulässig | Mit „Als Standard speichern“ gespeichert | Im Snapshot gespeichert |
| --- | --- | --- | --- |
| Standard, nicht gesendet | 0 bis 2, bei Anthropic 0 bis 1 | Nein | Ja |

Im Terminal verwenden Sie `modelshot snapshot --temperature 0`.

### Top-p

Beschränkt die Auswahl auf die wahrscheinlichsten Token, deren Wahrscheinlichkeiten zusammen diesen Wert erreichen. Der Wert 1 bedeutet keine Einschränkung.

Bei jedem Schritt hat ein Modell eine Liste möglicher nächster Wörter mit ihren Wahrscheinlichkeiten. Mit `0.9` wählt es nur unter den wahrscheinlichsten, die zusammen 90 % ausmachen.

Bleibt das Feld leer, zeigt es **Standard**, Modelshot sendet keinen Wert, und der Anbieter entscheidet.

Um die Vielfalt der Antworten zu beeinflussen, ändern Sie entweder die [Temperatur](#temperature) oder diesen Wert, nicht beide. Sonst lässt sich die Wirkung nicht zuordnen. Manche Modelle lehnen einen der Werte oder beide zusammen ab, und die Anfragen schlagen dann fehl.

Behalten Sie für Snapshots, die Sie vergleichen wollen, denselben Wert bei.

Dezimalzahlen können Sie mit Punkt oder Komma eingeben. Bei einem unzulässigen Wert erscheint **Der Top-p-Wert muss eine Zahl von 0 bis 1 sein.** oder **Der Top-p-Wert muss zwischen 0 und 1 liegen.**

| Standard | Zulässig | Mit „Als Standard speichern“ gespeichert | Im Snapshot gespeichert |
| --- | --- | --- | --- |
| Standard, nicht gesendet | 0 bis 1 | Nein | Ja |

Im Terminal verwenden Sie `modelshot snapshot --top-p 0.9`.

### Reasoning-Aufwand

Legt fest, wie viel Reasoning ein unterstütztes Modell vor der Antwort verwendet. Bei höheren Werten dauert die Antwort länger, und meist werden mehr Token in Rechnung gestellt.

Das Feld erscheint nur bei **OpenAI**, **OpenRouter** und **Lokaler Server**. Bei den anderen Anbietern sendet Modelshot keinen Reasoning-Aufwand, auch wenn noch ein früherer Wert im Formular steht oder ein [Einstellungsprofil](#settings-profiles) einen enthält.

- **Standard** sendet nichts, und der Anbieter entscheidet.
- **minimal**, **low**, **medium**, **high** und **xhigh** fordern zunehmend mehr Reasoning an.

Nicht jedes Modell unterstützt diese Einstellung oder alle fünf Werte. Fehlt die Unterstützung, kann der Anbieter die Anfrage ablehnen oder die Einstellung ignorieren. Modelshot kann nicht feststellen, ob sie ignoriert wurde.

Das verborgene Reasoning kann zu [Max. Ausgabe-Token](#output-token-cap) zählen. Wenn Sie den Aufwand erhöhen und Antworten den Status **Abgeschnitten** erhalten, erhöhen Sie das Ausgabelimit. Beim Status **Zeitüberschreitung** erhöhen Sie das [Zeitlimit](#timeout).

Zwei Snapshots mit unterschiedlichem Reasoning-Aufwand zeigen die Wirkung der Einstellung zusammen mit einer möglichen Änderung des Modells. Behalten Sie ihn bei, wenn Sie ein Modell beobachten.

| Standard | Zulässig | Mit „Als Standard speichern“ gespeichert | Im Snapshot gespeichert |
| --- | --- | --- | --- |
| Standard, nicht gesendet | Standard oder eine von fünf Stufen | Nein | Ja |

Im Terminal verwenden Sie `modelshot snapshot --reasoning-effort low`.

### System-Prompt

Eine Anweisung, die mit jeder Frage an das Modell gesendet wird, etwa eine Rolle oder eine Regel. Damit testen Sie ein Modell unter den Bedingungen Ihrer eigenen Anwendung.

Lassen Sie das Feld leer, um nur das Modell zu testen. Füllen Sie es aus, wenn Ihre App immer dieselbe Anweisung sendet und Sie das Modell damit testen wollen.

Eine Anweisung kann die Scores senken, ohne dass das am Modell liegt. Die Fragen verlangen genaue Formate, zum Beispiel nur eine Zahl. Enthält Ihr Text „Erkläre deine Antwort immer“, können richtige Antworten das verlangte Format verfehlen.

Der Text wird mit jeder Frage gesendet und erhöht jedes Mal die Zahl der Eingabe-Token. Eine Anweisung mit 400 Zeichen fügt jeder Anfrage etwa 100 Token hinzu.

> Der vollständige Text wird in jedem Snapshot gespeichert und ist für alle lesbar, die die Datei erhalten. Geben Sie darin keine Passwörter, Schlüssel oder privaten Daten ein.

Die Prüfseite zeigt ihn noch einmal unter **Mit System-Prompt**.

Ein System-Prompt geht nur an den Anbieter, für den Sie ihn eingegeben haben. Wenn Sie zu einem anderen Anbieter wechseln, verschwindet der Text aus dem Formular, und eine Zeile meldet zum Beispiel **Der System-Prompt war für einen anderen Anbieter bestimmt (Anthropic). OpenAI erhält ihn nicht.** Wählen Sie **Auch hierher senden**, wenn der andere Anbieter ihn erhalten darf. Wenn Sie zum ersten Anbieter zurückkehren, ist der Text wieder da.

Um einen System-Prompt für spätere Durchläufe zu speichern, schließen Sie ihn in ein [Einstellungsprofil](#settings-profiles) ein.

Bei einem zu langen Text erscheint **Der System-Prompt überschreitet 16 KiB.** Ein Text, der etwas enthält, das wie ein API-Schlüssel aussieht, wird abgelehnt, weil der Prompt gesendet und mit dem Snapshot gespeichert wird.

| Standard | Zulässig | Mit „Als Standard speichern“ gespeichert | Im Snapshot gespeichert |
| --- | --- | --- | --- |
| Leer | Bis 16 KiB, etwa 16.000 Zeichen | Nein | Ja |

Im Terminal verwenden Sie `modelshot snapshot --system TEXT` oder für einen längeren Text `--system-file FILE`.

### Als Standard speichern

Speichert die wichtigsten Angaben dieses Formulars als Standard für neue Snapshots. API-Schlüssel und Autorisierungen werden nie gespeichert.

| Gespeichert | Nicht gespeichert |
| --- | --- |
| Anbieter und Modell-ID | Schwierigkeit und Seed |
| Umfang des Benchmarks und Zusatzaufgaben | Retries und Zeitlimit |
| Versuche pro Frage | Temperatur, Top-p und Reasoning-Aufwand |
| Max. Ausgabe-Token | System-Prompt und das gewählte Einstellungsprofil |
| Serveradresse, bei einem lokalen Server | Max. Anfragen und der Kostenstopp |

Eine Meldung bestätigt das Speichern: **Gespeichert: Modell, Serveradresse, Benchmark, Zusatzaufgaben, Versuche und max. Ausgabe-Token. Schlüssel und Autorisierungen werden nie gespeichert.**

Die Modell-ID darf nicht leer sein. Sonst erscheint **Geben Sie einen Modellnamen ein, bevor Sie diese Werte als Standard speichern.**, und es wird nichts gespeichert. **Ihre Standardeinstellungen konnten nicht gespeichert werden:** steht vor dem Grund, etwa einem vollen Datenträger oder einer fehlenden Berechtigung.

Um mehrere Modelle oder Einstellungen wie die Temperatur zu speichern, verwenden Sie [Gespeicherte Modelle](#saved-models) und [Einstellungsprofile](#settings-profiles). Ein API-Schlüssel wird nur über sein eigenes Kästchen gespeichert. Siehe [Schlüssel speichern](#remember-a-key).

Die Angaben werden in der Datei `preferences.json` im [Datenordner](#data-folder) gespeichert. Die Befehlszeile verwendet dieselbe Datei.

Die Schaltfläche steht am Ende von **Erweiterte Einstellungen**. Sie fehlt bei einem eigenen Benchmark, bei einem erneuten Test oder Zeitplan und solange die Einstellungsdatei beschädigt ist. Siehe [Beschädigte Einstellungen](#damaged-preferences).

Im Terminal speichert `modelshot config --provider PROVIDER --model MODEL` diese Werte, und `modelshot config` zeigt sie an.

### Fragen eines Durchlaufs

Mitgelieferte Benchmarks testen sechs Fähigkeiten, und jede Frage hat eine bekannte Antwort. Die Hälfte der Fragen wird bei jedem erneuten Test wiederholt, die andere Hälfte ist neu.

Die einen heißen **Wiederholte Fragen**. Sie bleiben Wort für Wort gleich, sodass sich jede Antwort mit der früheren vergleichen lässt. Die anderen heißen **Neue Fragen**. Sie zeigen, ob ein Ergebnis auch bei Fragen gilt, die im früheren Snapshot nicht vorkamen. Der Bereich neben dem Formular stellt sie als gefüllte und leere Zellen dar.

Die sechs Fähigkeiten wechseln sich ab:

- **Rust-Iteratoren** fragt nach der Ausgabe weniger Programmzeilen.
- **Rechnen mit ganzen Zahlen** verlangt eine Berechnung. In Stufe 3 heißt es **Lagerbewegungen** und verfolgt den Bestand eines Lagers über acht Tage.
- **Reihenfolge** fragt anhand von Hinweisen nach der Reihenfolge einiger Buchstaben.
- **JSON-Vorgaben** verlangt, eine Liste zu filtern, zu sortieren und in einem genau vorgegebenen Format zurückzugeben.
- **Suche in zwei Schritten** verlangt, in einem langen Text über eine zweite Tabelle einen Wert zu finden.
- **Erfundene Richtlinie** verlangt, erfundene Regeln auf einen Fall anzuwenden.

Zahlen, Texte und Regeln werden erzeugt, daher hilft Faktenwissen nicht.

Zuerst kommen alle wiederholten Fragen, dann alle neuen. Modelshot sendet jeweils eine Frage und wartet auf die Antwort. Jede Anfrage enthält nur eine Frage. Das Modell sieht weder die anderen Fragen noch seine früheren Antworten.

**Fragen ansehen** öffnet die Liste. Bei einem Cloud-Anbieter oder lokalen Server mit einem mitgelieferten Benchmark steht es auf der Prüfseite unter **Fragen und Details der Anfrage**. Die erste Zeile fasst den Plan zusammen, zum Beispiel **12 Fragen · Stufen 1/2/3 · 6 wiederholt (2/2/2) · 6 neu (2/2/2) · 12 geplante Versuche**. Die Zahlen in Klammern zählen die Fragen der Stufen 1, 2 und 3.

Darunter steht jede Frage mit ihrem Namen, etwa `replay-001`, ihrer Fähigkeit und ihrem vollständigen Text. **Ganzen Text anzeigen** oder eine Schaltfläche mit der Zahl der Zeilen klappt einen langen Text auf, **Weniger anzeigen** klappt ihn wieder ein. Die Fragen werden genau so gestellt, wie sie hier stehen. Änderungen im Formular können die Fragen ändern. Die erwarteten Antworten werden nicht angezeigt.

Bei einem Zeitplan heißt die Liste **Details zum Benchmark**. Dort steht **Wiederholte Fragen bleiben gleich. Neue Fragen werden beim Start jedes Durchlaufs ausgewählt.** Bei einem mitgelieferten Benchmark zeigt sie nur die wiederholten Fragen, bei einem eigenen jede Variante, die ein Durchlauf stellen kann.

Die Fragen Ihres eigenen Benchmarks stammen aus seiner Datei. Siehe [Varianten einer Frage](#question-versions).

Im Terminal gibt `modelshot snapshot --dry-run --show-questions` die Fragen aus und sendet nichts.

### An Anbieter gesendete Daten

Zeigt das Ziel der Prompts, bevor etwas gesendet wird. Das Ziel hängt nur vom gewählten Anbieter ab.

Das Formular teilt die Anbieter in zwei Gruppen. Die unter **Cloud** sind Online-Dienste mit dem Hinweis **kann Ihr Konto belasten**. Die unter **Auf diesem Computer** brauchen keinen API-Schlüssel. Der Bereich neben dem Formular nennt das Ziel für Ihre Auswahl:

| Text im Bereich | Anbieter | Empfänger der Fragen |
| --- | --- | --- |
| **Bleibt auf diesem Computer** | Simulation | Niemand. Die Antworten sind vorgefertigt. Es wird nichts gesendet und nichts in Rechnung gestellt. |
| **Sie sammeln die Antworten** | Manueller Import | Alle, denen Sie sie geben. Modelshot sendet nichts. Was Sie in einen Chat einfügen, geht an den Dienst dahinter. |
| **Geht an einen Server auf diesem Computer** | Ollama, lokaler Server | Nur dieser Server. Er kann den Text ins Internet weiterleiten, zum Beispiel, wenn er Cloud-Modelle anbietet. Modelshot kann das nicht erkennen. Verwenden Sie deshalb einen Server, dem Sie vertrauen. |
| **Geht an Anthropic** oder der Name eines anderen Cloud-Anbieters | Cloud | Dieses Unternehmen, über eine verschlüsselte Verbindung zu seiner festen Adresse. OpenRouter leitet die Fragen an einen weiteren Host weiter. |

Jede Anfrage an ein Modell enthält:

- die Modell-ID und den Text einer Frage
- Ihren [System-Prompt](#system-prompt), falls eingegeben
- das Ausgabelimit sowie Temperatur, Top-p oder Reasoning-Aufwand, falls festgelegt
- Ihren [API-Schlüssel](#api-key), nur bei Cloud-Anbietern und nur für den Anbieter, zu dem er gehört

Die erwarteten Antworten, die Bewertungsregeln, die verborgenen Tests und die Seeds werden nie an das getestete Modell gesendet. Wenn Sie später eine [KI-Beurteilung](#ai-judge) starten, erhält ein zweites Modell eine Freitextantwort mit ihrer Frage, der erwarteten Antwort und den Regeln. Kein Server von Modelshot erhält die Fragen, Antworten oder Schlüssel eines Durchlaufs.

Andere Anfragen enthalten keine Frage:

- **Modelle laden** ruft die Modellliste eines Anbieters oder lokalen Servers ab. An einen Cloud-Anbieter wird dabei Ihr Schlüssel gesendet. Siehe [Modellliste](#model-list).
- Bei **OpenRouter** kann Modelshot eine zweite Anfrage senden, um die Kosten einer Anfrage abzurufen.
- Bei **Ollama** ruft Modelshot vor und nach einer Frage die Liste der installierten Modelle ab. Zu Beginn eines Durchlaufs und nach einer Frage oder Antwort, die nicht hineingepasst hat, fragt es auch ab, welchen Kontext das geladene Modell hat.
- Der [Marketplace](#marketplace-page) lädt seine öffentliche Liste und einen Benchmark, wenn Sie ihn dort lesen oder herunterladen. Dabei wird kein Schlüssel gesendet.
- Mit einem [Marketplace-Konto](#marketplace-account) wird das, was Sie veröffentlichen, bewerten, schreiben oder melden, dorthin gesendet, wenn Sie die entsprechende Schaltfläche wählen. Ein veröffentlichter Benchmark ist mit allen Fragen und Antworten öffentlich.

Im Terminal fügen Sie `modelshot snapshot` die Option `--dry-run` hinzu und lesen die Zeile, die mit `Goes to` beginnt. Es wird nichts gesendet.

### Codeausführung

Führt vom Modell geschriebene Programme in einem isolierten Container aus, um sie zu bewerten. Ist die Codeausführung ausgeschaltet, werden die Programme ohne Bewertung gespeichert.

Nur die Zusatzaufgabe **Rust-Programm** verlangt solche Programme. Siehe [Zusatzaufgaben](#extra-tasks). Das Kästchen steht bei **Simulation** neben dem Formular, wenn der Benchmark diese Aufgabe enthält, und bei **Manueller Import** immer, weil ein Antwortbogen solche Programme enthalten kann. Bei den anderen Anbietern und bei jedem Zeitplan steht es auf der Prüfseite, wenn der Benchmark die Aufgabe enthält.

Das Kästchen **Rust-Programme nur mit geprüften Docker-Limits ausführen** ist bei jedem Start leer. Das Häkchen verschwindet auch, wenn Sie die Seite verlassen, ein Limit oder den Schlüssel ändern oder einen Durchlauf starten. Es wird nie gespeichert.

Ein von einem Modell geschriebenes Programm kann beliebigen Code enthalten. Modelshot führt es deshalb nie direkt auf Ihrem Computer aus. Erforderlich ist Docker, ein eigenständiges Programm, das Software in Containern ausführt, die von Ihren Dateien abgeschottet sind. So bereiten Sie es vor:

1. Installieren Sie Docker auf diesem Computer, mit Linux-Containern. Docker auf einem anderen Computer wird abgelehnt.
2. Laden Sie das einzige Image herunter, das Modelshot akzeptiert. Ein Image ist der fertige Inhalt eines Containers. Modelshot lädt es nie von selbst herunter.
3. Prüfen Sie das Ergebnis mit `modelshot sandbox`. Der Befehl nennt das Image und meldet dann `Docker is ready` oder `no Rust program can run here` mit dem Grund.

```sh
digest=996ea1f6b13cbc7c6af06cca5e109a178aadc9717bfcd58ca64240f9bbc15e7c
docker pull rust@sha256:$digest
modelshot sandbox
```

Diese Zeilen gelten für ein Terminal unter Linux oder macOS. Unter Windows geben Sie die lange Zahl direkt nach `sha256:` ein.

Jedes Programm erhält einen eigenen Container ohne Netzwerk und ohne Zugriff auf Ihre Dateien. Es darf einen Prozessor, 768 MiB Arbeitsspeicher, 15 Sekunden zum Kompilieren und 3 Sekunden zum Ausführen verwenden.

- Ein Programm, das sich nicht kompilieren lässt, mit einem Fehler abbricht oder mehr als 16 KiB ausgibt, erhält keine Punkte.
- Ein Programm, das zu lange braucht, erhält keine Bewertung. Bei der Antwort steht **Das Zeitlimit der Sandbox wurde überschritten. Kein Score für die Richtigkeit.**
- War das Kästchen leer, wird das Programm ohne Bewertung gespeichert. Bei der Antwort steht **Das Ausführen von Code war für diesen Durchlauf nicht erlaubt, deshalb wurde dieses Programm gespeichert und nicht ausgeführt.**
- War Docker nicht bereit oder ist fehlgeschlagen, gibt es ebenfalls keine Bewertung. Bei der Antwort steht **Die Sandbox war nicht verfügbar oder ist fehlgeschlagen, deshalb hat dieses Programm keinen Score. Die Diagnose nennt den Grund.**

**Tests und Diagnose** unter der Antwort enthält die Einzelheiten. War Docker nicht bereit, steht dort, was Modelshot braucht. Zu einem ausgeführten Programm stehen dort alle Tests. Modelshot führt das Programm danach noch einmal mit kleinen Eingaben aus, um ein einfaches Beispiel für einen Fehler zu finden. Das ändert den Score nicht. Sind die Ausgabe oder die Meldungen länger als 16 KiB, wird nur ihr Anfang gespeichert, und eine Zeile weist darauf hin.

Entscheiden Sie sich vor dem Durchlauf. Ein Programm, das ohne Ausführung gespeichert wurde, kann später nicht mehr ausgeführt werden. Bewerten kann es dann nur noch eine Person. Siehe [Antwort beurteilen](#review-an-answer).

> Ein Container ist keine perfekte Barriere. Er teilt den Kern seines Systems mit anderen Programmen, und niemand hat diesen Schutz unabhängig zertifiziert. Lassen Sie das Kästchen im Zweifel leer.

Im Terminal zeigt `modelshot sandbox`, ob hier Programme ausgeführt werden können, und `modelshot snapshot --execute-code` führt sie für einen einzelnen Snapshot aus.

### Manueller Import

Bewertet Antworten, die außerhalb von Modelshot gesammelt wurden, zum Beispiel in einem Chat. Modelshot exportiert die Fragen in eine Datei und importiert die ausgefüllte Datei.

1. Wählen Sie **Manueller Import** und einen Benchmark. Bei **Schnell** sammeln Sie 12 Antworten.
2. Wählen Sie **Antwortbogen vorbereiten…** und speichern Sie die Datei. Das Fenster öffnet sich im Ordner `exports` und schlägt den Namen `answers.json` vor oder den nächsten freien, etwa `answers-2.json`. Daneben entsteht eine zweite Datei, `answers.json.private.json`.
3. Öffnen Sie `answers.json` in einem Texteditor. Geben Sie dem Modell immer nur einen `prompt`, am besten jeden in einem neuen Chat, damit frühere Antworten nicht helfen.
4. Setzen Sie jede Antwort in doppelten Anführungszeichen an die Stelle von `null`. Speichern Sie die Datei.
5. Kehren Sie zum Formular zurück, wählen Sie **Manueller Import**, geben Sie unter **Modellname** einen Namen ein und wählen Sie **Antworten importieren…**. Wählen Sie `answers.json` aus.

Ein ausgefüllter Eintrag sieht so aus:

```json
{
  "task": "replay-001",
  "attempt": 1,
  "prompt": "The question, already filled in",
  "answer": "First line\nSecond \"quoted\" line"
}
```

Schreiben Sie einen Zeilenumbruch als `\n`, ein doppeltes Anführungszeichen als `\"` und einen umgekehrten Schrägstrich als `\\`. Lassen Sie `null` stehen, wo Sie keine Antwort haben. Dieser Eintrag erhält den Status **Fehlt** und keine Bewertung. Leere Anführungszeichen zählen als Antwort und werden als falsch bewertet.

Ändern Sie sonst nichts in der Datei, weder die Reihenfolge noch die Fragen. Eine Antwort kann bis zu 32 KiB lang sein.

> Die Datei mit der Endung `.private.json` enthält die erwarteten Antworten. Lassen Sie sie neben dem Antwortbogen, und geben Sie sie nie dem Modell oder einer Person, die antwortet.

Die Fragen stammen aus diesen beiden Dateien und nicht aus dem, was das Formular beim Import zeigt. Enthält der Antwortbogen ein Programm, das bewertet werden soll, setzen Sie vor dem Import das Häkchen dafür. Siehe [Codeausführung](#code-execution).

Mögliche Meldungen:

- **Antwortbogen gespeichert. Behalten Sie die Begleitdatei .private.json auf diesem Computer und geben Sie nur einzelne Prompts weiter.** Der Antwortbogen ist fertig.
- **ist bereits vorhanden. Wählen Sie einen neuen Dateinamen, um das Original zu behalten.** Es wurde nichts geschrieben.
- **passt nicht zu Frage, Prompt oder Versuch oder enthält eine Antwort über 32 KiB.** Der Anfang des Satzes nennt den zu korrigierenden Eintrag.
- **ungültiges JSON oder unerwarteter Feldtyp** und eine Zeilennummer weisen auf einen Schreibfehler hin, oft ein fehlendes doppeltes Anführungszeichen oder ein Zeilenumbruch, der nicht als `\n` geschrieben ist.
- **Der Antwortbogen braucht die Datei** und ein Name, der auf `.private.json` endet, heißen, dass die zweite Datei nicht im selben Ordner wie der Antwortbogen liegt.
- **die private Begleitdatei im selben Ordner gehören nicht zusammen** heißt, dass die beiden Dateien von verschiedenen Antwortbögen stammen. Verwenden Sie die zwei, die zusammen gespeichert wurden.
- **hat 11 statt 12 Einträge** heißt, dass ein Eintrag entfernt oder hinzugefügt wurde.

Modelshot kann nicht prüfen, von wem die Antworten stammen. Um einen solchen Snapshot zu wiederholen, wählen Sie **Erneut testen** und bereiten Sie dort einen Antwortbogen vor. Mit einem Zeitplan ist das nicht möglich.

Im Terminal schreibt `modelshot prepare --out FILE` den Antwortbogen, und `modelshot import FILE --model NAME` liest ihn.

## Prüfen und starten

### Anfragen prüfen

Zeigt vor einem Durchlauf die Höchstzahl der Anfragen und Token. Es wird keine Frage gesendet, bis Sie den Durchlauf starten.

**Plan prüfen** oder **Zeitplan prüfen** führt zu dieser Seite. Sie erscheint bei Cloud-Anbietern und lokalen Servern und bei jedem Zeitplan. Ein einzelner Snapshot aus einer Simulation startet ohne sie, ebenso der [manuelle Import](#manual-import). Oben steht der Hinweis **Noch wurde keine Frage gesendet**. **Zurück** führt zum Formular mit allen Ihren Eingaben.

Unter dem Modell und seinem Anbieter stehen drei Mengen. Bei **Schnell** sind es diese:

- **12 max. Anfragen** ist die Zahl der Fragen mal die Zahl der Versuche. Jeder Retry, den Sie erlauben, fügt dieselbe Zahl noch einmal hinzu, bei 1 Retry sind es also 24. [Max. Anfragen](#max-requests) kann sie senken.
- **6.144 max. Ausgabe-Token** ist diese Zahl mal das [Ausgabelimit](#output-token-cap). Die meisten Antworten sind viel kürzer.
- **Eingabe-Token** ist eine Schätzung dessen, was gesendet wird, mit Ihrem System-Prompt und allen möglichen Retries. Sie rechnet ein Token für jede Ziffer und jedes Satz- oder Sonderzeichen, eines für je sechs Buchstaben eines Wortes und eines für je zwei Buchstaben eines Codes. Die tatsächliche Zahl liegt oft etwas darunter. Am stärksten weicht sie bei Code und bei anderen Sprachen als Englisch ab. Ein Anfragelimit senkt diese Zahl nicht.

Ein Zeitplan zeigt die Zahl der Durchläufe, die Anfragen aller Durchläufe zusammen und die Ausgabe-Token eines einzelnen Durchlaufs. Die geschätzte Eingabe eines Durchlaufs steht unter **Fragen und Details der Anfrage**. Ein simulierter Zeitplan zeigt **0 Anfragen**, weil nichts gesendet wird.

Modelshot zeigt keinen Preis, weil es die Preise der Anbieter nicht kennt. Für eine grobe Schätzung der Höchstkosten suchen Sie beim Anbieter die Preise für Eingabe und Ausgabe. Multiplizieren Sie jede Token-Menge mit ihrem Preis und addieren Sie beides. Bei einem Zeitplan multiplizieren Sie die Summe mit der Zahl der Durchläufe.

Außerdem zeigt die Seite:

- **Ziel** ist die Adresse eines lokalen Servers.
- **Limits** enthält [Max. Anfragen](#max-requests) und bei OpenRouter [Stopp ab gemeldeten Kosten (USD)](#stop-after-reported-usd). Beides können Sie hier ändern.
- **Mit System-Prompt** zeigt Ihre Anweisung vollständig. Die Zeile erscheint nur, wenn Sie eine geschrieben haben.
- **Fragen und Details der Anfrage** zeigt die Einstellungen und jede Frage. Siehe [Details der Anfrage](#request-details).

Der Bereich daneben hängt vom Anbieter ab:

- **Autorisieren** erscheint bei Cloud-Anbietern. Dort sind Ihr Schlüssel und Ihre Autorisierung erforderlich. Siehe [Durchlauf autorisieren](#authorize-a-run).
- **Bereit** erscheint bei lokalen Servern und Simulationen. Dort steht, wohin die Fragen gehen. Bei einem lokalen Server steht dort auch **Der lokale Server meldet keine Kosten.** Modelshot kann nicht erkennen, ob dieser Server die Fragen an einen kostenpflichtigen Dienst weitergibt.
- **Codeausführung** erscheint, wenn der Benchmark Programme enthält. Siehe [Codeausführung](#code-execution).

**Snapshot erstellen** startet den Durchlauf, **Zeitplan starten** einen Zeitplan. Erklärt ein rotes Feld ein Problem, steht im Bereich **Beheben Sie das Problem neben diesem Bereich, um fortzufahren.** Korrigieren Sie das Limit auf dieser Seite, oder wählen Sie **Zurück** und korrigieren Sie das Formular.

Im Terminal fügen Sie `modelshot snapshot`, `modelshot recheck` oder `modelshot watch` die Option `--dry-run` hinzu. Der Befehl gibt den Plan aus und sendet nichts.

### Max. Anfragen

Die Höchstzahl der Anfragen in einem Durchlauf, einschließlich Retries. Sie begrenzt nicht die Kosten, weil jede Anfrage unterschiedlich viel kosten kann.

Das Feld steht auf der Prüfseite unter **Limits**. Lassen Sie es leer, um jede Frage zu stellen. Es zeigt dann **Gesamter Plan**.

Geben Sie für einen ersten Test eine kleine Zahl ein. Mit `2` sendet Modelshot zwei Anfragen, und Sie sehen, ob der Schlüssel, das Modell und die Einstellungen funktionieren. Die anderen Fragen werden als **Eigenes Limit erreicht** aufgeführt, und der Snapshot erhält die Kennzeichnung **Unvollständig**.

Reicht die Zahl nicht für den ganzen Plan, zeigt ein rotes Feld, wie weit sie reicht, zum Beispiel **UNVOLLSTÄNDIG · Höchstens 2/12 Fragen (2 wiederholt + 0 neu), 2/12 Versuche. Retries verbrauchen Anfragen. Ein Anfragelimit begrenzt die Kosten nicht.** Sie können trotzdem starten. Die wiederholten Fragen, die in jedem erneuten Test wieder vorkommen, werden zuerst gestellt.

Jeder [Retry](#retries) zählt als Anfrage. Ein Durchlauf kann das Limit deshalb auch ohne dieses rote Feld erreichen. Bei einem Zeitplan gilt die Zahl für jeden einzelnen Durchlauf und nicht für alle zusammen.

Ein erneuter Test und ein Zeitplan beginnen mit der Zahl des Snapshots, den sie wiederholen. Leeren Sie das Feld deshalb nach einem Versuch mit wenigen Anfragen. Auch ein [Einstellungsprofil](#settings-profiles) kann die Zahl enthalten. Eine Änderung auf der Prüfseite entfernt Ihre Autorisierung.

Bei einer ungültigen Eingabe erscheint **„Max. Anfragen“ muss eine positive ganze Zahl sein.** oder **Der Wert für „Max. Anfragen“ muss mindestens 1 sein.**

| Standard | Zulässig | Mit „Als Standard speichern“ gespeichert | Im Snapshot gespeichert |
| --- | --- | --- | --- |
| Leer, der gesamte Plan | Eine ganze Zahl ab 1 | Nein | Ja |

Im Terminal verwenden Sie `modelshot snapshot --max-requests 20`.

### Stopp ab gemeldeten Kosten (USD)

Stoppt den Durchlauf, wenn die von OpenRouter gemeldeten Kosten diesen Betrag in US-Dollar erreichen. Die letzte Anfrage kann ihn überschreiten, daher ist er keine garantierte Obergrenze.

Das Feld steht auf der Prüfseite unter **Limits**. Es erscheint nur bei **OpenRouter**, weil kein anderer Anbieter die Kosten jeder Anfrage meldet.

Modelshot addiert die Kosten nach jeder Antwort. Mit `0.50` stoppt es vor der nächsten Frage, sobald 0,50 USD oder mehr gemeldet wurden. Die restlichen Fragen werden als **Eigenes Limit erreicht** aufgeführt.

Der Durchlauf stoppt auch, wenn eine Kostenangabe fehlt oder wenn OpenRouter meldet, dass ein anderes Ihrer Konten einen Teil bezahlt. Modelshot schätzt keinen Betrag. Zu einer fehlgeschlagenen Anfrage gibt es keine Kostenangabe, deshalb beendet schon ein einziger Fehler den Durchlauf. Ein höherer Betrag hilft dann nicht.

Ein Betrag in diesem Feld schaltet [Retries](#retries) aus.

Bei einem Zeitplan gilt der Betrag für alle Durchläufe zusammen, und auf der Seite steht **Der Kostenstopp in USD gilt für den gesamten Zeitplan.** Jeder Durchlauf beginnt mit dem Betrag, den die vorherigen übrig gelassen haben.

Ein erneuter Test beginnt mit dem Betrag des Snapshots, den er wiederholt. Stammt dieser aus einem Zeitplan, ist es der Restbetrag, mit dem sein Durchlauf begonnen hat. Er kann sehr klein sein. Auf der Seite steht dann **Dieser Betrag stammt aus der Vergleichsbasis. Bei einem Zeitplan ist das der Restbetrag für seinen letzten Durchlauf.** Prüfen Sie den Betrag, bevor Sie starten.

> Für eine feste Obergrenze legen Sie zusätzlich in Ihrem Konto beim Anbieter eine fest.

Geben Sie Cent mit Punkt oder Komma ein, etwa `0.05`. Ein Betrag wie `1.500` wird abgelehnt, weil er zweierlei bedeuten könnte. Bei einer ungültigen Eingabe erscheint **Der Kostenstopp muss ein positiver Betrag in USD sein, etwa 0,05.** oder **Der Kostenstopp muss größer als null USD sein.** Eine Änderung entfernt Ihre Autorisierung.

| Standard | Zulässig | Mit „Als Standard speichern“ gespeichert | Im Snapshot gespeichert |
| --- | --- | --- | --- |
| Leer, kein Stopp | Mehr als 0, mit bis zu 18 Dezimalstellen | Nein | Ja, als **Kostenstopp** |

Im Terminal verwenden Sie `modelshot snapshot --stop-at 0.50`.

### Details der Anfrage

Listet die Anfrageeinstellungen, die Limits und jede Frage des Durchlaufs auf.

Öffnen Sie auf der Prüfseite die Zeile **Fragen und Details der Anfrage**:

- **Eingabe** ist die geschätzte Größe von allem, was gesendet werden kann, in Token, mit Ihrem System-Prompt und allen möglichen Retries. Der Text, den ein Anbieter um jede Frage ergänzt, ist nicht mitgezählt.
- **Limits** zeigt das [Zeitlimit](#timeout), die [Retries](#retries) und das Anfragelimit.
- **Kostenstopp** zeigt den Betrag, ab dem der Durchlauf stoppt, sofern Sie einen festgelegt haben. Er wird nach jeder Antwort geprüft.
- **Temperatur**, **Top-p** und **Reasoning-Aufwand** erscheinen, wenn Sie sie festlegen.
- **Ausgabelimit** ist der Wert unter [Max. Ausgabe-Token](#output-token-cap).
- **Tools** ist immer **Deaktiviert**. Das Modell kann über Modelshot weder im Internet suchen noch Programme ausführen.
- **Nicht festgelegt** nennt die Einstellungen, die nicht gesendet werden. Der Anbieter bestimmt sie und kann seine Wahl später ändern.

Um eine Einstellung zu ändern, wählen Sie **Zurück**. Auf dieser Seite lassen sich nur die Werte unter **Limits** ändern.

**Fragen ansehen** zeigt jede Frage vollständig. Bei einem Zeitplan heißt es **Details zum Benchmark** und zeigt nur, was vor dem Durchlauf bekannt sein kann. Bei einem mitgelieferten Benchmark sind das die wiederholten Fragen, denn die übrigen wählt jeder Durchlauf neu aus. Bei Ihrem eigenen Benchmark sehen Sie jede Variante seiner Fragen. Siehe [Fragen eines Durchlaufs](#questions-in-a-run).

Dieselben Einstellungen werden mit den Antworten gespeichert. Siehe [Modell und Einstellungen](#model-and-configuration).

Im Terminal gibt `modelshot snapshot --dry-run --show-questions` sie aus.

### Durchlauf autorisieren

Ihre Autorisierung, die Fragen an einen Cloud-Anbieter zu senden und für die Antworten zu bezahlen. Sie ist für jeden Durchlauf oder Zeitplan erforderlich und wird nie gespeichert.

Der Bereich **Autorisieren** auf der Prüfseite verlangt zwei Dinge:

1. Einen Schlüssel unter **API-Schlüssel**. Haben Sie für diesen Anbieter bereits einen eingegeben oder gespeichert oder steht einer in der Umgebung, wird er verwendet. Die Zeile unter dem Feld nennt, welcher Schlüssel das ist. Siehe [API-Schlüssel](#api-key).
2. Ein Häkchen bei **Ich autorisiere das Senden dieser Prompts und die Zahlung für diesen Durchlauf.** Bei einem Zeitplan steht dort **Ich autorisiere das Senden von Prompts und die Zahlung für alle Durchläufe dieses Zeitplans.** Eine Autorisierung gilt dann für jeden Durchlauf darin.

Die Schaltfläche bleibt grau, bis beides vorhanden ist. Die Zeile darunter nennt, was fehlt: **Ein API-Schlüssel fehlt noch.**, **Ihre Autorisierung fehlt noch.** oder **Ein API-Schlüssel und Ihre Autorisierung fehlen noch.**

Das Häkchen verschwindet, wenn Sie ein Limit oder den Schlüssel ändern oder die Seite verlassen. Setzen Sie es deshalb zuletzt.

Ein Hinweis nennt, was über die Kosten bekannt ist:

- Bei Anthropic, OpenAI und Google Gemini beginnt er mit **Genaue Kosten nicht verfügbar.** Diese Anbieter melden keine Kosten pro Anfrage. Sehen Sie deshalb auf der Abrechnungsseite Ihres Kontos nach.
- OpenRouter meldet die Kosten jeder Anfrage. Einzelne Angaben können fehlen, und verknüpfte Konten bei anderen Unternehmen können separat abrechnen.

> Modelshot kann nicht zusichern, was ein Durchlauf kosten wird. Legen Sie in Ihrem Konto beim Anbieter ein Ausgabenlimit fest, bevor Sie starten.

Ist ein Zeitplan mit demselben Anbieter aktiv, steht im Bereich **Bis Sie ihn stoppen, verwendet der laufende Zeitplan eine eigene Kopie des Schlüssels, mit dem er gestartet wurde.** Eine Änderung des Schlüssels an dieser Stelle wirkt sich auf diesen Zeitplan nicht aus.

Lokale Server und Simulationen brauchen weder Schlüssel noch Autorisierung.

Im Terminal erteilt `modelshot snapshot --allow-remote` die Erlaubnis nur für diesen Durchlauf. Bei `modelshot watch` gilt sie für den ganzen Zeitplan.

### Fortschritt des Durchlaufs

Zeigt den Fortschritt des laufenden Durchlaufs. Wenn Sie ihn stoppen, bleiben die bis dahin empfangenen Antworten erhalten.

Die Seite zeigt den Anbieter, das Modell, eine Zelle pro Antwort, **Antwort 5 von 12** und die verstrichene Zeit. Die Fragen werden einzeln gesendet. Seitenleiste und Tastenkombinationen sind gesperrt, bis der Durchlauf endet, außer **Handbuch** und F1, die dieses Handbuch neben dem Durchlauf öffnen, sowie der Schaltfläche und der Tastenkombination zum Einklappen der Seitenleiste. Das Fenster können Sie minimieren.

**Nach dieser Anfrage stoppen** beendet den Durchlauf. Eine laufende Anfrage kann noch abgeschlossen werden, und ihre Antwort wird gespeichert. Bei einem Cloud-Anbieter kann sie Geld kosten. Wartet Modelshot gerade vor einem Retry, endet das Warten sofort, und es wird nichts mehr gesendet. Die nicht gestellten Fragen erhalten den Status **Abgebrochen**, und es erscheint **Gestoppt. Die eingetroffenen Antworten sind in diesem Snapshot gespeichert.** Ist keine eingetroffen, steht dort **Gestoppt, bevor eine Antwort eingetroffen ist. Der Snapshot führt alle Fragen als unbeantwortet auf.**

Wenn Sie das Fenster schließen, fragt Modelshot zuerst nach. **Schließen** stoppt dann den Durchlauf wie diese Schaltfläche, beendet auch einen aktiven Zeitplan und schließt das Fenster, sobald die Antworten gespeichert sind. Siehe [Modelshot schließen](#closing-modelshot).

Ein Durchlauf endet in diesen Fällen von selbst vorzeitig:

- nach drei gleichen Fehlern in Folge, sofern sie den Status **Zeitüberschreitung**, **Ratenlimit**, **Übertragungsfehler** oder **Fehler beim Anbieter** haben. Jeder Retry zählt mit. Sobald eine Antwort eingegangen ist, zählt eine zu lange Frage nicht mit.
- wenn der Anbieter den Schlüssel ablehnt oder eine Antwort ihn enthält
- wenn der Anbieter eine Pause von mehr als 30 Sekunden verlangt oder eine, die Ihr Zeitlimit überschreitet
- am Limit aus [Max. Anfragen](#max-requests) oder [Stopp ab gemeldeten Kosten (USD)](#stop-after-reported-usd)

In jedem dieser Fälle wird der Snapshot gespeichert, und jede Frage ohne Antwort hat einen Status, der den Grund nennt. Siehe [Status der Antworten](#response-statuses).

Wenn der Durchlauf endet, öffnet sich sein Ergebnis. Nach einem erneuten Test öffnet sich der Vergleich mit dem früheren Snapshot. Ist keine Antwort vollständig eingetroffen, steht in einer roten Meldung **Keine Antwort konnte bewertet werden.** mit dem Grund, zum Beispiel **Der Anbieter hat den API-Schlüssel nicht akzeptiert (HTTP 401).** Sie endet mit **Die Einzelheiten sind unter „Snapshots“ gespeichert.** Sind vor dem Stopp einige Antworten eingetroffen, beginnt sie stattdessen mit dem Grund, etwa **Der Durchlauf wurde nach früheren Fehlern gestoppt**, und nennt die Zahl der nicht gesendeten Anfragen. Siehe [Anfragen schlagen fehl](#requests-fail).

Bei einem Cloud-Anbieter oder einem lokalen Server wird jede Antwort sofort in eine Datei geschrieben. Fällt der Strom aus oder lässt sich der Snapshot am Ende nicht speichern, können Sie die Antworten bis zu diesem Punkt wiederherstellen. Siehe [Unterbrochene, beschädigte und doppelte Dateien](#interrupted-damaged-and-duplicate-files).

Ein geplanter Durchlauf läuft dagegen im Hintergrund. Siehe [Aktiver Zeitplan](#active-schedule).

Im Terminal gibt jede Antwort eine Zeile aus, und Strg+C beendet den Durchlauf nach der laufenden Anfrage.

## Wiederholen und planen

### Erneut testen

Wiederholt die Fragen eines gespeicherten Snapshots und vergleicht die Antworten.

1. Öffnen Sie einen Snapshot und wählen Sie oben **Erneut testen**.
2. Prüfen Sie **Zu testendes Modell**. In der Regel ändern Sie hier nichts.
3. Wählen Sie **Plan prüfen** und fahren Sie fort wie bei einem neuen Snapshot. Ein Cloud-Anbieter verlangt erneut Ihren Schlüssel und Ihre Autorisierung. Eine Simulation startet sofort mit **Snapshot erstellen**.
4. Wenn der Durchlauf endet, öffnet sich der Vergleich. Siehe [Zwei Snapshots vergleichen](#compare-two-snapshots).

Die [wiederholten Fragen](#glossary) werden im selben Wortlaut gestellt. Die neuen Fragen sind andere, und keine davon kam in dem Snapshot vor, den Sie wiederholen. Bei einem Benchmark mit festen Fragen werden alle wiederholt.

Die Seite **Modell erneut testen** zeigt:

- **Zu wiederholende Fragen** nennt den Snapshot mit seinem Zeitpunkt und den Kennzeichnungen **Unvollständig** und **Simuliert**.
- **Zu testendes Modell** zeigt **Dasselbe Modell wie in der Vergleichsbasis.** oder **Nicht das Modell der Vergleichsbasis. Das Ergebnis vergleicht dann zwei Modelle.** Die Vergleichsbasis ist der Snapshot, den Sie wiederholen. Die Zeile nennt auch, ob Sie seinen System-Prompt weggelassen haben.
- Mit **Modell ändern** stellen Sie dieselben Fragen einem anderen Modell. Bei einem Cloud-Anbieter steht darunter das Feld **API-Schlüssel**. Wenn Sie einen anderen Anbieter wählen, werden der Name des Modells, die [Serveradresse](#server-address) und der [System-Prompt](#system-prompt) des früheren Snapshots nicht übernommen. Um den Prompt auch beim anderen Anbieter zu verwenden, wählen Sie **Auch hierher senden**.
- **Erweiterte Einstellungen** beginnt mit den Einstellungen des früheren Snapshots, einschließlich seines System-Prompts. Ändern Sie nichts, wenn Sie Änderungen am Modell und nicht an den Einstellungen sehen wollen. **Seed für neue Fragen** bestimmt die neuen Fragen. Siehe [Seed](#seed).

Die Limits des früheren Snapshots stehen wieder auf der [Prüfseite](#review-requests), auch ein kleiner Wert für [Max. Anfragen](#max-requests) aus einem Probelauf. Benchmark, Zusatzaufgaben, Schwierigkeit und Zahl der Versuche können Sie nicht ändern, weil sich die beiden Snapshots sonst nicht vergleichen ließen.

Ihre Vergleichsbasis ändert sich, wenn der Durchlauf endet. Der wiederholte Snapshot wird dann als [Vergleichsbasis](#baseline) festgelegt, auch wenn Sie den Durchlauf vorzeitig gestoppt haben oder keine Antwort vollständig eingetroffen ist. Ein Beispiel oder eine Datei aus einem anderen Ordner bleibt es nur, bis Sie Modelshot schließen. Verlassen Sie diese Seite vor dem Durchlauf, mit **Neuen Snapshot beginnen** oder durch Öffnen einer anderen Seite, gilt wieder Ihre frühere Vergleichsbasis. Ihr eigenes Formular für einen neuen Snapshot bleibt unverändert.

Wenn Sie in einem Vergleich **Erneut testen** wählen, wird der Snapshot unter **Aktuell** wiederholt. Um jedes Mal mit derselben Vergleichsbasis zu vergleichen, öffnen Sie diesen Snapshot und testen Sie das Modell von dort aus erneut.

**Eine Simulation kann nicht mit einem echten Durchlauf verglichen werden.** erscheint, wenn Sie beides mischen. Sie können trotzdem starten, erhalten aber keinen Vergleich.

Bei einem Snapshot aus [manuellem Import](#manual-import) erhalten Sie statt eines Durchlaufs einen neuen Antwortbogen. Dateien aus der ersten Version von Modelshot haben kein **Erneut testen**.

Ein einzelner erneuter Test mit niedrigerem Score beweist nicht, dass sich das Modell geändert hat. Siehe [Einschränkungen](#caveats).

Im Terminal wiederholt `modelshot recheck SNAPSHOT` einen Snapshot. Auch `latest` und `baseline` sind als Namen zulässig.

### Zeitplan

Wiederholt einen Snapshot in einem festen Intervall, zum Beispiel eine Woche lang einmal täglich. Modelshot muss geöffnet bleiben, solange der Zeitplan aktiv ist.

Ein Zeitplan ist nützlich bei einem Modell, auf das Sie angewiesen sind, weil Änderungen sichtbar werden, ohne dass Sie an die Tests denken müssen. Öffnen Sie **Zeitplan** in der Seitenleiste, oder drücken Sie Strg+3.

Ist keine Vergleichsbasis festgelegt, zeigt die Seite **Zu wiederholender Snapshot**. Wählen Sie einen aus der Liste. Sie enthält Ihre 12 neuesten Snapshots, und Ihre Wahl wird als [Vergleichsbasis](#baseline) festgelegt. Einen älteren legen Sie zuerst auf der [Seite „Snapshots“](#snapshots-page) als Vergleichsbasis fest. **Datei auswählen…** nimmt einen Snapshot aus einem anderen Ordner. Er bleibt die Vergleichsbasis, bis Sie Modelshot schließen. Dieselbe Auswahl erscheint, wenn die Vergleichsbasis aus der ersten Version von Modelshot stammt, denn sie lässt sich nicht wiederholen. Gibt es keinen gespeicherten Snapshot, steht dort **Zuerst einen Snapshot erstellen**.

Füllen Sie dann **Testläufe planen** von oben nach unten aus:

- **Zu wiederholende Fragen** zeigt die Vergleichsbasis. **Anderen auswählen** öffnet die Liste wieder, und **Aktuellen behalten** schließt sie.
- **Zu testendes Modell** und **Modell ändern** funktionieren wie bei einem [erneuten Test](#recheck).
- **Zeitplanung** hat drei Optionen: [Intervall](#interval), [Anzahl der Durchläufe](#number-of-runs) und [Erster Durchlauf](#first-run).
- **Erweiterte Einstellungen** enthält die Anfrageeinstellungen für Cloud-Anbieter und lokale Server. Sie beginnen mit denen der Vergleichsbasis.
- **Details zum Benchmark** zeigt die Fragen bei einer Simulation oder Ihrem eigenen Benchmark. In anderen Fällen steht es auf der Prüfseite.

Der Bereich daneben zählt die Fragen und zeigt den Plan, zum Beispiel **7 Durchläufe, einer pro Tag** und **Erster Durchlauf in 1 Tag, letzter in 7 Tagen.** Wählen Sie **Zeitplan prüfen**, prüfen Sie die Mengen und wählen Sie **Zeitplan starten**. Bei einem Cloud-Anbieter gelten eine Autorisierung und ein Schlüssel für den ganzen Zeitplan. Er behält eine eigene Kopie des Schlüssels im Arbeitsspeicher, bis er stoppt. Wenn Sie vor dem Start eine andere Seite öffnen, werden Modell und Einstellungen auf die der Vergleichsbasis zurückgesetzt.

Jeder Durchlauf stellt die wiederholten Fragen noch einmal und wählt neue aus, die im Durchlauf davor nicht vorkamen. Er wird wie jeder andere Snapshot gespeichert. Ihre Vergleichsbasis bleibt gleich, sodass Sie jeden Durchlauf mit ihr vergleichen können.

Ein Zeitplan kann simulierte und echte Antworten nicht mischen. Die Seite nennt dann den Grund:

- **Die Vergleichsbasis ist eine Simulation. Erstellen Sie zuerst einen Snapshot mit dem gewählten Anbieter (OpenAI) und richten Sie dann den Zeitplan dafür ein.** In Klammern steht der Name Ihres Anbieters. **Snapshot erstellen** öffnet das Formular dafür, mit dem Modell, das Sie gewählt haben.
- **Die Vergleichsbasis enthält echte Antworten. Eine Simulation kann sie nicht wiederholen.** Wählen Sie ein echtes Modell oder einen anderen Snapshot, der wiederholt werden soll.

**Manuelle Importe können nicht nach Zeitplan laufen. Wählen Sie einen anderen Anbieter.** erscheint bei [manuellem Import](#manual-import).

> Ein Zeitplan endet, wenn Sie die App schließen. Modelshot installiert nichts, was im Hintergrund läuft, startet nicht von selbst und hält den Computer nicht wach. Schalten Sie den automatischen Ruhezustand aus, wenn ein Durchlauf pünktlich sein muss.

Endet ein Zeitplan, während Sie auf einer anderen Seite sind, zeigt diese Seite, wie er geendet hat, bis Sie die Meldung schließen oder einen neuen starten. Siehe [Aktiver Zeitplan](#active-schedule).

Für Wiederholungen ohne das Fenster gibt es einen ähnlichen Befehl in der Befehlszeile. Siehe [Befehle zum Erstellen und Wiederholen](#capture-and-repeat-commands).

Im Terminal bleibt der Zeitplan mit `modelshot watch SNAPSHOT --every 6h` aktiv, solange der Befehl läuft.

### Intervall

Die Zeit vom Start eines geplanten Durchlaufs bis zum Start des nächsten. Bei kürzeren Intervallen werden mehr Anfragen gesendet.

Die Option heißt **Intervall**. Wählen Sie **1 Stunde**, **6 Stunden**, **1 Tag** oder **1 Woche**, oder geben Sie im Feld daneben ein eigenes ein. Schreiben Sie eine ganze Zahl und einen Buchstaben, ohne Leerzeichen:

- `s` für Sekunden
- `m` für Minuten
- `h` für Stunden
- `d` für Tage
- `w` für Wochen

`30m` heißt zum Beispiel alle 30 Minuten und `2d` jeden zweiten Tag. `1.5h` ist nicht zulässig, `90m` dagegen schon.

Bei einem kostenpflichtigen Modell ist ein Tag ein guter Ausgangspunkt. Ein Durchlauf pro Stunde sendet 24-mal so viele Anfragen.

Dauert ein Durchlauf länger als das Intervall, werden die verpassten Zeitpunkte ausgelassen und nicht nachgeholt. Der nächste Durchlauf startet zum nächsten regulären Zeitpunkt. Zwei Durchläufe überschneiden sich nie.

Im Ruhezustand des Computers startet kein Durchlauf. War in dieser Zeit einer fällig, startet er etwa eine halbe Minute nach dem Aufwachen. Die anderen verpassten werden ausgelassen, und spätere Durchläufe behalten ihren üblichen Zeitpunkt. Ein Durchlauf, der fällig wurde, während ein anderer lief, wird ausgelassen, auch wenn der Computer in dieser Zeit im Ruhezustand war. Die Seite [Zeitplan](#active-schedule) zeigt, wann der nächste startet.

Bei einer ungültigen Eingabe erscheint **Geben Sie ein Intervall zwischen 1 Sekunde und 365 Tagen ein, etwa 30m, 6h oder 7d.** Die Schaltfläche bleibt grau, und in der Zeile darunter steht **Korrigieren Sie das Intervall, um fortzufahren.**

| Standard | Zulässig | Mit „Als Standard speichern“ gespeichert | Im Snapshot gespeichert |
| --- | --- | --- | --- |
| `24h` | 1 Sekunde bis 365 Tage | Nein | Nein |

Im Terminal verwenden Sie `modelshot watch SNAPSHOT --every 6h`, mit `s`, `m`, `h`, `d` oder `w` nach der Zahl.

### Anzahl der Durchläufe

Die Zahl der Snapshots, die der Zeitplan erstellt, bevor er endet. Sie bestimmt, wie viele Anfragen höchstens in Rechnung gestellt werden können.

Die Option heißt **Durchläufe**. Der erste Durchlauf zählt mit, auch bei **Jetzt starten**. Der Bereich daneben zeigt für jeden Durchlauf einen Punkt, höchstens 12, und eine Zahl wie **+18** für die übrigen.

Steht **Intervall** auf **1 Tag**, dauert ein Zeitplan mit 7 Durchläufen eine Woche. Mit **Schnell** sind das 7 mal 12, also ohne Retries höchstens 84 Anfragen. Die Prüfseite zeigt diese Summe, bevor Sie starten.

Jeder Zeitplan hat ein Ende. Um nach dem letzten Durchlauf fortzufahren, starten Sie einen neuen.

Schon wenige Durchläufe zeigen, wie stark der Score schwankt, während sich nichts geändert hat. Ohne diese Information können Sie einen späteren Rückgang nicht einordnen.

Nach dem letzten Durchlauf erscheint **Der Zeitplan ist abgeschlossen. Seine 7 Durchläufe sind unter „Snapshots“ gespeichert.** Das heißt nicht, dass jede Antwort bewertet wurde. Achten Sie in der Liste dort auf die Kennzeichnung **Unvollständig**.

| Standard | Zulässig | Mit „Als Standard speichern“ gespeichert | Im Snapshot gespeichert |
| --- | --- | --- | --- |
| 7 | 1 bis 100.000 | Nein | Nein |

Im Terminal verwenden Sie `modelshot watch SNAPSHOT --every 6h --runs 7`.

### Erster Durchlauf

Startet den ersten Durchlauf sofort oder nach einem Intervall. In beiden Fällen zählt er zur Anzahl der Durchläufe.

- Mit einem Häkchen bei **Jetzt starten** beginnt der erste Durchlauf, sobald Sie **Zeitplan starten** wählen. Verwenden Sie das, wenn die Vergleichsbasis alt ist oder wenn Sie sofort sehen wollen, ob die Verbindung funktioniert.
- Ohne das Häkchen beginnt der erste Durchlauf nach einem Intervall. Steht **Intervall** auf **1 Tag**, ist das morgen zur gleichen Zeit. Verwenden Sie das, wenn Sie die Vergleichsbasis gerade erst erstellt haben.

Der Bereich daneben zeigt die Auswirkung. Bei 7 Durchläufen, einem pro Tag, steht dort **Erster Durchlauf jetzt, letzter in 6 Tagen.** oder **Erster Durchlauf in 1 Tag, letzter in 7 Tagen.**

Eine Uhrzeit können Sie nicht eingeben. Für einen Durchlauf jeden Morgen um neun starten Sie den Zeitplan um neun.

| Standard | Zulässig | Mit „Als Standard speichern“ gespeichert | Im Snapshot gespeichert |
| --- | --- | --- | --- |
| Aus | Ein oder aus | Nein | Nein |

Im Terminal beginnt `modelshot watch SNAPSHOT --every 6h --start-now` sofort.

### Aktiver Zeitplan

Zeigt die Startzeit des nächsten Durchlaufs und die Zahl der gestarteten Durchläufe. Den Rest der App können Sie verwenden, während der Zeitplan aktiv ist.

Solange ein Zeitplan besteht, trägt die Seite **Zeitplan** die Kennzeichnung **Aktiv** und zeigt:

- **Nächster Durchlauf**, zum Beispiel **5 h 59 min**, oder **Läuft gerade** und **Antwort 4 von 12** während eines Durchlaufs
- eine Reihe von Punkten für die ersten 12 Durchläufe, ausgefüllt für die bereits gestarteten
- die Anzahl, zum Beispiel **2 von 7 Durchläufen gestartet, einer alle 6 Stunden**
- **Modell**, also Anbieter und Modell
- **Verglichen mit**, also den Snapshot, den der laufende oder nächste Durchlauf wiederholt: zuerst die Vergleichsbasis, später den Durchlauf davor
- **API-Schlüssel**, wenn der Zeitplan eine Kopie Ihres Schlüssels hat
- **Kostenstopp**, also den verbleibenden Betrag, wenn Sie [Stopp ab gemeldeten Kosten (USD)](#stop-after-reported-usd) festgelegt haben

In der Seitenleiste nennt das Wort neben **Zeitplan** auf jeder Seite den Stand. **Aktiv** heißt, dass der Zeitplan auf seinen nächsten Durchlauf wartet. Eine Angabe wie **3/12** heißt, dass ein Durchlauf läuft und 3 von 12 Antworten fertig sind. **Stoppt** heißt, dass Sie den Zeitplan gestoppt haben und seine letzte Anfrage noch läuft. Zeigt die Seitenleiste nur Symbole, steht statt des Wortes ein kleiner Kreis.

Die Ergebnisse erscheinen unter **Snapshots**. Die Seite, auf der Sie sich gerade befinden, bleibt unverändert. Um zu sehen, was sich geändert hat, öffnen Sie ein Ergebnis und wählen Sie **Vergleichen**. Es wird dann mit Ihrer Vergleichsbasis verglichen.

**Zeitplan stoppen** beendet ihn jederzeit. Ein laufender Durchlauf endet nach der aktuellen Anfrage, und seine Antworten werden unter **Snapshots** gespeichert. Um an einem Zeitplan etwas zu ändern, stoppen Sie ihn und starten Sie einen neuen. Es kann immer nur einen geben.

Zwischen zwei Durchläufen können Sie andere Snapshots erstellen. Läuft einer davon noch, wenn ein geplanter Durchlauf fällig ist, wartet der geplante. Starten Sie einen während eines geplanten Durchlaufs, erscheint nur **Es läuft bereits ein Durchlauf.** Ihr eigener Durchlauf kann fehlschlagen oder gestoppt werden, ohne dass der Zeitplan endet.

Wenn Sie Modelshot schließen, erscheint die Frage **Modelshot schließen?** mit der Angabe, was endet, zum Beispiel wie viele Durchläufe noch übrig sind. **Geöffnet lassen** führt zurück, und **Schließen** beendet den Zeitplan. Läuft gerade ein Durchlauf, bleibt das Fenster offen, bis die eingetroffenen Antworten gespeichert sind, und schließt sich dann von selbst. Siehe [Modelshot schließen](#closing-modelshot). Das Fenster kann minimiert werden.

Der Zeitplan endet auch von selbst. Die Meldung dazu steht auf der Seite **Zeitplan** und erscheint auch auf der Seite, auf der Sie sich gerade befinden.

- **Der Zeitplan ist abgeschlossen. Seine 7 Durchläufe sind unter „Snapshots“ gespeichert.** Alle Durchläufe haben stattgefunden.
- **Der Zeitplan wurde gestoppt.** Es gab ein Problem, das der folgende Text nennt.

| Nach „Der Zeitplan wurde gestoppt.“ | Bedeutung |
| --- | --- |
| **Die vom Anbieter gemeldeten Kosten haben den Kostenstopp der Sitzung erreicht.** | Der Betrag in US-Dollar ist aufgebraucht. |
| **Der Anbieter hat die Kosten des letzten Durchlaufs nicht vollständig gemeldet, deshalb kann der Kostenstopp nicht funktionieren.** | Eine Kostenangabe hat gefehlt, oder ein anderes Konto bezahlt einen Teil. Prüfen Sie die Kosten in Ihrem Konto, bevor Sie erneut starten. |
| **Der Durchlauf ist fehlgeschlagen oder endete vorzeitig. Prüfen Sie den Status der Antworten und die Serveradresse, bevor Sie neu starten.** | Keine Antwort ist vollständig eingetroffen, einige Fragen wurden nicht gesendet, oder eine Antwort enthielt Ihren API-Schlüssel und wurde verworfen. |
| **Keine Antwort konnte bewertet werden.** | Der ganze Durchlauf ist fehlgeschlagen. Der Grund steht dahinter, zum Beispiel ein abgelehnter Schlüssel. |

Öffnen Sie nach den beiden letzten den neuesten Snapshot und lesen Sie den [Status der Antworten](#response-statuses). Siehe auch [Anfragen schlagen fehl](#requests-fail). Fragen, die wegen [Max. Anfragen](#max-requests) ausgelassen werden, beenden einen Zeitplan nicht.

Im Terminal zeigt eine Zeile, wann der nächste Durchlauf fällig ist, und Strg+C beendet den Zeitplan.

## Ergebnisse

### Ergebnisseite

Zeigt die Scores eines Snapshots oder den Vergleich von zweien, mit Zugriff auf jede Antwort.

Ein [Snapshot](#glossary) ist das gespeicherte Ergebnis eines Durchlaufs. Diese Seite öffnet sich, wenn ein von Ihnen gestarteter Durchlauf endet oder wenn Sie einen Snapshot öffnen. Steht dort **Kein Snapshot geöffnet**, wählen Sie **Snapshots anzeigen** und dann einen aus der Liste.

Oben auf der Seite:

- Der Name des Modells, der Anbieter und der Zeitpunkt. Er ist in UTC angegeben und kann deshalb von Ihrer Uhr abweichen. Zeigen Sie mit der Maus auf den Namen, um ihn vollständig zu sehen.
- **Simuliert** kennzeichnet vorgefertigte Antworten. **Unvollständig** kennzeichnet einen Durchlauf mit fehlenden oder nicht bewerteten Antworten. **Wiederhergestellt** kennzeichnet einen Durchlauf, der nach einer Unterbrechung wieder zusammengesetzt wurde und zu dem alle Bewertungen vorliegen. Siehe [Kennzeichnungen „Simuliert“ und „Unvollständig“](#simulated-and-partial-tags).
- **Erneut testen** öffnet das Formular, um dieselben Fragen noch einmal zu stellen. Siehe [Erneut testen](#recheck).
- **Teilen** erstellt ein Bild für einen Beitrag. Siehe [Bild teilen](#share-an-image).
- **Bericht exportieren** speichert das Ergebnis als einzelne Datei. Siehe [Bericht exportieren](#export-a-report).
- Das Lesezeichen legt diesen Snapshot als [Vergleichsbasis](#baseline) fest. Bei der Vergleichsbasis selbst ändert es nichts. Entfernen können Sie sie auf der [Seite „Snapshots“](#snapshots-page).
- **Dieser Snapshot** und **Vergleichen** wechseln zwischen einem und zwei Snapshots. Siehe [Zwei Snapshots vergleichen](#compare-two-snapshots).

Darunter stehen drei Tabs. Mit `1`, `2` oder `3` wechseln Sie zwischen ihnen, solange Sie nichts eingeben.

- **Übersicht** enthält das wichtigste Ergebnis, die Scores und ein Raster aller Antworten.
- **Antworten** enthält jede Antwort im Einzelnen. Die Zahl daneben zählt alle Antworten oder, in einem Vergleich, die geänderten. Siehe [Antworten](#answers).
- **Details** enthält die gespeicherten Angaben und Einstellungen. In einem Vergleich heißt der Tab **Analyse** und enthält die Zahlen jeder Fragengruppe.

Die erste Zeile der **Übersicht** ist das Ergebnis, zum Beispiel **3 von 12 Antworten haben nicht die volle Punktzahl erreicht** oder **Alle 12 Antworten haben die volle Punktzahl erreicht**. Die Zeile zählt nur bewertete Antworten. Die volle Punktzahl bedeutet alle Punkte. **Noch hat keine Antwort einen Score** heißt, dass nichts bewertet ist. **2 Antworten warten auf Ihr Urteil** heißt, dass Freitextantworten eine [Beurteilung](#review-an-answer) brauchen. Die Schaltfläche neben der Zeile, etwa **3 Antworten ansehen**, **2 nicht bewertete Antworten ansehen** oder **2 Antworten beurteilen**, öffnet die Antworten, die Sie zuerst lesen sollten.

Darunter stehen die beiden Scores, [der für wiederholte Fragen](#replay-score) und [der für neue Fragen](#fresh-score), dann **Dieser Durchlauf** und das [Antwortraster](#answer-map).

**Dieser Durchlauf** nennt den **Benchmark**, die Zahl der **Fragen** und die **Kosten**. Bei simulierten Durchläufen steht dort **Keine, simuliert**. Nur OpenRouter meldet, was eine Anfrage gekostet hat. Bei jedem anderen Cloud-Anbieter steht dort **Genaue Kosten nicht verfügbar**. Das heißt nicht, dass der Durchlauf kostenlos war. Sehen Sie deshalb dort in Ihrem Konto nach. Bei einem Server auf diesem Computer steht dort **Der lokale Server meldet keine Kosten**.

In einem Vergleich steht [Exakter Test](#interpreting-score-changes) an der Stelle von **Dieser Durchlauf**, und die Seite enthält zusätzlich [Einschränkungen](#caveats). **Erneut testen** und das Lesezeichen gelten dann für den aktuellen Snapshot.

Ein Snapshot aus der ersten Version von Modelshot hat keine Tabs. Seine Antworten und die Angaben unter **Snapshot-Datei** stehen auf einer Seite. Sie können ihn lesen und exportieren, aber nicht für einen erneuten Test verwenden.

Im Terminal zeigt `modelshot inspect SNAPSHOT` einen Snapshot und `modelshot compare BASELINE LATEST` zwei.

### Zwei Snapshots vergleichen

Vergleicht zwei Snapshots desselben Benchmarks. Die Vergleichsbasis ist der Bezugspunkt, mit dem der aktuelle Snapshot verglichen wird.

Der sicherste Weg ist ein [erneuter Test](#recheck). Er stellt die wiederholten Fragen im selben Wortlaut und fügt neue hinzu. Der Vergleich öffnet sich, wenn der Durchlauf endet. Ist keine Antwort vollständig eingetroffen, sehen Sie nur den neuen Snapshot.

So vergleichen Sie bereits vorhandene Snapshots:

1. Wählen Sie **Vergleichen** auf der [Seite „Snapshots“](#snapshots-page) oder den Schalter **Vergleichen** in einem geöffneten Ergebnis.
2. Öffnen Sie die Liste unter **Vergleichsbasis** und wählen Sie den früheren Snapshot. Damit wird er auch als Vergleichsbasis festgelegt.
3. Wählen Sie unter **Aktuell** den späteren.

Jede Liste beginnt mit dem neuesten Snapshot. Eine Zeile nennt das Modell, den Benchmark und den Zeitpunkt, denn nur zwei Durchläufe mit denselben Fragen lassen sich vergleichen. Bei zwei Snapshots aus derselben Sekunde steht außerdem der Anfang der ID. Solange nichts ausgewählt ist, steht in einem Feld **Gespeicherten Snapshot auswählen**. Eine leere Liste zeigt **Noch keine gespeicherten Snapshots.** Sobald es eine Vergleichsbasis gibt, öffnet das Symbol **Mit der Basis vergleichen** in jeder anderen Zeile der Seite „Snapshots“ den Vergleich sofort.

Um später einen der beiden Snapshots zu ändern, wählen Sie den Titel des Vergleichs. Er hat neben dem Namen des Modells einen kleinen Pfeil. Beide Listen öffnen sich darunter. Sie schließen sich nach Ihrer Auswahl oder wenn Sie an eine andere Stelle klicken.

Die Schaltflächen mit dem Ordner, **Datei für die Basis auswählen…** und **Datei für den aktuellen Snapshot auswählen…**, öffnen eine Datei aus einem anderen Ordner. Als Vergleichsbasis bleibt sie nur festgelegt, bis Sie die App schließen.

Die erste Zeile des Vergleichs zählt die wiederholten Fragen, zum Beispiel **Bei 2 von 6 wiederholten Fragen ist der Score gesunken**. Ist der Score bei mindestens einer Frage gesunken, nennt die Zeile diese Fragen, auch wenn er bei anderen gestiegen ist. Die nächste Zeile nennt die übrigen. Dort steht auch, wie viele Antworten nicht berücksichtigt werden, weil sie auf Ihr [Urteil](#review-an-answer) warten, nicht mehr bewertet sind oder auf andere Weise bewertet wurden als vorher. Die Schaltfläche öffnet die geänderten Antworten. **Keine vergleichbaren Scores für wiederholte Fragen** heißt, dass keine wiederholte Frage in beiden auf dieselbe Weise bewertet wurde. **Dieselben Antworten, neu bewertet** heißt, dass der eine Snapshot eine neu bewertete oder beurteilte Kopie des anderen ist. Das Modell hat dann nur einmal geantwortet, und ein anderer Score sagt nichts über das Modell aus.

Ein gelbes Feld warnt Sie: **Sie haben zweimal denselben Snapshot ausgewählt.** oder **Nicht alle Antworten sind bewertet. Scores und Änderungen beruhen nur auf dem, was in beiden Durchläufen bewertet wurde. Fehlende Antworten können sie verzerren.**

Modelle und Einstellungen dürfen sich unterscheiden, aber die Fragen müssen dieselben sein und auf dieselbe Weise gestellt werden. Sonst erscheint **Diese Snapshots lassen sich nicht einander zuordnen, weil in ihnen nicht dieselben Fragen auf dieselbe Weise gestellt wurden.** Eine Tabelle kennzeichnet dann jeden Teil mit **Gleich** oder **Weicht ab**:

| Teil | Was übereinstimmen muss |
| --- | --- |
| **Antworten** | Beide simuliert oder beide echt. |
| **Benchmark** | Umfang, Stufe, Zusatzaufgaben, Benchmark-Datei und Fragengenerator. |
| **Seed für wiederholte Fragen** | Die Zahl, nach der die wiederholten Fragen ausgewählt wurden. |
| **Versuche** | Wie oft jede Frage gestellt wurde. |
| **Bewertungsregeln** | Die Version der Bewertungsregeln. |

Der Fragengenerator ist der Teil von Modelshot, der die mitgelieferten Fragen schreibt. Zwei Texte unter **Benchmark** können gleich aussehen und sich trotzdem unterscheiden, zum Beispiel bei den Zusatzaufgaben.

Eine Abweichung in gespeicherten Dateien lässt sich nicht beheben. Öffnen Sie einen der beiden Snapshots und wählen Sie **Erneut testen**. Siehe [Snapshots lassen sich nicht vergleichen](#two-snapshots-cannot-be-compared).

Fehlt die Tabelle, stammt eine der Dateien aus der ersten Version von Modelshot. Sie lässt sich nicht mit einer neueren vergleichen. Erstellen Sie deshalb einen neuen Snapshot als Ausgangspunkt. Zwei Dateien der ersten Version vergleicht **Bericht exportieren** in einer Datei.

Im Terminal verwenden Sie `modelshot compare BASELINE LATEST`, zum Beispiel `modelshot compare baseline latest`.

### Score für wiederholte Fragen

Der durchschnittliche Score der Fragen, die in jedem erneuten Test im selben Wortlaut vorkommen. Vergleichen Sie diesen Score über die Zeit, denn zu jeder Antwort gibt es eine frühere Antwort auf dieselbe Frage.

So wird der Score berechnet:

- Eine Antwort erhält einen Anteil ihrer Punkte. Mit 3 von 4 Punkten sind es 75 %.
- Eine mehrmals gestellte Frage erhält den Durchschnitt ihrer bewerteten Versuche.
- Der Score ist der Durchschnitt aller Fragen, die eine Bewertung haben. Jede Frage zählt gleich viel.

Ist ein Durchlauf unvollständig, steht zuerst die Anzahl und dann der Score: in großer Schrift **4/6 bewertet** und darunter in Gelb **100,0 % bei den bewerteten Antworten**. Der Balken deckt dann nur den Anteil der bewerteten Antworten ab, und eine gestrichelte Linie steht für den Rest. **Kein Score ohne bewertete Antwort** heißt, dass es nichts gibt, woraus sich ein Durchschnitt bilden ließe. Siehe [Anteil bewerteter Antworten](#graded-coverage).

Ein Vergleich zweier vollständiger Durchläufe zeigt außerdem:

- die Änderung in Prozentpunkten, geschrieben als **%-Punkte**, mit einem Plus- oder Minuszeichen. Von 100,0 % auf 64,0 % sind es minus 36,0 %-Punkte.
- ein Symbol: ein Pfeil nach unten für niedriger, ein Pfeil nach oben für höher, ein Gleichheitszeichen für unverändert
- den früheren Score, etwa **Vorher 100,0 %**, und einen Balken von 0 bis 100 % mit einer Markierung bei diesem Score. Der verlorene Teil ist rot getönt, ein gewonnener grün.

Hat einer der beiden Durchläufe Lücken, steht die Änderung selbst in großer Schrift. Darunter stehen der Score vorher und nachher und die Zahl der Fragen, auf denen beide beruhen, etwa **bei den 5 Fragen, die in beiden Durchläufen auf dieselbe Weise bewertet sind**. Wurde jede Frage mehrmals gestellt, zählt die Zeile die Versuche. Antworten, die nur in einem Durchlauf bewertet sind, werden nicht berücksichtigt. Hat jeder Durchlauf für sich einen anderen Score, steht dieser unter **Alle bewerteten Antworten:**. Maßgeblich für den Vergleich ist das erste Paar.

Eine Antwort, die nach einer anderen Methode bewertet wurde als vorher, zum Beispiel von einer Person statt von der automatischen Prüfung, wird ebenfalls nicht berücksichtigt.

Bei einem kleinen Benchmark ändert sich der Score in großen Schritten. Bei sechs wiederholten Fragen macht eine verlorene Frage etwa 17 Prozentpunkte aus. Lesen Sie [Aussagekraft des Vergleichs](#interpreting-score-changes), bevor Sie sich auf einen Unterschied verlassen.

Im Terminal geben `modelshot inspect SNAPSHOT` und `modelshot compare BASELINE LATEST` ihn aus, jeweils mit der Zahl der bewerteten Antworten.

### Score für neue Fragen

Der durchschnittliche Score der Fragen, die für jeden Durchlauf neu erzeugt oder ausgewählt werden. Er zeigt, ob ein Ergebnis auch für Fragen gilt, die im früheren Snapshot nicht vorkamen.

Neue Fragen folgen denselben Mustern wie die wiederholten, mit anderen Zahlen und Wörtern. In einem Benchmark aus einer Datei sind es andere Varianten seiner Fragen. Berechnung und Anzeige entsprechen dem [Score für wiederholte Fragen](#replay-score), auch wenn Antworten fehlen.

Lesen Sie beide Scores zusammen. Sinken beide, ist der Rückgang nicht auf die wiederholten Fragen beschränkt. Sinkt nur einer, kann die Ursache in einigen bestimmten Fragen liegen. Lesen Sie dann zuerst diese Antworten.

Die neuen Fragen zweier Durchläufe unterscheiden sich in der Regel, daher gibt es zu keiner Antwort ein Gegenstück. Ein Vergleich arbeitet stattdessen mit Gruppen aus derselben Kategorie, Fähigkeit und Stufe und gibt größeren Gruppen mehr Gewicht. Nicht berücksichtigt wird eine Gruppe, die auf einer Seite keine bewertete Antwort hat oder nach verschiedenen Methoden bewertet wurde. Fehlen Gruppen, steht dort **bei den Fähigkeiten, die in beiden Durchläufen auf dieselbe Weise bewertet sind**. Bleibt keine übrig, steht dort ein Strich mit **Keine Fähigkeit ist in beiden Durchläufen auf dieselbe Weise bewertet**.

Beachten Sie Folgendes:

- Für neue Fragen gibt es keinen exakten Test, und der Unsicherheitsbereich fehlt oft. Er braucht mindestens 12 bewertete Fragen auf jeder Seite und zwei in jeder Gruppe. **Schnell** hat nie so viele, und **Normal** nur mit einer festen [Stufe](#difficulty). Mit einer bewerteten [Zusatzaufgabe](#extra-tasks) entfällt der Bereich bei jedem Umfang, weil sie allein eine Gruppe bildet.
- Kommen in beiden Snapshots zufällig einige gleiche neue Fragen vor, beschreiben die Werte nur diese Durchläufe.
- Ein Benchmark mit festen Fragen hat keine neuen Fragen, deshalb fehlt dieser Score.

Ohne Zusatzaufgaben hat **Schnell** 6 neue Fragen, **Normal** 25 und **Gründlich** 50. Siehe [Umfang des Benchmarks](#benchmark-size).

Im Terminal steht er unter dem Score für wiederholte Fragen. `modelshot compare BASELINE LATEST --fresh` zeigt auch die neuen Antworten.

### Anteil bewerteter Antworten

Der Anteil der geplanten Antworten, die eine Bewertung haben. Fehlende und nicht bewertete Antworten fließen nicht in den Score ein. Ein hoher Score bei einem geringen Anteil kann deshalb irreführend sein.

Der Text neben jedem Score lautet so:

| Text | Bedeutung |
| --- | --- |
| **25/25 bewertet** | Jede geplante Antwort hat eine Bewertung. |
| **4/6 bewertet** in großer Schrift | Zwei von sechs haben keine Bewertung. Der Score der anderen vier steht darunter. |
| **6/6 in jedem Durchlauf bewertet** | In einem Vergleich: Beide Durchläufe sind vollständig. |
| **Vorher 6/6 bewertet, nachher 4/6** | In einem Vergleich: Im aktuellen Snapshot fehlen zwei Bewertungen. |

Gezählt werden Antworten. Eine Frage mit drei Versuchen zählt dreimal. Ein Warnzeichen und gelber Text zeigen, dass mindestens eine Bewertung fehlt, und der Snapshot trägt die Kennzeichnung **Unvollständig**.

Ein Beispiel: 12 Antworten waren geplant, 8 sind richtig, und 4 sind nie eingetroffen. Der Score der bewerteten Antworten ist 100 %. Mit allen 12 Antworten hätte er zwischen 67 % und 100 % liegen können.

Eine fehlende Bewertung hat einen von drei Gründen:

- Die Antwort ist nicht oder nicht vollständig eingetroffen. Siehe [Status der Antworten](#response-statuses).
- Sie ist eine Freitextantwort, die noch niemand beurteilt hat. Siehe [Antwort beurteilen](#review-an-answer).
- Sie ist ein Programm, das nicht ausgeführt wurde oder zu lange lief. Siehe [Codeausführung](#code-execution).

Fehlende Antworten werden später nicht noch einmal angefordert. Beheben Sie die Ursache und erstellen Sie einen neuen Snapshot. Unvollständige Snapshots erscheinen nicht im [Score-Verlauf](#score-history).

Im Terminal steht neben jedem Score die Zahl der bewerteten und der geplanten Antworten. `modelshot inspect SNAPSHOT --only ungraded --list` nennt die Antworten ohne Bewertung.

### Richtige Antworten im falschen Format

Die Zahl der Antworten mit richtigem Inhalt, die nur wegen ihres Formats Punkte verloren haben, zum Beispiel eine Zahl in Fettschrift, wenn die Frage nur die Zahl verlangt. Der Score ändert sich nicht.

Modelshot prüft jede Antwort, die bei **Exakter Text** oder **JSON-Felder** Punkte verloren hat, ein zweites Mal. Es findet die endgültige Antwort in Fettschrift, in einem Codeblock, nach **The answer is** oder in der letzten Zeile einer Erklärung, ohne die erwartete Antwort zu verwenden. Erst danach vergleicht es beide.

| Zeile unter dem Score | Bedeutung |
| --- | --- |
| **Richtige Antworten im falschen Format: 3** | In drei Fällen ist die endgültige Antwort die erwartete. In der Karte und in der Liste sind sie mit **Nur Formatfehler** gekennzeichnet. |
| **Unklare Antworten: 1** | In einem Fall lässt sich die endgültige Antwort nicht sicher bestimmen, etwa bei **42 or 43**, **not 42**, **42 milliseconds** oder **I do not know**, oder am Ende steht ein anderer Wert als am Anfang. Sie zählt nie als richtig. In der Liste steht **Unklar**. |

Eine Zeile erscheint nur, wenn es etwas zu zählen gibt. Eine [kurze Antwort](#grading) wird nicht noch einmal geprüft, denn ihre Form kostet keine Punkte.

In einem Vergleich zeigt jede Zeile die Zahlen beider Durchläufe. Sinkt der Score, während die erste Zahl steigt, kann der Punktverlust am Format und nicht am Inhalt liegen. Lesen Sie diese Antworten, bevor Sie Schlüsse ziehen.

Unklare Antworten werden nur im mitgelieferten Benchmark und bei **JSON-Felder** gezählt. Dort nennen alle anderen Antworten, die Punkte verloren haben, ein anderes Ergebnis. In einem Benchmark aus einer Datei weiß Modelshot nicht, welches Format ein exakter Text hat. Eine Antwort, die dort nicht gezählt wird, kann falsch oder unklar sein.

Im Terminal zeigt `modelshot inspect SNAPSHOT` beide Zahlen neben den Scores, zum Beispiel **25/25 graded, 3 format-only misses, 1 unclear**, für den ganzen Durchlauf und für jede Kategorie. `--skills` zeigt sie für jede Fähigkeit und `modelshot compare BASELINE LATEST` für beide Durchläufe.

### Aussagekraft des Vergleichs

Zeigt einen exakten Test und ein 95-%-Intervall für die wiederholten Fragen. Ein kleiner p-Wert zeigt, dass die Aufteilung durch Zufall unwahrscheinlich ist, nicht, dass sich das Modell geändert hat.

Modelle können bei identischen Einstellungen unterschiedlich antworten. Der Abschnitt **Exakter Test** steht bei den Scores eines Vergleichs und berücksichtigt nur die wiederholten Fragen.

Der exakte Test ist der McNemar-Test. Er zählt die Antworten, die zwischen voller Punktzahl und weniger gewechselt haben, und berechnet p: die Wahrscheinlichkeit einer mindestens so ungleichen Aufteilung, in der einen oder der anderen Richtung, wenn Gewinne und Verluste gleich wahrscheinlich wären. Bei neun verlorenen und keiner gewonnenen ist p gleich 0,0039, und die Aufteilung tritt allein durch Zufall in **0,39 % der Fälle auf (p = 0,0039).** Bei zwei verlorenen und keiner gewonnenen ist p gleich 0,5. Der Punkt auf der Skala markiert p.

| Ergebnis | Bedeutung |
| --- | --- |
| **Unwahrscheinlich, falls sich nichts geändert hat** | p beträgt 5 % oder weniger und liegt links von der gestrichelten **5-%-Schwelle**. |
| **Nicht eindeutig** | Zufällige Schwankungen lassen sich nicht ausschließen. |
| **Nichts zu testen** | Keine Antwort hat zwischen voller Punktzahl und weniger gewechselt. |
| **Kein exakter Test** | Die Fragen wurden jeweils mehrmals gestellt, keine wurde in beiden Durchläufen auf dieselbe Weise bewertet, oder beide Snapshots enthalten dieselben Antworten. |

Die kleinsten Aufteilungen unter der Schwelle sind 6 zu 0, 8 zu 1 und 10 zu 2. Bei sechs wiederholten Fragen müssen also alle sechs in dieselbe Richtung wechseln. Verwenden Sie **Normal** oder **Gründlich**, um kleinere Änderungen zu erkennen.

**Exploratives 95-%-Intervall** schätzt, wie stark die durchschnittliche Änderung von den ausgewählten Fragen abhängt. Es ist ein Bootstrap-Intervall aus 4.000 Stichproben der verglichenen Fragen. Liegt es ganz unter null, zeigen fast alle Stichproben einen Rückgang. Schließt es die Null ein, ist die Richtung unsicher. **Kein 95-%-Intervall** nennt den Grund: weniger als 12 verglichene Fragen oder zu geringe Schwankungen der Änderungen.

**Unwahrscheinlich, falls sich nichts geändert hat** bedeutet nicht:

- Dass das Modell geändert wurde. Auch Einstellungen, die Auslastung des Anbieters oder die Weiterleitung von Anfragen können Antworten beeinflussen.
- Dass p die Wahrscheinlichkeit ist, dass sich nichts geändert hat.
- Dass die Änderung groß oder dauerhaft ist.

**Nicht eindeutig** bedeutet nicht, dass sich nichts geändert hat. Der Benchmark ist möglicherweise zu klein, um die Änderung zu erkennen.

Fragen derselben Art können gemeinsam fehlschlagen, sodass der Test die Aussagekraft überschätzen kann. Bei wiederholten Vergleichen fällt bis zu einer von 20 unter die Schwelle, auch wenn sich nichts geändert hat.

Der Test ignoriert Änderungen zwischen Teilpunktzahlen, etwa von 75 % auf 50 %. Das Intervall berücksichtigt sie, daher können sich beide widersprechen.

Im Terminal gibt `modelshot compare BASELINE LATEST` dasselbe Ergebnis mit p und den zugrunde liegenden Zahlen aus.

### Antwortraster

Zeigt jede Antwort als Symbol, nach Kategorien gruppiert. Wählen Sie ein Symbol aus, um die Antwort zu öffnen.

Der Bereich heißt **Alle Antworten**. Jede Zeile ist eine Kategorie, und die Spalten sind **Wiederholte Fragen** und **Neue Fragen**. Vor den Symbolen steht der Score, in einem Vergleich der frühere und der spätere. Dort weicht ein ausgefülltes Symbol von der Vergleichsbasis ab.

| Symbol | Aussehen | Bedeutung |
| --- | --- | --- |
| **Score gesunken** | Voll rot, Pfeil nach unten | Weniger Punkte als in der Vergleichsbasis. |
| **Score gestiegen** | Voll grün, Pfeil nach oben | Mehr Punkte als in der Vergleichsbasis. |
| **Nicht mehr bewertet** | Voll gelb, Strich | In der Vergleichsbasis bewertet, jetzt nicht. |
| **Jetzt bewertet** | Voll grau, Plus | In der Vergleichsbasis nicht bewertet, jetzt bewertet. |
| **Bewertungsart geändert** | Voll grau, zwei Pfeile | In beiden Durchläufen bewertet, aber mit einer anderen Bewertungsart, zum Beispiel vorher durch eine Regel und jetzt durch eine Person. Die beiden Scores werden nicht verglichen. |
| **Volle Punktzahl** | Blassgrün, Häkchen | Alle Punkte. |
| **Nicht alle Punkte** | Blassrot, Kreuz | Mindestens ein Punkt verloren. |
| **Nur Formatfehler** | Roter Umriss, Textzeilen | Richtiger Inhalt im falschen Format. Die Antwort verliert trotzdem Punkte. |
| **Nicht bewertet** | Gestrichelter gelber Umriss, Strich | Kein Score. Die Antwort zählt nicht als falsch. Eine Freitextantwort, die auf Ihr [Urteil](#review-an-answer) wartet, sieht ebenso aus, auch wenn sie in der Vergleichsbasis bewertet war. |
| **Score unverändert** | Grau, Gleichheitszeichen | Steht neben einem Score, nie im Raster. |

Bei vielen Antworten werden die Symbole kleiner und einfacher. Ein Dreieck mit der Spitze nach unten steht dann für einen gesunkenen Score, eines mit der Spitze nach oben für einen gestiegenen. Ein gefüllter Kreis ist nicht mehr bewertet, ein Ring ist jetzt bewertet, und eine Raute ist auf andere Weise bewertet. Ein blasses Quadrat hat die volle Punktzahl, eines mit Umriss nicht alle Punkte. Ein Umriss mit einer Linie darin ist ein reiner Formatfehler, ein gestrichelter Umriss ist nicht bewertet.

Die Zeile über dem Raster erklärt die vorkommenden Symbole und zählt sie, zum Beispiel **2 mit niedrigerem Score** oder **2 nicht mehr bewertet**. Ein reiner Formatfehler heißt dort **nur im Format falsch**, eine andere Bewertungsart **auf andere Weise bewertet**.

Zeigen Sie mit der Maus auf ein Symbol, um die ID der Frage, die Fähigkeit und den Score zu sehen. Wählen Sie es, um die Antwort zu lesen. Mit der Tastatur drücken Sie Tab, bis ein Symbol im Raster umrandet ist, bewegen sich mit den Pfeiltasten und drücken die Eingabetaste.

In einem Vergleich:

- Eine Antwort auf eine wiederholte Frage mit unverändertem Score hat ein blasses Symbol oder eines mit Umriss, das diesen Score zeigt.
- Die Spalte für neue Fragen trägt den Hinweis **aktueller Snapshot** und zeigt nur diesen. Ein Symbol für eine neue Frage öffnet sich unter **Dieser Snapshot**, weil es dazu keine frühere Antwort gibt.
- Das Raster zählt Antworten, die erste Zeile der Seite dagegen Fragen. Die Zahlen weichen voneinander ab, wenn Fragen mehrere Versuche haben oder eine Antwort nach einer anderen Methode bewertet wurde als vorher.

Im Terminal gibt `modelshot inspect SNAPSHOT --list` für jede Antwort eine Zeile aus.

### Einschränkungen

Listet die Einschränkungen des aktuellen Vergleichs auf. Ein niedrigerer Score kann mehrere Ursachen haben und zeigt nicht, dass sich das Modell geändert hat.

Die Liste steht neben dem Antwortraster, in einem schmalen Fenster darunter. Sie enthält, was in diesen beiden Dateien festgestellt wurde, etwa simulierte Daten, ausgeschlossene Antworten oder neue Fragen, die in beiden Durchläufen vorkommen. [Grenzen eines Vergleichs](#limits-of-a-comparison) erklärt jede Zeile.

Eine Einschränkung gilt immer: **Ein einzelner Vergleich kann keine dauerhafte Änderung eines Modells belegen. Testen Sie es erneut, um zu sehen, ob das Ergebnis bestehen bleibt.**

Weichen Einstellungen voneinander ab, enthält die Liste eine Zeile wie **2 Einstellungen unterscheiden sich zwischen den beiden Durchläufen.** Wählen Sie **Einstellungen ansehen**, um sie im Tab **Analyse** unter **Abweichende Einstellungen** zu öffnen.

So untersuchen Sie einen niedrigeren Score:

1. Prüfen Sie den [Anteil bewerteter Antworten](#graded-coverage). Fehlende Antworten können einen Score verändern.
2. Prüfen Sie die abweichenden Einstellungen. Ein niedrigeres Ausgabelimit kann Antworten abschneiden.
3. Lesen Sie die geänderten Antworten. Ein Formatfehler ist nicht dasselbe wie eine falsche Antwort.
4. Prüfen Sie den [exakten Test](#interpreting-score-changes).
5. Prüfen Sie, ob sich der [Score für neue Fragen](#fresh-score) in dieselbe Richtung geändert hat.
6. Testen Sie das Modell zu einem anderen Zeitpunkt erneut.

Geben Sie die Beobachtung an, nicht eine Ursache. „Bei neun von 25 wiederholten Fragen war der Score an diesem Datum mit diesen Einstellungen niedriger“ wird durch die Dateien gestützt. „Das Modell ist schlechter geworden“ nicht.

Im Terminal gibt `modelshot compare BASELINE LATEST` dieselben Warnungen aus.

### Antworten

Listet die Antworten neben der ausgewählten auf. Mit den Filtern, der Suche und den Pfeiltasten wechseln Sie zwischen den Antworten.

Die Filter stehen unter dem Suchfeld, jeder mit der Zahl seiner Antworten:

| Filter | Zeigt |
| --- | --- |
| **Geändert** | Nur in einem Vergleich: ein anderer Score, eine hinzugekommene oder entfallene Bewertung oder eine andere Bewertungsart. |
| **Nicht alle Punkte** | Antworten, die mindestens einen Punkt verloren haben. |
| **Nicht bewertet** | Antworten ohne Score. |
| **Alle** | Jede Antwort. |

**Nicht alle Punkte** und **Nicht bewertet** erscheinen nur, wenn es solche Antworten gibt. Anfangs gilt der erste Filter dieser Tabelle, zu dem es Antworten gibt. Eine andere Wahl bleibt, bis Sie einen anderen Snapshot öffnen.

Ein Vergleich listet nur Antworten auf wiederholte Fragen auf, weil sich die neuen Fragen zwischen den Durchläufen unterscheiden. Um die Antworten auf neue Fragen zu lesen, wählen Sie **Dieser Snapshot**.

**Antworten durchsuchen** berücksichtigt IDs, Kategorien und Fähigkeiten der Fragen, nicht den Text einer Antwort. Bei Ihrem eigenen Benchmark findet die Suche auch die ersten Wörter einer Frage, die in der Liste als Name dienen. Ihre Eingabe bleibt, bis Sie sie löschen, einen anderen Snapshot öffnen oder auf der **Übersicht** eine Antwort wählen. Fehlt eine erwartete Antwort in der Liste, prüfen Sie zuerst dieses Feld. Passt nichts, erscheint **Keine passenden Antworten**, und Sie können **Suche löschen** wählen. Verbirgt nur der Filter passende Antworten, erscheint **Keine passenden Antworten in diesem Filter**, und Sie können **In allen Antworten suchen** wählen.

Jede Zeile zeigt das Symbol, die Fähigkeit, den Score oder **Unbewertet** und die ID der Frage. Wurden Fragen mehrmals gestellt, folgt auf die ID der Versuch, etwa **Versuch 2** oder in einer schmalen Liste **2/3**. Ein kleiner Hinweis nennt Besonderheiten: den alten Score, etwa **vorher 100,0 %**, **Nicht mehr bewertet**, **Jetzt bewertet**, **Bewertungsart geändert**, **Nur Formatfehler**, **Unklar**, **Zu beurteilen**, **Nicht bewertet** oder einen [Status](#response-statuses). **Zu beurteilen** kennzeichnet eine Freitextantwort, die auf Ihre [Beurteilung](#review-an-answer) wartet.

So bewegen Sie sich durch die Liste:

- Drücken Sie die Pfeiltaste nach unten oder J für die nächste Antwort und die Pfeiltaste nach oben oder K für die vorherige. Während Sie im Suchfeld tippen, funktionieren dafür nur die Pfeiltasten.
- Oder verwenden Sie die beiden Pfeilschaltflächen über der Antwort, **Nächste Antwort** und **Vorherige Antwort**. **3 von 12** daneben ist Ihre Position in der Liste.

Ziehen Sie die Linie zwischen der Liste und der Antwort, um einer Seite mehr Platz zu geben. Modelshot merkt sich die Breite. Ein Doppelklick auf die Linie stellt die ursprüngliche wieder her. Mit der Tastatur drücken Sie Tab, bis die Linie markiert ist, und dann die Pfeiltaste nach links oder rechts.

Im Terminal listet `modelshot inspect SNAPSHOT --list` sie auf, mit `--only below` oder `--only ungraded` nur einen Teil davon. `modelshot compare BASELINE LATEST --only changed` zeigt die geänderten.

### Eine Antwort im Einzelnen

Zeigt die Frage, die erwartete Antwort, die Antwort des Modells und den Grund für jeden verlorenen Punkt.

Die ersten Zeilen nennen die Fähigkeit, die Kategorie, die ID der Frage und, wenn es mehrere gibt, den Versuch. Darunter stehen:

- **Frage** ist der Text, der dem Modell gestellt wurde.
- **Erwartete Antwort** ist die bekannte richtige Antwort. Das Modell hat sie nie erhalten. Grauer Text darunter erklärt sie.
- **Antwort des Modells** ist genau das, was gespeichert wurde. Zeichen, die das Modell für Fettdruck, Überschriften oder Code verwendet hat, erscheinen als einfache Zeichen und werden nicht formatiert. Eine lange Zeile wird umbrochen, wenn das Fenster zu schmal ist. **Leerer Text** heißt, dass die Antwort kein einziges Zeichen enthielt.
- **Warum dieser Score** listet jede Regel mit ihren Punkten auf, etwa **1/1 Exakte Antwort**. Bei einem verlorenen Punkt steht dort auch, was erwartet und was gefunden wurde.

Sie können jeden Teil dieser Texte markieren, und eine Schaltfläche an jedem Text kopiert ihn vollständig. Ein Text mit mehr als 24 Zeilen oder etwa 3.200 Zeichen wird gekürzt, bis Sie **Alle 40 Zeilen anzeigen** oder **Ganzen Text anzeigen** wählen. **Weniger anzeigen** klappt ihn wieder ein.

Neben **Warum dieser Score** steht, wer bewertet hat: **Automatisch bewertet**, **Menschliche Beurteilung** oder **KI-Beurteilung**. Siehe [Bewertung](#grading).

In einem Vergleich stehen **Vorher** und **Nachher** mit ihren Scores nebeneinander, bei wenig Platz untereinander. Abweichende Zeilen sind getönt und haben links einen Balken, abweichende Wörter sind stärker getönt. Die Tönung hat keinen Einfluss auf den Score. Gibt es keine Abweichung, erscheint **Beide Antworten sind Zeichen für Zeichen identisch.** Für eine nicht sichtbare Änderung gibt es eine eigene Zeile: **Die Wörter sind identisch. Nur Zeilenumbrüche unterscheiden sich, etwa einer am Ende.**

Ist nichts eingetroffen, stehen dort **Keine Antwort** und der [Status](#response-statuses). Eine abgeschnittene oder nicht bestätigte Antwort wird angezeigt, aber **Kein Score** zeigt, dass sie nicht berücksichtigt wird. Bei einer vollständigen Antwort nennt **Kein Score** einen dieser Gründe:

| Meldung | Bedeutung |
| --- | --- |
| **Wartet auf eine Beurteilung nach Kriterien durch eine Person oder eine KI.** | Eine Freitextantwort braucht eine [Beurteilung](#review-an-answer). |
| **Das Ausführen von Code war für diesen Durchlauf nicht erlaubt, deshalb wurde dieses Programm gespeichert und nicht ausgeführt.** | Das Häkchen für die [Codeausführung](#code-execution) war nicht gesetzt. |
| **Die Sandbox war nicht verfügbar oder ist fehlgeschlagen, deshalb hat dieses Programm keinen Score. Die Diagnose nennt den Grund.** | Die geschützte Umgebung für Programme, die Docker erfordert, war nicht bereit oder ist fehlgeschlagen. Siehe [Codeausführung](#code-execution). |
| **Das Zeitlimit der Sandbox wurde überschritten. Kein Score für die Richtigkeit.** | Das Programm hat zu lange gebraucht. |

Einige Teile sind eingeklappt. Wählen Sie eine Zeile, um sie zu öffnen:

- **Bei 28 weiteren Kriterien gingen Punkte verloren** und **3 Kriterien mit voller Punktzahl** verkürzen eine lange Liste von Regeln.
- **Metadaten der Antwort** enthält den Status, den gemeldeten Modellnamen mit Version und Anfragenummer, die Zeit in Millisekunden, die Token, frühere fehlgeschlagene Anfragen und gemeldete Kosten. Token sind die Textstücke, die Anbieter zählen. **unbekannt** heißt, dass der Anbieter dazu nichts gemeldet hat.
- **Tests und Diagnose** enthält die Testfälle eines Programms. Darüber steht der einfachste fehlgeschlagene Fall, als **Kleinster gefundener Fehler, zählt für den Score** oder **Kleinster gefundener Fehler, nur zur Diagnose**. Diagnosefälle sind zusätzliche Tests, die den Score nie ändern.
- **Original und Verlauf der Beurteilungen** enthält jede frühere Bewertung.
- **Unbrauchbare Antworten des Judge-Modells (Bewertung unverändert)** enthält Antworten für eine [KI-Beurteilung](#ai-judge), die nicht verwendet werden konnten.

Eine vollständige Antwort, die auf eine Bewertung wartet, hat die Schaltfläche **Antwort beurteilen**. Unter **Dieser Snapshot** hat auch eine bewertete Antwort **Antwort beurteilen**. Siehe [Antwort beurteilen](#review-an-answer).

Im Terminal zeigt `modelshot inspect SNAPSHOT --task ID` sie an. `--text` gibt die Frage und die Antworten in ihrer ursprünglichen Form aus, `--field answer` nur einen dieser Texte.

### Status der Antworten

Das Ergebnis jeder Anfrage und der Grund, warum eine Antwort möglicherweise keine Bewertung hat. Fehlgeschlagene Anfragen werden nie als falsche Antworten bewertet.

| Status | Was geschehen ist | Was Sie tun können |
| --- | --- | --- |
| **Vollständig** | Die Antwort ist vollständig eingetroffen. | Nichts. Hat sie keine Bewertung, siehe [Eine Antwort im Einzelnen](#evidence-for-one-answer). |
| **Fehlt** | Der Antwortbogen enthielt hier keine Antwort. | Ergänzen Sie sie und importieren Sie erneut. Siehe [Manueller Import](#manual-import). |
| **Zeitüberschreitung** | Die Antwort hat zu lange gedauert. | Erhöhen Sie das [Zeitlimit](#timeout). |
| **Ratenlimit** | Sie haben mehr Anfragen gesendet, als der Anbieter erlaubt. | Warten Sie, oder erhöhen Sie die Zahl der [Retries](#retries). |
| **Übertragungsfehler** | Die Anfrage ist unterwegs fehlgeschlagen. | Prüfen Sie das Netzwerk oder Ihren lokalen Server. |
| **Fehler beim Anbieter** | Der Anbieter hat einen Fehler gemeldet. | Lesen Sie den Code, etwa `HTTP 500`, unter **Metadaten der Antwort**. |
| **Antwort verweigert** | Der Anbieter hat eine Verweigerung oder einen Filter gemeldet. | Lesen Sie den Text, falls vorhanden. |
| **Abgeschnitten** | Abgeschnitten am Ausgabelimit oder an der Größe, die das Modell verarbeiten kann. | Erhöhen Sie [Max. Ausgabe-Token](#output-token-cap). Kamen weniger Token als dieser Wert zurück, braucht das Modell einen längeren Kontext. |
| **Eigenes Limit erreicht** | Nicht gesendet. Der Durchlauf hat ein von Ihnen festgelegtes Limit erreicht. | Erhöhen Sie [Max. Anfragen](#max-requests) oder den [Kostenstopp](#stop-after-reported-usd). |
| **Abgebrochen** | Der Durchlauf wurde vor dieser Frage gestoppt. | Lassen Sie den nächsten Durchlauf bis zum Ende laufen. |
| **Unterbrochen** | Der Durchlauf endete, bevor die Antwort gespeichert war. | Starten Sie ihn erneut. |
| **Nicht gesendet** | Der Durchlauf wurde nach früheren Fehlern gestoppt. | Suchen Sie die Ursache in den fehlgeschlagenen Antworten davor. |
| **Verworfen** | Die Antwort enthielt Ihren API-Schlüssel und wurde nicht aufbewahrt. | Prüfen Sie den Server und den System-Prompt. Erwägen Sie einen neuen Schlüssel. |
| **Nicht bestätigt** | Ein lokaler Server hat nicht gemeldet, dass die Antwort vollständig war. | Lesen Sie den Text. Er bleibt erhalten, wird aber nicht bewertet. |
| **Ungültige Antwort** | Die Antwort enthielt keinen verwendbaren Text oder war länger als 32 KiB, etwa 32.000 Zeichen. Oder ein Cloud-Anbieter hat sie auf eine Weise beendet, die Modelshot nicht kennt. | Lesen Sie den Text, falls vorhanden. Prüfen Sie die [Adresse](#server-address) eines lokalen Servers. |

Ein Kostenstopp beendet den Durchlauf auch nach einer Anfrage, deren Kosten nicht gemeldet oder über ein verknüpftes Konto abgerechnet wurden. Ein höherer Betrag hilft dann nicht. Die Meldung am Ende des Durchlaufs nennt, welcher der beiden Fälle vorlag. Ein verknüpftes Konto ist ein eigener Schlüssel, den Sie auf der Website von OpenRouter eingegeben haben.

Die einzelne Antwort, **Metadaten der Antwort** und die [Snapshot-Datei](#record) verwenden für vier dieser Status einen längeren Namen: **Wegen Anfragelimit oder Kostenstopp übersprungen**, **Nach früheren Fehlern nicht gesendet**, **Zugangsdaten in der Antwort blockiert (Antwort verworfen)** und **Unbekannter Abschlussgrund (Vollständigkeit nicht bestätigt)**.

Der Durchlauf stoppt nach einem abgelehnten Schlüssel, einer verworfenen Antwort oder drei gleichen Fehlern in Folge. Als solche Fehler zählen nur **Zeitüberschreitung**, **Ratenlimit**, **Übertragungsfehler** und **Fehler beim Anbieter**. Nach **Ungültige Antwort**, **Abgeschnitten** oder **Antwort verweigert** folgt die nächste Frage. Sobald eine Antwort eingegangen ist, geht es auch nach einer Frage weiter, die nicht in den Kontext des Modells passt oder für die der Arbeitsspeicher des Computers nicht reicht. Der Durchlauf stoppt auch, wenn der Anbieter eine Wartezeit von mehr als 30 Sekunden verlangt oder eine, die Ihr Zeitlimit überschreitet. Die restlichen Fragen erhalten **Nicht gesendet**, auch wenn ein Ratenlimit die Ursache war.

> Eine fehlgeschlagene Anfrage wurde möglicherweise trotzdem in Rechnung gestellt. Das gilt vor allem für **Zeitüberschreitung** und **Unterbrochen**.

Ein Status in einer gespeicherten Datei lässt sich nicht ändern. Beheben Sie die Ursache und testen Sie das Modell dann erneut, oder erstellen Sie einen neuen Snapshot. [Anfragen schlagen fehl](#requests-fail) beschreibt die Ursachen im Einzelnen.

Im Terminal zeigt `modelshot inspect SNAPSHOT --only ungraded` den Status jeder Antwort ohne Bewertung und den Grund, den der Anbieter genannt hat.

### Bewertung

Feste Regeln bewerten die meisten Antworten, daher erhält dieselbe Antwort immer denselben Score. Freitextantworten beurteilt eine Person oder ein Judge-Modell.

Für jede Frage gilt eine dieser Regeln:

| Regel | Punkte | Voraussetzung |
| --- | --- | --- |
| **Exakter Text** | 1 | Dieselben Zeichen wie in der erwarteten Antwort. Ein zusätzliches Leerzeichen oder Wort kostet den Punkt. |
| **JSON-Felder** | 1 für das Format, 1 pro Feld | Genau die verlangten Felder, jedes mit dem richtigen Wert. |
| **Kurze Antwort** | 1 | Die endgültige Antwort des Modells ist richtig, wie in „The answer is: 42“. Ohne solche Wörter muss die Antwort allein in der ersten oder der letzten Zeile stehen, oder in einem Satz, der die Frage wiederholt. Groß- und Kleinschreibung und das Format einer Zahl spielen keine Rolle. Eine Einheit, die in der Frage steht, darf fehlen, und eine Option zählt mit ihrem Buchstaben oder ihrem Text. |
| **Freitextantwort** | 1 pro Kriterium | Eine Person oder ein Judge-Modell gibt an, dass es erfüllt ist. |
| **Rust-Programm** | 31 | Das Programm läuft, und jeder von 30 Testfällen stimmt. |

JSON ist ein strenges Format für benannte Werte, etwa `{"total": 7}`. Einige Benchmarks im Marketplace verwenden **Kurze Antwort**, und auch [Ihre eigenen Fragen](#grading-method) können das. Rust ist eine Programmiersprache. Ein Programm, das sich nicht kompilieren lässt oder mit einem Fehler abbricht, erhält keine Punkte. Ein Programm, das nicht ausgeführt wurde, hat keine Bewertung.

**Kurze Antwort (BBEH v1)** ist die erste Fassung dieser Regel. Das [öffentliche Beispiel](#public-example) und frühere Versionen geteilter Benchmarks behalten sie, damit ihre Scores vergleichbar bleiben. Sie liest, was auf `The answer is` oder `The final answer is` folgt, mit oder ohne Doppelpunkt und in genau dieser Schreibweise, oder sonst eine erste Zeile, die nur die Antwort enthält. `Answer: 42` und `**The answer is:** 42` erhalten dort keinen Punkt, und `1,000` ist nicht dasselbe wie `1000`.

**Kein Score** an der Stelle der Punkte heißt, dass es nichts zu bewerten gab oder dass die Antwort noch nicht beurteilt wurde. Sie fließt dann nicht in den Durchschnitt ein. Siehe [Anteil bewerteter Antworten](#graded-coverage).

Im mitgelieferten Benchmark verwenden die Fragen zu JSON und zu Richtlinien **JSON-Felder**, die anderen **Exakter Text**. Die [Zusatzaufgaben](#extra-tasks) ergänzen eine Codereparatur mit JSON-Feldern, eine Freitextantwort und ein Rust-Programm. Der Score einer Antwort ist die Zahl ihrer Punkte geteilt durch die Zahl der möglichen Punkte.

Eine Antwort kann den richtigen Inhalt haben und trotzdem Punkte für ihr Format verlieren, zum Beispiel eine richtige Zahl zwischen Codezeichen. Die Punkte bleiben verloren, weil die Frage dieses Format verlangt hat. Bei **Exakter Text** und **JSON-Felder** trennt eine Zeile unter **Warum dieser Score** beides, etwa **Inhalt stimmt · Format stimmt nicht**, und nennt den Grund:

- **stimmt** oder **stimmt nicht** nach **Inhalt** gibt an, ob der Inhalt richtig war.
- Nach **Format** geben dieselben Wörter an, ob das Format richtig war.
- **unklar** heißt, dass die Antwort kein eindeutiges Ergebnis nennt.
- **nicht prüfbar** heißt, dass diese Prüfung es nicht feststellen konnte.

**Gelesen als** zitiert die endgültige Antwort, die gefunden wurde, wenn der Text noch mehr enthält. Ist der Inhalt richtig, wird die Antwort mit **Nur Formatfehler** gekennzeichnet und [neben dem Score gezählt](#right-answers-in-the-wrong-format).

Eine [Beurteilung](#review-an-answer) ersetzt die automatische Bewertung. Das Original bleibt in der Datei.

Im Terminal zeigt `modelshot inspect SNAPSHOT --task ID` jede Regel und ihre Punkte.

### Antwort beurteilen

Hält Ihr eigenes Urteil über eine Antwort fest. Verwenden Sie es für Freitextantworten, die keinen automatischen Score haben, oder um eine automatische Bewertung zu ersetzen.

1. Öffnen Sie den Snapshot, wählen Sie **Dieser Snapshot**, dann **Antworten** und dort die Antwort. In einem Vergleich können Sie ebenfalls eine wartende Antwort beurteilen. Beim Speichern verlassen Sie dann den Vergleich, und der neue Snapshot öffnet sich.
2. Wählen Sie **Antwort beurteilen**, wenn sie auf eine Bewertung wartet. Hat sie bereits eine, heißt die Schaltfläche ebenfalls **Antwort beurteilen**. Nur Antworten mit dem Status **Vollständig** haben diese Schaltfläche. In einem breiten Fenster zeigt das Formular daneben die Antwort des Modells, die Frage und die erwartete Antwort.
3. Geben Sie unter **Beurteilt von** Ihren Namen oder Ihre Initialen ein.
4. Wählen Sie für jedes Kriterium **Nicht erfüllt** oder **Erfüllt**. Anfangs ist nichts ausgewählt.
5. Geben Sie im Feld **Begründung (erforderlich)** darunter den Grund an, zum Beispiel den Satz, der den Ausschlag gegeben hat.
6. Wählen Sie **Beurteilung speichern**.

Eine Freitextfrage hat eigene Kriterien, die je einen Punkt wert sind. Jede andere Frage hat nur eines: **Erfüllt die Antwort alles, was die Frage verlangt, auch das geforderte Antwortformat?** Ihr Urteil ergibt dann die volle Punktzahl oder keine Punkte.

Beim Speichern entsteht ein neuer Snapshot, der sich öffnet. Dort steht **Beurteilung in einem neuen Snapshot gespeichert. Der frühere bleibt unverändert.** Die ursprüngliche Bewertung bleibt bei der Antwort unter **Original und Verlauf der Beurteilungen** erhalten. Die Liste behält ihren Filter und ihre Suche. Unter **Nicht bewertet** folgt die nächste wartende Antwort, sodass Sie eine nach der anderen beurteilen können. Aus jeder Beurteilung entsteht ein weiterer Snapshot, und der neueste enthält alle Ihre Beurteilungen.

Ihr Text geht nicht versehentlich verloren. Esc schließt das Formular nur, solange es leer ist. Danach bleibt es offen und zeigt **Speichern Sie diese Beurteilung oder wählen Sie „Abbrechen“, um sie zu verwerfen.** **Abbrechen** schließt es und verwirft Ihren Text. Wenn Sie Modelshot schließen, fragt es zuerst nach.

> Ihr Name und Ihre Begründungen werden im Snapshot gespeichert und erscheinen in Berichten mit allen Inhalten.

Fehlt eine Angabe, nennt eine Meldung sie: **Geben Sie unter „Beurteilt von“ einen Namen ein (höchstens 256 Byte).**, **Geben Sie an, ob die Antwort Kriterium 1 erfüllt.** oder **Geben Sie für Kriterium 1 eine Begründung an (höchstens 2048 Byte).** Ein Byte entspricht etwa einem Zeichen. Ein Name oder eine Begründung, die wie ein API-Schlüssel aussieht, wird abgelehnt, weil der Text im Snapshot gespeichert würde.

Ein Vergleich ordnet einander nur Antworten zu, die nach derselben Methode bewertet wurden. Wenn Sie eine Antwort in einem Snapshot beurteilen, beurteilen Sie dieselbe Antwort auch im anderen. Snapshots mit einer Beurteilung erscheinen nicht im [Score-Verlauf](#score-history).

Im Terminal listet `modelshot review SNAPSHOT` die Antworten auf, die auf Sie warten, und `modelshot review SNAPSHOT --task ID` zeigt eine davon und wie Sie sie beurteilen.

### Snapshot-Datei

Metadaten des Snapshots: Modell, Datum, Zahl der Anfragen und bekannte Kosten.

| Zeile | Bedeutung |
| --- | --- |
| **Anbieter** | Der Dienst oder das Programm, das die Fragen erhalten hat. |
| **Erstellt** | Wann der Snapshot entstanden ist, in UTC. Nach einer Beurteilung oder Neubewertung ist es der Zeitpunkt dieses Schritts. |
| **Antworten** | Wie viele Antworten welchen [Status](#response-statuses) haben. |
| **Aufbau** | Die Zahl der wiederholten und neuen Fragen pro Stufe und die geplanten Antworten. |
| **Kosten** | Die Kosten, soweit sie gemeldet wurden. |
| **Abrechnung** | Was dieser Anbieter meldet und was nicht. |
| **Art** | Wie der Snapshot entstanden ist. |
| **Integrität** | Ob der Inhalt zu seiner Prüfsumme passt. |
| **Datei** | Wo die Datei liegt. |

**Aufbau** zeigt die Zahl der Fragen. In **6 wiederholt (2/2/2)** sind die drei Zahlen die Fragen der Stufen 1, 2 und 3. **keine neuen Fragen · feste Fragen** heißt, dass der Benchmark keine neuen Fragen hat.

Unter **Kosten** steht **Genaue Kosten nicht verfügbar**, wenn ein Cloud-Anbieter nichts gemeldet hat, und **Der lokale Server meldet keine Kosten** bei einem Server auf diesem Computer. Nur OpenRouter meldet, was eine Anfrage gekostet hat, zum Beispiel **0,0024 USD, von OpenRouter für 2 Antworten gemeldet**. Der Betrag kann eine Teilsumme sein. **Gesamtbetrag nicht verfügbar** heißt, dass zu einigen Versuchen keine Kosten gemeldet wurden oder dass ein verknüpftes Konto separat abrechnen kann. Bei einem simulierten Durchlauf steht dort **Keine. Simulierte Antworten werden nie in Rechnung gestellt.**

**Art** ist eine der folgenden:

- **Erster Durchlauf**: ein erster Snapshot, keine Wiederholung eines früheren.
- **Erneuter Test**: eine Wiederholung eines früheren Snapshots.
- **Beurteilung**: Mindestens eine Antwort wurde beurteilt, von einer Person oder einem Judge-Modell.
- **Neubewertung**: Die gespeicherten Antworten wurden noch einmal bewertet.
- **Fehlgeschlagene Beurteilung**: Eine KI-Beurteilung ergab kein brauchbares Urteil.
- **Wiederherstellung**: aus einem unterbrochenen Durchlauf gespeichert.
- **Beispiel**: von der ersten Version von Modelshot geschrieben.

**SHA-256 geprüft** heißt, dass der Inhalt zu der mit ihm gespeicherten Prüfsumme passt, die Datei also nicht versehentlich beschädigt oder geändert wurde. Es beweist nicht, wer die Datei geschrieben hat oder dass die Antworten echt sind. Wer eine Datei absichtlich ändert, kann eine neue Prüfsumme berechnen.

Der Tab **Übersicht** zeigt eine Kurzform unter **Dieser Durchlauf**, mit dem Namen unter **Benchmark** und der Zahl der **Fragen**. **Offline neu bewerten** unter der Liste prüft die Scores noch einmal. Siehe [Offline neu bewerten](#regrade-offline).

Im Terminal beginnt `modelshot inspect SNAPSHOT` mit diesen Angaben. `modelshot verify SNAPSHOT` prüft den Inhalt und die automatischen Bewertungen.

### Offline neu bewerten

Bewertet die gespeicherten Antworten noch einmal und vergleicht das Ergebnis mit den gespeicherten Scores. Es werden keine Anfragen gesendet.

Die Schaltfläche steht unter **Details**, unter der [Snapshot-Datei](#record). Normalerweise erscheint diese Meldung: **Die Offline-Neubewertung hat alle gespeicherten Scores bestätigt. Es gibt keine Änderungen zu speichern.** Jeder automatische Score ergibt sich dann aus der gespeicherten Antwort und den Regeln.

Ein neuer Snapshot wird nur gespeichert, wenn sich ein Score ändert. Das sollte nicht vorkommen, denn Modelshot führt dieselbe Prüfung bei jedem Öffnen einer Datei durch und lehnt eine Datei mit anderen Scores ab.

Eine Neubewertung führt nicht dazu, dass:

- das Modell erneut getestet wird
- ein gespeichertes Programm noch einmal ausgeführt wird. Verwendet wird die gespeicherte Ausgabe.
- eine [Beurteilung](#review-an-answer) geändert oder eine [KI-Beurteilung](#ai-judge) gestartet wird

Wie Sie eine fehlende Bewertung erhalten, steht unter [Status der Antworten](#response-statuses) und [Antwort beurteilen](#review-an-answer). Eine Neubewertung kann sie nicht liefern.

Der Befehl `modelshot regrade` bewirkt dasselbe. Er speichert eine neue Datei, wenn sich eine Bewertung geändert hat, mit `--out` immer. Siehe [Befehle zum Bewerten und Beurteilen](#grading-and-review-commands).

Im Terminal verwenden Sie `modelshot regrade SNAPSHOT`.

### KI-Beurteilung

Ein zweites Modell, das Freitextantworten beurteilt. Die App zeigt seine Urteile und deren Kosten, aber starten lässt sich eine KI-Beurteilung nur über die Befehlszeile.

Der Abschnitt erscheint unter **Details** nur, wenn ein Judge-Modell verwendet wurde. Er enthält diese Zeilen:

- **Judge-Modell** ist der Anbieter des Judge-Modells. Der Name des Modells steht bei der Antwort, unter **Original und Verlauf der Beurteilungen**.
- **Antworten** zählt seine Antworten und nennt, wie viele **ohne brauchbares Urteil** kamen.
- **Kosten** sind die gemeldeten Kosten, als Betrag mit **USD gemeldet**. **(unvollständig)** heißt, dass ein Teil davon unbekannt ist. **Genaue Kosten der KI-Beurteilung nicht verfügbar** heißt, dass nichts gemeldet wurde.
- **Abrechnung** nennt, was dieser Anbieter meldet und was nicht.

Diese Kosten sind getrennt von den Kosten des Modells, das Sie testen. Ein beurteilter Snapshot enthält auch die früheren Kosten der KI-Beurteilung aus dem Snapshot, aus dem er entstanden ist. Addieren Sie die Beträge der beiden deshalb nicht.

Der Befehl beurteilt jeweils eine Freitextantwort:

```sh
modelshot judge FILE --task replay-007 \
    --provider ollama --model NAME
```

`FILE` ist der Snapshot, und `replay-007` ist die ID der Frage aus der Liste unter [Antworten](#answers). Das Judge-Modell erhält die Frage, die erwartete Antwort, die Kriterien und die Antwort. Ein Cloud-Anbieter erfordert außerdem `--allow-remote`. Das Ergebnis ist ein neuer Snapshot. Siehe [Befehle zum Bewerten und Beurteilen](#grading-and-review-commands).

> Ein Judge-Modell bei einem Cloud-Anbieter erhält Ihre Frage und die erwartete Antwort dazu, und der Anbieter kann Ihnen jede Anfrage in Rechnung stellen.

Das Urteil ist die Meinung eines anderen Modells. Es kann falsch sein, und Wörter in der Antwort können es in die Irre führen. Lesen Sie einige der Begründungen selbst. Sie stehen unter **Warum dieser Score** mit dem Vermerk **KI-Beurteilung**.

Kann die Antwort des Judge-Modells nicht verwendet werden, bleibt die alte Bewertung bestehen, und der Befehl endet mit einem Fehler. Die Antwort wird trotzdem bei der beurteilten Antwort gespeichert, unter **Unbrauchbare Antworten des Judge-Modells (Bewertung unverändert)**.

Im Terminal startet `modelshot judge SNAPSHOT --task ID --provider PROVIDER --model MODEL` eine KI-Beurteilung. Das ist nur dort möglich.

### Scores nach Fähigkeit

Der Score jeder Fähigkeit in einem Snapshot. Er zeigt, ob sich die verlorenen Punkte auf eine Fähigkeit konzentrieren.

Die Tabelle gehört zum Tab **Details**. Ein Vergleich zeigt an ihrer Stelle [Änderungen nach Fragengruppe](#changes-by-task-group).

| Spalte | Bedeutung |
| --- | --- |
| **Fähigkeit** | Die Kategorie und die Fähigkeit, etwa Logisches Denken / Reihenfolge. |
| **Fragen** | **Wiederholt** oder **Neu**. |
| **Score** | Der Durchschnitt der bewerteten Fragen. Ein Strich heißt, dass es keine gibt. |
| **Bewertet** | Bewertete und geplante Antworten. Gelb, wenn einige fehlen. |
| **Spannweite pro Frage** | Nur bei mehreren Versuchen: wie weit die Scores einer Frage auseinanderliegen. |

Nach der Anzahl kann **1 reiner Formatfehler** oder **1 unklar** stehen. Siehe [Richtige Antworten im falschen Format](#right-answers-in-the-wrong-format).

Für die Spannweite nimmt Modelshot bei jeder Frage den höchsten Score minus den niedrigsten und bildet den Durchschnitt dieser Differenzen. Bei 0,0 % erhielt jede mehrmals gestellte Frage jedes Mal denselben Score. Bei einer großen Spannweite sagen einzelne Antworten dieses Modells wenig aus. Ein Strich heißt, dass keine Frage zwei bewertete Antworten hat.

Bei **Schnell** steht jede Zeile für eine einzige Frage. Ein niedriger oder voller Score betrifft dort eine Antwort und nicht eine Fähigkeit. Der Hinweis **Extreme Scores können die Empfindlichkeit begrenzen.** unter der Tabelle heißt, dass ein Score von 100 % keine Verbesserung und einer von 0 % keinen Rückgang zeigen kann.

Unter einer Fähigkeit mit mindestens 12 wiederholten oder mindestens 12 neuen Fragen, die alle bewertet sind, können zwei Hinweise erscheinen:

- **Möglicher Deckeneffekt · alle perfekt**: Die Fragen sind möglicherweise zu leicht, um eine Verbesserung zu zeigen.
- **Möglicher Bodeneffekt · alle null**: Die Fragen sind möglicherweise zu schwer, um einen Rückgang zu zeigen.

Der mitgelieferte Benchmark hat weniger Fragen pro Fähigkeit, deshalb erscheinen diese Hinweise nur bei einem Benchmark aus einer Datei. Schwerere oder leichtere Fragen in dieser Datei können dann mehr zeigen. Bei simulierten Durchläufen erscheinen sie nie.

Im Terminal gibt `modelshot inspect SNAPSHOT --skills` diese Tabelle aus.

### Modell und Einstellungen

Die angeforderten Einstellungen sowie das Modell und die Version, die der Anbieter gemeldet hat. Damit finden Sie Unterschiede in der Konfiguration zweier Durchläufe.

Die Angaben stehen im Tab **Details** und bilden zwei Gruppen.

**Angefordert** ist, was Sie gewählt haben:

| Zeile | Bedeutung |
| --- | --- |
| **Modell** | Die [Modell-ID](#model-identifier), die Sie eingegeben haben. |
| **Testobjekt** | Was getestet wurde: **API**, **Lokales Modell**, **Simulation**, **Endkunden-App**, **Agent** oder **Unbekannt**. |
| **Endpunkt** | Die [Adresse](#server-address) eines lokalen Servers, wenn Sie eine festgelegt haben. |
| **Limits** | [Zeitlimit](#timeout), [Retries](#retries) und [Anfragelimit](#max-requests). |
| **Kostenstopp** | Die [gemeldeten Kosten in USD](#stop-after-reported-usd), ab denen der Durchlauf stoppt, wenn Sie einen Betrag festgelegt haben. |
| **Temperatur**, **Top-p**, **Reasoning-Aufwand** | Die Einstellungen, die Sie gewählt haben. |
| **Ausgabelimit**, **System-Prompt** | Die längste Antwort, die Sie erlaubt haben, und Ihr Text vor jeder Frage. |
| **Tools** | Ob das Modell andere Programme verwenden konnte. Modelshot selbst erlaubt das nie. |
| **Nicht festgelegt** | Einstellungen, die Sie leer gelassen haben und die deshalb der Anbieter bestimmt hat. |
| **Versuche**, **Seeds** | Wie oft jede Frage gestellt wurde und die Zahlen, nach denen die Fragen ausgewählt wurden. |

Bei einem Benchmark aus einer Datei kommen **Benchmark** und, sofern die Datei sie enthält, **Autor**, **Lizenz**, **Quelle**, **Auswahl** und **SHA-256** hinzu. Die ersten vier davon sind Angaben des Autors. **SHA-256** ist eine Prüfsumme des Dateiinhalts, die Modelshot prüft.

**Gemeldet** ist, was der Anbieter angegeben und was Modelshot gemessen hat:

| Zeile | Bedeutung |
| --- | --- |
| **Modell**, **Version**, **Host** | Das Modell, das geantwortet hat, seine Version und der Dienst, auf dem es lief, nach Angabe des Anbieters. |
| **Fingerabdruck** | Ein Code, den manche Anbieter für ihre aktuelle Konfiguration senden. |
| **Lokaler Digest** | Die Prüfsumme einer Modelldatei in Ollama. |
| **Quantisierung** | Die Komprimierung der Modelldatei, etwa `Q4_K_M`. Nur Ollama meldet sie. |
| **Latenz** | Die Zeit pro Antwort in Millisekunden. |
| **Verwendete Retries** | Anfragen, die wiederholt werden mussten. |
| **Eingabe-Token**, **Ausgabe-Token**, **Reasoning-Token** | Die Textstücke, die der Anbieter gezählt hat, und in wie vielen Antworten. |
| **Nicht gemeldet** | Alles Übrige, wozu es keine Angabe gibt. Es heißt nicht null oder ausgeschaltet. |

Kamen Antworten von mehreren Versionen oder Hosts, wiederholen sich deren Zeilen.

Unter **Latenz** hat die Hälfte der Antworten höchstens die Zeit unter **Median** gebraucht, und 95 von 100 höchstens die unter **p95**. Die Zeit schließt Retries und die Pausen dazwischen ein.

Die Einstellungen haben eigene Abschnitte: [Temperatur](#temperature), [Top-p](#top-p), [Max. Ausgabe-Token](#output-token-cap), [Reasoning-Aufwand](#reasoning-effort), [System-Prompt](#system-prompt) und [Seed](#seed).

In einem Vergleich nennt der Tab **Analyse** die Unterschiede unter **Abweichende Einstellungen**. Siehe [Grenzen eines Vergleichs](#limits-of-a-comparison).

Ein Anbieter kann den Namen eines Modells beibehalten und ändern, was dahintersteht. Gleicher Name, gleiche Version oder gleicher Fingerabdruck beweisen nicht, dass dasselbe Modell geantwortet hat.

Im Terminal listet `modelshot inspect SNAPSHOT` auf, was angefordert wurde und was der Anbieter gemeldet hat.

### Änderungen nach Fragengruppe

Die Scores jeder Kategorie vorher und nachher, mit allen Änderungen auf derselben Skala. So sehen Sie, welche Kategorien einen Unterschied verursachen.

Dies ist der Hauptteil des Tabs **Analyse** in einem Vergleich. **Wiederholt, alle** und **Neu, alle** umfassen den ganzen Benchmark, und die Kategorien stehen jeweils darunter.

| Spalte | Bedeutung |
| --- | --- |
| **Vorher**, **Nachher** | Die beiden Scores. Die kleinen Zahlen sind bewertete und geplante Antworten, gelb, wenn einige fehlen. |
| **Änderung** | Der Unterschied in Prozentpunkten. |
| Das Diagramm | Ein Punkt bei der Änderung. Ein Balken zeigt das 95-%-Intervall. In einem sehr schmalen Fenster fehlt das Diagramm. |
| **Exakter Test** | p für die wiederholten Fragen. Bei einer Kategorie steht darunter auch **Holm**. |

**Vorher** und **Nachher** verwenden nur, was in beiden Durchläufen nach derselben Methode bewertet wurde. Sie können deshalb von den Scores abweichen, die jeder Snapshot allein zeigt. Ein Strich heißt, dass keine Frage dieser Gruppe in beiden auf dieselbe Weise bewertet wurde.

Ein Punkt ist rot für niedriger, grün für höher und grau für keine Änderung. Ein hohler Punkt hat kein Intervall. Die üblichen Gründe sind zu wenige Fragen, Antworten, die sich kaum unterscheiden, oder neue Fragen, die in beiden Durchläufen vorkamen. Zeigen Sie mit der Maus auf eine Zeile, um den Grund zu lesen.

Den exakten Test und das Intervall erklärt [Aussagekraft des Vergleichs](#interpreting-score-changes). In der Statistik heißt der Test exakter McNemar-Test. Er zählt Antworten, die von der vollen Punktzahl zu weniger gewechselt haben oder umgekehrt. Ein Strich heißt, dass es keinen Test gibt. Das gilt für alle neuen Fragen, für mehrmals gestellte Fragen und für zwei Snapshots mit denselben Antworten.

Bei mehreren Kategorien kann eine davon durch Zufall unter die 5-%-Schwelle fallen. **Holm** ist p nach einer Korrektur dafür, die nach ihrem Autor benannt ist. Der Wert ist nie kleiner als p. Bei einer Kategorie gilt **Holm**. Bei **Wiederholt, alle** gilt p.

Ein Beispiel aus einem simulierten Durchlauf mit **Normal**: **Wiederholt, alle** sank um 36,0 %-Punkte mit p = 0,0039. Die Kategorie Programmierung verlor alle fünf Fragen, das ergibt p = 0,0625 und Holm 0,3125. Der gesamte Rückgang wäre also durch Zufall selten, aber fünf Fragen sind zu wenige, um bei Programmierung allein sicher zu sein.

Legen Sie Ihre Frage fest, bevor Sie die Ergebnisse ansehen. Wer aus vielen Zeilen die größte Änderung auswählt, überschätzt deren Bedeutung.

Im Terminal gibt `modelshot compare BASELINE LATEST --skills` die Scores jeder Fähigkeit in beiden Snapshots aus.

### Grenzen eines Vergleichs

Listet Umstände in den beiden Dateien auf, die den Vergleich verzerren können. Prüfen Sie jeden davon, bevor Sie einen Unterschied interpretieren.

Die Angaben stehen im Tab **Analyse** unter **Interpretation**, neben der Tabelle oder in einem schmaleren Fenster darunter. Zuerst steht dort, wie viele Antworten einander zugeordnet wurden, etwa **25/25 Versuche zu wiederholten Fragen einander zugeordnet.**, und warum ein Intervall fehlt. Die üblichen Gründe sind zu wenige Fragen oder Antworten, die kaum schwanken. Ein größerer [Umfang](#benchmark-size) wie **Gründlich** kann genügend Fragen liefern. Bei bewerteten [Zusatzaufgaben](#extra-tasks) hilft das nicht, weil jede unter den neuen Fragen allein eine Gruppe bildet.

Danach listet **Grenzen dieses Vergleichs** auf, was zutrifft:

| Warnung | Bedeutung |
| --- | --- |
| **SIMULIERT** | Vorgefertigte Antworten. Die Scores messen kein echtes Modell. |
| **UNVOLLSTÄNDIG** | Antworten hatten vorher eine Bewertung und haben jetzt keine. |
| **ausgeschlossen** | Die Zahl der Antworten, die sich nicht vergleichen ließen. |
| **Selbstvergleich** | Sie haben zweimal denselben Snapshot ausgewählt. |
| **Umgekehrte Abfolge** | Vergleichsbasis und aktueller Snapshot sind vertauscht. Tauschen Sie sie. |
| **Der zweite Durchlauf ist nicht direkt aus dem ersten entstanden** | Der aktuelle Snapshot ist kein erneuter Test genau dieser Vergleichsbasis. Die Fragen stimmen trotzdem überein. |
| **Es gibt frühere Beurteilungen** | Eine Person oder ein Judge-Modell hat in einer der Dateien eine Antwort beurteilt. Sehen Sie sich diese Antworten an. |
| **Beide Snapshots enthalten dieselben Antworten** | Der eine ist eine neu bewertete oder beurteilte Kopie des anderen. Das Modell hat nur einmal geantwortet, deshalb gibt es weder Test noch Intervall. |
| **Das Judge-Modell oder seine Einstellungen sind nicht in beiden Durchläufen gleich** | Ein anderes Judge-Modell oder dasselbe mit anderen Einstellungen kann dieselbe Antwort anders bewerten. |
| **Die beiden Durchläufe wurden nicht von derselben Person beurteilt** | Zwei Personen können dieselbe Antwort unterschiedlich bewerten. Die Namen unter **Beurteilt von** sind verschieden. |
| **Die Prompts der neuen Fragen überschneiden sich** | Einige neue Fragen kamen in beiden Durchläufen vor, deshalb gibt es für neue Fragen kein Intervall. |
| **Die Zahl der Operationen in den neuen Fragen unterscheidet sich** | Die Mischung der neuen Fragen hat sich geändert. Siehe [Operationen der neuen Fragen](#fresh-operations). |
| **Gruppen neuer Fragen mit gemischten Bewertungsarten** | Auf verschiedene Weise bewertete Gruppen wurden nicht berücksichtigt. |
| **Die Scores für wiederholte und neue Fragen haben sich weiter voneinander entfernt** | Der Abstand zwischen den beiden Scores ist um 5 Prozentpunkte oder mehr gewachsen. |

Die letzte Zeile verwendet das Wort Kontamination. Es heißt, dass ein Modell die Fragen schon vorher gesehen hat, zum Beispiel im Training. Ein wachsender Abstand allein belegt das nicht.

Wurden Gruppen nicht berücksichtigt, können Sie mit `modelshot compare` und der Option `--method` nach einer einzigen Bewertungsart vergleichen. In der App gibt es diese Auswahl nicht.

Eine weitere Zeile zählt niedrigere Scores, bei denen nur das Format falsch war, zum Beispiel **Bei 3/9 Versuchen zu wiederholten Fragen mit niedrigerem Score stimmt der Inhalt, aber nicht das Format. Die strengen Scores sind unverändert.** Siehe [Richtige Antworten im falschen Format](#right-answers-in-the-wrong-format).

**Abweichende Einstellungen** listet jede Einstellung mit ihrem Wert in beiden Durchläufen auf, zum Beispiel eine Temperatur, die vorher nicht festgelegt war und jetzt 0,2 beträgt. Eine geänderte Einstellung kann einen geänderten Score erklären. In der Liste fehlt nur [Stopp ab gemeldeten Kosten (USD)](#stop-after-reported-usd). Jeder Snapshot zeigt den Betrag unter **Kostenstopp**, wenn einer festgelegt war. Ein anderer System-Prompt, eine andere Version der App oder ein anderer gemeldeter Modellname wird nur erwähnt, ohne die Werte. Meldet der Anbieter nichts, kann Modelshot eine Änderung auf dessen Seite nicht erkennen.

**Operationen der neuen Fragen nach Schwierigkeitsstufe** schließt die Liste ab. Siehe [Operationen der neuen Fragen](#fresh-operations).

Eine leere Liste macht einen Vergleich nicht sicher. Die Dateien zeigen nicht alles, was abweichen kann, zum Beispiel die Auslastung des Dienstes.

Im Terminal listet `modelshot compare BASELINE LATEST --details` sie auf.

### Operationen der neuen Fragen

Zählt die neuen Fragen jedes Typs in beiden Durchläufen. Eine andere Mischung kann den Score für neue Fragen ändern, ohne dass sich das Modell geändert hat.

Eine Operation ist eine Variation innerhalb einer Fragenart. Die Fragen mit ganzen Zahlen verlangen zum Beispiel eine Gleichung, einen Median oder eine Anzahl von Paaren. Die Liste steht am Ende des Tabs **Analyse** unter **Operationen der neuen Fragen nach Schwierigkeitsstufe** und sieht so aus:

- **Rechnen mit ganzen Zahlen S1 / Median · von 1 auf 1**

Das heißt: Stufe 1, eine solche Frage in der Vergleichsbasis und eine im aktuellen Snapshot. **S1** bis **S3** sind die [Stufen](#difficulty).

Beachten Sie dabei:

- Gleiche Zahlen sind normal. Ein erneuter Test plant dieselben Operationen und ändert darin nur die Zahlen und Wörter.
- Unterschiedliche Zahlen können bei Snapshots aus einer älteren Version von Modelshot vorkommen. Dann steht auch **Die Zahl der Operationen in den neuen Fragen unterscheidet sich innerhalb der Schwierigkeitsstufen** unter den [Grenzen](#limits-of-a-comparison). Verlassen Sie sich in diesem Fall eher auf den Score für wiederholte Fragen.

Gleiche Zahlen beweisen nicht, dass beide Fragensätze gleich schwer waren. Die Liste umfasst nur mitgelieferte Fragen, zu denen es mehrere Operationen gibt. Bei einem Benchmark aus einer Datei fehlt sie.

Im Terminal gibt `modelshot compare BASELINE LATEST --details` auch diese Zahlen aus.

### Bericht exportieren

Speichert einen Snapshot oder Vergleich als eigenständige HTML-Datei. Sie wählen, wie viel privater Text darin enthalten ist.

1. Öffnen Sie das Ergebnis und wählen Sie **Bericht exportieren**. Die Schaltfläche fehlt, solange sich zwei Snapshots nicht vergleichen lassen.
2. Wählen Sie **Alle Inhalte** oder **Nur Gesamtwerte**.
3. Öffnen Sie **Ausgewählte Snapshots**, um zu prüfen, was exportiert wird.
4. Wählen Sie **Snapshot als HTML exportieren…** oder **Vergleich als HTML exportieren…**, dann einen Ordner und einen Namen. Beide sind bereits eingetragen, sodass Sie auch sofort speichern können.

Der Ordner ist `exports` im [Datenordner](#data-folder). Der Name ist der Zeitpunkt des Exports in UTC, zum Beispiel `modelshot-2026-12-22T14-05-09.123Z.html`. So erhält jeder Bericht einen eigenen Namen, und nach Namen sortiert stehen die Berichte in zeitlicher Reihenfolge. Sie können einen anderen Namen eingeben. `.html` wird ergänzt, wenn Sie es weglassen.

Eine Bestätigung beginnt mit **Bericht gespeichert unter** und nennt die Datei. Eine vorhandene Datei wird nie ersetzt. Geben Sie in diesem Fall einen anderen Namen ein.

| Auswahl | Was die Datei enthält |
| --- | --- |
| **Alle Inhalte** | Fragen, erwartete Antworten, Antworten des Modells, Einstellungen, Kosten und Beurteilungen. |
| **Nur Gesamtwerte** | Scores, den Anteil bewerteter Antworten, die Zahl der Antworten pro Status, bei einem Vergleich auch die Einschränkungen und was sich zwischen den Durchläufen geändert hat. |

Anfangs ist **Alle Inhalte** ausgewählt.

> Ein Bericht mit allen Inhalten enthält private Prompts, Antworten, Einstellungen und die Begründungen der Beurteilungen. Lesen Sie die Datei selbst, bevor Sie sie weitergeben.

**Nur Gesamtwerte** lässt das Modell, die Kosten und alle Texte weg. Von einer geänderten Einstellung nennt der Bericht den Namen und nicht die Werte, zum Beispiel **Changed between the runs: the model, the system prompt.** Bei einem Benchmark aus einer Datei stehen dort nur die Gesamtwerte, ohne die Namen seiner Kategorien. Die Scores bleiben, und wer den Benchmark kennt, kann den Durchlauf möglicherweise trotzdem erkennen.

**Verlauf einschließen** gibt es bei **Alle Inhalte** und ist anfangs ausgeschaltet. Damit kommen die Scores und Daten früherer vollständiger Snapshots mit demselben Benchmark, demselben Modell und denselben Einstellungen hinzu, aber nicht deren Antworten. Der Bericht zeichnet daraus ein Diagramm. Gibt es weniger als zwei solche Snapshots, ist das Kästchen grau, mit **Es gibt noch keinen Verlauf.** Beurteilte, neu bewertete, wiederhergestellte und unvollständige Snapshots haben keinen Verlauf.

Der Bericht ist eine einzelne Seite auf Englisch mit **Overview**, **Metrics** und **Evidence** (Übersicht, Kennzahlen, Antworten) und der Schaltfläche **Print report** (Bericht drucken). Unter **Evidence** können Sie die Antworten durchsuchen und filtern. Bei **Nur Gesamtwerte** fehlt dieser Teil. Der Bericht lädt nichts aus dem Internet, braucht aber JavaScript, den Programmteil einer Webseite. Ohne JavaScript, zum Beispiel in manchen Vorschauen, sehen Sie eine Aufforderung, es einzuschalten, und Überschriften ohne Ergebnisse. Speichern Sie die Datei und öffnen Sie sie in einem Browser.

Ein Bericht ist nur zum Lesen bestimmt. Modelshot kann ihn weder öffnen noch für einen erneuten Test verwenden. Behalten Sie deshalb auch den Snapshot. Für eine JSON-Datei verwenden Sie den Befehl `modelshot export`. Siehe [Befehle für Export und Verlauf](#export-and-history-commands).

Im Terminal schreibt `modelshot export SNAPSHOT` ihn, und `--redact` lässt nur die Gesamtwerte übrig.

### Bild teilen

Erstellt ein Bild eines Ergebnisses für einen Beitrag. Es zeigt die Scores und wie sie gemessen wurden, nie die Fragen oder Antworten. Es wird nichts hochgeladen.

1. Öffnen Sie einen Snapshot oder einen Vergleich und wählen Sie **Teilen**. Die Vorschau zeigt genau das spätere Bild.
2. Wählen Sie **Hell** oder **Dunkel**. Anfangs entspricht das Bild Ihrem Fenster.
3. Wählen Sie **Bild kopieren** und fügen Sie es in Ihren Beitrag ein, oder wählen Sie **Bild speichern…**, um eine PNG-Datei zu erhalten.

**Teilen** fehlt, solange sich zwei Snapshots nicht vergleichen lassen, und bei Dateien der ersten Version. Mindestens eine Antwort braucht eine Bewertung. Ein Snapshot und seine neu bewertete oder beurteilte Kopie ergeben keinen Vergleich zum Teilen, weil das Modell nur einmal geantwortet hat. Für einen Vergleich öffnen Sie zuerst **Vergleichen**. **Dieser Snapshot** teilt nur den geöffneten.

> Fügen Sie das Bild unter Linux ein, bevor Sie Modelshot schließen. Die meisten Systeme verwerfen es, wenn das Fenster geschlossen wird.

Bildbeiträge auf Websites wie Reddit beginnen mit einer Datei. Speichern Sie das Bild dafür und laden Sie es hoch. Das hilft auch überall sonst, wo ein eingefügtes Bild nicht akzeptiert wird. Hat das System keine Zwischenablage für Bilder, weist eine Zeile darauf hin, und **Bild speichern…** funktioniert weiterhin. Der Dateiname ist der Zeitpunkt in UTC, und eine vorhandene Datei wird nie ersetzt.

**Text kopieren** kopiert dasselbe Ergebnis in Worten. Fügen Sie den Text ebenfalls in den Beitrag oder einen Kommentar ein, weil manche Menschen keine Bilder sehen können.

| Teil des Bildes | Was er zeigt |
| --- | --- |
| Satz oben | Wie viele Antworten die volle Punktzahl erreicht haben und darunter, wie viele weitere [richtig, aber im falschen Format](#right-answers-in-the-wrong-format) waren oder keine Bewertung haben. Bei einem Vergleich das Ergebnis des Tests. Dort steht **No clear difference** (kein eindeutiger Unterschied), wenn der [exakte Test](#interpreting-score-changes) keinen findet, **Same score** (gleicher Score), wenn keine Frage Punkte verloren oder gewonnen hat, und **not tested** (nicht getestet), wenn jede Frage mehrmals gestellt wurde. |
| Score | Der Durchschnitt mit der Zahl der bewerteten Antworten. Bei einem einzelnen Snapshot mit nicht bewerteten Antworten ist es ein Bereich, etwa 64 bis 100 %, weil diese richtig oder falsch sein könnten. Ein Vergleich zählt nur die Antworten, die beide Durchläufe auf dieselbe Weise bewertet haben, und nennt deren Zahl, etwa **16 of 25 questions graded alike in both runs**. |
| Skala | Die Änderung und ihr 95-%-Intervall, bei einem Vergleich mit mindestens 12 verglichenen Fragen, deren Änderungen schwanken. |
| Quadrate | Eines pro Antwort, mit den Symbolen des [Antwortrasters](#answer-map). Ein Vergleich zeigt nur die wiederholten Fragen, und ein gestricheltes Quadrat ist eine Antwort, die nicht berücksichtigt wurde, weil beide Durchläufe sie nicht auf dieselbe Weise bewertet haben. |
| Zeilen unten | Der Benchmark, bei einem einzelnen Snapshot die Zahl der Fragen, die Versuche, ob eine Regel, eine KI-Beurteilung oder eine Person bewertet hat, der Anbieter, die Einstellungen des Modells, die vom Server gemeldete Modellversion, die Version von Modelshot sowie Datum und Uhrzeit in UTC. Bei einem Vergleich auch die richtigen Antworten im falschen Format in jedem Durchlauf, getrennt nach wiederholten und neuen Fragen, die Scores der neuen Fragen und was sich sonst zwischen den Durchläufen geändert hat, etwa der System-Prompt oder das Judge-Modell. |

Die Zahl der Fragen und das Intervall lassen sich nicht ausblenden, weil ein Bild oft ohne den Beitrag zu sehen ist. Simulierte Antworten tragen immer die Kennzeichnung **SIMULATED, NO REAL MODEL** (simuliert, kein echtes Modell). Nach einer Beurteilung oder Neubewertung eines Snapshots sind Datum und Uhrzeit die der neuen Bewertungen, und davor steht **graded** (bewertet).

**Reported model version** (gemeldete Modellversion) unterscheidet zwei Modelle mit demselben Namen. Bei Ollama sind das der Anfang des Digests, den `ollama list` als ID anzeigt, und die Quantisierung. Bei anderen Servern ist es der Name, der mit den Antworten kommt. Die Zeile fehlt, wenn ein Server keine Version oder nur den angeforderten Namen meldet. In einem Vergleich steht **not recorded** (nicht aufgezeichnet) an der Stelle einer fehlenden Version.

Das Bild enthält nie Fragen, Antworten, den Text eines System-Prompts, Serveradressen, Ordner, Seeds, Kosten oder den Namen einer beurteilenden Person oder eines Judge-Modells. Ist ein Modell nach seiner Datei benannt, wird nur der Name der Datei angezeigt. Zeichen, die in der Schriftart des Bildes fehlen, etwa chinesische oder japanische, werden durch **…** ersetzt. Besteht ein Modellname nur aus solchen Zeichen, steht dort **Model name not displayable**. Das Bild ist in jeder Sprache von Modelshot auf Englisch, wie die Berichte.

**Namen des Benchmarks anzeigen** erscheint bei einem Benchmark aus einer Datei. Die Option ist für das [öffentliche Beispiel](#public-example) eingeschaltet und für Benchmarks aus dem [Marketplace](#find-a-shared-benchmark), sofern Sie dessen Liste auf diesem Computer geöffnet haben. Für alle anderen, etwa einen von Ihnen geschriebenen oder geänderten, ist sie ausgeschaltet, und das Bild zeigt dann **A custom benchmark, name not shown** (eigener Benchmark, Name nicht angezeigt).

Im Terminal speichert `modelshot share SNAPSHOT` das Bild, `--baseline BASELINE` zeigt die Änderung, und `--copy` legt es in die Zwischenablage. `--text` gibt den Text aus.

## Benchmarks

Ein Benchmark besteht aus Fragen mit erwarteten Antworten. Dieses Kapitel behandelt die mitgelieferten Benchmarks, Ihre Bibliothek und den Import und Export von Dateien.

Wie Sie eigene Fragen schreiben, steht unter [Neuer Benchmark](#new-benchmark).

### Seite „Benchmarks“

Listet die mitgelieferten Benchmarks, die Benchmarks in Ihrer Bibliothek und ein öffentliches Beispiel auf. Beim Ansehen werden keine Anfragen gesendet.

Wählen Sie **Benchmarks** in der Seitenleiste, oder drücken Sie Strg+2. Häufige Aufgaben:

| Aufgabe | Auswahl |
| --- | --- |
| Ein Modell messen, ohne etwas zu schreiben | **Schnell**, **Normal** oder **Gründlich** |
| Fragen zum eigenen Thema oder zur eigenen Arbeit stellen | **Neuer Benchmark** |
| Fragen aus einer Tabelle verwenden | **Neuer Benchmark**, dann **Fragen aus einer Tabelle einfügen** |
| Eine erhaltene Datei öffnen | **Benchmark importieren…** |
| Benchmarks finden, die andere teilen | **Marketplace durchsuchen** |
| Einen gespeicherten Benchmark verwenden oder ändern | Seine Zeile unter **Ihre Bibliothek** |
| Einen fertigen Benchmark ansehen | **BIG-Bench Extra Hard** |

Die Seite enthält drei Listen:

- **Mitgeliefert** enthält [Fragen, die Modelshot selbst erzeugt](#built-in-benchmarks). Wenn Sie eine Zeile wählen, öffnet sich damit ein neuer Snapshot.
- **Ihre Bibliothek** enthält [die auf diesem Computer gespeicherten Benchmarks](#your-library). Wenn Sie eine Zeile wählen, [sehen Sie den Inhalt](#preview-a-benchmark).
- **Öffentliches Beispiel** enthält [veröffentlichte Fragen, die mit der App geliefert werden](#public-example).

Sie können andere Seiten öffnen und zurückkehren. Ein Benchmark, den Sie gerade lesen oder schreiben, bleibt erhalten. Um einen zu verlassen, den Sie nur lesen, wählen Sie **Zurück** oder noch einmal **Benchmarks** in der Seitenleiste. Während Sie einen Benchmark schreiben, zeigt diese Seite Ihren Entwurf statt der Listen. **Zurück** verlässt ihn und fragt zuerst nach, wenn etwas verloren ginge.

Im Terminal zeigt `modelshot benchmark list` sie an.

### Mitgelieferte Benchmarks

Drei Fragensätze, die auf Ihrem Computer erzeugt werden: Schnell, Normal und Gründlich. Sie unterscheiden sich nur in der Zahl der Fragen.

| Zeile | Fragen | Wiederholte und neue |
| --- | --- | --- |
| **Schnell** | 12 | 6 und 6 |
| **Normal** | 50 | 25 und 25 |
| **Gründlich** | 100 | 50 und 50 |

Die Fragen betreffen Programmierung, Mathematik, logisches Denken, Anweisungen und Kontext. Die wiederholten sind in jedem [erneuten Test](#recheck) dieselben. Die neuen ändern sich jedes Mal, ein Modell kann sie also nicht auswendig kennen. Siehe [Score für wiederholte Fragen](#replay-score) und [Score für neue Fragen](#fresh-score).

Wenn Sie eine Zeile wählen, öffnet sich [Neuer Snapshot](#new-snapshot) mit diesem Umfang. Dabei wird nichts gestartet und nichts gesendet. War dort ein eigener Benchmark ausgewählt, ersetzt ihn der mitgelieferte. In diesem Formular eingeschaltete [Zusatzaufgaben](#extra-tasks) kommen zu den Zahlen oben hinzu.

Beginnen Sie mit **Schnell**, um die Funktionsweise kennenzulernen. Mehr Fragen dauern länger, kosten bei einem kostenpflichtigen Anbieter mehr und machen kleine Änderungen leichter erkennbar. [Umfang des Benchmarks](#benchmark-size) hilft bei der Auswahl.

Diese Fragen sind keine Datei. Modelshot erzeugt sie aus einer Zahl, dem [Seed](#seed). Deshalb können Sie sie auf dieser Seite nicht öffnen, bearbeiten oder exportieren. Vor einem Durchlauf können Sie trotzdem jede Frage lesen, im Formular für einen neuen Snapshot oder auf der Seite, auf der Sie den Durchlauf autorisieren. Siehe [Fragen eines Durchlaufs](#questions-in-a-run) und [Details der Anfrage](#request-details).

Im Terminal beschreibt `modelshot benchmark show quick`, `standard` oder `thorough` einen davon.

### Ihre Bibliothek

Die auf diesem Computer gespeicherten Benchmarks. Wählen Sie einen aus, um seine Fragen anzusehen, ihn in einem Snapshot zu verwenden, zu bearbeiten oder zu teilen.

Benchmarks gelangen auf drei Wegen in die Bibliothek:

- Sie schreiben einen und wählen **Benchmark speichern**. Siehe [Benchmark speichern](#save-a-benchmark).
- Sie öffnen eine Datei oder das öffentliche Beispiel und wählen **Zur Bibliothek hinzufügen**. Die Meldung lautet **In Ihrer Bibliothek gespeichert.**
- Sie laden einen aus dem [Marketplace](#marketplace-page) herunter.

Ist die Bibliothek leer, steht in der Liste **Noch keine eigenen Benchmarks**.

Eine Zeile zeigt den Namen, die Version, die Zahl der Fragen und das Alter der Datei. Würden zwei gleich aussehen, steht in jeder Zeile auch ein Unterscheidungsmerkmal: der Autor, sonst die Bedingungen, sonst ein Merkmal der Datei, nämlich der Anfang ihres SHA-256. Die Vorschau enthält alle diese Angaben, unter **Quelle und Prüfung** oder unter dem Hinweis auf eine fehlende Prüfsumme. Der neueste Benchmark steht zuerst. Darauf folgen andere Versionen mit demselben Namen, sodass sie zusammenbleiben. Eine gespeicherte Änderung ersetzt nie die frühere Version. Sie fügt eine weitere Zeile hinzu.

| Bedienelement | Funktion |
| --- | --- |
| Eine Zeile | Liest die Datei erneut, prüft sie und [zeigt den Inhalt](#preview-a-benchmark). |
| **Aktualisieren** | Liest den Ordner sofort erneut. Die Liste übernimmt Änderungen im Ordner auch von selbst, etwa einen Benchmark, den Sie im Terminal herunterladen. |
| **Marketplace durchsuchen** | Öffnet die [öffentliche Liste](#marketplace-page) der Benchmarks, die andere teilen. |

**Diese Datei kann nicht gelesen werden** steht in einer Zeile, wenn die Datei beschädigt ist oder von Hand geändert wurde. In der Liste erscheint sie dann unter ihrem Dateinamen. Wählen Sie die Zeile, um den Grund zu sehen, und schlagen Sie ihn unter [Benchmark wird nicht akzeptiert](#a-benchmark-is-not-accepted) nach.

Jeder Benchmark ist eine Datei im Ordner `benchmarks` im [Datenordner](#data-folder). Auf der Seite gibt es keine Schaltfläche zum Löschen. Löschen Sie die Datei in diesem Ordner, und der Benchmark verschwindet aus der Liste. Eine `.modelshot-pack`-Datei, die Sie in den Ordner kopieren, erscheint in der Liste.

Jeder Snapshot behält eine eigene Kopie der verwendeten Fragen und Antworten. Sie können einen Benchmark hier also löschen und die damit erstellten Snapshots weiterhin lesen, vergleichen und wiederholen.

Im Terminal zeigt `modelshot benchmark list` sie an, und `modelshot benchmark add FILE` fügt einen Benchmark hinzu.

### Benchmark importieren

Öffnet eine Benchmark-Datei oder eine CSV-Datei mit Fragen. Sie sehen den Inhalt, bevor etwas gespeichert wird, und es wird kein Code ausgeführt.

1. Wählen Sie auf der Seite **Benchmarks** die Schaltfläche **Benchmark importieren…**. Sie können auch in der [Suche](#search) `import` eingeben und die Eingabetaste drücken. Oder ziehen Sie die Datei auf das Fenster und fahren Sie mit Schritt 3 fort. In einer Wayland-Sitzung unter Linux geht das nicht.
2. Das Fenster **Benchmark importieren** öffnet sich im Ordner für Downloads oder, wenn es keinen gibt, in Ihrem persönlichen Ordner. Danach öffnet es sich im zuletzt verwendeten Ordner, bis Sie Modelshot schließen. Wählen Sie die Datei aus und dann **Öffnen**.
3. Sehen Sie sich den Inhalt an und entscheiden Sie dort, ob Sie ihn behalten wollen.

Was sich öffnet, hängt von der Dateiendung ab:

| Endung | Ergebnis |
| --- | --- |
| `.modelshot-pack` | Die [Vorschau](#preview-a-benchmark) öffnet sich. Wählen Sie **Zur Bibliothek hinzufügen**, um den Benchmark zu behalten, oder **In neuem Snapshot verwenden**, um ihn ohne Speichern auszuführen. Gehen Sie ohne eines von beiden zurück, wird nichts behalten. |
| `.csv`, `.tsv` oder `.txt` | Die Seite [Aus einer Tabelle importieren](#import-from-a-spreadsheet) öffnet sich mit den gefundenen Fragen. Wenn Sie gerade einen Benchmark schreiben, sind sie für diesen bestimmt. |
| `.xlsx`, `.xls`, `.ods` oder `.numbers` | Diese Dateien lassen sich nicht öffnen. Die Meldung fordert Sie auf, die Tabelle als CSV zu speichern oder ihre beiden Spalten zu kopieren und einzufügen. CSV ist ein einfaches Textformat, das jedes Tabellenprogramm schreiben kann. |

Das Fenster listet nur Ordner und Dateien der ersten beiden Arten auf. Um alle Dateien zu sehen, öffnen Sie die Liste unten rechts und wählen Sie **Alle Dateien**.

Modelshot liest eine Datei als Text und führt nie etwas daraus aus. Eine Benchmark-Datei kann bis zu 4 MiB groß sein, etwa vier Millionen Zeichen, eine Textdatei bis zu 1 MiB. Eine Datei wird abgelehnt, wenn sie gegen eine Regel verstößt, nach dem Speichern geändert wurde oder einen API-Schlüssel enthält, den Modelshot in dieser Sitzung kennt. [Benchmark wird nicht akzeptiert](#a-benchmark-is-not-accepted) erklärt die Meldungen.

Eine Benchmark-Datei enthält eine Prüfsumme, einen kurzen Code, der aus ihrem Inhalt berechnet wird. Eine passende Prüfsumme zeigt, dass sich der Inhalt unterwegs nicht geändert hat. Sie beweist nicht, wer ihn geschrieben hat, dass die Antworten richtig sind oder dass Sie ihn weitergeben dürfen.

Im Terminal verwenden Sie `modelshot benchmark add FILE`.

### Öffentliches Beispiel

Ein Benchmark aus 30 veröffentlichten Fragen zum logischen Denken, der mit der App geliefert wird. Er ist schwieriger als die mitgelieferten Benchmarks.

Die Zeile heißt **BIG-Bench Extra Hard**. Wenn Sie sie wählen, öffnet sich die [Vorschau](#preview-a-benchmark), ohne dass etwas heruntergeladen wird. In der Vorschau, in einem neuen Snapshot und in den Ergebnissen heißt der Benchmark `BBEH-Modelshot-30`.

BIG-Bench Extra Hard, kurz BBEH, ist eine öffentliche Zusammenstellung schwieriger Fragen. Diese Auswahl enthält 10 Fragen zum Rechnen in mehreren Schritten, 10 zu Positionen im Raum und 10 zur zeitlichen Reihenfolge. Alle haben Stufe 3 und werden nach der ersten Fassung der Regel für kurze Antworten geprüft, [Kurze Antwort (BBEH v1)](#grading). Jeder Snapshot stellt dieselben 30, und jede ist 3,33 Punkte eines Scores von 100 wert.

Beachten Sie Folgendes, bevor Sie ihn mit einem echten Modell verwenden:

- Die Fragen sind lang. Ein Durchlauf sendet 32.000 bis 36.000 [Token](#glossary) Text, noch ohne Antworten. Die Zahl hängt vom Modell ab. Ein kostenpflichtiger Anbieter stellt sie in Rechnung.
- Ein Modell kann für eine Frage eine lange Antwort brauchen. Eine abgeschnittene Antwort erhält keine Bewertung. Erhöhen Sie in diesem Fall das [Ausgabelimit](#output-token-cap).
- Die Fragen verlangen keine Zeile mit `The answer is:`, aber die Prüfung sucht nach genau diesen Wörtern ohne Fettdruck. Ohne sie kann nur eine Antwort richtig sein, deren erste Zeile ausschließlich die Antwort enthält. Schreiben Sie `End your reply with one line in this form: The answer is: X` in den [System-Prompt](#system-prompt) und behalten Sie ihn in jedem Durchlauf bei.
- Die Fragen sind öffentlich. Ein Modell hat sie möglicherweise im Training gesehen, ein hoher Score kann also auf Erinnerung beruhen.
- Die Auswahl ist klein und inoffiziell. Vergleichen Sie ihren Score nicht mit veröffentlichten Ergebnissen, und verstehen Sie ihn nicht als Maß für allgemeine Fähigkeiten.

Die Fragen gehören ihren Autoren und werden unter [CC BY 4.0](https://creativecommons.org/licenses/by/4.0/) geteilt. Wenn Sie eine Kopie ändern oder weitergeben, behalten Sie den Autor, die Lizenz und den Text über die Quelle bei. Die Fragen zum räumlichen Denken enthalten Text aus [SpatialEvalLLM](https://github.com/runopti/SpatialEvalLLM), Copyright (c) 2024 Yutaro Yamada, unter der [MIT-Lizenz](https://github.com/runopti/SpatialEvalLLM/blob/main/LICENSE). Der Benchmark enthält diese Lizenz nicht: Fügen Sie ihren Text einer Kopie bei, die Sie weitergeben. Der Text über die Quelle bittet darum, die Fragen aus Trainingsdaten herauszuhalten.

Im Terminal beschreibt `modelshot benchmark show example` ihn, und `modelshot snapshot --pack example` verwendet ihn.

### Benchmark-Vorschau

Zeigt den Autor, jede Frage, die erwarteten Antworten und die Bewertungsarten eines Benchmarks, bevor Sie ihn verwenden. Es werden keine Anfragen gesendet.

Die Seite **Benchmark** öffnet sich, wenn Sie eine Zeile Ihrer Bibliothek oder das öffentliche Beispiel wählen, eine Benchmark-Datei öffnen oder einen selbst geschriebenen Benchmark speichern. Sie zeigt auch die Fragen eines Benchmarks aus dem Marketplace.

| Schaltfläche | Funktion |
| --- | --- |
| **In neuem Snapshot verwenden** | Öffnet [Neuer Snapshot](#new-snapshot) mit diesem Benchmark. Dabei wird noch nichts gestartet und nichts gesendet. |
| **Zur Bibliothek hinzufügen** | Speichert eine Kopie auf diesem Computer. Die Schaltfläche fehlt, wenn genau dieser Benchmark bereits in [Ihrer Bibliothek](#your-library) ist. |
| **Bearbeiten** | Öffnet eine Kopie im [Editor](#benchmark-editor), um sie zu ändern oder nur einige ihrer Fragen zu übernehmen. Diese Version bleibt unverändert. |
| **Zurück** | Führt zum Marketplace zurück, wenn Sie von dort gekommen sind. Sonst führt die Schaltfläche zu Ihrem Entwurf, wenn Sie einen schreiben, und andernfalls zu den Listen. |

Die Seite zeigt von oben nach unten:

- Den Namen, die Version und die Zahl der Fragen.
- Den Autor und die Lizenz.
- Ob jeder Snapshot dieselben Fragen stellt oder von jeder Frage eine Variante wiederholt und eine weitere stellt, die wechselt. Siehe [Varianten einer Frage](#question-versions).
- **Quelle und Prüfung**, anfangs geschlossen: woher die Fragen stammen, wie sie ausgewählt wurden, eine Zahl namens **Seed der Auswahl** und die Prüfsumme. Der Seed ist eine Zahl, mit der manche Autoren Fragen auswählen. Er ist **nicht angegeben**, wenn es keinen gibt. **SHA-256 geprüft** heißt, dass der Inhalt zu seiner Prüfsumme passt. Es beweist nicht, wer ihn geschrieben hat.
- **Kopie weitergeben**, anfangs geschlossen: die Schaltflächen, um den Benchmark zu [exportieren](#export-a-benchmark) und zu [veröffentlichen](#publish-a-benchmark). Die zweite erscheint nach dem ersten Besuch der Seite **Marketplace**.
- **Fragen**: eine Zeile pro Frage, mit ihrer ersten Zeile und der Art der Prüfung. Wählen Sie eine Zeile, um sie zu öffnen.

Eine geöffnete Zeile zeigt das Thema, die Fähigkeit, die Stufe und die ID der Frage. Die Fähigkeit fehlt, wenn sie mit dem Thema übereinstimmt. Darauf folgen die ganze Frage, wie das Modell sie erhält, die richtige Antwort und die Erklärung. Das Modell erhält nur die Frage. Bei einer Frage, die eine Person beurteilt, stehen dort auch die **Kriterien**. Die beiden Schaltflächen rechts kopieren die Frage und die Antwort. Langer Text wird gekürzt, mit einem Link zum vollständigen Text.

**Diese Datei enthält keine eigene Prüfsumme. Prüfen Sie den Autor und die Lizenz.** erscheint bei einer Datei, die ein anderes Programm ohne Herkunftsangaben geschrieben hat. Sie können sie unverändert verwenden. Wenn Sie **Bearbeiten** wählen und speichern, erhält sie Herkunftsangaben und eine Prüfsumme. Füllen Sie zuerst die Herkunftsangaben aus, denn der Editor kann dort nur `Unknown` und `Check original terms` eintragen.

Nach **In neuem Snapshot verwenden** steht der Name des Benchmarks im Formular in der vierten Kachel unter **Benchmark**. [Zusatzaufgaben](#extra-tasks), [Schwierigkeit](#difficulty) und [Als Standard speichern](#save-defaults) gehören zu den mitgelieferten Fragen und sind deshalb ausgeblendet. Um Ihren Benchmark nicht mehr zu verwenden, wählen Sie einen vorgegebenen Umfang. Beim Schließen von Modelshot geht die Auswahl im Formular verloren. Fügen Sie den Benchmark deshalb Ihrer Bibliothek hinzu.

Um nur einen Teil eines großen Benchmarks zu verwenden, wählen Sie **Bearbeiten**, entfernen Sie die Häkchen bei den nicht gewünschten Fragen und wählen Sie **Neue Version speichern**.

> Wenn Sie einen anderen, noch nicht gespeicherten Benchmark schreiben, öffnet sich **Bearbeiten** nicht. Ihr Entwurf erscheint wieder mit der Frage **Nicht gespeicherte Änderungen verwerfen?** Wählen Sie **Weiter bearbeiten** und speichern Sie zuerst den Entwurf, wenn Sie ihn brauchen.

Im Terminal verwenden Sie `modelshot benchmark show NAME --questions`.

### Benchmark exportieren

Speichert einen Benchmark in einer Datei, die sich auf einem anderen Computer importieren lässt. Die Datei wird nicht hochgeladen.

1. Öffnen Sie die [Vorschau](#preview-a-benchmark) des Benchmarks. Ein eigener Entwurf muss zuerst [gespeichert](#save-a-benchmark) werden.
2. Öffnen Sie **Kopie weitergeben** und wählen Sie **Benchmark exportieren…**.
3. Das Fenster **Benchmark exportieren** schlägt den Ordner `exports` im [Datenordner](#data-folder) vor und einen Namen aus Name und Version des Benchmarks, etwa `Capitals-1.modelshot-pack`. Sie können einen anderen eingeben. Wenn Sie die Endung `.modelshot-pack` weglassen, ergänzt Modelshot sie.
4. Wählen Sie **Speichern**. Die Meldung **Benchmark gespeichert unter** nennt den Speicherort der Datei.

Wie Sie die Datei übermitteln, entscheiden Sie. Die andere Person öffnet sie mit [Benchmark importieren…](#import-a-benchmark). Um den Benchmark stattdessen allen anzubieten, siehe [Eigenen Benchmark teilen](#share-your-own-benchmark).

Eine vorhandene Datei wird nie ersetzt. Ist der Name vergeben, bleibt **Speichern** grau, und beim Zeigen darauf erscheint **Eine Datei mit diesem Namen ist bereits vorhanden**. Geben Sie dann einen anderen Namen ein. Der vorgeschlagene Name ist im Ordner `exports` immer frei. Wenn Sie dieselbe Version noch einmal exportieren, erhält er eine Nummer, wie in `Capitals-1-2.modelshot-pack`.

Wenn Sie einen vergebenen Namen ohne seine Endung eingeben, schließt sich dieses Fenster, und über der Seite steht eine Meldung mit **ist bereits vorhanden. Wählen Sie einen neuen Dateinamen, um das Original zu behalten.** Wählen Sie erneut **Benchmark exportieren…** und geben Sie einen anderen Namen ein.

> Die Datei enthält jede Frage, richtige Antwort und Erklärung, jedes Kriterium und Ihre Herkunftsangaben als lesbaren Text. Prüfen Sie sie auf private Informationen. Prüfen Sie auch, ob Sie weitergeben dürfen, was Sie von anderen kopiert haben.

Die Datei enthält weder Ihre API-Schlüssel noch Ihre Einstellungen noch Antworten oder Ergebnisse eines Modells. Enthält der Text des Benchmarks einen API-Schlüssel, den Modelshot in dieser Sitzung kennt, wird der Export abgelehnt.

Sobald ein Benchmark öffentlich ist, können seine Antworten in das Training eines Modells gelangen. Behalten Sie einen Test für sich, wenn er lange aussagekräftig bleiben soll.

In der Befehlszeile akzeptiert `--pack` dieselbe Datei. Siehe [Befehle zum Erstellen und Wiederholen](#capture-and-repeat-commands).

Im Terminal verwenden Sie `modelshot benchmark export NAME --out FILE`.

## Marketplace

### Seite „Marketplace“

Eine öffentliche Liste von Benchmarks aus der Community. Sie können die Beschreibungen ansehen und Benchmarks in Ihre Bibliothek herunterladen, kostenlos und ohne Konto.

Ein Benchmark besteht aus Fragen mit erwarteten Antworten. Um die Liste zu öffnen, wählen Sie **Marketplace** in der Seitenleiste oder drücken Sie Strg+4. Auch **Marketplace durchsuchen** auf der [Seite „Benchmarks“](#benchmarks-page) führt hierher.

Jede Zeile zeigt den Titel eines Benchmarks, den Autor, das Datum, die Sprache und eine kurze Beschreibung. In einem Marketplace mit Konten steht neben dem Autor der GitHub-Name der Person, die den Benchmark veröffentlicht hat, mit einem @ davor. Sind beide Namen gleich, steht nur der GitHub-Name da. Die Kennzeichnung **In Ihrer Bibliothek** markiert die bereits vorhandenen. Die neuesten stehen zuerst. Ein Benchmark mit mehreren Versionen hat nur eine Zeile, für die neueste Version. Sie zeigt den Tag der ersten Version und den der Aktualisierung. In einem schmalen Fenster zeigt sie nur die Aktualisierung, und der andere Tag erscheint, wenn Sie mit der Maus darauf zeigen. Wählen Sie eine Zeile, um den Benchmark [anzusehen](#benchmark-details).

| Spalte | Inhalt |
| --- | --- |
| **Fragen** | Die Zahl der Fragen, mit einem Kästchen für jede. Ein Umriss ist eine leichte Frage, eine schwache Füllung eine mittlere und eine kräftige Füllung eine schwere. In einem schmalen Fenster steht nur die Zahl, neben dem Datum. |
| **Downloads** | Die Downloads der letzten 30 Tage, mit einem Balken für jeden Tag. Ein Tag ohne Download zeigt nur die Linie, ein Tag vor der Veröffentlichung nur einen Punkt. Alle Zeilen haben dieselbe Skala, die über der ersten Zeile steht. Ein Balken, der die Skala übersteigt, hat nahe der Spitze eine Lücke, und die höchste Zahl steht daneben oder darüber. Zeigen Sie mit der Maus auf einen Balken, um Datum und Zahl zu lesen. |
| **Bewertung** | Der Durchschnitt und die Zahl der Bewertungen. Einen Durchschnitt gibt es ab 5 Bewertungen. |

Nur ein Marketplace mit Konten kennt Downloads und Bewertungen. Die Spalte **Bewertung** fehlt, bis jemand einen Benchmark bewertet hat. Downloads zeigen, wie oft ein Benchmark heruntergeladen wurde, nicht, wie gut er ist.

| Schaltfläche | Funktion |
| --- | --- |
| **Aktualisieren** | Ruft die öffentliche Liste sofort erneut ab. Dort steht **Wird geladen…**, bis die Liste eingetroffen ist. |
| **Erneut versuchen** | Erscheint, wenn die Liste nicht gelesen werden konnte, und ruft sie noch einmal ab. |
| **60 weitere anzeigen** | Erscheint unter den Zeilen, wenn mehr als 60 Benchmarks passen. Gegen Ende ist die Zahl kleiner. |
| **Benchmark veröffentlichen** | Öffnet das Formular, um [einen eigenen zu veröffentlichen](#publish-a-benchmark). |
| **Anmelden** oder **Ihr Konto** | Öffnet die Seite zum [Anmelden](#sign-in-to-a-marketplace) oder [Ihr Konto](#marketplace-account). |

Eine [eigene Liste](#share-your-own-benchmark) hat keine Konten, deshalb fehlen dort die letzten beiden.

Modelshot liest nichts aus dem Marketplace, bevor Sie diese Seite öffnen. Dann ruft es die Liste ab, wenn es noch keine hat oder die letzte älter als ein Tag ist. Die letzte Liste bleibt im Ordner `marketplace` im [Datenordner](#data-folder), sodass Sie die Seite auch ohne Verbindung lesen können. Sie können diesen Ordner jederzeit löschen. Sind Sie bei einem Marketplace angemeldet, werden Sie dadurch auf diesem Computer abgemeldet.

> Die Liste, die Dateien und die Bewertungen kommen von `api.modelshot.dev`, dem Server des Marketplace. Er sieht Ihre Netzwerkadresse und was Sie abrufen, und er zählt, wie oft jeder Benchmark an jedem Tag heruntergeladen wird, aber nicht, von wem. Beim Ansehen wird kein Schlüssel, Snapshot oder Benchmark von Ihnen gesendet.

| Meldung | Bedeutung |
| --- | --- |
| **Marketplace nicht verfügbar** | Die Liste konnte nicht gelesen werden, und es gibt keine frühere Kopie. Der Text darunter nennt den Grund. |
| **Prüfen Sie Ihre Internetverbindung und versuchen Sie es erneut.** | Die Adresse hat nicht geantwortet. Eine frühere Liste bleibt auf der Seite, mit einem Satz wie **Vor 1 Tag aktualisiert.** Nach 30 Tagen steht dort das Datum. |
| **Dieser Benchmark ist nicht veröffentlicht oder wurde entfernt.** | Die Adresse hat geantwortet, aber die Datei ist dort nicht vorhanden. |
| **Er hat zu viele Anfragen erhalten. Versuchen Sie es in einigen Minuten erneut.** | Warten Sie, bevor Sie die Schaltfläche erneut wählen. |
| **3 Benchmarks brauchen eine neuere Version von Modelshot.** | Diese fehlen in der Liste. Die anderen funktionieren wie gewohnt. |
| **Noch keine Einträge** | Die Liste wurde gelesen, enthält aber keinen Benchmark, den diese Version anzeigen kann. |

Ein Team kann eine eigene Liste führen. Setzen Sie dafür die Variable `MODELSHOT_MARKETPLACE` auf eine `https`-Adresse oder einen Ordner, bevor Sie die App starten. Statt **api.modelshot.dev** nennt die letzte Zeile der Seite dann die Website oder gibt an, dass die Liste aus einem Ordner auf diesem Computer stammt. [Eigenen Benchmark teilen](#share-your-own-benchmark) erklärt, wie Sie einen solchen Ordner anlegen.

Im Terminal zeigt `modelshot marketplace list` dieselbe Liste.

### Geteilte Benchmarks suchen

Filtert den Marketplace nach Text, Sprache und Thema. Das Filtern geschieht auf Ihrem Computer und sendet keine Anfragen.

| Bedienelement | Funktion | Anfangswert |
| --- | --- | --- |
| **Benchmarks durchsuchen** | Zeigt nur Benchmarks, die alle eingegebenen Wörter enthalten | Leer |
| **Alle Sprachen** | Zeigt nur Benchmarks mit Fragen in der gewählten Sprache | Alle Sprachen |
| **Alle Themen** | Zeigt nur Benchmarks zum gewählten Thema, etwa **Planung** | Alle Themen |
| **Neueste zuerst** | Ändert die Reihenfolge in **Meiste Downloads, 30 Tage**, **Meiste Downloads, gesamt** oder **Beste Bewertung**. Die Option erscheint nur bei einem Marketplace mit Konten, und **Beste Bewertung** nur, wenn es Bewertungen gibt. | Neueste zuerst |

Die Suche berücksichtigt Titel, Beschreibung, Autor, den englischen Namen der Sprache, Themen, Fähigkeiten und den Kurznamen jedes Benchmarks, nicht aber die Fragen. Reihenfolge, Groß- und Kleinschreibung und Akzente spielen keine Rolle, und ein Teil eines Wortes genügt. `sql english` findet zum Beispiel einen Benchmark über SQL auf Englisch, und `comprension` findet einen Titel mit dem spanischen Wort „comprensión“.

Die Zahl nach einer Sprache oder einem Thema gibt an, auf wie viele Benchmarks der ganzen Liste das zutrifft. Die anderen Filter ändern diese Zahl nicht. Die Themen mit den meisten Benchmarks stehen zuerst, und höchstens 40 werden angeboten. Jede Liste erscheint nur, wenn mehr als eine Sprache oder mehr als ein Thema zur Auswahl steht.

Die drei Filter wirken zusammen. Eine Zeile bleibt nur, wenn sie alle erfüllt. **Keine Treffer** heißt, dass das auf keinen Benchmark zutrifft. Verwenden Sie weniger Wörter, oder wählen Sie **Filter zurücksetzen**, um wieder alles zu sehen.

Die Filter bleiben erhalten, wenn Sie einen Benchmark ansehen und zurückkehren. Nach einem Neustart sind sie wieder leer.

In der Reihenfolge **Meiste Downloads, gesamt** steht in der Spalte **Downloads** die Gesamtzahl. Die Balken zeigen weiterhin die letzten 30 Tage.

Im Terminal verwenden Sie `modelshot marketplace list --search WORDS`, `--topic NAME`, `--language en` oder `--sort recent-downloads`.

### Details zum Benchmark

Zeigt Autor, Zahl und Schwierigkeit der Fragen, Downloads, Bewertungen, Lizenz und eine Beispielfrage eines Benchmarks, bevor Sie ihn herunterladen.

| Teil | Bedeutung |
| --- | --- |
| **Autor** | Der Name, den der Autor angegeben hat. Er wurde nicht geprüft. |
| **Veröffentlicht von** | Die Person auf GitHub, die den Benchmark eingesendet hat. |
| **Veröffentlicht am** | Der Tag der ersten Version. |
| **Version** | Die neueste Version. Gab es eine frühere, steht der Tag der Aktualisierung daneben. |
| **Fragen** | Die Zahl der Fragen und wie viele davon der Autor als leicht, mittel und schwer einstuft. Das sind die [Stufen](#difficulty) 1, 2 und 3. |
| **Downloads** | Wie oft der Benchmark in den letzten 30 Tagen und insgesamt heruntergeladen wurde. Jeder Balken ist ein Tag. Zeigen Sie mit der Maus darauf, um Datum und Zahl zu lesen. |
| **Bewertung** | Der Durchschnitt ab 5 Bewertungen und wie viele Personen jeweils einen, zwei, drei, vier oder fünf Sterne vergeben haben. |
| **Getestete Fähigkeiten** | Worum es in den Fragen geht, in den Worten des Autors. |
| **Beispielfrage** | Eine Frage, wie ein Modell sie erhält, ohne ihre Antwort. Eine lange Frage wird gekürzt. Die Schaltfläche neben dem Titel kopiert sie. |
| **Bewertungsart** | Wie die Antworten ihre Punkte erhalten. Ein Benchmark kann mehrere Arten verwenden. |

Unter **Details** steht der Rest:

| Zeile | Bedeutung |
| --- | --- |
| **Autor** | Der vollständige Text, wenn er für den Platz unter dem Titel zu lang ist. |
| **Sprache** | Die Sprache der Fragen. |
| **Themen** | Bis zu fünf Wörter, die der Autor gewählt hat. Danach lässt sich die Liste [filtern](#find-a-shared-benchmark). |
| **Fragen** | Einer von zwei Sätzen. **In jedem Snapshot dieselben.** heißt, dass ein erneuter Test alle Fragen wiederholt und keine neuen hinzufügt. **Jede hat Varianten, deshalb kann ein erneuter Test neue stellen.** heißt, dass es jede Frage in mehreren Varianten gibt. Sie erhalten dann auch einen [Score für neue Fragen](#fresh-score). |
| **Lizenz** | Was Sie mit dem Text tun dürfen. Siehe [Eigenen Benchmark teilen](#share-your-own-benchmark). Bedingungen, die für die Fragen vorher galten, gelten weiter und stehen ebenfalls hier. |
| **Früherer Autor** | Wer die Fragen vorher geschrieben hat, sofern die Datei es angibt. |
| **Größe** | Die Größe der Datei. |

Die Bewertungsarten sind dieselben, die Sie beim [Schreiben eines Benchmarks](#grading-method) wählen können:

| Unter „Bewertungsart“ | Was zählt |
| --- | --- |
| **Exakter Text** | Der gesamte Antworttext muss Zeichen für Zeichen der erwarteten Antwort entsprechen. |
| **JSON-Felder** | Die Antwort ist eine Liste benannter Werte, und jeder Wert zählt. |
| **Kurze Antwort** | Nur die endgültige Antwort zählt, ein Modell kann also vorher überlegen. |
| **Freitextantwort** | Sie oder ein Judge-Modell beurteilen jede Antwort anhand ihrer Kriterien. |

Was andere über den Benchmark geschrieben haben, steht unter **Bewertungen**. Mit einem Konto können Sie ihn dort auch [bewerten](#rate-a-shared-benchmark). Eine [eigene Liste](#share-your-own-benchmark) hat keine Konten, deshalb fehlen dort **Veröffentlicht von**, **Downloads**, **Bewertung** und **Bewertungen**.

- **Alle Fragen ansehen** öffnet jede Frage mit ihrer erwarteten Antwort in der [Vorschau](#preview-a-benchmark). Ist der Benchmark nicht in Ihrer Bibliothek, lädt Modelshot die Datei dafür herunter und behält sie nicht. **Zurück** führt wieder auf diese Seite.
- **Herunterladen** fügt den Benchmark Ihrer Bibliothek hinzu. Siehe [Geteilten Benchmark herunterladen](#download-a-shared-benchmark).
- **Problem melden** informiert die Moderation über eine falsche Antwort, kopierten Text oder private Daten. Siehe [Geteilten Benchmark melden](#report-a-shared-benchmark). Bei einer eigenen Liste fehlt die Schaltfläche.
- **Zurück** führt zur Liste zurück.

Modelshot prüft, ob die Datei unversehrt ist. Es kann nicht prüfen, ob jede Antwort richtig ist, ob eine Frage fair ist oder ob der Text dem Autor gehört. Lesen Sie die Fragen, bevor Sie sich auf einen Score verlassen.

Im Terminal verwenden Sie `modelshot marketplace show NAME`, und `modelshot marketplace ratings NAME` für die Sterne und die Kommentare.

### Geteilten Benchmark herunterladen

Prüft die Datei anhand des Eintrags im Marketplace und fügt den Benchmark Ihrer Bibliothek hinzu. Das Herunterladen startet keinen Durchlauf.

1. Öffnen Sie den Benchmark im Marketplace und wählen Sie **Herunterladen**. Auf der Schaltfläche steht **Wird heruntergeladen…**, bis die Datei eingetroffen ist. Sie können die Seite währenddessen verlassen. Schlägt der Download dann fehl, nennt die Meldung den Benchmark: **Nicht in Ihrer Bibliothek gespeichert: Reading SQL queries.**
2. Danach erscheint die Meldung **ist in Ihrer Bibliothek**, die mit dem Titel des Benchmarks beginnt.
3. Wählen Sie **In neuem Snapshot verwenden**. Diese Schaltfläche steht jetzt an der Stelle von **Herunterladen**. Sie öffnet [Neuer Snapshot](#new-snapshot) mit diesem Benchmark. Sie wählt kein Modell, erteilt keine Autorisierung und sendet keine Frage.

Danach funktioniert der Benchmark ohne Verbindung. Sie finden ihn auch unter [Ihre Bibliothek](#your-library).

Bevor Modelshot etwas speichert, vergleicht es die Prüfsumme der Datei mit der in der Liste. Eine Prüfsumme ist ein Code, an dem sich eine geänderte Datei erkennen lässt. Die Datei darf höchstens 4 MiB groß sein, muss zu ihrer Beschreibung passen und dieselben Prüfungen bestehen wie ein [importierter Benchmark](#import-a-benchmark). Sie enthält Fragen, Antworten und Bewertungsregeln, nie ein Programm.

**Terminalbefehl** auf derselben Seite ist der Befehl, der diesen Benchmark im Terminal herunterlädt. Die Schaltfläche daneben kopiert ihn. Öffnen Sie darunter **Name und Prüfung**, um drei Angaben zu sehen:

- Der Kurzname, etwa `read-sql`. Die [Befehlszeile](#marketplace-commands) verwendet ihn, und Ihre Bibliothek und Ihre Snapshots zeigen ihn statt des Titels.
- Die Version.
- **SHA-256**, die Prüfsumme aus der Liste.

Mit der Prüfsumme lässt sich eine beschädigte oder ausgetauschte Datei erkennen. Sie beweist nicht, wer den Benchmark geschrieben hat.

Veröffentlicht der Autor eine neue Version, bietet die Seite wieder **Herunterladen** an. Die neue Version wird ein zweiter Eintrag in Ihrer Bibliothek, und die alte bleibt. Zwei Snapshots lassen sich nur vergleichen, wenn beide dieselbe Version verwendet haben. Behalten Sie die alte deshalb, solange Sie sie wiederholen wollen.

| Meldung | Lösung |
| --- | --- |
| **er weicht von dem in der Liste ab. Aktualisieren Sie die Liste und versuchen Sie es erneut.** | Gehen Sie zurück, wählen Sie **Aktualisieren** und laden Sie den Benchmark erneut herunter. Erscheint die Meldung wieder, ist die Datei nicht die, die die Liste beschreibt. Verwenden Sie sie nicht. |
| **sein Inhalt weicht von seiner Beschreibung ab.** | Verwenden Sie ihn nicht, und [melden Sie ihn](#report-a-shared-benchmark). |
| **die Datei ist größer als erwartet.** | Wie oben. Es wurde nichts gespeichert. |
| **er braucht eine neuere Version von Modelshot.** | Installieren Sie eine neuere Version. |
| **Prüfen Sie Ihre Internetverbindung und versuchen Sie es erneut.** | Es wurde nichts gespeichert. Wählen Sie später erneut **Herunterladen**. |

> Ein Durchlauf mit einem Cloud-Anbieter sendet die Fragen des Benchmarks an diesen Anbieter und kann Geld kosten. Beim Herunterladen selbst geschieht weder das eine noch das andere.

Im Terminal verwenden Sie `modelshot marketplace get NAME`.

### Eigenen Benchmark teilen

Geben Sie einen eigenen Benchmark als Datei weiter, oder nehmen Sie ihn in eine Liste auf, die ein Team liest. Modelshot veröffentlicht ihn nie für Sie. Ohne Ihr Zutun wird also nichts öffentlich.

Es gibt drei Möglichkeiten:

- **Der Marketplace.** Alle, die ihn verwenden, können Ihren Benchmark finden, und Sie veröffentlichen ihn in der App. Siehe [Benchmark veröffentlichen](#publish-a-benchmark).
- **Eine Datei für Personen, die Sie kennen.** Öffnen Sie den Benchmark in [Ihrer Bibliothek](#your-library) und wählen Sie dann **Kopie weitergeben** und **Benchmark exportieren…**. Senden Sie die Datei auf beliebigem Weg. Die anderen öffnen sie mit **Benchmark importieren…**. Siehe [Benchmark exportieren](#export-a-benchmark).
- **Eine eigene Liste.** Ein Ordner auf einem gemeinsamen Laufwerk oder einem Webserver funktioniert als Marketplace. Die Schritte stehen unten.

Für eine eigene Liste brauchen Sie die [Befehlszeile](#command-line-basics):

1. Exportieren Sie den Benchmark. Lesen Sie noch einmal alle seine Fragen, Antworten, Erklärungen und Kriterien.
2. Legen Sie einen leeren Ordner für die Liste an, zum Beispiel `my-marketplace`.
3. Beschreiben Sie den Benchmark mit `modelshot marketplace prepare`. Sie geben einen Titel, eine Zusammenfassung, Themen, Ihren Namen als Autor und eine Lizenz an.
4. Fügen Sie die beschriebene Datei mit `modelshot marketplace accept` hinzu. Der Benchmark steht dann in der Liste.
5. Teilen Sie den anderen mit, dass sie `MODELSHOT_MARKETPLACE` auf den Ordner oder seine `https`-Adresse setzen sollen. Sie finden den Benchmark dann unter **Marketplace**.

[Befehle für den Marketplace](#marketplace-commands) enthält ein Beispiel und alle Optionen.

Die Lizenz legt fest, was andere mit Ihrem Text tun dürfen. Wählen Sie eine dieser fünf:

| Lizenz | Was sie erlaubt |
| --- | --- |
| `CC-BY-4.0` | Alle dürfen ihn verwenden und ändern, wenn sie den Autor nennen. Das ist der Standard. |
| `CC0-1.0` | Alle dürfen ihn ohne Bedingungen verwenden und ändern. |
| `CC-BY-SA-4.0` | Wie die erste, und geteilte Änderungen brauchen dieselbe Lizenz. |
| `MIT` | Für Software gedacht. Der Copyright-Hinweis muss erhalten bleiben. |
| `Apache-2.0` | Für Software gedacht, mit der Erlaubnis, Patente zu nutzen. |

Lizenzieren Sie nur Text, den Sie geschrieben haben oder weitergeben dürfen. Nennt die Datei bereits einen Autor oder eine Lizenz, behält Modelshot diese Angaben neben Ihren bei. **Privat** und **Ursprüngliche Bedingungen prüfen** sind keine Lizenzen, deshalb ersetzt Ihre Lizenz sie.

> Alle, die die Liste lesen können, können jede Frage, erwartete Antwort und Erklärung und jedes Kriterium lesen, ebenso Ihren Namen als Autor, die Quelle und die Bedingungen. Heruntergeladene Kopien bleiben bei den anderen, auch wenn Sie den Benchmark entfernen.

Ihre Snapshots, Ergebnisse, Schlüssel und anderen Benchmarks sind nicht Teil der Datei. `prepare` lehnt Text ab, der wie ein API-Schlüssel aussieht, und weist auf E-Mail-Adressen und Ordner eines persönlichen Computers hin. Der Befehl kann nicht alles Private finden. Lesen Sie den Text deshalb selbst.

Beachten Sie vor dem Teilen zwei Punkte:

- Die Antworten eines öffentlichen Benchmarks können in das Training eines Modells gelangen. Der Benchmark misst dann Erinnerung. Veröffentlichen Sie keinen Test, der lange aussagekräftig bleiben soll.
- Mit einem anderen Autorennamen oder anderen Bedingungen wird die geteilte Kopie zu einem eigenen Benchmark. Ihre Snapshots lassen sich nicht mit Snapshots Ihrer ersten Datei vergleichen. Laden Sie die geteilte Kopie herunter und verwenden Sie von da an diese.

Im Terminal beschreibt `modelshot marketplace prepare BENCHMARK` einen Benchmark und schreibt die Datei, die eine Liste veröffentlicht. `modelshot marketplace accept` fügt sie einem Ordner hinzu. `modelshot marketplace publish` sendet sie an einen Marketplace mit Konten, wie das nächste Kapitel erklärt.

## Benchmarks veröffentlichen und bewerten

Mit einem Konto im Marketplace veröffentlichen Sie eigene Benchmarks, bewerten die von anderen und sehen Ihre Meldungen. Dieses Kapitel reicht von der ersten Anmeldung bis zur Arbeit der Moderation. Um einen Benchmark zu finden, zu lesen und herunterzuladen, brauchen Sie nie ein Konto.

Bei einer [eigenen Liste](#share-your-own-benchmark) gibt es keine Konten, deshalb fehlen dort die Schaltflächen dieses Kapitels. Die Benchmarks der Liste können Sie trotzdem finden und herunterladen.

### Bei einem Marketplace anmelden

Sie melden sich mit Ihrem GitHub-Konto an, auf der Website von GitHub und mit einem kurzen Code. Modelshot sieht Ihr Passwort nie.

1. Wählen Sie auf der Seite **Marketplace** die Schaltfläche **Anmelden** und dann **Weiter mit GitHub**. Ein Code erscheint.
2. Wählen Sie **Code kopieren und GitHub öffnen**. Ihr Browser öffnet `https://github.com/login/device`. Fügen Sie den Code dort ein.
3. GitHub zeigt, welche App anfragt. Fahren Sie nur fort, wenn dort **Modelshot Marketplace** steht und Sie die Anmeldung gerade selbst gestartet haben. Die App fragt nur nach Ihren öffentlichen Daten.
4. Kehren Sie zu Modelshot zurück. Die Seite geht von selbst weiter.

> Geben Sie nie einen Code ein, den Ihnen jemand geschickt hat. Damit wäre diese Person mit Ihrem Konto angemeldet.

Der Marketplace erhält Ihren GitHub-Namen sowie die ID und das Erstellungsdatum Ihres Kontos. Andere sehen Ihren Namen neben dem, was Sie veröffentlichen und bewerten. Lehnt GitHub den Code ab oder ist er abgelaufen, wählen Sie erneut **Weiter mit GitHub**, um einen neuen zu erhalten.

Sie bleiben 90 Tage angemeldet, auch im Terminal auf demselben Computer. Die Anmeldung ist eine private Datei im Ordner `marketplace` in Ihrem [Datenordner](#data-folder). Sie wird nur an den Marketplace gesendet, der sie ausgestellt hat. Nach einer Anmeldung im Terminal wählen Sie in einem geöffneten Fenster **Anmelden** oder **Aktualisieren**, um dieselbe Anmeldung zu verwenden.

**Abmelden** unter **Ihr Konto** beendet die Anmeldung auf diesem Computer, auch ohne Verbindung. Nicht gesendete Veröffentlichungen, Bewertungen und Meldungen werden dabei verworfen. Sind welche vorhanden, fragt Modelshot vorher nach. Sind Sie auf mehreren Computern angemeldet, weist die Seite darauf hin und bietet **Überall abmelden** an. Verwenden Sie das, wenn ein Computer verloren geht oder auch andere ihn benutzen. Trifft die Antwort nicht ein, weist die Seite darauf hin, dass der Vorgang möglicherweise trotzdem ausgeführt wurde, und ruft Ihr Konto erneut ab, um den aktuellen Stand zu zeigen.

Im Terminal: `modelshot marketplace login`, `modelshot marketplace logout` und `modelshot marketplace logout --everywhere`.

### Marketplace-Konto

Die Seite mit Ihrem Konto zeigt die Benchmarks, Bewertungen und Meldungen, die im Marketplace Ihren Namen tragen. Dort können Sie sie auch zurücknehmen.

Wählen Sie **Ihr Konto** auf der Seite **Marketplace**. Dort stehen bis zu drei Listen:

- **Ihre Benchmarks** enthält jede Version, die Sie gesendet haben, mit ihrem Stand. **Wartet auf Freigabe** heißt, dass eine Person sie noch lesen muss. Bei **Von der Moderation ausgeblendet** steht der Grund dabei.
- **Ihre Bewertungen** enthält Ihre Sterne und Kommentare.
- **Ihre Meldungen** enthält die Meldungen, die Sie mit Ihrem Namen gesendet haben, und zeigt, ob die Moderation sie geschlossen hat.

**Löschen…** neben einer Bewertung oder einer Meldung fragt vor dem Löschen nach. Bei einer Bewertung, die die Moderation ausgeblendet hat, steht stattdessen **Kommentar löschen…**. Die ausgeblendeten Sterne bleiben dann erhalten.

**Zurückziehen…** nimmt eine Version zurück. Niemand kann sie dann mehr herunterladen, aber Kopien, die andere haben, bleiben bei ihnen. Eine Version, die öffentlich war, bleibt in Ihrer Liste und lässt sich nicht wiederverwenden. Eine Korrektur braucht also eine höhere Versionsnummer, etwa 1.1 nach 1.0. Auch eine Bewertung, die die Moderation ausgeblendet hat, bleibt in der Liste, nachdem Sie sie gelöscht haben.

**Konto löschen** entfernt sofort und endgültig Ihren Namen, Ihre Bewertungen und jeden Benchmark, den Sie dort veröffentlicht haben. Die Namen von Benchmarks, die öffentlich waren, bleiben vergeben, auch für Sie, damit sich niemand für Sie ausgeben kann. Auf diesem Computer ändert sich nichts. **Verbleibende Daten** öffnet die Seite des Marketplace, die auflistet, was bleibt. Trifft keine Antwort ein, fragt Modelshot Ihr Konto erneut ab. Gibt es das Konto nicht mehr, öffnet sich die Seite **Anmelden** mit der Warnung, dass beim Anmelden ein neues Konto entstehen würde.

Hat die Moderation Ihr Konto geschlossen, können Sie es weiterhin sehen und löschen, was darin ist. Veröffentlichen oder bewerten können Sie nicht mehr. Wie Sie widersprechen, steht auf der Seite mit den Nutzungsbedingungen.

Im Terminal: `modelshot marketplace account`, `modelshot marketplace withdraw NAME VERSION` und `modelshot marketplace delete-account`.

### Benchmark veröffentlichen

Beim Veröffentlichen kommt einer Ihrer Benchmarks in den Marketplace. Dort können alle jede Frage und jede Antwort lesen, ihn herunterladen und ihn bewerten.

Nichts verlässt diesen Computer, bevor Sie am Ende **Veröffentlichen** wählen.

> Kopien, die andere heruntergeladen haben, bleiben bei ihnen. Lesen Sie Ihre Fragen noch einmal, bevor Sie veröffentlichen, und achten Sie auf Namen, Adressen und Text, der Ihrem Arbeitgeber oder Ihren Kunden gehört.

1. Speichern Sie den Benchmark in [Ihrer Bibliothek](#your-library).
2. Wählen Sie auf der Seite **Marketplace** die Schaltfläche **Benchmark veröffentlichen** und dann den Benchmark aus der Liste. **Im Marketplace veröffentlichen…** unter **Kopie weitergeben** bei einem Benchmark führt zum selben Formular.
3. Beschreiben Sie ihn. Gesucht wird im Titel, in dem Satz darüber, was er testet, und in den Themen.
4. Wählen Sie, was andere damit tun dürfen, setzen Sie beide Häkchen und wählen Sie **Veröffentlichen**.

| Feld | Erlaubte Eingabe |
| --- | --- |
| **Titel** | 3 bis 80 Zeichen, ohne Leerzeichen am Anfang oder Ende. Kein anderer Benchmark darf denselben haben. |
| **Beschreibung** | 20 bis 280 Zeichen |
| **Themen, durch Kommas getrennt** | 1 bis 5, etwa `math, everyday life` |
| **Sprache der Fragen** | Die Sprache, in der sie geschrieben sind. Anfangs steht dort Englisch, und andere filtern danach. |
| **Autor, für alle sichtbar** | Ein Name Ihrer Wahl. Ihr GitHub-Name erscheint in jedem Fall als Herausgeber. |
| **Lizenz** | Was andere mit dem Text tun dürfen. Siehe [die fünf, die Sie wählen können](#share-your-own-benchmark). |
| **Name** und **Version** | Buchstaben ohne Akzente und Umlaute, Ziffern, Bindestriche, Unterstriche und Punkte. Der Name gehört Ihnen, sobald der Benchmark veröffentlicht ist. |

**Prüfen Sie Folgendes.** listet E-Mail-Adressen, persönliche Pfade und Text auf, der wie ein Schlüssel aussieht. Ein Schlüssel verhindert die Veröffentlichung. Das gilt auch für einen API-Schlüssel, den Sie seit dem Start von Modelshot eingegeben haben, gleich wie er aussieht. Den Rest müssen Sie selbst beurteilen. Keine Prüfung findet alles.

Nennt der Benchmark einen anderen Autor oder andere Bedingungen, bleiben diese Herkunftsangaben in der Datei, und das Formular weist darauf hin. Setzen Sie das Häkchen bei **Das ist mein eigenes Werk** nur, wenn auch der frühere Name Ihrer ist.

Bis eine Person einen Ihrer Benchmarks freigegeben hat, wartet alles, was Sie senden, höchstens drei Versionen gleichzeitig. Die Antwort finden Sie unter **Ihr Konto**. Danach erscheinen neue Benchmarks sofort, außer wenn die Moderation schon einmal etwas von Ihnen oder dieselben Fragen ausblenden musste.

Eine veröffentlichte Version ändert sich nie. Um sie zu korrigieren, veröffentlichen Sie den Benchmark erneut unter demselben Namen mit einer höheren Versionsnummer, etwa 1.1 nach 1.0. Ein Konto kann an einem Tag 10 Versionen veröffentlichen und insgesamt 10 MB belegen. Eine einzelne Datei kann bis zu 1 MB groß sein.

Im Terminal: `modelshot marketplace prepare` schreibt die Datei, und `modelshot marketplace publish` sendet sie. Siehe [Befehle für das Marketplace-Konto](#marketplace-account-commands).

### Geteilten Benchmark bewerten

Geben Sie einem Benchmark einen bis fünf Sterne und sagen Sie in wenigen Worten, was gut oder falsch war. Ihre Bewertung hilft anderen bei der Auswahl. Sie ist mit Ihrem GitHub-Namen öffentlich.

Öffnen Sie auf der Seite **Marketplace** einen Benchmark und gehen Sie nach unten zu **Bewertungen**. Wählen Sie die Sterne, schreiben Sie auf Wunsch einen Kommentar mit bis zu 500 Zeichen, und wählen Sie **Bewertung veröffentlichen**. Sie können Ihre Bewertung jederzeit ändern. **Löschen…** fragt vor dem Löschen nach.

- Bewerten Sie nur Benchmarks, die Sie verwendet haben. Die Sterne gelten den Fragen, nicht dem Modell, das sie beantwortet hat.
- Ihren eigenen Benchmark können Sie nicht bewerten.
- Ihr GitHub-Konto muss mindestens 30 Tage alt sein.
- Die Moderation kann einen Kommentar ausblenden, der gegen die Nutzungsbedingungen verstößt. An seiner Stelle und unter **Ihr Konto** sehen Sie dann den Grund.

Die Liste der Benchmarks zeigt eine neue Bewertung innerhalb von etwa zehn Minuten. Einen Durchschnitt gibt es ab 5 Bewertungen, weil eine einzige wenig aussagt. **Beste Bewertung** stellt Benchmarks mit weniger als 5 ans Ende. Bei den übrigen berücksichtigt diese Reihenfolge auch, wie viele Bewertungen es gibt. Wenige sehr gute wiegen deshalb weniger als viele gute.

Bewertungen sind Meinungen. Lesen Sie die Fragen selbst, bevor Sie sich auf einen Score verlassen.

Im Terminal: `modelshot marketplace rate`, `modelshot marketplace unrate` und `modelshot marketplace ratings`.

### Geteilten Benchmark melden

Melden Sie der Moderation eine falsche Antwort, kopierte Inhalte, private Daten oder etwas Schädliches. Das geht ohne Konto, und der Herausgeber erfährt nicht, von wem die Meldung kommt.

Öffnen Sie den Benchmark auf der Seite **Marketplace**, wählen Sie am Ende **Problem melden**, geben Sie den Grund an und schreiben Sie, was nicht stimmt. Nennen Sie die Frage, damit sie sich finden lässt. **Meldung senden** ist ab 10 Zeichen verfügbar.

Sind Sie angemeldet, trägt Ihre Meldung Ihren GitHub-Namen, den nur die Moderation sieht. Entfernen Sie das Häkchen bei **Mit meinem GitHub-Namen senden**, um ihn wegzulassen. Eine Meldung mit Ihrem Namen können Sie unter **Ihr Konto** löschen. Eine ohne Namen lässt sich nicht löschen, weil niemand feststellen kann, dass sie von Ihnen ist.

Jede Meldung wird von einer Person gelesen. Eine beantwortete Meldung wird 90 Tage später gelöscht.

Bei einer eigenen Liste gibt es keine solche Schaltfläche. Wenden Sie sich dort an die Person, die sie führt.

Im Terminal: `modelshot marketplace report` und `modelshot marketplace unreport`.

### Seite „Moderation“

Die Moderation liest neue Benchmarks, bevor sie erscheinen, und beantwortet die Meldungen anderer. Sonst sieht niemand diese Seite.

Wählen Sie **Moderation** unter **Ihr Konto**. Die Seite hat zwei Listen.

**Warten auf Freigabe** enthält alles von Konten ohne freigegebenen Benchmark. Spätere Benchmarks eines Kontos warten hier nur, wenn die Moderation schon einmal etwas von diesem Konto oder dieselben Fragen ausblenden musste. **Alle Fragen ansehen** öffnet einen Benchmark, und erst dann können Sie **Freigeben** wählen. Damit wird genau die Datei veröffentlicht, die Sie gelesen haben. Hat der Herausgeber sie in der Zwischenzeit geändert, weist die Seite darauf hin, und Sie lesen sie erneut. Sie können keinen Benchmark freigeben, dessen Titel oder Fragen ein anderer öffentlicher Benchmark schon hat. **Ablehnen…** fragt nach dem Grund, und Modelshot kann die Ablehnung nicht rückgängig machen.

**Meldungen** enthält die offenen Meldungen. Die zur selben Version sind zusammengefasst. **Ausblenden…** nimmt den Benchmark aus dem Marketplace und schließt die offenen Meldungen zu den ausgeblendeten Versionen. Wählen Sie **Alle Versionen ausblenden**, wenn das Problem in allen steckt. **Meldungen schließen** beantwortet sie und ändert sonst nichts.

Modelshot kann das Ausblenden nicht rückgängig machen. Ein ausgeblendeter Benchmark kommt nur zurück, wenn sein Herausgeber eine korrigierte Version sendet und Sie sie freigeben.

**Ausblenden…** neben einer Bewertung im Marketplace blendet diese eine aus. Auch das kann Modelshot nicht rückgängig machen.

Ein Grund hat mindestens 10 Zeichen, und die betroffene Person liest ihn. Sagen Sie, was nicht stimmt und wie es richtig wäre.

**Konto schließen…** blendet alles aus, was ein Konto veröffentlicht und bewertet hat, und schließt die offenen Meldungen dazu. Die Person kann nicht mehr teilnehmen. Modelshot kann das nicht rückgängig machen. Verwenden Sie es bei wiederholtem oder schwerem Missbrauch. Ihr eigenes Konto können Sie hier nicht schließen.

Im Terminal: `modelshot marketplace moderate` mit `list`, `read`, `approve`, `hide`, `ratings`, `hide-rating`, `close-reports` und `close-account`.

## Benchmark erstellen

Erstellen Sie einen Benchmark aus eigenen Fragen und erwarteten Antworten. Modelshot führt ihn aus, bewertet die Antworten und wiederholt ihn bei jedem erneuten Test.

Eine Frage und ihre Antwort genügen. Alles andere hat einen brauchbaren Anfangswert, den Sie später ändern können. [Benchmark-Editor](#benchmark-editor) führt Sie Schritt für Schritt durch einen ersten Benchmark.

### Neuer Benchmark

Wählen Sie die Bewertungsart, die zu den meisten Ihrer Fragen passt, importieren Sie Fragen aus einer Tabelle oder beginnen Sie mit einem Beispiel.

Sie erreichen die Seite mit **Neuer Benchmark** auf der [Seite „Benchmarks“](#benchmarks-page). Drei andere Wege führen ebenfalls hierher: **Neuen Benchmark erstellen** unter **Eigener** in einem neuen Snapshot, **Eigene Fragen schreiben** auf einer leeren Seite **Snapshots** oder bei den offenen [ersten Schritten](#first-steps) und **Neuer Benchmark** in der [Suche](#search).

Unter **Bewertungsart** gibt es drei Möglichkeiten:

| Auswahl | Geeignet, wenn | Prüfung der Antworten |
| --- | --- | --- |
| **Kurze Antworten** | Die Antwort ist ein Wort, eine Zahl oder ein Buchstabe, etwa `Paris`, `85` oder `B` | **Kurze Antwort** |
| **Freitextantworten** | Sie verlangen einen Aufsatz, eine Zusammenfassung, eine Übersetzung oder eine E-Mail | **Freitextantwort** |
| **JSON-Antworten** | Ein anderes Programm liest die Antwort, oder Sie wollen mehrere Werte auf einmal | **JSON-Felder** |

Die erste Möglichkeit passt zu den meisten Fragen. Sie macht am wenigsten Arbeit, weil Modelshot jede Antwort für Sie prüft.

Die Auswahl legt nur fest, wie die erste Frage geprüft wird. Unter [Bewertungsart](#grading-method) können Sie die Art für jede Frage ändern. Dort gibt es auch **Exakter Text**.

Unter **Import oder Beispiel** gibt es zwei weitere Möglichkeiten:

| Auswahl | Was sich öffnet |
| --- | --- |
| **Fragen aus einer Tabelle einfügen** | Eine Seite für zwei Spalten, die Frage und ihre Antwort, oder für eine CSV-Datei. Siehe [Aus einer Tabelle importieren](#import-from-a-spreadsheet). Die Fragen werden als kurze Antwort geprüft. |
| **Beispiel bearbeiten** | Ein Benchmark mit dem Namen **Everyday questions** und drei Fragen mit ihren Antworten. Lesen Sie sie, ersetzen Sie sie durch eigene, oder speichern Sie sie unverändert, um zu sehen, wie es funktioniert. |

Um Fragen einzufügen, deren Antworten Sie selbst beurteilen wollen, wählen Sie zuerst **Freitextantworten** und dann **Aus einer Tabelle einfügen** im Formular, das sich öffnet. In der zweiten Spalte steht dann, was eine gute Antwort leisten muss.

**Zurück** führt zur Liste der Benchmarks. Gibt es einen Entwurf, der noch nicht gespeichert ist, erscheint er anstelle dieser Seite. Speichern oder verlassen Sie ihn, bevor Sie einen neuen beginnen.

Im Terminal schreibt `modelshot benchmark new --out quiz.json` eine Fragendatei, die Sie in Ihrem eigenen Editor ausfüllen.

### Benchmark-Editor

Hier bearbeiten Sie den Namen, die Fragen, die erwarteten Antworten und die Bewertungsarten eines Benchmarks. An ein Modell wird nichts gesendet.

Gehen Sie diese Schritte einmal mit dem Beispiel durch. Sie kosten nichts.

1. Wählen Sie auf der Seite **Benchmarks** die Schaltfläche **Neuer Benchmark**, dann **Kurze Antworten**.
2. Füllen Sie **Name** aus, zum Beispiel mit `Delivery desk`.
3. Fügen Sie unter **Frage** den ersten Text von unten ein. Geben Sie unter **Richtige Antwort** `Wednesday` ein.
4. Geben Sie unter **Antwort ausprobieren** `The answer is: wednesday.` ein. Dann erscheint **Richtig. Volle Punktzahl.**
5. Wählen Sie **Frage hinzufügen**. Fügen Sie den zweiten Text von unten ein und geben Sie `135` als richtige Antwort ein.
6. Wählen Sie **Benchmark speichern**. Fehlt etwas, [nennt die Seite es und führt Sie dorthin](#save-a-benchmark).
7. Wählen Sie **In neuem Snapshot verwenden**. Nehmen Sie **Simulation** als Anbieter und **Alle richtig** unter **Simulierte Antworten**. Wählen Sie dann **Snapshot erstellen**. Das ist kostenlos und sendet nichts. Jede Antwort ist richtig, weil die Simulation Ihre kopiert. Das beweist, dass der Benchmark funktioniert, nicht, dass Ihre Antworten richtig sind.
8. Um ein echtes Modell zu messen, erstellen Sie einen weiteren Snapshot mit einem anderen [Anbieter](#provider). Sie sehen die Fragen, bevor etwas gesendet wird.

Die erste Frage:

```
A parcel leaves on Friday and arrives 3 working days later.
The day it leaves does not count.
Saturday and Sunday are not working days.
On which weekday does it arrive?
```

Die zweite Frage:

```
Ana orders 3 chairs at 40 euros each. Delivery costs 15 euros.
What does she pay in euros? Give the number without the unit.
```

Die Seite heißt **Neuer Benchmark**, solange Sie einen neuen schreiben, und **Benchmark bearbeiten**, wenn Sie einen vorhandenen ändern. Sie hat diese Teile:

| Teil | Funktion |
| --- | --- |
| **Name** | Benennt den Benchmark in Ihrer Bibliothek, in einem neuen Snapshot und in den Ergebnissen. |
| **Fragen** | Eine Zeile für jede Frage. Wählen Sie eine Zeile, um sie zu öffnen oder zu schließen. Ihr Name ist die erste Zeile der Frage. |
| **Nach oben** | Der Pfeil in einer Zeile verschiebt die Frage um einen Platz nach oben. Ein Snapshot stellt die Fragen in dieser Reihenfolge. |
| **Entfernen** | Das Kreuz in einer Zeile nimmt die Frage heraus. **Rückgängig** unter der Liste bringt sie an ihren Platz zurück. Sie können mehrere zurückholen, die letzte zuerst. |
| **Frage hinzufügen** | Fügt am Ende eine leere Frage hinzu und öffnet sie. Sie wird wie die Frage davor geprüft. |
| **Aus einer Tabelle einfügen** | Fügt [viele Fragen auf einmal](#import-from-a-spreadsheet) hinzu. |
| **Weitere Optionen** | Enthält [Version und Herkunftsangaben](#version-and-credits) und [Varianten einer Frage](#question-versions). |

Ein Name in der Datei kann Buchstaben von A bis Z, Ziffern, Bindestriche, Unterstriche und Punkte haben, zusammen bis zu 64 Zeichen. Sie können jeden Namen eingeben. Muss er anders geschrieben werden, zeigt die Zeile darunter, wie, zum Beispiel **Er wird als „Historia-de-Espana“ angezeigt.** für `Historia de España`.

Bearbeiten Sie einen Benchmark mit zwei oder mehr Fragen, hat jede Zeile ein Kästchen. Nur Fragen mit einem Häkchen kommen in die neue Version. **Alle auswählen** und **Auswahl aufheben** ändern alle Kästchen auf einmal, und die Anzahl daneben, etwa **3 von 3 ausgewählt**, zeigt das Ergebnis. Eine Frage ohne Häkchen bleibt im Entwurf und wird nicht auf Fehler geprüft. Eine Meldung nennt die Zahl der Fragen, die in der neuen Version fehlen. Die frühere Version behält jede Frage.

Ein Benchmark kann bis zu 50 Fragen haben. Bei 50 verschwinden die Schaltflächen, die weitere hinzufügen.

Wie viele Fragen brauchen Sie? Jede wiegt gleich viel. Bei 2 Fragen kostet ein Fehler also die Hälfte des Scores, bei 20 Fragen 5 Punkte von 100. Wenn Sie [zwei Snapshots vergleichen](#interpreting-score-changes), können weniger als 6 Fragen nie zeigen, dass eine Änderung durch Zufall unwahrscheinlich ist. Ein Unsicherheitsbereich für die Änderung erfordert mindestens 12 Fragen. Planen Sie also 12 oder mehr.

> Ein Entwurf ist erst gespeichert, wenn Sie den Benchmark speichern. Er bleibt erhalten, wenn Sie andere Seiten öffnen. Wählen Sie mit nicht gespeicherten Änderungen **Zurück**, erscheint **Nicht gespeicherte Änderungen verwerfen?** Mit **Weiter bearbeiten** machen Sie weiter, mit **Entwurf verwerfen** geben Sie ihn auf. Auch wenn Sie das Fenster schließen, fragt Modelshot nach. Siehe [Modelshot schließen](#closing-modelshot).

Im Terminal schreibt `modelshot benchmark edit NAME --out quiz.json` die Fragen in eine Fragendatei, die Sie in Ihrem eigenen Editor ändern, und `modelshot benchmark save quiz.json` speichert sie.

### Frage und Antwort

Jede Frage hat einen Prompt, eine erwartete Antwort und auf Wunsch eine Erklärung. Nur der Prompt wird an das Modell gesendet.

**Frage** ist alles, was das Modell bekommt, zusammen mit einem [System-Prompt](#system-prompt), wenn Sie einen festlegen. Das Modell weiß nichts über Sie, Ihre anderen Fragen oder frühere Durchläufe. Eine gute Frage:

- Nennt alle nötigen Angaben mit ihren Einheiten.
- Hat eine richtige Antwort, die Sie selbst geprüft haben.
- Sagt, wie gerundet wird, was bei einem Gleichstand gilt und in welchem Format die Antwort stehen soll.
- Ähnelt der Arbeit, die das Modell für Sie tun soll.
- Ist so schwer, dass manche Modelle daran scheitern. Ist jede Antwort richtig, kann ein besseres Modell das nicht zeigen.

Zum Beispiel ist `When does the parcel arrive?` schwach, weil das Modell nicht weiß, wann das Paket abging. `A parcel leaves on Friday and arrives 3 working days later. On which weekday does it arrive?` lässt sich beantworten.

Der Name des zweiten Felds hängt davon ab, [wie die Antwort geprüft wird](#grading-method):

| Feld | Verwendet bei | Was Sie eingeben |
| --- | --- | --- |
| **Richtige Antwort** | **Kurze Antwort** | Nur die Antwort, in einer Zeile, etwa `Wednesday` oder `135` |
| **Exakte Antwort** | **Exakter Text** | Den ganzen Antworttext, Zeichen für Zeichen |
| **Richtige Antwort, als JSON** | **JSON-Felder** | Ein JSON-Objekt, etwa `{"city": "Paris"}` |
| **Referenzantwort (optional)** | **Freitextantwort** | Ein Beispiel, das der beurteilenden Person hilft |

Modelshot vergleicht jede Antwort mit diesem Text, außer im letzten Fall, in dem eine Person entscheidet. Ist der Text falsch, sehen richtige Antworten falsch aus, und Modelshot kann das nicht erkennen. Rechnen Sie zweimal nach, oder fragen Sie eine zweite Person.

**Erklärung (optional)** ist eine Notiz, etwa `Monday is day 1, Tuesday is day 2, Wednesday is day 3.` Die Ergebnisse zeigen sie unter der erwarteten Antwort. So sehen Sie noch Monate später, warum eine Antwort falsch war, ohne die Frage erneut zu lösen. Bleibt das Feld leer, steht **Der Autor hat keine Erklärung angegeben.** an dieser Stelle.

Eine Frage kann bis zu 96 KiB groß sein, eine Antwort bis zu 8 KiB und eine Erklärung bis zu 4 KiB. Ein KiB sind 1.024 Byte. Ein einfacher Buchstabe braucht ein Byte und einer mit Akzent oder ein Umlaut zwei, 96 KiB sind also etwa 98.000 einfache Buchstaben. Keine zwei Fragen eines Benchmarks dürfen gleich sein.

> Wenn Sie den Benchmark ausführen, geht jede Frage an den Anbieter, den Sie wählen. Die Antwort und die Erklärung bleiben auf Ihrem Computer. Alle, die die Benchmark-Datei, einen damit erstellten Snapshot oder einen Bericht mit allen Inhalten zu diesem Snapshot bekommen, können sie aber lesen. Lassen Sie Namen, Passwörter und andere private Daten weg.

Es gibt eine Ausnahme. Die [KI-Beurteilung](#ai-judge), die Sie selbst in der Befehlszeile starten, sendet die Frage, die Antwort des Modells, Ihre Antwort und die Kriterien an das Modell, das beurteilt.

Im Terminal hat die Fragendatei die Felder `question`, `answer` und `explanation`. Siehe [Befehle für Benchmarks](#benchmark-commands).

### Bewertungsart

Legt fest, wie die Antwort bewertet wird: als kurze Antwort, exakter Text, JSON-Felder oder Freitextantwort. Jede Frage kann eine andere Art haben.

| Auswahl | Geeignet für | Punkte |
| --- | --- | --- |
| **Kurze Antwort** | Ein Wort, eine Zahl oder einen Buchstaben, auch nach einer langen Erklärung | 1 oder keiner |
| **Exakter Text** | Einen Code oder einen festen Satz, wenn das Format selbst der Test ist | 1 oder keiner |
| **JSON-Felder** | Mehrere Werte auf einmal | 1 für das Format und 1 für jeden richtigen Wert |
| **Freitextantwort** | Aufsätze, Zusammenfassungen, Übersetzungen und anderen freien Text | 1 für jedes Kriterium, das Sie angeben |

Die Punkte einer Frage werden durch die Punkte geteilt, die bei ihr möglich sind. Deshalb wiegt jede Frage gleich viel. Ein neuer Benchmark beginnt mit der Art, die Sie unter [Neuer Benchmark](#new-benchmark) gewählt haben, eine neue Frage mit der Art der Frage davor. Testen Sie Ihre Wahl mit [Antwort ausprobieren](#test-an-answer).

**Kurze Antwort** liest die endgültige Antwort des Modells. Das Modell kann sie ankündigen, wie in `The answer is: 42`, `Answer: 42`, `<answer>42</answer>` oder `\boxed{42}`. Dieselben Wörter auf Spanisch, Französisch, Deutsch, Portugiesisch und Italienisch gelten ebenfalls, etwa `Respuesta: 42`. Kündigt das Modell keine Antwort an, muss sie allein in der ersten oder der letzten Zeile stehen, oder in einem Satz, der sonst nichts sagt oder nur die Frage wiederholt, wie `So it is 42.` oder `The capital of France is Paris.` Auch was das Modell nach seiner Antwort sagt, zählt. Eine neue Antwort wie `Corrected answer: 43` ersetzt die frühere. Nimmt es seine Antwort nur zurück, oder gibt es zwei Antworten und sagt nicht, welche die endgültige ist, zählt keine. Eine Antwort mit einer Bedingung wie in `If you count both days, the answer is 43` zählt nur, wenn es keine andere gibt.

| Richtige Antwort | Antworttext | Ergebnis |
| --- | --- | --- |
| `Paris` | `It lies on the Seine. The answer is: paris.` | Richtig |
| `Paris` | `Paris` | Richtig |
| `Paris` | `**Answer:** Paris` | Richtig |
| `Paris` | `Many people would say Paris` | Kein Punkt, die Antwort steht nicht allein |
| `Paris` | `The answer is: Paris, France` | Kein Punkt, da steht noch ein anderes Wort |
| `42` | `$\boxed{42}$` | Richtig, so kennzeichnet LaTeX eine Antwort |
| `42` | `The answer is: 42 or 43` | Kein Punkt, da stehen zwei Antworten |
| `42` | `The answer is: 42. No, wait: 41` | Kein Punkt, das Modell nimmt die Antwort zurück |
| `85` | `The answer is: 85.0` | Richtig, die Zahlen sind gleich |
| `1000` | `The answer is: 1,000` | Richtig, das Tausendertrennzeichen spielt keine Rolle |
| `10.5` | `The answer is: 10,5` | Richtig, das Dezimalzeichen spielt keine Rolle |
| `0.25` | `The answer is: 1/4` | Richtig, die Werte sind gleich |
| `7` | `The answer is: seven` | Richtig, Zahlen in Worten zählen bis zwanzig |
| `08:30` | `The answer is: 8:30` | Richtig, die erste Null spielt keine Rolle |
| `08:30` | `The answer is: 8:30 AM` | Richtig, es ist dieselbe Uhrzeit |
| `15 March 2024` | `The answer is: March 15, 2024` | Richtig, es ist dasselbe Datum |
| `Ana, Ben, Eva` | `The answer is: Ana, Ben and Eva` | Richtig, es ist dieselbe Liste |
| `Velázquez` | `The answer is: Velazquez` | Kein Punkt, der Akzent fehlt |

Großschreibung, ein Punkt am Ende, Fettdruck, die Zeichen von LaTeX, das Format einer Zahl und ein `about` davor spielen keine Rolle. Zahlen werden nach ihrem Wert verglichen, also sind `1/4` und `25%` für `0.25` richtig. Ein gerundeter Wert ist ein anderer, also ist `0.33` für `1/3` nicht richtig. Zahlen in Worten zählen bis zwanzig: `seven` ist für `7` richtig, `forty-two` für `42` aber nicht. Ein Datum und eine Uhrzeit zählen in jeder üblichen Form, also ist `8:30 PM` für `20:30` richtig. Verlangt Ihre Frage eine bestimmte Form, wie in `Use the form YYYY-MM-DD.`, zählt nur diese. `5/4/2024` kann im April oder im Mai liegen und muss deshalb genauso geschrieben sein. Akzente und zusätzliche Wörter zählen, und `1:25` ist nicht `85 minutes`. Sagen Sie in Ihrer Frage, welche Form und welche Sprache Sie erwarten. `1,234` und `1.234` sind in manchen Ländern mehr als tausend und in anderen eine Dezimalzahl. Eine Antwort des Modells mit einer der beiden Formen ist deshalb für `1234` und für `1.234` richtig. Schreiben Sie in Ihrer eigenen Antwort Tausender ohne Trennzeichen und Dezimalstellen mit einem Punkt. Ist Ihre Antwort eine Zahl wie `1.234`, sagt eine Meldung, dass sie als Dezimalzahl gelesen wird.

Bei Einheiten, Optionen und ganzen Sätzen zählt auch Ihre Frage:

| Frage | Richtige Antwort | Antworttext | Ergebnis |
| --- | --- | --- | --- |
| `How many minutes does it take?` | `85` | `85 minutes` | Richtig, die Einheit steht in der Frage |
| `How long does it take?` | `85` | `85 minutes` | Richtig, Ihre Antwort hat keine Einheit, also entscheidet die Zahl |
| `How long does it take?` | `85 minutes` | `85` | Kein Punkt, in der Frage steht keine Einheit |
| `A car drives 150 km in 2 hours. What is its speed?` | `75` | `75 mph` | Kein Punkt, die Frage rechnet in Kilometern |
| `How long does it take?` | `85 minutes` | `1 hour 25 minutes` | Richtig, es ist dieselbe Menge |
| `How many minutes does it take?` | `85 minutes` | `1 hour 25 minutes` | Kein Punkt, die Frage verlangt Minuten |
| `Which one is a mammal? A) Shark B) Dolphin` | `B` | `Dolphin` | Richtig, das ist der Text von Option B |
| `Which one is a mammal? A) Shark B) Dolphin` | `B` | `A) Dolphin` | Kein Punkt, A ist eine andere Option |
| `What is the capital of France?` | `Paris` | `The capital of France is Paris.` | Richtig, der Satz wiederholt die Frage |
| `Where is the key?` | `kitchen` | `in the kitchen` | Richtig, kleine Wörter davor spielen keine Rolle |
| `What does print("Yes") show?` | `Yes` | `yes` | Kein Punkt, in der Ausgabe eines Programms zählt die Großschreibung |
| `Which version is installed?` | `3.10` | `3.1` | Kein Punkt, eine Version ist keine Dezimalzahl |
| `Solve x² − 5x + 6 = 0.` | `2, 3` | `x = 3 or x = 2` | Richtig, die Reihenfolge der Lösungen spielt keine Rolle |

Nennen Sie deshalb die Einheit in Ihrer Frage, wie in `How many minutes?` oder `Give the price in euros.` Lässt die Frage die Einheit offen, schreiben Sie sie in Ihre Antwort, denn sonst wird nur die Zahl geprüft. Schreiben Sie Optionen als Liste, jede mit ihrem Buchstaben oder ihrer Zahl, zum Beispiel `A) Shark`.

**Modell auffordern, die Antwort mit „The answer is: …“ zu beenden** hängt eine Zeile an Ihre Frage an: `End your reply with one line in this form: The answer is: X`. Das Modell weiß dann, wohin seine Antwort gehört, und kann sich davor erklären. Lassen Sie das Häkchen stehen, außer wenn Ihre Frage das schon verlangt. Die Zeile ist Teil der Frage. Sie wird also gesendet, gespeichert und in der Vorschau angezeigt. Sie ist auf Englisch, auch wenn Ihre Frage es nicht ist. Bei einer neuen Frage ist das Häkchen gesetzt, auch bei einer, die Sie von einer anderen Art auf **Kurze Antwort** umstellen.

**Exakter Text** verlangt dieselben Zeichen und sonst nichts, mit denselben Großbuchstaben, Leerzeichen und Zeilenumbrüchen. Bei `Wednesday` ist die Antwort `Wednesday` richtig. `wednesday`, `Wednesday.`, `"Wednesday"` und `It is Wednesday` erhalten nichts. Beenden Sie Ihre Frage mit einem Satz wie `Reply with the weekday and nothing else.` Beginnt oder endet Ihr Text mit einem Leerzeichen oder einer leeren Zeile, weist eine Meldung darauf hin, weil auch die Antwort sie enthalten muss.

**JSON-Felder** ist für Daten. JSON schreibt benannte Werte in geschweifte Klammern, und jeder benannte Wert ist ein Feld. Ist die Antwort `{"chairs": 3, "total": 135}`, kann ein Antworttext 3 Punkte erreichen:

| Antworttext | Punkte | Warum |
| --- | --- | --- |
| `{"total": 135, "chairs": 3}` | 3 von 3 | Die Reihenfolge spielt keine Rolle |
| `{"chairs": 3, "total": 120}` | 2 von 3 | Ein Wert ist falsch |
| `{"chairs": 3, "total": "135"}` | 2 von 3 | Eine Zahl in Anführungszeichen ist Text und keine Zahl |
| `{"chairs": 3, "total": 135.0}` | 2 von 3 | `135` und `135.0` gelten als verschieden |
| `{"chairs": 3, "total": 135, "currency": "EUR"}` | 2 von 3 | Das Format hat ein Feld zu viel |
| `{"chairs": 3}` | 1 von 3 | Das Format und ein Wert gehen verloren |
| `The order is {"chairs": 3, "total": 135}` | 0 von 3 | Um das Objekt herum steht Text |

Drei Backticks um das Objekt, die viele Modelle ergänzen, kosten ebenfalls jeden Punkt. Nennen Sie deshalb die Felder in Ihrer Frage und beenden Sie sie mit `Return only the JSON object, without a code block.` Text in einem Wert muss Zeichen für Zeichen übereinstimmen, auch bei der Großschreibung, und die Reihenfolge innerhalb einer Liste zählt. Ihre Antwort braucht 1 bis 12 Felder. Die Namen der Felder können bis zu 64 Zeichen haben: Buchstaben von A bis Z, Ziffern, Bindestriche, Unterstriche und Punkte.

**Freitextantwort** ergibt von selbst keinen Score. Modelshot sammelt die Antworten, und Sie bewerten danach jede einzelne unter [Antwort beurteilen](#review-an-answer) oder mit der [KI-Beurteilung](#ai-judge) in der Befehlszeile. Bis dahin hat die Antwort keine Bewertung und fließt nicht in den Durchschnitt ein. Schreiben Sie unter **Kriterien** in jedes Feld ein Kriterium, etwa `Names the two causes` oder `Has fewer than 100 words`. **Kriterium hinzufügen** fügt ein Feld hinzu, bis zu 12, und das Kreuz entfernt eines. Jedes Kriterium kann bis zu 1 KiB groß sein. Schreiben Sie Kriterien, die sich mit Ja oder Nein beantworten lassen, damit zwei Personen zum selben Ergebnis kommen.

Im Terminal legt das Feld `rule` der Fragendatei die Art fest, mit `short`, `exact`, `json` oder `written`. `modelshot benchmark new --rule exact --out quiz.json` schreibt eine Fragendatei mit dieser Regel. Mit `--from FILE` gilt die Regel für alle Fragen der Datei.

### Antwort ausprobieren

Bewertet eine Beispielantwort nach denselben Regeln wie ein Durchlauf. Das Beispiel wird weder gesendet noch gespeichert.

Das Feld gibt es bei jeder Frage, die Modelshot selbst prüft. Bei **Freitextantwort** fehlt es. Das Ergebnis erscheint, sobald Ihre eigene Antwort und die Beispielantwort ausgefüllt sind.

| Meldung | Bedeutung |
| --- | --- |
| **Richtig. Volle Punktzahl.** | Diese Antwort erhält alle Punkte. |
| **Keine Punkte. Die endgültige Antwort weicht ab.** | Modelshot hat eine Antwort gelesen, die nicht Ihre ist. Achten Sie auf ein zusätzliches Wort oder einen fehlenden Akzent. |
| **Keine Punkte. Nur die Einheit weicht ab.** und was zu tun ist | Die Zahl ist Ihre, aber nur eine der beiden Antworten hat eine Einheit. Nennen Sie die Einheit in Ihrer Frage. |
| **Keine Punkte. Das Modell nennt mehr als eine endgültige Antwort.** | Das Modell korrigiert sich, wie in `42. Actually, 41.`, und Modelshot kann nicht erkennen, welche Antwort zählt. |
| **Keine Punkte. Der Antworttext darf nur die Antwort selbst enthalten oder muss mit „The answer is: …“ enden.** | Die Antwort ist ein Satz, und Modelshot kann nicht erkennen, welcher Teil die Antwort ist. |
| **Keine Punkte. Der Text weicht ab. Auch Leerzeichen und Satzzeichen zählen.** | Bei **Exakter Text** zählt jedes Zeichen. |
| **Keine Punkte. Die Antwort muss ein einziges JSON-Objekt mit genau diesen Feldern sein.** | Bei **JSON-Felder** steht noch anderer Text da, oder ein Feld fehlt oder ist zu viel. |
| **2 von 3 Punkten. total sollte 135 sein.** | Bei **JSON-Felder** weicht dieser Wert ab. Die anderen erhalten ihre Punkte. |

Die Punkte jeder Art finden Sie unter [Bewertungsart](#grading-method).

Testen Sie nicht nur die perfekte Antwort. Zum Beispiel:

- Ihre eigene Antwort in einem ganzen Satz.
- Die Antwort mit ihrer Einheit oder ohne ihren Akzent.
- Eine falsche Antwort, die ähnlich aussieht. Sie darf nicht als richtig zählen.

Erhält eine gute Antwort keine Punkte, ändern Sie die Frage so, dass sie ein klareres Format verlangt, oder wählen Sie eine andere Bewertungsart.

Das Feld nimmt einen Antworttext mit mehreren Zeilen an. Sie können ihn also so einfügen, wie das Modell ihn geschrieben hat. Bei einem Benchmark mit [mehreren Varianten](#question-versions) wird Ihre Beispielantwort mit der Antwort von **Variante 1** verglichen.

Im Terminal verwenden Sie `modelshot benchmark try FILE --question 3 --answer TEXT`.

### Thema, Stufe und ID

Angaben, die Fragen in den Ergebnissen gruppieren. Sie werden nicht an das Modell gesendet und beeinflussen die Bewertung nicht.

Öffnen Sie **Thema, Stufe und ID** am Ende einer Frage. Sie können alles lassen, wie es ist. Nützlich werden die Angaben, wenn ein Benchmark verschiedene Arten von Fragen hat.

| Feld | Zweck | Anfangswert |
| --- | --- | --- |
| **Thema** | Das Gebiet, etwa `history`. Die Ergebnisse zeigen den Score und die Änderungen für jedes Thema. | `general` |
| **Fähigkeit** | Was das Modell bei der Frage tun soll, etwa `dates`. [Scores nach Fähigkeit](#scores-by-skill) zeigt eine Zeile für jede Kombination aus Thema und Fähigkeit. | `general` |
| **ID** | Ein Name für diese eine Frage in der Benchmark-Datei und in der Vorschau. Keine zwei Fragen dürfen denselben haben. | `question-1`, `question-2` und so weiter |
| **Stufe** | Wie schwer Sie die Frage finden: 1 für leicht, 2 für mittel, 3 für schwer. | 2 |

Geben Sie Fragen, die zusammengehören, dasselbe Thema, jedes Mal gleich geschrieben. Zwei oder drei Themen mit jeweils mehreren Fragen sagen mehr aus als zehn Themen mit je einer.

Niemand prüft die Stufe. Eine Frage der Stufe 3 ist genauso viel wert wie eine der Stufe 1. Bei einem Benchmark mit [mehreren Varianten jeder Frage](#question-versions) werden die wechselnden Fragen mit demselben Thema, derselben Fähigkeit und derselben Stufe als eine Gruppe verglichen.

Eine ID müssen Sie selten ändern. Eine Frage behält ihre ID, wenn Sie den Benchmark bearbeiten. Entfernen Sie eine Frage, kann eine spätere Version ihre ID einer anderen geben. Die Liste der Antworten zeigt die erste Zeile einer Frage und nicht ihre ID.

Thema, Fähigkeit und ID können bis zu 64 Zeichen haben: Buchstaben von A bis Z, Ziffern, Bindestriche, Unterstriche und Punkte. Sie können alles eingeben. Muss eine Angabe anders geschrieben werden, steht unter dem Feld, wie, zum Beispiel **Gespeichert als Historia-de-Espana.**

Im Terminal hat die Fragendatei die Felder `topic`, `skill`, `level` und `id`.

### Aus einer Tabelle importieren

Importiert Fragen und Antworten aus zwei Spalten einer Tabelle oder aus einer CSV-Datei. Sie sehen das Ergebnis, bevor die Fragen hinzugefügt werden.

1. Markieren Sie in Ihrer Tabelle zwei Spalten: die Frage und ihre richtige Antwort. Eine dritte Spalte kann erklären, warum die Antwort richtig ist.
2. Kopieren Sie sie und fügen Sie sie in das Textfeld auf dieser Seite ein.
3. Sehen Sie sich die Liste unter **3 Fragen gefunden** (oder einer anderen Zahl) an. Sie zeigt die ersten fünf.
4. Wählen Sie **3 Fragen hinzufügen**. Die Schaltfläche zeigt, wie viele hinzukommen.

Die Seite öffnet sich mit **Fragen aus einer Tabelle einfügen**, wenn Sie einen Benchmark beginnen, oder mit **Aus einer Tabelle einfügen** unter Ihren Fragen. Diese Schaltfläche fehlt in einem Benchmark mit [Varianten einer Frage](#question-versions). Eine CSV-Datei, die Sie dann öffnen, wird abgelehnt, weil sie nur eine Variante jeder Frage enthält.

**CSV-Datei auswählen…** liest eine Datei, statt dass Sie etwas einfügen. CSV ist ein einfaches Textformat, in dem jedes Tabellenprogramm speichern kann. Möglich sind Dateien, die auf `.csv`, `.tsv` oder `.txt` enden, bis zu 1 MiB. Bietet Ihr Programm CSV in UTF-8 an, nehmen Sie das, damit jeder Akzent und jeder Umlaut so ankommt, wie Sie ihn geschrieben haben. Eine Datei von Excel, Numbers oder OpenDocument kann nicht direkt gelesen werden. Speichern Sie sie zuerst als CSV. Der Text der Datei erscheint im Textfeld, wo Sie ihn korrigieren können. Haben Sie dort etwas anderes eingegeben oder eingefügt, fügen Sie es zuerst hinzu oder leeren Sie das Feld. Bis dahin wird keine Datei geöffnet, weil sie Ihren Text ersetzen würde.

So werden die Zeilen gelesen:

- Eine Zeile der Tabelle ist eine Frage. Leere Zeilen werden übersprungen, ebenso eine erste Zeile wie `sep=;`, die manche Programme für Excel schreiben.
- Spalten sind durch Tabulatoren, Kommas oder Semikolons getrennt, mit oder ohne Leerzeichen dahinter. Gibt es einen Tabulator, zählen Tabulatoren, außer wenn ein Komma oder ein Semikolon klar besser passt, zum Beispiel, weil es die Überschriften teilt, oder in einer `.csv`-Datei, weil es jede Zeile teilt und der Tabulator nicht. Ohne Tabulator nimmt Modelshot das Zeichen, das den größten Teil der Zeilen in zwei oder drei Spalten teilt.
- Eine Zelle, die das Trennzeichen oder einen Zeilenumbruch enthält, muss in doppelten Anführungszeichen stehen. Tabellenprogramme machen das für Sie.
- Die erste Zeile wird weggelassen, wenn ihre ersten beiden Zellen Überschriften sind, etwa `Question` und `Answer`, `Prompt` und `Expected` oder `Pregunta` und `Respuesta`. Steht in den Überschriften die Antwort zuerst, etwa `Answer` und `Question`, tauschen die beiden Spalten den Platz. Jede andere Überschrift gilt als Frage. Entfernen Sie sie also. Bis zu fünf Zeilen über den Überschriften mit einer einzigen Zelle, etwa ein Titel, werden weggelassen und gezählt. Ein Komma oder Semikolon, das mehr Zellen ergibt, als es Überschriften gibt, gehört zu einem Satz. Eine solche Zeile wird deshalb weggelassen und gezählt.
- Eine erste Spalte, die die Fragen nur nummeriert, wird weggelassen. Ihre Überschrift ist `No`, `Nr`, `#`, `ID` oder ein ähnliches Wort, oder jede Zelle unter einer anderen Überschrift ist leer oder eine Nummer wie `1` oder `q-1`. Ohne Überschriften muss sie die Zeilen zählen, etwa 1, 2 und 3. Dann erscheint **Die erste Spalte, „No“, wird weggelassen. Wenn die Fragen ihren Inhalt brauchen, schreiben Sie ihn in die Fragen.**
- Eine dritte Spalte ist die Erklärung, warum die Antwort richtig ist, gleich welche Überschrift sie hat. Bei einer anderen Überschrift, etwa `Options` oder `Topic`, erscheint **Die Spalte „Options“ wird als Erklärung gelesen und nicht an das Modell gesendet. Wenn die Fragen sie brauchen, nehmen Sie den Inhalt in den Fragetext auf.**
- Zwei Spalten können die Antwort sein, etwa `Solution` und `Answer`. Dann wird die Spalte mit der Lösung zur Erklärung. Bei `Answer` und `Correct answer` lässt sich das nicht entscheiden, deshalb wird keine Zeile übernommen.
- Steht vor der Frage oder zwischen der Frage und ihrer Antwort eine Spalte mit einer anderen Überschrift, etwa `Topic` oder `Options`, und enthält sie Texte, wird ebenfalls keine Zeile übernommen. Modelshot kann nicht erkennen, ob die Frage sie braucht. Dasselbe geschieht bei `Input`, `Question` und `Answer`. Schreiben Sie diesen Text in die Fragen und kopieren Sie die Spalten erneut.

Neue Fragen werden wie die letzte Frage Ihres Entwurfs geprüft und, wenn es keine gibt, als **Kurze Antwort**. Bei **JSON-Felder** muss die zweite Spalte JSON-Objekte enthalten. Bei **Freitextantwort** steht in der zweiten Spalte, was eine gute Antwort leisten muss.

Bei kurzen Antworten hängt **Modell auffordern, die Antwort mit „The answer is: …“ zu beenden** an jede Frage eine Zeile an, damit Modelshot die Antwort in einem langen Text findet. Anfangs ist das Häkchen gesetzt. Entfernen Sie es, wenn Ihre Fragen das schon verlangen. Siehe [Bewertungsart](#grading-method).

| Meldung | Bedeutung |
| --- | --- |
| **Jede Zeile braucht eine Frage und ihre Antwort. Kopieren Sie beide Spalten zusammen.** | Es wurde keine Frage gefunden. Oft wurde nur eine Spalte kopiert. |
| **1 Zeile ohne Frage oder Antwort wird weggelassen: „Capital?“.** | Eine der beiden Zellen ist leer, oder die Zeile ist ein Titel über den Überschriften. Die Meldung zitiert die erste solche Zeile. |
| **1 Zeile mit zu vielen Spalten wurde weggelassen. Kopieren Sie nur Frage, Antwort und Erklärung.** | Modelshot rät nicht, welche Spalte die Antwort enthält oder ob die Frage eine weitere braucht. Eine Zelle, die das Trennzeichen enthält, muss in doppelten Anführungszeichen stehen. |
| **Ein Benchmark enthält höchstens 50 Fragen. Die ersten 50 werden hinzugefügt.** | Der Rest wird weggelassen. Die Zahl ist kleiner, wenn Ihr Entwurf schon Fragen hat. |

Beim Hinzufügen wird noch nichts gespeichert. Die Fragen stehen zugeklappt in Ihrer Liste, wo Sie jede öffnen und ändern können. Hat der Benchmark keinen Namen, erhält er den Namen der Datei. Eine Frage, die zweimal vorkommt, wird zweimal hinzugefügt, und beim [Speichern](#save-a-benchmark) erfahren Sie, welche gleich sind. **Zurück** führt zurück, ohne etwas hinzuzufügen, und behält Ihren Text. Im Formular steht dann **3 eingefügte Fragen sind noch nicht hinzugefügt.** oder, bei einer Datei, **3 Fragen aus der Datei sind noch nicht hinzugefügt.** Wählen Sie **Anzeigen**, um zu ihnen zurückzukehren, oder **Verwerfen**, um sie aufzugeben. Bevor Sie sich entscheiden, wird der Benchmark nicht gespeichert. Haben Sie mit dieser Seite begonnen, fragt **Zurück** nach, bevor Ihr Text verloren geht.

Im Terminal liest `modelshot benchmark new --from FILE` eine CSV-Datei und `modelshot benchmark new --from - --name NAME` die Zeilen, die Sie einfügen. Beide speichern die Fragen in Ihrer Bibliothek. Mit `--out SHEET` schreiben sie eine Fragendatei, die Sie noch ändern können.

### Varianten einer Frage

Legt drei oder mehr Varianten jeder Frage mit unterschiedlichen Angaben fest. Jeder Snapshot wiederholt eine Variante und stellt dazu eine andere, die wechselt.

Sie finden das Kästchen **Mehrere Varianten jeder Frage schreiben** unter **Weitere Optionen**. Es ist anfangs leer und gilt für den ganzen Benchmark.

| Was sich ändert | Aus | Ein |
| --- | --- | --- |
| Sie schreiben für jede Frage | 1 Variante | 3 bis 128 Varianten |
| Ein Snapshot stellt für jede Frage | 1 Variante | 2 Varianten |
| Gleich bei jedem erneuten Test | Jede Frage | Eine Variante jeder Frage |
| Anders bei jedem erneuten Test | Nichts | Eine weitere Variante jeder Frage |

Lassen Sie das Kästchen bei Ihrem ersten Benchmark leer. Sie schreiben weniger, ein Durchlauf ist kürzer, und Sie vergleichen immer Antworten auf dieselben Fragen.

Setzen Sie das Häkchen, wenn Sie dasselbe Modell viele Male messen und wissen wollen, ob ein guter Score auch bei Fragen gilt, die es nicht gerade erst gesehen hat. Die Ergebnisse zeigen dann zwei Scores. Der [Score für wiederholte Fragen](#replay-score) gehört zu der Variante, die sich wiederholt, und der [Score für neue Fragen](#fresh-score) zu der, die wechselt. Dafür haben Sie mehr Schreibarbeit, und es werden doppelt so viele Anfragen gesendet: 10 Fragen ergeben 20 in jedem Snapshot.

Mit dem Häkchen wird Ihr Text zu **Variante 1**, und jede Frage erhält zwei weitere, leere Varianten. **Variante hinzufügen** fügt eine hinzu. **Variante entfernen** nimmt sofort eine heraus, ohne dass Sie sie zurückholen können, und fehlt, solange eine Frage nur 3 hat. Jede Variante hat ihre eigene Frage, Antwort und Erklärung. Gemeinsam sind die Bewertungsart, die Kriterien für die Beurteilung, das Thema, die Fähigkeit, die Stufe und die ID. Bei **JSON-Felder** braucht jede Variante dieselben Feldnamen.

Ändern Sie die Angaben und behalten Sie die Aufgabe bei. Zum Beispiel bei der Frage nach dem Paket, das 3 Werktage später ankommt:

| Variante | Das Paket geht ab am | Richtige Antwort |
| --- | --- | --- |
| **Variante 1** | Freitag | `Wednesday` |
| **Variante 2** | Montag | `Thursday` |
| **Variante 3** | Donnerstag | `Tuesday` |

Halten Sie die Varianten gleich schwer. Ist eine schwerer, ändert sich der Score, obwohl sich das Modell nicht geändert hat, und Modelshot kann das nicht erkennen.

Der [Seed](#seed) des ersten Snapshots entscheidet, welche Variante sich wiederholt. Es ist nicht immer **Variante 1**. Ein [erneuter Test](#recheck) stellt sie wieder und wählt eine wechselnde Variante, die der Snapshot davor nicht gestellt hat. Bei 3 Varianten wechselt diese zwischen den anderen beiden hin und her. Schreiben Sie für eine lange Reihe mehr Varianten.

Entfernen Sie das Häkchen wieder, wird von jeder Frage nur **Variante 1** gespeichert. Die anderen Varianten bleiben im Entwurf, bis Sie speichern oder ihn verlassen, falls Sie es sich anders überlegen.

Im Terminal schreibt `modelshot benchmark new --rotating --out quiz.json` eine Fragendatei mit Varianten.

### Version und Herkunftsangaben

Die Versionsnummer sowie Autor, Quelle, Auswahl und Lizenz eines Benchmarks. Die Herkunftsangaben sind optional, bis Sie ihn teilen.

Öffnen Sie dazu **Weitere Optionen** unter den Fragen.

**Version** ist nach einer Änderung wichtig. Ein Score hat nur zusammen mit den Fragen dahinter eine Bedeutung, deshalb erhält jede gespeicherte Änderung eine eigene Version. Ein neuer Benchmark beginnt mit `1`. Wenn Sie einen [bearbeiten](#preview-a-benchmark), trägt Modelshot die nächste ein, die in Ihrer Bibliothek frei ist: `2` nach `1`, `1.10` nach `1.9` und `beta-2` nach `beta`. Sie können eine andere eingeben. Sie kann bis zu 64 Zeichen haben: Buchstaben von A bis Z, Ziffern, Bindestriche, Unterstriche und Punkte. Muss sie anders geschrieben werden, zeigt die Zeile darunter, die mit **Wird als** beginnt, wie.

Die vier Herkunftsangaben bleiben beim Benchmark, auch wenn Sie ihn teilen:

| Feld | Was Sie schreiben | Anfangswert |
| --- | --- | --- |
| **Autor** | Wer die Fragen geschrieben hat. Nennen Sie auch den ersten Autor, wenn Sie etwas kopiert haben. | `Local author` |
| **Quelle der Fragen** | Ein Buch, eine Prüfung oder eine Webadresse, oder dass Sie sie selbst geschrieben haben | `Original` |
| **Lizenz** | Was andere damit tun dürfen, etwa `Private` oder der Name einer Lizenz wie `CC BY 4.0` | `Private` |
| **Auswahlmethode** | Warum diese Fragen und keine anderen, etwa `The ten we get most often` | `Manual` |

Sie ändern nichts daran, wie ein Modell getestet wird. Füllen Sie sie aus, bevor Sie den Benchmark teilen, am besten schon vor dem ersten Snapshot. Sie helfen auch Ihnen, wenn Sie die Datei ein Jahr später öffnen.

**Lizenz** ist nur eine Angabe und keine Sperre. Sie hält niemanden auf, der die Datei hat. Modelshot kann nicht feststellen, ob Sie einen Text teilen dürfen. Prüfen Sie das also selbst.

Wenn Sie einen Benchmark bearbeiten, bleiben die ersten drei Angaben. **Auswahlmethode** wird zu `Manual selection or edit from SHA-256` und einem langen Code. Der Code ist die Prüfsumme der Version, von der Sie ausgegangen sind. So können andere sehen, woher Ihre stammt. Sie können etwas ergänzen oder etwas anderes schreiben.

Keine der vier darf leer sein, und jede kann bis zu 4.096 Byte haben, etwa ebenso viele Zeichen. Sie enthalten keine Zeilenumbrüche. Ein Umbruch, den Sie einfügen, wird zu einem Leerzeichen. Die [Vorschau](#preview-a-benchmark) zeigt den Autor und die Lizenz unter dem Namen und die anderen beiden unter **Quelle und Prüfung**.

In diesem Teil steht auch das Kästchen für [Varianten einer Frage](#question-versions). Damit ist eine Frage innerhalb desselben Benchmarks in mehreren Varianten gemeint. Mit der Versionsnummer hat das nichts zu tun.

Im Terminal hat die Fragendatei die Felder `version`, `author`, `source`, `license` und `selection`.

### Benchmark speichern

Prüft den Benchmark und speichert ihn in Ihrer Bibliothek. Fehlt etwas, nennt Modelshot das Problem und verlinkt das Feld.

Die Schaltfläche oben auf der Seite heißt bei einem neuen Benchmark **Benchmark speichern** und beim Bearbeiten **Neue Version speichern**. Ist alles da, öffnet sich die [Vorschau](#preview-a-benchmark) des fertigen Benchmarks mit der Meldung **In Ihrer Bibliothek gespeichert.** Von dort können Sie ihn in einem neuen Snapshot verwenden.

Fehlt etwas, nennt eine Zeile oben die Zahl der Probleme und das erste davon. Zum Beispiel: **Vor dem Speichern sind noch 3 Probleme zu beheben. Name: Geben Sie dem Benchmark einen Namen.** Jedes Feld, bei dem Sie etwas tun müssen, hat einen roten Rand und eine Meldung darunter, und seine Frage hat in der Liste ein Warnzeichen. Beim ersten davon können Sie gleich tippen. Stimmt die Eingabe, verschwindet die Meldung, und **Zum Problem gehen** führt zum nächsten Feld. Sobald dort **Alles ist vollständig.** steht, wählen Sie die Schaltfläche erneut.

| Meldung | Lösung |
| --- | --- |
| **Geben Sie dem Benchmark einen Namen.** | Geben Sie einen Namen ein. |
| **Verwenden Sie mindestens einen Buchstaben von A bis Z oder eine Ziffer.** | Ein Name, ein Thema, eine Fähigkeit oder eine ID besteht nur aus Zeichen oder Buchstaben, die nicht in die Datei passen. Ergänzen Sie einen einfachen Buchstaben oder eine Ziffer. |
| **Schreiben Sie die Frage.** | Eine Frage ist leer. Füllen Sie sie aus oder entfernen Sie sie. |
| **Diese Frage ist gleichbedeutend mit Frage 1.** | Zwei Fragen sind gleich. Ändern oder entfernen Sie eine. |
| **Diese Variante wiederholt eine andere Variante derselben Frage.** | Ändern Sie die Angaben in einer der Varianten. |
| **Fügen Sie die richtige Antwort hinzu.** | Nur eine Frage, die Sie selbst beurteilen, kommt ohne sie aus. |
| **Das kann nicht als kurze Antwort geprüft werden.** und was zu tun ist | Die Antwort hat einen Zeilenumbruch oder nur Zeichen, die die Prüfung nicht vergleicht. Schreiben Sie sie in eine Zeile, oder nehmen Sie eine andere [Bewertungsart](#grading-method). |
| **Eine kurze Antwort hat bis zu 500 Zeichen. Wählen Sie für eine längere „Exakter Text“.** | Kürzen Sie die Antwort, oder nehmen Sie [Exakter Text](#grading-method). |
| **Das Komma kann Tausender oder Dezimalstellen trennen. Schreiben Sie die Zahl ohne Komma, oder mit einem Punkt vor den Dezimalstellen.** | `1,234` lässt sich auf zwei Arten lesen. Schreiben Sie `1234` oder `1.234`. |
| **Schreiben Sie nur die Antwort, ohne „The answer is“.** | Diese Wörter markieren die Antwort in einem Antworttext und können deshalb nicht zu ihr gehören. |
| **2 eingefügte Fragen sind noch nicht hinzugefügt.** | Sie haben die Seite [Aus einer Tabelle importieren](#import-from-a-spreadsheet) verlassen, ohne sie hinzuzufügen. **Anzeigen** führt zu ihnen zurück. **Verwerfen** gibt sie auf. |
| **Schreiben Sie die Antwort als JSON, etwa {"city": "Paris"}.** | Prüfen Sie die geschweiften Klammern, die Anführungszeichen und die Kommas. |
| **Dasselbe Feld kommt zweimal vor. Behalten Sie nur eines.** | Zwei Felder haben denselben Namen, deshalb könnte nur eines davon zählen. |
| **Verwenden Sie 1 bis 12 Felder.** | Entfernen Sie einige, oder fragen Sie in einer zweiten Frage danach. |
| **Benennen Sie das Feld** und mehr | Ein Feldname hat ein Leerzeichen, einen Akzent oder ein anderes Zeichen, oder er ist zu lang. |
| **Die Zahl in** einem Feld **ist zu lang für einen exakten Vergleich. Setzen Sie sie in Anführungszeichen.** | Schreiben Sie sie als Text, und verlangen Sie auch vom Modell Text. |
| **Verwenden Sie in jeder Variante dieselben Feldnamen.** | Vergleichen Sie sie mit **Variante 1**. |
| **Schreiben Sie 3 bis 128 Varianten dieser Frage.** | Die Frage hat zu wenige oder zu viele [Varianten](#question-versions). Wählen Sie **Variante hinzufügen**, oder entfernen Sie einige. |
| **Fügen Sie ein Kriterium hinzu.** | Ein Kriterium ist leer. Füllen Sie es aus, oder entfernen Sie es mit seinem Kreuz. |
| **Frage 1 hat dieselbe ID.** | Ändern Sie eine der beiden unter [Thema, Stufe und ID](#topic-level-and-id). |
| **Wählen Sie mindestens eine Frage aus.** | Jedes Kästchen ist leer. Setzen Sie ein Häkchen. |
| **Fügen Sie eine Frage hinzu.** | Die Liste ist leer. Wählen Sie **Frage hinzufügen**. |
| **Ein Benchmark enthält höchstens 50 Fragen. Entfernen Sie einige.** | Schreiben Sie den Rest als zweiten Benchmark. |
| **Geben Sie dem Benchmark eine Version, etwa 1.** | Die Version ist leer, oder sie hat keinen einfachen Buchstaben und keine Ziffer. |
| **Ihre Bibliothek enthält diese Version bereits. Geben Sie eine andere an.** | Es gibt einen Benchmark mit diesem Namen und dieser Version. Ändern Sie eines von beiden. |
| **Füllen Sie die vier Herkunftsangaben aus, jede in einer Zeile.** | Eine der [vier Herkunftsangaben](#version-and-credits) ist leer oder länger als 4.096 Byte. |
| **Kürzen Sie** und eine Größe | Ein Text ist zu lang. Erlaubt sind 96 KiB für eine Frage, 8 KiB für eine Antwort, 4 KiB für eine Erklärung und 1 KiB für ein Kriterium. |

Zwei weitere Meldungen können in Rot über der Seite stehen. **die Benchmark-Datei überschreitet 4 MiB** heißt, dass der ganze Benchmark zu viel Text hat, mehr als etwa vier Millionen Zeichen. Teilen Sie ihn in zwei. **Zugangsdaten eines Anbieters** heißt, dass irgendwo im Text einer Ihrer API-Schlüssel steht. Entfernen Sie ihn.

Beim Speichern entsteht eine Datei im Ordner `benchmarks` in Ihrem [Datenordner](#data-folder). Sie enthält die Fragen, die Antworten, die Erklärungen, die Kriterien für die Beurteilung, Thema, Fähigkeit, Stufe und ID sowie die Herkunftsangaben als lesbaren Text. Was Sie unter [Antwort ausprobieren](#test-an-answer) eingegeben haben, steht nicht darin, und auch keine Fragen ohne Häkchen.

Eine gespeicherte Version ändert sich nie. **Neue Version speichern** schreibt eine zweite Datei neben die erste, auch wenn Sie nichts geändert haben. Hat die frühere Version [Kurze Antwort (BBEH v1)](#grading) verwendet, gilt in der neuen die jetzige Regel für kurze Antworten, und eine Zeile über den Fragen weist darauf hin. Hat das Formular für einen neuen Snapshot die frühere Version verwendet, nimmt es die neue, und die Meldung lautet **In Ihrer Bibliothek gespeichert. „Neuer Snapshot“ verwendet jetzt diese Version.** Ihre Snapshots behalten die Fragen, mit denen sie entstanden sind.

Snapshots, die mit zwei Versionen entstanden sind, lassen sich nicht vergleichen, wie klein die Änderung auch ist, selbst wenn es nur eine Herkunftsangabe ist. Korrigieren Sie Ihre Fragen also, bevor Sie eine lange Reihe beginnen. Siehe [Snapshots lassen sich nicht vergleichen](#two-snapshots-cannot-be-compared).

Modelshot prüft nur die Form Ihrer Eingaben. Es kann nicht erkennen, dass eine Antwort falsch oder eine Frage unklar ist. Lesen Sie jede Frage in der Vorschau so, als wären Sie das Modell. Können Sie allein aus dem Text antworten, und ist Ihre Antwort die, die darunter steht?

Im Terminal nennt `modelshot benchmark check FILE` alles, was fehlt, und `modelshot benchmark save FILE` speichert den Benchmark.

## Einstellungen und Extras

### Seite „Einstellungen“

Legt das Aussehen der App und ihr Verhalten beim Start fest. Snapshots und Anfragen sind davon nicht betroffen.

Wählen Sie **Einstellungen** weit unten in der Seitenleiste, oder drücken Sie Strg+`,`. Auf einem Mac drücken Sie statt Strg die Befehlstaste.

Jede Änderung wirkt sofort und wird für den nächsten Start gespeichert. Eine Schaltfläche zum Speichern gibt es nicht. Darauf weist der Hinweis neben dem Titel hin: **Änderungen werden sofort gespeichert**.

| Einstellung | Was sie ändert |
| --- | --- |
| **Sprache** | Die Sprache der Menüs, der Erklärungen und der Ergebnisse. Siehe [Sprache](#language). |
| **Textgröße** | Wie groß Text und Bedienelemente sind. Siehe [Textgröße](#text-size). |
| **Design** | Helle oder dunkle Farben. Siehe [Design](#theme). |
| **Seitenleiste** | Namen oder nur Symbole am linken Rand. Siehe [Seitenleiste](#sidebar). |
| **Bewegung reduzieren** | Ob Bedienelemente gleiten und langsam ein- und ausblenden. Siehe [Bewegung reduzieren](#reduce-motion). |
| **Startseite** | Die Seite, die Sie nach einem Start sehen. Siehe [Startseite](#startup-page). |
| **Fenstergröße wiederherstellen** | Ob sich das Fenster in seiner letzten Größe öffnet. Siehe [Fenstergröße wiederherstellen](#restore-window-size). |
| **Rundgang** | **Rundgang starten** zeigt die App an einem simulierten Beispiel. Siehe [Rundgang](#guided-tour). |
| **Erste Schritte** | Zeigt oder verbirgt die Liste für den Einstieg auf der Seite „Snapshots“. Siehe [Erste Schritte](#first-steps). |
| **Datenordner** | Zeigt, wo Ihre Dateien sind. **Pfad kopieren** kopiert diesen Ort, damit Sie ihn in eine Dateiverwaltung oder ein Terminal einfügen können. Siehe [Datenordner](#data-folder). |

**Standard wiederherstellen** oben rechts setzt das Aussehen und den Start der App auf die Anfangswerte zurück. Siehe [Standard wiederherstellen](#restore-defaults).

Der Anbieter, das Modell und die Optionen eines Durchlaufs stehen nicht auf dieser Seite. Sie wählen sie im Formular für einen [neuen Snapshot](#new-snapshot). **Als Standard speichern** speichert dort einige davon. Siehe [Als Standard speichern](#save-defaults). Befehle in einem Terminal verwenden die Einstellungen dieser Seite nicht.

Während ein von Ihnen gestarteter Durchlauf läuft, sind **Einstellungen** und **Extras** gesperrt. Die Textgröße können Sie trotzdem mit den Tasten ändern. Ein geplanter Durchlauf sperrt die Seite nicht.

Steht in einem roten Feld **Diese Einstellungen gelten, bis Sie Modelshot schließen. Sie konnten nicht gespeichert werden**, nennt der Rest der Zeile den Grund, etwa einen vollen Datenträger oder eine fehlende Berechtigung. Beheben Sie das Problem und ändern Sie irgendeine Einstellung erneut.

Im Terminal zeigt und ändert `modelshot config` die Standardwerte eines Durchlaufs. Die anderen Einstellungen ändern nur, wie das Fenster aussieht.

### Sprache

Die Sprache der App: Englisch, Spanisch, Französisch, Deutsch, Portugiesisch oder Italienisch. Modelshot startet auf jedem Computer auf Englisch, welche Sprache Ihr System auch verwendet.

Um eine andere zu wählen, öffnen Sie **Einstellungen** und nehmen Sie sie aus der Liste neben **Sprache**, unter **Darstellung**. Solange Sie noch keinen Snapshot haben, stehen die sechs Sprachen auch unten auf der Seite **Snapshots**. Jede steht dort unter ihrem eigenen Namen. So finden Sie Ihre, auch wenn Sie den Rest der Seite nicht lesen können. Die Änderung wirkt sofort.

Die Einstellung ändert die Menüs, die Schaltflächen, die Erklärungen, die Meldungen und die Schreibweise von Datum und Zahlen. In einem Zahlenfeld wie **Temperatur** können Sie vor den Dezimalstellen ein Komma oder einen Punkt eingeben. Unverändert bleiben:

- Was ein Modell erhält. Eine Frage in anderen Worten ist eine andere Frage, und Sie könnten ihre Antworten nicht mehr mit den früheren vergleichen.
- Fragen, Antworten, Beurteilungen und Namen. Sie bleiben in der Sprache, in der jemand sie geschrieben hat.
- Snapshots und exportierte Dateien, deren Hinweise auf Englisch sind. So bedeutet eine Datei auf jedem Computer dasselbe.

Um einem Modell Fragen in Ihrer eigenen Sprache zu stellen, [schreiben Sie einen Benchmark](#new-benchmark) darin.

Im Terminal ist alles auf Englisch, damit ein Skript auf jedem Computer dieselben Wörter liest. Einen Befehl, der das ändert, gibt es nicht.

### Textgröße

Vergrößert oder verkleinert Text und Bedienelemente von 80 % bis 200 %. Der Standardwert ist 110 %.

Vergrößern Sie die Schrift, wenn Sie sich zum Lesen vorbeugen müssen. Alles andere wächst mit.

Sie wählen die Größe unter **Darstellung** in den **Einstellungen**:

- **Automatisch** wählt eine Größe nach der Höhe des Bildschirms und ist standardmäßig ausgeschaltet. Entfernen Sie das Häkchen, bleibt die Größe bei der angezeigten Zahl.
- Die Schaltflächen mit Minus und Plus ändern die Größe auf die nächste Stufe von 10 %. Sie schalten auch **Automatisch** aus.

Sie können die Größe auf jeder Seite ändern, auch während eines Durchlaufs:

| Ziel | So geht es |
| --- | --- |
| Die Größe Stufe für Stufe ändern | Strg halten und das Mausrad drehen, oder auf einem Touchpad zwei Finger auseinander- oder zusammenziehen |
| Text vergrößern | Strg und `+` |
| Text verkleinern | Strg und `-` |
| Zu 110 % zurückkehren | Strg und `0` |

Auf einem Mac drücken Sie statt Strg die Befehlstaste. Nach jeder dieser Änderungen steht die neue Größe kurz oben im Fenster.

Bei **Automatisch** hängt die Größe von der Höhe des Bildschirms in den Einheiten ab, die Ihr System verwendet. Auf einem Bildschirm, den Ihr System vergrößert, ist diese Zahl kleiner als die Zahl der Pixel.

| Höhe des Bildschirms | Größe |
| --- | --- |
| Unter 800 | 110 % |
| 800 bis 1299 | 120 % |
| 1300 bis 1899 | 140 % |
| 1900 oder mehr | 160 % |

Es zählt der Bildschirm, auf dem sich das Fenster geöffnet hat. Verschieben Sie das Fenster auf einen anderen Bildschirm und passt der Text dort nicht, wählen Sie selbst eine Größe. Meldet das System den Bildschirm nicht, heißt **Automatisch** 120 %.

Großer Text braucht mehr Platz. In einem kleinen Fenster wechselt die Seitenleiste zu Symbolen, und reicht der Platz dann noch nicht, erreichen Sie den Rest der Seite über Bildlaufleisten. Wollen Sie großen Text und die Namen in der Seitenleiste, machen Sie das Fenster breiter.

Im Terminal gilt die Schriftgröße Ihres Terminals, deshalb gibt es dafür keinen Befehl.

### Design

Legt fest, ob die App hell oder dunkel erscheint oder der Einstellung des Betriebssystems folgt.

| Auswahl | Was Sie sehen |
| --- | --- |
| **System** | Die helle oder dunkle Einstellung von Windows oder macOS, auch wenn sie wechselt. Das ist der Standard. |
| **Hell** | Dunklen Text auf einer hellen Seite. |
| **Dunkel** | Hellen Text auf einer dunklen Seite. |

Unter Linux erhält die App die Einstellung des Systems nicht, deshalb heißt **System** dort immer helle Farben. Für dunkle Farben wählen Sie selbst **Dunkel**.

Die Änderung ist sofort sichtbar und bleibt für den nächsten Start. Sie können sie an drei Stellen vornehmen:

- **Einstellungen**, unter **Darstellung**.
- **Extras**, ebenfalls unter **Darstellung**.
- Die [Suche](#search), wo die drei **Design des Systems**, **Helles Design** und **Dunkles Design** heißen.

Im Terminal gelten die Farben Ihres Terminals, deshalb gibt es dafür keinen Befehl.

### Seitenleiste

Zeigt die Seitenleiste mit Namen und Symbolen oder nur mit Symbolen, damit mehr Platz für die Seite bleibt.

| Auswahl | Was Sie sehen |
| --- | --- |
| **Automatisch** | Namen und Symbole, solange das Fenster Platz für beides hat, und in einem schmalen Fenster nur Symbole. Das ist der Standard. |
| **Nur Symbole** | Immer nur die Symbole. |

**Seitenleiste einklappen**, die Schaltfläche neben dem Namen Modelshot, wählt **Nur Symbole**. **Seitenleiste ausklappen** über den Symbolen kehrt zu **Automatisch** zurück. Strg+B bewirkt dasselbe. Auf einem Mac drücken Sie statt Strg die Befehlstaste. Die Auswahl bleibt nach einem Neustart erhalten.

Bei **Automatisch** brauchen auch eine größere [Textgröße](#text-size) und dieses Handbuch neben der Seite Platz. Die Namen können also verschwinden, obwohl Sie das Fenster nicht geändert haben. Um sie wieder zu sehen, machen Sie das Fenster breiter, wählen Sie eine kleinere Textgröße oder schließen Sie das Handbuch. Bis dahin fehlt die Schaltfläche, und Strg+B wählt **Automatisch** und zeigt, was nötig ist.

Solange Sie nur Symbole sehen:

- Zeigen Sie mit der Maus auf ein Symbol, um seinen Namen zu lesen.
- Die Pfeile für [zurück und vorwärts](#back-and-forward) sind ausgeblendet. Die Tasten und die Maustasten funktionieren weiterhin.
- Die Liste **Zuletzt** mit Ihren neuesten Snapshots zeigt nur den geöffneten Snapshot. Auf der [Seite „Snapshots“](#snapshots-page) stehen weiterhin alle.
- Ein [aktiver Zeitplan](#active-schedule) erscheint als kleiner Kreis auf seinem Symbol.

Wählen Sie **Nur Symbole**, wenn Sie für lange Antworten eine breite Seite wollen und die Symbole schon kennen.

Im Terminal gibt es keine Seitenleiste und keinen Befehl dafür.

### Bewegung reduzieren

Schaltet Übergänge aus, etwa gleitende Schalter und langsam eingeblendete Bereiche. Standardmäßig ausgeschaltet.

Schalten Sie sie ein, wenn Bewegung auf dem Bildschirm Sie ermüdet oder stört. Bedienelemente wechseln dann sofort, und die Quadrate, die den Fortschritt eines Durchlaufs zeigen, pulsieren nicht mehr.

Sonst ändert sich nichts. Modelshot liest die ähnliche Einstellung Ihres Betriebssystems nicht. Schalten Sie diese hier also auch dann ein, wenn Sie die des Systems verwenden.

Im Terminal bewegt sich nichts, deshalb gibt es dafür keinen Befehl.

### Startseite

Die Seite, die Modelshot beim Start öffnet.

| Auswahl | Geeignet, wenn Sie meist |
| --- | --- |
| **Snapshots** | Frühere Ergebnisse lesen und vergleichen. Das ist der Standard. |
| **Neuer Snapshot** | Gleich ein Modell testen. Es öffnet sich nur das Formular. Nichts wird gesendet, bevor Sie selbst einen Durchlauf starten. |
| **Benchmarks** | Eigene Fragen schreiben oder bearbeiten. |

Die Auswahl gilt ab dem nächsten Start. Die geöffnete Seite bleibt offen.

Starten Sie Modelshot, indem Sie eine Datei öffnen, erscheint diese Datei statt der Startseite.

Im Terminal führt jeder Befehl direkt zu seinem Ergebnis, deshalb gibt es keine Startseite.

### Fenstergröße wiederherstellen

Öffnet das Fenster in der Größe, die es beim Schließen von Modelshot hatte. Standardmäßig eingeschaltet.

Modelshot merkt sich die Breite, die Höhe und ob das Fenster den ganzen Bildschirm gefüllt hat. Die Position merkt es sich nicht, weil Ihr System entscheidet, wo ein Fenster erscheint. Passt die letzte Größe nicht auf den Bildschirm, öffnet sich das Fenster kleiner.

Schalten Sie die Einstellung aus, wird die gemerkte Größe gelöscht. Von da an hat das Fenster bei jedem Start die übliche Anfangsgröße. Sie bietet viel Platz und passt auf Ihren Bildschirm.

Ausschalten sollten Sie sie zum Beispiel, wenn Sie einen Computer mit anderen teilen oder oft zwischen einem großen und einem kleinen Bildschirm wechseln.

Im Terminal bestimmt Ihr Terminal selbst die Größe des Fensters, deshalb gibt es dafür keinen Befehl.

### Standard wiederherstellen

Setzt die Einstellungen für Aussehen und Start zurück. Snapshots, Benchmarks und API-Schlüssel sind nicht betroffen.

Die Schaltfläche steht oben rechts in den **Einstellungen**. Sie wirkt sofort und ohne Rückfrage. Die Meldung **Die Oberfläche hat wieder die Standardeinstellungen.** bestätigt es. Eine Schaltfläche zum Rückgängigmachen gibt es nicht, aber Sie können jede Einstellung neu wählen.

| Wird zurückgesetzt | Wert |
| --- | --- |
| [Sprache](#language) | Englisch |
| [Textgröße](#text-size) | 110 % |
| [Design](#theme) | **System** |
| [Seitenleiste](#sidebar) | **Automatisch** |
| [Bewegung reduzieren](#reduce-motion) | Aus |
| [Startseite](#startup-page) | **Snapshots** |
| [Fenstergröße wiederherstellen](#restore-window-size) | Ein |
| [Erste Schritte](#first-steps) | Sichtbar bis zum fünften Snapshot oder bis jeder Schritt erledigt ist |
| Breite der Liste mit den Antworten | Die Anfangsbreite |

Nicht betroffen sind Ihre Snapshots und Benchmarks, die festgelegte [Vergleichsbasis](#baseline), Ihre [gespeicherten Modelle](#saved-models), Ihre [Einstellungsprofile](#settings-profiles), ein gespeicherter Schlüssel und alles, was [Als Standard speichern](#save-defaults) aufbewahrt hat.

Um das Formular für einen neuen Snapshot auf seine Anfangswerte zurückzusetzen, ändern Sie sie dort und wählen Sie erneut **Als Standard speichern**.

Im Terminal stellt `modelshot config --reset` die Standardwerte eines Durchlaufs wieder her. Für das Aussehen des Fensters gibt es keinen Befehl.

### Menü „Extras“

Aktionen, die zu keiner einzelnen Seite gehören: eine Datei öffnen, den Rundgang starten, das Offline-Beispiel erstellen, den Index neu aufbauen und das Design ändern.

Wählen Sie **Extras** unten in der Seitenleiste.

| Eintrag | Funktion |
| --- | --- |
| **Snapshot öffnen…** | Öffnet einen Snapshot aus einem beliebigen Ordner, ebenso wie Strg+O. Sie können hier auch eine Benchmark-Datei auswählen. Siehe [Snapshot-Datei öffnen](#open-a-snapshot-file). |
| **Rundgang starten** | Zeigt in etwa einer Minute die wichtigsten Teile der App an einem simulierten Beispiel. Siehe [Rundgang](#guided-tour). |
| **Offline-Beispiel ausführen** | Erstellt zwei simulierte Snapshots und öffnet sie als Vergleich. |
| **Index neu aufbauen** | Liest jeden gespeicherten Snapshot erneut und erstellt eine neue Liste. Siehe [Index neu aufbauen](#rebuild-index). |
| **System**, **Hell**, **Dunkel** | Hier wählen Sie die Farben. Siehe [Design](#theme). |
| **Tastenkombinationen** | Zeigt die Liste der Tasten. Siehe [Tastenkombinationen](#keyboard-shortcuts). |
| **Über Modelshot** | Zeigt die Version, das Copyright und die Lizenz von Modelshot. **Lizenz und Quellcode** öffnet die GitHub-Seite von Modelshot in Ihrem Browser. **Lizenz der Schrift** öffnet die Lizenz der Bildschirmschrift. |

**Offline-Beispiel ausführen** braucht weder Konto noch API-Schlüssel noch Netzwerkverbindung. Die beiden Snapshots haben je 12 Fragen. Der erste enthält nur richtige Antworten, der zweite einige falsche. So sehen Sie, wie eine Verschlechterung aussieht. Die Fragen sind jedes Mal dieselben.

Jedes Beispiel wird in einem eigenen Ordner in `examples` gespeichert, in Ihrem [Datenordner](#data-folder). Zu Ihren gespeicherten Snapshots kommt es nicht hinzu. Um eine seiner Dateien später anzusehen, wählen Sie **Snapshot öffnen…**. Diese Ordner können Sie jederzeit löschen.

Das Beispiel bringt eine eigene [Vergleichsbasis](#baseline) mit. Sie verschwindet, wenn Sie zu einer anderen Seite der Seitenleiste gehen oder einen anderen Snapshot öffnen. Hatten Sie selbst eine festgelegt, kommt diese dann zurück.

Solange ein von Ihnen gestarteter Durchlauf läuft, ist das Menü gesperrt. Ein geplanter Durchlauf sperrt es nicht.

Im Terminal ist jeder Eintrag ein eigener Befehl, etwa `modelshot manual`, `modelshot paths` oder `modelshot --version`.

### Tastenkombinationen

Mit Tastenkombinationen öffnen Sie Seiten, bewegen sich durch Ergebnisse und ändern die Textgröße. Keine davon startet einen Durchlauf oder erteilt eine Erlaubnis.

Um die Liste in der App zu sehen, wählen Sie **Extras** und **Tastenkombinationen**, oder drücken Sie Strg+`/`. Auf einem Mac drücken Sie statt Strg die Befehlstaste.

| Überall | Tasten |
| --- | --- |
| Neuer Snapshot | Strg+N |
| Alles durchsuchen | Strg+F oder Strg+K |
| Snapshots | Strg+1 |
| Benchmarks | Strg+2 |
| Zeitplan | Strg+3 |
| Marketplace | Strg+4 |
| Snapshot-Datei öffnen | Strg+O |
| Zurück, vorwärts | Alt+Pfeiltaste nach links, Alt+Pfeiltaste nach rechts |

| Ergebnisse lesen | Tasten |
| --- | --- |
| Übersicht, Antworten oder der letzte Tab | 1, 2 oder 3 |
| Nächste Antwort | Pfeiltaste nach unten oder J |
| Vorherige Antwort | Pfeiltaste nach oben oder K |
| Im Antwortraster bewegen | Die vier Pfeiltasten |
| Die markierte Antwort des Rasters öffnen | Eingabetaste |

| Bedienung | Tasten |
| --- | --- |
| Nächstes Bedienelement | Tabulatortaste |
| Vorheriges Bedienelement | Umschalttaste und Tabulatortaste |
| Das markierte Bedienelement verwenden | Leertaste |
| Seite scrollen | Bild auf, Bild ab, Pos1 oder Ende |
| Text größer, kleiner oder in Standardgröße | Strg und `+`, `-` oder `0` |
| Text größer oder kleiner | Strg und das Mausrad |
| Seitenleiste ein- oder ausklappen | Strg+B |
| Einstellungen | Strg+`,` |
| Bereich schließen | Esc |
| Liste der Tastenkombinationen zeigen | Strg+`/` |

| Hilfe | Tasten |
| --- | --- |
| Hilfe zum aktiven Bedienelement oder zur Seite | F1 |
| Hilfe zu einem Bedienelement | Strg und ein Klick darauf |

Ein Rahmen markiert das Bedienelement, das den Tastaturfokus hat. Halten Sie Strg kurz gedrückt, erhält alles einen Rahmen, zu dem es eine Erklärung gibt. Siehe [Kontexthilfe](#contextual-help).

Weitere Einzelheiten:

- Die Tasten 1, 2, 3, J und K haben keine Wirkung, während Sie in einem Feld tippen. Mit den Pfeiltasten nach oben und unten bewegen Sie sich auch dann durch die Liste der Antworten, wenn Sie darin suchen.
- Die Linie zwischen der Liste der Antworten und der Antwort ist ebenfalls ein Bedienelement. Gehen Sie mit der Tabulatortaste dorthin und ändern Sie die Breite der Liste mit den Pfeiltasten nach links und rechts. Sie können die Linie auch ziehen. Ein Doppelklick stellt die Anfangsbreite wieder her.
- Auf einem Mac gehen Sie mit der Befehlstaste und einer Pfeiltaste [zurück und vorwärts](#back-and-forward). In einem Feld bewegen diese Tasten den Cursor.
- Auf einem Mac schließt Befehl+W das Fenster, und Befehl+M legt es im Dock ab.
- Die Tasten der ersten Tabelle und die für **Einstellungen** und für die Liste der Tastenkombinationen sind gesperrt, solange ein von Ihnen gestarteter Durchlauf läuft. Das gilt auch, solange das Formular **Antwort beurteilen**, ein Dateidialog, die Suche oder ein anderer Dialog offen ist und solange dieses Handbuch als Bereich über der Seite liegt. Strg+B ist in denselben Fällen gesperrt, außer während eines Durchlaufs.
- Entscheidend ist das Zeichen, das eine Taste schreibt, unabhängig vom Tastaturlayout. Auf einer spanischen Tastatur ist Strg+`/` also Strg, Umschalttaste und 7. Bei einem anderen Alphabet, etwa dem griechischen oder russischen, zählt die Taste an derselben Stelle wie auf einer US-Tastatur.
- Die Tasten 1 bis 4 und 0 gelten auch dort als Ziffern, wo dafür die Umschalttaste nötig ist, etwa in Frankreich. Schreibt eine von ihnen `+`, `-` oder `/`, etwa in Tschechien, nehmen Sie für dieses Zeichen den Ziffernblock.
- Im [Rundgang](#guided-tour) wechseln Sie mit den Pfeiltasten nach links und rechts den Schritt, und Esc beendet ihn.

Im Terminal gibt es nur Strg+C. Damit beenden Sie einen Durchlauf geordnet.

### Index neu aufbauen

Liest jede Snapshot-Datei erneut und erstellt den Index neu, den die Liste der Snapshots verwendet. Die Snapshots werden dabei nicht verändert.

Die Liste übernimmt Änderungen im Ordner `snapshots`, solange die App offen ist, auch Snapshots, die ein Befehl in einem Terminal speichert. Bauen Sie den Index in zwei Fällen neu auf:

- Die Liste passt trotzdem nicht zu den Dateien auf dem Datenträger.
- Die Seite „Snapshots“ zeigt **Index nicht verfügbar. Die lokalen Dateien werden direkt gelesen.** Der Index ist beschädigt oder lässt sich nicht öffnen. Die Liste funktioniert trotzdem, kann aber langsamer laden.

Wählen Sie **Extras** und dann **Index neu aufbauen**. Bei vielen oder großen Dateien kann das eine Weile dauern. Am Ende erscheint eine von zwei Meldungen:

- **Snapshot-Dateien erneut gelesen und Verlauf neu aufgebaut.** Die Liste ist aktuell.
- **Snapshot-Dateien erneut gelesen. Der Index konnte nicht geschrieben werden, deshalb werden sie jedes Mal gelesen.** Die Liste stimmt, aber in den [Datenordner](#data-folder) kann nicht geschrieben werden. Prüfen Sie die Zugriffsrechte dieses Ordners und den freien Platz auf dem Datenträger.

Modelshot liest den Ordner auch bei jedem Start und nach jeder Änderung, sodass ein Neuaufbau selten nötig ist. In der Liste stehen nur Dateien, die direkt in `snapshots` liegen und deren Name auf `.modelshot` endet.

Dabei wird jede Datei geprüft. Eine Datei, die die Prüfung nicht besteht, erscheint als **Ungültiger Snapshot** und bleibt, wo sie ist. Derselbe Snapshot unter zwei Namen zählt einmal. Siehe [Unterbrochene, beschädigte und doppelte Dateien](#interrupted-damaged-and-duplicate-files).

Der Index ist die Datei `history.sqlite3` im Datenordner. Er enthält Dateinamen, Zeiten, Anbieter, Modellnamen, Benchmark-Namen und Scores, aber keine Fragen oder Antworten. Ein beschädigter Index wird nicht gelöscht, sondern erhält einen neuen Namen, der mit `history-damaged` beginnt.

Ein Neuaufbau kann keinen Snapshot zurückholen, dessen Datei fehlt. Dafür brauchen Sie eine [Sicherungskopie](#back-up-or-move-your-data).

Im Terminal bewirkt `modelshot history --rebuild` dasselbe und gibt die Liste aus.

## Dateien und Datenschutz

### Datenordner

Der Ordner, der Ihre Snapshots, Benchmarks, Berichte und Einstellungen enthält. Beim Deinstallieren der App wird er nicht gelöscht.

Wo er liegt, steht in den **Einstellungen** bei **Datenordner** unter **Ihre Dateien**. **Pfad kopieren** kopiert den Pfad. Fügen Sie ihn in die Adresszeile einer Dateiverwaltung oder in ein Terminal ein.

| System | Üblicher Ort |
| --- | --- |
| Windows | `%LOCALAPPDATA%\Modelshot\data` |
| macOS | `~/Library/Application Support/io.github.occarjlg6.Modelshot` |
| Linux | `~/.local/share/modelshot` |

Unter Linux kann die Variable `XDG_DATA_HOME` ihn verlegen. Unter Windows und macOS wird der Ordner einer frühen Vorabversion weiter verwendet, falls es einen gibt.

| Im Ordner | Inhalt |
| --- | --- |
| `snapshots` | Ihre Snapshots, jeder in einer eigenen Datei. Eine Datei, die auf `.pending` endet, gehört zu einem laufenden oder zu einem unterbrochenen Durchlauf. |
| `benchmarks` | Die Benchmarks in [Ihrer Bibliothek](#your-library), auch die heruntergeladenen. |
| `exports` | Der vorgeschlagene Ort für Berichte und andere Dateien, die Sie speichern. |
| `examples` | Paare simulierter Snapshots aus dem Rundgang und von **Offline-Beispiel ausführen**. Sie können sie löschen. |
| `recovered` | Dateien unterbrochener Durchläufe, die nach **Offline wiederherstellen** aufbewahrt werden. |
| `marketplace` | Die letzte Liste des [Marketplace](#marketplace-page) und Ihre [Anmeldung](#sign-in-to-a-marketplace). Löschen Sie den Ordner, sind Sie auf diesem Computer abgemeldet. |
| `preferences.json` | Was [Als Standard speichern](#save-defaults) für das Formular eines neuen Snapshots aufbewahrt hat. |
| `saved.json` | Ihre [gespeicherten Modelle](#saved-models) und [Einstellungsprofile](#settings-profiles). |
| `interface.json` | Ihre Auswahl auf der [Seite „Einstellungen“](#settings-page) und die Größe des Fensters. |
| `kept-keys.json` | Die Namen der Anbieter, deren Schlüssel Ihr System speichert. Ein Schlüssel steht nie darin. |
| `baseline.id` | Welcher Snapshot als [Vergleichsbasis](#baseline) festgelegt ist. |
| `unsaved-benchmark.json` | Der Benchmark, an dem Sie schrieben, als Modelshot ohne Rückfrage endete. Er öffnet sich, wenn Sie Modelshot das nächste Mal ohne andere Datei starten. Dann verschwindet diese. |
| `history.sqlite3` | Der [Index](#rebuild-index), eine Liste, die neu erstellt werden kann. |
| `.lock` | Eine leere Datei. Mit ihr wechseln sich die App und das Terminal ab, wenn beide etwas ändern. |

Ordner und Dateien entstehen, wenn sie zum ersten Mal gebraucht werden. Ihr Ordner kann also weniger davon enthalten.

Namen, die mit `preferences-before-reset`, `saved-before-reset`, `interface-damaged`, `history-damaged` oder `unreadable-benchmark` beginnen, gehören zu alten Dateien, die nicht gelesen werden konnten. Modelshot bewahrt sie auf, statt sie zu löschen. Das gilt auch für eine Datei in `benchmarks`, die auf `.damaged` endet. Brauchen Sie den Inhalt nicht, können Sie diese Dateien löschen.

Unter Linux und macOS legt Modelshot seine Ordner und Dateien so an, dass nur Ihr Benutzerkonto sie lesen kann. Unter Windows gelten die Zugriffsrechte des übergeordneten Ordners.

Um einen anderen Ordner zu verwenden, setzen Sie die Variable `MODELSHOT_HOME` auf einen vollständigen Pfad, bevor Sie die App oder einen Befehl starten. Beide verwenden sie. So bleiben verschiedene Projekte getrennt:

```sh
export MODELSHOT_HOME="$HOME/modelshot-work"
modelshot-desktop
```

In PowerShell unter Windows:

```powershell
$env:MODELSHOT_HOME = "$HOME\modelshot-work"
modelshot-desktop
```

Im Terminal gibt `modelshot paths` aus, wo Ihre Dateien liegen, und `modelshot paths --only data` nur diesen Ordner.

### Daten sichern oder verschieben

Kopieren Sie den Datenordner, um Ihre Snapshots zu sichern oder auf einen anderen Computer zu verschieben. Modelshot erstellt keine Sicherungskopien.

So erstellen Sie eine Sicherungskopie:

1. Warten Sie, bis jeder Durchlauf beendet ist, und schließen Sie dann die App.
2. Suchen Sie den [Datenordner](#data-folder). **Pfad kopieren** in den **Einstellungen** gibt Ihnen seinen Ort.
3. Kopieren Sie den ganzen Ordner an einen privaten Ort, etwa auf einen Datenträger, den nur Sie verwenden.

Dateien, die Sie in anderen Ordnern gespeichert haben, gehören nicht dazu. Kopieren Sie sie ebenfalls.

Wenn Sie nicht alles brauchen, wählen Sie aus dieser Liste:

| Kopieren Sie | Damit behalten Sie |
| --- | --- |
| `snapshots` und `baseline.id` | Ihre Ergebnisse und die festgelegte [Vergleichsbasis](#baseline) |
| `benchmarks` | Ihre eigenen und die heruntergeladenen Fragen |
| `exports` | Berichte und andere Dateien, die Sie dort gespeichert haben |
| `preferences.json` und `saved.json` | Gespeicherte Standardwerte, Modelle und Einstellungsprofile |
| `interface.json` | Textgröße, Design und Ihre übrige Auswahl in den **Einstellungen** |

`history.sqlite3` und `marketplace` brauchen Sie nie. Modelshot erstellt die erste Datei und die Liste neu, und Sie können sich erneut anmelden. Lassen Sie `marketplace` aus einer Kopie weg, die andere öffnen können, denn dieser Ordner enthält bis zu 90 Tage lang Ihre [Anmeldung](#sign-in-to-a-marketplace).

API-Schlüssel stehen nicht im Ordner. Haben Sie [einen Schlüssel gespeichert](#remember-a-key), liegt er im Passwortspeicher Ihres Systems, und eine Kopie des Ordners enthält ihn nicht. Geben Sie Ihre Schlüssel auf dem anderen Computer erneut ein.

So ziehen Sie auf einen anderen Computer um oder stellen eine Sicherungskopie wieder her:

1. Installieren Sie Modelshot dort und starten Sie es einmal, damit es den Datenordner gibt. Schließen Sie es dann.
2. Kopieren Sie Ihre Dateien an dieselben Stellen in diesem Ordner. Ersetzen Sie keine Datei, die Sie noch brauchen.
3. Starten Sie die App. Die Snapshots erscheinen in der Liste.

Derselbe Snapshot unter zwei Namen zählt einmal. Um eine einzelne Datei zu prüfen, geben Sie diesem Befehl ihren Pfad:

```sh
modelshot verify before.modelshot
```

Eine ältere Version von Modelshot kann Dateien einer neueren ablehnen. Installieren Sie also dieselbe Version oder eine neuere.

Lassen Sie den Datenordner selbst auf einem Datenträger dieses Computers. Ein Durchlauf mit einem echten Modell muss dort eine Datei sperren, und manche Netzlaufwerke können das nicht. Wird der Ordner in einen Cloud-Dienst kopiert, werden Ihre Fragen und Antworten dorthin gesendet.

> Eine Sicherungskopie ist nicht verschlüsselt. Wer sie öffnen kann, kann jede Frage und jede Antwort darin lesen.

### Private Daten

Beschreibt, welche Daten auf diesem Computer bleiben, welche an andere gesendet werden und was Ihre Dateien verraten können. Modelshot sammelt keine Nutzungsdaten.

Nur in diesen Fällen verlässt etwas diesen Computer:

| Wann | Was gesendet wird und an wen |
| --- | --- |
| Ein Durchlauf mit einem Cloud-Anbieter | Die Fragen, Ihr System-Prompt, die Einstellungen und Ihr API-Schlüssel, an diesen Anbieter. OpenRouter wird außerdem gefragt, was eine Antwort gekostet hat. |
| Ein Durchlauf mit einem Server auf diesem Computer | Die Fragen, Ihr System-Prompt und die Einstellungen, an diesen Server. Der Server kann sie weitergeben, und Modelshot kann das nicht sehen. |
| **Modelle laden** oder die Eingabetaste im Feld **API-Schlüssel** | Eine Anfrage nach der Liste der Modelle, an den Anbieter oder Server, den Sie gewählt haben. Ein Cloud-Anbieter erhält auch Ihren Schlüssel. Es wird keine Frage gesendet. |
| Eine KI-Beurteilung, in einem Terminal gestartet | Die Frage, die erwartete Antwort, die Kriterien und die Antwort, an das Judge-Modell, das Sie angeben |
| **Marketplace** | Eine Anfrage nach der Liste oder nach der Datei und den Bewertungen des Benchmarks, den Sie wählen, an `api.modelshot.dev` oder an die Liste, die Sie stattdessen verwenden. Dort ist Ihre Netzwerkadresse sichtbar. |
| Ein Konto im Marketplace | Ihre Anmeldung und was Sie veröffentlichen, bewerten, schreiben oder melden, wenn Sie die Schaltfläche zum Senden drücken, an denselben Server |
| Ein Link wie **Schlüssel holen** | Ihr Browser öffnet die Seite. |

Keine Frage geht an einen Cloud-Anbieter, bevor Sie es erlauben. Siehe [An Anbieter gesendete Daten](#data-sent-to-providers), [KI-Beurteilung](#ai-judge) und [Seite „Marketplace“](#marketplace-page). Ein gespeicherter Bericht lädt nichts aus dem Netzwerk, wenn Sie ihn öffnen.

Die Dateien sind nicht verschlüsselt. Alle, die sie öffnen können, können sie lesen, auch in einer Sicherungskopie.

| Datei | Was sie verraten kann |
| --- | --- |
| Snapshot oder eine Datei, die auf `.pending` endet | Fragen, erwartete Antworten, Antworten, System-Prompt, Einstellungen und gemeldete Kosten |
| Benchmark | Fragen, erwartete Antworten und Erklärungen |
| `saved.json` | Namen Ihrer Modelle, Serveradressen und die System-Prompts Ihrer Profile |
| `preferences.json` und der Index | Dateinamen, Zeiten, Scores, Modellnamen und die Serveradresse |
| Datei mit der Anmeldung in `marketplace` | Ihr GitHub-Name. Wer die Datei hat, kann Ihr Marketplace-Konto verwenden, bis Sie sich abmelden, höchstens 90 Tage lang. |
| Antwortbogen | Die Fragen und die Antworten, die Sie eingegeben haben |
| Datei, die auf `.private.json` endet | Die erwarteten Antworten eines Antwortbogens |
| Bericht mit allen Inhalten | Fast alles aus dem Snapshot |

Ein Bericht mit **Nur Gesamtwerte** lässt Fragen, Antworten, Namen und Einstellungen weg. Auch kleine Summen können noch etwas verraten. Lesen Sie den Bericht also, bevor Sie ihn weitergeben. Siehe [Bericht exportieren](#export-a-report).

Ein [API-Schlüssel](#api-key) wird nie in eine Datei von Modelshot geschrieben. Er bleibt im Arbeitsspeicher, bis Sie die App schließen. Setzen Sie das Häkchen, um den [Schlüssel zu speichern](#remember-a-key), bewahrt ihn der Passwortspeicher Ihres Systems auf. Das schützt den Schlüssel, wenn jemand Ihren Datenträger kopiert, aber nicht vor einem anderen Programm, das unter Ihrem Benutzerkonto läuft. Siehe [Schlüssel speichern](#remember-a-key).

Modelshot sucht auch in Ihren Texten und Dateien nach den Schlüsseln, die es kennt:

- Wiederholt eine Antwort Ihren Schlüssel, wird die Antwort verworfen.
- Ein Durchlauf, dessen Fragen oder System-Prompt den Schlüssel enthalten, startet nicht.
- Ein Benchmark, ein gespeichertes Modell, ein Einstellungsprofil oder gespeicherte Standardwerte, die den Schlüssel enthalten, werden abgelehnt.
- Ein Bericht, der einen Schlüssel enthält, wird nicht gespeichert, egal ob Sie den Schlüssel eingegeben haben, ob er gespeichert ist oder ob eine [Umgebungsvariable](#api-key) ihn enthält.
- Ein Snapshot, der den Schlüssel einer Umgebungsvariablen enthält, wird nicht geöffnet. Nach einem eingegebenen oder gespeicherten Schlüssel wird dort nicht gesucht.

Gefunden wird nur ein vollständiger Schlüssel mit mindestens 8 Zeichen, nicht ein Teil davon oder eine veränderte Form. Ein gespeicherter Schlüssel wird nicht gefunden, solange der Passwortspeicher gesperrt ist. Geben Sie einen Schlüssel also nie in eine Frage, eine Modell-ID, einen System-Prompt oder einen Befehl ein. Wenn andere einen Schlüssel gesehen haben könnten, widerrufen Sie ihn auf der Website des Anbieters.

Bevor Sie Modelshot von einem Computer entfernen, entfernen Sie bei jedem Anbieter das Häkchen bei **Diesen Schlüssel sicher in … speichern**. Sonst bleiben die [gespeicherten Schlüssel](#remember-a-key) im Passwortspeicher.

Eine Prüfsumme in einem Snapshot zeigt, dass die Datei nicht versehentlich geändert wurde. Sie beweist nicht, wer sie geschrieben hat.

Wenn Sie ein Sicherheitsproblem finden, beschreiben Sie es nicht in einem öffentlichen Issue. Melden Sie es über die [Sicherheitsseite](https://github.com/occarjlg6/modelshot/security).

### Beschädigte Einstellungen

Die Datei mit den Standardwerten kann nicht gelesen werden, und Modelshot verwendet Offline-Standardeinstellungen. Snapshots sind nicht betroffen, und die beschädigte Datei bleibt erhalten.

Über jeder Seite steht dann diese Meldung: **preferences.json konnte nicht gelesen werden. Modelshot wurde mit den Offline-Standardeinstellungen gestartet.** Die übliche Ursache ist eine Änderung von Hand, ein Wert außerhalb seiner Grenzen, ein beschädigter Datenträger oder eine Datei einer neueren Version.

Sie können wie gewohnt arbeiten. Das Formular für einen neuen Snapshot beginnt mit einer Simulation, damit nichts versehentlich gesendet wird. Bis Sie das Problem lösen, fehlt **Als Standard speichern** im Formular, und Befehle, die die Standardwerte verwenden, etwa `modelshot snapshot`, brechen mit dieser englischen Meldung ab: **cannot read preferences.json safely.**

So lösen Sie es:

1. Stoppen Sie einen Durchlauf oder einen Zeitplan, wenn einer aktiv ist. So lange ist die Schaltfläche gesperrt.
2. Wählen Sie in der Meldung **Alte Datei behalten und Standard wiederherstellen**.
3. Lesen Sie den Hinweis, der erscheint. Auf **Offline-Standardeinstellungen wiederhergestellt. Bisherige Einstellungen gespeichert unter** folgt der Ort der alten Datei.
4. Füllen Sie das Formular für einen [neuen Snapshot](#new-snapshot) erneut aus und wählen Sie **Als Standard speichern**. Die Schaltfläche steht unter **Erweiterte Einstellungen**.

Die alte Datei kommt in einen Ordner im [Datenordner](#data-folder), dessen Name mit `preferences-before-reset` beginnt. Sie können sie mit einem Texteditor öffnen, um Ihre früheren Werte nachzusehen. Auch das Formular kehrt zu seinen Anfangswerten zurück. Schließen Sie einen Snapshot, den Sie gerade vorbereiten, also ab, bevor Sie die Schaltfläche wählen.

Die Offline-Standardeinstellungen sind:

| Einstellung | Wert |
| --- | --- |
| Anbieter und Modell | Simulation, alle richtig |
| Umfang des Benchmarks | Schnell |
| Versuche pro Frage | 1 |
| Max. Ausgabe-Token | 512 |
| Zusatzaufgaben und Serveradresse | Keine |

Zwei andere Dateien können auf dieselbe Weise beschädigt sein:

- Bei `saved.json` meldet das Formular **Die gespeicherten Modelle und Profile können nicht gelesen werden.** Wählen Sie **Details** und dann **Alte Datei behalten und neu beginnen**. Die alte Datei kommt in einen Ordner, dessen Name mit `saved-before-reset` beginnt, und Ihre Listen gespeicherter Modelle und Profile sind wieder leer. Eine Modell-ID können Sie auch ohne sie eingeben.
- Bei `interface.json` kehrt Ihre Auswahl in den **Einstellungen** ohne Meldung zum Standard zurück. Legen Sie sie erneut fest. Die alte Datei bleibt unter einem Namen erhalten, der mit `interface-damaged` beginnt.

Im Terminal bewirkt `modelshot config --reset` dasselbe für die Standardwerte und `modelshot saved reset` für die gespeicherten Modelle und Profile. Ist die App offen, starten Sie sie danach neu.

## Befehlszeile

### Grundlagen der Befehlszeile

Das Befehlszeilenprogramm bietet die Funktionen der App in einem Terminal. Es verwendet dieselben Dateien und läuft auch auf Systemen ohne grafischen Desktop.

Der Befehl gehört zum selben Paket wie die App. Geben Sie in diesem Ordner statt `modelshot` unter Linux und macOS `./modelshot` ein, in PowerShell `.\modelshot.exe`. Aus dem Quellcode führen Sie `cargo fetch --locked` und dann `cargo install --path crates/modelshot-cli --frozen` aus.

Beginnen Sie mit diesen Befehlen. Sie brauchen keinen Schlüssel und senden nichts:

```sh
modelshot demo
modelshot snapshot --model mock:perfect --seed 42
modelshot history
```

| Befehl | Funktion |
| --- | --- |
| `init`, `config`, `paths` | [Datenordner und Standardwerte einrichten](#setup-commands) |
| `demo` | Speichert ein simuliertes Paar von Snapshots und vergleicht sie |
| `manual` | Zeigt dieses Handbuch |
| `snapshot`, `recheck`, `watch` | [Befehle zum Erstellen und Wiederholen](#capture-and-repeat-commands) |
| `prepare`, `import` | [Befehle für den manuellen Import](#manual-answer-commands) |
| `inspect`, `compare`, `find`, `verify` | [Befehle zum Lesen](#reading-commands) |
| `regrade`, `review`, `judge` | [Befehle zum Bewerten und Beurteilen](#grading-and-review-commands) |
| `export`, `share`, `history`, `baseline`, `trend`, `recover` | [Befehle für Export und Verlauf](#export-and-history-commands) |
| `benchmark` | [Befehle für Benchmarks](#benchmark-commands) |
| `marketplace` | [Befehle für den Marketplace](#marketplace-commands) |
| `key`, `models`, `saved` | [Befehle für Schlüssel und Modelle](#key-and-model-commands) |
| `calibrate`, `power`, `sandbox` | [Befehle für die Studienplanung](#study-design-commands) |

`modelshot help` und `modelshot --help` listen alle Befehle in Gruppen auf, dazu die Variablen und die Exit-Codes, die unten stehen. `modelshot snapshot --help` erklärt die Optionen eines einzelnen Befehls, und `modelshot --version` zeigt die Version und die Lizenz.

Wörter in Großbuchstaben sind Platzhalter für Werte. Schreiben Sie Dezimalzahlen als `0.7` oder `0,7` und ganze Zahlen als `1000` oder `1,000`. Ein `\` am Ende einer Zeile heißt, dass der Befehl in der nächsten Zeile weitergeht. In PowerShell lassen Sie es weg und schreiben den ganzen Befehl in eine Zeile.

**Die App und das Terminal**

Alles, was im Fenster geht, geht auch hier. Die meisten Abschnitte dieses Handbuchs haben eine Zeile, die mit „Im Terminal“ beginnt und den Befehl nennt. Snapshots, Benchmarks, Standardwerte, gespeicherte Modelle, Einstellungsprofile, gespeicherte Schlüssel und die festgelegte Vergleichsbasis werden gemeinsam verwendet. Eine Änderung an einer Stelle erscheint also auch an der anderen. Ein offenes Fenster übernimmt Standardwerte und gespeicherte Schlüssel erst beim nächsten Start.

**Erlaubnis und Schlüssel**

- Ein Durchlauf startet, sobald Sie die Eingabetaste drücken. Kein Befehl fragt nach, ob Sie sicher sind, deshalb funktionieren alle in einem Skript.
- Ein Cloud-Anbieter wird nur mit `--allow-remote` verwendet. Ein Server auf diesem Computer braucht diese Option nicht.
- Geben Sie keinen Schlüssel in einen Befehl ein, denn Terminals führen eine Liste Ihrer Eingaben. Wenn Sie es doch tun, wird der Befehl abgelehnt oder findet nichts, und er wiederholt den Schlüssel nicht. Erstellen Sie dann beim Anbieter einen neuen. Nur ein Name für `--out` wird nicht geprüft. Ein Schlüssel kommt aus einer Umgebungsvariablen oder aus denen, die Sie [gespeichert](#key-and-model-commands) haben.

**Dateien**

- Ein Ergebnis ersetzt nie eine Datei. Ist der Name schon vergeben, erscheint **already exists. Choose a new filename to preserve the original**.
- Den Ordner für ein Ergebnis muss es schon geben. Nur `demo` erstellt seinen Ordner selbst.
- Ein Name mit der Endung einer anderen Art von Datei wird abgelehnt, etwa `answers.csv` für einen Snapshot oder `quiz.modelshot` für eine Fragendatei. Die Endung `.json` funktioniert für alle, außer für eine Kopie von `benchmark export` und das PDF von `manual`. Ein Name ohne Endung bleibt, wie er ist, oder erhält die übliche, wo dieses Kapitel es sagt.
- `export` und `benchmark export` nehmen auch einen Ordner an und wählen den Namen selbst. Jeder andere Befehl, der einen Snapshot, eine Fragendatei oder einen Benchmark speichert, meldet mit **is a folder**, dass es ein Ordner ist, und zeigt einen vollständigen Namen.
- Ohne `--out` kommt ein neuer Snapshot in Ihren Ordner `snapshots`. Lässt sich die Datei am Ende des Durchlaufs nicht schreiben, zum Beispiel, weil inzwischen eine andere ihren Namen hat, bleiben die Antworten in einer Datei daneben, die auf `.pending` endet, und die Meldung nennt den Befehl, der sie speichert. Fehlt auch diese Datei, kommt der Snapshot in Ihren Ordner `snapshots`, und die Meldung nennt den Ort.

**Ausgabe und Exit-Codes**

Ergebnisse gehen an die Standardausgabe, also den Text, den ein Skript mit `>` in einer Datei speichern kann. Der Grund eines Fehlers und der Fortschritt eines echten Durchlaufs gehen an die Standardfehlerausgabe, die auf dem Bildschirm bleibt.

| Exit-Code | Bedeutung |
| --- | --- |
| 0 | Der Befehl hat seine Arbeit getan. Dazu gehört auch ein Durchlauf, bei dem einige Antworten fehlen, solange eine vollständig eingetroffen ist. |
| 1 | Der Befehl ist fehlgeschlagen, oder eine Prüfung, die Sie verlangt haben, wurde nicht bestanden. Der Grund beginnt mit `modelshot:`. |
| 2 | Der Befehl wurde nicht verstanden, zum Beispiel wegen einer falschen Option. Der Grund beginnt mit `error:` oder mit `modelshot:`, wenn Sie möglicherweise einen Schlüssel eingegeben haben. |
| 130 | Sie haben einen Durchlauf mit Strg+C gestoppt, oder das Programm, das seine Ausgabe gelesen hat, wurde geschlossen. |

Der Code 1 heißt nicht immer, dass nichts gespeichert wurde. Ist keine Antwort eines echten Modells vollständig eingetroffen oder hat ein Judge-Modell kein brauchbares Urteil geliefert, wird zuerst das Ergebnis gespeichert und seine Datei genannt.

**Einen Durchlauf stoppen**

Strg+C beendet einen Durchlauf nach der laufenden Anfrage und speichert die Antworten, die eingetroffen sind. Drücken Sie die Tasten ein zweites Mal, um sofort abzubrechen. Die letzte Zeile nennt dann, was erhalten bleibt:

- **The answers so far are kept.** Die bisherigen Antworten bleiben erhalten. Der Befehl dahinter, `modelshot recover` mit einer Datei, speichert sie.
- **No answer had arrived.** Es war keine Antwort eingetroffen. Sie können die Datei löschen, die genannt wird. Die letzte Anfrage kann trotzdem Geld gekostet haben.
- **Nothing was saved.** Es wurde nichts gespeichert. Ein Judge-Modell wurde gefragt, und diese Anfrage kann trotzdem Geld gekostet haben.
- **The snapshot is saved in** und eine Datei: Der Snapshot ist dort gespeichert. Der Durchlauf war schon vorbei.

Leiten Sie die Ausgabe an ein anderes Programm weiter, etwa `head`, und wird dieses Programm geschlossen, endet der Durchlauf wie nach dem ersten Strg+C. Unter Windows bemerkt ein Durchlauf das nur vor seiner ersten Anfrage.

Unter Windows beendet das Schließen des Terminalfensters einen Durchlauf sofort. `modelshot recover` speichert danach die eingegangenen Antworten.

Damit ein langes `watch` weiterläuft, nachdem Sie das Terminal geschlossen haben, starten Sie es unter Linux und macOS mit `nohup`. Unter Linux stoppen Sie es dann mit dem Befehl `kill` und der Nummer des Prozesses, und die Antworten werden gespeichert. Unter macOS endet es dabei sofort, und `modelshot recover` speichert die Antworten.

**Variablen für die Ordner**

| Variable | Was sie ändert |
| --- | --- |
| `MODELSHOT_HOME` | Den [Datenordner](#data-folder). Sie braucht einen vollständigen Pfad. Ohne sie wird der übliche Ordner Ihres Systems verwendet. |
| `MODELSHOT_MARKETPLACE` | Den Ort des [Marketplace](#marketplace-page), eine `https`-Adresse oder einen Ordner. Ohne sie verwendet Modelshot seinen eigenen unter `https://api.modelshot.dev/v1/`. |

Auch die App liest beide Variablen. Setzen Sie sie, bevor Sie die App starten. Dieser Befehl zum Beispiel erstellt unter Linux und macOS einen zweiten Datenordner, getrennt von Ihrem eigenen:

```sh
MODELSHOT_HOME="$HOME/trial" modelshot init
```

### Snapshot angeben

Befehle, die einen Snapshot lesen, nehmen eine Datei, die ersten Zeichen seiner ID, den neuesten Snapshot oder die festgelegte Vergleichsbasis an.

| Was Sie eingeben | Welcher Snapshot |
| --- | --- |
| `before.modelshot` | Diese Datei, wo immer sie ist |
| `63152ef1` | Der in Ihrem Ordner `snapshots`, dessen ID so beginnt. Vier Zeichen genügen, wenn keine andere ID mit ihnen beginnt. |
| `latest` | Der neueste in Ihrem Ordner `snapshots` |
| `baseline` | Der, den Sie als [Vergleichsbasis](#baseline) festgelegt haben |

`modelshot history` zeigt die ID jedes Snapshots. Schreiben Sie `./` vor eine Datei, deren Name mit einem Bindestrich beginnt. Liegt in dem Ordner, in dem Ihr Terminal ist, eine Datei mit einem dieser Namen, hat sie Vorrang vor einem gespeicherten Snapshot. In diesem Kapitel und in der Hilfe steht `SNAPSHOT` für jede dieser Angaben.

```sh
modelshot baseline latest
modelshot compare baseline latest
```

`modelshot baseline SNAPSHOT` legt einen Snapshot aus Ihrem Ordner `snapshots` als Vergleichsbasis fest, wie in der App das Lesezeichen neben jedem Snapshot. Kopieren Sie eine Datei von einem anderen Ort zuerst dorthin. Ohne Angabe zeigt der Befehl die festgelegte Vergleichsbasis, und `--clear` hebt die Festlegung auf.

### Befehle zum Einrichten

Damit erstellen Sie den Datenordner, ändern die Standardwerte für neue Snapshots und lesen dieses Handbuch. Diese Befehle arbeiten offline.

`init` erstellt den [Datenordner](#data-folder) und zeigt, wo er ist. Jeder andere Befehl erstellt ihn auch, wenn er ihn braucht. `paths` zeigt nur, wo Ihre Dateien liegen. Für ein Skript gibt `modelshot paths --only snapshots` einen Pfad aus und sonst nichts. Die anderen Namen sind `data`, `preferences`, `index`, `benchmarks`, `saved` und `exports`.

`config` zeigt Ihre Standardwerte. Mit einer Option ändert der Befehl sie, auch für die App:

```sh
modelshot config --provider ollama --model llama3.2
modelshot config --preset standard --writing true
```

| Option von `config` | Anfangswert | Funktion |
| --- | --- | --- |
| `--provider NAME` | `mock` | [Anbieter](#provider). Geben Sie auch `--model` an, wenn er sich ändert. |
| `--model NAME` | `perfect` | [Modell-ID](#model-identifier) |
| `--saved-model NAME` | Keins | Ein Modell, das Sie [gespeichert](#saved-models) haben, statt der beiden Optionen darüber. Sein Alias funktioniert nur hier und nicht hinter `--model`. |
| `--endpoint URL` | `usual` | [Serveradresse](#server-address) von Ollama oder einem anderen Server auf diesem Computer. `usual` kehrt zur üblichen zurück. |
| `--preset NAME` | `quick` | [Umfang des Benchmarks](#benchmark-size): `quick`, `standard` oder `thorough` |
| `--repeats N` | 1 | [Versuche pro Frage](#attempts-per-task), 1 bis 10 |
| `--max-output-tokens N` | 512 | [Max. Ausgabe-Token](#output-token-cap), 1 bis 32768 |
| `--code`, `--writing`, `--repository` | `false` | Ob neue Snapshots diese [Zusatzaufgaben](#extra-tasks) haben. Schreiben Sie `true` oder `false` hinter die Option. |
| `--reset` | Aus | Legt die alte Datei beiseite und stellt die Offline-Standardeinstellungen wieder her. Verwenden Sie die Option allein. |

`mock` ist der Name der [Simulation](#simulated-responses).

| Option von `demo` | Standard | Funktion |
| --- | --- | --- |
| `--out FOLDER` | Neuer Ordner unter `modelshot-runs` | Der Ordner für das Paar, den es noch nicht geben darf. Das Paar kommt nicht zu Ihren gespeicherten Snapshots hinzu. Der übliche Ort liegt in dem Ordner, in dem Ihr Terminal ist. |
| `--seed N` | 42 | Welche Fragen verwendet werden |
| `--legacy` | Aus | Erstellt das Beispiel der ersten Version mit drei Fragen |

`manual` allein listet die Abschnitte dieses Handbuchs auf Englisch auf. `modelshot manual seed` gibt einen Abschnitt aus, und nach anderen Wörtern wird gesucht.

| Option von `manual` | Funktion |
| --- | --- |
| `--search` | Listet die Abschnitte mit diesen Wörtern auf, auch wenn einer genau so heißt |
| `--all` | Gibt das ganze Handbuch aus |
| `--out FILE` | Speichert das ganze Handbuch als PDF-Datei. Der Name muss auf `.pdf` enden. |

### Befehle zum Erstellen und Wiederholen

Diese Befehle führen einen Benchmark aus, wiederholen einen gespeicherten Snapshot einmal oder wiederholen ihn in einem festen Intervall.

```sh
modelshot snapshot --model mock:perfect --seed 42
modelshot recheck latest --model mock:regressed
modelshot watch latest --every 1s --runs 2
```

Das sind Simulationen. Fügen Sie vor einem echten Durchlauf `--dry-run` hinzu. Die Option zeigt, an wen der Durchlauf Anfragen senden würde, die Einstellungen, die höchste Zahl der Anfragen und ob es einen Schlüssel gibt. Sie sendet nichts. Mit dem Namen Ihres Modells:

```sh
modelshot snapshot --provider openai --model MODEL_ID --dry-run
```

> Bei einem Cloud-Anbieter sendet `--allow-remote` statt `--dry-run` die Fragen und kann Geld kosten.

**Fragen für einen Snapshot**

Ihre Standardwerte sind die, die `modelshot config` zeigt. Eine wiederholte Frage (Replay) kommt bei jedem erneuten Test unverändert wieder, und eine neue (Fresh) wird durch eine andere derselben Art ersetzt.

| Option | Standard | Funktion |
| --- | --- | --- |
| `--preset NAME` | Ihr eigener | [Umfang](#benchmark-size): `quick`, `standard` oder `thorough` |
| `--seed N` | Aus der Uhrzeit | [Seed](#seed), eine ganze Zahl, die die Fragen auswählt |
| `--repeats N` | Ihr eigener | [Versuche](#attempts-per-task) für jede Frage, 1 bis 10 |
| `--difficulty N` | Gemischt | [Stufe](#difficulty) 1, 2 oder 3 für alle Fragen |
| `--code` | Ihr eigener | Fügt zwei [Rust-Programme](#extra-tasks) hinzu, die das Modell schreiben soll, eine wiederholte und eine neue Frage. `--no-code` lässt sie weg, wenn Ihre Standardwerte sie hinzufügen. |
| `--writing` | Ihr eigener | Fügt zwei Fragen mit [Freitextantworten](#extra-tasks) hinzu, die eine Person oder ein Judge-Modell bewerten muss. Das Gegenteil ist `--no-writing`. |
| `--repository` | Ihr eigener | Fügt zwei [Reparaturen in mehreren Dateien](#extra-tasks) hinzu. Das Gegenteil ist `--no-repository`. |
| `--pack NAME` | Keiner | Verwendet statt der mitgelieferten Fragen einen [Benchmark](#benchmark-commands) aus Ihrer Bibliothek, eine Datei oder `example`. Von den Optionen darüber passen nur `--seed` und `--repeats` dazu. `--benchmark` ist dieselbe Option. |

**Modell, für alle drei Befehle**

`recheck` und `watch` übernehmen die Werte des Snapshots, den Sie angeben, statt Ihrer Standardwerte. Wenn Sie den Anbieter ändern, geben Sie auch `--model` an. Die Einstellungen und Limits werden auf den neuen Anbieter übertragen. Nicht übertragen werden der System-Prompt, der Betrag von `--stop-at` und eine Einstellung, die der neue Anbieter nicht unterstützt. Das Programm nennt sie.

| Option | Standard | Funktion |
| --- | --- | --- |
| `--provider NAME` | Ihr eigener | `mock`, `ollama`, `compatible`, `openai`, `openrouter`, `anthropic` oder `gemini` |
| `--model NAME` | Ihr eigener | [Modell-ID](#model-identifier). Eine Simulation ist `mock:perfect`, `mock:regressed` oder `mock:flaky`. |
| `--saved-model NAME` | Keins | Ein Modell, das Sie [gespeichert](#saved-models) haben, statt der beiden Optionen darüber. Sein Alias funktioniert nur hier und nicht hinter `--model`. |
| `--endpoint URL` | Ihr eigener | [Serveradresse](#server-address) für `ollama` und `compatible`. Bei einem erneuten Test müssen Sie eine Adresse, die weder die übliche noch Ihr Standardwert ist, erneut angeben. |
| `--saved-profile NAME` | Keins | Übernimmt die Einstellungen eines [Profils](#settings-profiles). Eine Option, die Sie eingeben, hat Vorrang. |
| `--default-settings` | Aus | Verwendet die üblichen Einstellungen statt der des Snapshots oder Ihrer Standardwerte. Der System-Prompt und der Betrag von `--stop-at` bleiben. |
| `--system TEXT` | Keiner | [System-Prompt](#system-prompt). Bei einem leeren Text wird keiner gesendet. |
| `--system-file FILE` | Keine | Dasselbe aus einer Textdatei, bis zu 16 KiB |
| `--temperature N` | Wird nicht gesendet | [Temperatur](#temperature), 0 bis 2, oder 0 bis 1 für `anthropic` |
| `--top-p N` | Wird nicht gesendet | [Top-p](#top-p), 0 bis 1 |
| `--reasoning-effort WORD` | Wird nicht gesendet | [Reasoning-Aufwand](#reasoning-effort): `minimal`, `low`, `medium`, `high` oder `xhigh`. Nur für `openai`, `openrouter` und `compatible`. |
| `--max-output-tokens N` | Ihr eigener | [Max. Ausgabe-Token](#output-token-cap), 1 bis 32768 |
| `--timeout-seconds N` | 90 | [Zeitlimit](#timeout) für jede Anfrage, 1 bis 900 Sekunden |
| `--retries N` | 0 | [Retries](#retries) nach einer fehlgeschlagenen Anfrage, 0 bis 3 |
| `--max-requests N` | Kein Limit | [Max. Anfragen](#max-requests) für jeden Snapshot, einschließlich Retries |
| `--stop-at USD` | Keiner | [Stopp ab gemeldeten Kosten (USD)](#stop-after-reported-usd), nur für `openrouter`. Bei `watch` zählen alle Durchläufe zusammen. |
| `--budget USD` | Keins | Wird immer abgelehnt, weil kein Anbieter ein festes Limit garantiert. Es wird nichts gesendet. |
| `--allow-remote` | Aus | Erlaubt einen Cloud-Anbieter |
| `--key-from WHERE` | `auto` | [Welcher Schlüssel verwendet wird](#key-and-model-commands): `auto`, `env`, `saved`, `ask` oder `stdin`. Nur für einen Cloud-Anbieter. |

Eine Simulation nimmt keine der Optionen von `--endpoint` bis `--stop-at` an, außer `--default-settings`.

**Nur für recheck und watch**

| Option | Standard | Funktion |
| --- | --- | --- |
| `--keep-system-prompt` | Aus | Sendet den System-Prompt des Snapshots auch an einen anderen Anbieter |
| `--unset NAME` | Keiner | Verzichtet auf eine Einstellung des Snapshots: `system`, `temperature`, `top-p`, `reasoning-effort`, `max-output-tokens`, `max-requests` oder `stop-at`. Wiederholen Sie die Option für mehrere. Sie hat auch Vorrang vor einem Profil und kann nicht neben der Option stehen, die dasselbe festlegt. |
| `--fresh-seed N` | Aus der Uhrzeit | Seed der neuen Fragen, für `recheck`. Wiederholt er frühere Fragen, wird ein anderer verwendet und angezeigt. |
| `--every TIME` | Pflichtangabe | [Intervall](#interval), in dem `watch` wiederholt: eine ganze Zahl mit `s`, `m`, `h`, `d` oder `w`, etwa `30m`. Von `1s` bis `365d`. |
| `--runs N` | Kein Limit | [Anzahl der Durchläufe](#number-of-runs) von `watch`. Bei einem Cloud-Anbieter müssen Sie sie angeben. |
| `--start-now` | Aus | Startet den ersten Durchlauf von `watch` sofort und nicht erst nach dem ersten Intervall |

**Ausführen und speichern**

| Option | Standard | Funktion |
| --- | --- | --- |
| `--dry-run` | Aus | Zeigt den Plan und endet dann |
| `--show-questions` | Aus | Gibt zusammen mit `--dry-run` den System-Prompt und jede Frage so aus, wie das Modell sie erhalten würde. Bei `watch` sind das die wiederholten Fragen, weil die neuen erst beim Start jedes Durchlaufs ausgewählt werden. |
| `--execute-code` | Aus | [Führt eingereichte Rust-Programme](#code-execution) in einem isolierten Container aus |
| `--out FILE` | Ordner `snapshots` | Wohin gespeichert wird. Nicht für `watch`, das immer diesen Ordner verwendet. |

`recheck` gibt nach dem Speichern auch einen Vergleich aus, außer wenn nur einer der beiden Snapshots eine Simulation ist. `watch` gibt nach jedem Durchlauf eine Zeile mit dem Vergleich aus.

`watch` arbeitet, solange sein Terminal offen ist. Einen Durchlauf, der starten würde, während der vorige noch läuft, überspringt es. Es endet nach dem letzten Durchlauf, wenn der Betrag von `--stop-at` erreicht ist oder wenn ein Durchlauf fehlschlägt oder vorzeitig stoppt.

### Befehle für den manuellen Import

Erstellen Sie einen Antwortbogen für ein Modell, auf das Modelshot nicht zugreifen kann, und importieren Sie den ausgefüllten Bogen zur Bewertung.

1. Schreiben Sie den Antwortbogen. Eine zweite Datei, `sheet.json.private.json`, enthält die erwarteten Antworten. Lassen Sie beide zusammen und zeigen Sie dem Modell die zweite nicht.
2. Geben Sie jeden `prompt` in einer neuen Unterhaltung ein und schreiben Sie die Antwort in das zugehörige `answer`, zwischen Anführungszeichen. Schreiben Sie darin einen Zeilenumbruch als `\n`, ein Anführungszeichen als `\"` und einen umgekehrten Schrägstrich als `\\`. Lassen Sie `null` stehen, wo Sie keine Antwort haben.
3. Importieren Sie den Antwortbogen.

```sh
modelshot prepare --seed 42 --out sheet.json
modelshot import sheet.json --model "my chat" --subject consumer
```

`prepare` nimmt die Optionen von [snapshot](#capture-and-repeat-commands) an, die die Fragen betreffen, etwa `--preset`, `--writing` und `--pack`, und diese:

| Option | Standard | Funktion |
| --- | --- | --- |
| `--out FILE` | Pflichtangabe | Name des neuen Antwortbogens |
| `--baseline SNAPSHOT` | Keiner | Wiederholt die Fragen eines Snapshots und fügt neue hinzu |

Mit `--baseline` wählt die Option `--seed` nur die neuen Fragen aus. Die anderen Optionen für die Fragen werden abgelehnt.

| Option von `import` | Standard | Funktion |
| --- | --- | --- |
| `--model NAME` | Pflichtangabe | Der Name, der für das Modell gespeichert wird. `--saved-model NAME` nimmt ihn von einem gespeicherten. |
| `--subject NAME` | `unknown` | Woher die Antworten stammen: `consumer` für eine Chat-App, `local` für ein Modell auf Ihrem Computer, `agent` für ein Programm, das in mehreren Schritten arbeitet, `api` für eine direkte Verbindung oder `unknown`. Das ist eine Notiz und ändert die Bewertung nicht. |
| `--execute-code` | Aus | [Führt eingereichte Rust-Programme aus](#code-execution) |
| `--out FILE` | Ordner `snapshots` | Wohin der Snapshot gespeichert wird |

Ein Eintrag im Antwortbogen sieht gekürzt so aus. Ändern Sie nur die letzte Zeile:

```json
{
  "task": "replay-002",
  "attempt": 1,
  "prompt": "Solve 9 * (x + (40)) - (-15) = 141 for x...",
  "answer": "-26"
}
```

Eine Antwort darf höchstens 32 KiB haben. Eine Antwort, bei der `null` stehen bleibt, gilt als **Fehlt** und nicht als falsch. Ändern Sie die Reihenfolge der Einträge nicht. Ein Antwortbogen, der mit `--baseline` entstanden ist, wird als erneuter Test importiert. Sie können ihn also mit diesem Snapshot vergleichen, außer wenn jener eine Simulation ist. In der App finden Sie dieselbe Funktion unter [Manueller Import](#manual-import).

Keiner der beiden Befehle sendet etwas. Was Sie auf der Seite eines Modells eingeben, geht an dessen Anbieter.

### Befehle zum Lesen

Diese Befehle zeigen einen Snapshot, prüfen, ob er unversehrt ist, und vergleichen zwei Snapshots. Sie senden keine Anfragen und ändern keine Dateien.

- `inspect` zeigt die Einstellungen, die Scores und jede Frage mit ihrer Antwort und Bewertung.
- `compare` zeigt, was sich zwischen zwei Snapshots geändert hat und wie sicher das ist. Der ältere steht zuerst. Der Befehl zeigt die Antworten, die sich geändert haben, und `--details` zeigt den Rest.
- `find` sucht nach Wörtern in den Fragen und Antworten.
- `verify` prüft die Prüfsumme, die Fragen und die automatischen Scores.

```sh
modelshot inspect latest --list
modelshot inspect latest --task replay-001 --text
modelshot compare baseline latest --only changed
modelshot find latest "train" --limit 5
modelshot verify latest
```

| Option von `inspect` und `compare` | Funktion |
| --- | --- |
| `--list` | Zeigt für jede Antwort eine Zeile, wie das [Antwortraster](#answer-map) |
| `--task ID` | Zeigt eine Frage nach ihrer ID in der Liste, etwa `replay-001`, oder nach ihrer ID oder Nummer in Ihrem eigenen Benchmark. Eine ID hat Vorrang vor einer Nummer. `--attempt N` zeigt einen einzelnen Versuch davon. `--question` ist dieselbe Option. |
| `--only KIND` | Zeigt eine Art von Antworten: `below` ohne volle Punktzahl, `ungraded` ohne Bewertung, `waiting` für solche, die auf eine Person warten, `all` für alle oder in einem Vergleich `changed` für geänderte |
| `--failures` | Lässt die Antworten mit voller Punktzahl weg. In einem Vergleich zeigt die Option die Antworten auf wiederholte Fragen, die nicht die volle Punktzahl haben, und die, deren Bewertung weggefallen ist. |
| `--search WORDS` | Zeigt die Fragen mit diesen Wörtern in ihrer ID, ihrer Kategorie, ihrer Fähigkeit oder ihrem Titel. Kategorie und Fähigkeit funktionieren auch zusammen, etwa `programming/rust-iterators`. |
| `--text` | Zeigt Frage, erwartete Antwort und Antwort so, wie sie geschrieben wurden, mit ihren Zeilenumbrüchen |
| `--field PART` | Gibt zusammen mit `--task` einen einzigen Text aus und sonst nichts, für eine Datei oder ein anderes Programm: `question`, `expected`, `answer` oder in einem Vergleich `before` |
| `--skills` | Zeigt statt der Antworten den Score jeder Fähigkeit |
| `--method NAME` | Zählt nur Bewertungen der Art `deterministic`, `ai` oder `human` |

`deterministic` steht für die automatischen Regeln, `ai` für ein Judge-Modell und `human` für eine Person. Siehe [Bewertung](#grading). Eine Antwort ohne eine solche Bewertung zählt dann als nicht bewertet.

Wenn die Fragen Ihres eigenen Benchmarks wechseln, hat jede eine wiederholte und eine neue Variante. Ihre Nummer steht dann für beide. Das Programm bittet Sie deshalb, eine davon anzugeben, etwa `replay-001` oder `fresh-001`.

| Option von `compare` | Standard | Funktion |
| --- | --- | --- |
| `--details` | Aus | Zeigt alles: die Scores und [Tests](#changes-by-task-group) jeder Kategorie, wie jeder Durchlauf verlief, die Einstellungen, die sich unterscheiden, und die Antworten, die gleich geblieben sind |
| `--diff` | Aus | Zeigt Zeile für Zeile, wie sich die beiden Antworten auf eine Frage unterscheiden |
| `--fresh` | Aus | Zeigt auch die Antworten des neueren Snapshots auf die neuen Fragen. Zu ihnen gibt es keine frühere Antwort. |
| `--threshold N` | 0.05 | Die kleinste Änderung, die für Sie wichtig wäre, 0 bis 1. Der Wert 0.05 entspricht 5 Prozentpunkten. |
| `--fail-on-regression` | Aus | Endet mit dem Exit-Code 1, wenn der Score irgendeiner wiederholten Frage gesunken ist, wenn keine verglichen werden kann oder wenn beide Snapshots dieselben Antworten enthalten |

`--fail-on-regression` ist für Skripte. Die Option reagiert schon auf eine einzige verlorene Antwort, und die kann allein durch Zufall entstehen. Ein Beweis, dass sich das Modell geändert hat, ist das nicht. Siehe [Aussagekraft des Vergleichs](#interpreting-score-changes). Ohne diese Option endet auch ein schlechtes Ergebnis mit 0.

`find` zeigt die Antworten, die alle Wörter enthalten, in Groß- oder Kleinbuchstaben und mit oder ohne Akzente. Der Befehl sucht auch in der Frage und ihrem Namen, und ein Teil eines längeren Worts genügt. Mit `--baseline SNAPSHOT` sucht er auch in den Antworten eines früheren Snapshots, und `--limit N` ändert, wie viele er zeigt. Standard sind 50.

`verify` nimmt einen oder mehrere Snapshots an. Der Befehl gibt für jeden eine Zeile mit **Verified** aus oder nennt, was nicht stimmt. Wer die Datei geschrieben hat, kann er nicht feststellen.

`inspect` und `compare` lesen auch die Beispiele der ersten Version, also die Dateien von `modelshot demo --legacy`. Lassen Sie bei diesen alle Optionen weg, außer `--failures` und bei `compare` auch `--fail-on-regression`.

Bei der Meldung **incompatible runs** (nicht vergleichbare Durchläufe) siehe [Snapshots lassen sich nicht vergleichen](#two-snapshots-cannot-be-compared).

### Befehle zum Bewerten und Beurteilen

Diese Befehle bewerten Antworten oder wiederholen eine Bewertung. Das Ergebnis wird als neuer Snapshot gespeichert, und das Original bleibt unverändert.

- `regrade` wendet die automatischen Regeln erneut auf die gespeicherten Antworten an. Der Befehl speichert eine neue Datei, wenn sich eine Bewertung geändert hat, oder mit `--out` in jedem Fall. Siehe [Offline neu bewerten](#regrade-offline).
- `review` fügt die Beurteilung einer Person hinzu. Siehe [Antwort beurteilen](#review-an-answer).
- `judge` sendet eine Freitextantwort zur Beurteilung an ein zweites Modell. Siehe [KI-Beurteilung](#ai-judge).

`review` arbeitet in drei Schritten. Der Befehl listet die Antworten auf, die auf eine Person warten, zeigt eine davon mit ihren Kriterien und speichert Ihre Urteile:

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

Ein Urteil besteht aus `pass` (erfüllt) oder `fail` (nicht erfüllt), einem Doppelpunkt und der Begründung, die bis zu 2.048 Byte haben kann, etwa 2.000 Zeichen. Eine Freitextantwort braucht eines für jedes Kriterium, in derselben Reihenfolge. Jede andere Antwort braucht insgesamt ein Urteil, das Vorrang vor der automatischen Bewertung hat. Die Antwort muss vollständig sein.

| Option | Standard | Funktion |
| --- | --- | --- |
| `--task ID` | Pflichtangabe für `judge` | Die Frage, die Sie lesen oder beurteilen, für `review` und `judge`. Sie nimmt dieselben Angaben an wie bei `inspect`. |
| `--attempt N` | 1 | Welcher Versuch, für `review` und `judge` |
| `--reviewer NAME` | Pflichtangabe für ein Urteil | Wer beurteilt, für `review`. Der Name wird im Snapshot gespeichert. |
| `--mark MARK` | Keins | Ein Urteil, für `review`. Wiederholen Sie die Option für jedes Kriterium. |
| `--verdict FILE` | Keine | Stattdessen die Urteile in einer Datei, bis zu 64 KiB, oder `-` für die Standardeingabe |
| `--offline` | Immer ein | Für `regrade`. Die Option hat keine Wirkung, weil `regrade` nie etwas sendet. |
| `--out FILE` | Ordner `snapshots` | Wohin der neue Snapshot gespeichert wird |

Eine Datei für `--verdict` sieht so aus:

```json
{
  "marks": [
    { "pass": true, "evidence": "Explains R1 correctly." },
    { "pass": true, "evidence": "Explains the hold under R2." },
    { "pass": false, "evidence": "Leaves out the limit in R3." }
  ]
}
```

`judge` nimmt nur eine vollständige Freitextantwort an. Der Befehl versteht auch die [Optionen für das Modell](#capture-and-repeat-commands), von `--provider` bis `--key-from`. Geben Sie das Judge-Modell mit `--provider` und `--model` an oder mit `--saved-model`. Eine Simulation kann nicht beurteilen. Ein Cloud-Anbieter braucht `--allow-remote` und seinen Schlüssel. Mit `--dry-run` zeigt der Befehl, was gesendet würde und was noch fehlt, und sendet nichts.

> Ein Judge-Modell erhält die Frage, die Bewertungsregeln, die erwartete Antwort und die Antwort. Jede Anfrage an einen Cloud-Anbieter kann Geld kosten.

Ist die Antwort des Judge-Modells kein brauchbares Urteil, behält der neue Snapshot diese Antwort und die frühere Bewertung, und der Befehl endet mit dem Exit-Code 1.

### Befehle für Export und Verlauf

Exportieren Sie Berichte, erstellen Sie ein Bild für einen Beitrag, listen Sie die gespeicherten Snapshots auf und stellen Sie die Antworten eines unterbrochenen Durchlaufs wieder her.

```sh
modelshot history --last 5
modelshot trend
modelshot export latest --baseline baseline --out report.html
modelshot share latest --baseline baseline --copy
```

| Option von `export` | Standard | Funktion |
| --- | --- | --- |
| `--baseline SNAPSHOT` | Keiner | Fügt einen Vergleich mit diesem früheren Snapshot hinzu |
| `--format NAME` | Aus dem Namen der Datei, sonst `html` | `html` zum Lesen in einem Browser, `json` für andere Programme |
| `--redact` | Aus | Lässt Fragen, Antworten, Namen und Einstellungen weg |
| `--with-history` | Aus | Fügt die Scores früherer vergleichbarer Snapshots aus Ihrer Liste hinzu. Nicht zusammen mit `--redact` oder `--method`. |
| `--method NAME` | Neueste gültige Bewertung | Verwendet nur Bewertungen der Art `deterministic`, `ai` oder `human`. Bei `ai` und `human` lässt der Bericht die Antworten weg, die keine solche Bewertung haben. Ein Vergleich führt eine Antwort trotzdem auf, wenn sie nur in einem der beiden Durchläufe eine hat. |
| `--out FILE` | Siehe unten | Der neue Bericht oder ein Ordner dafür. Ein Name ohne `.html` oder `.json` erhält die Endung. |

Ohne `--out` kommt der Bericht eines Snapshots, den Sie mit seiner Datei angegeben haben, neben diese Datei. Jeder andere kommt in den Ordner `exports` Ihres Datenordners.

> Ein Bericht mit allen Inhalten enthält alle Fragen und Antworten. Lesen Sie [Private Daten](#private-information), bevor Sie einen weitergeben.

`--with-history` braucht mindestens zwei vollständige Durchläufe mit demselben Modell und denselben Fragen in Ihrem Ordner `snapshots`, diesen eingeschlossen. Sonst wird der Bericht ohne das Diagramm des Verlaufs gespeichert, und eine Meldung weist darauf hin.

`share` erstellt [ein Bild eines Ergebnisses](#share-an-image) für einen Beitrag. Es enthält weder Frage noch Antwort.

| Option von `share` | Standard | Funktion |
| --- | --- | --- |
| `--baseline SNAPSHOT` | Keiner | Zeigt die Änderung gegenüber diesem früheren Snapshot |
| `--copy` | Aus | Kopiert das Bild, bereit zum Einfügen |
| `--text` | Aus | Gibt dasselbe Ergebnis in Worten aus |
| `--dark` | Aus | Zeichnet das Bild auf dunklem Hintergrund |
| `--benchmark-name WHEN` | `show` für das Beispiel und für Benchmarks aus dem Marketplace, sonst `hide` | `show` nimmt den Namen eines Benchmarks aus einer Datei in das Bild auf, `hide` lässt ihn weg |
| `--out FILE` | Siehe unten | Die neue PNG-Datei oder ein Ordner dafür |

Ohne `--out`, `--copy` und `--text` wird das Bild am selben Ort gespeichert wie ein Bericht. Unter Linux bleibt ein kopiertes Bild verfügbar, bis Sie etwas anderes kopieren, auch nachdem der Befehl beendet ist. Ohne Desktop gibt es keine Zwischenablage, und eine Meldung weist darauf hin. Speichern Sie das Bild dort in einer Datei.

| Option von `history` | Standard | Funktion |
| --- | --- | --- |
| `--search WORDS` | Alle | Listet die Snapshots auf, deren Modell, Anbieter, Benchmark, Art und Datum alle diese Wörter enthalten |
| `--model NAME` | Alle Modelle | Listet nur die Snapshots eines Modells auf. Schreiben Sie den genauen Namen. |
| `--since TIME` | Alle | Listet auf, was seitdem gespeichert wurde: ein Alter wie `7d` oder ein Datum wie `2026-12-01` |
| `--last N` | Alle | Listet nur so viele der neuesten auf |
| `--json` | Aus | Gibt die Liste für andere Programme aus, mit der ganzen ID und dem Pfad jedes Snapshots |
| `--threshold N` | 0.05 | Um wie viel der Score für wiederholte Fragen steigen oder sinken muss, damit das als Änderung gilt, 0 bis 1 |
| `--rebuild` | Aus | [Baut den Index](#rebuild-index) zuerst neu auf |

Die Liste zeigt die Snapshots in Ihrem Ordner `snapshots`, die ältesten zuerst. Jeder hat eine Zeile mit dem Anfang seiner ID, der Zeit, den Scores und dem Modell. `inspect` und `--json` zeigen den Pfad einer Datei. Ein Snapshot, den Sie mit `--out` an einem anderen Ort gespeichert haben, fehlt in der Liste. Dateien, die nicht gelesen werden können, Kopien und unterbrochene Durchläufe haben eigene Zeilen.

`trend` verfolgt die Durchläufe mit demselben Modell, denselben Einstellungen und denselben Fragen und zeigt, wie sich der Score von einem zum nächsten geändert hat. Ohne Angabe nimmt der Befehl den neuesten vollständigen Durchlauf. Er hat die Optionen `--threshold` und `--json`. Warum sich ein Score geändert hat, erklärt er nicht. Ab drei Durchläufen stehen unter der Liste drei Zahlen in Prozentpunkten:

- **change per run** (Änderung pro Durchlauf) ist, wie stark sich der Score im Durchschnitt von einem Durchlauf zum nächsten ändert, wenn man alle Durchläufe als eine gerade Linie betrachtet.
- **largest step** (größter Schritt) ist die größte Änderung zwischen zwei aufeinanderfolgenden Durchläufen.
- **largest fall from an earlier high** (größter Rückgang) ist der größte Abstand, um den ein Score unter dem besten davor lag.

Die letzten Wörter vergleichen diese Zahlen mit `--threshold`, in dieser Reihenfolge. **abrupt change** heißt, dass der größte Schritt den Wert erreicht. **gradual change** heißt, dass kein einzelner Schritt ihn erreicht, wohl aber die Änderung pro Durchlauf, vom ersten bis zum letzten Durchlauf zusammengezählt. **fall from an earlier high** heißt, dass nur der größte Rückgang ihn erreicht. Sonst steht dort **below threshold** (unter dem Schwellenwert).

`recover` speichert die Antworten eines unterbrochenen Durchlaufs. Wenn das Programm oder der Computer während eines Durchlaufs mit einem echten Modell ausfällt, bleibt eine Datei zurück, die auf `.pending` endet, im Ordner `snapshots` oder neben der Datei, die Sie mit `--out` angegeben haben. `modelshot recover` listet die in Ihrem Ordner auf. Mit dem Namen einer Datei oder mit dem Namen, den Sie `--out` gegeben haben, macht der Befehl einen Snapshot daraus:

```sh
modelshot recover capture-1700000000000-4242.pending
```

Es wird nichts erneut gesendet. Der neue Snapshot ist unvollständig. Die erste Frage ohne Antwort ist **Unterbrochen**, die übrigen sind **Abgebrochen**. Eine `.pending`-Datei aus Ihrem Ordner `snapshots` kommt in den Ordner `recovered`. Mit `--keep` oder `--out` bleibt sie, wo sie ist, und `modelshot recover` listet sie weiter auf. Liegt sie neben einer Datei, die Sie mit `--out` angegeben haben, bleibt sie dort. Löschen Sie sie, nachdem Sie ihre Antworten gespeichert haben, denn vorher kann kein Durchlauf diesen Namen verwenden. `--out FILE` legt fest, wohin der Snapshot gespeichert wird. Die Anfrage, die am Ende noch offen war, kann trotzdem in Rechnung gestellt werden. Eine beschädigte Datei steht mit dem Grund und ohne Befehl in der Liste. Siehe [Unterbrochene, beschädigte und doppelte Dateien](#interrupted-damaged-and-duplicate-files).

### Befehle für Benchmarks

Erstellen Sie Benchmarks in einem Texteditor, probieren Sie Antworten aus und verwalten Sie die Benchmarks in Ihrer Bibliothek. Diese Befehle senden keine Anfragen.

```sh
modelshot benchmark new --example --out quiz.json
modelshot benchmark check quiz.json
modelshot benchmark try quiz.json --question 1 --answer 85
modelshot benchmark save quiz.json
modelshot snapshot --model mock:perfect --pack Everyday-questions
```

`new` schreibt eine Fragendatei, also eine `.json`-Datei mit Ihren Fragen. Öffnen, ändern und speichern Sie sie in einem beliebigen Texteditor. `check` nennt alles, was fehlt. `try` zeigt, ob eine Antwort als richtig zählen würde und warum. `save` macht aus der Fragendatei einen fertigen Benchmark in Ihrer Bibliothek.

| Befehl | Funktion |
| --- | --- |
| `list` | Zeigt die mitgelieferten Umfänge, das öffentliche Beispiel und [Ihre Bibliothek](#your-library) |
| `show NAME` | Beschreibt einen Benchmark. `--questions` gibt alle seine Fragen aus. |
| `new` | Beginnt einen Benchmark, leer, aus dem Beispiel oder aus einer Tabelle |
| `edit NAME` | Erstellt eine neue Version eines Benchmarks. Die frühere bleibt. |
| `check FILE` | Listet alles auf, was in einer Fragendatei, einem Benchmark oder einer Tabelle fehlt oder nicht stimmt |
| `try FILE` | Probiert eine Antwort auf eine Frage aus |
| `save SHEET` | Speichert eine Fragendatei in Ihrer Bibliothek |
| `add FILE` | [Fügt einen fertigen Benchmark hinzu](#import-a-benchmark), den Ihnen jemand gesendet hat |
| `export NAME --out FILE` | [Schreibt eine Kopie zum Weitergeben](#export-a-benchmark) |

`NAME` ist der Name in Ihrer Bibliothek, ein Name mit seiner Version wie `Quiz@2`, das Wort `example` oder eine Datei. Ohne Version ist die neueste gemeint. Haben zwei verschiedene Benchmarks denselben Namen und dieselbe Version, steht der Name für keinen von beiden. Geben Sie dann den Pfad der Datei an, den `list` zeigt.

**Benchmark lesen**

`list` hat `--search WORDS` und `--json`. `show` hat diese Optionen:

| Option von `show` | Funktion |
| --- | --- |
| `--questions` | Gibt jede Frage mit ihrer Antwort aus |
| `--question N` | Gibt eine Frage aus, nach ihrer ID oder ihrer Nummer |
| `--version-of-question N` | Nur diese Variante einer Frage, die mehrere hat |
| `--field PART` | Gibt einen Text der Frage aus und sonst nichts: `question`, `answer` oder `explanation` |
| `--hide-answers` | Lässt Antworten, Erklärungen und Kriterien weg |
| `--seed N` | Welche Fragen eines mitgelieferten Umfangs gezeigt werden |

**Benchmark schreiben**

`new` kann die Fragen aus einer Tabelle lesen, die ein Tabellenprogramm als CSV oder TSV gespeichert hat. Die erste Spalte ist die Frage, die zweite die Antwort, und eine dritte kann die Antwort erklären:

```sh
modelshot benchmark new --from questions.csv --out my-quiz.json
```

| Option von `new` und `edit` | Funktion |
| --- | --- |
| `--out SHEET` | Schreibt eine Fragendatei, die Sie ändern können. Ohne die Option kommt der Benchmark sofort in Ihre Bibliothek. Dafür braucht er Fragen. |
| `--from FILE` | Nimmt Fragen aus einer Tabelle. `-` liest sie von der Standardeingabe. |
| `--name TEXT` | Der Name des Benchmarks |
| `--rotating` | Gibt jeder Frage [mehrere Varianten](#question-versions) |
| `--no-finish` | Lässt die Zeile weg, die das Modell auffordert, mit „The answer is: X“ zu enden. In `edit` gehört die Option zu `--from` und gilt für diese Fragen. Für die anderen ändern Sie `ask_to_finish` in der Fragendatei. |
| `--example` | Für `new`. Beginnt mit drei fertigen Fragen. |
| `--rule RULE` | Für `new`. [Die Bewertungsart](#grading-method): `short`, `exact`, `json` oder `written` |
| `--dry-run` | Für `new`. Zeigt, was erstellt würde, und schreibt nichts. |
| `--only LIST` | Für `edit`. Behält einige Fragen, etwa `1-10,15`. IDs funktionieren auch. |
| `--fixed` | Für `edit`. Behält nur die erste Variante jeder Frage. |

In `new` und `save` nimmt `--next-version` die nächste freie Version, wenn es die angegebene in Ihrer Bibliothek schon gibt. Hat sich seit der neuesten Version nichts geändert, wird nichts gespeichert. Bei `add` fügt `--keep-both` einen Benchmark hinzu, obwohl ein anderer denselben Namen und dieselbe Version hat. Von da an lassen sich die beiden nur über den Pfad der Datei unterscheiden, und der Befehl nennt beide Pfade. Fügen Sie eine höhere Version hinzu, führt der Name allein zu dieser, und der Befehl nennt den Weg zur früheren.

Ein Benchmark, der wie ein mitgelieferter Umfang `quick`, `standard` oder `thorough` heißt, braucht auch seine Version, etwa `quick@1`.

`try` braucht `--question N` und die Antwort: `--answer TEXT` oder für eine lange `--answer-file FILE`. Bei einer Frage mit mehreren Varianten geben Sie auch `--version-of-question N` an.

Eine Fragendatei erklärt sich in ihren ersten Zeilen selbst. Sie hat die Felder `name`, `version`, `author`, `source` und `license` für den ganzen Benchmark und eine Liste von Fragen. Jede Frage braucht `question` und `answer`. Die Felder `rule`, `ask_to_finish`, `explanation`, `topic`, `skill`, `level` und `id` können Sie weglassen.

### Befehle für den Marketplace

Diese Befehle finden Benchmarks, die andere teilen, laden sie herunter oder erstellen eine eigene geteilte Liste. Drei davon lesen eine Liste, und drei arbeiten nur mit Dateien auf Ihrem Computer.

```sh
modelshot marketplace list --search sql
modelshot marketplace show read-sql
modelshot marketplace get read-sql
```

- `list` zeigt die angebotenen Benchmarks, jeden mit Kurzname, Version, Titel, Zusammenfassung, Autor, Datum, Anzahl der Fragen, Sprache und Lizenz. In einem Marketplace mit Konten zeigt der Befehl auch den GitHub-Namen der Person, die den Benchmark veröffentlicht hat, die Bewertung und die Downloads und zeichnet die letzten 30 Tage als Reihe von Blöcken. Alle Reihen haben dieselbe Skala, die unter der Liste steht.
- `show NAME` beschreibt einen Benchmark, mit seinem Autor, seinen Versionen, den getesteten Fähigkeiten und seiner ersten Frage. Die Downloads der letzten 30 Tage zeichnet der Befehl als Reihe von Blöcken mit einer eigenen Skala. Ein Strich ist ein Tag ohne Download, ein Punkt ein Tag vor der Veröffentlichung. Er nennt einen früheren Autor oder frühere Bedingungen, wenn die Datei sie enthält.
- `get NAME` lädt einen Benchmark herunter, prüft ihn und fügt ihn [Ihrer Bibliothek](#your-library) hinzu, wo ihn auch die App findet. Ein zweites Mal ändert nichts.

`NAME` kann eine Version haben, etwa `read-sql@1`. Ohne sie erhalten Sie die neueste.

> Diese drei lesen die Liste jedes Mal von `api.modelshot.dev`, außer wenn Sie bei `list` oder `show` die Option `--offline` hinzufügen. Der Server sieht Ihre Netzwerkadresse wie jede Website. Die Befehle senden keinen Schlüssel, keinen Snapshot und keinen Benchmark, und sie kosten nichts.

| Option | Standard | Funktion |
| --- | --- | --- |
| `--search WORDS` | Alle | Für `list`. Zeigt nur die Benchmarks, deren Beschreibung jedes Wort enthält. |
| `--language NAME` | Alle | Für `list`. Zeigt nur eine Sprache, nach ihrem Code oder ihrem englischen Namen, etwa `es` oder `Spanish`. |
| `--topic NAME` | Alle | Für `list`. Zeigt nur ein Thema. Wiederholen Sie die Option für mehrere auf einmal. |
| `--topics` | Aus | Für `list`. Zeigt die Sprachen und Themen mit der Anzahl der Benchmarks. |
| `--sort ORDER` | `newest` | Für `list`. Die Reihenfolge: `newest` (die neuesten), `recent-downloads` (die meistgeladenen der letzten 30 Tage), `downloads` (die insgesamt meistgeladenen) oder `rating` (die am besten bewerteten, die mit weniger als 5 Bewertungen am Ende). Alle außer `newest` brauchen einen Marketplace mit Konten. |
| `--json` | Aus | Für `list`. Gibt die Liste für andere Programme aus. |
| `--version V` | Die neueste | Für `show` und `get`. Wählt eine frühere Version, wie `NAME@V`. |
| `--questions` | Aus | Für `show`. Lädt den Benchmark herunter, gibt die Herkunftsangaben der Datei und jede Frage mit ihrer erwarteten Antwort aus und speichert nichts. |
| `--offline` | Aus | Für `list` und `show`. Liest die Kopie der letzten Liste und nimmt mit niemandem Verbindung auf. |
| `--out FILE` | Ihre Bibliothek | Für `get`. Schreibt eine neue Datei, statt den Benchmark der Bibliothek hinzuzufügen. |
| `--keep-both` | Aus | Für `get`. Fügt ihn hinzu, obwohl Ihre Bibliothek einen anderen Benchmark mit diesem Namen und dieser Version hat. Die beiden lassen sich dann nur über den Pfad der Datei unterscheiden. |
| `--from PLACE` | Der Marketplace von Modelshot | Für alle drei. Liest einen anderen Marketplace, eine `https`-Adresse oder einen Ordner. Die Option hat Vorrang vor der Variablen `MODELSHOT_MARKETPLACE`. |

Probieren Sie einen Benchmark mit einer Simulation aus, bevor Sie ein echtes Modell testen:

```sh
modelshot snapshot --model mock:perfect --pack read-sql
```

**Eigene Liste**

Ein Marketplace ist ein Ordner, der die Datei `index.json` und einen Ordner `listings` mit einer Datei für jeden Benchmark enthält. Er kann auf einem gemeinsamen Laufwerk oder auf einem Webserver mit einer `https`-Adresse liegen. Diese Befehle füllen ihn und senden nichts. Hier ist `my-quiz` ein Benchmark aus Ihrer Bibliothek:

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

`prepare` nimmt einen Benchmark, fügt die Beschreibung hinzu und schreibt eine neue Datei. Der Benchmark bleibt, wie er ist.

| Option von `prepare` | Standard | Bedeutung |
| --- | --- | --- |
| `--title TEXT` | Pflichtangabe | Der Titel in der Liste, 3 bis 80 Zeichen |
| `--summary TEXT` | Pflichtangabe | Was der Benchmark testet, 20 bis 280 Zeichen |
| `--author NAME` | Aus dem Benchmark | Der Name, den alle sehen, 2 bis 200 Zeichen |
| `--topics LIST` | Pflichtangabe | Ein bis fünf Themen mit Kommas dazwischen, jedes mit 2 bis 24 Buchstaben, Ziffern oder Bindestrichen. Aus Großbuchstaben und Buchstaben mit Akzent werden einfache Buchstaben und aus Leerzeichen Bindestriche. |
| `--language CODE` | `en` | Die Sprache der Fragen, ein Code aus zwei oder drei Kleinbuchstaben. `mul` steht für mehrere Sprachen. |
| `--name NAME` | Der im Benchmark | Ein anderer Kurzname |
| `--version V` | Die im Benchmark | Eine andere Version |
| `--own-work` | Aus | Lässt einen früheren Autor weg, den der Benchmark nennt, weil Sie das selbst waren |
| `--terms NAME` | Aus dem Benchmark, sonst `CC-BY-4.0` | Die [Lizenz](#share-your-own-benchmark): `CC-BY-4.0`, `CC0-1.0`, `CC-BY-SA-4.0`, `MIT` oder `Apache-2.0`. Hat der Benchmark andere Bedingungen, bleiben sie in der Datei und in der Liste, außer `Private` und `Check original terms`. |
| `--out FILE` | Pflichtangabe ohne `--dry-run` | Name der neuen Datei |
| `--dry-run` | Aus | Prüft alles und schreibt nichts |

`prepare` lehnt Text ab, der wie ein API-Schlüssel aussieht. Eine Zeile, die mit **Check before you share it** (vor dem Teilen prüfen) beginnt, weist auf eine E-Mail-Adresse oder einen Ordner eines persönlichen Computers hin, mit der Nummer der Frage. Sie weist auch auf einen Autor und auf Bedingungen hin, die der Benchmark schon hatte. Frühere Bedingungen gelten weiter. Teilen Sie ihn also nur, wenn sie das erlauben. Die Datei wird trotzdem gespeichert. Stimmt etwas nicht, korrigieren Sie den Benchmark und bereiten Sie ihn unter einem neuen Namen erneut vor.

`accept FILE` prüft die vorbereitete Datei erneut, kopiert sie in den Ordner und aktualisiert die Liste. `index` schreibt die Liste neu aus den Dateien, zum Beispiel, nachdem Sie eine davon gelöscht haben.

| Option | Standard | Funktion |
| --- | --- | --- |
| `--catalog FOLDER` | Pflichtangabe | Der Ordner des Marketplace, für `accept` und `index`. Es muss ihn schon geben. |
| `--check` | Aus | Für `index`. Ändert nichts und endet mit dem Exit-Code 1, wenn eine Datei oder die Liste nicht in Ordnung ist. |

Beide Befehle halten diese Regeln ein:

- Eine veröffentlichte Version ändert sich nie. Geben Sie einem korrigierten Benchmark im [Editor](#version-and-credits) eine neue Version.
- Ein Kurzname gehört seinem ersten Autor.
- Zwei Benchmarks mit verschiedenen Kurznamen können nicht denselben Titel haben und auch nicht dieselben Fragen und Antworten in derselben Reihenfolge.

> Eine veröffentlichte Datei enthält jede Frage und jede erwartete Antwort. Entfernen Sie sie aus dem Ordner, bleiben die Kopien bestehen, die andere schon haben.

### Befehle für das Marketplace-Konto

Diese Befehle bieten im Terminal, was die Marketplace-Seiten mit einem Konto bieten. Sie verwenden dieselbe Anmeldung wie die App, deshalb genügt es, wenn Sie sich einmal anmelden.

```sh
modelshot marketplace login
modelshot marketplace prepare my-quiz \
    --title "Dates and calendars" \
    --summary "Counts days, finds weekdays and compares time zones." \
    --author "Your name" --topics "dates, planning" --out dates.json
modelshot marketplace publish dates.json
```

Der letzte Befehl veröffentlicht noch nichts. Er nennt, wo die Nutzungsbedingungen stehen und welches Datum sie haben. Wiederholen Sie ihn mit diesem Datum, wie in `--accept-terms 2026-12-22`, um sie anzunehmen und um zu bestätigen, dass Sie die Datei teilen dürfen.

| Befehl | Funktion |
| --- | --- |
| `login` | Zeigt einen Code zum [Anmelden](#sign-in-to-a-marketplace) und wartet |
| `logout` | Meldet Sie hier ab oder mit `--everywhere` auf allen Ihren Computern |
| `account` | Zeigt Ihre Benchmarks, Bewertungen und Meldungen in [Ihrem Konto](#marketplace-account) |
| `publish FILE` | [Veröffentlicht](#publish-a-benchmark) eine Datei, die `prepare` geschrieben hat |
| `withdraw NAME VERSION` | Zieht eine Version zurück, mit `--yes` |
| `ratings NAME` | Zeigt, wie oft jede Sternezahl vergeben wurde, und die letzten Bewertungen mit ihren Kommentaren |
| `rate NAME` | [Bewertet](#rate-a-shared-benchmark) ihn mit `--stars N` und einem Kommentar in `--text`. Ohne `--text` bleibt ein früherer Kommentar, und `--text ""` löscht ihn. |
| `unrate NAME` | Löscht Ihre Bewertung. Hat die Moderation sie ausgeblendet, wird nur der Text gelöscht. |
| `report NAME` | [Meldet](#report-a-shared-benchmark) ein Problem mit `--reason` und `--detail` |
| `unreport NUMBER` | Löscht Ihre Meldung. `account` zeigt ihre Nummer. |
| `delete-account` | Löscht das Konto und was es veröffentlicht hat, mit `--yes` |
| `moderate` | Die Arbeit der [Moderation](#moderation-page) |

| Option | Funktion |
| --- | --- |
| `--accept-terms DATE` | Nimmt in `publish` die Nutzungsbedingungen mit diesem Datum an |
| `--accept-remarks` | Veröffentlicht mit den E-Mail-Adressen oder persönlichen Pfaden, die gefunden wurden. Ein Schlüssel verhindert es immer. |
| `--version VERSION` | Meldet diese Version oder blendet sie aus. Ohne die Option betrifft eine Meldung die neueste. |
| `--reason NAME` | `wrong`, `copied`, `private`, `harmful` oder `other` |
| `--detail TEXT` | Was die Moderation wissen sollte, mindestens 10 Zeichen |
| `--nameless` | Lässt Ihren GitHub-Namen in der Meldung weg |
| `--yes` | Bestätigt `withdraw`, `delete-account` und `moderate close-account`. Ohne die Option zeigen sie nur, was geschehen würde. |
| `--from ADDRESS` | Verwendet einen anderen Marketplace, über seine `https`-Adresse. Die Befehle, die eine Meldung vorschlägt, enthalten sie dann auch. |

Die Moderation beginnt mit `moderate list`. `moderate read NAME VERSION` gibt die Herkunftsangaben der Datei und jede Frage aus und am Ende den Befehl, der genau diese Datei freigibt, mit ihrem `--sha256`. `moderate hide NAME` braucht `--version` oder `--every-version` und den Grund in `--note`. Der Befehl schließt auch die offenen Meldungen zu dem, was er ausblendet. `moderate ratings NAME` zeigt die Nummer jedes Kontos, die `moderate hide-rating NAME` in `--account` erwartet. Das Ausblenden kann Modelshot nicht rückgängig machen, und keiner der beiden Befehle fragt nach. `moderate close-reports NAME VERSION` schließt die Meldungen bis zu der Nummer in `--report`. `moderate close-account NUMBER` braucht `--yes`.

> Erscheint **The answer did not arrive, so this may have been done.**, ist die Verbindung abgebrochen, nachdem Ihre Anfrage gesendet war. Sie wurde also möglicherweise trotzdem ausgeführt. Sehen Sie mit `account` nach, bevor Sie den Befehl wiederholen. Melden Sie sich nach `delete-account` nicht an, um nachzusehen, denn damit würde ein neues Konto entstehen.

### Befehle für Schlüssel und Modelle

Speichern Sie API-Schlüssel, listen Sie die Modelle eines Anbieters auf und speichern Sie Modelle und Profile unter einem Namen.

**Welchen Schlüssel ein Durchlauf verwendet**

Ohne Option nimmt ein Durchlauf den Schlüssel aus der Umgebungsvariablen des Anbieters. Gibt es keine, nimmt er den Schlüssel, den Sie hier oder in der App gespeichert haben. Die Variablen heißen `OPENAI_API_KEY`, `ANTHROPIC_API_KEY`, `GEMINI_API_KEY` und `OPENROUTER_API_KEY`.

> Ein gespeicherter Schlüssel ist keine Erlaubnis. Ein Durchlauf mit einem Cloud-Anbieter braucht jedes Mal `--allow-remote`.

| Wert von `--key-from` | Woher der Schlüssel kommt |
| --- | --- |
| `auto` | Aus der Variablen, sonst der gespeicherte Schlüssel |
| `env` | Nur aus der Variablen |
| `saved` | Nur der gespeicherte Schlüssel |
| `ask` | Sie geben ihn ein. Er wird weder angezeigt noch gespeichert. |
| `stdin` | Aus einer Zeile der Standardeingabe |

**Schlüssel speichern**

`key` bewahrt einen Schlüssel im Passwortspeicher Ihres Systems auf, am selben Ort, den [die App verwendet](#remember-a-key). Das funktioniert unter Windows und unter Linux mit GNOME Keyring. Unter macOS wird nichts gespeichert. Verwenden Sie dort die Variable oder `--key-from ask`.

| Befehl | Funktion |
| --- | --- |
| `key list` | Zeigt für jeden Anbieter, welchen Schlüssel ein Durchlauf verwenden würde. Der Befehl öffnet nichts und nimmt mit niemandem Verbindung auf. |
| `key save PROVIDER` | Fragt nach dem Schlüssel, zeigt ihn nicht an und speichert ihn. `--stdin` liest ihn von der Standardeingabe, und `--from-env` nimmt den aus der Variablen. |
| `key check PROVIDER` | Fragt den Anbieter, ob er den Schlüssel akzeptiert. Es wird keine Frage eines Benchmarks gesendet. |
| `key unlock` | Öffnet den Passwortspeicher, wenn Ihr System ihn gesperrt hatte |
| `key forget PROVIDER` | Löscht den gespeicherten Schlüssel. Der Speicher hat einen für jeden Anbieter, deshalb gilt das auch für Ihre anderen Datenordner. Der Schlüssel selbst funktioniert weiter, bis Sie ihn beim Anbieter löschen. |

**Modelle eines Anbieters**

```sh
modelshot models --provider ollama
```

`models` gibt die [Liste](#model-list) aus, die der Anbieter liefert. `--search WORDS` zeigt nur die passenden Einträge, `--model ID` zeigt, ob eines in der Liste steht, und `--json` gibt sie für andere Programme aus. `key check` und `models` nehmen mit einem Cloud-Anbieter nur mit `--allow-remote` Verbindung auf. Sie senden den Schlüssel und keine Frage.

**Gespeicherte Modelle**

```sh
modelshot saved model add ollama llama3.2 --name home
modelshot snapshot --saved-model home
```

`saved model` hat `list`, `add`, `edit` und `delete`. Damit ändern Sie auch die [gespeicherten Modelle](#saved-models) der App.

| Option | Funktion |
| --- | --- |
| `--name NAME` | Für `add` und `edit`. Ein eigener Alias. |
| `--endpoint URL` | Für `add` und `edit`. Die Adresse eines Servers auf diesem Computer. |
| `--from SNAPSHOT` | Für `add`. Speichert das Modell eines Snapshots. |
| `--id ID` | Für `edit`. Eine andere Modell-ID. |
| `--unset WORD` | Für `edit`. Entfernt den Alias (`name`) oder die Adresse (`endpoint`). |
| `--provider NAME` | Für `list`. Nur die Modelle dieses Anbieters. |
| `--json` | Für `list`. Gibt sie für andere Programme aus. |

**Einstellungsprofile**

```sh
modelshot saved profile add careful --temperature 0 --retries 2
modelshot snapshot --saved-profile careful --dry-run \
    --provider ollama --model llama3.2
```

`saved profile` hat `list`, `show`, `add`, `edit`, `copy` und `delete`. `add` und `edit` nehmen die Optionen für die Einstellungen eines [Snapshots](#capture-and-repeat-commands) an, von `--system` bis `--max-requests`. `edit` nimmt auch `--name` für einen neuen Namen an und `--unset` für eine Einstellung, die zum Standard zurückkehrt. `add` kann mit `--from SNAPSHOT` von einem Snapshot ausgehen, und `--with-system-prompt` übernimmt auch dessen System-Prompt. `show` zeigt mit `--provider` und `--model` oder mit `--saved-model`, was ein Durchlauf von diesem Modell verlangen würde.

Meldet Modelshot, dass `saved.json` nicht gelesen werden kann, legt `modelshot saved reset` die Datei beiseite und beginnt eine leere Liste.

### Befehle für die Studienplanung

Diese Befehle prüfen, ob sich die Schwierigkeitsstufen wie vorgesehen verhalten, schätzen die nötige Anzahl der Fragen und testen die Sandbox für die Codeausführung.

`calibrate` hilft Ihnen zu erkennen, ob Stufe 3 wirklich schwerer ist als Stufe 1. Der Befehl fasst die Scores der neuen Fragen nach Fähigkeit und Stufe zusammen. Geben Sie mehrere Snapshots desselben Modells mit denselben Einstellungen und derselben Anzahl von Versuchen an. Eine Frage, die zweimal vorkommt, zählt einmal.

```sh
modelshot calibrate latest
```

| Option von `calibrate` | Standard | Funktion |
| --- | --- | --- |
| `--method NAME` | `deterministic` | Welche Bewertungen verwendet werden: `deterministic`, `ai` oder `human` |
| `--json` | Aus | Gibt den Score jeder Frage für andere Programme aus, ohne ihren Text |

Ein 95-%-Intervall erscheint nur für eine Gruppe mit mindestens 12 bewerteten Fragen, deren Scores nicht alle gleich sind. Sonst steht dort **95% interval unavailable** (95-%-Intervall nicht verfügbar). Wenige Snapshots sagen wenig über die Stufen im Allgemeinen. Ein Benchmark mit festen Fragen hat keine neuen Fragen. Dort gibt es also nichts zusammenzufassen.

`power` hilft Ihnen zu entscheiden, wie viele Fragen Sie brauchen. Der Befehl schätzt, wie oft ein Vergleich eine echte Änderung erkennen würde. Sie geben Ihre Annahmen an:

| Option von `power` | Standard | Funktion |
| --- | --- | --- |
| `--pairs N` | Pflichtangabe | Anzahl der wiederholten Fragen, 1 bis 256 |
| `--discordance N` | Pflichtangabe | Anteil der Fragen, die sich in die eine oder andere Richtung ändern, über 0 und bis 1 |
| `--effect N` | Pflichtangabe | Anteil der verlorenen minus Anteil der gewonnenen, oder umgekehrt. Er kann nicht größer sein als der Anteil der geänderten Fragen. |

```sh
modelshot power --pairs 50 --discordance 0.30 --effect 0.15
```

Hier ändern sich 30 % von 50 Antworten, und eine Richtung liegt um 15 Prozentpunkte vorn. Das Ergebnis ist 40,67 %. Eine Studie dieser Größe würde eine solche Änderung öfter übersehen als finden. Ein negativer Wert ergibt dasselbe wie ein positiver. Die Schätzung geht von einem Versuch pro Frage aus, der richtig oder falsch ist, und von Fragen, die voneinander unabhängig sind.

`sandbox` hat keine Optionen. Der Befehl prüft, ob dieser Computer Rust-Programme, die ein Modell geschrieben hat, in einem isolierten Container ausführen kann. Dafür ist Docker mit Linux-Containern nötig. Er gibt den Namen des nötigen Images aus, also des vorbereiteten Systems im Container. Modelshot lädt es nie von selbst herunter. Fehlt etwas, nennt der Befehl es und endet mit dem Exit-Code 1. Durchläufe ohne `--execute-code` brauchen das nicht. Siehe [Codeausführung](#code-execution).

## Fehlerbehebung

### App startet nicht

Ursachen und Lösungen, wenn kein Fenster erscheint oder sich die App sofort wieder schließt. Gespeicherte Snapshots sind nicht betroffen.

Starten Sie die App in einem Terminal und lesen Sie die letzte Zeile. Sie nennt auf Englisch, was fehlt.

```sh
modelshot-desktop
```

Haben Sie die App als Paket erhalten, öffnen Sie das Terminal in ihrem Ordner. Geben Sie unter Linux `./modelshot-desktop` ein, auf einem Mac `./Modelshot.app/Contents/MacOS/modelshot-desktop`. Die Zeile beginnt mit `Modelshot desktop`. Unter Windows geben Sie in PowerShell `.\modelshot-desktop.exe 2>&1 | ForEach-Object { "$_" }` ein. Ohne den letzten Teil gibt die App dort nichts aus.

| Die Zeile enthält | Lösung |
| --- | --- |
| **A graphical session is required.** | Das Terminal hat keinen Bildschirm, zum Beispiel auf einem entfernten Computer. Starten Sie die App vom Desktop aus, oder verwenden Sie die [Befehlszeile](#command-line-basics). |
| **Missing Linux keyboard libraries.** | Installieren Sie die Pakete unten. |
| **MODELSHOT_HOME must be an absolute path** | Die Variable enthält einen kurzen Pfad wie `work`. Schreiben Sie ihn vollständig, etwa `/home/ana/work`, oder entfernen Sie die Variable. |
| **could not find a user data folder. Set MODELSHOT_HOME** | Das System meldet keinen persönlichen Ordner. Setzen Sie die Variable. Siehe [Datenordner](#data-folder). |
| **cannot save a file in the folder** | Der Datenordner kann nicht erstellt oder gelesen werden. Der Rest der Zeile nennt den Grund, etwa eine fehlende Berechtigung oder einen vollen Datenträger. |
| **Failed to open connection to X server** | Die Variable `DISPLAY` nennt einen Bildschirm, der nicht antwortet. Starten Sie die App in einem Terminal auf Ihrem Desktop. |
| Einen anderen Text mit **winit** oder **glutin** | Der Grafiktreiber oder die Desktop-Sitzung hat ein Problem. Aktualisieren Sie den Treiber. Unter Linux installieren Sie auch die Pakete unten. |

Unter Debian oder Ubuntu:

```sh
sudo apt-get install libx11-6 libxcursor1 libxi6 libxrandr2 \
  libxcb1 libxkbcommon0 libxkbcommon-x11-0 libwayland-client0 \
  libegl1 libgl1 libgl1-mesa-dri
```

Unter Windows braucht die App Direct3D 12. Erscheint dort kein Fenster, aktualisieren Sie Windows und den Grafiktreiber. Ohne Grafikkarte, wie in vielen virtuellen Maschinen, zeichnet der Prozessor das Fenster, und eine Änderung kann erst nach einer Sekunde oder später erscheinen.

Meldet das System, dass das Programm nicht ausgeführt werden kann, ist das Paket möglicherweise für einen anderen Prozessor oder ein anderes System. Nehmen Sie das für Ihres. Die Pakete sind nicht von einem überprüften Herausgeber signiert, deshalb kann Ihr System Sie warnen. Lassen Sie seinen Schutz eingeschaltet, und übergehen Sie nie eine Warnung, dass die App beschädigt oder schädlich ist. Vergleichen Sie das Paket mit seiner Prüfsumme auf der [Seite mit den Versionen](https://github.com/occarjlg6/modelshot/releases), oder kompilieren Sie die App aus dem Quellcode.

Ist der Text zu groß oder zu klein, halten Sie Strg gedrückt und drücken Sie `-` oder `+`. Strg und `0` stellt die Standardgröße wieder her. Siehe [Textgröße](#text-size). Um das ganze Aussehen auf die Anfangswerte zurückzusetzen, verwenden Sie [Standard wiederherstellen](#restore-defaults).

Öffnet sich das Fenster mit einer Meldung, funktioniert die App:

- **Die Vergleichsbasis fehlt oder wurde geändert, daher ist jetzt keine festgelegt. Wählen Sie eine unter „Snapshots“.** Die Datei wurde verschoben, gelöscht oder bearbeitet. Legen Sie eine andere [Vergleichsbasis](#baseline) fest.
- **preferences.json konnte nicht gelesen werden. Modelshot wurde mit den Offline-Standardeinstellungen gestartet.** Siehe [Beschädigte Einstellungen](#damaged-preferences).
- **Modelshot wurde geschlossen, bevor Sie diesen Benchmark gespeichert haben. Hier ist er wieder.** Der Entwurf ist unter **Benchmarks** geöffnet. Speichern oder verwerfen Sie ihn. Auch Text, den Sie aus einer Tabelle eingefügt, aber noch nicht hinzugefügt hatten, ist wieder da. Kann er einen API-Schlüssel enthalten, lässt Modelshot ihn weg und weist darauf hin.
- **konnte nicht geöffnet werden** hinter dem Namen einer Datei, die Sie zusammen mit der App geöffnet haben. Siehe [Datei lässt sich nicht öffnen](#a-file-does-not-open).

### Durchlauf startet nicht

Ursachen und Lösungen, wenn die Schaltfläche für den Durchlauf nicht verfügbar ist oder statt eines Durchlaufs eine Meldung erscheint. Es wurde keine Frage gesendet und nichts in Rechnung gestellt.

Ist die Hauptschaltfläche grau, nennt die Zeile darunter, was fehlt:

| Zeile unter der Schaltfläche | Lösung |
| --- | --- |
| **Geben Sie eine Modell-ID ein, um fortzufahren.** | Geben Sie genau den [Namen](#model-identifier) ein, den der Anbieter verwendet, oder wählen Sie ihn mit **Modelle laden**. |
| **Geben Sie einen Modellnamen ein, um Antworten zu importieren.** | Geben Sie den Namen des Modells ein, von dem die Antworten stammen. |
| **Beheben Sie das Problem oben, um fortzufahren.** | Der Grund steht in Rot im Formular. |
| **Beheben Sie das Problem neben diesem Bereich, um fortzufahren.** | Der Grund steht in Rot neben dem Bereich. |
| **Ein API-Schlüssel und Ihre Autorisierung fehlen noch.** | Geben Sie den [API-Schlüssel](#api-key) ein und setzen Sie das Häkchen, um den [Durchlauf zu autorisieren](#authorize-a-run). Die Zeile nennt nur, was fehlt. |
| **Korrigieren Sie das Intervall, um fortzufahren.** | Schreiben Sie das [Intervall](#interval) als Zahl und Einheit, etwa `30m`. |
| **Vergleichsbasis und Modell müssen beide echt oder beide simuliert sein.** | Ein Zeitplan vergleicht jeden Durchlauf mit der Vergleichsbasis. Wählen Sie ein Modell derselben Art wie die [Vergleichsbasis](#baseline) oder eine andere Vergleichsbasis. |
| **Manuelle Importe können nicht nach Zeitplan laufen. Wählen Sie einen anderen Anbieter.** | Dieser Text steht anstelle der Schaltfläche. Ein Zeitplan braucht ein Modell, das von selbst antwortet. |

Nennt ein Text in Rot einen Wert, liegt dieser Wert außerhalb seiner Grenzen, etwa **Die Temperatur muss zwischen 0 und 2 liegen.** Schreiben Sie Dezimalzahlen mit Punkt oder Komma, wie in `0.7` oder `0,7`. Optionale Felder können leer bleiben. Die Werte stehen unter **Erweiterte Einstellungen** oder auf der Seite vor dem Durchlauf. Andere Texte in Rot:

- Ein Text, der mit **Die Serveradresse muss aus http://** beginnt, heißt, dass die [Serveradresse](#server-address) einen Pfad wie `/v1` enthält oder einen anderen Computer nennt. Schreiben Sie sie wie `http://127.0.0.1:8080`.
- **Der System-Prompt überschreitet 16 KiB.** Kürzen Sie den [System-Prompt](#system-prompt). 16 KiB sind etwa 16.000 einfache Buchstaben.
- **Der Seed muss eine ganze Zahl von 0 bis 18446744073709551615 sein.** Sie können den [Seed](#seed) auch leer lassen.
- **Keine Modell-ID von Google Gemini. Lassen Sie "models/" am Anfang weg.** Geben Sie nur den bloßen Namen ein.
- Ein Text, der mit **Daten, die Zugangsdaten eines Anbieters** beginnt, heißt, dass Ihr API-Schlüssel in einer Frage, einem Namen oder einem System-Prompt steht. Entfernen Sie ihn dort.
- **Es kann keine andere Frage erzeugt werden.** Aus dieser Zahl ließ sich keine andere Frage bilden. Verwenden Sie einen anderen [Seed](#seed).

Wenn die Meldung den API-Schlüssel betrifft:

| Meldung | Lösung |
| --- | --- |
| **Das sieht wie ein Schlüssel für OpenRouter aus, nicht für OpenAI.** | Wählen Sie den Anbieter, zu dem der Schlüssel gehört. |
| **Der Schlüssel ist unvollständig oder enthält Leerzeichen. Kopieren Sie ihn erneut.** | Ein Teil des Schlüssels fehlt, oder es wurde noch etwas anderes mitkopiert. |
| **OpenAI hat diesen Schlüssel nicht akzeptiert. Kopieren Sie ihn erneut oder erstellen Sie einen neuen.** | Der Anbieter hat den Schlüssel abgelehnt. Sehen Sie in Ihrem Konto nach, ob es ihn noch gibt. |

Erscheint die Liste der Modelle nicht, können Sie den Durchlauf trotzdem starten. **Modelle laden** hilft Ihnen nur, einen Namen zu wählen, und Sie können stattdessen den genauen Namen eingeben.

| Meldung | Lösung |
| --- | --- |
| **Unter http://127.0.0.1:8080 hat kein Server geantwortet. Starten Sie den Server oder ändern Sie die Adresse unter „Erweiterte Einstellungen“.** | Der [Server](#server-address) auf diesem Computer läuft nicht oder verwendet einen anderen Port. |
| **OpenAI war nicht erreichbar. Prüfen Sie die Internetverbindung und versuchen Sie es erneut.** | Prüfen Sie Ihre Verbindung und, falls vorhanden, eine Firewall oder einen Proxy. Modelshot verwendet den Proxy aus `HTTPS_PROXY`, sonst den, der in Windows oder macOS von Hand eingetragen ist. Ein Setupskript liest es nicht. Verwendet Ihr Netz eines, setzen Sie die Variable selbst, zum Beispiel auf `http://proxy.example:8080`. |
| **OpenAI begrenzt die Anfragen. Warten Sie einen Moment und versuchen Sie es erneut.** | Warten Sie, oder geben Sie den Namen ein. |
| **OpenAI erlaubt diesem Schlüssel nicht, Modelle aufzulisten. Sie können trotzdem die genaue ID eingeben.** | Der Schlüssel hat eingeschränkte Rechte. Für einen Durchlauf kann er trotzdem funktionieren. |
| **Ihr lokaler Server verlangt einen Schlüssel, aber Modelshot sendet keinen an lokale Server.** | Schalten Sie den Schlüssel in den Einstellungen dieses Servers aus. |
| **Die Liste von Ollama ist leer. Sie können trotzdem eine genaue ID eingeben.** | Dort ist kein Modell installiert. Installieren Sie zuerst eines. |

Kann der Schlüssel nicht gespeichert werden, bleibt er verwendbar, bis Sie die App schließen. Sie können den Durchlauf also starten und sich später darum kümmern. Siehe [Schlüssel speichern](#remember-a-key).

| Meldung | Lösung |
| --- | --- |
| **Ihr Schlüssel ist gespeichert. Der Passwortspeicher ist gesperrt.** | Wählen Sie **Entsperren** und geben Sie das Passwort ein, nach dem Ihr System fragt, oder geben Sie den Schlüssel für diese Sitzung ein. |
| **Der Passwortspeicher blieb gesperrt, deshalb wurde der Schlüssel nicht gespeichert.** | Setzen Sie das Häkchen erneut und geben Sie das Passwort im Fenster Ihres Systems ein. |
| **Auf diesem Computer ist kein Passwortspeicher verfügbar, deshalb wurde der Schlüssel nicht gespeichert.** | Unter Linux braucht Modelshot GNOME Keyring in Ihrer Desktop-Sitzung. Ohne ihn geben Sie den Schlüssel nach jedem Start ein. |
| **Ihr Passwortspeicher hat kein Passwort und würde den Schlüssel deshalb als lesbaren Text aufbewahren. Der Schlüssel wurde nicht gespeichert.** | Legen Sie in den Einstellungen Ihres Systems ein Passwort für den Speicher fest und setzen Sie das Häkchen dann erneut. |
| **Ihr gespeicherter Schlüssel konnte nicht gelesen werden.** | Geben Sie den Schlüssel erneut ein. |

Diese Meldungen können erscheinen, nachdem Sie die Schaltfläche gewählt haben:

- **Ein geprüfter HTTPS-Client konnte nicht eingerichtet werden.** Die Zertifikate Ihres Systems können nicht verwendet werden, deshalb ist keine sichere Verbindung möglich. Aktualisieren Sie Ihr System.
- **Dateien auf diesem Datenträger können nicht gesperrt werden, sodass zwei Programme dieselbe Datei gleichzeitig ändern könnten.** Verwenden Sie einen [Datenordner](#data-folder) auf einem Datenträger dieses Computers, nicht auf einem Netzlaufwerk.
- **Es läuft bereits ein Durchlauf.** Warten Sie, bis er endet, oder stoppen Sie ihn.

Diese Meldungen erscheinen nur in einem Terminal, auf Englisch:

- **remote access requires explicit --allow-remote** verlangt Ihre Erlaubnis, die Fragen zu senden und dafür zu zahlen.
- **there is no key for OpenAI** und **OPENAI_API_KEY is set, but its text is too short to be a key** nennen auch die Wege, einen anzugeben. Es gibt keinen Schlüssel, oder der Text der Variablen ist dafür zu kurz. Siehe [Befehle für Schlüssel und Modelle](#key-and-model-commands).
- **the key in OPENAI_API_KEY cannot be used** und der Grund heißen, dass die Variable etwas anderes enthält. Es wird dann kein anderer Schlüssel verwendet. Korrigieren Sie die Variable oder entfernen Sie sie.
- **select --provider explicitly for this model** heißt, dass Ihr Standard eine Simulation ist. Geben Sie auch den Anbieter an.
- **specify --model when switching providers** nennt die Option, die Sie hinzufügen müssen. **this snapshot was taken at** und eine Adresse fordern Sie auf, mit `--endpoint` anzugeben, ob derselbe Server wieder antworten soll.
- **a simulation sends no requests** und eine Option heißen, dass Ihr Modell eine Simulation ist und keine Einstellungen annimmt. Wählen Sie ein echtes Modell, oder lassen Sie diese Option weg. Auch bei **reasoning effort is unsupported by this provider** lassen Sie die Option weg.
- **is the short name of a model you saved** verlangt `--saved-model` anstelle von `--model`. Meinen Sie ein anderes Modell mit genau dieser ID, fügen Sie auch `--provider` hinzu. Die Meldung nennt dann den Befehl, der es speichert.
- **this name is taken by** und eine Datei, die auf `.pending` endet, heißen, dass ein früherer Durchlauf mit diesem Namen unterbrochen wurde oder noch läuft. [Stellen Sie ihn wieder her](#export-and-history-commands) und löschen Sie diese Datei, oder wählen Sie einen anderen Namen.
- **cannot save a file in the folder** und der Grund kommen oft vor der ersten Anfrage und dahinter **Nothing was sent**, es wurde also nichts gesendet. Schaffen Sie Platz, oder wählen Sie einen anderen Ordner. Nach einer Anfrage nennt die Meldung, was erhalten und was verloren ist.
- **The judge answered, but its verdict could not be kept.** Keine Datei konnte das Urteil des Judge-Modells aufnehmen, und die Anfrage kann Geld gekostet haben. **The last answer is lost** bedeutet dasselbe für die letzte Antwort eines Durchlaufs, und der Befehl dahinter speichert die Antworten davor. **no answer of this run is kept** heißt, dass nichts mehr zu speichern ist.
- **the output could not be written** und ein Grund, etwa ein voller Datenträger, heißen, dass der Text für den Bildschirm oder für Ihre Datei abgeschnitten wurde. Nennt die Meldung einen Snapshot, ist dieser gespeichert. Nennt sie keinen, ist kein Snapshot entstanden.
- **the snapshot could not be saved in the file you named, so it is in your history** heißt, dass keine Antwort verloren ist. Der Snapshot liegt in Ihrem Verlauf, und die Meldung nennt die Datei.
- **the run ended early, because the file for its answers took no more** heißt oft, dass der Datenträger voll ist. Die Antworten, die eingetroffen waren, sind gespeichert. Schaffen Sie Platz und erstellen Sie einen neuen Snapshot. Nennt die Meldung die Grenze von 64 MiB für einen Snapshot, verwenden Sie weniger Fragen oder Versuche, denn die Antworten sind zu lang für eine Datei.
- **the snapshot is saved in** eine Datei, **but the file with the answers of its run could not be moved away** heißt, dass nichts fehlt. Löschen Sie die Datei, die auf `.pending` endet.
- **the schedule ended after 1 of 3 runs** und ein Grund erscheinen, wenn `watch` vorzeitig endet. Die Meldung nennt dann den Befehl, der mit den übrigen Durchläufen weitermacht. Fügen Sie die anderen Optionen hinzu, die Sie angegeben hatten. Ist der Betrag von `--stop-at` aufgebraucht, gibt es keinen solchen Befehl.

### Anfragen schlagen fehl

Fehler, die ein Anbieter oder ein lokaler Server zurückgibt. Bei einer fehlgeschlagenen Anfrage bleibt die Antwort ohne Bewertung und wird nie als falsch gewertet.

Ist keine einzige Antwort vollständig eingetroffen, beginnt die Meldung mit **Keine Antwort konnte bewertet werden.** und nennt den Grund des ersten Fehlers:

| Grund | Lösung |
| --- | --- |
| **Der Anbieter hat den API-Schlüssel nicht akzeptiert (HTTP 401).** | Der Schlüssel ist falsch oder widerrufen oder darf dieses Modell nicht verwenden. HTTP 403 und HTTP 400 API_KEY_INVALID heißen dasselbe. Geben Sie einen anderen [API-Schlüssel](#api-key) ein. |
| **Der lokale Server verlangt ein Passwort oder einen Schlüssel (HTTP 401).** | Schalten Sie das im Server aus. Modelshot sendet keinen Schlüssel an einen Server auf diesem Computer. |
| **Der Anbieter hat die Anfrage wegen seines Ratenlimits abgelehnt.** | Das ist HTTP 429. Sie haben in kurzer Zeit zu viele Anfragen gesendet, oder das Kontingent oder Guthaben Ihres Kontos ist aufgebraucht. Warten Sie, oder sehen Sie in Ihrem Konto nach. |
| **Das Modell oder die Adresse wurde nicht gefunden (HTTP 404).** | Prüfen Sie die [Modell-ID](#model-identifier) Zeichen für Zeichen. |
| **Der Anbieter hat einen Fehler gemeldet (HTTP 500).** | Nummern ab 500 stehen für ein Problem beim Anbieter. Versuchen Sie es später erneut. Ist es ein Server auf diesem Computer, sehen Sie nach, was der Server selbst meldet. 400 heißt, dass es das Modell unter diesem Namen nicht gibt oder dass es eine Option wie [Temperatur](#temperature) oder [Reasoning-Aufwand](#reasoning-effort) nicht unterstützt. Korrigieren Sie die [Modell-ID](#model-identifier), oder lassen Sie die Option leer. |
| **Die Frage und ihre Antwort passen nicht in den Kontext des Modells.** | Der Kontext ist das, was ein Modell auf einmal aufnehmen kann. Wählen Sie ein Modell mit einem längeren. Von Ollama fordert Modelshot selbst genug Kontext an. Jeden anderen Server auf diesem Computer starten Sie mit einem längeren Kontext. Bei Schwierigkeit **Gemischt** brauchen eine Frage und ihre Antwort bis zu 8.000 Token in **Schnell** und 35.000 in **Normal** und **Gründlich**. Auf Stufe 3 brauchen alle Größen 35.000. Ein Wert über 512 bei „Max. Ausgabe-Token“ kommt hinzu. |
| **Der Anbieter war nicht erreichbar.** | Prüfen Sie Ihre Internetverbindung. |
| **Der lokale Server hat nicht geantwortet.** | Starten Sie den Server auf diesem Computer und vergleichen Sie seinen Port mit der [Serveradresse](#server-address). |
| **Das Modell hat nicht rechtzeitig geantwortet.** | Erhöhen Sie das [Zeitlimit](#timeout), oder prüfen Sie, ob der Server überlastet ist. |
| **Die Antworten wurden am Ausgabelimit abgeschnitten.** | Erhöhen Sie [Max. Ausgabe-Token](#output-token-cap). Ein Modell, das vor der Antwort nachdenkt, braucht mehr Raum. |
| **Die Antworten wurden abgeschnitten, weil der Kontext des Modells voll war.** | Die Frage ließ zu wenig Platz für die Antwort. Wählen Sie ein Modell mit einem längeren Kontext, oder starten Sie den lokalen Server mit einem längeren. Ein höherer Wert bei „Max. Ausgabe-Token“ hilft nicht. |
| **Der Anbieter hat statt einer Antwort eine Verweigerung gemeldet.** | Das Modell oder ein Filter hat abgelehnt. Ein anderes Modell antwortet möglicherweise. |
| **Was der Anbieter gesendet hat, konnte nicht als Antwort gelesen werden oder war länger als 32 KiB.** | Prüfen Sie, ob Sie für diesen Server den richtigen Anbieter gewählt haben. War die Antwort zu lang, senken Sie den Wert unter [Max. Ausgabe-Token](#output-token-cap). |
| **Der Anbieter hat nicht bestätigt, dass seine Antwort vollständig war.** | Lesen Sie die Antworttexte unter **Antworten**. Der Server beendet sie auf ungewöhnliche Weise. |
| **Die Antwort hat Zugangsdaten wiederholt und wurde deshalb verworfen.** | Die Antwort enthielt Ihren Schlüssel. Erstellen Sie einen neuen Schlüssel und widerrufen Sie den alten. |

Sind nur einige Anfragen fehlgeschlagen, öffnen Sie den Snapshot und wählen Sie **Antworten** und dann **Nicht bewertet**. Neben jeder Antwort steht ein Status, etwa **Zeitüberschreitung** oder **Ratenlimit**. [Status der Antworten](#response-statuses) erklärt jeden davon. **Nicht bewertet** zeigt auch vollständige Antworten, die auf eine [Beurteilung](#review-an-answer) warten.

Die HTTP-Nummer ist ein Code in der Antwort des Servers. Sie finden ihn unter **Metadaten der Antwort** unterhalb einer Antwort, hinter dem Wort `finish`, wie in `HTTP 429`.

Der Durchlauf stoppt vorzeitig, wenn weitere Anfragen nur Kosten verursachen würden. Die restlichen Fragen werden dann als **Nicht gesendet** aufgeführt. Waren schon Antworten eingetroffen, beginnt eine Meldung mit **Der Durchlauf wurde nach früheren Fehlern gestoppt**, mit der Zahl der nicht gesendeten Anfragen und dem Grund. Mit einem [Kostenstopp in USD](#stop-after-reported-usd) endet ein Durchlauf auch, wenn die Kosten seiner letzten Anfrage nicht bekannt sind. Die Meldung beginnt dann mit **Die letzte Anfrage ist fehlgeschlagen und ihre Kosten sind nicht bekannt** oder **Der Anbieter hat die Kosten der letzten Anfrage nicht vollständig gemeldet**. Der Durchlauf stoppt:

- nach HTTP 401, 403 oder 400 API_KEY_INVALID
- nach einer Antwort, die Ihren Schlüssel wiederholt
- nach drei gleichen Fehlern in Folge, sofern es **Zeitüberschreitung**, **Ratenlimit**, **Übertragungsfehler** oder **Fehler beim Anbieter** ist (eine zu lange Frage zählt nicht mit, sobald eine andere beantwortet ist)
- wenn der Anbieter eine Pause verlangt, die länger ist als 30 Sekunden oder als Ihr Zeitlimit

Was vor dem Fehler eingetroffen ist, bleibt im Snapshot. Beheben Sie das Problem und erstellen Sie einen neuen Snapshot, oder [testen Sie das Modell erneut](#recheck), mit derselben Vergleichsbasis. [Retries](#retries) wiederholen eine Anfrage nach einem kurzen Fehler von selbst, aber jeder Versuch kann in Rechnung gestellt werden.

> Eine Anfrage, die das Zeitlimit überschritten hat oder gestoppt wurde, kann trotzdem in Rechnung gestellt werden. Sehen Sie auf der Nutzungsseite Ihres Anbieters nach, bevor Sie einen Durchlauf wiederholen.

Hat ein Durchlauf ohne Snapshot geendet:

- **Der Durchlauf wurde nicht als Snapshot gespeichert. Beheben Sie das Problem und wählen Sie „Offline wiederherstellen“ unter „Snapshots“, um die noch vorhandenen Antworten zu speichern.** Der erste Teil der Meldung nennt das Problem, etwa einen vollen Datenträger, und gibt an, ob die letzte Antwort verloren ist.
- **Ein Durchlauf wurde unterbrochen** auf der Seite „Snapshots“ heißt, dass die App während eines Durchlaufs geschlossen wurde. **Offline wiederherstellen** speichert die Antworten, die eingetroffen sind, und sendet nichts. Siehe [Unterbrochene, beschädigte und doppelte Dateien](#interrupted-damaged-and-duplicate-files).

Endet ein Zeitplan vorzeitig, beginnt die Meldung mit **Der Zeitplan wurde gestoppt.** Die Durchläufe davor sind gespeichert.

| Grund | Bedeutung |
| --- | --- |
| **Keine Antwort konnte bewertet werden.** | Im letzten Durchlauf ist keine Antwort vollständig eingetroffen. Der Grund steht dahinter und wird in der Tabelle oben erklärt. Beheben Sie das Problem und starten Sie den [Zeitplan](#schedule) dann erneut. |
| **Der Durchlauf wurde nach früheren Fehlern gestoppt** oder **Der Durchlauf ist fehlgeschlagen oder endete vorzeitig.** | Im letzten Durchlauf sind einige Antworten eingetroffen, aber er hat vor dem Ende gestoppt. Öffnen Sie seinen Snapshot, beheben Sie das Problem und starten Sie den Zeitplan dann erneut. |
| **Die vom Anbieter gemeldeten Kosten haben den Kostenstopp der Sitzung erreicht.** | Der Betrag in [Stopp ab gemeldeten Kosten (USD)](#stop-after-reported-usd) wurde erreicht. |
| **Der Anbieter hat die Kosten des letzten Durchlaufs nicht vollständig gemeldet, deshalb kann der Kostenstopp nicht funktionieren.** | Ein Betrag fehlte, oder ein anderes Konto bezahlt einen Teil davon. Sehen Sie die Kosten in Ihrem Konto nach, bevor Sie erneut starten. |

Erscheint **Marketplace nicht verfügbar**, konnte die Liste der Benchmarks nicht gelesen werden. Sie kommt von `api.modelshot.dev` und braucht eine Internetverbindung. Die Seite nennt den Grund, etwa **Prüfen Sie Ihre Internetverbindung und versuchen Sie es erneut.** oder **Er hat zu viele Anfragen erhalten. Versuchen Sie es in einigen Minuten erneut.** Wählen Sie **Erneut versuchen**, wenn die Ursache behoben ist. Benchmarks, die Sie schon heruntergeladen haben, funktionieren ohne Verbindung. Siehe [Seite „Marketplace“](#marketplace-page).

### Datei lässt sich nicht öffnen

Meldungen, die erscheinen, wenn sich eine Datei nicht prüfen oder lesen lässt. Die Datei selbst wird nicht verändert.

Ein beschädigter Snapshot lässt sich mit keinem Werkzeug reparieren. Bewahren Sie also eine [Sicherungskopie](#back-up-or-move-your-data) auf.

Die Meldung beginnt mit dem Namen der Datei und **konnte nicht geöffnet werden**. In einem Terminal beginnt sie mit **cannot read** und nennt den Grund in kürzeren Worten, etwa **The file was changed or damaged after it was saved.** Bei einem Snapshot fügt die App eine dieser Erklärungen hinzu:

| Meldung | Bedeutung und Lösung |
| --- | --- |
| **Diese Datei ist nicht vorhanden.** | Sie wurde verschoben, umbenannt oder gelöscht. Steht sie noch in der Liste, wählen Sie **Index neu aufbauen** unter **Extras**. |
| **Der SHA-256 des Snapshots stimmt nicht überein.** | Der Inhalt hat sich nach dem Speichern geändert, durch eine Bearbeitung oder eine beschädigte Kopie. Kopieren Sie die Datei erneut von ihrem Ursprung. |
| **Die Datei ist kein Snapshot, oder sie ist beschädigt.** | Es ist eine andere Art von Datei, oder ein Teil von ihr fehlt. |
| **Ungültiges Snapshot-JSON** | Teile der Datei fehlen oder sind unbekannt. Sie wurde also geändert oder beschädigt. Kopieren Sie sie noch einmal von der Quelle. |
| **Eine neuere Version von Modelshot hat diese Datei geschrieben. Aktualisieren Sie Modelshot.** | Installieren Sie die neueste Version. Die Datei ist nicht beschädigt. |
| **Antwortdaten, Testfälle, Einstellungen oder Bewertung sind widersprüchlich.** | Die Teile der Datei passen nicht zusammen. Vertrauen Sie ihren Scores nicht. |
| **Die gespeicherten Fragen weichen von der Ausgabe des Generators ab.** | Die Fragen sind nicht die, die dieser Seed ergibt. Vertrauen Sie ihren Scores nicht. |
| **Der Snapshot überschreitet das Limit von 64 MiB.** | Die Datei ist zu groß, um geöffnet zu werden. |
| **Lesen oder Schreiben des Snapshots fehlgeschlagen** | Der Datenträger oder das System hat das Lesen verweigert. Der Rest der Zeile nennt den Grund, etwa eine fehlende Berechtigung. |
| **Daten, die Zugangsdaten eines Anbieters** und mehr | Die Datei enthält einen API-Schlüssel, den Sie auf diesem Computer verwenden. Andere haben ihn möglicherweise gesehen. Widerrufen Sie ihn also bei seinem Anbieter. |

Eine Datei in Ihrem Ordner `snapshots`, die die Prüfung nicht besteht, steht als **Ungültiger Snapshot** auf der Seite „Snapshots“. Siehe [Unterbrochene, beschädigte und doppelte Dateien](#interrupted-damaged-and-duplicate-files).

Wenn Sie eine Datei auf das Fenster ziehen, kann eine dieser Meldungen erscheinen:

- **Warten Sie, bis dieser Durchlauf beendet ist, und ziehen Sie die Datei dann erneut hierher.** Es läuft gerade ein Durchlauf.
- **Speichern Sie die Beurteilung der Antwort oder brechen Sie sie ab, und ziehen Sie die Datei dann erneut hierher.** Das Formular **Antwort beurteilen** ist offen.

Bei der Datei eines unterbrochenen Durchlaufs:

- **Dieser Durchlauf läuft noch. Warten Sie, bis er endet, oder stoppen Sie ihn.** Er läuft in einem anderen Fenster oder in einem Terminal.
- **Die Antworten in dieser Datei können nicht gelesen werden.** Sie ist beschädigt oder stammt von einer neueren Version von Modelshot. Aktualisieren Sie Modelshot, oder verschieben Sie die Datei an einen anderen Ort.
- **Das ist ein fertiger Snapshot, es gibt also nichts wiederherzustellen.** Öffnen Sie ihn wie jeden anderen. In einem Terminal liest ihn `modelshot inspect` mit seinem Namen.
- **Dieser Durchlauf steht nicht mehr aus.** Er ist beendet, oder ein anderes Fenster hat ihn schon wiederhergestellt.

Eine andere Art von Datei ist der Antwortbogen, den Sie für einen [manuellen Import](#manual-import) ausfüllen. Daneben liegt eine zweite Datei mit demselben Namen und der Endung `.private.json`, die Begleitdatei.

| Meldung | Lösung |
| --- | --- |
| **Der Antwortbogen braucht die Datei**, dann ein Name, der auf `.private.json` endet | Die Begleitdatei fehlt. Legen Sie sie neben den Antwortbogen, mit dem vollständigen Namen des Antwortbogens am Anfang, etwa `sheet.json.private.json`. |
| **und die private Begleitdatei im selben Ordner gehören nicht zusammen** | Die beiden Dateien stammen von verschiedenen Antwortbögen. Verwenden Sie das Paar, das zusammen gespeichert wurde. |
| **hat 11 statt 12 Einträge** | Ein Eintrag wurde entfernt oder hinzugefügt. Stellen Sie die ursprünglichen Einträge wieder her. |
| **Eintrag 2 (replay-002) des Antwortbogens passt nicht zu Frage, Prompt oder Versuch oder enthält eine Antwort über 32 KiB** | Stellen Sie die Frage dieses Eintrags und seinen Platz wieder her, oder kürzen Sie die Antwort. |
| **unbekanntes Feld** oder ein anderer Text mit einer Zeile und einer Spalte | An dieser Stelle ist ein Tippfehler, oft ein fehlendes Anführungszeichen oder Komma. |

Lässt sich der Antwortbogen nicht reparieren, bereiten Sie einen neuen vor. Derselbe [Seed](#seed) und dieselben Einstellungen ergeben dieselben Fragen. Sie können Ihre Antworten also hineinkopieren.

Beim Speichern einer Datei heißt **ist bereits vorhanden. Wählen Sie einen neuen Dateinamen, um das Original zu behalten** oder **Der Bericht ist bereits vorhanden. Wählen Sie einen anderen Dateinamen.**, dass es den Namen schon gibt. Modelshot ersetzt nie eine vorhandene Datei durch ein Ergebnis. Steht hinter dem Namen eines Berichts **konnte nicht gespeichert werden**, folgt danach der Grund. Unter Windows bedeutet **Windows kann einer Datei den Namen**, dass der Name ein Zeichen wie `:` oder `?` enthält oder reserviert ist, wie `CON`. Wählen Sie einen anderen.

### Snapshots lassen sich nicht vergleichen

Snapshots lassen sich nur vergleichen, wenn in ihnen dieselben Fragen nach denselben Bewertungsregeln gestellt wurden. Sonst listet Modelshot die Unterschiede auf.

Auf der Seite steht dann **Diese Snapshots lassen sich nicht einander zuordnen, weil in ihnen nicht dieselben Fragen auf dieselbe Weise gestellt wurden.** In der Tabelle darunter steht in jeder Zeile **Gleich** oder **Weicht ab**:

| Zeile | Was übereinstimmen muss |
| --- | --- |
| **Antworten** | Beide **Simuliert** oder beide **Echt** |
| **Benchmark** | Derselbe Benchmark mit derselben Version, demselben Umfang, derselben Stufe und denselben Zusatzaufgaben |
| **Seed für wiederholte Fragen** | Dieselbe Zahl. Sie entscheidet, welche Fragen gestellt werden. |
| **Versuche** | Dieselbe Anzahl von Versuchen für jede Frage |
| **Bewertungsregeln** | Dieselbe Version der Regeln, die die Punkte vergeben, und dieselben [Bewertungsarten](#grading-method) |

Lösung:

- Weicht **Antworten** ab, wählen Sie zwei Snapshots derselben Art. Eine Simulation misst kein echtes Modell.
- Weicht eine andere Zeile ab, öffnen Sie den älteren Snapshot und wählen Sie [Erneut testen](#recheck). Damit werden dieselben Fragen erneut gestellt, und der neue Snapshot passt dazu.

Das Modell und seine Einstellungen dürfen abweichen. Ein Vergleich listet diese Unterschiede im Tab **Analyse** unter **Abweichende Einstellungen** auf. Siehe [Grenzen eines Vergleichs](#limits-of-a-comparison).

Fehlt die Tabelle, stammt eine der Dateien aus der ersten Version von Modelshot. Bei einer solchen Datei gibt es **Erneut testen** nicht. Erstellen Sie einen neuen Snapshot und verwenden Sie ihn als Vergleichsbasis. Stammen beide Dateien aus der ersten Version, steht auf der Seite **Öffnen Sie „Bericht exportieren“, um die beiden Beispiele im alten Format offline zu vergleichen.** Der Bericht vergleicht die beiden. Siehe [Bericht exportieren](#export-a-report). In einem Terminal vergleicht sie auch `modelshot compare`.

In einem Formular können vor einem Durchlauf diese Meldungen stehen:

- **Eine Simulation kann nicht mit einem echten Durchlauf verglichen werden.** Sie können diesen Snapshot trotzdem erstellen und lesen, aber nicht mit der festgelegten [Vergleichsbasis](#baseline) vergleichen.
- **Die Vergleichsbasis enthält echte Antworten. Eine Simulation kann sie nicht wiederholen.** Wählen Sie für diesen Zeitplan ein echtes Modell.
- **Die Vergleichsbasis ist eine Simulation. Erstellen Sie zuerst einen Snapshot mit dem gewählten Anbieter (OpenAI) und richten Sie dann den Zeitplan dafür ein.** Die Meldung nennt den Anbieter, den Sie gewählt haben. **Snapshot erstellen** öffnet das Formular mit Ihrem Modell.

Diese Meldungen erscheinen nur in einem Terminal, auf Englisch:

- **incompatible runs: simulation and real results cannot be combined** heißt, dass einer der beiden eine Simulation ist.
- **incompatible runs: use recheck to preserve replay seed, suite, repetitions and grader** hat dieselbe Ursache und dieselbe Lösung wie bei der Tabelle oben.
- **cannot compare different snapshot schemas** heißt, dass einer der beiden aus der ersten Version stammt.
- **no comparable replay answers. Regression check is inconclusive.** Die Fragen passen zusammen, aber kein Paar hat zwei Bewertungen. Die Prüfung lässt deshalb keine Aussage zu.
- **both snapshots hold the same answers, and only the grades can differ. Regression check is inconclusive.** Der eine ist eine neu bewertete oder beurteilte Kopie des anderen. Vergleichen Sie mit einem Snapshot aus einem anderen Durchlauf.
- **observed a lower replay task score.** Der Score einer wiederholten Frage ist gesunken. Das ist das Ergebnis, das Sie mit `--fail-on-regression` verlangt haben, und kein Defekt.

### Benchmark wird nicht akzeptiert

Fehlermeldungen der Prüfung, die beim Speichern, Importieren oder Herunterladen eines Benchmarks erscheinen.

Während Sie einen Benchmark schreiben, nennt der [Benchmark-Editor](#benchmark-editor) das Problem neben dem Feld oder der Frage:

| Meldung | Lösung |
| --- | --- |
| **Geben Sie dem Benchmark einen Namen.** | Füllen Sie den Namen aus. Er braucht mindestens einen Buchstaben von A bis Z oder eine Ziffer. |
| **Wählen Sie mindestens eine Frage aus.** oder **Fügen Sie eine Frage hinzu.** | Setzen Sie in der Liste ein Häkchen bei einer Frage, oder schreiben Sie eine. |
| **Ein Benchmark enthält höchstens 50 Fragen. Entfernen Sie einige.** | Verteilen Sie die Fragen auf zwei Benchmarks. |
| **Diese Frage ist gleichbedeutend mit Frage 3.** | Ändern oder entfernen Sie eine der beiden. |
| **Fügen Sie die richtige Antwort hinzu.** | Die [Prüfung der Antwort](#grading-method) braucht etwas zum Vergleichen. |
| **Das kann nicht als kurze Antwort geprüft werden.** und was zu tun ist | Die gewählte Prüfung liest nur eine Zeile und vergleicht die meisten Sonderzeichen nicht. Eine Antwort nur aus Sonderzeichen kann sie deshalb nicht prüfen. Kürzen Sie die Antwort, oder wählen Sie eine andere Prüfung. |
| **Das Komma kann Tausender oder Dezimalstellen trennen. Schreiben Sie die Zahl ohne Komma, oder mit einem Punkt vor den Dezimalstellen.** | `1,234` ist in manchen Ländern mehr als tausend und in anderen eine Dezimalzahl. |
| **Kürzen Sie die Frage auf 96 KiB.** | Der Text ist zu lang. Die Grenzen sind 8 KiB für die Antwort, 4 KiB für die Erklärung und 1 KiB für jedes Kriterium. |
| **Schreiben Sie 3 bis 128 Varianten dieser Frage.** | Siehe [Varianten einer Frage](#question-versions). |
| **Fügen Sie ein Kriterium hinzu.** | Eine Frage, deren Antwort eine Person oder eine KI beurteilt, braucht 1 bis 12 Kriterien. |
| **Schreiben Sie die Antwort als JSON, etwa {"city": "Paris"}.** | Verwenden Sie 1 bis 12 benannte Felder in geschweiften Klammern. |
| **Ihre Bibliothek enthält diese Version bereits. Geben Sie eine andere an.** | Erhöhen Sie die Nummer. Siehe [Version und Herkunftsangaben](#version-and-credits). |
| **Füllen Sie die vier Herkunftsangaben aus, jede in einer Zeile.** | Autor, Quelle, Auswahl und Lizenz. |

Ein KiB sind 1.024 einfache Buchstaben. Umlaute, Buchstaben mit Akzent und andere Schriften brauchen mehr Platz.

Bei Fragen aus einer Tabelle:

- **Speichern Sie die Tabelle als CSV und wählen Sie diese Datei aus, oder kopieren Sie ihre beiden Spalten und fügen Sie sie in einen neuen Benchmark ein.** Modelshot liest die Datei eines Tabellenprogramms nicht direkt. CSV ist ein einfaches Textformat, in dem Tabellenprogramme speichern können.
- **Jede Zeile braucht eine Frage und ihre Antwort. Kopieren Sie beide Spalten zusammen.** Keine Zeile, die Sie eingefügt haben, hat beides.
- **Diese Datei ist größer als 1 MiB. Ein Benchmark enthält höchstens 50 Fragen, behalten Sie deshalb nur deren Zeilen.**

Siehe [Aus einer Tabelle importieren](#import-from-a-spreadsheet).

Bei einer Benchmark-Datei nennt die Meldung die Datei, dann **ungültiger Benchmark:** und den Grund. Das heißt nur, dass der Benchmark gegen eine Regel verstößt. Bitten Sie den Autor um eine korrigierte Datei, oder korrigieren Sie sie selbst:

| Meldung | Bedeutung |
| --- | --- |
| **geben Sie einen Namen, eine Version und 1 bis 50 Fragen an** | Der Name oder die Version fehlt, ist länger als 64 Zeichen oder hat andere Zeichen als Buchstaben, Ziffern, `-`, `_` und `.`, oder die Anzahl der Fragen stimmt nicht. Eine Frage zählt hier mit allen ihren Varianten als eine. |
| **erwartet werden Schema 1 und eine eindeutige ID pro Frage** | Zwei Fragen haben dieselbe ID. |
| **dieser Benchmark braucht eine neuere Version von Modelshot.** | Die Datei hat ein neueres Format, das diese Version nicht kennt. Installieren Sie die neueste Version. |
| **geben Sie Autor, Lizenz, Quelle und Auswahl jeweils in einer Zeile an** | Eine Herkunftsangabe ist leer oder hat einen Zeilenumbruch. |
| **doppelter Prompt oder ein leeres oder zu großes Feld** | Zwei Fragen sind gleich, ein Feld ist leer, oder ein Text ist zu lang. |
| **der Wert für „difficulty“ muss 1, 2 oder 3 sein** und ähnliche Meldungen zu Kategorie, Fähigkeit oder Varianten | Eine Angabe fehlt oder ist nicht erlaubt. Verwenden Sie 1 bis 64 Buchstaben, Ziffern, Bindestriche, Unterstriche oder Punkte. Entweder hat jede Frage eine Variante, oder jede Frage hat 3 bis 128. |
| **BBEH erfordert ein Manifest mit Version** | Die Datei enthält eine Frage mit der Regel [Kurze Antwort (BBEH v1)](#grading), aber keine Herkunftsangaben. |
| **eine kurze Antwort hat nur eine Zeile**, **eine kurze Antwort hat bis zu 500 Zeichen**, **ein Komma vor drei Ziffern kann Tausender oder Dezimalstellen trennen** oder **keine Antwort eines Modells könnte mit dieser kurzen Antwort übereinstimmen** | Die erwartete Antwort einer Frage passt nicht zur [Prüfung als kurze Antwort](#grading-method). |
| **Freitextfragen brauchen 1 bis 12 ausdrückliche Kriterien** | Eine Frage zum Beurteilen hat keine oder zu viele Kriterien. |
| **json_fields erwartet ein Objekt mit 1 bis 12 benannten Feldern** | Die erwartete Antwort ist keine Liste benannter Werte. |
| **alle json_fields-Varianten einer Frage müssen dieselben Feldnamen verwenden** | Die Varianten einer Frage haben in ihren erwarteten Antworten verschiedene Feldnamen. |
| **ausführbare Inhalte in Benchmark-Dateien werden nicht unterstützt** | Ein Benchmark darf nur Text enthalten, nie ein Programm. |
| **der SHA-256 der geteilten Benchmark-Datei stimmt nicht überein** | Die Datei wurde nach dem Speichern geändert. Besorgen Sie sich das Original erneut. |
| **Die Datei ist größer als das Limit von 4 MiB** | Die Datei ist zu groß. Teilen Sie sie in zwei Benchmarks auf. |

Bei einem Text wie **unbekanntes Feld**, **fehlendes Feld** oder **ungültiges JSON oder unerwarteter Feldtyp** stehen eine Zeile und eine Spalte. Dort ist ein Tippfehler in der Datei. **Unbekannter Wert** kann auch heißen, dass eine neuere Version von Modelshot die Datei geschrieben hat, mit einer Bewertungsregel, die Ihre nicht kennt. Eine Datei, die Ihren API-Schlüssel enthält, wird ebenfalls abgelehnt.

In Ihrer Bibliothek und im Marketplace:

- **Diese Datei kann nicht gelesen werden** kennzeichnet einen Benchmark in [Ihrer Bibliothek](#your-library), der beschädigt oder geändert wurde. Importieren Sie ihn erneut, oder laden Sie ihn erneut herunter.
- **Dieser Benchmark kann nicht verwendet werden, weil er von dem in der Liste abweicht. Aktualisieren Sie die Liste und versuchen Sie es erneut.** Die Datei wurde geändert, nachdem die Liste gelesen wurde. Wählen Sie **Aktualisieren** auf der [Seite „Marketplace“](#marketplace-page).
- **3 Benchmarks brauchen eine neuere Version von Modelshot.** Sie fehlen in der Liste. Die anderen funktionieren wie gewohnt.

Ein akzeptierter Benchmark hat die richtige Form. Das heißt nicht, dass seine erwarteten Antworten stimmen. [Probieren Sie also eine Antwort aus](#test-an-answer) und sehen Sie sich die [Vorschau](#preview-a-benchmark) an, bevor Sie ihn verwenden.
