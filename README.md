# LIBRIFIX

## Introduction

Librifix is a tool designed to automate the creation and structuring of EPUB 3 files from user-provided text documents and media. It ensures a smooth conversion process that adheres to EPUB standards while facilitating metadata management and compatibility between EPUB 2 and EPUB 3.

Librifix primarily handles EPUB file structuring. Once the EPUB is generated, manual adjustments may be necessary. The tool performs approximately 90% of the work, but the editor should review and refine details if needed.

## Key Features

- **Metadata Collection**: Requests essential book information from the user.
- **EPUB 3 Structure Creation**: Generates mandatory files (OPF, NCX, NAV, etc.), inserts metadata, and automatically creates essential files when needed (CSS stylesheets, cover page, etc.).
- **User File Analysis**: Automatically identifies and classifies text documents and media.
- **XHTML Structure Generation**: Converts text and media into compliant XHTML files.
- **Footnote Management**: Converts footnotes into interactive links that comply with EPUB standards, handling multiple references properly.
- **Insertion of Components into EPUB 3 Structure**: Automatically integrates generated files into the EPUB.
- **Automatic Manifest, Reading Order, and Index Update**: Ensures optimized navigation and correct structuring.
- **Maximum Compatibility for EPUB 2 and EPUB 3**: Ensures the generated EPUB functions on most e-readers.
- **EPUB Archive Compilation**: Generates the final EPUB file.
- **EPUBCheck Compliance Verification**: Validates the EPUB to ensure proper functionality.

## Installation

### Prerequisites

Librifix runs on Linux with **Bash** and **Python**.

**Required:**

- **Python 3.12 or later**, with `bs4` (BeautifulSoup 4). The other Python modules used are part of the standard library.
- **Zenity**: Displays the dialog windows.
- **jq**: Reads and writes JSON files.
- **ImageMagick**: Processes images (version 6 or 7).
- **Zip**: Creates the EPUB archive.

**Recommended:**

- **Java**: Runs **EPUBCheck**, which is included in the software. Without Java, the EPUB is created but not validated.
- **Calibre**: Opens the finished EPUB with `ebook-viewer`, and lets you edit it with the E-Book Editor. It is not installed automatically.

### Automatic Dependency Check

On first launch, and after a run that ended with an error, Librifix looks for these dependencies and installs the missing ones, except Calibre, with your distribution's package manager (`sudo` may ask for your password). If your distribution has no BeautifulSoup package for the Python version in use, Librifix installs it in a local `.venv` folder.

Supported distributions, including those based on them:

- Debian, Ubuntu, Linux Mint
- Fedora, CentOS, RHEL (on CentOS and RHEL, ImageMagick requires the EPEL repository)
- openSUSE
- Arch Linux, CachyOS

If a required dependency is still missing, Librifix lists it and stops. On other distributions, install the dependencies yourself.

To use a specific Python interpreter, set `LIBRIFIX_PYTHON`, for example `LIBRIFIX_PYTHON=python3.13 ./librifix.sh`.

### Installation Steps

1. Optional: install the dependencies yourself instead of leaving it to the first launch:
   - **Debian | Ubuntu | Linux Mint** (check that your release provides Python 3.12 or later):
     ```sh
     sudo apt install zenity jq imagemagick zip procps default-jre python3 python3-bs4 calibre
     ```
   - **Fedora**:
     ```sh
     sudo dnf install zenity jq ImageMagick zip procps-ng java-headless python3 python3-beautifulsoup4 calibre
     ```
   - **openSUSE**:
     ```sh
     sudo zypper install zenity jq ImageMagick zip procps java-21-openjdk python312 python312-beautifulsoup4 calibre
     ```
   - **Arch | CachyOS**:
     ```sh
     sudo pacman -S zenity jq imagemagick zip procps-ng jre-openjdk python python-beautifulsoup4 calibre
     ```

2. Clone the repository:
   ```sh
   git clone https://github.com/bernardus-fr/librifix.git
   cd librifix
   ```
3. Run Librifix:
   ```sh
   ./librifix.sh
   ```

## Usage

Librifix works by analyzing a folder containing the user's text and media files to generate a compliant EPUB.

### File Organization

The user must organize files within a dedicated folder using a well-defined structure based on filenames and extensions:

File names are recognized in every book language supported by Librifix, whatever the language of the book: `chapter1.txt`, `capitolo1.txt` or `kapitel1.txt` all mean `chapitre1.txt`. The names listed below are the internal ones and always work.

