# All the commands

There are four commands: `build`, `inspect`, `convention` and `help`. The examples use the book `journey`, from the page [Preparing your book](prepare.md).

<!-- use: prepare -->

## build

`librifix build FOLDER` makes an EPUB. The title and the language are mandatory, but only the first time:

```sh
librifix build journey --title "A journey" --author "Jane Smith" --lang en
```

Its options:

- `--title TITLE`: the title of the book.
- `--author NAME`: an author. Write it as many times as there are authors.
- `--lang CODE`: the language of the book, such as `en` or `pt-BR`.
- `--meta FIELD=VALUE`: everything else, such as `publisher` or `date`. The list is in [The EPUB](epub.md).
- `--output PATH`: the file or folder where the book goes. Otherwise, it goes in the `output` folder of a project, or where you are.
- `--force`: replaces a book that already exists. In the `output` folder of a project, it is not needed.
- `--answer` and `--set`: as for `inspect`, below. Answers are not kept yet: you have to give them each time.

What is to be checked does not prevent the book from being made. What blocks does.

## inspect

`librifix inspect FOLDER` reads a book and shows what is understood. Nothing is written in the folder.

```console
$ librifix inspect journey
Book understood: 3 parts, 4 paragraphs, 1 subheading, 1 image, 1 footnote
  preface    Preface                                             1 paragraph
  chapter-1  The departure                                       2 paragraphs, 1 subheading, 1 image, 1 footnote
  chapter-2  The arrival                                         1 paragraph

Info (1)  --verbose to see them
```

Its options:

- `--issues`: lists the questions of Librifix, with the possible answers.
- `--preview QUESTION`: shows what each answer to a question would change. `4` tries them all, `4.2` only looks at the second case, and `4=b` only tries this answer.
- `--answer QUESTION=ANSWER`: answers, as in `4=b`. Write it as many times as there are answers.
- `--set MODULE.SETTING=VALUE`: changes a setting for this time only. It can also be written several times.
- `--lang CODE`: gives the language of the book, such as `fr` or `pl`. It helps to read old files that are not in UTF-8.

The first three are explained on an example in [Settling doubts](doubts.md).

With `--set`, `reader` is the module that understands the text, and `import` the one that reads the files. Here, no heading is guessed any more, and the preface is left out:

```console
$ librifix inspect journey --set reader.structure.guess-subheading=false --set "import.ignore=['preface.txt']"
Book understood: 2 parts, 3 paragraphs, 1 subheading, 1 image, 1 footnote
  chapter-1  The departure                                       2 paragraphs, 1 subheading, 1 image, 1 footnote
  chapter-2  The arrival                                         1 paragraph

Info (2)  --verbose to see them
```

## convention

A convention describes a way of writing: what a footnote, a heading or a file name looks like. It only contains what changes, the rest comes from its base.

### convention list

Lists the conventions provided and yours:

```console
$ librifix convention list
Conventions provided
  braces       based on librifix
  file-names
  librifix     based on file-names, used if you do not choose one
  parentheses  based on librifix

You do not have a convention of your own yet. To create one: librifix convention new my-convention
It will be in ~/.config/librifix/conventions
```

### convention new

`librifix convention new NAME` creates a convention of your own. The file is short and commented, and nothing is ever overwritten.

```console
$ librifix convention new angles
Convention created: ~/.config/librifix/conventions/angles.toml

Open this file and write what changes. Then:
  librifix convention check angles
  librifix inspect my_book --set reader.convention=angles
```

- `--base NAME`: the convention to start from. By default, it is `librifix`.

Then open this file, and remove the `#` before what you need. For example, for footnotes written `<1>`:

```toml ~/.config/librifix/conventions/angles.toml
name = "angles"
version = 1
base = "librifix"

[notes]
reference = ["<{n}>"]
start = ["<{n}> {text}"]
```

### convention check

`librifix convention check NAME` checks that a convention is well written, without needing a book:

```console
$ librifix convention check angles
"angles" is well written.
```

### convention show

`librifix convention show NAME` shows all its settings: those it defines, then those it takes from its base. With `-v`, the lists are shown in full.

```console
$ librifix convention show angles
Defined by angles
  [notes]
  reference = ["<{n}>"]
  start = ["<{n}> {text}"]

Taken from librifix
[…]
```

To use it:

```sh
librifix inspect journey --set reader.convention=angles
```

## help

- `librifix help`: the commands and the pages of this manual.
- `librifix help inspect`: a command and its options. `librifix inspect --help` answers the same.
- `librifix help start`: a page of the manual.

## The common options

They work with every command:

- `-v`, `--verbose`: shows everything, including the notices and the duration of each step.
- `-d`, `--debug`: also shows the decisions of the program, to look for a problem.
- `-q`, `--quiet`: only shows what blocks.
- `--json`: answers in JSON, one line per message, for another program.
- `--ui-lang CODE`: the language of the messages, `fr` or `en`. By default, it is that of the system.
- `-h`, `--help`: the help of the command.
- `-V`, `--version`: the version of Librifix. It is written alone: `librifix --version`.

Short options can be joined: `-vd` means `-v -d`.

## Settings that stay

`--set` only counts once. To keep a setting, write it in one of these two files. Neither is mandatory.

**Your preferences**, for all your books, in `config.toml`. This file is in `~/.config/librifix` on Linux, `Library/Application Support/librifix` on macOS, and `%APPDATA%\librifix` on Windows. The variable `LIBRIFIX_CONFIG_DIR` lets you choose another folder.

```toml ~/.config/librifix/config.toml
language = "en"

[options.reader]
convention = "angles"
```

**The settings of a book**, in a file `librifix.toml` placed in its folder. The texts then go into a subfolder `sources`:

```toml project/librifix.toml
[book]
title = "A journey"
language = "en"

[options.import]
ignore = ["ideas.txt"]
```

```text project/sources/chapter 1.txt
The departure

The train leaves at six o'clock<1>.

<1> There were two a day.
```

```text project/sources/ideas.txt
To review later.
```

```console
$ librifix inspect project -v
[…]
Book understood: 1 part, 1 paragraph, 1 footnote
  chapter-1  The departure                                       1 paragraph, 1 footnote

To check (1)
  chapter 1.txt:5  1 line(s) read as footnotes, because they are all referenced above

Info (1)
  ideas.txt  ignored, as requested

Add --issues to see how to settle these points.
```

The reference `<1>` is understood thanks to the preferences, and `ideas.txt` is ignored thanks to the file of the book. If the same setting is written in several places, the command wins over the book, and the book over the preferences.
