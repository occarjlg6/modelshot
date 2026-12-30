# Guide de Modelshot

Appuyez sur F1 ou cliquez sur un point d’interrogation pour afficher l’aide contextuelle. Sous macOS, remplacez Ctrl par Commande dans les raccourcis indiqués.

## Démarrage

### Présentation

Modelshot pose vos questions à un modèle de langage, note les réponses et les enregistre sous forme de test. Un nouveau test un autre jour montre si le modèle répond moins bien, et à quelles questions.

Vos propres questions sont les mêmes à chaque test. Dans le terminal et dans les fichiers, un test s’appelle snapshot et un jeu de questions, benchmark.

Un score plus bas ne prouve pas que le modèle a changé. L’échantillonnage, les paramètres et les réponses manquantes influent aussi sur les scores. Voir [Interpréter les écarts de score](#interpreting-score-changes).

Modelshot mesure le modèle à travers l’API d’un fournisseur ou un serveur local. Il ne voit pas un changement qui ne touche qu’une application, comme Claude Code, Codex ou Antigravity, ou que son abonnement.

Les tests restent sur cet ordinateur. Les questions n’en sortent que si vous testez un modèle dans le cloud ou un serveur local qui les transmet. Voir [Données envoyées aux fournisseurs](#data-sent-to-providers).

### Démarrage rapide

Comparez deux tests simulés. L’exemple fonctionne hors ligne, sans compte ni clé API.

1. Sélectionnez **Voir un exemple** sur la page d’accueil ou dans **Menu**.
2. Lisez la première ligne : **Le modèle répond moins bien**. Avant, 22 réponses sur 25 étaient justes. Maintenant, 15 le sont.
3. Sélectionnez une question pour comparer les deux réponses à la bonne.

Les 25 questions portent sur les messages d’une boutique en ligne. **Statistiques** détaille le même résultat : le score passe de 91,7 % à 73,4 %, huit réponses justes deviennent fausses et une seule fait le chemin inverse, et le test exact indique **Changement détecté** (p = 0,039).

Pour tester un vrai modèle, sélectionnez **Ajouter un modèle** et suivez les [trois étapes](#new-check). Les fournisseurs cloud peuvent facturer le test.

Dans le terminal : `modelshot demo`.

### Visite guidée

La visite présente une comparaison simulée en huit étapes, sans envoyer de requête.

Lancez-la depuis la page d’accueil, depuis **Menu** ou depuis la [page Paramètres](#settings-page). Utilisez les touches fléchées pour avancer et Échap pour quitter. Vous retrouvez ensuite le test ouvert, le formulaire et le [test précédent](#earlier-check).

Les deux fichiers d’exemple sont enregistrés dans `examples`, dans le [dossier de données](#data-folder), et n’apparaissent pas dans votre liste de tests.

Dans le terminal : `modelshot demo` crée le même exemple.

### Premiers pas

Une liste sur la page de tous les tests : la visite, le premier test, sa première répétition et votre premier jeu de questions.

La liste disparaît au terme des quatre étapes ou dès le sixième test enregistré. Sélectionnez **Masquer** pour la fermer plus tôt. Pour la réafficher, activez **Premiers pas** sur la [page Paramètres](#settings-page).

Dans le terminal : `modelshot snapshot`, `modelshot recheck latest` et `modelshot benchmark new --out quiz.json`.

### Vos modèles

La page d’accueil affiche chaque modèle que vous avez testé, avec son dernier résultat.

Une carte compare le premier test du modèle au dernier : combien de réponses étaient justes **Avant** et combien le sont **Maintenant**, et si le [test exact](#interpreting-score-changes) détecte un changement. Sélectionnez la carte pour ouvrir le [résultat](#result), ou sa corbeille pour [supprimer le modèle](#delete-a-model).

**Ajouter un modèle** commence un [nouveau test](#new-check). Le bouton sous les cartes mène à [Tous les tests](#all-checks). Si vous avez posé d’autres questions au même modèle, ces tests ont leur propre carte.

Dans le terminal : `modelshot history`.

### Menu

Mène à tout ce qui n’est pas sur la page affichée : la recherche, tous les tests, les jeux de questions, la marketplace, la planification, la visite guidée, le guide et les paramètres.

Pendant un test que vous avez lancé, seul le guide est accessible. Les tests planifiés ne bloquent pas l’application, et la barre à côté du menu montre leur progression.

Si vous préférez une barre latérale toujours visible, changez la [navigation](#navigation).

Dans le terminal : `modelshot --help` affiche les commandes. L’application et le terminal utilisent les mêmes fichiers.

### Présentation de l’interface

La barre du haut contient le nom de l’application, qui mène à vos modèles, les flèches pour revenir en arrière et avancer, et le menu.

Ce qui sert moins souvent reste fermé jusqu’à ce que vous l’ouvriez :

- **Plus d’options**, dans un [nouveau test](#new-check), contient les limites, les paramètres des requêtes et d’autres questions.
- **Plus**, dans un [résultat](#result), contient la planification, les statistiques, les images et les rapports.
- Après l’enregistrement d’un fichier, **Afficher dans le dossier** ouvre son emplacement.

Quand la [barre latérale](#navigation) est affichée, un marque-page signale le [test précédent](#earlier-check), et **Planification** porte la mention **Active** tant qu’une planification est en cours.

Dans le terminal : `modelshot --help` affiche les commandes. L’application et le terminal utilisent les mêmes fichiers.

### Revenir en arrière et avancer

Parcourez les 50 derniers écrans de la session sans perdre les saisies ni les filtres. L’historique comprend les pages, les tests, les onglets et les sections du guide.

Utilisez les flèches à côté de Modelshot, Alt+Gauche et Alt+Droite, ou les boutons latéraux de la souris. Sous macOS, les touches sont Commande+Gauche et Commande+Droite. Dans un champ de texte, elles déplacent le curseur.

Revenir en arrière ne lance aucun test et ne rétablit aucune autorisation. La navigation est désactivée pendant les tests lancés manuellement et tant qu’une boîte de dialogue est ouverte.

### Recherche

Recherche parmi les pages, les paramètres, les tests, les modèles, les jeux de questions, les sections du guide et les réponses du test ouvert. Fonctionne hors ligne.

Appuyez sur Ctrl+K ou Ctrl+F, saisissez une partie du nom et validez avec Entrée. La recherche affiche le paramètre choisi sans le modifier ou exécute l’action sélectionnée. Elle n’envoie aucune question et n’autorise aucun test.

À partir de deux lettres, la recherche affiche jusqu’à 50 réponses du test ouvert.

Dans le terminal : `modelshot find SNAPSHOT WORDS` cherche dans les réponses, `modelshot history --search WORDS` dans les tests et `modelshot manual WORDS` dans l’aide.

### Aide contextuelle

Ouvre le guide à la section consacrée à un élément, sans activer cet élément.

- Survolez un point d’interrogation pour lire un résumé, ou cliquez dessus pour ouvrir la section.
- Maintenez Ctrl enfoncé pour encadrer les éléments qui disposent d’une aide, puis cliquez sur l’un d’eux.
- Appuyez sur F1 pour l’élément actif ou la page en cours.

Le guide s’affiche à côté de la page. En dessous d’environ 1 160 points de largeur, il se superpose à la page. Sélectionnez **Lire le guide entier** pour l’ouvrir en pleine page ou **Enregistrer en PDF…** pour l’exporter.

Dans le terminal : `modelshot manual WORDS`, ou `--help` après n’importe quelle commande.

### Fermeture de Modelshot

Modelshot demande confirmation avant de fermer si vous risquez de perdre un test, une planification ou du texte non enregistré.

Pendant un test, Modelshot attend la réponse à la requête en cours et l’enregistre. Sélectionnez **Fermer maintenant** pour quitter sans attendre. Les réponses déjà reçues peuvent être [récupérées](#interrupted-damaged-and-duplicate-files) au prochain démarrage.

> Une requête déjà envoyée à un fournisseur cloud peut quand même aboutir et être facturée.

La fermeture met fin à la [planification](#schedule) et efface de la mémoire les [clés API](#api-key) non enregistrées. Pour conserver les paramètres du formulaire, sélectionnez [Définir par défaut](#save-defaults).

Sous macOS, Commande+Q et la fermeture de session quittent l’application sans confirmation. Un jeu de questions non enregistré est restauré au prochain démarrage, mais pas les évaluations, les notes attribuées ni les signalements.

Dans le terminal : au premier Ctrl+C, Modelshot attend la fin de la requête en cours et enregistre les réponses. Appuyez de nouveau sur Ctrl+C pour quitter immédiatement.

### Glossaire

Termes qui ont un sens particulier dans Modelshot.

| Terme | Signification |
| --- | --- |
| Test | Les questions, les réponses, les paramètres et les notes d’un jour. Dans le terminal, snapshot. |
| Jeu de questions | Une liste de questions avec leurs réponses. Dans le terminal, benchmark. |
| [Avant](#earlier-check) | Le test auquel un résultat est comparé. Dans le terminal, baseline. |
| Juste | La réponse a obtenu tous les points de sa question, ce que le terminal appelle full credit |
| Fausse | La réponse a obtenu moins de points, même si elle est juste en partie |
| [Répétées](#replay-score) | Questions reprises mot pour mot à chaque test |
| [Nouvelles](#fresh-score) | Questions différentes à chaque test |
| [Réponses notées](#graded-coverage) | Part des réponses prévues qui ont une note |
| [Erreur de forme](#format-only-answers) | Bon contenu dans un format incorrect, compté comme faux |
| [Test exact, p](#interpreting-score-changes) | Probabilité d’une répartition au moins aussi déséquilibrée si gains et pertes étaient aussi probables |
| [Essai](#attempts-per-task) | Une réponse à une question |
| [Juge](#ai-judge) | Un modèle qui note les réponses rédigées |
| [Renoter](#regrade-offline) | Appliquer à nouveau les règles automatiques aux réponses enregistrées |
| [Graine](#seed) | Nombre qui détermine les questions générées |
| [Variante d’une question](#question-versions) | Une des formes du même problème |

## Tests enregistrés

### Tous les tests

Affiche les tests enregistrés avec leurs scores des questions répétées et nouvelles, du plus récent au plus ancien.

- Un score comme **4/6 notées** est incomplet et ne porte que sur les réponses notées. Un tiret signale qu’il n’y a aucune question de ce groupe.
- Le marque-page choisit le test auquel [les prochains sont comparés](#earlier-check). Ce test passe en tête de liste, et les autres lignes proposent **Comparer au test précédent**.
- L’icône de dossier [ouvre un fichier](#open-a-check-file) d’un autre dossier.

Pour supprimer un seul test, supprimez son fichier. Le chemin figure dans **Détails**, sous **Fichier**. Pour supprimer tous les tests d’un modèle, consultez [Supprimer un modèle](#delete-a-model). Modelshot ne peut pas restaurer les fichiers supprimés.

Dans le terminal : `modelshot history` affiche la liste des tests et `modelshot inspect SNAPSHOT` en affiche un.

### Supprimer un modèle

Retire un modèle de la page d’accueil et supprime les fichiers de tous les tests de sa carte.

Sélectionnez la corbeille de la carte, ou ouvrez le résultat et choisissez **Plus** › **Supprimer le modèle…**. Une boîte de dialogue indique combien de tests seront supprimés. Cette action est irréversible, et les fichiers ne passent pas par la corbeille du système.

- Les tests du même modèle avec d’autres questions ont leur propre carte et sont conservés.
- Les [modèles enregistrés](#saved-models), les jeux de questions, les clés API et les rapports exportés sont aussi conservés.
- Un modèle dont une [planification est active](#active-schedule) ne peut pas être supprimé. Arrêtez-la d’abord.

Dans le terminal : `modelshot delete MODEL` affiche les tests du modèle avec tous les jeux de questions. Ajoutez `--yes` pour les supprimer, ou `--benchmark NAME` pour choisir un seul jeu.

### Ouvrir un fichier de test

Ouvre un test situé dans n’importe quel dossier. Le fichier est d’abord vérifié et n’est jamais modifié.

Appuyez sur Ctrl+O, déposez le fichier sur la fenêtre ou passez son chemin à `modelshot-desktop`. Le dépôt de fichiers ne fonctionne pas sous Linux avec Wayland. La taille est limitée à 64 Mio.

Les fichiers ouverts ne sont pas ajoutés à la liste. Pour en ajouter un, copiez-le dans `snapshots`, dans le [dossier de données](#data-folder).

La vérification détecte un contenu modifié et recalcule les notes automatiques. Elle ne prouve ni qui a créé le fichier, ni que les réponses viennent d’un modèle. Voir [Un fichier ne s’ouvre pas](#a-file-does-not-open).

Dans le terminal : `modelshot inspect FILE`.

### Historique des scores

Trace les scores des questions répétées et nouvelles dans le temps. Il faut au moins deux tests complets et comparables.

Les tests d’une série ont en commun le fournisseur, le modèle, les paramètres, le jeu de questions, le nombre d’essais et les règles de notation. Modifier le délai d’attente ou la limite de requêtes démarre une nouvelle série. L’historique exclut les tests partiels, récupérés, évalués ou renotés.

Les points sont espacés régulièrement, dans l’ordre des tests, sans tenir compte du temps écoulé. Sélectionnez un point pour ouvrir son test.

Dans le terminal : `modelshot trend`, ou `modelshot trend SNAPSHOT` pour une autre série.

### Test précédent

Le test auquel les nouveaux sont comparés. C’est aussi celui que répète une nouvelle planification.

Un résultat l’appelle **Avant**. Modelshot le choisit de lui-même : [Retester](#check-again) compare au test qu’il répète. Pour en choisir un autre, sélectionnez le marque-page dans **Tous les tests** ou au-dessus d’un test ouvert. Ce choix ne modifie pas le fichier, et une planification active garde le test avec lequel elle a commencé.

- Un test partiel peut fausser toutes les comparaisons. Préférez un test complet.
- Un fichier situé hors du dossier de données ne reste choisi que jusqu’à la fermeture de Modelshot.
- Si le fichier est déplacé, modifié ou supprimé, aucun test n’est choisi.

Dans le terminal : `modelshot baseline SNAPSHOT` le choisit, `modelshot baseline` l’affiche et `modelshot baseline --clear` n’en laisse aucun.

### Étiquettes Simulé et Partiel

Écrivez vos propres questions et la réponse qui compte comme juste pour chacune. Chaque test pose les mêmes.

| Étiquette | Signification |
| --- | --- |
| **Simulé** | Réponses préparées, et non celles d’un vrai modèle. Aucune comparaison possible avec des tests réels. |
| **Partiel** | Au moins une réponse prévue n’a pas de note. Le score porte sur les autres et peut être biaisé dans un sens comme dans l’autre. |
| **Récupéré** | Enregistré à partir d’un test interrompu dont toutes les réponses sont notées. |

Pour trouver ce qui manque, ouvrez **Réponses** et sélectionnez **Non notées**. Modelshot ne peut pas reposer uniquement ces questions. Corrigez la cause et retestez.

Dans le terminal : ces étiquettes s’affichent `SIMULATED` et `PARTIAL`.

### Tests interrompus, fichiers endommagés ou en double

La page de tous les tests signale ceux qui sont inachevés, les fichiers dont la vérification échoue et les copies d’un même test.

- **Un test a été interrompu** : les réponses reçues sont dans un fichier `.pending`. **Récupérer hors ligne** en fait un test sans rien envoyer. La première requête restée sans réponse a pu être facturée.
- **Fichier endommagé** : le fichier est endommagé, a été modifié, dépasse 64 Mio ou vient d’une version plus récente. Il reste sur le disque, mais pas dans la liste. [Ouvrez-le](#a-file-does-not-open) pour voir l’erreur exacte.
- **Fichiers en double comptés une seule fois** : ouvrez la ligne pour voir les chemins.

Si le test se poursuit dans une autre fenêtre ou un autre terminal, attendez qu’il se termine ou arrêtez-le avant de lancer la récupération.

Dans le terminal : `modelshot history` affiche ces fichiers et `modelshot recover FILE` récupère un test.

## Tester un modèle

### Nouveau test

Pose vos questions à un modèle et enregistre les réponses. Il comporte trois étapes.

1. **Modèle** : choisissez le [fournisseur](#provider) et le [modèle](#model-identifier), et collez la [clé API](#api-key) s’il en faut une.
2. **Questions** : écrivez [vos questions](#your-questions) avec leurs bonnes réponses, ou choisissez-en d’autres dans **Plus d’options**.
3. **Tester** : acceptez ce qui est envoyé et ce que cela peut coûter, puis sélectionnez **Tester maintenant**.

Rien n’est envoyé avant la dernière étape. **Plus d’options** contient les [limites](#review-requests), les [paramètres des requêtes](#advanced-settings) et [Définir par défaut](#save-defaults). Les numéros en haut permettent de revenir à une étape.

Pour le premier test d’un modèle cloud, fixez la [limite de requêtes](#max-requests) à 2. Modelshot envoie au plus deux requêtes, nouvelles tentatives comprises. Les deux peuvent être facturées. Le test est **Partiel**.

Pour répéter un test antérieur, utilisez [Retester](#check-again).

Dans le terminal : `modelshot snapshot`.

### Vos questions

Les questions que pose Modelshot et la réponse qui compte comme juste pour chacune. Tous les tests posent les mêmes.

Saisissez une question et sa réponse sur chaque ligne, ou copiez deux colonnes d’un tableur et collez-les dans le premier champ. **Utiliser 25 questions d’exemple** remplit la liste avec des questions pour essayer. Un jeu de questions en contient 50 au maximum.

- Demandez une seule réponse courte : un nombre, un mot ou une option. La règle [Réponse courte](#grading-method) la compare.
- Donnez toutes les informations dont le modèle a besoin. Il ne voit que la question.
- Avec moins de 6 questions, tout changement peut être dû au hasard. Avec 25, seules les fortes baisses se remarquent.

Les questions sont enregistrées dans [votre bibliothèque](#your-library) au lancement du test. Pour les changer ensuite, ouvrez le résultat et sélectionnez **Plus** › **Modifier les questions**. D’autres questions commencent une nouvelle série, car seuls des tests avec les mêmes questions sont comparables.

Pour des questions à plusieurs valeurs, des réponses rédigées ou des variantes, utilisez l’[éditeur de jeux de questions](#question-set-editor).

Dans le terminal : `modelshot benchmark new --out quiz.json`, puis `modelshot benchmark save quiz.json`.

### Fournisseur

Le service ou le programme qui exécute le modèle. Il détermine où vont les questions et qui peut les facturer.

| Fournisseur | S’exécute | Nécessite |
| --- | --- | --- |
| **Anthropic** (Claude), **OpenAI**, **Google Gemini** | Dans le cloud | [Clé API](#api-key) |
| **OpenRouter** | Dans le cloud, sur les serveurs d’autres fournisseurs | [Clé API](#api-key) |
| **Ollama** | Sur cet ordinateur | Un serveur actif et un modèle installé |
| **Serveur local** | Sur cet ordinateur | Un serveur avec une API compatible OpenAI qui accepte les requêtes sans clé |
| **Simulation** | Sur cet ordinateur | Rien. Les réponses sont [préparées](#simulated-responses). |
| **Import manuel** | N’importe où | [Des réponses que vous recueillez](#manual-import) |

Si vous changez de fournisseur, le jeu de questions et les paramètres des requêtes sont conservés. Vous devez renouveler votre autorisation. Seul OpenRouter peut communiquer le coût par requête.

OpenRouter a été testé avec de vrais modèles. Les connexions directes à Anthropic, OpenAI et Google Gemini n’ont été testées qu’avec des réponses préparées.

Dans le terminal : `modelshot snapshot --provider NAME`, avec `ollama`, `compatible`, `openai`, `openrouter`, `anthropic`, `gemini` ou `mock`.

### Clé API

Authentifie les requêtes auprès d’un fournisseur cloud. Modelshot n’envoie la clé qu’à ce fournisseur et ne l’écrit jamais dans ses propres fichiers.

Pour définir une clé, sélectionnez **Obtenir une clé**, créez-en une chez le fournisseur et collez-la dans le champ. Un abonnement à un chat ne donne pas forcément accès à l’API. La clé reste en mémoire jusqu’à ce que vous sélectionniez **Retirer la clé** ou fermiez Modelshot, sauf si vous l’[enregistrez](#remember-a-key).

La clé peut aussi provenir d’une variable d’environnement : `ANTHROPIC_API_KEY`, `OPENAI_API_KEY`, `GEMINI_API_KEY` ou `OPENROUTER_API_KEY`. Celle du champ est prioritaire. Les fichiers `.env` ne sont pas lus.

**Clé prête** indique que vous avez fourni une clé. **Clé acceptée** confirme que le fournisseur a renvoyé la liste des modèles.

> Saisissez votre clé uniquement dans le champ prévu. Modelshot enregistre les noms de modèles et les prompts système dans le test et ne détecte pas toutes les clés.

Dans le terminal : `modelshot snapshot --key-from ask` demande la clé. Sinon, la variable d’environnement est utilisée en premier, puis la clé enregistrée.

### Conserver une clé

Enregistrez la clé dans le trousseau du système pour la réutiliser après la fermeture de Modelshot.

| Système | Trousseau |
| --- | --- |
| Windows | Gestionnaire d’identification Windows |
| Linux | GNOME Keyring, protégé par un mot de passe |
| macOS | Non pris en charge. Utilisez une variable d’environnement. |

Cochez **Enregistrer cette clé de manière sécurisée dans …** sous la clé. Dans l’application, une clé enregistrée est prioritaire sur une variable d’environnement. Décochez la case pour supprimer la copie enregistrée.

> D’autres programmes exécutés sous votre compte peuvent avoir accès au trousseau. N’enregistrez pas de clé sur un compte partagé.

Sous Linux, Modelshot vérifie que le fichier du trousseau est chiffré avant d’enregistrer. Si le trousseau est verrouillé, sélectionnez **Déverrouiller**. S’il n’a pas de mot de passe ou n’est pas disponible, la clé ne sert que pour cette session.

Dans le terminal : `modelshot key save PROVIDER`, `modelshot key list` et `modelshot key forget PROVIDER`.

### Identifiant du modèle

Le nom exact du modèle dans l’API du fournisseur. Il peut différer du nom affiché dans une application de chat.

- **OpenRouter** utilise `VENDOR/MODEL`.
- **Google Gemini** utilise le nom sans `models/`.
- **Ollama** et **Serveur local** utilisent le nom du modèle installé.

Sélectionnez **Charger les modèles** pour choisir dans une [liste](#model-list). Un nom absent de la liste est envoyé tel quel. S’il est faux, la requête échoue avec **Erreur du fournisseur**.

Un alias peut désigner plus tard un modèle plus récent. Le test enregistre aussi le modèle et la version communiqués par le fournisseur.

Longueur : de 1 à 256 octets.

Dans le terminal : `modelshot snapshot --provider ollama --model llama3.2`.

### Liste des modèles

Récupère la liste des modèles sans envoyer aucune question du jeu. Les fournisseurs cloud reçoivent la clé API.

Sélectionnez **Charger les modèles**, saisissez du texte pour filtrer et appuyez sur Entrée. La liste reste en mémoire jusqu’à ce que la clé ou l’adresse change.

- **Obsolète** et **Retrait** signalent des modèles qui peuvent cesser de répondre. Survolez la mention pour voir la date.
- **Autres usages (images, son, lots)** regroupe les modèles probablement inadaptés aux questions textuelles.
- Une clé peut donner accès à un modèle sans permettre de lister les modèles. Saisissez alors l’identifiant.

Cette requête ne compte pas dans la [limite de requêtes](#max-requests). Les fournisseurs n’indiquent pas si elle est gratuite.

Dans le terminal : `modelshot models --provider PROVIDER`, avec `--allow-remote` pour un fournisseur cloud.

### Modèles enregistrés

Chaque entrée contient le fournisseur, l’identifiant du modèle et l’adresse du serveur. Les clés API en sont exclues.

Sélectionnez **Enregistrer ce modèle** sous l’identifiant et **Choisir un modèle enregistré** au-dessus des fournisseurs. **Gérer…** ouvre la liste pour renommer ou supprimer des entrées. Les tests existants ne changent pas.

La liste contient jusqu’à 200 modèles et est enregistrée en clair dans `saved.json`, dans le [dossier de données](#data-folder).

Dans le terminal : `modelshot saved model list` et `modelshot snapshot --saved-model NAME`.

### Réponses simulées

Des réponses prédéfinies permettent de tester la notation sans interroger de modèle.

| Choix | Résultat | Nom dans le terminal |
| --- | --- | --- |
| **Toutes correctes** | Toutes les réponses sont justes | `mock:perfect` |
| **Certaines incorrectes** | Deux réponses sur six sont fausses | `mock:regressed` |
| **Certaines manquantes** | Deux réponses sur six manquent. Le test est **Partiel**. | `mock:flaky` |

Quand vous répétez l’exemple hors ligne, **Modèle d’exemple** redonne les réponses préparées de l’exemple.

Dans le terminal : `modelshot snapshot --model mock:regressed`.

### Taille du jeu de questions

Le nombre de questions intégrées. Un plus grand nombre révèle des écarts plus faibles, mais le test dure plus longtemps et peut coûter davantage.

| Taille | Répétées et nouvelles | Entrée, environ |
| --- | --- | --- |
| **Rapide** | 6 et 6 | 14 000 tokens |
| **Standard** | 25 et 25 | 95 000 tokens |
| **Approfondi** | 50 et 50 | 240 000 tokens |

Utilisez **Rapide** pour essayer une connexion. Avec les six questions par groupe proposées par défaut, aucun score n’a d’intervalle à 95 %. Le test exact n’atteint son seuil que si les six réponses répétées passent de justes à fausses, ou toutes les six dans l’autre sens.

Les questions portent sur la programmation, les mathématiques, le raisonnement, le respect des consignes et le contexte. Elles sont générées sur cet ordinateur à partir d’une [graine](#seed).

Choisissez la taille dans **Plus d’options**, à la deuxième étape d’un [nouveau test](#new-check). Un test répété garde la taille du premier.

Dans le terminal : `modelshot snapshot --preset standard`, ou `--pack NAME` pour votre propre jeu de questions.

### Paramètres avancés

Limites des requêtes, paramètres de génération et options des questions. La liste dépend du fournisseur et du jeu de questions.

Les [questions supplémentaires](#extra-tasks) et la [difficulté](#difficulty) concernent les questions intégrées. L’[effort de raisonnement](#reasoning-effort) concerne toutes les connexions sauf Google Gemini. Les tests répétés ou planifiés gardent les questions et n’affichent donc que les paramètres des requêtes.

Un contour rouge signale une valeur non valide. Les décimales acceptent le point ou la virgule.

Dans le terminal : `modelshot snapshot --help` affiche tous les paramètres.

### Questions supplémentaires

Chaque option ajoute aux questions intégrées une question répétée et une question nouvelle du type choisi.

| Question | Le modèle doit | Notation |
| --- | --- | --- |
| **Réponse rédigée** | Expliquer un règlement en texte libre | [Une personne ou un juge IA](#review-an-answer) |
| **Programme Rust** | Écrire un programme Rust | Des tests dans un [conteneur](#code-execution) |
| **Correctif multifichier** | Corriger deux erreurs dans trois fichiers | Règle automatique, sans exécuter de code |

Une réponse sans note suffit pour que le test porte la mention **Partiel**. Chaque question supplémentaire forme un groupe à elle seule. Si ce groupe entre dans la [comparaison des questions nouvelles](#fresh-score), aucun intervalle n’est calculé.

Dans le terminal : ajoutez `--writing`, `--code` ou `--repository` à `modelshot snapshot`.

### Difficulté

Les niveaux élevés utilisent des listes plus longues, davantage de règles et des documents plus longs.

**Mixte** combine les trois niveaux. Si les scores restent proches de 0 % ou de 100 %, choisissez un autre niveau pour rendre les écarts visibles. Une seule question de niveau 3 peut compter 32 000 tokens d’entrée. Au niveau 3, **Rapide** en compte environ 64 000 au lieu de 14 000.

Par défaut : **Mixte**. Valeurs : **Mixte**, 1, 2 ou 3. Seuls des tests de même difficulté sont comparables.

Dans le terminal : `modelshot snapshot --difficulty 2`.

### Essais par question

Chaque essai fait l’objet d’une requête distincte. Le score de la question correspond à la moyenne des scores des essais notés.

Les essais montrent à quel point les réponses varient à paramètres identiques. Ils multiplient les requêtes : avec 3 essais, **Rapide** en envoie 36 au lieu de 12. Le test exact n’est disponible qu’avec un seul essai.

Par défaut : 1. Plage : de 1 à 10.

Dans le terminal : `modelshot snapshot --repeats 3`.

### Graine

Détermine les questions générées. La graine n’est pas envoyée au modèle et ne rend pas ses réponses reproductibles.

Si le champ est vide, Modelshot utilise la date et l’heure actuelles. La même graine reproduit les mêmes questions à taille, difficulté, questions supplémentaires et version du générateur identiques.

Lors d’un nouveau test, **Graine des questions nouvelles** laisse les questions répétées intactes. Pour éviter de reprendre des questions antérieures, Modelshot peut remplacer la graine et consigne alors les deux valeurs.

Par défaut : **Automatique**. Plage : nombres entiers de 0 à 18446744073709551615.

Dans le terminal : `modelshot snapshot --seed 42`.

### Profils de paramètres

Un profil regroupe les paramètres de requête à réutiliser avec plusieurs modèles.

Un profil contient les paramètres [Limite de sortie](#output-token-cap), [Limite de requêtes](#max-requests), [Réessais](#retries), [Délai d’attente](#timeout), [Température](#temperature), [Top p](#top-p), [Effort de raisonnement](#reasoning-effort) et, si vous l’incluez, le [prompt système](#system-prompt). Il ne contient ni le modèle, ni le jeu de questions, ni le seuil de dépenses, ni aucune clé.

Sélectionnez **Enregistrer comme profil…** pour conserver les paramètres actuels. Lorsque vous appliquez un profil, les paramètres omis reprennent leur valeur par défaut, sauf le prompt système et le seuil de dépenses. Renouvelez ensuite votre autorisation.

> Si un profil contient des instructions pour le modèle, elles sont envoyées avec chaque requête et enregistrées dans chaque test.

L’application et le terminal partagent jusqu’à 200 profils dans `saved.json`.

Dans le terminal : `modelshot saved profile list` et `modelshot snapshot --saved-profile NAME`.

### Adresse du serveur

L’adresse d’Ollama ou de votre serveur local. Elle doit désigner cet ordinateur.

Seul `http` est accepté. Par défaut : `http://127.0.0.1:11434` pour Ollama et `http://127.0.0.1:8080` pour le serveur local. Indiquez un autre port sous la forme `http://127.0.0.1:1234`, sans chemin tel que `/v1`. `localhost` et `[::1]` fonctionnent aussi.

Sélectionnez **Charger les modèles** pour tester la connexion.

Dans le terminal : `modelshot snapshot --endpoint URL`.

### Limite de sortie

La longueur maximale d’une réponse, en tokens. Une réponse qui atteint la limite est tronquée et n’est pas notée.

Certains fournisseurs comptent le raisonnement interne dans les tokens de sortie. Avec une limite basse, les réponses d’un modèle qui raisonne peuvent être tronquées ou vides. Relever la limite peut augmenter le coût par requête. Avec Ollama, il faut aussi plus de mémoire, car le contexte doit pouvoir contenir toute la réponse.

Par défaut : 4 096. Plage : de 1 à 32 768.

Dans le terminal : `modelshot snapshot --max-output-tokens 8192`.

### Réessais

Modelshot peut renvoyer une requête après une erreur de connexion ou de serveur, ou un délai dépassé. Une réponse fausse ne déclenche jamais de réessai.

> Chaque nouvelle tentative peut être facturée et compte dans la [limite de requêtes](#max-requests).

Modelshot attend 0,5, 1 et 2 secondes, ou plus si le fournisseur le demande. S’il demande plus de 30 secondes ou plus que le [délai d’attente](#timeout), le test s’arrête. [Arrêt après ce coût communiqué (USD)](#stop-after-reported-usd) désactive les nouvelles tentatives.

Une limitation de débit ne demande aucun réessai : le test [attend, puis continue](#check-progress).

Par défaut : 0. Plage : de 0 à 3.

Dans le terminal : `modelshot snapshot --retries 2`.

### Délai d’attente

Durée maximale d’attente en secondes. Passé ce délai, la requête reste sans réponse et sans note.

Augmentez ce délai si le modèle met du temps à raisonner ou à se charger en local. Même après expiration du délai, le fournisseur peut traiter et facturer la requête.

Par défaut : 90. Plage : de 1 à 900.

Dans le terminal : `modelshot snapshot --timeout-seconds 180`.

### Température

Règle la variabilité des réponses. Une valeur basse donne des réponses plus constantes, mais 0 ne garantit pas des réponses identiques.

Laissez le champ vide pour utiliser la valeur du fournisseur. Certains modèles refusent ce paramètre. Gardez la même valeur d’un test à l’autre, car elle peut changer les scores.

Par défaut : non envoyée. Plage : de 0 à 2, ou de 0 à 1 pour Anthropic.

Dans le terminal : `modelshot snapshot --temperature 0`.

### Top p

Limite l’échantillonnage aux tokens les plus probables dont les probabilités cumulées atteignent cette valeur.

Laissez le champ vide pour utiliser la valeur du fournisseur. Certains modèles refusent ce paramètre ou sa combinaison avec la [température](#temperature).

Par défaut : non envoyé. Plage : de 0 à 1.

Dans le terminal : `modelshot snapshot --top-p 0.9`.

### Effort de raisonnement

Règle l’effort que le modèle consacre au raisonnement avant de répondre. Un niveau élevé allonge le délai de réponse et peut augmenter le nombre de tokens facturés.

**none** demande une réponse sans raisonnement. Elle est plus rapide et moins chère, et le score laisse en général plus de marge pour montrer un changement. Un test sans raisonnement ne peut pas montrer un changement qui ne touche que le raisonnement.

OpenAI, OpenRouter et le serveur local acceptent tous les niveaux. Ollama et Anthropic n’acceptent que **none**, et Google Gemini n’en accepte aucun. Un modèle peut refuser un niveau ou l’ignorer sans le signaler. Si des réponses sont tronquées, augmentez la [limite de sortie](#output-token-cap).

Par défaut : non envoyé. Valeurs : **none**, **minimal**, **low**, **medium**, **high** et **xhigh**.

Dans le terminal : `modelshot snapshot --reasoning-effort none`.

### Prompt système

Définit les instructions envoyées avant chaque question. Reprenez celles de votre application pour tester le modèle dans les mêmes conditions.

Les instructions peuvent changer les scores. Un prompt tel que « explique toujours ta réponse » contredit les questions qui n’attendent qu’un nombre. Le prompt ajoute des tokens d’entrée à chaque requête.

> Le prompt est enregistré en entier dans le test. N’y mettez ni clé ni données privées.

Quand vous changez de fournisseur, ce paramètre n’est pas envoyé tant que vous n’avez pas sélectionné **L’envoyer ici aussi**.

Par défaut : vide. Limite : 16 Kio.

Dans le terminal : `modelshot snapshot --system TEXT` ou `--system-file FILE`.

### Définir par défaut

Conserve les choix actuels comme valeurs par défaut des nouveaux tests, dans l’application et dans le terminal.

Sont enregistrés : le fournisseur, le modèle, l’adresse du serveur, la taille du jeu de questions, les questions supplémentaires, les essais et la limite de sortie.

Les autres paramètres, les clés API et les autorisations sont exclus. Un [profil](#settings-profiles) permet de conserver d’autres paramètres de requête.

Dans le terminal : `modelshot config --provider PROVIDER --model MODEL` les enregistre et `modelshot config` les affiche.

### Questions d’un test

Chaque requête contient une seule question, sans les réponses précédentes. Les questions répétées sont envoyées en premier, puis les nouvelles.

| Compétence | Exercice |
| --- | --- |
| **Itérateurs Rust** | Donner la sortie d’un programme |
| **Calcul avec des entiers** | Calculer un nombre |
| **Contraintes d’ordre** | Ordonner des lettres à partir d’indices |
| **Contraintes JSON** | Renvoyer en JSON une liste filtrée et triée |
| **Recherche en deux étapes** | Trouver une valeur en passant par deux tableaux |
| **Règlement fictif** | Appliquer des règles inventées à un cas |

**Plus d’options** › **Détails des requêtes et questions** montre les prompts exacts avant un test. Les réponses attendues restent masquées. Une planification ne peut montrer que les questions répétées, car les nouvelles sont choisies à chaque test.

Dans le terminal : `modelshot snapshot --dry-run --show-questions`.

### Données envoyées aux fournisseurs

Indique où vont les questions. Un fournisseur cloud ne les reçoit qu’une fois le test autorisé.

| Destination | Transmission des données |
| --- | --- |
| **Reste sur cet ordinateur** | Simulation. Rien n’est envoyé. |
| **Vous recueillez les réponses** | Import manuel. Modelshot n’envoie rien. |
| **Envoi à un serveur sur cet ordinateur** | Ollama ou serveur local. Le serveur peut transmettre les questions à un service cloud à l’insu de Modelshot. |
| **Envoi à Anthropic** ou un autre fournisseur | Connexion chiffrée avec le fournisseur. OpenRouter transmet les questions à un autre hébergeur. |

Une requête contient l’identifiant du modèle, une question, le prompt système et les paramètres de génération. Les réponses attendues, les règles de notation et les graines ne sont jamais envoyées au modèle testé. Le [juge IA](#ai-judge), lui, reçoit la réponse attendue et les critères.

Aucun serveur de Modelshot ne reçoit les questions, les réponses ou les clés d’un test. Pour les autres connexions, voir [Informations privées](#private-information).

Dans le terminal : repérez la ligne qui commence par `Goes to` dans la sortie de `modelshot snapshot --dry-run`.

### Exécution de code

Pour noter les programmes Rust générés par le modèle, Modelshot les exécute chacun dans un conteneur Docker isolé, sans réseau ni accès à vos fichiers.

> Les conteneurs partagent le noyau du système. L’isolation n’est donc pas totale. En cas de doute, laissez cette option désactivée.

Docker doit être installé sur cet ordinateur avec des conteneurs Linux. Modelshot ne télécharge pas l’image. Sous Linux ou macOS :

```sh
digest=996ea1f6b13cbc7c6af06cca5e109a178aadc9717bfcd58ca64240f9bbc15e7c
docker pull rust@sha256:$digest
modelshot sandbox
```

Sous Windows, écrivez l’empreinte juste après `sha256:`.

Cochez **N’exécuter les programmes Rust qu’avec des limites Docker vérifiées** avant chaque test. L’autorisation n’est jamais enregistrée. Sans elle, les programmes sont enregistrés sans être notés et ne peuvent plus être exécutés ensuite.

Limites : 1 processeur, 768 Mio de mémoire, 15 secondes de compilation et 3 secondes d’exécution. Une erreur du programme vaut zéro. Un délai dépassé ou une panne de Docker laisse la réponse sans note.

Dans le terminal : `modelshot sandbox` vérifie Docker et `modelshot snapshot --execute-code` autorise l’exécution pour un seul test.

### Import manuel

Note des réponses que vous recueillez ailleurs, par exemple dans une application de chat.

1. Choisissez **Import manuel** et un jeu de questions, puis sélectionnez **Préparer la feuille de réponses…**.
2. Envoyez chaque `prompt` de la feuille dans une nouvelle conversation.
3. Remplacez `null` dans `answer` par la réponse, sous forme de chaîne JSON : `\n` pour un saut de ligne, `\"` pour un guillemet et `\\` pour une barre oblique inverse.
4. Renseignez le champ **Nom du modèle**, sélectionnez **Importer les réponses…** et ouvrez la feuille.

```json
{
  "task": "replay-001",
  "attempt": 1,
  "prompt": "The question, already filled in",
  "answer": "First line\nSecond \"quoted\" line"
}
```

> Gardez le fichier `.private.json` à côté de la feuille. Il contient les réponses attendues : ne le donnez pas au modèle.

Laissez `null` en l’absence de réponse. Celle-ci prend le statut **Manquante** et reste sans note. Une chaîne vide compte comme une réponse fausse. Conservez les autres champs et l’ordre des entrées. Chaque réponse est limitée à 32 Kio.

Les imports manuels ne peuvent pas être planifiés. [Retester](#check-again) prépare une nouvelle feuille.

Dans le terminal : `modelshot prepare --out FILE` et `modelshot import FILE --model NAME`.

## Vérifier et lancer

### Vérification des requêtes

Ce qu’un test peut envoyer au maximum : les requêtes, les tokens de sortie et une estimation des tokens d’entrée. Ces chiffres figurent parmi les options de la dernière étape, et une planification les affiche avant de démarrer.

- **Requêtes** : questions × essais × (1 + réessais), sans dépasser la valeur de [Limite de requêtes](#max-requests).
- **Tokens de sortie** : requêtes × [limite de sortie](#output-token-cap).
- **Tokens d’entrée** : estimation pour le plan complet avec tous les réessais. Une limite de requêtes ne la réduit pas.

Pour une planification, les requêtes couvrent tous les tests, mais les tokens ne concernent qu’un seul test. Appliquez séparément les tarifs d’entrée et de sortie du fournisseur, puis multipliez le coût estimé d’un test par le nombre de tests.

**Détails des requêtes et questions** affiche les paramètres qui seront envoyés et les prompts complets. **Non définis** signale les paramètres laissés au fournisseur, dont les valeurs peuvent changer.

Dans le terminal : ajoutez `--dry-run` à `modelshot snapshot`, `modelshot recheck` ou `modelshot watch`. Avec `--show-questions`, les prompts s’affichent aussi.

### Limite de requêtes

Le nombre maximal de requêtes d’un test, réessais compris. Il ne plafonne pas le coût.

Les questions au-delà de la limite sont marquées **Limite atteinte** et le test est **Partiel**. Les questions répétées passent en premier, si bien qu’une limite basse peut écarter toutes les nouvelles. Dans une planification, la limite s’applique à chaque test.

Les tests répétés et planifiés héritent de la limite. Retirez-la après un essai.

Par défaut : vide, le plan complet. Plage : nombres entiers à partir de 1.

Dans le terminal : `modelshot snapshot --max-requests 20`.

### Arrêt après ce coût communiqué (USD)

Arrête le test quand les frais communiqués par OpenRouter atteignent ce montant. La dernière requête peut le dépasser.

> Ce n’est pas une limite garantie. Fixez une limite de dépenses dans votre compte chez le fournisseur.

Modelshot arrête le test si OpenRouter ne communique pas le montant ou signale une facturation séparée sur un compte associé. Une requête en échec peut être facturée. Ce seuil désactive les [réessais](#retries).

Dans une planification, le montant couvre tous les tests. Un test répété commence avec le montant du précédent. Si celui-ci était planifié, c’est le solde qui restait à ce moment-là.

Par défaut : vide, aucun arrêt. Plage : plus de 0, avec 18 décimales au maximum.

Dans le terminal : `modelshot snapshot --stop-at 0.50`.

### Autoriser un test

Autorisez l’envoi des questions au fournisseur cloud et la facturation éventuelle du test. Modelshot n’enregistre jamais cette autorisation.

Saisissez une [clé API](#api-key), cochez la case, puis sélectionnez **Tester maintenant**. La case est décochée à chaque visite. Dans une planification, une seule autorisation couvre tous les tests. Changer une limite ou la clé, ou quitter la page, la décoche.

> Modelshot ne peut pas garantir le coût d’un test. Fixez une limite de dépenses dans votre compte chez le fournisseur avant de commencer.

Seul OpenRouter communique le coût de chaque requête, et ce coût peut être incomplet. Pour les autres fournisseurs, consultez votre compte.

Les serveurs locaux et les simulations ne demandent aucune autorisation.

Dans le terminal : `--allow-remote` autorise un seul `modelshot snapshot`, ou toute la planification dans `modelshot watch`.

### Progression du test

Les requêtes sont envoyées une par une. Vous pouvez arrêter un test et garder les réponses reçues.

**Arrêter** attend la fin de la requête en cours, qui peut être facturée, et marque les autres **Annulée**.

Quand le fournisseur limite les requêtes, le test attend la durée qu’il indique, ou de 5 à 60 secondes, puis renvoie la question. La page affiche le temps restant. Les requêtes refusées ne comptent pas dans la [limite de requêtes](#max-requests).

Un test s’arrête de lui-même quand :

- trois requêtes de suite échouent de la même façon, réessais compris
- le fournisseur refuse la clé, ou une réponse la contient
- le quota est épuisé, ou une question devrait attendre plus de cinq minutes à cause d’une limitation de débit
- après une autre erreur, le fournisseur demande une attente plus longue que ne le permettent les [Réessais](#retries)
- elle atteint [Limite de requêtes](#max-requests) ou [Arrêt après ce coût communiqué (USD)](#stop-after-reported-usd)

Chaque réponse d’un vrai modèle est écrite sur le disque dès son arrivée. Un test interrompu peut donc être [récupéré](#interrupted-damaged-and-duplicate-files).

Dans le terminal : Ctrl+C arrête le test après la requête en cours.

## Retester et planifier

### Retester

Pose les mêmes questions un autre jour et compare les deux résultats.

1. Ouvrez le résultat et sélectionnez **Retester**.
2. Acceptez d’envoyer les questions et de payer les réponses, si le fournisseur l’exige.
3. Sélectionnez **Tester maintenant**.

Le modèle, ses paramètres et les limites sont ceux du test précédent. **Changer de modèle ou de paramètres** permet de les modifier. Pour poser les mêmes questions à un autre modèle, ouvrez **Plus** dans le résultat et sélectionnez **Essayer un autre modèle**.

Le test que vous répétez devient le [test précédent](#earlier-check). Une simulation ne peut pas être comparée à un test réel.

Dans le terminal : `modelshot recheck SNAPSHOT`.

### Planification

Répète un test à intervalle fixe tant que Modelshot est ouvert. Elle répète le test précédent que vous choisissez.

1. Dans un résultat, ouvrez **Plus** et sélectionnez **Tester chaque jour**. Ou ouvrez la page et choisissez un test sous **Test à répéter**.
2. Réglez l’[intervalle](#interval), le [nombre de tests](#number-of-checks) et le [premier test](#first-check).
3. Sélectionnez **Vérifier la planification**, contrôlez les limites et sélectionnez **Démarrer la planification**.

Une seule autorisation couvre tous les tests. La clé reste en mémoire jusqu’à la fin de la planification.

> La fermeture de Modelshot met fin à la planification. L’application ne peut ni empêcher la mise en veille de l’ordinateur ni le réveiller.

Les réponses simulées et réelles ne peuvent pas être mélangées. Pour planifier un vrai modèle à partir d’un test simulé, sélectionnez d’abord **Préparer ce test**. Les imports manuels ne peuvent pas être planifiés.

Dans le terminal : `modelshot watch SNAPSHOT --every 6h`.

### Fréquence

Le temps entre le début de deux tests. Ils ne se chevauchent jamais.

Choisissez une durée ou saisissez un entier suivi de `s`, `m`, `h`, `d` (jours) ou `w` (semaines), par exemple `90m`. Si un test est encore en cours à l’heure prévue, le suivant est ignoré. À la sortie de veille, un seul test en retard est rattrapé.

Par défaut : `24h`. Plage : de 1 seconde à 365 jours.

Dans le terminal : `modelshot watch SNAPSHOT --every 6h`.

### Nombre de tests

Le nombre de tests de la planification, y compris le premier s’il est immédiat.

Sept tests de **Rapide** envoient jusqu’à 84 requêtes sans réessai. La page de vérification affiche le total.

Par défaut : 7. Plage : de 1 à 100 000.

Dans le terminal : `modelshot watch SNAPSHOT --every 6h --runs 7`.

### Premier test

Lance le premier test immédiatement, au lieu d’attendre un intervalle.

Les horaires suivants sont calculés à partir de l’heure de démarrage de la planification.

Par défaut : désactivé.

Dans le terminal : `modelshot watch SNAPSHOT --every 6h --start-now`.

### Planification active

Suivez la progression de la planification et consultez l’heure du prochain test. Les autres fonctions restent disponibles.

Chaque test répète celui qui a lancé la planification et lui est comparé, et non au dernier. Une baisse lente finit donc par s’additionner.

Un test planifié attend la fin de celui que vous avez lancé. Une seule planification peut être active. **Arrêter la planification** termine la requête en cours et enregistre sa réponse.

La planification s’arrête si un test ne reçoit aucune réponse complète ou si une réponse porte la mention **Non envoyée** ou **Supprimée**. Elle s’arrête aussi si les frais déclarés atteignent le [seuil fixé](#stop-after-reported-usd) ou sont invérifiables. Atteindre la [limite de requêtes](#max-requests) ne suffit pas à interrompre la planification.

Dans le terminal : `modelshot watch` affiche le prochain départ. Ctrl+C l’arrête.

## Résultats

### Résultat

Ce qu’un test dit du modèle : s’il répond moins bien qu’avant, combien de réponses sont justes et lesquelles ne le sont pas.

| Première ligne | Quand |
| --- | --- |
| **Le modèle répond moins bien**, **Le modèle répond mieux** | Le [test exact](#interpreting-score-changes) détecte un changement dans ce sens |
| **Pas de changement net** | L’écart est assez faible pour être dû au hasard, ou il y a trop peu de questions |
| **22 justes sur 25** | Il n’y a aucun test précédent auquel comparer |

**Le modèle répond moins bien** parle des réponses, pas de la cause. Les paramètres, le routage et le hasard peuvent aussi les faire varier.

Viennent ensuite les questions justes avant et fausses maintenant, puis celles qui ont changé dans l’autre sens. Sélectionnez une question pour lire la bonne réponse et ce que le modèle a dit chaque fois. Une réponse manquante ou sans note n’est pas comptée. Une remarque indique combien de réponses sont fausses [uniquement à cause du format](#format-only-answers).

**Retester** répète les questions. **Plus** contient le reste : la planification, d’autres questions ou modèles, les images, les rapports et les autres onglets.

Dans le terminal : `modelshot compare BASELINE LATEST`, ou `modelshot inspect SNAPSHOT` pour un seul test.

### Statistiques et détails

Les onglets derrière le résultat. Le bouton Plus les ouvre, tout comme les touches 1 à 4.

- **Statistiques** (touche 2) : scores, carte des réponses et avertissements.
- **Réponses** (touche 3) : chaque question avec sa réponse et sa note.
- **Détails** ou **Analyse** (touche 4) : paramètres et scores par groupe.

Passez de **Ce test** à **Comparer** en haut. Le marque-page compare les [prochains tests](#earlier-check) à celui qui est ouvert. **Partager** crée une [image](#share-an-image) et **Exporter le rapport**, un [fichier](#export-a-report).

Dans le terminal : `modelshot inspect SNAPSHOT` ou `modelshot compare BASELINE LATEST`.

### Comparer deux tests

Compare un test à un test antérieur du même jeu de questions. Le modèle et les paramètres des requêtes peuvent différer.

Sélectionnez **Comparer** et choisissez les tests sous **Avant** et **Maintenant**. La ligne sous le nom du modèle donne la date des deux. Un test que vous [répétez](#check-again) est comparé de lui-même.

Si les deux tests ne sont pas comparables, un tableau indique **Différence** en face de ce qui ne concorde pas :

| Ligne | Ce qui doit correspondre |
| --- | --- |
| **Réponses** | Toutes simulées ou toutes réelles |
| **Jeu de questions** | Le jeu et sa version, la taille, la difficulté et les questions supplémentaires |
| **Graine des questions répétées** | La graine des questions répétées |
| **Essais** | Le nombre d’essais par question |
| **Règles de notation** | La version des règles de notation |

Pour obtenir une paire comparable, ouvrez le test le plus ancien et sélectionnez **Retester**.

Les tests au premier format de fichier ne sont comparables qu’entre eux, avec **Exporter le rapport**, et ne peuvent pas être répétés.

Dans le terminal : `modelshot compare baseline latest`.

### Score des questions répétées

Le score moyen des questions identiques à chaque test. C’est celui qu’il faut suivre dans le temps.

Pour chaque essai noté, Modelshot divise les points obtenus par le maximum possible. La moyenne de ces proportions donne le score de la question. Toutes les questions notées ont le même poids. Les autres sont exclues. Consultez aussi la part de [réponses notées](#graded-coverage).

Une comparaison ne retient que les essais notés selon la même méthode dans les deux tests. **Toutes les réponses notées :** affiche le score propre à chaque test s’il diffère.

Les écarts s’expriment en points de pourcentage (**pp**). Sur six questions de même poids, si la note d’une question passe du maximum à zéro et que les autres restent stables, le score baisse de 16,7 pp.

Dans le terminal : `modelshot inspect SNAPSHOT` et `modelshot compare BASELINE LATEST`.

### Score des questions nouvelles

Mesure les résultats sur des questions nouvelles. Quand vous retestez, le tirage des questions nouvelles exclut tous les prompts du test précédent. D’autres tests peuvent avoir des prompts en commun.

Modelshot calcule la moyenne des essais notés pour chaque question, puis regroupe les questions par catégorie, compétence et difficulté. Pour qu’un groupe entre dans la comparaison, il faut des notes dans les deux tests, toutes attribuées selon la même méthode. Chaque moyenne est pondérée par le nombre de questions prévu dans le groupe.

Les questions nouvelles ne font pas l’objet d’un test exact. Modelshot rééchantillonne les questions séparément pour chaque groupe et chaque test.

Pour obtenir un intervalle à 95 %, il faut au moins 12 questions notées par test dans l’ensemble des groupes retenus, dont au moins deux par groupe. Les scores doivent varier suffisamment au sein des groupes. Modelshot omet l’intervalle pour une copie renotée ou si un énoncé du groupe Nouvelles du dernier test figure dans le test précédent.

Si toutes les questions sont notées et qu’il n’y a pas de questions supplémentaires, **Approfondi** fournit un échantillon suffisant. Avec **Standard**, il faut fixer le [niveau de difficulté](#difficulty).

Dans le terminal : `modelshot compare BASELINE LATEST --fresh` affiche aussi les réponses aux questions nouvelles du dernier test.

### Réponses notées

La part des réponses prévues qui ont une note. Une réponse sans note ne compte pas comme fausse.

Avec **4/6 notées** et un score de 100,0 %, deux résultats sont inconnus. Le score peut être biaisé dans un sens comme dans l’autre.

Les causes habituelles sont des [requêtes en échec](#response-statuses), des réponses rédigées en attente d’une [évaluation](#review-an-answer) et des programmes qui [n’ont pas été exécutés](#code-execution).

Dans le terminal : `modelshot inspect SNAPSHOT --only ungraded --list`.

### Erreurs de forme

Compte les réponses dont le contenu est juste, mais pas le format. Elles restent notées comme fausses.

Pour **Texte exact** et **Champs JSON**, Modelshot extrait la réponse finale, par exemple d’un passage en gras, d’un bloc de code ou de la dernière ligne. Il ne consulte la réponse attendue qu’ensuite, pour comparer les deux.

- **Erreur de forme** : la réponse extraite correspond.
- **Peu claire** : aucune réponse finale unique n’a pu être extraite, comme dans « 42 ou 43 ».

Si ce nombre augmente entre deux tests, examinez ces réponses avant de conclure à une perte de capacité. Une comparaison indique combien de questions ont un score plus bas uniquement à cause du format, et combien de réponses ont le bon contenu quel que soit le format. Le score ne change pas.

Dans le terminal : `modelshot inspect SNAPSHOT` affiche les totaux et `--skills` les détaille par compétence.

### Interpréter les écarts de score

Le test exact compare le nombre de réponses passées de justes à fausses à celui des réponses qui ont changé dans l’autre sens. L’intervalle exploratoire à 95 % estime la variation du score moyen, y compris les points partiels.

**Test exact.** Le test de McNemar ne compte que les réponses passées de justes à fausses ou l’inverse, et une réponse n’est juste qu’avec tous les points. Une baisse de 100 % à 75 % compte comme une perte. Une baisse de 75 % à 50 % ne compte pas.

Pour un nombre donné de ces changements, la valeur p est la probabilité d’une répartition au moins aussi déséquilibrée que celle observée, dans un sens ou dans l’autre, si les paires sont indépendantes et les gains aussi probables que les pertes.

| Verdict | Signification |
| --- | --- |
| **Changement détecté** | p est inférieur ou égal au **Seuil de 5 %**. L’écart est plus grand que ce que le hasard explique d’ordinaire. Le [résultat](#result) indique alors **Le modèle répond moins bien** ou **Le modèle répond mieux**. |
| **Pas de changement net** | p dépasse 0,05. L’écart peut être dû au hasard. Cela ne prouve pas que rien n’a changé, car un petit jeu de questions peut manquer un écart réel. |
| **Rien à comparer** | Aucune réponse n’est passée de juste à fausse ou l’inverse. Les scores partiels ont pu changer. |
| **Pas de test exact** | Plusieurs essais par question, aucune réponse comparable ou une copie renotée du même test. |

Avec cinq réponses devenues fausses et aucune devenue juste, p = 0,0625. Avec six, p = 0,03125. Inverser les deux nombres donne la même valeur p.

**Intervalle exploratoire à 95 %.** Par bootstrap, Modelshot tire avec remise 4 000 échantillons des écarts de score par question et calcule la moyenne de chacun. Si l’intervalle contient zéro, le sens de la variation reste incertain. Il n’y a pas d’intervalle pour une copie renotée, avec moins de 12 questions comparables ou si les écarts par question varient trop peu.

- p n’est pas la probabilité que rien n’ait changé, et une petite valeur de p ne prouve pas que le modèle a changé. Les paramètres et le routage influent aussi sur les réponses.
- Le seuil de 5 % vaut pour une seule comparaison. Multiplier les tests peut augmenter le risque d’obtenir au moins un faux positif. Cela vaut aussi pour les tests d’une [planification](#schedule).
- Si les erreurs sur des questions similaires sont corrélées, le test peut surestimer la force des résultats.
- Si plus de 85 % des réponses d’un test sont justes, quel que soit leur format, Modelshot le signale. Un modèle plus faible pourrait obtenir le même score, et un changement peut donc passer inaperçu. Choisissez une [difficulté](#difficulty) plus élevée ou, si le modèle l’accepte, l’[effort de raisonnement](#reasoning-effort) **none**.

Dans le terminal : `modelshot compare BASELINE LATEST` affiche le verdict et, s’ils sont disponibles, les nombres de gains et de pertes et la valeur p.

### Changements de modèle et de raisonnement

Deux remarques sous un résultat : le serveur a indiqué un autre modèle, ou le modèle a raisonné beaucoup moins ou plus. Elles aident à expliquer un changement et ne comptent pas dans le résultat.

| Remarque | Quand elle apparaît |
| --- | --- |
| Autre modèle | Vous avez demandé le même modèle, et le serveur a donné pour certaines réponses un autre nom ou une autre version qu’avant. La remarque les compte et affiche les noms. |
| Moins ou plus de raisonnement | La requête est la même, et les tokens de raisonnement des mêmes questions ont varié d’au moins 10 %. Les questions qui ont varié dans ce sens sont plus nombreuses que ce que le hasard explique d’ordinaire. |

Moins raisonner ne veut pas dire répondre moins bien, et un petit modèle peut raisonner plus qu’un grand. Lisez les questions qui ont changé avant de conclure.

Les noms et les tokens sont ceux que communique le fournisseur. Ollama et certains serveurs locaux ne communiquent pas les tokens de raisonnement. Avec Anthropic, la remarque demande deux tests faits avec une version postérieure à 0.3.0-alpha.1.

Dans le terminal : `modelshot compare BASELINE LATEST`.

### Carte des réponses

Chaque ligne correspond à une catégorie et chaque repère à une réponse. Sélectionnez un repère pour afficher la réponse.

Pour un seul test, la carte s’appelle **Toutes les réponses**. Dans une comparaison, elle s’appelle **Changements par question**, et les flèches montrent l’écart de chaque score avec le précédent.

| Repère | Signification |
| --- | --- |
| Rouge avec une flèche vers le bas | **Score plus bas** que dans le test précédent |
| Vert avec une flèche vers le haut | **Score plus haut** |
| Ambre avec un tiret | **A perdu sa note** |
| Gris avec un signe plus | **Nouvellement notée** |
| Gris avec deux flèches | **Notée autrement**, les scores ne sont pas comparés |
| Vert pâle avec une coche | **Juste** |
| Rouge pâle avec une croix | **Fausse** |
| Contour rouge avec des lignes | [Erreur de forme](#format-only-answers) |
| Contour en pointillés | **Non notées** |

La légende compte des essais et le résumé des questions : les nombres peuvent donc différer. Au clavier, utilisez Tab, les touches fléchées et Entrée.

Dans le terminal : `modelshot inspect SNAPSHOT --list`.

### Réponses

Filtrez les réponses d’un test par résultat. Dans une comparaison, seules les réponses aux questions répétées apparaissent.

**Ont changé** affiche les réponses dont le score, la note ou la méthode de notation a changé. **Rechercher une réponse** cherche dans les ID, les catégories et les compétences. Pour chercher dans le texte des réponses, utilisez la [recherche](#search).

Déplacez-vous avec Haut et Bas, ou K et J. Faites glisser le séparateur pour redimensionner la liste.

Dans le terminal : `modelshot inspect SNAPSHOT --list`, avec `--only below` ou `--only ungraded`.

### Détail d’une réponse

Consultez la question, la réponse attendue et celle du modèle. Le détail de la notation explique chaque perte de points.

Dans une comparaison, **Avant** et **Maintenant** font ressortir les différences. **Pourquoi ce score** détaille les points par règle. Pour **Texte exact** et **Champs JSON**, il distingue **Contenu** et **Format**, et **Lue comme** montre la réponse extraite.

- **Métadonnées de la réponse** : état, modèle communiqué, temps de réponse, tokens et coût.
- **Tests et diagnostics** : les cas de test d’un programme et les erreurs de l’environnement isolé.
- **Original et historique des évaluations** : les notes antérieures.

Une réponse complète sans score attend une [évaluation](#review-an-answer), ou son programme n’a pas été [exécuté](#code-execution).

Dans le terminal : `modelshot inspect SNAPSHOT --task ID`, avec `--text` pour les textes complets.

### État des réponses

Seules les réponses complètes sont notées. L’échec d’une requête ne compte pas comme une réponse fausse.

| État | Cause |
| --- | --- |
| **Complète** | La réponse entière est arrivée. |
| **Manquante** | La feuille de réponses ne contenait pas de réponse. |
| **Délai dépassé** | Aucune réponse dans le [délai d’attente](#timeout). |
| **Limite du fournisseur** | Le fournisseur limite les requêtes. |
| **Erreur réseau** | La connexion a échoué. |
| **Erreur du fournisseur** | Le fournisseur a renvoyé une erreur. |
| **Refus de répondre** | Le fournisseur a signalé un refus ou un filtrage. |
| **Tronquée** | La [limite de sortie](#output-token-cap) a été atteinte ou la fenêtre de contexte du modèle est pleine. |
| **Limite atteinte** | La [limite de requêtes](#max-requests) ou le [seuil de dépenses](#stop-after-reported-usd) a été atteint. |
| **Annulée** | Vous avez arrêté le test avant cette question. |
| **Interrompue** | Le test s’est terminé avant l’enregistrement de la réponse. |
| **Non envoyée** | Le test s’est arrêté après des échecs. |
| **Supprimée** | La réponse contenait votre clé API. |
| **Non confirmée** | Le serveur n’a pas confirmé que la réponse était complète. |
| **Réponse non valide** | La réponse était illisible ou dépassait 32 Kio. |

> Une requête en échec a pu être facturée, notamment si son état est **Délai dépassé** ou **Interrompue**.

Pour les solutions, voir [Échec des requêtes](#requests-fail).

Dans le terminal : `modelshot inspect SNAPSHOT --only ungraded`.

### Notation

Modelshot note la plupart des réponses automatiquement. Une personne ou un juge IA évalue les réponses rédigées.

| Règle | Points |
| --- | --- |
| **Texte exact** | 1 si tous les caractères correspondent |
| **Champs JSON** | 1 pour l’ensemble des clés et 1 par valeur correcte |
| **Réponse courte** | 1 si la réponse finale correspond |
| **Réponse rédigée** | 1 par critère rempli |
| **Programme Rust** | 1 si le programme se termine sans erreur et produit une ligne par test, plus 1 par test réussi sur 30 |

Les questions intégrées de type JSON et règlement utilisent **Champs JSON**, les autres **Texte exact**. Les règles sont détaillées dans [Méthode de notation](#grading-method).

**Réponse courte (BBEH v1)** est une règle plus ancienne, conservée pour que les jeux de questions existants restent comparables. Elle n’accepte qu’une réponse seule sur la première ligne, ou placée après les mots exacts `The answer is` ou `The final answer is`, sans gras.

Dans le terminal : `modelshot inspect SNAPSHOT --task ID` affiche les points par règle.

### Évaluer une réponse

Note une réponse rédigée ou remplace une note automatique. L’évaluation est enregistrée dans un nouveau test et l’original reste inchangé.

1. Dans **Réponses**, sélectionnez une réponse **Complète**.
2. Sélectionnez **Juger cette réponse**, ou **Évaluer la réponse** si elle a déjà une note.
3. Saisissez votre nom. Pour chaque critère, choisissez **Rempli** ou **Non rempli** et justifiez votre choix.
4. Sélectionnez **Enregistrer l’évaluation**.

Une réponse sans critères est juste ou fausse. Dans une comparaison, évaluez la même question dans les deux tests, car des notes données selon des méthodes différentes ne sont pas comparées.

> Votre nom et vos justifications sont enregistrés dans le test et figurent dans les rapports complets.

Dans le terminal : `modelshot review SNAPSHOT` affiche les réponses en attente et `--task ID` en ouvre une.

### Données du fichier

L’origine du test, son coût communiqué et la vérification de son fichier.

- **Pris le** : date du test, de l’évaluation ou de la renotation, en UTC.
- **Plan** : questions par groupe et par difficulté. **6 répétées (2/2/2)** en compte deux par niveau.
- **Dépenses** : le coût communiqué. S’il est absent ou incomplet, consultez votre compte chez le fournisseur.
- **Type** : premier test, test répété, évaluation, renotation ou récupération.
- **Intégrité** : **SHA-256 vérifié** signifie que le contenu correspond à sa somme de contrôle. Cela n’indique pas qui a créé le fichier.

Dans le terminal : `modelshot inspect SNAPSHOT` affiche ces données et `modelshot verify SNAPSHOT` vérifie le fichier.

### Renoter hors ligne

Applique à nouveau les règles automatiques aux réponses enregistrées, sans envoyer de requête ni exécuter de code.

Un nouveau test n’est enregistré que si une note change. Les évaluations sont conservées et les réponses manquantes restent sans note.

Dans le terminal : `modelshot regrade SNAPSHOT`.

### Juge IA

Un second modèle qui note les réponses rédigées. Il se lance depuis le terminal, et l’application affiche ses verdicts et son coût.

```sh
modelshot judge FILE --task replay-007 \
    --provider ollama --model NAME
```

> Le juge reçoit la question, la réponse attendue, les critères et la réponse du modèle testé. Dans le cloud, `--allow-remote` est obligatoire et le fournisseur peut facturer chaque requête.

Une réponse peut induire le juge en erreur. Vérifiez son raisonnement sous **Pourquoi ce score**. Un verdict inexploitable laisse la note inchangée.

Le coût du juge est indiqué séparément. Le nouveau test reprend les évaluations précédentes et leur coût. Additionner les totaux des copies revient à compter plusieurs fois les mêmes frais.

Dans le terminal : `modelshot judge SNAPSHOT --task ID --provider PROVIDER --model MODEL`.

### Scores par compétence

Le score et la part de réponses notées de chaque compétence dans un test.

**Étendue par question** est l’écart moyen entre le meilleur et le moins bon essai d’une question. Il faut plusieurs [essais](#attempts-per-task).

Avec **Rapide**, chaque ligne correspond à une seule question. N’en tirez pas de conclusion sur une compétence.

**Plafond possible · tous les scores au maximum** et **Plancher possible · tous les scores à zéro** concernent les compétences évaluées sur au moins 12 questions. Au plafond, le score ne peut plus augmenter. Au plancher, il ne peut plus diminuer.

Dans le terminal : `modelshot inspect SNAPSHOT --skills`.

### Modèle et paramètres

Comparez les paramètres demandés aux informations renvoyées par le fournisseur.

**Configuration demandée** affiche les paramètres du test. **Non définis** signale les paramètres laissés au fournisseur.

**Données renvoyées** affiche le modèle, la version, l’hébergeur et les nombres de tokens communiqués par le fournisseur. Pour Ollama, l’empreinte et la quantification du fichier du modèle s’y ajoutent. **Temps de réponse** est mesuré par Modelshot et comprend les réessais, mais pas l’attente due à une limitation de débit. **Non communiqués** ne signifie ni zéro ni désactivé.

Même si le nom et la version correspondent, rien ne garantit que les deux tests ont utilisé le même modèle.

Dans le terminal : `modelshot inspect SNAPSHOT`.

### Écarts par catégorie

Compare chaque catégorie des deux tests, avec son écart, son intervalle et son test exact.

Une catégorie ne compte que les réponses comparables : son score peut donc différer de celui du test seul. Un point creux n’a pas d’intervalle. Survolez-le pour en connaître la raison.

Pour **Répétées, toutes**, utilisez la valeur p. Pour une catégorie, consultez la colonne **Holm**. Cette correction tient compte des tests simultanés sur plusieurs catégories, mais pas des tests successifs du modèle.

Dans le terminal : `modelshot compare BASELINE LATEST --details`.

### Limites d’une comparaison

Recense ce qui peut biaiser une comparaison : notes manquantes, paramètres différents et questions nouvelles en commun.

Avant de faire état d’un écart, vérifiez la part de réponses notées, les paramètres différents et les réponses qui ont changé. Puis [retestez](#check-again) plus tard pour voir si l’écart persiste.

| Avertissement | Signification |
| --- | --- |
| **SIMULÉ** | Réponses préparées, et non celles d’un vrai modèle. |
| **PARTIEL** | Des réponses notées dans le test précédent n’ont plus de note. |
| **Exclusion de** | Nombre de réponses qui n’ont pas pu être comparées. |
| **Ordre inversé** | Le test précédent et le dernier test sont inversés. |
| **Le second test n’a pas été créé directement** | Il n’a pas répété celui-ci. Les questions correspondent tout de même. |
| **Les deux tests contiennent les mêmes réponses** | L’un est une copie renotée ou évaluée de l’autre : il n’y a ni test ni intervalle. |
| **Le juge IA ou ses réglages ne sont pas les mêmes** | Deux juges peuvent noter différemment la même réponse. |
| **Les deux tests n’ont pas été évalués par la même personne** | Deux personnes peuvent noter différemment la même réponse. |
| **Les prompts des questions nouvelles se recoupent** | Un énoncé du groupe Nouvelles du dernier test figure déjà dans le test précédent. Les scores de ce groupe sont uniquement descriptifs. |
| **Le nombre d’opérations des questions nouvelles diffère** | La composition des questions nouvelles a changé. Fiez-vous aux questions répétées. |
| **L’écart entre le score des questions répétées et celui des questions nouvelles s’est creusé** | L’écart a augmenté d’au moins 5 points de pourcentage. Cela ne prouve pas que le modèle connaissait les questions. |

**Paramètres différents** affiche les valeurs des deux tests. **Opérations des questions nouvelles par niveau de difficulté** compte les types de questions nouvelles dans chacun.

Dans le terminal : `modelshot compare BASELINE LATEST --details`. L’option `--method` limite la comparaison à une méthode de notation.

### Exporter un rapport

Exportez un test ou une comparaison dans un fichier HTML. Pour le consulter hors ligne, ouvrez-le dans un navigateur où JavaScript est activé.

| Option | Contenu |
| --- | --- |
| **Détail complet** | Questions, réponses, paramètres, coûts et évaluations |
| **Données agrégées uniquement** | Scores, part de réponses notées et avertissements, sans textes ni noms |

> Un rapport complet reprend tout le test. Vérifiez qu’il ne contient pas de données privées avant de le partager. Même dans un rapport agrégé, les scores peuvent permettre d’identifier un test.

**Inclure l’historique** ajoute les scores de tests antérieurs comparables. Un rapport ne peut pas être répété : conservez donc le test.

Dans le terminal : `modelshot export SNAPSHOT`, avec `--redact` pour le rapport agrégé.

### Partager une image

Crée une image PNG du résultat, sans questions ni réponses. Rien n’est envoyé en ligne.

Sélectionnez **Partager**, puis **Copier l’image**, **Enregistrer l’image…** ou **Copier le texte**. L’image montre les scores, le nombre de questions, l’intervalle s’il existe, ainsi que le modèle, les paramètres et l’heure. Elle est toujours en anglais.

- Un résultat simulé porte la mention **SIMULATED, NO REAL MODEL**.
- Le nom de votre propre jeu de questions est masqué, sauf si vous cochez **Afficher le nom du jeu de questions**.
- L’adresse du serveur, les coûts et les noms des évaluateurs n’y figurent pas.

Sous Linux, collez l’image avant de fermer Modelshot.

Dans le terminal : `modelshot share SNAPSHOT`, avec `--baseline BASELINE` pour une comparaison et `--copy` pour le presse-papiers.

## Jeux de questions

### Page Jeux de questions

Consultez les tailles de jeu de questions proposées, votre bibliothèque et un exemple public.

Sélectionnez un jeu de questions pour afficher ses questions. **Nouveau jeu de questions** ouvre l’[éditeur](#new-question-set), **Importer un jeu de questions…** ouvre un [fichier](#import-a-question-set) et **Parcourir la marketplace** affiche les [jeux de questions partagés](#marketplace-page).

Dans le terminal : `modelshot benchmark list`.

### Votre bibliothèque

Les jeux de questions enregistrés sur cet ordinateur, avec une entrée par version.

Sélectionnez une entrée pour l’afficher, l’utiliser, la modifier ou l’exporter. Pour en supprimer une, supprimez son fichier `.modelshot-pack` du dossier `benchmarks`, dans le [dossier de données](#data-folder). Les tests gardent leur propre copie des questions.

Dans le terminal : `modelshot benchmark list` et `modelshot benchmark add FILE`.

### Importer un jeu de questions

Ouvre un fichier de jeu de questions ou un tableau de questions. Le fichier est d’abord vérifié et aucun code qu’il contient n’est exécuté.

| Fichier | Résultat |
| --- | --- |
| `.modelshot-pack` | Ouvre un [aperçu](#preview-a-question-set). **Ajouter à la bibliothèque** en enregistre une copie. Limite : 4 Mio. |
| `.csv`, `.tsv`, `.txt` | [Importe les lignes](#import-from-a-spreadsheet) comme questions. Limite : 1 Mio. |
| `.xlsx`, `.ods`, `.numbers` | Non pris en charge. Enregistrez d’abord le tableau au format CSV. |

Modelshot indique pourquoi un fichier est refusé. Le message « **le SHA-256 du jeu de questions partagé ne correspond pas** » signale une modification après l’enregistrement. Mettez Modelshot à jour si le message suivant apparaît : « **ce jeu de questions nécessite une version plus récente de Modelshot.** »

Une somme de contrôle valide n’indique ni qui a écrit les questions, ni si les réponses sont justes, ni si vous pouvez les partager.

Dans le terminal : `modelshot benchmark add FILE`.

### Exemple public

30 questions de raisonnement publiées dans BIG-Bench Extra Hard : arithmétique en plusieurs étapes, raisonnement spatial et ordre d’événements.

Elles sont plus difficiles que les questions intégrées. Un test utilise entre 32 000 et 36 000 tokens d’entrée. Les questions ne changent pas : il n’y a donc pas de score des questions nouvelles.

- Les questions sont notées avec [Réponse courte (BBEH v1)](#grading). Ajoutez un [prompt système](#system-prompt) tel que `End your reply with one line in this form: The answer is: …` et gardez-le pour tous les tests.
- Les modèles ont pu voir ces questions pendant leur entraînement. La sélection n’est pas officielle et elle est réduite : ses scores ne sont pas comparables aux scores publiés.

Licence : [CC BY 4.0](https://creativecommons.org/licenses/by/4.0/). Les questions spatiales reprennent du texte de [SpatialEvalLLM](https://github.com/runopti/SpatialEvalLLM), Copyright (c) 2024 Yutaro Yamada, sous [licence MIT](https://github.com/runopti/SpatialEvalLLM/blob/main/LICENSE). Conservez les deux mentions si vous partagez les questions.

Dans le terminal : `modelshot snapshot --pack example`.

### Aperçu d’un jeu de questions

Affiche les questions, les réponses attendues, les méthodes de notation et les crédits. Rien n’est envoyé.

**Utiliser dans un nouveau test** choisit le jeu de questions pour un test et **Modifier** en ouvre une copie dans l’[éditeur](#question-set-editor). **Source et vérification** indique l’origine et la somme de contrôle.

Pour limiter le test à certaines questions, sélectionnez **Modifier**, décochez les autres et cliquez sur **Enregistrer la nouvelle version**.

Dans le terminal : `modelshot benchmark show NAME --questions`.

### Exporter un jeu de questions

Enregistre un jeu de questions dans un fichier destiné à un autre ordinateur. Rien n’est envoyé en ligne.

Ouvrez l’aperçu et sélectionnez **Partager une copie** › **Exporter le jeu de questions…**. L’autre personne sélectionne **Importer un jeu de questions…**.

> Le fichier contient toutes les questions et les réponses attendues en clair. Vérifiez qu’il ne comporte pas de données privées. Des questions rendues publiques peuvent se retrouver dans les données d’entraînement des modèles.

Dans le terminal : `modelshot benchmark export NAME --out FILE`.

## Marketplace

### Page Marketplace

Présente les jeux de questions partagés par d’autres personnes. La consultation et le téléchargement sont gratuits et sans compte.

Sélectionnez une ligne pour afficher les détails. **Téléchargements** indique le nombre de téléchargements sur 30 jours. La moyenne s’affiche à partir de cinq notes. Ces indicateurs ne garantissent pas l’exactitude des réponses.

> Le serveur `api.modelshot.dev` reçoit votre adresse réseau et les demandes de listes et de fichiers. Il compte les téléchargements par jour sans enregistrer leur auteur. Aucune clé API, aucun test ni aucun de vos jeux de questions n’est envoyé.

La liste est conservée pour un usage hors ligne et rechargée quand elle a plus d’un jour. **Actualiser** la charge immédiatement. Rien n’est demandé avant l’ouverture de cette page.

Pour utiliser une autre liste, donnez à `MODELSHOT_MARKETPLACE` un dossier ou une adresse `https` avant de démarrer Modelshot. Voir [Commandes de la marketplace](#marketplace-commands).

Dans le terminal : `modelshot marketplace list`.

### Trouver un jeu de questions partagé

Filtre la liste par texte, langue et sujet, sur cet ordinateur.

La recherche porte sur le titre, la description, l’auteur, les sujets et les compétences, mais pas sur les questions. Tous les mots doivent correspondre, et les accents ne comptent pas. La liste se trie par date, téléchargements ou note.

Dans le terminal : `modelshot marketplace list --search WORDS`, avec `--topic NAME`, `--language en` ou `--sort recent-downloads`.

### Détails du jeu de questions

L’auteur, la licence, les compétences et un exemple de question d’un jeu de questions partagé.

- **Auteur** correspond au nom déclaré lors de la publication. **Publié par** indique le compte GitHub utilisé.
- **Voir toutes les questions** les affiche avec leurs réponses attendues. Lisez-les avant de vous fier à un score.
- **Auteur précédent** nomme la source d’un jeu de questions adapté, dont la licence s’applique toujours.

Dans le terminal : `modelshot marketplace show NAME`.

### Télécharger un jeu de questions partagé

Vérifie que le fichier correspond à la liste et l’enregistre dans votre bibliothèque.

Sélectionnez **Télécharger**, puis **Utiliser dans un nouveau test**. Le jeu de questions fonctionne ensuite aussi hors ligne. Une nouvelle version est enregistrée à côté de la précédente. Seuls des tests de la même version sont comparables.

Si le fichier diffère de la liste, rien n’est enregistré. Sélectionnez **Actualiser** et réessayez. S’il diffère encore, [signalez-le](#report-a-shared-question-set).

Dans le terminal : `modelshot marketplace get NAME`.

## Publier et noter des jeux de questions

### Se connecter à une marketplace

Connexion avec GitHub pour publier et noter des jeux de questions. Modelshot ne voit jamais votre mot de passe.

1. Sélectionnez **Marketplace** › **Se connecter** › **Continuer avec GitHub**.
2. Sélectionnez **Copier le code et ouvrir GitHub** et collez le code sur `https://github.com/login/device`.
3. Autorisez **Modelshot Marketplace** et revenez à l’application.

> Ne saisissez que les codes que vous avez demandés vous-même. Si vous saisissez le code d’un tiers, vous l’autorisez à agir en votre nom.

La marketplace reçoit votre nom GitHub, le numéro du compte et sa date de création. L’application et le terminal partagent la session, qui dure 90 jours. **Se déconnecter partout** met fin à toutes les sessions.

Dans le terminal : `modelshot marketplace login` et `modelshot marketplace logout`.

### Compte de la marketplace

Vos jeux de questions publiés, vos notes et vos signalements signés, avec leur état.

- **Retirer…** empêche les nouveaux téléchargements d’une version. Les copies déjà téléchargées subsistent et le numéro de version ne peut plus servir.
- **Supprimer votre compte** efface définitivement votre nom, vos notes et vos jeux de questions publiés. Les noms de ceux qui ont été publics restent réservés. Les fichiers de cet ordinateur ne changent pas.

Dans le terminal : `modelshot marketplace account`, `modelshot marketplace withdraw NAME VERSION` et `modelshot marketplace delete-account`.

### Publier un jeu de questions

Rend un jeu de questions public, avec toutes ses questions et réponses attendues. Il n’est envoyé qu’au moment où vous sélectionnez le bouton de publication.

> Retirez d’abord les données personnelles et confidentielles. Retirer une version ne supprime pas les copies déjà téléchargées.

1. Enregistrez le jeu de questions dans [votre bibliothèque](#your-library).
2. Ouvrez son aperçu et sélectionnez **Partager une copie** › **Publier dans la marketplace…**.
3. Indiquez le titre, la description, les sujets et la licence, puis cochez les deux cases.
4. Sélectionnez **Publier**.

| Licence | Conditions |
| --- | --- |
| `CC-BY-4.0` | Attribution. Choix par défaut. |
| `CC0-1.0` | Aucune. |
| `CC-BY-SA-4.0` | Attribution, et même licence pour les adaptations. |
| `MIT` | Conserver la mention de copyright et de licence. |
| `Apache-2.0` | Conserver les mentions. Comprend une licence de brevets. |

Ne publiez que ce que vous avez le droit de partager. Les auteurs et les conditions antérieurs restent dans le fichier.

Un modérateur doit approuver vos premières versions. Une fois publiée, une version ne peut plus être modifiée. Pour la corriger, publiez une version portant un numéro supérieur. Limites : 1 Mo par fichier, 10 Mo par compte et 10 versions par jour.

Dans le terminal : `modelshot marketplace prepare` crée le fichier et `modelshot marketplace publish` l’envoie.

### Noter un jeu de questions partagé

Attribuez une à cinq étoiles et ajoutez éventuellement un commentaire. Les deux sont publics et associés à votre nom GitHub.

Votre compte GitHub doit avoir au moins 30 jours, et vous ne pouvez pas noter votre propre travail. La note peut être modifiée ou supprimée plus tard. Une nouvelle note peut mettre une dizaine de minutes à s’afficher.

Dans le terminal : `modelshot marketplace rate`, `modelshot marketplace unrate` et `modelshot marketplace ratings`.

### Signaler un jeu de questions partagé

Signale aux modérateurs des réponses fausses, un travail copié, des données privées ou un contenu nuisible. Aucun compte n’est nécessaire.

Sélectionnez **Signaler un problème**, choisissez un motif et indiquez la question. La personne qui a publié le jeu de questions ne voit pas qui envoie le signalement. Si vous avez une session ouverte, décochez **L’envoyer avec mon nom GitHub** pour ne pas donner votre nom. Un signalement sans nom ne peut pas être supprimé ensuite.

Dans le terminal : `modelshot marketplace report` et `modelshot marketplace unreport`.

### Page Modération

Permet d’approuver les nouveaux jeux de questions et de traiter les signalements. Seuls les modérateurs la voient.

- **En attente d’approbation** : lisez toutes les questions pour activer **Approuver**. L’approbation ne couvre que le fichier que vous avez lu.
- **Signalements** : **Masquer…** retire la version et clôt ses signalements. **Clore les signalements** la laisse publique.
- **Fermer le compte…** masque tout ce que le compte a publié et le bloque.

> Ces décisions sont irréversibles. La personne concernée voit le motif que vous indiquez.

Dans le terminal : `modelshot marketplace moderate`.

## Écrire un jeu de questions

### Nouveau jeu de questions

Ouvre l’éditeur pour des questions avec d’autres types de réponses. Pour des réponses courtes, la deuxième étape d’un test suffit.

Votre choix détermine comment la première question est notée. Chaque question peut être modifiée ensuite.

| Choix | Pour |
| --- | --- |
| **Réponses courtes** | Des mots, des nombres ou des options, comme `Paris`, `85` ou `B` |
| **Réponses rédigées** | Du texte libre noté par une personne ou un juge IA |
| **Réponses JSON** | Plusieurs valeurs à la fois |

**Coller des questions depuis un tableur** importe un [tableau](#import-from-a-spreadsheet). **Modifier un exemple** ouvre trois questions déjà rédigées.

Dans le terminal : `modelshot benchmark new --out quiz.json`.

### Éditeur de jeux de questions

Permet de rédiger et de modifier des questions sur cet ordinateur. Un jeu de questions en contient 50 au maximum.

1. Saisissez un **Nom** composé de lettres de A à Z, de chiffres, de tirets, de tirets bas ou de points.
2. Rédigez chaque [question et sa réponse](#question-and-answer) et choisissez une [méthode de notation](#grading-method).
3. Vérifiez des réponses avec [Tester une réponse](#test-an-answer).
4. Sélectionnez [Enregistrer le jeu de questions](#save-a-question-set).

Prévoyez au moins six questions répétées comparables pour que le [test exact](#interpreting-score-changes) puisse atteindre le seuil, et au moins 12 pour l’intervalle. Ces minimums ne suffisent pas à eux seuls.

Le brouillon reste disponible lorsque vous changez de page. Enregistrez-le pour le conserver. Seules les questions cochées figurent dans la version enregistrée.

Dans le terminal : `modelshot benchmark edit NAME --out quiz.json`, puis `modelshot benchmark save quiz.json`.

### Question et réponse

Le texte envoyé au modèle et la réponse utilisée pour la notation.

Le modèle ne voit que la question et le [prompt système](#system-prompt). Précisez toutes les données, l’unité, l’arrondi et la forme de la réponse.

| Incomplète | Complète |
| --- | --- |
| `When does the parcel arrive?` | `A parcel leaves on Friday and arrives 3 working days later. Do not count the day it leaves. On which weekday does it arrive?` |

**Explication (facultatif)** s’affiche dans les résultats sous la réponse attendue.

> Toute personne qui a le jeu de questions, un test ou un rapport complet peut lire les réponses et les explications.

Limites : 96 Kio par question, 8 Kio par réponse et 4 Kio par explication.

Dans le terminal : les champs `question`, `answer` et `explanation` de la feuille. Voir [Commandes de benchmark](#benchmark-commands).

### Méthode de notation

Choisissez la méthode de notation de chaque question. Avant de calculer la moyenne, Modelshot divise les points obtenus à chaque question par le nombre de points possibles.

Avec **Réponse courte**, Modelshot extrait la réponse finale et la compare à la réponse attendue. Il reconnaît `The answer is: 42`, `Answer: 42`, `\boxed{42}` et les formulations équivalentes en espagnol, français, allemand, portugais et italien. Sans ces indications, isolez la réponse sur la première ou la dernière ligne, ou reprenez les termes de la question comme dans `The capital of France is Paris.`

| Attendue | Réponse | Point |
| --- | --- | --- |
| `Paris` | `It lies on the Seine. The answer is: paris.` | Oui |
| `Paris` | `The answer is: Paris, France` | Non, un mot de trop |
| `Velázquez` | `The answer is: Velazquez` | Non, accent manquant |
| `42` | `The answer is: 42 or 43` | Non, deux réponses |
| `42` | `The answer is: 42. No, wait: 41` | Non, réponse retirée |
| `1000` | `The answer is: 1,000` | Oui |
| `0.25` | `The answer is: 1/4` | Oui, même valeur |
| `85` | `The answer is: $85` | Oui, sauf si la question utilise une autre monnaie |
| `08:30` | `The answer is: 8:30 AM` | Oui |
| `85 minutes` | `85` | Non, sauf si la question précise l’unité |
| `85 minutes` | `1 hour 25 minutes` | Oui, sauf si la question demande des minutes |
| `B` pour `A) Shark B) Dolphin` | `Dolphin` | Oui |
| `B` pour `A) Shark B) Dolphin` | `A) Dolphin` | Non, la lettre ne correspond pas au texte |
| `Yes` pour `What does print("Yes") show?` | `yes` | Non, la casse compte ici |
| `1/3` | `0.33` | Non, la valeur est arrondie |
| `3.10` comme version | `3.1` | Non |

Pour les réponses courtes, la casse, le gras et le point final sont généralement ignorés. La question peut imposer un format tel que `YYYY-MM-DD`. Dans la réponse attendue, omettez le séparateur de milliers et utilisez le point décimal. Dans la réponse du modèle, `1,234` peut correspondre à `1234` ou à `1.234`.

**Demander au modèle de terminer par « The answer is: … »** ajoute cette consigne à la question, en anglais. Décochez la case si votre question indique déjà comment terminer.

Avec **Texte exact**, chaque caractère compte, y compris les espaces et les sauts de ligne. Demandez au modèle de produire le texte exact sans commentaire.

Avec **Champs JSON**, la réponse doit se limiter à un objet JSON, sans texte ni balises de bloc de code. Définissez de 1 à 12 clés. Un point est attribué si la liste des clés est exacte, quel que soit l’ordre. Chaque valeur correcte rapporte un point, même s’il manque une clé ou s’il y en a une de trop. `135`, `135.0` et `"135"` sont des valeurs distinctes.

Pour **Réponse rédigée**, définissez de 1 à 12 critères auxquels on peut répondre par oui ou par non, comme `Names the two causes`. La réponse reste sans note jusqu’à son évaluation par une [personne](#review-an-answer) ou un [juge IA](#ai-judge).

Dans le terminal : le champ `rule` de la feuille, avec `short`, `exact`, `json` ou `written`.

### Tester une réponse

Note un exemple de réponse avec la règle de la question. L’exemple n’est ni envoyé ni enregistré.

Essayez des réponses justes sous plusieurs formes, et aussi des réponses fausses mais plausibles. Si une réponse juste échoue, précisez la question ou changez de [méthode de notation](#grading-method).

Indisponible pour **Réponse rédigée**. Pour une question à plusieurs variantes, c’est **Variante 1** qui est testée.

Dans le terminal : `modelshot benchmark try FILE --question 3 --answer TEXT`.

### Sujet, niveau et ID

Étiquettes qui regroupent les questions dans les résultats. Elles ne sont pas envoyées au modèle et n’influent pas sur la notation.

| Champ | Usage | Par défaut |
| --- | --- | --- |
| **Sujet** | Regroupe les scores par matière | `general` |
| **Compétence** | Subdivise un sujet | `general` |
| **Niveau** | Votre estimation : 1 facile, 2 moyen, 3 difficile | 2 |
| **ID** | Identifie la question dans les fichiers et les commandes | `question-1` |

Dans le terminal : les champs `topic`, `skill`, `level` et `id` de la feuille.

### Importer depuis un tableur

Importez deux colonnes adjacentes d’un tableau, la première pour les questions et la seconde pour les réponses.

1. Sélectionnez **Coller depuis un tableur** et collez les deux colonnes, ou sélectionnez **Choisir un fichier CSV…**.
2. Vérifiez l’aperçu et sélectionnez **Ajouter**.

Une troisième colonne est enregistrée comme explication, quel que soit son en-tête. Elle n’est pas envoyée au modèle : les options de réponse doivent donc figurer dans la question.

- Les fichiers Excel, Numbers et OpenDocument doivent d’abord être enregistrés au format CSV en UTF-8.
- Les en-têtes tels que `Question` et `Answer`, ou `Pregunta` et `Respuesta`, sont reconnus. Une colonne de numéros de ligne est ignorée.
- Placez une cellule entre guillemets doubles si elle contient un séparateur ou un saut de ligne.
- Les lignes sans question ou sans réponse sont ignorées et comptées.

Pour **Réponse rédigée**, la deuxième colonne contient les critères. Pour **Champs JSON**, elle contient l’objet JSON.

Dans le terminal : `modelshot benchmark new --from FILE`.

### Variantes d’une question

Rédigez plusieurs variantes par question pour que le modèle reçoive aussi des questions nouvelles à chaque test.

Activez-les dans **Plus d’options** › **Écrire plusieurs variantes de chaque question**. L’option vaut pour tout le jeu de questions. Une variante est répétée à chaque test et une autre change et compte comme [nouvelle](#fresh-score) : chaque test envoie donc deux fois plus de requêtes.

Rédigez de 3 à 128 variantes de même difficulté qui ne changent que les données. Avec trois variantes, les deux nouvelles alternent.

Dans le terminal : `modelshot benchmark new --rotating --out quiz.json`.

### Version et crédits

Le numéro de version, ainsi que l’auteur, la source, la licence et la méthode de sélection du jeu de questions.

Chaque modification enregistrée demande une nouvelle **Version**, et l’éditeur propose la suivante. Des tests de versions différentes ne sont pas comparables, même si seuls les crédits ont changé.

Remplissez les crédits avant de partager le jeu de questions. Si vous avez adapté des questions, citez l’auteur d’origine et vérifiez que la licence le permet.

Dans le terminal : les champs `version`, `author`, `source`, `license` et `selection` de la feuille.

### Enregistrer un jeu de questions

Vérifie le brouillon et l’enregistre comme nouvelle version dans votre bibliothèque.

S’il manque quelque chose, l’éditeur signale le champ et **Aller au problème** y mène. Les versions enregistrées ne sont jamais écrasées.

- **La virgule peut indiquer les milliers ou les décimales. Écrivez le nombre sans virgule, ou avec un point pour les décimales.** Écrivez `1234` ou `1.234` au lieu de `1,234`.
- **Cette réponse ne peut pas être vérifiée comme réponse courte.** Utilisez une seule ligne, ou changez de [méthode de notation](#grading-method).
- **Un jeu de questions contient au maximum 50 questions. Supprimez-en quelques-unes.** Répartissez-les dans plusieurs jeux.

Modelshot vérifie la forme, pas si vos réponses sont justes. Corrigez-les avant de commencer une série, car une nouvelle version en commence une autre.

Dans le terminal : `modelshot benchmark check FILE` et `modelshot benchmark save FILE`.

## Paramètres et outils

### Page Paramètres

Langue, apparence et démarrage de l’application. Les changements s’appliquent immédiatement et n’affectent ni les tests ni les requêtes.

Les paramètres d’un test se trouvent dans [Nouveau test](#new-check). Pour les conserver, utilisez [Définir par défaut](#save-defaults).

Dans le terminal : `modelshot config` affiche ou modifie les valeurs par défaut d’un test. Les paramètres de cette page concernent uniquement l’application.

### Langue

La langue de l’application et du guide. L’anglais est la langue par défaut, quelle que soit celle du système.

Les questions et les réponses gardent la langue dans laquelle elles ont été écrites. Les fichiers enregistrés, les rapports et le terminal sont en anglais. Les questions envoyées à un modèle ne changent pas avec ce paramètre.

### Taille du texte

Agrandit ou réduit le texte et les éléments de l’interface, de 80 % à 200 %. La valeur par défaut est 110 %.

Utilisez Ctrl avec `+`, `-` ou la molette de la souris, et Ctrl+`0` pour rétablir la taille. **Automatique** choisit une taille selon la hauteur de l’écran.

### Thème

Mode clair, mode sombre ou thème du système. Sous Linux, cette dernière option utilise toujours des couleurs claires.

### Navigation

Affiche les pages dans un menu en haut ou dans une barre latérale toujours visible. Par défaut, c’est le menu.

La barre latérale affiche aussi les derniers tests et contient le menu **Outils**.

### Barre latérale

Affiche les noms à côté des icônes s’il y a la place, ou seulement les icônes. Ctrl+B passe de l’un à l’autre et, si le menu est utilisé, active la barre latérale.

La barre latérale apparaît si la [navigation](#navigation) est réglée sur **Barre latérale**. Si les noms ne reviennent pas, élargissez la fenêtre, réduisez la [taille du texte](#text-size) ou fermez le guide.

### Réduire les animations

Les animations sont activées par défaut, indépendamment des préférences du système. Activez cette option pour les désactiver.

### Page de démarrage

La page qui s’ouvre au démarrage de Modelshot. Par défaut, c’est celle de vos modèles.

### Restaurer la taille de la fenêtre

Rouvre la fenêtre à sa dernière taille. Si l’option est désactivée, l’application utilise une taille par défaut adaptée à l’écran.

### Rétablir les valeurs par défaut

Rétablit d’un coup tous les paramètres de cette page, sans confirmation.

Les tests, les jeux de questions, les clés, le choix du test précédent, les modèles et profils enregistrés sont conservés, de même que les valeurs par défaut d’un test.

Dans le terminal : `modelshot config --reset` rétablit, lui, les valeurs par défaut d’un test.

### Menu Outils

Un menu de la barre latérale qui ouvre des fichiers, lance la visite guidée et l’exemple hors ligne, reconstruit l’index et affiche la version et la licence.

Sans la barre latérale, les mêmes actions se trouvent dans le [menu](#menu), dans [Tous les tests](#all-checks) et sur la [page Paramètres](#settings-page).

**Voir un exemple** compare deux tests simulés. Ils sont enregistrés dans `examples`, dans le [dossier de données](#data-folder), et peuvent être supprimés.

Dans le terminal : `modelshot demo`, `modelshot history --rebuild` et `modelshot --version`.

### Raccourcis clavier

Les raccourcis dépendent du caractère produit par la touche et fonctionnent donc avec toutes les dispositions de clavier. Aucun ne lance un test.

| Action | Touches |
| --- | --- |
| Nouveau test | Ctrl+N |
| Rechercher | Ctrl+K ou Ctrl+F |
| Vos modèles, Tous les tests, Jeux de questions, Planification, Marketplace | Ctrl+1 à Ctrl+5 |
| Ouvrir un fichier | Ctrl+O |
| Paramètres | Ctrl+, |
| Revenir en arrière et avancer | Alt+Gauche et Alt+Droite |
| Onglets d’un résultat | 1 à 4 |
| Réponse suivante et précédente | Bas ou J, Haut ou K |
| Barre latérale | Ctrl+B |
| Taille du texte | Ctrl+`+`, Ctrl+`-` et Ctrl+`0` |
| Aide de l’élément actif | F1 |
| Liste des raccourcis | Ctrl+/ |

Sous macOS, utilisez Commande, y compris pour revenir en arrière et avancer. Si votre clavier n’a pas de touche dédiée à `/`, saisissez ce caractère comme d’habitude : sur un clavier français, le dernier raccourci est Ctrl+Maj+:.

### Reconstruire l’index

Relit tous les fichiers de tests et reconstruit la liste. Les fichiers ne sont pas modifiés.

À utiliser si un test manque dans la liste ou si l’application affiche **Index indisponible. Les fichiers locaux sont lus directement.** Seuls les fichiers `.modelshot` placés directement dans `snapshots` apparaissent.

Dans le terminal : `modelshot history --rebuild`.

## Fichiers et confidentialité

### Dossier de données

L’emplacement où Modelshot conserve les tests, les jeux de questions et les paramètres. Désinstaller l’application ne le supprime pas.

| Système | Emplacement |
| --- | --- |
| Windows | `%LOCALAPPDATA%\Modelshot\data` |
| macOS | `~/Library/Application Support/io.github.occarjlg6.Modelshot` |
| Linux | `~/.local/share/modelshot`, ou sous `XDG_DATA_HOME` |

| Nom | Contenu |
| --- | --- |
| `snapshots` | Un fichier par test |
| `benchmarks` | Votre bibliothèque |
| `exports` | Rapports, images et feuilles de réponses |
| `examples`, `recovered` | Exemples simulés et fichiers des tests récupérés |
| `marketplace` | Liste conservée et session |
| `preferences.json`, `saved.json`, `interface.json` | Valeurs par défaut, modèles et profils enregistrés, et paramètres de l’application |
| `history.sqlite3` | Index de la liste, qui peut être reconstruit |

Pour changer de dossier, attribuez à `MODELSHOT_HOME` un chemin absolu avant de lancer l’application ou d’exécuter une commande.

```sh
export MODELSHOT_HOME="$HOME/modelshot-work"
modelshot-desktop
```

Dans PowerShell, utilisez `$env:MODELSHOT_HOME = "$HOME\modelshot-work"`.

Dans le terminal : `modelshot paths`.

### Sauvegarder ou déplacer les données

Copiez le dossier de données quand Modelshot est fermé. Il n’y a pas de sauvegarde automatique.

Sur le nouvel ordinateur, installez la même version ou une version plus récente. Ouvrez puis fermez Modelshot avant de copier les fichiers dans le dossier de données.

- Ne copiez pas le dossier `marketplace`. Son fichier de session donne accès à votre compte. Ignorez aussi `history.sqlite3`, que Modelshot reconstruit automatiquement.
- Les clés API enregistrées sont dans le trousseau de mots de passe du système. Saisissez-les à nouveau sur le nouvel ordinateur.
- Gardez le dossier sur un disque local. Certains lecteurs réseau ne prennent pas en charge le verrouillage de fichiers nécessaire à un test.

> Les fichiers ne sont pas chiffrés. Quiconque a accès à la copie peut lire les questions et les réponses.

Dans le terminal : `modelshot verify FILE` vérifie un test copié.

### Informations privées

Modelshot ne collecte aucune donnée d’utilisation. Vos données restent sur cet ordinateur, sauf pour les connexions indiquées ici.

| Action | Ce qui est envoyé |
| --- | --- |
| Test dans le cloud | Le fournisseur reçoit les questions, le prompt système, les paramètres et la clé API. |
| Consultation du coût sur OpenRouter | Si la réponse contient un identifiant de requête sans indiquer le coût, Modelshot envoie cet identifiant et la clé API à OpenRouter. |
| Serveur local | Questions, prompt système et paramètres. Le serveur peut les transmettre. |
| **Charger les modèles** | Une demande de liste, avec la clé d’un fournisseur cloud |
| [Juge IA](#ai-judge) | Le fournisseur du juge reçoit la question, la réponse attendue, les critères et la réponse du modèle testé. |
| **Marketplace** | Demandes de listes et de fichiers, et ce que vous publiez, notez ou signalez |

Les tests, les rapports et les jeux de questions sont des fichiers en clair. Un test contient les questions, les réponses, le prompt système, les paramètres et les coûts. Seul un [rapport agrégé](#export-a-report) les exclut.

Modelshot refuse d’enregistrer ou d’envoyer un texte dans lequel il reconnaît une de vos clés API, et supprime les réponses qui en contiennent une. Il ne reconnaît que les clés complètes : révoquez toute clé qui a pu être exposée.

Signalez les vulnérabilités en privé depuis la [page de sécurité](https://github.com/occarjlg6/modelshot/security).

### Préférences endommagées

Si les préférences sont illisibles, Modelshot démarre avec les valeurs par défaut. Les tests ne sont pas affectés.

Pour `preferences.json`, sélectionnez **Garder l’ancien fichier et réinitialiser**. Pour `saved.json`, sélectionnez **Détails** › **Garder l’ancien fichier et recommencer**. Modelshot déplace l’ancien fichier dans un sous-dossier du [dossier de données](#data-folder). Vous pouvez l’ouvrir dans un éditeur de texte. Si le fichier `interface.json` est endommagé, Modelshot le remplace sans avertissement.

Dans le terminal : `modelshot config --reset` et `modelshot saved reset`.

## Ligne de commande

### Bases de la ligne de commande

La commande modelshot pose les mêmes questions et lit les mêmes fichiers que l’application. Elle n’a pas besoin d’un environnement graphique.

Elle emploie les mots des fichiers : un `snapshot` est un test, un `benchmark` est un jeu de questions et le `baseline` est le test précédent.

```sh
modelshot demo
modelshot snapshot --model mock:perfect --seed 42
modelshot history
```

`modelshot COMMAND --help` explique toutes les options d’une commande. Le même texte figure dans la [référence des commandes](https://modelshot.dev/docs/command-line/reference/), en anglais.

**Noms de tests.** Pour `SNAPSHOT`, indiquez un chemin, un préfixe unique de l’ID d’au moins quatre caractères, `latest` ou `baseline`. Un fichier du même nom dans le répertoire courant est prioritaire.

**Autorisation.** Pour les requêtes cloud, Modelshot exige `--allow-remote` et ne demande aucune confirmation supplémentaire. Utilisez `--dry-run` pour examiner les requêtes avant l’envoi.

**Fichiers.** Les fichiers existants ne sont jamais écrasés. Sans `--out`, les tests sont enregistrés dans le [dossier de données](#data-folder).

**Codes de sortie**

| Code | Signification |
| --- | --- |
| 0 | Succès. Un test est réussi si au moins une réponse est complète. |
| 1 | La commande ou un contrôle demandé a échoué. |
| 2 | Arguments non valides. |
| 130 | Arrêt par Ctrl+C, ou fermeture du programme qui lisait la sortie. |

Modelshot écrit les résultats sur la sortie standard et les messages d’erreur et de progression sur la sortie d’erreur standard.

**Variables d’environnement**

| Variable | Usage |
| --- | --- |
| `MODELSHOT_HOME` | Chemin complet du [dossier de données](#data-folder) |
| `MODELSHOT_MARKETPLACE` | Dossier ou adresse `https` d’une autre [marketplace](#marketplace-page) |
| `ANTHROPIC_API_KEY`, `OPENAI_API_KEY`, `GEMINI_API_KEY`, `OPENROUTER_API_KEY` | [Clés API](#api-key) |

### Commandes de configuration

Préparent le dossier de données, définissent les valeurs par défaut des nouveaux tests et affichent le guide.

| Commande | Usage |
| --- | --- |
| `init` | Crée le dossier de données et affiche son chemin |
| `paths` | Indique où sont conservés les fichiers. `--only snapshots` affiche un seul chemin. |
| `config` | Affiche ou change les [valeurs par défaut](#save-defaults). `--reset` les rétablit. |
| `demo` | Crée et compare deux tests simulés |
| `manual` | Affiche une section, cherche dans le guide ou l’enregistre avec `--out FILE.pdf` |

```sh
modelshot config --provider ollama --model llama3.2
modelshot manual output token cap
```

### Commandes pour tester et répéter

Testez un modèle une fois, répétez un test ou répétez-le de façon planifiée.

| Commande | Usage |
| --- | --- |
| `snapshot` | Pose les questions et enregistre les réponses |
| `recheck SNAPSHOT` | Les pose à nouveau et affiche la comparaison |
| `watch SNAPSHOT` | Les répète à intervalle régulier tant que le terminal est ouvert |
| `prepare` | Crée une feuille de réponses pour un [import manuel](#manual-import) |
| `import` | Note une feuille remplie |

```sh
modelshot snapshot --provider openai --model MODEL_ID --dry-run
modelshot recheck latest --model mock:regressed
modelshot watch latest --every 6h --runs 7
```

> `--allow-remote` autorise l’envoi des questions à un fournisseur cloud, qui peut les facturer. Dans `watch`, l’option couvre tous les tests.

`recheck` et `watch` héritent des paramètres et des limites du test. `--unset NAME` retire l’un d’eux. Si vous changez de fournisseur, indiquez aussi `--model`. Le prompt système est alors abandonné, sauf si vous ajoutez `--keep-system-prompt`.

`watch` a besoin de `--runs` avec un fournisseur cloud. La commande se termine après le dernier test, quand `--stop-at` est atteint ou quand un test échoue.

`prepare --baseline SNAPSHOT` reprend les questions répétées d’un test. Conservez le fichier `.private.json` dans le même dossier que la feuille de réponses.

### Commandes de lecture

Affichez, comparez, vérifiez ou parcourez vos tests hors ligne. Ces commandes ne modifient aucun fichier.

| Commande | Usage |
| --- | --- |
| `inspect SNAPSHOT` | Paramètres, scores et réponses |
| `compare BASELINE LATEST` | Ce qui a changé, avec le test exact |
| `find` | Cherche dans les questions et les réponses |
| `verify` | Vérifie la somme de contrôle, les questions et les notes automatiques |

```sh
modelshot inspect latest --only below --list
modelshot inspect latest --task replay-001 --text
modelshot compare baseline latest --details
```

Pour les tests au format actuel, `compare --fail-on-regression` renvoie 1 si le [test exact](#interpreting-score-changes) détecte une baisse : p est inférieur ou égal à 0,05 et plus de réponses sont passées de justes à fausses que l’inverse. Le code est aussi 1 si le test est impossible, à cause de plusieurs essais par question, de moins de six questions répétées comparables, d’un test comparé à lui-même ou d’une copie renotée. Un score plus bas ne suffit pas. Sans cette option, une comparaison réussie renvoie 0 même en cas de baisse.

`--threshold` signale les écarts de score qui atteignent cette valeur. L’option n’influe ni sur le test exact ni sur le code de sortie. La valeur par défaut est 0,05, soit 5 points de pourcentage.

### Commandes de notation et d’évaluation

Notent à nouveau des réponses enregistrées, par une règle, une personne ou un juge. Le résultat est un nouveau test.

| Commande | Usage |
| --- | --- |
| `regrade` | Applique à nouveau les règles automatiques, hors ligne |
| `review SNAPSHOT` | Liste les réponses en attente d’évaluation humaine, affiche une réponse ou enregistre sa note |
| `judge` | Envoie une réponse rédigée à un [juge IA](#ai-judge) |

```sh
modelshot review latest --task replay-007 --reviewer "Ana" \
    --mark "pass:Explains R1 correctly." \
    --mark "pass:Explains the hold under R2." \
    --mark "fail:Leaves out the limit in R3."
```

Indiquez un `--mark` par critère, dans l’ordre. `--verdict FILE` les lit dans un fichier JSON.

> `judge` envoie la question, la réponse attendue, les critères et la réponse du modèle testé. Dans le cloud, `--allow-remote` est obligatoire et le fournisseur peut facturer la requête.

Si le verdict du juge est inexploitable, sa réponse est enregistrée, la note ne change pas et le code de sortie est 1.

### Commandes d’export et d’historique

Créent des rapports et des images, affichent la liste des tests et récupèrent les tests interrompus.

| Commande | Usage |
| --- | --- |
| `export SNAPSHOT` | Crée un [rapport](#export-a-report) HTML ou JSON. `--redact` exclut les textes et les noms. |
| `share SNAPSHOT` | Crée une [image](#share-an-image). `--copy` la place dans le presse-papiers. |
| `history` | Affiche la liste des tests. `--json` donne les ID et les chemins complets. |
| `delete MODEL` | Affiche les tests d’un [modèle](#delete-a-model). `--yes` les supprime. |
| `baseline` | Choisit le [test précédent](#earlier-check) |
| `trend` | Montre l’évolution du score d’une série |
| `recover` | Enregistre les réponses d’une [test interrompu](#interrupted-damaged-and-duplicate-files), sans rien envoyer |

```sh
modelshot history --since 7d --model llama3.2
modelshot export latest --baseline baseline --out report.html
modelshot share latest --baseline baseline --copy
```

À partir de trois tests, `trend` décrit la tendance en points de pourcentage. La commande indique la pente par test, le plus grand écart entre deux tests consécutifs et la plus forte baisse par rapport à un maximum antérieur. Ces mesures sont descriptives et ne constituent pas un test statistique.

### Commandes de benchmark

Créent, vérifient et conservent des jeux de questions. Toutes fonctionnent hors ligne.

| Commande | Usage |
| --- | --- |
| `benchmark list` | Affiche la bibliothèque, les tailles de jeu de questions disponibles et l’exemple public |
| `benchmark show NAME` | Décrit un jeu de questions. `--questions` affiche les questions. |
| `benchmark new` | Crée une feuille, ou importe un tableau avec `--from FILE` |
| `benchmark edit NAME` | Commence une nouvelle version |
| `benchmark check FILE` | Indique ce qui manque |
| `benchmark try FILE` | Note un exemple de réponse |
| `benchmark save FILE` | Enregistre une feuille dans la bibliothèque |
| `benchmark add FILE` | Ajoute à la bibliothèque un jeu de questions terminé |
| `benchmark export NAME` | Crée une copie à partager |

```sh
modelshot benchmark new --example --out quiz.json
modelshot benchmark check quiz.json
modelshot benchmark try quiz.json --question 1 --answer 85
modelshot benchmark save quiz.json
modelshot snapshot --model mock:perfect --pack Everyday-questions
```

Chaque entrée de la feuille JSON doit contenir `question` et `answer`. Avec `"rule": "written"`, fournissez `criteria` à la place de la réponse, qui devient facultative. Pour les questions à variantes, placez `question`, `answer` et l’éventuel champ `explanation` dans chaque élément de `versions`. Les champs `topic`, `skill`, `level` et `id` sont facultatifs.

`NAME` sélectionne la version la plus récente. Utilisez `Quiz@2` pour choisir la version 2 du jeu de questions Quiz.

### Commandes de la marketplace

Permettent de trouver, télécharger, publier et noter des jeux de questions partagés, ou de tenir une liste pour une équipe.

| Commande | Usage |
| --- | --- |
| `marketplace list`, `show`, `get` | Parcourir la liste, lire les détails et [télécharger](#download-a-shared-question-set). Aucun compte n’est nécessaire. |
| `marketplace login`, `logout`, `account` | [Se connecter](#sign-in-to-a-marketplace), se déconnecter et afficher votre compte |
| `marketplace prepare`, `publish`, `withdraw` | [Publier](#publish-a-question-set) une version ou la retirer |
| `marketplace ratings`, `rate`, `unrate` | Lire, donner et supprimer des [notes](#rate-a-shared-question-set) |
| `marketplace report`, `unreport` | Envoyer et supprimer un [signalement](#report-a-shared-question-set) |
| `marketplace delete-account` | Supprime le compte et tout ce qu’il a publié |
| `marketplace accept`, `index` | Tiennent une liste dans un dossier |
| `marketplace moderate` | Pour les modérateurs : `list`, `read`, `approve`, `hide`, `ratings`, `hide-rating`, `close-reports` et `close-account` |

Préparez le fichier à publier. Au premier appel, `publish` affiche l’adresse et la date des conditions d’utilisation sans envoyer le fichier. Relancez la commande avec `--accept-terms DATE` pour accepter ces conditions et publier le jeu de questions.

```sh
modelshot marketplace prepare my-quiz \
    --title "Dates and calendars" \
    --summary "Counts days and compares time zones." \
    --author "Ana" --topics "dates, planning" --out dates.json
modelshot marketplace publish dates.json
```

> `moderate hide` et `moderate hide-rating` agissent immédiatement et sont irréversibles. `withdraw`, `delete-account` et `moderate close-account` indiquent seulement ce qu’elles feraient, jusqu’à ce que vous ajoutiez `--yes`.

**Une liste pour une équipe.** Une marketplace peut être un dossier sur un lecteur partagé ou un serveur web. Ajoutez-y des fichiers préparés et donnez à `MODELSHOT_MARKETPLACE` son chemin ou son adresse `https` sur chaque ordinateur.

```sh
mkdir team-list
modelshot marketplace accept dates.json --catalog team-list
modelshot marketplace list --from team-list
```

### Commandes de clés et de modèles

Gèrent les clés, les modèles et les profils depuis le terminal.

| Commande | Usage |
| --- | --- |
| `key list` | Indique la source de la clé pour chaque fournisseur |
| `key save PROVIDER` | Enregistre une clé dans le [trousseau de mots de passe](#remember-a-key) |
| `key check PROVIDER` | Demande au fournisseur s’il accepte la clé |
| `key unlock` | Déverrouille le trousseau de mots de passe |
| `key forget PROVIDER` | Supprime la clé enregistrée. Si elle a été exposée, révoquez-la chez le fournisseur. |
| `models --provider PROVIDER` | Affiche les modèles d’un fournisseur |
| `saved model` | `list`, `add`, `edit` et `delete` pour les [modèles enregistrés](#saved-models) |
| `saved profile` | `list`, `show`, `add`, `edit`, `copy` et `delete` pour les [profils de paramètres](#settings-profiles) |
| `saved reset` | Met de côté un `saved.json` endommagé |

`--key-from` choisit la clé d’un test : `auto` (la variable d’environnement, puis la clé enregistrée), `env`, `saved`, `ask` (saisie masquée) ou `stdin`.

Ne passez jamais de clé en argument. Elle pourrait être conservée dans l’historique du shell.

```sh
modelshot key save anthropic
modelshot models --provider ollama --search llama
modelshot saved model add ollama llama3.2 --name home
modelshot saved profile add careful --temperature 0 --retries 2
modelshot snapshot --saved-model home --saved-profile careful
```

### Commandes de plan d’étude

Aident à choisir le nombre de questions et à contrôler les niveaux de difficulté.

| Commande | Usage |
| --- | --- |
| `calibrate` | Scores des questions nouvelles par compétence et par niveau, pour voir si les niveaux élevés étaient plus difficiles |
| `power` | À quelle fréquence une comparaison de cette taille détecterait un écart réel |
| `sandbox` | Vérifie si Docker peut exécuter les [programmes Rust](#code-execution) |

```sh
modelshot power --pairs 50 --discordance 0.30 --effect 0.15
```

Avec 50 questions, 30 % de réponses qui changent et 15 points de pourcentage entre les pertes et les gains, la puissance est de 40,67 %. Une étude de cette taille manquerait l’écart plus d’une fois sur deux. Le calcul suppose des questions indépendantes avec un seul essai chacune.

## Dépannage

### L’application ne démarre pas

Démarrez l’application depuis un terminal et lisez la dernière ligne, qui indique la cause.

- Linux : `./modelshot-desktop`
- macOS : `./Modelshot.app/Contents/MacOS/modelshot-desktop`
- PowerShell : `.\modelshot-desktop.exe 2>&1 | ForEach-Object { "$_" }`

| Message | Solution |
| --- | --- |
| **A graphical session is required.** | Démarrez-la dans une session de bureau ou utilisez la [ligne de commande](#command-line-basics). |
| **Missing Linux keyboard libraries.** | Installez les paquets ci-dessous. |
| **MODELSHOT_HOME must be an absolute path** | Indiquez un chemin complet ou supprimez la variable. |
| **cannot save a file in the folder** | Vérifiez les autorisations et l’espace libre. |
| **winit** ou **glutin** | Mettez à jour le pilote graphique. Sous Linux, installez aussi les paquets ci-dessous. |

Sous Debian ou Ubuntu :

```sh
sudo apt-get install libx11-6 libxcursor1 libxi6 libxrandr2 \
  libxcb1 libxkbcommon0 libxkbcommon-x11-0 libwayland-client0 \
  libegl1 libgl1 libgl1-mesa-dri
```

Sous Windows, Modelshot nécessite Direct3D 12. Sans carte graphique, notamment dans certaines machines virtuelles, l’interface peut réagir lentement.

Les paquets ne sont pas signés. Avant d’en ouvrir un, comparez la somme de contrôle avec celle de la [page des versions](https://github.com/occarjlg6/modelshot/releases). Sur Mac, le message selon lequel Apple n’a pas pu vérifier que « Modelshot » ne contient pas de logiciel malveillant signifie qu’Apple n’a pas contrôlé l’application. Si la somme correspond, fermez le message sans placer l’application dans la corbeille, puis choisissez **Ouvrir quand même** dans **Réglages Système › Confidentialité et sécurité**. Si le système indique que l’application est endommagée ou qu’elle endommagera votre ordinateur, supprimez-la.

### Un test ne démarre pas

Le message affiché sous le bouton ou dans le terminal indique ce qui manque. Aucune question n’a été envoyée.

| Message | Solution |
| --- | --- |
| **Votre serveur local exige une clé, mais Modelshot n’en envoie pas aux serveurs locaux.** | Désactivez la clé du serveur local. |
| **Impossible de joindre OpenAI. Vérifiez la connexion Internet, puis réessayez.** | Derrière un proxy, définissez `HTTPS_PROXY`, par exemple sur `http://proxy.example:8080`. Les scripts de proxy ne sont pas pris en charge. |
| **Les fichiers de ce disque ne peuvent pas être verrouillés : deux programmes pourraient en modifier un en même temps.** | Déplacez le [dossier de données](#data-folder) sur un disque local. |
| **Refus d’utiliser ou d’enregistrer des données qui contiennent la clé d’un fournisseur** | Retirez la clé API de la question, du nom ou du prompt système. |
| **Le test précédent et le modèle doivent être tous deux réels ou tous deux simulés.** | Choisissez un autre modèle ou un autre [test précédent](#earlier-check). |
| **the key in OPENAI_API_KEY cannot be used** | Corrigez ou supprimez la variable. Aucune autre clé n’est essayée. |
| **remote access requires explicit --allow-remote** | Ajoutez `--allow-remote` pour autoriser l’envoi des requêtes et leur éventuelle facturation. |
| **a simulation sends no requests** | Choisissez un vrai modèle ou retirez le paramètre. |

Si une clé ne peut pas être enregistrée, voir [Conserver une clé](#remember-a-key).

### Échec des requêtes

Les requêtes qui échouent ne donnent lieu à aucune note. Ouvrez une réponse non notée pour consulter son état et le code HTTP.

| Code ou état | Cause et solution |
| --- | --- |
| HTTP 400 | Le modèle refuse un paramètre ou son nom est incorrect. Vérifiez l’[identifiant](#model-identifier) et videz les champs [température](#temperature), [top p](#top-p) et [effort de raisonnement](#reasoning-effort). |
| HTTP 401 ou 403 | La clé est fausse, révoquée ou sans accès au modèle. Un serveur local doit accepter les requêtes sans clé. |
| HTTP 404 | Le modèle ou l’adresse n’existe pas. |
| HTTP 429, **Limite du fournisseur** | Le quota est épuisé, ou la limitation dure plus de [cinq minutes](#check-progress). Vérifiez le quota et le crédit de votre compte, ou réessayez plus tard. |
| HTTP 5xx | Erreur du fournisseur. Réessayez plus tard ou consultez le journal du serveur local. |
| **Délai dépassé** | Augmentez le [délai d’attente](#timeout). |
| **Erreur réseau** | Vérifiez votre connexion ou assurez-vous que le serveur local répond à l’[adresse du serveur](#server-address) indiquée. |
| **Tronquée** | Augmentez la [limite de sortie](#output-token-cap). Si le contexte du modèle est plein, agrandissez-le : jusqu’à 12 000 tokens pour **Rapide** et 40 000 pour les autres tailles et pour le niveau 3. |
| **Supprimée** | La réponse contenait votre clé. Remplacez la clé et contrôlez le serveur. |

Le test s’arrête après trois échecs identiques de suite, et immédiatement si la clé est refusée. Les réponses reçues sont conservées. Une fois le problème résolu, [retestez](#check-again) ou lancez un nouveau test.

> Les requêtes arrêtées ou dont le délai est dépassé ont pu être facturées. Consultez votre compte avant de relancer un test.

### Un fichier ne s’ouvre pas

Le fichier est illisible ou sa vérification a échoué. Modelshot ne le modifie pas et ne peut pas le réparer.

| Message | Cause et solution |
| --- | --- |
| **Le SHA-256 du test ne correspond pas.** | Le contenu a changé après l’enregistrement. Copiez à nouveau l’original. |
| **Le fichier n’est pas un test de Modelshot, ou il est endommagé.** | Un autre type de fichier ou une copie incomplète. |
| **Ce fichier vient d’une version plus récente de Modelshot. Mettez Modelshot à jour.** | Installez la version actuelle. |
| **Données enregistrées, cas de test, paramètres ou notation incohérents.** | Les notes ne découlent pas des réponses. Ne vous fiez pas aux scores. |
| **Les questions enregistrées diffèrent de celles du générateur.** | Les questions ne correspondent pas à la graine. Ne vous fiez pas aux scores. |
| **Erreur de lecture ou d’écriture du test** | Vérifiez l’état du disque et les droits d’accès. Le message précise la cause. |
| **Refus d’utiliser ou d’enregistrer des données qui contiennent la clé d’un fournisseur** | Le fichier contient une de vos clés API. Révoquez-la chez le fournisseur. |

Pour une feuille de réponses, conservez le fichier `.private.json` dans le même dossier, sous son nom d’origine. Si une entrée ne correspond plus, rétablissez le texte et la position d’origine de la question.
