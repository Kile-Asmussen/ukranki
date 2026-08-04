use rootcause::Result;
use scraper::{Html, Selector};

use crate::http;
use crate::kyiv::cleanup::strip_definition_noise;
use crate::throttle::Throttle;

#[cfg(test)]
#[path = "test.rs"]
mod test;

pub const DOMAIN: &str = "www.kyivdictionary.com";
const NOT_FOUND_MESSAGE: &str = "Нічого не знайдено.";

/// Outcome of looking up a word on the Kyiv Dictionary.
pub enum LookupResult {
    /// The word was not found (page showed "Нічого не знайдено.").
    NotFound,
    /// The word was found. `canonical_word` is not yet resolved (see
    /// NOTES/SPEC.md "OPEN DESIGN QUESTION" -- citation-form selection is
    /// still undecided); `panels` holds every `results-panel` block found on
    /// the page, in page order, ready to be stitched together into
    /// `KyivDefinition` per the concatenation design decision.
    Found {
        canonical_word: String,
        panels: Vec<Panel>,
    },
}

/// One `results-panel` block: a heading (the word/form it defines) and its
/// cleaned-up definition content.
pub struct Panel {
    pub heading: String,
    pub definition_html: String,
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
    let html = http::fetch_cached_with_retry(client, throttle, DOMAIN, &url, 3).await?;
    parse_lookup(word, html)
}

/// Fetches the conjugation/declension page for `word` from the Kyiv Dictionary.
pub async fn fetch_conjugation(
    client: &reqwest::Client,
    throttle: &Throttle,
    word: &str,
) -> Result<String, String> {
    let url = conjugation_url(word);
    http::fetch_cached_with_retry(client, throttle, DOMAIN, &url, 3).await
}

fn parse_lookup(_queried_word: &str, html: String) -> Result<LookupResult> {
    let document = Html::parse_document(&html);

    if is_not_found(&document) {
        return Ok(LookupResult::NotFound);
    }

    let panels = parse_panels(&document);

    // Citation-form selection is an open design question (see
    // NOTES/SPEC.md); using the first panel's heading as a placeholder.
    let canonical_word = panels
        .first()
        .map(|p| p.heading.clone())
        .ok_or_else(|| rootcause::report!("no results-panel found on a page not flagged as not-found"))?;

    Ok(LookupResult::Found {
        canonical_word,
        panels,
    })
}

fn parse_panels(document: &Html) -> Vec<Panel> {
    let panel_selector = Selector::parse(".results-panel").unwrap();
    let heading_selector = Selector::parse(".panel-heading span").unwrap();
    let list_selector = Selector::parse(".results-panel-list").unwrap();

    let mut panels = Vec::new();
    for panel_el in document.select(&panel_selector) {
        let Some(heading_el) = panel_el.select(&heading_selector).next() else {
            continue;
        };
        let heading: String = heading_el.text().collect();

        let mut definition_html = String::new();
        for list_el in panel_el.select(&list_selector) {
            definition_html.push_str(&strip_definition_noise(&list_el.html()));
        }

        panels.push(Panel {
            heading,
            definition_html,
        });
    }
    panels
}

/// Whether the not-found message is present anywhere on the page.
fn is_not_found(document: &Html) -> bool {
    document.root_element().text().any(|t| t.contains(NOT_FOUND_MESSAGE))
}
