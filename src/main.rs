#![allow(unused)]
mod accents;
mod anki;
mod cache;
mod cli;
mod freedict;
mod glossary;
mod http;
mod kyiv;
mod logging;
mod throttle;
mod timing;
mod wiktionary;

use std::collections::HashSet;
use std::process::exit;

use clap::Parser;
use rootcause::Result;
use rootcause::prelude::ResultExt;

use cli::Args;
use freedict::LookupResult;
use throttle::Throttle;

#[tokio::main]
async fn main() {
    let args = Args::parse();
    if let Err(report) = run(args).await {
        logging::error(&report).await;
        exit(1);
    }
}

async fn run(args: Args) -> Result<()> {
    logging::init().await?;

    if args.audio || args.tts {
        logging::warn("--audio/--tts are not yet implemented; ignoring").await;
    }

    if !args.list.exists() {
        rootcause::bail!("word list file does not exist: {}", args.list.display());
    }
    if args.output.exists() {
        rootcause::bail!(
            "output file already exists, refusing to overwrite: {}",
            args.output.display()
        );
    }

    let words = load_word_list(&args.list).await?;
    logging::info(&format!("loaded {} words", words.len())).await;

    let eta = timing::estimate_total(words.len());
    logging::info(&format!(
        "estimated time to completion: {}",
        timing::format_duration(eta)
    ))
    .await;
    let stopwatch = timing::Stopwatch::start();

    let client = reqwest::Client::new();
    let throttle = Throttle::new();
    let model = anki::model();
    let mut processed: HashSet<String> = HashSet::new();
    let mut notes = Vec::new();

    for word in &words {
        if accents::has_precomposed_accent(word) {
            logging::warn(&format!("skipping word with precomposed accent characters: {word}")).await;
            continue;
        }

        let query = accents::strip_accents(word);

        let lookup_result = match freedict::lookup(&client, &throttle, &query).await {
            Ok(result) => result,
            Err(report) => {
                logging::error(&report).await;
                continue;
            }
        };

        let (canonical_word, entries) = match lookup_result {
            LookupResult::NotFound => {
                logging::warn(&format!("word not found: {word}")).await;
                continue;
            }
            LookupResult::Found { canonical_word, entries } => (canonical_word, entries),
        };

        if !processed.insert(canonical_word.clone()) {
            logging::info(&format!("already processed {canonical_word}, skipping duplicate {word}")).await;
            continue;
        }

        if accents::strip_accents(&canonical_word) != query {
            logging::warn(&format!("{word} is not a root word, using {canonical_word}")).await;
        }

        let note_data = freedict::note::build_note_data(canonical_word, &entries);
        match anki::build_note(&model, &note_data) {
            Ok(note) => notes.push(note),
            Err(report) => {
                logging::error(&report).await;
                continue;
            }
        }
    }

    let deck = anki::build_deck(notes);
    anki::write_deck(&deck, &args.output)?;

    logging::info(&format!(
        "processed {} words in {}",
        processed.len(),
        timing::format_duration(stopwatch.elapsed())
    ))
    .await;

    Ok(())
}

async fn load_word_list(path: &std::path::Path) -> Result<Vec<String>> {
    let contents = tokio::fs::read_to_string(path)
        .await
        .context_with(|| format!("reading word list {}", path.display()))?;

    let mut seen = HashSet::new();
    let mut words = Vec::new();
    for line in contents.lines() {
        let word = line.trim();
        if word.is_empty() {
            continue;
        }
        if !seen.insert(word.to_string()) {
            logging::warn(&format!("duplicate word in list, skipping: {word}")).await;
            continue;
        }
        words.push(word.to_string());
    }
    Ok(words)
}
