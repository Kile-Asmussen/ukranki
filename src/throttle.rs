use std::collections::HashMap;
use std::time::Duration;

use tokio::sync::Mutex;
use tokio::time::Instant;

/// Minimum spacing between requests to the same domain.
pub const MIN_INTERVAL: Duration = Duration::from_secs(5);

/// Enforces a minimum delay between requests to the same domain, shared across
/// concurrently running tasks.
pub struct Throttle {
    last_request: Mutex<HashMap<String, Instant>>,
}

impl Throttle {
    pub fn new() -> Self {
        Self {
            last_request: Mutex::new(HashMap::new()),
        }
    }

    /// Waits, if necessary, until at least `MIN_INTERVAL` has passed since the
    /// last request to `domain`, then records the current time as the new
    /// last-request time for that domain.
    pub async fn wait(&self, domain: &str) {
        let now = Instant::now();
        let wait_until = {
            let mut last_request = self.last_request.lock().await;
            let wait_until = last_request
                .get(domain)
                .map(|&last| last + MIN_INTERVAL)
                .unwrap_or(now);
            last_request.insert(domain.to_string(), wait_until.max(now));
            wait_until
        };
        tokio::time::sleep_until(wait_until).await;
    }
}
