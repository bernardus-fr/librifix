# Comment ça marche

Cette page explique ce que fait Librifix entre tes fichiers et le résultat. Elle n'est pas nécessaire pour s'en servir.

## Le trajet d'un livre

Un livre passe par une **chaîne** de modules. Chacun fait une seule chose, et donne son résultat au suivant :

```text
tes fichiers  →  import  →  reader  →  le livre compris  →  images  →  epub  →  le livre fini
```

- `import` lit les fichiers et rend leurs lignes. Il s'occupe des encodages et des fins de ligne, mais ne cherche pas à comprendre.
- `reader` applique la convention. C'est lui qui sait que `[1]` est une note et que `##` est un titre.

- `images` réduit les images trop grandes et les allège, sur une copie.
- `epub` fabrique le livre. Il ne sait plus comment tu écris tes notes : il reçoit un livre déjà compris.

`inspect` s'arrête après `reader`, `build` va jusqu'au bout. D'autres modules viendront, par exemple pour corriger les vieux textes.

Entre les modules, le **core** fait travailler tout le monde. Il ne sait pas ce qu'est une note : il prépare les réglages, lance chaque module, range les questions et montre le résultat.

Le dernier contrôle de `reader` compare chaque ligne de tes fichiers au livre. Si une ligne manque, il la remet après celle d'avant et te demande de relire l'endroit. S'il ne sait pas où la remettre, le livre est bloqué.

## Comment reader comprend un livre

1. **Il classe les fichiers**, d'après leur nom et leur dossier.
2. **Il sépare** le titre, le texte et les notes de chaque chapitre.
3. **Il observe tout le livre** pour trouver tes habitudes : tes paragraphes commencent-ils par un retrait ? Tes titres ?
4. **Il lit la table des matières**, s'il y en a une, et la compare aux fichiers.
5. **Il lit le texte** ligne par ligne : titres, images, coupures, paragraphes.
6. **Il relie les appels** à leurs notes.

L'option `-d` montre chacune de ces décisions, avec sa raison.

## Quand il n'est pas sûr

Librifix suit quatre règles :

- **Tes fichiers ne changent jamais.** Une réponse s'ajoute par-dessus, au moment de la lecture.
- **Rien ne disparaît en silence.** Tout ce qui est retiré ou ignoré est signalé.
- **Dans le doute, le texte reste tel quel**, et tu es prévenu.
- **Un échec est annoncé comme un échec.**

Quand tu donnes une réponse, le livre est relu en entier avec elle. Librifix compare ensuite les deux lectures : c'est ainsi que `--preview` connaît les conséquences.

## Le même livre, chaque fois

Les mêmes fichiers et les mêmes réglages donnent toujours le même résultat, sur tous les systèmes. Librifix n'envoie rien sur internet.

## Aller plus loin

Le code et les documents de conception sont sur [la page du projet](https://github.com/bernardus-fr/librifix).
