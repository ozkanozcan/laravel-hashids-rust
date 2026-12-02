//! Hashids for [Laravel Rust](https://laravel.com/rust), compatible with the ids that PHP produces.
//!
//! It is the counterpart of [`vinkla/laravel-hashids`](https://github.com/vinkla/laravel-hashids)
//! and uses the classic [Hashids](https://hashids.org) algorithm, so an application moving from
//! PHP keeps its URLs: the same salt, minimum length and alphabet give the same ids as
//! `new Hashids($salt, $length, $alphabet)`. The algorithm is a port of `hashids/hashids` and is
//! checked against the vectors of its PHP test suite.
//!
//! The crate has two layers:
//!
//! - The **core** ([`Hashids`], [`HashidsManager`], [`Connection`], [`ConnectionConfig`],
//!   [`Error`]) does not depend on any framework and compiles with `--no-default-features`.
//! - The **`laravel` feature** (on by default) adds [`integration`]: the `hashids` config section
//!   read from `HASHIDS_*` variables, the [`HashidsServiceProvider`], container helpers
//!   ([`encode_id`], [`decode_id`], ...) and route model binding by encoded id
//!   ([`EncodedModel`] with [`Encoded`]).
//!
//! The salt is a secret: it never appears in logs, errors or `Debug` output.
//!
//! Hashids is obfuscation, not encryption. Do not use it to protect sensitive data.

mod config;
mod error;
mod hashids;
mod manager;

#[cfg(feature = "laravel")]
pub mod integration;

pub use config::{ConnectionConfig, DEFAULT_CONNECTION, ManagerConfig};
pub use error::{AlphabetError, Error, Result};
pub use hashids::{DEFAULT_ALPHABET, Hashids};
pub use manager::{Connection, HashidsManager};

#[cfg(feature = "laravel")]
pub use integration::{
    Encoded, EncodedModel, HashidsConfig, HashidsServiceProvider, connection, decode, decode_hex, decode_id, encode,
    encode_hex, encode_id, manager,
};
