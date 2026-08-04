# Plan: switch primary data source to freedictionaryapi.com

Status: DRAFT — for review. See NOTES/SPEC.md "Logic" section for the full
investigation writeup and open questions this plan depends on.

## Why

Kyiv Dictionary is being shelved (not deleted) as a data source: unreliable
response times and suspected wartime power-outage-driven downtime. The
existing `src/kyiv/` scraping code (lookup panel parsing, definition
cleanup, conjugation-table cleanup/translation, glossary) is retained,
tested, and working — it's just not wired into the active pipeline. This
plan does not touch `src/kyiv/`.

## What freedictionaryapi.com gives us

`GET https://freedictionaryapi.com/api/v1/entries/uk/{word}` returns JSON
wrapping the same underlying Wiktionary content we were already targeting,
but pre-structured — no HTML parsing needed at all. Key wins over raw
Wiktionary scraping:

- **Inflection data is a flat `forms: [{word, tags}]` array**, not an HTML
  table. No transcription-stripping, no empty-cell placeholder handling, no
  caption-abbreviation glossary needed — `tags` are already English words
  (`"genitive"`, `"plural"`, `"imperfective"`, ...).
- **Not-found is unambiguous**: `entries: []`, still HTTP 200.
- **The citation-form problem gets much easier**: querying an inflected
  form returns its own entry with a sense carrying a `"form of"` tag and a
  `definition` string like `"dative plural of стіл (stil)"` — the base word
  is extractable (regex, `of (\S+) \(`) rather than needing hand-coded
  per-part-of-speech citation-form rules. Still needs a bit of string
  parsing since there's no dedicated `lemma`/`baseWord` field.
- **Gender/animacy/register tags are structured** (`senses[].tags`,
  `entries[].partOfSpeech`) instead of needing `<abbr title>` scraping or a
  hand-built glossary.

## Open items to resolve before/during implementation

These are called out in NOTES/SPEC.md and need either a quick investigation
pass or a user decision:

1. Verb aspect-pair cross-referencing (does чита́ти's response name
   прочита́ти anywhere structured, or only in prose?).

VERDICT: Perform further investigation using `wget`. See allowed bash patterns and testing section below.

2. Whether `language=uk` actually filters out cross-language homograph
   entries, or `entries` can still mix languages.

VERDICT: Safe assumption.

