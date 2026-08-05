use super::*;

#[test]
fn plain_word_with_no_accents_is_not_flagged() {
    assert!(!has_precomposed_accent("стіл"));
}

#[test]
fn word_containing_y_short_is_not_flagged() {
    // "й" (U+0439) decomposes under NFD into "и" + combining breve U+0306
    // -- an ordinary letter, not a stress accent. Regression test for a
    // real bug found during end-to-end smoke testing: "добрий" was
    // incorrectly flagged and skipped entirely.
    assert!(!has_precomposed_accent("добрий"));
    assert!(!has_precomposed_accent("читай"));
}

#[test]
fn word_with_combining_stress_accent_is_not_flagged() {
    // The normal dictionary style: base letter + separate combining accent
    // character. This is the NFD form that should be accepted, not flagged.
    let combining_form = "чита\u{0301}ти";
    assert!(!has_precomposed_accent(combining_form));
}

#[test]
fn word_with_precomposed_stress_accent_is_flagged() {
    // A single codepoint that already has the acute accent baked in (NFC
    // form of an accented letter), as opposed to base+combining (NFD).
    let precomposed_form = "чит\u{00e1}ти"; // á = U+00E1, precomposed
    assert!(has_precomposed_accent(precomposed_form));
}

#[test]
fn strip_accents_removes_stress_marks_but_preserves_y_short() {
    let word = "чита\u{0301}ти";
    assert_eq!(strip_accents(word), "читати");
    assert_eq!(strip_accents("добрий"), "добрий");
    assert_eq!(strip_accents("читай"), "читай");
}
