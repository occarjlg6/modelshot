# French

Part of the [glossary of Modelshot](README.md).

## Rules

- Buttons and menu entries are in the infinitive (Enregistrer, Exporter le rapport). Instructions in sentences use the imperative with vous (Choisissez un modèle). A help text that says what a button does uses the third person (Renote les réponses enregistrées).
- Keep the article after a verb: Exporter le rapport, Ajouter une question. Labels, tabs, titles and column heads take no article: Référence, Compétence, Temps de réponse.
- Sentence case only: a capital for the first word and for names, never for each word, never after a colon. Accents stay on capitals: Échap, Étape, À juger.
- Narrow no-break space (U+202F) before ; ! ? and %, no-break space (U+00A0) before : and inside « », no-break space between a number and its unit (840 ms, 3 h, 36,0 pp). No space before a full stop, a comma or … .
- English text that is sent to models stays untouched, also its punctuation: « The answer is: … » has no space before the colon.
- Use the typographic apostrophe ’ everywhere, never the straight one.
- Tags agree with what they describe: masculine for an instantané (Partiel, Simulé), feminine for a réponse (Complète, Annulée, Non notée), feminine plural for the questions (Répétées, Nouvelles).
- Seven verbs that must not be swapped: retester (ask the model again), renoter (grade again without asking), noter (give points), juger and évaluer (a person or a model looks at an answer), vérifier (look over before sending), actualiser (read a list again). In the marketplace noter means giving stars; it never stands there beside the note of an answer.
- What the model did is qui a changé, never modifié, which would mean that someone edited it. Never write significatif, and never write that the model changed when the English does not.
- A name in a placeholder may start with a vowel (OpenAI, Anthropic, Ollama): build the sentence with à, par or avec, not with de, le or que just before {}. Write one full sentence for the singular and one for the plural.
- Never join two sentences with a comma and ‘donc’ (« L’index n’a pas pu être écrit, il est donc relu »). Use car, et … donc, or a colon.
- Buttons, fields and section titles are nouns or infinitives, never « ce que… », « comment… », « d’où… ». A field is ‘Source des questions’, not ‘D’où viennent les questions’.
- An empty list is ‘Aucun … pour l’instant’.
- The name of a button inside a sentence stands between « » exactly as on the button: choisissez « Actualiser ».
- False friends: chance is hasard, evidence is justification, to charge is facturer, credit is points, to support is prendre en charge. ‘5 of 6’ is 5 sur 6.

## Signs, numbers and dates

- Quotation marks: « … » with a no-break space (U+00A0) inside; for a quote inside a quote “…”
- Ellipsis: … (one character, U+2026), joined to the word before it: Importer les réponses…
- Percent: 66,7 % (decimal comma, narrow no-break space U+202F before the sign)
- Sizes of files: Ko, Mo, Kio, Mio with a no-break space (U+00A0) before them, never KB or MB
- Numbers: 1 204 (narrow no-break space U+202F between thousands; decimal comma: 0,50)
- Dates: 22 déc. 2026, 14:05 (no zero before the day, month in lower case; the first of the month may be written 1er)
- Months: janv., févr., mars, avr., mai, juin, juil., août, sept., oct., nov., déc.
- Time ago: il y a 3 h / il y a 2 jours (il y a 1 jour) / il y a 5 min / À l’instant (à l’instant inside a sentence)
- Keys: Ctrl, Maj, Échap, Entrée, Tab, Espace (arrow keys: ↑ ↓ ← →)
- Plural: singular for 0, 1 and every number below 2: 0 réponse, 1 réponse, 1,5 point; plural from 2 on

## Terms

