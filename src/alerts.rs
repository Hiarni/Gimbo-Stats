//! Threshold notifications ("CPU temperature above 85 °C for 30 seconds"). A rule fires once its
//! metric was past the threshold for the whole duration and re-arms only after the value came back
//! by a margin (hysteresis), so a value hovering at the limit gives no stream of notifications.
//! A metric this machine does not measure never fires: a missing reading resets the rule.

use crate::metrics::MetricsData;
use serde::{Deserialize, Serialize};

/// For how long the alerts can be paused.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Pause {
    Hours(u32),
    /// until the next time it is this minute of the day
    Until(u32),
}

pub const PAUSES: [Pause; 3] = [Pause::Hours(1), Pause::Hours(4), Pause::Until(6 * 60)];

impl Pause {
    pub fn label(self) -> String {
        match self {
            Pause::Hours(1) => crate::i18n::t("alerts.pause_hour"),
            Pause::Hours(h) => crate::i18n::tf("alerts.pause_hours", &[("n", &h.to_string())]),
            Pause::Until(minute) => crate::i18n::tf("alerts.pause_until", &[("time", &crate::util::clock_text(minute))]),
        }
    }

    /// Minutes from `minute` (of the day).
    fn minutes(self, minute: u32) -> u32 {
        match self {
            Pause::Hours(h) => h * 60,
            Pause::Until(end) if end > minute => end - minute,
            Pause::Until(end) => end + 1440 - minute,
        }
    }

    /// Its end in seconds since 1970.
    pub fn until(self) -> u64 {
        // (on the full minute, as it is shown)
        let now = crate::util::unix_now();
        now - now % 60 + self.minutes(crate::util::now_stamp().1) as u64 * 60
    }
}

/// What a rule watches. Values are in the unit shown to the user: percent, °C.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Metric {
    CpuLoad,
    CpuTemp,
    GpuLoad,
    GpuTemp,
    MemUsage,
    DiskTemp,
    BatteryLevel,
    /// battery level while charging: "unplug at 80 %" to spare the battery
    BatteryCharged,
    /// minutes the microphone has been in use by one program
    MicInUse,
    /// minutes the camera has been in use by one program
    CameraInUse,
    /// GB one program's memory grew by, steadily, over the last hours (a leak)
    MemGrowth,
    /// GB free on the local drive with the least free space
    DiskFree,
    /// remaining life of a drive in %; `CAUTION` / `BAD` when its SMART data say so
    DriveHealth,
    /// speed of a chosen fan (`Rule::fans`) that stands still
    FanStopped,
}

/// `DriveHealth` values below every limit: what the drive's SMART data say.
pub const CAUTION: f32 = -1.0;
pub const BAD: f32 = -2.0;

impl Metric {
    /// Current value, or None when this machine does not measure it.
    pub fn value(self, m: &MetricsData) -> Option<f32> {
        match self {
            Metric::CpuLoad => (!m.cpu_cores.is_empty()).then_some(m.cpu_total * 100.0),
            Metric::CpuTemp => m.cpu_temp,
            Metric::GpuLoad => m.gpu.map(|g| g * 100.0),
            Metric::GpuTemp => m.gpu_temp,
            Metric::MemUsage => (m.mem.total > 0).then_some(m.mem.pct * 100.0),
            Metric::DiskTemp => m.hottest_disk(),
            Metric::BatteryLevel => m.battery.map(|b| b.level * 100.0),
            // only while plugged in: on battery the level falls anyway
            Metric::BatteryCharged => m.battery.filter(|b| b.charging || b.on_ac).map(|b| b.level * 100.0),
            Metric::MicInUse => Some(m.mic_use.first().map_or(0.0, |u| u.secs as f32 / 60.0)),
            Metric::CameraInUse => m.camera_supported.then(|| m.camera_use.first().map_or(0.0, |u| u.secs as f32 / 60.0)),
            // nothing growing is also a history started over (after waking): not "back", so a
            // program already named is not named again each morning (one card per process)
            Metric::MemGrowth => m.mem_growth.first().map(|g| g.grown as f32 / GIB),
            Metric::DiskFree => m.low_drive.as_ref().map(|d| d.free as f32 / GIB),
            Metric::DriveHealth => m.drive_health.iter().map(|d| d.value).reduce(f32::min),
            // which fans count is up to the rule, see `measured`
            Metric::FanStopped => None,
        }
    }

    /// i18n key of the metric's name.
    pub fn key(self) -> &'static str {
        match self {
            Metric::CpuLoad => "alerts.cpu_load",
            Metric::CpuTemp => "alerts.cpu_temp",
            Metric::GpuLoad => "alerts.gpu_load",
            Metric::GpuTemp => "alerts.gpu_temp",
            Metric::MemUsage => "alerts.mem_usage",
            Metric::DiskTemp => "alerts.disk_temp",
            Metric::BatteryLevel => "alerts.battery_level",
            Metric::BatteryCharged => "alerts.battery_charged",
            Metric::MicInUse => "alerts.mic_in_use",
            Metric::CameraInUse => "alerts.camera_in_use",
            Metric::MemGrowth => "alerts.mem_growth",
            Metric::DiskFree => "alerts.disk_free",
            Metric::DriveHealth => "alerts.drive_health",
            Metric::FanStopped => "alerts.fan_stopped",
        }
    }

    /// The value already measures a span of time (minutes in use, growth over hours): the rule
    /// fires as soon as it passes the limit, with no extra duration to set.
    pub fn own_duration(self) -> bool {
        self.is_capture() || matches!(self, Metric::MemGrowth | Metric::BatteryCharged)
    }

    /// Microphone / camera: minutes one program has been using the device.
    pub fn is_capture(self) -> bool {
        matches!(self, Metric::MicInUse | Metric::CameraInUse)
    }

    /// The Windows settings page a click on the card opens (privacy, storage).
    pub fn settings_uri(self) -> Option<&'static str> {
        match self {
            Metric::MicInUse => Some("ms-settings:privacy-microphone"),
            Metric::CameraInUse => Some("ms-settings:privacy-webcam"),
            Metric::DiskFree => Some("ms-settings:storagesense"),
            _ => None,
        }
    }

    /// Load metrics a single program can cause: the card names the one using the most.
    pub fn names_culprit(self) -> bool {
        matches!(self, Metric::CpuLoad | Metric::GpuLoad | Metric::MemUsage)
    }

    pub fn is_temperature(self) -> bool {
        matches!(self, Metric::CpuTemp | Metric::GpuTemp | Metric::DiskTemp)
    }

    /// "85 °C", "90%", "30 min"
    pub fn format(self, v: f32) -> String {
        if self.is_capture() {
            crate::i18n::tf("units.minutes", &[("m", &format!("{v:.0}"))])
        } else if self == Metric::MemGrowth {
            format!("{} GB", crate::util::format_decimal(v as f64, 1))
        } else if self == Metric::DiskFree {
            // "10 GB", "4,2 GB"
            let whole = v >= 10.0 || (v - v.round()).abs() < 0.05;
            format!("{} GB", if whole { format!("{v:.0}") } else { crate::util::format_decimal(v as f64, 1) })
        } else if self.is_temperature() {
            format!("{v:.0} \u{00B0}C")
        } else if self == Metric::FanStopped {
            format!("{v:.0} RPM")
        } else if self == Metric::DriveHealth && v < 0.0 {
            crate::i18n::t(if v <= BAD { "smart.bad" } else { "smart.caution" })
        } else {
            format!("{v:.0}%")
        }
    }
}

