# L'epub

Cette page explique ce que contient le livre fabriqué par `librifix build`, et ce que tu peux y changer.

<!-- use: start -->

## Ce qu'il contient

Les pages sont dans cet ordre :

- la couverture, si tu as une image nommée `couverture` ;
- la quatrième de couverture, si tu en as une ;
- une page de garde, avec l'auteur, le titre et l'éditeur. Elle est fabriquée, sauf si tu as la tienne, `page de garde.txt` ;
- la table des matières ;
- tes textes, une page par chapitre ;
- les notes, une page par chapitre qui en a.

La table des matières mène aux couvertures, à toutes les parties de ton livre et aux notes.

Un appel de note mène à sa note, et une flèche ramène au texte. Une note appelée plusieurs fois a une flèche par appel : `↩a ↩b`.

Le même fichier sert aux liseuses récentes (EPUB 3) et aux anciennes (EPUB 2). Tu peux l'ouvrir et le corriger dans un éditeur comme Sigil.

## Ce qu'on dit du livre

`--title`, `--author` et `--lang` ont leur propre option. Les autres champs s'écrivent avec `--meta` :

```sh
librifix build mon_livre --meta publisher="Mon éditeur" --meta date=2026-12
librifix build mon_livre --meta series.name="Vies de savants" --meta series.volume=2
librifix build mon_livre --meta contributors="Anne Martin (translator)"
```

- `subtitle` : le sous-titre.
- `publisher` : l'éditeur.
- `date` : `2026`, `2026-12` ou `2026-12-27`.
- `isbn` : son dernier chiffre est contrôlé.
- `series.name` et `series.volume` : la série, et le numéro du tome.
- `contributors` : une autre personne, avec son rôle en anglais entre parenthèses, comme `translator`, `illustrator` ou `editor`. À répéter s'il y en a plusieurs.
- `subjects` : un sujet, à répéter aussi.
- `description`, `rights`, `source` : le résumé, les droits, l'ouvrage d'origine.
- `identifier` : l'identifiant du livre. Sans lui, c'est l'ISBN, ou un identifiant calculé qui reste le même tant que le titre, l'auteur et la langue ne changent pas.

Une valeur vide retire un champ : `--meta publisher=`.

## Où c'est gardé

Librifix retient tout cela, pour ne pas te le redemander. Dans un projet, c'est dans son fichier `librifix.toml`, sous `[book]`. Pour un simple dossier, c'est dans une fiche rangée avec les données de Librifix : rien n'est écrit au milieu de tes textes. Si tu déplaces ce dossier, il faudra redonner ces informations.

Ce qui revient dans tous tes livres peut aller dans tes préférences, `config.toml` : l'auteur, la langue, l'éditeur et les droits.

```toml ~/.config/librifix/config.toml
[book]
authors = ["Jean Dupont"]
language = "fr"
```

Le titre suffit alors :

```console
$ librifix build mon_livre --title "Alan Turing" --output "essai.epub"
Livre créé : essai.epub (NON VÉRIFIÉ, il manque epubcheck)
2 parties, 3 paragraphes
[…]
```

## Les réglages

Ils se donnent avec `--set epub.`, ou sous `[options.epub]` dans `librifix.toml` ou `config.toml`.

- `repeated-notes` : `once` écrit une seule fois une note appelée plusieurs fois. `copies` la recopie pour chaque appel.
- `note-numbering` : `chapter` numérote les notes à partir de 1 dans chaque chapitre. `source` garde tes numéros.
- `image-layout` : `alternate` met les images à droite puis à gauche, avec le texte autour. `center` les met au centre.
- `default-alt` : la description d'une image, pour ceux qui ne la voient pas. `caption` reprend sa légende, `none` n'écrit rien, et tout autre texte est utilisé tel quel.
- `toc-depth` : jusqu'où va la table des matières. `1` s'arrête aux chapitres, `2` ajoute les intertitres, et ainsi de suite jusqu'à `6`.

```sh
librifix build mon_livre --force --set epub.toc-depth=2 --set epub.image-layout=center
```

## Les images

Elles sont copiées telles quelles : Librifix ne les réduit pas encore. Des photos de plusieurs mégaoctets feront donc un epub très lourd. Seuls les formats JPEG, PNG et GIF sont acceptés.

## Les langues

Librifix écrit quelques mots lui-même, comme « Table des matières ». Ils sont dans la langue du livre, pour 26 langues. S'il en manque un, il est en anglais et c'est signalé.
