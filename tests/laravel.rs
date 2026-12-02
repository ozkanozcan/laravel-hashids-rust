//! The Laravel Rust integration: provider, config section, container, helpers and route binding.
#![cfg(feature = "laravel")]

use std::sync::Arc;

use laravel::foundation::ApplicationBuilder;
use laravel::routing::Bound;
use laravel::testing::prelude::*;
use laravel_hashids::{ConnectionConfig, Hashed, HashidsConfig, HashidsManager, HashidsModel, HashidsServiceProvider};

const SALT: &str = "this is my salt";
const ALPHABET: &str = "xzal86grmb4jhysfoqp3we7291kuct5iv0nd";

fn configure() -> ApplicationBuilder {
    Application::configure()
        .for_testing(env!("CARGO_MANIFEST_DIR"))
        .with_providers(|providers| {
            providers.add(HashidsServiceProvider);
        })
        .with_env("HASHIDS_SALT", SALT)
}

fn create() -> Application {
    configure().create()
}

#[laravel::test(app = create)]
async fn the_manager_is_resolved_from_the_container(app: Application) {
    let hashids = app.resolve::<HashidsManager>().await;

    assert_eq!(hashids.default_name(), "main");
    assert_eq!(hashids.encode_one(2_147_483_647), "ykJWW1g");
}

#[laravel::test(app = create)]
async fn the_manager_is_a_singleton(app: Application) {
    let first: Arc<HashidsManager> = app.resolve::<HashidsManager>().await.into();
    let second: Arc<HashidsManager> = app.resolve::<HashidsManager>().await.into();

    assert!(Arc::ptr_eq(&first, &second));
}

#[laravel::test]
async fn the_config_section_reads_the_php_environment_variables() {
    let app = configure()
        .with_envs([("HASHIDS_LENGTH", "30"), ("HASHIDS_ALPHABET", ALPHABET)])
        .create();

    let section = app.config().section::<HashidsConfig>().clone();
    let hashids = app.resolve::<HashidsManager>().await;

    assert_eq!(section.salt, SALT);
    assert_eq!(section.length, 30);
    assert_eq!(section.alphabet.as_deref(), Some(ALPHABET));
    // The same value as `new Hashids('this is my salt', 30, 'xzal86...')` in PHP.
    assert_eq!(hashids.encode(&[1, 2, 3]), "18apy3wlqkjvd5h1id7mn5ore2d06b");

    let debug = format!("{section:?}");
    assert!(!debug.contains(SALT), "{debug}");
    assert!(!debug.contains(ALPHABET), "{debug}");
}

#[laravel::test]
async fn the_config_section_has_defaults() {
    let app = Application::configure()
        .for_testing(env!("CARGO_MANIFEST_DIR"))
        .with_providers(|providers| {
            providers.add(HashidsServiceProvider);
        })
        .create();
    let section = app.config().section::<HashidsConfig>().clone();

    assert_eq!(section.default, "main");
    assert_eq!(section.salt, "");
    assert_eq!(section.length, 0);
    assert_eq!(section.alphabet, None);
    assert!(section.connections.is_empty());
    assert_eq!(app.resolve::<HashidsManager>().await.encode_one(1), "jR");
}

#[laravel::test]
async fn named_connections_come_from_the_section_and_the_default_can_be_chosen() {
    let app = configure()
        .with_env("HASHIDS_CONNECTION", "alternative")
        .with_config(|config, _| {
            config.section_mut::<HashidsConfig>().connections.insert(
                "alternative".to_owned(),
                ConnectionConfig::new().salt("other").length(11),
            );
        })
        .create();

    let hashids = app.resolve::<HashidsManager>().await;

    assert_eq!(hashids.default_name(), "alternative");
    assert!(hashids.encode_one(5).len() >= 11);
    assert_eq!(
        hashids
            .connection("main")
            .expect("env connection")
            .encode_one(2_147_483_647),
        "ykJWW1g"
    );
}

#[laravel::test]
async fn an_invalid_alphabet_stops_the_application_at_boot_without_leaking_the_salt() {
    let app = configure().with_env("HASHIDS_ALPHABET", "abc").create();
    let error = app.boot().await.expect_err("boot fails").to_string();

    assert!(error.contains("main"), "{error}");
    assert!(!error.contains(SALT), "{error}");
}

