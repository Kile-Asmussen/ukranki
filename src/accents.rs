use unicode_normalization::UnicodeNormalization;

/// Whether a word contains a precomposed accented character (Unicode NFC form)
/// rather than a base letter followed by a combining accent (NFD form).
///
/// Wiktionary lookups only accept the combining-accent (NFD) style; precomposed
/// accented input must be logged and skipped rather than looked up.
pub fn has_precomposed_accent(word: &str) -> bool {
    let nfd: String = word.nfd().collect();
    nfd.chars().count() != word.chars().count()
}
