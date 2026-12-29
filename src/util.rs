//! Small helpers: wide strings, registry reads, OS version, theme detection, logging.

use std::io::Write;
use windows::Win32::Foundation::{ERROR_FILE_NOT_FOUND, ERROR_SUCCESS};
use windows::Win32::System::Registry::{HKEY_CURRENT_USER, REG_SZ, RRF_RT_REG_DWORD, RRF_RT_REG_SZ, RegDeleteKeyValueW, RegDeleteTreeW, RegGetValueW, RegSetKeyValueW};
use windows::Win32::System::SystemInformation::OSVERSIONINFOW;
use windows::Wdk::System::SystemServices::RtlGetVersion;
use windows::core::PCWSTR;

pub const VERSION: &str = env!("CARGO_PKG_VERSION");

/// GIMBO_STATS_DEBUG_DUMP=<dir>: windows saved as pictures there and test states (screenshots).
/// Never with administrator rights: any program of the user can set the variable (HKCU), and
/// the folder can be redirected onto any file.
pub fn debug_dump() -> Option<std::ffi::OsString> {
    std::env::var_os("GIMBO_STATS_DEBUG_DUMP").filter(|_| !crate::admin::is_elevated())
}

/// The screenshot setup: a scratch settings home and a dump folder. Made-up values and automated
/// windows only there, never in the user's normal instance (a variable left behind alone is not it).
pub fn capture_setup() -> bool {
    std::env::var_os("GIMBO_STATS_HOME").is_some() && debug_dump().is_some()
}

/// Null-terminated UTF-16 buffer.
pub fn wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(std::iter::once(0)).collect()
}

/// Text for an XML attribute or element (task definitions, notifications).
pub fn xml_escape(s: &str) -> String {
    s.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;").replace('"', "&quot;")
}

pub fn pcwstr(buf: &[u16]) -> PCWSTR {
    PCWSTR::from_raw(buf.as_ptr())
}

pub fn reg_dword(root: windows::Win32::System::Registry::HKEY, subkey: &str, value: &str) -> Option<u32> {
    let k = wide(subkey);
    let v = wide(value);
    let mut data: u32 = 0;
    let mut size: u32 = 4;
    let r = unsafe {
        RegGetValueW(
            root,
            pcwstr(&k),
            pcwstr(&v),
            RRF_RT_REG_DWORD,
            None,
            Some(&mut data as *mut u32 as *mut _),
            Some(&mut size),
        )
    };
    if r == ERROR_SUCCESS { Some(data) } else { None }
}

/// A text value of a registry key.
pub fn reg_sz(root: windows::Win32::System::Registry::HKEY, subkey: &str, value: &str) -> Option<String> {
    let k = wide(subkey);
    let v = wide(value);
    let mut buf = [0u16; 1024];
    let mut size: u32 = (buf.len() * 2) as u32;
    let r = unsafe { RegGetValueW(root, pcwstr(&k), pcwstr(&v), RRF_RT_REG_SZ, None, Some(buf.as_mut_ptr() as *mut _), Some(&mut size)) };
    if r != ERROR_SUCCESS {
        return None;
    }
    let len = buf.iter().position(|&c| c == 0).unwrap_or(buf.len());
    Some(String::from_utf16_lossy(&buf[..len]))
}

/// Write the text `value` named `name` under HKCU\\`subkey` (made if missing).
pub fn set_reg_sz(subkey: &str, name: &str, value: &str) -> bool {
    let (k, n, v) = (wide(subkey), wide(name), wide(value));
    unsafe { RegSetKeyValueW(HKEY_CURRENT_USER, pcwstr(&k), pcwstr(&n), REG_SZ.0, Some(v.as_ptr() as *const _), (v.len() * 2) as u32) == ERROR_SUCCESS }
}

/// Remove the value `name` under HKCU\\`subkey`; already gone counts as done.
pub fn delete_reg_value(subkey: &str, name: &str) -> bool {
    let (k, n) = (wide(subkey), wide(name));
    let r = unsafe { RegDeleteKeyValueW(HKEY_CURRENT_USER, pcwstr(&k), pcwstr(&n)) };
    r == ERROR_SUCCESS || r == ERROR_FILE_NOT_FOUND
}

