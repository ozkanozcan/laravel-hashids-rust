//! Framework-independent settings, mirroring the `connections` array of `config/hashids.php`.

use std::collections::BTreeMap;
use std::fmt;

/// The connection used when none is named, like `default` in `config/hashids.php`.
pub const DEFAULT_CONNECTION: &str = "main";

/// Settings of one named connection: `salt`, `length` and `alphabet`, as in `config/hashids.php`.
///
/// Ids are identical to PHP's `new Hashids($salt, $length, $alphabet)` for the same three values.
///
/// ```
/// use laravel_hashids::ConnectionConfig;
///
/// let settings = ConnectionConfig::new().salt("this is my salt").length(30);
/// # let _ = settings;
/// ```
#[derive(Clone, PartialEq, Eq, Default)]
pub struct ConnectionConfig {
    /// The salt. A secret: it is never logged, printed or included in errors.
    pub salt: String,
    /// The minimum id length, `length` in PHP. `0` means no padding.
    pub length: usize,
    /// A custom alphabet. `None` uses the Hashids default (letters and digits).
    pub alphabet: Option<String>,
}

impl ConnectionConfig {
    /// Default settings: no salt, no padding, the default alphabet.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Set the salt.
    #[must_use]
    pub fn salt(mut self, salt: impl Into<String>) -> Self {
        self.salt = salt.into();
        self
    }

    /// Pad ids to at least this many characters.
    #[must_use]
    pub fn length(mut self, length: usize) -> Self {
        self.length = length;
        self
    }

    /// Use a custom alphabet.
    #[must_use]
    pub fn alphabet(mut self, alphabet: impl Into<String>) -> Self {
        self.alphabet = Some(alphabet.into());
        self
    }
}

impl fmt::Debug for ConnectionConfig {
    /// The salt and the alphabet are key material, so they are never printed.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("ConnectionConfig")
            .field("salt", &if self.salt.is_empty() { "<unset>" } else { "<redacted>" })
            .field("length", &self.length)
            .field("alphabet", &self.alphabet.as_ref().map(|_| "<redacted>"))
            .finish()
    }
}

/// The default connection name and every named connection.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ManagerConfig {
    /// The connection that [`HashidsManager::encode`](crate::HashidsManager::encode) and friends use.
    pub default: String,
    /// All connections by name.
    pub connections: BTreeMap<String, ConnectionConfig>,
}

impl Default for ManagerConfig {
    /// One `main` connection with default settings.
    fn default() -> Self {
        Self::single(ConnectionConfig::default())
    }
}

impl ManagerConfig {
    /// A manager with only the `main` connection.
    #[must_use]
    pub fn single(connection: ConnectionConfig) -> Self {
        Self {
            default: DEFAULT_CONNECTION.to_owned(),
            connections: BTreeMap::from([(DEFAULT_CONNECTION.to_owned(), connection)]),
        }
    }

    /// Add or replace a named connection.
    #[must_use]
    pub fn connection(mut self, name: impl Into<String>, connection: ConnectionConfig) -> Self {
        self.connections.insert(name.into(), connection);
        self
    }

    /// Choose the default connection.
    #[must_use]
    pub fn default_connection(mut self, name: impl Into<String>) -> Self {
        self.default = name.into();
        self
    }
}
