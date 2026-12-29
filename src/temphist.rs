//! Temperatures over days: CPU, GPU and drives in steps of ten minutes for two weeks, of an hour
//! for two months and of a day for years. Kept in %APPDATA%\GimboStats\temperatures.csv; nothing
//! leaves the machine.

use crate::metrics::MetricsData;
use crate::traffic::Day;
use std::collections::BTreeMap;
use std::sync::Mutex;
use std::time::Instant;

/// Minutes since 1970-01-01 in local time.
pub type Minute = i32;
pub const DAY: Minute = 1440;

/// The steps kept, coarser and longer: (minutes per step, days kept, letter in the file).
const STEPS: [(Minute, Day, char); 3] = [(10, 14, 'f'), (60, 62, 'h'), (DAY, 3660, 'd')];
/// A sample is taken this often, whatever the update interval.
const EVERY_SECS: u64 = 10;
/// The file is written this often (and when the program ends or the PC sleeps).
const SAVE_EVERY_SECS: u64 = 1800;

/// What was measured within one step.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Cell {
    pub min: f32,
    pub max: f32,
    pub avg: f32,
    pub n: u32,
}

impl Cell {
    fn add(&mut self, o: Cell) {
        let n = self.n.saturating_add(o.n);
        self.avg = ((self.avg as f64 * self.n as f64 + o.avg as f64 * o.n as f64) / n.max(1) as f64) as f32;
        self.min = self.min.min(o.min);
        self.max = self.max.max(o.max);
        self.n = n;
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Store {
    /// "cpu", "gpu" or a drive's name; the cells hold the index
    pub series: Vec<String>,
    steps: [BTreeMap<(i32, u16), Cell>; 3],
}

impl Store {
    pub fn add(&mut self, at: Minute, id: &str, v: f32) {
        let s = self.index_of(id);
        for (map, (len, ..)) in self.steps.iter_mut().zip(STEPS) {
            put(map, (at.div_euclid(len), s), Cell { min: v, max: v, avg: v, n: 1 });
        }
    }

    fn index_of(&mut self, id: &str) -> u16 {
        let i = self.series.iter().position(|s| s == id).unwrap_or_else(|| {
            self.series.push(id.to_string());
            self.series.len() - 1
        });
        i as u16
    }

    /// The step (its minutes) the span is shown in: the finest that still has it and gives no
    /// more points than a chart can show.
    pub fn step_for(from: Minute, to: Minute, now: Minute) -> Minute {
        let fits = |&&(len, days, _): &&(Minute, Day, char)| (to - from) / len <= 800 && from.div_euclid(DAY) > now.div_euclid(DAY) - days;
        STEPS.iter().find(fits).map_or(DAY, |s| s.0)
    }

    /// The cells of one series in from..to, in steps of `step` minutes: (start of the step, cell).
    pub fn cells(&self, id: &str, from: Minute, to: Minute, step: Minute) -> Vec<(Minute, Cell)> {
        let (Some(k), Some(s)) = (STEPS.iter().position(|x| x.0 == step), self.series.iter().position(|x| x == id)) else { return Vec::new() };
        let range = (from.div_euclid(step), 0)..(to.div_euclid(step) + i32::from(to.rem_euclid(step) > 0), 0);
        if range.start >= range.end {
            return Vec::new();
        }
        self.steps[k].range(range).filter(|((_, i), _)| *i as usize == s).map(|((slot, _), c)| (slot * step, *c)).collect()
    }

    /// The first day recorded.
    pub fn since(&self) -> Option<Day> {
        self.steps[2].keys().next().map(|k| k.0)
    }

    fn prune(&mut self, today: Day) {
        for (map, (len, days, _)) in self.steps.iter_mut().zip(STEPS) {
            // (what lies ahead stays: rather the clock is behind now than the records were wrong)
            map.retain(|k, _| k.0 >= (today - days + 1) * (DAY / len));
        }
    }

    fn merge(&mut self, other: &Store) {
        for (k, map) in other.steps.iter().enumerate() {
            for (&(slot, s), &c) in map {
                let Some(id) = other.series.get(s as usize) else { continue };
                let i = self.index_of(id);
                put(&mut self.steps[k], (slot, i), c);
            }
        }
    }

    fn to_text(&self) -> String {
        let mut out = String::from("v,1\n");
        for (i, id) in self.series.iter().enumerate() {
            out.push_str(&format!("s,{i},{}\n", id.replace(['\r', '\n'], " ")));
        }
        for (map, (_, _, letter)) in self.steps.iter().zip(STEPS) {
            for ((slot, s), c) in map {
                out.push_str(&format!("{letter},{slot},{s},{:.1},{:.1},{:.2},{}\n", c.min, c.max, c.avg, c.n));
            }
        }
        out
    }

    /// A line that makes no sense costs only itself.
    fn parse(text: &str) -> Store {
        let mut st = Store::default();
        // number in the file -> number here
        let mut ids: BTreeMap<u16, u16> = BTreeMap::new();
        for line in text.lines() {
            let Some((kind, rest)) = line.split_once(',') else { continue };
            if kind == "s" {
                if let Some((i, id)) = rest.split_once(',').and_then(|(i, id)| Some((i.parse().ok()?, id))) {
                    ids.insert(i, st.index_of(id));
                }
                continue;
            }
            let Some(k) = STEPS.iter().position(|s| kind.len() == 1 && kind.starts_with(s.2)) else { continue };
            let v: Vec<&str> = rest.split(',').collect();
            let cell = || {
                let f = |i: usize| v.get(i)?.parse::<f32>().ok().filter(|t| (-50.0..200.0).contains(t));
                let (slot, s) = (v.first()?.parse().ok()?, *ids.get(&v.get(1)?.parse().ok()?)?);
                Some(((slot, s), Cell { min: f(2)?, max: f(3)?, avg: f(4)?, n: v.get(5)?.parse().ok().filter(|n| *n > 0)? }))
            };
            if let Some((key, c)) = cell() {
                put(&mut st.steps[k], key, c);
            }
        }
        st
    }
}

fn put(map: &mut BTreeMap<(i32, u16), Cell>, key: (i32, u16), c: Cell) {
    map.entry(key).and_modify(|e| e.add(c)).or_insert(c);
}

struct Shared {
    store: Store,
    /// the file was locked at the start: read again before it is written
    unread: bool,
    /// the last write failed: the next one comes soon
    failed: bool,
    /// cleared: the version before must go too, once the file is written
    wipe: bool,
    dirty: bool,
    saved: Instant,
}

impl Shared {
    /// The text for the file; `earlier`: what is in it, when it was not read at the start. None
    /// while it still cannot be read.
    fn to_write(&mut self, earlier: Option<Store>, today: Day) -> Option<String> {
        self.saved = Instant::now();
        if self.unread {
            let mut st = earlier?;
            st.merge(&self.store);
            self.store = st;
            self.unread = false;
        }
        self.store.prune(today);
        self.dirty = false;
        Some(self.store.to_text())
    }
}

static SHARED: Mutex<Option<Shared>> = Mutex::new(None);

fn path() -> std::path::PathBuf {
    crate::util::config_dir().join("temperatures.csv")
}

/// None while the file is locked.
fn load() -> Option<Store> {
    match crate::safefile::read(&path(), |t| t.starts_with("v,")) {
        Ok(text) => Some(text.map(|t| Store::parse(&t)).unwrap_or_default()),
        Err(e) => {
            crate::log!("temperatures: could not read temperatures.csv: {e}");
            None
        }
    }
}

fn shared<R>(f: impl FnOnce(&mut Shared) -> R) -> R {
    let mut g = SHARED.lock().unwrap_or_else(|e| e.into_inner());
    f(g.get_or_insert_with(|| {
        let st = load();
        Shared { unread: st.is_none(), failed: false, wipe: false, store: st.unwrap_or_default(), dirty: false, saved: Instant::now() }
    }))
}

pub fn with<R>(f: impl FnOnce(&Store) -> R) -> R {
    shared(|sh| f(&sh.store))
}

pub fn now() -> Minute {
    let (day, minute) = crate::util::now_stamp();
    day * DAY + minute as Minute
}

/// Take the temperatures of this sample in (every ten seconds).
pub fn record(m: &MetricsData) {
    static AT: Mutex<Option<Instant>> = Mutex::new(None);
    {
        let mut at = AT.lock().unwrap_or_else(|e| e.into_inner());
        if at.is_some_and(|t| t.elapsed().as_secs() < EVERY_SECS) {
            return;
        }
        *at = Some(Instant::now());
    }
    let ok = |v: &f32| crate::metrics::sensorview::temp_ok(*v);
    let mut found: Vec<(&str, f32)> = Vec::new();
    found.extend(m.cpu_temp.filter(ok).map(|v| ("cpu", v)));
    found.extend(m.gpu_temp.filter(ok).map(|v| ("gpu", v)));
    found.extend(m.disks.iter().filter_map(|d| Some((d.key.as_str(), m.disk_temp(d).filter(ok)?))));
    if found.is_empty() {
        return;
    }
    let at = now();
    shared(|sh| {
        for (id, v) in found {
            sh.store.add(at, id, v);
        }
        sh.dirty = true;
    });
}

pub fn save_if_due() {
    save_inner(false);
}

/// Write the file now if anything changed (exit, suspend).
pub fn save() {
    save_inner(true);
}

fn save_inner(force: bool) {
    // one writer at a time, in order (the saving thread, and exit or suspend on the UI thread)
    static WRITE: Mutex<()> = Mutex::new(());
    let _writing = WRITE.lock().unwrap_or_else(|e| e.into_inner());
    let due = |sh: &Shared| sh.dirty && (force || sh.saved.elapsed().as_secs() >= if sh.unread || sh.failed { 60 } else { SAVE_EVERY_SECS });
    // (never the first use: that would read the file here)
    let (due, unread) = SHARED.lock().ok().and_then(|g| g.as_ref().map(|sh| (due(sh), sh.unread))).unwrap_or_default();
    if !due {
        return;
    }
    let earlier = if unread { load() } else { None };
    // (cleared while this one writes: the next write sees to the version before)
    let (text, wipe) = shared(|sh| (sh.to_write(earlier, crate::traffic::now_local().0), std::mem::take(&mut sh.wipe)));
    let Some(text) = text else { return };
    let written = crate::safefile::write(&path(), &text);
    if let Err(e) = &written {
        crate::log!("temperatures: could not write temperatures.csv: {e}");
    }
    shared(|sh| {
        sh.failed = written.is_err();
        sh.dirty |= sh.failed;
        sh.wipe |= sh.failed && wipe;
        if !sh.failed && wipe {
            let _ = std::fs::remove_file(path().with_extension("csv.bak"));
        }
    });
}

/// Forget everything recorded, on the disk too.
pub fn clear() {
    shared(|sh| {
        sh.store = Store::default();
        sh.unread = false;
        (sh.dirty, sh.wipe) = (true, true);
    });
    save();
}

#[cfg(test)]
mod tests {
    use super::*;

    const D: Minute = 20_000 * DAY;

    #[test]
    fn samples_become_steps_with_lowest_average_and_highest() {
        let mut st = Store::default();
        for (at, v) in [(0, 40.0), (3, 50.0), (9, 60.0), (10, 80.0)] {
            st.add(D + at, "cpu", v);
        }
        st.add(D, "gpu", 30.0);
        let fine = st.cells("cpu", D, D + DAY, 10);
        assert_eq!(fine.len(), 2);
        assert_eq!((fine[0].0, fine[0].1), (D, Cell { min: 40.0, max: 60.0, avg: 50.0, n: 3 }));
        let day = st.cells("cpu", D, D + DAY, DAY);
        assert_eq!((day.len(), day[0].1.max, day[0].1.n), (1, 80.0, 4));
        assert!((day[0].1.avg - 57.5).abs() < 0.01);
        // a span that ends within a step has that step; an empty one nothing
        assert_eq!(st.cells("cpu", D, D + 11, 10).len(), 2);
        assert_eq!(st.cells("cpu", D + 5, D + 5, DAY).len(), 1);
        assert!(st.cells("ssd", D, D + DAY, 10).is_empty());
        assert_eq!(st.since(), Some(20_000));
    }

    #[test]
    fn a_file_read_late_is_added_to_not_replaced() {
        let (mut old, mut new) = (Store::default(), Store::default());
        old.add(D - DAY, "cpu", 41.0);
        new.add(D, "cpu", 52.0);
        let mut sh = Shared { store: new, unread: true, failed: false, wipe: false, dirty: true, saved: Instant::now() };
        // the drive is not there yet: nothing is written, nothing lost
        assert_eq!(sh.to_write(None, 20_000), None);
        assert!(sh.unread && sh.dirty);
        let text = sh.to_write(Some(old), 20_000).unwrap();
        let days: Vec<f32> = Store::parse(&text).cells("cpu", D - DAY, D + DAY, DAY).iter().map(|c| c.1.max).collect();
        assert_eq!(days, [41.0, 52.0]);
        assert!(!sh.unread && !sh.dirty);
    }

    #[test]
    fn the_file_brings_everything_back() {
        let mut st = Store::default();
        st.add(D, "cpu", 41.5);
        st.add(D + 700, "Samsung SSD, 990 PRO", 39.0);
        assert_eq!(Store::parse(&st.to_text()), st);
        let broken = format!("{}f,1,9,1,2,3,4\nf,x\nd,5,0,nan,1,1,1\nz,1,2\n", st.to_text());
        assert_eq!(Store::parse(&broken), st);
    }

    #[test]
    fn old_steps_go_but_their_days_stay() {
        let mut st = Store::default();
        st.add(D, "cpu", 50.0);
        st.prune(20_000 + 13);
        assert_eq!(st.cells("cpu", D, D + DAY, 10).len(), 1);
        st.prune(20_000 + 14);
        assert!(st.cells("cpu", D, D + DAY, 10).is_empty());
        assert_eq!(st.cells("cpu", D, D + DAY, 60).len(), 1);
        st.prune(20_000 + 400);
        assert!(st.cells("cpu", D, D + DAY, 60).is_empty());
        assert_eq!(st.cells("cpu", D, D + DAY, DAY).len(), 1);
        // a clock set back, by years or a month, must not cost the records
        (1..100).for_each(|day| st.add(D + day * DAY, "cpu", 50.0));
        for today in [16_000, 20_070] {
            st.prune(today);
            assert_eq!(st.cells("cpu", D, D + 100 * DAY, DAY).len(), 100);
        }
    }

    #[test]
    fn the_step_follows_the_span_and_its_age() {
        let now = D + 600;
        assert_eq!(Store::step_for(D, D + DAY, now), 10);
        assert_eq!(Store::step_for(D - 6 * DAY, D + DAY, now), 60);
        assert_eq!(Store::step_for(D - 20 * DAY, D - 19 * DAY, now), 60);
        assert_eq!(Store::step_for(D - 364 * DAY, D + DAY, now), DAY);
        assert_eq!(Store::step_for(D - 100 * DAY, D - 99 * DAY, now), DAY);
    }

    #[test]
    fn a_file_read_late_is_added_to() {
        let (mut file, mut run) = (Store::default(), Store::default());
        file.add(D, "gpu", 60.0);
        file.add(D, "cpu", 40.0);
        run.add(D + 1, "cpu", 50.0);
        file.merge(&run);
        let c = file.cells("cpu", D, D + DAY, 10)[0].1;
        assert_eq!((c.avg, c.n), (45.0, 2));
        assert_eq!(file.cells("gpu", D, D + DAY, 10)[0].1.n, 1);
    }
}
