# Conventions et configuration

## Ce qu'est une convention

Une convention dit à Librifix comment lire tes sources : quels fichiers sont des chapitres, à quoi ressemble une note, un titre, une image. En v1, elle était écrite dans le code. Ici, c'est **un fichier que tu peux lire, copier et changer**. Il s'adresse au module `reader`, le seul à savoir ce qu'il veut dire : le core se contente de le lui transmettre.

Il y a trois façons de s'en servir, de la plus simple à la plus précise :

1. **Ne rien faire.** La convention `librifix`, par défaut, s'applique.
2. **Laisser deviner.** `librifix detect mon_dossier` essaie les conventions connues, dit laquelle colle le mieux et ce qui reste douteux, et l'enregistre si tu ajoutes `--save ma-convention`.
3. **Décrire la tienne.** Tu pars d'une convention existante et tu n'écris que ce qui change.

Pour la troisième, une commande prépare le fichier :

```
librifix convention list                                   celles qui existent
librifix convention new ma-convention --base librifix      en crée une, courte et commentée
librifix convention show ma-convention                     ses réglages, et d'où vient chacun
librifix convention check ma-convention                    est-elle bien écrite ?
librifix inspect mon_livre --set reader.convention=ma-convention
```

Ce que ta convention définit l'emporte. Tout le reste vient de sa `base`, puis de la base de celle-ci. Une seule exception : les noms de fichiers et les titres de notes **s'ajoutent** à ceux de la base.

La troisième seule ne suffirait pas : décrire un livre avant de commencer, c'est encore du travail. C'est pourquoi la détection passe avant.

## À quoi ça ressemble

La convention par défaut est dans [`conventions/librifix.toml`](../conventions/librifix.toml). Les noms de fichiers sont à part, dans [`conventions/file-names.toml`](../conventions/file-names.toml). L'essentiel :

```toml
name = "librifix"
version = 1
base = "file-names"            # les noms de fichiers reconnus

[text]
escape = '\'                   # \[3] reste [3]. Vide : désactivé
html = false                   # true : comprendre aussi <br>, <sup> et <sub>
html-codes = true              # &amp; devient &, &#233; devient é

[structure]
title = "first-line"
title-separator = [":", "—", "–", " - ", ". "]   # Chapitre 1 : Enfance
untitled = ["copyright", "dedication", "epigraph", "colophon"]   # leur première ligne est du texte
paragraph = "line"             # une ligne = un paragraphe
chapter = ["# {text}"]         # un chapitre, dans un fichier comme partie1.txt
subheading = ["## {text}"]     # niveau 2
subheading-3 = ["### {text}"]  # niveau 3, et ainsi de suite jusqu'à subheading-6
guess-subheading = true        # reconnaître aussi les titres sans signe, à leur retrait
separator = ["* * *", "***", "⁂"]   # une coupure entre deux scènes

[notes]
reference = ["[{n}]"]
reference-order = "any"        # la note existe : ça suffit
start = ["[{n}] {text}", "[{n}]{text}", "[{n}]"]
placement = "auto"             # un fichier de notes, ou la fin du texte
divider = ["-", "_", "=", "*", "–", "—"]   # répété, un trait au-dessus des notes

[images]
line = ["{file}: {caption}", "{file}:{caption}", "{file}"]

[style]
italic = ["*{text}*", "<em>{text}</em>", "<i>{text}</i>"]
bold = ["**{text}**", "<strong>{text}</strong>", "<b>{text}</b>"]
```

La même, avec des accolades pour les notes. `base` reprend tout le reste. Deux conventions de ce genre sont fournies : `braces`, pour `{1}`, et `parentheses`, pour les livres faits avec Librifix 1.2.7 et avant, `(1)` dans le texte et `1)` dans les notes.

```toml
name = "braces"
base = "librifix"

[notes]
reference = ["{{n}}"]
start = ["{{n}} {text}"]
```

Un vieux livre en un seul fichier, repris du papier. Cet exemple montre le but : découper un fichier grâce aux titres et lire les notes en bas de page ne sont pas encore possibles, et Librifix le dit si on les demande.

```toml
name = "old-txt"
base = "librifix"

[structure]
title = ["CHAPITRE {n}", "CHAPITRE {roman}"]
paragraph = "blank-line"       # les lignes coupées sont recollées

[notes]
reference = ["({n})", "{superscript}"]
reference-order = "sequential"  # les premiers appels doivent se suivre
start = ["({n}) {text}", "{n}) {text}"]
placement = "page-bottom"
```

### Les noms de fichiers

Ils sont reconnus dans 26 langues, quelle que soit celle du livre : français, anglais, espagnol, portugais, italien, catalan, roumain, corse, latin, allemand, néerlandais, suédois, danois, norvégien, islandais, finnois, hongrois, polonais, tchèque, croate, russe, ukrainien, grec, turc, irlandais et espéranto.

