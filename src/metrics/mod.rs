pub mod battery;
pub mod capture;
pub mod growth;
pub mod cpu;
pub mod disks;
pub mod drives;
pub mod gpu;
pub mod mem;
pub mod net;
pub mod netproc;
pub mod ping;
pub mod pdh;
pub mod processes;
pub mod sensors;
pub mod sensorview;
pub mod smbios;

use std::collections::VecDeque;
use std::ops::{Deref, DerefMut};

/// samples kept per history chart: a stretched chart on a vertical taskbar shows a few minutes
pub const HISTORY: usize = 360;

/// `sensor_stats` keys for the clock Windows reports (CPU window)
pub const CPU_CLOCK: &str = "cpu|win|clock";
pub const CPU_CLOCK_P: &str = "cpu|win|clock_p";
pub const CPU_CLOCK_E: &str = "cpu|win|clock_e";

/// Filled by the collector thread (`Metrics`), handed to the UI thread as a snapshot.
#[derive(Default, Clone)]
pub struct MetricsData {
    pub mem: mem::Mem,
    pub cpu_cores: Vec<f32>,
    pub cpu_total: f32,
    pub cpu_system: f32,
    pub cpu_user: f32,
    pub cpu_name: String,
    /// EfficiencyClass per displayed core; all equal on non-hybrid CPUs
    pub cpu_classes: Vec<u8>,
    /// package (socket) index per displayed core
    pub cpu_packages: Vec<u8>,
    /// true for a displayed core that is an SMT / Hyper-Threading sibling of an earlier one
    pub cpu_smt: Vec<bool>,
    /// OS index of each displayed core (display order may group P-cores first)
    pub cpu_ids: Vec<u16>,
    pub cpu_sockets: usize,
    pub cpu_history: VecDeque<f32>,
    pub mem_history: VecDeque<f32>,
    pub net_rx: f64,
    pub net_tx: f64,
    pub net_total_rx: u64,
    pub net_total_tx: u64,
    pub net_iface: String,
    pub net_ip: String,
    /// IPv4 default gateway of the busiest interface
    pub net_gateway: String,
    /// all-time traffic (today, this month, everything) from the statistics store
    pub traffic: crate::traffic::Summary,
    /// every hardware interface with its own rate (refreshed while the popup is open)
    pub net_ifaces: Vec<net::NetIface>,
    pub net_history: VecDeque<(f32, f32)>,
    /// host the latency probe targets; empty = no probe (remote machines)
    pub net_ping_host: String,
    /// ms, from the ICMP probe while the popup is open
    pub net_latency: Option<f32>,
    pub net_jitter: Option<f32>,
    pub disk_read: f64,
    pub disk_write: f64,
    pub disk_history: VecDeque<(f32, f32)>,
    pub drives: Vec<drives::Drive>,
    pub gpu: Option<f32>,
    pub gpu_history: VecDeque<f32>,
    pub gpu_name: String,
    /// that card was there and is not now (eco mode, an eGPU unplugged)
    pub gpu_gone: bool,
    pub gpu_adapters: Vec<gpu::AdapterInfo>,
    pub gpu_primary: Option<gpu::AdapterInfo>,
    /// physical disks with model/bus/size; rates filled while the popup is open
    pub disks: Vec<disks::PhysicalDisk>,
    pub mem_modules: Vec<smbios::MemModule>,
    pub mem_summary: Option<String>,
    /// memory channels in use, from the module locators in SMBIOS
    pub mem_channels: Option<usize>,
    pub vram_used: u64,
    pub vram_budget: u64,
    pub vram_total: u64,
    pub battery: Option<battery::Battery>,
    pub battery_detail: Option<battery::BatteryDetail>,
    /// the battery driver's figures (name, capacities, cycles; refreshed while the popup is open)
    pub battery_packs: Vec<battery::Pack>,
    /// level history, smoothed power, time on battery
    pub battery_track: battery::Track,
    pub top_cpu: Vec<processes::ProcInfo>,
    pub top_mem: Vec<processes::ProcInfo>,
    pub top_io: Vec<processes::ProcInfo>,
    /// busiest apps on the network; None without the trace session (no administrator rights)
    pub top_net: Option<Vec<processes::ProcInfo>>,
    /// busiest apps on the graphics card shown
    pub top_gpu: Vec<processes::ProcInfo>,
    pub top_n: usize,
    /// memory breakdown for the popup (details only)
    pub mem_processes: u64,
    /// the lists of processes are sampled now; before that an empty one means nothing
    pub procs_sampled: bool,
    pub mem_kernel_paged: u64,
    pub mem_kernel_nonpaged: u64,
    pub mem_cache: u64,
    /// false when the PDH "GPU Engine" counters do not exist (pre-Windows 10 or no driver support)
    pub gpu_available: bool,
    pub battery_available: bool,
    /// camera usage records exist from Windows 10 1903; the microphone (audio sessions) everywhere
    pub camera_supported: bool,
    /// longest first; read only while an alert rule watches them (`collector::Settings::capture`)
    pub mic_use: Vec<capture::CaptureUse>,
    pub camera_use: Vec<capture::CaptureUse>,
    /// steadiest memory growth over the last hours; sampled only while that alert rule is on
    pub mem_growth: Vec<growth::Grower>,
    /// the local fixed drive with the least free space; read once a minute (disk-space alert)
    pub low_drive: Option<drives::Drive>,
    /// all of them, read with it
    pub fixed_drives: Vec<drives::Drive>,
    /// CPU package temperature, if a sensor source has one
    pub cpu_temp: Option<f32>,
    /// current clock per displayed core, MHz; empty when unknown
    pub cpu_freq: Vec<u32>,
    /// hottest GPU, °C, from the display driver (None: no GPU reports it)
    pub gpu_temp: Option<f32>,
    pub gpu_fan_rpm: Option<u32>,
    /// readings of the LibreHardwareMonitor helper (empty when it is off or stopped)
    pub ext_sensors: Vec<crate::sensorhost::Reading>,
    pub helper: crate::sensorhost::HelperInfo,
    pub helper_enabled: bool,
    /// the helper stopped by itself and is about to be started again
    pub helper_restarting: bool,
    /// the helper keeps failing to start or to run (`Supervisor::failing`)
    pub helper_failing: bool,
    /// average and peak of every row of the sensors panel since the start
    pub sensor_stats: sensorview::SensorStats,
    /// SMART data per drive from the helper (kept while the disk window is closed)
    pub smart: Vec<crate::sensorhost::SmartDrive>,
    /// condition of the drives as last read, for the drive alert (kept for hours: read rarely)
    pub drive_health: Vec<DriveHealth>,
    pub smart_owners: Vec<SmartOwner>,
}

/// The drive a SMART reading belongs to (`note_health`).
#[derive(Clone, Debug, PartialEq)]
pub struct SmartOwner {
    index: u32,
    /// the name in the reading
    reading: String,
    /// `PhysicalDisk::model` and `key`
    disk: String,
    key: String,
    /// it came before Windows' list had the drive: named as in the reading until then
    ahead: bool,
}

/// What the drive alert goes by: remaining life in %, or `alerts::CAUTION` / `alerts::BAD`.
#[derive(Clone, Debug, PartialEq)]
pub struct DriveHealth {
    pub index: u32,
    /// its name, numbered when two are the same model (`PhysicalDisk::key`)
    pub model: String,
    /// as the helper names it: stays when another one of the model comes or goes
    pub drive: String,
    pub value: f32,
}

