use rootcause::Report;
use rootcause::Result;
use rootcause::prelude::ResultExt;

const LOG_FILE: &str = ".ukranki/log.txt";

pub async fn init() -> Result<()> {
    tokio::fs::create_dir_all(".ukranki")
        .await
        .context("creating .ukranki directory")?;
    Ok(())
}

/// Logs an informational message to stdout and the log file.
pub async fn info(message: &str) -> Result<()> {
    println!("{message}");
    append_to_log_file(message).await
}

/// Logs a warning to stdout and the log file.
pub async fn warn(message: &str) -> Result<()> {
    println!("WARNING: {message}");
    append_to_log_file(&format!("WARNING: {message}")).await
}

/// Logs a Rootcause error report to stdout and the log file.
pub async fn error(report: &Report) -> Result<()> {
    eprintln!("{report:?}");
    append_to_log_file(&format!("{report:?}")).await
}

async fn append_to_log_file(line: &str) -> Result<()> {
    use tokio::io::AsyncWriteExt;

    let mut file = tokio::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(LOG_FILE)
        .await
        .context_with(|| format!("opening log file {LOG_FILE}"))?;
    file.write_all(line.as_bytes())
        .await
        .context_with(|| format!("writing to log file {LOG_FILE}"))?;
    file.write_all(b"\n")
        .await
        .context_with(|| format!("writing to log file {LOG_FILE}"))?;
    Ok(())
}
