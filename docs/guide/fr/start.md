# Commencer

Librifix est un programme qu'on utilise dans un terminal. Tu lui donnes un dossier de textes, et il comprend comment ton livre est fait : ses chapitres, ses titres, ses notes, ses images.

**Cette version ne fabrique pas encore d'epub.** Elle lit ton livre, montre ce qu'elle a compris et dit ce qui lui paraît douteux. Pour fabriquer un livre aujourd'hui, sers-toi de [la version 1.3](https://github.com/bernardus-fr/librifix/tree/v1.3).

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

## Demander de l'aide

- `librifix help` montre les commandes et les pages de ce manuel.
- `librifix help prepare` affiche une page dans le terminal.
- `librifix help inspect` explique une commande.

Sous Linux et macOS, `librifix help prepare | less` permet de lire page par page. La touche `q` permet d'en sortir.

## Et ensuite ?

- [Préparer son livre](prepare.md) : nommer ses fichiers, écrire les titres, les notes et les images.
- [Régler les doutes](doubts.md) : répondre à Librifix quand il hésite.
- [Les fichiers](files.md), [Le texte](text.md), [Les notes](notes.md), [La table des matières](contents.md) : tout ce qu'on peut écrire, sujet par sujet.
- [Les conventions](conventions.md) : décrire ta propre façon d'écrire.
- [Toutes les commandes](commands.md) : chaque commande et chaque option.
- [En cas de problème](problems.md) : comprendre un message, trouver ce qui ne va pas.
- [Comment ça marche](how.md) : ce que fait Librifix entre tes fichiers et le résultat.
