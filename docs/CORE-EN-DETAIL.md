# Le core en détail

Le core raconté comme si on l'écrivait : quels fichiers, ce qu'il y a dedans, ce qui se passe quand on lance la commande. Pas de code ici, seulement des descriptions. Ce qui est marqué (étape 3) n'est pas encore écrit : son nom peut changer.

Trois mots de Rust suffisent pour lire :

| En Rust | Ce que tu connais |
|---|---|
| un **crate** | une bibliothèque ou un programme. Comme une `.a` ou un exécutable en C, un paquet en Python |
| un **module Rust** | un fichier `.rs`. À ne pas confondre avec un module de Librifix |
| un **trait** | une liste de fonctions à fournir. Proche d'une classe abstraite en C++ |

## La carte

Le core, ce sont deux crates. La commande `librifix` en est un troisième, posé dessus.

```
librifix-contrat/            LE LANGAGE COMMUN
├── lib.rs                   la porte d'entrée : ce que les autres ont le droit d'utiliser
├── livre.rs                 à quoi ressemble un livre
├── texte_brut.rs            à quoi ressemble du texte pas encore structuré
├── identifiants.rs          donner un identifiant à chaque bloc
├── liens.rs                 trouver les liens qui ne mènent nulle part
├── matiere.rs               les cinq matières, les lire et les écrire dans un dossier
├── versions.rs              convertir un ancien format
├── signalement.rs           ce qu'on dit à l'utilisateur
├── echange.rs               les messages d'un module externe (étape 3)
├── fiche.rs                 la fiche module.toml
└── module.rs                ce que tout module sait faire

librifix-core/               LE CHEF D'ATELIER
├── lib.rs                   les opérations : construire, inspecter, détecter...
├── erreur.rs                tout ce qui peut empêcher de travailler
├── preferences.rs           les préférences de l'utilisateur
├── projet.rs                ouvrir un projet, et en créer un (étape 3)
├── metadonnees.rs           recevoir, contrôler et garder ce qu'on dit du livre
├── gabarit.rs               les modèles de projet (étape 3)
├── verrou.rs                un seul Librifix à la fois (étape 3)
├── ecriture.rs              écrire sans laisser un fichier à moitié fait
├── reglages/
│   ├── fichiers.rs          lire un fichier TOML en retenant ses lignes
│   ├── fusion.rs            assembler les réglages d'un module, et les contrôler
│   └── nommes.rs            lister, montrer, créer et vérifier un fichier nommé, comme une convention
├── chaine/
│   ├── catalogue.rs         les modules disponibles
│   ├── placement.rs         trouver la place logique d'un module (étape 3)
│   ├── plan.rs              préparer et vérifier la chaîne avant de commencer
│   ├── execution.rs         dérouler le plan
│   ├── externe.rs           parler à un programme extérieur (étape 3)
│   └── atelier.rs           garder et retrouver le résultat de chaque étape
├── doutes.rs                ranger les doutes en questions
├── reperes.rs               retrouver une question à la lecture suivante
├── comparaison.rs           dire ce qui change entre deux lectures
└── compte_rendu.rs          décider du résultat (étape 3, avec les verdicts)

librifix-cli/                LA COMMANDE
├── main.rs                  démarrer, appeler le core, rendre le code de sortie
├── arguments.rs             comprendre ce que tu as tapé
├── affichage.rs             la version pour les humains
├── sortie_json.rs           la version pour la gui
├── bilan.rs                 compter ce que contient une partie
├── langue.rs                choisir la langue et traduire
├── modules.rs               la liste des modules internes
├── installation.rs          télécharger epubcheck, si tu le demandes (étape 3)
└── journal.rs               régler les logs
```

Les dépendances vont dans un seul sens : la commande connaît le core, le core connaît le langage commun, et le langage commun ne connaît personne. Le compilateur refuse l'inverse, donc cette règle ne peut pas s'user avec le temps.

## Le langage commun, `librifix-contrat`

