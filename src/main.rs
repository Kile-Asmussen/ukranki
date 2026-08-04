#![allow(unused)]
mod accents;
mod anki;
mod cache;
mod cli;
mod freedict;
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
        logging::warn("--audio/--tts are not yet implemented; ignoring");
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

    let _client = reqwest::Client::new();
    let _throttle = Throttle::new();
    let _model = anki::model();
    let mut _processed: HashSet<String> = HashSet::new();

    // Per-word pipeline (Step 7 of NOTES/TODO.md) not yet implemented: accent
    // check, dedup check, Kyiv lookup, root-word handling, concurrent
    // Kyiv+Wiktionary scrape, HTML cleanup, Anki note construction. Once
    // implemented, finish with:
    //   logging::info(&format!(
    //       "processed {processed_count} words in {}",
    //       timing::format_duration(stopwatch.elapsed())
    //   )).await?;
    let _ = &stopwatch;
    todo!("implement the per-word orchestration pipeline")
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
