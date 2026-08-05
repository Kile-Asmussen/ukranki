# TODO

Design plan for `ukranki`. See NOTES/SPEC.md for interpretation notes.

Status legend: `[ ]` not started, `[~]` in progress, `[x]` done.

## 0. Investigation (blocking for glossary work) — DONE 2026-08-03

- [x] Pull sample Kyiv Dictionary pages via `wget` into `./slop/` for стіл (noun), читати (verb), добрий (adjective), вода (noun) — lookup + conjugation/declension pages.
- [x] Pull sample Wiktionary pages via `wget` into `./slop/` for the same words.
- [x] Document findings inline in NOTES/SPEC.md under each relevant heading.

Key results (see NOTES/SPEC.md for full detail):
- Kyiv Dictionary lookup/conjugation URLs are server-rendered, not AJAX — all query params must be present as real `&`-separated params (single-param or malformed queries silently return the empty search form).
- Most Wiktionary grammar abbreviations are self-expanding via `<abbr title="...">` — no glossary needed for those; a manual glossary is only needed for inflection-table caption abbreviation strings (e.g. `inan hard masc-form accent-b і-о`) which have no `title` attributes.
- Kyiv Dictionary declension/conjugation tables use plain-text Ukrainian row/section headers (no abbreviations to expand, just translate) — case names, mood/tense names, aspect.
- "Empty" table cells can be a literal `--------` placeholder string, not blank content — cleanup logic must check for this explicitly.
- Wiktionary pages can have repeated headings for homonyms (`Noun`, `Noun_2`, ...) — don't assume heading uniqueness.
- Not-found word: no `results-panel` div; instead `<h4><strong>Нічого не знайдено.</strong></h4>`.
- Root-word redirect: no explicit "did you mean" banner — detect by comparing the queried word to the canonical word shown in the `results-panel` heading (`<span style="font-size: 18px; font-weight: bold">`); if they differ, it's a redirect. That heading text is also the authoritative dedup key.

## 1. Project scaffold — DONE 2026-08-03

- [x] `clap` derive-based CLI: `LIST`, `OUTPUT` positional args; `--danish`, `--audio`, `--tts` flags (latter two stubbed as "not yet implemented", warn-and-ignore at runtime).
- [x] Argument validation: LIST exists, OUTPUT does not already exist (hard error otherwise).
- [x] Rootcause wired in for error handling (`rootcause` crate confirmed; API is `rootcause::Result`/`rootcause::Report` + `rootcause::prelude::ResultExt` with `.context(...)`/`.context_with(|| ...)`, and `rootcause::bail!` — not `anyhow`-style `Context`/`.with_context()` as first assumed).
- [x] Module layout in place: `main.rs`, `cli.rs`, `cache.rs`, `throttle.rs`, `logging.rs`, `anki.rs`, `accents.rs`, `kyiv/{mod,lookup,glossary}.rs`, `wiktionary/{mod,page,glossary}.rs`.
- [x] `cargo build`/`cargo run -- --help` verified working; help text matches SPEC's usage sketch.

## 2. Core infrastructure — DONE 2026-08-03 (except final wall-clock log line, blocked on Step 7)

