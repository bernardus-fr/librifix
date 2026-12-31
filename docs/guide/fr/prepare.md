# Préparer son livre

Cette page part d'un texte et va jusqu'à un dossier que Librifix comprend. Il y a peu de choses à écrire en plus de ton texte.

## 1. Avoir du texte simple

Librifix lit des fichiers `.txt`. Dans un traitement de texte, choisis **Enregistrer sous**, puis **Texte** ou **Texte brut**, avec l'encodage **UTF-8** si on te le demande.

Un fichier `.txt` ne garde ni l'italique, ni le gras, ni les images. On les écrit autrement, comme on le verra plus bas.

Les formats `.odt`, `.docx` et `.pdf` ne sont pas lus. Librifix te le dit, et s'arrête si l'un d'eux porte le nom d'un chapitre.

## 2. Faire un dossier

Mets tout ton livre dans un seul dossier. Travaille de préférence sur une copie : Librifix ne modifie rien, mais toi, tu vas corriger.

## 3. Découper, ou pas

Trois façons de ranger ton texte, au choix.

**Un fichier par chapitre.** C'est le plus simple :

```text
mon_livre/
    préface.txt
    chapitre 1.txt
    chapitre 2.txt
```

**Un dossier par partie**, si ton livre en a plusieurs. Les chapitres peuvent recommencer à 1 :

```text
mon_livre/
    introduction.txt
    partie 1/
        partie 1.txt        le titre de la partie, facultatif
        chapitre 1.txt
        chapitre 2.txt
    partie 2/
        chapitre 1.txt
```

**Un fichier par partie**, avec tous ses chapitres dedans. Écris « Chapitre 1 », « Chapitre 2 » seuls sur leur ligne : Librifix coupe à ces endroits.

```text
mon_livre/
    partie 1.txt
    partie 2.txt
```

## 4. Nommer les fichiers

Le nom dit à Librifix ce que contient le fichier. Les majuscules, les accents, les espaces et les tirets ne comptent pas : `Chapitre 1.txt`, `chapitre1.txt` et `CHAPITRE_01.txt` sont le même nom.

Les noms les plus utiles :

- `chapitre 1`, `chapitre 2`…
- `page de garde`, `dédicace`, `préface`, `avant-propos`, `introduction`, `prologue`
- `épilogue`, `conclusion`, `postface`, `annexe 1`, `remerciements`, `bibliographie`
- `notes chapitre 1` : les notes de ce chapitre
- `table des matières`, `sommaire` ou `index` : la table des matières, si tu en as une
- `couverture.jpg` : l'image de couverture

Ils sont reconnus dans 26 langues. Librifix les range tout seul dans l'ordre habituel d'un livre. La liste complète est dans [Les fichiers](files.md).

## 5. Écrire le texte

- **Le titre** est la première ligne du fichier.
- **Un paragraphe** est une ligne. Les lignes vides ne comptent pas.
- **Un intertitre** s'écrit avec `##` devant, ou `###` pour un niveau plus bas.
- **L'italique** s'écrit `*comme ceci*`, et le gras `**comme cela**`.
- **Une coupure** entre deux scènes est une ligne `* * *`.

Si un signe doit rester tel quel, mets un `\` devant : `\*` reste une étoile.

## 6. Écrire les notes

Dans le texte, mets le numéro de la note entre crochets : `[1]`. La note s'écrit au même numéro, à l'un de ces endroits :

- à la fin du chapitre, sous une ligne « Notes » ;
- dans un fichier à part, comme `notes chapitre 1.txt` ;
- dans un seul fichier `notes.txt`, pour tout le livre.

Une note peut être appelée plusieurs fois.

## 7. Placer les images

Mets l'image dans le dossier, et écris son nom seul sur une ligne, à l'endroit voulu. Pour lui donner une légende, ajoute deux points : `londres.jpg: Londres en 1912`.

Les images `.jpg`, `.png` et `.gif` sont acceptées.

## 8. Vérifier

Voici un petit livre complet, que tu peux recopier. D'abord `préface.txt` :

```text voyage/préface.txt
Préface

Ce livre raconte un voyage de *trois jours*.
```

Puis `chapitre 1.txt`, avec un intertitre, une image et une note :

```text voyage/chapitre 1.txt
Le départ

## La gare

Le train part à six heures[1].

gare.jpg: La gare au matin

* * *

Personne ne dort.

Notes

[1] Il y en avait deux par jour.
```

Et `chapitre 2.txt` :

```text voyage/chapitre 2.txt
L'arrivée

La mer est **déjà** là.
```

Il faut aussi une image nommée `gare.jpg`. Regarde ce que Librifix comprend :

<!-- file: voyage/gare.jpg -->

```console
$ librifix inspect voyage -v
[…]
Livre compris : 3 parties, 4 paragraphes, 1 intertitre, 1 image, 1 note
  preface    Préface                                             1 paragraphe
  chapter-1  Le départ                                           2 paragraphes, 1 intertitre, 1 image, 1 note
  chapter-2  L'arrivée                                           1 paragraphe

Info (1)
  chapitre 1.txt:15  1 note(s) lue(s) à la fin de ce texte
```

Compte tes chapitres, tes notes et tes images. S'il en manque, la page [En cas de problème](problems.md) t'aide à trouver pourquoi. L'option `-v` montre tout, même ce qui va bien. Elle écrit d'abord quelques lignes `INFO`, remplacées ici par `[…]` : elles disent ce que fait le programme, étape par étape.

Quand quelque chose est à vérifier, lis [Régler les doutes](doubts.md).

## Si tu écris autrement

Tes notes sont écrites `{1}` ou `(1)` ? Pas besoin de tout reprendre. Une **convention** décrit ta façon d'écrire, et deux sont déjà prêtes :

```sh
librifix inspect voyage --set reader.convention=braces
librifix inspect voyage --set reader.convention=parentheses
```

Pour décrire la tienne, lis [Les conventions](conventions.md).
