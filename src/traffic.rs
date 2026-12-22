//! All-time network traffic per hardware adapter, counted while Gimbo Stats runs (the adapters'
//! counters restart at every boot): per day for good, per hour for the last weeks. Kept in
//! %APPDATA%\GimboStats\traffic.csv; nothing leaves the machine.

use std::collections::BTreeMap;
use std::sync::Mutex;
use std::time::Instant;

/// Days since 1970-01-01 in local time.
pub type Day = i32;

/// Hours kept per hour (the "day" view and its navigation); older ones live on as days.
const HOURS_KEPT: i32 = 62;
/// How often the store is written while counting (the whole file each time; quitting, sleep and
/// logging off write at once, a crash or power cut loses at most this much).
const SAVE_EVERY_SECS: u64 = 600;

/// Day number of a civil date (proleptic Gregorian).
pub fn day_of(y: i32, m: u32, d: u32) -> Day {
    let y = if m <= 2 { y - 1 } else { y };
    let era = y.div_euclid(400);
    let yoe = y - era * 400;
    let mp = (m as i32 + 9) % 12;
    let doy = (153 * mp + 2) / 5 + d as i32 - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    era * 146_097 + doe - 719_468
}

/// (year, month 1-12, day 1-31) of a day number.
pub fn date_of(z: Day) -> (i32, u32, u32) {
    let z = z + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = (doy - (153 * mp + 2) / 5 + 1) as u32;
    let m = if mp < 10 { mp + 3 } else { mp - 9 } as u32;
    (yoe + era * 400 + if m <= 2 { 1 } else { 0 }, m, d)
}

/// 0 = Monday … 6 = Sunday.
pub fn weekday(d: Day) -> u32 {
    (d + 3).rem_euclid(7) as u32
}

pub fn days_in_month(y: i32, m: u32) -> u32 {
    let (ny, nm) = if m == 12 { (y + 1, 1) } else { (y, m + 1) };
    (day_of(ny, nm, 1) - day_of(y, m, 1)) as u32
}

pub fn month_start(d: Day) -> Day {
    let (y, m, _) = date_of(d);
    day_of(y, m, 1)
}

/// The same day `n` months later (clamped to the month's length).
pub fn add_months(d: Day, n: i32) -> Day {
    let (y, m, dd) = date_of(d);
    let idx = y * 12 + (m as i32 - 1) + n;
    let (ny, nm) = (idx.div_euclid(12), idx.rem_euclid(12) as u32 + 1);
    day_of(ny, nm, dd.min(days_in_month(ny, nm)))
}

/// Start of the billing period that holds `today` when it begins on day `start` (1-28) of a month.
pub fn cycle_start(today: Day, start: u32) -> Day {
    let (y, m, d) = date_of(today);
    let start = start.clamp(1, 28);
    if d >= start {
        day_of(y, m, start)
    } else {
        let p = add_months(day_of(y, m, 1), -1);
        let (py, pm, _) = date_of(p);
        day_of(py, pm, start)
    }
}

/// Today and the hour, local time.
pub fn now_local() -> (Day, u32, u32) {
    let t = unsafe { windows::Win32::System::SystemInformation::GetLocalTime() };
    (day_of(t.wYear as i32, t.wMonth as u32, t.wDay as u32), t.wHour as u32, t.wMinute as u32)
}

/// "2026-12-02"
pub fn iso(d: Day) -> String {
    let (y, m, dd) = date_of(d);
    format!("{y:04}-{m:02}-{dd:02}")
}

/// Name of month `m` (1..12) in the UI language; `short` gives the abbreviation.
pub fn month_name(m: u32, short: bool) -> String {
    let list = crate::i18n::t(if short { "traffic.months_short" } else { "traffic.months" });
    list.split(',').nth(m.saturating_sub(1) as usize).map(|s| s.trim().to_string()).unwrap_or_else(|| m.to_string())
}

/// A date as the UI language writes it ("traffic.date" names the order): "02.12.2026" (d.m.y),
/// "Dec 2, 2026" (mon d, y).
pub fn date_text(d: Day) -> String {
    let (y, m, dd) = date_of(d);
    match crate::i18n::t("traffic.date").as_str() {
        "d.m.y" => format!("{dd:02}.{m:02}.{y}"),
        _ => format!("{} {dd}, {y}", month_name(m, true)),
    }
}

fn parse_iso(s: &str) -> Option<Day> {
    let mut it = s.split('-');
    let y = it.next()?.parse().ok()?;
    let m: u32 = it.next()?.parse().ok()?;
    let d: u32 = it.next()?.parse().ok()?;
    if !(1..=12).contains(&m) || !(1..=31).contains(&d) {
        return None;
    }
    Some(day_of(y, m, d))
}

/// Bytes of one adapter in one bucket.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Cell {
    pub adapter: u16,
    pub rx: u64,
    pub tx: u64,
}

/// The highest rate seen and when (day, minute of the day).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Peak {
    pub bps: f64,
    pub day: Day,
    pub minute: u32,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Store {
    /// adapter names (the hardware name from the driver); a cell's `adapter` indexes this
    pub adapters: Vec<String>,
    pub days: BTreeMap<Day, Vec<Cell>>,
    /// key: day * 24 + hour
    pub hours: BTreeMap<i64, Vec<Cell>>,
    /// first day counted (shown as "since")
    pub since: Option<Day>,
    pub peak_rx: Peak,
    pub peak_tx: Peak,
    /// data-cap warning already given: (period start, 80 or 100)
    pub warned: (Day, u32),
    total: (u64, u64),
    /// seconds of samples dropped in a row as before "since" (not saved)
    skipped: f64,
}