3. Audio: does the schema carry audio file references at all? (initial
   check said no, but wasn't independently confirmed against raw JSON).

VERDICT: Audio is a future feature which we will disregard for now for an MVP.

4. Whether accented input needs NFD pre-decomposition like raw Wiktionary,
   or the API normalizes server-side — determines whether
   `accents::has_precomposed_accent`/`strip_accents` still gate this path.

VERDICT:
- Just NDF decompose everything.
- Testing reveals stripping accents is needed for the API. But the JSON provides a 'canonical' form that will serve as the ukrainian word in the Anki card.

5. **Card schema changes** — user is planning field/tag extensions to
   accommodate the new source; this plan's Anki-output section is a
   placeholder pending that design.

VERDICT: See below.

## Proposed implementation shape

### 1. New module: `src/freedict/`

Mirrors the existing `src/kyiv/`, `src/wiktionary/` module shape
(`mod.rs` + submodules, `#[path = "test.rs"] mod test` per submodule that
needs fixture tests, per the established convention).

- `src/freedict/mod.rs` — module wiring, re-exports.
- `src/freedict/client.rs` — the HTTP call: `fetch(word) -> Result<Response>`
  wired through the existing `http::fetch_cached`/throttle infrastructure
  (same per-domain throttle mechanism, just a new domain,
  `freedictionaryapi.com`; likely wants the plain `fetch_cached`, not the
  retry-on-503 variant, since nothing in the investigation suggests this API
  needs Kyiv-style retry handling — revisit if it turns out flaky).
- `src/freedict/schema.rs` — `#[derive(Deserialize)]` structs mirroring the
  JSON shape (`Entry`, `Sense`, `Form`, `Pronunciation`, `Language`,
  `Source`), using `serde` + `serde_json` (need `cargo add serde --features
  derive` and `cargo add serde_json`; `reqwest`'s existing `json` feature
  already pulls in `serde`/`serde_json` transitively for `.json::<T>()`
  response parsing, so this may already be available — confirm during
  implementation rather than assuming).
- `src/freedict/lookup.rs` — the equivalent of `kyiv::lookup`: calls the
  client, interprets `entries: []` as not-found, detects `"form of"` tagged
  senses and extracts the base word for citation-form resolution, applies
  the same multi-entry "stitch together" design decision already used for
  Kyiv's multi-panel and raw-Wiktionary's multi-homonym-section cases (see
  NOTES/SPEC.md "Logic" — this precedent carries over directly: one Anki
  note per canonical word, all matching entries' senses/forms concatenated
  in response order).

VERDICT: APPROVED

### 2. Caching

The existing `cache::cache_key`/`read_cached`/`write_cached` are
URL-string-generic already — this new source's JSON responses cache the
same way HTML responses do, just under a `freedictionaryapi.com_...`
filename. No cache-layer changes needed, just a new URL-building function
(`freedict::client::lookup_url(word) -> String`) following the same
per-source "compose the URL internally" pattern as `kyiv::lookup_url`/
`wiktionary::page_url`.

VERDICT: APPROVED

### 3. Throttling

New domain constant (`freedict::client::DOMAIN = "freedictionaryapi.com"`),
registered with the existing shared `Throttle` the same way
`kyiv::lookup::DOMAIN`/`wiktionary::page::DOMAIN` are — no changes to
`throttle.rs` itself. Given the documented 1000 req/hour rate limit
(~1 req/3.6s sustained), worth checking whether the existing blanket 5s
per-domain throttle is still the right interval for this specific source,
or whether it needs its own configurable interval — flagging as a decision
point, not assuming the existing constant applies unchanged.

VERDICT:

### 4. Relationship to raw Wiktionary scraping (`src/wiktionary/`)

Open question, not yet decided: does `src/freedict/` **replace**
`src/wiktionary/` entirely (since freedictionaryapi.com sources the same
content, pre-parsed), or do both stay active for different purposes (e.g.
freedictionaryapi.com for structured data — forms/senses/tags — while raw
Wiktionary scraping is kept for audio file discovery, if freedict's schema
turns out not to carry audio references per open item 3 above)? This
affects whether `src/wiktionary/` becomes dead code, stays as an
`--audio`-only fallback, or is removed. Needs a decision once open item 3
is resolved.

VERDICT: Minor investigation

**Required points of investigation to determine whether scraping Wiktionary is still necessary:**

- Can inflection tables be derived from this data? читати and вода seems to have enough `"forms"` entries to allow constructing an inflection tables. Probably a few more sample words (2 per part of speech will do) can reveal this. Initial finding: seems like this is the case.

- Can translation lists be derived from this data? Using the `&translations=true` query flag, the `"senses"` field is populated. For вода it is very limited, only listing "water" -- makes sense for a basic noun, but it does omit the richer translations available through the Kyiv Dictionary. For an MVP the flash card user can be relied upon to understand the locative/instrumental senses having adjectival meanings. Other words like basic prepositions have very rich translation lists. Initial verdict: seems like this is the case.

### 5. Anki schema / orchestration

Placeholder — depends entirely on the user's planned schema/tag extension.
Not scoped further here. Once that lands, this plan's "Anki output" and
"Orchestration" sections should be filled in the same level of detail as
NOTES/TODO.md's existing Steps 6–7.

VERDICT: These key features of cards are needed:

- Canonical form of the word. Format: plain text.

- IPA pronunciation guide. Format: plain text.

- List alternative forms. (e.g. «у» has several. These all have rules that seem not to be explicit in the way the forms are tagged, but for an MVP this is acceptable.) Format: plain text.

- List key features, such as grammatical gender, transitivity, etc. Format: plain text.

- List translations. This is more involved but not much. Format: simple HTML will suffice (`<ol>` etc.), some highlighting desirable.

- Reconstruct inflection tables. They are given in a backwards format, tagged with case, number, tense, degree, etc. We'll need a canonical ordering for the rows and columns of the tables (scrape Wiktionary for examples, use that.) Format: HTML tables.

- List word classes (stem types, etc.) Format: plain text.

- Tag _extensively_ to allow the user to use Anki's tag system to
construct subdecks.

### 6. Testing approach

Same convention as the rest of the project: fixture-based tests using
captured JSON responses (analogous to the `./slop/` HTML fixtures), not
live network calls in `cargo test`. Need to establish where these JSON
fixtures live — proposing a `./slop-json/` sibling directory (or a
subdirectory of `./slop/`) to keep them separate from the HTML fixtures,
fetched via the same `wget`-into-`./slop/`-style workflow used for the
initial Kyiv/Wiktionary investigation, once the fishing.bash.txt allowlist
is extended to cover `freedictionaryapi.com` (currently only WebFetch is
allowlisted for that domain, not `wget`/Bash).

VERDICT: Use the `./json/` directory.

- Since the HTML files are now obsolete, these can be deleted and replaced with
  JSON files.

- The JSON is under a CC license, while the Kyiv Dictionary is
  presumably not, and so fixed test data can be checked in with git. 

## Explicitly not addressed by this plan

- The card schema/tag extension design itself (user is planning this).
- Whether/when `src/kyiv/` gets fully removed vs. kept dormant.
- Resolution of the 6 open items above — this plan assumes they'll be
  answered during implementation, not before.

VERDICT:

- Card schema has been addressed above. (Excepting bikeshed-level details.)

- `src/kyiv/` can be left dormant and fully disconnected from the project and used only as reference for past design decisions. Once these core features are implemented, we'll delete it.

- If the API endpoint has everything needed, (seems to be the case,) we'll drop all web scraping capability to simplify the project.