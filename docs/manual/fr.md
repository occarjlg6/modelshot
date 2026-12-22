# Guide de Modelshot

Chaque écran, chaque option et chaque paramètre de Modelshot, avec leur effet sur vos données et sur votre argent. Chaque option de l’application ouvre sa section dans ce guide. Maintenez Ctrl et cliquez dessus, ou choisissez le « ? » qui se trouve à côté de la plupart d’entre elles.

## Par où commencer

### Ce que fait Modelshot

Modelshot pose une série de questions à un modèle d’IA et enregistre toutes les réponses sur cet ordinateur. Posez-les de nouveau plus tard, et il montre quelles réponses ont changé et pourquoi chacune a perdu ou gagné des points.

Un modèle est le programme qui se trouve derrière un chat d’IA ou un service semblable. Vous lui envoyez du texte et il répond par du texte. L’entreprise qui le propose peut le changer à tout moment, et un même modèle peut aussi répondre deux fois différemment à la même question. L’impression que laisse un chat ne permet pas de distinguer ces deux cas. Les mêmes questions, posées deux fois et enregistrées, vous donnent quelque chose à vérifier.

Le travail se fait en trois étapes :

1. **Prendre un instantané** : choisissez un modèle et un benchmark, c’est-à-dire une série de questions dont les réponses sont connues. Modelshot pose les questions, note les réponses et enregistre le tout dans un seul fichier. Voir [Nouvel instantané](#new-snapshot).
2. **Retester plus tard** : Modelshot repose les mêmes questions et, avec la plupart des benchmarks, en pose aussi de nouvelles du même type. Voir [Retester](#recheck).
3. **Lire ce qui a changé** : chaque réponse qui a changé se trouve à côté de la précédente, avec la raison de son score. Voir [Page des résultats](#results-page).

Il y a deux scores, et ils restent séparés. **Répétées** porte sur les questions reposées mot pour mot, chaque réponse peut donc être comparée à la précédente. **Nouvelles** porte sur des questions nouvelles du même type. Un benchmark qui répète toutes ses questions n’a que le premier score.

Ce que les résultats ne peuvent pas vous dire :

- Un score plus bas ne prouve pas que le modèle lui-même a changé. Le hasard, les paramètres, des réponses manquantes et des changements du côté du fournisseur peuvent tous faire bouger un score. Voir [Degré de certitude d’une comparaison](#how-sure-a-comparison-is).
- Un score porte sur les questions de ce benchmark. Il ne mesure pas la valeur du modèle en général.

Vous pouvez utiliser les benchmarks fournis avec l’application, [écrire vos propres questions](#new-benchmark), ou télécharger un benchmark que quelqu’un d’autre a partagé dans la [Marketplace](#marketplace-page).

Vos fichiers restent sur cet ordinateur. Modelshot n’envoie des questions qu’à un fournisseur dans le cloud que vous avez autorisé pour cette exécution, ou à un serveur sur cet ordinateur, qui pourrait les transmettre. Il ne demande aucun compte. En dehors de cela, seul ce que vous choisissez de [publier](#publish-a-benchmark) dans la marketplace quitte l’ordinateur. Voir [Où vont les prompts](#where-prompts-go) et [Informations privées](#private-information).

Ce guide décrit l’application de bureau. Tout ce qu’elle fait est aussi possible par des commandes que l’on tape. Une ligne qui commence par « Dans le terminal » indique la commande. Voir [Bases de la ligne de commande](#command-line-basics).

### Vos cinq premières minutes

Une première découverte de l’application avec des réponses simulées. Il ne faut ni compte, ni clé, ni réseau, et cela ne coûte rien.

Tant que rien n’est enregistré, la page **Instantanés** est une page d’accueil avec la phrase **Voyez quand un modèle change**. Elle propose quatre façons de commencer :

| Choix | Ce qui se passe |
| --- | --- |
| **Suivre la visite guidée** | Montre les écrans principaux sur un exemple, en une minute environ. Le bouton devient **Refaire la visite guidée** une fois que vous l’avez terminée. Voir [Visite guidée](#the-tour). |
| **Nouvel instantané** | Ouvre le formulaire d’un instantané. Rien ne démarre encore. |
| **Ouvrir un fichier d’instantané…** | Ouvre un fichier que vous avez déjà. Voir [Ouvrir un fichier d’instantané](#open-a-snapshot-file). |
| **Écrire vos propres questions** | Ouvre une page pour commencer un benchmark. Voir [Nouveau benchmark](#new-benchmark). |

La page d’accueil disparaît une fois votre premier instantané enregistré. Ces étapes vous montrent tout le travail :

1. Choisissez **Nouvel instantané**. Après une première installation, **Simulation**, **Toutes correctes** et **Rapide** sont déjà sélectionnés.
2. Choisissez **Prendre l’instantané**. Le résultat s’ouvre et indique **Les 12 réponses ont obtenu tous les points**.
3. Choisissez **Retester**, ouvrez **Changer de modèle**, choisissez **Certaines incorrectes**, puis **Prendre l’instantané**. Modelshot repose les questions, enregistre un deuxième instantané et ouvre les deux dans une comparaison.
4. Lisez la première ligne : **2 questions répétées sur 6 ont un score plus bas**. En dessous, **Répétées** est à 66,7 % et était à 100,0 % sur les mêmes questions. **Nouvelles** montre les deux mêmes scores sur des questions différentes. Le texte **6/6 notées dans chaque exécution** signifie qu’aucune réponse ne manque.
5. Regardez **À quel point est-ce sûr ?** Vous y lisez **Non concluant**. Deux réponses perdues ne suffisent pas pour exclure le hasard.
6. Choisissez **Lire les 2 réponses qui ont changé**. La liste est à gauche. À côté se trouvent la question, la réponse attendue, les réponses **Avant** et **Après**, et **Pourquoi ce score**. Appuyez sur la flèche bas pour passer à la réponse suivante.
7. Choisissez **Analyse** pour voir les chiffres de chaque ensemble de questions.

Les chiffres de ces étapes sont simulés. Ils ne disent rien sur un modèle réel.

**Lancer l’exemple hors ligne**, sous **Outils** en bas de la barre latérale, ouvre une comparaison comme celle-ci sans que vous preniez vos propres instantanés. Chaque fois, deux petits fichiers sont enregistrés dans le dossier `examples` de votre [dossier de données](#data-folder). Ils ne figurent pas dans **Instantanés**.

Pour interroger un modèle réel, commencez par [Fournisseur](#provider). Avant tout envoi, une page de vérification indique le plus grand nombre de requêtes possible. Pour un fournisseur dans le cloud, vous devez aussi y autoriser l’exécution, car elle peut coûter de l’argent. Voir [Vérification avant l’envoi](#review-before-sending).

Dans le terminal, commencez par `modelshot demo`. Cette commande crée l’exemple et affiche la comparaison.

### Visite guidée

La visite guidée montre les parties principales de Modelshot en huit courtes étapes, sur un exemple simulé. Elle dure environ une minute, n’envoie rien et ne coûte rien.

Vous pouvez la démarrer de trois façons :

- **Suivre la visite guidée** sur la page d’accueil, sous **Outils** ou dans les [Paramètres](#settings-page).
- Le même nom dans la liste des [premiers pas](#first-steps).
- Le même nom dans la [recherche](#find-anything).

Chaque étape entoure une partie de la fenêtre et assombrit le reste. Une carte à côté explique ce que vous voyez. La carte a ces commandes :

| Commande | Touche | Ce qu’elle fait |
| --- | --- | --- |
| **Suivant** | Flèche droite ou Entrée | Passe à l’étape suivante. |
| **Précédent** | Flèche gauche | Revient d’une étape en arrière. La première étape n’a pas ce bouton. |
| **Terminer** | Flèche droite ou Entrée | Met fin à la visite à la dernière étape. |
| La croix, **Terminer la visite** | Échap | Met fin à la visite avant la dernière étape. |

Un nombre comme **1 sur 8** indique où vous en êtes. Pendant la visite, les clics en dehors de la carte n’ont aucun effet, vous ne pouvez donc rien démarrer ni modifier par accident. Le point d’interrogation sur la carte, ou F1, ouvre ce guide.

Les étapes 1 à 4 expliquent une comparaison : le résultat en une phrase, les deux scores, le rôle du hasard et le signe de chaque réponse. L’étape 5 lit une réponse. L’étape 6 montre **Retester**. Les étapes 7 et 8 montrent le formulaire d’un nouvel instantané et ce qu’il indique avant tout envoi.

Après **Terminer**, le formulaire d’un nouvel instantané reste ouvert, avec ce que vous y aviez saisi auparavant. L’exemple se ferme, et vous retrouvez l’instantané et la [référence](#baseline) que vous aviez. Si vous mettez fin à la visite plus tôt, vous revenez à la page où vous étiez. Si vous n’aviez rien d’ouvert ni rien d’enregistré, l’exemple reste ouvert pour que vous puissiez l’explorer.

La visite ne prend aucun instantané à vous et ne donne aucune autorisation d’interroger un modèle. À chaque démarrage, elle enregistre deux petits fichiers dans le dossier `examples` de votre [dossier de données](#data-folder).

Si vous mettez fin à la visite plus tôt alors qu’un formulaire pour retester était ouvert, vous revenez à l’instantané et non au formulaire. La visite ne peut pas démarrer pendant une exécution que vous avez lancée. Un fichier que vous déposez sur la fenêtre met fin à la visite et s’ouvre.

Dans le terminal, il n’y a pas de visite guidée. `modelshot demo` crée le même exemple simulé et indique ce que vous pouvez exécuter ensuite.

### Premiers pas

Une courte liste pour débuter, en haut de la page Instantanés. Elle cite quatre choses à essayer au moins une fois, et coche chacune d’elles quand vous l’avez faite.

| Étape | Ce qu’elle fait | Elle est terminée quand |
| --- | --- | --- |
| **Suivre la visite guidée** | Démarre [la visite guidée](#the-tour). | Vous êtes allé jusqu’à la fin et avez choisi **Terminer**. |
| **Prendre un instantané** | Il n’y a plus rien à faire. La liste n’apparaît qu’après votre premier instantané. | Un instantané est enregistré. |
| **Retester l’instantané** | Ouvre le formulaire qui répète l’instantané le plus récent. Aucune question n’est envoyée tant que vous n’y lancez pas l’exécution. | Un instantané enregistré est un [nouveau test](#recheck), même s’il vient d’une planification ou d’un terminal. |
| **Écrire vos propres questions** | Ouvre la page d’un [nouveau benchmark](#new-benchmark). | Vous avez enregistré un benchmark que vous avez écrit ou modifié dans l’application. |

Un texte comme **Étapes terminées : 2 sur 4** compte les étapes cochées. Une étape terminée reste dans la liste, mais vous ne pouvez plus la choisir. Un benchmark que vous avez seulement importé ou téléchargé ne compte pas comme vos propres questions.

La liste est là tant que vous avez de un à cinq instantanés enregistrés. Elle disparaît d’elle-même quand les quatre étapes sont terminées, ou avec le sixième instantané.

Pour la faire disparaître plus tôt, choisissez **Masquer**. Pour la revoir, ouvrez les [Paramètres](#settings-page) et activez **Premiers pas** sous **Pour commencer**. [Rétablir les valeurs par défaut](#restore-defaults) la fait aussi revenir. Masquer la liste ne change rien d’autre.

Dans le terminal, les mêmes étapes sont `modelshot snapshot`, `modelshot recheck latest` et `modelshot benchmark new --out quiz.json`.

### Fenêtre de Modelshot

La barre latérale, à gauche, permet de passer d’une page à l’autre. Le grand panneau à côté montre une page, avec son titre et ses boutons en haut.

La barre latérale contient, de haut en bas :

| Élément | Ce qu’il ouvre |
| --- | --- |
| **Nouvel instantané** | Le formulaire d’un [nouvel instantané](#new-snapshot). |
| **Rechercher…** | Une seule recherche pour les pages, les options, les instantanés et les réponses. Voir [Tout retrouver](#find-anything). |
| **Instantanés** | Vos résultats enregistrés. Voir [Page Instantanés](#snapshots-page). |
| **Benchmarks** | Les séries de questions. Voir [Page Benchmarks](#benchmarks-page). |
| **Planification** | Repose les questions à une fréquence fixée. **Active** à côté signifie qu’une [planification](#active-schedule) est en place. Un nombre comme **3/12** indique les réponses reçues de l’exécution en cours. |
| **Marketplace** | Les benchmarks partagés par d’autres personnes. Voir [Page Marketplace](#marketplace-page). |
| **Récents** | Jusqu’à sept de vos instantanés les plus récents, moins si la fenêtre est basse. |
| **Guide** | Ce guide. Choisissez-le de nouveau pour le fermer. Voir [De l’aide à côté de chaque option](#help-beside-every-option). |
| **Paramètres** | La taille du texte, les couleurs et d’autres options. Voir [Page Paramètres](#settings-page). |
| **Outils** | Un petit menu pour les fichiers, la visite guidée et d’autres actions. Voir [Menu Outils](#tools-menu). |

Sous **Récents**, choisissez un instantané pour l’ouvrir. Celui qui est ouvert figure en premier s’il est plus ancien ou si son fichier est dans un autre dossier. Un signet marque la [référence](#baseline). La mention à droite est l’âge de l’instantané, comme **<1m** pour moins d’une minute, **5m** pour des minutes, **3h** pour des heures, **2j** pour des jours ou **1a** pour des années. Placez le pointeur sur une ligne pour voir son benchmark, son fournisseur et l’heure exacte en UTC, l’heure universelle.

Dans une fenêtre étroite, la barre latérale se réduit à une bande d’icônes. Cela arrive quand il reste moins de 940 points pour la fenêtre, sans compter ce guide à côté de la page. Un point est une unité qui grandit avec la taille du texte, un texte plus grand demande donc une fenêtre plus large. Placez le pointeur sur une icône pour lire son nom et ses touches. Un point de couleur marque une planification active, et parmi les instantanés récents, seul celui qui est ouvert est affiché. Vous pouvez aussi choisir cette bande pour toutes les tailles de fenêtre. Voir [Barre latérale](#sidebar).

Pour tout agrandir ou tout réduire, maintenez Ctrl et appuyez sur `+` ou `-`. Voir [Taille du texte](#text-size). Sur un Mac, appuyez sur Commande partout où ce guide indique Ctrl. Pour les autres touches, voir [Raccourcis clavier](#keyboard-shortcuts).

Les messages ont des places fixes :

- Les problèmes et les avertissements s’affichent au-dessus de la page. Les confirmations s’affichent dans l’angle inférieur droit. Les uns et les autres restent jusqu’à ce que vous choisissiez la croix, **Fermer**, ou que vous fassiez autre chose.
- Si vos choix enregistrés ne peuvent pas être lus au démarrage, un message propose **Garder l’ancien fichier et réinitialiser**. Voir [Préférences endommagées](#damaged-preferences).

Une exécution que vous lancez prend la place de la page. Jusqu’à sa fin, seul **Guide** fonctionne dans la barre latérale, et la plupart des raccourcis attendent aussi. Voir [Exécution en cours](#a-run-in-progress). Une exécution planifiée travaille en arrière-plan et laisse votre page telle qu’elle est.

Dans le terminal, tapez `modelshot --help` pour obtenir la liste des commandes. Elles lisent et écrivent les mêmes fichiers que la fenêtre.

### Tout retrouver

Une seule recherche pour toute l’application : pages, paramètres, instantanés, modèles, benchmarks et réponses. Tapez quelques lettres et appuyez sur Entrée pour y aller.

Choisissez **Rechercher…** dans la barre latérale, ou appuyez sur Ctrl et K, ou sur Ctrl et F. Sur un Mac, appuyez sur Commande au lieu de Ctrl. Une liste s’ouvre par-dessus la page, avec un champ de saisie. Tant que le champ est vide, elle montre les pages, tous les instantanés enregistrés, les actions courantes et les thèmes de couleurs. Pendant que vous tapez, elle ne montre que ce qui correspond, et un nom qui contient vos mots vient en premier.

| Groupe | Ce qu’il contient |
| --- | --- |
| **Aller à** | Chaque page, une comparaison et ce guide. |
| **Paramètres** | Les options d’un instantané, d’une planification et de la page des paramètres. Si un instantané est ouvert, aussi **Retester**, **Exporter le rapport** et les parties de son résultat. |
| **Instantanés enregistrés** | Tous les instantanés qui figurent dans **Instantanés**, du plus récent au plus ancien, avec leur benchmark, leur fournisseur et leur âge. |
| **Modèles enregistrés** | Les modèles que vous gardez dans une liste. Voir [Modèles enregistrés](#saved-models). |
| **Profils de paramètres** | Vos ensembles d’options enregistrés. Voir [Profils de paramètres](#settings-profiles). |
| **Benchmarks** | Les benchmarks intégrés et votre bibliothèque. |
| **Actions** | Des choses à faire, comme **Nouveau benchmark**, **Ouvrir un instantané…** et **Reconstruire l’index**. |
| **Apparence** | **Thème clair**, **Thème sombre** et **Thème du système**, qui changent les couleurs aussitôt. |
| **Dans le guide** | Jusqu’à cinq sections de ce guide qui contiennent ce que vous avez tapé. Une question entière convient aussi. Tapez au moins trois lettres. |
| **Réponses de l’instantané ouvert** | Jusqu’à 50 réponses qui contiennent vos mots. Tapez au moins deux lettres. |

Tapez une partie d’un nom. Avec plusieurs mots, chacun doit figurer dans le nom ou dans le texte gris à côté. Les paramètres répondent aussi à des mots proches : « argent » trouve **Arrêt après ce coût communiqué (USD)**. **Aucun résultat.** signifie qu’aucune ligne ne contient tous vos mots.

Ce que fait une ligne quand vous la choisissez :

- Une page ou un instantané s’ouvre. Une action a lieu, comme si vous l’aviez choisie dans son menu.
- Un paramètre est montré là où il se trouve. Sa page s’ouvre, défile jusqu’à lui et le met en évidence un instant. Sa valeur ne change pas.
- Un paramètre qui ne s’applique pas indique pourquoi en gris, par exemple **Simulation (hors ligne) : aucune requête n’est envoyée.** Si vous le choisissez, vous arrivez à l’option qu’il faudrait d’abord changer.
- Une réponse s’ouvre, et vos mots y sont marqués.

La recherche de réponses porte sur les questions, les réponses attendues et les réponses de l’instantané que vous avez ouvert en dernier. Dans une comparaison, elle porte sur les deux exécutions. Elle ne lit pas les réponses des autres instantanés enregistrés.

Les flèches haut et bas déplacent la sélection, et Entrée choisit la ligne marquée. Échap, ou un clic à côté de la liste, la ferme sans rien faire.

La recherche travaille uniquement sur cet ordinateur. Elle n’envoie jamais de question à un modèle et n’autorise jamais une exécution. Elle ne s’ouvre pas pendant une exécution que vous avez lancée, ni quand une autre boîte de dialogue est ouverte. Pour chercher seulement dans ce guide, utilisez son champ **Rechercher dans le guide**.

Dans le terminal, `modelshot find SNAPSHOT WORDS` cherche dans les réponses d’un instantané, `modelshot history --search WORDS` dans les instantanés, `modelshot benchmark list --search WORDS` dans les benchmarks et `modelshot manual WORDS` dans ce guide.

### De l’aide à côté de chaque option

Chaque option expliquée dans ce guide peut ouvrir sa propre section. Vous pouvez ainsi vous renseigner sur une commande avant de l’utiliser.

Il y a trois façons de demander :

- Choisissez le point d’interrogation à côté d’une option ou d’un titre. La section qui l’explique s’ouvre. Placez d’abord le pointeur sur le signe pour lire une réponse courte.
- Maintenez Ctrl, ou Commande sur un Mac, pendant un instant. Tout ce qui a une section à l’écran est entouré, et une étiquette comme **Guide : Fournisseur** nomme la section sous le pointeur. Sans relâcher la touche, cliquez pour l’ouvrir. La commande elle-même n’est pas utilisée, vous pouvez donc vous renseigner sur **Prendre l’instantané** sans lancer d’exécution.
- Appuyez sur F1. La section de l’élément sur lequel se trouve le clavier s’ouvre, ou celle de la page. La touche Tab déplace le clavier d’un élément au suivant, et un contour montre où il se trouve.

Dans une fenêtre large, à partir d’environ 1160 points, le guide s’ouvre à côté de la page, et vous pouvez continuer à y travailler. Dans une fenêtre plus étroite, il recouvre la page. Cliquez à côté pour le fermer. Dans les deux cas, le formulaire garde tout ce que vous avez saisi ou choisi. Un point est une unité qui grandit avec la taille du texte.

Pour lire tout le guide, choisissez **Guide** dans la barre latérale. Il s’ouvre au début, ou à la dernière section que vous avez ouverte, et prend la place de la page, avec son sommaire à gauche. Pendant une exécution que vous avez lancée, il se place à côté de celle-ci. Quand vous le fermez, la page revient telle que vous l’avez laissée.

| Commande du guide | Ce qu’elle fait |
| --- | --- |
| **Rechercher dans le guide** | Trouve les sections qui contiennent tous vos mots. Vous pouvez aussi taper une question ou coller un message que vous avez vu. Entrée ouvre le meilleur résultat. |
| **Sommaire** | Affiche la liste de toutes les sections. |
| **Retour** | Revient à la section d’où vous venez. Ce bouton apparaît après que vous avez suivi un lien. |
| **Lire le guide entier** | Donne au guide toute la page. |
| **Lire à côté de la page** | En refait un panneau à côté de votre page. |
| **Enregistrer en PDF…** | Enregistre tout le guide dans un seul fichier à imprimer ou à partager. |
| **Fermer le guide** | Le ferme. Échap fait de même, et F1 aussi si le guide recouvre la page. |

**Lire le guide entier** et **Enregistrer en PDF…** ne sont pas proposés pendant une exécution, ni quand le guide recouvre un panneau comme **Évaluer la réponse**.

Le guide fait partie de l’application, il fonctionne donc sans réseau. Un lien vers un site web n’est pas ouvert. Modelshot en copie l’adresse, et vous la collez dans votre navigateur.

Si vous ne connaissez pas un mot, consultez [Vocabulaire de l’application](#words-used-in-the-app). Si quelque chose a échoué, consultez [En cas de problème](#when-something-goes-wrong).

Dans le terminal, `--help` après une commande explique ses options, et `modelshot manual WORDS` affiche une section de ce guide.

### Fermeture de Modelshot

Quand vous fermez la fenêtre, Modelshot demande d’abord confirmation si cela mettrait fin à une exécution ou à une planification, ou si un benchmark, une évaluation ou une publication que vous avez rédigés n’ont pas été enregistrés ou envoyés. Sinon, il se ferme aussitôt.

La boîte de dialogue **Fermer Modelshot ?** indique tout ce qui s’arrêterait ou serait perdu.

- **Laisser ouvert** vous ramène à la page où vous étiez, sans rien changer. Échap fait de même.
- **Fermer** abandonne ce qu’indique la boîte de dialogue et ferme la fenêtre. Fermer la fenêtre une deuxième fois a le même effet, une fois que la question est affichée depuis deux secondes et demie. Un double clic sur la croix ne vaut pas réponse, pas plus qu’une touche maintenue enfoncée.

**Une planification active.** Une planification ne fonctionne que tant que Modelshot est ouvert. La boîte de dialogue indique ce qui s’arrêterait, par exemple **Cela met fin à la planification. Il reste 7 exécutions.** Les instantanés déjà pris restent enregistrés. Pour continuer un autre jour, mettez de nouveau en place la [planification](#schedule).

**Une exécution en cours.** La boîte de dialogue indique **Cela arrête l’exécution. Les réponses déjà reçues sont enregistrées.** Pour une exécution planifiée, elle indique **Cela met fin à la planification et à son exécution en cours.** Après **Fermer**, la boîte de dialogue devient **Fermeture de Modelshot**, et la fenêtre se ferme d’elle-même quand la requête en cours est terminée et que sa réponse est enregistrée. Entre-temps :

- **Laisser ouvert** garde la fenêtre ouverte, mais l’exécution et la planification sont terminées.
- **Fermer maintenant** n’attend pas cette réponse. Utilisez ce bouton si un serveur ne répond pas. Vous pouvez récupérer les réponses précédentes au prochain démarrage. Voir [Exécutions interrompues, fichiers endommagés ou en double](#interrupted-damaged-and-duplicate-files).

Si les réponses ne peuvent pas être enregistrées, la fenêtre reste ouverte et vous dit pourquoi.

**Une évaluation que vous n’avez pas enregistrée.** La boîte de dialogue indique **Votre jugement sur une réponse n’est pas encore enregistré.** Pour l’enregistrer, choisissez **Laisser ouvert** et terminez l’[évaluation](#review-an-answer).

**Un benchmark que vous n’avez pas enregistré.** La boîte de dialogue le nomme, par exemple **Votre benchmark « Capitales » n’est pas encore enregistré.** Cela comprend le texte de la page [Questions issues d’un tableur](#questions-from-a-spreadsheet) que vous n’avez pas ajouté. Pour l’enregistrer, choisissez **Laisser ouvert** et ouvrez **Benchmarks**, où votre brouillon est toujours ouvert.

**Une publication que vous n’avez pas envoyée.** La boîte de dialogue indique **Une publication que vous avez commencée n’est pas encore envoyée.** Pour l’envoyer, choisissez **Laisser ouvert** et revenez à [Publier un benchmark](#publish-a-benchmark), où le formulaire est tel que vous l’avez laissé. **Fermer** fait perdre ce que vous y avez écrit. Le benchmark lui-même reste dans votre bibliothèque.

> Si vous fermez la fenêtre pendant une exécution avec un fournisseur dans le cloud, une requête déjà envoyée peut encore aboutir et coûter de l’argent.

Ce qui reste et ce qui disparaît :

- Vos instantanés, vos benchmarks enregistrés, vos paramètres, la taille du texte et la [référence](#baseline) épinglée sont là au prochain démarrage.
- Ce que vous avez saisi dans le formulaire d’un instantané est perdu, sauf les choix principaux si vous les avez gardés avec [Définir par défaut](#save-defaults).
- Les autorisations d’exécution prennent toujours fin. Une clé API que vous n’avez pas enregistrée avec [Conserver une clé](#remember-a-key) disparaît aussi.

Si l’ordinateur ou l’application s’arrête sans fermeture normale pendant une exécution, les réponses déjà reçues d’un fournisseur ou d’un serveur local sont conservées. Voir [Exécutions interrompues, fichiers endommagés ou en double](#interrupted-damaged-and-duplicate-files).

Dans le terminal, Ctrl et C met fin à une exécution après la requête en cours et enregistre les réponses. Si vous appuyez deux fois, l’arrêt est immédiat, et la dernière ligne indique ce qui est conservé.

### Vocabulaire de l’application

Les termes des écrans et de ce guide, expliqués chacun en une courte phrase. Un terme avec un lien a sa propre section.

| Mot | Signification |
| --- | --- |
| [Benchmark](#benchmarks-page) | Une série de questions avec leurs réponses attendues. |
| [Bibliothèque](#your-library) | Les benchmarks enregistrés sur cet ordinateur. |
| Catégorie, compétence | Deux étiquettes pour le type de question. |
| [Clé API](#api-key) | Le code secret de votre compte chez un fournisseur. |
| Critère | Une règle de la note, qui vaut un point. |
| [Délai d’attente](#timeout) | Combien de temps attendre une réponse. |
| Dernier | L’instantané que l’on compare à la référence. |
| [Docker](#code-execution) | Un programme qui exécute du code de façon isolée. |
| [Dossier de données](#data-folder) | Le dossier qui contient tout ce que Modelshot enregistre. |
| [Effort de raisonnement](#reasoning-effort) | Combien de temps certains modèles réfléchissent avant de répondre. |
| Épingler | Choisir un instantané comme référence. |
| Erreur de forme | Un contenu juste, mais sans le format demandé. |
| [Essai](#attempts-per-task) | L’une des réponses à une même question, s’il y en a plusieurs. |
| [État](#response-statuses) | Ce qui est arrivé à une requête. |
| [Évaluation](#review-an-answer) | Une note donnée par une personne. |
| Exécution | Un passage par toutes les questions. |
| [Famille](#several-versions-of-a-question) | Une question en une ou plusieurs variantes. |
| Fichier de reprise | Les réponses enregistrées d’une exécution inachevée. |
| [Fournisseur](#provider) | Ce qui fait fonctionner le modèle. |
| [Fréquence](#interval) | Le temps entre deux exécutions planifiées. |
| [Graine](#seed) | Le nombre qui détermine les questions générées. |
| [Grille d’évaluation](#how-to-check-the-reply) | Les règles pour noter une réponse. |
| Groupe | Soit Répétées, soit Nouvelles. |
| [Index](#rebuild-index) | Une liste de vos instantanés, qui peut être reconstruite. |
| Instantané | Une exécution enregistrée avec ses notes. |
| [Intervalle à 95 %](#how-sure-a-comparison-is) | Une estimation des valeurs possibles d’un écart. |
| [Juge](#ai-judge) | Un modèle qui note les réponses rédigées. |
| [Jugement](#review-an-answer) | Une note que vous donnez à une réponse. |
| [Marketplace](#marketplace-page) | Un endroit sur le web pour les benchmarks partagés. |
| Modèle | Le programme qui répond. |
| [Modèle enregistré](#saved-models) | Un modèle gardé dans votre propre liste. |
| [Niveau](#difficulty) | La difficulté prévue, de 1 à 3. |
| [Notation](#how-answers-are-graded) | L’attribution de points à une réponse. |
| Notée, non notée | Avec un score, ou sans score. |
| [Nouvelle tentative](#retries) | Une requête renvoyée après un échec. |
| [Nouvelles](#fresh-score) | Des questions nouvelles du même type. |
| [Planification](#schedule) | Le même instantané retesté à une fréquence fixée. |
| Point | Une unité de longueur qui grandit avec la taille du texte. |
| [Point de terminaison](#server-address) | L’adresse à laquelle les requêtes sont envoyées. |
| pp | Points de pourcentage. De 80 % à 75 %, la baisse est de 5 pp. |
| [Préréglage](#benchmark-size) | Une taille intégrée, comme **Rapide**. |
| [Profil de paramètres](#settings-profiles) | Un ensemble d’options enregistré. |
| Prompt | Le texte envoyé à un modèle. |
| [Prompt système](#system-prompt) | Une instruction envoyée avec chaque question. |
| Question | Ce qui est demandé au modèle, avec les règles de notation. |
| [Récupéré](#simulated-and-partial-tags) | Enregistré à partir d’une exécution interrompue. |
| [Référence](#baseline) | L’instantané auquel les autres sont comparés. |
| [Renoter](#regrade-offline) | Noter de nouveau des réponses enregistrées. |
| [Répétées](#replay-score) | Des questions reposées mot pour mot. |
| [Réponse attendue](#evidence-for-one-answer) | La réponse connue, aussi appelée bonne réponse. |
| [Réponses notées](#graded-coverage) | Combien de réponses prévues ont une note. |
| [Retester](#recheck) | Répéter un instantané précédent. |
| Score | La part moyenne des points obtenus. |
| Serveur local | Un programme qui fait fonctionner un modèle sur cet ordinateur. |
| [Simulé](#simulated-and-partial-tags) | Avec des réponses écrites à l’avance, sans modèle réel. |
| Somme de contrôle | Un code qui révèle qu’un fichier a changé. |
| [Température](#temperature) | À quel point un modèle varie ses mots. |
| Temps de réponse | Le temps qu’il a fallu pour obtenir une réponse. |
| [Test exact, p](#how-sure-a-comparison-is) | À quelle fréquence le hasard seul donne un résultat aussi inégal. |
| Token | Un morceau de texte que comptent les fournisseurs. |
| [Top p](#top-p) | Une limite pour les mots inhabituels. |
| Tous les points | Aucun point perdu. |
| UTC | L’heure universelle. Votre horloge peut indiquer une autre heure. |
| [Variante](#several-versions-of-a-question) | L’une des formes d’une question dans une famille. |

## Instantanés enregistrés

### Page Instantanés

Cette page montre tous les instantanés enregistrés sur cet ordinateur, du plus récent au plus ancien, avec leurs deux scores. Choisissez une ligne pour ouvrir l’instantané.

Si aucun instantané n’est enregistré, la page est une page d’accueil. Voir [Vos cinq premières minutes](#your-first-five-minutes).

En haut de la page :

| Commande | Ce qu’elle fait |
| --- | --- |
| **3 enregistrés sur cet ordinateur** | Compte les instantanés de la liste. Placez le pointeur dessus pour voir le dossier. |
| **Rechercher un instantané** | Cherche votre texte dans les noms des modèles, des fournisseurs et des benchmarks. Si rien ne correspond, **Effacer la recherche** fait revenir la liste. |
| L’icône de dossier | Ouvre un fichier depuis n’importe quel dossier. Voir [Ouvrir un fichier d’instantané](#open-a-snapshot-file). |
| **Comparer** | Place deux instantanés côte à côte. Voir [Comparer deux instantanés](#compare-two-snapshots). |
| **Nouvel instantané** | Ouvre le formulaire d’un instantané. Le bouton n’est là que si la barre latérale montre des icônes. |

Viennent ensuite les messages sur les [exécutions inachevées ou les fichiers endommagés](#interrupted-damaged-and-duplicate-files), puis la liste des [premiers pas](#first-steps), l’[historique des scores](#score-history) et les lignes. Les lignes sont regroupées sous **Dernières 24 heures**, **7 derniers jours**, **30 derniers jours** et **Plus anciens**. La [référence](#baseline), l’instantané auquel les autres sont comparés, a son propre groupe en haut. Ce groupe s’appelle **Référence, dans un autre dossier** si son fichier ne fait pas partie des instantanés enregistrés, et **Référence, son fichier n’est plus ici** si le fichier a disparu.

Chaque ligne montre :

- Un signe pour la source des réponses. Deux lettres représentent un fournisseur, comme **An** pour Anthropic ou **Ol** pour Ollama. Un ordinateur représente tout autre serveur sur cet ordinateur, une fiole une simulation et une feuille des réponses importées.
- Le nom du modèle, avec les étiquettes **Simulé**, **Partiel** ou **Récupéré** s’il y a lieu. Voir [Étiquettes Simulé et Partiel](#simulated-and-partial-tags).
- Le benchmark, le fournisseur et l’âge, ou la date après 30 jours. Placez le pointeur dessus pour voir l’heure exacte en UTC, qui peut différer de votre heure locale.
- Les scores **Répétées** et **Nouvelles**. Dans une fenêtre large, une petite barre montre le même score. Le texte **6/6 notées** compte les réponses sur lesquelles il repose. S’il manque des réponses, ce nombre vient en premier, par exemple **4/6 notées**, et le score de ces réponses se trouve en dessous. Un tiret signifie que l’instantané n’a pas de questions de ce groupe.

À la fin d’une ligne, le signet épingle l’instantané comme référence, et le signet plein le désépingle. Les deux flèches, **Comparer à la référence**, sont sur les autres lignes dès qu’il y a une référence.

Rien dans l’application ne supprime un instantané. Pour en retirer un, ouvrez-le, choisissez **Détails** et lisez son chemin à côté de **Fichier**. Supprimez vous-même ce fichier, puis choisissez **Reconstruire l’index** sous **Outils**.

> Modelshot ne peut pas faire revenir un fichier que vous avez supprimé. Gardez-en une copie si vous pouvez en avoir besoin de nouveau.

Dans le terminal, `modelshot history` donne la liste des instantanés et `modelshot inspect SNAPSHOT` en montre un.

### Ouvrir un fichier d’instantané

Un instantané est un seul fichier, vous pouvez donc en ouvrir un depuis n’importe quel dossier, par exemple une sauvegarde ou un fichier envoyé par un collègue. L’ouverture ne fait que lire le fichier.

Vous pouvez ouvrir un fichier de plusieurs façons :

- **Ouvrir un instantané…** sous **Outils**, ou Ctrl et O. Sur un Mac, appuyez sur Commande et O.
- L’icône de dossier sur la [Page Instantanés](#snapshots-page), ou **Ouvrir un fichier d’instantané…** sur la page d’accueil.
- Déposer le fichier sur la fenêtre. Si vous en déposez plusieurs, seul le premier s’ouvre.
- Démarrer l’application avec le chemin du fichier, comme dans cette ligne pour un terminal.

```sh
modelshot-desktop before.modelshot
```

La boîte de dialogue s’ouvre dans votre dossier `snapshots` et montre les fichiers de tous les types. Les fichiers d’instantané se terminent en général par `.modelshot`. Un fichier qui se termine par `.modelshot-pack` est un benchmark et non un instantané. Vous pouvez le choisir ou le déposer de la même façon, et il s’ouvre sur la page **Benchmarks**. Voir [Importer un benchmark](#import-a-benchmark).

Avant d’afficher quoi que ce soit, Modelshot vérifie que le fichier est entier et recalcule les scores automatiques à partir des réponses enregistrées. Rien n’est envoyé, et aucun programme contenu dans le fichier n’est exécuté. Si une vérification échoue, un message au-dessus de la page dit pourquoi, et ce que vous aviez ouvert reste ouvert. La taille maximale est de 64 Mio. Voir [Un fichier ne s’ouvre pas](#a-file-does-not-open).

Une vérification réussie signifie que le fichier est entier et que ses scores correspondent à ses réponses. Elle ne prouve pas qui a créé le fichier, ni qu’un modèle a vraiment donné ces réponses.

L’instantané s’ouvre sous **Cet instantané**. Si vous utilisez la boîte de dialogue alors qu’une comparaison est à l’écran, le fichier devient le second instantané de cette comparaison.

Le fichier reste où il est, et il n’est pas ajouté à la liste d’**Instantanés**. Pour l’y garder, copiez-le dans le dossier `snapshots` de votre [dossier de données](#data-folder), sous un nom qui n’est pas encore utilisé et qui se termine par `.modelshot`. Choisissez ensuite **Reconstruire l’index** sous **Outils**.

Vous ne pouvez pas déposer de fichier pendant une exécution que vous avez lancée, ni tant qu’une [évaluation](#review-an-answer) est ouverte. Un message vous demande alors de le déposer de nouveau plus tard. Une exécution planifiée ne gêne pas.

Les fichiers de la première version de Modelshot s’ouvrent dans un affichage plus simple. Vous pouvez les lire et les exporter, mais pas les retester.

Dans le terminal, `modelshot inspect FILE` montre un fichier. Les premiers caractères d’un ID, `latest` et `baseline` désignent aussi un instantané.

### Historique des scores

Ce graphique montre l’évolution des scores d’instantanés comparables au fil du temps. Il apparaît sur la page Instantanés dès que vous avez deux instantanés complets qui peuvent être comparés.

Le titre indique le modèle et un nombre comme **2 instantanés comparables**. La ligne continue aux points pleins est **Répétées**, le score des questions reposées. La ligne en tirets aux points creux est **Nouvelles**, le score des questions nouvelles. La dernière valeur de chacune se trouve à droite. Un benchmark qui répète toutes ses questions n’a pas de ligne pour les questions nouvelles. Là où les deux scores sont presque égaux, le point creux devient un anneau autour du point plein.

L’échelle va de 0 % à 100 %. Les dates en dessous sont celles de la première et de la dernière exécution, en UTC.

Placez le pointeur sur un point pour voir les scores, le nombre de réponses notées et l’heure. Choisissez le point pour ouvrir cet instantané. Un halo pâle marque l’instantané ouvert. Le graphique nécessite un pointeur. Avec le clavier, ouvrez les mêmes instantanés dans la liste en dessous.

Des instantanés sont comparables quand ils ont en commun le fournisseur, le modèle, ses paramètres, le benchmark, les questions répétées, le nombre d’essais et les règles de notation. Changer l’un de ces éléments commence une nouvelle série, même s’il s’agit du délai d’attente ou de la limite de requêtes. Changer **Arrêt après ce coût communiqué (USD)** n’a pas cet effet.

Le graphique laisse de côté :

- Les instantanés partiels et récupérés, car des réponses manquantes pourraient déplacer la ligne.
- Les instantanés créés par une [évaluation](#review-an-answer), un [juge](#ai-judge) ou une [nouvelle notation](#regrade-offline).
- Les fichiers de la première version de Modelshot.

Le graphique suit votre instantané le plus récent qui n’est pas laissé de côté. Si celui-ci est le premier de son genre, aucun graphique n’apparaît, même si des instantanés plus anciens pourraient aller ensemble. Pour continuer une série, [retestez](#recheck) avec les mêmes paramètres.

Les points sont espacés régulièrement, dans l’ordre des exécutions. La distance entre deux points n’indique pas le temps écoulé. Une ligne qui descend est une raison d’y regarder de plus près. Ce n’est pas une preuve que le modèle a changé.

Dans le terminal, `modelshot trend` donne la liste des exécutions comparables à l’instantané le plus récent, avec les deux scores et ce qui a changé d’une exécution à l’autre. `modelshot trend SNAPSHOT` fait de même pour un autre instantané.

### Référence

La référence est l’instantané auquel les autres sont comparés. Vous n’en avez qu’une à la fois, et le fait de la choisir ne change pas son fichier.

Choisissez un instantané complet, sans l’étiquette **Partiel**, du modèle que vous voulez suivre. Gardez le même aussi longtemps que vous voulez mesurer par rapport au même point.

Choisir un instantané comme référence s’appelle aussi l’épingler. Vous pouvez le faire de plusieurs façons :

- Le signet sur une ligne de la [Page Instantanés](#snapshots-page), ou en haut d’un instantané ouvert.
- La liste **Référence** dans le titre d’une comparaison. Voir [Comparer deux instantanés](#compare-two-snapshots).
- La question **Quel instantané faut-il retester ?** sur la page [Planification](#schedule). Elle propose les 12 instantanés les plus récents, et **Choisir un fichier…** en prend un dans n’importe quel dossier. S’il y a déjà une référence, **En choisir un autre** affiche cette liste, et **Garder l’actuel** la laisse en place.
- Un [nouveau test](#recheck). L’instantané sous **Questions à répéter** devient la référence une fois la nouvelle exécution enregistrée, même si vous avez arrêté cette exécution avant la fin. Si vous quittez le formulaire sans lancer d’exécution, votre référence précédente revient.

Un signet plein marque la référence. Pour la désépingler, choisissez le signet plein sur sa ligne dans **Instantanés**. En haut d’un instantané ouvert, le même signe ne fait qu’indiquer son état.

Ce que fait la référence :

- **Comparer** montre l’instantané ouvert par rapport à elle, si les deux ont posé les mêmes questions de la même façon.
- Une nouvelle planification répète ses questions. Une planification active continue avec l’instantané avec lequel elle a démarré.
- Le formulaire d’un nouvel instantané garde ce que vous y avez saisi. Une autorisation d’exécution que vous y aviez donnée est retirée.

**Lancer l’exemple hors ligne** apporte sa propre référence. Elle disparaît quand vous ouvrez un autre instantané ou passez à une autre page de la barre latérale, et la vôtre revient si vous en aviez une.

Messages au sujet de la référence :

| Message | Ce qu’il signifie |
| --- | --- |
| **Référence épinglée. Ouvrez un autre instantané pour le comparer, ou retestez celui-ci.** | Elle est enregistrée et revient au prochain démarrage. |
| **Référence épinglée pour cette session. Au redémarrage, seuls vos propres instantanés sont de nouveau épinglés.** | Le fichier ne figure pas dans votre liste d’instantanés enregistrés, il n’est donc la référence que jusqu’à la fermeture de l’application. Au prochain démarrage, il n’y en a aucune. |
| **Référence PARTIELLE épinglée. Les réponses manquantes peuvent fausser les comparaisons.** | Certaines réponses n’ont pas de note. Un instantané complet est un meilleur choix. |
| **L’instantané épinglé est introuvable ou a changé, plus rien n’est donc épinglé. Choisissez une référence dans Instantanés.** | Le fichier a été déplacé, supprimé ou modifié depuis le dernier démarrage. Épinglez-en un autre. |

Un fichier de la première version de Modelshot peut être épinglé, mais ses questions ne peuvent pas être reposées. Choisissez un instantané plus récent pour retester ou pour planifier.

Dans le terminal, `modelshot baseline SNAPSHOT` épingle un instantané, `modelshot baseline` indique lequel est épinglé et `modelshot baseline --clear` le désépingle. C’est la même référence que dans l’application.

### Étiquettes Simulé et Partiel

Ces étiquettes vous avertissent avant que vous ne lisiez un score. Simulé signifie qu’aucun modèle réel n’a répondu. Partiel signifie que certaines réponses n’ont pas de note.

Elles se trouvent à côté du nom du modèle dans les listes, dans les formulaires et en haut d’un résultat. Dans une comparaison, une étiquette apparaît si elle vaut pour l’un des deux instantanés. Placez le pointeur sur une étiquette pour lire ce qu’elle signifie.

**Simulé**

Les réponses ont été écrites à l’avance, par le fournisseur **Simulation** ou par l’exemple hors ligne. Elles montrent comment l’application fonctionne et ne disent rien sur un modèle réel. Un instantané simulé ne peut pas être comparé à un instantané réel.

**Partiel**

Certaines réponses prévues sont manquantes ou non notées. Les raisons habituelles sont :

- Des requêtes ont échoué, ont dépassé le délai d’attente, ont été refusées ou ont donné une réponse tronquée. Voir [État des réponses](#response-statuses).
- L’exécution a été arrêtée, ou elle a atteint sa limite de requêtes ou son seuil de dépenses.
- Une réponse importée a été laissée vide.
- Une réponse rédigée attend une note de votre part ou de celle d’un juge. Voir [Évaluer une réponse](#review-an-answer).
- Un programme écrit par le modèle a été enregistré sans être exécuté, ou a dépassé son délai. Voir [Exécution de code](#code-execution).

Une réponse manquante ne compte jamais comme fausse. Elle est exclue du score, un score partiel peut donc paraître meilleur ou moins bon qu’un score complet. Lisez le nombre à côté, comme **4/6 notées**, avant de vous fier au score. Voir [Réponses notées](#graded-coverage).

Pour trouver ce qui manque, ouvrez l’instantané, choisissez **Réponses**, puis **Non notées**. Modelshot ne peut pas poser uniquement les questions manquantes. Si des requêtes ont échoué, réglez d’abord la cause. Ensuite, retestez votre référence, ou prenez un nouvel instantané si vous n’avez pas encore de référence.

**Récupéré**

L’instantané a été reconstitué à partir d’une exécution interrompue, et toutes ses réponses ont une note. Vous pouvez le lire et le comparer comme n’importe quel autre. S’il manque des notes, l’étiquette est **Partiel**.

Les instantanés partiels et récupérés n’apparaissent pas dans l’[historique des scores](#score-history).

Dans le terminal, les listes et les résultats portent les mots `SIMULATED` et `PARTIAL` aux mêmes endroits.

### Exécutions interrompues, fichiers endommagés ou en double

Des messages en haut de la page Instantanés vous signalent les fichiers qui demandent votre attention. Modelshot n’en supprime jamais aucun.

**Une exécution a été interrompue**

L’application ou l’ordinateur s’est arrêté pendant une exécution. Le fichier indiqué en dessous, qui se termine par `.pending`, contient toutes les réponses enregistrées avant l’arrêt. Seules les exécutions avec un fournisseur dans le cloud ou un serveur sur cet ordinateur laissent un tel fichier.

Choisissez **Récupérer hors ligne**. Aucune requête n’est envoyée, et cela ne coûte rien. Les réponses enregistrées deviennent un instantané, qui s’ouvre, en général avec l’étiquette **Partiel**. La première question sans réponse a l’état **Interrompue**, car cette requête a peut-être été facturée. Les autres ont l’état **Annulée**, car elles n’ont jamais été envoyées. Le fichier d’origine est déplacé dans le dossier `recovered` de votre [dossier de données](#data-folder), et un message indique où.

Si cela ne fonctionne pas, un message dit pourquoi :

| Message | Ce qu’il signifie |
| --- | --- |
| **Cette exécution n’est plus en attente. Elle s’est terminée ou a été récupérée dans une autre fenêtre, et la liste est maintenant à jour.** | Vous n’avez plus rien à faire. |
| **Cette exécution est encore en cours. Attendez qu’elle se termine ou arrêtez-la.** | Elle a lieu dans une autre fenêtre ou dans un terminal. |
| **Les réponses de ce fichier ne peuvent pas être lues.** | Il est endommagé, ou il vient d’une version plus récente de Modelshot. Il reste à sa place. Mettez Modelshot à jour, ou déplacez le fichier ailleurs. |

**Instantané non valide**

Le fichier n’a pas pu être vérifié, il ne figure donc pas dans la liste et reste à sa place. Il est peut-être tronqué, modifié à la main, plus grand que 64 Mio ou écrit par une version plus récente. Modelshot refuse aussi un fichier qui contient une clé de fournisseur définie dans l’environnement de cet ordinateur, c’est-à-dire une clé enregistrée dans les paramètres de votre système ou de votre terminal.

Placez le pointeur sur le nom du fichier pour voir le chemin complet. [Ouvrez le fichier](#open-a-snapshot-file) pour lire la raison exacte, et remplacez-le par une sauvegarde si vous en avez une.

**Fichiers en double comptés une seule fois**

Deux fichiers ou plus contiennent le même instantané. La liste ne le montre qu’une fois. Le nombre entre parenthèses compte les copies en trop. Ouvrez la ligne pour voir leurs chemins. Vous pouvez les garder ou les supprimer.

**Index indisponible. Les fichiers locaux sont lus directement.**

La liste fonctionne toujours, mais elle peut mettre plus de temps à se charger. Vos instantanés ne sont pas touchés. Voir [Reconstruire l’index](#rebuild-index).

Si vous avez déplacé ou remplacé des fichiers vous-même, choisissez **Reconstruire l’index** sous **Outils** pour mettre ces messages à jour.

Dans le terminal, `modelshot history` nomme ces fichiers, et `modelshot recover FILE` enregistre les réponses d’une exécution interrompue.

## Prendre un instantané

### Nouvel instantané

Un instantané est un ensemble enregistré de questions, de réponses et de scores pour un modèle. Sur cette page, vous choisissez le modèle et les questions, et vous voyez aussitôt combien il y en a et où elles vont.

Ouvrez la page avec **Nouvel instantané** dans la barre latérale, ou avec Ctrl et N. Sur un Mac, appuyez sur Commande au lieu de Ctrl. Au premier démarrage, **Simulation**, **Toutes correctes** et **Rapide** sont déjà choisis, vous pouvez donc prendre un instantané sans compte, sans réseau et sans frais.

Le formulaire comprend ces parties :

- **Modèle**, c’est qui répond. Voir [Fournisseur](#provider) et [Identifiant du modèle](#model-identifier).
- **Benchmark**, c’est ce qui est demandé. Voir [Taille du benchmark](#benchmark-size).
- **Paramètres avancés** contient tout le reste. Pour un premier instantané, vous pouvez laisser cette partie fermée. Voir [Paramètres avancés](#advanced-settings).
- **Vérifier les questions** montre chaque question avant qu’elle soit posée. Pour un fournisseur dans le cloud ou un serveur local avec un benchmark intégré, cette partie se trouve plutôt sur la page suivante. Voir [Questions d’une exécution](#questions-in-a-run).

Le panneau à côté du formulaire, ou en dessous dans une fenêtre étroite, résume vos choix.

- Le grand nombre compte les questions. Une case pleine est une question **répétée à chaque nouveau test**. Une case vide est une question **renouvelée à chaque nouveau test**. Les réponses aux questions répétées peuvent être comparées une à une. Les autres montrent si un résultat reste vrai pour des questions que le modèle n’a pas reçues auparavant.
- Sous les cases, vous voyez qui reçoit les questions. Voir [Où vont les prompts](#where-prompts-go).
- Pour certains choix, une case à cocher pour les programmes écrits par le modèle apparaît ici. Voir [Exécution de code](#code-execution).

Le bouton à la fin du panneau dépend du fournisseur :

| Fournisseur | Bouton | Ce qu’il fait |
| --- | --- | --- |
| Simulation | **Prendre l’instantané** | Lance aussitôt l’exécution, sur cet ordinateur |
| Cloud, Ollama ou Serveur local | **Vérifier l’instantané** | Ouvre la page de vérification. Aucune question n’est encore envoyée. |
| Import manuel | **Préparer la feuille de réponses…** et **Importer les réponses…** | Voir [Import manuel](#manual-import) |

Si le bouton est gris, une ligne à proximité indique ce qui manque :

- **Saisissez un identifiant de modèle pour continuer.** Le nom du modèle est vide.
- **Saisissez le nom d’un modèle au lieu d’une clé API pour continuer.** Votre clé se trouve dans le champ du nom.
- **Saisissez un nom de modèle pour importer les réponses.** L’import manuel a besoin d’un nom pour les réponses.
- **Corrigez le problème ci-dessus pour continuer.** Le cadre rouge l’explique.
- Une phrase en rouge nomme un paramètre qui ne peut pas être utilisé, par exemple une température supérieure à 2.

Pour obtenir vos premières vraies réponses d’un fournisseur dans le cloud :

1. Choisissez le fournisseur sous **Cloud** et collez votre clé dans **Clé API**. Voir [Clé API](#api-key).
2. Choisissez **Charger les modèles** et prenez un modèle dans la liste. Voir [Modèles d’un fournisseur](#models-of-a-provider).
3. Gardez **Rapide** et choisissez **Vérifier l’instantané**.
4. Saisissez un petit nombre comme 2 sous [Limite de requêtes](#max-requests), donnez votre autorisation et lancez l’exécution. L’instantané est alors **Partiel**, mais il montre pour peu d’argent si la clé, le modèle et la connexion fonctionnent.
5. Prenez un instantané sans cette limite, et utilisez-le pour retester plus tard.

Avec **Ollama** ou **Serveur local**, vous démarrez d’abord ce programme. Le reste est identique, sans clé.

Un instantané simulé ne peut pas être comparé à un instantané réel, votre premier instantané réel est donc le début d’une ligne séparée. Si vous essayez de planifier de vrais tests à partir d’un instantané simulé, la page Planification propose **Prendre cet instantané**. Ce bouton ouvre ce formulaire avec le fournisseur, le modèle et l’adresse du serveur que vous y avez saisis. Les autres paramètres ne sont pas repris.

Le formulaire garde ce que vous avez saisi tant que l’application est ouverte. Pour [retester](#recheck), il y a un autre formulaire, et **En prendre un nouveau** ramène de là à celui-ci, tel que vous l’avez laissé. Pour commencer la prochaine fois avec vos choix, utilisez [Définir par défaut](#save-defaults).

À la fin de l’exécution, le résultat s’ouvre. Le fichier se trouve dans le dossier `snapshots` de votre [dossier de données](#data-folder). Pour mesurer de nouveau le modèle plus tard, choisissez **Retester** dans le résultat. Un deuxième instantané pris avec ce formulaire reçoit normalement d’autres questions, et les deux ne peuvent alors pas être comparés.

Dans le terminal, `modelshot snapshot` en prend un avec vos valeurs par défaut. Chaque partie du formulaire y a une option.

### Fournisseur

Le fournisseur est le service ou le programme qui fait fonctionner le modèle que vous voulez interroger. De lui dépend où vont vos questions et si elles peuvent coûter de l’argent.

Si vous hésitez, commencez par **Simulation**. Ce choix montre comment tout fonctionne et ne coûte rien.

Les fournisseurs **Cloud** sont des services en ligne. Le formulaire les signale par la mention **peut facturer des frais sur votre compte**. Il vous faut un compte chez eux et une [clé API](#api-key).

- **Anthropic**, connu pour Claude, **OpenAI**, connu pour ChatGPT, et **Google Gemini** font chacun fonctionner les modèles de leur propre entreprise.
- **OpenRouter** transmet votre requête à l’un de ses nombreux hôtes. L’instantané enregistre quel hôte a répondu, si OpenRouter le communique. OpenRouter est le seul fournisseur qui peut communiquer le coût de chaque requête, vous ne pouvez donc utiliser [Arrêt après ce coût communiqué (USD)](#stop-after-reported-usd) qu’ici.

**Sur cet ordinateur** contient quatre choix qui ne demandent pas de clé API :

- **Simulation** produit des réponses écrites à l’avance. Aucun modèle n’est interrogé. Voir [Réponses simulées](#simulated-responses).
- **Ollama** est un programme séparé qui fait fonctionner des modèles sur votre propre ordinateur. Installez-le, téléchargez un modèle et démarrez-le d’abord. L’instantané enregistre l’empreinte du fichier du modèle, si Ollama communique la même avant et après une réponse.
- **Serveur local** est tout autre programme sur cet ordinateur qui propose une adresse au format d’OpenAI, ce qu’on appelle un point de terminaison compatible avec OpenAI. Modelshot ne lui envoie jamais de clé, un serveur qui en exige une ne peut donc pas être utilisé.
- **Import manuel** sert aux réponses que vous recueillez vous-même, par exemple dans une fenêtre de chat. Voir [Import manuel](#manual-import).

Placez le pointeur sur une tuile pour lire ce qu’elle signifie. Pour retester, dans une planification et pendant une exécution, **Simulation** s’appelle **Simulation (hors ligne)**. En dehors des tuiles, **Serveur local** s’appelle **Local, compatible avec OpenAI**.

Modelshot n’envoie que du texte. Il n’active aucun outil, un modèle ne peut donc ni chercher sur le web ni exécuter des programmes par son intermédiaire.

Quand vous choisissez un autre fournisseur, certains éléments disparaissent et d’autres restent :

| Élément | Ce qui se passe |
| --- | --- |
| Identifiant du modèle, adresse du serveur, prompt système | Ils appartiennent au fournisseur pour lequel vous les avez saisis. Ils quittent le formulaire avec lui et reviennent quand vous revenez à lui, tant que l’application est ouverte. |
| Clé API | Chaque fournisseur a la sienne. Elle n’est envoyée à aucun autre, et vous la retrouvez quand vous revenez. |
| Autorisation d’envoyer et de payer, autorisation d’exécuter du code | Retirées. Vous les donnez de nouveau. |
| Benchmark, essais, graine, limites, température et autres paramètres | Ils restent. |

Une valeur qui reste peut ne pas convenir à l’autre fournisseur. Une température de 1,5 est trop élevée pour **Anthropic**, par exemple, et une phrase en rouge le dit alors. Si vous utilisez un [profil de paramètres](#settings-profiles), il s’applique aussi au fournisseur suivant, avec son propre prompt système s’il en a un.

Les connexions au cloud ont été testées avec des réponses préparées, pas avec des requêtes payantes. Pour votre première exécution dans le cloud, un petit nombre sous [Limite de requêtes](#max-requests) limite les mauvaises surprises.

| Par défaut | Valeurs autorisées | Gardé par « Définir par défaut » | Enregistré dans l’instantané |
| --- | --- | --- | --- |
| Simulation | L’un des huit | Oui | Oui |

Dans le terminal, écrivez `--provider NAME` après `modelshot snapshot` ou `modelshot recheck`. Les noms sont `ollama`, `compatible`, `openai`, `openrouter`, `anthropic`, `gemini` et `mock`.

### Clé API

Le texte secret qui permet à Modelshot d’utiliser votre compte chez un fournisseur dans le cloud. Qui la possède peut dépenser votre argent, Modelshot ne l’envoie donc qu’à ce fournisseur et ne l’écrit jamais dans un de ses propres fichiers.

Vous créez une clé sur le site web du fournisseur. **Obtenir une clé**, au-dessus du champ, ouvre la bonne page dans votre navigateur. Une clé n’est pas votre mot de passe, et un abonnement à un service de chat n’en comprend pas toujours une. Créez-en une uniquement pour Modelshot, afin de pouvoir la révoquer seule, et fixez une limite de dépenses chez le fournisseur.

Collez-la dans le champ **Clé API**, qui apparaît dès que vous choisissez un fournisseur dans le cloud. Il montre des points à la place du texte. Le champ se trouve aussi dans le formulaire pour retester ou pour planifier, et sur la page de vérification. Chaque fournisseur a sa propre clé.

Ce que devient la clé :

| Endroit | Ce que Modelshot fait de la clé |
| --- | --- |
| Mémoire de l’application | La garde jusqu’à ce que vous choisissiez **Retirer la clé** ou fermiez Modelshot, même après une exécution. |
| Fournisseur auquel elle appartient | La lui envoie par une connexion chiffrée avec **Charger les modèles**, avec la touche Entrée dans le champ de la clé du formulaire, et avec chaque requête d’une exécution que vous avez autorisée. Avec **OpenRouter**, aussi pour demander le coût d’une requête. |
| Tout autre fournisseur, ou un serveur sur cet ordinateur | Ne la lui envoie jamais. |
| Instantanés, rapports, préférences, modèles et profils enregistrés | Ne l’y écrit jamais. |
| Trousseau de mots de passe de votre système | Seulement si vous cochez une case. Voir [Conserver une clé](#remember-a-key). |

Saisir ou coller une clé n’envoie rien. Si vous la changez ou la retirez, vous devez autoriser de nouveau une exécution. Une planification prend sa propre copie de la clé quand elle démarre et la garde en mémoire jusqu’à sa fin, même si vous retirez la clé du champ. Les copies dans le presse-papiers échappent au contrôle de Modelshot.

Vous pouvez aussi définir une variable d’environnement avant de démarrer Modelshot. C’est une valeur nommée que votre système transmet aux programmes. Le champ indique alors, par exemple, **Variable d’environnement OPENAI_API_KEY utilisée**. Une valeur qui contient un espace, ou qui commence comme la clé d’un autre fournisseur, n’est jamais utilisée, et la ligne sous le champ le dit.

| Fournisseur | Variable d’environnement |
| --- | --- |
| Anthropic | `ANTHROPIC_API_KEY` |
| OpenAI | `OPENAI_API_KEY` |
| Google Gemini | `GEMINI_API_KEY` |
| OpenRouter | `OPENROUTER_API_KEY` |

Une clé dans le champ l’emporte sur la variable. Si vous changez une variable, redémarrez Modelshot. Il ne lit pas les fichiers `.env`.

La ligne sous le champ vous indique où vous en êtes :

- **Gardée en mémoire jusqu’à la fermeture de Modelshot.** La clé n’a pas encore été testée. La ligne est aussi là tant que le champ est vide.
- **Anthropic a accepté cette clé.** Le fournisseur a envoyé sa liste de modèles. Cela ne prouve pas que votre compte a du crédit.
- **Votre clé enregistrée. Elle n’est envoyée qu’à ce fournisseur.** La clé vient du trousseau de mots de passe de votre système.
- **Cette clé n’est pas complète. Copiez-la de nouveau, sans espaces.** Elle a moins de 8 caractères ou contient un espace.
- **Cela ressemble à une clé pour Anthropic, pas pour OpenAI.** Choisissez l’autre fournisseur ou collez l’autre clé.
- **OpenAI n’a pas accepté cette clé. Copiez-la de nouveau ou créez-en une autre.** Le fournisseur l’a refusée.

Une exécution s’arrête aussitôt si le fournisseur refuse la clé avec le code `HTTP 401` ou `HTTP 403`, et le reste des questions a l’état **Non envoyée**. Le premier code indique en général une clé fausse ou révoquée, le second un droit manquant. Google répond `HTTP 400 API_KEY_INVALID`, et l’exécution s’arrête aussi. Un fournisseur peut également refuser la clé avec un autre code, et l’exécution s’arrête alors après trois échecs.

> Collez une clé uniquement dans ce champ. Ne la saisissez pas comme identifiant de modèle ni dans un prompt système, car ils sont enregistrés dans l’instantané. Modelshot refuse d’enregistrer un texte qui contient une clé qu’il connaît, mais il ne peut pas reconnaître toutes les clés.

Si une réponse répète votre clé, Modelshot supprime la réponse et arrête l’exécution. Voir aussi [Des requêtes échouent](#requests-fail).

Dans le terminal, une exécution prend la clé dans la variable d’environnement du fournisseur, ou à défaut celle que vous avez enregistrée. `modelshot snapshot --key-from ask` en demande une et l’oublie à la fin.

### Conserver une clé

Garde une clé API après la fermeture de Modelshot, pour que vous n’ayez pas à la coller de nouveau. Elle va dans le trousseau de mots de passe de votre système, jamais dans un fichier de Modelshot, et seulement si vous le demandez.

Collez d’abord une clé. Cochez ensuite **Enregistrer cette clé de façon sûre dans GNOME Keyring** sous le champ. Sous Windows, la case s’appelle **Enregistrer cette clé de façon sûre dans le Gestionnaire d’identification Windows**. Elle est vide tant que vous ne la cochez pas, et chaque fournisseur a la sienne. La page de vérification montre la clé sans cette case. Au prochain démarrage, Modelshot lit la clé et la place dans le champ, où elle l’emporte sur une variable d’environnement. Tant qu’aucune case n’est cochée, Modelshot n’ouvre pas le trousseau de mots de passe.

| Système | Où la clé est gardée |
| --- | --- |
| Linux | Dans GNOME Keyring, s’il est configuré, en marche et protégé par un mot de passe. Modelshot refuse tout autre trousseau, comme KWallet ou KeePassXC, car il ne peut pas vérifier comment ils écrivent leurs fichiers. |
| Windows | Dans le Gestionnaire d’identification Windows, pour cet ordinateur uniquement. Elle ne suit pas un compte professionnel. |
| macOS | Nulle part. La case est absente. Un Mac lie une clé enregistrée à la signature du programme. La signature de Modelshot change à chaque version, chaque mise à jour pourrait donc redemander votre mot de passe. |

Sans cette case, collez la clé une fois après chaque démarrage ou définissez une variable d’environnement. Voir [Clé API](#api-key).

Le trousseau garde la clé chiffrée. Une personne qui obtient votre disque, une sauvegarde ou une copie de vos fichiers ne peut pas la lire sans votre mot de passe. La clé n’est pas plus en sécurité que ce mot de passe, qui est en général celui de votre session. Sous Windows, un compte sans mot de passe ne protège pas la clé, et Modelshot ne peut pas s’en apercevoir.

Le trousseau ne protège pas la clé contre un programme qui fonctionne sous votre propre compte, car un tel programme peut la lui demander comme le fait Modelshot. Il ne protège pas non plus la clé contre un administrateur de l’ordinateur.

> Laissez la case vide sur un compte que vous partagez avec d’autres personnes.

Sous Linux, Modelshot teste le trousseau avant chaque enregistrement. Il enregistre d’abord une valeur inventée, examine les fichiers du trousseau et supprime cette valeur. La clé ne suit que si un fichier chiffré a été écrit et si la valeur n’y est pas lisible. Dans votre liste de mots de passe, l’entrée s’appelle `Modelshot: Anthropic API key`, ou de même avec un autre fournisseur.

Pour supprimer une clé enregistrée :

- Décochez la case. La copie enregistrée est supprimée, et la clé du champ fonctionne jusqu’à la fermeture de Modelshot.
- Choisissez **Retirer et supprimer** à côté du champ. Cela vide aussi le champ.

Ce que vous pouvez lire sous la case :

- **Facultatif. Si la case n’est pas cochée, Modelshot oublie la clé à sa fermeture.** La case est vide, et rien n’est enregistré.
- **Enregistrée et chiffrée. Décochez la case pour supprimer la clé.** Le trousseau contient la clé qui est dans le champ.
- **Une clé plus ancienne est encore enregistrée. Cochez la case pour la remplacer.** Vous avez saisi une autre clé. **L’utiliser** fait revenir la clé enregistrée, et **La supprimer** la supprime.
- **Votre clé est enregistrée. Le trousseau de mots de passe est verrouillé.** Choisissez **Déverrouiller**. Votre système peut demander votre mot de passe. Modelshot n’ouvre jamais de lui-même un trousseau verrouillé.
- **Aucun trousseau de mots de passe ne répond sur cet ordinateur, la clé n’a donc pas été enregistrée.** D’autres phrases qui se terminent ainsi donnent une autre raison. La clé fonctionne jusqu’à la fermeture de Modelshot, et rien n’a été enregistré.
- **Votre trousseau de mots de passe n’a pas de mot de passe, il garderait donc la clé en texte lisible. La clé n’a pas été enregistrée.** Donnez un mot de passe à votre trousseau, puis cochez de nouveau la case.
- **Rien n’indique que votre trousseau de mots de passe chiffrerait la clé, elle n’a donc pas été enregistrée. Modelshot ne peut vérifier que GNOME Keyring.** Vous utilisez sans doute un autre trousseau.
- **Votre trousseau de mots de passe n’a plus de mot de passe, cette clé est donc lisible dans son fichier. Décochez la case pour la supprimer du trousseau.** Le mot de passe a été retiré plus tard. Pensez aussi à remplacer la clé chez votre fournisseur.
- **La copie enregistrée n’a pas pu être supprimée.** Le reste de la phrase indique où la supprimer à la main.

Le fichier `kept-keys.json` de votre [dossier de données](#data-folder) indique les fournisseurs pour lesquels vous avez coché la case. Il ne contient aucune clé.

Dans le terminal, `modelshot key save PROVIDER` garde une clé au même endroit, `modelshot key list` montre lesquelles sont gardées et `modelshot key forget PROVIDER` en supprime une.

### Identifiant du modèle

Le nom exact sous lequel votre fournisseur connaît le modèle. Modelshot l’envoie avec chaque question et l’enregistre avec les réponses.

Vous pouvez le saisir, ou le choisir dans la liste que le fournisseur envoie. Voir [Modèles d’un fournisseur](#models-of-a-provider). Le nom affiché dans une fenêtre de chat est souvent différent.

- **OpenRouter** utilise des noms de la forme `VENDOR/MODEL`.
- **Google Gemini** a besoin du nom seul, sans `models/` au début.
- **Ollama** et **Serveur local** utilisent les noms des modèles que vous y avez installés.
- **Import manuel** appelle ce champ **Nom du modèle**. N’importe quel nom convient.

Pour retester ou pour planifier, le nom de l’instantané précédent est déjà rempli. **Changer de modèle** ouvre le champ.

Sans la liste, Modelshot ne vérifie pas le nom avant une exécution. Un nom incorrect mène en général à l’état **Erreur du fournisseur**, et l’exécution s’arrête après trois échecs identiques. Avec la liste, un nom qui n’y figure pas affiche **Absent de la liste fournie par OpenAI. Il est envoyé exactement tel que vous l’avez saisi.** Vous pouvez tout de même l’utiliser.

Certains noms sont des alias, qu’un fournisseur peut faire passer à un modèle plus récent à tout moment. Modelshot enregistre donc aussi le nom et la version qu’une réponse communique. Voir [Modèle et paramètres](#model-and-configuration).

Pour réutiliser le même modèle sans le saisir, choisissez **Enregistrer ce modèle** sous le champ. Voir [Modèles enregistrés](#saved-models).

> Ne saisissez jamais de clé API ici, car le nom est envoyé et enregistré avec l’instantané. Un texte qui commence comme une clé connue est refusé avec **Cela ressemble à une clé API.** Modelshot ne peut pas reconnaître toutes les clés.

Un nom qui ne peut pas être utilisé affiche **Ce n’est pas un identifiant de modèle. Le texte est trop long ou contient un caractère invisible.** ou, pour Google, **Ce n’est pas un identifiant de modèle de Google Gemini.** avec la façon de le corriger.

| Par défaut | Valeurs autorisées | Gardé par « Définir par défaut » | Enregistré dans l’instantané |
| --- | --- | --- | --- |
| Vide | De 1 à 256 octets, soit à peu près autant de lettres | Oui | Oui |

Dans le terminal, écrivez-le après `--model`, comme dans `modelshot snapshot --provider ollama --model llama3.2`.

### Modèles d’un fournisseur

Demande à votre fournisseur quels modèles vous pouvez utiliser et vous permet d’en choisir un, sans que vous ayez à connaître son nom exact. Aucune question d’un benchmark n’est envoyée pour cela.

Choisissez **Charger les modèles** à côté de l’identifiant du modèle. Pour un fournisseur dans le cloud, il vous faut d’abord une [clé API](#api-key), et cette demande envoie la clé à ce fournisseur. Appuyer sur Entrée dans le champ de la clé a le même effet. Modelshot ne demande jamais la liste de lui-même, ni pendant que vous tapez, ni quand vous ouvrez une page. **Annuler** cesse d’attendre, et **Actualiser** redemande la liste.

La liste s’ouvre sous le champ ou au-dessus. Tapez une partie du nom pour la raccourcir, déplacez-vous avec les flèches et appuyez sur Entrée, ou cliquez sur une ligne. La flèche à droite du champ la rouvre. Rien n’est choisi à votre place.

Ce que peuvent vous apprendre une ligne et le texte sous le champ dépend du fournisseur :

| Fournisseur | Affiché en plus de l’identifiant |
| --- | --- |
| Anthropic | Nom, date de sortie, tokens d’entrée, date de retrait |
| OpenAI | Date de sortie, date de retrait |
| Google Gemini | Nom, tokens d’entrée |
| OpenRouter | Nom, date de sortie, tokens d’entrée, date de retrait |
| Ollama et Serveur local | Uniquement l’identifiant |

Chaque détail n’apparaît que si le fournisseur le communique. Les tokens d’entrée sont la plus grande quantité de texte que le modèle peut lire en une fois. **Obsolète** ou une date de retrait signifie que le fournisseur prévoit de supprimer le modèle, et retester plus tard peut alors échouer. Choisissez-en un autre si vous voulez le suivre longtemps.

Quand le fournisseur donne des dates, les modèles les plus récents viennent en premier. Les modèles qui ne répondent probablement pas par du texte à une question isolée se trouvent à la fin, sous **Autres usages, comme les images, le son ou le traitement par lots**. La liste contient au maximum 5 000 entrées. Si elle est plus longue, vous pouvez toujours saisir le nom exact de n’importe quel autre modèle.

Cette demande ne compte pas dans la [Limite de requêtes](#max-requests). Les fournisseurs ne disent pas si elle est gratuite. La liste reste uniquement en mémoire et ne fait pas partie d’un instantané. Si vous modifiez la clé ou l’adresse du serveur, elle est supprimée.

Si cela ne fonctionne pas :

- **OpenAI n’a pas accepté cette clé. Copiez-la de nouveau ou créez-en une autre.** Corrigez la clé.
- **OpenAI ne permet pas à cette clé d’obtenir la liste des modèles. Vous pouvez tout de même saisir l’ID exact.** La clé peut tout de même convenir pour poser des questions.
- **OpenAI limite les requêtes. Attendez un moment, puis réessayez.**
- **Impossible de joindre OpenAI. Vérifiez la connexion Internet, puis réessayez.**
- **OpenAI n’a pas répondu à temps. Réessayez.** Modelshot attend 20 secondes pour un fournisseur dans le cloud et 5 secondes pour un serveur local.
- **Rien ne répond à l’adresse** suivi d’une adresse signifie que votre serveur local n’est pas démarré ou utilise une autre adresse. Voir [Adresse du serveur](#server-address).
- **Votre serveur local demande une clé, et Modelshot n’en envoie aucune aux serveurs locaux.** Désactivez cette demande sur le serveur.

Ces listes ont été testées avec des serveurs simulés, pas avec de vrais comptes.

Dans le terminal, `modelshot models --provider PROVIDER` affiche la même liste.

### Modèles enregistrés

Une liste des modèles que vous utilisez souvent, gardée sur cet ordinateur. En choisir un remplit le fournisseur, l’identifiant exact et l’adresse du serveur, vous n’avez donc pas à les saisir de nouveau.

Saisissez un modèle dans le formulaire, puis choisissez **Enregistrer ce modèle** sous l’identifiant. La ligne indique alors **Enregistré sur cet ordinateur**, et **Modifier…** à côté ouvre l’entrée. Vous pouvez enregistrer des modèles de tous les fournisseurs sauf **Simulation**. Aucune clé n’est enregistrée.

Dès que vous en avez un, une liste se trouve au-dessus des fournisseurs. Elle nomme le modèle enregistré qui est dans le formulaire, ou indique **Choisir un modèle enregistré**. Un choix dans cette liste n’envoie rien. Il change le fournisseur, l’identifiant et l’adresse du serveur, et il retire votre autorisation, vous vérifiez donc de nouveau l’exécution. Le benchmark, la graine et les paramètres restent. Un prompt système que vous avez saisi pour un autre fournisseur n’est pas repris.

**Gérer…** à côté de la liste ouvre la fenêtre **Modèles enregistrés**. Vous y accédez aussi par la [recherche](#find-anything).

- **Utiliser** place le modèle dans le formulaire. Celui qui s’y trouve déjà est marqué **Dans le formulaire**.
- **Modifier** ouvre l’entrée. **Alias (facultatif)** est un nom court choisi par vous, de 80 caractères au maximum. La liste l’affiche ensuite devant l’identifiant. Terminez avec **Enregistrer les modifications**.
- La croix supprime l’entrée aussitôt, sans poser de question. **Annuler la suppression** la fait revenir tant que vous ne faites rien d’autre et ne fermez pas la fenêtre.

Vous pouvez garder jusqu’à 200 modèles. En modifier ou en supprimer un ne change aucun instantané.

- **Ce modèle est déjà enregistré.** Le même fournisseur, le même identifiant et la même adresse sont dans la liste.
- **Un autre modèle de ce fournisseur a le même alias.** Choisissez un autre alias.
- **Cette entrée a été modifiée ailleurs entre-temps. Consultez de nouveau la liste.** Un deuxième Modelshot l’a modifiée en premier.

Les entrées se trouvent dans le fichier `saved.json` de votre [dossier de données](#data-folder), en texte lisible. Il contient aussi vos [profils de paramètres](#settings-profiles). La ligne de commande utilise le même fichier.

Si le fichier est endommagé, vous lisez **Les modèles et les profils enregistrés sont illisibles.** Tout le reste fonctionne, et rien n’est écrit par-dessus le fichier. **Détails** l’explique. **Garder l’ancien fichier et recommencer** déplace le fichier dans un dossier dont le nom commence par `saved-before-reset-` et commence une liste vide.

Dans le terminal, `modelshot saved model list` les affiche, et `modelshot snapshot --saved-model NAME` en utilise un.

### Réponses simulées

Permet de choisir quelles réponses écrites à l’avance donne la simulation. Aucun modèle n’est interrogé, les scores montrent donc comment l’application fonctionne et rien d’autre.

- **Toutes correctes** donne la réponse attendue à chaque question.
- **Certaines incorrectes** donne une réponse fausse à la première et à la troisième de chaque série de six questions. Avec **Rapide**, 4 réponses sur 12 sont fausses, et les deux scores sont de 66,7 %.
- **Certaines indisponibles** ne donne aucune réponse aux deux premières de chaque série de six questions. Elles ont les états **Délai dépassé** et **Limite du fournisseur**. Le score des autres réponses reste de 100 %, mais l’instantané est **Partiel**. Vous voyez ainsi pourquoi il faut lire le nombre de réponses notées à côté d’un score.

Pour voir une comparaison complète, prenez un instantané avec **Toutes correctes**, choisissez **Retester** dans le résultat, et prenez-en un autre avec **Certaines incorrectes**. Vous trouvez ce choix sous **Changer de modèle**.

Deux types de [questions supplémentaires](#extra-tasks) ne reçoivent d’abord aucune note, même avec **Toutes correctes**. Ils ont besoin d’une personne ou d’un conteneur.

Tout instantané de ce genre porte l’étiquette **Simulé** et ne peut pas être comparé à un instantané réel. Ses détails, ses rapports et la ligne de commande appellent les trois choix `perfect`, `regressed` et `flaky`.

| Par défaut | Valeurs autorisées | Gardé par « Définir par défaut » | Enregistré dans l’instantané |
| --- | --- | --- | --- |
| Toutes correctes | L’une des trois | Oui | Oui |

Dans le terminal, utilisez `modelshot snapshot --model mock:perfect`, `mock:regressed` ou `mock:flaky`.

### Taille du benchmark

Détermine combien de questions le modèle reçoit. Avec plus de questions, l’exécution dure plus longtemps, coûte plus cher chez un fournisseur payant, et un petit changement se distingue plus facilement du hasard.

| Choix | Questions | Entrée, environ |
| --- | --- | --- |
| **Rapide** | 6 répétées et 6 nouvelles | 6 000 tokens |
| **Standard** | 25 répétées et 25 nouvelles | 39 000 tokens |
| **Approfondi** | 50 répétées et 50 nouvelles | 98 000 tokens |

Les questions répétées reviennent à chaque nouveau test, et les questions nouvelles sont différentes à chaque fois. Un token est un morceau de mot, l’unité que comptent les fournisseurs. L’estimation suppose quatre lettres par token. Elle vaut pour une difficulté mixte et un seul essai, sans les réponses. Les [questions supplémentaires](#extra-tasks) s’ajoutent au nombre indiqué sur la tuile.

Utilisez **Rapide** pour vérifier qu’une connexion fonctionne, et une taille plus grande pour suivre un modèle dans le temps. Avec assez de questions, une comparaison montre aussi une fourchette d’incertitude. Avec la difficulté **Mixte**, **Standard** peut la donner pour les questions répétées et **Approfondi** aussi pour les questions nouvelles. **Rapide** n’en donne aucune. Voir [Degré de certitude d’une comparaison](#how-sure-a-comparison-is).

Faites votre choix avant votre premier instantané. Quand vous [retestez](#recheck), la taille et les questions répétées restent les mêmes, les deux instantanés peuvent donc être comparés.

**Le vôtre** pose vos propres questions à la place. La tuile ouvre une liste :

- Tous les benchmarks de [votre bibliothèque](#your-library), avec leur version et leur nombre de questions. Si deux d’entre eux paraissent identiques, chacun indique aussi ce qui lui est propre, par exemple son auteur ou ses conditions. Choisissez-en un pour l’utiliser.
- **Écrire un nouveau benchmark** mène à la page Benchmarks. Voir [Nouveau benchmark](#new-benchmark).
- **Choisir un fichier…** prend un fichier de benchmark dans n’importe quel dossier. Son nom se termine par `.modelshot-pack`. Cela ne l’ajoute pas à votre bibliothèque.

La tuile montre ensuite le nom et le nombre de questions, et une ligne en dessous indique **Choisissez une taille intégrée pour ne plus l’utiliser.** Si ses questions ont plusieurs variantes, la ligne le dit aussi. Voir [Plusieurs variantes d’une question](#several-versions-of-a-question). [Questions supplémentaires](#extra-tasks), [Difficulté](#difficulty) et [Définir par défaut](#save-defaults) ne valent que pour les tailles intégrées et disparaissent. **Vérifier les questions**, dans le formulaire, montre toutes les questions du fichier, pour tous les fournisseurs.

Modelshot lit le fichier au moment où vous le choisissez. Si vous modifiez le fichier ensuite, choisissez-le de nouveau.

| Par défaut | Valeurs autorisées | Gardé par « Définir par défaut » | Enregistré dans l’instantané |
| --- | --- | --- | --- |
| Rapide | Une taille intégrée ou votre propre benchmark | Seulement une taille intégrée | Oui |

Dans le terminal, utilisez `modelshot snapshot --preset quick`, `standard` ou `thorough`. `--pack NAME` utilise un de vos propres benchmarks.

### Paramètres avancés

Les paramètres rangés sous cette ligne ont de bonnes valeurs par défaut, un premier instantané n’en demande donc aucun. Ouvrez-la pour ajouter des questions plus longues, poser chaque question plus d’une fois ou changer ce qui est envoyé avec chaque question.

Ce que vous voyez dépend du fournisseur et du benchmark :

| Option | Affichée pour |
| --- | --- |
| [Questions supplémentaires](#extra-tasks), [Difficulté](#difficulty) | Un nouvel instantané avec un benchmark intégré |
| [Essais par question](#attempts-per-task) | Un nouvel instantané |
| [Graine](#seed) | Un nouvel instantané, ou un nouveau test sous le nom **Graine des questions nouvelles**, sauf si les questions du benchmark sont fixes |
| [Adresse du serveur](#server-address) | Ollama et Serveur local |
| [Profil de paramètres](#settings-profiles), [Limite de sortie](#output-token-cap), [Réessais](#retries), [Délai d’attente](#timeout), [Température](#temperature), [Top p](#top-p), [Prompt système](#system-prompt) | Fournisseurs dans le cloud, Ollama et Serveur local |
| [Effort de raisonnement](#reasoning-effort) | OpenAI, OpenRouter et Serveur local |
| [Définir par défaut](#save-defaults) | Un nouvel instantané avec un benchmark intégré |

Une planification répète les questions de sa référence, elle ne propose donc que les paramètres des requêtes. La ligne est absente si aucune de ces options ne s’applique.

Dans un champ numérique, utilisez les boutons moins et plus, cliquez sur le nombre pour le saisir, ou faites-le glisser. Un champ de texte au contour rouge contient une valeur qui ne peut pas être utilisée.

Une ligne fermée peut cacher une valeur incorrecte. Le bouton est alors gris, et un message rouge à proximité dit ce qui ne va pas, par exemple **La température doit être comprise entre 0 et 2.** Ouvrez la ligne pour la corriger.

Dans le terminal, rien n’est replié. `modelshot snapshot --help` montre tous les paramètres.

### Questions supplémentaires

Ajoute des questions plus longues à un benchmark intégré. Chaque type en ajoute deux, une qui revient à chaque nouveau test et une qui est différente à chaque fois.

- **Réponse rédigée** demande une courte explication fondée sur le règlement d’une entreprise inventée, et vaut 3 points. Une personne ou un second modèle doit la noter. Jusque-là, elle affiche **En attente du jugement d’une personne ou d’une IA, selon la grille d’évaluation.** Voir [Évaluer une réponse](#review-an-answer).
- **Programme Rust** demande un programme complet en langage Rust, et vaut 31 points. Modelshot ne le note que si vous laissez le programme s’exécuter dans un conteneur. Voir [Exécution de code](#code-execution).
- **Correctif multifichier** montre trois petits fichiers Rust qui contiennent deux erreurs, demande les corrections et les résultats, et vaut 6 points. Modelshot le note aussitôt et n’exécute aucun code.

Une réponse sans note rend l’instantané **Partiel** et l’exclut de l’[historique des scores](#score-history), même si vous l’évaluez plus tard. N’ajoutez les deux premiers types que si vous avez l’intention de les noter.

Une question supplémentaire notée fait aussi disparaître la fourchette d’incertitude du score des questions nouvelles, car il n’y a pas de deuxième question de ce type.

Avec la difficulté **Mixte**, elles sont toutes de niveau 1 dans **Rapide**, de niveau 2 dans **Standard** et de niveau 3 dans **Approfondi**. Une [difficulté](#difficulty) fixe s’applique aussi à elles.

Dans la liste des questions, elles s’appellent **Explication fondée sur un texte**, **Rust, entrée standard** et **Correctif de dépôt Rust**. Dans le score, chacune compte comme une seule question, quel que soit son nombre de points.

| Par défaut | Valeurs autorisées | Gardé par « Définir par défaut » | Enregistré dans l’instantané |
| --- | --- | --- | --- |
| Toutes désactivées | Activé ou désactivé, pour chaque type | Oui | Oui |

Dans le terminal, ajoutez `--code`, `--writing` ou `--repository` à `modelshot snapshot`.

### Difficulté

Fixe la difficulté des questions d’un benchmark intégré, de 1 à 3. Les niveaux élevés utilisent des listes plus longues, plus de règles et des documents plus longs.

- **Mixte** prend les trois niveaux tour à tour. **Rapide** a alors deux questions de chaque niveau parmi les questions répétées et deux parmi les autres. Gardez ce choix si vous n’avez aucune raison d’en changer.
- **1** est court. Toutes les questions de **Rapide** réunies font environ 1 400 tokens.
- **2** est entre les deux, avec environ 5 900 tokens.
- **3** contient de longs textes à parcourir. Toutes les questions de **Rapide** réunies font environ 26 000 tokens, et une seule peut en avoir 12 000. Cela prend plus de temps, coûte plus cher chez un fournisseur payant, et doit tenir dans ce que votre modèle peut lire en une fois.

Choisissez un niveau fixe si un modèle résout tout avec **Mixte**, ou presque rien. Un score qui est toujours de 100 % ou de 0 % ne peut montrer aucun changement.

Les niveaux sont des paliers dans la construction des questions. Personne n’a mesuré leur difficulté pour des personnes ou pour des modèles. Le niveau 3 n’est pas trois fois plus difficile que le niveau 1.

La difficulté reste la même quand vous [retestez](#recheck). Des instantanés de difficultés différentes ne peuvent pas être comparés.

| Par défaut | Valeurs autorisées | Gardé par « Définir par défaut » | Enregistré dans l’instantané |
| --- | --- | --- | --- |
| Mixte | Mixte, 1, 2 ou 3 | Non | Oui |

Dans le terminal, utilisez `modelshot snapshot --difficulty 2`.

### Essais par question

Combien de fois le modèle répond à chaque question dans une même exécution. Plusieurs essais montrent s’il donne chaque fois la même réponse.

Un modèle peut répondre deux fois différemment à la même question. Avec un seul essai, vous ne pouvez pas distinguer une erreur stable d’une erreur due à la malchance. Avec plusieurs, le score d’une question est la moyenne de ses essais notés, et les résultats montrent l’étendue par question. Voir [Scores par compétence](#scores-by-skill).

Ce nombre multiplie les requêtes, le temps et le coût possible. **Rapide** avec 3 essais envoie 36 requêtes au lieu de 12. Le panneau indique alors **3 essais par question, 36 au total.**

Chaque essai est une requête séparée. Le modèle ne voit pas ses réponses précédentes.

Un seul essai suffit pour un premier aperçu. C’est aussi le seul réglage avec lequel une comparaison montre le test exact. Le nombre reste le même quand vous retestez, car des instantanés dont ce nombre diffère ne peuvent pas être comparés.

| Par défaut | Valeurs autorisées | Gardé par « Définir par défaut » | Enregistré dans l’instantané |
| --- | --- | --- | --- |
| 1 | De 1 à 10 | Oui | Oui |

Dans le terminal, utilisez `modelshot snapshot --repeats 3`.

### Graine

Un nombre qui détermine quelles questions sont générées. Le même nombre donne de nouveau les mêmes questions, et un autre nombre en donne d’autres.

Laissez le champ vide. Il affiche alors **Automatique**, et la date et l’heure actuelles servent de graine.

Saisissez un nombre si quelqu’un d’autre doit recevoir exactement vos questions, ou si vous voulez tester deux modèles sur les mêmes. Par exemple, `42` donne toujours les mêmes questions avec la même taille, les mêmes questions supplémentaires et la même difficulté, tant que la version du générateur de questions est la même.

La graine n’est jamais transmise au modèle, et elle ne fait pas se répéter les réponses.

Quand vous retestez, le champ s’appelle **Graine des questions nouvelles**. Il ne choisit que les questions nouvelles, car les questions répétées restent telles quelles. Si votre nombre devait répéter une question précédente, Modelshot en prend un autre. Un message qui commence par **Avec la graine** indique votre nombre et celui qui a été utilisé.

Un de vos propres benchmarks dont chaque question n’a qu’une variante n’a pas de graine. L’instantané montre ses graines sous [Modèle et paramètres](#model-and-configuration).

Si le texte ne peut pas être utilisé, le champ a un contour rouge et le panneau affiche **La graine doit être un nombre entier compris entre 0 et 18446744073709551615.** Corrigez le nombre ou videz le champ.

| Par défaut | Valeurs autorisées | Gardé par « Définir par défaut » | Enregistré dans l’instantané |
| --- | --- | --- | --- |
| Automatique | Vide, ou un nombre entier de 0 à 18446744073709551615 | Non | Oui |

Dans le terminal, utilisez `modelshot snapshot --seed 42`.

### Profils de paramètres

Un profil conserve sous un nom un ensemble de limites et de paramètres de génération. En un seul choix, vous interrogez de nouveau n’importe quel modèle avec les mêmes paramètres, sans saisir chaque valeur à la main.

Un profil contient ces valeurs :

- [Limite de sortie](#output-token-cap), [Limite de requêtes](#max-requests), [Réessais](#retries) et [Délai d’attente](#timeout)
- [Température](#temperature), [Top p](#top-p) et [Effort de raisonnement](#reasoning-effort)
- un [prompt système](#system-prompt), si vous en incluez un

Il ne contient ni le modèle, ni l’adresse du serveur, ni le benchmark, ni le nombre d’essais, ni la graine, ni le seuil de dépenses, ni une clé, ni aucune autorisation.

Pour en créer un, fixez les valeurs dans le formulaire et choisissez **Enregistrer comme profil…** dans **Paramètres avancés**. La fenêtre s’ouvre avec les valeurs du formulaire. Saisissez un **Nom du profil** de 80 caractères au maximum, vérifiez les valeurs et choisissez **Enregistrer le profil**. Un champ que vous videz garde la valeur par défaut qu’il affiche. **Inclure un prompt système** est d’abord désactivé. Si vous l’activez, le texte est envoyé avec chaque requête qui utilise le profil et enregistré dans chaque instantané, n’y mettez donc jamais de clé.

Pour en utiliser un, choisissez-le dans la liste **Profil de paramètres**. Il fixe toutes les valeurs du profil, et ce que le profil ne contient pas revient à sa valeur par défaut. Il y a deux exceptions. Un prompt système que vous avez saisi reste, sauf si le profil apporte le sien, et [Arrêt après ce coût communiqué (USD)](#stop-after-reported-usd) reste aussi. Votre autorisation est retirée, et rien n’est envoyé.

La liste montre ce qui est dans le formulaire :

- **Paramètres par défaut** signifie que toutes les valeurs sont celles par défaut. Choisissez cette ligne pour y revenir.
- **Vos propres paramètres** signifie que vous avez changé des valeurs sans utiliser de profil.
- Un nom désigne le profil correspondant. Si vous changez une valeur ensuite, le nom est suivi de **modifié**.

Les lignes sous la liste disent ce que fait votre choix, par exemple **Partiel : pose au maximum 5 des 12 questions et essais prévus.** ou **Anthropic n’accepte pas d’effort de raisonnement, ce paramètre n’est donc pas repris.** Lisez-les, car un profil peut aussi supprimer ou relever une limite que vous avez fixée.

**Gérer…** ouvre la fenêtre **Profils de paramètres**. Vous y accédez aussi par la [recherche](#find-anything). **Nouveau profil** en commence un avec des champs vides. Sélectionnez un profil pour voir ses valeurs. **Utiliser ce profil** les place dans le formulaire, et **Modifier**, **Dupliquer** et **Supprimer** font ce que leur nom indique. **Annuler la suppression** fait revenir un profil supprimé tant que vous ne faites rien d’autre et ne fermez pas la fenêtre. Si vous modifiez un profil en cours d’utilisation, le formulaire suit.

Vous pouvez garder jusqu’à 200 profils. Ils se trouvent dans le fichier `saved.json` de votre [dossier de données](#data-folder), en texte lisible. La ligne de commande utilise les mêmes. [Définir par défaut](#save-defaults) ne retient pas quel profil vous avez utilisé. **Simulation** et **Import manuel** n’envoient aucune requête, un profil n’y change donc rien.

Dans le terminal, `modelshot saved profile list` les affiche, et `modelshot snapshot --saved-profile NAME` en utilise un.

### Adresse du serveur

Indique à Modelshot à quelle adresse répond votre serveur de modèles local. Vous n’en avez besoin que si le serveur n’utilise pas son adresse habituelle sur cet ordinateur.

Le champ **Adresse du serveur sur cet ordinateur** apparaît pour **Ollama** et **Serveur local**. Laissez-le vide si l’adresse grise qu’il affiche est la bonne :

- `http://127.0.0.1:11434` pour Ollama
- `http://127.0.0.1:8080` pour Serveur local

Le nombre à la fin est le port, comparable à un numéro de porte. Le serveur affiche en général son port quand il démarre. Si le vôtre indique 1234, saisissez `http://127.0.0.1:1234`.

Trois formes sont autorisées. Remplacez `PORT` par un nombre de 1 à 65535 :

- `http://127.0.0.1:PORT`
- `http://localhost:PORT`
- `http://[::1]:PORT`

N’ajoutez ni chemin comme `/v1`, ni barre oblique à la fin. Modelshot ajoute le reste. Une adresse sur un autre ordinateur ou sur Internet est refusée, de même que `https`. Un message qui commence par **L’adresse du serveur doit être http://** montre alors l’exemple d’une adresse correcte.

Pour vérifier l’adresse, choisissez **Charger les modèles**. Si une liste apparaît, le serveur répond. Voir [Modèles d’un fournisseur](#models-of-a-provider).

L’adresse appartient à son fournisseur. Si vous choisissez un autre fournisseur, elle quitte le formulaire et revient quand vous revenez à lui.

| Par défaut | Valeurs autorisées | Gardé par « Définir par défaut » | Enregistré dans l’instantané |
| --- | --- | --- | --- |
| L’adresse habituelle | Une adresse sur cet ordinateur | Oui | Seulement si vous en saisissez une |

Dans le terminal, utilisez `modelshot snapshot --endpoint URL`.

### Limite de sortie

La longueur maximale de la réponse que le modèle peut donner à une question, comptée en tokens. Elle limite ce que chaque réponse peut coûter et coupe une réponse trop longue.

Un token est un mot ou un morceau de mot. En anglais, il fait environ quatre lettres, 512 tokens font donc environ 2 000 lettres. La plupart des réponses sont ici bien plus courtes.

Une réponse qui atteint la limite a l’état **Tronquée**. Modelshot garde le texte mais ne lui donne pas de note.

Augmentez la limite si vous voyez cet état. Cela arrive souvent avec les modèles qui raisonnent avant de répondre, car de nombreux fournisseurs comptent le raisonnement caché comme de la sortie. Un tel modèle peut épuiser toute la limite et ne renvoyer aucun texte. Essayez 4 096 dans ce cas.

Une limite plus élevée augmente aussi le coût maximal d’une exécution. La page de vérification montre la limite multipliée par le nombre de requêtes sous la forme **tokens de sortie au maximum**.

Les boutons changent la valeur par pas de 128.

| Par défaut | Valeurs autorisées | Gardé par « Définir par défaut » | Enregistré dans l’instantané |
| --- | --- | --- | --- |
| 512 | De 1 à 32 768 | Oui | Oui |

Dans le terminal, utilisez `modelshot snapshot --max-output-tokens 2048`.

### Réessais

Combien de fois Modelshot peut reposer la même question après un échec temporaire. Il ne repose jamais une question parce que la réponse était fausse.

Une nouvelle tentative suit une connexion perdue, un délai dépassé, une réponse qui indique que vous avez envoyé trop de requêtes, ou une erreur interne du serveur. La première attend une demi-seconde, la deuxième une seconde et la troisième deux secondes. Si le fournisseur demande une pause plus longue, Modelshot attend le temps demandé. Une pause de plus de 30 secondes, ou plus longue que votre [délai d’attente](#timeout), met fin à l’exécution.

Utilisez 1 ou 2 pour une connexion ou un fournisseur qui échoue de temps en temps. Gardez 0 si vous préférez une réponse manquante à une seconde requête. Le résultat indique combien de nouvelles tentatives ont été utilisées.

> Une requête qui a échoué peut tout de même être facturée, et chaque nouvelle tentative aussi.

Les nouvelles tentatives comptent aussi dans la [Limite de requêtes](#max-requests).

Après trois échecs identiques d’affilée, toutes questions confondues, l’exécution s’arrête, et les autres questions ont l’état **Non envoyée**. Les nouvelles tentatives comptent aussi. Une réponse non valide, refusée ou tronquée ne compte pas. Avec 2 ou 3 nouvelles tentatives, une seule question qui échoue toujours de la même façon met fin à l’exécution.

Une valeur dans [Arrêt après ce coût communiqué (USD)](#stop-after-reported-usd) désactive les nouvelles tentatives.

| Par défaut | Valeurs autorisées | Gardé par « Définir par défaut » | Enregistré dans l’instantané |
| --- | --- | --- | --- |
| 0 | De 0 à 3 | Non | Oui |

Dans le terminal, utilisez `modelshot snapshot --retries 2`.

### Délai d’attente

Combien de secondes Modelshot attend une réponse. Une réponse qui prend plus de temps est perdue et compte comme manquante, pas comme fausse.

Le champ s’appelle **Délai d’attente (s)**. Modelshot demande la réponse entière en une seule fois, elle ne commence donc en général à arriver que lorsqu’elle est complète. Si rien n’est arrivé à la fin du délai, ou si une réponse commence puis s’interrompt aussi longtemps, l’état est **Délai dépassé**. Un fournisseur peut aussi signaler son propre dépassement de délai.

Augmentez-le pour un modèle local lent, ou pour un modèle qui raisonne longtemps avant de répondre. Si plusieurs réponses ont l’état **Délai dépassé**, essayez 300. Un modèle sur votre propre ordinateur peut aussi avoir besoin de plus de temps pour la première question, pendant qu’il se charge.

Un long délai d’attente fait durer plus longtemps une exécution dont la connexion est coupée. Après trois délais dépassés d’affilée, l’exécution s’arrête.

Un fournisseur peut terminer et facturer une réponse que vous n’attendez plus.

Les boutons changent la valeur par pas de 10.

| Par défaut | Valeurs autorisées | Gardé par « Définir par défaut » | Enregistré dans l’instantané |
| --- | --- | --- | --- |
| 90 | De 1 à 900 secondes | Non | Oui |

Dans le terminal, utilisez `modelshot snapshot --timeout-seconds 180`.

### Température

Règle à quel point un modèle varie ses mots. Avec des valeurs basses, les réponses à une même question se ressemblent davantage. Avec des valeurs élevées, elles sont plus variées.

Laissez le champ vide. Il affiche alors **Par défaut**, Modelshot n’envoie aucune température et le fournisseur décide. C’est le bon choix si vous voulez voir le modèle tel que la plupart des gens l’utilisent.

Saisissez `0` si vous voulez que les réponses varient aussi peu que le modèle le permet. Ce n’est pas une garantie. De nombreux modèles peuvent encore répondre différemment à 0.

Certains modèles refusent une température. Les requêtes échouent alors avec **Erreur du fournisseur**. Modelshot ne change jamais la valeur de lui-même pour l’éviter. Videz le champ et relancez l’exécution.

Gardez la même valeur pour les instantanés que vous voulez comparer. Un changement de température peut changer le score sans que le modèle ait changé.

Utilisez un point pour les décimales, comme dans `0.7`. Une valeur qui ne peut pas être utilisée affiche l’un de ces messages :

- **La température doit être un nombre compris entre 0 et 2.**
- **La température doit être comprise entre 0 et 2.**
- **Anthropic accepte une température comprise entre 0 et 1.**

| Par défaut | Valeurs autorisées | Gardé par « Définir par défaut » | Enregistré dans l’instantané |
| --- | --- | --- | --- |
| Par défaut, non envoyée | De 0 à 2, avec Anthropic de 0 à 1 | Non | Oui |

Dans le terminal, utilisez `modelshot snapshot --temperature 0`.

### Top p

Limite un modèle à ses mots les plus probables. Une valeur basse écarte les mots inhabituels, et 1 les autorise tous.

À chaque étape, un modèle a une liste de mots suivants possibles, chacun avec une probabilité. Avec `0.9`, il ne choisit que parmi les mots les plus probables qui représentent ensemble 90 %.

Laissez le champ vide. Il affiche alors **Par défaut**, Modelshot n’envoie aucune valeur et le fournisseur décide.

Si vous voulez agir sur la variété des réponses, changez [Température](#temperature) ou cette valeur, mais pas les deux. Sinon, vous ne pouvez pas savoir laquelle a eu un effet. Certains modèles refusent l’une d’elles ou les deux ensemble, et les requêtes échouent alors.

Gardez la même valeur pour les instantanés que vous voulez comparer.

Utilisez un point pour les décimales. Toute autre saisie affiche **Le top p doit être un nombre compris entre 0 et 1.** ou **Top-p doit être compris entre 0 et 1.**

| Par défaut | Valeurs autorisées | Gardé par « Définir par défaut » | Enregistré dans l’instantané |
| --- | --- | --- | --- |
| Par défaut, non envoyé | De 0 à 1 | Non | Oui |

Dans le terminal, utilisez `modelshot snapshot --top-p 0.9`.

### Effort de raisonnement

Indique à certains modèles combien de temps réfléchir avant de répondre. Plus d’effort peut résoudre des questions plus difficiles, mais cela prend plus de temps et consomme en général plus de tokens payants.

Le champ n’apparaît que pour **OpenAI**, **OpenRouter** et **Serveur local**. Pour les autres fournisseurs, Modelshot n’envoie aucun effort, même si une valeur précédente est encore dans le formulaire ou si un [profil de paramètres](#settings-profiles) en contient une.

- **Par défaut** n’envoie rien, et le fournisseur décide.
- **minimal**, **low**, **medium**, **high** et **xhigh** demandent de plus en plus de réflexion.

Tous les modèles ne connaissent pas ce paramètre, et tous ne connaissent pas les cinq mots. Si c’est le cas du vôtre, le fournisseur peut refuser la requête ou ignorer le paramètre. Modelshot ne peut pas savoir s’il a été ignoré.

La réflexion cachée peut compter dans la [Limite de sortie](#output-token-cap). Si vous choisissez plus d’effort et que des réponses deviennent **Tronquées**, augmentez la limite. Si leur état devient **Délai dépassé**, augmentez le [délai d’attente](#timeout).

Deux instantanés avec un effort différent montrent l’effet du paramètre en même temps que tout changement du modèle. Gardez le même effort si vous voulez suivre un modèle.

| Par défaut | Valeurs autorisées | Gardé par « Définir par défaut » | Enregistré dans l’instantané |
| --- | --- | --- | --- |
| Par défaut, non envoyé | Par défaut ou l’un des cinq niveaux | Non | Oui |

Dans le terminal, utilisez `modelshot snapshot --reasoning-effort low`.

### Prompt système

Une instruction que le modèle reçoit avant chaque question, comme un rôle ou une règle. Elle vous permet de tester un modèle tel que vous l’utilisez dans votre propre travail.

Laissez ce champ vide pour un test simple du modèle. Remplissez-le si votre application envoie toujours la même instruction et si vous voulez savoir comment le modèle s’en sort avec elle.

Une instruction peut faire baisser les scores sans que le modèle y soit pour rien. Les questions demandent des formes exactes, par exemple un nombre seul. Si votre texte dit « explique toujours ta réponse », des réponses justes peuvent ne pas respecter la forme demandée.

Le texte part avec chaque question et augmente chaque fois le nombre de tokens d’entrée. Une instruction de 400 lettres ajoute environ 100 tokens à chaque requête.

> Le texte complet est enregistré dans chaque instantané, lisible par toute personne qui obtient le fichier. N’y mettez ni mots de passe, ni clés, ni données privées.

La page de vérification le montre de nouveau sous **Prompt système inclus**.

Un prompt système n’est envoyé qu’au fournisseur pour lequel vous l’avez saisi. Si vous choisissez un autre fournisseur, le texte quitte le formulaire, et une ligne indique, par exemple, **Le prompt système était destiné à Anthropic. OpenAI ne le reçoit pas.** Choisissez **L’envoyer ici aussi** si l’autre fournisseur peut le recevoir. Si vous revenez au premier fournisseur, le texte est de nouveau là.

Pour garder un prompt système pour des exécutions suivantes, incluez-le dans un [profil de paramètres](#settings-profiles).

Un texte trop long affiche **Le prompt système dépasse 16 Kio.**

| Par défaut | Valeurs autorisées | Gardé par « Définir par défaut » | Enregistré dans l’instantané |
| --- | --- | --- | --- |
| Vide | Jusqu’à 16 Kio, environ 16 000 lettres | Non | Oui |

Dans le terminal, utilisez `modelshot snapshot --system TEXT`, ou `--system-file FILE` pour un texte plus long.

### Définir par défaut

Retient les choix principaux de ce formulaire, pour qu’un nouvel instantané commence avec eux la prochaine fois que vous ouvrez Modelshot. Les clés et les autorisations ne sont jamais enregistrées.

| Retenu | Non retenu |
| --- | --- |
| Fournisseur et identifiant du modèle | Difficulté et graine |
| Taille du benchmark et questions supplémentaires | Nouvelles tentatives et délai d’attente |
| Essais par question | Température, top p et effort de raisonnement |
| Limite de sortie | Prompt système et profil de paramètres choisi |
| Adresse du serveur, pour un serveur local | Limite de requêtes et seuil de dépenses |

Quand vous l’avez choisi, un message confirme : **Le modèle, l’adresse du serveur, le benchmark, les questions supplémentaires, le nombre d’essais et la limite de sortie sont enregistrés. Les clés et les autorisations ne sont jamais enregistrées.**

L’identifiant du modèle ne doit pas être vide. Sinon, vous lisez **Saisissez un nom de modèle avant d’enregistrer ces valeurs par défaut.** et rien n’est enregistré.

Pour garder plusieurs modèles, ou des paramètres comme la température, utilisez [Modèles enregistrés](#saved-models) et [Profils de paramètres](#settings-profiles). Une clé API n’est conservée que par sa propre case à cocher. Voir [Conserver une clé](#remember-a-key).

Ces choix vont dans le fichier `preferences.json` de votre [dossier de données](#data-folder). La ligne de commande utilise le même fichier.

Le bouton se trouve à la fin de **Paramètres avancés**. Il est absent quand vous utilisez votre propre benchmark, quand vous retestez ou planifiez, et tant que le fichier des préférences est endommagé. Voir [Préférences endommagées](#damaged-preferences).

Dans le terminal, `modelshot config --provider PROVIDER --model MODEL` les enregistre, et `modelshot config` les affiche.

### Questions d’une exécution

Un benchmark intégré teste six compétences, et chaque question a une réponse connue. La moitié des questions revient à chaque nouveau test, l’autre moitié change à chaque fois, et vous pouvez toutes les lire avant de commencer.

Celles qui reviennent s’appellent **Répétées**. Elles restent identiques mot pour mot, chaque réponse peut donc être comparée à la précédente. Les autres s’appellent **Nouvelles**. Elles montrent si un résultat reste vrai pour des questions qui n’étaient pas dans l’instantané précédent. Le panneau à côté du formulaire les représente par des cases pleines et des cases vides.

Les six compétences alternent :

- **Itérateurs Rust** demande ce qu’affichent quelques lignes d’un programme.
- **Calcul avec des entiers** demande un calcul. Au niveau 3, elle s’appelle **Mouvements de stock** et suit le stock d’un entrepôt pendant huit jours.
- **Contraintes d’ordre** demande l’ordre de quelques lettres, à partir d’indices.
- **Contraintes JSON** demande de filtrer et de trier une liste, puis de la renvoyer sous une forme exacte.
- **Recherche en deux étapes** demande de trouver une valeur dans un long texte, en passant par un second tableau.
- **Règlement fictif** demande d’appliquer des règles inventées à un cas.

Les nombres, les textes et les règles sont générés, il ne sert donc à rien de connaître des faits réels.

D’abord viennent toutes les questions répétées, puis toutes les questions nouvelles. Modelshot envoie une question à la fois et attend la réponse. Chaque requête ne contient qu’une seule question. Le modèle ne voit ni les autres questions, ni ses réponses précédentes.

**Vérifier les questions** ouvre la liste. Pour un fournisseur dans le cloud ou un serveur local avec un benchmark intégré, elle se trouve sur la page de vérification, sous **Détails des requêtes et questions**. La première ligne résume le plan, par exemple **12 questions · niveaux de difficulté 1/2/3 · 6 répétées (2/2/2) · 6 nouvelles (2/2/2) · 12 essais prévus**. Les nombres entre parenthèses comptent les questions des niveaux 1, 2 et 3.

En dessous se trouve chaque question avec son nom, comme `replay-001`, sa compétence et son texte complet. **Afficher tout le texte**, ou un bouton qui indique le nombre de lignes, déplie un long texte, et **Afficher moins** le replie. Ce que vous voyez est exactement ce qui sera demandé. Changer le formulaire peut changer les questions. Les réponses attendues ne sont pas affichées.

Pour une planification, la liste s’appelle **Détails du benchmark**. Elle indique **Les questions répétées sont reposées. Les questions nouvelles sont choisies au moment de l’exécution.** Avec un benchmark intégré, elle ne montre que les questions répétées. Avec votre propre benchmark, elle montre toutes les variantes qu’une exécution peut poser.

Les questions de votre propre benchmark sont celles de son fichier. Voir [Plusieurs variantes d’une question](#several-versions-of-a-question).

Dans le terminal, `modelshot snapshot --dry-run --show-questions` les affiche et n’envoie rien.

### Où vont les prompts

Montre qui reçoit vos questions, avant tout envoi. Un prompt est le texte envoyé à un modèle. La réponse dépend uniquement du fournisseur que vous choisissez.

Le formulaire répartit les fournisseurs en deux groupes. Ceux qui sont sous **Cloud** sont des services en ligne, avec la mention **peut facturer des frais sur votre compte**. Ceux qui sont sous **Sur cet ordinateur** ne demandent pas de clé API. Le panneau à côté du formulaire l’indique ensuite pour votre choix :

| Ce qu’indique le panneau | Fournisseur | Qui reçoit les questions |
| --- | --- | --- |
| **Reste sur cet ordinateur** | Simulation | Personne. Les réponses sont écrites à l’avance. Rien n’est envoyé et rien n’est facturé. |
| **Vous recueillez les réponses** | Import manuel | Les personnes ou les services à qui vous les donnez. Modelshot n’envoie rien. Ce que vous collez dans un chat va au service qui se trouve derrière. |
| **Envoi à un serveur sur cet ordinateur** | Ollama, Serveur local | Uniquement ce serveur. Il pourrait transmettre le texte sur Internet, par exemple s’il propose des modèles dans le cloud. Modelshot ne peut pas le voir, utilisez donc un serveur auquel vous faites confiance. |
| **Envoi à Anthropic**, ou le nom d’un autre fournisseur dans le cloud | Cloud | Cette entreprise, par une connexion chiffrée à son adresse fixe. OpenRouter transmet les questions à un autre hôte. |

Chaque requête à un modèle contient :

- l’identifiant du modèle et le texte d’une seule question
- votre [prompt système](#system-prompt), si vous en avez saisi un
- la limite de tokens de sortie, ainsi que la température, le top p ou l’effort de raisonnement si vous les avez fixés
- votre [clé API](#api-key), uniquement pour les fournisseurs dans le cloud et uniquement pour celui auquel elle appartient

Les réponses attendues, les règles de notation, les tests cachés et les graines ne sont jamais envoyés au modèle que vous testez. Si vous faites appel plus tard à un [juge IA](#ai-judge), ce second modèle reçoit une réponse rédigée avec sa question, la réponse attendue et les règles. Aucun serveur de Modelshot ne reçoit les questions, les réponses ou les clés d’une exécution.

D’autres demandes ne contiennent aucune question :

- **Charger les modèles** demande sa liste de modèles à un fournisseur ou à un serveur local. Cela envoie votre clé à un fournisseur dans le cloud. Voir [Modèles d’un fournisseur](#models-of-a-provider).
- Pour **OpenRouter**, Modelshot peut envoyer une seconde demande pour connaître le coût d’une requête.
- Pour **Ollama**, il demande la liste des modèles installés avant et après une question.
- La [Marketplace](#marketplace-page) charge sa liste publique, et un benchmark quand vous le lisez ou le téléchargez. Aucune clé n’est envoyée avec ces demandes.
- Avec un [compte dans la marketplace](#marketplace-account), ce que vous publiez, évaluez, écrivez ou signalez y est envoyé quand vous appuyez sur le bouton d’envoi. Un benchmark publié est public, avec toutes ses questions et toutes ses réponses.

Dans le terminal, ajoutez `--dry-run` à `modelshot snapshot` et lisez la ligne qui commence par `Goes to`. Rien n’est envoyé.

### Exécution de code

Permet à Modelshot d’exécuter des programmes écrits par le modèle, dans un conteneur fermé, afin de pouvoir les noter. Sans cette autorisation, les programmes sont enregistrés sans note.

Seule la question supplémentaire **Programme Rust** demande de tels programmes. Voir [Questions supplémentaires](#extra-tasks). La case se trouve à côté du formulaire pour **Simulation**, si le benchmark contient cette question, et toujours pour **Import manuel**, car une feuille de réponses peut contenir de tels programmes. Pour les autres fournisseurs, et pour toute planification, elle se trouve sur la page de vérification si le benchmark contient cette question.

La case **N’exécuter les programmes Rust qu’avec des limites Docker vérifiées** est vide à chaque démarrage. Elle se vide de nouveau quand vous quittez la page, changez une limite ou la clé, ou lancez une exécution. Elle n’est jamais enregistrée.

Un programme écrit par un modèle peut contenir n’importe quoi, Modelshot n’en exécute donc jamais un directement sur votre ordinateur. Il a besoin de Docker, un programme séparé qui exécute des logiciels dans des conteneurs, fermés à vos fichiers. Pour le préparer :

1. Installez Docker sur cet ordinateur, avec des conteneurs Linux. Un Docker sur un autre ordinateur est refusé.
2. Téléchargez la seule image que Modelshot accepte. Une image est le contenu prêt à l’emploi d’un conteneur. Modelshot ne la télécharge jamais de lui-même.
3. Vérifiez le résultat avec `modelshot sandbox`. La commande nomme l’image, puis affiche `Docker prerequisites available`, ou `sandbox unavailable` avec une liste de ce qu’il lui faut.

```sh
digest=996ea1f6b13cbc7c6af06cca5e109a178aadc9717bfcd58ca64240f9bbc15e7c
docker pull rust@sha256:$digest
modelshot sandbox
```

Ces lignes sont destinées à un terminal sous Linux ou macOS. Sous Windows, tapez le long nombre directement après `sha256:`.

Chaque programme a son propre conteneur, sans réseau et sans accès à vos fichiers. Il peut utiliser un processeur, 768 Mio de mémoire, 15 secondes pour la compilation et 3 secondes pour l’exécution.

- Un programme qui ne se compile pas, ou qui s’arrête sur une erreur, n’obtient aucun point.
- Un programme qui prend trop de temps n’obtient pas de note. La réponse affiche **Délai du bac à sable dépassé. Pas de score d’exactitude.**
- Si la case était vide, le programme est enregistré sans note. La réponse affiche **L’exécution de code n’était pas autorisée pour cet instantané, ce programme a donc été enregistré sans être exécuté.**
- Si Docker n’était pas prêt, il n’y a pas de note non plus. La réponse affiche **Aucun bac à sable sûr n’était disponible, ce programme n’a donc pas été exécuté. Les diagnostics indiquent ce qu’il lui faut.**

**Tests et diagnostics**, sous la réponse, contient les détails. Si Docker n’était pas prêt, vous y trouvez la liste de ce qu’il faut à Modelshot. Pour un programme qui a été exécuté, vous y trouvez chaque test. Modelshot exécute alors le programme une fois de plus avec de petites entrées, pour trouver un exemple simple d’erreur. Cela ne change pas le score.

Décidez avant l’exécution. Un programme enregistré sans être exécuté ne peut pas l’être plus tard. Seule une personne peut encore le noter. Voir [Évaluer une réponse](#review-an-answer).

> Un conteneur n’est pas une barrière parfaite. Il partage le noyau de son système avec d’autres programmes, et personne n’a certifié cette protection de façon indépendante. En cas de doute, laissez la case vide.

Dans le terminal, `modelshot sandbox` indique si des programmes peuvent être exécutés ici, et `modelshot snapshot --execute-code` les exécute pour un seul instantané.

### Import manuel

Pour les réponses que vous recueillez vous-même, par exemple dans un chat ou dans un programme que Modelshot ne peut pas joindre. Modelshot écrit les questions dans un fichier, vous y inscrivez les réponses, et il les note.

1. Choisissez **Import manuel** et un benchmark. **Rapide** signifie 12 réponses à recueillir.
2. Choisissez **Préparer la feuille de réponses…** et enregistrez le fichier. La boîte de dialogue s’ouvre dans le dossier `exports` et propose le nom `answers.json`. Un second fichier, `answers.json.private.json`, apparaît à côté.
3. Ouvrez `answers.json` dans un éditeur de texte. Donnez au modèle un `prompt` à la fois, de préférence dans un nouveau chat pour chacun, afin que les réponses précédentes ne l’aident pas.
4. Mettez chaque réponse à la place de `null`, entre guillemets droits doubles. Enregistrez le fichier.
5. Revenez au formulaire, choisissez **Import manuel**, saisissez un **Nom du modèle** et choisissez **Importer les réponses…**. Sélectionnez `answers.json`.

Une entrée remplie ressemble à ceci :

```json
{
  "task": "replay-001",
  "attempt": 1,
  "prompt": "The question, already filled in",
  "answer": "First line\nSecond \"quoted\" line"
}
```

Écrivez un saut de ligne sous la forme `\n`, un guillemet droit double sous la forme `\"` et une barre oblique inverse sous la forme `\\`. Laissez `null` là où vous n’avez pas de réponse. Elle a l’état **Manquante** et n’a pas de note. Des guillemets vides comptent comme une réponse et sont notés comme faux.

Ne changez rien d’autre dans le fichier, ni l’ordre ni les questions. Une réponse peut faire jusqu’à 32 Kio.

> Le fichier qui se termine par `.private.json` contient les réponses attendues. Gardez-le à côté de la feuille, et ne le donnez jamais au modèle ni à une personne qui répond.

Les questions viennent de ces deux fichiers, pas de ce que montre le formulaire au moment de l’import. Si la feuille contient un programme à noter, cochez la case prévue pour cela avant l’import. Voir [Exécution de code](#code-execution).

Messages que vous pouvez voir :

- **Feuille de réponses enregistrée. Gardez le fichier privé associé .private.json sur cet ordinateur et ne partagez que des prompts individuels.** La feuille est prête.
- **existe déjà. Choisissez un nouveau nom de fichier pour conserver l’original.** Rien n’a été écrit.
- **a une question, un prompt ou un essai qui ne correspond pas, ou une réponse de plus de 32 Kio.** Le début de la phrase nomme l’entrée à corriger.
- **JSON non valide ou type de champ inattendu** et un numéro de ligne signalent une erreur d’écriture, souvent un guillemet manquant ou un saut de ligne qui n’est pas écrit `\n`.
- **Il lui faut le fichier** et un nom qui se termine par `.private.json` signifient que le second fichier n’est pas à côté de la feuille.
- **le fichier privé qui se trouve à côté ne vont pas ensemble** signifie que les deux fichiers viennent de feuilles différentes. Utilisez les deux qui ont été enregistrés ensemble.
- **11 au lieu de 12** signifie qu’une entrée a été supprimée ou ajoutée.

Modelshot ne peut pas vérifier qui a donné les réponses. Pour répéter un tel instantané, choisissez **Retester** et préparez-y une feuille. Une planification ne peut pas le faire.

Dans le terminal, `modelshot prepare --out FILE` écrit la feuille, et `modelshot import FILE --model NAME` la lit.

## Vérifier et lancer

### Vérification avant l’envoi

La dernière page avant une exécution. Elle montre combien de requêtes et de tokens l’exécution peut utiliser au maximum. Aucune question ne quitte cet ordinateur tant que vous n’avez pas choisi le bouton de cette page.

Vous y arrivez avec **Vérifier l’instantané** ou **Vérifier la planification**. La page apparaît pour les fournisseurs dans le cloud et les serveurs locaux, et pour toute planification. Un instantané isolé d’une simulation démarre sans elle, de même qu’un [Import manuel](#manual-import). La mention **Aucune question n’a encore été envoyée** se trouve en haut. **Retour** ramène au formulaire avec tout ce que vous y avez saisi.

Sous le modèle et son fournisseur se trouvent trois quantités. Voici ce qu’elles indiquent pour **Rapide** :

- **12 requêtes au maximum** est le nombre de questions multiplié par le nombre d’essais. Chaque nouvelle tentative que vous autorisez ajoute encore le même nombre, ce qui fait 24 avec 1 nouvelle tentative. La [Limite de requêtes](#max-requests) peut réduire ce nombre.
- **6 144 tokens de sortie au maximum** est ce nombre multiplié par la [limite de tokens de sortie](#output-token-cap). La plupart des réponses sont bien plus courtes.
- **tokens d’entrée** est une estimation de ce qui est envoyé, avec votre prompt système et toutes les nouvelles tentatives possibles. Elle compte quatre octets de texte, soit environ quatre lettres anglaises, pour un token. Le nombre réel peut être différent, surtout pour du code et pour d’autres langues. Une limite de requêtes ne réduit pas ce nombre.

Une planification montre le nombre d’exécutions, les requêtes de toutes les exécutions réunies et les tokens de sortie d’une exécution. L’entrée estimée d’une exécution se trouve sous **Détails des requêtes et questions**. Une planification simulée affiche **0 requête**, car rien n’est envoyé.

Modelshot n’affiche aucun prix, car il ne connaît pas les prix d’un fournisseur. Pour une estimation approximative du coût maximal, cherchez chez lui les prix de l’entrée et de la sortie. Multipliez chaque quantité de tokens par son propre prix et additionnez les deux résultats. Pour une planification, multipliez la somme par le nombre d’exécutions.

Le reste de la page :

- **Destination** est l’adresse d’un serveur local.
- **Limites** contient la [Limite de requêtes](#max-requests) et, pour OpenRouter, [Arrêt après ce coût communiqué (USD)](#stop-after-reported-usd). Vous pouvez changer les deux ici.
- **Prompt système inclus** montre votre instruction en entier. La ligne n’est là que si vous en avez écrit une.
- **Détails des requêtes et questions** montre les paramètres et toutes les questions. Voir [Détails des requêtes](#request-details).

Le panneau à côté dépend du fournisseur :

- **Autoriser** est destiné aux fournisseurs dans le cloud. Il demande votre clé et votre autorisation. Voir [Autoriser une exécution](#authorize-a-run).
- **Tout est prêt** est destiné aux serveurs locaux et aux simulations. Il indique où vont les questions. Pour un serveur local, il indique aussi **Dépenses exactes indisponibles.** Modelshot ne peut pas voir si ce serveur transmet les questions à un service payant.
- **Exécution de code** apparaît si le benchmark contient des programmes. Voir [Exécution de code](#code-execution).

**Prendre l’instantané** lance l’exécution, et **Démarrer la planification** démarre une planification. Si un cadre rouge explique un problème, le panneau indique **Corrigez le problème à côté de ce panneau pour continuer.** Corrigez la limite sur cette page, ou choisissez **Retour** et corrigez le formulaire.

Dans le terminal, ajoutez `--dry-run` à `modelshot snapshot`, `modelshot recheck` ou `modelshot watch`. La commande affiche la vérification et n’envoie rien.

### Limite de requêtes

Le plus grand nombre de requêtes qu’une exécution peut envoyer. L’exécution prend fin quand il est atteint. Il ne limite pas l’argent dépensé, car chaque requête peut avoir un coût différent.

Le champ se trouve sur la page de vérification, sous **Limites**. Laissez-le vide pour poser toutes les questions. Il affiche alors **Plan complet**.

Saisissez un petit nombre pour un premier test. Avec `2`, Modelshot envoie deux requêtes, et vous apprenez si la clé, le modèle et les paramètres fonctionnent. Les autres questions ont l’état **Limite atteinte**, et l’instantané reçoit l’étiquette **Partiel**.

Si le nombre est trop petit pour tout le plan, un cadre rouge indique jusqu’où il va, par exemple **PARTIEL · Au plus 2/12 questions (Répétées : 2, Nouvelles : 0), 2/12 essais. Les nouvelles tentatives consomment des requêtes. Une limite de requêtes ne limite pas le coût.** Vous pouvez tout de même démarrer. Les questions répétées, qui reviennent à chaque nouveau test, sont posées en premier.

Chaque [nouvelle tentative](#retries) compte comme une requête, une exécution peut donc aussi atteindre la limite sans ce cadre. Dans une planification, le nombre vaut pour chaque exécution et non pour toutes les exécutions réunies.

Un nouveau test et une planification commencent avec le nombre de l’instantané qu’ils répètent. Videz donc le champ après un essai. Un [profil de paramètres](#settings-profiles) peut aussi contenir ce nombre. Une modification sur la page de vérification retire votre autorisation.

Une saisie incorrecte affiche **La limite de requêtes doit être un nombre entier supérieur à 0.** ou **La limite de requêtes doit être d’au moins 1.**

| Par défaut | Valeurs autorisées | Gardé par « Définir par défaut » | Enregistré dans l’instantané |
| --- | --- | --- | --- |
| Vide, le plan complet | Un nombre entier à partir de 1 | Non | Oui |

Dans le terminal, utilisez `modelshot snapshot --max-requests 20`.

### Arrêt après ce coût communiqué (USD)

Met fin à une exécution dès que les coûts communiqués par OpenRouter atteignent ce montant en dollars américains. La dernière requête peut le dépasser, c’est donc un seuil d’arrêt et non une limite garantie.

Le champ se trouve sur la page de vérification, sous **Limites**. Il n’existe que pour **OpenRouter**, car aucun autre fournisseur ne communique le coût de chaque requête.

Modelshot additionne les coûts après chaque réponse. Avec `0.50`, il s’arrête avant la question suivante dès que 0,50 USD ou plus ont été communiqués. Les questions restantes ont l’état **Limite atteinte**.

L’exécution s’arrête aussi si un coût manque, ou si OpenRouter indique qu’un autre de vos comptes paie une partie. Modelshot ne devine aucun montant. Une requête qui a échoué n’a pas de coût, un seul échec met donc fin à l’exécution. Un montant plus élevé n’y change alors rien.

Un montant dans ce champ désactive les [nouvelles tentatives](#retries).

Dans une planification, le montant couvre toutes les exécutions réunies, et la page indique **Le seuil en USD s’applique à toute la planification.** Chaque exécution commence avec ce que les précédentes ont laissé.

Un nouveau test commence avec le montant de l’instantané qu’il répète. Si celui-ci vient d’une planification, il s’agit du solde avec lequel son exécution a commencé, qui peut être très petit. La page indique alors **Ce montant provient de la référence. Dans une planification, c’est le solde restant pour sa dernière exécution.** Vérifiez le montant avant de démarrer.

> Pour une limite ferme, fixez-en une aussi dans votre compte chez le fournisseur.

Une saisie incorrecte affiche **Le seuil de dépenses doit être un montant en USD supérieur à 0.** ou **Le seuil de dépenses doit être supérieur à zéro USD.** Une modification retire votre autorisation.

| Par défaut | Valeurs autorisées | Gardé par « Définir par défaut » | Enregistré dans l’instantané |
| --- | --- | --- | --- |
| Vide, aucun arrêt | Plus de 0, avec 18 décimales au maximum | Non | Oui, sous le nom **Seuil de dépenses** |

Dans le terminal, utilisez `modelshot snapshot --stop-at 0.50`.

### Détails des requêtes

Indique les paramètres et les limites qui accompagnent les requêtes, ainsi que toutes les questions. Lisez cette partie pour être sûr que l’exécution utilise bien ce que vous vouliez.

Ouvrez la ligne **Détails des requêtes et questions** sur la page de vérification :

- **Entrée** est la taille estimée de tout ce qui peut être envoyé, en tokens, avec votre prompt système et toutes les nouvelles tentatives possibles. Sans l’enveloppe des messages signifie que les petits ajouts d’un fournisseur autour de chaque question ne sont pas comptés.
- **Limites** montre le [délai d’attente](#timeout), les [nouvelles tentatives](#retries) et la limite de requêtes.
- **Seuil de dépenses** montre le montant auquel l’exécution s’arrête, si vous en avez fixé un. Vérifié après chaque requête signifie que le contrôle a lieu après chaque réponse.
- **Température**, **Top p** et **Effort de raisonnement** apparaissent si vous les avez fixés.
- **Limite de sortie** est la [limite de tokens de sortie](#output-token-cap).
- **Outils** indique **Désactivés**. Le modèle ne peut ni chercher sur le web ni exécuter des programmes par l’intermédiaire de Modelshot.
- **Non définis** nomme les paramètres qui ne sont pas envoyés. Le fournisseur les décide, et il peut changer son choix plus tard.

Pour changer un paramètre, choisissez **Retour**. Seules les valeurs sous **Limites** peuvent être changées sur cette page.

**Vérifier les questions** montre chaque question en entier. Dans une planification, cette partie s’appelle **Détails du benchmark** et ne montre que ce qui peut être connu avant l’exécution. Pour un benchmark intégré, ce sont les questions qui reviennent, car chaque exécution en tire de nouvelles pour le reste. Pour votre propre benchmark, vous voyez toutes les variantes de ses questions. Voir [Questions d’une exécution](#questions-in-a-run).

Les mêmes paramètres sont enregistrés avec les réponses. Voir [Modèle et paramètres](#model-and-configuration).

Dans le terminal, `modelshot snapshot --dry-run --show-questions` les affiche.

### Autoriser une exécution

Votre accord pour envoyer les questions à un fournisseur dans le cloud et pour payer les réponses. Modelshot le demande avant chaque exécution ou planification et ne le retient jamais.

Le panneau **Autoriser** sur la page de vérification demande deux choses :

1. Une clé sous **Clé API**. Si vous en avez déjà saisi ou enregistré une pour ce fournisseur, ou si elle est dans l’environnement, elle est utilisée. La ligne sous le champ indique de quelle clé il s’agit. Voir [Clé API](#api-key).
2. Une coche à **J’autorise l’envoi de ces prompts et le paiement de cette exécution.** Pour une planification, le texte est **J’autorise l’envoi de prompts et le paiement de toutes les exécutions de cette planification.** Une seule autorisation couvre alors toutes ses exécutions.

Le bouton reste gris tant que vous n’avez pas les deux. La ligne en dessous nomme ce qui manque : **Il manque encore une clé API.**, **Il manque encore votre autorisation.** ou **Il manque encore une clé API et votre autorisation.**

La case se vide quand vous changez une limite ou la clé, ou quand vous quittez la page. Cochez-la donc en dernier.

Une note indique ce que l’on sait du coût :

- Pour Anthropic, OpenAI et Google Gemini, elle commence par **Dépenses exactes indisponibles.** Ils ne communiquent pas le coût de chaque requête, consultez donc la page de facturation de votre compte.
- OpenRouter communique un coût pour chaque requête. Certains coûts peuvent manquer, et des comptes liés dans d’autres entreprises peuvent facturer séparément.

> Modelshot ne peut pas promettre ce qu’une exécution coûtera. Fixez une limite de dépenses dans votre compte chez le fournisseur avant de démarrer.

Si une planification avec le même fournisseur est active, le panneau indique **La planification en cours utilise sa propre copie de la clé avec laquelle elle a démarré, jusqu’à ce que vous l’arrêtiez.** Un changement de clé ici n’atteint pas cette planification.

Les serveurs locaux et les simulations ne demandent ni clé ni autorisation.

Dans le terminal, `modelshot snapshot --allow-remote` donne l’autorisation pour cette exécution uniquement. Après `modelshot watch`, elle vaut pour toute la planification.

### Exécution en cours

Montre où en est une exécution pendant que le modèle répond. Vous pouvez l’arrêter à tout moment et garder toutes les réponses déjà arrivées.

La page montre le fournisseur, le modèle, une case pour chaque réponse, **Réponse 5 sur 12** et le temps écoulé. Les questions partent une par une. La barre latérale et les raccourcis attendent la fin de l’exécution, sauf **Guide** et F1, qui ouvrent ce guide à côté de l’exécution. Vous pouvez réduire la fenêtre.

**Arrêter après la requête** met fin à l’exécution. Une requête en cours peut encore aboutir, et sa réponse est enregistrée. Avec un fournisseur dans le cloud, elle peut coûter de l’argent. Si Modelshot attend avant une nouvelle tentative, l’attente prend fin aussitôt et plus rien n’est envoyé. Les questions qui n’ont pas été posées ont l’état **Annulée**, et vous lisez **Exécution arrêtée. Les réponses reçues sont enregistrées dans cet instantané.** Si aucune n’est arrivée, vous lisez **Exécution arrêtée avant l’arrivée d’une réponse. Dans l’instantané, toutes les questions figurent sans réponse.**

Si vous fermez la fenêtre, Modelshot demande d’abord confirmation. **Fermer** arrête alors l’exécution comme ce bouton, met fin aussi à une planification active et ferme la fenêtre une fois les réponses enregistrées. Voir [Fermeture de Modelshot](#closing-modelshot).

Une exécution prend aussi fin d’elle-même avant son terme :

- après trois échecs identiques d’affilée, s’il s’agit de **Délai dépassé**, **Limite du fournisseur**, **Erreur réseau** ou **Erreur du fournisseur**. Chaque nouvelle tentative compte aussi.
- quand le fournisseur refuse la clé, ou qu’une réponse la contient
- quand le fournisseur demande une pause de plus de 30 secondes, ou plus longue que votre délai d’attente
- à la limite fixée par [Limite de requêtes](#max-requests) ou [Arrêt après ce coût communiqué (USD)](#stop-after-reported-usd)

Dans chaque cas, l’instantané est enregistré, et toute question sans réponse a un état qui dit pourquoi. Voir [État des réponses](#response-statuses).

À la fin de l’exécution, son résultat s’ouvre. Quand vous avez retesté, la comparaison avec l’instantané précédent s’ouvre. Si aucune réponse n’est arrivée en entier, un message rouge indique **Aucune réponse n’a pu être notée.** avec la raison, par exemple **Le fournisseur n’a pas accepté la clé API (HTTP 401).** Il se termine par **Les données sont enregistrées dans Instantanés.** Voir [Des requêtes échouent](#requests-fail).

Avec un fournisseur dans le cloud ou un serveur local, chaque réponse est écrite aussitôt dans un fichier. Si l’ordinateur n’a plus de courant, ou si l’instantané ne peut pas être enregistré à la fin, vous pouvez récupérer les réponses reçues jusque-là. Voir [Exécutions interrompues, fichiers endommagés ou en double](#interrupted-damaged-and-duplicate-files).

L’exécution d’une planification, elle, travaille en arrière-plan. Voir [Planification active](#active-schedule).

Dans le terminal, chaque réponse affiche une ligne, et Ctrl et C met fin à l’exécution après la requête en cours.

## Retester et planifier

### Retester

Repose les questions d’un instantané précédent et compare les réponses. Vous découvrez ainsi si un modèle répond toujours comme avant.

1. Ouvrez un instantané et choisissez **Retester** en haut.
2. Vérifiez **Modèle à interroger**. En général, vous le laissez tel quel.
3. Choisissez **Vérifier l’instantané** et continuez comme pour un nouvel instantané. Un fournisseur dans le cloud demande de nouveau votre clé et votre autorisation. Une simulation démarre aussitôt avec **Prendre l’instantané**.
4. À la fin de l’exécution, la comparaison s’ouvre. Voir [Comparer deux instantanés](#compare-two-snapshots).

Les [questions répétées](#words-used-in-the-app) sont reposées mot pour mot. Les questions nouvelles sont différentes, et aucune d’elles ne figurait dans l’instantané que vous répétez. Un benchmark aux questions fixes les répète toutes.

Ce que montre la page **Retester un instantané** :

- **Questions à répéter** nomme l’instantané, avec son heure et les étiquettes **Partiel** et **Simulé**.
- **Modèle à interroger** indique **Le même modèle que pour la référence.** ou **Ce n’est pas le modèle de la référence. Le résultat comparera deux modèles.** La référence est l’instantané que vous répétez. La ligne indique aussi si vous avez laissé de côté son prompt système.
- **Changer de modèle** vous permet de poser les mêmes questions à un autre modèle. Pour un fournisseur dans le cloud, le champ **Clé API** se trouve en dessous. Si vous choisissez un autre fournisseur, le nom du modèle, l’[adresse du serveur](#server-address) et le [prompt système](#system-prompt) de l’instantané précédent ne sont pas repris. Pour utiliser aussi le prompt avec l’autre fournisseur, choisissez **L’envoyer ici aussi**.
- **Paramètres avancés** commence avec les paramètres de l’instantané précédent, y compris son prompt système. Laissez tout tel quel si vous voulez voir les changements du modèle et non ceux des paramètres. **Graine des questions nouvelles** choisit les questions nouvelles. Voir [Graine](#seed).

Les limites de l’instantané précédent reviennent sur la [page de vérification](#review-before-sending), y compris une petite [Limite de requêtes](#max-requests) fixée pour un essai. Vous ne pouvez pas changer le benchmark, les questions supplémentaires, la difficulté ni le nombre d’essais. Sinon, les deux instantanés ne pourraient pas être comparés.

Votre référence change à la fin de l’exécution. L’instantané que vous avez répété est alors épinglé comme [référence](#baseline), même si vous avez arrêté l’exécution avant la fin ou si aucune réponse n’est arrivée en entier. Un exemple ou un fichier d’un autre dossier ne prend cette place que jusqu’à la fermeture de Modelshot. Si vous quittez cette page avant l’exécution, avec **En prendre un nouveau** ou en ouvrant une autre page, votre référence précédente revient. Votre propre formulaire pour un nouvel instantané est tel que vous l’avez laissé.

Si vous choisissez **Retester** dans une comparaison, c’est l’instantané **Dernier** qui est répété. Pour mesurer chaque fois par rapport à la même référence, ouvrez cet instantané et retestez-le là.

**Une simulation ne peut pas être comparée à une exécution réelle.** apparaît si vous mélangez les deux. Vous pouvez tout de même lancer l’exécution, mais vous n’obtenez pas de comparaison.

Un instantané issu d’un [Import manuel](#manual-import) vous donne une nouvelle feuille de réponses au lieu d’une exécution. Les fichiers de la première version de Modelshot n’ont pas de bouton **Retester**.

Un seul nouveau test avec un score plus bas ne prouve pas que le modèle a changé. Voir [Avant de conclure](#before-you-conclude).

Dans le terminal, `modelshot recheck SNAPSHOT` en répète un. `latest` et `baseline` sont aussi des noms possibles.

### Planification

Répète un instantané à une fréquence fixe, par exemple une fois par jour pendant une semaine. Elle ne fonctionne que tant que Modelshot reste ouvert.

Une planification est utile pour un modèle dont vous dépendez, car un changement se remarque sans que vous ayez à y penser. Ouvrez **Planification** dans la barre latérale, ou appuyez sur Ctrl et 3.

Si aucune référence n’est épinglée, la page demande **Quel instantané faut-il retester ?** Choisissez-en un dans la liste. Elle contient vos 12 instantanés les plus récents, et votre choix est épinglé comme [référence](#baseline). Si vous en voulez un plus ancien, épinglez-le d’abord sur la [Page Instantanés](#snapshots-page). **Choisir un fichier…** prend un instantané d’un autre dossier, qui reste la référence jusqu’à la fermeture de Modelshot. La même question apparaît si l’instantané épinglé vient de la première version de Modelshot, car il ne peut pas être répété. Sans aucun instantané enregistré, vous lisez **Prenez d’abord un instantané**.

Remplissez ensuite **Retester régulièrement** de haut en bas :

- **Questions à répéter** montre la référence. **En choisir un autre** rouvre la liste, et **Garder l’actuel** la ferme.
- **Modèle à interroger** et **Changer de modèle** fonctionnent comme quand vous [retestez](#recheck).
- **Rythme** a trois options : [Fréquence](#interval), [Nombre d’exécutions](#number-of-runs) et [Première exécution](#first-run).
- **Paramètres avancés** contient les paramètres des requêtes, pour les fournisseurs dans le cloud et les serveurs locaux. Ils commencent avec ceux de la référence.
- **Détails du benchmark** montre les questions pour une simulation ou pour votre propre benchmark. Dans les autres cas, cette partie se trouve sur la page de vérification.

Le panneau compte les questions et montre le plan, par exemple **7 exécutions, une par jour** et **Première exécution dans 1 jour, la dernière dans 7 jours.** Choisissez **Vérifier la planification**, contrôlez les quantités, puis choisissez **Démarrer la planification**. Pour un fournisseur dans le cloud, une seule autorisation et une seule clé couvrent toute la planification. La planification garde sa propre copie de la clé en mémoire jusqu’à son arrêt. Si vous ouvrez une autre page avant le démarrage, le modèle et les paramètres redeviennent ceux de la référence.

Chaque exécution répète les questions répétées et tire des questions nouvelles qui ne figuraient pas dans l’exécution précédente. Elle est enregistrée comme n’importe quel autre instantané. Votre référence reste la même, vous pouvez donc lui comparer chaque exécution.

Une planification ne peut pas mélanger des réponses simulées et des réponses réelles. La page dit alors pourquoi :

- **La référence est une simulation. Prenez d’abord un instantané avec « OpenAI », puis planifiez-le.** Le nom est celui de votre fournisseur. **Prendre cet instantané** ouvre le formulaire prévu pour cela, avec le modèle que vous avez choisi.
- **La référence contient de vraies réponses. Une simulation ne peut pas la répéter.** Choisissez un modèle réel, ou un autre instantané à répéter.

**Les imports manuels ne peuvent pas être planifiés. Choisissez un autre fournisseur.** apparaît pour un [Import manuel](#manual-import).

> Une planification ne survit pas à la fermeture de l’application. Modelshot n’installe rien qui fonctionne en arrière-plan, ne démarre pas de lui-même et n’empêche pas l’ordinateur de se mettre en veille. Désactivez la mise en veille automatique si une exécution doit avoir lieu à l’heure.

Si une planification s’est terminée pendant que vous étiez sur une autre page, cette page vous dit comment, jusqu’à ce que vous fermiez le message ou en démarriez une autre. Voir [Planification active](#active-schedule).

Pour répéter un instantané sans la fenêtre, la ligne de commande a une commande semblable. Voir [Commandes pour prendre un instantané et retester](#capture-and-repeat-commands).

Dans le terminal, `modelshot watch SNAPSHOT --every 6h` maintient la planification tant que la commande est en cours.

### Fréquence

Le temps entre le début d’une exécution planifiée et le début de la suivante. Une fréquence plus élevée révèle un changement plus tôt et envoie plus de requêtes.

L’option s’appelle **Fréquence**. Choisissez **1 heure**, **6 heures**, **1 jour** ou **1 semaine**, ou saisissez votre propre durée dans le champ à côté. Tapez un nombre entier et une lettre, sans espace :

- `s` pour des secondes
- `m` pour des minutes
- `h` pour des heures
- `d` pour des jours
- `w` pour des semaines

Par exemple, `30m` signifie toutes les 30 minutes et `2d` un jour sur deux. `1.5h` ne fonctionne pas, mais `90m` oui.

Un jour est un bon début pour un modèle payant. Une exécution par heure envoie 24 fois plus de requêtes.

Si une exécution dure plus longtemps que la durée choisie, les heures manquées ne sont pas rattrapées. L’exécution suivante démarre à la prochaine heure normale. Deux exécutions n’ont jamais lieu en même temps.

Pendant que l’ordinateur est en veille, aucune exécution ne démarre. Si l’une d’elles était prévue à ce moment-là, elle démarre environ une demi-minute après le réveil de l’ordinateur. Les autres exécutions manquées ne sont pas rattrapées, et les suivantes gardent leur heure habituelle. La page [Planification](#active-schedule) montre quand la prochaine démarre.

Une saisie incorrecte affiche **Saisissez une durée comprise entre 1 seconde et 365 jours, comme 30m.** Le bouton reste gris, et la ligne en dessous indique **Corrigez la fréquence pour continuer.**

| Par défaut | Valeurs autorisées | Gardé par « Définir par défaut » | Enregistré dans l’instantané |
| --- | --- | --- | --- |
| `24h` | De 1 seconde à 365 jours | Non | Non |

Dans le terminal, utilisez `modelshot watch SNAPSHOT --every 6h`, avec `s`, `m`, `h`, `d` ou `w` après le nombre.

### Nombre d’exécutions

Combien de fois la planification prend un instantané avant de se terminer. Toutes ensemble, les exécutions déterminent le plus grand nombre de requêtes qui peuvent vous être facturées.

L’option s’appelle **Exécutions**. La première exécution compte, même avec **Démarrer maintenant**. Le panneau dessine un point pour chaque exécution, jusqu’à 12, et un nombre comme **+18** pour les autres.

Avec **Fréquence** sur **1 jour** et 7 exécutions, la planification dure une semaine. Avec **Rapide**, cela fait 7 fois 12, donc 84 requêtes au maximum sans nouvelles tentatives. La page de vérification montre ce total avant le démarrage.

Toute planification a une fin. Pour continuer après la dernière exécution, démarrez-en une autre.

Quelques exécutions vous aident déjà. Elles montrent de combien le score varie alors que rien n’a changé. Sans cela, vous ne pouvez pas juger une baisse ultérieure.

Après la dernière exécution, vous lisez **La planification est terminée. Ses 7 exécutions sont enregistrées dans Instantanés.** Cela ne dit pas que toutes les réponses ont été notées. Cherchez l’étiquette **Partiel** dans la liste.

| Par défaut | Valeurs autorisées | Gardé par « Définir par défaut » | Enregistré dans l’instantané |
| --- | --- | --- | --- |
| 7 | De 1 à 100 000 | Non | Non |

Dans le terminal, utilisez `modelshot watch SNAPSHOT --every 6h --runs 7`.

### Première exécution

Détermine si la planification commence aussitôt ou attend que la durée choisie soit écoulée une fois. Dans les deux cas, la première exécution compte dans le nombre d’exécutions.

- Si **Démarrer maintenant** est coché, la première exécution commence dès que vous choisissez **Démarrer la planification**. Utilisez cette option si la référence est ancienne, ou pour voir aussitôt si la connexion fonctionne.
- Sinon, la première exécution commence une fois la durée écoulée. Avec **Fréquence** sur **1 jour**, c’est demain à la même heure. C’est le bon choix si vous venez de prendre la référence.

Le panneau montre l’effet. Avec 7 exécutions, une par jour, il indique **Première exécution maintenant, la dernière dans 6 jours.** ou **Première exécution dans 1 jour, la dernière dans 7 jours.**

Vous ne pouvez pas saisir une heure de la journée. Pour une exécution tous les matins à neuf heures, démarrez la planification à neuf heures.

| Par défaut | Valeurs autorisées | Gardé par « Définir par défaut » | Enregistré dans l’instantané |
| --- | --- | --- | --- |
| Désactivé | Activé ou désactivé | Non | Non |

Dans le terminal, `modelshot watch SNAPSHOT --every 6h --start-now` commence aussitôt.

### Planification active

Montre quand démarre la prochaine exécution planifiée et combien ont démarré. Entre-temps, vous pouvez travailler sur n’importe quelle autre page, tant que Modelshot reste ouvert.

Tant qu’une planification est en place, la page **Planification** porte l’étiquette **En cours** et montre :

- **Prochaine exécution**, par exemple **dans 5 h 59 min**, ou **En cours** et **Réponse 4 sur 12** pendant une exécution
- une rangée de points pour les 12 premières exécutions, pleins pour celles qui ont démarré
- le décompte, par exemple **Exécutions démarrées : 2 sur 7, une toutes les 6 heures**
- **Modèle**, c’est-à-dire le fournisseur et le modèle
- **Comparée à**, c’est-à-dire l’instantané que répète l’exécution en cours ou la prochaine : d’abord la référence, plus tard l’exécution précédente
- **Clé API**, si la planification garde une copie de votre clé
- **Seuil de dépenses**, c’est-à-dire le montant restant, si vous avez fixé [Arrêt après ce coût communiqué (USD)](#stop-after-reported-usd)

Dans la barre latérale, le mot à côté de **Planification** vous indique son état depuis toutes les pages. **Active** signifie que la planification attend sa prochaine exécution. Un nombre comme **3/12** signifie qu’une exécution est en cours et que 3 réponses sur 12 sont arrivées. **Arrêt** signifie que vous avez arrêté la planification et que sa dernière requête est encore en cours. Si la barre latérale ne montre que des icônes, un point remplace le mot.

Les résultats vont dans **Instantanés** sans changer la page où vous êtes. Pour voir ce qui a changé, ouvrez-en un et choisissez **Comparer**. Il est alors comparé à votre référence.

**Arrêter la planification** y met fin à tout moment. Une exécution en cours se termine après la requête en cours, et ses réponses sont enregistrées dans **Instantanés**. Pour modifier quoi que ce soit dans une planification, arrêtez-la et démarrez-en une nouvelle. Il ne peut y en avoir qu’une à la fois.

Vous pouvez prendre d’autres instantanés entre deux exécutions. Si l’un d’eux est encore en cours au moment où une exécution planifiée doit démarrer, celle-ci attend. Si vous en lancez un pendant une exécution planifiée, vous lisez seulement **Une exécution est déjà en cours.** Votre propre exécution peut échouer ou être arrêtée sans mettre fin à la planification.

Si vous fermez Modelshot, il demande **Fermer Modelshot ?** et dit ce qui prend fin, par exemple le nombre d’exécutions restantes. **Laisser ouvert** revient en arrière, et **Fermer** met fin à la planification. Si une exécution est en cours, la fenêtre reste ouverte jusqu’à ce que les réponses reçues soient enregistrées, puis se ferme d’elle-même. Voir [Fermeture de Modelshot](#closing-modelshot). Réduire la fenêtre ne pose aucun problème.

La planification prend aussi fin d’elle-même. Le message se trouve sur la page **Planification**. Si vous êtes sur une autre page, il y apparaît aussi.

- **La planification est terminée. Ses 7 exécutions sont enregistrées dans Instantanés.** Toutes les exécutions ont eu lieu.
- **La planification s’est arrêtée.** Quelque chose n’a pas fonctionné, et les mots suivants disent quoi.

| Après « La planification s’est arrêtée » | Ce que cela signifie |
| --- | --- |
| **Les dépenses communiquées par le fournisseur ont atteint le seuil d’arrêt de la session.** | Le montant en dollars américains est épuisé. |
| **Le fournisseur n’a pas communiqué la totalité du coût de la dernière exécution, le seuil de dépenses ne peut donc pas fonctionner.** | Un coût manquait, ou un autre compte paie une partie. Consultez le coût dans votre compte avant de recommencer. |
| **La prise de l’instantané a échoué ou s’est arrêtée avant la fin. Vérifiez l’état des réponses et l’adresse du serveur avant de redémarrer.** | Aucune réponse n’est arrivée complète, certaines questions n’ont pas été envoyées, ou une réponse contenait votre clé API et a été supprimée. |
| **Aucune réponse n’a pu être notée.** | Toute l’exécution a échoué. La raison suit, par exemple une clé refusée. |

Après les deux derniers messages, ouvrez l’instantané le plus récent et lisez l’[état](#response-statuses) de ses réponses. Voir aussi [Des requêtes échouent](#requests-fail). Des questions laissées de côté à cause de la [Limite de requêtes](#max-requests) ne mettent pas fin à une planification.

Dans le terminal, une ligne indique quand la prochaine exécution doit démarrer, et Ctrl et C met fin à la planification.

## Lire les résultats

### Page des résultats

Montre les scores d’un instantané, ou de deux côte à côte, et mène à chaque réponse. Commencez ici pour voir ce qu’une exécution a révélé.

Un [instantané](#words-used-in-the-app) est l’enregistrement d’une exécution. Cette page s’ouvre quand une exécution que vous avez lancée se termine, ou quand vous ouvrez un instantané. Si elle indique **Aucun instantané n’est ouvert**, choisissez **Afficher les instantanés** et prenez-en un.

En haut de la page :

- Le nom du modèle, le fournisseur et l’heure. L’heure est en UTC, elle peut donc différer de votre horloge. Placez le pointeur sur le nom pour le voir en entier.
- **Simulé** marque des réponses écrites à l’avance. **Partiel** marque une exécution avec des réponses manquantes ou non notées. **Récupéré** marque une exécution reconstituée après une interruption et dont toutes les réponses ont une note. Voir [Étiquettes Simulé et Partiel](#simulated-and-partial-tags).
- **Retester** ouvre le formulaire pour reposer les mêmes questions. Voir [Retester](#recheck).
- **Exporter le rapport** enregistre le résultat dans un seul fichier. Voir [Exporter un rapport](#export-a-report).
- Le signet épingle cet instantané comme [référence](#baseline). Sur la référence elle-même, le choisir ne change rien. Vous la désépinglez sur la [Page Instantanés](#snapshots-page).
- **Cet instantané** et **Comparer** passent d’un instantané à deux, et inversement. Voir [Comparer deux instantanés](#compare-two-snapshots).

En dessous se trouvent trois onglets. Appuyez sur `1`, `2` ou `3` pour passer de l’un à l’autre quand vous n’êtes pas en train de saisir du texte.

- **Synthèse** contient le constat principal, les scores et une carte de toutes les réponses.
- **Réponses** contient les questions et les réponses elles-mêmes. Le nombre à côté compte toutes les réponses ou, dans une comparaison, celles qui ont changé. Voir [Réponses](#answers).
- **Détails** contient les faits et les paramètres enregistrés. Dans une comparaison, cet onglet s’appelle **Analyse** et contient les chiffres de chaque catégorie.

La première ligne de **Synthèse** est le constat, par exemple **3 réponses sur 12 n’ont pas tous les points** ou **Les 12 réponses ont obtenu tous les points**. Cette ligne ne compte que les réponses qui ont une note. **Aucune réponse n’a encore de score** signifie que rien n’est noté. **2 réponses attendent votre jugement** signifie que des réponses rédigées ont besoin d’une [évaluation](#review-an-answer). Le bouton à côté de la ligne, comme **Lire les 3 réponses**, **Voir 2 réponses non notées** ou **Juger 2 réponses**, ouvre celles qu’il faut lire en premier.

En dessous se trouvent les deux scores, [Répétées](#replay-score) et [Nouvelles](#fresh-score), puis **Cette exécution** et la [carte des réponses](#answer-map).

**Cette exécution** indique le **Benchmark**, le nombre de **Questions** et les **Dépenses**. Les exécutions simulées indiquent **Aucune, simulation**. Seul OpenRouter communique ce qu’a coûté une requête. Avec tout autre fournisseur, vous lisez **Dépenses exactes indisponibles**. Pour un fournisseur dans le cloud, cela ne signifie pas que l’exécution était gratuite, consultez donc votre compte chez lui.

Dans une comparaison, [À quel point est-ce sûr ?](#how-sure-a-comparison-is) remplace **Cette exécution**, et la page ajoute [Avant de conclure](#before-you-conclude). **Retester** et le signet utilisent alors le dernier instantané.

Un instantané de la première version de Modelshot n’a pas d’onglets. Il montre ses réponses et ses **Données du fichier** sur une seule page. Vous pouvez le lire et l’exporter, mais pas le retester.

Dans le terminal, `modelshot inspect SNAPSHOT` montre un instantané et `modelshot compare BASELINE LATEST` en montre deux.

### Comparer deux instantanés

Montre quelles réponses ont changé entre deux instantanés du même benchmark. L’un est la référence, c’est-à-dire le point de comparaison plus ancien, et l’autre est le dernier.

Le plus sûr est de [retester](#recheck). Les questions répétées sont reposées mot pour mot, et des questions nouvelles s’y ajoutent. La comparaison s’ouvre à la fin de l’exécution. Si aucune réponse n’est arrivée en entier, vous voyez le nouvel instantané seul.

Pour comparer des instantanés que vous avez déjà :

1. Choisissez **Comparer** sur la [Page Instantanés](#snapshots-page), ou le bouton **Comparer** d’un résultat ouvert.
2. Sous **Référence**, ouvrez la liste et prenez l’instantané le plus ancien. Cela l’épingle aussi comme référence.
3. Sous **Dernier**, prenez le plus récent.

Chaque liste commence par l’instantané le plus récent. Une ligne indique le modèle, le benchmark et l’heure, car seules deux exécutions des mêmes questions peuvent être comparées. Un champ indique **Sélectionnez un instantané enregistré** tant que rien n’est choisi, et une liste vide indique **Aucun instantané enregistré pour l’instant.** Dès qu’il y a une référence, le signe **Comparer à la référence** sur toute autre ligne de la page Instantanés ouvre aussitôt les deux ensemble.

Pour changer plus tard l’un des instantanés, choisissez le titre de la comparaison, qui a une petite flèche à côté du nom du modèle. Les deux listes s’ouvrent en dessous. Elles se ferment après votre choix, ou quand vous cliquez ailleurs.

Les boutons de dossier, **Choisir le fichier de la référence…** et **Choisir le fichier du dernier instantané…**, ouvrent un fichier d’un autre endroit. Comme référence, il ne reste épinglé que jusqu’à la fermeture de l’application.

La première ligne de la comparaison compte les questions répétées, par exemple **2 questions répétées sur 6 ont un score plus bas**. Si une question a un score plus bas, cette ligne parle de ces questions-là, même si d’autres ont un score plus haut. La ligne suivante donne le reste. Elle indique aussi combien de réponses sont laissées de côté, parce qu’elles ont perdu leur note ou ont été notées autrement qu’avant. Le bouton ouvre les réponses qui ont changé. **Aucun score comparable pour les questions répétées** signifie qu’aucune question répétée n’a été notée de la même façon dans les deux instantanés.

Un cadre orange vous avertit : **Les deux sélections désignent le même instantané.** ou **Notation partielle. Les scores et les écarts n’utilisent que ce qui est noté dans les deux exécutions. Les réponses manquantes peuvent les fausser.**

Vous pouvez comparer des modèles et des paramètres différents, mais les questions doivent être les mêmes et posées de la même façon. Si ce n’est pas le cas, vous lisez **Ces instantanés ne peuvent pas être appariés, car ils n’ont pas posé les mêmes questions de la même façon.** Un tableau marque alors chaque élément par **Idem** ou **Différence** :

| Élément | Ce qui doit être identique |
| --- | --- |
| **Réponses** | Toutes deux simulées ou toutes deux réelles. |
| **Benchmark** | Taille, niveau, questions supplémentaires, fichier de benchmark et générateur. |
| **Graine des questions répétées** | Le nombre qui a déterminé les questions répétées. |
| **Essais** | Combien de fois chaque question a été posée. |
| **Règles de notation** | La version des règles de notation. |

Le générateur est la partie de Modelshot qui écrit les questions intégrées. Deux textes sous **Benchmark** peuvent se ressembler et être tout de même différents, par exemple par les questions supplémentaires.

Vous ne pouvez pas corriger une différence dans des fichiers enregistrés. Ouvrez l’un des deux et choisissez **Retester**. Voir [Deux instantanés ne peuvent pas être comparés](#two-snapshots-cannot-be-compared).

S’il n’y a pas de tableau, l’un des fichiers vient de la première version de Modelshot. Il ne peut pas être comparé à un fichier plus récent, prenez donc un nouvel instantané comme point de départ. Pour deux fichiers de la première version, **Exporter le rapport** les compare dans un fichier.

Dans le terminal, utilisez `modelshot compare BASELINE LATEST`, par exemple `modelshot compare baseline latest`.

### Score des questions répétées

Le score moyen des questions qui reviennent mot pour mot à chaque nouveau test. C’est le score à comparer dans le temps, car pour chaque réponse, il existe une réponse précédente à la question identique.

Le score se calcule ainsi :

- Une réponse obtient une part de ses points. Avec 3 points sur 4, elle obtient 75 %.
- Une question posée plusieurs fois obtient la moyenne de ses essais notés.
- Le score est la moyenne de toutes les questions qui ont une note. Chaque question compte autant que les autres.

Si une exécution est incomplète, le nombre vient en premier et le score ensuite. Vous lisez **4/6 notées** en grands caractères, et en dessous, en orange, **100,0 % sur les réponses notées**. La barre ne couvre alors que la part des réponses qui ont une note, et une ligne en tirets représente le reste. Ainsi, personne ne prend un score sur quatre réponses pour un score sur six. **Pas de score sans réponse notée** signifie qu’il n’y a rien dont on puisse faire la moyenne. Voir [Réponses notées](#graded-coverage).

Dans une comparaison de deux exécutions complètes, vous voyez aussi :

- l’écart en points de pourcentage, noté **pp**, avec un signe plus ou moins. De 100,0 % à 64,0 %, c’est moins 36,0 pp.
- un signe : une flèche vers le bas pour une baisse, une flèche vers le haut pour une hausse, un signe égal si rien n’a changé
- le score précédent, par exemple **Avant : 100,0 %**, et une barre de 0 à 100 % avec un repère à ce score. La partie perdue est teintée de rouge, et une partie gagnée est verte.

Si l’une des deux exécutions a des lacunes, c’est l’écart lui-même qui s’affiche en grands caractères. En dessous, vous lisez le score avant et après, et sur combien de questions les deux reposent, par exemple **sur les 5 questions notées dans les deux exécutions**. Toute question notée dans une seule des deux exécutions est laissée de côté. Si chaque exécution prise seule a un autre score, **Toutes les réponses notées :** l’indique. Pour la comparaison, fiez-vous à la première paire.

Une réponse notée par une autre méthode qu’avant, par exemple par une personne au lieu de la vérification automatique, est laissée de côté de la même façon. Si rien d’autre ne manque, la ligne se termine alors par **notées de la même façon dans les deux exécutions**.

Un petit benchmark varie par grands paliers. Avec six questions répétées, une question perdue représente environ 17 points de pourcentage. Lisez [Degré de certitude d’une comparaison](#how-sure-a-comparison-is) avant de vous fier à une différence.

Dans le terminal, `modelshot inspect SNAPSHOT` et `modelshot compare BASELINE LATEST` l’affichent, chaque fois avec le nombre de réponses notées.

### Score des questions nouvelles

Le score moyen de questions nouvelles du même type, choisies de nouveau pour chaque exécution. Il montre si un résultat reste vrai pour des questions qui n’étaient pas dans l’instantané précédent.

Les questions nouvelles sont construites de la même façon que les questions répétées, avec d’autres nombres et d’autres mots. Dans un benchmark issu d’un fichier, ce sont d’autres variantes de ses questions. Le score se calcule et s’affiche comme le [Score des questions répétées](#replay-score), même quand des réponses manquent.

Lisez les deux scores ensemble. Si les deux baissent, la baisse ne se limite pas aux questions répétées. Si un seul baisse, la cause peut se trouver dans quelques questions particulières, lisez donc d’abord ces réponses.

Les questions nouvelles de deux exécutions sont normalement différentes, aucune réponse n’a donc de réponse correspondante à laquelle être comparée. Une comparaison travaille plutôt avec des ensembles de questions de même catégorie, de même compétence et de même niveau, et donne plus de poids aux ensembles plus grands. Elle laisse de côté un ensemble qui n’a aucune réponse notée d’un côté, ou qui a été noté par des méthodes différentes. Si des ensembles sont laissés de côté, vous lisez **sur les compétences notées dans les deux exécutions**. S’il n’en reste aucun, un tiret s’affiche avec **Aucune compétence n’est notée dans les deux exécutions**.

À quoi vous attendre :

- Il n’y a pas de test exact pour les questions nouvelles, et la fourchette d’incertitude manque souvent. Elle demande au moins 12 questions notées de chaque côté et deux dans chaque ensemble. **Rapide** n’en a jamais autant, et **Standard** seulement avec un [niveau](#difficulty) fixe. Une [question supplémentaire](#extra-tasks) notée fait disparaître la fourchette dans toutes les tailles, car elle forme un ensemble à elle seule.
- Si les deux instantanés ont par hasard des questions nouvelles en commun, les valeurs décrivent les exécutions et rien de plus.
- Un benchmark aux questions fixes n’a pas de questions nouvelles, ce score est donc absent.

Sans questions supplémentaires, **Rapide** a 6 questions nouvelles, **Standard** en a 25 et **Approfondi** en a 50. Voir [Taille du benchmark](#benchmark-size).

Dans le terminal, il se trouve sous le score des questions répétées. `modelshot compare BASELINE LATEST --fresh` montre aussi les nouvelles réponses.

### Réponses notées

Combien des réponses prévues ont une note. Les réponses sans note sont exclues du score et ne comptent jamais comme fausses. Un score élevé qui repose sur peu de réponses notées peut donc vous induire en erreur.

Le texte à côté de chaque score se lit ainsi :

| Texte | Signification |
| --- | --- |
| **25/25 notées** | Toutes les réponses prévues ont une note. |
| **25/25 notées, 1 erreur de forme** | L’une d’elles a un contenu juste, mais ne respecte pas le format. |
| **4/6 notées** en grands caractères | Deux sur six n’ont pas de note. Le score des quatre autres se trouve en dessous. |
| **6/6 notées dans chaque exécution** | Dans une comparaison : les deux exécutions sont complètes. |
| **6/6 notées avant, 4/6 après** | Dans une comparaison : il manque deux notes dans le dernier instantané. |

Les nombres comptent des réponses. Une question avec trois essais compte trois fois. Un signe d’avertissement et un texte orange signifient qu’il manque au moins une note, et l’instantané porte l’étiquette **Partiel**.

Un exemple : 12 réponses étaient prévues, 8 sont justes et 4 ne sont jamais arrivées. Le score sur les réponses notées est de 100 %. Avec les 12 réponses, il aurait pu être de n’importe quelle valeur entre 67 % et 100 %.

Une réponse n’a pas de note pour l’une de ces trois raisons :

- Elle n’est pas arrivée, ou pas en entier. Voir [État des réponses](#response-statuses).
- C’est une réponse rédigée que personne n’a encore jugée. Voir [Évaluer une réponse](#review-an-answer).
- C’est un programme qui n’a pas été exécuté, ou qui a duré trop longtemps. Voir [Exécution de code](#code-execution).

Les questions dont la réponse manque ne sont pas reposées plus tard. Réglez la cause et prenez un nouvel instantané. Les instantanés partiels sont exclus de l’[historique des scores](#score-history).

Dans le terminal, chaque score se trouve à côté du nombre de réponses notées et prévues. `modelshot inspect SNAPSHOT --only ungraded --list` nomme les réponses sans note.

### Degré de certitude d’une comparaison

Montre à quelle fréquence le hasard seul répartirait les questions répétées de façon aussi inégale entre pertes et gains. Même un très petit nombre ne prouve pas que le modèle a changé.

Les réponses varient par hasard, même quand rien n’a changé. **À quel point est-ce sûr ?** se trouve à côté des scores d’une comparaison et ne porte que sur les questions répétées.

Le test exact fonctionne comme un tirage à pile ou face, et son résultat s’appelle p ou valeur p. Il prend chaque réponse passée de tous les points à moins, ou l’inverse, et lance pour chacune une pièce équilibrée : perte ou gain. À quelle fréquence la répartition est-elle au moins aussi inégale, dans un sens ou dans l’autre ? Pour neuf pertes et aucun gain, vous lisez **0,39 % des cas (p = 0,0039).** Pour deux pertes et aucun gain, c’est 50 %. Le point sur l’échelle est p.

| Verdict | Signification |
| --- | --- |
| **Peu probable si rien n’a changé** | p est de 5 % ou moins, à gauche de la ligne en tirets **Seuil de 5 %**. |
| **Non concluant** | Le hasard seul produit cela trop souvent pour qu’on puisse l’exclure. |
| **Rien à comparer** | Aucune réponse n’est passée de tous les points à moins, ni l’inverse. |
| **Pas de test exact** | Les questions ont été posées plusieurs fois chacune, ou aucune n’a été notée de la même façon dans les deux exécutions. |

Les plus petites répartitions qui passent sont 6 contre 0, 8 contre 1 et 10 contre 2. Avec six questions répétées, il faudrait que les six changent dans le même sens. Prenez **Standard** ou **Approfondi** si des changements plus petits comptent pour vous.

L’**Intervalle exploratoire à 95 %** montre à quel point l’écart moyen dépend des questions posées. Modelshot tire au hasard le même nombre de questions 4 000 fois, certaines sortent donc deux fois et d’autres pas du tout. L’intervalle contient les 95 % du milieu des écarts trouvés. S’il est entièrement au-dessous de zéro, presque tous les tirages montrent une baisse. S’il comprend zéro, le sens reste incertain. **Pas d’intervalle à 95 %** en donne la raison : moins de 12 questions comparées, ou des écarts qui ne varient guère.

Après **Peu probable si rien n’a changé**, vous pouvez dire que le hasard seul donnerait rarement cette répartition. Vous ne pouvez pas en conclure :

- Que le modèle a été changé. Les paramètres, un service surchargé ou le trajet d’une requête peuvent aussi faire changer des réponses.
- Que p est la probabilité que rien n’ait changé.
- Que le changement est important, ou qu’il va durer.

**Non concluant** ne signifie pas que rien n’a changé. Le benchmark est peut-être trop petit pour le montrer.

Des questions d’un même type peuvent échouer ensemble, le résultat peut donc paraître plus certain qu’il ne l’est. Et si vous comparez souvent, jusqu’à une comparaison sur 20 passe la ligne alors que rien n’a changé.

Le test ignore les passages d’un score partiel à un autre, par exemple de 75 % à 50 %. L’intervalle en tient compte, les deux peuvent donc se contredire.

Dans le terminal, `modelshot compare BASELINE LATEST` affiche le même verdict avec p et les nombres sur lesquels il repose.

### Carte des réponses

Chaque réponse sous la forme d’un petit signe, regroupée par catégorie. Un coup d’œil montre où des réponses ont perdu des points ou changé, et choisir un signe ouvre la réponse correspondante.

La carte s’appelle **Toutes les réponses**. Chaque ligne est une catégorie, et chaque colonne est **Répétées** ou **Nouvelles**. Le score se trouve devant les signes, dans une comparaison le précédent et le nouveau. Un signe plein y marque une différence avec la référence.

| Signe | Aspect | Signification |
| --- | --- | --- |
| **Score plus bas** | Plein rouge, flèche vers le bas | Moins de points que dans la référence. |
| **Score plus haut** | Plein vert, flèche vers le haut | Plus de points que dans la référence. |
| **A perdu sa note** | Plein orange, tiret | Notée dans la référence, non notée maintenant. |
| **Nouvellement notée** | Plein gris, plus | Non notée dans la référence, notée maintenant. |
| **Tous les points** | Vert pâle, coche | Aucun point perdu. |
| **Points perdus** | Rouge pâle, croix | Au moins un point perdu. |
| **Erreur de forme** | Contour rouge, lignes de texte | Contenu juste, format non respecté. Elle perd tout de même des points. |
| **Non notée** | Contour orange en tirets, tiret | Pas de score. Elle ne compte pas comme fausse. |
| **Score inchangé** | Gris, signe égal | Se trouve à côté d’un score, jamais dans la carte. |

Avec beaucoup de réponses, les signes rapetissent et perdent leurs icônes. Un triangle vers le bas marque alors un score plus bas, un triangle vers le haut un score plus haut, un cercle plein une note perdue et un anneau une réponse nouvellement notée. Un carré pâle a tous les points, et un carré pâle avec un contour a perdu des points. Un contour avec une ligne à l’intérieur est une erreur de forme, et un contour en tirets une réponse non notée.

La ligne au-dessus de la carte explique les signes présents et les compte, par exemple **2 avec un score plus bas** ou **2 notes perdues**. Une erreur de forme s’y appelle **contenu juste, format non respecté**.

Placez le pointeur sur un signe pour lire l’ID de la question, la compétence et le score. Choisissez-le pour lire la réponse. Avec le clavier, appuyez sur Tab jusqu’à ce qu’un signe de la carte soit entouré, déplacez-vous avec les flèches et appuyez sur Entrée.

Dans une comparaison :

- Une réponse à une question répétée dont le score n’a pas changé a un signe pâle ou en contour, qui montre ce score. Elle compte tout de même parmi celles qui ont changé si la méthode de notation est différente.
- La colonne des questions nouvelles ne montre que la **dernière exécution**. Un signe de cette colonne s’ouvre sous **Cet instantané**, car il n’a pas de réponse précédente.
- La carte compte des réponses, alors que la première ligne de la page compte des questions. Les nombres diffèrent quand des questions ont plusieurs essais, ou quand une réponse a été notée par une autre méthode qu’avant.

Dans le terminal, `modelshot inspect SNAPSHOT --list` affiche une ligne par réponse.

### Avant de conclure

Les réserves qui s’appliquent à cette comparaison. Lisez-les avant de dire qu’un modèle est devenu meilleur ou moins bon, car un score plus bas peut avoir de nombreuses causes.

La liste se trouve à côté de la carte des réponses, ou en dessous dans une fenêtre étroite. Elle nomme ce que Modelshot a trouvé dans ces deux fichiers, comme des données simulées, des réponses exclues ou des questions nouvelles présentes dans les deux exécutions. [Limites d’une comparaison](#limits-of-a-comparison) explique chaque ligne.

Une réserve est toujours là : **Une seule comparaison ne suffit pas à établir un changement durable d’un modèle. Retestez encore pour voir s’il se confirme.**

Si des paramètres diffèrent, une ligne comme **2 paramètres diffèrent entre les deux exécutions.** suit. **Voir le détail** ouvre l’onglet **Analyse**, où ils figurent sous **Paramètres différents**.

Un bon ordre pour examiner une baisse :

1. Regardez les [réponses notées](#graded-coverage). Des réponses manquantes peuvent faire bouger un score.
2. Regardez les paramètres différents. Une limite de sortie plus basse peut couper des réponses.
3. Lisez les réponses qui ont changé. Un contenu juste sous une nouvelle forme n’est pas la même chose qu’une réponse fausse.
4. Lisez le [degré de certitude](#how-sure-a-comparison-is) de la différence.
5. Voyez si le score [Nouvelles](#fresh-score) a évolué de la même façon.
6. Retestez à un autre moment.

Dites ensuite ce que vous avez vu, pas pourquoi c’est arrivé. « Neuf questions répétées sur 25 ont un score plus bas à cette date avec ces paramètres », voilà ce que montrent les fichiers. « Le modèle a été dégradé », non.

Dans le terminal, `modelshot compare BASELINE LATEST` affiche les mêmes avertissements.

### Réponses

La liste des réponses à gauche, avec celle que vous lisez à droite. Des filtres et une recherche raccourcissent la liste, et les flèches du clavier vous mènent d’une réponse à l’autre.

Les filtres se trouvent sous le champ de recherche, chacun avec son nombre de réponses :

| Filtre | Montre |
| --- | --- |
| **Ont changé** | Seulement dans une comparaison : un autre score, une note gagnée ou perdue, ou une autre méthode de notation. |
| **Points perdus** | Les réponses qui ont perdu au moins un point. |
| **Non notées** | Les réponses sans score. |
| **Toutes** | Toutes les réponses. |

**Points perdus** et **Non notées** n’apparaissent que s’il y a de telles réponses. La liste s’ouvre avec le premier filtre de ce tableau qui en contient. Un autre choix reste en place jusqu’à ce que vous ouvriez un autre instantané.

Une comparaison ne montre que les réponses aux questions répétées, car les questions nouvelles diffèrent d’une exécution à l’autre. Pour lire les réponses aux questions nouvelles, choisissez **Cet instantané**.

**Rechercher une réponse** porte sur les ID des questions, les catégories et les compétences, pas sur le texte d’une réponse. Dans votre propre benchmark, la recherche trouve aussi les premiers mots d’une question, qui lui servent de nom dans la liste. Ce que vous avez saisi reste jusqu’à ce que vous l’effaciez, ouvriez un autre instantané ou choisissiez une réponse dans **Synthèse**. Si une réponse que vous attendez n’est pas dans la liste, regardez d’abord ce champ. Quand rien ne correspond, vous lisez **Aucune réponse trouvée** et pouvez choisir **Effacer la recherche**.

Chaque ligne montre le signe, la compétence, le score ou **Pas de note**, et l’ID de la question. L’ID est suivi de l’essai, comme **essai 2**, si les questions ont été posées plusieurs fois. Une petite mention indique ce qui est particulier : l’ancien score, comme **avant : 100,0 %**, **N’est plus notée**, **Nouvellement notée**, **Notée autrement**, **Erreur de forme**, **À juger**, **Non notée** ou un [état de réponse](#response-statuses). **À juger** marque une réponse rédigée qui attend votre [évaluation](#review-an-answer).

Pour parcourir la liste :

- Appuyez sur la flèche bas ou sur J pour la réponse suivante, et sur la flèche haut ou sur K pour la précédente. Pendant que vous tapez dans le champ de recherche, seules les flèches ont cet effet.
- Ou utilisez les deux boutons fléchés au-dessus du détail, **Réponse suivante** et **Réponse précédente**. **3 sur 12** à côté est votre position dans la liste.

Faites glisser la ligne entre la liste et le détail pour donner plus de place à l’un des deux. Modelshot retient la largeur. Un double clic sur la ligne rétablit la largeur d’origine. Avec le clavier, appuyez sur Tab jusqu’à ce que la ligne soit marquée, puis sur la flèche gauche ou droite.

Dans le terminal, `modelshot inspect SNAPSHOT --list` en donne la liste, avec `--only below` ou `--only ungraded` pour une partie. `modelshot compare BASELINE LATEST --only changed` montre celles qui ont changé.

### Détail d’une réponse

La question, la réponse attendue, ce que le modèle a écrit et la raison de chaque point perdu. Lisez ces textes avant de vous fier à un score, car ils montrent de quoi il est fait.

Les premières lignes nomment la compétence, la catégorie, l’ID de la question et, s’il y en a plusieurs, l’essai. En dessous :

- **Question** est le texte qui a été envoyé au modèle.
- **Réponse attendue** est la bonne réponse connue. Le modèle ne l’a jamais reçue. Un texte gris en dessous l’explique.
- **Réponse du modèle** est ce qui a été renvoyé, exactement tel que cela a été enregistré. Les signes que le modèle a utilisés pour du texte en gras, des titres ou du code sont affichés tels quels et ne sont pas transformés en mise en page. Une longue ligne continue sur la suivante si la fenêtre est trop étroite. **Texte vide** signifie qu’il n’y avait aucun caractère.
- **Pourquoi ce score** montre chaque règle avec ses points, comme **1/1 Texte exact**. Pour un point perdu, vous voyez aussi ce qui était attendu et ce qui a été trouvé.

Vous pouvez sélectionner n’importe quelle partie de ces textes, et un bouton sur chacun le copie en entier. Un texte de plus de 24 lignes ou d’environ 3 200 lettres est raccourci jusqu’à ce que vous choisissiez **Afficher les 40 lignes** ou **Afficher tout le texte**. **Afficher moins** le replie.

À côté de **Pourquoi ce score** se trouve l’origine de la note : **Vérification automatique**, **Évaluation humaine** ou **Juge IA**. Voir [Comment les réponses sont notées](#how-answers-are-graded).

Dans une comparaison, **Avant** et **Après** se trouvent côte à côte avec leurs scores, ou l’un sous l’autre s’il y a peu de place. Les lignes qui diffèrent sont teintées et ont une barre à gauche, et les mots qui diffèrent sont teintés plus fortement. Cette teinte n’a pas d’effet sur le score. Si rien ne diffère, vous lisez **Les deux réponses sont identiques, caractère par caractère.** Un changement invisible a sa propre ligne : **Les mots sont identiques. Seuls des sauts de ligne diffèrent, par exemple à la fin.**

Si rien n’a été renvoyé, vous lisez **Pas de réponse** et l’[état](#response-statuses). Une réponse tronquée ou non confirmée est affichée, mais **Pas de score** indique qu’elle est laissée de côté. Pour une réponse complète, **Pas de score** donne l’une de ces raisons :

| Message | Signification |
| --- | --- |
| **En attente du jugement d’une personne ou d’une IA, selon la grille d’évaluation.** | Une réponse rédigée a besoin d’une [évaluation](#review-an-answer). |
| **L’exécution de code n’était pas autorisée pour cet instantané, ce programme a donc été enregistré sans être exécuté.** | La case d’[exécution de code](#code-execution) n’était pas cochée. |
| **Aucun bac à sable sûr n’était disponible, ce programme n’a donc pas été exécuté. Les diagnostics indiquent ce qu’il lui faut.** | L’endroit protégé pour les programmes, qui a besoin de Docker, n’était pas prêt. Voir [Exécution de code](#code-execution). |
| **Délai du bac à sable dépassé. Pas de score d’exactitude.** | Le programme a pris trop de temps. |

Certaines parties sont repliées. Choisissez une ligne pour l’ouvrir :

- **28 autres critères avec des points perdus** et **3 critères avec tous les points** raccourcissent une longue liste de règles.
- **Métadonnées de la réponse** contient l’état, le nom du modèle, la version et le numéro de requête qui ont été renvoyés, le temps en millisecondes, les tokens, les tentatives précédentes qui ont échoué et tout coût communiqué. Les tokens sont les morceaux de texte que comptent les fournisseurs. **inconnu** signifie que le fournisseur ne l’a pas dit.
- **Tests et diagnostics** contient les cas de test d’un programme. Au-dessus se trouve le cas le plus simple qui a échoué, sous le nom **Plus petit échec observé, compté dans le score** ou **Plus petit échec observé, diagnostic**. Les cas de diagnostic sont des tests en plus qui ne changent jamais le score.
- **Original et historique des évaluations** contient toutes les notes précédentes.
- **Réponses inutilisables du juge (note inchangée)** contient les réponses d’un [juge IA](#ai-judge) qui n’ont pas pu être utilisées.

Sous **Cet instantané**, une réponse complète a le bouton **Évaluer la réponse**, ou **Juger cette réponse** si elle attend une note. Voir [Évaluer une réponse](#review-an-answer).

Dans le terminal, `modelshot inspect SNAPSHOT --task ID` montre ce détail. `--text` affiche la question et les réponses telles qu’elles ont été écrites, et `--field answer` un seul de ces textes.

### État des réponses

Indique ce qui est arrivé à une requête, et pourquoi une réponse peut ne pas avoir de note. Une requête qui a échoué ne compte jamais comme une réponse fausse.

| État | Ce qui s’est passé | Ce que vous pouvez faire |
| --- | --- | --- |
| **Complète** | La réponse est arrivée en entier. | Rien. Si elle n’a pas de note, voir [Détail d’une réponse](#evidence-for-one-answer). |
| **Manquante** | La feuille de réponses n’avait pas de réponse ici. | Remplissez-la et importez-la de nouveau. Voir [Import manuel](#manual-import). |
| **Délai dépassé** | La réponse a pris trop de temps. | Augmentez [Délai d’attente](#timeout). |
| **Limite du fournisseur** | Vous avez envoyé des requêtes plus souvent que le fournisseur ne le permet. | Attendez, ou augmentez [Réessais](#retries). |
| **Erreur réseau** | La requête a échoué en chemin. | Vérifiez le réseau ou votre serveur local. |
| **Erreur du fournisseur** | Le fournisseur a renvoyé une erreur. | Lisez son code, comme `HTTP 500`, dans **Métadonnées de la réponse**. |
| **Refus de répondre** | Le fournisseur a signalé un refus ou un filtre. | Lisez le texte, s’il y en a un. |
| **Tronquée** | La réponse a été coupée à la limite de sortie, ou à la taille que le modèle peut traiter. | Augmentez [Limite de sortie](#output-token-cap). |
| **Limite atteinte** | Non envoyée. L’exécution a atteint une limite que vous avez fixée. | Augmentez [Limite de requêtes](#max-requests) ou la [limite en USD](#stop-after-reported-usd). |
| **Annulée** | L’exécution a été arrêtée avant cette question. | Laissez la prochaine exécution aller jusqu’au bout. |
| **Interrompue** | L’exécution a pris fin avant l’enregistrement de la réponse. | Relancez l’exécution. |
| **Non envoyée** | Modelshot a abandonné après des échecs précédents. | Cherchez la cause dans les réponses précédentes qui ont échoué. |
| **Supprimée** | La réponse contenait votre clé API et n’a pas été conservée. | Vérifiez le serveur et le prompt système. Pensez à créer une nouvelle clé. |
| **Non confirmée** | Un serveur local n’a pas indiqué que la réponse était complète. | Lisez le texte. Il est conservé, mais pas noté. |
| **Réponse non valide** | La réponse ne contenait aucun texte utilisable ou dépassait 32 Kio, soit environ 32 000 lettres. Ou un fournisseur dans le cloud l’a terminée d’une façon que Modelshot ne connaît pas. | Lisez le texte, s’il y en a un. Vérifiez l’[adresse](#server-address) d’un serveur local. |

Une limite en USD arrête aussi l’exécution après une requête dont le coût n’a pas été communiqué, ou a été facturé à un compte lié. Une limite plus élevée n’y change alors rien.

Le détail d’une réponse, **Métadonnées de la réponse** et [Données du fichier](#record) utilisent un nom plus long pour quatre d’entre eux : **Non envoyée, limite de requêtes ou seuil de dépenses atteint**, **Non envoyée après des échecs précédents**, **Réponse bloquée et supprimée, car elle répétait une clé** et **Motif de fin inconnu (réponse complète non confirmée)**.

Modelshot abandonne après une clé refusée, une réponse supprimée ou trois échecs identiques d’affilée. Seuls **Délai dépassé**, **Limite du fournisseur**, **Erreur réseau** et **Erreur du fournisseur** comptent comme de tels échecs. Après **Réponse non valide**, **Tronquée** ou **Refus de répondre**, il continue avec la question suivante. Il abandonne aussi quand le fournisseur demande une attente de plus de 30 secondes, ou plus longue que votre délai d’attente. Les questions restantes ont alors l’état **Non envoyée**, même quand la cause était une limite de débit.

> Une requête qui a échoué a peut-être tout de même été facturée. Cela vaut surtout pour **Délai dépassé** et **Interrompue**.

Un état dans un fichier enregistré ne peut pas être changé. Réglez la cause, puis retestez ou prenez un nouvel instantané. [Des requêtes échouent](#requests-fail) examine les causes en détail.

Dans le terminal, `modelshot inspect SNAPSHOT --only ungraded` montre l’état de chaque réponse sans note et la raison donnée par le fournisseur.

### Comment les réponses sont notées

Des règles fixes vérifient la plupart des réponses, la même réponse obtient donc toujours le même score. Seules les réponses rédigées ont besoin d’une personne ou d’un autre modèle pour les juger.

Chaque question a l’une de ces règles :

| Règle | Points | Ce qui les donne |
| --- | --- | --- |
| **Texte exact** | 1 | Les mêmes caractères que la réponse attendue. Un espace ou un mot de trop fait perdre le point. |
| **Champs JSON** | 1 pour la forme, 1 par champ | Exactement les champs demandés, chacun avec la bonne valeur. |
| **Réponse courte** | 1 | Le texte après « The answer is: » est juste. Sans ces mots, la première ligne doit être la réponse. Les majuscules et certaines mises en forme ne comptent pas. |
| **Jugée par une personne** | 1 par critère | Une personne ou un juge dit qu’il est rempli. |
| **Programme Rust** | 31 | Le programme fonctionne, et chacun des 30 cas de test est juste. |

JSON est une façon stricte d’écrire des valeurs nommées, comme `{"total": 7}`. L’[Exemple public](#public-example) et certains benchmarks de la marketplace utilisent **Réponse courte**, et [vos propres questions](#how-to-check-the-reply) le peuvent aussi. Rust est un langage de programmation. Un programme qui ne peut pas être compilé, ou qui s’arrête sur une erreur, n’obtient rien. Un programme qui n’a pas été exécuté n’a pas de note.

**Pas de score** à la place des points signifie qu’il n’y avait rien à noter, ou que personne ne l’a encore jugé. Une telle réponse est exclue de la moyenne. Voir [Réponses notées](#graded-coverage).

Dans le benchmark intégré, les questions sur JSON et sur le règlement fictif utilisent **Champs JSON**, et les autres utilisent **Texte exact**. Les [questions supplémentaires](#extra-tasks) ajoutent un correctif de code avec des champs JSON, une réponse rédigée et un programme Rust. Le score d’une réponse est le nombre de ses points divisé par le nombre de points possibles.

Une réponse peut avoir un contenu juste et perdre tout de même des points à cause de sa forme, par exemple un nombre correct entre des signes de code. Ces points restent perdus, car la question demandait cette forme. Pour **Texte exact** et **Champs JSON**, une ligne sous **Pourquoi ce score** distingue les deux, comme **Contenu juste · Format non respecté**, et donne la raison :

- **juste** ou **différent** après **Contenu** indique si le fond était bon.
- Après **Format**, vous lisez si la forme était respectée ou non.
- **non vérifié** signifie que cette vérification n’a pas pu trancher.

Modelshot marque une réponse comme **Erreur de forme** quand il peut établir que le contenu est juste. Il ne reconnaît que les cas simples. Si le modèle a entouré une réponse juste de phrases, la ligne peut indiquer **non vérifié**, et vous seul pouvez le voir.

Une [évaluation](#review-an-answer) remplace la note automatique. L’original reste dans le fichier.

Dans le terminal, `modelshot inspect SNAPSHOT --task ID` montre chaque règle et ses points.

### Évaluer une réponse

Jugez vous-même une réponse et indiquez pourquoi. C’est utile pour les réponses rédigées, qui n’ont pas de score automatique, ou quand vous n’êtes pas d’accord avec une note automatique.

1. Ouvrez l’instantané, choisissez **Cet instantané**, puis **Réponses**, et prenez la réponse.
2. Choisissez **Juger cette réponse** si elle attend une note, ou **Évaluer la réponse** si elle en a déjà une. Seules les réponses à l’état **Complète** ont ce bouton. Dans une fenêtre large, le formulaire montre à côté la réponse du modèle, la question et la réponse attendue.
3. Saisissez votre nom ou vos initiales sous **Évaluation faite par**.
4. Pour chaque critère, choisissez **Non rempli** ou **Rempli**. Rien n’est sélectionné au départ.
5. Écrivez votre raison dans le champ en dessous, par exemple la phrase qui a été décisive. Elle est obligatoire, le champ indique donc **Pourquoi ? Obligatoire**.
6. Choisissez **Enregistrer l’évaluation**.

Une question à réponse rédigée a ses propres critères, qui valent un point chacun. Toute autre question n’en a qu’un : **La réponse fait-elle tout ce que la question demande, format compris ?** Votre verdict donne alors tous les points ou aucun.

L’enregistrement crée un nouvel instantané et l’ouvre. Vous lisez **Évaluation enregistrée dans un nouvel instantané. Le précédent reste tel quel.** La note d’origine reste avec la réponse, sous **Original et historique des évaluations**. La liste garde son filtre et sa recherche. Sous **Non notées**, elle passe à la réponse suivante qui attend, vous pouvez donc juger les réponses l’une après l’autre. Chaque évaluation crée un instantané de plus, et le plus récent contient toutes vos évaluations.

Ce que vous avez écrit n’est pas perdu par accident. Échap ne ferme le formulaire que tant qu’il est vide. Ensuite, il reste ouvert et indique **Enregistrez cette évaluation, ou choisissez « Annuler » pour la supprimer.** **Annuler** le ferme et supprime ce que vous avez écrit. Si vous fermez Modelshot, il demande d’abord confirmation.

> Votre nom et vos raisons sont enregistrés dans l’instantané et apparaissent dans les rapports complets.

S’il manque quelque chose, un message le nomme : **Indiquez qui a fait l’évaluation (256 octets au maximum).**, **Indiquez si la réponse remplit le critère 1.** ou **Justifiez votre choix pour le critère 1 (2 048 octets au maximum).** Un octet correspond à peu près à une lettre.

Une comparaison n’apparie que des réponses notées par la même méthode. Si vous évaluez une réponse dans un instantané, évaluez la même réponse dans l’autre. Les instantanés qui contiennent une évaluation sont exclus de l’[historique des scores](#score-history).

Dans le terminal, `modelshot review SNAPSHOT` donne la liste des réponses qui vous attendent, et `modelshot review SNAPSHOT --task ID` en montre une et la façon de la noter.

### Données du fichier

Les faits essentiels d’un instantané : qui a répondu, quand, combien de questions ont été posées et ce que l’on sait du coût. C’est la première partie de l’onglet Détails.

| Ligne | Signification |
| --- | --- |
| **Fournisseur** | Le service ou le programme qui a été interrogé. |
| **Pris le** | Quand l’instantané a été pris, en UTC. Après une évaluation ou une nouvelle notation, c’est l’heure de cette étape. |
| **Réponses** | Combien de réponses ont chaque [état](#response-statuses). |
| **Plan** | Les questions par groupe et par niveau, et les réponses prévues. |
| **Dépenses** | Le coût, dans la mesure où il a été communiqué. |
| **Facturation** | Ce que ce fournisseur communique et ne communique pas. |
| **Type** | Comment l’instantané a été créé. |
| **Intégrité** | Si le contenu correspond à sa somme de contrôle. |
| **Fichier** | Où se trouve le fichier. |

**Plan** compte les questions de chaque groupe. Dans **6 répétées (2/2/2)**, les trois nombres sont les questions des niveaux 1, 2 et 3. **aucune question nouvelle · benchmark fixe** signifie que le benchmark n’a pas de questions nouvelles.

**Dépenses** indique **Dépenses exactes indisponibles** si rien n’a été communiqué. Seul OpenRouter communique ce qu’a coûté une requête, par exemple **Coût communiqué par OpenRouter pour 2 réponses : 0,0024 USD**. Le montant peut être une somme partielle. **total indisponible** signifie que certains essais n’avaient pas de coût communiqué, ou qu’un compte lié peut facturer séparément. Pour une exécution simulée, vous lisez **Aucune. Les réponses simulées ne sont jamais facturées.**

**Type** est l’un de ceux-ci :

- **Référence** : un premier instantané. Ce n’est pas forcément celui que vous avez épinglé.
- **Nouveau test** : un instantané précédent a été répété.
- **Évaluation** : une réponse a été jugée par une personne ou par un modèle.
- **Nouvelle notation** : les réponses enregistrées ont été renotées.
- **Échec du jugement** : un juge IA n’a pas donné de verdict utilisable.
- **Récupération** : enregistré à partir d’une exécution interrompue.
- **Démonstration** : écrit par la première version de Modelshot.

**SHA-256 vérifié** signifie que le contenu correspond à la somme de contrôle enregistrée avec lui, le fichier n’a donc pas été endommagé ou modifié par accident. Cela ne prouve pas qui a écrit le fichier, ni que les réponses sont réelles. Une personne qui modifie un fichier exprès peut calculer une nouvelle somme de contrôle.

L’onglet **Synthèse** montre une forme courte de ces données sous **Cette exécution**, avec le nom du **Benchmark** et le nombre de **Questions**. Sous la liste, **Renoter hors ligne** vérifie de nouveau les scores. Voir [Renoter hors ligne](#regrade-offline).

Dans le terminal, `modelshot inspect SNAPSHOT` commence par ces faits. `modelshot verify SNAPSHOT` vérifie le contenu et les notes automatiques.

### Renoter hors ligne

Note de nouveau les réponses enregistrées sur cet ordinateur et compare le résultat aux scores enregistrés. Rien n’est envoyé et cela ne coûte rien.

Le bouton se trouve dans **Détails**, sous [Données du fichier](#record). Attendez-vous à ce message : **La nouvelle notation hors ligne a confirmé tous les scores enregistrés. Il n’y a aucun changement à enregistrer.** Il signifie que chaque score automatique découle de la réponse enregistrée et des règles.

Un nouvel instantané n’est enregistré que si un score change. Cela ne devrait pas arriver, car Modelshot fait la même vérification chaque fois qu’il ouvre un fichier et refuse un fichier qui contient d’autres scores.

Renoter ne fait pas ceci :

- interroger de nouveau le modèle
- exécuter de nouveau un programme enregistré. C’est la sortie enregistrée qui est utilisée.
- modifier une [évaluation](#review-an-answer) ou interroger un [juge IA](#ai-judge)

Pour obtenir une note pour une réponse qui n’en a pas, voir [État des réponses](#response-statuses) et [Évaluer une réponse](#review-an-answer). Renoter ne peut pas la fournir.

La commande `modelshot regrade` fait la même chose, mais écrit toujours un nouveau fichier. Voir [Commandes de notation et d’évaluation](#grading-and-review-commands).

Dans le terminal, utilisez `modelshot regrade SNAPSHOT`.

### Juge IA

Un second modèle qui note les réponses rédigées. L’application montre ses verdicts et leur coût, mais seule une commande que l’on tape peut faire appel à un juge.

La section n’apparaît dans **Détails** que si un juge a été utilisé. Elle a ces lignes :

- **Juge** est le fournisseur du juge. Le nom du modèle se trouve avec la réponse, sous **Original et historique des évaluations**.
- **Réponses** compte ses réponses, et combien sont arrivées **sans verdict utilisable**.
- **Dépenses** est le coût communiqué, sous la forme **Coût communiqué** suivie du montant. **(partiel)** signifie qu’une partie est inconnue. **Dépenses exactes du juge indisponibles** signifie que rien n’a été communiqué.
- **Facturation** indique ce que ce fournisseur communique et ne communique pas.

Cet argent est distinct des dépenses du modèle que vous testez. Un instantané jugé contient aussi les coûts de juge précédents de celui dont il est issu, n’additionnez donc pas les montants des deux.

La commande fait juger une réponse rédigée à la fois :

```sh
modelshot judge FILE --task replay-007 \
    --provider ollama --model NAME
```

`FILE` est l’instantané, et `replay-007` est l’ID de la question dans la liste [Réponses](#answers). Le juge reçoit la question, la réponse attendue, les critères et la réponse. Un fournisseur dans le cloud exige aussi `--allow-remote`. Le résultat est un nouvel instantané. Voir [Commandes de notation et d’évaluation](#grading-and-review-commands).

> Un juge chez un fournisseur dans le cloud reçoit votre question et sa réponse attendue, et le fournisseur peut vous facturer chaque requête.

Le verdict est l’opinion d’un autre modèle. Il peut être faux, et des mots de la réponse peuvent l’induire en erreur. Lisez vous-même quelques-unes de ses raisons. Elles se trouvent sous **Pourquoi ce score**, avec la mention **Juge IA**.

Si la réponse du juge ne peut pas être utilisée, l’ancienne note reste et la commande se termine par une erreur. Cette réponse est tout de même enregistrée avec la réponse du modèle, sous **Réponses inutilisables du juge (note inchangée)**.

Dans le terminal, `modelshot judge SNAPSHOT --task ID --provider PROVIDER --model MODEL` interroge un modèle. Seul le terminal peut le faire.

### Scores par compétence

Le score de chaque type de question dans un instantané. Il montre si les points perdus se concentrent dans une compétence ou se répartissent sur toutes.

Il fait partie de l’onglet **Détails**. Une comparaison montre à sa place [Écarts par catégorie](#changes-by-task-group).

| Colonne | Signification |
| --- | --- |
| **Compétence** | La catégorie et la compétence, comme Raisonnement / Contraintes d’ordre. |
| **Groupe** | **Répétées** ou **Nouvelles**. |
| **Score** | La moyenne des questions notées. Un tiret signifie qu’il n’y en a pas. |
| **Notées** | Les réponses notées et prévues. En orange s’il en manque. |
| **Étendue par question** | Seulement avec plusieurs essais : de combien diffèrent les scores d’une même question. |

Après ce nombre, vous pouvez lire **1 erreur de forme** : contenu juste, format non respecté.

Pour l’étendue, Modelshot prend le score le plus haut moins le score le plus bas de chaque question et fait la moyenne de ces différences. À 0,0 %, chaque question posée plusieurs fois a obtenu le même score à chaque essai. Une étendue élevée signifie qu’une réponse isolée de ce modèle ne dit pas grand-chose. Un tiret signifie qu’aucune question n’a deux réponses notées.

Avec **Rapide**, chaque ligne ne contient qu’une seule question. Un score bas ou complet y représente une réponse, pas une compétence. La note **Des scores extrêmes peuvent limiter la sensibilité.** sous le tableau signifie qu’un score de 100 % ne peut montrer aucune amélioration, et qu’un score de 0 % ne peut montrer aucune baisse.

Deux notes peuvent apparaître sous une compétence qui a au moins 12 questions dans un même groupe, toutes notées :

- **Plafond possible · tout parfait** : les questions sont peut-être trop faciles pour montrer une amélioration.
- **Plancher possible · tout à zéro** : les questions sont peut-être trop difficiles pour montrer une baisse.

Le benchmark intégré a moins de questions par compétence, vous ne rencontrez donc ces notes qu’avec un benchmark issu d’un fichier. Des questions plus difficiles ou plus faciles dans ce fichier peuvent alors en montrer davantage. Les exécutions simulées ne les affichent jamais.

Dans le terminal, `modelshot inspect SNAPSHOT --skills` affiche ce tableau.

### Modèle et paramètres

Ce que vous avez demandé, ce qui a répondu selon le fournisseur, et les paramètres envoyés avec chaque requête. Regardez ici quand deux exécutions diffèrent et que vous voulez savoir pourquoi.

Cette partie de l’onglet **Détails** a deux groupes.

**Ce qui a été demandé** est ce que vous avez choisi :

| Ligne | Signification |
| --- | --- |
| **Modèle** | L’[identifiant du modèle](#model-identifier) que vous avez saisi. |
| **Élément testé** | Ce qui a été testé : **API**, **Modèle local**, **Simulation**, **Application grand public**, **Agent** ou **Inconnu**. |
| **Adresse du serveur** | L’[adresse](#server-address) d’un serveur local, si vous en avez fixé une. |
| **Limites** | [Délai d’attente](#timeout), [nouvelles tentatives](#retries) et [limite de requêtes](#max-requests). |
| **Seuil de dépenses** | Le [coût communiqué en USD](#stop-after-reported-usd) après lequel l’exécution s’arrête, si vous l’avez fixé. |
| **Température**, **Top p**, **Effort de raisonnement** | Les paramètres que vous avez choisis. |
| **Limite de sortie**, **Prompt système** | La réponse la plus longue que vous avez autorisée, et votre texte avant chaque question. |
| **Outils** | Si le modèle pouvait utiliser d’autres programmes. Modelshot lui-même ne le permet jamais. |
| **Non définis** | Les paramètres que vous avez laissés vides, le fournisseur a donc décidé. |
| **Essais**, **Graines** | Combien de fois chaque question a été posée, et les nombres qui ont déterminé les questions. |

Un benchmark issu d’un fichier ajoute **Benchmark** et, si le fichier les contient, **Auteur**, **Licence**, **Source**, **Sélection** et **SHA-256**. Les quatre premiers sont des déclarations de son auteur. **SHA-256** est une somme de contrôle du contenu du fichier, que Modelshot vérifie.

**Ce qui a été renvoyé** est ce que le fournisseur a indiqué et ce que Modelshot a mesuré :

| Ligne | Signification |
| --- | --- |
| **Modèle**, **Version**, **Hôte** | Le modèle qui a répondu, sa version et le service qui l’a fait fonctionner, selon les termes du fournisseur. |
| **Empreinte** | Un code que certains fournisseurs envoient pour leur configuration du moment. |
| **Empreinte locale** | La somme de contrôle d’un fichier de modèle dans Ollama. |
| **Temps de réponse** | Le temps par réponse, en millisecondes. |
| **Réessais utilisés** | Les requêtes qui ont dû être renvoyées. |
| **Tokens d’entrée**, **Tokens de sortie**, **Tokens de raisonnement** | Les morceaux de texte que le fournisseur a comptés, et dans combien de réponses. |
| **Non communiqués** | Tout le reste, que personne n’a indiqué. Cela ne signifie ni zéro ni désactivé. |

Si des réponses venaient de plusieurs versions ou de plusieurs hôtes, leurs lignes se répètent.

Dans **Temps de réponse**, la moitié des réponses a pris au plus la **médiane**, et 95 sur 100 ont pris au plus **p95**. Ce temps comprend les nouvelles tentatives et les pauses entre elles.

Les paramètres ont leurs propres sections : [Température](#temperature), [Top p](#top-p), [Limite de sortie](#output-token-cap), [Effort de raisonnement](#reasoning-effort), [Prompt système](#system-prompt) et [Graine](#seed).

Dans une comparaison, l’onglet **Analyse** nomme les différences sous **Paramètres différents**. Voir [Limites d’une comparaison](#limits-of-a-comparison).

Un fournisseur peut garder le nom d’un modèle et changer ce qui se trouve derrière. Un nom, une version ou une empreinte identiques ne prouvent pas que le même modèle a répondu.

Dans le terminal, `modelshot inspect SNAPSHOT` indique ce qui a été demandé et ce que le fournisseur a communiqué.

### Écarts par catégorie

Les scores avant et après pour chaque catégorie, avec tous les écarts représentés sur une même échelle. Vous voyez ainsi de quels types de questions vient une différence.

C’est la partie principale de l’onglet **Analyse** dans une comparaison. **Répétées, toutes** et **Nouvelles, toutes** portent sur tout le benchmark, et les catégories se trouvent sous chacune.

| Colonne | Signification |
| --- | --- |
| **Avant**, **Après** | Les deux scores. Les petits nombres sont les réponses notées et prévues, en orange s’il en manque. |
| **Écart** | La différence en points de pourcentage. |
| Le graphique | Un point à la valeur de l’écart. Une barre montre l’intervalle à 95 %. Dans une fenêtre très étroite, le graphique est absent. |
| **Test exact** | p pour les questions répétées. Une catégorie a aussi **Holm** en dessous. |

**Avant** et **Après** n’utilisent que ce qui a été noté par la même méthode dans les deux exécutions. Ils peuvent donc différer des scores que chaque instantané montre seul. Un tiret signifie qu’aucune question de cet ensemble n’a été notée de la même façon dans les deux.

Un point est rouge pour une baisse, vert pour une hausse et gris si rien n’a changé. Un point creux n’a pas d’intervalle. Les raisons habituelles sont trop peu de questions, des réponses qui ne diffèrent guère, ou des questions nouvelles présentes dans les deux exécutions. Placez le pointeur sur une ligne pour lire la raison.

Le test exact et l’intervalle sont expliqués dans [Degré de certitude d’une comparaison](#how-sure-a-comparison-is). En statistique, ce test s’appelle test exact de McNemar. Il compte les réponses passées de tous les points à moins, ou l’inverse. Un tiret signifie qu’il n’y a pas de test. C’est le cas pour toutes les questions nouvelles, et pour les questions posées plusieurs fois.

Avec plusieurs catégories, l’une d’elles peut passer la ligne des 5 % par hasard. **Holm** est p après une correction de cet effet, qui porte le nom de son auteur. Il n’est jamais plus petit que p. Pour une catégorie, lisez **Holm**. Pour **Répétées, toutes**, lisez p.

Un exemple tiré d’une exécution simulée avec **Standard** : **Répétées, toutes** a baissé de 36,0 pp avec p = 0,0039. La programmation a perdu ses cinq questions, ce qui donne p = 0,0625 et Holm 0,3125. La baisse globale serait donc rare par le seul fait du hasard, mais cinq questions sont trop peu pour être sûr de la programmation seule.

Choisissez votre question avant de regarder. Si vous cherchez le plus grand écart parmi de nombreuses lignes, le hasard seul vous en montrera souvent un.

Dans le terminal, `modelshot compare BASELINE LATEST --skills` affiche les scores de chaque compétence dans les deux instantanés.

### Limites d’une comparaison

Indique ce qui peut rendre cette comparaison trompeuse, d’après les deux fichiers. Chaque ligne nomme un point à vérifier avant de vous fier à la différence.

Cette partie se trouve dans l’onglet **Analyse** sous **Comment lire ce tableau**, à côté du tableau ou, si la fenêtre n’est pas large, en dessous. Vous lisez d’abord combien de réponses ont été appariées, par exemple **Essais appariés des questions répétées : 25/25.**, et pourquoi un intervalle manque. Les raisons habituelles sont trop peu de questions, ou des réponses qui ne varient guère. Le conseil **Essayez le préréglage Approfondi** désigne la taille **Approfondi**. Il n’aide pas si des [questions supplémentaires](#extra-tasks) sont notées, car chacune forme à elle seule un ensemble parmi les questions nouvelles.

Ensuite, **Limites de cette comparaison** indique ce qui s’applique :

| Début de la ligne | Ce que cela signifie pour vous |
| --- | --- |
| **SIMULÉ** | Des réponses écrites à l’avance. Rien ici ne concerne un modèle réel. |
| **PARTIEL** | Des réponses avaient une note avant et n’en ont plus maintenant. |
| **Exclusion de** | Le nombre de réponses qui n’ont pas pu être comparées. |
| **Comparé à lui-même** | Vous avez choisi deux fois le même instantané. |
| **Filiation inversée** | La référence et le dernier instantané sont dans le mauvais ordre. Échangez-les. |
| **La seconde exécution n’est pas issue directement** | Le dernier instantané n’a pas été pris en retestant exactement cette référence. Les questions correspondent tout de même. |
| **Des évaluations ont été enregistrées** | Une personne ou un juge a évalué une réponse dans l’un des fichiers. Regardez ces réponses. |
| **Les prompts des questions nouvelles se recoupent** | Des questions nouvelles étaient dans les deux exécutions, ces questions n’ont donc pas d’intervalle. |
| **Le nombre d’opérations des questions nouvelles diffère** | La composition des questions nouvelles a changé. Voir [Opérations des questions nouvelles](#fresh-operations). |
| **Les ensembles de questions nouvelles évalués avec plusieurs méthodes** | Des ensembles notés de différentes façons ont été laissés de côté. |
| **L’écart entre le score des questions répétées et celui des questions nouvelles s’est creusé** | La différence entre les deux scores a augmenté de 5 points de pourcentage ou plus. |

La dernière ligne emploie le mot contamination. Il signifie qu’un modèle a déjà vu les questions, par exemple pendant son entraînement. Un écart qui se creuse ne suffit pas à le montrer.

Si des ensembles ont été laissés de côté, vous pouvez comparer selon une seule méthode de notation avec `modelshot compare` et son option `--method`. L’application n’a pas ce choix.

Une autre ligne compte les scores plus bas pour lesquels seule la forme était incorrecte, par exemple **Essais au score plus bas parmi les questions répétées : 3/9 ont le bon contenu, mais ne respectent pas le format.** Lisez ces réponses avant de les dire fausses.

**Paramètres différents** montre chaque paramètre avec sa valeur dans les deux exécutions, ce qui s’écrit par exemple `temperature from unset to 0.2` dans le terminal. Un paramètre qui a changé peut expliquer un score qui a changé. La liste ne laisse de côté que [Arrêt après ce coût communiqué (USD)](#stop-after-reported-usd), que chaque instantané montre sous **Seuil de dépenses** s’il a été fixé. Un prompt système, une version de l’application ou un nom de modèle renvoyé différents sont seulement mentionnés, sans les valeurs. Si le fournisseur ne communique rien, Modelshot ne peut pas voir un changement de son côté.

**Opérations des questions nouvelles par niveau** termine la liste. Voir [Opérations des questions nouvelles](#fresh-operations).

Une liste vide ne rend pas une comparaison sûre. Les fichiers ne montrent pas tout ce qui peut différer, par exemple à quel point le service était chargé.

Dans le terminal, `modelshot compare BASELINE LATEST --details` les affiche.

### Opérations des questions nouvelles

Compte combien de questions nouvelles de chaque sorte les deux exécutions contenaient. Si la répartition diffère, le score des questions nouvelles peut bouger sans que le modèle ait changé.

Une opération est une sorte de question dans une même compétence. Les questions sur les entiers, par exemple, demandent une équation, une médiane ou un nombre de paires. La liste se trouve à la fin de l’onglet **Analyse**, sous **Opérations des questions nouvelles par niveau**, et se lit ainsi :

- **Calcul avec des entiers N1 / médiane · de 1 à 1**

Cela signifie : niveau 1, une telle question dans la référence et une dans le dernier instantané. **N1** à **N3** sont les [niveaux](#difficulty).

Ce qu’il faut en faire :

- Des nombres égaux sont normaux. Un nouveau test prévoit les mêmes sortes de questions et n’en change que les nombres et les mots.
- Des nombres différents peuvent se rencontrer dans des instantanés d’une version plus ancienne de Modelshot. La ligne **Le nombre d’opérations des questions nouvelles diffère au sein des niveaux de difficulté** figure alors aussi parmi les [limites](#limits-of-a-comparison). Dans ce cas, fiez-vous plutôt au score des questions répétées.

Des nombres égaux ne prouvent pas que les deux séries étaient aussi difficiles l’une que l’autre. La liste ne porte que sur les questions intégrées qui ont plusieurs sortes. Elle est absente pour un benchmark issu d’un fichier.

Dans le terminal, `modelshot compare BASELINE LATEST --details` affiche aussi ces nombres.

### Exporter un rapport

Enregistre un instantané ou une comparaison sous la forme d’une seule page web, que chacun peut ouvrir dans un navigateur sans réseau. Vous choisissez combien de texte privé elle contient.

1. Ouvrez le résultat et choisissez **Exporter le rapport**. Le bouton est absent quand deux instantanés ne peuvent pas être comparés.
2. Choisissez **Détail complet** ou **Données agrégées uniquement**.
3. Ouvrez **Instantanés sélectionnés** pour vérifier ce qui y entre.
4. Choisissez **Exporter l’instantané en HTML…** ou **Exporter la comparaison en HTML…**, puis un dossier et un nom. Les deux sont déjà remplis, vous pouvez donc aussi enregistrer tout de suite.

Le dossier est `exports` dans votre [dossier de données](#data-folder). Le nom est l’heure de l’export en UTC, par exemple `modelshot-2026-12-22T14-05-09.123Z.html`. Chaque rapport a ainsi son propre nom, et les noms se trient dans l’ordre du temps. Vous pouvez en saisir un autre. `.html` est ajouté si vous l’omettez.

Une confirmation commence par **Rapport enregistré dans** et nomme le fichier. Un fichier existant n’est jamais remplacé. Saisissez un autre nom dans ce cas.

| Choix | Ce que contient le fichier |
| --- | --- |
| **Détail complet** | Les questions, les réponses attendues, les réponses du modèle, les paramètres, le coût et les évaluations. |
| **Données agrégées uniquement** | Les scores, la part de réponses notées, le nombre de réponses par état et les réserves d’une comparaison. |

**Détail complet** est sélectionné au départ.

> Un rapport complet contient des prompts privés, des réponses, des paramètres et les justifications des évaluations. Lisez vous-même le fichier avant de l’envoyer à qui que ce soit.

**Données agrégées uniquement** laisse de côté le modèle, le coût et tous les textes. Pour un benchmark issu d’un fichier, il ne donne que les totaux, sans les noms de ses catégories. Les scores restent, et une personne qui connaît le benchmark peut encore reconnaître l’exécution.

**Inclure l’historique** est proposé avec **Détail complet** et désactivé au départ. Cette case ajoute les scores et les dates d’instantanés précédents complets avec le même benchmark, le même modèle et les mêmes paramètres, mais pas leurs réponses. Le rapport en fait un graphique. La case est grisée avec **Il n’y a pas encore d’historique à ajouter.** s’il y a moins de deux instantanés de ce genre. Les instantanés évalués, renotés, récupérés et partiels n’ont pas d’historique.

Le rapport, en anglais, est une seule page avec **Overview**, **Metrics** et **Evidence**, et un bouton **Print report** pour l’imprimer. Sous **Evidence**, vous pouvez rechercher et filtrer les réponses. **Données agrégées uniquement** n’a pas cette partie. Le rapport ne charge rien depuis Internet, mais il a besoin de JavaScript, la partie d’une page web qui est un programme. Sans lui, par exemple dans certains aperçus, vous voyez une ligne qui vous demande de l’activer, et des titres sans résultats. Enregistrez le fichier et ouvrez-le dans un navigateur.

Un rapport sert à être lu. Modelshot ne peut ni l’ouvrir ni le retester, gardez donc aussi l’instantané. Pour un fichier JSON, utilisez la commande `modelshot export`. Voir [Commandes d’export et d’historique](#export-and-history-commands).

Dans le terminal, `modelshot export SNAPSHOT` l’écrit, et `--redact` ne laisse que les totaux.

## Benchmarks

Un benchmark est une liste de questions avec leurs bonnes réponses. Chaque instantané en pose un, puis le repose plus tard pour montrer ce qui a changé. Ce chapitre montre quels benchmarks vous avez, comment regarder à l’intérieur, et comment en importer un ou en transmettre un.

Pour écrire vos propres questions, allez à [Nouveau benchmark](#new-benchmark).

### Page Benchmarks

La page qui réunit tous les benchmarks de cet ordinateur : ceux qui sont fournis avec Modelshot, ceux que vous avez écrits ou enregistrés, et un exemple public. Rien ici ne contacte un modèle ni ne coûte de l’argent.

Choisissez **Benchmarks** dans la barre latérale, ou appuyez sur Ctrl et 2. Si vous ne savez pas par où commencer, cherchez votre cas ici :

| Vous voulez | Choisissez |
| --- | --- |
| Mesurer un modèle sans rien écrire | **Rapide**, **Standard** ou **Approfondi** |
| Poser des questions sur votre propre sujet ou votre travail | **Nouveau benchmark** |
| Utiliser des questions qui sont dans une feuille de calcul | **Nouveau benchmark**, puis **Coller des questions depuis un tableur** |
| Ouvrir un fichier que quelqu’un vous a envoyé | **Importer un benchmark…** |
| Trouver des benchmarks que d’autres personnes partagent | **Parcourir la marketplace** |
| Utiliser ou modifier un benchmark que vous avez enregistré | Sa ligne sous **Votre bibliothèque** |
| Voir à quoi ressemble un benchmark terminé | **BIG-Bench Extra Hard** |

La page a trois listes :

- **Intégrés** contient [les questions que Modelshot crée lui-même](#built-in-benchmarks). Choisir une ligne ouvre un nouvel instantané avec elles.
- **Votre bibliothèque** contient [les benchmarks que vous avez enregistrés sur cet ordinateur](#your-library). Choisir une ligne [montre ce qu’elle contient](#preview-a-benchmark).
- **Exemple public** contient [des questions publiées qui sont fournies avec l’application](#public-example).

Vous pouvez visiter d’autres pages et revenir. Un benchmark que vous êtes en train de lire ou d’écrire est toujours là. Pour en quitter un que vous ne faites que lire, choisissez **Retour**, ou choisissez encore une fois **Benchmarks** dans la barre latérale. Pendant que vous écrivez un benchmark, cette page montre votre brouillon à la place des listes. **Retour** permet d’en sortir, et demande d’abord confirmation si quelque chose allait être perdu.

Dans le terminal, `modelshot benchmark list` les affiche.

### Benchmarks intégrés

Trois séries de questions prêtes, que Modelshot crée sur votre ordinateur. Elles vous permettent de mesurer un modèle sans rien écrire, et ne diffèrent que par le nombre de questions posées.

| Ligne | Questions | Répétées et nouvelles |
| --- | --- | --- |
| **Rapide** | 12 | 6 et 6 |
| **Standard** | 50 | 25 et 25 |
| **Approfondi** | 100 | 50 et 50 |

Les questions portent sur la programmation, les mathématiques, le raisonnement, le respect de consignes et le contexte. Les questions répétées sont les mêmes à chaque [nouveau test](#recheck). Les questions nouvelles changent à chaque fois, un modèle ne peut donc pas les connaître par cœur. Voir [Score des questions répétées](#replay-score) et [Score des questions nouvelles](#fresh-score).

Choisir une ligne ouvre [Nouvel instantané](#new-snapshot) avec cette taille déjà sélectionnée. Cela ne lance rien et n’envoie rien. Si un benchmark à vous y était sélectionné, le benchmark intégré prend sa place. Les [questions supplémentaires](#extra-tasks) activées dans ce formulaire s’ajoutent aux nombres ci-dessus.

Commencez par **Rapide** pour voir comment tout fonctionne. Plus il y a de questions, plus c’est long et plus cela coûte cher chez un fournisseur payant, mais plus les petits changements sont faciles à remarquer. [Taille du benchmark](#benchmark-size) vous aide à décider.

Ces questions ne sont pas un fichier. Modelshot les produit à partir d’un nombre appelé la [graine](#seed). Vous ne pouvez donc ni les ouvrir, ni les modifier, ni les exporter sur cette page. Vous pouvez tout de même lire chaque question avant une exécution, dans le formulaire d’un nouvel instantané ou sur la page qui demande votre autorisation. Voir [Questions d’une exécution](#questions-in-a-run) et [Détails des requêtes](#request-details).

Dans le terminal, `modelshot benchmark show quick`, `standard` ou `thorough` en décrit un.

### Votre bibliothèque

La liste des benchmarks que vous avez enregistrés sur cet ordinateur. Choisissez-en un pour lire ses questions, l’utiliser dans un instantané, le modifier ou le partager.

Un benchmark arrive ici de trois façons :

- Vous en écrivez un et choisissez **Enregistrer le benchmark**. Voir [Enregistrer un benchmark](#save-a-benchmark).
- Vous ouvrez un fichier ou l’exemple public et choisissez **Ajouter à la bibliothèque**. Le message est **Enregistré dans votre bibliothèque.**
- Vous en téléchargez un depuis la [marketplace](#marketplace-page).

Avant le premier, la liste indique **Vous n’avez pas encore de benchmark**.

Une ligne montre le nom, la version, le nombre de questions et depuis combien de temps le fichier a été écrit. Si deux lignes devaient se ressembler, chacune indique aussi ce qu’elle est seule à avoir : son auteur, ou sinon ses conditions, ou sinon une marque du fichier. Le benchmark le plus récent est en tête. Les autres versions du même nom le suivent, elles restent donc ensemble. Enregistrer une modification ne remplace jamais la version précédente. Cela ajoute une ligne.

| Commande | Ce qu’elle fait |
| --- | --- |
| Une ligne | Relit le fichier, le vérifie et [montre ce qu’il contient](#preview-a-benchmark). |
| **Actualiser** | Relit le dossier. Utilisez ce bouton après avoir ajouté ou retiré un fichier hors de l’application. |
| **Parcourir la marketplace** | Ouvre la [liste publique](#marketplace-page) des benchmarks que d’autres personnes partagent. |

**Ce fichier est illisible** figure dans une ligne si le fichier est endommagé ou a été modifié à la main. Son nom dans la liste est alors le nom du fichier. Choisissez la ligne pour voir la raison, et cherchez-la dans [Un benchmark n’est pas accepté](#a-benchmark-is-not-accepted).

Chaque benchmark est un fichier dans le dossier `benchmarks` de votre [dossier de données](#data-folder). La page n’a pas de bouton pour en supprimer un. Supprimez le fichier dans ce dossier, puis choisissez **Actualiser**. Un fichier `.modelshot-pack` que vous copiez dans le dossier apparaît dans la liste de la même façon.

Chaque instantané garde sa propre copie des questions et des réponses qu’il a utilisées. Vous pouvez donc supprimer un benchmark ici et continuer à lire, à comparer et à retester les instantanés pris avec lui.

Dans le terminal, `modelshot benchmark list` l’affiche et `modelshot benchmark add FILE` ajoute un benchmark.

### Importer un benchmark

Ouvre un fichier de benchmark venu d’une autre personne ou d’un autre ordinateur, ou un fichier texte avec des questions issues d’un tableur. Vous voyez d’abord tout. Rien n’est enregistré, envoyé ni lancé.

1. Sur la page **Benchmarks**, choisissez **Importer un benchmark…**. Vous pouvez aussi saisir `import` dans [Tout retrouver](#find-anything) et appuyer sur Entrée. Ou déposez le fichier sur la fenêtre et continuez à l’étape 3.
2. La fenêtre **Importer un benchmark** s’ouvre dans votre dossier de téléchargements, ou dans votre dossier personnel s’il n’y en a pas. Après la première fois, elle s’ouvre dans le dernier dossier utilisé, jusqu’à ce que vous fermiez Modelshot. Sélectionnez le fichier et choisissez **Ouvrir**.
3. Regardez ce qui s’ouvre, et décidez là si vous voulez le garder.

Ce qui s’ouvre dépend de l’extension du fichier :

| Extension | Ce qui se passe |
| --- | --- |
| `.modelshot-pack` | L’[aperçu](#preview-a-benchmark) s’ouvre. Choisissez **Ajouter à la bibliothèque** pour garder le benchmark, ou **Utiliser pour un instantané** pour le lancer sans le garder. Si vous revenez en arrière sans faire ni l’un ni l’autre, rien n’est gardé. |
| `.csv`, `.tsv` ou `.txt` | La page [Questions issues d’un tableur](#questions-from-a-spreadsheet) s’ouvre avec les questions trouvées. Si vous êtes en train d’écrire un benchmark, elles sont pour celui-là. |
| `.xlsx`, `.xls`, `.ods` ou `.numbers` | Ces fichiers ne peuvent pas être ouverts. Le message vous demande d’enregistrer la feuille de calcul au format CSV, ou de copier ses deux colonnes et de les coller. CSV est une forme de texte simple que tout tableur sait écrire. |

La fenêtre n’affiche que les dossiers et les fichiers des deux premiers types. Pour voir tous les fichiers, ouvrez la liste en bas à droite et choisissez **Tous les fichiers**.

Modelshot lit un fichier comme du texte et n’en exécute jamais rien. Un fichier de benchmark peut avoir jusqu’à 4 Mio, soit environ quatre millions de lettres, et un fichier texte jusqu’à 1 Mio. Un fichier est refusé s’il enfreint une règle, s’il a été modifié après son enregistrement ou s’il contient une clé API que Modelshot connaît dans cette session. [Un benchmark n’est pas accepté](#a-benchmark-is-not-accepted) explique les messages.

Un fichier de benchmark porte une somme de contrôle, un code court calculé à partir de son contenu. Une somme de contrôle qui correspond montre que le contenu n’a pas changé en route. Elle ne prouve pas qui l’a écrit, ni que les réponses sont justes, ni que vous avez le droit de le transmettre.

Dans le terminal, utilisez `modelshot benchmark add FILE`.

### Exemple public

Un benchmark terminé de 30 questions de raisonnement publiées, fourni avec l’application. Ouvrez-le pour voir un benchmark complet, ou lancez-le pour un test plus difficile que ceux qui sont intégrés.

La ligne s’appelle **BIG-Bench Extra Hard**. La choisir ouvre l’[aperçu](#preview-a-benchmark) et ne télécharge rien. Son nom dans l’aperçu, dans un nouvel instantané et dans les résultats est `BBEH-Modelshot-30`.

BIG-Bench Extra Hard, ou BBEH, est une collection publique de questions difficiles. Cette sélection en contient 10 sur le calcul en plusieurs étapes, 10 sur les positions dans l’espace et 10 sur l’ordre dans le temps. Toutes sont de niveau 3 et vérifiées comme une [Réponse courte](#how-to-check-the-reply). Chaque instantané pose les mêmes 30, et chacune vaut 3,33 points d’un score sur 100.

Sachez ceci avant de le lancer avec un modèle réel :

- Les questions sont longues. Une exécution envoie environ 27 000 [tokens](#words-used-in-the-app) de texte, avant toute réponse. C’est une estimation, à raison de quatre lettres par token. Un fournisseur payant les facture.
- Un modèle peut avoir besoin d’une longue réponse pour en résoudre une. Une réponse tronquée n’a pas de note. Si cela arrive, augmentez la [limite de sortie](#output-token-cap).
- Les questions ne demandent pas de ligne qui dit `The answer is:`, mais la vérification en cherche une. Sans elle, seule une réponse dont la première ligne est la réponse attendue et rien d’autre peut être juste. Mettez `End your reply with one line in this form: The answer is: X` dans le [prompt système](#system-prompt), et gardez-le identique à chaque exécution.
- Les questions sont publiques. Un modèle les a peut-être vues pendant son entraînement, un score élevé peut donc venir de sa mémoire.
- La sélection est petite et non officielle. Ne comparez pas son score à des résultats publiés, et n’y voyez pas une mesure des capacités générales.

Les questions appartiennent à leurs auteurs et sont partagées sous la licence [CC BY 4.0](https://creativecommons.org/licenses/by/4.0/). Si vous modifiez ou transmettez une copie, conservez l’auteur, les conditions de réutilisation et le texte sur la source. Ce texte demande de ne pas utiliser les questions comme données d’entraînement.

Dans le terminal, `modelshot benchmark show example` le décrit, et `modelshot snapshot --pack example` l’utilise.

### Aperçu d’un benchmark

Montre tout ce que contient un benchmark avant que vous l’utilisiez : qui l’a écrit, chaque question, chaque bonne réponse et la façon dont une réponse est vérifiée. Le lire n’envoie rien.

La page **Benchmark** s’ouvre quand vous choisissez une ligne de votre bibliothèque ou l’exemple public, ouvrez un fichier de benchmark, ou en enregistrez un que vous avez écrit. Elle montre aussi les questions d’un benchmark de la marketplace.

| Bouton | Ce qu’il fait |
| --- | --- |
| **Utiliser pour un instantané** | Ouvre [Nouvel instantané](#new-snapshot) avec ce benchmark sélectionné. Rien ne démarre et rien n’est encore envoyé. |
| **Ajouter à la bibliothèque** | Garde une copie sur cet ordinateur. Le bouton est absent quand exactement ce benchmark est déjà dans [votre bibliothèque](#your-library). |
| **Modifier** | Ouvre une copie dans l’[éditeur](#benchmark-editor), pour la modifier ou pour ne prendre qu’une partie de ses questions. Cette version reste telle quelle. |
| **Retour** | Ramène à la marketplace si vous en venez. Sinon, ramène à votre brouillon si vous en écrivez un, et aux listes dans les autres cas. |

De haut en bas, vous voyez :

- Le nom, la version et le nombre de questions.
- L’auteur et les conditions de réutilisation.
- Si chaque instantané pose les mêmes questions, ou s’il répète une variante de chaque question et en pose une autre, qui change. Voir [Plusieurs variantes d’une question](#several-versions-of-a-question).
- **Source et vérification**, replié au départ : d’où viennent les questions, comment elles ont été sélectionnées, un nombre appelé **Graine du tirage** et la somme de contrôle. La graine est un nombre que certains auteurs utilisent pour tirer des questions. Elle est **non précisée** s’il n’y en a pas. **SHA-256 vérifié** signifie que le contenu correspond à sa somme de contrôle. Cela ne prouve pas qui l’a écrit.
- **Partager une copie**, replié au départ : le bouton pour [exporter](#export-a-benchmark) le benchmark, et celui pour le [publier](#publish-a-benchmark). Le second apparaît une fois que vous avez ouvert la page **Marketplace**.
- **Questions** : une ligne pour chaque question, avec sa première ligne et la façon dont une réponse est vérifiée. Choisissez une ligne pour l’ouvrir.

Une ligne ouverte montre le sujet, la compétence, le niveau et l’ID de la question. La compétence est omise si elle est identique au sujet. Viennent ensuite la question entière telle que le modèle la reçoit, la bonne réponse et l’explication. Le modèle ne reçoit que la question. Une question jugée par une personne indique aussi **Ce que doit faire une bonne réponse**. Les deux boutons à droite copient la question et la réponse. Un long texte est raccourci, avec un lien pour l’afficher en entier.

**Ce fichier n’a pas de somme de contrôle propre. Vérifiez l’auteur et les conditions de réutilisation.** apparaît pour un fichier qu’un autre programme a écrit sans crédits. Vous pouvez l’utiliser tel quel. Si vous choisissez **Modifier** et enregistrez, il reçoit des crédits et une somme de contrôle. Remplissez d’abord les crédits, car l’éditeur ne peut y mettre que `Unknown` et `Check original terms`.

Après **Utiliser pour un instantané**, le nom du benchmark se trouve sur la quatrième tuile sous **Benchmark** dans le formulaire. [Questions supplémentaires](#extra-tasks), [Difficulté](#difficulty) et [Définir par défaut](#save-defaults) concernent les questions intégrées, ces options sont donc masquées. Pour ne plus utiliser votre benchmark, choisissez une taille intégrée. Le formulaire oublie le benchmark quand vous fermez Modelshot, ajoutez-le donc à votre bibliothèque.

Pour ne lancer qu’une partie d’un grand benchmark, choisissez **Modifier**, décochez les cases des questions dont vous ne voulez pas et choisissez **Enregistrer la nouvelle version**.

> Si vous êtes en train d’écrire un autre benchmark et ne l’avez pas enregistré, **Modifier** ne s’ouvre pas. Votre brouillon non enregistré revient à l’écran et demande **Quitter sans enregistrer ? Ce que vous avez écrit sera perdu.** Choisissez **Continuer à écrire** et enregistrez d’abord le brouillon si vous en avez besoin.

Dans le terminal, utilisez `modelshot benchmark show NAME --questions`.

### Exporter un benchmark

Écrit un benchmark dans un seul fichier, pour qu’une autre personne ou un autre ordinateur puisse poser exactement les mêmes questions. Modelshot n’envoie ce fichier nulle part.

1. Ouvrez l’[aperçu](#preview-a-benchmark) du benchmark. Votre propre brouillon doit d’abord être [enregistré](#save-a-benchmark).
2. Ouvrez **Partager une copie** et choisissez **Exporter le benchmark…**.
3. La fenêtre **Exporter le benchmark** propose le dossier `exports` de votre [dossier de données](#data-folder) et un nom composé du nom et de la version du benchmark, comme `Capitals-1.modelshot-pack`. Vous pouvez en saisir un autre. Si vous omettez l’extension `.modelshot-pack`, Modelshot l’ajoute.
4. Choisissez **Enregistrer**. Le message **Benchmark enregistré dans** indique l’emplacement du fichier.

Vous décidez comment remettre le fichier. L’autre personne l’ouvre avec [Importer un benchmark…](#import-a-benchmark). Pour le proposer plutôt à tout le monde, voir [Partager votre propre benchmark](#share-your-own-benchmark).

Un fichier existant n’est jamais remplacé. Si le nom est pris, **Enregistrer** reste grisé, et **Un fichier portant ce nom existe déjà** apparaît quand le pointeur se trouve dessus. Saisissez alors un autre nom. Le nom proposé est toujours libre dans le dossier `exports`. Si vous exportez de nouveau la même version, il reçoit un numéro, comme dans `Capitals-1-2.modelshot-pack`.

Si vous saisissez un nom déjà pris sans son extension, cette fenêtre se ferme et un message au-dessus de la page indique **existe déjà. Choisissez un nouveau nom de fichier pour conserver l’original.** Choisissez encore une fois **Exporter le benchmark…** et saisissez un autre nom.

> Le fichier contient chaque question, bonne réponse, explication et critère d’évaluation, ainsi que vos crédits, en texte lisible. Vérifiez qu’il ne contient pas d’informations privées. Vérifiez aussi que vous avez le droit de partager ce que vous avez copié chez d’autres.

Le fichier ne contient ni vos clés API, ni vos paramètres, ni aucune réponse ou aucun résultat d’un modèle. Si le texte du benchmark contient une clé API que Modelshot connaît dans cette session, l’export est refusé.

Une fois qu’un benchmark est public, ses réponses peuvent se retrouver dans l’entraînement d’un modèle. Gardez un test pour vous si vous voulez pouvoir vous y fier longtemps.

Dans la ligne de commande, `--pack` accepte le même fichier. Voir [Commandes pour prendre un instantané et retester](#capture-and-repeat-commands).

Dans le terminal, utilisez `modelshot benchmark export NAME --out FILE`.

## Marketplace

### Page Marketplace

Une liste publique de benchmarks que des personnes partagent. Vous pouvez lire ce que chacun teste et le télécharger dans votre bibliothèque. C’est gratuit et ne demande aucun compte.

Un benchmark est une série de questions avec des réponses attendues. Pour ouvrir la liste, choisissez **Marketplace** dans la barre latérale ou appuyez sur Ctrl et 4. **Parcourir la marketplace** sur la page [Benchmarks](#benchmarks-page) y mène aussi.

Chaque ligne montre le titre d’un benchmark, une courte description, le nombre de ses questions, leur langue et l’auteur. Dans une marketplace avec des comptes, elle montre aussi les avis et le nombre de téléchargements. L’étiquette **Dans votre bibliothèque** marque ceux que vous avez déjà. Les derniers ajouts sont en tête. Un benchmark en plusieurs versions n’a qu’une ligne, pour la version la plus récente. Choisissez une ligne pour [le consulter](#look-at-a-shared-benchmark).

| Bouton | Ce qu’il fait |
| --- | --- |
| **Actualiser** | Relit tout de suite la liste publique. Il indique **Lecture…** jusqu’à ce que la liste soit arrivée. |
| **Réessayer** | Apparaît quand la liste n’a pas pu être lue, et la demande encore une fois. |
| **Afficher 60 autres** | Apparaît sous les lignes si plus de 60 benchmarks correspondent. Le nombre est plus petit vers la fin. |
| **Publier un benchmark** | Ouvre le formulaire pour [publier l’un des vôtres](#publish-a-benchmark). |
| **Se connecter** ou **Votre compte** | Ouvre la page pour [se connecter](#sign-in-to-a-marketplace), ou [votre compte](#marketplace-account). |

Une [liste à vous](#share-your-own-benchmark) n’a pas de comptes, les deux derniers y sont donc absents.

Modelshot ne lit rien dans la marketplace avant que vous ouvriez cette page. Il demande alors la liste s’il n’en a pas, ou si la dernière date de plus d’un jour. Il garde la dernière liste dans le dossier `marketplace` de votre [dossier de données](#data-folder), vous pouvez donc aussi lire la page sans connexion. Vous pouvez supprimer ce dossier à tout moment. Si vous êtes connecté à une marketplace, cela vous déconnecte sur cet ordinateur.

> La liste, les fichiers et les avis viennent de `api.modelshot.dev`, le serveur de la marketplace. Il voit votre adresse réseau et ce que vous demandez, et il compte combien de fois chaque benchmark est téléchargé, mais pas par qui. Consulter la marketplace n’envoie aucune clé, aucun instantané et aucun benchmark à vous.

| Message | Ce qu’il signifie |
| --- | --- |
| **La marketplace n’est pas disponible** | La liste n’a pas pu être lue et il n’y a pas de copie précédente. Le texte en dessous en donne la raison. |
| **Vérifiez votre connexion Internet et réessayez.** | L’adresse n’a pas répondu. Une liste précédente reste sur la page, avec une phrase comme **Cette liste a été lue il y a 1 jour.** Après 30 jours, elle donne la date. |
| **Rien n’est encore publié à son adresse, ou ce benchmark a été retiré.** | L’adresse a répondu, mais le fichier ne s’y trouve pas. |
| **Elle a reçu trop de requêtes. Réessayez dans quelques minutes.** | Attendez avant de choisir de nouveau le bouton. |
| **3 benchmarks nécessitent une version plus récente de Modelshot.** | Ceux-là sont laissés de côté. Les autres fonctionnent comme d’habitude. |
| **Rien ici pour l’instant** | La liste a été lue, mais elle n’a aucun benchmark que cette version puisse afficher. |

Une équipe peut tenir sa propre liste. Donnez à la variable `MODELSHOT_MARKETPLACE` une adresse `https` ou un dossier avant de démarrer l’application. À la place de **api.modelshot.dev**, la dernière ligne de la page nomme alors le site web, ou indique que la liste provient d’un dossier de cet ordinateur. [Partager votre propre benchmark](#share-your-own-benchmark) explique comment créer un tel dossier.

Dans le terminal, `modelshot marketplace list` affiche la même liste.

### Trouver un benchmark partagé

Un champ de recherche et deux listes réduisent la marketplace aux benchmarks dont vous avez besoin. Ils ne changent que la liste sur votre ordinateur et n’envoient rien.

| Commande | Ce qu’elle fait | Au départ |
| --- | --- | --- |
| **Rechercher un benchmark** | Garde les benchmarks qui contiennent chaque mot que vous saisissez | Vide |
| **Toutes les langues** | Garde une seule langue des questions | Toutes les langues |
| **Tous les sujets** | Garde un seul sujet, comme **Planning** | Tous les sujets |
| **Les plus récents** | Change l’ordre pour **Les plus téléchargés** ou **Les mieux notés**. Cette liste n’apparaît que dans une marketplace avec des comptes. | Les plus récents d’abord |

La recherche lit le titre, la description, l’auteur, la langue en anglais, les sujets, les compétences et le nom court de chaque benchmark. Elle ne lit pas les questions. L’ordre des mots, les majuscules et les accents ne comptent pas, et une partie d’un mot suffit. Par exemple, `sql english` trouve un benchmark sur SQL en anglais, et `comprension` trouve un titre qui contient le mot espagnol « comprensión ».

Le nombre après une langue ou un sujet indique combien de benchmarks de toute la liste l’ont. Les autres filtres ne changent pas ce nombre. Les sujets qui ont le plus de benchmarks sont en tête, et 40 au maximum sont proposés. Chaque liste n’apparaît que s’il y a plus d’une langue ou d’un sujet au choix.

Les trois filtres agissent ensemble. Une ligne ne reste que si elle répond à tous. **Aucun résultat** signifie qu’aucun benchmark n’y répond. Utilisez moins de mots, ou choisissez **Effacer les filtres** pour tout revoir.

Les filtres restent tels quels pendant que vous consultez un benchmark et revenez. Ils sont de nouveau vides après le prochain démarrage.

Dans le terminal, utilisez `modelshot marketplace list --search WORDS`, `--topic NAME` ou `--language en`.

### Consulter un benchmark partagé

La page d’un benchmark partagé indique ce qu’il teste, comment ses réponses sont notées, qui l’a écrit et quelle est sa première question. Vous pouvez la lire avant de télécharger quoi que ce soit.

| Ligne | Ce qu’elle indique |
| --- | --- |
| **Questions** | Combien il y en a, et combien l’auteur considère comme faciles, moyennes et difficiles. Ce sont les [niveaux](#difficulty) 1, 2 et 3. |
| **Langue** | La langue des questions. |
| **Notation** | Comment les réponses obtiennent leurs points. Un benchmark peut utiliser plusieurs façons. |
| **Auteur** | Le nom que l’auteur a donné. Personne ne l’a vérifié. |
| **Auteur précédent** | Qui a écrit les questions auparavant, si le fichier l’indique. |
| **Conditions de réutilisation** | Ce que vous pouvez faire du texte. Voir [Partager votre propre benchmark](#share-your-own-benchmark). Les conditions que les questions avaient auparavant s’appliquent toujours et figurent aussi ici. |
| **Version** | La version, le jour où elle a été ajoutée à la liste et la taille du fichier. |

Après le nombre de questions, vous lisez l’une de ces deux phrases. **Les mêmes dans chaque instantané.** signifie qu’un nouveau test répète toutes les questions et n’en ajoute aucune nouvelle. **Chacune a des variantes, un nouveau test peut donc en poser d’autres.** signifie que chaque question existe en plusieurs variantes, vous obtenez donc aussi un [Score des questions nouvelles](#fresh-score).

Les façons de noter sont celles que vous pouvez choisir quand vous [écrivez un benchmark](#how-to-check-the-reply) :

| Sous Notation | Ce qui compte |
| --- | --- |
| **Texte exact** | La réponse entière doit être la réponse attendue, lettre pour lettre. |
| **Champs JSON** | La réponse est une liste de valeurs nommées, et chaque valeur compte. |
| **Réponse courte** | Seule la réponse finale compte, un modèle peut donc raisonner d’abord et terminer par « The answer is: ». |
| **Jugée par une personne** | Vous, ou un modèle que vous choisissez, jugez chaque réponse d’après ses critères. |

**Publié par** nomme la personne sur GitHub qui a envoyé le benchmark, et **Téléchargements** compte combien de fois on l’a pris. Ce que l’on en pense se trouve plus bas, sous **Avis**. Une [liste à vous](#share-your-own-benchmark) n’a pas de comptes, tout cela y est donc absent. Avec un compte, vous pouvez aussi [donner un avis](#rate-a-shared-benchmark) sur un benchmark sur cette page.

Sous ces lignes se trouve **Première question**, sans sa réponse. Une longue question est raccourcie. Le bouton à côté du titre la copie.

- **Lire toutes les questions** ouvre chaque question avec sa réponse attendue dans l’[aperçu](#preview-a-benchmark). Si le benchmark n’est pas dans votre bibliothèque, Modelshot télécharge le fichier pour cela et ne le garde pas. **Retour** ramène à cette page.
- **Télécharger** ajoute le benchmark à votre bibliothèque. Voir [Télécharger un benchmark partagé](#download-a-shared-benchmark).
- **Signaler un problème** prévient les modérateurs d’une réponse fausse, d’un texte copié ou de données privées. Voir [Signaler un benchmark partagé](#report-a-shared-benchmark). Le bouton est absent dans une liste à vous.
- **Retour** ramène à la liste.

Modelshot vérifie que le fichier est intact. Il ne peut pas vérifier que chaque réponse est juste, qu’une question est équitable ou que le texte appartient à l’auteur. Lisez les questions avant de vous fier à un score.

Dans le terminal, utilisez `modelshot marketplace show NAME`.

### Télécharger un benchmark partagé

Enregistre un benchmark partagé dans votre bibliothèque, après avoir vérifié que le fichier est complet et que c’est bien celui que la liste décrit. C’est gratuit et ne lance aucune exécution.

1. Ouvrez le benchmark dans la marketplace et choisissez **Télécharger**. Le bouton indique **Téléchargement…** jusqu’à ce que le fichier soit arrivé. Vous pouvez quitter la page entre-temps. Si le téléchargement échoue ensuite, le message nomme le benchmark : **Échec de l’enregistrement dans votre bibliothèque : Reading SQL queries.**
2. Lisez le message **est dans votre bibliothèque**, qui commence par le titre du benchmark.
3. Choisissez **Utiliser pour un instantané**, qui prend la place de **Télécharger**. Cela ouvre [Nouvel instantané](#new-snapshot) avec ce benchmark sélectionné, mais ne choisit pas de modèle, ne donne aucune autorisation et n’envoie aucune question.

Le benchmark fonctionne ensuite sans connexion. Vous le trouvez aussi sous [Votre bibliothèque](#your-library).

Avant d’enregistrer quoi que ce soit, Modelshot compare la somme de contrôle du fichier à celle de la liste. Une somme de contrôle est un code qui révèle un fichier modifié. Le fichier peut avoir au plus 4 Mio, doit correspondre à sa description et doit réussir les mêmes vérifications qu’un [benchmark importé](#import-a-benchmark). Il contient des questions, des réponses et des règles de notation, jamais un programme.

Ouvrez **Nom et vérification** à la fin de la page pour voir trois détails :

- Le nom court, comme `read-sql`. La [ligne de commande](#marketplace-commands) l’utilise, et votre bibliothèque et vos instantanés l’affichent à la place du titre.
- La version.
- **SHA-256**, la somme de contrôle de la liste.

La somme de contrôle révèle un fichier endommagé ou échangé. Elle ne prouve pas qui a écrit le benchmark.

Si l’auteur publie une nouvelle version, la page propose de nouveau **Télécharger**. La nouvelle version devient une deuxième entrée dans votre bibliothèque, et l’ancienne reste. Deux instantanés ne peuvent être comparés que si les deux ont utilisé la même version, gardez donc l’ancienne aussi longtemps que vous voulez la répéter.

| Message | Ce qu’il faut faire |
| --- | --- |
| **il diffère de celui de la liste. Actualisez la liste et réessayez.** | Revenez en arrière, choisissez **Actualiser** et téléchargez de nouveau. Si le message revient, le fichier n’est pas celui que la liste décrit. Ne l’utilisez pas. |
| **son contenu diffère de sa description.** | Ne l’utilisez pas, et [signalez-le](#report-a-shared-benchmark). |
| **le fichier est plus volumineux que prévu.** | Pareil. Rien n’a été enregistré. |
| **il nécessite une version plus récente de Modelshot.** | Installez une version plus récente. |
| **Vérifiez votre connexion Internet et réessayez.** | Rien n’a été enregistré. Choisissez de nouveau **Télécharger** plus tard. |

> Une exécution avec un fournisseur dans le cloud envoie les questions du benchmark à ce fournisseur et peut coûter de l’argent. Le téléchargement lui-même ne fait ni l’un ni l’autre.

Dans le terminal, utilisez `modelshot marketplace get NAME`.

### Partager votre propre benchmark

Transmettez un benchmark à vous à d’autres personnes sous la forme d’un fichier, ou mettez-le dans une liste qu’une équipe lit. Modelshot ne le publie jamais à votre place, rien ne devient donc public sans une action de votre part.

Il y a trois façons de faire :

- **La marketplace.** Toutes les personnes qui l’utilisent peuvent trouver votre benchmark, et vous le publiez depuis l’application. Voir [Publier un benchmark](#publish-a-benchmark).
- **Un fichier pour des personnes que vous connaissez.** Ouvrez le benchmark dans [Votre bibliothèque](#your-library), puis choisissez **Partager une copie** et **Exporter le benchmark…**. Envoyez le fichier comme vous voulez. Les autres l’ouvrent avec **Importer un benchmark…**. Voir [Exporter un benchmark](#export-a-benchmark).
- **Une liste à vous.** Un dossier sur un disque partagé ou sur un serveur web fonctionne comme une marketplace. Les étapes sont ci-dessous.

Pour créer une liste à vous, vous avez besoin de la [ligne de commande](#command-line-basics) :

1. Exportez le benchmark. Relisez encore une fois toutes ses questions, réponses, explications et tous ses critères.
2. Créez un dossier vide pour la liste, par exemple `my-marketplace`.
3. Décrivez le benchmark avec `modelshot marketplace prepare`. Vous lui donnez un titre, un résumé, des sujets, votre nom comme auteur et les conditions de réutilisation.
4. Ajoutez le fichier décrit avec `modelshot marketplace accept`. Le benchmark est alors dans la liste.
5. Demandez aux autres de donner à `MODELSHOT_MARKETPLACE` la valeur du dossier ou de son adresse `https`. Ils trouvent le benchmark sous **Marketplace**.

[Commandes de la marketplace](#marketplace-commands) contient un exemple et toutes les options.

Les conditions de réutilisation indiquent aux autres ce qu’ils peuvent faire de votre texte. Choisissez l’une de ces cinq :

| Conditions | Ce qu’elles permettent |
| --- | --- |
| `CC-BY-4.0` | Chacun peut l’utiliser et le modifier s’il cite l’auteur. C’est le choix par défaut. |
| `CC0-1.0` | Chacun peut l’utiliser et le modifier sans condition. |
| `CC-BY-SA-4.0` | Comme la première, et les modifications partagées doivent avoir les mêmes conditions. |
| `MIT` | Des conditions faites pour les logiciels. La mention de droit d’auteur doit rester. |
| `Apache-2.0` | Des conditions faites pour les logiciels, avec l’autorisation d’utiliser des brevets. |

Ne donnez de telles conditions qu’à un texte que vous avez écrit ou que vous avez le droit de transmettre. Si le fichier nomme déjà un auteur ou d’autres conditions, Modelshot les conserve à côté des vôtres. **Privé** et **Vérifier les conditions d’origine** ne sont pas des conditions de réutilisation, les vôtres prennent donc leur place.

> Toutes les personnes qui peuvent lire la liste peuvent lire chaque question, réponse attendue, explication et critère, ainsi que votre nom d’auteur, la source et les conditions. Les copies que des personnes ont téléchargées leur restent quand vous retirez le benchmark.

Vos instantanés, vos résultats, vos clés et vos autres benchmarks ne font pas partie du fichier. `prepare` refuse un texte qui ressemble à une clé API et signale les adresses e-mail et les dossiers d’un ordinateur personnel. Il ne peut pas trouver tout ce qui est privé, lisez donc le texte vous-même.

Deux choses à savoir avant de partager :

- Les réponses d’un benchmark public peuvent se retrouver dans l’entraînement d’un modèle. Le benchmark mesure alors la mémoire. Ne publiez pas un test auquel vous voulez pouvoir vous fier longtemps.
- Un autre nom d’auteur ou d’autres conditions font de la copie partagée un benchmark distinct. Ses instantanés ne peuvent pas être comparés à ceux de votre premier fichier. Téléchargez la copie partagée et utilisez désormais celle-là.

Dans le terminal, `modelshot marketplace prepare BENCHMARK` décrit un benchmark et écrit le fichier que publie une liste. `modelshot marketplace accept` l’ajoute à un dossier. `modelshot marketplace publish` l’envoie à une marketplace avec des comptes, comme l’explique le chapitre suivant.

## Publier des benchmarks et donner un avis

Avec un compte dans la marketplace, vous publiez vos propres benchmarks, donnez votre avis sur ceux des autres et voyez vos signalements. Ce chapitre suit ce parcours, de la première connexion jusqu’au travail d’un modérateur. Trouver, lire et télécharger un benchmark ne demande jamais de compte.

Une [liste à vous](#share-your-own-benchmark) n’a pas de comptes, les boutons de ce chapitre y sont donc absents. Vous pouvez tout de même trouver et télécharger ses benchmarks.

### Se connecter à une marketplace

Vous vous connectez avec votre compte GitHub, sur la page de GitHub et avec un code court. Modelshot ne voit jamais votre mot de passe.

1. Sur la page **Marketplace**, choisissez **Se connecter**, puis **Continuer avec GitHub**. Un code apparaît.
2. Choisissez **Copier le code et ouvrir GitHub**. Votre navigateur ouvre `https://github.com/login/device`. Collez-y le code.
3. GitHub montre quelle application fait la demande. Ne continuez que s’il indique **Modelshot Marketplace** et que vous avez lancé cela vous-même à l’instant. Seules vos données publiques sont demandées.
4. Revenez à Modelshot. La page continue toute seule.

> Ne saisissez jamais un code que quelqu’un vous a envoyé. Avec lui, cette personne serait connectée en votre nom.

La marketplace apprend votre nom et votre numéro GitHub, ainsi que la date de votre inscription sur GitHub. Les autres voient votre nom à côté de ce que vous publiez et de vos avis. Si GitHub refuse le code ou s’il a expiré, choisissez de nouveau **Continuer avec GitHub** pour en obtenir un autre.

Vous restez connecté pendant 90 jours, y compris dans le terminal du même ordinateur. Les données de connexion sont un fichier privé dans le dossier `marketplace` de votre [dossier de données](#data-folder), et elles ne sont envoyées qu’à la marketplace qui les a fournies.

**Se déconnecter** dans **Votre compte** met fin à la connexion sur cet ordinateur, même sans accès à Internet. Si vous êtes connecté sur plusieurs ordinateurs, la page le dit et propose **Se déconnecter partout**. Utilisez ce bouton quand un ordinateur est perdu ou partagé. Si la réponse n’arrive pas, la page indique que l’opération a peut-être été effectuée, et relit votre compte pour montrer où il en est.

Dans le terminal : `modelshot marketplace login`, `modelshot marketplace logout` et `modelshot marketplace logout --everywhere`.

### Compte de la marketplace

La page de votre compte montre les benchmarks, les avis et les signalements qui portent votre nom dans la marketplace, et vous permet de les retirer.

Choisissez **Votre compte** sur la page **Marketplace**. Il a jusqu’à trois listes :

- **Vos benchmarks** contient chaque version que vous avez envoyée, avec son état. **En attente d’approbation** signifie qu’une personne doit encore la lire. **Masqué par un modérateur** est accompagné de la raison.
- **Vos avis** contient vos étoiles et vos commentaires.
- **Vos signalements** contient les signalements que vous avez envoyés avec votre nom, et indique si un modérateur les a clos.

**Supprimer…** à côté d’un avis ou d’un signalement demande encore une fois confirmation avant de le supprimer. Pour un avis qu’un modérateur a masqué, **Supprimer son texte…** prend sa place et laisse les étoiles masquées.

**Retirer…** reprend une version. Plus personne ne peut la télécharger, mais les copies que des personnes ont déjà leur restent. Une version qui a été publique reste dans votre liste et ne peut pas être réutilisée, une correction a donc besoin d’un numéro de version plus élevé, comme 1.1 après 1.0. Un avis qu’un modérateur a masqué reste aussi dans la liste après que vous l’avez supprimé.

**Supprimer votre compte** retire votre nom, vos avis et chaque benchmark que vous y avez publié, tout de suite et définitivement. Les noms des benchmarks qui ont été publics restent pris, pour vous aussi, afin que personne ne puisse se faire passer pour vous. Rien ne change sur cet ordinateur. **Ce qu’il reste ensuite** ouvre la page de la marketplace qui énumère le reste. Si aucune réponse n’arrive, Modelshot consulte de nouveau votre compte. S’il a disparu, la page **Se connecter** s’ouvre et prévient que se connecter créerait un nouveau compte.

Si un modérateur a fermé votre compte, vous pouvez toujours le voir et supprimer ce qu’il contient. Vous ne pouvez plus publier ni donner d’avis. La page des conditions indique comment contester cette décision.

Dans le terminal : `modelshot marketplace account`, `modelshot marketplace withdraw NAME VERSION` et `modelshot marketplace delete-account`.

### Publier un benchmark

Publier met l’un de vos benchmarks dans la marketplace, où chacun peut lire toutes les questions et toutes les réponses, le télécharger et donner son avis.

Rien ne quitte cet ordinateur avant que vous choisissiez **Publier** à la fin.

> Les copies que d’autres ont téléchargées leur restent. Relisez encore une fois vos questions avant de publier, et cherchez des noms, des adresses et du texte qui appartient à votre employeur ou à des clients.

1. Enregistrez le benchmark dans [votre bibliothèque](#your-library).
2. Sur la page **Marketplace**, choisissez **Publier un benchmark**, et prenez-le dans la liste. **Publier dans la marketplace…** sous **Partager une copie** d’un benchmark mène au même formulaire.
3. Décrivez-le. La recherche porte sur le titre, sur la phrase qui dit ce qu’il teste et sur les sujets.
4. Choisissez ce que les autres peuvent en faire, cochez les deux cases et choisissez **Publier**.

| Champ | Ce qu’il accepte |
| --- | --- |
| **Titre** | De 3 à 80 caractères, sans espaces au début ni à la fin. Aucun autre benchmark ne peut avoir le même. |
| **Ce qu’il teste, en une ou deux phrases** | De 20 à 280 caractères |
| **Sujets, séparés par des virgules** | De 1 à 5, comme `math, everyday life` |
| **Langue des questions** | La langue dans laquelle elles sont écrites. Au départ, c’est l’anglais, et on peut filtrer d’après elle. |
| **Auteur, visible par tout le monde** | Un nom de votre choix. Votre nom GitHub apparaît dans tous les cas comme celui de la personne qui publie. |
| **Ce que les autres peuvent en faire** | Les conditions de réutilisation. Voir [les cinq que vous pouvez choisir](#share-your-own-benchmark). |
| **Nom** et **Version** | Des lettres sans accents, des chiffres, des traits d’union, des tirets bas et des points. Le nom vous appartient une fois publié. |

**Regardez d’abord ceci** énumère les adresses e-mail, les chemins personnels et les textes qui ressemblent à une clé. Une clé empêche la publication. C’est aussi le cas d’une clé API que vous avez saisie depuis le démarrage de Modelshot, quelle que soit sa forme. Le reste, c’est à vous d’en juger. Aucune vérification ne trouve tout.

Si le benchmark nomme un autre auteur ou d’autres conditions, ces crédits restent dans le fichier, et le formulaire le dit. Ne cochez **C’est mon propre travail** que si le nom précédent est aussi le vôtre.

Tant qu’une personne n’a pas approuvé l’un de vos benchmarks, tout ce que vous envoyez attend, trois versions au plus à la fois. Vous trouvez la réponse dans **Votre compte**. Ensuite, les nouveaux apparaissent tout de suite, sauf si un modérateur a déjà dû masquer quelque chose de vous ou les mêmes questions.

Une version publiée ne change jamais. Pour la corriger, publiez-la de nouveau sous le même nom avec un numéro de version plus élevé, comme 1.1 après 1.0. Un compte peut publier 10 versions par jour et avoir 10 Mo en tout, et un seul fichier peut avoir 1 Mo.

Dans le terminal : `modelshot marketplace prepare` écrit le fichier et `modelshot marketplace publish` l’envoie. Voir [Commandes du compte de la marketplace](#marketplace-account-commands).

### Donner un avis sur un benchmark partagé

Donnez à un benchmark d’une à cinq étoiles, et dites en quelques mots ce qui était bon ou faux. Votre avis aide les autres à choisir, et il est public avec votre nom GitHub.

Ouvrez un benchmark sur la page **Marketplace** et descendez jusqu’à **Avis**. Choisissez les étoiles, écrivez si vous voulez un commentaire de 500 caractères au maximum, et choisissez **Publier mon avis**. Vous pouvez le modifier à tout moment. **Supprimer…** demande encore une fois confirmation avant de le supprimer.

- Ne donnez un avis que sur des benchmarks que vous avez utilisés. Les étoiles portent sur les questions, pas sur le modèle qui y a répondu.
- Vous ne pouvez pas donner un avis sur votre propre benchmark.
- Votre compte GitHub doit avoir au moins 30 jours.
- Un modérateur peut masquer un commentaire qui enfreint les conditions. Vous en voyez la raison à sa place, et dans **Votre compte**.

La liste des benchmarks montre un nouvel avis au bout d’environ dix minutes. **Les mieux notés** tient aussi compte du nombre d’avis, un seul avis à cinq étoiles pèse donc moins que beaucoup de bons avis.

Les avis sont des opinions. Lisez vous-même les questions avant de vous fier à un score.

Dans le terminal : `modelshot marketplace rate`, `modelshot marketplace unrate` et `modelshot marketplace ratings`.

### Signaler un benchmark partagé

Prévenez les modérateurs d’une réponse fausse, d’un travail copié, de données privées ou d’un contenu nuisible. Vous pouvez le faire sans compte, et la personne qui a publié le benchmark n’apprend pas qui l’a signalé.

Ouvrez le benchmark sur la page **Marketplace**, choisissez **Signaler un problème** à la fin, prenez la raison et écrivez ce qui ne va pas. Nommez la question, pour qu’on puisse la trouver. **Envoyer le signalement** est disponible à partir de 10 caractères.

Si vous êtes connecté, votre signalement porte votre nom GitHub, que seuls les modérateurs voient. Décochez **L’envoyer avec mon nom GitHub** pour ne pas l’indiquer. Vous pouvez supprimer un signalement à votre nom dans **Votre compte**. Un signalement sans nom ne peut pas être supprimé, car personne ne peut savoir qu’il est de vous.

Une personne lit chaque signalement. Un signalement qui a reçu une réponse est supprimé 90 jours plus tard.

Une liste à vous n’a pas ce bouton, prévenez donc la personne qui la tient.

Dans le terminal : `modelshot marketplace report` et `modelshot marketplace unreport`.

### Page Modération

Les modérateurs lisent les nouveaux benchmarks avant leur parution, et répondent aux signalements des autres. Personne d’autre ne voit cette page.

Choisissez **Modération** dans **Votre compte**. La page a deux listes.

**En attente d’approbation** contient tout ce qui vient de comptes sans benchmark approuvé. Les envois suivants d’un compte n’attendent ici que si un modérateur a déjà dû masquer quelque chose de lui, ou les mêmes questions. **Lire toutes les questions** ouvre le benchmark, et c’est seulement après que vous pouvez choisir **Approuver**. Cela publie exactement le fichier que vous avez lu. Si la personne qui l’a envoyé l’a modifié entre-temps, la page le dit et vous le relisez. Vous ne pouvez pas en approuver un dont le titre ou les questions figurent déjà dans un autre benchmark public. **Refuser…** demande la raison, et Modelshot ne permet pas de revenir sur cette décision.

**Signalements** contient les signalements ouverts, réunis quand ils concernent la même version. **Masquer…** retire le benchmark de la marketplace et clôt les signalements ouverts sur ce qui est masqué. Choisissez **Masquer toutes les versions** si le problème se trouve dans toutes. **Clore les signalements** y répond et ne change rien d’autre.

Modelshot ne permet pas de revenir sur cette décision. Un benchmark masqué ne revient que si la personne qui l’a publié envoie une version corrigée et que vous l’approuvez.

**Masquer…** à côté d’un avis dans la marketplace masque cet avis. Modelshot ne permet pas non plus de revenir là-dessus.

Une raison a au moins 10 caractères, et la personne concernée la lit. Dites ce qui ne va pas et ce qui le corrigerait.

**Fermer le compte…** masque tout ce qu’un compte a publié et tous ses avis, et clôt les signalements ouverts à son sujet. Cette personne ne peut plus participer. Modelshot ne permet pas de revenir sur cette décision. Réservez cela aux abus répétés ou graves. Vous ne pouvez pas fermer votre propre compte ici.

Dans le terminal : `modelshot marketplace moderate`, avec `list`, `read`, `approve`, `hide`, `ratings`, `hide-rating`, `close-reports` et `close-account`.

## Écrire votre propre benchmark

Vous écrivez des questions dont vous connaissez les bonnes réponses. Modelshot les pose, vérifie chaque réponse, et repose les mêmes questions chaque fois que vous voulez savoir si un modèle répond toujours aussi bien.

Une question et sa réponse suffisent. Tout le reste a une valeur qui convient, et vous pouvez la changer plus tard. [Éditeur de benchmark](#benchmark-editor) vous guide pas à pas dans un premier benchmark.

### Nouveau benchmark

La première page demande comment vous pouvez savoir si une réponse est juste. Votre choix ouvre un formulaire adapté, ou une page qui reprend des questions que vous avez déjà. Rien n’est encore enregistré ni envoyé.

Vous y arrivez avec **Nouveau benchmark** sur la page [Benchmarks](#benchmarks-page). Trois autres chemins y mènent aussi : **Écrire un nouveau benchmark** sous **Le vôtre** dans un nouvel instantané, **Écrire vos propres questions** sur une page **Instantanés** vide ou parmi les [Premiers pas](#first-steps) encore à faire, et **Nouveau benchmark** dans [Tout retrouver](#find-anything).

Sous **Comment savoir si une réponse est juste ?** se trouvent trois choix :

| Choix | Prenez-le quand | Comment les réponses sont vérifiées |
| --- | --- | --- |
| **Chaque question a une seule réponse courte** | La réponse est un mot, un nombre ou une lettre, comme `Paris`, `85` ou `B` | **Réponse courte** |
| **Je jugerai les réponses moi-même** | Vous demandez une dissertation, un résumé, une traduction ou un e-mail | **Jugée par moi** |
| **La réponse est constituée de données JSON** | Un autre programme lira la réponse, ou vous voulez plusieurs valeurs à la fois | **Champs JSON** |

Si vous hésitez, prenez le premier. C’est celui qui demande le moins de travail, car Modelshot vérifie chaque réponse pour vous.

Ce choix détermine seulement comment la première question est vérifiée. Chaque question peut ensuite être vérifiée à sa façon, avec [Comment vérifier la réponse](#how-to-check-the-reply). Vous y trouvez aussi une quatrième façon, **Texte exact**.

Sous **Ou partez de quelque chose de déjà prêt** se trouvent deux autres choix :

| Choix | Ce qui s’ouvre |
| --- | --- |
| **Coller des questions depuis un tableur** | Une page pour deux colonnes, la question et sa réponse, ou pour un fichier CSV. Voir [Questions issues d’un tableur](#questions-from-a-spreadsheet). Les questions sont vérifiées comme une réponse courte. |
| **Modifier un exemple tout prêt** | Un benchmark du nom de **Everyday questions**, avec trois questions en anglais et leurs réponses. Lisez-les, remplacez-les par les vôtres, ou enregistrez-les telles quelles pour voir comment cela fonctionne. |

Pour coller des questions que vous voulez juger vous-même, choisissez d’abord **Je jugerai les réponses moi-même**, puis **Coller depuis un tableur** dans le formulaire qui s’ouvre. La seconde colonne est alors ce que doit faire une bonne réponse.

**Retour** mène à la liste des benchmarks. Si vous avez un brouillon qui n’est pas encore enregistré, il apparaît à la place de cette page. Enregistrez-le ou quittez-le avant d’en commencer un autre.

Dans le terminal, `modelshot benchmark new --out quiz.json` écrit une feuille de questions que vous remplissez avec votre propre éditeur de texte.

### Éditeur de benchmark

Le formulaire où vous écrivez un benchmark : son nom, ses questions avec leurs réponses, et la façon dont chaque réponse est vérifiée. Rien n’est envoyé à un modèle à partir d’ici.

Suivez ces étapes une fois avec l’exemple. Elles ne coûtent rien.

1. Sur la page **Benchmarks**, choisissez **Nouveau benchmark**, puis **Chaque question a une seule réponse courte**.
2. Saisissez un **Nom**, par exemple `Delivery desk`.
3. Dans **Question**, collez le premier texte ci-dessous. Dans **Bonne réponse**, saisissez `Wednesday`.
4. Dans **Essayer une réponse**, saisissez `The answer is: wednesday.` Vous lisez **Juste. Elle obtient tous les points.**
5. Choisissez **Ajouter une question**. Collez le second texte ci-dessous, et saisissez `135` comme bonne réponse.
6. Choisissez **Enregistrer le benchmark**. S’il manque quelque chose, la page [dit quoi et vous y mène](#save-a-benchmark).
7. Choisissez **Utiliser pour un instantané**. Prenez **Simulation** comme fournisseur et **Toutes correctes** sous **Réponses simulées**. Choisissez ensuite **Prendre l’instantané**. C’est gratuit et rien n’est envoyé. Toutes les réponses sont justes, car la simulation copie les vôtres. Cela prouve que le benchmark fonctionne, pas que vos réponses sont justes.
8. Pour mesurer un modèle réel, prenez un autre instantané avec un autre [fournisseur](#provider). Vous voyez les questions avant que quoi que ce soit soit envoyé.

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

La page s’appelle **Nouveau benchmark** quand vous en écrivez un nouveau, et **Modifier le benchmark** quand vous en changez un que vous avez déjà. Elle a ces parties :

| Partie | Ce qu’elle fait |
| --- | --- |
| **Nom** | Nomme le benchmark dans votre bibliothèque, dans un nouvel instantané et dans les résultats. |
| **Questions** | Une ligne pour chaque question. Choisissez une ligne pour l’ouvrir ou la fermer. Son nom est la première ligne de la question. |
| **Monter** | La flèche sur une ligne déplace la question d’une place vers le haut. Un instantané pose les questions dans cet ordre. |
| **Supprimer** | La croix sur une ligne retire la question. **Annuler la suppression** sous la liste la remet à sa place. Vous pouvez en annuler plusieurs, en commençant par la dernière. |
| **Ajouter une question** | Ajoute une question vide à la fin et l’ouvre. Elle est vérifiée comme la question précédente. |
| **Coller depuis un tableur** | Ajoute [beaucoup de questions à la fois](#questions-from-a-spreadsheet). |
| **Plus d’options** | Contient [Version et crédits](#version-and-credits) et [plusieurs variantes d’une question](#several-versions-of-a-question). |

Un nom dans le fichier peut avoir des lettres de A à Z, des chiffres, des traits d’union, des tirets bas et des points, 64 au maximum en tout. Vous pouvez saisir n’importe quel nom. S’il doit être écrit autrement, la ligne en dessous montre comment, par exemple **Le nom affiché sera « Historia-de-Espana ».** pour `Historia de España`.

Quand vous modifiez un benchmark qui a au moins deux questions, chaque ligne a une case. Seules les questions cochées entrent dans la nouvelle version. **Tout sélectionner** et **Tout désélectionner** changent toutes les cases, et le nombre à côté, comme **3 sur 3 sélectionnées**, montre le résultat. Une question qui n’est pas cochée reste dans le brouillon, et ses erreurs ne sont pas cherchées. Un message indique combien de questions la nouvelle version laisse de côté. La version précédente garde toutes les questions.

Un benchmark contient jusqu’à 50 questions. À 50, les boutons qui en ajoutent disparaissent.

Combien vous en faut-il ? Chaque question a le même poids : avec 2 questions, un échec coûte la moitié du score, et avec 20, il coûte 5 points sur 100. Quand vous [comparez deux instantanés](#how-sure-a-comparison-is), moins de 6 questions ne peuvent jamais montrer qu’il est peu probable qu’un écart soit dû au hasard. Il en faut au moins 12 pour obtenir une fourchette pour cet écart. Prévoyez-en donc 12 ou plus.

> Un brouillon n’est pas enregistré tant que vous n’avez pas enregistré le benchmark. Vous pouvez visiter d’autres pages et il reste là, mais il est perdu quand Modelshot se ferme. Si vous choisissez **Retour** avec des modifications non enregistrées, vous lisez **Quitter sans enregistrer ? Ce que vous avez écrit sera perdu.** Choisissez **Continuer à écrire** pour poursuivre, ou **Supprimer le brouillon** pour y renoncer. Si vous fermez la fenêtre, Modelshot le demande aussi. Voir [Fermeture de Modelshot](#closing-modelshot).

Dans le terminal, `modelshot benchmark edit NAME --out quiz.json` écrit les questions dans une feuille à modifier avec votre propre éditeur de texte, et `modelshot benchmark save quiz.json` l’enregistre.

### Question et réponse

Chaque question a un texte que le modèle lit, la bonne réponse que vous connaissez, et une remarque pour vous qui dit pourquoi elle est juste. Le modèle ne reçoit jamais les deux dernières.

**Question** est tout ce que le modèle reçoit, avec un [prompt système](#system-prompt) si vous en avez fixé un. Le modèle ne sait rien de vous, de vos autres questions ni des exécutions précédentes. Une bonne question :

- Donne tous les faits nécessaires, avec leurs unités.
- A une seule bonne réponse, que vous avez vérifiée vous-même.
- Dit comment arrondir, que faire en cas d’égalité, et sous quelle forme écrire la réponse.
- Ressemble au travail que vous voulez confier au modèle.
- Est assez difficile pour que certains modèles échouent. Si toutes les réponses sont justes, un meilleur modèle ne peut pas le montrer.

Par exemple, `When does the parcel arrive?` est faible, car le modèle ne sait pas quand le colis est parti. À `A parcel leaves on Friday and arrives 3 working days later. On which weekday does it arrive?`, on peut répondre.

Le nom du second champ dépend de [la façon dont la réponse est vérifiée](#how-to-check-the-reply) :

| Champ | Utilisé avec | Ce qu’il faut saisir |
| --- | --- | --- |
| **Bonne réponse** | **Réponse courte** | Seulement la réponse, sur une ligne, comme `Wednesday` ou `135` |
| **Texte exact** | **Texte exact** | La réponse entière, lettre pour lettre |
| **Bonne réponse, en JSON** | **Champs JSON** | Un objet JSON, comme `{"city": "Paris"}` |
| **Exemple de bonne réponse, pour comparer (facultatif)** | **Jugée par moi** | Un exemple qui aide la personne qui juge |

Modelshot compare chaque réponse à ce texte, sauf dans le dernier cas, où une personne décide. Si le texte est faux, des réponses justes ont l’air fausses, et Modelshot ne peut pas le remarquer. Faites le calcul deux fois, ou demandez à une autre personne.

**Pourquoi elle est juste (facultatif)** est une remarque, comme `Monday is day 1, Tuesday is day 2, Wednesday is day 3.` Les résultats la montrent sous la réponse attendue. Des mois plus tard, vous voyez ainsi pourquoi une réponse a échoué sans résoudre de nouveau la question. Si vous laissez ce champ vide, **L’auteur n’a pas donné d’explication.** y figure.

Une question peut avoir jusqu’à 96 Kio, une réponse jusqu’à 8 Kio et une remarque jusqu’à 4 Kio. Un Kio fait 1 024 octets. Une lettre simple prend un octet et une lettre accentuée deux, 96 Kio font donc environ 98 000 lettres simples. Deux questions d’un benchmark ne peuvent pas être identiques.

> Quand vous lancez le benchmark, chaque question va au fournisseur que vous choisissez. La réponse et la remarque restent sur votre ordinateur, mais toute personne qui obtient le fichier du benchmark, un instantané pris avec lui ou un rapport complet de cet instantané peut les lire. N’y mettez ni noms, ni mots de passe, ni autres données privées.

Il y a une exception. Le [juge IA](#ai-judge), que vous lancez vous-même depuis la ligne de commande, envoie la question, la réponse du modèle, votre réponse et les critères au modèle qui juge.

Dans le terminal, la feuille de questions a les champs `question`, `answer` et `explanation`. Voir [Commandes des benchmarks](#benchmark-commands).

### Comment vérifier la réponse

Détermine comment une réponse du modèle est comparée à la vôtre. Il y a quatre façons : une réponse courte, le texte exact, des champs de données ou votre propre jugement. Chaque question peut avoir la sienne.

| Choix | Convient pour | Points |
| --- | --- | --- |
| **Réponse courte** | Un mot, un nombre ou une lettre, même après une longue explication | 1 ou aucun |
| **Texte exact** | Un code ou une formule fixe, quand la forme elle-même est le test | 1 ou aucun |
| **Champs JSON** | Plusieurs valeurs à la fois | 1 pour la forme et 1 pour chaque valeur juste |
| **Jugée par moi** | Des dissertations, des résumés, des traductions et d’autres textes libres | 1 pour chaque critère que vous indiquez |

Les points d’une question sont divisés par le nombre de points possibles, chaque question a donc le même poids. Un nouveau benchmark commence avec la façon que vous avez choisie sur la [première page](#new-benchmark), et une nouvelle question avec celle de la question précédente. Testez votre choix avec [Essayer une réponse](#try-an-answer).

**Réponse courte** cherche dans la réponse du modèle le dernier `The answer is` ou `The final answer is`, avec ou sans deux-points, et lit la première ligne de texte qui suit. Si ces mots manquent, la première ligne de la réponse doit être la réponse attendue et rien d’autre.

| Bonne réponse | Réponse du modèle | Résultat |
| --- | --- | --- |
| `Paris` | `It lies on the Seine. The answer is: paris.` | Juste |
| `Paris` | `Paris` | Juste |
| `Paris` | `The answer is: **Paris**` | Juste |
| `Paris` | `**The answer is:** Paris` | Aucun point, les signes du gras entourent les mauvais mots |
| `Paris` | `The capital is Paris` | Aucun point, la réponse n’est pas seule |
| `Paris` | `The answer is: Paris, France` | Aucun point, il y a un mot de plus |
| `85` | `The answer is: 85.0` | Juste, les nombres sont égaux |
| `85` | `The answer is: 85 minutes` | Aucun point, il y a une unité |
| `1000` | `The answer is: 1,000` | Aucun point, écrivez les nombres sans séparateur |
| `10.5` | `The answer is: 10,5` | Aucun point, le signe décimal diffère |
| `B` | `The answer is: (B)` | Juste |
| `Velázquez` | `The answer is: Velazquez` | Aucun point, l’accent manque |

Les majuscules, un point final, les signes du gras autour de la réponse et un espace après une virgule ne comptent pas. Dans `The answer is`, le T majuscule compte. Dites dans votre question quelle unité, quelle langue et quel signe décimal vous attendez.

**Demander au modèle de terminer par « The answer is: … »** ajoute une ligne après votre question : `End your reply with one line in this form: The answer is: X`. Le modèle sait alors où mettre sa réponse, et peut s’expliquer avant. Laissez la case cochée, sauf si votre question demande déjà cela. La ligne fait partie de la question, elle est donc envoyée, enregistrée et montrée dans l’aperçu. Elle est en anglais, même quand votre question ne l’est pas. La case est cochée dans une nouvelle question, et aussi dans une question que vous faites passer d’une autre façon à **Réponse courte**.

**Texte exact** exige les mêmes caractères et rien d’autre, avec les mêmes majuscules, espaces et sauts de ligne. Pour `Wednesday`, la réponse `Wednesday` est juste. `wednesday`, `Wednesday.`, `"Wednesday"` et `It is Wednesday` n’obtiennent rien. Terminez votre question par une phrase comme `Reply with the weekday and nothing else.` Si votre texte commence ou finit par un espace ou une ligne vide, un message le dit, car la réponse du modèle doit les avoir aussi.

**Champs JSON** est fait pour les données. JSON est une façon d’écrire des valeurs nommées entre accolades, et chaque valeur nommée est un champ. Si la réponse est `{"chairs": 3, "total": 135}`, une réponse du modèle peut obtenir 3 points :

| Réponse du modèle | Points | Pourquoi |
| --- | --- | --- |
| `{"total": 135, "chairs": 3}` | 3 sur 3 | L’ordre ne compte pas |
| `{"chairs": 3, "total": 120}` | 2 sur 3 | Une valeur est fausse |
| `{"chairs": 3, "total": "135"}` | 2 sur 3 | Un nombre entre guillemets est du texte, pas un nombre |
| `{"chairs": 3, "total": 135.0}` | 2 sur 3 | `135` et `135.0` comptent comme différents |
| `{"chairs": 3, "total": 135, "currency": "EUR"}` | 2 sur 3 | La forme a un champ de trop |
| `{"chairs": 3}` | 1 sur 3 | La forme et une valeur sont perdues |
| `The order is {"chairs": 3, "total": 135}` | 0 sur 3 | Il y a du texte autour de l’objet |

Trois accents graves autour de l’objet, que beaucoup de modèles ajoutent, font aussi perdre tous les points. Nommez donc les champs dans votre question et terminez-la par `Return only the JSON object, without a code block.` Le texte d’une valeur doit correspondre lettre pour lettre, majuscules comprises, et l’ordre à l’intérieur d’une liste compte. Votre réponse a besoin de 1 à 12 champs. Leurs noms peuvent avoir jusqu’à 64 lettres de A à Z, chiffres, traits d’union, tirets bas et points.

**Jugée par moi** ne donne pas de score à elle seule. Modelshot recueille les réponses, et vous notez ensuite chacune avec [Évaluer une réponse](#review-an-answer), ou avec le [juge IA](#ai-judge) depuis la ligne de commande. D’ici là, la réponse n’a pas de note et est exclue de la moyenne. Sous **Ce que doit faire une bonne réponse**, écrivez un critère dans chaque champ, comme `Names the two causes` ou `Has fewer than 100 words`. **Ajouter un autre critère** ajoute un champ, jusqu’à 12, et la croix en retire un. Chaque critère peut avoir jusqu’à 1 Kio. Écrivez des critères auxquels on peut répondre par oui ou par non, pour que deux personnes arrivent au même résultat.

Dans le terminal, le champ `rule` de la feuille de questions l’indique, avec `short`, `exact`, `json` ou `written`. `modelshot benchmark new --rule exact --out quiz.json` écrit une feuille avec cette règle. Avec `--from FILE`, il fixe la règle pour toutes les questions du fichier.

### Essayer une réponse

Saisissez ce qu’un modèle pourrait répondre, et voyez tout de suite si cela compterait comme juste. La vérification est la même que dans une exécution réelle. Rien n’est envoyé, et ce que vous saisissez ici n’est pas enregistré.

Ce champ existe pour chaque question que Modelshot vérifie lui-même. Il est absent avec **Jugée par moi**. Le résultat apparaît quand votre propre réponse et celle que vous essayez sont toutes deux remplies.

| Message | Ce qu’il signifie |
| --- | --- |
| **Juste. Elle obtient tous les points.** | Cette réponse obtient tous les points possibles. |
| **Aucun point. La réponse finale est différente.** | Modelshot a lu une réponse qui n’est pas la vôtre. Cherchez une unité, un second mot, un accent manquant, des signes du gras autour des mauvais mots ou une minuscule au début de `The answer is`. |
| **Aucun point. Le modèle doit donner uniquement la réponse, ou terminer par « The answer is: … ».** | La réponse est une phrase, et Modelshot ne peut pas savoir quelle partie est la réponse. |
| **Aucun point. Le texte diffère, espaces et signes compris.** | Avec **Texte exact**, chaque caractère compte. |
| **Aucun point. Il faut un seul objet JSON avec exactement ces champs.** | Avec **Champs JSON**, il y a un autre texte, ou un champ manque ou est en trop. |
| **2/3 points. total devrait valoir 135.** | Avec **Champs JSON**, cette valeur diffère. Les autres obtiennent leurs points. |

Voir [Comment vérifier la réponse](#how-to-check-the-reply) pour les points de chaque façon.

Ne testez pas seulement la réponse parfaite. Par exemple :

- Votre propre réponse avec une phrase complète autour.
- La réponse avec son unité, ou sans son accent.
- Une réponse fausse qui lui ressemble. Elle doit échouer.

Si une bonne réponse n’obtient aucun point, changez la question pour qu’elle demande une forme plus claire, ou prenez une autre façon de la vérifier.

Le champ contient une seule ligne. Les sauts de ligne d’un texte que vous collez deviennent des espaces. Une réponse qui continue sur une nouvelle ligne après la réponse finale peut donc échouer ici et réussir dans une exécution. Dans un benchmark avec [plusieurs variantes](#several-versions-of-a-question), votre réponse est comparée à celle de **Variante 1**.

Dans le terminal, utilisez `modelshot benchmark try FILE --question 3 --answer TEXT`.

### Sujet, niveau et ID

Des étiquettes qui classent vos questions, pour que les résultats montrent quel genre de question un modèle ne réussit pas. Elles ne sont pas envoyées au modèle et ne changent pas la façon de vérifier une réponse.

Ouvrez **Sujet, niveau et ID** à la fin d’une question. Vous pouvez tout laisser tel quel. Cela devient utile quand un benchmark contient des questions de genres différents.

| Champ | À quoi il sert | Au départ |
| --- | --- | --- |
| **Sujet** | Le thème, comme `history`. Les résultats montrent le score et les écarts de chaque sujet. | `general` |
| **Compétence** | Ce que la question demande de faire au modèle, comme `dates`. [Scores par compétence](#scores-by-skill) montre une ligne pour chaque sujet et chaque compétence réunis. | `general` |
| **ID** | Un nom pour cette seule question dans le fichier du benchmark et dans l’aperçu. Deux questions ne peuvent pas avoir le même. | `question-1`, `question-2` et ainsi de suite |
| **Niveau** | La difficulté que vous lui donnez : 1 pour facile, 2 pour moyenne, 3 pour difficile. | 2 |

Donnez le même sujet aux questions qui vont ensemble, écrit chaque fois de la même façon. Deux ou trois sujets avec plusieurs questions chacun en disent plus que dix sujets avec une seule.

Personne ne vérifie le niveau. Une question de niveau 3 vaut autant qu’une question de niveau 1. Dans un benchmark avec [plusieurs variantes de chaque question](#several-versions-of-a-question), les questions qui changent et qui ont le même sujet, la même compétence et le même niveau sont comparées comme un seul ensemble.

Vous avez rarement besoin de changer un ID. Une question garde son ID quand vous modifiez le benchmark. Si vous retirez une question, une version ultérieure peut donner son ID à une autre. La liste des réponses montre la première ligne d’une question et non son ID.

Le sujet, la compétence et l’ID peuvent avoir jusqu’à 64 lettres de A à Z, chiffres, traits d’union, tirets bas et points. Vous pouvez saisir n’importe quoi. Une étiquette qui doit être écrite autrement indique comment sous le champ, par exemple **Enregistré sous la forme Historia-de-Espana.**

Dans le terminal, la feuille de questions a les champs `topic`, `skill`, `level` et `id`.

### Questions issues d’un tableur

Ajoute beaucoup de questions à la fois à partir de deux colonnes d’une feuille de calcul, ou d’un fichier CSV. Vous voyez ce qui a été compris avant tout ajout à votre benchmark.

1. Dans votre tableur, sélectionnez deux colonnes : la question et sa bonne réponse. Une troisième colonne peut dire pourquoi la réponse est juste.
2. Copiez-les, et collez-les dans le champ de cette page.
3. Regardez la liste sous **3 questions trouvées**, ou quel que soit le nombre. Elle montre les cinq premières.
4. Choisissez **Ajouter 3 questions**. Le bouton indique combien de questions seront ajoutées.

La page s’ouvre avec **Coller des questions depuis un tableur** quand vous commencez un benchmark, ou avec **Coller depuis un tableur** sous vos questions. Ce second bouton est absent dans un benchmark avec [plusieurs variantes d’une question](#several-versions-of-a-question), et un fichier CSV que vous ouvrez alors est refusé, car il n’a qu’une variante de chaque question.

**Choisir un fichier CSV…** lit un fichier au lieu de coller du texte. CSV est une forme de texte simple que tout tableur sait enregistrer. Les fichiers qui se terminent par `.csv`, `.tsv` ou `.txt` conviennent, jusqu’à 1 Mio. Si votre programme propose le CSV en UTF-8, prenez celui-là, pour que chaque accent arrive comme vous l’avez écrit. Un fichier Excel, Numbers ou OpenDocument ne peut pas être lu directement. Enregistrez-le d’abord au format CSV. Le texte du fichier apparaît dans le champ, où vous pouvez le corriger. Si vous y avez déjà saisi ou collé autre chose, ajoutez-le ou effacez-le d’abord. Jusque-là, aucun fichier n’est ouvert, car il remplacerait votre texte.

Comment les lignes sont lues :

- Une ligne de la feuille de calcul est une question. Les lignes vides sont ignorées.
- Les colonnes sont séparées par des tabulations, des virgules ou des points-virgules, suivis ou non d’un espace. S’il y a une tabulation, ce sont les tabulations qui comptent, sauf si une virgule ou un point-virgule convient nettement mieux, par exemple parce que ce signe sépare les titres, ou, dans un fichier `.csv`, parce qu’il sépare chaque ligne et que la tabulation ne le fait pas. Sans tabulation, Modelshot prend le signe qui divise le plus grand nombre de lignes en deux ou trois colonnes.
- Une cellule qui contient le signe de séparation ou un saut de ligne doit être entre guillemets doubles. Les tableurs le font pour vous.
- La première ligne est laissée de côté si ses deux premières cellules sont des titres, comme `Question` et `Answer`, `Prompt` et `Expected`, ou `Pregunta` et `Respuesta`. Si les titres placent la réponse en premier, comme `Answer` et `Question`, les deux colonnes sont échangées. Tout autre titre est pris pour une question, retirez-le donc.
- Une première colonne qui ne fait que numéroter les questions est laissée de côté. Son titre est `No`, `Nr`, `#`, `ID` ou un mot semblable, ou bien chaque cellule sous un autre titre est vide ou contient un nombre comme `1` ou `q-1`. Sans titres, elle doit compter les lignes, comme 1, 2 et 3. Vous lisez alors **La première colonne, « No », est laissée de côté. Si les questions en ont besoin, écrivez son contenu dans les questions.**
- Si une colonne avec un autre titre, comme `Topic`, se trouve avant la question et contient des textes, aucune ligne n’est prise, car Modelshot ne peut pas savoir s’ils font partie de la question. Il en va de même avec des titres comme `Input`, `Question` et `Answer`.

Les nouvelles questions sont vérifiées comme la dernière question de votre brouillon, et comme une **Réponse courte** s’il n’y en a pas. Avec **Champs JSON**, la seconde colonne doit contenir des objets JSON. Avec **Jugée par moi**, la seconde colonne est ce que doit faire une bonne réponse.

Pour les réponses courtes, **Demander au modèle de terminer par « The answer is: … »** ajoute une ligne à chaque question, Modelshot trouve donc la réponse dans un long texte. Cette case est cochée au départ. Décochez-la si vos questions le demandent déjà. Voir [Comment vérifier la réponse](#how-to-check-the-reply).

| Message | Ce qu’il signifie |
| --- | --- |
| **Chaque ligne doit contenir une question et sa réponse. Copiez les deux colonnes à la fois.** | Aucune question n’a été trouvée. Souvent, une seule colonne a été copiée. |
| **1 ligne sans question ou sans réponse est laissée de côté : « Capitale ? ».** | L’une des deux cellules est vide. Le message cite la première de ces lignes. |
| **1 ligne de plus de trois colonnes laissée de côté. Copiez seulement la question, la réponse et la raison.** | Modelshot ne devine pas quelle colonne contient la réponse. |
| **Un benchmark contient au maximum 50 questions. Les 50 premières sont ajoutées.** | Le reste est laissé de côté. Le nombre est plus petit si votre brouillon contient déjà des questions. |

L’ajout n’enregistre encore rien. Les questions se trouvent repliées dans votre liste, où vous pouvez ouvrir et modifier chacune. Si le benchmark n’a pas de nom, il reçoit le nom du fichier. Une question qui figure deux fois est ajoutée deux fois, et l’[enregistrement](#save-a-benchmark) vous dit ensuite lesquelles sont identiques. **Retour** revient sans rien ajouter et garde votre texte. Le formulaire indique alors **3 questions collées ne sont pas encore ajoutées.** Choisissez **Afficher** pour y revenir ou **Supprimer** pour y renoncer. Le benchmark n’est pas enregistré avant que vous ayez décidé. Si vous avez commencé par cette page, **Retour** demande confirmation avant que votre texte soit perdu.

Dans le terminal, `modelshot benchmark new --from FILE` lit un fichier CSV, et `modelshot benchmark new --from - --name NAME` les lignes que vous collez. Les deux enregistrent les questions dans votre bibliothèque. Avec `--out SHEET`, ils écrivent une feuille de questions que vous pouvez encore modifier.

### Plusieurs variantes d’une question

Vous permet d’écrire chaque question en trois variantes ou plus, avec d’autres données. Chaque instantané répète une variante et en pose aussi une autre, qui change. Un modèle ne peut donc pas la connaître par cœur.

Vous trouvez la case **Écrire plusieurs variantes de chaque question** sous **Plus d’options**. Elle est décochée au départ et vaut pour tout le benchmark.

| Ce qui change | Case décochée | Case cochée |
| --- | --- | --- |
| Vous écrivez pour chaque question | 1 variante | De 3 à 128 variantes |
| Un instantané pose pour chaque question | 1 variante | 2 variantes |
| Identique à chaque nouveau test | Toutes les questions | Une variante de chaque question |
| Différent à chaque nouveau test | Rien | Une autre variante de chaque question |

Laissez-la décochée pour votre premier benchmark. Il y a moins à écrire, une exécution est plus courte, et vous comparez toujours des réponses aux mêmes questions.

Cochez-la si vous mesurez souvent le même modèle et voulez savoir si un bon score vaut aussi pour des questions qu’il ne vient pas de voir. Les résultats montrent alors deux scores. [Score des questions répétées](#replay-score) est celui de la variante qui se répète, et [Score des questions nouvelles](#fresh-score) celui de la variante qui change. En contrepartie, il y a plus à écrire et deux fois plus de requêtes : 10 questions en posent 20 dans chaque instantané.

Quand vous cochez la case, votre texte devient **Variante 1**, et chaque question reçoit deux autres variantes vides. **Ajouter une variante** en ajoute une. **Supprimer la variante** en retire une tout de suite, sans moyen de la récupérer, et est absent tant qu’une question n’en a que 3. Chaque variante a sa propre question, sa réponse et sa remarque. La façon de vérifier la réponse, les critères pour un juge, le sujet, la compétence, le niveau et l’ID sont communs. Avec **Champs JSON**, toutes les variantes ont besoin des mêmes noms de champs.

Changez les données et gardez la tâche. Par exemple, avec la question sur le colis qui arrive 3 jours ouvrés plus tard :

| Variante | Le colis part le | Bonne réponse |
| --- | --- | --- |
| **Variante 1** | Vendredi | `Wednesday` |
| **Variante 2** | Lundi | `Thursday` |
| **Variante 3** | Jeudi | `Tuesday` |

Gardez les variantes aussi difficiles les unes que les autres. Si l’une est plus difficile, le score bouge sans que le modèle ait changé, et Modelshot ne peut pas le remarquer.

La [graine](#seed) du premier instantané décide quelle variante se répète. Ce n’est pas toujours **Variante 1**. Un [nouveau test](#recheck) la pose encore, et choisit une variante changeante que l’instantané précédent n’a pas posée. Avec 3 variantes, celle qui change alterne entre les deux autres. Écrivez-en davantage pour une longue série.

Si vous décochez de nouveau la case, seule **Variante 1** de chaque question est enregistrée. Les autres variantes restent dans le brouillon jusqu’à ce que vous enregistriez ou quittiez, au cas où vous changeriez d’avis.

Dans le terminal, `modelshot benchmark new --rotating --out quiz.json` écrit une feuille de questions avec des variantes.

### Version et crédits

Un numéro de version qui distingue deux états de votre benchmark, et quatre courtes remarques sur la personne qui a écrit ses questions et sur leur origine. Vous n’en avez pas besoin pour un premier essai.

Ouvrez **Plus d’options** sous les questions pour les voir.

**Version** est importante après une modification. Un score n’a de sens qu’avec les questions dont il est issu, chaque modification enregistrée reçoit donc sa propre version. Un nouveau benchmark commence par `1`. Quand vous en [modifiez](#preview-a-benchmark) un, Modelshot indique la prochaine qui est libre dans votre bibliothèque : `2` après `1`, `1.10` après `1.9` et `beta-2` après `beta`. Vous pouvez en saisir une autre. Elle peut avoir jusqu’à 64 lettres de A à Z, chiffres, traits d’union, tirets bas et points. Si elle doit être écrite autrement, la ligne en dessous indique **Écrite sous la forme** et montre comment.

Les quatre remarques restent avec le benchmark, y compris quand vous le partagez :

| Champ | Ce qu’il faut écrire | Au départ |
| --- | --- | --- |
| **Auteur** | Qui a écrit les questions. Nommez aussi le premier auteur si vous avez copié quelque chose. | `Local author` |
| **D’où viennent les questions** | Un livre, un examen ou une adresse web, ou que vous les avez écrites vous-même | `Original` |
| **Conditions de réutilisation** | Ce que les autres peuvent en faire, comme `Private` ou le nom d’une licence comme `CC BY 4.0` | `Private` |
| **Comment elles ont été choisies** | Pourquoi ces questions et pas d’autres, comme `The ten we get most often` | `Manual` |

Elles ne changent rien à la façon dont un modèle est testé. Remplissez-les avant de partager le benchmark, et de préférence avant le premier instantané. Elles vous aident aussi quand vous ouvrez le fichier un an plus tard.

**Conditions de réutilisation** est une remarque, pas un verrou. Elle n’arrête aucune des personnes qui ont le fichier. Modelshot ne peut pas savoir si vous avez le droit de partager un texte, vérifiez-le donc vous-même.

Quand vous modifiez un benchmark, les trois premières remarques restent. **Comment elles ont été choisies** devient `Manual selection or edit from SHA-256` suivi d’un long code. Ce code est la somme de contrôle de la version dont vous êtes parti, une personne qui le lit peut donc voir d’où vient la vôtre. Vous pouvez compléter ce texte ou écrire autre chose.

Aucune des quatre ne peut être vide, et chacune peut avoir jusqu’à 4 096 octets, soit à peu près autant de lettres. Elles ne contiennent pas de sauts de ligne. Un saut que vous collez devient un espace. L’[aperçu](#preview-a-benchmark) montre l’auteur et les conditions sous le nom, et les deux autres sous **Source et vérification**.

Cette partie contient aussi la case pour [plusieurs variantes d’une question](#several-versions-of-a-question). C’est autre chose : elle permet d’écrire une même question de différentes façons à l’intérieur du même benchmark.

Dans le terminal, la feuille de questions a les champs `version`, `author`, `source`, `license` et `selection`.

### Enregistrer un benchmark

Vérifie ce que vous avez écrit et garde le benchmark dans votre bibliothèque sur cet ordinateur. Rien n’est envoyé. S’il manque quelque chose, Modelshot dit ce que c’est et vous y mène.

Le bouton en haut de la page est **Enregistrer le benchmark** pour un nouveau benchmark et **Enregistrer la nouvelle version** quand vous en modifiez un. Si tout est là, l’[aperçu](#preview-a-benchmark) du benchmark terminé s’ouvre avec le message **Enregistré dans votre bibliothèque.** De là, vous pouvez l’utiliser dans un nouvel instantané.

S’il manque quelque chose, une ligne en haut indique combien de choses manquent et nomme la première. Par exemple : **Il reste 3 choses à régler avant l’enregistrement. Nom : Donnez un nom au benchmark.** Chaque champ à compléter a un contour rouge avec un message en dessous, et sa question a un signe d’avertissement dans la liste. Le premier d’entre eux est prêt pour la saisie. Quand il est correct, son message disparaît, et **Y aller** mène au suivant. Choisissez ensuite de nouveau le bouton.

| Message | Ce qu’il faut faire |
| --- | --- |
| **Donnez un nom au benchmark.** | Saisissez un nom. |
| **Utilisez au moins une lettre de A à Z ou un chiffre.** | Un nom, un sujet, une compétence ou un ID n’a que des signes ou des lettres que le fichier ne peut pas contenir. Ajoutez une lettre simple ou un chiffre. |
| **Écrivez la question.** | Une question est vide. Remplissez-la, ou retirez-la. |
| **Même contenu que la question 1.** | Deux questions sont identiques. Modifiez-en une ou retirez-la. |
| **Cette variante en répète une autre de la même question.** | Changez les données dans l’une des variantes. |
| **Ajoutez la bonne réponse.** | Seule une question que vous jugez vous-même peut s’en passer. |
| **Ceci ne peut pas être vérifié comme réponse courte. Écrivez la réponse sur une seule ligne.** | La réponse contient un saut de ligne, ou seulement des signes que la vérification enlève ou trouve dans une réponse vide. Raccourcissez-la, ou utilisez une autre [façon de vérifier la réponse](#how-to-check-the-reply). |
| **2 questions collées ne sont pas encore ajoutées.** | Vous avez quitté la page [Questions issues d’un tableur](#questions-from-a-spreadsheet) sans les ajouter. **Afficher** y revient. **Supprimer** y renonce. |
| **Écrivez la réponse en JSON, par exemple {"city": "Paris"}.** | Vérifiez les accolades, les guillemets et les virgules. |
| **Utilisez de 1 à 12 champs.** | Retirez-en quelques-uns, ou demandez-les dans une seconde question. |
| **Renommez le champ** et la suite | Un nom de champ contient un espace, un accent ou un autre signe, ou est trop long. |
| **Le nombre dans** un champ **est trop long pour être comparé exactement. Mettez-le entre guillemets.** | Écrivez-le comme du texte, et demandez aussi du texte au modèle. |
| **Utilisez les mêmes noms de champs dans chaque variante.** | Comparez-les à ceux de **Variante 1**. |
| **Écrivez de 3 à 128 variantes de cette question.** | La question a trop peu ou trop de [variantes](#several-versions-of-a-question). Choisissez **Ajouter une variante**, ou retirez-en quelques-unes. |
| **Indiquez ce que doit faire une bonne réponse.** | Un critère est vide. Remplissez-le, ou retirez-le avec sa croix. |
| **La question 1 a le même ID.** | Changez l’un des deux sous [Sujet, niveau et ID](#topic-level-and-id). |
| **Sélectionnez au moins une question.** | Toutes les cases sont décochées. Cochez-en une. |
| **Un benchmark contient au maximum 50 questions. Supprimez-en quelques-unes.** | Écrivez le reste dans un second benchmark. |
| **Donnez-lui une version, par exemple 1.** | La version est vide, ou elle n’a ni lettre simple ni chiffre. |
| **Votre bibliothèque contient déjà cette version. Écrivez-en une autre.** | Un benchmark avec ce nom et cette version existe. Changez l’un des deux. |
| **Remplissez les quatre crédits, chacun sur une seule ligne.** | L’une des [quatre remarques](#version-and-credits) est vide ou dépasse 4 096 octets. |
| **Raccourcissez** et une taille | Un texte est trop long. Les tailles sont de 96 Kio pour une question, 8 Kio pour une réponse, 4 Kio pour une remarque et 1 Kio pour un critère. |

Deux autres messages peuvent figurer en rouge au-dessus de la page. **le fichier de benchmark dépasse 4 Mio** signifie que le benchmark entier contient trop de texte, soit environ quatre millions de lettres, divisez-le donc en deux. **des données qui contiennent la clé d’un fournisseur** signifie que l’une de vos clés API se trouve quelque part dans le texte. Retirez-la.

L’enregistrement écrit un fichier dans le dossier `benchmarks` de votre [dossier de données](#data-folder). Il contient les questions, les réponses, les remarques, les critères, les étiquettes et les crédits en texte lisible. Ce que vous avez saisi dans [Essayer une réponse](#try-an-answer) n’y figure pas, pas plus que les questions qui ne sont pas cochées. Un point à la fin d’une réponse courte est retiré, car la vérification l’ignore.

Une version enregistrée ne change jamais. **Enregistrer la nouvelle version** écrit un second fichier à côté du premier, même si vous n’avez rien changé. Si le formulaire d’un nouvel instantané utilisait la version précédente, il prend la nouvelle, et le message est **Enregistré dans votre bibliothèque. « Nouvel instantané » utilise maintenant cette version.** Vos instantanés gardent les questions avec lesquelles ils ont été pris.

Des instantanés pris avec deux versions ne peuvent pas être comparés, si petite que soit la modification, même s’il ne s’agit que d’un crédit. Corrigez donc vos questions avant de commencer une longue série. Voir [Deux instantanés ne peuvent pas être comparés](#two-snapshots-cannot-be-compared).

Modelshot vérifie la forme de ce que vous avez écrit. Il ne peut pas savoir qu’une réponse est fausse ou qu’une question n’est pas claire. Lisez chaque question dans l’aperçu comme si vous étiez le modèle. Pouvez-vous répondre avec le seul texte, et votre réponse est-elle celle qui figure en dessous ?

Dans le terminal, `modelshot benchmark check FILE` nomme tout ce qui manque, et `modelshot benchmark save FILE` l’enregistre.

## Paramètres et outils

### Page Paramètres

La page où vous choisissez l’apparence de Modelshot et la façon dont il s’ouvre. Elle ne change que l’application elle-même, jamais vos instantanés ni la façon d’interroger un modèle.

Pour l’ouvrir, choisissez **Paramètres** vers le bas de la barre latérale, ou appuyez sur Ctrl et `,`. Sur un Mac, appuyez sur Commande au lieu de Ctrl.

Chaque modification s’applique tout de suite et est enregistrée pour le prochain démarrage. Il n’y a pas de bouton pour enregistrer, et la note à côté du titre le dit : **Enregistrés à chaque modification**.

| Paramètre | Ce qu’il change |
| --- | --- |
| **Langue** | La langue des menus, des explications et des résultats. Voir [Langue](#language). |
| **Taille du texte** | La taille du texte et des commandes. Voir [Taille du texte](#text-size). |
| **Thème** | Des couleurs claires ou sombres. Voir [Thème](#theme). |
| **Barre latérale** | Des noms ou seulement des icônes au bord gauche. Voir [Barre latérale](#sidebar). |
| **Réduire les animations** | Si les commandes apparaissent en fondu et glissent. Voir [Réduire les animations](#reduce-motion). |
| **Page de démarrage** | La page que vous voyez après un démarrage. Voir [Page de démarrage](#first-page). |
| **Mémoriser la fenêtre** | Si la fenêtre s’ouvre avec sa dernière taille. Voir [Mémoriser la fenêtre](#remember-the-window). |
| **Visite guidée** | **Suivre la visite guidée** montre l’application sur un exemple simulé. Voir [Visite guidée](#the-tour). |
| **Premiers pas** | Affiche ou masque une courte liste pour débuter sur la page Instantanés. Voir [Premiers pas](#first-steps). |
| **Dossier de données** | Montre où se trouvent vos fichiers. **Copier le chemin** copie cet emplacement, pour que vous puissiez le coller dans un gestionnaire de fichiers ou un terminal. Voir [Dossier de données](#data-folder). |

**Rétablir les valeurs par défaut** en haut à droite ramène l’apparence et le démarrage de l’application à leur état d’origine. Voir [Rétablir les valeurs par défaut](#restore-defaults).

Le fournisseur, le modèle et les options d’une exécution ne sont pas sur cette page. Vous les choisissez dans le formulaire d’un [nouvel instantané](#new-snapshot), et **Définir par défaut** y garde certains d’entre eux. Voir [Définir par défaut](#save-defaults). Les commandes dans un terminal n’utilisent pas les paramètres de cette page.

Pendant qu’une exécution que vous avez lancée est en cours, **Paramètres** et **Outils** attendent qu’elle se termine. Vous pouvez tout de même changer la taille du texte au clavier. Une exécution planifiée ne bloque pas la page.

Si un cadre rouge indique **Ces paramètres sont valables jusqu’à la fermeture de Modelshot. Ils n’ont pas pu être enregistrés**, le reste de la ligne en donne la raison, comme un disque plein ou une autorisation manquante. Corrigez-la et changez de nouveau un paramètre quelconque.

Dans le terminal, `modelshot config` montre et change les valeurs par défaut d’une exécution. Les autres paramètres ne changent que l’apparence de la fenêtre.

### Langue

La langue que parle l’application : anglais, espagnol, français, allemand, portugais ou italien. Modelshot démarre en anglais sur tout ordinateur, quelle que soit la langue de votre système.

Pour en choisir une autre, ouvrez **Paramètres** et prenez-la dans la liste à côté de **Langue**, sous **Apparence**. Tant que vous n’avez pas d’instantané, les six langues se trouvent aussi en bas de la page **Instantanés**. Chacune porte le nom que lui donnent les personnes qui la parlent, vous trouvez donc la vôtre même si vous ne pouvez pas lire le reste de la page. Le changement est immédiat.

Elle change les menus, les boutons, les explications, les messages et la façon d’écrire les dates et les nombres. Dans un champ pour un nombre, comme **Température**, vous pouvez saisir une virgule ou un point avant les décimales. Ceci ne change pas :

- Ce qu’un modèle reçoit. Une question posée avec d’autres mots est une autre question, et vous ne pourriez plus comparer ses réponses aux précédentes.
- Les questions, les réponses, les évaluations et les noms, qui restent dans la langue où quelqu’un les a écrits.
- Les instantanés et les fichiers exportés, dont les remarques sont en anglais. Un fichier a ainsi le même sens sur tout ordinateur.

Pour interroger un modèle dans votre propre langue, [écrivez un benchmark](#new-benchmark) dans cette langue.

Dans le terminal, tout est en anglais, pour qu’un script lise les mêmes mots sur tout ordinateur. Aucune commande ne permet de le changer.

### Taille du texte

La taille du texte et des commandes à l’écran, de 80 % à 200 %. La valeur automatique choisit une taille qui convient à la hauteur de votre écran.

Agrandissez les lettres si vous devez vous pencher en avant pour les lire. Tout le reste grandit avec elles.

Choisissez-la sous **Apparence** dans **Paramètres** :

- **Automatique** est activé par défaut. Si vous décochez la case, la taille reste au nombre affiché.
- Les boutons moins et plus font passer la taille au palier de 10 % suivant. Ils désactivent aussi **Automatique**.

Vous pouvez changer la taille sur chaque page, y compris pendant une exécution :

| Pour faire ceci | Utilisez |
| --- | --- |
| Changer la taille par paliers | Maintenez Ctrl et tournez la molette de la souris, ou pincez sur un pavé tactile |
| Agrandir le texte | Ctrl et `+` |
| Réduire le texte | Ctrl et `-` |
| Revenir à **Automatique** | Ctrl et `0` |

Sur un Mac, appuyez sur Commande au lieu de Ctrl. Après chacun de ces changements, la nouvelle taille s’affiche un moment en haut de la fenêtre.

Avec **Automatique**, la taille dépend de la hauteur de l’écran dans les unités que votre système utilise. Sur un écran que votre système agrandit, ce nombre est plus petit que le nombre de pixels.

| Hauteur de l’écran | Taille |
| --- | --- |
| Moins de 800 | 110 % |
| De 800 à 1 299 | 120 % |
| De 1 300 à 1 899 | 140 % |
| 1 900 ou plus | 160 % |

C’est l’écran sur lequel la fenêtre s’est ouverte qui compte. Si vous déplacez la fenêtre vers un autre écran et que le texte n’y convient pas, choisissez vous-même une taille. Si le système n’indique pas l’écran, **Automatique** signifie 120 %.

Un grand texte demande plus de place. Dans une petite fenêtre, la barre latérale passe aux icônes, et s’il n’y a toujours pas assez de place, des barres de défilement vous permettent d’atteindre le reste de la page. Si vous préférez un grand texte et les noms dans la barre latérale, élargissez la fenêtre.

Dans le terminal, les lettres sont celles de votre terminal, il n’y a donc pas de commande pour cela.

### Thème

Détermine si Modelshot utilise des couleurs claires, des couleurs sombres ou suit le réglage de votre ordinateur. Vos fichiers et vos résultats restent les mêmes.

| Choix | Ce que vous voyez |
| --- | --- |
| **Système** | Le réglage clair ou sombre de Windows ou de macOS, même quand il change. C’est le choix par défaut. |
| **Clair** | Un texte sombre sur une page claire. |
| **Sombre** | Un texte clair sur une page sombre. |

Sous Linux, l’application ne reçoit pas le réglage du système, **Système** y signifie donc toujours des couleurs claires. Choisissez vous-même **Sombre** si vous le souhaitez.

Le changement est visible tout de suite et reste pour le prochain démarrage. Il y a trois endroits pour le faire :

- **Paramètres**, sous **Apparence**.
- **Outils**, aussi sous **Apparence**.
- La [recherche](#find-anything), où les trois s’appellent **Thème du système**, **Thème clair** et **Thème sombre**.

Dans le terminal, les couleurs sont celles de votre terminal, il n’y a donc pas de commande pour cela.

### Barre latérale

La barre latérale est la colonne au bord gauche qui mène à chaque page. Elle peut montrer des icônes avec leurs noms, ou seulement les icônes pour laisser plus de place à la page.

| Choix | Ce que vous voyez |
| --- | --- |
| **Automatique** | Des noms et des icônes tant que la fenêtre a assez de place pour les deux, et seulement des icônes dans une fenêtre étroite. C’est le choix par défaut. |
| **Icônes seules** | Toujours seulement les icônes. |

Avec **Automatique**, une plus grande [taille du texte](#text-size) et ce guide à côté de la page prennent aussi de la place. Les noms peuvent donc disparaître alors que vous n’avez pas changé la fenêtre. Élargissez la fenêtre, choisissez un texte plus petit ou fermez le guide pour les revoir.

Quand vous ne voyez que des icônes :

- Placez le pointeur sur une icône pour lire son nom.
- La liste **Récents** de vos derniers instantanés se réduit à l’instantané qui est ouvert. La [Page Instantanés](#snapshots-page) les contient toujours tous.
- Une [planification](#active-schedule) active apparaît sous la forme d’un point sur son icône.

Choisissez **Icônes seules** si vous voulez une page large pour de longues réponses et connaissez déjà les icônes.

Dans le terminal, il n’y a ni barre latérale ni commande pour elle.

### Réduire les animations

Arrête les petits mouvements de l’application, comme les interrupteurs qui glissent et les panneaux qui apparaissent en fondu. Cette option est désactivée par défaut.

Activez-la si les mouvements à l’écran vous fatiguent ou vous gênent. Les commandes changent alors d’un coup, et les carrés qui montrent la progression d’une exécution ne clignotent plus doucement.

Rien d’autre ne change. Modelshot ne lit pas le réglage semblable de votre système d’exploitation, activez donc cette option à part, même si vous utilisez déjà l’autre.

Dans le terminal, rien ne bouge, il n’y a donc pas de commande pour cela.

### Page de démarrage

La page que Modelshot montre après un démarrage. Choisissez celle où vous commencez d’habitude.

| Choix | Convient si, le plus souvent, vous voulez |
| --- | --- |
| **Instantanés** | Lire et comparer des résultats précédents. C’est le choix par défaut. |
| **Nouvel instantané** | Interroger tout de suite un modèle. Cela ouvre seulement le formulaire. Rien n’est envoyé avant que vous lanciez vous-même une exécution. |
| **Benchmarks** | Écrire ou modifier vos propres questions. |

Le choix vaut à partir du prochain démarrage. La page où vous êtes reste ouverte.

Si vous démarrez Modelshot en ouvrant un fichier, ce fichier est affiché à la place de la page de démarrage.

Dans le terminal, chaque commande va directement à son résultat, il n’y a donc pas de page de démarrage.

### Mémoriser la fenêtre

Ouvre Modelshot avec la taille qu’avait la fenêtre quand vous l’avez fermé. Cette option est activée par défaut.

Modelshot garde la largeur, la hauteur et si la fenêtre remplissait tout l’écran. Il ne garde pas la position, car c’est votre système qui décide où une fenêtre apparaît. Si la dernière taille ne tient pas sur l’écran, la fenêtre s’ouvre en plus petit.

Si vous désactivez cette option, la taille gardée est supprimée. Ensuite, chaque démarrage utilise la première taille habituelle, qui est confortable et adaptée à votre écran.

Désactivez-la par exemple si vous partagez un ordinateur ou passez souvent d’un grand écran à un petit.

Dans le terminal, votre terminal garde sa propre fenêtre, il n’y a donc pas de commande pour cela.

### Rétablir les valeurs par défaut

Ramène en un clic l’apparence et le démarrage de l’application à leur état d’origine. Vos instantanés, vos benchmarks et vos clés restent tels quels.

Le bouton se trouve en haut à droite de **Paramètres**. Il agit tout de suite, sans rien demander. Le message **L’interface a retrouvé ses valeurs par défaut.** le confirme. Il n’y a pas de bouton pour revenir en arrière, mais vous pouvez choisir de nouveau chaque paramètre.

| Revient à son état d’origine | Valeur |
| --- | --- |
| [Langue](#language) | Anglais |
| [Taille du texte](#text-size) | **Automatique** |
| [Thème](#theme) | **Système** |
| [Barre latérale](#sidebar) | **Automatique** |
| [Réduire les animations](#reduce-motion) | Désactivé |
| [Page de démarrage](#first-page) | **Instantanés** |
| [Mémoriser la fenêtre](#remember-the-window) | Activé |
| [Premiers pas](#first-steps) | Affichés jusqu’à ce que chaque étape soit faite |
| Largeur de la liste des réponses | La première largeur |

Le bouton ne touche pas à vos instantanés et à vos benchmarks, à la [référence](#baseline) épinglée, à vos [modèles enregistrés](#saved-models), à vos [profils de paramètres](#settings-profiles), à une clé conservée, ni à ce que [Définir par défaut](#save-defaults) a gardé.

Pour ramener le formulaire d’un nouvel instantané à ses premières valeurs, changez-les dans ce formulaire et choisissez de nouveau **Définir par défaut**.

Dans le terminal, `modelshot config --reset` rétablit les valeurs par défaut d’une exécution. L’apparence de la fenêtre n’a pas de commande.

### Menu Outils

Un menu avec des actions qui n’appartiennent à aucune page en particulier. Il ouvre un fichier, lance la visite guidée, crée un exemple, relit la liste des instantanés et change les couleurs.

Choisissez **Outils** en bas de la barre latérale.

| Élément | Ce qu’il fait |
| --- | --- |
| **Ouvrir un instantané…** | Ouvre un instantané depuis n’importe quel dossier. Ctrl et O font de même. Vous pouvez aussi choisir ici un fichier de benchmark. Voir [Ouvrir un fichier d’instantané](#open-a-snapshot-file). |
| **Suivre la visite guidée** | Montre les parties principales de l’application en une minute environ, sur un exemple simulé. Voir [Visite guidée](#the-tour). |
| **Lancer l’exemple hors ligne** | Crée deux instantanés simulés et les ouvre sous la forme d’une comparaison. |
| **Reconstruire l’index** | Relit chaque instantané enregistré et crée une nouvelle liste. Voir [Reconstruire l’index](#rebuild-index). |
| **Système**, **Clair**, **Sombre** | Choisissent les couleurs. Voir [Thème](#theme). |
| **Raccourcis clavier** | Montre la liste des touches. Voir [Raccourcis clavier](#keyboard-shortcuts). |
| **À propos de Modelshot** | Montre la version. **Licence de la police** ouvre la licence des lettres affichées à l’écran. |

**Lancer l’exemple hors ligne** n’a besoin ni de compte, ni de clé, ni de réseau, et ne coûte rien. Ses deux instantanés ont 12 questions chacun. Le premier n’a que des réponses correctes, le second en a quelques-unes de fausses, vous pouvez donc voir à quoi ressemble une perte. Les questions sont les mêmes à chaque fois.

Chaque exemple est enregistré dans son propre dossier à l’intérieur de `examples`, dans votre [dossier de données](#data-folder). Il n’est pas ajouté à vos instantanés enregistrés. Pour voir plus tard l’un de ses fichiers, choisissez **Ouvrir un instantané…**. Vous pouvez supprimer ces dossiers à tout moment.

L’exemple apporte sa propre [référence](#baseline). Elle disparaît quand vous allez à une autre page de la barre latérale ou ouvrez un autre instantané. Si vous en aviez épinglé une à vous, elle revient alors.

Pendant qu’une exécution que vous avez lancée est en cours, le menu attend qu’elle se termine. Une exécution planifiée ne le bloque pas.

Dans le terminal, chaque élément est une commande distincte, comme `modelshot manual`, `modelshot paths` ou `modelshot --version`.

### Raccourcis clavier

Des touches qui ouvrent des pages, parcourent les résultats et changent la taille du texte sans le pointeur. Aucun raccourci ne lance une exécution ni ne donne l’autorisation d’envoyer quoi que ce soit.

Pour voir la liste dans l’application, choisissez **Outils** et **Raccourcis clavier**, ou appuyez sur Ctrl et `/`. Sur un Mac, appuyez sur Commande au lieu de Ctrl.

| Partout | Touches |
| --- | --- |
| Nouvel instantané | Ctrl et N |
| Rechercher partout | Ctrl et F, ou Ctrl et K |
| Instantanés | Ctrl et 1 |
| Benchmarks | Ctrl et 2 |
| Planification | Ctrl et 3 |
| Marketplace | Ctrl et 4 |
| Ouvrir un fichier d’instantané | Ctrl et O |

| Lecture des résultats | Touches |
| --- | --- |
| Synthèse, Réponses ou le dernier onglet | 1, 2 ou 3 |
| Réponse suivante | Flèche bas ou J |
| Réponse précédente | Flèche haut ou K |
| Se déplacer dans la carte des réponses | Les quatre flèches |
| Ouvrir la réponse marquée de la carte | Entrée |

| Interface | Touches |
| --- | --- |
| Élément suivant | Tab |
| Élément précédent | Maj et Tab |
| Utiliser l’élément marqué | Espace |
| Faire défiler une page | Pg préc, Pg suiv, Début ou Fin |
| Texte plus grand, plus petit ou automatique | Ctrl et `+`, `-` ou `0` |
| Texte plus grand ou plus petit | Ctrl et la molette de la souris |
| Paramètres | Ctrl et `,` |
| Fermer un panneau | Échap |
| Afficher la liste des raccourcis | Ctrl et `/` |

| Aide | Touches |
| --- | --- |
| Aide sur l’élément actif ou sur la page | F1 |
| Aide sur tout ce qui est à l’écran | Ctrl et un clic dessus |

Un contour marque l’élément sur lequel se trouve le clavier. Si vous maintenez Ctrl un moment, tout ce qui a une explication reçoit un contour. Voir [De l’aide à côté de chaque option](#help-beside-every-option).

Ce qu’il faut encore savoir :

- Les touches 1, 2, 3, J et K ne font rien pendant que vous tapez dans un champ. Les flèches haut et bas parcourent toujours la liste des réponses pendant que vous y faites une recherche.
- La ligne entre la liste des réponses et la réponse est aussi un élément. Allez-y avec Tab, puis appuyez sur la flèche gauche ou droite pour changer la largeur de la liste. Vous pouvez aussi la faire glisser. Un double clic la ramène à sa première largeur.
- Les touches du premier tableau, et celles pour **Paramètres** et pour la liste des raccourcis, attendent pendant qu’une exécution que vous avez lancée est en cours. Elles attendent aussi pendant que le formulaire **Évaluer la réponse**, une boîte de dialogue de fichier, la recherche ou un autre panneau est ouvert, et pendant que ce guide recouvre la page.
- Pendant [la visite guidée](#the-tour), les flèches gauche et droite changent d’étape et Échap y met fin.

Dans le terminal, les seules touches sont Ctrl et C, qui terminent une exécution proprement.

### Reconstruire l’index

L’index est un petit fichier qui permet à la liste des instantanés de s’ouvrir vite. La reconstruction relit chaque fichier d’instantané et crée un nouvel index. Elle ne modifie aucun instantané.

Reconstruisez-le quand la liste ne correspond pas aux fichiers du disque :

- Vous avez copié, renommé, remplacé ou supprimé des fichiers dans le dossier `snapshots` pendant que l’application était ouverte.
- Une commande dans un terminal a enregistré un instantané pendant que l’application était ouverte.
- La page Instantanés affiche **Index indisponible. Les fichiers locaux sont lus directement.** L’index est endommagé ou ne peut pas être ouvert. La liste fonctionne toujours, mais peut mettre plus de temps à se charger.

Choisissez **Outils**, puis **Reconstruire l’index**. Avec des fichiers nombreux ou volumineux, cela peut prendre un moment. À la fin, l’un de ces deux messages apparaît :

- **Les fichiers d’instantané ont été relus et l’historique a été reconstruit.** La liste est à jour.
- **Les fichiers d’instantané ont été relus. L’index n’a pas pu être écrit, ils sont donc relus à chaque fois.** La liste est juste, mais il n’est pas possible d’écrire dans le [dossier de données](#data-folder). Vérifiez les autorisations de ce dossier et l’espace libre sur le disque.

Modelshot lit aussi le dossier à chaque démarrage et après chaque exécution, vous en avez donc rarement besoin. Seuls les fichiers placés directement dans `snapshots` et dont le nom se termine par `.modelshot` figurent dans la liste.

Chaque fichier est vérifié au passage. Un fichier qui ne réussit pas la vérification est affiché comme **Instantané non valide** et reste où il est. Un même instantané sous deux noms ne compte qu’une fois. Voir [Exécutions interrompues, fichiers endommagés ou en double](#interrupted-damaged-and-duplicate-files).

L’index est le fichier `history.sqlite3` dans le dossier de données. Il contient des noms de fichiers, des heures, des fournisseurs, des noms de modèles, des noms de benchmarks et des scores, mais ni questions ni réponses. Un index endommagé n’est pas supprimé. Il reçoit un nouveau nom qui commence par `history-damaged`.

La reconstruction ne peut pas faire revenir un instantané dont le fichier a disparu. Pour cela, vous avez besoin d’une [sauvegarde](#back-up-or-move-your-data).

Dans le terminal, `modelshot history --rebuild` fait de même et affiche la liste.

## Fichiers et confidentialité

### Dossier de données

Un seul dossier de cet ordinateur contient tout ce que Modelshot enregistre pour vous : les instantanés, vos propres benchmarks, les rapports et les paramètres. Désinstaller l’application laisse ce dossier en place.

Pour voir où il est, ouvrez **Paramètres** et regardez **Dossier de données** sous **Vos fichiers**. Le chemin y figure, et **Copier le chemin** le copie. Collez-le dans la barre d’adresse d’un gestionnaire de fichiers ou dans un terminal.

| Système | Emplacement habituel |
| --- | --- |
| Windows | `%LOCALAPPDATA%\Modelshot\data` |
| macOS | `~/Library/Application Support/io.github.occarjlg6.Modelshot` |
| Linux | `~/.local/share/modelshot` |

Sous Linux, la variable `XDG_DATA_HOME` peut le déplacer. Sous Windows et macOS, le dossier d’une version préliminaire ancienne reste utilisé si vous en avez un.

| Dans le dossier | Ce qu’il contient |
| --- | --- |
| `snapshots` | Vos instantanés, un fichier pour chacun. Un fichier qui se termine par `.pending` appartient à une exécution en cours ou interrompue. |
| `benchmarks` | Les benchmarks de [votre bibliothèque](#your-library), y compris ceux que vous avez téléchargés. |
| `exports` | L’emplacement proposé pour les rapports et les autres fichiers que vous enregistrez. |
| `examples` | Des paires d’instantanés simulés de la visite guidée et de **Lancer l’exemple hors ligne**. Vous pouvez les supprimer. |
| `recovered` | Les fichiers d’exécutions interrompues, gardés après **Récupérer hors ligne**. |
| `marketplace` | La dernière liste de la [Marketplace](#marketplace-page) et vos [données de connexion](#sign-in-to-a-marketplace). Le supprimer vous déconnecte sur cet ordinateur. |
| `preferences.json` | Ce que [Définir par défaut](#save-defaults) a gardé pour le formulaire d’un nouvel instantané. |
| `saved.json` | Vos [modèles enregistrés](#saved-models) et vos [profils de paramètres](#settings-profiles). |
| `interface.json` | Les choix de la [Page Paramètres](#settings-page) et la taille de la fenêtre. |
| `kept-keys.json` | Les noms des fournisseurs dont votre système conserve la clé. Il ne contient jamais de clé. |
| `baseline.id` | Quel instantané est la [référence](#baseline) épinglée. |
| `history.sqlite3` | L’[index](#rebuild-index), une liste qui peut être recréée. |
| `.lock` | Un fichier vide. Grâce à lui, l’application et le terminal agissent chacun à leur tour quand les deux modifient quelque chose. |

Les dossiers et les fichiers apparaissent quand ils deviennent nécessaires, le vôtre peut donc en avoir moins.

Les noms qui commencent par `preferences-before-reset`, `saved-before-reset`, `interface-damaged` ou `history-damaged` sont d’anciens fichiers qui n’ont pas pu être lus. Modelshot les garde au lieu de les supprimer. Il en va de même d’un fichier dans `benchmarks` qui se termine par `.damaged`. Vous pouvez les supprimer quand vous n’avez plus besoin de leur contenu.

Sous Linux et macOS, Modelshot crée ses dossiers et ses fichiers de sorte que seul votre compte utilisateur puisse les lire. Sous Windows, les autorisations du dossier parent s’appliquent.

Pour utiliser un autre dossier, donnez à la variable `MODELSHOT_HOME` un chemin complet avant de démarrer l’application ou une commande. Les deux l’utilisent. Vous séparez ainsi des projets différents :

```sh
export MODELSHOT_HOME="$HOME/modelshot-work"
modelshot-desktop
```

Dans PowerShell sous Windows :

```powershell
$env:MODELSHOT_HOME = "$HOME\modelshot-work"
modelshot-desktop
```

Dans le terminal, `modelshot paths` affiche les emplacements de vos fichiers, et `modelshot paths --only data` seulement ce dossier.

### Sauvegarder ou déplacer vos données

Vos instantanés n’existent que sur cet ordinateur tant que vous ne les copiez pas. Une copie du dossier de données est une sauvegarde de tous vos instantanés, et la même copie déplace votre travail vers un autre ordinateur.

Pour faire une sauvegarde :

1. Laissez chaque exécution se terminer, puis fermez l’application.
2. Trouvez le [dossier de données](#data-folder). **Copier le chemin** dans **Paramètres** vous donne son emplacement.
3. Copiez le dossier entier vers un endroit privé, comme un disque que vous seul utilisez.

Les fichiers que vous avez enregistrés dans d’autres dossiers n’en font pas partie. Copiez-les aussi.

Si vous ne voulez pas tout copier, choisissez dans cette liste :

| Copiez | Pour garder |
| --- | --- |
| `snapshots` et `baseline.id` | Vos résultats et la [référence](#baseline) épinglée |
| `benchmarks` | Vos propres questions et celles que vous avez téléchargées |
| `exports` | Les rapports et les autres fichiers que vous y avez enregistrés |
| `preferences.json` et `saved.json` | Les valeurs par défaut, les modèles et les profils de paramètres enregistrés |
| `interface.json` | La taille du texte, le thème et les autres choix de **Paramètres** |

Vous n’avez jamais besoin de `history.sqlite3` ni de `marketplace`. Modelshot recrée le premier et la liste, et vous pouvez vous connecter de nouveau. Laissez `marketplace` en dehors d’une copie que d’autres peuvent ouvrir, car ce dossier contient vos [données de connexion](#sign-in-to-a-marketplace), valables jusqu’à 90 jours.

Les clés API ne sont pas dans le dossier. Si vous avez [enregistré une clé](#remember-a-key), c’est le trousseau de mots de passe de votre système qui la contient, et une copie du dossier ne l’inclut pas. Saisissez de nouveau vos clés sur l’autre ordinateur.

Pour passer à un autre ordinateur ou restaurer une sauvegarde :

1. Installez-y Modelshot et démarrez-le une fois, pour que le dossier de données existe. Fermez-le ensuite.
2. Copiez vos fichiers aux mêmes emplacements à l’intérieur de ce dossier. Ne remplacez pas un fichier dont vous avez encore besoin.
3. Démarrez l’application. Les instantanés apparaissent dans la liste. Si l’application était ouverte pendant la copie, choisissez **Reconstruire l’index** sous **Outils**.

Un même instantané sous deux noms ne compte qu’une fois. Pour vérifier un fichier, donnez son chemin à cette commande :

```sh
modelshot verify before.modelshot
```

Une version plus ancienne de Modelshot peut refuser les fichiers d’une version plus récente, installez donc la même version ou une plus récente.

Gardez le dossier de données lui-même sur un disque de cet ordinateur. Une exécution avec un modèle réel doit y verrouiller un fichier, et certains disques réseau ne le permettent pas. Un dossier qui est copié vers un service dans le cloud y envoie vos questions et vos réponses.

> Une sauvegarde n’est pas chiffrée. Toute personne qui peut l’ouvrir peut lire chaque question et chaque réponse qu’elle contient.

### Informations privées

Ce qui reste sur cet ordinateur, ce qui est envoyé à d’autres et ce que vos fichiers peuvent révéler. Modelshot fonctionne sans compte et n’envoie aucune donnée d’utilisation.

Quelque chose ne quitte cet ordinateur que dans ces cas :

| Quand | Ce qui est envoyé, et à qui |
| --- | --- |
| Une exécution avec un fournisseur dans le cloud | Les questions, votre prompt système, les paramètres et votre clé API, à ce fournisseur. Modelshot demande aussi à OpenRouter ce qu’une réponse a coûté. |
| Une exécution avec un serveur sur cet ordinateur | Les questions, votre prompt système et les paramètres, à ce serveur. Le serveur peut les transmettre, et Modelshot ne peut pas le voir. |
| **Charger les modèles**, ou Entrée dans le champ **Clé API** | Une demande de la liste des modèles, au fournisseur ou au serveur que vous avez choisi. Un fournisseur dans le cloud reçoit aussi votre clé. Aucune question n’est envoyée. |
| Un juge IA, lancé dans un terminal | La question, la réponse attendue, les critères et la réponse, au juge que vous nommez |
| **Marketplace** | Une demande de la liste, ou du fichier et des avis du benchmark que vous choisissez, à `api.modelshot.dev` ou à la liste que vous utilisez à la place. Votre adresse réseau y est visible. |
| Un compte dans la marketplace | Vos données de connexion, et ce que vous publiez, vos avis, vos textes ou vos signalements quand vous appuyez sur le bouton qui les envoie, au même serveur |
| Un lien comme **Obtenir une clé** | Votre navigateur web ouvre la page. |

Aucune question ne va à un fournisseur dans le cloud avant que vous l’autorisiez. Voir [Où vont les prompts](#where-prompts-go), [Juge IA](#ai-judge) et [Page Marketplace](#marketplace-page). Un rapport enregistré ne charge rien depuis le réseau quand vous l’ouvrez.

Les fichiers ne sont pas chiffrés. Toute personne qui peut les ouvrir peut les lire, y compris dans une sauvegarde.

| Fichier | Ce qu’il peut révéler |
| --- | --- |
| Instantané, ou fichier qui se termine par `.pending` | Les questions, les réponses attendues, les réponses, le prompt système, les paramètres et les coûts communiqués |
| Benchmark | Les questions, les réponses attendues et les explications |
| `saved.json` | Les noms de vos modèles, les adresses de serveurs et les prompts système de vos profils |
| `preferences.json` et l’index | Les noms de fichiers, les heures, les scores, les noms de modèles et l’adresse du serveur |
| Fichier de connexion dans `marketplace` | Votre nom GitHub. Toute personne qui a ce fichier peut utiliser votre compte de la marketplace jusqu’à ce que vous vous déconnectiez, pendant 90 jours au maximum. |
| Feuille de réponses | Les questions et les réponses que vous avez saisies |
| Fichier qui se termine par `.private.json` | Les réponses attendues d’une feuille de réponses |
| Rapport complet | Presque tout ce que contient l’instantané |

Un rapport avec **Données agrégées uniquement** laisse de côté les questions, les réponses, les noms et les paramètres. De petits totaux peuvent tout de même révéler quelque chose, lisez-le donc avant de le partager. Voir [Exporter un rapport](#export-a-report).

Une [clé API](#api-key) n’est jamais écrite dans un fichier de Modelshot. Elle reste en mémoire jusqu’à ce que vous fermiez l’application. Si vous cochez la case pour [conserver la clé](#remember-a-key), le trousseau de mots de passe de votre système la garde. Cela protège la clé si quelqu’un copie votre disque, mais pas contre un autre programme qui fonctionne sous votre compte. Voir [Conserver une clé](#remember-a-key).

Modelshot cherche aussi les clés qu’il connaît dans vos textes et vos fichiers :

- Si une réponse répète votre clé, la réponse est supprimée.
- Une exécution dont les questions ou le prompt système contiennent la clé ne démarre pas.
- Un benchmark, un modèle enregistré, un profil de paramètres ou des valeurs par défaut qui contiennent la clé sont refusés.
- Un rapport qui contient une clé n’est pas enregistré, que vous ayez saisi la clé, que Modelshot la conserve ou qu’une [variable d’environnement](#api-key) la contienne.
- Un instantané qui contient la clé d’une variable d’environnement n’est pas ouvert. Une clé que vous avez saisie ou que Modelshot conserve n’y est pas cherchée.

Cela ne trouve qu’une clé complète d’au moins 8 caractères, pas une partie de celle-ci ni une forme modifiée. Ne saisissez donc jamais une clé dans une question, un identifiant de modèle, un prompt système ou une commande. Si d’autres personnes ont pu voir une clé, révoquez-la sur le site web du fournisseur.

Avant de désinstaller Modelshot d’un ordinateur, décochez **Enregistrer cette clé de façon sûre dans …** pour chaque fournisseur. Sinon, le trousseau de mots de passe garderait les [clés enregistrées](#remember-a-key).

Une somme de contrôle dans un instantané montre que le fichier n’a pas été modifié par accident. Elle ne prouve pas qui l’a écrit.

Si vous trouvez un problème de sécurité, ne le décrivez pas dans la liste publique des problèmes. Signalez-le par la [page de sécurité](https://github.com/occarjlg6/modelshot/security).

### Préférences endommagées

Le fichier de vos valeurs par défaut est illisible, Modelshot a donc démarré avec des valeurs par défaut hors ligne sûres. Vos instantanés ne sont pas touchés, et l’ancien fichier est gardé.

Ce message se trouve alors au-dessus de chaque page : **Impossible de lire preferences.json. Modelshot a démarré avec les valeurs par défaut hors ligne.** La cause habituelle est une modification à la main, une valeur hors de ses limites, un disque endommagé ou un fichier d’une version plus récente.

Vous pouvez travailler comme d’habitude. Le formulaire d’un nouvel instantané commence avec une simulation, rien n’est donc envoyé par erreur. Tant que vous n’avez pas résolu le problème, le formulaire n’affiche pas **Définir par défaut**, et les commandes qui utilisent les valeurs par défaut, comme `modelshot snapshot`, s’arrêtent avec **cannot read preferences.json safely.**

Pour le résoudre :

1. Arrêtez une exécution ou une planification, s’il y en a une en cours. Le bouton attend cela.
2. Choisissez **Garder l’ancien fichier et réinitialiser** dans le message.
3. Lisez la note qui apparaît. **Valeurs par défaut hors ligne rétablies. Les paramètres précédents sont enregistrés dans** est suivi de l’emplacement de l’ancien fichier.
4. Remplissez de nouveau le formulaire d’un [nouvel instantané](#new-snapshot) et choisissez **Définir par défaut**. Le bouton se trouve sous **Paramètres avancés**.

L’ancien fichier va dans un dossier dont le nom commence par `preferences-before-reset`, à l’intérieur du [dossier de données](#data-folder). Vous pouvez l’ouvrir avec un éditeur de texte pour retrouver vos valeurs précédentes. Le formulaire revient aussi à son état d’origine, terminez donc un instantané que vous préparez avant de choisir le bouton.

Les valeurs par défaut hors ligne sont :

| Paramètre | Valeur |
| --- | --- |
| Fournisseur et modèle | Simulation, toutes correctes |
| Taille du benchmark | Rapide |
| Essais par question | 1 |
| Limite de sortie | 512 |
| Questions supplémentaires et adresse du serveur | Aucune |

Deux autres fichiers peuvent être endommagés de la même façon :

- `saved.json` : le formulaire indique **Les modèles et les profils enregistrés sont illisibles.** Choisissez **Détails**, puis **Garder l’ancien fichier et recommencer**. L’ancien fichier va dans un dossier dont le nom commence par `saved-before-reset`, et vos listes de modèles et de profils enregistrés sont de nouveau vides. Vous pouvez saisir un identifiant de modèle sans elles.
- `interface.json` : les choix de **Paramètres** reviennent à leurs valeurs par défaut sans message. Faites-les de nouveau. L’ancien fichier est gardé sous un nom qui commence par `interface-damaged`.

Dans le terminal, `modelshot config --reset` fait de même pour les préférences, et `modelshot saved reset` pour les modèles et les profils enregistrés. Si l’application est ouverte, redémarrez-la ensuite.

## Ligne de commande

### Bases de la ligne de commande

La commande modelshot fait le travail de l’application depuis un terminal. Elle convient aux scripts et aux ordinateurs sans écran, et elle utilise les mêmes fichiers enregistrés.

La commande fait partie du même paquet que l’application. Dans ce dossier, saisissez `./modelshot` sous Linux et macOS ou `.\modelshot.exe` dans PowerShell à la place de `modelshot`. À partir du code source, lancez `cargo fetch --locked`, puis `cargo install --path crates/modelshot-cli --frozen`.

Pour commencer, saisissez ces commandes. Elles n’ont pas besoin de clé et n’envoient rien :

```sh
modelshot demo
modelshot snapshot --model mock:perfect --seed 42
modelshot history
```

| Commande | Ce qu’elle fait |
| --- | --- |
| `init`, `config`, `paths` | [Préparent le dossier de données et vos valeurs par défaut](#setup-commands) |
| `demo` | Enregistre une paire d’instantanés simulés et les compare |
| `manual` | Montre ce guide |
| `snapshot`, `recheck`, `watch` | [Commandes pour prendre un instantané et retester](#capture-and-repeat-commands) |
| `prepare`, `import` | [Commandes pour les réponses importées](#manual-answer-commands) |
| `inspect`, `compare`, `find`, `verify` | [Commandes de lecture](#reading-commands) |
| `regrade`, `review`, `judge` | [Commandes de notation et d’évaluation](#grading-and-review-commands) |
| `export`, `history`, `baseline`, `trend`, `recover` | [Commandes d’export et d’historique](#export-and-history-commands) |
| `benchmark` | [Commandes des benchmarks](#benchmark-commands) |
| `marketplace` | [Commandes de la marketplace](#marketplace-commands) |
| `key`, `models`, `saved` | [Commandes des clés et des modèles](#key-and-model-commands) |
| `calibrate`, `power`, `sandbox` | [Commandes de plan d’étude](#study-design-commands) |

`modelshot help` et `modelshot --help` donnent la liste de toutes les commandes par groupes, ainsi que les variables et les codes de sortie ci-dessous. `modelshot snapshot --help` explique les options d’une seule commande, et `modelshot --version` montre la version.

Dans ce chapitre, un mot en majuscules représente une valeur que vous saisissez. Un `\` à la fin d’une ligne signifie que la commande continue sur la ligne suivante. Dans PowerShell, omettez-le et écrivez toute la commande sur une seule ligne.

**L’application et le terminal**

Ce que vous pouvez faire dans la fenêtre, vous pouvez le faire ici. La plupart des sections de ce guide ont une ligne qui commence par « Dans le terminal » et nomme la commande. Les instantanés, les benchmarks, les valeurs par défaut, les modèles enregistrés, les profils de paramètres, les clés conservées et la référence épinglée sont communs, un changement fait d’un côté apparaît donc de l’autre.

**Autorisation et clés**

- Une exécution démarre dès que vous appuyez sur Entrée. Aucune commande ne demande « êtes-vous sûr », elles fonctionnent donc toutes dans un script.
- Un fournisseur dans le cloud n’est utilisé qu’avec `--allow-remote`. Un serveur sur cet ordinateur n’a pas besoin de cette option.
- Ne saisissez pas de clé dans une commande, car les terminaux gardent une liste de ce que vous avez tapé. Si vous le faites, la commande est refusée ou ne trouve rien, et elle ne répète pas la clé. Créez-en alors une nouvelle chez le fournisseur. Seul un nom pour `--out` n’est pas vérifié. Une clé vient d’une variable d’environnement ou de celles que vous avez [enregistrées](#key-and-model-commands).

**Fichiers**

- Un résultat ne remplace jamais un fichier. Pour un nom déjà pris, vous lisez **already exists. Choose a new filename to preserve the original**.
- Le dossier pour un résultat doit exister. Seul `demo` crée son dossier.
- Un nom avec l’extension d’un autre type de fichier est refusé, comme `answers.csv` pour un instantané ou `quiz.modelshot` pour une feuille de questions. L’extension `.json` convient à tous, sauf à une copie de `benchmark export` et au PDF de `manual`. Un nom sans extension reste tel quel, ou reçoit l’extension habituelle là où ce chapitre le dit.
- `export` et `benchmark export` acceptent aussi un dossier et choisissent le nom. Toute autre commande qui enregistre un instantané, une feuille ou un benchmark indique que c’est un dossier avec **is a folder**, et montre un nom complet.
- Sans `--out`, un nouvel instantané va dans votre dossier `snapshots`. Si le fichier ne peut pas être écrit à la fin de l’exécution, par exemple parce qu’un autre a pris son nom, les réponses restent à côté dans un fichier qui se termine par `.pending`, et le message nomme la commande qui les enregistre. Si ce fichier a lui aussi disparu, l’instantané va dans votre dossier `snapshots`, et le message indique l’emplacement.

**Sortie et codes de sortie**

Les résultats vont vers la sortie standard, le texte qu’un script peut enregistrer dans un fichier avec `>`. La raison d’un échec et la progression d’une exécution réelle vont vers la sortie d’erreur, qui reste à l’écran.

| Code de sortie | Signification |
| --- | --- |
| 0 | La commande a fait son travail. Cela comprend une exécution où certaines réponses manquent, tant qu’une est arrivée complète. |
| 1 | La commande a échoué, ou une vérification que vous avez demandée n’a pas réussi. La raison commence par `modelshot:`. |
| 2 | La commande n’a pas été comprise, par exemple à cause d’une option incorrecte. La raison commence par `error:`, ou par `modelshot:` si vous avez peut-être saisi une clé. |
| 130 | Vous avez arrêté une exécution avec Ctrl et C, ou le programme qui lisait sa sortie s’est fermé. |

Un code 1 ne signifie pas toujours que rien n’a été enregistré. Si aucune réponse d’un modèle réel n’est arrivée complète, ou si un juge n’a pas donné de note utilisable, le résultat est d’abord enregistré et son fichier est nommé.

**Arrêter une exécution**

Ctrl et C terminent une exécution après la requête en cours et enregistrent les réponses reçues. Appuyez une seconde fois pour quitter tout de suite. La dernière ligne indique alors ce qu’il reste :

- **The answers so far are kept.** La commande qui suit, `modelshot recover` avec un fichier, les enregistre.
- **No answer had arrived.** Vous pouvez supprimer le fichier nommé. La dernière requête peut tout de même avoir coûté de l’argent.
- **Nothing was saved.** Un juge était interrogé, et cette requête peut tout de même avoir coûté de l’argent.
- **The snapshot is saved in** et un fichier. L’exécution était déjà terminée.

Si vous passez la sortie à un autre programme, comme `head`, et que ce programme se ferme, l’exécution se termine comme après le premier Ctrl et C. Sous Windows, une exécution ne le remarque qu’avant sa première requête.

Pour qu’un long `watch` continue après la fermeture du terminal, démarrez-le avec `nohup` sous Linux et macOS. Sous Linux, la commande `kill` avec le numéro du processus l’arrête ensuite et enregistre. Sous macOS, il se termine d’un coup, et `modelshot recover` enregistre les réponses.

**Variables pour les dossiers**

| Variable | Ce qu’elle change |
| --- | --- |
| `MODELSHOT_HOME` | Le [dossier de données](#data-folder). Il faut un chemin complet. Sans elle, le dossier habituel de votre système est utilisé. |
| `MODELSHOT_MARKETPLACE` | L’emplacement de la [marketplace](#marketplace-page), une adresse `https` ou un dossier. Sans elle, Modelshot utilise la sienne à l’adresse `https://api.modelshot.dev/v1/`. |

L’application lit aussi les deux variables. Définissez-les avant de la démarrer. Par exemple, cette commande crée un second dossier de données, séparé du vôtre, sous Linux et macOS :

```sh
MODELSHOT_HOME="$HOME/trial" modelshot init
```

### Désigner un instantané

Toutes les commandes qui lisent un instantané acceptent les mêmes noms pour lui. Vous pouvez nommer un fichier, les premiers caractères de son ID, l’instantané le plus récent ou la référence épinglée.

| Ce que vous saisissez | Quel instantané |
| --- | --- |
| `before.modelshot` | Ce fichier, où qu’il soit |
| `63152ef1` | Celui de votre dossier `snapshots` dont l’ID commence ainsi. Quatre caractères suffisent si aucun autre ID ne commence par eux. |
| `latest` | Le plus récent de votre dossier `snapshots` |
| `baseline` | Celui que vous avez [épinglé](#baseline) |

`modelshot history` montre l’ID de chaque instantané. Écrivez `./` devant un fichier dont le nom commence par un trait d’union. Un fichier qui porte l’un de ces noms dans le dossier où se trouve votre terminal l’emporte sur un instantané enregistré. Dans ce chapitre et dans l’aide, `SNAPSHOT` représente n’importe lequel de ces noms.

```sh
modelshot baseline latest
modelshot compare baseline latest
```

`modelshot baseline SNAPSHOT` épingle un instantané de votre dossier `snapshots`, comme le fait le signet à côté de chaque instantané dans l’application. Copiez-y d’abord un fichier qui se trouve ailleurs. Sans nom, la commande montre celui qui est épinglé, et `--clear` le désépingle.

### Commandes de configuration

Préparent le dossier de données, choisissent les valeurs par défaut des nouveaux instantanés et permettent de lire ce guide. Ces commandes n’ont pas besoin de clé et n’envoient rien.

`init` crée le [dossier de données](#data-folder) et montre où il est. Toute autre commande le crée aussi quand elle en a besoin. `paths` montre seulement les emplacements de vos fichiers. Pour un script, `modelshot paths --only snapshots` affiche un seul chemin et rien d’autre. Les autres noms sont `data`, `preferences`, `index`, `benchmarks`, `saved` et `exports`.

`config` montre vos valeurs par défaut. Avec une option, il les change, y compris pour l’application :

```sh
modelshot config --provider ollama --model llama3.2
modelshot config --preset standard --writing true
```

| Option de `config` | Au départ | Ce qu’elle fait |
| --- | --- | --- |
| `--provider NAME` | `mock` | [Fournisseur](#provider). Indiquez aussi `--model` quand il change. |
| `--model NAME` | `perfect` | [Identifiant du modèle](#model-identifier) |
| `--saved-model NAME` | Aucun | Un modèle que vous avez [enregistré](#saved-models), à la place des deux options ci-dessus. Son nom court ne fonctionne qu’ici et pas après `--model`. |
| `--endpoint URL` | `usual` | [Adresse du serveur](#server-address) d’Ollama ou d’un autre serveur sur cet ordinateur. `usual` revient à l’adresse habituelle. |
| `--preset NAME` | `quick` | [Taille du benchmark](#benchmark-size) : `quick`, `standard` ou `thorough` |
| `--repeats N` | 1 | [Essais par question](#attempts-per-task), de 1 à 10 |
| `--max-output-tokens N` | 512 | [Limite de sortie](#output-token-cap), de 1 à 32768 |
| `--code`, `--writing`, `--repository` | `false` | Si les nouveaux instantanés ont ces [questions supplémentaires](#extra-tasks). Écrivez `true` ou `false` après l’option. |
| `--reset` | Désactivé | Met l’ancien fichier de côté et rétablit les valeurs par défaut hors ligne. Utilisez-la seule. |

`mock` est le nom de la [simulation](#simulated-responses).

| Option de `demo` | Par défaut | Ce qu’elle fait |
| --- | --- | --- |
| `--out FOLDER` | Nouveau dossier sous `modelshot-runs` | Le dossier de la paire, qui ne doit pas encore exister. La paire n’est pas ajoutée à vos instantanés enregistrés. L’emplacement habituel est à l’intérieur du dossier où se trouve votre terminal. |
| `--seed N` | 42 | Quelles questions utiliser |
| `--legacy` | Désactivé | Crée l’exemple de trois questions de la première version |

`manual` seul donne la liste des sections de ce guide. `modelshot manual seed` affiche une section, et d’autres mots lancent une recherche.

| Option de `manual` | Ce qu’elle fait |
| --- | --- |
| `--search` | Donne la liste des sections qui contiennent ces mots, même si l’une d’elles porte ce nom |
| `--all` | Affiche tout le guide |
| `--out FILE` | Enregistre tout le guide dans un fichier PDF. Le nom doit se terminer par `.pdf`. |

### Commandes pour prendre un instantané et retester

La commande snapshot pose les questions d’un benchmark et enregistre les réponses. La commande recheck répète une fois un instantané enregistré, et la commande watch le répète à intervalles réguliers.

```sh
modelshot snapshot --model mock:perfect --seed 42
modelshot recheck latest --model mock:regressed
modelshot watch latest --every 1s --runs 2
```

Ce sont des simulations. Avant une exécution réelle, ajoutez `--dry-run`. Cette option montre qui l’exécution interrogerait, les paramètres, le plus grand nombre de requêtes et s’il y a une clé. Elle n’envoie rien. Avec le nom de votre modèle :

```sh
modelshot snapshot --provider openai --model MODEL_ID --dry-run
```

> Avec un fournisseur dans le cloud, `--allow-remote` à la place de `--dry-run` envoie les questions et peut coûter de l’argent.

**Questions d’un instantané**

Vos valeurs par défaut sont celles que montre `modelshot config`. Une question répétée revient telle quelle à chaque nouveau test, et une question nouvelle est remplacée par une autre du même genre.

| Option | Par défaut | Ce qu’elle fait |
| --- | --- | --- |
| `--preset NAME` | La vôtre | [Taille](#benchmark-size) : `quick`, `standard` ou `thorough` |
| `--seed N` | D’après l’horloge | [Graine](#seed), un nombre entier qui détermine les questions |
| `--repeats N` | La vôtre | [Essais](#attempts-per-task) pour chaque question, de 1 à 10 |
| `--difficulty N` | Mixte | [Niveau](#difficulty) 1, 2 ou 3 pour toutes les questions |
| `--code` | La vôtre | Ajoute deux [programmes Rust](#extra-tasks) à écrire, une question répétée et une nouvelle. `--no-code` les retire quand vos valeurs par défaut les ajoutent. |
| `--writing` | La vôtre | Ajoute deux [réponses rédigées](#extra-tasks), qu’une personne ou un juge doit noter. Le contraire est `--no-writing`. |
| `--repository` | La vôtre | Ajoute deux [questions sur un dépôt de code](#extra-tasks). Le contraire est `--no-repository`. |
| `--pack NAME` | Aucun | Utilise un [benchmark](#benchmark-commands) de votre bibliothèque, un fichier ou `example` à la place des questions intégrées. Parmi les options ci-dessus, seules `--seed` et `--repeats` vont avec elle. `--benchmark` est la même option. |

**Modèle, pour les trois commandes**

`recheck` et `watch` prennent les valeurs de l’instantané que vous nommez à la place de vos valeurs par défaut. Si vous changez de fournisseur, indiquez aussi `--model`. Les paramètres et les limites passent au nouveau fournisseur. Le prompt système, le montant de `--stop-at` et un paramètre que le nouveau fournisseur ne connaît pas ne sont pas repris, et le programme les nomme.

| Option | Par défaut | Ce qu’elle fait |
| --- | --- | --- |
| `--provider NAME` | La vôtre | `mock`, `ollama`, `compatible`, `openai`, `openrouter`, `anthropic` ou `gemini` |
| `--model NAME` | La vôtre | [Identifiant du modèle](#model-identifier). Une simulation est `mock:perfect`, `mock:regressed` ou `mock:flaky`. |
| `--saved-model NAME` | Aucun | Un modèle que vous avez [enregistré](#saved-models), à la place des deux options ci-dessus. Son nom court ne fonctionne qu’ici et pas après `--model`. |
| `--endpoint URL` | La vôtre | [Adresse du serveur](#server-address) pour `ollama` et `compatible`. Un nouveau test vous demande de répéter une adresse qui n’est ni l’adresse habituelle ni votre valeur par défaut. |
| `--saved-profile NAME` | Aucun | Prend les paramètres d’un [profil](#settings-profiles). Une option que vous saisissez l’emporte sur lui. |
| `--default-settings` | Désactivé | Prend les paramètres habituels à la place de ceux de l’instantané ou de vos valeurs par défaut. Le prompt système et le montant de `--stop-at` restent. |
| `--system TEXT` | Aucun | [Prompt système](#system-prompt). Un texte vide n’en envoie aucun. |
| `--system-file FILE` | Aucun | La même chose à partir d’un fichier texte, jusqu’à 16 Kio |
| `--temperature N` | Non envoyée | [Température](#temperature), de 0 à 2, ou de 0 à 1 pour `anthropic` |
| `--top-p N` | Non envoyé | [Top p](#top-p), de 0 à 1 |
| `--reasoning-effort WORD` | Non envoyé | [Effort de raisonnement](#reasoning-effort) : `minimal`, `low`, `medium`, `high` ou `xhigh`. Seulement pour `openai`, `openrouter` et `compatible`. |
| `--max-output-tokens N` | La vôtre | [Limite de sortie](#output-token-cap), de 1 à 32768 |
| `--timeout-seconds N` | 90 | [Délai d’attente](#timeout) pour chaque requête, de 1 à 900 secondes |
| `--retries N` | 0 | [Réessais](#retries) après une requête qui a échoué, de 0 à 3 |
| `--max-requests N` | Aucune limite | [Limite de requêtes](#max-requests) pour chaque instantané, nouvelles tentatives comprises |
| `--stop-at USD` | Aucun | [Arrêt après ce coût communiqué (USD)](#stop-after-reported-usd), seulement pour `openrouter`. Pour `watch`, il compte toutes les exécutions ensemble. |
| `--budget USD` | Aucun | Toujours refusée, car aucun fournisseur ne garantit une limite fixe. Rien n’est envoyé. |
| `--allow-remote` | Désactivé | Autorise un fournisseur dans le cloud |
| `--key-from WHERE` | `auto` | [Quelle clé utiliser](#key-and-model-commands) : `auto`, `env`, `saved`, `ask` ou `stdin`. Seulement pour un fournisseur dans le cloud. |

Une simulation n’accepte aucune des options de `--endpoint` à `--stop-at`, sauf `--default-settings`.

**Seulement pour recheck et watch**

| Option | Par défaut | Ce qu’elle fait |
| --- | --- | --- |
| `--keep-system-prompt` | Désactivé | Envoie le prompt système de l’instantané aussi à un autre fournisseur |
| `--unset NAME` | Aucun | Se passe d’un paramètre de l’instantané : `system`, `temperature`, `top-p`, `reasoning-effort`, `max-output-tokens`, `max-requests` ou `stop-at`. Répétez-la pour plusieurs paramètres. Elle l’emporte aussi sur un profil, et ne peut pas accompagner l’option qui fixe le même paramètre. |
| `--fresh-seed N` | D’après l’horloge | Graine des questions nouvelles, pour `recheck`. Si elle répète des questions précédentes, une autre est utilisée et affichée. |
| `--every TIME` | Obligatoire | [Fréquence](#interval) de `watch` : un nombre entier avec `s`, `m`, `h`, `d` ou `w`, comme `30m`. De `1s` à `365d`. |
| `--runs N` | Aucune limite | [Nombre d’exécutions](#number-of-runs) de `watch`. Obligatoire pour un fournisseur dans le cloud. |
| `--start-now` | Désactivé | Lance la première exécution de `watch` tout de suite, et non après le premier intervalle |

**Exécution et enregistrement**

| Option | Par défaut | Ce qu’elle fait |
| --- | --- | --- |
| `--dry-run` | Désactivé | Montre le plan et s’arrête |
| `--show-questions` | Désactivé | Avec `--dry-run`, affiche le prompt système et chaque question telle que le modèle la recevrait. Pour `watch`, ce sont les questions répétées, car les nouvelles sont choisies au démarrage de chaque exécution. |
| `--execute-code` | Désactivé | [Exécute les programmes Rust reçus](#code-execution) dans un conteneur fermé |
| `--out FILE` | Dossier `snapshots` | Où enregistrer. Pas pour `watch`, qui utilise toujours ce dossier. |

`recheck` affiche aussi une comparaison après l’enregistrement, sauf si un seul des deux instantanés est une simulation. `watch` affiche une ligne de comparaison après chaque exécution.

`watch` fonctionne tant que son terminal est ouvert. Il saute une exécution qui commencerait alors que la précédente n’est pas terminée. Il s’arrête après la dernière exécution, quand le montant de `--stop-at` est atteint, ou quand une exécution échoue ou s’arrête avant la fin.

### Commandes pour les réponses importées

Utilisez-les quand vous ne pouvez accéder à un modèle que par sa propre page ou son propre programme. Une commande écrit une feuille de réponses avec les questions, et l’autre lit les réponses que vous y mettez.

1. Écrivez la feuille. Un second fichier, `sheet.json.private.json`, contient les réponses attendues. Gardez les deux ensemble et ne montrez pas le second au modèle.
2. Posez chaque `prompt` dans une nouvelle conversation et mettez la réponse dans son `answer`, entre guillemets droits. À l’intérieur, écrivez un saut de ligne comme `\n`, un guillemet droit comme `\"` et une barre oblique inverse comme `\\`. Laissez `null` là où vous n’avez pas de réponse.
3. Importez la feuille.

```sh
modelshot prepare --seed 42 --out sheet.json
modelshot import sheet.json --model "my chat" --subject consumer
```

`prepare` accepte les options de questions de [snapshot](#capture-and-repeat-commands), comme `--preset`, `--writing` et `--pack`, et celles-ci :

| Option | Par défaut | Ce qu’elle fait |
| --- | --- | --- |
| `--out FILE` | Obligatoire | Nom de la nouvelle feuille |
| `--baseline SNAPSHOT` | Aucun | Répète les questions d’un instantané et en ajoute de nouvelles |

Avec `--baseline`, l’option `--seed` ne détermine que les questions nouvelles. Les autres options de questions sont refusées.

| Option de `import` | Par défaut | Ce qu’elle fait |
| --- | --- | --- |
| `--model NAME` | Obligatoire | Le nom à noter pour le modèle. `--saved-model NAME` le prend dans un modèle enregistré. |
| `--subject NAME` | `unknown` | D’où viennent les réponses : `consumer` pour une application de conversation, `local` pour un modèle sur votre ordinateur, `agent` pour un programme qui travaille en plusieurs étapes, `api` pour une connexion directe, ou `unknown`. C’est une remarque qui ne change pas les notes. |
| `--execute-code` | Désactivé | [Exécute les programmes Rust reçus](#code-execution) |
| `--out FILE` | Dossier `snapshots` | Où enregistrer l’instantané |

Une entrée de la feuille ressemble à ceci, en raccourci. Ne changez que la dernière ligne :

```json
{
  "task": "replay-002",
  "attempt": 1,
  "prompt": "Solve 9 * (x + (40)) - (-15) = 141 for x...",
  "answer": "-26"
}
```

Une réponse peut avoir au plus 32 Kio. Une réponse laissée à `null` devient **Manquante**, pas fausse. Ne changez pas l’ordre des entrées. Une feuille créée avec `--baseline` est importée comme un nouveau test, vous pouvez donc la comparer à cet instantané, sauf si celui-ci est une simulation. L’application fait le même travail sous [Import manuel](#manual-import).

Aucune des deux commandes n’envoie quoi que ce soit. Ce que vous tapez dans la page d’un modèle va à son fournisseur.

### Commandes de lecture

Ces commandes montrent ce que contient un instantané, vérifient que son fichier est intact et comparent deux instantanés. Elles n’envoient rien et ne modifient rien.

- `inspect` montre les paramètres, les scores et chaque question avec sa réponse et sa note.
- `compare` dit ce qui a changé entre deux instantanés et à quel point c’est sûr. Le plus ancien vient en premier. La commande montre les réponses qui ont changé, et `--details` montre le reste.
- `find` cherche des mots dans les questions et les réponses.
- `verify` vérifie la somme de contrôle, les questions et les scores automatiques.

```sh
modelshot inspect latest --list
modelshot inspect latest --task replay-001 --text
modelshot compare baseline latest --only changed
modelshot find latest "train" --limit 5
modelshot verify latest
```

| Option de `inspect` et `compare` | Ce qu’elle fait |
| --- | --- |
| `--list` | Montre une ligne pour chaque réponse, comme la [carte des réponses](#answer-map) |
| `--task ID` | Montre une question d’après son ID dans la liste, comme `replay-001`, ou d’après son ID ou son numéro dans votre propre benchmark. Un ID l’emporte sur un numéro. `--attempt N` en montre un essai. `--question` est la même option. |
| `--only KIND` | Montre un seul genre de réponses : `below` pour les points perdus, `ungraded` pour les non notées, `waiting` pour celles qui attendent une personne, `all` pour toutes, ou `changed` dans une comparaison |
| `--failures` | Laisse de côté les réponses qui ont tous les points. Dans une comparaison, elle montre les réponses aux questions répétées qui ont perdu des points et celles qui ont perdu leur note. |
| `--search WORDS` | Montre les questions qui ont ces mots dans leur ID, leur catégorie, leur compétence ou leur titre. La catégorie et la compétence fonctionnent aussi ensemble, comme `programming/rust-iterators`. |
| `--text` | Montre la question, la réponse attendue et la réponse telles qu’elles ont été écrites, avec leurs sauts de ligne |
| `--field PART` | Avec `--task`, affiche un seul texte et rien d’autre, pour un fichier ou un autre programme : `question`, `expected`, `answer`, ou `before` dans une comparaison |
| `--skills` | Montre le score de chaque compétence à la place des réponses |
| `--method NAME` | Ne compte que les notes `deterministic`, `ai` ou `human` |

`deterministic` désigne les règles automatiques, `ai` un juge et `human` une personne. Voir [Comment les réponses sont notées](#how-answers-are-graded). Une réponse qui n’a pas de note de ce genre compte alors comme non notée.

Si les questions de votre propre benchmark changent, chacune a une variante répétée et une variante nouvelle. Son numéro désigne alors les deux, le programme vous en demande donc une, comme `replay-001` ou `fresh-001`.

| Option de `compare` | Par défaut | Ce qu’elle fait |
| --- | --- | --- |
| `--details` | Désactivé | Montre tout : les scores et les [tests](#changes-by-task-group) de chaque catégorie, le déroulement de chaque exécution, les paramètres qui diffèrent et les réponses restées les mêmes |
| `--diff` | Désactivé | Montre ligne par ligne en quoi diffèrent les deux réponses à une question |
| `--fresh` | Désactivé | Montre aussi les réponses aux questions nouvelles de l’instantané le plus récent. Elles n’ont pas de réponse précédente. |
| `--threshold N` | 0.05 | Le plus petit écart qui compterait pour vous, de 0 à 1. La valeur 0.05 correspond à 5 points de pourcentage. |
| `--fail-on-regression` | Désactivé | Se termine avec le code de sortie 1 si une question répétée a un score plus bas, ou si aucune ne peut être comparée |

`--fail-on-regression` est faite pour les scripts. Elle réagit à une seule réponse perdue, ce que le hasard seul peut causer. Ce n’est pas une preuve que le modèle a changé. Voir [Degré de certitude d’une comparaison](#how-sure-a-comparison-is). Sans cette option, un mauvais résultat se termine toujours avec 0.

`find` montre les réponses qui contiennent tous les mots, en majuscules ou en minuscules et avec ou sans accents. Il cherche aussi dans la question et dans son nom, et une partie d’un mot plus long suffit. Avec `--baseline SNAPSHOT`, il cherche aussi dans les réponses d’un instantané précédent, et `--limit N` change le nombre de réponses affichées, qui est de 50.

`verify` accepte un ou plusieurs instantanés. Il affiche une ligne avec **Verified** pour chacun, ou dit ce qui ne va pas. Il ne peut pas dire qui a écrit le fichier.

`inspect` et `compare` lisent aussi les exemples de la première version, les fichiers de `modelshot demo --legacy`. Pour ceux-là, n’utilisez aucune option, sauf `--failures` et `--fail-on-regression` de `compare`.

Si vous lisez **incompatible runs**, voir [Deux instantanés ne peuvent pas être comparés](#two-snapshots-cannot-be-compared).

### Commandes de notation et d’évaluation

Ces commandes ajoutent ou recalculent une note sans modifier l’instantané que vous nommez. Le résultat est un nouveau fichier, la note précédente reste donc toujours lisible.

- `regrade` applique de nouveau les règles automatiques aux réponses enregistrées. Il enregistre un nouveau fichier si une note a changé, ou toujours avec `--out`. Voir [Renoter hors ligne](#regrade-offline).
- `review` ajoute une note donnée par une personne. Voir [Évaluer une réponse](#review-an-answer).
- `judge` envoie une réponse rédigée à un second modèle pour qu’il la note. Voir [Juge IA](#ai-judge).

`review` fonctionne en trois étapes. Il donne la liste des réponses qui attendent une personne, en montre une avec ses critères, et enregistre vos décisions :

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

Une décision est `pass` (rempli) ou `fail` (non rempli), un deux-points et la raison, qui peut avoir jusqu’à 2 048 octets, soit environ 2 000 lettres. Une réponse rédigée en demande une pour chaque critère, dans le même ordre. Toute autre réponse demande une seule décision en tout, qui l’emporte sur la note automatique. La réponse doit être complète.

| Option | Par défaut | Ce qu’elle fait |
| --- | --- | --- |
| `--task ID` | Obligatoire pour `judge` | La question à lire ou à noter, pour `review` et `judge`. Elle accepte les mêmes noms que `inspect`. |
| `--attempt N` | 1 | Quel essai, pour `review` et `judge` |
| `--reviewer NAME` | Obligatoire pour une note | Qui donne la note, pour `review`. Le nom est enregistré dans l’instantané. |
| `--mark MARK` | Aucune | Une décision, pour `review`. Répétez-la pour chaque critère. |
| `--verdict FILE` | Aucun | Les décisions dans un fichier, jusqu’à 64 Kio, ou `-` pour l’entrée standard |
| `--offline` | Toujours activé | Pour `regrade`. Elle n’a pas d’effet, car `regrade` n’envoie jamais rien. |
| `--out FILE` | Dossier `snapshots` | Où enregistrer le nouvel instantané |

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

`judge` n’accepte qu’une réponse rédigée complète. Il accepte aussi les [options de modèle](#capture-and-repeat-commands), de `--provider` à `--key-from`. Nommez le juge avec `--provider` et `--model`, ou avec `--saved-model`. Une simulation ne peut pas être juge. Un fournisseur dans le cloud a besoin de `--allow-remote` et de sa clé. Avec `--dry-run`, la commande montre ce qui serait envoyé et ce qui manque encore, et n’envoie rien.

> Un juge reçoit la question, les règles de notation, la réponse attendue et la réponse. Chaque requête à un fournisseur dans le cloud peut coûter de l’argent.

Si la réponse du juge n’est pas une note utilisable, le nouvel instantané garde cette réponse et la note précédente, et la commande se termine avec le code de sortie 1.

### Commandes d’export et d’historique

Écrivent un rapport que d’autres peuvent lire sans Modelshot, donnent la liste des instantanés que vous avez enregistrés et enregistrent les réponses d’une exécution interrompue.

```sh
modelshot history --last 5
modelshot trend
modelshot export latest --baseline baseline --out report.html
```

| Option de `export` | Par défaut | Ce qu’elle fait |
| --- | --- | --- |
| `--baseline SNAPSHOT` | Aucun | Ajoute une comparaison avec cet instantané précédent |
| `--format NAME` | D’après le nom du fichier, ou `html` | `html` pour lire dans un navigateur, `json` pour d’autres programmes |
| `--redact` | Désactivé | Laisse de côté les questions, les réponses, les noms et les paramètres |
| `--with-history` | Désactivé | Ajoute les scores d’instantanés précédents comparables de votre liste. Pas en même temps que `--redact` ou `--method`. |
| `--method NAME` | La note valable la plus récente | N’utilise que les notes `deterministic`, `ai` ou `human`. Avec `ai` et `human`, le rapport laisse de côté les réponses qui n’ont pas de note de ce genre. |
| `--out FILE` | Voir ci-dessous | Le nouveau rapport, ou un dossier pour lui. Un nom sans `.html` ni `.json` reçoit l’extension. |

Sans `--out`, le rapport d’un instantané que vous avez nommé par son fichier va à côté de ce fichier. Tout autre va dans le dossier `exports` de votre dossier de données.

> Un rapport complet contient toutes les questions et toutes les réponses. Lisez [Informations privées](#private-information) avant d’en partager un.

`--with-history` a besoin d’au moins deux exécutions complètes du même modèle et des mêmes questions dans votre dossier `snapshots`, celle-ci comprise. Sinon, le rapport est enregistré sans le graphique de l’historique, et un message le dit.

| Option de `history` | Par défaut | Ce qu’elle fait |
| --- | --- | --- |
| `--search WORDS` | Tous | Montre les instantanés dont le modèle, le fournisseur, le benchmark, le type et la date contiennent tous ces mots |
| `--model NAME` | Tous les modèles | Montre un seul modèle. Écrivez le nom exact. |
| `--since TIME` | Tous | Montre ce qui a été enregistré depuis ce moment : une durée comme `7d`, ou une date comme `2026-12-01` |
| `--last N` | Tous | Ne montre que les plus récents, en ce nombre |
| `--json` | Désactivé | Affiche la liste pour d’autres programmes, avec l’ID complet et le chemin de chaque instantané |
| `--threshold N` | 0.05 | De combien le score des questions répétées doit bouger pour être appelé un changement, de 0 à 1 |
| `--rebuild` | Désactivé | [Reconstruit d’abord l’index](#rebuild-index) |

La liste montre les instantanés de votre dossier `snapshots`, les plus anciens en premier. Chacun a une ligne avec le début de son ID, l’heure, les scores et le modèle. `inspect` et `--json` montrent le chemin d’un fichier. Un instantané que vous avez enregistré ailleurs avec `--out` n’y figure pas. Les fichiers illisibles, les copies et les exécutions interrompues ont leurs propres lignes.

`trend` suit les exécutions du même modèle, avec les mêmes paramètres et les mêmes questions, et montre comment le score a bougé de l’une à la suivante. Sans nom, il prend l’exécution complète la plus récente. Il a les options `--threshold` et `--json`. Il n’explique pas pourquoi un score a bougé. À partir de trois exécutions, trois nombres en points de pourcentage figurent sous la liste :

- **change per run** est de combien le score bouge en moyenne d’une exécution à la suivante, si l’on voit toutes les exécutions comme une seule ligne droite.
- **largest step** est le plus grand mouvement entre deux exécutions qui se suivent.
- **largest fall from an earlier high** est la plus grande distance d’un score sous le meilleur score qui le précède.

Les derniers mots comparent ces nombres à `--threshold`, dans cet ordre. **abrupt change** signifie que le plus grand mouvement l’atteint. **gradual change** signifie qu’aucun mouvement seul ne l’atteint, mais que le changement par exécution, additionné de la première à la dernière, l’atteint. **fall from an earlier high** signifie que seule la plus grande baisse l’atteint. Sinon, vous lisez **below threshold**.

`recover` enregistre les réponses d’une exécution interrompue. Si le programme ou l’ordinateur s’arrête pendant une exécution avec un modèle réel, un fichier qui se termine par `.pending` reste dans le dossier `snapshots`, ou à côté du fichier que vous avez nommé avec `--out`. `modelshot recover` donne la liste de ceux de votre dossier. Avec le nom d’un fichier, ou avec le nom que vous avez donné à `--out`, il en fait un instantané :

```sh
modelshot recover capture-1700000000000-4242.pending
```

Rien n’est envoyé de nouveau. Le nouvel instantané est partiel. La première question sans réponse est **Interrompue**, les autres sont **Annulées**. Un fichier `.pending` de votre dossier `snapshots` va dans le dossier `recovered`. Avec `--keep` ou `--out`, il reste où il est, et `modelshot recover` continue à l’afficher dans la liste. Un fichier à côté d’un fichier de `--out` y reste. Supprimez-le après avoir enregistré ses réponses, car aucune exécution ne peut utiliser ce nom avant. `--out FILE` choisit où enregistrer l’instantané. La requête qui était en cours à la fin peut tout de même être facturée. Un fichier endommagé figure dans la liste avec la raison et sans commande. Voir [Exécutions interrompues, fichiers endommagés ou en double](#interrupted-damaged-and-duplicate-files).

### Commandes des benchmarks

Écrivez vos propres questions avec n’importe quel éditeur de texte, essayez-y des réponses, et ajoutez, lisez ou partagez les benchmarks de votre bibliothèque. Ces commandes n’envoient rien.

```sh
modelshot benchmark new --example --out quiz.json
modelshot benchmark check quiz.json
modelshot benchmark try quiz.json --question 1 --answer 85
modelshot benchmark save quiz.json
modelshot snapshot --model mock:perfect --pack Everyday-questions
```

`new` écrit une feuille de questions, un fichier `.json` avec vos questions. Ouvrez-la dans n’importe quel éditeur de texte, modifiez-la et enregistrez-la. `check` nomme tout ce qui manque. `try` dit si une réponse compterait comme juste, et pourquoi. `save` fait de la feuille un benchmark terminé dans votre bibliothèque.

| Commande | Ce qu’elle fait |
| --- | --- |
| `list` | Montre les tailles intégrées, l’exemple public et [votre bibliothèque](#your-library) |
| `show NAME` | Décrit un benchmark. `--questions` affiche toutes ses questions. |
| `new` | Commence un benchmark, vide, à partir de l’exemple ou d’un tableur |
| `edit NAME` | Crée une nouvelle version d’un benchmark. La précédente reste. |
| `check FILE` | Énumère tout ce qui manque ou qui est faux dans une feuille de questions, un benchmark ou un tableau |
| `try FILE` | Essaie une réponse à une question |
| `save SHEET` | Enregistre une feuille de questions dans votre bibliothèque |
| `add FILE` | [Ajoute un benchmark terminé](#import-a-benchmark) que quelqu’un vous a envoyé |
| `export NAME --out FILE` | [Écrit une copie à partager](#export-a-benchmark) |

`NAME` est le nom dans votre bibliothèque, un nom avec sa version comme `Quiz@2`, le mot `example` ou un fichier. Sans version, il désigne la plus récente. Si deux benchmarks différents ont le même nom et la même version, le nom ne désigne aucun des deux. Indiquez alors le chemin du fichier, que `list` montre.

**Lire un benchmark**

`list` a `--search WORDS` et `--json`. Voici les options de `show` :

| Option de `show` | Ce qu’elle fait |
| --- | --- |
| `--questions` | Affiche chaque question avec sa réponse |
| `--question N` | Affiche une question, d’après son ID ou son numéro |
| `--version-of-question N` | Seulement cette variante d’une question qui en a plusieurs |
| `--field PART` | Affiche un seul texte de la question et rien d’autre : `question`, `answer` ou `explanation` |
| `--hide-answers` | Laisse de côté les réponses, les explications et les critères |
| `--seed N` | Quelles questions d’une taille intégrée montrer |

**Écrire un benchmark**

`new` peut lire les questions dans un tableau qu’un tableur a enregistré au format CSV ou TSV. La première colonne est la question, la deuxième la réponse, et une troisième peut dire pourquoi :

```sh
modelshot benchmark new --from questions.csv --out my-quiz.json
```

| Option de `new` et `edit` | Ce qu’elle fait |
| --- | --- |
| `--out SHEET` | Écrit une feuille de questions à modifier. Sans elle, le benchmark va tout de suite dans votre bibliothèque, ce qui demande des questions. |
| `--from FILE` | Prend les questions dans un tableau. `-` les lit dans l’entrée standard. |
| `--name TEXT` | Le nom du benchmark |
| `--rotating` | Donne à chaque question [plusieurs variantes](#several-versions-of-a-question) |
| `--no-finish` | N’ajoute pas la ligne qui demande au modèle de terminer par « The answer is: X ». Dans `edit`, elle accompagne `--from` et vaut pour ces questions. Pour les autres, changez `ask_to_finish` dans la feuille. |
| `--example` | Pour `new`. Commence avec trois questions toutes prêtes. |
| `--rule RULE` | Pour `new`. [Comment les réponses sont vérifiées](#how-to-check-the-reply) : `short`, `exact`, `json` ou `written` |
| `--dry-run` | Pour `new`. Montre ce qui serait créé et n’écrit rien. |
| `--only LIST` | Pour `edit`. Garde certaines questions, comme `1-10,15`. Les ID fonctionnent aussi. |
| `--fixed` | Pour `edit`. Ne garde que la première variante de chaque question. |

Dans `new` et `save`, `--next-version` prend la prochaine version libre quand votre bibliothèque a déjà celle-ci. Si rien n’a changé depuis la version la plus récente, rien n’est enregistré. Pour `add`, `--keep-both` ajoute un benchmark même si un autre a le même nom et la même version. Dès lors, seul le chemin du fichier dit lequel des deux vous voulez, et la commande nomme les deux chemins. Si vous ajoutez une version plus élevée, le nom seul mène à celle-là, et la commande indique comment atteindre la précédente.

Un benchmark qui s’appelle `quick`, `standard` ou `thorough` comme une taille intégrée a aussi besoin de sa version, comme `quick@1`.

`try` a besoin de `--question N` et de la réponse : `--answer TEXT`, ou `--answer-file FILE` pour une longue réponse. Une question avec plusieurs variantes accepte aussi `--version-of-question N`.

Une feuille de questions s’explique elle-même dans ses premières lignes. Elle a les champs `name`, `version`, `author`, `source` et `license` pour tout le benchmark, et une liste de questions. Chaque question a besoin de `question` et de `answer`. Les champs `rule`, `ask_to_finish`, `explanation`, `topic`, `skill`, `level` et `id` peuvent être omis.

### Commandes de la marketplace

Trouvez et téléchargez des benchmarks que des personnes partagent, ou créez votre propre liste partagée. Trois commandes lisent une liste, et trois ne travaillent qu’avec des fichiers sur votre ordinateur.

```sh
modelshot marketplace list --search sql
modelshot marketplace show read-sql
modelshot marketplace get read-sql
```

- `list` montre les benchmarks proposés, chacun avec son nom court, sa version, son titre, son résumé, son nombre de questions, sa langue, ses conditions et son auteur.
- `show NAME` décrit un benchmark, avec son auteur, ses versions et sa première question. La commande nomme un auteur précédent ou des conditions précédentes quand le fichier en contient.
- `get NAME` télécharge un benchmark, le vérifie et l’ajoute à [votre bibliothèque](#your-library), où l’application le trouve aussi. Le faire deux fois ne change rien.

`NAME` peut avoir une version, comme `read-sql@1`. Sans version, vous obtenez la plus récente.

> Ces trois commandes lisent à chaque fois la liste sur `api.modelshot.dev`, sauf si vous ajoutez `--offline` à `list` ou à `show`. Le serveur voit votre adresse réseau, comme tout site web. Elles n’envoient ni clé, ni instantané, ni benchmark, et ne coûtent rien.

| Option | Par défaut | Ce qu’elle fait |
| --- | --- | --- |
| `--search WORDS` | Tous | Pour `list`. Garde les benchmarks dont la description contient chaque mot. |
| `--language NAME` | Toutes | Pour `list`. Garde une langue, d’après son code ou son nom anglais, comme `es` ou `Spanish`. |
| `--topic NAME` | Tous | Pour `list`. Garde un sujet. Répétez-la pour plusieurs à la fois. |
| `--topics` | Désactivé | Pour `list`. Montre les langues et les sujets avec le nombre de benchmarks. |
| `--sort ORDER` | `newest` | Pour `list`. Commence par les plus récents avec `newest`, ou, dans une marketplace avec des comptes, avec `downloads` ou `rating`. |
| `--json` | Désactivé | Pour `list`. Affiche la liste pour d’autres programmes. |
| `--version V` | La plus récente | Pour `show` et `get`. Choisit une version précédente, comme `NAME@V`. |
| `--questions` | Désactivé | Pour `show`. Télécharge le benchmark, affiche les crédits du fichier et chaque question avec sa réponse attendue, et n’enregistre rien. |
| `--offline` | Désactivé | Pour `list` et `show`. Lit la copie de la dernière liste et ne contacte personne. |
| `--out FILE` | Votre bibliothèque | Pour `get`. Écrit un nouveau fichier au lieu de l’ajouter à la bibliothèque. |
| `--keep-both` | Désactivé | Pour `get`. L’ajoute même si votre bibliothèque a un autre benchmark avec ce nom et cette version. Seul le chemin du fichier dit alors lequel vous voulez. |
| `--from PLACE` | La marketplace de Modelshot | Pour les trois. Lit une autre marketplace, une adresse `https` ou un dossier. Elle l’emporte sur la variable `MODELSHOT_MARKETPLACE`. |

Essayez un benchmark avec une simulation avant d’interroger un modèle réel :

```sh
modelshot snapshot --model mock:perfect --pack read-sql
```

**Une liste à vous**

Une marketplace est un dossier qui contient le fichier `index.json` et un dossier `listings` avec un fichier pour chaque benchmark. Elle peut se trouver sur un disque partagé ou sur un serveur web avec une adresse `https`. Ces commandes la remplissent et n’envoient rien. Ici, `my-quiz` est un benchmark de votre bibliothèque :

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

| Option de `prepare` | Par défaut | Ce que c’est |
| --- | --- | --- |
| `--title TEXT` | Obligatoire | Le titre dans la liste, de 3 à 80 caractères |
| `--summary TEXT` | Obligatoire | Ce qu’il teste, de 20 à 280 caractères |
| `--author NAME` | Du benchmark | Le nom que tout le monde voit, de 2 à 200 caractères |
| `--topics LIST` | Obligatoire | D’un à cinq sujets séparés par des virgules, chacun de 2 à 24 lettres, chiffres ou traits d’union. Les majuscules et les accents sont changés en lettres simples, et les espaces en traits d’union. |
| `--language CODE` | `en` | La langue des questions, un code de deux ou trois lettres minuscules. `mul` signifie plusieurs langues. |
| `--name NAME` | Celui du benchmark | Un autre nom court |
| `--version V` | Celle du benchmark | Une autre version |
| `--own-work` | Désactivé | Ne mentionne pas un auteur précédent que nomme le benchmark, car c’était vous |
| `--terms NAME` | Du benchmark, ou `CC-BY-4.0` | Les [conditions de réutilisation](#share-your-own-benchmark) : `CC-BY-4.0`, `CC0-1.0`, `CC-BY-SA-4.0`, `MIT` ou `Apache-2.0`. Si le benchmark en a d’autres, elles restent dans le fichier et dans la liste, sauf `Private` et `Check original terms`. |
| `--out FILE` | Obligatoire sans `--dry-run` | Nom du nouveau fichier |
| `--dry-run` | Désactivé | Vérifie tout et n’écrit rien |

`prepare` refuse un texte qui ressemble à une clé API. Une ligne qui commence par **Check before you share it** signale une adresse e-mail ou un dossier d’un ordinateur personnel, avec le numéro de la question. Elle signale aussi un auteur et des conditions que le benchmark avait déjà. Les conditions précédentes s’appliquent toujours, ne le partagez donc que si elles le permettent. Le fichier est tout de même enregistré. Si quelque chose est faux, corrigez le benchmark et préparez-le de nouveau sous un nouveau nom.

`accept FILE` vérifie de nouveau le fichier préparé, le copie dans le dossier et met la liste à jour. `index` réécrit la liste à partir des fichiers, par exemple après que vous avez supprimé l’un d’eux.

| Option | Par défaut | Ce qu’elle fait |
| --- | --- | --- |
| `--catalog FOLDER` | Obligatoire | Le dossier de la marketplace, pour `accept` et `index`. Il doit exister. |
| `--check` | Désactivé | Pour `index`. Ne change rien et se termine avec le code de sortie 1 si un fichier ou la liste n’est pas en ordre. |

Les deux commandes respectent ces règles :

- Une version publiée ne change jamais. Donnez une nouvelle version à un benchmark corrigé dans l’[éditeur](#version-and-credits).
- Un nom court appartient à son premier auteur.
- Deux benchmarks avec des noms courts différents ne peuvent pas avoir le même titre, ni les mêmes questions et réponses dans le même ordre.

> Un fichier publié contient chaque question et chaque réponse attendue. Le retirer du dossier n’atteint pas les copies que des personnes ont déjà.

### Commandes du compte de la marketplace

Ces commandes font dans le terminal ce que les pages de la marketplace font avec un compte. Elles partagent la connexion avec l’application, il suffit donc de se connecter une fois.

```sh
modelshot marketplace login
modelshot marketplace prepare my-quiz \
    --title "Dates and calendars" \
    --summary "Counts days, finds weekdays and compares time zones." \
    --author "Your name" --topics "dates, planning" --out dates.json
modelshot marketplace publish dates.json
```

La dernière commande ne publie encore rien. Elle dit où lire les conditions et quelle est leur date. Répétez-la avec cette date, comme dans `--accept-terms 2026-12-22`, pour les accepter et confirmer que vous avez le droit de partager le fichier.

| Commande | Ce qu’elle fait |
| --- | --- |
| `login` | Montre un code pour [se connecter](#sign-in-to-a-marketplace) et attend |
| `logout` | Déconnecte ici, ou sur tous vos ordinateurs avec `--everywhere` |
| `account` | Montre vos benchmarks, vos avis et vos signalements dans [votre compte](#marketplace-account) |
| `publish FILE` | [Publie](#publish-a-benchmark) un fichier que `prepare` a écrit |
| `withdraw NAME VERSION` | Retire une version, avec `--yes` |
| `ratings NAME` | Montre les avis sur un benchmark |
| `rate NAME` | [Donne un avis](#rate-a-shared-benchmark) avec `--stars N`, et un commentaire dans `--text`. Sans `--text`, un commentaire précédent reste, et `--text ""` le supprime. |
| `unrate NAME` | Supprime votre avis. Seul le texte disparaît si un modérateur l’a masqué. |
| `report NAME` | [Signale](#report-a-shared-benchmark) un problème avec `--reason` et `--detail` |
| `unreport NUMBER` | Supprime votre signalement. `account` montre son numéro. |
| `delete-account` | Supprime le compte et ce qu’il a publié, avec `--yes` |
| `moderate` | Le travail des [modérateurs](#moderation-page) |

| Option | Ce qu’elle fait |
| --- | --- |
| `--accept-terms DATE` | Accepte les conditions de cette date dans `publish` |
| `--accept-remarks` | Publie avec les adresses e-mail ou les chemins personnels trouvés. Une clé l’empêche toujours. |
| `--version VERSION` | Signale ou masque cette version. Sans elle, un signalement porte sur la plus récente. |
| `--reason NAME` | `wrong` (faux), `copied` (copié), `private` (privé), `harmful` (nuisible) ou `other` (autre) |
| `--detail TEXT` | Ce que les modérateurs doivent savoir, au moins 10 caractères |
| `--nameless` | N’indique pas votre nom GitHub dans le signalement |
| `--yes` | Confirme `withdraw`, `delete-account` et `moderate close-account`. Sans elle, ils disent seulement ce qui se passerait. |
| `--from ADDRESS` | Utilise une autre marketplace, d’après son adresse `https`. Les commandes que propose un message l’ont alors aussi. |

Les modérateurs utilisent d’abord `moderate list`. `moderate read NAME VERSION` affiche les crédits du fichier et chaque question, et à la fin la commande qui approuve exactement ce fichier, avec son `--sha256`. `moderate hide NAME` a besoin de `--version` ou de `--every-version`, et de la raison dans `--note`. Il clôt aussi les signalements ouverts sur ce qu’il masque. `moderate ratings NAME` montre le numéro de chaque compte, que `moderate hide-rating NAME` prend dans `--account`. Modelshot ne permet pas de revenir sur un masquage, et aucune des deux commandes ne redemande confirmation. `moderate close-reports NAME VERSION` clôt les signalements jusqu’au numéro donné dans `--report`. `moderate close-account NUMBER` a besoin de `--yes`.

> Si vous lisez **The answer did not arrive, so this may have been done.**, la connexion a été coupée après le départ de votre requête. Regardez avec `account` avant de la répéter. Après `delete-account`, ne vous connectez pas pour regarder, car cela créerait un nouveau compte.

### Commandes des clés et des modèles

Conservez la clé d’un fournisseur dans le cloud, voyez quels modèles un fournisseur propose, et donnez un nom aux modèles et aux paramètres que vous utilisez souvent.

**Quelle clé utilise une exécution**

Sans option, une exécution prend la clé dans la variable d’environnement du fournisseur, une valeur nommée que le terminal transmet aux programmes qu’il démarre. S’il n’y en a pas, elle prend la clé que vous avez enregistrée ici ou dans l’application. Les variables sont `OPENAI_API_KEY`, `ANTHROPIC_API_KEY`, `GEMINI_API_KEY` et `OPENROUTER_API_KEY`.

> Une clé enregistrée ne donne aucune autorisation. Une exécution avec un fournisseur dans le cloud a besoin de `--allow-remote` à chaque fois.

| Valeur de `--key-from` | D’où vient la clé |
| --- | --- |
| `auto` | De la variable, ou sinon de la clé enregistrée |
| `env` | Seulement de la variable |
| `saved` | Seulement de la clé enregistrée |
| `ask` | Vous la saisissez. Elle n’est ni affichée ni enregistrée. |
| `stdin` | D’une ligne de l’entrée standard |

**Enregistrer une clé**

`key` garde une clé dans le trousseau de mots de passe de votre système, le même endroit que l’application [utilise](#remember-a-key). Cela fonctionne sous Windows, et sous Linux avec GNOME Keyring. Sous macOS, rien n’est enregistré, utilisez donc la variable ou `--key-from ask`.

| Commande | Ce qu’elle fait |
| --- | --- |
| `key list` | Dit quelle clé une exécution utiliserait pour chaque fournisseur. Elle n’ouvre rien et ne contacte personne. |
| `key save PROVIDER` | Demande la clé, ne l’affiche pas et l’enregistre. `--stdin` la lit dans l’entrée standard, et `--from-env` prend celle de la variable. |
| `key check PROVIDER` | Demande au fournisseur s’il accepte la clé. Aucune question d’un benchmark n’est envoyée. |
| `key unlock` | Ouvre le trousseau de mots de passe, si votre système l’avait verrouillé |
| `key forget PROVIDER` | Supprime la clé enregistrée. Le trousseau en a une pour chaque fournisseur, cela vaut donc aussi pour vos autres dossiers de données. La clé elle-même fonctionne encore jusqu’à ce que vous la supprimiez chez le fournisseur. |

**Modèles d’un fournisseur**

```sh
modelshot models --provider ollama
```

`models` affiche la [liste](#models-of-a-provider) que donne le fournisseur. `--search WORDS` en garde une partie, `--model ID` dit si un modèle est dans la liste, et `--json` l’affiche pour d’autres programmes. `key check` et `models` ne contactent un fournisseur dans le cloud qu’avec `--allow-remote`. Ils envoient la clé et aucune question.

**Modèles enregistrés**

```sh
modelshot saved model add ollama llama3.2 --name home
modelshot snapshot --saved-model home
```

`saved model` a `list`, `add`, `edit` et `delete`. Ils changent aussi les [modèles enregistrés](#saved-models) de l’application.

| Option | Ce qu’elle fait |
| --- | --- |
| `--name NAME` | Pour `add` et `edit`. Un nom court à vous. |
| `--endpoint URL` | Pour `add` et `edit`. L’adresse d’un serveur sur cet ordinateur. |
| `--from SNAPSHOT` | Pour `add`. Enregistre le modèle d’un instantané. |
| `--id ID` | Pour `edit`. Un autre ID de modèle. |
| `--unset WORD` | Pour `edit`. Retire le `name` ou l’`endpoint`. |
| `--provider NAME` | Pour `list`. Seulement les modèles de ce fournisseur. |
| `--json` | Pour `list`. L’affiche pour d’autres programmes. |

**Profils de paramètres**

```sh
modelshot saved profile add careful --temperature 0 --retries 2
modelshot snapshot --saved-profile careful --dry-run \
    --provider ollama --model llama3.2
```

`saved profile` a `list`, `show`, `add`, `edit`, `copy` et `delete`. `add` et `edit` acceptent les options de paramètres d’un [instantané](#capture-and-repeat-commands), de `--system` à `--max-requests`. `edit` accepte aussi `--name` pour un nouveau nom et `--unset` pour un paramètre qui revient à sa valeur par défaut. `add` peut partir d’un instantané avec `--from SNAPSHOT`, et `--with-system-prompt` prend aussi son prompt système. `show` avec `--provider` et `--model`, ou avec `--saved-model`, dit ce qu’une exécution demanderait à ce modèle.

Si vous lisez que `saved.json` est illisible, `modelshot saved reset` met le fichier de côté et commence une liste vide.

### Commandes de plan d’étude

Ces commandes vous aident à préparer une étude rigoureuse. Elles vérifient si les niveaux de difficulté se comportent comme prévu, estiment combien de questions il vous faut, et testent la protection contre les programmes reçus.

`calibrate` vous aide à voir si le niveau 3 est vraiment plus difficile que le niveau 1. Il regroupe les scores des questions nouvelles par compétence et par niveau. Donnez-lui plusieurs instantanés du même modèle avec les mêmes paramètres et le même nombre d’essais. Une question qui figure deux fois ne compte qu’une fois.

```sh
modelshot calibrate latest
```

| Option de `calibrate` | Par défaut | Ce qu’elle fait |
| --- | --- | --- |
| `--method NAME` | `deterministic` | Quelles notes utiliser : `deterministic`, `ai` ou `human` |
| `--json` | Désactivé | Affiche le score de chaque question pour d’autres programmes, sans son texte |

Une fourchette à 95 % n’apparaît que pour un ensemble d’au moins 12 questions notées dont les scores ne sont pas tous égaux. Sinon, vous lisez **95% interval unavailable**. Quelques instantanés en disent peu sur les niveaux en général. Un benchmark fixe n’a pas de questions nouvelles, il n’y a donc rien à regrouper.

`power` vous aide à décider combien de questions il vous faut. Il estime à quelle fréquence une comparaison remarquerait un changement réel. Vous indiquez ce que vous attendez :

| Option de `power` | Par défaut | Ce qu’elle fait |
| --- | --- | --- |
| `--pairs N` | Obligatoire | Nombre de questions répétées, de 1 à 256 |
| `--discordance N` | Obligatoire | Part des questions qui changent dans un sens ou dans l’autre, au-dessus de 0 et jusqu’à 1 |
| `--effect N` | Obligatoire | Part perdue moins part gagnée, ou l’inverse. Elle ne peut pas dépasser la discordance. |

```sh
modelshot power --pairs 50 --discordance 0.30 --effect 0.15
```

Ici, 30 % de 50 réponses changent, et un sens l’emporte de 15 points de pourcentage. Le résultat est 40,67 %. Une étude de cette taille manquerait un tel changement plus souvent qu’elle ne le trouverait. Un effet négatif donne le même résultat qu’un effet positif. L’estimation suppose un seul essai par question, juste ou faux, et des questions indépendantes.

`sandbox` n’a pas d’options. Il vérifie si cet ordinateur peut exécuter des programmes Rust écrits par un modèle dans un conteneur isolé, ce qui demande Docker sous Linux. Il affiche le nom de l’image nécessaire, c’est-à-dire le système préparé à l’intérieur du conteneur. Modelshot ne la télécharge jamais de lui-même. S’il manque quelque chose, la commande le nomme et se termine avec le code de sortie 1. Les exécutions sans `--execute-code` n’en ont pas besoin. Voir [Exécution de code](#code-execution).

## En cas de problème

### L’application ne démarre pas

Que faire si aucune fenêtre n’apparaît, ou si l’application se ferme aussitôt. Vos instantanés enregistrés ne sont pas touchés.

Démarrez l’application depuis un terminal et lisez la dernière ligne. Elle nomme ce qui manque, en anglais.

```sh
modelshot-desktop
```

Si vous avez reçu l’application sous la forme d’un paquet, ouvrez le terminal dans son dossier. Sous Linux, saisissez `./modelshot-desktop`, sur un Mac `./Modelshot.app/Contents/MacOS/modelshot-desktop`. La ligne commence par `Modelshot desktop`. Sous Windows, l’application n’affiche rien, lancez donc `.\modelshot.exe init` dans PowerShell. Cette commande montre les messages sur le dossier de données.

| La ligne contient | Ce qu’il faut faire |
| --- | --- |
| **A graphical session is required.** | Le terminal n’a pas d’écran, par exemple sur un ordinateur distant. Démarrez l’application depuis le bureau, ou utilisez la [ligne de commande](#command-line-basics). |
| **Missing Linux keyboard libraries.** | Installez les paquets ci-dessous. |
| **MODELSHOT_HOME must be an absolute path** | La variable contient un chemin court comme `work`. Écrivez-le en entier, comme `/home/ana/work`, ou supprimez la variable. |
| **could not find a user data folder. Set MODELSHOT_HOME** | Le système n’indique pas de dossier personnel. Définissez la variable. Voir [Dossier de données](#data-folder). |
| **local storage error** | Le dossier de données ne peut pas être créé ou lu. Le reste de la ligne en donne la raison, comme une autorisation manquante ou un disque plein. |
| **Failed to open connection to X server** | La variable `DISPLAY` nomme un écran qui ne répond pas. Démarrez l’application depuis un terminal à l’intérieur de votre bureau. |
| Un autre texte avec **winit** ou **glutin** | Le pilote graphique ou la session de bureau a un problème. Mettez le pilote à jour. Sous Linux, installez aussi les paquets ci-dessous. |

Sous Debian ou Ubuntu :

```sh
sudo apt-get install libx11-6 libxcursor1 libxi6 libxrandr2 \
  libxcb1 libxkbcommon0 libxkbcommon-x11-0 libwayland-client0 \
  libegl1 libgl1 libgl1-mesa-dri
```

Sous Windows, l’application a besoin de Direct3D 12. Si aucune fenêtre n’y apparaît, mettez à jour Windows et le pilote graphique.

Si le système dit que le programme ne peut pas être exécuté, le paquet est peut-être destiné à un autre processeur ou à un autre système. Prenez celui qui convient au vôtre. Les paquets ne sont pas signés par un éditeur vérifié, votre système peut donc vous avertir. Laissez sa protection activée, et n’ignorez jamais un avertissement selon lequel l’application est endommagée ou dangereuse. Comparez le paquet à sa somme de contrôle sur la [page des versions](https://github.com/occarjlg6/modelshot/releases), ou compilez l’application à partir du code source.

Si la fenêtre s’ouvre mais n’a pas l’aspect normal, avec un texte trop grand ou trop petit, appuyez sur Ctrl et `0`. Voir [Taille du texte](#text-size). Pour ramener toute l’apparence à son état d’origine, utilisez [Rétablir les valeurs par défaut](#restore-defaults).

Si la fenêtre s’ouvre avec un message, l’application fonctionne :

- **L’instantané épinglé est introuvable ou a changé, plus rien n’est donc épinglé. Choisissez une référence dans Instantanés.** Le fichier a été déplacé, supprimé ou modifié. Épinglez une autre [référence](#baseline).
- **Impossible de lire preferences.json. Modelshot a démarré avec les valeurs par défaut hors ligne.** Voir [Préférences endommagées](#damaged-preferences).
- **Impossible d’ouvrir**, puis le nom d’un fichier que vous avez ouvert en même temps que l’application. Voir [Un fichier ne s’ouvre pas](#a-file-does-not-open).

### Une exécution ne démarre pas

Que faire si le bouton d’une exécution reste grisé, ou si un message apparaît à la place d’une exécution. Dans les deux cas, aucune question n’a été envoyée et rien n’a été facturé.

Si le bouton principal est grisé, la ligne en dessous dit ce qui manque :

| Ligne sous le bouton | Ce qu’il faut faire |
| --- | --- |
| **Saisissez un identifiant de modèle pour continuer.** | Saisissez le [nom](#model-identifier) exact que le fournisseur utilise, ou choisissez-le avec **Charger les modèles**. |
| **Saisissez un nom de modèle pour importer les réponses.** | Saisissez le nom du modèle qui a donné les réponses. |
| **Corrigez le problème ci-dessus pour continuer.** | La raison figure en rouge dans le formulaire. |
| **Corrigez le problème à côté de ce panneau pour continuer.** | La raison figure en rouge à côté du panneau. |
| **Il manque encore une clé API et votre autorisation.** | Saisissez la [clé API](#api-key) et cochez la case pour [autoriser l’exécution](#authorize-a-run). La ligne ne nomme que ce qui manque. |
| **Corrigez la fréquence pour continuer.** | Écrivez la [fréquence](#interval) sous la forme d’un nombre et d’une unité, comme `30m`. |
| **La référence et le modèle doivent être tous deux réels ou tous deux simulés.** | Une planification compare chaque exécution à la référence. Choisissez un modèle du même genre que la [référence](#baseline), ou une autre référence. |
| **Les imports manuels ne peuvent pas être planifiés. Choisissez un autre fournisseur.** | Ce texte remplace le bouton. Une planification a besoin d’un modèle qui répond tout seul. |

Si un texte en rouge nomme une valeur, cette valeur est hors de ses limites, comme **La température doit être comprise entre 0 et 2.** Écrivez les décimales avec un point, comme dans `0.7`. Les champs facultatifs peuvent rester vides. Les valeurs se trouvent sous **Paramètres avancés** ou sur la page qui précède l’exécution. D’autres textes en rouge :

- Un texte qui commence par **L’adresse du serveur doit être http://** signifie que l’[adresse du serveur](#server-address) contient un chemin comme `/v1`, ou nomme un autre ordinateur. Écrivez-la comme `http://127.0.0.1:8080`.
- **Le prompt système dépasse 16 Kio.** Raccourcissez le [prompt système](#system-prompt). 16 Kio font environ 16 000 lettres simples.
- **La graine doit être un nombre entier compris entre 0 et 18446744073709551615.** Vous pouvez aussi laisser la [graine](#seed) vide.
- **Ce n’est pas un identifiant de modèle de Google Gemini. Écrivez-le sans « models/ » au début.** Saisissez seulement le nom simple.
- **Refus d’utiliser ou d’enregistrer des données qui contiennent la clé d’un fournisseur** signifie que votre clé API se trouve dans une question, un nom ou un prompt système. Retirez-la de là.
- **Impossible de générer une question différente** signifie qu’aucune autre question n’a pu être créée à partir de ce nombre. Utilisez une autre [graine](#seed).

Si le message concerne la clé API :

| Message | Ce qu’il faut faire |
| --- | --- |
| **Cela ressemble à une clé pour OpenRouter, pas pour OpenAI.** | Choisissez le fournisseur auquel appartient la clé. |
| **Cette clé n’est pas complète. Copiez-la de nouveau, sans espaces.** | Il manque une partie de la clé, ou autre chose a été copié avec elle. |
| **OpenAI n’a pas accepté cette clé. Copiez-la de nouveau ou créez-en une autre.** | Le fournisseur a refusé la clé. Regardez dans votre compte si elle existe encore. |

Si la liste des modèles n’apparaît pas, vous pouvez tout de même lancer l’exécution. **Charger les modèles** vous aide seulement à choisir un nom, et vous pouvez saisir le nom exact à la place.

| Message | Ce qu’il faut faire |
| --- | --- |
| **Rien ne répond à l’adresse http://127.0.0.1:8080. Démarrez le serveur, ou modifiez son adresse dans « Paramètres avancés ».** | Le [serveur](#server-address) sur cet ordinateur n’est pas en marche, ou utilise un autre port. |
| **Impossible de joindre OpenAI. Vérifiez la connexion Internet, puis réessayez.** | Vérifiez votre connexion, et un pare-feu ou un proxy si vous en avez un. |
| **OpenAI limite les requêtes. Attendez un moment, puis réessayez.** | Attendez, ou saisissez le nom. |
| **OpenAI ne permet pas à cette clé d’obtenir la liste des modèles. Vous pouvez tout de même saisir l’ID exact.** | La clé a des droits limités. Elle peut tout de même fonctionner pour une exécution. |
| **Votre serveur local demande une clé, et Modelshot n’en envoie aucune aux serveurs locaux.** | Désactivez la clé dans les paramètres de ce serveur. |
| **La liste fournie par Ollama est vide. Vous pouvez tout de même saisir un ID exact.** | Aucun modèle n’y est installé. Installez-en d’abord un. |

Si la clé ne peut pas être conservée, elle reste utilisable jusqu’à ce que vous fermiez l’application. Vous pouvez donc lancer l’exécution et regarder cela plus tard. Le trousseau de mots de passe est le programme de votre système qui garde les mots de passe. Voir [Conserver une clé](#remember-a-key).

| Message | Ce qu’il faut faire |
| --- | --- |
| **Votre clé est enregistrée. Le trousseau de mots de passe est verrouillé.** | Choisissez **Déverrouiller** et saisissez le mot de passe que demande votre système, ou saisissez la clé pour cette session. |
| **Le trousseau de mots de passe est resté verrouillé, la clé n’a donc pas été enregistrée.** | Cochez de nouveau la case et saisissez le mot de passe dans la fenêtre de votre système. |
| **Aucun trousseau de mots de passe ne répond sur cet ordinateur, la clé n’a donc pas été enregistrée.** | Sous Linux, Modelshot a besoin de GNOME Keyring dans votre session de bureau. Sans lui, saisissez la clé après chaque démarrage. |
| **Votre trousseau de mots de passe n’a pas de mot de passe, il garderait donc la clé en texte lisible. La clé n’a pas été enregistrée.** | Donnez un mot de passe au trousseau dans les paramètres de votre système, puis cochez de nouveau la case. |
| **Votre clé enregistrée n’a pas pu être lue.** | Saisissez de nouveau la clé. |

Ces messages peuvent apparaître après que vous avez choisi le bouton :

- **Impossible d’initialiser un client HTTPS vérifié.** Les certificats de votre système ne peuvent pas être utilisés, aucune connexion sûre n’est donc possible. Mettez votre système à jour.
- **Les fichiers de ce disque ne peuvent pas être verrouillés, deux programmes pourraient donc modifier le même en même temps.** Utilisez un [dossier de données](#data-folder) sur un disque de cet ordinateur, et non sur un disque réseau.
- **Une exécution est déjà en cours.** Attendez sa fin, ou arrêtez-la.

Ces messages n’apparaissent que dans un terminal :

- **remote access requires explicit --allow-remote** vous demande l’autorisation d’envoyer les questions et de payer.
- **there is no key for OpenAI** et **OPENAI_API_KEY is set, but its text is too short to be a key** sont accompagnés des façons d’en donner une. Voir [Commandes des clés et des modèles](#key-and-model-commands).
- **the key in OPENAI_API_KEY cannot be used** et la raison signifient que la variable contient autre chose. Aucune autre clé n’est alors utilisée. Corrigez la variable ou supprimez-la.
- **select --provider explicitly for this model** signifie que votre valeur par défaut est une simulation. Nommez aussi le fournisseur.
- **specify --model when switching providers** nomme l’option que vous devez ajouter. **this snapshot was taken at** et une adresse vous demandent de dire avec `--endpoint` si le même serveur doit répondre de nouveau.
- **a simulation sends no requests** et une option signifient que votre modèle est une simulation, qui n’accepte pas de paramètres. Choisissez un modèle réel, ou retirez cette option. **reasoning-effort is unsupported by this provider** vous demande aussi de la retirer.
- **is the short name of a model you saved** demande `--saved-model` à la place de `--model`. Si vous voulez un autre modèle qui a exactement cet ID, ajoutez aussi `--provider`. Le message nomme alors la commande qui l’enregistre.
- **this name is taken by** et un fichier qui se termine par `.pending` signifient qu’une exécution précédente avec ce nom a été interrompue, ou est encore en cours. [Récupérez-la](#export-and-history-commands) et supprimez ce fichier, ou choisissez un autre nom.
- **cannot save a file in the folder** et la raison viennent souvent avant la première requête, suivis de **Nothing was sent**. Faites de la place, ou choisissez un autre dossier. Après une requête, le message dit ce qui est gardé et ce qui est perdu.
- **The judge answered, but its verdict could not be kept.** Aucun fichier ne l’a pris, et la requête peut avoir coûté de l’argent. **The last answer is lost** dit la même chose de la dernière réponse d’une exécution, et la commande qui suit enregistre les réponses précédentes. **no answer of this run is kept** signifie qu’il ne reste rien à enregistrer.
- **the output could not be written** et une raison, comme un disque plein, signifient que le texte pour l’écran ou pour votre fichier a été coupé. Si le message nomme un instantané, celui-ci est enregistré. S’il n’en nomme aucun, aucun instantané n’a été créé.
- **the snapshot could not be saved in the file you named, so it is in your history** signifie qu’aucune réponse n’est perdue. Le message nomme le fichier.
- **the run ended early, because the file for its answers took no more** signifie souvent que le disque est plein. Les réponses reçues sont enregistrées. Faites de la place et prenez un nouvel instantané.
- **the snapshot is saved in** un fichier, **but the file with the answers of its run could not be moved away** signifie que rien ne manque. Supprimez le fichier qui se termine par `.pending`.
- **the schedule ended after 1 of 3 runs** et une raison apparaissent quand `watch` se termine avant la fin prévue. Le message nomme alors la commande qui continue avec les exécutions restantes. Ajoutez les autres options que vous aviez données. Si le montant de `--stop-at` est épuisé, il n’y a pas de telle commande.

### Des requêtes échouent

Ce que cela signifie quand un fournisseur ou un serveur renvoie une erreur au lieu d’une réponse. Une requête qui échoue laisse une réponse sans note, et elle ne compte jamais comme fausse.

Si aucune réponse n’est arrivée en entier, le message commence par **Aucune réponse n’a pu être notée.** et donne la raison du premier échec :

| Raison | Ce qu’il faut faire |
| --- | --- |
| **Le fournisseur n’a pas accepté la clé API (HTTP 401).** | La clé est fausse ou révoquée, ou n’a pas le droit d’utiliser ce modèle. HTTP 403 et HTTP 400 API_KEY_INVALID signifient la même chose. Saisissez une autre [clé API](#api-key). |
| **Le serveur local demande un mot de passe ou une clé (HTTP 401).** | Désactivez cela dans le serveur. Modelshot n’envoie aucune clé à un serveur sur cet ordinateur. |
| **Le fournisseur a refusé la requête en raison de sa limite de débit.** | C’est HTTP 429. Vous avez envoyé trop de requêtes en peu de temps, ou le quota ou le crédit de votre compte est épuisé. Attendez, ou vérifiez votre compte. |
| **Modèle ou adresse introuvable (HTTP 404).** | Vérifiez l’[identifiant du modèle](#model-identifier) lettre par lettre. |
| **Le fournisseur a renvoyé une erreur (HTTP 500).** | Les nombres à partir de 500 signifient un problème chez le fournisseur. Réessayez plus tard. S’il s’agit d’un serveur sur cet ordinateur, regardez ce que le serveur lui-même indique. 400 signifie souvent que le modèle ne prend pas en charge une option, comme la [température](#temperature) ou l’[effort de raisonnement](#reasoning-effort). Laissez l’option vide. |
| **Le fournisseur est injoignable.** | Vérifiez votre connexion Internet. |
| **Le serveur local n’a pas répondu.** | Démarrez le serveur sur cet ordinateur, et comparez son port à celui de l’[adresse du serveur](#server-address). |
| **Le modèle n’a pas répondu à temps.** | Augmentez [Délai d’attente](#timeout), ou vérifiez que le serveur n’est pas surchargé. |
| **Les réponses ont été coupées à la limite de tokens de sortie.** | Augmentez la [limite de sortie](#output-token-cap). Un modèle qui réfléchit avant de répondre a besoin de plus de place. |
| **Le fournisseur a signalé un refus au lieu d’une réponse.** | Le modèle ou un filtre a refusé. Un autre modèle répondra peut-être. |
| **Le contenu reçu n’a pas pu être lu comme une réponse.** | Vérifiez que vous avez choisi le bon fournisseur pour ce serveur. |
| **Le fournisseur n’a pas confirmé que sa réponse était complète.** | Lisez les réponses dans **Réponses**. Le serveur les termine d’une façon inhabituelle. |
| **La réponse répétait une clé, elle a donc été supprimée.** | La réponse contenait votre clé. Créez une nouvelle clé et révoquez l’ancienne. |

Si seulement certaines requêtes ont échoué, ouvrez l’instantané, choisissez **Réponses**, puis **Non notées**. À côté de chaque réponse se trouve un état, comme **Délai dépassé** ou **Limite du fournisseur**. [État des réponses](#response-statuses) explique chacun d’eux. **Non notées** contient aussi les réponses complètes qui attendent une [évaluation](#review-an-answer).

Le numéro HTTP est un code dans la réponse du serveur. Vous le trouvez sous **Métadonnées de la réponse** en dessous d’une réponse, après le mot `finish`, comme dans `HTTP 429`.

Modelshot abandonne tôt, pour qu’un problème ne coûte pas davantage. Les questions restantes ont alors l’état **Non envoyée**. Un terminal dit aussi **Modelshot gave up after earlier failures**, combien de requêtes n’ont pas été envoyées et pourquoi. Avec `--stop-at`, une exécution se termine aussi quand le coût de sa dernière requête n’est pas connu, et la ligne commence par **The last request failed and its cost is not known** ou **The provider did not report the whole cost of the last request**. Modelshot abandonne :

- après HTTP 401, 403 ou 400 API_KEY_INVALID
- après une réponse qui répète votre clé
- après trois fois le même échec d’affilée, s’il s’agit de **Délai dépassé**, **Limite du fournisseur**, **Erreur réseau** ou **Erreur du fournisseur**
- si le fournisseur demande une attente de plus de 30 secondes, ou plus longue que votre délai d’attente

Ce qui est arrivé avant l’échec reste dans l’instantané. Résolvez le problème et prenez un nouvel instantané, ou [retestez](#recheck) encore la même référence. [Réessais](#retries) répète de lui-même une requête après un échec de courte durée, mais chaque tentative peut être facturée.

> Une requête qui a dépassé le délai ou a été arrêtée peut tout de même être facturée. Consultez la page de consommation de votre fournisseur avant de répéter une exécution.

Si une exécution s’est terminée sans instantané :

- **L’exécution n’a pas été enregistrée comme instantané. Résolvez le problème, puis choisissez « Récupérer hors ligne » dans Instantanés pour enregistrer les réponses conservées.** La première partie du message nomme le problème, comme un disque plein, et dit si la dernière réponse est perdue.
- **Une exécution a été interrompue** sur la page Instantanés signifie que l’application s’est fermée pendant une exécution. **Récupérer hors ligne** enregistre les réponses reçues et n’envoie rien. Voir [Exécutions interrompues, fichiers endommagés ou en double](#interrupted-damaged-and-duplicate-files).

Si une planification se termine avant la fin prévue, le message commence par **La planification s’est arrêtée.** Les exécutions précédentes sont enregistrées.

| Raison | Ce qu’elle signifie |
| --- | --- |
| **Aucune réponse n’a pu être notée.** | Dans la dernière exécution, aucune réponse n’est arrivée en entier. La raison figure ensuite et est expliquée dans le tableau ci-dessus. Résolvez le problème, puis démarrez de nouveau la [planification](#schedule). |
| **La prise de l’instantané a échoué ou s’est arrêtée avant la fin.** | Certaines réponses sont arrivées dans la dernière exécution, mais Modelshot a abandonné avant la fin. Ouvrez son instantané, résolvez le problème, puis démarrez de nouveau la planification. |
| **Les dépenses communiquées par le fournisseur ont atteint le seuil d’arrêt de la session.** | Le montant de [Arrêt après ce coût communiqué (USD)](#stop-after-reported-usd) a été atteint. |
| **Le fournisseur n’a pas communiqué la totalité du coût de la dernière exécution, le seuil de dépenses ne peut donc pas fonctionner.** | Un coût manquait, ou un autre compte en paie une partie. Consultez le coût dans votre compte avant de recommencer. |

Si vous lisez **La marketplace n’est pas disponible**, la liste des benchmarks n’a pas pu être lue. Elle vient de `api.modelshot.dev` et a besoin d’une connexion Internet. La page en donne la raison, comme **Vérifiez votre connexion Internet et réessayez.** ou **Elle a reçu trop de requêtes. Réessayez dans quelques minutes.** Choisissez **Réessayer** quand la cause a disparu. Les benchmarks que vous avez déjà téléchargés fonctionnent sans connexion. Voir [Page Marketplace](#marketplace-page).

### Un fichier ne s’ouvre pas

Ce que signifie le message quand Modelshot refuse un fichier. Il vérifie chaque fichier avant de l’afficher, et le fichier lui-même reste tel quel.

Aucun outil ne répare un instantané endommagé, gardez donc une [sauvegarde](#back-up-or-move-your-data).

Le message commence par **Impossible d’ouvrir** et le nom du fichier. Dans un terminal, il commence par **cannot read** et donne la raison en moins de mots, comme **The file was changed or damaged after it was saved.** Pour un instantané, l’application ajoute l’un de ceux-ci :

| Message | Ce qu’il signifie et ce qu’il faut faire |
| --- | --- |
| **Ce fichier n’existe pas.** | Il a été déplacé, renommé ou supprimé. Si la liste l’affiche encore, choisissez **Reconstruire l’index** dans **Outils**. |
| **Le SHA-256 de l’instantané ne correspond pas.** | Le contenu a changé après l’enregistrement, par une modification ou une copie endommagée. Copiez de nouveau le fichier depuis sa source. |
| **Document JSON non valide.** | Le fichier est coupé, ou ce n’est pas un instantané. |
| **JSON de l’instantané non valide** | Des parties du fichier manquent ou sont inconnues. Il vient peut-être d’une version plus récente de Modelshot. |
| **Schéma ou version de la notation non pris en charge.** ou **Version de benchmark non prise en charge.** | Une version plus récente l’a écrit. Mettez Modelshot à jour. |
| **Données enregistrées, cas d’exécution, paramètres ou notation incohérents.** | Les parties du fichier ne vont pas ensemble. Ne vous fiez pas à ses scores. |
| **Les questions enregistrées diffèrent de celles du générateur.** | Les questions ne sont pas celles que donne cette graine. Ne vous fiez pas à ses scores. |
| **L’instantané dépasse la limite de 64 Mio.** | Le fichier est trop volumineux pour être ouvert. |
| **Erreur de lecture ou d’écriture de l’instantané** | Le disque ou le système a refusé de le lire. Le reste de la ligne en donne la raison, comme une autorisation manquante. |
| **Refus d’utiliser ou d’enregistrer des données qui contiennent la clé d’un fournisseur** | Le fichier contient une clé API que vous utilisez sur cet ordinateur. D’autres personnes l’ont peut-être vue, révoquez donc cette clé chez son fournisseur. |

Un fichier de votre dossier `snapshots` qui ne réussit pas la vérification figure comme **Instantané non valide** sur la page Instantanés. Voir [Exécutions interrompues, fichiers endommagés ou en double](#interrupted-damaged-and-duplicate-files).

Si vous déposez un fichier sur la fenêtre, l’un de ces messages peut apparaître :

- **Attendez la fin de cette exécution, puis déposez de nouveau le fichier.** Une exécution est en cours.
- **Enregistrez ou annulez cette évaluation, puis déposez de nouveau le fichier.** Le formulaire **Évaluer la réponse** est ouvert.

Pour le fichier d’une exécution interrompue :

- **Cette exécution est encore en cours. Attendez qu’elle se termine ou arrêtez-la.** Elle a lieu dans une autre fenêtre ou dans un terminal.
- **Les réponses de ce fichier ne peuvent pas être lues.** Il est endommagé, ou une version plus récente de Modelshot l’a créé. Mettez Modelshot à jour, ou déplacez le fichier ailleurs.
- **Cet instantané est terminé, il n’y a donc rien à récupérer.** Ouvrez-le comme n’importe quel autre. Dans un terminal, `modelshot inspect` avec son nom le lit.
- **Cette exécution n’est plus en attente.** Elle s’est terminée, ou une autre fenêtre l’a déjà récupérée.

La feuille de réponses est un autre type de fichier. C’est le fichier que vous remplissez pour un [import manuel](#manual-import). À côté d’elle se trouve un second fichier avec le même nom et l’extension `.private.json`, appelé le fichier privé associé.

| Message | Ce qu’il faut faire |
| --- | --- |
| **Il lui faut le fichier**, puis un nom qui se termine par `.private.json` | Le fichier privé associé manque. Mettez-le à côté de la feuille, avec le nom complet de la feuille devant, comme `sheet.json.private.json`. |
| **le fichier privé qui se trouve à côté ne vont pas ensemble** | Les deux fichiers viennent de feuilles différentes. Utilisez la paire qui a été enregistrée ensemble. |
| **11 au lieu de 12** | Une entrée a été supprimée ou ajoutée. Remettez les entrées d’origine. |
| **l’entrée 2 (replay-002) de la feuille de réponses a une question, un prompt ou un essai qui ne correspond pas, ou une réponse de plus de 32 Kio** | Remettez la question de cette entrée et sa place, ou raccourcissez la réponse. |
| **champ "anser" inconnu** ou un autre texte avec une ligne et une colonne | Il y a une faute de frappe à cet endroit, souvent un guillemet ou une virgule qui manque. |

Si vous ne pouvez pas réparer la feuille, préparez-en une autre. La même [graine](#seed) et les mêmes paramètres donnent les mêmes questions, vous pouvez donc y copier vos réponses.

Quand vous enregistrez un fichier, **existe déjà. Choisissez un nouveau nom de fichier pour conserver l’original** ou **Ce rapport existe déjà. Choisissez un autre nom de fichier.** signifie que le nom est pris. Modelshot ne remplace jamais un fichier existant par un résultat. **Impossible d’enregistrer le rapport** est suivi de la raison.

### Deux instantanés ne peuvent pas être comparés

Une comparaison n’est équitable que si les deux instantanés ont posé les mêmes questions de la même façon. Sinon, Modelshot la refuse et montre ce qui diffère.

La page indique alors **Ces instantanés ne peuvent pas être appariés, car ils n’ont pas posé les mêmes questions de la même façon.** Le tableau en dessous marque chaque ligne par **Idem** ou **Différence** :

| Ligne | Ce qui doit correspondre |
| --- | --- |
| **Réponses** | Toutes deux **Simulées** ou toutes deux **Réelles** |
| **Benchmark** | Le même benchmark et la même version, la même taille, le même niveau et les mêmes questions supplémentaires |
| **Graine des questions répétées** | Le même nombre. Il détermine quelles questions sont posées. |
| **Essais** | Le même nombre d’essais pour chaque question |
| **Règles de notation** | La même version des règles qui donnent les points |

Ce qu’il faut faire :

- Si **Réponses** diffère, choisissez deux instantanés du même genre. Une simulation ne dit rien d’un modèle réel.
- Si une autre ligne diffère, ouvrez l’instantané le plus ancien et choisissez [Retester](#recheck). Les mêmes questions sont alors posées de nouveau, et l’instantané que vous obtenez convient.

Le modèle et ses paramètres peuvent différer. Une comparaison énumère ces différences dans son onglet **Analyse**, sous **Paramètres différents**. Voir [Limites d’une comparaison](#limits-of-a-comparison).

S’il n’y a pas de tableau, l’un des fichiers vient de la première version de Modelshot. Un tel fichier n’a pas **Retester**. Prenez un nouvel instantané et utilisez-le comme référence. Si les deux fichiers viennent de la première version, la page indique **Ouvrez « Exporter le rapport » pour comparer hors ligne les deux exemples à l’ancien format.** Le rapport compare les deux. Voir [Exporter un rapport](#export-a-report). Dans un terminal, `modelshot compare` les compare aussi.

Sur un formulaire, avant une exécution, vous pouvez lire :

- **Une simulation ne peut pas être comparée à une exécution réelle.** Vous pouvez tout de même prendre cet instantané et le lire, mais pas le comparer à la [référence](#baseline) épinglée.
- **La référence contient de vraies réponses. Une simulation ne peut pas la répéter.** Choisissez un modèle réel pour cette planification.
- **La référence est une simulation. Prenez d’abord un instantané avec « OpenAI », puis planifiez-le.** Le message nomme le fournisseur que vous avez choisi. **Prendre cet instantané** ouvre le formulaire avec votre modèle.

Ces messages n’apparaissent que dans un terminal :

- **incompatible runs: simulation and real results cannot be combined** signifie que l’un des deux est une simulation.
- **incompatible runs: use recheck to preserve replay seed, suite, repetitions and grader** a la même cause et le même remède que le tableau ci-dessus.
- **cannot compare different snapshot schemas** signifie que l’un des deux vient de la première version.
- **no comparable replay answers. Regression check is inconclusive.** Les questions correspondent, mais aucune paire n’a deux notes.
- **observed a lower replay task score.** C’est le résultat que vous avez demandé avec `--fail-on-regression`, pas un défaut.

### Un benchmark n’est pas accepté

Ce qu’il faut corriger quand Modelshot refuse un benchmark que vous écrivez, importez ou téléchargez. Un benchmark est une série de questions avec leurs réponses attendues.

Pendant que vous écrivez un benchmark, l’[éditeur de benchmark](#benchmark-editor) nomme le problème à côté du champ ou de la question :

| Message | Ce qu’il faut faire |
| --- | --- |
| **Donnez un nom au benchmark.** | Remplissez le nom. Il a besoin d’au moins une lettre de A à Z ou d’un chiffre. |
| **Sélectionnez au moins une question.** | Cochez une question dans la liste, ou écrivez-en une. |
| **Un benchmark contient au maximum 50 questions. Supprimez-en quelques-unes.** | Répartissez les questions entre deux benchmarks. |
| **Même contenu que la question 3.** | Modifiez l’une des deux ou retirez-la. |
| **Ajoutez la bonne réponse.** | La [vérification de la réponse](#how-to-check-the-reply) a besoin d’un élément de comparaison. |
| **Ceci ne peut pas être vérifié comme réponse courte. Écrivez la réponse sur une seule ligne.** | La vérification choisie ne lit qu’une ligne, et une réponse composée seulement de signes peut correspondre à une réponse vide. Raccourcissez la réponse, ou choisissez une autre vérification. |
| **Raccourcissez la question à 96 Kio.** | Le texte est trop long. Les limites sont de 8 Kio pour la réponse, 4 Kio pour l’explication et 1 Kio pour chaque critère. |
| **Écrivez de 3 à 128 variantes de cette question.** | Voir [Plusieurs variantes d’une question](#several-versions-of-a-question). |
| **Indiquez ce que doit faire une bonne réponse.** | Une question jugée par une personne ou une IA a besoin de 1 à 12 critères. |
| **Écrivez la réponse en JSON, par exemple {"city": "Paris"}.** | Utilisez de 1 à 12 champs nommés entre accolades. |
| **Votre bibliothèque contient déjà cette version. Écrivez-en une autre.** | Augmentez le numéro. Voir [Version et crédits](#version-and-credits). |
| **Remplissez les quatre crédits, chacun sur une seule ligne.** | L’auteur, la licence, la source et la façon dont vous avez choisi les questions. |

Un Kio fait 1 024 lettres simples. Les lettres accentuées et les autres écritures prennent plus de place.

Pour des questions issues d’un tableur :

- **Enregistrez la feuille de calcul au format CSV et choisissez ce fichier, ou copiez ses deux colonnes et collez-les dans un nouveau benchmark.** Modelshot ne lit pas directement le fichier d’un tableur. CSV est une forme de texte simple que les tableurs savent enregistrer.
- **Chaque ligne doit contenir une question et sa réponse. Copiez les deux colonnes à la fois.** Aucune ligne que vous avez collée n’a les deux.
- **Ce fichier dépasse 1 Mio. Un benchmark contient au maximum 50 questions, ne gardez donc que leurs lignes.**

Voir [Questions issues d’un tableur](#questions-from-a-spreadsheet).

Pour un fichier de benchmark, le message nomme le fichier, puis **benchmark non valide :** et la raison. Ces mots signifient seulement que le benchmark enfreint une règle. Demandez un fichier corrigé à son auteur, ou corrigez-le vous-même :

| Message | Ce qu’il signifie |
| --- | --- |
| **indiquez un nom, une version et de 1 à 50 familles** | Le nom ou la version manque, dépasse 64 signes ou contient d’autres signes que des lettres, des chiffres, `-`, `_` et `.`, ou le nombre de questions est incorrect. Une famille est une question avec ses variantes. |
| **schéma 1 attendu, avec un identifiant unique par question** | Deux questions ont le même ID, ou une version plus récente de Modelshot a écrit le fichier. |
| **indiquez l’auteur, la licence, la source et la sélection, chacun sur une seule ligne** | Un crédit est vide ou contient un saut de ligne. |
| **prompt en double, champ vide ou trop long** | Deux questions sont identiques, un champ est vide, ou un texte est trop long. |
| **la difficulté doit être 1, 2 ou 3** et des textes semblables | Le sujet, la compétence ou le niveau d’une question manque ou n’est pas autorisé, ou le nombre de ses variantes ne l’est pas. Un niveau est 1, 2 ou 3. Toutes les questions ont une seule variante, ou toutes en ont de 3 à 128. |
| **BBEH exige un manifeste avec un numéro de version** | Le fichier contient une question vérifiée comme une [réponse courte](#how-to-check-the-reply), mais n’a pas de crédits. |
| **les questions à réponse rédigée exigent de 1 à 12 critères explicites** | Une question pour un juge n’a pas de critères ou en a trop. |
| **json_fields attend un objet de 1 à 12 champs nommés** | La réponse attendue n’est pas une liste de valeurs nommées. |
| **les variantes json_fields d’une même famille doivent utiliser les mêmes noms de champs** | Les variantes d’une question ont des noms de champs différents dans leurs réponses attendues. |
| **le contenu exécutable n’est pas pris en charge dans un fichier de benchmark** | Un benchmark ne peut contenir que du texte, jamais un programme. |
| **le SHA-256 du benchmark partagé ne correspond pas** | Le fichier a été modifié après son enregistrement. Procurez-vous de nouveau l’original. |
| **Il dépasse la limite de 4 Mio** | Le fichier est trop volumineux. Divisez-le en deux benchmarks. |

Un texte comme **champ "anser" inconnu**, **champ "answer" manquant** ou **JSON non valide ou type de champ inattendu** est accompagné d’une ligne et d’une colonne. Il signale une faute de frappe dans le fichier. Un fichier qui contient votre clé API est refusé aussi.

Dans votre bibliothèque et dans la marketplace :

- **Ce fichier est illisible** marque un benchmark de [votre bibliothèque](#your-library) qui a été endommagé ou modifié. Importez-le ou téléchargez-le de nouveau.
- **Ce benchmark ne peut pas être utilisé : il diffère de celui de la liste. Actualisez la liste et réessayez.** Le fichier a été modifié après la lecture de la liste. Choisissez **Actualiser** sur la [Page Marketplace](#marketplace-page).
- **3 benchmarks nécessitent une version plus récente de Modelshot.** Ils sont laissés de côté dans la liste. Les autres fonctionnent comme d’habitude.

Un benchmark accepté a la bonne forme. Cela ne signifie pas que ses réponses attendues sont justes. [Essayez donc une réponse](#try-an-answer) et regardez un [aperçu](#preview-a-benchmark) avant de l’utiliser.