Les tiens **s'ajoutent** à ceux-là. Dans ta convention :

```toml
[files]
chapter = ["épisode {n}"]
```

`chapitre 1.txt` et `épisode 2.txt` sont alors deux chapitres. Dans un projet, la rubrique s'écrit `[options.reader.files]`. Pour repartir de zéro, vide la liste dans une convention (`chapter = []`), et donne tes noms dans une autre qui la reprend.

Un nom ne peut désigner qu'une sorte de partie : sinon, Librifix refuse et dit laquelle des deux.

### Un livre en plusieurs parties

Le plus simple est un dossier par partie :

```
page de garde.txt
introduction.txt
partie1/
    partie1.txt              titre et introduction de la partie, facultatif
    chapitre1.txt
    notes chapitre 1.txt
    carte.png
    chapitre2.txt
partie2/
    chapitre1.txt            la numérotation peut repartir à 1, ou continuer
épilogue.txt
```

Rien ne t'y oblige : tu peux tout laisser au même endroit et indiquer les parties dans la table des matières.

- **Le nom du dossier** est un nom de division, avec ou sans numéro : `partie1`, `Section II`, `tome 3`, `première partie`. Un autre nom, comme `textes`, ne sert qu'à ranger.
- **Le titre de la partie** est la première ligne de `partie1.txt`. Sans ce fichier, c'est le nom du dossier : « Partie 1 ».
- **Les notes et les images** sont cherchées d'abord près de leur texte. Chaque partie peut avoir sa `carte.png`.
- **Une partie peut en contenir d'autres** : `livre1/partie1/chapitre1.txt`.

Tu peux aussi garder **toute la partie dans un seul fichier**, `partie1.txt`. Librifix le coupe en chapitres :

```
Les débuts                      titre de la partie

Quelques mots d'introduction.   facultatif

Chapitre 1 : Enfance            un chapitre commence
Il naît à Londres[1]...

NOTES
[1] Le 23 juin 1912.

Chapitre 2
La guerre                       son titre peut être juste dessous

# La paix                       un chapitre sans numéro
```

Un nom de chapitre est seul sur sa ligne. `#` sert pour un titre sans numéro. Si une ligne « Chapitre 2 » n'est qu'une phrase de ton texte, mets un `\` devant.

Si tu as aussi une table des matières, les deux se complètent : **le dossier dit ce que contient la partie, la table donne son titre et l'ordre**. « Partie I : Les débuts » dans la table devient le titre du dossier `partie1`. S'ils se contredisent, sur la place d'un chapitre ou sur l'ordre, Librifix te montre une lecture provisoire et te demande de vérifier. Corrige alors la table, déplace le fichier, ou donne la liste `order`.

### Les notes

Deux façons de les écrire, au choix. Dans leur fichier, `notes chapitre 1.txt`, ou à la fin du chapitre :

```
Il naît à Londres[1] en juin, et grandit chez des amis[2].

NOTES

[1] Le 23 juin 1912.
[2] À Hastings.
```

Un trait (`---`, `* * *`) peut remplacer le titre ou s'y ajouter. Sans rien au-dessus, les notes sont lues si elles sont toutes appelées dans le texte, et Librifix te demande de vérifier. Une liste numérotée ordinaire reste donc du texte.

Un titre comme « Bibliographie » ou `## Sources` après les notes les arrête.

Tu peux aussi réunir **les notes de plusieurs chapitres** : dans `notes partie 1.txt`, dans un seul `notes.txt` pour tout le livre, ou à la fin de `partie1.txt`. Chaque note va dans le chapitre qui l'appelle.

Si les numéros repartent à 1 à chaque chapitre, dis à qui elles sont :

```
Chapitre 1
[1] Le 23 juin 1912.
[2] À Hastings.

Chapitre 2
[1] Au nord de Londres.
```

« Chapitre 1 » ne sert qu'à répartir les notes, et n'est pas dans le livre. « Chapitre 1 : Souvenirs de Londres » dit autre chose que le titre du chapitre : cette ligne devient le titre de ses notes.

Sans ces titres, Librifix ne répartit les notes que si tout correspond, et te demande de vérifier. Au moindre doute, il s'arrête : un lien vers la mauvaise note ne se verrait pas.

### Les intertitres

Deux façons de les écrire, au choix : avec des `#`, ou simplement en décalant la ligne.

```
    Les années d'école

Il entre à Sherborne en 1926.

        Les mathématiques

Ses professeurs s'inquiètent.
```

