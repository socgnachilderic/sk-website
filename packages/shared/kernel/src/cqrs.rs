use std::future::Future;

/// Handles a command: an intention to change the state of the system.
///
/// One handler per command type. The returned future is `Send` so handlers can
/// run on a multi-threaded runtime (the web server and the CLI both use Tokio).
pub trait CommandHandler<C>: Send + Sync {
    type Output;
    type Error: std::error::Error + Send + Sync + 'static;

    fn handle(&self, command: C) -> impl Future<Output = Result<Self::Output, Self::Error>> + Send;
}

/// Handles a query: a read that never changes the state of the system.
pub trait QueryHandler<Q>: Send + Sync {
    type Output;
    type Error: std::error::Error + Send + Sync + 'static;

    fn handle(&self, query: Q) -> impl Future<Output = Result<Self::Output, Self::Error>> + Send;
}
