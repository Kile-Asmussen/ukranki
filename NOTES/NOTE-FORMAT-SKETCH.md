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
2. **`Features` field filter list**: which tags count as "key features"
   worth surfacing vs. noise? E.g. `"table-tags"`/`"inflection-template"`
   clearly don't belong (already excluded via `real_forms`/
   `template_metadata` split), but where's the line for things like
   register tags (`"dialectal"`) that showed up in `pronunciations` too?
3. **`WordClass` field content**: the raw `uk-conj`/`1a`-style codes aren't
   human-readable on their own (Wiktionary's own inflection-template
   naming convention) — do these need a translation glossary (similar to
   the old Kyiv grammar-term glossary, now dormant in `src/kyiv/glossary.rs`
   but the *pattern* still applies), or is showing the raw code acceptable
   for an MVP flashcard?
4. **Multi-entry stitching order**: when an entry list mixes genuinely
   different parts of speech for one canonical word (e.g. у: character +
   preposition + preposition), should `Translations`/`Inflection` group by
   part of speech with sub-headings, or just concatenate senses/forms in
   raw response order? (The "character" letter-entry itself should
   presumably be filtered out entirely per SPEC's original "discard Letter
   sections" rule — worth confirming that rule still applies here.)
5. **Anki tag format**: flat tags (`imperfective`) vs. hierarchical
   (`aspect::imperfective`) — Anki supports `::`-nested tags for browser
   sidebar grouping, which might suit the "extensive tagging for subdecks"
   goal better than flat tags. Preference?