/// The program's file name (installed, and what an update brings).
pub const EXE: &str = "GimboStats.exe";

/// Remove HKCU\\`subkey` with everything below it.
pub fn delete_reg_tree(subkey: &str) {
    let k = wide(subkey);
    unsafe {
        let _ = RegDeleteTreeW(HKEY_CURRENT_USER, pcwstr(&k));
    }
}

/// Process creation flag: a console program runs without a window.
pub const CREATE_NO_WINDOW: u32 = 0x0800_0000;

/// Start `exe` with `args`, waiting until this process is gone (`--wait-pid`), detached from it.
pub fn spawn_after_me<S: AsRef<std::ffi::OsStr>>(exe: &std::path::Path, args: &[S]) -> std::io::Result<()> {
    use std::os::windows::process::CommandExt;
    const DETACHED_PROCESS: u32 = 0x0000_0008;
    let mut cmd = std::process::Command::new(exe);
    cmd.args(args).arg("--wait-pid").arg(std::process::id().to_string()).args(crate::admin::home_args());
    if let Some(dir) = exe.parent() {
        cmd.current_dir(dir);
    }
    cmd.creation_flags(DETACHED_PROCESS).spawn().map(drop)
}

pub fn windows_build() -> u32 {
    let mut info = OSVERSIONINFOW {
        dwOSVersionInfoSize: std::mem::size_of::<OSVERSIONINFOW>() as u32,
        ..Default::default()
    };
    unsafe {
        let _ = RtlGetVersion(&mut info);
    }
    info.dwBuildNumber
}

/// The window's DPI (per-monitor v2 comes from the manifest), None for an invalid window.
pub fn dpi_for_window(hwnd: windows::Win32::Foundation::HWND) -> Option<u32> {
    let d = unsafe { windows::Win32::UI::HiDpi::GetDpiForWindow(hwnd) };
    if d == 0 { None } else { Some(d) }
}

pub fn is_windows11() -> bool {
    windows_build() >= 22000
}

/// True when the system (taskbar) theme is light.
pub fn system_light_theme() -> bool {
    reg_dword(
        HKEY_CURRENT_USER,
        r"Software\Microsoft\Windows\CurrentVersion\Themes\Personalize",
        "SystemUsesLightTheme",
    ) == Some(1)
}

/// Settings and log live in %APPDATA%\GimboStats; `GIMBO_STATS_HOME` overrides it (tests use a
/// scratch directory and leave the real settings alone).
pub fn config_dir() -> std::path::PathBuf {
    if let Some(home) = std::env::var_os("GIMBO_STATS_HOME") {
        return std::path::PathBuf::from(home);
    }
    let base = std::env::var_os("APPDATA")
        .map(std::path::PathBuf::from)
        .unwrap_or_else(|| std::path::PathBuf::from("."));
    base.join("GimboStats")
}

/// A separate settings home (`GIMBO_STATS_HOME`) runs as its own instance: this tag goes into the
/// hidden window's title, the logon task's and the network trace's names. None normally.
pub fn instance_tag() -> Option<String> {
    Some(tag_of(&std::env::var_os("GIMBO_STATS_HOME")?))
}

/// The standard library may change this hash with a new compiler, and a logon task would be lost
/// under its old name: a test holds the values.
fn tag_of(home: &impl std::hash::Hash) -> String {
    use std::hash::Hasher;
    let mut h = std::collections::hash_map::DefaultHasher::new();
    home.hash(&mut h);
    format!("{:016x}", h.finish())
}

/// The single-instance mutex's tag: by folder, not by how it is written (the tag above stays as
/// it was, or an existing logon task would be lost); the usual folder named as a home is the
/// usual instance.
pub fn single_instance_tag() -> Option<String> {
    let home = home_key(std::path::Path::new(&std::env::var_os("GIMBO_STATS_HOME")?));
    if std::env::var_os("APPDATA").is_some_and(|a| home_key(&std::path::Path::new(&a).join("GimboStats")) == home) {
        return None;
    }
    Some(tag_of(&home))
}

/// One folder, one instance: `D:\Stats`, `d:\stats\` and `D:/Stats` are the same.
fn home_key(p: &std::path::Path) -> String {
    p.to_string_lossy().replace('/', "\\").trim_end_matches('\\').to_lowercase()
}