impl MetricsData {
    /// Take the helper's readings in: the CPU temperature only comes from there (it needs the
    /// PawnIO driver); a GPU temperature the display driver does not report may.
    pub fn apply_helper(&mut self, readings: Vec<crate::sensorhost::Reading>, info: crate::sensorhost::HelperInfo) {
        // Never promote a stopped helper's last batch into live temperatures or alerts.
        let mut readings = if info.running { readings } else { Vec::new() };
        if self.gpu_gone {
            // the library keeps the last values of a card it can no longer read
            let cards: Vec<&str> = readings.iter().filter(|r| r.hw_type.starts_with("Gpu")).map(|r| r.hw.as_str()).collect();
            if let Some(gone) = sensorview::main_gpu(&cards, self).map(str::to_string) {
                readings.retain(|r| !(r.hw_type.starts_with("Gpu") && r.hw == gone));
            }
        }
        let temp = |hw: &dyn Fn(&crate::sensorhost::Reading) -> bool, names: &[&str]| -> Option<f32> {
            // the warmest of that name: one per socket on a machine with two CPUs
            for n in names {
                let of_name: Vec<f32> = readings.iter().filter(|r| hw(r) && r.kind == "Temperature" && r.name == *n).map(|r| r.value).collect();
                if let Some(&first) = of_name.first() {
                    return Some(of_name.iter().copied().filter(|v| sensorview::temp_ok(*v)).reduce(f32::max).unwrap_or(first));
                }
            }
            // otherwise the warmest plausible one ("Distance to TjMax" counts down, not up)
            readings
                .iter()
                .filter(|r| hw(r) && r.kind == "Temperature" && !r.name.contains("Distance") && sensorview::temp_ok(r.value))
                .map(|r| r.value)
                .reduce(f32::max)
        };
        self.cpu_temp = temp(&|r| r.hw_type == "Cpu", &sensorview::CPU_MAIN_TEMP).filter(|v| sensorview::temp_ok(*v));
        if self.gpu_temp.is_none() && !self.gpu_gone {
            // the card the GPU windows show, by the same rule
            let cards: Vec<&str> = readings.iter().filter(|r| r.hw_type.starts_with("Gpu")).map(|r| r.hw.as_str()).collect();
            if let Some(main) = sensorview::main_gpu(&cards, self) {
                let main = main.to_string();
                self.gpu_temp = temp(&|r| r.hw_type.starts_with("Gpu") && r.hw == main, &sensorview::GPU_MAIN_TEMP).filter(|v| sensorview::temp_ok(*v));
            }
        }
        self.ext_sensors = readings;
        self.helper = info;
        // one sample of every panel row per tick, so the averages cover the whole run
        let groups = sensorview::build(self);
        self.sensor_stats.record(&groups);
    }

    /// A new SMART reading (empty: none this time, the last one stays): the condition of every
    /// drive that gave an answer.
    pub fn note_health(&mut self) {
        // whose reading it is: the drive that had the number when it first came. After a swap the
        // old one's values stay a while under the new one's number, or the new one's come before
        // Windows' list has it; a name alone cannot tell (a USB bridge has one of its own)
        if self.smart.is_empty() {
            self.smart_owners.clear();
        }
        for s in &self.smart {
            let Some(d) = self.disks.iter().find(|d| d.index == s.index) else { continue };
            let bound = |ahead: bool| SmartOwner {
                index: s.index,
                reading: s.model.clone(),
                disk: d.model.clone(),
                key: if ahead { s.model.clone() } else { d.key.clone() },
                ahead,
            };
            match self.smart_owners.iter_mut().find(|o| o.index == s.index) {
                None => self.smart_owners.push(bound(false)),
                // another drive's reading, and the list still has the one before
                Some(o) if o.reading != s.model => *o = bound(o.disk == d.model && alike(&s.model, &d.model) == 0),
                Some(o) if o.disk != d.model => {
                    if o.ahead || alike(&s.model, &d.model) > alike(&s.model, &o.disk) {
                        *o = bound(false);
                    }
                }
                Some(o) if !o.ahead => o.key = d.key.clone(),
                Some(_) => {}
            }
        }
        if self.smart.is_empty() {
            return;
        }
        let known = |s: &crate::sensorhost::SmartDrive| {
            let value = match crate::drivewin::health(s) {
                // wear alone is no error: the rule has a limit of its own for it
                2 | 3 if crate::drivewin::only_worn(s) => s.life.map_or(100.0, f32::from),
                3 => crate::alerts::BAD,
                2 => crate::alerts::CAUTION,
                1 => s.life.map_or(100.0, f32::from),
                _ => return None,
            };
            let model = self.smart_owners.iter().find(|o| o.index == s.index).map_or_else(|| s.model.clone(), |o| o.key.clone());
            Some(DriveHealth { index: s.index, model, drive: s.model.clone(), value })
        };
        self.drive_health = self.smart.iter().filter_map(known).collect();
    }

    /// CPU first (what users watch), then the GPU, then the hottest disk.
    pub fn headline_temp(&self) -> Option<(&'static str, f32)> {
        if let Some(t) = self.cpu_temp {
            return Some(("CPU", t));
        }
        if let Some(t) = self.gpu_temp {
            return Some(("GPU", t));
        }
        let (hot, t) = self.disks.iter().filter_map(|d| Some((d, self.disk_temp(d)?))).max_by(|a, b| a.1.total_cmp(&b.1))?;
        Some((if hot.ssd == Some(false) { "HDD" } else { "SSD" }, t))
    }

    /// The temperature of the hottest drive.
    pub fn hottest_disk(&self) -> Option<f32> {
        self.disks.iter().filter_map(|d| self.disk_temp(d)).reduce(f32::max)
    }

    /// By drive number, and by name when the helper sent one (another drive may hold the number
    /// until the helper reads again). Names differ at times (Windows names a USB enclosure's
    /// bridge, the helper the drive): then by number while neither name belongs to another drive.
    pub fn smart_of(&self, d: &disks::PhysicalDisk) -> Option<&crate::sensorhost::SmartDrive> {
        let s = self.smart.iter().find(|s| s.index == d.index)?;
        if s.model.trim().is_empty() || same_drive_name(&s.model, &d.model) {
            return Some(s);
        }
        // shortcut: a stick swapped for one of another name gets the old values until the helper reads the drives again (2 min); a size from the helper would tell them apart
        let named_elsewhere = self.disks.iter().any(|o| o.index != d.index && same_drive_name(&s.model, &o.model)) || self.smart.iter().any(|o| o.index != d.index && same_drive_name(&o.model, &d.model));
        (!named_elsewhere).then_some(s)
    }

    /// Windows' reading, else the helper's: by number and name, else the only drive of that
    /// name, else by number.
    pub fn disk_temp(&self, d: &disks::PhysicalDisk) -> Option<f32> {
        if let Some(t) = d.temp_c {
            return Some(t);
        }
        let temps: Vec<&crate::sensorhost::Reading> =
            self.ext_sensors.iter().filter(|r| r.hw_type == "Storage" && sensorview::drive_temp(r)).collect();
        let number = |r: &crate::sensorhost::Reading| sensorview::drive_number(r);
        let named = |r: &crate::sensorhost::Reading| same_drive_name(&r.hw, &d.model);
        let unique_name = self.disks.iter().filter(|o| same_drive_name(&o.model, &d.model)).count() == 1;
        temps
            .iter()
            .find(|r| number(r) == Some(d.index) && named(r))
            .or_else(|| temps.iter().find(|r| unique_name && named(r)))
            .or_else(|| temps.iter().find(|r| number(r) == Some(d.index)))
            .map(|r| r.value)
            // a drive read only through Windows has no sensor readings, only its SMART values
            .or_else(|| self.smart_of(d).and_then(|s| s.temp).map(|t| t as f32).filter(|t| sensorview::temp_ok(*t)))
    }

