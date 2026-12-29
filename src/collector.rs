//! Background collection on its own thread, so the UI thread (a child window of Explorer's taskbar)
//! never waits for the collectors: a stalled UI thread could stall the taskbar. Each sample is
//! published as a `MetricsData` snapshot and announced with `WM_APP_DATA`.

use crate::metrics::{Metrics, MetricsData};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{self, Receiver, RecvTimeoutError, Sender};
use std::sync::{Arc, Mutex};
use std::thread::JoinHandle;
use std::time::{Duration, Instant};
use windows::Win32::Foundation::{HWND, LPARAM, WPARAM};
use windows::Win32::UI::WindowsAndMessaging::{PostMessageW, WM_APP};

/// Posted to the hidden window when a new snapshot is waiting in `Collector::take`.
pub const WM_APP_DATA: u32 = WM_APP + 3;

/// What the collector is set up with; also what a config reload sends.
#[derive(Clone, Debug, PartialEq)]
pub struct Settings {
    pub interval_ms: u32,
    pub top_n: usize,
    pub net_disabled: Vec<String>,
    pub disks_disabled: Vec<String>,
    pub group_pe: bool,
    pub cpu_utility: bool,
    /// run the LibreHardwareMonitor helper
    pub lhm: bool,
    /// an enabled alert rule watches the microphone or the camera
    pub capture: bool,
    /// the memory-growth alert rule is on
    pub growth: bool,
    /// the drive-temperature alert rule is on (the helper reads the drives now and then)
    pub disk_alert: bool,
    /// what the alert rules need from the sensor helper
    pub watch: crate::sensorhost::Watch,
    /// the temperatures are recorded for the history window
    pub temp_history: bool,
}

impl Settings {
    pub fn from_config(cfg: &crate::config::Config) -> Self {
        use crate::alerts::Metric;
        let on = |metric: Metric| cfg.alerts.iter().any(|r| r.enabled && r.metric == metric);
        Self {
            interval_ms: cfg.update_ms,
            top_n: cfg.top_processes as usize,
            net_disabled: cfg.net_disabled.clone(),
            disks_disabled: cfg.disks_disabled.clone(),
            group_pe: cfg.group_pe_cores,
            cpu_utility: cfg.cpu_utility,
            lhm: cfg.lhm_sensors,
            capture: cfg.alerts.iter().any(|r| r.enabled && r.metric.is_capture()),
            growth: on(Metric::MemGrowth),
            disk_alert: on(Metric::DiskTemp),
            watch: crate::sensorhost::Watch { disk_temp: on(Metric::DiskTemp), drive_health: on(Metric::DriveHealth), fans: on(Metric::FanStopped) },
            temp_history: cfg.temp_history,
        }
    }
}

pub enum Cmd {
    /// new interval / lists: applied in place, the collectors are kept
    Configure(Settings),
    /// a popup is open: collect the per-process lists, per-disk rates, drives...
    Details(bool),
    /// a popup just opened: fresh per-process baseline and a sample right away
    BeginDetails,
    /// which popup is open (None: none) and whether the drives window is, for what the sensor
    /// helper and the details read
    Popup(Option<crate::widgets::Kind>, bool),
    /// an alert rule is counting: sample the per-process lists so the card can name the program
    WatchProcesses(bool),
    /// the network interfaces changed (cable, Wi-Fi, adapter): re-read them now
    RefreshNet,
    /// "Zurücksetzen": the averages, lows and peaks start again from now
    ResetStats,
    /// system suspend: stop sampling until `Resume`
    Suspend,
    /// back from suspend (or the display came on): re-baseline the counters, then go on
    Resume,
}

pub struct Collector {
    tx: Sender<Cmd>,
    latest: Arc<Mutex<Option<MetricsData>>>,
    /// a WM_APP_DATA is in the hidden window's queue and not yet handled
    posted: Arc<AtomicBool>,
    thread: Option<JoinHandle<()>>,
}

impl Collector {
    /// Start the thread and wait for its first sample (the strip is not up yet, so waiting here
    /// blocks nothing). `None` when the thread could not start or produced nothing in time.
    pub fn start(hidden: HWND, settings: Settings) -> (Collector, Option<MetricsData>) {
        let (tx, rx) = mpsc::channel::<Cmd>();
        let latest: Arc<Mutex<Option<MetricsData>>> = Arc::new(Mutex::new(None));
        let posted = Arc::new(AtomicBool::new(false));
        let (first_tx, first_rx) = mpsc::channel::<MetricsData>();
        let hwnd = hidden.0 as isize;
        let (l, p) = (latest.clone(), posted.clone());
        let thread = std::thread::Builder::new()
            .name("collector".into())
            .spawn(move || run(rx, l, p, hwnd, settings, first_tx))
            .map_err(|e| crate::log!("collector thread failed to start: {e}"))
            .ok();
        let first = first_rx.recv_timeout(Duration::from_secs(20)).ok();
        if first.is_none() {
            crate::log!("collector: no first sample");
        }
        (Collector { tx, latest, posted, thread }, first)
    }

