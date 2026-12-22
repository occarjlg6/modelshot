# Handbuch zu Modelshot

Alle Ansichten, Optionen und Einstellungen von Modelshot und was sie jeweils mit Ihren Daten und Ihrem Geld machen. Jede Option der App öffnet hier ihren Abschnitt. Halten Sie Strg gedrückt und klicken Sie auf die Option, oder wählen Sie das „?“, das neben den meisten steht.

## Hier beginnen

### Was Modelshot macht

Modelshot stellt einem KI-Modell eine Reihe von Fragen und speichert jede Antwort auf diesem Computer. Fragen Sie später noch einmal, und Modelshot zeigt, welche Antworten sich geändert haben und warum jede davon Punkte verloren oder gewonnen hat.

Ein Modell ist das Programm hinter einem KI-Chat oder einem ähnlichen Dienst. Sie senden ihm Text, und es antwortet mit Text. Das Unternehmen, das es anbietet, kann es jederzeit ändern. Ein Modell kann aber auch dieselbe Frage zweimal verschieden beantworten. Ein Eindruck aus einem Chat kann diese beiden Fälle nicht unterscheiden. Wenn dieselben Fragen zweimal gestellt und die Antworten festgehalten werden, haben Sie etwas, das Sie nachprüfen können.

Die Arbeit hat drei Schritte:

1. **Snapshot aufnehmen**: Wählen Sie ein Modell und einen Benchmark, also eine Reihe von Fragen mit bekannten Antworten. Modelshot stellt die Fragen, bewertet die Antworten und speichert alles in einer Datei. Siehe [Neuer Snapshot](#new-snapshot).
2. **Später erneut befragen**: Modelshot stellt dieselben Fragen noch einmal und bei den meisten Benchmarks auch neue derselben Art. Siehe [Erneut befragen](#recheck).
3. **Änderungen lesen**: Jede geänderte Antwort steht neben der früheren, mit dem Grund für ihren Score. Siehe [Ergebnisseite](#results-page).

Es gibt zwei Scores, und sie bleiben getrennt. **Wiederholte Fragen** gilt für die Fragen, die Wort für Wort noch einmal gestellt werden. So lässt sich jede Antwort mit der früheren vergleichen. **Neue Fragen** gilt für andere Fragen derselben Art. Ein Benchmark, der alle seine Fragen wiederholt, hat nur den ersten Score.

Was Ihnen die Ergebnisse nicht sagen können:

- Ein niedrigerer Score beweist nicht, dass sich das Modell selbst geändert hat. Zufall, Einstellungen, fehlende Antworten und Änderungen auf der Seite des Anbieters können alle einen Score verschieben. Siehe [Wie sicher ein Vergleich ist](#how-sure-a-comparison-is).
- Ein Score gilt für die Fragen dieses Benchmarks. Er bewertet nicht das Modell im Allgemeinen.

Sie können die Benchmarks verwenden, die mit der App kommen, [eigene Fragen schreiben](#new-benchmark) oder einen Benchmark herunterladen, den jemand auf dem [Marktplatz](#marketplace-page) geteilt hat.

Ihre Dateien bleiben auf diesem Computer. Modelshot sendet Fragen nur an einen Cloud-Anbieter, den Sie für diesen Durchlauf autorisiert haben, oder an einen Server auf diesem Computer, der sie weitergeben kann. Ein Konto ist nicht nötig. Darüber hinaus verlässt nur das den Computer, was Sie selbst auf dem Marktplatz [veröffentlichen](#publish-a-benchmark). Siehe [Wohin die Prompts gehen](#where-prompts-go) und [Private Informationen](#private-information).

Dieses Handbuch beschreibt die Desktop-App. Alles, was sie kann, geht auch mit einem eingetippten Befehl. Eine Zeile, die mit „Im Terminal“ beginnt, nennt den Befehl. Siehe [Grundlagen der Befehlszeile](#command-line-basics).

### Ihre ersten fünf Minuten

Ein erster Gang durch die App mit simulierten Antworten. Dafür brauchen Sie weder Konto noch Schlüssel oder Netzwerk, und es kostet nichts.

Solange noch nichts gespeichert ist, ist die Seite **Snapshots** eine Begrüßungsseite mit der Zeile **Sehen Sie, wann sich ein Modell ändert**. Sie bietet vier Möglichkeiten für den Anfang:

| Auswahl | Was geschieht |
| --- | --- |
| **Rundgang starten** | Zeigt in etwa einer Minute die wichtigsten Ansichten an einem Beispiel. Die Schaltfläche heißt **Rundgang erneut starten**, sobald Sie ihn beendet haben. Siehe [Der Rundgang](#the-tour). |
| **Neuer Snapshot** | Öffnet das Formular für einen Snapshot. Es startet noch nichts. |
| **Snapshot-Datei öffnen…** | Öffnet eine Datei, die Sie schon haben. Siehe [Snapshot-Datei öffnen](#open-a-snapshot-file). |
| **Eigene Fragen schreiben** | Öffnet eine Seite, auf der Sie einen Benchmark beginnen. Siehe [Neuer Benchmark](#new-benchmark). |

Die Begrüßungsseite verschwindet, sobald Ihr erster Snapshot gespeichert ist. Diese Schritte zeigen Ihnen die ganze Arbeit:

1. Wählen Sie **Neuer Snapshot**. Bei einer neuen Installation sind **Simulation**, **Alle richtig** und **Schnell** schon ausgewählt.
2. Wählen Sie **Snapshot aufnehmen**. Das Ergebnis öffnet sich mit **Alle 12 Antworten haben die volle Punktzahl erreicht**.
3. Wählen Sie **Erneut befragen**, öffnen Sie **Modell ändern**, wählen Sie **Einige falsch** und dann **Snapshot aufnehmen**. Modelshot wiederholt die Fragen, speichert einen zweiten Snapshot und öffnet beide als Vergleich.
4. Lesen Sie die erste Zeile: **Bei 2 von 6 wiederholten Fragen ist der Score gesunken**. Darunter steht **Wiederholte Fragen** mit 66,7 %. Vorher waren es bei denselben Fragen 100,0 %. **Neue Fragen** zeigt dieselben zwei Scores für andere Fragen. Der Text **6/6 in jedem Durchlauf bewertet** heißt, dass keine Antwort fehlt.
5. Sehen Sie sich **Wie sicher ist das?** an. Dort steht **Nicht eindeutig**. Zwei Antworten, die Punkte verloren haben, sind zu wenige, um Zufall auszuschließen.
6. Wählen Sie **2 geänderte Antworten lesen**. Links ist die Liste. Daneben stehen die Frage, die erwartete Antwort, die Antworten **Vorher** und **Nachher** und **Warum dieser Score**. Mit der Pfeiltaste nach unten kommen Sie zur nächsten Antwort.
7. Wählen Sie **Analyse**, um die Zahlen für jede Gruppe von Fragen zu sehen.

Die Zahlen in diesen Schritten sind simuliert. Sie sagen nichts über ein echtes Modell aus.

**Offline-Beispiel ausführen** unter **Extras** am unteren Ende der Seitenleiste öffnet einen ähnlichen Vergleich, ohne dass Sie eigene Snapshots aufnehmen. Dabei werden jedes Mal zwei kleine Dateien im Ordner `examples` Ihres [Datenordners](#data-folder) gespeichert. Unter **Snapshots** stehen sie nicht.

Wenn Sie ein echtes Modell befragen wollen, beginnen Sie mit [Anbieter](#provider). Bevor etwas gesendet wird, zeigt eine Seite zum Prüfen die höchste Zahl an Anfragen. Bei einem Cloud-Anbieter müssen Sie den Durchlauf dort außerdem autorisieren, weil er Geld kosten kann. Siehe [Vor dem Senden prüfen](#review-before-sending).

Im Terminal beginnen Sie mit `modelshot demo`. Der Befehl erstellt das Beispiel und gibt den Vergleich aus.

### Der Rundgang

Der Rundgang zeigt die wichtigsten Teile von Modelshot in acht kurzen Schritten an einem simulierten Beispiel. Er dauert etwa eine Minute, sendet nichts und kostet nichts.

Jede dieser Möglichkeiten startet ihn:

- **Rundgang starten** auf der Begrüßungsseite, unter **Extras** oder in den [Einstellungen](#settings-page).
- Derselbe Name in der Liste [Erste Schritte](#first-steps).
- Derselbe Name in der [Suche](#find-anything).

Jeder Schritt umrandet einen Teil des Fensters und dunkelt den Rest ab. Eine Karte daneben erklärt, was Sie sehen. Die Karte hat diese Bedienelemente:

| Bedienelement | Taste | Was es macht |
| --- | --- | --- |
| **Weiter** | Pfeiltaste nach rechts oder Eingabetaste | Geht zum nächsten Schritt. |
| **Zurück** | Pfeiltaste nach links | Geht einen Schritt zurück. Beim ersten Schritt gibt es diese Schaltfläche nicht. |
| **Fertig** | Pfeiltaste nach rechts oder Eingabetaste | Beendet den Rundgang beim letzten Schritt. |
| Das Kreuz, **Rundgang beenden** | Esc | Beendet den Rundgang vorzeitig. |

Eine Angabe wie **1 von 8** zeigt, wie weit Sie sind. Klicks außerhalb der Karte bewirken während des Rundgangs nichts. Sie können also nichts versehentlich starten oder ändern. Das Fragezeichen auf der Karte oder F1 öffnet dieses Handbuch.

Die Schritte 1 bis 4 erklären einen Vergleich: das Ergebnis in einem Satz, die zwei Scores, die Rolle des Zufalls und das Zeichen für jede Antwort. In Schritt 5 lesen Sie eine Antwort. Schritt 6 zeigt **Erneut befragen**. Die Schritte 7 und 8 zeigen das Formular für einen neuen Snapshot und was dort steht, bevor etwas gesendet wird.

Nach **Fertig** bleibt das Formular für einen neuen Snapshot geöffnet, mit den Eingaben, die Sie vorher gemacht hatten. Das Beispiel wird geschlossen, und der Snapshot und die [Vergleichsbasis](#baseline), die Sie hatten, sind wieder da. Wenn Sie den Rundgang vorzeitig beenden, kehren Sie zu der Seite zurück, auf der Sie waren. War nichts geöffnet und nichts gespeichert, bleibt das Beispiel geöffnet, damit Sie sich umsehen können.

Der Rundgang nimmt keinen eigenen Snapshot für Sie auf und gibt keine Erlaubnis, ein Modell zu befragen. Bei jedem Start speichert er zwei kleine Dateien im Ordner `examples` Ihres [Datenordners](#data-folder).

Wenn Sie den Rundgang vorzeitig beenden und das Formular für eine erneute Befragung geöffnet hatten, kehren Sie zum Snapshot zurück und nicht zum Formular. Der Rundgang kann nicht starten, während ein Durchlauf läuft, den Sie gestartet haben. Eine Datei, die Sie auf das Fenster ziehen, beendet den Rundgang und wird geöffnet.

Im Terminal gibt es keinen Rundgang. `modelshot demo` erstellt dasselbe simulierte Beispiel und sagt, was Sie als Nächstes ausführen können.

### Erste Schritte

Eine kurze Liste für den Einstieg oben auf der Seite „Snapshots“. Sie nennt vier Dinge, die einen Versuch wert sind, und hakt jedes ab, sobald Sie es gemacht haben.

| Schritt | Was er macht | Wann er erledigt ist |
| --- | --- | --- |
| **Rundgang starten** | Startet den [Rundgang](#the-tour). | Wenn Sie am Ende angekommen sind und **Fertig** gewählt haben. |
| **Snapshot aufnehmen** | Hier ist nichts mehr zu tun. Die Liste erscheint erst nach Ihrem ersten Snapshot. | Wenn ein Snapshot gespeichert ist. |
| **Erneut befragen** | Öffnet das Formular, das den neuesten Snapshot wiederholt. Es wird keine Frage gesendet, bis Sie dort den Durchlauf starten. | Wenn ein gespeicherter Snapshot eine [erneute Befragung](#recheck) ist, auch aus einem Zeitplan oder einem Terminal. |
| **Eigene Fragen schreiben** | Öffnet die Seite für einen [neuen Benchmark](#new-benchmark). | Wenn Sie einen Benchmark gespeichert haben, den Sie in der App geschrieben oder geändert haben. |

Ein Text wie **2 von 4 erledigt** zählt die Häkchen. Ein erledigter Schritt bleibt in der Liste, lässt sich aber nicht auswählen. Ein Benchmark, den Sie nur importiert oder heruntergeladen haben, zählt nicht als eigene Fragen.

Die Liste ist da, solange Sie einen bis fünf gespeicherte Snapshots haben. Sie verschwindet von selbst, wenn alle vier Schritte erledigt sind oder wenn der sechste Snapshot gespeichert ist.

Um sie früher zu entfernen, wählen Sie **Ausblenden**. Um sie wieder zu sehen, öffnen Sie die [Einstellungen](#settings-page) und schalten Sie unter **Einstieg** die Option **Erste Schritte** ein. Auch [Standard wiederherstellen](#restore-defaults) bringt sie zurück. Wenn Sie die Liste ausblenden, ändert sich sonst nichts.

Im Terminal sind dieselben Schritte `modelshot snapshot`, `modelshot recheck latest` und `modelshot benchmark new --out quiz.json`.

### Das Fenster

Mit der Seitenleiste links wechseln Sie zwischen den Seiten. Die große Fläche daneben zeigt eine Seite, mit ihrem Titel und ihren Schaltflächen oben.

Die Seitenleiste enthält von oben nach unten:

| Eintrag | Was er öffnet |
| --- | --- |
| **Neuer Snapshot** | Das Formular für einen [neuen Snapshot](#new-snapshot). |
| **Suchen…** | Eine einzige Suche für Seiten, Optionen, Snapshots und Antworten. Siehe [Alles finden](#find-anything). |
| **Snapshots** | Ihre gespeicherten Ergebnisse. Siehe [Seite „Snapshots“](#snapshots-page). |
| **Benchmarks** | Die Reihen von Fragen. Siehe [Seite „Benchmarks“](#benchmarks-page). |
| **Zeitplan** | Wiederholt in einem festen Zeitabstand. **Aktiv** daneben heißt, dass ein [Zeitplan](#active-schedule) eingerichtet ist. Eine Angabe wie **3/12** zählt die Antworten eines Durchlaufs, den er gerade macht. |
| **Marktplatz** | Benchmarks, die andere geteilt haben. Siehe [Seite „Marktplatz“](#marketplace-page). |
| **Zuletzt** | Bis zu sieben Ihrer neuesten Snapshots, in einem niedrigen Fenster weniger. |
| **Handbuch** | Dieses Handbuch. Wählen Sie den Eintrag noch einmal, um es zu schließen. Siehe [Hilfe neben jeder Option](#help-beside-every-option). |
| **Einstellungen** | Textgröße, Farben und mehr. Siehe [Seite „Einstellungen“](#settings-page). |
| **Extras** | Ein kleines Menü für Dateien, den Rundgang und andere Aktionen. Siehe [Menü „Extras“](#tools-menu). |

Wählen Sie unter **Zuletzt** einen Snapshot, um ihn zu öffnen. Der geöffnete steht zuerst, wenn er älter ist oder seine Datei in einem anderen Ordner liegt. Ein Lesezeichen kennzeichnet die [Vergleichsbasis](#baseline). Die Angabe rechts ist das Alter, etwa **jetzt**, **5m** für Minuten, **3h** für Stunden, **2d** für Tage oder **1J** für Jahre. Zeigen Sie mit der Maus auf eine Zeile, um den Benchmark, den Anbieter und den genauen Zeitpunkt in UTC, der Weltzeit, zu sehen.

In einem schmalen Fenster wird die Seitenleiste zu einem Streifen mit Symbolen. Das geschieht, wenn für das Fenster weniger als 940 Punkte übrig sind, wobei dieses Handbuch neben der Seite nicht mitzählt. Ein Punkt ist eine Einheit, die mit der Textgröße wächst. Größerer Text braucht also ein breiteres Fenster. Zeigen Sie mit der Maus auf ein Symbol, um seinen Namen und seine Tasten zu lesen. Ein kleiner Kreis kennzeichnet einen aktiven Zeitplan, und von den letzten Snapshots ist nur der geöffnete zu sehen. Sie können den Streifen auch für jedes Fenster wählen. Siehe [Seitenleiste](#sidebar).

Um alles größer oder kleiner zu machen, halten Sie Strg gedrückt und drücken Sie `+` oder `-`. Siehe [Textgröße](#text-size). Auf einem Mac drücken Sie die Befehlstaste, wo in diesem Handbuch Strg steht. Weitere Tasten finden Sie unter [Tastenkombinationen](#keyboard-shortcuts).

Meldungen haben feste Plätze:

- Probleme und Warnungen stehen über der Seite. Bestätigungen stehen in der Ecke unten rechts. Beide bleiben, bis Sie das Kreuz, **Schließen**, wählen oder etwas anderes tun.
- Wenn Ihre gespeicherten Einstellungen beim Start nicht gelesen werden können, bietet ein Hinweis **Alte Datei behalten und Standard wiederherstellen** an. Siehe [Beschädigte Einstellungen](#damaged-preferences).

Ein Durchlauf, den Sie starten, tritt an die Stelle der Seite. Bis er endet, funktioniert in der Seitenleiste nur **Handbuch**, und auch die meisten Tastenkombinationen warten so lange. Siehe [Laufender Durchlauf](#a-run-in-progress). Ein Durchlauf nach Zeitplan arbeitet im Hintergrund und lässt Ihre Seite, wie sie ist.

Im Terminal zeigt `modelshot --help` die Liste der Befehle. Sie lesen und schreiben dieselben Dateien wie das Fenster.

### Alles finden

Eine einzige Suche für die ganze App: Seiten, Einstellungen, Snapshots, Modelle, Benchmarks und Antworten. Tippen Sie ein paar Buchstaben ein und drücken Sie die Eingabetaste, um dorthin zu gehen.

Wählen Sie **Suchen…** in der Seitenleiste oder drücken Sie Strg und K oder Strg und F. Auf einem Mac drücken Sie statt Strg die Befehlstaste. Über der Seite öffnet sich eine Liste mit einem Eingabefeld. Bei leerem Feld zeigt sie die Seiten, alle gespeicherten Snapshots, die üblichen Aktionen und die Farbdesigns. Während Sie tippen, zeigt sie nur noch, was passt, und ein Name mit Ihren Wörtern steht zuerst.

| Gruppe | Was sie enthält |
| --- | --- |
| **Gehe zu** | Jede Seite, einen Vergleich und dieses Handbuch. |
| **Einstellungen** | Die Optionen für einen Snapshot, für einen Zeitplan und auf der Seite mit den Einstellungen. Wenn ein Snapshot geöffnet ist, auch **Erneut befragen**, **Bericht exportieren** und die Teile seines Ergebnisses. |
| **Gespeicherte Snapshots** | Jeden Snapshot, der unter **Snapshots** steht, die neuesten zuerst, mit Benchmark, Anbieter und Alter. |
| **Gespeicherte Modelle** | Die Modelle, die Sie in einer Liste aufbewahren. Siehe [Gespeicherte Modelle](#saved-models). |
| **Einstellungsprofile** | Ihre gespeicherten Gruppen von Optionen. Siehe [Einstellungsprofile](#settings-profiles). |
| **Benchmarks** | Die mitgelieferten und Ihre Bibliothek. |
| **Aktionen** | Was Sie tun können, etwa **Neuer Benchmark**, **Snapshot öffnen…** und **Index neu aufbauen**. |
| **Darstellung** | **Helles Design**, **Dunkles Design** und **Design des Systems**. Sie ändern die Farben sofort. |
| **Im Handbuch** | Bis zu fünf Abschnitte dieses Handbuchs, die Ihre Eingabe enthalten. Eine ganze Frage geht auch. Tippen Sie mindestens drei Buchstaben ein. |
| **Antworten im geöffneten Snapshot** | Bis zu 50 Antworten, die Ihre Wörter enthalten. Tippen Sie mindestens zwei Buchstaben ein. |

Tippen Sie einen Teil des Namens ein. Bei mehreren Wörtern muss jedes Wort zum Namen oder zum grauen Text daneben passen. Einstellungen lassen sich auch mit verwandten Wörtern finden: „Geld“ führt zu **Stopp ab gemeldeten Kosten (USD)**. **Keine Treffer.** heißt, dass keine Zeile alle Ihre Wörter enthält.

Was eine Zeile bewirkt, wenn Sie sie wählen:

- Eine Seite oder ein Snapshot wird geöffnet. Eine Aktion wird ausgeführt, als hätten Sie sie in ihrem Menü gewählt.
- Eine Einstellung wird dort gezeigt, wo sie hingehört. Ihre Seite öffnet sich, scrollt zu ihr und markiert sie einen Moment lang. Ihr Wert bleibt, wie er ist.
- Eine Einstellung, die gerade nicht gilt, nennt in Grau den Grund, etwa **Simulation (offline) sendet keine Anfragen.** Wenn Sie sie wählen, gelangen Sie zu der Option, die Sie zuerst ändern müssten.
- Eine Antwort wird geöffnet, und Ihre Wörter sind darin markiert.

Die Suche nach Antworten liest die Fragen, die erwarteten Antworten und die Antworten des Modells in dem Snapshot, den Sie zuletzt geöffnet haben. In einem Vergleich liest sie beide Durchläufe. Die Antworten anderer gespeicherter Snapshots liest sie nicht.

Mit den Pfeiltasten nach oben und unten bewegen Sie die Markierung, und die Eingabetaste wählt die markierte Zeile. Esc oder ein Klick neben die Liste schließt sie, ohne etwas zu tun.

Die Suche arbeitet nur auf diesem Computer. Sie sendet nie eine Frage an ein Modell und autorisiert nie einen Durchlauf. Sie öffnet sich nicht, während ein Durchlauf läuft, den Sie gestartet haben, oder während ein anderer Dialog geöffnet ist. Um nur in diesem Handbuch zu suchen, verwenden Sie darin das Feld **Handbuch durchsuchen**.

Im Terminal sucht `modelshot find SNAPSHOT WORDS` in den Antworten eines Snapshots, `modelshot history --search WORDS` in den Snapshots, `modelshot benchmark list --search WORDS` in den Benchmarks und `modelshot manual WORDS` in diesem Handbuch.

### Hilfe neben jeder Option

Jede Option, die dieses Handbuch erklärt, kann ihren eigenen Abschnitt öffnen. So können Sie über ein Bedienelement nachlesen, bevor Sie es verwenden.

Es gibt drei Wege zur Hilfe:

- Wählen Sie das Fragezeichen neben einer Option oder einem Titel. Der Abschnitt dazu öffnet sich. Zeigen Sie mit der Maus auf das Zeichen, um zuerst eine kurze Antwort zu lesen.
- Halten Sie einen Moment lang Strg gedrückt, auf einem Mac die Befehlstaste. Alles auf dem Bildschirm, was einen Abschnitt hat, bekommt einen Rahmen, und ein Schild wie **Handbuch: Anbieter** nennt den Abschnitt unter dem Mauszeiger. Klicken Sie bei gedrückter Taste, um ihn zu öffnen. Das Bedienelement selbst wird dabei nicht ausgelöst. Sie können also nach **Snapshot aufnehmen** fragen, ohne einen Durchlauf zu starten.
- Drücken Sie F1. Damit öffnen Sie den Abschnitt zu dem Bedienelement, das gerade mit der Tastatur ausgewählt ist, oder zur Seite. Mit der Tabulatortaste wechseln Sie von einem Bedienelement zum nächsten, und ein Rahmen zeigt, wo Sie sind.

In einem breiten Fenster, ab etwa 1.160 Punkten, öffnet sich das Handbuch neben der Seite, und Sie können dort weiterarbeiten. In einem schmaleren liegt es über der Seite. Klicken Sie daneben, um es zu schließen. In beiden Fällen behält das Formular alles, was Sie eingetippt oder ausgewählt haben. Ein Punkt ist eine Einheit, die mit der Textgröße wächst.

Um das ganze Handbuch zu lesen, wählen Sie **Handbuch** in der Seitenleiste. Es öffnet sich am Anfang oder bei dem Abschnitt, den Sie zuletzt geöffnet haben, und tritt an die Stelle der Seite, mit seinem Inhalt links. Während eines Durchlaufs, den Sie gestartet haben, steht es stattdessen neben dem Durchlauf. Wenn Sie es schließen, kommt die Seite so zurück, wie Sie sie verlassen haben.

| Bedienelement im Handbuch | Was es macht |
| --- | --- |
| **Handbuch durchsuchen** | Findet die Abschnitte, die alle Ihre Wörter enthalten. Sie können auch eine Frage eintippen oder eine Meldung einfügen, die Sie gesehen haben. Die Eingabetaste öffnet den besten Treffer. |
| **Inhalt** | Zeigt die Liste aller Abschnitte. |
| **Zurück** | Kehrt zu dem Abschnitt zurück, aus dem Sie gekommen sind. Erscheint, nachdem Sie einem Link gefolgt sind. |
| **Ganzes Handbuch lesen** | Gibt dem Handbuch die ganze Seite. |
| **Neben der Seite lesen** | Macht es wieder zu einem Bereich neben Ihrer Seite. |
| **Als PDF speichern…** | Speichert das ganze Handbuch als eine Datei zum Drucken oder Weitergeben. |
| **Handbuch schließen** | Schließt es. Esc bewirkt dasselbe, und F1 auch, wenn das Handbuch die Seite verdeckt. |

**Ganzes Handbuch lesen** und **Als PDF speichern…** werden nicht angeboten, während ein Durchlauf läuft oder während das Handbuch über einem Bereich wie **Antwort beurteilen** liegt.

Das Handbuch ist Teil der App und funktioniert deshalb ohne Netzwerk. Ein Link zu einer Website wird nicht geöffnet. Modelshot kopiert die Adresse, und Sie fügen sie in Ihren Browser ein.

Wenn Sie ein Wort nicht kennen, schlagen Sie unter [Begriffe in der App](#words-used-in-the-app) nach. Wenn etwas fehlgeschlagen ist, lesen Sie [Wenn etwas nicht klappt](#when-something-goes-wrong).

Im Terminal erklärt `--help` nach einem Befehl dessen Optionen, und `modelshot manual WORDS` gibt einen Abschnitt dieses Handbuchs aus.

### Modelshot schließen

Wenn Sie das Fenster schließen, fragt Modelshot zuerst nach, falls dadurch ein Durchlauf oder ein Zeitplan enden würde oder falls ein Benchmark, eine Beurteilung oder eine Veröffentlichung von Ihnen noch nicht gespeichert oder gesendet ist. Sonst schließt es sich sofort.

Der Dialog **Modelshot schließen?** nennt alles, was enden oder verloren gehen würde.

- **Geöffnet lassen** bringt Sie auf die Seite zurück, auf der Sie waren, und alles ist wie vorher. Esc bewirkt dasselbe.
- **Schließen** gibt auf, was der Dialog nennt, und schließt das Fenster. Dasselbe geschieht, wenn Sie das Fenster ein zweites Mal schließen, nachdem die Frage zweieinhalb Sekunden lang zu sehen war. Ein Doppelklick auf das Kreuz ist keine Antwort, eine gedrückt gehaltene Taste auch nicht.

**Ein aktiver Zeitplan.** Ein Zeitplan läuft nur, solange Modelshot geöffnet ist. Der Dialog sagt, wie viel enden würde, zum Beispiel **Damit endet der Zeitplan. 7 Durchläufe sind noch übrig.** Die Snapshots, die er schon aufgenommen hat, bleiben gespeichert. Um an einem anderen Tag weiterzumachen, richten Sie den [Zeitplan](#schedule) noch einmal ein.

**Ein laufender Durchlauf.** Der Dialog sagt **Damit wird der Durchlauf gestoppt. Die eingetroffenen Antworten werden gespeichert.** Bei einem Durchlauf eines Zeitplans sagt er **Damit enden der Zeitplan und sein laufender Durchlauf.** Nach **Schließen** wechselt der Dialog zu **Modelshot wird geschlossen**, und das Fenster schließt sich von selbst, wenn die laufende Anfrage beendet und ihre Antwort gespeichert ist. In der Zwischenzeit:

- **Geöffnet lassen** lässt das Fenster offen, aber der Durchlauf und der Zeitplan sind beendet.
- **Jetzt schließen** wartet nicht auf diese Antwort. Verwenden Sie es, wenn ein Server nicht antwortet. Die Antworten davor können Sie beim nächsten Start wiederherstellen. Siehe [Unterbrochene, beschädigte und doppelte Dateien](#interrupted-damaged-and-duplicate-files).

Wenn die Antworten nicht gespeichert werden können, bleibt das Fenster offen und nennt Ihnen den Grund.

**Eine Beurteilung, die Sie nicht gespeichert haben.** Der Dialog sagt **Ihre Beurteilung einer Antwort ist noch nicht gespeichert.** Um sie zu speichern, wählen Sie **Geöffnet lassen** und schließen Sie die [Beurteilung](#review-an-answer) ab.

**Ein Benchmark, den Sie nicht gespeichert haben.** Der Dialog nennt seinen Namen, zum Beispiel **Ihr Benchmark „Hauptstädte“ ist noch nicht gespeichert.** Das gilt auch für Text auf der Seite [Fragen aus einer Tabelle](#questions-from-a-spreadsheet), den Sie noch nicht hinzugefügt haben. Um ihn zu speichern, wählen Sie **Geöffnet lassen** und öffnen Sie **Benchmarks**. Dort ist Ihr Entwurf noch geöffnet.

**Eine Veröffentlichung, die Sie nicht gesendet haben.** Der Dialog sagt **Eine Veröffentlichung, die Sie begonnen haben, ist noch nicht gesendet.** Um sie zu senden, wählen Sie **Geöffnet lassen** und kehren Sie zu [Benchmark veröffentlichen](#publish-a-benchmark) zurück. Dort ist das Formular so, wie Sie es verlassen haben. Mit **Schließen** geht verloren, was Sie dort geschrieben haben. Der Benchmark selbst bleibt in Ihrer Bibliothek.

> Wenn Sie das Fenster während eines Durchlaufs mit einem Cloud-Anbieter schließen, kann eine bereits gesendete Anfrage noch abgeschlossen werden und Geld kosten.

Was bleibt und was verschwindet:

- Ihre Snapshots, gespeicherten Benchmarks und Einstellungen, die Textgröße und die festgelegte [Vergleichsbasis](#baseline) sind beim nächsten Start wieder da.
- Was Sie in das Formular für einen Snapshot eingetippt haben, geht verloren. Erhalten bleiben nur die wichtigsten Angaben, wenn Sie sie mit [Als Standard speichern](#save-defaults) aufbewahrt haben.
- Die Erlaubnis für einen Durchlauf endet immer. Dasselbe gilt für einen API-Schlüssel, den Sie nicht aufbewahrt haben. Siehe [Schlüssel speichern](#remember-a-key).

Wenn der Computer oder die App während eines Durchlaufs ausfällt, ohne richtig beendet zu werden, bleiben die Antworten erhalten, die schon von einem Anbieter oder einem lokalen Server eingetroffen waren. Siehe [Unterbrochene, beschädigte und doppelte Dateien](#interrupted-damaged-and-duplicate-files).

Im Terminal beenden Strg und C einen Durchlauf nach der laufenden Anfrage und speichern die Antworten. Wenn Sie die Tasten zweimal drücken, wird das Programm sofort beendet, und die letzte Zeile sagt, was erhalten bleibt.

### Begriffe in der App

Die Begriffe auf dem Bildschirm und in diesem Handbuch, jeder in einem kurzen Satz erklärt. Ein Begriff mit einem Link hat einen eigenen Abschnitt.

| Wort | Bedeutung |
| --- | --- |
| [95-%-Intervall](#how-sure-a-comparison-is) | Ein geschätzter Bereich für eine Änderung. |
| Aktuell | Der Snapshot, der mit der Vergleichsbasis verglichen wird. |
| Als Vergleichsbasis festlegen | Einen Snapshot auswählen, mit dem andere verglichen werden. |
| [Anbieter](#provider) | Was das Modell ausführt. |
| [Anteil bewerteter Antworten](#graded-coverage) | Wie viele der geplanten Antworten bewertet sind. |
| Antwortzeit | Wie lange eine Antwort gedauert hat. |
| [API-Schlüssel](#api-key) | Der geheime Code für Ihr Konto beim Anbieter. |
| [Benchmark](#benchmarks-page) | Eine Reihe von Fragen mit erwarteten Antworten. |
| [Beurteilung](#review-an-answer) | Eine Bewertung durch eine Person. |
| [Beurteilungsmodell](#ai-judge) | Ein Modell, das Freitextantworten bewertet. |
| Bewertet, nicht bewertet | Mit einem Score oder ohne. |
| [Bewertung](#how-answers-are-graded) | Die Vergabe von Punkten für eine Antwort. |
| [Bewertungsraster](#how-to-check-the-reply) | Die Regeln, nach denen eine Antwort bewertet wird. |
| [Bibliothek](#your-library) | Die Benchmarks, die auf diesem Computer gespeichert sind. |
| [Datenordner](#data-folder) | Der Ordner mit allem, was Modelshot speichert. |
| [Denkaufwand](#reasoning-effort) | Wie lange manche Modelle nachdenken, bevor sie antworten. |
| [Docker](#code-execution) | Ein Programm, das Code abgeschottet ausführt. |
| Durchlauf | Ein Gang durch alle Fragen. |
| [Einstellungsprofil](#settings-profiles) | Eine gespeicherte Gruppe von Optionen. |
| [Endpunkt](#server-address) | Die Adresse, an die Anfragen gehen. |
| [Erneut befragen](#recheck) | Einen früheren Snapshot wiederholen. |
| [Erwartete Antwort](#evidence-for-one-answer) | Die bekannte Antwort, auch Referenzantwort genannt. |
| [Exakter Test, p](#how-sure-a-comparison-is) | Wie oft allein der Zufall so ungleich aussieht. |
| [Familie](#several-versions-of-a-question) | Eine Frage in einer oder mehreren Varianten. |
| Frage | Was das Modell gefragt wird, mit den Regeln für die Bewertung. |
| Fragen, als Spalte | Entweder wiederholt oder neu. |
| [Gespeichertes Modell](#saved-models) | Ein Modell in Ihrer eigenen Liste. |
| [Index](#rebuild-index) | Eine Liste Ihrer Snapshots, die sich neu aufbauen lässt. |
| Kategorie, Fähigkeit | Zwei Angaben zur Art der Frage. |
| Kriterium | Eine Regel der Bewertung, einen Punkt wert. |
| Lokaler Server | Ein Programm für Modelle auf diesem Computer. |
| [Marktplatz](#marketplace-page) | Ein Ort im Web für geteilte Benchmarks. |
| Modell | Das Programm, das antwortet. |
| [Neu bewerten](#regrade-offline) | Gespeicherte Antworten noch einmal bewerten. |
| [Neue Fragen](#fresh-score) | Andere Fragen derselben Art, in Dateien und Befehlen Fresh. |
| [Neuversuch](#retries) | Eine Anfrage, die nach einem Fehler wiederholt wird. |
| Nur Formatfehler | Der richtige Inhalt in der falschen Form. |
| Prompt | Der Text, der an ein Modell gesendet wird. |
| %-Punkte | Prozentpunkte. Von 80 % auf 75 % sind es 5 Prozentpunkte weniger. |
| Prüfsumme | Ein Code, der eine geänderte Datei verrät. |
| Punkt | Eine Längeneinheit, die mit der Textgröße wächst. |
| Score | Der durchschnittliche Anteil der erreichten Punkte. |
| [Seed](#seed) | Die Zahl, die festlegt, welche Fragen erzeugt werden. |
| [Simuliert](#simulated-and-partial-tags) | Vorgefertigte Antworten, ohne echtes Modell. |
| Snapshot | Ein gespeicherter Durchlauf mit seinen Bewertungen. |
| [Status](#response-statuses) | Was aus einer Anfrage geworden ist. |
| [Stufe](#difficulty) | Die geplante Schwierigkeit, von 1 bis 3. |
| [System-Prompt](#system-prompt) | Eine Anweisung, die mit jeder Frage gesendet wird. |
| [Temperatur](#temperature) | Wie stark ein Modell seine Wortwahl variiert. |
| Token | Ein Textstück, das Anbieter zählen. |
| [Top-p](#top-p) | Eine Grenze für ungewöhnliche Wörter. |
| [Urteil](#review-an-answer) | Eine Bewertung, die Sie einer Antwort geben. |
| UTC | Weltzeit. Ihre Uhr kann eine andere Stunde zeigen. |
| [Variante](#several-versions-of-a-question) | Eine von mehreren Formen einer Frage in einer Familie. |
| [Vergleichsbasis](#baseline) | Der Snapshot, mit dem andere verglichen werden. |
| [Versuch](#attempts-per-task) | Eine von mehreren Antworten auf eine Frage. |
| Volle Punktzahl | Alle Punkte erreicht. |
| [Vorgegebener Umfang](#benchmark-size) | Eine mitgelieferte Größe, etwa **Schnell**. |
| [Wiederhergestellt](#simulated-and-partial-tags) | Aus einem unterbrochenen Durchlauf gespeichert. |
| [Wiederholte Fragen](#replay-score) | Fragen, die Wort für Wort wiederholt werden, in Dateien und Befehlen Replay. |
| [Zeitabstand](#interval) | Die Zeit zwischen geplanten Durchläufen. |
| [Zeitlimit](#timeout) | Wie lange auf eine Antwort gewartet wird. |
| [Zeitplan](#schedule) | Erneute Befragungen in einem festen Zeitabstand. |
| Zwischenstand | Die gespeicherten Antworten eines unfertigen Durchlaufs. |

## Gespeicherte Snapshots

### Seite „Snapshots“

Diese Seite listet alle Snapshots auf, die auf diesem Computer gespeichert sind, die neuesten zuerst, mit ihren zwei Scores. Wählen Sie eine Zeile, um den Snapshot zu öffnen.

Ohne gespeicherte Snapshots ist die Seite stattdessen eine Begrüßungsseite. Siehe [Ihre ersten fünf Minuten](#your-first-five-minutes).

Oben auf der Seite:

| Bedienelement | Was es macht |
| --- | --- |
| **3 auf diesem Computer gespeichert** | Zählt die Liste. Zeigen Sie mit der Maus darauf, um den Ordner zu sehen. |
| **Snapshots durchsuchen** | Sucht Ihren Text in den Namen von Modellen, Anbietern und Benchmarks. Wenn nichts passt, bringt **Suche löschen** die Liste zurück. |
| Das Ordnersymbol | Öffnet eine Datei aus einem beliebigen Ordner. Siehe [Snapshot-Datei öffnen](#open-a-snapshot-file). |
| **Vergleichen** | Stellt zwei Snapshots nebeneinander. Siehe [Zwei Snapshots vergleichen](#compare-two-snapshots). |
| **Neuer Snapshot** | Öffnet das Formular für einen Snapshot. Die Schaltfläche ist nur hier, solange die Seitenleiste Symbole zeigt. |

Danach kommen Hinweise auf [unfertige oder beschädigte Dateien](#interrupted-damaged-and-duplicate-files), dann die Liste [Erste Schritte](#first-steps), der [Score-Verlauf](#score-history) und die Zeilen. Die Zeilen sind in die Gruppen **Letzte 24 Stunden**, **Letzte 7 Tage**, **Letzte 30 Tage** und **Älter** geteilt. Die [Vergleichsbasis](#baseline), also der Snapshot, mit dem andere verglichen werden, hat oben eine eigene Gruppe. Diese heißt **Vergleichsbasis, aus einem anderen Ordner**, wenn ihre Datei nicht zu den gespeicherten gehört, und **Vergleichsbasis, die Datei ist nicht mehr hier**, wenn die Datei verschwunden ist.

Jede Zeile zeigt:

- Ein Zeichen für die Herkunft der Antworten. Zwei Buchstaben stehen für einen Anbieter, etwa **An** für Anthropic oder **Ol** für Ollama. Ein Computer steht für jeden anderen Server auf diesem Computer, ein Laborkolben für eine Simulation und ein Blatt für importierte Antworten.
- Den Namen des Modells, wenn nötig mit den Kennzeichnungen **Simuliert**, **Unvollständig** oder **Wiederhergestellt**. Siehe [Kennzeichnungen „Simuliert“ und „Unvollständig“](#simulated-and-partial-tags).
- Den Benchmark, den Anbieter und das Alter, nach 30 Tagen das Datum. Zeigen Sie mit der Maus darauf, um den genauen Zeitpunkt in UTC zu sehen. Er kann von Ihrer Ortszeit abweichen.
- Die Scores für **Wiederholte Fragen** und **Neue Fragen**. In einem breiten Fenster zeigt ein kleiner Balken denselben Score. Der Text **6/6 bewertet** zählt die Antworten, auf denen er beruht. Wenn Antworten fehlen, steht die Anzahl zuerst, etwa **4/6 bewertet**, und darunter der Score dieser Antworten. Ein Strich heißt, dass der Snapshot keine solchen Fragen hat.

Am Ende einer Zeile legt das Lesezeichen den Snapshot als Vergleichsbasis fest, und das gefüllte entfernt ihn wieder als Vergleichsbasis. Die zwei Pfeile, **Mit der Basis vergleichen**, stehen in den anderen Zeilen, sobald es eine Vergleichsbasis gibt.

Nichts in der App löscht einen Snapshot. Um einen zu entfernen, öffnen Sie ihn, wählen Sie **Details** und lesen Sie neben **Datei** seinen Pfad. Löschen Sie diese Datei selbst und wählen Sie dann **Index neu aufbauen** unter **Extras**.

> Modelshot kann eine Datei, die Sie gelöscht haben, nicht zurückholen. Bewahren Sie eine Kopie auf, wenn Sie sie vielleicht noch brauchen.

Im Terminal listet `modelshot history` die Snapshots auf, und `modelshot inspect SNAPSHOT` zeigt einen davon.

### Snapshot-Datei öffnen

Ein Snapshot ist eine einzige Datei. Sie können ihn deshalb aus jedem Ordner öffnen, etwa aus einer Sicherung oder wenn jemand aus Ihrem Team Ihnen die Datei gesendet hat. Beim Öffnen wird die Datei nur gelesen.

Jede dieser Möglichkeiten öffnet eine Datei:

- **Snapshot öffnen…** unter **Extras** oder Strg und O. Auf einem Mac drücken Sie die Befehlstaste und O.
- Das Ordnersymbol auf der [Seite „Snapshots“](#snapshots-page) oder **Snapshot-Datei öffnen…** auf der Begrüßungsseite.
- Die Datei auf das Fenster ziehen. Wenn Sie mehrere hineinziehen, wird nur die erste geöffnet.
- Die App mit dem Pfad der Datei starten, wie in dieser Zeile für ein Terminal.

```sh
modelshot-desktop before.modelshot
```

Der Dateidialog beginnt in Ihrem Ordner `snapshots` und zeigt Dateien jeder Art. Snapshot-Dateien enden normalerweise auf `.modelshot`. Eine Datei, die auf `.modelshot-pack` endet, ist ein Benchmark und kein Snapshot. Sie können sie genauso auswählen oder auf das Fenster ziehen. Sie öffnet sich dann auf der Seite **Benchmarks**. Siehe [Benchmark importieren](#import-a-benchmark).

Bevor etwas angezeigt wird, prüft Modelshot, ob die Datei unversehrt ist, und berechnet die automatischen Scores aus den gespeicherten Antworten neu. Es wird nichts gesendet, und kein Programm in der Datei wird ausgeführt. Wenn eine Prüfung fehlschlägt, nennt eine Meldung über der Seite den Grund, und was Sie geöffnet hatten, bleibt geöffnet. Die Datei darf höchstens 64 MiB groß sein. Siehe [Eine Datei lässt sich nicht öffnen](#a-file-does-not-open).

Eine bestandene Prüfung heißt, dass die Datei unversehrt ist und ihre Scores zu ihren Antworten passen. Sie beweist nicht, von wem die Datei stammt oder dass ein Modell diese Antworten wirklich gegeben hat.

Der Snapshot wird unter **Dieser Snapshot** geöffnet. Wenn Sie den Dialog verwenden, während ein Vergleich auf dem Bildschirm ist, wird die Datei stattdessen zum späteren Snapshot dieses Vergleichs.

Die Datei bleibt, wo sie ist, und kommt nicht in die Liste unter **Snapshots**. Um sie dort zu behalten, kopieren Sie sie in den Ordner `snapshots` Ihres [Datenordners](#data-folder), unter einem Namen, der noch frei ist und auf `.modelshot` endet. Wählen Sie dann **Index neu aufbauen** unter **Extras**.

Sie können keine Datei auf das Fenster ziehen, während ein Durchlauf läuft, den Sie gestartet haben, oder während eine [Beurteilung](#review-an-answer) geöffnet ist. Eine Meldung bittet Sie dann, die Datei später noch einmal hineinzuziehen. Ein Durchlauf nach Zeitplan stört dabei nicht.

Dateien aus der ersten Version von Modelshot werden in einer einfacheren Ansicht geöffnet. Sie können sie lesen und exportieren, aber nicht für eine erneute Befragung verwenden.

Im Terminal zeigt `modelshot inspect FILE` eine Datei. Auch die ersten Zeichen einer ID, `latest` und `baseline` bezeichnen einen Snapshot.

### Score-Verlauf

Dieses Diagramm zeigt, wie sich die Scores vergleichbarer Snapshots im Lauf der Zeit bewegt haben. Es erscheint auf der Seite „Snapshots“, sobald Sie zwei vollständige Snapshots haben, die sich vergleichen lassen.

Der Titel nennt das Modell und eine Anzahl wie **2 vergleichbare Snapshots**. Die durchgezogene Linie mit gefüllten Punkten ist **Wiederholte Fragen**, der Score für die wiederholten Fragen. Die gestrichelte Linie mit offenen Punkten ist **Neue Fragen**, der Score für neue Fragen. Der letzte Wert steht jeweils rechts. Bei einem Benchmark, der alle seine Fragen wiederholt, gibt es keine Linie für neue Fragen. Wo beide Scores fast gleich sind, wird der offene Punkt zu einem Ring um den gefüllten.

Die Skala reicht von 0 % bis 100 %. Die Daten darunter sind der erste und der letzte Durchlauf, in UTC.

Zeigen Sie mit der Maus auf einen Punkt, um die Scores, die Zahl der bewerteten Antworten und den Zeitpunkt zu sehen. Wählen Sie den Punkt, um den Snapshot zu öffnen. Ein blasser Kreis um einen Punkt kennzeichnet den Snapshot, der gerade geöffnet ist. Das Diagramm lässt sich nur mit der Maus bedienen. Mit der Tastatur öffnen Sie dieselben Snapshots in der Liste darunter.

Snapshots sind vergleichbar, wenn Anbieter, Modell, dessen Einstellungen, Benchmark, wiederholte Fragen, Zahl der Versuche und Bewertungsregeln gleich sind. Ändert sich etwas davon, beginnt eine neue Reihe. Das gilt sogar für eine Änderung am Zeitlimit oder am Anfragelimit, aber nicht für eine Änderung an **Stopp ab gemeldeten Kosten (USD)**.

Das Diagramm lässt weg:

- Unvollständige und wiederhergestellte Snapshots, weil fehlende Antworten die Linie verschieben könnten.
- Snapshots, die durch eine [Beurteilung](#review-an-answer), ein [Beurteilungsmodell](#ai-judge) oder eine [Neubewertung](#regrade-offline) entstanden sind.
- Dateien aus der ersten Version von Modelshot.

Das Diagramm richtet sich nach Ihrem neuesten Snapshot, der nicht weggelassen wird. Wenn dieser der erste seiner Art ist, erscheint kein Diagramm, auch wenn ältere zusammengehören. Um eine Reihe fortzusetzen, [befragen Sie das Modell erneut](#recheck), und zwar mit denselben Einstellungen.

Die Punkte stehen in gleichen Abständen in der Reihenfolge der Durchläufe. Der Abstand zwischen zwei Punkten sagt nicht, wie viel Zeit vergangen ist. Eine fallende Linie ist ein Grund, genauer hinzusehen. Sie ist kein Beweis, dass sich das Modell geändert hat.

Im Terminal listet `modelshot trend` die vergleichbaren Durchläufe des neuesten Snapshots auf, mit beiden Scores und den Änderungen von Durchlauf zu Durchlauf. `modelshot trend SNAPSHOT` macht das für einen anderen.

### Vergleichsbasis

Die Vergleichsbasis ist der Snapshot, mit dem andere verglichen werden. Sie haben immer nur eine, und wenn Sie sie auswählen, ändert sich ihre Datei nicht.

Wählen Sie einen vollständigen Snapshot des Modells, das Sie verfolgen wollen, also einen ohne die Kennzeichnung **Unvollständig**. Behalten Sie denselben so lange, wie Sie mit demselben Ausgangspunkt vergleichen wollen.

Einen Snapshot zur Vergleichsbasis zu machen, heißt in der App auch, ihn als Vergleichsbasis festzulegen. Jede dieser Möglichkeiten führt dazu:

- Das Lesezeichen in einer Zeile der [Seite „Snapshots“](#snapshots-page) oder oben in einem geöffneten Snapshot.
- Die Liste **Vergleichsbasis** im Titel eines Vergleichs. Siehe [Zwei Snapshots vergleichen](#compare-two-snapshots).
- Die Frage **Welcher Snapshot soll wiederholt werden?** auf der Seite [Zeitplan](#schedule). Sie bietet die 12 neuesten Snapshots an, und **Datei auswählen…** nimmt einen aus einem beliebigen Ordner. Wenn schon eine Vergleichsbasis festgelegt ist, zeigt **Anderen auswählen** diese Liste, und **Aktuellen behalten** lässt alles, wie es ist.
- Eine [erneute Befragung](#recheck). Der Snapshot unter **Zu wiederholende Fragen** wird zur Vergleichsbasis, sobald der neue Durchlauf gespeichert ist, auch wenn Sie diesen Durchlauf vorzeitig gestoppt haben. Wenn Sie das Formular ohne einen Durchlauf verlassen, kommt Ihre frühere Vergleichsbasis zurück.

Ein gefülltes Lesezeichen kennzeichnet die Vergleichsbasis. Um sie zu entfernen, wählen Sie das gefüllte Lesezeichen in ihrer Zeile unter **Snapshots**. Dasselbe Zeichen oben in einem geöffneten Snapshot zeigt nur den Zustand.

Was die Vergleichsbasis bewirkt:

- **Vergleichen** zeigt den geöffneten Snapshot neben ihr, wenn in beiden dieselben Fragen auf dieselbe Weise gestellt wurden.
- Ein neuer Zeitplan wiederholt ihre Fragen. Ein aktiver Zeitplan arbeitet mit dem Snapshot weiter, mit dem er begonnen hat.
- Das Formular für einen neuen Snapshot behält seine Eingaben. Die Autorisierung für einen Durchlauf, die Sie dort gegeben haben, wird zurückgenommen.

**Offline-Beispiel ausführen** bringt eine eigene Vergleichsbasis mit. Sie verschwindet, wenn Sie einen anderen Snapshot öffnen oder zu einer anderen Seite der Seitenleiste wechseln, und Ihre kommt zurück, falls Sie eine hatten.

Meldungen zur Vergleichsbasis:

| Meldung | Was sie heißt |
| --- | --- |
| **Vergleichsbasis festgelegt. Öffnen Sie zum Vergleichen einen anderen Snapshot oder befragen Sie das Modell erneut.** | Sie ist gespeichert und beim nächsten Start wieder da. |
| **Für diese Sitzung festgelegt. Nach einem Neustart wird nur eine Vergleichsbasis aus Ihren eigenen Snapshots wiederhergestellt.** | Die Datei steht nicht in Ihrer Liste der gespeicherten Snapshots und ist deshalb nur die Vergleichsbasis, bis Sie die App schließen. Beim nächsten Start gibt es keine. |
| **UNVOLLSTÄNDIGE Vergleichsbasis festgelegt. Fehlende Antworten können Vergleiche verzerren.** | Einige Antworten sind nicht bewertet. Ein vollständiger Snapshot ist die bessere Wahl. |
| **Der als Vergleichsbasis festgelegte Snapshot fehlt oder wurde geändert. Deshalb ist jetzt keine Vergleichsbasis festgelegt. Wählen Sie eine unter „Snapshots“.** | Die Datei wurde seit dem letzten Start verschoben, gelöscht oder verändert. Legen Sie einen anderen Snapshot fest. |

Eine Datei aus der ersten Version von Modelshot kann als Vergleichsbasis festgelegt werden, aber ihre Fragen können nicht erneut gestellt werden. Wählen Sie für eine erneute Befragung oder einen Zeitplan einen neueren Snapshot.

Im Terminal legt `modelshot baseline SNAPSHOT` eine Vergleichsbasis fest, `modelshot baseline` zeigt sie, und `modelshot baseline --clear` entfernt sie. Es ist dieselbe Vergleichsbasis wie in der App.

### Kennzeichnungen „Simuliert“ und „Unvollständig“

Diese Kennzeichnungen warnen Sie, bevor Sie einen Score lesen. „Simuliert“ heißt, dass kein echtes Modell geantwortet hat. „Unvollständig“ heißt, dass einige Antworten nicht bewertet sind.

Sie stehen in Listen, in Formularen und oben in einem Ergebnis neben dem Namen des Modells. In einem Vergleich erscheint eine Kennzeichnung, wenn sie für einen der beiden Snapshots gilt. Zeigen Sie mit der Maus auf eine Kennzeichnung, um zu lesen, was sie heißt.

**Simuliert**

Die Antworten wurden vom Anbieter **Simulation** oder vom Offline-Beispiel vorgefertigt. Sie zeigen, wie die App funktioniert, und sagen nichts über ein echtes Modell aus. Ein simulierter Snapshot kann nicht mit einem echten verglichen werden.

**Unvollständig**

Einige geplante Antworten fehlen oder sind nicht bewertet. Die üblichen Gründe sind:

- Anfragen sind fehlgeschlagen, haben das Zeitlimit überschritten, oder ihre Antwort wurde verweigert oder abgeschnitten. Siehe [Status der Antworten](#response-statuses).
- Der Durchlauf wurde gestoppt, oder er hat sein Anfragelimit oder seinen Kostenstopp erreicht.
- Eine importierte Antwort blieb leer.
- Eine Freitextantwort wartet auf eine Bewertung durch Sie oder ein Beurteilungsmodell. Siehe [Antwort beurteilen](#review-an-answer).
- Ein Programm, das das Modell geschrieben hat, wurde gespeichert, aber nicht ausgeführt, oder es hat sein Zeitlimit überschritten. Siehe [Codeausführung](#code-execution).

Eine fehlende Antwort zählt nie als falsch. Sie fließt nicht in den Score ein. Der Score eines unvollständigen Snapshots kann deshalb besser oder schlechter aussehen, als er vollständig wäre. Lesen Sie die Anzahl daneben, etwa **4/6 bewertet**, bevor Sie der Zahl vertrauen. Siehe [Anteil bewerteter Antworten](#graded-coverage).

Um die Lücken zu finden, öffnen Sie den Snapshot, wählen Sie **Antworten** und dann **Nicht bewertet**. Modelshot kann nicht nur die fehlenden Fragen stellen. Wenn Anfragen fehlgeschlagen sind, beheben Sie zuerst die Ursache. Befragen Sie dann das Modell mit Ihrer Vergleichsbasis noch einmal, oder nehmen Sie einen neuen Snapshot auf, wenn Sie noch keine Vergleichsbasis haben.

**Wiederhergestellt**

Der Snapshot wurde aus einem unterbrochenen Durchlauf zusammengestellt, und jede Antwort ist bewertet. Sie können ihn wie jeden anderen lesen und vergleichen. Wenn Bewertungen fehlen, steht dort stattdessen **Unvollständig**.

Unvollständige und wiederhergestellte Snapshots erscheinen nicht im [Score-Verlauf](#score-history).

Im Terminal stehen in den Listen und Ergebnissen an denselben Stellen die Wörter `SIMULATED` und `PARTIAL`.

### Unterbrochene, beschädigte und doppelte Dateien

Hinweise oben auf der Seite „Snapshots“ nennen Ihnen Dateien, um die Sie sich kümmern sollten. Modelshot löscht keine davon.

**Ein Durchlauf wurde unterbrochen**

Die App oder der Computer ist während eines Durchlaufs ausgefallen. Die darunter genannte Datei, die auf `.pending` endet, enthält jede Antwort, die vor dem Ausfall gespeichert wurde. Nur Durchläufe mit einem Cloud-Anbieter oder einem Server auf diesem Computer hinterlassen eine solche Datei.

Wählen Sie **Offline wiederherstellen**. Dabei wird keine Anfrage gesendet, und es kostet nichts. Aus den gespeicherten Antworten wird ein Snapshot, der sich öffnet, meist mit der Kennzeichnung **Unvollständig**. Die erste unbeantwortete Frage erhält den Status **Unterbrochen**, weil diese Anfrage möglicherweise in Rechnung gestellt wurde. Die anderen erhalten **Abgebrochen**, weil sie nie gesendet wurden. Die ursprüngliche Datei wird in den Ordner `recovered` Ihres [Datenordners](#data-folder) verschoben, und eine Meldung zeigt, wohin.

Wenn es nicht klappt, nennt eine Meldung den Grund:

| Meldung | Was sie heißt |
| --- | --- |
| **Dieser Durchlauf wartet nicht mehr. Er wurde beendet oder in einem anderen Fenster wiederhergestellt. Die Liste ist jetzt aktuell.** | Es ist nichts mehr zu tun. |
| **Dieser Durchlauf läuft noch. Warten Sie, bis er endet, oder stoppen Sie ihn.** | Er läuft in einem anderen Fenster oder in einem Terminal. |
| **Die Antworten in dieser Datei können nicht gelesen werden.** | Sie ist beschädigt, oder eine neuere Version von Modelshot hat sie erstellt. Sie bleibt, wo sie ist. Aktualisieren Sie Modelshot oder verschieben Sie die Datei an einen anderen Ort. |

**Ungültiger Snapshot**

Die Datei konnte nicht geprüft werden. Sie steht deshalb nicht in der Liste und bleibt, wo sie ist. Möglicherweise ist sie abgeschnitten, von Hand bearbeitet, größer als 64 MiB oder von einer neueren Version geschrieben. Modelshot weist auch eine Datei zurück, die einen Schlüssel eines Anbieters aus der Umgebung dieses Computers enthält, also einen Schlüssel, der in den Einstellungen Ihres Systems oder Terminals steht.

Zeigen Sie mit der Maus auf den Dateinamen, um den ganzen Pfad zu sehen. [Öffnen Sie die Datei](#open-a-snapshot-file), um den genauen Grund zu lesen, und ersetzen Sie sie aus einer Sicherung, falls Sie eine haben.

**Doppelte Dateien, einmal gezählt**

Zwei oder mehr Dateien enthalten denselben Snapshot. Die Liste zeigt ihn einmal. Die Zahl in Klammern zählt die überzähligen Kopien. Öffnen Sie die Zeile, um deren Pfade zu sehen. Sie können sie behalten oder löschen.

**Index nicht verfügbar. Die lokalen Dateien werden direkt gelesen.**

Die Liste funktioniert weiterhin, aber das Laden kann länger dauern. Ihre Snapshots sind nicht betroffen. Siehe [Index neu aufbauen](#rebuild-index).

Wenn Sie selbst Dateien verschoben oder ersetzt haben, wählen Sie **Index neu aufbauen** unter **Extras**, um diese Hinweise zu aktualisieren.

Im Terminal nennt `modelshot history` diese Dateien, und `modelshot recover FILE` speichert die Antworten eines unterbrochenen Durchlaufs.

## Snapshot aufnehmen

### Neuer Snapshot

Ein Snapshot ist eine gespeicherte Reihe von Fragen, Antworten und Scores für ein Modell. Auf dieser Seite wählen Sie das Modell und die Fragen und sehen sofort, wie viele es sind und wohin sie gehen.

Öffnen Sie die Seite mit **Neuer Snapshot** in der Seitenleiste oder mit Strg und N. Auf einem Mac drücken Sie statt Strg die Befehlstaste. Beim ersten Start sind **Simulation**, **Alle richtig** und **Schnell** schon ausgewählt. Sie können also ohne Konto, ohne Netzwerk und ohne Kosten einen Snapshot aufnehmen.

Das Formular hat diese Teile:

- **Modell** legt fest, wer antwortet. Siehe [Anbieter](#provider) und [Modell-ID](#model-identifier).
- **Benchmark** legt fest, was gefragt wird. Siehe [Umfang des Benchmarks](#benchmark-size).
- **Erweiterte Einstellungen** enthält alles andere. Für einen ersten Snapshot können Sie es geschlossen lassen. Siehe [Erweiterte Einstellungen](#advanced-settings).
- **Fragen ansehen** zeigt jede Frage, bevor sie gestellt wird. Bei einem Cloud-Anbieter oder einem lokalen Server mit einem mitgelieferten Benchmark finden Sie es stattdessen auf der nächsten Seite. Siehe [Fragen in einem Durchlauf](#questions-in-a-run).

Der Bereich neben dem Formular, in einem schmalen Fenster darunter, fasst Ihre Auswahl zusammen.

- Die große Zahl zählt die Fragen. Jede Zelle ist eine Frage. Die gefüllten **werden jedes Mal wiederholt**. Die leeren **sind jedes Mal neu**. Antworten auf wiederholte Fragen lassen sich einzeln vergleichen. Die anderen zeigen, ob ein Ergebnis auch bei Fragen gilt, die das Modell vorher nicht bekommen hat.
- Unter den Zellen sehen Sie, wer die Fragen erhält. Siehe [Wohin die Prompts gehen](#where-prompts-go).
- Bei manchen Einstellungen erscheint hier ein Kästchen für Programme, die das Modell schreibt. Siehe [Codeausführung](#code-execution).

Die Schaltfläche am Ende des Bereichs hängt vom Anbieter ab:

| Anbieter | Schaltfläche | Was sie macht |
| --- | --- | --- |
| Simulation | **Snapshot aufnehmen** | Startet sofort, auf diesem Computer |
| Cloud, Ollama oder lokaler Server | **Plan prüfen** | Öffnet die Prüfung. Noch wird keine Frage gesendet. |
| Manueller Import | **Antwortbogen vorbereiten…** und **Antworten importieren…** | Siehe [Manueller Import](#manual-import) |

Wenn die Schaltfläche grau ist, sagt eine Zeile in der Nähe, was fehlt:

- **Geben Sie eine Modell-ID ein, um fortzufahren.** Der Name des Modells ist leer.
- **Geben Sie statt eines API-Schlüssels den Namen eines Modells ein, um fortzufahren.** Ihr Schlüssel steht im Feld für den Namen.
- **Geben Sie einen Modellnamen ein, um Antworten zu importieren.** Der manuelle Import braucht einen Namen für die Antworten.
- **Beheben Sie das Problem oben, um fortzufahren.** Der rote Kasten erklärt es.
- Ein Satz in Rot nennt eine Einstellung, die nicht verwendet werden kann, zum Beispiel eine Temperatur über 2.

So erhalten Sie Ihre ersten echten Antworten von einem Cloud-Anbieter:

1. Wählen Sie den Anbieter unter **Cloud** und fügen Sie Ihren Schlüssel unter **API-Schlüssel** ein. Siehe [API-Schlüssel](#api-key).
2. Wählen Sie **Modelle laden** und dann ein Modell aus der Liste. Siehe [Modelle eines Anbieters](#models-of-a-provider).
3. Bleiben Sie bei **Schnell** und wählen Sie **Plan prüfen**.
4. Geben Sie unter [Max. Anfragen](#max-requests) eine kleine Zahl wie 2 ein, erteilen Sie Ihre Autorisierung und starten Sie. Der Snapshot ist dann **Unvollständig**, zeigt aber für wenig Geld, ob der Schlüssel, das Modell und die Verbindung funktionieren.
5. Nehmen Sie einen Snapshot ohne dieses Limit auf und verwenden Sie ihn für spätere erneute Befragungen.

Bei **Ollama** oder **Lokaler Server** starten Sie zuerst dieses Programm. Der Rest ist gleich, nur ohne Schlüssel.

Ein simulierter Snapshot kann nicht mit einem echten verglichen werden. Mit Ihrem ersten echten Snapshot beginnt deshalb eine eigene Reihe. Wenn Sie versuchen, für einen simulierten Snapshot echte erneute Befragungen zu planen, bietet die Seite „Zeitplan“ **Snapshot aufnehmen** an. Damit öffnen Sie dieses Formular mit dem Anbieter, dem Modell und der Serveradresse, die Sie dort eingegeben haben. Die anderen Einstellungen werden nicht übernommen.

Das Formular behält Ihre Eingaben, solange die App geöffnet ist. Eine [erneute Befragung](#recheck) hat ein eigenes Formular, und **Neuen Snapshot beginnen** führt von dort zu diesem zurück, so wie Sie es verlassen haben. Um das nächste Mal mit Ihren Eingaben zu beginnen, verwenden Sie [Als Standard speichern](#save-defaults).

Wenn der Durchlauf endet, öffnet sich das Ergebnis. Die Datei liegt im Ordner `snapshots` Ihres [Datenordners](#data-folder). Um das Modell später noch einmal zu messen, wählen Sie im Ergebnis **Erneut befragen**. Ein zweiter Snapshot aus diesem Formular erhält normalerweise andere Fragen, und dann lassen sich die beiden nicht vergleichen.

Im Terminal nimmt `modelshot snapshot` einen Snapshot mit Ihren Standardeinstellungen auf. Für jeden Teil des Formulars gibt es dort eine Option.

### Anbieter

Der Anbieter ist der Dienst oder das Programm, das das gewünschte Modell ausführt. Er bestimmt, wohin Ihre Fragen gehen und ob sie Geld kosten können.

Wenn Sie unsicher sind, beginnen Sie mit **Simulation**. Sie zeigt, wie alles funktioniert, und kostet nichts.

Anbieter unter **Cloud** sind Online-Dienste. Das Formular kennzeichnet sie mit **kann Ihr Konto belasten**. Sie brauchen dort ein Konto und einen [API-Schlüssel](#api-key).

- **Anthropic**, bekannt für Claude, **OpenAI**, bekannt für ChatGPT, und **Google Gemini** führen jeweils die Modelle dieses Unternehmens aus.
- **OpenRouter** gibt Ihre Anfrage an einen von vielen Hosts weiter. Der Snapshot hält fest, welcher Host geantwortet hat, wenn OpenRouter das meldet. OpenRouter ist der einzige Anbieter, der die Kosten jeder Anfrage melden kann. Nur hier können Sie deshalb [Stopp ab gemeldeten Kosten (USD)](#stop-after-reported-usd) verwenden.

**Auf diesem Computer** enthält vier Möglichkeiten, die keinen API-Schlüssel brauchen:

- **Simulation** erzeugt vorgefertigte Antworten. Es wird kein Modell befragt. Siehe [Simulierte Antworten](#simulated-responses).
- **Ollama** ist ein eigenes Programm, das Modelle auf Ihrem Computer ausführt. Installieren Sie es, laden Sie ein Modell herunter und starten Sie es zuerst. Der Snapshot speichert die Prüfsumme, einen Fingerabdruck der Modelldatei, wenn Ollama vor und nach einer Antwort dieselbe meldet.
- **Lokaler Server** ist jedes andere Programm auf diesem Computer, das eine Adresse im Format von OpenAI anbietet, einen sogenannten OpenAI-kompatiblen Endpunkt. Modelshot sendet ihm nie einen Schlüssel. Ein Server, der einen verlangt, lässt sich deshalb nicht verwenden.
- **Manueller Import** ist für Antworten, die Sie selbst sammeln, zum Beispiel aus einem Chatfenster. Siehe [Manueller Import](#manual-import).

Zeigen Sie mit der Maus auf eine Kachel, um zu lesen, was sie bedeutet. Bei einer erneuten Befragung, bei einem Zeitplan und während eines Durchlaufs heißt **Simulation** dagegen **Simulation (offline)**. Außerhalb der Kacheln heißt **Lokaler Server** auch **Lokal (OpenAI-kompatibel)**.

Modelshot sendet nur Text. Es schaltet keine Tools ein. Ein Modell kann darüber also weder im Web suchen noch Programme ausführen.

Wenn Sie einen anderen Anbieter wählen, verschwinden manche Eingaben, und andere bleiben:

| Eingabe | Was geschieht |
| --- | --- |
| Modell-ID, Serveradresse, System-Prompt | Sie gehören zu dem Anbieter, für den Sie sie eingegeben haben. Sie verschwinden mit ihm aus dem Formular und sind wieder da, wenn Sie zu ihm zurückkehren, solange die App geöffnet ist. |
| API-Schlüssel | Jeder Anbieter hat seinen eigenen. Er wird an keinen anderen gesendet und ist wieder da, wenn Sie zurückkehren. |
| Autorisierung zum Senden und Zahlen, Erlaubnis zum Ausführen von Code | Wird entfernt. Sie geben sie noch einmal. |
| Benchmark, Versuche, Seed, Limits, Temperatur und die anderen Einstellungen | Sie bleiben. |

Ein Wert, der bleibt, passt vielleicht nicht zum anderen Anbieter. Eine Temperatur von 1,5 ist zum Beispiel für **Anthropic** zu hoch, und ein roter Satz sagt es dann. Wenn Sie ein [Einstellungsprofil](#settings-profiles) verwenden, gilt es auch für den nächsten Anbieter, mit seinem eigenen System-Prompt, falls es einen hat.

Die Verbindungen zu Cloud-Anbietern wurden mit vorbereiteten Antworten getestet, nicht mit bezahlten Anfragen. Mit einer kleinen Zahl unter [Max. Anfragen](#max-requests) bleibt eine Überraschung bei Ihrem ersten Durchlauf in der Cloud klein.

| Standard | Erlaubt | Mit „Als Standard speichern“ gemerkt | Im Snapshot gespeichert |
| --- | --- | --- | --- |
| Simulation | Einer der acht | Ja | Ja |

Im Terminal schreiben Sie `--provider NAME` nach `modelshot snapshot` oder `modelshot recheck`. Die Namen sind `ollama`, `compatible`, `openai`, `openrouter`, `anthropic`, `gemini` und `mock`.

### API-Schlüssel

Der geheime Text, mit dem Modelshot Ihr Konto bei einem Cloud-Anbieter verwenden kann. Wer ihn hat, kann Ihr Geld ausgeben. Deshalb sendet Modelshot ihn nur an diesen Anbieter und schreibt ihn nie in eine eigene Datei.

Einen Schlüssel erstellen Sie auf der Website des Anbieters. **Schlüssel holen** über dem Feld öffnet die richtige Seite in Ihrem Browser. Ein Schlüssel ist nicht Ihr Passwort, und ein Abonnement für einen Chatdienst enthält nicht immer einen. Erstellen Sie einen nur für Modelshot, damit Sie ihn einzeln widerrufen können, und setzen Sie beim Anbieter ein Ausgabenlimit.

Fügen Sie ihn in das Feld **API-Schlüssel** ein. Es erscheint, sobald Sie einen Cloud-Anbieter wählen, und zeigt Punkte statt des Textes. Das Feld steht auch im Formular für eine erneute Befragung oder einen Zeitplan und auf der Seite zum Prüfen. Jeder Anbieter hat seinen eigenen Schlüssel.

Was mit dem Schlüssel geschieht:

| Ort | Was Modelshot mit dem Schlüssel macht |
| --- | --- |
| Arbeitsspeicher der App | Behält ihn, bis Sie **Schlüssel entfernen** wählen oder Modelshot schließen, auch nach einem Durchlauf. |
| Der Anbieter, zu dem er gehört | Sendet ihn über eine verschlüsselte Verbindung mit **Modelle laden**, mit der Eingabetaste im Schlüsselfeld des Formulars und mit jeder Anfrage eines Durchlaufs, den Sie autorisiert haben. Bei **OpenRouter** auch, um nach den Kosten einer Anfrage zu fragen. |
| Jeder andere Anbieter oder ein Server auf diesem Computer | Sendet ihn nie dorthin. |
| Snapshots, Berichte, Einstellungen, gespeicherte Modelle und Profile | Schreibt ihn nie dorthin. |
| Passwortspeicher Ihres Systems | Nur, wenn Sie ein Häkchen setzen. Siehe [Schlüssel speichern](#remember-a-key). |

Wenn Sie einen Schlüssel eintippen oder einfügen, wird nichts gesendet. Wenn Sie ihn ändern oder entfernen, müssen Sie einen Durchlauf noch einmal autorisieren. Ein Zeitplan nimmt sich beim Start eine eigene Kopie des Schlüssels und behält sie im Arbeitsspeicher, bis er endet, auch wenn Sie den Schlüssel aus dem Feld entfernen. Auf Kopien in der Zwischenablage hat Modelshot keinen Einfluss.

Sie können auch eine Umgebungsvariable setzen, bevor Sie Modelshot starten. Das ist ein benannter Wert, den Ihr System an Programme weitergibt. Neben dem Feld steht dann zum Beispiel **Umgebungsvariable OPENAI_API_KEY wird verwendet**. Ein Wert mit einem Leerzeichen darin oder einer, der wie der Schlüssel eines anderen Anbieters beginnt, wird nie verwendet, und die Zeile unter dem Feld sagt es.

| Anbieter | Umgebungsvariable |
| --- | --- |
| Anthropic | `ANTHROPIC_API_KEY` |
| OpenAI | `OPENAI_API_KEY` |
| Google Gemini | `GEMINI_API_KEY` |
| OpenRouter | `OPENROUTER_API_KEY` |

Ein Schlüssel im Feld hat Vorrang vor der Variablen. Wenn Sie eine Variable ändern, starten Sie Modelshot neu. Dateien mit dem Namen `.env` liest es nicht.

Die Zeile unter dem Feld sagt Ihnen, wie es steht:

- **Bleibt im Arbeitsspeicher, bis Sie Modelshot schließen.** Der Schlüssel wurde noch nicht getestet. Die Zeile steht auch da, solange das Feld leer ist.
- **Anthropic hat diesen Schlüssel akzeptiert.** Der Anbieter hat seine Modellliste gesendet. Das beweist nicht, dass Ihr Konto Guthaben hat.
- **Ihr gespeicherter Schlüssel. Er wird nur an diesen Anbieter gesendet.** Der Schlüssel kommt aus dem Passwortspeicher Ihres Systems.
- **Das ist kein vollständiger Schlüssel. Kopieren Sie ihn noch einmal, ohne Leerzeichen.** Er ist kürzer als 8 Zeichen oder enthält ein Leerzeichen.
- **Das sieht wie ein Schlüssel für Anthropic aus, nicht für OpenAI.** Wählen Sie den anderen Anbieter oder fügen Sie den anderen Schlüssel ein.
- **OpenAI hat diesen Schlüssel nicht akzeptiert. Kopieren Sie ihn noch einmal oder erstellen Sie einen neuen.** Der Anbieter hat ihn abgewiesen.

Ein Durchlauf stoppt sofort, wenn der Anbieter den Schlüssel mit der Nummer `HTTP 401` oder `HTTP 403` abweist, und die restlichen Fragen werden als **Nicht gesendet** aufgeführt. Die erste Nummer steht meist für einen falschen oder widerrufenen Schlüssel, die zweite für ein fehlendes Recht. Google sagt stattdessen `HTTP 400 API_KEY_INVALID`, und auch dann stoppt der Durchlauf. Ein Anbieter kann den Schlüssel auch mit einer anderen Nummer abweisen. Dann stoppt der Durchlauf nach drei Fehlern.

> Fügen Sie einen Schlüssel nur in dieses Feld ein. Geben Sie ihn nicht als Modell-ID oder in einem System-Prompt ein, denn diese werden im Snapshot gespeichert. Modelshot weigert sich, einen Text zu speichern, der einen ihm bekannten Schlüssel enthält, aber es kann nicht jeden Schlüssel erkennen.

Wenn eine Antwort Ihren Schlüssel wiederholt, verwirft Modelshot die Antwort und stoppt den Durchlauf. Siehe auch [Anfragen schlagen fehl](#requests-fail).

Im Terminal nimmt ein Durchlauf den Schlüssel aus der Umgebungsvariablen des Anbieters, sonst den, den Sie gespeichert haben. `modelshot snapshot --key-from ask` fragt nach einem und vergisst ihn am Ende.

### Schlüssel speichern

Bewahrt einen API-Schlüssel auf, nachdem Sie Modelshot geschlossen haben, damit Sie ihn nicht noch einmal einfügen müssen. Er kommt in den Passwortspeicher Ihres Systems, nie in eine Datei von Modelshot, und nur auf Ihren Wunsch.

Fügen Sie zuerst einen Schlüssel ein. Setzen Sie dann das Häkchen bei **Diesen Schlüssel sicher in GNOME Keyring speichern** unter dem Feld. Unter Windows steht dort **Diesen Schlüssel sicher in der Anmeldeinformationsverwaltung von Windows speichern**. Das Kästchen ist leer, bis Sie es anhaken, und jeder Anbieter hat sein eigenes. Die Seite zum Prüfen zeigt den Schlüssel ohne dieses Kästchen. Beim nächsten Start liest Modelshot den Schlüssel und setzt ihn in das Feld ein. Dort hat er Vorrang vor einer Umgebungsvariablen. Solange kein Kästchen angehakt ist, öffnet Modelshot den Passwortspeicher nicht.

| System | Wo der Schlüssel aufbewahrt wird |
| --- | --- |
| Linux | In GNOME Keyring, wenn es eingerichtet ist, läuft und ein Passwort hat. Modelshot lehnt jeden anderen Speicher ab, etwa KWallet oder KeePassXC, weil es nicht prüfen kann, wie dieser seine Dateien schreibt. |
| Windows | In der Anmeldeinformationsverwaltung von Windows, nur für diesen Computer. Er wandert nicht mit einem Arbeitskonto mit. |
| macOS | Nirgends. Das Kästchen fehlt. Ein Mac bindet einen gespeicherten Schlüssel an die Signatur des Programms. Die Signatur von Modelshot ändert sich mit jeder Version. Deshalb könnte jede Aktualisierung wieder nach Ihrem Passwort fragen. |

Ohne das Kästchen fügen Sie den Schlüssel nach jedem Start einmal ein oder setzen eine Umgebungsvariable. Siehe [API-Schlüssel](#api-key).

Der Speicher bewahrt den Schlüssel verschlüsselt auf. Wer an Ihre Festplatte, eine Sicherung oder eine Kopie Ihrer Dateien kommt, kann ihn ohne Ihr Passwort nicht lesen. Der Schlüssel ist nur so sicher wie dieses Passwort, und das ist meist dasselbe, mit dem Sie sich anmelden. Unter Windows schützt ein Konto ohne Passwort den Schlüssel nicht, und Modelshot kann das nicht bemerken.

Der Speicher schützt den Schlüssel nicht vor einem Programm, das unter Ihrem eigenen Konto läuft, denn ein solches Programm kann ihn genauso vom Speicher anfordern wie Modelshot. Er schützt den Schlüssel auch nicht vor den Administratoren des Computers.

> Lassen Sie das Kästchen in einem Konto leer, das Sie mit anderen teilen.

Unter Linux testet Modelshot den Speicher vor jedem Speichern. Es speichert zuerst einen erfundenen Wert, sieht sich die Dateien des Schlüsselbunds an und löscht den Wert wieder. Der Schlüssel folgt nur, wenn eine verschlüsselte Datei geschrieben wurde und der Wert darin nicht lesbar ist. In Ihrer Liste der Passwörter heißt der Eintrag `Modelshot: Anthropic API key` oder entsprechend mit einem anderen Anbieter.

So löschen Sie einen gespeicherten Schlüssel:

- Entfernen Sie das Häkchen. Die gespeicherte Kopie wird gelöscht, und der Schlüssel im Feld funktioniert, bis Sie Modelshot schließen.
- Wählen Sie **Entfernen und löschen** neben dem Feld. Damit wird auch das Feld geleert.

Was unter dem Kästchen stehen kann:

- **Optional. Ohne Häkchen vergisst Modelshot den Schlüssel beim Schließen.** Das Kästchen ist leer, und nichts ist gespeichert.
- **Gespeichert und verschlüsselt. Entfernen Sie das Häkchen, um den Schlüssel zu löschen.** Der Speicher enthält den Schlüssel, der im Feld steht.
- **Ein früherer Schlüssel ist noch gespeichert. Setzen Sie das Häkchen, um ihn zu ersetzen.** Sie haben einen anderen Schlüssel eingegeben. **Verwenden** bringt den gespeicherten zurück, und **Löschen** löscht ihn.
- **Ihr Schlüssel ist gespeichert. Der Passwortspeicher ist gesperrt.** Wählen Sie **Entsperren**. Ihr System kann nach Ihrem Passwort fragen. Modelshot öffnet einen gesperrten Speicher nie von selbst.
- **Auf diesem Computer antwortet kein Passwortspeicher, deshalb wurde der Schlüssel nicht gespeichert.** Andere Sätze, die so enden, nennen einen anderen Grund. Der Schlüssel funktioniert, bis Sie Modelshot schließen, und nichts wurde gespeichert.
- **Ihr Passwortspeicher hat kein Passwort und würde den Schlüssel deshalb als lesbaren Text aufbewahren. Der Schlüssel wurde nicht gespeichert.** Geben Sie Ihrem Schlüsselbund ein Passwort und setzen Sie dann das Häkchen noch einmal.
- **Es gibt keinen Hinweis darauf, dass Ihr Passwortspeicher den Schlüssel verschlüsseln würde, deshalb wurde der Schlüssel nicht gespeichert. Modelshot kann nur GNOME Keyring prüfen.** Sie verwenden wahrscheinlich einen anderen Speicher.
- **Ihr Passwortspeicher hat kein Passwort mehr, deshalb ist dieser Schlüssel in seiner Datei lesbar. Entfernen Sie das Häkchen, um den Schlüssel zu löschen.** Das Passwort wurde später entfernt. Überlegen Sie auch, ob Sie den Schlüssel bei Ihrem Anbieter ersetzen.
- **Die gespeicherte Kopie konnte nicht gelöscht werden.** Der Rest des Textes sagt, wo Sie sie von Hand löschen.

Die Datei `kept-keys.json` in Ihrem [Datenordner](#data-folder) listet die Anbieter auf, bei denen Sie das Häkchen gesetzt haben. Sie enthält keinen Schlüssel.

Im Terminal bewahrt `modelshot key save PROVIDER` einen Schlüssel am selben Ort auf, `modelshot key list` zeigt, welche aufbewahrt sind, und `modelshot key forget PROVIDER` löscht einen.

### Modell-ID

Der genaue Name, unter dem Ihr Anbieter das Modell kennt. Modelshot sendet ihn mit jeder Frage und speichert ihn zusammen mit den Antworten.

Sie können ihn eintippen oder aus der Liste wählen, die der Anbieter sendet. Siehe [Modelle eines Anbieters](#models-of-a-provider). In einem Chatfenster heißt das Modell oft anders.

- **OpenRouter** verwendet Namen in der Form `VENDOR/MODEL`.
- **Google Gemini** braucht den reinen Namen, ohne `models/` am Anfang.
- **Ollama** und **Lokaler Server** verwenden die Namen der Modelle, die Sie dort installiert haben.
- **Manueller Import** nennt das Feld **Modellname**. Ein beliebiger Name genügt.

Bei einer erneuten Befragung oder einem Zeitplan ist der Name aus dem früheren Snapshot schon eingetragen. **Modell ändern** öffnet das Feld.

Ohne die Liste prüft Modelshot den Namen vor einem Durchlauf nicht. Ein falscher Name führt meist zum Status **Fehler beim Anbieter**, und der Durchlauf stoppt nach drei gleichen Fehlern. Mit der Liste erscheint bei einem Namen, der dort fehlt, **Nicht in der Liste von OpenAI. Die ID wird genau wie eingegeben gesendet.** Sie können ihn trotzdem verwenden.

Manche Namen sind Aliasnamen, die ein Anbieter jederzeit auf ein neueres Modell umstellen kann. Deshalb speichert Modelshot auch den Namen und die Version, die eine Antwort meldet. Siehe [Modell und Einstellungen](#model-and-configuration).

Um dasselbe Modell ohne Tippen noch einmal zu verwenden, wählen Sie **Dieses Modell speichern** unter dem Feld. Siehe [Gespeicherte Modelle](#saved-models).

> Geben Sie hier nie einen API-Schlüssel ein, denn der Name wird gesendet und mit dem Snapshot gespeichert. Ein Text, der wie ein bekannter Schlüssel beginnt, wird mit **Das sieht wie ein API-Schlüssel aus.** abgewiesen. Modelshot kann nicht jeden Schlüssel erkennen.

Bei einem Namen, der nicht verwendet werden kann, steht **Keine Modell-ID. Die Eingabe ist zu lang oder enthält ein unsichtbares Zeichen.** oder, bei Google, **Keine Modell-ID von Google Gemini.** und wie Sie den Namen korrigieren.

| Standard | Erlaubt | Mit „Als Standard speichern“ gemerkt | Im Snapshot gespeichert |
| --- | --- | --- | --- |
| Leer | 1 bis 256 Byte, etwa ebenso viele Buchstaben | Ja | Ja |

Im Terminal schreiben Sie die ID nach `--model`, wie in `modelshot snapshot --provider ollama --model llama3.2`.

### Modelle eines Anbieters

Fragt Ihren Anbieter, welche Modelle Sie verwenden können, und lässt Sie eines auswählen. So brauchen Sie den genauen Namen nicht zu kennen. Dabei wird keine Frage eines Benchmarks gesendet.

Wählen Sie **Modelle laden** neben der Modell-ID. Bei einem Cloud-Anbieter brauchen Sie zuerst einen [API-Schlüssel](#api-key), und diese Anfrage sendet den Schlüssel an diesen Anbieter. Die Eingabetaste im Schlüsselfeld bewirkt dasselbe. Modelshot fragt nie von selbst nach der Liste, weder während Sie tippen noch wenn Sie eine Seite öffnen. **Abbrechen** beendet das Warten, und **Aktualisieren** fragt noch einmal.

Die Liste öffnet sich unter oder über dem Feld. Tippen Sie einen Teil des Namens ein, um sie zu verkürzen, bewegen Sie sich mit den Pfeiltasten und drücken Sie die Eingabetaste, oder klicken Sie auf eine Zeile. Der Pfeil rechts im Feld öffnet sie wieder. Es wird nichts für Sie ausgewählt.

Was eine Zeile und der Text unter dem Feld Ihnen sagen können, hängt vom Anbieter ab:

| Anbieter | Außer der ID angezeigt |
| --- | --- |
| Anthropic | Name, Tag der Veröffentlichung, Eingabe-Token, Tag der Abschaltung |
| OpenAI | Tag der Veröffentlichung, Tag der Abschaltung |
| Google Gemini | Name, Eingabe-Token |
| OpenRouter | Name, Tag der Veröffentlichung, Eingabe-Token, Tag der Abschaltung |
| Ollama und lokaler Server | Nur die ID |

Jede Angabe erscheint nur, wenn der Anbieter sie meldet. Die Eingabe-Token sagen, wie viel Text das Modell höchstens auf einmal lesen kann. **Veraltet** oder ein Tag der Abschaltung heißt, dass der Anbieter das Modell entfernen will. Eine spätere erneute Befragung kann dann fehlschlagen. Wählen Sie ein anderes, wenn Sie das Modell lange verfolgen wollen.

Wenn der Anbieter Daten nennt, stehen die neuesten Modelle zuerst. Modelle, die eine einzelne Frage wahrscheinlich nicht mit Text beantworten, stehen am Ende unter **Andere Zwecke, etwa Bilder, Ton oder Stapelverarbeitung**. Die Liste hat höchstens 5.000 Einträge. Ist sie länger, können Sie trotzdem den genauen Namen jedes anderen Modells eintippen.

Die Anfrage zählt nicht zu [Max. Anfragen](#max-requests). Die Anbieter sagen nicht, ob sie kostenlos ist. Die Liste bleibt nur im Arbeitsspeicher und ist nicht Teil eines Snapshots. Wenn Sie den Schlüssel oder die Serveradresse ändern, wird sie verworfen.

Wenn es nicht klappt:

- **OpenAI hat diesen Schlüssel nicht akzeptiert. Kopieren Sie ihn noch einmal oder erstellen Sie einen neuen.** Korrigieren Sie den Schlüssel.
- **OpenAI erlaubt diesem Schlüssel nicht, Modelle aufzulisten. Sie können trotzdem die genaue ID eingeben.** Für Fragen kann der Schlüssel trotzdem gültig sein.
- **OpenAI begrenzt die Anfragen. Warten Sie einen Moment und versuchen Sie es noch einmal.**
- **OpenAI war nicht erreichbar. Prüfen Sie die Internetverbindung und versuchen Sie es noch einmal.**
- **OpenAI hat nicht rechtzeitig geantwortet. Versuchen Sie es noch einmal.** Modelshot wartet bei einem Cloud-Anbieter 20 Sekunden und bei einem lokalen Server 5 Sekunden.
- Ein Satz mit einer Adresse und **antwortet nichts.** heißt, dass Ihr lokaler Server nicht läuft oder eine andere Adresse verwendet. Siehe [Serveradresse](#server-address).
- **Ihr lokaler Server verlangt einen Schlüssel, aber Modelshot sendet keinen an lokale Server.** Schalten Sie diese Abfrage im Server aus.

Diese Listen wurden mit simulierten Servern getestet, nicht mit echten Konten.

Im Terminal gibt `modelshot models --provider PROVIDER` dieselbe Liste aus.

### Gespeicherte Modelle

Eine Liste der Modelle, die Sie oft verwenden, auf diesem Computer aufbewahrt. Wenn Sie eines wählen, werden der Anbieter, die genaue ID und die Serveradresse eingetragen. Sie müssen sie also nicht noch einmal eintippen.

Geben Sie im Formular ein Modell ein und wählen Sie dann **Dieses Modell speichern** unter der ID. Danach steht dort **Auf diesem Computer gespeichert**, und **Bearbeiten…** daneben öffnet den Eintrag. Sie können Modelle aller Anbieter außer **Simulation** speichern. Es wird kein Schlüssel gespeichert.

Sobald Sie eines haben, steht über den Anbietern eine Liste. Sie nennt das gespeicherte Modell, das gerade im Formular steht, oder sagt **Gespeichertes Modell auswählen**. Eine Auswahl dort sendet nichts. Sie ändert den Anbieter, die ID und die Serveradresse und entfernt Ihre Autorisierung. Sie prüfen den Durchlauf also noch einmal. Der Benchmark, der Seed und die Einstellungen bleiben. Ein System-Prompt, den Sie für einen anderen Anbieter geschrieben haben, wird nicht mitgenommen.

**Verwalten…** neben der Liste öffnet das Fenster **Gespeicherte Modelle**. Sie erreichen es auch über die [Suche](#find-anything).

- **Verwenden** setzt das Modell in das Formular ein. Das Modell, das schon dort steht, ist mit **Im Formular** gekennzeichnet.
- **Bearbeiten** öffnet den Eintrag. **Alias (optional)** ist ein eigener kurzer Name mit höchstens 80 Zeichen. Die Liste zeigt ihn dann vor der ID. Schließen Sie mit **Änderungen speichern** ab.
- Das Kreuz löscht den Eintrag sofort und ohne Rückfrage. **Rückgängig** bringt ihn zurück, bis Sie etwas anderes tun oder das Fenster schließen.

Sie können bis zu 200 Modelle aufbewahren. Wenn Sie eines bearbeiten oder löschen, ändert sich kein Snapshot.

- **Dieses Modell ist bereits gespeichert.** Derselbe Anbieter, dieselbe ID und dieselbe Adresse stehen schon in der Liste.
- **Ein anderes Modell dieses Anbieters hat denselben Alias.** Wählen Sie einen anderen Alias.
- **Dieser Eintrag wurde in einem anderen Fenster geändert. Öffnen Sie die Liste noch einmal.** Ein zweites Modelshot hat ihn vorher geändert.

Die Einträge stehen als lesbarer Text in der Datei `saved.json` in Ihrem [Datenordner](#data-folder). Sie enthält auch Ihre [Einstellungsprofile](#settings-profiles). Die Befehlszeile verwendet dieselbe Datei.

Wenn die Datei beschädigt ist, sehen Sie **Die gespeicherten Modelle und Profile können nicht gelesen werden.** Alles andere funktioniert, und nichts überschreibt die Datei. **Details** erklärt das Problem. **Alte Datei behalten und neu beginnen** verschiebt die Datei in einen Ordner, dessen Name mit `saved-before-reset-` beginnt, und fängt eine leere Liste an.

Im Terminal zeigt `modelshot saved model list` die Modelle, und `modelshot snapshot --saved-model NAME` verwendet eines.

### Simulierte Antworten

Legt fest, welche vorgefertigten Antworten die Simulation gibt. Es wird kein Modell befragt. Die Scores zeigen also, wie die App funktioniert, und sonst nichts.

- **Alle richtig** gibt auf jede Frage die erwartete Antwort.
- **Einige falsch** gibt von je sechs Fragen auf die erste und die dritte eine falsche Antwort. Mit **Schnell** sind 4 von 12 Antworten falsch, und beide Scores liegen bei 66,7 %.
- **Einige nicht verfügbar** gibt auf die ersten zwei von je sechs Fragen keine Antwort. Sie erhalten die Status **Zeitüberschreitung** und **Ratenlimit**. Der Score der restlichen Antworten ist trotzdem 100 %, aber der Snapshot ist **Unvollständig**. Das zeigt, warum Sie neben einem Score immer die Zahl der bewerteten Antworten lesen sollten.

Um einen vollständigen Vergleich zu sehen, nehmen Sie einen Snapshot mit **Alle richtig** auf, wählen Sie im Ergebnis **Erneut befragen** und nehmen Sie noch einen mit **Einige falsch** auf. Diese Auswahl finden Sie unter **Modell ändern**.

Zwei Arten von [Zusatzaufgaben](#extra-tasks) werden zunächst nicht bewertet, auch nicht mit **Alle richtig**. Sie brauchen eine Person oder einen Container.

Jeder solche Snapshot trägt die Kennzeichnung **Simuliert** und kann nicht mit einem echten verglichen werden. Seine Details, seine Berichte und die Befehlszeile nennen die drei Möglichkeiten `perfect`, `regressed` und `flaky`.

| Standard | Erlaubt | Mit „Als Standard speichern“ gemerkt | Im Snapshot gespeichert |
| --- | --- | --- | --- |
| Alle richtig | Eine der drei | Ja | Ja |

Im Terminal verwenden Sie `modelshot snapshot --model mock:perfect`, `mock:regressed` oder `mock:flaky`.

### Umfang des Benchmarks

Bestimmt, wie viele Fragen das Modell bekommt. Mehr Fragen dauern länger und kosten bei einem kostenpflichtigen Anbieter mehr. Dafür lässt sich eine kleine Änderung leichter vom Zufall unterscheiden.

| Auswahl | Fragen | Eingabe, etwa |
| --- | --- | --- |
| **Schnell** | 6 wiederholte und 6 neue | 6.000 Token |
| **Normal** | 25 wiederholte und 25 neue | 39.000 Token |
| **Gründlich** | 50 wiederholte und 50 neue | 98.000 Token |

Wiederholte Fragen kommen bei jeder erneuten Befragung wieder, neue sind jedes Mal andere. Ein Token ist ein Stück eines Wortes, die Einheit, in der Anbieter zählen. Die Schätzung rechnet mit vier Buchstaben pro Token. Sie gilt für gemischte Schwierigkeit und einen Versuch, ohne die Antworten. [Zusatzaufgaben](#extra-tasks) kommen zu der Zahl auf der Kachel hinzu.

Verwenden Sie **Schnell**, um zu prüfen, ob eine Verbindung funktioniert, und einen größeren Umfang, um ein Modell über längere Zeit zu verfolgen. Bei genügend Fragen zeigt ein Vergleich auch einen Unsicherheitsbereich. Bei der Schwierigkeit **Gemischt** ist das mit **Normal** für die wiederholten Fragen möglich und mit **Gründlich** auch für die neuen. **Schnell** liefert keinen. Siehe [Wie sicher ein Vergleich ist](#how-sure-a-comparison-is).

Wählen Sie den Umfang vor Ihrem ersten Snapshot. Eine [erneute Befragung](#recheck) behält ihn und die wiederholten Fragen bei, damit sich beide vergleichen lassen.

**Eigener** stellt stattdessen Ihre eigenen Fragen. Die Kachel öffnet eine Liste:

- Jeden Benchmark in [Ihrer Bibliothek](#your-library), mit seiner Version und der Zahl der Fragen. Wenn zwei gleich aussehen würden, steht bei jedem auch, was nur er hat, etwa sein Autor oder seine Bedingungen. Wählen Sie einen aus, um ihn zu verwenden.
- **Neuen Benchmark erstellen** führt zur Seite „Benchmarks“. Siehe [Neuer Benchmark](#new-benchmark).
- **Datei auswählen…** nimmt eine Benchmark-Datei aus einem beliebigen Ordner. Ihr Name endet auf `.modelshot-pack`. Der Benchmark kommt dadurch nicht in Ihre Bibliothek.

Die Kachel zeigt danach den Namen und die Zahl der Fragen, und in einer Zeile darunter steht **Wenn Sie diesen Benchmark nicht mehr verwenden wollen, wählen Sie einen vorgegebenen Umfang.** Wenn es seine Fragen in mehreren Varianten gibt, sagt die Zeile auch das. Siehe [Mehrere Varianten einer Frage](#several-versions-of-a-question). [Zusatzaufgaben](#extra-tasks), [Schwierigkeit](#difficulty) und [Als Standard speichern](#save-defaults) gibt es nur für die vorgegebenen Umfänge, deshalb verschwinden sie. **Fragen ansehen** im Formular zeigt jede Frage der Datei, bei jedem Anbieter.

Modelshot liest die Datei, wenn Sie sie auswählen. Wenn Sie die Datei danach ändern, wählen Sie sie noch einmal aus.

| Standard | Erlaubt | Mit „Als Standard speichern“ gemerkt | Im Snapshot gespeichert |
| --- | --- | --- | --- |
| Schnell | Ein vorgegebener Umfang oder Ihr eigener Benchmark | Nur ein vorgegebener Umfang | Ja |

Im Terminal verwenden Sie `modelshot snapshot --preset quick`, `standard` oder `thorough`. `--pack NAME` verwendet einen eigenen Benchmark.

### Erweiterte Einstellungen

Die Einstellungen hinter dieser Zeile haben gute Standardwerte. Für einen ersten Snapshot brauchen Sie keine davon. Öffnen Sie sie, um längere Aufgaben hinzuzufügen, jede Frage mehrmals zu stellen oder zu ändern, was mit jeder Frage gesendet wird.

Was Sie sehen, hängt vom Anbieter und vom Benchmark ab:

| Option | Erscheint bei |
| --- | --- |
| [Zusatzaufgaben](#extra-tasks), [Schwierigkeit](#difficulty) | Neuer Snapshot mit einem mitgelieferten Benchmark |
| [Versuche pro Frage](#attempts-per-task) | Neuer Snapshot |
| [Seed](#seed) | Neuer Snapshot, oder erneute Befragung als **Seed für neue Fragen**, außer bei einem Benchmark mit festen Fragen |
| [Serveradresse](#server-address) | Ollama und lokaler Server |
| [Einstellungsprofil](#settings-profiles), [Max. Ausgabe-Token](#output-token-cap), [Neuversuche](#retries), [Zeitlimit](#timeout), [Temperatur](#temperature), [Top-p](#top-p), [System-Prompt](#system-prompt) | Cloud-Anbieter, Ollama und lokaler Server |
| [Denkaufwand](#reasoning-effort) | OpenAI, OpenRouter und lokaler Server |
| [Als Standard speichern](#save-defaults) | Neuer Snapshot mit einem mitgelieferten Benchmark |

Ein Zeitplan wiederholt die Fragen seiner Vergleichsbasis und bietet deshalb nur die Einstellungen der Anfragen an. Die Zeile fehlt, wenn keine dieser Optionen gilt.

In einem Zahlenfeld verwenden Sie die Schaltflächen mit Minus und Plus, klicken hinein, um einen Wert einzutippen, oder ziehen es. Ein Textfeld mit rotem Rand enthält einen Wert, der nicht verwendet werden kann.

Eine geschlossene Zeile kann einen falschen Wert verbergen. Die Schaltfläche ist dann grau, und eine rote Meldung in der Nähe sagt, was nicht stimmt, zum Beispiel **Die Temperatur muss zwischen 0 und 2 liegen.** Öffnen Sie die Zeile, um den Wert zu korrigieren.

Im Terminal ist nichts eingeklappt. `modelshot snapshot --help` zeigt jede Einstellung.

### Zusatzaufgaben

Fügt einem mitgelieferten Benchmark längere Aufgaben hinzu. Jede bringt zwei Fragen mit: eine, die bei jeder erneuten Befragung wiederkommt, und eine, die jedes Mal anders ist.

- **Freitext nach Kriterien** verlangt eine kurze Erklärung nach einer erfundenen Unternehmensrichtlinie und ist 3 Punkte wert. Eine Person oder ein zweites Modell muss sie bewerten. Bis dahin steht dort **Wartet auf eine Beurteilung nach Kriterien durch eine Person oder eine KI.** Siehe [Antwort beurteilen](#review-an-answer).
- **Rust-Programm** verlangt ein vollständiges Programm in der Sprache Rust und ist 31 Punkte wert. Modelshot bewertet es nur, wenn Sie das Programm in einem Container laufen lassen. Siehe [Codeausführung](#code-execution).
- **Reparatur in mehreren Dateien** zeigt drei kleine Rust-Dateien mit zwei Fehlern und verlangt die Reparaturen und die Ergebnisse. Das ist 6 Punkte wert. Modelshot bewertet es sofort und führt keinen Code aus.

Eine Antwort ohne Bewertung macht den Snapshot **Unvollständig** und hält ihn vom [Score-Verlauf](#score-history) fern, auch wenn Sie sie später beurteilen. Fügen Sie die ersten beiden nur hinzu, wenn Sie sie bewerten wollen.

Eine bewertete Zusatzaufgabe entfernt außerdem den Unsicherheitsbereich für den Score der neuen Fragen, weil es zu ihr keine zweite Frage derselben Art gibt.

Bei der Schwierigkeit **Gemischt** haben alle mit **Schnell** Stufe 1, mit **Normal** Stufe 2 und mit **Gründlich** Stufe 3. Eine feste [Schwierigkeit](#difficulty) gilt auch für sie.

In der Liste der Fragen heißen sie **Belegte Erklärung**, **Rust-Standardeingabe** und **Reparatur eines Rust-Projekts**. Im Score zählt jede als eine Frage, wie viele Punkte sie auch hat.

| Standard | Erlaubt | Mit „Als Standard speichern“ gemerkt | Im Snapshot gespeichert |
| --- | --- | --- | --- |
| Alle aus | Jede ein oder aus | Ja | Ja |

Im Terminal fügen Sie `modelshot snapshot` die Option `--code`, `--writing` oder `--repository` hinzu.

### Schwierigkeit

Legt fest, wie schwer die Fragen eines mitgelieferten Benchmarks sind, von 1 bis 3. Höhere Stufen verwenden längere Listen, mehr Regeln und längere Dokumente.

- **Gemischt** nimmt die drei Stufen der Reihe nach. **Schnell** hat dann von jeder Stufe zwei wiederholte und zwei neue Fragen. Bleiben Sie dabei, wenn nichts für eine andere Stufe spricht.
- **1** ist kurz. Alle Fragen von **Schnell** sind zusammen etwa 1.400 Token lang.
- **2** liegt dazwischen, mit etwa 5.900 Token.
- **3** enthält lange Texte, in denen etwas zu suchen ist. Alle Fragen von **Schnell** sind zusammen etwa 26.000 Token lang, und eine einzige kann 12.000 haben. Das braucht mehr Zeit, kostet bei einem kostenpflichtigen Anbieter mehr und muss in das passen, was Ihr Modell auf einmal lesen kann.

Wählen Sie eine feste Stufe, wenn ein Modell bei **Gemischt** alles löst oder fast nichts. Ein Score, der immer 100 % oder 0 % ist, kann keine Änderung zeigen.

Die Stufen beschreiben, wie die Fragen gebaut sind. Niemand hat gemessen, wie schwer sie für Menschen oder Modelle sind. Stufe 3 ist nicht dreimal so schwer wie Stufe 1.

Eine [erneute Befragung](#recheck) behält die Schwierigkeit bei. Snapshots mit verschiedener Schwierigkeit lassen sich nicht vergleichen.

| Standard | Erlaubt | Mit „Als Standard speichern“ gemerkt | Im Snapshot gespeichert |
| --- | --- | --- | --- |
| Gemischt | Gemischt, 1, 2 oder 3 | Nein | Ja |

Im Terminal verwenden Sie `modelshot snapshot --difficulty 2`.

### Versuche pro Frage

Wie oft das Modell jede Frage in einem Durchlauf beantwortet. Mehrere Versuche zeigen, ob es jedes Mal dieselbe Antwort gibt.

Ein Modell kann dieselbe Frage zweimal verschieden beantworten. Mit einem Versuch können Sie einen beständigen Fehler nicht von Pech unterscheiden. Bei mehreren ist der Score einer Frage der Durchschnitt ihrer bewerteten Versuche, und die Ergebnisse zeigen die Spannweite pro Frage. Siehe [Scores nach Fähigkeit](#scores-by-skill).

Mit dieser Zahl vervielfachen sich die Anfragen, die Zeit und die möglichen Kosten. **Schnell** mit 3 Versuchen sendet 36 Anfragen statt 12. Im Bereich daneben steht dann **3 Versuche pro Frage, insgesamt 36.**

Jeder Versuch ist eine eigene Anfrage. Das Modell sieht seine früheren Antworten nicht.

Für einen ersten Blick genügt ein Versuch. Nur mit dieser Einstellung zeigt ein Vergleich außerdem den exakten Test. Eine erneute Befragung behält die Zahl bei, denn Snapshots mit verschiedenen Zahlen lassen sich nicht vergleichen.

| Standard | Erlaubt | Mit „Als Standard speichern“ gemerkt | Im Snapshot gespeichert |
| --- | --- | --- | --- |
| 1 | 1 bis 10 | Ja | Ja |

Im Terminal verwenden Sie `modelshot snapshot --repeats 3`.

### Seed

Eine Zahl, die festlegt, welche Fragen erzeugt werden. Dieselbe Zahl ergibt wieder dieselben Fragen, eine andere Zahl ergibt andere.

Lassen Sie das Feld leer. Es zeigt dann **Automatisch**, und das aktuelle Datum mit der Uhrzeit wird zum Seed.

Geben Sie eine Zahl ein, wenn jemand anders genau Ihre Fragen bekommen soll oder wenn Sie zwei Modelle mit denselben testen wollen. `42` ergibt zum Beispiel bei gleichem Umfang, gleichen Zusatzaufgaben und gleicher Schwierigkeit immer dieselben Fragen, solange die Version des Fragengenerators gleich ist.

Der Seed erreicht das Modell nie, und er bewirkt nicht, dass sich die Antworten wiederholen.

Bei einer erneuten Befragung heißt das Feld **Seed für neue Fragen**. Es bestimmt nur die neuen Fragen, denn die wiederholten bleiben, wie sie sind. Wenn Ihre Zahl eine frühere Frage wiederholen würde, nimmt Modelshot eine andere. Eine Meldung, die mit **Der Seed** beginnt, nennt Ihre Zahl und die, die verwendet wurde.

Ein eigener Benchmark, dessen Fragen nur eine Variante haben, hat keinen Seed. Der Snapshot zeigt seine Seeds unter [Modell und Einstellungen](#model-and-configuration).

Wenn der Text nicht verwendet werden kann, bekommt das Feld einen roten Rand, und im Bereich daneben steht **Der Seed muss eine ganze Zahl von 0 bis 18446744073709551615 sein.** Korrigieren Sie die Zahl oder leeren Sie das Feld.

| Standard | Erlaubt | Mit „Als Standard speichern“ gemerkt | Im Snapshot gespeichert |
| --- | --- | --- | --- |
| Automatisch | Leer oder eine ganze Zahl von 0 bis 18446744073709551615 | Nein | Ja |

Im Terminal verwenden Sie `modelshot snapshot --seed 42`.

### Einstellungsprofile

Ein Profil bewahrt eine Reihe von Limits und Einstellungen zur Antworterzeugung unter einem Namen auf. So befragen Sie jedes Modell mit einer einzigen Auswahl wieder mit denselben Einstellungen, ohne jeden Wert von Hand einzugeben.

Ein Profil enthält diese Werte:

- [Max. Ausgabe-Token](#output-token-cap), [Max. Anfragen](#max-requests), [Neuversuche](#retries) und [Zeitlimit](#timeout)
- [Temperatur](#temperature), [Top-p](#top-p) und [Denkaufwand](#reasoning-effort)
- einen [System-Prompt](#system-prompt), wenn Sie einen einschließen

Es enthält weder das Modell, die Serveradresse, den Benchmark, die Versuche, den Seed noch den Kostenstopp, einen Schlüssel oder eine Autorisierung.

Um eines anzulegen, stellen Sie die Werte im Formular ein und wählen Sie **Als Profil speichern…** unter **Erweiterte Einstellungen**. Das Fenster öffnet sich mit den Werten des Formulars. Geben Sie unter **Profilname** höchstens 80 Zeichen ein, prüfen Sie die Werte und wählen Sie **Profil speichern**. Ein Feld, das Sie leeren, behält den Standard, der darin steht. **System-Prompt einschließen** ist zuerst ausgeschaltet. Wenn Sie es einschalten, wird der Text mit jeder Anfrage gesendet, die das Profil verwendet, und in jedem Snapshot gespeichert. Geben Sie darin also nie einen Schlüssel ein.

Um eines zu verwenden, wählen Sie es in der Liste **Einstellungsprofil** aus. Dadurch werden alle Werte des Profils gesetzt, und was das Profil weglässt, kehrt zu seinem Standard zurück. Es gibt zwei Ausnahmen. Ein System-Prompt, den Sie geschrieben haben, bleibt, wenn das Profil keinen eigenen mitbringt, und auch [Stopp ab gemeldeten Kosten (USD)](#stop-after-reported-usd) bleibt. Ihre Autorisierung wird entfernt, und es wird nichts gesendet.

Die Liste zeigt, was im Formular steht:

- **Standardeinstellungen** heißt, dass jeder Wert auf seinem Standard steht. Wählen Sie es, um dorthin zurückzukehren.
- **Eigene Einstellungen** heißt, dass Sie Werte ohne ein Profil geändert haben.
- Ein Name steht für dieses Profil. Wenn Sie danach einen Wert ändern, steht hinter dem Namen **geändert**.

Die Zeilen unter der Liste sagen, was die Auswahl bewirkt, zum Beispiel **Unvollständig: Höchstens 5 der 12 geplanten Fragen und Versuche werden gesendet.** oder **Anthropic unterstützt keinen Denkaufwand, deshalb wird diese Einstellung weggelassen.** Lesen Sie sie, denn ein Profil kann auch ein Limit, das Sie gesetzt haben, entfernen oder erhöhen.

**Verwalten…** öffnet das Fenster **Einstellungsprofile**. Sie erreichen es auch über die [Suche](#find-anything). **Neues Profil** beginnt eines mit leeren Feldern. Wählen Sie ein Profil aus, um seine Werte zu sehen. **Dieses Profil verwenden** setzt sie in das Formular ein, und **Bearbeiten**, **Duplizieren** und **Löschen** tun, was ihr Name sagt. **Rückgängig** bringt ein gelöschtes Profil zurück, bis Sie etwas anderes tun oder das Fenster schließen. Wenn Sie ein Profil bearbeiten, das gerade verwendet wird, ändert sich das Formular mit.

Sie können bis zu 200 Profile aufbewahren. Sie stehen als lesbarer Text in der Datei `saved.json` in Ihrem [Datenordner](#data-folder). Die Befehlszeile verwendet dieselben. [Als Standard speichern](#save-defaults) merkt sich nicht, welches Profil Sie verwendet haben. **Simulation** und **Manueller Import** senden keine Anfragen, deshalb ändert ein Profil dort nichts.

Im Terminal zeigt `modelshot saved profile list` die Profile, und `modelshot snapshot --saved-profile NAME` verwendet eines.

### Serveradresse

Sagt Modelshot, unter welcher Adresse Ihr lokaler Modellserver zu erreichen ist. Sie brauchen sie nur, wenn der Server auf diesem Computer nicht seine übliche Adresse verwendet.

Das Feld **Serveradresse auf diesem Computer** erscheint bei **Ollama** und **Lokaler Server**. Lassen Sie es leer, wenn die graue Adresse darin stimmt:

- `http://127.0.0.1:11434` für Ollama
- `http://127.0.0.1:8080` für einen lokalen Server

Die Zahl am Ende ist der Port, vergleichbar mit der Nummer einer Tür. Der Server nennt seinen Port meist, wenn er startet. Wenn Ihrer 1234 sagt, geben Sie `http://127.0.0.1:1234` ein.

Drei Formen sind erlaubt. Ersetzen Sie `PORT` durch eine Zahl von 1 bis 65535:

- `http://127.0.0.1:PORT`
- `http://localhost:PORT`
- `http://[::1]:PORT`

Lassen Sie jeden Pfad wie `/v1` und den Schrägstrich am Ende weg. Modelshot ergänzt den Rest. Eine Adresse auf einem anderen Computer oder im Internet wird abgewiesen, ebenso `https`. Eine Meldung, die mit **Die Serveradresse muss aus http://** beginnt, zeigt dann ein Beispiel für eine richtige.

Um die Adresse zu prüfen, wählen Sie **Modelle laden**. Wenn eine Liste erscheint, antwortet der Server. Siehe [Modelle eines Anbieters](#models-of-a-provider).

Die Adresse gehört zu ihrem Anbieter. Wenn Sie einen anderen Anbieter wählen, verschwindet sie aus dem Formular und kommt zurück, wenn Sie wieder zu ihm wechseln.

| Standard | Erlaubt | Mit „Als Standard speichern“ gemerkt | Im Snapshot gespeichert |
| --- | --- | --- | --- |
| Die übliche Adresse | Eine Adresse auf diesem Computer | Ja | Nur, wenn Sie eine eintippen |

Im Terminal verwenden Sie `modelshot snapshot --endpoint URL`.

### Max. Ausgabe-Token

Die längste Antwort, die das Modell auf eine Frage geben darf, in Token gezählt. Der Wert begrenzt, wie viel jede Antwort kosten kann, und schneidet eine Antwort ab, die zu lang wird.

Ein Token ist ein Wort oder ein Stück davon. Im Englischen sind das etwa vier Buchstaben, 512 Token sind also etwa 2.000 Buchstaben. Die meisten Antworten hier sind viel kürzer.

Eine Antwort, die das Ausgabelimit erreicht, erhält den Status **Abgeschnitten**. Modelshot behält den Text, gibt ihm aber keine Bewertung.

Erhöhen Sie das Limit, wenn Sie diesen Status sehen. Das geschieht oft bei Modellen, die vor dem Antworten nachdenken, weil viele Anbieter das verborgene Nachdenken als Ausgabe zählen. Ein solches Modell kann das ganze Limit verbrauchen und gar keinen Text liefern. Versuchen Sie es in diesem Fall mit 4096.

Ein höheres Limit erhöht auch den Betrag, den ein Durchlauf höchstens kosten kann. Die Seite zum Prüfen zeigt das Limit mal die Zahl der Anfragen als **Ausgabe-Token höchstens**.

Die Tasten ändern den Wert in Schritten von 128.

| Standard | Erlaubt | Mit „Als Standard speichern“ gemerkt | Im Snapshot gespeichert |
| --- | --- | --- | --- |
| 512 | 1 bis 32.768 | Ja | Ja |

Im Terminal verwenden Sie `modelshot snapshot --max-output-tokens 2048`.

### Neuversuche

Wie oft Modelshot dieselbe Frage nach einem vorübergehenden Fehler noch einmal senden darf. Es wiederholt eine Frage nie, weil die Antwort falsch war.

Ein Neuversuch folgt auf eine verlorene Verbindung, eine Zeitüberschreitung, eine Antwort, dass Sie zu viele Anfragen gesendet haben, oder einen Fehler im Server. Der erste wartet eine halbe Sekunde, der zweite eine Sekunde und der dritte zwei Sekunden. Wenn der Anbieter eine längere Pause verlangt, wartet Modelshot so lange. Eine Pause von mehr als 30 Sekunden oder eine, die länger ist als Ihr [Zeitlimit](#timeout), beendet stattdessen den Durchlauf.

Verwenden Sie 1 oder 2 bei einer Verbindung oder einem Anbieter, der ab und zu ausfällt. Behalten Sie 0, wenn Ihnen eine fehlende Antwort lieber ist als eine zweite Anfrage. Das Ergebnis zeigt, wie viele Neuversuche genutzt wurden.

> Eine fehlgeschlagene Anfrage kann trotzdem in Rechnung gestellt werden, und ebenso jeder Neuversuch.

Neuversuche zählen auch zu [Max. Anfragen](#max-requests).

Nach drei gleichen Fehlern hintereinander, über alle Fragen hinweg, stoppt der Durchlauf, und die restlichen Fragen werden als **Nicht gesendet** aufgeführt. Neuversuche zählen dabei mit. Eine ungültige, verweigerte oder abgeschnittene Antwort zählt nicht. Bei 2 oder 3 Neuversuchen beendet eine einzige Frage, die immer wieder auf dieselbe Weise fehlschlägt, den Durchlauf.

Ein Wert unter [Stopp ab gemeldeten Kosten (USD)](#stop-after-reported-usd) schaltet Neuversuche aus.

| Standard | Erlaubt | Mit „Als Standard speichern“ gemerkt | Im Snapshot gespeichert |
| --- | --- | --- | --- |
| 0 | 0 bis 3 | Nein | Ja |

Im Terminal verwenden Sie `modelshot snapshot --retries 2`.

### Zeitlimit

Wie viele Sekunden Modelshot auf eine Antwort wartet. Eine Antwort, die länger dauert, geht verloren und zählt als fehlend, nicht als falsch.

Das Feld heißt **Zeitlimit (s)**. Modelshot verlangt die ganze Antwort in einem Stück. Eine Antwort beginnt deshalb meist erst einzutreffen, wenn sie vollständig ist. Wenn bis zum Ablauf der Zeit keine Antwort begonnen hat oder wenn eine beginnt und dann so lange stockt, ist der Status **Zeitüberschreitung**. Ein Anbieter kann auch selbst eine Zeitüberschreitung melden.

Erhöhen Sie den Wert für ein langsames lokales Modell oder für ein Modell, das vor dem Antworten lange nachdenkt. Wenn mehrere Antworten den Status **Zeitüberschreitung** haben, versuchen Sie es mit 300. Ein Modell auf Ihrem eigenen Computer kann auch für die erste Frage mehr Zeit brauchen, solange es lädt.

Mit einem langen Zeitlimit dauert ein Durchlauf mit einer toten Verbindung länger. Nach drei Zeitüberschreitungen hintereinander stoppt der Durchlauf.

Ein Anbieter kann eine Antwort, auf die Sie nicht mehr warten, trotzdem fertigstellen und in Rechnung stellen.

Die Tasten ändern den Wert in Schritten von 10.

| Standard | Erlaubt | Mit „Als Standard speichern“ gemerkt | Im Snapshot gespeichert |
| --- | --- | --- | --- |
| 90 | 1 bis 900 Sekunden | Nein | Ja |

Im Terminal verwenden Sie `modelshot snapshot --timeout-seconds 180`.

### Temperatur

Steuert, wie stark ein Modell seine Wortwahl variiert. Bei niedrigen Werten ähneln sich die Antworten auf dieselbe Frage mehr, bei hohen Werten unterscheiden sie sich stärker.

Lassen Sie das Feld leer. Es zeigt dann **Standard**, Modelshot sendet keine Temperatur, und der Anbieter entscheidet. Das ist richtig, wenn Sie das Modell so sehen wollen, wie die meisten es verwenden.

Geben Sie `0` ein, wenn die Antworten so wenig variieren sollen, wie das Modell es zulässt. Das ist keine Garantie. Viele Modelle können auch bei 0 verschieden antworten.

Manche Modelle lehnen eine Temperatur ab. Dann schlagen die Anfragen mit **Fehler beim Anbieter** fehl. Modelshot ändert den Wert nie von selbst, um das zu vermeiden. Leeren Sie das Feld und starten Sie den Durchlauf noch einmal.

Behalten Sie für Snapshots, die Sie vergleichen wollen, denselben Wert bei. Eine geänderte Temperatur kann den Score ändern, ohne dass sich am Modell etwas geändert hat.

Verwenden Sie für Dezimalzahlen einen Punkt, wie in `0.7`. Bei einem Wert, der nicht verwendet werden kann, erscheint eine dieser Meldungen:

- **Die Temperatur muss eine Zahl von 0 bis 2 sein.**
- **Die Temperatur muss zwischen 0 und 2 liegen.**
- **Anthropic akzeptiert eine Temperatur zwischen 0 und 1.**

| Standard | Erlaubt | Mit „Als Standard speichern“ gemerkt | Im Snapshot gespeichert |
| --- | --- | --- | --- |
| Standard, nicht gesendet | 0 bis 2, bei Anthropic 0 bis 1 | Nein | Ja |

Im Terminal verwenden Sie `modelshot snapshot --temperature 0`.

### Top-p

Beschränkt ein Modell auf seine wahrscheinlicheren Wörter. Ein niedriger Wert schließt ungewöhnliche Wörter aus, und 1 lässt alle zu.

Bei jedem Schritt hat ein Modell eine Liste möglicher nächster Wörter, jedes mit einer Wahrscheinlichkeit. Mit `0.9` wählt es nur unter den wahrscheinlichsten Wörtern, die zusammen 90 % ausmachen.

Lassen Sie das Feld leer. Es zeigt dann **Standard**, Modelshot sendet keinen Wert, und der Anbieter entscheidet.

Wenn Sie beeinflussen wollen, wie verschieden die Antworten sind, ändern Sie die [Temperatur](#temperature) oder diesen Wert, aber nicht beide. Sonst können Sie nicht sagen, welcher von beiden gewirkt hat. Manche Modelle lehnen einen davon ab oder beide zusammen, und dann schlagen die Anfragen fehl.

Behalten Sie für Snapshots, die Sie vergleichen wollen, denselben Wert bei.

Verwenden Sie für Dezimalzahlen einen Punkt. Bei allem anderen erscheint **Der Top-p-Wert muss eine Zahl von 0 bis 1 sein.** oder **Der Top-p-Wert muss zwischen 0 und 1 liegen.**

| Standard | Erlaubt | Mit „Als Standard speichern“ gemerkt | Im Snapshot gespeichert |
| --- | --- | --- | --- |
| Standard, nicht gesendet | 0 bis 1 | Nein | Ja |

Im Terminal verwenden Sie `modelshot snapshot --top-p 0.9`.

### Denkaufwand

Sagt manchen Modellen, wie lange sie vor der Antwort nachdenken sollen. Mehr Aufwand kann schwierigere Fragen lösen, dauert aber länger und verbraucht meist mehr bezahlte Token.

Das Feld erscheint nur bei **OpenAI**, **OpenRouter** und **Lokaler Server**. Bei den anderen Anbietern sendet Modelshot keinen Denkaufwand, auch wenn noch ein früherer Wert im Formular steht oder ein [Einstellungsprofil](#settings-profiles) einen enthält.

- **Standard** sendet nichts, und der Anbieter entscheidet.
- **minimal**, **low**, **medium**, **high** und **xhigh** verlangen immer mehr Nachdenken.

Nicht jedes Modell kennt diese Einstellung, und nicht jedes kennt alle fünf Wörter. Wenn Ihres sie nicht kennt, kann der Anbieter die Anfrage abweisen oder die Einstellung ignorieren. Modelshot kann nicht feststellen, ob sie ignoriert wurde.

Das verborgene Nachdenken kann zum [Ausgabelimit](#output-token-cap) zählen. Wenn Sie mehr Aufwand wählen und Antworten **Abgeschnitten** werden, erhöhen Sie das Ausgabelimit. Wenn sie den Status **Zeitüberschreitung** erhalten, erhöhen Sie das [Zeitlimit](#timeout).

Zwei Snapshots mit verschiedenem Denkaufwand zeigen die Wirkung der Einstellung zusammen mit einer möglichen Änderung des Modells. Lassen Sie ihn gleich, wenn Sie ein Modell verfolgen wollen.

| Standard | Erlaubt | Mit „Als Standard speichern“ gemerkt | Im Snapshot gespeichert |
| --- | --- | --- | --- |
| Standard, nicht gesendet | Standard oder eine von fünf Stufen | Nein | Ja |

Im Terminal verwenden Sie `modelshot snapshot --reasoning-effort low`.

### System-Prompt

Eine Anweisung, die das Modell vor jeder Frage erhält, zum Beispiel eine Rolle oder eine Regel. So können Sie ein Modell in der Form testen, in der Sie es bei Ihrer eigenen Arbeit verwenden.

Lassen Sie das Feld leer, wenn Sie nur das Modell testen wollen. Füllen Sie es aus, wenn Ihre Anwendung immer dieselbe Anweisung sendet und Sie wissen wollen, wie das Modell damit zurechtkommt.

Eine Anweisung kann die Scores senken, ohne dass das Modell etwas falsch macht. Die Fragen verlangen genaue Formen, zum Beispiel nur eine Zahl. Wenn Ihr Text sagt „Erkläre deine Antwort immer“, können richtige Antworten die verlangte Form verfehlen.

Der Text wird mit jeder Frage gesendet und zählt jedes Mal zu den Eingabe-Token. Eine Anweisung von 400 Buchstaben fügt jeder Anfrage etwa 100 Token hinzu.

> Der ganze Text wird in jedem Snapshot gespeichert, lesbar für alle, die die Datei bekommen. Schreiben Sie keine Passwörter, Schlüssel oder privaten Daten hinein.

Die Seite zum Prüfen zeigt ihn noch einmal unter **Mit System-Prompt**.

Ein System-Prompt geht nur an den Anbieter, für den Sie ihn eingegeben haben. Wenn Sie einen anderen Anbieter wählen, verschwindet der Text aus dem Formular, und eine Zeile sagt zum Beispiel **Der System-Prompt war für einen anderen Anbieter bestimmt (Anthropic). OpenAI erhält ihn nicht.** Wählen Sie **Auch hierher senden**, wenn der andere Anbieter ihn haben darf. Wenn Sie zum ersten Anbieter zurückkehren, ist der Text wieder da.

Um einen System-Prompt für spätere Durchläufe aufzubewahren, schließen Sie ihn in ein [Einstellungsprofil](#settings-profiles) ein.

Bei einem zu langen Text erscheint **Der System-Prompt überschreitet 16 KiB.**

| Standard | Erlaubt | Mit „Als Standard speichern“ gemerkt | Im Snapshot gespeichert |
| --- | --- | --- | --- |
| Leer | Bis 16 KiB, etwa 16.000 Buchstaben | Nein | Ja |

Im Terminal verwenden Sie `modelshot snapshot --system TEXT` oder für einen längeren Text `--system-file FILE`.

### Als Standard speichern

Merkt sich die wichtigsten Angaben dieses Formulars, damit ein neuer Snapshot beim nächsten Start von Modelshot damit beginnt. Schlüssel und Autorisierungen werden dabei nie gespeichert.

| Gemerkt | Nicht gemerkt |
| --- | --- |
| Anbieter und Modell-ID | Schwierigkeit und Seed |
| Umfang des Benchmarks und Zusatzaufgaben | Neuversuche und Zeitlimit |
| Versuche pro Frage | Temperatur, Top-p und Denkaufwand |
| Max. Ausgabe-Token | System-Prompt und das gewählte Einstellungsprofil |
| Serveradresse, bei einem lokalen Server | Max. Anfragen und der Kostenstopp |

Nachdem Sie es gewählt haben, bestätigt eine Meldung: **Gespeichert: Modell, Serveradresse, Benchmark, Zusatzaufgaben, Versuche und max. Ausgabe-Token. Schlüssel und Autorisierungen werden nie gespeichert.**

Die Modell-ID darf nicht leer sein. Sonst sehen Sie **Geben Sie einen Modellnamen ein, bevor Sie diese Werte als Standard speichern.**, und es wird nichts gespeichert.

Um mehrere Modelle oder Einstellungen wie die Temperatur aufzubewahren, verwenden Sie [Gespeicherte Modelle](#saved-models) und [Einstellungsprofile](#settings-profiles). Ein API-Schlüssel wird nur mit seinem eigenen Kästchen gespeichert. Siehe [Schlüssel speichern](#remember-a-key).

Die Auswahl kommt in die Datei `preferences.json` in Ihrem [Datenordner](#data-folder). Die Befehlszeile verwendet dieselbe Datei.

Die Schaltfläche steht am Ende von **Erweiterte Einstellungen**. Sie fehlt, wenn Sie einen eigenen Benchmark verwenden, bei einer erneuten Befragung oder einem Zeitplan und solange die Datei mit den Einstellungen beschädigt ist. Siehe [Beschädigte Einstellungen](#damaged-preferences).

Im Terminal speichert `modelshot config --provider PROVIDER --model MODEL` diese Werte, und `modelshot config` zeigt sie.

### Fragen in einem Durchlauf

Ein mitgelieferter Benchmark testet sechs Fähigkeiten, und zu jeder Frage gibt es eine bekannte Antwort. Die Hälfte der Fragen kommt bei jeder erneuten Befragung wieder, die andere Hälfte ist jedes Mal neu. Vor dem Start können Sie alle lesen.

Die einen heißen **Wiederholte Fragen**. Sie bleiben Wort für Wort gleich, deshalb lässt sich jede Antwort mit der früheren vergleichen. Die anderen heißen **Neue Fragen**. Sie zeigen, ob ein Ergebnis auch bei Fragen gilt, die im früheren Snapshot nicht vorkamen. Der Bereich neben dem Formular stellt sie als gefüllte und leere Zellen dar.

Die sechs Fähigkeiten wechseln sich ab:

- **Rust-Iteratoren** fragt, was einige Zeilen eines Programms ausgeben.
- **Rechnen mit ganzen Zahlen** verlangt eine Rechnung. In Stufe 3 heißt es **Lagerbewegungen** und verfolgt den Bestand eines Lagers über acht Tage.
- **Reihenfolge** fragt nach der Reihenfolge einiger Buchstaben und gibt dazu Hinweise.
- **JSON-Vorgaben** verlangt, eine Liste zu filtern, zu sortieren und in einer genau vorgegebenen Form zurückzugeben.
- **Suche in zwei Schritten** verlangt, in einem langen Text über eine zweite Tabelle einen Wert zu finden.
- **Erfundene Richtlinie** verlangt, erfundene Regeln auf einen Fall anzuwenden.

Die Zahlen, Texte und Regeln werden erzeugt. Wissen über die Welt hilft deshalb nicht.

Zuerst kommen alle wiederholten Fragen, dann alle neuen. Modelshot sendet immer nur eine Frage und wartet auf die Antwort. Jede Anfrage enthält eine einzige Frage. Das Modell sieht weder die anderen Fragen noch seine früheren Antworten.

**Fragen ansehen** öffnet die Liste. Bei einem Cloud-Anbieter oder lokalen Server mit einem mitgelieferten Benchmark steht es auf der Seite zum Prüfen, unter **Fragen und Details der Anfrage**. Die erste Zeile fasst den Plan zusammen, zum Beispiel **12 Fragen · Stufen 1/2/3 · 6 wiederholt (2/2/2) · 6 neu (2/2/2) · 12 geplante Versuche**. Die Zahlen in Klammern zählen die Fragen der Stufen 1, 2 und 3.

Darunter steht jede Frage mit ihrem Namen, etwa `replay-001`, ihrer Fähigkeit und ihrem vollständigen Text. **Ganzen Text anzeigen** oder eine Schaltfläche, die die Zahl der Zeilen nennt, öffnet einen langen Text, und **Weniger anzeigen** schließt ihn. Was Sie sehen, wird genau so gefragt. Wenn Sie das Formular ändern, können sich die Fragen ändern. Die erwarteten Antworten werden nicht angezeigt.

Bei einem Zeitplan heißt die Liste **Details zum Benchmark**. Dort steht **Wiederholte Fragen bleiben gleich. Neue Fragen werden beim Start jedes Durchlaufs ausgewählt.** Bei einem mitgelieferten Benchmark zeigt sie nur die wiederholten Fragen. Bei einem eigenen Benchmark zeigt sie jede Variante, die ein Durchlauf stellen kann.

Die Fragen Ihres eigenen Benchmarks sind die in seiner Datei. Siehe [Mehrere Varianten einer Frage](#several-versions-of-a-question).

Im Terminal gibt `modelshot snapshot --dry-run --show-questions` die Fragen aus und sendet nichts.

### Wohin die Prompts gehen

Zeigt, wer Ihre Fragen erhält, bevor etwas gesendet wird. Ein Prompt ist der Text, der an ein Modell gesendet wird. Wer ihn erhält, hängt nur vom Anbieter ab, den Sie wählen.

Das Formular teilt die Anbieter in zwei Gruppen. Die unter **Cloud** sind Onlinedienste, und für sie gilt **kann Ihr Konto belasten**. Die unter **Auf diesem Computer** brauchen keinen API-Schlüssel. Der Bereich neben dem Formular sagt es dann für Ihre Auswahl:

| Was der Bereich sagt | Anbieter | Wer die Fragen erhält |
| --- | --- | --- |
| **Bleibt auf diesem Computer** | Simulation | Niemand. Die Antworten sind vorgefertigt. Es wird nichts gesendet und nichts in Rechnung gestellt. |
| **Sie sammeln die Antworten** | Manueller Import | Wem auch immer Sie sie geben. Modelshot sendet nichts. Was Sie in einen Chat einfügen, geht an den Dienst dahinter. |
| **Geht an einen Server auf diesem Computer** | Ollama, lokaler Server | Nur dieser Server. Er könnte den Text ins Internet weitergeben, zum Beispiel, wenn er Cloud-Modelle anbietet. Modelshot kann das nicht sehen. Verwenden Sie also einen Server, dem Sie vertrauen. |
| **Geht an Anthropic** oder der Name eines anderen Cloud-Anbieters | Cloud | Dieses Unternehmen, über eine verschlüsselte Verbindung zu seiner festen Adresse. OpenRouter gibt die Fragen an einen weiteren Betreiber weiter. |

Jede Anfrage an ein Modell enthält:

- die Modell-ID und den Text einer einzigen Frage
- Ihren [System-Prompt](#system-prompt), wenn Sie einen eingegeben haben
- das Ausgabelimit und die Temperatur, den Top-p-Wert oder den Denkaufwand, wenn Sie sie festgelegt haben
- Ihren [API-Schlüssel](#api-key), nur bei Cloud-Anbietern und nur für den Anbieter, zu dem er gehört

Die erwarteten Antworten, die Bewertungsregeln, die verborgenen Tests und die Seeds werden nie an das Modell gesendet, das Sie testen. Wenn Sie später eine [KI-Beurteilung](#ai-judge) starten, erhält dieses zweite Modell eine Freitextantwort mit ihrer Frage, der erwarteten Antwort und den Regeln. Kein Server von Modelshot erhält die Fragen, Antworten oder Schlüssel eines Durchlaufs.

Andere Anfragen enthalten keine Frage:

- **Modelle laden** fragt einen Anbieter oder lokalen Server nach seiner Liste der Modelle. An einen Cloud-Anbieter wird dabei Ihr Schlüssel gesendet. Siehe [Modelle eines Anbieters](#models-of-a-provider).
- Bei **OpenRouter** fragt Modelshot möglicherweise ein zweites Mal, um die Kosten einer Anfrage zu erfahren.
- Bei **Ollama** fragt es vor und nach einer Frage nach der Liste der installierten Modelle.
- Der [Marktplatz](#marketplace-page) lädt seine öffentliche Liste und einen Benchmark, wenn Sie ihn dort lesen oder herunterladen. Dabei wird kein Schlüssel gesendet.
- Mit einem [Konto auf dem Marktplatz](#marketplace-account) geht das, was Sie veröffentlichen, bewerten, schreiben oder melden, dorthin, sobald Sie auf die Schaltfläche klicken, die es sendet. Ein veröffentlichter Benchmark ist mit allen Fragen und Antworten öffentlich.

Im Terminal fügen Sie `modelshot snapshot` die Option `--dry-run` hinzu und lesen die Zeile, die mit `Goes to` beginnt. Es wird nichts gesendet.

### Codeausführung

Lässt Modelshot Programme, die das Modell geschrieben hat, in einem geschlossenen Container ausführen, damit sie bewertet werden können. Ohne diese Option werden die Programme ohne Bewertung gespeichert.

Nur die Zusatzaufgabe **Rust-Programm** verlangt solche Programme. Siehe [Zusatzaufgaben](#extra-tasks). Das Kästchen steht bei **Simulation** neben dem Formular, wenn der Benchmark diese Aufgabe hat, und bei **Manueller Import** immer, weil ein Antwortbogen solche Programme enthalten kann. Bei den anderen Anbietern und bei jedem Zeitplan steht es auf der Seite zum Prüfen, wenn der Benchmark die Aufgabe hat.

Das Kästchen **Rust-Programme nur mit geprüften Docker-Limits ausführen** ist bei jedem Start leer. Das Häkchen verschwindet auch, wenn Sie die Seite verlassen, ein Limit oder den Schlüssel ändern oder einen Durchlauf starten. Es wird nie gespeichert.

Ein Programm, das ein Modell geschrieben hat, kann alles Mögliche enthalten. Deshalb führt Modelshot nie eines direkt auf Ihrem Computer aus. Es braucht dafür Docker, ein eigenes Programm, das Software in Containern ausführt, die von Ihren Dateien abgeschlossen sind. So bereiten Sie es vor:

1. Installieren Sie Docker auf diesem Computer, mit Linux-Containern. Ein Docker auf einem anderen Computer wird abgewiesen.
2. Laden Sie das eine Image herunter, das Modelshot annimmt. Ein Image ist der fertige Inhalt eines Containers. Modelshot lädt es nie von selbst herunter.
3. Prüfen Sie das Ergebnis mit `modelshot sandbox`. Der Befehl nennt das Image und sagt dann `Docker prerequisites available` oder `sandbox unavailable` mit einer Liste dessen, was er braucht.

```sh
digest=996ea1f6b13cbc7c6af06cca5e109a178aadc9717bfcd58ca64240f9bbc15e7c
docker pull rust@sha256:$digest
modelshot sandbox
```

Diese Zeilen sind für ein Terminal unter Linux oder macOS. Unter Windows schreiben Sie die lange Zahl direkt hinter `sha256:`.

Jedes Programm bekommt einen eigenen Container ohne Netzwerk und ohne Zugriff auf Ihre Dateien. Es darf einen Prozessor, 768 MiB Arbeitsspeicher, 15 Sekunden zum Kompilieren und 3 Sekunden zum Ausführen verwenden.

- Ein Programm, das sich nicht kompilieren lässt oder mit einem Fehler abbricht, erhält keine Punkte.
- Ein Programm, das zu lange braucht, erhält keine Bewertung. Bei der Antwort steht **Das Zeitlimit der Sandbox wurde überschritten. Kein Score für die Richtigkeit.**
- Wenn das Kästchen leer war, wird das Programm ohne Bewertung gespeichert. Bei der Antwort steht **Das Ausführen von Code war für diesen Durchlauf nicht erlaubt, deshalb wurde dieses Programm gespeichert und nicht ausgeführt.**
- Wenn Docker nicht bereit war, gibt es ebenfalls keine Bewertung. Bei der Antwort steht **Es war keine sichere Sandbox verfügbar, deshalb wurde dieses Programm nicht ausgeführt. Die Diagnose nennt, was dafür nötig ist.**

**Tests und Diagnose** unter der Antwort enthält die Einzelheiten. Wenn Docker nicht bereit war, steht dort, was Modelshot braucht. Bei einem Programm, das gelaufen ist, stehen dort alle Tests. Danach führt Modelshot das Programm noch einmal mit kleinen Eingaben aus, um ein einfaches Beispiel für einen Fehler zu finden. Das ändert den Score nicht.

Entscheiden Sie sich vor dem Durchlauf. Ein Programm, das gespeichert wurde, ohne zu laufen, kann später nicht ausgeführt werden. Dann kann es nur noch eine Person bewerten. Siehe [Antwort beurteilen](#review-an-answer).

> Ein Container ist keine perfekte Barriere. Er teilt den Kern seines Systems mit anderen Programmen, und niemand hat diesen Schutz unabhängig zertifiziert. Lassen Sie das Kästchen im Zweifel leer.

Im Terminal sagt `modelshot sandbox`, ob hier Programme laufen können, und `modelshot snapshot --execute-code` führt sie für einen einzigen Snapshot aus.

### Manueller Import

Für Antworten, die Sie selbst sammeln, zum Beispiel aus einem Chat oder einem Programm, das Modelshot nicht erreichen kann. Modelshot schreibt die Fragen in eine Datei, Sie tragen die Antworten ein, und Modelshot bewertet sie.

1. Wählen Sie **Manueller Import** und einen Benchmark. **Schnell** heißt, dass Sie 12 Antworten sammeln.
2. Wählen Sie **Antwortbogen vorbereiten…** und speichern Sie die Datei. Das Fenster beginnt im Ordner `exports` und schlägt den Namen `answers.json` vor. Eine zweite Datei, `answers.json.private.json`, entsteht daneben.
3. Öffnen Sie `answers.json` in einem Texteditor. Geben Sie dem Modell immer nur einen `prompt`, am besten jeden in einem neuen Chat, damit frühere Antworten nicht helfen.
4. Setzen Sie jede Antwort in doppelten Anführungszeichen an die Stelle von `null`. Speichern Sie die Datei.
5. Kehren Sie zum Formular zurück, wählen Sie **Manueller Import**, füllen Sie **Modellname** aus und wählen Sie **Antworten importieren…**. Wählen Sie `answers.json` aus.

Ein ausgefüllter Eintrag sieht so aus:

```json
{
  "task": "replay-001",
  "attempt": 1,
  "prompt": "The question, already filled in",
  "answer": "First line\nSecond \"quoted\" line"
}
```

Schreiben Sie einen Zeilenumbruch als `\n`, ein doppeltes Anführungszeichen als `\"` und einen umgekehrten Schrägstrich als `\\`. Lassen Sie `null` stehen, wo Sie keine Antwort haben. Dort steht dann der Status **Fehlt**, und es gibt keine Bewertung. Leere Anführungszeichen zählen als Antwort und werden als falsch bewertet.

Ändern Sie sonst nichts in der Datei, weder die Reihenfolge noch die Fragen. Eine Antwort kann bis zu 32 KiB lang sein.

> Die Datei, die auf `.private.json` endet, enthält die erwarteten Antworten. Lassen Sie sie im selben Ordner wie den Antwortbogen, und geben Sie sie nie dem Modell oder jemandem, der antwortet.

Die Fragen kommen aus diesen beiden Dateien, nicht aus dem, was das Formular beim Import zeigt. Wenn der Antwortbogen ein Programm enthält, das bewertet werden soll, setzen Sie vor dem Import das Häkchen dafür. Siehe [Codeausführung](#code-execution).

Meldungen, die Sie sehen können:

- **Antwortbogen gespeichert. Behalten Sie die Begleitdatei .private.json auf diesem Computer und geben Sie nur einzelne Prompts weiter.** Der Antwortbogen ist fertig.
- **ist bereits vorhanden. Wählen Sie einen neuen Dateinamen, um das Original zu behalten.** Es wurde nichts geschrieben.
- **passt nicht zu Frage, Prompt oder Versuch oder enthält eine Antwort über 32 KiB.** Der Anfang des Satzes nennt den Eintrag, den Sie korrigieren müssen.
- **ungültiges JSON oder unerwarteter Feldtyp** und eine Zeilennummer weisen auf einen Schreibfehler hin, oft ein fehlendes doppeltes Anführungszeichen oder ein Zeilenumbruch, der nicht als `\n` geschrieben ist.
- **Der Antwortbogen braucht die Datei** und ein Name, der auf `.private.json` endet, heißen, dass die zweite Datei nicht im selben Ordner wie der Antwortbogen liegt.
- **die private Begleitdatei im selben Ordner gehören nicht zusammen** heißt, dass die beiden Dateien von verschiedenen Antwortbögen stammen. Verwenden Sie die zwei, die zusammen gespeichert wurden.
- **hat 11 statt 12 Einträge** heißt, dass ein Eintrag entfernt oder hinzugefügt wurde.

Modelshot kann nicht prüfen, von wem die Antworten stammen. Um einen solchen Snapshot zu wiederholen, wählen Sie **Erneut befragen** und bereiten Sie dort einen Antwortbogen vor. Mit einem Zeitplan geht das nicht.

Im Terminal schreibt `modelshot prepare --out FILE` den Antwortbogen, und `modelshot import FILE --model NAME` liest ihn.

## Prüfen und starten

### Vor dem Senden prüfen

Die letzte Seite vor einem Durchlauf. Sie zeigt, wie viele Anfragen und Token er höchstens verbrauchen kann. Keine Frage verlässt diesen Computer, bevor Sie die Schaltfläche darauf wählen.

Sie kommen mit **Plan prüfen** oder **Zeitplan prüfen** hierher. Die Seite erscheint bei Cloud-Anbietern und lokalen Servern und bei jedem Zeitplan. Ein einzelner Snapshot aus einer Simulation startet ohne sie, ebenso der [manuelle Import](#manual-import). Oben steht der Hinweis **Noch wurde keine Frage gesendet**. **Zurück** führt zum Formular, und alles, was Sie eingegeben haben, ist noch da.

Unter dem Modell und seinem Anbieter stehen drei Mengen. Das sagen sie bei **Schnell**:

- **12 Anfragen höchstens** ist die Zahl der Fragen mal die Zahl der Versuche. Jeder Neuversuch, den Sie erlauben, fügt dieselbe Zahl noch einmal hinzu, bei 1 Neuversuch sind es also 24. [Max. Anfragen](#max-requests) kann sie senken.
- **6.144 Ausgabe-Token höchstens** ist diese Zahl mal das [Ausgabelimit](#output-token-cap). Die meisten Antworten sind viel kürzer.
- **Eingabe-Token** ist eine Schätzung dessen, was gesendet wird, mit Ihrem System-Prompt und allen möglichen Neuversuchen. Sie rechnet vier Byte Text, etwa vier Buchstaben im Englischen, als ein Token. Die wirkliche Zahl kann abweichen, vor allem bei Code und bei anderen Sprachen. Ein Anfragelimit senkt diese Zahl nicht.

Ein Zeitplan zeigt die Zahl der Durchläufe, die Anfragen aller Durchläufe zusammen und die Ausgabe-Token eines einzelnen Durchlaufs. Die geschätzte Eingabe eines Durchlaufs steht unter **Fragen und Details der Anfrage**. Ein simulierter Zeitplan zeigt **0 Anfragen**, weil nichts gesendet wird.

Modelshot zeigt keinen Preis, weil es die Preise eines Anbieters nicht kennt. Um grob zu schätzen, was es höchstens kosten kann, suchen Sie dort die Preise für Eingabe und Ausgabe. Multiplizieren Sie jede Token-Menge mit ihrem eigenen Preis und zählen Sie beides zusammen. Bei einem Zeitplan multiplizieren Sie die Summe mit der Zahl der Durchläufe.

Der Rest der Seite:

- **Ziel** ist die Adresse eines lokalen Servers.
- **Limits** enthält [Max. Anfragen](#max-requests) und bei OpenRouter [Stopp ab gemeldeten Kosten (USD)](#stop-after-reported-usd). Beides können Sie hier ändern.
- **Mit System-Prompt** zeigt Ihre Anweisung vollständig. Die Zeile gibt es nur, wenn Sie eine geschrieben haben.
- **Fragen und Details der Anfrage** zeigt die Einstellungen und jede Frage. Siehe [Details der Anfrage](#request-details).

Der Bereich daneben hängt vom Anbieter ab:

- **Autorisieren** gibt es bei Cloud-Anbietern. Dort geben Sie Ihren Schlüssel und Ihre Autorisierung. Siehe [Durchlauf autorisieren](#authorize-a-run).
- **Bereit** gibt es bei lokalen Servern und Simulationen. Dort steht, wohin die Fragen gehen. Bei einem lokalen Server steht dort auch **Genaue Kosten nicht verfügbar.** Modelshot kann nicht sehen, ob dieser Server die Fragen an einen kostenpflichtigen Dienst weitergibt.
- **Codeausführung** erscheint, wenn der Benchmark Programme enthält. Siehe [Codeausführung](#code-execution).

**Snapshot aufnehmen** startet den Durchlauf, und **Zeitplan starten** startet einen Zeitplan. Wenn ein roter Kasten ein Problem erklärt, steht im Bereich **Beheben Sie das Problem neben diesem Bereich, um fortzufahren.** Korrigieren Sie das Limit auf dieser Seite, oder wählen Sie **Zurück** und korrigieren Sie das Formular.

Im Terminal fügen Sie `modelshot snapshot`, `modelshot recheck` oder `modelshot watch` die Option `--dry-run` hinzu. Der Befehl gibt den Plan aus und sendet nichts.

### Max. Anfragen

Die größte Zahl von Anfragen, die ein Durchlauf senden darf. Ist sie erreicht, endet der Durchlauf. Geld begrenzt sie nicht, denn jede Anfrage kann einen anderen Betrag kosten.

Das Feld steht auf der Seite zum Prüfen unter **Limits**. Lassen Sie es leer, um jede Frage zu stellen. Es zeigt dann **Gesamter Plan**.

Geben Sie für einen ersten Test eine kleine Zahl ein. Mit `2` sendet Modelshot zwei Anfragen, und Sie erfahren, ob der Schlüssel, das Modell und die Einstellungen funktionieren. Die anderen Fragen stehen in der Liste mit **Eigenes Limit erreicht**, und der Snapshot erhält die Kennzeichnung **Unvollständig**.

Wenn die Zahl für den ganzen Plan zu klein ist, sagt ein roter Kasten, wie weit sie reicht, zum Beispiel **UNVOLLSTÄNDIG · Höchstens 2/12 Fragen (2 wiederholt + 0 neu), 2/12 Versuche. Neuversuche verbrauchen Anfragen. Ein Anfragelimit begrenzt die Kosten nicht.** Sie können trotzdem starten. Die wiederholten Fragen, die bei jeder erneuten Befragung wiederkommen, werden zuerst gestellt.

Jeder [Neuversuch](#retries) zählt als eine Anfrage. Ein Durchlauf kann das Limit deshalb auch ohne diesen Kasten erreichen. Bei einem Zeitplan gilt die Zahl für jeden einzelnen Durchlauf und nicht für alle zusammen.

Eine erneute Befragung und ein Zeitplan beginnen mit der Zahl des Snapshots, den sie wiederholen. Leeren Sie das Feld also nach einem Test. Auch ein [Einstellungsprofil](#settings-profiles) kann die Zahl enthalten. Eine Änderung auf der Seite zum Prüfen entfernt Ihre Autorisierung.

Bei einer falschen Eingabe erscheint **„Max. Anfragen“ muss eine positive ganze Zahl sein.** oder **Der Wert für „Max. Anfragen“ muss mindestens 1 sein.**

| Standard | Erlaubt | Mit „Als Standard speichern“ gemerkt | Im Snapshot gespeichert |
| --- | --- | --- | --- |
| Leer, der gesamte Plan | Eine ganze Zahl ab 1 | Nein | Ja |

Im Terminal verwenden Sie `modelshot snapshot --max-requests 20`.

### Stopp ab gemeldeten Kosten (USD)

Beendet einen Durchlauf, sobald die Kosten, die OpenRouter meldet, diesen Betrag in US-Dollar erreichen. Die letzte Anfrage kann ihn überschreiten. Es ist also ein Stopp und keine garantierte Obergrenze.

Das Feld steht auf der Seite zum Prüfen unter **Limits**. Es gibt es nur bei **OpenRouter**, weil kein anderer Anbieter die Kosten jeder Anfrage meldet.

Modelshot zählt die Kosten nach jeder Antwort zusammen. Mit `0.50` stoppt es vor der nächsten Frage, sobald 0,50 USD oder mehr gemeldet wurden. Die restlichen Fragen stehen in der Liste mit **Eigenes Limit erreicht**.

Der Durchlauf stoppt auch, wenn eine Kostenangabe fehlt oder wenn OpenRouter meldet, dass ein anderes Konto von Ihnen einen Teil bezahlt. Modelshot schätzt keinen Betrag. Zu einer fehlgeschlagenen Anfrage gibt es keine Kostenangabe, deshalb beendet schon ein einziger Fehler den Durchlauf. Ein höherer Betrag hilft dann nicht.

Ein Betrag an dieser Stelle schaltet [Neuversuche](#retries) aus.

Bei einem Zeitplan gilt der Betrag für alle Durchläufe zusammen, und auf der Seite steht **Der Kostenstopp in USD gilt für den gesamten Zeitplan.** Jeder Durchlauf beginnt mit dem, was die Durchläufe vor ihm übrig gelassen haben.

Eine erneute Befragung beginnt mit dem Betrag des Snapshots, den sie wiederholt. Stammt dieser aus einem Zeitplan, ist es der Restbetrag, mit dem sein Durchlauf begonnen hat. Er kann sehr klein sein. Auf der Seite steht dann **Dieser Betrag stammt aus der Vergleichsbasis. Bei einem Zeitplan ist das der Restbetrag für seinen letzten Durchlauf.** Prüfen Sie den Betrag, bevor Sie starten.

> Wenn Sie eine feste Obergrenze brauchen, legen Sie auch in Ihrem Konto beim Anbieter eine fest.

Bei einer falschen Eingabe erscheint **Der Kostenstopp muss ein positiver Betrag in USD sein.** oder **Der Kostenstopp muss größer als null USD sein.** Eine Änderung entfernt Ihre Autorisierung.

| Standard | Erlaubt | Mit „Als Standard speichern“ gemerkt | Im Snapshot gespeichert |
| --- | --- | --- | --- |
| Leer, kein Stopp | Mehr als 0, mit bis zu 18 Dezimalstellen | Nein | Ja, als **Kostenstopp** |

Im Terminal verwenden Sie `modelshot snapshot --stop-at 0.50`.

### Details der Anfrage

Führt die Einstellungen und Limits auf, die für die Anfragen gelten, und jede Frage. Lesen Sie es, um sicher zu sein, dass der Durchlauf das verwendet, was Sie wollten.

Öffnen Sie die Zeile **Fragen und Details der Anfrage** auf der Seite zum Prüfen:

- **Eingabe** ist die geschätzte Größe von allem, was gesendet werden kann, in Token, mit Ihrem System-Prompt und allen möglichen Neuversuchen. „Ohne zusätzliche Token des Anbieters“ heißt, dass die kleinen Zusätze nicht mitgezählt sind, die ein Anbieter um jede Frage legt.
- **Limits** zeigt das [Zeitlimit](#timeout), die [Neuversuche](#retries) und das Anfragelimit.
- **Kostenstopp** zeigt den Betrag, ab dem der Durchlauf stoppt, wenn Sie einen festgelegt haben. „Nach jeder Anfrage geprüft“ heißt, dass die Prüfung nach jeder Antwort stattfindet.
- **Temperatur**, **Top-p** und **Denkaufwand** erscheinen, wenn Sie sie festlegen.
- **Ausgabelimit** ist der Wert unter [Max. Ausgabe-Token](#output-token-cap).
- **Tools** sagt **Deaktiviert**. Das Modell kann über Modelshot weder im Internet suchen noch Programme ausführen.
- **Nicht festgelegt** nennt die Einstellungen, die nicht gesendet werden. Der Anbieter bestimmt sie und kann seine Wahl später ändern.

Um eine Einstellung zu ändern, wählen Sie **Zurück**. Auf dieser Seite lassen sich nur die Werte unter **Limits** ändern.

**Fragen ansehen** zeigt jede Frage vollständig. Bei einem Zeitplan heißt es **Details zum Benchmark** und zeigt nur, was vor dem Durchlauf bekannt sein kann. Bei einem mitgelieferten Benchmark sind das die Fragen, die wiederkommen, denn der Rest wird für jeden Durchlauf neu gezogen. Bei Ihrem eigenen Benchmark sehen Sie jede Variante seiner Fragen. Siehe [Fragen in einem Durchlauf](#questions-in-a-run).

Dieselben Einstellungen werden mit den Antworten gespeichert. Siehe [Modell und Einstellungen](#model-and-configuration).

Im Terminal gibt `modelshot snapshot --dry-run --show-questions` sie aus.

### Durchlauf autorisieren

Ihre Erlaubnis, die Fragen an einen Cloud-Anbieter zu senden und für die Antworten zu bezahlen. Modelshot fragt vor jedem Durchlauf oder Zeitplan danach und merkt sie sich nie.

Der Bereich **Autorisieren** auf der Seite zum Prüfen braucht zwei Dinge:

1. Einen Schlüssel unter **API-Schlüssel**. Wenn Sie für diesen Anbieter schon einen eingegeben oder gespeichert haben oder einer in der Umgebung steht, wird er verwendet. Die Zeile unter dem Feld sagt, welcher Schlüssel das ist. Siehe [API-Schlüssel](#api-key).
2. Ein Häkchen bei **Ich autorisiere das Senden dieser Prompts und die Zahlung für diesen Durchlauf.** Bei einem Zeitplan steht dort **Ich autorisiere das Senden von Prompts und die Zahlung für alle Durchläufe dieses Zeitplans.** Eine einzige Autorisierung gilt dann für jeden Durchlauf darin.

Die Schaltfläche bleibt grau, bis beides da ist. Die Zeile darunter nennt, was fehlt: **Ein API-Schlüssel fehlt noch.**, **Ihre Autorisierung fehlt noch.** oder **Ein API-Schlüssel und Ihre Autorisierung fehlen noch.**

Das Häkchen verschwindet, wenn Sie ein Limit oder den Schlüssel ändern oder die Seite verlassen. Setzen Sie es deshalb zuletzt.

Ein Hinweis sagt, was über die Kosten bekannt ist:

- Bei Anthropic, OpenAI und Google Gemini beginnt er mit **Genaue Kosten nicht verfügbar.** Sie melden nicht, was jede Anfrage kostet. Sehen Sie also auf der Abrechnungsseite Ihres Kontos nach.
- OpenRouter meldet die Kosten jeder Anfrage. Manche Angaben können fehlen, und verknüpfte Konten bei anderen Unternehmen können separat abrechnen.

> Modelshot kann nicht versprechen, was ein Durchlauf kosten wird. Legen Sie in Ihrem Konto beim Anbieter ein Ausgabenlimit fest, bevor Sie starten.

Wenn ein Zeitplan mit demselben Anbieter aktiv ist, steht im Bereich **Bis Sie ihn stoppen, verwendet der laufende Zeitplan eine eigene Kopie des Schlüssels, mit dem er gestartet wurde.** Eine Änderung des Schlüssels an dieser Stelle erreicht diesen Zeitplan nicht.

Lokale Server und Simulationen brauchen weder einen Schlüssel noch eine Autorisierung.

Im Terminal gibt `modelshot snapshot --allow-remote` die Erlaubnis nur für diesen Durchlauf. Hinter `modelshot watch` gilt sie für den ganzen Zeitplan.

### Laufender Durchlauf

Zeigt, wie weit ein Durchlauf ist, während das Modell antwortet. Sie können ihn jederzeit stoppen und behalten jede Antwort, die schon eingetroffen ist.

Die Seite zeigt den Anbieter, das Modell, eine Zelle für jede Antwort, **Antwort 5 von 12** und die bisher vergangene Zeit. Die Fragen werden einzeln gesendet. Die Seitenleiste und die Tastenkombinationen warten, bis der Durchlauf endet, außer **Handbuch** und F1. Beide öffnen dieses Handbuch neben dem Durchlauf. Das Fenster können Sie minimieren.

**Nach dieser Anfrage stoppen** beendet den Durchlauf. Eine Anfrage, die gerade läuft, kann noch zu Ende gehen, und ihre Antwort wird gespeichert. Bei einem Cloud-Anbieter kann sie Geld kosten. Wenn Modelshot gerade vor einem weiteren Versuch wartet, endet das Warten sofort, und es wird nichts mehr gesendet. Die Fragen, die nicht gestellt wurden, erhalten den Status **Abgebrochen**, und Sie lesen **Gestoppt. Die eingetroffenen Antworten sind in diesem Snapshot gespeichert.** Wenn keine eingetroffen ist, steht dort **Gestoppt, bevor eine Antwort eingetroffen ist. Der Snapshot führt alle Fragen als unbeantwortet auf.**

Wenn Sie das Fenster schließen, fragt Modelshot zuerst nach. **Schließen** stoppt dann den Durchlauf wie diese Schaltfläche, beendet auch einen aktiven Zeitplan und schließt das Fenster, sobald die Antworten gespeichert sind. Siehe [Modelshot schließen](#closing-modelshot).

Ein Durchlauf endet auch von selbst vorzeitig:

- nach drei gleichen Fehlern hintereinander, wenn sie **Zeitüberschreitung**, **Ratenlimit**, **Übertragungsfehler** oder **Fehler beim Anbieter** heißen. Jeder Neuversuch zählt mit.
- wenn der Anbieter den Schlüssel ablehnt oder eine Antwort ihn enthält
- wenn der Anbieter eine Pause von mehr als 30 Sekunden verlangt oder eine, die länger ist als Ihr Zeitlimit
- am Limit aus [Max. Anfragen](#max-requests) oder [Stopp ab gemeldeten Kosten (USD)](#stop-after-reported-usd)

In jedem dieser Fälle wird der Snapshot gespeichert, und jede Frage ohne Antwort hat einen Status, der den Grund nennt. Siehe [Status der Antworten](#response-statuses).

Wenn der Durchlauf endet, öffnet sich sein Ergebnis. Nach einer erneuten Befragung öffnet sich der Vergleich mit dem früheren Snapshot. Wenn keine Antwort vollständig eingetroffen ist, sagt eine rote Meldung **Keine Antwort konnte bewertet werden.** und nennt den Grund, zum Beispiel **Der Anbieter hat den API-Schlüssel nicht akzeptiert (HTTP 401).** Sie endet mit **Die Einzelheiten sind unter „Snapshots“ gespeichert.** Siehe [Anfragen schlagen fehl](#requests-fail).

Bei einem Cloud-Anbieter oder einem lokalen Server wird jede Antwort sofort in eine Datei geschrieben. Wenn der Computer ausfällt oder der Snapshot am Ende nicht gespeichert werden kann, können Sie die Antworten bis zu diesem Punkt wiederherstellen. Siehe [Unterbrochene, beschädigte und doppelte Dateien](#interrupted-damaged-and-duplicate-files).

Ein Durchlauf nach Zeitplan arbeitet dagegen im Hintergrund. Siehe [Aktiver Zeitplan](#active-schedule).

Im Terminal gibt jede Antwort eine Zeile aus, und Strg und C beenden den Durchlauf nach der laufenden Anfrage.

## Wiederholen und planen

### Erneut befragen

Stellt dem Modell die Fragen eines früheren Snapshots noch einmal und vergleicht die Antworten. So finden Sie heraus, ob ein Modell noch so antwortet wie vorher.

1. Öffnen Sie einen Snapshot und wählen Sie oben **Erneut befragen**.
2. Prüfen Sie **Zu befragendes Modell**. Meist lassen Sie es, wie es ist.
3. Wählen Sie **Plan prüfen** und fahren Sie fort wie bei einem neuen Snapshot. Ein Cloud-Anbieter braucht noch einmal Ihren Schlüssel und Ihre Autorisierung. Eine Simulation startet sofort mit **Snapshot aufnehmen**.
4. Wenn der Durchlauf endet, öffnet sich der Vergleich. Siehe [Zwei Snapshots vergleichen](#compare-two-snapshots).

Die [wiederholten Fragen](#words-used-in-the-app) werden Wort für Wort noch einmal gestellt. Die neuen Fragen sind andere, und keine davon kam in dem Snapshot vor, den Sie wiederholen. Ein Benchmark mit festen Fragen wiederholt sie alle.

Das zeigt die Seite **Modell erneut befragen**:

- **Zu wiederholende Fragen** nennt den Snapshot mit seinem Zeitpunkt und den Kennzeichnungen **Unvollständig** und **Simuliert**.
- **Zu befragendes Modell** sagt **Dasselbe Modell wie in der Vergleichsbasis.** oder **Nicht das Modell der Vergleichsbasis. Das Ergebnis vergleicht dann zwei Modelle.** Die Vergleichsbasis ist der Snapshot, den Sie wiederholen. Die Zeile sagt auch, ob Sie seinen System-Prompt weggelassen haben.
- Mit **Modell ändern** können Sie dieselben Fragen einem anderen Modell stellen. Bei einem Cloud-Anbieter steht darunter das Feld **API-Schlüssel**. Wenn Sie einen anderen Anbieter wählen, werden der Name des Modells, die [Serveradresse](#server-address) und der [System-Prompt](#system-prompt) des früheren Snapshots nicht mitgenommen. Um den Prompt auch beim anderen Anbieter zu verwenden, wählen Sie **Auch hierher senden**.
- **Erweiterte Einstellungen** beginnt mit den Einstellungen des früheren Snapshots, auch mit seinem System-Prompt. Lassen Sie alles, wie es ist, wenn Sie Änderungen am Modell sehen wollen und nicht Änderungen an den Einstellungen. **Seed für neue Fragen** bestimmt die neuen Fragen. Siehe [Seed](#seed).

Die Limits des früheren Snapshots stehen wieder auf der [Seite zum Prüfen](#review-before-sending), auch ein kleiner Wert bei [Max. Anfragen](#max-requests) aus einem Test. Den Benchmark, die Zusatzaufgaben, die Schwierigkeit und die Zahl der Versuche können Sie nicht ändern. Sonst ließen sich die beiden Snapshots nicht vergleichen.

Ihre Vergleichsbasis ändert sich, wenn der Durchlauf endet. Der Snapshot, den Sie wiederholt haben, wird dann als [Vergleichsbasis](#baseline) festgelegt, auch wenn Sie den Durchlauf vorzeitig gestoppt haben oder keine Antwort vollständig eingetroffen ist. Ein Beispiel oder eine Datei aus einem anderen Ordner behält diesen Platz nur, bis Sie Modelshot schließen. Wenn Sie diese Seite vor dem Durchlauf verlassen, mit **Neuen Snapshot beginnen** oder indem Sie eine andere Seite öffnen, kommt Ihre frühere Vergleichsbasis zurück. Ihr eigenes Formular für einen neuen Snapshot ist so, wie Sie es verlassen haben.

Wenn Sie in einem Vergleich **Erneut befragen** wählen, wird der Snapshot unter **Aktuell** wiederholt. Um jedes Mal an derselben Vergleichsbasis zu messen, öffnen Sie diesen Snapshot und befragen Sie das Modell dort erneut.

**Eine Simulation kann nicht mit einem echten Durchlauf verglichen werden.** erscheint, wenn Sie beides mischen. Sie können trotzdem starten, erhalten aber keinen Vergleich.

Ein Snapshot aus [manuellem Import](#manual-import) gibt Ihnen statt eines Durchlaufs einen neuen Antwortbogen. Bei Dateien aus der ersten Version von Modelshot gibt es **Erneut befragen** nicht.

Eine einzige erneute Befragung mit einem niedrigeren Score beweist nicht, dass sich das Modell geändert hat. Siehe [Bevor Sie Schlüsse ziehen](#before-you-conclude).

Im Terminal wiederholt `modelshot recheck SNAPSHOT` einen Snapshot. Auch `latest` und `baseline` sind Namen.

### Zeitplan

Wiederholt einen Snapshot in festen Zeitabständen, zum Beispiel eine Woche lang einmal am Tag. Das funktioniert nur, solange Modelshot geöffnet bleibt.

Ein Zeitplan ist nützlich bei einem Modell, auf das Sie angewiesen sind, denn eine Änderung zeigt sich, ohne dass Sie daran denken müssen. Öffnen Sie **Zeitplan** in der Seitenleiste, oder drücken Sie Strg und 3.

Wenn keine Vergleichsbasis festgelegt ist, fragt die Seite **Welcher Snapshot soll wiederholt werden?** Wählen Sie einen aus der Liste. Sie enthält Ihre 12 neuesten Snapshots, und Ihre Wahl wird als [Vergleichsbasis](#baseline) festgelegt. Einen älteren legen Sie zuerst auf der [Seite „Snapshots“](#snapshots-page) als Vergleichsbasis fest. **Datei auswählen…** nimmt einen Snapshot aus einem anderen Ordner. Er bleibt die Vergleichsbasis, bis Sie Modelshot schließen. Dieselbe Frage erscheint, wenn die festgelegte Vergleichsbasis aus der ersten Version von Modelshot stammt, denn sie lässt sich nicht wiederholen. Wenn es keinen gespeicherten Snapshot gibt, lesen Sie **Nehmen Sie zuerst einen Snapshot auf**.

Füllen Sie dann **Erneute Befragungen planen** von oben nach unten aus:

- **Zu wiederholende Fragen** zeigt die Vergleichsbasis. **Anderen auswählen** öffnet die Liste wieder, und **Aktuellen behalten** schließt sie.
- **Zu befragendes Modell** und **Modell ändern** funktionieren wie bei [Erneut befragen](#recheck).
- **Zeitplanung** hat drei Optionen: [Zeitabstand](#interval), [Anzahl der Durchläufe](#number-of-runs) und [Erster Durchlauf](#first-run).
- **Erweiterte Einstellungen** enthält die Einstellungen der Anfragen, bei Cloud-Anbietern und lokalen Servern. Sie beginnen mit denen der Vergleichsbasis.
- **Details zum Benchmark** zeigt die Fragen bei einer Simulation oder Ihrem eigenen Benchmark. In anderen Fällen steht es auf der Seite zum Prüfen.

Der Bereich daneben zählt die Fragen und zeigt den Plan, zum Beispiel **7 Durchläufe, einer pro Tag** und **Erster Durchlauf in 1 Tag, letzter in 7 Tagen.** Wählen Sie **Zeitplan prüfen**, prüfen Sie die Mengen und wählen Sie **Zeitplan starten**. Bei einem Cloud-Anbieter gelten eine Autorisierung und ein Schlüssel für den ganzen Zeitplan. Der Zeitplan behält seine eigene Kopie des Schlüssels im Arbeitsspeicher, bis er stoppt. Wenn Sie vor dem Start eine andere Seite öffnen, kehren das Modell und die Einstellungen zu denen der Vergleichsbasis zurück.

Jeder Durchlauf stellt die wiederholten Fragen noch einmal und wählt neue, die im Durchlauf davor nicht vorkamen. Er wird gespeichert wie jeder andere Snapshot. Ihre Vergleichsbasis bleibt gleich, Sie können also jeden Durchlauf mit ihr vergleichen.

Ein Zeitplan kann simulierte und echte Antworten nicht mischen. Die Seite nennt dann den Grund:

- **Die Vergleichsbasis ist eine Simulation. Nehmen Sie zuerst mit dem gewählten Anbieter (OpenAI) einen Snapshot auf und richten Sie dann dafür den Zeitplan ein.** In Klammern steht der Name Ihres Anbieters. **Snapshot aufnehmen** öffnet das Formular dafür, mit dem Modell, das Sie gewählt haben.
- **Die Vergleichsbasis enthält echte Antworten. Eine Simulation kann sie nicht wiederholen.** Wählen Sie ein echtes Modell oder einen anderen Snapshot, der wiederholt werden soll.

**Manuelle Importe können nicht nach Zeitplan laufen. Wählen Sie einen anderen Anbieter.** erscheint bei [manuellem Import](#manual-import).

> Ein Zeitplan endet, wenn Sie die App schließen. Modelshot installiert nichts, was im Hintergrund läuft, startet nicht von selbst und hält den Computer nicht wach. Schalten Sie den automatischen Ruhezustand aus, wenn ein Durchlauf pünktlich sein muss.

Wenn ein Zeitplan endet, während Sie auf einer anderen Seite sind, sagt Ihnen diese Seite, wie er geendet hat, bis Sie die Meldung schließen oder einen neuen starten. Siehe [Aktiver Zeitplan](#active-schedule).

Für Wiederholungen ohne das Fenster hat die Befehlszeile einen ähnlichen Befehl. Siehe [Befehle zum Aufnehmen und Wiederholen](#capture-and-repeat-commands).

Im Terminal läuft der Zeitplan mit `modelshot watch SNAPSHOT --every 6h` so lange, wie der Befehl läuft.

### Zeitabstand

Die Zeit vom Start eines geplanten Durchlaufs bis zum Start des nächsten. Kürzere Abstände finden eine Änderung früher und senden mehr Anfragen.

Die Option heißt **Zeitabstand**. Wählen Sie **1 Stunde**, **6 Stunden**, **1 Tag** oder **1 Woche**, oder geben Sie im Feld daneben einen eigenen ein. Schreiben Sie eine ganze Zahl und einen Buchstaben, ohne Leerzeichen:

- `s` für Sekunden
- `m` für Minuten
- `h` für Stunden
- `d` für Tage
- `w` für Wochen

Zum Beispiel heißt `30m` alle 30 Minuten und `2d` jeden zweiten Tag. `1.5h` funktioniert nicht, `90m` dagegen schon.

Bei einem kostenpflichtigen Modell ist ein Tag ein guter Anfang. Ein Durchlauf pro Stunde sendet 24-mal so viele Anfragen.

Wenn ein Durchlauf länger dauert als der Zeitabstand, werden die verpassten Zeitpunkte ausgelassen und nicht nachgeholt. Der nächste Durchlauf startet zum nächsten regulären Zeitpunkt. Zwei Durchläufe überschneiden sich nie.

Während der Computer im Ruhezustand ist, startet kein Durchlauf. Wenn in dieser Zeit einer fällig war, startet er etwa eine halbe Minute, nachdem der Computer aufgewacht ist. Die anderen verpassten werden ausgelassen, und spätere Durchläufe behalten ihren üblichen Zeitpunkt. Die Seite [Zeitplan](#active-schedule) zeigt, wann der nächste startet.

Bei einer falschen Eingabe erscheint **Geben Sie einen Abstand zwischen 1 Sekunde und 365 Tagen ein, etwa 30m.** Die Schaltfläche bleibt grau, und in der Zeile darunter steht **Korrigieren Sie den Zeitabstand, um fortzufahren.**

| Standard | Erlaubt | Mit „Als Standard speichern“ gemerkt | Im Snapshot gespeichert |
| --- | --- | --- | --- |
| `24h` | 1 Sekunde bis 365 Tage | Nein | Nein |

Im Terminal verwenden Sie `modelshot watch SNAPSHOT --every 6h`, mit `s`, `m`, `h`, `d` oder `w` hinter der Zahl.

### Anzahl der Durchläufe

Wie oft der Zeitplan einen Snapshot aufnimmt, bevor er endet. Alle zusammen bestimmen, wie viele Anfragen Ihnen höchstens in Rechnung gestellt werden können.

Die Option heißt **Durchläufe**. Der erste Durchlauf zählt mit, auch bei **Jetzt starten**. Der Bereich daneben zeichnet für jeden Durchlauf einen Punkt, bis zu 12, und eine Zahl wie **+18** für die übrigen.

Wenn **Zeitabstand** auf **1 Tag** steht und es 7 Durchläufe sind, dauert der Zeitplan eine Woche. Mit **Schnell** sind das 7 mal 12, also ohne Neuversuche höchstens 84 Anfragen. Die Seite zum Prüfen zeigt diese Summe, bevor Sie starten.

Jeder Zeitplan hat ein Ende. Um nach dem letzten Durchlauf weiterzumachen, starten Sie einen neuen.

Schon wenige Durchläufe helfen Ihnen. Sie zeigen, wie stark sich der Score bewegt, während sich nichts geändert hat. Ohne das können Sie einen späteren Rückgang nicht einschätzen.

Nach dem letzten Durchlauf lesen Sie **Der Zeitplan ist abgeschlossen. Seine 7 Durchläufe sind unter „Snapshots“ gespeichert.** Das heißt nicht, dass jede Antwort bewertet wurde. Achten Sie in der Liste dort auf die Kennzeichnung **Unvollständig**.

| Standard | Erlaubt | Mit „Als Standard speichern“ gemerkt | Im Snapshot gespeichert |
| --- | --- | --- | --- |
| 7 | 1 bis 100.000 | Nein | Nein |

Im Terminal verwenden Sie `modelshot watch SNAPSHOT --every 6h --runs 7`.

### Erster Durchlauf

Legt fest, ob der Zeitplan sofort beginnt oder zuerst einen Zeitabstand wartet. In beiden Fällen zählt der erste Durchlauf zur Anzahl der Durchläufe.

- Mit einem Häkchen bei **Jetzt starten** beginnt der erste Durchlauf, sobald Sie **Zeitplan starten** wählen. Verwenden Sie das, wenn die Vergleichsbasis alt ist oder wenn Sie sofort sehen wollen, ob die Verbindung funktioniert.
- Ohne das Häkchen beginnt der erste Durchlauf nach einem Zeitabstand. Wenn **Zeitabstand** auf **1 Tag** steht, ist das morgen zur gleichen Zeit. Verwenden Sie das, wenn Sie die Vergleichsbasis gerade eben aufgenommen haben.

Der Bereich daneben zeigt die Wirkung. Bei 7 Durchläufen, einem pro Tag, steht dort **Erster Durchlauf jetzt, letzter in 6 Tagen.** oder **Erster Durchlauf in 1 Tag, letzter in 7 Tagen.**

Eine Uhrzeit können Sie nicht eingeben. Für einen Durchlauf jeden Morgen um neun starten Sie den Zeitplan um neun.

| Standard | Erlaubt | Mit „Als Standard speichern“ gemerkt | Im Snapshot gespeichert |
| --- | --- | --- | --- |
| Aus | Ein oder aus | Nein | Nein |

Im Terminal beginnt `modelshot watch SNAPSHOT --every 6h --start-now` sofort.

### Aktiver Zeitplan

Zeigt, wann der nächste geplante Durchlauf startet und wie viele schon gestartet sind. Sie können währenddessen auf jeder anderen Seite arbeiten, solange Modelshot geöffnet bleibt.

Solange ein Zeitplan besteht, trägt die Seite **Zeitplan** die Kennzeichnung **Läuft** und zeigt:

- **Nächster Durchlauf**, zum Beispiel **5 h 59 min**, oder **Läuft gerade** und **Antwort 4 von 12**, während ein Durchlauf läuft
- eine Reihe von Punkten für die ersten 12 Durchläufe, gefüllt bei denen, die schon gestartet sind
- die Anzahl, zum Beispiel **2 von 7 Durchläufen gestartet, einer alle 6 Stunden**
- **Modell**, also den Anbieter und das Modell
- **Verglichen mit**, also den Snapshot, den der laufende oder nächste Durchlauf wiederholt: zuerst die Vergleichsbasis, später den Durchlauf davor
- **API-Schlüssel**, wenn der Zeitplan eine Kopie Ihres Schlüssels hat
- **Kostenstopp**, also den Betrag, der noch übrig ist, wenn Sie [Stopp ab gemeldeten Kosten (USD)](#stop-after-reported-usd) festgelegt haben

In der Seitenleiste nennt Ihnen das Wort neben **Zeitplan** auf jeder Seite den Stand. **Aktiv** heißt, dass der Zeitplan auf seinen nächsten Durchlauf wartet. Eine Angabe wie **3/12** heißt, dass ein Durchlauf läuft und 3 von 12 Antworten fertig sind. **Stoppt** heißt, dass Sie den Zeitplan gestoppt haben und seine letzte Anfrage noch läuft. Wenn die Seitenleiste nur Symbole zeigt, steht statt des Wortes ein Punkt.

Die Ergebnisse kommen unter **Snapshots** hinzu, und die Seite, auf der Sie sind, ändert sich nicht. Um zu sehen, was sich geändert hat, öffnen Sie eines und wählen Sie **Vergleichen**. Es wird dann mit Ihrer Vergleichsbasis verglichen.

**Zeitplan stoppen** beendet ihn jederzeit. Ein laufender Durchlauf endet nach der aktuellen Anfrage, und seine Antworten werden unter **Snapshots** gespeichert. Um an einem Zeitplan etwas zu ändern, stoppen Sie ihn und starten Sie einen neuen. Es kann immer nur einen geben.

Zwischen zwei Durchläufen können Sie andere Snapshots aufnehmen. Wenn dann ein geplanter Durchlauf fällig ist, wartet er, bis Ihrer beendet ist. Wenn Sie während eines geplanten Durchlaufs einen starten, lesen Sie nur **Es läuft bereits ein Durchlauf.** Ihr eigener Durchlauf kann fehlschlagen oder gestoppt werden, ohne dass der Zeitplan endet.

Wenn Sie Modelshot schließen, fragt es **Modelshot schließen?** und sagt, was dann endet, zum Beispiel wie viele Durchläufe noch übrig sind. **Geöffnet lassen** führt zurück, und **Schließen** beendet den Zeitplan. Wenn gerade ein Durchlauf läuft, bleibt das Fenster offen, bis die eingetroffenen Antworten gespeichert sind, und schließt sich dann von selbst. Siehe [Modelshot schließen](#closing-modelshot). Ein minimiertes Fenster schadet nicht.

Der Zeitplan endet auch von selbst. Die Meldung dazu steht auf der Seite **Zeitplan**. Wenn Sie auf einer anderen Seite sind, erscheint sie auch dort.

- **Der Zeitplan ist abgeschlossen. Seine 7 Durchläufe sind unter „Snapshots“ gespeichert.** Alle Durchläufe haben stattgefunden.
- **Der Zeitplan wurde gestoppt.** Etwas hat nicht geklappt, und die nächsten Wörter sagen, was.

| Nach „Der Zeitplan wurde gestoppt.“ | Was es heißt |
| --- | --- |
| **Die vom Anbieter gemeldeten Kosten haben den Kostenstopp der Sitzung erreicht.** | Der Betrag in US-Dollar ist aufgebraucht. |
| **Der Anbieter hat die Kosten des letzten Durchlaufs nicht vollständig gemeldet, deshalb kann der Kostenstopp nicht funktionieren.** | Eine Kostenangabe hat gefehlt, oder ein anderes Konto bezahlt einen Teil. Sehen Sie in Ihrem Konto nach den Kosten, bevor Sie noch einmal starten. |
| **Der Durchlauf ist fehlgeschlagen oder endete vorzeitig. Prüfen Sie den Status der Antworten und den Endpunkt, bevor Sie neu starten.** | Keine Antwort ist vollständig eingetroffen, einige Fragen wurden nicht gesendet, oder eine Antwort enthielt Ihren API-Schlüssel und wurde verworfen. |
| **Keine Antwort konnte bewertet werden.** | Der ganze Durchlauf ist fehlgeschlagen. Der Grund steht dahinter, zum Beispiel ein abgelehnter Schlüssel. |

Nach den beiden letzten öffnen Sie den neuesten Snapshot und lesen den [Status der Antworten](#response-statuses). Siehe auch [Anfragen schlagen fehl](#requests-fail). Fragen, die wegen [Max. Anfragen](#max-requests) weggelassen werden, beenden einen Zeitplan nicht.

Im Terminal zeigt eine Zeile, wann der nächste Durchlauf fällig ist, und Strg und C beenden den Zeitplan.

## Ergebnisse lesen

### Ergebnisseite

Zeigt die Scores eines Snapshots oder von zweien nebeneinander und führt zu jeder einzelnen Antwort. Beginnen Sie hier, um zu sehen, was ein Durchlauf ergeben hat.

Ein [Snapshot](#words-used-in-the-app) ist das gespeicherte Ergebnis eines Durchlaufs. Diese Seite öffnet sich, wenn ein Durchlauf endet, den Sie gestartet haben, oder wenn Sie einen Snapshot öffnen. Wenn dort **Kein Snapshot geöffnet** steht, wählen Sie **Snapshots anzeigen** und dann einen aus der Liste.

Oben auf der Seite:

- Der Name des Modells, der Anbieter und der Zeitpunkt. Er ist in UTC angegeben und kann deshalb von Ihrer Uhr abweichen. Zeigen Sie mit der Maus auf den Namen, um ihn ganz zu sehen.
- **Simuliert** kennzeichnet vorgefertigte Antworten. **Unvollständig** kennzeichnet einen Durchlauf mit fehlenden oder nicht bewerteten Antworten. **Wiederhergestellt** kennzeichnet einen Durchlauf, der nach einer Unterbrechung wieder zusammengestellt wurde und bei dem jede Bewertung vorliegt. Siehe [Kennzeichnungen „Simuliert“ und „Unvollständig“](#simulated-and-partial-tags).
- **Erneut befragen** öffnet das Formular, um dieselben Fragen noch einmal zu stellen. Siehe [Erneut befragen](#recheck).
- **Bericht exportieren** speichert das Ergebnis als eine Datei. Siehe [Bericht exportieren](#export-a-report).
- Das Lesezeichen legt diesen Snapshot als [Vergleichsbasis](#baseline) fest. Bei der Vergleichsbasis selbst ändert es nichts. Entfernen können Sie sie auf der [Seite „Snapshots“](#snapshots-page).
- **Dieser Snapshot** und **Vergleichen** wechseln zwischen einem und zwei Snapshots. Siehe [Zwei Snapshots vergleichen](#compare-two-snapshots).

Darunter stehen drei Tabs. Drücken Sie `1`, `2` oder `3`, um zwischen ihnen zu wechseln, solange Sie nicht gerade etwas eingeben.

- **Übersicht** enthält das wichtigste Ergebnis, die Scores und ein Raster aller Antworten.
- **Antworten** enthält jede Antwort im Einzelnen. Die Zahl daneben zählt alle Antworten oder, in einem Vergleich, die geänderten. Siehe [Antworten](#answers).
- **Details** enthält die gespeicherten Angaben und Einstellungen. In einem Vergleich heißt der Tab **Analyse** und enthält die Zahlen jeder Fragengruppe.

Die erste Zeile der **Übersicht** ist das Ergebnis, zum Beispiel **3 von 12 Antworten haben nicht die volle Punktzahl erreicht** oder **Alle 12 Antworten haben die volle Punktzahl erreicht**. Die volle Punktzahl heißt alle Punkte. Die Zeile zählt nur Antworten, die eine Bewertung haben. **Noch hat keine Antwort einen Score** heißt, dass nichts bewertet ist. **2 Antworten warten auf Ihr Urteil** heißt, dass Freitextantworten eine [Beurteilung](#review-an-answer) brauchen. Die Schaltfläche neben der Zeile, etwa **3 Antworten lesen**, **2 nicht bewertete Antworten ansehen** oder **2 Antworten beurteilen**, öffnet die, die Sie zuerst lesen sollten.

Darunter stehen die beiden Scores, [der für wiederholte Fragen](#replay-score) und [der für neue Fragen](#fresh-score), dann **Dieser Durchlauf** und das [Antwortraster](#answer-map).

**Dieser Durchlauf** nennt den **Benchmark**, die Zahl der **Fragen** und die **Kosten**. Bei simulierten Durchläufen steht dort **Keine, simuliert**. Nur OpenRouter meldet, was eine Anfrage gekostet hat. Bei jedem anderen Anbieter lesen Sie **Genaue Kosten nicht verfügbar**. Bei einem Cloud-Anbieter heißt das nicht, dass der Durchlauf kostenlos war. Sehen Sie also dort in Ihrem Konto nach.

In einem Vergleich steht [Wie sicher ist das?](#how-sure-a-comparison-is) an der Stelle von **Dieser Durchlauf**, und die Seite enthält zusätzlich [Bevor Sie Schlüsse ziehen](#before-you-conclude). **Erneut befragen** und das Lesezeichen gelten dann für den aktuellen Snapshot.

Ein Snapshot aus der ersten Version von Modelshot hat keine Tabs. Seine Antworten und die Angaben unter **Snapshot-Datei** stehen auf einer Seite. Sie können ihn lesen und exportieren, aber das Modell nicht damit erneut befragen.

Im Terminal zeigt `modelshot inspect SNAPSHOT` einen Snapshot und `modelshot compare BASELINE LATEST` zwei.

### Zwei Snapshots vergleichen

Zeigt, welche Antworten sich zwischen zwei Snapshots desselben Benchmarks geändert haben. Der eine ist die Vergleichsbasis, also der frühere Bezugspunkt, der andere ist der aktuelle.

Der sicherste Weg ist eine [erneute Befragung](#recheck). Sie stellt die wiederholten Fragen Wort für Wort noch einmal und fügt neue hinzu. Der Vergleich öffnet sich, wenn der Durchlauf endet. Wenn keine Antwort vollständig eingetroffen ist, sehen Sie nur den neuen Snapshot.

So vergleichen Sie Snapshots, die Sie schon haben:

1. Wählen Sie **Vergleichen** auf der [Seite „Snapshots“](#snapshots-page) oder den Schalter **Vergleichen** in einem geöffneten Ergebnis.
2. Öffnen Sie die Liste unter **Vergleichsbasis** und wählen Sie den früheren Snapshot. Damit wird er auch als Vergleichsbasis festgelegt.
3. Wählen Sie unter **Aktuell** den späteren.

Jede Liste beginnt mit dem neuesten Snapshot. Eine Zeile nennt das Modell, den Benchmark und den Zeitpunkt, denn nur zwei Durchläufe mit denselben Fragen lassen sich vergleichen. Solange nichts ausgewählt ist, steht in einem Feld **Gespeicherten Snapshot auswählen**, und eine leere Liste sagt **Noch keine gespeicherten Snapshots.** Sobald es eine Vergleichsbasis gibt, öffnet das Zeichen **Mit der Basis vergleichen** in jeder anderen Zeile der Seite „Snapshots“ das Paar sofort.

Um später einen der beiden Snapshots zu ändern, wählen Sie den Titel des Vergleichs, der neben dem Namen des Modells einen kleinen Pfeil hat. Beide Listen öffnen sich darunter. Sie schließen sich, wenn Sie etwas ausgewählt haben oder an eine andere Stelle klicken.

Die Schaltflächen mit dem Ordner, **Datei für die Basis auswählen…** und **Datei für den aktuellen Snapshot auswählen…**, öffnen eine Datei von einem anderen Ort. Als Vergleichsbasis bleibt sie nur festgelegt, bis Sie die App schließen.

Die erste Zeile des Vergleichs zählt die wiederholten Fragen, zum Beispiel **Bei 2 von 6 wiederholten Fragen ist der Score gesunken**. Wenn bei irgendeiner Frage der Score gesunken ist, nennt diese Zeile diese Fragen, auch wenn er bei anderen gestiegen ist. Die nächste Zeile nennt die übrigen. Sie sagt auch, wie viele Antworten nicht berücksichtigt werden, weil sie nicht mehr bewertet sind oder auf andere Weise bewertet wurden als vorher. Die Schaltfläche öffnet die geänderten Antworten. **Keine vergleichbaren Scores für wiederholte Fragen** heißt, dass keine wiederholte Frage in beiden auf dieselbe Weise bewertet wurde.

Ein gelber Kasten warnt Sie: **Sie haben zweimal denselben Snapshot ausgewählt.** oder **Nicht alle Antworten sind bewertet. Scores und Änderungen beruhen nur auf dem, was in beiden Durchläufen bewertet wurde. Fehlende Antworten können sie verzerren.**

Sie dürfen verschiedene Modelle und Einstellungen vergleichen, aber die Fragen müssen dieselben sein und auf dieselbe Weise gestellt werden. Sonst lesen Sie **Diese Snapshots lassen sich nicht einander zuordnen, weil in ihnen nicht dieselben Fragen auf dieselbe Weise gestellt wurden.** Eine Tabelle kennzeichnet dann jeden Teil mit **Gleich** oder **Weicht ab**:

| Teil | Was übereinstimmen muss |
| --- | --- |
| **Antworten** | Beide simuliert oder beide echt. |
| **Benchmark** | Umfang, Stufe, Zusatzaufgaben, Benchmark-Datei und Fragengenerator. |
| **Seed für wiederholte Fragen** | Die Zahl, die die wiederholten Fragen bestimmt hat. |
| **Versuche** | Wie oft jede Frage gestellt wurde. |
| **Bewertungsregeln** | Die Version der Bewertungsregeln. |

Der Fragengenerator ist der Teil von Modelshot, der die mitgelieferten Fragen schreibt. Zwei Texte unter **Benchmark** können gleich aussehen und trotzdem verschieden sein, zum Beispiel bei den Zusatzaufgaben.

In gespeicherten Dateien können Sie eine Abweichung nicht beheben. Öffnen Sie einen der beiden und wählen Sie **Erneut befragen**. Siehe [Zwei Snapshots lassen sich nicht vergleichen](#two-snapshots-cannot-be-compared).

Wenn es keine Tabelle gibt, stammt eine der Dateien aus der ersten Version von Modelshot. Sie lässt sich nicht mit einer neueren vergleichen. Nehmen Sie also einen neuen Snapshot auf, mit dem Sie beginnen. Zwei Dateien der ersten Version vergleicht **Bericht exportieren** in einer Datei.

Im Terminal verwenden Sie `modelshot compare BASELINE LATEST`, zum Beispiel `modelshot compare baseline latest`.

### Score für wiederholte Fragen

Der durchschnittliche Score bei den Fragen, die jede erneute Befragung Wort für Wort wiederholt. Diesen Score vergleichen Sie über die Zeit, denn zu jeder Antwort gibt es eine frühere Antwort auf genau dieselbe Frage.

So entsteht der Score:

- Eine Antwort erhält einen Anteil ihrer Punkte. Mit 3 von 4 Punkten sind es 75 %.
- Eine Frage, die mehrmals gestellt wurde, erhält den Durchschnitt ihrer bewerteten Versuche.
- Der Score ist der Durchschnitt aller Fragen, die eine Bewertung haben. Jede Frage zählt gleich viel.

Wenn ein Durchlauf unvollständig ist, steht die Anzahl zuerst und der Score danach. Sie lesen groß **4/6 bewertet** und darunter in Gelb **100,0 % bei den bewerteten Antworten**. Der Balken deckt dann nur den Anteil der Antworten mit einer Bewertung ab, und eine gestrichelte Linie steht für den Rest. So hält niemand einen Score aus vier Antworten für den Score aus sechs. **Kein Score ohne bewertete Antwort** heißt, dass es nichts gibt, woraus sich ein Durchschnitt bilden ließe. Siehe [Anteil bewerteter Antworten](#graded-coverage).

In einem Vergleich zweier vollständiger Durchläufe sehen Sie außerdem:

- die Änderung in Prozentpunkten, geschrieben als **%-Punkte**, mit einem Plus- oder Minuszeichen. Von 100,0 % auf 64,0 % sind es minus 36,0 %-Punkte.
- ein Zeichen: einen Pfeil nach unten für niedriger, einen Pfeil nach oben für höher, ein Gleichheitszeichen für keine Änderung
- den früheren Score, etwa **Vorher 100,0 %**, und einen Balken von 0 bis 100 % mit einer Markierung bei diesem Score. Der verlorene Teil ist rot getönt, ein gewonnener Teil ist grün.

Wenn einer der beiden Durchläufe Lücken hat, steht die Änderung selbst in großer Schrift. Darunter lesen Sie den Score vorher und nachher und auf wie vielen Fragen beide beruhen, etwa **bei den 5 Fragen, die in beiden Durchläufen bewertet sind**. Jede Frage, die nur in einem Durchlauf bewertet ist, wird nicht berücksichtigt. Wenn jeder Durchlauf für sich einen anderen Score hat, zeigt ihn **Alle bewerteten Antworten:**. Verlassen Sie sich für den Vergleich auf das erste Paar.

Eine Antwort, die nach einer anderen Methode bewertet wurde als vorher, zum Beispiel von einer Person statt von der automatischen Prüfung, wird ebenfalls nicht berücksichtigt. Wenn sonst nichts fehlt, endet die Zeile mit **in beiden Durchläufen auf dieselbe Weise bewertet sind**.

Ein kleiner Benchmark bewegt sich in großen Schritten. Bei sechs wiederholten Fragen macht eine verlorene Frage etwa 17 Punkte aus. Lesen Sie [Wie sicher ein Vergleich ist](#how-sure-a-comparison-is), bevor Sie einem Unterschied vertrauen.

Im Terminal geben `modelshot inspect SNAPSHOT` und `modelshot compare BASELINE LATEST` ihn aus, jedes Mal mit der Zahl der bewerteten Antworten.

### Score für neue Fragen

Der durchschnittliche Score bei neuen Fragen derselben Art, die für jeden Durchlauf neu gewählt werden. Er zeigt, ob ein Ergebnis auch bei Fragen gilt, die im früheren Snapshot nicht vorkamen.

Neue Fragen folgen denselben Mustern wie die wiederholten, mit anderen Zahlen und Wörtern. In einem Benchmark aus einer Datei sind es andere Varianten seiner Fragen. Der Score entsteht und erscheint wie der [Score für wiederholte Fragen](#replay-score), auch wenn Antworten fehlen.

Lesen Sie beide Scores zusammen. Wenn beide sinken, ist der Rückgang nicht auf die wiederholten Fragen beschränkt. Wenn nur einer sinkt, kann die Ursache in einigen bestimmten Fragen liegen. Lesen Sie also zuerst diese Antworten.

Die neuen Fragen zweier Durchläufe sind normalerweise verschieden. Zu keiner Antwort gibt es also ein Gegenstück zum Vergleichen. Ein Vergleich arbeitet stattdessen mit Gruppen aus derselben Kategorie, Fähigkeit und Stufe und gibt größeren Gruppen mehr Gewicht. Eine Gruppe wird nicht berücksichtigt, wenn sie auf einer Seite keine bewertete Antwort hat oder nach verschiedenen Methoden bewertet wurde. Wenn Gruppen fehlen, lesen Sie **bei den Fähigkeiten, die in beiden Durchläufen bewertet sind**. Wenn keine übrig bleibt, steht dort ein Strich mit **Keine Fähigkeit ist in beiden Durchläufen bewertet**.

Was Sie erwarten können:

- Für neue Fragen gibt es keinen exakten Test, und der Unsicherheitsbereich fehlt oft. Er braucht mindestens 12 bewertete Fragen auf jeder Seite und zwei in jeder Gruppe. **Schnell** hat nie so viele, und **Normal** nur mit einer festen [Stufe](#difficulty). Eine bewertete [Zusatzaufgabe](#extra-tasks) entfernt den Bereich bei jedem Umfang, weil sie allein eine Gruppe bildet.
- Wenn in beiden Snapshots zufällig einige neue Fragen dieselben sind, beschreiben die Werte die Durchläufe und nicht mehr.
- Ein Benchmark mit festen Fragen hat keine neuen Fragen, deshalb fehlt dieser Score.

Ohne Zusatzaufgaben hat **Schnell** 6 neue Fragen, **Normal** 25 und **Gründlich** 50. Siehe [Umfang des Benchmarks](#benchmark-size).

Im Terminal steht er unter dem Score für wiederholte Fragen. `modelshot compare BASELINE LATEST --fresh` zeigt auch die neuen Antworten.

### Anteil bewerteter Antworten

Wie viele der geplanten Antworten eine Bewertung haben. Antworten ohne Bewertung fließen nicht in den Score ein und zählen nie als falsch. Ein hoher Score mit wenigen bewerteten Antworten kann Sie deshalb täuschen.

Der Text neben jedem Score liest sich so:

| Text | Bedeutung |
| --- | --- |
| **25/25 bewertet** | Jede geplante Antwort hat eine Bewertung. |
| **25/25 bewertet, 1 reiner Formatfehler** | Eine davon hat den richtigen Inhalt in der falschen Form. |
| **4/6 bewertet** in großer Schrift | Zwei von sechs haben keine Bewertung. Der Score der anderen vier steht darunter. |
| **6/6 in jedem Durchlauf bewertet** | In einem Vergleich: Beide Durchläufe sind vollständig. |
| **Vorher 6/6 bewertet, nachher 4/6** | In einem Vergleich: Im aktuellen Snapshot fehlen zwei Bewertungen. |

Die Zahlen zählen Antworten. Eine Frage mit drei Versuchen zählt dreimal. Ein Warnzeichen und gelber Text heißen, dass mindestens eine Bewertung fehlt, und der Snapshot hat die Kennzeichnung **Unvollständig**.

Ein Beispiel: 12 Antworten waren geplant, 8 sind richtig, und 4 sind nie eingetroffen. Der Score der bewerteten Antworten ist 100 %. Mit allen 12 Antworten hätte er zwischen 67 % und 100 % liegen können.

Dass eine Antwort keine Bewertung hat, hat einen von drei Gründen:

- Sie ist nicht oder nicht vollständig eingetroffen. Siehe [Status der Antworten](#response-statuses).
- Sie ist eine Freitextantwort, die noch niemand beurteilt hat. Siehe [Antwort beurteilen](#review-an-answer).
- Sie ist ein Programm, das nicht ausgeführt wurde oder zu lange lief. Siehe [Codeausführung](#code-execution).

Fehlende Antworten werden später nicht noch einmal angefordert. Beheben Sie die Ursache und nehmen Sie einen neuen Snapshot auf. Unvollständige Snapshots erscheinen nicht im [Score-Verlauf](#score-history).

Im Terminal steht neben jedem Score die Zahl der bewerteten und der geplanten Antworten. `modelshot inspect SNAPSHOT --only ungraded --list` nennt die Antworten ohne Bewertung.

### Wie sicher ein Vergleich ist

Zeigt, wie oft allein der Zufall die wiederholten Fragen so ungleich in verlorene und gewonnene aufteilen würde. Auch eine sehr kleine Zahl beweist nicht, dass sich das Modell geändert hat.

Antworten schwanken durch Zufall, auch wenn sich nichts geändert hat. **Wie sicher ist das?** steht bei den Scores eines Vergleichs und betrifft nur die wiederholten Fragen.

Der exakte Test funktioniert wie Münzwürfe, und sein Ergebnis heißt p oder p-Wert. Er nimmt jede Antwort, die zwischen voller Punktzahl und weniger gewechselt hat, und wirft für jede eine faire Münze: verloren oder gewonnen. Wie oft ist die Aufteilung mindestens so ungleich, in der einen oder der anderen Richtung? Bei neun verlorenen und keiner gewonnenen lesen Sie **in 0,39 % der Fälle auf (p = 0,0039).** Bei zwei verlorenen und keiner gewonnenen sind es 50 %. Der Punkt auf der Skala ist p.

| Urteil | Bedeutung |
| --- | --- |
| **Unwahrscheinlich, falls sich nichts geändert hat** | p ist 5 % oder weniger, links von der gestrichelten **5-%-Schwelle**. |
| **Nicht eindeutig** | Der Zufall allein bewirkt das zu oft, um ihn auszuschließen. |
| **Nichts zu testen** | Keine Antwort hat zwischen voller Punktzahl und weniger gewechselt. |
| **Kein exakter Test** | Die Fragen wurden jeweils mehrmals gestellt, oder keine wurde in beiden Durchläufen auf dieselbe Weise bewertet. |

Die kleinsten Aufteilungen, die diese Schwelle erreichen, sind 6 zu 0, 8 zu 1 und 10 zu 2. Bei sechs wiederholten Fragen müssten sich also alle sechs in dieselbe Richtung ändern. Nehmen Sie **Normal** oder **Gründlich**, wenn Ihnen kleinere Änderungen wichtig sind.

Die Angabe **Exploratives 95-%-Intervall** zeigt, wie stark die durchschnittliche Änderung davon abhängt, welche Fragen gestellt wurden. Modelshot wählt 4.000-mal zufällig gleich viele Fragen aus, sodass einige zweimal vorkommen und einige gar nicht. Das Intervall enthält die mittleren 95 % der Änderungen, die sich dabei ergeben. Liegt es ganz unter null, zeigt fast jede Auswahl einen Rückgang. Schließt es die Null ein, ist die Richtung offen. **Kein 95-%-Intervall** nennt den Grund: weniger als 12 verglichene Fragen oder Änderungen, die kaum schwanken.

Nach **Unwahrscheinlich, falls sich nichts geändert hat** dürfen Sie sagen, dass allein der Zufall diese Aufteilung selten ergeben würde. Sie dürfen nicht schließen:

- Dass das Modell geändert wurde. Auch Einstellungen, ein ausgelasteter Dienst oder der Weg einer Anfrage können Antworten verändern.
- Dass p die Wahrscheinlichkeit ist, dass sich nichts geändert hat.
- Dass die Änderung groß ist oder dass sie bleibt.

**Nicht eindeutig** heißt nicht, dass sich nichts geändert hat. Der Benchmark ist möglicherweise zu klein, um es zu zeigen.

Fragen einer Art können zusammen fehlschlagen, deshalb kann das Ergebnis sicherer aussehen, als es ist. Und wenn Sie oft vergleichen, erreicht bis zu einer von 20 Vergleichen die Schwelle, obwohl sich nichts geändert hat.

Der Test ignoriert Wechsel zwischen Teilpunktzahlen, etwa von 75 % auf 50 %. Das Intervall zählt sie mit, deshalb können sich die beiden widersprechen.

Im Terminal gibt `modelshot compare BASELINE LATEST` dasselbe Urteil aus, mit p und den Zahlen dahinter.

### Antwortraster

Jede Antwort als ein kleines Zeichen, nach Kategorien geordnet. Ein Blick zeigt, wo Antworten Punkte verloren oder sich geändert haben, und ein Klick auf ein Zeichen öffnet die Antwort dahinter.

Der Kasten heißt **Alle Antworten**. Jede Zeile ist eine Kategorie, und die Spalten sind **Wiederholte Fragen** und **Neue Fragen**. Der Score steht vor den Zeichen, in einem Vergleich der frühere und der spätere. Dort weicht ein voll gefärbtes Zeichen von der Vergleichsbasis ab.

| Zeichen | Aussehen | Bedeutung |
| --- | --- | --- |
| **Score gesunken** | Voll rot, Pfeil nach unten | Weniger Punkte als in der Vergleichsbasis. |
| **Score gestiegen** | Voll grün, Pfeil nach oben | Mehr Punkte als in der Vergleichsbasis. |
| **Nicht mehr bewertet** | Voll gelb, Strich | In der Vergleichsbasis bewertet, jetzt nicht bewertet. |
| **Jetzt bewertet** | Voll grau, Plus | In der Vergleichsbasis nicht bewertet, jetzt bewertet. |
| **Volle Punktzahl** | Blassgrün, Häkchen | Alle Punkte. |
| **Nicht alle Punkte** | Blassrot, Kreuz | Mindestens ein Punkt verloren. |
| **Nur Formatfehler** | Roter Umriss, Textzeilen | Richtiger Inhalt in der falschen Form. Es kostet trotzdem Punkte. |
| **Nicht bewertet** | Gestrichelter gelber Umriss, Strich | Kein Score. Es zählt nicht als falsch. |
| **Score unverändert** | Grau, Gleichheitszeichen | Steht neben einem Score, nie im Raster. |

Bei vielen Antworten werden die Zeichen kleiner und verlieren ihre Symbole. Ein Dreieck mit der Spitze nach unten heißt dann, dass der Score gesunken ist, eines mit der Spitze nach oben, dass er gestiegen ist. Ein gefüllter Kreis ist nicht mehr bewertet, und ein Ring ist jetzt bewertet. Ein blasses Quadrat hat die volle Punktzahl, und eines mit einem Umriss hat nicht alle Punkte. Ein Umriss mit einer Linie darin ist nur ein Formatfehler, und ein gestrichelter ist nicht bewertet.

Die Zeile über dem Raster erklärt die Zeichen, die vorkommen, und zählt sie, zum Beispiel **2 mit niedrigerem Score** oder **2 nicht mehr bewertet**. Ein reiner Formatfehler heißt dort **nur im Format falsch**.

Zeigen Sie mit der Maus auf ein Zeichen, um die ID der Frage, die Fähigkeit und den Score zu lesen. Wählen Sie es, um die Antwort zu lesen. Mit der Tastatur drücken Sie die Tabulatortaste, bis ein Zeichen im Raster einen Umriss hat, bewegen sich mit den Pfeiltasten und drücken die Eingabetaste.

In einem Vergleich:

- Eine Antwort auf eine wiederholte Frage mit demselben Score wie vorher hat ein blasses Zeichen oder eines mit Umriss, das diesen Score zeigt. Sie zählt trotzdem als geändert, wenn die Bewertungsmethode eine andere ist.
- Die Spalte für neue Fragen ist mit **aktueller Snapshot** gekennzeichnet und zeigt nur diesen. Ein Zeichen für eine neue Frage öffnet sich unter **Dieser Snapshot**, weil es keine frühere Antwort dazu gibt.
- Das Raster zählt Antworten, die erste Zeile der Seite dagegen Fragen. Die Zahlen weichen voneinander ab, wenn Fragen mehrere Versuche haben oder wenn eine Antwort nach einer anderen Methode bewertet wurde als vorher.

Im Terminal gibt `modelshot inspect SNAPSHOT --list` für jede Antwort eine Zeile aus.

### Bevor Sie Schlüsse ziehen

Die Vorbehalte, die für diesen Vergleich gelten. Lesen Sie sie, bevor Sie sagen, dass ein Modell besser oder schlechter geworden ist, denn ein niedrigerer Score hat viele mögliche Ursachen.

Die Liste steht neben dem Antwortraster oder, wenn das Fenster schmal ist, darunter. Sie nennt, was Modelshot in diesen beiden Dateien gefunden hat, etwa simulierte Daten, ausgeschlossene Antworten oder neue Fragen, die in beiden Durchläufen vorkamen. [Grenzen eines Vergleichs](#limits-of-a-comparison) erklärt jede Zeile.

Ein Vorbehalt steht immer da: **Ein einzelner Vergleich kann keine dauerhafte Änderung eines Modells belegen. Befragen Sie es noch einmal, um zu sehen, ob sie bestehen bleibt.**

Wenn Einstellungen voneinander abweichen, folgt eine Zeile wie **2 Einstellungen unterscheiden sich zwischen den beiden Durchläufen.** **Ansehen** öffnet den Tab **Analyse**. Dort stehen sie unter **Abweichende Einstellungen**.

Eine gute Reihenfolge, um einen Rückgang zu prüfen:

1. Sehen Sie sich den [Anteil bewerteter Antworten](#graded-coverage) an. Fehlende Antworten können einen Score verschieben.
2. Sehen Sie sich die abweichenden Einstellungen an. Ein niedrigeres Ausgabelimit kann Antworten abschneiden.
3. Lesen Sie die geänderten Antworten. Der richtige Inhalt in einer neuen Form ist nicht dasselbe wie eine falsche Antwort.
4. Lesen Sie, [wie sicher](#how-sure-a-comparison-is) der Unterschied ist.
5. Sehen Sie nach, ob sich der [Score für neue Fragen](#fresh-score) in dieselbe Richtung bewegt hat.
6. Befragen Sie das Modell zu einem anderen Zeitpunkt noch einmal.

Sagen Sie dann, was Sie gesehen haben, und nicht, warum es geschehen ist. „Bei neun von 25 wiederholten Fragen war der Score an diesem Tag mit diesen Einstellungen niedriger“ zeigen die Dateien. „Das Modell wurde verschlechtert“ zeigen sie nicht.

Im Terminal gibt `modelshot compare BASELINE LATEST` dieselben Warnungen aus.

### Antworten

Links steht die Liste der Antworten und rechts die Antwort, die Sie gerade lesen. Filter und eine Suche verkürzen die Liste, und die Pfeiltasten führen Sie von Antwort zu Antwort.

Die Filter stehen unter dem Suchfeld, jeder mit der Zahl seiner Antworten:

| Filter | Zeigt |
| --- | --- |
| **Geändert** | Nur in einem Vergleich: ein anderer Score, eine Bewertung, die hinzugekommen ist oder fehlt, oder eine andere Bewertungsmethode. |
| **Nicht alle Punkte** | Antworten, die mindestens einen Punkt verloren haben. |
| **Nicht bewertet** | Antworten ohne Score. |
| **Alle** | Jede Antwort. |

**Nicht alle Punkte** und **Nicht bewertet** erscheinen nur, wenn es solche Antworten gibt. Die Liste öffnet sich mit dem ersten Filter dieser Tabelle, zu dem es welche gibt. Eine andere Wahl bleibt, bis Sie einen anderen Snapshot öffnen.

Ein Vergleich führt nur Antworten auf wiederholte Fragen auf, weil die neuen Fragen in jedem Durchlauf andere sind. Um die Antworten auf neue Fragen zu lesen, wählen Sie **Dieser Snapshot**.

**Antworten durchsuchen** durchsucht die IDs, Kategorien und Fähigkeiten der Fragen, nicht den Text einer Antwort. Bei Ihrem eigenen Benchmark findet es auch die ersten Wörter einer Frage, die in der Liste ihr Name sind. Was Sie eingegeben haben, bleibt, bis Sie es löschen, einen anderen Snapshot öffnen oder auf der **Übersicht** eine Antwort wählen. Wenn eine Antwort, die Sie erwarten, nicht in der Liste steht, sehen Sie zuerst in diesem Feld nach. Wenn nichts passt, lesen Sie **Keine passenden Antworten** und können **Suche löschen** wählen.

Jede Zeile zeigt das Zeichen, die Fähigkeit, den Score oder **Keine Bewertung** und die ID der Frage. Hinter der ID steht der Versuch, etwa **Versuch 2**, wenn Fragen mehrmals gestellt wurden. Eine kleine Notiz sagt, was besonders ist: der alte Score, etwa **vorher 100,0 %**, **Nicht mehr bewertet**, **Jetzt bewertet**, **Bewertungsart geändert**, **Nur Formatfehler**, **Zu beurteilen**, **Nicht bewertet** oder ein [Status](#response-statuses). **Zu beurteilen** kennzeichnet eine Freitextantwort, die auf Ihre [Beurteilung](#review-an-answer) wartet.

So bewegen Sie sich durch die Liste:

- Drücken Sie die Pfeiltaste nach unten oder J für die nächste Antwort und die Pfeiltaste nach oben oder K für die vorherige. Während Sie im Suchfeld tippen, funktionieren dafür nur die Pfeiltasten.
- Oder verwenden Sie die zwei Pfeile über den Einzelheiten der Antwort, **Nächste Antwort** und **Vorherige Antwort**. **3 von 12** daneben ist Ihre Stelle in der Liste.

Ziehen Sie die Linie zwischen der Liste und der Antwort, um einer der beiden Seiten mehr Platz zu geben. Modelshot merkt sich die Breite. Ein Doppelklick auf die Linie stellt die ursprüngliche wieder her. Mit der Tastatur drücken Sie die Tabulatortaste, bis die Linie markiert ist, und dann die Pfeiltaste nach links oder rechts.

Im Terminal führt `modelshot inspect SNAPSHOT --list` sie auf, mit `--only below` oder `--only ungraded` nur einen Teil. `modelshot compare BASELINE LATEST --only changed` zeigt die, die sich geändert haben.

### Eine Antwort im Einzelnen

Die Frage, die erwartete Antwort, was das Modell geschrieben hat und der Grund für jeden verlorenen Punkt. Lesen Sie das, bevor Sie einem Score vertrauen, denn es zeigt, woraus die Zahl entsteht.

Die ersten Zeilen nennen die Fähigkeit, die Kategorie, die ID der Frage und, wenn es mehrere gibt, den Versuch. Darunter stehen:

- **Frage** ist der Text, der dem Modell gestellt wurde.
- **Erwartete Antwort** ist die bekannte richtige Antwort. Das Modell hat sie nie erhalten. Grauer Text darunter erklärt sie.
- **Antwort des Modells** ist, was zurückkam, genau wie gespeichert. Zeichen, die das Modell für Fettdruck, Überschriften oder Code verwendet hat, erscheinen als einfache Zeichen und werden nicht in ein Layout umgewandelt. Eine lange Zeile geht in der nächsten weiter, wenn das Fenster zu schmal ist. **Leerer Text** heißt, dass die Antwort kein einziges Zeichen hatte.
- **Warum dieser Score** führt jede Regel mit ihren Punkten auf, etwa **1/1 Exakte Antwort**. Bei einem verlorenen Punkt steht dort auch, was erwartet und was gefunden wurde.

Sie können jeden Teil dieser Texte markieren, und eine Schaltfläche an jedem Text kopiert ihn ganz. Ein Text mit mehr als 24 Zeilen oder etwa 3.200 Buchstaben wird gekürzt, bis Sie **Alle 40 Zeilen anzeigen** oder **Ganzen Text anzeigen** wählen. **Weniger anzeigen** klappt ihn wieder ein.

Neben **Warum dieser Score** steht, wer bewertet hat: **Automatische Prüfung**, **Menschliche Beurteilung** oder **KI-Beurteilung**. Siehe [Wie Antworten bewertet werden](#how-answers-are-graded).

In einem Vergleich stehen **Vorher** und **Nachher** mit ihren Scores nebeneinander, bei wenig Platz untereinander. Abweichende Zeilen sind getönt und haben links einen Balken, und die abweichenden Wörter sind stärker getönt. Die Tönung hat keinen Einfluss auf den Score. Wenn nichts abweicht, lesen Sie **Beide Antworten sind Zeichen für Zeichen identisch.** Für eine Änderung, die Sie nicht sehen können, gibt es eine eigene Zeile: **Die Wörter sind identisch. Nur Zeilenumbrüche unterscheiden sich, etwa einer am Ende.**

Wenn nichts zurückkam, lesen Sie **Keine Antwort** und den [Status](#response-statuses). Eine abgeschnittene oder nicht bestätigte Antwort wird angezeigt, aber **Kein Score** sagt, dass sie nicht berücksichtigt wird. Bei einer vollständigen Antwort nennt **Kein Score** einen dieser Gründe:

| Meldung | Bedeutung |
| --- | --- |
| **Wartet auf eine Beurteilung nach Kriterien durch eine Person oder eine KI.** | Eine Freitextantwort braucht eine [Beurteilung](#review-an-answer). |
| **Das Ausführen von Code war für diesen Durchlauf nicht erlaubt, deshalb wurde dieses Programm gespeichert und nicht ausgeführt.** | Das Häkchen für die [Codeausführung](#code-execution) war nicht gesetzt. |
| **Es war keine sichere Sandbox verfügbar, deshalb wurde dieses Programm nicht ausgeführt. Die Diagnose nennt, was dafür nötig ist.** | Der geschützte Ort für Programme, der Docker braucht, war nicht bereit. Siehe [Codeausführung](#code-execution). |
| **Das Zeitlimit der Sandbox wurde überschritten. Kein Score für die Richtigkeit.** | Das Programm hat zu lange gebraucht. |

Manche Teile sind eingeklappt. Wählen Sie eine Zeile, um sie zu öffnen:

- **Bei 28 weiteren Kriterien gingen Punkte verloren** und **3 Kriterien mit voller Punktzahl** verkürzen eine lange Liste von Regeln.
- **Metadaten der Antwort** enthält den Status, den Namen des Modells, die Version und die Nummer der Anfrage, die zurückkamen, die Zeit in Millisekunden, die Token, frühere fehlgeschlagene Versuche und gemeldete Kosten. Token sind die Textstücke, die Anbieter zählen. **unbekannt** heißt, dass der Anbieter nichts dazu gesagt hat.
- **Tests und Diagnose** enthält die Testfälle eines Programms. Darüber steht der einfachste Fall, der nicht geklappt hat, als **Kleinster gefundener Fehler, zählt für den Score** oder **Kleinster gefundener Fehler, nur zur Diagnose**. Diagnosefälle sind zusätzliche Tests, die den Score nie ändern.
- **Original und Verlauf der Beurteilungen** enthält jede frühere Bewertung.
- **Unbrauchbare KI-Urteile (Bewertung unverändert)** enthält Antworten einer [KI-Beurteilung](#ai-judge), die nicht verwendet werden konnten.

Unter **Dieser Snapshot** hat eine vollständige Antwort die Schaltfläche **Antwort beurteilen** oder, wenn sie auf eine Bewertung wartet, **Diese Antwort beurteilen**. Siehe [Antwort beurteilen](#review-an-answer).

Im Terminal zeigt `modelshot inspect SNAPSHOT --task ID` sie an. `--text` gibt die Frage und die Antworten so aus, wie sie geschrieben wurden, und `--field answer` nur einen dieser Texte.

### Status der Antworten

Sagt, was mit einer Anfrage geschehen ist und warum eine Antwort möglicherweise keine Bewertung hat. Eine fehlgeschlagene Anfrage zählt nie als falsche Antwort.

| Status | Was geschehen ist | Was Sie tun können |
| --- | --- | --- |
| **Vollständig** | Die Antwort ist ganz eingetroffen. | Nichts. Wenn sie keine Bewertung hat, siehe [Eine Antwort im Einzelnen](#evidence-for-one-answer). |
| **Fehlt** | Im Antwortbogen stand hier keine Antwort. | Tragen Sie sie ein und importieren Sie noch einmal. Siehe [Manueller Import](#manual-import). |
| **Zeitüberschreitung** | Die Antwort hat zu lange gedauert. | Erhöhen Sie das [Zeitlimit](#timeout). |
| **Ratenlimit** | Sie haben öfter gefragt, als der Anbieter erlaubt. | Warten Sie, oder erhöhen Sie die Zahl der [Neuversuche](#retries). |
| **Übertragungsfehler** | Die Anfrage ist unterwegs fehlgeschlagen. | Prüfen Sie das Netzwerk oder Ihren lokalen Server. |
| **Fehler beim Anbieter** | Der Anbieter hat einen Fehler gemeldet. | Lesen Sie seinen Code, etwa `HTTP 500`, unter **Metadaten der Antwort**. |
| **Antwort verweigert** | Der Anbieter hat eine Verweigerung oder einen Filter gemeldet. | Lesen Sie den Text, falls es einen gibt. |
| **Abgeschnitten** | Abgeschnitten am Ausgabelimit oder an der Größe, die das Modell verarbeiten kann. | Erhöhen Sie [Max. Ausgabe-Token](#output-token-cap). |
| **Eigenes Limit erreicht** | Nicht gesendet. Der Durchlauf hat ein Limit erreicht, das Sie festgelegt haben. | Erhöhen Sie [Max. Anfragen](#max-requests) oder den [Kostenstopp](#stop-after-reported-usd). |
| **Abgebrochen** | Der Durchlauf wurde vor dieser Frage gestoppt. | Lassen Sie den nächsten Durchlauf zu Ende laufen. |
| **Unterbrochen** | Der Durchlauf endete, bevor die Antwort gespeichert war. | Starten Sie ihn noch einmal. |
| **Nicht gesendet** | Modelshot hat nach früheren Fehlern aufgegeben. | Suchen Sie die Ursache in den fehlgeschlagenen Antworten davor. |
| **Verworfen** | Die Antwort enthielt Ihren API-Schlüssel und wurde nicht behalten. | Prüfen Sie den Server und den System-Prompt. Überlegen Sie, ob Sie einen neuen Schlüssel brauchen. |
| **Nicht bestätigt** | Ein lokaler Server hat nicht gemeldet, dass die Antwort vollständig ist. | Lesen Sie den Text. Er bleibt erhalten, wird aber nicht bewertet. |
| **Ungültige Antwort** | Die Antwort enthielt keinen brauchbaren Text oder war länger als 32 KiB, etwa 32.000 Buchstaben. Oder ein Cloud-Anbieter hat sie auf eine Weise beendet, die Modelshot nicht kennt. | Lesen Sie den Text, falls es einen gibt. Prüfen Sie bei einem lokalen Server die [Adresse](#server-address). |

Ein Kostenstopp beendet den Durchlauf auch nach einer Anfrage, deren Kosten nicht gemeldet oder über ein verknüpftes Konto abgerechnet wurden. Dann hilft ein höherer Betrag nicht.

Die einzelne Antwort, **Metadaten der Antwort** und die [Snapshot-Datei](#record) verwenden für vier davon einen längeren Namen: **Wegen Anfragelimit oder Kostenstopp übersprungen**, **Nach früheren Fehlern nicht gesendet**, **Zugangsdaten in der Antwort blockiert (Antwort verworfen)** und **Unbekannter Abschlussgrund (Vollständigkeit nicht bestätigt)**.

Modelshot gibt nach einem abgelehnten Schlüssel, einer verworfenen Antwort oder drei gleichen Fehlern hintereinander auf. Als solche Fehler zählen nur **Zeitüberschreitung**, **Ratenlimit**, **Übertragungsfehler** und **Fehler beim Anbieter**. Nach **Ungültige Antwort**, **Abgeschnitten** oder **Antwort verweigert** geht es mit der nächsten Frage weiter. Es gibt auch auf, wenn der Anbieter eine Wartezeit von mehr als 30 Sekunden verlangt oder eine, die länger ist als Ihr Zeitlimit. Die restlichen Fragen werden **Nicht gesendet**, auch wenn ein Ratenlimit die Ursache war.

> Eine fehlgeschlagene Anfrage wurde möglicherweise trotzdem in Rechnung gestellt. Das gilt vor allem für **Zeitüberschreitung** und **Unterbrochen**.

Ein Status in einer gespeicherten Datei lässt sich nicht ändern. Beheben Sie die Ursache und befragen Sie dann das Modell noch einmal, oder nehmen Sie einen neuen Snapshot auf. [Anfragen schlagen fehl](#requests-fail) geht die Ursachen im Einzelnen durch.

Im Terminal zeigt `modelshot inspect SNAPSHOT --only ungraded` den Status jeder Antwort ohne Bewertung und den Grund, den der Anbieter genannt hat.

### Wie Antworten bewertet werden

Feste Regeln prüfen die meisten Antworten, deshalb erhält dieselbe Antwort immer denselben Score. Nur Freitextantworten brauchen eine Person oder ein anderes Modell, das sie beurteilt.

Für jede Frage gilt eine dieser Regeln:

| Regel | Punkte | Wofür es sie gibt |
| --- | --- | --- |
| **Exakter Text** | 1 | Dieselben Zeichen wie in der erwarteten Antwort. Ein Leerzeichen oder ein Wort zu viel kostet den Punkt. |
| **JSON-Felder** | 1 für die Form, 1 pro Feld | Genau die verlangten Felder, jedes mit dem richtigen Wert. |
| **Kurze Antwort** | 1 | Der Text nach „The answer is:“ ist richtig. Ohne diese Wörter muss die erste Zeile die Antwort sein. Großschreibung und manche Formatierungen spielen keine Rolle. |
| **Von Menschen beurteilt** | 1 pro Kriterium | Eine Person oder ein Beurteilungsmodell sagt, dass es erfüllt ist. |
| **Rust-Programm** | 31 | Das Programm läuft, und jeder von 30 Testfällen stimmt. |

JSON ist eine strenge Art, benannte Werte aufzuschreiben, etwa `{"total": 7}`. Das [öffentliche Beispiel](#public-example) und einige Benchmarks auf dem Marktplatz verwenden **Kurze Antwort**, und auch [Ihre eigenen Fragen](#how-to-check-the-reply) können das. Rust ist eine Programmiersprache. Ein Programm, das sich nicht erstellen lässt oder mit einem Fehler abbricht, erhält nichts. Ein Programm, das nicht ausgeführt wurde, hat keine Bewertung.

**Kein Score** an der Stelle der Punkte heißt, dass es nichts zu bewerten gab oder dass es noch niemand beurteilt hat. Eine solche Antwort fließt nicht in den Durchschnitt ein. Siehe [Anteil bewerteter Antworten](#graded-coverage).

Im mitgelieferten Benchmark verwenden die Fragen zu JSON und zu den Richtlinien **JSON-Felder** und die anderen **Exakter Text**. Die [Zusatzaufgaben](#extra-tasks) fügen eine Reparatur von Code mit JSON-Feldern, eine Freitextantwort und ein Rust-Programm hinzu. Der Score einer Antwort ist die Zahl ihrer Punkte geteilt durch die Zahl der möglichen Punkte.

Eine Antwort kann den richtigen Inhalt haben und trotzdem Punkte für ihre Form verlieren, zum Beispiel eine richtige Zahl zwischen Codezeichen. Die Punkte bleiben verloren, weil die Frage diese Form verlangt hat. Bei **Exakter Text** und **JSON-Felder** hält eine Zeile unter **Warum dieser Score** beides auseinander, etwa **Inhalt stimmt · Format stimmt nicht**, und nennt den Grund:

- **stimmt** oder **stimmt nicht** hinter **Inhalt** sagt, ob der Inhalt richtig war.
- Hinter **Format** sagt es, ob die Form richtig war.
- **nicht prüfbar** heißt, dass diese Prüfung es nicht feststellen konnte.

Modelshot kennzeichnet eine Antwort mit **Nur Formatfehler**, wenn es feststellen kann, dass der Inhalt richtig ist. Es erkennt nur einfache Fälle. Wenn das Modell eine richtige Antwort in Sätze verpackt hat, kann in der Zeile **nicht prüfbar** stehen, und nur Sie können es sehen.

Eine [Beurteilung](#review-an-answer) ersetzt die automatische Bewertung. Das Original bleibt in der Datei.

Im Terminal zeigt `modelshot inspect SNAPSHOT --task ID` jede Regel und ihre Punkte.

### Antwort beurteilen

Beurteilen Sie eine Antwort selbst und halten Sie den Grund fest. Das ist für Freitextantworten gedacht, die keinen automatischen Score haben, oder wenn Sie mit einer automatischen Bewertung nicht einverstanden sind.

1. Öffnen Sie den Snapshot, wählen Sie **Dieser Snapshot**, dann **Antworten** und dort die Antwort.
2. Wählen Sie **Diese Antwort beurteilen**, wenn sie auf eine Bewertung wartet, oder **Antwort beurteilen**, wenn sie schon eine hat. Nur Antworten mit dem Status **Vollständig** haben diese Schaltfläche. In einem breiten Fenster zeigt das Formular daneben die Antwort des Modells, die Frage und die erwartete Antwort.
3. Geben Sie unter **Beurteilt von** Ihren Namen oder Ihre Initialen ein.
4. Wählen Sie für jedes Kriterium **Nicht erfüllt** oder **Erfüllt**. Zu Beginn ist nichts ausgewählt.
5. Schreiben Sie Ihren Grund in das Feld darunter, zum Beispiel den Satz, der den Ausschlag gegeben hat. Er ist Pflicht, deshalb steht im Feld **Warum? Erforderlich**.
6. Wählen Sie **Beurteilung speichern**.

Eine Freitextfrage hat eigene Kriterien, die je einen Punkt wert sind. Jede andere Frage hat nur eines: **Erfüllt die Antwort alles, was die Frage verlangt, auch das geforderte Antwortformat?** Ihr Urteil gibt dann die volle Punktzahl oder nichts.

Beim Speichern entsteht ein neuer Snapshot, der sich öffnet. Sie lesen **Beurteilung in einem neuen Snapshot gespeichert. Der frühere bleibt unverändert.** Die ursprüngliche Bewertung bleibt bei der Antwort unter **Original und Verlauf der Beurteilungen**. Die Liste behält ihren Filter und ihre Suche. Unter **Nicht bewertet** geht sie zur nächsten Antwort weiter, die wartet. So können Sie eine nach der anderen beurteilen. Aus jeder Beurteilung entsteht ein weiterer Snapshot, und der neueste enthält alle Ihre Beurteilungen.

Was Sie geschrieben haben, geht nicht aus Versehen verloren. Esc schließt das Formular nur, solange es leer ist. Danach bleibt es offen und sagt **Speichern Sie diese Beurteilung oder wählen Sie „Abbrechen“, um sie zu verwerfen.** **Abbrechen** schließt es und verwirft, was Sie geschrieben haben. Wenn Sie Modelshot schließen, fragt es zuerst nach.

> Ihr Name und Ihre Gründe werden im Snapshot gespeichert und erscheinen in Berichten mit allen Inhalten.

Wenn etwas fehlt, nennt es eine Meldung: **Geben Sie unter „Beurteilt von“ einen Namen ein (höchstens 256 Byte).**, **Geben Sie an, ob die Antwort Kriterium 1 erfüllt.** oder **Geben Sie für Kriterium 1 eine Begründung an (höchstens 2048 Byte).** Ein Byte ist etwa ein Buchstabe.

Ein Vergleich stellt nur Antworten einander gegenüber, die nach derselben Methode bewertet wurden. Wenn Sie eine Antwort in einem Snapshot beurteilen, beurteilen Sie dieselbe Antwort auch im anderen. Snapshots mit einer Beurteilung erscheinen nicht im [Score-Verlauf](#score-history).

Im Terminal führt `modelshot review SNAPSHOT` die Antworten auf, die auf Sie warten, und `modelshot review SNAPSHOT --task ID` zeigt eine und wie Sie sie bewerten.

### Snapshot-Datei

Die wichtigsten Angaben zu einem Snapshot: wer geantwortet hat, wann, wie viel gefragt wurde und was über die Kosten bekannt ist. Sie stehen im ersten Teil des Tabs „Details“.

| Zeile | Bedeutung |
| --- | --- |
| **Anbieter** | Der Dienst oder das Programm, das gefragt wurde. |
| **Aufgenommen** | Wann der Snapshot entstanden ist, in UTC. Nach einer Beurteilung oder einer Neubewertung ist es der Zeitpunkt dieses Schritts. |
| **Antworten** | Wie viele Antworten welchen [Status](#response-statuses) haben. |
| **Aufbau** | Die wiederholten und die neuen Fragen nach Stufen und die geplanten Antworten. |
| **Kosten** | Die Kosten, soweit sie gemeldet wurden. |
| **Abrechnung** | Was dieser Anbieter meldet und was nicht. |
| **Art** | Wie der Snapshot entstanden ist. |
| **Integrität** | Ob der Inhalt zu seiner Prüfsumme passt. |
| **Datei** | Wo die Datei liegt. |

**Aufbau** beginnt mit der Zahl der Fragen. In **6 wiederholt (2/2/2)** sind die drei Zahlen die Fragen der Stufen 1, 2 und 3. **keine neuen Fragen · feste Fragen** heißt, dass der Benchmark keine neuen Fragen hat.

Unter **Kosten** steht **Genaue Kosten nicht verfügbar**, wenn nichts gemeldet wurde. Nur OpenRouter meldet, was eine Anfrage gekostet hat, zum Beispiel **0,0024 USD, von OpenRouter für 2 Antworten gemeldet**. Der Betrag kann eine Teilsumme sein. **Gesamtbetrag nicht verfügbar** heißt, dass zu einigen Versuchen keine Kosten gemeldet wurden oder dass ein verknüpftes Konto separat abrechnen kann. Bei einem simulierten Durchlauf steht dort **Keine. Simulierte Antworten werden nie in Rechnung gestellt.**

**Art** ist eine von diesen:

- **Vergleichsbasis**: ein erster Snapshot. Er muss nicht der sein, den Sie als Vergleichsbasis festgelegt haben.
- **Erneute Befragung**: eine Wiederholung eines früheren Snapshots.
- **Beurteilung**: Eine Antwort wurde von einer Person oder einem Modell beurteilt.
- **Neubewertung**: Die gespeicherten Antworten wurden noch einmal bewertet.
- **Fehlgeschlagene Beurteilung**: Ein Beurteilungsmodell hat kein brauchbares Urteil geliefert.
- **Wiederherstellung**: aus einem unterbrochenen Durchlauf gespeichert.
- **Beispiel**: von der ersten Version von Modelshot geschrieben.

**SHA-256 geprüft** heißt, dass der Inhalt zu der Prüfsumme passt, die mit ihm gespeichert ist. Die Datei wurde also nicht versehentlich beschädigt oder geändert. Es beweist nicht, wer die Datei geschrieben hat oder dass die Antworten echt sind. Wer eine Datei absichtlich ändert, kann auch eine neue Prüfsumme bilden.

Der Tab **Übersicht** zeigt eine kurze Form davon unter **Dieser Durchlauf**, mit dem Namen unter **Benchmark** und der Zahl der **Fragen**. Unter der Liste prüft **Offline neu bewerten** die Scores noch einmal. Siehe [Offline neu bewerten](#regrade-offline).

Im Terminal beginnt `modelshot inspect SNAPSHOT` mit diesen Angaben. `modelshot verify SNAPSHOT` prüft den Inhalt und die automatischen Bewertungen.

### Offline neu bewerten

Bewertet die gespeicherten Antworten auf diesem Computer noch einmal und vergleicht das Ergebnis mit den gespeicherten Scores. Dabei wird nichts gesendet, und es kostet nichts.

Die Schaltfläche steht unter **Details**, unter der [Snapshot-Datei](#record). Diese Meldung ist zu erwarten: **Die Offline-Neubewertung hat alle gespeicherten Scores bestätigt. Es gibt keine Änderungen zu speichern.** Sie heißt, dass sich jeder automatische Score aus der gespeicherten Antwort und den Regeln ergibt.

Ein neuer Snapshot wird nur gespeichert, wenn sich ein Score ändert. Das sollte nicht vorkommen, denn Modelshot macht dieselbe Prüfung jedes Mal, wenn es eine Datei öffnet, und weist eine Datei mit anderen Scores zurück.

Eine Neubewertung macht Folgendes nicht:

- das Modell noch einmal befragen
- ein gespeichertes Programm noch einmal ausführen. Sie verwendet die Ausgabe, die gespeichert wurde.
- eine [Beurteilung](#review-an-answer) ändern oder eine [KI-Beurteilung](#ai-judge) starten

Um eine Bewertung für eine Antwort zu bekommen, die keine hat, siehe [Status der Antworten](#response-statuses) und [Antwort beurteilen](#review-an-answer). Eine Neubewertung kann sie nicht liefern.

Der Befehl `modelshot regrade` macht dasselbe, schreibt aber immer eine neue Datei. Siehe [Befehle zum Bewerten und Beurteilen](#grading-and-review-commands).

Im Terminal verwenden Sie `modelshot regrade SNAPSHOT`.

### KI-Beurteilung

Ein zweites Modell, das Freitextantworten bewertet. Die App zeigt seine Urteile und deren Kosten, aber nur ein eingegebener Befehl kann eine solche Beurteilung starten.

Der Abschnitt erscheint unter **Details** nur, wenn ein Beurteilungsmodell verwendet wurde. Er hat diese Zeilen:

- **Beurteilungsmodell** ist der Anbieter des Beurteilungsmodells. Der Name des Modells steht bei der Antwort, unter **Original und Verlauf der Beurteilungen**.
- **Antworten** zählt seine Antworten und nennt, wie viele **ohne brauchbares Urteil** kamen.
- **Kosten** sind die gemeldeten Kosten, als Betrag mit **USD gemeldet**. **(unvollständig)** heißt, dass ein Teil davon unbekannt ist. **Genaue Kosten der KI-Beurteilung nicht verfügbar** heißt, dass nichts gemeldet wurde.
- **Abrechnung** sagt, was dieser Anbieter meldet und was nicht.

Dieses Geld kommt zu den Kosten des Modells hinzu, das Sie testen. Ein beurteilter Snapshot enthält auch die früheren Kosten der KI-Beurteilung aus dem Snapshot, aus dem er entstanden ist. Zählen Sie also die Beträge der beiden nicht zusammen.

Der Befehl beurteilt immer nur eine Freitextantwort:

```sh
modelshot judge FILE --task replay-007 \
    --provider ollama --model NAME
```

`FILE` ist der Snapshot, und `replay-007` ist die ID der Frage aus der Liste unter [Antworten](#answers). Das Beurteilungsmodell erhält die Frage, die erwartete Antwort, die Kriterien und die Antwort. Ein Cloud-Anbieter braucht außerdem `--allow-remote`. Das Ergebnis ist ein neuer Snapshot. Siehe [Befehle zum Bewerten und Beurteilen](#grading-and-review-commands).

> Ein Beurteilungsmodell bei einem Cloud-Anbieter erhält Ihre Frage und die erwartete Antwort dazu, und der Anbieter kann Ihnen jede Anfrage in Rechnung stellen.

Das Urteil ist die Meinung eines anderen Modells. Es kann falsch sein, und Wörter in der Antwort können es in die Irre führen. Lesen Sie einige seiner Gründe selbst. Sie stehen unter **Warum dieser Score** mit dem Vermerk **KI-Beurteilung**.

Wenn die Antwort des Beurteilungsmodells nicht verwendet werden kann, bleibt die alte Bewertung, und der Befehl endet mit einem Fehler. Seine Antwort wird trotzdem bei der beurteilten Antwort gespeichert, unter **Unbrauchbare KI-Urteile (Bewertung unverändert)**.

Im Terminal fragt `modelshot judge SNAPSHOT --task ID --provider PROVIDER --model MODEL` ein Modell. Nur das Terminal kann die KI-Beurteilung starten.

### Scores nach Fähigkeit

Der Score für jede Art von Frage in einem Snapshot. Er zeigt, ob sich die verlorenen Punkte bei einer Fähigkeit häufen oder über alle verteilt sind.

Die Tabelle gehört zum Tab **Details**. Ein Vergleich zeigt an ihrer Stelle [Änderungen nach Fragengruppe](#changes-by-task-group).

| Spalte | Bedeutung |
| --- | --- |
| **Fähigkeit** | Die Kategorie und die Fähigkeit, etwa Logisches Denken / Reihenfolge. |
| **Fragen** | **Wiederholt** oder **Neu**. |
| **Score** | Der Durchschnitt der bewerteten Fragen. Ein Strich heißt, dass es keine gibt. |
| **Bewertet** | Bewertete und geplante Antworten. Gelb, wenn einige fehlen. |
| **Spannweite pro Frage** | Nur bei mehreren Versuchen: wie weit die Scores einer Frage auseinanderliegen. |

Hinter der Anzahl kann **1 reiner Formatfehler** stehen: richtiger Inhalt in der falschen Form.

Für die Spannweite nimmt Modelshot bei jeder Frage den höchsten Score minus den niedrigsten und bildet den Durchschnitt dieser Differenzen. Bei 0,0 % erhielt jede mehrmals gestellte Frage jedes Mal denselben Score. Eine große Spannweite heißt, dass einzelne Antworten dieses Modells wenig aussagen. Ein Strich heißt, dass keine Frage zwei bewertete Antworten hat.

Bei **Schnell** enthält jede Zeile eine einzige Frage. Ein niedriger oder ein voller Score ist dort eine Antwort und keine Fähigkeit. Der Hinweis **Extreme Scores können die Empfindlichkeit begrenzen.** unter der Tabelle heißt, dass ein Score von 100 % keine Verbesserung und einer von 0 % keinen Rückgang zeigen kann.

Unter einer Fähigkeit mit mindestens 12 wiederholten oder mindestens 12 neuen Fragen, die alle bewertet sind, können zwei Hinweise erscheinen:

- **Möglicher Deckeneffekt · alle perfekt**: Die Fragen sind möglicherweise zu leicht, um eine Verbesserung zu zeigen.
- **Möglicher Bodeneffekt · alle null**: Die Fragen sind möglicherweise zu schwer, um einen Rückgang zu zeigen.

Der mitgelieferte Benchmark hat weniger Fragen pro Fähigkeit. Sie begegnen diesen Hinweisen deshalb nur bei einem Benchmark aus einer Datei. Schwerere oder leichtere Fragen in dieser Datei können dann mehr zeigen. Bei simulierten Durchläufen erscheinen sie nie.

Im Terminal gibt `modelshot inspect SNAPSHOT --skills` diese Tabelle aus.

### Modell und Einstellungen

Was Sie angefordert haben, was laut Anbieter geantwortet hat und die Einstellungen, die mit jeder Anfrage gesendet wurden. Sehen Sie hier nach, wenn zwei Durchläufe voneinander abweichen und Sie den Grund wissen wollen.

Die Angaben gehören zum Tab **Details** und bestehen aus zwei Gruppen.

**Was angefordert wurde** ist das, was Sie gewählt haben:

| Zeile | Bedeutung |
| --- | --- |
| **Modell** | Die [Modell-ID](#model-identifier), die Sie eingegeben haben. |
| **Testgegenstand** | Was getestet wurde: **API**, **Lokales Modell**, **Simulation**, **Endkunden-App**, **Agent** oder **Unbekannt**. |
| **Endpunkt** | Die [Adresse](#server-address) eines lokalen Servers, wenn Sie eine festgelegt haben. |
| **Limits** | [Zeitlimit](#timeout), [Neuversuche](#retries) und [Anfragelimit](#max-requests). |
| **Kostenstopp** | Die [gemeldeten Kosten in USD](#stop-after-reported-usd), ab denen der Durchlauf stoppt, wenn Sie einen Betrag festgelegt haben. |
| **Temperatur**, **Top-p**, **Denkaufwand** | Die Einstellungen, die Sie gewählt haben. |
| **Ausgabelimit**, **System-Prompt** | Die längste Antwort, die Sie erlaubt haben, und Ihr Text vor jeder Frage. |
| **Tools** | Ob das Modell andere Programme verwenden konnte. Modelshot selbst erlaubt das nie. |
| **Nicht festgelegt** | Einstellungen, die Sie leer gelassen haben und die deshalb der Anbieter bestimmt hat. |
| **Versuche**, **Seeds** | Wie oft jede Frage gestellt wurde und die Zahlen, die die Fragen bestimmt haben. |

Bei einem Benchmark aus einer Datei kommen **Benchmark** und, wenn die Datei sie enthält, **Autor**, **Lizenz**, **Quelle**, **Auswahl** und **SHA-256** hinzu. Die ersten vier davon sind Angaben seines Autors. **SHA-256** ist eine Prüfsumme des Inhalts der Datei, die Modelshot prüft.

**Was zurückkam** ist das, was der Anbieter gemeldet und was Modelshot gemessen hat:

| Zeile | Bedeutung |
| --- | --- |
| **Modell**, **Version**, **Host** | Das Modell, das geantwortet hat, seine Version und der Dienst, auf dem es lief, in den Worten des Anbieters. |
| **Fingerabdruck** | Ein Code, den manche Anbieter für ihre aktuelle Konfiguration senden. |
| **Lokale Prüfsumme** | Die Prüfsumme einer Modelldatei in Ollama. |
| **Antwortzeit** | Die Zeit pro Antwort in Millisekunden. |
| **Genutzte Neuversuche** | Anfragen, die wiederholt werden mussten. |
| **Eingabe-Token**, **Ausgabe-Token**, **Reasoning-Token** | Die Textstücke, die der Anbieter gezählt hat, und in wie vielen Antworten. |
| **Nicht gemeldet** | Alles andere, was niemand angegeben hat. Es heißt nicht null oder ausgeschaltet. |

Wenn Antworten von mehreren Versionen oder Hosts kamen, wiederholen sich deren Zeilen.

Unter **Antwortzeit** hat die Hälfte der Antworten höchstens die Zeit unter **Median** gebraucht, und 95 von 100 höchstens die unter **p95**. Die Zeit schließt Neuversuche und die Pausen dazwischen ein.

Die Einstellungen haben eigene Abschnitte: [Temperatur](#temperature), [Top-p](#top-p), [Max. Ausgabe-Token](#output-token-cap), [Denkaufwand](#reasoning-effort), [System-Prompt](#system-prompt) und [Seed](#seed).

In einem Vergleich nennt der Tab **Analyse** die Unterschiede unter **Abweichende Einstellungen**. Siehe [Grenzen eines Vergleichs](#limits-of-a-comparison).

Ein Anbieter kann den Namen eines Modells behalten und ändern, was dahintersteht. Ein gleicher Name, eine gleiche Version oder ein gleicher Fingerabdruck beweist nicht, dass dasselbe Modell geantwortet hat.

Im Terminal führt `modelshot inspect SNAPSHOT` auf, was angefordert wurde und was der Anbieter gemeldet hat.

### Änderungen nach Fragengruppe

Die Scores vorher und nachher für jede Kategorie, mit jeder Änderung auf derselben Skala gezeichnet. So sehen Sie, von welchen Arten von Fragen ein Unterschied kommt.

Das ist der wichtigste Teil des Tabs **Analyse** in einem Vergleich. **Wiederholt, alle** und **Neu, alle** umfassen den ganzen Benchmark, und die Kategorien stehen jeweils darunter.

| Spalte | Bedeutung |
| --- | --- |
| **Vorher**, **Nachher** | Die beiden Scores. Die kleinen Zahlen sind bewertete und geplante Antworten, gelb, wenn einige fehlen. |
| **Änderung** | Der Unterschied in Prozentpunkten. |
| Das Diagramm | Ein Punkt bei der Änderung. Ein Balken zeigt das 95-%-Intervall. In einem sehr schmalen Fenster fehlt das Diagramm. |
| **Exakter Test** | p für die wiederholten Fragen. Bei einer Kategorie steht darunter auch **Holm**. |

**Vorher** und **Nachher** verwenden nur, was in beiden Durchläufen nach derselben Methode bewertet wurde. Sie können deshalb von den Scores abweichen, die jeder Snapshot allein zeigt. Ein Strich heißt, dass keine Frage dieser Gruppe in beiden auf dieselbe Weise bewertet wurde.

Ein Punkt ist rot für niedriger, grün für höher und grau für keine Änderung. Ein hohler Punkt hat kein Intervall. Die üblichen Gründe sind zu wenige Fragen, Antworten, die sich kaum unterscheiden, oder neue Fragen, die in beiden Durchläufen vorkamen. Zeigen Sie mit der Maus auf eine Zeile, um den Grund zu lesen.

Den exakten Test und das Intervall erklärt [Wie sicher ein Vergleich ist](#how-sure-a-comparison-is). In der Statistik heißt der Test exakter McNemar-Test. Er zählt Antworten, die von der vollen Punktzahl zu weniger gewechselt haben oder umgekehrt. Ein Strich heißt, dass es keinen Test gibt. Das gilt für alle neuen Fragen und für Fragen, die mehrmals gestellt wurden.

Bei mehreren Kategorien kann eine davon durch Glück die 5-%-Schwelle erreichen. **Holm** ist p nach einer Korrektur dafür, die nach ihrem Autor benannt ist. Der Wert ist nie kleiner als p. Bei einer Kategorie lesen Sie **Holm**. Bei **Wiederholt, alle** lesen Sie p.

Ein Beispiel aus einem simulierten Durchlauf mit **Normal**: **Wiederholt, alle** sank um 36,0 %-Punkte mit p = 0,0039. Programmieren verlor alle fünf Fragen, das ergibt p = 0,0625 und Holm 0,3125. Der gesamte Rückgang wäre also durch Zufall selten, aber fünf Fragen sind zu wenige, um beim Programmieren allein sicher zu sein.

Legen Sie Ihre Frage fest, bevor Sie nachsehen. Wenn Sie viele Zeilen nach der größten Änderung absuchen, zeigt Ihnen oft schon das Glück eine.

Im Terminal gibt `modelshot compare BASELINE LATEST --skills` die Scores jeder Fähigkeit in beiden Snapshots aus.

### Grenzen eines Vergleichs

Führt auf, was diesen Vergleich irreführend machen kann, so wie es sich aus den beiden Dateien ergibt. Jede Zeile nennt etwas, das Sie prüfen sollten, bevor Sie dem Unterschied vertrauen.

Sie finden es im Tab **Analyse** unter **So lesen Sie diese Tabelle**, neben der Tabelle oder, wenn das Fenster nicht breit ist, darunter. Zuerst lesen Sie, wie viele Antworten einander zugeordnet wurden, etwa **25/25 Versuche zu wiederholten Fragen einander zugeordnet.**, und warum ein Intervall fehlt. Die üblichen Gründe sind zu wenige Fragen oder Antworten, die kaum schwanken. Der Rat **Versuchen Sie es mit dem Umfang „Gründlich“** meint die Kachel **Gründlich**. Bei bewerteten [Zusatzaufgaben](#extra-tasks) hilft das nicht, weil jede unter den neuen Fragen allein eine Gruppe bildet.

Dann führt **Grenzen dieses Vergleichs** auf, was zutrifft:

| Text in der Zeile | Was er für Sie heißt |
| --- | --- |
| **SIMULIERT** | Vorgefertigte Antworten. Nichts hier betrifft ein echtes Modell. |
| **UNVOLLSTÄNDIG** | Antworten hatten vorher eine Bewertung und haben jetzt keine. |
| **ausgeschlossen, weil das Gegenstück oder der Score fehlt** | Die Zahl davor sagt, wie viele Antworten sich nicht vergleichen ließen. |
| **Selbstvergleich** | Sie haben zweimal denselben Snapshot ausgewählt. |
| **Umgekehrte Abfolge** | Vergleichsbasis und aktueller Snapshot sind verkehrt herum. Vertauschen Sie sie. |
| **Der zweite Durchlauf ist nicht direkt aus dem ersten entstanden** | Der aktuelle Snapshot ist keine erneute Befragung mit genau dieser Vergleichsbasis. Die Fragen stimmen trotzdem überein. |
| **Es gibt frühere Beurteilungen** | Eine Person oder ein Beurteilungsmodell hat in einer der Dateien eine Antwort beurteilt. Sehen Sie sich diese Antworten an. |
| **Die Prompts der neuen Fragen überschneiden sich** | Einige neue Fragen kamen in beiden Durchläufen vor, deshalb gibt es für neue Fragen kein Intervall. |
| **Die Zahl der Operationen in den neuen Fragen unterscheidet sich** | Die Mischung der neuen Fragen hat sich geändert. Siehe [Operationen der neuen Fragen](#fresh-operations). |
| **Gruppen neuer Fragen mit gemischten Bewertungsarten** | Gruppen, die auf verschiedene Weise bewertet wurden, werden nicht berücksichtigt. |
| **Die Scores für wiederholte und neue Fragen haben sich weiter voneinander entfernt** | Der Abstand zwischen den beiden Scores ist um 5 Punkte oder mehr gewachsen. |

Die letzte Zeile verwendet das Wort Kontamination. Es heißt, dass ein Modell die Fragen schon vorher gesehen hat, zum Beispiel im Training. Ein wachsender Abstand allein zeigt das nicht.

Wenn Gruppen nicht berücksichtigt wurden, können Sie mit `modelshot compare` und der Option `--method` nach einer einzigen Bewertungsmethode vergleichen. In der App gibt es diese Wahl nicht.

Eine weitere Zeile zählt niedrigere Scores, bei denen nur die Form falsch war, zum Beispiel **Bei 3/9 Versuchen zu wiederholten Fragen mit niedrigerem Score stimmt der Inhalt, aber nicht das Format.** Lesen Sie diese Antworten, bevor Sie sie falsch nennen.

**Abweichende Einstellungen** führt jede Einstellung mit ihrem Wert in beiden Durchläufen auf, in der englischen Oberfläche zum Beispiel `temperature from unset to 0.2`. Eine geänderte Einstellung kann einen geänderten Score erklären. In der Liste fehlt nur [Stopp ab gemeldeten Kosten (USD)](#stop-after-reported-usd). Jeder Snapshot zeigt den Betrag unter **Kostenstopp**, wenn einer festgelegt war. Ein anderer System-Prompt, eine andere Version der App oder ein anderer gemeldeter Modellname wird nur erwähnt, ohne die Werte. Wenn der Anbieter nichts meldet, kann Modelshot eine Änderung auf seiner Seite nicht sehen.

**Operationen der neuen Fragen nach geplanter Stufe** schließt die Liste ab. Siehe [Operationen der neuen Fragen](#fresh-operations).

Eine leere Liste macht einen Vergleich nicht sicher. Die Dateien zeigen nicht alles, was abweichen kann, zum Beispiel, wie ausgelastet der Dienst war.

Im Terminal führt `modelshot compare BASELINE LATEST --details` sie auf.

### Operationen der neuen Fragen

Zählt, wie viele neue Fragen jeder Sorte die beiden Durchläufe enthielten. Wenn sich die Mischung unterscheidet, kann sich der Score für neue Fragen ändern, ohne dass sich am Modell etwas geändert hat.

Eine Operation ist eine Sorte innerhalb einer Art von Fragen. Die Fragen mit ganzen Zahlen verlangen zum Beispiel eine Gleichung, einen Median oder eine Anzahl von Paaren. Die Liste steht am Ende des Tabs **Analyse** unter **Operationen der neuen Fragen nach geplanter Stufe** und liest sich so:

- **Rechnen mit ganzen Zahlen S1 / Median · von 1 auf 1**

Das heißt: Stufe 1, eine solche Frage in der Vergleichsbasis und eine im aktuellen Snapshot. **S1** bis **S3** sind die [Stufen](#difficulty).

Was Sie damit tun können:

- Gleiche Zahlen sind normal. Eine erneute Befragung plant dieselben Sorten und ändert darin nur die Zahlen und Wörter.
- Verschiedene Zahlen können bei Snapshots aus einer älteren Version von Modelshot vorkommen. Dann steht auch **Die Zahl der Operationen in den neuen Fragen unterscheidet sich innerhalb der geplanten Stufen** unter den [Grenzen](#limits-of-a-comparison). Vertrauen Sie in diesem Fall eher dem Score für wiederholte Fragen.

Gleiche Zahlen beweisen nicht, dass beide Reihen von Fragen gleich schwer waren. Die Liste umfasst nur die mitgelieferten Fragen, von denen es Sorten gibt. Bei einem Benchmark aus einer Datei fehlt sie.

Im Terminal gibt `modelshot compare BASELINE LATEST --details` auch diese Zahlen aus.

### Bericht exportieren

Speichert einen Snapshot oder einen Vergleich als eine einzige Webseiten-Datei, die sich in jedem Browser ohne Netzwerk öffnen lässt. Sie wählen, wie viel privater Text darin steht.

1. Öffnen Sie das Ergebnis und wählen Sie **Bericht exportieren**. Die Schaltfläche fehlt, solange sich zwei Snapshots nicht vergleichen lassen.
2. Wählen Sie **Alle Inhalte** oder **Nur Gesamtwerte**.
3. Öffnen Sie **Ausgewählte Snapshots**, um zu prüfen, was hineinkommt.
4. Wählen Sie **Snapshot als HTML exportieren…** oder **Vergleich als HTML exportieren…**, dann einen Ordner und einen Namen. Beides ist schon eingetragen, Sie können also auch sofort speichern.

Der Ordner ist `exports` in Ihrem [Datenordner](#data-folder). Der Name ist der Zeitpunkt des Exports in UTC, zum Beispiel `modelshot-2026-12-22T14-05-09.123Z.html`. So erhält jeder Bericht einen eigenen Namen, und die Namen sortieren sich nach der Zeit. Sie können einen anderen eingeben. `.html` wird ergänzt, wenn Sie es weglassen.

Eine Bestätigung beginnt mit **Bericht gespeichert unter** und nennt die Datei. Eine vorhandene Datei wird nie ersetzt. Geben Sie in diesem Fall einen anderen Namen ein.

| Auswahl | Was die Datei enthält |
| --- | --- |
| **Alle Inhalte** | Fragen, erwartete Antworten, Antworten des Modells, Einstellungen, Kosten und Beurteilungen. |
| **Nur Gesamtwerte** | Scores, den Anteil bewerteter Antworten, die Zahl der Antworten pro Status und die Vorbehalte eines Vergleichs. |

Zu Beginn ist **Alle Inhalte** ausgewählt.

> Ein Bericht mit allen Inhalten enthält private Prompts, Antworten, Einstellungen und die Belege der Beurteilungen. Lesen Sie die Datei selbst, bevor Sie sie jemandem senden.

**Nur Gesamtwerte** lässt das Modell, die Kosten und alle Texte weg. Bei einem Benchmark aus einer Datei stehen dort nur die Gesamtwerte, ohne die Namen seiner Kategorien. Die Scores bleiben, und jemand, der den Benchmark kennt, erkennt den Durchlauf möglicherweise trotzdem.

**Verlauf einschließen** gibt es bei **Alle Inhalte**, und es ist zuerst ausgeschaltet. Es fügt die Scores und Daten früherer vollständiger Snapshots mit demselben Benchmark, demselben Modell und denselben Einstellungen hinzu, aber nicht deren Antworten. Der Bericht zeichnet daraus ein Diagramm. Das Kästchen ist grau, mit **Es gibt noch keinen Verlauf.**, wenn es weniger als zwei solche Snapshots gibt. Beurteilte, neu bewertete, wiederhergestellte und unvollständige Snapshots haben keinen Verlauf.

Der Bericht ist eine einzige Seite auf Englisch mit **Overview**, **Metrics** und **Evidence** und einer Schaltfläche **Print report**. Unter **Evidence** können Sie die Antworten durchsuchen und filtern. Bei **Nur Gesamtwerte** fehlt dieser Teil. Der Bericht lädt nichts aus dem Internet, braucht aber JavaScript, den Programmteil einer Webseite. Ohne JavaScript, zum Beispiel in manchen Vorschauen, sehen Sie eine Zeile, die Sie bittet, es einzuschalten, und Überschriften ohne Ergebnisse. Speichern Sie die Datei und öffnen Sie sie in einem Browser.

Ein Bericht ist zum Lesen da. Modelshot kann ihn weder öffnen noch damit ein Modell erneut befragen. Behalten Sie also auch den Snapshot. Für eine JSON-Datei verwenden Sie den Befehl `modelshot export`. Siehe [Befehle für Export und Verlauf](#export-and-history-commands).

Im Terminal schreibt `modelshot export SNAPSHOT` ihn, und `--redact` lässt nur die Gesamtwerte übrig.

## Benchmarks

Ein Benchmark ist eine Liste von Fragen mit ihren richtigen Antworten. Jeder Snapshot stellt die Fragen eines Benchmarks, und später stellen Sie sie noch einmal, um zu sehen, was sich geändert hat. Dieses Kapitel zeigt, welche Benchmarks Sie haben, wie Sie in einen hineinsehen und wie Sie einen hereinholen oder weitergeben.

Um eigene Fragen zu schreiben, gehen Sie zu [Neuer Benchmark](#new-benchmark).

### Seite „Benchmarks“

Die Seite mit allen Benchmarks auf diesem Computer: die mitgelieferten, die Sie geschrieben oder gespeichert haben, und ein öffentliches Beispiel. Hier wird kein Modell befragt, und nichts kostet Geld.

Wählen Sie **Benchmarks** in der Seitenleiste, oder drücken Sie Strg und 2. Wenn Sie nicht wissen, wo Sie anfangen sollen, suchen Sie hier Ihren Fall:

| Sie wollen | Wählen Sie |
| --- | --- |
| Ein Modell messen und nichts schreiben | **Schnell**, **Normal** oder **Gründlich** |
| Nach Ihrem eigenen Thema oder Ihrer Arbeit fragen | **Neuer Benchmark** |
| Fragen verwenden, die in einer Tabelle stehen | **Neuer Benchmark**, dann **Fragen aus einer Tabelle einfügen** |
| Eine Datei öffnen, die Ihnen jemand geschickt hat | **Benchmark importieren…** |
| Benchmarks finden, die andere teilen | **Marktplatz durchsuchen** |
| Einen gespeicherten Benchmark verwenden oder ändern | Seine Zeile unter **Ihre Bibliothek** |
| Sehen, wie ein fertiger Benchmark aussieht | **BIG-Bench Extra Hard** |

Die Seite hat drei Listen:

- **Mitgeliefert** enthält [Fragen, die Modelshot selbst erzeugt](#built-in-benchmarks). Wenn Sie eine Zeile wählen, öffnet sich damit ein neuer Snapshot.
- **Ihre Bibliothek** enthält [die Benchmarks, die Sie auf diesem Computer gespeichert haben](#your-library). Wenn Sie eine Zeile wählen, [sehen Sie, was darin ist](#preview-a-benchmark).
- **Öffentliches Beispiel** enthält [veröffentlichte Fragen, die mit der App kommen](#public-example).

Sie können andere Seiten besuchen und zurückkommen. Ein Benchmark, den Sie gerade lesen oder schreiben, ist dann noch da. Um einen zu verlassen, den Sie nur lesen, wählen Sie **Zurück**, oder wählen Sie in der Seitenleiste noch einmal **Benchmarks**. Während Sie einen Benchmark schreiben, zeigt diese Seite Ihren Entwurf statt der Listen. **Zurück** führt hinaus und fragt zuerst nach, wenn etwas verloren ginge.

Im Terminal zeigt `modelshot benchmark list` sie an.

### Mitgelieferte Benchmarks

Drei fertige Reihen von Fragen, die Modelshot auf Ihrem Computer erzeugt. Damit messen Sie ein Modell, ohne etwas zu schreiben. Sie unterscheiden sich nur in der Zahl der Fragen.

| Zeile | Fragen | Wiederholte und neue |
| --- | --- | --- |
| **Schnell** | 12 | 6 und 6 |
| **Normal** | 50 | 25 und 25 |
| **Gründlich** | 100 | 50 und 50 |

Die Fragen betreffen Programmierung, Mathematik, logisches Denken, Anweisungen und Kontext. Die wiederholten sind bei jeder [erneuten Befragung](#recheck) dieselben. Die neuen ändern sich jedes Mal, ein Modell kann sie also nicht auswendig kennen. Siehe [Score für wiederholte Fragen](#replay-score) und [Score für neue Fragen](#fresh-score).

Wenn Sie eine Zeile wählen, öffnet sich [Neuer Snapshot](#new-snapshot), und dieser Umfang ist ausgewählt. Dabei wird nichts gestartet und nichts gesendet. Wenn dort ein eigener Benchmark ausgewählt war, tritt der mitgelieferte an seine Stelle. [Zusatzaufgaben](#extra-tasks), die in diesem Formular eingeschaltet sind, kommen zu den Zahlen oben hinzu.

Beginnen Sie mit **Schnell**, um zu sehen, wie alles funktioniert. Mehr Fragen dauern länger, kosten bei einem kostenpflichtigen Anbieter mehr und machen kleine Änderungen leichter erkennbar. [Umfang des Benchmarks](#benchmark-size) hilft Ihnen bei der Entscheidung.

Diese Fragen sind keine Datei. Modelshot erzeugt sie aus einer Zahl, die [Seed](#seed) heißt. Deshalb können Sie sie auf dieser Seite nicht öffnen, bearbeiten oder exportieren. Trotzdem können Sie vor einem Durchlauf jede Frage lesen, im Formular für einen neuen Snapshot oder auf der Seite, die Sie um Ihre Autorisierung bittet. Siehe [Fragen in einem Durchlauf](#questions-in-a-run) und [Details der Anfrage](#request-details).

Im Terminal beschreibt `modelshot benchmark show quick`, `standard` oder `thorough` einen davon.

### Ihre Bibliothek

Die Liste der Benchmarks, die Sie auf diesem Computer gespeichert haben. Wählen Sie einen, um seine Fragen zu lesen, ihn in einem Snapshot zu verwenden, ihn zu ändern oder zu teilen.

Ein Benchmark kommt auf drei Wegen hierher:

- Sie schreiben einen und wählen **Benchmark speichern**. Siehe [Benchmark speichern](#save-a-benchmark).
- Sie öffnen eine Datei oder das öffentliche Beispiel und wählen **Zur Bibliothek hinzufügen**. Die Meldung ist **In Ihrer Bibliothek gespeichert.**
- Sie laden einen vom [Marktplatz](#marketplace-page) herunter.

Vor dem ersten steht in der Liste **Noch keine eigenen Benchmarks**.

Eine Zeile zeigt den Namen, die Version, die Zahl der Fragen und wie lange es her ist, dass die Datei geschrieben wurde. Wenn zwei gleich aussehen würden, steht in jeder Zeile auch, was nur dieser Benchmark hat: sein Autor, sonst seine Bedingungen, sonst ein Merkmal der Datei. Der neueste Benchmark steht zuerst. Andere Versionen mit demselben Namen folgen darauf, sie bleiben also zusammen. Wenn Sie eine Änderung speichern, ersetzt sie nie die frühere Version. Es kommt eine weitere Zeile hinzu.

| Bedienelement | Was es macht |
| --- | --- |
| Eine Zeile | Liest die Datei noch einmal, prüft sie und [zeigt, was darin ist](#preview-a-benchmark). |
| **Aktualisieren** | Liest den Ordner noch einmal. Verwenden Sie es, nachdem Sie außerhalb der App eine Datei hinzugefügt oder entfernt haben. |
| **Marktplatz durchsuchen** | Öffnet die [öffentliche Liste](#marketplace-page) der Benchmarks, die andere teilen. |

**Diese Datei kann nicht gelesen werden** steht in einer Zeile, wenn die Datei beschädigt ist oder von Hand geändert wurde. Ihr Name in der Liste ist dann der Dateiname. Wählen Sie die Zeile, um den Grund zu sehen, und schlagen Sie ihn unter [Ein Benchmark wird nicht angenommen](#a-benchmark-is-not-accepted) nach.

Jeder Benchmark ist eine Datei im Ordner `benchmarks` Ihres [Datenordners](#data-folder). Auf der Seite gibt es keine Schaltfläche, um einen zu löschen. Löschen Sie die Datei in diesem Ordner und wählen Sie dann **Aktualisieren**. Eine `.modelshot-pack`-Datei, die Sie in den Ordner kopieren, erscheint auf dieselbe Weise in der Liste.

Jeder Snapshot behält seine eigene Kopie der Fragen und Antworten, die er verwendet hat. Sie können also hier einen Benchmark löschen und die Snapshots, die damit entstanden sind, trotzdem lesen, vergleichen und wiederholen.

Im Terminal zeigt `modelshot benchmark list` sie an, und `modelshot benchmark add FILE` fügt einen Benchmark hinzu.

### Benchmark importieren

Öffnet eine Benchmark-Datei von einer anderen Person oder einem anderen Computer oder eine Textdatei mit Fragen aus einer Tabelle. Sie sehen zuerst alles. Es wird nichts gespeichert, gesendet oder ausgeführt.

1. Wählen Sie auf der Seite **Benchmarks** die Schaltfläche **Benchmark importieren…**. Sie können auch in der [Suche](#find-anything) `import` eingeben und die Eingabetaste drücken. Oder ziehen Sie die Datei auf das Fenster und machen Sie bei Schritt 3 weiter.
2. Das Fenster **Benchmark importieren** öffnet sich in Ihrem Ordner für Downloads oder, wenn es keinen gibt, in Ihrem persönlichen Ordner. Nach dem ersten Mal öffnet es sich in dem Ordner, den Sie zuletzt verwendet haben, bis Sie Modelshot schließen. Wählen Sie die Datei aus und dann **Öffnen**.
3. Sehen Sie sich an, was sich öffnet, und entscheiden Sie dort, ob Sie es behalten wollen.

Was sich öffnet, hängt von der Endung der Datei ab:

| Endung | Was geschieht |
| --- | --- |
| `.modelshot-pack` | Die [Vorschau](#preview-a-benchmark) öffnet sich. Wählen Sie **Zur Bibliothek hinzufügen**, um den Benchmark zu behalten, oder **In neuem Snapshot verwenden**, um ihn zu verwenden, ohne ihn zu behalten. Wenn Sie ohne eines von beiden zurückgehen, wird nichts behalten. |
| `.csv`, `.tsv` oder `.txt` | Die Seite [Fragen aus einer Tabelle](#questions-from-a-spreadsheet) öffnet sich mit den gefundenen Fragen. Wenn Sie gerade einen Benchmark schreiben, sind sie für diesen. |
| `.xlsx`, `.xls`, `.ods` oder `.numbers` | Diese lassen sich nicht öffnen. Die Meldung bittet Sie, die Tabelle als CSV zu speichern oder ihre beiden Spalten zu kopieren und einzufügen. CSV ist eine einfache Textform, die jedes Tabellenprogramm schreiben kann. |

Das Fenster führt nur Ordner und Dateien der ersten beiden Arten auf. Um jede Datei zu sehen, öffnen Sie die Liste unten rechts und wählen Sie **Alle Dateien**.

Modelshot liest eine Datei als Text und führt nie etwas daraus aus. Eine Benchmark-Datei kann bis zu 4 MiB groß sein, etwa vier Millionen Buchstaben, und eine Textdatei bis zu 1 MiB. Eine Datei wird abgewiesen, wenn sie gegen eine Regel verstößt, nach dem Speichern geändert wurde oder einen API-Schlüssel enthält, den Modelshot in dieser Sitzung kennt. [Ein Benchmark wird nicht angenommen](#a-benchmark-is-not-accepted) erklärt die Meldungen.

Eine Benchmark-Datei trägt eine Prüfsumme, einen kurzen Code, der aus ihrem Inhalt gebildet wird. Eine passende Prüfsumme zeigt, dass sich der Inhalt unterwegs nicht geändert hat. Sie beweist nicht, wer ihn geschrieben hat, dass die Antworten richtig sind oder dass Sie ihn weitergeben dürfen.

Im Terminal verwenden Sie `modelshot benchmark add FILE`.

### Öffentliches Beispiel

Ein fertiger Benchmark aus 30 veröffentlichten Fragen zum logischen Denken, der mit der App kommt. Öffnen Sie ihn, um einen vollständigen Benchmark zu sehen, oder verwenden Sie ihn als schwierigeren Test als die mitgelieferten.

Die Zeile heißt **BIG-Bench Extra Hard**. Wenn Sie sie wählen, öffnet sich die [Vorschau](#preview-a-benchmark), und nichts wird heruntergeladen. In der Vorschau, in einem neuen Snapshot und in den Ergebnissen heißt der Benchmark `BBEH-Modelshot-30`.

BIG-Bench Extra Hard, kurz BBEH, ist eine öffentliche Reihe schwieriger Fragen. Diese Auswahl hat 10 Fragen zum Rechnen in mehreren Schritten, 10 zu Positionen im Raum und 10 zur zeitlichen Reihenfolge. Alle haben Stufe 3 und werden als [Kurze Antwort](#how-to-check-the-reply) geprüft. Jeder Snapshot stellt dieselben 30, und jede ist 3,33 Punkte eines Scores von 100 wert.

Das sollten Sie wissen, bevor Sie ihn bei einem echten Modell verwenden:

- Die Fragen sind lang. Ein Durchlauf sendet etwa 27.000 [Token](#words-used-in-the-app) Text, noch ohne Antworten. Das ist eine Schätzung mit vier Buchstaben pro Token. Ein kostenpflichtiger Anbieter verlangt dafür Geld.
- Ein Modell braucht möglicherweise eine lange Antwort, um eine Frage zu lösen. Eine abgeschnittene Antwort erhält keine Bewertung. Wenn das geschieht, erhöhen Sie das [Ausgabelimit](#output-token-cap).
- Die Fragen verlangen keine Zeile mit `The answer is:`, aber die Prüfung sucht danach. Ohne diese Zeile kann nur eine Antwort richtig sein, deren erste Zeile die Antwort und sonst nichts ist. Schreiben Sie `End your reply with one line in this form: The answer is: X` in den [System-Prompt](#system-prompt) und lassen Sie ihn in jedem Durchlauf gleich.
- Die Fragen sind öffentlich. Ein Modell hat sie möglicherweise im Training gesehen, ein hoher Score kann also Erinnerung sein.
- Die Auswahl ist klein und inoffiziell. Vergleichen Sie ihren Score nicht mit veröffentlichten Ergebnissen, und lesen Sie ihn nicht als Maß für allgemeine Fähigkeiten.

Die Fragen gehören ihren Autoren und werden unter [CC BY 4.0](https://creativecommons.org/licenses/by/4.0/) geteilt. Wenn Sie eine Kopie ändern oder weitergeben, behalten Sie den Autor, die Bedingungen der Weiterverwendung und den Text über die Quelle bei. Dieser Text bittet darum, die Fragen aus Trainingsdaten herauszuhalten.

Im Terminal beschreibt `modelshot benchmark show example` ihn, und `modelshot snapshot --pack example` verwendet ihn.

### Vorschau eines Benchmarks

Zeigt alles in einem Benchmark, bevor Sie ihn verwenden: wer ihn geschrieben hat, jede Frage, jede richtige Antwort und wie eine Antwort geprüft wird. Beim Lesen wird nichts gesendet.

Die Seite **Benchmark** öffnet sich, wenn Sie eine Zeile Ihrer Bibliothek oder das öffentliche Beispiel wählen, eine Benchmark-Datei öffnen oder einen Benchmark speichern, den Sie geschrieben haben. Sie zeigt auch die Fragen eines Benchmarks vom Marktplatz.

| Schaltfläche | Was sie macht |
| --- | --- |
| **In neuem Snapshot verwenden** | Öffnet [Neuer Snapshot](#new-snapshot), und dieser Benchmark ist ausgewählt. Dabei wird noch nichts gestartet und nichts gesendet. |
| **Zur Bibliothek hinzufügen** | Bewahrt eine Kopie auf diesem Computer auf. Die Schaltfläche fehlt, wenn genau dieser Benchmark schon in [Ihrer Bibliothek](#your-library) ist. |
| **Bearbeiten** | Öffnet eine Kopie im [Editor](#benchmark-editor), um sie zu ändern oder nur einige ihrer Fragen zu übernehmen. Diese Version bleibt, wie sie ist. |
| **Zurück** | Führt zum Marktplatz zurück, wenn Sie von dort gekommen sind. Sonst führt es zu Ihrem Entwurf, wenn Sie einen schreiben, und andernfalls zu den Listen. |

Von oben nach unten sehen Sie:

- Den Namen, die Version und die Zahl der Fragen.
- Den Autor und die Bedingungen der Weiterverwendung.
- Ob jeder Snapshot dieselben Fragen stellt oder ob er eine Variante jeder Frage wiederholt und dazu eine andere stellt, die sich ändert. Siehe [Mehrere Varianten einer Frage](#several-versions-of-a-question).
- **Quelle und Prüfung**, zuerst geschlossen: woher die Fragen stammen, wie sie ausgewählt wurden, eine Zahl mit dem Namen **Seed der Auswahl** und die Prüfsumme. Der Seed ist eine Zahl, mit der manche Autoren Fragen auswählen. Er ist **nicht angegeben**, wenn es keinen gibt. **SHA-256 geprüft** heißt, dass der Inhalt zu seiner Prüfsumme passt. Es beweist nicht, wer ihn geschrieben hat.
- **Kopie weitergeben**, zuerst geschlossen: die Schaltfläche, um den Benchmark zu [exportieren](#export-a-benchmark), und die, um ihn zu [veröffentlichen](#publish-a-benchmark). Die zweite erscheint, sobald Sie die Seite **Marktplatz** geöffnet haben.
- **Fragen**: eine Zeile für jede Frage, mit ihrer ersten Zeile und wie eine Antwort geprüft wird. Wählen Sie eine Zeile, um sie zu öffnen.

Eine geöffnete Zeile zeigt das Thema, die Fähigkeit, die Stufe und die ID der Frage. Die Fähigkeit fehlt, wenn sie dasselbe ist wie das Thema. Danach kommen die ganze Frage, wie das Modell sie erhält, die richtige Antwort und die Erklärung. Das Modell erhält nur die Frage. Bei einer Frage, die eine Person beurteilt, steht auch **Was eine gute Antwort leisten muss**. Die zwei Schaltflächen rechts kopieren die Frage und die Antwort. Langer Text wird gekürzt, mit einem Link, der alles zeigt.

**Diese Datei enthält keine eigene Prüfsumme. Prüfen Sie den Autor und die Bedingungen der Weiterverwendung.** erscheint bei einer Datei, die ein anderes Programm ohne Herkunftsangaben geschrieben hat. Sie können sie so verwenden, wie sie ist. Wenn Sie **Bearbeiten** wählen und speichern, erhält sie Herkunftsangaben und eine Prüfsumme. Füllen Sie zuerst die Herkunftsangaben aus, denn der Editor kann dort nur `Unknown` und `Check original terms` eintragen.

Nach **In neuem Snapshot verwenden** steht der Name des Benchmarks im Formular in der vierten Kachel unter **Benchmark**. [Zusatzaufgaben](#extra-tasks), [Schwierigkeit](#difficulty) und [Als Standard speichern](#save-defaults) gehören zu den mitgelieferten Fragen und sind deshalb ausgeblendet. Wenn Sie Ihren Benchmark nicht mehr verwenden wollen, wählen Sie einen vorgegebenen Umfang. Das Formular vergisst den Benchmark, wenn Sie Modelshot schließen. Fügen Sie ihn deshalb Ihrer Bibliothek hinzu.

Um nur einen Teil eines großen Benchmarks zu verwenden, wählen Sie **Bearbeiten**, entfernen Sie die Häkchen bei den Fragen, die Sie nicht wollen, und wählen Sie **Neue Version speichern**.

> Wenn Sie gerade einen anderen Benchmark schreiben und ihn nicht gespeichert haben, öffnet sich **Bearbeiten** nicht. Ihr ungespeicherter Entwurf erscheint wieder und fragt **Ohne Speichern verlassen? Was Sie geschrieben haben, geht verloren.** Wählen Sie **Weiter bearbeiten** und speichern Sie zuerst den Entwurf, wenn Sie ihn brauchen.

Im Terminal verwenden Sie `modelshot benchmark show NAME --questions`.

### Benchmark exportieren

Schreibt einen Benchmark in eine einzige Datei, damit eine andere Person oder ein anderer Computer genau dieselben Fragen stellen kann. Modelshot sendet die Datei nirgendwohin.

1. Öffnen Sie die [Vorschau](#preview-a-benchmark) des Benchmarks. Ein eigener Entwurf muss zuerst [gespeichert](#save-a-benchmark) sein.
2. Öffnen Sie **Kopie weitergeben** und wählen Sie **Benchmark exportieren…**.
3. Das Fenster **Benchmark exportieren** schlägt den Ordner `exports` Ihres [Datenordners](#data-folder) vor und einen Namen aus dem Namen und der Version des Benchmarks, etwa `Capitals-1.modelshot-pack`. Sie können einen anderen eingeben. Wenn Sie die Endung `.modelshot-pack` weglassen, ergänzt Modelshot sie.
4. Wählen Sie **Speichern**. Die Meldung **Benchmark gespeichert unter** nennt den Ort der Datei.

Wie Sie die Datei übergeben, entscheiden Sie. Die andere Person öffnet sie mit [Benchmark importieren…](#import-a-benchmark). Um den Benchmark stattdessen allen anzubieten, siehe [Eigenen Benchmark teilen](#share-your-own-benchmark).

Eine vorhandene Datei wird nie ersetzt. Wenn der Name vergeben ist, bleibt **Speichern** grau, und **Eine Datei mit diesem Namen ist bereits vorhanden** erscheint, wenn Sie mit der Maus darauf zeigen. Geben Sie dann einen anderen Namen ein. Der vorgeschlagene Name ist im Ordner `exports` immer frei. Wenn Sie dieselbe Version noch einmal exportieren, bekommt er eine Nummer, wie in `Capitals-1-2.modelshot-pack`.

Wenn Sie einen vergebenen Namen ohne seine Endung eingeben, schließt sich dieses Fenster, und über der Seite steht eine Meldung mit **ist bereits vorhanden. Wählen Sie einen neuen Dateinamen, um das Original zu behalten.** Wählen Sie noch einmal **Benchmark exportieren…** und geben Sie einen anderen Namen ein.

> Die Datei enthält jede Frage, jede richtige Antwort, jede Erklärung, jeden Punkt der Beurteilung und Ihre Herkunftsangaben als lesbaren Text. Prüfen Sie sie auf private Informationen. Prüfen Sie auch, ob Sie das teilen dürfen, was Sie von anderen kopiert haben.

Die Datei enthält weder Ihre API-Schlüssel noch Ihre Einstellungen, noch eine Antwort oder ein Ergebnis eines Modells. Wenn der Text des Benchmarks einen API-Schlüssel enthält, den Modelshot in dieser Sitzung kennt, wird der Export verweigert.

Sobald ein Benchmark öffentlich ist, können seine Antworten in das Training eines Modells gelangen. Behalten Sie einen Test für sich, wenn Sie ihm lange vertrauen wollen.

In der Befehlszeile nimmt `--pack` dieselbe Datei. Siehe [Befehle zum Aufnehmen und Wiederholen](#capture-and-repeat-commands).

Im Terminal verwenden Sie `modelshot benchmark export NAME --out FILE`.

## Marktplatz

### Seite „Marktplatz“

Eine öffentliche Liste von Benchmarks, die andere teilen. Sie können lesen, was jeder testet, und ihn in Ihre Bibliothek herunterladen. Das ist kostenlos und geht ohne Konto.

Ein Benchmark ist eine Reihe von Fragen mit erwarteten Antworten. Um die Liste zu öffnen, wählen Sie **Marktplatz** in der Seitenleiste oder drücken Sie Strg und 4. Auch **Marktplatz durchsuchen** auf der [Seite „Benchmarks“](#benchmarks-page) führt hierher.

Jede Zeile zeigt den Titel eines Benchmarks, eine kurze Beschreibung, die Zahl seiner Fragen, ihre Sprache und den Autor. Auf einem Marktplatz mit Konten stehen dort auch die Nutzerbewertung und die Zahl der Downloads. Die Kennzeichnung **In Ihrer Bibliothek** steht bei denen, die Sie schon haben. Die neuesten stehen zuerst. Ein Benchmark mit mehreren Versionen hat eine einzige Zeile, die für die neueste Version. Wählen Sie eine Zeile, um den Benchmark [anzusehen](#look-at-a-shared-benchmark).

| Schaltfläche | Was sie macht |
| --- | --- |
| **Aktualisieren** | Ruft die öffentliche Liste sofort noch einmal ab. Dort steht **Wird geladen…**, bis die Liste da ist. |
| **Erneut versuchen** | Erscheint, wenn die Liste nicht gelesen werden konnte, und fragt noch einmal danach. |
| **60 weitere anzeigen** | Erscheint unter den Zeilen, wenn mehr als 60 Benchmarks passen. Gegen Ende ist die Zahl kleiner. |
| **Benchmark veröffentlichen** | Öffnet das Formular, um [einen eigenen zu veröffentlichen](#publish-a-benchmark). |
| **Anmelden** oder **Ihr Konto** | Öffnet die Seite zum [Anmelden](#sign-in-to-a-marketplace) oder [Ihr Konto](#marketplace-account). |

Bei einer [eigenen Liste](#share-your-own-benchmark) gibt es keine Konten, deshalb fehlen dort die letzten beiden.

Modelshot liest nichts vom Marktplatz, bevor Sie diese Seite öffnen. Dann fragt es nach der Liste, wenn es keine hat oder wenn die letzte älter als ein Tag ist. Die letzte Liste bleibt im Ordner `marketplace` Ihres [Datenordners](#data-folder), deshalb können Sie die Seite auch ohne Verbindung lesen. Sie können diesen Ordner jederzeit löschen. Wenn Sie bei einem Marktplatz angemeldet sind, werden Sie dadurch auf diesem Computer abgemeldet.

> Die Liste, die Dateien und die Nutzerbewertungen kommen von `api.modelshot.dev`, dem Server des Marktplatzes. Er sieht Ihre Netzwerkadresse und wonach Sie fragen, und er zählt, wie oft jeder Benchmark heruntergeladen wird, aber nicht, von wem. Beim Umsehen wird kein Schlüssel, Snapshot oder Benchmark von Ihnen gesendet.

| Meldung | Was sie heißt |
| --- | --- |
| **Der Marktplatz ist nicht verfügbar** | Die Liste konnte nicht gelesen werden, und es gibt keine frühere Kopie. Der Text darunter nennt den Grund. |
| **Prüfen Sie Ihre Internetverbindung und versuchen Sie es noch einmal.** | Die Adresse hat nicht geantwortet. Eine frühere Liste bleibt auf der Seite, mit einem Satz wie **Diese Liste wurde vor 1 Tag abgerufen.** Nach 30 Tagen steht dort das Datum. |
| **Unter seiner Adresse ist noch nichts veröffentlicht, oder dieser Benchmark wurde entfernt.** | Die Adresse hat geantwortet, aber die Datei ist nicht dort. |
| **Er hat zu viele Anfragen erhalten. Versuchen Sie es in einigen Minuten noch einmal.** | Warten Sie, bevor Sie die Schaltfläche noch einmal wählen. |
| **3 Benchmarks brauchen eine neuere Version von Modelshot.** | Diese stehen nicht in der Liste. Die anderen funktionieren wie gewohnt. |
| **Hier ist noch nichts** | Die Liste wurde gelesen, aber sie enthält keinen Benchmark, den diese Version anzeigen kann. |

Ein Team kann eine eigene Liste führen. Setzen Sie dafür die Variable `MODELSHOT_MARKETPLACE` auf eine `https`-Adresse oder einen Ordner, bevor Sie die App starten. Statt **api.modelshot.dev** nennt die letzte Zeile der Seite dann die Website oder sagt, dass die Liste aus einem Ordner auf diesem Computer stammt. [Eigenen Benchmark teilen](#share-your-own-benchmark) erklärt, wie Sie einen solchen Ordner anlegen.

Im Terminal zeigt `modelshot marketplace list` dieselbe Liste.

### Geteilten Benchmark finden

Ein Suchfeld und zwei Listen verkürzen den Marktplatz auf die Benchmarks, die Sie brauchen. Sie ändern nur die Liste auf Ihrem Computer und senden nichts.

| Bedienelement | Was es macht | Zu Beginn |
| --- | --- | --- |
| **Benchmarks durchsuchen** | Zeigt nur die Benchmarks, die jedes eingegebene Wort enthalten | Leer |
| **Alle Sprachen** | Zeigt nur eine Sprache der Fragen | Alle Sprachen |
| **Alle Themen** | Zeigt nur ein Thema, etwa **Planning** | Alle Themen |
| **Neueste zuerst** | Ändert die Reihenfolge in **Meiste Downloads** oder **Am besten bewertet**. Es erscheint nur auf einem Marktplatz mit Konten. | Neueste zuerst |

Die Suche liest den Titel, die Beschreibung, den Autor, den englischen Namen der Sprache, die Themen, die Fähigkeiten und den Kurznamen jedes Benchmarks. Die Fragen liest sie nicht. Die Reihenfolge der Wörter, Großbuchstaben und Akzente spielen keine Rolle, und ein Teil eines Wortes genügt. `sql english` findet zum Beispiel einen Benchmark über SQL auf Englisch, und `comprension` findet einen Titel mit dem spanischen Wort „comprensión“.

Die Zahl hinter einer Sprache oder einem Thema sagt, auf wie viele Benchmarks der ganzen Liste das zutrifft. Die anderen Filter ändern diese Zahl nicht. Die Themen mit den meisten Benchmarks stehen zuerst, und es werden höchstens 40 angeboten. Jede Liste erscheint nur, wenn mehr als eine Sprache oder mehr als ein Thema zur Auswahl steht.

Die drei Filter wirken zusammen. Eine Zeile bleibt nur, wenn sie alle erfüllt. **Keine Treffer** heißt, dass kein Benchmark das tut. Verwenden Sie weniger Wörter, oder wählen Sie **Filter zurücksetzen**, um wieder alles zu sehen.

Die Filter bleiben, wie sie sind, während Sie einen Benchmark ansehen und zurückkommen. Nach dem nächsten Start sind sie wieder leer.

Im Terminal verwenden Sie `modelshot marketplace list --search WORDS`, `--topic NAME` oder `--language en`.

### Geteilten Benchmark ansehen

Die Seite eines geteilten Benchmarks sagt, was er testet, wie seine Antworten bewertet werden, wer ihn geschrieben hat und wie seine erste Frage lautet. Sie können sie lesen, bevor Sie etwas herunterladen.

| Zeile | Was sie sagt |
| --- | --- |
| **Fragen** | Wie viele es sind und wie viele der Autor leicht, mittel und schwer nennt. Das sind die [Stufen](#difficulty) 1, 2 und 3. |
| **Sprache** | Die Sprache der Fragen. |
| **Bewertung** | Wie die Antworten ihre Punkte bekommen. Ein Benchmark kann mehr als eine Art verwenden. |
| **Autor** | Der Name, den der Autor angegeben hat. Niemand hat ihn geprüft. |
| **Früherer Autor** | Wer die Fragen vorher geschrieben hat, wenn die Datei es sagt. |
| **Weiterverwendung** | Was Sie mit dem Text tun dürfen. Siehe [Eigenen Benchmark teilen](#share-your-own-benchmark). Bedingungen, die für die Fragen vorher galten, gelten weiter und stehen auch hier. |
| **Version** | Die Version, der Tag, an dem sie in die Liste kam, und die Größe der Datei. |

Hinter der Zahl der Fragen lesen Sie einen von zwei Sätzen. **In jedem Snapshot dieselben.** heißt, dass eine erneute Befragung alle Fragen wiederholt und keine neuen hinzufügt. **Jede hat Varianten, deshalb kann eine erneute Befragung neue stellen.** heißt, dass es jede Frage in mehreren Varianten gibt. Sie erhalten dann auch einen [Score für neue Fragen](#fresh-score).

Es sind dieselben Arten der Bewertung, die Sie wählen können, wenn Sie [einen Benchmark schreiben](#how-to-check-the-reply):

| Unter „Bewertung“ | Was zählt |
| --- | --- |
| **Exakter Text** | Der ganze Antworttext muss die erwartete Antwort sein, Buchstabe für Buchstabe. |
| **JSON-Felder** | Die Antwort ist eine Liste benannter Werte, und jeder Wert zählt. |
| **Kurze Antwort** | Nur die Antwort am Ende zählt. Ein Modell kann also zuerst überlegen und mit „The answer is:“ enden. |
| **Von Menschen beurteilt** | Sie oder ein Modell Ihrer Wahl beurteilen jede Antwort nach ihren Kriterien. |

**Veröffentlicht von** nennt die Person auf GitHub, die den Benchmark eingesendet hat, und **Downloads** zählt, wie oft er heruntergeladen wurde. Was andere davon halten, steht darunter unter **Nutzerbewertungen**. Bei einer [eigenen Liste](#share-your-own-benchmark) gibt es keine Konten, deshalb fehlt das alles dort. Mit einem Konto können Sie einen Benchmark auf dieser Seite auch [bewerten](#rate-a-shared-benchmark).

Unter den Zeilen steht **Erste Frage**, ohne ihre Antwort. Eine lange Frage wird gekürzt. Die Schaltfläche neben dem Titel kopiert sie.

- **Alle Fragen lesen** öffnet jede Frage mit ihrer erwarteten Antwort in der [Vorschau](#preview-a-benchmark). Wenn der Benchmark nicht in Ihrer Bibliothek ist, lädt Modelshot die Datei dafür herunter und behält sie nicht. **Zurück** führt wieder auf diese Seite.
- **Herunterladen** fügt den Benchmark Ihrer Bibliothek hinzu. Siehe [Geteilten Benchmark herunterladen](#download-a-shared-benchmark).
- **Problem melden** teilt der Moderation eine falsche Antwort, kopierten Text oder private Daten mit. Siehe [Geteilten Benchmark melden](#report-a-shared-benchmark). Bei einer eigenen Liste fehlt die Schaltfläche.
- **Zurück** führt zur Liste zurück.

Modelshot prüft, dass die Datei unversehrt ist. Es kann nicht prüfen, ob jede Antwort richtig ist, ob eine Frage fair ist oder ob dem Autor der Text gehört. Lesen Sie die Fragen, bevor Sie sich auf einen Score verlassen.

Im Terminal verwenden Sie `modelshot marketplace show NAME`.

### Geteilten Benchmark herunterladen

Speichert einen geteilten Benchmark in Ihrer Bibliothek, nachdem geprüft wurde, dass die Datei vollständig ist und zu der Beschreibung in der Liste passt. Das ist kostenlos und startet keinen Durchlauf.

1. Öffnen Sie den Benchmark auf dem Marktplatz und wählen Sie **Herunterladen**. Auf der Schaltfläche steht **Wird heruntergeladen…**, bis die Datei da ist. Sie können die Seite währenddessen verlassen. Wenn der Download dann fehlschlägt, nennt die Meldung den Benchmark: **Nicht in Ihrer Bibliothek gespeichert: Reading SQL queries.**
2. Lesen Sie die Meldung **ist in Ihrer Bibliothek**, die mit dem Titel des Benchmarks beginnt.
3. Wählen Sie **In neuem Snapshot verwenden**. Diese Schaltfläche steht jetzt an der Stelle von **Herunterladen**. Sie öffnet [Neuer Snapshot](#new-snapshot), und dieser Benchmark ist ausgewählt. Sie wählt kein Modell, erteilt keine Autorisierung und sendet keine Frage.

Danach funktioniert der Benchmark ohne Verbindung. Sie finden ihn auch unter [Ihre Bibliothek](#your-library).

Bevor Modelshot etwas speichert, vergleicht es die Prüfsumme der Datei mit der in der Liste. Eine Prüfsumme ist ein Code, der eine geänderte Datei verrät. Die Datei darf höchstens 4 MiB groß sein, muss zu ihrer Beschreibung passen und dieselben Prüfungen bestehen wie ein [importierter Benchmark](#import-a-benchmark). Sie enthält Fragen, Antworten und Bewertungsregeln, nie ein Programm.

Öffnen Sie am Ende der Seite **Name und Prüfung**, um drei Angaben zu sehen:

- Den Kurznamen, etwa `read-sql`. Die [Befehlszeile](#marketplace-commands) verwendet ihn, und Ihre Bibliothek und Ihre Snapshots zeigen ihn statt des Titels.
- Die Version.
- **SHA-256**, die Prüfsumme aus der Liste.

Die Prüfsumme findet eine beschädigte oder ausgetauschte Datei. Sie beweist nicht, wer den Benchmark geschrieben hat.

Wenn der Autor eine neue Version veröffentlicht, bietet die Seite wieder **Herunterladen** an. Die neue Version wird ein zweiter Eintrag in Ihrer Bibliothek, und die alte bleibt. Zwei Snapshots lassen sich nur vergleichen, wenn beide dieselbe Version verwendet haben. Behalten Sie die alte also, solange Sie sie wiederholen wollen.

| Meldung | Was Sie tun können |
| --- | --- |
| **er weicht von dem in der Liste ab. Aktualisieren Sie die Liste und versuchen Sie es noch einmal.** | Gehen Sie zurück, wählen Sie **Aktualisieren** und laden Sie den Benchmark noch einmal herunter. Wenn die Meldung wieder erscheint, ist die Datei nicht die, die die Liste beschreibt. Verwenden Sie sie nicht. |
| **sein Inhalt weicht von seiner Beschreibung ab.** | Verwenden Sie ihn nicht, und [melden Sie ihn](#report-a-shared-benchmark). |
| **die Datei ist größer als erwartet.** | Dasselbe. Es wurde nichts gespeichert. |
| **er braucht eine neuere Version von Modelshot.** | Installieren Sie eine neuere Version. |
| **Prüfen Sie Ihre Internetverbindung und versuchen Sie es noch einmal.** | Es wurde nichts gespeichert. Wählen Sie später noch einmal **Herunterladen**. |

> Ein Durchlauf mit einem Cloud-Anbieter sendet die Fragen des Benchmarks an diesen Anbieter und kann Geld kosten. Der Download selbst tut beides nicht.

Im Terminal verwenden Sie `modelshot marketplace get NAME`.

### Eigenen Benchmark teilen

Geben Sie einen eigenen Benchmark als Datei an andere weiter, oder stellen Sie ihn in eine Liste, die ein Team liest. Modelshot veröffentlicht ihn nie für Sie. Ohne Ihr Zutun wird also nichts öffentlich.

Es gibt drei Wege:

- **Der Marktplatz.** Alle, die ihn verwenden, können Ihren Benchmark finden, und Sie veröffentlichen ihn in der App. Siehe [Benchmark veröffentlichen](#publish-a-benchmark).
- **Eine Datei für Leute, die Sie kennen.** Öffnen Sie den Benchmark in [Ihrer Bibliothek](#your-library), wählen Sie dann **Kopie weitergeben** und **Benchmark exportieren…**. Senden Sie die Datei, wie Sie möchten. Die anderen öffnen sie mit **Benchmark importieren…**. Siehe [Benchmark exportieren](#export-a-benchmark).
- **Eine eigene Liste.** Ein Ordner auf einem gemeinsamen Laufwerk oder einem Webserver funktioniert als Marktplatz. Die Schritte stehen unten.

Für eine eigene Liste brauchen Sie die [Befehlszeile](#command-line-basics):

1. Exportieren Sie den Benchmark. Lesen Sie noch einmal alle seine Fragen, Antworten, Erklärungen und Kriterien.
2. Legen Sie einen leeren Ordner für die Liste an, zum Beispiel `my-marketplace`.
3. Beschreiben Sie den Benchmark mit `modelshot marketplace prepare`. Sie geben ihm einen Titel, eine Zusammenfassung, Themen, Ihren Namen als Autor und die Bedingungen der Weiterverwendung.
4. Fügen Sie die beschriebene Datei mit `modelshot marketplace accept` hinzu. Der Benchmark steht dann in der Liste.
5. Sagen Sie den anderen, dass sie `MODELSHOT_MARKETPLACE` auf den Ordner oder seine `https`-Adresse setzen sollen. Sie finden den Benchmark dann unter **Marktplatz**.

Unter [Befehle für den Marktplatz](#marketplace-commands) stehen ein Beispiel und alle Optionen.

Die Bedingungen der Weiterverwendung sagen anderen, was sie mit Ihrem Text tun dürfen. Wählen Sie eine dieser fünf:

| Bedingungen | Was sie erlauben |
| --- | --- |
| `CC-BY-4.0` | Alle dürfen ihn verwenden und ändern, wenn sie den Autor nennen. Das ist der Standard. |
| `CC0-1.0` | Alle dürfen ihn ohne Bedingungen verwenden und ändern. |
| `CC-BY-SA-4.0` | Wie die erste, und für geteilte Änderungen müssen dieselben Bedingungen gelten. |
| `MIT` | Bedingungen, die für Software gemacht sind. Der Copyright-Hinweis muss bleiben. |
| `Apache-2.0` | Bedingungen, die für Software gemacht sind, mit der Erlaubnis, Patente zu nutzen. |

Geben Sie solche Bedingungen nur für Text an, den Sie geschrieben haben oder den Sie weitergeben dürfen. Wenn die Datei schon einen Autor oder andere Bedingungen nennt, behält Modelshot sie neben Ihren bei. **Privat** und **Ursprüngliche Bedingungen prüfen** sind keine Bedingungen der Weiterverwendung, deshalb treten Ihre an deren Stelle.

> Alle, die die Liste lesen können, können jede Frage, erwartete Antwort, Erklärung und jedes Kriterium lesen, ebenso Ihren Namen als Autor, die Quelle und die Bedingungen. Heruntergeladene Kopien bleiben bei den anderen, auch wenn Sie den Benchmark entfernen.

Ihre Snapshots, Ergebnisse, Schlüssel und anderen Benchmarks sind nicht Teil der Datei. `prepare` weist Text ab, der wie ein API-Schlüssel aussieht, und weist auf E-Mail-Adressen und auf Ordner eines persönlichen Computers hin. Es kann nicht alles Private finden. Lesen Sie den Text also selbst.

Zwei Dinge sollten Sie wissen, bevor Sie teilen:

- Die Antworten eines öffentlichen Benchmarks können in das Training eines Modells gelangen. Der Benchmark misst dann Erinnerung. Veröffentlichen Sie keinen Test, dem Sie lange vertrauen wollen.
- Mit einem anderen Autorennamen oder anderen Bedingungen wird die geteilte Kopie zu einem eigenen Benchmark. Ihre Snapshots lassen sich nicht mit Snapshots Ihrer ersten Datei vergleichen. Laden Sie die geteilte Kopie herunter und verwenden Sie von da an diese.

Im Terminal beschreibt `modelshot marketplace prepare BENCHMARK` einen Benchmark und schreibt die Datei, die eine Liste veröffentlicht. `modelshot marketplace accept` fügt sie einem Ordner hinzu. `modelshot marketplace publish` sendet sie an einen Marktplatz mit Konten, wie das nächste Kapitel erklärt.

## Benchmarks veröffentlichen und bewerten

Mit einem Konto auf dem Marktplatz veröffentlichen Sie eigene Benchmarks, bewerten die von anderen und sehen Ihre Meldungen. Dieses Kapitel begleitet Sie von der ersten Anmeldung bis zur Arbeit der Moderation. Um einen Benchmark zu finden, zu lesen und herunterzuladen, brauchen Sie nie ein Konto.

Bei einer [eigenen Liste](#share-your-own-benchmark) gibt es keine Konten, deshalb fehlen dort die Schaltflächen dieses Kapitels. Ihre Benchmarks können Sie trotzdem finden und herunterladen.

### Bei einem Marktplatz anmelden

Sie melden sich mit Ihrem GitHub-Konto an, auf der Seite von GitHub und mit einem kurzen Code. Modelshot sieht Ihr Passwort nie.

1. Wählen Sie auf der Seite **Marktplatz** die Schaltfläche **Anmelden** und dann **Weiter mit GitHub**. Ein Code erscheint.
2. Wählen Sie **Code kopieren und GitHub öffnen**. Ihr Browser öffnet `https://github.com/login/device`. Fügen Sie den Code dort ein.
3. GitHub zeigt, welche Anwendung anfragt. Fahren Sie nur fort, wenn dort **Modelshot Marketplace** steht und Sie das gerade eben selbst gestartet haben. Sie fragt nur nach Ihren öffentlichen Daten.
4. Kehren Sie zu Modelshot zurück. Die Seite geht von selbst weiter.

> Geben Sie nie einen Code ein, den Ihnen jemand geschickt hat. Damit wäre diese Person mit Ihrem Konto angemeldet.

Der Marktplatz erfährt Ihren GitHub-Namen, Ihre GitHub-Nummer und das Datum, an dem Sie GitHub beigetreten sind. Andere sehen Ihren Namen neben dem, was Sie veröffentlichen und bewerten. Wenn GitHub den Code ablehnt oder er abgelaufen ist, wählen Sie noch einmal **Weiter mit GitHub**, um einen neuen zu bekommen.

Sie bleiben 90 Tage angemeldet, auch im Terminal auf demselben Computer. Die Anmeldung ist eine private Datei im Ordner `marketplace` Ihres [Datenordners](#data-folder), und sie wird nur an den Marktplatz gesendet, der sie ausgestellt hat.

**Abmelden** unter **Ihr Konto** beendet sie auf diesem Computer, auch ohne Verbindung. Wenn Sie auf mehreren Computern angemeldet sind, sagt es die Seite und bietet **Überall abmelden** an. Verwenden Sie das, wenn ein Computer verloren geht oder auch andere ihn benutzen. Wenn die Antwort nicht eintrifft, sagt die Seite, dass der Vorgang möglicherweise ausgeführt wurde, und ruft Ihr Konto noch einmal ab, um den jetzigen Stand zu zeigen.

Im Terminal: `modelshot marketplace login`, `modelshot marketplace logout` und `modelshot marketplace logout --everywhere`.

### Marktplatz-Konto

Die Seite mit Ihrem Konto zeigt die Benchmarks, Nutzerbewertungen und Meldungen, die auf dem Marktplatz Ihren Namen tragen. Dort können Sie sie auch zurücknehmen.

Wählen Sie **Ihr Konto** auf der Seite **Marktplatz**. Dort stehen bis zu drei Listen:

- **Ihre Benchmarks** enthält jede Version, die Sie gesendet haben, mit ihrem Stand. **Wartet auf Freigabe** heißt, dass eine Person sie noch lesen muss. Bei **Von der Moderation ausgeblendet** steht der Grund dabei.
- **Ihre Nutzerbewertungen** enthält Ihre Sterne und Kommentare.
- **Ihre Meldungen** enthält die Meldungen, die Sie mit Ihrem Namen gesendet haben, und sagt, ob die Moderation sie geschlossen hat.

**Löschen…** neben einer Nutzerbewertung oder einer Meldung fragt noch einmal nach, bevor es sie löscht. Bei einer Nutzerbewertung, die die Moderation ausgeblendet hat, steht stattdessen **Text löschen…**. Die ausgeblendeten Sterne bleiben dann.

**Zurückziehen…** nimmt eine Version zurück. Niemand kann sie dann mehr herunterladen, aber Kopien, die andere haben, bleiben bei ihnen. Eine Version, die öffentlich war, bleibt in Ihrer Liste und lässt sich nicht noch einmal verwenden. Eine Korrektur braucht also eine höhere Versionsnummer, etwa 1.1 nach 1.0. Auch eine Nutzerbewertung, die die Moderation ausgeblendet hat, bleibt in der Liste, nachdem Sie sie gelöscht haben.

**Ihr Konto löschen** entfernt sofort und endgültig Ihren Namen, Ihre Nutzerbewertungen und jeden Benchmark, den Sie dort veröffentlicht haben. Die Namen von Benchmarks, die öffentlich waren, bleiben vergeben, auch für Sie, damit sich niemand für Sie ausgeben kann. Auf diesem Computer ändert sich nichts. **Was danach bleibt** öffnet die Seite des Marktplatzes, die das Übrige aufführt. Wenn keine Antwort eintrifft, sieht Modelshot noch einmal nach Ihrem Konto. Wenn es das Konto nicht mehr gibt, öffnet sich die Seite **Anmelden** und warnt, dass beim Anmelden ein neues Konto entstehen würde.

Wenn die Moderation Ihr Konto geschlossen hat, können Sie es trotzdem noch sehen und löschen, was darin ist. Veröffentlichen oder bewerten können Sie nicht mehr. Die Seite mit den Nutzungsbedingungen sagt, wie Sie widersprechen.

Im Terminal: `modelshot marketplace account`, `modelshot marketplace withdraw NAME VERSION` und `modelshot marketplace delete-account`.

### Benchmark veröffentlichen

Damit kommt einer Ihrer Benchmarks auf den Marktplatz. Dort können alle jede Frage und jede Antwort lesen, ihn herunterladen und ihn bewerten.

Nichts verlässt diesen Computer, bevor Sie am Ende **Veröffentlichen** wählen.

> Kopien, die andere heruntergeladen haben, bleiben bei ihnen. Lesen Sie Ihre Fragen noch einmal, bevor Sie veröffentlichen, und achten Sie auf Namen, Adressen und Text, der Ihrem Arbeitgeber oder Ihren Kunden gehört.

1. Speichern Sie den Benchmark in [Ihrer Bibliothek](#your-library).
2. Wählen Sie auf der Seite **Marktplatz** die Schaltfläche **Benchmark veröffentlichen** und dann den Benchmark aus der Liste. **Auf dem Marktplatz veröffentlichen…** unter **Kopie weitergeben** bei einem Benchmark führt zum selben Formular.
3. Beschreiben Sie ihn. Gesucht wird im Titel, im Satz darüber, was er testet, und in den Themen.
4. Wählen Sie, was andere damit tun dürfen, setzen Sie beide Häkchen und wählen Sie **Veröffentlichen**.

| Feld | Was hineinpasst |
| --- | --- |
| **Titel** | 3 bis 80 Zeichen, ohne Leerzeichen am Anfang oder Ende. Kein anderer Benchmark darf denselben haben. |
| **Was er testet, in ein oder zwei Sätzen** | 20 bis 280 Zeichen |
| **Themen, durch Kommas getrennt** | 1 bis 5, etwa `math, everyday life` |
| **Sprache der Fragen** | Die Sprache, in der sie geschrieben sind. Zuerst steht dort Englisch, und andere filtern danach. |
| **Autor, für alle sichtbar** | Ein Name Ihrer Wahl. Ihr GitHub-Name erscheint in jedem Fall als Herausgeber. |
| **Was andere damit tun dürfen** | Die Bedingungen der Weiterverwendung. Siehe [die fünf, die Sie wählen können](#share-your-own-benchmark). |
| **Name** und **Version** | Buchstaben ohne Akzente, Ziffern, Bindestriche, Unterstriche und Punkte. Der Name gehört Ihnen, sobald der Benchmark veröffentlicht ist. |

**Sehen Sie sich das zuerst an** führt E-Mail-Adressen, persönliche Pfade und Text auf, der wie ein Schlüssel aussieht. Ein Schlüssel verhindert die Veröffentlichung. Das gilt auch für einen API-Schlüssel, den Sie seit dem Start von Modelshot eingegeben haben, wie auch immer er aussieht. Das Übrige müssen Sie beurteilen. Keine Prüfung findet alles.

Wenn der Benchmark einen anderen Autor oder andere Bedingungen nennt, bleiben diese Herkunftsangaben in der Datei, und das Formular weist darauf hin. Setzen Sie das Häkchen bei **Das ist mein eigenes Werk** nur, wenn auch der frühere Name Ihrer ist.

Bis eine Person einen Ihrer Benchmarks freigegeben hat, wartet alles, was Sie senden, und zwar höchstens drei Versionen gleichzeitig. Die Antwort finden Sie unter **Ihr Konto**. Danach erscheinen neue sofort, außer wenn die Moderation schon einmal etwas von Ihnen oder dieselben Fragen ausblenden musste.

Eine veröffentlichte Version ändert sich nie. Um sie zu korrigieren, veröffentlichen Sie den Benchmark noch einmal unter demselben Namen mit einer höheren Versionsnummer, etwa 1.1 nach 1.0. Ein Konto kann an einem Tag 10 Versionen veröffentlichen und insgesamt 10 MB haben, und eine einzelne Datei kann 1 MB groß sein.

Im Terminal: `modelshot marketplace prepare` schreibt die Datei, und `modelshot marketplace publish` sendet sie. Siehe [Befehle für das Marktplatz-Konto](#marketplace-account-commands).

### Geteilten Benchmark bewerten

Geben Sie einem Benchmark einen bis fünf Sterne und sagen Sie in wenigen Worten, was gut oder falsch war. Ihre Nutzerbewertung hilft anderen bei der Auswahl. Sie ist mit Ihrem GitHub-Namen öffentlich.

Öffnen Sie auf der Seite **Marktplatz** einen Benchmark und gehen Sie nach unten zu **Nutzerbewertungen**. Wählen Sie die Sterne, schreiben Sie, wenn Sie möchten, einen Kommentar mit bis zu 500 Zeichen, und wählen Sie **Nutzerbewertung veröffentlichen**. Sie können sie jederzeit ändern. **Löschen…** fragt noch einmal nach, bevor es sie löscht.

- Bewerten Sie nur Benchmarks, die Sie verwendet haben. Die Sterne gelten den Fragen, nicht dem Modell, das sie beantwortet hat.
- Ihren eigenen Benchmark können Sie nicht bewerten.
- Ihr GitHub-Konto muss mindestens 30 Tage alt sein.
- Die Moderation kann einen Kommentar ausblenden, der gegen die Nutzungsbedingungen verstößt. Sie sehen dort stattdessen den Grund, auch unter **Ihr Konto**.

Die Liste der Benchmarks zeigt eine neue Nutzerbewertung innerhalb von etwa zehn Minuten. **Am besten bewertet** berücksichtigt auch, wie viele Nutzerbewertungen es gibt. Eine einzige mit fünf Sternen wiegt deshalb weniger als viele gute.

Nutzerbewertungen sind Meinungen. Lesen Sie die Fragen selbst, bevor Sie sich auf einen Score verlassen.

Im Terminal: `modelshot marketplace rate`, `modelshot marketplace unrate` und `modelshot marketplace ratings`.

### Geteilten Benchmark melden

Teilen Sie der Moderation eine falsche Antwort, kopierte Inhalte, private Daten oder etwas Schädliches mit. Das geht ohne Konto, und der Herausgeber erfährt nicht, von wem die Meldung kommt.

Öffnen Sie den Benchmark auf der Seite **Marktplatz**, wählen Sie am Ende **Problem melden**, wählen Sie den Grund und schreiben Sie, was nicht stimmt. Nennen Sie die Frage, damit sie sich finden lässt. **Meldung senden** ist nach 10 Zeichen bereit.

Wenn Sie angemeldet sind, trägt Ihre Meldung Ihren GitHub-Namen, den nur die Moderation sieht. Entfernen Sie das Häkchen bei **Mit meinem GitHub-Namen senden**, um ihn wegzulassen. Eine Meldung mit Ihrem Namen können Sie unter **Ihr Konto** löschen. Eine ohne ihn lässt sich nicht löschen, weil niemand feststellen kann, dass sie von Ihnen ist.

Eine Person liest jede Meldung. Eine beantwortete Meldung wird 90 Tage später gelöscht.

Bei einer eigenen Liste gibt es keine solche Schaltfläche. Sagen Sie es also der Person, die sie führt.

Im Terminal: `modelshot marketplace report` und `modelshot marketplace unreport`.

### Seite „Moderation“

Die Moderation liest neue Benchmarks, bevor sie erscheinen, und beantwortet die Meldungen anderer. Sonst sieht niemand diese Seite.

Wählen Sie **Moderation** unter **Ihr Konto**. Die Seite hat zwei Listen.

**Warten auf Freigabe** enthält alles von Konten ohne freigegebenen Benchmark. Spätere Benchmarks eines Kontos warten hier nur, wenn die Moderation schon einmal etwas davon oder dieselben Fragen ausblenden musste. **Alle Fragen lesen** öffnet einen Benchmark, und erst dann können Sie **Freigeben** wählen. Damit wird genau die Datei veröffentlicht, die Sie gelesen haben. Wenn der Herausgeber sie in der Zwischenzeit geändert hat, sagt es die Seite, und Sie lesen sie noch einmal. Sie können keinen Benchmark freigeben, dessen Titel oder Fragen ein anderer öffentlicher Benchmark schon hat. **Ablehnen…** fragt nach dem Grund, und Modelshot kann es nicht rückgängig machen.

**Meldungen** enthält die offenen Meldungen, die zur selben Version zusammengefasst. **Ausblenden…** nimmt den Benchmark vom Marktplatz und schließt die offenen Meldungen zu dem, was es ausblendet. Wählen Sie **Alle Versionen ausblenden**, wenn das Problem in allen steckt. **Meldungen schließen** beantwortet sie und ändert sonst nichts.

Modelshot kann das nicht rückgängig machen. Ein ausgeblendeter Benchmark kommt nur zurück, wenn sein Herausgeber eine korrigierte Version sendet und Sie sie freigeben.

**Ausblenden…** neben einer Nutzerbewertung auf dem Marktplatz blendet diese eine aus. Auch das kann Modelshot nicht rückgängig machen.

Ein Grund hat mindestens 10 Zeichen, und die betroffene Person liest ihn. Sagen Sie, was nicht stimmt und wie es richtig wäre.

**Konto schließen…** blendet alles aus, was ein Konto veröffentlicht und bewertet hat, und schließt die offenen Meldungen dazu. Diese Person kann nicht mehr teilnehmen. Modelshot kann das nicht rückgängig machen. Verwenden Sie es bei wiederholtem oder schwerem Missbrauch. Ihr eigenes Konto können Sie hier nicht schließen.

Im Terminal: `modelshot marketplace moderate` mit `list`, `read`, `approve`, `hide`, `ratings`, `hide-rating`, `close-reports` und `close-account`.

## Eigenen Benchmark erstellen

Sie schreiben Fragen, deren richtige Antworten Sie kennen. Modelshot stellt sie, prüft jede Antwort und stellt dieselben Fragen noch einmal, wann immer Sie wissen wollen, ob ein Modell noch genauso gut antwortet.

Eine Frage und ihre Antwort genügen. Alles andere hat einen Wert, der funktioniert, und Sie können ihn später ändern. [Benchmark-Editor](#benchmark-editor) führt Sie Schritt für Schritt durch einen ersten Benchmark.

### Neuer Benchmark

Die erste Seite fragt, woran Sie erkennen, dass eine Antwort richtig ist. Ihre Wahl öffnet ein passendes Formular oder eine Seite, die Fragen hereinholt, die Sie schon haben. Es wird noch nichts gespeichert oder gesendet.

Sie erreichen sie mit **Neuer Benchmark** auf der [Seite „Benchmarks“](#benchmarks-page). Auch drei andere Wege führen hierher: **Neuen Benchmark erstellen** unter **Eigener** in einem neuen Snapshot, **Eigene Fragen schreiben** auf einer leeren Seite **Snapshots** oder bei den offenen [ersten Schritten](#first-steps) und **Neuer Benchmark** in der [Suche](#find-anything).

Unter **Woran erkennen Sie, dass eine Antwort richtig ist?** gibt es drei Möglichkeiten:

| Auswahl | Wann Sie sie nehmen | Wie Antworten geprüft werden |
| --- | --- | --- |
| **Jede Frage hat eine kurze Antwort** | Die Antwort ist ein Wort, eine Zahl oder ein Buchstabe, etwa `Paris`, `85` oder `B` | **Kurze Antwort** |
| **Ich beurteile die Antworten selbst** | Sie verlangen einen Aufsatz, eine Zusammenfassung, eine Übersetzung oder eine E-Mail | **Ich beurteile sie** |
| **Die Antwort besteht aus JSON-Daten** | Ein anderes Programm liest die Antwort, oder Sie wollen mehrere Werte auf einmal | **JSON-Felder** |

Wenn Sie nicht sicher sind, nehmen Sie die erste. Sie macht am wenigsten Arbeit, weil Modelshot jede Antwort für Sie prüft.

Die Auswahl legt nur fest, wie die erste Frage geprüft wird. Später können Sie jede Frage auf ihre eigene Weise prüfen lassen, siehe [Wie die Antwort geprüft wird](#how-to-check-the-reply). Dort finden Sie auch eine vierte Art, **Exakter Text**.

Unter **Oder beginnen Sie mit etwas Fertigem** gibt es zwei weitere:

| Auswahl | Was sich öffnet |
| --- | --- |
| **Fragen aus einer Tabelle einfügen** | Eine Seite für zwei Spalten, die Frage und ihre Antwort, oder für eine CSV-Datei. Siehe [Fragen aus einer Tabelle](#questions-from-a-spreadsheet). Die Fragen werden als kurze Antwort geprüft. |
| **Fertiges Beispiel ändern** | Ein Benchmark mit dem Namen **Everyday questions** und drei Fragen mit ihren Antworten. Lesen Sie sie, ersetzen Sie sie durch eigene, oder speichern Sie sie unverändert, um zu sehen, wie es funktioniert. |

Um Fragen einzufügen, die Sie selbst beurteilen wollen, wählen Sie zuerst **Ich beurteile die Antworten selbst** und dann **Aus einer Tabelle einfügen** im Formular, das sich öffnet. In der zweiten Spalte steht dann, was eine gute Antwort leisten muss.

**Zurück** führt zur Liste der Benchmarks. Wenn Sie einen Entwurf haben, der noch nicht gespeichert ist, erscheint dieser statt dieser Seite. Speichern oder verlassen Sie ihn, bevor Sie einen neuen beginnen.

Im Terminal schreibt `modelshot benchmark new --out quiz.json` einen Bogen, den Sie in Ihrem eigenen Editor ausfüllen.

### Benchmark-Editor

Das Formular, in dem Sie einen Benchmark schreiben: seinen Namen, seine Fragen mit ihren Antworten und wie jede Antwort geprüft wird. Von hier wird nichts an ein Modell gesendet.

Gehen Sie diese Schritte einmal mit dem Beispiel durch. Sie kosten nichts.

1. Wählen Sie auf der Seite **Benchmarks** die Schaltfläche **Neuer Benchmark**, dann **Jede Frage hat eine kurze Antwort**.
2. Füllen Sie **Name** aus, zum Beispiel mit `Delivery desk`.
3. Fügen Sie unter **Frage** den ersten Text von unten ein. Geben Sie unter **Richtige Antwort** `Wednesday` ein.
4. Geben Sie unter **Antwort ausprobieren** `The answer is: wednesday.` ein. Sie lesen **Richtig. Die Antwort erhält die volle Punktzahl.**
5. Wählen Sie **Frage hinzufügen**. Fügen Sie den zweiten Text von unten ein und geben Sie `135` als richtige Antwort ein.
6. Wählen Sie **Benchmark speichern**. Wenn etwas fehlt, [sagt die Seite, was, und bringt Sie dorthin](#save-a-benchmark).
7. Wählen Sie **In neuem Snapshot verwenden**. Nehmen Sie **Simulation** als Anbieter und **Alle richtig** unter **Simulierte Antworten**. Wählen Sie dann **Snapshot aufnehmen**. Das ist kostenlos und sendet nichts. Jede Antwort ist richtig, weil die Simulation Ihre kopiert. Das beweist, dass der Benchmark funktioniert, nicht, dass Ihre Antworten richtig sind.
8. Um ein echtes Modell zu messen, nehmen Sie noch einen Snapshot mit einem anderen [Anbieter](#provider) auf. Sie sehen die Fragen, bevor etwas gesendet wird.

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

Die Seite heißt **Neuer Benchmark**, während Sie einen neuen schreiben, und **Benchmark bearbeiten**, wenn Sie einen vorhandenen ändern. Sie hat diese Teile:

| Teil | Was er macht |
| --- | --- |
| **Name** | Benennt den Benchmark in Ihrer Bibliothek, in einem neuen Snapshot und in den Ergebnissen. |
| **Fragen** | Eine Zeile für jede Frage. Wählen Sie eine Zeile, um sie zu öffnen oder zu schließen. Ihr Name ist die erste Zeile der Frage. |
| **Nach oben** | Der Pfeil in einer Zeile verschiebt die Frage um einen Platz nach oben. Ein Snapshot stellt die Fragen in dieser Reihenfolge. |
| **Entfernen** | Das Kreuz in einer Zeile nimmt die Frage heraus. **Rückgängig** unter der Liste bringt sie an ihren Platz zurück. Sie können mehrere zurückholen, die letzte zuerst. |
| **Frage hinzufügen** | Fügt am Ende eine leere Frage hinzu und öffnet sie. Sie wird geprüft wie die Frage davor. |
| **Aus einer Tabelle einfügen** | Fügt [viele Fragen auf einmal](#questions-from-a-spreadsheet) hinzu. |
| **Weitere Optionen** | Enthält [Version und Herkunftsangaben](#version-and-credits) und [mehrere Varianten einer Frage](#several-versions-of-a-question). |

Ein Name in der Datei kann Buchstaben von A bis Z, Ziffern, Bindestriche, Unterstriche und Punkte haben, zusammen bis zu 64. Sie können jeden Namen eingeben. Wenn er anders geschrieben werden muss, zeigt die Zeile darunter, wie, zum Beispiel **Er wird als „Historia-de-Espana“ angezeigt.** für `Historia de España`.

Wenn Sie einen Benchmark mit zwei oder mehr Fragen bearbeiten, hat jede Zeile ein Kästchen. Nur Fragen mit einem Häkchen kommen in die neue Version. **Alle auswählen** und **Auswahl aufheben** setzen alle Kästchen auf einmal, und die Anzahl daneben, etwa **3 von 3 ausgewählt**, zeigt das Ergebnis. Eine Frage ohne Häkchen bleibt im Entwurf und wird nicht auf Fehler geprüft. Eine Meldung sagt, wie viele die neue Version weglässt. Die frühere Version behält jede Frage.

Ein Benchmark kann bis zu 50 Fragen haben. Bei 50 verschwinden die Schaltflächen, die weitere hinzufügen.

Wie viele brauchen Sie? Jede Frage wiegt gleich viel. Bei 2 Fragen kostet ein Fehler also die Hälfte des Scores und bei 20 nur 5 Punkte von 100. Wenn Sie [zwei Snapshots vergleichen](#how-sure-a-comparison-is), können weniger als 6 Fragen nie zeigen, dass eine Änderung wahrscheinlich kein Zufall ist. Ein Bereich für die Änderung braucht mindestens 12. Planen Sie also 12 oder mehr.

> Ein Entwurf ist nicht gespeichert, bis Sie den Benchmark speichern. Sie können andere Seiten besuchen, und er bleibt, aber er geht verloren, wenn Sie Modelshot schließen. Wenn Sie mit ungespeicherten Änderungen **Zurück** wählen, lesen Sie **Ohne Speichern verlassen? Was Sie geschrieben haben, geht verloren.** Wählen Sie **Weiter bearbeiten**, um weiterzumachen, oder **Entwurf verwerfen**, um ihn aufzugeben. Auch wenn Sie das Fenster schließen, fragt Modelshot nach. Siehe [Modelshot schließen](#closing-modelshot).

Im Terminal schreibt `modelshot benchmark edit NAME --out quiz.json` die Fragen in einen Bogen, den Sie in Ihrem eigenen Editor ändern, und `modelshot benchmark save quiz.json` speichert ihn.

### Frage und Antwort

Jede Frage hat einen Text, den das Modell liest, die richtige Antwort, die Sie kennen, und eine Notiz für Sie, die sagt, warum sie richtig ist. Die letzten beiden erhält das Modell nie.

**Frage** ist alles, was das Modell bekommt, zusammen mit einem [System-Prompt](#system-prompt), wenn Sie einen festlegen. Das Modell weiß nichts über Sie, Ihre anderen Fragen oder frühere Durchläufe. Eine gute Frage:

- Nennt jede Tatsache, die nötig ist, mit ihren Einheiten.
- Hat eine richtige Antwort, die Sie selbst geprüft haben.
- Sagt, wie gerundet wird, was bei einem Gleichstand gilt und in welcher Form die Antwort geschrieben wird.
- Ähnelt der Arbeit, die das Modell für Sie tun soll.
- Ist so schwer, dass manche Modelle daran scheitern. Wenn jede Antwort richtig ist, kann ein besseres Modell das nicht zeigen.

Zum Beispiel ist `When does the parcel arrive?` schwach, weil das Modell nicht weiß, wann das Paket abging. `A parcel leaves on Friday and arrives 3 working days later. On which weekday does it arrive?` lässt sich beantworten.

Der Name des zweiten Felds hängt davon ab, [wie die Antwort geprüft wird](#how-to-check-the-reply):

| Feld | Verwendet bei | Was Sie eingeben |
| --- | --- | --- |
| **Richtige Antwort** | **Kurze Antwort** | Nur die Antwort, in einer Zeile, etwa `Wednesday` oder `135` |
| **Exakte Antwort** | **Exakter Text** | Den ganzen Antworttext, Buchstabe für Buchstabe |
| **Richtige Antwort, als JSON** | **JSON-Felder** | Ein JSON-Objekt, etwa `{"city": "Paris"}` |
| **Eine gute Antwort zum Vergleich (optional)** | **Ich beurteile sie** | Ein Beispiel, das der Person hilft, die beurteilt |

Modelshot vergleicht jede Antwort mit diesem Text, außer im letzten Fall, in dem eine Person entscheidet. Wenn der Text falsch ist, sehen richtige Antworten falsch aus, und Modelshot kann das nicht bemerken. Rechnen Sie zweimal nach, oder fragen Sie eine zweite Person.

**Warum sie richtig ist (optional)** ist eine Notiz, etwa `Monday is day 1, Tuesday is day 2, Wednesday is day 3.` Die Ergebnisse zeigen sie unter der erwarteten Antwort. So sehen Sie noch Monate später, warum eine Antwort falsch war, ohne die Frage noch einmal zu lösen. Wenn Sie das Feld leer lassen, steht **Der Autor hat keine Erklärung angegeben.** an dieser Stelle.

Eine Frage kann bis zu 96 KiB haben, eine Antwort bis zu 8 KiB und eine Notiz bis zu 4 KiB. Ein KiB sind 1.024 Byte. Ein einfacher Buchstabe braucht ein Byte und einer mit Akzent oder ein Umlaut zwei, 96 KiB sind also etwa 98.000 einfache Buchstaben. Keine zwei Fragen eines Benchmarks dürfen gleich sein.

> Wenn Sie den Benchmark verwenden, geht jede Frage an den Anbieter, den Sie wählen. Die Antwort und die Notiz bleiben auf Ihrem Computer. Alle, die die Benchmark-Datei, einen damit erstellten Snapshot oder einen Bericht mit allen Inhalten zu diesem Snapshot bekommen, können sie aber lesen. Lassen Sie Namen, Passwörter und andere private Daten weg.

Es gibt eine Ausnahme. Die [KI-Beurteilung](#ai-judge), die Sie selbst in der Befehlszeile starten, sendet die Frage, die Antwort des Modells, Ihre Antwort und die Kriterien an das Modell, das beurteilt.

Im Terminal hat der Bogen die Felder `question`, `answer` und `explanation`. Siehe [Befehle für Benchmarks](#benchmark-commands).

### Wie die Antwort geprüft wird

Bestimmt, wie eine Antwort des Modells mit Ihrer verglichen wird. Es gibt vier Arten: eine kurze Antwort, der exakte Text, Datenfelder oder Ihr eigenes Urteil. Jede Frage kann eine andere haben.

| Auswahl | Gut für | Punkte |
| --- | --- | --- |
| **Kurze Antwort** | Ein Wort, eine Zahl oder einen Buchstaben, auch nach einer langen Erklärung | 1 oder keiner |
| **Exakter Text** | Einen Code oder einen festen Satz, wenn die Form selbst der Test ist | 1 oder keiner |
| **JSON-Felder** | Mehrere Werte auf einmal | 1 für die Form und 1 für jeden richtigen Wert |
| **Ich beurteile sie** | Aufsätze, Zusammenfassungen, Übersetzungen und anderen freien Text | 1 für jedes Kriterium, das Sie aufführen |

Die Punkte einer Frage werden durch die Punkte geteilt, die bei ihr möglich sind. Deshalb wiegt jede Frage gleich viel. Ein neuer Benchmark beginnt mit der Art, die Sie auf der [ersten Seite](#new-benchmark) gewählt haben, und eine neue Frage mit der Art der Frage davor. Testen Sie Ihre Wahl mit [Antwort ausprobieren](#try-an-answer).

**Kurze Antwort** sucht im Antworttext nach dem letzten `The answer is` oder `The final answer is`, mit oder ohne Doppelpunkt, und liest die erste Textzeile danach. Wenn diese Wörter fehlen, muss die erste Zeile des Antworttexts die Antwort sein und sonst nichts.

| Richtige Antwort | Antworttext | Ergebnis |
| --- | --- | --- |
| `Paris` | `It lies on the Seine. The answer is: paris.` | Richtig |
| `Paris` | `Paris` | Richtig |
| `Paris` | `The answer is: **Paris**` | Richtig |
| `Paris` | `**The answer is:** Paris` | Kein Punkt, die Zeichen für Fettdruck umschließen die falschen Wörter |
| `Paris` | `The capital is Paris` | Kein Punkt, die Antwort steht nicht allein |
| `Paris` | `The answer is: Paris, France` | Kein Punkt, da steht noch ein anderes Wort |
| `85` | `The answer is: 85.0` | Richtig, die Zahlen sind gleich |
| `85` | `The answer is: 85 minutes` | Kein Punkt, da steht eine Einheit |
| `1000` | `The answer is: 1,000` | Kein Punkt, schreiben Sie Zahlen ohne Tausendertrennzeichen |
| `10.5` | `The answer is: 10,5` | Kein Punkt, das Dezimalzeichen ist ein anderes |
| `B` | `The answer is: (B)` | Richtig |
| `Velázquez` | `The answer is: Velazquez` | Kein Punkt, der Akzent fehlt |

Großschreibung, ein Punkt am Ende, Zeichen für Fettdruck um die Antwort und ein Leerzeichen nach einem Komma spielen keine Rolle. Bei `The answer is` muss das T großgeschrieben sein. Sagen Sie in Ihrer Frage, welche Einheit, welche Sprache und welches Dezimalzeichen Sie erwarten.

**Das Modell auffordern, mit „The answer is: …“ zu enden** hängt eine Zeile an Ihre Frage an: `End your reply with one line in this form: The answer is: X`. Das Modell weiß dann, wohin seine Antwort gehört, und kann sich davor erklären. Lassen Sie das Häkchen stehen, außer wenn Ihre Frage das schon verlangt. Die Zeile ist Teil der Frage. Sie wird also gesendet, gespeichert und in der Vorschau angezeigt. Sie ist auf Englisch, auch wenn Ihre Frage es nicht ist. Bei einer neuen Frage ist das Häkchen gesetzt, auch bei einer, die Sie von einer anderen Art auf **Kurze Antwort** umstellen.

**Exakter Text** verlangt dieselben Zeichen und sonst nichts, mit denselben Großbuchstaben, Leerzeichen und Zeilenumbrüchen. Bei `Wednesday` ist die Antwort `Wednesday` richtig. `wednesday`, `Wednesday.`, `"Wednesday"` und `It is Wednesday` erhalten nichts. Beenden Sie Ihre Frage mit einem Satz wie `Reply with the weekday and nothing else.` Wenn Ihr Text mit einem Leerzeichen oder einer leeren Zeile beginnt oder endet, sagt es eine Meldung, weil die Antwort das dann auch haben muss.

**JSON-Felder** ist für Daten. JSON ist eine Art, benannte Werte in geschweiften Klammern zu schreiben, und jeder benannte Wert ist ein Feld. Wenn die Antwort `{"chairs": 3, "total": 135}` ist, kann ein Antworttext 3 Punkte erreichen:

| Antworttext | Punkte | Warum |
| --- | --- | --- |
| `{"total": 135, "chairs": 3}` | 3 von 3 | Die Reihenfolge spielt keine Rolle |
| `{"chairs": 3, "total": 120}` | 2 von 3 | Ein Wert ist falsch |
| `{"chairs": 3, "total": "135"}` | 2 von 3 | Eine Zahl in Anführungszeichen ist Text und keine Zahl |
| `{"chairs": 3, "total": 135.0}` | 2 von 3 | `135` und `135.0` gelten als verschieden |
| `{"chairs": 3, "total": 135, "currency": "EUR"}` | 2 von 3 | Die Form hat ein Feld zu viel |
| `{"chairs": 3}` | 1 von 3 | Die Form und ein Wert gehen verloren |
| `The order is {"chairs": 3, "total": 135}` | 0 von 3 | Um das Objekt herum steht Text |

Drei Gravis-Zeichen um das Objekt, die viele Modelle ergänzen, kosten ebenfalls jeden Punkt. Nennen Sie deshalb die Felder in Ihrer Frage und beenden Sie sie mit `Return only the JSON object, without a code block.` Text in einem Wert muss Buchstabe für Buchstabe übereinstimmen, auch bei der Großschreibung, und die Reihenfolge innerhalb einer Liste zählt. Ihre Antwort braucht 1 bis 12 Felder. Ihre Namen können bis zu 64 Zeichen haben: Buchstaben von A bis Z, Ziffern, Bindestriche, Unterstriche und Punkte.

**Ich beurteile sie** ergibt von selbst keinen Score. Modelshot sammelt die Antworten, und Sie bewerten danach jede einzelne unter [Antwort beurteilen](#review-an-answer) oder mit der [KI-Beurteilung](#ai-judge) in der Befehlszeile. Bis dahin hat die Antwort keine Bewertung und fließt nicht in den Durchschnitt ein. Schreiben Sie unter **Was eine gute Antwort leisten muss** in jedes Feld ein Kriterium, etwa `Names the two causes` oder `Has fewer than 100 words`. **Weiteres Kriterium hinzufügen** fügt ein Feld hinzu, bis zu 12, und das Kreuz entfernt eines. Jedes Kriterium kann bis zu 1 KiB haben. Schreiben Sie Kriterien, die eine Person mit Ja oder Nein beantworten kann, damit zwei Personen zum selben Ergebnis kommen.

Im Terminal legt das Feld `rule` des Bogens die Art fest, mit `short`, `exact`, `json` oder `written`. `modelshot benchmark new --rule exact --out quiz.json` schreibt einen Bogen mit dieser Regel. Mit `--from FILE` gilt die Regel für alle Fragen der Datei.

### Antwort ausprobieren

Geben Sie ein, was ein Modell antworten könnte, und sehen Sie sofort, ob es als richtig zählen würde. Geprüft wird genauso wie in einem echten Durchlauf. Es wird nichts gesendet, und was Sie hier eingeben, wird nicht gespeichert.

Das Feld gibt es bei jeder Frage, die Modelshot selbst prüft. Bei **Ich beurteile sie** fehlt es. Das Ergebnis erscheint, sobald Ihre eigene Antwort und die Antwort zum Ausprobieren ausgefüllt sind.

| Meldung | Was sie heißt |
| --- | --- |
| **Richtig. Die Antwort erhält die volle Punktzahl.** | Diese Antwort erhält alle Punkte. |
| **Keine Punkte. Die endgültige Antwort weicht ab.** | Modelshot hat eine Antwort gelesen, die nicht Ihre ist. Suchen Sie nach einer Einheit, einem zweiten Wort, einem fehlenden Akzent, Zeichen für Fettdruck um die falschen Wörter oder einem kleinen Buchstaben am Anfang von `The answer is`. |
| **Keine Punkte. Der Antworttext darf nur die Antwort selbst enthalten oder muss mit „The answer is: …“ enden.** | Die Antwort ist ein Satz, und Modelshot kann nicht erkennen, welcher Teil die Antwort ist. |
| **Keine Punkte. Der Text weicht ab. Auch Leerzeichen und Satzzeichen zählen.** | Bei **Exakter Text** zählt jedes Zeichen. |
| **Keine Punkte. Die Antwort muss ein einziges JSON-Objekt mit genau diesen Feldern sein.** | Bei **JSON-Felder** steht noch anderer Text da, oder ein Feld fehlt oder ist zu viel. |
| **2 von 3 Punkten. total sollte 135 sein.** | Bei **JSON-Felder** weicht dieser Wert ab. Die anderen erhalten ihre Punkte. |

Die Punkte jeder Art finden Sie unter [Wie die Antwort geprüft wird](#how-to-check-the-reply).

Testen Sie mehr als die perfekte Antwort. Zum Beispiel:

- Ihre eigene Antwort in einem ganzen Satz.
- Die Antwort mit ihrer Einheit oder ohne ihren Akzent.
- Eine falsche Antwort, die ähnlich aussieht. Sie darf nicht als richtig zählen.

Wenn eine gute Antwort keine Punkte erhält, ändern Sie die Frage so, dass sie eine klarere Form verlangt, oder nehmen Sie eine andere Art der Prüfung.

Das Feld hat eine einzige Zeile. Zeilenumbrüche in einem Text, den Sie einfügen, werden zu Leerzeichen. Eine Antwort, die nach ihrer Lösung in einer neuen Zeile weitergeht, kann deshalb hier scheitern und in einem Durchlauf bestehen. Bei einem Benchmark mit [mehreren Varianten](#several-versions-of-a-question) wird Ihre Eingabe mit der Antwort von **Variante 1** verglichen.

Im Terminal verwenden Sie `modelshot benchmark try FILE --question 3 --answer TEXT`.

### Thema, Stufe und ID

Angaben, die Ihre Fragen ordnen, damit die Ergebnisse zeigen können, an welcher Art von Fragen ein Modell scheitert. Sie werden nicht an das Modell gesendet und ändern nicht, wie eine Antwort geprüft wird.

Öffnen Sie **Thema, Stufe und ID** am Ende einer Frage. Sie können alles lassen, wie es ist. Nützlich werden die Angaben, wenn ein Benchmark verschiedene Arten von Fragen hat.

| Feld | Wofür es ist | Zu Beginn |
| --- | --- | --- |
| **Thema** | Das Gebiet, etwa `history`. Die Ergebnisse zeigen den Score und die Änderungen für jedes Thema. | `general` |
| **Fähigkeit** | Was das Modell bei der Frage tun soll, etwa `dates`. [Scores nach Fähigkeit](#scores-by-skill) zeigt für jedes Thema mit jeder Fähigkeit eine Zeile. | `general` |
| **ID** | Ein Name für diese eine Frage in der Benchmark-Datei und in der Vorschau. Keine zwei Fragen dürfen denselben haben. | `question-1`, `question-2` und so weiter |
| **Stufe** | Wie schwer Sie die Frage finden: 1 für leicht, 2 für mittel, 3 für schwer. | 2 |

Geben Sie Fragen, die zusammengehören, dasselbe Thema, jedes Mal gleich geschrieben. Zwei oder drei Themen mit jeweils mehreren Fragen sagen mehr aus als zehn Themen mit je einer.

Niemand prüft die Stufe. Eine Frage der Stufe 3 ist genauso viel wert wie eine der Stufe 1. Bei einem Benchmark mit [mehreren Varianten jeder Frage](#several-versions-of-a-question) werden die wechselnden Fragen mit demselben Thema, derselben Fähigkeit und derselben Stufe als eine Gruppe verglichen.

Eine ID müssen Sie selten ändern. Eine Frage behält ihre ID, wenn Sie den Benchmark bearbeiten. Wenn Sie eine Frage entfernen, kann eine spätere Version ihre ID einer anderen geben. Die Liste der Antworten zeigt die erste Zeile einer Frage und nicht ihre ID.

Thema, Fähigkeit und ID können bis zu 64 Zeichen haben: Buchstaben von A bis Z, Ziffern, Bindestriche, Unterstriche und Punkte. Sie können alles eingeben. Bei einer Angabe, die anders geschrieben werden muss, steht unter dem Feld, wie, zum Beispiel **Gespeichert als Historia-de-Espana.**

Im Terminal hat der Bogen die Felder `topic`, `skill`, `level` und `id`.

### Fragen aus einer Tabelle

Fügt viele Fragen auf einmal hinzu, aus zwei Spalten einer Tabelle oder aus einer CSV-Datei. Sie sehen, was verstanden wurde, bevor etwas zu Ihrem Benchmark hinzukommt.

1. Markieren Sie in Ihrer Tabelle zwei Spalten: die Frage und ihre richtige Antwort. Eine dritte Spalte kann sagen, warum die Antwort richtig ist.
2. Kopieren Sie sie und fügen Sie sie in das Textfeld auf dieser Seite ein.
3. Sehen Sie sich die Liste unter **3 Fragen gefunden** an, oder welche Zahl auch immer dort steht. Sie zeigt die ersten fünf.
4. Wählen Sie **3 Fragen hinzufügen**. Die Schaltfläche zeigt, wie viele hinzukommen.

Die Seite öffnet sich mit **Fragen aus einer Tabelle einfügen**, wenn Sie einen Benchmark beginnen, oder mit **Aus einer Tabelle einfügen** unter Ihren Fragen. Diese Schaltfläche fehlt in einem Benchmark mit [mehreren Varianten einer Frage](#several-versions-of-a-question). Eine CSV-Datei, die Sie dann öffnen, wird abgewiesen, weil sie nur eine Variante jeder Frage enthält.

**CSV-Datei auswählen…** liest eine Datei, statt dass Sie etwas einfügen. CSV ist eine einfache Textform, die jedes Tabellenprogramm speichern kann. Dateien, die auf `.csv`, `.tsv` oder `.txt` enden, funktionieren, bis zu 1 MiB. Wenn Ihr Programm CSV in UTF-8 anbietet, nehmen Sie das, damit jeder Akzent und jeder Umlaut so ankommt, wie Sie ihn geschrieben haben. Eine Datei von Excel, Numbers oder OpenDocument kann nicht direkt gelesen werden. Speichern Sie sie zuerst als CSV. Der Text der Datei erscheint im Textfeld, wo Sie ihn korrigieren können. Wenn Sie dort etwas anderes eingegeben oder eingefügt haben, fügen Sie es zuerst hinzu oder leeren Sie das Feld. Bis dahin wird keine Datei geöffnet, weil sie Ihren Text ersetzen würde.

So werden die Zeilen gelesen:

- Eine Zeile der Tabelle ist eine Frage. Leere Zeilen werden übersprungen.
- Spalten sind durch Tabulatoren, Kommas oder Semikolons getrennt, mit oder ohne Leerzeichen dahinter. Wenn es einen Tabulator gibt, zählen Tabulatoren, außer wenn ein Komma oder ein Semikolon klar besser passt, zum Beispiel, weil es die Überschriften teilt, oder in einer `.csv`-Datei, weil es jede Zeile teilt und der Tabulator nicht. Ohne Tabulator nimmt Modelshot das Zeichen, das den größten Teil der Zeilen in zwei oder drei Spalten teilt.
- Eine Zelle, die das Trennzeichen oder einen Zeilenumbruch enthält, muss in doppelten Anführungszeichen stehen. Tabellenprogramme machen das für Sie.
- Die erste Zeile wird weggelassen, wenn ihre ersten beiden Zellen Überschriften sind, etwa `Question` und `Answer`, `Prompt` und `Expected` oder `Pregunta` und `Respuesta`. Wenn in den Überschriften die Antwort zuerst steht, etwa `Answer` und `Question`, tauschen die beiden Spalten den Platz. Jede andere Überschrift gilt als Frage. Entfernen Sie sie also.
- Eine erste Spalte, die die Fragen nur nummeriert, wird weggelassen. Ihre Überschrift ist `No`, `Nr`, `#`, `ID` oder ein ähnliches Wort, oder jede Zelle unter einer anderen Überschrift ist leer oder eine Nummer wie `1` oder `q-1`. Ohne Überschriften muss sie die Zeilen zählen, etwa 1, 2 und 3. Sie lesen dann **Die erste Spalte, „No“, wird weggelassen. Wenn die Fragen ihren Inhalt brauchen, schreiben Sie ihn in die Fragen.**
- Wenn vor der Frage eine Spalte mit einer anderen Überschrift steht, etwa `Topic`, und Texte enthält, wird keine Zeile übernommen, weil Modelshot nicht erkennen kann, ob sie zur Frage gehören. Dasselbe geschieht bei Überschriften wie `Input`, `Question` und `Answer`.

Neue Fragen werden geprüft wie die letzte Frage Ihres Entwurfs und, wenn es keine gibt, als **Kurze Antwort**. Bei **JSON-Felder** muss die zweite Spalte JSON-Objekte enthalten. Bei **Ich beurteile sie** ist die zweite Spalte das, was eine gute Antwort leisten muss.

Bei kurzen Antworten hängt **Das Modell auffordern, mit „The answer is: …“ zu enden** an jede Frage eine Zeile an, damit Modelshot die Antwort in einem langen Text findet. Zuerst ist es eingeschaltet. Schalten Sie es aus, wenn Ihre Fragen das schon verlangen. Siehe [Wie die Antwort geprüft wird](#how-to-check-the-reply).

| Meldung | Was sie heißt |
| --- | --- |
| **Jede Zeile braucht eine Frage und ihre Antwort. Kopieren Sie beide Spalten zusammen.** | Es wurde keine Frage gefunden. Oft wurde nur eine Spalte kopiert. |
| **1 Zeile ohne Frage oder Antwort wird weggelassen: „Capital?“.** | Eine der beiden Zellen ist leer. Die Meldung zitiert die erste solche Zeile. |
| **1 Zeile mit mehr als drei Spalten wurde weggelassen. Kopieren Sie nur die Frage, die Antwort und den Grund.** | Modelshot rät nicht, welche Spalte die Antwort enthält. |
| **Ein Benchmark enthält höchstens 50 Fragen. Die ersten 50 werden hinzugefügt.** | Der Rest wird weggelassen. Die Zahl ist kleiner, wenn Ihr Entwurf schon Fragen hat. |

Beim Hinzufügen wird noch nichts gespeichert. Die Fragen stehen geschlossen in Ihrer Liste, wo Sie jede öffnen und ändern können. Wenn der Benchmark keinen Namen hat, erhält er den Namen der Datei. Eine Frage, die zweimal vorkommt, wird zweimal hinzugefügt, und beim [Speichern](#save-a-benchmark) erfahren Sie, welche gleich sind. **Zurück** führt zurück, ohne etwas hinzuzufügen, und behält Ihren Text. Im Formular steht dann **3 eingefügte Fragen sind noch nicht hinzugefügt.** Wählen Sie **Anzeigen**, um zu ihnen zurückzukehren, oder **Verwerfen**, um sie zu vergessen. Solange Sie sich nicht entscheiden, wird der Benchmark nicht gespeichert. Wenn Sie mit dieser Seite begonnen haben, fragt **Zurück** nach, bevor Ihr Text verloren geht.

Im Terminal liest `modelshot benchmark new --from FILE` eine CSV-Datei und `modelshot benchmark new --from - --name NAME` die Zeilen, die Sie einfügen. Beide speichern die Fragen in Ihrer Bibliothek. Mit `--out SHEET` schreiben sie einen Bogen, den Sie noch ändern können.

### Mehrere Varianten einer Frage

Damit schreiben Sie jede Frage in drei oder mehr Varianten mit anderen Angaben. Jeder Snapshot wiederholt eine Variante und stellt dazu eine andere, die wechselt. Ein Modell kann die Antwort deshalb nicht auswendig kennen.

Sie finden das Kästchen **Mehrere Varianten jeder Frage schreiben** unter **Weitere Optionen**. Es ist zuerst leer und gilt für den ganzen Benchmark.

| Was sich ändert | Aus | Ein |
| --- | --- | --- |
| Sie schreiben für jede Frage | 1 Variante | 3 bis 128 Varianten |
| Ein Snapshot stellt für jede Frage | 1 Variante | 2 Varianten |
| Gleich bei jeder erneuten Befragung | Jede Frage | Eine Variante jeder Frage |
| Anders bei jeder erneuten Befragung | Nichts | Eine weitere Variante jeder Frage |

Lassen Sie es bei Ihrem ersten Benchmark ausgeschaltet. Sie schreiben weniger, ein Durchlauf ist kürzer, und Sie vergleichen immer Antworten auf dieselben Fragen.

Schalten Sie es ein, wenn Sie dasselbe Modell viele Male messen und wissen wollen, ob ein guter Score auch bei Fragen gilt, die es nicht gerade eben gesehen hat. Die Ergebnisse zeigen dann zwei Scores. Der [Score für wiederholte Fragen](#replay-score) gehört zu der Variante, die sich wiederholt, und der [Score für neue Fragen](#fresh-score) zu der, die wechselt. Der Preis dafür sind mehr Schreibarbeit und doppelt so viele Anfragen: 10 Fragen ergeben 20 in jedem Snapshot.

Wenn Sie es einschalten, wird Ihr Text zu **Variante 1**, und jede Frage erhält zwei weitere, leere Varianten. **Variante hinzufügen** fügt eine hinzu. **Variante entfernen** nimmt sofort eine heraus, ohne dass Sie sie zurückholen können, und fehlt, solange eine Frage nur 3 hat. Jede Variante hat ihre eigene Frage, Antwort und Notiz. Gemeinsam sind die Art der Prüfung, die Kriterien für die Beurteilung, das Thema, die Fähigkeit, die Stufe und die ID. Bei **JSON-Felder** braucht jede Variante dieselben Feldnamen.

Ändern Sie die Angaben und behalten Sie die Aufgabe bei. Zum Beispiel bei der Frage nach dem Paket, das 3 Werktage später ankommt:

| Variante | Das Paket geht ab am | Richtige Antwort |
| --- | --- | --- |
| **Variante 1** | Freitag | `Wednesday` |
| **Variante 2** | Montag | `Thursday` |
| **Variante 3** | Donnerstag | `Tuesday` |

Halten Sie die Varianten gleich schwer. Wenn eine schwerer ist, bewegt sich der Score, obwohl sich das Modell nicht geändert hat, und Modelshot kann das nicht bemerken.

Der [Seed](#seed) des ersten Snapshots entscheidet, welche Variante sich wiederholt. Es ist nicht immer **Variante 1**. Eine [erneute Befragung](#recheck) stellt sie wieder und wählt eine wechselnde Variante, die der Snapshot davor nicht gestellt hat. Bei 3 Varianten wechselt diese zwischen den anderen beiden hin und her. Schreiben Sie für eine lange Reihe mehr.

Wenn Sie es wieder ausschalten, wird von jeder Frage nur **Variante 1** gespeichert. Die anderen Varianten bleiben im Entwurf, bis Sie speichern oder ihn verlassen, falls Sie es sich anders überlegen.

Im Terminal schreibt `modelshot benchmark new --rotating --out quiz.json` einen Bogen mit Varianten.

### Version und Herkunftsangaben

Eine Versionsnummer, die zwei Stände Ihres Benchmarks unterscheidet, und vier kurze Notizen dazu, wer seine Fragen geschrieben hat und woher sie stammen. Für einen ersten Versuch brauchen Sie nichts davon.

Öffnen Sie **Weitere Optionen** unter den Fragen, um sie zu sehen.

**Version** ist nach einer Änderung wichtig. Ein Score hat nur zusammen mit den Fragen dahinter eine Bedeutung, deshalb erhält jede gespeicherte Änderung eine eigene Version. Ein neuer Benchmark beginnt mit `1`. Wenn Sie einen [bearbeiten](#preview-a-benchmark), trägt Modelshot die nächste ein, die in Ihrer Bibliothek frei ist: `2` nach `1`, `1.10` nach `1.9` und `beta-2` nach `beta`. Sie können eine andere eingeben. Sie kann bis zu 64 Zeichen haben: Buchstaben von A bis Z, Ziffern, Bindestriche, Unterstriche und Punkte. Wenn sie anders geschrieben werden muss, zeigt die Zeile darunter mit **Wird als**, wie sie geschrieben wird.

Die vier Notizen bleiben beim Benchmark, auch wenn Sie ihn teilen:

| Feld | Was Sie schreiben | Zu Beginn |
| --- | --- | --- |
| **Autor** | Wer die Fragen geschrieben hat. Nennen Sie auch den ersten Autor, wenn Sie etwas kopiert haben. | `Local author` |
| **Woher die Fragen stammen** | Ein Buch, eine Prüfung oder eine Webadresse, oder dass Sie sie selbst geschrieben haben | `Original` |
| **Bedingungen der Weiterverwendung** | Was andere damit tun dürfen, etwa `Private` oder der Name einer Lizenz wie `CC BY 4.0` | `Private` |
| **Wie sie ausgewählt wurden** | Warum diese Fragen und keine anderen, etwa `The ten we get most often` | `Manual` |

Sie ändern nichts daran, wie ein Modell getestet wird. Füllen Sie sie aus, bevor Sie den Benchmark teilen, und am besten vor dem ersten Snapshot. Sie helfen auch Ihnen, wenn Sie die Datei ein Jahr später öffnen.

**Bedingungen der Weiterverwendung** ist eine Notiz und kein Schloss. Sie hält niemanden auf, der die Datei hat. Modelshot kann nicht feststellen, ob Sie einen Text teilen dürfen. Prüfen Sie das also selbst.

Wenn Sie einen Benchmark bearbeiten, bleiben die ersten drei Notizen. **Wie sie ausgewählt wurden** wird zu `Manual selection or edit from SHA-256` und einem langen Code. Der Code ist die Prüfsumme der Version, von der Sie ausgegangen sind. So können andere sehen, woher Ihre stammt. Sie können etwas ergänzen oder etwas anderes schreiben.

Keine der vier darf leer sein, und jede kann bis zu 4.096 Byte haben, etwa ebenso viele Buchstaben. Sie enthalten keine Zeilenumbrüche. Ein Umbruch, den Sie einfügen, wird zu einem Leerzeichen. Die [Vorschau](#preview-a-benchmark) zeigt den Autor und die Bedingungen unter dem Namen und die anderen beiden unter **Quelle und Prüfung**.

In diesem Teil steht auch das Kästchen für [mehrere Varianten einer Frage](#several-versions-of-a-question). Das ist etwas anderes: Damit schreiben Sie eine Frage innerhalb desselben Benchmarks auf verschiedene Weise.

Im Terminal hat der Bogen die Felder `version`, `author`, `source`, `license` und `selection`.

### Benchmark speichern

Prüft, was Sie geschrieben haben, und bewahrt den Benchmark in Ihrer Bibliothek auf diesem Computer auf. Es wird nichts gesendet. Wenn etwas fehlt, sagt Modelshot, was es ist, und bringt Sie dorthin.

Die Schaltfläche oben auf der Seite heißt bei einem neuen Benchmark **Benchmark speichern** und beim Bearbeiten **Neue Version speichern**. Wenn alles da ist, öffnet sich die [Vorschau](#preview-a-benchmark) des fertigen Benchmarks mit der Meldung **In Ihrer Bibliothek gespeichert.** Von dort können Sie ihn in einem neuen Snapshot verwenden.

Wenn etwas fehlt, sagt eine Zeile oben, wie viel es ist, und nennt das Erste. Zum Beispiel: **Vor dem Speichern sind noch 3 Dinge offen. Name: Geben Sie dem Benchmark einen Namen.** Jedes Feld, bei dem Sie etwas tun müssen, hat einen roten Rand und eine Meldung darunter, und seine Frage hat in der Liste ein Warnzeichen. Beim ersten davon können Sie gleich tippen. Wenn es stimmt, verschwindet seine Meldung, und **Zur Stelle gehen** führt zum nächsten. Wählen Sie dann die Schaltfläche noch einmal.

| Meldung | Was Sie tun können |
| --- | --- |
| **Geben Sie dem Benchmark einen Namen.** | Geben Sie einen Namen ein. |
| **Verwenden Sie mindestens einen Buchstaben von A bis Z oder eine Ziffer.** | Ein Name, ein Thema, eine Fähigkeit oder eine ID besteht nur aus Zeichen oder Buchstaben, die nicht in die Datei passen. Ergänzen Sie einen einfachen Buchstaben oder eine Ziffer. |
| **Schreiben Sie die Frage.** | Eine Frage ist leer. Füllen Sie sie aus oder entfernen Sie sie. |
| **Das fragt dasselbe wie Frage 1.** | Zwei Fragen sind gleich. Ändern oder entfernen Sie eine. |
| **Das wiederholt eine andere Variante derselben Frage.** | Ändern Sie die Angaben in einer der Varianten. |
| **Fügen Sie die richtige Antwort hinzu.** | Nur eine Frage, die Sie selbst beurteilen, kommt ohne sie aus. |
| **Das kann nicht als kurze Antwort geprüft werden. Schreiben Sie es in eine Zeile.** | Die Antwort hat einen Zeilenumbruch oder nur Zeichen, die die Prüfung entfernt oder auch in einer leeren Antwort findet. Kürzen Sie sie, oder nehmen Sie eine andere [Art, die Antwort zu prüfen](#how-to-check-the-reply). |
| **2 eingefügte Fragen sind noch nicht hinzugefügt.** | Sie haben die Seite [Fragen aus einer Tabelle](#questions-from-a-spreadsheet) verlassen, ohne sie hinzuzufügen. **Anzeigen** führt zu ihnen zurück. **Verwerfen** vergisst sie. |
| **Schreiben Sie die Antwort als JSON, etwa {"city": "Paris"}.** | Prüfen Sie die geschweiften Klammern, die Anführungszeichen und die Kommas. |
| **Verwenden Sie 1 bis 12 Felder.** | Entfernen Sie einige, oder fragen Sie in einer zweiten Frage danach. |
| **Benennen Sie das Feld** und mehr | Ein Feldname hat ein Leerzeichen, einen Akzent oder ein anderes Zeichen, oder er ist zu lang. |
| **Die Zahl in** einem Feld **ist zu lang für einen exakten Vergleich. Setzen Sie sie in Anführungszeichen.** | Schreiben Sie sie als Text, und verlangen Sie auch vom Modell Text. |
| **Verwenden Sie in jeder Variante dieselben Feldnamen.** | Vergleichen Sie sie mit **Variante 1**. |
| **Schreiben Sie 3 bis 128 Varianten dieser Frage.** | Die Frage hat zu wenige oder zu viele [Varianten](#several-versions-of-a-question). Wählen Sie **Variante hinzufügen**, oder entfernen Sie einige. |
| **Geben Sie an, was eine gute Antwort leisten muss.** | Ein Kriterium ist leer. Füllen Sie es aus, oder entfernen Sie es mit seinem Kreuz. |
| **Frage 1 hat dieselbe ID.** | Ändern Sie eine der beiden unter [Thema, Stufe und ID](#topic-level-and-id). |
| **Wählen Sie mindestens eine Frage aus.** | Jedes Kästchen ist leer. Setzen Sie ein Häkchen. |
| **Ein Benchmark enthält höchstens 50 Fragen. Entfernen Sie einige.** | Schreiben Sie den Rest als zweiten Benchmark. |
| **Geben Sie dem Benchmark eine Version, etwa 1.** | Die Version ist leer, oder sie hat keinen einfachen Buchstaben und keine Ziffer. |
| **Ihre Bibliothek enthält diese Version bereits. Geben Sie eine andere an.** | Es gibt einen Benchmark mit diesem Namen und dieser Version. Ändern Sie eines von beiden. |
| **Füllen Sie die vier Herkunftsangaben aus, jede in einer Zeile.** | Eine der [vier Notizen](#version-and-credits) ist leer oder länger als 4.096 Byte. |
| **Kürzen Sie** und eine Größe | Ein Text ist zu lang. Erlaubt sind 96 KiB für eine Frage, 8 KiB für eine Antwort, 4 KiB für eine Notiz und 1 KiB für ein Kriterium. |

Zwei weitere Meldungen können in Rot über der Seite stehen. **die Benchmark-Datei überschreitet 4 MiB** heißt, dass der ganze Benchmark zu viel Text hat, etwa vier Millionen Buchstaben. Teilen Sie ihn also in zwei. **Zugangsdaten eines Anbieters** heißt, dass irgendwo im Text einer Ihrer API-Schlüssel steht. Entfernen Sie ihn.

Beim Speichern entsteht eine Datei im Ordner `benchmarks` Ihres [Datenordners](#data-folder). Sie enthält die Fragen, die Antworten, die Notizen, die Kriterien für die Beurteilung, Thema, Stufe und ID und die Herkunftsangaben als lesbaren Text. Was Sie unter [Antwort ausprobieren](#try-an-answer) eingegeben haben, steht nicht darin, und auch keine Fragen ohne Häkchen. Ein Punkt am Ende einer kurzen Antwort wird weggelassen, weil die Prüfung ihn ignoriert.

Eine gespeicherte Version ändert sich nie. **Neue Version speichern** schreibt eine zweite Datei neben die erste, auch wenn Sie nichts geändert haben. Wenn das Formular für einen neuen Snapshot die frühere Version verwendet hat, nimmt es die neue, und die Meldung ist **In Ihrer Bibliothek gespeichert. „Neuer Snapshot“ verwendet jetzt diese Version.** Ihre Snapshots behalten die Fragen, mit denen sie entstanden sind.

Snapshots, die mit zwei Versionen entstanden sind, lassen sich nicht vergleichen, wie klein die Änderung auch ist, selbst wenn es nur eine Herkunftsangabe ist. Korrigieren Sie Ihre Fragen also, bevor Sie eine lange Reihe beginnen. Siehe [Zwei Snapshots lassen sich nicht vergleichen](#two-snapshots-cannot-be-compared).

Modelshot prüft die Form dessen, was Sie geschrieben haben. Es kann nicht erkennen, dass eine Antwort falsch oder eine Frage unklar ist. Lesen Sie jede Frage in der Vorschau so, als wären Sie das Modell. Können Sie allein aus dem Text antworten, und ist Ihre Antwort die, die darunter steht?

Im Terminal nennt `modelshot benchmark check FILE` alles, was fehlt, und `modelshot benchmark save FILE` speichert den Benchmark.

## Einstellungen und Extras

### Seite „Einstellungen“

Die Seite, auf der Sie wählen, wie Modelshot aussieht und wie es sich öffnet. Sie ändert nur die App selbst, nie Ihre Snapshots oder die Art, wie ein Modell befragt wird.

Um sie zu öffnen, wählen Sie **Einstellungen** weit unten in der Seitenleiste, oder drücken Sie Strg und `,`. Auf einem Mac drücken Sie statt Strg die Befehlstaste.

Jede Änderung wirkt sofort und wird für den nächsten Start gespeichert. Es gibt keine Schaltfläche zum Speichern, und der Hinweis neben dem Titel sagt es: **Änderungen werden sofort gespeichert**.

| Einstellung | Was sie ändert |
| --- | --- |
| **Sprache** | Die Sprache der Menüs, der Erklärungen und der Ergebnisse. Siehe [Sprache](#language). |
| **Textgröße** | Wie groß Text und Bedienelemente sind. Siehe [Textgröße](#text-size). |
| **Design** | Helle oder dunkle Farben. Siehe [Design](#theme). |
| **Seitenleiste** | Namen oder nur Symbole am linken Rand. Siehe [Seitenleiste](#sidebar). |
| **Bewegung reduzieren** | Ob Bedienelemente sich verschieben und langsam ein- und ausblenden. Siehe [Bewegung reduzieren](#reduce-motion). |
| **Startseite** | Die Seite, die Sie nach einem Start sehen. Siehe [Startseite](#first-page). |
| **Fenster merken** | Ob sich das Fenster in seiner letzten Größe öffnet. Siehe [Fenster merken](#remember-the-window). |
| **Rundgang** | **Rundgang starten** zeigt die App an einem simulierten Beispiel. Siehe [Der Rundgang](#the-tour). |
| **Erste Schritte** | Zeigt oder verbirgt eine kurze Liste für den Einstieg auf der Seite „Snapshots“. Siehe [Erste Schritte](#first-steps). |
| **Datenordner** | Zeigt, wo Ihre Dateien sind. **Pfad kopieren** kopiert diesen Ort, damit Sie ihn in eine Dateiverwaltung oder ein Terminal einfügen können. Siehe [Datenordner](#data-folder). |

**Standard wiederherstellen** oben rechts setzt das Aussehen und den Start der App auf ihren ersten Zustand zurück. Siehe [Standard wiederherstellen](#restore-defaults).

Der Anbieter, das Modell und die Optionen eines Durchlaufs stehen nicht auf dieser Seite. Sie wählen sie im Formular für einen [neuen Snapshot](#new-snapshot), und **Als Standard speichern** merkt sich dort einige davon. Siehe [Als Standard speichern](#save-defaults). Befehle in einem Terminal verwenden die Einstellungen dieser Seite nicht.

Während ein Durchlauf läuft, den Sie gestartet haben, warten **Einstellungen** und **Extras**, bis er endet. Die Textgröße können Sie trotzdem mit den Tasten ändern. Ein Durchlauf nach Zeitplan sperrt die Seite nicht.

Wenn ein roter Kasten sagt **Diese Einstellungen gelten, bis Sie Modelshot schließen. Sie konnten nicht gespeichert werden**, nennt der Rest der Zeile den Grund, etwa einen vollen Datenträger oder ein fehlendes Zugriffsrecht. Beheben Sie ihn und ändern Sie irgendeine Einstellung noch einmal.

Im Terminal zeigt und ändert `modelshot config` die Standardwerte eines Durchlaufs. Die anderen Einstellungen ändern nur, wie das Fenster aussieht.

### Sprache

Die Sprache, die die App spricht: Englisch, Spanisch, Französisch, Deutsch, Portugiesisch oder Italienisch. Modelshot startet auf jedem Computer auf Englisch, welche Sprache Ihr System auch verwendet.

Um eine andere zu wählen, öffnen Sie **Einstellungen** und nehmen Sie sie aus der Liste neben **Sprache**, unter **Darstellung**. Solange Sie noch keinen Snapshot haben, stehen die sechs Sprachen auch unten auf der Seite **Snapshots**. Jede trägt den Namen, den ihre Sprecher ihr geben. So finden Sie Ihre eigene, auch wenn Sie den Rest der Seite nicht lesen können. Die Änderung wirkt sofort.

Sie ändert die Menüs, die Schaltflächen, die Erklärungen, die Meldungen und die Schreibweise von Datum und Zahlen. In einem Zahlenfeld wie **Temperatur** können Sie vor den Dezimalstellen ein Komma oder einen Punkt eingeben. Das bleibt, wie es ist:

- Was ein Modell erhält. Eine Frage in anderen Worten ist eine andere Frage, und Sie könnten ihre Antworten nicht mehr mit den früheren vergleichen.
- Fragen, Antworten, Beurteilungen und Namen. Sie bleiben in der Sprache, in der jemand sie geschrieben hat.
- Snapshots und exportierte Dateien, deren Hinweise auf Englisch sind. So heißt eine Datei auf jedem Computer dasselbe.

Um ein Modell in Ihrer eigenen Sprache zu befragen, [schreiben Sie einen Benchmark](#new-benchmark) darin.

Im Terminal ist alles auf Englisch, damit ein Skript auf jedem Computer dieselben Wörter liest. Es gibt keinen Befehl, um das zu ändern.

### Textgröße

Wie groß Text und Bedienelemente auf dem Bildschirm sind, von 80 % bis 200 %. Mit der automatischen Einstellung passt die Größe zur Höhe Ihres Bildschirms.

Machen Sie die Buchstaben größer, wenn Sie sich zum Lesen vorbeugen müssen. Alles andere wächst mit.

Sie wählen die Größe unter **Darstellung** in den **Einstellungen**:

- **Automatisch** ist zuerst eingeschaltet. Wenn Sie das Häkchen entfernen, bleibt die Größe bei der angezeigten Zahl.
- Die Schaltflächen mit Minus und Plus ändern die Größe auf die nächste Stufe von 10 %. Sie schalten auch **Automatisch** aus.

Sie können die Größe auf jeder Seite ändern, auch während eines Durchlaufs:

| Was Sie tun wollen | So geht es |
| --- | --- |
| Die Größe Stufe für Stufe ändern | Strg halten und das Mausrad drehen, oder auf einem Touchpad zwei Finger auseinander- oder zusammenziehen |
| Text vergrößern | Strg und `+` |
| Text verkleinern | Strg und `-` |
| Zu **Automatisch** zurückkehren | Strg und `0` |

Auf einem Mac drücken Sie statt Strg die Befehlstaste. Nach jeder dieser Änderungen steht die neue Größe einen Moment lang oben im Fenster.

Bei **Automatisch** hängt die Größe von der Höhe des Bildschirms in den Einheiten ab, die Ihr System verwendet. Auf einem Bildschirm, den Ihr System vergrößert, ist diese Zahl kleiner als die Zahl der Pixel.

| Höhe des Bildschirms | Größe |
| --- | --- |
| Unter 800 | 110 % |
| 800 bis 1299 | 120 % |
| 1300 bis 1899 | 140 % |
| 1900 oder mehr | 160 % |

Es zählt der Bildschirm, auf dem sich das Fenster geöffnet hat. Wenn Sie das Fenster auf einen anderen Bildschirm verschieben und der Text dort nicht passt, wählen Sie selbst eine Größe. Wenn das System den Bildschirm nicht meldet, heißt **Automatisch** 120 %.

Großer Text braucht mehr Platz. In einem kleinen Fenster wechselt die Seitenleiste zu Symbolen, und wenn der Platz dann noch nicht reicht, erreichen Sie den Rest der Seite über Bildlaufleisten. Wenn Sie großen Text und die Namen in der Seitenleiste wollen, machen Sie das Fenster breiter.

Im Terminal sind die Buchstaben die Ihres Terminals, deshalb gibt es dafür keinen Befehl.

### Design

Ob Modelshot helle Farben oder dunkle Farben verwendet oder der Einstellung Ihres Computers folgt. Ihre Dateien und Ergebnisse bleiben dieselben.

| Auswahl | Was Sie sehen |
| --- | --- |
| **System** | Die helle oder dunkle Einstellung von Windows oder macOS, auch wenn sie wechselt. Das ist der Standard. |
| **Hell** | Dunklen Text auf einer hellen Seite. |
| **Dunkel** | Hellen Text auf einer dunklen Seite. |

Unter Linux erhält die App die Einstellung des Systems nicht, deshalb heißt **System** dort immer helle Farben. Wählen Sie selbst **Dunkel**, wenn Sie es wollen.

Die Änderung ist sofort sichtbar und bleibt für den nächsten Start. Sie können sie an drei Stellen vornehmen:

- **Einstellungen**, unter **Darstellung**.
- **Extras**, ebenfalls unter **Darstellung**.
- Die [Suche](#find-anything), wo die drei **Design des Systems**, **Helles Design** und **Dunkles Design** heißen.

Im Terminal sind die Farben die Ihres Terminals, deshalb gibt es dafür keinen Befehl.

### Seitenleiste

Die Seitenleiste ist die Spalte am linken Rand, die zu jeder Seite führt. Sie kann Symbole mit ihren Namen zeigen oder nur die Symbole, damit mehr Platz für die Seite bleibt.

| Auswahl | Was Sie sehen |
| --- | --- |
| **Automatisch** | Namen und Symbole, solange das Fenster Platz für beides hat, und in einem schmalen Fenster nur Symbole. Das ist der Standard. |
| **Nur Symbole** | Immer nur die Symbole. |

Bei **Automatisch** brauchen auch eine größere [Textgröße](#text-size) und dieses Handbuch neben der Seite Platz. Die Namen können also verschwinden, obwohl Sie das Fenster nicht geändert haben. Machen Sie das Fenster breiter, wählen Sie eine kleinere Textgröße oder schließen Sie das Handbuch, um sie wieder zu sehen.

Solange Sie nur Symbole sehen:

- Zeigen Sie mit der Maus auf ein Symbol, um seinen Namen zu lesen.
- Die Liste **Zuletzt** mit Ihren neuesten Snapshots zeigt nur den geöffneten Snapshot. Auf der [Seite „Snapshots“](#snapshots-page) stehen weiterhin alle.
- Ein aktiver [Zeitplan](#active-schedule) erscheint als Punkt auf seinem Symbol.

Wählen Sie **Nur Symbole**, wenn Sie für lange Antworten eine breite Seite wollen und die Symbole schon kennen.

Im Terminal gibt es keine Seitenleiste und keinen Befehl dafür.

### Bewegung reduzieren

Schaltet die kleinen Bewegungen der App aus, zum Beispiel Schalter, die gleiten, und Bereiche, die langsam erscheinen. Zuerst ist die Einstellung ausgeschaltet.

Schalten Sie sie ein, wenn Bewegung auf dem Bildschirm Sie ermüdet oder stört. Bedienelemente wechseln dann sofort, und die Quadrate, die den Fortschritt eines Durchlaufs zeigen, pulsieren nicht mehr.

Sonst ändert sich nichts. Modelshot liest die ähnliche Einstellung Ihres Betriebssystems nicht. Schalten Sie diese hier also selbst ein, auch wenn Sie jene verwenden.

Im Terminal bewegt sich nichts, deshalb gibt es dafür keinen Befehl.

### Startseite

Die Seite, die Modelshot nach einem Start zeigt. Wählen Sie die, auf der Sie meist beginnen.

| Auswahl | Gut, wenn Sie meist |
| --- | --- |
| **Snapshots** | Frühere Ergebnisse lesen und vergleichen. Das ist der Standard. |
| **Neuer Snapshot** | Gleich ein Modell befragen. Es öffnet sich nur das Formular. Nichts wird gesendet, bevor Sie selbst einen Durchlauf starten. |
| **Benchmarks** | Eigene Fragen schreiben oder bearbeiten. |

Die Auswahl gilt ab dem nächsten Start. Die Seite, auf der Sie sind, bleibt offen.

Wenn Sie Modelshot starten, indem Sie eine Datei öffnen, erscheint diese Datei statt der Startseite.

Im Terminal führt jeder Befehl direkt zu seinem Ergebnis, deshalb gibt es keine Startseite.

### Fenster merken

Öffnet Modelshot in der Größe, die das Fenster beim Schließen hatte. Zuerst ist die Einstellung eingeschaltet.

Modelshot merkt sich die Breite, die Höhe und ob das Fenster den ganzen Bildschirm gefüllt hat. Die Position merkt es sich nicht, weil Ihr System entscheidet, wo ein Fenster erscheint. Wenn die letzte Größe nicht auf den Bildschirm passt, öffnet sich das Fenster kleiner.

Wenn Sie die Einstellung ausschalten, wird die gemerkte Größe gelöscht. Von da an hat das Fenster bei jedem Start die übliche erste Größe. Sie bietet viel Platz und passt auf Ihren Bildschirm.

Schalten Sie sie zum Beispiel aus, wenn Sie einen Computer mit anderen teilen oder oft zwischen einem großen und einem kleinen Bildschirm wechseln.

Im Terminal kümmert sich Ihr Terminal selbst um sein Fenster, deshalb gibt es dafür keinen Befehl.

### Standard wiederherstellen

Setzt das Aussehen und den Start der App mit einem Klick auf ihren ersten Zustand zurück. Ihre Snapshots, Benchmarks und Schlüssel bleiben, wie sie sind.

Die Schaltfläche steht oben rechts in den **Einstellungen**. Sie wirkt sofort und ohne Rückfrage. Die Meldung **Die Oberfläche hat wieder die Standardeinstellungen.** bestätigt es. Es gibt keine Schaltfläche, um das rückgängig zu machen, aber Sie können jede Einstellung neu wählen.

| Wird zurückgesetzt | Wert |
| --- | --- |
| [Sprache](#language) | Englisch |
| [Textgröße](#text-size) | **Automatisch** |
| [Design](#theme) | **System** |
| [Seitenleiste](#sidebar) | **Automatisch** |
| [Bewegung reduzieren](#reduce-motion) | Aus |
| [Startseite](#first-page) | **Snapshots** |
| [Fenster merken](#remember-the-window) | Ein |
| [Erste Schritte](#first-steps) | Sichtbar, bis alle Schritte erledigt sind |
| Breite der Liste mit den Antworten | Die erste Breite |

Die Schaltfläche lässt Ihre Snapshots und Benchmarks unberührt, ebenso die festgelegte [Vergleichsbasis](#baseline), Ihre [gespeicherten Modelle](#saved-models), Ihre [Einstellungsprofile](#settings-profiles), einen gemerkten Schlüssel und alles, was [Als Standard speichern](#save-defaults) aufbewahrt hat.

Um das Formular für einen neuen Snapshot auf seine ersten Werte zurückzusetzen, ändern Sie sie dort und wählen Sie noch einmal **Als Standard speichern**.

Im Terminal stellt `modelshot config --reset` die Standardwerte eines Durchlaufs wieder her. Für das Aussehen des Fensters gibt es keinen Befehl.

### Menü „Extras“

Ein Menü mit Aktionen, die zu keiner einzelnen Seite gehören. Es öffnet eine Datei, startet den Rundgang, erstellt ein Beispiel, liest die Liste der Snapshots neu ein und ändert die Farben.

Wählen Sie **Extras** unten in der Seitenleiste.

| Eintrag | Was er macht |
| --- | --- |
| **Snapshot öffnen…** | Öffnet einen Snapshot aus einem beliebigen Ordner. Strg und O macht dasselbe. Sie können hier auch eine Benchmark-Datei auswählen. Siehe [Snapshot-Datei öffnen](#open-a-snapshot-file). |
| **Rundgang starten** | Zeigt in etwa einer Minute die wichtigsten Teile der App an einem simulierten Beispiel. Siehe [Der Rundgang](#the-tour). |
| **Offline-Beispiel ausführen** | Erstellt zwei simulierte Snapshots und öffnet sie als Vergleich. |
| **Index neu aufbauen** | Liest jeden gespeicherten Snapshot noch einmal und erstellt eine neue Liste. Siehe [Index neu aufbauen](#rebuild-index). |
| **System**, **Hell**, **Dunkel** | Hier wählen Sie die Farben. Siehe [Design](#theme). |
| **Tastenkombinationen** | Zeigt die Liste der Tasten. Siehe [Tastenkombinationen](#keyboard-shortcuts). |
| **Über Modelshot** | Zeigt die Version. **Lizenz der Schrift** öffnet die Lizenz der Buchstaben auf dem Bildschirm. |

**Offline-Beispiel ausführen** braucht kein Konto, keinen Schlüssel und kein Netzwerk und kostet nichts. Die beiden Snapshots haben je 12 Fragen. Der erste enthält nur richtige Antworten, der zweite einige falsche. So sehen Sie, wie eine Verschlechterung aussieht. Die Fragen sind jedes Mal dieselben.

Jedes Beispiel wird in einem eigenen Ordner in `examples` gespeichert, in Ihrem [Datenordner](#data-folder). Zu Ihren gespeicherten Snapshots kommt es nicht hinzu. Um eine seiner Dateien später anzusehen, wählen Sie **Snapshot öffnen…**. Sie können diese Ordner jederzeit löschen.

Das Beispiel bringt eine eigene [Vergleichsbasis](#baseline) mit. Sie verschwindet, wenn Sie zu einer anderen Seite der Seitenleiste gehen oder einen anderen Snapshot öffnen. Wenn Sie selbst eine festgelegt hatten, kommt diese dann zurück.

Solange ein Durchlauf läuft, den Sie gestartet haben, wartet das Menü auf sein Ende. Ein Durchlauf nach Zeitplan sperrt es nicht.

Im Terminal ist jeder Eintrag ein eigener Befehl, etwa `modelshot manual`, `modelshot paths` oder `modelshot --version`.

### Tastenkombinationen

Tasten, mit denen Sie ohne Maus Seiten öffnen, durch Ergebnisse gehen und die Textgröße ändern. Keine Tastenkombination startet einen Durchlauf oder erlaubt, dass etwas gesendet wird.

Um die Liste in der App zu sehen, wählen Sie **Extras** und **Tastenkombinationen**, oder drücken Sie Strg und `/`. Auf einem Mac drücken Sie statt Strg die Befehlstaste.

| Überall | Tasten |
| --- | --- |
| Neuer Snapshot | Strg und N |
| Alles durchsuchen | Strg und F oder Strg und K |
| Snapshots | Strg und 1 |
| Benchmarks | Strg und 2 |
| Zeitplan | Strg und 3 |
| Marktplatz | Strg und 4 |
| Snapshot-Datei öffnen | Strg und O |

| Ergebnisse lesen | Tasten |
| --- | --- |
| Übersicht, Antworten oder der letzte Tab | 1, 2 oder 3 |
| Nächste Antwort | Pfeiltaste nach unten oder J |
| Vorherige Antwort | Pfeiltaste nach oben oder K |
| Sich durch das Antwortraster bewegen | Die vier Pfeiltasten |
| Die markierte Antwort des Rasters öffnen | Eingabetaste |

| Bedienung | Tasten |
| --- | --- |
| Nächstes Bedienelement | Tabulatortaste |
| Vorheriges Bedienelement | Umschalt und Tabulatortaste |
| Das markierte Bedienelement verwenden | Leertaste |
| Eine Seite verschieben | Bild auf, Bild ab, Pos1 oder Ende |
| Text größer, kleiner oder automatisch | Strg und `+`, `-` oder `0` |
| Text größer oder kleiner | Strg und das Mausrad |
| Einstellungen | Strg und `,` |
| Einen Bereich schließen | Esc |
| Die Liste der Tastenkombinationen zeigen | Strg und `/` |

| Hilfe | Tasten |
| --- | --- |
| Hilfe zum gerade verwendeten Bedienelement oder zur Seite | F1 |
| Hilfe zu allem auf dem Bildschirm | Strg und ein Klick darauf |

Ein Rahmen zeigt, auf welchem Bedienelement die Tastatur steht. Wenn Sie Strg einen Moment lang gedrückt halten, erhält alles einen Rahmen, zu dem es eine Erklärung gibt. Siehe [Hilfe neben jeder Option](#help-beside-every-option).

Was Sie sonst noch wissen sollten:

- Die Tasten 1, 2, 3, J und K tun nichts, während Sie in einem Feld tippen. Die Pfeiltasten nach oben und unten bewegen Sie auch dann durch die Liste der Antworten, wenn Sie darin suchen.
- Die Linie zwischen der Liste der Antworten und der Antwort ist ebenfalls ein Bedienelement. Gehen Sie mit der Tabulatortaste dorthin und ändern Sie die Breite der Liste mit den Pfeiltasten nach links und rechts. Sie können die Linie auch ziehen. Ein Doppelklick stellt die erste Breite wieder her.
- Die Tasten der ersten Tabelle und die für **Einstellungen** und für die Liste der Tastenkombinationen warten, solange ein Durchlauf läuft, den Sie gestartet haben. Sie warten auch, solange das Formular **Antwort beurteilen**, ein Dateidialog, die Suche oder ein anderer Bereich offen ist und solange dieses Handbuch die Seite verdeckt.
- Während [des Rundgangs](#the-tour) wechseln Sie mit den Pfeiltasten nach links und rechts den Schritt, und Esc beendet ihn.

Im Terminal gibt es nur die Tasten Strg und C. Sie beenden einen Durchlauf geordnet.

### Index neu aufbauen

Der Index ist eine kleine Datei, mit der sich die Liste der Snapshots schnell öffnet. Beim Neuaufbau wird jede Snapshot-Datei noch einmal gelesen und ein neuer Index erstellt. Kein Snapshot wird dabei geändert.

Bauen Sie ihn neu auf, wenn die Liste nicht zu den Dateien auf dem Datenträger passt:

- Sie haben Dateien im Ordner `snapshots` kopiert, umbenannt, ersetzt oder gelöscht, während die App offen war.
- Ein Befehl in einem Terminal hat einen Snapshot gespeichert, während die App offen war.
- Die Seite „Snapshots“ zeigt **Index nicht verfügbar. Die lokalen Dateien werden direkt gelesen.** Der Index ist beschädigt oder lässt sich nicht öffnen. Die Liste funktioniert trotzdem, aber das Laden kann länger dauern.

Wählen Sie **Extras** und dann **Index neu aufbauen**. Bei vielen oder großen Dateien kann das eine Weile dauern. Am Ende erscheint eine von zwei Meldungen:

- **Snapshot-Dateien noch einmal gelesen und Verlauf neu aufgebaut.** Die Liste ist aktuell.
- **Snapshot-Dateien noch einmal gelesen. Der Index konnte nicht geschrieben werden, deshalb werden sie jedes Mal gelesen.** Die Liste stimmt, aber in den [Datenordner](#data-folder) kann nicht geschrieben werden. Prüfen Sie die Zugriffsrechte dieses Ordners und den freien Platz auf dem Datenträger.

Modelshot liest den Ordner auch bei jedem Start und nach jedem Durchlauf. Sie brauchen das also selten. In der Liste stehen nur Dateien, die direkt in `snapshots` liegen und deren Name auf `.modelshot` endet.

Dabei wird jede Datei geprüft. Eine Datei, die die Prüfung nicht besteht, erscheint als **Ungültiger Snapshot** und bleibt, wo sie ist. Derselbe Snapshot unter zwei Namen zählt einmal. Siehe [Unterbrochene, beschädigte und doppelte Dateien](#interrupted-damaged-and-duplicate-files).

Der Index ist die Datei `history.sqlite3` im Datenordner. Er enthält Dateinamen, Zeiten, Anbieter, Modellnamen, Benchmark-Namen und Scores, aber keine Fragen oder Antworten. Ein beschädigter Index wird nicht gelöscht. Er erhält einen neuen Namen, der mit `history-damaged` beginnt.

Ein Neuaufbau kann keinen Snapshot zurückholen, dessen Datei nicht mehr da ist. Dafür brauchen Sie eine [Sicherungskopie](#back-up-or-move-your-data).

Im Terminal macht `modelshot history --rebuild` dasselbe und gibt die Liste aus.

## Dateien und Datenschutz

### Datenordner

Ein Ordner auf diesem Computer enthält alles, was Modelshot für Sie speichert: Snapshots, Ihre eigenen Benchmarks, Berichte und Einstellungen. Wenn Sie die App entfernen, bleibt dieser Ordner bestehen.

Um zu sehen, wo er ist, öffnen Sie die **Einstellungen** und suchen Sie **Datenordner** unter **Ihre Dateien**. Dort steht der Pfad, und **Pfad kopieren** kopiert ihn. Fügen Sie ihn in die Adresszeile einer Dateiverwaltung oder in ein Terminal ein.

| System | Üblicher Ort |
| --- | --- |
| Windows | `%LOCALAPPDATA%\Modelshot\data` |
| macOS | `~/Library/Application Support/io.github.occarjlg6.Modelshot` |
| Linux | `~/.local/share/modelshot` |

Unter Linux kann die Variable `XDG_DATA_HOME` ihn verlegen. Unter Windows und macOS bleibt der Ordner einer frühen Vorabversion in Gebrauch, wenn Sie einen haben.

| Im Ordner | Was es enthält |
| --- | --- |
| `snapshots` | Ihre Snapshots, jeden in einer eigenen Datei. Eine Datei, die auf `.pending` endet, gehört zu einem laufenden oder zu einem unterbrochenen Durchlauf. |
| `benchmarks` | Die Benchmarks in [Ihrer Bibliothek](#your-library), auch die heruntergeladenen. |
| `exports` | Der vorgeschlagene Ort für Berichte und andere Dateien, die Sie speichern. |
| `examples` | Paare simulierter Snapshots aus dem Rundgang und von **Offline-Beispiel ausführen**. Sie können sie löschen. |
| `recovered` | Dateien unterbrochener Durchläufe, die nach **Offline wiederherstellen** aufbewahrt werden. |
| `marketplace` | Die letzte Liste des [Marktplatzes](#marketplace-page) und Ihre [Anmeldung](#sign-in-to-a-marketplace). Wenn Sie den Ordner löschen, sind Sie auf diesem Computer abgemeldet. |
| `preferences.json` | Was [Als Standard speichern](#save-defaults) für das Formular eines neuen Snapshots aufbewahrt hat. |
| `saved.json` | Ihre [gespeicherten Modelle](#saved-models) und [Einstellungsprofile](#settings-profiles). |
| `interface.json` | Was Sie auf der [Seite „Einstellungen“](#settings-page) gewählt haben, und die Größe des Fensters. |
| `kept-keys.json` | Die Namen der Anbieter, deren Schlüssel sich Ihr System merkt. Ein Schlüssel steht nie darin. |
| `baseline.id` | Welcher Snapshot als [Vergleichsbasis](#baseline) festgelegt ist. |
| `history.sqlite3` | Der [Index](#rebuild-index), eine Liste, die neu erstellt werden kann. |
| `.lock` | Eine leere Datei. Mit ihr wechseln sich die App und das Terminal ab, wenn beide etwas ändern. |

Ordner und Dateien entstehen, wenn sie zum ersten Mal gebraucht werden. Ihr Ordner kann also weniger davon enthalten.

Namen, die mit `preferences-before-reset`, `saved-before-reset`, `interface-damaged` oder `history-damaged` beginnen, gehören zu alten Dateien, die nicht gelesen werden konnten. Modelshot bewahrt sie auf, statt sie zu löschen. Das gilt auch für eine Datei in `benchmarks`, die auf `.damaged` endet. Sie können sie löschen, wenn Sie den Inhalt nicht brauchen.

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

Im Terminal gibt `modelshot paths` aus, wo Ihre Dateien sind, und `modelshot paths --only data` nur diesen Ordner.

### Daten sichern oder verschieben

Ihre Snapshots gibt es nur auf diesem Computer, bis Sie sie kopieren. Eine Kopie des Datenordners ist eine Sicherung von allen, und mit derselben Kopie ziehen Sie auf einen anderen Computer um.

So machen Sie eine Sicherungskopie:

1. Lassen Sie jeden Durchlauf enden und schließen Sie dann die App.
2. Suchen Sie den [Datenordner](#data-folder). **Pfad kopieren** in den **Einstellungen** gibt Ihnen seinen Ort.
3. Kopieren Sie den ganzen Ordner an einen privaten Ort, etwa auf einen Datenträger, den nur Sie verwenden.

Dateien, die Sie in anderen Ordnern gespeichert haben, gehören nicht dazu. Kopieren Sie sie ebenfalls.

Wenn Sie nicht alles brauchen, wählen Sie aus dieser Liste:

| Kopieren Sie | Um das zu behalten |
| --- | --- |
| `snapshots` und `baseline.id` | Ihre Ergebnisse und die festgelegte [Vergleichsbasis](#baseline) |
| `benchmarks` | Ihre eigenen und die heruntergeladenen Fragen |
| `exports` | Berichte und andere Dateien, die Sie dort gespeichert haben |
| `preferences.json` und `saved.json` | Gespeicherte Standardwerte, Modelle und Einstellungsprofile |
| `interface.json` | Textgröße, Design und was Sie sonst in den **Einstellungen** gewählt haben |

`history.sqlite3` und `marketplace` brauchen Sie nie. Modelshot erstellt die erste Datei und die Liste neu, und Sie können sich noch einmal anmelden. Lassen Sie `marketplace` aus einer Kopie weg, die andere öffnen können, denn dieser Ordner enthält bis zu 90 Tage lang Ihre [Anmeldung](#sign-in-to-a-marketplace).

API-Schlüssel stehen nicht im Ordner. Wenn Sie [einen Schlüssel gespeichert](#remember-a-key) haben, liegt er im Passwortspeicher Ihres Systems, und eine Kopie des Ordners enthält ihn nicht. Geben Sie Ihre Schlüssel auf dem anderen Computer noch einmal ein.

So ziehen Sie auf einen anderen Computer um oder stellen eine Sicherungskopie wieder her:

1. Installieren Sie Modelshot dort und starten Sie es einmal, damit es den Datenordner gibt. Schließen Sie es dann.
2. Kopieren Sie Ihre Dateien an dieselben Stellen in diesem Ordner. Ersetzen Sie keine Datei, die Sie noch brauchen.
3. Starten Sie die App. Die Snapshots erscheinen in der Liste. Wenn die App beim Kopieren offen war, wählen Sie **Index neu aufbauen** unter **Extras**.

Derselbe Snapshot unter zwei Namen zählt einmal. Um eine einzelne Datei zu prüfen, geben Sie diesem Befehl ihren Pfad:

```sh
modelshot verify before.modelshot
```

Eine ältere Version von Modelshot kann Dateien einer neueren abweisen. Installieren Sie also dieselbe Version oder eine neuere.

Lassen Sie den Datenordner selbst auf einem Datenträger dieses Computers. Ein Durchlauf mit einem echten Modell muss dort eine Datei sperren, und manche Netzlaufwerke können das nicht. Wenn der Ordner zu einem Cloud-Dienst kopiert wird, werden Ihre Fragen und Antworten dorthin gesendet.

> Eine Sicherungskopie ist nicht verschlüsselt. Wer sie öffnen kann, kann jede Frage und jede Antwort darin lesen.

### Private Informationen

Was auf diesem Computer bleibt, was an andere gesendet wird und was Ihre Dateien verraten können. Modelshot funktioniert ohne Konto und sendet keine Nutzungsdaten.

Nur in diesen Fällen verlässt etwas diesen Computer:

| Wann | Was gesendet wird und an wen |
| --- | --- |
| Ein Durchlauf mit einem Cloud-Anbieter | Die Fragen, Ihr System-Prompt, die Einstellungen und Ihr API-Schlüssel, an diesen Anbieter. OpenRouter wird außerdem gefragt, was eine Antwort gekostet hat. |
| Ein Durchlauf mit einem Server auf diesem Computer | Die Fragen, Ihr System-Prompt und die Einstellungen, an diesen Server. Der Server kann sie weitergeben, und Modelshot kann das nicht sehen. |
| **Modelle laden** oder die Eingabetaste im Feld **API-Schlüssel** | Eine Anfrage nach der Liste der Modelle, an den Anbieter oder Server, den Sie gewählt haben. Ein Cloud-Anbieter erhält auch Ihren Schlüssel. Es wird keine Frage gesendet. |
| Eine KI-Beurteilung, in einem Terminal gestartet | Die Frage, die erwartete Antwort, die Kriterien und die Antwort, an das Beurteilungsmodell, das Sie angeben |
| **Marktplatz** | Eine Anfrage nach der Liste oder nach der Datei und den Nutzerbewertungen des Benchmarks, den Sie wählen, an `api.modelshot.dev` oder an die Liste, die Sie stattdessen verwenden. Sie sieht Ihre Netzwerkadresse. |
| Ein Konto auf dem Marktplatz | Ihre Anmeldung und was Sie veröffentlichen, bewerten, schreiben oder melden, wenn Sie die Schaltfläche zum Senden drücken, an denselben Server |
| Ein Link wie **Schlüssel holen** | Ihr Browser öffnet die Seite. |

Keine Frage geht an einen Cloud-Anbieter, bevor Sie es erlauben. Siehe [Wohin die Prompts gehen](#where-prompts-go), [KI-Beurteilung](#ai-judge) und [Seite „Marktplatz“](#marketplace-page). Ein gespeicherter Bericht lädt nichts aus dem Netzwerk, wenn Sie ihn öffnen.

Die Dateien sind nicht verschlüsselt. Jeder, der sie öffnen kann, kann sie lesen, auch in einer Sicherungskopie.

| Datei | Was sie verraten kann |
| --- | --- |
| Snapshot oder eine Datei, die auf `.pending` endet | Fragen, erwartete Antworten, Antworten, System-Prompt, Einstellungen und gemeldete Kosten |
| Benchmark | Fragen, erwartete Antworten und Erklärungen |
| `saved.json` | Namen Ihrer Modelle, Serveradressen und die System-Prompts Ihrer Profile |
| `preferences.json` und der Index | Dateinamen, Zeiten, Scores, Modellnamen und die Serveradresse |
| Datei mit der Anmeldung in `marketplace` | Ihr GitHub-Name. Wer die Datei hat, kann Ihr Marktplatz-Konto verwenden, bis Sie sich abmelden, höchstens 90 Tage lang. |
| Antwortbogen | Die Fragen und die Antworten, die Sie eingegeben haben |
| Datei, die auf `.private.json` endet | Die erwarteten Antworten eines Antwortbogens |
| Bericht mit allen Inhalten | Fast alles aus dem Snapshot |

Ein Bericht mit **Nur Gesamtwerte** lässt Fragen, Antworten, Namen und Einstellungen weg. Auch kleine Summen können noch etwas verraten. Lesen Sie ihn also, bevor Sie ihn weitergeben. Siehe [Bericht exportieren](#export-a-report).

Ein [API-Schlüssel](#api-key) wird nie in eine Datei von Modelshot geschrieben. Er bleibt im Arbeitsspeicher, bis Sie die App schließen. Wenn Sie das Häkchen setzen, um den [Schlüssel zu speichern](#remember-a-key), bewahrt ihn der Passwortspeicher Ihres Systems auf. Das schützt den Schlüssel, wenn jemand Ihren Datenträger kopiert, aber nicht vor einem anderen Programm, das unter Ihrem Benutzerkonto läuft. Siehe [Schlüssel speichern](#remember-a-key).

Modelshot sucht auch in Ihren Texten und Dateien nach den Schlüsseln, die es kennt:

- Wenn eine Antwort Ihren Schlüssel wiederholt, wird die Antwort verworfen.
- Ein Durchlauf, dessen Fragen oder System-Prompt den Schlüssel enthalten, startet nicht.
- Ein Benchmark, ein gespeichertes Modell, ein Einstellungsprofil oder gespeicherte Standardwerte, die den Schlüssel enthalten, werden abgewiesen.
- Ein Bericht, der einen Schlüssel enthält, wird nicht gespeichert, egal ob Sie den Schlüssel eingegeben haben, Modelshot ihn sich merkt oder eine [Umgebungsvariable](#api-key) ihn enthält.
- Ein Snapshot, der den Schlüssel einer Umgebungsvariablen enthält, wird nicht geöffnet. Nach einem Schlüssel, den Sie eingegeben haben oder den sich Modelshot merkt, wird dort nicht gesucht.

Das findet nur einen vollständigen Schlüssel mit mindestens 8 Zeichen, nicht einen Teil davon oder eine veränderte Form. Geben Sie einen Schlüssel also nie in eine Frage, eine Modell-ID, einen System-Prompt oder einen Befehl ein. Wenn andere einen Schlüssel gesehen haben könnten, widerrufen Sie ihn auf der Website des Anbieters.

Bevor Sie Modelshot von einem Computer entfernen, nehmen Sie bei jedem Anbieter das Häkchen bei **Diesen Schlüssel sicher in … speichern** weg. Sonst bewahrt der Passwortspeicher die [gespeicherten Schlüssel](#remember-a-key) weiter auf.

Eine Prüfsumme in einem Snapshot zeigt, dass die Datei nicht versehentlich geändert wurde. Sie beweist nicht, wer sie geschrieben hat.

Wenn Sie ein Sicherheitsproblem finden, beschreiben Sie es nicht in der öffentlichen Liste der Probleme. Melden Sie es über die [Sicherheitsseite](https://github.com/occarjlg6/modelshot/security).

### Beschädigte Einstellungen

Die Datei mit Ihren gespeicherten Standardwerten kann nicht gelesen werden. Modelshot ist deshalb mit sicheren Offline-Standardeinstellungen gestartet. Ihre Snapshots sind nicht betroffen, und die alte Datei bleibt erhalten.

Über jeder Seite steht dann diese Meldung: **preferences.json konnte nicht gelesen werden. Modelshot wurde mit den Offline-Standardeinstellungen gestartet.** Die übliche Ursache ist eine Änderung von Hand, ein Wert außerhalb seiner Grenzen, ein beschädigter Datenträger oder eine Datei einer neueren Version.

Sie können wie gewohnt arbeiten. Das Formular für einen neuen Snapshot beginnt mit einer Simulation, damit nichts versehentlich gesendet wird. Bis Sie das Problem lösen, zeigt das Formular **Als Standard speichern** nicht an, und Befehle, die die Standardwerte verwenden, etwa `modelshot snapshot`, brechen auf Englisch ab mit **cannot read preferences.json safely.**

So lösen Sie es:

1. Stoppen Sie einen Durchlauf oder einen Zeitplan, wenn einer aktiv ist. Die Schaltfläche wartet darauf.
2. Wählen Sie in der Meldung **Alte Datei behalten und Standard wiederherstellen**.
3. Lesen Sie den Hinweis, der erscheint. Auf **Offline-Standardeinstellungen wiederhergestellt. Bisherige Einstellungen gespeichert unter** folgt der Ort der alten Datei.
4. Füllen Sie das Formular für einen [neuen Snapshot](#new-snapshot) noch einmal aus und wählen Sie **Als Standard speichern**. Die Schaltfläche steht unter **Erweiterte Einstellungen**.

Die alte Datei kommt in einen Ordner, dessen Name mit `preferences-before-reset` beginnt, innerhalb des [Datenordners](#data-folder). Sie können sie mit einem Texteditor öffnen, um Ihre früheren Werte nachzusehen. Auch das Formular kehrt zu seinem ersten Zustand zurück. Stellen Sie einen Snapshot, den Sie gerade vorbereiten, also fertig, bevor Sie die Schaltfläche wählen.

Die Offline-Standardeinstellungen sind:

| Einstellung | Wert |
| --- | --- |
| Anbieter und Modell | Simulation, alle richtig |
| Umfang des Benchmarks | Schnell |
| Versuche pro Frage | 1 |
| Max. Ausgabe-Token | 512 |
| Zusatzaufgaben und Serveradresse | Keine |

Zwei andere Dateien können auf dieselbe Weise beschädigt sein:

- Bei `saved.json` sagt das Formular **Die gespeicherten Modelle und Profile können nicht gelesen werden.** Wählen Sie **Details** und dann **Alte Datei behalten und neu beginnen**. Die alte Datei kommt in einen Ordner, dessen Name mit `saved-before-reset` beginnt, und Ihre Listen gespeicherter Modelle und Profile sind wieder leer. Eine Modell-ID können Sie auch ohne sie eingeben.
- Bei `interface.json` kehrt alles, was Sie in den **Einstellungen** gewählt haben, ohne Meldung zum Standard zurück. Wählen Sie es noch einmal. Die alte Datei bleibt unter einem Namen erhalten, der mit `interface-damaged` beginnt.

Im Terminal macht `modelshot config --reset` dasselbe für die Standardwerte und `modelshot saved reset` für die gespeicherten Modelle und Profile. Wenn die App offen ist, starten Sie sie danach neu.

## Befehlszeile

### Grundlagen der Befehlszeile

Der Befehl modelshot erledigt die Arbeit der App in einem Terminal. Er eignet sich für Skripte und für Computer ohne Bildschirm und verwendet dieselben gespeicherten Dateien.

Der Befehl gehört zum selben Paket wie die App. Geben Sie in diesem Ordner statt `modelshot` unter Linux und macOS `./modelshot` ein, in PowerShell `.\modelshot.exe`. Aus dem Quellcode führen Sie `cargo fetch --locked` und dann `cargo install --path crates/modelshot-cli --frozen` aus.

Geben Sie für den Anfang diese Befehle ein. Sie brauchen keinen Schlüssel und senden nichts:

```sh
modelshot demo
modelshot snapshot --model mock:perfect --seed 42
modelshot history
```

| Befehl | Was er macht |
| --- | --- |
| `init`, `config`, `paths` | [Den Datenordner und Ihre Standardwerte einrichten](#setup-commands) |
| `demo` | Speichert ein simuliertes Paar von Snapshots und vergleicht sie |
| `manual` | Zeigt dieses Handbuch |
| `snapshot`, `recheck`, `watch` | [Befehle zum Aufnehmen und Wiederholen](#capture-and-repeat-commands) |
| `prepare`, `import` | [Befehle für den manuellen Import](#manual-answer-commands) |
| `inspect`, `compare`, `find`, `verify` | [Befehle zum Lesen](#reading-commands) |
| `regrade`, `review`, `judge` | [Befehle zum Bewerten und Beurteilen](#grading-and-review-commands) |
| `export`, `history`, `baseline`, `trend`, `recover` | [Befehle für Export und Verlauf](#export-and-history-commands) |
| `benchmark` | [Befehle für Benchmarks](#benchmark-commands) |
| `marketplace` | [Befehle für den Marktplatz](#marketplace-commands) |
| `key`, `models`, `saved` | [Befehle für Schlüssel und Modelle](#key-and-model-commands) |
| `calibrate`, `power`, `sandbox` | [Befehle für die Studienplanung](#study-design-commands) |

`modelshot help` und `modelshot --help` listen alle Befehle in Gruppen auf, dazu die Variablen und die Exit-Codes von unten. `modelshot snapshot --help` erklärt die Optionen eines einzelnen, und `modelshot --version` zeigt die Version.

In diesem Kapitel steht ein Wort in Großbuchstaben für einen Wert, den Sie eingeben. Ein `\` am Ende einer Zeile heißt, dass der Befehl in der nächsten Zeile weitergeht. In PowerShell lassen Sie es weg und schreiben den ganzen Befehl in eine Zeile.

**Die App und das Terminal**

Was Sie im Fenster tun können, können Sie auch hier tun. Die meisten Abschnitte dieses Handbuchs haben eine Zeile, die mit „Im Terminal“ beginnt und den Befehl nennt. Snapshots, Benchmarks, Standardwerte, gespeicherte Modelle, Einstellungsprofile, gemerkte Schlüssel und die festgelegte Vergleichsbasis sind gemeinsam. Eine Änderung an einer Stelle erscheint also auch an der anderen.

**Erlaubnis und Schlüssel**

- Ein Durchlauf startet, sobald Sie die Eingabetaste drücken. Kein Befehl fragt noch einmal nach, deshalb funktionieren alle in einem Skript.
- Ein Cloud-Anbieter wird nur mit `--allow-remote` verwendet. Ein Server auf diesem Computer braucht diese Option nicht.
- Geben Sie keinen Schlüssel in einen Befehl ein, denn Terminals führen eine Liste Ihrer Eingaben. Wenn Sie es doch tun, wird der Befehl abgewiesen oder findet nichts, und er wiederholt den Schlüssel nicht. Erstellen Sie dann beim Anbieter einen neuen. Nur ein Name für `--out` wird nicht geprüft. Ein Schlüssel kommt aus einer Umgebungsvariablen oder von denen, die Sie [gespeichert](#key-and-model-commands) haben.

**Dateien**

- Ein Ergebnis ersetzt nie eine Datei. Bei einem Namen, den es schon gibt, lesen Sie **already exists. Choose a new filename to preserve the original**.
- Den Ordner für ein Ergebnis muss es schon geben. Nur `demo` erstellt seinen Ordner selbst.
- Ein Name mit der Endung einer anderen Art von Datei wird abgewiesen, etwa `answers.csv` für einen Snapshot oder `quiz.modelshot` für einen Bogen. Die Endung `.json` funktioniert für alle außer für eine Kopie von `benchmark export` und das PDF von `manual`. Ein Name ohne Endung bleibt, wie er ist, oder erhält die übliche, wo dieses Kapitel es sagt.
- `export` und `benchmark export` nehmen auch einen Ordner an und wählen den Namen selbst. Jeder andere Befehl, der einen Snapshot, einen Bogen oder einen Benchmark speichert, meldet mit **is a folder**, dass es ein Ordner ist, und zeigt einen vollständigen Namen.
- Ohne `--out` kommt ein neuer Snapshot in Ihren Ordner `snapshots`. Wenn die Datei am Ende des Durchlaufs nicht geschrieben werden kann, zum Beispiel, weil eine andere ihren Namen erhalten hat, bleiben die Antworten in einer Datei daneben, die auf `.pending` endet, und die Meldung nennt den Befehl, der sie speichert. Wenn auch diese Datei nicht mehr da ist, kommt der Snapshot in Ihren Ordner `snapshots`, und die Meldung nennt den Ort.

**Ausgabe und Exit-Codes**

Ergebnisse gehen an die Standardausgabe, also den Text, den ein Skript mit `>` in einer Datei speichern kann. Der Grund eines Fehlers und der Fortschritt eines echten Durchlaufs gehen an die Standardfehlerausgabe, die auf dem Bildschirm bleibt.

| Exit-Code | Bedeutung |
| --- | --- |
| 0 | Der Befehl hat seine Arbeit getan. Dazu gehört auch ein Durchlauf, bei dem einige Antworten fehlen, solange eine vollständig eingetroffen ist. |
| 1 | Der Befehl ist fehlgeschlagen, oder eine Prüfung, die Sie verlangt haben, wurde nicht bestanden. Der Grund beginnt mit `modelshot:`. |
| 2 | Der Befehl wurde nicht verstanden, zum Beispiel wegen einer falschen Option. Der Grund beginnt mit `error:` oder mit `modelshot:`, wenn Sie möglicherweise einen Schlüssel eingegeben haben. |
| 130 | Sie haben einen Durchlauf mit Strg und C gestoppt, oder das Programm, das seine Ausgabe gelesen hat, wurde geschlossen. |

Der Code 1 heißt nicht immer, dass nichts gespeichert wurde. Wenn keine Antwort eines echten Modells vollständig eingetroffen ist oder ein Beurteilungsmodell kein brauchbares Urteil geliefert hat, wird das Ergebnis zuerst gespeichert und seine Datei genannt.

**Einen Durchlauf stoppen**

Strg und C beenden einen Durchlauf nach der laufenden Anfrage und speichern die Antworten, die eingetroffen sind. Drücken Sie die Tasten ein zweites Mal, um sofort zu beenden. Die letzte Zeile sagt dann, was übrig ist:

- **The answers so far are kept.** Die bisherigen Antworten bleiben erhalten. Der Befehl dahinter, `modelshot recover` mit einer Datei, speichert sie.
- **No answer had arrived.** Es war keine Antwort eingetroffen. Sie können die Datei löschen, die genannt wird. Die letzte Anfrage kann trotzdem Geld gekostet haben.
- **Nothing was saved.** Es wurde nichts gespeichert. Ein Beurteilungsmodell wurde befragt, und diese Anfrage kann trotzdem Geld gekostet haben.
- **The snapshot is saved in** und eine Datei: Der Snapshot ist dort gespeichert. Der Durchlauf war schon vorbei.

Wenn Sie die Ausgabe an ein anderes Programm weitergeben, etwa `head`, und dieses Programm sich schließt, endet der Durchlauf wie nach dem ersten Strg und C. Unter Windows bemerkt ein Durchlauf das nur vor seiner ersten Anfrage.

Damit ein langes `watch` weiterläuft, nachdem Sie das Terminal geschlossen haben, starten Sie es unter Linux und macOS mit `nohup`. Unter Linux stoppt der Befehl `kill` mit der Nummer des Prozesses es dann und speichert. Unter macOS endet es sofort, und `modelshot recover` speichert die Antworten.

**Variablen für die Ordner**

| Variable | Was sie ändert |
| --- | --- |
| `MODELSHOT_HOME` | Den [Datenordner](#data-folder). Sie braucht einen vollständigen Pfad. Ohne sie wird der übliche Ordner Ihres Systems verwendet. |
| `MODELSHOT_MARKETPLACE` | Den Ort des [Marktplatzes](#marketplace-page), eine `https`-Adresse oder einen Ordner. Ohne sie verwendet Modelshot seinen eigenen unter `https://api.modelshot.dev/v1/`. |

Auch die App liest beide Variablen. Setzen Sie sie, bevor Sie sie starten. Dieser Befehl zum Beispiel erstellt unter Linux und macOS einen zweiten Datenordner, getrennt von Ihrem eigenen:

```sh
MODELSHOT_HOME="$HOME/trial" modelshot init
```

### Snapshot angeben

Jeder Befehl, der einen Snapshot liest, versteht dieselben Angaben. Sie können eine Datei nennen, die ersten Zeichen seiner ID, den neuesten Snapshot oder die festgelegte Vergleichsbasis.

| Was Sie eingeben | Welcher Snapshot |
| --- | --- |
| `before.modelshot` | Diese Datei, wo immer sie ist |
| `63152ef1` | Der in Ihrem Ordner `snapshots`, dessen ID so beginnt. Vier Zeichen genügen, wenn keine andere ID mit ihnen beginnt. |
| `latest` | Der neueste in Ihrem Ordner `snapshots` |
| `baseline` | Der, den Sie als [Vergleichsbasis](#baseline) festgelegt haben |

`modelshot history` zeigt die ID jedes Snapshots. Schreiben Sie `./` vor eine Datei, deren Name mit einem Bindestrich beginnt. Eine Datei mit einem dieser Namen in dem Ordner, in dem Ihr Terminal ist, hat Vorrang vor einem gespeicherten Snapshot. In diesem Kapitel und in der Hilfe steht `SNAPSHOT` für jede dieser Angaben.

```sh
modelshot baseline latest
modelshot compare baseline latest
```

`modelshot baseline SNAPSHOT` legt einen Snapshot aus Ihrem Ordner `snapshots` als Vergleichsbasis fest, wie es in der App das Lesezeichen neben jedem Snapshot macht. Kopieren Sie eine Datei von einem anderen Ort zuerst dorthin. Ohne Angabe zeigt der Befehl die festgelegte Vergleichsbasis, und `--clear` entfernt sie.

### Befehle zum Einrichten

Damit bereiten Sie den Datenordner vor, wählen die Standardwerte neuer Snapshots und lesen dieses Handbuch. Diese Befehle brauchen keinen Schlüssel und senden nichts.

`init` erstellt den [Datenordner](#data-folder) und zeigt, wo er ist. Jeder andere Befehl erstellt ihn auch, wenn er ihn braucht. `paths` zeigt nur, wo Ihre Dateien sind. Für ein Skript gibt `modelshot paths --only snapshots` einen Pfad aus und sonst nichts. Die anderen Namen sind `data`, `preferences`, `index`, `benchmarks`, `saved` und `exports`.

`config` zeigt Ihre Standardwerte. Mit einer Option ändert es sie, auch für die App:

```sh
modelshot config --provider ollama --model llama3.2
modelshot config --preset standard --writing true
```

| Option von `config` | Zu Beginn | Was sie macht |
| --- | --- | --- |
| `--provider NAME` | `mock` | [Anbieter](#provider). Geben Sie auch `--model` an, wenn er sich ändert. |
| `--model NAME` | `perfect` | [Modell-ID](#model-identifier) |
| `--saved-model NAME` | Keins | Ein Modell, das Sie [gespeichert](#saved-models) haben, statt der beiden Optionen darüber. Sein Kurzname funktioniert nur hier und nicht hinter `--model`. |
| `--endpoint URL` | `usual` | [Serveradresse](#server-address) von Ollama oder einem anderen Server auf diesem Computer. `usual` kehrt zur üblichen zurück. |
| `--preset NAME` | `quick` | [Umfang des Benchmarks](#benchmark-size): `quick`, `standard` oder `thorough` |
| `--repeats N` | 1 | [Versuche pro Frage](#attempts-per-task), 1 bis 10 |
| `--max-output-tokens N` | 512 | [Max. Ausgabe-Token](#output-token-cap), 1 bis 32768 |
| `--code`, `--writing`, `--repository` | `false` | Ob neue Snapshots diese [Zusatzaufgaben](#extra-tasks) haben. Schreiben Sie `true` oder `false` hinter die Option. |
| `--reset` | Aus | Legt die alte Datei beiseite und stellt die Offline-Standardeinstellungen wieder her. Verwenden Sie die Option allein. |

`mock` ist der Name der [Simulation](#simulated-responses).

| Option von `demo` | Standard | Was sie macht |
| --- | --- | --- |
| `--out FOLDER` | Neuer Ordner unter `modelshot-runs` | Der Ordner für das Paar, den es noch nicht geben darf. Das Paar kommt nicht zu Ihren gespeicherten Snapshots hinzu. Der übliche Ort liegt in dem Ordner, in dem Ihr Terminal ist. |
| `--seed N` | 42 | Welche Fragen verwendet werden |
| `--legacy` | Aus | Erstellt das Beispiel der ersten Version mit drei Fragen |

`manual` allein listet die Abschnitte dieses Handbuchs auf Englisch auf. `modelshot manual seed` gibt einen Abschnitt aus, und nach anderen Wörtern wird gesucht.

| Option von `manual` | Was sie macht |
| --- | --- |
| `--search` | Listet die Abschnitte mit diesen Wörtern auf, auch wenn einer genau so heißt |
| `--all` | Gibt das ganze Handbuch aus |
| `--out FILE` | Speichert das ganze Handbuch als PDF-Datei. Der Name muss auf `.pdf` enden. |

### Befehle zum Aufnehmen und Wiederholen

Der Befehl snapshot stellt die Fragen eines Benchmarks und speichert die Antworten. Der Befehl recheck wiederholt einen gespeicherten Snapshot einmal, und der Befehl watch wiederholt ihn in einem festen Zeitabstand.

```sh
modelshot snapshot --model mock:perfect --seed 42
modelshot recheck latest --model mock:regressed
modelshot watch latest --every 1s --runs 2
```

Das sind Simulationen. Fügen Sie vor einem echten Durchlauf `--dry-run` hinzu. Die Option zeigt, wen der Durchlauf befragen würde, die Einstellungen, die höchste Zahl der Anfragen und ob es einen Schlüssel gibt. Sie sendet nichts. Mit dem Namen Ihres Modells:

```sh
modelshot snapshot --provider openai --model MODEL_ID --dry-run
```

> Bei einem Cloud-Anbieter sendet `--allow-remote` statt `--dry-run` die Fragen und kann Geld kosten.

**Fragen für einen Snapshot**

Ihre Standardwerte sind die, die `modelshot config` zeigt. Eine wiederholte Frage (Replay) kommt bei jeder erneuten Befragung unverändert wieder, und eine neue (Fresh) wird durch eine andere derselben Art ersetzt.

| Option | Standard | Was sie macht |
| --- | --- | --- |
| `--preset NAME` | Ihr eigener | [Umfang](#benchmark-size): `quick`, `standard` oder `thorough` |
| `--seed N` | Aus der Uhrzeit | [Seed](#seed), eine ganze Zahl, die die Fragen auswählt |
| `--repeats N` | Ihr eigener | [Versuche](#attempts-per-task) für jede Frage, 1 bis 10 |
| `--difficulty N` | Gemischt | [Stufe](#difficulty) 1, 2 oder 3 für alle Fragen |
| `--code` | Ihr eigener | Fügt zwei [Rust-Programme](#extra-tasks) hinzu, die das Modell schreiben soll, ein wiederholtes und ein neues. `--no-code` lässt sie weg, wenn Ihre Standardwerte sie hinzufügen. |
| `--writing` | Ihr eigener | Fügt zwei [Freitextfragen](#extra-tasks) hinzu, deren Antworten eine Person oder ein Beurteilungsmodell bewerten muss. Das Gegenteil ist `--no-writing`. |
| `--repository` | Ihr eigener | Fügt zwei [Reparaturen in mehreren Dateien](#extra-tasks) hinzu. Das Gegenteil ist `--no-repository`. |
| `--pack NAME` | Keiner | Verwendet statt der mitgelieferten Fragen einen [Benchmark](#benchmark-commands) aus Ihrer Bibliothek, eine Datei oder `example`. Von den Optionen darüber passen nur `--seed` und `--repeats` dazu. `--benchmark` ist dieselbe Option. |

**Modell, für alle drei Befehle**

`recheck` und `watch` übernehmen die Werte des Snapshots, den Sie angeben, statt Ihrer Standardwerte. Wenn Sie den Anbieter ändern, geben Sie auch `--model` an. Die Einstellungen und Grenzen gehen auf den neuen Anbieter über. Der System-Prompt, der Betrag von `--stop-at` und eine Einstellung, die der neue Anbieter nicht kennt, bleiben zurück, und das Programm nennt sie.

| Option | Standard | Was sie macht |
| --- | --- | --- |
| `--provider NAME` | Ihr eigener | `mock`, `ollama`, `compatible`, `openai`, `openrouter`, `anthropic` oder `gemini` |
| `--model NAME` | Ihr eigener | [Modell-ID](#model-identifier). Eine Simulation ist `mock:perfect`, `mock:regressed` oder `mock:flaky`. |
| `--saved-model NAME` | Keins | Ein Modell, das Sie [gespeichert](#saved-models) haben, statt der beiden Optionen darüber. Sein Kurzname funktioniert nur hier und nicht hinter `--model`. |
| `--endpoint URL` | Ihr eigener | [Serveradresse](#server-address) für `ollama` und `compatible`. Bei einer erneuten Befragung müssen Sie eine Adresse noch einmal angeben, die weder die übliche noch Ihr Standardwert ist. |
| `--saved-profile NAME` | Keins | Übernimmt die Einstellungen eines [Profils](#settings-profiles). Eine Option, die Sie eingeben, hat Vorrang. |
| `--default-settings` | Aus | Nimmt die üblichen Einstellungen statt der des Snapshots oder Ihrer Standardwerte. Der System-Prompt und der Betrag von `--stop-at` bleiben. |
| `--system TEXT` | Keiner | [System-Prompt](#system-prompt). Bei einem leeren Text wird keiner gesendet. |
| `--system-file FILE` | Keine | Dasselbe aus einer Textdatei, bis zu 16 KiB |
| `--temperature N` | Wird nicht gesendet | [Temperatur](#temperature), 0 bis 2, oder 0 bis 1 für `anthropic` |
| `--top-p N` | Wird nicht gesendet | [Top-p](#top-p), 0 bis 1 |
| `--reasoning-effort WORD` | Wird nicht gesendet | [Denkaufwand](#reasoning-effort): `minimal`, `low`, `medium`, `high` oder `xhigh`. Nur für `openai`, `openrouter` und `compatible`. |
| `--max-output-tokens N` | Ihr eigener | [Max. Ausgabe-Token](#output-token-cap), 1 bis 32768 |
| `--timeout-seconds N` | 90 | [Zeitlimit](#timeout) für jede Anfrage, 1 bis 900 Sekunden |
| `--retries N` | 0 | [Neuversuche](#retries) nach einer fehlgeschlagenen Anfrage, 0 bis 3 |
| `--max-requests N` | Keine Grenze | [Max. Anfragen](#max-requests) für jeden Snapshot, mit Neuversuchen |
| `--stop-at USD` | Keiner | [Stopp ab gemeldeten Kosten (USD)](#stop-after-reported-usd), nur für `openrouter`. Bei `watch` zählen alle Durchläufe zusammen. |
| `--budget USD` | Keins | Wird immer abgewiesen, weil kein Anbieter eine feste Grenze garantiert. Es wird nichts gesendet. |
| `--allow-remote` | Aus | Erlaubt einen Cloud-Anbieter |
| `--key-from WHERE` | `auto` | [Welcher Schlüssel verwendet wird](#key-and-model-commands): `auto`, `env`, `saved`, `ask` oder `stdin`. Nur für einen Cloud-Anbieter. |

Eine Simulation nimmt keine der Optionen von `--endpoint` bis `--stop-at` an, außer `--default-settings`.

**Nur für recheck und watch**

| Option | Standard | Was sie macht |
| --- | --- | --- |
| `--keep-system-prompt` | Aus | Sendet den System-Prompt des Snapshots auch an einen anderen Anbieter |
| `--unset NAME` | Keiner | Verzichtet auf eine Einstellung des Snapshots: `system`, `temperature`, `top-p`, `reasoning-effort`, `max-output-tokens`, `max-requests` oder `stop-at`. Wiederholen Sie die Option für mehrere. Sie hat auch Vorrang vor einem Profil und kann nicht neben der Option stehen, die dasselbe festlegt. |
| `--fresh-seed N` | Aus der Uhrzeit | Seed der neuen Fragen, für `recheck`. Wenn er frühere Fragen wiederholt, wird ein anderer verwendet und angezeigt. |
| `--every TIME` | Pflichtangabe | [Zeitabstand](#interval), in dem `watch` wiederholt: eine ganze Zahl mit `s`, `m`, `h`, `d` oder `w`, etwa `30m`. Von `1s` bis `365d`. |
| `--runs N` | Keine Grenze | [Anzahl der Durchläufe](#number-of-runs) von `watch`. Bei einem Cloud-Anbieter müssen Sie sie angeben. |
| `--start-now` | Aus | Startet den ersten Durchlauf von `watch` sofort und nicht erst nach dem ersten Zeitabstand |

**Ausführen und speichern**

| Option | Standard | Was sie macht |
| --- | --- | --- |
| `--dry-run` | Aus | Zeigt den Plan und endet dann |
| `--show-questions` | Aus | Gibt zusammen mit `--dry-run` den System-Prompt und jede Frage so aus, wie das Modell sie erhalten würde. Bei `watch` sind das die wiederholten Fragen, weil die neuen erst beim Start jedes Durchlaufs ausgewählt werden. |
| `--execute-code` | Aus | [Führt eingereichte Rust-Programme](#code-execution) in einem geschlossenen Container aus |
| `--out FILE` | Ordner `snapshots` | Wohin gespeichert wird. Nicht für `watch`, das immer diesen Ordner verwendet. |

`recheck` gibt nach dem Speichern auch einen Vergleich aus, außer wenn nur einer der beiden Snapshots eine Simulation ist. `watch` gibt nach jedem Durchlauf eine Zeile mit dem Vergleich aus.

`watch` arbeitet, solange sein Terminal offen ist. Einen Durchlauf, der starten würde, während der vorige noch beschäftigt ist, überspringt es. Es endet nach dem letzten Durchlauf, wenn der Betrag von `--stop-at` erreicht ist oder wenn ein Durchlauf fehlschlägt oder vorzeitig stoppt.

### Befehle für den manuellen Import

Verwenden Sie diese Befehle, wenn Sie ein Modell nur über seine eigene Seite oder sein eigenes Programm erreichen. Einer schreibt einen Bogen mit Fragen, und der andere liest die Antworten, die Sie dort eintragen.

1. Schreiben Sie den Antwortbogen. Eine zweite Datei, `sheet.json.private.json`, enthält die erwarteten Antworten. Lassen Sie beide zusammen und zeigen Sie dem Modell die zweite nicht.
2. Stellen Sie jeden `prompt` in einer neuen Unterhaltung und schreiben Sie die Antwort in das zugehörige `answer`, zwischen Anführungszeichen. Schreiben Sie darin einen Zeilenumbruch als `\n`, ein Anführungszeichen als `\"` und einen umgekehrten Schrägstrich als `\\`. Lassen Sie `null` stehen, wo Sie keine Antwort haben.
3. Importieren Sie den Antwortbogen.

```sh
modelshot prepare --seed 42 --out sheet.json
modelshot import sheet.json --model "my chat" --subject consumer
```

`prepare` nimmt die Optionen von [snapshot](#capture-and-repeat-commands) für die Fragen an, etwa `--preset`, `--writing` und `--pack`, und diese:

| Option | Standard | Was sie macht |
| --- | --- | --- |
| `--out FILE` | Pflichtangabe | Name des neuen Antwortbogens |
| `--baseline SNAPSHOT` | Keiner | Wiederholt die Fragen eines Snapshots und fügt neue hinzu |

Mit `--baseline` wählt die Option `--seed` nur die neuen Fragen aus. Die anderen Optionen für die Fragen werden abgewiesen.

| Option von `import` | Standard | Was sie macht |
| --- | --- | --- |
| `--model NAME` | Pflichtangabe | Der Name, der für das Modell gespeichert wird. `--saved-model NAME` nimmt ihn von einem gespeicherten. |
| `--subject NAME` | `unknown` | Woher die Antworten stammen: `consumer` für eine Chat-App, `local` für ein Modell auf Ihrem Computer, `agent` für ein Programm, das in mehreren Schritten arbeitet, `api` für eine direkte Verbindung oder `unknown`. Es ist eine Notiz und ändert die Bewertung nicht. |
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

Eine Antwort darf höchstens 32 KiB haben. Eine Antwort, bei der `null` stehen bleibt, wird zu **Fehlt** und nicht zu einer falschen Antwort. Ändern Sie die Reihenfolge der Einträge nicht. Ein Antwortbogen, der mit `--baseline` entstanden ist, wird als erneute Befragung importiert. Sie können ihn also mit diesem Snapshot vergleichen, außer wenn jener eine Simulation ist. Die App macht dasselbe unter [Manueller Import](#manual-import).

Keiner der beiden Befehle sendet etwas. Was Sie auf der Seite eines Modells eingeben, geht an dessen Anbieter.

### Befehle zum Lesen

Diese Befehle zeigen, was ein Snapshot enthält, prüfen, ob seine Datei unversehrt ist, und vergleichen zwei Snapshots. Sie senden nichts und ändern nichts.

- `inspect` zeigt die Einstellungen, die Scores und jede Frage mit ihrer Antwort und Bewertung.
- `compare` sagt, was sich zwischen zwei Snapshots geändert hat und wie sicher das ist. Der ältere steht zuerst. Der Befehl zeigt die Antworten, die sich geändert haben, und `--details` zeigt den Rest.
- `find` sucht nach Wörtern in den Fragen und Antworten.
- `verify` prüft die Prüfsumme, die Fragen und die automatischen Scores.

```sh
modelshot inspect latest --list
modelshot inspect latest --task replay-001 --text
modelshot compare baseline latest --only changed
modelshot find latest "train" --limit 5
modelshot verify latest
```

| Option von `inspect` und `compare` | Was sie macht |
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

`deterministic` heißt die automatischen Regeln, `ai` ein Beurteilungsmodell und `human` eine Person. Siehe [Wie Antworten bewertet werden](#how-answers-are-graded). Eine Antwort ohne eine solche Bewertung zählt dann als nicht bewertet.

Wenn die Fragen Ihres eigenen Benchmarks wechseln, hat jede eine wiederholte und eine neue Variante. Ihre Nummer steht dann für beide. Das Programm bittet Sie deshalb, eine davon anzugeben, etwa `replay-001` oder `fresh-001`.

| Option von `compare` | Standard | Was sie macht |
| --- | --- | --- |
| `--details` | Aus | Zeigt alles: die Scores und [Tests](#changes-by-task-group) jeder Kategorie, wie jeder Durchlauf verlief, die Einstellungen, die sich unterscheiden, und die Antworten, die gleich geblieben sind |
| `--diff` | Aus | Zeigt Zeile für Zeile, wie sich die beiden Antworten auf eine Frage unterscheiden |
| `--fresh` | Aus | Zeigt auch die Antworten des neueren Snapshots auf die neuen Fragen. Zu ihnen gibt es keine frühere Antwort. |
| `--threshold N` | 0.05 | Die kleinste Änderung, die für Sie wichtig wäre, 0 bis 1. Der Wert 0.05 entspricht 5 Prozentpunkten. |
| `--fail-on-regression` | Aus | Endet mit dem Exit-Code 1, wenn der Score irgendeiner wiederholten Frage gesunken ist oder wenn keine verglichen werden kann |

`--fail-on-regression` ist für Skripte. Die Option reagiert schon auf eine einzige verlorene Antwort, und die kann allein durch Zufall entstehen. Das ist kein Beweis, dass sich das Modell geändert hat. Siehe [Wie sicher ein Vergleich ist](#how-sure-a-comparison-is). Ein schlechtes Ergebnis ohne diese Option endet weiterhin mit 0.

`find` zeigt die Antworten, die alle Wörter enthalten, in Groß- oder Kleinbuchstaben und mit oder ohne Akzente. Es sucht auch in der Frage und ihrem Namen, und ein Teil eines längeren Worts genügt. Mit `--baseline SNAPSHOT` sucht es auch in den Antworten eines früheren Snapshots, und `--limit N` ändert, wie viele es zeigt. Üblich sind 50.

`verify` nimmt einen oder mehrere Snapshots an. Es gibt für jeden eine Zeile mit **Verified** aus oder sagt, was nicht stimmt. Wer die Datei geschrieben hat, kann es nicht feststellen.

`inspect` und `compare` lesen auch die Beispiele der ersten Version, also die Dateien von `modelshot demo --legacy`. Lassen Sie bei diesen alle Optionen weg, außer `--failures` und bei `compare` auch `--fail-on-regression`.

Wenn Sie **incompatible runs** lesen, siehe [Zwei Snapshots lassen sich nicht vergleichen](#two-snapshots-cannot-be-compared).

### Befehle zum Bewerten und Beurteilen

Diese Befehle fügen eine Bewertung hinzu oder wiederholen sie, ohne den Snapshot zu ändern, den Sie angeben. Das Ergebnis ist eine neue Datei. Die frühere Bewertung können Sie deshalb immer wieder lesen.

- `regrade` wendet die automatischen Regeln noch einmal auf die gespeicherten Antworten an. Es speichert eine neue Datei, wenn sich eine Bewertung geändert hat, oder mit `--out` in jedem Fall. Siehe [Offline neu bewerten](#regrade-offline).
- `review` fügt die Beurteilung einer Person hinzu. Siehe [Antwort beurteilen](#review-an-answer).
- `judge` sendet eine Freitextantwort zur Beurteilung an ein zweites Modell. Siehe [KI-Beurteilung](#ai-judge).

`review` arbeitet in drei Schritten. Es listet die Antworten auf, die auf eine Person warten, zeigt eine davon mit ihren Kriterien und speichert Ihre Urteile:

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

Ein Urteil besteht aus `pass` (erfüllt) oder `fail` (nicht erfüllt), einem Doppelpunkt und dem Grund, der bis zu 2048 Byte haben kann, etwa 2.000 Buchstaben. Eine Freitextantwort braucht eines für jedes Kriterium, in derselben Reihenfolge. Jede andere Antwort braucht insgesamt ein Urteil, das Vorrang vor der automatischen Bewertung hat. Die Antwort muss vollständig sein.

| Option | Standard | Was sie macht |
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

`judge` nimmt nur eine vollständige Freitextantwort an. Es versteht auch die [Optionen für das Modell](#capture-and-repeat-commands), von `--provider` bis `--key-from`. Geben Sie das Beurteilungsmodell mit `--provider` und `--model` an oder mit `--saved-model`. Eine Simulation kann nicht beurteilen. Ein Cloud-Anbieter braucht `--allow-remote` und seinen Schlüssel. Mit `--dry-run` zeigt der Befehl, was gesendet würde und was noch fehlt, und sendet nichts.

> Ein Beurteilungsmodell erhält die Frage, die Bewertungsregeln, die erwartete Antwort und die Antwort. Jede Anfrage an einen Cloud-Anbieter kann Geld kosten.

Wenn die Antwort des Beurteilungsmodells kein brauchbares Urteil ist, behält der neue Snapshot diese Antwort und die frühere Bewertung, und der Befehl endet mit dem Exit-Code 1.

### Befehle für Export und Verlauf

Damit schreiben Sie einen Bericht, den andere ohne Modelshot lesen können, listen Ihre gespeicherten Snapshots auf und speichern die Antworten eines unterbrochenen Durchlaufs.

```sh
modelshot history --last 5
modelshot trend
modelshot export latest --baseline baseline --out report.html
```

| Option von `export` | Standard | Was sie macht |
| --- | --- | --- |
| `--baseline SNAPSHOT` | Keiner | Fügt einen Vergleich mit diesem früheren Snapshot hinzu |
| `--format NAME` | Aus dem Namen der Datei, sonst `html` | `html` zum Lesen in einem Browser, `json` für andere Programme |
| `--redact` | Aus | Lässt Fragen, Antworten, Namen und Einstellungen weg |
| `--with-history` | Aus | Fügt die Scores früherer vergleichbarer Snapshots aus Ihrer Liste hinzu. Nicht zusammen mit `--redact` oder `--method`. |
| `--method NAME` | Neueste gültige Bewertung | Verwendet nur Bewertungen der Art `deterministic`, `ai` oder `human`. Bei `ai` und `human` lässt der Bericht die Antworten weg, die keine solche Bewertung haben. |
| `--out FILE` | Siehe unten | Der neue Bericht oder ein Ordner dafür. Ein Name ohne `.html` oder `.json` erhält die Endung. |

Ohne `--out` kommt der Bericht eines Snapshots, den Sie mit seiner Datei angegeben haben, neben diese Datei. Jeder andere kommt in den Ordner `exports` Ihres Datenordners.

> Ein Bericht mit allen Inhalten enthält alle Fragen und Antworten. Lesen Sie [Private Informationen](#private-information), bevor Sie einen weitergeben.

`--with-history` braucht mindestens zwei vollständige Durchläufe mit demselben Modell und denselben Fragen in Ihrem Ordner `snapshots`, diesen eingeschlossen. Sonst wird der Bericht ohne das Diagramm des Verlaufs gespeichert, und eine Meldung sagt das.

| Option von `history` | Standard | Was sie macht |
| --- | --- | --- |
| `--search WORDS` | Alle | Listet die Snapshots auf, deren Modell, Anbieter, Benchmark, Art und Datum alle diese Wörter enthalten |
| `--model NAME` | Alle Modelle | Listet ein Modell auf. Schreiben Sie den genauen Namen. |
| `--since TIME` | Alle | Listet auf, was seitdem gespeichert wurde: ein Alter wie `7d` oder ein Datum wie `2026-12-01` |
| `--last N` | Alle | Listet nur die neuesten auf, und zwar so viele |
| `--json` | Aus | Gibt die Liste für andere Programme aus, mit der ganzen ID und dem Pfad jedes Snapshots |
| `--threshold N` | 0.05 | Wie weit sich der Score für wiederholte Fragen bewegen muss, damit es als Änderung gilt, 0 bis 1 |
| `--rebuild` | Aus | [Baut den Index](#rebuild-index) zuerst neu auf |

Die Liste zeigt die Snapshots in Ihrem Ordner `snapshots`, die ältesten zuerst. Jeder hat eine Zeile mit dem Anfang seiner ID, der Zeit, den Scores und dem Modell. `inspect` und `--json` zeigen den Pfad einer Datei. Ein Snapshot, den Sie mit `--out` an einem anderen Ort gespeichert haben, fehlt dort. Dateien, die nicht gelesen werden können, Kopien und unterbrochene Durchläufe haben eigene Zeilen.

`trend` verfolgt die Durchläufe mit demselben Modell, denselben Einstellungen und denselben Fragen und zeigt, wie sich der Score von einem zum nächsten bewegt hat. Ohne Angabe nimmt der Befehl den neuesten vollständigen Durchlauf. Er hat die Optionen `--threshold` und `--json`. Warum sich ein Score bewegt hat, erklärt er nicht. Ab drei Durchläufen stehen unter der Liste drei Zahlen in Prozentpunkten:

- **change per run** ist, wie weit sich der Score im Durchschnitt von einem Durchlauf zum nächsten bewegt, wenn man alle Durchläufe als eine gerade Linie betrachtet.
- **largest step** ist die größte Bewegung zwischen zwei aufeinanderfolgenden Durchläufen.
- **largest fall from an earlier high** ist der größte Abstand, um den ein Score unter dem besten davor lag.

Die letzten Wörter vergleichen diese Zahlen mit `--threshold`, in dieser Reihenfolge. **abrupt change** heißt, dass der größte Schritt den Wert erreicht. **gradual change** heißt, dass kein einzelner Schritt ihn erreicht, wohl aber die Änderung pro Durchlauf, vom ersten bis zum letzten Durchlauf zusammengezählt. **fall from an earlier high** heißt, dass nur der größte Rückgang ihn erreicht. Sonst lesen Sie **below threshold**.

`recover` speichert die Antworten eines unterbrochenen Durchlaufs. Wenn das Programm oder der Computer während eines Durchlaufs mit einem echten Modell ausfällt, bleibt eine Datei zurück, die auf `.pending` endet, im Ordner `snapshots` oder neben der Datei, die Sie mit `--out` angegeben haben. `modelshot recover` listet die in Ihrem Ordner auf. Mit dem Namen einer Datei oder mit dem Namen, den Sie `--out` gegeben haben, macht der Befehl einen Snapshot daraus:

```sh
modelshot recover capture-1700000000000-4242.pending
```

Es wird nichts noch einmal gesendet. Der neue Snapshot ist unvollständig. Die erste Frage ohne Antwort ist **Unterbrochen**, die übrigen sind **Abgebrochen**. Eine `.pending`-Datei aus Ihrem Ordner `snapshots` kommt in den Ordner `recovered`. Mit `--keep` oder `--out` bleibt sie, wo sie ist, und `modelshot recover` listet sie weiter auf. Eine Datei neben einer Datei von `--out` bleibt dort. Löschen Sie sie, nachdem Sie ihre Antworten gespeichert haben, denn vorher kann kein Durchlauf diesen Namen verwenden. `--out FILE` legt fest, wohin der Snapshot gespeichert wird. Die Anfrage, die am Ende noch offen war, kann trotzdem in Rechnung gestellt werden. Eine beschädigte Datei steht mit dem Grund und ohne Befehl in der Liste. Siehe [Unterbrochene, beschädigte und doppelte Dateien](#interrupted-damaged-and-duplicate-files).

### Befehle für Benchmarks

Damit schreiben Sie eigene Fragen mit einem beliebigen Texteditor, probieren Antworten darauf aus und fügen Benchmarks Ihrer Bibliothek hinzu, lesen oder teilen sie. Diese Befehle senden nichts.

```sh
modelshot benchmark new --example --out quiz.json
modelshot benchmark check quiz.json
modelshot benchmark try quiz.json --question 1 --answer 85
modelshot benchmark save quiz.json
modelshot snapshot --model mock:perfect --pack Everyday-questions
```

`new` schreibt einen Bogen, eine `.json`-Datei mit Ihren Fragen. Öffnen Sie ihn in einem beliebigen Texteditor, ändern Sie ihn und speichern Sie ihn. `check` nennt alles, was fehlt. `try` sagt, ob eine Antwort als richtig zählen würde und warum. `save` macht aus dem Bogen einen fertigen Benchmark in Ihrer Bibliothek.

| Befehl | Was er macht |
| --- | --- |
| `list` | Zeigt die mitgelieferten Umfänge, das öffentliche Beispiel und [Ihre Bibliothek](#your-library) |
| `show NAME` | Beschreibt einen Benchmark. `--questions` gibt alle seine Fragen aus. |
| `new` | Beginnt einen Benchmark, leer, aus dem Beispiel oder aus einer Tabelle |
| `edit NAME` | Erstellt eine neue Version eines Benchmarks. Die frühere bleibt. |
| `check FILE` | Listet alles auf, was in einem Bogen, einem Benchmark oder einer Tabelle fehlt oder nicht stimmt |
| `try FILE` | Probiert eine Antwort auf eine Frage aus |
| `save SHEET` | Speichert einen Bogen in Ihrer Bibliothek |
| `add FILE` | [Fügt einen fertigen Benchmark hinzu](#import-a-benchmark), den Ihnen jemand gesendet hat |
| `export NAME --out FILE` | [Schreibt eine Kopie zum Weitergeben](#export-a-benchmark) |

`NAME` ist der Name in Ihrer Bibliothek, ein Name mit seiner Version wie `Quiz@2`, das Wort `example` oder eine Datei. Ohne Version ist die neueste gemeint. Wenn zwei verschiedene Benchmarks denselben Namen und dieselbe Version haben, steht der Name für keinen von beiden. Geben Sie dann den Pfad der Datei an, den `list` zeigt.

**Benchmark lesen**

`list` hat `--search WORDS` und `--json`. `show` hat diese Optionen:

| Option von `show` | Was sie macht |
| --- | --- |
| `--questions` | Gibt jede Frage mit ihrer Antwort aus |
| `--question N` | Gibt eine Frage aus, nach ihrer ID oder ihrer Nummer |
| `--version-of-question N` | Nur diese Variante einer Frage, die mehrere hat |
| `--field PART` | Gibt einen Text der Frage aus und sonst nichts: `question`, `answer` oder `explanation` |
| `--hide-answers` | Lässt Antworten, Erklärungen und Kriterien weg |
| `--seed N` | Welche Fragen eines mitgelieferten Umfangs gezeigt werden |

**Benchmark schreiben**

`new` kann die Fragen aus einer Tabelle lesen, die ein Tabellenprogramm als CSV oder TSV gespeichert hat. Die erste Spalte ist die Frage, die zweite die Antwort, und eine dritte kann sagen, warum:

```sh
modelshot benchmark new --from questions.csv --out my-quiz.json
```

| Option von `new` und `edit` | Was sie macht |
| --- | --- |
| `--out SHEET` | Schreibt einen Bogen, den Sie ändern können. Ohne die Option kommt der Benchmark sofort in Ihre Bibliothek. Dafür braucht er Fragen. |
| `--from FILE` | Nimmt Fragen aus einer Tabelle. `-` liest sie von der Standardeingabe. |
| `--name TEXT` | Der Name des Benchmarks |
| `--rotating` | Gibt jeder Frage [mehrere Varianten](#several-versions-of-a-question) |
| `--no-finish` | Lässt die Zeile weg, die das Modell bittet, mit „The answer is: X“ zu enden. In `edit` gehört die Option zu `--from` und gilt für diese Fragen. Für die anderen ändern Sie `ask_to_finish` im Bogen. |
| `--example` | Für `new`. Beginnt mit drei fertigen Fragen. |
| `--rule RULE` | Für `new`. [Wie Antworten geprüft werden](#how-to-check-the-reply): `short`, `exact`, `json` oder `written` |
| `--dry-run` | Für `new`. Zeigt, was erstellt würde, und schreibt nichts. |
| `--only LIST` | Für `edit`. Behält einige Fragen, etwa `1-10,15`. IDs funktionieren auch. |
| `--fixed` | Für `edit`. Behält nur die erste Variante jeder Frage. |

In `new` und `save` nimmt `--next-version` die nächste freie Version, wenn Ihre Bibliothek diese schon hat. Wenn sich seit der neuesten Version nichts geändert hat, wird nichts gespeichert. Bei `add` fügt `--keep-both` einen Benchmark hinzu, obwohl ein anderer denselben Namen und dieselbe Version hat. Von da an sagt nur der Pfad der Datei, welchen der beiden Sie meinen, und der Befehl nennt beide Pfade. Wenn Sie eine höhere Version hinzufügen, führt der Name allein zu dieser, und der Befehl nennt den Weg zur früheren.

Ein Benchmark, der wie ein mitgelieferter Umfang `quick`, `standard` oder `thorough` heißt, braucht auch seine Version, etwa `quick@1`.

`try` braucht `--question N` und die Antwort: `--answer TEXT` oder für eine lange `--answer-file FILE`. Eine Frage mit mehreren Varianten nimmt auch `--version-of-question N` an.

Ein Bogen erklärt sich in seinen ersten Zeilen selbst. Er hat die Felder `name`, `version`, `author`, `source` und `license` für den ganzen Benchmark und eine Liste von Fragen. Jede Frage braucht `question` und `answer`. Die Felder `rule`, `ask_to_finish`, `explanation`, `topic`, `skill`, `level` und `id` können Sie weglassen.

### Befehle für den Marktplatz

Damit finden Sie Benchmarks, die andere teilen, laden sie herunter oder erstellen eine eigene geteilte Liste. Drei Befehle lesen eine Liste, und drei arbeiten nur mit Dateien auf Ihrem Computer.

```sh
modelshot marketplace list --search sql
modelshot marketplace show read-sql
modelshot marketplace get read-sql
```

- `list` zeigt die angebotenen Benchmarks, jeden mit Kurzname, Version, Titel, Zusammenfassung, Zahl der Fragen, Sprache, Bedingungen und Autor.
- `show NAME` beschreibt einen Benchmark, mit seinem Autor, seinen Versionen und seiner ersten Frage. Der Befehl nennt einen früheren Autor oder frühere Bedingungen, wenn die Datei sie enthält.
- `get NAME` lädt einen Benchmark herunter, prüft ihn und fügt ihn [Ihrer Bibliothek](#your-library) hinzu, wo ihn auch die App findet. Ein zweites Mal ändert nichts.

`NAME` kann eine Version haben, etwa `read-sql@1`. Ohne sie erhalten Sie die neueste.

> Diese drei lesen die Liste jedes Mal von `api.modelshot.dev`, außer wenn Sie bei `list` oder `show` `--offline` hinzufügen. Der Server sieht Ihre Netzwerkadresse wie jede Website. Die Befehle senden keinen Schlüssel, keinen Snapshot und keinen Benchmark, und sie kosten nichts.

| Option | Standard | Was sie macht |
| --- | --- | --- |
| `--search WORDS` | Alle | Für `list`. Behält die Benchmarks, deren Beschreibung jedes Wort enthält. |
| `--language NAME` | Alle | Für `list`. Behält eine Sprache, nach ihrem Code oder ihrem englischen Namen, etwa `es` oder `Spanish`. |
| `--topic NAME` | Alle | Für `list`. Behält ein Thema. Wiederholen Sie die Option für mehrere auf einmal. |
| `--topics` | Aus | Für `list`. Zeigt die Sprachen und Themen mit der Zahl der Benchmarks. |
| `--sort ORDER` | `newest` | Für `list`. Beginnt mit den neuesten (`newest`) oder auf einem Marktplatz mit Konten mit `downloads` oder `rating`. |
| `--json` | Aus | Für `list`. Gibt die Liste für andere Programme aus. |
| `--version V` | Die neueste | Für `show` und `get`. Wählt eine frühere Version, wie `NAME@V`. |
| `--questions` | Aus | Für `show`. Lädt den Benchmark herunter, gibt die Herkunftsangaben der Datei und jede Frage mit ihrer erwarteten Antwort aus und speichert nichts. |
| `--offline` | Aus | Für `list` und `show`. Liest die Kopie der letzten Liste und nimmt mit niemandem Verbindung auf. |
| `--out FILE` | Ihre Bibliothek | Für `get`. Schreibt eine neue Datei, statt den Benchmark der Bibliothek hinzuzufügen. |
| `--keep-both` | Aus | Für `get`. Fügt ihn hinzu, obwohl Ihre Bibliothek einen anderen Benchmark mit diesem Namen und dieser Version hat. Nur der Pfad der Datei sagt dann, welchen Sie meinen. |
| `--from PLACE` | Der Marktplatz von Modelshot | Für alle drei. Liest einen anderen Marktplatz, eine `https`-Adresse oder einen Ordner. Die Option hat Vorrang vor der Variablen `MODELSHOT_MARKETPLACE`. |

Probieren Sie einen Benchmark mit einer Simulation aus, bevor Sie ein echtes Modell befragen:

```sh
modelshot snapshot --model mock:perfect --pack read-sql
```

**Eigene Liste**

Ein Marktplatz ist ein Ordner, der die Datei `index.json` und einen Ordner `listings` mit einer Datei für jeden Benchmark enthält. Er kann auf einem gemeinsamen Laufwerk oder auf einem Webserver mit einer `https`-Adresse liegen. Diese Befehle füllen ihn und senden nichts. Hier ist `my-quiz` ein Benchmark aus Ihrer Bibliothek:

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

| Option von `prepare` | Standard | Was es ist |
| --- | --- | --- |
| `--title TEXT` | Pflichtangabe | Der Titel in der Liste, 3 bis 80 Zeichen |
| `--summary TEXT` | Pflichtangabe | Was er testet, 20 bis 280 Zeichen |
| `--author NAME` | Aus dem Benchmark | Der Name, den alle sehen, 2 bis 200 Zeichen |
| `--topics LIST` | Pflichtangabe | Ein bis fünf Themen mit Kommas dazwischen, jedes mit 2 bis 24 Buchstaben, Ziffern oder Bindestrichen. Aus Großbuchstaben und Buchstaben mit Akzent werden einfache Buchstaben und aus Leerzeichen Bindestriche. |
| `--language CODE` | `en` | Die Sprache der Fragen, ein Code aus zwei oder drei Kleinbuchstaben. `mul` steht für mehrere Sprachen. |
| `--name NAME` | Der im Benchmark | Ein anderer Kurzname |
| `--version V` | Die im Benchmark | Eine andere Version |
| `--own-work` | Aus | Lässt einen früheren Autor weg, den der Benchmark nennt, weil Sie das selbst waren |
| `--terms NAME` | Aus dem Benchmark, sonst `CC-BY-4.0` | Die [Bedingungen der Weiterverwendung](#share-your-own-benchmark): `CC-BY-4.0`, `CC0-1.0`, `CC-BY-SA-4.0`, `MIT` oder `Apache-2.0`. Wenn der Benchmark andere hat, bleiben sie in der Datei und in der Liste, außer `Private` und `Check original terms`. |
| `--out FILE` | Pflichtangabe ohne `--dry-run` | Name der neuen Datei |
| `--dry-run` | Aus | Prüft alles und schreibt nichts |

`prepare` weist Text ab, der wie ein API-Schlüssel aussieht. Eine Zeile, die mit **Check before you share it** beginnt, weist auf eine E-Mail-Adresse oder einen Ordner eines persönlichen Computers hin, mit der Nummer der Frage. Sie weist auch auf einen Autor und auf Bedingungen hin, die der Benchmark schon hatte. Frühere Bedingungen gelten weiter. Teilen Sie ihn also nur, wenn sie das erlauben. Die Datei wird trotzdem gespeichert. Wenn etwas nicht stimmt, korrigieren Sie den Benchmark und bereiten Sie ihn unter einem neuen Namen noch einmal vor.

`accept FILE` prüft die vorbereitete Datei noch einmal, kopiert sie in den Ordner und aktualisiert die Liste. `index` schreibt die Liste neu aus den Dateien, zum Beispiel, nachdem Sie eine davon gelöscht haben.

| Option | Standard | Was sie macht |
| --- | --- | --- |
| `--catalog FOLDER` | Pflichtangabe | Der Ordner des Marktplatzes, für `accept` und `index`. Es muss ihn schon geben. |
| `--check` | Aus | Für `index`. Ändert nichts und endet mit dem Exit-Code 1, wenn eine Datei oder die Liste nicht in Ordnung ist. |

Beide Befehle halten diese Regeln ein:

- Eine veröffentlichte Version ändert sich nie. Geben Sie einem korrigierten Benchmark im [Editor](#version-and-credits) eine neue Version.
- Ein Kurzname gehört seinem ersten Autor.
- Zwei Benchmarks mit verschiedenen Kurznamen können nicht denselben Titel haben und auch nicht dieselben Fragen und Antworten in derselben Reihenfolge.

> Eine veröffentlichte Datei enthält jede Frage und jede erwartete Antwort. Wenn Sie sie aus dem Ordner entfernen, erreicht das nicht die Kopien, die andere schon haben.

### Befehle für das Marktplatz-Konto

Diese Befehle machen im Terminal, was die Seiten des Marktplatzes mit einem Konto machen. Sie teilen sich die Anmeldung mit der App, deshalb genügt es, wenn Sie sich einmal anmelden.

```sh
modelshot marketplace login
modelshot marketplace prepare my-quiz \
    --title "Dates and calendars" \
    --summary "Counts days, finds weekdays and compares time zones." \
    --author "Your name" --topics "dates, planning" --out dates.json
modelshot marketplace publish dates.json
```

Der letzte Befehl veröffentlicht noch nichts. Er sagt, wo Sie die Nutzungsbedingungen lesen können und welches Datum sie haben. Wiederholen Sie ihn mit diesem Datum, wie in `--accept-terms 2026-12-22`, um sie anzunehmen und um zu bestätigen, dass Sie die Datei teilen dürfen.

| Befehl | Was er macht |
| --- | --- |
| `login` | Zeigt einen Code zum [Anmelden](#sign-in-to-a-marketplace) und wartet |
| `logout` | Meldet Sie hier ab oder mit `--everywhere` auf allen Ihren Computern |
| `account` | Zeigt Ihre Benchmarks, Nutzerbewertungen und Meldungen in [Ihrem Konto](#marketplace-account) |
| `publish FILE` | [Veröffentlicht](#publish-a-benchmark) eine Datei, die `prepare` geschrieben hat |
| `withdraw NAME VERSION` | Zieht eine Version zurück, mit `--yes` |
| `ratings NAME` | Zeigt die Nutzerbewertungen eines Benchmarks |
| `rate NAME` | [Bewertet](#rate-a-shared-benchmark) ihn mit `--stars N` und einem Kommentar in `--text`. Ohne `--text` bleibt ein früherer Kommentar, und `--text ""` löscht ihn. |
| `unrate NAME` | Löscht Ihre Nutzerbewertung. Wenn die Moderation sie ausgeblendet hat, verschwindet nur der Text. |
| `report NAME` | [Meldet](#report-a-shared-benchmark) ein Problem mit `--reason` und `--detail` |
| `unreport NUMBER` | Löscht Ihre Meldung. `account` zeigt ihre Nummer. |
| `delete-account` | Löscht das Konto und was es veröffentlicht hat, mit `--yes` |
| `moderate` | Die Arbeit der [Moderation](#moderation-page) |

| Option | Was sie macht |
| --- | --- |
| `--accept-terms DATE` | Nimmt in `publish` die Nutzungsbedingungen mit diesem Datum an |
| `--accept-remarks` | Veröffentlicht mit den E-Mail-Adressen oder persönlichen Pfaden, die gefunden wurden. Ein Schlüssel verhindert es immer. |
| `--version VERSION` | Meldet diese Version oder blendet sie aus. Ohne die Option betrifft eine Meldung die neueste. |
| `--reason NAME` | `wrong`, `copied`, `private`, `harmful` oder `other` |
| `--detail TEXT` | Was die Moderation wissen sollte, mindestens 10 Zeichen |
| `--nameless` | Lässt Ihren GitHub-Namen in der Meldung weg |
| `--yes` | Bestätigt `withdraw`, `delete-account` und `moderate close-account`. Ohne die Option sagen sie nur, was geschehen würde. |
| `--from ADDRESS` | Verwendet einen anderen Marktplatz, über seine `https`-Adresse. Die Befehle, die eine Meldung vorschlägt, enthalten sie dann auch. |

Die Moderation beginnt mit `moderate list`. `moderate read NAME VERSION` gibt die Herkunftsangaben der Datei und jede Frage aus und am Ende den Befehl, der genau diese Datei freigibt, mit ihrem `--sha256`. `moderate hide NAME` braucht `--version` oder `--every-version` und den Grund in `--note`. Der Befehl schließt auch die offenen Meldungen zu dem, was er ausblendet. `moderate ratings NAME` zeigt die Nummer jedes Kontos, die `moderate hide-rating NAME` in `--account` erwartet. Das Ausblenden kann Modelshot nicht rückgängig machen, und keiner der beiden Befehle fragt noch einmal nach. `moderate close-reports NAME VERSION` schließt die Meldungen bis zu der Nummer in `--report`. `moderate close-account NUMBER` braucht `--yes`.

> Wenn Sie **The answer did not arrive, so this may have been done.** lesen, ist die Verbindung abgebrochen, nachdem Ihre Anfrage gesendet war. Sie wurde also möglicherweise ausgeführt. Sehen Sie mit `account` nach, bevor Sie den Befehl wiederholen. Melden Sie sich nach `delete-account` nicht an, um nachzusehen, denn damit würde ein neues Konto entstehen.

### Befehle für Schlüssel und Modelle

Damit bewahren Sie den Schlüssel eines Cloud-Anbieters auf, sehen, welche Modelle ein Anbieter hat, und geben den Modellen und Einstellungen, die Sie oft verwenden, einen Namen.

**Welchen Schlüssel ein Durchlauf verwendet**

Ohne Option nimmt ein Durchlauf den Schlüssel aus der Umgebungsvariablen des Anbieters. Das ist ein benannter Wert, den das Terminal an die Programme weitergibt, die es startet. Wenn es keine gibt, nimmt er den Schlüssel, den Sie hier oder in der App gespeichert haben. Die Variablen heißen `OPENAI_API_KEY`, `ANTHROPIC_API_KEY`, `GEMINI_API_KEY` und `OPENROUTER_API_KEY`.

> Ein gespeicherter Schlüssel erlaubt nichts. Ein Durchlauf mit einem Cloud-Anbieter braucht jedes Mal `--allow-remote`.

| Wert von `--key-from` | Woher der Schlüssel kommt |
| --- | --- |
| `auto` | Aus der Variablen, sonst der gespeicherte Schlüssel |
| `env` | Nur aus der Variablen |
| `saved` | Nur der gespeicherte Schlüssel |
| `ask` | Sie geben ihn ein. Er wird nicht angezeigt oder gespeichert. |
| `stdin` | Aus einer Zeile der Standardeingabe |

**Schlüssel speichern**

`key` bewahrt einen Schlüssel im Passwortspeicher Ihres Systems auf, am selben Ort, den [die App verwendet](#remember-a-key). Das funktioniert unter Windows und unter Linux mit GNOME Keyring. Unter macOS wird nichts gespeichert. Verwenden Sie dort die Variable oder `--key-from ask`.

| Befehl | Was er macht |
| --- | --- |
| `key list` | Sagt für jeden Anbieter, welchen Schlüssel ein Durchlauf verwenden würde. Der Befehl öffnet nichts und nimmt mit niemandem Verbindung auf. |
| `key save PROVIDER` | Fragt nach dem Schlüssel, zeigt ihn nicht an und speichert ihn. `--stdin` liest ihn von der Standardeingabe, und `--from-env` nimmt den aus der Variablen. |
| `key check PROVIDER` | Fragt den Anbieter, ob er den Schlüssel akzeptiert. Es wird keine Frage eines Benchmarks gesendet. |
| `key unlock` | Öffnet den Passwortspeicher, wenn Ihr System ihn gesperrt hatte |
| `key forget PROVIDER` | Löscht den gespeicherten Schlüssel. Der Speicher hat einen für jeden Anbieter, deshalb gilt das auch für Ihre anderen Datenordner. Der Schlüssel selbst funktioniert weiter, bis Sie ihn beim Anbieter löschen. |

**Modelle eines Anbieters**

```sh
modelshot models --provider ollama
```

`models` gibt die [Liste](#models-of-a-provider) aus, die der Anbieter liefert. `--search WORDS` behält einige davon, `--model ID` sagt, ob eines in der Liste steht, und `--json` gibt sie für andere Programme aus. `key check` und `models` nehmen mit einem Cloud-Anbieter nur mit `--allow-remote` Verbindung auf. Sie senden den Schlüssel und keine Frage.

**Gespeicherte Modelle**

```sh
modelshot saved model add ollama llama3.2 --name home
modelshot snapshot --saved-model home
```

`saved model` hat `list`, `add`, `edit` und `delete`. Damit ändern Sie auch die [gespeicherten Modelle](#saved-models) der App.

| Option | Was sie macht |
| --- | --- |
| `--name NAME` | Für `add` und `edit`. Ein eigener Kurzname. |
| `--endpoint URL` | Für `add` und `edit`. Die Adresse eines Servers auf diesem Computer. |
| `--from SNAPSHOT` | Für `add`. Speichert das Modell eines Snapshots. |
| `--id ID` | Für `edit`. Eine andere Modell-ID. |
| `--unset WORD` | Für `edit`. Entfernt den Kurznamen (`name`) oder die Adresse (`endpoint`). |
| `--provider NAME` | Für `list`. Nur die Modelle dieses Anbieters. |
| `--json` | Für `list`. Gibt sie für andere Programme aus. |

**Einstellungsprofile**

```sh
modelshot saved profile add careful --temperature 0 --retries 2
modelshot snapshot --saved-profile careful --dry-run \
    --provider ollama --model llama3.2
```

`saved profile` hat `list`, `show`, `add`, `edit`, `copy` und `delete`. `add` und `edit` nehmen die Optionen für die Einstellungen eines [Snapshots](#capture-and-repeat-commands) an, von `--system` bis `--max-requests`. `edit` nimmt auch `--name` für einen neuen Namen an und `--unset` für eine Einstellung, die zum Standard zurückkehrt. `add` kann mit `--from SNAPSHOT` von einem Snapshot ausgehen, und `--with-system-prompt` übernimmt auch dessen System-Prompt. `show` sagt mit `--provider` und `--model` oder mit `--saved-model`, was ein Durchlauf von diesem Modell verlangen würde.

Wenn Sie lesen, dass `saved.json` nicht gelesen werden kann, legt `modelshot saved reset` die Datei beiseite und beginnt eine leere Liste.

### Befehle für die Studienplanung

Diese Befehle helfen Ihnen, eine sorgfältige Studie zu planen. Sie prüfen, ob sich die Schwierigkeitsstufen wie geplant verhalten, schätzen, wie viele Fragen Sie brauchen, und testen den Schutz für eingereichte Programme.

`calibrate` hilft Ihnen zu sehen, ob Stufe 3 wirklich schwerer ist als Stufe 1. Der Befehl fasst die Scores der neuen Fragen nach Fähigkeit und Stufe zusammen. Geben Sie ihm mehrere Snapshots desselben Modells mit denselben Einstellungen und derselben Zahl von Versuchen. Eine Frage, die zweimal vorkommt, zählt einmal.

```sh
modelshot calibrate latest
```

| Option von `calibrate` | Standard | Was sie macht |
| --- | --- | --- |
| `--method NAME` | `deterministic` | Welche Bewertungen verwendet werden: `deterministic`, `ai` oder `human` |
| `--json` | Aus | Gibt den Score jeder Frage für andere Programme aus, ohne ihren Text |

Ein 95-%-Intervall erscheint nur für eine Gruppe mit mindestens 12 bewerteten Fragen, deren Scores nicht alle gleich sind. Sonst lesen Sie **95% interval unavailable**. Wenige Snapshots sagen wenig über die Stufen im Allgemeinen. Ein Benchmark mit festen Fragen hat keine neuen Fragen. Es gibt dort also nichts zusammenzufassen.

`power` hilft Ihnen zu entscheiden, wie viele Fragen Sie brauchen. Der Befehl schätzt, wie oft ein Vergleich eine echte Änderung bemerken würde. Sie geben an, was Sie erwarten:

| Option von `power` | Standard | Was sie macht |
| --- | --- | --- |
| `--pairs N` | Pflichtangabe | Zahl der wiederholten Fragen, 1 bis 256 |
| `--discordance N` | Pflichtangabe | Anteil der Fragen, die sich in die eine oder andere Richtung ändern, über 0 und bis 1 |
| `--effect N` | Pflichtangabe | Anteil der verlorenen minus Anteil der gewonnenen, oder umgekehrt. Er kann nicht größer sein als der Anteil der geänderten Fragen. |

```sh
modelshot power --pairs 50 --discordance 0.30 --effect 0.15
```

Hier ändern sich 30 % von 50 Antworten, und eine Richtung liegt um 15 Prozentpunkte vorn. Das Ergebnis ist 40,67 %. Eine Studie dieser Größe würde eine solche Änderung öfter übersehen als finden. Eine negative Änderung ergibt dasselbe wie eine positive. Die Schätzung geht von einem Versuch pro Frage aus, der richtig oder falsch ist, und von Fragen, die voneinander unabhängig sind.

`sandbox` hat keine Optionen. Der Befehl prüft, ob dieser Computer Rust-Programme, die ein Modell geschrieben hat, in einem isolierten Container ausführen kann. Dafür braucht er unter Linux Docker. Er gibt den Namen des nötigen Images aus, also des vorbereiteten Systems im Container. Modelshot lädt es nie von selbst herunter. Wenn etwas fehlt, nennt der Befehl es und endet mit dem Exit-Code 1. Durchläufe ohne `--execute-code` brauchen das nicht. Siehe [Codeausführung](#code-execution).

## Wenn etwas nicht klappt

### Die App startet nicht

Was Sie tun können, wenn kein Fenster erscheint oder die App sich sofort wieder schließt. Ihre gespeicherten Snapshots sind nicht betroffen.

Starten Sie die App in einem Terminal und lesen Sie die letzte Zeile. Sie nennt auf Englisch, was fehlt.

```sh
modelshot-desktop
```

Wenn Sie die App als Paket erhalten haben, öffnen Sie das Terminal in ihrem Ordner. Geben Sie unter Linux `./modelshot-desktop` ein, auf einem Mac `./Modelshot.app/Contents/MacOS/modelshot-desktop`. Die Zeile beginnt mit `Modelshot desktop`. Unter Windows gibt die App nichts aus. Führen Sie dort in PowerShell `.\modelshot.exe init` aus. Der Befehl zeigt die Meldungen zum Datenordner.

| Die Zeile enthält | Was Sie tun können |
| --- | --- |
| **A graphical session is required.** | Das Terminal hat keinen Bildschirm, zum Beispiel auf einem entfernten Computer. Starten Sie die App vom Desktop aus, oder verwenden Sie die [Befehlszeile](#command-line-basics). |
| **Missing Linux keyboard libraries.** | Installieren Sie die Pakete unten. |
| **MODELSHOT_HOME must be an absolute path** | Die Variable enthält einen kurzen Pfad wie `work`. Schreiben Sie ihn vollständig, etwa `/home/ana/work`, oder entfernen Sie die Variable. |
| **could not find a user data folder. Set MODELSHOT_HOME** | Das System meldet keinen persönlichen Ordner. Setzen Sie die Variable. Siehe [Datenordner](#data-folder). |
| **local storage error** | Der Datenordner kann nicht erstellt oder gelesen werden. Der Rest der Zeile nennt den Grund, etwa ein fehlendes Zugriffsrecht oder einen vollen Datenträger. |
| **Failed to open connection to X server** | Die Variable `DISPLAY` nennt einen Bildschirm, der nicht antwortet. Starten Sie die App in einem Terminal auf Ihrem Desktop. |
| Einen anderen Text mit **winit** oder **glutin** | Der Grafiktreiber oder die Desktop-Sitzung hat ein Problem. Aktualisieren Sie den Treiber. Unter Linux installieren Sie auch die Pakete unten. |

Unter Debian oder Ubuntu:

```sh
sudo apt-get install libx11-6 libxcursor1 libxi6 libxrandr2 \
  libxcb1 libxkbcommon0 libxkbcommon-x11-0 libwayland-client0 \
  libegl1 libgl1 libgl1-mesa-dri
```

Unter Windows braucht die App Direct3D 12. Wenn dort kein Fenster erscheint, aktualisieren Sie Windows und den Grafiktreiber.

Wenn das System sagt, dass das Programm nicht ausgeführt werden kann, ist das Paket vielleicht für einen anderen Prozessor oder ein anderes System. Nehmen Sie das Paket für Ihr System. Die Pakete sind nicht von einem überprüften Herausgeber signiert, deshalb kann Ihr System Sie warnen. Lassen Sie seinen Schutz eingeschaltet, und übergehen Sie nie eine Warnung, dass die App beschädigt oder schädlich ist. Vergleichen Sie das Paket mit seiner Prüfsumme auf der [Seite mit den Veröffentlichungen](https://github.com/occarjlg6/modelshot/releases), oder erstellen Sie die App aus dem Quellcode.

Wenn sich das Fenster öffnet, aber falsch aussieht, mit zu großem oder zu kleinem Text, drücken Sie Strg und `0`. Siehe [Textgröße](#text-size). Um das ganze Aussehen auf den ersten Zustand zurückzusetzen, verwenden Sie [Standard wiederherstellen](#restore-defaults).

Wenn sich das Fenster mit einer Meldung öffnet, funktioniert die App:

- **Der als Vergleichsbasis festgelegte Snapshot fehlt oder wurde geändert. Deshalb ist jetzt keine Vergleichsbasis festgelegt. Wählen Sie eine unter „Snapshots“.** Die Datei wurde verschoben, gelöscht oder bearbeitet. Legen Sie eine andere [Vergleichsbasis](#baseline) fest.
- **preferences.json konnte nicht gelesen werden. Modelshot wurde mit den Offline-Standardeinstellungen gestartet.** Siehe [Beschädigte Einstellungen](#damaged-preferences).
- **konnte nicht geöffnet werden** hinter dem Namen einer Datei, die Sie zusammen mit der App geöffnet haben. Siehe [Eine Datei lässt sich nicht öffnen](#a-file-does-not-open).

### Ein Durchlauf startet nicht

Was Sie tun können, wenn die Schaltfläche für einen Durchlauf grau bleibt oder statt eines Durchlaufs eine Meldung erscheint. In beiden Fällen wurde keine Frage gesendet und nichts in Rechnung gestellt.

Wenn die Hauptschaltfläche grau ist, sagt die Zeile darunter, was fehlt:

| Zeile unter der Schaltfläche | Was Sie tun können |
| --- | --- |
| **Geben Sie eine Modell-ID ein, um fortzufahren.** | Geben Sie genau den [Namen](#model-identifier) ein, den der Anbieter verwendet, oder wählen Sie ihn mit **Modelle laden**. |
| **Geben Sie einen Modellnamen ein, um Antworten zu importieren.** | Geben Sie den Namen des Modells ein, von dem die Antworten stammen. |
| **Beheben Sie das Problem oben, um fortzufahren.** | Der Grund steht in Rot im Formular. |
| **Beheben Sie das Problem neben diesem Bereich, um fortzufahren.** | Der Grund steht in Rot neben dem Bereich. |
| **Ein API-Schlüssel und Ihre Autorisierung fehlen noch.** | Geben Sie den [API-Schlüssel](#api-key) ein und setzen Sie das Häkchen, um den [Durchlauf zu autorisieren](#authorize-a-run). Die Zeile nennt nur, was fehlt. |
| **Korrigieren Sie den Zeitabstand, um fortzufahren.** | Schreiben Sie den [Zeitabstand](#interval) als Zahl und Einheit, etwa `30m`. |
| **Vergleichsbasis und Modell müssen beide echt oder beide simuliert sein.** | Ein Zeitplan vergleicht jeden Durchlauf mit der Vergleichsbasis. Wählen Sie ein Modell derselben Art wie die [Vergleichsbasis](#baseline) oder eine andere Vergleichsbasis. |
| **Manuelle Importe können nicht nach Zeitplan laufen. Wählen Sie einen anderen Anbieter.** | Dieser Text steht anstelle der Schaltfläche. Ein Zeitplan braucht ein Modell, das von selbst antwortet. |

Wenn ein Text in Rot einen Wert nennt, liegt dieser Wert außerhalb seiner Grenzen, etwa **Die Temperatur muss zwischen 0 und 2 liegen.** Schreiben Sie Dezimalzahlen mit einem Punkt, wie in `0.7`. Felder, die nicht nötig sind, können leer bleiben. Die Werte stehen unter **Erweiterte Einstellungen** oder auf der Seite vor dem Durchlauf. Andere Texte in Rot:

- Ein Text, der mit **Die Serveradresse muss aus http://** beginnt, heißt, dass die [Serveradresse](#server-address) einen Pfad wie `/v1` enthält oder einen anderen Computer nennt. Schreiben Sie sie wie `http://127.0.0.1:8080`.
- **Der System-Prompt überschreitet 16 KiB.** Kürzen Sie den [System-Prompt](#system-prompt). 16 KiB sind etwa 16.000 einfache Buchstaben.
- **Der Seed muss eine ganze Zahl von 0 bis 18446744073709551615 sein.** Sie können den [Seed](#seed) auch leer lassen.
- **Keine Modell-ID von Google Gemini. Lassen Sie "models/" am Anfang weg.** Geben Sie nur den bloßen Namen ein.
- Ein Text, der mit **Daten, die Zugangsdaten eines Anbieters** beginnt, heißt, dass Ihr API-Schlüssel in einer Frage, einem Namen oder einem System-Prompt steht. Entfernen Sie ihn dort.
- **Es kann keine andere Frage erzeugt werden.** Aus dieser Zahl konnte keine andere Frage gebildet werden. Verwenden Sie einen anderen [Seed](#seed).

Wenn die Meldung den API-Schlüssel betrifft:

| Meldung | Was Sie tun können |
| --- | --- |
| **Das sieht wie ein Schlüssel für OpenRouter aus, nicht für OpenAI.** | Wählen Sie den Anbieter, zu dem der Schlüssel gehört. |
| **Das ist kein vollständiger Schlüssel. Kopieren Sie ihn noch einmal, ohne Leerzeichen.** | Ein Teil des Schlüssels fehlt, oder es wurde noch etwas anderes mitkopiert. |
| **OpenAI hat diesen Schlüssel nicht akzeptiert. Kopieren Sie ihn noch einmal oder erstellen Sie einen neuen.** | Der Anbieter hat den Schlüssel abgewiesen. Sehen Sie in Ihrem Konto nach, ob es ihn noch gibt. |

Wenn die Liste der Modelle nicht erscheint, können Sie den Durchlauf trotzdem starten. **Modelle laden** hilft Ihnen nur, einen Namen zu wählen, und Sie können stattdessen den genauen Namen eingeben.

| Meldung | Was Sie tun können |
| --- | --- |
| **Unter http://127.0.0.1:8080 antwortet nichts. Starten Sie den Server oder ändern Sie seine Adresse unter „Erweiterte Einstellungen“.** | Der [Server](#server-address) auf diesem Computer läuft nicht oder verwendet einen anderen Port. |
| **OpenAI war nicht erreichbar. Prüfen Sie die Internetverbindung und versuchen Sie es noch einmal.** | Prüfen Sie Ihre Verbindung und, wenn Sie so etwas haben, eine Firewall oder einen Proxy. |
| **OpenAI begrenzt die Anfragen. Warten Sie einen Moment und versuchen Sie es noch einmal.** | Warten Sie, oder geben Sie den Namen ein. |
| **OpenAI erlaubt diesem Schlüssel nicht, Modelle aufzulisten. Sie können trotzdem die genaue ID eingeben.** | Der Schlüssel hat eingeschränkte Rechte. Für einen Durchlauf kann er trotzdem funktionieren. |
| **Ihr lokaler Server verlangt einen Schlüssel, aber Modelshot sendet keinen an lokale Server.** | Schalten Sie den Schlüssel in den Einstellungen dieses Servers aus. |
| **Die Liste von Ollama ist leer. Sie können trotzdem eine genaue ID eingeben.** | Dort ist kein Modell installiert. Installieren Sie zuerst eines. |

Wenn der Schlüssel nicht gespeichert werden kann, bleibt er verwendbar, bis Sie die App schließen. Sie können den Durchlauf also starten und sich später darum kümmern. Der Passwortspeicher ist das Programm Ihres Systems, das Passwörter aufbewahrt. Siehe [Schlüssel speichern](#remember-a-key).

| Meldung | Was Sie tun können |
| --- | --- |
| **Ihr Schlüssel ist gespeichert. Der Passwortspeicher ist gesperrt.** | Wählen Sie **Entsperren** und geben Sie das Passwort ein, nach dem Ihr System fragt, oder geben Sie den Schlüssel für diese Sitzung ein. |
| **Der Passwortspeicher blieb gesperrt, deshalb wurde der Schlüssel nicht gespeichert.** | Setzen Sie das Häkchen noch einmal und geben Sie das Passwort im Fenster Ihres Systems ein. |
| **Auf diesem Computer antwortet kein Passwortspeicher, deshalb wurde der Schlüssel nicht gespeichert.** | Unter Linux braucht Modelshot GNOME Keyring in Ihrer Desktop-Sitzung. Ohne ihn geben Sie den Schlüssel nach jedem Start ein. |
| **Ihr Passwortspeicher hat kein Passwort und würde den Schlüssel deshalb als lesbaren Text aufbewahren. Der Schlüssel wurde nicht gespeichert.** | Legen Sie in den Einstellungen Ihres Systems ein Passwort für den Speicher fest und setzen Sie das Häkchen dann noch einmal. |
| **Ihr gespeicherter Schlüssel konnte nicht gelesen werden.** | Geben Sie den Schlüssel noch einmal ein. |

Diese Meldungen können erscheinen, nachdem Sie die Schaltfläche gewählt haben:

- **Ein geprüfter HTTPS-Client konnte nicht eingerichtet werden.** Die Zertifikate Ihres Systems können nicht verwendet werden, deshalb ist keine sichere Verbindung möglich. Aktualisieren Sie Ihr System.
- **Dateien auf diesem Datenträger können nicht gesperrt werden, sodass zwei Programme dieselbe Datei gleichzeitig ändern könnten.** Verwenden Sie einen [Datenordner](#data-folder) auf einem Datenträger dieses Computers, nicht auf einem Netzlaufwerk.
- **Es läuft bereits ein Durchlauf.** Warten Sie auf sein Ende, oder stoppen Sie ihn.

Diese Meldungen erscheinen nur in einem Terminal, auf Englisch:

- **remote access requires explicit --allow-remote** bittet um Ihre Erlaubnis, die Fragen zu senden und dafür zu zahlen.
- **there is no key for OpenAI** und **OPENAI_API_KEY is set, but its text is too short to be a key** nennen auch die Wege, einen anzugeben. Es gibt keinen Schlüssel, oder der Text der Variablen ist dafür zu kurz. Siehe [Befehle für Schlüssel und Modelle](#key-and-model-commands).
- **the key in OPENAI_API_KEY cannot be used** und der Grund heißen, dass die Variable etwas anderes enthält. Es wird dann kein anderer Schlüssel verwendet. Korrigieren Sie die Variable oder entfernen Sie sie.
- **select --provider explicitly for this model** heißt, dass Ihr Standard eine Simulation ist. Geben Sie auch den Anbieter an.
- **specify --model when switching providers** nennt die Option, die Sie hinzufügen müssen. **this snapshot was taken at** und eine Adresse bitten Sie, mit `--endpoint` zu sagen, ob derselbe Server wieder antworten soll.
- **a simulation sends no requests** und eine Option heißen, dass Ihr Modell eine Simulation ist und keine Einstellungen annimmt. Wählen Sie ein echtes Modell, oder lassen Sie diese Option weg. Auch bei **reasoning-effort is unsupported by this provider** lassen Sie die Option weg.
- **is the short name of a model you saved** verlangt `--saved-model` anstelle von `--model`. Wenn Sie ein anderes Modell mit genau dieser ID meinen, fügen Sie auch `--provider` hinzu. Die Meldung nennt dann den Befehl, der es speichert.
- **this name is taken by** und eine Datei, die auf `.pending` endet, heißen, dass ein früherer Durchlauf mit diesem Namen unterbrochen wurde oder noch läuft. [Stellen Sie ihn wieder her](#export-and-history-commands) und löschen Sie diese Datei, oder wählen Sie einen anderen Namen.
- **cannot save a file in the folder** und der Grund kommen oft vor der ersten Anfrage und dahinter **Nothing was sent**, es wurde also nichts gesendet. Schaffen Sie Platz, oder wählen Sie einen anderen Ordner. Nach einer Anfrage sagt die Meldung, was erhalten und was verloren ist.
- **The judge answered, but its verdict could not be kept.** Keine Datei konnte das Urteil des Beurteilungsmodells aufnehmen, und die Anfrage kann Geld gekostet haben. **The last answer is lost** sagt dasselbe von der letzten Antwort eines Durchlaufs, und der Befehl dahinter speichert die Antworten davor. **no answer of this run is kept** heißt, dass nichts mehr zu speichern ist.
- **the output could not be written** und ein Grund, etwa ein voller Datenträger, heißen, dass der Text für den Bildschirm oder für Ihre Datei abgeschnitten wurde. Wenn die Meldung einen Snapshot nennt, ist dieser gespeichert. Wenn sie keinen nennt, ist kein Snapshot entstanden.
- **the snapshot could not be saved in the file you named, so it is in your history** heißt, dass keine Antwort verloren ist. Der Snapshot liegt in Ihrem Verlauf, und die Meldung nennt die Datei.
- **the run ended early, because the file for its answers took no more** heißt oft, dass der Datenträger voll ist. Die Antworten, die eingetroffen waren, sind gespeichert. Schaffen Sie Platz und nehmen Sie einen neuen Snapshot auf.
- **the snapshot is saved in** eine Datei, **but the file with the answers of its run could not be moved away** heißt, dass nichts fehlt. Löschen Sie die Datei, die auf `.pending` endet.
- **the schedule ended after 1 of 3 runs** und ein Grund erscheinen, wenn `watch` vorzeitig endet. Die Meldung nennt dann den Befehl, der mit den übrigen Durchläufen weitermacht. Fügen Sie die anderen Optionen hinzu, die Sie angegeben hatten. Wenn der Betrag von `--stop-at` aufgebraucht ist, gibt es keinen solchen Befehl.

### Anfragen schlagen fehl

Was es heißt, wenn ein Anbieter oder ein Server einen Fehler statt einer Antwort liefert. Bei einer fehlgeschlagenen Anfrage bleibt die Antwort ohne Bewertung. Sie zählt nie als falsch.

Wenn keine einzige Antwort vollständig eingetroffen ist, beginnt die Meldung mit **Keine Antwort konnte bewertet werden.** und nennt den Grund des ersten Fehlers:

| Grund | Was Sie tun können |
| --- | --- |
| **Der Anbieter hat den API-Schlüssel nicht akzeptiert (HTTP 401).** | Der Schlüssel ist falsch oder widerrufen oder darf dieses Modell nicht verwenden. HTTP 403 und HTTP 400 API_KEY_INVALID heißen dasselbe. Geben Sie einen anderen [API-Schlüssel](#api-key) ein. |
| **Der lokale Server verlangt ein Passwort oder einen Schlüssel (HTTP 401).** | Schalten Sie das im Server aus. Modelshot sendet keinen Schlüssel an einen Server auf diesem Computer. |
| **Der Anbieter hat die Anfrage wegen seines Ratenlimits abgewiesen.** | Das ist HTTP 429. Sie haben in kurzer Zeit zu viele Anfragen gesendet, oder das Kontingent oder Guthaben Ihres Kontos ist aufgebraucht. Warten Sie, oder sehen Sie in Ihrem Konto nach. |
| **Das Modell oder die Adresse wurde nicht gefunden (HTTP 404).** | Prüfen Sie die [Modell-ID](#model-identifier) Buchstabe für Buchstabe. |
| **Der Anbieter hat einen Fehler gemeldet (HTTP 500).** | Nummern ab 500 stehen für ein Problem beim Anbieter. Versuchen Sie es später noch einmal. Wenn es ein Server auf diesem Computer ist, sehen Sie nach, was der Server selbst meldet. 400 heißt oft, dass das Modell eine Option wie [Temperatur](#temperature) oder [Denkaufwand](#reasoning-effort) nicht unterstützt. Lassen Sie die Option leer. |
| **Der Anbieter war nicht erreichbar.** | Prüfen Sie Ihre Internetverbindung. |
| **Der lokale Server hat nicht geantwortet.** | Starten Sie den Server auf diesem Computer und vergleichen Sie seinen Port mit der [Serveradresse](#server-address). |
| **Das Modell hat nicht rechtzeitig geantwortet.** | Erhöhen Sie das [Zeitlimit](#timeout), oder prüfen Sie, ob der Server überlastet ist. |
| **Die Antworten wurden am Ausgabelimit abgeschnitten.** | Erhöhen Sie [Max. Ausgabe-Token](#output-token-cap). Ein Modell, das vor der Antwort nachdenkt, braucht mehr Raum. |
| **Der Anbieter hat statt einer Antwort eine Verweigerung gemeldet.** | Das Modell oder ein Filter hat abgelehnt. Ein anderes Modell antwortet vielleicht. |
| **Was der Anbieter gesendet hat, konnte nicht als Antwort gelesen werden.** | Prüfen Sie, ob Sie für diesen Server den richtigen Anbieter gewählt haben. |
| **Der Anbieter hat nicht bestätigt, dass seine Antwort vollständig war.** | Lesen Sie die Antworttexte unter **Antworten**. Der Server beendet sie auf ungewöhnliche Weise. |
| **Die Antwort hat Zugangsdaten wiederholt und wurde deshalb verworfen.** | Die Antwort enthielt Ihren Schlüssel. Erstellen Sie einen neuen Schlüssel und widerrufen Sie den alten. |

Wenn nur einige Anfragen fehlgeschlagen sind, öffnen Sie den Snapshot und wählen Sie **Antworten** und dann **Nicht bewertet**. Neben jeder Antwort steht ein Status, etwa **Zeitüberschreitung** oder **Ratenlimit**. [Status der Antworten](#response-statuses) erklärt jeden davon. **Nicht bewertet** zeigt auch vollständige Antworten, die auf eine [Beurteilung](#review-an-answer) warten.

Die HTTP-Nummer ist ein Code in dem, was der Server zurücksendet. Sie finden ihn unter **Metadaten der Antwort** unterhalb einer Antwort, hinter dem Wort `finish`, wie in `HTTP 429`.

Modelshot gibt früh auf, damit ein Problem nicht noch mehr kostet. Die restlichen Fragen werden dann als **Nicht gesendet** aufgeführt. Ein Terminal sagt außerdem **Modelshot gave up after earlier failures**, wie viele Anfragen nicht gesendet wurden und warum. Mit `--stop-at` endet ein Durchlauf auch, wenn die Kosten seiner letzten Anfrage nicht bekannt sind. Die Zeile beginnt dann mit **The last request failed and its cost is not known** oder **The provider did not report the whole cost of the last request**. Modelshot gibt auf:

- nach HTTP 401, 403 oder 400 API_KEY_INVALID
- nach einer Antwort, die Ihren Schlüssel wiederholt
- nach demselben Fehler dreimal hintereinander, wenn er **Zeitüberschreitung**, **Ratenlimit**, **Übertragungsfehler** oder **Fehler beim Anbieter** heißt
- wenn der Anbieter eine Pause verlangt, die länger ist als 30 Sekunden oder als Ihr Zeitlimit

Was vor dem Fehler eingetroffen ist, bleibt im Snapshot. Beheben Sie das Problem und nehmen Sie einen neuen Snapshot auf, oder [befragen Sie das Modell erneut](#recheck), mit derselben Vergleichsbasis. [Neuversuche](#retries) wiederholen eine Anfrage nach einem kurzen Fehler von selbst, aber jeder Versuch kann in Rechnung gestellt werden.

> Eine Anfrage, die das Zeitlimit überschritten hat oder gestoppt wurde, kann trotzdem in Rechnung gestellt werden. Sehen Sie auf der Nutzungsseite Ihres Anbieters nach, bevor Sie einen Durchlauf wiederholen.

Wenn ein Durchlauf ohne Snapshot geendet hat:

- **Der Durchlauf wurde nicht als Snapshot gespeichert. Beheben Sie das Problem und wählen Sie „Offline wiederherstellen“ unter „Snapshots“, um die noch vorhandenen Antworten zu speichern.** Der erste Teil der Meldung nennt das Problem, etwa einen vollen Datenträger, und sagt, ob die letzte Antwort verloren ist.
- **Ein Durchlauf wurde unterbrochen** auf der Seite „Snapshots“ heißt, dass sich die App während eines Durchlaufs geschlossen hat. **Offline wiederherstellen** speichert die Antworten, die eingetroffen sind, und sendet nichts. Siehe [Unterbrochene, beschädigte und doppelte Dateien](#interrupted-damaged-and-duplicate-files).

Wenn ein Zeitplan vorzeitig endet, beginnt die Meldung mit **Der Zeitplan wurde gestoppt.** Die Durchläufe davor sind gespeichert.

| Grund | Was er heißt |
| --- | --- |
| **Keine Antwort konnte bewertet werden.** | Im letzten Durchlauf ist keine Antwort vollständig eingetroffen. Der Grund steht dahinter und wird in der Tabelle oben erklärt. Beheben Sie das Problem und starten Sie den [Zeitplan](#schedule) dann noch einmal. |
| **Der Durchlauf ist fehlgeschlagen oder endete vorzeitig.** | Im letzten Durchlauf sind einige Antworten eingetroffen, aber Modelshot hat vor dem Ende aufgegeben. Öffnen Sie seinen Snapshot, beheben Sie das Problem und starten Sie den Zeitplan dann noch einmal. |
| **Die vom Anbieter gemeldeten Kosten haben den Kostenstopp der Sitzung erreicht.** | Der Betrag in [Stopp ab gemeldeten Kosten (USD)](#stop-after-reported-usd) wurde erreicht. |
| **Der Anbieter hat die Kosten des letzten Durchlaufs nicht vollständig gemeldet, deshalb kann der Kostenstopp nicht funktionieren.** | Ein Betrag fehlte, oder ein anderes Konto bezahlt einen Teil davon. Sehen Sie die Kosten in Ihrem Konto nach, bevor Sie noch einmal starten. |

Wenn Sie **Der Marktplatz ist nicht verfügbar** lesen, konnte die Liste der Benchmarks nicht gelesen werden. Sie kommt von `api.modelshot.dev` und braucht eine Internetverbindung. Die Seite nennt den Grund, etwa **Prüfen Sie Ihre Internetverbindung und versuchen Sie es noch einmal.** oder **Er hat zu viele Anfragen erhalten. Versuchen Sie es in einigen Minuten noch einmal.** Wählen Sie **Erneut versuchen**, wenn die Ursache behoben ist. Benchmarks, die Sie schon heruntergeladen haben, funktionieren ohne Verbindung. Siehe [Seite „Marktplatz“](#marketplace-page).

### Eine Datei lässt sich nicht öffnen

Was die Meldung heißt, wenn Modelshot eine Datei abweist. Jede Datei wird geprüft, bevor sie gezeigt wird, und die Datei selbst bleibt, wie sie ist.

Kein Werkzeug repariert einen beschädigten Snapshot. Bewahren Sie also eine [Sicherungskopie](#back-up-or-move-your-data) auf.

Die Meldung beginnt mit dem Namen der Datei und **konnte nicht geöffnet werden**. In einem Terminal beginnt sie mit **cannot read** und nennt den Grund in kürzeren Worten, etwa **The file was changed or damaged after it was saved.** Bei einem Snapshot fügt die App eine dieser Erklärungen hinzu:

| Meldung | Was sie heißt und was Sie tun können |
| --- | --- |
| **Diese Datei gibt es nicht.** | Sie wurde verschoben, umbenannt oder gelöscht. Wenn die Liste sie noch zeigt, wählen Sie **Index neu aufbauen** unter **Extras**. |
| **Der SHA-256 des Snapshots stimmt nicht überein.** | Der Inhalt hat sich nach dem Speichern geändert, durch eine Bearbeitung oder eine beschädigte Kopie. Kopieren Sie die Datei noch einmal von ihrem Ursprung. |
| **Ungültiges JSON-Dokument.** | Die Datei ist abgeschnitten, oder sie ist kein Snapshot. |
| **Ungültiges Snapshot-JSON** | Teile der Datei fehlen oder sind unbekannt. Sie kann von einer neueren Version von Modelshot stammen. |
| **Schema oder Bewertungsversion wird nicht unterstützt.** oder **Die Version des Benchmarks wird nicht unterstützt.** | Eine neuere Version hat sie geschrieben. Aktualisieren Sie Modelshot. |
| **Antwortdaten, Testfälle, Einstellungen oder Bewertung sind widersprüchlich.** | Die Teile der Datei passen nicht zusammen. Vertrauen Sie ihren Scores nicht. |
| **Die gespeicherten Fragen weichen von der Ausgabe des Generators ab.** | Die Fragen sind nicht die, die dieser Seed ergibt. Vertrauen Sie ihren Scores nicht. |
| **Der Snapshot überschreitet das Limit von 64 MiB.** | Die Datei ist zu groß, um geöffnet zu werden. |
| **Lesen oder Schreiben des Snapshots fehlgeschlagen** | Der Datenträger oder das System hat das Lesen verweigert. Der Rest der Zeile nennt den Grund, etwa ein fehlendes Zugriffsrecht. |
| **Daten, die Zugangsdaten eines Anbieters** und mehr | Die Datei enthält einen API-Schlüssel, den Sie auf diesem Computer verwenden. Andere haben ihn möglicherweise gesehen. Widerrufen Sie diesen Schlüssel also bei seinem Anbieter. |

Eine Datei in Ihrem Ordner `snapshots`, die die Prüfung nicht besteht, steht als **Ungültiger Snapshot** auf der Seite „Snapshots“. Siehe [Unterbrochene, beschädigte und doppelte Dateien](#interrupted-damaged-and-duplicate-files).

Wenn Sie eine Datei auf das Fenster ziehen, kann eine dieser Meldungen erscheinen:

- **Warten Sie, bis dieser Durchlauf beendet ist, und ziehen Sie die Datei dann noch einmal hierher.** Es läuft gerade ein Durchlauf.
- **Speichern Sie diese Beurteilung oder brechen Sie sie ab, und ziehen Sie die Datei dann noch einmal hierher.** Das Formular **Antwort beurteilen** ist offen.

Bei der Datei eines unterbrochenen Durchlaufs:

- **Dieser Durchlauf läuft noch. Warten Sie, bis er endet, oder stoppen Sie ihn.** Er läuft in einem anderen Fenster oder in einem Terminal.
- **Die Antworten in dieser Datei können nicht gelesen werden.** Sie ist beschädigt oder stammt von einer neueren Version von Modelshot. Aktualisieren Sie Modelshot, oder verschieben Sie die Datei an einen anderen Ort.
- **Das ist ein fertiger Snapshot, es gibt also nichts wiederherzustellen.** Öffnen Sie ihn wie jeden anderen. In einem Terminal liest ihn `modelshot inspect` mit seinem Namen.
- **Dieser Durchlauf wartet nicht mehr.** Er ist beendet, oder ein anderes Fenster hat ihn schon wiederhergestellt.

Eine andere Art von Datei ist der Antwortbogen. Das ist die Datei, die Sie für einen [manuellen Import](#manual-import) ausfüllen. Daneben liegt eine zweite Datei mit demselben Namen und der Endung `.private.json`, die Begleitdatei.

| Meldung | Was Sie tun können |
| --- | --- |
| **Der Antwortbogen braucht die Datei**, dann ein Name, der auf `.private.json` endet | Die Begleitdatei fehlt. Legen Sie sie neben den Antwortbogen, mit dem vollständigen Namen des Antwortbogens am Anfang, etwa `sheet.json.private.json`. |
| **und die private Begleitdatei im selben Ordner gehören nicht zusammen** | Die beiden Dateien stammen von verschiedenen Antwortbögen. Verwenden Sie das Paar, das zusammen gespeichert wurde. |
| **hat 11 statt 12 Einträge** | Ein Eintrag wurde entfernt oder hinzugefügt. Stellen Sie die ursprünglichen Einträge wieder her. |
| **Eintrag 2 (replay-002) des Antwortbogens passt nicht zu Frage, Prompt oder Versuch oder enthält eine Antwort über 32 KiB** | Stellen Sie die Frage dieses Eintrags und seinen Platz wieder her, oder kürzen Sie die Antwort. |
| **unbekanntes Feld** oder ein anderer Text mit einer Zeile und einer Spalte | An dieser Stelle ist ein Tippfehler, oft ein fehlendes Anführungszeichen oder Komma. |

Wenn Sie den Antwortbogen nicht reparieren können, bereiten Sie einen neuen vor. Derselbe [Seed](#seed) und dieselben Einstellungen ergeben dieselben Fragen. Sie können Ihre Antworten also hineinkopieren.

Beim Speichern einer Datei heißt **ist bereits vorhanden. Wählen Sie einen neuen Dateinamen, um das Original zu behalten** oder **Der Bericht ist bereits vorhanden. Wählen Sie einen anderen Dateinamen.**, dass es den Namen schon gibt. Modelshot ersetzt nie eine vorhandene Datei durch ein Ergebnis. Wenn hinter dem Namen eines Berichts **konnte nicht gespeichert werden** steht, folgt danach der Grund.

### Zwei Snapshots lassen sich nicht vergleichen

Ein Vergleich ist nur fair, wenn beide Snapshots dieselben Fragen auf dieselbe Weise gestellt haben. Sonst lehnt Modelshot ihn ab und zeigt, was abweicht.

Die Seite sagt dann **Diese Snapshots lassen sich nicht einander zuordnen, weil in ihnen nicht dieselben Fragen auf dieselbe Weise gestellt wurden.** In der Tabelle darunter steht in jeder Zeile **Gleich** oder **Weicht ab**:

| Zeile | Was übereinstimmen muss |
| --- | --- |
| **Antworten** | Beide **Simuliert** oder beide **Echt** |
| **Benchmark** | Derselbe Benchmark mit derselben Version, demselben Umfang, derselben Stufe und denselben Zusatzaufgaben |
| **Seed für wiederholte Fragen** | Dieselbe Zahl. Sie entscheidet, welche Fragen gestellt werden. |
| **Versuche** | Dieselbe Zahl von Versuchen für jede Frage |
| **Bewertungsregeln** | Dieselbe Version der Regeln, die die Punkte vergeben |

Was Sie tun können:

- Wenn **Antworten** abweicht, wählen Sie zwei Snapshots derselben Art. Eine Simulation sagt nichts über ein echtes Modell aus.
- Wenn eine andere Zeile abweicht, öffnen Sie den älteren Snapshot und wählen Sie [Erneut befragen](#recheck). Damit werden dieselben Fragen noch einmal gestellt, und der Snapshot, den Sie erhalten, passt dazu.

Das Modell und seine Einstellungen dürfen abweichen. Ein Vergleich nennt diese Unterschiede im Tab **Analyse** unter **Abweichende Einstellungen**. Siehe [Grenzen eines Vergleichs](#limits-of-a-comparison).

Wenn es keine Tabelle gibt, stammt eine der Dateien aus der ersten Version von Modelshot. Bei einer solchen Datei fehlt **Erneut befragen**. Nehmen Sie einen neuen Snapshot auf und verwenden Sie ihn als Vergleichsbasis. Wenn beide Dateien aus der ersten Version stammen, sagt die Seite **Öffnen Sie „Bericht exportieren“, um die beiden Beispiele im alten Format offline zu vergleichen.** Der Bericht vergleicht die beiden. Siehe [Bericht exportieren](#export-a-report). In einem Terminal vergleicht sie auch `modelshot compare`.

In einem Formular können Sie vor einem Durchlauf lesen:

- **Eine Simulation kann nicht mit einem echten Durchlauf verglichen werden.** Sie können diesen Snapshot trotzdem aufnehmen und lesen, aber nicht mit der festgelegten [Vergleichsbasis](#baseline) vergleichen.
- **Die Vergleichsbasis enthält echte Antworten. Eine Simulation kann sie nicht wiederholen.** Wählen Sie für diesen Zeitplan ein echtes Modell.
- **Die Vergleichsbasis ist eine Simulation. Nehmen Sie zuerst mit dem gewählten Anbieter (OpenAI) einen Snapshot auf und richten Sie dann dafür den Zeitplan ein.** Die Meldung nennt den Anbieter, den Sie gewählt haben. **Snapshot aufnehmen** öffnet das Formular mit Ihrem Modell.

Diese Meldungen erscheinen nur in einem Terminal, auf Englisch:

- **incompatible runs: simulation and real results cannot be combined** heißt, dass einer der beiden eine Simulation ist.
- **incompatible runs: use recheck to preserve replay seed, suite, repetitions and grader** hat dieselbe Ursache und dieselbe Abhilfe wie die Tabelle oben.
- **cannot compare different snapshot schemas** heißt, dass einer der beiden aus der ersten Version stammt.
- **no comparable replay answers. Regression check is inconclusive.** Die Fragen passen zusammen, aber kein Paar hat zwei Bewertungen. Die Prüfung ergibt deshalb nichts Eindeutiges.
- **observed a lower replay task score.** Der Score einer wiederholten Frage ist gesunken. Das ist das Ergebnis, das Sie mit `--fail-on-regression` verlangt haben, und kein Defekt.

### Ein Benchmark wird nicht angenommen

Was Sie korrigieren können, wenn Modelshot einen Benchmark abweist, den Sie schreiben, importieren oder herunterladen. Ein Benchmark ist eine Reihe von Fragen mit ihren erwarteten Antworten.

Während Sie einen Benchmark schreiben, nennt der [Benchmark-Editor](#benchmark-editor) das Problem neben dem Feld oder der Frage:

| Meldung | Was Sie tun können |
| --- | --- |
| **Geben Sie dem Benchmark einen Namen.** | Füllen Sie den Namen aus. Er braucht mindestens einen Buchstaben von A bis Z oder eine Ziffer. |
| **Wählen Sie mindestens eine Frage aus.** | Setzen Sie in der Liste ein Häkchen bei einer Frage, oder schreiben Sie eine. |
| **Ein Benchmark enthält höchstens 50 Fragen. Entfernen Sie einige.** | Verteilen Sie die Fragen auf zwei Benchmarks. |
| **Das fragt dasselbe wie Frage 3.** | Ändern oder entfernen Sie eine der beiden. |
| **Fügen Sie die richtige Antwort hinzu.** | Die [Prüfung der Antwort](#how-to-check-the-reply) braucht etwas zum Vergleichen. |
| **Das kann nicht als kurze Antwort geprüft werden. Schreiben Sie es in eine Zeile.** | Die gewählte Prüfung liest nur eine Zeile, und eine Antwort nur aus Zeichen kann mit einer leeren Antwort übereinstimmen. Kürzen Sie die Antwort, oder wählen Sie eine andere Prüfung. |
| **Kürzen Sie die Frage auf 96 KiB.** | Der Text ist zu lang. Die Grenzen sind 8 KiB für die Antwort, 4 KiB für die Erklärung und 1 KiB für jedes Kriterium. |
| **Schreiben Sie 3 bis 128 Varianten dieser Frage.** | Siehe [Mehrere Varianten einer Frage](#several-versions-of-a-question). |
| **Geben Sie an, was eine gute Antwort leisten muss.** | Eine Frage, die eine Person oder eine KI beurteilt, braucht 1 bis 12 Kriterien. |
| **Schreiben Sie die Antwort als JSON, etwa {"city": "Paris"}.** | Verwenden Sie 1 bis 12 benannte Felder in geschweiften Klammern. |
| **Ihre Bibliothek enthält diese Version bereits. Geben Sie eine andere an.** | Erhöhen Sie die Nummer. Siehe [Version und Herkunftsangaben](#version-and-credits). |
| **Füllen Sie die vier Herkunftsangaben aus, jede in einer Zeile.** | Autor, Bedingungen der Weiterverwendung, Quelle und wie Sie die Fragen ausgewählt haben. |

Ein KiB sind 1024 einfache Buchstaben. Buchstaben mit Akzent und andere Schriften brauchen mehr Platz.

Bei Fragen aus einer Tabelle:

- **Speichern Sie die Tabelle als CSV und wählen Sie diese Datei aus, oder kopieren Sie ihre beiden Spalten und fügen Sie sie in einen neuen Benchmark ein.** Modelshot liest die Datei eines Tabellenprogramms nicht direkt. CSV ist eine einfache Textform, die Tabellenprogramme speichern können.
- **Jede Zeile braucht eine Frage und ihre Antwort. Kopieren Sie beide Spalten zusammen.** Keine Zeile, die Sie eingefügt haben, hat beides.
- **Diese Datei ist größer als 1 MiB. Ein Benchmark enthält höchstens 50 Fragen, behalten Sie deshalb nur deren Zeilen.**

Siehe [Fragen aus einer Tabelle](#questions-from-a-spreadsheet).

Bei einer Benchmark-Datei nennt die Meldung die Datei, dann **ungültiger Benchmark:** und den Grund. Diese Wörter heißen nur, dass der Benchmark gegen eine Regel verstößt. Bitten Sie den Autor um eine korrigierte Datei, oder korrigieren Sie sie selbst:

| Meldung | Was sie heißt |
| --- | --- |
| **geben Sie einen Namen, eine Version und 1 bis 50 Einträge vom Typ „family“ an** | Der Name oder die Version fehlt, ist länger als 64 Zeichen oder hat andere Zeichen als Buchstaben, Ziffern, `-`, `_` und `.`, oder die Zahl der Fragen stimmt nicht. Ein Eintrag vom Typ „family“ ist eine Frage mit ihren Varianten. |
| **erwartet werden Schema 1 und eine eindeutige ID pro Frage** | Zwei Fragen haben dieselbe ID, oder eine neuere Version von Modelshot hat die Datei geschrieben. |
| **geben Sie Autor, Lizenz, Quelle und Auswahl jeweils in einer Zeile an** | Eine Herkunftsangabe ist leer oder hat einen Zeilenumbruch. |
| **doppelter Prompt oder ein leeres oder zu großes Feld** | Zwei Fragen sind gleich, ein Feld ist leer, oder ein Text ist zu lang. |
| **der Wert für „difficulty“ muss 1, 2 oder 3 sein** und Ähnliches | Das Thema, die Fähigkeit oder die Stufe einer Frage fehlt oder ist nicht erlaubt, oder die Zahl ihrer Varianten stimmt nicht. Eine Stufe ist 1, 2 oder 3. Entweder hat jede Frage eine Variante, oder jede Frage hat 3 bis 128. |
| **BBEH erfordert ein Manifest mit Version** | Die Datei enthält eine Frage, die als [kurze Antwort](#how-to-check-the-reply) geprüft wird, aber keine Herkunftsangaben. |
| **Freitextfragen brauchen 1 bis 12 ausdrückliche Kriterien** | Eine Frage zum Beurteilen hat keine oder zu viele Kriterien. |
| **json_fields erwartet ein Objekt mit 1 bis 12 benannten Feldern** | Die erwartete Antwort ist keine Liste benannter Werte. |
| **alle json_fields-Varianten einer „family“ müssen dieselben Feldnamen verwenden** | Die Varianten einer Frage haben in ihren erwarteten Antworten verschiedene Feldnamen. |
| **ausführbare Inhalte in Benchmark-Dateien werden nicht unterstützt** | Ein Benchmark darf nur Text enthalten, nie ein Programm. |
| **der SHA-256 der geteilten Benchmark-Datei stimmt nicht überein** | Die Datei wurde nach dem Speichern geändert. Holen Sie sich das Original noch einmal. |
| **Die Datei ist größer als das Limit von 4 MiB** | Die Datei ist zu groß. Teilen Sie sie in zwei Benchmarks auf. |

Bei einem Text wie **unbekanntes Feld**, **fehlendes Feld** oder **ungültiges JSON oder unerwarteter Feldtyp** stehen eine Zeile und eine Spalte. Er zeigt auf einen Tippfehler in der Datei. Eine Datei, die Ihren API-Schlüssel enthält, wird ebenfalls abgewiesen.

In Ihrer Bibliothek und auf dem Marktplatz:

- **Diese Datei kann nicht gelesen werden** kennzeichnet einen Benchmark in [Ihrer Bibliothek](#your-library), der beschädigt oder geändert wurde. Importieren Sie ihn noch einmal, oder laden Sie ihn noch einmal herunter.
- **Dieser Benchmark kann nicht verwendet werden: er weicht von dem in der Liste ab. Aktualisieren Sie die Liste und versuchen Sie es noch einmal.** Die Datei wurde geändert, nachdem die Liste gelesen wurde. Wählen Sie **Aktualisieren** auf der [Seite „Marktplatz“](#marketplace-page).
- **3 Benchmarks brauchen eine neuere Version von Modelshot.** Sie fehlen in der Liste. Die anderen funktionieren wie gewohnt.

Ein angenommener Benchmark hat die richtige Form. Das heißt nicht, dass seine erwarteten Antworten stimmen. [Probieren Sie also eine Antwort aus](#try-an-answer) und sehen Sie sich die [Vorschau](#preview-a-benchmark) an, bevor Sie ihn verwenden.
