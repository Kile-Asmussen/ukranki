use super::grouping::group_by_part_of_speech;
use super::inflection;
use super::lookup::{LookupResult, interpret};
use super::schema::Response;
use super::tags::hierarchical_tags;
use super::word_class;

const STIL: &str = include_str!("../../json/stil.json");
const DOBRYI: &str = include_str!("../../json/dobryi.json");
const POCHYNATYSIA: &str = include_str!("../../json/pochynatysia.json");
const VODY: &str = include_str!("../../json/vody.json");
const U: &str = include_str!("../../json/u.json");
const CHYTATY: &str = include_str!("../../json/chytaty.json");
const PYVO: &str = include_str!("../../json/pyvo.json");
const KOHATY: &str = include_str!("../../json/kohaty.json");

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

#[test]
fn gender_and_animacy_tags_get_part_of_speech_prefix() {
    let response: Response = serde_json::from_str(STIL).unwrap();
    let entry = &response.entries[0];
    let sense = &entry.senses[0];
    let tags = hierarchical_tags(&entry.part_of_speech, sense);
    assert_eq!(tags.len(), 2);
    assert!(tags.contains(&"noun::inanimate".to_string()));
    assert!(tags.contains(&"noun::masculine".to_string()));
}

#[test]
fn transitivity_tag_gets_verb_prefix() {
    let response: Response = serde_json::from_str(CHYTATY).unwrap();
    let entry = &response.entries[0];
    let sense = &entry.senses[0];
    let tags = hierarchical_tags(&entry.part_of_speech, sense);
    assert_eq!(tags, vec!["verb::transitive".to_string()]);
}

#[test]
fn rare_tag_gets_register_prefix_not_part_of_speech() {
    let response: Response = serde_json::from_str(KOHATY).unwrap();
    let entry = &response.entries[0];
    // Second sense is "(transitive, rarely) To be strongly inclined..."
    let sense = &entry.senses[1];
    let tags = hierarchical_tags(&entry.part_of_speech, sense);
    assert!(tags.contains(&"register::rare".to_string()));
    assert!(tags.contains(&"verb::transitive".to_string()));
}

#[test]
fn usually_qualifier_nests_as_third_segment() {
    let response: Response = serde_json::from_str(PYVO).unwrap();
    let entry = &response.entries[0];
    let sense = &entry.senses[0];
    assert!(sense.has_tag("usually"), "fixture sanity check");
    let tags = hierarchical_tags(&entry.part_of_speech, sense);
    // "usually" itself produces no standalone tag; it nests onto "uncountable".
    assert_eq!(tags, vec!["noun::uncountable::usually".to_string()]);
}

#[test]
fn word_class_describes_verb_template_and_class() {
    let response: Response = serde_json::from_str(CHYTATY).unwrap();
    assert_eq!(word_class::describe(&response.entries[0]), "verb conjugation (class 1a)");
}

#[test]
fn word_class_describes_noun_template_with_no_class() {
    let response: Response = serde_json::from_str(STIL).unwrap();
    assert_eq!(word_class::describe(&response.entries[0]), "noun declension");
}

#[test]
fn word_class_describes_adjective_template() {
    let response: Response = serde_json::from_str(DOBRYI).unwrap();
    assert_eq!(word_class::describe(&response.entries[0]), "adjective declension");
}

#[test]
fn word_class_falls_back_to_raw_code_for_unrecognized_template() {
    let response: Response = serde_json::from_str(U).unwrap();
    let preposition_entry = response.entries.iter().find(|e| e.part_of_speech == "preposition").unwrap();
    // Prepositions have no inflection template at all in this fixture.
    assert_eq!(word_class::describe(preposition_entry), "");
}

#[test]
fn grouping_filters_out_character_entries() {
    let response: Response = serde_json::from_str(U).unwrap();
    assert_eq!(response.entries.len(), 3, "fixture sanity check: character + 2 prepositions");
    let groups = group_by_part_of_speech(&response.entries);
    assert!(!groups.iter().any(|g| g.part_of_speech == "character"));
}

