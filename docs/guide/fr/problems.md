# En cas de problème

## Comprendre un message

Un message dit où est le problème, puis ce qui ne va pas. `chapitre 3.txt:41` veut dire « ligne 41 du fichier `chapitre 3.txt` ».

- **À régler** : aucun livre ne pourra être fabriqué tant que c'est là.
- **À vérifier** : Librifix hésite, et a choisi une lecture provisoire.
- **Info** : c'est fait, et c'est sûr. L'option `-v` les montre.

Pour savoir quoi faire, ajoute `--issues`. La page [Régler les doutes](doubts.md) explique la suite.

## Les cas les plus courants

**« nom de fichier non reconnu »** : Librifix ne sait pas ce que contient ce fichier. S'il ressemble à un nom connu, comme `chaptire 3.txt`, Librifix te le propose. Renomme-le, ou demande de l'ignorer. Prenons ce livre :

```text essai/chapitre 1.txt
Un titre

Un mot[1] et un autre[2].

[1] Une seule note.
```

```text essai/idées.txt
Des idées en vrac.
```

```console
$ librifix inspect essai --set "import.ignore=['idées.txt']" -v
[…]
Livre compris : 1 partie, 1 paragraphe, 1 note
  chapter-1  Un titre                                            1 paragraphe, 1 note

À vérifier (1)
  chapitre 1.txt:5  1 ligne(s) lue(s) comme des notes, car toutes sont appelées plus haut

Info (2)
  idées.txt  ignoré, comme demandé
  chapitre 1.txt  1 nombre(s) écrit(s) comme un appel, sans note correspondante : [2]

Ajoute --issues pour voir comment régler ces points.
```

**Une note reste dans le texte.** C'est ce qui arrive ici à `[2]` : aucune note ne porte ce numéro. Vérifie qu'elle existe, et qu'elle est écrite de la même façon que son appel.

**Mes titres ne sont pas reconnus.** Mets `##` devant. Sans signe, Librifix les devine à leur place et à leur longueur, et peut se tromper.

**Un paragraphe est pris pour un titre.** Réponds « c'est un paragraphe ordinaire » avec `--answer`. Pour ne plus rien deviner dans tout le livre :

```sh
librifix inspect essai --set reader.structure.guess-subheading=false
```

**Les accents sont abîmés.** Le fichier n'est pas en UTF-8. Librifix devine les anciens encodages et le signale. Donner la langue du livre l'aide, surtout pour l'Europe centrale : `--lang pl`. Le mieux est de réenregistrer le fichier en UTF-8.

**Chaque ligne devient un paragraphe.** Ton texte est coupé en lignes courtes, comme dans un livre papier. Si une ligne vide sépare les paragraphes, essaie :

```sh
librifix inspect essai --set reader.structure.paragraph=blank-line
```

**Un chapitre n'est pas à sa place.** Compare le nom du fichier et la table des matières. S'ils se contredisent, Librifix te le demande.

## Chercher plus loin

L'option `-d` montre chaque décision du programme et sa raison : le rôle de chaque fichier, d'où vient chaque titre, pourquoi des notes sont acceptées. Il y a beaucoup de lignes, mieux vaut les garder dans un fichier :

```sh
librifix inspect essai -d 2> journal.txt
```

Ces messages sont en français, quelle que soit la langue choisie. Le texte de ton livre n'y est pas, sauf le début de quelques lignes, comme les titres de la table des matières.

## Le code de sortie

Un script peut savoir comment la commande s'est terminée :

- `0` : terminé. Il peut rester des points à vérifier.
- `1` : échec, ou un problème bloque le livre.
- `2` : la commande ou un réglage est mal écrit.

## Signaler un défaut

Si Librifix se trompe ou s'arrête sans explication, écris-le sur [la page du projet](https://github.com/bernardus-fr/librifix/issues). Donne la commande tapée, le résultat de `librifix --version`, et le journal obtenu avec `-d`. Relis-le avant : il contient les noms de tes fichiers et le début de quelques lignes.
