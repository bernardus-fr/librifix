# Commencer

Librifix est un programme qu'on utilise dans un terminal. Tu lui donnes un dossier de textes, il comprend comment ton livre est fait, avec ses chapitres, ses titres, ses notes et ses images, puis il en fabrique un epub.

**Cette version est encore en construction.** L'epub qu'elle fabrique n'est pas vérifié automatiquement. [La version 1.3](https://github.com/bernardus-fr/librifix/tree/v1.3) reste la version stable.

Tes fichiers ne sont jamais modifiés : Librifix les lit, c'est tout.

## Installer

Il n'y a pas encore de version prête à l'emploi. Il faut d'abord installer [Rust](https://www.rust-lang.org/tools/install), puis taper :

```sh
git clone --branch v2 https://github.com/bernardus-fr/librifix
cd librifix
cargo install --path crates/librifix-cli
```

Ferme le terminal, ouvres-en un autre, et vérifie :

```sh
librifix --version
```

## Lire un premier livre

Crée un dossier `mon_livre`, avec deux fichiers. Le premier s'appelle `chapitre 1.txt` :

```text mon_livre/chapitre 1.txt
L'enfance

Alan Turing naît à Londres le 23 juin 1912.
Il grandit chez des amis de ses parents.
```

Le second s'appelle `chapitre 2.txt` :

```text mon_livre/chapitre 2.txt
Les machines

En 1936, il imagine une machine capable de tout calculer.
```

La première ligne d'un fichier est le titre du chapitre. Ensuite, chaque ligne est un paragraphe. Demande à Librifix ce qu'il en comprend :

```console
$ librifix inspect mon_livre
Livre compris : 2 parties, 3 paragraphes
  chapter-1  L'enfance                                           2 paragraphes
  chapter-2  Les machines                                        1 paragraphe
```

Les noms de gauche, comme `chapter-1`, sont ceux que Librifix donne à chaque partie. Ils sont en anglais, quelle que soit la langue du livre.

## Fabriquer l'epub

Donne le titre, l'auteur et la langue du livre :

```console
$ librifix build mon_livre --title "Alan Turing" --author "Jean Dupont" --lang fr
Livre créé : Alan Turing.epub (NON VÉRIFIÉ, il manque epubcheck)
2 parties, 3 paragraphes
[…]
```

L'epub est dans le dossier où tu te trouves. Librifix retient ce que tu as dit du livre : la prochaine fois, le nom du dossier suffit. Il n'écrase jamais un livre sans que tu le demandes :

```console
$ librifix build mon_livre
Erreur : « Alan Turing.epub » existe déjà. Ajoute --force pour le remplacer, ou choisis une autre place avec --output
```

« Non vérifié » veut dire qu'aucun programme n'a contrôlé que cet epub respecte la norme. Ce contrôle viendra avec une prochaine version.

## Demander de l'aide

- `librifix help` montre les commandes et les pages de ce manuel.
- `librifix help prepare` affiche une page dans le terminal.
- `librifix help inspect` explique une commande.

Sous Linux et macOS, `librifix help prepare | less` permet de lire page par page. La touche `q` permet d'en sortir.

## Et ensuite ?

- [Préparer son livre](prepare.md) : nommer ses fichiers, écrire les titres, les notes et les images.
- [Régler les doutes](doubts.md) : répondre à Librifix quand il hésite.
- [Les fichiers](files.md), [Le texte](text.md), [Les notes](notes.md), [La table des matières](contents.md) : tout ce qu'on peut écrire, sujet par sujet.
- [L'epub](epub.md) : ce que contient le livre fini, et ce qu'on peut y changer.
- [Les images](images.md) : leur taille, leur format et leur poids.
- [Les conventions](conventions.md) : décrire ta propre façon d'écrire.
- [Toutes les commandes](commands.md) : chaque commande et chaque option.
- [En cas de problème](problems.md) : comprendre un message, trouver ce qui ne va pas.
- [Comment ça marche](how.md) : ce que fait Librifix entre tes fichiers et le résultat.
