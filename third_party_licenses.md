# Third-party licenses

Librifix uses the libraries below. Their licenses are compatible with the GNU GPL v3. They are downloaded by cargo when Librifix is built, and their code is not included in this repository.

Every library added to Librifix is listed here. The exact versions are in [Cargo.lock](Cargo.lock).

## Used directly

| Library | Used for | License |
|---|---|---|
| [clap](https://github.com/clap-rs/clap) | Reading the command line | MIT or Apache-2.0 |
| [encoding_rs](https://github.com/hsivonen/encoding_rs) | Reading old text encodings | (MIT or Apache-2.0) and BSD-3-Clause |
| [image](https://github.com/image-rs/image) | Reading, rotating and reducing images | MIT or Apache-2.0 |
| [jpeg-encoder](https://github.com/vstroebel/jpeg-encoder) | Writing JPEG images | (MIT or Apache-2.0) and IJG |
| [png](https://github.com/image-rs/image-png) | Writing PNG images | MIT or Apache-2.0 |
| [quick-xml](https://github.com/tafia/quick-xml) | Writing and reading the XML of EPUB files | MIT |
| [regex](https://github.com/rust-lang/regex) | Searching for the patterns of conventions | MIT or Apache-2.0 |
| [serde](https://github.com/serde-rs/serde) | Converting Librifix structures to and from data | MIT or Apache-2.0 |
| [serde_json](https://github.com/serde-rs/json) | The JSON format | MIT or Apache-2.0 |
| [sha2](https://github.com/RustCrypto/hashes) | Identifying paragraphs and books by their content | MIT or Apache-2.0 |
| [sys-locale](https://github.com/1Password/sys-locale) | Finding the language of the system | MIT or Apache-2.0 |
| [toml](https://github.com/toml-rs/toml) | The TOML format: settings, module descriptors, messages | MIT or Apache-2.0 |
| [toml_edit](https://github.com/toml-rs/toml) | Changing a settings file without losing its comments | MIT or Apache-2.0 |
| [tracing](https://github.com/tokio-rs/tracing) | Writing logs | MIT |
| [tracing-subscriber](https://github.com/tokio-rs/tracing) | Displaying logs | MIT |
| [unicode-normalization](https://github.com/unicode-rs/unicode-normalization) | Comparing accented letters | (MIT or Apache-2.0) and Unicode-3.0 |
| [zip](https://github.com/zip-rs/zip2) | Closing the EPUB archive | MIT |

## Needed by these libraries

| Library | License |
|---|---|
| [adler2](https://github.com/oyvindln/adler2) | 0BSD or MIT or Apache-2.0 |
| [aho-corasick](https://github.com/BurntSushi/aho-corasick) | Unlicense or MIT |
| [anstyle](https://github.com/rust-cli/anstyle) | MIT or Apache-2.0 |
| [autocfg](https://github.com/cuviper/autocfg) | MIT or Apache-2.0 |
| [bitflags](https://github.com/bitflags/bitflags) | MIT or Apache-2.0 |
| [block-buffer](https://github.com/RustCrypto/utils) | MIT or Apache-2.0 |
| [bumpalo](https://github.com/fitzgen/bumpalo) | MIT or Apache-2.0 |
| [bytemuck](https://github.com/Lokathor/bytemuck) | Zlib or MIT or Apache-2.0 |
| [byteorder-lite](https://github.com/image-rs/byteorder-lite) | Unlicense or MIT |
| [cfg-if](https://github.com/rust-lang/cfg-if) | MIT or Apache-2.0 |
| [cfg_aliases](https://github.com/katharostech/cfg_aliases) | MIT |
| [clap_builder](https://github.com/clap-rs/clap) | MIT or Apache-2.0 |
| [clap_lex](https://github.com/clap-rs/clap) | MIT or Apache-2.0 |
| [color_quant](https://github.com/image-rs/color_quant.git) | MIT |
| [const-oid](https://github.com/RustCrypto/formats) | MIT or Apache-2.0 |
| [constant_time_eq](https://codeberg.org/cesarb/constant_time_eq) | CC0-1.0 or MIT-0 or Apache-2.0 |
| [core_detect](https://github.com/thomcc/core_detect) | MIT or Apache-2.0 |
| [cpufeatures](https://github.com/RustCrypto/utils) | MIT or Apache-2.0 |
| [crc32fast](https://github.com/srijs/rust-crc32fast) | MIT or Apache-2.0 |
| [crypto-common](https://github.com/RustCrypto/traits) | MIT or Apache-2.0 |
| [digest](https://github.com/RustCrypto/traits) | MIT or Apache-2.0 |
| [equivalent](https://github.com/indexmap-rs/equivalent) | MIT or Apache-2.0 |
| [fdeflate](https://github.com/image-rs/fdeflate) | MIT or Apache-2.0 |
| [flate2](https://github.com/rust-lang/flate2-rs) | MIT or Apache-2.0 |
| [getrandom](https://github.com/rust-random/getrandom) | MIT or Apache-2.0 |
| [gif](https://github.com/image-rs/image-gif) | MIT or Apache-2.0 |
| [hashbrown](https://github.com/rust-lang/hashbrown) | MIT or Apache-2.0 |
| [hybrid-array](https://github.com/RustCrypto/hybrid-array) | MIT or Apache-2.0 |
| [indexmap](https://github.com/indexmap-rs/indexmap) | MIT or Apache-2.0 |
| [itoa](https://github.com/dtolnay/itoa) | MIT or Apache-2.0 |
| [js-sys](https://github.com/wasm-bindgen/wasm-bindgen/tree/master/crates/js-sys) | MIT or Apache-2.0 |
| [lazy_static](https://github.com/rust-lang-nursery/lazy-static.rs) | MIT or Apache-2.0 |
| [libc](https://github.com/rust-lang/libc) | MIT or Apache-2.0 |
| [memchr](https://github.com/BurntSushi/memchr) | Unlicense or MIT |
| [miniz_oxide](https://github.com/Frommi/miniz_oxide/tree/master/miniz_oxide) | MIT or Zlib or Apache-2.0 |
| [moxcms](https://github.com/awxkee/moxcms.git) | BSD-3-Clause or Apache-2.0 |
| [multiversion_no_op](https://github.com/hsivonen/multiversion_no_op) | MIT or Apache-2.0 |
| [nix](https://github.com/nix-rust/nix) | MIT |
| [num-traits](https://github.com/rust-num/num-traits) | MIT or Apache-2.0 |
| [pin-project-lite](https://github.com/taiki-e/pin-project-lite) | MIT or Apache-2.0 |
| [proc-macro2](https://github.com/dtolnay/proc-macro2) | MIT or Apache-2.0 |
| [pxfm](https://github.com/awxkee/pxfm) | BSD-3-Clause or Apache-2.0 |
| [quote](https://github.com/dtolnay/quote) | MIT or Apache-2.0 |
| [r-efi](https://github.com/r-efi/r-efi) | MIT or Apache-2.0 or LGPL-2.1-or-later |
| [regex-automata](https://github.com/rust-lang/regex) | MIT or Apache-2.0 |
| [regex-syntax](https://github.com/rust-lang/regex) | MIT or Apache-2.0 |
| [rustversion](https://github.com/dtolnay/rustversion) | MIT or Apache-2.0 |
| [scopeguard](https://github.com/bluss/scopeguard) | MIT or Apache-2.0 |
| [serde_core](https://github.com/serde-rs/serde) | MIT or Apache-2.0 |
| [serde_derive](https://github.com/serde-rs/serde) | MIT or Apache-2.0 |
| [serde_spanned](https://github.com/toml-rs/toml) | MIT or Apache-2.0 |
| [sharded-slab](https://github.com/hawkw/sharded-slab) | MIT |
| [simd-adler32](https://github.com/mcountryman/simd-adler32) | MIT |
| [simdutf8](https://github.com/rusticstuff/simdutf8) | MIT or Apache-2.0 |
| [syn](https://github.com/dtolnay/syn) | MIT or Apache-2.0 |
| [thread_local](https://github.com/Amanieu/thread_local-rs) | MIT or Apache-2.0 |
| [tinyvec](https://github.com/Lokathor/tinyvec) | Zlib or MIT or Apache-2.0 |
| [tokio](https://github.com/tokio-rs/tokio) | MIT |
| [toml_datetime](https://github.com/toml-rs/toml) | MIT or Apache-2.0 |
| [toml_parser](https://github.com/toml-rs/toml) | MIT or Apache-2.0 |
| [toml_writer](https://github.com/toml-rs/toml) | MIT or Apache-2.0 |
| [tracing-core](https://github.com/tokio-rs/tracing) | MIT |
| [typed-path](https://github.com/chipsenkbeil/typed-path) | MIT or Apache-2.0 |
| [typenum](https://github.com/paholg/typenum) | MIT or Apache-2.0 |
| [unicode-ident](https://github.com/dtolnay/unicode-ident) | (MIT or Apache-2.0) and Unicode-3.0 |
| [wasm-bindgen](https://github.com/wasm-bindgen/wasm-bindgen) | MIT or Apache-2.0 |
| [wasm-bindgen-macro](https://github.com/wasm-bindgen/wasm-bindgen/tree/master/crates/macro) | MIT or Apache-2.0 |
| [wasm-bindgen-macro-support](https://github.com/wasm-bindgen/wasm-bindgen/tree/main/crates/macro-support) | MIT or Apache-2.0 |
| [wasm-bindgen-shared](https://github.com/wasm-bindgen/wasm-bindgen/tree/master/crates/shared) | MIT or Apache-2.0 |
| [weezl](https://github.com/image-rs/weezl) | MIT or Apache-2.0 |
| [windows-link](https://github.com/microsoft/windows-rs) | MIT or Apache-2.0 |
| [windows-sys](https://github.com/microsoft/windows-rs) | MIT or Apache-2.0 |
| [winnow](https://github.com/winnow-rs/winnow) | MIT |
| [zeroize](https://github.com/RustCrypto/utils) | MIT or Apache-2.0 |
| [zeroize_derive](https://github.com/RustCrypto/utils) | MIT or Apache-2.0 |
| [zlib-rs](https://github.com/trifectatechfoundation/zlib-rs) | Zlib |
| [zmij](https://github.com/dtolnay/zmij) | MIT |
| [zune-core](https://github.com/etemesi254/zune-image) | MIT or Apache-2.0 or Zlib |
| [zune-jpeg](https://github.com/etemesi254/zune-image/tree/dev/crates/zune-jpeg) | MIT or Apache-2.0 or Zlib |
