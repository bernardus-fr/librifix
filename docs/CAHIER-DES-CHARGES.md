# Cahier des charges du core

Ce document dit **ce que le core doit faire**, assez précisément pour qu'on puisse vérifier chaque point. `ARCHITECTURE.md` dit comment il est construit, `CORE-EN-DETAIL.md` le raconte fichier par fichier, et `ETAPES.md` donne l'ordre.

Il est détaillé pour les étapes 1 à 3, plus court pour les étapes 4 et 5, qu'on précisera avant de les commencer. Chaque exigence a un numéro : un test ou un message de commit peut le citer (`MOT-3`).

La colonne « Changer » dit ce que coûterait un changement d'avis plus tard : **facile**, ou **coûteux** parce que des livres, des conventions ou des modules écrits par d'autres en dépendraient.

## 1. Périmètre

Le core a quatre rôles, détaillés dans `ARCHITECTURE.md` : le **langage commun** des modules, le **projet** et ses réglages, la **chaîne**, le **compte rendu**. Il ne comprend ni les conventions, ni les textes, ni l'epub.

| Sections | Qui en est chargé |
|---|---|
| 2, 3, 5, 6, 7 et 8 | le core et sa commande |
| 4 | les modules `import` et `reader` |
| 9 | le module `epub` |
| 10 | tout le monde |

La 2.0 livre le core, la commande `librifix`, et les modules `import`, `reader`, `dehyphenate` et les autres corrections des vieux txt, `images`, `epub` et `epubcheck`.

Hors de la 2.0 : interfaces graphiques, OCR, IA, GPU, autres formats que l'epub, publication en ligne, installation de modules écrits par d'autres depuis Internet.

## 2. Projets et fichiers

| N° | Exigence | Changer |
|---|---|---|
| PRJ-1 | Un projet = un livre. Une série, c'est plusieurs projets, créés à partir du même modèle | coûteux |
| PRJ-2 | Les textes d'origine de l'utilisateur ne sont jamais modifiés, renommés ni déplacés. Leur copie dans le projet non plus, une fois faite (PRJ-16) | jamais |
| PRJ-3 | On peut fabriquer un livre sans créer de projet : `librifix build dossier --title "…" --lang fr` (MET-3) | facile |
| PRJ-4 | `librifix new mon_livre --source dossier --title "…" --lang fr` crée le projet là où tu le demandes, avec un `librifix.toml` déjà rempli et commenté. Il refuse un dossier qui existe déjà et n'est pas vide | facile |
| PRJ-5 | Un projet déplacé ou copié ailleurs continue de marcher : tout ce qu'il lui faut est dans son dossier, et les chemins relatifs partent de `librifix.toml` | coûteux |
| PRJ-6 | Un fichier de sortie est d'abord écrit sous un nom provisoire, puis renommé. Une coupure ne laisse jamais un livre à moitié écrit | facile |
| PRJ-7 | Un fichier existant n'est remplacé qu'avec `--force`, sauf dans le dossier `output/` du projet | facile |
| PRJ-8 | Deux Librifix ne travaillent pas en même temps sur le même projet : le second s'arrête avec un message | facile |
| PRJ-9 | Une image citée avec un chemin qui sort du dossier source (`../`) est refusée | facile |
| PRJ-10 | `librifix template save projet --name nom` crée un modèle à partir d'un projet. `librifix new --template nom` le recopie dans un nouveau projet | facile |
| PRJ-11 | Un modèle garde les réglages communs : auteurs, langue, éditeur, nom de la série, convention et sa copie, style, chaîne, options des modules. Une feuille de style personnelle est copiée avec lui | facile |
| PRJ-12 | Un modèle ne garde jamais le titre, le sous-titre, le numéro du tome, la date, l'ISBN, l'identifiant, les sources ni `accept`. Il laisse aussi de côté les réglages que la fiche d'un module marque `per-book = true`, comme `ignore`, `order` et `alt` : le core n'a pas besoin de comprendre pourquoi | coûteux |
| PRJ-13 | Changer ou supprimer un modèle ne change aucun projet déjà créé | coûteux |
| PRJ-14 | Un projet garde une copie de la convention qu'il utilise, et de celles qu'elle reprend, dans son dossier `conventions/`. Elle est faite par `new`, ou par le premier `build` qui en a besoin. C'est elle qui sert ensuite : changer ta convention, ou installer un nouveau Librifix, ne change pas un livre terminé | coûteux |
| PRJ-15 | Si la convention d'origine a changé depuis la copie, c'est signalé en info. `librifix update mon_livre` refait la copie de la convention, jamais celle des textes, et seulement sur demande | facile |
| PRJ-16 | `new` copie les textes et les images dans le dossier `sources/` du projet. C'est cette copie qui sert ensuite, et que l'utilisateur corrige. Librifix n'y touche plus : il ne recopie jamais l'original par-dessus. Sans `--source`, `sources/` est créé vide, à remplir | coûteux |
| PRJ-17 | Les réponses de l'utilisateur sont enregistrées dans le projet, à part des sources. Relire le livre les applique de nouveau, sans reposer les questions, tant que chaque question est retrouvée (SIG-11) et que la réponse est encore possible. Chacune est gardée avec sa question en clair, pour pouvoir dire laquelle ne sert plus | coûteux |

Les modèles sont rangés dans `~/.config/librifix/templates/`, un dossier par modèle, facile à partager.

Nom du livre produit : le titre, sans les caractères interdits par le système. `--output` permet de choisir. Sans projet, il est créé dans le dossier courant.

## 3. Configuration

| N° | Exigence | Changer |
|---|---|---|
| CFG-1 | Format TOML, en UTF-8 | coûteux |
| CFG-2 | Priorité croissante : programme, préférences, convention, projet, commande. La convention par défaut appartient au niveau « programme », même quand une autre la reprend avec `base` : sinon, comme elle est complète, elle masquerait toutes tes préférences. Sa copie dans un projet (PRJ-14) la remplace à ce même niveau | coûteux |
| CFG-3 | Un réglage inconnu ou du mauvais type est une erreur qui donne le fichier, la ligne et le nom le plus proche (« `refrence` inconnu, voulais-tu `reference` ? »). Le core le trouve seul, avec les noms et les types déclarés dans la fiche du module. Le module contrôle ensuite le sens de ses réglages, s'il connaît `check` | facile |
| CFG-4 | Une liste remplace celle du niveau précédent, elle ne s'y ajoute pas. Exception : si la fiche du module dit `merge = "add"`, comme pour les noms de fichiers, elle s'ajoute et passe devant. Une liste vide repart de zéro dans les deux cas | coûteux |
| CFG-5 | `librifix config` affiche chaque réglage, sa valeur et le fichier qui l'a fixé | facile |
| CFG-6 | Librifix marche sans aucun fichier de configuration | facile |
| CFG-7 | Librifix ne modifie un fichier de configuration que si on le demande, et garde les commentaires | facile |
| CFG-8 | Tout ce qu'un utilisateur ou un module écrit est en anglais : mots-clés TOML, cases des motifs, noms de modules, clés JSON, codes de signalement. Le code garde ses noms français, la correspondance se fait à un seul endroit, `librifix-contrat` et la lecture de la configuration | coûteux |
| CFG-9 | Le core assemble les réglages sans connaître leur sens, et ne donne à chaque module que ceux qui le concernent, rangés sous `[options.nom-du-module]` | coûteux |
| CFG-10 | Un module peut déclarer qu'un de ses réglages désigne un fichier de réglages nommé, comme `convention` pour `reader` (`folder = "conventions"` dans sa fiche). Le core trouve ce fichier et l'ajoute à la pile. La fiche dit aussi lequel sert par défaut | coûteux |
| CFG-11 | `--set module.reglage=valeur` change n'importe quel réglage d'un module pour cette fois : `--set epub.style=classic`. La commande n'a ainsi aucune option propre à un module | coûteux |

Pourquoi CFG-4 : si tu écris `reference = ["{{n}}"]`, tu veux des accolades **à la place** des crochets, pas en plus.

## 4. Lecture, dans les modules `import` et `reader`

`import` lit les fichiers et rend du texte brut (`text`, section 5). Il ne connaît aucune convention. `reader` applique la convention à ce texte et rend un livre. Les corrections qui ont besoin des lignes passent entre les deux.

| Module | Exigences |
|---|---|
| `import` | TXT-1 à TXT-3, FIC-8, et `ignore` (FIC-6) |
| `reader` | toutes les autres de cette section |

### Règles générales

| N° | Exigence | Changer |
|---|---|---|
| CNV-1 | Aucune façon d'écrire n'est fixée dans le code : la convention `librifix` est un fichier comme les autres, intégré au programme | coûteux |
| CNV-2 | `base` reprend une autre convention. Une boucle (A reprend B qui reprend A) est une erreur claire | facile |
| CNV-3 | Une rubrique peut être coupée avec une liste vide : `italic = []` | facile |
| CNV-4 | Une convention porte un numéro de `version`, montré par `librifix config`. Un ancien projet garde celle qu'il utilisait grâce à sa copie (PRJ-14) | coûteux |
| CNV-5 | Le même texte écrit dans deux conventions donne le même livre, sauf `origin` et les passages laissés tels quels dans le doute, qui sont signalés (NOT-8) | jamais |

### Motifs