Ce crate décrit, il ne travaille presque pas. C'est le plus petit et le plus important.

**`livre.rs`** contient les structures vues dans `ARCHITECTURE.md` : `Livre`, `Partie`, `Bloc`, `Texte`, `Note`. Ce sont des `struct` comme en C, avec une différence utile : un `enum` Rust peut porter des données. Un bloc *est* soit un paragraphe avec ses textes, soit une image avec son fichier et sa légende. Le compilateur oblige à prévoir tous les cas : si on ajoute le théâtre un jour, il montre chaque endroit à compléter. Un cas `Inconnu` garde tel quel ce qu'une version plus récente aurait ajouté (LIV-10). Il faut l'écrire exprès : `serde`, la bibliothèque qui lit le JSON, oublie sinon les champs inconnus sans rien dire, et refuse une sorte de bloc qu'elle ne connaît pas.

**`texte_brut.rs`** contient `TexteBrut` : une liste de fichiers, chacun avec ses lignes numérotées. C'est ce qui circule avant que `reader` en fasse un livre. À ne pas confondre avec `Texte`, qui est un morceau de paragraphe dans un livre.

**`identifiants.rs`** calcule l'identifiant d'un bloc à partir de son contenu, celui d'une partie à partir de son genre et de son numéro, celui d'une note à partir de sa partie et de sa marque. Il ajoute un numéro si le même identifiant revient (LIV-2). Un module qui crée des blocs peut laisser l'identifiant vide : le core passe derrière et le remplit. Ainsi, un script Python n'a pas à connaître la méthode.

**`matiere.rs`** connaît les cinq matières (`source`, `pages`, `text`, `book`, `publication`) et sait lire et écrire chacune dans un dossier. Pour un livre : `book.json` d'un côté, `media/` de l'autre. Pour du texte brut : `text.json` et `files/`. Ce qu'il lit sans le comprendre, il le garde et le réécrit.

**`versions.rs`** regarde le numéro de format avant toute lecture. Trop récent : refus poli. Ancien : conversion, une version à la fois. Au début, il ne contient que la version 1.

**`signalement.rs`** définit un signalement : un code (`unreferenced-note`), une gravité (`info`, `warning`, `blocking`), les valeurs utiles (« note 12 ») et l'origine. Un doute donne aussi son sujet et ses réponses possibles. Il ne contient pas la phrase affichée, qui dépend de la langue.

**`liens.rs`** cherche les appels de note et les liens internes dont la cible n'existe pas (LIV-20). Il les signale, sans rien corriger.

**`echange.rs`** décrira les messages d'un module externe. La demande : l'action, les dossiers d'entrée et de sortie, les réglages, les métadonnées que le module a demandées, la machine. Les réponses : `progress`, `report`, `proposal` (pour `detect`), `end`, avec un verdict pour un module de contrôle.

**`fiche.rs`** lit `module.toml` et vérifie que la fiche est complète. Elle dit aussi le nom et le type de chaque réglage, ce qui permet au core de repérer une faute de frappe sans connaître le sens du réglage.

**`module.rs`** contient le trait `Module`, que tout module remplit : donner sa fiche, vérifier ses réglages, travailler. Pour le core, un module Rust et un script Python se présentent de la même façon. C'est comme une structure de pointeurs de fonctions en C, mais vérifiée par le compilateur.

## Le chef d'atelier, `librifix-core`

**`lib.rs`** offre une fonction par commande : `construire`, `inspecter`, `detecter`, `lancer_module`, `creer_projet`, `enregistrer_modele`, `expliquer_reglages`, `lister_modules`, `activer_module`, `mettre_a_jour`. La commande et la webui appellent les mêmes. Chacune reçoit de quoi prévenir de l'avancement, et rend un compte rendu ou une erreur.

**`erreur.rs`** liste les erreurs possibles : fichier de réglages illisible, module absent, chaîne impossible, disque plein... Il faut bien les distinguer des signalements :

