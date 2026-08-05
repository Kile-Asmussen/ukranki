use super::schema::{Entry, Form};

const CASES: &[&str] = &["nominative", "genitive", "dative", "accusative", "instrumental", "locative", "vocative"];

/// Finds every form matching every tag in `tags` (forms may carry
/// additional tags beyond those requested, e.g. a genitive-singular form
/// tagged `["genitive", "masculine", "neuter", "singular"]` still matches a
/// `["genitive", "singular"]` query). More than one form can share the same
/// tag set -- alternate spellings/constructions, e.g. читати's two
/// infinitive forms `чита́ти`/`чита́ть` -- so this returns all matches, not
/// just the first.
fn matching_forms<'a>(forms: &[&'a Form], tags: &[&str]) -> Vec<&'a Form> {
    forms.iter().filter(|f| tags.iter().all(|t| f.has_tag(t))).copied().collect()
}

/// Renders a table cell: every distinct matching form's word, joined with
/// ", ", skipping "-" (nonexistent) placeholders. Empty string if nothing
/// matches or every match is a placeholder. Deduplicates identical spellings
/// -- freedictionaryapi.com responses can list the same word+tags
/// combination more than once (confirmed against `./json/stil.json`, whose
/// `forms` repeats the `столи́`/`["nominative","plural"]` entry).
fn cell(forms: &[&Form], tags: &[&str]) -> String {
    let mut seen = std::collections::HashSet::new();
    matching_forms(forms, tags)
        .iter()
        .filter(|f| !f.is_nonexistent())
        .map(|f| f.word.as_str())
        .filter(|word| seen.insert(*word))
        .collect::<Vec<_>>()
        .join(", ")
}

/// Builds a noun declension table: rows are cases, columns are singular/plural.
pub fn noun_table(entry: &Entry) -> String {
    let forms: Vec<&Form> = entry.real_forms().collect();

    let mut rows = String::new();
    for case in CASES {
        let singular = cell(&forms, &[case, "singular"]);
        let plural = cell(&forms, &[case, "plural"]);
        rows.push_str(&format!("<tr><th>{case}</th><td>{singular}</td><td>{plural}</td></tr>"));
    }

    format!("<table><thead><tr><th></th><th>singular</th><th>plural</th></tr></thead><tbody>{rows}</tbody></table>")
}

/// Builds an adjective declension table: rows are cases (accusative split
/// into animate/inanimate), columns are singular-masculine,
/// singular-neuter, singular-feminine, plural.
pub fn adjective_table(entry: &Entry) -> String {
    let forms: Vec<&Form> = entry.real_forms().collect();

    let mut rows = String::new();
    for case in CASES {
        if *case == "accusative" {
            let anim = cell(&forms, &["accusative", "animate", "masculine", "singular"]);
            let inan = cell(&forms, &["accusative", "inanimate", "masculine", "singular"]);
            let neuter = cell(&forms, &["accusative", "neuter", "singular"]);
            let feminine = cell(&forms, &["accusative", "feminine", "singular"]);
            let anim_plural = cell(&forms, &["accusative", "animate", "plural"]);
            let inan_plural = cell(&forms, &["accusative", "inanimate", "plural"]);
            rows.push_str(&format!(
                "<tr><th>accusative (animate)</th><td>{anim}</td><td rowspan=\"2\">{neuter}</td><td rowspan=\"2\">{feminine}</td><td>{anim_plural}</td></tr>"
            ));
            rows.push_str(&format!("<tr><th>accusative (inanimate)</th><td>{inan}</td><td>{inan_plural}</td></tr>"));
            continue;
        }

        let masculine = cell(&forms, &[case, "masculine", "singular"]);
        let neuter = cell(&forms, &[case, "neuter", "singular"]);
        let feminine = cell(&forms, &[case, "feminine", "singular"]);
        let plural = cell(&forms, &[case, "plural"]);
        rows.push_str(&format!("<tr><th>{case}</th><td>{masculine}</td><td>{neuter}</td><td>{feminine}</td><td>{plural}</td></tr>"));
    }

    format!(
        "<table><thead><tr><th></th><th>masculine</th><th>neuter</th><th>feminine</th><th>plural</th></tr></thead><tbody>{rows}</tbody></table>"
    )
}

