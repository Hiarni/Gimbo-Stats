//! The sensors panel: the raw readings of the helper (LibreHardwareMonitor names such as
//! "Core (Tctl/Tdie)" or "GPU Memory Junction") turned into a short list per hardware with
//! translated labels, plus the running average and peak of every value since Windows Stats
//! started.
//!
//! Order of the groups: system power, each CPU, each GPU, the mainboard, the memory modules and
//! the drives. Only what a device really reports is listed; nothing is estimated.

use super::MetricsData;
use crate::i18n::{t, tf};
use crate::sensorhost::Reading;
use std::collections::HashMap;

/// How a row's value is shown.
#[derive(Clone, Copy, Debug, PartialEq)]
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
}

/// Which running figures a row shows next to its value.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Track {
    None,
    /// average and peak
    AvgPeak,
    /// peak only
    Peak,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Row {
    /// stable key for the running figures (independent of the language)
    pub key: String,
    pub label: String,
    pub value: Value,
    pub track: Track,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Group {
    pub title: String,
    pub rows: Vec<Row>,
}

impl Row {
    fn new(key: String, label: String, value: Value, track: Track) -> Row {
        Row { key, label, value, track }
    }

    /// The number the running figures are kept for (°C, W, MHz); None for untracked rows.
    fn tracked(&self) -> Option<f32> {
        if self.track == Track::None {
            return None;
        }
        match self.value {
            Value::Temp(v) | Value::Power(v) | Value::ClockGhz(v) | Value::ClockMhz(v) | Value::Voltage(v) => Some(v),
            _ => None,
        }
    }
}

/// Running average and peak of one value.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Stat {
    sum: f64,
    n: u32,
    pub max: f32,
}

impl Stat {
    pub fn avg(&self) -> f32 {
        if self.n == 0 { 0.0 } else { (self.sum / self.n as f64) as f32 }
    }
}

/// Running figures of every sensor row since the start.
#[derive(Clone, Debug, Default)]
pub struct SensorStats {
    map: HashMap<String, Stat>,
}

impl SensorStats {
    pub fn add(&mut self, key: &str, v: f32) {
        if !v.is_finite() {
            return;
        }
        let s = self.map.entry(key.to_string()).or_default();
        s.max = if s.n == 0 { v } else { s.max.max(v) };
        s.sum += v as f64;
        s.n = s.n.saturating_add(1);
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

/// Spinning fans of one hardware, each with the duty cycle of the control of the same name.
fn fans(rows: &mut Vec<Row>, rs: &[&Reading], key: &str) {
    for f in rs.iter().filter(|r| r.kind == "Fan" && r.value > 0.0) {
        let control = rs.iter().find(|r| r.kind == "Control" && r.name == f.name && r.value.is_finite()).map(|r| r.value.clamp(0.0, 100.0));
        rows.push(Row::new(format!("{key}|fan|{}", f.name), fan_label(&f.name), Value::Fan { rpm: f.value, control }, Track::None));
    }
}

/// Distinct hardware names of the readings that match `hw_type`, in the helper's order.
fn hardware<'a>(readings: &'a [Reading], hw_type: &dyn Fn(&str) -> bool) -> Vec<(&'a str, Vec<&'a Reading>)> {
    let mut out: Vec<(&str, Vec<&Reading>)> = Vec::new();
    for r in readings.iter().filter(|r| hw_type(&r.hw_type)) {
        match out.iter_mut().find(|(n, _)| *n == r.hw) {
            Some((_, v)) => v.push(r),
            None => out.push((&r.hw, vec![r])),
        }
    }
    out
}

fn is_board(hw_type: &str) -> bool {
    matches!(hw_type, "Motherboard" | "SuperIO" | "EmbeddedController")
}

/// Package power of a CPU.
fn cpu_power(rs: &[&Reading]) -> Option<f32> {
    value_of(rs, "Power", &["Package", "CPU Package"]).filter(|v| *v > 0.0)
}

/// Board power of a GPU.
fn gpu_power(rs: &[&Reading]) -> Option<f32> {
    value_of(rs, "Power", &["GPU Package", "GPU Power", "GPU PPT", "GPU Board Power"]).filter(|v| *v > 0.0)
}

/// Integrated graphics draw from the CPU package: counting them again would add their power twice.
fn integrated_gpu(hw_type: &str, name: &str) -> bool {
    (hw_type == "GpuIntel" && !name.contains("Arc")) || (hw_type == "GpuAmd" && name.contains("Graphics"))
}

/// The CPU temperature shown in the strip and the panel, best first (shared with
/// `MetricsData::apply_helper`, so both show the same sensor).
pub(crate) const CPU_MAIN_TEMP: [&str; 5] = ["CPU Package", "Core (Tctl/Tdie)", "Core (Tdie)", "Core (Tctl)", "Core Average"];

fn cpu_group(name: &str, rs: &[&Reading], board_vcore: Option<f32>) -> Group {
    let key = format!("cpu|{name}");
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
        rows.push(Row::new(format!("{key}|voltage"), t("popup.voltage"), Value::Voltage(v), Track::None));
    }
    if let Some(v) = cpu_power(rs) {
        rows.push(Row::new(format!("{key}|power"), t("popup.power"), Value::Power(v), Track::AvgPeak));
    }
    // average of the per-core clocks ("Core #1" … / "CPU Core #1" …)
    let clocks: Vec<f32> = rs.iter().filter(|r| r.kind == "Clock" && (r.name.starts_with("Core #") || r.name.starts_with("CPU Core #")) && r.value > 0.0).map(|r| r.value).collect();
    if !clocks.is_empty() {
        let avg = clocks.iter().sum::<f32>() / clocks.len() as f32;
        rows.push(Row::new(format!("{key}|clock_avg"), t("popup.clock_avg"), Value::ClockGhz(avg), Track::Peak));
    }
    Group { title: if name.is_empty() { t("popup.cpu") } else { name.to_string() }, rows }
}