#[laravel::test(app = create)]
async fn the_helpers_use_the_container(app: Application) -> laravel::Result<()> {
    app.scope(async || {
        let id = laravel_hashids::encode(&[1, 2, 3]).await?;
        assert_eq!(laravel_hashids::decode(&id).await?, vec![1, 2, 3]);
        assert_eq!(laravel_hashids::encode_id(2_147_483_647).await?, "ykJWW1g");
        assert_eq!(laravel_hashids::decode("ykJWW1g").await?, vec![2_147_483_647]);
        assert_eq!(laravel_hashids::decode_id("ykJWW1g").await?, Some(2_147_483_647));
        assert_eq!(laravel_hashids::decode_id("nonsense").await?, None);
        assert_eq!(
            laravel_hashids::connection("main").await?.encode_one(2_147_483_647),
            "ykJWW1g"
        );
        assert!(laravel_hashids::connection("nope").await.is_err());

        let id = laravel_hashids::encode_hex("deadbeef").await?.expect("hex");
        assert_eq!(laravel_hashids::decode_hex(&id).await?.as_deref(), Some("deadbeef"));

        Ok::<_, laravel::Error>(())
    })
    .await
}

#[derive(Clone, Debug)]
struct Post {
    id: u64,
}

impl HashidsModel for Post {
    const PARAMETER: &'static str = "post";

    fn hashid_key(&self) -> u64 {
        self.id
    }

    async fn find_by_hashid(id: u64) -> laravel::Result<Option<Self>> {
        Ok((1..=3).contains(&id).then_some(Post { id }))
    }
}

#[derive(Clone, Debug)]
struct Secret {
    id: u64,
}

impl HashidsModel for Secret {
    const PARAMETER: &'static str = "secret";
    const CONNECTION: Option<&'static str> = Some("secrets");

    fn hashid_key(&self) -> u64 {
        self.id
    }

    async fn find_by_hashid(id: u64) -> laravel::Result<Option<Self>> {
        Ok(Some(Secret { id }))
    }
}

async fn show_post(Bound(post): Bound<Hashed<Post>>) -> String {
    format!("post {}", post.id)
}

async fn show_secret(Bound(secret): Bound<Hashed<Secret>>) -> String {
    format!("secret {}", secret.id)
}

fn routed() -> Application {
    configure()
        .with_config(|config, _| {
            config.section_mut::<HashidsConfig>().connections.insert(
                "secrets".to_owned(),
                ConnectionConfig::new().salt("secrets salt").length(8),
            );
        })
        .with_routing(|routing, _| {
            routing.web(|route| {
                route.get("/posts/{post}", show_post);
                route.get("/secrets/{secret}", show_secret);
            });
        })
        .create()
}

#[tokio::test]
async fn a_route_parameter_takes_an_encoded_id() {
    let app = routed();
    let id = app
        .scope(async || Post { id: 2 }.hashid().await)
        .await
        .expect("encodes");

    app.get(format!("/posts/{id}")).await.assert_ok().assert_see("post 2");
}

#[tokio::test]
async fn invalid_unknown_and_foreign_ids_answer_404() {
    let app = routed();

    // Plain numbers, nonsense and an id made with another salt are all 404.
    let foreign = laravel_hashids::Hashids::new("another salt", 0, laravel_hashids::DEFAULT_ALPHABET)
        .expect("valid")
        .encode(&[2]);
    for value in ["2", "laravel", foreign.as_str()] {
        app.get(format!("/posts/{value}")).await.assert_not_found();
    }
    let missing = app
        .scope(async || laravel_hashids::encode_id(99).await)
        .await
        .expect("encodes");
    app.get(format!("/posts/{missing}")).await.assert_not_found();
}

#[tokio::test]
async fn a_model_can_pick_its_connection() {
    let app = routed();
    let id = app
        .scope(async || Secret { id: 5 }.hashid().await)
        .await
        .expect("encodes");
    let default_id = app
        .scope(async || laravel_hashids::encode_id(5).await)
        .await
        .expect("encodes");

    assert_ne!(id, default_id);
    assert!(id.len() >= 8);
    app.get(format!("/secrets/{id}"))
        .await
        .assert_ok()
        .assert_see("secret 5");
    app.get(format!("/secrets/{default_id}")).await.assert_not_found();
}