const PERSONS: &[(&str, &str)] = &[("first-person", "1st"), ("second-person", "2nd"), ("third-person", "3rd")];

/// Builds the verb conjugation tables: one per logical section (infinitive,
/// participles, present/future, imperative, past tense), per the layout
/// confirmed against raw Wiktionary in NOTES/TODO.md Step 9/10. Compound
/// (periphrastic) tenses are prose explanation on Wiktionary, not real
/// `forms` data, and are not reconstructed here.
pub fn verb_tables(entry: &Entry) -> String {
    let forms: Vec<&Form> = entry.real_forms().collect();

    let mut html = String::new();

    let infinitive = cell(&forms, &["infinitive"]);
    if !infinitive.is_empty() {
        html.push_str(&format!("<table><caption>Infinitive</caption><tbody><tr><td>{infinitive}</td></tr></tbody></table>"));
    }

    let participle_rows: String = [("active", "active"), ("passive", "passive"), ("adverbial", "adverbial")]
        .iter()
        .map(|(tag, label)| {
            let present = cell(&forms, &[tag, "present"]);
            let past = cell(&forms, &[tag, "past"]);
            format!("<tr><th>{label}</th><td>{present}</td><td>{past}</td></tr>")
        })
        .collect();
    if !participle_rows.is_empty() {
        html.push_str(&format!(
            "<table><caption>Participles</caption><thead><tr><th></th><th>present</th><th>past</th></tr></thead><tbody>{participle_rows}</tbody></table>"
        ));
    }

    let mut present_future_rows = String::new();
    for (tag, label) in PERSONS {
        let present_s = cell(&forms, &[tag, "present", "singular"]);
        let future_s = cell(&forms, &[tag, "future", "singular"]);
        let present_p = cell(&forms, &[tag, "present", "plural"]);
        let future_p = cell(&forms, &[tag, "future", "plural"]);
        present_future_rows.push_str(&format!(
            "<tr><th>{label} sg.</th><td>{present_s}</td><td>{future_s}</td></tr><tr><th>{label} pl.</th><td>{present_p}</td><td>{future_p}</td></tr>"
        ));
    }
    if !present_future_rows.is_empty() {
        html.push_str(&format!(
            "<table><caption>Present / future</caption><thead><tr><th></th><th>present</th><th>future</th></tr></thead><tbody>{present_future_rows}</tbody></table>"
        ));
    }

    let mut imperative_rows = String::new();
    for (tag, label) in PERSONS {
        let singular = cell(&forms, &[tag, "imperative", "singular"]);
        let plural = cell(&forms, &[tag, "imperative", "plural"]);
        imperative_rows.push_str(&format!("<tr><th>{label}</th><td>{singular}</td><td>{plural}</td></tr>"));
    }
    if !imperative_rows.is_empty() {
        html.push_str(&format!(
            "<table><caption>Imperative</caption><thead><tr><th></th><th>singular</th><th>plural</th></tr></thead><tbody>{imperative_rows}</tbody></table>"
        ));
    }

    let mut past_rows = String::new();
    for (tag, label) in [("masculine", "masculine"), ("feminine", "feminine"), ("neuter", "neuter")] {
        let singular = cell(&forms, &[tag, "past", "singular"]);
        past_rows.push_str(&format!("<tr><th>{label}</th><td>{singular}</td></tr>"));
    }
    let past_plural = cell(&forms, &["past", "plural"]);
    if !past_rows.is_empty() || !past_plural.is_empty() {
        html.push_str(&format!(
            "<table><caption>Past tense</caption><thead><tr><th></th><th>singular</th></tr></thead><tbody>{past_rows}<tr><th>plural</th><td>{past_plural}</td></tr></tbody></table>"
        ));
    }

    html
}

/// Builds the inflection table(s) for `entry`, dispatching on its
/// `part_of_speech`. Parts of speech that don't inflect (prepositions,
/// interjections, ...) have no table at all -- their card content comes
/// from the `Translations` field's definition prose instead, not a
/// separate inflection-practice table (user decision, 2026-08-05).
pub fn tables_for(entry: &Entry) -> String {
    match entry.part_of_speech.as_str() {
        "noun" => noun_table(entry),
        "adjective" => adjective_table(entry),
        "verb" => verb_tables(entry),
        _ => String::new(),
    }
}