    pub fn send(&self, cmd: Cmd) {
        let _ = self.tx.send(cmd);
    }

    /// The newest snapshot, if one arrived since the last call.
    pub fn take(&self) -> Option<MetricsData> {
        self.posted.store(false, Ordering::Release);
        self.latest.lock().ok().and_then(|mut l| l.take())
    }

    /// Stop the thread (it finishes the sample in progress first).
    pub fn stop(self) {
        let Collector { tx, thread, .. } = self;
        // closing the channel ends the loop
        drop(tx);
        if let Some(t) = thread {
            // a sample stuck in a hanging drive must not keep the app from closing
            let deadline = Instant::now() + Duration::from_secs(3);
            while !t.is_finished() && Instant::now() < deadline {
                std::thread::sleep(Duration::from_millis(20));
            }
            if t.is_finished() {
                let _ = t.join();
            } else {
                crate::log!("collector still busy at exit, not waiting for it");
            }
        }
    }
}

fn new_metrics(s: &Settings) -> Metrics {
    let mut m = Metrics::new(s.top_n, &s.net_disabled, &s.disks_disabled);
    m.set_group_pe(s.group_pe);
    m.cpu_utility = s.cpu_utility;
    m.disk_alert = s.disk_alert;
    m.temp_history = s.temp_history;
    m
}

/// More than 64 logical processors: the per-core figures (and the core layout read for group 0)
/// come from the processor group this thread runs in; keep it in group 0, or Windows starts the
/// process in another group or moves the thread between samples (counters of different CPUs).
fn pin_to_group_zero() {
    use windows::Win32::System::SystemInformation::GROUP_AFFINITY;
    use windows::Win32::System::Threading::{GetActiveProcessorCount, GetActiveProcessorGroupCount, GetCurrentThread, SetThreadGroupAffinity};
    unsafe {
        if GetActiveProcessorGroupCount() > 1 {
            let n = GetActiveProcessorCount(0);
            let mask = if n >= usize::BITS { usize::MAX } else { (1usize << n) - 1 };
            let ok = SetThreadGroupAffinity(GetCurrentThread(), &GROUP_AFFINITY { Mask: mask, Group: 0, Reserved: [0; 3] }, None).as_bool();
            crate::log!("processor groups: sampling thread kept in group 0 ({n} processors){}", if ok { "" } else { ": failed" });
        }
    }
}

