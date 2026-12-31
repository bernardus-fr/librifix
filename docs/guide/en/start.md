# Getting started

Librifix is a program you use in a terminal. You give it a folder of texts, it understands how your book is made, with its chapters, its headings, its footnotes and its images, then it makes an EPUB.

**This version is still under construction.** The EPUB it makes is not checked automatically. [Version 1.3](https://github.com/bernardus-fr/librifix/tree/v1.3) is still the stable version.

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

## Making the EPUB

Give the title, the author and the language of the book:

```console
$ librifix build my_book --title "Alan Turing" --author "Jane Smith" --lang en
Book created: Alan Turing.epub (NOT CHECKED, epubcheck is missing)
2 parts, 3 paragraphs
[…]
```

The EPUB is in the folder where you are. Librifix remembers what you said about the book: next time, the name of the folder is enough. It never overwrites a book unless you ask:

```console
$ librifix build my_book
Error: "Alan Turing.epub" already exists. Add --force to replace it, or choose another place with --output
```

"Not checked" means that no program has verified that this EPUB follows the standard. This check will come with a later version.

## Asking for help

- `librifix help` shows the commands and the pages of this manual.
- `librifix help prepare` shows a page in the terminal.
- `librifix help inspect` explains a command.

On Linux and macOS, `librifix help prepare | less` lets you read page by page. Press `q` to leave.

## What next?

- [Preparing your book](prepare.md): naming your files, writing headings, footnotes and images.
- [Settling doubts](doubts.md): answering Librifix when it hesitates.
- [Files](files.md), [The text](text.md), [Footnotes](notes.md), [The table of contents](contents.md): everything you can write, topic by topic.
- [The EPUB](epub.md): what the finished book contains, and what you can change in it.
- [Images](images.md): their size, format and weight.
- [Conventions](conventions.md): describing your own way of writing.
- [All the commands](commands.md): each command and each option.
- [When something goes wrong](problems.md): understanding a message, finding what is wrong.
- [How it works](how.md): what Librifix does between your files and the result.
