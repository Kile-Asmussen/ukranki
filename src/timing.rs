use std::time::Duration;

use tokio::time::Instant;

/// Rough assumed roundtrip time per web request, used only for the startup
/// ETA estimate.
const ASSUMED_ROUNDTRIP: Duration = Duration::from_millis(500);

/// Estimates total run time for `word_count` words. Each word needs one Kyiv
/// lookup, plus (usually) one Kyiv conjugation fetch and one Wiktionary
/// fetch, but Kyiv and Wiktionary requests run concurrently, so the estimate
/// is bounded by the (slower) Kyiv path: two throttled requests per word.
pub fn estimate_total(word_count: usize) -> Duration {
    let per_word = 2 * (crate::throttle::MIN_INTERVAL + ASSUMED_ROUNDTRIP);
    per_word * word_count as u32
}

pub struct Stopwatch {
    start: Instant,
}

impl Stopwatch {
    pub fn start() -> Self {
        Self {
            start: Instant::now(),
        }
    }

    pub fn elapsed(&self) -> Duration {
        self.start.elapsed()
    }
}

/// Formats a duration as e.g. "1h 03m 09s" for human-readable logging.
pub fn format_duration(duration: Duration) -> String {
    let total_seconds = duration.as_secs();
    let hours = total_seconds / 3600;
    let minutes = (total_seconds % 3600) / 60;
    let seconds = total_seconds % 60;
    if hours > 0 {
        format!("{hours}h {minutes:02}m {seconds:02}s")
    } else {
        format!("{minutes}m {seconds:02}s")
    }
}
