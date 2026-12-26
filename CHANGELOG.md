# 📢 Librifix - Changelog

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
