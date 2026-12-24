# Changelog

All notable changes to this project are documented here. The format follows
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/) and the project follows
[Semantic Versioning](https://semver.org/) (0.x releases may change the API between minor versions).

## [0.2.4] - 2026-12-25

### Changed

- Accept Laravel Rust 0.5 as well as 0.1 to 0.4 (`laravel-rust = ">=0.1, <0.6"`). No code changes; the package builds
  and its tests pass on 0.5.

## [0.2.3] - 2026-12-18

### Changed

- The `laravel` feature now accepts Laravel Rust 0.4 as well as 0.1 to 0.3 (`laravel-rust = ">=0.1, <0.5"`). No
  code changes; the package builds and its tests pass on 0.4.

## [0.2.2] - 2026-12-09

### Changed

- The `laravel` feature now accepts Laravel Rust 0.3 as well as 0.1 and 0.2 (`laravel-rust = ">=0.1, <0.4"`). No
  code changes; the package builds and its tests pass on 0.3.

## [0.2.1] - 2026-12-05

### Changed

- The `laravel` feature now accepts Laravel Rust 0.2 as well as 0.1 (`laravel-rust = ">=0.1, <0.3"`). No code
  changes; the package builds and its tests pass on both lines.

## [0.2.0] - 2026-12-02

### Changed

- **Breaking:** the route model binding names no longer clash with `laravel-sqids`, so one model can implement both. `EncodedModel` is now `HashidsModel`, `Encoded<T>` is now `Hashed<T>`, `EncodedModel::id` is `hashid_key`, `find_by_id` is `find_by_hashid` and `encoded_id` is `hashid`. No deprecated aliases are provided because an alias would bring the clash back. Migrating: replace the old names in imports, `impl` blocks and handler signatures. This release should be versioned 0.2.0.

## [0.1.1] - 2026-12-02

### Changed

- README states that this is a community package, not an official Laravel package, and links to the full list of OzSuite packages.
- Ship a NOTICE file with the MIT license of the PHP hashids library this algorithm is ported from.

## [0.1.0] - 2026-12-02

First release. The Rust counterpart of the PHP package `vinkla/laravel-hashids`.

### Added

- `Hashids`, a character-by-character port of the PHP `Hashids\Hashids` class: salt, minimum length, custom alphabet,
  multibyte alphabets and salts, `u64` numbers and `encode_hex` / `decode_hex`. It is checked against the vectors of
  the PHP test suite, so ids made by a PHP application keep working.
- `HashidsManager` with named connections (`salt`, `length`, `alphabet` per connection) and a default connection.
  `Connection` has `encode`, `encode_one`, `decode`, `decode_one`, `encode_hex` and `decode_hex`.
- `laravel` feature (default): `HashidsConfig` section (`HASHIDS_SALT`, `HASHIDS_LENGTH`, `HASHIDS_ALPHABET`,
  `HASHIDS_CONNECTION`), `HashidsServiceProvider` (manager singleton, validated at boot) and the container helpers
  `encode`, `encode_id`, `decode`, `decode_id`, `encode_hex`, `decode_hex`, `connection` and `manager`.
- Route model binding by encoded id: implement `EncodedModel` for a model and take `Bound<Encoded<Post>>` in a
  handler. `Encoded` implements the framework's `RouteModel`, so it shares the framework's lookup and `404` behaviour.
- The salt and the alphabet are redacted from `Debug` output and never appear in errors.

### Differences from the PHP package

- Numbers are `u64`. PHP returns decimal strings for values above `PHP_INT_MAX` through GMP or BCMath; in Rust those up
  to `u64::MAX` decode to numbers, larger ones decode to nothing.
- Invalid input is a typed result: `encode_hex` and `decode_hex` return `Option` instead of an empty string, and an
  unknown connection is `Error::UnknownConnection`.
- Connections beyond `main` are configured in code (`HashidsConfig::connections`) instead of `config/hashids.php`.
