//! User configuration: %APPDATA%\GimboStats\config.toml

use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::path::PathBuf;

/// Bumped when a stored value changes meaning; `load` migrates older files.
pub const CONFIG_VERSION: u32 = 1;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub struct Config {
    /// absent in old files: 0, so `sanitize` migrates them
    #[serde(default)]
    pub config_version: u32,
    /// Where the strip goes: "right" (left of the system tray), "left" (left edge of the taskbar)
    pub position: String,
    /// Extra pixels (DIP) to shift the strip away from the edge it is attached to.
    pub offset: i32,
    /// Widgets in display order.
    pub widgets: Vec<String>,
    /// Refresh interval in milliseconds.
    pub update_ms: u32,
    /// Draw a 3-letter vertical label next to chart widgets.
    pub labels: bool,
    /// Colour cpu bars by utilisation (green/yellow/red) instead of a single accent colour.
    /// Old files only (moved into `colors` on load), never written again.
    #[serde(skip_serializing)]
    pub utilization_colors: bool,
    /// Accent colour: palette name ("system", "blue", "green", ...) or hex like "#2E7CF6".
    pub accent: String,
    /// Per-module colour mode: module (cpu, gpu, mem, disk, net) -> "accent" | "utilization" | "mono" | palette name | hex.
    pub colors: BTreeMap<String, String>,
    /// Force theme: "auto" | "dark" | "light"
    pub theme: String,
    /// Popup background: "more" (thinner than the system material) | "system" | "less" | "solid"
    pub popup_opacity: String,
    /// Text size multiplier for widgets, 0.5 to 2.0 (the settings offer 0.8 to 2.0).
    pub font_scale: f32,
    /// Text size multiplier for the detail windows (popups), 0.8 to 2.0.
    pub popup_font_scale: f32,
    /// Text size multiplier for the traffic statistics window, 0.8 to 2.0.
    pub traffic_font_scale: f32,
    /// Text size multiplier for notifications, 0.8 to 2.0.
    pub toast_font_scale: f32,
    /// Extra multiplier for small print (subtitles, table heads, notes, averages, tooltips,
    /// labels in the strip), on top of the area's own size; 0.8 to 1.5.
    pub small_font_scale: f32,
    /// Extra multiplier for titles (window and popup headings, notification titles); 0.8 to 1.5.
    pub title_font_scale: f32,
    /// Taskbar strip: space between two widgets and the margins left and right of the strip
    /// (top and bottom on a vertical taskbar are fixed), in DIP.
    pub widget_gap: u32,
    pub edge_left: u32,
    pub edge_right: u32,
    /// Own text colours ("#RRGGBB"; empty = automatic): the values in the taskbar, and the
    /// secondary values in the windows (averages, min/max, temperatures, rates, watts).
    pub text_color: String,
    pub small_text_color: String,
    /// Own colour of averages, minimum and maximum (Ø, min., max.); empty = the normal text colour.
    pub stats_text_color: String,
    /// Colours of received and sent data (network widgets, detail window, statistics); empty = blue
    /// and red.
    pub rx_color: String,
    pub tx_color: String,
    /// Own colours picked last (newest first), offered again in the colour picker.
    pub recent_colors: Vec<String>,
    /// Own CPU and GPU names for the titles ("Ryzen 7", "RTX 4070"); empty = the name Windows
    /// reports.
    pub cpu_name: String,
    pub gpu_name: String,
    /// Font family for all text, e.g. "Bahnschrift"; empty = Segoe UI Variable (Segoe UI on
    /// Windows 10). A family that is not installed falls back to the default.
    pub font_family: String,
    /// CPU load the way Task Manager shows it (% Processor Utility: busy time scaled by the
    /// current clock); false = plain busy time (% Processor Time).
    pub cpu_utility: bool,
    /// Show P-cores first, then E-cores, instead of the hardware order Windows uses.
    pub group_pe_cores: bool,
    /// Draw a divider between P and E cores in the bar chart and the popup.
    pub split_pe_cores: bool,
    /// Width of line/network/disk chart widgets in DIP: 34 | 48 | 64 | 96
    pub chart_width: u32,
    /// Width of one core bar in the CPU bar chart: "small" | "medium" | "large"
    pub bar_width: String,
    /// Rows in the popup process lists: 5 | 8 | 10 | 15 | 20
    pub top_processes: u32,
    /// Vertical taskbar: chart widgets (by name, e.g. "cpu_line") drawn across the full width
    /// of the taskbar, which shows a longer history.
    pub stretched: Vec<String>,
    /// UI language: "auto" (Windows UI language) or a locale code ("de", "en").
    pub language: String,
    /// Network interfaces (by alias, e.g. "Wi-Fi") left out of the widget and the chart.
    pub net_disabled: Vec<String>,
    /// Physical disks (by model) left out of the widget and the chart.
    pub disks_disabled: Vec<String>,
    /// Physical disks (by key) not listed in the disk window.
    pub disks_hidden: Vec<String>,
    /// How many drives the disk window lists before the rest is folded away (1..=16).
    pub disk_rows: u32,
    /// Parts of the detail windows the user hid ("cpu/popup.history", "net/popup.traffic/table").
    pub hidden_items: Vec<String>,
    /// Parts of the detail windows the user moved, in their order (keys as in `hidden_items`):
    /// siblings listed here are shown in this order, the others keep their place.
    pub item_order: Vec<String>,
    /// Series drawn in the network popup chart (clicking Download / Upload toggles them).
    pub net_chart_rx: bool,
    pub net_chart_tx: bool,
    /// Show the external IP in the network popup, asked from Cloudflare (1.1.1.1) while it is open.
    pub external_ip: bool,
    /// Monthly data volume in GB for the traffic warning (80 % and 100 %); 0 = off.
    pub traffic_cap_gb: u32,
    /// Day of the month the data volume starts again (billing day), 1..28.
    pub traffic_cap_day: u32,
    /// Host the network popup pings for latency and jitter. Empty (the default) keeps the probe
    /// off: nothing is sent to the network unless asked to.
    pub ping_host: String,
    /// How the strip is hosted: "auto" (embedded in the taskbar), "embedded" (child of the
    /// taskbar) or "floating" (always-on-top window over the taskbar).
    pub mode: String,
    /// Threshold notifications ("[[alerts]]"); the presets are all off.
    pub alerts: Vec<crate::alerts::Rule>,
    /// Notifications through Windows (notification centre, Focus, sound) instead of the own card.
    pub windows_notifications: bool,
    /// A strip on the taskbar of every monitor too (when Windows shows the taskbar on all
    /// displays).
    pub all_taskbars: bool,
    /// Advanced sensors through the LibreHardwareMonitor helper process (on by default).
    pub lhm_sensors: bool,
    /// Motion: values glide between samples, panels slide in. Also off while Windows'
    /// animation effects are off.
    pub animations: bool,
    /// Run with administrator rights (the sensor helper then reads CPU temperature, power and
    /// mainboard values): a normal start asks Windows, autostart uses a Task Scheduler logon task.
    pub run_as_admin: bool,
    /// Where the statistics window was last (x, y, width, height in pixels, text size in
    /// percent); empty = centred.
    pub traffic_window: Vec<i32>,
    /// The same for the settings window (without the text size).
    pub settings_window: Vec<i32>,
    /// The same for the drives window.
    pub drives_window: Vec<i32>,
    /// The same for the temperature history.
    pub temps_window: Vec<i32>,
    /// Record the temperatures for the history window.
    pub temp_history: bool,
    /// No alerts until then (seconds since 1970).
    pub alerts_paused_until: u64,
    /// Ask GitHub once a day whether there is a newer version.
    pub update_check: bool,
    /// Install a version the daily check found by itself (when no window is open).
    pub update_auto: bool,
    /// When the daily check last ran (seconds since 1970).
    pub update_last_check: u64,
    /// the version whose automatic installation failed and was told about: once per version
    pub update_told: String,
    /// The version that ran last: a different one means an update happened.
    pub seen_version: String,
    /// Keys this version does not know (a newer one wrote them): kept when it saves.
    #[serde(flatten)]
    pub rest: toml::Table,
    /// Widgets and alert rules this version does not know (a newer one wrote them): written back
    /// at the end of their lists when it saves.
    #[serde(skip)]
    pub unknown_widgets: Vec<String>,
    #[serde(skip)]
    pub unknown_alerts: Vec<toml::Value>,
}

