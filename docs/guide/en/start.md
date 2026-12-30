# Getting started

Librifix is a program you use in a terminal. You give it a folder of texts, and it understands how your book is made: its chapters, its headings, its footnotes, its images.

**This version does not make an EPUB yet.** It reads your book, shows what it understood and says what looks doubtful. To make a book today, use [version 1.3](https://github.com/bernardus-fr/librifix/tree/v1.3).

Your files are never modified: Librifix only reads them.

## Installing

There is no ready-made version yet. First install [Rust](https://www.rust-lang.org/tools/install), then type:

```sh
git clone --branch v2 https://github.com/bernardus-fr/librifix
cd librifix
cargo install --path crates/librifix-cli
```

Close the terminal, open another one, and check:

```sh
librifix --version
```

## Reading a first book

Create a folder `my_book`, with two files. The first one is called `chapter 1.txt`:

```text my_book/chapter 1.txt
Childhood

Alan Turing was born in London on 23 June 1912.
He grew up with friends of his parents.
```

The second one is called `chapter 2.txt`:

```text my_book/chapter 2.txt
The machines

In 1936, he imagined a machine able to compute anything.
```

The first line of a file is the title of the chapter. After that, each line is a paragraph. Ask Librifix what it understands:

```console
$ librifix inspect my_book
Book understood: 2 parts, 3 paragraphs
  chapter-1  Childhood                                           2 paragraphs
  chapter-2  The machines                                        1 paragraph
```

The names on the left, such as `chapter-1`, are those Librifix gives to each part. They are in English, whatever the language of the book.

## Asking for help

- `librifix help` shows the commands and the pages of this manual.
- `librifix help prepare` shows a page in the terminal.
- `librifix help inspect` explains a command.

On Linux and macOS, `librifix help prepare | less` lets you read page by page. Press `q` to leave.

## What next?

- [Preparing your book](prepare.md): naming your files, writing headings, footnotes and images.
- [Settling doubts](doubts.md): answering Librifix when it hesitates.
- [Files](files.md), [The text](text.md), [Footnotes](notes.md), [The table of contents](contents.md): everything you can write, topic by topic.
- [Conventions](conventions.md): describing your own way of writing.
- [All the commands](commands.md): each command and each option.
- [When something goes wrong](problems.md): understanding a message, finding what is wrong.
- [How it works](how.md): what Librifix does between your files and the result.