    /// Where to draw a divider in the core charts: before core i when its socket or its
    /// efficiency class differs from core i-1.
    pub fn cpu_breaks(&self) -> Vec<bool> {
        (0..self.cpu_cores.len())
            .map(|i| {
                i > 0
                    && (self.cpu_classes.get(i) != self.cpu_classes.get(i - 1)
                        || self.cpu_packages.get(i) != self.cpu_packages.get(i - 1))
            })
            .collect()
    }

    /// Average current clock in MHz over the displayed cores of `class` (None = all cores).
    pub fn cpu_clock(&self, class: Option<u8>) -> Option<u32> {
        self.cpu_clock_of(|c| class.is_none_or(|k| c == k))
    }

    /// Average current clock of the E-cores: every class below the highest, as `cpu_pe` counts
    /// them (P, E and low-power E cores: both E kinds).
    pub fn cpu_clock_e(&self) -> Option<u32> {
        let top = self.cpu_classes.iter().cloned().max().unwrap_or(0);
        self.cpu_clock_of(|c| c != top)
    }

    fn cpu_clock_of(&self, class: impl Fn(u8) -> bool) -> Option<u32> {
        let mut sum = 0u64;
        let mut n = 0u64;
        for (i, f) in self.cpu_freq.iter().enumerate() {
            if *f == 0 || !class(self.cpu_classes.get(i).cloned().unwrap_or(0)) {
                continue;
            }
            sum += *f as u64;
            n += 1;
        }
        if n > 0 {
            Some((sum / n) as u32)
        } else {
            None
        }
    }

    pub fn cpu_hybrid(&self) -> bool {
        self.cpu_classes.iter().any(|c| *c != self.cpu_classes[0])
    }

    /// (P-core count, E-core count, P load, E load). P = highest efficiency class. The counts
    /// are cores (a core's second thread is not one), the loads the average of their threads.
    pub fn cpu_pe(&self) -> (usize, usize, f32, f32) {
        let top = self.cpu_classes.iter().cloned().max().unwrap_or(0);
        // (cores, threads, load sum)
        let mut p = (0usize, 0usize, 0f32);
        let mut e = (0usize, 0usize, 0f32);
        for (i, v) in self.cpu_cores.iter().enumerate() {
            let c = if self.cpu_classes.get(i).cloned().unwrap_or(top) == top { &mut p } else { &mut e };
            if !self.cpu_smt.get(i).cloned().unwrap_or(false) {
                c.0 += 1;
            }
            c.1 += 1;
            c.2 += v;
        }
        let avg = |c: (usize, usize, f32)| if c.1 > 0 { c.2 / c.1 as f32 } else { 0.0 };
        (p.0, e.0, avg(p), avg(e))
    }
}

/// The collectors plus the data they fill; lives on the collector thread.
pub struct Metrics {
    pub data: MetricsData,
    cpu: cpu::Cpu,
    net: net::Net,
    pdh: Option<pdh::Pdh>,
    gpu_dev: gpu::Gpu,
    /// next search for the adapter after its counters vanished (a driver update gives a new LUID)
    gpu_retry: std::time::Instant,
    /// re-detections since the adapter was lost that found only a smaller one
    gpu_misses: u8,
    /// every adapter seen since the start (a driver update adds one)
    gpu_luids: Vec<(u32, i32)>,
    /// the helper's GPU readings freeze on the old driver: the collector restarts it
    pub gpu_changed: bool,
    /// the network window is open: addresses and Wi-Fi details are asked for (only it shows them)
    pub net_window: bool,
    /// a window with a process list is open (CPU, GPU, memory, disk, network)
    pub proc_window: bool,
    /// the battery window is open: its packs are read (only it shows them)
    pub battery_window: bool,
    /// an adapter came that was not there a sample before: a bigger card may be back (eco mode,
    /// eGPU), also with a LUID seen before
    gpu_new: bool,
    gpu_last: Vec<(u32, i32)>,
    /// an adapter came that was never there before while the card shown was missing
    gpu_replaced: bool,
    /// battery packs are costly to read (device listing, several driver calls)
    packs_due: std::time::Instant,
    procs: processes::Processes,
    /// hardware index per displayed core; Windows numbers in die order, which interleaves P and
    /// E clusters on Arrow Lake
    cpu_order: Vec<usize>,
    /// CPU load as Task Manager shows it (% Processor Utility); false = busy time only
    pub cpu_utility: bool,
    /// a drive-temperature alert is on: the drives are probed also with no window open
    pub disk_alert: bool,
    /// the temperature history records: the SSDs are asked about once a minute (a hard disk could
    /// be kept awake by it)
    pub temp_history: bool,
    history_asked: std::time::Instant,
    /// the graphics window is open or a GPU alert counts: the load of each program on the card
    pub gpu_window: bool,
    /// samples taken, to space out the slower sensor reads
    ticks: u64,
    /// the disks were asked for their temperature at least once
    disks_probed: bool,
    /// the disk temperatures were wanted on the last sample (see `update`)
    disks_shown: bool,
    /// read by the chores thread: a drive that hangs must not stop the sampling
    temp_request: Option<TempRequest>,
    /// keys of the physical disks switched off in the popup (kept for a new disk list)
    disks_disabled: Vec<String>,
    /// sample the per-process lists without a popup (an alert rule is counting); see `watch_processes`
    watching: bool,
}

impl Deref for Metrics {
    type Target = MetricsData;
    fn deref(&self) -> &MetricsData {
        &self.data
    }
}

impl DerefMut for Metrics {
    fn deref_mut(&mut self) -> &mut MetricsData {
        &mut self.data
    }
}

impl Metrics {
    pub fn new(top_n: usize, net_disabled: &[String], disks_disabled: &[String]) -> Self {
        let cpu = cpu::Cpu::new();
        let cores = cpu.cores.len();
        let gpu_dev = gpu::Gpu::new();
        let pdh = pdh::Pdh::new();
        let gpu_available = pdh.as_ref().map(|p| p.gpu_available()).unwrap_or(false);
        // (the driver may say "unknown" for a moment, as Windows starts: the battery device counts too)
        let battery_available = battery::read().is_some() || !battery::packs().is_empty();
        let cpu_order: Vec<usize> = (0..cores).collect();
        let mem_modules = smbios::memory_modules();
        let mem_summary = smbios::summary(&mem_modules);
        let mem_channels = smbios::channels(&mem_modules);
        let data = MetricsData {
            cpu_name: cpu.name.clone(),
            cpu_classes: cpu.classes.clone(),
            cpu_packages: cpu.packages.clone(),
            cpu_smt: cpu.smt.clone(),
            cpu_ids: (0..cores as u16).collect(),
            cpu_sockets: cpu.packages.iter().cloned().max().map(|m| m as usize + 1).unwrap_or(1),
            gpu_name: gpu_dev.name.clone(),
            gpu_adapters: gpu_dev.adapters.clone(),
            gpu_primary: gpu_dev.primary().cloned(),
            disks: disks::with_disabled(disks::enumerate(), disks_disabled),
            mem_modules,
            mem_summary,
            mem_channels,
            vram_total: gpu_dev.vram_total,
            top_n: top_n.max(1),
            gpu_available,
            battery_available,
            camera_supported: capture::supported(),
            ..Default::default()
        };
        Self {
            data,
            cpu,
            net: net::Net::new(net_disabled),
            pdh,
            gpu_dev,
            gpu_retry: std::time::Instant::now(),
            gpu_misses: 0,
            gpu_luids: Vec::new(),
            gpu_changed: false,
            net_window: false,
            proc_window: false,
            battery_window: false,
            gpu_new: false,
            gpu_last: Vec::new(),
            gpu_replaced: false,
            packs_due: std::time::Instant::now(),
            procs: processes::Processes::new(cores, top_n),
            cpu_order,
            cpu_utility: true,
            disk_alert: false,
            temp_history: false,
            history_asked: std::time::Instant::now(),
            gpu_window: false,
            ticks: 0,
            disks_probed: false,
            disks_shown: false,
            temp_request: None,
            disks_disabled: disks_disabled.to_vec(),
            watching: false,
        }
    }