/// Largest space between two taskbar widgets, and largest margin of the strip, in DIP.
pub const GAP_MAX: u32 = 40;
/// Most drives the disk window can be set to list before folding.
pub const DISK_ROWS_MAX: u32 = 16;
/// Most rows of a process list in the detail panels (CPU, memory, disk, network).
pub const TOP_MAX: u32 = 20;
pub const EDGE_MAX: u32 = 60;

impl Default for Config {
    fn default() -> Self {
        Self {
            config_version: CONFIG_VERSION,
            position: "left".into(),
            offset: 0,
            widgets: vec![
                "temp".into(),
                "cpu_mini".into(),
                "cpu_bars".into(),
                "gpu".into(),
                "gpu_line".into(),
                "mem".into(),
                "mem_text".into(),
                "mem_line".into(),
                "disk".into(),
                "net".into(),
            ],
            update_ms: 1000,
            labels: false,
            utilization_colors: false,
            accent: "purple".into(),
            colors: BTreeMap::from([("sensors".to_string(), "orange".to_string())]),
            theme: "auto".into(),
            popup_opacity: "solid".into(),
            font_scale: 1.2,
            popup_font_scale: 1.15,
            traffic_font_scale: 1.15,
            toast_font_scale: 1.1,
            small_font_scale: 1.1,
            title_font_scale: 1.0,
            widget_gap: 12,
            edge_left: 10,
            edge_right: 6,
            cpu_name: String::new(),
            gpu_name: String::new(),
            text_color: String::new(),
            small_text_color: String::new(),
            stats_text_color: String::new(),
            rx_color: String::new(),
            tx_color: String::new(),
            recent_colors: vec!["#BA6D11".into(), "#7E953C".into(), "#5D8831".into(), "#678330".into(), "#5E7A27".into(), "#769C2E".into()],
            font_family: String::new(),
            cpu_utility: true,
            group_pe_cores: false,
            split_pe_cores: true,
            chart_width: 64,
            bar_width: "small".into(),
            mode: "auto".into(),
            top_processes: 5,
            stretched: Vec::new(),
            language: "auto".into(),
            net_disabled: Vec::new(),
            item_order: Vec::new(),
            // standard setup: fans without a reading, the modules' JEDEC table, maker and
            // temperature and the traffic since start hidden; the hint why values are missing shown
            hidden_items: [
                "sensors/popup.mainboard/board|fan|CPU Fan",
                "sensors/popup.mainboard/board|fan|System Fan #1",
                "sensors/popup.memory/memory|1|jedec",
                "sensors/popup.memory/memory|1|maker",
                "sensors/popup.memory/memory|0|temp",
                "sensors/popup.memory/memory|0|maker",
                "sensors/popup.memory/memory|1|temp",
                "net/popup.traffic/popup.since_start",
                "sensors/popup.memory/memory|0|jedec",
            ]
            .map(String::from)
            .to_vec(),
            disks_disabled: Vec::new(),
            disks_hidden: Vec::new(),
            disk_rows: 6,
            net_chart_rx: true,
            net_chart_tx: true,
            ping_host: String::new(),
            external_ip: true,
            traffic_cap_gb: 0,
            traffic_cap_day: 1,
            alerts: crate::alerts::default_rules(),
            windows_notifications: false,
            all_taskbars: false,
            lhm_sensors: true,
            animations: true,
            run_as_admin: true,
            traffic_window: Vec::new(),
            settings_window: Vec::new(),
            drives_window: Vec::new(),
            temps_window: Vec::new(),
            temp_history: true,
            alerts_paused_until: 0,
            update_check: true,
            update_auto: true,
            update_last_check: 0,
            update_told: String::new(),
            seen_version: String::new(),
            rest: toml::Table::new(),
            unknown_widgets: Vec::new(),
            unknown_alerts: Vec::new(),
        }
    }
}

/// Update intervals offered in the settings, ms.
pub const INTERVALS: &[u32] = &[500, 1000, 2000, 5000];

/// Own colours kept in `recent_colors`.
pub const RECENT_MAX: usize = 6;

/// An own colour as stored: "#RRGGBB" in capitals, or empty for anything that is not one.
pub fn clean_color(s: &str) -> String {
    match crate::canvas::Color::from_hex(s.trim()) {
        Some(c) => c.hex(),
        None => String::new(),
    }
}

/// `recent` with `hex` in front (once, at most RECENT_MAX); `replace_first` swaps the newest
/// one instead (a colour still being picked).
pub fn remember_color(recent: &mut Vec<String>, hex: &str, replace_first: bool) {
    if replace_first && !recent.is_empty() {
        recent.remove(0);
    }
    recent.retain(|c| c != hex);
    recent.insert(0, hex.to_string());
    recent.truncate(RECENT_MAX);
}

/// Longest own name for the CPU or GPU, in characters.
pub const NAME_MAX: usize = 40;

/// An own device name as stored: trimmed, no control characters, at most `NAME_MAX` characters.
pub fn clean_name(s: &str) -> String {
    s.chars().filter(|c| !c.is_control()).collect::<String>().trim().chars().take(NAME_MAX).collect::<String>().trim_end().to_string()
}