| N° | Exigence | Changer |
|---|---|---|
| MOT-1 | Cases reconnues : `{n}`, `{roman}`, `{superscript}`, `{text}`, `{caption}`, `{file}` | en ajouter est facile |
| MOT-2 | Tout le reste est pris au pied de la lettre, y compris `(`, `[`, `.` et `*` | coûteux |
| MOT-3 | `{{n}}` veut dire « un nombre entre accolades » | coûteux |
| MOT-4 | Un mot inconnu entre accolades, comme `{nun}`, est une erreur : c'est presque toujours une faute de frappe. Pour l'écrire tel quel : `\{nun}`, entre apostrophes dans le fichier TOML | coûteux |
| MOT-5 | Un motif ne dépasse jamais une ligne | facile |
| MOT-6 | Si plusieurs motifs conviennent au même endroit, le premier de la liste gagne. Entre deux rubriques, c'est le signe le plus long : `**mot**` est du gras, pas de l'italique | coûteux |
| MOT-7 | Dans un texte, `\` devant un appel ou un signe de style l'annule : `\[3]` reste `[3]`. Ce caractère se change ou se désactive avec `escape` | facile |
| MOT-8 | Les fautes de frappe d'un motif se déduisent de lui : pour `[{n}]`, un signe oublié (`[2`, `2]`), remplacé (`[2)`) ou séparé du nombre (`[ 2 ]`). Il faut qu'un de ses signes soit là | facile |

### Fichiers

| N° | Exigence | Changer |
|---|---|---|
| FIC-1 | Majuscules, accents, espaces, tirets, points, `_`, apostrophes et zéros en tête sont ignorés dans les noms | facile |
| FIC-2 | Les parties connues sont, dans l'ordre du livre : page de garde, du même auteur, mentions légales, dédicace, épigraphe, préface, avant-propos, introduction, prologue, chapitre, épilogue, conclusion, postface, annexe, chronologie, glossaire, abréviations, bibliographie, index, remerciements, à propos de l'auteur, `other` avec un nom libre, achevé d'imprimer, quatrième de couverture. Leurs noms de fichiers viennent de la convention | facile |
| FIC-3 | L'ordre est celui de la liste ci-dessus, puis le numéro. La table des matières le remplace (FIC-12), et c'est à vérifier si elle contredit les numéros (FIC-18). La liste `order = [...]` dans les options de `reader` l'emporte sur les deux. On y cite un fichier, un dossier, ou un fichier dans son dossier : `partie2/chapitre1` | facile |
| FIC-4 | Un livre peut tenir dans un seul fichier, découpé grâce au motif de titre | facile |
| FIC-5 | Deux fichiers pour la même partie : bloquant. `partie1/chapitre1` et `partie2/chapitre1` sont deux parties différentes | facile |
| FIC-6 | Un `.txt` non reconnu : bloquant, jusqu'à ce qu'on le renomme ou qu'on l'ajoute à `ignore = [...]` dans les options de `import`. Un fichier ignoré n'est pas lu du tout | facile |
| FIC-7 | Un trou dans les numéros (chapitres 1, 2, 4) : à vérifier. D'une division à la suivante, les chapitres peuvent continuer leur numérotation ou repartir à 1 | facile |
| FIC-8 | Un autre fichier inconnu (`.css`, `.odt`, `.pdf`) est signalé en info et laissé de côté, sauf s'il porte le nom d'une partie (FIC-22) | facile |
| FIC-9 | Les noms sont reconnus dans 26 langues, quelle que soit celle du livre. Un nom qui désigne deux sortes de parties est une erreur de convention | facile |
| FIC-10 | `index`, `sommaire` et `table des matières` désignent la table des matières, qui n'est pas une partie du livre. L'index de fin de livre s'appelle `index alphabétique` | coûteux |
| FIC-11 | La table des matières crée les divisions du livre (LIV-13). Une ligne est une division si des parties sont en retrait dessous, quel que soit son nom, ou si elle porte un nom de division (`division`, sous `[files]`) et qu'un chapitre la suit au même retrait. Dans ce dernier cas, elle contient les chapitres qui suivent, jusqu'à la division suivante ou une partie d'une autre sorte. Une division peut en contenir une autre. En retrait sous un chapitre, « Section 1 » est un de ses titres, pas une division | facile |
| FIC-12 | Les parties suivent l'ordre de la table des matières, et c'est dit en info s'il change. Une partie qu'elle ne cite pas reste après celle qui la précède d'habitude, dans la même division : aucune ne disparaît | facile |
| FIC-13 | Un doute sur la structure n'est jamais tranché en silence. La table reste sans effet sur ce point, et c'est à vérifier : une ligne qui est peut-être une division, une division sans chapitre, une partie citée sans fichier. Pour les dossiers : des chapitres hors des parties, un ordre que rien ne donne, un dossier au nom libre qui ne contient que certains chapitres | jamais |
| FIC-14 | Un dossier qui porte un nom de division est une division, et contient ce qui s'y trouve. Elles peuvent s'emboîter : `livre1/partie1/`. Ce n'est jamais obligatoire. Un dossier d'un autre nom, comme `textes/`, ne sert qu'à ranger. S'il contredit la table des matières, voir FIC-18. Les divisions suivent leur numéro, sinon celui de leurs chapitres | coûteux |
| FIC-15 | `partie1.txt`, dans le dossier `partie1/` ou à côté, donne le titre de la partie et son introduction. Il est facultatif : sans lui, le titre vient du nom du dossier. Sans dossier `partie1/`, et sans chapitres dans ce fichier (FIC-16), la table des matières peut dire ce qu'il contient. Sinon il est bloquant : rien ne dit quels chapitres il annonce | facile |
| FIC-16 | Un fichier au nom de division, comme `partie1.txt`, est coupé en chapitres s'il en contient. Un chapitre y commence à son nom, seul sur sa ligne (« Chapitre 1 », « Chapitre 1 : Enfance », avec un signe de `title-separator`), ou à un titre écrit avec `#`. Le numéro peut être en chiffres romains. Son titre peut être juste à la ligne suivante. Ce qui précède est le titre et l'introduction de la division. Les chapitres gardent l'ordre du fichier, sauf si d'autres sont dans le dossier de la partie : les numéros décident alors. Des noms de chapitres sans texte entre eux sont une liste : rien n'est coupé, et c'est à vérifier. Une autre partie nommée après le premier chapitre, comme « Épilogue », reste dans le texte et c'est à vérifier : `# Épilogue` la confirme. Dans un autre fichier, une ligne « Chapitre 2 » est seulement signalée. `\` devant un nom de chapitre l'annule. Un chapitre qui a aussi son propre fichier est un doublon (FIC-5) | facile |
| FIC-17 | Avec des dossiers ou des parties en un seul fichier **et** une table des matières, les deux se complètent : les dossiers disent ce que contient une division, la table donne son titre, l'ordre, et les divisions que les dossiers ne montrent pas (un tome autour de deux parties, une section dedans). Une ligne de la table est reliée à un dossier par son nom (« Partie I » et `partie1`), par le titre écrit dans `partie1.txt`, ou par ses chapitres s'ils sont les mêmes pour plus de la moitié. Une partie et son premier chapitre peuvent avoir le même titre. La table lève les doutes qu'elle explique, comme l'ordre de dossiers sans numéro | facile |
| FIC-18 | Quand la table et les fichiers se contredisent, aucun des deux ne l'emporte d'office : c'est à vérifier, et l'utilisateur choisit. Une contradiction est un texte rangé dans une autre partie, une division qui coupe un dossier, un ordre contraire aux numéros ou au fichier où les chapitres se suivent, ou deux titres différents pour une partie. En attendant, la lecture est provisoire et ne perd rien : elle suit les dossiers pour le contenu, la table pour l'ordre, et garde le titre écrit dans la partie. `review` pose ces questions avec les deux réponses possibles (CMD-16) | jamais |
| FIC-19 | Un dossier dont le nom commence par un point, comme `.git`, n'est pas ouvert. C'est dit en info | facile |
| FIC-20 | Un fichier au nom inconnu, mais proche d'un nom connu avec les mêmes nombres, est bloquant avec ce nom proposé : « chapitre 3 » pour `chaptire 3.txt`. Une faute pour quatre lettres au plus, et un seul nom à cette distance. Deux lettres échangées comptent pour une faute | facile |
| FIC-21 | Tant que les pages `.xhtml` ne sont pas lues (FMT-3), chacune est bloquante : son texte manquerait au livre. L'utilisateur peut la laisser hors du livre par une réponse, ou avec `ignore = [...]` | facile |
| FIC-22 | Un texte dans un format non lu (`.md`, `.html`, `.doc`, `.docx`, `.odt`, `.rtf`, `.pdf`) est bloquant s'il porte le nom d'une partie, de ses notes ou d'une division, avec les mêmes issues que FIC-21. Il reste une info si un `.txt` du même nom, dans la même division, le remplace : c'est alors son original | facile |

### Texte

| N° | Exigence | Changer |
|---|---|---|
| TXT-1 | Encodages lus : UTF-8 avec ou sans marque BOM, UTF-16 avec BOM, Windows-1252, et Windows-1250 pour les langues d'Europe centrale. Un encodage deviné est signalé | facile |
| TXT-2 | Un fichier illisible est bloquant, jamais remplacé par des `?`. Est illisible un fichier qui contient des octets nuls sans être en UTF-16 avec BOM, plus de 1 % de caractères de contrôle (hors tabulation, fins de ligne et saut de page), ou un octet qui n'existe pas dans l'encodage choisi. Le seuil est à ajuster avec de vrais fichiers | jamais |
| TXT-3 | Fins de ligne Linux, Windows et ancien Mac acceptées | facile |
| TXT-4 | Le titre est la première ligne écrite. Si elle ne donne que le nom du chapitre, comme « Chapitre 2 », une ligne courte juste dessous en fait partie. Une image au-dessus du titre, présente ou non, n'est pas le titre. Un titre de plus de 100 caractères, ou qui finit comme une phrase, est à vérifier, sauf s'il est écrit avec `#` ou nomme sa partie | facile |
| TXT-5 | Style : italique `*mot*`, gras `**mot**`, et aussi `<em>`, `<i>`, `<strong>` et `<b>`, comme dans la v1. Ce sont des motifs de la convention. Un signe ouvert et jamais fermé reste du texte, comme un signe isolé : `3 * 4 * 5`, `2*3*4`. Un exposant ou un indice, si la convention leur donne un signe, se colle à un mot et tient en un mot : `x^2^`, `H~2~O` | facile |
| TXT-6 | Les codes courants comme `&amp;`, `&nbsp;` ou `&#233;` deviennent leur caractère, et leur nombre est signalé. Ce qu'ils donnent n'est que du texte : `&lt;b&gt;` s'affiche `<b>`, sans mettre en gras. `\&amp;` ou `html-codes = false` les gardent tels quels, pour un livre qui parle de HTML. Un code inconnu et les autres balises, comme `<u>`, restent tels quels avec un signalement. `html = true` ajoute `<sup>`, `<sub>` et `<br>`, pour les anciens livres | facile |
| TXT-7 | La typographie (guillemets, espaces insécables) n'est pas touchée par la lecture. Ce sera un module | facile |
| TXT-8 | Une ligne qui correspond à `separator` devient une coupure entre deux scènes. Elle est cherchée avant le style : `***` seul n'est ni du gras ni de l'italique | facile |
| TXT-9 | Un intertitre s'écrit avec des `#`, de `## Texte` (niveau 2) à `###### Texte` (niveau 6), **ou** sans signe, avec un retrait (TXT-12). Il est aussi deviné sans signe ni retrait : une ligne qui a la forme d'un titre, après une ligne vide, et collée à un paragraphe d'au moins 80 caractères. Il est alors de niveau 2, et à vérifier. `guess-subheading = false` ne garde que les `#`. Jamais dans les notes | facile |
| TXT-10 | Les caractères de contrôle sont retirés du texte, et comptés en info : un epub ne peut pas les contenir | facile |
| TXT-11 | Avant de lire, `reader` observe les retraits du livre entier, et dit en info ce qu'il en tire : si les paragraphes commencent par un alinéa, et quels retraits sont des niveaux de titres, avec quelle certitude. Les règles sont plus bas | facile |
| TXT-12 | Une ligne isolée qui a la forme d'un titre, au retrait d'un niveau, devient un intertitre de ce niveau : en info si le niveau est sûr, à vérifier s'il est possible ou si les titres sont centrés. Les `#` l'emportent sur le retrait. Si le livre a un niveau sûr, une ligne courte sans retrait reste un paragraphe, signalée en info | facile |
| TXT-13 | Si l'auteur fournit une table des matières, ses lignes sont retrouvées dans le livre : les titres des parties, puis les intertitres dans le texte de leur partie. Une ligne retrouvée est un titre sûr. Une ligne introuvable et un chapitre absent de la table sont à vérifier. Les règles sont plus bas | facile |
| TXT-14 | Les sortes de parties de `untitled` n'ont pas de titre : leur première ligne est du texte, sauf écrite avec `#`, ou si elle ne dit que le nom de la partie, comme « Dédicace » | facile |
| TXT-15 | Dans un fichier Unicode, un caractère de contrôle entre U+0080 et U+009F est un signe de Windows mal copié : U+0092 devient une apostrophe. C'est réparé, et compté en info. S'il ne correspond à aucun signe, le fichier est illisible (TXT-2) | facile |

