//! Sensor helper protocol and snapshot lifetime, independent of Windows process launch.

use std::io::{BufRead, BufReader};
use std::sync::{Arc, Mutex};

/// One sensor reading from the helper.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Reading {
    /// LibreHardwareMonitor hardware type: "Cpu", "GpuNvidia", "Motherboard", "Storage"...
    pub hw_type: String,
    pub hw: String,
    /// "Temperature", "Fan", "Voltage", "Power", "Clock", "Load"...
    pub kind: String,
    pub name: String,
    pub value: f32,
    /// LibreHardwareMonitor sensor identifier, e.g. "/nvme/0/temperature/0" (empty when the
    /// helper did not send one)
    pub id: String,
}

/// One SMART attribute (as CrystalDiskInfo lists it; NVMe drives get their health log as
/// attributes 01..).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct SmartAttr {
    pub id: u8,
    /// DiskInfoToolkit's attribute type ("ReallocatedSectorsCount", "PowerOnHours"...)
    pub kind: String,
    pub name: String,
    pub current: u8,
    pub worst: u8,
    pub threshold: u8,
    pub raw: u64,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct SmartDrive {
    /// PhysicalDrive number
    pub index: u32,
    /// 0 unknown, 1 good, 2 caution, 3 bad, 4 no answer
    pub status: u8,
    /// remaining life in %
    pub life: Option<u8>,
    pub hours: u64,
    pub cycles: u64,
    pub read_gb: Option<u64>,
    pub written_gb: Option<u64>,
    pub temp: Option<i32>,
    pub temp_warn: Option<i32>,
    pub temp_crit: Option<i32>,
    pub nvme: bool,
    pub firmware: String,
    /// the drive's name as the helper knows it; empty from older helpers and the fallbacks
    pub model: String,
    pub attrs: Vec<SmartAttr>,
}

impl SmartDrive {
    /// Power-on hours and cycles to show: not from a drive that did not answer, and not when
    /// both are 0 (a USB bridge without counters sends 0, a used drive never has both at 0).
    pub fn has_counts(&self) -> bool {
        self.status < 4 && (self.hours > 0 || self.cycles > 0)
    }
}

/// Parse a SMART line ("D" drive, "A" attribute of the drive before) into `out`.
pub fn parse_smart(line: &str, out: &mut Vec<SmartDrive>) {
    let f: Vec<&str> = line.split('\t').collect();
    let num = |i: usize| f.get(i).and_then(|s| s.parse::<u64>().ok());
    let int = |i: usize| f.get(i).and_then(|s| s.parse::<i32>().ok());
    match f.first().copied() {
        // the firmware (last field) may be empty: up to 12 fields are enough
        Some("D") if f.len() >= 12 => {
            let Some(index) = num(1) else { return };
            out.push(SmartDrive {
                index: index as u32,
                status: match f[2] {
                    "Good" => 1,
                    "Caution" => 2,
                    "Bad" => 3,
                    // the drive did not answer within 10 s (asleep, a hanging controller)
                    "NoResponse" => 4,
                    _ => 0,
                },
                life: num(3).map(|v| v.min(100) as u8),
                hours: num(4).unwrap_or(0),
                cycles: num(5).unwrap_or(0),
                read_gb: num(6),
                written_gb: num(7),
                temp: int(8).filter(|v| *v > 0),
                temp_warn: int(9).filter(|v| *v > 0),
                temp_crit: int(10).filter(|v| *v > 0),
                nvme: f[11] == "1",
                firmware: f.get(12).map(|s| s.to_string()).unwrap_or_default(),
                model: f.get(13).map(|s| s.to_string()).unwrap_or_default(),
                attrs: Vec::new(),
            });
        }
        Some("A") if f.len() >= 9 => {
            let Some(index) = num(1) else { return };
            let Some(d) = out.iter_mut().rev().find(|d| d.index as u64 == index) else { return };
            let b = |i: usize| num(i).unwrap_or(0).min(255) as u8;
            d.attrs.push(SmartAttr { id: b(2), kind: f[3].to_string(), name: f[4].to_string(), current: b(5), worst: b(6), threshold: b(7), raw: num(8).unwrap_or(0) });
        }
        _ => {}
    }
}