/// Time and size of config.toml as this program last read or wrote it: a different one means
/// the file was changed from outside (by hand, a sync tool) and is taken over.
static STAMP: std::sync::Mutex<Option<(std::time::SystemTime, u64)>> = std::sync::Mutex::new(None);

fn file_stamp() -> Option<(std::time::SystemTime, u64)> {
    let _user = crate::homedir::as_user();
    let m = std::fs::metadata(Config::path()).ok()?;
    Some((m.modified().ok()?, m.len()))
}

fn remember_stamp() {
    if let Ok(mut s) = STAMP.lock() {
        *s = file_stamp();
    }
}

/// config.toml could not be read (locked by a backup, sync or virus scanner): saving stays off
/// until it was read once, so the defaults in use meanwhile never overwrite the user's file.
static UNREAD: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

/// config.toml was locked at the start: "Run as administrator" is a guess until it is read.
static GUESSED_ADMIN: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

/// True once after a start with a locked config.toml: its "Run as administrator" is the user's
/// choice, not a change by hand.
pub fn take_guessed_admin() -> bool {
    GUESSED_ADMIN.swap(false, std::sync::atomic::Ordering::Relaxed)
}

/// The file could not be read just now: the next `changed_on_disk` reports it again, and nothing
/// is saved over it until then. True when it had failed before already (logged only once).
pub fn read_failed() -> bool {
    let before = UNREAD.swap(true, std::sync::atomic::Ordering::Relaxed);
    if let Ok(mut s) = STAMP.lock() {
        *s = Some((std::time::SystemTime::UNIX_EPOCH, u64::MAX));
    }
    before
}

/// The file could not be read at start (or since): the settings in use are the defaults.
pub fn unread() -> bool {
    UNREAD.load(std::sync::atomic::Ordering::Relaxed)
}

/// `read_text`, tried 3 more times 200 ms apart: a backup or sync tool may hold the file at boot.
fn read_retry(path: &std::path::Path) -> std::io::Result<String> {
    let _user = crate::homedir::as_user();
    let mut read = read_text(path);
    for _ in 0..3 {
        match &read {
            Err(e) if e.kind() != std::io::ErrorKind::NotFound => {
                std::thread::sleep(std::time::Duration::from_millis(200));
                read = read_text(path);
            }
            _ => break,
        }
    }
    noted(read)
}

/// The text of config.toml. A file saved in the ANSI code page ("für" in Windows-1252) keeps every
/// setting: only those characters turn into replacement marks.
pub fn read_text(path: &std::path::Path) -> std::io::Result<String> {
    let bytes = std::fs::read(path)?;
    // Notepad's "UTF-16 LE" / "UTF-16 BE": read as such instead of failing as a typo
    let utf16 = match bytes.get(..2) {
        Some([0xFF, 0xFE]) => Some(u16::from_le_bytes as fn([u8; 2]) -> u16),
        Some([0xFE, 0xFF]) => Some(u16::from_be_bytes as fn([u8; 2]) -> u16),
        _ => None,
    };
    if let Some(unit) = utf16 {
        let units: Vec<u16> = bytes[2..].chunks_exact(2).map(|c| unit([c[0], c[1]])).collect();
        return Ok(String::from_utf16_lossy(&units));
    }
    Ok(String::from_utf8(bytes).unwrap_or_else(|e| {
        crate::log!("config: {} is not UTF-8, read with replacement characters", path.display());
        String::from_utf8_lossy(e.as_bytes()).into_owned()
    }))
}

/// Whether Windows denies the account access to the settings, and since when.
struct Denied {
    since: Option<std::time::Instant>,
    told: bool,
}

impl Denied {
    fn note<T>(&mut self, r: &std::io::Result<T>, now: std::time::Instant) {
        self.since = match r {
            Err(e) if e.kind() == std::io::ErrorKind::PermissionDenied => self.since.or(Some(now)),
            _ => None,
        };
    }

    /// Once, after a minute (a scanner holding the file for a moment is not it).
    fn tell(&mut self, now: std::time::Instant) -> bool {
        let tell = !self.told && self.since.is_some_and(|t| now.duration_since(t).as_secs() >= 60);
        self.told |= tell;
        tell
    }
}

static DENIED: std::sync::Mutex<Denied> = std::sync::Mutex::new(Denied { since: None, told: false });

/// Takes note of how reading or writing config.toml went.
pub fn noted<T>(r: std::io::Result<T>) -> std::io::Result<T> {
    DENIED.lock().unwrap_or_else(|e| e.into_inner()).note(&r, std::time::Instant::now());
    r
}

/// Once: there has been no access to the settings for a while, so changes would be lost without a word.
pub fn take_denied() -> bool {
    DENIED.lock().unwrap_or_else(|e| e.into_inner()).tell(std::time::Instant::now())
}

/// The last save did not reach the file (see `Config::save_pending`).
static SAVE_FAILED: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

/// The parse error of a config.toml that did not parse at start (the defaults are in use).
static BROKEN: std::sync::Mutex<Option<(String, bool)>> = std::sync::Mutex::new(None);

/// Once: the error of a config.toml that did not parse at start, and whether a copy was kept as
/// config.toml.bad. Only with that copy is saving allowed from now on; without it the file is
/// the only one and stays untouched until it is fixed (a change on disk is taken over).
pub fn take_broken() -> Option<(String, bool)> {
    let (e, copied) = BROKEN.lock().unwrap_or_else(|e| e.into_inner()).take()?;
    if copied {
        read_ok();
    }
    remember_stamp();
    Some((e, copied))
}

/// config.toml was changed and does not parse: its text is kept as config.toml.bad, and saving
/// (which writes the settings in use over the file) is allowed only once that copy exists; true
/// when it does.
pub fn faulty_file(path: &std::path::Path, text: &str) -> bool {
    let copied = keep_bad(path, text);
    UNREAD.store(!copied, std::sync::atomic::Ordering::Relaxed);
    if !copied {
        // nothing is saved until the file is fixed: no second try every second meanwhile
        SAVE_FAILED.store(false, std::sync::atomic::Ordering::Relaxed);
    }
    copied
}

/// config.toml.bad as the file is on disk (an ANSI or UTF-16 file keeps its letters); the text
/// read is the fallback when the file cannot be copied (held without read sharing).
fn keep_bad(path: &std::path::Path, text: &str) -> bool {
    let _user = crate::homedir::as_user();
    let bad = path.with_extension("toml.bad");
    // one kept before (perhaps the only copy of the user's settings) moves aside, not overwritten
    if bad.exists() {
        let _ = std::fs::rename(&bad, kept_copy(path, "bad"));
    }
    std::fs::copy(path, &bad).is_ok() || std::fs::write(&bad, text).is_ok()
}

