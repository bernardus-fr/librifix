# Les fichiers

Le nom d'un fichier dit à Librifix ce qu'il contient, et son dossier dit où il va. Cette page donne tous les noms, et les façons de ranger un livre.

## Ce qui ne compte pas dans un nom

Les majuscules, les accents, les espaces, les tirets, les points, les apostrophes et les zéros devant un nombre sont ignorés. `Chapitre 3.txt`, `chapitre-03.txt` et `CHAPITRE_3.txt` sont le même nom. Les chiffres romains marchent aussi : `Chapitre IV.txt`.

## Les parties d'un livre

Voici toutes les sortes de parties, dans l'ordre où Librifix les range. Le mot de gauche sert dans une convention, les noms de droite dans tes fichiers.

- `title-page` : page de garde, page de titre
- `also-by` : du même auteur
- `copyright` : mentions légales
- `dedication` : dédicace
- `epigraph` : épigraphe, exergue
- `preface` : préface
- `foreword` : avant-propos
- `introduction` : introduction
- `prologue` : prologue
- `chapter` : chapitre 1, chap 1
- `epilogue` : épilogue
- `conclusion` : conclusion
- `afterword` : postface
- `appendix` : annexe 1, appendice 1, complément 1
- `chronology` : chronologie
- `glossary` : glossaire, lexique
- `abbreviations` : abréviations
- `bibliography` : bibliographie
- `index` : index alphabétique
- `acknowledgments` : remerciements
- `about-author` : à propos de l'auteur
- `other` : autre, suivi du nom que tu veux, comme « autre cartes »
- `colophon` : achevé d'imprimer
- `back-cover` : quatrième de couverture

Trois autres noms ne sont pas des parties :

- `notes` : notes chapitre 1, ou notes pour tout le livre
- `table-of-contents` : table des matières, sommaire, index
- `cover` : couverture, pour une image

Attention : `index` désigne la table des matières. L'index de fin de livre s'appelle `index alphabétique`.

Ces noms sont reconnus dans 26 langues, quelle que soit celle du livre.

## Les images

Une image peut être n'importe où dans le dossier du livre. Celle qui porte le nom `couverture` devient la couverture. Si deux images ont le même nom, la plus proche du texte est choisie. Chaque partie peut donc avoir sa `carte.png`.

## Un livre en plusieurs parties

Un dossier est une partie du livre si son nom en est un : `partie 1`, `section II`, `livre 2`, `tome 3`, `première partie`. Les autres dossiers, comme `textes`, ne servent qu'à ranger.

```text royaume/partie 1/partie 1.txt
Le roi

Tout commence dans un petit royaume.
```

```text royaume/partie 1/chapitre 1.txt
La couronne

Elle est trop grande pour lui.
```

```text royaume/partie 2/chapitre 1.txt
La reine

Elle arrive un matin de mars.
```

```console
$ librifix inspect royaume -v
[…]
Livre compris : 4 parties, 3 paragraphes
  part-1              Le roi                                              1 paragraphe
    part-1/chapter-1  La couronne                                         1 paragraphe
  part-2              Partie 2
    part-2/chapter-1  La reine                                            1 paragraphe

Info (1)
  partie 2  titre pris dans ce nom : « Partie 2 »
```

- `partie 1.txt` donne le titre de la partie et son introduction. Sans lui, le titre est le nom du dossier.
- Les chapitres peuvent recommencer à 1 dans chaque partie, ou continuer.
- Une partie peut en contenir d'autres : `livre 1/partie 1/chapitre 1.txt`.

## Une partie dans un seul fichier

Un fichier nommé comme une partie peut contenir ses chapitres. Chacun commence à son nom, seul sur sa ligne, ou à un titre écrit avec `#` :

```text roman/partie 1.txt
L'été

Il fait chaud.

Chapitre 1 : La plage

Personne ne se baigne.

Chapitre 2
Le phare

Il est éteint depuis dix ans.

# La tempête

Elle dure trois jours.
```

```console
$ librifix inspect roman
Livre compris : 4 parties, 4 paragraphes
  part-1              L'été                                               1 paragraphe
    part-1/chapter-1  Chapitre 1 : La plage                               1 paragraphe
    part-1/chapter-2  Chapitre 2 Le phare                                 1 paragraphe
    part-1/chapter    La tempête                                          1 paragraphe
```

- Le titre d'un chapitre peut être sur la même ligne que son nom, ou juste dessous.
- Ce qui vient avant le premier chapitre est le titre et l'introduction de la partie.
- Si une ligne « Chapitre 2 » n'est qu'une phrase de ton texte, mets un `\` devant.

Un fichier nommé `chapitre 1` n'est jamais coupé. S'il semble contenir un autre chapitre, Librifix te le dit.

## Changer l'ordre

L'ordre est celui de la liste plus haut, puis celui des numéros. Une [table des matières](contents.md) peut le changer. Le réglage `order` l'emporte sur tout. Il cite des fichiers ou des dossiers :

```console
$ librifix inspect royaume --set "reader.order=['partie 2', 'partie 1']"
Livre compris : 4 parties, 3 paragraphes
  part-2              Partie 2
    part-2/chapter-1  La reine                                            1 paragraphe
  part-1              Le roi                                              1 paragraphe
    part-1/chapter-1  La couronne                                         1 paragraphe

Info (1)  --verbose pour les voir
```

## Laisser un fichier de côté

Un `.txt` au nom inconnu bloque le livre, pour ne pas être oublié en silence. Renomme-le, ou ajoute-le au réglage `ignore` du module `import` :

```sh
librifix inspect royaume --set "import.ignore=['brouillon.txt', 'idées.txt']"
```

Une page `.xhtml` bloque aussi le livre : Librifix ne sait pas encore la lire, et son texte manquerait. Enregistre-la en `.txt`, ou ajoute-la à `ignore` pour faire le livre sans elle.

C'est pareil pour un `.md`, `.html`, `.doc`, `.docx`, `.odt`, `.rtf` ou `.pdf` qui porte le nom d'une partie, comme `chapitre 3.docx`. S'il y a aussi un `chapitre 3.txt`, c'est lui qui est lu, et rien ne bloque.

Les autres fichiers, comme `idées.odt` ou `style.css`, sont laissés de côté. L'option `-v` les montre.

## Ajouter tes propres noms

Si tu appelles tes chapitres « épisode », une convention peut l'apprendre à Librifix. La page [Les conventions](conventions.md) explique comment.