**Comment la table des matières est lue** (TXT-13)

- **Comparer** : majuscules, accents, espaces et ponctuation ne comptent pas, ni une numérotation comme `1.2`. « Chapitre 3 », « Chapitre 3 : Enfance » et « Enfance » désignent la même partie.
- **Numéro de page** : retiré avec ses points de suite, sa tabulation ou ses espaces.
- **Niveau** : le plus petit retrait sous une partie est le niveau 2, le suivant le niveau 3. Sans aucun retrait, la numérotation sert : `1.2.1` est de niveau 3.
- **Place** : les titres se suivent dans la table comme dans le texte. Une ligne en retrait est cherchée dans sa partie avant d'être prise pour une autre partie.
- **Doutes levés** : le retrait d'un titre retrouvé donne le niveau des autres titres au même retrait, même si la table ne les cite pas.
- **Désaccord** : les `#` écrits dans le texte l'emportent, et la différence est à vérifier.
- La table sert même avec `guess-subheading = false`. Elle n'entre pas dans le livre : `epub` en fabrique une.

**Ce que les retraits veulent dire** (TXT-11). Une tabulation compte pour quatre espaces.

- **Alinéa** : le retrait le plus courant, si au moins la moitié des paragraphes en ont un.
- **Forme d'un titre** : 80 caractères au plus, une majuscule ou un chiffre au début, pas de ponctuation à la fin. Les signes de style et les appels de note ne comptent pas. Des lignes courtes qui se touchent sont des vers ou une adresse.
- **Niveaux** : chaque retrait de titre, autre que l'alinéa, est un niveau. Le plus petit est le niveau 2. Le nombre d'espaces n'est fixé nulle part : c'est l'habitude de l'auteur qui compte.
- **Certitude** : un niveau est sûr s'il a au moins trois titres, et aucun paragraphe au même retrait. Sinon, il est possible. S'il a plus de paragraphes que de titres, ce n'est pas un niveau.
- **Faute de frappe** : un retrait voisin d'un autre, à un espace près et dix fois plus rare, le rejoint.
- **Titres centrés** : leur milieu est aligné, pas leur début. Ils forment un seul niveau.
- **Plus de cinq retraits différents** : aucun niveau n'en est tiré, et c'est à vérifier.

### Notes