/// Title of the hidden window, which `--quit` looks for.
pub fn hidden_title() -> String {
    match instance_tag() {
        Some(tag) => format!("Gimbo Stats [{tag}]"),
        None => "Gimbo Stats".to_string(),
    }
}

pub fn log_path() -> std::path::PathBuf {
    config_dir().join("GimboStats.log")
}

/// Keeps the log small: past 1 MB it moves to GimboStats.log.old at start-up.
pub fn rotate_log() {
    let _user = crate::homedir::as_user();
    let path = log_path();
    if std::fs::metadata(&path).map(|m| m.len() > 1 << 20).unwrap_or(false) {
        let _ = std::fs::rename(&path, path.with_extension("log.old"));
    }
}

/// Local clock time in minutes after midnight.
pub fn local_minutes() -> u32 {
    now_stamp().1
}

/// "22:41" from minutes after midnight (any count of days wraps).
pub fn clock_text(minutes: u32) -> String {
    let m = minutes % (24 * 60);
    format!("{:02}:{:02}", m / 60, m % 60)
}

/// "2026-10-13 16:39:12" in local time.
pub fn local_timestamp() -> String {
    let t = unsafe { windows::Win32::System::SystemInformation::GetLocalTime() };
    format!("{:04}-{:02}-{:02} {:02}:{:02}:{:02}", t.wYear, t.wMonth, t.wDay, t.wHour, t.wMinute, t.wSecond)
}

pub fn log(msg: &str) {
    // for development only: a program that started this one with its output redirected and ended,
    // or does not read it, would bring the app down (`eprintln!` panics) or block it
    if cfg!(debug_assertions) {
        let _ = writeln!(std::io::stderr(), "{msg}");
    }
    // unit tests never touch the user's log
    if cfg!(test) {
        return;
    }
    // the app runs for weeks: look at the size now and then, not only at start
    static WRITES: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);
    if WRITES.fetch_add(1, std::sync::atomic::Ordering::Relaxed) % 200 == 199 {
        rotate_log();
    }
    let _user = crate::homedir::as_user();
    let dir = config_dir();
    let _ = std::fs::create_dir_all(&dir);
    // one write per line, one thread at a time, or lines of several threads run into each other
    static LOCK: std::sync::Mutex<()> = std::sync::Mutex::new(());
    let _guard = LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let line = format!("[{}] {msg}\n", local_timestamp());
    if let Ok(mut f) = std::fs::OpenOptions::new().create(true).append(true).open(log_path()) {
        let _ = f.write_all(line.as_bytes());
    }
}

#[macro_export]
macro_rules! log {
    ($($arg:tt)*) => { $crate::util::log(&format!($($arg)*)) };
}

/// "12.345" / "12,345": a whole number with thousands separators (dot where the decimal separator
/// is a comma).
pub fn format_int(v: u64) -> String {
    let digits = v.to_string();
    let sep = if crate::i18n::decimal_comma() { '.' } else { ',' };
    let mut out = String::with_capacity(digits.len() + digits.len() / 3);
    for (i, c) in digits.chars().enumerate() {
        if i > 0 && (digits.len() - i) % 3 == 0 {
            out.push(sep);
        }
        out.push(c);
    }
    out
}

/// `v` with `decimals` digits after the decimal separator of the UI language.
pub fn format_decimal(v: f64, decimals: usize) -> String {
    let s = format!("{v:.decimals$}");
    if crate::i18n::decimal_comma() { s.replace('.', ",") } else { s }
}

/// "12 KB/s" / "1.5 MB/s" (German "1,5 MB/s"): unit and decimal separator follow the UI language.
pub fn format_bytes_rate(bps: f64) -> String {
    let b = bps.max(0.0);
    let ps = crate::i18n::t("units.per_second");
    const K: f64 = 1024.0;
    // the next unit from 1000 on (as Task Manager does): "999,9 MB/s" is the widest common value
    // (the strip widget keeps room for it)
    if b < 999.5 {
        format!("{} B{ps}", format_decimal(b, 0))
    } else if b < 999.5 * K {
        format!("{} KB{ps}", format_decimal(b / K, 0))
    } else if b < 999.95 * K * K {
        format!("{} MB{ps}", format_decimal(b / K / K, 1))
    } else {
        format!("{} GB{ps}", format_decimal(b / K / K / K, 2))
    }
}