fn add_cell(cells: &mut Vec<Cell>, adapter: u16, rx: u64, tx: u64) {
    match cells.iter_mut().find(|c| c.adapter == adapter) {
        Some(c) => {
            c.rx += rx;
            c.tx += tx;
        }
        None => cells.push(Cell { adapter, rx, tx }),
    }
}

impl Store {
    fn adapter_id(&mut self, name: &str) -> u16 {
        if let Some(i) = self.adapters.iter().position(|a| a == name) {
            return i as u16;
        }
        self.adapters.push(name.to_string());
        (self.adapters.len() - 1) as u16
    }

    /// A sample of `secs` at `day` before "since" is dropped: a clock set back for a moment (empty
    /// BIOS battery, before the time sync; a time zone change moves the day by one at most). After
    /// an hour of them the clock is right and "since" came from a clock that ran ahead.
    fn held_back(&mut self, day: Day, secs: f64) -> bool {
        if self.since.is_some_and(|s| day < s - 1) {
            // one long gap (a night asleep) is not an hour of a wrong clock
            self.skipped += secs.clamp(0.0, 5.0);
            if self.skipped < 3600.0 {
                return true;
            }
            self.since = Some(day);
        }
        self.skipped = 0.0;
        false
    }

    /// A sample of a day `held_back` let through.
    pub fn add(&mut self, day: Day, hour: u32, adapter: &str, rx: u64, tx: u64) {
        if rx == 0 && tx == 0 {
            return;
        }
        let id = self.adapter_id(adapter);
        add_cell(self.days.entry(day).or_default(), id, rx, tx);
        add_cell(self.hours.entry(day as i64 * 24 + hour as i64).or_default(), id, rx, tx);
        self.total.0 += rx;
        self.total.1 += tx;
        // only the first time: a clock briefly set to 2000 must not move "since" there for good
        if self.since.is_none() {
            self.since = Some(day);
        }
    }

    /// Note the current total rates (all adapters) for the records.
    pub fn rates(&mut self, day: Day, minute: u32, rx_bps: f64, tx_bps: f64) {
        if rx_bps > self.peak_rx.bps {
            self.peak_rx = Peak { bps: rx_bps, day, minute };
        }
        if tx_bps > self.peak_tx.bps {
            self.peak_tx = Peak { bps: tx_bps, day, minute };
        }
    }

    pub fn total(&self) -> (u64, u64) {
        self.total
    }

    fn recount(&mut self) {
        self.total = self.days.values().flatten().fold((0, 0), |a, c| (a.0 + c.rx, a.1 + c.tx));
        if self.days.is_empty() {
            self.peak_rx = Peak::default();
            self.peak_tx = Peak::default();
        }
    }

    /// The data cap's period up to `today`: its first day, the bytes used in it and the mark
    /// reached (0, 80 or 100 %), as the warning and the statistics window show it.
    pub fn cap_use(&self, today: Day, gb: u32, start_day: u32) -> (Day, u64, u32) {
        let start = cycle_start(today, start_day);
        let (rx, tx) = self.sum(start, today, &|_| true);
        let (used, cap) = (rx + tx, cap_bytes(gb));
        let level = if used >= cap { 100 } else if used * 10 >= cap * 8 { 80 } else { 0 };
        (start, used, level)
    }

    /// Sum over `from..=to` of the adapters `keep` lets through.
    pub fn sum(&self, from: Day, to: Day, keep: &dyn Fn(u16) -> bool) -> (u64, u64) {
        // a period before the first day counted: nothing (BTreeMap::range would panic)
        if from > to {
            return (0, 0);
        }
        self.days.range(from..=to).flat_map(|(_, c)| c.iter()).filter(|c| keep(c.adapter)).fold((0, 0), |a, c| (a.0 + c.rx, a.1 + c.tx))
    }

    /// One entry per day of `from..=to` (empty days included).
    pub fn per_day(&self, from: Day, to: Day, keep: &dyn Fn(u16) -> bool) -> Vec<(Day, u64, u64)> {
        (from..=to)
            .map(|d| {
                let (rx, tx) = self.days.get(&d).map(|c| c.iter().filter(|c| keep(c.adapter)).fold((0, 0), |a, c| (a.0 + c.rx, a.1 + c.tx))).unwrap_or((0, 0));
                (d, rx, tx)
            })
            .collect()
    }

    /// The 24 hours of `day`; None when that day is older than the hours kept.
    pub fn per_hour(&self, day: Day, keep: &dyn Fn(u16) -> bool) -> Vec<(u32, u64, u64)> {
        (0..24u32)
            .map(|h| {
                let key = day as i64 * 24 + h as i64;
                let (rx, tx) = self.hours.get(&key).map(|c| c.iter().filter(|c| keep(c.adapter)).fold((0, 0), |a, c| (a.0 + c.rx, a.1 + c.tx))).unwrap_or((0, 0));
                (h, rx, tx)
            })
            .collect()
    }

    pub fn has_hours(&self, day: Day, today: Day) -> bool {
        day > today - HOURS_KEPT
    }

    /// One entry per month from the month of `from` to the month of `to`: (first day, rx, tx).
    pub fn per_month(&self, from: Day, to: Day, keep: &dyn Fn(u16) -> bool) -> Vec<(Day, u64, u64)> {
        let mut out = Vec::new();
        let mut m = month_start(from);
        while m <= to {
            let next = add_months(m, 1);
            let (rx, tx) = self.sum(m.max(from), (next - 1).min(to), keep);
            out.push((m, rx, tx));
            m = next;
        }
        out
    }

