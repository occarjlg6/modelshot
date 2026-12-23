# Guide de Modelshot

Référence de tous les écrans, options et commandes de Modelshot. Pour ouvrir la section d’un élément dans l’application, choisissez le « ? » à côté de lui, ou maintenez Ctrl et cliquez dessus.

## Démarrage

### Présentation

Modelshot soumet un benchmark à un modèle d’IA et enregistre les questions, les réponses et les scores dans un instantané. Relancez le benchmark plus tard pour comparer les deux instantanés réponse par réponse.

Un modèle peut répondre différemment à la même question d’une exécution à l’autre, et un fournisseur peut modifier sans préavis un modèle qu’il héberge. Les instantanés conservent les données nécessaires pour comparer les exécutions.

1. **Prendre un instantané.** Choisissez un modèle et un benchmark. Modelshot envoie les questions, note les réponses et enregistre le tout dans un seul fichier. Voir [Nouvel instantané](#new-snapshot).
2. **Retester.** Modelshot repose les questions de l’instantané. La plupart des benchmarks ajoutent aussi des questions nouvelles du même type. Voir [Retester](#recheck).
3. **Comparer.** Chaque réponse qui a changé s’affiche à côté de la précédente, avec la raison de son score. Voir [Page des résultats](#results-page).

Un instantané comporte un ou deux scores. **Répétées** porte sur les questions reposées mot pour mot : chaque réponse peut être appariée à une réponse précédente. **Nouvelles** porte sur des questions nouvelles du même type. Les benchmarks à questions fixes n’ont que le score des questions répétées.

Limites des résultats :

- Un score plus bas ne prouve pas que le modèle a changé. Une variation aléatoire, les paramètres, des réponses manquantes ou une évolution du service du fournisseur peuvent aussi influer sur un score. Voir [Interpréter les écarts de score](#interpreting-score-changes).
- Un score porte sur les questions de ce benchmark. Il ne mesure pas la qualité générale du modèle.

Vous pouvez utiliser les benchmarks intégrés, [créer les vôtres](#new-benchmark) ou en télécharger un depuis la [Marketplace](#marketplace-page).

Les fichiers sont stockés sur cet ordinateur. Les questions ne sont envoyées qu’au fournisseur dans le cloud que vous autorisez pour une exécution, ou à un serveur local, qui peut les transmettre. Voir [Données envoyées aux fournisseurs](#data-sent-to-providers) et [Informations privées](#private-information).

Ce guide décrit l’application de bureau. Les lignes qui commencent par « Dans le terminal » indiquent la commande équivalente. Voir [Bases de la ligne de commande](#command-line-basics).

### Démarrage rapide

Prenez deux instantanés simulés et comparez-les. Aucun compte, aucune clé API ni aucune connexion réseau n’est nécessaire, et rien n’est facturé.

Tant qu’aucun instantané n’est enregistré, la page **Instantanés** propose ces options :

| Option | Résultat |
| --- | --- |
| **Suivre la visite guidée** | Montre les écrans principaux sur un exemple simulé. Une fois la visite terminée, le bouton devient **Refaire la visite guidée**. Voir [Visite guidée](#guided-tour). |
| **Nouvel instantané** | Ouvre le formulaire d’un instantané. |
| **Ouvrir un fichier d’instantané…** | Ouvre un fichier existant. Voir [Ouvrir un fichier d’instantané](#open-a-snapshot-file). |
| **Écrire vos propres questions** | Crée un benchmark. Voir [Nouveau benchmark](#new-benchmark). |

Pour prendre et comparer deux instantanés :

1. Choisissez **Nouvel instantané**. Sur une nouvelle installation, **Simulation**, **Toutes correctes** et **Rapide** sont sélectionnés.
2. Choisissez **Prendre l’instantané**. Le résultat indique **Les 12 réponses ont obtenu tous les points**.
3. Choisissez **Retester**, ouvrez **Changer de modèle**, sélectionnez **Certaines incorrectes**, puis choisissez **Prendre l’instantané**. Modelshot repose les questions, enregistre un second instantané et ouvre la comparaison.
4. Lisez le résultat : **2 questions répétées sur 6 ont un score plus bas**. Le score **Répétées** est passé de 100,0 % à 66,7 % sur les mêmes questions. Le score **Nouvelles** affiche les mêmes valeurs sur des questions différentes. **6/6 notées dans chaque exécution** signifie qu’aucune réponse ne manque.
5. Regardez **Test exact**. Le résultat est **Non concluant** : deux réponses perdues ne suffisent pas à exclure une variation aléatoire.
6. Choisissez **Voir les 2 réponses qui ont changé**. Pour chaque réponse s’affichent la question, la réponse attendue, les réponses **Avant** et **Après**, et **Pourquoi ce score**. Appuyez sur la flèche bas pour passer à la réponse suivante.
7. Choisissez **Analyse** pour voir les scores de chaque ensemble de questions.

Ces chiffres sont simulés et ne mesurent aucun modèle réel.

**Lancer l’exemple hors ligne**, sous **Outils**, ouvre une comparaison semblable sans que vous preniez d’instantanés. À chaque lancement, deux petits fichiers sont enregistrés dans le dossier `examples` de votre [dossier de données](#data-folder). Ils ne figurent pas dans **Instantanés**.

Pour tester un modèle réel, choisissez un [Fournisseur](#provider). Avant tout envoi, une page de vérification indique le nombre maximal de requêtes. Les exécutions dans le cloud exigent aussi votre autorisation, car elles peuvent être facturées. Voir [Vérification des requêtes](#review-requests).

Dans le terminal, `modelshot demo` crée l’exemple et affiche la comparaison.

### Visite guidée

Une présentation en huit étapes des principales parties de l’application, sur un exemple simulé. Elle n’envoie aucune requête et rien n’est facturé.

Pour la démarrer, choisissez l’un de ces éléments :

- **Suivre la visite guidée** sur la page d’accueil, sous **Outils** ou dans les [Paramètres](#settings-page).
- L’étape du même nom dans la liste des [premiers pas](#first-steps).
- L’action du même nom dans la [recherche](#search).

Chaque étape met en évidence une partie de la fenêtre et assombrit le reste. À côté, une carte décrit ce qui est affiché. Elle contient ces boutons :

| Bouton | Touche | Effet |
| --- | --- | --- |
| **Suivant** | Flèche droite ou Entrée | Passe à l’étape suivante. |
| **Précédent** | Flèche gauche | Revient à l’étape précédente. Absent de la première étape. |
| **Terminer** | Flèche droite ou Entrée | Termine la visite, à la dernière étape. |
| La croix, **Terminer la visite** | Échap | Interrompt la visite. |

**1 sur 8** indique l’étape en cours. Pendant la visite, les clics en dehors de la carte n’ont aucun effet. Le point d’interrogation de la carte, ou F1, ouvre ce guide.

Les étapes 1 à 4 expliquent une comparaison : le résultat, les deux scores, le test exact et la carte des réponses. L’étape 5 ouvre une réponse. L’étape 6 présente **Retester**. Les étapes 7 et 8 montrent le formulaire d’un nouvel instantané et les informations affichées avant tout envoi.

Après **Terminer**, le formulaire d’un nouvel instantané reste ouvert, avec vos saisies précédentes. L’exemple se ferme, et vous retrouvez l’instantané et la [référence](#baseline) que vous aviez. Si vous interrompez la visite, vous revenez à la page où vous étiez. Si rien n’était ouvert ni enregistré, l’exemple reste ouvert pour que vous puissiez l’explorer.

La visite ne prend aucun instantané en votre nom et ne donne aucune autorisation d’interroger un modèle. À chaque démarrage, elle enregistre deux petits fichiers dans le dossier `examples` de votre [dossier de données](#data-folder).

Si vous interrompez la visite alors qu’un formulaire de nouveau test était ouvert, vous revenez à l’instantané et non au formulaire. La visite ne peut pas démarrer pendant une exécution que vous avez lancée. Si vous déposez un fichier sur la fenêtre, la visite se termine et le fichier s’ouvre.

Dans le terminal, il n’y a pas de visite guidée. `modelshot demo` crée le même exemple simulé et indique les commandes à exécuter ensuite.

### Premiers pas

Une liste de quatre tâches d’introduction, en haut de la page Instantanés. Chacune est cochée dès que vous l’avez effectuée.

| Étape | Effet | Cochée quand |
| --- | --- | --- |
| **Suivre la visite guidée** | Démarre la [visite guidée](#guided-tour). | Vous êtes allé jusqu’au bout et avez choisi **Terminer**. |
| **Prendre un instantané** | Aucun. La liste n’apparaît qu’après votre premier instantané. | Un instantané est enregistré. |
| **Retester l’instantané** | Ouvre le formulaire qui répète l’instantané le plus récent. Aucune question n’est envoyée tant que vous n’y lancez pas l’exécution. | Un instantané enregistré est un [nouveau test](#recheck), y compris s’il provient d’une planification ou d’un terminal. |
| **Écrire vos propres questions** | Ouvre la page d’un [nouveau benchmark](#new-benchmark). | Vous avez enregistré un benchmark écrit ou modifié dans l’application. |

**Étapes terminées : 2 sur 4** compte les étapes cochées. Une étape terminée reste dans la liste, mais n’est plus sélectionnable. Un benchmark simplement importé ou téléchargé ne valide pas la dernière étape.

La liste s’affiche tant que vous avez de un à cinq instantanés enregistrés. Elle disparaît quand les quatre étapes sont terminées, ou au sixième instantané.

Pour la faire disparaître plus tôt, choisissez **Masquer**. Pour la réafficher, activez **Premiers pas** sous **Pour commencer** dans les [Paramètres](#settings-page). [Rétablir les valeurs par défaut](#restore-defaults) la réaffiche aussi. Masquer la liste n’a aucun autre effet.

Dans le terminal, les étapes équivalentes sont `modelshot snapshot`, `modelshot recheck latest` et `modelshot benchmark new --out quiz.json`.

### Présentation de l’interface

La barre latérale ouvre les pages de l’application. La zone principale affiche la page en cours, avec son titre et ses actions en haut.

La barre latérale contient, de haut en bas :

| Élément | Contenu |
| --- | --- |
| **Nouvel instantané** | Le formulaire d’un [nouvel instantané](#new-snapshot). |
| **Rechercher…** | Une recherche commune aux pages, aux options, aux instantanés et aux réponses. Voir [Recherche](#search). |
| **Instantanés** | Vos résultats enregistrés. Voir [Page Instantanés](#snapshots-page). |
| **Benchmarks** | Les séries de questions. Voir [Page Benchmarks](#benchmarks-page). |
| **Planification** | Les nouveaux tests à fréquence fixe. **Active** à côté signifie qu’une [planification](#active-schedule) est en place. Un nombre comme **3/12** compte les réponses de son exécution en cours. |
| **Marketplace** | Les benchmarks partagés par d’autres personnes. Voir [Page Marketplace](#marketplace-page). |
| **Récents** | Jusqu’à sept de vos instantanés les plus récents, moins si la fenêtre est basse. |
| **Guide** | Ce guide. Choisissez-le de nouveau pour le fermer. Voir [Aide contextuelle](#contextual-help). |
| **Paramètres** | La taille du texte, les couleurs et d’autres options. Voir [Page Paramètres](#settings-page). |
| **Outils** | Un menu pour les fichiers, la visite guidée et d’autres actions. Voir [Menu Outils](#tools-menu). |

Les flèches à côté du nom Modelshot permettent de [revenir en arrière et d’avancer](#back-and-forward) entre les écrans.

Sous **Récents**, choisissez un instantané pour l’ouvrir. Celui qui est ouvert figure en premier s’il est plus ancien ou si son fichier est dans un autre dossier. Un signet marque la [référence](#baseline). À droite figure l’âge de l’instantané, comme **<1 min** pour moins d’une minute, **5 min** pour des minutes, **3 h** pour des heures, **2 j** pour des jours ou **1 a** pour des années. Survolez une ligne pour voir son benchmark, son fournisseur et l’heure exacte en UTC.

Dans une fenêtre étroite, la barre latérale se réduit à une bande d’icônes. C’est le cas quand la fenêtre a moins de 940 points de large, sans compter ce guide s’il est affiché à côté de la page. Le point est une unité qui grandit avec la taille du texte : un texte plus grand demande une fenêtre plus large. Survolez une icône pour lire son nom et son raccourci. Un point de couleur marque une planification active, et seul l’instantané ouvert reste affiché parmi les récents. Quand elle affiche les noms, vous pouvez aussi la réduire vous-même, avec le bouton à côté du nom Modelshot ou avec Ctrl et B. Voir [Barre latérale](#sidebar).

Pour agrandir ou réduire l’affichage, maintenez Ctrl et appuyez sur `+` ou `-`. Voir [Taille du texte](#text-size). Sur un Mac, appuyez sur Commande partout où ce guide indique Ctrl. Pour les autres touches, voir [Raccourcis clavier](#keyboard-shortcuts).

Emplacement des messages :

- Les problèmes et les avertissements s’affichent au-dessus de la page, les confirmations dans l’angle inférieur droit. Ils restent affichés jusqu’à ce que vous choisissiez la croix, **Fermer**, ou que vous fassiez autre chose. Après l’enregistrement d’un fichier, **Afficher dans le dossier**, dans la confirmation, ouvre le dossier qui le contient.
- Si vos préférences enregistrées sont illisibles au démarrage, un message propose **Garder l’ancien fichier et réinitialiser**. Voir [Préférences endommagées](#damaged-preferences).

Une exécution que vous lancez prend la place de la page. Jusqu’à sa fin, seuls **Guide** et le bouton de réduction fonctionnent dans la barre latérale, et la plupart des raccourcis sont désactivés. Voir [Progression d’une exécution](#run-progress). Une exécution planifiée a lieu en arrière-plan et ne change pas la page affichée.

Dans le terminal, `modelshot --help` affiche la liste des commandes. Elles lisent et écrivent les mêmes fichiers que l’application.

### Revenir en arrière et avancer

Revient à l’écran précédent, ou avance de nouveau au suivant. Les résultats s’ouvrent sur le même onglet, avec le même filtre et la même réponse, et un formulaire conserve ce que vous avez saisi.

| Moyen | Revenir en arrière | Avancer |
| --- | --- | --- |
| Flèches à côté du nom Modelshot | Flèche gauche | Flèche droite |
| Touches | Alt et Flèche gauche | Alt et Flèche droite |
| Souris à boutons latéraux | Bouton latéral arrière | Bouton latéral avant |

Sur un Mac, appuyez sur Commande au lieu d’Alt. Pendant la saisie dans un champ, ces touches déplacent le curseur. Les boutons de la souris et les flèches fonctionnent toujours, tout comme les touches Précédent et Suivant de certains claviers.

- Une autre page, un autre instantané, un autre benchmark, un autre onglet ou une autre section du guide est une étape. Un filtre, une réponse ou une recherche n’en est pas une.
- Revenir en arrière ne lance ni ne répète jamais une exécution et ne rétablit jamais une autorisation. Un formulaire qui réapparaît demande de nouveau ses autorisations, et la vérification avant une exécution n’est pas une étape.
- Un brouillon de benchmark modifié reste ouvert jusqu’à ce que vous l’enregistriez ou le supprimiez.
- Quand le pointeur est sur le guide, à côté d’une page ou par-dessus, les boutons latéraux mènent à la section précédente et à la suivante du guide, même pendant une exécution. À côté d’une page, quand il ne reste plus de section dans ce sens, ils changent de page, sauf pendant une exécution.
- Sinon, rien ne se passe pendant une exécution que vous avez lancée ou quand une boîte de dialogue, la recherche, la visite guidée ou le formulaire **Évaluer la réponse** est ouvert. Un menu ou un petit panneau ouvert, comme celui de **Exporter le rapport**, se ferme.
- Les 50 dernières étapes sont conservées jusqu’à la fermeture de l’application.

Dans le terminal, il n’y a ni pages ni commande correspondante.

### Recherche

Recherche dans les pages, les paramètres, les instantanés, les modèles, les benchmarks et les réponses. Tapez quelques lettres et appuyez sur Entrée pour ouvrir le résultat sélectionné.

Choisissez **Rechercher…** dans la barre latérale, ou appuyez sur Ctrl et K, ou sur Ctrl et F. Sur un Mac, remplacez Ctrl par Commande. Une liste s’ouvre par-dessus la page, avec un champ de saisie. Tant que le champ est vide, elle contient les pages, tous les instantanés enregistrés, les actions courantes, les thèmes de couleurs et la barre latérale. Pendant la saisie, elle ne garde que les éléments correspondants, en commençant par ceux dont le nom contient vos mots.

| Groupe | Contenu |
| --- | --- |
| **Aller à** | Toutes les pages, une comparaison et ce guide. |
| **Paramètres** | Les options d’un instantané, d’une planification et de la page des paramètres. Si un instantané est ouvert, aussi **Retester**, **Partager**, **Exporter le rapport** et les parties de son résultat. |
| **Instantanés enregistrés** | Tous les éléments de la page **Instantanés**, du plus récent au plus ancien, avec leur benchmark, leur fournisseur et leur âge. |
| **Modèles enregistrés** | Les modèles de votre liste. Voir [Modèles enregistrés](#saved-models). |
| **Profils de paramètres** | Vos groupes d’options enregistrés. Voir [Profils de paramètres](#settings-profiles). |
| **Benchmarks** | Les benchmarks intégrés et votre bibliothèque. |
| **Actions** | Des actions comme **Nouveau benchmark**, **Ouvrir un instantané…** et **Reconstruire l’index**. |
| **Apparence** | **Thème clair**, **Thème sombre** et **Thème du système**, appliqués immédiatement, ainsi que **Réduire la barre latérale** ou **Développer la barre latérale**. |
| **Dans le guide** | Jusqu’à cinq sections de ce guide qui contiennent votre saisie. Une question entière convient aussi. Tapez au moins trois lettres. |
| **Réponses de l’instantané ouvert** | Jusqu’à 50 réponses qui contiennent vos mots. Tapez au moins deux lettres. |

Tapez une partie d’un nom. Si vous tapez plusieurs mots, chacun doit figurer dans le nom ou dans le texte gris à côté. Les paramètres et la page **Planification** répondent aussi à des mots apparentés : « argent » trouve **Arrêt après ce coût communiqué (USD)**. **Aucun résultat.** signifie qu’aucune ligne ne contient tous vos mots.

Effet de chaque type de ligne :

- Une page ou un instantané s’ouvre. Une action est exécutée, comme depuis son menu.
- Un paramètre est affiché à son emplacement : sa page s’ouvre, défile jusqu’à lui et le met brièvement en évidence. Sa valeur ne change pas.
- Un paramètre qui ne s’applique pas indique pourquoi en gris, par exemple **Simulation (hors ligne) : aucune requête n’est envoyée.** Choisissez-le pour accéder à l’option à changer d’abord.
- Une réponse s’ouvre, avec vos mots surlignés.

La recherche de réponses porte sur les questions, les réponses attendues et les réponses de l’instantané ouvert en dernier. Dans une comparaison, elle porte aussi sur les réponses de l’exécution précédente aux questions communes aux deux exécutions. Elle ne lit pas les réponses des autres instantanés enregistrés.

Les flèches haut et bas déplacent la sélection, et Entrée valide la ligne sélectionnée. Échap, ou un clic en dehors de la liste, la ferme sans autre effet.

La recherche fonctionne uniquement sur cet ordinateur. Elle n’envoie jamais de question à un modèle et n’autorise jamais une exécution. Elle ne s’ouvre pas pendant une exécution que vous avez lancée, ni quand une autre boîte de dialogue est ouverte. Pour chercher seulement dans ce guide, utilisez son champ **Rechercher dans le guide**.

Dans le terminal, `modelshot find SNAPSHOT WORDS` cherche dans les réponses d’un instantané, `modelshot history --search WORDS` dans les instantanés, `modelshot benchmark list --search WORDS` dans les benchmarks et `modelshot manual WORDS` dans ce guide.

### Aide contextuelle

Chaque élément de l’interface documenté dans ce guide renvoie à sa section. L’ouverture de l’aide n’active pas l’élément.

Trois façons d’ouvrir l’aide :

- Choisissez le point d’interrogation à côté d’une option ou d’un titre pour ouvrir sa section. Survolez-le pour lire une réponse courte.
- Maintenez Ctrl, ou Commande sur un Mac, pendant un instant. Tous les éléments qui ont une section sont entourés, et une étiquette comme **Guide : Fournisseur** nomme la section sous le pointeur. Sans relâcher la touche, cliquez pour l’ouvrir. L’élément n’est pas activé : vous pouvez ouvrir l’aide de **Prendre l’instantané** sans lancer d’exécution.
- Appuyez sur F1 pour ouvrir la section de l’élément qui a le focus, ou celle de la page. La touche Tab déplace le focus d’un élément au suivant, et un contour indique où il se trouve.

Dans une fenêtre large, à partir d’environ 1160 points, le guide s’ouvre à côté de la page, qui reste utilisable. Dans une fenêtre plus étroite, il recouvre la page. Cliquez à côté pour le fermer. Dans les deux cas, le formulaire garde vos saisies et vos choix. Le point est une unité qui grandit avec la taille du texte.

Pour lire tout le guide, choisissez **Guide** dans la barre latérale. Il s’ouvre au début, ou à la dernière section consultée, et remplace la page, avec son sommaire à gauche. Pendant une exécution que vous avez lancée, il s’affiche à côté de celle-ci. Quand vous le fermez, la page revient dans l’état où vous l’avez laissée.

| Élément du guide | Fonction |
| --- | --- |
| **Rechercher dans le guide** | Trouve les sections qui contiennent tous vos mots. Vous pouvez aussi taper une question ou coller un message affiché. Entrée ouvre le meilleur résultat. |
| **Sommaire** | Affiche la liste de toutes les sections. |
| **Retour** | Revient à la section précédente. Apparaît après l’ouverture d’un lien. |
| **Lire le guide entier** | Affiche le guide sur toute la page. |
| **Afficher à côté de la page** | Ramène le guide dans un panneau à côté de la page. |
| **Enregistrer en PDF…** | Enregistre tout le guide dans un seul fichier, à imprimer ou à partager. |
| **Fermer le guide** | Ferme le guide. Échap a le même effet, ainsi que F1 si le guide recouvre la page. |

**Lire le guide entier** et **Enregistrer en PDF…** ne sont pas disponibles pendant une exécution, ni quand le guide recouvre un panneau comme **Évaluer la réponse**.

Le guide fait partie de l’application et fonctionne sans réseau. Un lien vers un site web n’est pas ouvert : Modelshot en copie l’adresse, à coller dans votre navigateur.

Pour les termes, voir [Glossaire](#glossary). Pour les erreurs, voir [Dépannage](#troubleshooting).

Dans le terminal, `--help` après une commande décrit ses options, et `modelshot manual WORDS` affiche une section de ce guide.

### Fermeture de Modelshot

Modelshot demande confirmation si sa fermeture arrête une exécution ou une planification, ou supprime un benchmark ou une évaluation non enregistrés, ou une publication, une note ou un signalement non envoyés. Sinon, il se ferme immédiatement.

La boîte de dialogue **Fermer Modelshot ?** énumère tout ce qui serait arrêté ou perdu.

- **Laisser ouvert** revient à la page où vous étiez, sans rien changer. Échap a le même effet.
- **Fermer** supprime ce qu’énumère la boîte de dialogue et ferme la fenêtre. Fermer la fenêtre une seconde fois a le même effet, une fois que la question est affichée depuis deux secondes et demie. Un double clic sur la croix ne vaut pas confirmation, une touche maintenue enfoncée non plus.

Sur un Mac, **Quitter** et Commande avec Q ferment Modelshot sans cette question, tout comme la fermeture de la session. Un benchmark non enregistré s’ouvre de nouveau au prochain démarrage de Modelshot sans fichier, et les réponses reçues par une exécution peuvent être [récupérées](#interrupted-damaged-and-duplicate-files). Le reste est perdu.

**Une planification active.** Une planification ne fonctionne que tant que Modelshot est ouvert. La boîte de dialogue indique ce qui serait arrêté, par exemple **La planification sera arrêtée. Il reste 7 exécutions.** Les instantanés déjà pris restent enregistrés. Pour continuer un autre jour, configurez de nouveau la [planification](#schedule).

**Une exécution en cours.** La boîte de dialogue indique **L’exécution sera arrêtée. Les réponses déjà reçues sont enregistrées.** Pour une exécution planifiée, elle indique **La planification et son exécution en cours seront arrêtées.** Après **Fermer**, la boîte de dialogue devient **Fermeture de Modelshot**, et la fenêtre se ferme d’elle-même quand la requête en cours est terminée et sa réponse enregistrée. Jusque-là :

- **Laisser ouvert** garde la fenêtre ouverte, mais l’exécution et la planification sont terminées.
- **Fermer maintenant** n’attend pas cette réponse. Utilisez ce bouton si un serveur ne répond pas. Les réponses précédentes peuvent être récupérées au prochain démarrage. Voir [Exécutions interrompues, fichiers endommagés ou en double](#interrupted-damaged-and-duplicate-files).

Si les réponses ne peuvent pas être enregistrées, la fenêtre reste ouverte et en indique la raison.

**Une évaluation non enregistrée.** La boîte de dialogue indique **Votre jugement sur une réponse n’est pas encore enregistré.** Pour l’enregistrer, choisissez **Laisser ouvert** et terminez l’[évaluation](#review-an-answer).

**Un benchmark non enregistré.** La boîte de dialogue le nomme, par exemple **Votre benchmark « Capitales » n’est pas encore enregistré.** Cela comprend le texte de la page [Importer depuis un tableur](#import-from-a-spreadsheet) que vous n’avez pas ajouté. Pour l’enregistrer, choisissez **Laisser ouvert** et ouvrez **Benchmarks**, où votre brouillon est toujours ouvert.

**Une publication non envoyée.** La boîte de dialogue indique **Votre publication n’est pas encore envoyée.** Pour l’envoyer, choisissez **Laisser ouvert** et revenez à [Publier un benchmark](#publish-a-benchmark), où le formulaire est tel que vous l’avez laissé. **Fermer** supprime vos saisies dans ce formulaire. Le benchmark lui-même reste dans votre bibliothèque.

**Une note ou un signalement non envoyés.** La boîte de dialogue indique **Votre note n’est pas encore envoyée.** ou **Votre signalement n’est pas encore envoyé.** La page de ce benchmark dans la marketplace conserve le texte jusqu’à la fermeture de la fenêtre. Il en va de même pour un motif qu’un [modérateur](#moderation-page) n’a pas envoyé.

> Si vous fermez la fenêtre pendant une exécution avec un fournisseur dans le cloud, une requête déjà envoyée peut encore aboutir et entraîner des frais.

Données conservées et données perdues :

- Vos instantanés, vos benchmarks enregistrés, vos paramètres, la taille du texte et la [référence](#baseline) épinglée sont conservés au prochain démarrage.
- Vos saisies dans le formulaire d’un instantané sont perdues, sauf les choix principaux si vous les avez enregistrés avec [Définir par défaut](#save-defaults).
- Les autorisations d’exécution prennent toujours fin. Une clé API que vous n’avez pas enregistrée avec [Conserver une clé](#remember-a-key) est perdue aussi.

Si l’ordinateur ou l’application s’arrête sans fermeture normale pendant une exécution, les réponses déjà reçues d’un fournisseur ou d’un serveur local sont conservées. Voir [Exécutions interrompues, fichiers endommagés ou en double](#interrupted-damaged-and-duplicate-files).

Dans le terminal, Ctrl et C arrête une exécution après la requête en cours et enregistre les réponses. Un second appui l’arrête immédiatement, et la dernière ligne indique ce qui est conservé.

### Glossaire

Définitions des termes de l’application et de ce guide. Les termes avec un lien ont leur propre section.

| Terme | Définition |
| --- | --- |
| [Benchmark](#benchmarks-page) | Une série de questions avec leurs réponses attendues. |
| [Bibliothèque](#your-library) | Les benchmarks enregistrés sur cet ordinateur. |
| Catégorie, compétence | Des étiquettes qui regroupent les questions dans les résultats. |
| Critère | Une règle de notation, qui vaut un point. |
| Dernier | L’instantané comparé à la référence. |
| [Dossier de données](#data-folder) | Le dossier qui contient tout ce que Modelshot enregistre. |
| [Effort de raisonnement](#reasoning-effort) | Le temps que certains modèles passent à raisonner avant de répondre. |
| Épingler | Définir un instantané comme référence. |
| [Erreur de forme](#right-answers-in-the-wrong-format) | Un contenu juste dans un format non respecté. |
| [Essai](#attempts-per-task) | L’une des réponses à une même question, s’il y en a plusieurs. |
| [État](#response-statuses) | Le résultat de l’envoi d’une requête. |
| [Évaluation](#review-an-answer) | Une note donnée par une personne. |
| Exécution | Un passage sur l’ensemble des questions. |
| [Famille](#question-versions) | Une question en une ou plusieurs variantes. |
| Fichier de reprise | Les réponses enregistrées d’une exécution inachevée. |
| [Fournisseur](#provider) | Le service ou le programme qui exécute le modèle. |
| [Fréquence](#interval) | Le temps entre deux exécutions planifiées. |
| [Graine](#seed) | Le nombre qui détermine les questions générées. |
| [Grille d’évaluation](#grading-method) | Les règles de notation d’une réponse. |
| Groupe | Soit Répétées, soit Nouvelles. |
| [Index](#rebuild-index) | Une liste de vos instantanés, qui peut être reconstruite. |
| Instantané | Une exécution enregistrée avec ses notes. |
| [Intervalle à 95 %](#interpreting-score-changes) | Une plage estimée pour un écart. |
| [Juge](#ai-judge) | Un modèle qui note les réponses rédigées. |
| [Jugement](#review-an-answer) | Une note que vous donnez à une réponse. |
| [Marketplace](#marketplace-page) | Un espace web de benchmarks partagés. |
| [Modèle enregistré](#saved-models) | Un modèle conservé dans votre liste. |
| [Niveau](#difficulty) | La difficulté prévue, de 1 à 3. |
| [Notation](#grading) | L’attribution de points à une réponse. |
| Notée, non notée | Avec un score, ou sans score. |
| [Nouvelles](#fresh-score) | Des questions nouvelles du même type. |
| [Planification](#schedule) | De nouveaux tests à fréquence fixe. |
| Point | Une unité de longueur qui grandit avec la taille du texte. |
| [Point de terminaison](#server-address) | L’adresse à laquelle les requêtes sont envoyées. |
| [Préréglage](#benchmark-size) | Une taille intégrée, comme **Rapide**. |
| [Profil de paramètres](#settings-profiles) | Un groupe d’options enregistré. |
| Question | Le texte soumis au modèle, avec ses règles de notation. |
| [Récupéré](#simulated-and-partial-tags) | Enregistré à partir d’une exécution interrompue. |
| [Référence](#baseline) | L’instantané auquel les autres sont comparés. |
| [Renoter](#regrade-offline) | Noter de nouveau des réponses enregistrées. |
| [Répétées](#replay-score) | Des questions reposées mot pour mot. |
| [Réponse attendue](#evidence-for-one-answer) | La réponse connue, aussi appelée bonne réponse. |
| [Réponses notées](#graded-coverage) | Le nombre de réponses prévues qui ont une note. |
| [Retester](#recheck) | Répéter un instantané précédent. |
| Score | La part moyenne des points obtenus. |
| Serveur local | Un programme qui exécute un modèle sur cet ordinateur. |
| [Simulé](#simulated-and-partial-tags) | Avec des réponses écrites à l’avance, sans modèle réel. |
| [Test exact, p](#interpreting-score-changes) | La probabilité d’une répartition au moins aussi inégale par le seul fait du hasard. |
| Tous les points | Aucun point perdu. |
| [Variante](#question-versions) | L’une des versions d’une question dans une famille. |

## Instantanés enregistrés

### Page Instantanés

Liste de tous les instantanés enregistrés sur cet ordinateur, du plus récent au plus ancien, avec les scores des questions répétées et des questions nouvelles. Choisissez une ligne pour ouvrir l’instantané.

Sans instantané enregistré, une page d’accueil s’affiche à la place. Voir [Démarrage rapide](#quickstart).

En haut de la page :

| Élément | Fonction |
| --- | --- |
| **3 sur cet ordinateur** | Nombre d’instantanés de la liste. Survolez-le pour voir le dossier. |
| **Rechercher un instantané** | Cherche dans les noms des modèles, des fournisseurs et des benchmarks. Si rien ne correspond, **Effacer la recherche** réaffiche la liste. |
| L’icône de dossier | Ouvre un fichier de n’importe quel dossier. Voir [Ouvrir un fichier d’instantané](#open-a-snapshot-file). |
| **Comparer** | Affiche deux instantanés côte à côte. Voir [Comparer deux instantanés](#compare-two-snapshots). |
| **Nouvel instantané** | Ouvre le formulaire d’un instantané. Présent uniquement quand la barre latérale est réduite à des icônes. |

Viennent ensuite les messages sur les [exécutions inachevées ou les fichiers endommagés](#interrupted-damaged-and-duplicate-files), la liste des [premiers pas](#first-steps), l’[historique des scores](#score-history) et les lignes, regroupées sous **Dernières 24 heures**, **7 derniers jours**, **30 derniers jours** et **Plus anciens**. La [référence](#baseline), l’instantané auquel les autres sont comparés, a son propre groupe en haut. Ce groupe s’appelle **Référence, dans un autre dossier** si son fichier ne fait pas partie des instantanés enregistrés, et **Référence, fichier introuvable** si le fichier a disparu.

Chaque ligne contient :

- Un signe pour la source des réponses. Deux lettres représentent un fournisseur, comme **An** pour Anthropic ou **Ol** pour Ollama. Un ordinateur représente tout autre serveur sur cet ordinateur, une fiole une simulation et une feuille des réponses importées.
- Le nom du modèle, avec les étiquettes **Simulé**, **Partiel** ou **Récupéré** s’il y a lieu. Voir [Étiquettes Simulé et Partiel](#simulated-and-partial-tags).
- Le benchmark, le fournisseur et l’âge, ou la date après 30 jours. Survolez-les pour voir l’heure exacte en UTC, qui peut différer de votre heure locale.
- Les scores **Répétées** et **Nouvelles**, avec une petite barre dans une fenêtre large. **6/6 notées** compte les réponses sur lesquelles repose le score. S’il manque des réponses, ce nombre vient en premier, par exemple **4/6 notées**, et le score de ces réponses figure en dessous. Un tiret signifie que l’instantané ne contient pas de questions de ce groupe.

À la fin d’une ligne, le signet épingle l’instantané comme référence, et le signet plein le désépingle. Les deux flèches, **Comparer à la référence**, apparaissent sur les autres lignes dès qu’une référence est épinglée.

Aucune commande de l’application ne supprime un instantané. Pour en supprimer un, ouvrez-le, choisissez **Détails** et relevez son chemin à côté de **Fichier**. Supprimez ce fichier vous-même : il disparaît de la liste.

> Modelshot ne peut pas rétablir un fichier supprimé. Gardez-en une copie si vous risquez d’en avoir encore besoin.

Dans le terminal, `modelshot history` énumère les instantanés et `modelshot inspect SNAPSHOT` en affiche un.

### Ouvrir un fichier d’instantané

Ouvre un fichier d’instantané depuis n’importe quel dossier, par exemple une sauvegarde ou le fichier d’un collègue. Le fichier est lu, jamais modifié.

Pour ouvrir un fichier :

- Choisissez **Ouvrir un instantané…** sous **Outils**, ou appuyez sur Ctrl et O. Sur un Mac, appuyez sur Commande et O.
- Choisissez l’icône de dossier de la [Page Instantanés](#snapshots-page), ou **Ouvrir un fichier d’instantané…** sur la page d’accueil.
- Déposez le fichier sur la fenêtre. Si vous en déposez plusieurs, seul le premier s’ouvre. Dans une session Wayland sous Linux, la fenêtre ne reçoit pas les fichiers déposés.
- Démarrez l’application avec le chemin du fichier, comme dans cette ligne de commande.

```sh
modelshot-desktop before.modelshot
```

La boîte de dialogue s’ouvre dans votre dossier `snapshots` et affiche les fichiers de tous types. Les fichiers d’instantané portent en général l’extension `.modelshot`. Un fichier `.modelshot-pack` est un benchmark et non un instantané. Vous pouvez le choisir ou le déposer de la même façon : il s’ouvre sur la page **Benchmarks**. Voir [Importer un benchmark](#import-a-benchmark).

Avant tout affichage, Modelshot vérifie l’intégrité du fichier et recalcule les scores automatiques à partir des réponses enregistrées. Rien n’est envoyé, et aucun programme contenu dans le fichier n’est exécuté. Si une vérification échoue, un message au-dessus de la page en donne la raison, et ce qui était ouvert le reste. La taille maximale est de 64 Mio. Voir [Un fichier ne s’ouvre pas](#a-file-does-not-open).

Une vérification réussie signifie que le fichier est entier et que ses scores correspondent à ses réponses. Elle ne prouve ni l’origine du fichier, ni qu’un modèle a réellement donné ces réponses.

L’instantané s’ouvre sous **Cet instantané**. Si vous utilisez la boîte de dialogue alors qu’une comparaison est affichée, le fichier devient le second instantané de cette comparaison.

Le fichier reste à son emplacement et n’est pas ajouté à la liste de la page **Instantanés**. Pour l’y ajouter, copiez-le dans le dossier `snapshots` de votre [dossier de données](#data-folder), sous un nom inutilisé qui se termine par `.modelshot`.

Vous ne pouvez pas déposer de fichier pendant une exécution que vous avez lancée, ni tant qu’une [évaluation](#review-an-answer) est ouverte. Un message vous demande alors de le déposer de nouveau plus tard. Une exécution planifiée ne bloque pas le dépôt.

Les fichiers de la première version de Modelshot s’ouvrent dans un affichage simplifié. Vous pouvez les lire et les exporter, mais pas les retester.

Dans le terminal, `modelshot inspect FILE` affiche un fichier. Les premiers caractères d’un ID, `latest` et `baseline` désignent aussi un instantané.

### Historique des scores

Affiche l’évolution des scores d’instantanés comparables. Le graphique apparaît sur la page Instantanés dès qu’au moins deux instantanés complets peuvent être comparés.

Le titre indique le modèle et un nombre comme **2 instantanés comparables**. La courbe continue à points pleins représente **Répétées**, le score des questions reposées. La courbe en tirets à points creux représente **Nouvelles**, le score des questions nouvelles. La dernière valeur de chacune figure à droite. Un benchmark qui répète toutes ses questions n’a pas de seconde courbe. Quand les deux scores sont presque égaux, le point creux devient un anneau autour du point plein.

L’échelle va de 0 % à 100 %. Les dates en dessous sont celles de la première et de la dernière exécution, en UTC.

Survolez un point pour voir les scores, le nombre de réponses notées et l’heure. Choisissez-le pour ouvrir cet instantané. Un halo pâle marque l’instantané ouvert. Le graphique n’est utilisable qu’avec un pointeur. Au clavier, ouvrez les mêmes instantanés dans la liste en dessous.

Des instantanés sont comparables s’ils ont en commun le fournisseur, le modèle, ses paramètres, le benchmark, les questions répétées, le nombre d’essais et les règles de notation. Modifier l’un de ces éléments, y compris le délai d’attente ou la limite de requêtes, commence une nouvelle série. Modifier **Arrêt après ce coût communiqué (USD)** n’a pas cet effet.

Le graphique exclut :

- Les instantanés partiels et récupérés, car des réponses manquantes pourraient déplacer la courbe.
- Les instantanés créés par une [évaluation](#review-an-answer), un [juge](#ai-judge) ou une [nouvelle notation](#regrade-offline).
- Les fichiers de la première version de Modelshot.

Le graphique suit votre instantané non exclu le plus récent. Si celui-ci est le premier de sa série, aucun graphique n’apparaît, même si des instantanés plus anciens sont comparables entre eux. Pour continuer une série, [retestez](#recheck) avec les mêmes paramètres.

Les points sont espacés régulièrement, dans l’ordre des exécutions. La distance entre deux points n’indique pas le temps écoulé. Une courbe qui descend ne prouve pas que le modèle a changé.

Dans le terminal, `modelshot trend` énumère les exécutions comparables à l’instantané le plus récent, avec les deux scores et les changements d’une exécution à l’autre. `modelshot trend SNAPSHOT` fait de même pour un autre instantané.

### Référence

L’instantané auquel les autres sont comparés. Une seule référence est épinglée à la fois, et l’épinglage ne modifie pas le fichier.

Choisissez un instantané complet, sans l’étiquette **Partiel**, du modèle à suivre. Gardez la même référence tant que vous voulez mesurer les écarts par rapport au même point.

Définir un instantané comme référence s’appelle l’épingler. Vous pouvez le faire avec :

- Le signet sur une ligne de la [Page Instantanés](#snapshots-page), ou en haut d’un instantané ouvert.
- La liste **Référence** dans le titre d’une comparaison. Voir [Comparer deux instantanés](#compare-two-snapshots).
- La section **Instantané à retester** de la page [Planification](#schedule). Elle propose les 12 instantanés les plus récents, et **Choisir un fichier…** en ouvre un de n’importe quel dossier. S’il y a déjà une référence, **En choisir un autre** affiche cette liste, et **Garder l’actuel** conserve la référence.
- Un [nouveau test](#recheck). L’instantané sous **Questions à répéter** devient la référence une fois la nouvelle exécution enregistrée, même si vous l’avez arrêtée avant la fin. Si vous quittez le formulaire sans lancer d’exécution, la référence précédente est rétablie.

Un signet plein marque la référence. Pour la désépingler, choisissez ce signet sur sa ligne dans **Instantanés**. En haut d’un instantané ouvert, le même signet ne fait qu’indiquer l’état.

Rôle de la référence :

- **Comparer** compare l’instantané ouvert à la référence, si les deux ont posé les mêmes questions de la même façon.
- Une nouvelle planification répète ses questions. Une planification active continue avec l’instantané choisi à son démarrage.
- Le formulaire d’un nouvel instantané conserve vos saisies, mais l’autorisation d’exécution que vous y aviez donnée est retirée.

**Lancer l’exemple hors ligne** utilise sa propre référence. Elle disparaît quand vous ouvrez un autre instantané ou une autre page de la barre latérale, et la vôtre est rétablie si vous en aviez une.

Messages relatifs à la référence :

| Message | Signification |
| --- | --- |
| **Référence épinglée. Ouvrez un autre instantané pour le comparer, ou retestez celui-ci.** | Elle est enregistrée et rétablie au prochain démarrage. |
| **Référence épinglée pour cette session. Au redémarrage, seuls vos propres instantanés sont de nouveau épinglés.** | Le fichier ne figure pas parmi vos instantanés enregistrés. Il n’est la référence que jusqu’à la fermeture de l’application. Au prochain démarrage, il n’y en a aucune. |
| **Référence PARTIELLE épinglée. Les réponses manquantes peuvent fausser les comparaisons.** | Certaines réponses n’ont pas de note. Préférez un instantané complet. |
| **L’instantané épinglé est introuvable ou a changé : plus aucune référence n’est épinglée. Choisissez-en une dans Instantanés.** | Le fichier a été déplacé, supprimé ou modifié depuis le dernier démarrage. Épinglez-en un autre. |
| **La référence a été modifiée dans le terminal ou dans une autre fenêtre.** | Cette fenêtre a maintenant la même référence, ou aucune si elle y a été désépinglée. Un formulaire de nouvel instantané ou de planification garde la précédente jusqu’à ce que vous le quittiez. |

Un fichier de la première version de Modelshot peut être épinglé, mais ses questions ne peuvent pas être reposées. Pour retester ou planifier, choisissez un instantané plus récent.

Dans le terminal, `modelshot baseline SNAPSHOT` épingle un instantané, `modelshot baseline` affiche la référence et `modelshot baseline --clear` la désépingle. La référence est la même que dans l’application, et une fenêtre ouverte se met à jour toute seule. Si vous en épinglez une autre dans le terminal pendant une exécution de la fenêtre, le résultat reste comparé à l’instantané retesté.

### Étiquettes Simulé et Partiel

Simulé signifie que les réponses sont écrites à l’avance et qu’aucun modèle n’a été interrogé. Partiel signifie que certaines réponses prévues n’ont pas de note.

Ces étiquettes figurent à côté du nom du modèle dans les listes, dans les formulaires et en haut d’un résultat. Dans une comparaison, une étiquette apparaît si elle vaut pour l’un des deux instantanés. Survolez-la pour lire sa signification.

**Simulé**

Les réponses ont été écrites à l’avance, par le fournisseur **Simulation** ou par l’exemple hors ligne. Elles ne mesurent aucun modèle réel. Un instantané simulé ne peut pas être comparé à un instantané réel.

**Partiel**

Certaines réponses prévues sont manquantes ou non notées. Causes habituelles :

- Des requêtes ont échoué, dépassé le délai d’attente ou abouti à un refus ou à une réponse tronquée. Voir [État des réponses](#response-statuses).
- L’exécution a été arrêtée, ou a atteint sa limite de requêtes ou son seuil de dépenses.
- Une réponse importée a été laissée vide.
- Une réponse rédigée attend votre note ou celle d’un juge. Voir [Évaluer une réponse](#review-an-answer).
- Un programme écrit par le modèle a été enregistré sans être exécuté, ou a dépassé son délai. Voir [Exécution de code](#code-execution).

Une réponse manquante ne compte jamais comme fausse. Elle est exclue du score : un score partiel peut donc être plus haut ou plus bas que le score complet. Lisez le nombre à côté, comme **4/6 notées**, avant de vous fier au score. Voir [Réponses notées](#graded-coverage).

Pour trouver les réponses en question, ouvrez l’instantané, choisissez **Réponses**, puis **Non notées**. Modelshot ne peut pas poser uniquement les questions manquantes. Si des requêtes ont échoué, corrigez-en d’abord la cause. Retestez ensuite votre référence, ou prenez un nouvel instantané si vous n’avez pas encore de référence.

**Récupéré**

L’instantané a été reconstitué à partir d’une exécution interrompue, et toutes ses réponses ont une note. Il se lit et se compare comme n’importe quel autre. S’il manque des notes, l’étiquette est **Partiel**.

Les instantanés partiels et récupérés sont exclus de l’[historique des scores](#score-history).

Dans le terminal, les listes et les résultats portent les mentions `SIMULATED` et `PARTIAL` aux mêmes endroits.

### Exécutions interrompues, fichiers endommagés ou en double

Des messages en haut de la page Instantanés énumèrent les fichiers qui demandent votre attention. Modelshot n’en supprime aucun.

**Une exécution a été interrompue**

L’application ou l’ordinateur s’est arrêté pendant une exécution. Le fichier indiqué en dessous, qui se termine par `.pending`, contient toutes les réponses enregistrées avant l’arrêt. Seules les exécutions avec un fournisseur dans le cloud ou un serveur sur cet ordinateur laissent un tel fichier.

Choisissez **Récupérer hors ligne**. Aucune requête n’est envoyée. Les réponses enregistrées deviennent un instantané, qui s’ouvre, en général avec l’étiquette **Partiel**. La première question sans réponse reçoit l’état **Interrompue**, car cette requête a peut-être été facturée. Les autres reçoivent l’état **Annulée**, car elles n’ont jamais été envoyées. Le fichier d’origine est déplacé dans le dossier `recovered` de votre [dossier de données](#data-folder), et un message indique son emplacement.

En cas d’échec, un message en donne la raison :

| Message | Signification |
| --- | --- |
| **Cette exécution n’est plus en attente. Elle s’est terminée ou a été récupérée dans une autre fenêtre, et la liste est maintenant à jour.** | Aucune action n’est nécessaire. |
| **Cette exécution est encore en cours. Attendez qu’elle se termine ou arrêtez-la.** | Elle a lieu dans une autre fenêtre ou dans un terminal. |
| **Les réponses de ce fichier ne peuvent pas être lues.** | Il est endommagé, ou provient d’une version plus récente de Modelshot. Il reste à sa place. Mettez Modelshot à jour ou déplacez le fichier. |

**Instantané non valide**

Le fichier n’a pas pu être vérifié. Il est exclu de la liste et reste à sa place. Il est peut-être tronqué, modifié à la main, plus volumineux que 64 Mio ou écrit par une version plus récente. Modelshot refuse aussi un fichier qui contient une clé de fournisseur définie dans l’environnement de cet ordinateur, c’est-à-dire dans les paramètres de votre système ou de votre terminal.

Survolez le nom du fichier pour voir son chemin complet. [Ouvrez le fichier](#open-a-snapshot-file) pour lire la raison exacte, et remplacez-le par une sauvegarde si vous en avez une.

**Fichiers en double comptés une seule fois**

Plusieurs fichiers contiennent le même instantané. La liste ne l’affiche qu’une fois. Le nombre entre parenthèses compte les copies supplémentaires. Ouvrez la ligne pour voir leurs chemins. Vous pouvez les garder ou les supprimer.

**Index indisponible. Les fichiers locaux sont lus directement.**

La liste fonctionne toujours, mais peut être plus lente à charger. Vos instantanés ne sont pas touchés. Voir [Reconstruire l’index](#rebuild-index).

Ces messages sont actualisés quand vous déplacez, remplacez ou supprimez l’un de ces fichiers.

Dans le terminal, `modelshot history` nomme ces fichiers, et `modelshot recover FILE` enregistre les réponses d’une exécution interrompue.

## Prendre un instantané

### Nouvel instantané

Soumet un benchmark à un modèle et enregistre les questions, les réponses et les scores dans un instantané. Le formulaire sert à choisir le modèle, le benchmark et les paramètres des requêtes.

Pour ouvrir la page, choisissez **Nouvel instantané** dans la barre latérale ou appuyez sur Ctrl et N. Sur un Mac, remplacez Ctrl par Commande. Au premier démarrage, **Simulation**, **Toutes correctes** et **Rapide** sont déjà sélectionnés : vous pouvez prendre un instantané sans compte, sans réseau et sans frais.

Parties du formulaire :

- **Modèle** : le modèle à interroger. Voir [Fournisseur](#provider) et [Identifiant du modèle](#model-identifier).
- **Benchmark** : les questions à poser. Voir [Taille du benchmark](#benchmark-size).
- **Paramètres avancés** : toutes les autres options. Facultatif pour un premier instantané. Voir [Paramètres avancés](#advanced-settings).
- **Vérifier les questions** : toutes les questions, avant leur envoi. Pour un fournisseur dans le cloud ou un serveur local avec un benchmark intégré, cette partie se trouve sur la page suivante. Voir [Questions d’une exécution](#questions-in-a-run).

Le panneau à côté du formulaire, ou en dessous dans une fenêtre étroite, résume vos choix.

- Le grand nombre compte les questions. Une case pleine est une question **répétée à chaque nouveau test**, une case vide une question **renouvelée à chaque nouveau test**. Les réponses aux questions répétées peuvent être comparées une à une. Les autres montrent si un résultat se confirme sur des questions que le modèle n’a pas encore reçues.
- Sous les cases figure le destinataire des questions. Voir [Données envoyées aux fournisseurs](#data-sent-to-providers).
- Selon vos choix, une case à cocher pour les programmes écrits par le modèle apparaît ici. Voir [Exécution de code](#code-execution).

Le bouton en bas du panneau dépend du fournisseur :

| Fournisseur | Bouton | Effet |
| --- | --- | --- |
| Simulation | **Prendre l’instantané** | Lance aussitôt l’exécution, sur cet ordinateur |
| Cloud, Ollama ou Serveur local | **Vérifier l’instantané** | Ouvre la page de vérification. Aucune question n’est encore envoyée. |
| Import manuel | **Préparer la feuille de réponses…** et **Importer les réponses…** | Voir [Import manuel](#manual-import) |

Si le bouton est grisé, une ligne à proximité en donne la raison :

- **Saisissez un identifiant de modèle pour continuer.** Le nom du modèle est vide.
- **Pour continuer, saisissez le nom d’un modèle et non une clé API.** Votre clé se trouve dans le champ du nom.
- **Saisissez un nom de modèle pour importer les réponses.** L’import manuel exige un nom pour les réponses.
- **Corrigez le problème ci-dessus pour continuer.** Le cadre rouge l’explique.
- Une phrase en rouge nomme un paramètre non valide, par exemple une température supérieure à 2.

Pour prendre un premier instantané réel avec un fournisseur dans le cloud :

1. Choisissez le fournisseur sous **Cloud** et collez votre clé dans **Clé API**. Voir [Clé API](#api-key).
2. Choisissez **Charger les modèles** et sélectionnez un modèle dans la liste. Voir [Liste des modèles](#model-list).
3. Gardez **Rapide** et choisissez **Vérifier l’instantané**.
4. Saisissez un petit nombre comme 2 sous [Limite de requêtes](#max-requests), donnez votre autorisation et lancez l’exécution. L’instantané sera **Partiel**, mais il montre à moindre coût si la clé, le modèle et la connexion fonctionnent.
5. Prenez un instantané sans cette limite, et utilisez-le pour les nouveaux tests.

Avec **Ollama** ou **Serveur local**, démarrez d’abord ce programme. La suite est identique, sans clé.

Un instantané simulé ne peut pas être comparé à un instantané réel : votre premier instantané réel commence donc une série distincte. Si vous essayez de planifier des tests réels à partir d’un instantané simulé, la page Planification propose **Prendre cet instantané**. Ce bouton ouvre le formulaire avec le fournisseur, le modèle et l’adresse du serveur que vous y avez saisis. Les autres paramètres ne sont pas repris.

Le formulaire conserve vos saisies tant que l’application est ouverte. Le [nouveau test](#recheck) a son propre formulaire, d’où **En prendre un nouveau** ramène à celui-ci, tel que vous l’avez laissé. Pour retrouver vos choix au prochain démarrage, utilisez [Définir par défaut](#save-defaults).

À la fin de l’exécution, le résultat s’ouvre. Le fichier se trouve dans le dossier `snapshots` de votre [dossier de données](#data-folder). Pour mesurer de nouveau le modèle plus tard, choisissez **Retester** dans le résultat. Un second instantané pris avec ce formulaire reçoit normalement d’autres questions, et les deux ne peuvent alors pas être comparés.

Dans le terminal, `modelshot snapshot` prend un instantané avec vos valeurs par défaut. Chaque partie du formulaire y a une option équivalente.

### Fournisseur

Le service ou le programme local qui exécute le modèle. Le fournisseur détermine où les questions sont envoyées et si les requêtes peuvent être facturées.

Les fournisseurs **Cloud** sont des services en ligne. Le formulaire les signale par la mention **peut facturer des frais sur votre compte**. Ils exigent un compte et une [clé API](#api-key).

- **Anthropic**, connu pour Claude, **OpenAI**, connu pour ChatGPT, et **Google Gemini** exécutent chacun les modèles de leur entreprise.
- **OpenRouter** transmet votre requête à l’un de ses nombreux hôtes. L’instantané enregistre l’hôte qui a répondu, si OpenRouter le communique. OpenRouter est le seul fournisseur qui peut communiquer le coût de chaque requête. [Arrêt après ce coût communiqué (USD)](#stop-after-reported-usd) n’est donc disponible qu’ici.

**Sur cet ordinateur** propose quatre choix sans clé API :

- **Simulation** produit des réponses écrites à l’avance. Aucun modèle n’est interrogé. Voir [Réponses simulées](#simulated-responses).
- **Ollama** est un programme distinct qui exécute des modèles sur votre ordinateur. Installez-le, téléchargez un modèle et démarrez-le d’abord. L’instantané enregistre l’empreinte du fichier du modèle et sa quantification, si Ollama indique le même fichier avant et après une réponse. Une longue question et sa réponse demandent plus de contexte qu’Ollama n’en donne d’habitude à un modèle. Modelshot en demande alors un plus long, et le modèle chargé occupe davantage de mémoire.
- **Serveur local** désigne tout autre programme de cet ordinateur doté d’un point de terminaison compatible avec OpenAI. Modelshot ne lui envoie jamais de clé : un serveur qui en exige une n’est pas utilisable.
- **Import manuel** sert aux réponses que vous recueillez vous-même, par exemple dans une fenêtre de chat. Voir [Import manuel](#manual-import).

Survolez une tuile pour lire sa description. Dans un nouveau test, dans une planification et pendant une exécution, **Simulation** s’appelle **Simulation (hors ligne)**. En dehors des tuiles, **Serveur local** s’appelle **Local, compatible avec OpenAI**.

Une clé à la fin d’une tuile indique que Modelshot dispose d’une [clé API](#api-key) pour ce fournisseur. Un cadenas indique que la clé est enregistrée, mais qu’elle ne peut pas encore être lue, par exemple parce que le trousseau de mots de passe est verrouillé. Aucun des deux ne signifie que le fournisseur a accepté la clé.

Modelshot n’envoie que du texte et n’active aucun outil : un modèle ne peut ni chercher sur le web ni exécuter de programmes par son intermédiaire.

Quand vous changez de fournisseur, certains éléments sont conservés et d’autres non :

| Élément | Comportement |
| --- | --- |
| Identifiant du modèle, adresse du serveur, prompt système | Propres au fournisseur pour lequel vous les avez saisis. Ils quittent le formulaire avec lui et réapparaissent quand vous revenez à lui, tant que l’application est ouverte. |
| Clé API | Propre à chaque fournisseur. Elle n’est envoyée à aucun autre et réapparaît à votre retour. |
| Autorisation d’envoi et de paiement, autorisation d’exécuter du code | Retirées. Vous devez les donner de nouveau. |
| Benchmark, essais, graine, limites, température et autres paramètres | Conservés. |

Une valeur conservée peut ne pas convenir à l’autre fournisseur. Par exemple, une température de 1,5 est trop élevée pour **Anthropic**, et une phrase en rouge le signale. Si vous utilisez un [profil de paramètres](#settings-profiles), il s’applique aussi au fournisseur suivant, avec son propre prompt système s’il en a un.

Les connexions au cloud ont été testées avec des réponses préparées, pas avec des requêtes payantes. Pour la première exécution dans le cloud, fixez une [Limite de requêtes](#max-requests) basse.

| Par défaut | Valeurs autorisées | Enregistré par « Définir par défaut » | Enregistré dans l’instantané |
| --- | --- | --- | --- |
| Simulation | L’un des huit | Oui | Oui |

Dans le terminal, ajoutez `--provider NAME` après `modelshot snapshot` ou `modelshot recheck`. Les noms sont `ollama`, `compatible`, `openai`, `openrouter`, `anthropic`, `gemini` et `mock`.

### Clé API

Authentifie les requêtes envoyées à un fournisseur dans le cloud. Modelshot n’envoie la clé qu’à ce fournisseur et ne l’écrit jamais dans ses propres fichiers.

La clé se crée sur le site web du fournisseur. **Obtenir une clé**, au-dessus du champ, ouvre la page correspondante dans votre navigateur. Un abonnement à un service de chat ne comprend pas toujours l’accès à l’API. Créez une clé réservée à Modelshot, afin de pouvoir la révoquer séparément, et fixez une limite de dépenses chez le fournisseur.

Collez-la dans le champ **Clé API**, qui apparaît dès que vous choisissez un fournisseur dans le cloud. Le champ affiche des points à la place du texte. Il figure aussi dans le formulaire d’un nouveau test ou d’une planification, et sur la page de vérification. Chaque fournisseur a sa propre clé.

Traitement de la clé :

| Emplacement | Ce que Modelshot fait de la clé |
| --- | --- |
| Mémoire de l’application | La conserve jusqu’à ce que vous choisissiez **Retirer la clé** ou fermiez Modelshot, même après une exécution. |
| Fournisseur auquel elle appartient | L’envoie par une connexion chiffrée avec **Charger les modèles**, avec la touche Entrée dans le champ de la clé du formulaire, et avec chaque requête d’une exécution que vous avez autorisée. Avec **OpenRouter**, aussi pour demander le coût d’une requête. |
| Tout autre fournisseur, ou un serveur sur cet ordinateur | Ne l’envoie jamais. |
| Instantanés, rapports, préférences, modèles et profils enregistrés | Ne l’écrit jamais. |
| Trousseau de mots de passe de votre système | Uniquement si vous cochez une case. Voir [Conserver une clé](#remember-a-key). |

Saisir ou coller une clé n’envoie rien. Si vous la changez ou la retirez, vous devez de nouveau autoriser l’exécution. Une planification prend sa propre copie de la clé à son démarrage et la garde en mémoire jusqu’à sa fin, même si vous retirez la clé du champ. Les copies dans le presse-papiers échappent au contrôle de Modelshot.

Vous pouvez aussi définir une variable d’environnement avant de démarrer Modelshot. Le champ affiche alors des points, et la ligne en dessous indique, par exemple, **Variable d’environnement OPENAI_API_KEY utilisée**. **Changer** permet de coller une autre clé pour cette session. Une valeur qui contient un espace, ou qui commence comme la clé d’un autre fournisseur, n’est jamais utilisée, et la ligne le signale.

| Fournisseur | Variable d’environnement |
| --- | --- |
| Anthropic | `ANTHROPIC_API_KEY` |
| OpenAI | `OPENAI_API_KEY` |
| Google Gemini | `GEMINI_API_KEY` |
| OpenRouter | `OPENROUTER_API_KEY` |

Une clé dans le champ l’emporte sur la variable. Après avoir changé une variable, redémarrez Modelshot. Les fichiers `.env` ne sont pas lus.

La ligne sous le champ indique l’état de la clé :

- **Pas encore de clé.** Une exécution avec ce fournisseur en exige une.
- **Clé prête** : une exécution utiliserait cette clé. Modelshot n’a pas encore chargé la liste des modèles avec elle. La ligne peut préciser d’où elle vient : une variable d’environnement, le trousseau de mots de passe ou cette session.
- **Clé acceptée** : le fournisseur a envoyé sa liste de modèles. Cela ne prouve pas que votre compte dispose de crédits.
- **La clé est incomplète ou contient des espaces. Copiez-la de nouveau.** Elle a moins de 8 caractères ou contient un espace.
- **Cette clé semble destinée à Anthropic, pas à OpenAI.** Choisissez l’autre fournisseur ou collez l’autre clé.
- **OpenAI n’a pas accepté cette clé. Copiez-la de nouveau ou créez-en une autre.** Le fournisseur l’a refusée.

Une exécution s’arrête aussitôt si le fournisseur refuse la clé avec le code `HTTP 401` ou `HTTP 403`, et les questions restantes ont l’état **Non envoyée**. `401` indique en général une clé incorrecte ou révoquée, `403` un droit manquant. Google répond `HTTP 400 API_KEY_INVALID`, et l’exécution s’arrête aussi. Si un fournisseur refuse la clé avec un autre code, l’exécution s’arrête après trois échecs.

> Collez une clé uniquement dans ce champ. Ne la saisissez ni comme identifiant de modèle ni dans un prompt système, car ils sont enregistrés dans l’instantané. Modelshot refuse d’enregistrer un texte qui contient une clé qu’il connaît, mais il ne peut pas reconnaître toutes les clés.

Si une réponse répète votre clé, Modelshot supprime la réponse et arrête l’exécution. Voir aussi [Échec des requêtes](#requests-fail).

Dans le terminal, une exécution utilise la clé de la variable d’environnement du fournisseur, ou à défaut celle que vous avez enregistrée. `modelshot snapshot --key-from ask` en demande une et l’oublie à la fin.

### Conserver une clé

Enregistre une clé API dans le trousseau de mots de passe du système d’exploitation. La clé n’est enregistrée que si vous cochez cette option, et n’est jamais écrite dans un fichier de Modelshot.

Collez d’abord une clé, puis cochez **Enregistrer cette clé de manière sécurisée dans GNOME Keyring** sous le champ. Sous Windows, la case s’appelle **Enregistrer cette clé de manière sécurisée dans le Gestionnaire d’identification Windows**. Elle est décochée par défaut, et chaque fournisseur a la sienne. La page de vérification affiche le champ de la clé, mais pas cette case. Au prochain démarrage, Modelshot lit la clé et la place dans le champ, où elle l’emporte sur une variable d’environnement. Tant qu’aucune case n’est cochée, Modelshot n’ouvre pas le trousseau de mots de passe.

| Système | Emplacement de la clé |
| --- | --- |
| Linux | Dans GNOME Keyring, s’il est configuré, en cours d’exécution et protégé par un mot de passe. Modelshot refuse tout autre trousseau, comme KWallet ou KeePassXC, car il ne peut pas vérifier comment ils écrivent leurs fichiers. |
| Windows | Dans le Gestionnaire d’identification Windows, pour cet ordinateur uniquement. Elle ne suit pas un compte professionnel. |
| macOS | Nulle part. La case est absente. Un Mac lie une clé enregistrée à la signature du programme. Or celle de Modelshot change à chaque version : chaque mise à jour pourrait redemander votre mot de passe. |

Sans cette case, collez la clé après chaque démarrage ou définissez une variable d’environnement. Voir [Clé API](#api-key).

La clé est chiffrée dans le trousseau. Une personne qui obtient votre disque, une sauvegarde ou une copie de vos fichiers ne peut pas la lire sans votre mot de passe. La protection ne vaut que ce que vaut ce mot de passe, en général celui de votre session. Sous Windows, un compte sans mot de passe ne protège pas la clé, et Modelshot ne peut pas le détecter.

Le trousseau ne protège pas la clé contre un programme exécuté sous votre propre compte, qui peut la lui demander comme le fait Modelshot. Il ne la protège pas non plus contre un administrateur de l’ordinateur.

> Ne cochez pas la case sur un compte que vous partagez avec d’autres personnes.

Sous Linux, Modelshot teste le trousseau avant chaque enregistrement. Il enregistre d’abord une valeur fictive, examine les fichiers du trousseau et supprime cette valeur. La clé n’est enregistrée que si un fichier chiffré a été écrit et que la valeur n’y est pas lisible. Dans votre liste de mots de passe, l’entrée s’appelle `Modelshot: Anthropic API key`, ou de même avec un autre fournisseur.

Pour supprimer une clé enregistrée :

- Décochez la case. La copie enregistrée est supprimée, et la clé du champ reste utilisable jusqu’à la fermeture de Modelshot.
- Choisissez **Retirer et supprimer** à côté du champ. Cela vide aussi le champ.

Messages sous la case :

- **Facultatif. Une clé non enregistrée est perdue à la fermeture de Modelshot.** La case est décochée, et rien n’est enregistré.
- **Enregistrée et chiffrée. Décochez la case pour supprimer la clé.** Le trousseau contient la clé du champ.
- **Une ancienne clé est encore enregistrée. Cochez la case pour la remplacer.** Vous avez saisi une autre clé. **L’utiliser** rétablit la clé enregistrée, et **La supprimer** la supprime.
- **Votre clé est enregistrée. Le trousseau de mots de passe est verrouillé.** Choisissez **Déverrouiller**. Votre système peut demander votre mot de passe. Modelshot n’ouvre jamais de lui-même un trousseau verrouillé.
- **La clé n’a pas été enregistrée, car aucun trousseau de mots de passe n’est disponible sur cet ordinateur.** D’autres phrases qui commencent ainsi donnent une autre raison. La clé fonctionne jusqu’à la fermeture de Modelshot, et rien n’a été enregistré.
- **Votre trousseau de mots de passe n’a pas de mot de passe : la clé y serait stockée en clair. Elle n’a pas été enregistrée.** Donnez un mot de passe à votre trousseau, puis cochez de nouveau la case.
- **La clé n’a pas été enregistrée, car rien n’indique que votre trousseau de mots de passe la chiffrerait. Modelshot ne peut vérifier que GNOME Keyring.** Vous utilisez probablement un autre trousseau.
- **Votre trousseau de mots de passe n’a plus de mot de passe : cette clé est lisible en clair dans son fichier. Décochez la case pour la supprimer du trousseau.** Le mot de passe a été retiré après coup. Envisagez aussi de remplacer la clé chez votre fournisseur.
- **La copie enregistrée n’a pas pu être supprimée.** La suite de la phrase indique où la supprimer à la main.
- **Un autre programme a enregistré une clé plus récente : rien n’a été supprimé.** Un terminal ou une autre fenêtre de Modelshot a remplacé la clé. Pour supprimer la plus récente, choisissez **La supprimer**.

Le fichier `kept-keys.json` de votre [dossier de données](#data-folder) énumère les fournisseurs pour lesquels vous avez coché la case. Il ne contient aucune clé.

Dans le terminal, `modelshot key save PROVIDER` enregistre une clé au même endroit, `modelshot key list` indique les clés enregistrées et `modelshot key forget PROVIDER` en supprime une.

### Identifiant du modèle

Le nom du modèle attendu par l’API du fournisseur. Modelshot l’envoie avec chaque requête et l’enregistre dans l’instantané.

Saisissez-le, ou sélectionnez-le dans la liste envoyée par le fournisseur. Voir [Liste des modèles](#model-list). Le nom affiché dans une fenêtre de chat est souvent différent.

- **OpenRouter** utilise des noms de la forme `VENDOR/MODEL`.
- **Google Gemini** exige le nom seul, sans `models/` au début.
- **Ollama** et **Serveur local** utilisent les noms des modèles que vous y avez installés.
- **Import manuel** appelle ce champ **Nom du modèle**. N’importe quel nom convient.

Dans un nouveau test ou une planification, le nom de l’instantané précédent est prérempli. **Changer de modèle** ouvre le champ.

Sans la liste, Modelshot ne vérifie pas le nom avant une exécution. Un nom incorrect mène en général à l’état **Erreur du fournisseur**, et l’exécution s’arrête après trois échecs identiques. Avec la liste, un nom qui n’y figure pas affiche **Absent de la liste fournie par OpenAI. Il est envoyé tel quel.** Il reste utilisable.

Certains noms sont des alias, qu’un fournisseur peut à tout moment associer à un modèle plus récent. Modelshot enregistre donc aussi le nom et la version communiqués avec une réponse. Voir [Modèle et paramètres](#model-and-configuration).

Pour réutiliser le modèle sans le ressaisir, choisissez **Enregistrer ce modèle** sous le champ. Voir [Modèles enregistrés](#saved-models).

> Ne saisissez jamais de clé API ici, car le nom est envoyé et enregistré avec l’instantané. Un texte qui commence comme une clé connue est refusé avec **Cette valeur ressemble à une clé API.** Modelshot ne peut pas reconnaître toutes les clés.

Un nom inutilisable affiche **Identifiant de modèle non valide. Il est trop long ou contient un caractère invisible.** ou, pour Google, **Identifiant de modèle Google Gemini non valide.** avec la correction à apporter.

| Par défaut | Valeurs autorisées | Enregistré par « Définir par défaut » | Enregistré dans l’instantané |
| --- | --- | --- | --- |
| Vide | De 1 à 256 octets, soit à peu près autant de caractères | Oui | Oui |

Dans le terminal, indiquez-le après `--model`, comme dans `modelshot snapshot --provider ollama --model llama3.2`.

### Liste des modèles

Demande au fournisseur la liste des modèles disponibles. Aucune question de benchmark n’est envoyée.

Choisissez **Charger les modèles** à côté de l’identifiant du modèle. Un fournisseur dans le cloud exige d’abord une [clé API](#api-key), et cette requête lui envoie la clé. Appuyer sur Entrée dans le champ de la clé a le même effet. Modelshot ne demande jamais la liste de lui-même, ni pendant la saisie, ni à l’ouverture d’une page. **Annuler** interrompt l’attente, et **Actualiser** redemande la liste.

La liste s’ouvre sous le champ ou au-dessus. Tapez une partie du nom pour la filtrer, déplacez-vous avec les flèches et appuyez sur Entrée, ou cliquez sur une ligne. La flèche à droite du champ la rouvre. Aucun modèle n’est choisi à votre place.

Les informations affichées dans une ligne et sous le champ dépendent du fournisseur :

| Fournisseur | Informations en plus de l’identifiant |
| --- | --- |
| Anthropic | Nom, date de sortie, tokens d’entrée, date de retrait |
| OpenAI | Date de sortie, date de retrait |
| Google Gemini | Nom, tokens d’entrée |
| OpenRouter | Nom, date de sortie, tokens d’entrée, date de retrait |
| Ollama et Serveur local | L’identifiant uniquement |

Chaque information n’apparaît que si le fournisseur la communique. Les tokens d’entrée correspondent à la taille de la fenêtre de contexte. **Obsolète** ou une date de retrait signifie que le fournisseur prévoit de supprimer le modèle : un nouveau test pourrait alors échouer. Si une ligne manque de place pour la date, elle n’affiche que **Retrait**, et la date apparaît au survol. Pour un suivi de longue durée, choisissez un autre modèle.

Quand le fournisseur donne des dates, les modèles les plus récents viennent en premier. Ceux qui ne répondent probablement pas par du texte à une question isolée figurent à la fin, sous **Autres usages (images, son, lots)**. La liste contient au maximum 5 000 entrées. Si elle est plus longue, vous pouvez toujours saisir le nom exact de tout autre modèle.

Cette requête n’est pas comptée dans la [Limite de requêtes](#max-requests). Les fournisseurs n’indiquent pas si elle est gratuite. La liste reste uniquement en mémoire et ne fait pas partie d’un instantané. Elle est supprimée si vous modifiez la clé ou l’adresse du serveur.

En cas d’échec :

- **OpenAI n’a pas accepté cette clé. Copiez-la de nouveau ou créez-en une autre.** Corrigez la clé.
- **OpenAI ne permet pas à cette clé d’obtenir la liste des modèles. Vous pouvez tout de même saisir l’ID exact.** La clé peut néanmoins convenir pour les questions.
- **OpenAI limite les requêtes. Réessayez dans un instant.**
- **Impossible de joindre OpenAI. Vérifiez la connexion Internet, puis réessayez.**
- **OpenAI n’a pas répondu à temps. Réessayez.** Modelshot attend 20 secondes pour un fournisseur dans le cloud et 5 secondes pour un serveur local.
- **Aucun serveur ne répond à l’adresse**, suivi d’une adresse, signifie que votre serveur local n’est pas démarré ou utilise une autre adresse. Voir [Adresse du serveur](#server-address).
- **Votre serveur local exige une clé, mais Modelshot n’en envoie pas aux serveurs locaux.** Désactivez cette exigence sur le serveur.

Ces listes ont été testées avec des serveurs simulés, pas avec des comptes réels.

Dans le terminal, `modelshot models --provider PROVIDER` affiche la même liste.

### Modèles enregistrés

Une liste locale des modèles que vous utilisez souvent. En choisir un remplit le fournisseur, l’identifiant du modèle et l’adresse du serveur.

Saisissez un modèle dans le formulaire, puis choisissez **Enregistrer ce modèle** sous l’identifiant. La ligne indique alors **Enregistré sur cet ordinateur**, et **Modifier…** à côté ouvre l’entrée. Vous pouvez enregistrer des modèles de tous les fournisseurs, sauf **Simulation** et **Import manuel**. Aucune clé n’est enregistrée.

Dès qu’un modèle est enregistré, une liste apparaît au-dessus des fournisseurs. Elle nomme le modèle enregistré qui est dans le formulaire, ou indique **Choisir un modèle enregistré**. Y choisir un modèle n’envoie rien. Le fournisseur, l’identifiant et l’adresse du serveur changent, et votre autorisation est retirée : vous devez de nouveau vérifier l’exécution. Le benchmark, la graine et les paramètres sont conservés. Un prompt système saisi pour un autre fournisseur n’est pas repris.

**Gérer…**, à côté de la liste, ouvre la fenêtre **Modèles enregistrés**. Elle est aussi accessible par la [recherche](#search).

- **Utiliser** place le modèle dans le formulaire. Celui qui s’y trouve déjà est marqué **Dans le formulaire**.
- **Modifier** ouvre l’entrée. **Alias (facultatif)** est un nom court de votre choix, de 80 caractères au maximum. La liste l’affiche devant l’identifiant. Terminez avec **Enregistrer les modifications**.
- La croix supprime aussitôt l’entrée, sans confirmation. **Annuler la suppression** la rétablit tant que vous ne faites rien d’autre et ne fermez pas la fenêtre.

Vous pouvez enregistrer jusqu’à 200 modèles. En modifier ou en supprimer un ne change aucun instantané.

- **Ce modèle est déjà enregistré.** Le même fournisseur, le même identifiant et la même adresse figurent dans la liste.
- **Un autre modèle de ce fournisseur a le même alias.** Choisissez un autre alias.
- **Cette entrée a été modifiée dans un autre programme. Rouvrez la liste.** Un autre processus de Modelshot a modifié l’entrée.
- **Cette entrée contient ce qui ressemble à une clé API, et aucune clé n’est jamais conservée ici. Retirez-la.** Vous avez saisi une clé comme identifiant ou comme alias. Elle n’a pas été enregistrée. Saisissez ici le nom du modèle, et la clé dans [son propre champ](#api-key).
- **Impossible d’enregistrer vos modèles et profils :** La suite de la ligne en donne la raison, par exemple un disque plein ou une autorisation manquante. Rien n’a changé.

Les entrées sont stockées en clair dans le fichier `saved.json` de votre [dossier de données](#data-folder), avec vos [profils de paramètres](#settings-profiles). La ligne de commande utilise le même fichier.

Si le fichier est endommagé, le message **Les modèles et les profils enregistrés sont illisibles.** s’affiche. Tout le reste fonctionne, et le fichier n’est pas écrasé. **Détails** en donne la raison. **Garder l’ancien fichier et recommencer** déplace le fichier dans un dossier dont le nom commence par `saved-before-reset-` et crée une liste vide.

Dans le terminal, `modelshot saved model list` les affiche, et `modelshot snapshot --saved-model NAME` en utilise un.

### Réponses simulées

Détermine les réponses écrites à l’avance que donne la simulation. Aucun modèle n’est interrogé : les scores illustrent seulement le fonctionnement de Modelshot.

- **Toutes correctes** donne la réponse attendue à chaque question.
- **Certaines incorrectes** donne une réponse fausse à la première et à la troisième question de chaque série de six. Avec **Rapide**, 4 réponses sur 12 sont fausses, et les deux scores sont de 66,7 %.
- **Certaines manquantes** ne donne aucune réponse aux deux premières questions de chaque série de six. Elles reçoivent les états **Délai dépassé** et **Limite du fournisseur**. Le score des autres réponses reste de 100 %, mais l’instantané est **Partiel** : lisez toujours le nombre de réponses notées à côté d’un score.

Pour voir une comparaison complète, prenez un instantané avec **Toutes correctes**, choisissez **Retester** dans le résultat, puis prenez-en un second avec **Certaines incorrectes**. Ce choix se trouve sous **Changer de modèle**.

Deux types de [questions supplémentaires](#extra-tasks) n’ont d’abord aucune note, même avec **Toutes correctes** : leur notation exige une personne ou un conteneur.

Ces instantanés portent l’étiquette **Simulé** et ne peuvent pas être comparés à un instantané réel. Dans leurs détails, dans leurs rapports et dans la ligne de commande, les trois choix s’appellent `perfect`, `regressed` et `flaky`.

| Par défaut | Valeurs autorisées | Enregistré par « Définir par défaut » | Enregistré dans l’instantané |
| --- | --- | --- | --- |
| Toutes correctes | L’un des trois choix | Oui | Oui |

Dans le terminal, utilisez `modelshot snapshot --model mock:perfect`, `mock:regressed` ou `mock:flaky`.

### Taille du benchmark

Détermine le nombre de questions de l’exécution. Un benchmark plus grand dure plus longtemps, peut coûter plus cher et permet de détecter des écarts plus petits.

| Choix | Questions | Entrée, environ |
| --- | --- | --- |
| **Rapide** | 6 répétées et 6 nouvelles | 14 000 tokens |
| **Standard** | 25 répétées et 25 nouvelles | 95 000 tokens |
| **Approfondi** | 50 répétées et 50 nouvelles | 240 000 tokens |

Les questions répétées reviennent à chaque nouveau test, et les questions nouvelles changent à chaque fois. L’estimation vaut pour une difficulté mixte et un seul essai, sans les réponses. Les [questions supplémentaires](#extra-tasks) s’ajoutent au nombre indiqué sur la tuile.

Utilisez **Rapide** pour vérifier qu’une connexion fonctionne, et une taille plus grande pour suivre un modèle dans le temps. Avec assez de questions, une comparaison affiche aussi un intervalle à 95 %. Avec la difficulté **Mixte**, **Standard** peut le donner pour les questions répétées, et **Approfondi** aussi pour les questions nouvelles. **Rapide** n’en donne aucun. Voir [Interpréter les écarts de score](#interpreting-score-changes).

Faites ce choix avant votre premier instantané. Un [nouveau test](#recheck) conserve la taille et les questions répétées, ce qui permet de comparer les deux.

**Le vôtre** pose vos propres questions. La tuile ouvre une liste :

- Tous les benchmarks de [votre bibliothèque](#your-library), avec leur version et leur nombre de questions. Si deux entrées paraissent identiques, chacune indique aussi ce qui la distingue, par exemple son auteur ou ses conditions. Choisissez-en une pour l’utiliser.
- **Créer un benchmark** mène à la page Benchmarks. Voir [Nouveau benchmark](#new-benchmark).
- **Choisir un fichier…** ouvre un fichier de benchmark depuis n’importe quel dossier. Son nom se termine par `.modelshot-pack`. Il n’est pas ajouté à votre bibliothèque.

La tuile affiche ensuite le nom et le nombre de questions, et une ligne en dessous indique **Choisissez une taille intégrée pour ne plus l’utiliser.** Si les questions ont plusieurs variantes, la ligne le précise. Voir [Variantes d’une question](#question-versions). [Questions supplémentaires](#extra-tasks), [Difficulté](#difficulty) et [Définir par défaut](#save-defaults) ne valent que pour les tailles intégrées et disparaissent. **Vérifier les questions**, dans le formulaire, affiche toutes les questions du fichier, pour tous les fournisseurs.

Modelshot lit le fichier au moment où vous le choisissez. Si vous le modifiez ensuite, choisissez-le de nouveau.

| Par défaut | Valeurs autorisées | Enregistré par « Définir par défaut » | Enregistré dans l’instantané |
| --- | --- | --- | --- |
| Rapide | Une taille intégrée ou votre propre benchmark | Taille intégrée uniquement | Oui |

Dans le terminal, utilisez `modelshot snapshot --preset quick`, `standard` ou `thorough`. `--pack NAME` utilise l’un de vos benchmarks.

### Paramètres avancés

Questions supplémentaires, essais, limites et paramètres de génération. Les valeurs par défaut conviennent pour un premier instantané.

Les options affichées dépendent du fournisseur et du benchmark :

| Option | Affichée pour |
| --- | --- |
| [Questions supplémentaires](#extra-tasks), [Difficulté](#difficulty) | Un nouvel instantané avec un benchmark intégré |
| [Essais par question](#attempts-per-task) | Un nouvel instantané |
| [Graine](#seed) | Un nouvel instantané, ou un nouveau test sous le nom **Graine des questions nouvelles**, sauf si les questions du benchmark sont fixes |
| [Adresse du serveur](#server-address) | Ollama et Serveur local |
| [Profil de paramètres](#settings-profiles), [Limite de sortie](#output-token-cap), [Réessais](#retries), [Délai d’attente](#timeout), [Température](#temperature), [Top p](#top-p), [Prompt système](#system-prompt) | Fournisseurs dans le cloud, Ollama et Serveur local |
| [Effort de raisonnement](#reasoning-effort) | OpenAI, OpenRouter et Serveur local |
| [Définir par défaut](#save-defaults) | Un nouvel instantané avec un benchmark intégré |

Une planification répète les questions de sa référence et ne propose donc que les paramètres des requêtes. La ligne est absente si aucune de ces options ne s’applique.

Dans un champ numérique, utilisez les boutons moins et plus, cliquez pour saisir une valeur, ou faites glisser le nombre. Un texte qui n’est pas un nombre entier, comme `4k`, laisse la valeur inchangée. Un champ de texte au contour rouge contient une valeur non valide.

Une ligne repliée peut masquer une valeur incorrecte. Le bouton est alors grisé, et un message rouge à proximité indique l’erreur, par exemple **La température doit être comprise entre 0 et 2.** Dépliez la ligne pour la corriger.

Dans le terminal, `modelshot snapshot --help` affiche tous les paramètres.

### Questions supplémentaires

Ajoute des questions plus longues à un benchmark intégré. Chaque type en ajoute deux : une question répétée et une question nouvelle.

- **Réponse rédigée** demande une courte explication selon le règlement fictif d’une entreprise, et vaut 3 points. Une personne ou un second modèle doit la noter. Jusque-là, elle affiche **En attente du jugement d’une personne ou d’une IA, selon la grille d’évaluation.** Voir [Évaluer une réponse](#review-an-answer).
- **Programme Rust** demande un programme complet en Rust, et vaut 31 points. Modelshot ne le note que si vous autorisez son exécution dans un conteneur. Voir [Exécution de code](#code-execution).
- **Correctif multifichier** présente trois petits fichiers Rust qui contiennent deux erreurs, demande les corrections et les résultats, et vaut 6 points. Modelshot le note aussitôt, sans exécuter de code.

Une réponse sans note rend l’instantané **Partiel** et l’exclut de l’[historique des scores](#score-history), même si vous l’évaluez plus tard. N’ajoutez les deux premiers types que si vous prévoyez de les noter.

Une question supplémentaire notée supprime aussi l’intervalle à 95 % du score des questions nouvelles, car il n’y a pas de deuxième question de ce type.

Avec la difficulté **Mixte**, elles sont toutes de niveau 1 dans **Rapide**, de niveau 2 dans **Standard** et de niveau 3 dans **Approfondi**. Une [difficulté](#difficulty) fixe s’applique aussi à ces questions.

Dans la liste des questions, elles s’appellent **Explication fondée sur un texte**, **Rust, entrée standard** et **Correctif de dépôt Rust**. Dans le score, chacune compte pour une question, quel que soit son nombre de points.

| Par défaut | Valeurs autorisées | Enregistré par « Définir par défaut » | Enregistré dans l’instantané |
| --- | --- | --- | --- |
| Toutes désactivées | Activé ou désactivé, pour chaque type | Oui | Oui |

Dans le terminal, ajoutez `--code`, `--writing` ou `--repository` à `modelshot snapshot`.

### Difficulté

Fixe la difficulté des questions d’un benchmark intégré, de 1 à 3. Les niveaux élevés utilisent des listes plus longues, davantage de règles et des documents plus longs.

- **Mixte** alterne les trois niveaux. **Rapide** contient alors deux questions de chaque niveau parmi les questions répétées et deux parmi les questions nouvelles. Gardez ce choix sauf raison particulière.
- **1** donne des questions courtes. L’ensemble des questions de **Rapide** fait environ 2 500 tokens.
- **2** est intermédiaire, avec environ 14 000 tokens.
- **3** contient de longs textes à parcourir. L’ensemble des questions de **Rapide** fait environ 64 000 tokens, et une seule question peut en compter 32 000. L’exécution dure plus longtemps, coûte plus cher chez un fournisseur payant, et les textes doivent tenir dans la fenêtre de contexte du modèle.

Choisissez un niveau fixe si, avec **Mixte**, un modèle résout tout ou presque rien. Un score toujours égal à 100 % ou à 0 % ne peut révéler aucun changement.

Les niveaux décrivent la construction des questions. Leur difficulté réelle pour des personnes ou des modèles n’a pas été mesurée. Le niveau 3 n’est pas trois fois plus difficile que le niveau 1.

Un [nouveau test](#recheck) conserve la difficulté. Des instantanés de difficultés différentes ne peuvent pas être comparés.

| Par défaut | Valeurs autorisées | Enregistré par « Définir par défaut » | Enregistré dans l’instantané |
| --- | --- | --- | --- |
| Mixte | Mixte, 1, 2 ou 3 | Non | Oui |

Dans le terminal, utilisez `modelshot snapshot --difficulty 2`.

### Essais par question

Le nombre de fois où chaque question est posée dans une exécution. Plusieurs essais montrent la variation des réponses à paramètres identiques.

Un modèle peut donner deux réponses différentes à la même question. Un seul essai ne permet pas de distinguer une erreur stable d’une erreur occasionnelle. Avec plusieurs essais, le score d’une question est la moyenne de ses essais notés, et les résultats affichent l’étendue par question. Voir [Scores par compétence](#scores-by-skill).

Ce nombre multiplie les requêtes, la durée et le coût éventuel. **Rapide** avec 3 essais envoie 36 requêtes au lieu de 12. Le panneau indique alors **3 essais par question, 36 au total.**

Chaque essai est une requête distincte. Le modèle ne voit pas ses réponses précédentes.

Un seul essai suffit pour un premier aperçu. C’est aussi la seule valeur avec laquelle une comparaison affiche le test exact. Un nouveau test conserve ce nombre, car des instantanés dont il diffère ne peuvent pas être comparés.

| Par défaut | Valeurs autorisées | Enregistré par « Définir par défaut » | Enregistré dans l’instantané |
| --- | --- | --- | --- |
| 1 | De 1 à 10 | Oui | Oui |

Dans le terminal, utilisez `modelshot snapshot --repeats 3`.

### Graine

Détermine les questions générées. La même graine produit les mêmes questions.

Laissez le champ vide dans la plupart des cas. Il affiche alors **Automatique**, et la date et l’heure actuelles servent de graine.

Saisissez un nombre pour qu’une autre personne reçoive exactement vos questions, ou pour tester deux modèles sur les mêmes. Par exemple, `42` donne toujours les mêmes questions avec la même taille, les mêmes questions supplémentaires et la même difficulté, tant que la version du générateur de questions est identique.

La graine n’est jamais transmise au modèle et ne rend pas ses réponses reproductibles.

Dans un nouveau test, le champ s’appelle **Graine des questions nouvelles**. Il ne détermine que ces questions, car les questions répétées restent identiques. Si votre graine devait répéter une question précédente, Modelshot en utilise une autre. Un message indique alors les deux graines.

Un benchmark personnel dont chaque question n’a qu’une variante n’a pas de graine. L’instantané affiche ses graines sous [Modèle et paramètres](#model-and-configuration).

Si la valeur n’est pas valide, le champ a un contour rouge et le panneau affiche **La graine doit être un nombre entier compris entre 0 et 18446744073709551615.** Corrigez le nombre ou videz le champ.

| Par défaut | Valeurs autorisées | Enregistré par « Définir par défaut » | Enregistré dans l’instantané |
| --- | --- | --- | --- |
| Automatique | Vide, ou un nombre entier de 0 à 18446744073709551615 | Non | Oui |

Dans le terminal, utilisez `modelshot snapshot --seed 42`.

### Profils de paramètres

Un groupe nommé de limites de requêtes et de paramètres de génération. Appliquez un profil pour utiliser les mêmes paramètres avec différents modèles.

Un profil contient :

- [Limite de sortie](#output-token-cap), [Limite de requêtes](#max-requests), [Réessais](#retries) et [Délai d’attente](#timeout)
- [Température](#temperature), [Top p](#top-p) et [Effort de raisonnement](#reasoning-effort)
- un [prompt système](#system-prompt), si vous en incluez un

Il ne contient ni le modèle, ni l’adresse du serveur, ni le benchmark, ni le nombre d’essais, ni la graine, ni le seuil de dépenses, ni une clé, ni aucune autorisation.

Pour en créer un, réglez les valeurs dans le formulaire et choisissez **Enregistrer comme profil…** dans **Paramètres avancés**. La fenêtre s’ouvre avec les valeurs du formulaire. Saisissez un **Nom du profil** de 80 caractères au maximum, vérifiez les valeurs et choisissez **Enregistrer le profil**. Un champ vidé garde la valeur par défaut qu’il affiche. **Inclure un prompt système** est désactivé au départ. Si vous l’activez, le texte est envoyé avec chaque requête qui utilise le profil et enregistré dans chaque instantané : n’y mettez jamais de clé.

Pour l’utiliser, choisissez-le dans la liste **Profil de paramètres**. Il fixe toutes ses valeurs, et celles qu’il ne contient pas reviennent à leur valeur par défaut, à deux exceptions près : un prompt système que vous avez saisi est conservé, sauf si le profil apporte le sien, et [Arrêt après ce coût communiqué (USD)](#stop-after-reported-usd) est conservé. Votre autorisation est retirée, et rien n’est envoyé.

La liste indique l’état du formulaire :

- **Paramètres par défaut** signifie que toutes les valeurs sont celles par défaut. Choisissez cette ligne pour y revenir.
- **Vos propres paramètres** signifie que vous avez changé des valeurs sans utiliser de profil.
- Un nom désigne le profil correspondant. Si vous changez ensuite une valeur, le nom est suivi de **modifié**.

Les lignes sous la liste décrivent l’effet du choix, par exemple **Partiel : pose au maximum 5 des 12 questions et essais prévus.** ou **Anthropic n’accepte pas d’effort de raisonnement : ce paramètre n’est donc pas repris.** Lisez-les, car un profil peut aussi supprimer ou relever une limite que vous avez fixée.

**Gérer…** ouvre la fenêtre **Profils de paramètres**, accessible aussi par la [recherche](#search). **Nouveau profil** en crée un avec des champs vides. Sélectionnez un profil pour voir ses valeurs. **Utiliser ce profil** les place dans le formulaire. Les autres boutons sont **Modifier**, **Dupliquer** et **Supprimer**. **Annuler la suppression** rétablit un profil supprimé tant que vous ne faites rien d’autre et ne fermez pas la fenêtre. Si vous modifiez un profil en cours d’utilisation, le formulaire est mis à jour.

Vous pouvez enregistrer jusqu’à 200 profils. Ils sont stockés en clair dans le fichier `saved.json` de votre [dossier de données](#data-folder). La ligne de commande utilise les mêmes. [Définir par défaut](#save-defaults) ne retient pas le profil utilisé. **Simulation** et **Import manuel** n’envoient aucune requête, et un profil n’y a aucun effet.

Dans le terminal, `modelshot saved profile list` les affiche, et `modelshot snapshot --saved-profile NAME` en utilise un.

### Adresse du serveur

L’adresse d’un serveur de modèles local. Nécessaire uniquement si le serveur n’utilise pas son adresse par défaut.

Le champ **Adresse du serveur sur cet ordinateur** apparaît pour **Ollama** et **Serveur local**. Laissez-le vide si l’adresse affichée en gris est la bonne :

- `http://127.0.0.1:11434` pour Ollama
- `http://127.0.0.1:8080` pour Serveur local

Le nombre à la fin est le port. Le serveur l’affiche en général à son démarrage. S’il indique 1234, saisissez `http://127.0.0.1:1234`. Le serveur de llama.cpp utilise 9931 depuis sa version 0.7.0, LM Studio 1234 et vLLM 8000.

Trois formes sont autorisées. Remplacez `PORT` par un nombre de 1 à 65535 :

- `http://127.0.0.1:PORT`
- `http://localhost:PORT`
- `http://[::1]:PORT`

N’ajoutez ni chemin comme `/v1`, ni barre oblique à la fin : Modelshot complète l’adresse. Une adresse sur un autre ordinateur ou sur Internet est refusée, de même que `https`. Un message qui commence par **L’adresse du serveur doit être http://** donne alors un exemple d’adresse correcte.

Pour vérifier l’adresse, choisissez **Charger les modèles**. Si une liste apparaît, le serveur répond. Voir [Liste des modèles](#model-list).

L’adresse est propre à son fournisseur. Si vous en choisissez un autre, elle quitte le formulaire et réapparaît quand vous revenez au premier.

| Par défaut | Valeurs autorisées | Enregistré par « Définir par défaut » | Enregistré dans l’instantané |
| --- | --- | --- | --- |
| L’adresse habituelle | Une adresse sur cet ordinateur | Oui | Uniquement si vous en saisissez une |

Dans le terminal, utilisez `modelshot snapshot --endpoint URL`.

### Limite de sortie

Le nombre maximal de tokens de sortie par réponse. Une réponse qui atteint la limite est tronquée.

En anglais, un token fait environ quatre caractères : 512 tokens représentent environ 2 000 caractères. La plupart des réponses sont ici bien plus courtes.

Une réponse qui atteint la limite reçoit l’état **Tronquée**. Modelshot conserve le texte, mais ne lui donne pas de note.

Augmentez la limite si vous voyez cet état. Il est fréquent avec les modèles qui raisonnent avant de répondre, car de nombreux fournisseurs comptent le raisonnement masqué dans la sortie. Un tel modèle peut épuiser toute la limite sans renvoyer de texte. Dans ce cas, essayez 4 096.

Une limite plus élevée augmente aussi le coût maximal d’une exécution. La page de vérification affiche la limite multipliée par le nombre de requêtes, en **tokens de sortie au maximum**.

Les boutons modifient la valeur par pas de 128.

| Par défaut | Valeurs autorisées | Enregistré par « Définir par défaut » | Enregistré dans l’instantané |
| --- | --- | --- | --- |
| 512 | De 1 à 32 768 | Oui | Oui |

Dans le terminal, utilisez `modelshot snapshot --max-output-tokens 2048`.

### Réessais

Le nombre maximal de nouvelles tentatives pour une requête après un échec temporaire. Une réponse fausse n’entraîne jamais de nouvelle tentative.

Une nouvelle tentative suit une connexion perdue, un délai dépassé, une réponse qui signale un trop grand nombre de requêtes, ou une erreur interne du serveur. La première attend une demi-seconde, la deuxième une seconde et la troisième deux secondes. Si le fournisseur demande une pause plus longue, Modelshot la respecte. Mais une pause de plus de 30 secondes, ou plus longue que votre [délai d’attente](#timeout), met fin à l’exécution.

Utilisez 1 ou 2 si la connexion ou le fournisseur échoue de temps en temps. Gardez 0 si vous préférez une réponse manquante à une seconde requête. Le résultat indique le nombre de nouvelles tentatives utilisées.

> Une requête qui a échoué peut tout de même être facturée, tout comme chaque nouvelle tentative.

Les nouvelles tentatives sont aussi comptées dans la [Limite de requêtes](#max-requests).

Après trois échecs identiques d’affilée, toutes questions confondues, l’exécution s’arrête, et les questions restantes ont l’état **Non envoyée**. Les nouvelles tentatives comptent aussi. Une réponse non valide, refusée ou tronquée ne compte pas. Dès qu’une réponse est arrivée, une question trop longue pour le modèle ou pour la mémoire de votre ordinateur ne compte pas non plus. Avec 2 ou 3 nouvelles tentatives, une seule question qui échoue toujours de la même façon met donc fin à l’exécution.

Une valeur dans [Arrêt après ce coût communiqué (USD)](#stop-after-reported-usd) désactive les nouvelles tentatives.

| Par défaut | Valeurs autorisées | Enregistré par « Définir par défaut » | Enregistré dans l’instantané |
| --- | --- | --- | --- |
| 0 | De 0 à 3 | Non | Oui |

Dans le terminal, utilisez `modelshot snapshot --retries 2`.

### Délai d’attente

Le nombre de secondes d’attente pour chaque réponse. Une réponse qui dépasse ce délai est enregistrée comme manquante, pas comme fausse.

Le champ s’appelle **Délai d’attente (s)**. Modelshot demande la réponse en une seule fois : elle ne commence donc en général à arriver que lorsqu’elle est complète. Si rien n’est arrivé à la fin du délai, ou si une réponse commence puis s’interrompt aussi longtemps, l’état est **Délai dépassé**. Un fournisseur peut aussi signaler son propre dépassement de délai.

Augmentez-le pour un modèle local lent, ou pour un modèle qui raisonne longtemps avant de répondre. Si plusieurs réponses ont l’état **Délai dépassé**, essayez 300. Un modèle local peut aussi demander plus de temps pour la première question, pendant son chargement.

Avec un long délai d’attente, une exécution dont la connexion est coupée dure plus longtemps. Elle s’arrête après trois délais dépassés d’affilée.

Un fournisseur peut terminer et facturer une réponse que vous n’attendez plus.

Les boutons modifient la valeur par pas de 10.

| Par défaut | Valeurs autorisées | Enregistré par « Définir par défaut » | Enregistré dans l’instantané |
| --- | --- | --- | --- |
| 90 | De 1 à 900 secondes | Non | Oui |

Dans le terminal, utilisez `modelshot snapshot --timeout-seconds 180`.

### Température

Règle le caractère aléatoire des réponses du modèle. Une valeur basse donne des réponses plus constantes, une valeur élevée des réponses plus variées.

Laissez le champ vide pour tester le modèle tel que la plupart des gens l’utilisent. Il affiche alors **Par défaut**, Modelshot n’envoie aucune température, et le fournisseur décide.

Saisissez `0` pour que les réponses varient aussi peu que le modèle le permet. Ce n’est pas une garantie : même à 0, de nombreux modèles peuvent encore répondre différemment.

Certains modèles refusent ce paramètre. Les requêtes échouent alors avec **Erreur du fournisseur**. Modelshot ne change jamais la valeur de lui-même pour l’éviter. Videz le champ et relancez l’exécution.

Gardez la même valeur pour les instantanés à comparer. Un changement de température peut changer le score sans que le modèle ait changé.

Le séparateur décimal est le point ou la virgule, comme dans `0.7` ou `0,7`. Une valeur non valide affiche l’un de ces messages :

- **La température doit être un nombre compris entre 0 et 2.**
- **La température doit être comprise entre 0 et 2.**
- **Anthropic accepte une température comprise entre 0 et 1.**

| Par défaut | Valeurs autorisées | Enregistré par « Définir par défaut » | Enregistré dans l’instantané |
| --- | --- | --- | --- |
| Par défaut, non envoyée | De 0 à 2, avec Anthropic de 0 à 1 | Non | Oui |

Dans le terminal, utilisez `modelshot snapshot --temperature 0`.

### Top p

Restreint l’échantillonnage aux tokens les plus probables dont la probabilité cumulée atteint cette valeur. La valeur 1 n’impose aucune restriction.

À chaque étape, un modèle dispose d’une liste de mots suivants possibles, chacun avec une probabilité. Avec `0.9`, il ne choisit que parmi les plus probables qui représentent ensemble 90 %.

Laissez le champ vide dans la plupart des cas. Il affiche alors **Par défaut**, Modelshot n’envoie aucune valeur, et le fournisseur décide.

Pour agir sur la variété des réponses, changez la [Température](#temperature) ou cette valeur, mais pas les deux : vous ne sauriez pas laquelle a eu un effet. Certains modèles refusent l’une d’elles ou les deux ensemble, et les requêtes échouent alors.

Gardez la même valeur pour les instantanés à comparer.

Le séparateur décimal est le point ou la virgule. Une valeur non valide affiche **Le top p doit être un nombre compris entre 0 et 1.** ou **Le top p doit être compris entre 0 et 1.**

| Par défaut | Valeurs autorisées | Enregistré par « Définir par défaut » | Enregistré dans l’instantané |
| --- | --- | --- | --- |
| Par défaut, non envoyé | De 0 à 1 | Non | Oui |

Dans le terminal, utilisez `modelshot snapshot --top-p 0.9`.

### Effort de raisonnement

Règle la quantité de raisonnement des modèles compatibles avant leur réponse. Une valeur élevée prend plus de temps et consomme en général plus de tokens facturés.

Le champ n’apparaît que pour **OpenAI**, **OpenRouter** et **Serveur local**. Pour les autres fournisseurs, Modelshot n’envoie aucun effort, même si une valeur précédente figure encore dans le formulaire ou si un [profil de paramètres](#settings-profiles) en contient une.

- **Par défaut** n’envoie rien, et le fournisseur décide.
- **minimal**, **low**, **medium**, **high** et **xhigh** demandent de plus en plus de raisonnement.

Tous les modèles ne prennent pas en charge ce paramètre, ni ses cinq valeurs. Dans ce cas, le fournisseur peut refuser la requête ou ignorer le paramètre. Modelshot ne peut pas savoir s’il a été ignoré.

Le raisonnement masqué peut être compté dans la [Limite de sortie](#output-token-cap). Si, avec un effort plus élevé, des réponses deviennent **Tronquées**, augmentez la limite. Si leur état devient **Délai dépassé**, augmentez le [délai d’attente](#timeout).

Entre deux instantanés d’effort différent, l’effet du paramètre se confond avec un éventuel changement du modèle. Pour suivre un modèle, gardez le même effort.

| Par défaut | Valeurs autorisées | Enregistré par « Définir par défaut » | Enregistré dans l’instantané |
| --- | --- | --- | --- |
| Par défaut, non envoyé | Par défaut ou l’un des cinq niveaux | Non | Oui |

Dans le terminal, utilisez `modelshot snapshot --reasoning-effort low`.

### Prompt système

Une instruction envoyée au modèle avec chaque question, comme un rôle ou une règle. Elle permet de tester un modèle dans les conditions de votre propre application.

Laissez ce champ vide pour un test simple du modèle. Remplissez-le si votre application envoie toujours la même instruction et que vous voulez mesurer le modèle avec elle.

Une instruction peut faire baisser les scores sans que le modèle soit en cause. Les questions exigent des formats exacts, par exemple un nombre seul. Si votre texte dit « explique toujours ta réponse », des réponses justes peuvent ne pas respecter le format demandé.

Le texte est envoyé avec chaque question et s’ajoute à chaque fois aux tokens d’entrée. Une instruction de 400 caractères ajoute environ 100 tokens à chaque requête.

> Le texte complet est enregistré dans chaque instantané, lisible par toute personne qui obtient le fichier. N’y mettez ni mots de passe, ni clés, ni données privées.

La page de vérification l’affiche de nouveau sous **Prompt système inclus**.

Un prompt système n’est envoyé qu’au fournisseur pour lequel vous l’avez saisi. Si vous choisissez un autre fournisseur, le texte quitte le formulaire, et une ligne indique, par exemple, **Le prompt système était destiné à Anthropic. OpenAI ne le reçoit pas.** Choisissez **L’envoyer ici aussi** si l’autre fournisseur peut le recevoir. Si vous revenez au premier fournisseur, le texte réapparaît.

Pour réutiliser un prompt système dans d’autres exécutions, incluez-le dans un [profil de paramètres](#settings-profiles).

Un texte trop long affiche **Le prompt système dépasse 16 Kio.** Un texte qui contient ce qui ressemble à une clé API est refusé, car le prompt est envoyé et enregistré avec l’instantané.

| Par défaut | Valeurs autorisées | Enregistré par « Définir par défaut » | Enregistré dans l’instantané |
| --- | --- | --- | --- |
| Vide | Jusqu’à 16 Kio, environ 16 000 caractères | Non | Oui |

Dans le terminal, utilisez `modelshot snapshot --system TEXT`, ou `--system-file FILE` pour un texte plus long.

### Définir par défaut

Enregistre les choix principaux de ce formulaire comme valeurs par défaut des nouveaux instantanés. Les clés API et les autorisations ne sont jamais enregistrées.

| Enregistré | Non enregistré |
| --- | --- |
| Fournisseur et identifiant du modèle | Difficulté et graine |
| Taille du benchmark et questions supplémentaires | Nouvelles tentatives et délai d’attente |
| Essais par question | Température, top p et effort de raisonnement |
| Limite de sortie | Prompt système et profil de paramètres choisi |
| Adresse du serveur, pour un serveur local | Limite de requêtes et seuil de dépenses |

Un message confirme l’enregistrement : **Le modèle, l’adresse du serveur, le benchmark, les questions supplémentaires, le nombre d’essais et la limite de sortie sont enregistrés. Les clés et les autorisations ne sont jamais enregistrées.**

L’identifiant du modèle ne doit pas être vide. Sinon, **Saisissez un nom de modèle avant d’enregistrer ces valeurs par défaut.** s’affiche et rien n’est enregistré. **Impossible d’enregistrer vos valeurs par défaut :** est suivi de la raison, par exemple un disque plein ou une autorisation manquante.

Pour conserver plusieurs modèles, ou des paramètres comme la température, utilisez [Modèles enregistrés](#saved-models) et [Profils de paramètres](#settings-profiles). Une clé API n’est conservée que par sa propre case à cocher. Voir [Conserver une clé](#remember-a-key).

Ces choix sont enregistrés dans le fichier `preferences.json` de votre [dossier de données](#data-folder). La ligne de commande utilise le même fichier.

Le bouton se trouve à la fin de **Paramètres avancés**. Il est absent avec un benchmark personnel, dans un nouveau test ou une planification, et tant que le fichier des préférences est endommagé. Voir [Préférences endommagées](#damaged-preferences).

Dans le terminal, `modelshot config --provider PROVIDER --model MODEL` les enregistre, et `modelshot config` les affiche.

### Questions d’une exécution

Les benchmarks intégrés testent six compétences, et chaque question a une seule réponse connue. La moitié des questions revient à chaque nouveau test, l’autre moitié est nouvelle.

Les questions qui reviennent s’appellent **Répétées**. Elles restent identiques mot pour mot, et chaque réponse peut être comparée à la précédente. Les autres s’appellent **Nouvelles**. Elles montrent si un résultat se confirme sur des questions absentes de l’instantané précédent. Dans le panneau à côté du formulaire, les premières sont des cases pleines et les secondes des cases vides.

Les six compétences alternent :

- **Itérateurs Rust** demande ce qu’affichent quelques lignes d’un programme.
- **Calcul avec des entiers** demande un calcul. Au niveau 3, la compétence s’appelle **Mouvements de stock** et suit le stock d’un entrepôt pendant huit jours.
- **Contraintes d’ordre** demande l’ordre de quelques lettres, à partir d’indices.
- **Contraintes JSON** demande de filtrer et de trier une liste, puis de la renvoyer dans un format exact.
- **Recherche en deux étapes** demande de trouver une valeur dans un long texte, en passant par une seconde table.
- **Règlement fictif** demande d’appliquer des règles inventées à un cas.

Les nombres, les textes et les règles sont générés : la culture générale n’est d’aucune aide.

Toutes les questions répétées sont posées en premier, puis toutes les questions nouvelles. Modelshot envoie une question à la fois et attend la réponse. Chaque requête ne contient qu’une seule question. Le modèle ne voit ni les autres questions, ni ses réponses précédentes.

**Vérifier les questions** ouvre la liste. Pour un fournisseur dans le cloud ou un serveur local avec un benchmark intégré, elle se trouve sur la page de vérification, sous **Détails des requêtes et questions**. La première ligne résume le plan, par exemple **12 questions · niveaux de difficulté 1/2/3 · 6 répétées (2/2/2) · 6 nouvelles (2/2/2) · 12 essais prévus**. Les nombres entre parenthèses comptent les questions des niveaux 1, 2 et 3.

Chaque question figure en dessous avec son nom, comme `replay-001`, sa compétence et son texte complet. **Afficher tout le texte**, ou un bouton qui indique le nombre de lignes, déplie un long texte, et **Afficher moins** le replie. Les questions affichées sont exactement celles qui seront posées. Une modification du formulaire peut les changer. Les réponses attendues ne sont pas affichées.

Pour une planification, la liste s’appelle **Détails du benchmark**. Elle indique **Les questions répétées sont reposées. Les questions nouvelles sont choisies au moment de l’exécution.** Avec un benchmark intégré, elle n’affiche que les questions répétées. Avec un benchmark personnel, elle affiche toutes les variantes qu’une exécution peut poser.

Les questions d’un benchmark personnel sont celles de son fichier. Voir [Variantes d’une question](#question-versions).

Dans le terminal, `modelshot snapshot --dry-run --show-questions` les affiche et n’envoie rien.

### Données envoyées aux fournisseurs

Indique la destination des prompts avant tout envoi. Elle dépend uniquement du fournisseur sélectionné.

Le formulaire répartit les fournisseurs en deux groupes. Ceux de **Cloud** sont des services en ligne, avec la mention **peut facturer des frais sur votre compte**. Ceux de **Sur cet ordinateur** n’exigent pas de clé API. Le panneau à côté du formulaire l’indique ensuite pour votre choix :

| Texte du panneau | Fournisseur | Destinataire des questions |
| --- | --- | --- |
| **Reste sur cet ordinateur** | Simulation | Aucun. Les réponses sont écrites à l’avance. Rien n’est envoyé et rien n’est facturé. |
| **Vous recueillez les réponses** | Import manuel | Les personnes ou les services auxquels vous les donnez. Modelshot n’envoie rien. Un texte collé dans un chat est transmis au service correspondant. |
| **Envoi à un serveur sur cet ordinateur** | Ollama, Serveur local | Uniquement ce serveur. Il pourrait transmettre le texte sur Internet, par exemple s’il propose des modèles dans le cloud. Modelshot ne peut pas le détecter : utilisez un serveur de confiance. |
| **Envoi à Anthropic**, ou le nom d’un autre fournisseur dans le cloud | Cloud | Cette entreprise, par une connexion chiffrée à son adresse fixe. OpenRouter transmet les questions à un autre hôte. |

Chaque requête à un modèle contient :

- l’identifiant du modèle et le texte d’une seule question
- votre [prompt système](#system-prompt), si vous en avez saisi un
- la limite de tokens de sortie, ainsi que la température, le top p ou l’effort de raisonnement si vous les avez fixés
- votre [clé API](#api-key), uniquement pour les fournisseurs dans le cloud et uniquement pour celui auquel elle appartient

Les réponses attendues, les règles de notation, les tests cachés et les graines ne sont jamais envoyés au modèle testé. Si vous utilisez ensuite un [juge IA](#ai-judge), ce second modèle reçoit une réponse rédigée avec sa question, la réponse attendue et les règles. Aucun serveur de Modelshot ne reçoit les questions, les réponses ou les clés d’une exécution.

D’autres requêtes ne contiennent aucune question :

- **Charger les modèles** demande sa liste de modèles à un fournisseur ou à un serveur local. Votre clé est envoyée au fournisseur dans le cloud. Voir [Liste des modèles](#model-list).
- Pour **OpenRouter**, Modelshot peut envoyer une seconde requête pour connaître le coût de la première.
- Pour **Ollama**, il demande la liste des modèles installés avant et après une question. Au début d’une exécution, et après une question ou une réponse qui n’a pas tenu, il demande aussi le contexte du modèle chargé.
- La [Marketplace](#marketplace-page) charge sa liste publique, et un benchmark quand vous le lisez ou le téléchargez. Aucune clé n’accompagne ces requêtes.
- Avec un [compte dans la marketplace](#marketplace-account), vos publications, notes, avis et signalements y sont envoyés quand vous appuyez sur le bouton d’envoi. Un benchmark publié est public, avec toutes ses questions et toutes ses réponses.

Dans le terminal, ajoutez `--dry-run` à `modelshot snapshot` et lisez la ligne qui commence par `Goes to`. Rien n’est envoyé.

### Exécution de code

Exécute les programmes écrits par le modèle dans un conteneur isolé afin de les noter. Si l’exécution de code est désactivée, les programmes sont enregistrés sans note.

Seule la question supplémentaire **Programme Rust** demande de tels programmes. Voir [Questions supplémentaires](#extra-tasks). La case se trouve à côté du formulaire pour **Simulation**, si le benchmark contient cette question, et toujours pour **Import manuel**, car une feuille de réponses peut contenir de tels programmes. Pour les autres fournisseurs, et pour toute planification, elle se trouve sur la page de vérification si le benchmark contient cette question.

La case **N’exécuter les programmes Rust qu’avec des limites Docker vérifiées** est décochée à chaque démarrage. Elle se décoche aussi quand vous quittez la page, changez une limite ou la clé, ou lancez une exécution. Elle n’est jamais enregistrée.

Un programme écrit par un modèle peut contenir n’importe quoi. Modelshot ne l’exécute donc jamais directement sur votre ordinateur : il lui faut Docker, qui exécute des logiciels dans des conteneurs isolés de vos fichiers. Pour le préparer :

1. Installez Docker sur cet ordinateur, avec des conteneurs Linux. Un Docker installé sur un autre ordinateur est refusé.
2. Téléchargez la seule image de conteneur acceptée par Modelshot. Modelshot ne la télécharge jamais de lui-même.
3. Vérifiez le résultat avec `modelshot sandbox`. La commande nomme l’image, puis affiche `Docker is ready`, ou `no Rust program can run here` avec la raison.

```sh
digest=996ea1f6b13cbc7c6af06cca5e109a178aadc9717bfcd58ca64240f9bbc15e7c
docker pull rust@sha256:$digest
modelshot sandbox
```

Ces lignes sont destinées à un terminal sous Linux ou macOS. Sous Windows, tapez le long nombre directement après `sha256:`.

Chaque programme a son propre conteneur, sans réseau et sans accès à vos fichiers. Il dispose d’un processeur, de 768 Mio de mémoire, de 15 secondes pour la compilation et de 3 secondes pour l’exécution.

- Un programme qui ne se compile pas, qui s’arrête sur une erreur ou qui affiche plus de 16 Kio n’obtient aucun point.
- Un programme trop long n’obtient pas de note. La réponse affiche **Délai du bac à sable dépassé. Pas de score d’exactitude.**
- Si la case était décochée, le programme est enregistré sans note. La réponse affiche **Ce programme a été enregistré sans être exécuté, car l’exécution de code n’était pas autorisée pour cet instantané.**
- Si Docker n’était pas prêt ou a échoué, il n’y a pas de note non plus. La réponse affiche **Le bac à sable n’était pas disponible ou a échoué : ce programme n’a donc pas de score. Les diagnostics en indiquent la raison.**

**Tests et diagnostics**, sous la réponse, contient les détails. Si Docker n’était pas prêt, la liste des éléments requis y figure. Pour un programme exécuté, tous les tests y figurent. Modelshot exécute alors le programme une fois de plus avec de petites entrées, pour trouver un exemple simple d’erreur. Cela ne change pas le score. Si la sortie ou les messages dépassent 16 Kio, seul leur début est enregistré, et une ligne l’indique.

Décidez avant l’exécution. Un programme enregistré sans être exécuté ne peut plus l’être ensuite. Seule une personne peut encore le noter. Voir [Évaluer une réponse](#review-an-answer).

> Un conteneur n’est pas une barrière parfaite. Il partage le noyau de son système avec d’autres programmes, et cette protection n’a fait l’objet d’aucune certification indépendante. En cas de doute, ne cochez pas la case.

Dans le terminal, `modelshot sandbox` indique si des programmes peuvent être exécutés ici, et `modelshot snapshot --execute-code` les exécute pour un seul instantané.

### Import manuel

Note des réponses recueillies en dehors de Modelshot, par exemple dans une interface de chat. Modelshot exporte les questions dans un fichier et importe le fichier rempli.

1. Choisissez **Import manuel** et un benchmark. **Rapide** correspond à 12 réponses à recueillir.
2. Choisissez **Préparer la feuille de réponses…** et enregistrez le fichier. La boîte de dialogue s’ouvre dans le dossier `exports` et propose le nom `answers.json`, ou le premier nom libre, comme `answers-2.json`. Un second fichier, `answers.json.private.json`, apparaît à côté.
3. Ouvrez `answers.json` dans un éditeur de texte. Donnez au modèle un `prompt` à la fois, de préférence dans un nouveau chat à chaque fois, afin que les réponses précédentes ne l’aident pas.
4. Mettez chaque réponse à la place de `null`, entre guillemets droits doubles. Enregistrez le fichier.
5. Revenez au formulaire, choisissez **Import manuel**, saisissez un **Nom du modèle** et choisissez **Importer les réponses…**. Sélectionnez `answers.json`.

Exemple d’entrée remplie :

```json
{
  "task": "replay-001",
  "attempt": 1,
  "prompt": "The question, already filled in",
  "answer": "First line\nSecond \"quoted\" line"
}
```

Écrivez un saut de ligne sous la forme `\n`, un guillemet droit double sous la forme `\"` et une barre oblique inverse sous la forme `\\`. Laissez `null` si vous n’avez pas de réponse : la question reçoit l’état **Manquante** et aucune note. Des guillemets vides comptent comme une réponse et sont notés comme faux.

Ne changez rien d’autre dans le fichier, ni l’ordre ni les questions. Une réponse peut atteindre 32 Kio.

> Le fichier qui se termine par `.private.json` contient les réponses attendues. Gardez-le à côté de la feuille, et ne le donnez jamais au modèle ni à une personne qui répond.

Les questions proviennent de ces deux fichiers, pas de ce qu’affiche le formulaire au moment de l’import. Si la feuille contient un programme à noter, cochez la case correspondante avant l’import. Voir [Exécution de code](#code-execution).

Messages possibles :

- **Feuille de réponses enregistrée. Gardez le fichier privé associé .private.json sur cet ordinateur et ne partagez que des prompts individuels.** La feuille est prête.
- **existe déjà. Choisissez un nouveau nom de fichier pour conserver l’original.** Rien n’a été écrit.
- **a une question, un prompt ou un essai qui ne correspond pas, ou une réponse de plus de 32 Kio.** Le début de la phrase nomme l’entrée à corriger.
- **JSON non valide ou type de champ inattendu**, suivi d’un numéro de ligne, signale une erreur de syntaxe, souvent un guillemet manquant ou un saut de ligne qui n’est pas écrit `\n`.
- **il lui faut le fichier**, suivi d’un nom qui se termine par `.private.json`, signifie que le second fichier n’est pas à côté de la feuille.
- **le fichier privé qui se trouve à côté ne vont pas ensemble** signifie que les deux fichiers proviennent de feuilles différentes. Utilisez les deux qui ont été enregistrés ensemble.
- **11 au lieu de 12** signifie qu’une entrée a été supprimée ou ajoutée.

Modelshot ne peut pas vérifier qui a donné les réponses. Pour répéter un tel instantané, choisissez **Retester** et préparez-y une feuille. Une planification ne le permet pas.

Dans le terminal, `modelshot prepare --out FILE` écrit la feuille, et `modelshot import FILE --model NAME` la lit.

## Vérifier et lancer

### Vérification des requêtes

Indique le nombre maximal de requêtes et de tokens avant une exécution. Aucune question n’est envoyée tant que vous n’avez pas lancé l’exécution.

**Vérifier l’instantané** ou **Vérifier la planification** ouvre cette page. Elle apparaît pour les fournisseurs dans le cloud et les serveurs locaux, et pour toute planification. Un instantané isolé d’une simulation démarre sans elle, de même qu’un [Import manuel](#manual-import). La mention **Aucune question n’a encore été envoyée** figure en haut. **Retour** ramène au formulaire avec toutes vos saisies.

Trois quantités figurent sous le modèle et son fournisseur. Pour **Rapide** :

- **12 requêtes au maximum** est le nombre de questions multiplié par le nombre d’essais. Chaque nouvelle tentative autorisée ajoute le même nombre, soit 24 avec 1 nouvelle tentative. La [Limite de requêtes](#max-requests) peut réduire ce nombre.
- **6 144 tokens de sortie au maximum** est ce nombre multiplié par la [limite de tokens de sortie](#output-token-cap). La plupart des réponses sont bien plus courtes.
- **tokens d’entrée** est une estimation de ce qui est envoyé, avec votre prompt système et toutes les nouvelles tentatives possibles. Elle compte un token pour chaque chiffre ou signe, un pour six lettres d’un mot et un pour deux lettres d’un code. Le nombre réel est souvent un peu plus bas. L’écart est plus grand pour du code et pour d’autres langues que l’anglais. Une limite de requêtes ne réduit pas ce nombre.

Une planification affiche le nombre d’exécutions, le total des requêtes de toutes les exécutions et les tokens de sortie d’une exécution. L’entrée estimée d’une exécution se trouve sous **Détails des requêtes et questions**. Une planification simulée affiche **0 requête**, car rien n’est envoyé.

Modelshot n’affiche aucun prix, car il ne connaît pas les tarifs des fournisseurs. Pour une estimation approximative du coût maximal, relevez les prix de l’entrée et de la sortie chez votre fournisseur. Multipliez chaque quantité de tokens par son prix et additionnez les deux résultats. Pour une planification, multipliez la somme par le nombre d’exécutions.

Autres parties de la page :

- **Destination** est l’adresse d’un serveur local.
- **Limites** contient la [Limite de requêtes](#max-requests) et, pour OpenRouter, [Arrêt après ce coût communiqué (USD)](#stop-after-reported-usd). Les deux sont modifiables ici.
- **Prompt système inclus** affiche votre instruction en entier. Cette ligne n’apparaît que si vous en avez saisi une.
- **Détails des requêtes et questions** affiche les paramètres et toutes les questions. Voir [Détails des requêtes](#request-details).

Le panneau à côté dépend du fournisseur :

- **Autoriser** apparaît pour les fournisseurs dans le cloud. Il demande votre clé et votre autorisation. Voir [Autoriser une exécution](#authorize-a-run).
- **Prêt** apparaît pour les serveurs locaux et les simulations. Il indique la destination des questions. Pour un serveur local, il indique aussi **Le serveur local n’indique aucun coût.** Modelshot ne peut pas voir si ce serveur transmet les questions à un service payant.
- **Exécution de code** apparaît si le benchmark contient des programmes. Voir [Exécution de code](#code-execution).

**Prendre l’instantané** lance l’exécution, et **Démarrer la planification** démarre une planification. Si un cadre rouge signale un problème, le panneau indique **Corrigez le problème signalé à côté de ce panneau pour continuer.** Corrigez la limite sur cette page, ou choisissez **Retour** et corrigez le formulaire.

Dans le terminal, ajoutez `--dry-run` à `modelshot snapshot`, `modelshot recheck` ou `modelshot watch`. La commande affiche ces informations et n’envoie rien.

### Limite de requêtes

Le nombre maximal de requêtes d’une exécution, nouvelles tentatives comprises. Ce n’est pas une limite de dépenses, car le coût de chaque requête varie.

Le champ se trouve sur la page de vérification, sous **Limites**. Laissez-le vide pour poser toutes les questions. Il affiche alors **Plan complet**.

Pour un premier contrôle, saisissez un petit nombre. Avec `2`, Modelshot envoie deux requêtes, qui montrent si la clé, le modèle et les paramètres fonctionnent. Les autres questions ont l’état **Limite atteinte**, et l’instantané reçoit l’étiquette **Partiel**.

Si le nombre est trop petit pour tout le plan, un cadre rouge indique ce qu’il couvre, par exemple **PARTIEL · Au plus 2/12 questions (Répétées : 2, Nouvelles : 0), 2/12 essais. Les nouvelles tentatives consomment des requêtes. Une limite de requêtes ne limite pas le coût.** Vous pouvez tout de même démarrer. Les questions répétées, qui reviennent à chaque nouveau test, sont posées en premier.

Chaque [nouvelle tentative](#retries) compte comme une requête : une exécution peut donc atteindre la limite même sans ce cadre. Dans une planification, le nombre vaut pour chaque exécution et non pour toutes les exécutions réunies.

Un nouveau test et une planification reprennent le nombre de l’instantané qu’ils répètent. Videz donc le champ après un premier contrôle. Un [profil de paramètres](#settings-profiles) peut aussi contenir ce nombre. Une modification sur la page de vérification retire votre autorisation.

Une saisie incorrecte affiche **La limite de requêtes doit être un nombre entier supérieur à 0.** ou **La limite de requêtes doit être d’au moins 1.**

| Par défaut | Valeurs autorisées | Enregistré par « Définir par défaut » | Enregistré dans l’instantané |
| --- | --- | --- | --- |
| Vide, le plan complet | Un nombre entier à partir de 1 | Non | Oui |

Dans le terminal, utilisez `modelshot snapshot --max-requests 20`.

### Arrêt après ce coût communiqué (USD)

Arrête l’exécution quand les coûts communiqués par OpenRouter atteignent ce montant en dollars américains. La dernière requête peut le dépasser : ce n’est pas une limite garantie.

Le champ se trouve sur la page de vérification, sous **Limites**. Il n’existe que pour **OpenRouter**, car aucun autre fournisseur ne communique le coût de chaque requête.

Modelshot additionne les coûts après chaque réponse. Avec `0.50`, il s’arrête avant la question suivante dès que 0,50 USD ou plus ont été communiqués. Les questions restantes ont l’état **Limite atteinte**.

L’exécution s’arrête aussi si un coût manque, ou si OpenRouter indique qu’un autre de vos comptes paie une partie. Modelshot n’estime jamais un montant manquant. Une requête qui a échoué n’a pas de coût : un seul échec met donc fin à l’exécution, et un montant plus élevé n’y change rien.

Un montant dans ce champ désactive les [nouvelles tentatives](#retries).

Dans une planification, le montant couvre toutes les exécutions réunies, et la page indique **Le seuil en USD s’applique à toute la planification.** Chaque exécution commence avec le solde laissé par les précédentes.

Un nouveau test reprend le montant de l’instantané qu’il répète. Si celui-ci provient d’une planification, il s’agit du solde avec lequel son exécution a commencé, qui peut être très faible. La page indique alors **Ce montant provient de la référence. Dans une planification, c’est le solde restant pour sa dernière exécution.** Vérifiez le montant avant de démarrer.

> Pour une limite ferme, fixez aussi une limite de dépenses dans votre compte chez le fournisseur.

Le séparateur décimal est le point ou la virgule, comme dans `0.05`. Un espace pour les milliers n’est pas accepté, comme dans `1 500`. Une saisie incorrecte affiche **Le seuil de dépenses doit être un montant en USD supérieur à 0, par exemple 0,05.** ou **Le seuil de dépenses doit être supérieur à zéro USD.** Une modification retire votre autorisation.

| Par défaut | Valeurs autorisées | Enregistré par « Définir par défaut » | Enregistré dans l’instantané |
| --- | --- | --- | --- |
| Vide, aucun arrêt | Plus de 0, avec 18 décimales au maximum | Non | Oui, sous le nom **Seuil de dépenses** |

Dans le terminal, utilisez `modelshot snapshot --stop-at 0.50`.

### Détails des requêtes

Énumère les paramètres des requêtes, les limites et toutes les questions de l’exécution.

Dépliez la ligne **Détails des requêtes et questions** de la page de vérification :

- **Entrée** est la taille estimée, en tokens, de tout ce qui peut être envoyé, avec votre prompt système et toutes les nouvelles tentatives possibles. L’estimation exclut le texte qu’un fournisseur ajoute autour de chaque question.
- **Limites** affiche le [délai d’attente](#timeout), les [nouvelles tentatives](#retries) et la limite de requêtes.
- **Seuil de dépenses** affiche le montant auquel l’exécution s’arrête, si vous en avez fixé un. Il est vérifié après chaque réponse.
- **Température**, **Top p** et **Effort de raisonnement** apparaissent si vous les avez définis.
- **Limite de sortie** est la [limite de tokens de sortie](#output-token-cap).
- **Outils** indique **Désactivés**. Le modèle ne peut ni chercher sur le web ni exécuter de programmes par l’intermédiaire de Modelshot.
- **Non définis** énumère les paramètres qui ne sont pas envoyés. Le fournisseur en décide, et peut changer son choix plus tard.

Pour changer un paramètre, choisissez **Retour**. Sur cette page, seules les valeurs sous **Limites** sont modifiables.

**Vérifier les questions** affiche chaque question en entier. Dans une planification, cette partie s’appelle **Détails du benchmark** et n’affiche que les questions connues avant l’exécution. Pour un benchmark intégré, ce sont les questions répétées, car chaque exécution tire les autres. Pour un benchmark personnel, ce sont toutes les variantes de ses questions. Voir [Questions d’une exécution](#questions-in-a-run).

Les mêmes paramètres sont enregistrés avec les réponses. Voir [Modèle et paramètres](#model-and-configuration).

Dans le terminal, `modelshot snapshot --dry-run --show-questions` les affiche.

### Autoriser une exécution

Votre autorisation d’envoyer les questions à un fournisseur dans le cloud et de payer les réponses. Elle est requise pour chaque exécution ou planification et n’est jamais enregistrée.

Le panneau **Autoriser** de la page de vérification demande deux choses :

1. Une clé sous **Clé API**. Si vous en avez déjà saisi ou enregistré une pour ce fournisseur, ou si elle est dans l’environnement, elle est utilisée. La ligne sous le champ indique de quelle clé il s’agit. Voir [Clé API](#api-key).
2. La case **J’autorise l’envoi de ces prompts et le paiement de cette exécution.** Pour une planification, son texte est **J’autorise l’envoi de prompts et le paiement de toutes les exécutions de cette planification.** Une seule autorisation couvre alors toutes ses exécutions.

Le bouton reste grisé tant qu’il manque l’un des deux. La ligne en dessous indique ce qui manque : **Il manque encore une clé API.**, **Il manque encore votre autorisation.** ou **Il manque encore une clé API et votre autorisation.**

La case se décoche quand vous changez une limite ou la clé, ou quand vous quittez la page. Cochez-la donc en dernier.

Une note précise ce qui est connu du coût :

- Pour Anthropic, OpenAI et Google Gemini, elle commence par **Dépenses exactes indisponibles.** Ils ne communiquent pas le coût de chaque requête : consultez la page de facturation de votre compte.
- OpenRouter communique un coût pour chaque requête. Certains coûts peuvent manquer, et des comptes liés dans d’autres entreprises peuvent facturer séparément.

> Modelshot ne peut pas garantir le coût d’une exécution. Fixez une limite de dépenses dans votre compte chez le fournisseur avant de démarrer.

Si une planification avec le même fournisseur est active, le panneau indique **Jusqu’à son arrêt, la planification en cours utilise sa propre copie de la clé avec laquelle elle a démarré.** Un changement de clé ici n’a pas d’effet sur elle.

Les serveurs locaux et les simulations n’exigent ni clé ni autorisation.

Dans le terminal, `modelshot snapshot --allow-remote` donne l’autorisation pour cette exécution uniquement. Avec `modelshot watch`, elle vaut pour toute la planification.

### Progression d’une exécution

Affiche la progression de l’exécution en cours. Si vous l’arrêtez, les réponses déjà reçues sont conservées.

La page affiche le fournisseur, le modèle, une case par réponse, **Réponse 5 sur 12** et le temps écoulé. Les questions sont envoyées une par une. La barre latérale et les raccourcis sont désactivés jusqu’à la fin de l’exécution, sauf **Guide** et F1, qui ouvrent ce guide à côté, ainsi que le bouton et le raccourci qui réduisent la barre latérale. Vous pouvez réduire la fenêtre.

**Arrêter après la requête** met fin à l’exécution. Une requête en cours peut encore aboutir, et sa réponse est enregistrée. Avec un fournisseur dans le cloud, elle peut entraîner des frais. Si Modelshot attend avant une nouvelle tentative, l’attente prend fin aussitôt et plus rien n’est envoyé. Les questions non posées reçoivent l’état **Annulée**, et le message **Exécution arrêtée. Les réponses reçues sont enregistrées dans cet instantané.** s’affiche. Si aucune n’est arrivée, le message est **Exécution arrêtée avant l’arrivée d’une réponse. Dans l’instantané, toutes les questions figurent sans réponse.**

Si vous fermez la fenêtre, Modelshot demande d’abord confirmation. **Fermer** arrête alors l’exécution comme ce bouton, met fin aussi à une planification active et ferme la fenêtre une fois les réponses enregistrées. Voir [Fermeture de Modelshot](#closing-modelshot).

Une exécution s’arrête aussi d’elle-même :

- après trois échecs identiques d’affilée, s’il s’agit de **Délai dépassé**, **Limite du fournisseur**, **Erreur réseau** ou **Erreur du fournisseur**. Chaque nouvelle tentative compte aussi. Dès qu’une réponse est arrivée, une question trop longue ne compte pas.
- quand le fournisseur refuse la clé, ou qu’une réponse la contient
- quand le fournisseur demande une pause de plus de 30 secondes, ou plus longue que votre délai d’attente
- à la limite fixée par [Limite de requêtes](#max-requests) ou [Arrêt après ce coût communiqué (USD)](#stop-after-reported-usd)

Dans tous les cas, l’instantané est enregistré, et l’état de chaque question sans réponse en indique la raison. Voir [État des réponses](#response-statuses).

À la fin de l’exécution, son résultat s’ouvre. Après un nouveau test, c’est la comparaison avec l’instantané précédent. Si aucune réponse n’est arrivée en entier, un message rouge indique **Aucune réponse n’a pu être notée.** avec la raison, par exemple **Le fournisseur n’a pas accepté la clé API (HTTP 401).** Il se termine par **Les données sont enregistrées dans Instantanés.** Si certaines réponses sont arrivées avant l’arrêt, il commence par la raison de l’arrêt, comme **L’exécution s’est arrêtée après des échecs précédents**, et indique le nombre de requêtes non envoyées. Voir [Échec des requêtes](#requests-fail).

Avec un fournisseur dans le cloud ou un serveur local, chaque réponse est aussitôt écrite dans un fichier. Après une coupure de courant, ou si l’instantané ne peut pas être enregistré à la fin, les réponses reçues jusque-là sont récupérables. Voir [Exécutions interrompues, fichiers endommagés ou en double](#interrupted-damaged-and-duplicate-files).

L’exécution d’une planification a lieu en arrière-plan. Voir [Planification active](#active-schedule).

Dans le terminal, chaque réponse affiche une ligne, et Ctrl et C arrête l’exécution après la requête en cours.

## Retester et planifier

### Retester

Repose les questions d’un instantané enregistré et compare les réponses.

1. Ouvrez un instantané et choisissez **Retester** en haut.
2. Vérifiez **Modèle à interroger**. En général, il n’y a rien à changer.
3. Choisissez **Vérifier l’instantané** et continuez comme pour un nouvel instantané. Un fournisseur dans le cloud exige de nouveau votre clé et votre autorisation. Une simulation démarre aussitôt avec **Prendre l’instantané**.
4. À la fin de l’exécution, la comparaison s’ouvre. Voir [Comparer deux instantanés](#compare-two-snapshots).

Les [questions répétées](#glossary) sont reposées mot pour mot. Les questions nouvelles ne figuraient pas dans l’instantané répété. Un benchmark à questions fixes les répète toutes.

Contenu de la page **Retester un instantané** :

- **Questions à répéter** nomme l’instantané, avec son heure et les étiquettes **Partiel** et **Simulé**.
- **Modèle à interroger** indique **Le même modèle que pour la référence.** ou **Ce n’est pas le modèle de la référence. Le résultat comparera deux modèles.** La référence est l’instantané que vous répétez. La ligne indique aussi si vous n’avez pas repris son prompt système.
- **Changer de modèle** permet de poser les mêmes questions à un autre modèle. Pour un fournisseur dans le cloud, le champ **Clé API** se trouve en dessous. Si vous choisissez un autre fournisseur, le nom du modèle, l’[adresse du serveur](#server-address) et le [prompt système](#system-prompt) de l’instantané précédent ne sont pas repris. Pour envoyer aussi le prompt à l’autre fournisseur, choisissez **L’envoyer ici aussi**.
- **Paramètres avancés** reprend les paramètres de l’instantané précédent, y compris son prompt système. Ne changez rien si vous voulez mesurer le modèle et non les paramètres. **Graine des questions nouvelles** détermine les questions nouvelles. Voir [Graine](#seed).

Les limites de l’instantané précédent sont reprises sur la [page de vérification](#review-requests), y compris une [Limite de requêtes](#max-requests) basse, fixée pour un premier contrôle. Le benchmark, les questions supplémentaires, la difficulté et le nombre d’essais ne sont pas modifiables, car les deux instantanés ne pourraient alors pas être comparés.

La référence change à la fin de l’exécution. L’instantané répété est alors épinglé comme [référence](#baseline), même si vous avez arrêté l’exécution avant la fin ou si aucune réponse n’est arrivée en entier. Un exemple ou un fichier d’un autre dossier ne prend cette place que jusqu’à la fermeture de Modelshot. Si vous quittez cette page avant l’exécution, avec **En prendre un nouveau** ou en ouvrant une autre page, votre référence précédente est rétablie. Votre propre formulaire de nouvel instantané reste tel que vous l’avez laissé.

Dans une comparaison, **Retester** répète l’instantané **Dernier**. Pour mesurer toujours par rapport à la même référence, ouvrez-la et retestez-la.

**Une simulation ne peut pas être comparée à une exécution réelle.** apparaît si vous mélangez les deux. L’exécution reste possible, mais sans comparaison.

Pour un instantané issu d’un [Import manuel](#manual-import), vous obtenez une nouvelle feuille de réponses au lieu d’une exécution. Les fichiers de la première version de Modelshot n’ont pas de bouton **Retester**.

Un seul nouveau test avec un score plus bas ne prouve pas que le modèle a changé. Voir [Points d’attention](#caveats).

Dans le terminal, `modelshot recheck SNAPSHOT` reteste un instantané. `latest` et `baseline` sont aussi des noms valides.

### Planification

Répète un instantané à une fréquence fixe, par exemple une fois par jour pendant une semaine. Modelshot doit rester ouvert tant que la planification est active.

Une planification sert à surveiller un modèle dont vous dépendez. Ouvrez **Planification** dans la barre latérale, ou appuyez sur Ctrl et 3.

Si aucune référence n’est épinglée, la page affiche **Instantané à retester**. Choisissez-en un dans la liste, qui contient vos 12 instantanés les plus récents. Il est alors épinglé comme [référence](#baseline). Pour un instantané plus ancien, épinglez-le d’abord sur la [Page Instantanés](#snapshots-page). **Choisir un fichier…** ouvre un instantané d’un autre dossier, qui reste la référence jusqu’à la fermeture de Modelshot. La même liste apparaît si l’instantané épinglé provient de la première version de Modelshot, car il ne peut pas être répété. Sans instantané enregistré, la page indique **Prenez d’abord un instantané**.

Remplissez ensuite **Planifier de nouveaux tests** de haut en bas :

- **Questions à répéter** affiche la référence. **En choisir un autre** rouvre la liste, et **Garder l’actuel** la ferme.
- **Modèle à interroger** et **Changer de modèle** fonctionnent comme pour un [nouveau test](#recheck).
- **Rythme** a trois options : [Fréquence](#interval), [Nombre d’exécutions](#number-of-runs) et [Première exécution](#first-run).
- **Paramètres avancés** contient les paramètres des requêtes, pour les fournisseurs dans le cloud et les serveurs locaux. Leurs valeurs initiales sont celles de la référence.
- **Détails du benchmark** affiche les questions pour une simulation ou un benchmark personnel. Dans les autres cas, cette partie se trouve sur la page de vérification.

Le panneau compte les questions et résume le plan, par exemple **7 exécutions, une par jour** et **Première exécution dans 1 jour, la dernière dans 7 jours.** Choisissez **Vérifier la planification**, contrôlez les quantités, puis choisissez **Démarrer la planification**. Pour un fournisseur dans le cloud, une seule autorisation et une seule clé couvrent toute la planification. La planification garde sa propre copie de la clé en mémoire jusqu’à son arrêt. Si vous ouvrez une autre page avant le démarrage, le modèle et les paramètres redeviennent ceux de la référence.

Chaque exécution pose les questions répétées et tire des questions nouvelles absentes de l’exécution précédente. Elle est enregistrée comme tout autre instantané. Votre référence ne change pas : vous pouvez lui comparer chaque exécution.

Une planification ne peut pas mélanger des réponses simulées et des réponses réelles. La page en indique alors la raison :

- **La référence est une simulation. Prenez d’abord un instantané avec OpenAI, puis planifiez de nouveaux tests.** Le nom est celui de votre fournisseur. **Prendre cet instantané** ouvre le formulaire correspondant, avec le modèle que vous avez choisi.
- **La référence contient de vraies réponses. Une simulation ne peut pas la répéter.** Choisissez un modèle réel, ou un autre instantané à répéter.

**Les imports manuels ne peuvent pas être planifiés. Choisissez un autre fournisseur.** apparaît pour un [Import manuel](#manual-import).

> Une planification ne survit pas à la fermeture de l’application. Modelshot n’installe aucun service en arrière-plan, ne démarre pas de lui-même et n’empêche pas l’ordinateur de se mettre en veille. Désactivez la mise en veille automatique si une exécution doit avoir lieu à l’heure.

Si une planification s’est terminée pendant que vous étiez sur une autre page, cette page en indique l’issue, jusqu’à ce que vous fermiez le message ou en démarriez une autre. Voir [Planification active](#active-schedule).

Pour répéter un instantané sans ouvrir l’application, la ligne de commande propose une commande équivalente. Voir [Commandes d’instantané et de nouveau test](#capture-and-repeat-commands).

Dans le terminal, `modelshot watch SNAPSHOT --every 6h` maintient la planification tant que la commande est en cours.

### Fréquence

Le temps entre le début d’une exécution planifiée et le début de la suivante. Une fréquence plus élevée envoie plus de requêtes.

L’option s’appelle **Fréquence**. Choisissez **1 heure**, **6 heures**, **1 jour** ou **1 semaine**, ou saisissez votre propre durée dans le champ à côté. Tapez un nombre entier et une lettre, sans espace :

- `s` pour les secondes
- `m` pour les minutes
- `h` pour les heures
- `d` pour les jours, ou la lettre j dans l’application
- `w` pour les semaines

Par exemple, `30m` signifie toutes les 30 minutes et `2d` tous les deux jours. `1.5h` n’est pas accepté, mais `90m` l’est.

Un jour est une bonne valeur de départ pour un modèle payant. Une exécution par heure envoie 24 fois plus de requêtes.

Si une exécution dure plus longtemps que l’intervalle choisi, les échéances manquées ne sont pas rattrapées. L’exécution suivante démarre à la prochaine échéance normale. Deux exécutions n’ont jamais lieu en même temps.

Pendant la veille de l’ordinateur, aucune exécution ne démarre. Si l’une d’elles était prévue à ce moment-là, elle démarre environ une demi-minute après le réveil. Les autres exécutions manquées ne sont pas rattrapées, et les suivantes gardent leur heure habituelle. Une exécution prévue pendant qu’une autre était en cours est ignorée, même si l’ordinateur s’est mis en veille entre-temps. La page [Planification](#active-schedule) indique l’heure de la prochaine exécution.

Une saisie incorrecte affiche **Saisissez une durée comprise entre 1 seconde et 365 jours, comme 30m, 6h ou 7j.** Le bouton reste grisé, et la ligne en dessous indique **Corrigez la fréquence pour continuer.**

| Par défaut | Valeurs autorisées | Enregistré par « Définir par défaut » | Enregistré dans l’instantané |
| --- | --- | --- | --- |
| `24h` | De 1 seconde à 365 jours | Non | Non |

Dans le terminal, utilisez `modelshot watch SNAPSHOT --every 6h`, avec `s`, `m`, `h`, `d` ou `w` après le nombre.

### Nombre d’exécutions

Le nombre d’instantanés pris par la planification avant sa fin. Il détermine le nombre maximal de requêtes qui peuvent être facturées.

L’option s’appelle **Exécutions**. La première exécution compte, même avec **Démarrer maintenant**. Le panneau représente chaque exécution par un point, jusqu’à 12, et les autres par un nombre comme **+18**.

Avec **Fréquence** sur **1 jour** et 7 exécutions, la planification dure une semaine. Avec **Rapide**, cela fait 7 fois 12, soit 84 requêtes au maximum sans nouvelles tentatives. La page de vérification affiche ce total avant le démarrage.

Toute planification a une fin. Pour continuer après la dernière exécution, démarrez-en une autre.

Quelques exécutions suffisent pour voir de combien le score varie alors que rien n’a changé. Sans cette mesure, vous ne pouvez pas juger une baisse ultérieure.

Après la dernière exécution s’affiche **La planification est terminée. Ses 7 exécutions sont enregistrées dans Instantanés.** Cela ne signifie pas que toutes les réponses ont une note. Cherchez l’étiquette **Partiel** dans la liste.

| Par défaut | Valeurs autorisées | Enregistré par « Définir par défaut » | Enregistré dans l’instantané |
| --- | --- | --- | --- |
| 7 | De 1 à 100 000 | Non | Non |

Dans le terminal, utilisez `modelshot watch SNAPSHOT --every 6h --runs 7`.

### Première exécution

Lance la première exécution immédiatement ou après un premier intervalle. Dans les deux cas, elle compte dans le nombre d’exécutions.

- Si **Démarrer maintenant** est coché, la première exécution commence dès que vous choisissez **Démarrer la planification**. Utilisez cette option si la référence est ancienne, ou pour voir aussitôt si la connexion fonctionne.
- Sinon, la première exécution commence une fois la durée écoulée. Avec **Fréquence** sur **1 jour**, c’est demain à la même heure. Choisissez cette option si vous venez de prendre la référence.

Le panneau montre l’effet. Avec 7 exécutions, une par jour, il indique **Première exécution maintenant, la dernière dans 6 jours.** ou **Première exécution dans 1 jour, la dernière dans 7 jours.**

Vous ne pouvez pas saisir d’heure. Pour une exécution tous les matins à neuf heures, démarrez la planification à neuf heures.

| Par défaut | Valeurs autorisées | Enregistré par « Définir par défaut » | Enregistré dans l’instantané |
| --- | --- | --- | --- |
| Désactivé | Activé ou désactivé | Non | Non |

Dans le terminal, `modelshot watch SNAPSHOT --every 6h --start-now` commence aussitôt.

### Planification active

Affiche l’heure de la prochaine exécution et le nombre d’exécutions démarrées. Le reste de l’application est utilisable pendant que la planification est active.

Tant qu’une planification est en place, la page **Planification** porte l’étiquette **Active** et affiche :

- **Prochaine exécution**, par exemple **dans 5 h 59 min**, ou **En cours** et **Réponse 4 sur 12** pendant une exécution
- une rangée de points pour les 12 premières exécutions, pleins pour celles qui ont démarré
- le décompte, par exemple **Exécutions démarrées : 2 sur 7, une toutes les 6 heures**
- **Modèle**, c’est-à-dire le fournisseur et le modèle
- **Comparée à**, l’instantané que répète l’exécution en cours ou la prochaine : d’abord la référence, puis l’exécution précédente
- **Clé API**, si la planification garde une copie de votre clé
- **Seuil de dépenses**, le montant restant, si vous avez fixé [Arrêt après ce coût communiqué (USD)](#stop-after-reported-usd)

Dans la barre latérale, la mention à côté de **Planification** indique l’état depuis toutes les pages. **Active** signifie que la planification attend sa prochaine exécution. Un nombre comme **3/12** signifie qu’une exécution est en cours et que 3 réponses sur 12 sont arrivées. **Arrêt** signifie que vous avez arrêté la planification et que sa dernière requête est encore en cours. Si la barre latérale est réduite à des icônes, un point remplace la mention.

Les résultats sont ajoutés à **Instantanés** sans changer la page affichée. Pour voir ce qui a changé, ouvrez-en un et choisissez **Comparer**. Il est alors comparé à votre référence.

**Arrêter la planification** y met fin à tout moment. Une exécution en cours se termine après la requête en cours, et ses réponses sont enregistrées dans **Instantanés**. Pour modifier une planification, arrêtez-la et démarrez-en une nouvelle. Une seule planification peut être active à la fois.

Vous pouvez prendre d’autres instantanés entre deux exécutions. Si l’un d’eux est encore en cours quand une exécution planifiée doit démarrer, celle-ci attend. Si vous en lancez un pendant une exécution planifiée, seul le message **Une exécution est déjà en cours.** s’affiche. L’échec ou l’arrêt de votre propre exécution ne met pas fin à la planification.

Si vous fermez Modelshot, la boîte de dialogue **Fermer Modelshot ?** indique ce qui prend fin, par exemple le nombre d’exécutions restantes. **Laisser ouvert** annule la fermeture, et **Fermer** met fin à la planification. Si une exécution est en cours, la fenêtre reste ouverte jusqu’à ce que les réponses reçues soient enregistrées, puis se ferme d’elle-même. Voir [Fermeture de Modelshot](#closing-modelshot). La fenêtre peut être réduite.

La planification prend aussi fin d’elle-même. Le message s’affiche sur la page **Planification**, et aussi sur la page où vous vous trouvez.

- **La planification est terminée. Ses 7 exécutions sont enregistrées dans Instantanés.** Toutes les exécutions ont eu lieu.
- **La planification s’est arrêtée.** Un problème est survenu. La suite du message l’indique.

| Suite du message « La planification s’est arrêtée » | Signification |
| --- | --- |
| **Les dépenses communiquées par le fournisseur ont atteint le seuil d’arrêt de la session.** | Le montant en dollars américains est épuisé. |
| **Le fournisseur n’a pas communiqué la totalité du coût de la dernière exécution : le seuil de dépenses ne peut donc pas fonctionner.** | Un coût manquait, ou un autre compte paie une partie. Consultez le coût dans votre compte avant de recommencer. |
| **La prise de l’instantané a échoué ou s’est arrêtée avant la fin. Vérifiez l’état des réponses et l’adresse du serveur avant de redémarrer.** | Aucune réponse n’est arrivée complète, certaines questions n’ont pas été envoyées, ou une réponse contenait votre clé API et a été supprimée. |
| **Aucune réponse n’a pu être notée.** | Toute l’exécution a échoué. La raison suit, par exemple une clé refusée. |

Après les deux derniers messages, ouvrez l’instantané le plus récent et lisez l’[état](#response-statuses) de ses réponses. Voir aussi [Échec des requêtes](#requests-fail). Des questions non posées à cause de la [Limite de requêtes](#max-requests) ne mettent pas fin à une planification.

Dans le terminal, une ligne indique l’heure de la prochaine exécution, et Ctrl et C met fin à la planification.

## Résultats

### Page des résultats

Affiche les scores d’un instantané ou la comparaison de deux instantanés, avec accès à chaque réponse.

Cette page s’ouvre quand une exécution que vous avez lancée se termine, ou quand vous ouvrez un [instantané](#glossary). Si elle indique **Aucun instantané n’est ouvert**, choisissez **Afficher les instantanés** et ouvrez-en un.

En haut de la page :

- Le nom du modèle, le fournisseur et l’heure. L’heure est en UTC et peut différer de votre horloge. Survolez le nom pour le voir en entier.
- **Simulé** signale des réponses écrites à l’avance. **Partiel** signale une exécution avec des réponses manquantes ou non notées. **Récupéré** signale une exécution reconstituée après une interruption et dont toutes les réponses ont une note. Voir [Étiquettes Simulé et Partiel](#simulated-and-partial-tags).
- **Retester** ouvre le formulaire pour reposer les mêmes questions. Voir [Retester](#recheck).
- **Partager** crée une image à publier. Voir [Partager une image](#share-an-image).
- **Exporter le rapport** enregistre le résultat dans un seul fichier. Voir [Exporter un rapport](#export-a-report).
- Le signet épingle cet instantané comme [référence](#baseline). Il n’a pas d’effet sur la référence elle-même. Pour la désépingler, utilisez la [Page Instantanés](#snapshots-page).
- **Cet instantané** et **Comparer** passent d’un instantané à deux, et inversement. Voir [Comparer deux instantanés](#compare-two-snapshots).

En dessous se trouvent trois onglets. En dehors d’un champ de saisie, les touches `1`, `2` et `3` passent de l’un à l’autre.

- **Synthèse** contient le constat principal, les scores et une carte de toutes les réponses.
- **Réponses** contient le détail des réponses. Le nombre à côté compte toutes les réponses ou, dans une comparaison, celles qui ont changé. Voir [Réponses](#answers).
- **Détails** contient les données et les paramètres enregistrés. Dans une comparaison, cet onglet s’appelle **Analyse** et contient les chiffres de chaque catégorie.

La première ligne de **Synthèse** est le constat, par exemple **3 réponses sur 12 n’ont pas tous les points** ou **Les 12 réponses ont obtenu tous les points**. Elle ne compte que les réponses qui ont une note. **Aucune réponse n’a encore de score** signifie que rien n’est noté. **2 réponses attendent votre jugement** signifie que des réponses rédigées demandent une [évaluation](#review-an-answer). Le bouton à côté de la ligne, comme **Voir les 3 réponses**, **Voir les 2 réponses non notées** ou **Juger 2 réponses**, ouvre celles à lire en premier.

En dessous figurent les deux scores, [Répétées](#replay-score) et [Nouvelles](#fresh-score), puis **Cette exécution** et la [carte des réponses](#answer-map).

**Cette exécution** indique le **Benchmark**, le nombre de **Questions** et les **Dépenses**. Les exécutions simulées indiquent **Aucune, simulation**. Seul OpenRouter communique le coût d’une requête. Avec tout autre fournisseur dans le cloud, la page indique **Dépenses exactes indisponibles**. Cela ne signifie pas que l’exécution était gratuite : consultez votre compte chez lui. Avec un serveur de cet ordinateur, elle indique **Le serveur local n’indique aucun coût**.

Dans une comparaison, [Test exact](#interpreting-score-changes) remplace **Cette exécution**, et la page ajoute [Points d’attention](#caveats). **Retester** et le signet s’appliquent alors au dernier instantané.

Un instantané de la première version de Modelshot n’a pas d’onglets. Ses réponses et ses **Données du fichier** figurent sur une seule page. Vous pouvez le lire et l’exporter, mais pas le retester.

Dans le terminal, `modelshot inspect SNAPSHOT` affiche un instantané et `modelshot compare BASELINE LATEST` en compare deux.

### Comparer deux instantanés

Compare deux instantanés du même benchmark. Le premier est la référence, à laquelle le dernier instantané est comparé.

Le moyen le plus sûr est le [nouveau test](#recheck). Il repose les questions répétées mot pour mot et ajoute des questions nouvelles. La comparaison s’ouvre à la fin de l’exécution. Si aucune réponse n’est arrivée en entier, seul le nouvel instantané s’affiche.

Pour comparer des instantanés existants :

1. Choisissez **Comparer** sur la [Page Instantanés](#snapshots-page), ou le bouton **Comparer** d’un résultat ouvert.
2. Sous **Référence**, ouvrez la liste et choisissez l’instantané le plus ancien. Il est aussi épinglé comme référence.
3. Sous **Dernier**, choisissez le plus récent.

Chaque liste commence par l’instantané le plus récent. Une ligne indique le modèle, le benchmark et l’heure, car seules deux exécutions des mêmes questions peuvent être comparées. Deux instantanés de la même seconde affichent aussi le début de leur ID. Un champ indique **Sélectionnez un instantané enregistré** tant que rien n’est choisi, et une liste vide indique **Aucun instantané enregistré pour l’instant.** Dès qu’une référence est épinglée, l’icône **Comparer à la référence** sur toute autre ligne de la page Instantanés ouvre aussitôt la comparaison.

Pour changer ensuite l’un des instantanés, choisissez le titre de la comparaison, marqué d’une petite flèche à côté du nom du modèle. Les deux listes s’ouvrent en dessous. Elles se ferment après votre choix, ou quand vous cliquez ailleurs.

Les boutons de dossier, **Choisir le fichier de la référence…** et **Choisir le fichier du dernier instantané…**, ouvrent un fichier d’un autre emplacement. S’il sert de référence, il ne reste épinglé que jusqu’à la fermeture de l’application.

La première ligne de la comparaison compte les questions répétées, par exemple **2 questions répétées sur 6 ont un score plus bas**. Si au moins une question a un score plus bas, cette ligne compte ces questions-là, même si d’autres ont un score plus haut. La ligne suivante donne le reste. Elle indique aussi combien de réponses sont exclues, parce qu’elles attendent votre [jugement](#review-an-answer), ont perdu leur note ou ont été notées autrement qu’avant. Le bouton ouvre les réponses qui ont changé. **Aucun score comparable pour les questions répétées** signifie qu’aucune question répétée n’a été notée de la même façon dans les deux instantanés. **Les mêmes réponses, notées à nouveau** signifie que l’un des deux instantanés est une copie renotée ou évaluée de l’autre. Le modèle n’a alors répondu qu’une fois, et un score différent ne dit rien sur lui.

Un cadre orange signale : **Les deux sélections désignent le même instantané.** ou **Notation partielle. Les scores et les écarts n’utilisent que ce qui est noté dans les deux exécutions. Les réponses manquantes peuvent les fausser.**

Vous pouvez comparer des modèles et des paramètres différents, mais les questions doivent être les mêmes et posées de la même façon. Sinon, la page indique **Ces instantanés ne peuvent pas être appariés, car ils n’ont pas posé les mêmes questions de la même façon.** Un tableau marque alors chaque élément par **Idem** ou **Différence** :

| Élément | Ce qui doit être identique |
| --- | --- |
| **Réponses** | Toutes simulées ou toutes réelles. |
| **Benchmark** | Taille, niveau, questions supplémentaires, fichier de benchmark et générateur. |
| **Graine des questions répétées** | Le nombre qui a déterminé les questions répétées. |
| **Essais** | Le nombre de fois où chaque question a été posée. |
| **Règles de notation** | La version des règles de notation. |

Le générateur est la partie de Modelshot qui écrit les questions intégrées. Deux textes sous **Benchmark** peuvent se ressembler et différer tout de même, par exemple par les questions supplémentaires.

Une différence dans des fichiers enregistrés ne peut pas être corrigée. Ouvrez l’un des deux et choisissez **Retester**. Voir [Instantanés non comparables](#two-snapshots-cannot-be-compared).

S’il n’y a pas de tableau, l’un des fichiers provient de la première version de Modelshot. Il ne peut pas être comparé à un fichier plus récent : prenez un nouvel instantané comme point de départ. Pour deux fichiers de la première version, **Exporter le rapport** les compare dans un fichier.

Dans le terminal, utilisez `modelshot compare BASELINE LATEST`, par exemple `modelshot compare baseline latest`.

### Score des questions répétées

Le score moyen des questions qui reviennent mot pour mot à chaque nouveau test. C’est le score à suivre dans le temps, car chaque réponse est appariée à une réponse précédente à la même question.

Calcul du score :

- Une réponse obtient une part de ses points. 3 points sur 4 donnent 75 %.
- Une question posée plusieurs fois obtient la moyenne de ses essais notés.
- Le score est la moyenne de toutes les questions qui ont une note. Toutes les questions ont le même poids.

Si une exécution est incomplète, le nombre de réponses notées vient avant le score : **4/6 notées** en grands caractères et, en dessous, en orange, **100,0 % sur les réponses notées**. La barre ne couvre alors que la part des réponses notées, et une ligne en tirets représente le reste. **Pas de score sans réponse notée** signifie qu’aucune moyenne ne peut être calculée. Voir [Réponses notées](#graded-coverage).

Une comparaison de deux exécutions complètes affiche aussi :

- l’écart en points de pourcentage, noté **pp**, avec un signe plus ou moins. De 100,0 % à 64,0 %, l’écart est de moins 36,0 pp.
- un signe : une flèche vers le bas pour une baisse, une flèche vers le haut pour une hausse, un signe égal sans écart
- le score précédent, par exemple **Avant : 100,0 %**, et une barre de 0 à 100 % avec un repère à ce score. La partie perdue est teintée de rouge, la partie gagnée de vert.

S’il manque des notes dans l’une des deux exécutions, c’est l’écart qui s’affiche en grands caractères. En dessous figurent le score avant et après, et le nombre de questions sur lequel ils reposent, par exemple **sur les 5 questions notées de la même façon dans les deux exécutions**. Si chaque question a été posée plusieurs fois, la ligne compte les essais. Toute réponse notée dans une seule des deux exécutions est exclue. Si le score de chaque exécution prise seule est différent, **Toutes les réponses notées :** l’indique. Pour la comparaison, fiez-vous aux deux premiers scores.

Une réponse notée par une autre méthode qu’avant, par exemple par une personne au lieu de la vérification automatique, est exclue de la même façon.

Le score d’un petit benchmark varie par grands paliers. Avec six questions répétées, une question perdue représente environ 17 points de pourcentage. Lisez [Interpréter les écarts de score](#interpreting-score-changes) avant de vous fier à une différence.

Dans le terminal, `modelshot inspect SNAPSHOT` et `modelshot compare BASELINE LATEST` l’affichent, toujours avec le nombre de réponses notées.

### Score des questions nouvelles

Le score moyen des questions générées ou sélectionnées de nouveau pour chaque exécution. Il montre si un résultat se confirme sur des questions absentes de l’instantané précédent.

Les questions nouvelles suivent les mêmes modèles de construction que les questions répétées, avec d’autres nombres et d’autres mots. Dans un benchmark issu d’un fichier, ce sont d’autres variantes de ses questions. Le score se calcule et s’affiche comme le [Score des questions répétées](#replay-score), y compris quand des réponses manquent.

Lisez les deux scores ensemble. Si les deux sont plus bas, la baisse ne se limite pas aux questions répétées. Si un seul est plus bas, la cause peut se trouver dans quelques questions particulières : lisez d’abord ces réponses.

Les questions nouvelles de deux exécutions sont normalement différentes : leurs réponses ne peuvent pas être appariées. La comparaison porte donc sur des ensembles de questions de même catégorie, de même compétence et de même niveau, et donne plus de poids aux plus grands. Elle exclut un ensemble sans réponse notée d’un côté, ou noté par des méthodes différentes. Si des ensembles sont exclus, la ligne indique **sur les compétences notées de la même façon dans les deux exécutions**. S’il n’en reste aucun, un tiret s’affiche avec **Aucune compétence n’est notée de la même façon dans les deux exécutions**.

Particularités :

- Il n’y a pas de test exact pour les questions nouvelles, et l’intervalle à 95 % est souvent absent. Il exige au moins 12 questions notées de chaque côté et deux dans chaque ensemble. **Rapide** n’en a jamais autant, et **Standard** uniquement avec un [niveau](#difficulty) fixe. Une [question supplémentaire](#extra-tasks) notée supprime l’intervalle dans toutes les tailles, car elle forme un ensemble à elle seule.
- Si les deux instantanés ont par hasard des questions nouvelles en commun, les valeurs décrivent les exécutions et rien de plus.
- Un benchmark à questions fixes n’a pas de questions nouvelles, et ce score est donc absent.

Sans questions supplémentaires, **Rapide** a 6 questions nouvelles, **Standard** 25 et **Approfondi** 50. Voir [Taille du benchmark](#benchmark-size).

Dans le terminal, il figure sous le score des questions répétées. `modelshot compare BASELINE LATEST --fresh` affiche aussi les réponses aux questions nouvelles.

### Réponses notées

La proportion des réponses prévues qui ont une note. Les réponses manquantes et non notées sont exclues du score : un score élevé avec peu de réponses notées peut être trompeur.

Texte à côté de chaque score :

| Texte | Signification |
| --- | --- |
| **25/25 notées** | Toutes les réponses prévues ont une note. |
| **4/6 notées** en grands caractères | Deux réponses sur six n’ont pas de note. Le score des quatre autres figure en dessous. |
| **6/6 notées dans chaque exécution** | Dans une comparaison : les deux exécutions sont complètes. |
| **6/6 notées avant, 4/6 après** | Dans une comparaison : il manque deux notes dans le dernier instantané. |

Les nombres comptent des réponses : une question avec trois essais compte trois fois. Un signe d’avertissement et un texte orange signifient qu’il manque au moins une note, et l’instantané porte l’étiquette **Partiel**.

Exemple : sur 12 réponses prévues, 8 sont justes et 4 ne sont jamais arrivées. Le score sur les réponses notées est de 100 %. Avec les 12 réponses, il aurait pu se situer n’importe où entre 67 % et 100 %.

Une réponse n’a pas de note pour l’une de ces trois raisons :

- Elle n’est pas arrivée, ou pas en entier. Voir [État des réponses](#response-statuses).
- C’est une réponse rédigée que personne n’a encore jugée. Voir [Évaluer une réponse](#review-an-answer).
- C’est un programme qui n’a pas été exécuté, ou qui a dépassé son délai. Voir [Exécution de code](#code-execution).

Les questions dont la réponse manque ne sont pas reposées. Corrigez la cause et prenez un nouvel instantané. Les instantanés partiels sont exclus de l’[historique des scores](#score-history).

Dans le terminal, chaque score est accompagné du nombre de réponses notées et prévues. `modelshot inspect SNAPSHOT --only ungraded --list` énumère les réponses sans note.

### Réponses justes au mauvais format

Le nombre de réponses au contenu juste qui n’ont perdu des points que pour leur format, par exemple un nombre en gras quand la question demande uniquement le nombre. Le score ne change pas.

Modelshot réexamine chaque réponse qui a perdu des points avec **Texte exact** ou **Champs JSON**. Il repère la réponse finale en gras, dans un bloc de code, après **The answer is** ou à la dernière ligne d’une explication, sans utiliser la réponse attendue. Il ne compare les deux qu’ensuite.

| Ligne sous le score | Signification |
| --- | --- |
| **Réponses justes au mauvais format : 3** | Dans trois cas, la réponse finale est celle qui était attendue. Dans la carte et dans la liste, ces réponses sont signalées par **Erreur de forme**. |
| **Réponses peu claires : 1** | Dans un cas, la réponse finale ne peut pas être établie avec certitude, comme dans **42 or 43**, **not 42**, **42 milliseconds** ou **I do not know**, ou bien la fin donne une autre valeur que le début. Elle n’est jamais comptée comme juste. Dans la liste, elle porte la mention **Peu claire**. |

Une ligne n’apparaît que s’il y a quelque chose à compter. Une [réponse courte](#grading) n’est pas réexaminée, car sa forme ne coûte aucun point.

Dans une comparaison, chaque ligne montre les nombres des deux exécutions. Si le score baisse alors que le premier nombre augmente, les points perdus peuvent venir du format et non du contenu. Lisez ces réponses avant de conclure.

Les réponses peu claires ne sont comptées que dans le benchmark intégré et avec **Champs JSON**. Là, toutes les autres réponses qui ont perdu des points donnent un autre résultat. Dans un benchmark provenant d’un fichier, Modelshot ne sait pas quel format a un texte exact, donc une réponse qui n’est pas comptée peut être fausse ou peu claire.

Dans le terminal, `modelshot inspect SNAPSHOT` affiche les deux nombres à côté des scores, par exemple **25/25 graded, 3 format-only misses, 1 unclear**, pour toute l’exécution et pour chaque catégorie. `--skills` les affiche pour chaque compétence, et `modelshot compare BASELINE LATEST` pour les deux exécutions.

### Interpréter les écarts de score

Donne un test exact et un intervalle à 95 % pour les questions répétées. Une valeur p faible montre que la répartition est peu probable par le seul fait du hasard, pas que le modèle a changé.

Un modèle peut répondre différemment à paramètres identiques. La section **Test exact**, à côté des scores d’une comparaison, ne porte que sur les questions répétées.

Le test exact est le test de McNemar. Il compte les réponses passées de tous les points à moins, ou l’inverse, et calcule p : la probabilité d’une répartition au moins aussi inégale, dans un sens ou dans l’autre, si les pertes et les gains étaient équiprobables. Pour neuf pertes et aucun gain, p vaut 0,0039, affiché **0,39 % des cas (p = 0,0039).** Pour deux pertes et aucun gain, p vaut 0,5. Le point sur l’échelle marque p.

| Verdict | Signification |
| --- | --- |
| **Peu probable si rien n’a changé** | p est de 5 % ou moins, à gauche de la ligne en tirets **Seuil de 5 %**. |
| **Non concluant** | Une variation aléatoire ne peut pas être exclue. |
| **Rien à comparer** | Aucune réponse n’est passée de tous les points à moins, ni l’inverse. |
| **Pas de test exact** | Les questions ont été posées plusieurs fois chacune, aucune n’a été notée de la même façon dans les deux exécutions, ou les deux instantanés contiennent les mêmes réponses. |

Les plus petites répartitions sous le seuil sont 6 contre 0, 8 contre 1 et 10 contre 2. Avec six questions répétées, les six doivent évoluer dans le même sens. Utilisez **Standard** ou **Approfondi** pour détecter des écarts plus petits.

L’**Intervalle exploratoire à 95 %** estime à quel point l’écart moyen dépend des questions choisies. C’est un intervalle bootstrap obtenu par 4 000 rééchantillonnages des questions comparées. S’il est entièrement au-dessous de zéro, presque tous les rééchantillonnages montrent une baisse. S’il comprend zéro, le sens est incertain. **Pas d’intervalle à 95 %** en donne la raison : moins de 12 questions comparées, ou des écarts trop peu variables.

**Peu probable si rien n’a changé** ne signifie pas :

- Que le modèle a été changé. Les paramètres, la charge du fournisseur et l’acheminement des requêtes peuvent aussi influer sur les réponses.
- Que p est la probabilité que rien n’ait changé.
- Que l’écart est important ou permanent.

**Non concluant** ne signifie pas que rien n’a changé. Le benchmark est peut-être trop petit pour détecter le changement.

Des questions du même type peuvent échouer ensemble : le test peut donc surestimer la solidité du constat. Si vous répétez les comparaisons, jusqu’à une sur 20 passe sous le seuil même si rien n’a changé.

Le test ignore les passages d’un score partiel à un autre, par exemple de 75 % à 50 %. L’intervalle en tient compte : les deux peuvent donc se contredire.

Dans le terminal, `modelshot compare BASELINE LATEST` affiche le même verdict avec p et les nombres sur lesquels il repose.

### Carte des réponses

Représente chaque réponse par un signe, par catégorie. Sélectionnez un signe pour ouvrir la réponse.

La carte s’appelle **Toutes les réponses**. Chaque ligne est une catégorie, et les colonnes sont **Répétées** et **Nouvelles**. Le score figure devant les signes ; dans une comparaison, ce sont le précédent et le nouveau. Un signe plein y indique une différence avec la référence.

| Signe | Aspect | Signification |
| --- | --- | --- |
| **Score plus bas** | Plein rouge, flèche vers le bas | Moins de points que dans la référence. |
| **Score plus haut** | Plein vert, flèche vers le haut | Plus de points que dans la référence. |
| **A perdu sa note** | Plein orange, tiret | Notée dans la référence, non notée maintenant. |
| **Nouvellement notée** | Plein gris, plus | Non notée dans la référence, notée maintenant. |
| **Notée autrement** | Plein gris, deux flèches | Notée dans les deux exécutions, mais avec une autre méthode, par exemple par une règle avant et par une personne maintenant. Les deux scores ne sont pas comparés. |
| **Tous les points** | Vert pâle, coche | Aucun point perdu. |
| **Points perdus** | Rouge pâle, croix | Au moins un point perdu. |
| **Erreur de forme** | Contour rouge, lignes de texte | Contenu juste, format non respecté. Elle perd tout de même des points. |
| **Non notée** | Contour orange en tirets, tiret | Pas de score. Elle ne compte pas comme fausse. Une réponse rédigée qui attend votre [jugement](#review-an-answer) a le même aspect, même si la référence avait une note. |
| **Score inchangé** | Gris, signe égal | Figure à côté d’un score, jamais dans la carte. |

Avec beaucoup de réponses, les signes rapetissent et perdent leurs icônes. Un triangle vers le bas indique alors un score plus bas, un triangle vers le haut un score plus haut, un cercle plein une note perdue, un anneau une réponse nouvellement notée et un losange une réponse notée avec une autre méthode. Un carré pâle a tous les points, et un carré pâle avec un contour a perdu des points. Un contour avec une ligne à l’intérieur est une erreur de forme, et un contour en tirets une réponse non notée.

La légende au-dessus de la carte explique les signes présents et les compte, par exemple **2 avec un score plus bas** ou **2 notes perdues**. Une erreur de forme y est indiquée par **au contenu juste, format non respecté**, et une autre méthode de notation par **notée autrement**.

Survolez un signe pour lire l’ID de la question, la compétence et le score. Choisissez-le pour lire la réponse. Au clavier, appuyez sur Tab jusqu’à ce qu’un signe de la carte soit entouré, déplacez-vous avec les flèches et appuyez sur Entrée.

Dans une comparaison :

- Une réponse à une question répétée dont le score n’a pas changé a un signe pâle ou en contour, qui indique ce score.
- La colonne des questions nouvelles ne montre que la **dernière exécution**. Ses signes s’ouvrent sous **Cet instantané**, car ils n’ont pas de réponse précédente.
- La carte compte des réponses, alors que la première ligne de la page compte des questions. Les nombres diffèrent quand des questions ont plusieurs essais, ou quand une réponse a été notée par une autre méthode qu’avant.

Dans le terminal, `modelshot inspect SNAPSHOT --list` affiche une ligne par réponse.

### Points d’attention

Énumère les réserves qui s’appliquent à la comparaison en cours. Un score plus bas peut avoir plusieurs causes et ne montre pas que le modèle a changé.

La liste figure à côté de la carte des réponses, ou en dessous dans une fenêtre étroite. Elle contient les conditions trouvées dans ces deux fichiers, comme des données simulées, des réponses exclues ou des questions nouvelles présentes dans les deux exécutions. [Limites d’une comparaison](#limits-of-a-comparison) explique chaque ligne.

Une réserve s’applique toujours : **Une seule comparaison ne suffit pas à établir un changement durable d’un modèle. Retestez encore pour voir s’il se confirme.**

Si des paramètres diffèrent, la liste contient une ligne comme **2 paramètres diffèrent entre les deux exécutions.** Choisissez **Voir les paramètres** pour les ouvrir dans l’onglet **Analyse**, sous **Paramètres différents**.

Pour examiner un score plus bas :

1. Vérifiez le nombre de [réponses notées](#graded-coverage). Des réponses manquantes peuvent changer un score.
2. Vérifiez les paramètres différents. Une limite de sortie plus basse peut tronquer des réponses.
3. Lisez les réponses qui ont changé. Une erreur de forme n’est pas la même chose qu’une réponse fausse.
4. Consultez le [test exact](#interpreting-score-changes).
5. Vérifiez si le score [Nouvelles](#fresh-score) a évolué dans le même sens.
6. Retestez à un autre moment.

Rapportez l’observation, pas une cause. « Neuf questions répétées sur 25 ont un score plus bas à cette date avec ces paramètres » est étayé par les fichiers. « Le modèle est devenu moins bon » ne l’est pas.

Dans le terminal, `modelshot compare BASELINE LATEST` affiche les mêmes avertissements.

### Réponses

Affiche la liste des réponses à côté de la réponse sélectionnée. Les filtres, la recherche et les flèches du clavier permettent de passer de l’une à l’autre.

Les filtres se trouvent sous le champ de recherche, chacun avec son nombre de réponses :

| Filtre | Contenu |
| --- | --- |
| **Ont changé** | Dans une comparaison uniquement : un autre score, une note gagnée ou perdue, ou une autre méthode de notation. |
| **Points perdus** | Les réponses qui ont perdu au moins un point. |
| **Non notées** | Les réponses sans score. |
| **Toutes** | Toutes les réponses. |

**Points perdus** et **Non notées** n’apparaissent que s’il existe de telles réponses. La liste s’ouvre avec le premier filtre non vide de ce tableau. Un autre choix est conservé jusqu’à l’ouverture d’un autre instantané.

Une comparaison n’énumère que les réponses aux questions répétées, car les questions nouvelles diffèrent d’une exécution à l’autre. Pour lire les réponses aux questions nouvelles, choisissez **Cet instantané**.

**Rechercher une réponse** porte sur les ID des questions, les catégories et les compétences, pas sur le texte des réponses. Dans un benchmark personnel, la recherche trouve aussi les premiers mots d’une question, qui lui servent de nom dans la liste. Votre saisie est conservée jusqu’à ce que vous l’effaciez, ouvriez un autre instantané ou choisissiez une réponse dans **Synthèse**. S’il manque une réponse dans la liste, vérifiez d’abord ce champ. Si rien ne correspond, la liste indique **Aucune réponse trouvée** et propose **Effacer la recherche**. Si seul le filtre masque les résultats, elle indique **Aucune réponse trouvée avec ce filtre** et propose **Rechercher dans toutes les réponses**.

Chaque ligne affiche le signe, la compétence, le score ou **Pas de note**, et l’ID de la question. Si les questions ont été posées plusieurs fois, l’ID est suivi de l’essai, comme **essai 2**, ou **2/3** dans une liste étroite. Une mention signale les particularités : l’ancien score, comme **avant : 100,0 %**, **N’est plus notée**, **Nouvellement notée**, **Notée autrement**, **Erreur de forme**, **Peu claire**, **À juger**, **Non notée** ou un [état de réponse](#response-statuses). **À juger** signale une réponse rédigée qui attend votre [évaluation](#review-an-answer).

Pour parcourir la liste :

- Appuyez sur la flèche bas ou sur J pour la réponse suivante, et sur la flèche haut ou sur K pour la précédente. Pendant la saisie dans le champ de recherche, seules les flèches ont cet effet.
- Ou utilisez les deux boutons fléchés au-dessus du détail, **Réponse suivante** et **Réponse précédente**. **3 sur 12**, à côté, indique la position dans la liste.

Faites glisser la ligne entre la liste et le détail pour élargir l’un des deux. Modelshot retient la largeur. Un double clic sur la ligne rétablit la largeur d’origine. Au clavier, appuyez sur Tab jusqu’à ce que la ligne soit marquée, puis sur la flèche gauche ou droite.

Dans le terminal, `modelshot inspect SNAPSHOT --list` énumère les réponses, et `--only below` ou `--only ungraded` restreignent la liste. `modelshot compare BASELINE LATEST --only changed` affiche celles qui ont changé.

### Détail d’une réponse

Affiche la question, la réponse attendue, la réponse du modèle et la raison de chaque point perdu.

Les premières lignes indiquent la compétence, la catégorie, l’ID de la question et, s’il y en a plusieurs, l’essai. En dessous :

- **Question** est le texte envoyé au modèle.
- **Réponse attendue** est la bonne réponse connue. Le modèle ne l’a jamais reçue. Un texte gris en dessous l’explique.
- **Réponse du modèle** est le texte renvoyé, exactement tel qu’il a été enregistré. Les marques de mise en forme utilisées par le modèle pour du gras, des titres ou du code sont affichées telles quelles. Une longue ligne continue sur la suivante si la fenêtre est trop étroite. **Texte vide** signifie que la réponse ne contenait aucun caractère.
- **Pourquoi ce score** énumère chaque règle avec ses points, comme **1/1 Texte exact**. Pour un point perdu, la valeur attendue et la valeur trouvée sont indiquées.

Vous pouvez sélectionner n’importe quelle partie de ces textes, et un bouton les copie en entier. Un texte de plus de 24 lignes ou d’environ 3 200 caractères est abrégé jusqu’à ce que vous choisissiez **Afficher les 40 lignes** ou **Afficher tout le texte**. **Afficher moins** le replie.

À côté de **Pourquoi ce score** figure l’origine de la note : **Vérification automatique**, **Évaluation humaine** ou **Juge IA**. Voir [Notation](#grading).

Dans une comparaison, **Avant** et **Après** figurent côte à côte avec leurs scores, ou l’un sous l’autre si la place manque. Les lignes qui diffèrent sont surlignées et marquées d’une barre à gauche, et les mots qui diffèrent sont surlignés plus fortement. Ce surlignage n’a pas d’effet sur le score. Si rien ne diffère, le message est **Les deux réponses sont identiques, caractère par caractère.** Une différence invisible a son propre message : **Les mots sont identiques. Seuls des sauts de ligne diffèrent, par exemple à la fin.**

Si rien n’a été renvoyé, **Pas de réponse** et l’[état](#response-statuses) s’affichent. Une réponse tronquée ou non confirmée est affichée, mais **Pas de score** indique qu’elle est exclue. Pour une réponse complète, **Pas de score** donne l’une de ces raisons :

| Message | Signification |
| --- | --- |
| **En attente du jugement d’une personne ou d’une IA, selon la grille d’évaluation.** | Une réponse rédigée demande une [évaluation](#review-an-answer). |
| **Ce programme a été enregistré sans être exécuté, car l’exécution de code n’était pas autorisée pour cet instantané.** | La case d’[exécution de code](#code-execution) n’était pas cochée. |
| **Le bac à sable n’était pas disponible ou a échoué : ce programme n’a donc pas de score. Les diagnostics en indiquent la raison.** | L’environnement isolé pour les programmes, qui exige Docker, n’était pas prêt ou a échoué. Voir [Exécution de code](#code-execution). |
| **Délai du bac à sable dépassé. Pas de score d’exactitude.** | Le programme a pris trop de temps. |

Certaines parties sont repliées. Choisissez une ligne pour la déplier :

- **28 autres critères avec des points perdus** et **3 critères avec tous les points** abrègent une longue liste de règles.
- **Métadonnées de la réponse** contient l’état, le nom du modèle, la version et le numéro de requête renvoyés, le temps en millisecondes, les tokens, les tentatives précédentes qui ont échoué et tout coût communiqué. **inconnu** signifie que le fournisseur n’a pas donné l’information.
- **Tests et diagnostics** contient les cas de test d’un programme. Au-dessus figure le cas d’échec le plus simple, sous le nom **Plus petit échec observé, compté dans le score** ou **Plus petit échec observé, diagnostic**. Les cas de diagnostic sont des tests supplémentaires qui ne changent jamais le score.
- **Original et historique des évaluations** contient toutes les notes précédentes.
- **Réponses inutilisables du juge (note inchangée)** contient les réponses d’un [juge IA](#ai-judge) qui n’ont pas pu être utilisées.

Une réponse complète qui attend une note a le bouton **Juger cette réponse**. Sous **Cet instantané**, une réponse déjà notée a le bouton **Évaluer la réponse**. Voir [Évaluer une réponse](#review-an-answer).

Dans le terminal, `modelshot inspect SNAPSHOT --task ID` affiche ce détail. `--text` affiche la question et les réponses telles qu’elles ont été écrites, et `--field answer` un seul de ces textes.

### État des réponses

Le résultat de chaque requête et la raison pour laquelle une réponse peut ne pas avoir de note. Les requêtes qui ont échoué ne sont jamais notées comme des réponses fausses.

| État | Situation | Solution |
| --- | --- | --- |
| **Complète** | La réponse est arrivée en entier. | Aucune action. Si elle n’a pas de note, voir [Détail d’une réponse](#evidence-for-one-answer). |
| **Manquante** | La feuille de réponses ne contenait pas cette réponse. | Remplissez-la et importez-la de nouveau. Voir [Import manuel](#manual-import). |
| **Délai dépassé** | La réponse a pris trop de temps. | Augmentez [Délai d’attente](#timeout). |
| **Limite du fournisseur** | Vous avez envoyé plus de requêtes que le fournisseur n’en autorise. | Attendez, ou augmentez [Réessais](#retries). |
| **Erreur réseau** | La requête a échoué en chemin. | Vérifiez le réseau ou votre serveur local. |
| **Erreur du fournisseur** | Le fournisseur a renvoyé une erreur. | Lisez son code, comme `HTTP 500`, dans **Métadonnées de la réponse**. |
| **Refus de répondre** | Le fournisseur a signalé un refus ou un filtre. | Lisez le texte, s’il y en a un. |
| **Tronquée** | La réponse a été tronquée à la limite de sortie, ou à la taille que le modèle peut traiter. | Augmentez [Limite de sortie](#output-token-cap). Si la réponse compte moins de tokens que cette limite, le modèle a besoin d’un contexte plus long. |
| **Limite atteinte** | Non envoyée. L’exécution a atteint une limite que vous avez fixée. | Augmentez [Limite de requêtes](#max-requests) ou la [limite en USD](#stop-after-reported-usd). |
| **Annulée** | L’exécution a été arrêtée avant cette question. | Laissez la prochaine exécution se terminer. |
| **Interrompue** | L’exécution a pris fin avant l’enregistrement de la réponse. | Relancez l’exécution. |
| **Non envoyée** | L’exécution s’est arrêtée après des échecs précédents. | Cherchez la cause dans les réponses précédentes qui ont échoué. |
| **Supprimée** | La réponse contenait votre clé API et n’a pas été conservée. | Vérifiez le serveur et le prompt système. Envisagez de créer une nouvelle clé. |
| **Non confirmée** | Un serveur local n’a pas indiqué que la réponse était complète. | Lisez le texte. Il est conservé, mais pas noté. |
| **Réponse non valide** | La réponse ne contenait aucun texte utilisable ou dépassait 32 Kio, soit environ 32 000 caractères. Ou un fournisseur dans le cloud l’a terminée d’une façon inconnue de Modelshot. | Lisez le texte, s’il y en a un. Vérifiez l’[adresse](#server-address) d’un serveur local. |

Une limite en USD arrête aussi l’exécution après une requête dont le coût n’a pas été communiqué, ou a été facturé à un compte lié. Augmenter la limite n’y change alors rien. Le message affiché à la fin de l’exécution indique lequel des deux cas s’applique. Un compte lié est une clé personnelle que vous avez enregistrée sur le site d’OpenRouter.

Le détail d’une réponse, **Métadonnées de la réponse** et [Données du fichier](#record) utilisent un nom plus long pour quatre d’entre eux : **Non envoyée, limite de requêtes ou seuil de dépenses atteint**, **Non envoyée après des échecs précédents**, **Réponse bloquée et supprimée, car elle répétait une clé** et **Motif de fin inconnu (réponse complète non confirmée)**.

L’exécution s’arrête après une clé refusée, une réponse supprimée ou trois échecs identiques d’affilée. Seuls **Délai dépassé**, **Limite du fournisseur**, **Erreur réseau** et **Erreur du fournisseur** comptent comme de tels échecs. Après **Réponse non valide**, **Tronquée** ou **Refus de répondre**, elle continue avec la question suivante. Dès qu’une réponse est arrivée, elle continue aussi après une question qui ne tient pas dans le contexte du modèle, ou pour laquelle l’ordinateur manque de mémoire. Elle s’arrête aussi quand le fournisseur demande une attente de plus de 30 secondes, ou plus longue que votre délai d’attente. Les questions restantes ont alors l’état **Non envoyée**, même si la cause était une limite de débit.

> Une requête qui a échoué peut tout de même avoir été facturée. Cela vaut surtout pour **Délai dépassé** et **Interrompue**.

L’état d’une réponse dans un fichier enregistré n’est pas modifiable. Corrigez la cause, puis retestez ou prenez un nouvel instantané. [Échec des requêtes](#requests-fail) détaille les causes.

Dans le terminal, `modelshot inspect SNAPSHOT --only ungraded` affiche l’état de chaque réponse sans note et la raison donnée par le fournisseur.

### Notation

Des règles fixes notent la plupart des réponses : la même réponse obtient toujours le même score. Les réponses rédigées sont notées par une personne ou par un modèle juge.

Chaque question a l’une de ces règles :

| Règle | Points | Condition |
| --- | --- | --- |
| **Texte exact** | 1 | Les mêmes caractères que la réponse attendue. Un espace ou un mot de trop fait perdre le point. |
| **Champs JSON** | 1 pour la forme, 1 par champ | Exactement les champs demandés, chacun avec la bonne valeur. |
| **Réponse courte** | 1 | La réponse finale du modèle est juste, comme dans « The answer is: 42 ». Sans mots de ce genre, la réponse doit être seule sur la première ou la dernière ligne, ou dans une phrase qui répète la question. Les majuscules et le format d’un nombre ne comptent pas. L’unité que nomme la question peut manquer, et une option compte par sa lettre ou par son texte. |
| **Réponse rédigée** | 1 par critère | Une personne ou un juge IA indique que le critère est rempli. |
| **Programme Rust** | 31 | Le programme s’exécute, et chacun des 30 cas de test est juste. |

Un exemple de réponse JSON est `{"total": 7}`. Certains benchmarks de la marketplace utilisent **Réponse courte**, également disponible pour [vos propres questions](#grading-method). Un programme Rust qui ne se compile pas, ou qui s’arrête sur une erreur, n’obtient aucun point. Un programme qui n’a pas été exécuté n’a pas de note.

**Réponse courte (BBEH v1)** est la première version de cette règle. L’[Exemple public](#public-example) et les versions précédentes des benchmarks partagés la conservent, pour que leurs scores restent comparables. Elle lit ce qui suit `The answer is` ou `The final answer is`, avec ou sans deux-points et écrit exactement ainsi, ou bien une première ligne qui contient uniquement la réponse. Avec elle, `Answer: 42` et `**The answer is:** 42` n’obtiennent aucun point, et `1,000` est différent de `1000`.

**Pas de score** à la place des points signifie qu’il n’y avait rien à noter, ou que personne n’a encore jugé la réponse. Elle est exclue de la moyenne. Voir [Réponses notées](#graded-coverage).

Dans le benchmark intégré, les questions sur JSON et sur le règlement fictif utilisent **Champs JSON**, et les autres **Texte exact**. Les [questions supplémentaires](#extra-tasks) ajoutent un correctif de code avec des champs JSON, une réponse rédigée et un programme Rust. Le score d’une réponse est son nombre de points divisé par le nombre de points possibles.

Une réponse peut avoir un contenu juste et perdre tout de même des points pour sa forme, par exemple un nombre correct entre des marques de code. Ces points restent perdus, car la question demandait ce format. Pour **Texte exact** et **Champs JSON**, une ligne sous **Pourquoi ce score** distingue les deux, comme **Contenu juste · Format non respecté**, et donne la raison :

- **juste** ou **différent** après **Contenu** indique si le fond était correct.
- Après **Format**, le texte indique si la forme était respectée.
- **peu clair** signifie que la réponse ne donne pas un seul résultat final.
- **non vérifié** signifie que cette vérification n’a pas pu trancher.

**Lue comme** cite la réponse finale qui a été trouvée, si le texte contient autre chose. Si le contenu est juste, la réponse est signalée par **Erreur de forme** et [comptée à côté du score](#right-answers-in-the-wrong-format).

Une [évaluation](#review-an-answer) remplace la note automatique. La note d’origine reste dans le fichier.

Dans le terminal, `modelshot inspect SNAPSHOT --task ID` affiche chaque règle et ses points.

### Évaluer une réponse

Enregistre votre propre jugement sur une réponse. Utile pour les réponses rédigées, qui n’ont pas de score automatique, ou pour remplacer une note automatique.

1. Ouvrez l’instantané, choisissez **Cet instantané**, puis **Réponses**, et sélectionnez la réponse. Dans une comparaison, vous pouvez aussi juger une réponse qui attend une note. L’enregistrement quitte alors la comparaison et ouvre le nouvel instantané.
2. Choisissez **Juger cette réponse** si elle attend une note, ou **Évaluer la réponse** si elle en a déjà une. Seules les réponses à l’état **Complète** ont ce bouton. Dans une fenêtre large, le formulaire affiche à côté la réponse du modèle, la question et la réponse attendue.
3. Saisissez votre nom ou vos initiales sous **Évaluation faite par**.
4. Pour chaque critère, choisissez **Non rempli** ou **Rempli**. Rien n’est sélectionné au départ.
5. Indiquez votre raison dans le champ en dessous, par exemple la phrase qui a été décisive. Elle est obligatoire, comme l’indique le champ : **Justification (obligatoire)**.
6. Choisissez **Enregistrer l’évaluation**.

Une question à réponse rédigée a ses propres critères, qui valent un point chacun. Toute autre question n’en a qu’un : **La réponse fait-elle tout ce que la question demande, format compris ?** Votre verdict donne alors tous les points ou aucun.

L’enregistrement crée un nouvel instantané et l’ouvre, avec le message **Évaluation enregistrée dans un nouvel instantané. Le précédent reste tel quel.** La note d’origine reste avec la réponse, sous **Original et historique des évaluations**. La liste garde son filtre et sa recherche. Sous **Non notées**, elle passe à la réponse suivante en attente, ce qui permet de juger les réponses à la suite. Chaque évaluation crée un instantané de plus, et le plus récent contient toutes vos évaluations.

Votre saisie ne peut pas être perdue par accident. Échap ne ferme le formulaire que tant qu’il est vide. Ensuite, il reste ouvert et indique **Enregistrez cette évaluation, ou choisissez « Annuler » pour la supprimer.** **Annuler** le ferme et supprime votre saisie. Si vous fermez Modelshot, une confirmation est d’abord demandée.

> Votre nom et vos raisons sont enregistrés dans l’instantané et figurent dans les rapports complets.

S’il manque quelque chose, un message l’indique : **Indiquez qui a fait l’évaluation (256 octets au maximum).**, **Indiquez si la réponse remplit le critère 1.** ou **Justifiez votre choix pour le critère 1 (2 048 octets au maximum).** Un octet correspond à peu près à un caractère. Un nom ou une justification qui ressemble à une clé API est refusé, car il serait enregistré dans l’instantané.

Une comparaison n’apparie que des réponses notées par la même méthode. Si vous évaluez une réponse dans un instantané, évaluez la même réponse dans l’autre. Les instantanés qui contiennent une évaluation sont exclus de l’[historique des scores](#score-history).

Dans le terminal, `modelshot review SNAPSHOT` énumère les réponses qui attendent votre jugement, et `modelshot review SNAPSHOT --task ID` en affiche une et indique comment la noter.

### Données du fichier

Métadonnées de l’instantané : modèle, date, nombre de requêtes et coût connu.

| Ligne | Signification |
| --- | --- |
| **Fournisseur** | Le service ou le programme interrogé. |
| **Pris le** | Le moment où l’instantané a été pris, en UTC. Après une évaluation ou une nouvelle notation, c’est l’heure de cette étape. |
| **Réponses** | Le nombre de réponses dans chaque [état](#response-statuses). |
| **Plan** | Les questions par groupe et par niveau, et les réponses prévues. |
| **Dépenses** | Le coût, dans la mesure où il a été communiqué. |
| **Facturation** | Ce que ce fournisseur communique et ne communique pas. |
| **Type** | L’origine de l’instantané. |
| **Intégrité** | Indique si le contenu correspond à sa somme de contrôle. |
| **Fichier** | L’emplacement du fichier. |

**Plan** donne le nombre de questions. Dans **6 répétées (2/2/2)**, les trois nombres sont les questions des niveaux 1, 2 et 3. **aucune question nouvelle · benchmark fixe** signifie que le benchmark n’a pas de questions nouvelles.

**Dépenses** indique **Dépenses exactes indisponibles** si un fournisseur dans le cloud n’a rien communiqué, et **Le serveur local n’indique aucun coût** pour un serveur de cet ordinateur. Seul OpenRouter communique le coût d’une requête, par exemple **Coût communiqué par OpenRouter pour 2 réponses : 0,0024 USD**. Le montant peut être une somme partielle. **total indisponible** signifie que le coût de certains essais n’a pas été communiqué, ou qu’un compte lié peut facturer séparément. Pour une exécution simulée, la ligne indique **Aucune. Les réponses simulées ne sont jamais facturées.**

**Type** prend l’une de ces valeurs :

- **Première exécution** : un premier instantané, qui n’en répète aucun autre.
- **Nouveau test** : la répétition d’un instantané précédent.
- **Évaluation** : au moins une réponse a été jugée, par une personne ou par un juge IA.
- **Nouvelle notation** : les réponses enregistrées ont été renotées.
- **Échec du jugement** : un juge IA n’a pas donné de verdict utilisable.
- **Récupération** : enregistré à partir d’une exécution interrompue.
- **Démonstration** : écrit par la première version de Modelshot.

**SHA-256 vérifié** signifie que le contenu correspond à la somme de contrôle enregistrée avec lui : le fichier n’a pas été endommagé ni modifié par accident. Cela ne prouve ni qui a écrit le fichier, ni que les réponses sont réelles. Une personne qui modifie un fichier volontairement peut calculer une nouvelle somme de contrôle.

L’onglet **Synthèse** affiche un résumé de ces données sous **Cette exécution**, avec le nom du **Benchmark** et le nombre de **Questions**. Sous la liste, **Renoter hors ligne** vérifie de nouveau les scores. Voir [Renoter hors ligne](#regrade-offline).

Dans le terminal, `modelshot inspect SNAPSHOT` commence par ces données. `modelshot verify SNAPSHOT` vérifie le contenu et les notes automatiques.

### Renoter hors ligne

Note de nouveau les réponses enregistrées et compare le résultat aux scores enregistrés. Aucune requête n’est envoyée.

Le bouton se trouve dans **Détails**, sous [Données du fichier](#record). Le message attendu est **La nouvelle notation hors ligne a confirmé tous les scores enregistrés. Aucun changement à enregistrer.** Il signifie que chaque score automatique découle de la réponse enregistrée et des règles.

Un nouvel instantané n’est enregistré que si un score change. Cela ne devrait pas arriver, car Modelshot fait la même vérification à chaque ouverture d’un fichier et refuse un fichier qui contient d’autres scores.

Une nouvelle notation ne fait rien de ce qui suit :

- interroger de nouveau le modèle
- exécuter de nouveau un programme enregistré. Elle utilise la sortie enregistrée.
- modifier une [évaluation](#review-an-answer) ou interroger un [juge IA](#ai-judge)

Pour noter une réponse qui n’a pas de note, voir [État des réponses](#response-statuses) et [Évaluer une réponse](#review-an-answer). Une nouvelle notation ne peut pas la fournir.

La commande `modelshot regrade` fait la même chose. Elle enregistre un nouveau fichier si une note a changé, ou toujours avec `--out`. Voir [Commandes de notation et d’évaluation](#grading-and-review-commands).

Dans le terminal, utilisez `modelshot regrade SNAPSHOT`.

### Juge IA

Un second modèle qui note les réponses rédigées. L’application affiche ses verdicts et leur coût, mais un juge ne peut être lancé que depuis la ligne de commande.

La section n’apparaît dans **Détails** que si un juge a été utilisé. Elle contient ces lignes :

- **Juge** est le fournisseur du juge. Le nom du modèle figure avec la réponse, sous **Original et historique des évaluations**.
- **Réponses** compte ses réponses, et indique combien sont arrivées **sans jugement utilisable**.
- **Dépenses** est le coût communiqué, sous la forme **Coût communiqué** suivie du montant. **(partiel)** signifie qu’une partie est inconnue. **Dépenses exactes du juge indisponibles** signifie que rien n’a été communiqué.
- **Facturation** indique ce que ce fournisseur communique et ne communique pas.

Ce montant est distinct des dépenses du modèle que vous testez. Un instantané jugé contient aussi les coûts de juge de l’instantané dont il est issu : n’additionnez pas les montants des deux.

La commande soumet une seule réponse rédigée au juge :

```sh
modelshot judge FILE --task replay-007 \
    --provider ollama --model NAME
```

`FILE` est l’instantané, et `replay-007` est l’ID de la question dans la liste [Réponses](#answers). Le juge reçoit la question, la réponse attendue, les critères et la réponse. Un fournisseur dans le cloud exige aussi `--allow-remote`. Le résultat est un nouvel instantané. Voir [Commandes de notation et d’évaluation](#grading-and-review-commands).

> Un juge chez un fournisseur dans le cloud reçoit votre question et sa réponse attendue, et le fournisseur peut vous facturer chaque requête.

Le verdict est l’opinion d’un autre modèle. Il peut être faux, et des mots de la réponse peuvent l’induire en erreur. Lisez vous-même une partie de ses justifications. Elles figurent sous **Pourquoi ce score**, avec la mention **Juge IA**.

Si la réponse du juge n’est pas utilisable, l’ancienne note est conservée et la commande se termine par une erreur. La réponse du juge est tout de même enregistrée avec celle du modèle, sous **Réponses inutilisables du juge (note inchangée)**.

Dans le terminal, `modelshot judge SNAPSHOT --task ID --provider PROVIDER --model MODEL` interroge un juge. Seul le terminal le permet.

### Scores par compétence

Le score de chaque compétence dans un instantané. Il montre si les points perdus se concentrent dans une seule compétence.

Cette section fait partie de l’onglet **Détails**. Une comparaison affiche à sa place [Écarts par catégorie](#changes-by-task-group).

| Colonne | Signification |
| --- | --- |
| **Compétence** | La catégorie et la compétence, comme Raisonnement / Contraintes d’ordre. |
| **Groupe** | **Répétées** ou **Nouvelles**. |
| **Score** | La moyenne des questions notées. Un tiret signifie qu’il n’y en a pas. |
| **Notées** | Les réponses notées et prévues. En orange s’il en manque. |
| **Étendue par question** | Uniquement avec plusieurs essais : l’écart entre les scores d’une même question. |

Le nombre peut être suivi de **1 erreur de forme** ou de **1 peu claire**. Voir [Réponses justes au mauvais format](#right-answers-in-the-wrong-format).

Pour l’étendue, Modelshot soustrait le score le plus bas du plus haut pour chaque question et fait la moyenne de ces différences. À 0,0 %, chaque question posée plusieurs fois a obtenu le même score à chaque essai. Une étendue élevée signifie qu’une réponse isolée de ce modèle en dit peu. Un tiret signifie qu’aucune question n’a deux réponses notées.

Avec **Rapide**, chaque ligne ne contient qu’une question. Un score bas ou parfait y représente une réponse, pas une compétence. La note **Des scores extrêmes peuvent limiter la sensibilité.** sous le tableau signifie qu’un score de 100 % ne peut pas montrer d’amélioration, et un score de 0 % pas de baisse.

Deux notes peuvent apparaître sous une compétence qui a au moins 12 questions dans un même groupe, toutes notées :

- **Plafond possible · tous les scores au maximum** : les questions sont peut-être trop faciles pour montrer une amélioration.
- **Plancher possible · tous les scores à zéro** : les questions sont peut-être trop difficiles pour montrer une baisse.

Le benchmark intégré a moins de questions par compétence : ces notes n’apparaissent donc qu’avec un benchmark issu d’un fichier. Des questions plus difficiles ou plus faciles dans ce fichier peuvent alors en montrer davantage. Les exécutions simulées ne les affichent jamais.

Dans le terminal, `modelshot inspect SNAPSHOT --skills` affiche ce tableau.

### Modèle et paramètres

Les paramètres demandés, ainsi que le modèle et la version communiqués par le fournisseur. Cette section permet de trouver les différences de configuration entre deux exécutions.

Cette partie de l’onglet **Détails** contient deux groupes.

**Configuration demandée** contient vos choix :

| Ligne | Signification |
| --- | --- |
| **Modèle** | L’[identifiant du modèle](#model-identifier) que vous avez saisi. |
| **Élément testé** | Ce qui a été testé : **API**, **Modèle local**, **Simulation**, **Application grand public**, **Agent** ou **Inconnu**. |
| **Adresse du serveur** | L’[adresse](#server-address) d’un serveur local, si vous en avez défini une. |
| **Limites** | [Délai d’attente](#timeout), [nouvelles tentatives](#retries) et [limite de requêtes](#max-requests). |
| **Seuil de dépenses** | Le [coût communiqué en USD](#stop-after-reported-usd) après lequel l’exécution s’arrête, si vous l’avez défini. |
| **Température**, **Top p**, **Effort de raisonnement** | Les paramètres que vous avez choisis. |
| **Limite de sortie**, **Prompt système** | La réponse la plus longue autorisée, et votre texte placé avant chaque question. |
| **Outils** | Indique si le modèle pouvait utiliser d’autres programmes. Modelshot lui-même ne le permet jamais. |
| **Non définis** | Les paramètres que vous avez laissés vides, et dont le fournisseur a donc décidé. |
| **Essais**, **Graines** | Le nombre de fois où chaque question a été posée, et les nombres qui ont déterminé les questions. |

Un benchmark issu d’un fichier ajoute **Benchmark** et, si le fichier les contient, **Auteur**, **Licence**, **Source**, **Sélection** et **SHA-256**. Les quatre premiers sont des déclarations de son auteur. **SHA-256** est une somme de contrôle du contenu du fichier, que Modelshot vérifie.

**Données renvoyées** contient ce que le fournisseur a indiqué et ce que Modelshot a mesuré :

| Ligne | Signification |
| --- | --- |
| **Modèle**, **Version**, **Hôte** | Le modèle qui a répondu, sa version et le service qui l’a exécuté, selon les termes du fournisseur. |
| **Empreinte** | Un code que certains fournisseurs envoient pour leur configuration du moment. |
| **Empreinte locale** | La somme de contrôle d’un fichier de modèle dans Ollama. |
| **Quantification** | La compression du fichier du modèle, par exemple `Q4_K_M`. Seul Ollama la communique. |
| **Temps de réponse** | Le temps par réponse, en millisecondes. |
| **Réessais utilisés** | Les requêtes qui ont dû être renvoyées. |
| **Tokens d’entrée**, **Tokens de sortie**, **Tokens de raisonnement** | Les morceaux de texte comptés par le fournisseur, et le nombre de réponses concernées. |
| **Non communiqués** | Toutes les autres valeurs, que personne n’a indiquées. Cela ne signifie ni zéro ni désactivé. |

Si les réponses proviennent de plusieurs versions ou de plusieurs hôtes, leurs lignes se répètent.

Dans **Temps de réponse**, la moitié des réponses a pris au plus la **médiane**, et 95 sur 100 ont pris au plus **p95**. Ce temps comprend les nouvelles tentatives et les pauses entre elles.

Ces paramètres ont leur propre section : [Température](#temperature), [Top p](#top-p), [Limite de sortie](#output-token-cap), [Effort de raisonnement](#reasoning-effort), [Prompt système](#system-prompt) et [Graine](#seed).

Dans une comparaison, l’onglet **Analyse** énumère les différences sous **Paramètres différents**. Voir [Limites d’une comparaison](#limits-of-a-comparison).

Un fournisseur peut garder le nom d’un modèle et changer ce qui se trouve derrière. Un nom, une version ou une empreinte identiques ne prouvent pas que le même modèle a répondu.

Dans le terminal, `modelshot inspect SNAPSHOT` indique ce qui a été demandé et ce que le fournisseur a communiqué.

### Écarts par catégorie

Les scores de chaque catégorie avant et après, avec tous les écarts sur une même échelle. Cette section montre quelles catégories expliquent une différence.

C’est la partie principale de l’onglet **Analyse** dans une comparaison. **Répétées, toutes** et **Nouvelles, toutes** portent sur tout le benchmark, et leurs catégories figurent en dessous.

| Colonne | Signification |
| --- | --- |
| **Avant**, **Après** | Les deux scores. Les petits nombres sont les réponses notées et prévues, en orange s’il en manque. |
| **Écart** | La différence en points de pourcentage. |
| Le graphique | Un point à la valeur de l’écart. Une barre représente l’intervalle à 95 %. Dans une fenêtre très étroite, le graphique est absent. |
| **Test exact** | p pour les questions répétées. Pour une catégorie, **Holm** figure aussi en dessous. |

**Avant** et **Après** ne tiennent compte que de ce qui a été noté par la même méthode dans les deux exécutions. Ils peuvent donc différer des scores affichés pour chaque instantané seul. Un tiret signifie qu’aucune question de la catégorie n’a été notée de la même façon dans les deux.

Un point est rouge pour une baisse, vert pour une hausse et gris en l’absence d’écart. Un point creux n’a pas d’intervalle. Les raisons habituelles sont trop peu de questions, des réponses qui ne diffèrent guère, ou des questions nouvelles présentes dans les deux exécutions. Survolez une ligne pour en lire la raison.

Le test exact et l’intervalle sont expliqués dans [Interpréter les écarts de score](#interpreting-score-changes). En statistique, ce test s’appelle test exact de McNemar. Il compte les réponses passées de tous les points à moins, ou l’inverse. Un tiret signifie qu’il n’y a pas de test. C’est le cas pour toutes les questions nouvelles, pour les questions posées plusieurs fois et pour deux instantanés qui contiennent les mêmes réponses.

Avec plusieurs catégories, l’une d’elles peut passer sous le seuil de 5 % par hasard. **Holm** est la valeur de p après une correction de cet effet, qui porte le nom de son auteur. Elle n’est jamais inférieure à p. Pour une catégorie, lisez **Holm**. Pour **Répétées, toutes**, lisez p.

Exemple tiré d’une exécution simulée avec **Standard** : **Répétées, toutes** a baissé de 36,0 pp avec p = 0,0039. La programmation a perdu ses cinq questions, ce qui donne p = 0,0625 et Holm 0,3125. La baisse globale serait donc rare par le seul fait du hasard, mais cinq questions ne suffisent pas pour conclure sur la programmation seule.

Décidez de ce que vous cherchez avant de regarder les résultats. Retenir le plus grand écart parmi de nombreuses lignes en surestime la portée statistique.

Dans le terminal, `modelshot compare BASELINE LATEST --skills` affiche les scores de chaque compétence dans les deux instantanés.

### Limites d’une comparaison

Énumère les conditions, dans les deux fichiers, qui peuvent fausser la comparaison. Vérifiez chacune d’elles avant d’interpréter une différence.

Cette section se trouve dans l’onglet **Analyse** sous **Interprétation**, à côté du tableau ou, si la fenêtre n’est pas large, en dessous. Elle indique d’abord combien de réponses ont été appariées, par exemple **Essais appariés des questions répétées : 25/25.**, et pourquoi un intervalle manque. Les raisons habituelles sont trop peu de questions, ou des réponses qui ne varient guère. Une [taille](#benchmark-size) supérieure, comme **Approfondi**, peut fournir assez de questions. Elle ne suffit pas si des [questions supplémentaires](#extra-tasks) sont notées, car chacune forme à elle seule un ensemble parmi les questions nouvelles.

Ensuite, **Limites de cette comparaison** indique ce qui s’applique :

| Avertissement | Signification |
| --- | --- |
| **SIMULÉ** | Réponses écrites à l’avance. Les scores ne mesurent aucun modèle réel. |
| **PARTIEL** | Des réponses avaient une note avant et n’en ont plus. |
| **Exclusion de** | Le nombre de réponses qui n’ont pas pu être comparées. |
| **Comparé à lui-même** | Vous avez choisi deux fois le même instantané. |
| **Filiation inversée** | La référence et le dernier instantané sont dans l’ordre inverse. Échangez-les. |
| **La seconde exécution n’est pas issue directement** | Le dernier instantané n’est pas un nouveau test de cette référence précise. Les questions correspondent tout de même. |
| **Des évaluations ont été enregistrées** | Une personne ou un juge a évalué une réponse dans l’un des fichiers. Examinez ces réponses. |
| **Les deux instantanés contiennent les mêmes réponses** | L’un est une copie renotée ou évaluée de l’autre. Le modèle n’a répondu qu’une fois : il n’y a donc ni test ni intervalle. |
| **Le juge IA ou ses réglages ne sont pas les mêmes** | Un autre juge, ou le même avec d’autres réglages, peut noter autrement la même réponse. |
| **Les deux exécutions n’ont pas été évaluées par la même personne** | Deux personnes peuvent noter différemment la même réponse. Les noms sous **Évaluation faite par** diffèrent. |
| **Les prompts des questions nouvelles se recoupent** | Des questions nouvelles étaient présentes dans les deux exécutions : leur score n’a donc pas d’intervalle. |
| **Le nombre d’opérations des questions nouvelles diffère** | La composition des questions nouvelles a changé. Voir [Opérations des questions nouvelles](#fresh-operations). |
| **Les ensembles de questions nouvelles notés avec plusieurs méthodes** | Des ensembles notés de différentes façons ont été exclus. |
| **L’écart entre le score des questions répétées et celui des questions nouvelles s’est creusé** | La différence entre les deux scores a augmenté de 5 points de pourcentage ou plus. |

La dernière ligne emploie le mot contamination : le modèle a déjà vu les questions, par exemple pendant son entraînement. Un écart qui se creuse ne suffit pas à le montrer.

Si des ensembles ont été exclus, vous pouvez comparer selon une seule méthode de notation avec `modelshot compare` et son option `--method`. L’application ne propose pas ce choix.

Une autre ligne compte les scores plus bas pour lesquels seule la forme était incorrecte, par exemple **Essais au score plus bas parmi les questions répétées : 3/9 ont le bon contenu, mais ne respectent pas le format. Les scores stricts ne changent pas.** Voir [Réponses justes au mauvais format](#right-answers-in-the-wrong-format).

**Paramètres différents** énumère chaque paramètre avec sa valeur dans les deux exécutions, par exemple une température qui n’était pas définie et qui est maintenant de 0,2. Un paramètre différent peut expliquer un score différent. La liste n’omet que [Arrêt après ce coût communiqué (USD)](#stop-after-reported-usd), affiché sous **Seuil de dépenses** dans chaque instantané s’il a été défini. Un prompt système, une version de l’application ou un nom de modèle renvoyé différents sont seulement mentionnés, sans les valeurs. Si le fournisseur ne communique rien, Modelshot ne peut pas voir un changement de son côté.

**Opérations des questions nouvelles par niveau de difficulté** termine la liste. Voir [Opérations des questions nouvelles](#fresh-operations).

Une liste vide ne garantit pas une comparaison fiable. Les fichiers ne montrent pas tout ce qui peut différer, par exemple la charge du service.

Dans le terminal, `modelshot compare BASELINE LATEST --details` les affiche.

### Opérations des questions nouvelles

Compte les questions nouvelles de chaque type dans les deux exécutions. Une composition différente peut changer le score des questions nouvelles sans changement du modèle.

Une opération est une variété d’un même type de question. Les questions sur les entiers, par exemple, demandent une équation, une médiane ou un nombre de paires. La liste se trouve à la fin de l’onglet **Analyse**, sous **Opérations des questions nouvelles par niveau de difficulté**, et se présente ainsi :

- **Calcul avec des entiers N1 / médiane · de 1 à 1**

Cela signifie : niveau 1, une question de ce type dans la référence et une dans le dernier instantané. **N1** à **N3** sont les [niveaux](#difficulty).

Interprétation :

- Des nombres égaux sont normaux. Un nouveau test prévoit les mêmes variétés et n’en change que les nombres et les mots.
- Des nombres différents sont possibles dans des instantanés d’une version plus ancienne de Modelshot. La ligne **Le nombre d’opérations des questions nouvelles diffère au sein des niveaux de difficulté** figure alors aussi parmi les [limites](#limits-of-a-comparison). Dans ce cas, fiez-vous plutôt au score des questions répétées.

Des nombres égaux ne prouvent pas que les deux séries étaient de même difficulté. La liste ne porte que sur les questions intégrées qui ont des variétés. Elle est absente pour un benchmark issu d’un fichier.

Dans le terminal, `modelshot compare BASELINE LATEST --details` affiche aussi ces nombres.

### Exporter un rapport

Enregistre un instantané ou une comparaison dans un fichier HTML autonome. Vous choisissez la quantité de texte privé qu’il contient.

1. Ouvrez le résultat et choisissez **Exporter le rapport**. Le bouton est absent quand deux instantanés ne peuvent pas être comparés.
2. Choisissez **Détail complet** ou **Données agrégées uniquement**.
3. Ouvrez **Instantanés sélectionnés** pour vérifier ce que contiendra le fichier.
4. Choisissez **Exporter l’instantané en HTML…** ou **Exporter la comparaison en HTML…**, puis un dossier et un nom. Les deux sont préremplis : vous pouvez aussi enregistrer directement.

Le dossier est `exports` dans votre [dossier de données](#data-folder). Le nom est l’heure de l’export en UTC, par exemple `modelshot-2026-12-22T14-05-09.123Z.html`. Chaque rapport a ainsi son propre nom, et les noms se trient par ordre chronologique. Vous pouvez en saisir un autre. `.html` est ajouté si vous l’omettez.

Une confirmation commence par **Rapport enregistré dans** et nomme le fichier. Un fichier existant n’est jamais remplacé. Saisissez alors un autre nom.

| Choix | Contenu du fichier |
| --- | --- |
| **Détail complet** | Questions, réponses attendues, réponses du modèle, paramètres, coût et évaluations. |
| **Données agrégées uniquement** | Scores, part de réponses notées, nombre de réponses par état et, pour une comparaison, réserves et changements entre les exécutions. |

**Détail complet** est sélectionné par défaut.

> Un rapport complet contient des prompts privés, des réponses, des paramètres et les justifications des évaluations. Lisez vous-même le fichier avant de l’envoyer à qui que ce soit.

**Données agrégées uniquement** omet le modèle, le coût et tous les textes. Pour un réglage modifié, le rapport donne le nom et non les valeurs, par exemple **Changed between the runs: the model, the system prompt.** Pour un benchmark issu d’un fichier, le rapport ne donne que les totaux, sans les noms des catégories. Les scores restent, et une personne qui connaît le benchmark peut encore reconnaître l’exécution.

**Inclure l’historique** est proposé avec **Détail complet** et décoché au départ. Cette case ajoute les scores et les dates des instantanés complets précédents avec le même benchmark, le même modèle et les mêmes paramètres, mais pas leurs réponses. Le rapport en tire un graphique. La case est grisée avec **Aucun historique à ajouter pour l’instant.** s’il existe moins de deux instantanés de ce type. Les instantanés évalués, renotés, récupérés et partiels n’ont pas d’historique.

Le rapport, en anglais, est une seule page avec **Overview**, **Metrics** et **Evidence**, et un bouton **Print report** pour l’imprimer. Sous **Evidence**, vous pouvez rechercher et filtrer les réponses. **Données agrégées uniquement** n’a pas cette partie. Le rapport ne charge rien depuis Internet, mais il a besoin de JavaScript, la partie programme d’une page web. Sans JavaScript, par exemple dans certains aperçus, il affiche une ligne qui demande de l’activer, et des titres sans résultats. Enregistrez le fichier et ouvrez-le dans un navigateur.

Un rapport est destiné à la lecture. Modelshot ne peut ni l’ouvrir ni le retester : conservez aussi l’instantané. Pour un fichier JSON, utilisez la commande `modelshot export`. Voir [Commandes d’export et d’historique](#export-and-history-commands).

Dans le terminal, `modelshot export SNAPSHOT` écrit le rapport, et `--redact` n’y laisse que les totaux.

### Partager une image

Crée une image d’un résultat à publier. Elle montre les scores et la façon dont ils ont été mesurés, jamais les questions ni les réponses. Rien n’est mis en ligne.

1. Ouvrez un instantané ou une comparaison et choisissez **Partager**. L’aperçu est l’image exacte.
2. Choisissez **Clair** ou **Sombre**. L’image reprend d’abord le thème de votre fenêtre.
3. Choisissez **Copier l’image** et collez-la dans votre publication, ou choisissez **Enregistrer l’image…** pour obtenir un fichier PNG.

**Partager** est absent quand deux instantanés ne peuvent pas être comparés, et pour les fichiers de la première version. Au moins une réponse doit avoir une note. Un instantané et sa copie renotée ou évaluée ne forment pas une comparaison à partager, car le modèle n’a répondu qu’une fois. Pour une comparaison, ouvrez d’abord **Comparer**. **Cet instantané** ne partage que l’instantané ouvert.

> Sous Linux, collez l’image avant de fermer Modelshot. La plupart des systèmes l’oublient à la fermeture de la fenêtre.

Sur des sites comme Reddit, une publication avec image part d’un fichier : enregistrez l’image, puis envoyez-la sur le site. Faites de même partout où une image collée n’est pas acceptée. Si le système n’a pas de presse-papiers pour les images, un message l’indique, et **Enregistrer l’image…** fonctionne tout de même. Le nom du fichier est l’heure en UTC, et un fichier existant n’est jamais remplacé.

**Copier le texte** copie le même résultat sous forme de texte. Ajoutez-le aussi à la publication ou à un commentaire, car certaines personnes ne peuvent pas voir les images.

| Partie de l’image | Contenu |
| --- | --- |
| Phrase du haut | Le nombre de réponses qui ont tous les points et, en dessous, combien d’autres étaient [justes au mauvais format](#right-answers-in-the-wrong-format) ou n’ont pas de note. Pour une comparaison, le résultat du test : **No clear difference** (pas de différence nette) si le [test exact](#interpreting-score-changes) n’en trouve pas, **Same score** (même score) si aucune question n’a gagné ni perdu de points, et **not tested** (non testé) si chaque question a été posée plusieurs fois. |
| Score | La moyenne, avec le nombre de réponses notées. Pour un seul instantané qui contient des réponses non notées, c’est un intervalle, comme 64 à 100 %, car ces réponses pourraient être justes ou fausses. Une comparaison ne compte que les réponses notées de la même façon dans les deux exécutions et en indique le nombre, comme **16 of 25 questions graded alike in both runs** (16 questions sur 25). |
| Échelle | L’écart et son intervalle à 95 %, pour une comparaison d’au moins 12 questions dont les écarts varient. |
| Carrés | Un par réponse, avec les signes de la [carte des réponses](#answer-map). Une comparaison ne montre que les questions répétées, et un carré en tirets est une réponse exclue parce que les deux exécutions ne l’ont pas notée de la même façon. |
| Lignes du bas | Le benchmark, le nombre de questions pour un seul instantané, les essais, la notation par une règle, un juge IA ou une personne, le fournisseur, les paramètres du modèle, la version du modèle communiquée par le serveur, la version de Modelshot, la date et l’heure en UTC. Pour une comparaison, aussi les réponses justes au mauvais format de chaque exécution, comptées à part pour les questions répétées et les nouvelles, les scores des questions nouvelles et ce qui a changé par ailleurs entre les exécutions, comme le prompt système ou le juge IA. |

Le nombre de questions et l’intervalle ne peuvent pas être masqués, car une image est souvent vue sans la publication. Les réponses simulées portent toujours la mention **SIMULATED, NO REAL MODEL** (simulation, aucun modèle réel). Après une évaluation ou une nouvelle notation, la date et l’heure sont celles des nouvelles notes, précédées de **graded** (noté).

**Reported model version** (version du modèle communiquée) distingue deux modèles qui portent le même nom. Pour Ollama, c’est le début de l’empreinte, que `ollama list` affiche comme ID, et la quantification. Pour les autres serveurs, c’est le nom reçu avec les réponses. La ligne est absente si le serveur ne communique aucune version ou s’il ne fait que répéter le nom demandé. Dans une comparaison, **not recorded** (non enregistrée) remplace la version qui manque.

L’image ne contient jamais les éléments suivants : questions, réponses, texte d’un prompt système, adresses de serveur, dossiers, graines, coûts, nom d’une personne ayant évalué une réponse ou d’un juge IA. Si un modèle est désigné par son fichier, seul le nom du fichier est affiché. Les caractères absents de la police de l’image, comme les caractères chinois ou japonais, sont remplacés par **…**, et un nom de modèle qui n’en contient pas d’autres devient **Model name not displayable**. L’image est en anglais dans toutes les langues de Modelshot, comme les rapports.

**Afficher le nom du benchmark** est proposé pour un benchmark issu d’un fichier. L’option est activée pour l’[exemple public](#public-example) et pour les benchmarks de la [marketplace](#find-a-shared-benchmark), si vous avez ouvert la liste de celle-ci sur cet ordinateur. Elle est désactivée pour tout autre benchmark, par exemple un benchmark que vous avez écrit ou modifié, et l’image indique alors **A custom benchmark, name not shown** (benchmark personnalisé, nom non affiché).

Dans le terminal, `modelshot share SNAPSHOT` enregistre l’image, `--baseline BASELINE` montre l’écart, et `--copy` place l’image dans le presse-papiers. `--text` affiche le texte.

## Benchmarks

Un benchmark est un ensemble de questions avec leurs réponses attendues. Ce chapitre traite des benchmarks intégrés, de votre bibliothèque, ainsi que de l’import et de l’export de fichiers.

Pour écrire vos propres questions, voir [Nouveau benchmark](#new-benchmark).

### Page Benchmarks

Affiche les benchmarks intégrés, ceux de votre bibliothèque et un exemple public. Les parcourir n’envoie aucune requête.

Choisissez **Benchmarks** dans la barre latérale, ou appuyez sur Ctrl et 2. Tâches courantes :

| Objectif | Choisissez |
| --- | --- |
| Mesurer un modèle sans rien écrire | **Rapide**, **Standard** ou **Approfondi** |
| Poser des questions sur votre propre sujet ou votre travail | **Nouveau benchmark** |
| Utiliser des questions d’une feuille de calcul | **Nouveau benchmark**, puis **Coller des questions depuis un tableur** |
| Ouvrir un fichier que vous avez reçu | **Importer un benchmark…** |
| Trouver des benchmarks partagés par d’autres personnes | **Parcourir la marketplace** |
| Utiliser ou modifier un benchmark enregistré | Sa ligne sous **Votre bibliothèque** |
| Voir un benchmark terminé | **BIG-Bench Extra Hard** |

La page contient trois listes :

- **Intégrés** contient [les questions que Modelshot génère lui-même](#built-in-benchmarks). Choisir une ligne ouvre un nouvel instantané avec ces questions.
- **Votre bibliothèque** contient [les benchmarks enregistrés sur cet ordinateur](#your-library). Choisir une ligne [en affiche le contenu](#preview-a-benchmark).
- **Exemple public** contient [des questions publiées, fournies avec l’application](#public-example).

Vous pouvez consulter d’autres pages et revenir : le benchmark que vous lisez ou écrivez reste ouvert. Pour quitter un benchmark que vous lisez seulement, choisissez **Retour**, ou choisissez de nouveau **Benchmarks** dans la barre latérale. Pendant que vous écrivez un benchmark, cette page affiche votre brouillon à la place des listes. **Retour** permet d’en sortir, et demande d’abord confirmation si des modifications risquent d’être perdues.

Dans le terminal, `modelshot benchmark list` les affiche.

### Benchmarks intégrés

Trois séries de questions générées sur votre ordinateur : Rapide, Standard et Approfondi. Elles ne diffèrent que par le nombre de questions.

| Ligne | Questions | Répétées et nouvelles |
| --- | --- | --- |
| **Rapide** | 12 | 6 et 6 |
| **Standard** | 50 | 25 et 25 |
| **Approfondi** | 100 | 50 et 50 |

Les questions portent sur la programmation, les mathématiques, le raisonnement, le respect de consignes et le contexte. Les questions répétées sont les mêmes à chaque [nouveau test](#recheck). Les questions nouvelles changent à chaque fois, et un modèle ne peut donc pas les connaître par cœur. Voir [Score des questions répétées](#replay-score) et [Score des questions nouvelles](#fresh-score).

Choisir une ligne ouvre [Nouvel instantané](#new-snapshot) avec cette taille sélectionnée. Rien n’est lancé ni envoyé. Si un benchmark personnel y était sélectionné, le benchmark intégré prend sa place. Les [questions supplémentaires](#extra-tasks) activées dans ce formulaire s’ajoutent aux nombres ci-dessus.

Commencez par **Rapide** pour découvrir le fonctionnement. Un plus grand nombre de questions prend plus de temps, coûte plus cher chez un fournisseur payant et rend les petits changements plus faciles à remarquer. Pour choisir, voir [Taille du benchmark](#benchmark-size).

Ces questions ne forment pas un fichier. Modelshot les génère à partir d’un nombre appelé [graine](#seed). Vous ne pouvez donc ni les ouvrir, ni les modifier, ni les exporter sur cette page. Vous pouvez tout de même lire chaque question avant une exécution, dans le formulaire d’un nouvel instantané ou sur la page qui demande votre autorisation. Voir [Questions d’une exécution](#questions-in-a-run) et [Détails des requêtes](#request-details).

Dans le terminal, `modelshot benchmark show quick`, `standard` ou `thorough` en décrit un.

### Votre bibliothèque

Les benchmarks enregistrés sur cet ordinateur. Sélectionnez-en un pour lire ses questions, l’utiliser dans un instantané, le modifier ou le partager.

Un benchmark peut y être ajouté de trois façons :

- Vous en écrivez un et choisissez **Enregistrer le benchmark**. Voir [Enregistrer un benchmark](#save-a-benchmark).
- Vous ouvrez un fichier ou l’exemple public et choisissez **Ajouter à la bibliothèque**. Le message est **Enregistré dans votre bibliothèque.**
- Vous en téléchargez un depuis la [marketplace](#marketplace-page).

Avant le premier ajout, la liste indique **Aucun benchmark personnel pour l’instant**.

Une ligne affiche le nom, la version, le nombre de questions et l’ancienneté du fichier. Si deux lignes risquent d’être identiques, chacune indique aussi ce qui lui est propre : son auteur, sinon ses conditions, sinon une marque du fichier, c’est-à-dire le début de son SHA-256. L’aperçu affiche toutes ces informations, sous **Source et vérification** ou sous l’avis d’une somme de contrôle absente. Le benchmark le plus récent est en tête. Les autres versions du même nom le suivent et restent ainsi groupées. L’enregistrement d’une modification ne remplace jamais la version précédente : il ajoute une ligne.

| Élément | Fonction |
| --- | --- |
| Une ligne | Relit le fichier, le vérifie et [affiche son contenu](#preview-a-benchmark). |
| **Actualiser** | Relit immédiatement le dossier. La liste suit aussi d’elle-même toute modification du dossier, par exemple un benchmark téléchargé dans le terminal. |
| **Parcourir la marketplace** | Ouvre la [liste publique](#marketplace-page) des benchmarks partagés par d’autres personnes. |

**Ce fichier est illisible** s’affiche dans une ligne si le fichier est endommagé ou a été modifié à la main. La liste indique alors le nom du fichier. Choisissez la ligne pour voir la raison, puis cherchez-la dans [Benchmark refusé](#a-benchmark-is-not-accepted).

Chaque benchmark est un fichier dans le dossier `benchmarks` de votre [dossier de données](#data-folder). La page n’a pas de bouton pour en supprimer un. Supprimez le fichier dans ce dossier : il disparaît de la liste. Un fichier `.modelshot-pack` copié dans le dossier apparaît dans la liste.

Chaque instantané contient sa propre copie des questions et des réponses utilisées. Vous pouvez donc supprimer un benchmark ici et continuer à lire, à comparer et à retester les instantanés pris avec lui.

Dans le terminal, `modelshot benchmark list` affiche la bibliothèque et `modelshot benchmark add FILE` y ajoute un benchmark.

### Importer un benchmark

Ouvre un fichier de benchmark ou un fichier CSV contenant des questions. Le contenu s’affiche avant tout enregistrement, et aucun code n’est exécuté.

1. Sur la page **Benchmarks**, choisissez **Importer un benchmark…**. Vous pouvez aussi saisir `import` dans [Recherche](#search) et appuyer sur Entrée. Ou déposez le fichier sur la fenêtre et passez à l’étape 3, sauf dans une session Wayland sous Linux.
2. La fenêtre **Importer un benchmark** s’ouvre dans votre dossier de téléchargements, ou dans votre dossier personnel s’il n’y en a pas. Ensuite, elle s’ouvre dans le dernier dossier utilisé, jusqu’à la fermeture de Modelshot. Sélectionnez le fichier et choisissez **Ouvrir**.
3. Examinez le contenu, puis décidez si vous voulez l’enregistrer.

Ce qui s’ouvre dépend de l’extension du fichier :

| Extension | Effet |
| --- | --- |
| `.modelshot-pack` | L’[aperçu](#preview-a-benchmark) s’ouvre. Choisissez **Ajouter à la bibliothèque** pour enregistrer le benchmark, ou **Utiliser pour un instantané** pour le lancer sans l’enregistrer. Si vous revenez en arrière sans choisir l’un des deux, rien n’est enregistré. |
| `.csv`, `.tsv` ou `.txt` | La page [Importer depuis un tableur](#import-from-a-spreadsheet) s’ouvre avec les questions trouvées. Si vous êtes en train d’écrire un benchmark, elles sont destinées à celui-ci. |
| `.xlsx`, `.xls`, `.ods` ou `.numbers` | Ces fichiers ne peuvent pas être ouverts. Le message demande d’enregistrer la feuille de calcul au format CSV, ou de copier ses deux colonnes et de les coller. CSV est un format de texte simple que tout tableur peut écrire. |

La fenêtre n’affiche que les dossiers et les fichiers des deux premiers types. Pour voir tous les fichiers, ouvrez la liste en bas à droite et choisissez **Tous les fichiers**.

Modelshot lit un fichier comme du texte et n’en exécute jamais rien. Un fichier de benchmark peut atteindre 4 Mio, soit environ quatre millions de caractères, et un fichier texte 1 Mio. Un fichier est refusé s’il enfreint une règle, s’il a été modifié après son enregistrement ou s’il contient une clé API que Modelshot connaît dans cette session. [Benchmark refusé](#a-benchmark-is-not-accepted) explique les messages.

Un fichier de benchmark contient une somme de contrôle, un code court calculé à partir de son contenu. Une somme de contrôle qui correspond montre que le contenu n’a pas changé en route. Elle ne prouve ni qui l’a écrit, ni que les réponses sont justes, ni que vous avez le droit de le transmettre.

Dans le terminal, utilisez `modelshot benchmark add FILE`.

### Exemple public

Un benchmark de 30 questions de raisonnement publiées, fourni avec l’application. Il est plus difficile que les benchmarks intégrés.

La ligne s’appelle **BIG-Bench Extra Hard**. La choisir ouvre l’[aperçu](#preview-a-benchmark) et ne télécharge rien. Dans l’aperçu, dans un nouvel instantané et dans les résultats, le benchmark s’appelle `BBEH-Modelshot-30`.

BIG-Bench Extra Hard, ou BBEH, est un ensemble public de questions difficiles. Cette sélection en contient 10 sur le calcul en plusieurs étapes, 10 sur les positions dans l’espace et 10 sur l’ordre dans le temps. Toutes sont de niveau 3 et notées selon la première version de la règle des réponses courtes, [Réponse courte (BBEH v1)](#grading). Chaque instantané pose les mêmes 30 questions, et chacune vaut 3,33 points d’un score sur 100.

Avant de le lancer avec un modèle réel :

- Les questions sont longues. Une exécution envoie entre 32 000 et 36 000 [tokens](#glossary) de texte, avant toute réponse. Ce nombre dépend du modèle. Un fournisseur payant les facture.
- Un modèle peut avoir besoin d’une longue réponse pour en résoudre une. Une réponse tronquée n’a pas de note. Dans ce cas, augmentez la [limite de sortie](#output-token-cap).
- Les questions ne demandent pas de ligne contenant `The answer is:`, mais la vérification cherche exactement ces mots, sans gras. Sans eux, seule une réponse dont la première ligne est la réponse attendue et rien d’autre peut être juste. Ajoutez `End your reply with one line in this form: The answer is: X` dans le [prompt système](#system-prompt), et gardez-le identique à chaque exécution.
- Les questions sont publiques. Un modèle les a peut-être vues pendant son entraînement : un score élevé peut donc provenir de sa mémoire.
- La sélection est petite et non officielle. Ne comparez pas son score à des résultats publiés, et ne l’interprétez pas comme une mesure des capacités générales.

Les questions appartiennent à leurs auteurs et sont partagées sous la licence [CC BY 4.0](https://creativecommons.org/licenses/by/4.0/). Si vous modifiez ou transmettez une copie, conservez l’auteur, la licence et le texte sur la source. Les questions de raisonnement spatial contiennent du texte de [SpatialEvalLLM](https://github.com/runopti/SpatialEvalLLM), Copyright (c) 2024 Yutaro Yamada, sous [licence MIT](https://github.com/runopti/SpatialEvalLLM/blob/main/LICENSE). Le benchmark n’inclut pas cette licence : ajoutez son texte à la copie que vous transmettez. Le texte sur la source demande de ne pas inclure les questions dans des données d’entraînement.

Dans le terminal, `modelshot benchmark show example` le décrit, et `modelshot snapshot --pack example` l’utilise.

### Aperçu d’un benchmark

Affiche l’auteur, toutes les questions, les réponses attendues et les méthodes de notation d’un benchmark avant son utilisation. Aucune requête n’est envoyée.

La page **Benchmark** s’ouvre quand vous choisissez une ligne de votre bibliothèque ou l’exemple public, ouvrez un fichier de benchmark ou enregistrez un benchmark que vous avez écrit. Elle affiche aussi les questions d’un benchmark de la marketplace.

| Bouton | Fonction |
| --- | --- |
| **Utiliser pour un instantané** | Ouvre [Nouvel instantané](#new-snapshot) avec ce benchmark sélectionné. Rien n’est encore lancé ni envoyé. |
| **Ajouter à la bibliothèque** | Enregistre une copie sur cet ordinateur. Le bouton est absent quand ce benchmark exact est déjà dans [votre bibliothèque](#your-library). |
| **Modifier** | Ouvre une copie dans l’[éditeur](#benchmark-editor), pour la modifier ou pour ne retenir qu’une partie de ses questions. Cette version reste telle quelle. |
| **Retour** | Ramène à la marketplace si vous en venez. Sinon, ramène à votre brouillon si vous en écrivez un, et aux listes dans les autres cas. |

La page contient, de haut en bas :

- Le nom, la version et le nombre de questions.
- L’auteur et la licence.
- Une indication : chaque instantané pose les mêmes questions, ou répète une variante de chaque question et en pose une autre, qui change. Voir [Variantes d’une question](#question-versions).
- **Source et vérification**, replié au départ : l’origine des questions, leur mode de sélection, un nombre appelé **Graine du tirage** et la somme de contrôle. La graine est un nombre que certains auteurs utilisent pour tirer des questions. Elle est **non précisée** s’il n’y en a pas. **SHA-256 vérifié** signifie que le contenu correspond à sa somme de contrôle. Cela ne prouve pas qui l’a écrit.
- **Partager une copie**, replié au départ : le bouton pour [exporter](#export-a-benchmark) le benchmark, et celui pour le [publier](#publish-a-benchmark). Le second apparaît après une première visite de la page **Marketplace**.
- **Questions** : une ligne par question, avec sa première ligne et la façon dont une réponse est vérifiée. Choisissez une ligne pour l’ouvrir.

Une ligne ouverte affiche le sujet, la compétence, le niveau et l’ID de la question. La compétence est omise si elle est identique au sujet. Viennent ensuite la question entière telle que le modèle la reçoit, la bonne réponse et l’explication. Le modèle ne reçoit que la question. Une question jugée par une personne indique aussi **Critères**. Les deux boutons à droite copient la question et la réponse. Un long texte est raccourci, avec un lien pour l’afficher en entier.

**Ce fichier n’a pas de somme de contrôle propre. Vérifiez l’auteur et la licence.** s’affiche pour un fichier qu’un autre programme a écrit sans crédits. Vous pouvez l’utiliser tel quel. Si vous choisissez **Modifier** et enregistrez, il reçoit des crédits et une somme de contrôle. Remplissez d’abord les crédits, car l’éditeur ne peut y mettre que `Unknown` et `Check original terms`.

Après **Utiliser pour un instantané**, le nom du benchmark figure sur la quatrième tuile sous **Benchmark** dans le formulaire. [Questions supplémentaires](#extra-tasks), [Difficulté](#difficulty) et [Définir par défaut](#save-defaults) ne concernent que les questions intégrées et sont donc masqués. Pour ne plus utiliser votre benchmark, choisissez une taille intégrée. Le formulaire oublie le benchmark à la fermeture de Modelshot : ajoutez-le à votre bibliothèque.

Pour ne lancer qu’une partie d’un grand benchmark, choisissez **Modifier**, décochez les questions à exclure et choisissez **Enregistrer la nouvelle version**.

> Si vous êtes en train d’écrire un autre benchmark et ne l’avez pas enregistré, **Modifier** ne s’ouvre pas. Votre brouillon non enregistré revient à l’écran avec la question **Supprimer les modifications non enregistrées ?** Choisissez **Continuer à écrire** et enregistrez d’abord le brouillon si vous en avez besoin.

Dans le terminal, utilisez `modelshot benchmark show NAME --questions`.

### Exporter un benchmark

Enregistre un benchmark dans un fichier que l’on peut importer sur un autre ordinateur. Le fichier n’est pas mis en ligne.

1. Ouvrez l’[aperçu](#preview-a-benchmark) du benchmark. Un brouillon doit d’abord être [enregistré](#save-a-benchmark).
2. Ouvrez **Partager une copie** et choisissez **Exporter le benchmark…**.
3. La fenêtre **Exporter le benchmark** propose le dossier `exports` de votre [dossier de données](#data-folder) et un nom composé du nom et de la version du benchmark, comme `Capitals-1.modelshot-pack`. Vous pouvez en saisir un autre. Si vous omettez l’extension `.modelshot-pack`, Modelshot l’ajoute.
4. Choisissez **Enregistrer**. Le message **Benchmark enregistré dans** indique l’emplacement du fichier.

Vous choisissez comment transmettre le fichier. L’autre personne l’ouvre avec [Importer un benchmark…](#import-a-benchmark). Pour le proposer à tout le monde, voir [Partager un benchmark](#share-your-own-benchmark).

Un fichier existant n’est jamais remplacé. Si le nom est pris, **Enregistrer** reste grisé, et **Un fichier portant ce nom existe déjà** apparaît quand vous survolez le bouton. Saisissez alors un autre nom. Le nom proposé est toujours libre dans le dossier `exports`. Si vous exportez de nouveau la même version, il reçoit un numéro, comme dans `Capitals-1-2.modelshot-pack`.

Si vous saisissez un nom déjà pris sans son extension, la fenêtre se ferme et un message au-dessus de la page indique **existe déjà. Choisissez un nouveau nom de fichier pour conserver l’original.** Choisissez de nouveau **Exporter le benchmark…** et saisissez un autre nom.

> Le fichier contient en clair chaque question, bonne réponse, explication et critère d’évaluation, ainsi que vos crédits. Vérifiez qu’il ne contient pas d’informations privées. Vérifiez aussi que vous avez le droit de partager ce que vous avez copié ailleurs.

Le fichier ne contient ni vos clés API, ni vos paramètres, ni aucune réponse ou aucun résultat d’un modèle. Si le texte du benchmark contient une clé API que Modelshot connaît dans cette session, l’export est refusé.

Une fois qu’un benchmark est public, ses réponses peuvent se retrouver dans l’entraînement d’un modèle. Ne partagez pas un test auquel vous voulez pouvoir vous fier longtemps.

En ligne de commande, `--pack` accepte le même fichier. Voir [Commandes d’instantané et de nouveau test](#capture-and-repeat-commands).

Dans le terminal, utilisez `modelshot benchmark export NAME --out FILE`.

## Marketplace

### Page Marketplace

Une liste publique de benchmarks de la communauté. Consultez leur description et téléchargez-les dans votre bibliothèque, gratuitement et sans compte.

Un benchmark est un ensemble de questions avec leurs réponses attendues. Pour ouvrir la liste, choisissez **Marketplace** dans la barre latérale ou appuyez sur Ctrl et 4. **Parcourir la marketplace**, sur la page [Benchmarks](#benchmarks-page), y mène aussi.

Chaque ligne affiche le titre d’un benchmark, l’auteur, la date, la langue et une courte description. Dans une marketplace avec des comptes, le nom GitHub de la personne qui l’a publié figure à côté de l’auteur, précédé d’un @, ou seul si les deux noms sont identiques. L’étiquette **Dans votre bibliothèque** signale ceux que vous avez déjà. Les derniers ajouts sont en tête. Un benchmark en plusieurs versions n’a qu’une ligne, pour la version la plus récente. Elle affiche le jour de la première version et celui de la mise à jour. Dans une fenêtre étroite, elle n’affiche que la mise à jour, et l’autre jour apparaît quand vous placez le pointeur dessus. Choisissez une ligne pour [en voir les détails](#benchmark-details).

| Colonne | Contenu |
| --- | --- |
| **Questions** | Le nombre de questions du benchmark, avec un carré pour chacune. Un contour correspond à une question facile, un remplissage clair à une question moyenne et un remplissage soutenu à une question difficile. Dans une fenêtre étroite, seul le nombre est affiché, à côté de la date. |
| **Téléchargements** | Le nombre de téléchargements des 30 derniers jours, avec une barre par jour. Un jour sans téléchargement n’a que la ligne, et un jour antérieur à la publication n’a qu’un point. Toutes les lignes ont la même échelle, indiquée au-dessus. Une barre qui la dépasse est coupée près de son sommet, et le nombre le plus élevé figure à côté ou au-dessus. Placez le pointeur sur une barre pour lire sa date et son nombre. |
| **Note** | La moyenne et le nombre de notes. La moyenne apparaît dès qu’il y a 5 notes. |

Seule une marketplace avec des comptes connaît les téléchargements et les notes. La colonne **Note** est absente tant que personne n’a noté de benchmark. Les téléchargements indiquent combien de fois un benchmark a été téléchargé, pas sa qualité.

| Bouton | Fonction |
| --- | --- |
| **Actualiser** | Relit immédiatement la liste publique. Il indique **Chargement…** jusqu’à l’arrivée de la liste. |
| **Réessayer** | Apparaît quand la liste n’a pas pu être lue, et la redemande. |
| **Afficher 60 de plus** | Apparaît sous les lignes si plus de 60 benchmarks correspondent. Le nombre est plus petit vers la fin. |
| **Publier un benchmark** | Ouvre le formulaire pour [publier l’un des vôtres](#publish-a-benchmark). |
| **Se connecter** ou **Votre compte** | Ouvre la page pour [se connecter](#sign-in-to-a-marketplace), ou [votre compte](#marketplace-account). |

Votre [propre liste](#share-your-own-benchmark) n’a pas de comptes : les deux derniers y sont donc absents.

Modelshot ne lit rien dans la marketplace avant l’ouverture de cette page. Il demande alors la liste s’il n’en a pas, ou si la dernière date de plus d’un jour. Il conserve la dernière liste dans le dossier `marketplace` de votre [dossier de données](#data-folder), ce qui permet de lire la page sans connexion. Vous pouvez supprimer ce dossier à tout moment. Si vous êtes connecté à une marketplace, cette suppression vous déconnecte sur cet ordinateur.

> La liste, les fichiers et les notes proviennent de `api.modelshot.dev`, le serveur de la marketplace. Il voit votre adresse réseau et ce que vous demandez, et il compte le nombre de téléchargements de chaque benchmark par jour, mais pas qui les a faits. La consultation n’envoie aucune de vos clés, aucun de vos instantanés ni aucun de vos benchmarks.

| Message | Signification |
| --- | --- |
| **La marketplace n’est pas disponible** | La liste n’a pas pu être lue et il n’existe pas de copie précédente. Le texte en dessous en donne la raison. |
| **Vérifiez votre connexion Internet et réessayez.** | L’adresse n’a pas répondu. Une liste précédente reste sur la page, avec une phrase comme **Liste actualisée il y a 1 jour.** Après 30 jours, elle donne la date. |
| **Ce benchmark n’est pas publié ou a été retiré.** | L’adresse a répondu, mais le fichier ne s’y trouve pas. |
| **Elle a reçu trop de requêtes. Réessayez dans quelques minutes.** | Attendez avant de choisir de nouveau le bouton. |
| **3 benchmarks nécessitent une version plus récente de Modelshot.** | Ils ne sont pas affichés. Les autres fonctionnent normalement. |
| **Aucun contenu pour l’instant** | La liste a été lue, mais elle ne contient aucun benchmark que cette version peut afficher. |

Une équipe peut tenir sa propre liste. Donnez à la variable `MODELSHOT_MARKETPLACE` une adresse `https` ou un dossier avant de démarrer l’application. À la place de **api.modelshot.dev**, la dernière ligne de la page nomme alors le site web, ou indique que la liste provient d’un dossier de cet ordinateur. [Partager un benchmark](#share-your-own-benchmark) explique comment créer un tel dossier.

Dans le terminal, `modelshot marketplace list` affiche la même liste.

### Trouver un benchmark partagé

Filtre la marketplace par texte, par langue et par sujet. Le filtrage se fait sur votre ordinateur et n’envoie aucune requête.

| Élément | Fonction | Au départ |
| --- | --- | --- |
| **Rechercher un benchmark** | Ne garde que les benchmarks qui contiennent tous les mots saisis | Vide |
| **Toutes les langues** | Ne garde qu’une langue des questions | Toutes les langues |
| **Tous les sujets** | Ne garde qu’un sujet, comme **Planification** | Tous les sujets |
| **Plus récents** | Change l’ordre en **Plus téléchargés, 30 jours**, **Plus téléchargés, au total** ou **Mieux notés**. N’apparaît que dans une marketplace avec des comptes, et **Mieux notés** seulement s’il y a des notes. | Plus récents |

La recherche porte sur le titre, la description, l’auteur, la langue en anglais, les sujets, les compétences et le nom court de chaque benchmark, pas sur les questions. L’ordre des mots, les majuscules et les accents n’ont pas d’importance, et une partie d’un mot suffit. Par exemple, `sql english` trouve un benchmark sur SQL en anglais, et `comprension` trouve un titre contenant le mot espagnol « comprensión ».

Le nombre après une langue ou un sujet indique combien de benchmarks sont concernés dans toute la liste. Les autres filtres ne changent pas ce nombre. Les sujets qui ont le plus de benchmarks sont en tête, et 40 au maximum sont proposés. Chaque liste n’apparaît que s’il y a plus d’une langue ou d’un sujet au choix.

Les trois filtres se cumulent : une ligne ne reste que si elle répond à tous. **Aucun résultat** signifie qu’aucun benchmark n’y répond. Utilisez moins de mots, ou choisissez **Effacer les filtres** pour tout afficher.

Les filtres sont conservés pendant que vous consultez un benchmark et revenez. Ils sont vides au démarrage suivant.

Avec l’ordre **Plus téléchargés, au total**, les nombres de la colonne **Téléchargements** comptent tous les téléchargements. Les barres montrent toujours les 30 derniers jours.

Dans le terminal, utilisez `modelshot marketplace list --search WORDS`, `--topic NAME`, `--language en` ou `--sort recent-downloads`.

### Détails du benchmark

Affiche l’auteur, le nombre et la difficulté des questions, les téléchargements, les notes, la licence et un exemple de question d’un benchmark avant son téléchargement.

| Partie | Contenu |
| --- | --- |
| **Auteur** | Le nom donné par l’auteur. Personne ne l’a vérifié. |
| **Publié par** | La personne sur GitHub qui a envoyé le benchmark. |
| **Publié le** | Le jour de la première version. |
| **Version** | La version la plus récente. S’il y en a eu une autre avant, la date de la mise à jour figure à côté. |
| **Questions** | Leur nombre, et combien l’auteur considère comme faciles, moyennes et difficiles. Ce sont les [niveaux](#difficulty) 1, 2 et 3. |
| **Téléchargements** | Le nombre de téléchargements des 30 derniers jours et au total. Chaque barre correspond à un jour. Placez le pointeur dessus pour lire sa date et son nombre. |
| **Note** | La moyenne, s’il y a au moins 5 notes, et combien de personnes ont donné une, deux, trois, quatre ou cinq étoiles. |
| **Compétences testées** | Le sujet des questions, dans les termes de l’auteur. |
| **Exemple de question** | Une question telle qu’un modèle la reçoit, sans sa réponse. Une longue question est raccourcie. Le bouton à côté du titre la copie. |
| **Notation** | La façon dont les réponses obtiennent leurs points. Un benchmark peut utiliser plusieurs méthodes. |

Le reste figure sous **Détails** :

| Ligne | Contenu |
| --- | --- |
| **Auteur** | Le texte complet, s’il est trop long pour la place sous le titre. |
| **Langue** | La langue des questions. |
| **Sujets** | Jusqu’à cinq mots choisis par l’auteur. Ils servent à [filtrer](#find-a-shared-benchmark) la liste. |
| **Questions** | L’une de ces deux phrases. **Les mêmes dans chaque instantané.** signifie qu’un nouveau test répète toutes les questions et n’en ajoute pas de nouvelles. **Chacune a des variantes, ce qui permet à un nouveau test d’en poser d’autres.** signifie que chaque question existe en plusieurs variantes, et que vous obtenez donc aussi un [Score des questions nouvelles](#fresh-score). |
| **Licence** | Ce que vous pouvez faire du texte. Voir [Partager un benchmark](#share-your-own-benchmark). Les conditions que les questions avaient auparavant s’appliquent toujours et figurent aussi ici. |
| **Auteur précédent** | La personne qui a écrit les questions auparavant, si le fichier l’indique. |
| **Taille** | La taille du fichier. |

Les méthodes de notation sont celles que vous pouvez choisir quand vous [écrivez un benchmark](#grading-method) :

| Sous Notation | Ce qui compte |
| --- | --- |
| **Texte exact** | La réponse entière doit correspondre à la réponse attendue, lettre pour lettre. |
| **Champs JSON** | La réponse est une liste de valeurs nommées, et chaque valeur compte. |
| **Réponse courte** | Seule la réponse finale compte. Un modèle peut donc raisonner d’abord. |
| **Réponse rédigée** | Chaque réponse est jugée selon ses critères, par vous ou par un juge IA. |

Les opinions des utilisateurs figurent sous **Notes**. Avec un compte, vous pouvez aussi y [noter](#rate-a-shared-benchmark) le benchmark. Votre [propre liste](#share-your-own-benchmark) n’a pas de comptes : **Publié par**, **Téléchargements**, **Note** et **Notes** y sont donc absents.

- **Voir toutes les questions** ouvre toutes les questions avec leur réponse attendue dans l’[aperçu](#preview-a-benchmark). Si le benchmark n’est pas dans votre bibliothèque, Modelshot télécharge le fichier à cette fin et ne le conserve pas. **Retour** ramène à cette page.
- **Télécharger** ajoute le benchmark à votre bibliothèque. Voir [Télécharger un benchmark partagé](#download-a-shared-benchmark).
- **Signaler un problème** prévient les modérateurs d’une réponse fausse, d’un texte copié ou de données privées. Voir [Signaler un benchmark partagé](#report-a-shared-benchmark). Le bouton est absent dans votre propre liste.
- **Retour** ramène à la liste.

Modelshot vérifie que le fichier est intact. Il ne peut pas vérifier que chaque réponse est juste, qu’une question est équitable ou que le texte appartient à l’auteur. Lisez les questions avant de vous fier à un score.

Dans le terminal, utilisez `modelshot marketplace show NAME`, et `modelshot marketplace ratings NAME` pour les étoiles et les commentaires.

### Télécharger un benchmark partagé

Vérifie que le fichier correspond à la fiche de la marketplace et ajoute le benchmark à votre bibliothèque. Le téléchargement ne lance aucune exécution.

1. Ouvrez le benchmark dans la marketplace et choisissez **Télécharger**. Le bouton indique **Téléchargement…** jusqu’à l’arrivée du fichier. Vous pouvez quitter la page entre-temps. Si le téléchargement échoue ensuite, le message nomme le benchmark : **Échec de l’enregistrement dans votre bibliothèque : Reading SQL queries.**
2. Attendez le message **est dans votre bibliothèque**, qui commence par le titre du benchmark.
3. Choisissez **Utiliser pour un instantané**, qui remplace **Télécharger**. [Nouvel instantané](#new-snapshot) s’ouvre avec ce benchmark sélectionné. Ce bouton ne choisit pas de modèle, ne donne aucune autorisation et n’envoie aucune question.

Le benchmark fonctionne ensuite sans connexion. Il figure aussi sous [Votre bibliothèque](#your-library).

Avant tout enregistrement, Modelshot compare la somme de contrôle du fichier à celle de la liste. Une somme de contrôle est un code qui révèle un fichier modifié. Le fichier ne doit pas dépasser 4 Mio, doit correspondre à sa description et doit réussir les mêmes vérifications qu’un [benchmark importé](#import-a-benchmark). Il contient des questions, des réponses et des règles de notation, jamais un programme.

Sur la même page, **Commande pour le terminal** est la commande qui télécharge ce benchmark dans un terminal. Le bouton à côté la copie. Ouvrez **Nom et vérification**, juste en dessous, pour voir trois informations :

- Le nom court, comme `read-sql`. La [ligne de commande](#marketplace-commands) l’utilise, et votre bibliothèque et vos instantanés l’affichent à la place du titre.
- La version.
- **SHA-256**, la somme de contrôle de la liste.

La somme de contrôle révèle un fichier endommagé ou remplacé. Elle ne prouve pas qui a écrit le benchmark.

Si l’auteur publie une nouvelle version, la page propose de nouveau **Télécharger**. La nouvelle version devient une deuxième entrée dans votre bibliothèque, et l’ancienne reste. Deux instantanés ne peuvent être comparés que s’ils utilisent la même version : conservez l’ancienne tant que vous voulez la répéter.

| Message | Que faire |
| --- | --- |
| **il diffère de celui de la liste. Actualisez la liste et réessayez.** | Revenez en arrière, choisissez **Actualiser** et téléchargez de nouveau. Si le message revient, le fichier n’est pas celui que la liste décrit. Ne l’utilisez pas. |
| **son contenu diffère de sa description.** | Ne l’utilisez pas, et [signalez-le](#report-a-shared-benchmark). |
| **le fichier est plus volumineux que prévu.** | Même consigne. Rien n’a été enregistré. |
| **il nécessite une version plus récente de Modelshot.** | Installez une version plus récente. |
| **Vérifiez votre connexion Internet et réessayez.** | Rien n’a été enregistré. Choisissez de nouveau **Télécharger** plus tard. |

> Une exécution avec un fournisseur dans le cloud envoie les questions du benchmark à ce fournisseur et peut entraîner des frais. Le téléchargement lui-même ne fait ni l’un ni l’autre.

Dans le terminal, utilisez `modelshot marketplace get NAME`.

### Partager un benchmark

Transmettez un benchmark personnel sous forme de fichier, ou ajoutez-le à une liste que lit une équipe. Modelshot ne le publie jamais à votre place : rien ne devient public sans une action de votre part.

Il existe trois possibilités :

- **La marketplace.** Toutes les personnes qui l’utilisent peuvent trouver votre benchmark, et vous le publiez depuis l’application. Voir [Publier un benchmark](#publish-a-benchmark).
- **Un fichier pour des personnes que vous connaissez.** Ouvrez le benchmark dans [Votre bibliothèque](#your-library), puis choisissez **Partager une copie** et **Exporter le benchmark…**. Envoyez le fichier par le moyen de votre choix. Les autres l’ouvrent avec **Importer un benchmark…**. Voir [Exporter un benchmark](#export-a-benchmark).
- **Votre propre liste.** Un dossier sur un disque partagé ou sur un serveur web fonctionne comme une marketplace. Les étapes figurent ci-dessous.

Pour créer votre propre liste, utilisez la [ligne de commande](#command-line-basics) :

1. Exportez le benchmark. Relisez toutes ses questions, réponses, explications et tous ses critères.
2. Créez un dossier vide pour la liste, par exemple `my-marketplace`.
3. Décrivez le benchmark avec `modelshot marketplace prepare`. Vous indiquez un titre, un résumé, des sujets, votre nom comme auteur et une licence.
4. Ajoutez le fichier décrit avec `modelshot marketplace accept`. Le benchmark est alors dans la liste.
5. Demandez aux autres de donner à `MODELSHOT_MARKETPLACE` la valeur du dossier ou de son adresse `https`. Ils trouvent le benchmark sous **Marketplace**.

[Commandes de la marketplace](#marketplace-commands) donne un exemple et toutes les options.

La licence indique aux autres ce qu’ils peuvent faire de votre texte. Choisissez l’une de ces cinq licences :

| Licence | Ce qu’elle permet |
| --- | --- |
| `CC-BY-4.0` | Chacun peut utiliser et modifier le texte à condition de citer l’auteur. C’est la licence par défaut. |
| `CC0-1.0` | Chacun peut l’utiliser et le modifier sans condition. |
| `CC-BY-SA-4.0` | Comme la première, et les modifications partagées doivent avoir la même licence. |
| `MIT` | Conçue pour les logiciels. La mention de droit d’auteur doit rester. |
| `Apache-2.0` | Conçue pour les logiciels, avec l’autorisation d’utiliser des brevets. |

N’accordez une licence que pour un texte que vous avez écrit ou que vous avez le droit de transmettre. Si le fichier nomme déjà un auteur ou une licence, Modelshot les conserve à côté des vôtres. **Privé** et **Vérifier les conditions d’origine** ne sont pas des licences : la vôtre les remplace.

> Toute personne qui peut lire la liste peut lire chaque question, réponse attendue, explication et critère, ainsi que votre nom d’auteur, la source et les conditions. Les copies déjà téléchargées restent chez leurs utilisateurs quand vous retirez le benchmark.

Vos instantanés, vos résultats, vos clés et vos autres benchmarks ne font pas partie du fichier. `prepare` refuse un texte qui ressemble à une clé API et signale les adresses e-mail et les dossiers d’un ordinateur personnel. Il ne peut pas trouver tout ce qui est privé : lisez vous-même le texte.

Avant de partager :

- Les réponses d’un benchmark public peuvent se retrouver dans l’entraînement d’un modèle. Le benchmark mesure alors la mémoire. Ne publiez pas un test auquel vous voulez pouvoir vous fier longtemps.
- Avec un autre nom d’auteur ou d’autres conditions, la copie partagée devient un benchmark distinct. Ses instantanés ne peuvent pas être comparés à ceux de votre premier fichier. Téléchargez la copie partagée et utilisez-la désormais.

Dans le terminal, `modelshot marketplace prepare BENCHMARK` décrit un benchmark et écrit le fichier que publie une liste. `modelshot marketplace accept` l’ajoute à un dossier. `modelshot marketplace publish` l’envoie à une marketplace avec des comptes, comme l’explique le chapitre suivant.

## Publier et noter des benchmarks

Un compte dans la marketplace permet de publier vos propres benchmarks, de noter ceux des autres et de consulter vos signalements. Ce chapitre va de la première connexion au travail d’un modérateur. Trouver, lire et télécharger un benchmark ne demande jamais de compte.

Votre [propre liste](#share-your-own-benchmark) n’a pas de comptes : les boutons décrits dans ce chapitre y sont donc absents. Vous pouvez tout de même y trouver et télécharger des benchmarks.

### Se connecter à une marketplace

Connexion avec votre compte GitHub, sur la page de GitHub et avec un code court. Modelshot ne voit jamais votre mot de passe.

1. Sur la page **Marketplace**, choisissez **Se connecter**, puis **Continuer avec GitHub**. Un code apparaît.
2. Choisissez **Copier le code et ouvrir GitHub**. Votre navigateur ouvre `https://github.com/login/device`. Collez-y le code.
3. GitHub indique quelle application fait la demande. Ne continuez que s’il affiche **Modelshot Marketplace** et que vous venez de lancer cette connexion vous-même. Seules vos données publiques sont demandées.
4. Revenez à Modelshot. La page se met à jour automatiquement.

> Ne saisissez jamais un code reçu d’une autre personne. Elle serait alors connectée en votre nom.

La marketplace reçoit votre nom GitHub, ainsi que l’ID et la date de création de votre compte. Les autres voient votre nom à côté de ce que vous publiez et notez. Si GitHub refuse le code ou si celui-ci a expiré, choisissez de nouveau **Continuer avec GitHub** pour en obtenir un autre.

Vous restez connecté pendant 90 jours, y compris dans le terminal du même ordinateur. La connexion est enregistrée dans un fichier privé du dossier `marketplace` de votre [dossier de données](#data-folder), et n’est envoyée qu’à la marketplace qui l’a fournie. Après une connexion dans le terminal, choisissez **Se connecter** ou **Actualiser** dans une fenêtre ouverte pour utiliser la même connexion.

**Se déconnecter**, dans **Votre compte**, met fin à la connexion sur cet ordinateur, même sans accès à Internet. Les publications, notes et signalements non envoyés sont supprimés, après confirmation s’il y en a. Si vous êtes connecté sur plusieurs ordinateurs, la page l’indique et propose **Se déconnecter partout**. Utilisez ce bouton quand un ordinateur est perdu ou partagé. Si la réponse n’arrive pas, la page indique que l’opération a peut-être été effectuée, et relit votre compte pour afficher son état actuel.

Dans le terminal : `modelshot marketplace login`, `modelshot marketplace logout` et `modelshot marketplace logout --everywhere`.

### Compte de la marketplace

La page de votre compte affiche les benchmarks, les notes et les signalements qui portent votre nom dans la marketplace, et permet de les retirer.

Choisissez **Votre compte** sur la page **Marketplace**. Il contient jusqu’à trois listes :

- **Vos benchmarks** contient chaque version envoyée, avec son état. **En attente d’approbation** signifie qu’une personne doit encore la lire. **Masqué par un modérateur** est accompagné de la raison.
- **Vos notes** contient vos étoiles et vos avis écrits.
- **Vos signalements** contient les signalements envoyés avec votre nom, et indique si un modérateur les a clos.

**Supprimer…**, à côté d’une note ou d’un signalement, demande confirmation avant la suppression. Pour une note qu’un modérateur a masquée, **Supprimer l’avis écrit…** remplace ce bouton et laisse les étoiles masquées.

**Retirer…** retire une version. Plus personne ne peut la télécharger, mais les copies déjà téléchargées restent chez leurs utilisateurs. Une version qui a été publique reste dans votre liste et ne peut pas être réutilisée : une correction exige donc un numéro de version plus élevé, comme 1.1 après 1.0. Une note masquée par un modérateur reste aussi dans la liste après sa suppression.

**Supprimer votre compte** supprime votre nom, vos notes et tous les benchmarks que vous y avez publiés, immédiatement et définitivement. Les noms des benchmarks qui ont été publics restent pris, y compris pour vous, afin que personne ne puisse se faire passer pour vous. Rien ne change sur cet ordinateur. **Données conservées** ouvre la page de la marketplace qui énumère ce qui reste. Si aucune réponse n’arrive, Modelshot consulte de nouveau votre compte. S’il n’existe plus, la page **Se connecter** s’ouvre et prévient qu’une connexion créerait un nouveau compte.

Si un modérateur a fermé votre compte, vous pouvez toujours le consulter et supprimer son contenu. Vous ne pouvez plus publier ni noter. La page des conditions indique comment contester cette décision.

Dans le terminal : `modelshot marketplace account`, `modelshot marketplace withdraw NAME VERSION` et `modelshot marketplace delete-account`.

### Publier un benchmark

Ajoute l’un de vos benchmarks à la marketplace, où chacun peut lire toutes les questions et toutes les réponses, le télécharger et le noter.

Aucune donnée ne quitte cet ordinateur tant que vous n’avez pas choisi **Publier** à la fin.

> Les copies que d’autres ont téléchargées restent chez eux. Relisez vos questions avant de publier, et recherchez les noms, les adresses et les textes qui appartiennent à votre employeur ou à vos clients.

1. Enregistrez le benchmark dans [votre bibliothèque](#your-library).
2. Sur la page **Marketplace**, choisissez **Publier un benchmark**, et sélectionnez-le dans la liste. **Publier dans la marketplace…**, sous **Partager une copie** d’un benchmark, ouvre le même formulaire.
3. Décrivez-le. La recherche porte sur le titre, sur la description de ce qu’il teste et sur les sujets.
4. Choisissez ce que les autres peuvent en faire, cochez les deux cases et choisissez **Publier**.

| Champ | Valeurs acceptées |
| --- | --- |
| **Titre** | De 3 à 80 caractères, sans espaces au début ni à la fin. Aucun autre benchmark ne peut avoir le même. |
| **Description** | De 20 à 280 caractères |
| **Sujets, séparés par des virgules** | De 1 à 5, comme `math, everyday life` |
| **Langue des questions** | La langue dans laquelle elles sont écrites. La valeur de départ est l’anglais, et la marketplace peut être filtrée par langue. |
| **Auteur, visible par tout le monde** | Un nom de votre choix. Votre nom GitHub apparaît dans tous les cas comme celui de la personne qui publie. |
| **Licence** | Ce que les autres peuvent faire du texte. Voir [les cinq licences au choix](#share-your-own-benchmark). |
| **Nom** et **Version** | Des lettres sans accents, des chiffres, des traits d’union, des tirets bas et des points. Le nom vous appartient une fois publié. |

**Vérifiez les points suivants.** énumère les adresses e-mail, les chemins personnels et les textes qui ressemblent à une clé. Une clé bloque la publication, de même qu’une clé API saisie depuis le démarrage de Modelshot, quelle que soit sa forme. Le reste est laissé à votre appréciation. Aucune vérification ne trouve tout.

Si le benchmark nomme un autre auteur ou d’autres conditions, ces crédits restent dans le fichier, et le formulaire l’indique. Ne cochez **C’est mon propre travail** que si le nom précédent est aussi le vôtre.

Tant qu’aucun de vos benchmarks n’a été approuvé par une personne, tous vos envois sont mis en attente, trois versions au plus à la fois. La réponse figure dans **Votre compte**. Ensuite, les nouveaux paraissent immédiatement, sauf si un modérateur a déjà dû masquer un de vos contenus ou les mêmes questions.

Une version publiée ne change jamais. Pour la corriger, publiez-la de nouveau sous le même nom avec un numéro de version plus élevé, comme 1.1 après 1.0. Un compte peut publier 10 versions par jour et occuper 10 Mo au total, et un fichier ne peut pas dépasser 1 Mo.

Dans le terminal : `modelshot marketplace prepare` écrit le fichier et `modelshot marketplace publish` l’envoie. Voir [Commandes de compte de la marketplace](#marketplace-account-commands).

### Noter un benchmark partagé

Attribuez d’une à cinq étoiles à un benchmark, avec un court avis écrit si vous le souhaitez. Votre note aide les autres à choisir, et elle est publique, avec votre nom GitHub.

Ouvrez un benchmark sur la page **Marketplace** et descendez jusqu’à **Notes**. Choisissez les étoiles, écrivez si vous le souhaitez un avis de 500 caractères au maximum, et choisissez **Publier ma note**. Vous pouvez la modifier à tout moment. **Supprimer…** demande confirmation avant la suppression.

- Ne notez que des benchmarks que vous avez utilisés. Les étoiles portent sur les questions, pas sur le modèle qui y a répondu.
- Vous ne pouvez pas noter votre propre benchmark.
- Votre compte GitHub doit avoir au moins 30 jours.
- Un modérateur peut masquer un avis écrit qui enfreint les conditions. La raison s’affiche à sa place, et dans **Votre compte**.

La liste des benchmarks affiche une nouvelle note dans un délai de dix minutes environ. Une moyenne demande au moins 5 notes, car une seule en dit peu. **Mieux notés** place à la fin les benchmarks qui en ont moins de 5. Pour les autres, cet ordre tient aussi compte du nombre de notes : quelques très bonnes notes pèsent moins que de nombreuses bonnes notes.

Les notes sont des opinions. Lisez vous-même les questions avant de vous fier à un score.

Dans le terminal : `modelshot marketplace rate`, `modelshot marketplace unrate` et `modelshot marketplace ratings`.

### Signaler un benchmark partagé

Prévient les modérateurs d’une réponse fausse, d’un travail copié, de données privées ou d’un contenu nuisible. Aucun compte n’est nécessaire, et la personne qui a publié le benchmark n’apprend pas qui l’a signalé.

Ouvrez le benchmark sur la page **Marketplace**, choisissez **Signaler un problème** à la fin, sélectionnez la raison et décrivez le problème. Indiquez la question concernée, pour qu’on puisse la trouver. **Envoyer le signalement** est disponible à partir de 10 caractères.

Si vous êtes connecté, votre signalement porte votre nom GitHub, que seuls les modérateurs voient. Décochez **L’envoyer avec mon nom GitHub** pour ne pas l’inclure. Vous pouvez supprimer un signalement à votre nom dans **Votre compte**. Un signalement sans nom ne peut pas être supprimé, car personne ne peut savoir que vous en êtes l’auteur.

Une personne lit chaque signalement. Un signalement traité est supprimé 90 jours plus tard.

Votre propre liste n’a pas ce bouton : prévenez la personne qui la tient.

Dans le terminal : `modelshot marketplace report` et `modelshot marketplace unreport`.

### Page Modération

Les modérateurs lisent les nouveaux benchmarks avant leur parution et répondent aux signalements. Personne d’autre ne voit cette page.

Choisissez **Modération** dans **Votre compte**. La page contient deux listes.

**En attente d’approbation** contient tous les envois de comptes sans benchmark approuvé. Les envois suivants d’un compte n’y attendent que si un modérateur a déjà dû masquer un de ses contenus, ou les mêmes questions. **Voir toutes les questions** ouvre le benchmark : ce n’est qu’ensuite que vous pouvez choisir **Approuver**. Cela publie exactement le fichier que vous avez lu. Si la personne qui le publie l’a modifié entre-temps, la page l’indique et vous le relisez. Vous ne pouvez pas approuver un benchmark dont le titre ou les questions figurent déjà dans un autre benchmark public. **Refuser…** demande la raison, et cette action ne peut pas être annulée dans Modelshot.

**Signalements** contient les signalements ouverts, regroupés quand ils concernent la même version. **Masquer…** retire le benchmark de la marketplace et clôt les signalements ouverts sur ce qui est masqué. Choisissez **Masquer toutes les versions** si le problème est présent dans toutes. **Clore les signalements** y répond et ne change rien d’autre.

Cette action ne peut pas être annulée dans Modelshot. Un benchmark masqué ne réapparaît que si la personne qui l’a publié envoie une version corrigée et que vous l’approuvez.

**Masquer…**, à côté d’une note dans la marketplace, masque cette note. Cette action ne peut pas non plus être annulée dans Modelshot.

Une raison contient au moins 10 caractères, et la personne concernée la lit. Indiquez le problème et la façon de le corriger.

**Fermer le compte…** masque tout ce qu’un compte a publié et noté, et clôt les signalements ouverts à son sujet. Cette personne ne peut plus participer. Cette action ne peut pas être annulée dans Modelshot. Réservez-la aux abus répétés ou graves. Vous ne pouvez pas fermer votre propre compte ici.

Dans le terminal : `modelshot marketplace moderate`, avec `list`, `read`, `approve`, `hide`, `ratings`, `hide-rating`, `close-reports` et `close-account`.

## Créer un benchmark

Créez un benchmark à partir de vos propres questions et réponses attendues. Modelshot le lance, note les réponses et repose les questions à chaque nouveau test.

Une question et sa réponse suffisent. Tout le reste a une valeur par défaut, que vous pouvez changer plus tard. [Éditeur de benchmark](#benchmark-editor) détaille la création d’un premier benchmark.

### Nouveau benchmark

Choisissez la méthode de notation qui convient à la plupart de vos questions, importez des questions depuis un tableur ou partez d’un exemple.

Cette page s’ouvre avec **Nouveau benchmark** sur la page [Benchmarks](#benchmarks-page). Trois autres chemins y mènent : **Créer un benchmark** sous **Le vôtre** dans un nouvel instantané, **Écrire vos propres questions** sur une page **Instantanés** vide ou parmi les [Premiers pas](#first-steps) encore ouverts, et **Nouveau benchmark** dans [Recherche](#search).

**Méthode de notation** propose trois choix :

| Choix | Cas d’usage | Vérification des réponses |
| --- | --- | --- |
| **Réponses courtes** | La réponse est un mot, un nombre ou une lettre, comme `Paris`, `85` ou `B` | **Réponse courte** |
| **Réponses rédigées** | Vous demandez une dissertation, un résumé, une traduction ou un e-mail | **Réponse rédigée** |
| **Réponses JSON** | Un autre programme lira la réponse, ou vous voulez plusieurs valeurs à la fois | **Champs JSON** |

La première option convient à la plupart des questions. C’est celle qui demande le moins de travail, car Modelshot vérifie chaque réponse.

Ce choix ne détermine que la vérification de la première question. Vous pouvez changer la méthode de chaque question avec [Méthode de notation](#grading-method), qui propose aussi **Texte exact**.

**Import ou exemple** propose deux autres choix :

| Choix | Ce qui s’ouvre |
| --- | --- |
| **Coller des questions depuis un tableur** | Une page pour deux colonnes, la question et sa réponse, ou pour un fichier CSV. Voir [Importer depuis un tableur](#import-from-a-spreadsheet). Les questions sont vérifiées comme des réponses courtes. |
| **Modifier un exemple** | Un benchmark nommé **Everyday questions**, avec trois questions en anglais et leurs réponses. Lisez-les, remplacez-les par les vôtres, ou enregistrez-les telles quelles pour voir comment cela fonctionne. |

Pour coller des questions dont vous voulez juger les réponses vous-même, choisissez d’abord **Réponses rédigées**, puis **Coller depuis un tableur** dans le formulaire qui s’ouvre. La seconde colonne contient alors les critères d’une bonne réponse.

**Retour** mène à la liste des benchmarks. Si vous avez un brouillon non enregistré, il apparaît à la place de cette page. Enregistrez-le ou quittez-le avant d’en commencer un autre.

Dans le terminal, `modelshot benchmark new --out quiz.json` écrit une feuille de questions à remplir avec votre propre éditeur de texte.

### Éditeur de benchmark

Modifie le nom, les questions, les réponses attendues et les méthodes de notation d’un benchmark. Rien n’est envoyé à un modèle.

Suivez ces étapes une fois avec l’exemple. Elles n’entraînent aucun frais.

1. Sur la page **Benchmarks**, choisissez **Nouveau benchmark**, puis **Réponses courtes**.
2. Saisissez un **Nom**, par exemple `Delivery desk`.
3. Dans **Question**, collez le premier texte ci-dessous. Dans **Bonne réponse**, saisissez `Wednesday`.
4. Dans **Tester une réponse**, saisissez `The answer is: wednesday.` Le résultat est **Correcte. Tous les points.**
5. Choisissez **Ajouter une question**. Collez le second texte ci-dessous, et saisissez `135` comme bonne réponse.
6. Choisissez **Enregistrer le benchmark**. S’il manque quelque chose, la page [l’indique et vous y mène](#save-a-benchmark).
7. Choisissez **Utiliser pour un instantané**. Sélectionnez **Simulation** comme fournisseur et **Toutes correctes** sous **Réponses simulées**. Choisissez ensuite **Prendre l’instantané**. C’est gratuit et rien n’est envoyé. Toutes les réponses sont justes, car la simulation copie les vôtres. Cela prouve que le benchmark fonctionne, pas que vos réponses sont justes.
8. Pour mesurer un modèle réel, prenez un autre instantané avec un autre [fournisseur](#provider). Les questions s’affichent avant tout envoi.

La première question :

```
A parcel leaves on Friday and arrives 3 working days later.
The day it leaves does not count.
Saturday and Sunday are not working days.
On which weekday does it arrive?
```

La seconde question :

```
Ana orders 3 chairs at 40 euros each. Delivery costs 15 euros.
What does she pay in euros? Give the number without the unit.
```

La page s’appelle **Nouveau benchmark** quand vous en écrivez un, et **Modifier le benchmark** quand vous modifiez un benchmark existant. Elle comprend ces éléments :

| Élément | Fonction |
| --- | --- |
| **Nom** | Nomme le benchmark dans votre bibliothèque, dans un nouvel instantané et dans les résultats. |
| **Questions** | Une ligne par question. Choisissez une ligne pour l’ouvrir ou la fermer. Son nom est la première ligne de la question. |
| **Monter** | La flèche d’une ligne déplace la question d’une place vers le haut. Un instantané pose les questions dans cet ordre. |
| **Supprimer** | La croix d’une ligne supprime la question. **Annuler la suppression**, sous la liste, la remet à sa place. Vous pouvez annuler plusieurs suppressions, en commençant par la dernière. |
| **Ajouter une question** | Ajoute une question vide à la fin et l’ouvre. Elle est vérifiée comme la question précédente. |
| **Coller depuis un tableur** | Ajoute [plusieurs questions à la fois](#import-from-a-spreadsheet). |
| **Plus d’options** | Contient [Version et crédits](#version-and-credits) et [les variantes d’une question](#question-versions). |

Dans le fichier, un nom peut contenir des lettres de A à Z, des chiffres, des traits d’union, des tirets bas et des points, 64 caractères au total. Vous pouvez saisir n’importe quel nom. S’il doit être écrit autrement, la ligne en dessous indique comment, par exemple **Le nom affiché sera « Historia-de-Espana ».** pour `Historia de España`.

Quand vous modifiez un benchmark d’au moins deux questions, chaque ligne a une case. Seules les questions cochées entrent dans la nouvelle version. **Tout sélectionner** et **Tout désélectionner** changent toutes les cases, et le compteur à côté, comme **3 sur 3 sélectionnées**, indique le résultat. Une question décochée reste dans le brouillon, sans vérification de ses erreurs. Un message indique combien de questions la nouvelle version omet. La version précédente conserve toutes les questions.

Un benchmark contient au maximum 50 questions. À partir de 50, les boutons d’ajout disparaissent.

Combien de questions faut-il prévoir ? Elles ont toutes le même poids : avec 2 questions, un échec coûte la moitié du score, et avec 20, il coûte 5 points sur 100. Quand vous [comparez deux instantanés](#interpreting-score-changes), moins de 6 questions ne peuvent jamais montrer qu’un écart est peu probable par le seul fait du hasard. Un intervalle pour l’écart en exige au moins 12. Prévoyez donc 12 questions ou plus.

> Un brouillon n’est pas enregistré tant que vous n’avez pas enregistré le benchmark. Il reste en place si vous consultez d’autres pages. Si vous choisissez **Retour** avec des modifications non enregistrées, la question **Supprimer les modifications non enregistrées ?** s’affiche. Choisissez **Continuer à écrire** pour poursuivre, ou **Supprimer le brouillon** pour y renoncer. Si vous fermez la fenêtre, Modelshot pose aussi la question. Voir [Fermeture de Modelshot](#closing-modelshot).

Dans le terminal, `modelshot benchmark edit NAME --out quiz.json` écrit les questions dans une feuille à modifier avec votre propre éditeur de texte, et `modelshot benchmark save quiz.json` l’enregistre.

### Question et réponse

Chaque question comprend un prompt, une réponse attendue et une explication facultative. Seul le prompt est envoyé au modèle.

**Question** est tout ce que le modèle reçoit, avec un [prompt système](#system-prompt) si vous en avez défini un. Le modèle ne sait rien de vous, de vos autres questions ni des exécutions précédentes. Une bonne question :

- Donne toutes les informations nécessaires, avec leurs unités.
- A une seule bonne réponse, que vous avez vérifiée vous-même.
- Indique comment arrondir, que faire en cas d’égalité, et sous quelle forme écrire la réponse.
- Ressemble au travail que vous voulez confier au modèle.
- Est assez difficile pour que certains modèles échouent. Si toutes les réponses sont justes, un meilleur modèle ne peut pas se distinguer.

Par exemple, `When does the parcel arrive?` est insuffisante, car le modèle ne sait pas quand le colis est parti. `A parcel leaves on Friday and arrives 3 working days later. On which weekday does it arrive?` permet une réponse.

Le nom du second champ dépend de la [méthode de notation](#grading-method) :

| Champ | Utilisé avec | Contenu |
| --- | --- | --- |
| **Bonne réponse** | **Réponse courte** | Uniquement la réponse, sur une ligne, comme `Wednesday` ou `135` |
| **Réponse exacte** | **Texte exact** | La réponse entière, lettre pour lettre |
| **Bonne réponse, en JSON** | **Champs JSON** | Un objet JSON, comme `{"city": "Paris"}` |
| **Exemple de réponse attendue (facultatif)** | **Réponse rédigée** | Un exemple qui aide la personne qui juge |

Modelshot compare chaque réponse à ce texte, sauf dans le dernier cas, où une personne décide. Si le texte est faux, des réponses justes paraissent fausses, et Modelshot ne peut pas le détecter. Refaites le calcul, ou demandez à une autre personne de vérifier.

**Explication (facultatif)** indique pourquoi la réponse est juste, comme `Monday is day 1, Tuesday is day 2, Wednesday is day 3.` Les résultats l’affichent sous la réponse attendue. Des mois plus tard, vous voyez ainsi pourquoi une réponse a échoué sans résoudre de nouveau la question. Si vous laissez ce champ vide, **L’auteur n’a pas donné d’explication.** s’affiche à la place.

Une question peut atteindre 96 Kio, une réponse 8 Kio et une explication 4 Kio. Un Kio vaut 1 024 octets. Une lettre simple occupe un octet et une lettre accentuée deux : 96 Kio font donc environ 98 000 lettres simples. Deux questions d’un benchmark ne peuvent pas être identiques.

> Quand vous lancez le benchmark, chaque question est envoyée au fournisseur choisi. La réponse et l’explication restent sur votre ordinateur, mais toute personne qui obtient le fichier du benchmark, un instantané pris avec lui ou un rapport complet de cet instantané peut les lire. N’y mettez ni noms, ni mots de passe, ni autres données privées.

Il y a une exception. Le [juge IA](#ai-judge), que vous lancez vous-même depuis la ligne de commande, envoie la question, la réponse du modèle, votre réponse et les critères au modèle qui juge.

Dans le terminal, la feuille de questions contient les champs `question`, `answer` et `explanation`. Voir [Commandes de benchmark](#benchmark-commands).

### Méthode de notation

Définit la façon de noter la réponse : réponse courte, texte exact, champs JSON ou réponse rédigée. Chaque question peut utiliser une méthode différente.

| Choix | Convient pour | Points |
| --- | --- | --- |
| **Réponse courte** | Un mot, un nombre ou une lettre, même après une longue explication | 1 ou aucun |
| **Texte exact** | Un code ou une formule fixe, quand la forme elle-même est testée | 1 ou aucun |
| **Champs JSON** | Plusieurs valeurs à la fois | 1 pour la forme et 1 pour chaque valeur juste |
| **Réponse rédigée** | Dissertations, résumés, traductions et autres textes libres | 1 pour chaque critère indiqué |

Les points d’une question sont divisés par le nombre de points possibles : toutes les questions ont donc le même poids. Un nouveau benchmark commence avec la méthode choisie sous [Nouveau benchmark](#new-benchmark), et une nouvelle question avec celle de la question précédente. Vérifiez votre choix avec [Tester une réponse](#test-an-answer).

**Réponse courte** lit la réponse finale du modèle. Le modèle peut l’annoncer, comme dans `The answer is: 42`, `Answer: 42`, `<answer>42</answer>` ou `\boxed{42}`. Les mêmes mots en espagnol, en français, en allemand, en portugais et en italien conviennent aussi, par exemple `Respuesta: 42`. Si le modèle n’annonce aucune réponse, celle-ci doit être seule sur la première ou la dernière ligne, ou dans une phrase qui ne dit rien d’autre ou ne fait que répéter la question, comme `So it is 42.` ou `The capital of France is Paris.` Ce que le modèle dit après sa réponse compte aussi. Une nouvelle réponse, comme `Corrected answer: 43`, remplace la précédente. S’il retire seulement sa réponse, ou s’il en donne deux sans dire laquelle est finale, aucune ne compte. Une réponse soumise à une condition, comme dans `If you count both days, the answer is 43`, ne compte que s’il n’y en a pas d’autre.

| Bonne réponse | Réponse du modèle | Résultat |
| --- | --- | --- |
| `Paris` | `It lies on the Seine. The answer is: paris.` | Juste |
| `Paris` | `Paris` | Juste |
| `Paris` | `**Answer:** Paris` | Juste |
| `Paris` | `Many people would say Paris` | Aucun point, la réponse n’est pas seule |
| `Paris` | `The answer is: Paris, France` | Aucun point, il y a un mot de plus |
| `42` | `$\boxed{42}$` | Juste, LaTeX signale ainsi une réponse |
| `42` | `The answer is: 42 or 43` | Aucun point, il y a deux réponses |
| `42` | `The answer is: 42. No, wait: 41` | Aucun point, le modèle retire sa réponse |
| `85` | `The answer is: 85.0` | Juste, les nombres sont égaux |
| `1000` | `The answer is: 1,000` | Juste, le séparateur de milliers ne compte pas |
| `10.5` | `The answer is: 10,5` | Juste, le signe décimal ne compte pas |
| `0.25` | `The answer is: 1/4` | Juste, les valeurs sont égales |
| `7` | `The answer is: seven` | Juste, les nombres en lettres sont acceptés jusqu’à vingt |
| `08:30` | `The answer is: 8:30` | Juste, le premier zéro ne compte pas |
| `08:30` | `The answer is: 8:30 AM` | Juste, c’est la même heure |
| `15 March 2024` | `The answer is: March 15, 2024` | Juste, c’est la même date |
| `Ana, Ben, Eva` | `The answer is: Ana, Ben and Eva` | Juste, c’est la même liste |
| `Velázquez` | `The answer is: Velazquez` | Aucun point, l’accent manque |

Les majuscules, un point final, le gras, les signes de LaTeX, le format d’un nombre et un `about` devant lui ne comptent pas. Les nombres sont comparés par leur valeur, donc `1/4` et `25%` sont justes pour `0.25`. Une valeur arrondie en est une autre, donc `0.33` n’est pas juste pour `1/3`. Les nombres écrits en lettres sont acceptés jusqu’à vingt : `seven` est juste pour `7`, mais `forty-two` ne l’est pas pour `42`. Les dates et les heures sont acceptées sous toute forme courante, donc `8:30 PM` est juste pour `20:30`. Si votre question en demande une, comme dans `Use the form YYYY-MM-DD.`, seule cette forme compte. `5/4/2024` peut tomber en avril ou en mai, et doit donc être écrite de la même façon. Les accents et les mots en trop comptent, et `1:25` n’est pas `85 minutes`. Précisez dans votre question la forme et la langue attendues. `1,234` et `1.234` dépassent mille dans certains pays et représentent un nombre décimal dans d’autres. Une réponse du modèle avec l’un ou l’autre est donc juste pour `1234` et pour `1.234`. Dans votre propre réponse, écrivez les milliers sans séparateur et les décimales avec un point. Si votre réponse est un nombre comme `1.234`, un message signale qu’il est lu comme un nombre décimal.

Pour les unités, les options et les phrases entières, votre question compte aussi :

| Question | Bonne réponse | Réponse du modèle | Résultat |
| --- | --- | --- | --- |
| `How many minutes does it take?` | `85` | `85 minutes` | Juste, la question nomme l’unité |
| `How long does it take?` | `85` | `85 minutes` | Juste, votre réponse n’a pas d’unité, donc le nombre décide |
| `How long does it take?` | `85 minutes` | `85` | Aucun point, la question ne nomme aucune unité |
| `A car drives 150 km in 2 hours. What is its speed?` | `75` | `75 mph` | Aucun point, la question utilise des kilomètres |
| `How long does it take?` | `85 minutes` | `1 hour 25 minutes` | Juste, c’est la même quantité |
| `How many minutes does it take?` | `85 minutes` | `1 hour 25 minutes` | Aucun point, la question demande des minutes |
| `Which one is a mammal? A) Shark B) Dolphin` | `B` | `Dolphin` | Juste, c’est le texte de l’option B |
| `Which one is a mammal? A) Shark B) Dolphin` | `B` | `A) Dolphin` | Aucun point, A est une autre option |
| `What is the capital of France?` | `Paris` | `The capital of France is Paris.` | Juste, la phrase répète la question |
| `Where is the key?` | `kitchen` | `in the kitchen` | Juste, les petits mots placés devant ne comptent pas |
| `What does print("Yes") show?` | `Yes` | `yes` | Aucun point, les majuscules comptent dans ce qu’affiche un programme |
| `Which version is installed?` | `3.10` | `3.1` | Aucun point, une version n’est pas un nombre décimal |
| `Solve x² − 5x + 6 = 0.` | `2, 3` | `x = 3 or x = 2` | Juste, l’ordre des solutions ne compte pas |

Nommez donc l’unité dans votre question, comme dans `How many minutes?` ou `Give the price in euros.` Si la question laisse l’unité ouverte, écrivez-la dans votre réponse, car sinon seul le nombre est vérifié. Écrivez les options sous forme de liste, chacune avec sa lettre ou son numéro, comme `A) Shark`.

**Demander au modèle de terminer par « The answer is: … »** ajoute une ligne après votre question : `End your reply with one line in this form: The answer is: X`. Le modèle sait alors où placer sa réponse, et peut s’expliquer avant. Laissez la case cochée, sauf si votre question le demande déjà. La ligne fait partie de la question : elle est envoyée, enregistrée et affichée dans l’aperçu. Elle est en anglais, même quand votre question ne l’est pas. La case est cochée dans une nouvelle question, et aussi dans une question que vous faites passer d’une autre méthode à **Réponse courte**.

**Texte exact** exige les mêmes caractères et rien d’autre, avec les mêmes majuscules, espaces et sauts de ligne. Pour `Wednesday`, la réponse `Wednesday` est juste. `wednesday`, `Wednesday.`, `"Wednesday"` et `It is Wednesday` n’obtiennent rien. Terminez votre question par une phrase comme `Reply with the weekday and nothing else.` Si votre texte commence ou finit par un espace ou une ligne vide, un message le signale, car la réponse du modèle doit les contenir aussi.

**Champs JSON** est destiné aux données. JSON est une façon d’écrire des valeurs nommées entre accolades, et chaque valeur nommée est un champ. Si la réponse est `{"chairs": 3, "total": 135}`, une réponse du modèle peut obtenir 3 points :

| Réponse du modèle | Points | Raison |
| --- | --- | --- |
| `{"total": 135, "chairs": 3}` | 3 sur 3 | L’ordre ne compte pas |
| `{"chairs": 3, "total": 120}` | 2 sur 3 | Une valeur est fausse |
| `{"chairs": 3, "total": "135"}` | 2 sur 3 | Un nombre entre guillemets est du texte, pas un nombre |
| `{"chairs": 3, "total": 135.0}` | 2 sur 3 | `135` et `135.0` sont considérés comme différents |
| `{"chairs": 3, "total": 135, "currency": "EUR"}` | 2 sur 3 | La forme a un champ de trop |
| `{"chairs": 3}` | 1 sur 3 | La forme et une valeur sont perdues |
| `The order is {"chairs": 3, "total": 135}` | 0 sur 3 | Il y a du texte autour de l’objet |

Trois accents graves autour de l’objet, que beaucoup de modèles ajoutent, font aussi perdre tous les points. Nommez donc les champs dans votre question et terminez-la par `Return only the JSON object, without a code block.` Le texte d’une valeur doit correspondre lettre pour lettre, majuscules comprises, et l’ordre à l’intérieur d’une liste compte. Votre réponse doit avoir de 1 à 12 champs. Leurs noms peuvent contenir jusqu’à 64 lettres de A à Z, chiffres, traits d’union, tirets bas et points.

**Réponse rédigée** ne donne pas de score automatique. Modelshot recueille les réponses, et vous notez ensuite chacune avec [Évaluer une réponse](#review-an-answer), ou avec le [juge IA](#ai-judge) depuis la ligne de commande. D’ici là, la réponse n’a pas de note et est exclue de la moyenne. Sous **Critères**, écrivez un critère par champ, comme `Names the two causes` ou `Has fewer than 100 words`. **Ajouter un critère** ajoute un champ, jusqu’à 12, et la croix en supprime un. Chaque critère peut atteindre 1 Kio. Écrivez des critères auxquels on peut répondre par oui ou par non, pour que deux personnes arrivent au même résultat.

Dans le terminal, le champ `rule` de la feuille de questions indique la méthode, avec `short`, `exact`, `json` ou `written`. `modelshot benchmark new --rule exact --out quiz.json` écrit une feuille avec cette règle. Avec `--from FILE`, la règle s’applique à toutes les questions du fichier.

### Tester une réponse

Note une réponse d’essai avec les mêmes règles qu’une exécution. Elle n’est ni envoyée ni enregistrée.

Ce champ existe pour chaque question que Modelshot vérifie lui-même. Il est absent avec **Réponse rédigée**. Le résultat apparaît quand votre propre réponse et la réponse à tester sont toutes deux remplies.

| Message | Signification |
| --- | --- |
| **Correcte. Tous les points.** | Cette réponse obtient tous les points. |
| **Aucun point. La réponse finale est différente.** | Modelshot a lu une réponse qui n’est pas la vôtre. Cherchez un mot en trop ou un accent manquant. |
| **Aucun point. Seule l’unité diffère.** suivi d’une consigne | Le nombre est le vôtre, mais une seule des deux réponses a une unité. Nommez l’unité dans votre question. |
| **Aucun point. Le modèle donne plusieurs réponses finales.** | Le modèle se corrige, comme dans `42. Actually, 41.`, et Modelshot ne peut pas déterminer quelle réponse compte. |
| **Aucun point. Le modèle doit donner uniquement la réponse, ou terminer par « The answer is: … ».** | La réponse est une phrase, et Modelshot ne peut pas déterminer quelle partie est la réponse. |
| **Aucun point. Le texte diffère, espaces et signes compris.** | Avec **Texte exact**, chaque caractère compte. |
| **Aucun point. Il faut un seul objet JSON avec exactement ces champs.** | Avec **Champs JSON**, il y a un autre texte, ou un champ manque ou est en trop. |
| **Points : 2 sur 3. total devrait valoir 135.** | Avec **Champs JSON**, cette valeur diffère. Les autres obtiennent leurs points. |

Voir [Méthode de notation](#grading-method) pour les points de chaque méthode.

Ne testez pas uniquement la réponse parfaite. Par exemple :

- Votre propre réponse avec une phrase complète autour.
- La réponse avec son unité, ou sans son accent.
- Une réponse fausse qui lui ressemble. Elle doit échouer.

Si une bonne réponse n’obtient aucun point, changez la question pour demander une forme plus claire, ou choisissez une autre méthode de notation.

Le champ accepte une réponse de plusieurs lignes : vous pouvez donc la coller telle que le modèle l’a écrite. Dans un benchmark avec [plusieurs variantes](#question-versions), votre réponse est comparée à celle de **Variante 1**.

Dans le terminal, utilisez `modelshot benchmark try FILE --question 3 --answer TEXT`.

### Sujet, niveau et ID

Étiquettes qui regroupent les questions dans les résultats. Elles ne sont pas envoyées au modèle et n’influent pas sur la notation.

Ouvrez **Sujet, niveau et ID** à la fin d’une question. Vous pouvez tout laisser tel quel. Ces champs sont utiles quand un benchmark contient des questions de types différents.

| Champ | Utilité | Au départ |
| --- | --- | --- |
| **Sujet** | Le domaine, comme `history`. Les résultats affichent le score et les écarts de chaque sujet. | `general` |
| **Compétence** | Ce que la question demande au modèle, comme `dates`. [Scores par compétence](#scores-by-skill) affiche une ligne par combinaison de sujet et de compétence. | `general` |
| **ID** | Le nom de cette question dans le fichier du benchmark et dans l’aperçu. Deux questions ne peuvent pas avoir le même. | `question-1`, `question-2`, etc. |
| **Niveau** | La difficulté que vous lui attribuez : 1 pour facile, 2 pour moyenne, 3 pour difficile. | 2 |

Donnez le même sujet, avec la même orthographe, aux questions qui vont ensemble. Deux ou trois sujets avec plusieurs questions chacun en disent plus que dix sujets avec une seule.

Le niveau n’est pas vérifié. Une question de niveau 3 vaut autant qu’une question de niveau 1. Dans un benchmark avec [plusieurs variantes de chaque question](#question-versions), les questions nouvelles de même sujet, de même compétence et de même niveau sont comparées comme un seul ensemble.

Changer un ID est rarement nécessaire. Une question garde son ID quand vous modifiez le benchmark. Si vous supprimez une question, une version ultérieure peut donner son ID à une autre. La liste des réponses affiche la première ligne d’une question et non son ID.

Le sujet, la compétence et l’ID peuvent contenir jusqu’à 64 lettres de A à Z, chiffres, traits d’union, tirets bas et points. Vous pouvez saisir n’importe quel texte. Si une étiquette doit être écrite autrement, la ligne sous le champ l’indique, par exemple **Enregistré sous la forme Historia-de-Espana.**

Dans le terminal, la feuille de questions contient les champs `topic`, `skill`, `level` et `id`.

### Importer depuis un tableur

Importe des questions et des réponses depuis deux colonnes d’une feuille de calcul ou depuis un fichier CSV. Le résultat s’affiche avant l’ajout des questions.

1. Dans votre tableur, sélectionnez deux colonnes : la question et sa bonne réponse. Une troisième colonne peut expliquer pourquoi la réponse est juste.
2. Copiez-les, puis collez-les dans le champ de cette page.
3. Vérifiez la liste sous **3 questions trouvées** (le nombre varie). Elle affiche les cinq premières.
4. Choisissez **Ajouter 3 questions**. Le bouton indique combien de questions seront ajoutées.

La page s’ouvre avec **Coller des questions depuis un tableur** quand vous commencez un benchmark, ou avec **Coller depuis un tableur** sous vos questions. Ce second bouton est absent dans un benchmark avec des [variantes de question](#question-versions). Un fichier CSV ouvert dans ce cas est refusé, car il ne contient qu’une variante de chaque question.

**Choisir un fichier CSV…** lit un fichier au lieu de coller du texte. CSV est un format de texte simple que tout tableur peut enregistrer. Les fichiers `.csv`, `.tsv` ou `.txt` conviennent, jusqu’à 1 Mio. Si votre programme propose le format CSV en UTF-8, choisissez-le pour conserver tous les accents. Un fichier Excel, Numbers ou OpenDocument ne peut pas être lu directement. Enregistrez-le d’abord au format CSV. Le texte du fichier apparaît dans le champ, où vous pouvez le corriger. Si vous y avez déjà saisi ou collé autre chose, ajoutez-le ou effacez-le d’abord. Jusque-là, aucun fichier n’est ouvert, car il remplacerait votre texte.

Lecture des lignes :

- Une ligne de la feuille de calcul correspond à une question. Les lignes vides sont ignorées, de même qu’une première ligne comme `sep=;`, que certains programmes écrivent pour Excel.
- Les colonnes sont séparées par des tabulations, des virgules ou des points-virgules, suivis ou non d’un espace. S’il y a une tabulation, c’est elle qui sépare, sauf si une virgule ou un point-virgule convient nettement mieux, par exemple parce que ce signe sépare les en-têtes ou, dans un fichier `.csv`, parce qu’il divise chaque ligne alors que la tabulation ne le fait pas. Sans tabulation, Modelshot retient le signe qui divise le plus grand nombre de lignes en deux ou trois colonnes.
- Une cellule qui contient le signe de séparation ou un saut de ligne doit être entre guillemets doubles. Les tableurs le font automatiquement.
- La première ligne est ignorée si ses deux premières cellules sont des en-têtes, comme `Question` et `Answer`, `Prompt` et `Expected`, ou `Pregunta` et `Respuesta`. Si les en-têtes placent la réponse en premier, comme `Answer` et `Question`, les deux colonnes sont échangées. Tout autre en-tête est pris pour une question : supprimez-le. Jusqu’à cinq lignes d’une seule cellule au-dessus des en-têtes, comme un titre, sont ignorées et comptées. Une virgule ou un point-virgule qui crée plus de cellules qu’il n’y a d’en-têtes appartient à une phrase : cette ligne est donc ignorée et comptée.
- Une première colonne qui ne fait que numéroter les questions est ignorée. Son en-tête est `No`, `Nr`, `#`, `ID` ou un mot semblable, ou bien chaque cellule sous un autre en-tête est vide ou contient un numéro comme `1` ou `q-1`. Sans en-têtes, elle doit numéroter les lignes, comme 1, 2 et 3. Le message est alors **La première colonne, « No », est ignorée. Si les questions en ont besoin, ajoutez-y son contenu.**
- Une troisième colonne est la raison pour laquelle la réponse est juste, quel que soit son en-tête. Avec un autre en-tête, comme `Options` ou `Topic`, le message est **La colonne « Options » est lue comme l’explication et n’est pas envoyée au modèle. Si les questions en ont besoin, intégrez-la à leur texte.**
- Deux colonnes peuvent être la réponse, comme `Solution` et `Answer`. La solution devient alors l’explication. Avec `Answer` et `Correct answer`, le choix est impossible : aucune ligne n’est donc reprise.
- Si une colonne avec un autre en-tête, comme `Topic` ou `Options`, se trouve avant la question ou entre la question et sa réponse, et contient des textes, aucune ligne n’est reprise non plus. Modelshot ne peut pas savoir si les questions en ont besoin. Il en va de même avec `Input`, `Question` et `Answer`. Intégrez ce texte aux questions et copiez de nouveau les colonnes.

Les nouvelles questions sont vérifiées comme la dernière question de votre brouillon, ou comme **Réponse courte** s’il n’y en a pas. Avec **Champs JSON**, la seconde colonne doit contenir des objets JSON. Avec **Réponse rédigée**, la seconde colonne contient les critères d’une bonne réponse.

Pour les réponses courtes, **Demander au modèle de terminer par « The answer is: … »** ajoute une ligne à chaque question, ce qui permet à Modelshot de trouver la réponse dans un long texte. Cette case est cochée au départ. Décochez-la si vos questions le demandent déjà. Voir [Méthode de notation](#grading-method).

| Message | Signification |
| --- | --- |
| **Chaque ligne doit contenir une question et sa réponse. Copiez les deux colonnes à la fois.** | Aucune question n’a été trouvée. Souvent, une seule colonne a été copiée. |
| **1 ligne sans question ou sans réponse est ignorée : « Capitale ? ».** | L’une des deux cellules est vide, ou la ligne est un titre au-dessus des en-têtes. Le message cite la première de ces lignes. |
| **1 ligne avec trop de colonnes ignorée. Copiez uniquement la question, la réponse et l’explication.** | Modelshot ne devine pas quelle colonne contient la réponse, ni si la question a besoin d’une autre colonne. Une cellule qui contient le signe de séparation doit être entre guillemets doubles. |
| **Un benchmark contient au maximum 50 questions. Les 50 premières sont ajoutées.** | Le reste est ignoré. Le nombre est plus petit si votre brouillon contient déjà des questions. |

L’ajout n’enregistre encore rien. Les questions figurent repliées dans votre liste, où vous pouvez les ouvrir et les modifier. Si le benchmark n’a pas de nom, il reçoit celui du fichier. Une question présente deux fois est ajoutée deux fois, et l’[enregistrement](#save-a-benchmark) indique ensuite lesquelles sont identiques. **Retour** revient sans rien ajouter et conserve votre texte. Le formulaire indique alors **3 questions collées ne sont pas encore ajoutées.** ou, pour un fichier, **3 questions du fichier ne sont pas encore ajoutées.** Choisissez **Afficher** pour y revenir ou **Supprimer** pour y renoncer. Le benchmark n’est pas enregistré tant que vous n’avez pas choisi. Si vous avez commencé par cette page, **Retour** demande confirmation avant la perte de votre texte.

Dans le terminal, `modelshot benchmark new --from FILE` lit un fichier CSV, et `modelshot benchmark new --from - --name NAME` les lignes que vous collez. Les deux enregistrent les questions dans votre bibliothèque. Avec `--out SHEET`, ils écrivent une feuille de questions que vous pouvez encore modifier.

### Variantes d’une question

Définit au moins trois variantes de chaque question, avec des données différentes. Chaque instantané répète une variante et en ajoute une autre, qui change.

La case **Écrire plusieurs variantes de chaque question** se trouve sous **Plus d’options**. Elle est décochée au départ et s’applique à tout le benchmark.

| Ce qui change | Case décochée | Case cochée |
| --- | --- | --- |
| À écrire pour chaque question | 1 variante | De 3 à 128 variantes |
| Posé par un instantané pour chaque question | 1 variante | 2 variantes |
| Identique à chaque nouveau test | Toutes les questions | Une variante de chaque question |
| Différent à chaque nouveau test | Rien | Une autre variante de chaque question |

Laissez-la décochée pour votre premier benchmark. Il y a moins à écrire, une exécution est plus courte, et vous comparez toujours des réponses aux mêmes questions.

Cochez-la si vous mesurez souvent le même modèle et voulez savoir si un bon score vaut aussi pour des questions qu’il ne vient pas de voir. Les résultats affichent alors deux scores. [Score des questions répétées](#replay-score) est celui de la variante répétée, et [Score des questions nouvelles](#fresh-score) celui de la variante qui change. En contrepartie, il y a plus à écrire et deux fois plus de requêtes : 10 questions en posent 20 dans chaque instantané.

Quand vous cochez la case, votre texte devient **Variante 1**, et chaque question reçoit deux autres variantes vides. **Ajouter une variante** en ajoute une. **Supprimer la variante** en supprime une immédiatement, sans possibilité de la récupérer, et est absent tant qu’une question n’en a que 3. Chaque variante a sa propre question, sa réponse et son explication. La méthode de notation, les critères, le sujet, la compétence, le niveau et l’ID sont communs. Avec **Champs JSON**, toutes les variantes doivent avoir les mêmes noms de champs.

Changez les données et gardez la même consigne. Par exemple, pour la question sur le colis qui arrive 3 jours ouvrés plus tard :

| Variante | Le colis part le | Bonne réponse |
| --- | --- | --- |
| **Variante 1** | Vendredi | `Wednesday` |
| **Variante 2** | Lundi | `Thursday` |
| **Variante 3** | Jeudi | `Tuesday` |

Gardez les variantes de même difficulté. Si l’une est plus difficile, le score varie sans que le modèle ait changé, et Modelshot ne peut pas le détecter.

La [graine](#seed) du premier instantané détermine la variante répétée. Ce n’est pas toujours **Variante 1**. Un [nouveau test](#recheck) la pose encore, et choisit pour l’autre une variante que l’instantané précédent n’a pas posée. Avec 3 variantes, celle qui change alterne entre les deux autres. Écrivez-en davantage pour une longue série.

Si vous décochez la case, seule **Variante 1** de chaque question est enregistrée. Les autres variantes restent dans le brouillon jusqu’à ce que vous enregistriez ou quittiez, au cas où vous changeriez d’avis.

Dans le terminal, `modelshot benchmark new --rotating --out quiz.json` écrit une feuille de questions avec des variantes.

### Version et crédits

Le numéro de version, ainsi que l’auteur, la source, la sélection et la licence d’un benchmark. Les crédits sont facultatifs tant que vous ne le partagez pas.

Ouvrez **Plus d’options** sous les questions pour les afficher.

**Version** est importante après une modification. Un score n’a de sens qu’avec les questions dont il est issu : chaque modification enregistrée reçoit donc sa propre version. Un nouveau benchmark commence par `1`. Quand vous en [modifiez](#preview-a-benchmark) un, Modelshot propose la prochaine version libre dans votre bibliothèque : `2` après `1`, `1.10` après `1.9` et `beta-2` après `beta`. Vous pouvez en saisir une autre. Elle peut contenir jusqu’à 64 lettres de A à Z, chiffres, traits d’union, tirets bas et points. Si elle doit être écrite autrement, la ligne en dessous l’indique avec **Écrite sous la forme**.

Les quatre crédits restent avec le benchmark, y compris quand vous le partagez :

| Champ | Contenu | Au départ |
| --- | --- | --- |
| **Auteur** | Qui a écrit les questions. Nommez aussi le premier auteur si vous avez copié quelque chose. | `Local author` |
| **Source des questions** | Un livre, un examen, une adresse web, ou la mention que vous les avez écrites vous-même | `Original` |
| **Licence** | Ce que les autres peuvent en faire, comme `Private` ou le nom d’une licence comme `CC BY 4.0` | `Private` |
| **Méthode de sélection** | Pourquoi ces questions et pas d’autres, comme `The ten we get most often` | `Manual` |

Ils ne changent rien à la façon dont un modèle est testé. Remplissez-les avant de partager le benchmark, et de préférence avant le premier instantané. Ils vous aident aussi quand vous rouvrez le fichier un an plus tard.

**Licence** est une mention, pas un verrou. Elle n’arrête aucune personne en possession du fichier. Modelshot ne peut pas savoir si vous avez le droit de partager un texte : vérifiez-le vous-même.

Quand vous modifiez un benchmark, les trois premiers crédits restent. **Méthode de sélection** devient `Manual selection or edit from SHA-256` suivi d’un long code. Ce code est la somme de contrôle de la version de départ, ce qui permet de savoir d’où provient la vôtre. Vous pouvez compléter ce texte ou écrire autre chose.

Aucun des quatre ne peut être vide, et chacun peut atteindre 4 096 octets, soit à peu près autant de caractères. Ils ne contiennent pas de sauts de ligne. Un saut de ligne collé devient un espace. L’[aperçu](#preview-a-benchmark) affiche l’auteur et la licence sous le nom, et les deux autres sous **Source et vérification**.

Cette partie contient aussi la case pour les [variantes d’une question](#question-versions). Ce sont des variantes d’une même question à l’intérieur du même benchmark, sans rapport avec le numéro de version.

Dans le terminal, la feuille de questions contient les champs `version`, `author`, `source`, `license` et `selection`.

### Enregistrer un benchmark

Vérifie le benchmark et l’enregistre dans votre bibliothèque. S’il manque quelque chose, Modelshot indique le problème et mène au champ concerné.

Le bouton en haut de la page est **Enregistrer le benchmark** pour un nouveau benchmark et **Enregistrer la nouvelle version** pour un benchmark modifié. Si tout est rempli, l’[aperçu](#preview-a-benchmark) du benchmark terminé s’ouvre avec le message **Enregistré dans votre bibliothèque.** Vous pouvez alors l’utiliser dans un nouvel instantané.

S’il manque quelque chose, une ligne en haut donne le nombre de problèmes et nomme le premier. Par exemple : **3 problèmes à corriger avant l’enregistrement. Nom. Donnez un nom au benchmark.** Chaque champ à compléter a un contour rouge avec un message en dessous, et sa question porte un signe d’avertissement dans la liste. Le premier est prêt pour la saisie. Une fois le champ correct, son message disparaît, et **Aller au problème** mène au suivant. Quand la ligne indique **Il ne manque plus rien.**, choisissez de nouveau le bouton.

| Message | Que faire |
| --- | --- |
| **Donnez un nom au benchmark.** | Saisissez un nom. |
| **Utilisez au moins une lettre de A à Z ou un chiffre.** | Un nom, un sujet, une compétence ou un ID ne contient que des signes ou des lettres que le fichier ne peut pas contenir. Ajoutez une lettre simple ou un chiffre. |
| **Écrivez la question.** | Une question est vide. Remplissez-la ou supprimez-la. |
| **Même contenu que la question 1.** | Deux questions sont identiques. Modifiez-en ou supprimez-en une. |
| **Cette variante en répète une autre de la même question.** | Changez les données dans l’une des variantes. |
| **Ajoutez la bonne réponse.** | Seule une question que vous jugez vous-même peut s’en passer. |
| **Cette réponse ne peut pas être vérifiée comme réponse courte.** suivi d’une consigne | La réponse contient un saut de ligne, ou uniquement des signes que la vérification ne compare pas. Écrivez-la sur une seule ligne, ou utilisez une autre [méthode de notation](#grading-method). |
| **Une réponse courte contient jusqu’à 500 caractères. Pour une réponse plus longue, choisissez « Texte exact ».** | Raccourcissez la réponse, ou utilisez [Texte exact](#grading-method). |
| **La virgule peut indiquer les milliers ou les décimales. Écrivez le nombre sans virgule, ou avec un point pour les décimales.** | `1,234` peut se lire de deux façons. Écrivez `1234` ou `1.234`. |
| **Écrivez uniquement la réponse, sans « The answer is ».** | Ces mots signalent la réponse dans le texte du modèle et ne peuvent donc pas en faire partie. |
| **2 questions collées ne sont pas encore ajoutées.** | Vous avez quitté la page [Importer depuis un tableur](#import-from-a-spreadsheet) sans les ajouter. **Afficher** y revient. **Supprimer** y renonce. |
| **Écrivez la réponse en JSON, par exemple {"city": "Paris"}.** | Vérifiez les accolades, les guillemets et les virgules. |
| **Le même champ figure deux fois. Gardez-en un seul.** | Deux champs portent le même nom, et un seul pourrait compter. |
| **Utilisez de 1 à 12 champs.** | Supprimez-en quelques-uns, ou demandez-les dans une seconde question. |
| **Renommez le champ** suivi d’une consigne | Un nom de champ contient un espace, un accent ou un autre signe, ou est trop long. |
| **Le nombre dans** un champ **est trop long pour être comparé exactement. Mettez-le entre guillemets.** | Écrivez-le comme du texte, et demandez aussi du texte au modèle. |
| **Utilisez les mêmes noms de champs dans chaque variante.** | Comparez-les à ceux de **Variante 1**. |
| **Écrivez de 3 à 128 variantes de cette question.** | La question a trop peu ou trop de [variantes](#question-versions). Choisissez **Ajouter une variante**, ou supprimez-en quelques-unes. |
| **Ajoutez un critère.** | Un critère est vide. Remplissez-le, ou supprimez-le avec sa croix. |
| **La question 1 a le même ID.** | Changez l’un des deux sous [Sujet, niveau et ID](#topic-level-and-id). |
| **Sélectionnez au moins une question.** | Toutes les cases sont décochées. Cochez-en une. |
| **Ajoutez une question.** | La liste est vide. Choisissez **Ajouter une question**. |
| **Un benchmark contient au maximum 50 questions. Supprimez-en quelques-unes.** | Écrivez le reste dans un second benchmark. |
| **Donnez-lui une version, par exemple 1.** | La version est vide, ou ne contient ni lettre simple ni chiffre. |
| **Votre bibliothèque contient déjà cette version. Écrivez-en une autre.** | Un benchmark avec ce nom et cette version existe. Changez l’un des deux. |
| **Remplissez les quatre crédits, chacun sur une seule ligne.** | L’un des [quatre crédits](#version-and-credits) est vide ou dépasse 4 096 octets. |
| **Raccourcissez** suivi d’une taille | Un texte est trop long. Les tailles maximales sont de 96 Kio pour une question, 8 Kio pour une réponse, 4 Kio pour une explication et 1 Kio pour un critère. |

Deux autres messages peuvent s’afficher en rouge au-dessus de la page. **le fichier de benchmark dépasse 4 Mio** signifie que le benchmark entier contient trop de texte, soit environ quatre millions de caractères : divisez-le en deux. **des données qui contiennent la clé d’un fournisseur** signifie que l’une de vos clés API se trouve dans le texte. Supprimez-la.

L’enregistrement écrit un fichier dans le dossier `benchmarks` de votre [dossier de données](#data-folder). Il contient en clair les questions, les réponses, les explications, les critères, les étiquettes et les crédits. Le texte saisi dans [Tester une réponse](#test-an-answer) n’y figure pas, pas plus que les questions décochées.

Une version enregistrée ne change jamais. **Enregistrer la nouvelle version** écrit un second fichier à côté du premier, même si vous n’avez rien modifié. Si la version précédente utilisait [Réponse courte (BBEH v1)](#grading), la nouvelle suit la règle actuelle des réponses courtes, et une ligne au-dessus des questions l’indique. Si le formulaire d’un nouvel instantané utilisait la version précédente, il prend la nouvelle, et le message est **Enregistré dans votre bibliothèque. « Nouvel instantané » utilise maintenant cette version.** Vos instantanés gardent les questions avec lesquelles ils ont été pris.

Des instantanés pris avec deux versions différentes ne peuvent pas être comparés, même si la modification est minime, comme un crédit. Corrigez donc vos questions avant de commencer une longue série. Voir [Instantanés non comparables](#two-snapshots-cannot-be-compared).

Modelshot vérifie la forme de ce que vous avez écrit. Il ne peut pas détecter une réponse fausse ou une question peu claire. Lisez chaque question dans l’aperçu comme si vous étiez le modèle. Pouvez-vous répondre à partir du seul texte, et votre réponse est-elle celle qui figure en dessous ?

Dans le terminal, `modelshot benchmark check FILE` énumère tout ce qui manque, et `modelshot benchmark save FILE` enregistre le benchmark.

## Paramètres et outils

### Page Paramètres

Définit l’apparence et le démarrage de l’application. Ces paramètres n’ont pas d’effet sur les instantanés ni sur les requêtes.

Pour l’ouvrir, choisissez **Paramètres** vers le bas de la barre latérale, ou appuyez sur Ctrl et `,`. Sur un Mac, appuyez sur Commande au lieu de Ctrl.

Chaque modification s’applique immédiatement et est enregistrée pour le prochain démarrage. Il n’y a pas de bouton d’enregistrement, comme l’indique la note à côté du titre : **Enregistrés à chaque modification**.

| Paramètre | Effet |
| --- | --- |
| **Langue** | La langue des menus, des explications et des résultats. Voir [Langue](#language). |
| **Taille du texte** | La taille du texte et des commandes. Voir [Taille du texte](#text-size). |
| **Thème** | Couleurs claires ou sombres. Voir [Thème](#theme). |
| **Barre latérale** | Noms ou icônes seules au bord gauche. Voir [Barre latérale](#sidebar). |
| **Réduire les animations** | Supprime les fondus et les glissements. Voir [Réduire les animations](#reduce-motion). |
| **Page de démarrage** | La page affichée au démarrage. Voir [Page de démarrage](#startup-page). |
| **Restaurer la taille de la fenêtre** | Ouvre la fenêtre avec sa dernière taille. Voir [Restaurer la taille de la fenêtre](#restore-window-size). |
| **Visite guidée** | **Suivre la visite guidée** présente l’application sur un exemple simulé. Voir [Visite guidée](#guided-tour). |
| **Premiers pas** | Affiche ou masque la liste d’introduction sur la page Instantanés. Voir [Premiers pas](#first-steps). |
| **Dossier de données** | Indique l’emplacement de vos fichiers. **Copier le chemin** copie cet emplacement, pour le coller dans un gestionnaire de fichiers ou un terminal. Voir [Dossier de données](#data-folder). |

**Rétablir les valeurs par défaut**, en haut à droite, ramène l’apparence et le démarrage de l’application à leur état initial. Voir [Rétablir les valeurs par défaut](#restore-defaults).

Le fournisseur, le modèle et les options d’une exécution ne figurent pas sur cette page. Vous les choisissez dans le formulaire d’un [nouvel instantané](#new-snapshot), où **Définir par défaut** enregistre certains d’entre eux. Voir [Définir par défaut](#save-defaults). Les commandes du terminal n’utilisent pas les paramètres de cette page.

Pendant une exécution que vous avez lancée, **Paramètres** et **Outils** attendent qu’elle se termine. Vous pouvez tout de même changer la taille du texte au clavier. Une exécution planifiée ne bloque pas la page.

Si un cadre rouge indique **Ces paramètres sont valables jusqu’à la fermeture de Modelshot. Ils n’ont pas pu être enregistrés**, le reste de la ligne en donne la raison, comme un disque plein ou une autorisation manquante. Corrigez le problème, puis changez de nouveau un paramètre quelconque.

Dans le terminal, `modelshot config` affiche et change les valeurs par défaut d’une exécution. Les autres paramètres ne concernent que l’apparence de la fenêtre.

### Langue

La langue de l’application : anglais, espagnol, français, allemand, portugais ou italien. Modelshot démarre en anglais sur tout ordinateur, quelle que soit la langue de votre système.

Pour en choisir une autre, ouvrez **Paramètres** et sélectionnez-la dans la liste à côté de **Langue**, sous **Apparence**. Tant que vous n’avez pas d’instantané, les six langues figurent aussi en bas de la page **Instantanés**. Chacune est désignée par son propre nom, ce qui permet de la reconnaître sans comprendre le reste de la page. Le changement est immédiat.

Ce choix change les menus, les boutons, les explications, les messages et le format des dates et des nombres. Dans un champ numérique, comme **Température**, vous pouvez saisir une virgule ou un point avant les décimales. Les éléments suivants ne changent pas :

- Ce qu’un modèle reçoit. Une question formulée autrement est une autre question, et vous ne pourriez plus comparer ses réponses aux précédentes.
- Les questions, les réponses, les évaluations et les noms, qui restent dans la langue où ils ont été écrits.
- Les instantanés et les fichiers exportés, dont les remarques sont en anglais. Un fichier a ainsi le même sens sur tout ordinateur.

Pour interroger un modèle dans votre propre langue, [écrivez un benchmark](#new-benchmark) dans cette langue.

Dans le terminal, tout est en anglais, pour qu’un script lise les mêmes mots sur tout ordinateur. Aucune commande ne permet de changer la langue.

### Taille du texte

Ajuste la taille du texte et des commandes de 80 % à 200 %. La valeur par défaut est de 110 %.

Agrandissez le texte si vous devez vous pencher pour le lire. Tout le reste s’agrandit en proportion.

Choisissez la taille sous **Apparence** dans **Paramètres** :

- **Automatique** choisit une taille selon la hauteur de l’écran. Cette option est désactivée par défaut. Si vous décochez la case, la taille reste à la valeur affichée.
- Les boutons moins et plus changent la taille par paliers de 10 %. Ils désactivent aussi **Automatique**.

Vous pouvez changer la taille sur toutes les pages, y compris pendant une exécution :

| Action | Commande |
| --- | --- |
| Changer la taille par paliers | Ctrl et la molette de la souris, ou pincement sur un pavé tactile |
| Agrandir le texte | Ctrl et `+` |
| Réduire le texte | Ctrl et `-` |
| Revenir à 110 % | Ctrl et `0` |

Sur un Mac, appuyez sur Commande au lieu de Ctrl. Après chaque changement, la nouvelle taille s’affiche un moment en haut de la fenêtre.

Avec **Automatique**, la taille dépend de la hauteur de l’écran, dans les unités qu’utilise votre système. Sur un écran dont le système agrandit l’affichage, ce nombre est inférieur au nombre de pixels.

| Hauteur de l’écran | Taille |
| --- | --- |
| Moins de 800 | 110 % |
| De 800 à 1 299 | 120 % |
| De 1 300 à 1 899 | 140 % |
| 1 900 ou plus | 160 % |

L’écran pris en compte est celui sur lequel la fenêtre s’est ouverte. Si vous déplacez la fenêtre vers un autre écran et que le texte n’y convient pas, choisissez une taille vous-même. Si le système n’indique pas l’écran, **Automatique** équivaut à 120 %.

Un grand texte demande plus de place. Dans une petite fenêtre, la barre latérale passe aux icônes, et si la place manque encore, des barres de défilement donnent accès au reste de la page. Pour garder un grand texte et les noms dans la barre latérale, élargissez la fenêtre.

Dans le terminal, la taille est celle de votre terminal : aucune commande n’existe pour cela.

### Thème

Définit le mode clair, le mode sombre ou celui du système d’exploitation.

| Choix | Affichage |
| --- | --- |
| **Système** | Le mode clair ou sombre de Windows ou de macOS, même quand il change. C’est le choix par défaut. |
| **Clair** | Texte sombre sur une page claire. |
| **Sombre** | Texte clair sur une page sombre. |

Sous Linux, l’application ne reçoit pas le mode du système : **Système** y correspond toujours aux couleurs claires. Choisissez **Sombre** vous-même si vous le souhaitez.

Le changement est immédiat et conservé pour le prochain démarrage. Il peut se faire à trois endroits :

- **Paramètres**, sous **Apparence**.
- **Outils**, également sous **Apparence**.
- La [recherche](#search), où les trois choix s’appellent **Thème du système**, **Thème clair** et **Thème sombre**.

Dans le terminal, les couleurs sont celles de votre terminal : aucune commande n’existe pour cela.

### Barre latérale

Affiche la barre latérale avec les noms et les icônes, ou avec les icônes seules pour laisser plus de place à la page.

| Choix | Affichage |
| --- | --- |
| **Automatique** | Noms et icônes tant que la fenêtre a assez de place, icônes seules dans une fenêtre étroite. C’est le choix par défaut. |
| **Icônes seules** | Toujours les icônes seules. |

**Réduire la barre latérale**, le bouton à côté du nom Modelshot, choisit **Icônes seules**. **Développer la barre latérale**, au-dessus des icônes, revient à **Automatique**. Ctrl et B font de même. Sur un Mac, appuyez sur Commande au lieu de Ctrl. Le choix est conservé après un redémarrage.

Avec **Automatique**, une plus grande [taille du texte](#text-size) et ce guide affiché à côté de la page prennent aussi de la place. Les noms peuvent donc disparaître sans que vous ayez changé la fenêtre. Pour les réafficher, élargissez la fenêtre, choisissez un texte plus petit ou fermez le guide. En attendant, le bouton n’est pas affiché, et Ctrl et B choisissent **Automatique** et indiquent ce qu’il faut faire.

Quand seules les icônes sont affichées :

- Survolez une icône pour lire son nom.
- Les flèches pour [revenir en arrière et avancer](#back-and-forward) ne sont pas affichées. Les touches et les boutons de la souris fonctionnent toujours.
- La liste **Récents** de vos derniers instantanés se réduit à l’instantané ouvert. La [Page Instantanés](#snapshots-page) les contient toujours tous.
- Une [planification](#active-schedule) active est signalée par un point sur son icône.

Choisissez **Icônes seules** si vous voulez une page large pour de longues réponses et connaissez déjà les icônes.

Dans le terminal, il n’y a ni barre latérale ni commande correspondante.

### Réduire les animations

Désactive les transitions, comme le glissement des interrupteurs et le fondu des panneaux. Option désactivée par défaut.

Activez-la si les mouvements à l’écran vous fatiguent ou vous gênent. Les éléments changent alors d’un coup, et les carrés qui montrent la progression d’une exécution ne clignotent plus.

Rien d’autre ne change. Modelshot ne lit pas l’option équivalente de votre système d’exploitation : activez celle de Modelshot séparément, même si vous utilisez déjà celle du système.

Dans le terminal, rien n’est animé : aucune commande n’existe pour cela.

### Page de démarrage

La page que Modelshot ouvre au démarrage.

| Choix | Usage principal |
| --- | --- |
| **Instantanés** | Lire et comparer des résultats précédents. C’est le choix par défaut. |
| **Nouvel instantané** | Interroger tout de suite un modèle. Seul le formulaire s’ouvre. Rien n’est envoyé avant que vous lanciez vous-même une exécution. |
| **Benchmarks** | Écrire ou modifier vos propres questions. |

Le choix s’applique à partir du prochain démarrage. La page actuelle reste ouverte.

Si vous démarrez Modelshot en ouvrant un fichier, ce fichier s’affiche à la place de la page de démarrage.

Dans le terminal, chaque commande va directement à son résultat : il n’y a pas de page de démarrage.

### Restaurer la taille de la fenêtre

Ouvre la fenêtre avec la taille qu’elle avait à la fermeture de Modelshot. Option activée par défaut.

Modelshot enregistre la largeur, la hauteur et le fait que la fenêtre occupait ou non tout l’écran. Il n’enregistre pas la position, car c’est votre système qui place la fenêtre. Si la dernière taille ne tient pas sur l’écran, la fenêtre s’ouvre en plus petit.

Si vous désactivez cette option, la taille enregistrée est supprimée. Chaque démarrage utilise ensuite la taille initiale habituelle, large et adaptée à votre écran.

Désactivez-la par exemple si vous partagez un ordinateur ou passez souvent d’un grand écran à un petit.

Dans le terminal, votre terminal gère sa propre fenêtre : aucune commande n’existe pour cela.

### Rétablir les valeurs par défaut

Rétablit les paramètres d’apparence et de démarrage. Les instantanés, les benchmarks et les clés API ne sont pas concernés.

Le bouton se trouve en haut à droite de **Paramètres**. Il agit immédiatement, sans demander confirmation. Le message **Valeurs par défaut de l’interface rétablies.** le confirme. Aucun bouton ne permet d’annuler, mais vous pouvez choisir de nouveau chaque paramètre.

| Paramètre rétabli | Valeur |
| --- | --- |
| [Langue](#language) | Anglais |
| [Taille du texte](#text-size) | 110 % |
| [Thème](#theme) | **Système** |
| [Barre latérale](#sidebar) | **Automatique** |
| [Réduire les animations](#reduce-motion) | Désactivé |
| [Page de démarrage](#startup-page) | **Instantanés** |
| [Restaurer la taille de la fenêtre](#restore-window-size) | Activé |
| [Premiers pas](#first-steps) | Affichés jusqu’au cinquième instantané ou jusqu’à ce que chaque étape soit terminée |
| Largeur de la liste des réponses | La largeur initiale |

Le bouton n’a pas d’effet sur vos instantanés et vos benchmarks, la [référence](#baseline) épinglée, vos [modèles enregistrés](#saved-models), vos [profils de paramètres](#settings-profiles), une clé conservée, ni sur ce que [Définir par défaut](#save-defaults) a enregistré.

Pour ramener le formulaire d’un nouvel instantané à ses valeurs initiales, changez-les dans ce formulaire et choisissez de nouveau **Définir par défaut**.

Dans le terminal, `modelshot config --reset` rétablit les valeurs par défaut d’une exécution. Aucune commande ne concerne l’apparence de la fenêtre.

### Menu Outils

Actions qui ne dépendent d’aucune page : ouvrir un fichier, lancer la visite guidée, créer l’exemple hors ligne, reconstruire l’index et changer le thème.

Choisissez **Outils** en bas de la barre latérale.

| Élément | Fonction |
| --- | --- |
| **Ouvrir un instantané…** | Ouvre un instantané depuis n’importe quel dossier, comme Ctrl et O. Vous pouvez aussi choisir ici un fichier de benchmark. Voir [Ouvrir un fichier d’instantané](#open-a-snapshot-file). |
| **Suivre la visite guidée** | Présente les parties principales de l’application en une minute environ, sur un exemple simulé. Voir [Visite guidée](#guided-tour). |
| **Lancer l’exemple hors ligne** | Crée deux instantanés simulés et les ouvre dans une comparaison. |
| **Reconstruire l’index** | Relit chaque instantané enregistré et crée une nouvelle liste. Voir [Reconstruire l’index](#rebuild-index). |
| **Système**, **Clair**, **Sombre** | Choisissent les couleurs. Voir [Thème](#theme). |
| **Raccourcis clavier** | Affiche la liste des touches. Voir [Raccourcis clavier](#keyboard-shortcuts). |
| **À propos de Modelshot** | Affiche la version, le copyright et la licence de Modelshot. **Licence et code source** ouvre sa page GitHub dans votre navigateur. **Licence de la police** ouvre la licence de la police de caractères utilisée à l’écran. |

**Lancer l’exemple hors ligne** ne demande ni compte, ni clé API, ni connexion au réseau. Ses deux instantanés ont 12 questions chacun. Le premier ne contient que des réponses correctes, le second en contient quelques-unes de fausses, ce qui montre à quoi ressemble une perte. Les questions sont les mêmes à chaque fois.

Chaque exemple est enregistré dans son propre dossier à l’intérieur de `examples`, dans votre [dossier de données](#data-folder). Il n’est pas ajouté à vos instantanés enregistrés. Pour consulter plus tard l’un de ses fichiers, choisissez **Ouvrir un instantané…**. Vous pouvez supprimer ces dossiers à tout moment.

L’exemple a sa propre [référence](#baseline). Elle disparaît quand vous passez à une autre page de la barre latérale ou ouvrez un autre instantané. Si vous aviez épinglé une référence, elle est alors rétablie.

Pendant une exécution que vous avez lancée, le menu attend qu’elle se termine. Une exécution planifiée ne le bloque pas.

Dans le terminal, chaque élément est une commande distincte, comme `modelshot manual`, `modelshot paths` ou `modelshot --version`.

### Raccourcis clavier

Raccourcis pour ouvrir des pages, parcourir les résultats et changer la taille du texte. Aucun raccourci ne lance d’exécution ni ne donne d’autorisation.

Pour afficher la liste dans l’application, choisissez **Outils** et **Raccourcis clavier**, ou appuyez sur Ctrl et `/`. Sur un Mac, appuyez sur Commande au lieu de Ctrl.

| Partout | Touches |
| --- | --- |
| Nouvel instantané | Ctrl et N |
| Rechercher partout | Ctrl et F, ou Ctrl et K |
| Instantanés | Ctrl et 1 |
| Benchmarks | Ctrl et 2 |
| Planification | Ctrl et 3 |
| Marketplace | Ctrl et 4 |
| Ouvrir un fichier d’instantané | Ctrl et O |
| Revenir en arrière, avancer | Alt et Flèche gauche, Alt et Flèche droite |

| Lecture des résultats | Touches |
| --- | --- |
| Synthèse, Réponses ou le dernier onglet | 1, 2 ou 3 |
| Réponse suivante | Flèche bas ou J |
| Réponse précédente | Flèche haut ou K |
| Se déplacer dans la carte des réponses | Les quatre flèches |
| Ouvrir la réponse sélectionnée dans la carte | Entrée |

| Interface | Touches |
| --- | --- |
| Élément suivant | Tab |
| Élément précédent | Maj et Tab |
| Activer l’élément sélectionné | Espace |
| Faire défiler une page | Pg préc, Pg suiv, Début ou Fin |
| Texte plus grand, plus petit ou par défaut | Ctrl et `+`, `-` ou `0` |
| Texte plus grand ou plus petit | Ctrl et la molette de la souris |
| Réduire ou développer la barre latérale | Ctrl et B |
| Paramètres | Ctrl et `,` |
| Fermer un panneau | Échap |
| Afficher la liste des raccourcis | Ctrl et `/` |

| Aide | Touches |
| --- | --- |
| Aide sur l’élément actif ou sur la page | F1 |
| Aide sur un élément | Ctrl et un clic sur cet élément |

Un contour marque l’élément sélectionné au clavier. Si vous maintenez Ctrl un moment, tous les éléments qui ont une explication sont entourés. Voir [Aide contextuelle](#contextual-help).

Remarques :

- Les touches 1, 2, 3, J et K n’ont aucun effet pendant la saisie dans un champ. Les flèches haut et bas parcourent tout de même la liste des réponses pendant une recherche dans celle-ci.
- La ligne entre la liste des réponses et la réponse est aussi un élément. Atteignez-la avec Tab, puis appuyez sur la flèche gauche ou droite pour changer la largeur de la liste. Vous pouvez aussi la faire glisser. Un double clic rétablit la largeur initiale.
- Pour [revenir en arrière et avancer](#back-and-forward) sur un Mac, appuyez sur Commande et une flèche. Dans un champ, ces touches déplacent le curseur.
- Sur un Mac, Commande et W ferment la fenêtre, et Commande et M la placent dans le Dock.
- Les touches du premier tableau, et celles pour **Paramètres** et pour la liste des raccourcis, sont inactives pendant une exécution que vous avez lancée. Elles le sont aussi quand le formulaire **Évaluer la réponse**, une boîte de dialogue de fichier, la recherche ou une autre boîte de dialogue est ouverte, et quand ce guide est affiché en panneau par-dessus la page. Ctrl et B sont inactives dans les mêmes cas, sauf pendant une exécution.
- Un raccourci dépend du caractère que la touche produit, quelle que soit la disposition du clavier. Sur un clavier espagnol, Ctrl et `/` correspond à Ctrl, Maj et 7. Avec un autre alphabet, comme le grec ou le russe, c’est la touche placée au même endroit que sur un clavier américain qui compte.
- Les touches 1 à 4 et 0 comptent comme des chiffres même là où il faut Maj pour les saisir, comme en France. Si l’une d’elles produit `+`, `-` ou `/`, comme en Tchéquie, utilisez le pavé numérique pour ce signe.
- Pendant la [visite guidée](#guided-tour), les flèches gauche et droite changent d’étape et Échap y met fin.

Dans le terminal, le seul raccourci est Ctrl et C, qui arrête une exécution proprement.

### Reconstruire l’index

Relit tous les fichiers d’instantané et recrée l’index utilisé par la liste des instantanés. Les instantanés ne sont pas modifiés.

La liste suit le dossier `snapshots` tant que l’application est ouverte, y compris les instantanés enregistrés par une commande dans un terminal. Reconstruisez l’index dans deux cas :

- La liste ne correspond toujours pas aux fichiers présents sur le disque.
- La page Instantanés affiche **Index indisponible. Les fichiers locaux sont lus directement.** L’index est endommagé ou ne peut pas être ouvert. La liste fonctionne toujours, mais peut être plus longue à charger.

Choisissez **Outils**, puis **Reconstruire l’index**. Avec des fichiers nombreux ou volumineux, l’opération peut prendre un certain temps. À la fin, l’un de ces deux messages s’affiche :

- **Les fichiers d’instantané ont été relus et l’historique a été reconstruit.** La liste est à jour.
- **Les fichiers d’instantané ont été relus. L’index n’a pas pu être écrit : ils sont donc relus à chaque fois.** La liste est exacte, mais il est impossible d’écrire dans le [dossier de données](#data-folder). Vérifiez les autorisations de ce dossier et l’espace libre sur le disque.

Modelshot lit aussi le dossier à chaque démarrage et après chaque modification : cette opération est donc rarement nécessaire. Seuls les fichiers placés directement dans `snapshots` et dont le nom se termine par `.modelshot` figurent dans la liste.

Chaque fichier est vérifié au passage. En cas d’échec, il s’affiche comme **Instantané non valide** et reste à sa place. Un même instantané sous deux noms ne compte qu’une fois. Voir [Exécutions interrompues, fichiers endommagés ou en double](#interrupted-damaged-and-duplicate-files).

L’index est le fichier `history.sqlite3` dans le dossier de données. Il contient des noms de fichiers, des heures, des fournisseurs, des noms de modèles, des noms de benchmarks et des scores, mais ni questions ni réponses. Un index endommagé n’est pas supprimé. Il reçoit un nouveau nom qui commence par `history-damaged`.

La reconstruction ne peut pas récupérer un instantané dont le fichier a disparu. Il faut pour cela une [sauvegarde](#back-up-or-move-your-data).

Dans le terminal, `modelshot history --rebuild` fait la même chose et affiche la liste.

## Fichiers et confidentialité

### Dossier de données

Le dossier qui contient vos instantanés, vos benchmarks, vos rapports et vos paramètres. La désinstallation de l’application ne le supprime pas.

Pour connaître son emplacement, ouvrez **Paramètres** et consultez **Dossier de données** sous **Vos fichiers**. Le chemin y est affiché, et **Copier le chemin** le copie. Collez-le dans la barre d’adresse d’un gestionnaire de fichiers ou dans un terminal.

| Système | Emplacement habituel |
| --- | --- |
| Windows | `%LOCALAPPDATA%\Modelshot\data` |
| macOS | `~/Library/Application Support/io.github.occarjlg6.Modelshot` |
| Linux | `~/.local/share/modelshot` |

Sous Linux, la variable `XDG_DATA_HOME` peut le déplacer. Sous Windows et macOS, le dossier d’une ancienne préversion reste utilisé s’il existe.

| Dans le dossier | Contenu |
| --- | --- |
| `snapshots` | Vos instantanés, un fichier par instantané. Un fichier qui se termine par `.pending` appartient à une exécution en cours ou interrompue. |
| `benchmarks` | Les benchmarks de [votre bibliothèque](#your-library), y compris ceux que vous avez téléchargés. |
| `exports` | L’emplacement proposé pour les rapports et les autres fichiers que vous enregistrez. |
| `examples` | Les paires d’instantanés simulés de la visite guidée et de **Lancer l’exemple hors ligne**. Vous pouvez les supprimer. |
| `recovered` | Les fichiers d’exécutions interrompues, conservés après **Récupérer hors ligne**. |
| `marketplace` | La dernière liste de la [Marketplace](#marketplace-page) et vos [données de connexion](#sign-in-to-a-marketplace). Sa suppression vous déconnecte sur cet ordinateur. |
| `preferences.json` | Ce que [Définir par défaut](#save-defaults) a enregistré pour le formulaire d’un nouvel instantané. |
| `saved.json` | Vos [modèles enregistrés](#saved-models) et vos [profils de paramètres](#settings-profiles). |
| `interface.json` | Les choix de la [Page Paramètres](#settings-page) et la taille de la fenêtre. |
| `kept-keys.json` | Les noms des fournisseurs dont votre système conserve la clé. Il ne contient jamais de clé. |
| `baseline.id` | L’instantané épinglé comme [référence](#baseline). |
| `unsaved-benchmark.json` | Le benchmark que vous rédigiez quand Modelshot s’est fermé sans poser de question. Il s’ouvre au prochain démarrage de Modelshot sans autre fichier, puis celui-ci disparaît. |
| `history.sqlite3` | L’[index](#rebuild-index), une liste qui peut être recréée. |
| `.lock` | Un fichier vide. Il empêche l’application et le terminal d’effectuer des modifications en même temps. |

Les dossiers et les fichiers ne sont créés qu’à leur première utilisation : le vôtre peut donc en contenir moins.

Les noms qui commencent par `preferences-before-reset`, `saved-before-reset`, `interface-damaged`, `history-damaged` ou `unreadable-benchmark` désignent d’anciens fichiers qui n’ont pas pu être lus. Modelshot les conserve au lieu de les supprimer. Il en va de même d’un fichier de `benchmarks` qui se termine par `.damaged`. Vous pouvez les supprimer si vous n’avez pas besoin de leur contenu.

Sous Linux et macOS, Modelshot crée ses dossiers et ses fichiers de sorte que seul votre compte utilisateur puisse les lire. Sous Windows, les autorisations du dossier parent s’appliquent.

Pour utiliser un autre dossier, donnez à la variable `MODELSHOT_HOME` un chemin complet avant de démarrer l’application ou une commande. Les deux en tiennent compte. Cela permet de séparer des projets différents :

```sh
export MODELSHOT_HOME="$HOME/modelshot-work"
modelshot-desktop
```

Dans PowerShell sous Windows :

```powershell
$env:MODELSHOT_HOME = "$HOME\modelshot-work"
modelshot-desktop
```

Dans le terminal, `modelshot paths` affiche les emplacements de vos fichiers, et `modelshot paths --only data` uniquement ce dossier.

### Sauvegarder ou déplacer les données

Copiez le dossier de données pour sauvegarder vos instantanés ou pour les déplacer vers un autre ordinateur. Modelshot ne crée pas de sauvegardes.

Pour faire une sauvegarde :

1. Laissez toutes les exécutions se terminer, puis fermez l’application.
2. Repérez le [dossier de données](#data-folder). **Copier le chemin**, dans **Paramètres**, donne son emplacement.
3. Copiez le dossier entier vers un endroit privé, comme un disque que vous seul utilisez.

Les fichiers enregistrés dans d’autres dossiers n’en font pas partie. Copiez-les aussi.

Pour une copie partielle, choisissez dans cette liste :

| À copier | Pour conserver |
| --- | --- |
| `snapshots` et `baseline.id` | Vos résultats et la [référence](#baseline) épinglée |
| `benchmarks` | Vos propres questions et celles que vous avez téléchargées |
| `exports` | Les rapports et les autres fichiers que vous y avez enregistrés |
| `preferences.json` et `saved.json` | Les valeurs par défaut, les modèles et les profils de paramètres enregistrés |
| `interface.json` | La taille du texte, le thème et les autres choix de **Paramètres** |

`history.sqlite3` et `marketplace` ne sont jamais nécessaires. Modelshot recrée le premier et la liste, et vous pouvez vous connecter de nouveau. Excluez `marketplace` d’une copie que d’autres peuvent ouvrir, car ce dossier contient vos [données de connexion](#sign-in-to-a-marketplace), valables jusqu’à 90 jours.

Les clés API ne sont pas dans le dossier. Si vous avez [enregistré une clé](#remember-a-key), elle se trouve dans le trousseau de mots de passe de votre système, et une copie du dossier ne l’inclut pas. Saisissez de nouveau vos clés sur l’autre ordinateur.

Pour changer d’ordinateur ou restaurer une sauvegarde :

1. Installez Modelshot sur l’ordinateur de destination et démarrez-le une fois pour créer le dossier de données. Fermez-le ensuite.
2. Copiez vos fichiers aux mêmes emplacements dans ce dossier. Ne remplacez pas un fichier dont vous avez encore besoin.
3. Démarrez l’application. Les instantanés apparaissent dans la liste.

Un même instantané sous deux noms ne compte qu’une fois. Pour vérifier un fichier, donnez son chemin à cette commande :

```sh
modelshot verify before.modelshot
```

Une ancienne version de Modelshot peut refuser les fichiers d’une version plus récente : installez la même version ou une version plus récente.

Gardez le dossier de données sur un disque de cet ordinateur. Une exécution avec un modèle réel doit y verrouiller un fichier, ce que certains disques réseau ne permettent pas. Un dossier copié vers un service dans le cloud y envoie vos questions et vos réponses.

> Une sauvegarde n’est pas chiffrée. Toute personne qui peut l’ouvrir peut lire toutes les questions et toutes les réponses qu’elle contient.

### Informations privées

Décrit les données qui restent sur cet ordinateur, celles qui sont envoyées à d’autres et ce que vos fichiers peuvent révéler. Modelshot ne collecte aucune donnée d’utilisation.

Des données ne quittent cet ordinateur que dans les cas suivants :

| Situation | Données envoyées et destinataire |
| --- | --- |
| Une exécution avec un fournisseur dans le cloud | Les questions, votre prompt système, les paramètres et votre clé API, à ce fournisseur. Modelshot demande aussi à OpenRouter le coût d’une réponse. |
| Une exécution avec un serveur sur cet ordinateur | Les questions, votre prompt système et les paramètres, à ce serveur. Le serveur peut les transmettre, et Modelshot ne peut pas le voir. |
| **Charger les modèles**, ou Entrée dans le champ **Clé API** | Une requête pour obtenir la liste des modèles, au fournisseur ou au serveur choisi. Un fournisseur dans le cloud reçoit aussi votre clé. Aucune question n’est envoyée. |
| Un juge IA, lancé dans un terminal | La question, la réponse attendue, les critères et la réponse, au juge que vous indiquez |
| **Marketplace** | Une requête pour obtenir la liste, ou le fichier et les notes du benchmark choisi, à `api.modelshot.dev` ou à la liste que vous utilisez à la place. Votre adresse réseau y est visible. |
| Un compte dans la marketplace | Vos données de connexion, et ce que vous publiez, notez, écrivez ou signalez quand vous appuyez sur le bouton d’envoi, au même serveur |
| Un lien comme **Obtenir une clé** | Votre navigateur web ouvre la page. |

Aucune question n’est envoyée à un fournisseur dans le cloud sans votre autorisation. Voir [Données envoyées aux fournisseurs](#data-sent-to-providers), [Juge IA](#ai-judge) et [Page Marketplace](#marketplace-page). Un rapport enregistré ne charge rien depuis le réseau à l’ouverture.

Les fichiers ne sont pas chiffrés. Toute personne qui peut les ouvrir peut les lire, y compris dans une sauvegarde.

| Fichier | Ce qu’il peut révéler |
| --- | --- |
| Instantané, ou fichier qui se termine par `.pending` | Questions, réponses attendues, réponses, prompt système, paramètres et coûts communiqués |
| Benchmark | Questions, réponses attendues et explications |
| `saved.json` | Noms de vos modèles, adresses de serveurs et prompts système de vos profils |
| `preferences.json` et l’index | Noms de fichiers, heures, scores, noms de modèles et adresse du serveur |
| Fichier de connexion dans `marketplace` | Votre nom GitHub. Toute personne en possession de ce fichier peut utiliser votre compte de la marketplace jusqu’à votre déconnexion, pendant 90 jours au maximum. |
| Feuille de réponses | Les questions et les réponses que vous avez saisies |
| Fichier qui se termine par `.private.json` | Les réponses attendues d’une feuille de réponses |
| Rapport complet | Presque tout le contenu de l’instantané |

Un rapport avec **Données agrégées uniquement** omet les questions, les réponses, les noms et les paramètres. De petits totaux peuvent tout de même révéler quelque chose : lisez-le avant de le partager. Voir [Exporter un rapport](#export-a-report).

Une [clé API](#api-key) n’est jamais écrite dans un fichier de Modelshot. Elle reste en mémoire jusqu’à la fermeture de l’application. Si vous cochez la case pour [conserver la clé](#remember-a-key), elle est enregistrée dans le trousseau de mots de passe de votre système. Cela protège la clé si quelqu’un copie votre disque, mais pas contre un autre programme qui s’exécute sous votre compte. Voir [Conserver une clé](#remember-a-key).

Modelshot recherche aussi les clés qu’il connaît dans vos textes et vos fichiers :

- Si une réponse répète votre clé, cette réponse est supprimée.
- Une exécution dont les questions ou le prompt système contiennent la clé ne démarre pas.
- Un benchmark, un modèle enregistré, un profil de paramètres ou des valeurs par défaut qui contiennent la clé sont refusés.
- Un rapport qui contient une clé n’est pas enregistré, que vous ayez saisi cette clé, que Modelshot la conserve ou qu’elle se trouve dans une [variable d’environnement](#api-key).
- Un instantané qui contient la clé d’une variable d’environnement n’est pas ouvert. Une clé que vous avez saisie ou que Modelshot conserve n’y est pas recherchée.

Cette recherche ne trouve qu’une clé complète d’au moins 8 caractères, pas une partie de clé ni une forme modifiée. Une clé conservée n’est pas détectée tant que le trousseau de mots de passe est verrouillé. Ne saisissez donc jamais une clé dans une question, un identifiant de modèle, un prompt système ou une commande. Si d’autres personnes ont pu voir une clé, révoquez-la sur le site web du fournisseur.

Avant de supprimer Modelshot d’un ordinateur, décochez **Enregistrer cette clé de manière sécurisée dans …** pour chaque fournisseur. Sinon, les [clés enregistrées](#remember-a-key) restent dans le trousseau de mots de passe.

Une somme de contrôle dans un instantané montre que le fichier n’a pas été modifié par accident. Elle ne prouve pas qui l’a écrit.

Si vous découvrez un problème de sécurité, ne le décrivez pas dans la liste publique des problèmes. Signalez-le sur la [page de sécurité](https://github.com/occarjlg6/modelshot/security).

### Préférences endommagées

Le fichier de préférences est illisible, et Modelshot utilise les valeurs par défaut hors ligne. Les instantanés ne sont pas concernés, et le fichier endommagé est conservé.

Ce message s’affiche alors au-dessus de chaque page : **Impossible de lire preferences.json. Modelshot a démarré avec les valeurs par défaut hors ligne.** La cause habituelle est une modification manuelle, une valeur hors limites, un disque endommagé ou un fichier d’une version plus récente.

Vous pouvez travailler normalement. Le formulaire d’un nouvel instantané commence par une simulation : rien n’est donc envoyé par erreur. Tant que le problème n’est pas résolu, le formulaire n’affiche pas **Définir par défaut**, et les commandes qui utilisent les valeurs par défaut, comme `modelshot snapshot`, s’arrêtent avec **cannot read preferences.json safely.**

Pour résoudre le problème :

1. Arrêtez l’exécution ou la planification en cours, s’il y en a une. Le bouton n’est pas disponible avant.
2. Choisissez **Garder l’ancien fichier et réinitialiser** dans le message.
3. Lisez la note qui s’affiche. **Valeurs par défaut hors ligne rétablies. Les paramètres précédents sont enregistrés dans** est suivi de l’emplacement de l’ancien fichier.
4. Remplissez de nouveau le formulaire d’un [nouvel instantané](#new-snapshot) et choisissez **Définir par défaut**. Le bouton se trouve sous **Paramètres avancés**.

L’ancien fichier est déplacé dans un dossier dont le nom commence par `preferences-before-reset`, dans le [dossier de données](#data-folder). Vous pouvez l’ouvrir avec un éditeur de texte pour retrouver vos valeurs précédentes. Le formulaire revient aussi à son état initial : terminez l’instantané en préparation avant de choisir le bouton.

Valeurs par défaut hors ligne :

| Paramètre | Valeur |
| --- | --- |
| Fournisseur et modèle | Simulation, toutes correctes |
| Taille du benchmark | Rapide |
| Essais par question | 1 |
| Limite de sortie | 512 |
| Questions supplémentaires et adresse du serveur | Aucune |

Deux autres fichiers peuvent être endommagés de la même façon :

- `saved.json` : le formulaire indique **Les modèles et les profils enregistrés sont illisibles.** Choisissez **Détails**, puis **Garder l’ancien fichier et recommencer**. L’ancien fichier est déplacé dans un dossier dont le nom commence par `saved-before-reset`, et vos listes de modèles et de profils enregistrés sont de nouveau vides. Vous pouvez saisir un identifiant de modèle sans elles.
- `interface.json` : les choix de **Paramètres** reviennent à leurs valeurs par défaut sans message. Faites-les de nouveau. L’ancien fichier est conservé sous un nom qui commence par `interface-damaged`.

Dans le terminal, `modelshot config --reset` fait la même chose pour les préférences, et `modelshot saved reset` pour les modèles et les profils enregistrés. Si l’application est ouverte, redémarrez-la ensuite.

## Ligne de commande

### Bases de la ligne de commande

L’outil en ligne de commande donne accès aux fonctions de l’application dans un terminal. Il utilise les mêmes fichiers et fonctionne sur les systèmes sans interface graphique.

La commande est fournie avec l’application, dans le même paquet. Dans le dossier de ce paquet, saisissez `./modelshot` sous Linux et macOS ou `.\modelshot.exe` dans PowerShell à la place de `modelshot`. À partir du code source, lancez `cargo fetch --locked`, puis `cargo install --path crates/modelshot-cli --frozen`.

Pour commencer, saisissez ces commandes. Elles ne demandent pas de clé et n’envoient rien :

```sh
modelshot demo
modelshot snapshot --model mock:perfect --seed 42
modelshot history
```

| Commande | Fonction |
| --- | --- |
| `init`, `config`, `paths` | [Commandes de configuration](#setup-commands) : dossier de données et valeurs par défaut |
| `demo` | Enregistre une paire d’instantanés simulés et les compare |
| `manual` | Affiche ce guide |
| `snapshot`, `recheck`, `watch` | [Commandes d’instantané et de nouveau test](#capture-and-repeat-commands) |
| `prepare`, `import` | [Commandes d’import manuel](#manual-answer-commands) |
| `inspect`, `compare`, `find`, `verify` | [Commandes de lecture](#reading-commands) |
| `regrade`, `review`, `judge` | [Commandes de notation et d’évaluation](#grading-and-review-commands) |
| `export`, `share`, `history`, `baseline`, `trend`, `recover` | [Commandes d’export et d’historique](#export-and-history-commands) |
| `benchmark` | [Commandes de benchmark](#benchmark-commands) |
| `marketplace` | [Commandes de la marketplace](#marketplace-commands) |
| `key`, `models`, `saved` | [Commandes de clés et de modèles](#key-and-model-commands) |
| `calibrate`, `power`, `sandbox` | [Commandes de plan d’étude](#study-design-commands) |

`modelshot help` et `modelshot --help` énumèrent toutes les commandes par groupes, ainsi que les variables et les codes de sortie ci-dessous. `modelshot snapshot --help` explique les options d’une commande, et `modelshot --version` affiche la version et la licence.

Les mots en majuscules représentent des valeurs à remplacer. Écrivez les décimaux sous la forme `0.7` ou `0,7`, et les entiers sous la forme `1000` ou `1,000`. Un `\` à la fin d’une ligne signifie que la commande continue sur la ligne suivante. Dans PowerShell, omettez-le et écrivez toute la commande sur une seule ligne.

**Application et terminal**

Le terminal permet de faire tout ce que permet la fenêtre. La plupart des sections de ce guide contiennent une ligne qui commence par « Dans le terminal » et nomme la commande. Les instantanés, les benchmarks, les valeurs par défaut, les modèles enregistrés, les profils de paramètres, les clés conservées et la référence épinglée sont communs : un changement fait d’un côté apparaît de l’autre. Une fenêtre déjà ouverte ne reprend les valeurs par défaut et les clés conservées qu’au démarrage suivant.

**Autorisation et clés**

- Une exécution démarre dès que vous appuyez sur Entrée. Aucune commande ne demande confirmation, ce qui permet de les utiliser toutes dans un script.
- Un fournisseur dans le cloud n’est utilisé qu’avec `--allow-remote`. Un serveur sur cet ordinateur ne demande pas cette option.
- Ne saisissez pas de clé dans une commande, car les terminaux conservent un historique de la saisie. Si vous le faites, la commande est refusée ou ne trouve rien, et elle ne répète pas la clé. Créez-en alors une nouvelle chez le fournisseur. Seul un nom pour `--out` n’est pas vérifié. Une clé provient d’une variable d’environnement ou de celles que vous avez [enregistrées](#key-and-model-commands).

**Fichiers**

- Un résultat ne remplace jamais un fichier. Pour un nom déjà pris, le message est **already exists. Choose a new filename to preserve the original**.
- Le dossier de destination doit exister. Seul `demo` crée le sien.
- Un nom avec l’extension d’un autre type de fichier est refusé, comme `answers.csv` pour un instantané ou `quiz.modelshot` pour une feuille de questions. L’extension `.json` convient à tous, sauf à une copie de `benchmark export` et au PDF de `manual`. Un nom sans extension reste tel quel, ou reçoit l’extension habituelle là où ce chapitre l’indique.
- `export` et `benchmark export` acceptent aussi un dossier et choisissent le nom. Toute autre commande qui enregistre un instantané, une feuille ou un benchmark indique **is a folder** (c’est un dossier) et affiche un nom complet.
- Sans `--out`, un nouvel instantané est enregistré dans votre dossier `snapshots`. Si le fichier ne peut pas être écrit à la fin de l’exécution, par exemple parce qu’un autre a pris son nom, les réponses restent à côté dans un fichier qui se termine par `.pending`, et le message nomme la commande qui les enregistre. Si ce fichier a lui aussi disparu, l’instantané est enregistré dans votre dossier `snapshots`, et le message indique l’emplacement.

**Sortie et codes de sortie**

Les résultats vont vers la sortie standard, le texte qu’un script peut enregistrer dans un fichier avec `>`. La raison d’un échec et la progression d’une exécution réelle vont vers la sortie d’erreur, qui reste à l’écran.

| Code de sortie | Signification |
| --- | --- |
| 0 | La commande a réussi. Cela comprend une exécution où certaines réponses manquent, tant qu’au moins une est arrivée complète. |
| 1 | La commande a échoué, ou une vérification demandée n’a pas réussi. La raison commence par `modelshot:`. |
| 2 | La commande n’a pas été comprise, par exemple à cause d’une option incorrecte. La raison commence par `error:`, ou par `modelshot:` si vous avez peut-être saisi une clé. |
| 130 | Vous avez arrêté une exécution avec Ctrl et C, ou le programme qui lisait sa sortie s’est fermé. |

Un code 1 ne signifie pas toujours que rien n’a été enregistré. Si aucune réponse d’un modèle réel n’est arrivée complète, ou si un juge n’a pas donné de note utilisable, le résultat est d’abord enregistré et son fichier est nommé.

**Arrêter une exécution**

Ctrl et C arrête une exécution après la requête en cours et enregistre les réponses reçues. Appuyez une seconde fois pour quitter immédiatement. La dernière ligne indique alors ce qui reste :

- **The answers so far are kept.** (les réponses reçues sont conservées) La commande qui suit, `modelshot recover` avec un fichier, les enregistre.
- **No answer had arrived.** (aucune réponse n’était arrivée) Vous pouvez supprimer le fichier nommé. La dernière requête peut tout de même avoir entraîné des frais.
- **Nothing was saved.** (rien n’a été enregistré) Un juge était interrogé, et cette requête peut tout de même avoir entraîné des frais.
- **The snapshot is saved in** (l’instantané est enregistré dans) et un fichier. L’exécution était déjà terminée.

Si vous transmettez la sortie à un autre programme, comme `head`, et que ce programme se ferme, l’exécution s’arrête comme après le premier Ctrl et C. Sous Windows, une exécution ne le détecte qu’avant sa première requête.

Sous Windows, fermer la fenêtre du terminal arrête aussitôt une exécution. `modelshot recover` enregistre ensuite les réponses reçues.

Pour qu’un long `watch` continue après la fermeture du terminal, démarrez-le avec `nohup` sous Linux et macOS. Sous Linux, la commande `kill` avec le numéro du processus l’arrête ensuite et enregistre. Sous macOS, il se termine immédiatement, et `modelshot recover` enregistre les réponses.

**Variables pour les dossiers**

| Variable | Effet |
| --- | --- |
| `MODELSHOT_HOME` | Le [dossier de données](#data-folder). Un chemin complet est nécessaire. Sans cette variable, le dossier habituel de votre système est utilisé. |
| `MODELSHOT_MARKETPLACE` | L’emplacement de la [marketplace](#marketplace-page), une adresse `https` ou un dossier. Sans cette variable, Modelshot utilise la sienne à l’adresse `https://api.modelshot.dev/v1/`. |

L’application lit aussi ces deux variables. Définissez-les avant de la démarrer. Par exemple, cette commande crée un second dossier de données, distinct du vôtre, sous Linux et macOS :

```sh
MODELSHOT_HOME="$HOME/trial" modelshot init
```

### Désigner un instantané

Les commandes qui lisent un instantané acceptent un fichier, les premiers caractères de son ID, l’instantané le plus récent ou la référence épinglée.

| Saisie | Instantané désigné |
| --- | --- |
| `before.modelshot` | Ce fichier, quel que soit son emplacement |
| `63152ef1` | Celui de votre dossier `snapshots` dont l’ID commence ainsi. Quatre caractères suffisent si aucun autre ID ne commence par eux. |
| `latest` | Le plus récent de votre dossier `snapshots` |
| `baseline` | Celui que vous avez [épinglé](#baseline) |

`modelshot history` affiche l’ID de chaque instantané. Écrivez `./` devant un fichier dont le nom commence par un trait d’union. Un fichier qui porte l’un de ces noms dans le dossier courant du terminal l’emporte sur un instantané enregistré. Dans ce chapitre et dans l’aide, `SNAPSHOT` représente n’importe lequel de ces noms.

```sh
modelshot baseline latest
modelshot compare baseline latest
```

`modelshot baseline SNAPSHOT` épingle un instantané de votre dossier `snapshots`, comme le signet à côté de chaque instantané dans l’application. Copiez-y d’abord un fichier qui se trouve ailleurs. Sans nom, la commande affiche l’instantané épinglé, et `--clear` le désépingle.

### Commandes de configuration

Créent le dossier de données, changent les valeurs par défaut des nouveaux instantanés et affichent ce guide. Ces commandes fonctionnent hors ligne.

`init` crée le [dossier de données](#data-folder) et affiche son emplacement. Toute autre commande le crée aussi quand elle en a besoin. `paths` affiche seulement les emplacements de vos fichiers. Pour un script, `modelshot paths --only snapshots` affiche un seul chemin et rien d’autre. Les autres noms sont `data`, `preferences`, `index`, `benchmarks`, `saved` et `exports`.

`config` affiche vos valeurs par défaut. Avec une option, il les change, y compris pour l’application :

```sh
modelshot config --provider ollama --model llama3.2
modelshot config --preset standard --writing true
```

| Option de `config` | Au départ | Fonction |
| --- | --- | --- |
| `--provider NAME` | `mock` | [Fournisseur](#provider). Indiquez aussi `--model` s’il change. |
| `--model NAME` | `perfect` | [Identifiant du modèle](#model-identifier) |
| `--saved-model NAME` | Aucun | Un modèle [enregistré](#saved-models), à la place des deux options ci-dessus. Son nom court ne fonctionne qu’ici et pas après `--model`. |
| `--endpoint URL` | `usual` | [Adresse du serveur](#server-address) d’Ollama ou d’un autre serveur sur cet ordinateur. `usual` rétablit l’adresse habituelle. |
| `--preset NAME` | `quick` | [Taille du benchmark](#benchmark-size) : `quick`, `standard` ou `thorough` |
| `--repeats N` | 1 | [Essais par question](#attempts-per-task), de 1 à 10 |
| `--max-output-tokens N` | 512 | [Limite de sortie](#output-token-cap), de 1 à 32768 |
| `--code`, `--writing`, `--repository` | `false` | Ajoute ou non ces [questions supplémentaires](#extra-tasks) aux nouveaux instantanés. Écrivez `true` ou `false` après l’option. |
| `--reset` | Désactivé | Met l’ancien fichier de côté et rétablit les valeurs par défaut hors ligne. À utiliser seule. |

`mock` est le nom de la [simulation](#simulated-responses).

| Option de `demo` | Par défaut | Fonction |
| --- | --- | --- |
| `--out FOLDER` | Nouveau dossier sous `modelshot-runs` | Le dossier de la paire, qui ne doit pas encore exister. La paire n’est pas ajoutée à vos instantanés enregistrés. L’emplacement habituel est à l’intérieur du dossier courant du terminal. |
| `--seed N` | 42 | Détermine les questions |
| `--legacy` | Désactivé | Crée l’exemple de trois questions de la première version |

`manual` seul énumère les sections de ce guide. `modelshot manual seed` affiche une section, et d’autres mots lancent une recherche.

| Option de `manual` | Fonction |
| --- | --- |
| `--search` | Énumère les sections qui contiennent ces mots, même si l’une d’elles porte ce nom |
| `--all` | Affiche tout le guide |
| `--out FILE` | Enregistre tout le guide dans un fichier PDF. Le nom doit se terminer par `.pdf`. |

### Commandes d’instantané et de nouveau test

Lancent un benchmark, répètent une fois un instantané enregistré, ou le répètent à intervalles réguliers.

```sh
modelshot snapshot --model mock:perfect --seed 42
modelshot recheck latest --model mock:regressed
modelshot watch latest --every 1s --runs 2
```

Ce sont des simulations. Avant une exécution réelle, ajoutez `--dry-run`. Cette option affiche le destinataire des requêtes, les paramètres, le nombre maximal de requêtes et la présence ou non d’une clé. Elle n’envoie rien. Avec le nom de votre modèle :

```sh
modelshot snapshot --provider openai --model MODEL_ID --dry-run
```

> Avec un fournisseur dans le cloud, `--allow-remote` à la place de `--dry-run` envoie les questions et peut entraîner des frais.

**Questions d’un instantané**

Vos valeurs par défaut sont celles qu’affiche `modelshot config`. Une question répétée revient telle quelle à chaque nouveau test, et une question nouvelle est remplacée par une autre du même type.

| Option | Par défaut | Fonction |
| --- | --- | --- |
| `--preset NAME` | Votre valeur | [Taille](#benchmark-size) : `quick`, `standard` ou `thorough` |
| `--seed N` | Selon l’horloge | [Graine](#seed), un nombre entier qui détermine les questions |
| `--repeats N` | Votre valeur | [Essais](#attempts-per-task) pour chaque question, de 1 à 10 |
| `--difficulty N` | Mixte | [Niveau](#difficulty) 1, 2 ou 3 pour toutes les questions |
| `--code` | Votre valeur | Ajoute deux [programmes Rust](#extra-tasks) à écrire, une question répétée et une nouvelle. `--no-code` les retire quand vos valeurs par défaut les ajoutent. |
| `--writing` | Votre valeur | Ajoute deux [réponses rédigées](#extra-tasks), qu’une personne ou un juge doit noter. L’option inverse est `--no-writing`. |
| `--repository` | Votre valeur | Ajoute deux [questions sur un dépôt de code](#extra-tasks). L’option inverse est `--no-repository`. |
| `--pack NAME` | Aucun | Utilise un [benchmark](#benchmark-commands) de votre bibliothèque, un fichier ou `example` à la place des questions intégrées. Parmi les options ci-dessus, seules `--seed` et `--repeats` sont compatibles. `--benchmark` est la même option. |

**Modèle, pour les trois commandes**

`recheck` et `watch` prennent les valeurs de l’instantané indiqué au lieu de vos valeurs par défaut. Si vous changez de fournisseur, indiquez aussi `--model`. Les paramètres et les limites sont repris pour le nouveau fournisseur. Le prompt système, le montant de `--stop-at` et tout paramètre que le nouveau fournisseur ne connaît pas ne sont pas repris, et le programme les nomme.

| Option | Par défaut | Fonction |
| --- | --- | --- |
| `--provider NAME` | Votre valeur | `mock`, `ollama`, `compatible`, `openai`, `openrouter`, `anthropic` ou `gemini` |
| `--model NAME` | Votre valeur | [Identifiant du modèle](#model-identifier). Une simulation est `mock:perfect`, `mock:regressed` ou `mock:flaky`. |
| `--saved-model NAME` | Aucun | Un modèle [enregistré](#saved-models), à la place des deux options ci-dessus. Son nom court ne fonctionne qu’ici et pas après `--model`. |
| `--endpoint URL` | Votre valeur | [Adresse du serveur](#server-address) pour `ollama` et `compatible`. Lors d’un nouveau test, répétez une adresse qui n’est ni l’adresse habituelle ni votre valeur par défaut. |
| `--saved-profile NAME` | Aucun | Prend les paramètres d’un [profil](#settings-profiles). Une option saisie l’emporte sur lui. |
| `--default-settings` | Désactivé | Prend les paramètres habituels à la place de ceux de l’instantané ou de vos valeurs par défaut. Le prompt système et le montant de `--stop-at` sont conservés. |
| `--system TEXT` | Aucun | [Prompt système](#system-prompt). Un texte vide n’en envoie aucun. |
| `--system-file FILE` | Aucun | Même chose à partir d’un fichier texte, jusqu’à 16 Kio |
| `--temperature N` | Non envoyée | [Température](#temperature), de 0 à 2, ou de 0 à 1 pour `anthropic` |
| `--top-p N` | Non envoyé | [Top p](#top-p), de 0 à 1 |
| `--reasoning-effort WORD` | Non envoyé | [Effort de raisonnement](#reasoning-effort) : `minimal`, `low`, `medium`, `high` ou `xhigh`. Uniquement pour `openai`, `openrouter` et `compatible`. |
| `--max-output-tokens N` | Votre valeur | [Limite de sortie](#output-token-cap), de 1 à 32768 |
| `--timeout-seconds N` | 90 | [Délai d’attente](#timeout) pour chaque requête, de 1 à 900 secondes |
| `--retries N` | 0 | [Réessais](#retries) après l’échec d’une requête, de 0 à 3 |
| `--max-requests N` | Aucune limite | [Limite de requêtes](#max-requests) pour chaque instantané, nouvelles tentatives comprises |
| `--stop-at USD` | Aucun | [Arrêt après ce coût communiqué (USD)](#stop-after-reported-usd), uniquement pour `openrouter`. Pour `watch`, le montant porte sur toutes les exécutions ensemble. |
| `--budget USD` | Aucun | Toujours refusée, car aucun fournisseur ne garantit une limite fixe. Rien n’est envoyé. |
| `--allow-remote` | Désactivé | Autorise un fournisseur dans le cloud |
| `--key-from WHERE` | `auto` | [Clé à utiliser](#key-and-model-commands) : `auto`, `env`, `saved`, `ask` ou `stdin`. Uniquement pour un fournisseur dans le cloud. |

Une simulation n’accepte aucune des options de `--endpoint` à `--stop-at`, sauf `--default-settings`.

**Uniquement pour recheck et watch**

| Option | Par défaut | Fonction |
| --- | --- | --- |
| `--keep-system-prompt` | Désactivé | Envoie aussi le prompt système de l’instantané à un autre fournisseur |
| `--unset NAME` | Aucun | Omet un paramètre de l’instantané : `system`, `temperature`, `top-p`, `reasoning-effort`, `max-output-tokens`, `max-requests` ou `stop-at`. Répétez l’option pour plusieurs paramètres. Elle l’emporte aussi sur un profil, et ne peut pas accompagner l’option qui définit le même paramètre. |
| `--fresh-seed N` | Selon l’horloge | Graine des questions nouvelles, pour `recheck`. Si elle répète des questions précédentes, une autre est utilisée et affichée. |
| `--every TIME` | Obligatoire | [Fréquence](#interval) de `watch` : un nombre entier avec `s`, `m`, `h`, `d` ou `w`, comme `30m`. De `1s` à `365d`. |
| `--runs N` | Aucune limite | [Nombre d’exécutions](#number-of-runs) de `watch`. Obligatoire pour un fournisseur dans le cloud. |
| `--start-now` | Désactivé | Lance la première exécution de `watch` immédiatement, et non après le premier intervalle |

**Exécution et enregistrement**

| Option | Par défaut | Fonction |
| --- | --- | --- |
| `--dry-run` | Désactivé | Affiche le plan et s’arrête |
| `--show-questions` | Désactivé | Avec `--dry-run`, affiche le prompt système et chaque question telle que le modèle la recevrait. Pour `watch`, ce sont les questions répétées, car les nouvelles sont choisies au démarrage de chaque exécution. |
| `--execute-code` | Désactivé | [Exécute les programmes Rust reçus](#code-execution) dans un conteneur isolé |
| `--out FILE` | Dossier `snapshots` | Emplacement de l’enregistrement. Non disponible pour `watch`, qui utilise toujours ce dossier. |

`recheck` affiche aussi une comparaison après l’enregistrement, sauf si un seul des deux instantanés est une simulation. `watch` affiche une ligne de comparaison après chaque exécution.

`watch` fonctionne tant que son terminal est ouvert. Il ignore une exécution qui commencerait alors que la précédente n’est pas terminée. Il s’arrête après la dernière exécution, quand le montant de `--stop-at` est atteint, ou quand une exécution échoue ou s’arrête avant la fin.

### Commandes d’import manuel

Créent une feuille de réponses pour un modèle auquel Modelshot ne peut pas accéder, puis importent la feuille remplie pour la noter.

1. Écrivez la feuille. Un second fichier, `sheet.json.private.json`, contient les réponses attendues. Gardez les deux ensemble et ne montrez pas le second au modèle.
2. Posez chaque `prompt` dans un nouveau chat et placez la réponse dans son `answer`, entre guillemets droits. À l’intérieur, écrivez un saut de ligne sous la forme `\n`, un guillemet droit sous la forme `\"` et une barre oblique inverse sous la forme `\\`. Laissez `null` si vous n’avez pas de réponse.
3. Importez la feuille.

```sh
modelshot prepare --seed 42 --out sheet.json
modelshot import sheet.json --model "my chat" --subject consumer
```

`prepare` accepte les options de questions de [snapshot](#capture-and-repeat-commands), comme `--preset`, `--writing` et `--pack`, ainsi que les suivantes :

| Option | Par défaut | Fonction |
| --- | --- | --- |
| `--out FILE` | Obligatoire | Nom de la nouvelle feuille |
| `--baseline SNAPSHOT` | Aucun | Répète les questions d’un instantané et en ajoute de nouvelles |

Avec `--baseline`, l’option `--seed` ne détermine que les questions nouvelles. Les autres options de questions sont refusées.

| Option de `import` | Par défaut | Fonction |
| --- | --- | --- |
| `--model NAME` | Obligatoire | Le nom à enregistrer pour le modèle. `--saved-model NAME` reprend celui d’un modèle enregistré. |
| `--subject NAME` | `unknown` | L’origine des réponses : `consumer` pour une application de chat, `local` pour un modèle sur votre ordinateur, `agent` pour un programme qui travaille en plusieurs étapes, `api` pour une connexion directe, ou `unknown`. C’est une remarque qui ne change pas les notes. |
| `--execute-code` | Désactivé | [Exécute les programmes Rust reçus](#code-execution) |
| `--out FILE` | Dossier `snapshots` | Emplacement de l’instantané |

Une entrée de la feuille ressemble à ceci, en version abrégée. Ne changez que la dernière ligne :

```json
{
  "task": "replay-002",
  "attempt": 1,
  "prompt": "Solve 9 * (x + (40)) - (-15) = 141 for x...",
  "answer": "-26"
}
```

Une réponse ne doit pas dépasser 32 Kio. Une réponse laissée à `null` devient **Manquante**, pas fausse. Ne changez pas l’ordre des entrées. Une feuille créée avec `--baseline` est importée comme un nouveau test, ce qui permet de la comparer à cet instantané, sauf si celui-ci est une simulation. L’application propose la même fonction sous [Import manuel](#manual-import).

Aucune de ces deux commandes n’envoie quoi que ce soit. Le texte que vous saisissez dans la page d’un modèle est envoyé à son fournisseur.

### Commandes de lecture

Affichent un instantané, vérifient son intégrité et comparent deux instantanés. Ces commandes n’envoient aucune requête et ne modifient aucun fichier.

- `inspect` affiche les paramètres, les scores et chaque question avec sa réponse et sa note.
- `compare` indique ce qui a changé entre deux instantanés et si le hasard peut suffire à l’expliquer. Le plus ancien vient en premier. La commande affiche les réponses qui ont changé, et `--details` affiche le reste.
- `find` cherche des mots dans les questions et les réponses.
- `verify` vérifie la somme de contrôle, les questions et les scores automatiques.

```sh
modelshot inspect latest --list
modelshot inspect latest --task replay-001 --text
modelshot compare baseline latest --only changed
modelshot find latest "train" --limit 5
modelshot verify latest
```

| Option de `inspect` et `compare` | Fonction |
| --- | --- |
| `--list` | Affiche une ligne par réponse, comme la [carte des réponses](#answer-map) |
| `--task ID` | Affiche une question d’après son ID dans la liste, comme `replay-001`, ou d’après son ID ou son numéro dans un benchmark personnel. Un ID l’emporte sur un numéro. `--attempt N` en affiche un essai. `--question` est la même option. |
| `--only KIND` | Affiche un seul type de réponses : `below` pour les points perdus, `ungraded` pour les non notées, `waiting` pour celles qui attendent une personne, `all` pour toutes, ou `changed` dans une comparaison |
| `--failures` | Exclut les réponses qui ont tous les points. Dans une comparaison, affiche les réponses aux questions répétées qui ont perdu des points et celles qui ont perdu leur note. |
| `--search WORDS` | Affiche les questions dont l’ID, la catégorie, la compétence ou le titre contient ces mots. La catégorie et la compétence peuvent aussi être combinées, comme `programming/rust-iterators`. |
| `--text` | Affiche la question, la réponse attendue et la réponse telles qu’elles ont été écrites, avec leurs sauts de ligne |
| `--field PART` | Avec `--task`, affiche un seul texte et rien d’autre, pour un fichier ou un autre programme : `question`, `expected`, `answer`, ou `before` dans une comparaison |
| `--skills` | Affiche le score de chaque compétence au lieu des réponses |
| `--method NAME` | Ne compte que les notes `deterministic`, `ai` ou `human` |

`deterministic` désigne les règles automatiques, `ai` un juge et `human` une personne. Voir [Notation](#grading). Une réponse sans note de ce type compte alors comme non notée.

Si un benchmark personnel a des questions qui changent, chacune a une variante répétée et une variante nouvelle. Son numéro désigne alors les deux : le programme demande laquelle choisir, comme `replay-001` ou `fresh-001`.

| Option de `compare` | Par défaut | Fonction |
| --- | --- | --- |
| `--details` | Désactivé | Affiche tout : les scores et les [tests](#changes-by-task-group) de chaque catégorie, le déroulement de chaque exécution, les paramètres qui diffèrent et les réponses inchangées |
| `--diff` | Désactivé | Affiche ligne par ligne les différences entre les deux réponses à une question |
| `--fresh` | Désactivé | Affiche aussi les réponses aux questions nouvelles de l’instantané le plus récent. Elles n’ont pas de réponse précédente. |
| `--threshold N` | 0.05 | Le plus petit écart qui compte pour vous, de 0 à 1. La valeur 0.05 correspond à 5 points de pourcentage. |
| `--fail-on-regression` | Désactivé | Se termine avec le code de sortie 1 si une question répétée a un score plus bas, si aucune ne peut être comparée ou si les deux instantanés contiennent les mêmes réponses |

`--fail-on-regression` est destinée aux scripts. Elle réagit à une seule réponse perdue, ce que le hasard seul peut causer. Ce n’est pas une preuve que le modèle a changé. Voir [Interpréter les écarts de score](#interpreting-score-changes). Sans cette option, un mauvais résultat se termine tout de même avec 0.

`find` affiche les réponses qui contiennent tous les mots, sans tenir compte des majuscules ni des accents. Il cherche aussi dans la question et dans son nom, et une partie d’un mot suffit. Avec `--baseline SNAPSHOT`, il cherche aussi dans les réponses d’un instantané précédent, et `--limit N` change le nombre de réponses affichées, qui est de 50 par défaut.

`verify` accepte un ou plusieurs instantanés. Il affiche une ligne avec **Verified** (vérifié) pour chacun, ou indique le problème. Il ne peut pas déterminer qui a écrit le fichier.

`inspect` et `compare` lisent aussi les exemples de la première version, les fichiers de `modelshot demo --legacy`. Dans ce cas, n’utilisez aucune option, sauf `--failures` et `--fail-on-regression` de `compare`.

Si le message **incompatible runs** s’affiche, voir [Instantanés non comparables](#two-snapshots-cannot-be-compared).

### Commandes de notation et d’évaluation

Notent des réponses ou répètent une notation. Le résultat est enregistré comme un nouvel instantané, et l’original n’est pas modifié.

- `regrade` applique de nouveau les règles automatiques aux réponses enregistrées. Il enregistre un nouveau fichier si une note a changé, ou toujours avec `--out`. Voir [Renoter hors ligne](#regrade-offline).
- `review` ajoute une note donnée par une personne. Voir [Évaluer une réponse](#review-an-answer).
- `judge` envoie une réponse rédigée à un second modèle pour qu’il la note. Voir [Juge IA](#ai-judge).

`review` fonctionne en trois étapes. Il énumère les réponses qui attendent une personne, en affiche une avec ses critères, et enregistre vos décisions :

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

Une décision se compose de `pass` (rempli) ou `fail` (non rempli), de deux-points et de la raison, qui peut atteindre 2 048 octets, soit environ 2 000 caractères. Une réponse rédigée en demande une par critère, dans le même ordre. Toute autre réponse demande une seule décision au total, qui l’emporte sur la note automatique. La réponse doit être complète.

| Option | Par défaut | Fonction |
| --- | --- | --- |
| `--task ID` | Obligatoire pour `judge` | La question à lire ou à noter, pour `review` et `judge`. Accepte les mêmes noms que `inspect`. |
| `--attempt N` | 1 | L’essai concerné, pour `review` et `judge` |
| `--reviewer NAME` | Obligatoire pour une note | La personne qui donne la note, pour `review`. Le nom est enregistré dans l’instantané. |
| `--mark MARK` | Aucune | Une décision, pour `review`. Répétez l’option pour chaque critère. |
| `--verdict FILE` | Aucun | Les décisions dans un fichier, jusqu’à 64 Kio, ou `-` pour l’entrée standard |
| `--offline` | Toujours activé | Pour `regrade`. Sans effet, car `regrade` n’envoie jamais rien. |
| `--out FILE` | Dossier `snapshots` | Emplacement du nouvel instantané |

Un fichier pour `--verdict` ressemble à ceci :

```json
{
  "marks": [
    { "pass": true, "evidence": "Explains R1 correctly." },
    { "pass": true, "evidence": "Explains the hold under R2." },
    { "pass": false, "evidence": "Leaves out the limit in R3." }
  ]
}
```

`judge` n’accepte qu’une réponse rédigée complète. Il accepte aussi les [options de modèle](#capture-and-repeat-commands), de `--provider` à `--key-from`. Indiquez le juge avec `--provider` et `--model`, ou avec `--saved-model`. Une simulation ne peut pas être juge. Un fournisseur dans le cloud exige `--allow-remote` et sa clé. Avec `--dry-run`, la commande affiche ce qui serait envoyé et ce qui manque encore, et n’envoie rien.

> Un juge reçoit la question, les règles de notation, la réponse attendue et la réponse. Chaque requête à un fournisseur dans le cloud peut entraîner des frais.

Si la réponse du juge n’est pas une note utilisable, le nouvel instantané conserve cette réponse et la note précédente, et la commande se termine avec le code de sortie 1.

### Commandes d’export et d’historique

Exportent des rapports, créent une image à publier, énumèrent les instantanés enregistrés et récupèrent les réponses d’une exécution interrompue.

```sh
modelshot history --last 5
modelshot trend
modelshot export latest --baseline baseline --out report.html
modelshot share latest --baseline baseline --copy
```

| Option de `export` | Par défaut | Fonction |
| --- | --- | --- |
| `--baseline SNAPSHOT` | Aucun | Ajoute une comparaison avec cet instantané précédent |
| `--format NAME` | Selon le nom du fichier, ou `html` | `html` pour une lecture dans un navigateur, `json` pour d’autres programmes |
| `--redact` | Désactivé | Omet les questions, les réponses, les noms et les paramètres |
| `--with-history` | Désactivé | Ajoute les scores d’instantanés précédents comparables de votre liste. Incompatible avec `--redact` et `--method`. |
| `--method NAME` | La note valable la plus récente | N’utilise que les notes `deterministic`, `ai` ou `human`. Avec `ai` et `human`, le rapport omet les réponses sans note de ce type. Une comparaison affiche tout de même une réponse qui n’en a une que dans l’une des deux exécutions. |
| `--out FILE` | Voir ci-dessous | Le nouveau rapport, ou son dossier. Un nom sans `.html` ni `.json` reçoit l’extension. |

Sans `--out`, le rapport d’un instantané désigné par son fichier est enregistré à côté de ce fichier. Tout autre rapport est enregistré dans le dossier `exports` de votre dossier de données.

> Un rapport complet contient toutes les questions et toutes les réponses. Lisez [Informations privées](#private-information) avant d’en partager un.

`--with-history` exige au moins deux exécutions complètes du même modèle et des mêmes questions dans votre dossier `snapshots`, celle-ci comprise. Sinon, le rapport est enregistré sans le graphique de l’historique, et un message l’indique.

`share` crée [une image d’un résultat](#share-an-image) à publier. Elle ne contient ni question ni réponse.

| Option de `share` | Par défaut | Fonction |
| --- | --- | --- |
| `--baseline SNAPSHOT` | Aucun | Montre l’écart par rapport à cet instantané précédent |
| `--copy` | Désactivé | Copie l’image, prête à être collée |
| `--text` | Désactivé | Affiche le même résultat sous forme de texte |
| `--dark` | Désactivé | Dessine l’image sur une page sombre |
| `--benchmark-name WHEN` | `show` pour l’exemple et pour les benchmarks de la marketplace, sinon `hide` | `show` ajoute à l’image le nom d’un benchmark issu d’un fichier, `hide` l’omet |
| `--out FILE` | Voir ci-dessous | Le nouveau fichier PNG, ou son dossier |

Sans `--out`, `--copy` ni `--text`, l’image est enregistrée au même endroit qu’un rapport. Sous Linux, une image copiée reste disponible jusqu’à la copie suivante, même une fois la commande terminée. Sans bureau graphique, il n’y a pas de presse-papiers, et un message l’indique. Enregistrez alors l’image dans un fichier.

| Option de `history` | Par défaut | Fonction |
| --- | --- | --- |
| `--search WORDS` | Tous | Affiche les instantanés dont le modèle, le fournisseur, le benchmark, le type et la date contiennent tous ces mots |
| `--model NAME` | Tous les modèles | Affiche un seul modèle. Écrivez le nom exact. |
| `--since TIME` | Tous | Affiche ce qui a été enregistré depuis ce moment : une durée comme `7d`, ou une date comme `2026-12-01` |
| `--last N` | Tous | N’affiche que les N plus récents |
| `--json` | Désactivé | Affiche la liste pour d’autres programmes, avec l’ID complet et le chemin de chaque instantané |
| `--threshold N` | 0.05 | La variation du score des questions répétées à partir de laquelle il s’agit d’un changement, de 0 à 1 |
| `--rebuild` | Désactivé | [Reconstruit d’abord l’index](#rebuild-index) |

La liste affiche les instantanés de votre dossier `snapshots`, les plus anciens en premier. Chacun occupe une ligne avec le début de son ID, l’heure, les scores et le modèle. `inspect` et `--json` affichent le chemin d’un fichier. Un instantané enregistré ailleurs avec `--out` n’y figure pas. Les fichiers illisibles, les copies et les exécutions interrompues ont leurs propres lignes.

`trend` suit les exécutions du même modèle, avec les mêmes paramètres et les mêmes questions, et montre l’évolution du score de l’une à la suivante. Sans nom, il prend l’exécution complète la plus récente. Il accepte les options `--threshold` et `--json`. Il n’explique pas pourquoi un score a varié. À partir de trois exécutions, trois nombres en points de pourcentage figurent sous la liste :

- **change per run** (variation par exécution) est la variation moyenne du score d’une exécution à la suivante, si toutes les exécutions sont représentées par une seule ligne droite.
- **largest step** (plus grand saut) est la plus grande variation entre deux exécutions consécutives.
- **largest fall from an earlier high** (plus grande baisse depuis un maximum) est le plus grand écart entre un score et le meilleur score qui le précède.

Les derniers mots comparent ces nombres à `--threshold`, dans cet ordre. **abrupt change** (changement brusque) signifie que le plus grand saut atteint ce seuil. **gradual change** (changement progressif) signifie qu’aucun saut isolé ne l’atteint, mais que la variation par exécution, cumulée de la première à la dernière, l’atteint. **fall from an earlier high** (baisse depuis un maximum) signifie que seule la plus grande baisse l’atteint. Sinon, le résultat est **below threshold** (sous le seuil).

`recover` enregistre les réponses d’une exécution interrompue. Si le programme ou l’ordinateur s’arrête pendant une exécution avec un modèle réel, un fichier qui se termine par `.pending` reste dans le dossier `snapshots`, ou à côté du fichier indiqué avec `--out`. `modelshot recover` énumère ceux de votre dossier. Avec le nom d’un fichier, ou avec le nom donné à `--out`, il en fait un instantané :

```sh
modelshot recover capture-1700000000000-4242.pending
```

Rien n’est renvoyé au modèle. Le nouvel instantané est partiel. La première question sans réponse est **Interrompue**, les autres sont **Annulées**. Un fichier `.pending` de votre dossier `snapshots` est déplacé dans le dossier `recovered`. Avec `--keep` ou `--out`, il reste à sa place, et `modelshot recover` continue à l’énumérer. S’il est placé à côté d’un fichier de `--out`, il y reste. Supprimez-le après avoir enregistré ses réponses, car aucune exécution ne peut utiliser ce nom avant. `--out FILE` choisit l’emplacement de l’instantané. La requête qui était en cours au moment de l’arrêt peut tout de même être facturée. Un fichier endommagé figure dans la liste avec la raison et sans commande. Voir [Exécutions interrompues, fichiers endommagés ou en double](#interrupted-damaged-and-duplicate-files).

### Commandes de benchmark

Créent des benchmarks dans un éditeur de texte, testent des réponses et gèrent les benchmarks de votre bibliothèque. Ces commandes n’envoient aucune requête.

```sh
modelshot benchmark new --example --out quiz.json
modelshot benchmark check quiz.json
modelshot benchmark try quiz.json --question 1 --answer 85
modelshot benchmark save quiz.json
modelshot snapshot --model mock:perfect --pack Everyday-questions
```

`new` écrit une feuille de questions, un fichier `.json` qui contient vos questions. Ouvrez-la dans n’importe quel éditeur de texte, modifiez-la et enregistrez-la. `check` énumère tout ce qui manque. `try` indique si une réponse serait considérée comme juste, et pourquoi. `save` transforme la feuille en benchmark terminé dans votre bibliothèque.

| Commande | Fonction |
| --- | --- |
| `list` | Affiche les tailles intégrées, l’exemple public et [votre bibliothèque](#your-library) |
| `show NAME` | Décrit un benchmark. `--questions` affiche toutes ses questions. |
| `new` | Commence un benchmark, vide, à partir de l’exemple ou d’un tableur |
| `edit NAME` | Crée une nouvelle version d’un benchmark. La précédente reste. |
| `check FILE` | Énumère tout ce qui manque ou est incorrect dans une feuille de questions, un benchmark ou un tableau |
| `try FILE` | Teste une réponse à une question |
| `save SHEET` | Enregistre une feuille de questions dans votre bibliothèque |
| `add FILE` | [Ajoute un benchmark terminé](#import-a-benchmark) reçu d’une autre personne |
| `export NAME --out FILE` | [Écrit une copie à partager](#export-a-benchmark) |

`NAME` est le nom dans votre bibliothèque, un nom avec sa version comme `Quiz@2`, le mot `example` ou un fichier. Sans version, il désigne la plus récente. Si deux benchmarks différents ont le même nom et la même version, le nom ne désigne aucun des deux. Indiquez alors le chemin du fichier, que `list` affiche.

**Lire un benchmark**

`list` accepte `--search WORDS` et `--json`. Options de `show` :

| Option de `show` | Fonction |
| --- | --- |
| `--questions` | Affiche chaque question avec sa réponse |
| `--question N` | Affiche une question, d’après son ID ou son numéro |
| `--version-of-question N` | Uniquement cette variante d’une question qui en a plusieurs |
| `--field PART` | Affiche un seul texte de la question et rien d’autre : `question`, `answer` ou `explanation` |
| `--hide-answers` | Omet les réponses, les explications et les critères |
| `--seed N` | Détermine les questions affichées d’une taille intégrée |

**Écrire un benchmark**

`new` peut lire les questions dans un tableau enregistré au format CSV ou TSV par un tableur. La première colonne est la question, la deuxième la réponse, et une troisième peut donner l’explication :

```sh
modelshot benchmark new --from questions.csv --out my-quiz.json
```

| Option de `new` et `edit` | Fonction |
| --- | --- |
| `--out SHEET` | Écrit une feuille de questions à modifier. Sans cette option, le benchmark est enregistré directement dans votre bibliothèque, ce qui exige des questions. |
| `--from FILE` | Prend les questions dans un tableau. `-` les lit dans l’entrée standard. |
| `--name TEXT` | Le nom du benchmark |
| `--rotating` | Donne à chaque question [plusieurs variantes](#question-versions) |
| `--no-finish` | N’ajoute pas la ligne qui demande au modèle de terminer par « The answer is: X ». Dans `edit`, l’option accompagne `--from` et s’applique à ces questions. Pour les autres, changez `ask_to_finish` dans la feuille. |
| `--example` | Pour `new`. Commence avec trois questions prêtes à l’emploi. |
| `--rule RULE` | Pour `new`. [Méthode de notation](#grading-method) : `short`, `exact`, `json` ou `written` |
| `--dry-run` | Pour `new`. Affiche ce qui serait créé et n’écrit rien. |
| `--only LIST` | Pour `edit`. Garde certaines questions, comme `1-10,15`. Les ID fonctionnent aussi. |
| `--fixed` | Pour `edit`. Ne garde que la première variante de chaque question. |

Dans `new` et `save`, `--next-version` prend la prochaine version libre quand votre bibliothèque contient déjà celle-ci. Si rien n’a changé depuis la version la plus récente, rien n’est enregistré. Pour `add`, `--keep-both` ajoute un benchmark même si un autre a le même nom et la même version. Dès lors, seul le chemin du fichier distingue les deux, et la commande indique les deux chemins. Si vous ajoutez une version plus élevée, le nom seul la désigne, et la commande indique comment atteindre la précédente.

Un benchmark nommé `quick`, `standard` ou `thorough`, comme une taille intégrée, doit aussi être désigné avec sa version, comme `quick@1`.

`try` exige `--question N` et la réponse : `--answer TEXT`, ou `--answer-file FILE` pour une longue réponse. Une question avec plusieurs variantes accepte aussi `--version-of-question N`.

Les premières lignes d’une feuille de questions expliquent son format. Elle contient les champs `name`, `version`, `author`, `source` et `license` pour tout le benchmark, et une liste de questions. Chaque question exige `question` et `answer`. Les champs `rule`, `ask_to_finish`, `explanation`, `topic`, `skill`, `level` et `id` peuvent être omis.

### Commandes de la marketplace

Trouvent et téléchargent des benchmarks partagés, ou créent votre propre liste partagée. Trois commandes lisent une liste, et trois ne travaillent qu’avec des fichiers de votre ordinateur.

```sh
modelshot marketplace list --search sql
modelshot marketplace show read-sql
modelshot marketplace get read-sql
```

- `list` affiche les benchmarks proposés, chacun avec son nom court, sa version, son titre, son résumé, son auteur, sa date, son nombre de questions, sa langue et ses conditions. Dans une marketplace avec des comptes, elle affiche aussi le nom GitHub de la personne qui l’a publié, la note et les téléchargements, et dessine les 30 derniers jours sous forme d’une ligne de blocs. Toutes les lignes ont la même échelle, indiquée sous la liste.
- `show NAME` décrit un benchmark, avec son auteur, ses versions, les compétences testées et sa première question. La commande dessine les téléchargements des 30 derniers jours sous forme d’une ligne de blocs avec sa propre échelle. Un tiret correspond à un jour sans téléchargement, et un point à un jour antérieur à la publication. Elle indique un auteur précédent ou des conditions précédentes si le fichier en contient.
- `get NAME` télécharge un benchmark, le vérifie et l’ajoute à [votre bibliothèque](#your-library), où l’application le trouve aussi. Répéter la commande ne change rien.

`NAME` peut inclure une version, comme `read-sql@1`. Sans version, la plus récente est utilisée.

> Ces trois commandes lisent à chaque fois la liste sur `api.modelshot.dev`, sauf si vous ajoutez `--offline` à `list` ou à `show`. Le serveur voit votre adresse réseau, comme tout site web. Elles n’envoient ni clé, ni instantané, ni benchmark, et sont gratuites.

| Option | Par défaut | Fonction |
| --- | --- | --- |
| `--search WORDS` | Tous | Pour `list`. Ne garde que les benchmarks dont la description contient tous les mots. |
| `--language NAME` | Toutes | Pour `list`. Ne garde qu’une langue, d’après son code ou son nom anglais, comme `es` ou `Spanish`. |
| `--topic NAME` | Tous | Pour `list`. Ne garde qu’un sujet. Répétez l’option pour plusieurs sujets. |
| `--topics` | Désactivé | Pour `list`. Affiche les langues et les sujets avec le nombre de benchmarks. |
| `--sort ORDER` | `newest` | Pour `list`. L’ordre : `newest` (les plus récents), `recent-downloads` (les plus téléchargés des 30 derniers jours), `downloads` (les plus téléchargés au total) ou `rating` (les mieux notés, ceux qui ont moins de 5 notes à la fin). Tous sauf `newest` demandent une marketplace avec des comptes. |
| `--json` | Désactivé | Pour `list`. Affiche la liste pour d’autres programmes. |
| `--version V` | La plus récente | Pour `show` et `get`. Choisit une version précédente, comme `NAME@V`. |
| `--questions` | Désactivé | Pour `show`. Télécharge le benchmark, affiche les crédits du fichier et chaque question avec sa réponse attendue, et n’enregistre rien. |
| `--offline` | Désactivé | Pour `list` et `show`. Lit la copie de la dernière liste et ne contacte personne. |
| `--out FILE` | Votre bibliothèque | Pour `get`. Écrit un nouveau fichier au lieu d’ajouter le benchmark à la bibliothèque. |
| `--keep-both` | Désactivé | Pour `get`. Ajoute le benchmark même si votre bibliothèque en contient un autre avec ce nom et cette version. Seul le chemin du fichier distingue alors les deux. |
| `--from PLACE` | La marketplace de Modelshot | Pour les trois. Lit une autre marketplace, une adresse `https` ou un dossier. Elle l’emporte sur la variable `MODELSHOT_MARKETPLACE`. |

Essayez un benchmark avec une simulation avant d’interroger un modèle réel :

```sh
modelshot snapshot --model mock:perfect --pack read-sql
```

**Votre propre liste**

Une marketplace est un dossier qui contient le fichier `index.json` et un dossier `listings` avec un fichier par benchmark. Elle peut se trouver sur un disque partagé ou sur un serveur web avec une adresse `https`. Ces commandes la remplissent et n’envoient rien. Ici, `my-quiz` est un benchmark de votre bibliothèque :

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

`prepare` prend un benchmark, y ajoute la description et écrit un nouveau fichier. Le benchmark reste tel quel.

| Option de `prepare` | Par défaut | Contenu |
| --- | --- | --- |
| `--title TEXT` | Obligatoire | Le titre dans la liste, de 3 à 80 caractères |
| `--summary TEXT` | Obligatoire | Ce que teste le benchmark, de 20 à 280 caractères |
| `--author NAME` | Celui du benchmark | Le nom visible par tout le monde, de 2 à 200 caractères |
| `--topics LIST` | Obligatoire | De un à cinq sujets séparés par des virgules, chacun de 2 à 24 lettres, chiffres ou traits d’union. Les majuscules et les accents sont changés en lettres simples, et les espaces en traits d’union. |
| `--language CODE` | `en` | La langue des questions, un code de deux ou trois lettres minuscules. `mul` signifie plusieurs langues. |
| `--name NAME` | Celui du benchmark | Un autre nom court |
| `--version V` | Celle du benchmark | Une autre version |
| `--own-work` | Désactivé | Omet un auteur précédent nommé par le benchmark, car il s’agissait de vous |
| `--terms NAME` | Celle du benchmark, ou `CC-BY-4.0` | La [licence](#share-your-own-benchmark) : `CC-BY-4.0`, `CC0-1.0`, `CC-BY-SA-4.0`, `MIT` ou `Apache-2.0`. Si le benchmark a d’autres conditions, elles restent dans le fichier et dans la liste, sauf `Private` et `Check original terms`. |
| `--out FILE` | Obligatoire sans `--dry-run` | Nom du nouveau fichier |
| `--dry-run` | Désactivé | Vérifie tout et n’écrit rien |

`prepare` refuse un texte qui ressemble à une clé API. Une ligne qui commence par **Check before you share it** (à vérifier avant de partager) signale une adresse e-mail ou un dossier d’un ordinateur personnel, avec le numéro de la question. Elle signale aussi un auteur et des conditions que le benchmark avait déjà. Les conditions précédentes s’appliquent toujours : ne le partagez que si elles le permettent. Le fichier est tout de même enregistré. En cas de problème, corrigez le benchmark et préparez-le de nouveau sous un nouveau nom.

`accept FILE` vérifie de nouveau le fichier préparé, le copie dans le dossier et met la liste à jour. `index` réécrit la liste à partir des fichiers, par exemple après la suppression de l’un d’eux.

| Option | Par défaut | Fonction |
| --- | --- | --- |
| `--catalog FOLDER` | Obligatoire | Le dossier de la marketplace, pour `accept` et `index`. Il doit exister. |
| `--check` | Désactivé | Pour `index`. Ne change rien et se termine avec le code de sortie 1 si un fichier ou la liste contient une erreur. |

Les deux commandes respectent ces règles :

- Une version publiée ne change jamais. Donnez une nouvelle version à un benchmark corrigé dans l’[éditeur](#version-and-credits).
- Un nom court appartient à son premier auteur.
- Deux benchmarks avec des noms courts différents ne peuvent pas avoir le même titre, ni les mêmes questions et réponses dans le même ordre.

> Un fichier publié contient toutes les questions et toutes les réponses attendues. Le retirer du dossier n’a pas d’effet sur les copies déjà téléchargées.

### Commandes de compte de la marketplace

Équivalents dans le terminal des pages de la marketplace qui demandent un compte. La connexion est partagée avec l’application : une seule connexion suffit.

```sh
modelshot marketplace login
modelshot marketplace prepare my-quiz \
    --title "Dates and calendars" \
    --summary "Counts days, finds weekdays and compares time zones." \
    --author "Your name" --topics "dates, planning" --out dates.json
modelshot marketplace publish dates.json
```

La dernière commande ne publie encore rien. Elle indique où lire les conditions et leur date. Répétez-la avec cette date, comme dans `--accept-terms 2026-12-22`, pour les accepter et confirmer que vous avez le droit de partager le fichier.

| Commande | Fonction |
| --- | --- |
| `login` | Affiche un code pour [se connecter](#sign-in-to-a-marketplace) et attend |
| `logout` | Déconnecte cet ordinateur, ou tous vos ordinateurs avec `--everywhere` |
| `account` | Affiche vos benchmarks, vos notes et vos signalements dans [votre compte](#marketplace-account) |
| `publish FILE` | [Publie](#publish-a-benchmark) un fichier écrit par `prepare` |
| `withdraw NAME VERSION` | Retire une version, avec `--yes` |
| `ratings NAME` | Affiche combien de personnes ont donné chaque nombre d’étoiles, et les dernières notes avec leurs commentaires |
| `rate NAME` | [Note](#rate-a-shared-benchmark) le benchmark avec `--stars N`, et un avis écrit dans `--text`. Sans `--text`, un avis écrit précédent reste, et `--text ""` le supprime. |
| `unrate NAME` | Supprime votre note. Seul le texte est supprimé si un modérateur l’a masquée. |
| `report NAME` | [Signale](#report-a-shared-benchmark) un problème avec `--reason` et `--detail` |
| `unreport NUMBER` | Supprime votre signalement. `account` affiche son numéro. |
| `delete-account` | Supprime le compte et ce qu’il a publié, avec `--yes` |
| `moderate` | Le travail des [modérateurs](#moderation-page) |

| Option | Fonction |
| --- | --- |
| `--accept-terms DATE` | Accepte les conditions de cette date dans `publish` |
| `--accept-remarks` | Publie malgré les adresses e-mail ou les chemins personnels trouvés. Une clé bloque toujours la publication. |
| `--version VERSION` | Signale ou masque cette version. Sans cette option, un signalement porte sur la plus récente. |
| `--reason NAME` | `wrong` (faux), `copied` (copié), `private` (privé), `harmful` (nuisible) ou `other` (autre) |
| `--detail TEXT` | Ce que les modérateurs doivent savoir, au moins 10 caractères |
| `--nameless` | Omet votre nom GitHub dans le signalement |
| `--yes` | Confirme `withdraw`, `delete-account` et `moderate close-account`. Sans cette option, ces commandes indiquent seulement ce qui se passerait. |
| `--from ADDRESS` | Utilise une autre marketplace, d’après son adresse `https`. Les commandes proposées dans un message l’incluent alors aussi. |

Les modérateurs commencent par `moderate list`. `moderate read NAME VERSION` affiche les crédits du fichier et chaque question, puis la commande qui approuve exactement ce fichier, avec son `--sha256`. `moderate hide NAME` exige `--version` ou `--every-version`, et la raison dans `--note`. Il clôt aussi les signalements ouverts sur ce qu’il masque. `moderate ratings NAME` affiche le numéro de chaque compte, que `moderate hide-rating NAME` prend dans `--account`. Un masquage ne peut pas être annulé dans Modelshot, et aucune de ces deux commandes ne demande confirmation. `moderate close-reports NAME VERSION` clôt les signalements jusqu’au numéro donné dans `--report`. `moderate close-account NUMBER` exige `--yes`.

> Si le message **The answer did not arrive, so this may have been done.** (la réponse n’est pas arrivée, l’opération a donc peut-être été effectuée) s’affiche, la connexion a été coupée après l’envoi de votre requête. Vérifiez avec `account` avant de la répéter. Après `delete-account`, ne vous connectez pas pour vérifier, car cela créerait un nouveau compte.

### Commandes de clés et de modèles

Enregistrent des clés API, énumèrent les modèles d’un fournisseur et enregistrent des modèles et des profils sous un nom.

**Clé utilisée par une exécution**

Sans option, une exécution prend la clé dans la variable d’environnement du fournisseur. S’il n’y en a pas, elle prend la clé que vous avez enregistrée ici ou dans l’application. Les variables sont `OPENAI_API_KEY`, `ANTHROPIC_API_KEY`, `GEMINI_API_KEY` et `OPENROUTER_API_KEY`.

> Une clé enregistrée ne donne aucune autorisation. Une exécution avec un fournisseur dans le cloud exige `--allow-remote` à chaque fois.

| Valeur de `--key-from` | Origine de la clé |
| --- | --- |
| `auto` | La variable, ou à défaut la clé enregistrée |
| `env` | Uniquement la variable |
| `saved` | Uniquement la clé enregistrée |
| `ask` | Vous la saisissez. Elle n’est ni affichée ni enregistrée. |
| `stdin` | Une ligne de l’entrée standard |

**Enregistrer une clé**

`key` enregistre une clé dans le trousseau de mots de passe de votre système, celui que l’application [utilise](#remember-a-key). Cela fonctionne sous Windows, et sous Linux avec GNOME Keyring. Sous macOS, rien n’est enregistré : utilisez la variable ou `--key-from ask`.

| Commande | Fonction |
| --- | --- |
| `key list` | Indique quelle clé une exécution utiliserait pour chaque fournisseur. N’ouvre rien et ne contacte personne. |
| `key save PROVIDER` | Demande la clé, ne l’affiche pas et l’enregistre. `--stdin` la lit dans l’entrée standard, et `--from-env` prend celle de la variable. |
| `key check PROVIDER` | Demande au fournisseur s’il accepte la clé. Aucune question d’un benchmark n’est envoyée. |
| `key unlock` | Ouvre le trousseau de mots de passe, si votre système l’avait verrouillé |
| `key forget PROVIDER` | Supprime la clé enregistrée. Le trousseau en contient une par fournisseur : la suppression vaut donc aussi pour vos autres dossiers de données. La clé elle-même reste valable jusqu’à sa suppression chez le fournisseur. |

**Modèles d’un fournisseur**

```sh
modelshot models --provider ollama
```

`models` affiche la [liste](#model-list) donnée par le fournisseur. `--search WORDS` n’en garde qu’une partie, `--model ID` indique si un modèle figure dans la liste, et `--json` l’affiche pour d’autres programmes. `key check` et `models` ne contactent un fournisseur dans le cloud qu’avec `--allow-remote`. Ils envoient la clé et aucune question.

**Modèles enregistrés**

```sh
modelshot saved model add ollama llama3.2 --name home
modelshot snapshot --saved-model home
```

`saved model` comprend `list`, `add`, `edit` et `delete`. Ces commandes modifient aussi les [modèles enregistrés](#saved-models) de l’application.

| Option | Fonction |
| --- | --- |
| `--name NAME` | Pour `add` et `edit`. Un nom court de votre choix. |
| `--endpoint URL` | Pour `add` et `edit`. L’adresse d’un serveur sur cet ordinateur. |
| `--from SNAPSHOT` | Pour `add`. Enregistre le modèle d’un instantané. |
| `--id ID` | Pour `edit`. Un autre ID de modèle. |
| `--unset WORD` | Pour `edit`. Supprime le `name` ou l’`endpoint`. |
| `--provider NAME` | Pour `list`. Uniquement les modèles de ce fournisseur. |
| `--json` | Pour `list`. Affiche la liste pour d’autres programmes. |

**Profils de paramètres**

```sh
modelshot saved profile add careful --temperature 0 --retries 2
modelshot snapshot --saved-profile careful --dry-run \
    --provider ollama --model llama3.2
```

`saved profile` comprend `list`, `show`, `add`, `edit`, `copy` et `delete`. `add` et `edit` acceptent les options de paramètres d’un [instantané](#capture-and-repeat-commands), de `--system` à `--max-requests`. `edit` accepte aussi `--name` pour un nouveau nom et `--unset` pour rétablir la valeur par défaut d’un paramètre. `add` peut partir d’un instantané avec `--from SNAPSHOT`, et `--with-system-prompt` reprend aussi son prompt système. `show` avec `--provider` et `--model`, ou avec `--saved-model`, indique ce qu’une exécution demanderait à ce modèle.

Si un message indique que `saved.json` est illisible, `modelshot saved reset` met le fichier de côté et commence une liste vide.

### Commandes de plan d’étude

Vérifient si les niveaux de difficulté se comportent comme prévu, estiment le nombre nécessaire de questions et testent le bac à sable d’exécution de code.

`calibrate` vous aide à voir si le niveau 3 est vraiment plus difficile que le niveau 1. Il regroupe les scores des questions nouvelles par compétence et par niveau. Donnez-lui plusieurs instantanés du même modèle, avec les mêmes paramètres et le même nombre d’essais. Une question présente deux fois ne compte qu’une fois.

```sh
modelshot calibrate latest
```

| Option de `calibrate` | Par défaut | Fonction |
| --- | --- | --- |
| `--method NAME` | `deterministic` | Les notes à utiliser : `deterministic`, `ai` ou `human` |
| `--json` | Désactivé | Affiche le score de chaque question pour d’autres programmes, sans son texte |

Un intervalle à 95 % n’apparaît que pour un ensemble d’au moins 12 questions notées dont les scores ne sont pas tous égaux. Sinon, la commande affiche **95% interval unavailable** (intervalle à 95 % non disponible). Quelques instantanés en disent peu sur les niveaux en général. Un benchmark dont les questions sont fixes n’a pas de questions nouvelles : il n’y a rien à regrouper.

`power` vous aide à décider du nombre de questions. Il estime à quelle fréquence une comparaison détecterait un changement réel. Vous indiquez ce que vous attendez :

| Option de `power` | Par défaut | Fonction |
| --- | --- | --- |
| `--pairs N` | Obligatoire | Nombre de questions répétées, de 1 à 256 |
| `--discordance N` | Obligatoire | Part des questions qui changent dans un sens ou dans l’autre, supérieure à 0 et au plus égale à 1 |
| `--effect N` | Obligatoire | Part perdue moins part gagnée, ou l’inverse. Elle ne peut pas dépasser la discordance. |

```sh
modelshot power --pairs 50 --discordance 0.30 --effect 0.15
```

Ici, 30 % des 50 réponses changent, et un sens l’emporte de 15 points de pourcentage. Le résultat est de 40,67 %. Une étude de cette taille manquerait un tel changement plus souvent qu’elle ne le trouverait. Un effet négatif donne le même résultat qu’un effet positif. L’estimation suppose un seul essai par question, juste ou faux, et des questions indépendantes.

`sandbox` n’a pas d’options. Il vérifie si cet ordinateur peut exécuter dans un conteneur isolé des programmes Rust écrits par un modèle, ce qui exige Docker avec des conteneurs Linux. Il affiche le nom de l’image nécessaire, c’est-à-dire le système préparé à l’intérieur du conteneur. Modelshot ne la télécharge jamais de lui-même. S’il manque quelque chose, la commande l’indique et se termine avec le code de sortie 1. Les exécutions sans `--execute-code` n’en ont pas besoin. Voir [Exécution de code](#code-execution).

## Dépannage

### L’application ne démarre pas

Causes et solutions si aucune fenêtre n’apparaît ou si l’application se ferme immédiatement. Les instantanés enregistrés ne sont pas touchés.

Démarrez l’application depuis un terminal et lisez la dernière ligne. Elle indique ce qui manque, en anglais.

```sh
modelshot-desktop
```

Si l’application provient d’un paquet, ouvrez le terminal dans son dossier. Sous Linux, saisissez `./modelshot-desktop`, sur un Mac `./Modelshot.app/Contents/MacOS/modelshot-desktop`. La ligne commence par `Modelshot desktop`. Sous Windows, saisissez `.\modelshot-desktop.exe 2>&1 | ForEach-Object { "$_" }` dans PowerShell. Sans la dernière partie, l’application n’y affiche rien.

| La ligne contient | Que faire |
| --- | --- |
| **A graphical session is required.** | Le terminal n’a pas d’écran, par exemple sur un ordinateur distant. Démarrez l’application depuis le bureau, ou utilisez la [ligne de commande](#command-line-basics). |
| **Missing Linux keyboard libraries.** | Installez les paquets ci-dessous. |
| **MODELSHOT_HOME must be an absolute path** | La variable contient un chemin court comme `work`. Écrivez-le en entier, comme `/home/ana/work`, ou supprimez la variable. |
| **could not find a user data folder. Set MODELSHOT_HOME** | Le système n’indique pas de dossier personnel. Définissez la variable. Voir [Dossier de données](#data-folder). |
| **cannot save a file in the folder** | Le dossier de données ne peut pas être créé ou lu. Le reste de la ligne en donne la raison, comme une autorisation manquante ou un disque plein. |
| **Failed to open connection to X server** | La variable `DISPLAY` désigne un écran qui ne répond pas. Démarrez l’application depuis un terminal de votre bureau. |
| Un autre texte avec **winit** ou **glutin** | Le pilote graphique ou la session de bureau a un problème. Mettez le pilote à jour. Sous Linux, installez aussi les paquets ci-dessous. |

Sous Debian ou Ubuntu :

```sh
sudo apt-get install libx11-6 libxcursor1 libxi6 libxrandr2 \
  libxcb1 libxkbcommon0 libxkbcommon-x11-0 libwayland-client0 \
  libegl1 libgl1 libgl1-mesa-dri
```

Sous Windows, l’application a besoin de Direct3D 12. Si aucune fenêtre n’apparaît, mettez à jour Windows et le pilote graphique. Sans carte graphique, comme dans beaucoup de machines virtuelles, le processeur dessine la fenêtre et un changement peut mettre une seconde ou plus à s’afficher.

Si le système indique que le programme ne peut pas être exécuté, le paquet est peut-être destiné à un autre processeur ou à un autre système. Prenez celui qui convient au vôtre. Les paquets ne sont pas signés par un éditeur vérifié, et votre système peut donc afficher un avertissement. Laissez sa protection activée, et n’ignorez jamais un avertissement selon lequel l’application est endommagée ou dangereuse. Comparez le paquet à sa somme de contrôle sur la [page des versions](https://github.com/occarjlg6/modelshot/releases), ou compilez l’application à partir du code source.

Si le texte est trop grand ou trop petit, maintenez Ctrl et appuyez sur `-` ou `+`. Ctrl et `0` rétablissent la taille par défaut. Voir [Taille du texte](#text-size). Pour ramener toute l’apparence à son état d’origine, utilisez [Rétablir les valeurs par défaut](#restore-defaults).

Si la fenêtre s’ouvre avec un message, l’application fonctionne :

- **L’instantané épinglé est introuvable ou a changé : plus aucune référence n’est épinglée. Choisissez-en une dans Instantanés.** Le fichier a été déplacé, supprimé ou modifié. Épinglez une autre [référence](#baseline).
- **Impossible de lire preferences.json. Modelshot a démarré avec les valeurs par défaut hors ligne.** Voir [Préférences endommagées](#damaged-preferences).
- **Modelshot s’est fermé avant l’enregistrement de ce benchmark. Le revoici.** Le brouillon est ouvert dans **Benchmarks**. Enregistrez-le ou supprimez-le. Le texte collé depuis une feuille de calcul mais pas encore ajouté revient aussi. S’il peut contenir une clé API, Modelshot ne le garde pas et le signale.
- **Impossible d’ouvrir**, puis le nom d’un fichier que vous avez ouvert en même temps que l’application. Voir [Un fichier ne s’ouvre pas](#a-file-does-not-open).

### Une exécution ne démarre pas

Causes et solutions si le bouton d’exécution est grisé ou si un message apparaît à la place d’une exécution. Aucune question n’a été envoyée et rien n’a été facturé.

Si le bouton principal est grisé, la ligne placée dessous indique ce qui manque :

| Ligne sous le bouton | Que faire |
| --- | --- |
| **Saisissez un identifiant de modèle pour continuer.** | Saisissez le [nom](#model-identifier) exact que le fournisseur utilise, ou choisissez-le avec **Charger les modèles**. |
| **Saisissez un nom de modèle pour importer les réponses.** | Saisissez le nom du modèle qui a donné les réponses. |
| **Corrigez le problème ci-dessus pour continuer.** | La raison figure en rouge dans le formulaire. |
| **Corrigez le problème signalé à côté de ce panneau pour continuer.** | La raison figure en rouge à côté du panneau. |
| **Il manque encore une clé API et votre autorisation.** | Saisissez la [clé API](#api-key) et cochez la case pour [autoriser l’exécution](#authorize-a-run). La ligne n’indique que ce qui manque. |
| **Corrigez la fréquence pour continuer.** | Écrivez la [fréquence](#interval) sous la forme d’un nombre et d’une unité, comme `30m`. |
| **La référence et le modèle doivent être tous deux réels ou tous deux simulés.** | Une planification compare chaque exécution à la référence. Choisissez un modèle du même type que la [référence](#baseline), ou une autre référence. |
| **Les imports manuels ne peuvent pas être planifiés. Choisissez un autre fournisseur.** | Ce texte remplace le bouton. Une planification a besoin d’un modèle qui répond de lui-même. |

Si un texte en rouge nomme une valeur, celle-ci est hors de ses limites, comme **La température doit être comprise entre 0 et 2.** Écrivez les décimales avec un point ou une virgule, comme dans `0.7` ou `0,7`. Les champs facultatifs peuvent rester vides. Les valeurs figurent sous **Paramètres avancés** ou sur la page qui précède l’exécution. Autres textes en rouge :

- Un texte qui commence par **L’adresse du serveur doit être http://** signifie que l’[adresse du serveur](#server-address) contient un chemin comme `/v1`, ou désigne un autre ordinateur. Écrivez-la sous la forme `http://127.0.0.1:8080`.
- **Le prompt système dépasse 16 Kio.** Raccourcissez le [prompt système](#system-prompt). 16 Kio correspondent à environ 16 000 lettres simples.
- **La graine doit être un nombre entier compris entre 0 et 18446744073709551615.** Vous pouvez aussi laisser la [graine](#seed) vide.
- **Identifiant de modèle Google Gemini non valide. Supprimez « models/ » au début.** Saisissez uniquement le nom.
- **Refus d’utiliser ou d’enregistrer des données qui contiennent la clé d’un fournisseur** signifie que votre clé API figure dans une question, un nom ou un prompt système. Supprimez-la à cet endroit.
- **Impossible de générer une question différente** signifie qu’aucune autre question n’a pu être créée à partir de ce nombre. Utilisez une autre [graine](#seed).

Si le message concerne la clé API :

| Message | Que faire |
| --- | --- |
| **Cette clé semble destinée à OpenRouter, pas à OpenAI.** | Choisissez le fournisseur auquel appartient la clé. |
| **La clé est incomplète ou contient des espaces. Copiez-la de nouveau.** | Il manque une partie de la clé, ou autre chose a été copié avec elle. |
| **OpenAI n’a pas accepté cette clé. Copiez-la de nouveau ou créez-en une autre.** | Le fournisseur a refusé la clé. Vérifiez dans votre compte si elle existe encore. |

Si la liste des modèles n’apparaît pas, vous pouvez tout de même lancer l’exécution. **Charger les modèles** aide seulement à choisir un nom, et vous pouvez saisir le nom exact à la place.

| Message | Que faire |
| --- | --- |
| **Aucun serveur ne répond à l’adresse http://127.0.0.1:8080. Démarrez le serveur, ou modifiez son adresse dans « Paramètres avancés ».** | Le [serveur](#server-address) de cet ordinateur n’est pas démarré, ou utilise un autre port. |
| **Impossible de joindre OpenAI. Vérifiez la connexion Internet, puis réessayez.** | Vérifiez votre connexion, ainsi que le pare-feu ou le proxy si vous en avez un. Modelshot utilise le proxy indiqué dans `HTTPS_PROXY` ou, à défaut, celui saisi à la main dans Windows ou macOS. Il ne lit pas de script de configuration. Si votre réseau en utilise un, définissez vous-même la variable, par exemple sur `http://proxy.example:8080`. |
| **OpenAI limite les requêtes. Réessayez dans un instant.** | Attendez, ou saisissez le nom. |
| **OpenAI ne permet pas à cette clé d’obtenir la liste des modèles. Vous pouvez tout de même saisir l’ID exact.** | La clé a des droits limités. Elle peut tout de même fonctionner pour une exécution. |
| **Votre serveur local exige une clé, mais Modelshot n’en envoie pas aux serveurs locaux.** | Désactivez la clé dans les paramètres de ce serveur. |
| **La liste fournie par Ollama est vide. Vous pouvez tout de même saisir un ID exact.** | Aucun modèle n’y est installé. Installez-en d’abord un. |

Si la clé ne peut pas être conservée, elle reste utilisable jusqu’à la fermeture de l’application. Vous pouvez lancer l’exécution et vous en occuper plus tard. Voir [Conserver une clé](#remember-a-key).

| Message | Que faire |
| --- | --- |
| **Votre clé est enregistrée. Le trousseau de mots de passe est verrouillé.** | Choisissez **Déverrouiller** et saisissez le mot de passe que demande votre système, ou saisissez la clé pour cette session. |
| **La clé n’a pas été enregistrée, car le trousseau de mots de passe est resté verrouillé.** | Cochez de nouveau la case et saisissez le mot de passe dans la fenêtre de votre système. |
| **La clé n’a pas été enregistrée, car aucun trousseau de mots de passe n’est disponible sur cet ordinateur.** | Sous Linux, Modelshot a besoin de GNOME Keyring dans votre session de bureau. Sans lui, saisissez la clé après chaque démarrage. |
| **Votre trousseau de mots de passe n’a pas de mot de passe : la clé y serait stockée en clair. Elle n’a pas été enregistrée.** | Définissez un mot de passe pour le trousseau dans les paramètres de votre système, puis cochez de nouveau la case. |
| **Votre clé enregistrée n’a pas pu être lue.** | Saisissez de nouveau la clé. |

Ces messages peuvent apparaître après un clic sur le bouton :

- **Impossible d’initialiser un client HTTPS vérifié.** Les certificats de votre système ne peuvent pas être utilisés, et aucune connexion sûre n’est donc possible. Mettez votre système à jour.
- **Les fichiers de ce disque ne peuvent pas être verrouillés : deux programmes pourraient en modifier un en même temps.** Utilisez un [dossier de données](#data-folder) sur un disque de cet ordinateur, et non sur un disque réseau.
- **Une exécution est déjà en cours.** Attendez sa fin, ou arrêtez-la.

Ces messages n’apparaissent que dans un terminal :

- **remote access requires explicit --allow-remote** vous demande l’autorisation d’envoyer les questions et de payer.
- **there is no key for OpenAI** et **OPENAI_API_KEY is set, but its text is too short to be a key** sont accompagnés des façons d’en fournir une. Voir [Commandes de clés et de modèles](#key-and-model-commands).
- **the key in OPENAI_API_KEY cannot be used** et la raison signifient que la variable contient autre chose. Aucune autre clé n’est alors utilisée. Corrigez la variable ou supprimez-la.
- **select --provider explicitly for this model** signifie que votre valeur par défaut est une simulation. Indiquez aussi le fournisseur.
- **specify --model when switching providers** nomme l’option à ajouter. **this snapshot was taken at** et une adresse vous demandent d’indiquer avec `--endpoint` si le même serveur doit répondre de nouveau.
- **a simulation sends no requests** et une option signifient que votre modèle est une simulation, qui n’accepte pas de paramètres. Choisissez un modèle réel, ou retirez cette option. **reasoning effort is unsupported by this provider** vous demande aussi de la retirer.
- **is the short name of a model you saved** demande `--saved-model` à la place de `--model`. Si vous voulez un autre modèle qui a exactement cet ID, ajoutez aussi `--provider`. Le message nomme alors la commande qui l’enregistre.
- **this name is taken by** et un fichier qui se termine par `.pending` signifient qu’une exécution précédente avec ce nom a été interrompue, ou est encore en cours. [Récupérez-la](#export-and-history-commands) et supprimez ce fichier, ou choisissez un autre nom.
- **cannot save a file in the folder** et la raison apparaissent souvent avant la première requête, suivis de **Nothing was sent** (rien n’a été envoyé). Libérez de la place, ou choisissez un autre dossier. Après une requête, le message indique ce qui est conservé et ce qui est perdu.
- **The judge answered, but its verdict could not be kept.** Aucun fichier n’a pu enregistrer le verdict du juge, et la requête peut avoir entraîné des frais. **The last answer is lost** signale la même chose pour la dernière réponse d’une exécution, et la commande qui suit enregistre les réponses précédentes. **no answer of this run is kept** signifie qu’il ne reste rien à enregistrer.
- **the output could not be written** et une raison, comme un disque plein, signifient que le texte destiné à l’écran ou à votre fichier a été tronqué. Si le message nomme un instantané, celui-ci est enregistré. S’il n’en nomme aucun, aucun instantané n’a été créé.
- **the snapshot could not be saved in the file you named, so it is in your history** signifie qu’aucune réponse n’est perdue. Le message nomme le fichier.
- **the run ended early, because the file for its answers took no more** signifie souvent que le disque est plein. Les réponses reçues sont enregistrées. Libérez de la place et prenez un nouvel instantané. Si le message indique qu’un instantané contient au plus 64 Mio, réduisez le nombre de questions ou d’essais, car les réponses sont trop longues pour un seul fichier.
- **the snapshot is saved in** un fichier, **but the file with the answers of its run could not be moved away** signifie que rien ne manque. Supprimez le fichier qui se termine par `.pending`.
- **the schedule ended after 1 of 3 runs** et une raison apparaissent quand `watch` se termine avant la fin prévue. Le message nomme alors la commande qui continue avec les exécutions restantes. Ajoutez les autres options que vous aviez données. Si le montant de `--stop-at` est épuisé, cette commande n’est pas proposée.

### Échec des requêtes

Erreurs renvoyées par un fournisseur ou un serveur local. Une requête qui échoue laisse la réponse sans note et n’est jamais notée comme fausse.

Si aucune réponse n’est arrivée en entier, le message commence par **Aucune réponse n’a pu être notée.** et donne la raison du premier échec :

| Raison | Que faire |
| --- | --- |
| **Le fournisseur n’a pas accepté la clé API (HTTP 401).** | La clé est fausse ou révoquée, ou n’a pas le droit d’utiliser ce modèle. HTTP 403 et HTTP 400 API_KEY_INVALID signifient la même chose. Saisissez une autre [clé API](#api-key). |
| **Le serveur local demande un mot de passe ou une clé (HTTP 401).** | Désactivez cette exigence sur le serveur. Modelshot n’envoie aucune clé à un serveur de cet ordinateur. |
| **Le fournisseur a refusé la requête en raison de sa limite de débit.** | C’est l’erreur HTTP 429. Vous avez envoyé trop de requêtes en peu de temps, ou le quota ou le crédit de votre compte est épuisé. Attendez, ou vérifiez votre compte. |
| **Modèle ou adresse introuvable (HTTP 404).** | Vérifiez l’[identifiant du modèle](#model-identifier) lettre par lettre. |
| **Le fournisseur a renvoyé une erreur (HTTP 500).** | Les nombres à partir de 500 signifient un problème chez le fournisseur. Réessayez plus tard. S’il s’agit d’un serveur de cet ordinateur, consultez ce que le serveur lui-même indique. 400 signifie que le modèle n’existe pas sous ce nom, ou qu’il n’accepte pas une option, comme la [température](#temperature) ou l’[effort de raisonnement](#reasoning-effort). Corrigez l’[identifiant](#model-identifier), ou laissez l’option vide. |
| **La question et sa réponse ne tiennent pas dans le contexte du modèle.** | Le contexte est ce qu’un modèle peut prendre en compte à la fois. Choisissez un modèle avec un contexte plus long. Modelshot demande lui-même assez de contexte à Ollama. Démarrez tout autre serveur de cet ordinateur avec un contexte plus long. Avec la difficulté **Mixte**, une question et sa réponse demandent jusqu’à 8 000 tokens dans **Rapide** et 35 000 dans **Standard** et **Approfondi**. Au niveau 3, toutes les tailles en demandent 35 000. Une limite de tokens de sortie supérieure à 512 s’y ajoute. |
| **Le fournisseur est injoignable.** | Vérifiez votre connexion Internet. |
| **Le serveur local n’a pas répondu.** | Démarrez le serveur sur cet ordinateur, et comparez son port à celui de l’[adresse du serveur](#server-address). |
| **Le modèle n’a pas répondu à temps.** | Augmentez le [délai d’attente](#timeout), ou vérifiez que le serveur n’est pas surchargé. |
| **Les réponses ont été tronquées à la limite de tokens de sortie.** | Augmentez la [limite de tokens de sortie](#output-token-cap). Un modèle qui raisonne avant de répondre a besoin de plus de place. |
| **Les réponses ont été tronquées parce que le contexte du modèle était plein.** | La question a laissé trop peu de place à la réponse. Choisissez un modèle avec un contexte plus long, ou démarrez le serveur local avec un contexte plus long. Augmenter la limite de tokens de sortie n’y change rien. |
| **Le fournisseur a signalé un refus au lieu d’une réponse.** | Le modèle ou un filtre a refusé. Un autre modèle répondra peut-être. |
| **Le contenu reçu n’a pas pu être interprété comme une réponse, ou il dépasse 32 Kio.** | Vérifiez que vous avez choisi le bon fournisseur pour ce serveur. Si la réponse était trop longue, baissez la [limite de sortie](#output-token-cap). |
| **Le fournisseur n’a pas confirmé que sa réponse était complète.** | Lisez les réponses dans **Réponses**. Le serveur les termine de manière inhabituelle. |
| **La réponse a été supprimée, car elle répétait une clé.** | La réponse contenait votre clé. Créez une nouvelle clé et révoquez l’ancienne. |

Si seules certaines requêtes ont échoué, ouvrez l’instantané, choisissez **Réponses**, puis **Non notées**. Chaque réponse est accompagnée d’un état, comme **Délai dépassé** ou **Limite du fournisseur**. [État des réponses](#response-statuses) explique chacun d’eux. **Non notées** affiche aussi les réponses complètes qui attendent une [évaluation](#review-an-answer).

Le numéro HTTP est un code de la réponse du serveur. Il figure sous **Métadonnées de la réponse**, en dessous d’une réponse, après le mot `finish`, comme dans `HTTP 429`.

L’exécution s’arrête avant la fin quand d’autres requêtes ne feraient qu’augmenter le coût. Les questions restantes figurent alors avec l’état **Non envoyée**. Si des réponses étaient arrivées, un message commence par **L’exécution s’est arrêtée après des échecs précédents**, avec le nombre de requêtes qui n’ont pas été envoyées et la raison. Avec une [limite en USD](#stop-after-reported-usd), une exécution se termine aussi quand le coût de sa dernière requête est inconnu. Le message commence alors par **La dernière requête a échoué et son coût est inconnu** ou **Le fournisseur n’a pas communiqué la totalité du coût de la dernière requête**. L’exécution s’arrête :

- après HTTP 401, 403 ou 400 API_KEY_INVALID
- après une réponse qui répète votre clé
- après trois fois de suite le même échec, s’il s’agit de **Délai dépassé**, **Limite du fournisseur**, **Erreur réseau** ou **Erreur du fournisseur** (une question trop longue ne compte pas dès qu’une autre a sa réponse)
- si le fournisseur demande une attente de plus de 30 secondes, ou plus longue que votre délai d’attente

Les réponses arrivées avant l’échec restent dans l’instantané. Résolvez le problème et prenez un nouvel instantané, ou [retestez](#recheck) la même référence. [Réessais](#retries) répète automatiquement une requête après un échec de courte durée, mais chaque tentative peut être facturée.

> Une requête qui a dépassé le délai ou a été arrêtée peut tout de même être facturée. Consultez la page de consommation de votre fournisseur avant de répéter une exécution.

Si une exécution s’est terminée sans instantané :

- **L’exécution n’a pas été enregistrée comme instantané. Résolvez le problème, puis choisissez « Récupérer hors ligne » dans Instantanés pour enregistrer les réponses conservées.** La première partie du message nomme le problème, comme un disque plein, et indique si la dernière réponse est perdue.
- **Une exécution a été interrompue** sur la page Instantanés signifie que l’application s’est fermée pendant une exécution. **Récupérer hors ligne** enregistre les réponses reçues et n’envoie rien. Voir [Exécutions interrompues, fichiers endommagés ou en double](#interrupted-damaged-and-duplicate-files).

Si une planification se termine avant la fin prévue, le message commence par **La planification s’est arrêtée.** Les exécutions précédentes sont enregistrées.

| Raison | Signification |
| --- | --- |
| **Aucune réponse n’a pu être notée.** | Dans la dernière exécution, aucune réponse n’est arrivée en entier. La raison figure à la suite et est expliquée dans le tableau ci-dessus. Résolvez le problème, puis démarrez de nouveau la [planification](#schedule). |
| **L’exécution s’est arrêtée après des échecs précédents** ou **La prise de l’instantané a échoué ou s’est arrêtée avant la fin.** | Certaines réponses sont arrivées dans la dernière exécution, mais celle-ci s’est arrêtée avant la fin. Ouvrez son instantané, résolvez le problème, puis démarrez de nouveau la planification. |
| **Les dépenses communiquées par le fournisseur ont atteint le seuil d’arrêt de la session.** | Le montant de [Arrêt après ce coût communiqué (USD)](#stop-after-reported-usd) a été atteint. |
| **Le fournisseur n’a pas communiqué la totalité du coût de la dernière exécution : le seuil de dépenses ne peut donc pas fonctionner.** | Un coût manquait, ou un autre compte en paie une partie. Consultez le coût dans votre compte avant de recommencer. |

Si le message **La marketplace n’est pas disponible** s’affiche, la liste des benchmarks n’a pas pu être lue. Elle provient de `api.modelshot.dev` et exige une connexion Internet. La page donne la raison, comme **Vérifiez votre connexion Internet et réessayez.** ou **Elle a reçu trop de requêtes. Réessayez dans quelques minutes.** Choisissez **Réessayer** quand la cause a disparu. Les benchmarks déjà téléchargés fonctionnent sans connexion. Voir [Page Marketplace](#marketplace-page).

### Un fichier ne s’ouvre pas

Messages affichés quand un fichier ne peut pas être vérifié ou lu. Le fichier n’est pas modifié.

Aucun outil ne répare un instantané endommagé : conservez une [sauvegarde](#back-up-or-move-your-data).

Le message commence par **Impossible d’ouvrir** et le nom du fichier. Dans un terminal, il commence par **cannot read** et donne la raison plus brièvement, comme **The file was changed or damaged after it was saved.** (le fichier a été modifié ou endommagé après son enregistrement). Pour un instantané, l’application ajoute l’un de ces messages :

| Message | Signification et solution |
| --- | --- |
| **Ce fichier n’existe pas.** | Il a été déplacé, renommé ou supprimé. S’il figure encore dans la liste, choisissez **Reconstruire l’index** dans **Outils**. |
| **Le SHA-256 de l’instantané ne correspond pas.** | Le contenu a changé après l’enregistrement, à cause d’une modification ou d’une copie endommagée. Copiez de nouveau le fichier depuis sa source. |
| **Le fichier n’est pas un instantané, ou il est endommagé.** | C’est un autre type de fichier, ou il en manque une partie. |
| **JSON de l’instantané non valide** | Des parties du fichier manquent ou sont inconnues : il a été modifié ou endommagé. Copiez-le à nouveau depuis sa source. |
| **Ce fichier vient d’une version plus récente de Modelshot. Mettez Modelshot à jour.** | Installez la version la plus récente. Le fichier n’est pas endommagé. |
| **Données enregistrées, cas d’exécution, paramètres ou notation incohérents.** | Les parties du fichier ne concordent pas. Ne vous fiez pas à ses scores. |
| **Les questions enregistrées diffèrent de celles du générateur.** | Les questions ne sont pas celles que donne cette graine. Ne vous fiez pas à ses scores. |
| **L’instantané dépasse la limite de 64 Mio.** | Le fichier est trop volumineux pour être ouvert. |
| **Erreur de lecture ou d’écriture de l’instantané** | Le disque ou le système a refusé la lecture. Le reste de la ligne en donne la raison, comme une autorisation manquante. |
| **Refus d’utiliser ou d’enregistrer des données qui contiennent la clé d’un fournisseur** | Le fichier contient une clé API que vous utilisez sur cet ordinateur. D’autres personnes l’ont peut-être vue : révoquez cette clé chez son fournisseur. |

Un fichier de votre dossier `snapshots` qui échoue à la vérification figure comme **Instantané non valide** sur la page Instantanés. Voir [Exécutions interrompues, fichiers endommagés ou en double](#interrupted-damaged-and-duplicate-files).

Si vous déposez un fichier sur la fenêtre, l’un de ces messages peut apparaître :

- **Attendez la fin de cette exécution, puis déposez de nouveau le fichier.** Une exécution est en cours.
- **Enregistrez ou annulez l’évaluation de la réponse, puis déposez de nouveau le fichier.** Le formulaire **Évaluer la réponse** est ouvert.

Pour le fichier d’une exécution interrompue :

- **Cette exécution est encore en cours. Attendez qu’elle se termine ou arrêtez-la.** Elle a lieu dans une autre fenêtre ou dans un terminal.
- **Les réponses de ce fichier ne peuvent pas être lues.** Il est endommagé, ou une version plus récente de Modelshot l’a créé. Mettez Modelshot à jour, ou déplacez le fichier ailleurs.
- **Cet instantané est terminé : il n’y a rien à récupérer.** Ouvrez-le comme n’importe quel autre. Dans un terminal, `modelshot inspect` suivi de son nom le lit.
- **Cette exécution n’est plus en attente.** Elle s’est terminée, ou une autre fenêtre l’a déjà récupérée.

La feuille de réponses est un autre type de fichier, que vous remplissez pour un [import manuel](#manual-import). Elle est accompagnée d’un second fichier avec le même nom et l’extension `.private.json`, appelé fichier privé associé.

| Message | Que faire |
| --- | --- |
| **Il lui faut le fichier**, puis un nom qui se termine par `.private.json` | Le fichier privé associé manque. Placez-le à côté de la feuille, avec le nom complet de la feuille au début, comme `sheet.json.private.json`. |
| **le fichier privé qui se trouve à côté ne vont pas ensemble** | Les deux fichiers proviennent de feuilles différentes. Utilisez deux fichiers enregistrés ensemble. |
| **11 au lieu de 12** | Une entrée a été supprimée ou ajoutée. Rétablissez les entrées d’origine. |
| **l’entrée 2 (replay-002) de la feuille de réponses a une question, un prompt ou un essai qui ne correspond pas, ou une réponse de plus de 32 Kio** | Rétablissez la question de cette entrée et sa place, ou raccourcissez la réponse. |
| **champ "anser" inconnu** ou un autre texte avec une ligne et une colonne | Il y a une faute de frappe à cet endroit, souvent un guillemet ou une virgule qui manque. |

Si vous ne pouvez pas réparer la feuille, préparez-en une autre. La même [graine](#seed) et les mêmes paramètres donnent les mêmes questions, et vous pouvez y copier vos réponses.

Quand vous enregistrez un fichier, **existe déjà. Choisissez un nouveau nom de fichier pour conserver l’original** ou **Ce rapport existe déjà. Choisissez un autre nom de fichier.** signifie que le nom est pris. Modelshot ne remplace jamais un fichier existant par un résultat. **Impossible d’enregistrer le rapport** est suivi de la raison. Sous Windows, **Windows ne peut pas donner à un fichier le nom** signifie que le nom contient un caractère comme `:` ou `?`, ou qu’il est réservé, comme `CON`. Choisissez-en un autre.

### Instantanés non comparables

Deux instantanés ne peuvent être comparés que s’ils ont posé les mêmes questions selon les mêmes règles de notation. Sinon, Modelshot énumère les différences.

La page indique alors **Ces instantanés ne peuvent pas être appariés, car ils n’ont pas posé les mêmes questions de la même façon.** Le tableau en dessous marque chaque ligne par **Idem** ou **Différence** :

| Ligne | Éléments qui doivent correspondre |
| --- | --- |
| **Réponses** | Toutes deux **Simulées** ou toutes deux **Réelles** |
| **Benchmark** | Le même benchmark et la même version, la même taille, le même niveau et les mêmes questions supplémentaires |
| **Graine des questions répétées** | Le même nombre. Il détermine les questions posées. |
| **Essais** | Le même nombre d’essais pour chaque question |
| **Règles de notation** | La même version des règles qui attribuent les points, et les mêmes [méthodes de notation](#grading-method) |

Que faire :

- Si **Réponses** diffère, choisissez deux instantanés du même type. Une simulation ne mesure pas un modèle réel.
- Si une autre ligne diffère, ouvrez l’instantané le plus ancien et choisissez [Retester](#recheck). Les mêmes questions sont posées de nouveau, et l’instantané obtenu est comparable.

Le modèle et ses paramètres peuvent différer. Une comparaison énumère ces différences dans son onglet **Analyse**, sous **Paramètres différents**. Voir [Limites d’une comparaison](#limits-of-a-comparison).

S’il n’y a pas de tableau, l’un des fichiers provient de la première version de Modelshot. Un tel fichier n’a pas de bouton **Retester**. Prenez un nouvel instantané et utilisez-le comme référence. Si les deux fichiers proviennent de la première version, la page indique **Ouvrez « Exporter le rapport » pour comparer hors ligne les deux exemples à l’ancien format.** Le rapport compare les deux. Voir [Exporter un rapport](#export-a-report). Dans un terminal, `modelshot compare` les compare aussi.

Dans un formulaire, avant une exécution, ces messages peuvent s’afficher :

- **Une simulation ne peut pas être comparée à une exécution réelle.** Vous pouvez tout de même prendre cet instantané et le lire, mais pas le comparer à la [référence](#baseline) épinglée.
- **La référence contient de vraies réponses. Une simulation ne peut pas la répéter.** Choisissez un modèle réel pour cette planification.
- **La référence est une simulation. Prenez d’abord un instantané avec OpenAI, puis planifiez de nouveaux tests.** Le message nomme le fournisseur que vous avez choisi. **Prendre cet instantané** ouvre le formulaire avec votre modèle.

Ces messages n’apparaissent que dans un terminal :

- **incompatible runs: simulation and real results cannot be combined** signifie que l’un des deux instantanés est une simulation.
- **incompatible runs: use recheck to preserve replay seed, suite, repetitions and grader** a la même cause et la même solution que le tableau ci-dessus.
- **cannot compare different snapshot schemas** signifie que l’un des deux provient de la première version.
- **no comparable replay answers. Regression check is inconclusive.** Les questions correspondent, mais aucune paire n’a deux notes.
- **both snapshots hold the same answers, and only the grades can differ. Regression check is inconclusive.** L’un est une copie renotée ou évaluée de l’autre. Comparez avec un instantané d’une autre exécution.
- **observed a lower replay task score.** C’est le résultat que vous avez demandé avec `--fail-on-regression`, pas un défaut.

### Benchmark refusé

Erreurs de validation affichées quand vous enregistrez, importez ou téléchargez un benchmark.

Pendant la rédaction d’un benchmark, l’[éditeur de benchmark](#benchmark-editor) signale le problème à côté du champ ou de la question :

| Message | Que faire |
| --- | --- |
| **Donnez un nom au benchmark.** | Remplissez le nom. Il doit contenir au moins une lettre de A à Z ou un chiffre. |
| **Sélectionnez au moins une question.** ou **Ajoutez une question.** | Cochez une question dans la liste, ou écrivez-en une. |
| **Un benchmark contient au maximum 50 questions. Supprimez-en quelques-unes.** | Répartissez les questions entre deux benchmarks. |
| **Même contenu que la question 3.** | Modifiez ou supprimez l’une des deux. |
| **Ajoutez la bonne réponse.** | La [vérification de la réponse](#grading-method) a besoin d’un élément de comparaison. |
| **Cette réponse ne peut pas être vérifiée comme réponse courte.** et ce qu’il faut faire | La vérification choisie ne lit qu’une ligne et ne compare pas la plupart des signes. Elle ne convient donc pas à une réponse composée uniquement de signes. Raccourcissez la réponse, ou choisissez une autre vérification. |
| **La virgule peut indiquer les milliers ou les décimales. Écrivez le nombre sans virgule, ou avec un point pour les décimales.** | `1,234` dépasse mille dans certains pays et représente un nombre décimal dans d’autres. |
| **Raccourcissez la question à 96 Kio.** | Le texte est trop long. Les limites sont de 8 Kio pour la réponse, de 4 Kio pour l’explication et de 1 Kio pour chaque critère. |
| **Écrivez de 3 à 128 variantes de cette question.** | Voir [Variantes d’une question](#question-versions). |
| **Ajoutez un critère.** | Une question jugée par une personne ou une IA exige de 1 à 12 critères. |
| **Écrivez la réponse en JSON, par exemple {"city": "Paris"}.** | Utilisez de 1 à 12 champs nommés entre accolades. |
| **Votre bibliothèque contient déjà cette version. Écrivez-en une autre.** | Augmentez le numéro. Voir [Version et crédits](#version-and-credits). |
| **Remplissez les quatre crédits, chacun sur une seule ligne.** | L’auteur, la source, la sélection et la licence. |

Un Kio correspond à 1 024 lettres simples. Les lettres accentuées et les autres écritures prennent plus de place.

Pour des questions issues d’un tableur :

- **Enregistrez la feuille de calcul au format CSV et choisissez ce fichier, ou copiez ses deux colonnes et collez-les dans un nouveau benchmark.** Modelshot ne lit pas directement le fichier d’un tableur. CSV est un format de texte simple que les tableurs peuvent enregistrer.
- **Chaque ligne doit contenir une question et sa réponse. Copiez les deux colonnes à la fois.** Aucune des lignes collées ne contient les deux.
- **Ce fichier dépasse 1 Mio. Un benchmark contient au maximum 50 questions : ne gardez que leurs lignes.**

Voir [Importer depuis un tableur](#import-from-a-spreadsheet).

Pour un fichier de benchmark, le message nomme le fichier, puis affiche **benchmark non valide :** et la raison. Ces mots signifient seulement que le benchmark enfreint une règle. Demandez un fichier corrigé à son auteur, ou corrigez-le vous-même :

| Message | Signification |
| --- | --- |
| **indiquez un nom, une version et de 1 à 50 questions** | Le nom ou la version manque, dépasse 64 signes ou contient d’autres signes que des lettres, des chiffres, `-`, `_` et `.`, ou le nombre de questions est incorrect. Une question compte une seule fois, avec toutes ses variantes. |
| **schéma 1 attendu, avec un identifiant unique par question** | Deux questions ont le même ID. |
| **ce benchmark nécessite une version plus récente de Modelshot.** | Le fichier a un format plus récent, que cette version ne connaît pas. Installez la version la plus récente. |
| **indiquez l’auteur, la licence, la source et la sélection, chacun sur une seule ligne** | Un crédit est vide ou contient un saut de ligne. |
| **prompt en double, champ vide ou trop long** | Deux questions sont identiques, un champ est vide, ou un texte est trop long. |
| **la difficulté doit être 1, 2 ou 3** et des messages semblables sur la catégorie, la compétence ou les variantes | Une étiquette manque ou n’est pas autorisée. Utilisez de 1 à 64 lettres, chiffres, traits d’union, tirets bas ou points. Toutes les questions ont une seule variante, ou toutes en ont de 3 à 128. |
| **BBEH exige un manifeste avec un numéro de version** | Le fichier contient une question notée selon la règle [Réponse courte (BBEH v1)](#grading), mais pas de crédits. |
| **une réponse courte tient sur une seule ligne**, **une réponse courte contient jusqu’à 500 caractères**, **une virgule devant trois chiffres peut indiquer les milliers ou les décimales** ou **aucune réponse d’un modèle ne pourrait correspondre à cette réponse courte** | La réponse attendue d’une question ne convient pas à la [vérification des réponses courtes](#grading-method). |
| **les questions à réponse rédigée exigent de 1 à 12 critères explicites** | Une question destinée à un juge n’a pas de critères ou en a trop. |
| **json_fields attend un objet de 1 à 12 champs nommés** | La réponse attendue n’est pas une liste de valeurs nommées. |
| **les variantes json_fields d’une même question doivent utiliser les mêmes noms de champs** | Les variantes d’une question ont des noms de champs différents dans leurs réponses attendues. |
| **le contenu exécutable n’est pas pris en charge dans un fichier de benchmark** | Un benchmark ne peut contenir que du texte, jamais un programme. |
| **le SHA-256 du benchmark partagé ne correspond pas** | Le fichier a été modifié après son enregistrement. Procurez-vous de nouveau l’original. |
| **Il dépasse la limite de 4 Mio** | Le fichier est trop volumineux. Divisez-le en deux benchmarks. |

Un texte comme **champ "anser" inconnu**, **champ "answer" manquant** ou **JSON non valide ou type de champ inattendu** est accompagné d’une ligne et d’une colonne. Il signale une faute de frappe dans le fichier. **Valeur … inconnue** peut aussi vouloir dire que le fichier vient d’une version plus récente de Modelshot, avec une règle de notation que la vôtre ne connaît pas. Un fichier qui contient votre clé API est refusé aussi.

Dans votre bibliothèque et dans la marketplace :

- **Ce fichier est illisible** signale un benchmark de [votre bibliothèque](#your-library) qui a été endommagé ou modifié. Importez-le ou téléchargez-le de nouveau.
- **Ce benchmark ne peut pas être utilisé : il diffère de celui de la liste. Actualisez la liste et réessayez.** Le fichier a été modifié après la lecture de la liste. Choisissez **Actualiser** sur la [page Marketplace](#marketplace-page).
- **3 benchmarks nécessitent une version plus récente de Modelshot.** Ils sont omis de la liste. Les autres fonctionnent normalement.

Un benchmark accepté a la forme requise. Cela ne signifie pas que ses réponses attendues sont justes : [testez une réponse](#test-an-answer) et regardez un [aperçu](#preview-a-benchmark) avant de l’utiliser.
