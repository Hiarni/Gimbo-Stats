//! The sensors panel: the helper's raw readings as a short translated list per hardware, with
//! running average and peak. Only what a device reports is listed; nothing is estimated.

use super::MetricsData;
use crate::i18n::{t, tf};
use crate::sensorhost::Reading;
use std::collections::HashMap;

#[derive(Clone, Debug, PartialEq)]
pub enum Value {
    /// °C
    Temp(f32),
    /// W
    Power(f32),
    /// V
    Voltage(f32),
    /// MHz, shown in GHz (average CPU clock)
    ClockGhz(f32),
    /// MHz
    ClockMhz(f32),
    /// used / total, MB
    Vram { used_mb: f32, total_mb: f32 },
    /// RPM and, when the board reports it, the duty cycle in percent
    Fan { rpm: f32, control: Option<f32> },
    /// text as it is (memory module details)
    Text(String),
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Style {
    /// label, value and the running figures
    Normal,
    /// a heading line inside a group (one memory module): label and value in the text colour
    Head,
    /// a dim line under a heading (maker and part number), no value
    Info,
}

/// Which running figures a row shows next to its value.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Track {
    None,
    AvgPeak,
    /// recorded (the CPU and GPU panels show it in their table), no figures in the sensors panel
    Quiet,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Row {
    /// stable key for the running figures (independent of the language)
    pub key: String,
    pub label: String,
    pub value: Value,
    pub track: Track,
    pub style: Style,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Group {
    pub title: String,
    pub rows: Vec<Row>,
}

impl Row {
    fn new(key: String, label: String, value: Value, track: Track) -> Row {
        Row { key, label, value, track, style: Style::Normal }
    }

    fn styled(key: String, label: String, value: Value, style: Style) -> Row {
        Row { key, label, value, track: Track::None, style }
    }

    /// The number of a value row (°C, W, V, MHz).
    pub fn number(&self) -> Option<f32> {
        match self.value {
            Value::Temp(v) | Value::Power(v) | Value::ClockGhz(v) | Value::ClockMhz(v) | Value::Voltage(v) => Some(v),
            _ => None,
        }
    }

    /// The number the running figures are kept for (°C, W, MHz); None for untracked rows.
    fn tracked(&self) -> Option<f32> {
        self.number().filter(|_| self.track != Track::None)
    }
}

/// Running average, low and peak of one value.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Stat {
    sum: f64,
    n: u32,
    pub min: f32,
    pub max: f32,
}

impl Stat {
    pub fn add(&mut self, v: f32) {
        if !v.is_finite() {
            return;
        }
        self.max = if self.n == 0 { v } else { self.max.max(v) };
        self.min = if self.n == 0 { v } else { self.min.min(v) };
        self.sum += v as f64;
        self.n = self.n.saturating_add(1);
    }

    /// The average; None before the first value.
    pub fn mean(&self) -> Option<f32> {
        (self.n > 0).then(|| (self.sum / self.n as f64) as f32)
    }

    pub fn avg(&self) -> f32 {
        self.mean().unwrap_or(0.0)
    }
}

/// Running figures of every sensor row since the start.
#[derive(Clone, Debug, Default)]
pub struct SensorStats {
    map: HashMap<String, Stat>,
    /// when the user last reset them (None: they run since the start)
    pub since: Option<(crate::traffic::Day, u32)>,
}

impl SensorStats {
    pub fn reset(&mut self) {
        *self = SensorStats { map: HashMap::new(), since: Some(crate::util::now_stamp()) };
    }

    /// "14:05": since the start or the last reset.
    pub fn since_text(&self) -> String {
        self.since.map_or_else(crate::util::start_text, crate::util::stamp_text)
    }

    pub fn add(&mut self, key: &str, v: f32) {
        if !v.is_finite() {
            return;
        }
        self.map.entry(key.to_string()).or_default().add(v);
    }

    pub fn get(&self, key: &str) -> Option<Stat> {
        self.map.get(key).copied()
    }

    /// Take one sample of every tracked row.
    pub fn record(&mut self, groups: &[Group]) {
        for r in groups.iter().flat_map(|g| g.rows.iter()) {
            if let Some(v) = r.tracked() {
                self.add(&r.key, v);
            }
        }
    }
}

/// A plausible temperature: some boards report 0, -128 or 255 for unconnected probes.
pub(crate) fn temp_ok(v: f32) -> bool {
    v > 0.0 && v < 150.0
}

/// The PhysicalDrive number of a drive sensor: "/ssd/2/temperature/0" -> 2.
pub(crate) fn drive_number(r: &Reading) -> Option<u32> {
    r.id.split('/').nth(2).and_then(|s| s.parse().ok())
}

/// Not the "Warning" / "Critical" limits (70-85 °C) an NVMe drive also reports as temperatures.
pub(crate) fn drive_temp(r: &crate::sensorhost::Reading) -> bool {
    r.kind == "Temperature" && temp_ok(r.value) && !r.name.contains("Warning") && !r.name.contains("Critical")
}

fn find<'a>(rs: &[&'a Reading], kind: &str, names: &[&str]) -> Option<&'a Reading> {
    names.iter().find_map(|n| rs.iter().copied().find(|r| r.kind == kind && r.name == *n))
}

fn value_of(rs: &[&Reading], kind: &str, names: &[&str]) -> Option<f32> {
    find(rs, kind, names).map(|r| r.value)
}

/// "Fan #2" / "GPU Fan 2" → "Fan 2" in the user's language; "CPU Fan" stays as it is,
/// a single "GPU Fan" is just "Fan".
fn fan_label(name: &str) -> String {
    let digits: String = name.chars().rev().take_while(|c| c.is_ascii_digit()).collect::<Vec<_>>().into_iter().rev().collect();
    let generic = {
        let head = name[..name.len() - digits.len()].trim_end_matches(['#', ' ']).to_ascii_lowercase();
        head == "fan" || head == "gpu fan"
    };
    match (generic, digits.is_empty()) {
        (true, false) => tf("popup.fan_n", &[("n", &digits)]),
        (true, true) => t("popup.fan"),
        _ => name.to_string(),
    }
}

/// Fans of one hardware, each with the duty cycle of the control of the same name. `stopped`:
/// also fans at 0 RPM (graphics cards stop theirs when idle; on a board 0 RPM means no fan).
fn fans(rows: &mut Vec<Row>, rs: &[&Reading], key: &str, stopped: bool) {
    for f in rs.iter().filter(|r| r.kind == "Fan" && r.value.is_finite() && (r.value > 0.0 || (stopped && r.value == 0.0))) {
        let control = rs.iter().find(|r| r.kind == "Control" && r.name == f.name && r.value.is_finite()).map(|r| r.value.clamp(0.0, 100.0));
        rows.push(Row::new(format!("{key}|fan|{}", f.name), fan_label(&f.name), Value::Fan { rpm: f.value, control }, Track::None));
    }
}

/// A fan as the fan alert knows it.
pub struct FanNow {
    /// stays the same across restarts: the library's identifier of the sensor
    pub key: String,
    pub label: String,
    pub rpm: f32,
    /// the card's first fan: also known as `DRIVER_FAN`
    by_driver: bool,
}

/// The graphics card's fan as the display driver reports it, while the helper gives none.
const DRIVER_FAN: &str = "gpu|builtin";

impl FanNow {
    pub fn chosen(&self, fans: &[String]) -> bool {
        fans.iter().any(|k| self.is(k))
    }

    /// The same whether the helper or the driver reports the card's fan.
    pub fn id(&self) -> &str {
        if self.by_driver { DRIVER_FAN } else { &self.key }
    }

    pub fn is(&self, key: &str) -> bool {
        self.key == key || (self.by_driver && key == DRIVER_FAN)
    }
}

