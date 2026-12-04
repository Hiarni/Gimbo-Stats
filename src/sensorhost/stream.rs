//! Sensor helper protocol and snapshot lifetime, independent of Windows process launch.

use std::io::{BufRead, BufReader};
use std::sync::{Arc, Mutex};

/// One sensor reading from the helper.
#[derive(Clone, Debug, PartialEq)]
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

/// What the helper reported about itself.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct HelperInfo {
    pub running: bool,
    pub elevated: bool,
    pub pawnio: bool,
}

#[derive(Default)]
pub(super) struct Shared {
    pub(super) readings: Vec<Reading>,
    pub(super) info: HelperInfo,
    /// when the last complete batch arrived (a helper that stops sending is restarted)
    pub(super) last_batch: Option<std::time::Instant>,
    /// the stream ended (EOF or a read error): the helper is gone or no longer heard
    pub(super) ended: bool,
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

pub(super) fn read_stream(
    reader: impl std::io::Read,
    shared: Arc<Mutex<Shared>>,
    mut log: impl FnMut(String),
) {
    let mut batch = Vec::new();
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
                line.chars().take(40).collect::<String>()
            ));
        }
        let done = parse_line(line.trim_end(), &mut batch, &mut info);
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
                g.readings = std::mem::take(&mut batch);
                g.last_batch = Some(std::time::Instant::now());
            }
        }
    }
    if let Ok(mut g) = shared.lock() {
        // EOF or a read error invalidates the entire snapshot, including helper flags.
        *g = Shared { ended: true, ..Shared::default() };
    }
}
