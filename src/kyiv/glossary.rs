/// Static glossary of Kyiv Dictionary grammar terms (declension case names,
/// verb mood/tense names, aspect, gender) as plain Ukrainian words -- these
/// are not abbreviated on the site, so this is a translation table rather
/// than an abbreviation-expansion table.
///
/// Seeded from investigation samples (стіл, читати, добрий, вода); to be
/// expanded as more of the site's vocabulary is encountered.
const TERMS_EN: &[(&str, &str)] = &[
    // Cases
    ("Називний", "Nominative"),
    ("Родовий", "Genitive"),
    ("Давальний", "Dative"),
    ("Знахідний", "Accusative"),
    ("Орудний", "Instrumental"),
    ("Місцевий", "Locative"),
    ("Кличний", "Vocative"),
    // Number
    ("Однина", "Singular"),
    ("Множина", "Plural"),
    // Verb mood
    ("ДІЙСНИЙ СПОСІБ", "Indicative mood"),
    ("УМОВНИЙ СПОСІБ", "Conditional mood"),
    ("НАКАЗОВИЙ СПОСІБ", "Imperative mood"),
    // Verb tense
    ("ТЕПЕРІШНІЙ ЧАС", "Present tense"),
    ("МИНУЛИЙ ЧАС", "Past tense"),
    ("ДАВНОМИНУЛИЙ ЧАС", "Pluperfect tense"),
    ("МАЙБУТНІЙ ЧАС", "Future tense"),
    // Non-finite forms
    ("НЕОЗНАЧЕНА ФОРМА", "Infinitive"),
    ("ДІЄПРИСЛІВНИК", "Adverbial participle"),
    ("АКТИВНИЙ ДІЄПРИКМЕТНИК", "Active participle"),
    ("ПАСИВНИЙ ДІЄПРИКМЕТНИК", "Passive participle"),
    ("БЕЗОСОБОВА ФОРМА", "Impersonal form"),
];

/// Placeholder Kyiv Dictionary uses in tables for a grammatical form that
/// doesn't exist for a given word.
pub const EMPTY_CELL_PLACEHOLDER: &str = "--------";

/// Translates a Kyiv Dictionary grammar term to English, if known.
pub fn translate_term(term: &str) -> Option<&'static str> {
    TERMS_EN
        .iter()
        .find(|(uk, _)| *uk == term)
        .map(|(_, en)| *en)
}
