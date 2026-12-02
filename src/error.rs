//! Typed errors.

/// Result type used across the crate.
pub type Result<T, E = Error> = std::result::Result<T, E>;

/// Why an alphabet was rejected. The messages are those of the PHP library.
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
pub enum AlphabetError {
    /// Fewer than 16 unique characters.
    #[error("The Hashids alphabet must contain at least 16 unique characters.")]
    TooShort,
    /// The alphabet contains a space.
    #[error("The Hashids alphabet can't contain spaces.")]
    HasSpace,
}

/// Everything that can go wrong while configuring Hashids.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum Error {
    /// The requested connection is not configured (`InvalidArgumentException` in vinkla/laravel-hashids).
    #[error("Hashids connection [{0}] not configured.")]
    UnknownConnection(String),
    /// A connection's alphabet was rejected. The salt and the alphabet are never part of the message.
    #[error("Hashids connection [{name}] is misconfigured: {source}")]
    InvalidConnection {
        /// The connection name.
        name: String,
        /// Why the alphabet was rejected.
        #[source]
        source: AlphabetError,
    },
}
