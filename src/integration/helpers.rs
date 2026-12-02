use ::laravel::container::Inject;

use crate::manager::{Connection, HashidsManager};

/// The [`HashidsManager`] singleton.
///
/// # Errors
///
/// Fails when [`HashidsServiceProvider`](crate::HashidsServiceProvider) is not registered or the
/// configuration is invalid.
pub async fn manager() -> ::laravel::Result<Inject<HashidsManager>> {
    ::laravel::resolve::<HashidsManager>().await
}

/// A copy of a named connection, like `Hashids::connection('name')`.
///
/// # Errors
///
/// Fails when the connection is not configured.
pub async fn connection(name: &str) -> ::laravel::Result<Connection> {
    Ok(manager().await?.connection(name)?.clone())
}

/// Encode numbers on the default connection.
///
/// # Errors
///
/// Fails when the manager is unavailable.
pub async fn encode(numbers: &[u64]) -> ::laravel::Result<String> {
    Ok(manager().await?.encode(numbers))
}

/// Encode one number (a primary key) on the default connection.
///
/// # Errors
///
/// Fails when the manager is unavailable.
pub async fn encode_id(number: u64) -> ::laravel::Result<String> {
    Ok(manager().await?.encode_one(number))
}

/// Decode an id on the default connection. Invalid ids give an empty vector.
///
/// # Errors
///
/// Fails when the manager is unavailable.
pub async fn decode(id: &str) -> ::laravel::Result<Vec<u64>> {
    Ok(manager().await?.decode(id))
}

/// Decode an id that holds exactly one number, on the default connection.
///
/// # Errors
///
/// Fails when the manager is unavailable.
pub async fn decode_id(id: &str) -> ::laravel::Result<Option<u64>> {
    Ok(manager().await?.decode_one(id))
}

/// Encode a hexadecimal string (such as a MongoDB ObjectId) on the default connection.
/// `None` for empty or non-hexadecimal input.
///
/// # Errors
///
/// Fails when the manager is unavailable.
pub async fn encode_hex(hex: &str) -> ::laravel::Result<Option<String>> {
    Ok(manager().await?.encode_hex(hex))
}

/// Decode an id made by [`encode_hex`] on the default connection.
///
/// # Errors
///
/// Fails when the manager is unavailable.
pub async fn decode_hex(id: &str) -> ::laravel::Result<Option<String>> {
    Ok(manager().await?.decode_hex(id))
}
