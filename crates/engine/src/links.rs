//! Snipe community and project links (Help menu, About, start screen, CLI, MCP).

use serde_json::{Value, json};

/// The app's slug on snipebrowser.com and GitHub.
pub const APP: &str = "snipedesign";
/// The Snipe community Discord.
pub const DISCORD: &str = "https://discord.gg/vs3eh5YhX";
/// The Snipe website.
pub const WEBSITE: &str = "https://snipebrowser.com";
/// SnipeDesign's page on the Snipe website.
pub const APP_PAGE: &str = "https://snipebrowser.com";
/// SnipeDesign's source repository.
pub const GITHUB: &str = "https://github.com/steve12345585/snipedesign";
/// Where to report bugs and request features.
pub const ISSUES: &str = "https://github.com/steve12345585/snipedesign/issues";
/// SnipeDesign's board on the Snipe support forums.
pub const FORUM: &str = "https://snipesearch.proboards.com/board/13/snipedesign";

/// All links as JSON (the `app.links` command).
pub fn all() -> Value {
    json!({
        "discord": DISCORD,
        "website": WEBSITE,
        "appPage": APP_PAGE,
        "github": GITHUB,
        "issues": ISSUES,
        "forum": FORUM,
    })
}

/// A link by key (`discord`, `website`, `appPage`, `github`, `issues`).
pub fn get(key: &str) -> Option<&'static str> {
    Some(match key {
        "discord" => DISCORD,
        "website" => WEBSITE,
        "appPage" => APP_PAGE,
        "github" => GITHUB,
        "issues" => ISSUES,
        "forum" => FORUM,
        _ => return None,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn links_follow_the_app_slug() {
        assert!(APP_PAGE.ends_with(&format!("/apps/{APP}")));
        assert!(GITHUB.ends_with(&format!("/storytold/{APP}")));
        assert!(ISSUES.starts_with(GITHUB));
        for k in ["discord", "website", "appPage", "github", "issues", "forum"] {
            assert!(get(k).is_some_and(|u| u.starts_with("https://")), "{k}");
            assert_eq!(all()[k], get(k).unwrap());
        }
    }
}
