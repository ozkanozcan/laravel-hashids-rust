use std::collections::BTreeMap;

use ::laravel::config::Section;

use crate::config::{ConnectionConfig, DEFAULT_CONNECTION, ManagerConfig};

/// The `hashids` configuration section, read from the environment (`config/hashids.php`).
///
/// The environment describes the `main` connection. Add more named connections in `src/app.rs`:
///
/// ```ignore
/// .with_config(|config, _| {
///     config
///         .section_mut::<HashidsConfig>()
///         .connections
///         .insert("alternative".to_owned(), ConnectionConfig::new().salt("other salt").length(10));
/// })
/// ```
///
/// The salt is a secret: put it in `.env`, never in the repository. It is redacted from `Debug`.
#[derive(Clone, Section)]
pub struct HashidsConfig {
    /// The connection used when none is named.
    #[env("HASHIDS_CONNECTION", default = "main")]
    pub default: String,
    /// Salt of the `main` connection. Use the same value as the PHP application to keep its ids.
    #[env("HASHIDS_SALT")]
    pub salt: String,
    /// Minimum id length of the `main` connection.
    #[env("HASHIDS_LENGTH", default = 0)]
    pub length: usize,
    /// Alphabet of the `main` connection. Unset uses the Hashids default.
    #[env("HASHIDS_ALPHABET")]
    pub alphabet: Option<String>,
    /// Extra named connections, set in code. An entry named `main` replaces the environment's.
    pub connections: BTreeMap<String, ConnectionConfig>,
}

impl std::fmt::Debug for HashidsConfig {
    /// The salt and the alphabet are key material, so they are never printed.
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("HashidsConfig")
            .field("default", &self.default)
            .field("salt", &if self.salt.is_empty() { "<unset>" } else { "<redacted>" })
            .field("length", &self.length)
            .field("alphabet", &self.alphabet.as_ref().map(|_| "<redacted>"))
            .field("connections", &self.connections)
            .finish()
    }
}

impl HashidsConfig {
    /// The framework-independent settings: the environment's `main` connection plus `connections`.
    #[must_use]
    pub fn manager_config(&self) -> ManagerConfig {
        let mut connections = self.connections.clone();
        connections
            .entry(DEFAULT_CONNECTION.to_owned())
            .or_insert_with(|| ConnectionConfig {
                salt: self.salt.clone(),
                length: self.length,
                alphabet: self.alphabet.clone().filter(|alphabet| !alphabet.is_empty()),
            });

        ManagerConfig {
            default: self.default.clone(),
            connections,
        }
    }
}
