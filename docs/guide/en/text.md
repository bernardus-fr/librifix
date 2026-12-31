# The text

Your text remains text. This page shows the little you have to add, and what Librifix guesses by itself.

## A complete chapter

```text garden/chapter 1.txt
Chapter 1
The garden

## The morning

It is *still* dark. The door is **locked**.

plan.png: The garden in 1912

### The greenhouse

Three panes are broken.

* * *

In the evening, everything is \*calm\*.
```

<!-- file: garden/plan.png -->

```console
$ librifix inspect garden
Book understood: 1 part, 3 paragraphs, 2 subheadings, 1 image
  chapter-1  Chapter 1 The garden                                3 paragraphs, 2 subheadings, 1 image
```

## The title

It is the first line written in the file. If it only gives the name of the chapter, such as "Chapter 1", a short line just below is part of it.

- An image above the title stays an image.
- If this line looks like a paragraph, Librifix asks you whether it is a title. A `#` in front removes the doubt.
- A dedication, an epigraph, a copyright page and a colophon have no title: everything is text, except a line such as "Dedication" or `# To my mother`.

## Paragraphs

One line is one paragraph. Empty lines change nothing.

Some texts are cut into short lines, as in a printed book, and separate the paragraphs with an empty line. This setting joins the lines again:

```sh
librifix inspect garden --set reader.structure.paragraph=blank-line
```

## Subheadings

There are two ways to write them.

**With a sign**: `##` for the first level, then `###`, up to `######`. A space must follow.

**Without a sign**, by indenting the line. Librifix looks at the whole book and follows your habit: the smallest indent is the first level, the next one the second.

```text indent/chapter 1.txt
The garden

    The morning

It is still dark, and the door has been locked since the evening of the day before.

    Noon

The sun passes over the wall, and everyone is looking for a little bit of shade.

    The evening

We bring the chairs inside, we count the glasses, and we switch off all the lamps.
```

```console
$ librifix inspect indent -v
[…]
Book understood: 1 part, 3 paragraphs, 3 subheadings
  chapter-1  The garden                                          3 paragraphs, 3 subheadings

Info (4)
  short lines indented by 4 space(s) are level 2 headings: 3
  chapter 1.txt:3  level 2 heading, recognized by its indent: "The morning"
  chapter 1.txt:7  level 2 heading, recognized by its indent: "Noon"
  chapter 1.txt:11  level 2 heading, recognized by its indent: "The evening"
```

A short line, just before a long paragraph, can also be guessed as a heading. This is always reported. To stop guessing:

```sh
librifix inspect garden --set reader.structure.guess-subheading=false
```

## Italics and bold

- `*a word*` is in italics, `**a word**` in bold.
- The sign touches the word. `3 * 4 * 5` therefore remains a multiplication.
- A sign that is never closed stays in the text.
- `<em>`, `<i>`, `<strong>` and `<b>` are also understood.

There is no sign for superscripts and subscripts, as in "m²". A [convention](conventions.md) can give them one.

## A break between two scenes

It is a line that only contains `* * *`, `***` or `⁂`.

## Keeping a sign as it is

Put a `\` before it: `\*` gives a star, `\[1]` gives "[1]", and `\Chapter 2` at the start of a line remains a sentence.

## Images

Write the name of the image alone on its line. A colon separates it from its caption: `plan.png: The garden in 1912`. The caption can contain italics or a footnote.

If the image does not exist, the line stays in the text and this is reported. "Open plan.png" is a sentence, not an image.

## HTML

Common codes become their character: `&amp;` gives `&`, `&nbsp;` a non-breaking space, and `&#233;` an `é`. If your book is about HTML, put a `\` before the code to keep it, or write `text.html-codes = false` in your convention.

Other HTML tags stay as they are, and Librifix tells you how many it saw. To make it also understand `<br>`, `<sup>` and `<sub>`:

```sh
librifix inspect garden --set reader.text.html=true
```

## What Librifix does not do yet

Lists, verse, tables and links remain ordinary paragraphs. The typography is never changed: quotation marks and spaces are those you wrote.