- Upper case, accents, spaces, hyphens, underscores and leading zeros are ignored: `Chapter 01.txt` is chapter 1.
- Chapters and supplements need exactly one number, before or after the name (`1. fejezet.txt`). There is no limit on their number.
- Common names are listed in `lang/files_name.json`. You can add your own, but a name must be used for only one type of file.
- Your files are never renamed: Librifix works on a copy.

If two files match the same name, for example `chapter1.txt` and `chapitre01.txt`, Librifix asks you to correct them. If a `.txt` file is not recognized or is in a subfolder, you can correct it or continue without it.

| Internal name | Examples of recognized names |
|---|---|
| `cover` | `front cover`, `couverture`, `Umschlag` |
| `4cover` | `back cover`, `quatrième de couverture`, `contraportada` |
| `page_de_garde` | `title page`, `frontespizio`, `Titelseite` |
| `preface` | `foreword`, `avant-propos`, `Vorwort` |
| `introduction` | `intro`, `introduzione`, `Einleitung` |
| `chapitre1` | `chapter 1`, `capítulo 1`, `hoofdstuk 1` |
| `complement1` | `appendix 1`, `annexe 1`, `Anhang 1` |
| `notes_chapitre1` | `notes chapter 1`, `chapter 1 notes`, `note capitolo 1` |

- **Images**:
  - Cover image: `cover.[jpg|jpeg|png]`
  - Back cover: `4cover.[jpg|jpeg|png]`
  - Other images: `other_image.[jpg|jpeg|png|gif]`, never renamed by the rules above, inserted in the text as described below
  - Images other than covers may be placed in subfolders. Mention them with their path, `images/photo.png`, or with their name only, `photo.png`. The path is needed if several subfolders contain an image with the same name. Images in subfolders are added to the EPUB only if a text mentions them.
  - Transparent images converted to JPG get a white background. Animated GIFs are kept as they are.
  - Extensions may be in upper or lower case. Images may be converted to JPG and renamed in the EPUB (spaces and special characters become `_`); always use the original file name in your text files.
- **Text files**:
  - Title page: `page_de_garde.xhtml`
  - Preface: `preface.txt`
  - Introduction: `introduction.txt`
  - Chapters: `chapitre[X].txt` (`[X]` is the numeric chapter index; at least one chapter is required)
  - Supplements, appendices: `complement[X].txt` (`[X]` is the numeric supplement index)
- **Footnotes**:
  - Preface notes: `notes_preface.txt`
  - Introduction notes: `notes_introduction.txt`
  - Chapter notes: `notes_chapitre[X].txt` (the numeric index must match the chapter number)
  - Supplement notes: `notes_complement[X].txt` (the numeric index must match the supplement number)
- **Other File Support**:
  - **XHTML files** are directly recognized. Only the title page is renamed.
  - Users may provide their own stylesheets and fonts.
  - **Fonts** must be provided with pre-defined stylesheets.
  - If the user provides **TXT files**, stylesheets should be named `style-[garde|global|index|notes]`.
  - If **chapters are already formatted in XHTML**, they can have different names.
  - Other **media** (audio, video) are not yet supported.

### Text File Formatting Rules

- Save text files as UTF-8 if possible. UTF-16 files with a byte order mark and older Windows files are converted automatically in the working copy: Windows-1250 for books in Croatian, Czech, Hungarian, Polish and Romanian, Windows-1252 for the other languages except Esperanto. If a file cannot be read, Librifix names it before processing so you can correct it. An older encoding cannot always be detected with certainty: check the accented letters in the book.
- The first line of the file must be the chapter title. Blank lines before it are ignored. It may contain italics or footnote references: the table of contents shows the full title, without them.
- Footnote references within a chapter should be formatted as numbers in square brackets: `[1]`, `[2]`, `[X]`, etc. The number of footnotes is not limited.
- The first line of a footnote file can be a title. It is optional: the file can start directly with `[1]`.
- In footnote files, each note should start on a new line with its number in square brackets: `[1]`, `[2]`, `[X]`, etc.
- A number in square brackets becomes a link only if this note exists in the footnote file of the chapter. Otherwise it is left as is, for example `[1978]`. Numbers in parentheses, such as `(1978)`, are never read as footnote references.
- To insert an image, write its file name alone on a line, optionally followed by a colon and a description: `photo.png: Description of the photo`.
- If an image cannot be found, Librifix lists it before processing. You can correct it, or continue without it: neither the image nor its description appears in the book.