/// A rate in bytes per second as bits, the way line speeds are given: "554 Mbit/s",
/// "12,5 Mbit/s", "1,05 Gbit/s", "850 kbit/s" (decimal units; separator by language).
pub fn format_bits_rate(bytes_per_s: f64) -> String {
    let b = bytes_per_s.max(0.0) * 8.0;
    // the unit after rounding: never "1000 kbit/s" or "1000 Mbit/s"
    if b < 999.5e3 {
        format!("{} kbit/s", format_decimal(b / 1e3, 0))
    } else if b < 999.5e6 {
        let m = b / 1e6;
        format!("{} Mbit/s", format_decimal(m, if m < 99.95 { 1 } else { 0 }))
    } else {
        format!("{} Gbit/s", format_decimal(b / 1e9, 2))
    }
}

pub fn format_bytes(b: u64) -> String {
    bytes_in(b, 1024.0)
}

/// Data volume as providers count it (1 GB = 10^9 bytes), so the statistics match the data cap.
pub fn format_volume(b: u64) -> String {
    bytes_in(b, 1000.0)
}

fn bytes_in(b: u64, k: f64) -> String {
    let f = b as f64;
    // the unit after rounding: 999.6 KB is "1 MB", not "1000 KB"
    if f / k < k - 0.5 {
        format!("{} KB", format_decimal(f / k, 0))
    } else if f / k / k < k - 0.5 {
        format!("{} MB", format_decimal(f / k / k, 0))
    } else if f / k / k / k < k - 0.05 {
        format!("{} GB", format_decimal(f / k / k / k, 1))
    } else {
        format!("{} TB", format_decimal(f / k / k / k / k, 2))
    }
}

/// A window's normal (not minimised or maximised) place: x, y, width, height in pixels.
pub fn window_rect(hwnd: windows::Win32::Foundation::HWND) -> Vec<i32> {
    use windows::Win32::UI::WindowsAndMessaging::{GetWindowPlacement, GetWindowRect, IsIconic, IsZoomed, WINDOWPLACEMENT};
    unsafe {
        let mut r = windows::Win32::Foundation::RECT::default();
        if IsIconic(hwnd).as_bool() || IsZoomed(hwnd).as_bool() {
            // the placement's rectangle is in work-area coordinates: close enough, it is only a
            // starting point
            let mut wp = WINDOWPLACEMENT { length: std::mem::size_of::<WINDOWPLACEMENT>() as u32, ..Default::default() };
            if GetWindowPlacement(hwnd, &mut wp).is_err() {
                return Vec::new();
            }
            r = wp.rcNormalPosition;
        } else if GetWindowRect(hwnd, &mut r).is_err() {
            return Vec::new();
        }
        vec![r.left, r.top, r.right - r.left, r.bottom - r.top]
    }
}

