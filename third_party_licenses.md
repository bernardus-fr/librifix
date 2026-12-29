# Third-party licenses

Librifix uses the libraries below. Their licenses are compatible with the GNU GPL v3. They are downloaded by cargo when Librifix is built, and their code is not included in this repository.

Every library added to Librifix is listed here. The exact versions are in [Cargo.lock](Cargo.lock).

## Used directly

| Library | Used for | License |
|---|---|---|
| [clap](https://github.com/clap-rs/clap) | Reading the command line | MIT or Apache-2.0 |
| [encoding_rs](https://github.com/hsivonen/encoding_rs) | Reading old text encodings | (MIT or Apache-2.0) and BSD-3-Clause |
| [regex](https://github.com/rust-lang/regex) | Searching for the patterns of conventions | MIT or Apache-2.0 |
| [serde](https://github.com/serde-rs/serde) | Converting Librifix structures to and from data | MIT or Apache-2.0 |
| [serde_json](https://github.com/serde-rs/json) | The JSON format | MIT or Apache-2.0 |
| [sha2](https://github.com/RustCrypto/hashes) | Identifying paragraphs by their content | MIT or Apache-2.0 |
| [sys-locale](https://github.com/1Password/sys-locale) | Finding the language of the system | MIT or Apache-2.0 |
| [toml](https://github.com/toml-rs/toml) | The TOML format: settings, module descriptors, messages | MIT or Apache-2.0 |
| [tracing](https://github.com/tokio-rs/tracing) | Writing logs | MIT |
| [tracing-subscriber](https://github.com/tokio-rs/tracing) | Displaying logs | MIT |
| [unicode-normalization](https://github.com/unicode-rs/unicode-normalization) | Comparing accented letters | (MIT or Apache-2.0) and Unicode-3.0 |

## Needed by these libraries

| Library | License |
|---|---|
| [aho-corasick](https://github.com/BurntSushi/aho-corasick) | Unlicense or MIT |
| [anstyle](https://github.com/rust-cli/anstyle) | MIT or Apache-2.0 |
| [block-buffer](https://github.com/RustCrypto/utils) | MIT or Apache-2.0 |
| [cfg-if](https://github.com/rust-lang/cfg-if) | MIT or Apache-2.0 |
| [clap_builder](https://github.com/clap-rs/clap) | MIT or Apache-2.0 |
| [clap_lex](https://github.com/clap-rs/clap) | MIT or Apache-2.0 |
| [const-oid](https://github.com/RustCrypto/formats) | MIT or Apache-2.0 |
| [core_detect](https://github.com/thomcc/core_detect) | MIT or Apache-2.0 |
| [cpufeatures](https://github.com/RustCrypto/utils) | MIT or Apache-2.0 |
| [crypto-common](https://github.com/RustCrypto/traits) | MIT or Apache-2.0 |
| [digest](https://github.com/RustCrypto/traits) | MIT or Apache-2.0 |
| [hybrid-array](https://github.com/RustCrypto/hybrid-array) | MIT or Apache-2.0 |
| [itoa](https://github.com/dtolnay/itoa) | MIT or Apache-2.0 |
| [lazy_static](https://github.com/rust-lang-nursery/lazy-static.rs) | MIT or Apache-2.0 |
| [libc](https://github.com/rust-lang/libc) | MIT or Apache-2.0 |
| [memchr](https://github.com/BurntSushi/memchr) | Unlicense or MIT |
| [multiversion_no_op](https://github.com/hsivonen/multiversion_no_op) | MIT or Apache-2.0 |
| [pin-project-lite](https://github.com/taiki-e/pin-project-lite) | MIT or Apache-2.0 |
| [proc-macro2](https://github.com/dtolnay/proc-macro2) | MIT or Apache-2.0 |
| [quote](https://github.com/dtolnay/quote) | MIT or Apache-2.0 |
| [regex-automata](https://github.com/rust-lang/regex) | MIT or Apache-2.0 |
| [regex-syntax](https://github.com/rust-lang/regex) | MIT or Apache-2.0 |
| [rustversion](https://github.com/dtolnay/rustversion) | MIT or Apache-2.0 |
| [scopeguard](https://github.com/bluss/scopeguard) | MIT or Apache-2.0 |
| [serde_core](https://github.com/serde-rs/serde) | MIT or Apache-2.0 |
| [serde_derive](https://github.com/serde-rs/serde) | MIT or Apache-2.0 |
| [serde_spanned](https://github.com/toml-rs/toml) | MIT or Apache-2.0 |
| [sharded-slab](https://github.com/hawkw/sharded-slab) | MIT |
| [simdutf8](https://github.com/rusticstuff/simdutf8) | MIT or Apache-2.0 |
| [syn](https://github.com/dtolnay/syn) | MIT or Apache-2.0 |
| [thread_local](https://github.com/Amanieu/thread_local-rs) | MIT or Apache-2.0 |
| [tinyvec](https://github.com/Lokathor/tinyvec) | Zlib or MIT or Apache-2.0 |
| [toml_datetime](https://github.com/toml-rs/toml) | MIT or Apache-2.0 |
| [toml_parser](https://github.com/toml-rs/toml) | MIT or Apache-2.0 |
| [toml_writer](https://github.com/toml-rs/toml) | MIT or Apache-2.0 |
| [tracing-core](https://github.com/tokio-rs/tracing) | MIT |
| [typenum](https://github.com/paholg/typenum) | MIT or Apache-2.0 |
| [unicode-ident](https://github.com/dtolnay/unicode-ident) | (MIT or Apache-2.0) and Unicode-3.0 |
| [winnow](https://github.com/winnow-rs/winnow) | MIT |
| [zmij](https://github.com/dtolnay/zmij) | MIT |
