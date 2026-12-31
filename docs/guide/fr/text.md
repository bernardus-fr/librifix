# Le texte

Ton texte reste du texte. Cette page montre le peu qu'il faut y ajouter, et ce que Librifix devine tout seul.

## Un chapitre complet

```text jardin/chapitre 1.txt
Chapitre 1
Le jardin

## Le matin

Il fait *encore* nuit. La porte est **fermée à clé**.

plan.png: Le jardin en 1912

### La serre

Trois vitres sont cassées.

* * *

Le soir, tout est \*calme\*.
```

<!-- file: jardin/plan.png -->

```console
$ librifix inspect jardin
Livre compris : 1 partie, 3 paragraphes, 2 intertitres, 1 image
  chapter-1  Chapitre 1 Le jardin                                3 paragraphes, 2 intertitres, 1 image
```

## Le titre

C'est la première ligne écrite du fichier. Si elle ne donne que le nom du chapitre, comme « Chapitre 1 », une ligne courte juste dessous en fait partie.

- Une image au-dessus du titre reste une image.
- Si cette ligne ressemble à un paragraphe, Librifix te demande si c'est bien un titre. Un `#` devant lève le doute.
- Une dédicace, une épigraphe, des mentions légales et un achevé d'imprimer n'ont pas de titre : tout est du texte, sauf une ligne comme « Dédicace » ou `# À ma mère`.

## Les paragraphes

Une ligne est un paragraphe. Les lignes vides ne changent rien.

Certains textes sont coupés en lignes courtes, comme dans un livre papier, et séparent les paragraphes par une ligne vide. Ce réglage recolle les lignes :

```sh
librifix inspect jardin --set reader.structure.paragraph=blank-line
```

## Les intertitres

Il y a deux façons de les écrire.

**Avec un signe** : `##` pour le premier niveau, puis `###`, jusqu'à `######`. Un espace doit suivre.

**Sans signe**, en décalant la ligne. Librifix regarde tout le livre et suit ton habitude : le plus petit retrait est le premier niveau, le suivant le deuxième.

```text retrait/chapitre 1.txt
Le jardin

    Le matin

Il fait encore nuit, et la porte est fermée à clé depuis la veille au soir.

    Le midi

Le soleil passe au-dessus du mur, et tout le monde cherche un peu d'ombre.

    Le soir

On rentre les chaises, on compte les verres, et on éteint les lampes.
```

```console
$ librifix inspect retrait -v
[…]
Livre compris : 1 partie, 3 paragraphes, 3 intertitres
  chapter-1  Le jardin                                           3 paragraphes, 3 intertitres

Info (4)
  les lignes courtes en retrait de 4 espace(s) sont des titres de niveau 2 : 3
  chapitre 1.txt:3  titre de niveau 2, reconnu à son retrait : « Le matin »
  chapitre 1.txt:7  titre de niveau 2, reconnu à son retrait : « Le midi »
  chapitre 1.txt:11  titre de niveau 2, reconnu à son retrait : « Le soir »
```

Une ligne courte, juste avant un long paragraphe, peut aussi être devinée comme un titre. C'est toujours signalé. Pour ne plus rien deviner :

```sh
librifix inspect jardin --set reader.structure.guess-subheading=false
```

## L'italique et le gras

- `*un mot*` est en italique, `**un mot**` en gras.
- Le signe touche le mot. `3 * 4 * 5` reste donc une multiplication.
- Un signe jamais refermé reste dans le texte.
- `<em>`, `<i>`, `<strong>` et `<b>` sont aussi compris.

Il n'y a pas de signe pour les exposants et les indices, comme dans « m² ». Une [convention](conventions.md) peut en donner un.

## Une coupure entre deux scènes

C'est une ligne qui ne contient que `* * *`, `***` ou `⁂`.

## Garder un signe tel quel

Mets un `\` devant : `\*` donne une étoile, `\[1]` donne « [1] », et `\Chapitre 2` au début d'une ligne reste une phrase.

## Les images

Écris le nom de l'image seul sur sa ligne. Deux points la séparent de sa légende : `plan.png: Le jardin en 1912`. La légende peut contenir de l'italique ou une note.

Si l'image n'existe pas, la ligne reste dans le texte et c'est signalé. « Ouvrez plan.png » est une phrase, pas une image.

## Le HTML

Les codes courants deviennent leur caractère : `&amp;` donne `&`, `&nbsp;` une espace insécable, et `&#233;` un `é`. Si ton livre parle de HTML, mets un `\` devant le code pour le garder, ou écris `text.html-codes = false` dans ta convention.

Les autres balises HTML restent telles quelles, et Librifix te dit combien il en a vu. Pour qu'il comprenne aussi `<br>`, `<sup>` et `<sub>` :

```sh
librifix inspect jardin --set reader.text.html=true
```

## Ce que Librifix ne fait pas encore

Les listes, les vers, les tableaux et les liens restent des paragraphes ordinaires. La typographie n'est jamais changée : les guillemets et les espaces sont ceux que tu as écrits.