/// Put a window back where `saved` says (from `window_rect`), at least `min_w` x `min_h` pixels,
/// shrunk to the work area of the screen it lands on. False when there is nothing saved or that
/// place is on no screen any more (a monitor unplugged), or for screenshots (debug dump).
/// `min_dip`: the smallest size in DIP, scaled with the monitor the window goes to.
pub fn place_saved(hwnd: windows::Win32::Foundation::HWND, saved: &[i32], min_dip: (i32, i32)) -> bool {
    use windows::Win32::Foundation::RECT;
    use windows::Win32::Graphics::Gdi::{GetMonitorInfoW, MONITOR_DEFAULTTONULL, MONITORINFO, MonitorFromRect};
    use windows::Win32::UI::WindowsAndMessaging::{SWP_NOACTIVATE, SWP_NOZORDER, SetWindowPos};
    let [x, y, w, h, ..] = saved else { return false };
    if *w <= 0 || *h <= 0 || crate::util::debug_dump().is_some() {
        return false;
    }
    unsafe {
        // the title bar must be on a screen to grab the window again
        let title = RECT { left: *x, top: *y, right: x + w, bottom: y + 30 };
        let mon = MonitorFromRect(&title, MONITOR_DEFAULTTONULL);
        if mon.is_invalid() {
            return false;
        }
        let mut mi = MONITORINFO { cbSize: std::mem::size_of::<MONITORINFO>() as u32, ..Default::default() };
        if !GetMonitorInfoW(mon, &mut mi).as_bool() {
            return false;
        }
        let work = mi.rcWork;
        // the scale of the monitor it goes to (it is still on the one it was created on)
        let (mut dx, mut dy) = (96u32, 96u32);
        let _ = windows::Win32::UI::HiDpi::GetDpiForMonitor(mon, windows::Win32::UI::HiDpi::MDT_EFFECTIVE_DPI, &mut dx, &mut dy);
        let (min_w, min_h) = (min_dip.0 * dx as i32 / 96, min_dip.1 * dy as i32 / 96);
        let w = (*w).max(min_w).min(work.right - work.left);
        let h = (*h).max(min_h).min(work.bottom - work.top);
        let x = (*x).clamp(work.left, work.right - w);
        let y = (*y).clamp(work.top, work.bottom - h);
        let ok = SetWindowPos(hwnd, None, x, y, w, h, SWP_NOZORDER | SWP_NOACTIVATE).is_ok();
        // moved onto a monitor of another scale, WM_DPICHANGED applied Windows' rescaled size: set
        // the saved size again
        if ok {
            let _ = SetWindowPos(hwnd, None, x, y, w, h, SWP_NOZORDER | SWP_NOACTIVATE);
        }
        ok
    }
}

/// Share of the screen height a window takes at most when it sizes itself (the first opening,
/// without a size of the user's): a long page scrolls instead of filling the screen.
pub const AUTO_HEIGHT_SHARE: f32 = 0.7;

/// Make a window as tall as its page: `want` = client height the page needs, `client_h` = the
/// client height now. Never taller than `AUTO_HEIGHT_SHARE` of the work area of its screen (the
/// page scrolls then); `grow_only` keeps a taller window as it is, `centre` centres it
/// vertically, else its top stays where it is unless the bottom would leave the screen.
pub fn fit_height(hwnd: windows::Win32::Foundation::HWND, want: i32, client_h: i32, grow_only: bool, centre: bool) {
    use windows::Win32::Foundation::RECT;
    use windows::Win32::Graphics::Gdi::{GetMonitorInfoW, MONITOR_DEFAULTTONEAREST, MONITORINFO, MonitorFromWindow};
    use windows::Win32::UI::WindowsAndMessaging::{GetWindowRect, SWP_NOACTIVATE, SWP_NOZORDER, SetWindowPos};
    unsafe {
        let mut win = RECT::default();
        if GetWindowRect(hwnd, &mut win).is_err() {
            return;
        }
        let mut mi = MONITORINFO { cbSize: std::mem::size_of::<MONITORINFO>() as u32, ..Default::default() };
        if !GetMonitorInfoW(MonitorFromWindow(hwnd, MONITOR_DEFAULTTONEAREST), &mut mi).as_bool() {
            return;
        }
        let work = mi.rcWork;
        let now = win.bottom - win.top;
        let frame = now - client_h;
        let most = ((work.bottom - work.top) as f32 * AUTO_HEIGHT_SHARE) as i32;
        let mut h = (want + frame).min(most);
        if grow_only {
            h = h.max(now);
        }
        let y = if centre { work.top + (work.bottom - work.top - h) / 2 } else { win.top.min(work.bottom - h).max(work.top) };
        if h == now && y == win.top {
            return;
        }
        let _ = SetWindowPos(hwnd, None, win.left, y, win.right - win.left, h, SWP_NOZORDER | SWP_NOACTIVATE);
    }
}

/// When a window fits its height to its page: only when it opens without a size of the user's
/// (first time, or the saved place left the screens), and no taller than `AUTO_HEIGHT_SHARE` of the
/// screen. A size the user gave it, or a maximised window, is left alone.
#[derive(Default)]
pub struct AutoHeight {
    /// a fit is due: Some(grow_only)
    pending: Option<bool>,
    /// the first fit centres the window (it had no saved place)
    centre: bool,
    user_sized: bool,
}