fn run(rx: Receiver<Cmd>, latest: Arc<Mutex<Option<MetricsData>>>, posted: Arc<AtomicBool>, hwnd: isize, mut settings: Settings, first_tx: Sender<MetricsData>) {
    pin_to_group_zero();
    let started = Instant::now();
    let mut metrics = new_metrics(&settings);
    metrics.update(false);
    crate::log!("collector: ready in {} ms", started.elapsed().as_millis());
    let _ = first_tx.send(metrics.data.clone());

    let publish = |m: &Metrics| {
        if let Ok(mut l) = latest.lock() {
            *l = Some(m.data.clone());
        }
        // one message in the queue at a time: a busy UI thread gets the newest sample, not a backlog
        if !posted.swap(true, Ordering::AcqRel) {
            unsafe {
                if PostMessageW(HWND(hwnd as *mut _), WM_APP_DATA, WPARAM(0), LPARAM(0)).is_err() {
                    posted.store(false, Ordering::Release);
                }
            }
        }
    };

    let mut details = false;
    let mut suspended = false;
    // the optional sensor helper lives with the collectors (started again if it stops)
    let mut helper = crate::sensorhost::Supervisor::default();
    // microphone / camera: every few seconds, and only while a rule watches them
    let mut capture_buf = Vec::new();
    let mut capture_at = Instant::now();
    let mut mic = crate::metrics::capture::MicWatch::default();
    let started = Instant::now();
    // the jobs that can wait on a disk (drives, traffic.csv) run beside the samples
    let chores = spawn_chores();
    // memory growth: a process sample every 10 minutes while the rule is on
    let mut growth = crate::metrics::growth::Growth::default();
    let mut growth_at = Instant::now();
    let mut popup: Option<crate::widgets::Kind> = None;
    let mut drives_open = false;
    // the volumes and drives: only for the disk popup and the drives window
    let drives_shown = |popup: Option<crate::widgets::Kind>, drives_open: bool| drives_open || popup == Some(crate::widgets::Kind::Disk);
    // the windows with a process list
    let shows_processes = |popup: Option<crate::widgets::Kind>| {
        use crate::widgets::Kind;
        matches!(popup, Some(Kind::Cpu | Kind::Gpu | Kind::Mem | Kind::Disk | Kind::Net))
    };
    // (an interval of its own: never under 2 s, the library reads slowly)
    let sync_helper = |helper: &mut crate::sensorhost::Supervisor, s: &Settings, popup, drives_open| {
        helper.sync(s.lhm, s.interval_ms.max(2000), &crate::sensorhost::needs(popup, drives_open, s.watch));
    };
    // what the open window lists; the network trace runs only while the network window shows its list
    let windows = |metrics: &mut crate::metrics::Metrics, on: bool, popup: Option<crate::widgets::Kind>| {
        use crate::widgets::Kind;
        let net = on && popup == Some(Kind::Net);
        crate::metrics::netproc::set_active(net);
        metrics.net_window = net;
        metrics.battery_window = on && popup == Some(Kind::Battery);
        metrics.gpu_window = on && popup == Some(Kind::Gpu);
        metrics.proc_window = on && shows_processes(popup);
    };
    sync_helper(&mut helper, &settings, popup, drives_open);
    let interval = |s: &Settings| Duration::from_millis(s.interval_ms.clamp(250, 60_000) as u64);
    let mut next = Instant::now() + interval(&settings);
    let mut slow_logged = 0u32;
    loop {
        let wait = next.saturating_duration_since(Instant::now());
        match rx.recv_timeout(wait) {
            Ok(Cmd::Configure(s)) => {
                {
                    if s.group_pe != settings.group_pe {
                        metrics.set_group_pe(s.group_pe);
                    }
                    if s.top_n != settings.top_n {
                        metrics.set_top_n(s.top_n);
                    }
                    if s.net_disabled != settings.net_disabled {
                        metrics.set_net_disabled(&s.net_disabled);
                    }
                    if s.disks_disabled != settings.disks_disabled {
                        metrics.set_disks_disabled(&s.disks_disabled);
                    }
                    metrics.cpu_utility = s.cpu_utility;
                    metrics.disk_alert = s.disk_alert;
                    metrics.temp_history = s.temp_history;
                    if s != settings {
                        publish(&metrics);
                    }
                }
                if s.interval_ms != settings.interval_ms {
                    next = Instant::now() + interval(&s);
                }
                sync_helper(&mut helper, &s, popup, drives_open);
                settings = s;
            }
            Ok(Cmd::Details(on)) => details = on,
            Ok(Cmd::Popup(k, drives)) => {
                if drives_shown(k, drives) && !drives_shown(popup, drives_open) {
                    RESCAN.store(true, std::sync::atomic::Ordering::Relaxed);
                    DRIVES_WANTED.store(true, std::sync::atomic::Ordering::Relaxed);
                }
                popup = k;
                drives_open = drives;
                windows(&mut metrics, details, popup);
                if popup.is_some() || drives_open {
                    // the lists need a second sample: soon, not a whole interval later
                    next = next.min(Instant::now() + Duration::from_millis(500));
                }
                sync_helper(&mut helper, &settings, popup, drives_open);
            }
            Ok(Cmd::WatchProcesses(on)) => metrics.watch_processes(on, details),
            Ok(Cmd::BeginDetails) => {
                details = true;
                // (which window it is came just before)
                windows(&mut metrics, true, popup);
                next = next.min(Instant::now() + Duration::from_millis(500));
                metrics.begin_details();
                publish(&metrics);
            }
            Ok(Cmd::RefreshNet) => {
                metrics.refresh_net();
                crate::log!("net: interfaces changed, {} listed", metrics.data.net_ifaces.len());
                publish(&metrics);
            }
            Ok(Cmd::ResetStats) => {
                metrics.sensor_stats.reset();
                // the battery window's discharge figures count from the same moment
                metrics.battery_track.drain = Default::default();
                publish(&metrics);
            }
            Ok(Cmd::Suspend) => {
                suspended = true;
                crate::log!("collector: suspended");
            }
            Ok(Cmd::Resume) => {
                // also without a Suspend first (lost when a menu or message box was open at sleep);
                // the deltas over the sleep are meaningless: a fresh baseline, not published
                suspended = false;
                metrics.update(false);
                // growth over the sleep is no growth: measured afresh
                growth.clear();
                growth_at = Instant::now();
                // the clock ran through the sleep: a voice app would count the night as use
                mic.clear();
                helper.resumed();
                metrics.data.mem_growth.clear();
                next = Instant::now() + interval(&settings);
                crate::log!("collector: resumed");
            }
            Err(RecvTimeoutError::Timeout) => {
                if !suspended {
                    let t0 = Instant::now();
                    while let Ok(c) = chores.try_recv() {
                        match c {
                            Chore::Disks(found) => {
                                let ids = |m: &crate::metrics::Metrics| {
                                    // number and model: another stick on the same number is a change
                                    let mut v: Vec<_> = m.data.disks.iter().map(|d| (d.index, d.model.clone())).collect();
                                    v.sort_unstable();
                                    v
                                };
                                let before = ids(&metrics);
                                metrics.set_disks(found);
                                // the library in the helper notices drives itself, but a USB disk
                                // plugged in later got no SMART values that way (3.0.16): a new
                                // helper (a planned restart, no crash)
                                if !before.is_empty() && before != ids(&metrics) {
                                    crate::log!("drives changed: restarting the sensor helper");
                                    helper.restart();
                                }
                            }
                            Chore::FixedDrives(list) => {
                                metrics.data.low_drive = list.iter().min_by_key(|d| d.free).cloned();
                                metrics.data.fixed_drives = list;
                            }
                            Chore::Drives(list, letters) => metrics.set_drives(list, &letters),
                            Chore::Temps(t) => metrics.set_disk_temps(t),
                        }
                    }
                    DRIVES_WANTED.store(details && drives_shown(popup, drives_open), std::sync::atomic::Ordering::Relaxed);
                    windows(&mut metrics, details, popup);
                    metrics.update(details);
                    if std::mem::take(&mut metrics.gpu_changed) {
                        // a graphics driver updated or restarted: the library keeps the old
                        // values of a GPU it can no longer read
                        crate::log!("graphics adapters changed: restarting the sensor helper");
                        helper.restart();
                    }
                    if let Some(req) = metrics.take_temp_request() {
                        // the last request still waits (the chores thread hangs on a drive): every
                        // drive's reading counts as missed, so none stands frozen (after 3, 30 s)
                        if let Some(old) = TEMPS.lock().unwrap_or_else(|e| e.into_inner()).replace(req) {
                            metrics.set_disk_temps(old.iter().map(|&(i, _)| (i, None, None)).collect());
                        }
                    }
                    sync_helper(&mut helper, &settings, popup, drives_open);
                    match helper.host() {
                        Some(h) => {
                            let (r, info) = h.readings();
                            let smart = h.smart();
                            if smart.is_empty() && debug_smart() {
                                let d = &metrics.data;
                                metrics.data.smart = d.disks.iter().map(|x| crate::sensorhost::sample_smart(x.index, x.bus == "NVMe")).collect();
                            } else {
                                // empty once it is old: no stale temperature or caution
                                metrics.data.smart = smart;
                            }
                            let first = metrics.data.ext_sensors.is_empty() && !r.is_empty();
                            metrics.data.apply_helper(r, info);
                            if first {
                                let temps = metrics.data.ext_sensors.iter().filter(|x| x.kind == "Temperature").count();
                                let fans = metrics.data.ext_sensors.iter().filter(|x| x.kind == "Fan").count();
                                crate::log!(
                                    "sensor helper: {} readings ({temps} temperatures, {fans} fans), elevated={}, pawnio={}, cpu_temp={:?}",
                                    metrics.data.ext_sensors.len(),
                                    info.elevated,
                                    info.pawnio,
                                    metrics.data.cpu_temp
                                );
                            }
                        }
                        None => {
                            metrics.data.apply_helper(Vec::new(), Default::default());
                            metrics.data.smart.clear();
                        }
                    }
                    if settings.watch.drive_health {
                        metrics.data.note_health();
                    } else {
                        metrics.data.drive_health.clear();
                    }
                    if settings.temp_history {
                        crate::temphist::record(&metrics.data);
                    }
                    metrics.data.helper_enabled = settings.lhm;
                    metrics.data.helper_restarting = helper.restarting();
                    metrics.data.helper_failing = helper.failing();
                    if settings.capture {
                        if Instant::now() >= capture_at {
                            capture_at = Instant::now() + Duration::from_secs(5);
                            let procs = crate::metrics::processes::entries(&mut capture_buf);
                            metrics.data.mic_use = mic.read(started.elapsed().as_secs(), &procs);
                            metrics.data.camera_supported = metrics.data.camera_supported || crate::metrics::capture::supported();
                            metrics.data.camera_use = if metrics.data.camera_supported {
                                crate::metrics::capture::read(crate::metrics::capture::Device::Camera, &procs)
                            } else {
                                Vec::new()
                            };
                        }
                    } else {
                        mic.clear();
                        metrics.data.mic_use.clear();
                        metrics.data.camera_use.clear();
                    }
                    if settings.growth {
                        if Instant::now() >= growth_at {
                            growth_at = Instant::now() + Duration::from_secs(crate::metrics::growth::STEP_SECS);
                            let procs = crate::metrics::processes::entries(&mut capture_buf);
                            growth.observe(&procs, started.elapsed().as_secs());
                            metrics.data.mem_growth = growth.growers();
                        }
                    } else if !metrics.data.mem_growth.is_empty() || growth_at > Instant::now() {
                        growth.clear();
                        metrics.data.mem_growth.clear();
                        growth_at = Instant::now();
                    }
                    publish(&metrics);
                    let took = t0.elapsed();
                    if took > Duration::from_millis(250) && slow_logged < 20 {
                        slow_logged += 1;
                        crate::log!("collector: slow sample, {} ms (details={details})", took.as_millis());
                    }
                }
                next += interval(&settings);
                let now = Instant::now();
                if next <= now {
                    // fell behind (the machine was busy or asleep): no burst of catch-up samples
                    next = now + interval(&settings);
                }
            }
            Err(RecvTimeoutError::Disconnected) => {
                if !suspended {
                    metrics.final_traffic();
                }
                break;
            }
        }
    }
    crate::log!("collector: stopped");
}

