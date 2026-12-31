# Conventions

A convention describes the way you write: what a footnote, a heading or a file name looks like. It is a small file, which you can keep for all your books.

## The principle

A convention only contains what changes. The rest comes from its **base**:

- what you define wins;
- what you do not define comes from the base, then from the base of that one;
- file names and footnote titles are different: yours **are added** to those of the base.

## Creating one

```console
$ librifix convention new serial
Convention created: ~/.config/librifix/conventions/serial.toml

Open this file and write what changes. Then:
  librifix convention check serial
  librifix inspect my_book --set reader.convention=serial
```

The file contains commented examples. Here, we want chapters called "episode", footnotes `<1>`, and a sign for superscripts:

```toml ~/.config/librifix/conventions/serial.toml
name = "serial"
version = 1
base = "librifix"

[files]
chapter = ["episode {n}"]

[notes]
reference = ["<{n}>"]
start = ["<{n}> {text}"]

[style]
superscript = ["^{text}^"]
```

```console
$ librifix convention check serial
"serial" is well written.
```

A book written this way:

```text radio/Episode 1.txt
The signal

It arrives on the 1^st^ of May<1>.

Notes

<1> At noon.
```

```console
$ librifix inspect radio --set reader.convention=serial
Book understood: 1 part, 1 paragraph, 1 footnote
  chapter-1  The signal                                          1 paragraph, 1 footnote

Info (1)  --verbose to see them
```

To avoid giving it each time, write it in your preferences or in the file of the book. The end of [All the commands](commands.md) explains how.

## Writing a pattern

A pattern is an example, with slots to fill in. Everything else is taken as it is.

- `{n}`: a number, such as 12
- `{roman}`: a Roman numeral, such as IV
- `{superscript}`: a small digit, such as ²
- `{text}`: some text
- `{file}`: the name of a file of the book
- `{caption}`: the caption of an image

For braces, double them: `{{n}}` means "a number between braces". A list can have several patterns, and an empty list, `[]`, turns a setting off.

## All the settings

In the file, the word before the dot is the section: `notes.start` is `start` under `[notes]`.

### Files

- `files.chapter`, `files.preface`…: the names of each kind of part. The complete list is in [Files](files.md).
- `files.division`: the names of the large parts, such as "part {n}".
- `files.notes`: the names of footnote files. The pattern contains `{file}`.
- `files.table-of-contents`, `files.cover`: the table of contents and the cover.
- `order`: the order of the parts, such as `['preface', 'chapter 2']`. It belongs to one book.

### Text

- `text.escape`: the sign that keeps the next one as it is. It is `\`, and `''` turns it off.
- `text.html`: `true` to also understand `<br>`, `<sup>` and `<sub>`.
- `text.html-codes`: `true` replaces codes such as `&amp;` with their character. `false` keeps them as they are.

### Structure

- `structure.title`: `first-line`, the title is the first line. This is the only choice for now.
- `structure.title-separator`: the signs between "Chapter 1" and its title, such as `:`. Your list replaces the original one.
- `structure.untitled`: the parts without a title. These are the names of the `files` settings: `dedication`, `epigraph`, `copyright`...
- `structure.paragraph`: `line`, one line is one paragraph, or `blank-line`, an empty line separates them.
- `structure.chapter`: the sign of a chapter, in a part in a single file.
- `structure.subheading`: the sign of a first-level subheading.
- `structure.subheading-3`, `structure.subheading-4`, `structure.subheading-5`, `structure.subheading-6`: the lower levels.
- `structure.guess-subheading`: `false` to stop guessing headings without a sign.
- `structure.separator`: a break between two scenes.

### Footnotes

- `notes.reference`: the reference in the text.
- `notes.start`: the start of a footnote.
- `notes.reference-order`: `any`, a reference is accepted as soon as its footnote exists, or `sequential`, the first references must also follow each other.
- `notes.placement`: `auto`, the footnotes are found by themselves, `file`, only in a separate file, or `end`, at the end of the text even without proof. `page-bottom` is planned, but not possible yet.
- `notes.heading`: the titles that announce footnotes at the end of a text.
- `notes.divider`: the signs that, repeated, make a line above the footnotes.

### Images and style

- `images.line`: the line of an image. The pattern contains `{file}`.
- `style.italic`, `style.bold`: italics and bold.
- `style.superscript`, `style.subscript`: superscripts and subscripts. They have no sign by default.

## Seeing what applies

`librifix convention show serial` shows each setting, and where it comes from. It is the best way to understand why a sign is recognized, or not.

A typing mistake in the name of a setting is never ignored: Librifix gives the line, and the closest name.