| N° | Exigence | Changer |
|---|---|---|
| NOT-1 | Un appel ne devient un lien que si la note existe dans la même partie, et si l'ordre demandé est respecté (NOT-8). Sinon le texte reste intact | jamais |
| NOT-2 | `placement` dit où sont les notes. `auto`, par défaut : dans un fichier à part, sinon à la fin du texte si elles y sont prouvées. `file` et `end` l'imposent. À la fin, elles commencent à la dernière suite de numéros croissants. Sous un titre de notes ou un trait, il suffit qu'une soit appelée. Sans rien au-dessus, elles doivent toutes l'être, et c'est à vérifier. Sinon, le texte reste tel quel, et c'est à vérifier dès qu'une note est annoncée ou appelée. Un fichier de notes l'emporte. Pour le bas de page, voir NOT-9 | facile |
| NOT-3 | Aucune limite de nombre. Une note continue jusqu'au début de la suivante, et peut donc avoir plusieurs paragraphes | facile |
| NOT-4 | Une même note peut être appelée autant de fois qu'on veut, quelle que soit la convention. Elle n'est écrite qu'une fois dans les sources et dans le livre | jamais |
| NOT-5 | Note jamais appelée : gardée dans le livre, à vérifier | facile |
| NOT-6 | Deux notes avec le même numéro dans une partie : les deux sont gardées, l'appel va à la première, à vérifier | facile |
| NOT-7 | Un nombre qui ressemble à un appel sans note : info, regroupé par fichier pour ne pas noyer le reste | facile |
| NOT-8 | Avec `reference-order = "any"`, l'existence de la note suffit. Avec `"sequential"`, le premier appel d'une note doit aussi se trouver après ceux des notes précédentes et avant ceux des suivantes. Une note sans appel est sautée. Ensuite, le même numéro est un nouvel appel de cette note : il est lié, et listé à vérifier, car ce peut être le « ² » de « 5 m² ». Un nombre qui arrive avant son tour n'est pas lié, et il est listé à vérifier | facile |
| NOT-9 | Avec `placement = "page-bottom"`, un appel et sa note se cherchent dans la même page. La numérotation peut donc repartir à chaque page sans que NOT-6 s'applique | facile |
| NOT-10 | Ce qui est écrit avant la première note, comme « Notes du chapitre 1 », devient le titre des notes. S'il y a plusieurs lignes, c'est à vérifier. Un fichier de notes où aucune note n'est reconnue est bloquant | facile |
| NOT-11 | À la fin d'un texte, un titre écrit avec un signe ou au nom d'une partie connue, comme « Bibliographie », arrête les notes : la suite reste dans le texte, et un numéro en tête de ses lignes n'est pas un appel. Si la dernière note est la seule à avoir plusieurs lignes, c'est à vérifier | facile |
| NOT-12 | Des notes peuvent servir à plusieurs parties : celles de `notes partie 1.txt`, de `notes.txt` (tout le livre, ou le dossier d'une partie), ou de la fin d'une partie coupée en chapitres (FIC-16). Chacune va dans le texte qui l'appelle. Si les numéros repartent à 1, des lignes comme « Chapitre 2 », « Notes du chapitre 2 » ou le titre du chapitre disent à qui sont les notes, et « Partie 2 » de quelle partie on parle. Ces lignes sont retirées, en info, sauf si elles disent autre chose que le titre déjà dans le livre : « Chapitre 1 : Souvenirs » devient alors le titre de ces notes. Sans elles, chaque retour à 1 est le chapitre suivant, seulement si toutes les notes et tous les appels correspondent, et c'est à vérifier. Sinon, c'est bloquant : un appel pourrait mener à la mauvaise note. Une note appelée depuis deux chapitres est copiée dans chacun, et signalée. Une note jamais appelée reste avec la précédente. Un chapitre qui a ses propres notes n'en reçoit pas. À la fin d'une partie, si le dernier chapitre appelle toutes les notes, elles sont à lui | facile |
| NOT-13 | `reader` garde toujours le numéro écrit par l'auteur, pour que les signalements correspondent aux sources. Le numéro affiché est choisi par `epub` (EPB-19) | coûteux |
| NOT-14 | Un appel mal écrit (MOT-8) est à vérifier si sa note existe et que rien ne l'appelle. Une note mal écrite l'est si son numéro manque juste à cet endroit : entre celles d'avant et d'après, ou à la suite. Sans réponse, le texte reste tel quel. Un nombre comme `[1978` qui ne correspond à rien n'est pas signalé | facile |

### Images

| N° | Exigence | Changer |
|---|---|---|
| IMG-1 | Une ligne n'est une image que si elle correspond au motif **et** que le fichier existe | jamais |
| IMG-2 | Une ligne faite seulement d'un nom d'image introuvable reste du texte, à vérifier | facile |
| IMG-3 | Les images peuvent être dans des sous-dossiers, citées par leur chemin, ou par leur nom s'il est unique. La plus proche du texte l'emporte : d'abord son dossier, puis ceux qui le contiennent. Une image jamais citée est signalée en info | facile |
| IMG-4 | La description d'une image ne s'écrit pas dans le texte. On peut la donner dans le projet, sous `[options.reader.alt]`, avec le nom de l'image. Un nom d'image introuvable y est signalé | facile |
| IMG-5 | Une image introuvable dont le nom est proche de celui d'une seule image, ou n'en diffère que par l'extension, est à vérifier avec cette image proposée. Les nombres doivent être les mêmes : `photo 2.jpg` n'est pas une faute pour `photo 1.jpg` | facile |
| IMG-6 | Le module `images` ramène une image plus grande que `max-width` × `max-height` à cette limite, sans la déformer ni jamais l'agrandir. 1440 × 1920 par défaut : l'écran d'une liseuse de 8 pouces. `0` enlève une limite, `resize = false` les deux | facile |
| IMG-7 | Un PNG ou un GIF fixe devient ce qui pèse le moins. Un JPEG ne remplace une image sans perte que s'il pèse moins de la moitié : une photo l'est, un dessin garde ses traits nets. Un JPEG déjà à la bonne taille n'est pas récrit. `convert = false` garde les formats, `jpeg-quality` règle les JPEG (85 par défaut) | facile |
| IMG-8 | Un PNG garde chaque pixel, et une transparence perdue en JPEG devient blanche. Le profil de couleurs est conservé | facile |
| IMG-9 | Une image animée n'est jamais touchée, ni une image aux couleurs d'imprimerie (CMJN). Si elle dépasse la limite, c'est signalé. Une image abîmée reste telle quelle, à vérifier | jamais |
| IMG-10 | Une photo dont le fichier dit qu'elle est couchée est redressée : la réduire effacerait cette note. `auto-rotate = false` l'ignore | facile |
| IMG-11 | Une image traitée garde son nom, même si son format change : le livre et les messages parlent du fichier que l'utilisateur connaît. Le type d'une image se lit donc dans son contenu, jamais dans son extension | coûteux |

### Autres formats que le `.txt`

Prévus à l'étape 4, sauf FMT-6. Jusque-là, seul le `.txt` est lu.

| N° | Exigence | Changer |
|---|---|---|
| FMT-1 | `reader` lit chaque fichier selon son extension : `.txt`, `.md`, `.html` ou `.xhtml`. Un livre peut les mélanger. Les noms, l'ordre, les dossiers, la table des matières et les questions marchent de la même façon pour tous. `import` les transmet sans les interpréter (BRU-2) | coûteux |
| FMT-2 | Un `.md` donne ses titres, styles, images, liens, listes, citations, tableaux et notes `[^1]`. Ce que Librifix n'y comprend pas reste du texte et c'est signalé | facile |
| FMT-3 | Une page `.html` ou `.xhtml` est adaptée par défaut : son texte et le sens de ses balises entrent dans le livre, qui lui donne la même mise en forme qu'aux autres pages. Son apparence (attributs `style`, classes, polices, couleurs), ses menus et ses scripts n'y entrent pas, et c'est signalé. Un texte n'est jamais retiré en silence | coûteux |
| FMT-4 | Un réglage conserve une page `.xhtml` telle quelle au lieu de l'adapter, pour tout le livre ou page par page, comme une page de garde soignée (EPB-15). Son nom est à fixer à l'étape 4 | facile |
| FMT-5 | Le contrôle du texte perdu (SIG-12) vaut pour tous les formats | jamais |
| FMT-6 | Après la 2.0 : `.docx`, `.odt` et `.epub`, puis `.pdf` en dernier. Un PDF scanné suit le chemin des pages numérisées. Un PDF qui contient du texte devient du texte brut, avec ses pages, et suit celui des vieux txt | facile |

## 5. Le langage commun : le livre et le texte brut

### Le livre

C'est ce que tous les modules partagent, donc le plus coûteux à changer. On fixe la structure, et on prévoit comment l'enrichir (LIV-9 à LIV-11). Un livre est **un dossier** : `book.json` et un sous-dossier `media/` avec les images.

```json
{
  "format": 1,
  "metadata": {"title": "Alan Turing", "authors": ["Jean Dupont"], "language": "fr"},
  "parts": [{
    "id": "chapter-1",
    "kind": {"type": "chapter", "number": 1},
    "title": [{"type": "plain", "text": "Enfance"}],
    "blocks": [{
      "id": "b-7f3a91c2d4",
      "type": "paragraph",
      "inlines": [
        {"type": "plain", "text": "Turing"},
        {"type": "note_ref", "note": "chapter-1/note-1"},
        {"type": "italic", "inlines": [{"type": "plain", "text": " naît à Londres"}]}
      ],
      "origin": {"file": "chapitre1.txt", "line": 3}
    }],
    "notes": [{"id": "chapter-1/note-1", "mark": "1", "blocks": []}],
    "subparts": []
  }]
}
```

| N° | Exigence | Changer |
|---|---|---|
| LIV-1 | `format` est un numéro. Librifix refuse un format plus récent que lui, et sait convertir les plus anciens | coûteux |
| LIV-2 | Chaque partie, bloc et note a un identifiant unique dans le livre, calculé comme indiqué plus bas. Un module ne change jamais un identifiant existant. Il laisse vide celui de ce qu'il ajoute, le core le remplit. Seule exception : une note ajoutée, dont il choisit l'identifiant pour pouvoir l'appeler. Le core refuse un livre où deux identifiants sont égaux. Un module compare les identifiants, il ne cherche jamais à lire ce qu'ils contiennent | coûteux |
| LIV-3 | `mark` garde ce qui était écrit (1, *, a). Le numéro affiché est choisi par le module de sortie | coûteux |
| LIV-4 | Le livre décrit le sens, jamais l'apparence : pas de couleur, de taille ni de police | coûteux |
| LIV-5 | `origin` dit d'où vient chaque bloc. Un module qui fusionne deux blocs garde l'identifiant et l'origine du premier. S'il en coupe un en deux, le premier morceau garde l'identifiant, et les deux gardent l'origine | coûteux |
| LIV-6 | Lire puis réécrire un livre donne exactement le même contenu. Un champ absent, vide ou `null` veut dire la même chose, sauf `alt` (LIV-14) | jamais |
| LIV-7 | Relire des sources modifiées garde l'identifiant de tous les blocs dont le texte n'a pas changé et n'existe qu'une fois dans le livre, même si on a ajouté, retiré ou déplacé des paragraphes. L'atelier n'est pas nécessaire pour ça. Pour un texte répété (« — Oui. »), l'identifiant peut passer d'un exemplaire à l'autre : LIV-8 en tient compte | coûteux |
| LIV-8 | Une correction faite à la main garde le texte que le bloc avait, celui des blocs juste avant et juste après, et si ce texte était unique dans le livre. Elle est appliquée si le texte était unique et l'est encore, ou si un seul bloc a le même texte **et** les mêmes voisins. Dans tous les autres cas, elle n'est pas appliquée : elle est signalée | coûteux |
| LIV-9 | Ajouter un champ ou une sorte de bloc ne change pas le numéro de `format`. Le retirer ou en changer le sens, si | coûteux |
| LIV-10 | Un module laisse intact et recopie ce qu'il ne connaît pas : champ, sorte de bloc ou sorte de texte. Pour que ce soit utilisable par tous, une sorte range toujours son texte dans des champs `inlines` ou `blocks`, à n'importe quelle profondeur. Un module de sortie qui reçoit une sorte inconnue la signale et garde au moins ce texte | coûteux |
| LIV-11 | `extensions` accueille les informations propres à un module, sous son nom : `{"ocr-tesseract": {"confidence": 0.82}}`. On en trouve sur le livre, les parties, les blocs et les notes. Aucun autre module ne doit en avoir besoin pour marcher | coûteux |
| LIV-12 | Les métadonnées du projet complètent celles trouvées dans les sources, et passent avant elles | coûteux |
| LIV-13 | Le titre d'une partie est son champ `title` : c'est le niveau 1. Un intertitre est un bloc `heading`, de niveau 2, 3… comme `h2` et `h3` en HTML. Il reste dans sa partie, donc les notes du chapitre aussi. `subparts` est réservé aux vraies divisions, comme « Première partie », qui contiennent des chapitres | coûteux |
| LIV-14 | Une image a une légende (`caption`), visible, et une description (`alt`), pour ceux qui ne la voient pas. Sans `alt`, la description est inconnue : le module de sortie choisit quoi écrire et le signale (EPB-17). Un `alt` vide veut dire que l'image est décorative | coûteux |
| LIV-15 | `cover` donne le nom de l'image de couverture, dans `media/`. Il est facultatif | coûteux |
| LIV-16 | Une coupure entre deux scènes est un bloc `separator`, sans texte. Le module de sortie choisit son apparence | coûteux |
| LIV-17 | Une liste (`list`) est numérotée ou non. Chaque élément contient des blocs, donc une liste peut en contenir une autre | coûteux |
| LIV-18 | Un poème (`verse`) est fait de strophes, et une strophe de vers. Un vers n'est jamais recollé au suivant | coûteux |
| LIV-19 | Un tableau (`table`) est fait de lignes et de cellules. Une cellule peut être un en-tête, ou en couvrir plusieurs. Il peut avoir une légende | coûteux |
| LIV-20 | Un lien (`link`) mène soit à une adresse (`url`), soit à un endroit du livre (`ref`, un identifiant). Un `ref` qui ne mène nulle part est signalé, et le texte du lien est gardé | coûteux |
| LIV-21 | Une partie peut avoir un sous-titre (`subtitle`), et un titre au-dessus de ses notes (`notes_title`), comme « Notes du chapitre 1 » | coûteux |
| LIV-22 | `line_break` est un retour à la ligne sans changer de paragraphe, dans une adresse ou une signature | coûteux |
| LIV-23 | `foreign` est un passage dans une autre langue que le livre, pour que la lecture vocale le prononce bien | coûteux |

#### Tout ce qu'un livre peut contenir

**Le livre** : `format`, `metadata`, `cover`, `parts`, `extensions`.

**Les métadonnées** (`metadata`)

| Champ | Sens |
|---|---|
| `title`, `subtitle` | titre, sous-titre |
| `authors` | un ou plusieurs auteurs |
| `contributors` | nom (`name`) et rôle (`role`) : traducteur, illustrateur... |
| `language` | la langue du livre |
| `publisher`, `date` | éditeur, date |
| `identifier`, `isbn` | identifiant du livre, ISBN |
| `series` | nom de la série (`name`) et numéro du tome (`volume`) |
| `subjects`, `description` | sujets, résumé |
| `rights`, `source` | droits, ouvrage d'origine |

**Les parties** (`parts`) : `id`, `kind`, `title`, `subtitle`, `blocks`, `notes`, `notes_title`, `subparts`, `extensions`. `kind` contient un `type`, un numéro facultatif (`number`) et, pour `other`, un nom libre (`name`).

| `type` | Sens | `type` | Sens |
|---|---|---|---|
| `title_page` | page de garde fournie | `afterword` | postface |
| `also_by` | du même auteur | `appendix` | annexe, complément |
| `copyright` | mentions légales | `chronology` | chronologie |
| `dedication` | dédicace | `glossary` | glossaire |
| `epigraph` | épigraphe | `abbreviations` | abréviations |
| `preface` | préface | `bibliography` | bibliographie |
| `foreword` | avant-propos | `index` | index alphabétique |
| `introduction` | introduction | `acknowledgments` | remerciements |
| `prologue` | prologue | `about_author` | à propos de l'auteur |
| `part` | division qui contient des chapitres | `other` | autre, avec un nom libre |
| `chapter` | chapitre | `colophon` | achevé d'imprimer |
| `epilogue` | épilogue | `back_cover` | quatrième de couverture |
| `conclusion` | conclusion |  | |

Le sommaire n'est pas une partie : `epub` le fabrique à partir des titres. L'index, lui, est écrit par l'utilisateur.

**Les notes** (`notes`) : `id`, `mark`, `blocks`, `extensions`.

**Les blocs** (`blocks`) ont tous `id`, `type`, `origin` et `extensions`, plus :

| `type` | Sens | Champs |
|---|---|---|
| `paragraph` | paragraphe | `inlines` |
| `heading` | intertitre | `level` (à partir de 2), `inlines` |
| `list` | liste | `ordered`, `start` (premier numéro), `items`, chacun avec ses `blocks` |
| `quote` | citation | `blocks` |
| `verse` | poème | `stanzas`, chacune avec ses `lines`, chacune avec ses `inlines` |
| `table` | tableau | `caption`, `rows`, chacune avec ses `cells` : `inlines`, `header`, `colspan`, `rowspan` |
| `image` | image | `file`, `alt`, `caption` |
| `separator` | coupure entre deux scènes | aucun |
| `xhtml` | page fournie toute faite | `source` |

**Dans une phrase** (`inlines`, et aussi `title`, `subtitle`, `notes_title` et `caption`)

| `type` | Sens | Champs |
|---|---|---|
| `plain` | texte simple | `text` |
| `italic`, `bold` | italique, gras | `inlines` |
| `superscript`, `subscript` | exposant (XXᵉ), indice (H₂O) | `inlines` |
| `link` | lien | `inlines`, et `url` ou `ref` |
| `line_break` | retour à la ligne | aucun |
| `foreign` | passage dans une autre langue | `language`, `inlines` |
| `note_ref` | appel de note | `note` |

`crates/librifix-contrat/tests/livre_complet.json` montre chaque élément au moins une fois.

La langue commune prévoit tout cela dès le départ, mais les modules l'apprennent peu à peu. En attendant, LIV-10 s'applique : ce qu'un module de sortie ne sait pas encore mettre en forme est signalé, et son texte est gardé.

**Comment les identifiants sont calculés**

| Pour | Calculé à partir de | Exemple |
|---|---|---|
| une partie | son genre et son numéro, ou son nom si elle n'a pas de numéro. Une sous-partie commence par l'identifiant de celle qui la contient | `chapter-1`, `other-chronologie`, `part-1/chapter-1` |
| une note | sa partie et sa marque | `chapter-1/note-12` |
| un bloc | sa sorte et son contenu, tels que `reader` les a compris, donc sans les signes de la convention. Un appel de note compte par sa marque, pas par l'identifiant de la note : le bloc garde ainsi le sien si le chapitre change de numéro. Pour une image, son fichier et sa légende, pas sa description, qui vient des réglages (IMG-4). Un bloc contenu dans celui-ci compte par son texte, pas par son origine ni ses `extensions` | `b-7f3a91c2d4` |

Si le résultat existe déjà dans le livre, on ajoute un numéro, dans l'ordre du livre : `b-7f3a91c2d4#2`, `chapter-1/note-12#2`. Quand le core remplit un identifiant laissé vide par un module, il prend le premier numéro libre et ne touche pas aux autres.

Pourquoi le contenu et pas un simple numéro : plus tard, tu corrigeras un paragraphe à la main dans la gui. Pour que ta correction survive quand on relance une étape, il faut retrouver ce paragraphe. Avec de simples numéros (1, 2, 3…), un paragraphe ajouté au début décalerait tous les autres, et la correction irait au mauvais endroit. Ces identifiants ne servent qu'au travail : ils ne sortent jamais dans l'epub (EPB-9).

Pourquoi LIV-8 regarde les voisins : un roman contient dix fois « — Oui. ». Si tu corriges le troisième et qu'un nouveau « — Oui. » apparaît au début, le troisième n'est plus le même. Le texte seul ne le montre pas, puisqu'il est identique. Les voisins, si. S'ils ont changé aussi, Librifix ne devine pas : il te le dit.

**D'où viennent les métadonnées, et où elles sont gardées**

| N° | Exigence | Changer |
|---|---|---|
| MET-1 | Pour fabriquer un livre, le titre et la langue sont obligatoires, et contrôlés avant de commencer : la langue sert dès `import`, pour les vieux encodages. S'il en manque, rien n'est lancé, et le message donne la commande ou la ligne à écrire. `inspect` et `detect` ne les demandent pas. Sans auteur : à vérifier. Tout le reste est facultatif | facile |
| MET-2 | Elles sont toujours reçues, contrôlées et gardées, avec ou sans projet, et quelle que soit l'interface. Dans un projet, elles sont dans la rubrique `[book]` de `librifix.toml`. Sans projet, elles sont dans la fiche de ce dossier de textes, un fichier de même forme rangé avec les données de Librifix, jamais dans le dossier de l'utilisateur (PRJ-2). Relancer le même dossier la retrouve, et le dit | coûteux |
| MET-3 | Au terminal, elles se donnent avec `--title`, `--author` (qui se répète) et `--lang`, puis `--meta champ=valeur` pour les autres : `--meta publisher="Mon éditeur"`, `--meta series.name="Vies de savants"`. Une valeur vide retire le champ. `build` les enregistre et dit où : elles décrivent le livre, contrairement à `--set` qui vaut pour cette fois. `inspect` s'en sert sans rien enregistrer (CMD-10) | facile |
| MET-4 | Priorité croissante, champ par champ : celles que les sources contiennent déjà (LIV-12), les préférences, le projet ou la fiche du dossier, la commande | coûteux |
| MET-5 | Les préférences peuvent avoir une rubrique `[book]`, pour ce qui revient à chaque livre : `authors`, `language`, `publisher`, `rights`. Un autre champ y est refusé, car il est propre à un livre. La langue des messages reste `language`, hors de cette rubrique | facile |
| MET-6 | Une valeur mal écrite est une erreur qui donne sa place, comme pour un réglage (CFG-3). La langue est un code comme `fr` ou `pt-BR`, la date s'écrit `2026`, `2026-12` ou `2026-12-27`, et le dernier chiffre d'un ISBN est contrôlé | facile |
| MET-7 | Juste avant le module qui fabrique la `publication`, le core écrit les métadonnées dans le livre. Ce module les lit là, et seulement là | coûteux |
| MET-8 | Librifix n'invente rien : sans éditeur, il n'y a pas d'éditeur. La v1 écrivait « Librifix » | facile |
| MET-9 | Lire, contrôler et enregistrer les métadonnées sont des opérations du core. La commande les reçoit par ses options, la gui et la webui par un formulaire, et toutes appellent les mêmes. Une interface n'écrit jamais elle-même dans `librifix.toml` ou dans une fiche. Un livre commencé dans l'une peut donc être repris dans une autre, sur la même machine | coûteux |
| MET-10 | La fiche d'un dossier est retrouvée par le chemin de ce dossier. S'il est déplacé ou renommé, ses métadonnées sont à redonner : pour un livre qui voyage, il faut un projet (PRJ-5) | facile |

### Le texte brut

C'est la matière `text` : ce que rendent `import` et un OCR, ce que corrigent les modules de vieux txt, ce que lit `reader`. Un dossier avec `text.json`, et un sous-dossier `files/` pour les fichiers qui accompagnent le texte.

```json
{
  "format": 1,
  "files": [{
    "path": "chapitre1.txt",
    "lines": [
      {"line": 1, "text": "Enfance"},
      {"line": 2, "text": ""},
      {"line": 3, "text": "Turing[1] naît à Londres.", "page": 7}
    ]
  }]
}
```

| N° | Exigence | Changer |
|---|---|---|
| BRU-1 | Chaque ligne garde son fichier, son numéro et son texte, sans la fin de ligne. `page`, la position et la fiabilité sont facultatives | coûteux |
| BRU-2 | `import` garde toutes les lignes, même vides, et n'interprète rien : ni titre, ni note, ni style | coûteux |
| BRU-3 | Un module qui corrige ne renumérote pas les lignes : `line` désigne toujours la ligne de la source. S'il en fusionne deux, il garde le numéro de la première | coûteux |
| BRU-4 | Une ligne vidée par une correction est retirée : laissée vide, elle passerait pour une séparation entre deux paragraphes | facile |
| BRU-5 | Les images, les `.xhtml` et les textes dans un format non lu sont copiés dans `files/` sans être modifiés, avec leur chemin relatif. C'est là que `reader` vérifie qu'une image existe (IMG-1), et qu'aucune partie ne manque (FIC-22) | coûteux |
| BRU-6 | Le numéro de `format`, les ajouts, les champs inconnus et `extensions` suivent les mêmes règles que pour le livre (LIV-1, LIV-9 à LIV-11) | coûteux |
| BRU-7 | Lire puis réécrire un texte brut donne exactement le même contenu | jamais |

Exemple avec `dehyphenate` : « une histoire exem- » puis « plaire et courte » devient « une histoire exemplaire » puis « et courte ». Les deux lignes gardent leur numéro, et la correction est signalée (SIG-2).

## 6. Le langage commun : modules et chaîne

| N° | Exigence | Changer |
|---|---|---|
| MOD-1 | Un module interne et un module externe ont la même fiche et passent les mêmes tests | coûteux |
| MOD-2 | Nom en minuscules, chiffres et tirets. Un module installé par l'utilisateur ne peut pas prendre le nom d'un module interne ou fourni avec Librifix | facile |
| MOD-3 | Le core vérifie toute la chaîne **avant** de commencer : modules présents, réglages valables (CFG-3, puis `check`), chaque sortie compatible avec l'entrée suivante. Seule exception : un module absent placé après celui qui fabrique la `publication`, comme `epubcheck`, n'empêche pas de créer le livre. Il est annoncé « non vérifié », avec le nom du module manquant | facile |
| MOD-4 | L'échange se fait par des dossiers dans l'atelier et des messages JSON, un par ligne, en UTF-8 | coûteux |
| MOD-5 | Un module externe réussit s'il termine avec le code 0 **et** a envoyé `end`. Sinon la chaîne s'arrête et l'étape précédente reste valable | coûteux |
| MOD-6 | Ce qu'un module écrit sur sa sortie d'erreur va dans les logs | facile |
| MOD-7 | Ctrl+C arrête aussi le module en cours | facile |
| MOD-8 | Pas de durée maximale par défaut, un OCR peut être long. Réglable par module | facile |
| MOD-9 | Seuls sont lancés les modules installés par l'utilisateur et ceux livrés avec Librifix. Un projet qui contient une clé `command` est refusé | jamais |
| MOD-10 | Un module externe reçoit une copie de sa matière d'entrée : s'il l'abîme, l'original de l'atelier reste bon | facile |
| MOD-11 | Une demande porte une action : `run`, obligatoire, `check` ou `detect`. La fiche du module dit lesquelles il connaît. Un défaut trouvé par `check` est un signalement bloquant qui nomme le réglage (`option`) | coûteux |
| MOD-12 | Le contrat évolue comme le livre : ajouter ne casse rien, tout autre changement augmente son numéro. Le core refuse un module qui demande un contrat plus récent que le sien | coûteux |
| MOD-13 | Les signalements d'une étape sont gardés avec son résultat, et répétés quand l'étape est reprise de l'atelier | jamais |
| MOD-14 | Modifier un fichier d'un module externe suffit à refaire son étape, même si son numéro de version n'a pas changé | facile |
| MOD-15 | La fiche dit quelles métadonnées le module lit (`metadata = ["language"]`). La demande contient celles-là et pas d'autres | coûteux |
| MOD-16 | Un module de contrôle termine par un verdict dans `end` : `passed`, `failed` ou `not-checked`. Un livre non conforme est un verdict `failed`, pas un échec du module : il termine avec le code 0. Sans verdict, le livre est « non vérifié » | coûteux |
| MOD-17 | Après un module qui déclare `output = "none"`, la matière précédente continue dans la chaîne, inchangée | coûteux |
| MOD-18 | Le résultat d'une étape est réutilisé seulement si rien de ce qui l'a produit n'a changé : sa matière d'entrée, le module, ses réglages et les métadonnées qu'il lit. Le nombre de threads n'en fait pas partie, puisqu'il ne change pas le résultat | facile |
| MOD-19 | La fiche peut donner une commande par système : `command`, puis `command-windows` et `command-macos` qui la remplacent. Python ne s'appelle pas partout `python3` | facile |
| MOD-20 | La fiche donne la catégorie du module (`stage`), prise dans la liste plus bas. Le core connaît leur ordre et les matières qu'elles acceptent, pas ce que font les modules. Une fiche dont les matières ne vont pas avec la catégorie est refusée | coûteux |
| MOD-21 | Placer un module automatiquement, c'est l'insérer après ceux des catégories précédentes, et par ordre alphabétique dans la sienne, sans déplacer les autres. S'il partage sa catégorie, c'est signalé en info. Un module sans catégorie n'est pas placé : Librifix montre les places possibles | facile |
| MOD-22 | L'ordre écrit dans le projet l'emporte toujours, tant que les matières s'enchaînent (MOD-3). Rien n'indique si une place vient de l'utilisateur ou de Librifix : le résultat est le même | coûteux |
| MOD-23 | `import`, `ocr`, `reader` et `output` n'acceptent qu'un module à la fois. Celui déjà en place reste, sauf si l'utilisateur choisit l'autre | facile |
| MOD-24 | Installer un module ne l'active dans aucun projet, ancien ou nouveau. On l'active par projet, dans ses préférences ou dans un modèle | coûteux |
| MOD-25 | Une `publication` est un dossier qui contient un seul fichier, le livre fini, avec son extension. Le core le prend sans savoir ce que c'est, lui donne son nom définitif et le pose à sa place (PRJ-6, PRJ-7) | coûteux |

**La chaîne** est une ligne droite, des textes jusqu'à l'epub vérifié :

```toml
[pipeline]
steps = ["import", "dehyphenate", "reader", "images", "epub", "epubcheck"]
```

Une étape peut aussi s'écrire `{ module = "dehyphenate", options = { … } }` pour régler deux passages du même module différemment.

Un module de contrôle, comme `epubcheck`, déclare `output = "none"` : il lit, signale, donne son verdict et ne change rien. Si la chaîne en contient plusieurs, le moins bon verdict l'emporte : `failed`, puis `not-checked`, puis `passed`.

**Les catégories** donnent à chaque module une place logique :

| Ordre | `stage` | Rôle | Reçoit → rend |
|---|---|---|---|
| 1 | `import` | lire les fichiers | `source` → `text` ou `pages` |
| 2 | `scan` | nettoyer les images de pages | `pages` → `pages` |
| 3 | `ocr` | lire le texte des images | `pages` → `text` |
| 4 | `page-cleanup` | retirer les numéros de page et les titres courants | `text` → `text` |
| 5 | `line-cleanup` | réparer les lignes, comme `dehyphenate` | `text` → `text` |
| 6 | `reader` | comprendre la structure | `text` → `book` |
| 7 | `correction` | corriger les mots | `book` → `book` |
| 8 | `typography` | guillemets, espaces | `book` → `book` |
| 9 | `media` | préparer les images | `book` → `book` |
| 10 | `output` | fabriquer | `book` → `publication` |
| 11 | `check` | vérifier | `publication` → `none` |

Un livre n'utilise que celles dont il a besoin. `page-cleanup` passe avant `line-cleanup`, parce qu'un mot coupé entre deux pages ne peut être recollé qu'une fois le numéro de page retiré.

**L'atelier** garde le résultat de chaque étape. Il est réutilisé si rien n'a changé (MOD-18). `--fresh` recommence tout. Sans projet, l'atelier est un dossier temporaire, effacé à la fin.

**Les modules externes fournis**, comme `epubcheck`, sont dans un dossier `modules/` livré à côté du programme. Ceux que tu ajoutes vont dans ton propre dossier. Le programme epubcheck n'est pas fourni : `librifix install epubcheck` le télécharge dans ton dossier de Librifix, où le module le cherche d'abord. Java reste à installer toi-même.

## 7. Signalements

| N° | Exigence | Changer |
|---|---|---|
| SIG-1 | Chaque signalement a un code fixe (`unreferenced-note`), une gravité, un message traduit et une origine si on la connaît | coûteux |
| SIG-2 | Tout ce qui est retiré, ignoré ou modifié est signalé : en info si c'est sûr, à vérifier sinon. Comprendre une convention n'est pas modifier : un `[1]` devenu un lien n'est pas signalé | jamais |
| SIG-3 | Un bloquant arrête la chaîne à la fin de l'étape, pour montrer tous les problèmes d'un coup et pas un seul à la fois | facile |
| SIG-4 | `accept` dans le projet fait passer ce qui est « à vérifier » en info : `accept = ["code"]` partout, `accept = [{ code = "code", file = "chapitre3.txt" }]` dans un seul fichier. Un bloquant ne peut pas être accepté en silence : il faut régler la cause | facile |
| SIG-5 | Le même code répété est regroupé à l'écran. `--verbose` montre tout | facile |
| SIG-6 | Un module fournit les phrases de ses signalements avec lui, au moins en anglais. S'il en manque une, le code est affiché avec ses valeurs | facile |
| SIG-7 | Trois gravités dans les échanges : `info`, `warning` (à vérifier) et `blocking` (bloquant) | coûteux |
| SIG-8 | Un doute peut porter les réponses possibles, et le sujet qu'il concerne : ce qui manque, la structure, les notes, le texte, ou le reste. Les sujets sont traités dans cet ordre, car une réponse peut faire disparaître des doutes des suivants. Ce sont des champs facultatifs (`topic` et `answers`) : un module qui ne les donne pas marche toujours, et ses doutes vont dans « le reste ». La première réponse est celle de la lecture provisoire, quand il y en a une. Le module fournit une phrase par réponse (`answer-…`), et une qui dit comment corriger soi-même (`fix-…`) | coûteux |
| SIG-9 | Ce qui manque est montré en premier, avant tout travail sur le livre : une image absente, un fichier illisible, un chapitre cité sans fichier. L'utilisateur corrige le problème, ou choisit de l'ignorer si une échappatoire existe, comme retirer du livre la ligne de l'image. Ce retrait est son choix : il est signalé en info, et ses fichiers ne changent pas | facile |
| SIG-10 | Une réponse est appliquée par le module qui a trouvé le doute, par-dessus les sources, qui restent intactes. Le module ne pose jamais la question lui-même : le core lui donne le doute avec la réponse choisie, et relance la lecture. Un doute réglé devient une information, avec la réponse : rien de ce que l'utilisateur a décidé n'est caché. Le core vérifie ensuite que la réponse a eu un effet, et signale celles qui n'en ont pas eu. Une réponse que le module ne sait pas encore appliquer est montrée comme telle, et refusée | coûteux |
| SIG-11 | Une question se retrouve par un identifiant (`id`) que le core calcule, le même pour tous les modules, et que l'utilisateur ne voit pas. Son numéro ne sert qu'à l'affichage. L'identifiant vient du code du doute, de son fichier et de ses valeurs écrites en texte. Les nombres, comme un comptage, et le numéro de ligne n'y entrent pas : ils changent avec le reste du livre. Des questions jumelles se distinguent à leur ligne et à ses voisines. Si une question n'est pas retrouvée avec certitude, elle est reposée : elle ne reçoit jamais la réponse d'une autre | coûteux |
| SIG-12 | Aucun texte ne disparaît en silence. À la fin de son travail, `reader` cherche chaque ligne des sources dans le livre, à l'endroit qui dit venir d'elle. Une ligne absente est remise telle quelle après la ligne d'avant, et c'est à vérifier. Si rien ne dit où la remettre, c'est bloquant. N'y sont pas cherchés : la table des matières, ce que l'utilisateur a retiré, et les lignes signalées comme ne servant qu'à répartir les notes. Une remise est un défaut de `reader` : dans les tests, elle est un échec. Un livre déjà bloqué n'est pas contrôlé | facile |

## 8. La commande

| N° | Exigence | Changer |
|---|---|---|
| CMD-1 | Aucune question posée, sauf par `review` (CMD-16) : la commande marche dans un script | coûteux |
| CMD-2 | Les résultats vont sur la sortie standard, les messages et les logs sur la sortie d'erreur | coûteux |
| CMD-3 | `--json` donne un message par ligne, avec les codes et les valeurs, pour la gui | coûteux |
| CMD-4 | Codes de sortie, détaillés dans le tableau plus bas : 0, 1, 2 et 3 | coûteux |
| CMD-5 | Français et anglais au départ. La langue du système est utilisée, `--ui-lang` la remplace. Les autres langues s'ajoutent par un fichier | facile |
| CMD-6 | Options communes : `--verbose` (`-v`), `--debug` (`-d`), `--quiet` (`-q`), `--json`, `--threads`. Une option sans effet n'est pas montrée dans l'aide : c'est le cas de `--threads` tant qu'aucun module ne s'en sert. Les options courtes se réunissent : `-vd` | facile |
| CMD-7 | Un message d'erreur dit ce qui s'est passé, où, et quoi faire | facile |
| CMD-8 | Dans un projet, les logs détaillés du dernier lancement sont gardés dans `work/librifix.log`, même sans `--debug` : un problème peut être compris après coup | facile |
| CMD-9 | `detect` montre la convention qui colle le mieux, et ce qui reste douteux. Il n'écrit rien, sauf avec `--save nom`, qui l'enregistre dans tes conventions | facile |
| CMD-10 | `inspect` déroule la chaîne jusqu'au premier `book` et montre ce qui est compris : parties, notes, images et signalements. Il n'écrit rien dans le projet | facile |
| CMD-11 | `run module projet` lance un seul module. S'il est dans la chaîne, les étapes d'avant sont reprises ou faites, et la sienne est refaite. Sinon, il part du dernier résultat qui convient à son entrée, et son propre résultat va dans `work/run-module/`, sans servir au prochain `build` | facile |
| CMD-12 | `modules` liste les modules internes, fournis et installés, avec leur version, leur catégorie, leur entrée, leur sortie et leurs réglages. `modules mon_livre` montre en plus les places possibles dans la chaîne du projet, et ce qui sort de l'ordre des catégories | facile |
| CMD-13 | `build` sans chaîne écrite utilise celle par défaut : `["import", "reader", "images", "epub", "epubcheck"]`. Elle est dans un fichier de configuration intégré à la commande, pas dans le code du core. `inspect` et `detect` utilisent la même | facile |
| CMD-14 | Quand un livre n'est pas vérifié parce qu'epubcheck manque, la fin de `build` donne la commande à taper : `librifix install epubcheck`. Elle installe le module s'il est absent, et télécharge la version officielle d'epubcheck prévue par Librifix, dont elle contrôle l'empreinte. Rien n'est téléchargé sans cette commande. Si c'est Java qui manque, Librifix dit comment l'installer et ne le fait pas lui-même | facile |
| CMD-15 | `add module mon_livre` active un module dans un projet : il le place (MOD-21) et l'écrit dans `librifix.toml`, sans toucher au reste du fichier | facile |
| CMD-16 | `review mon_livre` montre la structure comprise, comme un sommaire, puis pose les questions une par une, dans l'ordre des sujets (SIG-8). Des doutes semblables font une seule question, qu'on peut ouvrir pour répondre au cas par cas. Avant le choix, l'utilisateur voit la conséquence de chaque réponse, une question à l'avance (CMD-20). Après chaque réponse, le livre est relu et seules les questions encore utiles sont posées. L'utilisateur relit et corrige aussi le reste : titre, ordre, nature d'une partie, division qui la contient. Un projet n'est pas nécessaire pour répondre, mais il l'est pour retenir les réponses (PRJ-17) : `review` propose de l'enregistrer. C'est la seule commande qui pose des questions (CMD-1). La gui fera la même chose avec les mêmes choix | facile |
| CMD-17 | `librifix help` et `librifix help commande` répondent comme `--help`. Chaque commande a une description et un exemple, chaque option une explication, et l'aide donne les codes de sortie. Un test échoue s'il en manque une, dans l'une des langues | facile |
| CMD-18 | Un manuel d'utilisation, en français et en anglais, dans `docs/guide/` : commencer, préparer son livre, régler les doutes, toutes les commandes, que faire en cas de problème, puis une page par sujet (fichiers, texte, notes, table des matières, conventions, fonctionnement). `librifix help doubts` affiche une page, intégrée au programme : un seul texte pour les deux, sans internet. Il ne décrit que ce qui marche. Les tests fabriquent les livres qu'il montre, lancent ses commandes et comparent le résultat mot à mot. Ils échouent aussi si une commande ou une option n'y est pas, s'il en cite une qui n'existe pas, ou si les deux langues ne montrent pas la même chose. Un lot qui ajoute une commande l'ajoute au manuel | facile |
| CMD-19 | `inspect --issues` liste les doutes, numérotés et rangés par sujet, chacun avec ses réponses possibles et de quoi le corriger. Il ne pose aucune question : c'est la même matière que `review`, pour un script ou une lecture d'un coup. Des doutes semblables ont un seul numéro, sauf sur la structure, où chacun a ses propres conséquences. Ces numéros changent dès qu'un doute disparaît (SIG-11). Un doute sans réponse possible est simplement énoncé | facile |
| CMD-20 | Le core peut essayer une réponse sans la retenir, et comparer les deux livres : parties ajoutées, retirées, déplacées avec leurs notes, renommées ou changées d'ordre, textes modifiés, doutes qui disparaissent ou apparaissent. Une partie est reconnue à son texte d'abord, car son identifiant change avec sa place. `inspect --preview 4` le montre sous chaque réponse, et `--preview 2=a:chapitre 3` pour une réponse qui demande un texte. Seules les réponses de cette question sont essayées, et rien n'est gardé des essais. « Le livre ne change pas » n'est écrit que si ni les parties, ni leur texte, ni leurs notes ne changent | facile |
| CMD-21 | `inspect --answer 4=b` répond à une question de `--issues` et relit le livre. L'option se répète, et chaque réponse porte sur la liste obtenue avec les précédentes. `4.2=b` ne répond qu'au deuxième doute de la question, et `2=a:chapitre 3` donne le texte qu'une réponse demande. Un identifiant (SIG-11) peut remplacer le numéro, pour un programme. Rien n'est enregistré, et les sources ne changent pas | facile |
| CMD-22 | `librifix convention list` liste les conventions fournies et celles de l'utilisateur. `show nom` montre tous ses réglages : ce qu'elle définit, puis ce qu'elle reprend de chaque base. `check nom` dit si elle est bien écrite, sans livre et sans tenir compte des préférences. `new nom --base autre` crée un fichier court et commenté, avec seulement des exemples à activer : l'utilisateur profite ainsi des améliorations de sa base. Il est écrit dans son dossier de conventions, nulle part ailleurs, et n'écrase jamais rien. Un nom déjà pris, par lui ou par une convention fournie, est refusé, sans distinguer les majuscules. Une convention qu'il a écrite lui-même sous le nom d'une convention fournie la remplace, et `list` comme `check` le disent | facile |
| CMD-23 | `build` accepte les mêmes `--answer` que `inspect` (CMD-21) : tant que les réponses ne sont pas enregistrées, c'est le seul moyen de fabriquer un livre qui en a besoin. Un doute « à vérifier » n'empêche pas de fabriquer le livre, un signalement bloquant si | facile |

| Code | Sens |
|---|---|
| 0 | Terminé. Si un livre n'a pas été vérifié, c'est affiché |
| 1 | Échec : le livre n'a pas été créé. Un signalement bloquant en fait partie |
| 2 | Commande ou configuration mal écrite |
| 3 | Le livre est créé, mais il n'est pas conforme. Il est gardé, et annoncé comme tel |

Exemple de fin de `build` :

```
Livre créé : output/Alan Turing.epub (conforme, epubcheck 5.4.0)
12 chapitres, 74 notes, 9 images

À vérifier (2)
  chapitre3.txt:41   note 12 jamais appelée
  chapitre7.txt      image « carte.png » introuvable, la ligne est restée dans le texte
Info (18)            --verbose pour les voir
```

## 9. Le module epub

| N° | Exigence | Changer |
|---|---|---|
| EPB-1 | Un seul fichier pour toutes les liseuses : EPUB 3.3, avec `toc.ncx` et `guide` pour celles qui ne connaissent que l'EPUB 2. Pas de version EPUB 2 à part : elle demanderait un autre HTML | facile |
| EPB-2 | Zéro erreur et zéro avertissement epubcheck pour tous les livres de test | jamais |
| EPB-3 | Les notes d'un chapitre sont dans un fichier séparé du sien, avec des liens aller et retour, et `epub:type` pour l'affichage en bulle | facile |
| EPB-4 | Une note appelée plusieurs fois est écrite une fois, avec un lien de retour par appel : `12. Texte ↩a ↩b`. Avec `repeated-notes = "copies"`, elle est recopiée pour chaque appel, et chaque copie revient à son appel. À comparer sur de vraies liseuses à l'étape 2 | facile |
| EPB-5 | Une page de garde et un sommaire sont créés s'ils manquent | facile |
| EPB-6 | La quatrième de couverture suit la couverture. C'est le résumé du livre : après les notes, personne ne la verrait | facile |
| EPB-7 | L'identifiant du livre reste le même à chaque fabrication : écrit par `new` dans le projet, sinon calculé à partir du titre, de l'auteur et de la langue | coûteux |
| EPB-8 | Deux fabrications identiques donnent le même fichier, à la date de modification près | facile |
| EPB-9 | Aucune trace du travail dans l'epub : ni identifiant provisoire, ni attribut `data-…`, ni commentaire ou fichier propre à Librifix | jamais |
| EPB-10 | Un `id` n'existe que si un lien s'en sert, avec un nom lisible : `note-12`, `ref-12`, `ref-12-2` pour le deuxième appel, `note-12-2` pour une deuxième copie | facile |
| EPB-11 | Les fichiers ont des noms clairs, `chapter-01.xhtml`, ou `part-01-chapter-01.xhtml` si la numérotation repart à chaque partie. Les images gardent le leur autant que possible : espaces et signes spéciaux deviennent `_`, et deux noms qui ne diffèrent que par les majuscules sont distingués par un numéro. Les dossiers sont ceux de la v1 et de Sigil : `OEBPS/Text`, `Images`, `Styles`, `Fonts` | facile |
| EPB-12 | Le HTML est indenté, un élément de bloc par ligne, avec des balises qui disent le sens (`section`, `h1`, `figure`, `aside`). Pas de `div` inutile ni d'attribut `style` | facile |
| EPB-13 | L'indentation n'ajoute et ne retire aucun espace visible : le texte d'un paragraphe et ses balises en ligne restent sur une seule ligne, jamais recoupée | jamais |
| EPB-14 | Le CSS est rangé par rubriques, commenté, avec des noms de classes lisibles. Une règle générale par balise, et une classe seulement pour ce qui y échappe. Les règles communes sont réunies. Chaque classe du HTML y figure, et chaque classe du CSS sert | facile |
| EPB-15 | Une page `.xhtml` que l'utilisateur choisit de conserver (FMT-4) garde sa mise en forme. Elle est à lui : EPB-12 et EPB-30 ne s'y appliquent pas. Les autres sont adaptées (FMT-3) | facile |
| EPB-16 | Le nom de la série et le numéro du tome sont écrits dans les métadonnées, sous la forme prévue par EPUB 3 (`belongs-to-collection`) | facile |
| EPB-17 | `default-alt` décide de la description des images qui n'en ont pas : `"caption"` (le sous-titre, par défaut), `"none"`, ou un texte fixe. Ce n'est pas une vraie description : l'epub ne déclare donc pas que ses images sont décrites, et un seul signalement groupé donne leur liste | facile |
| EPB-18 | Toutes les sortes de blocs et de textes de la section 5 ont leur mise en forme | facile |
| EPB-19 | `note-numbering` choisit le numéro affiché des notes : `"chapter"`, elles repartent à 1 à chaque chapitre (par défaut), ou `"source"`, le numéro écrit par l'auteur, sans modification | facile |
| EPB-20 | Les feuilles de style et les polices de l'utilisateur sont acceptées (`.css`, `.ttf`, `.otf`, `.woff`, `.woff2`). Sa feuille s'ajoute à celle de Librifix et passe après elle, donc l'emporte. Une police qu'aucune feuille ne cite est signalée | facile |
| EPB-21 | Les mots que le module ajoute (« Table des matières », « Couverture », « Notes »…) sont dans la langue du livre, pas dans celle des messages. Ils sont dans un fichier par langue, au moins pour les 20 langues de la v1. S'il manque une langue, l'anglais est utilisé et c'est à vérifier | facile |
| EPB-22 | Ordre de lecture : couverture, quatrième de couverture, page de garde, table des matières, parties dans l'ordre du livre, pages de notes dans le même ordre | facile |
| EPB-23 | `image-layout` place les images. `"alternate"`, par défaut, fait comme la v1 : elles flottent sur 45 % de la largeur, la première à droite, la suivante à gauche, en recommençant à chaque chapitre. La légende est dessous. `"center"` les met au centre, sur toute la largeur utile. Le choix par défaut est à revoir après comparaison avec la v1 | facile |
| EPB-24 | Dans la table des matières, une partie sans titre porte le nom de sa sorte, dans la langue du livre : « Dédicace ». Un titre y perd ses appels de note et ses styles | facile |
| EPB-25 | `nav.xhtml` et `toc.ncx` donnent les mêmes entrées, dans l'ordre des pages : couverture, quatrième de couverture, divisions, chapitres, intertitres jusqu'à `toc-depth`, puis une seule ligne « Notes » vers la première page de notes. La page de garde et la table n'y sont pas : elles restent dans les repères de la liseuse. Par défaut, les intertitres n'y sont pas, comme en v1 | facile |
| EPB-26 | Le livre reste lisible sur une liseuse EPUB 2 : la feuille de style donne leur forme aux balises qu'elle ne connaît pas (`section`, `figure`, `aside`), et rien d'important ne dépend d'une nouveauté d'EPUB 3 | facile |
| EPB-27 | Le module décide tout avant d'écrire : fichiers, noms, ordre, numéros des notes, cible de chaque lien. Avant de rendre l'epub, il vérifie que chaque lien mène quelque part, que chaque fichier est déclaré et que tout le texte du livre y est. Un défaut est bloquant | coûteux |
| EPB-28 | `epub` copie les images telles qu'il les reçoit : les réduire et les convertir est le travail du module `images`, qui passe avant. Un format que l'EPUB 2 ne connaît pas (autre que JPEG, PNG et GIF) est signalé | coûteux |
| EPB-29 | L'espace qui précède un appel de note devient insécable : un appel ne se retrouve jamais seul au début d'une ligne. Seul l'epub change, pas le texte lu | facile |
| EPB-30 | Le XHTML fabriqué est minimal : chaque balise, classe ou attribut sert à la structure, à une liseuse, à l'accessibilité ou à la feuille de style, sinon il n'y est pas. Une personne doit pouvoir le lire, le comprendre et le modifier facilement. Aucun CSS n'est dans le HTML, ni attribut `style` ni balise `<style>` : toute l'apparence est dans une feuille de style | jamais |

L'epub doit pouvoir être ouvert dans un éditeur comme Sigil et repris à la main, comme s'il avait été écrit par quelqu'un de soigneux.

Si le programme epubcheck ou Java manque, le module `epubcheck` répond `not-checked` : le livre est créé, le code de sortie est 0, et « non vérifié » est affiché clairement, avec la solution (CMD-14) :

```
Livre créé : Alan Turing.epub (NON VÉRIFIÉ, il manque epubcheck)
Pour l'installer : librifix install epubcheck
```

## 10. Qualité

| N° | Exigence | Changer |
|---|---|---|
| QUA-1 | Un roman de 500 000 caractères sans image se fabrique en moins de 2 secondes sur un ordinateur courant, sans compter epubcheck. Objectif à mesurer à l'étape 2 | facile |
| QUA-2 | Une erreur dans un livre ne fait jamais planter le programme | jamais |
| QUA-3 | Un seul fichier suffit pour le core et ses modules internes : conventions, styles et traductions sont dedans. Les modules externes fournis sont à côté, et facultatifs | facile |
| QUA-4 | Même résultat sous Linux, Windows et macOS | facile |
| QUA-5 | Rien n'est envoyé sur le réseau. Seul `librifix install` s'y connecte, pour télécharger (CMD-14) | jamais |
| QUA-6 | Commentaires et logs suivent les règles de `CLAUDE.md`. Un élément public sans description fait échouer les contrôles | facile |
| QUA-7 | `--debug` montre chaque décision et sa raison : rôle de chaque fichier, structure choisie, titres, notes, images, réglages. Chaque log d'un module porte son nom. Un lot qui ajoute une décision ajoute son log, et un test le vérifie. Un log ne contredit jamais ce qui a été fait | facile |

## 11. Ce que chaque étape doit prouver

Chaque exigence est rattachée à une étape et une seule : celle où elle est écrite et testée. Elle reste vraie ensuite.

### Étape 1, langage commun et lecture

Les lots sont dans `ETAPES.md`.

- Le même chapitre écrit avec `[1]`, `{1}` et `(1)` donne le même livre, hors `origin`.
- `(1954)` reste du texte, et la note 150 est liée.
- Une note appelée trois fois donne trois appels vers la même note, avec `any` comme avec `sequential`.
- Avec `sequential`, « 5 m² » avant l'appel de la note 1 reste du texte, même si la note 2 existe.
- Une faute de frappe dans une convention donne une erreur avec sa ligne.
- Un fichier Windows-1252 garde ses accents, un fichier illisible bloque.
- Aucun mot perdu : pour chaque partie, puis pour ses notes, les mots du livre sont ceux des sources, dans le même ordre et répétitions comprises, sauf ceux qu'un signalement explique et les signes de la convention.
- Un livre ou un texte brut qui contient un champ inconnu le garde après lecture et réécriture.
- Un paragraphe ajouté au début d'un chapitre ne change l'identifiant d'aucun bloc au texte unique (LIV-7).

Exigences : PRJ-2, CFG-1 à 4, CFG-6, CFG-8 à 11, CNV-1 à 3, CNV-5, MOT-1 à 8, FIC-1 à 3, FIC-5 à 20, TXT-1 à 15, NOT-1 à 8, NOT-10 à 14, IMG-1 à 3, IMG-5, LIV-1 à 7, LIV-9 à 11, LIV-13 à 23, BRU-1 à 3, BRU-5 à 7, MOD-15, SIG-1 à 3, SIG-5 à 12, CMD-1 à 7, CMD-10, CMD-17 à 22, QUA-2, QUA-4 à 7.

Le trait `Module`, la fiche et une chaîne simple sont écrits ici : la fiche est nécessaire pour CFG-3. Les images sont seulement reconnues (CMD-10) : leur conversion reste à l'étape 4.

Le code de sortie 3 (CMD-4) ne sert qu'à partir de l'étape 3, avec les verdicts.

### Étape 2, un premier epub

Les lots sont dans `ETAPES.md`. Tout est interne : un projet peut être lu, mais pas encore créé, et il n'y a ni atelier gardé ni module externe. `epubcheck` peut manquer dans la chaîne (l'exception de MOD-3 est écrite ici), donc `build` annonce « non vérifié ». Ce sont les tests qui le lancent, avec la version officielle téléchargée par GitHub Actions. En local, une variable donne son chemin ; sans elle, le test dit qu'il n'a rien vérifié.

