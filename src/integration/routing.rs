use std::ops::{Deref, DerefMut};

use ::laravel::routing::RouteModel;

use crate::manager::{Connection, HashidsManager};

/// A record that a route parameter names by its Hashids-encoded id, such as `/posts/{post}` with
/// `/posts/jR`.
///
/// Implement this for your model, then take `Bound<Hashed<Post>>` in the handler. A value that
/// does not decode (wrong salt, tampering, plain numbers) or names no record answers `404`,
/// exactly as `Bound` does for plain keys.
///
/// ```ignore
/// use laravel::routing::Bound;
/// use laravel_hashids::{Hashed, HashidsModel};
///
/// impl HashidsModel for Post {
///     const PARAMETER: &'static str = "post";
///
///     fn hashid_key(&self) -> u64 {
///         self.id
///     }
///
///     async fn find_by_hashid(id: u64) -> laravel::Result<Option<Self>> {
///         Post::find(id).await
///     }
/// }
///
/// // GET /posts/{post}
/// pub async fn show(Bound(post): Bound<Hashed<Post>>) -> String {
///     post.title.clone()
/// }
/// ```
pub trait HashidsModel: Clone + Send + Sync + 'static {
    /// The route parameter that holds the encoded id, such as `"post"` for `/posts/{post}`.
    const PARAMETER: &'static str;

    /// The connection that encodes this model's ids. `None` uses the default connection.
    const CONNECTION: Option<&'static str> = None;

    /// The number that is encoded, usually the primary key.
    ///
    /// Named `hashid_key` (not `id`) so a model can also implement `laravel_sqids::EncodedModel` without ambiguous calls.
    fn hashid_key(&self) -> u64;

    /// The record with this id, or `None` when no record has it.
    ///
    /// # Errors
    ///
    /// Fails when the record cannot be looked up, such as when the database is down.
    fn find_by_hashid(id: u64) -> impl Future<Output = ::laravel::Result<Option<Self>>> + Send;

    /// This record's encoded id, for building links.
    ///
    /// # Errors
    ///
    /// Fails when the manager is unavailable or the connection is not configured.
    fn hashid(&self) -> impl Future<Output = ::laravel::Result<String>> + Send {
        let id = self.hashid_key();

        async move {
            let manager = ::laravel::resolve::<HashidsManager>().await?;

            Ok(select::<Self>(&manager)?.encode_one(id))
        }
    }
}

fn select<T: HashidsModel>(manager: &HashidsManager) -> crate::Result<&Connection> {
    match T::CONNECTION {
        Some(name) => manager.connection(name),
        None => Ok(manager.default_connection()),
    }
}

/// Wraps an [`HashidsModel`] so route model binding finds it by encoded id: `Bound<Hashed<Post>>`.
///
/// It implements [`RouteModel`], which is the framework's extension point for route model binding,
/// so it shares the framework's once-per-request lookup and its `404` behaviour. It dereferences to
/// the model.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash)]
pub struct Hashed<T>(pub T);

impl<T> Hashed<T> {
    /// The wrapped model.
    #[must_use]
    pub fn into_inner(self) -> T {
        self.0
    }
}

impl<T> Deref for Hashed<T> {
    type Target = T;

    fn deref(&self) -> &T {
        &self.0
    }
}

impl<T> DerefMut for Hashed<T> {
    fn deref_mut(&mut self) -> &mut T {
        &mut self.0
    }
}

impl<T: HashidsModel> RouteModel for Hashed<T> {
    const PARAMETER: &'static str = T::PARAMETER;

    type Key = String;

    async fn find(key: String) -> ::laravel::Result<Option<Self>> {
        let manager = ::laravel::resolve::<HashidsManager>().await?;
        let Some(id) = select::<T>(&manager)?.decode_one(&key) else {
            return Ok(None);
        };

        Ok(T::find_by_hashid(id).await?.map(Self))
    }
}