    /// Per adapter over `from..=to`, largest first by `amount` of (received, sent).
    pub fn per_adapter(&self, from: Day, to: Day, amount: &dyn Fn(u64, u64) -> u64) -> Vec<(u16, u64, u64)> {
        let mut out: Vec<(u16, u64, u64)> = Vec::new();
        if from > to {
            return out;
        }
        for c in self.days.range(from..=to).flat_map(|(_, c)| c.iter()) {
            match out.iter_mut().find(|e| e.0 == c.adapter) {
                Some(e) => {
                    e.1 += c.rx;
                    e.2 += c.tx;
                }
                None => out.push((c.adapter, c.rx, c.tx)),
            }
        }
        out.sort_by_key(|e| std::cmp::Reverse(amount(e.1, e.2)));
        out
    }

    /// The busiest day of `from..=to` by `amount` of (received, sent).
    pub fn top_day(&self, from: Day, to: Day, keep: &dyn Fn(u16) -> bool, amount: &dyn Fn(u64, u64) -> u64) -> Option<(Day, u64)> {
        self.per_day(from, to, keep).into_iter().map(|(d, rx, tx)| (d, amount(rx, tx))).filter(|e| e.1 > 0).max_by_key(|e| e.1)
    }

    /// Forget `from..=to`; everything when None.
    pub fn reset(&mut self, range: Option<(Day, Day)>) {
        match range {
            None => {
                let adapters = std::mem::take(&mut self.adapters);
                *self = Store { adapters, ..Store::default() };
            }
            Some((from, to)) => {
                // the data-cap warning stays: still past the mark it is not repeated, below it
                // the next crossing warns again (check_traffic_cap)
                self.days.retain(|d, _| *d < from || *d > to);
                self.hours.retain(|k, _| (k.div_euclid(24) as Day) < from || (k.div_euclid(24) as Day) > to);
                self.since = self.days.keys().next().copied();
                for p in [&mut self.peak_rx, &mut self.peak_tx] {
                    if p.day >= from && p.day <= to {
                        *p = Peak::default();
                    }
                }
            }
        }
        self.recount();
    }

    /// Add what `other` counted (adapters by name): the count of a session whose start could not
    /// read the file, put together with the file once it can be read.
    pub fn merge(&mut self, other: &Store) {
        let name = |c: &Cell| other.adapters.get(c.adapter as usize);
        // as in `add`: a day before the file's first one is a clock set back for a moment
        let floor = self.since.map_or(Day::MIN, |s| s - 1);
        for (d, cells) in other.days.range(floor..) {
            for c in cells {
                let Some(n) = name(c) else { continue };
                let id = self.adapter_id(n);
                add_cell(self.days.entry(*d).or_default(), id, c.rx, c.tx);
            }
        }
        for (h, cells) in other.hours.range(floor as i64 * 24..) {
            for c in cells {
                let Some(n) = name(c) else { continue };
                let id = self.adapter_id(n);
                add_cell(self.hours.entry(*h).or_default(), id, c.rx, c.tx);
            }
        }
        self.since = match (self.since, other.since) {
            (Some(a), Some(b)) => Some(if b >= floor { a.min(b) } else { a }),
            (a, b) => a.or(b),
        };
        for (mine, theirs) in [(&mut self.peak_rx, other.peak_rx), (&mut self.peak_tx, other.peak_tx)] {
            if theirs.bps > mine.bps {
                *mine = theirs;
            }
        }
        if other.warned > self.warned {
            self.warned = other.warned;
        }
        self.recount();
    }

    /// Drop the hours older than the ones kept. Not while none of the days before today would
    /// stay: a clock that ran a year ahead for a moment would take every real hour with it (a PC
    /// that was off that long drops them a day later).
    pub fn prune(&mut self, today: Day) {
        let oldest = (today - HOURS_KEPT + 1) as i64 * 24;
        if self.hours.range(oldest..today as i64 * 24).next().is_none() {
            return;
        }
        self.hours.retain(|k, _| *k >= oldest);
    }

    pub fn to_text(&self) -> String {
        let mut s = String::from("# Gimbo Stats network traffic, bytes per adapter (d = day, h = hour)\nv,1\n");
        if let Some(d) = self.since {
            s.push_str(&format!("since,{}\n", iso(d)));
        }
        for (name, p) in [("rx", &self.peak_rx), ("tx", &self.peak_tx)] {
            if p.bps > 0.0 {
                s.push_str(&format!("peak,{name},{:.0},{},{}\n", p.bps, iso(p.day), p.minute));
            }
        }
        if self.warned.1 > 0 {
            s.push_str(&format!("warned,{},{}\n", iso(self.warned.0), self.warned.1));
        }
        for (d, cells) in &self.days {
            for c in cells {
                s.push_str(&format!("d,{},{},{},{}\n", iso(*d), c.rx, c.tx, self.adapters[c.adapter as usize]));
            }
        }
        for (k, cells) in &self.hours {
            let (d, h) = (k.div_euclid(24) as Day, k.rem_euclid(24));
            for c in cells {
                s.push_str(&format!("h,{} {h:02},{},{},{}\n", iso(d), c.rx, c.tx, self.adapters[c.adapter as usize]));
            }
        }
        s
    }

