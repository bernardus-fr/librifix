# When something goes wrong

## Understanding a message

A message says where the problem is, then what is wrong. `chapter 3.txt:41` means "line 41 of the file `chapter 3.txt`".

- **To fix**: no book can be made as long as it is there.
- **To check**: Librifix hesitates, and has chosen a provisional reading.
- **Info**: it is done, and it is certain. The `-v` option shows them.

To know what to do, add `--issues`. The page [Settling doubts](doubts.md) explains the rest.

## The most common cases

**"unknown file name"**: Librifix does not know what this file contains. If it looks like a known name, such as `chaptire 3.txt`, Librifix suggests it. Rename it, or ask to ignore it. Take this book:

```text trial/chapter 1.txt
A title

One word[1] and another[2].

[1] A single footnote.
```

```text trial/ideas.txt
Some loose ideas.
```

```console
$ librifix inspect trial --set "import.ignore=['ideas.txt']" -v
[…]
Book understood: 1 part, 1 paragraph, 1 footnote
  chapter-1  A title                                             1 paragraph, 1 footnote

To check (1)
  chapter 1.txt:5  1 line(s) read as footnotes, because they are all referenced above

Info (2)
  ideas.txt  ignored, as requested
  chapter 1.txt  1 number(s) written like a reference, without a matching footnote: [2]

Add --issues to see how to settle these points.
```

**A footnote stays in the text.** This is what happens here to `[2]`: no footnote has this number. Check that it exists, and that it is written the same way as its reference.

**My headings are not recognized.** Put `##` before them. Without a sign, Librifix guesses them from their place and their length, and may be wrong.

**A paragraph is taken for a heading.** Answer "it is an ordinary paragraph" with `--answer`. To stop guessing in the whole book:

```sh
librifix inspect trial --set reader.structure.guess-subheading=false
```

**Accented letters are damaged.** The file is not in UTF-8. Librifix guesses old encodings and reports it. Giving the language of the book helps, especially for Central Europe: `--lang pl`. The best is to save the file again as UTF-8.

**Each line becomes a paragraph.** Your text is cut into short lines, as in a printed book. If an empty line separates the paragraphs, try:

```sh
librifix inspect trial --set reader.structure.paragraph=blank-line
```

**A chapter is not in its place.** Compare the name of the file and the table of contents. If they contradict each other, Librifix asks you.

## Looking further

The `-d` option shows each decision of the program and its reason: the role of each file, where each heading comes from, why footnotes are accepted. There are many lines, so it is better to keep them in a file:

```sh
librifix inspect trial -d 2> log.txt
```

These messages are in French. The text of your book is not in this file, except the beginning of a few lines, such as the headings of the table of contents.

## The exit code

A script can know how the command ended:

- `0`: done. There may be points left to check.
- `1`: failure, or a problem blocks the book.
- `2`: the command or a setting is wrong.

## Reporting a defect

If Librifix is wrong or stops without an explanation, write it on [the page of the project](https://github.com/bernardus-fr/librifix/issues). Give the command you typed, the result of `librifix --version`, and the log obtained with `-d`. Read it first: it contains the names of your files and the beginning of a few lines.