/// config-<date>-<time>.<ext> next to config.toml: a copy kept aside, offered by "Restore".
pub fn kept_copy(path: &std::path::Path, ext: &str) -> PathBuf {
    let stamp: String = crate::util::local_timestamp().chars().filter(char::is_ascii_digit).collect();
    let (day, time) = stamp.split_at(8.min(stamp.len()));
    path.with_file_name(format!("config-{day}-{time}.{ext}"))
}

/// The file was read (and taken over or found faulty): saving may write it again.
pub fn read_ok() {
    UNREAD.store(false, std::sync::atomic::Ordering::Relaxed);
}

/// config.toml changed since this program last read or wrote it, without taking the change in
/// (`changed_on_disk` does that, once per change).
fn changed_since_read() -> bool {
    let now = file_stamp();
    STAMP.lock().is_ok_and(|s| s.is_some() && now.is_some() && now != *s)
}

/// config.toml changed since this program last read or wrote it (once per change).
pub fn changed_on_disk() -> bool {
    let now = file_stamp();
    let Ok(mut s) = STAMP.lock() else { return false };
    // nothing known yet (or the file is gone): nothing to take over
    if now.is_none() || s.is_none() || now == *s {
        if s.is_none() {
            *s = now;
        }
        return false;
    }
    *s = now;
    true
}

/// The option "Run as administrator" when the file cannot tell (broken, locked, the key missing):
/// on only with the logon task already there. Not from this process's rights: a copy started
/// elevated once by hand (or an installer run as administrator) would make the task from a guess.
fn admin_unknown() -> bool {
    !cfg!(test) && crate::admin::task_exists(&crate::admin::task_name())
}

impl Config {
    pub fn path() -> PathBuf {
        crate::util::config_dir().join("config.toml")
    }

    /// Load the config; write a default file if none exists. A file that does not parse at all
    /// is kept as config.toml.bad (so a typo does not silently wipe the user's settings) and the
    /// defaults are used. A file that cannot be read right now (in use by a backup or sync tool,
    /// not UTF-8) is left alone: the defaults are used without overwriting it.
    pub fn load() -> Config {
        let path = Self::path();
        let loaded = Self::load_file(&path);
        if !UNREAD.load(std::sync::atomic::Ordering::Relaxed) {
            remember_stamp();
        }
        loaded
    }

