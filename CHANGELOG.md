# 📢 Librifix - Changelog

# V 1.3 (2026-12-27)

## 🚀 New Features
- Books using the old footnote format, `(1)`, are detected before processing. A window offers to convert them and lists the unclear cases. The conversion is done in the working copy only
- Images can be placed in subfolders, and mentioned with or without their path
- Images that cannot be found are listed in a window before processing, with the file that mentions them

## 🐛 Bug Fixes
- The chapter title is no longer lost when the file starts with a blank line
- Titles containing a footnote reference or italics are no longer cut off in the table of contents
- An image that cannot be found no longer leaves a visible comment in the text. Its line is left out, and a footnote reference in its description no longer creates a broken link
- Transparent images converted to JPG now have a white background instead of a black one
- Animated GIFs, and images that cannot be converted, are no longer missing from the book
- When the selected folder was a symbolic link, the original files were renamed or converted. Librifix now always works on a real copy, also for files that are symbolic links

## 📄 Documentation
- Added the known limitations to [README.md](README.md)
- Added a `.gitignore` file for the files created by Librifix

# Alpha - V 1.2.10-claude (2026-12-27)

## 🐛 Bug Fixes
- The window shown when a `.txt` file is not recognized now opens: it used an option that does not exist in Zenity, and Librifix closed as if "Quit" had been clicked
- A Zenity error is no longer mistaken for a click, in any window: Librifix displays a message and stops with an error. A project in progress is kept; before, an error in the window offering to resume it deleted it
- Chapters and footnotes that are not in UTF-8 no longer disappear from the book: UTF-16 files with a byte order mark and older Windows files are converted in the working copy, according to the language of the book. If the encoding is not recognized, the file is named before processing (see [README.md](README.md))
- Librifix no longer reports a success when a text could not be processed: it stops with an error
- Footnote files without a title, starting directly with `[1]`, no longer produce an invalid page
- UTF-8 files with a byte order mark (BOM) no longer lose footnote 1 when it is on the first line, also in `convertir_notes.py`

# Alpha - V 1.2.9-claude (2026-12-27)

## 🚀 New Features
- The folder and name of the EPUB are now chosen in a window, just before processing starts. It is no longer always saved as `livre.epub` in the root folder of the program
- The book title is suggested as the file name, without forbidden characters, and `.epub` is added if it is missing
- The last folder used is suggested, otherwise the home folder
- Librifix asks for confirmation before replacing a file, and checks that the file can be written
- After cancelling, you can try again or quit
- EPUBCheck and Calibre use the saved file
- File names are recognized in the 20 book languages, including footnotes: `chapter1.txt`, `capitolo1.txt`... Upper case, accents, spaces, hyphens and leading zeros are ignored, and the French names still work. Files are renamed in the working copy only (see [README.md](README.md))
- Librifix warns before processing when two files match the same name, or when a `.txt` file is not recognized. Unrecognized files are no longer added at the end of the book
- The number of chapters and supplements is no longer limited to 99

## 🐛 Bug Fixes
- A failure to save the EPUB is no longer ignored: another location is requested, and an existing file with the same name is left intact
- The working folder window now opens in the home folder
- Messages containing `&` or `<` are now displayed correctly
- Books in Corsican, Croatian, Czech, Esperanto, Finnish, Icelandic, Irish, Latin, Norwegian and Romanian now have a table of contents: the translations were missing
- Resuming a project no longer copies the working folder a second time inside the previous copy

# Alpha - V 1.2.8-claude (2026-12-27)

## ⚠️ Breaking Change: Footnote Format
- Footnote references are now written `[1]` instead of `(1)`, and notes in footnote files start with `[1]` instead of `1)`. The resulting EPUB looks the same
- Older books must be converted with the new script `scripts/py/convertir_notes.py`: it works on a copy and lists unclear cases, such as years (see [README.md](README.md))
- A reference becomes a link only if the note exists in the footnote file; otherwise the text is left as is, for example `[1978]`
- Numbers in parentheses are never interpreted anymore: `(1978)` and `photo (1).png` are left as is
- The number of footnotes is no longer limited to 150

## 🐛 Bug Fixes
- Straight quotes (`"`) or backslashes in the title or author no longer prevent the EPUB from being created
- Footnote files containing `&` or `<` no longer produce an invalid page; HTML tags in footnotes are kept
- Footnotes numbered 100 and above are no longer merged into footnote 99
- Footnote references in image descriptions now work instead of being displayed as raw HTML code
- Footnotes never referenced in the text no longer cause an EPUBCheck error: they are kept, without a return link
- Librifix no longer reports a success when EPUBCheck finds errors: a message is displayed, and the EPUB is kept so it can be examined

## 🚀 Improvements
- The EPUBCheck report is now saved in the log, in `logs/errors` when errors are found
- Sample books: two new annexes gather the image, footnote and special character cases fixed in versions 1.2.7-claude and 1.2.8-claude
- Sample books: converted to the new footnote format

# Alpha - V 1.2.7-claude (2026-12-26)

## 🐛 Bug Fixes
### 📘 EPUB Compliance
- `toc.ncx`: removed the extra `lang` attribute rejected by EPUBCheck
- `toc.ncx`: the book title is no longer missing from `docTitle`
- `content.opf`: the cover metadata now contains the image id instead of its path (EPUB 2), and the cover image is declared with `properties="cover-image"` (EPUB 3)

### 🖼️ Images
- Chapters now point to the image file actually kept in the EPUB, even when it was converted to JPG
- Images with the same name but different extensions no longer overwrite each other
- Image names containing dots, spaces or special characters are now supported
- Image extensions in upper case are now recognized
- Image ids in `content.opf` can no longer conflict with each other or with text files

### 📦 Dependencies
- The Python version is no longer hard-coded: any Python 3.12 or later is detected
- openSUSE and CachyOS are now handled correctly, as are distributions based on the supported ones
- `jq` can now be installed on first launch: interface texts are reloaded afterwards
- Works with both ImageMagick 6 and 7, without deprecation warnings

## 🚀 Improvements
- Empty publisher field: `Librifix` is now used by default, and the title page is always filled in
- Dependency check looks for the commands themselves rather than package names, and no longer installs unused packages (pip, virtualenv, pipenv)
- BeautifulSoup is installed in a local `.venv` folder when the distribution has no suitable package
- Librifix now stops with the list of missing dependencies instead of failing later
- Java is now optional: without it, the EPUB is created but not validated
- Calibre is no longer installed automatically on Arch Linux and CachyOS; it remains recommended

## 📄 License and Documentation
- Restored the original text of the GPL v3 in `LICENSE`
- Added the missing copyright headers
- Corrected the EPUBCheck license (BSD 3-Clause)
- Updated the README: dependencies, installation, images, metadata and output location

## ⚠️ Known Issue
- In chapters with footnotes, a number in parentheses in an image name, such as `photo (1).png`, is read as a footnote reference

# Alpha - V 1.2.6 (2025-07-11)

## 🚀 New Features
### 🖼️ Image Support
- Improved handling of images
- Management of 1-bit images
- Automated conversion of images to optimal format and dimensions

## 🚀 Improvements
### 🛠 Code Enhancement
-  Separation of global variables and recurring functions in the bash part of the tool
