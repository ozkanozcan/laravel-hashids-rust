//! The framework-independent core: connections, helpers, errors and secrecy.

use laravel_hashids::{ConnectionConfig, Error, HashidsManager, ManagerConfig};

const SALT: &str = "this is my salt";

fn manager() -> HashidsManager {
    HashidsManager::new(
        ManagerConfig::single(ConnectionConfig::new().salt(SALT))
            .connection("padded", ConnectionConfig::new().salt(SALT).length(12))
            .connection(
                "custom",
                ConnectionConfig::new()
                    .salt(SALT)
                    .alphabet("xzal86grmb4jhysfoqp3we7291kuct5iv0nd"),
            ),
    )
    .expect("valid configuration")
}

#[test]
fn connections_have_their_own_settings() {
    let hashids = manager();

    assert_eq!(hashids.default_name(), "main");
    assert_eq!(hashids.encode_one(2_147_483_647), "ykJWW1g");
    assert_eq!(
        hashids.connection("padded").expect("configured").encode_one(1),
        "DngB0NV05ev1"
    );

    let custom = hashids.connection("custom").expect("configured");
    let id = custom.encode_one(1);
    assert!(id.chars().all(|c| "xzal86grmb4jhysfoqp3we7291kuct5iv0nd".contains(c)));
    assert_eq!(custom.decode_one(&id), Some(1));
    assert_eq!(custom.name(), "custom");
}

#[test]
fn decode_one_demands_exactly_one_number() {
    let hashids = manager();

    assert_eq!(hashids.decode_one(&hashids.encode_one(7)), Some(7));
    assert_eq!(hashids.decode_one(&hashids.encode(&[1, 2, 3])), None);
    assert_eq!(hashids.decode_one("nonsense"), None);
    assert_eq!(hashids.decode(&hashids.encode(&[1, 2, 3])), vec![1, 2, 3]);
}

#[test]
fn hex_helpers_round_trip() {
    let hashids = manager();
    let id = hashids.encode_hex("507f1f77bcf86cd799439011").expect("hex");

    assert_eq!(hashids.decode_hex(&id).as_deref(), Some("507f1f77bcf86cd799439011"));
    assert_eq!(hashids.encode_hex("not hex"), None);
}

#[test]
fn the_default_can_be_changed() {
    let hashids = HashidsManager::new(
        ManagerConfig::default()
            .connection("padded", ConnectionConfig::new().length(8))
            .default_connection("padded"),
    )
    .expect("valid configuration");

    assert_eq!(hashids.default_name(), "padded");
    assert!(hashids.encode_one(1).len() >= 8);
    assert_eq!(hashids.connection_names().collect::<Vec<_>>(), ["main", "padded"]);
}

#[test]
fn unknown_and_invalid_connections_are_typed_errors() {
    let hashids = manager();
    assert_eq!(
        hashids.connection("nope").unwrap_err(),
        Error::UnknownConnection("nope".to_owned())
    );
    assert_eq!(
        hashids.connection("nope").unwrap_err().to_string(),
        "Hashids connection [nope] not configured."
    );

    let missing = HashidsManager::new(ManagerConfig::default().default_connection("nope"));
    assert_eq!(missing.unwrap_err(), Error::UnknownConnection("nope".to_owned()));

    let error = HashidsManager::new(ManagerConfig::single(
        ConnectionConfig::new().salt(SALT).alphabet("abc"),
    ))
    .unwrap_err();
    assert!(
        matches!(error, Error::InvalidConnection { ref name, .. } if name == "main"),
        "{error}"
    );
    assert!(!error.to_string().contains(SALT));
}

#[test]
fn an_empty_alphabet_means_the_default_one() {
    let hashids = HashidsManager::new(ManagerConfig::single(ConnectionConfig::new().alphabet(""))).expect("valid");

    assert_eq!(hashids.encode_one(1), "jR");
}

#[test]
fn debug_output_never_shows_the_salt_or_alphabet() {
    let settings = ConnectionConfig::new()
        .salt(SALT)
        .alphabet("xzal86grmb4jhysfoqp3we7291kuct5iv0nd");
    let manager = ManagerConfig::single(settings.clone());

    for output in [format!("{settings:?}"), format!("{manager:?}")] {
        assert!(!output.contains(SALT), "{output}");
        assert!(!output.contains("xzal86"), "{output}");
    }
    assert!(!format!("{:?}", HashidsManager::new(manager).expect("valid")).contains(SALT));
}
