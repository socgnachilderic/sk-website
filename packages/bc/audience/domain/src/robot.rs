/// Words a robot's user agent carries.
const ROBOT_WORDS: &[&str] = &[
    "bot",
    "crawl",
    "spider",
    "slurp",
    "scrape",
    "fetch",
    "preview",
    "monitor",
    "lighthouse",
    "headless",
    "python",
    "curl",
    "wget",
    "httpclient",
    "okhttp",
    "go-http",
    "java/",
    "axios",
    "node-fetch",
    "facebookexternalhit",
    "embedly",
    "whatsapp",
    "telegram",
    "discord",
];

/// Whether a request comes from a program rather than a reader: robots are
/// not counted. A request that names no user agent is one.
pub fn looks_like_robot(user_agent: Option<&str>) -> bool {
    let Some(agent) = user_agent.map(str::to_ascii_lowercase) else {
        return true;
    };

    agent.trim().is_empty()
        || !agent.contains("mozilla/")
        || ROBOT_WORDS.iter().any(|word| agent.contains(word))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn browsers_are_readers_and_programs_are_not() {
        let firefox = "Mozilla/5.0 (X11; Linux x86_64; rv:140.0) Gecko/20100101 Firefox/140.0";
        let safari = "Mozilla/5.0 (iPhone; CPU iPhone OS 18_0 like Mac OS X) AppleWebKit/605.1.15 (KHTML, like Gecko) Version/18.0 Mobile/15E148 Safari/604.1";
        assert!(!looks_like_robot(Some(firefox)));
        assert!(!looks_like_robot(Some(safari)));

        for robot in [
            "Mozilla/5.0 (compatible; Googlebot/2.1; +http://www.google.com/bot.html)",
            "Mozilla/5.0 (Linux) HeadlessChrome/140.0",
            "LinkedInBot/1.0 (compatible; Mozilla/5.0)",
            "curl/8.9.1",
            "",
        ] {
            assert!(looks_like_robot(Some(robot)), "{robot}");
        }

        assert!(looks_like_robot(None));
    }
}
