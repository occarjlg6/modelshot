//! Foreground interval policy shared by desktop and CLI.
//! No daemon, startup registration, persisted permission or catch-up burst.

use crate::Error;
use modelshot_core::{
    analysis::Operations,
    study::{Model, Provider, Status, Usd},
};
use std::time::{Duration, Instant, SystemTime};

/// Why a schedule ended when nothing went wrong.
pub const COMPLETE: &str = "Run limit reached.";

/// A shorter gap between the two clocks is a correction of the time.
const ASLEEP: Duration = Duration::from_secs(5);
/// The network needs a moment after the computer woke up.
const WAKING: Duration = Duration::from_secs(30);
/// Both programs call `follow()` about once a second.
const SILENT: Duration = Duration::from_secs(60);

pub fn interval(text: &str) -> Result<Duration, Error> {
    let text = text.trim();
    let Some((index, unit)) = text.char_indices().last() else {
        return Err(Error::Interval);
    };
    let unit = match unit {
        's' => 1,
        'm' => 60,
        'h' => 3600,
        'd' => 86400,
        'w' => 604800,
        _ => return Err(Error::Interval),
    };
    let seconds = text[..index]
        .parse::<u64>()
        .ok()
        .and_then(|n| n.checked_mul(unit))
        .filter(|n| (1..=31_536_000).contains(n))
        .ok_or(Error::Interval)?;
    Ok(Duration::from_secs(seconds))
}

/// How long until the first and the last run of a schedule start. One that has
/// no number of runs has no last one.
pub fn starts(every: Duration, runs: Option<u32>, immediate: bool) -> (Duration, Option<Duration>) {
    let first = if immediate { Duration::ZERO } else { every };
    let last = runs
        .and_then(|n| every.checked_mul(n.saturating_sub(1)))
        .and_then(|rest| first.checked_add(rest));
    (first, last)
}

#[derive(Clone, Debug)]
pub struct Schedule {
    interval: Duration,
    next_due: Option<Instant>,
    count: u32,
    limit: Option<u32>,
    remaining: Option<Usd>,
    running: bool,
    stop_reason: Option<&'static str>,
    seen: Option<(Instant, SystemTime)>,
    /// Nothing starts before this moment.
    waking: Option<Instant>,
    /// When the last run ended.
    ended: Option<Instant>,
}

impl Schedule {
    pub fn new(
        now: Instant,
        every: Duration,
        limit: Option<u32>,
        model: &Model,
        immediate: bool,
    ) -> Result<Self, Error> {
        model.validate()?;
        if every.is_zero() || every > Duration::from_secs(31_536_000) {
            return Err(Error::Interval);
        }
        if model.provider == Provider::Manual
            || limit == Some(0)
            || (model.provider.remote() && limit.is_none())
        {
            return Err(Error::Schedule);
        }
        let due = if immediate {
            now
        } else {
            now.checked_add(every).ok_or(Error::Schedule)?
        };
        Ok(Self {
            interval: every,
            next_due: Some(due),
            count: 0,
            limit,
            remaining: model.stop_at_usd,
            running: false,
            stop_reason: None,
            seen: None,
            waking: None,
            ended: None,
        })
    }

    /// Call it at least every few seconds. An `Instant` stands still while
    /// Linux and macOS sleep, but the calendar does not, and an interval of a
    /// day means a day. The time asleep brings the next run forward. One that
    /// was due in the meantime starts soon, and `finish()` skips the others.
    /// Later runs keep their hour. On Windows an `Instant` goes on while the
    /// computer sleeps, so there only the long silence tells of it.
    pub fn follow(&mut self, now: Instant, calendar: SystemTime) {
        let Some((then, date)) = self.seen.replace((now, calendar)) else {
            return;
        };
        let awake = now.saturating_duration_since(then);
        let passed = calendar.duration_since(date).unwrap_or_default();
        let asleep = passed.saturating_sub(awake);
        // Nobody called for a long time, although no run was under way.
        let silent = now.saturating_duration_since(self.ended.map_or(then, |t| t.max(then)));
        if asleep >= ASLEEP || !self.running && silent >= SILENT {
            self.waking = now.checked_add(WAKING);
        }
        if asleep < ASLEEP {
            return;
        }
        self.next_due = self
            .next_due
            .map(|due| due.checked_sub(asleep).unwrap_or(due.min(now)));
    }

