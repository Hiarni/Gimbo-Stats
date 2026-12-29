//! The last alerts, for the list in the settings: %APPDATA%\GimboStats\alerts.csv.

use crate::alerts::{Fired, Metric};
use crate::i18n::{t, tf};
use crate::traffic::Day;
use std::path::Path;
use std::sync::Mutex;
use std::time::Instant;

/// Alerts kept; the oldest make room.
const KEPT: usize = 50;

#[derive(Clone, Debug, PartialEq)]
pub struct Entry {
    pub day: Day,
    /// minute of the day
    pub minute: u32,
    pub metric: Metric,
    pub above: bool,
    pub threshold: f32,
    pub value: f32,
    /// the program, drive or fan it was about; may be empty
    pub who: String,
}

impl Entry {
    pub fn new(f: &Fired, who: String, (day, minute): (Day, u32)) -> Entry {
        Entry { day, minute, metric: f.rule.metric, above: f.rule.above, threshold: f.rule.threshold, value: f.value, who }
    }

    /// "GPU temperature above 80 °C"
    pub fn title(&self) -> String {
        let (metric, limit) = (t(self.metric.key()), self.metric.format(self.threshold));
        let key = match self.metric {
            Metric::DriveHealth | Metric::FanStopped => return metric,
            Metric::BatteryCharged => "alerts.log_charged",
            m if m.is_capture() => "alerts.log_capture",
            _ if self.above => "alerts.log_above",
            _ => "alerts.log_below",
        };
        tf(key, &[("metric", &metric), ("limit", &limit)])
    }

    /// "today 21:42", "yesterday 09:15", "04.12.2026 14:05"
    pub fn when(&self, today: Day) -> String {
        let time = crate::util::clock_text(self.minute);
        match today - self.day {
            0 => tf("alerts.today", &[("time", &time)]),
            1 => tf("alerts.yesterday", &[("time", &time)]),
            _ => format!("{} {time}", crate::traffic::date_text(self.day)),
        }
    }

    fn line(&self) -> String {
        let metric = toml::Value::try_from(self.metric).ok().and_then(|v| v.as_str().map(str::to_string)).unwrap_or_default();
        // (last, so a comma in a name does no harm)
        let who = self.who.replace(['\r', '\n'], " ");
        format!("{},{},{metric},{},{},{},{who}", crate::traffic::iso(self.day), self.minute, u8::from(self.above), self.threshold, self.value)
    }

    fn parse(line: &str) -> Option<Entry> {
        let mut it = line.splitn(7, ',');
        Some(Entry {
            day: crate::traffic::parse_iso(it.next()?)?,
            minute: it.next()?.parse().ok().filter(|m| *m < 1440)?,
            metric: toml::Value::String(it.next()?.into()).try_into().ok()?,
            above: it.next()? == "1",
            threshold: it.next()?.parse().ok().filter(|v: &f32| v.is_finite())?,
            value: it.next()?.parse().ok().filter(|v: &f32| v.is_finite())?,
            who: it.next()?.to_string(),
        })
    }
}

/// What alerts.csv holds.
#[derive(Debug, Default, PartialEq)]
struct Log {
    /// newest first
    list: Vec<Entry>,
    /// the drives reported within the last week and their state: apart from the list, which can
    /// be cleared and has only so much room
    told: Vec<(Day, i32, String)>,
    /// not on the disk yet (the file was locked): written again by `save_if_due`
    dirty: bool,
    /// when that failed last: the next try comes a minute later
    failed: Option<Instant>,
    /// cleared: the version before must go too, or it could bring the list back
    wipe: bool,
}

impl Log {
    fn add(&mut self, e: Entry) {
        if e.metric == Metric::DriveHealth {
            self.told.retain(|t| (0..7).contains(&(e.day - t.0)) && !(t.1 == state(e.value) && t.2 == e.who));
            self.told.push((e.day, state(e.value), e.who.clone()));
        }
        self.list.insert(0, e);
        self.list.truncate(KEPT);
        self.dirty = true;
    }

    fn told(&self, who: &str, value: f32, today: Day) -> bool {
        self.told.iter().any(|t| (0..7).contains(&(today - t.0)) && t.1 == state(value) && t.2 == who)
    }

    fn to_text(&self) -> String {
        let mut text = String::from("v,1\n");
        for e in &self.list {
            text.push_str(&e.line());
            text.push('\n');
        }
        for (day, state, who) in &self.told {
            text.push_str(&format!("t,{},{state},{}\n", crate::traffic::iso(*day), who.replace(['\r', '\n'], " ")));
        }
        text
    }

    fn parse(text: &str) -> Log {
        let told = |l: &str| {
            let mut it = l.strip_prefix("t,")?.splitn(3, ',');
            Some((crate::traffic::parse_iso(it.next()?)?, it.next()?.parse().ok()?, it.next()?.to_string()))
        };
        Log { list: text.lines().skip(1).filter_map(Entry::parse).take(KEPT).collect(), told: text.lines().filter_map(told).collect(), ..Default::default() }
    }

    fn save(&mut self, p: &Path) {
        if let Err(e) = crate::safefile::write(p, &self.to_text()) {
            if self.failed.replace(Instant::now()).is_none() {
                crate::log!("alerts: could not write alerts.csv: {e}");
            }
            return;
        }
        (self.dirty, self.failed) = (false, None);
        if std::mem::take(&mut self.wipe) {
            let _ = std::fs::remove_file(p.with_extension("csv.bak"));
        }
    }
}

