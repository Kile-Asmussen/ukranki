
# Usage

This project is an executable called from the command line.

# Purpose

As scrape word information from Kyiv dictionary:
    https://www.kyivdictionary.com/uk/?q=[word]&from_lang=uk&to_lang=en
    https://www.kyivdictionary.com/uk/words/conjugation/?word=[word]&lang=uk

Scrape word informaiton from Wikitionary:
    https://en.wiktionary.org/wiki/[word]#Ukrainian

NOTE: wikitionary does not support accents.

Optionally including sound files from Wikitionary and/or generating sound files using Google Translate TTS API, details to be determined.

AUDIO SCAFFOLDING: `--audio`/`--tts` flags, and the `WikiAudio`/`GenAudio` fields, should be scaffolded (present in the CLI/Anki note structure) but implemented as explicit "not yet implemented" stubs for now.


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

# Caching

Cache result of all GET requests in a hidden directory in the current directory: .ukranki/ in the form of the raw HTML files. These should be named according to the URL, with some appropriate substitutions of special characters, removed protocol specifier, etc.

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

# Notes

Wikitionary provides HTML pages with prose text. The Ukrainian section of a page is denoted only by a heading. The definitions of words are given only as subheadings followed by prose text. There is some semantic data derivable in the form of parts of definitions being enclosed in `<span>` and links to Wikitionary having the form listed above.

The Kyiv Dictionary provides more structured/concise text, and provides a separate page for conjugation/declination tables. However, those pages are in Ukrainian, and needs translating of certain keywords to be legible to an english speaker. If `--danish` is given on the command line, these words should be substituted for their danish equivalents.

GLOSSARIES: Two separate grammar-term glossaries are needed:
- Wikitionary grammar-term abbreviations (English/Latin, e.g. `inan`, `fem-form`) need expansion to full English words, and to Danish equivalents when `--danish` is given.
- Kyiv Dictionary grammar-term abbreviations are in Ukrainian and need a separate glossary, translating to full English words, and to Danish equivalents when `--danish` is given.

The Kyiv Dictionary glossary requires investigation of live pages first, to determine which abbreviations actually appear and whether the site already supplies any expanded forms. Danish translations for both glossaries will be supplied by the user; abbreviation identification/expansion to English is this project's responsibility.

# HTML processing: Wikitionary

Etymologies should be discarded, as should "Letter" sections for one-letter words like «у». Important sections include definitional sections like 'Preposition', 'Noun' etc. These should be included in their entirety.

The pronounciation section contains IPA and sometimes an audio file.

Of interest is the extraction of inflection tables from Wikitionary. These HTML tables most often contain transcriptions of each of the words. These transcriptions should be deleted.

If `--danish` is given, replace the latin/english grammar terms in the tables and tags, with danish ones.

In general, remove all formatting information from the HTML. Links to ukrainian words should be replaced by bold text `<strong>`.

The infelction tables are captioned with a sequence of abbreviations such as `inan`, `fem-form` which should be expanded to full words, `inanimate`, `feminine-form`.

Each inflection table should in the `WikiInflect` field be placed under the same heading as it was found.

Futhermore, the declension tables may include empty rows, which should be deleted if possible.

# HTML processing: Kyiv Dictionary

Abbleviations of grammatical terms should be expanded, then translated to English (or Danish with `--danish`.)

The definition text includes various markers of the possible translations such as whether English verbs are transitive or intransitive -- these can be discarded as the intended reader is assumed to be fully proficient in English.

The inflection tables may contain empty sections or empty rows, which should be deleted if possible.

# HTML processing: Generalities

If needed, the `wget` bash command is available to download HTML pages into the ./slop/ directory for inspection.

