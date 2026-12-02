//! Encode and decode ids without the framework. The ids match PHP's `new Hashids('this is my salt', 8)`.
//!
//! ```shell
//! cargo run --example plain --no-default-features
//! ```

use laravel_hashids::{ConnectionConfig, HashidsManager, ManagerConfig};

fn main() -> laravel_hashids::Result<()> {
    let hashids = HashidsManager::new(
        ManagerConfig::single(ConnectionConfig::new().salt("this is my salt").length(8))
            .connection("alternative", ConnectionConfig::new().salt("another salt")),
    )?;

    let id = hashids.encode_one(42);
    println!("42 -> {id} -> {:?}", hashids.decode_one(&id));

    let id = hashids.connection("alternative")?.encode(&[1, 2, 3]);
    println!("[1, 2, 3] on `alternative` -> {id}");

    Ok(())
}
