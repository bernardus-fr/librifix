# Les notes

Une note a deux morceaux : l'**appel**, dans le texte, et la **note** elle-même. Ils portent le même numéro. Librifix les relie si les deux existent.

## Les écrire

L'appel est un numéro entre crochets, `[1]`. La note commence une ligne par le même numéro :

```text marin/chapitre 1.txt
Le port

Le bateau s'appelle *L'Écume*[1]. Il a deux mâts[2].

Personne ne connaît son âge[1].

Notes

[1] C'était le nom d'un cheval.
[2] Le second a été ajouté plus tard.
Il vient d'un autre bateau.
```

```console
$ librifix inspect marin --issues
1 question sur ce livre

Les notes
  1. chapitre 1.txt:11  cette ligne est lue comme la suite de la dernière note : est-ce encore la note ?
       a) elle fait partie de la note
       b) les notes finissent avant : c'est du texte (bientôt possible)
       Ou, dans tes fichiers : mets un titre au-dessus de cette ligne si les notes sont finies, comme « ## Sources »

Pour répondre : ajoute --answer 1=b, une fois par réponse. 1.2=b ne répond qu'au deuxième cas.
Chaque réponse porte sur la liste obtenue avec les précédentes. Rien n'est enregistré : il faut
garder la commande.
```

- La note 1 est appelée deux fois, mais écrite une seule fois.
- La note 2 a deux paragraphes : une note continue jusqu'à la suivante. Comme elle est la dernière et la seule dans ce cas, Librifix vérifie avec toi que cette ligne en fait bien partie.

Un numéro sans note, comme dans « en [1954] », reste du texte.

**Un signe oublié**, comme `[2` ou `2]`, donne une question si tout le reste concorde : la note 2 existe et rien ne l'appelle, ou il manque justement une note 2 entre la 1 et la 3. Tant que tu n'as pas répondu, le texte reste tel quel.

## Où les mettre

Librifix trouve les notes à l'un de ces endroits, sans réglage :

- **À la fin du chapitre**, comme ci-dessus. Une ligne « Notes », un trait `---` ou une ligne `* * *` les annonce. Sans rien au-dessus, elles sont lues si elles sont toutes appelées, et c'est à vérifier.
- **Dans un fichier à part** : `notes chapitre 1.txt` pour `chapitre 1.txt`.
- **Pour toute une partie** : `notes partie 1.txt`, ou la fin de `partie 1.txt`.
- **Pour tout le livre** : `notes.txt`.

Si un chapitre a un fichier de notes, ce fichier l'emporte : des notes à la fin du texte y restent, et c'est signalé.

## Des notes pour plusieurs chapitres

Si chaque numéro n'existe qu'une fois, chaque note va dans le chapitre qui l'appelle. Si les numéros repartent à 1, dis à qui elles sont :

```text îles/chapitre 1.txt
La première île

Elle est déserte[1].
```

```text îles/chapitre 2.txt
La seconde île

On y trouve un phare[1].
```

```text îles/notes.txt
Chapitre 1
[1] Depuis 1850.

Chapitre 2
[1] Il est éteint.
```

```console
$ librifix inspect îles -v
[…]
Livre compris : 2 parties, 2 paragraphes, 2 notes
  chapter-1  La première île                                     1 paragraphe, 1 note
  chapter-2  La seconde île                                      1 paragraphe, 1 note

Info (2)
  notes.txt  2 note(s) réparties entre 2 partie(s)
  notes.txt:1  2 ligne(s) comme « Chapitre 1 » au-dessus des notes n'ont servi qu'à les répartir
```

Le titre du chapitre marche aussi au-dessus des notes, comme « La première île ». Dans un livre en parties, ajoute « Partie 1 ».

Si cette ligne dit autre chose que le titre du chapitre, comme « Chapitre 1 : Souvenirs de Londres », elle reste dans le livre, au-dessus de ces notes.

Sans ces titres, Librifix ne répartit les notes que si tout correspond. Sinon il s'arrête et le dit : un lien vers la mauvaise note ne se verrait pas.

## Arrêter les notes

Une bibliographie peut suivre les notes. Un titre connu, comme « Bibliographie », ou un titre écrit avec `##` les arrête.

## Avec d'autres signes

Deux conventions sont prêtes :

- `braces` : `{1}` dans le texte et devant la note.
- `parentheses` : `(1)` dans le texte, `1)` devant la note.

Une parenthèse sert aussi à autre chose, comme « (1954) » ou « 5 (2) ». Avec `parentheses`, les appels doivent donc suivre la numérotation. Un nombre qui arrive trop tôt reste du texte, et c'est à vérifier.

```text ancien/chapitre 1.txt
Un vieux livre

En (1954), il part (1). Il revient (2) seul.

1) À pied.
2) En train.
```

```console
$ librifix inspect ancien --set reader.convention=parentheses
Livre compris : 1 partie, 1 paragraphe, 2 notes
  chapter-1  Un vieux livre                                      1 paragraphe, 2 notes

À vérifier (1)
  chapitre 1.txt:5  2 ligne(s) lue(s) comme des notes, car toutes sont appelées plus haut

Info (1)  --verbose pour les voir

Ajoute --issues pour voir comment régler ces points.
```

Pour d'autres signes, crée ta [convention](conventions.md).

## Ce que Librifix ne fait pas encore

Les notes en bas de page, au milieu du texte, et celles marquées `*` ou `a` ne sont pas reconnues.
