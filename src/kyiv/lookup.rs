use rootcause::Result;

use crate::http;
use crate::throttle::Throttle;

pub const DOMAIN: &str = "www.kyivdictionary.com";

/// Outcome of looking up a word on the Kyiv Dictionary.
pub enum LookupResult {
    /// The word was not found (page showed "Нічого не знайдено.").
    NotFound,
    /// The word was found; `canonical_word` is the root form shown in the
    /// results panel heading, which may differ from the word that was queried
    /// (e.g. an inflected form was queried and the dictionary resolved it to
    /// its root).
    Found {
        canonical_word: String,
        html: String,
    },
}

fn lookup_url(word: &str) -> String {
    format!("https://{DOMAIN}/uk/?q={word}&from_lang=uk&to_lang=en")
}

fn conjugation_url(word: &str) -> String {
    format!("https://{DOMAIN}/uk/words/conjugation/?word={word}&lang=uk")
}

/// Looks up `word` on the Kyiv Dictionary, using the cache if available and
/// respecting the shared per-domain throttle otherwise.
pub async fn lookup(
    client: &reqwest::Client,
    throttle: &Throttle,
    word: &str,
) -> Result<LookupResult> {
    let url = lookup_url(word);
    let html = http::fetch_cached_with_retry(client, throttle, DOMAIN, &url).await?;
    parse_lookup(word, html)
}

/// Fetches the conjugation/declension page for `word` from the Kyiv Dictionary.
pub async fn fetch_conjugation(
    client: &reqwest::Client,
    throttle: &Throttle,
    word: &str,
) -> Result<String> {
    let url = conjugation_url(word);
    http::fetch_cached_with_retry(client, throttle, DOMAIN, &url).await
}

fn parse_lookup(_queried_word: &str, _html: String) -> Result<LookupResult> {
    todo!(
        "parse the results-panel heading (canonical word) vs the 'Нічого не знайдено.' not-found message"
    )
}
