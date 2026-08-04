use rootcause::Result;
use rootcause::prelude::ResultExt;

use crate::http;
use crate::throttle::Throttle;

use super::schema::Response;

pub const DOMAIN: &str = "freedictionaryapi.com";

fn entry_url(word: &str) -> String {
    format!("https://{DOMAIN}/api/v1/entries/uk/{word}")
}

/// Fetches and parses the dictionary entry for `word` (cached/throttled,
/// single attempt, no retry). `word` must already be accent-stripped (NFD,
/// combining marks removed) -- the API does not match accented input.
pub async fn fetch(client: &reqwest::Client, throttle: &Throttle, word: &str) -> Result<Response> {
    let url = entry_url(word);
    let body = http::fetch_cached(client, throttle, DOMAIN, &url).await?;
    serde_json::from_str(&body)
        .context_with(|| format!("parsing freedictionaryapi.com response for {word}"))
        .map_err(rootcause::Report::into_dynamic)
}
