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

## 3. Kyiv Dictionary scraping

- [ ] Lookup page fetch + parse: word existence check (absence of any `results-panel` + presence of "Нічого не знайдено" message = not found). Page can contain **multiple `results-panel` blocks** (multiple parts-of-speech for one spelling, e.g. добрий; or multiple related lemmas/forms, e.g. вода → вода́/во́ди/водо́ю) — iterate all of them, don't assume one. **Design decision (user, 2026-08-03): stitch all `results-panel` blocks together into one continuous `KyivDefinition` field, in page order — one Anki note per word, not one per panel.** Same rule applies to Wiktionary's repeated homonym sections (see Step 4).
  - **BLOCKED — canonical-word/citation-form selection not yet resolved (raised 2026-08-04, see NOTES/SPEC.md "OPEN DESIGN QUESTION" under the Logic section for full detail).** Confirmed: querying a word with an exact dictionary match returns that match as the first panel. But the general rule needs to be the linguistic *citation form* per part of speech (noun → nominative singular, except plural-only nouns → nominative plural; verb → imperfective infinitive, unconfirmed; adjective → positive degree; adverb → adjectival form, except where no adjective exists), not just "first panel" or "does queried word match a heading". Needs: (a) a verb sample with visible aspect pairs to confirm the infinitive/imperfective rule, (b) an explicit fallback-order decision for defective forms (plural-only nouns, adjective-less adverbs, etc.), (c) a decision on how this interacts with the exact-match-returns-first-panel behavior. **Do not implement canonical-word selection until this is resolved with the user** — everything else in lookup parsing (not-found detection, panel iteration/stitching, definition line-noise cleanup) can proceed independently.
- [ ] Conjugation/declension page fetch + parse.
- [x] Definition HTML cleanup — DONE 2026-08-04, `src/kyiv/cleanup/` (`mod.rs` + `test.rs`), wired into `kyiv::lookup::parse_panels`:
  - Strips verb-only transitivity markers via `span[style="color: violet"]`.
  - Strips register/domain/dialect labels via `.translation-specification-after` (confirmed these only appear inside `results-panel-list` attached to individual translation words -- the separate green group-header abbreviations turned out to live in an entirely different page section, `#phrases-container`/"Словосполучення", which `results-panel-list`-scoped extraction never touches in the first place, so no selector was needed for those).
  - Strips info-icon tooltip cruft (`.word-info-icon-container` + `.word-info-container`).
  - Implementation uses `scraper::HtmlTreeSink` (`remove_from_parent`) to mutate the parsed tree and re-serialize, rather than reconstructing HTML from scratch.
  - 8 tests total (5 lookup + 3 cleanup) passing against `./slop/` fixtures, including one end-to-end assertion that cleanup is actually wired into `parse_lookup`'s output, not just covered in isolation.
- [x] Grammar term glossary (Ukrainian case/mood/tense/aspect names → English, keyed for later Danish attachment) — plain-text terms, not abbreviations (see Investigation findings). Seeded in `src/kyiv/glossary.rs` from samples: Називний/Родовий/Давальний/Знахідний/Орудний/Місцевий/Кличний (cases), Однина/Множина (number), ДІЙСНИЙ/УМОВНИЙ/НАКАЗОВИЙ СПОСІБ (mood), ТЕПЕРІШНІЙ/МИНУЛИЙ/ДАВНОМИНУЛИЙ/МАЙБУТНІЙ ЧАС (tense), доконаний/недоконаний вид (aspect), ч./жін. р./сер. р. (gender). May need more terms as more word samples are encountered.
- [x] Inflection table cleanup — DONE 2026-08-04, `src/kyiv/conjugation/` (`mod.rs` + `test.rs`):
  - Translates `<th>` cells whose full trimmed text exactly matches a known glossary term (case names, mood/tense headers) via a targeted string-replace pass over the serialized HTML — chosen because `scraper` has no clean in-place text-node mutation API; relies on these terms being distinctive enough to never collide with actual Ukrainian word-form data (verified against fixtures).
  - Drops `<tr>` rows whose only `<td>` cells are the literal `--------` placeholder (`kyiv::glossary::EMPTY_CELL_PLACEHOLDER`). Confirmed via test: the section `<th>` header directly above a dropped empty row is *not* cascade-deleted, matching the earlier design intent (not explicitly decided by the user, but no user complaint yet -- flag for review if this should instead remove now-empty section headers too).
  - Same `HtmlTreeSink`/`remove_from_parent` mutation pattern as `kyiv::cleanup`.
  - 3 tests passing (noun table header translation, verb table mood/tense translation, empty-row dropping) — full suite now 11 tests passing.
