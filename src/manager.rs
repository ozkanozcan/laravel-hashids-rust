//! Named Hashids connections, the counterpart of `HashidsManager` in vinkla/laravel-hashids.

use std::collections::BTreeMap;
use std::fmt;

use crate::config::{ConnectionConfig, ManagerConfig};
use crate::error::{Error, Result};
use crate::hashids::{DEFAULT_ALPHABET, Hashids};

/// One configured Hashids encoder.
#[derive(Clone)]
pub struct Connection {
    name: String,
    hashids: Hashids,
}

impl fmt::Debug for Connection {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Connection")
            .field("name", &self.name)
            .finish_non_exhaustive()
    }
}

impl Connection {
    /// Build a connection from its settings.
    ///
    /// # Errors
    ///
    /// [`Error::InvalidConnection`] when the alphabet has fewer than 16 unique characters or
    /// contains a space.
    pub fn new(name: impl Into<String>, config: &ConnectionConfig) -> Result<Self> {
        let name = name.into();
        let alphabet = config.alphabet.as_deref().filter(|alphabet| !alphabet.is_empty());
        let hashids =
            Hashids::new(&config.salt, config.length, alphabet.unwrap_or(DEFAULT_ALPHABET)).map_err(|source| {
                Error::InvalidConnection {
                    name: name.clone(),
                    source,
                }
            })?;

        Ok(Self { name, hashids })
    }

    /// The connection name.
    #[must_use]
    pub fn name(&self) -> &str {
        &self.name
    }

    /// The underlying [`Hashids`] encoder.
    #[must_use]
    pub fn hashids(&self) -> &Hashids {
        &self.hashids
    }

    /// Encode numbers into one id. An empty slice gives an empty string.
    #[must_use]
    pub fn encode(&self, numbers: &[u64]) -> String {
        self.hashids.encode(numbers)
    }

    /// Encode a single number, the usual primary key case.
    #[must_use]
    pub fn encode_one(&self, number: u64) -> String {
        self.hashids.encode(&[number])
    }

    /// Decode an id into its numbers. Invalid ids give an empty vector.
    #[must_use]
    pub fn decode(&self, id: &str) -> Vec<u64> {
        self.hashids.decode(id)
    }

    /// Decode an id that holds exactly one number. Hashids re-encodes every decoded id, so the
    /// result is always the canonical spelling.
    #[must_use]
    pub fn decode_one(&self, id: &str) -> Option<u64> {
        let [number] = self.decode(id)[..] else {
            return None;
        };

        Some(number)
    }

    /// Encode a hexadecimal string (`encodeHex`). `None` for empty or non-hexadecimal input.
    #[must_use]
    pub fn encode_hex(&self, hex: &str) -> Option<String> {
        self.hashids.encode_hex(hex)
    }

    /// Decode an id made by [`encode_hex`](Self::encode_hex) (`decodeHex`).
    #[must_use]
    pub fn decode_hex(&self, id: &str) -> Option<String> {
        self.hashids.decode_hex(id)
    }
}

/// All named connections plus the default one.
///
/// ```
/// use laravel_hashids::{ConnectionConfig, HashidsManager, ManagerConfig};
///
/// let hashids = HashidsManager::new(ManagerConfig::single(ConnectionConfig::new().salt("this is my salt")))?;
///
/// assert_eq!(hashids.encode_one(2_147_483_647), "ykJWW1g");
/// assert_eq!(hashids.decode_one("ykJWW1g"), Some(2_147_483_647));
/// # Ok::<(), laravel_hashids::Error>(())
/// ```
#[derive(Debug, Clone)]
pub struct HashidsManager {
    default: Connection,
    connections: BTreeMap<String, Connection>,
}

impl HashidsManager {
    /// Build every connection up front, so a bad alphabet fails at startup instead of at the
    /// first request.
    ///
    /// # Errors
    ///
    /// [`Error::InvalidConnection`] for the first invalid connection, or
    /// [`Error::UnknownConnection`] when the default names none.
    pub fn new(config: ManagerConfig) -> Result<Self> {
        let connections = config
            .connections
            .iter()
            .map(|(name, settings)| Ok((name.clone(), Connection::new(name.clone(), settings)?)))
            .collect::<Result<BTreeMap<_, _>>>()?;

        let default = connections
            .get(&config.default)
            .cloned()
            .ok_or(Error::UnknownConnection(config.default))?;

        Ok(Self { default, connections })
    }

    /// The default connection name.
    #[must_use]
    pub fn default_name(&self) -> &str {
        self.default.name()
    }

    /// Every configured connection name, sorted.
    pub fn connection_names(&self) -> impl Iterator<Item = &str> {
        self.connections.keys().map(String::as_str)
    }

    /// A named connection.
    ///
    /// # Errors
    ///
    /// [`Error::UnknownConnection`] when the name is not configured.
    pub fn connection(&self, name: &str) -> Result<&Connection> {
        self.connections
            .get(name)
            .ok_or_else(|| Error::UnknownConnection(name.to_owned()))
    }

    /// The default connection.
    #[must_use]
    pub fn default_connection(&self) -> &Connection {
        &self.default
    }

    /// [`Connection::encode`] on the default connection.
    #[must_use]
    pub fn encode(&self, numbers: &[u64]) -> String {
        self.default.encode(numbers)
    }

    /// [`Connection::encode_one`] on the default connection.
    #[must_use]
    pub fn encode_one(&self, number: u64) -> String {
        self.default.encode_one(number)
    }

    /// [`Connection::decode`] on the default connection.
    #[must_use]
    pub fn decode(&self, id: &str) -> Vec<u64> {
        self.default.decode(id)
    }

    /// [`Connection::decode_one`] on the default connection.
    #[must_use]
    pub fn decode_one(&self, id: &str) -> Option<u64> {
        self.default.decode_one(id)
    }

    /// [`Connection::encode_hex`] on the default connection.
    #[must_use]
    pub fn encode_hex(&self, hex: &str) -> Option<String> {
        self.default.encode_hex(hex)
    }

    /// [`Connection::decode_hex`] on the default connection.
    #[must_use]
    pub fn decode_hex(&self, id: &str) -> Option<String> {
        self.default.decode_hex(id)
    }
}