/// None: not read yet, or the file is locked (read again with the next use).
static LOG: Mutex<Option<Log>> = Mutex::new(None);

fn path() -> std::path::PathBuf {
    crate::util::config_dir().join("alerts.csv")
}

fn with<R>(f: impl FnOnce(&mut Option<Log>) -> R) -> R {
    let mut g = LOG.lock().unwrap_or_else(|e| e.into_inner());
    if g.is_none() {
        *g = match crate::safefile::read(&path(), |t| t.starts_with("v,")) {
            Ok(text) => Some(text.map(|t| Log::parse(&t)).unwrap_or_default()),
            Err(e) => {
                // (asked for with every drawing of the page)
                static TOLD: std::sync::Once = std::sync::Once::new();
                TOLD.call_once(|| crate::log!("alerts: could not read alerts.csv: {e}"));
                None
            }
        };
    }
    f(&mut g)
}

pub fn list() -> Vec<Entry> {
    with(|l| l.as_ref().map(|l| l.list.clone()).unwrap_or_default())
}

pub fn add(e: Entry) {
    with(|l| {
        // (locked: this one is not listed, the others stay)
        let Some(log) = l else { return };
        log.add(e);
        log.save(&path());
    });
}

pub fn clear() {
    with(|l| {
        let log = l.get_or_insert_with(Log::default);
        log.list.clear();
        (log.dirty, log.wipe) = (true, true);
        log.save(&path());
    });
}

/// Again what could not be written, a minute after the last try; `now`: at once (at the end).
pub fn save_if_due(now: bool) {
    let due = |l: &Log| l.dirty && (now || l.failed.is_none_or(|t| t.elapsed().as_secs() >= 60));
    if let Some(log) = LOG.lock().unwrap_or_else(|e| e.into_inner()).as_mut().filter(|l| due(l)) {
        log.save(&path());
    }
}

/// The same drive was reported in the same state within the last week: a drive stays as it is
/// for months, and a card at every start of Windows would only be clicked away.
pub fn told_lately(f: &Fired, today: Day) -> bool {
    f.rule.metric == Metric::DriveHealth && with(|l| l.as_ref().is_some_and(|l| l.told(f.who.as_deref().unwrap_or_default(), f.value, today)))
}

/// Caution and bad; all the values of wear are one.
fn state(v: f32) -> i32 {
    if v < 0.0 { v as i32 } else { 0 }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::alerts::{Rule, BAD, CAUTION};

    fn fired(metric: Metric, value: f32, who: &str) -> Fired {
        Fired { rule: Rule { enabled: true, metric, above: metric != Metric::DriveHealth, threshold: 10.0, ..Default::default() }, value, held: 0.0, who: Some(who.into()) }
    }

    #[test]
    fn entries_survive_the_file() {
        let e = Entry::new(&fired(Metric::GpuTemp, 83.5, "a, b.exe"), "a, b.exe".into(), (20_000, 1302));
        assert_eq!(Entry::parse(&e.line()), Some(e.clone()));
        // one line of a newer version or half a line costs only itself
        let text = format!("v,1\n{}\n2026-12-01,5,time_travel,1,2,3,x\n2026-12-0\n{}\n", e.line(), e.line());
        assert_eq!(Log::parse(&text).list.len(), 2);
    }

    #[test]
    fn a_list_cleared_while_the_file_is_locked_goes_with_the_next_try() {
        use std::os::windows::fs::OpenOptionsExt;
        let p = std::env::temp_dir().join(format!("gs-alerts-{}", std::process::id())).join("alerts.csv");
        let bak = p.with_extension("csv.bak");
        let mut log = Log::default();
        for i in 0..2 {
            log.add(Entry::new(&fired(Metric::GpuTemp, 90.0, ""), String::new(), (100, i)));
            log.save(&p);
        }
        assert!(!log.dirty && bak.exists());
        log.list.clear();
        (log.dirty, log.wipe) = (true, true);
        {
            let _held = std::fs::OpenOptions::new().read(true).share_mode(1).open(&p).unwrap();
            log.save(&p);
        }
        assert!(log.dirty && log.wipe && log.failed.is_some());
        assert_eq!(Log::parse(&std::fs::read_to_string(&p).unwrap()).list.len(), 2);
        log.save(&p);
        assert!(!log.dirty && !bak.exists());
        assert!(Log::parse(&std::fs::read_to_string(&p).unwrap()).list.is_empty());
        let _ = std::fs::remove_dir_all(p.parent().unwrap());
    }

    #[test]
    fn a_drive_is_reported_once_a_week_until_it_gets_worse() {
        let mut log = Log::default();
        log.add(Entry::new(&fired(Metric::DriveHealth, CAUTION, "SSD, A"), "SSD, A".into(), (100, 0)));
        // cleared, or pushed out by others: still known, after a restart too
        log.list.clear();
        for i in 0..60 {
            log.add(Entry::new(&fired(Metric::GpuTemp, 90.0, ""), String::new(), (100, i)));
        }
        let log = Log { dirty: true, ..Log::parse(&log.to_text()) };
        assert_eq!((log.list.len(), log.told.len()), (KEPT, 1));
        assert!(log.told("SSD, A", CAUTION, 106));
        assert!(!log.told("SSD, A", CAUTION, 107));
        assert!(!log.told("SSD, A", BAD, 101));
        assert!(!log.told("SSD B", CAUTION, 101));
        // a clock set back does not silence it
        assert!(!log.told("SSD, A", CAUTION, 99));
    }
}