| English | Term | Short form | Plural | Notes | Avoid |
| --- | --- | --- | --- | --- | --- |
| snapshot | instantané (m) |  | instantanés | Always a noun here. Tags beside it agree with it in the masculine: Partiel, Simulé. 'Nouvel instantané' (nouvel before a vowel), 'l’instantané', 'cet instantané'. | snapshot, capture, cliché, photo, image |
| capture (a snapshot) | prendre (un instantané) |  |  | One verb for 'capture' and 'take'. The button is 'Prendre l’instantané'; the label 'Captured' above a date is 'Pris le'. | capturer, réaliser, faire une capture, créer un snapshot |
| take a snapshot | prendre un instantané |  |  | Same verb as the button, so that the reader recognises it. In instructions: 'Prenez d’abord un instantané.' | capturer un snapshot, faire un instantané |
| baseline | référence (f) |  | références | Label and tag: 'Référence'. In a sentence 'la référence' or, at the first mention, 'l’instantané de référence'. Never use 'référence' for the right answer of a question: that is 'réponse attendue'. | baseline, ligne de base, base, point de départ |
| pin, unpin | épingler / désépingler |  |  | 'Épingler comme référence'. The bookmark icon keeps the same verb. | fixer, punaiser, détacher, marquer |
| latest | dernier (m) |  |  | Column or row label: 'Dernier' (short for 'dernier instantané'). In a sentence write 'le dernier instantané'. 'Baseline to latest' is 'De la référence au dernier instantané'. | plus tard, ultérieur, actuel, final |
| recheck | retester / nouveau test |  | nouveaux tests | Verb on buttons and titles: 'Retester', 'Retester un instantané'. 'Schedule rechecks' is 'Planifier de nouveaux tests': the action is a scheduler, not a reminder to the reader. The noun is 'nouveau test': the kind of a snapshot, 'répétées à chaque nouveau test'. 'Scheduled recheck' is 'Test planifié'. The noun never stands on a button, because it could be read as 'Nouvel instantané'. It always means asking the model again; grading again is 'renoter'. | revérifier, vérifier à nouveau, réévaluer, relancer, recontrôler, rejouer, retester régulièrement |
| Replay | Répétées (f) |  | répétées | Short label for the group 'questions répétées' and for its score: 'Répétées 66,7 %'. In a sentence always with the noun, lower case: '2 questions répétées sur 6', 'le score des questions répétées'. Feminine plural because it stands for 'questions'. Files and the command line keep Replay. | Replay, Rejeu, Relecture, Rediffusion, Rejouées |
| Fresh | Nouvelles (f) |  | nouvelles | Short label for the group 'questions nouvelles' and for its score: 'Nouvelles 83,3 %'. In a sentence with the adjective after the noun: 'les questions nouvelles', '2 questions nouvelles sur 6', 'une question nouvelle'. Before the noun it means one more question ('2 nouvelles questions') and is the button 'Nouvelle question' of the editor. Always shown beside 'Répétées', never alone as a title. Files and the command line keep Fresh. 'Replay and Fresh scores' is 'Scores « Répétées » et « Nouvelles »'. | Fresh, Fraîches, Récentes, Inédites, Actualités, nouvelles questions |
| track | groupe (m) |  | groupes | Row label: 'Groupe : Répétées'. Use 'groupe' only for the two groups 'Répétées' and 'Nouvelles'. 'Task group' is 'catégorie'. | piste, suivi, voie, série |
| run | exécution (f) |  | exécutions | While it goes on: 'Une exécution est déjà en cours', 'il reste 3 exécutions'. Once saved it is 'instantané'. Field 'Runs': 'Exécutions'. | run, course, session, lancement, tour |
| run (a benchmark, submissions, the example) | lancer |  |  | For the example, a benchmark or a run: 'Lancer l’exemple hors ligne'. For a program (Rust, code) use 'exécuter': 'N’exécuter les programmes Rust qu’avec des limites Docker vérifiées'. | courir, faire tourner, runner |
| benchmark | benchmark (m) |  | benchmarks | Masculine: 'un benchmark', 'votre benchmark'. The first use in the guide may explain it as a set of questions with known answers. | banc d’essai, référentiel, jeu de tests, étalon, comparatif |
| pack | fichier de benchmark (m) | benchmark | fichiers de benchmark | Where the sentence already speaks of files, 'benchmark' alone is enough: 'Importer un benchmark…'. 'Legacy pack' is 'Ancien fichier de benchmark'. | paquet, pack, lot |
| library | bibliothèque (f) |  |  | 'Votre bibliothèque', 'Ajouter à la bibliothèque'. | librairie, catalogue |
| collection | benchmark (m) |  | benchmarks | Shares the word of 'benchmark', the English says the same thing with an older word. 'New rotating collection' is 'Nouveau benchmark à variantes'. | collection, recueil |
| question | question (f) |  |  | The one word for question, task and problem of a benchmark. | interrogation, demande |
| task | question (f) |  | questions | Shares the word of 'question'; nothing is lost. 'Attempts per task': 'Essais par question'. 'Changes by task group': 'Écarts par catégorie', because the rows of that table are the categories (stats.rs). | tâche |
| problem | question (f) |  | questions | In the benchmark editor. Shares the word of 'question', which keeps 'problème' free for errors. | problème, exercice |
| answer | réponse (f) |  |  | The one word for answer, response and reply. Status words that describe it are feminine: Complète, Manquante, Annulée. 'changed answers' are 'réponses qui ont changé'. | solution |
| response | réponse (f) |  | réponses | Shares the word of 'answer'. Where the raw text must be told apart: 'réponse du modèle' or 'réponse brute'. | retour, restitution |
| reply | réponse (f) |  | réponses | Shares the word of 'answer'. When a sentence also names the expected answer, write 'la réponse du modèle'. As a verb: 'répondre'. | réplique |
| attempt | essai (m) |  | essais | 'Essais par question', 'essai 2'. Not 'tentative': that word belongs to requests sent again after a failure. | tentative, répétition, passage |
| prompt | prompt (m) |  | prompts | Masculine: 'ces prompts', 'le prompt envoyé au modèle'. | invite, invite de commande, instruction, requête |
| system prompt | prompt système (m) |  | prompts système | Instruction sent with every question. Same family as 'prompt'. | invite système, message système, prompt du système |
| score | score (m) |  |  | A percentage: '66,7 %'. 'scored lower' is 'score plus bas', 'scored higher' is 'score plus haut'. | note, résultat, notation |
| full credit | tous les points (m) |  |  | 'ont obtenu tous les points'. 'Below full credit' is 'Points perdus'; 'lost full credit' is 'n’ont plus tous les points'. 'No credit' is 'Aucun point'. | crédit complet, plein crédit, note maximale, sans faute |
| grade | note (f) |  | notes | The points of one answer. 'Pas de note', 'a perdu sa note'. The percentage is 'score'; in the marketplace 'note' is the stars that a user gives, see 'rating'. | grade, niveau, score, évaluation |
| to grade, grading, graded, ungraded | noter / notation / noté / non noté (f) |  |  | Agrees with 'réponse': '5/6 notées', 'Non notée'. 'Non notée' never means wrong. A memo for the author is 'remarque', not 'note'. | évaluer, classer, corriger, non classé, sans grade |
| graded coverage | réponses notées (f) |  |  | Label with a count: 'Réponses notées : 5/6'. 'Partial coverage' is 'Notation partielle'. 'bias the comparison' is 'fausser la comparaison'. | couverture, taux de couverture, graduée |
| partial | partiel (m) |  | partiels | Tag beside a snapshot, masculine: 'Partiel'. Feminine with other nouns: 'notation partielle'. | partial, incomplet |
| simulated, simulation | simulé / simulation (m) |  |  | Tag beside a snapshot, masculine: 'Simulé'. 'Scripted answers' are 'réponses écrites à l’avance'. | fictif, factice, émulé |
| criterion, criteria | critère / critères (m) |  | critères | 'Ajouter un critère'. One criterion is worth one point. | critérium, règle |
| rubric, written rubric | grille d’évaluation / réponse rédigée (f) | grille | grilles d’évaluation | 'Grille d’évaluation' is the list of criteria. 'Written rubric' as the name of a kind of question is 'Réponse rédigée', because the user chooses a kind of question there, not a grid. 'Written answer' is the same 'Réponse rédigée', plural 'Réponses rédigées'. | rubrique, barème écrit, rubrique écrite |
| expected answer | réponse attendue (f) |  | réponses attendues | Also in the plural: 'réponses attendues'. 'Correct answer' may be 'bonne réponse'. | réponse espérée, solution attendue |
| reference | réponse attendue (f) |  | réponses attendues | Shares the word of 'expected answer', because 'référence' is the baseline. The key name in JSON files stays as it is. For a free text the sample of the author, 'Reference answer', is 'Exemple de réponse attendue'. | référence, réponse de référence, corrigé |
| exact match | correspondance exacte (f) | texte exact |  | Name of a way to grade. In the list of ways to grade, 'Texte exact' is shorter and says the same. 'Exact reply' is 'Texte exact' as well: 'réponse exacte' means a correct answer in French. | match exact, coïncidence exacte, réponse exacte |
| format-only miss | erreur de forme (f) |  | erreurs de forme | '1 erreur de forme', '2 erreurs de forme', also as the tag. French opposes 'la forme' to 'le fond', so the word itself says that the content was right. The legend says 'contenu juste, format non respecté'. | raté de format, manque de format, échec de format, erreur de format (reads as a damaged file), format seul |
| unclear answer | réponse peu claire (f) | Peu claire | réponses peu claires | '1 peu claire', '2 peu claires'. The reply gives no single final answer, so it is not counted as right. | réponse ambiguë (a reply without any answer is not ambiguous), confuse |
| regrade (offline) | renoter (hors ligne) |  |  | Button: 'Renoter hors ligne'. No question is sent to the model; asking the model again is 'retester'. | réévaluer, retester, recorriger, reclasser |
| grader | règles de notation (f) |  |  | Row label for the version of the automatic rules. Not a person and not the judge model. | évaluateur, correcteur, noteur, gradeur |
| AI judge, judge model, to judge | juge IA / juger (m) |  | juges IA | 'Juger cette réponse', 'À juger', 'attendent votre jugement'. | arbitre, modèle d’évaluation, évaluateur IA |
| review an answer, human review, reviewer | évaluer une réponse / évaluation humaine / évaluateur (f) |  |  | Only for a person who grades an answer. 'Enregistrer l’évaluation'. For 'Reviewer name' prefer 'Évaluation faite par', which has no gender. Looking over a plan is 'vérifier', rating a benchmark is 'noter'. | réviser, revoir, relecteur, examiner, critique |
| evidence | justification (f) |  | justifications | The reasons that support a grade: 'Justification, obligatoire'. When it means the saved data of a report: 'Full evidence' is 'Détail complet'; 'Evidence saved in Snapshots' is 'Les données sont enregistrées dans Instantanés'. | évidence, preuve, témoignage |
| deterministic | déterministe |  |  | Always followed by its explanation: 'La même réponse obtient toujours le même score.' | déterminé, automatique |
| review (a snapshot or schedule before sending) | vérifier (avant l’envoi) |  |  | 'Vérifier l’instantané', 'Vérifier la planification', 'Vérifier les questions'. Same verb for 'check requests and limits'. | évaluer, réviser, examiner, revoir |
| authorize | autoriser |  |  | First person in the consent boxes: 'J’autorise l’envoi de… et le paiement de…'. Keep both parts, the sending and the payment, neither softer nor stronger. | accepter, permettre, habiliter, consentir |
| provider | fournisseur (m) |  |  | 'Changer de fournisseur', 'Erreur du fournisseur'. | prestataire, provider, hébergeur |
| model | modèle (m) |  |  | 'Changer de modèle'. Beware of 'modèle' in the sense of template: never use it so. | maquette |
| model identifier | identifiant du modèle (m) | ID du modèle | identifiants de modèle | 'Identifiant du modèle' as a label, 'un identifiant de modèle' in sentences. 'exact ID' is 'ID exact'. | identificateur, nom du modèle |
| cloud | cloud (m) |  |  | 'Dans le cloud', 'modèles dans le cloud'. | nuage, infonuagique, en ligne |
| local server | serveur local (m) |  | serveurs locaux | 'Votre serveur local'. | serveur en local |
| server address, endpoint | adresse du serveur / point de terminaison (f) | adresse |  | Use 'adresse du serveur' wherever the user types or reads the address. 'Point de terminaison' only in technical phrases such as 'compatible avec OpenAI'. | endpoint, terminal, point final |
| API key | clé API (f) |  | clés API | 'Collez votre clé OpenAI', 'Retirer la clé'. | clef API, clé d’API, jeton |
| password store | trousseau de mots de passe (m) | trousseau | trousseaux | 'Le trousseau est verrouillé', 'Déverrouiller'. On Windows give the name of the system: 'Gestionnaire d’identification Windows'. 'GNOME Keyring' keeps its name: the translation test requires it. | magasin de mots de passe, stockage de mots de passe, coffre-fort |
| request | requête (f) |  |  | One word for 'request' and for 'call' to the provider. | demande, appel, interrogation |
| Max requests, request cap | limite de requêtes (f) |  |  | The same words as the field label and in sentences. The limit of the provider is 'limite de débit'. | maximum requêtes, plafond de requêtes, quota |
| spending stop, stop after reported USD | seuil de dépenses / arrêt après ce coût communiqué (USD) (m) | arrêt après (USD) |  | 'Seuil', not 'limite' or 'plafond', because the last request may exceed it. 'reported' is 'communiqué par le fournisseur' for costs and tokens: 'Coût communiqué : 0,02 USD (partiel)', 'Non communiqué'. For a refusal it is 'signalé'. | plafond de dépenses, limite de dépenses garantie, budget maximal, coût rapporté, coût déclaré, non déclaré |
| charge, bill, billing | facturer, frais / facturer / facturation (m) |  | frais | 'Le fournisseur peut facturer des frais sur votre compte' (one bills a person or a service, not an account), 'entraîner des frais', 'rien n’est facturé'. 'Missing charges' are 'un coût qui n’est pas communiqué'. | charger, charges, débiter, prélever, facturer votre compte |
| limits | limites (f) |  | limites | Both senses, as in English: 'Limites' and 'Limites de cette comparaison'. | bornes, plafonds |
| output token cap | limite de tokens de sortie (f) | limite de sortie |  | Largest length of one answer. 'Output limit' is 'Limite de sortie'. | casquette, bouchon, plafond de jetons, longueur de sortie |
| token | token (m) |  | tokens | 'Tokens d’entrée', 'tokens de sortie', 'tokens de raisonnement'. | jeton, symbole |
| retries | nouvelles tentatives (f) | réessais | nouvelles tentatives | After a failure of a request. With a number in a sentence: '1 nouvelle tentative', '2 nouvelles tentatives'. The short form only for a narrow label ('Réessais', 'Réessais utilisés'), because it looks like 'essais'. Several answers to one question are 'essais'. | essais, reprises, relances, répétitions |
| timeout | délai d’attente (m) | attente max. |  | Setting, in seconds: 'Délai d’attente (s)', '30 s de délai d’attente'. As a status it is 'Délai dépassé'. | timeout, temps mort, temporisation, expiration |
| temperature | température (f) |  |  | Leave the word; the help text explains it. | créativité |
| top p | top p (m) |  |  | Name of a setting, not translated. Masculine if an article is needed. | p supérieur, noyau |
| reasoning effort | effort de raisonnement (m) | effort |  | 'Raisonnement', as in 'tokens de raisonnement'. | effort de réflexion, niveau de réflexion |
| seed | graine (f) |  | graines | Label: 'Graine'; where there is room 'Graine aléatoire'. 'Graine des questions répétées', 'Graine des questions nouvelles'. | semence, germe, valeur initiale |
| preset, benchmark size (Quick, Standard, Thorough) | préréglage / taille du benchmark (Rapide, Standard, Approfondi) (m) |  | préréglages | The three names are masculine, they stand for 'benchmark'. | preset, prédéfini, complet, minutieux |
| difficulty, level (easy, medium, hard, mixed) | difficulté / niveau (facile, moyen, difficile, mixte) (f) |  |  | After 'questions' in the feminine: '10 faciles, 10 moyennes, 10 difficiles'. | dur, médium, mélangé |
| extra tasks (Written rubric, Rust submission, Multi-file repair) | questions supplémentaires (Réponse rédigée, Programme Rust, Correctif multifichier) (f) |  | questions supplémentaires | The names stand for kinds of question. 'Correctif' is the word for a repair of software; 'réparation' reads as repairing damaged files, and 'correction' also means grading. | tâches extra, correction multifichier, réparation multi-fichiers, réparation multifichier |
| Rust submission | programme Rust (m) |  | programmes Rust | 'Les programmes Rust écrits par le modèle'. Use 'exécuter' for them. | soumission, envoi, remise |
| advanced settings | paramètres avancés (m) |  | paramètres avancés | Title of the section and menu entry. | réglages avancés, configuration avancée |
| settings | paramètres (m) |  | paramètres | One word for the options of the application and of a run. 'Settings that differ' is 'Paramètres différents'. | réglages, configuration, préférences |
| settings profile, saved model | profil de paramètres / modèle enregistré (m) | profil | profils | Short 'profil' once the context is clear. 'Modèles enregistrés' for the list. | modèle sauvegardé, configuration type |
| alias | alias (m) |  | alias | Invariable. The help text says 'un nom court choisi par vous'. | surnom, pseudo |
| save defaults | enregistrer comme valeurs par défaut | définir par défaut |  | On the button use the short form. To go back to them: 'Rétablir les valeurs par défaut'. | sauvegarder les défauts, enregistrer les défauts |
| manual import | import manuel (m) |  | imports manuels | The user copies the answers by hand. The handbook is 'guide', so 'manuel' has one meaning only in the application. | importation du manuel, import du guide |
| answer sheet | feuille de réponses (f) |  | feuilles de réponses | 'Préparer la feuille de réponses…', 'la feuille remplie'. | fiche de réponse, corrigé, copie |
| private companion file | fichier privé associé (m) |  | fichiers privés associés | It holds the expected answers. Always keep 'privé'. | fichier compagnon, fichier d’accompagnement |
| schedule | planification / planifier (f) |  | planifications | 'Démarrer la planification', 'Arrêter la planification', 'exécution planifiée'. 'planned' answers or questions are 'prévues', not 'planifiées'. | programmation, programme, calendrier, horaire, planning |
| interval | fréquence (f) |  |  | 'Corrigez la fréquence pour continuer', 'une toutes les 6 h'. For the allowed values say 'durée': 'une durée comme 30m, 6h ou 7d'. 'Intervalle' is kept for statistics. The field 'Every' is 'Fréquence' with '1 heure, 6 heures, 1 jour, 1 semaine'. Before a placeholder write 'fréquence : {every}', because 'toutes les' or 'tous les' depends on the unit. | intervalle, périodicité, délai |
| 95% interval, confidence interval | intervalle à 95 % / intervalle de confiance (m) |  | intervalles à 95 % | 'Intervalle exploratoire à 95 % : de {} à {}'. Never the bare word 'intervalle' without 95 % or 'de confiance'. 'Range within task' is 'Étendue par question', the statistical word, not 'intervalle' and not 'écart'. | fréquence, marge d’erreur, plage |
| compare, comparison | comparer / comparaison (f) |  |  | 'Comparer à la référence', 'Rapport de comparaison'. | comparatif, confronter |
| comparable | comparable (m) |  | comparables | '{n} instantanés comparables'. | compatible, équivalent |
| No clear change | Pas de changement net |  |  | Verdict: the difference may be random variation. It is not proof that nothing changed. 'Net' and not 'clair', which would sound like 'explained'. | Aucun changement, non significatif, non concluant |
| Change detected | Changement détecté |  |  | Verdict: the difference is larger than random variation usually explains. It speaks of the score, never of the model. | significatif, le modèle a changé, changement prouvé |
| chance, by chance alone | hasard / par le seul fait du hasard (m) |  |  | 'Random variation cannot be ruled out' is 'une variation aléatoire ne peut pas être exclue'. | chance, aléa, coïncidence |
| exact test (McNemar) | test exact / test exact de McNemar (m) |  | tests exacts | Title above the verdict and column of the table: 'Test exact'. Always with 'exact', so that it is not mixed up with 'nouveau test'. 'Nothing to test' is 'Rien à comparer'. | examen exact, test précis |
| 5% threshold | seuil de 5 % (m) |  |  | Label of a line in a chart. Do not add 'de signification' on the screen. | limite de 5 %, seuil significatif |
| pp (percentage points) | pp (points de pourcentage) (m) |  | pp | Number, no-break space, 'pp': '−36,0 pp'. Never 'pts' or 'points' alone, which are the points of a grade. | %, pts, points |
| answer map, every answer | carte des réponses / toutes les réponses (f) |  |  | 'Se déplacer dans la carte des réponses'. The title above the grid may be 'Toutes les réponses'. A sign of the map is 'signe'; selecting it is 'ouvrir la réponse'. | mappage, plan des réponses, grille |
| Changes by question | Changements par question |  |  | Title of the map in a comparison. For one snapshot: 'Toutes les réponses'. |  |
| skill | compétence (f) |  | compétences | 'Scores par compétence'. | habileté, skill, aptitude |
| category, topic | catégorie / sujet (f) |  | catégories | 'Tous les sujets'. 'Thème' is only the light or dark appearance. | thème, topic, rubrique |
| overview, analysis, details | Synthèse / Analyse / Détails (f) |  |  | Three tabs, no article, capital. 'Aperçu' is taken by the preview. | Aperçu, Survol, Vue générale |
| latency | temps de réponse (m) | latence |  | 'Temps de réponse : médiane {} ms, p95 {} ms'. | délai d’attente, retard |
| report, export | rapport / exporter (m) |  | rapports | 'Exporter le rapport', 'Rapport de comparaison'. | reporting, compte rendu |
| aggregate only, aggregate results | données agrégées uniquement / résultats agrégés (f) | données agrégées |  | Option for a report without prompts, answers or names. It keeps scores by category, counts and warnings, so 'totaux' would be wrong. The opposite option is 'Détail complet'. Never 'données anonymes', which promises more. | agrégat, agrégé seulement, totaux uniquement, résultats globaux, données anonymes |
| record | données du fichier (f) |  |  | Section title above provider, date, kind, integrity and path: 'Données du fichier'. 'A v2 record' is 'un instantané au format v2': the object keeps its one name. As a verb 'recorded' is 'enregistré': 'les réponses enregistrées'. | record, registre, dossier, enregistrement (reads as the act of saving, next to 'Enregistrer') |
| integrity, SHA-256 verified, checksum | intégrité / SHA-256 vérifié / somme de contrôle (f) |  |  | 'Digest' and 'fingerprint' are 'empreinte'. It says that the file is unchanged, not that its answers are right. | checksum, honnêteté, hachage vérifié |
| recover offline | récupérer hors ligne |  |  | Button after an interrupted run. The answers are saved, nothing is sent. | restaurer, recouvrer, rétablir |
| history, index | historique / index (m) |  |  | 'Reconstruire l’index', 'Inclure l’historique'. | histoire, indice |
| Complete | Complète (f) |  |  | Status of an answer, feminine because it stands for 'réponse'. Not a judgment: a complete answer may be wrong. | Complet, Terminé, Achevée |
| Missing | Manquante (f) |  |  | Status of an answer, feminine because it stands for 'réponse'. | Absente, Perdue, Fausse |
| Timeout | Délai dépassé (m) |  |  | Status. The setting is 'délai d’attente'. | Timeout, Expirée, Temps mort |
| Rate limited | Limite du fournisseur (f) |  |  | Status. Next to 'Limite atteinte' it says whose limit it is. In a sentence: 'Le fournisseur a refusé la requête en raison de sa limite de débit.' On its own 'débit limité' is what telephone companies say of a slow connection. | Taux limité, Limite atteinte, Débit limité, Trop de requêtes (could be the limit set by the user) |
| Transport error | Erreur réseau (f) |  | erreurs réseau | Status. The request failed before an answer arrived. Not 'erreur de connexion', which sounds like a failed sign in. | Erreur de transport, Erreur de connexion |
| Provider error | Erreur du fournisseur (f) | Erreur fournisseur |  | Status. 'Le fournisseur a renvoyé une erreur.' | Erreur de prestataire |
| Refused | Refus de répondre (m) | Refus |  | Status: 'Le fournisseur a signalé un refus.' Do not name who refused: the application also uses this status when a filter of the provider blocked the answer (provider.rs: refusal, content_filter, SAFETY). 'Refusée' alone could mean that the request was refused. | Refusée, Rejetée, Refus du modèle |
| Truncated | Tronquée (f) |  |  | Status of an answer, feminine because it stands for 'réponse'. Cut off at the output limit. | Tronqué, Raccourcie |
| Over the limit | Limite atteinte (f) |  |  | Status. Not sent, because the request or spending limit of the run was reached. | Au-dessus de la limite, Hors limite, Limite du fournisseur |
| Cancelled | Annulée (f) |  |  | Status of an answer, feminine because it stands for 'réponse'. The user stopped the run before this question. | Annulé, Abandonnée |
| Interrupted | Interrompue (f) |  |  | Status of an answer, feminine because it stands for 'réponse'. The run ended unexpectedly. | Interrompu, Arrêtée |
| Not sent | Non envoyée (f) |  |  | Status, feminine (question). Never sent, after an earlier failure. | Pas envoyé, Non transmise |
| Discarded | Supprimée (f) |  |  | Status of an answer, feminine because it stands for 'réponse'. The answer repeated a key, so its text was thrown away. | Écartée, Rejetée, Ignorée |
| Unconfirmed | Non confirmée (f) |  |  | Status of an answer, feminine because it stands for 'réponse'. The provider did not confirm that the answer is complete. | Inconfirmée, Incertaine |
| Invalid response | Réponse non valide (f) |  |  | Status. The reply could not be read as an answer. It says nothing about whether the content is right. | Réponse invalide, Réponse fausse, Mauvaise réponse |
| fixed (questions, benchmark) | fixe (m) |  | fixes | 'Questions fixes'; tag of a benchmark: 'Fixe'. | corrigé, fixé, figé |
| rotating (variants, benchmark) | à variantes |  |  | Tag of a benchmark: 'À variantes', the opposite of 'Fixe'. 'rotating variants' is 'variantes qui changent'. | rotatif, tournant, en rotation, aléatoire |
| variant, version of a question | variante / variante (f) |  | variantes | One word for 'variant' and 'version of a question', so that 'version' is only an edition of the benchmark or the application. 'Write several versions of each question' is 'Écrire plusieurs variantes de chaque question'. | version, variant |
| version (of a benchmark or the app) | version (f) |  |  | Numbered edition of a benchmark or of the application: 'Enregistrer une nouvelle version'. | édition, révision |
| draft | brouillon (m) |  |  | 'Supprimer le brouillon'. | ébauche, projet |
| credits, author, source | crédits / auteur / source (m) |  | crédits | Who made a benchmark. 'Crédits et licence'. Not the points of an answer. Where money is near, 'Auteur, source et licence' avoids the prepaid credit of a provider. | mérites, remerciements |
| license, reuse terms | licence (f) |  | licences | The field and every message about it. 'Terms' alone is 'conditions': those of the marketplace, 'conditions précédentes' of a file. | conditions de réutilisation, termes, license |
| validate | vérifier |  |  | 'Validate and preview' is 'Vérifier et afficher l’aperçu'. 'Valider' on a French button means 'confirm'. | valider, homologuer |
| preview | aperçu / afficher l’aperçu (m) |  | aperçus | 'Aperçu des questions sélectionnées'. | prévisualisation, preview, avant-première |
| explanation | explication (f) |  |  | Field of the editor: why the answer is right. Optional. | justification |
| marketplace | marketplace (f) |  | marketplaces | Feminine, with an article in sentences: 'Parcourir la marketplace', 'dans la marketplace'. Tab: 'Marketplace'. | place de marché, marché, boutique, magasin |
| download, downloads | télécharger / téléchargements (m) |  | téléchargements | 'Téléchargement…' while it goes on. | charger, téléverser |
| publish, publisher, published by | publier / personne qui publie / publié par (f) |  |  | Row label: 'Publié par', which avoids a noun for 'publisher'. The author of a benchmark ('auteur') may be someone else. | éditeur, auteur, diffuser, poster |
| rating, to rate, stars, comment on a benchmark (marketplace) | note / noter / étoiles / avis écrit (f) |  | notes | 'Votre note', 'Vos notes', '4,5 sur 5, 12 notes', 'Aucune note pour l’instant'. The button and the action are 'Noter', 'Publier ma note', 'Modifier ma note'. 'Avis écrit' is only the text that a user writes beside the stars: 'Avis écrit (facultatif)', 'Supprimer l’avis écrit…'. Where everything is deleted, name both: 'vos notes, vos avis'. The list is sorted by the average note, so 'avis' for the number would promise texts. | avis (for the stars), commentaire, évaluation, notation, critique, donner un avis |
| sign in, sign out, account | se connecter / se déconnecter / compte (m) |  |  | 'Se connecter avec GitHub'. | s’identifier, signer, ouvrir une session |
| built in | intégré (m) |  | intégrés | 'Benchmark intégré'; group title in the plural: 'Intégrés'. | incorporé, natif |
| offline | hors ligne |  |  | Invariable. 'Lancer l’exemple hors ligne'. | déconnecté, offline |
| example | exemple (m) |  |  | 'Lancer l’exemple hors ligne', 'L’exemple est simulé.' | échantillon, démo |
| tour, first steps | visite guidée / premiers pas (f) |  |  | 'Suivre la visite guidée', 'Terminer la visite'. The section for beginners is 'Premiers pas'. | tour, tutoriel, premières étapes |
| Tools | Outils (m) |  | outils | Name of a menu, no article. | Utilitaires |
| Manual | guide (m) |  | guides | 'Guide', 'Rechercher dans le guide', full name 'guide d’utilisation'. Not 'manuel', because 'import manuel' stands on the same screens. | manuel, mode manuel, notice |
| sidebar | barre latérale (f) |  |  | The bar on the left with the pages. | panneau latéral, volet |
| theme (System, Light, Dark) | thème (Système, Clair, Sombre) (m) |  |  | 'Thème clair', 'Thème sombre', 'Thème du système'. | sujet, mode nuit, foncé |
| keyboard shortcuts | raccourcis clavier (m) |  | raccourcis clavier | No 's' on 'clavier'. | raccourcis claviers, touches de raccourci |
| data folder | dossier de données (m) |  |  | Label of the path in the settings. | répertoire, classeur |
| private | privé (m) |  |  | Agrees with its noun: 'fichier privé'. It means: do not share. | confidentiel, personnel |
| dismiss | fermer |  |  | Closes a message, nothing is lost. | rejeter, ignorer, congédier, supprimer |
| discard, unsaved changes | supprimer / modifications non enregistrées |  |  | Data is lost: 'Supprimer le brouillon'. When leaving an editor: 'Supprimer les modifications non enregistrées ?'. | abandonner, ignorer, annuler, écarter |
| cancel | annuler |  |  | Leaves the dialog, nothing happens. Never beside another 'annuler' with a different meaning: stopping a run is 'arrêter'. 'Undo' after a question was removed is 'Annuler la suppression', never 'Annuler' alone. | abandonner, supprimer, fermer |
| problem (something went wrong) | problème (m) |  |  | Only for something that went wrong: 'Corrigez le problème ci-dessus pour continuer.' A question of a benchmark is never 'problème'. | souci, question, erreur fatale |
| release, releases page | version / page des versions |  |  |  |  |
| installer | programme d’installation |  |  |  |  |
| Interpreting score changes, How sure you can be | interpréter les écarts de score |  |  | Chapter of the guide and step of the tour. | degré de certitude, à quel point est-ce sûr, est-ce le hasard |
| report (a benchmark in the marketplace) | signaler |  |  | Never the word for the HTML report. |  |
| review (the page before sending) | vérification |  |  | 'Review before sending' is 'Vérification avant l’envoi'. A moderator who reviews a benchmark: 'examiner', 'après examen par un modérateur'. |  |
| Highest rated, Best rated | Mieux notés |  |  | An order of the list, beside 'Plus récents' and 'Plus téléchargés', all three without article. | meilleurs avis, les mieux notés |
| build from source | compiler à partir du code source |  |  |  |  |
| Passwords and Keys | Mots de passe et clés |  |  |  |  |
| checkpoint | fichier de reprise (m) |  |  | The file that lets a stopped run go on. |  |
| sandbox | bac à sable (m) |  |  | Where the program of an answer runs. |  |
| subject | élément testé (m) |  |  | What was tested: API, local model, simulation and so on. |  |
| group (statistics) | ensemble de questions (m) |  |  | 'Groupe' alone is Répétées or Nouvelles. In the manual, 'groupe' may also be the statistical group once the text has said how the questions are grouped. |  |
| running | en cours |  |  | Of a schedule. |  |
| spreadsheet | tableur / feuille de calcul |  |  | The program is the tableur, the document the feuille de calcul. 'Importer depuis un tableur', 'Coller depuis un tableur'. |  |
| changes (made by a person) | modifications |  |  | « Enregistrer les modifications ». Changement and a changé are for models, answers and scores. | changements |
| highlighted text | texte surligné |  |  | The background is coloured, not the letters. |  |
| read a list again, refresh | actualiser |  |  | 'Liste actualisée il y a 3 h', the word of the button 'Actualiser'. In a message: 'Actualisez la liste.' While it goes on: 'Chargement…'. | lue, lire de nouveau, lecture de la liste |
| Criteria, what a good answer must do | Critères (m) |  |  | The field of a question. 'Ajouter un critère', 'Supprimer le critère'. A criterion is 'rempli' or 'non rempli'. In a sentence without the field: 'les critères d’une bonne réponse'. | ce que doit faire une bonne réponse |
| grading method, how to check the reply | méthode de notation (f) |  | méthodes de notation | Field of a question: 'Réponse courte', 'Texte exact', 'Champs JSON', 'Réponse rédigée'. Page of a new benchmark: 'Réponses courtes', 'Réponses rédigées', 'Réponses JSON'. | mode de vérification, comment vérifier la réponse, jugée par moi |
| cut off | tronquée |  |  | In sentences too, as in the status: 'La réponse a été tronquée à la limite de sortie.' | coupée |
| left out (a line, a column of a pasted table) | ignorée |  |  | 'La première colonne est ignorée.' Out of a score it is 'exclue'. | laissée de côté |
| readable text (a key that is not encrypted) | en clair |  |  | 'La clé y serait stockée en clair.' | en texte lisible |
| view, see, read (button) | voir |  |  | 'Voir les réponses', 'Voir les changements', 'Voir toutes les questions'. 'Afficher' is for show and hide. 'Lire' only for texts: 'Lire les conditions'. | lire les réponses, consulter |
| sample question, first question | exemple de question (m) |  | exemples de questions | On the page of a benchmark in the marketplace. | première question, question type |
| caveats, before you conclude | points d’attention (m) |  |  | Section below a comparison. The general section of the analysis is 'Interprétation'. | avant de conclure, mises en garde |
| startup page, first page | page de démarrage (f) |  |  | 'Page affichée au démarrage.' | première page, page d’accueil |
| restore window size, remember the window | restaurer la taille de la fenêtre |  |  | Setting. | mémoriser la fenêtre |
| listing | fiche du benchmark (f) |  | fiches de benchmark | Title, description, language and topics in the marketplace. | présentation |
