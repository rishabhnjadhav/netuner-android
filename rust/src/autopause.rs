//! Auto-pause rules from the Net-Merge README. Not wired up until Netuner has TUN and a tray.
use std::time::{Duration, Instant};

pub struct AutoPause {
    pub merging: bool,
    user_paused: bool,
    user_forced: bool,
    since: Option<Instant>,
    quiet_since: Option<Instant>,
    switched: Option<Instant>,
}

impl AutoPause {
    pub fn new() -> Self {
        AutoPause { merging: true, user_paused: false, user_forced: false, since: None, quiet_since: None, switched: None }
    }
    /// The user's own choice wins.
    pub fn set_by_user(&mut self, on: bool) {
        (self.merging, self.user_paused, self.user_forced, self.since) = (on, !on, on, None);
    }
    /// Call once a second with the number of links that have internet.
    pub fn update(&mut self, now: Instant, links: usize, traffic: bool) {
        let enough = links >= 2;
        // A forced start lasts until a second link has come (and may then go).
        if enough { self.user_forced = false; }
        if traffic { self.quiet_since = None; } else { self.quiet_since.get_or_insert(now); }
        if enough == self.merging || self.user_paused || (!enough && self.user_forced) {
            self.since = None;
            return;
        }
        let since = *self.since.get_or_insert(now);
        let secs = |t: Instant| now.duration_since(t);
        let due = if enough {
            secs(since) >= Duration::from_secs(3)
        } else {
            secs(since) >= Duration::from_secs(120)
                || self.quiet_since.is_some_and(|q| secs(q.max(since)) >= Duration::from_secs(10))
        };
        if due && self.switched.map_or(true, |t| secs(t) >= Duration::from_secs(30)) {
            (self.merging, self.switched, self.since) = (enough, Some(now), None);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn pauses_when_quiet_then_resumes_after_30s() {
        let (mut a, t) = (AutoPause::new(), Instant::now());
        let at = |s| t + Duration::from_secs(s);
        a.update(at(0), 1, false);
        a.update(at(9), 1, false);
        assert!(a.merging);
        a.update(at(10), 1, false);
        assert!(!a.merging);
        a.update(at(11), 2, false);
        a.update(at(20), 2, false);
        assert!(!a.merging);
        a.update(at(40), 2, false);
        assert!(a.merging);
    }
}
