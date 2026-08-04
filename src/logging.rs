use std::io::Error;

use rootcause::Report;
use rootcause::Result;
use rootcause::prelude::ResultExt;
use tokio::io::AsyncWriteExt;
use tokio::io::stderr;
use tokio::io::stdout;

const LOG_FILE: &str = ".ukranki/log.txt";

pub async fn init() -> Result<()> {
    tokio::fs::create_dir_all(".ukranki")
        .await
        .context("creating .ukranki directory")?;
    Ok(())
}

/// Logs an informational message to stdout and the log file.
pub async fn info(message: &str) {
    let message = format!("INFO: {message}\n");
    stdout().write_all(message.as_bytes()).await;
    append_to_log_file(&message).await;
}

/// Logs a warning to stdout and the log file.
pub async fn warn(message: &str) {
    let message = format!("WARN: {message}\n");
    stdout().write_all(message.as_bytes()).await;
    append_to_log_file(&message).await;
}

/// Logs a Rootcause error report to stdout and the log file.
pub async fn error(report: &Report) {
    let message = format!("FAIL:\n{report}\n");
    stderr().write_all(message.as_bytes()).await;
    append_to_log_file(&message).await;
}

async fn append_to_log_file(line: &str) -> std::result::Result<(), Error> {
    tokio::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(LOG_FILE)
        .await?
        .write_all(line.as_bytes())
        .await
}
