//! When to reconnect for new data. The watch delivers about one file per connection, so
//! the app reconnects: a few times quickly for what the screen needs, then rarely.
use std::time::Duration;

/// Between reconnections while an essential file is missing.
pub const BURST: Duration = Duration::from_secs(5);
/// Before the extra reconnection, for an older file, after a periodic one.
pub const QUICK: Duration = Duration::from_secs(60);
/// Between the periodic reconnections.
pub const SLOW: Duration = Duration::from_secs(15 * 60);
/// Reconnections for the essential files after the user connects or asks for an update.
pub const QUICK_LIMIT: u32 = 10;
/// Waits before trying a failed reconnection again.
const RETRIES: [Duration; 3] = [Duration::from_secs(30), Duration::from_secs(60), Duration::from_secs(5 * 60)];

/// What is on the watch and not on this Mac.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Missing {
    /// Today's totals, the last night or an SpO2 measurement.
    pub essential: bool,
    pub any: bool,
}

/// Lives as long as the connection the user asked for, across reconnections.
#[derive(Debug, Default)]
pub struct Schedule {
    quick_used: u32,
    /// The periodic reconnection just made may be followed by one for an older file.
    follow_up: bool,
    failures: usize,
}

impl Schedule {
    /// Whether to reconnect, `elapsed` after the current connection was authenticated.
    /// Counts the reconnection when the answer is yes.
    pub fn due(&mut self, elapsed: Duration, missing: Missing) -> bool {
        if elapsed >= SLOW {
            self.follow_up = true;
            return true;
        }
        if elapsed >= BURST && missing.essential && self.quick_used < QUICK_LIMIT {
            self.quick_used += 1;
            return true;
        }
        elapsed >= QUICK && std::mem::take(&mut self.follow_up) && missing.any
    }

    /// How long to wait before the next try, or `None` to give up.
    pub fn retry_after(&mut self) -> Option<Duration> {
        let wait = RETRIES.get(self.failures).copied();
        self.failures += 1;
        wait
    }

    /// A connection worked: the next failure starts over.
    pub fn connected(&mut self) {
        self.failures = 0;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const NOTHING: Missing = Missing { essential: false, any: false };
    const OLD: Missing = Missing { essential: false, any: true };
    const ESSENTIAL: Missing = Missing { essential: true, any: true };
    const SECOND: Duration = Duration::from_secs(1);

    /// Right after connecting, the screen should fill up in seconds, one file at a time.
    #[test]
    fn reconnects_in_seconds_for_the_essential_files_up_to_ten_times() {
        assert_eq!((BURST, QUICK, SLOW, QUICK_LIMIT), (Duration::from_secs(5), Duration::from_secs(60), Duration::from_secs(900), 10));
        let mut schedule = Schedule::default();
        assert!(!schedule.due(BURST - SECOND, ESSENTIAL));
        for _ in 0..QUICK_LIMIT {
            assert!(schedule.due(BURST, ESSENTIAL));
        }
        assert!(!schedule.due(QUICK, ESSENTIAL));
        assert!(schedule.due(SLOW, ESSENTIAL));
    }

    #[test]
    fn waits_fifteen_minutes_once_the_essential_files_are_here() {
        let mut schedule = Schedule::default();
        assert!(!schedule.due(QUICK, OLD));
        assert!(!schedule.due(SLOW - SECOND, NOTHING));
        assert!(schedule.due(SLOW, NOTHING));
    }

    /// The periodic connection brings today's totals; the one after it, an older file.
    #[test]
    fn each_periodic_connection_is_followed_by_one_for_an_older_file() {
        let mut schedule = Schedule::default();
        assert!(schedule.due(SLOW, OLD));
        assert!(schedule.due(QUICK, OLD));
        assert!(!schedule.due(QUICK, OLD));

        assert!(schedule.due(SLOW, NOTHING));
        assert!(!schedule.due(QUICK, NOTHING));
    }

    #[test]
    fn a_failed_reconnection_is_tried_three_more_times() {
        let mut schedule = Schedule::default();
        let waits: Vec<_> = std::iter::from_fn(|| schedule.retry_after()).take(5).collect();
        assert_eq!(waits, [30, 60, 300].map(Duration::from_secs));
        schedule.connected();
        assert_eq!(schedule.retry_after(), Some(Duration::from_secs(30)));
    }
}
