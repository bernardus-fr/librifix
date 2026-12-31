# Files

The name of a file tells Librifix what it contains, and its folder tells where it goes. This page gives all the names, and the ways to arrange a book.

## What does not matter in a name

Capitals, accents, spaces, hyphens, dots, apostrophes and zeros before a number are ignored. `Chapter 3.txt`, `chapter-03.txt` and `CHAPTER_3.txt` are the same name. Roman numerals work too: `Chapter IV.txt`.

## The parts of a book

Here are all the kinds of parts, in the order Librifix puts them. The word on the left is used in a convention, the names on the right in your files.

- `title-page`: title page
- `also-by`: also by, by the same author
- `copyright`: copyright, copyright page
- `dedication`: dedication
- `epigraph`: epigraph
- `preface`: preface
- `foreword`: foreword
- `introduction`: introduction
- `prologue`: prologue
- `chapter`: chapter 1, ch 1
- `epilogue`: epilogue
- `conclusion`: conclusion
- `afterword`: afterword
- `appendix`: appendix 1, supplement 1
- `chronology`: chronology, timeline
- `glossary`: glossary
- `abbreviations`: abbreviations
- `bibliography`: bibliography, references
- `index`: alphabetical index
- `acknowledgments`: acknowledgments
- `about-author`: about the author
- `other`: other, followed by the name you want, such as "other maps"
- `colophon`: colophon
- `back-cover`: back cover

Three other names are not parts:

- `notes`: notes chapter 1, or notes for the whole book
- `table-of-contents`: table of contents, contents, index
- `cover`: cover, for an image

Be careful: `index` means the table of contents. The index at the end of a book is called `alphabetical index`.

These names are recognized in 26 languages, whatever the language of the book.

## Images

An image can be anywhere in the folder of the book. The one called `cover` becomes the cover. If two images have the same name, the one closest to the text is chosen. Each part can therefore have its own `map.png`.

## A book in several parts

A folder is a part of the book if it has the name of one: `part 1`, `section II`, `book 2`, `volume 3`, `first part`. Other folders, such as `texts`, are only for storage.

```text kingdom/part 1/part 1.txt
The king

It all begins in a small kingdom.
```

```text kingdom/part 1/chapter 1.txt
The crown

It is too big for him.
```

```text kingdom/part 2/chapter 1.txt
The queen

She arrives one morning in March.
```

```console
$ librifix inspect kingdom -v
[…]
Book understood: 4 parts, 3 paragraphs
  part-1              The king                                            1 paragraph
    part-1/chapter-1  The crown                                           1 paragraph
  part-2              Part 2
    part-2/chapter-1  The queen                                           1 paragraph

Info (1)
  part 2  title taken from this name: "Part 2"
```

- `part 1.txt` gives the title of the part and its introduction. Without it, the title is the name of the folder.
- Chapters can start again at 1 in each part, or go on.
- A part can contain others: `book 1/part 1/chapter 1.txt`.

## A part in a single file

A file named like a part can contain its chapters. Each one starts at its name, alone on its line, or at a title written with `#`:

```text novel/part 1.txt
Summer

It is hot.

Chapter 1: The beach

Nobody swims.

Chapter 2
The lighthouse

It has been off for ten years.

# The storm

It lasts three days.
```

```console
$ librifix inspect novel
Book understood: 4 parts, 4 paragraphs
  part-1              Summer                                              1 paragraph
    part-1/chapter-1  Chapter 1: The beach                                1 paragraph
    part-1/chapter-2  Chapter 2 The lighthouse                            1 paragraph
    part-1/chapter    The storm                                           1 paragraph
```

- The title of a chapter can be on the same line as its name, or just below.
- What comes before the first chapter is the title and the introduction of the part.
- If a line "Chapter 2" is only a sentence of your text, put a `\` before it.

A file called `chapter 1` is never split. If it seems to contain another chapter, Librifix tells you.

## Changing the order

The order is that of the list above, then that of the numbers. A [table of contents](contents.md) can change it. The `order` setting wins over everything. It names files or folders:

```console
$ librifix inspect kingdom --set "reader.order=['part 2', 'part 1']"
Book understood: 4 parts, 3 paragraphs
  part-2              Part 2
    part-2/chapter-1  The queen                                           1 paragraph
  part-1              The king                                            1 paragraph
    part-1/chapter-1  The crown                                           1 paragraph

Info (1)  --verbose to see them
```

## Leaving a file out

A `.txt` with an unknown name blocks the book, so that it is not forgotten silently. Rename it, or add it to the `ignore` setting of the `import` module:

```sh
librifix inspect kingdom --set "import.ignore=['draft.txt', 'ideas.txt']"
```

An `.xhtml` page blocks the book too: Librifix cannot read it yet, and its text would be missing. Save it as `.txt`, or add it to `ignore` to make the book without it.

The same goes for a `.md`, `.html`, `.doc`, `.docx`, `.odt`, `.rtf` or `.pdf` named like a part of the book, such as `chapter 3.docx`. If there is also a `chapter 3.txt`, that one is read, and nothing is blocked.

Other files, such as `ideas.odt` or `style.css`, are left out. The option `-v` shows them.

## Adding your own names

If you call your chapters "episode", a convention can teach it to Librifix. The page [Conventions](conventions.md) explains how.
