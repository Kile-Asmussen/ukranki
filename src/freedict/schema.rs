use serde::Deserialize;

#[derive(Deserialize, Debug)]
pub struct Response {
    pub word: String,
    pub entries: Vec<Entry>,
}

#[derive(Deserialize, Debug)]
pub struct Entry {
    pub language: Language,
    #[serde(rename = "partOfSpeech")]
    pub part_of_speech: String,
    pub pronunciations: Vec<Pronunciation>,
    pub forms: Vec<Form>,
    pub senses: Vec<Sense>,
}

impl Entry {
    /// The first pronunciation's IPA text, if any.
    pub fn ipa(&self) -> Option<&str> {
        self.pronunciations.iter().find(|p| p.kind == "ipa").map(|p| p.text.as_str())
    }

    /// True if every sense is a "form of" another word (i.e. this entry
    /// describes an inflected form, not a dictionary headword in its own
    /// right).
    pub fn is_form_of(&self) -> bool {
        !self.senses.is_empty() && self.senses.iter().all(Sense::is_form_of)
    }

    /// Forms carrying every tag in `tags` (e.g. `["canonical"]`,
    /// `["genitive", "plural"]`).
    pub fn forms_with_tags<'e, 't>(&'e self, tags: &'t [&'t str]) -> impl Iterator<Item = &'e Form> + use<'e, 't> {
        self.forms.iter().filter(move |f| tags.iter().all(|t| f.has_tag(t)))
    }

    /// The first form carrying every tag in `tags`, if any.
    pub fn form_with_tags(&self, tags: &[&str]) -> Option<&Form> {
        self.forms_with_tags(tags).next()
    }

    /// Forms that are actual word forms, excluding inflection-template
    /// metadata entries (tagged "table-tags", "inflection-template", or
    /// "class" -- see NOTES/TODO.md Step 9).
    pub fn real_forms(&self) -> impl Iterator<Item = &Form> {
        const METADATA_TAGS: &[&str] = &["table-tags", "inflection-template", "class"];
        self.forms.iter().filter(|f| !METADATA_TAGS.iter().any(|t| f.has_tag(t)))
    }

    /// Forms carrying a metadata tag (the complement of `real_forms`) --
    /// e.g. the `uk-conj`/`1a`-style inflection-class info, useful for the
    /// word-class/stem-type card field.
    pub fn template_metadata(&self) -> impl Iterator<Item = &Form> {
        const METADATA_TAGS: &[&str] = &["table-tags", "inflection-template", "class"];
        self.forms.iter().filter(|f| METADATA_TAGS.iter().any(|t| f.has_tag(t)))
    }

    /// Senses that are translations/definitions, excluding "form of" senses
    /// (which are grammatical notes about an inflected form, not
    /// translations of a headword).
    pub fn translation_senses(&self) -> impl Iterator<Item = &Sense> {
        self.senses.iter().filter(|s| !s.is_form_of())
    }
}

#[derive(Deserialize, Debug)]
pub struct Language {
    pub code: String,
    pub name: String,
}

#[derive(Deserialize, Debug)]
pub struct Pronunciation {
    #[serde(rename = "type")]
    pub kind: String,
    pub text: String,
    pub tags: Vec<String>,
}

#[derive(Deserialize, Debug)]
pub struct Form {
    pub word: String,
    pub tags: Vec<String>,
}

impl Form {
    pub fn has_tag(&self, tag: &str) -> bool {
        self.tags.iter().any(|t| t == tag)
    }

    /// Grammatically nonexistent form, represented by the API as a literal
    /// "-" word -- the freedict-API equivalent of Kyiv Dictionary's
    /// `--------` empty-cell placeholder (see NOTES/TODO.md Step 9).
    pub fn is_nonexistent(&self) -> bool {
        self.word == "-"
    }
}

#[derive(Deserialize, Debug)]
pub struct Sense {
    pub definition: String,
    pub tags: Vec<String>,
    pub subsenses: Vec<Sense>,
}

impl Sense {
    pub fn has_tag(&self, tag: &str) -> bool {
        self.tags.iter().any(|t| t == tag)
    }

    pub fn is_form_of(&self) -> bool {
        self.has_tag("form of")
    }
}
