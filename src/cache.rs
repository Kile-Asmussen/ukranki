use std::path::{Path, PathBuf};

use rootcause::Result;
use rootcause::prelude::ResultExt;

const CACHE_DIR: &str = ".ukranki";

/// Turns a URL into a filesystem-safe cache filename: strips the protocol
/// prefix and replaces remaining unsafe characters with `_`.
pub fn cache_key(url: &str) -> String {
    let without_protocol = url
        .strip_prefix("https://")
        .or_else(|| url.strip_prefix("http://"))
        .unwrap_or(url);

    without_protocol
        .chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() || c == '.' || c == '-' {
                c
            } else {
                '_'
            }
        })
        .collect()
}

pub fn cache_path(url: &str) -> PathBuf {
    Path::new(CACHE_DIR).join(cache_key(url))
}

/// Reads a cached response for `url` if present.
pub async fn read_cached(url: &str) -> Result<Option<String>> {
    let path = cache_path(url);
    match tokio::fs::try_exists(&path)
        .await
        .context_with(|| format!("checking cache for {url}"))?
    {
        true => Ok(Some(
            tokio::fs::read_to_string(&path)
                .await
                .context_with(|| format!("reading cached response for {url}"))?,
        )),
        false => Ok(None),
    }
}

/// Writes `body` to the cache for `url`.
pub async fn write_cached(url: &str, body: &str) -> Result<()> {
    tokio::fs::create_dir_all(CACHE_DIR)
        .await
        .context_with(|| format!("creating cache directory {CACHE_DIR}"))?;
    let path = cache_path(url);
    tokio::fs::write(&path, body)
        .await
        .context_with(|| format!("writing cache for {url}"))?;
    Ok(())
}
