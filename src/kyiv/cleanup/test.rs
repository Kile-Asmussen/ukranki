use super::*;

const POCHYNATYSIA_LOOKUP: &str = include_str!("../../../slop/kyiv_pochynatysia_lookup");
const VODA_LOOKUP: &str = include_str!("../../../slop/kyiv_voda_lookup");
const DOBRYI_LOOKUP: &str = include_str!("../../../slop/kyiv_dobryi_lookup");

fn results_panel_list_html(page_html: &str, nth: usize) -> String {
    let document = Html::parse_document(page_html);
    let selector = Selector::parse(".results-panel-list").unwrap();
    document.select(&selector).nth(nth).unwrap().html()
}

#[test]
fn strips_transitivity_markers() {
    let raw = results_panel_list_html(POCHYNATYSIA_LOOKUP, 0);
    let cleaned = strip_definition_noise(&raw);
    assert!(raw.contains("intr."), "fixture sanity check");
    assert!(!cleaned.contains("intr."));
    assert!(!cleaned.contains("tr."));
    assert!(cleaned.contains("come on"));
    assert!(cleaned.contains("start up"));
}

#[test]
fn strips_register_labels_but_keeps_translation_word() {
    // The Adam's ale / Adam's wine entries carry [брит.], [заст.], [жарт.] tags.
    let raw = results_panel_list_html(VODA_LOOKUP, 0);
    let cleaned = strip_definition_noise(&raw);
    assert!(raw.contains("Розмовна мова") || raw.contains("Британська англійська"));
    assert!(!cleaned.contains("брит."));
    assert!(!cleaned.contains("заст."));
    assert!(!cleaned.contains("жарт."));
    assert!(cleaned.contains("Adam’s ale"));
}

#[test]
fn strips_info_icon_cruft() {
    let raw = results_panel_list_html(DOBRYI_LOOKUP, 0);
    let cleaned = strip_definition_noise(&raw);
    assert!(raw.contains("word-info-icon-container"), "fixture sanity check");
    assert!(!cleaned.contains("word-info-icon-container"));
    assert!(!cleaned.contains("word-info-container"));
    assert!(cleaned.contains("cool"));
    assert!(cleaned.contains("decent"));
}
