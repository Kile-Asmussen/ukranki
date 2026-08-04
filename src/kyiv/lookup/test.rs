use super::*;

const STIL_LOOKUP: &str = include_str!("../../../slop/kyiv_stil_lookup");
const CHYTATY_LOOKUP: &str = include_str!("../../../slop/kyiv_chytaty_lookup");
const DOBRYI_LOOKUP: &str = include_str!("../../../slop/kyiv_dobryi_lookup");
const VODA_LOOKUP: &str = include_str!("../../../slop/kyiv_voda_lookup");

#[test]
fn stil_is_found_with_one_panel() {
    let result = parse_lookup("стіл", STIL_LOOKUP.to_string()).unwrap();
    let LookupResult::Found {
        canonical_word,
        panels,
    } = result
    else {
        panic!("expected Found, got NotFound");
    };
    assert_eq!(canonical_word, "стіл");
    assert_eq!(panels.len(), 1);
    assert!(panels[0].definition_html.contains("table"));
    assert!(panels[0].definition_html.contains("bench"));
}

#[test]
fn chytaty_is_found() {
    let result = parse_lookup("читати", CHYTATY_LOOKUP.to_string()).unwrap();
    let LookupResult::Found {
        canonical_word,
        panels,
    } = result
    else {
        panic!("expected Found, got NotFound");
    };
    assert_eq!(canonical_word, "чита́ти");
    assert_eq!(panels.len(), 1);
}

#[test]
fn dobryi_has_multiple_panels_for_multiple_parts_of_speech() {
    let result = parse_lookup("добрий", DOBRYI_LOOKUP.to_string()).unwrap();
    let LookupResult::Found { panels, .. } = result else {
        panic!("expected Found, got NotFound");
    };
    // до́брий (adjective) and до́бре (adverb; its results-panel-list also
    // covers a related interjection sense as a second <li>, not a separate
    // panel).
    assert_eq!(panels.len(), 2);
    assert_eq!(panels[0].heading, "до́брий");
    assert_eq!(panels[1].heading, "до́бре");
    // Confirms cleanup is actually wired into the lookup path, not just
    // covered in isolation by kyiv::cleanup's own tests.
    assert!(!panels[0].definition_html.contains("word-info-icon-container"));
}

#[test]
fn voda_has_multiple_panels_for_related_forms() {
    let result = parse_lookup("вода", VODA_LOOKUP.to_string()).unwrap();
    let LookupResult::Found {
        canonical_word,
        panels,
    } = result
    else {
        panic!("expected Found, got NotFound");
    };
    // вода́, во́ди, водо́ю.
    assert_eq!(panels.len(), 3);
    assert_eq!(canonical_word, "вода́");
}

#[test]
fn not_found_word_is_detected() {
    let html = format!(
        r#"<html><body><h4 class="md-margin-top md-margin-bottom"><strong>{NOT_FOUND_MESSAGE}</strong></h4></body></html>"#
    );
    let result = parse_lookup("асдфккк", html).unwrap();
    assert!(matches!(result, LookupResult::NotFound));
}
