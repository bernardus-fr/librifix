# Changelog

Changes in version 2. For version 1, see the [changelog of version 1.3](https://github.com/bernardus-fr/librifix/blob/v1.3/CHANGELOG.md).

## Unreleased

- A chapter or footnotes in a format that Librifix cannot read yet (`.md`, `.html`, `.doc`, `.docx`, `.odt`, `.rtf`, `.pdf`) now blocks the book, unless a `.txt` with the same name replaces it
- Simpler XHTML and style sheet in the EPUB: a class only where something differs from the general rule

## 2.0.0-alpha.2

Version 2 is a complete rewrite in Rust.

### Added

- `librifix build` makes an EPUB that works on recent and old readers: one page per chapter, footnotes with links both ways, images, covers, title page, and a table of contents with divisions
- What you say about the book (`--title`, `--author`, `--lang`, `--meta`) is checked and kept, in `librifix.toml` for a project, or with the data of Librifix for a plain folder. Your comments in `librifix.toml` stay in place
- `[book]` in your preferences gives the author, language, publisher and rights of all your books
- An existing book is only replaced with `--force`, and is never left half written
- The words added to the book, such as "Table of contents", are in its language, for 26 languages
- An `.xhtml` page blocks the book, because Librifix cannot read it yet and its text would be missing. You can choose to leave it out
- Images are made lighter when the book is made: reduced to 1440 × 1920 pixels at most, and converted when it is worth it. Animated GIFs are left alone. Settings: `resize`, `max-width`, `max-height`, `convert`, `jpeg-quality` and `auto-rotate`
- HTML codes such as `&amp;` or `&#233;` in your texts become their character. `html-codes = false` keeps them as they are
- Settings of the EPUB: `repeated-notes`, `note-numbering`, `image-layout`, `default-alt` and `toc-depth`
- `librifix inspect`, which shows what is understood of a folder of texts: parts, footnotes, images, subheadings, and anything doubtful
- Conventions: files that describe how you write footnotes, titles or file names. Three are provided: `librifix` (`[1]`), `braces` (`{1}`) and `parentheses` (`(1)`, for books made for version 1.2.7 and earlier)
- File names are recognized in 26 languages, and you can add your own
- Subheadings are recognized by their indentation, whatever the number of spaces, or written with `##` to `######`
- Your own table of contents (`index.txt`, `table of contents.txt`...) is used to find the headings in the text, the order of the parts, and divisions such as "Part One". It also works with folders: if they contradict each other, you are asked which one is right
- A folder per part, such as `part 1/chapter 1.txt`, gives the divisions of the book. Chapter numbers may start again in each one
- Footnotes are found in their own file or at the end of the text, under a title such as "Notes", a line, or nothing at all
- `librifix help`, and the short options `-v`, `-d` and `-q`. `--debug` shows every decision about your book and its reason
- A whole part can be in one file, `part 1.txt`: it is split into chapters at lines such as "Chapter 2", "Chapter II" or `# The War`
- Footnotes of a whole part or of the whole book can be kept together, in `notes part 1.txt`, in `notes.txt` or at the end of `part 1.txt`: each one goes to the chapter that references it
- `librifix inspect my_book --issues` lists every doubt, grouped by topic, with the possible answers and how to correct your files
- `--answer 4=b` answers one of these doubts and reads the book again. Your files never change, and nothing is saved yet
- `--preview 4` shows what each answer to a doubt would change in the book, before you choose
- `librifix convention` lists, shows, creates and checks conventions. A new one only contains what you change
- A manual, in English and French, also shown by `librifix help start`: every command, every file name and every setting
- No text can disappear silently: every line of your files is looked for in the book. A missing line is put back and you are told
- A line such as "Chapter 1: Memories of London" above shared footnotes becomes the title of these footnotes
- An image above the title stays an image, a title that looks like a paragraph is a doubt, and a dedication has no title (`structure.untitled`)
- `structure.title-separator` sets the signs between "Chapter 1" and its title
- A footnote or a reference with a missing sign, such as `[2` or `2]`, is a doubt when the matching footnote or reference is missing too
- A misspelled file or image name, such as `chaptire 3.txt`, comes with the name it probably should be
- Old text encodings are recognized: UTF-16, Windows-1252 and Windows-1250. Apostrophes, dashes and quotes badly copied from an old Windows file are repaired
- Hidden folders such as `.git` are not opened
- Messages in French and English
