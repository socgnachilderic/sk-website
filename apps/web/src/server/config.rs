use std::fmt;

/// Settings of the public site, read from the environment at start-up.
#[derive(Debug, Clone)]
pub struct SiteConfig {
    origin: String,
    behind_proxy: bool,
    hosting: Option<String>,
}

/// Why the site settings are invalid.
#[derive(Debug, PartialEq, Eq)]
pub struct InvalidOrigin(String);

impl fmt::Display for InvalidOrigin {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            formatter,
            "SITE_URL must be an http(s) origin without a path, such as https://example.com: got {:?}",
            self.0
        )
    }
}

impl std::error::Error for InvalidOrigin {}

impl SiteConfig {
    /// Development fallback when `SITE_URL` is not set: a domain name, not an
    /// IP address, which passkeys refuse.
    const LOCAL_ORIGIN: &str = "http://localhost:3100";

    /// # Errors
    ///
    /// Returns [`InvalidOrigin`] when `origin` is not `http(s)://host[:port]`.
    pub fn new(origin: &str) -> Result<Self, InvalidOrigin> {
        let origin = origin.trim().trim_end_matches('/');
        let host = origin
            .strip_prefix("https://")
            .or_else(|| origin.strip_prefix("http://"))
            .ok_or_else(|| InvalidOrigin(origin.to_owned()))?;

        if host.is_empty() || host.contains(['/', '?', '#', ' ']) {
            return Err(InvalidOrigin(origin.to_owned()));
        }

        Ok(Self {
            origin: origin.to_owned(),
            behind_proxy: false,
            hosting: None,
        })
    }

    /// Says whether requests come through a reverse proxy (Caddy in
    /// production), which then tells the visitor's address.
    #[must_use]
    pub fn with_proxy(mut self, behind_proxy: bool) -> Self {
        self.behind_proxy = behind_proxy;
        self
    }

    /// Names the host of the site, as the legal notice gives it: name,
    /// address and how to reach it.
    #[must_use]
    pub fn with_hosting(mut self, hosting: Option<String>) -> Self {
        self.hosting = hosting
            .map(|hosting| hosting.trim().to_owned())
            .filter(|hosting| !hosting.is_empty());
        self
    }

    /// Reads `SITE_URL`, the address visitors type (scheme and host), which
    /// falls back to the local development server, `BEHIND_PROXY` (`true`
    /// when a reverse proxy forwards the requests) and `HOSTING_PROVIDER`
    /// (the host named by the legal notice).
    ///
    /// # Errors
    ///
    /// Returns [`InvalidOrigin`] when `SITE_URL` is set but invalid.
    pub fn from_env() -> Result<Self, InvalidOrigin> {
        let behind_proxy =
            std::env::var("BEHIND_PROXY").is_ok_and(|value| matches!(value.trim(), "true" | "1"));
        Ok(
            Self::new(
                &std::env::var("SITE_URL").unwrap_or_else(|_| Self::LOCAL_ORIGIN.to_owned()),
            )?
            .with_proxy(behind_proxy)
            .with_hosting(std::env::var("HOSTING_PROVIDER").ok()),
        )
    }

    /// Scheme and host, without a trailing slash: `https://example.com`.
    pub fn origin(&self) -> &str {
        &self.origin
    }

    /// Whether a reverse proxy forwards the requests: the visitor's address
    /// is then the last one it adds to `X-Forwarded-For`.
    pub fn behind_proxy(&self) -> bool {
        self.behind_proxy
    }

    /// The host of the site, for the legal notice; `None` until it is set.
    pub fn hosting(&self) -> Option<&str> {
        self.hosting.as_deref()
    }

    /// Whether the site is served over HTTPS: its cookies are then `Secure`.
    pub fn is_secure(&self) -> bool {
        self.origin.starts_with("https://")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keeps_an_origin_without_its_trailing_slash() {
        let site = SiteConfig::new("https://example.com/").expect("valid origin");
        assert_eq!(site.origin(), "https://example.com");
        let site = SiteConfig::new("http://127.0.0.1:3100").expect("valid origin");
        assert_eq!(site.origin(), "http://127.0.0.1:3100");
    }

    #[test]
    fn a_blank_host_is_no_host() {
        let site = SiteConfig::new("https://example.com").expect("valid origin");
        assert_eq!(
            site.clone().with_hosting(Some("  ".to_owned())).hosting(),
            None
        );
        assert_eq!(
            site.with_hosting(Some(" Host, 1 street ".to_owned()))
                .hosting(),
            Some("Host, 1 street")
        );
    }

    #[test]
    fn rejects_anything_but_an_http_origin() {
        for origin in [
            "example.com",
            "ftp://example.com",
            "https://",
            "https://example.com/fr",
            "https://a b",
        ] {
            assert!(SiteConfig::new(origin).is_err(), "{origin}");
        }
    }
}
