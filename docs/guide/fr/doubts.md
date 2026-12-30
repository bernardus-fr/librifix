# Régler les doutes

Quand Librifix hésite, il ne choisit pas en silence. Il lit ton livre au mieux, et te pose une question. Cette page suit un livre du début à la fin.

## Le livre

Il a deux parties, une table des matières, et quelques défauts. La première partie contient deux chapitres :

```text turing/partie 1/chapitre 1.txt
L'enfance

portrait.jpg

Alan Turing naît à Londres.
```

```text turing/partie 1/chapitre 2.txt
Bletchley

Il travaille sur les messages secrets.
```

La seconde n'en a qu'un :

```text turing/partie 2/chapitre 1.txt
Manchester

Il programme un des premiers ordinateurs.
```

Un fichier porte un nom que Librifix ne connaît pas :

```text turing/fin.txt
Après lui

Son nom est donné à un prix.
```

Et la table des matières range « Bletchley » dans la seconde partie :

```text turing/index.txt
Partie 1 : Les débuts
  L'enfance
Partie 2 : La guerre et après
  Bletchley
  Manchester
```

## 1. Voir les questions

`--issues` liste tout ce qui est douteux, avec les réponses possibles :

```console
$ librifix inspect turing --issues
3 questions sur ce livre, dont 1 qui bloque

Ce qui manque
  1. partie 1/chapitre 1.txt:3  image « portrait.jpg » introuvable, la ligne est restée dans le texte
       a) laisser dans le texte
       b) retirer cette ligne du livre
       Ou, dans tes fichiers : ajoute l'image à côté du texte, ou corrige son nom dans cette ligne

La structure du livre
  2. [bloque] fin.txt  nom de fichier non reconnu
       a) choisir la partie du livre qui convient : à écrire après deux points, comme a:chapitre 3
       b) laisser hors du livre
       Ou, dans tes fichiers : renomme-le, par exemple « chapitre 3.txt », ou ajoute-le à la liste « ignore » du module import
  3. partie 1/chapitre 2.txt  index.txt place ce texte sous « Partie 2 : La guerre et après », mais il est rangé ailleurs
       a) suivre les fichiers
       b) suivre index.txt
       Ou, dans tes fichiers : déplace le texte, ou corrige index.txt

Pour répondre : ajoute --answer 1=b, une fois par réponse. 1.2=b ne répond qu'au deuxième cas.
Chaque réponse porte sur la liste obtenue avec les précédentes. Rien n'est enregistré : il faut
garder la commande.
```

- Les questions sont rangées par sujet : ce qui manque, la structure, les notes, le texte. Réponds dans cet ordre, car une réponse sur la structure peut en faire disparaître d'autres.
- `[bloque]` veut dire qu'aucun livre ne pourra être fabriqué sans réponse. Ailleurs, Librifix a une lecture provisoire : c'est la réponse `a`.
- Sous les réponses, une ligne dit comment corriger tes fichiers, si tu préfères.

## 2. Voir ce que changerait une réponse

`--preview` essaie chaque réponse d'une question, sans en retenir aucune :

```console
$ librifix inspect turing --preview 3
La structure du livre
  3. partie 1/chapitre 2.txt  index.txt place ce texte sous « Partie 2 : La guerre et après », mais il est rangé ailleurs
       a) suivre les fichiers
            · le livre ne change pas
            · reste 2 questions
       b) suivre index.txt
            · « Bletchley » : de « Partie 1 : Les débuts » à « Partie 2 : La guerre et après »
            · reste 2 questions
       Ou, dans tes fichiers : déplace le texte, ou corrige index.txt

Rien n'est encore choisi. Pour répondre, remplace --preview par --answer, comme --answer 3=b.
```

Pour une réponse qui demande un texte, écris-le après deux points. Ici, `fin.txt` serait un épilogue :

```console
$ librifix inspect turing --preview "2=a:épilogue"
La structure du livre
  2. [bloque] fin.txt  nom de fichier non reconnu
       a) choisir la partie du livre qui convient : à écrire après deux points, comme a:chapitre 3
            · entre dans le livre : « Après lui »
            · +1 paragraphe
            · plus rien ne bloque
            · reste 2 questions
       b) laisser hors du livre
       Ou, dans tes fichiers : renomme-le, par exemple « chapitre 3.txt », ou ajoute-le à la liste « ignore » du module import

Rien n'est encore choisi. Pour répondre, remplace --preview par --answer, comme --answer 2=b.
```

