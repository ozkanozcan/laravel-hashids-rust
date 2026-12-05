# laravel-hashids

> Part of **OzSuite**, open-source packages for Laravel Rust by Özkan Özcan. A community package, not an official Laravel package. See [all OzSuite packages](https://github.com/ozkanozcan/laravel-rust-packages).

[Hashids](https://hashids.org) for [Laravel Rust](https://laravel.com/rust), compatible with the ids that PHP produces:
named connections, a container singleton, encode and decode helpers and route model binding by encoded id. It is the
counterpart of the PHP package [`vinkla/laravel-hashids`](https://github.com/vinkla/laravel-hashids), so an application
moving from PHP keeps its URLs.

> **Beta notice.** Laravel Rust (`laravel-rust` 0.1.x and 0.2.x) is in beta and its API may change before 1.0. All framework
> code in this crate lives in the `integration` module behind the `laravel` feature, so a framework change only
> touches that layer. The core does not depend on the framework.

Starting a new project? The newer [Sqids](https://sqids.org) algorithm fixes known Hashids weaknesses; see the sibling
crate `laravel-sqids`. Use this crate when ids must match an existing PHP deployment.

## PHP compatibility

The same salt, minimum length and alphabet give the same ids as `new Hashids($salt, $length, $alphabet)` in PHP. The
algorithm is a port of `hashids/hashids`, the library behind `vinkla/laravel-hashids`, and `tests/php_vectors.rs` holds
the vectors of that library's PHP test suite (default and custom salt, length and alphabet, hex, 32 and 64-bit limits,
multibyte alphabets and salts, padding).

Differences: numbers are `u64` (PHP returns decimal strings above `PHP_INT_MAX`; here values up to `u64::MAX` work and
larger ones decode to nothing), and invalid input returns an empty vector or `None` instead of an empty string.

## Installation

```shell
cargo add laravel-hashids
```

Use only the core, without Laravel Rust:

```shell
cargo add laravel-hashids --no-default-features
```

## Register the provider

Laravel Rust has no package auto-discovery. Add the provider in `src/app.rs`:

```rust
use laravel::Application;
use laravel_hashids::HashidsServiceProvider;

Application::configure().with_providers(|providers| {
    providers.add(HashidsServiceProvider);
})
```

The provider registers the `hashids` config section and a `HashidsManager` singleton. The manager is built at boot, so
an invalid alphabet stops the application from starting instead of failing on the first request.

## Configuration

| Variable | Default | Meaning |
| --- | --- | --- |
| `HASHIDS_SALT` | empty | Salt of the `main` connection. Use the PHP application's value to keep its ids. |
| `HASHIDS_LENGTH` | `0` | Minimum id length (`length` in PHP). |
| `HASHIDS_ALPHABET` | Hashids default | Custom alphabet: at least 16 unique characters, no spaces. |
| `HASHIDS_CONNECTION` | `main` | The default connection name. |

The salt is a secret: keep it in `.env` and out of the repository. It is never logged, never part of an error message
and redacted from `Debug` output. The alphabet is treated the same way.

More named connections (the `connections` array of `config/hashids.php`) are set in code, in `src/app.rs`:

```rust
use laravel_hashids::{ConnectionConfig, HashidsConfig};

Application::configure().with_config(|config, _| {
    config.section_mut::<HashidsConfig>().connections.insert(
        "alternative".to_owned(),
        ConnectionConfig::new().salt("another salt").length(10),
    );
})
```

An entry named `main` replaces the one built from the environment.

## Encoding and decoding

```rust
let id = laravel_hashids::encode_id(42).await?;          // default connection, one number
let id = laravel_hashids::encode(&[1, 2, 3]).await?;     // several numbers in one id
let numbers = laravel_hashids::decode(&id).await?;       // vec![1, 2, 3]
let post_id = laravel_hashids::decode_id("jR").await?;   // Some(1), None for anything else
let id = laravel_hashids::encode_hex("507f1f77bcf86cd799439011").await?; // Option<String>

let alternative = laravel_hashids::connection("alternative").await?; // like Hashids::connection('alternative')
let id = alternative.encode_one(42);
```

Or inject the manager: `Inject<HashidsManager>`, `laravel::resolve::<HashidsManager>().await?`.

## Route model binding by encoded id

Laravel Rust's route model binding has an extension point, the `RouteModel` trait. `Hashed<T>` implements it, so a
route like `/posts/{post}` can take `/posts/jR`:

```rust
use laravel::routing::Bound;
use laravel_hashids::{Hashed, HashidsModel};

impl HashidsModel for Post {
    const PARAMETER: &'static str = "post";
    // const CONNECTION: Option<&'static str> = Some("alternative"); // default: the default connection

    fn hashid_key(&self) -> u64 {
        self.id
    }

    async fn find_by_hashid(id: u64) -> laravel::Result<Option<Self>> {
        Post::find(id).await
    }
}

// GET /posts/{post}
pub async fn show(Bound(post): Bound<Hashed<Post>>) -> String {
    post.title.clone()
}

// Build links: post.hashid().await?
```

An id that does not decode (plain numbers, another salt, tampering) or names no record answers `404`. The framework's
once-per-request lookup is shared. `Hashed<T>` dereferences to the model.

## Plain Rust

```rust
use laravel_hashids::{ConnectionConfig, HashidsManager, ManagerConfig};

let hashids = HashidsManager::new(ManagerConfig::single(
    ConnectionConfig::new().salt("this is my salt").length(8),
))?;

let id = hashids.encode_one(42);
assert_eq!(hashids.decode_one(&id), Some(42));
```

The algorithm is also available directly: `Hashids::new(salt, min_length, alphabet)?`.

Hashids is obfuscation, not encryption. Do not use it to protect sensitive data.

## Feature flags

| Feature | Default | Enables |
| --- | --- | --- |
| `laravel` | yes | `HashidsConfig`, `HashidsServiceProvider`, the container helpers and route binding. Depends on `laravel-rust` with default features off. |

## Testing

```shell
cargo test
cargo test --no-default-features
```

In an application test, build the app with `HashidsServiceProvider` and `.with_env("HASHIDS_SALT", "...")`, then
request `/posts/{encoded}` with `app.get(..)`. See `tests/laravel.rs` for a full example.

## OzSuite packages

OzSuite is a family of open-source packages for Laravel Rust, maintained by Özkan Özcan. The full, up-to-date list lives at [ozkanozcan/laravel-rust-packages](https://github.com/ozkanozcan/laravel-rust-packages).

## Support and custom work

This package is built and maintained by [Özkan Özcan](https://ozkanozcan.com). See it running in the
[live demo](https://rustdemo.ozkanozcan.com).

Need a fix sooner, a custom feature, a port of another Laravel package, or a project moved to Laravel Rust?
[Hire me](https://ozkanozcan.com/laravel-rust/?utm_source=github&utm_medium=readme&utm_campaign=laravel-hashids-rust): I reply within one working day.

## License

MIT. See [LICENSE](LICENSE).
