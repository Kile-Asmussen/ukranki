use std::path::PathBuf;

use clap::Parser;

/// Scrape Ukrainian word data from Kyiv Dictionary and Wiktionary into an Anki deck.
#[derive(Parser, Debug)]
#[command(name = "ukranki")]
pub struct Args {
    /// File containing newline separated list of Ukrainian words
    pub list: PathBuf,

    /// Anki file to generate
    pub output: PathBuf,

    /// Use Danish grammar terms
    #[arg(long)]
    pub danish: bool,

    /// Include audio from Wiktionary (not yet implemented)
    #[arg(long)]
    pub audio: bool,

    /// Generate audio with Google Translate TTS (not yet implemented)
    #[arg(long)]
    pub tts: bool,
}