impl AutoHeight {
    /// The window opens; `own_size` = it took the place and size the user left it at.
    pub fn opened(&mut self, own_size: bool) {
        self.pending = (!own_size).then_some(false);
        self.centre = !own_size;
        self.user_sized = own_size;
    }

    /// The text size changed: a window that sized itself fits again (one the user sized keeps
    /// its height).
    pub fn refit(&mut self) {
        if !self.user_sized {
            self.pending = Some(false);
        }
    }

    /// Opened with larger text than it was closed with: as tall as the page, never lower than
    /// the user left it.
    pub fn grow(&mut self) {
        self.pending = Some(true);
    }

    /// WM_SIZING: the user drags the frame.
    pub fn user_sized(&mut self) {
        self.user_sized = true;
        self.pending = None;
    }

    /// After a layout: apply a due fit for a page of `want` pixels (client height now `client_h`).
    pub fn apply(&mut self, hwnd: windows::Win32::Foundation::HWND, want: i32, client_h: i32) {
        let Some(grow) = self.pending.take() else { return };
        let centre = std::mem::take(&mut self.centre);
        if unsafe { windows::Win32::UI::WindowsAndMessaging::IsZoomed(hwnd).as_bool() } {
            return;
        }
        fit_height(hwnd, want, client_h, grow, centre);
    }
}

/// Local day and minute of the day when Gimbo Stats started (the first call; main makes it early).
pub fn start_stamp() -> (crate::traffic::Day, u32) {
    static STAMP: std::sync::OnceLock<(crate::traffic::Day, u32)> = std::sync::OnceLock::new();
    *STAMP.get_or_init(now_stamp)
}

/// Seconds since 1970.
pub fn unix_now() -> u64 {
    std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_secs())
}

/// Local day and minute of the day now.
pub fn now_stamp() -> (crate::traffic::Day, u32) {
    let (day, h, m) = crate::traffic::now_local();
    (day, h * 60 + m)
}

/// When the running figures began: "14:05" today, "04.12.2026 14:05" on an earlier day.
pub fn start_text() -> String {
    stamp_text(start_stamp())
}

/// A stamp of `now_stamp` as "14:05" today, "04.12.2026 14:05" on an earlier day.
pub fn stamp_text((day, minute): (crate::traffic::Day, u32)) -> String {
    if day == crate::traffic::now_local().0 {
        clock_text(minute)
    } else {
        format!("{} {}", crate::traffic::date_text(day), clock_text(minute))
    }
}

/// "2 h 05 min" / "2 sa 05 dk", "45 min" / "45 dk".
pub fn format_duration(secs: u32) -> String {
    let h = secs / 3600;
    let m = (secs % 3600) / 60;
    if h > 0 {
        crate::i18n::tf("units.hours_minutes", &[("h", &h.to_string()), ("m", &format!("{m:02}"))])
    } else {
        crate::i18n::tf("units.minutes", &[("m", &m.to_string())])
    }
}

pub const RUN_KEY: &str = r"Software\Microsoft\Windows\CurrentVersion\Run";
const RUN_VALUE: &str = "GimboStats";

/// True when the HKCU Run entry for Gimbo Stats exists (whichever copy it starts).
pub fn run_entry_exists() -> bool {
    run_entry_target().is_some()
}

/// The program the HKCU Run entry starts (without its quotes).
pub fn run_entry_target() -> Option<String> {
    let s = reg_sz(HKEY_CURRENT_USER, RUN_KEY, RUN_VALUE)?;
    Some(s.trim().trim_matches('"').to_string())
}

/// Start `exe` (None: this copy) with the user's Windows sign-in (HKCU Run), or stop doing so.
/// `admin::set_autostart` decides between this and the logon task of the administrator option.
pub fn set_run_entry(exe: Option<&std::path::Path>, enable: bool) -> bool {
    if enable {
        let current = std::env::current_exe();
        let Some(exe) = exe.or(current.as_deref().ok()) else { return false };
        set_reg_sz(RUN_KEY, RUN_VALUE, &format!("\"{}\"", exe.display()))
    } else {
        delete_reg_value(RUN_KEY, RUN_VALUE)
    }
}