- [ ] Part-of-speech + gender/aspect extraction from the word-type heading line (e.g. `стіл (ч.) (іменник)`, `чита́ти (дієслово, недоконаний вид)`) — drives Anki tags. With multiple `results-panel` blocks per page (see above), each panel has its own part-of-speech marker (`ім. ч.`, `прикм.`, `присл.`, `виг.`, etc.) — need a policy for which panel(s) contribute to a single Anki note when a page has several.

## 4. Wiktionary scraping

- [ ] Page fetch + parse: locate `<h2 id="Ukrainian">` section; iterate `<h3>` subsections until next `<h2>` or end of page. Handle repeated headings for homonyms (`Noun`, `Noun_2`, ...) — don't assume uniqueness. **Design decision (user, 2026-08-03): concatenate all matching sections' content together in page order into one continuous `WikiDefinition`/`WikiInflect` field, same as Kyiv Dictionary's multiple `results-panel` blocks (Step 3) — one note per word, not one per section.**
- [ ] Section filtering: discard etymology, "Letter" sections; keep definitional sections (Noun, Verb, Preposition, etc.) in full.
- [ ] IPA extraction: `<span class="IPA nowrap">[...]</span>` under Pronunciation.
- [ ] Inline abbreviation handling: prefer reading `<abbr title="...">` directly for gender/animacy/etc. markers — no glossary lookup needed for these (title attribute already has the English expansion).
- [ ] Inflection table extraction: strip `<span class="tr Latn">` transcription spans, expand caption abbreviation strings (e.g. `inan hard masc-form accent-b і-о`) via the caption-specific glossary below, dedupe/delete empty rows, group under originating `<h4>` heading for `WikiInflect`. When a page has multiple inflection tables (e.g. from homonym sections), concatenate them all into `WikiInflect` in page order, each under its own heading — same stitching rule as above, not one table picked or one note per table.
- [ ] Cross-link handling: replace Ukrainian-word links with `<strong>`.
- [ ] Caption abbreviation glossary (Latin/English abbrev used only in inflection-table captions, e.g. `inan`, `hard`, `masc-form`, `accent-b` → full words, keyed for later Danish attachment). Note: most other Wiktionary abbreviations don't need this glossary — see inline `<abbr title>` handling above.
- [ ] Multiple-audio-file detection: log word for manual follow-up (no audio download yet, per scaffolding decision). Audio markup: `<audio>` inside `<table class="audiotable">`, filename in `data-mwtitle`.

## 5. Glossary data (English first, Danish slots ready)

- [ ] Wiktionary abbreviation glossary — static table, English expansions filled in by this project.
- [ ] Kyiv Dictionary abbreviation glossary — static table, English expansions filled in by this project (post-investigation).
- [ ] Danish translation slots left open for user-supplied values; `--danish` flag selects Danish column when populated.
- [ ] Part-of-speech tag translation table (noun/verb/adjective/... → Danish).

## 6. Anki output

- [ ] `cargo add genanki-rs` confirm version pinned in Cargo.toml already fits; wire up note model per SPEC's "Anki card format" (front/back template). One template is intentionally sufficient for v1 — users can add more templates in the Anki app itself; no need to design for multiple templates up front.
- [ ] Note model: fields `UkrWord, IPA, Danish, Notes, WikiDefinition, WikiInflect, KyivDefinition, KyivInflect` (+ `WikiAudio`, `GenAudio` present but empty).
- [ ] Tag assignment: part-of-speech (Danish-translated if `--danish`), `kyiv`/`wiki` source tags.
- [ ] Deck/package assembly and write to OUTPUT path.

## 7. Orchestration / main loop

- [ ] Per-word pipeline tying together: accent check → dedup check → Kyiv lookup → root-word handling → concurrent Kyiv+Wiktionary scrape → HTML cleanup → Anki note construction.
- [ ] Error handling: any failed step logs Rootcause error and continues to next word (never aborts whole run on one word's failure, per spec's per-word error logging).
- [ ] Final summary log: word count processed successfully, wall-clock time.

## 8. Testing

- [ ] Unit tests for: cache key derivation, accent detection, throttle timing, glossary lookups, HTML cleanup transforms — kept in separate test files per CLAUDE.md convention.
- [ ] Fixture HTML captured from `./slop/` samples used as golden-file inputs for parser tests (no live network calls in tests).

## Explicitly out of scope for now

- Actual audio fetching (`--audio`) and TTS generation (`--tts`) — stubs only.
- Additional Anki card types beyond the one starter model.

## Future feature (not yet scheduled) — unified alternate-form word-list entries

User request 2026-08-04, full detail in NOTES/SPEC.md under "Logic" heading. Summary: allow word-list lines like `у / в` to look up each alternate form independently but compose a single Anki note — `UkrWord` = `/`-separated canonized forms in written order, definition/inflection fields = concatenation of each form's content, reusing the same stitching mechanism as the multiple-results-panel/homonym-section design decision above. Needs its own design pass on word-list parsing (Step 2) and dedup/orchestration (Step 7) interactions before scheduling — not started.
