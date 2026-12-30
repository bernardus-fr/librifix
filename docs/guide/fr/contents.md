# La table des matières

Elle est facultative. Si tu en as déjà une, Librifix s'en sert pour trouver les titres, l'ordre du livre et ses parties, sans que tu marques quoi que ce soit dans le texte.

## L'écrire

Mets-la dans `table des matières.txt`, `sommaire.txt` ou `index.txt`. Une ligne par titre, et un retrait pour ce qui est dessous :

```text montagne/sommaire.txt
Table des matières

Préface .................... 3
Première partie : Monter
    Le refuge .............. 5
        La nuit ............ 9
    Le col ................. 14
Seconde partie : Descendre
    La vallée .............. 30
```

```text montagne/préface.txt
Préface

Ce livre se lit en marchant.
```

```text montagne/chapitre 1.txt
Le refuge

Il reste deux lits.

La nuit

On entend le vent.
```

```text montagne/chapitre 2.txt
Le col

La neige est haute.
```

```text montagne/chapitre 3.txt
La vallée

Tout est vert.
```

```console
$ librifix inspect montagne -v
[…]
Livre compris : 6 parties, 5 paragraphes, 1 intertitre
  preface             Préface                                             1 paragraphe
  part-1              Première partie : Monter
    part-1/chapter-1  Le refuge                                           2 paragraphes, 1 intertitre
    part-1/chapter-2  Le col                                              1 paragraphe
  part-2              Seconde partie : Descendre
    part-2/chapter-3  La vallée                                           1 paragraphe

Info (1)
  sommaire.txt  table des matières lue : 7 ligne(s) retrouvée(s) sur 7
```

- **Les parties** viennent de la table : les chapitres en retrait sous un titre sont dedans.
- **« La nuit »** est devenu un intertitre du premier chapitre, sans aucun signe dans le texte.
- **Les numéros de page** et les points de suite sont ignorés.

La table elle-même n'entre pas dans le livre.

## Comment les lignes sont reconnues

Un chapitre peut être cité par son nom, « Chapitre 3 », par son titre, « Le refuge », ou par les deux. Les majuscules, les accents et la ponctuation peuvent changer. Si les mots sont différents, la ligne est signalée.

Le nombre d'espaces du retrait est libre, tant qu'il est le même pour un même niveau.

Avec un nom courant, comme « Partie 2 », le retrait n'est pas obligatoire. Un autre nom sans retrait, comme « Monter », est un doute : Librifix te demande si c'est une partie.

## Avec des dossiers

Si ton livre a déjà un dossier par partie, les deux se complètent : le dossier dit ce que contient la partie, la table lui donne son titre et son ordre.

S'ils se contredisent, Librifix ne choisit pas en silence. Il te montre une lecture provisoire et te demande lequel a raison. La page [Régler les doutes](doubts.md) en suit un exemple.

## Ce qui est oublié

Un chapitre absent de la table reste dans le livre, à côté de son voisin, et c'est signalé. Une ligne qui ne correspond à rien l'est aussi. Aucun texte ne disparaît à cause de la table.
