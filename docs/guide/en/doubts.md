# Settling doubts

When Librifix hesitates, it does not choose silently. It reads your book as well as it can, and asks you a question. This page follows a book from beginning to end.

## The book

It has two parts, a table of contents, and a few defects. The first part contains two chapters:

```text turing/part 1/chapter 1.txt
Childhood

portrait.jpg

Alan Turing was born in London.
```

```text turing/part 1/chapter 2.txt
Bletchley

He works on secret messages.
```

The second one only has one:

```text turing/part 2/chapter 1.txt
Manchester

He programs one of the first computers.
```

One file has a name Librifix does not know:

```text turing/end.txt
After him

A prize is named after him.
```

And the table of contents puts "Bletchley" in the second part:

```text turing/index.txt
Part 1: The beginning
  Childhood
Part 2: The war and after
  Bletchley
  Manchester
```

## 1. Seeing the questions

`--issues` lists everything that is doubtful, with the possible answers:

```console
$ librifix inspect turing --issues
3 questions about this book, 1 of them blocking

What is missing
  1. part 1/chapter 1.txt:3  image "portrait.jpg" not found, the line was left in the text
       a) leave it in the text
       b) remove this line from the book
       Or, in your files: add the image next to the text, or correct its name in this line

The structure of the book
  2. [blocking] end.txt  unknown file name
       a) choose the right part of the book: to write after a colon, such as a:chapter 3
       b) leave it out of the book
       Or, in your files: rename it, for example "chapter 3.txt", or add it to the "ignore" list of the import module
  3. part 1/chapter 2.txt  index.txt puts this text under "Part 2: The war and after", but it is stored somewhere else
       a) follow the files
       b) follow index.txt
       Or, in your files: move the text, or correct index.txt

To answer: add --answer 1=b, once for each answer. 1.2=b only answers the second case.
Each answer applies to the list obtained with the previous ones. Nothing is saved: keep the
command.
```

- The questions are grouped by topic: what is missing, the structure, the footnotes, the text. Answer in this order, because an answer about the structure can make others go away.
- `[blocking]` means that no book can be made without an answer. Elsewhere, Librifix has a provisional reading: it is answer `a`.
- Below the answers, a line says how to correct your files, if you prefer.

## 2. Seeing what an answer would change

`--preview` tries each answer to a question, without keeping any:

```console
$ librifix inspect turing --preview 3
The structure of the book
  3. part 1/chapter 2.txt  index.txt puts this text under "Part 2: The war and after", but it is stored somewhere else
       a) follow the files
            · the book does not change
            · 2 questions left
       b) follow index.txt
            · "Bletchley": from "Part 1: The beginning" to "Part 2: The war and after"
            · 2 questions left
       Or, in your files: move the text, or correct index.txt

Nothing is chosen yet. To answer, replace --preview with --answer, such as --answer 3=b.
```

For an answer that needs a text, write it after a colon. Here, `end.txt` would be an epilogue:

```console
$ librifix inspect turing --preview "2=a:epilogue"
The structure of the book
  2. [blocking] end.txt  unknown file name
       a) choose the right part of the book: to write after a colon, such as a:chapter 3
            · enters the book: "After him"
            · +1 paragraph
            · nothing blocks any more
            · 2 questions left
       b) leave it out of the book
       Or, in your files: rename it, for example "chapter 3.txt", or add it to the "ignore" list of the import module

Nothing is chosen yet. To answer, replace --preview with --answer, such as --answer 2=b.
```

The quotation marks are necessary as soon as the text contains a space. Elsewhere, they do no harm.

## 3. Answering

`--answer` answers, and reads the book again with your answer:

```console
$ librifix inspect turing --answer "2=a:epilogue"
Book understood: 6 parts, 5 paragraphs
  part-1              Part 1: The beginning
    part-1/chapter-1  Childhood                                           2 paragraphs
    part-1/chapter-2  Bletchley                                           1 paragraph
  part-2              Part 2: The war and after
    part-2/chapter-1  Manchester                                          1 paragraph
  epilogue            After him                                           1 paragraph

Your answers (1)
  end.txt  unknown file name
    → choose the right part of the book : epilogue

To check (2)
  part 1/chapter 2.txt  index.txt puts this text under "Part 2: The war and after", but it is stored somewhere else
  part 1/chapter 1.txt:3  image "portrait.jpg" not found, the line was left in the text

Info (1)  --verbose to see them

Add --issues to see how to settle these points.
```

To answer several questions, add the answers one after the other. **Each one applies to the list obtained with the previous ones**: once a question is settled, the next ones change number. The safest way is to add one answer at a time, then look at the list:

```console
$ librifix inspect turing --answer "2=a:epilogue" --answer 1=b --issues
Your answers (2)
  end.txt  unknown file name
    → choose the right part of the book : epilogue
  part 1/chapter 1.txt:3  image "portrait.jpg" not found, the line was left in the text
    → remove this line from the book

1 question about this book

The structure of the book
  1. part 1/chapter 2.txt  index.txt puts this text under "Part 2: The war and after", but it is stored somewhere else
       a) follow the files
       b) follow index.txt
       Or, in your files: move the text, or correct index.txt

To answer: add --answer 1=b, once for each answer. 1.2=b only answers the second case.
Each answer applies to the list obtained with the previous ones. Nothing is saved: keep the
command.
```

"Bletchley" is now question 1. Let us follow the table of contents:

```console
$ librifix inspect turing --answer "2=a:epilogue" --answer 1=b --answer 1=b
Book understood: 6 parts, 4 paragraphs
  part-1              Part 1: The beginning
    part-1/chapter-1  Childhood                                           1 paragraph
  part-2              Part 2: The war and after
    part-2/chapter-2  Bletchley                                           1 paragraph
    part-2/chapter-1  Manchester                                          1 paragraph
  epilogue            After him                                           1 paragraph

Your answers (3)
  end.txt  unknown file name
    → choose the right part of the book : epilogue
  part 1/chapter 1.txt:3  image "portrait.jpg" not found, the line was left in the text
    → remove this line from the book
  part 1/chapter 2.txt  index.txt puts this text under "Part 2: The war and after", but it is stored somewhere else
    → follow index.txt

Info (1)  --verbose to see them
```

There is no question left, and your files have not changed.

## Keeping your answers

**Librifix does not save them yet.** Keep the command in a file, or correct your texts as the list suggests. An answer marked "(possible soon)" cannot be given yet: you have to correct your files.

## Several cases at once

Similar doubts make a single question. If there are three under question 4, `4=b` answers all three, and `4.2=b` only the second one.
