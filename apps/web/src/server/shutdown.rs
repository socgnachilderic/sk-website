//! Stopping without cutting anyone off.

use tokio::signal;
use tokio::signal::unix::{SignalKind, signal as listen};

/// Ends when the site is asked to stop: by Docker at each update (`SIGTERM`)
/// or from the keyboard. The server then answers what it has already received
/// before it leaves.
pub async fn asked_to_stop() {
    let terminated = async {
        match listen(SignalKind::terminate()) {
            Ok(mut signal) => _ = signal.recv().await,
            Err(error) => {
                tracing::warn!(%error, "cannot listen to SIGTERM");
                std::future::pending::<()>().await;
            }
        }
    };
    tokio::select! {
        () = terminated => {}
        _ = signal::ctrl_c() => {}
    }
    tracing::info!("asked to stop: finishing the requests under way");
}