- [x] Async runtime: `tokio` added (rt-multi-thread, macros, time, sync, fs, io-util) — reqwest switched to async (`rustls`, `json` features, `blocking` dropped).
- [x] Word list loading + input-line dedup (preserve order, warn on duplicate lines) — `main.rs::load_word_list`. Smoke-tested via `cargo run` against a real file: correctly counted words, no false-positive dupes.
- [ ] Canonical-word dedup: `HashSet` of root words as returned by Kyiv Dictionary, checked after redirect resolution. Declared in `main.rs` but not yet wired into a pipeline (blocked on Kyiv lookup HTML parsing, Step 3).
- [x] Accent detection/skip logic — `accents::has_precomposed_accent` implemented via `unicode-normalization` (NFD-length comparison). Not yet unit tested (Step 8).
- [x] HTML cache (`cache.rs`: `cache_key`/`read_cached`/`write_cached`) + new `http.rs` combining it with the per-domain throttle into real `reqwest` fetch functions: `fetch_cached` (plain, used by Wiktionary) and `fetch_cached_with_retry` (10s timeout, retries specifically on 503 up to 2 extra attempts, any other error fails immediately — per spec's exact wording). `kyiv::lookup`/`fetch_conjugation` and `wiktionary::page::fetch` now build their URLs and call through to these; only the HTML *parsing* (results-panel/not-found detection, #Ukrainian section) remains `todo!()`, correctly deferred to Steps 3/4.
- [x] Per-domain throttle (`throttle::Throttle`, 5s `MIN_INTERVAL`) — now actually exercised via `http.rs`.
- [x] Logging (`logging.rs`: `init`/`info`/`warn`/`error`, dual sink to stdout + `.ukranki/log.txt`) — `info`/`warn` exercised end-to-end via word-list loading and ETA logging in the smoke test below; `error` (Rootcause report formatting) not yet exercised, no error path hit it yet.
- [x] Startup ETA estimate (`timing.rs::estimate_total`, `format_duration`) — wired into `main.rs`, smoke-tested: 68-word input list produced "estimated time to completion: 12m 28s", matching the `2 × (5s throttle + 500ms assumed roundtrip) × word_count` model.
- [ ] Final wall-clock time report — `timing::Stopwatch` is started in `main.rs` but the closing log line is blocked on Step 7 (needs a real processed-count and a reachable point after the pipeline, not before the current `todo!()`).

Design note on Rootcause API: initial assumption (anyhow-style `Context` trait, `.with_context()`) was wrong — verified against docs.rs and corrected to `rootcause::prelude::ResultExt` with `.context(...)`/`.context_with(|| ...)`, `rootcause::bail!`, and `rootcause::Report`/`Result` (a generic `Report<Context>` type with `Report`/`Result` as the type-erased `Dynamic`-context default — `.into_dynamic()` needed to normalize a `Report<String>` from `.context_with()` back to the default before returning it from a function typed `Result<T>`).

Smoke test performed: `cargo run -- NOTES/TODO.md /tmp/nonexistent-output-test.apkg` — confirmed word loading, ETA logging, and the expected `todo!()` panic at the correct point (pipeline start), with no output file created.

## 3–8 (ORIGINAL, SUPERSEDED 2026-08-04). Kyiv Dictionary + raw Wiktionary scraping

**Status: shelved, not deleted.** Kyiv Dictionary proved unreliable (suspected
wartime power-outage-driven downtime); the project is pivoting to
freedictionaryapi.com as primary source (see the new numbered steps below,
and NOTES/FREEDICT-PLAN.md for the full pivot writeup). `src/kyiv/` is
**complete, tested, and working** as of this pivot (lookup panel parsing,
definition cleanup, conjugation-table cleanup/translation, glossary — 11
tests passing against `./slop/` fixtures) but is being **disconnected from
the active pipeline** and kept only as a reference for prior design
decisions. Once the freedictionaryapi.com pipeline is stable, `src/kyiv/`
will be deleted outright (user decision, NOTES/FREEDICT-PLAN.md). Raw
Wiktionary HTML scraping (`src/wiktionary/`) was never implemented past
stubs and is very likely to be dropped entirely too — see Step 9 below,
first item, which is a go/no-go investigation on that question.

The original detailed Step 3 (Kyiv scraping) / Step 4 (raw Wiktionary
scraping) / Step 5 (glossary data) breakdowns are preserved in git history
(this file's prior revision) rather than reproduced here, since they no
longer describe the active plan. Consult `git log -- NOTES/TODO.md` if the
Kyiv/raw-Wiktionary approach is ever revived.

## 9. freedictionaryapi.com investigation — DONE 2026-08-04 (two minor loose ends flagged for Step 10, not blocking)

Full context: NOTES/FREEDICT-PLAN.md. Fixture workflow: `wget` JSON
responses into `./json/` (allowlisted), `?pretty=true` for readability.
JSON fixtures are checked into git going forward (CC BY-SA 4.0 licensed,
unlike Kyiv Dictionary's presumably-unlicensed HTML) — the old `./slop/`
HTML fixtures are now obsolete and should be deleted once `./json/`
fixtures cover the same representative word set.

- [x] Verb aspect-pair cross-referencing — DONE 2026-08-04, resolved and then some. Fetched починатися (`./json/pochynatysia.json`): `forms` includes `{"word": "почина́тися", "tags": ["canonical", "imperfective"]}` **and** `{"word": "поча́тися", "tags": ["perfective"]}` — the perfective counterpart is named structurally as a tagged form entry, no prose-parsing needed.
  - **Bigger finding: a `"canonical"` tag exists and directly marks the citation form**, at least for some parts of speech. Checked across all four original sample words:
    - Verb (починатися): `"canonical"` marks the imperfective infinitive.
    - Adjective (добрий): `"canonical"` marks the positive-degree headword (`до́брий`).
    - Noun (стіл): **no `"canonical"` tag present anywhere in `forms`** — the array starts directly with `{"word": "stil", "tags": ["romanization"]}`, no self-referential canonical entry at all.
    - Pattern hypothesis (not yet fully confirmed): `"canonical"` appears when the headword needs disambiguating from sibling forms *within the same forms table* (aspect pairs for verbs, comparison degrees for adjectives); nouns don't get one because nominative singular is unambiguous within a single noun's own declension table and doesn't need a marker to pick out from siblings. **Still needs testing against a noun that plausibly has such internal ambiguity (e.g. one with irregular/multiple stems) before treating this as a firm rule** — not yet done.
  - Some `forms` entries are inflection-template metadata, not real word forms — must be filtered by tag before reconstructing an inflection table: `"table-tags"` (e.g. `{"word": "imperfective", "tags": ["table-tags"]}`), `"inflection-template"` (e.g. `{"word": "uk-conj", "tags": ["inflection-template"]}`), `"class"` (e.g. `{"word": "1a", "tags": ["class"]}`).
  - Grammatically nonexistent forms are represented as `{"word": "-", "tags": [...]}` — the freedict-API equivalent of Kyiv Dictionary's `--------` empty-cell placeholder, but the literal string is just `"-"` here.
  - **Unexpected finding — accent-stripping can cause homograph collisions.** Querying the plural-only "waters" sense (Kyiv Dictionary's во́ди panel) via its accent-stripped spelling "води" returns **three separate `entries`, all `"form of"`-tagged**: genitive singular of вода́, nominative/accusative/vocative plural of вода́, and (completely unrelated) second-person imperative of водити ("to lead", an unrelated verb that happens to share the unaccented spelling). See `./json/vody.json`. This means the earlier Kyiv-Dictionary-driven assumption that "во́ди is its own semi-independent lexical item" doesn't hold the same way against this API — it's just a `"form of"` sense of вода́ here. Accent-stripping before querying (necessary; API doesn't match accented input) can merge genuinely distinct accented headwords into one ambiguous query and return an unrelated word's forms mixed in with the intended one's.
  - **CORRECTION 2026-08-04 (caught via `src/freedict/test.rs`, initial writeup above was wrong on one point): all three `води` entries DO carry a `"canonical"` tag** — I misread the JSON when first writing this up. But the tag's actual meaning is narrower than assumed: it marks the standard accented spelling of *that entry's own headword*, even when the headword is itself a `"form of"` sense of a different base lemma (e.g. the genitive-singular entry's `"canonical"` form is `"води́"` — an accented spelling of the queried inflected form itself, not `"вода́"`, the true dictionary citation form).
  - **RESOLVED 2026-08-04**: `src/freedict/lookup.rs::canonical_word_for` now implements the correct priority: if an entry's senses are *all* `"form of"`-tagged, parse the true base word out of the first such sense's `definition` string (regex `of (\S+) \(`) rather than trusting that entry's own `"canonical"` tag; otherwise use the `"canonical"`-tagged form if present; otherwise `None` (caller falls back to the raw queried word, e.g. for nouns like стіл which have neither). Verified against `./json/vody.json`: correctly resolves to `вода́`, not `води́`. Regex pattern is still only validated against the samples gathered so far — flag for more testing if odd base-word extractions turn up against a wider word set later.
- [x] Language filtering (`language=uk` cross-contamination risk) — user verdict: safe assumption, no further check needed.
- [x] Audio schema support — user verdict: disregard for MVP, audio remains a future feature regardless of what the schema supports.
- [x] Accent handling — user verdict: NFD-decompose (strip accents) before querying, since testing confirmed the API needs unaccented input; the response's own data provides the canonical accented form to use as `UkrWord` on the card, so `accents::has_precomposed_accent`/a new strip-accents helper still gate/prep this path, just differently than originally planned for raw Wiktionary.
- [x] Inflection table reconstruction feasibility — DONE 2026-08-04. Additional samples confirm the `forms` array consistently carries enough tag data across noun/verb/adjective. `partOfSpeech` reliably distinguishes which reconstruction shape to use.
- [x] Translation-list richness via `?translations=true` — resolved as an accepted MVP tradeoff, no further action needed. Works, but noticeably thinner than Kyiv Dictionary's translation lists (e.g. вода → only "water"). Learner expected to infer adjectival/adverbial senses of locative/instrumental case forms themselves. Some words (e.g. prepositions) have rich lists regardless.
- [x] Canonical row/column ordering for reconstructed inflection tables — DONE 2026-08-04, cross-checked against `./slop/wiki_stil` and `./slop/wiki_chytaty` (raw Wiktionary HTML tables, from the original Step 0 investigation):
  - **Noun declension**: columns singular, plural (in that order); rows nominative, genitive, dative, accusative, instrumental, locative, vocative (in that order). Confirmed directly from `wiki_stil`'s `<th>` sequence.
  - **Verb conjugation**: more complex, sectioned layout rather than a uniform grid — infinitive row, then a participles sub-table (present/past tense × active/passive/adverbial forms), then a person/tense grid (1st/2nd/3rd person × singular/plural, present/future), with further sections presumably following for past tense, conditional, imperative (not fully transcribed here, but the pattern and a concrete reference file — `./slop/wiki_chytaty` around line 994 onward — exist to consult during Step 10 implementation rather than needing to be fully re-derived from scratch).
  - Adjective comparison-degree ordering not yet checked directly (positive → comparative → superlative is the expected order but unconfirmed against a raw Wiktionary sample) — flag for a quick check during Step 10 implementation if adjective inflection tables are in scope for the MVP.
  - **UPDATE 2026-08-05**: checked directly against `./slop/wiki_dobryi` (refetched). Correction to the item above: **comparison degree is NOT a table at all** -- Wiktionary presents comparative/superlative adjective forms as prose in the headword line (`(comparative кра́щий or лі́пший or (rare) добрі́ший, superlative найкра́щий or ..., adverb до́бре)`), not as part of the Declension table. The Declension table itself is purely case/gender/number agreement: columns = singular-masculine, singular-neuter, singular-feminine, plural (in that order); rows = same case order as nouns (nominative, genitive, dative, accusative [animate/inanimate split], instrumental, locative, vocative). Confirmed `forms` carries matching `case`+`gender`+`number` tag combinations for this shape.
  - **Verb conjugation table, full shape now confirmed** (`./slop/wiki_chytaty` around line 994-1160): multiple distinct sub-tables/sections, not one grid: (1) infinitive; (2) participles grid (present/past tense × active/passive/adverbial); (3) present/future tense × person (1st/2nd/3rd) × number (singular/plural) grid; (4) imperative × person × number; (5) past tense × gender (masculine/feminine/neuter singular, ungendered plural); (6) "compound tenses" (future, past perfect, conditional) -- this last section is explanatory prose about periphrastic constructions (e.g. "бути + infinitive"), not real `forms`-array data, and is out of scope for table reconstruction. Confirmed `forms` carries matching tag categories (`active`/`passive`/`adverbial`, `imperative`, etc.) for sections 1-5.
  - **Design implication**: given the real structural difference between the noun/adjective case (one uniform grid) and the verb case (several distinct sub-tables), `Inflection` field reconstruction should build **one HTML table per logical section**, driven by a per-part-of-speech "shape" definition, not a single universal grid-builder function.

## 10. `src/freedict/` module — IN PROGRESS 2026-08-04

Per NOTES/FREEDICT-PLAN.md "Proposed implementation shape" (all sub-items there marked APPROVED unless noted otherwise):

- [x] `src/freedict/mod.rs` — module wiring, following the `kyiv`/`wiktionary` mod.rs + `#[path = "test.rs"]` convention already established.
- [x] `src/freedict/client.rs` — `fetch(word) -> Result<Response>` through existing `http::fetch_cached` (plain, no retry, as planned) + existing `Throttle`. `DOMAIN = "freedictionaryapi.com"` constant, `entry_url(word)` following the established per-source URL-composition pattern.
  - [ ] Still not decided: whether the existing blanket 5s `MIN_INTERVAL` throttle is right for this API's documented 1000 req/hour (~3.6s sustained) limit, or whether it needs its own configurable interval — not blocking (5s is a safe floor, just possibly overcautious), revisit later.
- [x] `src/freedict/schema.rs` — `#[derive(Deserialize)]` structs (`Response`, `Entry`, `Language`, `Pronunciation`, `Form`, `Sense`) via `serde`/`serde_json`. Confirmed these were **not** already available as direct dependencies (only transitive via reqwest's `json` feature) — added explicitly via `cargo add serde --features derive` and `cargo add serde_json`, per CLAUDE.md convention. Schema deliberately omits fields not needed yet (`source`, `examples`/`quotes`/`synonyms`/`antonyms`/`subsenses` on `Sense`) — confirmed via test that serde's default permissive-unknown-fields behavior means this is safe, no `deny_unknown_fields` anywhere.
- [x] `src/freedict/lookup.rs` — `entries: []` → not-found; multiple `entries` → `LookupResult::Found` carries the full `Vec<Entry>` for the caller to stitch together (concatenation itself not yet implemented, that's Anki-note-building territory, Step 11/12). Citation-form (`canonical_word_for`) implemented and corrected per the finding above: `"form of"`-sense definition-string parsing takes priority over an entry's own `"canonical"` tag; falls back to `"canonical"` tag if not a `"form of"` entry; falls back to the raw queried word if neither applies (e.g. стіл).
- [x] Accent handling — **not yet wired into the pipeline**: `client::fetch`'s docs assume the caller passes an already-accent-stripped `word`, but no caller exists yet (Step 12, orchestration) and no accent-stripping helper has been added to `accents.rs` for this purpose yet (the existing `has_precomposed_accent`/`strip_accents` were written for the old raw-Wiktionary NFD-decompose plan — need to confirm they're still the right primitives, likely yes, but not yet exercised against this new call site).
- [x] 6 tests passing in `src/freedict/test.rs` against real `./json/` fixtures (стіл, добрий, починатися, води, plus a synthetic not-found case) — full suite now 17 tests passing across `kyiv` (dormant, still passing) + `freedict`.

- [x] Schema utility methods (user request, 2026-08-05) — added to `src/freedict/schema.rs`: `Entry::ipa()`, `Entry::is_form_of()`, `Entry::forms_with_tags()`/`form_with_tags()`, `Entry::real_forms()`/`template_metadata()` (splits actual word forms from `"table-tags"`/`"inflection-template"`/`"class"` metadata entries), `Entry::translation_senses()` (excludes `"form of"` senses); `Form::has_tag()`/`is_nonexistent()` (the `"-"` placeholder check); `Sense::has_tag()`/`is_form_of()`. `lookup.rs::canonical_word_for` refactored to use these. 5 new tests against `stil`/`pochynatysia`/`vody`/`u` fixtures (added `./json/u.json` for the «у»/«в» `"alternative"`-tag case) — 22 tests passing total.
- [x] User refinements: `Sense.subsenses: Vec<Sense>` added to the schema for completeness (unused by MVP logic but round-trips correctly); `FORM_OF_BASE_WORD` regex narrowed from `\S+` to `[\p{IsCyrillic}\p{M}]+` (Cyrillic + combining marks only) for robustness.

- [x] Hierarchical Anki tag design finalized and implemented, 2026-08-05 — see NOTES/NOTE-FORMAT-SKETCH.md "Category taxonomy" for the full design writeup. Summary: `src/freedict/tags.rs::hierarchical_tags(part_of_speech, sense)` builds `{part_of_speech}::{tag}` for grammatically-intrinsic tags (e.g. `noun::masculine`, `verb::transitive`), `register::{tag}` for a small static register-tag set (`rare`, `dialectal`, `dated`, `colloquial`, `formal`, `vulgar`, `literary`, `figuratively`), and nests a `"usually"` qualifier as a third segment (`noun::uncountable::usually`) rather than its own tag. No `other::` fallback bucket implemented -- per explicit user decision, no defensive coding for hypothetical data-quality problems until an MVP exists and a real counter-example turns up (the project's "trust the API structure, verify against real fixtures" approach has held up every time so far). 4 new tests against `stil`/`chytaty`/`kohaty`/`pyvo` fixtures (added `./json/kohaty.json`, `./json/khata.json`, `./json/pyvo.json`, `./json/velykyi.json` during the `senses[].tags` vocabulary investigation) — 26 tests passing total.
  - Investigation note: `pyvo`/`dobryi` samples also surfaced `"error-unknown-tag"` as a real tag value the API itself emits (in `forms[].tags`, not observed in `senses[].tags` yet) when its own Wiktionary-template-to-tag mapping doesn't recognize something -- independent confirmation from the API's own behavior that an eventual `other::`-style fallback is a reasonable thing to want later, just not built preemptively now.
  - Investigation note: subject-domain/usage-context parenthetical qualifiers in `definition` prose (e.g. хата's `"(architecture, folklore)"`, `"(in phrases)"`) do **not** get mirrored into `senses[].tags` at all -- confirms `senses[].tags` is reliably just grammatical/register properties, never domain/context labels, so "include everything in `senses[].tags`" (the resolved answer to open question 2) doesn't risk pulling in noise from that direction.

- [x] Generalized `Glossary` type, 2026-08-05 (user request) — new `src/glossary.rs` (`Glossary::new`/`translate`/`translate_or_original`, wrapping a static `&[(&str, &str)]` slice), replacing hand-rolled linear search duplicated across `kyiv::glossary`/`wiktionary::glossary`. Both dormant glossaries refactored to use it (behavior-preserving, `kyiv::conjugation` tests still pass unchanged). 3 new tests for `Glossary` itself.
- [x] `WordClass` glossary/description, 2026-08-05 — new `src/freedict/word_class.rs::describe(entry)`, built on `Glossary` + `Entry::template_metadata()`. Two small static tables: `TEMPLATE_NAMES` (`uk-ndecl` → "noun declension", `uk-adecl` → "adjective declension", `uk-conj` → "verb conjugation" — confirmed against `Template:uk-ndecl` appearing directly in `./slop/wiki_stil`'s page-parse-report from the original Step 0 investigation) and `VERB_CLASSES` (`1a` → "class 1a" — confirmed against `./slop/wiki_chytaty`'s "Ukrainian class 1a verbs" category link). Falls back to the raw code via `translate_or_original` for anything not yet catalogued. 4 new tests (verb with both template+class, noun/adjective with template only, preposition with neither) — 33 tests passing total.

- [x] Part-of-speech grouping / non-part-of-speech filtering across a `Vec<Entry>` — DONE 2026-08-05. New `src/freedict/grouping.rs::group_by_part_of_speech(entries)`. Confirmed against all fixtures that `"character"` is the only non-part-of-speech value ever seen (`noun`/`verb`/`adjective`/`preposition` all genuine) -- `NON_PART_OF_SPEECH` filter list has just that one entry, per the no-speculative-defensive-coding approach. Groups preserve first-seen order; entries within a group keep response order. 3 new tests against `у` (character filtered, 2 prepositions merged into one group) and `води` (2 noun entries + 1 unrelated verb entry, correctly kept as 2 separate ordered groups) — 36 tests passing total.
- [x] Inflection table reconstruction — DONE 2026-08-05, new `src/freedict/inflection.rs`. Noun (`noun_table`), adjective (`adjective_table`), and verb (`verb_tables`) all implemented and tested against real fixtures.
  - Design: `cell(forms, tags)` finds every form matching all requested tags (not just the first) and joins distinct spellings with `", "` -- **confirmed real, not hypothetical**: freedictionaryapi.com responses can list the same word+tag-set combination more than once (`./json/stil.json`'s `forms` repeats the `столи́`/`["nominative","plural"]` entry verbatim), and separately, genuinely distinct alternate spellings/constructions share identical tags too (читати's two infinitive forms `чита́ти`/`чита́ть`, its multiple future-tense periphrastic constructions) -- both cases need joining, so `cell()` collects all matches, filters out `"-"` placeholders, and deduplicates identical spellings via a `HashSet` before joining. This was caught by a real test failure (not anticipated in advance), fixed once observed -- consistent with the project's "fix what's actually found, don't speculate" approach.
  - Adjective table also splits the accusative row into animate/inanimate sub-rows (`rowspan` for the shared neuter/feminine cells), matching the raw Wiktionary table's own layout exactly.
  - Verb: one `<table>` per logical section (infinitive; participles present/past × active/passive/adverbial; present/future × person × number; imperative × person × number; past tense × gender singular + ungendered plural), each only emitted if it has any real content -- matches the multi-section layout confirmed in Step 9/10. Compound/periphrastic tenses (future-with-auxiliary, past perfect, conditional) intentionally not reconstructed -- confirmed these are prose explanation on raw Wiktionary, not `forms`-array data.
  - 4 new tests: noun (стіл), adjective (добрий), verb with real content (читати), and verb that's almost entirely `"-"` placeholders (починатися, confirmed it degrades gracefully rather than erroring or leaking placeholder text) — 40 tests passing total.
  - `inflection::tables_for(entry)` dispatches by `part_of_speech` (noun/adjective/verb → respective builder; everything else → empty string). **User clarification (2026-08-05): parts of speech that don't inflect (prepositions, interjections, ...) correctly have no `Inflection` table at all -- their card content comes from the `Translations` field's definition prose instead.** The separate `Inflection` tables exist specifically so a future card template can drill inflection practice; words without inflection simply don't need that template. 1 new test confirming the dispatch (noun/verb get tables, preposition gets empty string) — 41 tests passing total.
  - Still not wired into actual note construction (that's the remaining Step 11/12 work: assembling the `Inflection` field's final HTML from `tables_for` across all part-of-speech groups, and the `Translations` field similarly from `translation_senses()`).

## 11. Card schema extension — DONE 2026-08-05

Full field-by-field design in NOTES/NOTE-FORMAT-SKETCH.md; implementation in `src/anki.rs` (field constants/model/`NoteData`/`build_note`) and `src/freedict/note.rs::build_note_data` (assembly from a lookup response).

- [x] `UkrWord`, `IPA`, `AltForms`, `Features`, `Translations`, `Inflection`, `WordClass` — all implemented per the sketch's field table. `Features` renders as comma-joined raw `senses[].tags` values (not the hierarchical `part_of_speech::tag` strings, which go to the Anki tags instead — the field is prose for the card, the tags are for deck-browser filtering).
- [x] `Notes`, `Danish` — blank stubs, carried over unchanged.
- [x] Dropped fields removed from the model: `WikiDefinition`/`WikiInflect`/`KyivDefinition`/`KyivInflect`. `WikiAudio`/`GenAudio` kept as empty stubs.
- [x] Hierarchical Anki tags — `part-of-speech::{pos}` (one per stitched part-of-speech group) plus `hierarchical_tags()`'s output, deduplicated. `needs-review`-style source-status tag proposed in the sketch was **not** implemented (not decided on, not blocking).
- [x] `note::build_note_data`: groups entries by part of speech, stitches `Translations` as `<h4>{pos}</h4><ol>...</ol>` per group, `Inflection` as `<h4>{pos}</h4>{table}` per group (only for groups with a non-empty table), collects `AltForms`/`WordClass`/tags across all groups with dedup. Tested against стіл (single noun), читати (verb with conjugation), and у (multi-part-of-speech stitching + character-entry filtering + alt-form collection) — all 3 new tests passing, 44 tests total at this point.

## 12. Orchestration / main loop — DONE 2026-08-05 (first working end-to-end pipeline)

`src/main.rs::run` now implements the full per-word pipeline: precomposed-accent check → accent-strip → `freedict::lookup` → not-found/error handling → canonical-word dedup (`HashSet`) → root-word-redirect warning → `note::build_note_data` → `anki::build_note` → deck assembly → `anki::write_deck`. Final summary log (word count + wall-clock time) now reachable and working.

- [x] Error handling: per-word lookup/note-build errors are logged via `logging::error` and the word is skipped, loop continues — matches spec's "never abort the whole run on one word's failure."
- [x] Final summary log — no longer blocked; `timing::Stopwatch` elapsed time and `processed.len()` now logged at the end of a real run.

**Two real bugs found and fixed via first live smoke test** (3-word list: стіл, читати, добрий; not caught by any of the 44 unit tests, since none exercised the live network path or the full `main.rs` loop):

1. **`cache.rs`'s `cache_key` regex used an invalid Unicode property name** (`\p{IsAlphaNum}`, not a real category) — panicked on first actual cache-key computation, since the regex is only compiled lazily on first use and no test had triggered that path. Fixed to `\p{Alphabetic}\p{Nd}` (real categories, confirmed against `regex` crate docs).
2. **Multiple `logging::warn(...)`/`logging::info(...)`/`logging::warn(...)` calls in `main.rs` were missing `.await`** — since these are `async fn -> ()` with no `#[must_use]`, the compiler didn't warn about the dropped, never-executed futures, so warnings silently never printed or logged. Fixed all call sites (4 total) to `.await` properly. This class of bug (silently-dropped unawaited unit-returning futures) isn't caught by the compiler in this project's configuration — worth being deliberately careful about in future logging call sites.
3. **`accents::has_precomposed_accent` had a real false-positive bug**, found via the fixed logging now actually printing: it flagged `добрий` (a perfectly ordinary word, no stress accent at all) because `й` (U+0439) has an unrelated NFD decomposition (`и` + combining breve U+0306) that the function mistook for a precomposed *stress* accent. Since `й` is one of the most common Ukrainian letters, this bug would have silently skipped a large fraction of real words. Fixed by requiring the NFD-decomposed form to specifically contain the combining acute accent (U+0301, the actual stress-mark character) before flagging, not just any decomposition. `strip_accents` had the same class of bug (`.is_mark()` stripped the breve off `й` too) — fixed to filter only the acute-accent codepoint and re-normalize with `.nfc()` so unrelated letters like `й` round-trip correctly. `src/accents/` converted to `mod.rs`+`test.rs`, 5 new regression tests added (49 tests passing total) — this module had zero test coverage before, which is how both bugs went undetected until a live run.
4. **Root-word-redirect false positive**: comparing the API's returned canonical word against the *raw* input word (before accent-stripping) meant any word with a stress accent in its citation form (e.g. читати → чита́ти) was flagged as "not a root word" even though it's the same word, just canonically accented. Fixed to compare against the already-accent-stripped query string instead.

Smoke test after fixes: 3/3 words processed cleanly (стіл, читати, добрий), correct `.apkg` output produced, no false warnings, final summary log correct. User is sourcing a larger real word list for further field testing next.

This step directly supersedes the original Step 6 "Anki output" breakdown (genanki-rs model/fields/tags) — the underlying `anki.rs` model-building mechanics (Model/Note/Deck/Package via genanki-rs) stay the same, but the field list and tag strategy described there are stale and will be replaced by this step's outcome.

## 12. Orchestration / main loop — carries over from original Step 7, adjusted for new source

- [ ] Per-word pipeline: accent-strip → freedict lookup → not-found/form-of handling → (multi-entry stitching) → Anki note construction. No second concurrent source anymore unless Step 9's Wiktionary-necessity investigation concludes raw scraping is still needed for something (see below) — originally this step required concurrent Kyiv+Wiktionary fetches; with Kyiv shelved and raw Wiktionary likely dropped, this may collapse to a single sequential fetch per word rather than needing the two-source concurrency the throttle/timing infrastructure was built for. Revisit `timing::estimate_total`'s two-domain-concurrent assumption once this is settled.
- [ ] Error handling: unchanged from original — any failed step logs the Rootcause error and continues to the next word.
- [ ] Final summary log: word count processed successfully, wall-clock time (was already blocked on this step in the old plan; still blocked here).

## 13. Testing — carries over from original Step 8, fixture location changed

- [ ] Unit tests for freedict schema parsing, canonical-word/form-of extraction, inflection-table reconstruction, accent stripping — same `#[path = "test.rs"]` inline-submodule convention already used for `kyiv::cleanup`/`kyiv::conjugation`/`kyiv::lookup`.
- [ ] Fixture JSON captured from `./json/` samples (Step 9) used as golden-file inputs — no live network calls in tests, matching the existing `./slop/`-fixture convention this replaces.

## Explicitly out of scope for now

- Actual audio fetching (`--audio`) and TTS generation (`--tts`) — stubs only, unaffected by this pivot.
- Additional Anki card types beyond the one starter model.
- Reviving Kyiv Dictionary or raw Wiktionary scraping — both are shelved pending Step 9's findings; `src/kyiv/` slated for outright deletion once the new pipeline is stable, not indefinite dormancy.

## Future feature (not yet scheduled) — unified alternate-form word-list entries

User request 2026-08-04, full detail in NOTES/SPEC.md under "Logic" heading. Summary: allow word-list lines like `у / в` to look up each alternate form independently but compose a single Anki note — `UkrWord` = `/`-separated canonized forms in written order, definition/inflection fields = concatenation of each form's content, reusing the same stitching mechanism as the multiple-results-panel/homonym-section design decision above. Needs its own design pass on word-list parsing (Step 2) and dedup/orchestration (Step 7) interactions before scheduling — not started.