/// "18.85 GB" / "512 MB": two decimals for gigabytes.
pub fn format_size(b: u64) -> String {
    let f = b as f64;
    const K: f64 = 1024.0;
    // the unit by the rounded figure: 1023.6 MB is "1,00 GB", not "1024 MB"
    if f < 1023.5 * K * K {
        format!("{} MB", format_decimal(f / K / K, 0))
    } else if f < 1023.995 * K * K * K {
        format!("{} GB", format_decimal(f / K / K / K, 2))
    } else {
        format!("{} TB", format_decimal(f / K / K / K / K, 2))
    }
}

/// Windows accent colour (DWM colorization), if available.
pub fn system_accent_color() -> Option<crate::canvas::Color> {
    let mut argb: u32 = 0;
    let mut opaque = windows::Win32::Foundation::BOOL(0);
    unsafe { windows::Win32::Graphics::Dwm::DwmGetColorizationColor(&mut argb, &mut opaque).ok()? };
    Some(crate::canvas::Color::rgb((argb >> 16) as u8, (argb >> 8) as u8, argb as u8))
}

pub fn get_clipboard() -> Option<String> {
    use windows::Win32::Foundation::{HGLOBAL, HWND};
    use windows::Win32::System::DataExchange::{CloseClipboard, GetClipboardData, OpenClipboard};
    use windows::Win32::System::Memory::{GlobalLock, GlobalSize, GlobalUnlock};
    const CF_UNICODETEXT: u32 = 13;
    unsafe {
        OpenClipboard(HWND::default()).ok()?;
        let mut out = None;
        if let Ok(h) = GetClipboardData(CF_UNICODETEXT) {
            let g = HGLOBAL(h.0);
            let p = GlobalLock(g) as *const u16;
            if !p.is_null() {
                // up to the terminating zero, never past the block
                let max = GlobalSize(g) / 2;
                let len = (0..max).find(|i| *p.add(*i) == 0).unwrap_or(max);
                out = Some(String::from_utf16_lossy(std::slice::from_raw_parts(p, len)));
                let _ = GlobalUnlock(g);
            }
        }
        let _ = CloseClipboard();
        out
    }
}

pub fn set_clipboard(text: &str) -> bool {
    use windows::Win32::Foundation::{GlobalFree, HANDLE, HGLOBAL, HWND};
    use windows::Win32::System::DataExchange::{CloseClipboard, EmptyClipboard, OpenClipboard, SetClipboardData};
    use windows::Win32::System::Memory::{GlobalAlloc, GlobalLock, GlobalUnlock, GMEM_MOVEABLE};
    const CF_UNICODETEXT: u32 = 13;
    let wide = wide(text);
    unsafe {
        if OpenClipboard(HWND::default()).is_err() {
            return false;
        }
        let mut ok = false;
        if EmptyClipboard().is_ok() {
            if let Ok(h) = GlobalAlloc(GMEM_MOVEABLE, wide.len() * 2) {
                let p = GlobalLock(h) as *mut u16;
                if !p.is_null() {
                    std::ptr::copy_nonoverlapping(wide.as_ptr(), p, wide.len());
                    let _ = GlobalUnlock(h);
                    ok = SetClipboardData(CF_UNICODETEXT, HANDLE(h.0)).is_ok();
                }
                if !ok {
                    let _ = GlobalFree(HGLOBAL(h.0));
                }
            }
        }
        let _ = CloseClipboard();
        ok
    }
}

/// The state of a background job (app update, library update) and the settings window that shows
/// it, repainted at every change.
pub struct Job<S> {
    state: std::sync::Mutex<S>,
    window: std::sync::atomic::AtomicIsize,
    thread: &'static str,
}

