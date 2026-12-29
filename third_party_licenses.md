# Third-party licenses

Librifix uses the libraries below. Their licenses are compatible with the GNU GPL v3. They are downloaded by cargo when Librifix is built, and their code is not included in this repository.

Every library added to Librifix is listed here. The exact versions are in [Cargo.lock](Cargo.lock).

## Used directly

| Library | Used for | License |
|---|---|---|
| [serde](https://github.com/serde-rs/serde) | Converting Librifix structures to and from data | MIT or Apache-2.0 |
| [serde_json](https://github.com/serde-rs/json) | The JSON format | MIT or Apache-2.0 |
| [sha2](https://github.com/RustCrypto/hashes) | Identifying paragraphs by their content | MIT or Apache-2.0 |

## Needed by these libraries

| Library | License |
|---|---|
| [block-buffer, cpufeatures](https://github.com/RustCrypto/utils) | MIT or Apache-2.0 |
| [cfg-if](https://github.com/rust-lang/cfg-if) | MIT or Apache-2.0 |
| [const-oid](https://github.com/RustCrypto/formats) | MIT or Apache-2.0 |
| [crypto-common, digest](https://github.com/RustCrypto/traits) | MIT or Apache-2.0 |
| [hybrid-array](https://github.com/RustCrypto/hybrid-array) | MIT or Apache-2.0 |
| [itoa](https://github.com/dtolnay/itoa) | MIT or Apache-2.0 |
| [libc](https://github.com/rust-lang/libc) | MIT or Apache-2.0 |
| [memchr](https://github.com/BurntSushi/memchr) | Unlicense or MIT |
| [proc-macro2](https://github.com/dtolnay/proc-macro2) | MIT or Apache-2.0 |
| [quote](https://github.com/dtolnay/quote) | MIT or Apache-2.0 |
| [serde_core, serde_derive](https://github.com/serde-rs/serde) | MIT or Apache-2.0 |
| [syn](https://github.com/dtolnay/syn) | MIT or Apache-2.0 |
| [typenum](https://github.com/paholg/typenum) | MIT or Apache-2.0 |
| [unicode-ident](https://github.com/dtolnay/unicode-ident) | (MIT or Apache-2.0) and Unicode-3.0 |
| [zmij](https://github.com/dtolnay/zmij) | MIT |