/// Results of the jobs done beside the samples: on a busy or sleeping disk they can take seconds,
/// and the taskbar must not stand still meanwhile.
enum Chore {
    Disks(Vec<crate::metrics::disks::PhysicalDisk>),
    FixedDrives(Vec<crate::metrics::drives::Drive>),
    Drives(Vec<crate::metrics::drives::Drive>, Vec<(String, u32)>),
    Temps(Vec<(u32, Option<f32>, Option<bool>)>),
}

/// Drives whose temperature the chores thread reads next (asked for by the sampling).
static TEMPS: std::sync::Mutex<Option<crate::metrics::TempRequest>> = std::sync::Mutex::new(None);

/// Made-up SMART data for screenshots: only in a test folder with the debug dump on, like the
/// battery's (a variable left behind must not give real drives made-up temperatures).
fn debug_smart() -> bool {
    static ON: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *ON.get_or_init(|| crate::util::capture_setup() && std::env::var_os("GIMBO_STATS_DEBUG_SMART").is_some())
}

/// The drives panel or window is open: the chores thread lists the drives every second.
static DRIVES_WANTED: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
/// A window opened: the physical disks are looked for again at once (one plugged in since).
static RESCAN: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

/// The slow jobs: free space of the fixed drives and physical disks once a minute, the drive list every second while
/// a window shows it, drive temperatures on request. Traffic saving has its own thread, so a
/// hanging drive cannot keep the counts from being saved.
fn spawn_chores() -> std::sync::mpsc::Receiver<Chore> {
    use std::sync::atomic::Ordering::Relaxed;
    let _ = std::thread::Builder::new().name("traffic-save".into()).spawn(|| loop {
        crate::traffic::save_if_due();
        crate::temphist::save_if_due();
        crate::alertlog::save_if_due(false);
        std::thread::sleep(Duration::from_secs(15));
    });
    let (tx, rx) = std::sync::mpsc::channel();
    let _ = std::thread::Builder::new().name("chores".into()).spawn(move || {
        for n in 0u64.. {
            let mut out = Vec::new();
            if n % 60 == 0 {
                out.push(Chore::FixedDrives(crate::metrics::drives::fixed()));
            }
            // the disks were found at the start
            if RESCAN.swap(false, Relaxed) || (n > 0 && n % 60 == 0) {
                out.push(Chore::Disks(crate::metrics::disks::enumerate()));
            }
            // also once at the start: a window opened later never shows an empty list first
            if n == 0 || DRIVES_WANTED.load(Relaxed) {
                out.push(Chore::Drives(crate::metrics::drives::list(), crate::metrics::drives::letters_by_disk()));
            }
            let temps = TEMPS.lock().unwrap_or_else(|e| e.into_inner()).take();
            if let Some(req) = temps {
                out.push(Chore::Temps(crate::metrics::probe_disk_temps(&req)));
            }
            for c in out {
                if tx.send(c).is_err() {
                    return;
                }
            }
            std::thread::sleep(Duration::from_secs(1));
        }
    });
    rx
}