/// One rule as stored in the config (`[[alerts]]`).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Rule {
    pub enabled: bool,
    pub metric: Metric,
    /// true: fire when the value is above `threshold`; false: when below (battery level)
    pub above: bool,
    pub threshold: f32,
    /// how long the condition has to hold, seconds
    pub seconds: u32,
    /// `FanStopped`: the fans to watch (`MetricsData::fans`), chosen one by one, as many stop on
    /// purpose while the PC idles
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub fans: Vec<String>,
}

impl Default for Rule {
    fn default() -> Self {
        Self { enabled: false, metric: Metric::CpuTemp, above: true, threshold: 85.0, seconds: 30, fans: Vec::new() }
    }
}

impl Rule {
    /// The value the rule goes by: that of the metric, or of the fans chosen.
    fn measured(&self, m: &MetricsData) -> Option<f32> {
        if self.metric == Metric::FanStopped { subjects(self, m).first().map(|s| s.value) } else { self.metric.value(m) }
    }
}

/// The presets offered in the settings; all off until the user switches them on.
pub fn default_rules() -> Vec<Rule> {
    vec![
        Rule { enabled: false, metric: Metric::CpuTemp, above: true, threshold: 85.0, seconds: 30, ..Rule::default() },
        Rule { enabled: false, metric: Metric::GpuTemp, above: true, threshold: 85.0, seconds: 30, ..Rule::default() },
        Rule { enabled: false, metric: Metric::CpuLoad, above: true, threshold: 90.0, seconds: 60, ..Rule::default() },
        Rule { enabled: false, metric: Metric::GpuLoad, above: true, threshold: 90.0, seconds: 60, ..Rule::default() },
        Rule { enabled: false, metric: Metric::MemUsage, above: true, threshold: 90.0, seconds: 60, ..Rule::default() },
        Rule { enabled: false, metric: Metric::DiskTemp, above: true, threshold: 60.0, seconds: 60, ..Rule::default() },
        Rule { enabled: false, metric: Metric::BatteryLevel, above: false, threshold: 15.0, seconds: 10, ..Rule::default() },
        Rule { enabled: false, metric: Metric::BatteryCharged, above: true, threshold: 80.0, seconds: 0, ..Rule::default() },
        Rule { enabled: false, metric: Metric::MicInUse, above: true, threshold: 30.0, seconds: 0, ..Rule::default() },
        Rule { enabled: false, metric: Metric::CameraInUse, above: true, threshold: 30.0, seconds: 0, ..Rule::default() },
        Rule { enabled: false, metric: Metric::MemGrowth, above: true, threshold: 1.0, seconds: 0, ..Rule::default() },
        Rule { enabled: false, metric: Metric::DiskFree, above: false, threshold: 10.0, seconds: 60, ..Rule::default() },
        Rule { enabled: false, metric: Metric::DriveHealth, above: false, threshold: 10.0, seconds: 0, ..Rule::default() },
        // under 1 rpm: standing still
        Rule { enabled: false, metric: Metric::FanStopped, above: false, threshold: 1.0, seconds: 30, ..Rule::default() },
    ]
}

const GIB: f32 = 1024.0 * 1024.0 * 1024.0;

/// Margin the value has to come back by before a fired rule can fire again.
fn hysteresis(rule: &Rule) -> f32 {
    if rule.metric == Metric::MemGrowth {
        0.25
    } else if rule.metric == Metric::DiskFree {
        2.0
    } else if rule.metric.is_temperature() {
        3.0
    } else {
        // a 5 % load limit would only come back at 0 %, which never happens
        5.0_f32.min(rule.threshold / 2.0)
    }
}

#[derive(Clone, Debug, Default)]
struct State {
    /// seconds the condition has held so far
    held: f32,
    fired: bool,
    /// the drives or programs named since the value was last back (programs: for good, a leak
    /// stays one): another one past the limit is a new card, one already named is not
    named: Vec<String>,
    /// the fans that stand still now, with the seconds: each has a time of its own
    still: Vec<(String, f32)>,
    /// the limit was changed since the last sample: what is on its good side now can fire again
    edited: bool,
}

/// A drive or program a rule can name on its card.
struct Subject {
    /// tells it from another one of the same name
    id: String,
    name: String,
    value: f32,
}

/// The id of a drive's condition without the state at its end.
fn drive_of(id: &str) -> &str {
    id.rsplit_once(' ').map_or(id, |x| x.0)
}

/// The drives or programs measured for `metric`, the worst first; empty for the metrics that
/// name none.
fn subjects(rule: &Rule, m: &MetricsData) -> Vec<Subject> {
    let capture = |list: &[crate::metrics::capture::CaptureUse]| list.iter().map(|u| Subject { id: u.app.clone(), name: u.app.clone(), value: u.secs as f32 / 60.0 }).collect();
    match rule.metric {
        Metric::DiskFree => m.low_drive.iter().chain(&m.fixed_drives).map(|d| Subject { id: d.name.clone(), name: d.name.clone(), value: d.free as f32 / GIB }).collect(),
        Metric::DiskTemp => {
            let mut list: Vec<Subject> = m.disks.iter().filter_map(|d| Some(Subject { id: format!("{} {}", d.index, d.model), name: d.model.clone(), value: m.disk_temp(d)? })).collect();
            list.sort_by(|a, b| b.value.total_cmp(&a.value));
            list
        }
        Metric::DriveHealth => {
            // a drive that went from caution to bad is worth another card
            let level = |v: f32| if v < 0.0 { v as i32 } else { 0 };
            let mut list: Vec<Subject> = m.drive_health.iter().map(|d| Subject { id: format!("{} {} {}", d.index, d.drive, level(d.value)), name: d.model.clone(), value: d.value }).collect();
            list.sort_by(|a, b| a.value.total_cmp(&b.value));
            list
        }
        Metric::FanStopped => {
            let mut list: Vec<Subject> = m.fans().into_iter().filter(|f| f.chosen(&rule.fans)).map(|f| Subject { id: f.id().into(), name: f.label, value: f.rpm }).collect();
            list.sort_by(|a, b| a.value.total_cmp(&b.value));
            list
        }
        Metric::MicInUse => capture(&m.mic_use),
        Metric::CameraInUse => capture(&m.camera_use),
        Metric::MemGrowth => m.mem_growth.iter().map(|g| Subject { id: format!("{} {} {}", g.pid, g.created, g.name), name: g.name.clone(), value: g.grown as f32 / GIB }).collect(),
        _ => Vec::new(),
    }
}

/// A rule that just fired, with the value that triggered it.
#[derive(Clone, Debug, PartialEq)]
pub struct Fired {
    pub rule: Rule,
    pub value: f32,
    /// seconds the condition held when the card came (longer after waiting for a game or Do not
    /// disturb)
    pub held: f32,
    /// the drive or program it is about, for the metrics that have one
    pub who: Option<String>,
}

#[derive(Default)]
pub struct Alerts {
    states: Vec<State>,
}

