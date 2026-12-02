//! The Laravel Rust integration, behind the `laravel` feature.
//!
//! Everything that touches the framework's API lives in this module so beta changes stay local.
//! The core ([`crate::HashidsManager`], [`crate::Connection`]) never depends on it.

mod config;
mod helpers;
mod provider;
mod routing;

pub use config::HashidsConfig;
pub use helpers::{connection, decode, decode_hex, decode_id, encode, encode_hex, encode_id, manager};
pub use provider::HashidsServiceProvider;
pub use routing::{Encoded, EncodedModel};