impl MetricsData {
    /// Every fan reported now, also those standing still (a board lists its empty headers too).
    pub fn fans(&self) -> Vec<FanNow> {
        let of = |gpu: bool| {
            let fits = move |r: &&Reading| r.kind == "Fan" && r.value.is_finite() && if gpu { r.hw_type.starts_with("Gpu") } else { is_board(&r.hw_type) };
            self.ext_sensors.iter().filter(fits)
        };
        let key = |r: &Reading| if r.id.is_empty() { format!("{}|{}", r.hw, r.name) } else { r.id.clone() };
        let mut out: Vec<FanNow> = of(false).map(|r| FanNow { key: key(r), label: fan_label(&r.name), rpm: r.value, by_driver: false }).collect();
        let board = out.len();
        out.extend(of(true).enumerate().map(|(i, r)| FanNow { key: key(r), label: format!("{} \u{00B7} {}", r.hw, fan_label(&r.name)), rpm: r.value, by_driver: i == 0 }));
        // without the helper: the display driver's own figure
        if let (true, Some(rpm)) = (out.len() == board, self.gpu_fan_rpm) {
            let card = if self.gpu_name.is_empty() { t("popup.gpu") } else { self.gpu_name.clone() };
            out.push(FanNow { key: DRIVER_FAN.into(), label: format!("{card} \u{00B7} {}", t("popup.fan")), rpm: rpm as f32, by_driver: true });
        }
        out
    }
}

/// (name, readings) in the helper's order, told apart by identifier so two of a model stay two.
fn hardware<'a>(readings: &'a [Reading], hw_type: &dyn Fn(&str) -> bool) -> Vec<(&'a str, Vec<&'a Reading>)> {
    let mut out: Vec<(&str, &str, Vec<&Reading>)> = Vec::new();
    for r in readings.iter().filter(|r| hw_type(&r.hw_type)) {
        let key = hw_key(r);
        match out.iter_mut().find(|(k, _, _)| *k == key) {
            Some((_, _, v)) => v.push(r),
            None => out.push((key, &r.hw, vec![r])),
        }
    }
    out.into_iter().map(|(_, n, v)| (n, v)).collect()
}

/// Which of the helper's cards is the main GPU, the one shown (strip, alerts, GPU window, VRAM):
/// the one of its name, else the only card left that is not another of Windows' adapters, when it
/// can be this one (Windows sees one card, or that card is of the same maker: the helper names a
/// card differently at times); None: only the driver's own readings are its (an Intel GPU shown,
/// the helper reporting only the NVIDIA card next to it, or only the iGPU next to an Arc card).
pub fn main_gpu<'a>(cards: &[&'a str], m: &MetricsData) -> Option<&'a str> {
    if let Some(n) = cards.iter().find(|n| **n == m.gpu_name) {
        return Some(n);
    }
    // next to another card the integrated graphics are not the one shown by another name,
    // unless the one shown is integrated itself
    let igpu_not_shown = m.gpu_adapters.len() > 1 && !integrated_name(&m.gpu_name);
    let other = |n: &str| m.gpu_adapters.iter().any(|a| a.name == n) || (igpu_not_shown && integrated_name(n));
    let mut one: Vec<&str> = cards.iter().copied().filter(|n| !other(n)).collect();
    one.sort_unstable();
    one.dedup();
    (one.len() == 1 && (m.gpu_adapters.len() <= 1 || gpu_maker(one[0]).is_some_and(|v| Some(v) == gpu_maker(&m.gpu_name)))).then(|| one[0])
}

/// Integrated graphics by name alone ("Intel(R) UHD Graphics 770", "AMD Radeon(TM) Graphics",
/// "AMD Radeon(TM) RX Vega 11 Graphics"); a "Radeon RX 7800 XT", a "Radeon (TM) Pro WX 7100
/// Graphics" and an "Iris(R) Xe MAX" are cards of their own. Some drivers name only the model:
/// "AMD Radeon(TM) 780M" (three digits and an M right after Radeon; not "RX 6800M", "HD 8670M").
fn integrated_name(name: &str) -> bool {
    let n = name.to_ascii_lowercase();
    let after = n.split_once("radeon").and_then(|(_, r)| r.trim_start_matches("(tm)").trim_start().trim_start_matches("(tm)").split_whitespace().next());
    let model = after.and_then(|w| w.strip_suffix('m')).is_some_and(|d| d.len() == 3 && d.bytes().all(|b| b.is_ascii_digit()));
    model || (n.contains("intel") && !n.contains("arc") && !n.contains("xe max")) || (n.contains("radeon") && n.contains("graphics") && !n.contains(" pro w") && (!n.contains(" rx") || n.contains(" rx vega")))
}

fn gpu_maker(name: &str) -> Option<&'static str> {
    let n = name.to_ascii_lowercase();
    [("nvidia", "nvidia"), ("geforce", "nvidia"), ("quadro", "nvidia"), ("amd", "amd"), ("radeon", "amd"), ("intel", "intel"), ("arc", "intel")].into_iter().find(|(k, _)| n.contains(k)).map(|(_, v)| v)
}

/// "gpu|name", a second one of the same model "gpu|name #2", so each keeps its own figures.
fn nth_key(prefix: &str, list: &[(&str, Vec<&Reading>)], i: usize) -> String {
    let name = list[i].0;
    match list[..i].iter().filter(|(n, _)| *n == name).count() {
        0 => format!("{prefix}|{name}"),
        n => format!("{prefix}|{name} #{}", n + 1),
    }
}

/// "/nvme/1/temperature/0" -> "/nvme/1", "/memory/dimm/0/temperature/0" -> "/memory/dimm/0"
/// (the sensor's kind and number off the end); the name when the helper sent no identifier.
fn hw_key(r: &Reading) -> &str {
    r.id.rsplitn(3, '/').nth(2).filter(|k| !k.is_empty()).unwrap_or(&r.hw)
}

fn is_board(hw_type: &str) -> bool {
    matches!(hw_type, "Motherboard" | "SuperIO" | "EmbeddedController")
}

fn cpu_power(rs: &[&Reading]) -> Option<f32> {
    value_of(rs, "Power", &["Package", "CPU Package"]).filter(|v| *v > 0.0)
}

fn gpu_power(rs: &[&Reading]) -> Option<f32> {
    value_of(rs, "Power", &["GPU Package", "GPU Power", "GPU PPT", "GPU Board Power"]).filter(|v| *v > 0.0)
}

/// Integrated graphics draw from the CPU package: counting them would add their power twice.
/// Core Ultra's "Intel Arc Graphics" is one too (the helper marks it in its identifier).
pub fn integrated_gpu(r: &Reading, name: &str) -> bool {
    r.id.starts_with("/gpu-intel-integrated") || integrated_name(name)
}

/// Best first; shared with `MetricsData::apply_helper` so strip and panel show the same sensor.
pub(crate) const GPU_MAIN_TEMP: [&str; 2] = ["GPU Core", "GPU Edge"];
pub(crate) const CPU_MAIN_TEMP: [&str; 5] = ["CPU Package", "Core (Tctl/Tdie)", "Core (Tdie)", "Core (Tctl)", "Core Average"];

fn cpu_group(key: String, name: &str, rs: &[&Reading], board_vcore: Option<f32>) -> Group {
    let mut rows = Vec::new();
    let main = find(rs, "Temperature", &CPU_MAIN_TEMP).filter(|r| temp_ok(r.value));
    if let Some(r) = main {
        rows.push(Row::new(format!("{key}|temp"), t("popup.temperature"), Value::Temp(r.value), Track::AvgPeak));
    }
    // one row per CCD (AMD): "CCD1 (Tdie)" → "CCD1"
    for r in rs.iter().filter(|r| r.kind == "Temperature" && r.name.starts_with("CCD") && !r.name.starts_with("CCDs") && temp_ok(r.value)) {
        let label = r.name.trim_end_matches(" (Tdie)").to_string();
        rows.push(Row::new(format!("{key}|{}", r.name), label, Value::Temp(r.value), Track::AvgPeak));
    }
    if let Some(v) = value_of(rs, "Temperature", &["Core Max", "CCDs Max (Tdie)"]).filter(|v| temp_ok(*v)) {
        rows.push(Row::new(format!("{key}|cores_max"), t("popup.cores_max"), Value::Temp(v), Track::AvgPeak));
    }
    let avg = find(rs, "Temperature", &["Core Average", "CCDs Average (Tdie)"]).filter(|r| temp_ok(r.value));
    if let Some(r) = avg.filter(|r| main.is_none_or(|m| m.name != r.name)) {
        rows.push(Row::new(format!("{key}|cores_avg"), t("popup.cores_avg"), Value::Temp(r.value), Track::AvgPeak));
    }
    let vcore = value_of(rs, "Voltage", &["Core (SVI3 TFN)", "Core (SVI2 TFN)", "Core", "CPU Core"]).filter(|v| *v > 0.0).or(board_vcore);
    if let Some(v) = vcore {
        rows.push(Row::new(format!("{key}|voltage"), t("popup.voltage"), Value::Voltage(v), Track::Quiet));
    }
    if let Some(v) = cpu_power(rs) {
        rows.push(Row::new(format!("{key}|power"), t("popup.power"), Value::Power(v), Track::AvgPeak));
    }
    // average of the per-core clocks ("Core #1", "CPU Core #1", "P-Core #1", "E-Core #1"), not
    // AMD's second "Core #1 (Effective)" per core
    let clocks: Vec<f32> = rs.iter().filter(|r| r.kind == "Clock" && r.name.contains("Core #") && !r.name.ends_with(')') && r.value > 0.0).map(|r| r.value).collect();
    if !clocks.is_empty() {
        let avg = clocks.iter().sum::<f32>() / clocks.len() as f32;
        rows.push(Row::new(format!("{key}|clock_avg"), t("popup.clock_avg"), Value::ClockGhz(avg), Track::AvgPeak));
    }
    Group { title: if name.is_empty() { t("popup.cpu") } else { name.to_string() }, rows }
}

