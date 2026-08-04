use super::*;

const STIL_CONJUGATION: &str = include_str!("../../../slop/kyiv_stil_conjugation");
const CHYTATY_CONJUGATION: &str = include_str!("../../../slop/kyiv_chytaty_conjugation");

fn table_html(page_html: &str) -> String {
    let document = Html::parse_document(page_html);
    let selector = Selector::parse("table").unwrap();
    document.select(&selector).next().unwrap().html()
}

#[test]
fn translates_noun_case_and_number_headers() {
    let raw = table_html(STIL_CONJUGATION);
    let cleaned = clean_conjugation_table(&raw);
    assert!(!cleaned.contains("Називний"));
    assert!(cleaned.contains("Nominative"));
    assert!(!cleaned.contains("Однина"));
    assert!(cleaned.contains("Singular"));
    assert!(!cleaned.contains("Множина"));
    assert!(cleaned.contains("Plural"));
    // Actual word forms must survive untouched.
    assert!(cleaned.contains("стіл"));
    assert!(cleaned.contains("столи́"));
}

#[test]
fn translates_verb_mood_and_tense_headers() {
    let raw = table_html(CHYTATY_CONJUGATION);
    let cleaned = clean_conjugation_table(&raw);
    assert!(!cleaned.contains("ДІЙСНИЙ СПОСІБ"));
    assert!(cleaned.contains("Indicative mood"));
    assert!(!cleaned.contains("ТЕПЕРІШНІЙ ЧАС"));
    assert!(cleaned.contains("Present tense"));
    assert!(cleaned.contains("чита́ю"));
}

#[test]
fn drops_rows_with_only_empty_placeholder_cells() {
    let raw = table_html(CHYTATY_CONJUGATION);
    assert!(
        raw.contains(EMPTY_CELL_PLACEHOLDER),
        "fixture sanity check"
    );
    let cleaned = clean_conjugation_table(&raw);
    assert!(!cleaned.contains(EMPTY_CELL_PLACEHOLDER));
    // The section headers above the dropped rows (e.g. "Active participle")
    // are a separate design decision (kept, not cascade-deleted) and should
    // still be present.
    assert!(cleaned.contains("Active participle"));
}
