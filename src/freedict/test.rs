use super::lookup::{LookupResult, interpret};
use super::schema::Response;

const STIL: &str = include_str!("../../json/stil.json");
const DOBRYI: &str = include_str!("../../json/dobryi.json");
const POCHYNATYSIA: &str = include_str!("../../json/pochynatysia.json");
const VODY: &str = include_str!("../../json/vody.json");
const U: &str = include_str!("../../json/u.json");

#[test]
fn parses_noun_response_and_ignores_unknown_fields() {
    // stil.json includes a top-level "source" object not modeled in
    // schema::Response -- this also validates that serde's default
    // permissive-unknown-fields behavior applies here.
    let response: Response = serde_json::from_str(STIL).unwrap();
    assert_eq!(response.word, "стіл");
    assert_eq!(response.entries.len(), 2);
    assert_eq!(response.entries[0].part_of_speech, "noun");
    assert!(!response.entries[0].forms.is_empty());
    assert!(!response.entries[0].senses.is_empty());
}

#[test]
fn noun_has_no_canonical_tag_falls_back_to_queried_word() {
    let response: Response = serde_json::from_str(STIL).unwrap();
    let LookupResult::Found { canonical_word, .. } = interpret(response) else {
        panic!("expected Found");
    };
    // No "canonical" tag present for this noun (see NOTES/TODO.md Step 9) --
    // falls back to the response's echoed "word" field.
    assert_eq!(canonical_word, "стіл");
}

#[test]
fn adjective_uses_canonical_tag() {
    let response: Response = serde_json::from_str(DOBRYI).unwrap();
    let LookupResult::Found { canonical_word, .. } = interpret(response) else {
        panic!("expected Found");
    };
    assert_eq!(canonical_word, "до́брий");
}

#[test]
fn verb_uses_canonical_tag_and_names_perfective_counterpart() {
    let response: Response = serde_json::from_str(POCHYNATYSIA).unwrap();
    assert!(
        response.entries[0]
            .forms
            .iter()
            .any(|f| f.word == "поча́тася" || f.word == "поча́тися")
            || response.entries[0]
                .forms
                .iter()
                .any(|f| f.tags.iter().any(|t| t == "perfective")),
        "expected a perfective-tagged form"
    );
    let LookupResult::Found { canonical_word, .. } = interpret(response) else {
        panic!("expected Found");
    };
    assert_eq!(canonical_word, "почина́тися");
}

#[test]
fn not_found_is_empty_entries() {
    let response: Response = serde_json::from_str(r#"{"word":"x","entries":[]}"#).unwrap();
    assert!(matches!(interpret(response), LookupResult::NotFound));
}

#[test]
fn form_of_entry_resolves_to_true_base_lemma_not_its_own_canonical_tag() {
    // Documents the accent-collision finding from NOTES/TODO.md Step 9:
    // querying the accent-stripped "води" returns three unrelated "form of"
    // entries. Each entry carries a "canonical" tag, but on the queried
    // form's own accented spelling (e.g. "води́", genitive singular of
    // вода́), not on the true base lemma "вода́" -- interpret() must prefer
    // the "form of" definition-string parse over the entry's own
    // "canonical" tag in this case.
    let response: Response = serde_json::from_str(VODY).unwrap();
    assert_eq!(response.entries.len(), 3);
    assert!(response.entries.iter().all(|e| e.forms.iter().any(|f| f.tags.iter().any(|t| t == "canonical"))));
    let LookupResult::Found { canonical_word, .. } = interpret(response) else {
        panic!("expected Found");
    };
    // First entry is genitive singular "of вода́ (vodá)" -- true base lemma,
    // not "води́" (that entry's own canonical-tagged accented spelling).
    assert_eq!(canonical_word, "вода́");
}

#[test]
fn real_forms_excludes_inflection_template_metadata() {
    let response: Response = serde_json::from_str(POCHYNATYSIA).unwrap();
    let entry = &response.entries[0];
    let metadata_words: Vec<&str> = entry.template_metadata().map(|f| f.word.as_str()).collect();
    assert_eq!(metadata_words, vec!["imperfective", "uk-conj", "1a"]);
    assert!(entry.real_forms().all(|f| !metadata_words.contains(&f.word.as_str())));
    // Real forms should still include the actual conjugated words.
    assert!(entry.real_forms().any(|f| f.word == "почина́ється"));
}

#[test]
fn real_forms_keeps_nonexistent_placeholder_forms() {
    // "-" placeholders (see Form::is_nonexistent) are kept in real_forms --
    // they're not inflection-template metadata, they're meaningful "this
    // grammatical form doesn't exist" data that inflection-table
    // reconstruction (Step 10/11) needs to render an empty cell for.
    let response: Response = serde_json::from_str(POCHYNATYSIA).unwrap();
    let entry = &response.entries[0];
    assert!(entry.forms.iter().any(|f| f.is_nonexistent()), "fixture sanity check");
    assert!(entry.real_forms().any(|f| f.is_nonexistent()));
}

#[test]
fn entry_ipa_reads_first_pronunciation() {
    let response: Response = serde_json::from_str(STIL).unwrap();
    assert_eq!(response.entries[0].ipa(), Some("[sʲtʲiɫ]"));
}

#[test]
fn translation_senses_excludes_form_of_senses() {
    let response: Response = serde_json::from_str(VODY).unwrap();
    // All three entries in vody.json are "form of" senses -- none should
    // appear as a translation sense.
    for entry in &response.entries {
        assert_eq!(entry.translation_senses().count(), 0);
        assert!(entry.is_form_of());
    }

    let response: Response = serde_json::from_str(STIL).unwrap();
    // стіл's senses are real translations, not "form of".
    assert_eq!(response.entries[0].translation_senses().count(), 1);
    assert!(!response.entries[0].is_form_of());
}

#[test]
fn alternative_form_tag_is_queryable() {
    let response: Response = serde_json::from_str(U).unwrap();
    let preposition_entry = response.entries.iter().find(|e| e.part_of_speech == "preposition").unwrap();
    let alt = preposition_entry.form_with_tags(&["alternative"]);
    assert_eq!(alt.map(|f| f.word.as_str()), Some("в"));
}
