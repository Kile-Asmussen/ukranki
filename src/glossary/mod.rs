#[cfg(test)]
#[path = "test.rs"]
mod test;

/// A static term-to-translation lookup table, shared shape for all of the
/// project's jargon glossaries (grammar-term translations, inflection
/// abbreviation expansions, inflection-template class codes, ...).
///
/// Wraps a plain `&[(&str, &str)]` slice with a consistent lookup API so
/// each source module doesn't need to hand-roll its own linear search.
pub struct Glossary {
    entries: &'static [(&'static str, &'static str)],
}

impl Glossary {
    pub const fn new(entries: &'static [(&'static str, &'static str)]) -> Self {
        Self { entries }
    }

    /// Translates `term`, if known.
    pub fn translate(&self, term: &str) -> Option<&'static str> {
        self.entries.iter().find(|(key, _)| *key == term).map(|(_, value)| *value)
    }

    /// Translates `term` if known, else returns `term` itself unchanged.
    pub fn translate_or_original<'a>(&self, term: &'a str) -> &'a str {
        self.translate(term).unwrap_or(term)
    }
}
