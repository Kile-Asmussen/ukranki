use super::Glossary;

static SAMPLE: Glossary = Glossary::new(&[("inan", "inanimate"), ("anim", "animate")]);

#[test]
fn translates_known_term() {
    assert_eq!(SAMPLE.translate("inan"), Some("inanimate"));
}

#[test]
fn unknown_term_translates_to_none() {
    assert_eq!(SAMPLE.translate("nope"), None);
}

#[test]
fn translate_or_original_falls_back_to_input() {
    assert_eq!(SAMPLE.translate_or_original("inan"), "inanimate");
    assert_eq!(SAMPLE.translate_or_original("nope"), "nope");
}