    /// Display order of cores: hardware order, or P-cores first then E-cores.
    pub fn set_group_pe(&mut self, group: bool) {
        let n = self.cpu.cores.len();
        self.cpu_order = (0..n).collect();
        if group {
            // socket first, then P-cores before E-cores within it
            let cpu = &self.cpu;
            self.cpu_order.sort_by_key(|&i| (cpu.packages.get(i).cloned().unwrap_or(0), std::cmp::Reverse(cpu.classes.get(i).cloned().unwrap_or(0)), i));
        }
        self.data.cpu_classes = self.cpu_order.iter().map(|&i| self.cpu.classes.get(i).cloned().unwrap_or(0)).collect();
        self.data.cpu_packages = self.cpu_order.iter().map(|&i| self.cpu.packages.get(i).cloned().unwrap_or(0)).collect();
        self.data.cpu_smt = self.cpu_order.iter().map(|&i| self.cpu.smt.get(i).cloned().unwrap_or(false)).collect();
        self.data.cpu_ids = self.cpu_order.iter().map(|&i| i as u16).collect();
        self.data.cpu_cores = self.cpu_order.iter().map(|&i| self.cpu.cores.get(i).cloned().unwrap_or(0.0)).collect();
    }

    pub fn set_net_disabled(&mut self, disabled: &[String]) {
        self.net.set_disabled(disabled);
        self.data.net_ifaces = self.net.ifaces.clone();
    }

    pub fn set_disks_disabled(&mut self, disabled: &[String]) {
        self.disks_disabled = disabled.to_vec();
        self.data.disks = disks::with_disabled(std::mem::take(&mut self.data.disks), disabled);
    }

    pub fn take_temp_request(&mut self) -> Option<TempRequest> {
        self.temp_request.take()
    }

    /// Temperatures read by the chores thread (`probe_disk_temps`).
    pub fn set_disk_temps(&mut self, got: Vec<(u32, Option<f32>, Option<bool>)>) {
        for (index, t, ssd) in got {
            let Some(disk) = self.data.disks.iter_mut().find(|x| x.index == index) else { continue };
            // no longer wanted since they were asked for: not shown, not kept (the history keeps
            // those of the SSDs)
            let t = t.filter(|_| self.disks_shown || (self.temp_history && ssd.or(disk.ssd) == Some(true)));
            // keep the last reading through a missed probe or two, or it flickers
            if t.is_some() {
                disk.temp_c = t;
                disk.temp_misses = 0;
            } else {
                disk.temp_misses = disk.temp_misses.saturating_add(1);
                if disk.temp_misses >= 3 {
                    disk.temp_c = None;
                }
            }
            if ssd.is_some() {
                disk.ssd = ssd;
            }
        }
    }

    /// USB drives come and go; a disk that stays keeps its temperature and SSD flag.
    pub fn set_disks(&mut self, found: Vec<disks::PhysicalDisk>) {
        let mut fresh = disks::with_disabled(found, &self.disks_disabled);
        for n in fresh.iter_mut() {
            if let Some(o) = self.data.disks.iter().find(|o| o.index == n.index && o.model == n.model) {
                n.temp_c = o.temp_c;
                n.temp_misses = o.temp_misses;
                n.ssd = o.ssd.or(n.ssd);
                n.read_bps = o.read_bps;
                n.write_bps = o.write_bps;
            }
        }
        if fresh.len() != self.data.disks.len() || fresh.iter().zip(&self.data.disks).any(|(a, b)| a.index != b.index || a.model != b.model) {
            crate::log!("disks: {} physical disks now", fresh.len());
        }
        self.data.disks = fresh;
    }

    pub fn set_top_n(&mut self, n: usize) {
        self.procs.top_n = n.max(1);
        self.data.top_n = self.procs.top_n;
    }

    /// Sample per process without a popup, so an alert can name the program behind the load.
    pub fn watch_processes(&mut self, on: bool, details: bool) {
        if on && !self.watching && !(details && self.proc_window) {
            self.procs.reset();
            self.procs.update();
        }
        self.watching = on;
    }

    /// Found by the chores thread: on a busy or sleeping disk that can take a while.
    pub fn set_drives(&mut self, list: Vec<drives::Drive>, letters: &[(String, u32)]) {
        self.data.drives = list;
        disks::apply_letters(&mut self.data.disks, letters);
    }

    /// Popup opens: a fresh baseline, so the first per-process sample is not garbage.
    pub fn begin_details(&mut self) {
        if self.proc_window {
            self.procs.reset();
            self.procs.update();
            // memory needs no second sample: shown at once (CPU, disk and network follow shortly)
            self.data.top_mem = self.procs.top_mem.clone();
            self.data.mem_processes = self.procs.mem_total;
        }
        self.packs_due = std::time::Instant::now();
        self.update_details();
    }

    /// Closing: the bytes since the last tick go into the statistics too.
    pub fn final_traffic(&mut self) {
        self.net.update();
        crate::traffic::record(&self.net.deltas, 0.0);
    }

    /// Interfaces changed (adapter or link): re-sample now, not on the next tick.
    pub fn refresh_net(&mut self) {
        self.net.update();
        // the bytes since the last tick count too, or they would be lost to the statistics
        crate::traffic::record(&self.net.deltas, 0.0);
        self.net_details();
    }

    /// The adapter in use, its addresses and the adapter list, read again.
    fn net_details(&mut self) {
        self.net.update_details();
        let d = &mut self.data;
        d.net_iface = self.net.iface_name.clone();
        d.net_ip = self.net.iface_ip.clone();
        d.net_gateway = self.net.iface_gateway.clone();
        d.net_ifaces = self.net.ifaces.clone();
    }

    fn update_details(&mut self) {
        // (the address table and the Wi-Fi service, every second: only for the window that shows them)
        if self.net_window {
            self.net_details();
        }
        let d = &mut self.data;
        self.gpu_dev.update();
        // all programs' video memory (Task Manager's "Dedicated GPU memory"); DXGI's figure is
        // only this program's own, which is next to nothing
        let dedicated = self.pdh.as_ref().and_then(|p| p.gpu_dedicated(&self.gpu_dev.luid));
        d.vram_used = dedicated.unwrap_or(self.gpu_dev.vram_used);
        d.vram_budget = self.gpu_dev.vram_budget;
        // (the battery's detail comes with every sample; its packs change slowly: every 30 s)
        if d.battery.is_none() {
            d.battery_packs.clear();
        } else if self.battery_window && std::time::Instant::now() >= self.packs_due {
            self.packs_due = std::time::Instant::now() + std::time::Duration::from_secs(30);
            d.battery_packs = battery::packs();
        }
    }