Ici, « Les années d'école » est un titre de niveau 2, et « Les mathématiques » de niveau 3. Le nombre d'espaces ou de tabulations est libre : Librifix regarde le livre entier et suit ton habitude. Il suffit de garder le même retrait pour le même niveau.

Si tes paragraphes commencent par un alinéa, il le voit aussi, et ne les prend pas pour des titres. Donne alors aux titres un autre retrait.

### La table des matières

Si tu en as une, mets-la dans `table des matières.txt`, `sommaire.txt` ou `index.txt`. Librifix s'en sert pour trouver les titres, sans que tu aies rien à marquer dans le texte :

```
Table des matières

Préface ........................ 3
Chapitre 1 : Enfance ........... 5
    Les années d'école ......... 7
        Les mathématiques ...... 9
Chapitre 2 ..................... 15
```

Elle donne aussi l'ordre du livre et ses **divisions** : il suffit de mettre les chapitres en retrait sous leur titre.

```
Préface
Première partie : Les débuts
    Enfance
    La guerre
Deuxième partie
    La paix
Épilogue
```

Avec un nom courant, le retrait n'est même pas nécessaire : partie, section, livre, tome, volume, acte ou division, avec un numéro (« Partie 2 », « Section II ») ou en lettres (« Deuxième partie »), dans les 26 langues. Tu peux ajouter les tiens avec `division`, sous `[files]`.

Un autre nom sans retrait, comme « Les débuts », reste un doute : Librifix le signale et ne décide pas à ta place.

Les retraits donnent les niveaux, et les numéros de page sont ignorés. Un titre écrit un peu autrement dans le texte est reconnu si seuls changent les majuscules, les accents ou la ponctuation. Sinon, il est listé à vérifier.

### Les mots-clés

Les mots-clés sont en anglais, comme les commandes, pour que chacun puisse écrire et partager sa convention :

| Mot-clé | Sens |
|---|---|
| `files` et ses parties | les noms de fichiers : `preface` (préface), `foreword` (avant-propos), `chapter` (chapitre), `afterword` (postface), `appendix` (annexe), `acknowledgments` (remerciements), `back-cover` (quatrième de couverture)... |
| `cover` | l'image de couverture |
| `table-of-contents` | la table des matières : `sommaire`, `index`... Ce n'est pas une partie du livre |
| `chapter` | sous `[structure]` : le signe d'un titre de chapitre, dans une partie en un seul fichier |
| `title`, `subheading`, `paragraph`, `separator` | titre, intertitre, paragraphe, coupure entre deux scènes |
| `title-separator` | les signes entre « Chapitre 1 » et son titre |
| `untitled` | les sortes de parties sans titre, comme `dedication` |
| `guess-subheading` | reconnaître aussi les intertitres écrits sans signe |
| `escape` | le signe qui annule un appel, un style ou un code |
| `html`, `html-codes` | les balises HTML, les codes comme `&amp;` |
| `reference`, `start` | l'appel dans le texte, le début de la note |
| `reference-order` | `any` : un appel est accepté dès que la note existe. `sequential` : le premier appel de chaque note doit aussi suivre la numérotation |
| `division` | les noms de divisions : « Partie II », « Section 3 » |
| `placement` | où sont les notes : `auto` (trouvées seules), `file` (à part), `end` (fin du fichier), `page-bottom` (bas de page) |
| `heading`, `divider` | sous `[notes]` : les titres et les traits qui annoncent des notes à la fin d'un texte |
| `first-line`, `line`, `blank-line` | première ligne, chaque ligne, séparé par une ligne vide |
| `italic`, `bold`, `superscript`, `subscript` | italique, gras, exposant, indice |

## Les motifs

Un motif s'écrit comme un exemple, avec des cases à remplir. Tout ce qui est hors des cases est pris au pied de la lettre. Seul un espace accepte aussi plusieurs blancs, qu'on ne distingue pas à l'œil.

| Case | Reconnaît |
|---|---|
| `{n}` | un nombre : 1, 74, 150 |
| `{roman}` | un nombre romain : IV |
| `{superscript}` | un petit chiffre : ² |
| `{text}`, `{caption}` | du texte |
| `{file}` | le nom d'un fichier du livre |

Un mot inconnu entre accolades, comme `{nun}`, est une erreur. On peut donner plusieurs motifs pour la même chose. Pour les noms de fichiers, majuscules, accents, espaces, tirets, points, apostrophes et zéros sont ignorés.