impl<S: Clone + Send + 'static> Job<S> {
    pub const fn new(idle: S, thread: &'static str) -> Job<S> {
        Job { state: std::sync::Mutex::new(idle), window: std::sync::atomic::AtomicIsize::new(0), thread }
    }

    pub fn get(&self) -> S {
        self.state.lock().unwrap_or_else(|e| e.into_inner()).clone()
    }

    pub fn set(&self, s: S) {
        *self.state.lock().unwrap_or_else(|e| e.into_inner()) = s;
        let h = self.window.load(std::sync::atomic::Ordering::Relaxed);
        if h != 0 {
            unsafe {
                let _ = windows::Win32::Graphics::Gdi::InvalidateRect(windows::Win32::Foundation::HWND(h as _), None, false);
            }
        }
    }

    pub fn set_window(&self, hwnd: windows::Win32::Foundation::HWND) {
        self.window.store(hwnd.0 as isize, std::sync::atomic::Ordering::Relaxed);
    }

    /// Runs `f` on the job's thread; `failed` when no thread could be made.
    pub fn spawn(&self, f: impl FnOnce() + Send + 'static, failed: S) {
        if std::thread::Builder::new().name(self.thread.into()).spawn(f).is_err() {
            self.set(failed);
        }
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn one_folder_written_two_ways_is_one_instance() {
        let key = |p: &str| super::home_key(std::path::Path::new(p));
        assert_eq!(key(r"D:\Stats"), key(r"d:\stats\"));
        assert_eq!(key(r"D:\Stats"), key("D:/Stats/"));
        assert_ne!(key(r"D:\Stats"), key(r"D:\Stats2"));
    }

    use super::*;

    #[test]
    fn the_name_of_an_own_home_stays_the_same() {
        assert_eq!((tag_of(&std::ffi::OsString::from(r"D:\Stats")), tag_of(&r"d:\stats".to_string())), ("5692e6be9a8e41af".into(), "dcb49c98f0fbadde".into()));
    }

    #[test]
    fn sizes_pick_the_unit_after_rounding() {
        const M: u64 = 1024 * 1024;
        assert!(format_size(500 * M).ends_with(" MB"));
        assert!(format_size(1023 * M + M * 6 / 10).ends_with(" GB"));
        assert!(format_size(1024 * 1024 * M - M).ends_with(" TB"));
    }

    #[test]
    fn units_follow_the_language() {
        crate::i18n::set_language("de");
        assert_eq!(format_bytes_rate(1536.0 * 1024.0), "1,5 MB/s");
        assert_eq!(format_bytes_rate(12.0 * 1024.0), "12 KB/s");
        assert_eq!(format_bytes(3 * 1024 * 1024 * 1024 / 2), "1,5 GB");
        // the unit is picked after rounding: never "1000 KB" or "1024 MB"
        assert_eq!(format_volume(999_600), "1 MB");
        assert_eq!(format_volume(999_400), "999 KB");
        assert_eq!(format_volume(999_960_000_000), "1,00 TB");
        assert_eq!(format_bytes(1_073_217_536), "1,0 GB");
        assert_eq!(format_duration(2 * 3600 + 5 * 60), "2 Std. 05 Min.");
        assert_eq!(format_duration(45 * 60), "45 Min.");
        crate::i18n::set_language("en");
        assert_eq!(format_bytes_rate(1536.0 * 1024.0), "1.5 MB/s");
        assert_eq!(format_duration(45 * 60), "45 min");
        // never four digits before the separator: 1000 MB/s and more are GB/s
        assert_eq!(format_bytes_rate(999.9 * 1024.0 * 1024.0), "999.9 MB/s");
        assert_eq!(format_bytes_rate(1010.0 * 1024.0 * 1024.0), "0.99 GB/s");
        assert_eq!(format_bytes_rate(1010.0 * 1024.0), "1.0 MB/s");
        assert_eq!(format_bytes_rate(1010.0), "1 KB/s");
        assert_eq!(format_bits_rate(999.7e6 / 8.0), "1.00 Gbit/s");
        assert_eq!(format_bits_rate(999.6e3 / 8.0), "1.0 Mbit/s");
        assert_eq!(format_bits_rate(99.97e6 / 8.0), "100 Mbit/s");
        assert_eq!(format_bits_rate(12.5e6 / 8.0), "12.5 Mbit/s");
    }
}

/// A dark or light window title bar to match the content (DWMWA_USE_IMMERSIVE_DARK_MODE).
pub fn title_bar(hwnd: windows::Win32::Foundation::HWND, light: bool) {
    let dark: i32 = if light { 0 } else { 1 };
    unsafe {
        let _ = windows::Win32::Graphics::Dwm::DwmSetWindowAttribute(hwnd, windows::Win32::Graphics::Dwm::DWMWINDOWATTRIBUTE(20), &dark as *const _ as *const _, 4);
    }
}