impl Alerts {
    /// Advance every rule by `dt` seconds with the new sample; returns the rule that fires now.
    /// At most one fires per sample: two rules passing together (microphone and camera in a call)
    /// give two cards one sample apart. `quiet` (full-screen game, presentation, Focus): a rule
    /// past its limit waits, so its card comes as soon as it may.
    pub fn evaluate(&mut self, rules: &[Rule], m: &MetricsData, dt: f32, quiet: bool) -> Vec<Fired> {
        self.states.resize(rules.len(), State::default());
        let mut out = Vec::new();
        for (rule, st) in rules.iter().zip(self.states.iter_mut()) {
            if !rule.enabled {
                *st = State::default();
                continue;
            }
            let Some(v) = rule.measured(m) else {
                // not measured right now (helper restarting, GPU asleep): the time held starts
                // over, but a fired rule stays fired so its card does not come again when the value
                // is back; "charged to 80 %" is measured only while plugged in, so the next charge
                // may warn again (unplugged, not a battery briefly "unknown" after waking)
                st.held = 0.0;
                st.still.clear();
                if rule.metric == Metric::BatteryCharged && m.battery.is_some() {
                    st.fired = false;
                }
                continue;
            };
            if rule.metric == Metric::BatteryLevel && !rule.above && m.battery.is_some_and(|b| b.on_ac || b.charging) {
                // "battery below 15 %" while charging: nothing to warn about; the next time on
                // battery starts afresh
                *st = State::default();
                continue;
            }
            // "charged to 80 %" fires on reaching the limit, the others on passing it
            let past = |v: f32| {
                if rule.metric == Metric::BatteryCharged {
                    v >= rule.threshold
                } else if rule.above {
                    v > rule.threshold
                } else {
                    v < rule.threshold
                }
            };
            let back = |v: f32| if rule.above { v <= rule.threshold - hysteresis(rule) } else { v >= rule.threshold + hysteresis(rule) };
            let bad = past(v);
            let all = subjects(rule, m);
            // a drive or program named before that is back (cooled down, room again, released the
            // microphone) is new when it passes the limit next time
            match rule.metric {
                // (its state is part of the id; without errors it is back from them, whatever its wear)
                Metric::DriveHealth => st.named.retain(|n| {
                    let errors = n.rsplit(' ').next().is_some_and(|s| s.starts_with('-'));
                    !all.iter().any(|s| drive_of(&s.id) == drive_of(n) && if errors { s.value >= 0.0 } else { back(s.value) })
                }),
                Metric::DiskFree | Metric::DiskTemp | Metric::FanStopped => st.named.retain(|n| !all.iter().any(|s| s.id == *n && back(s.value))),
                Metric::MicInUse | Metric::CameraInUse => st.named.retain(|n| all.iter().any(|s| s.id == *n)),
                _ => {}
            }
            if rule.metric == Metric::FanStopped {
                let before = std::mem::take(&mut st.still);
                let held = |id: &str| before.iter().find(|f| f.0 == id).map_or(0.0, |f| f.1);
                st.still = all.iter().filter(|s| past(s.value)).map(|s| (s.id.clone(), held(&s.id) + dt.max(0.0))).collect();
            }
            // a new limit: no margin to come back by for what is on its good side
            if std::mem::take(&mut st.edited) {
                st.fired &= bad;
                // (one without a value now, a program not growing at the moment, stays named)
                st.named.retain(|n| all.iter().find(|s| s.id == *n).is_none_or(|s| past(s.value)));
            }
            if bad {
                // one not named yet comes first: a drive past the limit for weeks must not hide
                // the next one
                let offenders: Vec<&Subject> = all.iter().filter(|s| past(s.value)).collect();
                let still = |s: &Subject| st.still.iter().find(|f| f.0 == s.id).map_or(0.0, |f| f.1);
                // (of the fans the one that stands longest)
                let new = offenders.iter().filter(|s| !st.named.contains(&s.id)).copied().reduce(|a, b| if still(b) > still(a) { b } else { a });
                let stands = new.map_or(0.0, still);
                if new.is_none() && !offenders.is_empty() {
                    // all of them named already
                    st.fired = true;
                    st.held = 0.0;
                    continue;
                }
                if st.fired && new.is_some() {
                    st.fired = false;
                    st.held = 0.0;
                }
                st.held = if rule.metric == Metric::FanStopped { stands } else { st.held + dt.max(0.0) };
                if !st.fired && st.held >= rule.seconds as f32 && out.is_empty() && !quiet {
                    st.fired = true;
                    st.named.extend(new.map(|s| s.id.clone()));
                    // (programs come and go for weeks: the oldest names make room)
                    if st.named.len() > 32 {
                        st.named.remove(0);
                    }
                    out.push(Fired { rule: rule.clone(), value: new.map_or(v, |s| s.value), held: st.held, who: new.map(|s| s.name.clone()) });
                }
            } else {
                st.held = 0.0;
                if back(v) {
                    st.fired = false;
                    // (a drive or fan without a value just now, the helper restarting, is not back)
                    if !matches!(rule.metric, Metric::MemGrowth | Metric::DiskTemp | Metric::DriveHealth | Metric::FanStopped) {
                        st.named.clear();
                    }
                }
            }
        }
        out
    }

    /// Start all timers over (system resumed from sleep); what was already reported stays
    /// reported, or an alert that still holds would come again after every wake.
    pub fn reset(&mut self) {
        for s in &mut self.states {
            s.held = 0.0;
            s.still.clear();
        }
    }

    /// Rules edited: only the changed ones start over, or every rule still past its limit would
    /// bring its card back with each click on another rule's buttons. A new limit or duration
    /// only restarts the count: stepping a limit through the value is one card, not one per click
    /// (what the new limit leaves on its good side can fire again, see `edited`).
    pub fn reset_changed(&mut self, before: &[Rule], after: &[Rule]) {
        self.states.resize(after.len(), State::default());
        for (i, st) in self.states.iter_mut().enumerate() {
            match (before.get(i), after.get(i)) {
                (Some(b), Some(a)) if b == a => {}
                (Some(b), Some(a)) if Rule { threshold: a.threshold, seconds: a.seconds, fans: a.fans.clone(), ..b.clone() } == *a => {
                    st.held = 0.0;
                    st.still.clear();
                    st.edited |= a.threshold != b.threshold;
                }
                _ => *st = State::default(),
            }
        }
    }

    /// A CPU, GPU or memory rule is counting towards firing: the per-process list should be sampled
    /// now, so the card can name the program when it fires. Off otherwise (no cost while idle).
    pub fn wants_processes(&self, rules: &[Rule]) -> bool {
        rules.iter().zip(self.states.iter()).any(|(r, st)| r.enabled && r.metric.names_culprit() && st.held > 0.0 && !st.fired)
    }
}