    /// The store of a file; lines it does not understand are skipped.
    pub fn parse(text: &str) -> Store {
        let mut st = Store::default();
        for line in text.lines() {
            let f: Vec<&str> = line.splitn(5, ',').collect();
            match f.as_slice() {
                ["since", d] => st.since = parse_iso(d),
                ["peak", which, bps, d, minute] => {
                    if let (Ok(bps), Some(day), Ok(minute)) = (bps.parse::<f64>(), parse_iso(d), minute.parse::<u32>()) {
                        let p = Peak { bps, day, minute };
                        if *which == "rx" {
                            st.peak_rx = p;
                        } else {
                            st.peak_tx = p;
                        }
                    }
                }
                ["warned", d, level] => {
                    if let (Some(d), Ok(l)) = (parse_iso(d), level.parse()) {
                        st.warned = (d, l);
                    }
                }
                ["d", d, rx, tx, name] => {
                    if let (Some(d), Ok(rx), Ok(tx)) = (parse_iso(d), rx.parse::<u64>(), tx.parse::<u64>()) {
                        let id = st.adapter_id(name);
                        add_cell(st.days.entry(d).or_default(), id, rx, tx);
                    }
                }
                ["h", dh, rx, tx, name] => {
                    let Some((d, h)) = dh.split_once(' ') else { continue };
                    if let (Some(d), Ok(h), Ok(rx), Ok(tx)) = (parse_iso(d), h.parse::<u32>(), rx.parse::<u64>(), tx.parse::<u64>()) {
                        if h < 24 {
                            let id = st.adapter_id(name);
                            add_cell(st.hours.entry(d as i64 * 24 + h as i64).or_default(), id, rx, tx);
                        }
                    }
                }
                _ => {}
            }
        }
        if st.since.is_none() {
            st.since = st.days.keys().next().copied();
        }
        st.recount();
        st
    }

    /// The days of `from..=to` as CSV for a spreadsheet: one row per day and adapter.
    pub fn csv(&self, from: Day, to: Day, keep: &dyn Fn(u16) -> bool, sep: char, header: [&str; 4]) -> String {
        let mut s = header.join(&sep.to_string());
        s.push_str("\r\n");
        if from > to {
            return s;
        }
        for (d, cells) in self.days.range(from..=to) {
            for c in cells.iter().filter(|c| keep(c.adapter)) {
                // quoted, inner quotes doubled; a leading = + - @ kept as text, not run as a formula
                let raw = &self.adapters[c.adapter as usize];
                let lead = if raw.starts_with(['=', '+', '-', '@']) { "'" } else { "" };
                let name = format!("\"{lead}{}\"", raw.replace('"', "\"\""));
                s.push_str(&format!("{}{sep}{name}{sep}{}{sep}{}\r\n", iso(*d), c.rx, c.tx));
            }
        }
        s
    }
}

struct Shared {
    store: Store,
    dirty: bool,
    saved: Instant,
    /// write at the next chance instead of `SAVE_EVERY_SECS` after the last write (a reset, a warning)
    due: bool,
    /// traffic.csv is there but could not be read (locked by a backup or virus scanner): read again
    /// before the first write, with the count so far added to it
    unread: bool,
    /// resets made while `unread`: applied to the file's history before the count is added
    resets: Vec<Option<(Day, Day)>>,
    /// time and size of traffic.csv as last read or written here: another one was put there by
    /// someone else (a sync tool, a restored copy)
    stamp: Option<Stamp>,
}

type Stamp = (std::time::SystemTime, u64);
/// No traffic.csv when the program started: one there at the first write was put there since.
const MISSING: Stamp = (std::time::UNIX_EPOCH, u64::MAX);

fn stamp(p: &std::path::Path) -> Option<Stamp> {
    std::fs::metadata(p).ok().and_then(|m| Some((m.modified().ok()?, m.len())))
}

static SHARED: Mutex<Option<Shared>> = Mutex::new(None);

fn path() -> std::path::PathBuf {
    crate::util::config_dir().join("traffic.csv")
}

/// The store in a file; Ok(None) when there is no file. Text that is not UTF-8 (saved again by
/// an editor in the ANSI code page) costs only the odd character, not the file.
fn read_store(p: &std::path::Path) -> std::io::Result<Option<(Store, bool)>> {
    match std::fs::read(p) {
        Ok(b) => {
            let text = String::from_utf8_lossy(&b);
            // every write starts with the version line: a file without it was cut short (power
            // failure, disk full) or is not ours
            let whole = text.lines().any(|l| l.trim() == "v,1");
            Ok(Some((Store::parse(&text), whole)))
        }
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(None),
        Err(e) => Err(e),
    }
}

/// The store at start: traffic.csv, or the copy of the write before (traffic.csv.bak) when the
/// file is damaged; (store, unread).
fn load() -> (Store, bool) {
    load_from(&path())
}

fn load_from(p: &std::path::Path) -> (Store, bool) {
    let p = p.to_path_buf();
    match read_store(&p) {
        Ok(Some((st, true))) => (st, false),
        // the folder is not there (a drive not connected yet): the file may well exist
        Ok(None) if !p.parent().is_some_and(|d| d.is_dir()) => {
            crate::log!("traffic: the folder of traffic.csv is not reachable yet, counting on and adding to it later");
            (Store::default(), true)
        }
        // missing: deleted to start anew, or the program stopped between the two renames of a
        // write; then traffic.csv.tmp is the newest (flushed before), traffic.csv.bak older
        Ok(None) => {
            if let Ok(Some((tmp, true))) = read_store(&p.with_extension("csv.tmp")) {
                crate::log!("traffic: traffic.csv is missing, taken from traffic.csv.tmp (a write cut short)");
                return (tmp, false);
            }
            (Store::default(), false)
        }
        Ok(Some((damaged, false))) => {
            if let Ok(Some((bak, true))) = read_store(&p.with_extension("csv.bak")) {
                crate::log!("traffic: traffic.csv is damaged, taken from traffic.csv.bak");
                let _ = std::fs::copy(&p, p.with_extension("csv.bad"));
                return (bak, false);
            }
            (damaged, false)
        }
        Err(e) => {
            crate::log!("traffic: traffic.csv cannot be read yet ({e}), counting on and adding to it later");
            (Store::default(), true)
        }
    }
}

