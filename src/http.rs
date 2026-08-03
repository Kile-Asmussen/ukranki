use std::time::Duration;

use rootcause::Result;
use rootcause::prelude::ResultExt;

use crate::cache;
use crate::throttle::Throttle;

/// Fetches `url`, using the on-disk cache if present. On a cache miss, waits
/// on the per-domain throttle for `domain`, performs a plain GET with no
/// retry, and caches the response body on success.
pub async fn fetch_cached(client: &reqwest::Client, throttle: &Throttle, domain: &str, url: &str) -> Result<String> {
    if let Some(cached) = cache::read_cached(url).await? {
        return Ok(cached);
    }

    throttle.wait(domain).await;
    let body = get(client, url).await?;
    cache::write_cached(url, &body).await?;
    Ok(body)
}

/// Fetches `url`, using the on-disk cache if present. On a cache miss, waits
/// on the per-domain throttle, then performs a GET with a 10s timeout. If the
/// response is 503 Service Unavailable, retries up to twice more (3 attempts
/// total), logging a warning before each retry. Any other error fails
/// immediately with no retry.
pub async fn fetch_cached_with_retry(
    client: &reqwest::Client,
    throttle: &Throttle,
    domain: &str,
    url: &str,
) -> Result<String> {
    if let Some(cached) = cache::read_cached(url).await? {
        return Ok(cached);
    }

    const MAX_ATTEMPTS: u32 = 3;
    for attempt in 1..=MAX_ATTEMPTS {
        throttle.wait(domain).await;
        match get_with_timeout(client, url, Duration::from_secs(10)).await {
            Ok(body) => {
                cache::write_cached(url, &body).await?;
                return Ok(body);
            }
            Err(FetchError::ServiceUnavailable) if attempt < MAX_ATTEMPTS => {
                crate::logging::warn(&format!(
                    "attempt {attempt}/{MAX_ATTEMPTS} got 503 from {url}, retrying"
                ))
                .await?;
            }
            Err(FetchError::ServiceUnavailable) => {
                rootcause::bail!("{url} returned 503 Service Unavailable after {MAX_ATTEMPTS} attempts");
            }
            Err(FetchError::Other(report)) => return Err(report),
        }
    }

    unreachable!("loop above always returns on its final attempt")
}

async fn get(client: &reqwest::Client, url: &str) -> Result<String> {
    let response = client
        .get(url)
        .send()
        .await
        .context_with(|| format!("sending request to {url}"))?
        .error_for_status()
        .context_with(|| format!("received error status from {url}"))?;
    response
        .text()
        .await
        .context_with(|| format!("reading response body from {url}"))
        .map_err(rootcause::Report::into_dynamic)
}

enum FetchError {
    ServiceUnavailable,
    Other(rootcause::Report),
}

async fn get_with_timeout(
    client: &reqwest::Client,
    url: &str,
    timeout: Duration,
) -> std::result::Result<String, FetchError> {
    let response = client
        .get(url)
        .timeout(timeout)
        .send()
        .await
        .context_with(|| format!("sending request to {url}"))
        .map_err(|report| FetchError::Other(report.into_dynamic()))?;

    if response.status() == reqwest::StatusCode::SERVICE_UNAVAILABLE {
        return Err(FetchError::ServiceUnavailable);
    }

    let response = response
        .error_for_status()
        .context_with(|| format!("received error status from {url}"))
        .map_err(|report| FetchError::Other(report.into_dynamic()))?;
    response
        .text()
        .await
        .context_with(|| format!("reading response body from {url}"))
        .map_err(|report| FetchError::Other(report.into_dynamic()))
}