/// Made-up SMART data for screenshots without admin rights: an NVMe drive, then a SATA SSD. Only
/// in a test setup (`collector::debug_smart`: GIMBO_STATS_DEBUG_SMART with GIMBO_STATS_HOME and
/// GIMBO_STATS_DEBUG_DUMP set).
// unused in tests/sensor_stream.rs, which includes this file
#[allow(dead_code)]
pub fn sample_smart(index: u32, nvme: bool) -> SmartDrive {
    const NVME: &[&str] = &[
        "D\t{i}\tGood\t97\t3412\t1186\t28411\t35872\t41\t84\t89\t1\t4B2QGXA7",
        "A\t{i}\t1\tCriticalWarning\tCritical Warning\t0\t0\t0\t0",
        "A\t{i}\t2\tCompositeTemperature\tComposite Temperature\t0\t0\t0\t314",
        "A\t{i}\t3\tAvailableSpare\tAvailable Spare\t0\t0\t0\t100",
        "A\t{i}\t4\tAvailableSpareThreshold\tAvailable Spare Threshold\t0\t0\t0\t10",
        "A\t{i}\t5\tPercentageUsed\tPercentage Used\t0\t0\t0\t3",
        "A\t{i}\t6\tHostDataRead\tData Units Read\t0\t0\t0\t59501844",
        "A\t{i}\t7\tHostDataWritten\tData Units Written\t0\t0\t0\t75228112",
        "A\t{i}\t8\tHostReadCommands\tHost Read Commands\t0\t0\t0\t512874102",
        "A\t{i}\t9\tHostWriteCommands\tHost Write Commands\t0\t0\t0\t1093320877",
        "A\t{i}\t10\tControllerBusyTime\tController Busy Time\t0\t0\t0\t2291",
        "A\t{i}\t11\tPowerCycleCount\tPower Cycles\t0\t0\t0\t1186",
        "A\t{i}\t12\tPowerOnHours\tPower On Hours\t0\t0\t0\t3412",
        "A\t{i}\t13\tUnsafeShutdownCount\tUnsafe Shutdowns\t0\t0\t0\t41",
        "A\t{i}\t14\tMediaAndDataIntegrityErrors\tMedia and Data Integrity Errors\t0\t0\t0\t0",
        "A\t{i}\t15\tNumberOfErrorInformationLogEntries\tNumber of Error Information Log Entries\t0\t0\t0\t0",
        "A\t{i}\t16\tWarningCompositeTemperatureTime\tWarning Composite Temperature Time\t0\t0\t0\t0",
        "A\t{i}\t17\tCriticalCompositeTemperatureTime\tCritical Composite Temperature Time\t0\t0\t0\t0",
    ];
    const SATA: &[&str] = &[
        "D\t{i}\tGood\t92\t18733\t2964\t41870\t62155\t36\t0\t0\t0\tSVQ02B6Q",
        "A\t{i}\t5\tReallocatedSectorsCount\tReallocated Sectors Count\t100\t100\t10\t0",
        "A\t{i}\t9\tPowerOnHours\tPower-On Hours\t96\t96\t0\t18733",
        "A\t{i}\t12\tPowerCycleCount\tPower Cycle Count\t97\t97\t0\t2964",
        "A\t{i}\t177\tWearLevelingCount\tWear Leveling Count\t92\t92\t0\t87",
        "A\t{i}\t179\tUsedReservedBlockCount\tUsed Reserved Block Count\t100\t100\t10\t0",
        "A\t{i}\t181\tProgramFailCount\tProgram Fail Count\t100\t100\t10\t0",
        "A\t{i}\t182\tEraseFailCount\tErase Fail Count\t100\t100\t10\t0",
        "A\t{i}\t183\tRuntimeBadBlock\tRuntime Bad Block\t100\t100\t10\t0",
        "A\t{i}\t187\tUncorrectableSectorCount\tReported Uncorrectable Errors\t100\t100\t0\t0",
        "A\t{i}\t190\tAirflowTemperature\tAirflow Temperature\t64\t52\t0\t36",
        "A\t{i}\t195\tReadErrorRate\tHardware ECC Recovered\t200\t200\t0\t0",
        "A\t{i}\t199\tCRCErrorCount\tUltraDMA CRC Error Count\t100\t100\t0\t0",
        "A\t{i}\t235\tUnexpectedPowerLoss\tPOR Recovery Count\t99\t99\t0\t37",
    ];
    let mut out = Vec::new();
    for l in if nvme { NVME } else { SATA } {
        parse_smart(&l.replace("{i}", &index.to_string()), &mut out);
    }
    let mut d = out.pop().unwrap_or_default();
    // a second SATA drive should not look like a copy of the first
    if !nvme && index % 2 == 1 {
        (d.life, d.hours, d.cycles, d.read_gb, d.written_gb) = (Some(98), 9418, 1377, Some(12204), Some(19873));
        // reallocated sectors (below): rated a caution, as the library does
        d.status = 2;
        for a in &mut d.attrs {
            match a.kind.as_str() {
                "PowerOnHours" => a.raw = 9418,
                "PowerCycleCount" => a.raw = 1377,
                "WearLevelingCount" => (a.current, a.worst, a.raw) = (98, 98, 21),
                "UnexpectedPowerLoss" => a.raw = 12,
                // and one with a caution, to show its condition
                "ReallocatedSectorsCount" => a.raw = 9,
                _ => {}
            }
        }
    }
    d
}