/// Run `f` on the store, loading it from the file on first use.
pub fn with<R>(f: impl FnOnce(&mut Store) -> R) -> R {
    shared(|sh| f(&mut sh.store))
}

fn shared<R>(f: impl FnOnce(&mut Shared) -> R) -> R {
    let mut g = SHARED.lock().unwrap_or_else(|e| e.into_inner());
    let sh = g.get_or_insert_with(|| {
        let (store, unread) = if cfg!(test) { (Store::default(), false) } else { load() };
        let stamp = if cfg!(test) || unread { None } else { Some(stamp(&path()).unwrap_or(MISSING)) };
        Shared { store, dirty: false, saved: Instant::now(), due: false, unread, resets: Vec::new(), stamp }
    });
    f(sh)
}

/// A change made through `with` that must reach the file soon (a warning given). The chores
/// thread writes it within 15 s; never here, on the UI thread (a busy disk would stall it).
pub fn changed() {
    if let Ok(mut g) = SHARED.lock() {
        if let Some(sh) = g.as_mut() {
            sh.dirty = true;
            sh.due = true;
        }
    }
}

/// A data cap in bytes: providers count 1 GB as 10^9 bytes, not 2^30.
pub fn cap_bytes(gb: u32) -> u64 {
    gb as u64 * 1_000_000_000
}

/// Bytes against a data cap, in the provider's GB: "93,4 GB".
pub fn cap_gb_text(bytes: u64) -> String {
    format!("{} GB", crate::util::format_decimal(bytes as f64 / 1e9, 1))
}

/// Forget the whole history (None) or the days of a range, also in a file not read yet.
pub fn reset(range: Option<(Day, Day)>) {
    // one lock: the chores thread cannot take the file over between the reset and the note
    shared(|sh| {
        sh.store.reset(range);
        if sh.unread {
            sh.resets.push(range);
        }
        sh.dirty = true;
        sh.due = true;
    });
}

/// One sample of the collector: the bytes per adapter since the last one, over `secs`.
pub fn record(deltas: &[(String, u64, u64)], secs: f64) {
    if deltas.is_empty() {
        return;
    }
    let (day, hour, minute) = now_local();
    with(|st| {
        if deltas.iter().any(|d| d.1 + d.2 > 0) && st.held_back(day, secs) {
            return;
        }
        let (mut rx, mut tx) = (0u64, 0u64);
        for (name, r, t) in deltas {
            st.add(day, hour, name, *r, *t);
            rx += r;
            tx += t;
        }
        if secs > 0.2 {
            st.rates(day, hour * 60 + minute, rx as f64 / secs, tx as f64 / secs);
        }
    });
    if let Ok(mut g) = SHARED.lock() {
        if let Some(sh) = g.as_mut() {
            sh.dirty |= deltas.iter().any(|d| d.1 + d.2 > 0);
        }
    }
}

/// Write the file when something changed and the last write is `SAVE_EVERY_SECS` ago.
pub fn save_if_due() {
    save_inner(false);
}

/// Write the file now if anything changed (exit, suspend).
pub fn save() {
    save_inner(true);
}

fn save_inner(force: bool) {
    if cfg!(test) {
        return;
    }
    // one writer at a time, in order (the chores thread, and exit or suspend on the UI thread)
    static WRITE: Mutex<()> = Mutex::new(());
    let _writing = WRITE.lock().unwrap_or_else(|e| e.into_inner());
    let p = path();
    // the file could not be read at start: read it now (outside the lock)
    let unread = SHARED.lock().ok().and_then(|g| g.as_ref().map(|sh| sh.unread && due(sh, force))).unwrap_or(false);
    // read as at start: a damaged file falls back to traffic.csv.bak (and is kept as .bad)
    let earlier = unread.then(|| load_from(&p));
    let text = {
        let Ok(mut g) = SHARED.lock() else { return };
        let Some(sh) = g.as_mut() else { return };
        if let Some(read) = earlier {
            take_in(sh, read);
        }
        let Some(text) = next_write(sh, force) else { return };
        (text, sh.stamp)
    };
    match write_file(&p, &text.0, text.1) {
        Ok(now) => {
            if let Ok(mut g) = SHARED.lock() {
                if let Some(sh) = g.as_mut() {
                    sh.stamp = now;
                }
            }
        }
        Err(e) => {
            crate::log!("traffic: could not write {}: {e}", p.display());
            // tried again later (or at exit), not forgotten until the next byte is counted
            if let Ok(mut g) = SHARED.lock() {
                if let Some(sh) = g.as_mut() {
                    sh.dirty = true;
                }
            }
        }
    }
}

/// Something to write now: a file locked at the start is tried again every minute (until then the
/// statistics and the data cap know only the count since the start).
fn due(sh: &Shared, force: bool) -> bool {
    sh.dirty && (force || sh.due || sh.saved.elapsed().as_secs() >= if sh.unread { 60 } else { SAVE_EVERY_SECS })
}

/// The file read again after it was locked at the start (`load_from`): the resets made meanwhile
/// go to its history, then the count so far is added. Still locked: the next try a minute from
/// now, not at every pass (15 s).
fn take_in(sh: &mut Shared, (mut st, locked): (Store, bool)) {
    if !sh.unread {
        return;
    }
    if locked {
        sh.saved = Instant::now();
        return;
    }
    for r in sh.resets.drain(..) {
        st.reset(r);
    }
    st.merge(&sh.store);
    sh.store = st;
    sh.unread = false;
    crate::log!("traffic: traffic.csv read, the count since the start added to it");
}