| | Erreur | Signalement |
|---|---|---|
| Parle | du travail qui n'a pas pu se faire | du livre |
| Exemple | « le module `ocr-tesseract` n'est pas installé » | « la note 12 n'est jamais appelée » |
| Combien | une, elle arrête tout | autant qu'il en faut |

Rust n'a pas d'exceptions. Une fonction rend soit son résultat, soit une erreur, comme un code de retour en C, sauf qu'on ne peut pas oublier de le regarder.

**`preferences.rs`** trouve le dossier de configuration selon le système, et lit `config.toml`.

### Les réglages

**`fichiers.rs`** lit un fichier de réglages, et retient la ligne de chaque valeur.

**`fusion.rs`** les empile dans l'ordre de priorité. Il travaille comme avec des calques : celui du dessus cache celui du dessous, valeur par valeur. Une liste cache toute la liste précédente, sauf si la fiche demande de les ajouter. Chaque valeur garde une étiquette « fichier, ligne ». C'est cette étiquette qui permet à `librifix config` de tout expliquer, et aux erreurs de montrer la bonne ligne. `base` se règle ici aussi : une convention qui en reprend une autre, c'est un calque de plus. Seule la convention par défaut n'en ajoute pas, puisqu'elle est déjà tout en dessous (CFG-2).

Il donne à chaque module ce qui est sous son nom, comme `[options.reader]`. Il compare les noms et les types à la fiche du module, et montre la ligne fautive (CFG-3), avec le nom le plus proche trouvé par `proche.rs`, dans `librifix-outils`. Il ne regarde pas ce que ça veut dire.

### Le projet

**`projet.rs`** ouvre un dossier et répond à trois questions : où sont les sources, où est l'atelier, où va le résultat. Il garde aussi la copie de la convention (PRJ-14). Si le dossier contient `librifix.toml`, c'est un projet. Sinon, c'est un simple dossier de sources, et l'atelier est temporaire.

**`metadonnees.rs`** reçoit ce que la commande, la gui ou la webui dit du livre : des champs, comme `("title", "Alan Turing")`. Il les contrôle, les réunit avec ceux des préférences et du projet, et les garde. Dans un projet, c'est dans `librifix.toml`, sans toucher aux commentaires. Sinon, c'est dans une fiche rangée avec les données de Librifix, retrouvée par le chemin du dossier.

**`gabarit.rs`** gère les modèles : copier les réglages d'un projet en retirant ce qui est propre au tome (les fiches des modules disent lesquels), puis créer un projet à partir du modèle avec un identifiant neuf.

**`verrou.rs`** pose un verrou sur le projet. C'est le système qui le tient : si Librifix plante, il disparaît tout seul. Pas de fichier oublié à effacer à la main, comme en v1.

**`ecriture.rs`** est le seul endroit du core qui écrit des fichiers. Écrire sous un nom provisoire, vérifier, renommer. Il refuse d'écrire dans les sources, sauf une fois : quand `new` les copie dans le projet.

### La chaîne

**`catalogue.rs`** tient la liste des modules : les internes, qu'on lui donne au démarrage, et les externes, trouvés dans le dossier livré avec Librifix et dans le tien. Le core ne nomme aucun module dans son code. C'est la commande qui lui apporte la liste, sinon il dépendrait de `reader` et de `epub`.

**`placement.rs`** connaît l'ordre des catégories. Il insère un module à sa place sans déplacer les autres, et liste les places possibles quand il ne peut pas choisir (MOD-21).

**`plan.rs`** transforme `steps = ["import", "dehyphenate", "reader", "images", "epub", "epubcheck"]` en plan vérifié, avant tout travail :
1. chaque module existe, et son contrat est compatible (seul un contrôle final peut manquer) ;
2. la sortie de chacun convient à l'entrée du suivant ;
3. les réglages ont le bon nom et le bon type, et chaque module les accepte (`check`) ;
4. le titre et la langue du livre sont connus.

Il rassemble tous les problèmes avant de répondre, pour que tu les corriges en une fois.