### Converting Older Books

Up to version 1.2.7-claude, footnotes were written `(1)` in chapters and `1)` in footnote files. Librifix detects these books before processing and offers to convert them. The unclear cases are listed in the window, with details in the log. The conversion is done in its working copy: your files are never modified, so the question is asked again each time.

To convert a book permanently, run this command from the root directory of the program:

```bash
python3 scripts/py/convertir_notes.py path/to/my_book
```

The converted book is created next to the original, in `my_book_converti`, and must use the internal file names listed above, such as `notes_chapitre1.txt`; the original is never modified. To choose another location, add it at the end of the command. Unclear cases are listed so you can check them: years such as `(1978)`, numbers without a matching note, duplicate or out-of-sequence notes, and notes never referenced in the text.

### Metadata

Title, author, and language are required. If the publisher is left empty, `Librifix` is used.

### Running the Software

From the root directory of the program, execute the following command:

```sh
./librifix.sh
```

### Sample Books

The `sample-book/en` and `sample-book/fr` folders contain a complete example. Their last two annexes gather special cases (images, footnotes, special characters) used to check Librifix. To also check the title, enter one with special characters, such as `The "great" book & more`.

### Result

Once the metadata and the working folder are entered, a last window asks where to save the EPUB:

- The suggested name is the book title, without the characters forbidden in file names. The `.epub` extension is added if it is missing.
- The suggested folder is the last one used, or your home folder.
- Librifix asks for confirmation before replacing an existing file, and checks that the file can be written.
- If you cancel, you can try again or quit. Quitting discards the data entered.

Processing then runs without further questions. If the EPUB cannot be saved at the end, for example because a USB drive was removed, Librifix asks for another location. EPUBCheck and Calibre use the saved file.

## Known Limitations

- **XHTML chapters**: chapters provided as `.xhtml` files are added to the book, but not to the table of contents.
- **Languages**: some languages offered in the list are declared as English in the EPUB, because Librifix does not know their code. This affects most languages other than the 20 book languages and, in some interface languages, a few of those too: Corsican in German and Portuguese, Dutch in Spanish, Polish in Portuguese. The French interface is not affected.
- **Fonts**: `.woff` and `.woff2` fonts, and fonts with an extension in upper case such as `.TTF`, are not embedded in the EPUB. Use `.ttf` or `.otf` files.
- **Date**: the format of the date entered is not checked. Use `YYYY-MM-DD`.
- **Launch**: Librifix only works when launched from its own folder.

## Version History

### Version 1.x

- v1.0: Initial functional version of the project.
- v1.1: 2025-02-06 Minor update - small improvements
- v1.2.6: 2025-07-11 Image support
- v1.2.7-claude: 2026-12-26 EPUB compliance, image and dependency fixes
- v1.2.8-claude: 2026-12-27 New footnote format, book converter
- v1.2.9-claude: 2026-12-27 Choice of EPUB name and folder, multilingual file names
- v1.2.10-claude: 2026-12-27 Zenity, text encoding and footnote fixes
- v1.3: 2026-12-27 Current version. Title and image fixes, conversion of older books offered in a window. See [CHANGELOG.md](CHANGELOG.md) for details.

### Beta Version 2.0 (Upcoming)

- Performance optimization
- Bug fixes
- Addition of new features

### Release Version 3.0 (Planned)

- Stable and finalized version

## License

### Project License

Copyright (C) 2025 Bernard Langlet

Librifix is distributed under the **GNU General Public License v3 (GPL v3)**. See the [LICENSE](LICENSE) file for more details.

Librifix is free software; you may redistribute and/or modify it under the terms of the GNU General Public License as published by the Free Software Foundation, either version 3 of the License or (at your option) any later version.

This program is distributed in the hope that it will be useful, but **WITHOUT ANY WARRANTY**; without even the implied warranty of **MERCHANTABILITY** or **FITNESS FOR A PARTICULAR PURPOSE**. See the GNU General Public License for more details.

### Third-Party Licenses

This project uses the following third-party software:

- **BeautifulSoup 4** (MIT License), installed separately
- **EPUBCheck 5.2.0** (BSD 3-Clause License), included in `utils/epubcheck-5.2.0`

Please see the [third\_party\_licenses.md](third_party_licenses.md) file for more information on this software and its licenses.