#[test]
fn grouping_merges_entries_sharing_a_part_of_speech() {
    let response: Response = serde_json::from_str(U).unwrap();
    let groups = group_by_part_of_speech(&response.entries);
    assert_eq!(groups.len(), 1, "both non-character entries are prepositions");
    assert_eq!(groups[0].part_of_speech, "preposition");
    assert_eq!(groups[0].entries.len(), 2);
}

#[test]
fn grouping_keeps_distinct_parts_of_speech_separate_and_ordered() {
    let response: Response = serde_json::from_str(VODY).unwrap();
    let groups = group_by_part_of_speech(&response.entries);
    // vody.json: noun (genitive singular of вода́), noun (plural of вода́),
    // verb (imperative of водити) -- in that response order.
    assert_eq!(groups.len(), 2);
    assert_eq!(groups[0].part_of_speech, "noun");
    assert_eq!(groups[0].entries.len(), 2);
    assert_eq!(groups[1].part_of_speech, "verb");
    assert_eq!(groups[1].entries.len(), 1);
}

#[test]
fn noun_table_reconstructs_stil_declension() {
    let response: Response = serde_json::from_str(STIL).unwrap();
    let table = inflection::noun_table(&response.entries[0]);
    assert!(table.contains("<th>nominative</th><td>стіл</td><td>столи́</td>"));
    assert!(table.contains("<th>vocative</th><td>сто́ле</td><td>столи́</td>"));
    // Metadata forms (romanization, table-tags, inflection-template) must
    // not leak into the table.
    assert!(!table.contains("uk-ndecl"));
    assert!(!table.contains("stil<"));
}

#[test]
fn adjective_table_reconstructs_dobryi_declension() {
    let response: Response = serde_json::from_str(DOBRYI).unwrap();
    let table = inflection::adjective_table(&response.entries[0]);
    assert!(table.contains("<th>nominative</th><td>до́брий</td><td>до́бре</td><td>до́бра</td><td>до́брі</td>"));
    assert!(table.contains("accusative (animate)"));
    assert!(table.contains("accusative (inanimate)"));
    assert!(!table.contains("uk-adecl"));
}

#[test]
fn verb_tables_reconstruct_chytaty_conjugation() {
    let response: Response = serde_json::from_str(CHYTATY).unwrap();
    let html = inflection::verb_tables(&response.entries[0]);
    // Infinitive: two alternate spellings, joined.
    assert!(html.contains("чита́ти, чита́ть"));
    // Present, 1st singular.
    assert!(html.contains("чита́ю"));
    // Past tense, masculine singular.
    assert!(html.contains("чита́в"));
    // Imperative, 2nd singular.
    assert!(html.contains("чита́й"));
    // Adverbial participle, present.
    assert!(html.contains("чита́ючи"));
    assert!(!html.contains("uk-conj"));
    assert!(!html.contains(">-<"), "nonexistent-form placeholders must not leak into cells");
}

#[test]
fn verb_tables_handle_mostly_empty_conjugation_gracefully() {
    // почина́тися's forms are almost all "-" (nonexistent) placeholders --
    // this should not panic and should still surface whatever real content
    // exists (e.g. the present-tense third-person singular).
    let response: Response = serde_json::from_str(POCHYNATYSIA).unwrap();
    let html = inflection::verb_tables(&response.entries[0]);
    assert!(html.contains("почина́ється"));
    assert!(!html.contains(">-<"));
}

#[test]
fn tables_for_dispatches_by_part_of_speech() {
    let response: Response = serde_json::from_str(STIL).unwrap();
    assert!(inflection::tables_for(&response.entries[0]).contains("стіл"));

    let response: Response = serde_json::from_str(CHYTATY).unwrap();
    assert!(inflection::tables_for(&response.entries[0]).contains("чита́ю"));

    // Prepositions don't inflect -- no table, card content for them comes
    // from Translations prose instead (user decision, 2026-08-05).
    let response: Response = serde_json::from_str(U).unwrap();
    let preposition_entry = response.entries.iter().find(|e| e.part_of_speech == "preposition").unwrap();
    assert_eq!(inflection::tables_for(preposition_entry), "");
}