- Tous les livres de `tests/livres/` qui ne sont pas bloqués passent epubcheck sans erreur ni avertissement.
- Une note appelée deux fois a deux liens de retour, chacun vers le bon appel, et passe epubcheck avec les deux valeurs de `repeated-notes`.
- Le texte extrait de l'epub est identique, espaces compris, à celui de `book.json`, une fois mis de côté ce que le module ajoute (page de garde, sommaire, numéros de note, liens de retour, copies de notes). Aucun identifiant de travail ne s'y trouve.
- Un fichier déjà présent n'est pas remplacé sans `--force`, et une coupure ne laisse pas de livre à moitié écrit.
- Sans titre ou sans langue, rien n'est lancé, et le message dit quoi écrire.
- Les métadonnées d'un projet, des préférences et de la commande se complètent dans l'ordre de MET-4.
- Un dossier sans projet, fabriqué une première fois avec son titre et sa langue, se refabrique sans les redonner, et rien n'a été écrit dedans.
- Le livre d'exemple de la v1.3 est comparé à l'œil avec l'epub qu'en faisait la v1.3.

Exigences : PRJ-3, PRJ-6, PRJ-7, FIC-21, FIC-22, LIV-12, MET-1 à 10, MOD-25, EPB-1 à 14, EPB-16, EPB-17, EPB-19, EPB-21 à 30, CMD-13, CMD-23, QUA-1, QUA-3, IMG-6 à 11.

