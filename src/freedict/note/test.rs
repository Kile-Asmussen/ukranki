use super::build_note_data;
use crate::freedict::schema::Response;

const STIL: &str = include_str!("../../../json/stil.json");
const U: &str = include_str!("../../../json/u.json");
const CHYTATY: &str = include_str!("../../../json/chytaty.json");

#[test]
fn builds_note_for_simple_noun() {
    let response: Response = serde_json::from_str(STIL).unwrap();
    let note = build_note_data("стіл".to_string(), &response.entries);

    assert_eq!(note.ukr_word, "стіл");
    assert_eq!(note.ipa, "[sʲtʲiɫ]");
    assert!(note.translations.contains("table (item of furniture)"));
    assert!(note.translations.contains("princely throne"));
    assert!(note.inflection.contains("столи́"));
    assert_eq!(note.word_class, "noun declension");
    assert!(note.features.contains("masculine"));
    assert!(note.features.contains("inanimate"));
    assert!(note.tags.contains(&"part-of-speech::noun".to_string()));
    assert!(note.tags.contains(&"noun::masculine".to_string()));
}

#[test]
fn builds_note_for_verb_with_conjugation() {
    let response: Response = serde_json::from_str(CHYTATY).unwrap();
    let note = build_note_data("чита́ти".to_string(), &response.entries);

    assert!(note.translations.contains("to read"));
    assert!(note.inflection.contains("чита́ю"));
    assert_eq!(note.word_class, "verb conjugation (class 1a)");
    assert!(note.tags.contains(&"verb::transitive".to_string()));
}

#[test]
fn stitches_multiple_parts_of_speech_and_collects_alt_forms() {
    let response: Response = serde_json::from_str(U).unwrap();
    let note = build_note_data("у".to_string(), &response.entries);

    // "character" entry is filtered out entirely -- only preposition
    // content should appear.
    assert!(!note.translations.contains("twenty-fourth letter"));
    assert!(note.translations.contains("preposition"));
    assert!(note.translations.contains("in, at"));
    assert!(note.translations.contains("at, by, near"));

    // Alternative form "в" collected from the preposition entry.
    assert_eq!(note.alt_forms, "в");

    assert!(note.tags.contains(&"part-of-speech::preposition".to_string()));
    assert!(!note.tags.iter().any(|t| t.contains("character")));

    // Prepositions don't inflect -- no Inflection content.
    assert_eq!(note.inflection, "");
}
