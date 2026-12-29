> **A copy with one change.** This is [rustls-acme 0.16.0](https://crates.io/crates/rustls-acme/0.16.0), licensed under Apache 2.0 or MIT, for WavePost.
> `src/state.rs` and `src/resolver.rs` count time with `std::time` in place of chrono, which nobody maintains any more
> ([RUSTSEC-2026-0543](https://rustsec.org/advisories/RUSTSEC-2026-0543)). The examples and what only the tests need are left out of `Cargo.toml`.
> When a release of rustls-acme comes without chrono, delete this folder and its line under `[patch.crates-io]`.

[![Documentation](https://docs.rs/rustls-acme/badge.svg)](https://docs.rs/rustls-acme/)

TLS certificate management and serving using rustls

## License

Licensed under either of

* Apache License, Version 2.0 ([LICENSE-APACHE](LICENSE-APACHE) or http://www.apache.org/licenses/LICENSE-2.0)
* MIT license ([LICENSE-MIT](LICENSE-MIT) or http://opensource.org/licenses/MIT)

at your option.

#### Contribution

Unless you explicitly state otherwise, any contribution intentionally submitted
for inclusion in the work by you, as defined in the Apache-2.0 license, shall be
dual licensed as above, without any additional terms or conditions.
