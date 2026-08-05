use std::path::{Path, PathBuf};
use std::sync::LazyLock;

use regex::Regex;

use rootcause::Result;
use rootcause::prelude::ResultExt;

const CACHE_DIR: &str = ".ukranki";

static DISCARD: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"\A[a-z]+://|[^\p{Alphabetic}\p{Nd}\p{IsCyrillic}\.-]").unwrap());

/// Turns a URL into a filesystem-safe cache filename: strips the protocol
/// prefix and replaces remaining unsafe characters with `_`.
pub fn cache_key(url: &str) -> String {
    DISCARD.replace_all(url, "").into_owned()
}

pub fn cache_path(url: &str) -> PathBuf {
    Path::new(CACHE_DIR).join(cache_key(url))
}

/// Reads a cached response for `url` if present.
pub async fn read_cached(url: &str) -> Result<Option<String>, String> {
    let path = cache_path(url);
    match tokio::fs::try_exists(&path)
        .await
        .context_with(|| format!("checking cache for {url}"))?
    {
        true => {
            Ok(Some(tokio::fs::read_to_string(&path).await.context_with(
                || format!("reading cached response for {url}"),
            )?))
        }
        false => Ok(None),
    }
}

/// Writes `body` to the cache for `url`.
pub async fn write_cached(url: &str, body: &str) -> Result<(), String> {
    tokio::fs::create_dir_all(CACHE_DIR)
        .await
        .context_with(|| format!("creating cache directory {CACHE_DIR}"))?;
    let path = cache_path(url);
    tokio::fs::write(&path, body)
        .await
        .context_with(|| format!("writing cache for {url}"))?;
    Ok(())
}