    /// The card after a driver update (it comes back under a new LUID): found again, at most once
    /// a minute, also with no window open, as the taskbar's GPU load and temperature go by it.
    fn refind_gpu(&mut self) {
        // (no memory counter, as in a VM: nothing tells a lost card)
        if !self.pdh.as_ref().is_some_and(|p| p.gpu_mem_available()) {
            return;
        }
        let dedicated = self.pdh.as_ref().and_then(|p| p.gpu_dedicated(&self.gpu_dev.luid));
        if dedicated.is_some() && !self.gpu_new {
            self.gpu_misses = 0;
            return;
        }
        // (at most once a minute: a laptop's card that sleeps leaves the list and comes back often;
        // also when there was no card at the start: its driver may just be installing)
        if std::time::Instant::now() < self.gpu_retry {
            return;
        }
        let recheck = std::mem::take(&mut self.gpu_new);
        self.gpu_retry = std::time::Instant::now() + std::time::Duration::from_secs(60);
        let g = gpu::Gpu::new();
        let take;
        (take, self.gpu_misses) = gpu_switch(dedicated.is_some(), recheck, !g.luid.is_empty(), self.gpu_dev.vram_total, g.vram_total, self.gpu_misses);
        if take {
            // another card: the helper started before knows only the last one, and keeps its values
            self.gpu_changed |= self.gpu_dev.name != g.name;
            self.gpu_dev = g;
            self.gpu_dev.update();
            let d = &mut self.data;
            d.gpu_name = self.gpu_dev.name.clone();
            d.gpu_adapters = self.gpu_dev.adapters.clone();
            d.gpu_primary = self.gpu_dev.primary().cloned();
            d.vram_total = self.gpu_dev.vram_total;
        }
    }

}

/// Whether the card Windows names now replaces the one shown (`still_there`: that one still has
/// its memory counter; `found`: Windows names a card at all), and the misses after it.
fn gpu_switch(still_there: bool, recheck: bool, found: bool, vram_shown: u64, vram_new: u64, misses: u8) -> (bool, u8) {
    if still_there {
        // only a bigger one that came back (a new adapter was seen) replaces it
        return if recheck && found && vram_new > vram_shown { (true, 0) } else { (false, misses) };
    }
    // lost: a smaller stand-in (basic display adapter, iGPU) while the driver installs is
    // ignored; after 10 misses the card is gone for good and the smaller one is taken
    let smaller = vram_new < vram_shown;
    let misses = if found && smaller { misses.saturating_add(1) } else { misses };
    if found && (!smaller || misses >= 10) {
        (true, 0)
    } else {
        (false, misses)
    }
}

impl Metrics {
    pub fn update(&mut self, details: bool) {
        self.cpu.update();
        // one PDH collection per tick feeds CPU utility, clocks, disk and GPU
        if let Some(p) = self.pdh.as_mut() {
            p.gpu_luid.clone_from(&self.gpu_dev.luid);
            p.per_process = (details && self.gpu_window) || self.watching;
            p.update();
        }
        self.refind_gpu();
        let d = &mut self.data;
        // over 64 threads the own query counts only the first processor group (half the load on
        // a 128-thread CPU): the counters' figure then, which covers them all
        let utility = if self.cpu_utility || self.cpu.partial { self.pdh.as_ref().and_then(|p| p.cpu_utility()) } else { None };
        match utility {
            Some((total, per)) if per.len() >= self.cpu_order.len() => {
                // Task Manager's figure; the system / user split of the busy time keeps its
                // proportions and is scaled to that total
                d.cpu_cores = self.cpu_order.iter().map(|&i| per.get(i).cloned().unwrap_or(0.0)).collect();
                let busy = self.cpu.system + self.cpu.user;
                let (sys, user) = if busy > 0.0 { (total * self.cpu.system / busy, total * self.cpu.user / busy) } else { (0.0, 0.0) };
                d.cpu_total = total;
                d.cpu_system = sys;
                d.cpu_user = user;
            }
            _ => {
                d.cpu_cores = self.cpu_order.iter().map(|&i| self.cpu.cores.get(i).cloned().unwrap_or(0.0)).collect();
                d.cpu_total = self.cpu.total;
                d.cpu_system = self.cpu.system;
                d.cpu_user = self.cpu.user;
            }
        }
        push(&mut d.cpu_history, d.cpu_total);

        d.mem.update();
        push(&mut d.mem_history, d.mem.pct);

        self.net.update();
        d.net_rx = self.net.rx_bps;
        d.net_tx = self.net.tx_bps;
        d.net_total_rx = self.net.total_rx;
        d.net_total_tx = self.net.total_tx;
        d.net_ifaces = self.net.ifaces.clone();
        push(&mut d.net_history, (d.net_rx as f32, d.net_tx as f32));
        crate::traffic::record(&self.net.deltas, self.net.dt);
        d.traffic = crate::traffic::summary();

        if let Some(p) = self.pdh.as_ref() {
            d.gpu = p.gpu_pct;
            let raw = p.core_freqs();
            d.cpu_freq = if raw.len() >= self.cpu_order.len() { self.cpu_order.iter().map(|&i| raw.get(i).cloned().unwrap_or(0)).collect() } else { Vec::new() };
            // average and peak of the clock the CPU window shows (all cores, or per core class)
            if let Some(c) = d.cpu_clock(None) {
                d.sensor_stats.add(CPU_CLOCK, c as f32);
            }
            if d.cpu_hybrid() {
                let top = d.cpu_classes.iter().cloned().max().unwrap_or(0);
                if let Some(c) = d.cpu_clock(Some(top)) {
                    d.sensor_stats.add(CPU_CLOCK_P, c as f32);
                }
                if let Some(c) = d.cpu_clock_e() {
                    d.sensor_stats.add(CPU_CLOCK_E, c as f32);
                }
            }
            // (an unplugged disk has no counter any more: not its last rate until it goes)
            for disk in d.disks.iter_mut() {
                disk.read_bps = 0.0;
                disk.write_bps = 0.0;
            }
            let per = p.per_disk();
            if !d.disks.is_empty() && !per.is_empty() {
                // the listed disks that are on: _Total counts a mounted VHD(X) or Dev Drive and
                // the disk its file is on, the same bytes twice (shortcut: a USB disk plugged in
                // counts from the next search for disks, within a minute)
                let (mut r, mut w) = (0.0, 0.0);
                for (index, dr, dw) in per {
                    if let Some(disk) = d.disks.iter_mut().find(|disk| disk.index == index) {
                        disk.read_bps = dr;
                        disk.write_bps = dw;
                        if disk.enabled {
                            r += dr;
                            w += dw;
                        }
                    }
                }
                d.disk_read = r;
                d.disk_write = w;
            } else {
                d.disk_read = p.disk_read_bps;
                d.disk_write = p.disk_write_bps;
            }
        }
        push(&mut d.disk_history, (d.disk_read as f32, d.disk_write as f32));
        push(&mut d.gpu_history, d.gpu.unwrap_or(0.0));

        d.battery = battery::read();
        d.battery_available |= d.battery.is_some();
        // (a short "unknown" from the driver, after waking: the history stays)
        if let Some(b) = d.battery {
            let det = battery::detail();
            d.battery_detail = det;
            d.battery_track.update(b, det, std::time::Instant::now(), crate::util::now_stamp());
        }

        // cheap kernel query, every sample; only the named card (not the iGPU), else all (VM,
        // driver without a LUID)
        let mut gpus = sensors::gpus();
        // an adapter never seen before (a driver update gives the card a new one; a powered-down
        // card of a laptop leaves the list and comes back with its old one: no change)
        let new_adapter = note_adapters(&mut self.gpu_luids, gpus.iter().map(|g| g.luid));
        self.gpu_changed |= new_adapter;
        let now: Vec<(u32, i32)> = gpus.iter().map(|g| g.luid).collect();
        self.gpu_new |= !self.gpu_last.is_empty() && now.iter().any(|l| !self.gpu_last.contains(l));
        self.gpu_last = now;
        let luid = |g: &sensors::GpuSensor| gpu::luid_name(g.luid.0, g.luid.1);
        // the card's own; once it was in this list also when it is gone (eco mode, an eGPU
        // unplugged): no temperature then, not the integrated GPU's under the card's name
        let card_seen = !self.gpu_dev.luid.is_empty() && self.gpu_luids.iter().any(|l| gpu::luid_name(l.0, l.1).eq_ignore_ascii_case(&self.gpu_dev.luid));
        let listed = gpus.iter().any(|g| luid(g).eq_ignore_ascii_case(&self.gpu_dev.luid));
        // (an empty list is a query that failed or a driver being swapped, not a missing card)
        d.gpu_gone = card_gone(listed, card_seen && !gpus.is_empty(), new_adapter, &mut self.gpu_replaced);
        if card_seen || listed {
            gpus.retain(|g| luid(g).eq_ignore_ascii_case(&self.gpu_dev.luid));
        }
        // the taskbar's temperature of the last sample, the helper's GPU value included (it is
        // added after this, in `apply_helper`)
        let had_temp = d.cpu_temp.is_some() || d.gpu_temp.is_some();
        d.gpu_temp = gpus.iter().filter_map(|g| g.temp_c).reduce(f32::max);
        d.gpu_fan_rpm = gpus.iter().filter_map(|g| g.fan_rpm).max();
        // disk temperatures change slowly: every 10th sample (and once right away for the popup),
        // and only while something shows them: a window, a drive-temperature alert, or the
        // taskbar temperature when there is no CPU or GPU temperature to show instead
        let first_details = details && !self.disks_probed;
        if !details {
            self.disks_probed = self.ticks == 0;
        }
        let shown = details || self.disk_alert || !(had_temp || d.gpu_temp.is_some());
        // (the history alone: only the SSDs, once a minute)
        let history = self.temp_history && !shown;
        // (and a drive whose kind is not known yet, until it told or three times did not)
        let asked = |x: &disks::PhysicalDisk| x.ssd == Some(true) || (x.ssd.is_none() && x.temp_misses < 3);
        if !shown && self.ticks > 0 {
            // not asked for any more: an old reading must not live on in the statistics (the
            // average of the sensors window) or come back as current later
            for disk in d.disks.iter_mut().filter(|x| !(history && x.ssd == Some(true))) {
                disk.temp_c = None;
                if !history || disk.ssd.is_some() {
                    disk.temp_misses = 0;
                }
            }
        }
        // wanted again (an alert switched on, the CPU temperature gone): measured right away
        let newly = shown && !self.disks_shown;
        self.disks_shown = shown;
        if (self.ticks % 10 == 0 && shown) || first_details || newly {
            self.disks_probed = true;
            self.temp_request = Some(d.disks.iter().map(|x| (x.index, x.ssd)).collect());
        } else if history && self.history_asked.elapsed().as_secs() >= 60 {
            self.history_asked = std::time::Instant::now();
            self.temp_request = Some(d.disks.iter().filter(|x| asked(x)).map(|x| (x.index, x.ssd)).collect());
        }
        self.ticks += 1;

        let procs = details && self.proc_window;
        d.procs_sampled = procs || self.watching;
        if d.procs_sampled {
            self.procs.gpu_load = self.pdh.as_mut().map(|p| std::mem::take(&mut p.gpu_procs)).unwrap_or_default();
            self.procs.update();
            d.top_gpu = self.procs.top_gpu.clone();
            d.top_cpu = self.procs.top_cpu.clone();
            d.top_mem = self.procs.top_mem.clone();
            d.top_io = self.procs.top_io.clone();
            d.top_net = self.procs.top_net.clone();
            d.mem_processes = self.procs.mem_total;
        } else {
            // the next window opens on "collecting", not on the processes of last time
            d.top_cpu.clear();
            d.top_gpu.clear();
            d.top_io.clear();
            if let Some(n) = d.top_net.as_mut() {
                n.clear();
            }
        }
        if procs {
            unsafe {
                use windows::Win32::System::ProcessStatus::{GetPerformanceInfo, PERFORMANCE_INFORMATION};
                let mut pi = PERFORMANCE_INFORMATION { cb: std::mem::size_of::<PERFORMANCE_INFORMATION>() as u32, ..Default::default() };
                if GetPerformanceInfo(&mut pi, pi.cb).is_ok() {
                    let page = pi.PageSize as u64;
                    d.mem_kernel_paged = pi.KernelPaged as u64 * page;
                    d.mem_kernel_nonpaged = pi.KernelNonpaged as u64 * page;
                    d.mem_cache = pi.SystemCache as u64 * page;
                }
            }
        }
        if details {
            self.update_details();
        }
    }
}