Trois règles s'appliquent toujours, quelle que soit la convention :
- **Un appel ne devient un lien que si la note existe.** `(1954)` reste donc une année. Pour des signes courants dans un texte, comme `(2)` ou `²`, ça ne suffit pas : « 5 m² » deviendrait un appel à la note 2. `reference-order = "sequential"` demande en plus que le premier appel de chaque note suive la numérotation, et laisse le texte tel quel sinon.
- **Une note peut être appelée autant de fois qu'on veut.** Tu ne l'écris qu'une fois. Avec `sequential`, les appels répétés sont liés et listés à vérifier. Si l'un d'eux n'en est pas un, un `\` devant l'annule.
- **Une ligne n'est une image que si le fichier existe.** « Ouvrez logo.png » reste une phrase.

Ces trois exemples et un chapitre de 101 notes serviront de tests (`ETAPES.md`). Si un cas n'entre pas dans ces motifs, il faut un module, pas une convention plus compliquée : un fichier de configuration ne doit pas devenir un langage de programmation.

## Les fichiers de configuration

La configuration est en **TOML** : lisible, avec des commentaires, et standard en Rust. Chaque niveau complète le précédent et l'emporte sur lui :

| Niveau | Où | Contient |
|---|---|---|
| 1. Défaut | dans le programme | convention `librifix`, chaîne et réglages de base. Elle reste à ce niveau même quand ta convention la reprend avec `base`, donc tes préférences passent devant |
| 2. Tes préférences | `~/.config/librifix/config.toml` | langue des messages, modules par défaut, nombre de threads, et sous `[book]` ce qui revient à chaque livre : auteur, langue, éditeur, droits |
| 3. Tes conventions | `~/.config/librifix/conventions/` | un fichier par convention, facile à partager |
| 4. Le livre | `librifix.toml` du projet | métadonnées, convention choisie, chaîne, exceptions |
| 5. La commande | `librifix build --set epub.style=classic` | un choix pour cette fois |

Sous Windows et macOS, ces dossiers suivent l'usage du système. La variable `LIBRIFIX_CONFIG_DIR` permet d'en choisir un autre.

**Un projet garde sa propre copie de la convention**, dans son dossier `conventions/`. Tu peux donc améliorer la tienne sans changer un livre déjà fini. Librifix te dit quand la copie n'est plus à jour, et `librifix update mon_livre` la remplace.

Le risque de plusieurs niveaux, c'est de ne plus savoir d'où vient un réglage. `librifix config` affiche donc chaque valeur avec le fichier qui l'a fixée. Une faute de frappe dans un nom de réglage est une erreur claire, jamais ignorée.

## Le fichier d'un livre

```toml
[book]
title = "Alan Turing"
authors = ["Jean Dupont"]
language = "fr"

[book.series]
name = "Vies de savants"
volume = 2

[options.reader]
convention = "old-txt"

[options.reader.notes]          # une exception, pour ce livre seulement
placement = "end"

[pipeline]
steps = ["import", "dehyphenate", "reader", "images", "epub", "epubcheck"]

[options.epub]
style = "classic"
```

Tout ce qui s'adresse à un module est sous `[options.nom-du-module]`. Le core sait ainsi à qui le remettre sans avoir à le comprendre.

L'ordre des étapes compte. `import` lit les fichiers, `reader` applique la convention. `dehyphenate` passe entre les deux, parce qu'il a besoin de voir où chaque ligne finit : une fois les paragraphes recollés par `reader`, un mot coupé ne se distingue plus d'un vrai trait d'union. Tu n'as pas à le retenir : `librifix add dehyphenate mon_livre` place le module au bon endroit. Tu peux ensuite changer l'ordre dans ce fichier.

## Les images

Une image s'écrit seule sur sa ligne, avec son sous-titre si elle en a un :

```
turing.jpg: Alan Turing en 1936
```

Rien d'autre n'est à écrire dans le texte. Un epub demande aussi une description, lue à voix haute à ceux qui ne voient pas l'image. Par défaut, Librifix reprend le sous-titre. Tu peux changer ce choix pour tout le livre, et décrire vraiment les images importantes :

```toml
[options.epub]
default-alt = "caption"         # ou "none", ou un texte fixe

[options.reader.alt]
"turing.jpg" = "Portrait d'un jeune homme en veste, de face"
```

Un sous-titre dit de quoi il s'agit, rarement ce qu'on voit. Librifix ne déclare donc pas ces images comme décrites.

## Un modèle pour une série

Quand plusieurs tomes partagent les mêmes réglages :

```
librifix template save tome-1 --name vies-de-savants
librifix new tome-2 --template vies-de-savants
```

Le modèle garde ce qui est commun à la série, comme l'auteur, la convention et le style. Il laisse de côté ce qui est propre à un tome, comme le titre, le numéro et l'ISBN. La liste exacte est dans le cahier des charges (PRJ-11 et PRJ-12).

`new` **recopie** le modèle. Si tu le changes ensuite, les tomes déjà créés ne bougent pas : un livre terminé ne doit pas changer d'aspect dans ton dos.
