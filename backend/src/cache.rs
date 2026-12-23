use std::sync::Arc;
use std::time::{SystemTime, UNIX_EPOCH};

/// Time source returning current Unix epoch time in milliseconds.
#[derive(Clone)]
pub struct Clock {
    now_ms: Arc<dyn Fn() -> i64 + Send + Sync>,
}

impl Clock {
    /// Creates a clock backed by the system wall clock.
    pub fn system() -> Self {
        Self {
            now_ms: Arc::new(system_time_ms),
        }
    }

    /// Creates a clock driven by a custom function for deterministic testing.
    pub fn from_fn<F>(now_ms: F) -> Self
    where
        F: Fn() -> i64 + Send + Sync + 'static,
    {
        Self {
            now_ms: Arc::new(now_ms),
        }
    }

    /// Returns the current timestamp in milliseconds since Unix epoch.
    pub fn now_ms(&self) -> i64 {
        (self.now_ms)()
    }
}

/// Snapshot returned by a TTL cache lookup, including freshness metadata.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CacheSnapshot<T> {
    pub value: T,
    pub stored_at_ms: i64,
    pub age_ms: i64,
    pub fresh: bool,
}

/// Internal stored cache entry pairing a value with its insertion timestamp.
struct StoredEntry<T> {
    value: T,
    stored_at_ms: i64,
}

/// Single-entry in-memory TTL cache that keeps expired values readable for stale fallback.
pub struct TtlCache<T> {
    ttl_ms: i64,
    clock: Clock,
    entry: Option<StoredEntry<T>>,
}

impl<T> TtlCache<T> {
    /// Creates an empty cache with the given TTL in milliseconds and clock.
    pub fn new(ttl_ms: i64, clock: Clock) -> Self {
        Self {
            ttl_ms,
            clock,
            entry: None,
        }
    }

    /// Stores a new value stamped with the current clock time.
    pub fn set(&mut self, value: T) {
        self.entry = Some(StoredEntry {
            value,
            stored_at_ms: self.clock.now_ms(),
        });
    }

    /// Clears the cached entry.
    pub fn clear(&mut self) {
        self.entry = None;
    }
}

impl<T: Clone> TtlCache<T> {
    /// Returns the cached entry with its computed age and freshness, if present.
    pub fn get(&self) -> Option<CacheSnapshot<T>> {
        let entry = self.entry.as_ref()?;
        let age_ms = self.clock.now_ms() - entry.stored_at_ms;
        Some(CacheSnapshot {
            value: entry.value.clone(),
            stored_at_ms: entry.stored_at_ms,
            age_ms,
            fresh: age_ms <= self.ttl_ms,
        })
    }
}

/// Computes the current system wall-clock timestamp in milliseconds.
fn system_time_ms() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |duration| {
            i64::try_from(duration.as_millis()).unwrap_or(i64::MAX)
        })
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;
    use std::sync::atomic::{AtomicI64, Ordering};

    use super::{CacheSnapshot, Clock, TtlCache};

    #[test]
    fn reports_fresh_entries_within_ttl() {
        let now = Arc::new(AtomicI64::new(1_000));
        let now_clone = Arc::clone(&now);
        let mut cache = TtlCache::new(
            500,
            Clock::from_fn(move || now_clone.load(Ordering::SeqCst)),
        );

        cache.set("value".to_owned());
        now.fetch_add(400, Ordering::SeqCst);

        assert_eq!(
            cache.get(),
            Some(CacheSnapshot {
                value: "value".to_owned(),
                stored_at_ms: 1_000,
                age_ms: 400,
                fresh: true,
            })
        );
    }

    #[test]
    fn keeps_expired_entries_readable_but_not_fresh() {
        let now = Arc::new(AtomicI64::new(1_000));
        let now_clone = Arc::clone(&now);
        let mut cache = TtlCache::new(
            500,
            Clock::from_fn(move || now_clone.load(Ordering::SeqCst)),
        );

        cache.set("value".to_owned());
        now.fetch_add(700, Ordering::SeqCst);

        assert_eq!(
            cache.get(),
            Some(CacheSnapshot {
                value: "value".to_owned(),
                stored_at_ms: 1_000,
                age_ms: 700,
                fresh: false,
            })
        );
    }

    #[test]
    fn returns_none_when_empty_and_after_clear() {
        let mut cache: TtlCache<String> = TtlCache::new(500, Clock::system());

        assert_eq!(cache.get(), None);

        cache.set("value".to_owned());
        cache.clear();

        assert_eq!(cache.get(), None);
    }
}