/// The text to write as traffic.csv, if due; never while the file was not read (it would be
/// replaced by the count since the start).
fn next_write(sh: &mut Shared, force: bool) -> Option<String> {
    if sh.unread || !due(sh, force) {
        return None;
    }
    sh.store.prune(now_local().0);
    sh.dirty = false;
    sh.due = false;
    sh.saved = Instant::now();
    Some(sh.store.to_text())
}

/// Write `text` as traffic.csv; `known`: the file as last read or written here. A file someone
/// else put there since (a sync tool, a restored copy) is kept as traffic.csv.bad first: adding
/// it up is no answer (an older copy of this one would count twice). Returns the new stamp.
fn write_file(p: &std::path::Path, text: &str, known: Option<Stamp>) -> std::io::Result<Option<Stamp>> {
    let tmp = p.with_extension("csv.tmp");
    let _ = std::fs::create_dir_all(p.parent().unwrap_or(std::path::Path::new(".")));
    // on the disk before it takes the place of the file (a power failure right after a rename
    // can leave a file of zeros otherwise); the write before stays as traffic.csv.bak
    let written = std::fs::File::create(&tmp).and_then(|mut f| {
        use std::io::Write;
        f.write_all(text.as_bytes())?;
        f.sync_all()
    });
    written.and_then(|_| {
        let now = stamp(p);
        if known.is_some() && now.is_some() && known != now {
            crate::log!("traffic: traffic.csv was changed by another program, kept as traffic.csv.bad");
            let _ = std::fs::copy(p, p.with_extension("csv.bad"));
        }
        put_in_place(&tmp, p)
    })
    .inspect_err(|_| {
        // only a write cut short between the two renames may leave it (`load_from` takes it when
        // traffic.csv is missing): not one that failed with the file still there
        if p.exists() {
            let _ = std::fs::remove_file(&tmp);
        }
    })?;
    Ok(stamp(p))
}

/// `tmp` takes the place of `p`, which stays as traffic.csv.bak. If it cannot, `p` comes back:
/// with traffic.csv missing, a next `tmp` cut short by a power failure would be read as the file.
fn put_in_place(tmp: &std::path::Path, p: &std::path::Path) -> std::io::Result<()> {
    let bak = p.with_extension("csv.bak");
    let moved = p.exists() && std::fs::rename(p, &bak).is_ok();
    std::fs::rename(tmp, p).inspect_err(|_| {
        if moved {
            let _ = std::fs::rename(&bak, p);
        }
    })
}

/// What the network popup shows.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Summary {
    pub today: (u64, u64),
    pub month: (u64, u64),
    pub total: (u64, u64),
    pub since: Option<Day>,
}

