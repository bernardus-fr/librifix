# Toutes les commandes

Il y a quatre commandes : `build`, `inspect`, `convention` et `help`. Les exemples se servent du livre `voyage`, de la page [Préparer son livre](prepare.md).

<!-- use: prepare -->

## build

`librifix build DOSSIER` fabrique un epub. Le titre et la langue sont obligatoires, mais seulement la première fois :

```sh
librifix build voyage --title "Un voyage" --author "Jean Dupont" --lang fr
```

Ses options :

- `--title TITRE` : le titre du livre.
- `--author NOM` : un auteur. S'écrit autant de fois qu'il y en a.
- `--lang CODE` : la langue du livre, comme `fr` ou `pt-BR`.
- `--meta CHAMP=VALEUR` : tout le reste, comme `publisher` ou `date`. La liste est dans [L'epub](epub.md).
- `--output CHEMIN` : le fichier ou le dossier où poser le livre. Sinon, il va dans le dossier `output` d'un projet, ou là où tu te trouves.
- `--force` : remplace un livre qui existe déjà. Dans le dossier `output` d'un projet, ce n'est pas nécessaire.
- `--answer` et `--set` : comme pour `inspect`, plus bas. Les réponses ne sont pas encore gardées : il faut les redonner à chaque fois.

Ce qui est à vérifier n'empêche pas de fabriquer le livre. Ce qui bloque, si.

## inspect

`librifix inspect DOSSIER` lit un livre et montre ce qui est compris. Rien n'est écrit dans le dossier.

```console
$ librifix inspect voyage
Livre compris : 3 parties, 4 paragraphes, 1 intertitre, 1 image, 1 note
  preface    Préface                                             1 paragraphe
  chapter-1  Le départ                                           2 paragraphes, 1 intertitre, 1 image, 1 note
  chapter-2  L'arrivée                                           1 paragraphe

Info (1)  --verbose pour les voir
```

Ses options :

- `--issues` : liste les questions de Librifix, avec les réponses possibles.
- `--preview QUESTION` : montre ce que changerait chaque réponse à une question. `4` les essaie toutes, `4.2` ne regarde que le deuxième cas, et `4=b` n'essaie que cette réponse.
- `--answer QUESTION=RÉPONSE` : répond, comme `4=b`. S'écrit autant de fois qu'il y a de réponses.
- `--set MODULE.RÉGLAGE=VALEUR` : change un réglage pour cette fois. S'écrit aussi plusieurs fois.
- `--lang CODE` : donne la langue du livre, comme `fr` ou `pl`. Elle aide à lire les vieux fichiers qui ne sont pas en UTF-8.

Les trois premières sont expliquées sur un exemple dans [Régler les doutes](doubts.md).

Avec `--set`, `reader` est le module qui comprend le texte, et `import` celui qui lit les fichiers. Ici, on ne devine plus aucun titre, et la préface est laissée de côté :

```console
$ librifix inspect voyage --set reader.structure.guess-subheading=false --set "import.ignore=['préface.txt']"
Livre compris : 2 parties, 3 paragraphes, 1 intertitre, 1 image, 1 note
  chapter-1  Le départ                                           2 paragraphes, 1 intertitre, 1 image, 1 note
  chapter-2  L'arrivée                                           1 paragraphe

Info (2)  --verbose pour les voir
```

## convention

Une convention décrit une façon d'écrire : à quoi ressemble une note, un titre, un nom de fichier. Elle ne contient que ce qui change, le reste vient de sa base.

### convention list

Liste les conventions fournies et les tiennes :

```console
$ librifix convention list
Conventions fournies
  braces       reprend librifix
  file-names
  librifix     reprend file-names, utilisée si tu n'en choisis pas
  parentheses  reprend librifix

Tu n'as pas encore de convention à toi. Pour en créer une : librifix convention new ma-convention
Elle sera dans ~/.config/librifix/conventions
```

### convention new

`librifix convention new NOM` crée une convention à toi. Le fichier est court et commenté, et rien n'est jamais écrasé.

```console
$ librifix convention new chevrons
Convention créée : ~/.config/librifix/conventions/chevrons.toml

Ouvre ce fichier et écris ce qui change. Ensuite :
  librifix convention check chevrons
  librifix inspect mon_livre --set reader.convention=chevrons
```

- `--base NOM` : la convention à reprendre. Par défaut, c'est `librifix`.

Ouvre ensuite ce fichier, et retire les `#` devant ce qui t'intéresse. Par exemple, pour des notes écrites `<1>` :

```toml ~/.config/librifix/conventions/chevrons.toml
name = "chevrons"
version = 1
base = "librifix"

[notes]
reference = ["<{n}>"]
start = ["<{n}> {text}"]
```

### convention check

`librifix convention check NOM` vérifie qu'une convention est bien écrite, sans avoir besoin d'un livre :

```console
$ librifix convention check chevrons
« chevrons » est bien écrite.
```

### convention show

`librifix convention show NOM` montre tous ses réglages : ceux qu'elle définit, puis ceux qu'elle reprend. Avec `-v`, les listes sont montrées en entier.

```console
$ librifix convention show chevrons
Défini par chevrons
  [notes]
  reference = ["<{n}>"]
  start = ["<{n}> {text}"]

Repris de librifix
[…]
```

Pour s'en servir :

```sh
librifix inspect voyage --set reader.convention=chevrons
```

## help

- `librifix help` : les commandes et les pages de ce manuel.
- `librifix help inspect` : une commande et ses options. `librifix inspect --help` répond la même chose.
- `librifix help start` : une page du manuel.

## Les options communes

Elles marchent avec toutes les commandes :

- `-v`, `--verbose` : montre tout, y compris les infos et la durée de chaque étape.
- `-d`, `--debug` : montre aussi les décisions du programme, pour chercher un problème.
- `-q`, `--quiet` : ne montre que ce qui bloque.
- `--json` : répond en JSON, une ligne par message, pour un autre programme.
- `--ui-lang CODE` : la langue des messages, `fr` ou `en`. Par défaut, c'est celle du système.
- `-h`, `--help` : l'aide de la commande.
- `-V`, `--version` : la version de Librifix. Elle s'écrit seule : `librifix --version`.

Les options courtes se réunissent : `-vd` veut dire `-v -d`.

## Les réglages qui restent

`--set` ne vaut que pour une fois. Pour garder un réglage, écris-le dans un de ces deux fichiers. Aucun n'est obligatoire.

**Tes préférences**, pour tous tes livres, dans `config.toml`. Ce fichier est dans `~/.config/librifix` sous Linux, `Library/Application Support/librifix` sous macOS, et `%APPDATA%\librifix` sous Windows. La variable `LIBRIFIX_CONFIG_DIR` permet de choisir un autre dossier.

```toml ~/.config/librifix/config.toml
language = "fr"

[options.reader]
convention = "chevrons"
```

**Les réglages d'un livre**, dans un fichier `librifix.toml` placé dans son dossier. Les textes vont alors dans un sous-dossier `sources` :

```toml projet/librifix.toml
[book]
title = "Un voyage"
language = "fr"

[options.import]
ignore = ["idées.txt"]
```

```text projet/sources/chapitre 1.txt
Le départ

Le train part à six heures<1>.

<1> Il y en avait deux par jour.
```

```text projet/sources/idées.txt
À revoir plus tard.
```

```console
$ librifix inspect projet -v
[…]
Livre compris : 1 partie, 1 paragraphe, 1 note
  chapter-1  Le départ                                           1 paragraphe, 1 note

À vérifier (1)
  chapitre 1.txt:5  1 ligne(s) lue(s) comme des notes, car toutes sont appelées plus haut

Info (1)
  idées.txt  ignoré, comme demandé

Ajoute --issues pour voir comment régler ces points.
```

L'appel `<1>` est compris grâce aux préférences, et `idées.txt` est ignoré grâce au fichier du livre. Si un même réglage est écrit à plusieurs endroits, la commande l'emporte sur le livre, et le livre sur les préférences.
