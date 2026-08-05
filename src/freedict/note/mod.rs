use crate::anki::NoteData;

use super::grouping::group_by_part_of_speech;
use super::inflection;
use super::schema::Entry;
use super::tags::hierarchical_tags;
use super::word_class;

#[cfg(test)]
#[path = "test.rs"]
mod test;

/// Assembles `NoteData` from a found lookup response: stitches every
/// part-of-speech group's translations/inflection tables/word class into
/// the note's fields, and collects hierarchical tags across every sense.
/// `canonical_word` is the already-resolved citation form (see
/// `lookup::canonical_word_for`).
pub fn build_note_data(canonical_word: String, entries: &[Entry]) -> NoteData {
    let groups = group_by_part_of_speech(entries);

    let ipa = groups.first().and_then(|g| g.entries.first()).and_then(|e| e.ipa()).unwrap_or_default().to_string();

    let mut alt_forms = Vec::new();
    let mut feature_labels = Vec::new();
    let mut translations = String::new();
    let mut inflection_html = String::new();
    let mut word_classes = Vec::new();
    let mut tags = Vec::new();

    for group in &groups {
        tags.push(format!("part-of-speech::{}", group.part_of_speech));

        translations.push_str(&format!("<h4>{}</h4><ol>", group.part_of_speech));
        for entry in &group.entries {
            for form in entry.forms_with_tags(&["alternative"]) {
                alt_forms.push(form.word.clone());
            }

            for sense in entry.translation_senses() {
                translations.push_str(&format!("<li>{}</li>", sense.definition));
                feature_labels.extend(sense.tags.iter().filter(|t| t.as_str() != "usually").cloned());
                tags.extend(hierarchical_tags(&entry.part_of_speech, sense));
            }

            let class = word_class::describe(entry);
            if !class.is_empty() {
                word_classes.push(class);
            }
        }
        translations.push_str("</ol>");

        // Only the first entry per group feeds the inflection table --
        // multiple entries sharing a part of speech are typically distinct
        // senses/forms of the same word, not separate inflection paradigms.
        if let Some(first) = group.entries.first() {
            let table = inflection::tables_for(first);
            if !table.is_empty() {
                inflection_html.push_str(&format!("<h4>{}</h4>{table}", group.part_of_speech));
            }
        }
    }

    alt_forms.dedup();
    feature_labels.dedup();
    word_classes.dedup();
    tags.dedup();

    NoteData {
        ukr_word: canonical_word,
        ipa,
        alt_forms: alt_forms.join(", "),
        features: feature_labels.join(", "),
        translations,
        inflection: inflection_html,
        word_class: word_classes.join(", "),
        tags,
    }
}
