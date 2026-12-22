//! A program whose memory keeps growing for hours: the slow leak that ends with the machine
//! paging. Committed private memory (trimming does not hide it) is sampled while the rule is on.

use crate::metrics::processes::Entry;
use std::collections::{HashMap, VecDeque};

/// Time between samples, seconds.
pub const STEP_SECS: u64 = 600;
/// How far back growth is measured.
const WINDOW_SECS: u64 = 6 * 3600;
/// Growth only counts over at least this much history.
const MIN_SPAN_SECS: u64 = 3600;

/// A step counts as growth when it adds at least this much.
const STEP_BYTES: u64 = 1024 * 1024;

#[derive(Clone, Debug, PartialEq)]
pub struct Grower {
    pub pid: u32,
    /// start time of the process (a reused id is another run)
    pub created: i64,
    pub name: String,
    /// bytes added over `secs`
    pub grown: u64,
    /// committed private memory now, bytes
    pub now: u64,
    pub secs: u64,
}

struct Track {
    name: String,
    /// start time of the process: the same id with another start is another program run
    created: i64,
    /// (seconds since the watch started, committed bytes)
    points: VecDeque<(u64, u64)>,
}

#[derive(Default)]
pub struct Growth {
    tracks: HashMap<u32, Track>,
}

impl Growth {
    /// Add a sample of every process taken at `t` seconds.
    pub fn observe(&mut self, procs: &[Entry], t: u64) {
        let mut alive = std::collections::HashSet::with_capacity(procs.len());
        for p in procs {
            alive.insert(p.pid);
            let fresh = || Track { name: p.name.clone(), created: p.created, points: VecDeque::new() };
            let track = self.tracks.entry(p.pid).or_insert_with(fresh);
            if track.name != p.name || track.created != p.created {
                // the id was reused (also by a new run of the same program): start over
                *track = fresh();
            }
            track.points.push_back((t, p.commit));
            while track.points.front().is_some_and(|(at, _)| t.saturating_sub(*at) > WINDOW_SECS) {
                track.points.pop_front();
            }
        }
        self.tracks.retain(|pid, _| alive.contains(pid));
    }

    /// Forget everything (the rule was switched off, the system slept).
    pub fn clear(&mut self) {
        self.tracks.clear();
    }

    /// The programs that grew steadily over the window, the most first; of several processes of
    /// one program (a browser) the one that grew the most.
    pub fn growers(&self) -> Vec<Grower> {
        let mut out: Vec<Grower> = self.tracks.iter().filter_map(|(pid, t)| steady_growth(&t.points).map(|(grown, now, secs)| Grower { pid: *pid, created: t.created, name: t.name.clone(), grown, now, secs })).collect();
        out.sort_by_key(|g| std::cmp::Reverse(g.grown));
        let mut names = std::collections::HashSet::new();
        out.retain(|g| names.insert(g.name.clone()));
        out
    }
}

/// (bytes grown, bytes now, seconds) when the samples rise steadily: at least an hour of history,
/// seven in ten steps up, and the latest value near the highest (a program that already gave its
/// memory back is not leaking).
fn steady_growth(points: &VecDeque<(u64, u64)>) -> Option<(u64, u64, u64)> {
    let (&(t0, first), &(t1, last)) = (points.front()?, points.back()?);
    if t1.saturating_sub(t0) < MIN_SPAN_SECS || last <= first {
        return None;
    }
    let steps = points.len() - 1;
    let ups = points.iter().zip(points.iter().skip(1)).filter(|((_, a), (_, b))| *b >= a + STEP_BYTES).count();
    let peak = points.iter().map(|(_, v)| *v).max()?;
    (ups * 10 >= steps * 7 && last * 10 >= peak * 9).then_some((last - first, last, t1 - t0))
}

#[cfg(test)]
mod tests {
    use super::*;

    const MB: u64 = 1024 * 1024;

    impl Growth {
        fn worst(&self) -> Option<Grower> {
            self.growers().into_iter().next()
        }
    }

    fn entry(pid: u32, name: &str, commit: u64) -> Entry {
        Entry { pid, name: name.into(), commit, created: 0 }
    }

    #[test]
    fn steady_growth_over_an_hour_is_reported() {
        let mut g = Growth::default();
        // 200 MB every 10 minutes for an hour; a busy but stable program next to it
        for i in 0..=6u64 {
            g.observe(&[entry(10, "leaky.exe", 500 * MB + i * 200 * MB), entry(20, "busy.exe", 900 * MB + (i % 2) * 300 * MB)], i * STEP_SECS);
        }
        let w = g.worst().unwrap();
        assert_eq!((w.name.as_str(), w.grown, w.now, w.secs), ("leaky.exe", 1200 * MB, 1700 * MB, 3600));
    }

    #[test]
    fn every_growing_program_is_reported_once() {
        let mut g = Growth::default();
        for i in 0..=6u64 {
            g.observe(&[entry(10, "leaky.exe", i * 200 * MB), entry(20, "browser.exe", i * 300 * MB), entry(21, "browser.exe", i * 400 * MB)], i * STEP_SECS);
        }
        let got: Vec<(u32, String)> = g.growers().into_iter().map(|g| (g.pid, g.name)).collect();
        assert_eq!(got, vec![(21, "browser.exe".into()), (10, "leaky.exe".into())]);
    }

    #[test]
    fn short_history_jumps_and_give_backs_are_not_leaks() {
        let mut g = Growth::default();
        for i in 0..=5u64 {
            g.observe(&[entry(10, "a.exe", 100 * MB + i * 300 * MB)], i * STEP_SECS);
        }
        assert_eq!(g.worst(), None, "50 minutes is not enough history");
        // one big jump, then flat: mostly no growth steps
        let mut g = Growth::default();
        for i in 0..=8u64 {
            g.observe(&[entry(10, "b.exe", if i < 1 { 100 * MB } else { 2000 * MB })], i * STEP_SECS);
        }
        assert_eq!(g.worst(), None);
        // grew, then released most of it
        let mut g = Growth::default();
        for i in 0..=8u64 {
            g.observe(&[entry(10, "c.exe", if i < 8 { 100 * MB + i * 200 * MB } else { 600 * MB })], i * STEP_SECS);
        }
        assert_eq!(g.worst(), None);
    }

    #[test]
    fn reused_ids_and_exited_programs_start_over() {
        let mut g = Growth::default();
        for i in 0..=6u64 {
            g.observe(&[entry(10, "a.exe", 100 * MB + i * 200 * MB)], i * STEP_SECS);
        }
        assert!(g.worst().is_some());
        g.observe(&[entry(10, "other.exe", 50 * MB)], 7 * STEP_SECS);
        assert_eq!(g.worst(), None);
        // a new run of the same program got the id: its memory is not growth of the old one
        let mut g = Growth::default();
        for i in 0..=6u64 {
            g.observe(&[entry(10, "a.exe", 100 * MB + i * 200 * MB)], i * STEP_SECS);
        }
        g.observe(&[Entry { created: 5, ..entry(10, "a.exe", 1500 * MB) }], 7 * STEP_SECS);
        assert_eq!(g.worst(), None);
        g.observe(&[], 8 * STEP_SECS);
        assert!(g.tracks.is_empty());
    }

    #[test]
    fn old_samples_leave_the_window() {
        let mut g = Growth::default();
        for i in 0..=48u64 {
            g.observe(&[entry(10, "a.exe", 100 * MB + i * 10 * MB)], i * STEP_SECS);
        }
        let w = g.worst().unwrap();
        assert_eq!(w.secs, WINDOW_SECS);
        assert_eq!(w.grown, 36 * 10 * MB);
    }
}
