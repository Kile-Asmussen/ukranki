use crate::glossary::Glossary;

use super::schema::Entry;

/// Translates freedictionaryapi.com's raw inflection-template codes
/// (Wiktionary's own template names, e.g. `uk-ndecl`) to readable English.
/// Seeded from investigation samples; to be expanded as more vocabulary is
/// encountered. See NOTES/TODO.md Step 11.
static TEMPLATE_NAMES: Glossary = Glossary::new(&[
    ("uk-ndecl", "noun declension"),
    ("uk-adecl", "adjective declension"),
    ("uk-conj", "verb conjugation"),
]);

/// Verb inflection class codes (e.g. "1a") confirmed against raw Wiktionary
/// category names (see NOTES/TODO.md Step 11 -- "Ukrainian class 1a verbs").
/// Only verb classes observed so far; nouns/adjectives haven't shown a
/// "class"-tagged form in any sample yet.
static VERB_CLASSES: Glossary = Glossary::new(&[("1a", "class 1a")]);

/// Builds a readable word-class/stem-type description for `entry`, from its
/// `template_metadata()` forms (e.g. `uk-conj` + `1a` -> "verb conjugation
/// (class 1a)"). Empty if the entry has no such metadata.
pub fn describe(entry: &Entry) -> String {
    let mut template = None;
    let mut class = None;

    for form in entry.template_metadata() {
        if form.has_tag("inflection-template") {
            template = Some(TEMPLATE_NAMES.translate_or_original(&form.word));
        } else if form.has_tag("class") {
            class = Some(VERB_CLASSES.translate_or_original(&form.word));
        }
    }

    match (template, class) {
        (Some(t), Some(c)) => format!("{t} ({c})"),
        (Some(t), None) => t.to_string(),
        (None, Some(c)) => c.to_string(),
        (None, None) => String::new(),
    }
}
