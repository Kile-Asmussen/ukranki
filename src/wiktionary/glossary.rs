/// Glossary for abbreviations that appear only in Wiktionary inflection-table
/// captions (e.g. "inan hard masc-form accent-b і-о"), which lack `<abbr
/// title="...">` expansions unlike most other Wiktionary grammar markers.
///
/// Seeded from investigation samples; to be expanded as more vocabulary is
/// encountered.
const CAPTION_ABBREVIATIONS_EN: &[(&str, &str)] = &[
    ("inan", "inanimate"),
    ("anim", "animate"),
    ("hard", "hard stem"),
    ("soft", "soft stem"),
    ("masc-form", "masculine-form"),
    ("fem-form", "feminine-form"),
    ("neut-form", "neuter-form"),
];

pub fn translate_caption_abbreviation(abbr: &str) -> Option<&'static str> {
    CAPTION_ABBREVIATIONS_EN
        .iter()
        .find(|(a, _)| *a == abbr)
        .map(|(_, en)| *en)
}