/// Append to a bounded history.
pub fn push<T>(q: &mut VecDeque<T>, v: T) {
    if q.len() >= HISTORY {
        q.pop_front();
    }
    q.push_back(v);
}

/// Two names of one drive: letters and digits alike, one may hold the other ("Samsung SSD
/// 870 EVO 1TB" and "SAMSUNG SSD 870 EVO").
fn same_drive_name(a: &str, b: &str) -> bool {
    let norm = |s: &str| s.chars().filter(|c| c.is_ascii_alphanumeric()).collect::<String>().to_ascii_lowercase();
    let (a, b) = (norm(a), norm(b));
    // (a short name, "SSD", "USB", is part of almost any other)
    a == b && !a.is_empty() || a.len().min(b.len()) >= 4 && (a.contains(&b) || b.contains(&a))
}


/// How much two names look like one drive: 2 the same, 1 one within the other, 0 not at all.
fn alike(a: &str, b: &str) -> u8 {
    let norm = |s: &str| s.chars().filter(|c| c.is_ascii_alphanumeric()).collect::<String>().to_ascii_lowercase();
    if norm(a) == norm(b) { 2 } else { same_drive_name(a, b) as u8 }
}

/// The card shown is switched off or unplugged: known (`seen`), others are there, it is not. Not
/// when a new adapter came in its place: a driver update gives the card a new LUID, and the
/// restarted helper reads it before `refind_gpu` has taken it.
fn card_gone(listed: bool, seen: bool, new_adapter: bool, replaced: &mut bool) -> bool {
    *replaced = !listed && (*replaced || new_adapter);
    seen && !listed && !*replaced
}

/// Add the adapters not seen before to `seen`; true when one came after the first listing
/// (a driver update), not for those of the first listing itself (a PC with two adapters).
fn note_adapters(seen: &mut Vec<(u32, i32)>, now: impl Iterator<Item = (u32, i32)>) -> bool {
    let first = seen.is_empty();
    let mut new = false;
    for l in now {
        if !seen.contains(&l) {
            seen.push(l);
            new = true;
        }
    }
    new && !first
}

