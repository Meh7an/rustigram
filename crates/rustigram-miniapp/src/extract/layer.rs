//! Tower middleware that configures [`TmaInitData`](super::TmaInitData):
//! [`BotTokenLayer`] and [`InitDataMaxAge`].

use std::task::{Context, Poll};

use axum::{http::Request, middleware::AddExtension, Extension};
use tower::{Layer, Service};

use super::BotToken;

/// Tower middleware layer that injects a [`BotToken`] extension into every
/// request.
///
/// Add this to your Axum router so that [`TmaInitData`](super::TmaInitData) can
/// read the token during extraction without coupling handlers to a specific
/// `AppState` shape.
///
/// # Example
///
/// ```rust,ignore
/// let app = Router::new()
///     .route("/tma", post(my_handler))
///     .layer(BotTokenLayer(BotToken(std::env::var("BOT_TOKEN").unwrap())));
/// ```
#[derive(Clone)]
pub struct BotTokenLayer(pub BotToken);

impl<S> Layer<S> for BotTokenLayer {
    type Service = BotTokenService<S>;

    fn layer(&self, inner: S) -> Self::Service {
        BotTokenService {
            inner,
            token: self.0.clone(),
        }
    }
}

/// Produced by [`BotTokenLayer`]. Clones the [`BotToken`] into each request's
/// extension map before delegating to the inner service.
#[derive(Clone)]
pub struct BotTokenService<S> {
    inner: S,
    token: BotToken,
}

impl<S, ReqBody> Service<Request<ReqBody>> for BotTokenService<S>
where
    S: Service<Request<ReqBody>>,
{
    type Response = S::Response;
    type Error = S::Error;
    type Future = S::Future;

    fn poll_ready(&mut self, cx: &mut Context<'_>) -> Poll<Result<(), Self::Error>> {
        self.inner.poll_ready(cx)
    }

    fn call(&mut self, mut req: Request<ReqBody>) -> Self::Future {
        req.extensions_mut().insert(self.token.clone());
        self.inner.call(req)
    }
}

/// How old initData may be before [`TmaInitData`](super::TmaInitData) refuses it.
///
/// The default is 24 hours, and it applies without this layer. Add the layer to
/// change the limit or to turn it off. Its place relative to [`BotTokenLayer`]
/// does not matter.
///
/// The age is counted from `auth_date`, which Telegram sets when the Mini App is
/// opened. A user who keeps the app open for longer than the limit gets `401`
/// until they open it again.
///
/// # Example
///
/// ```rust,ignore
/// let app = Router::new()
///     .route("/tma", post(my_handler))
///     .layer(InitDataMaxAge::from_secs(3600))
///     .layer(BotTokenLayer(BotToken(std::env::var("BOT_TOKEN").unwrap())));
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct InitDataMaxAge(Option<u64>);

impl InitDataMaxAge {
    /// Refuses initData that is older than `secs` seconds.
    pub const fn from_secs(secs: u64) -> Self {
        Self(Some(secs))
    }

    /// Accepts initData of any age.
    ///
    /// Anyone who gets hold of one valid initData string can then act as that user
    /// indefinitely, unless the handler checks `auth_date` itself.
    pub const fn unlimited() -> Self {
        Self(None)
    }

    /// The limit in the form the validators take it.
    pub(super) const fn as_secs(self) -> Option<u64> {
        self.0
    }
}

impl Default for InitDataMaxAge {
    /// 24 hours.
    fn default() -> Self {
        Self::from_secs(24 * 60 * 60)
    }
}

impl<S> Layer<S> for InitDataMaxAge {
    type Service = AddExtension<S, Self>;

    fn layer(&self, inner: S) -> Self::Service {
        Extension(*self).layer(inner)
    }
}
