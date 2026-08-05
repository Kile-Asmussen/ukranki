use unicode_normalization::UnicodeNormalization;

#[cfg(test)]
#[path = "test.rs"]
mod test;

/// The combining acute accent used in Ukrainian dictionaries to mark
/// stressed syllables (e.g. "чита́ти"). Not to be confused with ordinary
/// Ukrainian letters that happen to have a canonical Unicode decomposition
/// for unrelated reasons (e.g. "й" decomposes to "и" + combining breve
/// U+0306 under NFD -- that is not a stress accent, and must not be
/// mistaken for one).
const COMBINING_ACUTE_ACCENT: char = '\u{0301}';

/// Whether a word contains a *precomposed* stress-accent character (a
/// single codepoint that already bakes in the acute accent, e.g. `А́` written
/// as one precomposed codepoint) rather than the combining-accent style
/// dictionaries normally use (base letter + separate U+0301). Ordinary
/// letters with unrelated NFD decompositions (like "й") are not accents and
/// must not trigger this.
///
/// Wiktionary lookups only accept the combining-accent (NFD) style;
/// precomposed accented input must be logged and skipped rather than
/// looked up.
pub fn has_precomposed_accent(word: &str) -> bool {
    let nfd: String = word.nfd().collect();
    nfd.chars().count() != word.chars().count() && nfd.contains(COMBINING_ACUTE_ACCENT)
}

pub fn decompose_accents(word: &str) -> String {
    word.nfd().collect()
}

/// Strips stress-accent marks (combining acute accent) from `word`, leaving
/// ordinary letters -- including ones like "й" that have their own
/// unrelated NFD decomposition -- untouched.
pub fn strip_accents(word: &str) -> String {
    word.nfd().filter(|&c| c != COMBINING_ACUTE_ACCENT).nfc().collect()
}