fn gpu_group(name: &str, rs: &[&Reading]) -> Group {
    let key = format!("gpu|{name}");
    let mut rows = Vec::new();
    let temps: [(&str, &[&str]); 3] = [
        ("popup.temperature", &["GPU Core", "GPU Edge"]),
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
        rows.push(Row::new(format!("{key}|clock"), t("popup.clock"), Value::ClockMhz(v), Track::None));
    }
    if let Some(v) = value_of(rs, "Clock", &["GPU Memory"]).filter(|v| *v > 0.0) {
        rows.push(Row::new(format!("{key}|memory_clock"), t("popup.memory_clock"), Value::ClockMhz(v), Track::None));
    }
    let used = value_of(rs, "SmallData", &["GPU Memory Used", "D3D Dedicated Memory Used"]);
    let total = value_of(rs, "SmallData", &["GPU Memory Total", "D3D Dedicated Memory Total"])
        .or_else(|| Some(used? + value_of(rs, "SmallData", &["GPU Memory Free", "D3D Dedicated Memory Free"])?));
    if let (Some(used_mb), Some(total_mb)) = (used, total) {
        if total_mb > 0.0 {
            rows.push(Row::new(format!("{key}|vram"), "VRAM".into(), Value::Vram { used_mb, total_mb }, Track::None));
        }
    }
    fans(&mut rows, rs, &key);
    Group { title: if name.is_empty() { t("popup.gpu") } else { name.to_string() }, rows }
}

