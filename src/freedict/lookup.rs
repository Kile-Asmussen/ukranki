use std::sync::LazyLock;

use regex::Regex;
use rootcause::Result;

use crate::throttle::Throttle;

use super::client;
use super::schema::{Entry, Response};

/// Matches the base word out of a "form of" sense definition, e.g.
/// "dative plural of стіл (stil)" -> "стіл". Assumes the consistent
/// "<description> of <word> (<transliteration>)" pattern observed across
/// samples (see NOTES/TODO.md Step 9) -- not yet validated against every
/// part of speech.
static FORM_OF_BASE_WORD: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"of ([\p{IsCyrillic}\p{M}]+) \(").unwrap());

/// Outcome of looking up a word via freedictionaryapi.com.
pub enum LookupResult {
    /// `entries` was empty -- the word is not in the dictionary.
    NotFound,
    /// The word was found. `canonical_word` is not yet resolved for every
    /// part of speech (see NOTES/TODO.md Step 9's "canonical tag" findings
    /// and its noted loose ends); `entries` holds every entry returned, in
    /// response order, ready to be stitched together per the established
    /// concatenation design decision.
    Found {
        canonical_word: String,
        entries: Vec<Entry>,
    },
}

/// Looks up `word` via freedictionaryapi.com, using the cache if available
/// and respecting the shared per-domain throttle otherwise. `word` must
/// already be accent-stripped -- see `super::client::fetch`.
pub async fn lookup(
    client: &reqwest::Client,
    throttle: &Throttle,
    word: &str,
) -> Result<LookupResult> {
    let response = client::fetch(client, throttle, word).await?;
    Ok(interpret(response))
}

pub(super) fn interpret(response: Response) -> LookupResult {
    if response.entries.is_empty() {
        return LookupResult::NotFound;
    }

    let canonical_word =
        canonical_word_for(&response.entries[0]).unwrap_or_else(|| response.word.clone());

    LookupResult::Found {
        canonical_word,
        entries: response.entries,
    }
}

/// Resolves the citation form for a single entry:
/// - If every sense is "form of" another word, parse the base word out of
///   the first such sense's definition (the entry's own "canonical" tag, if
///   any, only names an accented spelling of the *queried inflected form*,
///   not the true lemma -- see NOTES/TODO.md Step 9's correction).
/// - Otherwise, use the entry's own "canonical"-tagged form, if present.
/// - Otherwise `None` (e.g. nouns, which don't carry a "canonical" form at
///   all -- caller falls back to the queried word).
fn canonical_word_for(entry: &Entry) -> Option<String> {
    if entry.is_form_of() {
        if let Some(base) = entry.senses.iter().find_map(|s| FORM_OF_BASE_WORD.captures(&s.definition)) {
            return Some(base[1].to_string());
        }
    }

    entry.form_with_tags(&["canonical"]).map(|f| f.word.clone())
}