fn gpu_group(key: String, name: &str, rs: &[&Reading]) -> Group {
    let mut rows = Vec::new();
    let temps: [(&str, &[&str]); 3] = [
        ("popup.temperature", &GPU_MAIN_TEMP),
        ("popup.hotspot", &["GPU Hot Spot", "GPU Hotspot", "GPU Junction"]),
        ("popup.vram_temp", &["GPU Memory Junction", "GPU Memory"]),
    ];
    for (label, names) in temps {
        if let Some(v) = value_of(rs, "Temperature", names).filter(|v| temp_ok(*v)) {
            rows.push(Row::new(format!("{key}|{label}"), t(label), Value::Temp(v), Track::AvgPeak));
        }
    }
    if let Some(v) = gpu_power(rs) {
        rows.push(Row::new(format!("{key}|power"), t("popup.power"), Value::Power(v), Track::AvgPeak));
    }
    if let Some(v) = value_of(rs, "Clock", &["GPU Core"]).filter(|v| *v > 0.0) {
        rows.push(Row::new(format!("{key}|clock"), t("popup.clock"), Value::ClockMhz(v), Track::AvgPeak));
    }
    if let Some(v) = value_of(rs, "Clock", &["GPU Memory"]).filter(|v| *v > 0.0) {
        rows.push(Row::new(format!("{key}|memory_clock"), t("popup.memory_clock"), Value::ClockMhz(v), Track::AvgPeak));
    }
    let used = value_of(rs, "SmallData", &["GPU Memory Used", "D3D Dedicated Memory Used"]);
    let total = value_of(rs, "SmallData", &["GPU Memory Total", "D3D Dedicated Memory Total"])
        .or_else(|| Some(used? + value_of(rs, "SmallData", &["GPU Memory Free", "D3D Dedicated Memory Free"])?));
    if let (Some(used_mb), Some(total_mb)) = (used, total) {
        if total_mb > 0.0 {
            rows.push(Row::new(format!("{key}|vram"), "VRAM".into(), Value::Vram { used_mb, total_mb }, Track::None));
        }
    }
    fans(&mut rows, rs, &key, true);
    Group { title: if name.is_empty() { t("popup.gpu") } else { name.to_string() }, rows }
}

/// Clock cycles of a time in ns at a cycle time of `tck` ns (JEDEC rounds up; a little slack for
/// values stored in fine steps). DDR5 (no DDR4 is as fast by JEDEC) stores the cycle time cut to
/// whole picoseconds and has a rule of its own for that: 0.3 % off, then the next whole number.
fn cycles(ns: f32, tck: f32) -> u32 {
    if tck < DDR5_TCK {
        return (ns * 0.997 / tck).floor() as u32 + 1;
    }
    (ns / tck - 0.025).ceil().max(1.0) as u32
}

const DDR5_TCK: f32 = 0.6;

/// The CAS latency; DDR5 has even ones only.
fn cas_latency(ns: f32, tck: f32) -> u32 {
    let n = cycles(ns, tck);
    if tck < DDR5_TCK { n.next_multiple_of(2) } else { n }
}

/// Per module: slot, size, type, speed (SMBIOS), maker, the controller's active timings (AMD),
/// the SPD's standard timings and its temperature.
fn memory_rows(m: &MetricsData) -> Vec<Row> {
    let readings = &m.ext_sensors;
    // the SPD chips, one hardware entry per module
    let spd: Vec<(&str, Vec<&Reading>)> = hardware(readings, &|t| t == "Memory")
        .into_iter()
        .filter(|(_, rs)| rs.iter().any(|r| r.kind == "Timing" || r.kind == "Temperature"))
        .collect();
    // active timings per memory controller channel: "UMC0 tCL", ...
    let mut umc: Vec<(String, HashMap<String, f32>)> = Vec::new();
    for r in readings.iter().filter(|r| r.hw_type == "MemoryController" && r.kind == "MemTiming") {
        let Some((ch, name)) = r.name.split_once(' ') else { continue };
        match umc.iter_mut().find(|(c, _)| c == ch) {
            Some((_, map)) => {
                map.insert(name.to_string(), r.value);
            }
            None => umc.push((ch.to_string(), HashMap::from([(name.to_string(), r.value)]))),
        }
    }
    let modules = &m.mem_modules;
    let n = modules.len().max(spd.len());
    let active = |i: usize| -> Option<(String, Option<String>)> {
        // one channel per module when the counts agree, else the first (the controller runs all
        // channels alike)
        let (_, t) = if umc.len() == n { umc.get(i)? } else { umc.first()? };
        let g = |k: &str| t.get(k).map(|v| v.round() as u32);
        let s = format!("CL{} \u{00B7} {}-{}-{}", g("tCL")?, g("tRCD")?, g("tRP")?, g("tRAS")?);
        // the helper reads both where DDR4 has them; with DDR5 part of the clock is there
        let ddr5 = modules.iter().any(|x| x.mem_type.contains("DDR5"));
        let mut tag = g("CR").filter(|_| !ddr5).map(|cr| format!("{cr}T"));
        if g("GDM") == Some(1) && !ddr5 {
            tag = Some(match tag {
                Some(t) => format!("{t} GDM"),
                None => "GDM".into(),
            });
        }
        Some((s, tag))
    };
    let jedec = |rs: &[&Reading]| -> Option<String> {
        let v = |prefix: &str| rs.iter().find(|r| r.kind == "Timing" && r.name.starts_with(prefix)).map(|r| r.value).filter(|v| *v > 0.0);
        let tck = v("tCKAVGmin")?;
        let mts = jedec_mts(tck);
        Some(format!(
            "{mts} \u{00B7} CL{} \u{00B7} {}-{}-{}",
            cas_latency(v("tAA")?, tck),
            cycles(v("tRCD")?, tck),
            cycles(v("tRP")?, tck),
            cycles(v("tRAS")?, tck)
        ))
    };
    // (DDR5 modules also report the probe's resolution and limits as temperatures)
    let limit = |n: &str| ["Resolution", "Limit", "Critical"].iter().any(|w| n.contains(w));
    let temp = |rs: &[&Reading]| rs.iter().find(|r| r.kind == "Temperature" && temp_ok(r.value) && !limit(&r.name)).map(|r| r.value);
    // without the helper at full rights nobody knows whether there is a probe
    let read = m.helper.running && m.helper.elevated && m.helper.pawnio && !m.helper.waiting;

    let mut rows = Vec::new();
    // every chip belongs to one module: two identical modules (the same part number, as in
    // most kits) have chips named alike ("… (#0)", "… (#1)") and must not both get the first
    let mut used = vec![false; spd.len()];
    // the SPD chip of each module: by part number for all of them first (one whose chip was not
    // read must not take another's; two of the same kind cannot be told apart), then by
    // position, else the next free one
    let mut chips: Vec<Option<usize>> = (0..n)
        .map(|i| {
            let p = modules.get(i).map(|md| md.part.trim()).filter(|p| !p.is_empty())?;
            let k = (0..spd.len()).find(|&k| !used[k] && spd[k].0.contains(p))?;
            used[k] = true;
            Some(k)
        })
        .collect();
    for (i, chip) in chips.iter_mut().enumerate().filter(|(_, c)| c.is_none()) {
        *chip = (i < spd.len() && !used[i]).then_some(i).or_else(|| (0..spd.len()).find(|&k| !used[k]));
        if let Some(k) = *chip {
            used[k] = true;
        }
    }
    for (i, chip) in chips.into_iter().enumerate() {
        let md = modules.get(i);
        let chip = chip.map(|k| &spd[k]);
        let key = format!("memory|{i}");
        let (head, desc, maker) = match md {
            Some(md) => {
                let mut slot = if md.slot.trim().is_empty() { md.bank.trim().to_string() } else { md.slot.trim().to_string() };
                if let Some(ch) = super::smbios::channel(&md.bank).filter(|_| !md.slot.trim().is_empty()) {
                    // boards that count the slots per channel name them alike ("DIMM 0" on channel A
                    // and on channel B): then the channel alone tells them apart
                    let shared = modules.iter().filter(|o| o.slot.trim() == md.slot.trim()).count() > 1;
                    slot = if shared { ch } else { format!("{slot} \u{00B7} {ch}") };
                }
                let head = if md.size > 0 { format!("{slot} \u{00B7} {}", super::smbios::module_size(md.size)) } else { slot };
                let mut desc = Vec::new();
                if !md.mem_type.is_empty() {
                    desc.push(md.mem_type.to_string());
                }
                let speed = if md.configured_speed > 0 { md.configured_speed } else { md.speed };
                if speed > 0 {
                    desc.push(format!("{speed} MT/s"));
                }
                // the maker from the SPD chip ("Lexar Co Limited - LD4AU…") when SMBIOS has none
                let spd_maker = chip.and_then(|c| c.0.split_once(" - ")).map(|(m, _)| m.trim()).unwrap_or("");
                let made = if super::smbios::placeholder(md.manufacturer.trim()) { spd_maker } else { md.manufacturer.trim() };
                let maker: Vec<&str> = [made, md.part.trim()].into_iter().filter(|s| !super::smbios::placeholder(s)).collect();
                (head, desc.join(" \u{00B7} "), maker.join(" "))
            }
            None => (chip.map(|c| c.0.to_string()).unwrap_or_default(), String::new(), String::new()),
        };
        rows.push(Row::styled(format!("{key}|head"), head, Value::Text(desc), Style::Head));
        if !maker.is_empty() {
            rows.push(Row::styled(format!("{key}|maker"), maker, Value::Text(String::new()), Style::Info));
        }
        if let Some((a, tag)) = active(i) {
            let mut r = Row::new(format!("{key}|active"), t("popup.timings_active"), Value::Text(a), Track::None);
            r.label = match tag {
                Some(tag) => format!("{}\t{tag}", r.label),
                None => r.label,
            };
            rows.push(r);
        }
        if let Some(j) = chip.and_then(|c| jedec(&c.1)) {
            rows.push(Row::new(format!("{key}|jedec"), t("popup.timings_jedec"), Value::Text(j), Track::None));
        }
        match chip.and_then(|c| temp(&c.1)) {
            Some(v) => rows.push(Row::new(format!("{key}|temp"), t("popup.temperature"), Value::Temp(v), Track::AvgPeak)),
            None if read => rows.push(Row::new(format!("{key}|temp"), t("popup.temperature"), Value::Text(t("popup.no_sensor")), Track::None)),
            None => {}
        }
    }
    rows
}

