use rootcause::Result;

use crate::http;
use crate::throttle::Throttle;

pub const DOMAIN: &str = "en.wiktionary.org";

pub struct PageResult {
    pub found: bool,
    pub html: String,
}

fn page_url(word: &str) -> String {
    format!("https://{DOMAIN}/wiki/{word}")
}

/// Fetches the Wiktionary page for `word` (cached/throttled, single attempt,
/// no retry). Accented input must be checked with
/// `crate::accents::has_precomposed_accent` and skipped before calling this
/// -- Wiktionary lookups require the combining-accent (NFD) form.
pub async fn fetch(client: &reqwest::Client, throttle: &Throttle, word: &str) -> Result<PageResult> {
    let url = page_url(word);
    let html = http::fetch_cached(client, throttle, DOMAIN, &url).await?;
    parse_page(html)
}

fn parse_page(_html: String) -> Result<PageResult> {
    todo!("locate #Ukrainian h2 section, or report found: false if absent")
}