pub fn summary() -> Summary {
    let today = now_local().0;
    with(|st| Summary {
        today: st.sum(today, today, &|_| true),
        month: st.sum(month_start(today), today, &|_| true),
        total: st.total(),
        since: st.since,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn calendar_round_trips() {
        assert_eq!(day_of(1970, 1, 1), 0);
        assert_eq!(date_of(day_of(2026, 12, 2)), (2026, 12, 2));
        assert_eq!(date_of(day_of(2024, 2, 29)), (2024, 2, 29));
        // 2 December 2026 is a Wednesday
        assert_eq!(weekday(day_of(2026, 12, 2)), 2);
        assert_eq!(days_in_month(2024, 2), 29);
        assert_eq!(days_in_month(2026, 12), 31);
        assert_eq!(date_of(add_months(day_of(2026, 1, 31), 1)), (2026, 2, 28));
        assert_eq!(date_of(add_months(day_of(2026, 1, 15), -1)), (2025, 12, 15));
    }

    #[test]
    fn billing_period_starts_on_its_day() {
        assert_eq!(date_of(cycle_start(day_of(2026, 12, 2), 1)), (2026, 12, 1));
        assert_eq!(date_of(cycle_start(day_of(2026, 12, 2), 15)), (2026, 11, 15));
        assert_eq!(date_of(cycle_start(day_of(2026, 12, 20), 15)), (2026, 12, 15));
        assert_eq!(date_of(cycle_start(day_of(2026, 1, 3), 10)), (2025, 12, 10));
    }

    #[test]
    fn a_period_before_the_first_day_is_empty() {
        let st = sample();
        // "from" clamped to the first day counted lies after "to" (the ‹ button went back)
        let (from, to) = (st.since.unwrap() + 5, st.since.unwrap() - 3);
        assert_eq!(st.sum(from, to, &|_| true), (0, 0));
        assert!(st.per_adapter(from, to, &|a, b| a + b).is_empty());
        assert!(st.per_day(from, to, &|_| true).is_empty());
        assert_eq!(st.csv(from, to, &|_| true, ';', ["a", "b", "c", "d"]).lines().count(), 1);
    }

    #[test]
    fn a_damaged_file_is_replaced_by_the_backup_and_kept_as_bad() {
        let d = std::env::temp_dir().join(format!("gs-traffic-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).unwrap();
        let p = d.join("traffic.csv");
        let good = sample();
        std::fs::write(p.with_extension("csv.bak"), good.to_text()).unwrap();
        // cut short: the version line is missing
        std::fs::write(&p, "d,20000,1,2\n").unwrap();
        let (st, unread) = load_from(&p);
        assert!(!unread);
        assert_eq!(st.total(), good.total());
        assert!(p.with_extension("csv.bad").exists());
        // no file at all and no backup: an empty start, nothing marked unread
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).unwrap();
        let (st, unread) = load_from(&p);
        assert_eq!((st.total(), unread), ((0, 0), false));
        // deleted by the user: a new start, the backup of the last write does not bring it back
        std::fs::write(p.with_extension("csv.bak"), good.to_text()).unwrap();
        assert_eq!(load_from(&p).0.total(), (0, 0));
        // stopped between the renames of a write: the newer copy waiting as traffic.csv.tmp
        std::fs::write(p.with_extension("csv.tmp"), good.to_text()).unwrap();
        assert_eq!(load_from(&p).0.total(), good.total());
        // the folder is not there (a drive not connected yet): read later, never written over
        let _ = std::fs::remove_dir_all(&d);
        let (st, unread) = load_from(&p);
        assert_eq!((st.total(), unread), ((0, 0), true));
    }

    #[test]
    fn a_file_put_there_by_someone_else_is_kept_before_it_is_written_over() {
        let d = std::env::temp_dir().join(format!("gs-traffic-foreign-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).unwrap();
        let p = d.join("traffic.csv");
        let ours = write_file(&p, "v,1\nours\n", None).unwrap();
        assert!(ours.is_some() && !p.with_extension("csv.bad").exists());
        // written again by this program: nothing kept
        let ours = write_file(&p, "v,1\nours 2\n", ours).unwrap();
        assert!(!p.with_extension("csv.bad").exists());
        // a sync tool puts another copy there
        std::fs::write(&p, "v,1\nfrom the other PC, longer\n").unwrap();
        write_file(&p, "v,1\nours 3\n", ours).unwrap();
        assert_eq!(std::fs::read_to_string(p.with_extension("csv.bad")).unwrap(), "v,1\nfrom the other PC, longer\n");
        assert_eq!(std::fs::read_to_string(&p).unwrap(), "v,1\nours 3\n");
        // missing at the start, restored from a backup before the first write: kept too
        let _ = std::fs::remove_file(p.with_extension("csv.bad"));
        std::fs::write(&p, "v,1\nrestored\n").unwrap();
        write_file(&p, "v,1\nours 4\n", Some(MISSING)).unwrap();
        assert_eq!(std::fs::read_to_string(p.with_extension("csv.bad")).unwrap(), "v,1\nrestored\n");
        let _ = std::fs::remove_dir_all(&d);
    }

    #[test]
    fn the_file_comes_back_when_the_new_one_cannot_take_its_place() {
        let d = std::env::temp_dir().join(format!("gs-traffic-back-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).unwrap();
        let (p, tmp) = (d.join("traffic.csv"), d.join("traffic.csv.tmp"));
        std::fs::write(&p, "v,1\nold\n").unwrap();
        // (no .tmp: the second rename fails)
        assert!(put_in_place(&tmp, &p).is_err());
        assert_eq!(std::fs::read_to_string(&p).unwrap(), "v,1\nold\n");
        std::fs::write(&tmp, "v,1\nnew\n").unwrap();
        put_in_place(&tmp, &p).unwrap();
        assert_eq!(std::fs::read_to_string(&p).unwrap(), "v,1\nnew\n");
        assert_eq!(std::fs::read_to_string(p.with_extension("csv.bak")).unwrap(), "v,1\nold\n");
        let _ = std::fs::remove_dir_all(&d);
    }

    fn sample() -> Store {
        let mut s = Store::default();
        let d = day_of(2026, 11, 30);
        s.add(d, 10, "Realtek PCIe GbE", 1000, 100);
        s.add(d, 11, "Realtek PCIe GbE", 500, 50);
        s.add(d + 1, 9, "Intel(R) Wi-Fi 6, AX201", 300, 30);
        s.add(d + 2, 23, "Realtek PCIe GbE", 7, 0);
        s.rates(d, 600, 1e6, 2e5);
        s.warned = (d, 80);
        s
    }

    #[test]
    fn records_follow_the_direction() {
        let mut s = Store::default();
        let d = day_of(2026, 11, 30);
        s.add(d, 1, "LAN", 50, 1);
        s.add(d + 1, 1, "WLAN", 5, 20);
        assert_eq!(s.top_day(d, d + 1, &|_| true, &|rx, _| rx), Some((d, 50)));
        assert_eq!(s.top_day(d, d + 1, &|_| true, &|_, tx| tx), Some((d + 1, 20)));
        assert_eq!(s.per_adapter(d, d + 1, &|_, tx| tx)[0], (1, 5, 20));
    }

    #[test]
    fn sums_per_day_month_and_adapter() {
        let s = sample();
        let d = day_of(2026, 11, 30);
        assert_eq!(s.total(), (1807, 180));
        assert_eq!(s.sum(d, d, &|_| true), (1500, 150));
        assert_eq!(s.sum(d, d + 2, &|a| a == 1), (300, 30));
        let months = s.per_month(d, d + 2, &|_| true);
        assert_eq!(months, vec![(day_of(2026, 11, 1), 1500, 150), (day_of(2026, 12, 1), 307, 30)]);
        assert_eq!(s.per_hour(d, &|_| true)[11], (11, 500, 50));
        let both = |rx, tx| rx + tx;
        assert_eq!(s.per_adapter(d, d + 2, &both)[0], (0, 1507, 150));
        assert_eq!(s.top_day(d, d + 2, &|_| true, &both), Some((d, 1650)));
        assert_eq!(s.since, Some(d));
    }

    #[test]
    fn file_round_trips_with_commas_in_names() {
        let s = sample();
        let back = Store::parse(&s.to_text());
        assert_eq!(back, s);
        assert_eq!(back.adapters[1], "Intel(R) Wi-Fi 6, AX201");
    }

    #[test]
    fn reset_a_month_or_everything() {
        let mut s = sample();
        s.reset(Some((day_of(2026, 12, 1), day_of(2026, 12, 31))));
        assert_eq!(s.total(), (1500, 150));
        assert!(s.hours.keys().all(|k| (k / 24) as Day == day_of(2026, 11, 30)));
        s.reset(None);
        assert_eq!(s.total(), (0, 0));
        assert!(s.days.is_empty() && s.since.is_none());
    }

    #[test]
    fn a_file_locked_at_the_start_is_never_written_over_and_read_again_a_minute_later() {
        let d = day_of(2026, 11, 30);
        let mut since_start = Store::default();
        since_start.add(d + 2, 9, "USB Ethernet", 40, 4);
        let mut sh = Shared {
            store: since_start,
            dirty: true,
            saved: Instant::now() - std::time::Duration::from_secs(61),
            due: false,
            unread: true,
            resets: vec![Some((d, d))],
            stamp: None,
        };
        // a minute on: due, but still locked, so nothing is written and the next try is a minute away
        assert!(due(&sh, false));
        take_in(&mut sh, (Store::default(), true));
        assert!(sh.unread && !due(&sh, false));
        assert_eq!(next_write(&mut sh, false), None);
        // at exit neither: the count since the start would replace the file's history
        assert_eq!(next_write(&mut sh, true), None);
        // readable: the reset made meanwhile goes to the file's history, then the count is added
        take_in(&mut sh, (sample(), false));
        assert!(!sh.unread && sh.resets.is_empty());
        assert!(!sh.store.days.contains_key(&d));
        assert_eq!(sh.store.sum(d + 2, d + 2, &|_| true), (47, 4));
        let text = next_write(&mut sh, true).unwrap();
        assert!(!sh.dirty && text.contains("USB Ethernet"));
    }

    #[test]
    fn resetting_days_keeps_the_data_cap_warning_given() {
        let mut s = sample();
        let d = day_of(2026, 11, 30);
        s.reset(Some((d, d)));
        assert_eq!(s.warned, (d, 80));
    }

    #[test]
    fn a_wrong_clock_while_the_file_was_locked_does_not_move_since() {
        let file = sample();
        let d = day_of(2026, 11, 30);
        let mut meanwhile = Store::default();
        // the first minute after an empty BIOS battery, then the time sync
        meanwhile.add(day_of(2000, 1, 1), 0, "USB Ethernet", 5, 5);
        meanwhile.add(d + 3, 0, "USB Ethernet", 7, 7);
        let mut st = file.clone();
        st.merge(&meanwhile);
        assert_eq!(st.since, Some(d));
        assert_eq!(st.total(), (file.total().0 + 7, file.total().1 + 7));
    }

    #[test]
    fn a_count_made_while_the_file_was_locked_adds_to_the_file() {
        let file = sample();
        let d = day_of(2026, 11, 30);
        let mut meanwhile = Store::default();
        meanwhile.add(d + 2, 23, "Intel(R) Wi-Fi 6, AX201", 10, 1);
        meanwhile.add(d + 3, 0, "USB Ethernet", 5, 5);
        meanwhile.rates(d + 3, 1, 2e6, 1.0);
        let mut st = file.clone();
        st.merge(&meanwhile);
        assert_eq!(st.total(), (1822, 186));
        assert_eq!(st.since, Some(d));
        assert_eq!(st.peak_rx.bps, 2e6);
        assert_eq!(st.peak_tx, file.peak_tx);
        assert_eq!(st.warned, file.warned);
        assert_eq!(st.per_hour(d + 2, &|_| true)[23], (23, 17, 1));
        assert_eq!(st.adapters.len(), 3);
        // round trip of the result
        assert_eq!(Store::parse(&st.to_text()), st);
    }

    #[test]
    fn old_hours_are_dropped_days_kept() {
        let mut s = sample();
        let today = day_of(2026, 11, 30) + 70;
        // a clock a year ahead for a moment: nothing of the days before it, so nothing goes
        s.prune(today + 365);
        assert!(!s.hours.is_empty());
        // a clock set back to 2000 for a moment: not counted, "since" stays
        let since = s.since;
        assert!(s.held_back(day_of(2000, 1, 1), 1.0));
        assert_eq!((s.since, s.days.keys().next().copied()), (since, since));
        // seventy days later with yesterday counted: the old hours go, the days stay
        s.add(today - 1, 10, "Realtek PCIe GbE", 7, 0);
        s.prune(today);
        assert_eq!(s.hours.keys().copied().collect::<Vec<_>>(), vec![(today - 1) as i64 * 24 + 10]);
        assert_eq!(s.total(), (1814, 180));
    }

    #[test]
    fn a_since_from_a_clock_ahead_gives_way_after_an_hour() {
        let mut s = sample();
        let real = s.since.unwrap() - 30;
        // a second per sample, however many adapters it counts
        for _ in 0..3599 {
            assert!(s.held_back(real, 1.0));
        }
        assert!(!s.held_back(real, 1.0));
        s.add(real, 0, "Realtek PCIe GbE", 5, 5);
        assert_eq!((s.since, s.days.keys().next().copied()), (Some(real), Some(real)));
    }

    #[test]
    fn csv_lists_days_and_adapters() {
        let s = sample();
        let d = day_of(2026, 11, 30);
        let csv = s.csv(d, d + 1, &|_| true, ';', ["Datum", "Adapter", "Empfangen", "Gesendet"]);
        assert_eq!(csv, "Datum;Adapter;Empfangen;Gesendet\r\n2026-11-30;\"Realtek PCIe GbE\";1500;150\r\n2026-12-01;\"Intel(R) Wi-Fi 6, AX201\";300;30\r\n");
        // quotes doubled, a leading minus kept as text (Excel would run it as a formula)
        let mut s = sample();
        s.adapters[0] = "-\"Home\" VPN".into();
        assert!(s.csv(d, d, &|_| true, ';', ["a", "b", "c", "d"]).contains(";\"'-\"\"Home\"\" VPN\";"));
    }
}