pub fn build(m: &MetricsData) -> Vec<Group> {
    let readings = &m.ext_sensors;
    let mut groups = Vec::new();

    let cpus = hardware(readings, &|t| t == "Cpu");
    let gpus = hardware(readings, &|t| t.starts_with("Gpu"));
    let boards: Vec<&Reading> = readings.iter().filter(|r| is_board(&r.hw_type)).collect();

    // whole-system power: CPU packages plus dedicated GPUs, or what the battery delivers
    let mut system = Vec::new();
    let cpu_w: Vec<f32> = cpus.iter().filter_map(|(_, rs)| cpu_power(rs)).collect();
    if !cpu_w.is_empty() {
        let gpu_w: f32 = gpus.iter().filter(|(name, rs)| !integrated_gpu(rs[0], name)).filter_map(|(_, rs)| gpu_power(rs)).sum();
        let total = cpu_w.iter().sum::<f32>() + gpu_w;
        system.push(Row::new("system|power_total".into(), t("popup.power_total"), Value::Power(total), Track::AvgPeak));
    }
    if let (Some(b), Some(d)) = (m.battery, m.battery_detail) {
        if !b.on_ac && !b.charging && d.rate_mw < 0 {
            let w = d.rate_mw.unsigned_abs() as f32 / 1000.0;
            system.push(Row::new("system|power_battery".into(), t("popup.power_battery"), Value::Power(w), Track::AvgPeak));
        }
    }
    if !system.is_empty() {
        groups.push(Group { title: t("popup.system"), rows: system });
    }

    // the board's CPU voltage when the CPU itself does not report one (Intel)
    let board_vcore = value_of(&boards, "Voltage", &["Vcore", "CPU VCore", "VCore", "CPU Core"]).filter(|v| *v > 0.0);
    for (i, (name, rs)) in cpus.iter().enumerate() {
        let g = cpu_group(nth_key("cpu", &cpus, i), name, rs, if i == 0 { board_vcore } else { None });
        if !g.rows.is_empty() {
            groups.push(g);
        }
    }

    let main_gpu = main_gpu(&gpus.iter().map(|(n, _)| *n).collect::<Vec<_>>(), m);
    for (i, (name, rs)) in gpus.iter().enumerate() {
        let key = nth_key("gpu", &gpus, i);
        // Windows' VRAM figure is that of the main card: the first of its name
        let main = Some(*name) == main_gpu && !gpus[..i].iter().any(|(n, _)| n == name);
        let mut g = gpu_group(key, name, rs);
        if main && m.vram_used > 0 {
            const MB: f32 = 1024.0 * 1024.0;
            for r in g.rows.iter_mut() {
                if let Value::Vram { used_mb, total_mb } = &mut r.value {
                    *used_mb = m.vram_used as f32 / MB;
                    if m.vram_total > 0 {
                        *total_mb = m.vram_total as f32 / MB;
                    }
                }
            }
        }
        // a single GPU whose sensors the helper reads without a core temperature (some laptop
        // and Intel GPUs): the display driver's own one
        if main && !g.rows.iter().any(|r| r.key.ends_with("|popup.temperature")) {
            if let Some(v) = m.gpu_temp.filter(|v| temp_ok(*v)) {
                g.rows.insert(0, Row::new(format!("gpu|{name}|popup.temperature"), t("popup.temperature"), Value::Temp(v), Track::AvgPeak));
            }
        }
        if !g.rows.is_empty() {
            groups.push(g);
        }
    }
    if main_gpu.is_none() {
        // without the helper's readings of the card shown: the display driver's temperature and fan
        let mut rows = Vec::new();
        if let Some(v) = m.gpu_temp.filter(|v| temp_ok(*v)) {
            rows.push(Row::new("gpu|builtin|temp".into(), t("popup.temperature"), Value::Temp(v), Track::AvgPeak));
        }
        if let Some(rpm) = m.gpu_fan_rpm {
            rows.push(Row::new("gpu|builtin|fan".into(), t("popup.fan"), Value::Fan { rpm: rpm as f32, control: None }, Track::None));
        }
        if !rows.is_empty() {
            let title = if m.gpu_name.is_empty() { t("popup.gpu") } else { m.gpu_name.clone() };
            groups.push(Group { title, rows });
        }
    }

    // mainboard: Super I/O and embedded controller temperatures and fans; the CPU's own probe
    // and "distance to TjMax" are in the CPU group already
    let mut board: Vec<Row> = Vec::new();
    let mut bases: Vec<String> = Vec::new();
    // chip by chip: a board with two Super I/O chips the library names alike ("Temperature #1",
    // "Fan #1" on both) keeps each sensor's own average and peak, each fan its own control
    for (_, rs) in hardware(readings, &is_board) {
        let mut chip = Vec::new();
        for r in rs.iter().filter(|r| r.kind == "Temperature" && temp_ok(r.value)) {
            if r.name.contains("Distance") || r.name == "CPU" || r.name == "CPU Core" {
                continue;
            }
            chip.push(Row::new(format!("board|{}", r.name), r.name.clone(), Value::Temp(r.value), Track::AvgPeak));
        }
        fans(&mut chip, &rs, "board", false);
        for mut row in chip {
            // the first chip keeps the plain keys, so hidden and moved rows keep their place
            let taken = bases.iter().filter(|b| **b == row.key).count();
            bases.push(row.key.clone());
            if taken > 0 {
                row.key = format!("{} #{}", row.key, taken + 1);
            }
            board.push(row);
        }
    }
    if !board.is_empty() {
        groups.push(Group { title: t("popup.mainboard"), rows: board });
    }

    let memory = memory_rows(m);
    if !memory.is_empty() {
        groups.push(Group { title: t("popup.memory"), rows: memory });
    }

    // drives: Windows' own reading first, the helper's SMART value for any other drive
    let mut drives: Vec<Row> = m
        .disks
        .iter()
        .filter_map(|d| d.temp_c.filter(|v| temp_ok(*v)).map(|v| Row::new(format!("builtin|{}", d.key), d.model.clone(), Value::Temp(v), Track::AvgPeak)))
        .collect();
    let mut seen: Vec<&str> = Vec::new();
    for (name, rs) in hardware(readings, &|t| t == "Storage") {
        // a second drive of the same model: its own row (and key)
        let n = seen.iter().filter(|s| **s == name).count();
        seen.push(name);
        // skip the drives Windows already shows ("NVMe MSI M450 1TB" there is "MSI M450 1TB"
        // here): by the PhysicalDrive number in "/ssd/2/…", as `disk_temp` pairs them (two of a
        // model, only one with a Windows value); without one, as many as Windows shows
        let shown = |d: &&super::disks::PhysicalDisk| d.temp_c.is_some() && super::same_drive_name(&d.model, name);
        let number = rs.first().and_then(|r| drive_number(r));
        let skip = match number {
            Some(k) => m.disks.iter().filter(shown).any(|d| d.index == k),
            None => n < m.disks.iter().filter(shown).count(),
        };
        if skip {
            continue;
        }
        if let Some(r) = rs.iter().find(|r| drive_temp(r)) {
            let key = if n == 0 { format!("storage|{name}") } else { format!("storage|{name} #{}", n + 1) };
            drives.push(Row::new(key, name.to_string(), Value::Temp(r.value), Track::AvgPeak));
        }
    }
    if !drives.is_empty() {
        groups.push(Group { title: t("popup.drives"), rows: drives });
    }
    groups
}