/// The program using the most of `metric` right now: "Teams (71%)", "chrome.exe (2.1 GB)".
/// None when the per-process list was not sampled or nothing stands out.
pub fn culprit(metric: Metric, m: &MetricsData) -> Option<(String, String)> {
    match metric {
        Metric::CpuLoad => m.top_cpu.first().filter(|p| p.cpu >= 0.05).map(|p| (p.name.clone(), format!("{:.0}%", p.cpu * 100.0))),
        Metric::GpuLoad => m.top_gpu.first().filter(|p| p.gpu >= 0.05).map(|p| (p.name.clone(), format!("{:.0}%", p.gpu * 100.0))),
        Metric::MemUsage => m.top_mem.first().filter(|p| p.mem >= 64 * 1024 * 1024).map(|p| (p.name.clone(), crate::util::format_bytes(p.mem))),
        Metric::MicInUse | Metric::CameraInUse => {
            let list = if metric == Metric::MicInUse { &m.mic_use } else { &m.camera_use };
            list.first()?;
            let names: Vec<&str> = list.iter().take(3).map(|u| u.app.as_str()).collect();
            Some((names.join(", "), String::new()))
        }
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn proc_info(name: &str, cpu: f32, mem: u64) -> crate::metrics::processes::ProcInfo {
        crate::metrics::processes::ProcInfo { pid: 1, name: name.into(), cpu, mem, ..Default::default() }
    }

    #[test]
    fn a_card_held_back_while_quiet_comes_afterwards() {
        let rules = vec![Rule { enabled: true, metric: Metric::CpuTemp, above: true, threshold: 50.0, seconds: 0, ..Rule::default() }];
        let mut m = MetricsData::default();
        m.cpu_temp = Some(70.0);
        let mut a = Alerts::default();
        // a game in full screen: no card, and the rule does not count as fired
        assert!(a.evaluate(&rules, &m, 1.0, true).is_empty());
        assert_eq!(a.evaluate(&rules, &m, 1.0, false).len(), 1);
    }

    #[test]
    fn processes_are_sampled_only_while_a_load_rule_counts() {
        let rules = vec![
            Rule { enabled: true, metric: Metric::CpuLoad, above: true, threshold: 90.0, seconds: 3, ..Rule::default() },
            Rule { enabled: true, metric: Metric::CpuTemp, above: true, threshold: 50.0, seconds: 3, ..Rule::default() },
        ];
        let mut a = Alerts::default();
        let mut m = MetricsData { cpu_cores: vec![0.0], cpu_total: 0.2, cpu_temp: Some(80.0), ..Default::default() };
        a.evaluate(&rules, &m, 1.0, false);
        // a hot CPU alone does not need the process list
        assert!(!a.wants_processes(&rules));
        m.cpu_total = 0.95;
        a.evaluate(&rules, &m, 1.0, false);
        assert!(a.wants_processes(&rules));
        a.evaluate(&rules, &m, 1.0, false);
        let fired = a.evaluate(&rules, &m, 1.0, false);
        assert!(fired.iter().any(|f| f.rule.metric == Metric::CpuLoad));
        // fired: the card is shown, sampling stops until the load drops and rises again
        assert!(!a.wants_processes(&rules));
        let mut off = rules.clone();
        off[0].enabled = false;
        assert!(!a.wants_processes(&off));
    }

    #[test]
    fn charged_fires_again_after_unplugging_but_not_after_a_moment_without_a_battery() {
        use crate::metrics::battery::Battery;
        let rules = vec![Rule { enabled: true, metric: Metric::BatteryCharged, above: true, threshold: 80.0, seconds: 0, ..Rule::default() }];
        let mut a = Alerts::default();
        let plugged = Battery { level: 0.9, charging: false, on_ac: true, remaining_secs: None, saver: false };
        let m = MetricsData { battery: Some(plugged), ..Default::default() };
        assert_eq!(a.evaluate(&rules, &m, 1.0, false).len(), 1);
        // after waking the driver says "unknown" for a moment: no second card
        a.evaluate(&rules, &MetricsData::default(), 1.0, false);
        assert!(a.evaluate(&rules, &m, 1.0, false).is_empty());
        // unplugged and plugged in again: the next charge warns again
        let on_battery = MetricsData { battery: Some(Battery { on_ac: false, ..plugged }), ..Default::default() };
        a.evaluate(&rules, &on_battery, 1.0, false);
        assert_eq!(a.evaluate(&rules, &m, 1.0, false).len(), 1);
    }

    #[test]
    fn a_fired_rule_stays_quiet_after_waking_from_sleep() {
        let rules = vec![Rule { enabled: true, metric: Metric::CpuTemp, above: true, threshold: 50.0, seconds: 0, ..Rule::default() }];
        let mut a = Alerts::default();
        let m = MetricsData { cpu_temp: Some(80.0), ..Default::default() };
        assert_eq!(a.evaluate(&rules, &m, 1.0, false).len(), 1);
        a.reset();
        assert!(a.evaluate(&rules, &m, 1.0, false).is_empty());
    }

    #[test]
    fn disk_space_rule_fires_once_until_space_is_freed() {
        use crate::metrics::drives::Drive;
        let rules = vec![Rule { enabled: true, metric: Metric::DiskFree, above: false, threshold: 10.0, seconds: 60, ..Rule::default() }];
        let mut a = Alerts::default();
        let mut m = MetricsData::default();
        // no local drive read: never measured, never fires
        assert_eq!(Metric::DiskFree.value(&m), None);
        let drive = |gb: f32| Drive { name: "C:".into(), label: String::new(), kind: "", fs: String::new(), readonly: false, free: (gb * GIB) as u64, total: 500 << 30 };
        m.low_drive = Some(drive(25.0));
        assert!(a.evaluate(&rules, &m, 60.0, false).is_empty());
        m.low_drive = Some(drive(4.2));
        // a minute below the limit: one card, naming the drive
        assert!(a.evaluate(&rules, &m, 30.0, false).is_empty());
        assert_eq!(a.evaluate(&rules, &m, 30.0, false)[0].who.as_deref(), Some("C:"));
        assert!(a.evaluate(&rules, &m, 60.0, false).is_empty());
        // a little room back (within the 2 GB margin) does not re-arm it
        m.low_drive = Some(drive(11.0));
        a.evaluate(&rules, &m, 60.0, false);
        m.low_drive = Some(drive(4.0));
        assert!(a.evaluate(&rules, &m, 60.0, false).is_empty());
        // freed for real, then filled again: a new card
        m.low_drive = Some(drive(30.0));
        a.evaluate(&rules, &m, 60.0, false);
        m.low_drive = Some(drive(3.0));
        assert_eq!(a.evaluate(&rules, &m, 60.0, false).len(), 1);
        // C: cleaned up, D: below the limit all along: a card for D:
        m.low_drive = Some(Drive { name: "D:".into(), ..drive(8.0) });
        assert!(a.evaluate(&rules, &m, 30.0, false).is_empty());
        assert_eq!(a.evaluate(&rules, &m, 30.0, false).len(), 1);
        // the two taking turns as the fullest: no more cards
        for _ in 0..3 {
            m.low_drive = Some(drive(3.0));
            assert!(a.evaluate(&rules, &m, 60.0, false).is_empty());
            m.low_drive = Some(Drive { name: "D:".into(), ..drive(3.5) });
            assert!(a.evaluate(&rules, &m, 60.0, false).is_empty());
        }
        // C: cleaned up for weeks while D: stays low, then full again: a card for C:
        m.fixed_drives = vec![drive(100.0), Drive { name: "D:".into(), ..drive(3.5) }];
        assert!(a.evaluate(&rules, &m, 60.0, false).is_empty());
        m.fixed_drives[0] = drive(3.0);
        m.low_drive = Some(drive(3.0));
        assert_eq!(a.evaluate(&rules, &m, 60.0, false).len(), 1);
        assert_eq!(Metric::DiskFree.format(10.0), "10 GB");
        assert_eq!(Metric::DiskFree.settings_uri(), Some("ms-settings:storagesense"));
    }

    #[test]
    fn memory_growth_fires_once_per_leak() {
        use crate::metrics::growth::Grower;
        let rules = vec![Rule { enabled: true, metric: Metric::MemGrowth, above: true, threshold: 1.0, seconds: 0, ..Rule::default() }];
        let mut a = Alerts::default();
        let mut m = MetricsData::default();
        assert_eq!(Metric::MemGrowth.value(&m), None);
        let g = |gb: f32| Grower { pid: 7, created: 1, name: "leaky.exe".into(), grown: (gb * GIB) as u64, now: 3 * GIB as u64, secs: 7200 };
        m.mem_growth = vec![g(0.8)];
        assert!(a.evaluate(&rules, &m, 1.0, false).is_empty());
        m.mem_growth = vec![g(1.2)];
        assert_eq!(a.evaluate(&rules, &m, 1.0, false).len(), 1);
        // still growing: one card, not one per sample
        m.mem_growth = vec![g(1.6)];
        assert!(a.evaluate(&rules, &m, 1.0, false).is_empty());
        // gave the memory back or the history started over after waking: no second card
        m.mem_growth.clear();
        a.evaluate(&rules, &m, 1.0, false);
        m.mem_growth = vec![g(1.1)];
        assert!(a.evaluate(&rules, &m, 1.0, false).is_empty());
        // a slow leak after waking: its history starts small ("back"), then passes the limit
        // again; still the same program run, no second card
        m.mem_growth.clear();
        a.evaluate(&rules, &m, 1.0, false);
        m.mem_growth = vec![g(0.3)];
        a.evaluate(&rules, &m, 1.0, false);
        m.mem_growth = vec![g(1.1)];
        assert!(a.evaluate(&rules, &m, 1.0, false).is_empty());
        // another program grows past the limit while this one still is: a card for it
        m.mem_growth = vec![Grower { pid: 9, name: "chrome.exe".into(), ..g(1.5) }];
        assert_eq!(a.evaluate(&rules, &m, 1.0, false).len(), 1);
        // a third one, growing less than the one already named: a card for it, with its name
        m.mem_growth = vec![Grower { pid: 9, name: "chrome.exe".into(), ..g(2.5) }, Grower { pid: 11, name: "third.exe".into(), ..g(1.2) }];
        let f = a.evaluate(&rules, &m, 1.0, false);
        assert_eq!(f.len(), 1);
        assert_eq!(f[0].who.as_deref(), Some("third.exe"));
        assert!(a.evaluate(&rules, &m, 1.0, false).is_empty());
        // a new run of the leaking program that got the same process id: a card for it
        m.mem_growth.clear();
        a.evaluate(&rules, &m, 1.0, false);
        m.mem_growth = vec![Grower { created: 2, ..g(1.2) }];
        assert_eq!(a.evaluate(&rules, &m, 1.0, false).len(), 1);
    }

    #[test]
    fn microphone_rule_fires_once_per_long_use() {
        use crate::metrics::capture::CaptureUse;
        let rules = vec![Rule { enabled: true, metric: Metric::MicInUse, above: true, threshold: 30.0, seconds: 0, ..Rule::default() }];
        let mut a = Alerts::default();
        let mut m = MetricsData::default();
        assert_eq!(Metric::MicInUse.value(&m), Some(0.0));
        assert!(a.evaluate(&rules, &m, 1.0, false).is_empty());
        m.mic_use = vec![CaptureUse { app: "Zoom".into(), secs: 29 * 60 }];
        assert!(a.evaluate(&rules, &m, 1.0, false).is_empty());
        m.mic_use = vec![CaptureUse { app: "Zoom".into(), secs: 31 * 60 }, CaptureUse { app: "Discord".into(), secs: 60 }];
        assert_eq!(a.evaluate(&rules, &m, 1.0, false).len(), 1);
        assert_eq!(culprit(Metric::MicInUse, &m).map(|c| c.0), Some("Zoom, Discord".into()));
        // still in use: no second card
        m.mic_use[0].secs = 50 * 60;
        assert!(a.evaluate(&rules, &m, 1.0, false).is_empty());
        // released and used again for long: a new card
        m.mic_use.clear();
        a.evaluate(&rules, &m, 1.0, false);
        m.mic_use = vec![CaptureUse { app: "Zoom".into(), secs: 40 * 60 }];
        assert_eq!(a.evaluate(&rules, &m, 1.0, false).len(), 1);
        // no records on this Windows: never measured, never fires
        assert_eq!(Metric::CameraInUse.value(&MetricsData::default()), None);
    }

    #[test]
    fn culprit_names_the_top_program_when_it_stands_out() {
        let mut m = MetricsData::default();
        assert_eq!(culprit(Metric::CpuLoad, &m), None);
        m.top_cpu = vec![proc_info("Teams.exe", 0.712, 0)];
        assert_eq!(culprit(Metric::CpuLoad, &m), Some(("Teams.exe".into(), "71%".into())));
        m.top_cpu = vec![proc_info("idle.exe", 0.01, 0)];
        assert_eq!(culprit(Metric::CpuLoad, &m), None);
        m.top_mem = vec![proc_info("chrome.exe", 0.0, 3 * 1024 * 1024 * 1024)];
        assert_eq!(culprit(Metric::MemUsage, &m).map(|c| c.0), Some("chrome.exe".into()));
        assert_eq!(culprit(Metric::CpuTemp, &m), None);
    }

    fn data(temp: Option<f32>) -> MetricsData {
        MetricsData { cpu_temp: temp, ..Default::default() }
    }

    fn rule() -> Rule {
        Rule { enabled: true, metric: Metric::CpuTemp, above: true, threshold: 85.0, seconds: 30, ..Rule::default() }
    }

    #[test]
    fn fires_once_after_the_duration() {
        let mut a = Alerts::default();
        let rules = [rule()];
        for _ in 0..29 {
            assert!(a.evaluate(&rules, &data(Some(90.0)), 1.0, false).is_empty());
        }
        let f = a.evaluate(&rules, &data(Some(91.0)), 1.0, false);
        assert_eq!(f.len(), 1);
        assert_eq!(f[0].value, 91.0);
        // still hot: no repeat
        for _ in 0..100 {
            assert!(a.evaluate(&rules, &data(Some(95.0)), 1.0, false).is_empty());
        }
    }

    #[test]
    fn a_dip_restarts_the_timer() {
        let mut a = Alerts::default();
        let rules = [rule()];
        for _ in 0..20 {
            a.evaluate(&rules, &data(Some(90.0)), 1.0, false);
        }
        a.evaluate(&rules, &data(Some(80.0)), 1.0, false);
        for _ in 0..29 {
            assert!(a.evaluate(&rules, &data(Some(90.0)), 1.0, false).is_empty());
        }
        assert_eq!(a.evaluate(&rules, &data(Some(90.0)), 1.0, false).len(), 1);
    }

    #[test]
    fn rearms_only_past_the_hysteresis() {
        let mut a = Alerts::default();
        let rules = [Rule { seconds: 0, ..rule() }];
        assert_eq!(a.evaluate(&rules, &data(Some(86.0)), 1.0, false).len(), 1);
        // 84 is below the threshold but within the margin: stays fired
        a.evaluate(&rules, &data(Some(84.0)), 1.0, false);
        assert!(a.evaluate(&rules, &data(Some(86.0)), 1.0, false).is_empty());
        // 81 is past it: the next excursion notifies again
        a.evaluate(&rules, &data(Some(81.0)), 1.0, false);
        assert_eq!(a.evaluate(&rules, &data(Some(86.0)), 1.0, false).len(), 1);
    }

    #[test]
    fn missing_sensor_never_fires() {
        let mut a = Alerts::default();
        let rules = [Rule { seconds: 0, ..rule() }];
        for _ in 0..1000 {
            assert!(a.evaluate(&rules, &data(None), 1.0, false).is_empty());
        }
        // and a reading that drops out resets the timer
        let rules = [rule()];
        for _ in 0..25 {
            a.evaluate(&rules, &data(Some(90.0)), 1.0, false);
        }
        a.evaluate(&rules, &data(None), 1.0, false);
        for _ in 0..29 {
            assert!(a.evaluate(&rules, &data(Some(90.0)), 1.0, false).is_empty());
        }
    }

    #[test]
    fn a_stopped_helper_cannot_continue_a_temperature_alert() {
        use crate::sensorhost::{HelperInfo, Reading};
        let readings = vec![Reading { hw_type: "Cpu".into(), hw: "CPU".into(), kind: "Temperature".into(), name: "CPU Package".into(), value: 95.0, id: String::new() }];
        let mut m = MetricsData::default();
        let mut a = Alerts::default();
        m.apply_helper(readings.clone(), HelperInfo { running: true, elevated: false, pawnio: true, ..Default::default() });
        assert_eq!(m.cpu_temp, Some(95.0));
        assert!(a.evaluate(&[rule()], &m, 29.0, false).is_empty());

        // Even if a caller retains the last batch, a stopped helper is not a live source.
        m.apply_helper(readings, HelperInfo::default());
        assert!(m.cpu_temp.is_none());
        assert!(m.ext_sensors.is_empty());
        assert!(a.evaluate(&[rule()], &m, 60.0, false).is_empty());
    }

    #[test]
    fn below_rules_and_disabled_rules() {
        let mut a = Alerts::default();
        let battery = |level: f32| MetricsData {
            battery: Some(crate::metrics::battery::Battery { level, charging: false, on_ac: false, remaining_secs: None, saver: false }),
            ..Default::default()
        };
        let rules = [Rule { enabled: true, metric: Metric::BatteryLevel, above: false, threshold: 15.0, seconds: 0, ..Rule::default() }];
        assert!(a.evaluate(&rules, &battery(0.5), 1.0, false).is_empty());
        assert_eq!(a.evaluate(&rules, &battery(0.1), 1.0, false).len(), 1);
        let off = [Rule { enabled: false, ..rules[0].clone() }];
        assert!(Alerts::default().evaluate(&off, &battery(0.05), 1.0, false).is_empty());
        // a desktop without a battery: nothing
        assert!(Alerts::default().evaluate(&rules, &MetricsData::default(), 1.0, false).is_empty());
    }

    #[test]
    fn battery_charged_only_while_plugged_in() {
        let mut a = Alerts::default();
        let bat = |level: f32, on_ac: bool| MetricsData {
            battery: Some(crate::metrics::battery::Battery { level, charging: on_ac, on_ac, remaining_secs: None, saver: false }),
            ..Default::default()
        };
        let rules = [Rule { enabled: true, metric: Metric::BatteryCharged, above: true, threshold: 80.0, seconds: 0, ..Rule::default() }];
        // on battery at 90 %: not charging, nothing
        assert!(a.evaluate(&rules, &bat(0.9, false), 1.0, false).is_empty());
        assert!(a.evaluate(&rules, &bat(0.79, true), 1.0, false).is_empty());
        // reaching the limit is enough
        assert_eq!(a.evaluate(&rules, &bat(0.80, true), 1.0, false).len(), 1);
        assert!(a.evaluate(&rules, &bat(0.85, true), 1.0, false).is_empty());
        // unplugged, used, plugged in again below the limit: it can fire again
        assert!(a.evaluate(&rules, &bat(0.6, false), 1.0, false).is_empty());
        assert!(a.evaluate(&rules, &bat(0.6, true), 1.0, false).is_empty());
        assert_eq!(a.evaluate(&rules, &bat(0.8, true), 1.0, false).len(), 1);
    }

    #[test]
    fn charged_warns_again_after_unplugging_above_the_rearm_level() {
        let mut a = Alerts::default();
        let bat = |level: f32, on_ac: bool| MetricsData {
            battery: Some(crate::metrics::battery::Battery { level, charging: on_ac, on_ac, remaining_secs: None, saver: false }),
            ..Default::default()
        };
        let rules = [Rule { enabled: true, metric: Metric::BatteryCharged, above: true, threshold: 80.0, seconds: 0, ..Rule::default() }];
        assert_eq!(a.evaluate(&rules, &bat(0.80, true), 1.0, false).len(), 1);
        // unplugged at 80 %, used a little, plugged in at 77 %: charging past 80 % warns again
        assert!(a.evaluate(&rules, &bat(0.79, false), 1.0, false).is_empty());
        assert!(a.evaluate(&rules, &bat(0.77, true), 1.0, false).is_empty());
        assert_eq!(a.evaluate(&rules, &bat(0.80, true), 1.0, false).len(), 1);
    }

    #[test]
    fn low_battery_warns_again_after_a_short_charge() {
        let mut a = Alerts::default();
        let bat = |level: f32, on_ac: bool| MetricsData {
            battery: Some(crate::metrics::battery::Battery { level, charging: on_ac, on_ac, remaining_secs: None, saver: false }),
            ..Default::default()
        };
        let rules = [Rule { enabled: true, metric: Metric::BatteryLevel, above: false, threshold: 15.0, seconds: 0, ..Rule::default() }];
        assert_eq!(a.evaluate(&rules, &bat(0.14, false), 1.0, false).len(), 1);
        // plugged in at 14 %: no card while charging
        assert!(a.evaluate(&rules, &bat(0.14, true), 1.0, false).is_empty());
        assert!(a.evaluate(&rules, &bat(0.18, true), 1.0, false).is_empty());
        // unplugged at 18 %, down to 14 % again
        assert!(a.evaluate(&rules, &bat(0.18, false), 1.0, false).is_empty());
        assert_eq!(a.evaluate(&rules, &bat(0.14, false), 1.0, false).len(), 1);
    }

    #[test]
    fn rules_firing_together_come_one_sample_apart() {
        let mut a = Alerts::default();
        let mut r = rule();
        r.seconds = 0;
        let mut g = r.clone();
        g.metric = Metric::GpuTemp;
        let rules = [r, g];
        let mut m = data(Some(95.0));
        m.gpu_temp = Some(95.0);
        let first = a.evaluate(&rules, &m, 1.0, false);
        assert_eq!(first.len(), 1);
        assert_eq!(first[0].rule.metric, Metric::CpuTemp);
        let second = a.evaluate(&rules, &m, 1.0, false);
        assert_eq!(second.len(), 1);
        assert_eq!(second[0].rule.metric, Metric::GpuTemp);
        assert!(a.evaluate(&rules, &m, 1.0, false).is_empty());
    }

    #[test]
    fn editing_one_rule_leaves_the_others_fired() {
        let mut a = Alerts::default();
        let mut r = rule();
        r.seconds = 0;
        let mut g = r.clone();
        g.metric = Metric::GpuTemp;
        let rules = vec![r, g];
        let mut m = data(Some(95.0));
        m.gpu_temp = Some(95.0);
        assert_eq!(a.evaluate(&rules, &m, 1.0, false).len(), 1);
        assert_eq!(a.evaluate(&rules, &m, 1.0, false).len(), 1);
        let mut edited = rules.clone();
        edited[1].metric = Metric::CpuTemp;
        a.reset_changed(&rules, &edited);
        // only the edited rule starts over (and fires again, now watching the CPU)
        let again = a.evaluate(&edited, &m, 1.0, false);
        assert_eq!(again.len(), 1);
        assert!(a.evaluate(&edited, &m, 1.0, false).is_empty());
    }

    #[test]
    fn a_low_load_limit_can_fire_again() {
        let mut a = Alerts::default();
        let r = Rule { enabled: true, metric: Metric::CpuLoad, above: true, threshold: 5.0, seconds: 0, ..Rule::default() };
        let rules = vec![r];
        let at = |v: f32| MetricsData { cpu_total: v / 100.0, cpu_cores: vec![v / 100.0], ..Default::default() };
        assert_eq!(a.evaluate(&rules, &at(50.0), 1.0, false).len(), 1);
        assert!(a.evaluate(&rules, &at(1.0), 1.0, false).is_empty());
        assert_eq!(a.evaluate(&rules, &at(50.0), 1.0, false).len(), 1);
    }

    #[test]
    fn stepping_a_limit_down_past_the_value_is_one_card() {
        let mut a = Alerts::default();
        let mut r = rule();
        r.seconds = 0;
        r.threshold = 100.0;
        let mut rules = vec![r];
        let m = data(Some(95.0));
        let mut cards = 0;
        for limit in [100.0, 95.0, 90.0, 85.0, 80.0] {
            let before = rules.clone();
            rules[0].threshold = limit;
            a.reset_changed(&before, &rules);
            cards += a.evaluate(&rules, &m, 1.0, false).len();
        }
        assert_eq!(cards, 1);
    }

    #[test]
    fn a_limit_moved_after_its_card_warns_again() {
        use crate::metrics::drives::Drive;
        let bat = |level: f32| MetricsData {
            battery: Some(crate::metrics::battery::Battery { level, charging: false, on_ac: false, remaining_secs: None, saver: false }),
            ..Default::default()
        };
        let step = |a: &mut Alerts, rules: &mut Vec<Rule>, limit: f32| {
            let before = rules.clone();
            rules[0].threshold = limit;
            a.reset_changed(&before, rules);
        };
        // card at 14 %, the limit then lowered to 10 %: the next card at 9 %
        let mut a = Alerts::default();
        let mut rules = vec![Rule { enabled: true, metric: Metric::BatteryLevel, above: false, threshold: 15.0, seconds: 0, ..Rule::default() }];
        assert_eq!(a.evaluate(&rules, &bat(0.14), 1.0, false).len(), 1);
        step(&mut a, &mut rules, 10.0);
        assert!(a.evaluate(&rules, &bat(0.14), 1.0, false).is_empty());
        assert_eq!(a.evaluate(&rules, &bat(0.09), 1.0, false).len(), 1);
        assert!(a.evaluate(&rules, &bat(0.08), 1.0, false).is_empty());
        // the same for a drive, also next to one still past the new limit
        let drive = |name: &str, gb: f32| Drive { name: name.into(), label: String::new(), kind: "", fs: String::new(), readonly: false, free: (gb * GIB) as u64, total: 500 << 30 };
        let drives = |c: f32, d: f32| MetricsData { low_drive: Some(if c < d { drive("C:", c) } else { drive("D:", d) }), fixed_drives: vec![drive("C:", c), drive("D:", d)], ..Default::default() };
        let mut a = Alerts::default();
        let mut rules = vec![Rule { enabled: true, metric: Metric::DiskFree, above: false, threshold: 10.0, seconds: 0, ..Rule::default() }];
        assert_eq!(a.evaluate(&rules, &drives(8.5, 3.0), 1.0, false).len(), 1);
        assert_eq!(a.evaluate(&rules, &drives(8.5, 3.0), 1.0, false)[0].who.as_deref(), Some("C:"));
        step(&mut a, &mut rules, 8.0);
        assert!(a.evaluate(&rules, &drives(8.5, 3.0), 1.0, false).is_empty());
        assert_eq!(a.evaluate(&rules, &drives(7.9, 3.0), 1.0, false)[0].who.as_deref(), Some("C:"));
        assert!(a.evaluate(&rules, &drives(7.0, 3.0), 1.0, false).is_empty());
    }

    #[test]
    fn a_second_hot_drive_or_program_gets_its_own_card() {
        use crate::metrics::{capture::CaptureUse, disks::PhysicalDisk};
        let rules = vec![Rule { enabled: true, metric: Metric::DiskTemp, above: true, threshold: 60.0, seconds: 60, ..Rule::default() }];
        let hot = |hdd: f32, ssd: f32| MetricsData {
            disks: vec![
                PhysicalDisk { index: 0, model: "HDD".into(), temp_c: Some(hdd), ..Default::default() },
                PhysicalDisk { index: 1, model: "SSD".into(), temp_c: Some(ssd), ..Default::default() },
            ],
            ..Default::default()
        };
        let mut a = Alerts::default();
        assert_eq!(a.evaluate(&rules, &hot(61.0, 40.0), 60.0, false)[0].who.as_deref(), Some("HDD"));
        assert!(a.evaluate(&rules, &hot(61.0, 75.0), 30.0, false).is_empty());
        // cooled down before its time: the drive already named gets no second card
        assert!(a.evaluate(&rules, &hot(61.0, 40.0), 60.0, false).is_empty());
        assert!(a.evaluate(&rules, &hot(61.0, 75.0), 30.0, false).is_empty());
        let f = a.evaluate(&rules, &hot(61.0, 75.0), 30.0, false);
        assert_eq!((f[0].who.as_deref(), f[0].value), (Some("SSD"), 75.0));
        assert!(a.evaluate(&rules, &hot(61.0, 75.0), 60.0, false).is_empty());
        // the SSD cools down while the HDD stays hot, then heats up again
        assert!(a.evaluate(&rules, &hot(61.0, 40.0), 60.0, false).is_empty());
        assert_eq!(a.evaluate(&rules, &hot(61.0, 75.0), 60.0, false).len(), 1);
        // the hot one without a reading for a while (the helper restarts), the other cool: no news
        let mut one = Alerts::default();
        assert_eq!(one.evaluate(&rules, &hot(61.0, 40.0), 60.0, false).len(), 1);
        let mut gone = hot(61.0, 40.0);
        gone.disks[0].temp_c = None;
        assert!(one.evaluate(&rules, &gone, 60.0, false).is_empty());
        assert!(one.evaluate(&rules, &hot(61.0, 40.0), 60.0, false).is_empty());
        // without a reading just when the limit is changed: still the drive already named
        let mut lower = rules.clone();
        lower[0].threshold = 59.0;
        a.reset_changed(&rules, &lower);
        let mut asleep = hot(61.0, 75.0);
        asleep.disks[0].temp_c = None;
        assert!(a.evaluate(&lower, &asleep, 60.0, false).is_empty());
        assert!(a.evaluate(&lower, &hot(61.0, 75.0), 60.0, false).is_empty());
        // the microphone: a second program past the limit while the first still runs
        let rules = vec![Rule { enabled: true, metric: Metric::MicInUse, above: true, threshold: 30.0, seconds: 0, ..Rule::default() }];
        let mic = |zoom: u64, discord: u64| MetricsData { mic_use: vec![CaptureUse { app: "Zoom".into(), secs: zoom * 60 }, CaptureUse { app: "Discord".into(), secs: discord * 60 }], ..Default::default() };
        let mut a = Alerts::default();
        assert_eq!(a.evaluate(&rules, &mic(40, 5), 1.0, false)[0].who.as_deref(), Some("Zoom"));
        assert!(a.evaluate(&rules, &mic(50, 15), 1.0, false).is_empty());
        assert_eq!(a.evaluate(&rules, &mic(66, 31), 1.0, false)[0].who.as_deref(), Some("Discord"));
        assert!(a.evaluate(&rules, &mic(67, 32), 1.0, false).is_empty());
    }

    #[test]
    fn a_drive_getting_worse_is_a_new_card() {
        use crate::metrics::DriveHealth;
        let rules = vec![Rule { enabled: true, ..default_rules().into_iter().find(|r| r.metric == Metric::DriveHealth).unwrap() }];
        let m = |a: f32, b: f32| MetricsData {
            drive_health: vec![DriveHealth { index: 0, model: "A".into(), drive: "A".into(), value: a }, DriveHealth { index: 1, model: "B".into(), drive: "B".into(), value: b }],
            ..Default::default()
        };
        let mut al = Alerts::default();
        assert!(al.evaluate(&rules, &m(98.0, 10.0), 1.0, false).is_empty());
        assert!(al.evaluate(&rules, &MetricsData::default(), 1.0, false).is_empty());
        let f = al.evaluate(&rules, &m(98.0, CAUTION), 1.0, false);
        assert_eq!((f[0].who.as_deref(), f[0].value), (Some("B"), CAUTION));
        assert!(al.evaluate(&rules, &m(98.0, CAUTION), 1.0, false).is_empty());
        assert_eq!(al.evaluate(&rules, &m(98.0, BAD), 1.0, false)[0].value, BAD);
        assert_eq!(al.evaluate(&rules, &m(9.0, BAD), 1.0, false)[0].who.as_deref(), Some("A"));
        assert!(al.evaluate(&rules, &m(9.0, BAD), 1.0, false).is_empty());
        // the bad one answers later than the other: not a new one
        let both = m(98.0, BAD);
        let first = MetricsData { drive_health: both.drive_health[..1].to_vec(), ..Default::default() };
        assert!(al.evaluate(&rules, &first, 1.0, false).is_empty());
        assert!(al.evaluate(&rules, &both, 1.0, false).is_empty());
        // well again, then not: a new one
        assert!(al.evaluate(&rules, &m(98.0, 100.0), 1.0, false).is_empty());
        assert_eq!(al.evaluate(&rules, &m(98.0, CAUTION), 1.0, false).len(), 1);
        // well again but worn, just above the limit: the next errors are new too
        assert!(al.evaluate(&rules, &m(98.0, rules[0].threshold + 1.0), 1.0, false).is_empty());
        assert_eq!(al.evaluate(&rules, &m(98.0, CAUTION), 1.0, false).len(), 1);
        // numbered since another one of its model came: still the same drive
        let mut two = m(98.0, CAUTION);
        two.drive_health[1].model = "B #1".into();
        assert!(al.evaluate(&rules, &two, 1.0, false).is_empty());
    }

    #[test]
    fn every_fan_has_its_own_time() {
        use crate::sensorhost::Reading;
        let m = |fans: &[(&str, f32)]| {
            let fan = |&(id, value): &(&str, f32)| Reading { hw_type: "SuperIO".into(), kind: "Fan".into(), id: id.into(), name: id.into(), value, ..Default::default() };
            MetricsData { ext_sensors: fans.iter().map(fan).collect(), ..Default::default() }
        };
        let preset = default_rules().into_iter().find(|r| r.metric == Metric::FanStopped).unwrap();
        let rules = vec![Rule { enabled: true, fans: vec!["a".into(), "b".into()], seconds: 30, ..preset }];
        let mut al = Alerts::default();
        assert!(al.evaluate(&rules, &m(&[("a", 900.0), ("b", 0.0)]), 29.0, false).is_empty());
        let f = al.evaluate(&rules, &m(&[("a", 0.0), ("b", 0.0)]), 1.0, false);
        assert_eq!((f[0].who.as_deref(), f[0].held), (Some("b"), 30.0));
        assert!(al.evaluate(&rules, &m(&[("a", 0.0), ("b", 0.0)]), 28.0, false).is_empty());
        assert_eq!(al.evaluate(&rules, &m(&[("a", 0.0), ("b", 0.0)]), 1.0, false)[0].who.as_deref(), Some("a"));
        // one of them without a value for a while (the helper restarts): not reported again
        assert!(al.evaluate(&rules, &m(&[("a", 900.0)]), 5.0, false).is_empty());
        assert!(al.evaluate(&rules, &m(&[("a", 900.0), ("b", 0.0)]), 60.0, false).is_empty());
    }

    #[test]
    fn only_a_chosen_fan_that_stays_still_is_reported() {
        use crate::sensorhost::Reading;
        let m = |front: f32, cpu: f32| {
            let fan = |id: &str, value: f32| Reading { hw_type: "SuperIO".into(), kind: "Fan".into(), id: id.into(), name: id.into(), value, ..Default::default() };
            MetricsData { ext_sensors: vec![fan("front", front), fan("cpu", cpu)], ..Default::default() }
        };
        let preset = default_rules().into_iter().find(|r| r.metric == Metric::FanStopped).unwrap();
        let none = vec![Rule { enabled: true, ..preset.clone() }];
        let mut a = Alerts::default();
        assert!(a.evaluate(&none, &m(0.0, 0.0), 60.0, false).is_empty());
        let rules = vec![Rule { enabled: true, fans: vec!["cpu".into()], ..preset }];
        let mut a = Alerts::default();
        assert!(a.evaluate(&rules, &m(0.0, 900.0), 60.0, false).is_empty());
        assert!(a.evaluate(&rules, &m(0.0, 0.0), 20.0, false).is_empty());
        assert_eq!(a.evaluate(&rules, &m(0.0, 0.0), 20.0, false).len(), 1);
        assert!(a.evaluate(&rules, &m(0.0, 0.0), 60.0, false).is_empty());
        // chosen by the driver's figure before the helper gave the card's fan its own name
        let card = Reading { hw_type: "GpuNvidia".into(), kind: "Fan".into(), id: "/gpu/fan/1".into(), ..Default::default() };
        let by_driver = vec![Rule { fans: vec!["gpu|builtin".into()], ..rules[0].clone() }];
        assert_eq!(Alerts::default().evaluate(&by_driver, &MetricsData { ext_sensors: vec![card], ..Default::default() }, 60.0, false).len(), 1);
        // turning again, then still again: reported again
        assert!(a.evaluate(&rules, &m(0.0, 900.0), 5.0, false).is_empty());
        assert_eq!(a.evaluate(&rules, &m(0.0, 0.0), 40.0, false).len(), 1);
    }

    #[test]
    fn a_pause_until_morning_ends_the_next_morning() {
        let morning = Pause::Until(360);
        assert_eq!((morning.minutes(120), morning.minutes(1320), morning.minutes(360)), (240, 480, 1440));
        assert_eq!(Pause::Hours(4).minutes(5), 240);
    }

    #[test]
    fn presets_are_off() {
        assert!(default_rules().iter().all(|r| !r.enabled));
    }
}