    fn load_file(path: &std::path::Path) -> Config {
        let path = path.to_path_buf();
        match read_retry(&path) {
            Ok(s) => match Self::parse(&s) {
                Ok(c) => c,
                Err(e) => {
                    crate::log!("config parse error: {e}; keeping a copy as config.toml.bad, using defaults");
                    // a copy of the text already read: works even when the file cannot be
                    // renamed (opened elsewhere without delete sharing)
                    let copied = keep_bad(&path, &s);
                    // the file stays as it is until the user has been told (first tick), and
                    // no restart with admin rights comes from the defaults meanwhile
                    UNREAD.store(true, std::sync::atomic::Ordering::Relaxed);
                    *BROKEN.lock().unwrap_or_else(|e| e.into_inner()) = Some((e.to_string(), copied));
                    // saved later as the new file: no logon task with administrator rights comes
                    // from a guess (the default turns it on)
                    Config { run_as_admin: admin_unknown(), ..Config::default() }
                }
            },
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
                let c = Config::default();
                c.save();
                // the folder itself is not there (GIMBO_STATS_HOME on a drive not connected yet):
                // the file may well exist; read once it shows, never written over meanwhile
                if Config::save_pending() && !path.parent().is_some_and(|d| d.is_dir()) {
                    crate::log!("config folder not reachable; using defaults until config.toml can be read");
                    SAVE_FAILED.store(false, std::sync::atomic::Ordering::Relaxed);
                    let _ = read_failed();
                    GUESSED_ADMIN.store(true, std::sync::atomic::Ordering::Relaxed);
                    return Config { run_as_admin: admin_unknown(), ..c };
                }
                c
            }
            Err(e) => {
                // locked: read again on the next tick, never saved over meanwhile
                crate::log!("config read error: {e}; using defaults, the file is left as it is");
                let _ = read_failed();
                GUESSED_ADMIN.store(true, std::sync::atomic::Ordering::Relaxed);
                Config { run_as_admin: admin_unknown(), ..Config::default() }
            }
        }
    }

    /// The stored config, or the defaults; never writes anything (command-line modes).
    pub fn load_readonly() -> Config {
        match read_retry(&Self::path()).map(|s| Self::parse(&s)) {
            Ok(Ok(c)) => c,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Config::default(),
            // unreadable or broken: one already there is kept (the installer would delete it)
            _ => Config { run_as_admin: admin_unknown(), ..Config::default() },
        }
    }

    /// Parse a config document and bring the values into range. Only a syntax error fails: a
    /// value of the wrong type (`font_scale = "big"`, a negative width) or an alert rule this version
    /// does not know (written by a newer one) is dropped on its own, the rest is kept.
    pub fn parse(s: &str) -> Result<Config, toml::de::Error> {
        let user: toml::Table = toml::from_str(s)?;
        let mut c = match toml::Value::Table(user.clone()).try_into::<Config>() {
            Ok(c) => c,
            Err(_) => Self::merge_valid(user.clone()),
        };
        // every saved file has the option: without it (deleted, "false" in quotes) the default
        // would turn administrator rights on from a guess; on only with the task already there
        if !matches!(user.get("run_as_admin"), Some(toml::Value::Boolean(_))) {
            c.run_as_admin = admin_unknown();
        }
        // rules of a metric this version does not know: written back, never lost on a downgrade
        if let Some(toml::Value::Array(rules)) = user.get("alerts") {
            let unknown = |r: &toml::Value| r.get("metric").is_some_and(|m| m.clone().try_into::<crate::alerts::Metric>().is_err());
            c.unknown_alerts = rules.iter().filter(|r| r.is_table() && unknown(r)).cloned().collect();
        }
        c.sanitize();
        Ok(c)
    }

    /// Settings of this program, not just any TOML file (which parses too: missing keys get their
    /// defaults). With a syntax error, by its lines: its error is then worth showing.
    pub fn is_ours(s: &str) -> bool {
        const KEYS: [&str; 2] = ["widgets", "config_version"];
        match toml::from_str::<toml::Table>(s) {
            Ok(t) => KEYS.iter().any(|k| t.contains_key(*k)),
            Err(_) => s.lines().filter_map(|l| l.split_once('=')).any(|(k, _)| KEYS.contains(&k.trim())),
        }
    }

    /// The defaults with every key of `user` that is valid on its own.
    fn merge_valid(user: toml::Table) -> Config {
        let Ok(toml::Value::Table(mut base)) = toml::Value::try_from(Config::default()) else { return Config::default() };
        // a file without a version is an old one (see `config_version`), whatever else is wrong
        // in it: it still needs its migration
        base.insert("config_version".into(), toml::Value::Integer(0));
        for (key, mut value) in user {
            if key == "alerts" {
                if let toml::Value::Array(rules) = &mut value {
                    rules.retain(|r| r.clone().try_into::<crate::alerts::Rule>().is_ok());
                }
            }
            let mut trial = base.clone();
            trial.insert(key.clone(), value);
            if toml::Value::Table(trial.clone()).try_into::<Config>().is_ok() {
                base = trial;
            } else {
                crate::log!("config: ignoring the invalid value of {key}");
            }
        }
        toml::Value::Table(base).try_into().unwrap_or_default()
    }

    /// Clamp values a hand-edited file may have put out of range.
    /// The alerts are paused: until when ("06:00"). A stamp more than a day ahead comes from a
    /// clock that was wrong and does not count.
    pub fn alerts_paused(&self) -> Option<String> {
        let left = self.pause_left()?;
        Some(crate::util::clock_text((crate::util::now_stamp().1 + left.div_ceil(60) as u32) % 1440))
    }

    /// Seconds until the alerts come again.
    pub fn pause_left(&self) -> Option<u64> {
        self.alerts_paused_until.checked_sub(crate::util::unix_now()).filter(|s| (1..=25 * 3600).contains(s))
    }

    pub fn sanitize(&mut self) {
        // keys earlier versions used: not kept like a newer version's
        for k in ["disk", "lhm_elevated", "discovery", "share", "remotes"] {
            self.rest.remove(k);
        }
        // the old switch for the CPU's colour by load is the CPU's colour mode now
        if std::mem::take(&mut self.utilization_colors) {
            self.colors.entry("cpu".into()).or_insert_with(|| "utilization".into());
        }
        // names this version does not know (a typo, a newer version's widget) would shift every
        // place after them: the taskbar counts only the widgets it built; each one once
        let mut seen: Vec<String> = Vec::new();
        let unknown = &mut self.unknown_widgets;
        self.widgets.retain(|w| {
            let known = crate::widgets::make(w).is_some();
            let ok = known && !seen.contains(w);
            if ok {
                seen.push(w.clone());
            } else {
                crate::log!("unknown or repeated widget '{w}' in config, dropped");
                // a newer version's widget comes back when this one saves
                if !known && !unknown.contains(w) {
                    unknown.push(w.clone());
                }
            }
            ok
        });
        // no widget left (all mistyped, or an empty list): no click would lead back to the settings
        if self.widgets.is_empty() {
            crate::log!("no widget in config, using the default ones");
            self.widgets = Config::default().widgets;
        }
        if self.config_version < CONFIG_VERSION {
            // version 0 files pinged 1.1.1.1 by default: only a host the user sets is pinged
            if self.ping_host == "1.1.1.1" {
                self.ping_host.clear();
            }
            self.config_version = CONFIG_VERSION;
        }
        if !INTERVALS.contains(&self.update_ms) {
            self.update_ms = INTERVALS.iter().copied().min_by_key(|v| v.abs_diff(self.update_ms)).unwrap_or(1000);
        }
        // out of range: the default, as for a value of the wrong type
        let d = Config::default();
        if !(0.5..=2.0).contains(&self.font_scale) {
            self.font_scale = d.font_scale;
        }
        for (v, d) in [(&mut self.popup_font_scale, d.popup_font_scale), (&mut self.traffic_font_scale, d.traffic_font_scale), (&mut self.toast_font_scale, d.toast_font_scale)] {
            if !(0.8..=2.0).contains(v) {
                *v = d;
            }
        }
        for (v, d) in [(&mut self.small_font_scale, d.small_font_scale), (&mut self.title_font_scale, d.title_font_scale)] {
            if !(0.8..=1.5).contains(v) {
                *v = d;
            }
        }
        self.font_family = self.font_family.trim().chars().take(64).collect();
        for c in [&mut self.text_color, &mut self.small_text_color, &mut self.stats_text_color, &mut self.rx_color, &mut self.tx_color] {
            *c = clean_color(c);
        }
        let mut recent: Vec<String> = Vec::new();
        for c in &self.recent_colors {
            let c = clean_color(c);
            if !c.is_empty() && !recent.contains(&c) && recent.len() < RECENT_MAX {
                recent.push(c);
            }
        }
        self.recent_colors = recent;
        self.cpu_name = clean_name(&self.cpu_name);
        self.gpu_name = clean_name(&self.gpu_name);
        self.chart_width = self.chart_width.clamp(20, 200);
        let keys = |list: &[String]| {
            let mut out: Vec<String> = Vec::new();
            // the newest 500 (new ones are added at the end)
            for h in list.iter().rev() {
                let h: String = h.trim().chars().take(200).collect();
                if !h.is_empty() && !out.contains(&h) && out.len() < 500 {
                    out.push(h);
                }
            }
            out.reverse();
            out
        };
        self.hidden_items = keys(&self.hidden_items);
        self.item_order = keys(&self.item_order);
        self.widget_gap = self.widget_gap.min(GAP_MAX);
        self.edge_left = self.edge_left.min(EDGE_MAX);
        self.edge_right = self.edge_right.min(EDGE_MAX);
        self.top_processes = self.top_processes.clamp(1, TOP_MAX);
        self.disk_rows = self.disk_rows.clamp(1, DISK_ROWS_MAX);
        self.offset = self.offset.clamp(-2000, 2000);
        if !matches!(self.theme.as_str(), "auto" | "dark" | "light") {
            self.theme = "auto".into();
        }
        if !matches!(self.mode.as_str(), "auto" | "embedded" | "floating") {
            self.mode = "auto".into();
        }
        // a value that is not one of the choices falls back to the default (a typo must not
        // move the strip to the other side)
        if !matches!(self.position.as_str(), "right" | "left") {
            self.position = d.position.clone();
        }
        if !matches!(self.bar_width.as_str(), "small" | "medium" | "large") {
            self.bar_width = d.bar_width.clone();
        }
        if !matches!(self.popup_opacity.as_str(), "more" | "system" | "less" | "solid") {
            self.popup_opacity = d.popup_opacity.clone();
        }
        // a language no longer offered (an old "de-CH" or "tr"): the one it falls back to, so
        // the settings name it and the menu ticks it
        if self.language.trim().is_empty() {
            self.language = "auto".into();
        } else if self.language != "auto" && !crate::i18n::LOCALES.iter().any(|l| l.0 == self.language) {
            self.language = if self.language.to_ascii_lowercase().starts_with("de") { "de" } else { "en" }.into();
        }
        self.traffic_cap_day = self.traffic_cap_day.clamp(1, 28);
        // a million GB: past that the warning's sums would overflow
        self.traffic_cap_gb = self.traffic_cap_gb.min(1_000_000);
        if !self.net_chart_rx && !self.net_chart_tx {
            self.net_chart_rx = true;
        }
        let presets = crate::alerts::default_rules();
        for r in self.alerts.iter_mut() {
            // the direction belongs to the metric (no setting changes it): a block copied by hand
            // from another metric would fire all the time
            let preset = presets.iter().find(|p| p.metric == r.metric);
            if let Some(p) = preset {
                r.above = p.above;
            }
            if !r.threshold.is_finite() {
                r.threshold = preset.map_or(0.0, |p| p.threshold);
            }
            // the settings go no lower: a load alert at once names no program (none sampled yet)
            r.seconds = if r.metric.names_culprit() { r.seconds.clamp(10, 86_400) } else { r.seconds.min(86_400) };
        }
        // presets missing from the file (microphone, camera) appear, switched off
        for preset in crate::alerts::default_rules() {
            if !self.alerts.iter().any(|r| r.metric == preset.metric) {
                self.alerts.push(preset);
            }
        }
    }

    /// The config as stored on disk, with a short header.
    pub fn to_document(&self) -> Result<String, toml::ser::Error> {
        let mut c = self.clone();
        c.widgets.extend(self.unknown_widgets.iter().filter(|w| !self.widgets.contains(w)).cloned());
        let mut body = toml::to_string_pretty(&c)?;
        // more [[alerts]] after the other tables add to the same list
        if !self.unknown_alerts.is_empty() {
            let mut t = toml::Table::new();
            t.insert("alerts".into(), toml::Value::Array(self.unknown_alerts.clone()));
            body.push('\n');
            body.push_str(&toml::to_string_pretty(&t)?);
        }
        let header = "# Gimbo Stats Konfiguration / configuration\n# widgets: cpu_bars, cpu_line, cpu_mini, cpu_ring, gpu, gpu_line, gpu_ring, mem, mem_line,\n#          mem_ring, mem_text, disk, disk_chart, net, net_chart, battery, temp\n\n";
        Ok(format!("{header}{body}"))
    }

    /// Write the config back (comments in the file are not preserved). Written to a temporary
    /// file first and moved over the old one, so a crash or power loss never leaves half a file.
    pub fn save(&self) {
        let _user = crate::homedir::as_user();
        let path = Self::path();
        if UNREAD.load(std::sync::atomic::Ordering::Relaxed) {
            crate::log!("config not saved: the file could not be read yet");
            return;
        }
        if let Some(dir) = path.parent() {
            let _ = std::fs::create_dir_all(dir);
        }
        // changed by hand since the last tick and not taken over yet: that version is kept, not
        // written over without a trace
        if changed_since_read() {
            // a name of its own: config.toml.bad may hold a file that did not parse at start
            let kept = kept_copy(&path, "bad");
            let ok = std::fs::copy(&path, &kept).is_ok();
            crate::log!("config: changed outside since it was read, written over by a change in the app; the file is kept as {} ({})", kept.display(), if ok { "done" } else { "failed" });
        }
        match self.to_document() {
            Ok(doc) => {
                let tmp = path.with_extension("toml.tmp");
                // flushed to the disk before the rename: after a power cut the file is either
                // the old or the new one, never an empty one
                let result = std::fs::File::create(&tmp)
                    .and_then(|mut f| {
                        use std::io::Write;
                        f.write_all(doc.as_bytes())?;
                        f.sync_all()
                    })
                    .and_then(|_| std::fs::rename(&tmp, &path));
                let result = noted(result);
                // a failed save leaves the file someone else wrote: it must still count as
                // changed on disk, or the next try writes over it
                if result.is_ok() {
                    remember_stamp();
                }
                // tried again on the next tick: a file held open by a backup or virus scanner
                // must not cost the change when nothing else is changed afterwards
                let was = SAVE_FAILED.swap(result.is_err(), std::sync::atomic::Ordering::Relaxed);
                if let Err(e) = result {
                    if !was {
                        crate::log!("config save failed: {e}; trying again every 30 seconds");
                    }
                    let _ = std::fs::remove_file(&tmp);
                }
            }
            Err(e) => crate::log!("config serialize failed: {e}"),
        }
    }

    /// The last save failed: the settings in use are not in the file yet.
    pub fn save_pending() -> bool {
        SAVE_FAILED.load(std::sync::atomic::Ordering::Relaxed)
    }

    pub fn accent_color(&self) -> crate::canvas::Color {
        crate::widgets::named_color(&self.accent).unwrap_or(crate::widgets::BLUE)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lasting_denial_is_told_once() {
        use std::io::{Error, ErrorKind, Result};
        let denied: Result<()> = Err(Error::from(ErrorKind::PermissionDenied));
        let t0 = std::time::Instant::now();
        let at = |secs| t0 + std::time::Duration::from_secs(secs);
        let mut d = Denied { since: None, told: false };
        d.note(&denied, at(0));
        // it worked again in between: counted anew
        d.note(&Ok(()), at(30));
        d.note(&denied, at(40));
        assert!(!d.tell(at(70)));
        d.note(&denied, at(90));
        assert!(d.tell(at(100)) && !d.tell(at(200)));
    }

    #[test]
    fn only_settings_of_this_program_are_restored() {
        assert!(Config::is_ours("widgets = [\"cpu_bars\"]\n"));
        assert!(Config::is_ours("config_version = 3\ntheme = \"dark\n"));
        assert!(!Config::is_ours("[package]\nname = \"x\"\n"));
        assert!(!Config::is_ours("name,size\na,1\n"));
        assert!(!Config::is_ours("just widgets\n"));
    }

    #[test]
    fn a_faulty_file_that_cannot_be_kept_is_not_saved_over() {
        let dir = std::env::temp_dir().join(format!("gimbo-faulty-{}", std::process::id()));
        // no folder: the copy fails, saving stays off
        assert!(!faulty_file(&dir.join("config.toml"), "x ="));
        assert!(unread());
        std::fs::create_dir_all(&dir).unwrap();
        assert!(faulty_file(&dir.join("config.toml"), "x ="));
        assert!(!unread());
        assert_eq!(std::fs::read_to_string(dir.join("config.toml.bad")).unwrap(), "x =");
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn notepad_utf16_and_the_bad_copy_keep_every_letter() {
        let dir = std::env::temp_dir().join(format!("gimbo-utf16-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let p = dir.join("config.toml");
        let text = "language = \"de\"\n# Grüße\n";
        for (bom, unit) in [([0xFFu8, 0xFE], u16::to_le_bytes as fn(u16) -> [u8; 2]), ([0xFE, 0xFF], u16::to_be_bytes)] {
            let mut bytes = bom.to_vec();
            bytes.extend(text.encode_utf16().flat_map(unit));
            std::fs::write(&p, &bytes).unwrap();
            assert_eq!(read_text(&p).unwrap(), text);
            assert_eq!(Config::parse(&read_text(&p).unwrap()).unwrap().language, "de");
            // the .bad copy is the file itself, not the text as it was read
            assert!(keep_bad(&p, "lossy"));
            assert_eq!(std::fs::read(dir.join("config.toml.bad")).unwrap(), bytes);
        }
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn older_files_get_new_alert_presets_switched_off() {
        let old = "[[alerts]]\nenabled = true\nmetric = \"cpu_temp\"\nabove = true\nthreshold = 80.0\nseconds = 30\n";
        let c = Config::parse(old).unwrap();
        assert!(c.alerts[0].enabled && c.alerts[0].threshold == 80.0);
        let mic = c.alerts.iter().find(|r| r.metric == crate::alerts::Metric::MicInUse).unwrap();
        assert!(!mic.enabled);
        let disk = c.alerts.iter().find(|r| r.metric == crate::alerts::Metric::DiskFree).unwrap();
        assert!(!disk.enabled && !disk.above);
        assert_eq!(c.alerts.iter().filter(|r| r.metric == crate::alerts::Metric::CpuTemp).count(), 1);
    }

    #[test]
    fn defaults_round_trip() {
        let c = Config::default();
        let doc = c.to_document().unwrap();
        let back = Config::parse(&doc).unwrap();
        assert_eq!(c, back);
    }

    #[test]
    fn unknown_choices_fall_back_to_the_defaults() {
        let d = Config::default();
        let c = Config::parse("position = \"links\"\npopup_opacity = \"glass\"\nbar_width = \"huge\"\nlanguage = \"de-CH\"\n").unwrap();
        assert_eq!(c.position, d.position);
        assert_eq!(c.popup_opacity, d.popup_opacity);
        assert_eq!(c.bar_width, d.bar_width);
        assert_eq!(c.language, "de");
        assert_eq!(Config::parse("language = \"tr\"\n").unwrap().language, "en");
        assert_eq!(Config::parse("language = \"\"\n").unwrap().language, "auto");
        assert_eq!(Config::parse("language = \"en\"\n").unwrap().language, "en");
    }

    #[test]
    fn a_file_in_the_ansi_code_page_keeps_its_settings() {
        let dir = std::env::temp_dir().join(format!("gimbo-config-ansi-{}", std::process::id()));
        let _ = std::fs::create_dir_all(&dir);
        let p = dir.join("config.toml");
        // "für" in Windows-1252
        std::fs::write(&p, b"cpu_name = \"Prozessor f\xfcr Spiele\"\nposition = \"right\"\n").unwrap();
        let text = read_text(&p).unwrap();
        let c = Config::parse(&text).unwrap();
        assert_eq!(c.position, "right");
        assert!(c.cpu_name.starts_with("Prozessor f") && c.cpu_name.ends_with("r Spiele"));
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn defaults_are_private() {
        // nothing in the defaults talks to the network
        let c = Config::default();
        assert!(c.ping_host.is_empty());
        assert_eq!(c.update_ms, 1000);
    }

    #[test]
    fn an_alert_rule_keeps_the_direction_and_a_usable_limit_of_its_metric() {
        let c = Config::parse("[[alerts]]\nmetric = \"disk_free\"\nabove = true\nthreshold = nan\nenabled = true\n").unwrap();
        let r = c.alerts.iter().find(|r| r.metric == crate::alerts::Metric::DiskFree).unwrap();
        assert!(!r.above);
        assert_eq!(r.threshold, 10.0);
    }

    #[test]
    fn a_missing_or_mistyped_admin_option_does_not_turn_the_rights_on() {
        assert!(!Config::parse("").unwrap().run_as_admin);
        assert!(!Config::parse("run_as_admin = \"false\"\n").unwrap().run_as_admin);
        assert!(!Config::parse("run_as_admin = \"true\"\n").unwrap().run_as_admin);
        assert!(Config::parse("run_as_admin = true\n").unwrap().run_as_admin);
        assert!(!Config::parse("run_as_admin = false\n").unwrap().run_as_admin);
    }

    #[test]
    fn old_ping_default_is_dropped() {
        let c = Config::parse("ping_host = \"1.1.1.1\"\n").unwrap();
        assert!(c.ping_host.is_empty());
        // a host chosen by the user in a current file stays
        let c = Config::parse("config_version = 1\nping_host = \"1.1.1.1\"\n").unwrap();
        assert_eq!(c.ping_host, "1.1.1.1");
        // an old file with an invalid value is migrated too
        let c = Config::parse("ping_host = \"1.1.1.1\"\nfont_scale = \"big\"\n").unwrap();
        assert!(c.ping_host.is_empty());
        assert_eq!(c.config_version, CONFIG_VERSION);
    }

    #[test]
    fn out_of_range_values_are_clamped() {
        let c = Config::parse("update_ms = 1300\nfont_scale = 9.0\ntheme = \"purple\"\nchart_width = 5000\n").unwrap();
        assert_eq!(c.update_ms, 1000);
        assert_eq!(c.font_scale, Config::default().font_scale);
        assert_eq!(c.theme, "auto");
        assert_eq!(c.chart_width, 200);
        let c = Config::parse("update_ms = 4000\n").unwrap();
        assert_eq!(c.update_ms, 5000);
    }

    #[test]
    fn font_settings_round_trip() {
        assert!(Config::default().font_family.is_empty());
        let c = Config::parse("font_scale = 1.75\nfont_family = \"  Bahnschrift  \"\n").unwrap();
        assert_eq!(c.font_scale, 1.75);
        assert_eq!(c.font_family, "Bahnschrift");
        let again = Config::parse(&c.to_document().unwrap()).unwrap();
        assert_eq!(again.font_family, "Bahnschrift");
        assert_eq!(again.font_scale, 1.75);
    }

    #[test]
    fn legacy_elevated_sensor_flag_is_not_persisted() {
        // an old unsafe elevation switch must not restore an administrator launch
        let c = Config::parse("lhm_sensors = true\nlhm_elevated = true\n").unwrap();
        assert!(c.lhm_sensors);
        assert!(!c.to_document().unwrap().contains("lhm_elevated"));
    }

    #[test]
    fn a_bad_value_drops_only_itself() {
        // wrong types and a rule of a newer version: the rest of the file stays
        let c = Config::parse("theme = \"light\"\nfont_scale = \"big\"\nchart_width = -5\n[[alerts]]\nmetric = \"from_the_future\"\nenabled = true\n[[alerts]]\nmetric = \"cpu_temp\"\nenabled = true\nthreshold = 90.0\n").unwrap();
        assert_eq!(c.theme, "light");
        assert_eq!(c.font_scale, Config::default().font_scale);
        // a whole number is a valid size
        assert_eq!(Config::parse("font_scale = 1\n").unwrap().font_scale, 1.0);
        assert_eq!(c.chart_width, Config::default().chart_width);
        let cpu = c.alerts.iter().find(|r| r.metric == crate::alerts::Metric::CpuTemp).unwrap();
        assert!(cpu.enabled);
        assert_eq!(cpu.threshold, 90.0);
        // a syntax error still fails
        assert!(Config::parse("theme = ").is_err());
    }

    #[test]
    fn a_newer_versions_widgets_and_rules_survive_a_save() {
        let c = Config::parse("widgets = [\"cpu_bars\", \"fan\", \"mem\"]\n[[alerts]]\nmetric = \"fan_rpm\"\nenabled = true\n[alerts.extra]\nx = 1\n[colors]\ncpu = \"utilization\"\n").unwrap();
        assert_eq!(c.widgets, ["cpu_bars", "mem"]);
        let doc = c.to_document().unwrap();
        let user: toml::Table = toml::from_str(&doc).unwrap();
        let widgets: Vec<&str> = user["widgets"].as_array().unwrap().iter().filter_map(|w| w.as_str()).collect();
        assert_eq!(widgets, ["cpu_bars", "mem", "fan"]);
        let rules = user["alerts"].as_array().unwrap();
        let fan = rules.iter().find(|r| r.get("metric").and_then(|m| m.as_str()) == Some("fan_rpm")).unwrap();
        assert_eq!(fan.get("extra").and_then(|e| e.get("x")).and_then(|x| x.as_integer()), Some(1));
        assert!(rules.len() > 1);
        // read and saved again: still once
        let again = Config::parse(&doc).unwrap();
        assert_eq!(again.unknown_widgets, ["fan"]);
        assert_eq!(again.unknown_alerts.len(), 1);
        assert_eq!(again.to_document().unwrap(), doc);
    }

    #[test]
    fn no_widget_left_brings_the_defaults_back() {
        assert_eq!(Config::parse("widgets = []\n").unwrap().widgets, Config::default().widgets);
        let c = Config::parse("widgets = [\"CPU\"]\n").unwrap();
        assert_eq!(c.widgets, Config::default().widgets);
    }

    #[test]
    fn a_newer_versions_keys_survive_saving_with_this_one() {
        let c = Config::parse("future_switch = true\n[future_table]\nx = 1\n").unwrap();
        let doc = c.to_document().unwrap();
        let again = Config::parse(&doc).unwrap();
        assert_eq!(again.rest.get("future_switch"), Some(&toml::Value::Boolean(true)));
        assert!(again.rest.get("future_table").is_some_and(|t| t.get("x").is_some()));
        assert_eq!(again, c);
    }

    #[test]
    fn unknown_keys_are_ignored() {
        // remote machine settings in an old file do not break loading
        let c = Config::parse("discovery = true\nshare = false\n[remotes.pi]\nid = \"x\"\n").unwrap();
        assert_eq!(c.widgets, Config::default().widgets);
    }

    #[test]
    fn text_sizes_and_names_are_kept_in_range() {
        let c = Config::default();
        assert_eq!((c.popup_font_scale, c.small_font_scale, c.title_font_scale), (1.15, 1.1, 1.0));
        assert!(c.cpu_name.is_empty() && c.gpu_name.is_empty());
        let c = Config::parse("popup_font_scale = 1.5
traffic_font_scale = 9.0
small_font_scale = 1.75
title_font_scale = 1.3
cpu_name = \"  Ryzen 7  \"
gpu_name = \"RTX\t4070\"
").unwrap();
        assert_eq!(c.popup_font_scale, 1.5);
        assert_eq!(c.traffic_font_scale, Config::default().traffic_font_scale);
        // small print and titles go up to 150 % only
        assert_eq!(c.small_font_scale, Config::default().small_font_scale);
        assert_eq!(c.title_font_scale, 1.3);
        assert_eq!(c.cpu_name, "Ryzen 7");
        assert_eq!(c.gpu_name, "RTX4070");
        assert_eq!(clean_name(&"x".repeat(80)).chars().count(), NAME_MAX);
    }

    #[test]
    fn spacing_and_hidden_parts_are_kept_in_range() {
        let c = Config::parse("widget_gap = 0
edge_left = 500
edge_right = 12
hidden_items = [\" cpu/popup.history \", \"cpu/popup.history\", \"\"]
").unwrap();
        assert_eq!((c.widget_gap, c.edge_left, c.edge_right), (0, EDGE_MAX, 12));
        assert_eq!(c.hidden_items, vec!["cpu/popup.history".to_string()]);
        let d = Config::default();
        assert_eq!((d.widget_gap, d.edge_left, d.edge_right), (12, 10, 6));
    }

    #[test]
    fn a_pause_ends_by_itself() {
        let now = crate::util::unix_now();
        let paused = |until: u64| Config { alerts_paused_until: until, ..Config::default() }.alerts_paused().is_some();
        assert!(paused(now + 600) && paused(now + 24 * 3600 - 60));
        assert!(!paused(0) && !paused(now.saturating_sub(5)));
        // the end shown is the one chosen, whatever the second
        let c = Config { alerts_paused_until: crate::alerts::Pause::Until(360).until(), ..Config::default() };
        assert_eq!(c.alerts_paused(), Some(crate::util::clock_text(360)));
        // a clock that ran far ahead when it was set
        assert!(!paused(now + 90 * 24 * 3600));
    }

    #[test]
    fn the_chosen_fans_are_kept() {
        let mut c = Config::default();
        let fan = |c: &Config| c.alerts.iter().find(|r| r.metric == crate::alerts::Metric::FanStopped).unwrap().fans.clone();
        c.alerts.iter_mut().find(|r| r.metric == crate::alerts::Metric::FanStopped).unwrap().fans = vec!["/lpc/fan/1".into()];
        let again = Config::parse(&toml::to_string(&c).unwrap()).unwrap();
        assert_eq!(fan(&again), ["/lpc/fan/1"]);
    }

    #[test]
    fn own_colours_are_cleaned_and_remembered() {
        assert_eq!(clean_color(" #3fa9f5 "), "#3FA9F5");
        assert_eq!(clean_color("blue"), "");
        let c = Config::parse("text_color = \"#ff0000\"
rx_color = \"nonsense\"
recent_colors = [\"#111111\", \"#111111\", \"x\", \"#222222\"]
").unwrap();
        assert_eq!(c.text_color, "#FF0000");
        assert!(c.rx_color.is_empty());
        assert_eq!(c.recent_colors, ["#111111", "#222222"]);
        let mut r = vec!["#111111".to_string()];
        remember_color(&mut r, "#AAAAAA", false);
        remember_color(&mut r, "#BBBBBB", true);
        assert_eq!(r, ["#BBBBBB", "#111111"]);
        for i in 0..10 {
            remember_color(&mut r, &format!("#00000{i}"), false);
        }
        assert_eq!(r.len(), RECENT_MAX);
    }
}
