#![allow(
    clippy::unused_async_trait_impl,
    reason = "`#[server]` generates a browser-side stub with nothing to await"
)]

//! Counting a page read, and the owner's traffic report.

use leptos::prelude::*;

use super::TrafficView;
use crate::i18n::Locale;

/// A public page was read. The page sends only its address, whether the
/// reader came from another page of the site, and the referrer's host,
/// which is classified into a family then forgotten. Robots, the owner and
/// private pages are not counted; nothing answers whether it was.
#[server]
pub(crate) async fn count_page_view(
    path: String,
    within_site: bool,
    referrer_host: Option<String>,
) -> Result<(), ServerFnError> {
    use audience_application::CountPageView;
    use axum::http::{HeaderMap, header};
    use sk_kernel::CommandHandler;

    use crate::app::routes::counted_page;
    use crate::server::session::{actor, app_state};

    let Some(page) = counted_page(&path) else {
        return Ok(());
    };
    let state = app_state()?;
    let headers: HeaderMap = leptos_axum::extract().await?;
    let user_agent = headers
        .get(header::USER_AGENT)
        .and_then(|agent| agent.to_str().ok())
        .map(str::to_owned);
    let own_host = state
        .site()
        .origin()
        .split("://")
        .nth(1)
        .unwrap_or_default()
        .split([':', '/'])
        .next()
        .unwrap_or_default()
        .to_owned();
    state
        .count_page_view
        .handle(CountPageView {
            actor: actor().await?,
            page,
            within_site,
            referrer_host,
            own_host,
            user_agent,
        })
        .await
        .map(|_| ())
        .map_err(|error| {
            tracing::error!(?error, "cannot count a page read");
            ServerFnError::new("cannot count a page read")
        })
}

/// The traffic of the last `days` days, today included, and of the period
/// before, to compare. Anyone but the owner is sent to the sign-in page.
#[server]
pub(crate) async fn fetch_traffic(
    language: Locale,
    days: u16,
) -> Result<TrafficView, ServerFnError> {
    use audience_application::GetTraffic;
    use chrono::{Days, Utc};
    use sk_kernel::QueryHandler;

    use crate::server::session::{app_state, owner_or_sign_in};

    let actor = owner_or_sign_in(language).await?;
    let days = u64::from(days.clamp(1, 180));
    let to = Utc::now().date_naive();
    let from = to - Days::new(days - 1);
    let state = app_state()?;
    let report = |from, to| {
        state.get_traffic.handle(GetTraffic {
            actor: actor.clone(),
            from,
            to,
        })
    };
    let failed = |error| {
        tracing::error!(?error, "cannot read the traffic");
        ServerFnError::new("cannot read the traffic")
    };
    // A day more on each side, so the browser can sort the hours into its
    // own days whatever its time zone.
    let around = report(from - Days::new(days + 1), to + Days::new(1))
        .await
        .map_err(failed)?;
    let period = report(from, to).await.map_err(failed)?;
    Ok(TrafficView::new(&around, &period))
}
