use serde::{Deserialize, Serialize};

/// A publication, in the page's language.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct PostView {
    pub(crate) slug: String,
    /// `linkedin`, `github`, `x`, `mastodon`, `youtube` or `blog`.
    pub(crate) network: String,
    pub(crate) url: String,
    /// `YYYY-MM`.
    pub(crate) published: String,
    pub(crate) title: String,
    pub(crate) excerpt: String,
}

impl PostView {
    /// The network's name, as it writes it.
    pub(crate) fn network_name(&self) -> &'static str {
        match self.network.as_str() {
            "linkedin" => "LinkedIn",
            "github" => "GitHub",
            "x" => "X",
            "mastodon" => "Mastodon",
            "youtube" => "YouTube",
            _ => "Blog",
        }
    }
}

#[cfg(feature = "ssr")]
impl From<site_application::PostDto> for PostView {
    fn from(post: site_application::PostDto) -> Self {
        Self {
            slug: post.slug,
            network: post.network,
            url: post.url,
            published: post.published,
            title: post.title,
            excerpt: post.excerpt,
        }
    }
}
