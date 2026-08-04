use std::time::Duration;

use reqwest::{Error, StatusCode};
use rootcause::Result;
use rootcause::prelude::ResultExt;
use rootcause::report_collection::ReportCollection;

use crate::cache;
use crate::throttle::Throttle;

/// Fetches `url`, using the on-disk cache if present. On a cache miss, waits
/// on the per-domain throttle for `domain`, performs a plain GET with no
/// retry, and caches the response body on success.
pub async fn fetch_cached(
    client: &reqwest::Client,
    throttle: &Throttle,
    domain: &str,
    url: &str,
) -> Result<String> {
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
    max_attempts: usize,
) -> Result<String, String> {
    if let Some(cached) = cache::read_cached(url).await? {
        return Ok(cached);
    }

    let mut errors = ReportCollection::new_sendsync();

    loop {
        throttle.wait(domain).await;

        match get_with_timeout(client, url, Duration::from_secs(10)).await {
            Ok(body) => {
                cache::write_cached(url, &body).await?;
                return Ok(body);
            }

            Err(rep) => {
                let rep = rep.into_cloneable();
                errors.push(rep.clone());

                if rep.current_context().status() == Some(StatusCode::SERVICE_UNAVAILABLE) {
                    crate::logging::warn(&format!(
                        "attempt {}/{max_attempts} got 503 from {url}, retrying",
                        errors.len() + 1
                    ))
                    .await;
                } else {
                    return Err(errors.context(format!("Failed to fetch from {url}")));
                }

                if errors.len() >= max_attempts {
                    return Err(errors.context(format!("Maximum retries exceeded {max_attempts}")));
                }
            }
        }
    }
}

async fn get(client: &reqwest::Client, url: &str) -> Result<String, Error> {
    get_with_timeout(client, url, Duration::from_hours(1)).await
}

async fn get_with_timeout(
    client: &reqwest::Client,
    url: &str,
    timeout: Duration,
) -> Result<String, Error> {
    client
        .get(url)
        .timeout(timeout)
        .send()
        .await
        .into_report()
        .attach("Request")
        .attach_with(|| url.to_string())?
        .error_for_status()
        .into_report()
        .attach("Response")
        .attach_with(|| url.to_string())?
        .text()
        .await
        .into_report()
        .attach("Download")
        .attach_with(|| url.to_string())
}
