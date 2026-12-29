//! When to look at the screens again after Windows said that something about them has changed.
//!
//! Screens that go to sleep or wake up tell so many times over, and on Windows 10 those on DisplayPort are gone for
//! some seconds meanwhile. Building every bar anew for each step takes long and is for nothing.
use std::time::{Duration, Instant};

/// However much goes on, nobody waits longer than that.
const LONGEST: Duration = Duration::from_secs(3);
/// So long after waking up a screen that is missing may still come back.
const WAKING: Duration = Duration::from_secs(6);
/// How often to look for those.
const AGAIN: Duration = Duration::from_millis(1000);
/// Whoever sits at a dark screen may be somewhere else and see it from there.
const DARK: Duration = Duration::from_secs(10);

#[derive(Debug, Default)]
pub struct Calm {
    /// The first of the changes that nobody has looked at yet.
    since: Option<Instant>,
    woke: Option<Instant>,
}
impl Calm {
    /// Something has changed: when to look, if nothing else happens until then.
    pub fn changed(&mut self, now: Instant, wait: Duration) -> Instant {
        let first = *self.since.get_or_insert(now);
        (now + wait).min(first + LONGEST).max(now)
    }
    /// The screens are on again.
    pub fn woke(&mut self, now: Instant) {
        self.woke = Some(now);
        self.since = None;
    }
    /// It is time to look. `Some` says to wait for that long instead. `idle` is how long nobody has touched anything, `had` and
    /// `has` are how many screens there were and are.
    pub fn look(&mut self, now: Instant, on: bool, idle: Duration, had: usize, has: usize) -> Option<Duration> {
        self.since = None;
        if !on && idle >= DARK {
            return Some(DARK);
        }
        let waking = self.woke.is_some_and(|t| now.saturating_duration_since(t) < WAKING);
        (has < had && waking).then_some(AGAIN)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    const fn ms(n: u64) -> Duration {
        Duration::from_millis(n)
    }

    #[test]
    fn many_changes_are_looked_at_once_but_not_never() {
        let (mut c, t) = (Calm::default(), Instant::now());
        assert_eq!(c.changed(t, ms(400)), t + ms(400));
        assert_eq!(c.changed(t + ms(300), ms(400)), t + ms(700));
        assert_eq!(c.changed(t + ms(2900), ms(400)), t + ms(3000));
        assert_eq!(c.changed(t + ms(3500), ms(400)), t + ms(3500), "never in the past");
        assert_eq!(c.look(t + ms(3500), true, ms(0), 1, 1), None);
        assert_eq!(c.changed(t + ms(5000), ms(400)), t + ms(5400), "it starts over");
    }
    #[test]
    fn nothing_is_built_in_the_dark() {
        let (mut c, t) = (Calm::default(), Instant::now());
        assert_eq!(c.look(t, false, ms(60_000), 3, 1), Some(DARK));
        assert_eq!(c.look(t, false, ms(100), 3, 1), None, "somebody is there");
    }
    #[test]
    fn screens_get_time_to_wake_up() {
        let (mut c, t) = (Calm::default(), Instant::now());
        assert_eq!(c.look(t, true, ms(0), 3, 2), None, "one was unplugged");
        c.woke(t);
        assert_eq!(c.look(t + ms(1500), true, ms(0), 3, 1), Some(AGAIN));
        assert_eq!(c.look(t + ms(2500), true, ms(0), 3, 3), None);
        assert_eq!(c.look(t + ms(2500), true, ms(0), 1, 3), None, "more than before are welcome at once");
        assert_eq!(c.look(t + ms(6000), true, ms(0), 3, 1), None, "it does not come back");
    }
}