/// MT/s of a JEDEC cycle time in ns. Speeds come in thirds of 100 (2133, 2666, 2933) as well
/// as hundreds, and DDR5's 0.333 ns gives 6006: rounded to the nearest third of 100.
fn jedec_mts(tck: f32) -> u32 {
    // the chip stores whole picoseconds, cut off (0.277 for DDR5-7200's 0.2778)
    let tck = tck + 0.0005;
    ((2000.0 / tck * 3.0 / 100.0).round() * 100.0 / 3.0) as u32
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_main_gpu_is_the_same_card_in_every_window() {
        use crate::metrics::gpu::AdapterInfo;
        let ad = |n: &str| AdapterInfo { name: n.into(), vendor_id: 0, device_id: 0, dedicated: 0, driver: String::new() };
        let mut m = MetricsData { gpu_name: "AMD Radeon RX 7800 XT".into(), ..Default::default() };
        m.gpu_adapters = vec![ad("AMD Radeon RX 7800 XT"), ad("NVIDIA GeForce RTX 3060")];
        // the helper reports only the NVIDIA card next to the AMD one shown: not the main one
        assert_eq!(main_gpu(&["NVIDIA GeForce RTX 3060"], &m), None);
        // an Arc card shown, the helper reporting only the iGPU of the same maker: not it either;
        // with the Arc card under another name next to the iGPU: the Arc card
        let mut arc = MetricsData { gpu_name: "Intel(R) Arc(TM) A770 Graphics".into(), ..Default::default() };
        arc.gpu_adapters = vec![ad("Intel(R) Arc(TM) A770 Graphics"), ad("Intel(R) UHD Graphics 770")];
        assert_eq!(main_gpu(&["Intel(R) UHD Graphics 770"], &arc), None);
        assert_eq!(main_gpu(&["Intel(R) UHD Graphics 770", "Intel Arc A770"], &arc), Some("Intel Arc A770"));
        // the iGPU under another name than Windows gives it: still not the Arc card
        assert_eq!(main_gpu(&["Intel UHD Graphics 770"], &arc), None);
        // but it is when the iGPU is the card shown
        let mut uhd = MetricsData { gpu_name: "Intel(R) UHD Graphics 770".into(), ..Default::default() };
        uhd.gpu_adapters = vec![ad("Intel(R) UHD Graphics 770"), ad("NVIDIA GeForce RTX 3060")];
        assert_eq!(main_gpu(&["Intel UHD Graphics 770", "NVIDIA GeForce RTX 3060"], &uhd), Some("Intel UHD Graphics 770"));
        // its own name, or the only card of the same maker named differently
        assert_eq!(main_gpu(&["NVIDIA GeForce RTX 3060", "AMD Radeon RX 7800 XT"], &m), Some("AMD Radeon RX 7800 XT"));
        assert_eq!(main_gpu(&["AMD Radeon RX 7800 XT Graphics"], &m), Some("AMD Radeon RX 7800 XT Graphics"));
        // Windows sees one card: the helper's only one is it
        m.gpu_adapters.truncate(1);
        assert_eq!(main_gpu(&["Radeon 7800"], &m), Some("Radeon 7800"));
    }

    #[test]
    fn every_fan_can_be_watched_also_one_standing_still() {
        let fan = |hw: &str, hw_type: &str, id: &str, name: &str, value: f32| Reading { hw: hw.into(), hw_type: hw_type.into(), kind: "Fan".into(), id: id.into(), name: name.into(), value, ..Default::default() };
        let mut m = MetricsData { gpu_fan_rpm: Some(900), ..Default::default() };
        m.ext_sensors = vec![fan("Nuvoton", "SuperIO", "/lpc/fan/0", "Fan #1", 0.0), fan("Nuvoton", "SuperIO", "/lpc/fan/1", "Fan #2", 700.0)];
        // the driver's own figure stands in for a card the helper gives no fan of
        let keys = |m: &MetricsData| m.fans().into_iter().map(|f| f.key).collect::<Vec<_>>();
        assert_eq!(keys(&m), ["/lpc/fan/0", "/lpc/fan/1", "gpu|builtin"]);
        m.ext_sensors.push(fan("RTX", "GpuNvidia", "/gpu/fan/1", "GPU Fan 1", 0.0));
        assert_eq!(keys(&m), ["/lpc/fan/0", "/lpc/fan/1", "/gpu/fan/1"]);
        assert_eq!(m.fans()[0].rpm, 0.0);
    }

    #[test]
    fn gpu_makers_by_name() {
        assert_eq!(gpu_maker("NVIDIA GeForce RTX 4070 SUPER"), Some("nvidia"));
        assert_eq!(gpu_maker("AMD Radeon(TM) Graphics"), Some("amd"));
        assert_eq!(gpu_maker("Intel(R) UHD Graphics 770"), Some("intel"));
        assert_eq!(gpu_maker("Microsoft Basic Render Driver"), None);
    }

    use crate::sensorhost::HelperInfo;

    fn r(hw_type: &str, hw: &str, kind: &str, name: &str, value: f32) -> Reading {
        Reading { hw_type: hw_type.into(), hw: hw.into(), kind: kind.into(), name: name.into(), value, id: String::new() }
    }

    #[test]
    fn integrated_graphics_by_one_rule() {
        let igpu = |t: &str, n: &str| integrated_gpu(&r(t, n, "Power", "GPU Package", 5.0), n);
        assert!(igpu("GpuAmd", "AMD Radeon(TM) Graphics"));
        assert!(igpu("GpuAmd", "AMD Radeon(TM) RX Vega 11 Graphics"));
        assert!(igpu("GpuAmd", "AMD Radeon(TM) 610M") && igpu("GpuAmd", "AMD Radeon (TM) 780M") && igpu("GpuAmd", "AMD Radeon 890M"));
        assert!(!igpu("GpuAmd", "AMD Radeon RX 6800M") && !igpu("GpuAmd", "AMD Radeon HD 8670M") && !igpu("GpuAmd", "AMD Radeon R9 380M") && !igpu("GpuAmd", "Radeon"));
        assert!(igpu("GpuIntel", "Intel(R) UHD Graphics 770"));
        assert!(!igpu("GpuAmd", "AMD Radeon RX 7800 XT Graphics"));
        assert!(!igpu("GpuIntel", "Intel(R) Arc(TM) A770 Graphics"));
        assert!(!igpu("GpuNvidia", "NVIDIA GeForce RTX 4070"));
        assert!(!igpu("GpuAmd", "Radeon (TM) Pro WX 7100 Graphics"));
        assert!(!igpu("GpuIntel", "Intel(R) Iris(R) Xe MAX Graphics"));
        assert!(igpu("GpuIntel", "Intel(R) Iris(R) Xe Graphics"));
        // Core Ultra's Arc graphics, marked by the helper
        let mut arc = r("GpuIntel", "Intel(R) Arc(TM) Graphics", "Power", "GPU Package", 5.0);
        arc.id = "/gpu-intel-integrated/0/power/0".into();
        assert!(integrated_gpu(&arc, "Intel(R) Arc(TM) Graphics"));
        // the Vega iGPU is not taken for the main card next to a GeForce
        assert!(integrated_name("AMD Radeon(TM) RX Vega 11 Graphics"));
    }

    #[test]
    fn two_drives_of_the_same_model_stay_two() {
        let mut a = r("Storage", "Samsung SSD 970 EVO Plus 1TB", "Temperature", "Temperature", 40.0);
        a.id = "/nvme/0/temperature/0".into();
        let mut b = r("Storage", "Samsung SSD 970 EVO Plus 1TB", "Temperature", "Temperature", 50.0);
        b.id = "/nvme/1/temperature/0".into();
        let rs = vec![a, b];
        let hw = hardware(&rs, &|t| t == "Storage");
        assert_eq!(hw.len(), 2);
        assert_eq!((hw[0].1[0].value, hw[1].1[0].value), (40.0, 50.0));
        // without identifiers (an old helper) the name still groups them
        let rs: Vec<Reading> = rs.into_iter().map(|mut x| { x.id.clear(); x }).collect();
        assert_eq!(hardware(&rs, &|t| t == "Storage").len(), 1);
    }

    #[test]
    fn a_twin_drive_is_skipped_by_its_number_not_by_the_count() {
        let disk = |index: u32, temp_c: Option<f32>| crate::metrics::disks::PhysicalDisk {
            index,
            model: "Samsung SSD 980 1TB".into(),
            key: format!("Samsung SSD 980 1TB #{index}"),
            bus: "NVMe",
            size: 0,
            read_bps: 0.0,
            write_bps: 0.0,
            enabled: true,
            temp_c,
            temp_misses: 0,
            ssd: Some(true),
            letters: Vec::new(),
        };
        let reading = |n: u32, v: f32| {
            let mut x = r("Storage", "Samsung SSD 980 1TB", "Temperature", "Temperature", v);
            x.id = format!("/nvme/{n}/temperature/0");
            x
        };
        // the USB one (PhysicalDrive1) has no Windows value, the internal one (2) has
        let m = MetricsData { disks: vec![disk(1, None), disk(2, Some(38.0))], ext_sensors: vec![reading(1, 31.0), reading(2, 39.0)], ..Default::default() };
        let rows: Vec<(String, f32)> = build(&m)
            .into_iter()
            .flat_map(|g| g.rows)
            .filter(|r| r.key.starts_with("builtin|") || r.key.starts_with("storage|"))
            .filter_map(|r| match r.value {
                Value::Temp(v) => Some((r.key, v)),
                _ => None,
            })
            .collect();
        let temps: Vec<f32> = rows.iter().map(|r| r.1).collect();
        assert_eq!(temps, vec![38.0, 31.0], "{rows:?}");
    }

    #[test]
    fn two_cards_of_the_same_model_keep_their_own_keys() {
        let card = |n: u32, v: f32| {
            let mut x = r("GpuNvidia", "NVIDIA GeForce RTX 4070", "Temperature", "GPU Core", v);
            x.id = format!("/gpu-nvidia/{n}/temperature/0");
            x
        };
        let rs = vec![card(0, 40.0), card(1, 60.0)];
        let gpus = hardware(&rs, &|t| t.starts_with("Gpu"));
        assert_eq!(nth_key("gpu", &gpus, 0), "gpu|NVIDIA GeForce RTX 4070");
        assert_eq!(nth_key("gpu", &gpus, 1), "gpu|NVIDIA GeForce RTX 4070 #2");
    }

    #[test]
    fn the_drivers_temperature_stays_when_the_helper_reports_only_another_card() {
        use crate::metrics::gpu::AdapterInfo;
        let ad = |n: &str| AdapterInfo { name: n.into(), vendor_id: 0, device_id: 0, dedicated: 0, driver: String::new() };
        let mut m = MetricsData { gpu_name: "Intel(R) UHD Graphics 770".into(), gpu_temp: Some(48.0), ..Default::default() };
        m.gpu_adapters = vec![ad("Intel(R) UHD Graphics 770"), ad("NVIDIA GeForce RTX 4070 SUPER")];
        m.ext_sensors = sample();
        let groups = build(&m);
        assert!(groups.iter().flat_map(|g| g.rows.iter()).any(|r| r.key == "gpu|builtin|temp" && r.value == Value::Temp(48.0)));
        // and not under the NVIDIA card
        assert!(!groups.iter().flat_map(|g| g.rows.iter()).any(|r| r.key.starts_with("gpu|NVIDIA") && r.value == Value::Temp(48.0)));
    }

    fn sample() -> Vec<Reading> {
        vec![
            r("Cpu", "AMD Ryzen 7 5700X", "Temperature", "Core (Tctl/Tdie)", 62.0),
            r("Cpu", "AMD Ryzen 7 5700X", "Temperature", "CCD1 (Tdie)", 36.0),
            r("Cpu", "AMD Ryzen 7 5700X", "Voltage", "Core (SVI2 TFN)", 1.144),
            r("Cpu", "AMD Ryzen 7 5700X", "Power", "Package", 46.7),
            r("Cpu", "AMD Ryzen 7 5700X", "Clock", "Core #1", 2000.0),
            r("Cpu", "AMD Ryzen 7 5700X", "Clock", "Core #2", 2100.0),
            r("Cpu", "AMD Ryzen 7 5700X", "Clock", "Bus Speed", 100.0),
            r("GpuNvidia", "NVIDIA GeForce RTX 4070 SUPER", "Temperature", "GPU Core", 41.0),
            r("GpuNvidia", "NVIDIA GeForce RTX 4070 SUPER", "Temperature", "GPU Hot Spot", 52.0),
            r("GpuNvidia", "NVIDIA GeForce RTX 4070 SUPER", "Temperature", "GPU Memory Junction", 46.0),
            r("GpuNvidia", "NVIDIA GeForce RTX 4070 SUPER", "Power", "GPU Package", 13.0),
            r("GpuNvidia", "NVIDIA GeForce RTX 4070 SUPER", "Clock", "GPU Core", 210.0),
            r("GpuNvidia", "NVIDIA GeForce RTX 4070 SUPER", "Clock", "GPU Memory", 405.0),
            r("GpuNvidia", "NVIDIA GeForce RTX 4070 SUPER", "SmallData", "GPU Memory Used", 1638.0),
            r("GpuNvidia", "NVIDIA GeForce RTX 4070 SUPER", "SmallData", "GPU Memory Total", 12282.0),
            r("GpuNvidia", "NVIDIA GeForce RTX 4070 SUPER", "Fan", "GPU Fan 1", 0.0),
            r("GpuNvidia", "NVIDIA GeForce RTX 4070 SUPER", "Voltage", "GPU Core Voltage", 0.93),
            r("SuperIO", "Nuvoton NCT6687D", "Temperature", "System", 36.0),
            r("SuperIO", "Nuvoton NCT6687D", "Temperature", "CPU Core Distance to TjMax", 40.0),
            r("SuperIO", "Nuvoton NCT6687D", "Temperature", "M2_1", 0.0),
            r("SuperIO", "Nuvoton NCT6687D", "Voltage", "Vcore", 1.15),
            r("SuperIO", "Nuvoton NCT6687D", "Fan", "CPU Fan", 1461.0),
            r("SuperIO", "Nuvoton NCT6687D", "Control", "CPU Fan", 71.0),
            r("SuperIO", "Nuvoton NCT6687D", "Fan", "Fan #3", 900.0),
        ]
    }

    #[test]
    fn the_clock_average_takes_one_clock_per_core_on_amd_and_on_hybrid_intel() {
        let avg = |rs: &[Reading]| {
            let refs: Vec<&Reading> = rs.iter().collect();
            cpu_group("cpu|x".into(), "x", &refs, None).rows.into_iter().find(|r| r.key == "cpu|x|clock_avg").map(|r| r.value)
        };
        let amd = [
            r("Cpu", "x", "Clock", "Core #1", 3600.0),
            r("Cpu", "x", "Clock", "Core #1 (Effective)", 100.0),
            r("Cpu", "x", "Clock", "Core #2", 3400.0),
            r("Cpu", "x", "Clock", "Core #2 (Effective)", 120.0),
        ];
        assert_eq!(avg(&amd), Some(Value::ClockGhz(3500.0)));
        let intel = [
            r("Cpu", "x", "Clock", "P-Core #1", 5000.0),
            r("Cpu", "x", "Clock", "E-Core #1", 3000.0),
            r("Cpu", "x", "Clock", "Bus Speed", 100.0),
        ];
        assert_eq!(avg(&intel), Some(Value::ClockGhz(4000.0)));
    }

    fn data(readings: Vec<Reading>) -> MetricsData {
        let mut m = MetricsData::default();
        m.apply_helper(readings, HelperInfo { running: true, elevated: true, pawnio: true, ..Default::default() });
        m
    }

    #[test]
    fn groups_in_order_with_translated_rows() {
        let g = build(&data(sample()));
        let titles: Vec<&str> = g.iter().map(|g| g.title.as_str()).collect();
        assert_eq!(titles, vec![t("popup.system").as_str(), "AMD Ryzen 7 5700X", "NVIDIA GeForce RTX 4070 SUPER", t("popup.mainboard").as_str()]);
        // CPU + dedicated GPU
        assert_eq!(g[0].rows[0].value, Value::Power(46.7 + 13.0));
        let cpu: Vec<&str> = g[1].rows.iter().map(|r| r.label.as_str()).collect();
        assert_eq!(cpu, vec![t("popup.temperature").as_str(), "CCD1", t("popup.voltage").as_str(), t("popup.power").as_str(), t("popup.clock_avg").as_str()]);
        assert_eq!(g[1].rows[4].value, Value::ClockGhz(2050.0));
        // the GPU voltage is left out; the fan stopped at idle stays (0 RPM)
        assert_eq!(g[2].rows.len(), 8);
        assert_eq!(g[2].rows[6].value, Value::Vram { used_mb: 1638.0, total_mb: 12282.0 });
        assert_eq!(g[2].rows[7].value, Value::Fan { rpm: 0.0, control: None });
        // the board: no TjMax distance, no unconnected probe; fans with their duty cycle
        assert_eq!(g[3].rows.len(), 3);
        assert_eq!(g[3].rows[1].value, Value::Fan { rpm: 1461.0, control: Some(71.0) });
        assert_eq!(g[3].rows[2].label, tf("popup.fan_n", &[("n", "3")]));
    }

    #[test]
    fn integrated_graphics_are_not_counted_twice() {
        let mut rs = sample();
        rs.push(r("GpuAmd", "AMD Radeon(TM) Graphics", "Power", "GPU Package", 20.0));
        let g = build(&data(rs));
        assert_eq!(g[0].rows[0].value, Value::Power(46.7 + 13.0));
    }

    #[test]
    fn two_board_chips_keep_their_own_sensors() {
        let r = |hw: &str, id: &str, kind: &str, name: &str, value: f32| Reading { hw_type: "SuperIO".into(), hw: hw.into(), kind: kind.into(), name: name.into(), value, id: id.into() };
        let readings = vec![
            r("ITE IT8689E", "/lpc/it8689e/0/temperature/0", "Temperature", "Temperature #1", 40.0),
            r("ITE IT8689E", "/lpc/it8689e/0/fan/0", "Fan", "Fan #1", 900.0),
            r("ITE IT8689E", "/lpc/it8689e/0/control/0", "Control", "Fan #1", 30.0),
            r("ITE IT87952E", "/lpc/it87952e/1/temperature/0", "Temperature", "Temperature #1", 55.0),
            r("ITE IT87952E", "/lpc/it87952e/1/fan/0", "Fan", "Fan #1", 1500.0),
            r("ITE IT87952E", "/lpc/it87952e/1/control/0", "Control", "Fan #1", 70.0),
        ];
        let groups = build(&data(readings));
        let board = &groups.iter().find(|g| g.title == t("popup.mainboard")).unwrap().rows;
        let keys: Vec<&str> = board.iter().map(|r| r.key.as_str()).collect();
        assert_eq!(keys, ["board|Temperature #1", "board|fan|Fan #1", "board|Temperature #1 #2", "board|fan|Fan #1 #2"]);
        // the second chip's fan has its own control
        assert!(matches!(board[3].value, Value::Fan { control: Some(c), .. } if c == 70.0));
    }

    #[test]
    fn board_vcore_stands_in_for_the_cpu() {
        let rs: Vec<Reading> = sample().into_iter().filter(|r| r.name != "Core (SVI2 TFN)").collect();
        let g = build(&data(rs));
        assert!(g[1].rows.iter().any(|r| r.value == Value::Voltage(1.15)));
    }

    #[test]
    fn stats_track_average_and_peak() {
        let mut s = SensorStats::default();
        for v in [40.0, 60.0, 50.0] {
            s.add("k", v);
        }
        let st = s.get("k").unwrap();
        assert_eq!(st.max, 60.0);
        assert!((st.avg() - 50.0).abs() < 1e-4);
        assert!(s.get("other").is_none());
    }

    #[test]
    fn jedec_speeds_round_to_their_names() {
        let got: Vec<u32> = [0.938, 0.75, 0.682, 0.625, 0.416, 0.357, 0.333, 1.071, 0.312, 0.277, 0.25, 0.227].iter().map(|t| jedec_mts(*t)).collect();
        assert_eq!(got, vec![2133, 2666, 2933, 3200, 4800, 5600, 6000, 1866, 6400, 7200, 8000, 8800]);
    }

    #[test]
    fn ddr5_timings_follow_its_own_rounding() {
        // DDR5-4800B: 40-40-40-77, DDR5-5600B: 46-45-45-90
        let t = |ns: &[f32], tck: f32| -> Vec<u32> { std::iter::once(cas_latency(ns[0], tck)).chain(ns[1..].iter().map(|v| cycles(*v, tck))).collect() };
        assert_eq!(t(&[16.666, 16.666, 16.666, 32.0], 0.416), vec![40, 40, 40, 77]);
        assert_eq!(t(&[16.0, 16.0, 16.0, 32.0], 0.357), vec![46, 45, 45, 90]);
        // DDR4-3200AA, DDR4-2933Y: odd latencies stay
        assert_eq!(t(&[13.75, 13.75, 13.75, 32.0], 0.625), vec![22, 22, 22, 52]);
        assert_eq!(cas_latency(14.32, 0.682), 21);
    }

    #[test]
    fn a_module_without_a_chip_does_not_take_the_next_ones() {
        use crate::metrics::smbios::MemModule;
        let module = |slot: &str, part: &str| MemModule { slot: slot.into(), bank: String::new(), mem_type: "DDR4", speed: 3200, configured_speed: 3200, manufacturer: String::new(), part: part.into(), size: 32 << 30 };
        let mut m = data(vec![r("Memory", "Lexar Co Limited - LD4AU032G-3200ST (#1)", "Temperature", "Temperature", 41.0)]);
        m.mem_modules = vec![module("DIMM 0", "CT32G4DFD832A.C16FF"), module("DIMM 1", "LD4AU032G-3200ST")];
        let warm: Vec<String> = memory_rows(&m).into_iter().filter(|r| matches!(r.value, Value::Temp(_))).map(|r| r.key).collect();
        assert_eq!(warm.len(), 1);
        assert!(warm[0].starts_with("memory|1"), "{warm:?}");
    }

    #[test]
    fn memory_modules_with_active_and_standard_timings() {
        use crate::metrics::smbios::MemModule;
        let mut rs = sample();
        for (ch, cl) in [(0, 16.0), (1, 16.0)] {
            for (name, v) in [("tCL", cl), ("tRCD", 18.0), ("tRCDWR", 18.0), ("tRP", 18.0), ("tRAS", 38.0), ("tRC", 56.0), ("CR", 1.0), ("GDM", 0.0)] {
                rs.push(r("MemoryController", "UMC", "MemTiming", &format!("UMC{ch} {name}"), v));
            }
        }
        let spd = "Lexar Co Limited - LD4AU032G-3200ST (#0)";
        for (name, v) in [("tCKAVGmin (Minimum Cycle Time)", 0.625), ("tCKAVGmax (Maximum Cycle Time)", 1.6), ("tAA (CAS Latency Time)", 13.75), ("tRCD (RAS to CAS Delay Time)", 13.75), ("tRP (Row Precharge Delay Time)", 13.75), ("tRAS (Active to Precharge Delay Time)", 32.0)] {
            rs.push(r("Memory", spd, "Timing", name, v));
        }
        let mut m = data(rs);
        let module = |slot: &str, maker: &str, part: &str| MemModule { slot: slot.into(), bank: String::new(), mem_type: "DDR4", speed: 3200, configured_speed: 3200, manufacturer: maker.into(), part: part.into(), size: 32 << 30 };
        m.mem_modules = vec![module("DIMM 0", "Lexar", "LD4AU032G-3200ST"), module("DIMM 1", "Crucial", "CT32G4DFD832A.C16FF")];
        let g = build(&m);
        let mem = g.iter().find(|g| g.title == t("popup.memory")).expect("memory group");
        let texts: Vec<(String, String)> = mem
            .rows
            .iter()
            .map(|r| (r.label.clone(), match &r.value {
                Value::Text(s) => s.clone(),
                other => format!("{other:?}"),
            }))
            .collect();
        assert_eq!(texts[0], ("DIMM 0 \u{00B7} 32 GB".into(), "DDR4 \u{00B7} 3200 MT/s".into()));
        assert_eq!(texts[1].0, "Lexar LD4AU032G-3200ST");
        assert_eq!(texts[2], (format!("{}\t1T", t("popup.timings_active")), "CL16 \u{00B7} 18-18-38".into()));
        assert_eq!(texts[3], (t("popup.timings_jedec"), "3200 \u{00B7} CL22 \u{00B7} 22-22-52".into()));
        assert_eq!(texts[4], (t("popup.temperature"), t("popup.no_sensor")));
        // the probe's resolution is no temperature
        m.ext_sensors.push(r("Memory", spd, "Temperature", "Temperature Sensor Resolution", 0.25));
        let temps = |m: &MetricsData| build(m).into_iter().flat_map(|g| g.rows).filter(|r| r.key.starts_with("memory|") && r.key.ends_with("|temp")).map(|r| r.value).collect::<Vec<_>>();
        assert!(temps(&m).iter().all(|v| matches!(v, Value::Text(_))));
        // not read (the helper is off or limited): no word about a sensor
        m.helper.pawnio = false;
        assert!(temps(&m).is_empty());
        // the second module: no SPD chip of its own in the readings, the controller still runs it
        assert_eq!(texts[5].0, "DIMM 1 \u{00B7} 32 GB");
        assert!(texts.iter().skip(5).any(|(_, v)| v == "CL16 \u{00B7} 18-18-38"));
    }

    #[test]
    fn slots_named_alike_on_every_channel_show_the_channel() {
        use crate::metrics::smbios::MemModule;
        let module = |slot: &str, bank: &str| MemModule { slot: slot.into(), bank: bank.into(), mem_type: "DDR4", speed: 3200, configured_speed: 3200, manufacturer: String::new(), part: String::new(), size: 32 << 30 };
        let heads = |mods: Vec<MemModule>| -> Vec<String> {
            let mut m = data(Vec::new());
            m.mem_modules = mods;
            memory_rows(&m).into_iter().filter(|r| r.key.ends_with("|head")).map(|r| r.label).collect()
        };
        let a = crate::i18n::tf("popup.channel", &[("c", "A")]);
        let b = crate::i18n::tf("popup.channel", &[("c", "B")]);
        // "DIMM 0" on channel A and on channel B: the channel alone
        assert_eq!(heads(vec![module("DIMM 0", "P0 CHANNEL A"), module("DIMM 0", "P0 CHANNEL B")]), vec![format!("{a} \u{00B7} 32 GB"), format!("{b} \u{00B7} 32 GB")]);
        // slots with names of their own keep them
        assert_eq!(heads(vec![module("DIMM 0", "P0 CHANNEL A"), module("DIMM 1", "P0 CHANNEL A")]), vec![format!("DIMM 0 \u{00B7} {a} \u{00B7} 32 GB"), format!("DIMM 1 \u{00B7} {a} \u{00B7} 32 GB")]);
    }

    #[test]
    fn command_rate_is_left_out_with_ddr5() {
        use crate::metrics::smbios::MemModule;
        let label = |mem_type: &'static str| {
            let t = |name: &str, v: f32| r("MemoryController", "UMC", "MemTiming", &format!("UMC0 {name}"), v);
            let mut m = data(vec![t("tCL", 30.0), t("tRCD", 38.0), t("tRP", 38.0), t("tRAS", 96.0), t("CR", 1.0), t("GDM", 1.0)]);
            m.mem_modules = vec![MemModule { slot: "A2".into(), bank: String::new(), mem_type, speed: 6000, configured_speed: 6000, manufacturer: String::new(), part: String::new(), size: 16 << 30 }];
            memory_rows(&m).into_iter().find(|r| r.key.ends_with("|active")).unwrap().label
        };
        assert!(label("DDR4").ends_with("\t1T GDM"));
        assert!(!label("DDR5").contains('\t'));
    }

    #[test]
    fn identical_modules_each_get_their_own_chip() {
        use crate::metrics::smbios::MemModule;
        let module = |slot: &str| MemModule { slot: slot.into(), bank: String::new(), mem_type: "DDR5", speed: 6000, configured_speed: 6000, manufacturer: "G.Skill".into(), part: "F5-6000J3038F16G".into(), size: 16 << 30 };
        // the helper's identifiers: "/memory/dimm/N/…" (all under "/memory/dimm" would be one)
        let dimm = |n: u32, v: f32| {
            let mut x = r("Memory", &format!("G.Skill - F5-6000J3038F16G (#{n})"), "Temperature", "Temperature", v);
            x.id = format!("/memory/dimm/{n}/temperature/0");
            x
        };
        let mut m = data(vec![dimm(0, 41.0), dimm(1, 47.0)]);
        m.mem_modules = vec![module("DIMM A2"), module("DIMM B2")];
        let temps: Vec<f32> = memory_rows(&m)
            .into_iter()
            .filter_map(|r| match r.value {
                Value::Temp(t) => Some(t),
                _ => None,
            })
            .collect();
        assert_eq!(temps, vec![41.0, 47.0]);
    }

    #[test]
    fn stats_track_the_low_too() {
        let mut s = SensorStats::default();
        for v in [40.0, 30.0, 50.0] {
            s.add("k", v);
        }
        assert_eq!(s.get("k").unwrap().min, 30.0);
    }

    #[test]
    fn reset_starts_the_figures_again() {
        let mut s = SensorStats::default();
        s.add("k", 90.0);
        s.reset();
        assert!(s.get("k").is_none() && s.since.is_some());
        s.add("k", 40.0);
        assert_eq!(s.get("k").unwrap().max, 40.0);
    }

    #[test]
    fn fan_labels() {
        assert_eq!(fan_label("CPU Fan"), "CPU Fan");
        assert_eq!(fan_label("System Fan #1"), "System Fan #1");
        assert_eq!(fan_label("GPU Fan"), t("popup.fan"));
        assert_eq!(fan_label("GPU Fan 2"), tf("popup.fan_n", &[("n", "2")]));
        assert_eq!(fan_label("Fan #4"), tf("popup.fan_n", &[("n", "4")]));
    }
}
