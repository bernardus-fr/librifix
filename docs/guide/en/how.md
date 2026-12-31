# How it works

This page explains what Librifix does between your files and the result. You do not need it to use the program.

## The path of a book

A book goes through a **pipeline** of modules. Each one does a single thing, and gives its result to the next:

```text
your files  →  import  →  reader  →  the book understood  →  images  →  epub  →  the finished book
```

- `import` reads the files and returns their lines. It deals with encodings and line endings, but does not try to understand.
- `reader` applies the convention. It is the one that knows that `[1]` is a footnote and `##` a heading.

- `images` reduces images that are too large and makes them lighter, on a copy.
- `epub` makes the book. It no longer knows how you write your footnotes: it receives a book already understood.

`inspect` stops after `reader`, `build` goes all the way. Other modules will come, to correct old texts.

Between the modules, the **core** makes everyone work. It does not know what a footnote is: it prepares the settings, runs each module, sorts the questions and shows the result.

The last check of `reader` compares each line of your files with the book. If a line is missing, it puts it back after the line before it and asks you to check that place. If it cannot tell where to put it, the book is blocked.

## How reader understands a book

1. **It sorts the files**, from their name and their folder.
2. **It separates** the title, the text and the footnotes of each chapter.
3. **It looks at the whole book** to find your habits: do your paragraphs start with an indent? Do your headings?
4. **It reads the table of contents**, if there is one, and compares it with the files.
5. **It reads the text** line by line: headings, images, breaks, paragraphs.
6. **It links the references** to their footnotes.

The `-d` option shows each of these decisions, with its reason.

## When it is not sure

Librifix follows four rules:

- **Your files never change.** An answer is laid on top of them, at the time of reading.
- **Nothing disappears silently.** Everything that is removed or ignored is reported.
- **When in doubt, the text stays as it is**, and you are told.
- **A failure is announced as a failure.**

When you give an answer, the whole book is read again with it. Librifix then compares both readings: this is how `--preview` knows the consequences.

## The same book, every time

The same files and the same settings always give the same result, on every system. Librifix sends nothing over the internet.

## Going further

The code and the design documents are on [the page of the project](https://github.com/bernardus-fr/librifix).