### Étape 3, projets et modules externes

Cinq lots : projets et modèles, atelier, `review` et ses réponses enregistrées, modules externes, module `epubcheck` et verdicts.

- Un module Python de quelques lignes s'ajoute à la chaîne sans recompiler Librifix.
- Un module externe qui plante, se tait ou écrit n'importe quoi donne un message clair, et l'étape précédente reste valable.
- Une chaîne impossible est refusée avant de commencer.
- `add` met un module à sa place logique, et ne change rien à un ordre choisi à la main.
- Une réponse donnée dans `review` est appliquée, les sources n'ont pas changé, et la question ne revient pas au lancement suivant.
- Changer le style ne relance pas la lecture.
- Deux tomes créés avec le même modèle ont les mêmes réglages, mais ni le même titre ni le même identifiant.
- Changer sa convention ne change pas un projet déjà fabriqué.
- Un livre abîmé exprès est annoncé non conforme, avec le code 3. Sans Java, il est annoncé non vérifié.

Exigences : PRJ-1, PRJ-4, PRJ-5, PRJ-8, PRJ-10 à 17, CFG-5, CFG-7, CNV-4, MOD-1 à 14, MOD-16 à 24, SIG-4, CMD-8, CMD-11, CMD-12, CMD-14 à 16.

### Étape 4, un vrai livre

