# Les conventions

Une convention décrit ta façon d'écrire : à quoi ressemble une note, un titre, un nom de fichier. C'est un petit fichier, que tu peux garder pour tous tes livres.

## Le principe

Une convention ne contient que ce qui change. Le reste vient de sa **base** :

- ce que tu définis l'emporte ;
- ce que tu ne définis pas vient de la base, puis de la base de celle-ci ;
- les noms de fichiers et les titres de notes sont à part : les tiens **s'ajoutent** à ceux de la base.

## En créer une

```console
$ librifix convention new feuilleton
Convention créée : ~/.config/librifix/conventions/feuilleton.toml

Ouvre ce fichier et écris ce qui change. Ensuite :
  librifix convention check feuilleton
  librifix inspect mon_livre --set reader.convention=feuilleton
```

Le fichier contient des exemples en commentaire. Ici, on veut des chapitres nommés « épisode », des notes `<1>`, et un signe pour les exposants :

```toml ~/.config/librifix/conventions/feuilleton.toml
name = "feuilleton"
version = 1
base = "librifix"

[files]
chapter = ["épisode {n}"]

[notes]
reference = ["<{n}>"]
start = ["<{n}> {text}"]

[style]
superscript = ["^{text}^"]
```

```console
$ librifix convention check feuilleton
« feuilleton » est bien écrite.
```

Un livre écrit ainsi :

```text radio/Épisode 1.txt
Le signal

Il arrive le 1^er^ mai<1>.

Notes

<1> À midi.
```

```console
$ librifix inspect radio --set reader.convention=feuilleton
Livre compris : 1 partie, 1 paragraphe, 1 note
  chapter-1  Le signal                                           1 paragraphe, 1 note

Info (1)  --verbose pour les voir
```

Pour ne plus avoir à le préciser, écris-le dans tes préférences ou dans le fichier du livre. La fin de [Toutes les commandes](commands.md) explique comment.

## Écrire un motif

Un motif est un exemple, avec des cases à remplir. Tout le reste est pris tel quel.

- `{n}` : un nombre, comme 12
- `{roman}` : un nombre romain, comme IV
- `{superscript}` : un petit chiffre, comme ²
- `{text}` : du texte
- `{file}` : le nom d'un fichier du livre
- `{caption}` : la légende d'une image

Pour des accolades, double-les : `{{n}}` veut dire « un nombre entre accolades ». Une liste peut avoir plusieurs motifs, et une liste vide, `[]`, désactive un réglage.

## Tous les réglages

Dans le fichier, le mot avant le point est la rubrique : `notes.start` est `start` sous `[notes]`.

### Les fichiers

- `files.chapter`, `files.preface`… : les noms de chaque sorte de partie. La liste complète est dans [Les fichiers](files.md).
- `files.division` : les noms des grandes parties, comme « partie {n} ».
- `files.notes` : les noms des fichiers de notes. Le motif contient `{file}`.
- `files.table-of-contents`, `files.cover` : la table des matières et la couverture.
- `order` : l'ordre des parties, comme `['préface', 'chapitre 2']`. Il est propre à un livre.

### Le texte

- `text.escape` : le signe qui garde le suivant tel quel. C'est `\`, et `''` le désactive.
- `text.html` : `true` pour comprendre aussi `<br>`, `<sup>` et `<sub>`.
- `text.html-codes` : `true` remplace les codes comme `&amp;` par leur caractère. `false` les garde tels quels.

### La structure

- `structure.title` : `first-line`, le titre est la première ligne. C'est le seul choix pour l'instant.
- `structure.title-separator` : les signes entre « Chapitre 1 » et son titre, comme `:`. Ta liste remplace celle d'origine.
- `structure.untitled` : les parties sans titre. Ce sont les noms des réglages `files` : `dedication`, `epigraph`, `copyright`...
- `structure.paragraph` : `line`, une ligne est un paragraphe, ou `blank-line`, une ligne vide les sépare.
- `structure.chapter` : le signe d'un chapitre, dans une partie en un seul fichier.
- `structure.subheading` : le signe d'un intertitre de premier niveau.
- `structure.subheading-3`, `structure.subheading-4`, `structure.subheading-5`, `structure.subheading-6` : les niveaux plus bas.
- `structure.guess-subheading` : `false` pour ne plus deviner les titres sans signe.
- `structure.separator` : une coupure entre deux scènes.

### Les notes

- `notes.reference` : l'appel dans le texte.
- `notes.start` : le début d'une note.
- `notes.reference-order` : `any`, un appel est accepté dès que sa note existe, ou `sequential`, les premiers appels doivent aussi se suivre.
- `notes.placement` : `auto`, les notes sont trouvées seules, `file`, seulement dans un fichier à part, ou `end`, à la fin du texte même sans preuve. `page-bottom` est prévu, mais pas encore possible.
- `notes.heading` : les titres qui annoncent des notes à la fin d'un texte.
- `notes.divider` : les signes qui, répétés, font un trait au-dessus des notes.

### Les images et le style

- `images.line` : la ligne d'une image. Le motif contient `{file}`.
- `style.italic`, `style.bold` : l'italique et le gras.
- `style.superscript`, `style.subscript` : l'exposant et l'indice. Ils n'ont pas de signe par défaut.

## Voir ce qui s'applique

`librifix convention show feuilleton` montre chaque réglage, et d'où il vient. C'est la meilleure façon de comprendre pourquoi un signe est reconnu, ou pas.

Une faute de frappe dans un nom de réglage n'est jamais ignorée : Librifix donne la ligne, et le nom le plus proche.
