use ::laravel::config::{Config, Env};
use ::laravel::container::{Container, Registrar};
use ::laravel::foundation::ServiceProvider;

use crate::integration::config::HashidsConfig;
use crate::manager::HashidsManager;

/// Registers the `hashids` config section and the [`HashidsManager`] singleton.
///
/// ```ignore
/// Application::configure().with_providers(|providers| {
///     providers.add(laravel_hashids::HashidsServiceProvider);
/// })
/// ```
///
/// Resolve the manager with `laravel::resolve::<HashidsManager>().await?` or `Inject<HashidsManager>`,
/// or use the helpers [`encode_id`](crate::encode_id) and [`decode_id`](crate::decode_id).
/// The manager is built at boot, so an invalid alphabet stops the application from starting.
#[derive(Debug, Clone, Copy, Default)]
pub struct HashidsServiceProvider;

impl ServiceProvider for HashidsServiceProvider {
    fn config(&self, config: &mut Config, env: &Env) {
        config.discover(env!("CARGO_CRATE_NAME"), env);
    }

    fn register(&self, app: &mut Registrar) {
        app.singleton(async |app| {
            let settings = app.config().section::<HashidsConfig>();

            Ok(HashidsManager::new(settings.manager_config())?)
        });
    }

    async fn boot(&self, app: &Container) -> ::laravel::Result<()> {
        app.resolve::<HashidsManager>().await?;

        Ok(())
    }
}