**`execution.rs`** déroule le plan. Pour chaque étape : l'atelier a-t-il déjà un résultat valable ? Si oui, on le reprend. Sinon, on lance le module, on remplit les identifiants manquants, on range le résultat. Juste avant le module qui fabrique la `publication`, les métadonnées du projet complètent celles du livre et passent avant elles. Un signalement bloquant arrête la chaîne à la fin de l'étape.

**`externe.rs`** fait passer un programme extérieur pour un module normal. Il le lance, lui envoie la demande, lit ses réponses ligne par ligne, dirige sa sortie d'erreur vers les logs, et l'arrête si tu fais Ctrl+C. Il se méfie : une ligne illisible, un silence, un code d'erreur ou un `end` absent, et l'étape échoue avec un message qui nomme le module.

**`atelier.rs`** range chaque résultat dans un dossier numéroté, avec une **empreinte** : un résumé de tout ce qui a compté pour le produire (l'entrée, les réglages, les métadonnées que le module lit, sa version, et le contenu du dossier pour un module externe). Si l'empreinte n'a pas bougé, le résultat est encore bon. C'est le principe de `make`, mais avec le contenu des fichiers au lieu de leur date. Les signalements sont rangés avec le résultat : une étape reprise doit redire ses avertissements, sinon ils disparaîtraient au deuxième lancement.

**`doutes.rs`** fait des questions de tout ce qui est à vérifier ou bloquant. Il les range par sujet et réunit celles qui se ressemblent, sans comprendre ce qu'elles disent. Il reçoit aussi les réponses, vérifie qu'elles sont possibles, et dit après la lecture ce qu'elles sont devenues. `inspect --issues` les montre, `review` les posera.

**`comparaison.rs`** compare deux lectures du même livre, avant et après une réponse. Il ne sait pas ce que la réponse voulait dire : il regarde quelles parties ont bougé, quels textes ont changé, et quels doutes sont partis ou venus.

**`reperes.rs`** donne un identifiant à chaque doute, calculé à partir de son contenu, et le retrouve à la lecture suivante. S'il n'est pas certain que ce soit le même, il ne rend rien : mieux vaut reposer une question que lui donner la réponse d'une autre.

**`compte_rendu.rs`** reçoit tous les signalements, les trie, les regroupe, applique ceux que tu as acceptés, et conclut : réussi, réussi mais non vérifié, non conforme, ou échec. Conforme ou non, il ne le devine pas : il lit le verdict du module de contrôle (MOD-16).

## La commande, `librifix-cli`

Elle est mince exprès. `arguments.rs` comprend ce que tu tapes, `main.rs` choisit la fonction du core, `affichage.rs` ou `sortie_json.rs` présente la réponse. `langue.rs` transforme un code en phrase : les textes du core viennent de `lang/`, ceux d'un module de son propre dossier. `guide.rs` affiche les pages du manuel, écrites dans `docs/guide/`. `journal.rs` règle les logs. `installation.rs` est le seul fichier qui se connecte au réseau : il est ici et pas dans le core, qui n'a pas à savoir ce qu'est epubcheck. Si on se surprend à écrire ici une règle sur les livres, c'est qu'elle est au mauvais endroit.

## Un livre, du lancement au résultat

Un projet `turing/`, avec deux chapitres. Dans `librifix.toml` : le titre, la langue, la convention `braces`, les étapes `["import", "reader", "images", "epub", "epubcheck"]`. Au chapitre 1, ligne 3 : « Turing {1} naît à Londres. » Tu tapes :

```
librifix build turing
```

1. **La commande démarre.** `arguments.rs` comprend « construire, dossier `turing` ». `journal.rs` ouvre les logs. `main.rs` donne au core la liste des modules internes.
2. **Le projet s'ouvre.** `projet.rs` trouve `librifix.toml`, `verrou.rs` réserve le projet.
3. **Les réglages s'assemblent.** Cinq calques. Le module `reader` a par défaut `reference = ["[{n}]"]`, la convention `braces` le remplace par `["{{n}}"]`, étiquette « braces.toml, ligne 5 ».
4. **Le plan se vérifie.** `import` rend un `text`, `reader` prend un `text` et rend un `book`, `images` rend le même `book`, `epub` prend un `book` : ça s'emboîte. Le core compare les réglages aux fiches : avec `refrence` au lieu de `reference`, tout s'arrête ici, en une fraction de seconde, avec la ligne fautive. Puis `reader` vérifie que ses motifs ont un sens.
5. **`import` puis `reader` travaillent.** L'atelier n'a rien, donc ils sont lancés. `import` lit les fichiers et rend leurs lignes, sans les comprendre. `reader` reçoit ces lignes, trouve `{1}`, voit que la note 1 existe, et écrit un paragraphe avec un `note_ref`. La note 2 n'est appelée nulle part : il la garde et envoie un signalement `warning`.
6. **Le core range.** `identifiants.rs` complète, `atelier.rs` a écrit `work/1-import/`, puis `work/2-reader/`. Les métadonnées du projet rejoignent le livre.
7. **`images` puis `epub` travaillent.** `images` copie le livre et allège ses images. `epub` reçoit ce livre. Il n'a jamais vu d'accolades. Il écrit les pages, le sommaire, l'archive.
8. **`epubcheck` contrôle.** C'est un module externe : `externe.rs` le lance et lit ses réponses. Aucun défaut : il termine par le verdict `passed`.
9. **Le résultat sort.** `ecriture.rs` pose `output/Alan Turing.epub`, d'abord sous un nom provisoire.
10. **Le compte rendu.** `compte_rendu.rs` conclut « réussi, un point à vérifier ». `affichage.rs` l'écrit en français. Code de sortie : 0.

Tu changes ensuite le style de l'epub et tu relances. Les empreintes de `import` et de `reader` n'ont pas bougé : le point 5 est sauté, et l'avertissement de `reader` est quand même répété. Seuls `epub` et `epubcheck` retravaillent.

Et si tu corriges une faute dans le chapitre 2 ? L'empreinte des sources change, `import` et `reader` refont tout, mais les paragraphes intacts gardent leur identifiant. Seule exception : un texte répété dans le livre, comme « — Oui. », dont les exemplaires peuvent échanger leurs numéros (LIV-7).

## Ce qu'on voit dans les logs

Le même lancement, avec `--verbose` :

```
INFO  projet ouvert dossier=turing etapes=5
INFO  étape commencée module=import
INFO  module{nom=import}: textes lus fichiers=4 lignes=58
INFO  étape terminée module=import duree=3ms signalements=0
INFO  étape commencée module=reader
INFO  étape terminée module=reader duree=12ms parties=2 notes=2 signalements=1
INFO  étape commencée module=images
INFO  étape terminée module=images duree=2ms parties=2 notes=2 signalements=0
INFO  étape commencée module=epub
INFO  étape terminée module=epub duree=31ms fichiers=9
INFO  étape commencée module=epubcheck
INFO  étape terminée module=epubcheck duree=1900ms verdict=passed
```

`--debug` ajoute le pourquoi : quel fichier a fixé quel réglage, pourquoi une étape est reprise ou refaite, quel encodage a été choisi. Pour `reader`, chaque décision et sa raison :

```
DEBUG module{nom=reader}: dossier lu dossier="partie1" effet="division" numero=1
DEBUG module{nom=reader}: fichier reconnu fichier="partie1/chapitre1.txt" role="texte" partie=Chapitre numero=1 division="partie1"
DEBUG module{nom=reader}: structure choisie source="dossiers" ordre_choisi=false
DEBUG module{nom=reader}: titres trouvés fichier="partie1/chapitre1.txt" lignes="3:h2 (signe)"
```

`librifix inspect mon_livre -d 2> journal.txt` les garde dans un fichier. Les règles sont dans `CLAUDE.md`.
