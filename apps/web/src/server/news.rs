//! Tells the people of a project what happened on it, by email, once things
//! have been quiet for a while. What is due is read from the database: a
//! restart loses nothing.

use std::time::Duration;

use client_application::SendNews;
use sk_kernel::CommandHandler;

use super::AppState;

const EVERY: Duration = Duration::from_mins(1);
/// After a failure the email service is left alone for a while.
const AFTER_A_FAILURE: Duration = Duration::from_mins(10);

/// Sends what is due every minute, for as long as the server runs.
pub async fn send_news_on_time(state: AppState) {
    // A service out of order is told once, not at each round.
    let mut failing = false;

    loop {
        let round = state
            .news
            .handle(SendNews {
                now: chrono::Utc::now(),
            })
            .await;

        let failed = match round {
            Ok(round) => {
                if round.sent > 0 {
                    tracing::info!(count = round.sent, "news of the projects sent");
                }

                if round.failed > 0 && !failing {
                    tracing::warn!(
                        count = round.failed,
                        "news of the projects did not leave, they are tried again"
                    );
                }

                round.failed > 0
            }
            Err(error) => {
                if !failing {
                    tracing::error!(%error, "cannot tell the news of the projects");
                }

                true
            }
        };

        failing = failed;
        tokio::time::sleep(if failed { AFTER_A_FAILURE } else { EVERY }).await;
    }
}