Les feuilles de style et les polices de l'utilisateur, que `import` et `reader` doivent transmettre jusqu'au livre. Des styles au choix, l'accessibilité complète, et la lecture des `.md`, `.html` et `.xhtml`, mélangés ou non à des `.txt`. La mise en forme de toutes les sortes de blocs (EPB-18) vient avant ces formats, qui apportent des listes, des citations et des tableaux. À préciser avant de commencer.

Exigences : PRJ-9, FIC-4, FMT-1 à 5, IMG-4, EPB-15, EPB-18, EPB-20.

### Étape 5, vieux txt

`detect`, lignes recollées, mots coupés, numéros de page et titres courants retirés, notes en bas de page, numérotation des notes qui repart à chaque page. S'y ajoutent les notes écrites autrement que leur appel (`[1]` dans le texte, `1.` ou `1)` à la fin), que `detect` proposera, celles marquées `*` ou `a`, et celles placées au milieu du texte. Les mots coupés, les numéros de page et les titres courants se corrigent sur le texte brut, avant `reader`. À préciser à partir de tes vrais fichiers.

Exigences : BRU-4, NOT-9, CMD-9.

### Avant la gui

Exigence : LIV-8, les corrections à la main (section 12).

## 12. Volontairement laissé ouvert

Ces points ne bloquent pas les premières étapes, et rien de ce qui précède ne les empêche :

