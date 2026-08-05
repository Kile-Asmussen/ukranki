# Anki Note format sketch — for review

Draft field list against the freedictionaryapi.com source, per
NOTES/FREEDICT-PLAN.md Step 5 ("Anki schema / orchestration" verdict) and
NOTES/TODO.md Step 11. Not implemented yet — this is the design to review
before `anki.rs`/note-building code is written.

## Fields

| Field | Content | Format | Source |
|---|---|---|---|
| `UkrWord` | Canonical word form | plain text | `freedict::lookup::canonical_word_for` (already implemented) |
| `IPA` | Pronunciation | plain text | `Entry::ipa()`, first (primary) entry. Multiple entries/dialectal variants -- see open question 1 below. |
| `AltForms` | Alternative forms | plain text | `Entry::forms_with_tags(&["alternative"])`, comma-separated. Confirmed real via `у`/`в` fixture. |
| `Features` | Key grammatical features (gender, animacy, transitivity, aspect, ...) | plain text | `Entry.part_of_speech` + tags scattered across `Entry.forms`/`Sense.tags` (e.g. `"masculine"`, `"inanimate"`, `"imperfective"`, `"transitive"`) -- needs a filter list, see open question 2. |
| `Translations` | Definition/translation list | simple HTML (`<ol>`, some highlighting) | `Entry::translation_senses()` → `<li>` per sense, across all stitched entries |
| `Inflection` | Reconstructed inflection table | HTML table | `Entry::real_forms()`, grouped/ordered per NOTES/TODO.md Step 9's canonical ordering findings |
| `WordClass` | Word class / stem type | plain text | `Entry::template_metadata()` (e.g. `uk-conj`, `1a`) -- needs translation from raw template codes to something readable, see open question 3 |
| `Notes` | Manual fill-in | plain text | blank, user-authored (carried over from original SPEC) |
| `Danish` | Manual fill-in / Danish grammar terms | plain text | blank, user-authored (carried over from original SPEC) |

Dropped from the original SPEC-era schema: `WikiDefinition`/`WikiInflect`
(now folded into `Translations`/`Inflection` since there's one source, not
two); `KyivDefinition`/`KyivInflect` (Kyiv shelved). `WikiAudio`/`GenAudio`
stay as still-empty stub fields per the original audio-scaffolding
decision (unaffected by this pivot).

## Tags

Per the "tag extensively" directive, proposed taxonomy (draft, all subject
to your revision):

- **Part of speech**: `noun`, `verb`, `adjective`, `adverb`, `preposition`,
  `interjection`, `conjunction`, `numeral`, `pronoun`, `particle`, ... —
  one tag per entry's `part_of_speech`, all stitched entries' tags applied
  to the one note (a word with both noun and adverb senses gets both tags).
- **Grammatical features**: `masculine`/`feminine`/`neuter` (gender),
  `animate`/`inanimate`, `imperfective`/`perfective` (aspect),
  `transitive`/`intransitive` — pulled from the same tag vocabulary as the
  `Features` field, so the field and the tags are two views of the same
  underlying data, not independently maintained.
- **Source status**: was there a `--danish` translation filled in? A
  `needs-review` or similar tag for notes where citation-form resolution
  fell back to the raw queried word (i.e. `canonical_word_for` returned
  `None`) might be useful for the user to manually audit low-confidence
  cards — not in the original spec, proposing it here for consideration.

Exact tag string casing/format (e.g. `imperfective` vs `aspect::imperfective`
Anki-hierarchical-tag style) not yet decided — flagging as an open question
below since it affects how well the subdeck-building use case works.

## Open questions for you

1. **Multiple pronunciations**: some entries have several (e.g. стіл's
   standard `[sʲtʲiɫ]` plus a `[stiɫ]` tagged `"dialectal"`). Show only the
   primary one, or list both with their register tags?

VERDICT: Only primary.

2. **`Features` field filter list**: which tags count as "key features"
   worth surfacing vs. noise? E.g. `"table-tags"`/`"inflection-template"`
   clearly don't belong (already excluded via `real_forms`/
   `template_metadata` split), but where's the line for things like
   register tags (`"dialectal"`) that showed up in `pronunciations` too?

VERDICT: as per investigation, include everything in `senses[].tags` but prefix them with categories, as per the answer to 5, below.

3. **`WordClass` field content**: the raw `uk-conj`/`1a`-style codes aren't
   human-readable on their own (Wiktionary's own inflection-template
   naming convention) — do these need a translation glossary (similar to
   the old Kyiv grammar-term glossary, now dormant in `src/kyiv/glossary.rs`
   but the *pattern* still applies), or is showing the raw code acceptable
   for an MVP flashcard?

VERDICT: Definitely needs translations.

4. **Multi-entry stitching order**: when an entry list mixes genuinely
   different parts of speech for one canonical word (e.g. у: character +
   preposition + preposition), should `Translations`/`Inflection` group by
   part of speech with sub-headings, or just concatenate senses/forms in
   raw response order? (The "character" letter-entry itself should
   presumably be filtered out entirely per SPEC's original "discard Letter
   sections" rule — worth confirming that rule still applies here.)

VERDICT: Group by part of speech. Filter out anything that isn't a part of speech, e.g. "letter".

5. **Anki tag format**: flat tags (`imperfective`) vs. hierarchical
   (`aspect::imperfective`) — Anki supports `::`-nested tags for browser
   sidebar grouping, which might suit the "extensive tagging for subdecks"
   goal better than flat tags. Preference?

VERDICT: Hierarchical is best.

## Category taxonomy for `senses[].tags` prefixing — FINAL (2026-08-05)

Grammatically-intrinsic feature tags are prefixed with the entry's own
`part_of_speech`, not an abstract grammar-category name. Register/social
tags keep a dedicated `register::` prefix. Unrecognized tags fall back to
`other::<tag>` (kitchen sink, nothing from `senses[].tags` is ever dropped
silently). `"usually"`-style qualifiers nest as a third segment on the tag
they modify, exploiting Anki's unlimited `::` nesting depth.

| Observed tag | Hierarchical tag |
|---|---|
| `masculine` (on a noun entry) | `noun::masculine` |
| `feminine`/`neuter` | `noun::feminine` / `noun::neuter` (by the same pattern) |
| `animate`/`inanimate` | `noun::animate` / `noun::inanimate` |
| `transitive`/`intransitive` | `verb::transitive` / `verb::intransitive` |
| `imperfective`/`perfective` | `verb::imperfective` / `verb::perfective` |
| `uncountable`/`countable` | `noun::uncountable` / `noun::countable` |
| `rare` | `register::rare` |
| `dialectal` | `register::dialectal` |
| `usually` + adjacent tag | third segment on the modified tag, e.g. `noun::uncountable::usually`, `register::formal::usually` |
| anything unrecognized | `other::<tag>` |

Implementation: prefix is derived from the entry's own `part_of_speech`
field for anything not register/other -- **no separate category-lookup
table needed for those**, just `format!("{part_of_speech}::{tag}")`. Only
`register`/`other` classification (which raw tag strings count as
"register" vs. everything else) needs a small static set, not a full
glossary.

**Decision (user, 2026-08-05): no defensive coding against hypothetical
data-quality problems (e.g. a transitivity tag appearing on a non-verb
entry) until an MVP exists and a concrete counter-example is found in real
data.** The project's working assumption so far -- trust the API's
structure, verified repeatedly against real fixtures rather than guessed
-- has held up every time it's been checked; keep doing that rather than
speculatively handling cases that haven't been observed.