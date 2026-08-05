# Field testing notes

Context for the ~200-word field test run (2026-08-05) and what to look at
when reviewing results in Anki.

## Known gaps likely to surface at this scale

1. **Citation-form resolution only checks the first entry.**
   `freedict::lookup::canonical_word_for` (via `interpret`) only inspects
   `response.entries[0]`'s `"canonical"`/`"form of"` data. If the first
   entry returned by the API is a minor/rare sense rather than the "main"
   headword sense, `UkrWord` could end up wrong or just fall back to the
   raw queried spelling. Also: the logic has only been validated against
   noun/verb/adjective samples -- adverbs, prepositions, conjunctions,
   numerals, and pronouns are untested for this specific behavior.

2. **Accent-stripping homograph collisions are real and will recur.**
   Confirmed during investigation (NOTES/TODO.md Step 9, `./json/vody.json`)
   that stripping accents before querying can merge genuinely distinct
   accented headwords into one ambiguous query, sometimes pulling in an
   unrelated word's forms/senses. Watch for canonical words or translations
   that look unrelated to the word list entry that produced them.

3. **`Inflection` is empty by design for non-noun/verb/adjective words.**
   `inflection::tables_for` only builds tables for those three parts of
   speech (user decision, 2026-08-05: other parts of speech rely on the
   `Translations` field's prose instead, since the separate tables exist
   specifically for a future inflection-drill card template). An empty
   `Inflection` field on a preposition/adverb/interjection/etc. card is
   expected, not a bug.

4. **No retry on freedictionaryapi.com requests.** `freedict::client::fetch`
   uses `http::fetch_cached` (single attempt), not the retry-on-503 variant
   used for the now-shelved Kyiv Dictionary. A transient network blip on
   any single word fails just that word and logs it -- no automatic retry.
   Check `.ukranki/log.txt` for `FAIL:` entries; a rerun of the same word
   list will serve everything else from cache and only actually retry
   words that don't have a cached response yet.

5. **Throttle timing**: ~200 previously-uncached words at the 5s
   per-domain throttle is roughly 16-17 minutes minimum wall-clock time.
   The startup "estimated time to completion" log line should give an
   early read on this. Cache hits skip the throttle entirely (confirmed
   2026-08-05) -- a rerun against a partially-cached word list will be much
   faster than the first pass.

## What to bring back for review

- `.ukranki/log.txt` in full -- all WARN/FAIL lines in one place is more
  useful than a summary, since the specific words involved matter.
- Examples of cards that look **wrong**, not just incomplete. Empty fields
  in expected places (see point 3 above) aren't interesting; nonsensical
  or clearly-mismatched content (wrong canonical word, unrelated
  translations, garbled inflection table) is what's worth digging into
  first.
- If a specific word's result looks off, the word itself (and ideally
  whether it's precomposed-accented, since that changes which code path
  it went through) is enough for me to reproduce by re-fetching that one
  word's `./json/` response and tracing it through the pipeline.