- **`build` quand des questions sont sans réponse** : fabriquer un livre provisoire en le disant, ou refuser, au moins pour ce qui manque (SIG-9). À décider avec `review`, à l'étape 3.
- **Le rapport entre une réponse enregistrée et `accept`** (SIG-4). À décider avec PRJ-17.
- **Corrections à la main** : où les garder et à quel moment de la chaîne les rejouer. LIV-2 et LIV-7 préparent le terrain, LIV-8 fixe la règle à suivre et sera écrite en même temps. À décider avant la gui.
- **Le format détaillé de `pages`**, et la forme exacte de la position et de la fiabilité dans `text` : à décider avant l'OCR, avec de vraies pages.
- **Plusieurs sources pour un livre**, par exemple des pages numérisées et une préface tapée.
- **Installer et mettre à jour des modules** écrits par d'autres.
- **Comment une convention décrit les listes, les vers, les tableaux, les liens et les exposants**, avec le moins de signes possible. Le format les prévoit déjà. À décider avec de vrais textes.
- **Se servir de la langue du livre pour les noms de fichiers ambigus**, comme « prologo » : un prologue en italien, une préface en espagnol. Les noms seraient rangés par langue, celle du livre d'abord, les autres ensuite. À décider avec l'étape « un vrai livre ».
- **Le détail des formats d'après la 2.0** : `.docx`, `.odt`, `.epub` et `.pdf` (FMT-6).
- **Le chemin des feuilles de style et des polices** (EPB-20) : `import` les laisse aujourd'hui de côté, et le dossier d'un livre n'a pas de place pour elles. À décider avant l'étape 4.
- **Les images SVG.** La v1 les acceptait, mais nos images sont en JPEG, PNG ou GIF, à cause des anciennes liseuses. À décider avec le module `images`.
- **Théâtre, formules.** Ils s'ajouteront au format du livre quand un vrai livre en aura besoin.
