# Footnotes

A footnote has two pieces: the **reference**, in the text, and the **footnote** itself. They have the same number. Librifix links them if both exist.

## Writing them

The reference is a number in square brackets, `[1]`. The footnote starts a line with the same number:

```text sailor/chapter 1.txt
The harbour

The boat is called *The Foam*[1]. It has two masts[2].

Nobody knows its age[1].

Notes

[1] It was the name of a horse.
[2] The second one was added later.
It comes from another boat.
```

```console
$ librifix inspect sailor --issues
1 question about this book

The footnotes
  1. chapter 1.txt:11  this line is read as part of the last footnote: is it still the footnote?
       a) it is part of the footnote
       b) the footnotes end before it: it is text (possible soon)
       Or, in your files: put a heading above this line if the footnotes are over, such as "## Sources"

To answer: add --answer 1=b, once for each answer. 1.2=b only answers the second case.
Each answer applies to the list obtained with the previous ones. Nothing is saved: keep the
command.
```

- Footnote 1 is referenced twice, but written only once.
- Footnote 2 has two paragraphs: a footnote goes on until the next one. As it is the last one and the only one like this, Librifix checks with you that this line is really part of it.

A number without a footnote, as in "in [1954]", remains text.

**A missing sign**, as in `[2` or `2]`, gives a question if everything else agrees: footnote 2 exists and nothing references it, or a footnote 2 is missing right between 1 and 3. Until you answer, the text stays as it is.

## Where to put them

Librifix finds the footnotes in one of these places, without any setting:

- **At the end of the chapter**, as above. A line "Notes", a line `---` or a line `* * *` announces them. With nothing above, they are read if they are all referenced, and this is to be checked.
- **In a separate file**: `notes chapter 1.txt` for `chapter 1.txt`.
- **For a whole part**: `notes part 1.txt`, or the end of `part 1.txt`.
- **For the whole book**: `notes.txt`.

If a chapter has a footnote file, this file wins: footnotes at the end of the text stay there, and this is reported.

## Footnotes for several chapters

If each number exists only once, each footnote goes to the chapter that references it. If the numbers start again at 1, say whose they are:

```text islands/chapter 1.txt
The first island

It is deserted[1].
```

```text islands/chapter 2.txt
The second island

There is a lighthouse[1].
```

```text islands/notes.txt
Chapter 1
[1] Since 1850.

Chapter 2
[1] It is off.
```

```console
$ librifix inspect islands -v
[…]
Book understood: 2 parts, 2 paragraphs, 2 footnotes
  chapter-1  The first island                                    1 paragraph, 1 footnote
  chapter-2  The second island                                   1 paragraph, 1 footnote

Info (2)
  notes.txt  2 footnote(s) shared out between 2 part(s)
  notes.txt:1  2 line(s) such as "Chapter 1" above the footnotes were only used to share them out
```

The title of the chapter also works above the footnotes, such as "The first island". In a book in parts, add "Part 1".

If this line says something other than the title of the chapter, such as "Chapter 1: Memories of London", it stays in the book, above these footnotes.

Without these titles, Librifix only shares out the footnotes if everything matches. Otherwise it stops and says so: a link to the wrong footnote would go unnoticed.

## Ending the footnotes

A bibliography can follow the footnotes. A known title, such as "Bibliography", or a heading written with `##` ends them.

## With other signs

Two conventions are ready:

- `braces`: `{1}` in the text and before the footnote.
- `parentheses`: `(1)` in the text, `1)` before the footnote.

A parenthesis is also used for other things, such as "(1954)" or "5 (2)". With `parentheses`, the references must therefore follow the numbering. A number that comes too early remains text, and this is to be checked.

```text old/chapter 1.txt
An old book

In (1954), he leaves (1). He comes back (2) alone.

1) On foot.
2) By train.
```

```console
$ librifix inspect old --set reader.convention=parentheses
Book understood: 1 part, 1 paragraph, 2 footnotes
  chapter-1  An old book                                         1 paragraph, 2 footnotes

To check (1)
  chapter 1.txt:5  2 line(s) read as footnotes, because they are all referenced above

Info (1)  --verbose to see them

Add --issues to see how to settle these points.
```

For other signs, create your own [convention](conventions.md).

## What Librifix does not do yet

Footnotes at the bottom of a page, in the middle of the text, and those marked `*` or `a` are not recognized.
