# Librifix

Librifix turns raw text into a clean EPUB, with as little markup and manual work as possible.

> **Version 2 is under development and cannot make a book yet.**
> To make books today, use [version 1.3](https://github.com/bernardus-fr/librifix/tree/v1.3).

Version 2 is a complete rewrite in Rust. Version 1 was written in Python and Bash.

## Goals

- **Plain text stays plain text.** Whatever Librifix can work out, or read from a settings file, does not have to be written in your text.
- **Your original files are never modified.** Librifix only reads them.
- **Nothing is lost silently.** Anything removed, ignored or doubtful is reported.
- **No false success.** A book that is missing, invalid or not checked is announced as such.
- **Everything is a module.** Reading, correcting and making the EPUB are separate steps, and you can add your own in any language.

## Building

You need [Rust](https://www.rust-lang.org/tools/install), stable version.

```sh
cargo run -- inspect my_book
```

For now, `inspect` shows what Librifix understands of a folder of `.txt` files: parts, footnotes, images, and anything to check. It never writes in this folder. `convention` manages the files that describe how you write your texts. Type `librifix help inspect` or `librifix help convention` to see what they can do.

Before submitting a change:

```sh
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo test
```

## Documentation

The [manual](docs/guide/README.md) explains how to prepare a book and use every command, in English and French. `librifix help start` shows it in the terminal.

The design documents are in [docs](docs), in French.

## License

GNU General Public License, version 3 or later. See [LICENSE](LICENSE) and [third_party_licenses.md](third_party_licenses.md).
