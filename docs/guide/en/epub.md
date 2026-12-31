# The EPUB

This page explains what the book made by `librifix build` contains, and what you can change in it.

<!-- use: start -->

## What it contains

The pages are in this order:

- the cover, if you have an image named `cover`;
- the back cover, if you have one;
- a title page, with the author, the title and the publisher. It is made for you, unless you have your own, `title page.txt`;
- the table of contents;
- your texts, one page per chapter;
- the footnotes, one page per chapter that has some.

The table of contents leads to the covers, to all the parts of your book and to the footnotes.

A reference leads to its footnote, and an arrow leads back to the text. A footnote referenced several times has one arrow per reference: `↩a ↩b`.

The same file works on recent readers (EPUB 3) and old ones (EPUB 2). You can open it and correct it in an editor such as Sigil.

## What you say about the book

`--title`, `--author` and `--lang` have their own option. The other fields are written with `--meta`:

```sh
librifix build my_book --meta publisher="My publisher" --meta date=2026-12
librifix build my_book --meta series.name="Lives of scientists" --meta series.volume=2
librifix build my_book --meta contributors="Anne Martin (translator)"
```

- `subtitle`: the subtitle.
- `publisher`: the publisher.
- `date`: `2026`, `2026-12` or `2026-12-27`.
- `isbn`: its last digit is checked.
- `series.name` and `series.volume`: the series, and the number of the volume.
- `contributors`: another person, with their role in brackets, such as `translator`, `illustrator` or `editor`. Repeat it if there are several.
- `subjects`: a subject, to be repeated too.
- `description`, `rights`, `source`: the summary, the rights, the original work.
- `identifier`: the identifier of the book. Without it, the ISBN is used, or a computed identifier that stays the same as long as the title, the author and the language do not change.

An empty value removes a field: `--meta publisher=`.

## Where it is kept

Librifix remembers all this, so that it does not ask again. In a project, it is in its file `librifix.toml`, under `[book]`. For a plain folder, it is in a record stored with the data of Librifix: nothing is written among your texts. If you move this folder, you will have to give this information again.

What comes back in all your books can go in your preferences, `config.toml`: the author, the language, the publisher and the rights.

```toml ~/.config/librifix/config.toml
[book]
authors = ["Jane Smith"]
language = "en"
```

The title is then enough:

```console
$ librifix build my_book --title "Alan Turing" --output "trial.epub"
Book created: trial.epub (NOT CHECKED, epubcheck is missing)
2 parts, 3 paragraphs
[…]
```

## The settings

They are given with `--set epub.`, or under `[options.epub]` in `librifix.toml` or `config.toml`.

- `repeated-notes`: `once` writes a footnote referenced several times only once. `copies` copies it for each reference.
- `note-numbering`: `chapter` numbers the footnotes from 1 in each chapter. `source` keeps your numbers.
- `image-layout`: `alternate` puts the images on the right then on the left, with the text around them. `center` puts them in the middle.
- `default-alt`: the description of an image, for those who cannot see it. `caption` uses its caption, `none` writes nothing, and any other text is used as it is.
- `toc-depth`: how far the table of contents goes. `1` stops at chapters, `2` adds the subheadings, and so on up to `6`.

```sh
librifix build my_book --force --set epub.toc-depth=2 --set epub.image-layout=center
```

## Images

They are copied as they are: Librifix does not reduce them yet. Photos of several megabytes will therefore make a very heavy EPUB. Only JPEG, PNG and GIF are accepted.

## Languages

Librifix writes a few words itself, such as "Table of contents". They are in the language of the book, for 26 languages. If one is missing, it is in English and you are told.