    pub fn wait(&self, now: Instant) -> Option<Duration> {
        self.next_due
            .map(|due| self.waking.map_or(due, |t| t.max(due)))
            .map(|t| t.saturating_duration_since(now))
    }
    pub fn count(&self) -> u32 {
        self.count
    }
    pub fn remaining(&self) -> Option<Usd> {
        self.remaining
    }
    /// Whether a run that this schedule began is still under way.
    pub fn running(&self) -> bool {
        self.running
    }
    pub fn stop_reason(&self) -> Option<&'static str> {
        self.stop_reason
    }

    /// A due run owns the schedule until finish() is called.
    pub fn start(&mut self, now: Instant) -> bool {
        if self.running || self.stop_reason.is_some() || self.wait(now) != Some(Duration::ZERO) {
            return false;
        }
        self.count = self.count.saturating_add(1);
        self.running = true;
        true
    }

    pub fn finish(&mut self, now: Instant, op: &Operations) {
        if !self.running {
            return;
        }
        self.running = false;
        self.ended = Some(now);
        if let Some(balance) = self.remaining {
            if op.unreported != 0 || op.linked_billing || op.known_usd.is_none() {
                self.stop_reason = Some(
                    "The provider did not report the whole cost of the last run, so the spending stop cannot work. Look at your account for the cost before you start again.",
                );
            } else {
                let left = balance.remaining_after(op.known_usd.unwrap_or_default());
                self.remaining = Some(left);
                if left == Usd::ZERO {
                    self.stop_reason =
                        Some("Provider-reported spending reached the session stop threshold.");
                }
            }
        }
        if self.stop_reason.is_none()
            && op.responses > 0
            && (!op.status.contains_key(&Status::Complete)
                || op.status.contains_key(&Status::NotSent)
                || op.status.contains_key(&Status::CredentialBlocked))
        {
            self.stop_reason = Some(
                "Capture failed or stopped early. Check response statuses and the endpoint before restarting.",
            );
        }
        if self.stop_reason.is_none() && self.limit.is_some_and(|n| self.count >= n) {
            self.stop_reason = Some(COMPLETE);
        }
        if self.stop_reason.is_some() {
            self.next_due = None;
        } else if let Some(due) = self.next_due {
            let elapsed = now.saturating_duration_since(due);
            let delay = self.interval.as_nanos() - elapsed.as_nanos() % self.interval.as_nanos();
            self.next_due = now.checked_add(Duration::from_nanos(delay as u64));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn intervals_skip_missed_slots_without_overlap() {
        let start = Instant::now();
        let m = Model::new(Provider::Mock, "perfect".into());
        let mut s = Schedule::new(start, interval("5m").unwrap(), Some(2), &m, false).unwrap();
        assert!(!s.start(start));
        assert!(s.start(start + Duration::from_secs(300)));
        assert!(!s.start(start + Duration::from_secs(600)));
        s.finish(start + Duration::from_secs(901), &Operations::default());
        assert_eq!(
            s.wait(start + Duration::from_secs(901)),
            Some(Duration::from_secs(299))
        );
        assert!(s.start(start + Duration::from_secs(1200)));
        s.finish(start + Duration::from_secs(1210), &Operations::default());
        assert!(s.wait(start).is_none());
        assert_eq!(interval(" 24h ").unwrap(), interval("1d").unwrap());
        for s in [
            "0s",
            "3",
            "1 h",
            "1.5d",
            "-1w",
            "999999999999999999999d",
            "🧭",
        ] {
            assert!(interval(s).is_err());
        }
    }
    #[test]
    fn a_schedule_knows_its_first_and_last_start() {
        let hour = Duration::from_secs(3600);
        assert_eq!(starts(hour, Some(7), false), (hour, Some(hour * 7)));
        assert_eq!(
            starts(hour, Some(7), true),
            (Duration::ZERO, Some(hour * 6))
        );
        assert_eq!(starts(hour, None, true), (Duration::ZERO, None));
    }

    #[test]
    fn the_time_asleep_counts_toward_the_interval() {
        let (start, date) = (Instant::now(), SystemTime::now());
        let model = Model::new(Provider::Mock, "perfect".into());
        let hour = Duration::from_secs(3600);
        let day = 24 * hour;
        let mut s = Schedule::new(start, day, Some(9), &model, false).unwrap();
        // The computer is awake for `t` and asleep for `z` of the time.
        let at = |t: Duration, z: Duration| (start + t, date + t + z);
        let follow = |s: &mut Schedule, (now, date)| s.follow(now, date);
        follow(&mut s, at(Duration::ZERO, Duration::ZERO));
        // A small correction of the time is no sleep, and neither is a
        // calendar that is set back.
        let mut back = s.clone();
        follow(&mut back, (start + hour, date - day));
        assert_eq!(back.wait(start + hour), Some(23 * hour));
        follow(&mut s, at(hour, Duration::from_secs(4)));
        assert_eq!(s.wait(start + hour), Some(23 * hour));
        // A night of ten hours. The run stays at the same time of the day.
        follow(&mut s, at(hour, Duration::ZERO));
        follow(&mut s, at(hour, 10 * hour));
        assert_eq!(s.wait(start + hour), Some(13 * hour));
        // Asleep when it was due, and for two more days. It starts once, a
        // moment after waking up.
        follow(&mut s, at(hour, 10 * hour + 13 * hour + 2 * day + hour));
        assert_eq!(s.wait(start + hour), Some(WAKING));
        assert!(!s.start(start + hour));
        assert!(s.start(start + hour + WAKING));
        // Asleep during a run.
        follow(&mut s, at(hour + WAKING, 24 * hour + 2 * day + 5 * hour));
        let now = start + hour + WAKING;
        s.finish(now, &Operations::default());
        // 78 hours after the start the next whole day is 18 hours away.
        assert_eq!((s.count(), s.wait(now)), (1, Some(18 * hour - WAKING)));
    }
    #[test]
    fn a_clock_that_goes_on_during_sleep_waits_for_the_network_too() {
        let (start, date) = (Instant::now(), SystemTime::now());
        let model = Model::new(Provider::Mock, "perfect".into());
        let (second, hour) = (Duration::from_secs(1), Duration::from_secs(3600));
        let mut s = Schedule::new(start, hour, Some(9), &model, false).unwrap();
        // On Windows both clocks count the time asleep.
        let follow = |s: &mut Schedule, t: Duration| s.follow(start + t, date + t);
        follow(&mut s, Duration::ZERO);
        let mut busy = s.clone();
        let woken = 2 * hour + second;
        follow(&mut s, woken);
        assert_eq!(s.wait(start + woken), Some(WAKING));
        assert!(!s.start(start + woken));
        follow(&mut s, woken + second);
        assert!(s.start(start + woken + WAKING));
        // The next one keeps its hour.
        s.finish(start + woken + WAKING, &Operations::default());
        assert_eq!(s.wait(start + 3 * hour), Some(Duration::ZERO));
        // The terminal does not call during a run. That is no sleep.
        for i in 1..=3600 {
            follow(&mut busy, i * second);
        }
        assert!(busy.start(start + hour));
        let ended = 2 * hour - second;
        busy.finish(start + ended, &Operations::default());
        follow(&mut busy, ended + second);
        assert!(busy.start(start + 2 * hour));
    }

    #[test]
    fn simulated_clock_stays_on_cadence_and_stops_on_failed_captures() {
        let now = Instant::now();
        let model = Model::new(Provider::Compatible, "test".into());
        let every = Duration::from_secs(60);
        let mut clock = Schedule::new(now, every, None, &model, true).unwrap();
        let mut outcome = Operations {
            responses: 1,
            status: [(Status::Complete, 1)].into(),
            ..Default::default()
        };
        for i in 0..10_000 {
            let at = now + every * i;
            assert!(clock.start(at));
            let finished = at + Duration::from_millis(12_345);
            clock.finish(finished, &outcome);
            assert_eq!(clock.wait(finished), Some(Duration::from_millis(47_655)));
        }
        let later = now + every * 20_000;
        assert!(clock.start(later));
        outcome.status = [(Status::TransportError, 1)].into();
        clock.finish(later, &outcome);
        assert!(clock.stop_reason().is_some() && clock.wait(later).is_none());
        assert!(!clock.start(later + every));

        let mut another = Schedule::new(now, every, None, &model, true).unwrap();
        assert!(another.start(now));
        outcome.status = [(Status::Complete, 1), (Status::NotSent, 3)].into();
        outcome.responses = 4;
        another.finish(now, &outcome);
        assert!(another.stop_reason().is_some());
    }

    #[test]
    fn paid_runs_are_finite_and_incomplete_charges_stop_scheduling() {
        let start = Instant::now();
        let mut m = Model::new(Provider::Openrouter, "example".into());
        m.stop_at_usd = Some("1".parse().unwrap());
        assert!(Schedule::new(start, interval("1h").unwrap(), None, &m, true).is_err());
        let mut s = Schedule::new(start, interval("1h").unwrap(), Some(8), &m, true).unwrap();
        assert!(s.start(start));
        s.finish(
            start,
            &Operations {
                known_usd: Some("0.3".parse().unwrap()),
                ..Default::default()
            },
        );
        assert_eq!(s.remaining(), Some("0.7".parse().unwrap()));
        assert!(s.start(start + Duration::from_secs(3600)));
        s.finish(
            start + Duration::from_secs(3600),
            &Operations {
                unreported: 1,
                ..Default::default()
            },
        );
        assert!(s.stop_reason().is_some());
        assert!(s.wait(start).is_none());
    }
}
