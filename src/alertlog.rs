//! The last alerts, for the list in the settings: %APPDATA%\GimboStats\alerts.csv.

use crate::alerts::{Fired, Metric};
use crate::i18n::{t, tf};
use crate::traffic::Day;
use std::sync::Mutex;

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

/// Newest first. None: not read yet, or the file is locked (read again with the next use).
static LIST: Mutex<Option<Vec<Entry>>> = Mutex::new(None);

fn path() -> std::path::PathBuf {
    crate::util::config_dir().join("alerts.csv")
}

fn parse(text: &str) -> Vec<Entry> {
    text.lines().skip(1).filter_map(Entry::parse).take(KEPT).collect()
}

fn with<R>(f: impl FnOnce(&mut Option<Vec<Entry>>) -> R) -> R {
    let mut g = LIST.lock().unwrap_or_else(|e| e.into_inner());
    if g.is_none() {
        *g = match crate::safefile::read(&path(), |t| t.starts_with("v,")) {
            Ok(text) => Some(text.map(|t| parse(&t)).unwrap_or_default()),
            Err(e) => {
                crate::log!("alerts: could not read alerts.csv: {e}");
                None
            }
        };
    }
    f(&mut g)
}

fn save(list: &[Entry]) {
    let mut text = String::from("v,1\n");
    for e in list {
        text.push_str(&e.line());
        text.push('\n');
    }
    if let Err(e) = crate::safefile::write(&path(), &text) {
        crate::log!("alerts: could not write alerts.csv: {e}");
    }
}

pub fn list() -> Vec<Entry> {
    with(|l| l.clone().unwrap_or_default())
}

pub fn add(e: Entry) {
    with(|l| {
        // (locked: this one is not listed, the others stay)
        let Some(list) = l else { return };
        list.insert(0, e);
        list.truncate(KEPT);
        save(list);
    });
}

pub fn clear() {
    with(|l| {
        if let Some(list) = l {
            list.clear();
            save(list);
        }
        // the version before would bring them back
        let _ = std::fs::remove_file(path().with_extension("csv.bak"));
    });
}

/// The same drive was reported in the same state within the last week: a drive stays as it is
/// for months, and a card at every start of Windows would only be clicked away.
pub fn told_lately(f: &Fired, today: Day) -> bool {
    f.rule.metric == Metric::DriveHealth && list().iter().any(|e| lately(e, f, today))
}

fn lately(e: &Entry, f: &Fired, today: Day) -> bool {
    let state = |v: f32| if v < 0.0 { v as i32 } else { 0 };
    e.metric == f.rule.metric && (0..7).contains(&(today - e.day)) && Some(&e.who) == f.who.as_ref() && state(e.value) == state(f.value)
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
        assert_eq!(parse(&text).len(), 2);
    }

    #[test]
    fn a_drive_is_reported_once_a_week_until_it_gets_worse() {
        let e = Entry::new(&fired(Metric::DriveHealth, CAUTION, "SSD A"), "SSD A".into(), (100, 0));
        assert!(lately(&e, &fired(Metric::DriveHealth, CAUTION, "SSD A"), 106));
        assert!(!lately(&e, &fired(Metric::DriveHealth, CAUTION, "SSD A"), 107));
        assert!(!lately(&e, &fired(Metric::DriveHealth, BAD, "SSD A"), 101));
        assert!(!lately(&e, &fired(Metric::DriveHealth, CAUTION, "SSD B"), 101));
        // a clock set back does not silence it
        assert!(!lately(&e, &fired(Metric::DriveHealth, CAUTION, "SSD A"), 99));
    }
}
