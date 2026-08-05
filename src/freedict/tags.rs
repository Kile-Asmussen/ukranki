use super::schema::Sense;

/// Register/social tags get a dedicated `register::` prefix rather than
/// the entry's part-of-speech prefix, since they describe the word's usage
/// context rather than an intrinsic grammatical property. Static set, not a
/// full glossary -- see NOTES/NOTE-FORMAT-SKETCH.md "Category taxonomy".
const REGISTER_TAGS: &[&str] = &["rare", "dialectal", "dated", "colloquial", "formal", "vulgar", "literary", "figuratively"];

fn is_register_tag(tag: &str) -> bool {
    REGISTER_TAGS.contains(&tag)
}

/// Builds the hierarchical Anki tags for a single sense: one
/// `{part_of_speech}::{tag}` (or `register::{tag}` for register/social
/// tags) per non-"usually" tag, with a third `::usually` segment appended
/// to every other tag when "usually" is also present in the same sense.
/// No `other::` fallback yet -- the part-of-speech prefix already covers
/// every non-register tag observed so far; per NOTES/NOTE-FORMAT-SKETCH.md,
/// not adding speculative handling for an unobserved case.
pub fn hierarchical_tags(part_of_speech: &str, sense: &Sense) -> Vec<String> {
    let has_usually = sense.has_tag("usually");

    sense
        .tags
        .iter()
        .filter(|t| t.as_str() != "usually")
        .map(|tag| {
            let prefix = if is_register_tag(tag) { "register" } else { part_of_speech };
            let mut hierarchical = format!("{prefix}::{tag}");
            if has_usually {
                hierarchical.push_str("::usually");
            }
            hierarchical
        })
        .collect()
}