/// The sensors panel of this snapshot.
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
        let gpu_w: f32 = gpus.iter().filter(|(name, rs)| !integrated_gpu(&rs[0].hw_type, name)).filter_map(|(_, rs)| gpu_power(rs)).sum();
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
        let g = cpu_group(name, rs, if i == 0 { board_vcore } else { None });
        if !g.rows.is_empty() {
            groups.push(g);
        }
    }
    if cpus.is_empty() {
        // without the helper: what Windows reports
        if let Some(v) = m.cpu_temp.filter(|v| temp_ok(*v)) {
            let title = if m.cpu_name.is_empty() { t("popup.cpu") } else { m.cpu_name.clone() };
            groups.push(Group { title, rows: vec![Row::new("cpu|builtin|temp".into(), t("popup.temperature"), Value::Temp(v), Track::AvgPeak)] });
        }
    }

    for (name, rs) in &gpus {
        let mut g = gpu_group(name, rs);
        // a single GPU whose sensors the helper reads without a core temperature (some laptop
        // and Intel GPUs): the display driver's own one
        if gpus.len() == 1 && !g.rows.iter().any(|r| r.key.ends_with("|popup.temperature")) {
            if let Some(v) = m.gpu_temp.filter(|v| temp_ok(*v)) {
                g.rows.insert(0, Row::new(format!("gpu|{name}|popup.temperature"), t("popup.temperature"), Value::Temp(v), Track::AvgPeak));
            }
        }
        if !g.rows.is_empty() {
            groups.push(g);
        }
    }
    if gpus.is_empty() {
        // without the helper: the display driver's temperature and fan
        let mut rows = Vec::new();
        if let Some(v) = m.gpu_temp.filter(|v| temp_ok(*v)) {
            rows.push(Row::new("gpu|builtin|temp".into(), t("popup.temperature"), Value::Temp(v), Track::AvgPeak));
        }
        if let Some(rpm) = m.gpu_fan_rpm.filter(|r| *r > 0) {
            rows.push(Row::new("gpu|builtin|fan".into(), t("popup.fan"), Value::Fan { rpm: rpm as f32, control: None }, Track::None));
        }
        if !rows.is_empty() {
            let title = if m.gpu_name.is_empty() { t("popup.gpu") } else { m.gpu_name.clone() };
            groups.push(Group { title, rows });
        }
    }

    // mainboard: Super I/O and embedded controller temperatures and fans; the CPU's own probe
    // and "distance to TjMax" are in the CPU group already
    let mut board = Vec::new();
    for r in boards.iter().filter(|r| r.kind == "Temperature" && temp_ok(r.value)) {
        if r.name.contains("Distance") || r.name == "CPU" || r.name == "CPU Core" {
            continue;
        }
        board.push(Row::new(format!("board|{}", r.name), r.name.clone(), Value::Temp(r.value), Track::AvgPeak));
    }
    fans(&mut board, &boards, "board");
    if !board.is_empty() {
        groups.push(Group { title: t("popup.mainboard"), rows: board });
    }

    // memory modules with a thermal sensor (DDR5, some DDR4)
    let dimms: Vec<Row> = readings
        .iter()
        .filter(|r| r.hw_type == "Memory" && r.kind == "Temperature" && temp_ok(r.value))
        .filter(|r| {
            let n = r.name.to_ascii_lowercase();
            n.contains("dimm") || n.contains("dram") || n.contains("memory")
        })
        .map(|r| Row::new(format!("memory|{}|{}", r.hw, r.name), r.name.clone(), Value::Temp(r.value), Track::AvgPeak))
        .collect();
    if !dimms.is_empty() {
        groups.push(Group { title: t("popup.memory_modules"), rows: dimms });
    }

    // drives: Windows' own reading first, the helper's SMART value for any other drive
    let mut drives: Vec<Row> = m
        .disks
        .iter()
        .filter_map(|d| d.temp_c.filter(|v| temp_ok(*v)).map(|v| Row::new(format!("builtin|{}", d.key), d.model.clone(), Value::Temp(v), Track::AvgPeak)))
        .collect();
    for (name, rs) in hardware(readings, &|t| t == "Storage") {
        if m.disks.iter().any(|d| d.temp_c.is_some() && d.model.trim() == name.trim()) {
            continue;
        }
        if let Some(r) = rs.iter().find(|r| r.kind == "Temperature" && temp_ok(r.value)) {
            drives.push(Row::new(format!("storage|{name}"), name.to_string(), Value::Temp(r.value), Track::AvgPeak));
        }
    }
    if !drives.is_empty() {
        groups.push(Group { title: t("popup.drives"), rows: drives });
    }
    groups
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sensorhost::HelperInfo;

    fn r(hw_type: &str, hw: &str, kind: &str, name: &str, value: f32) -> Reading {
        Reading { hw_type: hw_type.into(), hw: hw.into(), kind: kind.into(), name: name.into(), value }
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

    fn data(readings: Vec<Reading>) -> MetricsData {
        let mut m = MetricsData::default();
        m.apply_helper(readings, HelperInfo { running: true, elevated: true, pawnio: true });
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
        // the stopped GPU fan and the GPU voltage are left out
        assert_eq!(g[2].rows.len(), 7);
        assert_eq!(g[2].rows[6].value, Value::Vram { used_mb: 1638.0, total_mb: 12282.0 });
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
    fn fan_labels() {
        assert_eq!(fan_label("CPU Fan"), "CPU Fan");
        assert_eq!(fan_label("System Fan #1"), "System Fan #1");
        assert_eq!(fan_label("GPU Fan"), t("popup.fan"));
        assert_eq!(fan_label("GPU Fan 2"), tf("popup.fan_n", &[("n", "2")]));
        assert_eq!(fan_label("Fan #4"), tf("popup.fan_n", &[("n", "4")]));
    }
}
