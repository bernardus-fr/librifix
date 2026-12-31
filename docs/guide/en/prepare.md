# Preparing your book

This page starts from a text and ends with a folder Librifix understands. There is little to write on top of your text.

## 1. Having plain text

Librifix reads `.txt` files. In a word processor, choose **Save as**, then **Text** or **Plain text**, with the **UTF-8** encoding if you are asked.

A `.txt` file keeps neither italics, nor bold, nor images. They are written another way, as you will see below.

The `.odt`, `.docx` and `.pdf` formats are not read. Librifix tells you, and stops if one of them is named like a chapter.

## 2. Making a folder

Put your whole book in one folder. Work on a copy if you can: Librifix modifies nothing, but you will make corrections.

## 3. Splitting, or not

There are three ways to arrange your text. Choose the one you like.

**One file per chapter.** This is the simplest:

```text
my_book/
    preface.txt
    chapter 1.txt
    chapter 2.txt
```

**One folder per part**, if your book has several. Chapters may start again at 1:

```text
my_book/
    introduction.txt
    part 1/
        part 1.txt          the title of the part, optional
        chapter 1.txt
        chapter 2.txt
    part 2/
        chapter 1.txt
```

**One file per part**, with all its chapters inside. Write "Chapter 1", "Chapter 2" alone on their line: Librifix splits the file there.

```text
my_book/
    part 1.txt
    part 2.txt
```

## 4. Naming the files

The name tells Librifix what the file contains. Capitals, accents, spaces and hyphens do not matter: `Chapter 1.txt`, `chapter1.txt` and `CHAPTER_01.txt` are the same name.

The most useful names:

- `chapter 1`, `chapter 2`…
- `title page`, `dedication`, `preface`, `foreword`, `introduction`, `prologue`
- `epilogue`, `conclusion`, `afterword`, `appendix 1`, `acknowledgments`, `bibliography`
- `notes chapter 1`: the footnotes of this chapter
- `table of contents`, `contents` or `index`: the table of contents, if you have one
- `cover.jpg`: the cover image

They are recognized in 26 languages. Librifix puts them in the usual order of a book by itself. The complete list is in [Files](files.md).

## 5. Writing the text

- **The title** is the first line of the file.
- **A paragraph** is one line. Empty lines do not count.
- **A subheading** is written with `##` before it, or `###` for a lower level.
- **Italics** are written `*like this*`, and bold `**like that**`.
- **A break** between two scenes is a line `* * *`.

If a sign must stay as it is, put a `\` before it: `\*` remains a star.

## 6. Writing the footnotes

In the text, put the number of the footnote in square brackets: `[1]`. The footnote is written with the same number, in one of these places:

- at the end of the chapter, under a line "Notes";
- in a separate file, such as `notes chapter 1.txt`;
- in a single file `notes.txt`, for the whole book.

A footnote can be referenced several times.

## 7. Placing the images

Put the image in the folder, and write its name alone on a line, where you want it. To give it a caption, add a colon: `london.jpg: London in 1912`.

`.jpg`, `.png` and `.gif` images are accepted.

## 8. Checking

Here is a small complete book, which you can copy. First `preface.txt`:

```text journey/preface.txt
Preface

This book tells of a journey of *three days*.
```

Then `chapter 1.txt`, with a subheading, an image and a footnote:

```text journey/chapter 1.txt
The departure

## The station

The train leaves at six o'clock[1].

station.jpg: The station in the morning

* * *

Nobody sleeps.

Notes

[1] There were two a day.
```

And `chapter 2.txt`:

```text journey/chapter 2.txt
The arrival

The sea is **already** there.
```

You also need an image called `station.jpg`. See what Librifix understands:

<!-- file: journey/station.jpg -->

```console
$ librifix inspect journey -v
[…]
Book understood: 3 parts, 4 paragraphs, 1 subheading, 1 image, 1 footnote
  preface    Preface                                             1 paragraph
  chapter-1  The departure                                       2 paragraphs, 1 subheading, 1 image, 1 footnote
  chapter-2  The arrival                                         1 paragraph

Info (1)
  chapter 1.txt:15  1 footnote(s) read at the end of this text
```

Count your chapters, your footnotes and your images. If some are missing, the page [When something goes wrong](problems.md) helps you find out why. The `-v` option shows everything, even what is fine. It first writes a few `INFO` lines, replaced here by `[…]`: they say what the program does, step by step.

When something is to be checked, read [Settling doubts](doubts.md).

## If you write another way

Your footnotes are written `{1}` or `(1)`? No need to start all over again. A **convention** describes the way you write, and two are ready:

```sh
librifix inspect journey --set reader.convention=braces
librifix inspect journey --set reader.convention=parentheses
```

To describe your own, read [Conventions](conventions.md).
