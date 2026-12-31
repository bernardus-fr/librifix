# Images

A photo or a cover often weighs several megabytes, far more than an e-reader can show. Librifix makes images lighter when it makes the book. Your own files never change.

<!-- use: start -->

To place an image in your text, see [The text](text.md). To put it on the right, on the left or in the middle, see [The EPUB](epub.md).

## What Librifix does

- **An image that is too large is reduced** to 1440 × 1920 pixels at most, without being distorted. It is never enlarged.
- **A PNG or a GIF becomes whatever weighs the least.** A photo becomes a JPEG. A drawing, a map or a diagram usually stays a PNG, because JPEG blurs lines and small text: it is only chosen if it weighs less than half.
- **A JPEG of the right size is left alone**: writing it again would lose a little detail.
- **An animated GIF or PNG is never touched**, or the animation would disappear. If it is too large, you are told.
- **A photo lying on its side is straightened**, if its file says which way up it goes.
- **Transparency becomes white** when an image turns into a JPEG, which does not have it.

With `-v`, Librifix says how many images were made lighter, and what you gain. With `-d`, it gives the details of each one.

## The settings

They are given with `--set images.`, or under `[options.images]` in `librifix.toml` or `config.toml`.

- `resize`: `true` reduces images that are too large, `false` keeps their size.
- `max-width` and `max-height`: the width and height not to exceed, in pixels. `0` removes this limit.
- `convert`: `true` changes the format of an image if it becomes lighter, `false` keeps its own. A GIF is then no longer reduced.
- `jpeg-quality`: the quality of JPEGs, from `1` to `100`. `85` cannot be told from the original, `70` weighs less.
- `auto-rotate`: `true` straightens a photo lying on its side, `false` ignores what its file says.

Only once, to try:

```sh
librifix build my_book --title "Alan Turing" --lang en --set images.jpeg-quality=70
```

For all your books, in your preferences:

```toml ~/.config/librifix/config.toml
[options.images]
max-width = 1860
max-height = 2480
```

To change nothing in the images:

```sh
librifix build my_book --force --set images.resize=false --set images.convert=false --set images.auto-rotate=false
```

## Choosing a size

The default value fills the screen of most e-readers. If you make a book for one device in particular, give the size of its screen:

- Kobo Clara, 6 inches: 1072 × 1448
- Kindle Paperwhite and Colorsoft, Kobo Libra, 7 inches: 1264 × 1680
- Kobo Sage, 8 inches: 1440 × 1920
- Kobo Elipsa 2E, 10.3 inches: 1404 × 1872
- Kindle Scribe of 2024, 10.2 inches: 1860 × 2480
- Kindle Scribe Colorsoft: 1980 × 2640

These sizes, taken from comparison sites at the end of 2026, are to be checked with the manufacturer.

A large image costs little if it is a JPEG: it is mostly the change of format that makes a book lighter.