/// A stale config may switch off every adapter or drive there is: then all of them count.
fn all_if_none<T>(items: &mut [T], enabled: fn(&mut T) -> &mut bool) {
    if !items.iter_mut().any(|i| *enabled(i)) {
        for i in items {
            *enabled(i) = true;
        }
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn the_gpu_shown_changes_only_for_its_own_card_or_a_bigger_one() {
        use super::gpu_switch;
        const G8: u64 = 8 << 30;
        // still there: a new adapter with a bigger card takes over, a smaller one or no recheck not
        assert_eq!(gpu_switch(true, true, true, G8, 2 * G8, 3), (true, 0));
        assert_eq!(gpu_switch(true, true, true, G8, G8 / 8, 3), (false, 3));
        assert_eq!(gpu_switch(true, false, true, G8, 2 * G8, 3), (false, 3));
        // lost after a driver update: the same card under its new LUID is taken at once
        assert_eq!(gpu_switch(false, false, true, G8, G8, 0), (true, 0));
        // lost with only a smaller stand-in: ignored nine times, taken the tenth
        let mut misses = 0;
        for _ in 0..9 {
            let take;
            (take, misses) = gpu_switch(false, false, true, G8, 0, misses);
            assert!(!take);
        }
        assert_eq!(gpu_switch(false, false, true, G8, 0, misses), (true, 0));
        // nothing named at all: nothing taken, nothing counted
        assert_eq!(gpu_switch(false, false, false, G8, 0, 4), (false, 4));
        // none at the start: the first one is taken at once
        assert_eq!(gpu_switch(false, false, true, 0, G8, 0), (true, 0));
    }

    #[test]
    fn a_card_under_a_new_luid_is_not_gone() {
        use super::card_gone;
        let mut r = false;
        assert!(!card_gone(true, true, false, &mut r));
        // eco mode: gone, and back with its old LUID
        assert!(card_gone(false, true, false, &mut r));
        assert!(!card_gone(true, true, false, &mut r));
        // a driver update: the new adapter keeps counting until the card is found again
        assert!(!card_gone(false, true, true, &mut r));
        assert!(!card_gone(false, true, false, &mut r));
        assert!(!card_gone(true, true, false, &mut r));
        assert!(card_gone(false, true, false, &mut r));
        // never seen in the list (a driver without LUIDs)
        assert!(!card_gone(false, false, false, &mut r));
    }

    #[test]
    fn a_card_that_is_gone_has_no_helper_values() {
        use crate::sensorhost::{HelperInfo, Reading};
        let r = |hw_type: &str, hw: &str, v: f32| Reading { hw_type: hw_type.into(), hw: hw.into(), kind: "Temperature".into(), name: "GPU Core".into(), value: v, id: String::new() };
        let rs = vec![r("GpuNvidia", "NVIDIA GeForce RTX 4070", 84.0), r("GpuAmd", "AMD Radeon(TM) Graphics", 45.0)];
        let mut m = MetricsData { gpu_name: "NVIDIA GeForce RTX 4070".into(), ..Default::default() };
        let run = HelperInfo { running: true, ..Default::default() };
        m.apply_helper(rs.clone(), run);
        assert_eq!(m.gpu_temp, Some(84.0));
        (m.gpu_temp, m.gpu_gone) = (None, true);
        m.apply_helper(rs, run);
        assert_eq!(m.gpu_temp, None);
        assert!(m.ext_sensors.iter().all(|r| r.hw_type != "GpuNvidia") && m.ext_sensors.len() == 1);
    }

    use super::*;

    #[test]
    fn drive_names_match_loosely_but_not_by_a_short_word() {
        assert!(same_drive_name("SAMSUNG SSD 870 EVO", "Samsung SSD 870 EVO 1TB"));
        assert!(same_drive_name("SSD", "ssd"));
        assert!(!same_drive_name("SSD", "Samsung SSD 870 EVO"));
        assert!(!same_drive_name("", ""));
    }

    #[test]
    fn smart_follows_the_drive_not_only_its_number() {
        let disk = |model: &str| disks::PhysicalDisk { index: 2, model: model.into(), key: model.into(), bus: "USB", size: 0, read_bps: 0.0, write_bps: 0.0, enabled: true, temp_c: None, temp_misses: 0, ssd: None, letters: Vec::new() };
        let m = MetricsData { smart: vec![crate::sensorhost::SmartDrive { index: 2, model: "SanDisk Extreme ".into(), hours: 7, ..Default::default() }], ..Default::default() };
        assert_eq!(m.smart_of(&disk("SanDisk Extreme")).map(|s| s.hours), Some(7));
        // a USB enclosure: Windows names the bridge, the helper the drive in it
        assert!(m.smart_of(&disk("ASMT 2115")).is_some());
        // the helper's name belongs to another drive present: not this one's
        let mut m2 = MetricsData { smart: m.smart.clone(), ..Default::default() };
        m2.disks = vec![disk("SanDisk Extreme"), disks::PhysicalDisk { index: 5, ..disk("SanDisk Extreme") }];
        m2.disks[0].index = 5;
        assert!(m2.smart_of(&disk("Kingston DataTraveler")).is_none());
        // no name from the helper: by the number
        let m = MetricsData { smart: vec![crate::sensorhost::SmartDrive { index: 2, ..Default::default() }], ..Default::default() };
        assert!(m.smart_of(&disk("Kingston DataTraveler")).is_some());
    }

    #[test]
    fn hybrid_cores_count_cores_not_threads() {
        // 8 P-cores with two threads each, then 4 E-cores
        let mut m = MetricsData::default();
        m.cpu_classes = [vec![1u8; 16], vec![0u8; 4]].concat();
        m.cpu_smt = (0..16).map(|i| i % 2 == 1).chain([false; 4]).collect();
        m.cpu_cores = [vec![0.5f32; 16], vec![0.25f32; 4]].concat();
        let (p, e, pl, el) = m.cpu_pe();
        assert_eq!((p, e), (8, 4));
        assert!((pl - 0.5).abs() < 1e-6 && (el - 0.25).abs() < 1e-6);
    }

    #[test]
    fn the_e_core_clock_counts_the_same_cores_as_the_e_core_row() {
        // P-cores, E-cores and low-power E-cores: the row counts both E kinds
        let m = MetricsData { cpu_classes: vec![2, 2, 1, 1, 0, 0], cpu_freq: vec![5000, 5000, 3000, 3000, 1000, 1000], ..Default::default() };
        assert_eq!(m.cpu_clock(Some(2)), Some(5000));
        assert_eq!(m.cpu_clock_e(), Some(2000));
        assert_eq!(m.cpu_clock(None), Some(3000));
    }

    #[test]
    fn all_drives_count_when_the_config_switches_off_every_one() {
        let key = disk(None).key;
        let all_off = disks::with_disabled(vec![disk(None)], std::slice::from_ref(&key));
        assert!(all_off[0].enabled);
        let mut two = vec![disk(None), disk(None)];
        two[1].key = "other".into();
        let one_off = disks::with_disabled(two, &[key]);
        assert_eq!(one_off.iter().map(|d| d.enabled).collect::<Vec<_>>(), [false, true]);
    }

    fn disk(temp_c: Option<f32>) -> disks::PhysicalDisk {
        disks::PhysicalDisk {
            index: 0,
            model: "Test SSD".into(),
            key: "Test SSD".into(),
            bus: "NVMe",
            size: 0,
            read_bps: 0.0,
            write_bps: 0.0,
            enabled: true,
            temp_c,
            temp_misses: 0,
            ssd: Some(true),
            letters: Vec::new(),
        }
    }

    #[test]
    fn two_cpu_sockets_show_the_warmer_one() {
        let cpu = |hw: &str, v: f32| crate::sensorhost::Reading { hw_type: "Cpu".into(), hw: hw.into(), kind: "Temperature".into(), name: "CPU Package".into(), value: v, id: String::new() };
        let mut m = MetricsData::default();
        m.apply_helper(vec![cpu("Xeon #0", 60.0), cpu("Xeon #1", 95.0)], crate::sensorhost::HelperInfo { running: true, ..Default::default() });
        assert_eq!(m.cpu_temp, Some(95.0));
    }

    fn storage(hw: &str, id: &str, value: f32) -> crate::sensorhost::Reading {
        crate::sensorhost::Reading { hw_type: "Storage".into(), hw: hw.into(), kind: "Temperature".into(), name: "Temperature".into(), value, id: id.into() }
    }

    #[test]
    fn only_a_later_adapter_counts_as_changed() {
        let mut seen = Vec::new();
        // two adapters at the first listing: no change
        assert!(!super::note_adapters(&mut seen, [(1, 0), (2, 0)].into_iter()));
        assert!(!super::note_adapters(&mut seen, [(2, 0)].into_iter()));
        // a new one after a driver update
        assert!(super::note_adapters(&mut seen, [(1, 0), (3, 0)].into_iter()));
    }

    #[test]
    fn disk_temperature_falls_back_to_the_helper() {
        let mut m = MetricsData::default();
        let mut a = disk(None);
        a.index = 1;
        a.model = "Samsung SSD 870 EVO 1TB".into();
        let mut b = a.clone();
        b.index = 2;
        let mut c = disk(None);
        c.index = 3;
        c.model = "WD Elements".into();
        let mut own = disk(Some(37.0));
        own.index = 0;
        m.disks = vec![own.clone(), a.clone(), b.clone(), c.clone()];
        m.ext_sensors = vec![
            storage("Samsung SSD 870 EVO 1TB", "/ssd/2/temperature/0", 33.0),
            storage("Samsung SSD 870 EVO 1TB", "/ssd/1/temperature/0", 31.0),
            storage("WDC WD20SPZX", "/hdd/3/temperature/0", 29.0),
            storage("Test SSD", "/nvme/0/temperature/0", 99.0),
        ];
        // Windows' own reading wins
        assert_eq!(m.disk_temp(&own), Some(37.0));
        // two drives of one name: by drive number
        assert_eq!(m.disk_temp(&a), Some(31.0));
        assert_eq!(m.disk_temp(&b), Some(33.0));
        // a USB enclosure names the drive differently: the number still matches
        assert_eq!(m.disk_temp(&c), Some(29.0));
        m.ext_sensors.clear();
        assert_eq!(m.disk_temp(&a), None);
        // an NVMe drive: Windows says "NVMe MSI M450 1TB", the helper "MSI M450 1TB"; with the
        // reading itself at 0 its warning limit is no temperature
        let mut n = disk(None);
        n.index = 4;
        n.model = "NVMe MSI M450 1TB".into();
        m.disks.push(n.clone());
        let limit = crate::sensorhost::Reading { name: "Warning Temperature".into(), ..storage("MSI M450 1TB", "/nvme/4/temperature/9", 84.0) };
        m.ext_sensors = vec![storage("MSI M450 1TB", "/nvme/4/temperature/0", 0.0), limit];
        assert_eq!(m.disk_temp(&n), None);
        m.ext_sensors.push(storage("MSI M450 1TB", "/nvme/4/temperature/1", 41.0));
        assert_eq!(m.disk_temp(&n), Some(41.0));
    }

    #[test]
    fn the_history_alone_takes_only_ssd_temperatures() {
        let mut m = Metrics::new(5, &[], &[]);
        let d = |index: u32, ssd: Option<bool>| disks::PhysicalDisk { index, ssd, ..disk(None) };
        m.data.disks = vec![d(0, Some(true)), d(1, Some(false)), d(2, None)];
        m.disks_shown = false;
        let got = vec![(0, Some(50.0), Some(true)), (1, Some(40.0), Some(false)), (2, Some(45.0), Some(true))];
        m.set_disk_temps(got.clone());
        assert!(m.data.disks.iter().all(|d| d.temp_c.is_none()));
        m.temp_history = true;
        m.set_disk_temps(got);
        let temps: Vec<Option<f32>> = m.data.disks.iter().map(|d| d.temp_c).collect();
        assert_eq!(temps, [Some(50.0), None, Some(45.0)]);
        assert_eq!(m.data.disks[2].ssd, Some(true));
    }

    #[test]
    fn two_drives_of_one_model_are_told_apart() {
        use crate::sensorhost::SmartDrive;
        let mut m = MetricsData { disks: vec![disk(None), disk(None)], ..Default::default() };
        for (i, d) in m.disks.iter_mut().enumerate() {
            (d.index, d.model, d.key) = (i as u32, "ST4000".into(), format!("ST4000 #{}", i + 1));
        }
        m.smart = (0..2).map(|index| SmartDrive { index, model: "ST4000".into(), status: 2, ..Default::default() }).collect();
        m.note_health();
        assert_eq!((m.drive_health[0].model.as_str(), m.drive_health[1].model.as_str()), ("ST4000 #1", "ST4000 #2"));
        // swapped for another one, the values are still the old one's; then its own come
        (m.disks[1].model, m.disks[1].key) = ("ST4000 Pro".into(), "ST4000 Pro".into());
        m.note_health();
        assert_eq!(m.drive_health[1].model, "ST4000 #2");
        m.smart[1].model = "ST4000 Pro".into();
        m.note_health();
        assert_eq!(m.drive_health[1].model, "ST4000 Pro");
        // swapped again, now the helper is the first to know
        m.smart[1].model = "WD Blue".into();
        m.note_health();
        assert_eq!(m.drive_health[1].model, "WD Blue");
        (m.disks[1].model, m.disks[1].key) = ("WD Blue 1TB".into(), "WD Blue 1TB".into());
        m.note_health();
        assert_eq!(m.drive_health[1].model, "WD Blue 1TB");
        // two USB cases of one kind, the helper names the drives inside
        for (i, d) in m.disks.iter_mut().enumerate() {
            (d.model, d.key) = ("ASMT 2115".into(), format!("ASMT 2115 #{i}"));
        }
        m.smart.clear();
        m.note_health();
        m.smart = (0..2).map(|index| SmartDrive { index, model: "ST4000DM004".into(), status: 2, ..Default::default() }).collect();
        m.note_health();
        assert_eq!((m.drive_health[0].model.as_str(), m.drive_health[1].model.as_str()), ("ASMT 2115 #0", "ASMT 2115 #1"));
    }

    #[test]
    fn the_drive_alert_tells_errors_from_wear() {
        use crate::alerts::{BAD, CAUTION};
        use crate::sensorhost::SmartDrive;
        let d = |index: u32, status: u8, life: Option<u8>| SmartDrive { index, model: format!("D{index}"), status, life, ..Default::default() };
        let mut m = MetricsData { smart: vec![d(0, 1, Some(98)), d(1, 1, None), d(2, 2, None), d(3, 3, Some(80)), d(4, 2, Some(25)), d(5, 3, Some(4)), d(6, 4, None), d(7, 0, None)], ..Default::default() };
        m.note_health();
        // no answer and nothing known give no value
        let values: Vec<(u32, f32)> = m.drive_health.iter().map(|h| (h.index, h.value)).collect();
        assert_eq!(values, [(0, 98.0), (1, 100.0), (2, CAUTION), (3, BAD), (4, 25.0), (5, 4.0)]);
        // read rarely: what is known stays until the next reading
        m.smart.clear();
        m.note_health();
        assert_eq!(m.drive_health.len(), 6);
    }
}

/// Drives (index, SSD if known) whose temperature is to be read.
pub type TempRequest = Vec<(u32, Option<bool>)>;

/// (index, temperature, SSD) of the drives asked for; a hard disk asleep is not woken and
/// counts as a missed reading, so its last one ages out instead of standing for hours.
pub fn probe_disk_temps(req: &[(u32, Option<bool>)]) -> Vec<(u32, Option<f32>, Option<bool>)> {
    req.iter()
        .map(|&(index, ssd)| {
            let (t, ssd) = sensors::disk(index, ssd).unwrap_or((None, None));
            (index, t, ssd)
        })
        .collect()
}
