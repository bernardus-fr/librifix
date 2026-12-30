# The table of contents

It is optional. If you already have one, Librifix uses it to find the headings, the order of the book and its parts, without you marking anything in the text.

## Writing it

Put it in `table of contents.txt`, `contents.txt` or `index.txt`. One line per title, and an indent for what is below:

```text mountain/contents.txt
Table of contents

Preface .................... 3
First part: Going up
    The hut ................ 5
        The night .......... 9
    The pass ............... 14
Second part: Going down
    The valley ............. 30
```

```text mountain/preface.txt
Preface

This book is to be read while walking.
```

```text mountain/chapter 1.txt
The hut

There are two beds left.

The night

You can hear the wind.
```

```text mountain/chapter 2.txt
The pass

The snow is deep.
```

```text mountain/chapter 3.txt
The valley

Everything is green.
```

```console
$ librifix inspect mountain -v
[…]
Book understood: 6 parts, 5 paragraphs, 1 subheading
  preface             Preface                                             1 paragraph
  part-1              First part: Going up
    part-1/chapter-1  The hut                                             2 paragraphs, 1 subheading
    part-1/chapter-2  The pass                                            1 paragraph
  part-2              Second part: Going down
    part-2/chapter-3  The valley                                          1 paragraph

Info (1)
  contents.txt  table of contents read: 7 line(s) found out of 7
```

- **The parts** come from the table: the chapters indented below a title are inside it.
- **"The night"** has become a subheading of the first chapter, without any sign in the text.
- **Page numbers** and dot leaders are ignored.

The table itself does not enter the book.

## How the lines are recognized

A chapter can be mentioned by its name, "Chapter 3", by its title, "The hut", or by both. Capitals, accents and punctuation can change. If the words are different, the line is reported.

The number of spaces of the indent is free, as long as it is the same for the same level.

With a common name, such as "Part 2", the indent is not mandatory. Another name without an indent, such as "Going up", is a doubt: Librifix asks you if it is a part.

## With folders

If your book already has one folder per part, both complete each other: the folder says what the part contains, the table gives its title and its order.

If they contradict each other, Librifix does not choose silently. It shows you a provisional reading and asks you which one is right. The page [Settling doubts](doubts.md) follows an example.

## What is forgotten

A chapter missing from the table stays in the book, next to its neighbour, and this is reported. A line that matches nothing is reported too. No text disappears because of the table.