Les guillemets sont nécessaires dès que le texte contient une espace. Ailleurs, ils ne gênent pas.

## 3. Répondre

`--answer` répond, et relit le livre avec ta réponse :

```console
$ librifix inspect turing --answer "2=a:épilogue"
Livre compris : 6 parties, 5 paragraphes
  part-1              Partie 1 : Les débuts
    part-1/chapter-1  L'enfance                                           2 paragraphes
    part-1/chapter-2  Bletchley                                           1 paragraphe
  part-2              Partie 2 : La guerre et après
    part-2/chapter-1  Manchester                                          1 paragraphe
  epilogue            Après lui                                           1 paragraphe

Tes réponses (1)
  fin.txt  nom de fichier non reconnu
    → choisir la partie du livre qui convient : épilogue

À vérifier (2)
  partie 1/chapitre 2.txt  index.txt place ce texte sous « Partie 2 : La guerre et après », mais il est rangé ailleurs
  partie 1/chapitre 1.txt:3  image « portrait.jpg » introuvable, la ligne est restée dans le texte

Info (1)  --verbose pour les voir

Ajoute --issues pour voir comment régler ces points.
```

Pour répondre à plusieurs questions, ajoute les réponses l'une après l'autre. **Chacune porte sur la liste obtenue avec les précédentes** : une fois une question réglée, les suivantes changent de numéro. Le plus sûr est d'ajouter une réponse à la fois, puis de regarder la liste :

```console
$ librifix inspect turing --answer "2=a:épilogue" --answer 1=b --issues
Tes réponses (2)
  fin.txt  nom de fichier non reconnu
    → choisir la partie du livre qui convient : épilogue
  partie 1/chapitre 1.txt:3  image « portrait.jpg » introuvable, la ligne est restée dans le texte
    → retirer cette ligne du livre

1 question sur ce livre

La structure du livre
  1. partie 1/chapitre 2.txt  index.txt place ce texte sous « Partie 2 : La guerre et après », mais il est rangé ailleurs
       a) suivre les fichiers
       b) suivre index.txt
       Ou, dans tes fichiers : déplace le texte, ou corrige index.txt

Pour répondre : ajoute --answer 1=b, une fois par réponse. 1.2=b ne répond qu'au deuxième cas.
Chaque réponse porte sur la liste obtenue avec les précédentes. Rien n'est enregistré : il faut
garder la commande.
```

« Bletchley » est maintenant la question 1. On suit la table des matières :

```console
$ librifix inspect turing --answer "2=a:épilogue" --answer 1=b --answer 1=b
Livre compris : 6 parties, 4 paragraphes
  part-1              Partie 1 : Les débuts
    part-1/chapter-1  L'enfance                                           1 paragraphe
  part-2              Partie 2 : La guerre et après
    part-2/chapter-2  Bletchley                                           1 paragraphe
    part-2/chapter-1  Manchester                                          1 paragraphe
  epilogue            Après lui                                           1 paragraphe

Tes réponses (3)
  fin.txt  nom de fichier non reconnu
    → choisir la partie du livre qui convient : épilogue
  partie 1/chapitre 1.txt:3  image « portrait.jpg » introuvable, la ligne est restée dans le texte
    → retirer cette ligne du livre
  partie 1/chapitre 2.txt  index.txt place ce texte sous « Partie 2 : La guerre et après », mais il est rangé ailleurs
    → suivre index.txt

Info (1)  --verbose pour les voir
```

Il n'y a plus de question, et tes fichiers n'ont pas changé.

## Garder ses réponses

**Librifix ne les enregistre pas encore.** Garde la commande dans un fichier, ou corrige tes textes comme la liste le propose. Une réponse marquée « (bientôt possible) » ne peut pas encore être donnée : il faut corriger tes fichiers.

## Plusieurs cas à la fois

Des doutes semblables font une seule question. S'ils sont trois sous la question 4, `4=b` répond aux trois, et `4.2=b` au deuxième seulement.
