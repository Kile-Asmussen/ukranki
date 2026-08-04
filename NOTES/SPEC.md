
# Usage

This project is an executable called from the command line.

> **Interpretation notes:** N/A.

# Purpose

As scrape word information from Kyiv dictionary:
    https://www.kyivdictionary.com/uk/?q=[word]&from_lang=uk&to_lang=en
    https://www.kyivdictionary.com/uk/words/conjugation/?word=[word]&lang=uk

Scrape word informaiton from Wikitionary:
    https://en.wiktionary.org/wiki/[word]#Ukrainian

NOTE: wikitionary does not support accents.

Optionally including sound files from Wikitionary and/or generating sound files using Google Translate TTS API, details to be determined.

AUDIO SCAFFOLDING: `--audio`/`--tts` flags, and the `WikiAudio`/`GenAudio` fields, should be scaffolded (present in the CLI/Anki note structure) but implemented as explicit "not yet implemented" stubs for now.

> **Interpretation notes:**
> - "Wikitionary does not support accents" is read as: the live wiki page URL/lookup itself doesn't handle combining-accent characters, which is why the ACCENTS rule below requires skipping accented input words rather than trying to strip accents before lookup.
> - `--audio`/`--tts` are wired into the CLI parser and Anki note schema now (so the schema doesn't change shape later), but at runtime they either no-op or exit with a clear "not yet implemented" error/log line. No network/audio code is written for them yet.

# CLI

The invocation of the tool should have a structure according to the following sketch:

```
usage: ukranki [options] LIST OUTPUT

Download english wikitionary page data for words

arguments:
    LIST   : file containing newline separated list of Ukrainian words
    OUTPUT : anki file to generate

options:
    --danish : use danish grammar terms
```

Errors:
- LIST file doesn't exist
- OUTPUT file already exists or isn't writable

Future feature options:
```
    --audio  : include audio from Wikitionary
    --tts    : generate audio with google translate TTS
```

> **Interpretation notes:**
> - Using `clap` (already in Cargo.toml) with derive-style parsing.
> - "OUTPUT file already exists" is treated as a hard error (no silent overwrite) — matches CLAUDE.md's "trust internal code, validate at boundaries" guidance for user-facing I/O.

# Caching

Cache result of all GET requests in a hidden directory in the current directory: .ukranki/ in the form of the raw HTML files. These should be named according to the URL, with some appropriate substitutions of special characters, removed protocol specifier, etc.

> **Interpretation notes:**
> - Cache key derivation: strip `https://`/`http://` protocol, replace remaining `/`, `?`, `&`, `=` (and any other filesystem-unsafe chars) with a safe separator like `_`. Exact scheme to be finalized during implementation and documented as a design decision.
> - Cache is treated as a simple existence check: if the file exists, skip the request entirely (no TTL/expiry logic — matches "don't process the same word twice" and avoids re-hitting sites on reruns).

> **Investigation findings (2026-08-03, via `./slop/` samples for стіл, читати, добрий, вода):**
> - Kyiv Dictionary lookup (`/uk/?q=X&from_lang=uk&to_lang=en`) is server-rendered HTML, **not** AJAX — all three query params must be present as real separate params or the server returns only the empty search-form skeleton. Confirmed no client-side/JS-driven results.
> - Kyiv Dictionary conjugation page (`/uk/words/conjugation/?word=X&lang=uk`) is likewise server-rendered with both params required.

> **Investigation findings — root-word redirect & not-found detection (2026-08-03, tested with `столам` [dative plural of стіл] and a nonsense word):**
> - **Not-found case**: page contains no `results-panel` div at all; instead an explicit `<h4><strong>Нічого не знайдено.</strong></h4>` ("Nothing found") message appears. Reliable, unambiguous signal for step 2 (log & skip).
> - **Root-word redirect case**: querying an inflected form (e.g. `столам`, dative plural) returns a normal `results-panel` with results for the *canonical* root word (`стіл`, nominative singular) — but there is **no explicit "did you mean" banner or redirect notice anywhere in the page**. The search input (`<input name="q" value="столам">`) still echoes the literal query, unchanged.
> - Detection method: compare the queried word string against the text inside `<span style="font-size: 18px; font-weight: bold">...</span>` in the `results-panel` heading (this is the actual canonical word being defined). If they differ, this is the root-word case from step 3 — log a warning and switch to processing the returned canonical form for all subsequent steps (Wiktionary lookup, Anki note's `UkrWord` field, dedup key, etc.).
> - This also confirms the dedup/canonical-form design decision above: the `results-panel` heading text is the authoritative canonical form to key the `HashSet` dedup on, not the raw input word.

# Logic

IMPORTANT: Make sure not to process the same word twice.

IMPORTANT: There should be artificial throttling of requests, applied per distinct domain: a minimum of 5 seconds between requests to the same domain.

Use async operations to query all separate sites simultaneously (i.e. Kyiv Dictionary and Wikitionary requests run concurrently with each other; throttling is enforced independently per domain).

For each word in the wordlist:

1. Look it up on the Kyiv Dictionary
2. If it does not exist according to the dictionary, log it, and go to the next word
3. If it is not a root word, print a warning to the console, and switch to processing the root word
4. Scrape Wikitionary and Kyiv Dictionary for text data (Wikitionary has audio files also)
5. If google translate TTS has been implemented, 
5. Output Anki card

If during any web request an error occurs, log the Rootcause error.

NOTE: Kyiv Dictionary can suffer various errors or run slow. Give 10 seconds of completion time, and up to two retries if a Service Unavailable eror occurs. Log if all three fail.

NOTE: Wikitionary may have multiple audio files for pronounciation, if so log the word for further investigation to refine the scraping manually.

LOGGING: Log both to stdout and to a log file in .ukranki - logging of errors should be done by directly logging the Rootcause error. With proper composition (as biefly noted in CLAUDE.md) these error messages will be very clear.

ACCENTS: Accent characters are most often given in the form of combining characters. If a ukrainian word is given with directly accented letters, log and skip.

TIMING: At startup, once the word list size is known, log an estimated time to completion, based on a reasonable estimate of roundtrip time per web request combined with the per-domain throttling interval. At the end of the run, log the actual wall-clock time to completion alongside the number of words successfully processed.

Finally log the number of words successfully processed.

> **Interpretation notes:**
> **MAJOR PIVOT (user, 2026-08-04): Kyiv Dictionary is being shelved as a data source.** Reason: unreliable response times and suspected wartime power-outage-driven downtime (Kyiv Dictionary's server is suspected to be hosted in Kyiv, which experiences intermittent power outages due to the war). All Kyiv Dictionary scraping work already completed (`src/kyiv/`: lookup panel parsing, definition cleanup, conjugation-table cleanup/translation, glossary) is retained as working, tested code, but no longer part of the active data-fetching pipeline pending a decision on whether it's revived later.
>
> **New primary source: freedictionaryapi.com** — a JSON REST API wrapping Wiktionary data (same underlying source content, `source.url` in every response points back to the relevant `en.wiktionary.org` page). No API key, free, 1000 req/hour/IP rate limit (429 on excess, no documented rate-limit response headers found). Endpoint: `GET https://freedictionaryapi.com/api/v1/entries/{language}/{word}` (`language=uk` for Ukrainian), optional `?pretty=true`.
>
> Investigated response shapes (2026-08-04):
> - **Found, single sense per entry, multiple entries possible** (e.g. стіл → two entries, both `partOfSpeech: "noun"`, one sense "table (item of furniture)", the other historical "princely throne" sense) — each entry has its own `pronunciations`, `forms`, `senses` arrays.
> - **`forms` array** replaces Kyiv/raw-Wiktionary's HTML inflection tables entirely: flat list of `{word, tags}` objects, tags being grammatical labels (`"genitive"`, `"plural"`, `"nominative"`, `"singular"`, etc. for nouns; `"imperfective"`/`"perfective"`, tense/person/mood tags for verbs). No HTML to parse, no transcription-stripping needed, no empty-placeholder-cell handling needed.
> - **`senses[].tags`** carries gender/animacy for nouns (`"inanimate"`, `"masculine"`) and presumably transitivity for verbs (读 читати's definition sense showed `"(transitive) to read"` — worth confirming whether "transitive" is a tag or embedded in the definition prose during implementation).
> - **Not-found**: `entries: []`, still HTTP 200 — clean, unambiguous, no HTML message-string matching needed.
> - **Inflected-form query (citation-form problem, tested with `столам` = dative plural of стіл)**: returns its own entry, `partOfSpeech: "noun"`, with a sense `{"definition": "dative plural of стіл (stil)", "tags": ["dative", "form of", "plural"]}`. The `"form of"` tag reliably flags "this is not itself a lemma"; the base word must be parsed out of the `definition` string (no dedicated `lemma`/`baseWord`/`formOf` field exists) -- pattern observed: `"<grammatical description> of <base word> (<transliteration>)"`, so a regex like `of (\S+) \(` should extract it, but needs validation against more samples before relying on it.
> - Not yet checked: verb `forms` full tag vocabulary (aspect pairs, e.g. whether чита́ти's entry cross-references прочита́ти as its perfective counterpart via a form tag or only in prose), IPA field shape when multiple pronunciations exist (confirmed multiple `pronunciations[]` entries with `tags` like `["dialectal"]` -- same "log for follow-up" case as SPEC's original multi-audio note, but for pronunciation variants), whether `language=uk` actually filters cross-language homograph collisions or if `entries` can mix languages despite the path param, audio file references (a WebFetch summary claimed audio URLs are absent from the schema -- needs direct confirmation, not just a paraphrase, before ruling out `--audio` support via this API), and accent-input handling (does the endpoint require pre-decomposed NFD input like raw Wiktionary lookup, or does it normalize server-side).
>
> **Card schema will be extended** to accommodate this new source -- user is planning the exact field/tag changes; not yet specified. The Kyiv-specific fields (`KyivDefinition`, `KyivInflect`, `kyiv` tag) will need reconsidering once that plan lands, since Kyiv is no longer an active source but existing scraping code isn't being deleted.

> - "Not process the same word twice" covers both: (a) dedup within a single word-list file before starting, and (b) the on-disk HTML cache preventing re-fetching across runs.
> - Per-domain throttling: implemented as a rate limiter (e.g. semaphore + last-request timestamp per domain, or a small token-bucket) keyed by domain string, shared across all concurrent tasks hitting that domain. 5s minimum spacing between *requests*, not per word — so Kyiv Dictionary's two pages (lookup + conjugation) for the same word are still 5s apart.
> - Word list dedup and root-word substitution (step 3) both need to guard against re-processing: if word A redirects to root word B, and B is also independently in the list (or is the root of word C too), it should only be fully scraped once.
> - Retry policy (10s timeout, 2 retries on 503) applies specifically to Kyiv Dictionary per spec; Wikitionary requests are not specified to retry — treated as fail-fast-and-log on error, single attempt, since Wiktionary is generally stable and this isn't called out.
> - Timing estimate at startup: rough model = `word_count * (per-domain throttle interval + assumed roundtrip)`, accounting for the two domains running concurrently (so estimate is bounded by whichever domain/path is slower, not summed). Treated as a best-effort estimate, not a hard commitment — logged as informational only.
> - Accent skip check happens before any network request, purely on the input word string (Unicode NFC vs NFD detection — precomposed accented Cyrillic codepoints vs base letter + combining diacritic).

# Anki notes

The Anki cards should have the following fields:

- `UkrWord` : Ukrainian word

Note that this word should not be taken directly from the word list

- `IPA` : IPA pronounciation guide (scraped from wikitionary, if available)
- `Danish` : (leave blank for manual fill-in)
- `Notes` : (leave blank for manual fill-in)

Scraped Wikitionary and Kyiv Dictionary definitions:
A (possibly empty) field of simplified/processed HTML.

- `WikiDefinition`
- `WikiInflect`
- `KyivDefinition`
- `KyivInflect`

The Anki cards should have tags according to their part of speech:

- `noun`
- `verb`
- `adjective`
- ...

These tags should be translated to Danish if the `--danish` flag is given.

As well as a tag for whether they have Kyiv Dictionary/Wikitionary data:

- `kyiv`, `wiki`

Fields that will be supported when audio support is implemented:

- `WikiAudio` : Wikitionary audio file (if found and `--audio` is given)
- `GenAudio` : Audio file from google translate TTS.

> **Interpretation notes:**
> - "UkrWord should not be taken directly from the word list" means: use the canonical/root form and correct accenting as returned by Kyiv Dictionary/Wikitionary scraping, not the raw list entry — this is consistent with step 3's root-word substitution.
> - Part-of-speech tags are derived from Kyiv Dictionary (primary source of structured data); if only Wikitionary data is available, derived from Wikitionary's part-of-speech headings.
> - `WikiAudio`/`GenAudio` fields exist in the note schema from the start (per AUDIO SCAFFOLDING above) but stay empty until those features are implemented.


# Anki card format

For starters, an Anki card type should be made that supports the format:

Front:
```
{{UkrWord}}
```
Back:
```
{{UkrWord}}
<hr>
{{IPA}}
<hr>
{{KyivDefinition}}
```

More card types can be added as needed, manually within the program.

> **Interpretation notes:** N/A — single starter card model via `genanki-rs`, additional models added later as plain code changes, not configurable at runtime.

(Mostly Correct. It is very easy to create new card templates within the Anki program itself, and so only having a single very basic card template is necessary.)

# Notes

Wikitionary provides HTML pages with prose text. The Ukrainian section of a page is denoted only by a heading. The definitions of words are given only as subheadings followed by prose text. There is some semantic data derivable in the form of parts of definitions being enclosed in `<span>` and links to Wikitionary having the form listed above.

The Kyiv Dictionary provides more structured/concise text, and provides a separate page for conjugation/declination tables. However, those pages are in Ukrainian, and needs translating of certain keywords to be legible to an english speaker. If `--danish` is given on the command line, these words should be substituted for their danish equivalents.

GLOSSARIES: Two separate grammar-term glossaries are needed:
- Wikitionary grammar-term abbreviations (English/Latin, e.g. `inan`, `fem-form`) need expansion to full English words, and to Danish equivalents when `--danish` is given.
- Kyiv Dictionary grammar-term abbreviations are in Ukrainian and need a separate glossary, translating to full English words, and to Danish equivalents when `--danish` is given.

The Kyiv Dictionary glossary requires investigation of live pages first, to determine which abbreviations actually appear and whether the site already supplies any expanded forms. Danish translations for both glossaries will be supplied by the user; abbreviation identification/expansion to English is this project's responsibility.

> **Interpretation notes:**
> - Both glossaries are implemented as static lookup tables (e.g. a Rust `match`/`HashMap` literal or a small data file), not scraped/generated at runtime.
> - Kyiv Dictionary glossary content (which Ukrainian abbreviations exist, whether the site ever supplies expansions itself) is an open investigation task — sample pages need fetching via `wget` into `./slop/` before the glossary can be written. Tracked as a discrete TODO step.
> - English expansions for both glossaries are this project's responsibility to research/write; Danish translations of the *same* glossary entries will be supplied by the user afterward — so glossary data structures should key by a stable English-slug identifier that Danish strings attach to later, rather than embedding language choice into the lookup logic.

(Clarification, four glossaries are needed: one for Ukrainian abbreviations. One for English abbreviations. One for Ukrainian to English, and one for English to Danish. Usage of the abbreviation expansions may depend on which field of the Kyiv Dictionary and Wikitionary pages need expanding, certain HTML elements have the expansions already embedded.)

# HTML processing: Wikitionary

Etymologies should be discarded, as should "Letter" sections for one-letter words like «у». Important sections include definitional sections like 'Preposition', 'Noun' etc. These should be included in their entirety.

The pronounciation section contains IPA and sometimes an audio file.

Of interest is the extraction of inflection tables from Wikitionary. These HTML tables most often contain transcriptions of each of the words. These transcriptions should be deleted.

If `--danish` is given, replace the latin/english grammar terms in the tables and tags, with danish ones.

In general, remove all formatting information from the HTML. Links to ukrainian words should be replaced by bold text `<strong>`.

The infelction tables are captioned with a sequence of abbreviations such as `inan`, `fem-form` which should be expanded to full words, `inanimate`, `feminine-form`.

Each inflection table should in the `WikiInflect` field be placed under the same heading as it was found.

Futhermore, the declension tables may include empty rows, which should be deleted if possible.

> **Interpretation notes:**
> - "Include definitional sections in their entirety" is read as: keep the prose/list HTML structure of those sections, only strip disallowed formatting (styling attributes, etc.), not literally verbatim raw HTML.
> - Parsing via `scraper` (already in Cargo.toml), targeting the Ukrainian `<h2>`-delimited section of the page and iterating its subsections by heading.
> - "Transcriptions" in inflection tables = phonetic/romanized renderings of Ukrainian words shown alongside Cyrillic in table cells — these get deleted, keeping only the Cyrillic.

> **Investigation findings (2026-08-03, via стіл/добрий Wiktionary samples):**
> - `<h2 id="Ukrainian">` marks section start; definitional sections are `<h3>` (Etymology, Pronunciation, Noun, Adjective, ...); inflection tables sit under a nested `<h4 id="Declension">`/`<h4 id="Conjugation">`.
> - **Most Wiktionary grammar abbreviations are self-expanding**: inline gender/animacy markers use `<abbr title="masculine gender">m</abbr>`, `<abbr title="inanimate">inan</abbr>` — the English expansion is already in the `title` attribute, no glossary lookup needed for these. A hand-built glossary is only needed for the *inflection table caption* string (e.g. `inan hard masc-form accent-b і-о`), which is plain text with no `title` attributes.
> - IPA is in `<span class="IPA nowrap">[...]</span>` — straightforward to extract.
> - Audio is an `<audio>` element with `<source>` children inside a `<table class="audiotable">`; `data-mwtitle` attribute gives the filename.
> - Transcriptions to delete are `<span class="tr Latn">` elements appearing alongside each Cyrillic form in inflection table cells (e.g. `стіл` cell also contains a `stil` romanization span) — filter by this class, not by heuristics.
> - Homonym entries produce **repeated headings** (e.g. стіл has two separate `<h3 id="Noun">`/`<h3 id="Noun_2">` sections, MediaWiki disambiguates with `_2` suffixes) — parser must not assume heading text is unique per page. Per the design decision above, repeated sections are concatenated into one continuous field, not treated as separate notes or arbitrarily reduced to just the first match.

# HTML processing: Kyiv Dictionary

Abbleviations of grammatical terms should be expanded, then translated to English (or Danish with `--danish`.)

The definition text includes various markers of the possible translations such as whether English verbs are transitive or intransitive -- these can be discarded as the intended reader is assumed to be fully proficient in English.

The inflection tables may contain empty sections or empty rows, which should be deleted if possible.

> **Interpretation notes:**
> - This is the section most dependent on the pending live-page investigation noted above (glossary content, exact abbreviation markup, transitive/intransitive marker format) — implementation details will be refined once sample pages are pulled into `./slop/`.

> **Investigation findings — "line noise" in lookup/definition content across word classes (2026-08-03, via стіл/добрий/вода/починатися samples):**
> - Confirmed the SPEC's "possible translations" markers are broader than just transitive/intransitive. Two distinct rendering patterns found, both using `<span title="...">` for the Ukrainian-language full name with an abbreviated visible label:
>   1. **Transitivity** (verb-specific): `<span style="color:violet"><i><span title="transitive">tr.</span></i></span>` / `title="intransitive"` → `intr.`, appearing inline before individual translation words within a verb's translation list. Confirmed absent from noun/adjective samples (стіл, добрий core list) — genuinely verb-only.
>   2. **Register/domain/dialect labels** (all word classes — found in noun, adjective, and verb samples): appear in two sub-forms —
>      - Green `<span title="..." style="color:green">` short-form abbreviations as translation-item group headers (e.g. `title="Розмовна мова"` → `розм.` = "colloquial", `title="Технiка"` → `тех.` = "technical/engineering"), and
>      - Italic `<span class="text-muted">` bracketed tags inside a `<div class="translation-specification-after">` attached after individual translation words (e.g. `decent (colloq.)`, `Adam's ale [Br., dated, jocular]`).
>   - Full label taxonomy observed across samples (non-exhaustive, more likely exist): register (Розмовна мова/colloquial, Застарілі слова/dated, Книжне/literary), regional/dialect (Британська англійська/British, Американська англійська/American, Австралійські діалектизми/Australian, Новозеландські/New Zealand, Південно-Африканські/South African, Індійські/Indian, Регіоналізми Північних США/Northern US), subject domain (Технiка/technical, Медицина/medicine, Хімія/chemistry, Ботаніка/botany, Географія/geography, Геологія/geology, Зоологія/zoology, Історія/history, Релігія/religion, Архітектура/architecture, Кулінарія/culinary, Авіація/aviation, Морська тематика/nautical, Нафтогазова галузь/oil&gas, Веслування/rowing), usage note (Фразеологізми/idiom, Прислів'я та приказки/proverbs, Несхвальне/disapproving, Жартівливе/jocular, Загальна лексика/general vocabulary).
>   - Cleanup rule (revised from original "discard transitive/intransitive" reading): discard **all** such register/domain/transitivity marker spans from `KyivDefinition` content — none of them are meant for an English-proficient reader, matching the spec's broader "these can be discarded as the intended reader is assumed to be fully proficient in English" rationale. Given the size of the taxonomy, detect these structurally (by their consistent wrapper markup: violet transitivity spans, green title-bearing spans, and `translation-specification-after` blocks) rather than by building an exhaustive label allowlist — the `title` attribute is only needed if these labels are ever surfaced instead of discarded.
> - **New structural finding**: a single lookup page can contain **multiple `results-panel` blocks**, not just one. Two distinct causes observed:
>   - Multiple parts-of-speech for the same headword spelling (добрий → до́брий *adjective* panel, до́бре *adverb* panel — verified via parser+test against the fixture: exactly 2 panels, not 3 as first eyeballed; a related interjection sense turned out to be a second `<li>` inside до́бре's panel, not a separate panel).
>   - Multiple distinct grammatical forms/lemmas related to the query (вода → вода́ *singular*, во́ди *"waters", plural-only sense*, водо́ю *adverbial instrumental usage*, each its own panel with its own heading and canonical word).
>   - Parsing must iterate **all** `results-panel` blocks on the page, not assume exactly one; the root-word redirect detection (compare queried word to canonical heading) should consider whether the queried word matches *any* panel's heading, not just the first.
>
> **Design decision (user, 2026-08-03): multiple `results-panel` blocks are stitched together into one continuous `KyivDefinition` field, the same way multiple Wiktionary homonym sections (e.g. стіл's two `Noun`/`Noun_2` sections) are concatenated into one continuous `WikiDefinition`/`WikiInflect` field. One Anki note per queried/canonical word, not one per panel/section — all panels' or sections' content is appended together in page order.
>
> **OPEN DESIGN QUESTION — canonical/citation form selection (raised 2026-08-04, not yet fully resolved):**
> When results-panels have genuinely different headings (not just accent variants of one spelling), which single word becomes `UkrWord`/the dedup key, given all panels are stitched into one `KyivDefinition`?
>
> Concrete case: querying `вода` returns three panels — `вода́` (nominative singular), `во́ди` (a plural-only "waters" sense treated as its own headword), `водо́ю` (instrumental case used adverbially, "by water"). None is a re-spelling of the others; they're genuinely different grammatical forms/lemmas that the site groups under one search result page. Ukrainian's richer case system means an inflected noun form (e.g. instrumental or locative case) can correspond to what English would express as a whole adverb or adjective — so "different panel headings for one query" isn't a redirect/typo situation, it's the site surfacing multiple legitimately-related lexical items.
>
> User's direction (2026-08-04): confirmed via live site testing that querying a word with an exact dictionary match returns that match as the first panel. For the general canonical-form question, the goal is to determine the linguistic **citation form** per part of speech, not just "take the first panel":
> - Nouns → nominative singular (but: some nouns are plural-only — e.g. во́ди above — where nominative plural must be the citation form instead; no singular exists to fall back to).
> - Verbs → imperfective aspect, presumably infinitive (needs confirmation: імперфективний вид + what mood/form exactly — infinitive is the presumed default but not yet confirmed against a verb sample with both aspects).
> - Adjectives → positive degree (as opposed to comparative/superlative).
> - Adverbs → "the adjectival form" is mentioned by the user as the reference point, but some adverbs have no corresponding adjective (need a fallback for that case — presumably the adverb's own form stands as its own citation form when no adjective exists).
> - Likely more parts of speech to define rules for as they're encountered (numerals, pronouns, prepositions, etc. — not yet investigated for this question).
>
> **Further investigation (user, 2026-08-04):** looking up водо́ю directly on the live site returns a notice identifying it as an adjectival/adverbial form derived from a noun (i.e. the site itself sometimes labels a form's relationship back to its base word). This is a plausible lead for resolving the citation-form question programmatically -- worth checking whether the inflection/conjugation table (or another part of the lookup response) reliably exposes this "derived from X" relationship for such forms, rather than needing to hand-encode per-part-of-speech citation-form rules. **Moot for now**: Kyiv Dictionary scraping is shelved (see below), so this is parked as a note for if/when Kyiv Dictionary integration is revisited, not an active blocker.
>
> **STATUS UPDATE (user, 2026-08-04): Kyiv Dictionary scraping is shelved, not just this specific question.** See new "Kyiv Dictionary reliability" note under Logic below -- the site's slowness/outages (suspected Kyiv-based hosting affected by wartime power outages) make it unsuitable as a primary source. This entire citation-form investigation is paused, not resolved.
>
> **UPDATE 2026-08-04, freedictionaryapi.com investigation**: the citation-form problem looks substantially easier against the new API — see NOTES/TODO.md Step 9 for full findings (a `"canonical"` tag exists in `forms` for some parts of speech, verb aspect pairs are named structurally, and a new accent-stripping/homograph-collision edge case was found). Full detail kept in TODO.md rather than duplicated here to avoid drift between the two files.
>
> **Status: not yet resolved to an implementable rule.** Needs further design work before Step 3 can implement canonical-word selection: (a) confirm the imperfective/infinitive rule against a verb sample with visible aspect pairs, (b) decide the exact fallback order when a word's usual citation form doesn't exist (plural-only nouns, adverb-less adjectives or adjective-less adverbs, defective verbs, etc.), (c) decide how this interacts with the "first panel = exact match" behavior noted above — i.e. is the citation-form rule only needed when the *queried* word doesn't exactly match any panel, or should it always override to the linguistically canonical form even when the query happens to already be in some other form. Revisit before implementing `kyiv::lookup::parse_lookup`'s canonical-word logic.

> **FUTURE FEATURE (user, 2026-08-04, not yet scheduled into a numbered step) — unified alternate-form entries:**
> Observation: some words have true alternate forms rather than inflections — e.g. Ukrainian prepositions «у» and «в» are listed by Wiktionary as alternate forms of one another, and Kyiv Dictionary gives them identical prose definitions. Currently each would become its own separate Anki note despite being "the same word" for a learner's purposes.
> Proposed design: extend the word-list file format so a single line can name multiple alternate forms, e.g. `у / в` (slash-separated, order as written). The tool would look up each form independently (same as today), then compose **one** Anki note from all of them: `UkrWord` becomes the `/`-separated list of canonized forms in the order they appeared in the line, and `KyivDefinition`/`KyivInflect`/`WikiDefinition`/`WikiInflect` are concatenations of each form's respective content — reusing the same stitching mechanism already needed for multiple `results-panel` blocks / repeated Wiktionary homonym sections (see the design decision above), just triggered by an explicit user grouping in the word list rather than by the site's page structure.
> Not yet assigned to a TODO step or fully speced (e.g.: does dedup treat each individual form as already-processed so it can't also appear + get scraped again as a separate list entry? what happens if one form in the group is not-found while another is? does throttling/caching treat each form as an independent request, i.e. no special-casing needed there). Revisit once Step 3/4's core single-word scraping and the citation-form question above are settled — this is a word-list-format (Step 2) and orchestration (Step 7) concern layered on top of already-planned concatenation logic, not urgent for the current implementation pass.


> **Investigation findings (2026-08-03, via стіл/читати declension+conjugation samples):**
> - Declension tables (nouns/adjectives): single `<table class="table table-striped table-bordered">`, rows are grammatical cases (`Називний, Родовий, Давальний, Знахідний, Орудний, Місцевий, Кличний` = Nominative, Genitive, Dative, Accusative, Instrumental, Locative, Vocative), columns are `Однина`/`Множина` (Singular/Plural). Row headers are plain Ukrainian text, no abbreviations — this is the seed of the Kyiv Dictionary Ukrainian grammar-term glossary.
> - Verb conjugation tables are a single large table (`class="verb-table"`) with `<th class="verb-mode">`/`<th class="verb-tense">` section-header rows spanning all columns (mood: ДІЙСНИЙ СПОСІБ/УМОВНИЙ СПОСІБ/НАКАЗОВИЙ СПОСІБ = Indicative/Conditional/Imperative; tense: ТЕПЕРІШНІЙ/МИНУЛИЙ/ДАВНОМИНУЛИЙ/МАЙБУТНІЙ ЧАС = Present/Past/Pluperfect/Future). Also covers non-finite forms (Дієприслівник = adverbial participle/gerund, Дієприкметник = participle, Безособова форма = impersonal form).
> - **"Empty" cells are sometimes literal placeholder text `--------`**, not blank/whitespace (seen for a verb form that doesn't exist for a given verb, e.g. active participle for чита́ти) — the "delete empty rows" cleanup logic must detect this placeholder string, not just check for blank content.
> - Word-type heading gives part-of-speech + extra grammar info directly, e.g. `стіл (ч.) (іменник)` = noun, masculine; `чита́ти (дієслово, недоконаний вид)` = verb, imperfective aspect. Aspect (доконаний/недоконаний = perfective/imperfective) is verb-specific grammar info to fold into the glossary.
> - Part-of-speech tags for Anki (per Anki-notes section) can be derived directly from this heading line rather than needing separate detection logic.


# HTML processing: Generalities

If needed, the `wget` bash command is available to download HTML pages into the ./slop/ directory for inspection.

> **Interpretation notes:** `./slop/` is scratch/inspection-only, not shipped or read by the program at runtime — purely a development aid for building the scrapers and glossaries.