/// What the helper reported about itself.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct HelperInfo {
    pub running: bool,
    pub elevated: bool,
    pub pawnio: bool,
    /// no batch yet since the start or since waking up (set by `readings`, not by the helper)
    pub waiting: bool,
}

#[derive(Default)]
#[allow(dead_code)]
pub(super) struct Shared {
    pub(super) readings: Vec<Reading>,
    pub(super) info: HelperInfo,
    /// the last SMART data sent (only while the disk window asks for it)
    pub(super) smart: Vec<SmartDrive>,
    /// when `smart` arrived (old SMART data must not pass for current: its temperature is a
    /// fallback for the drive temperature and its alert)
    pub(super) smart_at: Option<std::time::Instant>,
    /// when the last complete batch arrived (a helper that stops sending is restarted)
    pub(super) last_batch: Option<std::time::Instant>,
    /// the stream ended (EOF or a read error): the helper is gone or no longer heard
    pub(super) ended: bool,
    /// woken up from sleep: the readings were cleared, none sent since
    pub(super) resumed: bool,
}

/// Parse one line of the helper's output into the batch being built.
pub fn parse_line(line: &str, batch: &mut Vec<Reading>, info: &mut HelperInfo) -> bool {
    let f: Vec<&str> = line.split('\t').collect();
    match f.first().copied() {
        Some("H") if f.len() >= 4 => {
            info.running = true;
            info.elevated = f[2] == "1";
            info.pawnio = f[3] == "1";
            false
        }
        Some("B") => {
            batch.clear();
            false
        }
        Some("S") if f.len() >= 6 => {
            if let Ok(v) = f[5].parse::<f32>() {
                if v.is_finite() {
                    batch.push(Reading {
                        hw_type: f[1].into(),
                        hw: f[2].into(),
                        kind: f[3].into(),
                        name: f[4].into(),
                        value: v,
                        id: f.get(6).map(|s| s.to_string()).unwrap_or_default(),
                    });
                }
            }
            false
        }
        // a complete batch
        Some("E") => true,
        _ => false,
    }
}

/// Only the line end is cut: a trailing tab is an empty last field (a D line without firmware).
pub(super) fn line_text(line: &str) -> &str {
    line.trim_end_matches(['\r', '\n'])
}

pub(super) fn read_stream(
    reader: impl std::io::Read,
    shared: Arc<Mutex<Shared>>,
    mut log: impl FnMut(String),
) {
    let mut batch = Vec::new();
    let mut smart = Vec::new();
    let mut info = HelperInfo::default();
    let mut logged_batch = false;
    let mut reader = BufReader::new(reader);
    let mut raw = Vec::new();
    loop {
        raw.clear();
        // bytes up to the newline, decoded leniently: a sensor name in an odd code page must
        // not end the stream (and leave the helper blocked on a full pipe)
        match reader.read_until(b'\n', &mut raw) {
            Ok(0) | Err(_) => break,
            Ok(_) => {}
        }
        let line = String::from_utf8_lossy(&raw);
        if !info.running {
            log(format!(
                "sensor helper says: {}",
                line.trim_end().chars().take(40).collect::<String>()
            ));
        }
        let line = line_text(&line);
        if line == "B" {
            smart.clear();
        }
        parse_smart(line, &mut smart);
        let done = parse_line(line, &mut batch, &mut info);
        if done && !logged_batch {
            logged_batch = true;
            log(format!(
                "sensor helper: first batch, {} readings",
                batch.len()
            ));
        }
        if let Ok(mut g) = shared.lock() {
            g.info = info;
            if done {
                if !smart.is_empty() {
                    g.smart = std::mem::take(&mut smart);
                    g.smart_at = Some(std::time::Instant::now());
                }
                g.readings = std::mem::take(&mut batch);
                g.last_batch = Some(std::time::Instant::now());
                g.resumed = false;
            }
        }
    }
    if let Ok(mut g) = shared.lock() {
        // EOF or a read error invalidates the entire snapshot, including helper flags.
        *g = Shared { ended: true, ..Shared::default() };
    }
}
