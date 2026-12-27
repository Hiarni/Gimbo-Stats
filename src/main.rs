#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
//! Gimbo Stats: system resource widgets in the Windows taskbar, in the style of macOS Stats.
//! Based on winstats by Oleksandr Zhabotynskyi (MIT).
//!
//! Threads: the UI thread owns every window (the strip inside the taskbar, the popups, the
//! menu) and only draws; the collector thread (`collector.rs`) does all measuring; the ping
//! thread probes latency only when the user configured a host and the network popup is open.

mod admin;
mod anim;
mod canvas;
mod changelog;
mod cli;
mod collector;
mod config;
mod dwtext;
mod i18n;
mod install;
mod lhm;
mod metrics;
mod migrate;
mod alerts;
mod backdrop;
mod pack;
mod popup;
mod sensorhost;
mod settings;
mod procicon;
mod taskbar;
mod taskbar_uia;
mod toast;
mod traffic;
mod update;
mod drivewin;
mod pagewin;
mod scrollbar;
mod trafficwin;
mod extip;
mod util;
mod widgets;
mod winnotify;

use canvas::{Canvas, Color, WHITE};
use collector::{Cmd, Collector};
use config::Config;
use i18n::t;
use metrics::MetricsData;
use popup::Popup;
use std::cell::RefCell;
use taskbar::Taskbar;
use util::{pcwstr, wide};
use widgets::{ColorMode, Kind, Theme, Widget};
use windows::Win32::Foundation::*;
use windows::Win32::Graphics::Gdi::{BeginPaint, EndPaint, GetMonitorInfoW, MonitorFromWindow, ScreenToClient, MONITORINFO, MONITOR_DEFAULTTONEAREST, PAINTSTRUCT};
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::System::Threading::CreateMutexW;
use windows::Win32::UI::Input::KeyboardAndMouse::{GetCapture, ReleaseCapture, SetCapture, TrackMouseEvent, TME_LEAVE, TRACKMOUSEEVENT, VK_ESCAPE};
use windows::Win32::UI::Shell::ShellExecuteW;
use windows::Win32::UI::Shell::{SHQueryUserNotificationState, QUNS_BUSY, QUNS_PRESENTATION_MODE, QUNS_QUIET_TIME, QUNS_RUNNING_D3D_FULL_SCREEN};
use windows::Win32::UI::WindowsAndMessaging::*;
use windows::core::PCWSTR;

/// lives in the UI.Controls feature of the windows crate
const WM_MOUSELEAVE: u32 = 0x02A3;
/// WM_POWERBROADCAST events
const PBT_APMSUSPEND: usize = 0x0004;
const PBT_APMRESUMEAUTOMATIC: usize = 0x0012;
const WM_DWMCOLORIZATIONCOLORCHANGED: u32 = 0x0320;

/// floating mode: re-assert the strip above the taskbar (Explorer raises the taskbar over other
/// topmost windows whenever it is activated, e.g. when the Start menu opens)
const TIMER_ZORDER: usize = 2;
/// floating mode: short burst of z-order checks (every 16 ms) right after a shell event, because
/// Explorer raises the taskbar a few milliseconds *after* the events it emits
const TIMER_ZBURST: usize = 3;
const ZBURST_TICKS: u32 = 14;
/// no sample arrived for a while (collector stuck or suspended): the strip still gets
/// re-attached after an Explorer restart
const TIMER_WATCH: usize = 5;
const WATCH_MS: u32 = 5000;
/// animations: strip redraws while values glide to a new sample
const TIMER_GLIDE: usize = 13;
/// a sample arrived while the app was busy (a modal loop inside a handler): take it shortly
const TIMER_DATA_RETRY: usize = 15;
/// woken while the app was busy: the collector is told shortly (it would sleep on for good)
const TIMER_RESUME_RETRY: usize = 16;
/// network changes arrive in bursts (a VPN, WSL, a wobbly adapter): handled once they settle
const TIMER_NET_SETTLE: usize = 17;
static NET_SETTLING: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
/// auto mode, floating because the taskbar refused the strip: how often embedding is retried
const EMBED_RETRY: std::time::Duration = std::time::Duration::from_secs(60);

const MENU_EXIT: usize = 1;
/// open the traffic statistics window
const MENU_TRAFFIC: usize = 4;
/// open the settings at the widget list
const MENU_WIDGETS: usize = 5;
/// open the drives window
const MENU_DRIVES: usize = 6;
/// install the version the update check found
const MENU_UPDATE: usize = 7;
const MENU_SETTINGS: usize = 8;
/// posted by `GimboStats.exe --settings` to a running instance
pub const WM_APP_OPEN_SETTINGS: u32 = WM_APP + 5;
/// the external IP arrived (posted from the fetch thread)
const WM_APP_EXTIP: u32 = WM_APP + 7;
/// `--settings` when no instance was running: open the window once started
pub static OPEN_SETTINGS_AT_START: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

/// Class names of our windows (also checked by the full-screen detection).
const CLASS_HIDDEN: &str = "GimboStatsHidden";
const CLASS_BAR: &str = "GimboStatsBar";
const CLASS_POPUP: &str = "GimboStatsPopup";
pub(crate) const CLASS_SHADOW: &str = "GimboStatsShadow";
const CLASS_TOAST: &str = "GimboStatsToast";
const CLASS_SETTINGS: &str = "GimboStatsSettings";
const CLASS_TRAFFIC: &str = "GimboStatsTraffic";
const CLASS_DRIVES: &str = "GimboStatsDrives";

struct App {
    /// "config.toml does not parse": text key and error, shown when no game or card is in the way
    broken_notice: Option<(&'static str, String)>,
    /// first start without a first sample: the widgets this machine cannot feed go with the
    /// first one that comes
    unfed_pending: bool,
    cfg: Config,
    hidden: HWND,
    bar: HWND,
    taskbar: Option<Taskbar>,
    collector: Option<Collector>,
    /// the newest snapshot from the collector
    metrics: MetricsData,
    canvas: Canvas,
    widgets: Vec<Box<dyn Widget>>,
    /// placed widgets: (index, kind, main-axis start, main-axis end, cross-axis start,
    /// cross-axis end) in bar coords; the main axis runs along the strip (y on a vertical taskbar)
    layout: Vec<(usize, Kind, i32, i32, i32, i32)>,
    /// mouse-drag reordering state
    drag: Option<Drag>,
    /// floating mode: the strip is a top-level window over the taskbar instead of a child
    floating: bool,
    /// floating mode: remaining burst checks
    zburst: u32,
    popup: Popup,
    /// ICMP probe for the latency rows of the network popup (only with a configured host)
    ping: metrics::ping::Ping,
    /// what the collector was last told about the popup (detail collection on / off)
    details: bool,
    /// the popup the sensor helper was last told about
    helper_popup: (Option<widgets::Kind>, bool),
    /// last logged layout (widget kinds and widths), to log only changes
    layout_sig: String,
    /// floating mode: the strip is hidden while a full-screen game or presentation runs
    fullscreen_hidden: bool,
    /// the window it is hidden for; None: not looked for yet
    fullscreen_by: Option<HWND>,
    /// it is in front as well (not only left open beside the work on another monitor)
    fullscreen_front: bool,
    wm_taskbar_created: u32,
    /// RegisterShellHookWindow notifications (windows created / destroyed: task buttons change)
    wm_shellhook: u32,
    ticks: u64,
    /// Sample count for the opt-in, isolated documentation capture workflow.
    debug_samples: u64,
    /// when the last sample arrived, for the watchdog timer
    last_data: std::time::Instant,
    /// Windows 11: where Explorer's own taskbar items are (UI Automation, its own thread)
    items: Option<taskbar_uia::Watcher>,
    /// the taskbar window the watcher reads
    items_tray: HWND,
    /// last logged fit (shown widgets / span), to log only changes
    fit_sig: String,
    /// floating mode: WinEvent hooks on the taskbar's thread (unhooked when embedding again)
    hooks: Vec<windows::Win32::UI::Accessibility::HWINEVENTHOOK>,
    /// floating because Explorer refused the strip as a child window (mode "auto"); embedding is
    /// tried again every EMBED_RETRY
    auto_floating: bool,
    /// consecutive SetParent refusals
    attach_failures: u32,
    embed_probe_at: std::time::Instant,
    /// threshold notifications: rule timers and the card that shows them
    alerts: alerts::Alerts,
    /// when the rules last advanced (the time a sample covers)
    alerts_at: std::time::Instant,
    /// last try of a save that failed: tried again every 30 s, whatever the interval
    save_retry_at: std::time::Instant,
    /// a drag in the settings changed the config without writing it yet (see `apply_settings`)
    unsaved_drag: bool,
    toast: toast::Toast,
    /// what a click on the own card now showing does (given with every notification, so a
    /// card never inherits the target of an earlier one)
    toast_click: ClickAction,
    /// the version this one replaced, for a card after the first start
    updated_from: Option<String>,
    /// the version being installed automatically: a failure is told once
    auto_update: Option<String>,
    /// what the collector was last told about sampling processes for an alert
    watching_processes: bool,
    /// notifications shown by Windows (Settings > Notifications): what a click on each does,
    /// by id; the notification objects stay alive so a click from the notification centre arrives
    notified: Vec<(u32, ClickAction, windows::UI::Notifications::ToastNotification)>,
    notify_seq: u32,
    settings: settings::Settings,
    /// the traffic statistics window
    traffic: trafficwin::TrafficWin,
    /// the drives window (SMART)
    drives: drivewin::DriveWin,
    /// animations: the strip's values gliding to the newest sample
    glider: Option<anim::Glider>,
    /// the widget under the pointer (index into `widgets`), drawn with a soft highlight
    hover: Option<usize>,
    /// WM_MOUSELEAVE requested for the strip
    hover_tracked: bool,
    /// Settings > Taskbar > "Show on all taskbars": the strips on the other displays' taskbars.
    /// Each is swapped into the fields above while it is drawn or handles the mouse (`with_strip`)
    others: Vec<Strip>,
    /// which of `others` is swapped in right now (None: the main strip)
    strip_index: Option<usize>,
    /// the menu was opened from this strip of `others`
    menu_strip: Option<usize>,
    /// the taskbar the open popup belongs to (its monitor's DPI scales the popup)
    popup_tray: HWND,
}

/// A strip on the taskbar of another display: the per-taskbar part of `App`. It reads the same
/// samples and draws the same widgets; dragging widgets works on the main strip only.
struct Strip {
    taskbar: Option<Taskbar>,
    bar: HWND,
    canvas: Canvas,
    layout: Vec<(usize, Kind, i32, i32, i32, i32)>,
    drag: Option<Drag>,
    items: Option<taskbar_uia::Watcher>,
    items_tray: HWND,
    fit_sig: String,
    layout_sig: String,
    hover: Option<usize>,
    hover_tracked: bool,
    fullscreen_hidden: bool,
    /// the window it is hidden for; None: not looked for yet
    fullscreen_by: Option<HWND>,
    /// it is in front as well (not only left open beside the work on another monitor)
    fullscreen_front: bool,
    auto_floating: bool,
    attach_failures: u32,
    embed_probe_at: std::time::Instant,
}

impl Strip {
    fn new(taskbar: Taskbar) -> Strip {
        Strip {
            taskbar: Some(taskbar),
            bar: HWND::default(),
            canvas: Canvas::new(),
            layout: Vec::new(),
            drag: None,
            items: None,
            items_tray: HWND::default(),
            fit_sig: String::new(),
            layout_sig: String::new(),
            hover: None,
            hover_tracked: false,
            fullscreen_hidden: false,
            fullscreen_by: None,
            fullscreen_front: false,
            auto_floating: false,
            attach_failures: 0,
            embed_probe_at: std::time::Instant::now(),
        }
    }

    fn tray(&self) -> HWND {
        self.taskbar.as_ref().map(|t| t.tray).unwrap_or_default()
    }

    /// Takes the strip off its taskbar.
    fn destroy(self) {
        unsafe {
            if IsWindow(self.bar).as_bool() {
                let _ = DestroyWindow(self.bar);
            }
        }
        if let Some(tb) = self.taskbar.as_ref().filter(|t| t.alive()) {
            tb.restore();
        }
    }
}

/// Where the foreground window is, seen from the taskbar's monitor.
#[derive(Clone, Copy, PartialEq)]
enum Front {
    /// it covers the whole monitor, taskbar included
    Covers,
    /// there, but not full screen: the taskbar is back too
    Beside,
    /// on another monitor, the desktop (one window over all of them), or none for a moment
    Elsewhere,
}

/// `covers`: it is full screen there; `nothing`: no window to speak of (none, the desktop, the
/// task view, or an invisible one, the owner of an open menu, whose place says nothing);
/// `other_monitor`.
fn front_of(covers: bool, nothing: bool, other_monitor: bool) -> Front {
    if covers {
        Front::Covers
    } else if nothing || other_monitor {
        Front::Elsewhere
    } else {
        Front::Beside
    }
}

/// The strip is hidden: something full screen is in front, or still fills the taskbar's monitor
/// (`last_seen`: the window that hid the strip, with nothing over it) while the user works on
/// another one.
fn full_screen_there(front: Front, last_seen: bool) -> bool {
    front == Front::Covers || (front == Front::Elsewhere && last_seen)
}

/// The full-screen window is what the user looks at (notifications wait): in front, or with only
/// the task view or Alt+Tab over it for a moment.
fn holds_front(front: Front, there: bool, task_view: bool) -> bool {
    front == Front::Covers || (there && task_view)
}

/// A full-screen Direct3D game or a presentation is in front: the shell says so, or the
/// foreground window (not ours, not the desktop) covers the whole monitor of the taskbar
/// (`tray`), taskbar included. Full screen on another monitor leaves the strip alone. `last`:
/// the window that hid the strip, kept here (None: a new strip, which looks once for a video
/// already running). Returns (hide the strip, it is in front as well).
fn fullscreen_active(own: HWND, tray: HWND, last: &mut Option<HWND>) -> (bool, bool) {
    unsafe {
        if let Ok(s) = SHQueryUserNotificationState() {
            // a presentation is shown everywhere; a game is checked by its window below (the
            // shell's flag is system-wide, and a game on another monitor leaves the strip alone)
            if s == QUNS_PRESENTATION_MODE {
                return (true, true);
            }
        }
        let screen = (!tray.0.is_null()).then(|| MonitorFromWindow(tray, MONITOR_DEFAULTTONEAREST));
        let last = last.get_or_insert_with(|| screen.map_or(HWND::default(), |s| full_screen_window(own, s)));
        let fg = GetForegroundWindow();
        let class = window_class(fg);
        let front = front_of(
            covers_monitor(fg, own, screen),
            fg.0.is_null() || !IsWindowVisible(fg).as_bool() || see_through(&class),
            screen.is_some_and(|s| MonitorFromWindow(fg, MONITOR_DEFAULTTONEAREST) != s),
        );
        let covers = covers_monitor(*last, own, screen);
        let there = full_screen_there(front, covers && nothing_over(*last));
        // Start or search in front for a moment (topmost windows of the shell, some of
        // them over the whole monitor) do not make it forget the video behind them
        if front == Front::Covers && !(covers && GetWindowLongW(fg, GWL_EXSTYLE) as u32 & WS_EX_TOPMOST.0 != 0) {
            *last = fg;
        } else if !covers {
            *last = HWND::default();
        }
        (there, holds_front(front, there, task_view(&class)))
    }
}

/// Styles of windows that lie over others without being one the user works in.
const OVERLAY: u32 = WS_EX_TOPMOST.0 | WS_EX_TOOLWINDOW.0 | WS_EX_TRANSPARENT.0 | WS_EX_NOACTIVATE.0;

/// The uppermost window that fills `screen`, in front or not; null when there is none. Not a
/// topmost one: an overlay over the whole screen would hide the strip for good (a player set to
/// stay on top is known once it was in front).
unsafe fn full_screen_window(own: HWND, screen: windows::Win32::Graphics::Gdi::HMONITOR) -> HWND {
    let mut w = GetTopWindow(None).unwrap_or_default();
    // (the order may change meanwhile: never more than this many steps)
    for _ in 0..2000 {
        if w.0.is_null() || (GetWindowLongW(w, GWL_EXSTYLE) as u32 & OVERLAY == 0 && covers_monitor(w, own, Some(screen))) {
            return w;
        }
        w = GetWindow(w, GW_HWNDNEXT).unwrap_or_default();
    }
    HWND::default()
}

/// No other window lies over `h` on its monitor: neither one opened there since, nor the desktop
/// (Win+D). Topmost and tool windows (the taskbar, overlays, our strip and panels) do not count.
unsafe fn nothing_over(h: HWND) -> bool {
    let screen = MonitorFromWindow(h, MONITOR_DEFAULTTONEAREST);
    let mut mi = MONITORINFO { cbSize: std::mem::size_of::<MONITORINFO>() as u32, ..Default::default() };
    if !GetMonitorInfoW(screen, &mut mi).as_bool() {
        return false;
    }
    let m = mi.rcMonitor;
    let mut w = h;
    // (the order may change meanwhile: never more than this many steps)
    for _ in 0..2000 {
        w = match GetWindow(w, GW_HWNDPREV) {
            Ok(p) if !p.0.is_null() => p,
            _ => return true,
        };
        if !IsWindowVisible(w).as_bool() || IsIconic(w).as_bool() || cloaked(w) {
            continue;
        }
        let desktop = matches!(window_class(w).as_str(), "Progman" | "WorkerW");
        let ex = GetWindowLongW(w, GWL_EXSTYLE) as u32;
        if !desktop && ex & OVERLAY != 0 {
            continue;
        }
        let mut rc = RECT::default();
        if GetWindowRect(w, &mut rc).is_err() {
            continue;
        }
        // (a maximised window of the next monitor reaches a few pixels over the edge)
        let (sx, sy) = (rc.right.min(m.right) - rc.left.max(m.left), rc.bottom.min(m.bottom) - rc.top.max(m.top));
        if sx > 32 && sy > 32 {
            return false;
        }
    }
    true
}

/// Not on the screen although "visible": on another virtual desktop, or a suspended app.
unsafe fn cloaked(h: HWND) -> bool {
    use windows::Win32::Graphics::Dwm::{DwmGetWindowAttribute, DWMWA_CLOAKED};
    let mut v = 0u32;
    DwmGetWindowAttribute(h, DWMWA_CLOAKED, &mut v as *mut u32 as *mut _, 4).is_ok() && v != 0
}

fn window_class(h: HWND) -> String {
    let mut cls = [0u16; 64];
    let n = unsafe { GetClassNameW(h, &mut cls) } as usize;
    String::from_utf16_lossy(&cls[..n])
}

/// The task view and Alt+Tab (Windows 11, Windows 10), over the whole monitor.
fn task_view(class: &str) -> bool {
    matches!(class, "XamlExplorerHostIslandWindow" | "MultitaskingViewFrame")
}

/// The desktop or the task view: in front they say nothing, what lies behind them counts.
fn see_through(class: &str) -> bool {
    matches!(class, "Progman" | "WorkerW") || task_view(class)
}

/// `h` is another program's window over the whole monitor `screen` (None: the one it is on).
unsafe fn covers_monitor(h: HWND, own: HWND, screen: Option<windows::Win32::Graphics::Gdi::HMONITOR>) -> bool {
    if h.0.is_null() || h == own || !IsWindowVisible(h).as_bool() || IsIconic(h).as_bool() {
        return false;
    }
    let class = window_class(h);
    if see_through(&class) || matches!(class.as_str(), "Shell_TrayWnd" | CLASS_POPUP) {
        return false;
    }
    if cloaked(h) {
        return false;
    }
    // a maximised window keeps its title bar; with an auto-hiding taskbar it covers the monitor
    // too (a game that keeps its title bar is not maximised: still full screen)
    if IsZoomed(h).as_bool() && GetWindowLongW(h, GWL_STYLE) as u32 & WS_CAPTION.0 == WS_CAPTION.0 {
        return false;
    }
    let mut rc = RECT::default();
    if GetWindowRect(h, &mut rc).is_err() {
        return false;
    }
    let mut mi = MONITORINFO { cbSize: std::mem::size_of::<MONITORINFO>() as u32, ..Default::default() };
    let hm = MonitorFromWindow(h, MONITOR_DEFAULTTONEAREST);
    if screen.is_some_and(|s| s != hm) || !GetMonitorInfoW(hm, &mut mi).as_bool() {
        return false;
    }
    let m = mi.rcMonitor;
    rc.left <= m.left && rc.top <= m.top && rc.right >= m.right && rc.bottom >= m.bottom
}

/// Windows asks apps not to show notifications now: a full-screen Direct3D app, a
/// presentation, a full-screen app ("busy"), the quiet first hour after Windows was set up, or
/// Do not disturb / Focus (not part of the shell's state: the notification mode tells).
fn notifications_quiet() -> bool {
    let shell = unsafe { matches!(SHQueryUserNotificationState(), Ok(s) if s == QUNS_QUIET_TIME) };
    full_screen_app() || shell || DO_NOT_DISTURB.load(std::sync::atomic::Ordering::Relaxed)
}

/// A game, presentation or other app runs in full screen (not Do not disturb, which may stay on).
fn full_screen_app() -> bool {
    unsafe { matches!(SHQueryUserNotificationState(), Ok(s) if s == QUNS_BUSY || s == QUNS_RUNNING_D3D_FULL_SCREEN || s == QUNS_PRESENTATION_MODE) }
}

/// Do not disturb / Focus is on (Windows' notification mode), kept by `watch_do_not_disturb`.
static DO_NOT_DISTURB: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
/// Notifications are off in Windows (all, or for this app), so the own card is shown instead.
static WINDOWS_REFUSES: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

/// Ask Windows for its notification mode every 2 s on a thread of its own: the call goes through
/// COM, which on the UI thread handles window messages while it waits (paints arriving while
/// the app is borrowed would be lost).
fn watch_do_not_disturb() {
    let _ = std::thread::Builder::new().name("dnd".into()).spawn(|| {
        use windows::UI::Notifications::{ToastNotificationManager, ToastNotificationMode};
        unsafe {
            let _ = windows::Win32::System::Com::CoInitializeEx(None, windows::Win32::System::Com::COINIT_MULTITHREADED);
        }
        let manager = ToastNotificationManager::GetDefault().ok();
        loop {
            let quiet = manager.as_ref().is_some_and(|m| m.NotificationMode().is_ok_and(|m| m != ToastNotificationMode::Unrestricted));
            DO_NOT_DISTURB.store(quiet, std::sync::atomic::Ordering::Relaxed);
            WINDOWS_REFUSES.store(winnotify::switched_off(), std::sync::atomic::Ordering::Relaxed);
            std::thread::sleep(std::time::Duration::from_secs(2));
        }
    });
}

/// A new strip window (layered popup, attached or placed by `Taskbar`).
fn create_bar_window() -> Option<HWND> {
    let hinstance: HINSTANCE = unsafe { GetModuleHandleW(None).ok()?.into() };
    let cls = wide(CLASS_BAR);
    let title = wide("Gimbo Stats bar");
    let bar = unsafe {
        CreateWindowExW(WS_EX_LAYERED | WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE | WS_EX_NOPARENTNOTIFY, pcwstr(&cls), pcwstr(&title), WS_POPUP, 0, 0, 10, 10, None, None, hinstance, None)
    };
    match bar {
        Ok(b) => Some(b),
        Err(e) => {
            log!("CreateWindowExW(bar) failed: {e}");
            None
        }
    }
}

/// What a click on a notification does.
#[derive(Clone, Copy)]
enum ClickAction {
    None,
    /// the detail panel of this widget
    Panel(Kind),
    /// Settings > Updates
    Updates,
    /// a Windows settings page
    Uri(&'static str),
}

/// A widget being dragged along the strip.
struct Drag {
    /// index into `widgets` / `cfg.widgets`
    widget: usize,
    /// where the button went down and where the pointer is, bar-client coords
    start_x: i32,
    start_y: i32,
    cur_x: i32,
    cur_y: i32,
    /// true once the pointer moved far enough to count as a drag rather than a click
    active: bool,
}

thread_local! {
    static APP: RefCell<Option<App>> = const { RefCell::new(None) };
}

fn with_app<R>(f: impl FnOnce(&mut App) -> R) -> Option<R> {
    APP.with(|a| a.try_borrow_mut().ok().and_then(|mut g| g.as_mut().map(f)))
}

/// `--home <dir>` (the settings home for a copy started elevated, which does not inherit the
/// environment) and `--wait-pid <pid>` (wait for the copy that restarted this one): taken out of
/// the arguments before anything else. `--first-run`: the copy that restarted this one with
/// administrator rights found no settings file (it wrote the defaults before handing over).
fn take_start_args(mut args: Vec<String>) -> Vec<String> {
    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "--home" if i + 1 < args.len() => {
                std::env::set_var("GIMBO_STATS_HOME", &args[i + 1]);
                args.drain(i..i + 2);
            }
            "--first-run" => {
                FIRST_RUN.store(true, std::sync::atomic::Ordering::Relaxed);
                args.remove(i);
            }
            "--wait-pid" if i + 1 < args.len() => {
                if let Ok(pid) = args[i + 1].parse() {
                    let _ = admin::wait_for_pid(pid);
                }
                args.drain(i..i + 2);
            }
            _ => i += 1,
        }
    }
    args
}

static FIRST_RUN: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

fn main() {
    admin::pin_windows_dir();
    util::start_stamp();
    let args = take_start_args(std::env::args().skip(1).collect());
    if cli::run(&args) {
        return;
    }
    // started as WindowsStats.exe by the old name's update: GimboStats.exe takes over
    if migrate::bridge(&args) {
        return;
    }
    // Windows Stats, the old name: taken over before anything is logged into a new settings folder
    migrate::at_start();
    install::refresh_entry();
    util::rotate_log();
    // a crash leaves its reason in the log (release builds abort right after this hook)
    std::panic::set_hook(Box::new(|info| {
        log!("PANIC: {info}");
    }));
    let first_run = !Config::path().exists() || FIRST_RUN.load(std::sync::atomic::Ordering::Relaxed);
    // a second start only hands over to the running instance: it must not touch the file (a
    // file with a typo would be renamed to .bad and replaced by the defaults, which the running
    // instance then takes over)
    let mut cfg = if cli::running_pid().is_some() { Config::load_readonly() } else { Config::load() };
    // (the setup may have written the file: no version has run with it yet)
    let first_run = first_run || (!config::unread() && cfg.seen_version.is_empty());
    i18n::set_language(&cfg.language);
    canvas::set_font_family(&cfg.font_family);
    let floating = cfg.mode == "floating";
    // option "Run as administrator": a normal start asks Windows for the rights and hands over
    // to the elevated copy (not when one is running already: that one stays)
    // (not on the defaults of a file that could not be read: the option may well be off)
    // (never for a copy that is not installed, in a folder any program can change: a ZIP opened
    // in Explorer runs from %TEMP%, and the settings file is shared with the installed copy)
    let unsafe_copy = admin::unsafe_portable();
    if cfg.run_as_admin && unsafe_copy && !admin::is_elevated() {
        log!("not restarting with administrator rights: this copy lies in a folder any program can change");
    }
    if cfg.run_as_admin && !unsafe_copy && !config::unread() && !admin::is_elevated() && cli::running_pid().is_none() {
        let settings = OPEN_SETTINGS_AT_START.load(std::sync::atomic::Ordering::Relaxed);
        let extra: Vec<&str> = [(settings, "--settings"), (first_run, "--first-run")].into_iter().filter(|(on, _)| *on).map(|(_, a)| a).collect();
        match admin::restart_elevated(&extra, HWND::default()) {
            Ok(()) => {
                log!("restarted with administrator rights");
                return;
            }
            Err(r) => log!("running without administrator rights ({r:?})"),
        }
    }
    unsafe {
        // the shell calls on this thread (process icons, opening files and settings pages) may
        // go through COM: an apartment for them
        let _ = windows::Win32::System::Com::CoInitializeEx(None, windows::Win32::System::Com::COINIT_APARTMENTTHREADED);
        // single instance; a separate settings home (GIMBO_STATS_HOME, tests) is its own instance
        let instance = match util::single_instance_tag() {
            Some(tag) => format!("Local\\GimboStats-single-instance-{tag}"),
            None => "Local\\GimboStats-single-instance".to_string(),
        };
        let name = wide(&instance);
        let _mutex = CreateMutexW(None, false, pcwstr(&name));
        // (an elevated copy's mutex refuses this one access: running too)
        if _mutex.is_err() || GetLastError() == ERROR_ALREADY_EXISTS {
            log!("already running");
            return;
        }
    }
    // what an update left behind: the old program files, the unpacked download (only the one
    // instance: a second start must not take the download of an update in progress)
    if update::cleanup() && update::start_new_version() {
        // an update cut off last time is finished now, with this program among its files
        return;
    }
    lhm::finish_interrupted();
    metrics::netproc::stop_stale();
    watch_do_not_disturb();

    let hinstance: HINSTANCE = unsafe { GetModuleHandleW(None).expect("module handle").into() };

    unsafe {
        register_class(hinstance, CLASS_HIDDEN, Some(hidden_wndproc));
        register_class(hinstance, CLASS_BAR, Some(bar_wndproc));
        register_class(hinstance, CLASS_POPUP, Some(popup_wndproc));
        register_class(hinstance, CLASS_SHADOW, Some(shadow_wndproc));
        register_class(hinstance, CLASS_TOAST, Some(toast_wndproc));
        register_class(hinstance, CLASS_SETTINGS, Some(settings_wndproc));
        register_class(hinstance, CLASS_TRAFFIC, Some(trafficwin_wndproc));
        register_class(hinstance, CLASS_DRIVES, Some(drivewin_wndproc));
    }

    // a top-level (not message-only) window: it has to receive the TaskbarCreated broadcast
    let hidden = unsafe {
        let cls = wide(CLASS_HIDDEN);
        let title = wide(&util::hidden_title());
        CreateWindowExW(WS_EX_TOOLWINDOW, pcwstr(&cls), pcwstr(&title), WS_OVERLAPPED, 0, 0, 0, 0, None, None, hinstance, None).expect("hidden window")
    };
    metrics::net::watch(hidden);
    update::set_main(hidden);

    let wm_taskbar_created = unsafe {
        let s = wide("TaskbarCreated");
        let m = RegisterWindowMessageW(pcwstr(&s));
        // let the broadcast through even if we run elevated, and the requests of `--quit`,
        // `--settings` and the installer, which run without administrator rights
        let _ = ChangeWindowMessageFilterEx(hidden, m, MSGFLT_ALLOW, None);
        let _ = ChangeWindowMessageFilterEx(hidden, WM_CLOSE, MSGFLT_ALLOW, None);
        let _ = ChangeWindowMessageFilterEx(hidden, WM_APP_OPEN_SETTINGS, MSGFLT_ALLOW, None);
        let _ = ChangeWindowMessageFilterEx(hidden, WM_NULL, MSGFLT_ALLOW, None);
        m
    };

    // the shell tells this window when top-level windows come and go: the moments the task list
    // changes width, so the strip is re-fitted without polling Explorer
    let wm_shellhook = unsafe {
        let s = wide("SHELLHOOK");
        let m = RegisterWindowMessageW(pcwstr(&s));
        if !RegisterShellHookWindow(hidden).as_bool() {
            log!("RegisterShellHookWindow failed");
        }
        m
    };

    // the first start of a new version: say so once (not on a fresh install); an older copy
    // started in between (a portable one) changes nothing, the newer one is not "updated" again
    let older = !cfg.seen_version.is_empty() && lhm::newer(&cfg.seen_version, util::VERSION);
    let updated_from = (cfg.seen_version != util::VERSION && !older).then(|| std::mem::replace(&mut cfg.seen_version, util::VERSION.to_string()));
    if updated_from.as_deref() == Some("2.1.0") {
        // that version saved these windows at screen height: they start over at their own size
        cfg.settings_window.clear();
        cfg.traffic_window.clear();
        cfg.drives_window.clear();
    }
    if updated_from.as_deref().is_some_and(|v| !v.is_empty() && lhm::newer("2.3.3", v)) && cfg.top_processes == 10 {
        // the old default of the process lists: the new one (5) unless it was chosen
        cfg.top_processes = 5;
    }
    if updated_from.is_some() {
        cfg.save();
    }
    let updated_from = updated_from.filter(|v| !v.is_empty() && !first_run);
    let (collector, first) = Collector::start(hidden, collector::Settings::from_config(&cfg));
    // (without a first sample every device looks absent: the widgets then stay as they are)
    let fed = first.is_some();
    let metrics = first.unwrap_or_default();
    if first_run && fed {
        let before = cfg.widgets.len();
        drop_unfed(&mut cfg.widgets, &metrics);
        if cfg.widgets.len() != before {
            cfg.save();
        }
    }
    let widgets = widgets::build(&cfg.widgets);
    let popup = Popup::new(hinstance, CLASS_POPUP, backdrop::Opacity::from_config(&cfg.popup_opacity)).expect("popup window");
    let toast = toast::Toast::new(hinstance, CLASS_TOAST).expect("toast window");
    let settings = settings::Settings::new(hinstance, CLASS_SETTINGS).expect("settings window");
    let traffic = trafficwin::TrafficWin::new(hinstance, CLASS_TRAFFIC).expect("traffic window");
    let drives = drivewin::DriveWin::new(hinstance, CLASS_DRIVES).expect("drives window");
    APP.with(|a| {
        *a.borrow_mut() = Some(App {
            cfg: cfg.clone(),
            hidden,
            bar: HWND::default(),
            taskbar: None,
            collector: Some(collector),
            unfed_pending: first_run && !fed,
            metrics,
            canvas: Canvas::new(),
            widgets,
            layout: Vec::new(),
            drag: None,
            floating,
            zburst: 0,
            popup,
            ping: metrics::ping::Ping::new(&cfg.ping_host),
            details: false,
            helper_popup: (None, false),
            layout_sig: String::new(),
            fullscreen_hidden: false,
            fullscreen_by: None,
            fullscreen_front: false,
            wm_taskbar_created,
            wm_shellhook,
            ticks: 0,
            debug_samples: 0,
            last_data: std::time::Instant::now(),
            items: None,
            items_tray: HWND::default(),
            fit_sig: String::new(),
            hooks: Vec::new(),
            auto_floating: false,
            attach_failures: 0,
            embed_probe_at: std::time::Instant::now(),
            alerts: alerts::Alerts::default(),
            alerts_at: std::time::Instant::now(),
            save_retry_at: std::time::Instant::now(),
            unsaved_drag: false,
            broken_notice: None,
            toast,
            toast_click: ClickAction::None,
            updated_from,
            auto_update: None,
            watching_processes: false,
            notified: Vec::new(),
            notify_seq: 0,
            settings,
            traffic,
            drives,
            glider: None,
            hover: None,
            hover_tracked: false,
            others: Vec::new(),
            strip_index: None,
            menu_strip: None,
            popup_tray: HWND::default(),
        })
    });

    // Windows restarts the app after a crash or a hang (once it has run for a minute)
    unsafe {
        use windows::Win32::System::Recovery::{RegisterApplicationRestart, RESTART_NO_PATCH, RESTART_NO_REBOOT};
        let _ = RegisterApplicationRestart(PCWSTR::null(), RESTART_NO_PATCH | RESTART_NO_REBOOT);
    }
    log!(
        "Gimbo Stats {} started (Windows build {}, win11={}, floating={}, language={})",
        util::VERSION,
        util::windows_build(),
        util::is_windows11(),
        floating,
        i18n::current()
    );
    // whether the logon task exists asks Task Scheduler (a process): off the UI thread. The
    // elevated copy also moves a Run entry from before the option into the task.
    {
        let move_run_entry = cfg.run_as_admin && admin::is_elevated();
        let (run_as_admin, unread) = (cfg.run_as_admin, config::unread());
        let _ = std::thread::Builder::new().name("autostart".into()).spawn(move || {
            admin::refresh_task();
            // a logon task an older version pointed at this copy, in a folder any program can
            // change, or one left over after the option was turned off (the prompt declined, the
            // file edited by hand): back to the Run entry, without administrator rights
            if admin::task_gives_way(admin::is_elevated(), run_as_admin, unread, admin::unsafe_portable()) && admin::task_present() {
                if let Ok(exe) = std::env::current_exe() {
                    if admin::task_starts(&exe) && admin::delete_task(&admin::task_name()) {
                        util::set_run_entry(Some(&exe), true);
                        admin::refresh_task();
                        log!("autostart: the logon task started this copy; now the Run entry");
                    }
                }
            }
            if move_run_entry && admin::task_present() {
                admin::repair_task();
                // this copy is protected and the task still starts another one, which any
                // program can swap: this one
                if admin::unsafe_location().is_none() {
                    if let Ok(exe) = std::env::current_exe() {
                        if admin::task_starts_other(&exe) {
                            let ok = admin::create_task(&exe);
                            log!("autostart task: started another copy; now {} ({})", exe.display(), if ok { "done" } else { "failed" });
                        }
                    }
                }
            }
            if move_run_entry && util::run_entry_exists() && !admin::set_autostart(true, true, None, HWND::default()) {
                log!("autostart: moving to the logon task failed");
            }
        });
    }
    log!("administrator rights: {}", admin::is_elevated());
    with_app(|app| app.tick());
    if OPEN_SETTINGS_AT_START.load(std::sync::atomic::Ordering::Relaxed) {
        with_app(|app| app.open_settings());
    }
    unsafe {
        SetTimer(hidden, TIMER_WATCH, WATCH_MS, None);
        let mut msg = MSG::default();
        while GetMessageW(&mut msg, None, 0, 0).into() {
            let _ = TranslateMessage(&msg);
            DispatchMessageW(&msg);
        }
    }
    APP.with(|a| {
        if let Some(app) = a.borrow_mut().take() {
            app.shutdown();
        }
    });
    log!("Gimbo Stats stopped");
}

/// The program icon (resource 1, embedded by build.rs) at the given size, for the title bar,
/// Alt+Tab and the taskbar button of the settings and statistics windows.
unsafe fn app_icon(hinstance: HINSTANCE, cx: SYSTEM_METRICS_INDEX, cy: SYSTEM_METRICS_INDEX) -> HICON {
    unsafe {
        // MAKEINTRESOURCE(1)
        LoadImageW(hinstance, PCWSTR(1 as _), IMAGE_ICON, GetSystemMetrics(cx), GetSystemMetrics(cy), LR_DEFAULTCOLOR | LR_SHARED)
            .map(|h| HICON(h.0))
            .unwrap_or_default()
    }
}

unsafe fn register_class(hinstance: HINSTANCE, name: &str, proc: WNDPROC) {
    let cls = wide(name);
    let wc = WNDCLASSEXW {
        cbSize: std::mem::size_of::<WNDCLASSEXW>() as u32,
        style: CS_DBLCLKS,
        lpfnWndProc: proc,
        hInstance: hinstance,
        lpszClassName: pcwstr(&cls),
        hCursor: unsafe { LoadCursorW(None, IDC_ARROW).unwrap_or_default() },
        hIcon: unsafe { app_icon(hinstance, SM_CXICON, SM_CYICON) },
        hIconSm: unsafe { app_icon(hinstance, SM_CXSMICON, SM_CYSMICON) },
        ..Default::default()
    };
    // keep the class name alive for the process lifetime
    std::mem::forget(cls);
    unsafe { RegisterClassExW(&wc) };
}

impl App {
    fn send(&self, cmd: Cmd) {
        if let Some(c) = &self.collector {
            c.send(cmd);
        }
    }

    /// The collector follows the settings that change what it measures.
    fn reconfigure(&self) {
        self.send(Cmd::Configure(collector::Settings::from_config(&self.cfg)));
    }

    fn ensure_bar(&mut self) -> bool {
        if !self.taskbar.as_ref().map(|t| t.alive()).unwrap_or(false) {
            self.taskbar = taskbar::find(self.floating);
            match &self.taskbar {
                Some(t) => log!("taskbar found: tray={:?} notify={:?} rebar={:?} client={:?} dpi={}", t.tray, t.notify, t.rebar, t.client(), t.dpi()),
                None => {
                    // Explorer gone: a floating strip would stay on top of everything, frozen
                    // (also over full-screen games); it comes back with the taskbar
                    if self.floating && unsafe { IsWindow(self.bar) }.as_bool() {
                        log!("taskbar gone: floating strips closed until it is back");
                        unsafe {
                            let _ = DestroyWindow(self.bar);
                        }
                        self.bar = HWND::default();
                    }
                    // (a second taskbar's strip floats on its own after that taskbar refused it
                    // twice, also next to an embedded main strip; never in mode "embedded")
                    self.drop_others();
                    return false;
                }
            }
            // a new taskbar (Explorer restarted) runs on a new thread: hook that one; hooks kept
            // for a floating strip of another taskbar are taken off, `sync_others` sets them
            // again on the new thread
            if self.floating {
                self.watch_floating(true);
            } else if !self.hooks.is_empty() {
                self.watch_floating(false);
            }
        }
        // floating only because Explorer refused the strip: try embedding again now and then
        if self.auto_floating && self.embed_probe_at.elapsed() >= EMBED_RETRY {
            self.embed_probe_at = std::time::Instant::now();
            let tray = self.taskbar.as_ref().map(|t| t.tray).unwrap_or_default();
            if taskbar::can_host_children(tray) {
                self.go_embedded();
                return self.ensure_bar();
            }
        }
        let tray = self.taskbar.as_ref().map(|t| t.tray).unwrap_or_default();
        self.watch_items(tray);
        let alive = unsafe { IsWindow(self.bar).as_bool() };
        // floating: the strip is a top-level window over the taskbar, there is no parent to check
        let parent_ok = alive && (self.floating || unsafe { GetParent(self.bar).ok() } == self.taskbar.as_ref().map(|t| t.tray));
        if !alive || !parent_ok {
            if alive {
                unsafe {
                    let _ = DestroyWindow(self.bar);
                }
            }
            if !self.floating && self.attach_failures >= 2 && self.embed_probe_at.elapsed() < EMBED_RETRY {
                // mode "embedded" on a taskbar that keeps refusing: try again now and then
                // (a floating strip needs no taskbar's consent: it is made at once)
                return false;
            }
            if !self.new_bar_window() {
                return false;
            }
            let bar = self.bar;
            let tb = self.taskbar.as_ref().unwrap();
            if !tb.attach(bar) {
                unsafe {
                    let _ = DestroyWindow(bar);
                }
                self.bar = HWND::default();
                self.attach_failures += 1;
                self.embed_probe_at = std::time::Instant::now();
                if self.attach_failures >= 2 && self.cfg.mode != "embedded" {
                    // newer Windows 11 taskbars do not take child windows of other processes:
                    // the strip floats over the taskbar instead, in the same place
                    self.auto_floating = true;
                    self.go_floating("the taskbar refused the strip as a child window");
                    return self.ensure_bar();
                }
                return false;
            }
            self.attach_failures = 0;
            log!("bar window {:?} {}", bar, if self.floating { "floating over the taskbar" } else { "attached to taskbar" });
        }
        true
    }

    /// Swaps `s` with the per-taskbar fields of the app (twice restores both).
    fn swap_strip(&mut self, s: &mut Strip) {
        std::mem::swap(&mut self.taskbar, &mut s.taskbar);
        std::mem::swap(&mut self.bar, &mut s.bar);
        std::mem::swap(&mut self.canvas, &mut s.canvas);
        std::mem::swap(&mut self.layout, &mut s.layout);
        std::mem::swap(&mut self.drag, &mut s.drag);
        std::mem::swap(&mut self.items, &mut s.items);
        std::mem::swap(&mut self.items_tray, &mut s.items_tray);
        std::mem::swap(&mut self.fit_sig, &mut s.fit_sig);
        std::mem::swap(&mut self.layout_sig, &mut s.layout_sig);
        std::mem::swap(&mut self.hover, &mut s.hover);
        std::mem::swap(&mut self.hover_tracked, &mut s.hover_tracked);
        std::mem::swap(&mut self.fullscreen_hidden, &mut s.fullscreen_hidden);
        std::mem::swap(&mut self.fullscreen_by, &mut s.fullscreen_by);
        std::mem::swap(&mut self.fullscreen_front, &mut s.fullscreen_front);
        std::mem::swap(&mut self.auto_floating, &mut s.auto_floating);
        std::mem::swap(&mut self.attach_failures, &mut s.attach_failures);
        std::mem::swap(&mut self.embed_probe_at, &mut s.embed_probe_at);
    }

    /// Runs `f` with strip `i` of `others` in place of the main strip.
    fn with_strip<R>(&mut self, i: usize, f: impl FnOnce(&mut App) -> R) -> Option<R> {
        if self.strip_index.is_some() || i >= self.others.len() {
            return None;
        }
        let mut others = std::mem::take(&mut self.others);
        self.swap_strip(&mut others[i]);
        self.strip_index = Some(i);
        let r = f(self);
        self.strip_index = None;
        self.swap_strip(&mut others[i]);
        self.others = others;
        Some(r)
    }

    /// The strip of `others` that owns window `bar`.
    fn other_of(&self, bar: HWND) -> Option<usize> {
        self.others.iter().position(|s| s.bar == bar)
    }

    /// The strips on the other displays' taskbars: one per taskbar while the setting is on,
    /// none otherwise. New taskbars (a display plugged in, Explorer restarted) get one.
    fn sync_others(&mut self) {
        if self.strip_index.is_some() {
            return;
        }
        let want: Vec<HWND> = if self.cfg.all_taskbars && self.taskbar.is_some() { taskbar::secondary_trays() } else { Vec::new() };
        let before = self.others.len();
        let mut i = 0;
        while i < self.others.len() {
            let tray = self.others[i].tray();
            if want.contains(&tray) && unsafe { IsWindow(tray).as_bool() } {
                i += 1;
            } else {
                self.drop_panel_of(tray);
                self.others.remove(i).destroy();
                self.menu_strip = None;
            }
        }
        for tray in want {
            if !self.others.iter().any(|s| s.tray() == tray) {
                self.others.push(Strip::new(taskbar::Taskbar::secondary(tray, self.floating)));
            }
        }
        if self.others.len() != before {
            log!("strips on other taskbars: {}", self.others.len());
        }
        for i in 0..self.others.len() {
            self.with_strip(i, |app| app.ensure_other_bar());
        }
        // a floating strip next to an embedded main one: kept over its taskbar and following an
        // auto-hiding one as the main strip's floating mode does (hooks and z-order timer)
        if !self.floating {
            let any = self.others.iter().any(|s| s.taskbar.as_ref().is_some_and(|t| t.floating));
            if any != !self.hooks.is_empty() {
                self.watch_floating(any);
            }
        }
    }

    /// The strips on the other taskbars taken off (they are made again by the next tick).
    fn drop_others(&mut self) {
        for s in std::mem::take(&mut self.others) {
            self.drop_panel_of(s.tray());
            s.destroy();
        }
    }

    /// A panel opened from the strip on `tray`, which goes: it would stay open on its own
    /// (on a monitor unplugged even moved to the one left), sampling details.
    fn drop_panel_of(&mut self, tray: HWND) {
        if tray == self.popup_tray && self.popup.visible {
            self.popup.hide("taskbar gone");
        }
    }

    /// Windows 11 draws its task list in XAML: watch its extent on `tray` so the strip never
    /// covers it (embedded or floating over it).
    fn watch_items(&mut self, tray: HWND) {
        if util::is_windows11() && (self.items.is_none() || self.items_tray != tray) {
            self.items = Some(taskbar_uia::Watcher::start(self.hidden, tray));
            self.items_tray = tray;
        }
    }

    /// A new strip window in `self.bar`; the old window's leave and capture messages never
    /// arrive: hover and drag start clean.
    fn new_bar_window(&mut self) -> bool {
        self.canvas = Canvas::new();
        let Some(bar) = create_bar_window() else { return false };
        self.bar = bar;
        self.hover = None;
        self.hover_tracked = false;
        self.drag = None;
        true
    }

    /// `ensure_bar` for a strip of `others` (swapped in): its window and, on Windows 11, the
    /// watcher of its task list. A taskbar that takes no child window gets a floating strip, by
    /// the main strip's rule: after two refusals, never in mode "embedded", tried again now and then.
    fn ensure_other_bar(&mut self) -> bool {
        let Some(tray) = self.taskbar.as_ref().map(|t| t.tray) else { return false };
        self.watch_items(tray);
        if self.auto_floating && self.embed_probe_at.elapsed() >= EMBED_RETRY {
            self.embed_probe_at = std::time::Instant::now();
            if taskbar::can_host_children(tray) {
                self.auto_floating = false;
                self.attach_failures = 0;
                // nothing may stay hidden from the floating time: only floating strips are checked
                self.fullscreen_hidden = false;
                if let Some(tb) = self.taskbar.as_mut() {
                    tb.floating = false;
                }
                unsafe {
                    let _ = DestroyWindow(self.bar);
                }
                self.bar = HWND::default();
                log!("other taskbar {tray:?} takes the strip again");
            }
        }
        let floating = self.taskbar.as_ref().is_some_and(|t| t.floating);
        let alive = unsafe { IsWindow(self.bar).as_bool() };
        if alive && (floating || unsafe { GetParent(self.bar).ok() } == Some(tray)) {
            return true;
        }
        unsafe {
            if alive {
                let _ = DestroyWindow(self.bar);
            }
        }
        if !floating && self.attach_failures >= 2 && self.embed_probe_at.elapsed() < EMBED_RETRY {
            return false;
        }
        if !self.new_bar_window() {
            return false;
        }
        let bar = self.bar;
        let tb = self.taskbar.as_ref().unwrap();
        if !tb.attach(bar) {
            unsafe {
                let _ = DestroyWindow(bar);
            }
            self.bar = HWND::default();
            self.attach_failures += 1;
            self.embed_probe_at = std::time::Instant::now();
            if self.attach_failures >= 2 && self.cfg.mode != "embedded" {
                // this taskbar refuses child windows: the strip floats over it instead
                self.auto_floating = true;
                self.fullscreen_hidden = false;
                if let Some(tb) = self.taskbar.as_mut() {
                    tb.floating = true;
                }
                log!("other taskbar {tray:?} refused the strip: floating over it");
                return self.ensure_other_bar();
            }
            return false;
        }
        self.attach_failures = 0;
        log!("bar window {:?} {} (other taskbar {tray:?})", bar, if floating { "floating over the taskbar" } else { "attached to taskbar" });
        true
    }

    /// Full-screen check of a floating strip (the swapped-in one): hidden while a game or a
    /// presentation fills its monitor.
    fn check_fullscreen(&mut self) {
        let Some(tray) = self.taskbar.as_ref().filter(|t| t.floating).map(|t| t.tray) else { return };
        let (fs, front) = fullscreen_active(self.bar, tray, &mut self.fullscreen_by);
        self.fullscreen_front = front;
        if fs != self.fullscreen_hidden {
            self.fullscreen_hidden = fs;
            if !fs {
                // not drawn while hidden: the values of now, not those from before the game
                self.render_strip();
            }
            unsafe {
                // (back only where the taskbar is: an auto-hidden one may still be slid away)
                let away = self.taskbar.as_ref().is_some_and(|t| t.slid_away());
                let _ = ShowWindow(self.bar, if fs || away { SW_HIDE } else { SW_SHOWNA });
            }
            if fs {
                // (a panel opened from the strip of another monitor stays)
                if tray == self.popup_tray {
                    self.popup.hide("fullscreen");
                }
                log!("full-screen application in front: strip hidden");
            } else {
                log!("full-screen application gone: strip back");
                self.raise_one();
            }
        }
    }

    /// From now on the strip is an always-on-top window over the taskbar, in the place it would
    /// have inside it, kept above the taskbar by shell events and a timer.
    fn go_floating(&mut self, why: &str) {
        log!("strip: floating ({why})");
        unsafe {
            if IsWindow(self.bar).as_bool() {
                let _ = DestroyWindow(self.bar);
            }
        }
        self.bar = HWND::default();
        // the new window starts visible; the full-screen check hides it again if need be
        self.fullscreen_hidden = false;
        self.fullscreen_by = None;
        self.floating = true;
        self.taskbar = taskbar::reopen(self.taskbar.as_ref(), true);
        self.watch_floating(true);
        // the other strips follow (made again by the next tick)
        self.drop_others();
        self.embed_probe_at = std::time::Instant::now();
    }

    /// The strip mode changed from `before`: float or embed as the settings now say.
    fn follow_mode(&mut self, before: &str, why: &str) {
        if self.cfg.mode == before {
            return;
        }
        if self.cfg.mode == "floating" {
            // floating by choice now, also when it already floated because the taskbar refused
            // the strip: no more tries to embed it
            self.auto_floating = false;
            if !self.floating {
                self.go_floating(why);
            }
        } else if self.floating {
            self.go_embedded();
        } else if self.cfg.mode != "embedded" && self.attach_failures >= 2 {
            // "automatic" on a taskbar that refused the strip: floating at once, not at the next try
            self.auto_floating = true;
            self.go_floating(why);
        } else {
            // the strips on the other taskbars start over under the new mode
            self.drop_others();
        }
    }

    /// The taskbar takes child windows again: back inside it.
    fn go_embedded(&mut self) {
        log!("strip: the taskbar hosts the strip again, embedding");
        unsafe {
            if IsWindow(self.bar).as_bool() {
                let _ = DestroyWindow(self.bar);
            }
        }
        self.bar = HWND::default();
        // embedded strips are never hidden for a full-screen program (the check only runs
        // while floating): nothing may stay hidden from the floating time
        self.fullscreen_hidden = false;
        self.floating = false;
        self.auto_floating = false;
        self.attach_failures = 0;
        self.watch_floating(false);
        // Windows 10: the floating strip had the task list shrunk too
        self.taskbar = taskbar::reopen(self.taskbar.as_ref(), false);
        self.drop_others();
    }

    /// Floating mode: hooks and the z-order timer on (`on`) or off. The hooks only listen to the
    /// taskbar's own thread, which is what raises the taskbar over the strip (activation, Start),
    /// so the rest of the system's window traffic never wakes us up.
    fn watch_floating(&mut self, on: bool) {
        use windows::Win32::UI::Accessibility::{SetWinEventHook, UnhookWinEvent};
        unsafe {
            for h in self.hooks.drain(..) {
                let _ = UnhookWinEvent(h);
            }
            let _ = KillTimer(self.hidden, TIMER_ZORDER);
            if !on {
                return;
            }
            SetTimer(self.hidden, TIMER_ZORDER, 250, None);
            let Some(tray) = self.taskbar.as_ref().map(|t| t.tray) else { return };
            let mut pid = 0u32;
            let tid = GetWindowThreadProcessId(tray, Some(&mut pid));
            // (and the taskbar moving: an auto-hiding one slides in and out)
            for (a, b) in [(EVENT_SYSTEM_FOREGROUND, EVENT_SYSTEM_CAPTUREEND), (EVENT_OBJECT_SHOW, EVENT_OBJECT_REORDER), (EVENT_OBJECT_LOCATIONCHANGE, EVENT_OBJECT_LOCATIONCHANGE)] {
                let h = SetWinEventHook(a, b, None, Some(shell_event_proc), pid, tid, WINEVENT_OUTOFCONTEXT | WINEVENT_SKIPOWNPROCESS);
                if !h.is_invalid() {
                    self.hooks.push(h);
                }
            }
        }
    }

    fn is_light(&self) -> bool {
        match self.cfg.theme.as_str() {
            "light" => true,
            "dark" => false,
            _ => util::system_light_theme(),
        }
    }

    fn theme(&self) -> Theme {
        let light = self.is_light();
        let (scale, h) = match self.taskbar.as_ref() {
            Some(tb) => {
                let scale = tb.dpi() as f32 / 96.0;
                // widget row: the taskbar's thickness; a vertical taskbar is wide (it shows
                // labels), so there the row is 48 DIP like an ordinary taskbar
                let h = if tb.vertical() { tb.thickness().min((48.0 * scale).round() as i32) } else { tb.thickness() };
                (scale, h)
            }
            None => {
                let scale = util::dpi_for_window(self.hidden).unwrap_or(96) as f32 / 96.0;
                (scale, (48.0 * scale).round() as i32)
            }
        };
        let (text, dim) = default_text_colors(light);
        // own colour of the small values (not of labels and notes)
        let minor = Color::from_hex(&self.cfg.small_text_color).unwrap_or(text);
        // own colour of averages, minimum and maximum, else grey like labels
        let stat = Color::from_hex(&self.cfg.stats_text_color).unwrap_or(dim);
        let mut modes = [ColorMode::Accent; 7];
        for (i, k) in widgets::MODULES.iter().enumerate() {
            modes[i] = match self.cfg.colors.get(k.key()) {
                Some(v) => ColorMode::parse(v),
                None => ColorMode::Accent,
            };
        }
        Theme {
            text,
            dim,
            minor,
            stat,
            accent: self.cfg.accent_color(),
            light,
            scale,
            // text larger than 130% needs taller rows: the strip takes more of the taskbar
            inner_h: ((h as f32) * (0.55 * (self.cfg.font_scale / 1.3).max(1.0)).min(0.9)).round() as i32,
            labels: self.cfg.labels,
            font_scale: self.cfg.font_scale,
            down: Color::from_hex(&self.cfg.rx_color).unwrap_or(widgets::DOWN),
            up: Color::from_hex(&self.cfg.tx_color).unwrap_or(widgets::UP),
            small_scale: self.cfg.small_font_scale,
            title_scale: self.cfg.title_font_scale,
            cpu_name: self.cfg.cpu_name.clone(),
            gpu_name: self.cfg.gpu_name.clone(),
            split_pe: self.cfg.split_pe_cores,
            chart_w: self.cfg.chart_width as f32,
            bar_w: widgets::bar_width_dip(&self.cfg.bar_width),
            net_rx: self.cfg.net_chart_rx,
            net_tx: self.cfg.net_chart_tx,
            external_ip: self.cfg.external_ip,
            modes,
        }
    }

    /// The theme of the taskbar strip: the values in their own text colour, if one is set.
    fn strip_theme(&self) -> Theme {
        let mut theme = self.theme();
        if let Some(c) = Color::from_hex(&self.cfg.text_color) {
            theme.text = c;
        }
        theme
    }

    /// The theme of the settings window: always the plain text colours (its descriptions are
    /// no small print to recolour).
    fn settings_theme(&self) -> Theme {
        let mut theme = self.theme();
        (theme.text, theme.dim) = default_text_colors(theme.light);
        theme.minor = theme.dim;
        theme.stat = theme.text;
        theme
    }

    /// A click on a notification (card or Windows): opens the panel or the updates page; a
    /// Windows settings page is returned and opened by the caller, outside the app borrow.
    fn run_click(&mut self, action: ClickAction) -> Option<&'static str> {
        match action {
            ClickAction::Panel(kind) => self.open_panel(kind),
            ClickAction::Updates => {
                self.settings.open_page(settings::PAGE_UPDATES);
                self.open_settings();
            }
            ClickAction::Uri(uri) => return Some(uri),
            ClickAction::None => {}
        }
        None
    }

    /// A notification has to wait: for a full-screen app, and for the own card also for Do not
    /// disturb (Windows files its own ones silently then).
    fn notes_held(&self) -> bool {
        let by_windows = self.cfg.windows_notifications && !WINDOWS_REFUSES.load(std::sync::atomic::Ordering::Relaxed) && install::has_shortcut();
        // (a video left running while the user works on another monitor holds nothing back)
        (self.fullscreen_hidden && self.fullscreen_front) || if by_windows { full_screen_app() } else { notifications_quiet() }
    }

    /// Shows a notification: by Windows when Settings > Notifications says so (and Windows
    /// accepts it), otherwise as the own card; `click` is what a click on it does.
    fn notify(&mut self, title: &str, body: &str, click: ClickAction) {
        // only the installed copy: without its Start menu shortcut Windows shows no banner
        if self.cfg.windows_notifications && install::has_shortcut() {
            self.notify_seq += 1;
            let id = self.notify_seq;
            if let Some(n) = winnotify::show(self.hidden, id, title, body) {
                self.notified.push((id, click, n));
                // older ones are long gone from the notification centre
                if self.notified.len() > 20 {
                    self.notified.remove(0);
                }
                return;
            }
        }
        let theme = self.toast_theme();
        let light = self.is_light();
        self.toast_click = click;
        self.toast.show(&theme, light, title, body);
    }

    /// The theme of notifications: the whole card grows with their text size.
    fn toast_theme(&self) -> Theme {
        let mut theme = self.theme();
        theme.scale *= self.cfg.toast_font_scale;
        theme
    }

    fn render_popup(&mut self, first: bool) {
        let light = self.is_light();
        let mut theme = self.theme();
        // opened from a strip on another display: that monitor's DPI
        if self.taskbar.as_ref().is_some_and(|t| t.tray != self.popup_tray) && unsafe { IsWindow(self.popup_tray).as_bool() } {
            if let Some(d) = util::dpi_for_window(self.popup_tray) {
                theme.scale = d as f32 / 96.0;
            }
        }
        // the detail windows have their own text size: the whole card grows with it
        theme.scale *= self.cfg.popup_font_scale;
        self.popup.animate = self.animations();
        if self.cfg.external_ip && self.popup.visible && self.popup.kind == Some(Kind::Net) {
            let hidden = self.hidden.0 as isize;
            extip::refresh(move || unsafe {
                let _ = PostMessageW(HWND(hidden as _), WM_APP_EXTIP, WPARAM(0), LPARAM(0));
            });
        }
        self.popup.disk_rows = self.cfg.disk_rows;
        self.popup.disks_hidden.clone_from(&self.cfg.disks_hidden);
        self.popup.render(&theme, light, &self.metrics, first, &self.cfg.hidden_items, &self.cfg.item_order);
    }

    /// A new snapshot from the collector.
    fn on_data(&mut self) {
        let Some(c) = &self.collector else { return };
        if let Some(d) = c.take() {
            let before = helper_state(&self.metrics);
            // what the strip shows now, mid-glide or not: the next glide starts there
            let shown = match &self.glider {
                Some(g) => g.frame().0,
                None => anim::Glide::of(&self.metrics),
            };
            self.metrics = d;
            if std::mem::take(&mut self.unfed_pending) {
                let before = self.cfg.widgets.len();
                drop_unfed(&mut self.cfg.widgets, &self.metrics);
                if self.cfg.widgets.len() != before {
                    self.cfg.save();
                    self.widgets = widgets::build(&self.cfg.widgets);
                }
            }
            self.glider = if self.animations() && (!self.fullscreen_hidden || self.others.iter().any(|s| !s.fullscreen_hidden)) {
                anim::Glider::start(shown, anim::Glide::of(&self.metrics))
            } else {
                None
            };
            unsafe {
                if self.glider.is_some() {
                    SetTimer(self.hidden, TIMER_GLIDE, anim::GLIDE_FRAME_MS, None);
                } else {
                    let _ = KillTimer(self.hidden, TIMER_GLIDE);
                }
            }
            self.last_data = std::time::Instant::now();
            self.check_alerts();
            self.check_traffic_cap();
            self.traffic.page.invalidate();
            self.drives.page.invalidate();
            self.debug_samples += 1;
            // the settings show the helper's state: redraw them when it changes
            if self.settings.visible && helper_state(&self.metrics) != before {
                self.settings.invalidate();
            }
        }
        self.tick();
        // Never automate the user's normal instance. Use an explicit scratch home and dump dir.
        if self.debug_samples == 4 && util::capture_setup() {
            self.debug_samples += 1; // consume the one-shot even if another message has no data
            let kind = match std::env::var("GIMBO_STATS_DEBUG_POPUP").as_deref() {
                Ok("cpu") => Some(Kind::Cpu),
                Ok("gpu") => Some(Kind::Gpu),
                Ok("mem") => Some(Kind::Mem),
                Ok("disk") => Some(Kind::Disk),
                Ok("net") => Some(Kind::Net),
                Ok("battery") => Some(Kind::Battery),
                Ok("sensors") => Some(Kind::Sensors),
                Ok("traffic") => {
                    // the window fits its height to the page by itself
                    self.open_traffic();
                    None
                }
                Ok("drives") => {
                    // a SATA drive if there is one: its table has every column
                    let pick = self.metrics.disks.iter().find(|d| d.bus != "NVMe").map(|d| d.index);
                    self.open_drives(pick);
                    None
                }
                Ok("toast") => {
                    // a sample notification (the card saves itself as toast.bmp; with Windows
                    // notifications on, Windows shows it)
                    let rule = alerts::Rule { enabled: true, metric: alerts::Metric::BatteryCharged, above: true, threshold: 80.0, seconds: 0 };
                    let (body, click) = self.alert_card(&alerts::Fired { rule, value: 80.0, held: 0.0, who: None });
                    self.notify(&t("alerts.title"), &body, click);
                    None
                }
                _ => None,
            };
            if let Some(kind) = kind {
                self.click_widget(kind);
                // the "Customise" mode in a picture; the next sample draws it
                self.popup.editing = std::env::var_os("GIMBO_STATS_POPUP_EDIT").is_some();
            }
        }
    }

    /// The data volume: one card at 80 % and one at 100 % of the limit per billing period.
    fn check_traffic_cap(&mut self) {
        if self.cfg.traffic_cap_gb == 0 {
            return;
        }
        let today = traffic::now_local().0;
        let ((start, used, level), warned) = traffic::with(|st| (st.cap_use(today, self.cfg.traffic_cap_gb, self.cfg.traffic_cap_day), st.warned));
        let mut done = if warned.0 == start { warned.1 } else { 0 };
        if level < done {
            // the cap was raised (or the count reset): crossing the new marks warns again
            traffic::with(|st| st.warned = (start, level));
            traffic::changed();
            done = level;
        }
        if level == 0 || level <= done {
            return;
        }
        // once per period: during a game, a presentation or Focus the card waits until it can
        // be seen instead of being counted as given
        // (nor over a card still shown: the own card shows one message, a new one replaces it)
        if self.toast.visible || self.notes_held() {
            return;
        }
        traffic::with(|st| st.warned = (start, level));
        traffic::changed();
        let body = i18n::tf(
            if level >= 100 { "traffic.cap_reached" } else { "traffic.cap_80" },
            &[("used", &traffic::cap_gb_text(used)), ("cap", &self.cfg.traffic_cap_gb.to_string()), ("date", &traffic::date_text(start))],
        );
        log!("traffic: {}", body.replace('\n', " "));
        self.notify(&t("traffic.cap_title_toast"), &body, ClickAction::Panel(Kind::Net));
    }

    /// Open the drives window, on drive `select` (PhysicalDrive number).
    fn open_drives(&mut self, select: Option<u32>) {
        self.popup.hide("drives");
        let light = self.is_light();
        let th = self.theme();
        self.drives.show(light, &th, &self.cfg, &self.metrics, select);
    }

    /// Open the traffic statistics window.
    fn open_traffic(&mut self) {
        self.popup.hide("traffic");
        let light = self.is_light();
        let th = self.theme();
        self.traffic.show(light, &th, &self.cfg);
    }

    /// Advance the threshold rules by one sample; a rule that fires shows the card.
    fn check_alerts(&mut self) {
        // the time since the last sample, not the interval: a snapshot published in between
        // (popup opened, settings changed, network changed) must not count as a whole one
        let now = std::time::Instant::now();
        let most = (self.cfg.update_ms.max(250) as f32 * 2.0) / 1000.0;
        let dt = now.duration_since(self.alerts_at).as_secs_f32().min(most);
        self.alerts_at = now;
        // the card waits during a full-screen game or presentation (a topmost window may cost the
        // game its fast presentation path) and while a card is shown (it would be replaced)
        let quiet = self.toast.visible || (self.cfg.alerts.iter().any(|r| r.enabled) && self.notes_held());
        let fired = self.alerts.evaluate(&self.cfg.alerts, &self.metrics, dt, quiet);
        // one rule fires per sample (the others follow with the next ones): every card is seen
        if let Some(f) = fired.first() {
            let (body, click) = self.alert_card(f);
            log!("alert: {}", body.replace('\n', " "));
            self.notify(&t("alerts.title"), &body, click);
        }
        // sample the process lists only while a CPU / memory rule is counting towards firing
        let want = self.alerts.wants_processes(&self.cfg.alerts);
        if want != self.watching_processes {
            self.watching_processes = want;
            self.send(Cmd::WatchProcesses(want));
        }
    }

    /// The text of an alert's card and what a click on it opens.
    fn alert_card(&self, f: &alerts::Fired) -> (String, ClickAction) {
        let metric = t(f.rule.metric.key());
        let (mut value, limit) = (f.rule.metric.format(f.value), f.rule.metric.format(f.rule.threshold));
        // "over 85 °C (now 85 °C)": one decimal, rounded away from the limit, shows it is past it
        // (not the battery's whole percent, which fires at the limit itself)
        let tied = value == limit && f.rule.metric != alerts::Metric::BatteryCharged;
        if tied {
            let unit = limit.trim_start_matches(|c: char| c.is_ascii_digit() || c == ',' || c == '.');
            let v = f.value as f64 * 10.0;
            let v = if f.rule.above { v.ceil() } else { v.floor() } / 10.0;
            value = format!("{}{unit}", crate::util::format_decimal(v, 1));
        }
        // "45 s", "12 Min.": how long it really held, not the rule's minimum
        let held = f.held.max(f.rule.seconds as f32).round() as u32;
        let time = if held < 120 { format!("{held} s") } else { crate::util::format_duration(held) };
        let key = if f.rule.above { "alerts.fired_above" } else { "alerts.fired_below" };
        let mut body = i18n::tf(key, &[("metric", &metric), ("limit", &limit), ("value", &value), ("time", &time)]);
        let mut click = f.rule.metric.settings_uri().map_or(ClickAction::None, ClickAction::Uri);
        if f.rule.metric.is_capture() {
            // "The microphone has been in use for 34 min" / "In use by: Zoom"
            // (the program past the limit first; the others only when it is the longest)
            let all = alerts::culprit(f.rule.metric, &self.metrics).map(|c| c.0).unwrap_or_default();
            let names = f.who.clone().filter(|w| !all.starts_with(w.as_str())).unwrap_or(all);
            body = i18n::tf("alerts.fired_capture", &[("metric", &metric), ("minutes", &format!("{:.0}", f.value))]);
            if !names.is_empty() {
                body.push('\n');
                body.push_str(&i18n::tf("alerts.used_by", &[("name", &names)]));
            }
            body.push('\n');
            body.push_str(&t("alerts.click_privacy"));
        } else if f.rule.metric == alerts::Metric::DiskFree {
            // "Only 4.2 GB free left on C: (limit 10 GB)"
            if let Some(drive) = &f.who {
                // ("10,0 GB" left of a 10 GB limit reads as no alert: then the limit's rounding)
                let free = if tied { value.clone() } else { util::format_bytes((f.value as f64 * (1u64 << 30) as f64) as u64) };
                body = i18n::tf("alerts.fired_disk", &[("drive", drive), ("free", &free), ("limit", &limit)]);
            }
            body.push('\n');
            body.push_str(&t("alerts.click_storage"));
        } else if f.rule.metric == alerts::Metric::BatteryCharged {
            // "The battery is charged to 80 % … unplug now"
            body = i18n::tf("alerts.fired_charged", &[("value", &value), ("limit", &limit)]);
            // the battery details only open from its widget
            if self.on_strip(Kind::Battery) {
                body.push('\n');
                body.push_str(&t("alerts.click_battery"));
                click = ClickAction::Panel(Kind::Battery);
            }
        } else if f.rule.metric == alerts::Metric::MemGrowth {
            // "chrome.exe keeps growing in memory: up 1.2 GB in 2 h, now 3.4 GB"
            if let Some(g) = self.metrics.mem_growth.iter().find(|g| f.who.as_ref() == Some(&g.name)) {
                let hours = g.secs as f64 / 3600.0;
                let hours = if hours < 10.0 { util::format_decimal(hours, 1) } else { format!("{hours:.0}") };
                body = i18n::tf(
                    "alerts.fired_growth",
                    &[("name", &g.name), ("grown", &util::format_bytes(g.grown)), ("hours", &hours), ("now", &util::format_bytes(g.now))],
                );
            }
            body.push('\n');
            body.push_str(&t("alerts.click_details"));
            click = ClickAction::Panel(Kind::Mem);
        } else if f.rule.metric == alerts::Metric::DiskTemp {
            if let Some(drive) = &f.who {
                body.push('\n');
                body.push_str(drive);
            }
        } else if f.rule.metric.names_culprit() {
            if let Some((name, amount)) = alerts::culprit(f.rule.metric, &self.metrics) {
                body.push('\n');
                body.push_str(&i18n::tf("alerts.culprit", &[("name", &name), ("value", &amount)]));
            }
            body.push('\n');
            body.push_str(&t("alerts.click_details"));
            click = ClickAction::Panel(if f.rule.metric == alerts::Metric::CpuLoad { Kind::Cpu } else { Kind::Mem });
        }
        (body, click)
    }

    /// Latency rows: the ping thread's last readings go into the snapshot the popup draws.
    fn apply_ping(&mut self) {
        let (lat, jit, target) = self.ping.read();
        // the section title names what is actually measured (a fallback may be in use)
        self.metrics.net_ping_host = if self.cfg.ping_host.is_empty() || target.is_empty() { self.cfg.ping_host.clone() } else { target };
        self.metrics.net_latency = lat;
        self.metrics.net_jitter = jit;
    }

    /// Updates: the card after an update, the daily check, installing what it found when no
    /// window is open (or saying so when installing is left to the user).
    fn tick_update(&mut self) {
        // (the card waits while a game or presentation runs in full screen, like the other notes,
        // and while an own card is shown: it would replace a warning before it was seen)
        if self.ticks >= 3 && self.updated_from.is_some() && !self.toast.visible && !self.notes_held() {
            if let Some(old) = self.updated_from.take() {
                let body = i18n::tf("update.done_body", &[("old", &old), ("v", util::VERSION)]);
                self.notify(&t("update.done_title"), &body, ClickAction::Updates);
            }
        }
        // two minutes after the start in real time (ticks also come from display changes, and
        // every 500 ms): the network may still be coming up
        static STARTED: std::sync::OnceLock<std::time::Instant> = std::sync::OnceLock::new();
        let settled = STARTED.get_or_init(std::time::Instant::now).elapsed().as_secs() >= 120;
        let now = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0);
        // a check that failed (no network yet) is due again an hour later, not a day; kept in
        // the stamp, so it holds when the app is closed before
        if update::CHECK_FAILED.swap(false, std::sync::atomic::Ordering::SeqCst) {
            self.cfg.update_last_check = now.saturating_sub(23 * 3600);
            self.cfg.save();
        }
        if self.cfg.update_check && settled {
            // (a stamp in the future, from a clock that ran ahead once, counts as due)
            let last = self.cfg.update_last_check;
            if (now < last || now - last >= 24 * 3600) && !update::busy() {
                self.cfg.update_last_check = now;
                self.cfg.save();
                update::check(true);
            }
        }
        if self.auto_update.is_some() && !update::busy() {
            // (no network: tried again with the next check, nothing to do for the user; "restart":
            // it is installed, and the next start says so)
            if !matches!(update::state(), update::State::Failed(code) if code != "net" && code != "restart") || self.auto_update.as_ref() == Some(&self.cfg.update_told) {
                self.auto_update = None;
            } else if !self.toast.visible && !self.notes_held() {
                let v = self.auto_update.take().unwrap_or_default();
                let body = i18n::tf("update.failed_body", &[("v", &v)]);
                self.cfg.update_told = v;
                self.cfg.save();
                self.notify(&t("update.available_title"), &body, ClickAction::Updates);
            }
        }
        if update::FOUND_AUTO.load(std::sync::atomic::Ordering::SeqCst) {
            let update::State::Available(rel) = update::state() else {
                update::FOUND_AUTO.store(false, std::sync::atomic::Ordering::SeqCst);
                return;
            };
            if self.cfg.update_auto {
                // not while something is being looked at
                let quiet = !self.popup.visible && !self.settings.shown() && !self.traffic.page.shown() && !self.drives.page.shown() && !self.fullscreen_hidden && !full_screen_app() && !lhm::installing();
                if quiet {
                    update::FOUND_AUTO.store(false, std::sync::atomic::Ordering::SeqCst);
                    log!("update: installing {} automatically", rel.version);
                    update::install();
                    self.auto_update = Some(rel.version);
                }
            } else if !self.toast.visible && !self.notes_held() {
                update::FOUND_AUTO.store(false, std::sync::atomic::Ordering::SeqCst);
                let body = i18n::tf("update.available_body", &[("v", &rel.version)]);
                self.notify(&t("update.available_title"), &body, ClickAction::Updates);
            }
        }
    }

    fn tick(&mut self) {
        self.ticks += 1;
        // the settings lost the focus while the app was busy (a click opened a panel): their
        // WM_KILLFOCUS went unhandled then, and the field would wait to be saved
        if self.settings.editing() && crate::util::debug_dump().is_none() && unsafe { windows::Win32::UI::Input::KeyboardAndMouse::GetFocus() } != self.settings.hwnd {
            self.settings.end_edit();
        }
        // taken at once (it also allows saving again), shown when no game or Do not disturb is on
        if let Some((e, copied)) = config::take_broken() {
            let key = if copied { "settings.config_error_start_body" } else { "settings.config_error_kept_body" };
            self.broken_notice = Some((key, parse_error_detail(&e)));
        }
        if let Some((key, detail)) = (self.broken_notice.is_some() && !self.toast.visible && !self.notes_held()).then(|| self.broken_notice.take()).flatten() {
            self.notify(&t("settings.config_error_title"), &i18n::tf(key, &[("err", &detail)]), ClickAction::None);
        }
        if config::changed_on_disk() {
            self.reload_changed_file();
        } else if config::unread() && Config::path().parent().is_some_and(|d| d.is_dir()) && !Config::path().exists() {
            // the folder was not there at start and has come without a settings file: a first start
            // (the administrator option saved is the guess; a later change by hand is one)
            config::read_ok();
            let _ = config::take_guessed_admin();
            self.cfg.save();
        } else if (!self.settings.dragging() && !self.settings.editing() && std::mem::take(&mut self.unsaved_drag)) || (Config::save_pending() && self.save_retry_at.elapsed() >= std::time::Duration::from_secs(30)) {
            // typed or dragged in the settings; a save that failed (a held file) tried again now and then
            self.save_retry_at = std::time::Instant::now();
            self.cfg.save();
        }
        // after the check above: its daily save must not write over a change made by hand
        self.tick_update();
        if !self.ensure_bar() {
            return;
        }
        self.sync_others();
        // floating strip over a full-screen Direct3D game would flicker through it: hide it
        // until the game is gone (the child strip on Windows 10/11 is covered anyway)
        self.check_fullscreen();
        for i in 0..self.others.len() {
            self.with_strip(i, |app| app.check_fullscreen());
        }
        // the collector reads the per-process lists and other details only while a popup (or the
        // drives window: volumes, temperatures) is open
        let want = self.popup.visible || self.drives.page.shown();
        if want != self.details {
            self.details = want;
            self.send(Cmd::Details(want));
        }
        self.send_open();
        // latency probe only while the network popup is open, and only with a configured host
        let net_open = self.popup.visible && self.popup.kind == Some(Kind::Net);
        self.ping.set(net_open, &self.cfg.ping_host);
        self.apply_ping();
        self.render();
    }

    /// Layout, draw and present the strip, and the popup, from the current metrics.
    fn render(&mut self) {
        self.render_strip();
        if self.popup.visible {
            self.render_popup(false);
        }
    }

    /// Motion is on: the user's switch and Windows' animation effects.
    fn animations(&self) -> bool {
        self.cfg.animations && anim::system_enabled()
    }

    /// TIMER_GLIDE: the next frame of the values gliding to the newest sample.
    fn glide_frame(&mut self) {
        let done = self.glider.as_ref().is_none_or(|g| g.frame().1);
        self.render_strip();
        if done {
            self.glider = None;
            unsafe {
                let _ = KillTimer(self.hidden, TIMER_GLIDE);
            }
        }
    }

    /// The pointer moved over the strip (client coords): highlight the widget under it.
    fn hover_move(&mut self, x: i32, y: i32) {
        if !self.hover_tracked {
            let mut tme = TRACKMOUSEEVENT { cbSize: std::mem::size_of::<TRACKMOUSEEVENT>() as u32, dwFlags: TME_LEAVE, hwndTrack: self.bar, dwHoverTime: 0 };
            self.hover_tracked = unsafe { TrackMouseEvent(&mut tme).is_ok() };
        }
        let over = self.widget_at(x, y).map(|c| c.0);
        if over != self.hover {
            self.hover = over;
            self.render_strip();
        }
    }

    /// WM_MOUSELEAVE on the strip.
    fn hover_leave(&mut self) {
        self.hover_tracked = false;
        if self.hover.take().is_some() {
            self.render_strip();
        }
    }

    /// Layout, draw and present the strip only (glide frames and hover changes).
    fn render_strip(&mut self) {
        // a taskbar that keeps refusing the strip leaves it without a window: nothing to draw
        let main = self.taskbar.is_some() && !self.fullscreen_hidden && unsafe { IsWindow(self.bar).as_bool() };
        let others = self.strip_index.is_none() && !self.others.is_empty();
        if !main && !others {
            return;
        }
        // mid-glide the strip draws the in-between values: they are put into the sample for
        // this frame and the sample's own values back afterwards (no copy of all the data on
        // every frame); panels always see the sample
        let frame = self.glider.as_ref().map(|g| (g.frame().0, g.target().clone()));
        if let Some((now, _)) = &frame {
            now.apply(&mut self.metrics);
        }
        if main {
            self.draw_strip();
        }
        if others {
            for i in 0..self.others.len() {
                self.with_strip(i, |app| {
                    if app.taskbar.is_some() && !app.fullscreen_hidden && unsafe { IsWindow(app.bar).as_bool() } {
                        app.draw_strip();
                    }
                });
            }
        }
        if let Some((_, sample)) = frame {
            sample.apply(&mut self.metrics);
        }
    }

    fn draw_strip(&mut self) {
        let m: &MetricsData = &self.metrics;
        let theme = self.strip_theme();
        let tb = self.taskbar.as_ref().unwrap();
        // on a vertical taskbar the widgets are stacked top to bottom, each in a row of `h`
        let vertical = tb.vertical();
        let thick = tb.thickness();
        let h = if vertical { thick.min(theme.s(48.0)) } else { thick };
        // space between widgets and the margins of the strip (settings); s() never gives 0
        let px = |dip: u32| if dip == 0 { 0 } else { theme.s(dip as f32) };
        // the offset from the anchor in pixels: 0 is none (s() never gives 0), negative moves the
        // strip towards the anchor and takes no room
        let offset = (self.cfg.offset as f32 * theme.scale).round() as i32;
        let gap = px(self.cfg.widget_gap);
        let (edge_l, edge_r) = (px(self.cfg.edge_left), px(self.cfg.edge_right));
        // a vertical taskbar keeps its fixed margin above and below
        let edge = theme.s(6.0);
        // natural widths; a chart marked as stretched (vertical taskbar) grows later to fill
        // what is left of its row
        let mut widths: Vec<i32> = Vec::with_capacity(self.widgets.len());
        for w in self.widgets.iter() {
            widths.push(w.width(&mut self.canvas, &theme, m));
        }
        let mut visible: Vec<(usize, i32)> = widths.iter().cloned().enumerate().filter(|(_, w)| *w > 0).collect();
        // Windows 11 fit: (span index 0 = left / 1 = right, span) the strip goes into
        let mut fit_span: Option<(usize, (i32, i32))> = None;
        let stretched = |i: usize| vertical && self.cfg.widgets.get(i).is_some_and(|n| self.cfg.stretched.contains(n));
        // cells: (widget index, main-axis start, cross-axis start, width)
        let mut cells: Vec<(usize, i32, i32, i32)> = Vec::with_capacity(visible.len());
        let total = if vertical {
            // flow layout: a row takes the next widgets while they fit side by side, rows are
            // `h` tall; stretched charts share what is left of their row, other rows are centred
            let avail = (thick - edge_l - edge_r).max(1);
            // only as many rows as fit above the notification area (the rest wait, as on a
            // horizontal taskbar)
            let room = tb.vertical_room() - offset.max(0);
            let (mut row_y, mut row_x, mut row_start) = (edge, edge_l, 0usize);
            let mut rows: Vec<(usize, usize)> = Vec::new();
            for (i, w) in &visible {
                // wider than the taskbar (many CPU threads on a narrow one): cut off it would show
                // part of its values; it waits, as on a horizontal taskbar (a stretched chart fits;
                // when none fits, one stays cut off: an empty strip has nothing to click)
                // (a few pixels over are cut, as before: the frame's margin)
                let fits = |j: usize, v: i32| v <= avail + theme.s(4.0) || stretched(j);
                if !fits(*i, *w) && visible.iter().any(|&(j, v)| fits(j, v)) {
                    continue;
                }
                let cw = (*w).min(avail);
                if row_x > edge_l && row_x + cw > edge_l + avail {
                    if row_y + 2 * h + gap + edge > room {
                        break;
                    }
                    rows.push((row_start, cells.len()));
                    row_y += h + gap;
                    row_x = edge_l;
                    row_start = cells.len();
                }
                cells.push((*i, row_y, row_x, cw));
                row_x += cw + gap;
            }
            if row_x > edge_l {
                rows.push((row_start, cells.len()));
            }
            visible.retain(|(i, _)| cells.iter().any(|c| c.0 == *i));
            for (a, b) in rows {
                let used: i32 = cells[a..b].iter().map(|c| c.3).sum::<i32>() + gap * (b - a - 1) as i32;
                let n_stretch = cells[a..b].iter().filter(|c| stretched(c.0)).count() as i32;
                if n_stretch > 0 {
                    // give the spare width to the stretched charts and lay the row out again
                    let share = (avail - used) / n_stretch;
                    let mut x = edge_l;
                    for c in &mut cells[a..b] {
                        if stretched(c.0) {
                            c.3 += share;
                        }
                        c.2 = x;
                        x += c.3 + gap;
                    }
                } else {
                    let shift = (avail - used) / 2;
                    for c in &mut cells[a..b] {
                        c.2 += shift;
                    }
                }
            }
            if cells.is_empty() { edge * 2 } else { row_y + h + edge }
        } else {
            // Windows 11: only as many widgets as fit between the task list and the tray (or left
            // of the task list); the trailing ones wait until there is room again
            // (Windows 10: between Start, Search and Task View and the tray, the task list shrinks)
            let spans = match (self.items.as_ref().and_then(|w| w.get()), tb.rebar_original()) {
                (Some(occ), _) => Some(taskbar::free_spans(tb.client(), tb.notify_left(), occ, tb.origin_x(), theme.s(4.0))),
                (None, Some(o)) => Some([(o.left, tb.notify_left()); 2]),
                (None, None) => None,
            };
            if let Some(spans) = spans {
                let prefer = if self.cfg.position == "left" { 0 } else { 1 };
                let ws: Vec<i32> = visible.iter().map(|v| v.1).collect();
                // (the offset from the anchor takes room from the span too)
                let (n, span) = taskbar::fit(&ws, (edge_l + offset.max(0), edge_r), gap, spans, prefer);
                let sig = format!("{n}/{} in {:?}", ws.len(), spans[span]);
                if sig != self.fit_sig {
                    log!("fit: {n} of {} widgets, span {:?} ({})", ws.len(), spans[span], if span == 0 { "left" } else { "right" });
                    self.fit_sig = sig;
                }
                visible.truncate(n);
                fit_span = Some((span, spans[span]));
            }
            let mut x = edge_l;
            for (i, w) in &visible {
                cells.push((*i, x, 0, *w));
                x += w + gap;
            }
            if cells.is_empty() { taskbar::empty_len((edge_l, edge_r), offset, fit_span.map(|f| f.1)) } else { x - gap + edge_r }
        };

        let (cw, ch) = if vertical { (thick.max(1), total.max(1)) } else { (total.max(1), h.max(1)) };
        self.canvas.resize(cw, ch);
        self.canvas.clear();
        // alpha 0 pixels are transparent to hit-testing on layered windows: keep the strip clickable
        self.canvas.fill_rect(0, 0, cw, ch, Color::rgba(0, 0, 0, 1));
        let y = (h - theme.inner_h) / 2;
        self.layout.clear();
        // one line per layout change so tests and bug reports can find the widgets
        let sig: Vec<String> = visible.iter().map(|(i, w)| format!("{:?}@{}", self.widgets[*i].kind(), w)).collect();
        let sig = sig.join(" ");
        if sig != self.layout_sig {
            self.layout_sig = sig.clone();
            log!("layout: {sig}");
        }
        for (i, main, cross, w) in &cells {
            let (wx, wy) = if vertical { (*cross, main + y) } else { (*main, y) };
            // a stretched chart is drawn with the chart width that fills its cell
            let mut fitted;
            let th: &Theme = if stretched(*i) {
                fitted = theme.clone();
                fitted.chart_w = ((w - widgets::label_width(&theme)) as f32 / theme.scale).max(10.0);
                &fitted
            } else {
                &theme
            };
            if self.hover == Some(*i) && self.drag.is_none() {
                // a soft plate behind the widget under the pointer, like taskbar buttons
                let plate = if self.is_light() { Color::rgba(0, 0, 0, 14) } else { Color::rgba(255, 255, 255, 20) };
                let inset = theme.s(3.0);
                let r = theme.s(4.0) as f32;
                // the plate keeps its usual margin, however wide the gaps are set
                let pad = gap.clamp(theme.s(4.0), theme.s(6.0));
                if vertical {
                    self.canvas.fill_round_rect(cross - pad / 2 + 1, *main - pad / 2 + 1, w + pad - 2, h + pad - 2, r, plate);
                } else {
                    self.canvas.fill_round_rect(main - pad / 2 + 1, inset, w + pad - 2, h - inset * 2, r, plate);
                }
            }
            self.widgets[*i].draw(&mut self.canvas, wx, wy, th, m);
            let cell = if vertical {
                (main - gap / 2, main + h + gap / 2, cross - gap / 2, cross + w + gap / 2)
            } else {
                (main - gap / 2, main + w + gap / 2, 0, h)
            };
            self.layout.push((*i, self.widgets[*i].kind(), cell.0, cell.1, cell.2, cell.3));
        }
        if let Some(d) = self.drag.as_ref().filter(|d| d.active) {
            // dim the dragged widget and mark the insertion slot nearest to the pointer
            if let Some((_, _, x0, x1, q0, q1)) = self.layout.iter().find(|(i, ..)| *i == d.widget) {
                let bg = if self.is_light() { Color::rgba(255, 255, 255, 140) } else { Color::rgba(0, 0, 0, 140) };
                if vertical {
                    self.canvas.fill_rect(*q0 + gap / 2, *x0 + gap / 2, q1 - q0 - gap, x1 - x0 - gap, bg);
                } else {
                    self.canvas.fill_rect(*x0 + gap / 2, y, x1 - x0 - gap, theme.inner_h, bg);
                }
            }
            let slot = self.drop_slot(d.cur_x, d.cur_y);
            if vertical {
                if let Some((mx, y0, y1)) = self.slot_marker_vertical(slot, gap) {
                    self.canvas.fill_rect(mx - 1, y0, theme.s(2.0), y1 - y0, theme.accent);
                }
            } else {
                let slot_x = self.slot_x(slot, total);
                self.canvas.fill_rect(slot_x - 1, y - theme.s(2.0), theme.s(2.0), theme.inner_h + theme.s(4.0), theme.accent);
            }
        }

        // the span decides the side: the configured one, or the other when only that one has room
        let (position, span) = match fit_span {
            Some((0, s)) => ("left", Some(s)),
            Some((_, s)) => ("right", Some(s)),
            None => (self.cfg.position.as_str(), None),
        };
        let rc = tb.place(self.bar, total, position, offset, span);
        if self.ticks == 1 {
            log!("placed bar at {:?}", rc);
        }
        if let Err(e) = self.canvas.present(self.bar) {
            if self.ticks % 30 == 1 {
                log!("UpdateLayeredWindow failed: {e}");
            }
        }
        // GIMBO_STATS_DEBUG_DUMP=<dir>: the strip as drawn, for checking the rendering
        if let Some(dir) = crate::util::debug_dump() {
            let name = match self.strip_index {
                Some(i) => format!("strip-{}.bmp", i + 2),
                None => "strip.bmp".to_string(),
            };
            let _ = self.canvas.save_bmp(&std::path::Path::new(&dir).join(name));
        }
    }

    /// Remember where the statistics (`traffic`) or the settings window is, saved only when it
    /// changed.
    fn keep_window_rect(&mut self, hwnd: HWND, traffic: bool) {
        let (r, slot) = if hwnd == self.drives.page.hwnd {
            (self.drives.page.place(), &mut self.cfg.drives_window)
        } else if traffic {
            (self.traffic.page.place(), &mut self.cfg.traffic_window)
        } else {
            (util::window_rect(hwnd), &mut self.cfg.settings_window)
        };
        if !r.is_empty() && *slot != r {
            *slot = r;
            self.cfg.save();
        }
    }

    fn open_settings(&mut self) {
        self.popup.hide("settings");
        settings::VERTICAL.store(self.taskbar.as_ref().is_some_and(|t| t.vertical()), std::sync::atomic::Ordering::Relaxed);
        let light = self.is_light();
        let th = self.settings_theme();
        self.settings.show(light, &self.cfg.settings_window, &th, &self.cfg, &self.metrics, admin::autostart_enabled());
    }

    /// A click in the settings window: change the config (save, apply everywhere) or act.
    fn apply_settings(&mut self, e: settings::Effect) {
        use settings::Effect;
        match e {
            Effect::Page(_) => {}
            Effect::Autostart(on) => {
                // with the admin option this asks through UAC: the prompt may stay open for long,
                // and the taskbar must not stand still meanwhile
                // one change at a time: while the prompt is open the switch still shows the old
                // state, and a second click would ask a second time
                static BUSY: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
                if BUSY.swap(true, std::sync::atomic::Ordering::SeqCst) {
                    return;
                }
                let (admin_on, owner) = (self.cfg.run_as_admin, self.settings.hwnd.0 as isize);
                let started = std::thread::Builder::new().name("autostart".into()).spawn(move || {
                    unsafe {
                        let _ = windows::Win32::System::Com::CoInitializeEx(None, windows::Win32::System::Com::COINIT_APARTMENTTHREADED);
                    }
                    if !admin::set_autostart(on, admin_on, None, HWND(owner as _)) {
                        log!("autostart change failed");
                    }
                    BUSY.store(false, std::sync::atomic::Ordering::SeqCst);
                    // the switch shows the state that came out of it
                    unsafe {
                        let _ = windows::Win32::Graphics::Gdi::InvalidateRect(HWND(owner as _), None, false);
                    }
                });
                if started.is_err() {
                    BUSY.store(false, std::sync::atomic::Ordering::SeqCst);
                }
            }
            Effect::RunAsAdmin(on) => self.set_run_as_admin(on),
            // handled in settings_wndproc: menus, dialogs, message boxes and opened programs must
            // not run while the app is borrowed
            Effect::Open(_) | Effect::OpenText(_) | Effect::LanguageMenu | Effect::ConfigExport | Effect::ConfigImport | Effect::ConfigReset => {}
            // on a thread of their own; the settings window repaints as they go
            Effect::LhmCheck => lhm::check(),
            Effect::UpdateCheck => update::check(false),
            Effect::UpdateInstall => update::install(),
            Effect::LhmInstall => lhm::install(),
            // handled by the settings window itself
            Effect::Focus(_) | Effect::OpenPicker(..) | Effect::OpenPickerShown(..) | Effect::ClosePicker | Effect::PickSv | Effect::PickHue | Effect::PickColor(_) | Effect::Slide(_) | Effect::Fold(_) => {}
            Effect::Cfg(f) => {
                let before = self.cfg.clone();
                f(&mut self.cfg);
                if before.external_ip && !self.cfg.external_ip {
                    extip::clear();
                }
                if self.cfg.alerts != before.alerts {
                    self.alerts.reset_changed(&before.alerts, &self.cfg.alerts);
                }
                self.follow_mode(&before.mode, "chosen in the settings");
                if self.settings.dragging() || self.settings.editing() {
                    // a colour or a slider being dragged, a text being typed: shown at once,
                    // written to the file when the mouse lets go or on the next tick (not with every key)
                    self.apply_cfg(false);
                    self.unsaved_drag = true;
                } else {
                    self.after_config_change();
                }
            }
        }
        self.settings.invalidate();
    }

    /// The option "Run as administrator" with the rights already there, or off (the rights stay
    /// until the next start). Turning it on without them goes through `run_as_admin_on`.
    fn set_run_as_admin(&mut self, on: bool) {
        let autostart = admin::autostart_enabled();
        self.cfg.run_as_admin = on;
        self.cfg.save();
        // moved to or from the logon task on a thread: that may ask through UAC and wait
        // (not from a copy that is not installed, in a folder any program can change: the task
        // is the installed copy's, and the Run entry would point at this one)
        if autostart && !admin::unsafe_portable() {
            self.apply_settings(settings::Effect::Autostart(true));
        }
    }

    /// Save the config and bring everything in line with it.
    fn after_config_change(&mut self) {
        self.apply_cfg(true);
    }

    /// Everything that follows the config, after a change; `save` writes it as well.
    fn apply_cfg(&mut self, save: bool) {
        self.cfg.sanitize();
        let lang_before = i18n::current();
        i18n::set_language(&self.cfg.language);
        if i18n::current() != lang_before {
            // the content follows by itself, the title bars of the open windows not
            for (hwnd, key) in [(self.settings.hwnd, "settings.title"), (self.traffic.page.hwnd, "traffic.title"), (self.drives.page.hwnd, "drives.title")] {
                if unsafe { IsWindow(hwnd).as_bool() } {
                    let title = wide(&t(key));
                    unsafe {
                        let _ = SetWindowTextW(hwnd, pcwstr(&title));
                    }
                }
            }
        }
        canvas::set_font_family(&self.cfg.font_family);
        self.popup.opacity = backdrop::Opacity::from_config(&self.cfg.popup_opacity);
        if save {
            self.cfg.save();
        }
        self.widgets = widgets::build(&self.cfg.widgets);
        self.reconfigure();
        self.tick();
    }

    /// Where the settings menu opens: flush against the taskbar on the side away from the
    /// screen edge, so it never covers the strip, whatever the DPI. The pointer only picks the
    /// position along the taskbar.
    fn menu_anchor(&self) -> (POINT, TRACK_POPUP_MENU_FLAGS) {
        let mut pt = POINT::default();
        unsafe {
            let _ = GetCursorPos(&mut pt);
        }
        let Some(tb) = self.taskbar.as_ref() else { return (pt, TPM_LEFTALIGN | TPM_BOTTOMALIGN) };
        let mut rc = RECT::default();
        let mut mi = MONITORINFO { cbSize: std::mem::size_of::<MONITORINFO>() as u32, ..Default::default() };
        unsafe {
            let _ = GetWindowRect(tb.tray, &mut rc);
            let _ = GetMonitorInfoW(MonitorFromWindow(tb.tray, MONITOR_DEFAULTTONEAREST), &mut mi);
        }
        let mon = mi.rcMonitor;
        if tb.vertical() {
            if rc.left <= mon.left + 10 {
                (POINT { x: rc.right, y: pt.y }, TPM_LEFTALIGN | TPM_BOTTOMALIGN)
            } else {
                (POINT { x: rc.left, y: pt.y }, TPM_RIGHTALIGN | TPM_BOTTOMALIGN)
            }
        } else if rc.top > mon.top + 10 {
            (POINT { x: pt.x, y: rc.top }, TPM_LEFTALIGN | TPM_BOTTOMALIGN)
        } else {
            (POINT { x: pt.x, y: rc.bottom }, TPM_LEFTALIGN | TPM_TOPALIGN)
        }
    }

    /// Bar-client (x, y) as (position along the strip, position across it).
    fn axes(&self, x: i32, y: i32) -> (i32, i32) {
        if self.taskbar.as_ref().is_some_and(|t| t.vertical()) {
            (y, x)
        } else {
            (x, y)
        }
    }

    /// The placed widget under bar-client (x, y).
    fn widget_at(&self, x: i32, y: i32) -> Option<(usize, Kind, i32, i32, i32, i32)> {
        let (m, c) = self.axes(x, y);
        self.layout.iter().find(|(_, _, a, b, c0, c1)| m >= *a && m < *b && c >= *c0 && c < *c1).cloned()
    }

    /// Open the detail panel of `kind` as if its widget was clicked. Without that widget on the
    /// strip: Task Manager for CPU and memory (an alert card names a program the user wants to
    /// look at), the statistics for the network (data cap), else nothing.
    fn open_panel(&mut self, kind: Kind) {
        if self.popup.visible && self.popup.kind == Some(kind) {
            return;
        }
        // the click on the card or banner just hid a panel: opening it is no toggle
        self.popup.hidden_at = None;
        if !self.click_widget(kind) {
            match kind {
                Kind::Cpu | Kind::Mem => open_taskmgr(),
                Kind::Net => self.open_traffic(),
                _ => {}
            }
        }
    }

    /// The strip shows a widget of `kind` (no strip window, the taskbar refused it: its last
    /// layout is stale).
    fn on_strip(&self, kind: Kind) -> bool {
        unsafe { IsWindow(self.bar) }.as_bool() && self.layout.iter().any(|(_, k, ..)| *k == kind)
    }

    /// Click the middle of the first widget of `kind` on the strip; false when there is none.
    fn click_widget(&mut self, kind: Kind) -> bool {
        if !self.on_strip(kind) {
            return false;
        }
        let Some((_, _, p0, p1, q0, q1)) = self.layout.iter().find(|(_, k, ..)| *k == kind).copied() else { return false };
        let (m, c) = ((p0 + p1) / 2, (q0 + q1) / 2);
        let (x, y) = if self.taskbar.as_ref().is_some_and(|t| t.vertical()) { (c, m) } else { (m, c) };
        self.click(x, y);
        true
    }

    /// Left click on the strip at bar-client (x, y).
    fn click(&mut self, x: i32, y: i32) {
        let Some((wi, kind, p0, p1, q0, q1)) = self.widget_at(x, y) else { return };
        let Some(tb) = self.taskbar.as_ref() else { return };
        let mut bar_rc = RECT::default();
        let mut tray_rc = RECT::default();
        unsafe {
            let _ = GetWindowRect(self.bar, &mut bar_rc);
            let _ = GetWindowRect(tb.tray, &mut tray_rc);
        }
        let anchor = if tb.vertical() {
            RECT { left: bar_rc.left + q0, top: bar_rc.top + p0, right: bar_rc.left + q1, bottom: bar_rc.top + p1 }
        } else {
            RECT { left: bar_rc.left + p0, top: bar_rc.top, right: bar_rc.left + p1, bottom: bar_rc.bottom }
        };
        if self.popup_tray != tb.tray {
            // the popup belongs to the strip on another taskbar: it opens anew at this one (and
            // with this monitor's DPI) instead of closing or staying over there
            self.popup.hide("other taskbar");
            self.popup.hidden_at = None;
            self.popup.kind = None;
        }
        self.popup_tray = tb.tray;
        if self.popup.toggle(kind, wi, anchor, tray_rc) {
            // the collector starts the per-process lists now; the popup shows "collecting"
            // for the moment until that sample arrives
            self.details = true;
            // which window first: the collector fetches only what it shows
            self.send_open();
            self.send(Cmd::BeginDetails);
            self.render_popup(true);
        }
    }

    /// Tell the collector which windows are open: the sensor helper and the details read only
    /// what they show (the drives window: volumes, SMART).
    fn send_open(&mut self) {
        let open = (if self.popup.visible { self.popup.kind } else { None }, self.drives.page.shown());
        if open != self.helper_popup {
            self.helper_popup = open;
            self.send(Cmd::Popup(open.0, open.1));
        }
    }

    /// Insertion slot (0..=visible count) whose boundary is nearest to bar-client x.
    fn drop_slot(&self, x: i32, y: i32) -> usize {
        if self.taskbar.as_ref().is_some_and(|t| t.vertical()) {
            return self.drop_slot_vertical(x, y);
        }
        let mut best = 0usize;
        let mut best_d = i32::MAX;
        for (k, (_, _, x0, ..)) in self.layout.iter().enumerate() {
            let d = (x - x0).abs();
            if d < best_d {
                best_d = d;
                best = k;
            }
        }
        if let Some((_, _, _, x1, ..)) = self.layout.last() {
            if (x - x1).abs() < best_d {
                best = self.layout.len();
            }
        }
        best
    }

    /// Vertical taskbar: the row under the pointer first (nearest row centre), then the boundary
    /// in that row nearest to x, so a widget can also be moved left / right within its row.
    fn drop_slot_vertical(&self, x: i32, y: i32) -> usize {
        if self.layout.is_empty() {
            return 0;
        }
        let row_p0 = self.layout.iter().map(|c| (c.2, c.3)).min_by_key(|(p0, p1)| (y - (p0 + p1) / 2).abs()).map(|(p0, _)| p0).unwrap_or(0);
        let row: Vec<(usize, &(usize, Kind, i32, i32, i32, i32))> = self.layout.iter().enumerate().filter(|(_, c)| c.2 == row_p0).collect();
        let mut best = row[0].0;
        let mut best_d = i32::MAX;
        for (k, c) in &row {
            let d = (x - c.4).abs();
            if d < best_d {
                best_d = d;
                best = *k;
            }
        }
        if let Some((k, c)) = row.last() {
            if (x - c.5).abs() < best_d {
                best = k + 1;
            }
        }
        best
    }

    /// Vertical taskbar: the insertion marker for `slot` as (x, y0, y1) in bar coords.
    fn slot_marker_vertical(&self, slot: usize, gap: i32) -> Option<(i32, i32, i32)> {
        let (c, x) = match self.layout.get(slot) {
            Some(c) => (c, c.4),
            None => {
                let c = self.layout.last()?;
                (c, c.5)
            }
        };
        Some((x, c.2 + gap / 2, c.3 - gap / 2))
    }

    /// x of a slot boundary in bar-client coords.
    fn slot_x(&self, slot: usize, total: i32) -> i32 {
        match self.layout.get(slot) {
            // x0 already sits in the middle of the gap before the widget
            Some((_, _, x0, ..)) => (*x0).max(1),
            None => self.layout.last().map(|(_, _, _, x1, ..)| *x1).unwrap_or(total).min(total - 2),
        }
    }

    fn drag_start(&mut self, x: i32, y: i32) {
        let Some((i, ..)) = self.widget_at(x, y) else { return };
        self.drag = Some(Drag { widget: i, start_x: x, start_y: y, cur_x: x, cur_y: y, active: false });
        unsafe {
            SetCapture(self.bar);
        }
    }

    fn drag_move(&mut self, x: i32, y: i32) {
        let threshold = self.theme().s(6.0);
        let Some(d) = self.drag.as_mut() else { return };
        d.cur_x = x;
        d.cur_y = y;
        // either direction counts: on a vertical taskbar a widget may move within its row
        if !d.active && ((x - d.start_x).abs() >= threshold || (y - d.start_y).abs() >= threshold) {
            d.active = true;
            self.popup.hide("drag");
        }
        if d.active {
            self.render();
        }
    }

    /// Button released: finish a drag (reorder) or treat it as a click.
    fn drag_end(&mut self, x: i32, y: i32) {
        unsafe {
            let _ = ReleaseCapture();
        }
        let Some(d) = self.drag.take() else { return };
        if !d.active {
            self.click(x, y);
            return;
        }
        let slot = self.drop_slot(x, y);
        let from = d.widget;
        let to = match self.layout.get(slot) {
            Some((i, ..)) => *i,
            // after the last one shown, not behind the ones that did not fit (they are cut off)
            None => self.layout.last().map_or(self.widgets.len(), |c| c.0 + 1),
        };
        if to != from && to != from + 1 && from < self.cfg.widgets.len() {
            let name = self.cfg.widgets.remove(from);
            let insert_at = if to > from { to - 1 } else { to };
            self.cfg.widgets.insert(insert_at.min(self.cfg.widgets.len()), name);
            self.cfg.save();
            self.widgets = widgets::build(&self.cfg.widgets);
            // the widget list in the settings shows the new order (and its buttons act on it)
            self.settings.invalidate();
            log!("widgets reordered: {}", self.cfg.widgets.join(", "));
            // the highlight was on the old place: set again by the next mouse move
            self.hover = None;
        }
        self.render();
    }

    /// floating mode: a shell event happened; check the z-order now and keep checking every 16 ms
    /// for a short while, since the taskbar is raised slightly after the event.
    fn shell_event(&mut self) {
        self.raise_bar();
        if self.zburst == 0 {
            unsafe {
                SetTimer(self.hidden, TIMER_ZBURST, 16, None);
            }
        }
        self.zburst = ZBURST_TICKS;
    }

    /// Back from sleep: the collector samples again, alerts start afresh.
    fn on_resume(&mut self) {
        self.send(Cmd::Resume);
        self.alerts.reset();
        self.tick();
    }

    /// Read the taskbar buttons again now (every strip), not at the next 30-second round.
    fn poke_items(&self) {
        for w in self.items.iter().chain(self.others.iter().filter_map(|s| s.items.as_ref())) {
            w.poke();
        }
    }

    /// floating mode: put the strip back on top, but only when the taskbar actually covers it
    /// (an unconditional SetWindowPos would generate reorder events and feed the hook forever).
    fn raise_bar(&mut self) {
        self.raise_one();
        for i in 0..self.others.len() {
            self.with_strip(i, |app| app.raise_one());
        }
    }

    /// `raise_bar` for the strip swapped in.
    fn raise_one(&mut self) {
        let Some(tb) = self.taskbar.as_ref() else { return };
        if !tb.floating || self.drag.is_some() || self.fullscreen_hidden {
            return;
        }
        unsafe {
            if IsWindow(self.bar).as_bool() && tb.covers(self.bar) {
                let _ = SetWindowPos(self.bar, HWND_TOPMOST, 0, 0, 0, 0, SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE);
            }
        }
    }

    /// config.toml was changed by hand (or by a sync tool): take it over. A file with a mistake
    /// is left as it is and the settings stay as they were; a notification says where it is.
    fn reload_changed_file(&mut self) {
        let text = match config::read_text(&Config::path()) {
            Ok(text) => text,
            Err(e) => {
                // locked by a backup, sync or virus scanner: tried again on the next tick
                if !config::read_failed() {
                    log!("config.toml changed on disk but cannot be read yet: {e}");
                }
                return;
            }
        };
        // the guess from a file locked at the start ends with this read, also when it does not
        // parse: a value typed by hand later is a change by hand
        let guessed = config::take_guessed_admin();
        match Config::parse(&text) {
            Ok(mut c) => {
                log!("config.toml changed on disk: taken over");
                config::read_ok();
                // fixed by hand meanwhile: the old notice is no longer true
                self.broken_notice = None;
                // the administrator option moves the logon task: off as in the settings; on only
                // there (it asks through UAC and warns about unsafe folders)
                let wanted = c.run_as_admin;
                c.run_as_admin = self.cfg.run_as_admin;
                self.apply_config(c, false);
                if wanted != self.cfg.run_as_admin {
                    if wanted && guessed {
                        // locked at the start: the file's value was set in the settings, the one
                        // in use only a guess (no task is made for it here)
                        self.cfg.run_as_admin = true;
                    } else if wanted {
                        log!("config.toml: run_as_admin turned on by hand, kept off (the settings turn it on)");
                        self.cfg.save();
                    } else {
                        self.set_run_as_admin(false);
                    }
                }
            }
            Err(e) => {
                let detail = parse_error_detail(&e.to_string());
                log!("config.toml changed on disk but does not parse, kept the settings: {detail}");
                // the next save writes the settings in use over the file: the edited version
                // stays as config.toml.bad so nothing typed is lost, or else the file stays
                let kept = config::faulty_file(&Config::path(), &text);
                if kept {
                    // at once: a restart before the next save would start with the defaults
                    self.cfg.save();
                }
                let key = if kept { "settings.config_error_body" } else { "settings.config_error_kept_body" };
                self.broken_notice = Some((key, detail));
            }
        }
    }

    /// Take over a whole config (restored, reset, or changed in the file) and apply it
    /// everywhere like a change in the settings window; `save` writes it to config.toml.
    fn apply_config(&mut self, c: Config, save: bool) {
        let before = std::mem::replace(&mut self.cfg, c);
        if before.external_ip && !self.cfg.external_ip {
            extip::clear();
        }
        if self.cfg.alerts != before.alerts {
            self.alerts.reset_changed(&before.alerts, &self.cfg.alerts);
        }
        self.follow_mode(&before.mode, "chosen in the settings file");
        self.apply_cfg(save);
        self.settings.invalidate();
    }

    /// Restored from a backup or reset: the file so far is kept first, as config-<time>.bak (one
    /// per restore, so trying two backups in a row still leaves the first settings). False:
    /// nothing changed, the file could not be read since the start and still cannot.
    fn replace_config(&mut self, c: Config, why: &str) -> bool {
        let path = Config::path();
        let kept = config::kept_copy(&path, "bak");
        let release = || {
            // the administrator option is now the user's choice, no longer a guess
            config::read_ok();
            let _ = config::take_guessed_admin();
        };
        match std::fs::copy(&path, &kept) {
            // chosen by the user, the old file kept: saved even when that file could not be read
            Ok(_) => release(),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => release(),
            // held by a scanner for a moment: the settings in use are what it holds (it was read),
            // kept in its place before it is saved over
            Err(e) if !config::unread() => {
                let written = self.cfg.to_document().map_err(|e| e.to_string()).and_then(|d| std::fs::write(&kept, d).map_err(|e| e.to_string()));
                if let Err(w) = written {
                    log!("config: no backup of the old file ({e}; {w})");
                }
            }
            // never read, so not saved over: the new settings would be gone at the next start
            Err(e) => {
                log!("config not {why}: the file is in use ({e})");
                return false;
            }
        }
        log!("config {why}");
        self.apply_config(c, true);
        true
    }

    fn shutdown(mut self) {
        if self.unsaved_drag || Config::save_pending() {
            self.cfg.save();
        }
        unsafe {
            let _ = DestroyWindow(self.popup.hwnd);
            let _ = DestroyWindow(self.toast.hwnd);
            let _ = DestroyWindow(self.settings.hwnd);
            if IsWindow(self.bar).as_bool() {
                let _ = DestroyWindow(self.bar);
            }
        }
        if let Some(tb) = &self.taskbar {
            tb.restore();
        }
        self.drop_others();
        // stopped first: its last tick and the bytes since go into the file too
        if let Some(c) = self.collector.take() {
            c.stop();
        }
        traffic::save();
        // a real-time trace session would outlive the process
        metrics::netproc::stop();
    }
}

unsafe extern "system" fn shell_event_proc(
    _hook: windows::Win32::UI::Accessibility::HWINEVENTHOOK,
    event: u32,
    hwnd: HWND,
    id_object: i32,
    _id_child: i32,
    _thread: u32,
    _time: u32,
) {
    // object events for child objects (buttons, list items, the caret...) are noise
    if event >= EVENT_OBJECT_SHOW && id_object != OBJID_WINDOW.0 {
        return;
    }
    if event == EVENT_OBJECT_LOCATIONCHANGE {
        // only the taskbar itself moving (sliding in or out): the strip follows at once
        with_app(|app| {
            // not while it changes size or edge (the Windows 10 task list would be shrunk with
            // the old measures); every strip, an open panel stays as it is
            if app.taskbar.as_ref().is_some_and(|t| t.alive() && (t.tray == hwnd || app.others.iter().any(|s| s.tray() == hwnd))) {
                app.render_strip();
            }
        });
        return;
    }
    with_app(|app| app.shell_event());
}

unsafe extern "system" fn hidden_wndproc(hwnd: HWND, msg: u32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
    match msg {
        collector::WM_APP_DATA => {
            if with_app(|app| app.on_data()).is_none() {
                // the app is busy in a modal loop: the collector posts only once until the
                // sample is taken, so take it as soon as the app is free again
                unsafe {
                    SetTimer(hwnd, TIMER_DATA_RETRY, 100, None);
                }
            }
            LRESULT(0)
        }
        WM_TIMER => {
            match wparam.0 {
                TIMER_ZORDER => {
                    with_app(|app| app.raise_bar());
                }
                TIMER_ZBURST => {
                    with_app(|app| {
                        app.raise_bar();
                        app.zburst = app.zburst.saturating_sub(1);
                        if app.zburst == 0 {
                            unsafe {
                                let _ = KillTimer(app.hidden, TIMER_ZBURST);
                            }
                        }
                    });
                }
                TIMER_WATCH => {
                    // samples drive the strip; without them (suspended, collector busy) the
                    // strip is still re-attached when Explorer came back. on_data also takes a
                    // sample whose message was missed, then ticks.
                    with_app(|app| {
                        if app.last_data.elapsed().as_millis() as u32 >= WATCH_MS {
                            app.on_data();
                        }
                    });
                }
                TIMER_DATA_RETRY => {
                    if with_app(|app| app.on_data()).is_some() {
                        unsafe {
                            let _ = KillTimer(hwnd, TIMER_DATA_RETRY);
                        }
                    }
                }
                TIMER_RESUME_RETRY => {
                    if with_app(App::on_resume).is_some() {
                        unsafe {
                            let _ = KillTimer(hwnd, TIMER_RESUME_RETRY);
                        }
                    }
                }
                TIMER_NET_SETTLE => {
                    unsafe {
                        let _ = KillTimer(hwnd, TIMER_NET_SETTLE);
                    }
                    NET_SETTLING.store(false, std::sync::atomic::Ordering::Relaxed);
                    extip::invalidate();
                    with_app(|app| app.send(Cmd::RefreshNet));
                }
                TIMER_GLIDE => {
                    with_app(|app| app.glide_frame());
                }
                _ => {}
            }
            LRESULT(0)
        }
        WM_APP_OPEN_SETTINGS => {
            with_app(|app| app.open_settings());
            LRESULT(0)
        }
        update::WM_APP_UPDATE_RESTART => {
            // the new version is in place: it starts once this one has ended
            if update::start_new_version() {
                PostQuitMessage(0);
            } else {
                update::restart_failed();
            }
            LRESULT(0)
        }
        taskbar_uia::WM_APP_TASKBAR_ITEMS => {
            with_app(|app| {
                // (each strip hidden for full screen is left out on its own)
                app.render();
            });
            LRESULT(0)
        }
        metrics::net::WM_APP_NET => {
            // one look at the interfaces (and the external IP) 2 s after the first notice of a
            // burst, however long the burst goes on
            if !NET_SETTLING.swap(true, std::sync::atomic::Ordering::Relaxed) {
                // (no timer: no flag left set for good, the next notice tries again)
                if unsafe { SetTimer(hwnd, TIMER_NET_SETTLE, 2000, None) } == 0 {
                    NET_SETTLING.store(false, std::sync::atomic::Ordering::Relaxed);
                }
            }
            LRESULT(0)
        }
        winnotify::WM_APP_NOTIFY_CLICK => {
            // a notification shown by Windows was clicked (it may be an older one)
            let id = wparam.0 as u32;
            let uri = with_app(|app| {
                let action = app.notified.iter().find(|n| n.0 == id).map(|n| n.1).unwrap_or(ClickAction::None);
                app.run_click(action)
            })
            .flatten();
            if let Some(uri) = uri {
                shell_open(uri);
            }
            LRESULT(0)
        }
        WM_APP_EXTIP => {
            with_app(|app| {
                if app.popup.visible && app.popup.kind == Some(Kind::Net) {
                    app.render_popup(false);
                }
            });
            LRESULT(0)
        }
        WM_POWERBROADCAST => {
            match wparam.0 {
                PBT_APMSUSPEND => {
                    log!("system suspending");
                    traffic::save();
                    with_app(|app| {
                        app.popup.hide("suspend");
                        app.send(Cmd::Suspend);
                    });
                }
                // sent on every resume (a resume by the user also sends PBT_APMRESUMESUSPEND)
                PBT_APMRESUMEAUTOMATIC => {
                    log!("system resumed");
                    if with_app(App::on_resume).is_none() {
                        unsafe {
                            SetTimer(hwnd, TIMER_RESUME_RETRY, 100, None);
                        }
                    }
                }
                _ => {}
            }
            LRESULT(1)
        }
        // light / dark switch, accent colour, taskbar size or a monitor change: redraw now
        WM_SETTINGCHANGE | WM_THEMECHANGED | WM_DWMCOLORIZATIONCOLORCHANGED | WM_DISPLAYCHANGE => {
            // (the task buttons move with a new resolution or scaling: read them again now)
            with_app(|app| {
                app.poke_items();
                app.tick();
                // an open settings window follows too (light / dark, a taskbar moved to the side)
                if app.settings.visible {
                    settings::VERTICAL.store(app.taskbar.as_ref().is_some_and(|t| t.vertical()), std::sync::atomic::Ordering::Relaxed);
                    crate::util::title_bar(app.settings.hwnd, app.is_light());
                    app.settings.invalidate();
                }
            });
            unsafe { DefWindowProcW(hwnd, msg, wparam, lparam) }
        }
        WM_QUERYENDSESSION => LRESULT(1),
        WM_ENDSESSION => {
            if wparam.0 != 0 {
                // the session ends without our message loop finishing: put the taskbar back now
                log!("session ending");
                // the collector keeps running: Windows may let the app live on (a restart
                // manager asking it to close), and the time to answer is short
                traffic::save();
                with_app(|app| {
                    // shutdown() does not run: a typed value or a failed save is written now
                    if app.unsaved_drag || Config::save_pending() {
                        app.cfg.save();
                    }
                    if let Some(tb) = &app.taskbar {
                        tb.restore();
                    }
                });
            }
            LRESULT(0)
        }
        WM_CLOSE => {
            unsafe {
                let _ = DestroyWindow(hwnd);
            }
            LRESULT(0)
        }
        WM_DESTROY => {
            unsafe { PostQuitMessage(0) };
            LRESULT(0)
        }
        _ => {
            let (created, shellhook) = with_app(|app| (app.wm_taskbar_created, app.wm_shellhook)).unwrap_or((0, 0));
            if shellhook != 0 && msg == shellhook {
                // HSHELL_WINDOWCREATED, HSHELL_WINDOWDESTROYED, HSHELL_WINDOWREPLACED: the task list
                // gains or loses a button
                if matches!(wparam.0, 1 | 2 | 13) {
                    with_app(|app| app.poke_items());
                }
                // HSHELL_WINDOWACTIVATED, HSHELL_RUDEAPPACTIVATED: a game going full screen hides a
                // floating strip now, not at the next reading
                if matches!(wparam.0, 4 | 0x8004) {
                    with_app(|app| {
                        app.check_fullscreen();
                        for i in 0..app.others.len() {
                            app.with_strip(i, |a| a.check_fullscreen());
                        }
                    });
                }
                return LRESULT(0);
            }
            if created != 0 && msg == created {
                log!("TaskbarCreated: explorer restarted, re-attaching");
                with_app(|app| {
                    if let Some(tb) = app.taskbar.take() {
                        if tb.alive() {
                            tb.restore();
                        }
                    }
                    // a floating strip is our own top-level window: it would stay, frozen
                    unsafe {
                        if IsWindow(app.bar).as_bool() {
                            let _ = DestroyWindow(app.bar);
                        }
                    }
                    app.bar = HWND::default();
                    app.hover = None;
                    app.hover_tracked = false;
                    app.drag = None;
                    app.drop_others();
                    app.tick();
                });
                return LRESULT(0);
            }
            unsafe { DefWindowProcW(hwnd, msg, wparam, lparam) }
        }
    }
}

unsafe extern "system" fn bar_wndproc(hwnd: HWND, msg: u32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
    // a strip on another display's taskbar: hover and click, no dragging
    if let Some(i) = with_app(|app| app.other_of(hwnd)).flatten() {
        let (x, y) = xy(lparam);
        match msg {
            WM_RBUTTONUP => {
                with_app(|app| app.menu_strip = Some(i));
                show_menu();
                with_app(|app| app.menu_strip = None);
            }
            WM_MOUSEMOVE => {
                with_app(|app| app.with_strip(i, |app| app.hover_move(x, y)));
            }
            WM_MOUSELEAVE => {
                with_app(|app| app.with_strip(i, |app| app.hover_leave()));
            }
            WM_LBUTTONUP => {
                with_app(|app| app.with_strip(i, |app| app.click(x, y)));
            }
            WM_LBUTTONDBLCLK => open_taskmgr(),
            WM_MOUSEACTIVATE => return LRESULT(MA_NOACTIVATE as isize),
            _ => return unsafe { DefWindowProcW(hwnd, msg, wparam, lparam) },
        }
        return LRESULT(0);
    }
    match msg {
        WM_RBUTTONUP => {
            show_menu();
            LRESULT(0)
        }
        // Do not let Explorer activate the taskbar (it would eat the click while our popup is foreground).
        WM_MOUSEACTIVATE => LRESULT(MA_NOACTIVATE as isize),
        WM_LBUTTONDOWN => {
            let (x, y) = xy(lparam);
            with_app(|app| app.drag_start(x, y));
            LRESULT(0)
        }
        WM_MOUSEMOVE => {
            let (x, y) = xy(lparam);
            if wparam.0 & 0x0001 != 0 {
                with_app(|app| app.drag_move(x, y));
            } else {
                with_app(|app| app.hover_move(x, y));
            }
            LRESULT(0)
        }
        WM_MOUSELEAVE => {
            with_app(|app| app.hover_leave());
            LRESULT(0)
        }
        WM_LBUTTONUP => {
            let (x, y) = xy(lparam);
            with_app(|app| app.drag_end(x, y));
            LRESULT(0)
        }
        WM_CAPTURECHANGED => {
            with_app(|app| {
                app.drag = None;
                app.render();
            });
            LRESULT(0)
        }
        WM_LBUTTONDBLCLK => {
            open_taskmgr();
            LRESULT(0)
        }
        _ => unsafe { DefWindowProcW(hwnd, msg, wparam, lparam) },
    }
}

/// What Settings > Measuring and sensors shows about the helper.
fn helper_state(m: &MetricsData) -> (bool, bool, bool, bool, bool) {
    (m.helper_enabled, m.helper_restarting, m.helper.running, m.helper.elevated, m.helper.pawnio)
}

unsafe extern "system" fn toast_wndproc(hwnd: HWND, msg: u32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
    match msg {
        WM_TIMER if wparam.0 == toast::TOAST_TIMER => {
            with_app(|app| app.toast.hide());
            LRESULT(0)
        }
        WM_LBUTTONUP => {
            let uri = with_app(|app| {
                app.toast.hide();
                let action = std::mem::replace(&mut app.toast_click, ClickAction::None);
                app.run_click(action)
            })
            .flatten();
            if let Some(uri) = uri {
                shell_open(uri);
            }
            LRESULT(0)
        }
        WM_RBUTTONUP => {
            with_app(|app| app.toast.hide());
            LRESULT(0)
        }
        WM_MOUSEACTIVATE => LRESULT(MA_NOACTIVATE as isize),
        _ => unsafe { DefWindowProcW(hwnd, msg, wparam, lparam) },
    }
}

/// The popup's shadow window: nothing to handle, it never gets input.
unsafe extern "system" fn shadow_wndproc(hwnd: HWND, msg: u32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
    unsafe { DefWindowProcW(hwnd, msg, wparam, lparam) }
}

unsafe extern "system" fn popup_wndproc(hwnd: HWND, msg: u32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
    match msg {
        // the classes have CS_DBLCLKS (the strip opens Task Manager on a double click): a quick
        // second click arrives as a double click and counts as a click here
        WM_LBUTTONDOWN | WM_LBUTTONDBLCLK => {
            let (x, y) = xy(lparam);
            let bar = with_app(|app| {
                if app.popup.press_bar(x, y) {
                    app.render_popup(false);
                    return Some(app.popup.bar_dragging());
                }
                // customising: a part is moved by dragging it
                if app.popup.press_item(x, y) {
                    return Some(true);
                }
                if let Some(action) = app.popup.click(x, y) {
                    app.popup_action(action);
                }
                None
            })
            .flatten();
            if bar == Some(true) {
                SetCapture(hwnd);
            }
            LRESULT(0)
        }
        WM_LBUTTONUP => {
            let (captured, moved) = with_app(|app| (app.popup.bar_dragging() || app.popup.item_dragging(), app.popup.release_item())).unwrap_or((false, None));
            // also when the window was hidden mid-drag (the drag is gone, the capture is not)
            if captured || unsafe { GetCapture() } == hwnd {
                let _ = ReleaseCapture();
            }
            with_app(|app| match moved {
                Some(action) => app.popup_action(action),
                // dropped where it was: the insertion line goes
                None if captured && app.popup.visible => app.render_popup(false),
                None => {}
            });
            LRESULT(0)
        }
        WM_CAPTURECHANGED => {
            with_app(|app| {
                if app.popup.release_bar() && app.popup.visible {
                    app.render_popup(false);
                }
            });
            LRESULT(0)
        }
        WM_MOUSEWHEEL => {
            let delta = ((wparam.0 >> 16) & 0xFFFF) as i16 as i32;
            with_app(|app| {
                if app.popup.visible && app.popup.wheel(delta) {
                    app.render_popup(false);
                }
            });
            LRESULT(0)
        }
        WM_SETCURSOR => {
            // hand over the rows that react to a click
            let mut pt = POINT::default();
            let _ = GetCursorPos(&mut pt);
            let _ = ScreenToClient(hwnd, &mut pt);
            let clickable = with_app(|app| app.popup.visible && app.popup.click_target(pt.x, pt.y)).unwrap_or(false);
            if clickable {
                if let Ok(c) = LoadCursorW(None, IDC_HAND) {
                    SetCursor(c);
                }
                return LRESULT(1);
            }
            DefWindowProcW(hwnd, msg, wparam, lparam)
        }
        WM_MOUSEMOVE => {
            let (x, y) = xy(lparam);
            // ask for WM_MOUSELEAVE so hover highlights go away when the mouse leaves
            let mut tme = TRACKMOUSEEVENT { cbSize: std::mem::size_of::<TRACKMOUSEEVENT>() as u32, dwFlags: TME_LEAVE, hwndTrack: hwnd, dwHoverTime: 0 };
            let _ = TrackMouseEvent(&mut tme);
            with_app(|app| {
                if app.popup.visible && app.popup.mouse_move(x, y) {
                    app.render_popup(false);
                }
            });
            LRESULT(0)
        }
        WM_MOUSELEAVE => {
            with_app(|app| {
                if app.popup.visible && app.popup.mouse_leave() {
                    app.render_popup(false);
                }
            });
            LRESULT(0)
        }
        WM_PAINT => {
            // the DWM-backed popup keeps no layered bitmap: repaint the last frame
            if with_app(|app| app.popup.paint()).is_none() {
                let mut ps = PAINTSTRUCT::default();
                BeginPaint(hwnd, &mut ps);
                let _ = EndPaint(hwnd, &ps);
            }
            LRESULT(0)
        }
        WM_ERASEBKGND => LRESULT(1),
        // the DWM-backed popup has a frame only to get the backdrop: no non-client area, no resizing
        WM_NCCALCSIZE if wparam.0 != 0 => LRESULT(0),
        WM_NCHITTEST => LRESULT(HTCLIENT as isize),
        WM_TIMER if wparam.0 == popup::ANIM_TIMER => {
            with_app(|app| app.popup.anim_step());
            LRESULT(0)
        }
        WM_TIMER if wparam.0 == popup::COPY_TIMER => {
            // copy flash frames; the render ends the timer when the flash is over
            with_app(|app| {
                if app.popup.visible {
                    app.render_popup(false);
                }
            });
            LRESULT(0)
        }
        WM_ACTIVATE => {
            if wparam.0 & 0xFFFF == 0 {
                let other = HWND(lparam.0 as *mut _);
                let mut cls = [0u16; 64];
                let n = unsafe { GetClassNameW(other, &mut cls) } as usize;
                let reason = format!("deactivated by {:?} '{}'", other, String::from_utf16_lossy(&cls[..n]));
                with_app(|app| app.popup.hide(&reason));
            }
            LRESULT(0)
        }
        WM_KEYDOWN => {
            if wparam.0 == 0x1B {
                with_app(|app| app.popup.hide("escape"));
            }
            LRESULT(0)
        }
        _ => unsafe { DefWindowProcW(hwnd, msg, wparam, lparam) },
    }
}

/// Open a file, folder or URL with its default program.
fn shell_open(target: &str) {
    if open_unelevated(target) {
        return;
    }
    let verb = wide("open");
    let t = wide(target);
    unsafe {
        ShellExecuteW(None, pcwstr(&verb), pcwstr(&t), PCWSTR::null(), PCWSTR::null(), SW_SHOWNORMAL);
    }
}

/// With administrator rights a link or file goes to the running Explorer, which opens it with
/// the user's rights: its program comes from HKCU, which any program of the user can change,
/// and must not inherit ours (nor should a browser run elevated).
fn open_unelevated(target: &str) -> bool {
    if !admin::is_elevated() {
        return false;
    }
    let mut win = [0u16; 260];
    let len = unsafe { windows::Win32::System::SystemInformation::GetSystemWindowsDirectoryW(Some(&mut win)) } as usize;
    if len == 0 || len >= win.len() {
        return false;
    }
    let explorer = std::path::PathBuf::from(String::from_utf16_lossy(&win[..len])).join("explorer.exe");
    std::process::Command::new(explorer).arg(target).spawn().is_ok()
}

/// A text file (settings, log, licence) in the program Windows has for it; Notepad when there
/// is none (.toml often has none).
fn open_text(path: &str) {
    let p = wide(path);
    let r = if admin::is_elevated() {
        // through Explorer when the type has a program; otherwise Notepad (from Windows, not
        // from HKCU) as below
        let mut exe = [0u16; 260];
        let known = unsafe { windows::Win32::UI::Shell::FindExecutableW(pcwstr(&p), PCWSTR::null(), &mut exe) }.0 as isize > 32;
        if known && open_unelevated(path) {
            return;
        }
        windows::Win32::Foundation::HINSTANCE::default()
    } else {
        let verb = wide("open");
        unsafe { ShellExecuteW(None, pcwstr(&verb), pcwstr(&p), PCWSTR::null(), PCWSTR::null(), SW_SHOWNORMAL) }
    };
    if (r.0 as isize) <= 32 {
        let _ = std::process::Command::new(admin::system_exe("notepad.exe")).arg(path).spawn();
    }
}

/// Open or save dialog for a settings file (*.toml); the path picked.
fn config_dialog(owner: HWND, save: bool) -> Option<std::path::PathBuf> {
    use windows::Win32::UI::Controls::Dialogs::{GetOpenFileNameW, GetSaveFileNameW, OFN_FILEMUSTEXIST, OFN_NOCHANGEDIR, OFN_OVERWRITEPROMPT, OFN_PATHMUSTEXIST, OPENFILENAMEW};
    let mut buf = [0u16; 1024];
    if save {
        let name: Vec<u16> = format!("{}.toml", t("settings.backup_name")).encode_utf16().collect();
        let n = name.len().min(1000);
        buf[..n].copy_from_slice(&name[..n]);
    }
    // restoring also offers the copies kept by a restore or reset (.bak) and of a change by hand
    // written over by the app (.bad)
    let filter = if save { format!("{} (*.toml)\0*.toml\0\0", t("settings.config_file")) } else { format!("{} (*.toml, *.bak, *.bad)\0*.toml;*.bak;config-*.bad\0\0", t("settings.config_file")) };
    let filter: Vec<u16> = filter.encode_utf16().collect();
    let ext = wide("toml");
    let mut ofn = OPENFILENAMEW {
        lStructSize: std::mem::size_of::<OPENFILENAMEW>() as u32,
        hwndOwner: owner,
        lpstrFilter: PCWSTR(filter.as_ptr()),
        lpstrFile: windows::core::PWSTR(buf.as_mut_ptr()),
        nMaxFile: buf.len() as u32,
        lpstrDefExt: pcwstr(&ext),
        Flags: OFN_NOCHANGEDIR | OFN_PATHMUSTEXIST | if save { OFN_OVERWRITEPROMPT } else { OFN_FILEMUSTEXIST },
        ..Default::default()
    };
    // the folder picked would stay in use: a USB stick could not be ejected (opening ignores
    // OFN_NOCHANGEDIR)
    let here = std::env::current_dir();
    let ok = unsafe { if save { GetSaveFileNameW(&mut ofn) } else { GetOpenFileNameW(&mut ofn) } };
    if let Ok(d) = here {
        let _ = std::env::set_current_dir(d);
    }
    if !ok.as_bool() {
        return None;
    }
    let len = buf.iter().position(|c| *c == 0).unwrap_or(buf.len());
    Some(std::path::PathBuf::from(String::from_utf16_lossy(&buf[..len])))
}

fn settings_message(owner: HWND, text: &str, flags: MESSAGEBOX_STYLE) -> MESSAGEBOX_RESULT {
    let text = wide(text);
    let title = wide("Gimbo Stats");
    unsafe { MessageBoxW(owner, pcwstr(&text), pcwstr(&title), flags) }
}

/// Settings > General > Back up: the settings as they are into a file of the user's.
fn config_export(owner: HWND) {
    let Some(path) = config_dialog(owner, true) else { return };
    let Some(doc) = with_app(|app| app.cfg.to_document().ok()).flatten() else { return };
    match std::fs::write(&path, doc) {
        Ok(()) => log!("config backed up to {}", path.display()),
        Err(e) => {
            log!("config backup failed: {e}");
            settings_message(owner, &i18n::tf("settings.backup_failed", &[("err", &e.to_string())]), MB_OK | MB_ICONWARNING);
        }
    }
}

/// Settings > General > Restore: a backup taken over (the old file kept as .bak). The
/// administrator option stays as it is: it belongs to the logon task, not to the file.
fn config_import(owner: HWND) {
    let Some(path) = config_dialog(owner, false) else { return };
    let parsed = config::read_text(&path).map_err(|e| e.to_string()).and_then(|s| {
        if !Config::is_ours(&s) {
            return Err(t("settings.restore_not_ours"));
        }
        Config::parse(&s).map_err(|e| e.to_string())
    });
    match parsed {
        Ok(mut c) => {
            let done = with_app(|app| {
                // what belongs to this installation stays: the administrator option (the logon
                // task), the update bookkeeping (else an old backup shows "updated from" again)
                // and the window places of this screen
                let old = &app.cfg;
                c.run_as_admin = old.run_as_admin;
                c.update_last_check = old.update_last_check;
                c.update_told = old.update_told.clone();
                c.seen_version = old.seen_version.clone();
                c.traffic_window = old.traffic_window.clone();
                c.settings_window = old.settings_window.clone();
                c.drives_window = old.drives_window.clone();
                app.replace_config(c, &format!("restored from {}", path.display()))
            });
            told_when_locked(owner, done);
        }
        Err(e) => {
            log!("config restore refused: {e}");
            settings_message(owner, &i18n::tf("settings.restore_failed", &[("err", &e)]), MB_OK | MB_ICONWARNING);
        }
    }
}

/// Leaves out the widgets this machine cannot feed (no GPU counter, no battery): at the first
/// start and after a reset to the factory settings.
fn drop_unfed(list: &mut Vec<String>, m: &MetricsData) {
    if !m.gpu_available {
        list.retain(|w| widgets::CATALOG.iter().all(|(k, n, _)| *k != Kind::Gpu || *n != w));
    }
    if !m.battery_available {
        list.retain(|w| widgets::CATALOG.iter().all(|(k, n, _)| *k != Kind::Battery || *n != w));
    }
}

/// `replace_config` changed nothing: say so.
fn told_when_locked(owner: HWND, done: Option<bool>) {
    if done == Some(false) {
        settings_message(owner, &t("settings.config_locked"), MB_OK | MB_ICONWARNING);
    }
}

/// Settings > General > Factory settings, after asking. Language, the administrator
/// option, window sizes and the update bookkeeping stay.
fn config_reset(owner: HWND) {
    if settings_message(owner, &t("settings.reset_confirm"), MB_YESNO | MB_ICONQUESTION | MB_DEFBUTTON2) != IDYES {
        return;
    }
    let done = with_app(|app| {
        let old = &app.cfg;
        let mut c = Config {
            language: old.language.clone(),
            run_as_admin: old.run_as_admin,
            traffic_window: old.traffic_window.clone(),
            settings_window: old.settings_window.clone(),
            drives_window: old.drives_window.clone(),
            update_last_check: old.update_last_check,
            update_told: old.update_told.clone(),
            seen_version: old.seen_version.clone(),
            ..Config::default()
        };
        drop_unfed(&mut c.widgets, &app.metrics);
        app.replace_config(c, "reset to the factory settings")
    });
    told_when_locked(owner, done);
}

/// "Run as administrator" turned on: UAC asks outside the borrow, so the app keeps handling
/// messages meanwhile. The elevated copy takes over; a "no" turns it off again.
fn run_as_admin_on() {
    if admin::is_elevated() {
        with_app(|app| app.apply_settings(settings::Effect::RunAsAdmin(true)));
        return;
    }
    let Some((owner, hidden)) = with_app(|app| {
        app.cfg.run_as_admin = true;
        app.cfg.save();
        (app.settings.hwnd, app.hidden)
    }) else {
        return;
    };
    let pid = std::process::id().to_string();
    // no clicks on the settings while Windows asks (a second one would turn the option off)
    use windows::Win32::UI::Input::KeyboardAndMouse::EnableWindow;
    unsafe {
        let _ = EnableWindow(owner, false);
    }
    let asked = admin::restart_elevated(&["--wait-pid", &pid, "--settings"], owner);
    unsafe {
        let _ = EnableWindow(owner, true);
        // disabling took the keyboard focus away; the arrow keys and Esc work again at once
        if GetForegroundWindow() == owner {
            let _ = windows::Win32::UI::Input::KeyboardAndMouse::SetFocus(owner);
        }
    }
    match asked {
        Ok(()) => {
            log!("run as administrator: handing over to the elevated copy");
            unsafe {
                let _ = PostMessageW(hidden, WM_CLOSE, WPARAM(0), LPARAM(0));
            }
        }
        Err(r) => {
            log!("run as administrator: not elevated ({r:?}), option off again");
            with_app(|app| {
                app.cfg.run_as_admin = false;
                app.cfg.save();
                app.settings.invalidate();
            });
        }
    }
}

/// The language list at the pointer; the chosen code ("auto" for the Windows language).
fn language_menu(owner: HWND, current: &str) -> Option<String> {
    unsafe {
        let menu = CreatePopupMenu().ok()?;
        menu_item(menu, 1, &t("menu.lang_system"), current == "auto");
        let _ = AppendMenuW(menu, MF_SEPARATOR, 0, PCWSTR::null());
        for (i, (code, name, _)) in i18n::LOCALES.iter().enumerate() {
            menu_item(menu, 2 + i, name, current == *code);
        }
        let mut pt = POINT::default();
        let _ = GetCursorPos(&mut pt);
        let cmd = TrackPopupMenu(menu, TPM_RETURNCMD | TPM_NONOTIFY, pt.x, pt.y, 0, owner, None).0 as usize;
        let _ = DestroyMenu(menu);
        match cmd {
            0 => None,
            1 => Some("auto".to_string()),
            c => i18n::LOCALES.get(c - 2).map(|l| l.0.to_string()),
        }
    }
}

unsafe extern "system" fn settings_wndproc(hwnd: HWND, msg: u32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
    match msg {
        WM_PAINT => {
            let painted = with_app(|app| {
                let th = app.settings_theme();
                app.settings.paint(&th, &app.cfg, &app.metrics, admin::autostart_enabled());
            });
            if painted.is_none() {
                unpainted(hwnd);
            }
            LRESULT(0)
        }
        WM_MOUSEMOVE => {
            let (x, y) = xy(lparam);
            let mut tme = TRACKMOUSEEVENT { cbSize: std::mem::size_of::<TRACKMOUSEEVENT>() as u32, dwFlags: TME_LEAVE, hwndTrack: hwnd, dwHoverTime: 0 };
            let _ = TrackMouseEvent(&mut tme);
            with_app(|app| {
                // dragging in the colour picker
                if app.settings.dragging() {
                    if let Some(e) = app.settings.drag_to(x, y) {
                        app.apply_settings(e);
                    }
                    return;
                }
                if app.settings.mouse_move(x, y) {
                    app.settings.invalidate();
                }
            });
            LRESULT(0)
        }
        WM_MOUSELEAVE => {
            with_app(|app| app.settings.mouse_leave());
            LRESULT(0)
        }
        WM_LBUTTONDOWN | WM_LBUTTONDBLCLK => {
            let (x, y) = xy(lparam);
            let shift = (wparam.0 & 0x0004) != 0;
            match with_app(|app| {
                let cfg = app.cfg.clone();
                app.settings.click(x, y, &cfg, shift)
            })
            .flatten()
            {
                // a menu and the shell run their own message loops: never inside the borrow,
                // or samples arriving meanwhile could not be taken
                Some(settings::Effect::LanguageMenu) => {
                    if let Some((owner, current)) = with_app(|app| (app.settings.hwnd, app.cfg.language.clone())) {
                        if let Some(code) = language_menu(owner, &current) {
                            with_app(|app| {
                                app.cfg.language = code;
                                app.after_config_change();
                                app.settings.invalidate();
                            });
                        }
                    }
                }
                Some(settings::Effect::Open(target)) => shell_open(&target),
                Some(settings::Effect::OpenText(path)) => open_text(&path),
                Some(settings::Effect::ConfigExport) => config_export(hwnd),
                Some(settings::Effect::ConfigImport) => config_import(hwnd),
                Some(settings::Effect::ConfigReset) => config_reset(hwnd),
                // turning on administrator rights for a copy in a folder this account can change:
                // warn first (a message box has its own message loop: outside the borrow too)
                // a copy that is not installed never runs elevated: only the note (also for "off":
                // the option and the logon task are the installed copy's)
                Some(settings::Effect::RunAsAdmin(_)) if admin::unsafe_portable() => {
                    let dir = admin::unsafe_location().unwrap_or_default();
                    settings_message(hwnd, &i18n::tf("settings.run_as_admin_portable", &[("dir", &dir.display().to_string())]), MB_OK | MB_ICONINFORMATION);
                }
                Some(settings::Effect::RunAsAdmin(true)) if admin::unsafe_location().is_some() => {
                    let dir = admin::unsafe_location().unwrap_or_default();
                    let text = wide(&i18n::tf("settings.run_as_admin_warn", &[("dir", &dir.display().to_string())]));
                    let title = wide("Gimbo Stats");
                    let answer = MessageBoxW(hwnd, pcwstr(&text), pcwstr(&title), MB_YESNO | MB_ICONWARNING | MB_DEFBUTTON2);
                    if answer == IDYES {
                        log!("run as administrator: turned on despite the folder warning");
                        run_as_admin_on();
                    }
                }
                Some(settings::Effect::RunAsAdmin(true)) => run_as_admin_on(),
                Some(e) => {
                    with_app(|app| app.apply_settings(e));
                }
                None => {}
            }
            LRESULT(0)
        }
        WM_LBUTTONUP | WM_CAPTURECHANGED => {
            with_app(|app| {
                app.settings.drag_end();
                if std::mem::take(&mut app.unsaved_drag) {
                    app.cfg.save();
                }
            });
            LRESULT(0)
        }
        WM_MOUSEWHEEL => {
            let delta = ((wparam.0 >> 16) & 0xFFFF) as i16 as i32;
            with_app(|app| app.settings.wheel(delta));
            LRESULT(0)
        }
        // typing into a text field of the settings
        WM_KEYDOWN if with_app(|app| app.settings.editing()).unwrap_or(false) => {
            let down = |vk: i32| (windows::Win32::UI::Input::KeyboardAndMouse::GetKeyState(vk) as u16 & 0x8000) != 0;
            // AltGr is Ctrl+Alt: its letters (ą on A) are typed, not taken as shortcuts
            let (ctrl, shift) = (down(0x11) && !down(0x12), down(0x10));
            with_app(|app| {
                if let Some(e) = app.settings.key(wparam.0 as u16, ctrl, shift) {
                    app.apply_settings(e);
                }
            });
            LRESULT(0)
        }
        WM_KEYDOWN => {
            if wparam.0 as u16 == VK_ESCAPE.0 {
                let _ = PostMessageW(hwnd, WM_CLOSE, WPARAM(0), LPARAM(0));
            } else {
                with_app(|app| app.settings.scroll_key(wparam.0 as u16));
            }
            LRESULT(0)
        }
        WM_CHAR if with_app(|app| app.settings.editing()).unwrap_or(false) => {
            with_app(|app| {
                if let Some(e) = app.settings.char_in(wparam.0 as u16) {
                    app.apply_settings(e);
                }
            });
            LRESULT(0)
        }
        WM_TIMER if wparam.0 == settings::CARET_TIMER => {
            with_app(|app| app.settings.blink());
            LRESULT(0)
        }
        WM_KILLFOCUS => {
            // (screenshots of a field being edited run in the background: kept there)
            if crate::util::debug_dump().is_none() {
                with_app(|app| app.settings.end_edit());
            }
            DefWindowProcW(hwnd, msg, wparam, lparam)
        }
        _ => {
            // narrower than this, the alert rows (limit and duration steppers) overlap their labels
            let frame = Frame {
                min_dip: (settings::MIN_W_DIP, settings::MIN_H_DIP),
                invalidate: &|app| app.settings.invalidate(),
                user_sized: &|app| app.settings.fit.user_sized(),
                over_control: &|app, x, y| app.settings.over_control(x, y),
                hide: &|app| app.settings.hide(),
            };
            frame_message(hwnd, msg, wparam, lparam, &frame).unwrap_or_else(|| DefWindowProcW(hwnd, msg, wparam, lparam))
        }
    }
}

/// What differs between the own windows (settings, drives, statistics) for `frame_message`.
struct Frame<'a> {
    /// smallest size in DIP
    min_dip: (i32, i32),
    invalidate: &'a dyn Fn(&mut App),
    user_sized: &'a dyn Fn(&mut App),
    over_control: &'a dyn Fn(&mut App, i32, i32) -> bool,
    hide: &'a dyn Fn(&mut App),
}

/// A WM_PAINT the App could not take (busy): validated, or it comes again at once.
unsafe fn unpainted(hwnd: HWND) {
    let mut ps = PAINTSTRUCT::default();
    BeginPaint(hwnd, &mut ps);
    let _ = EndPaint(hwnd, &ps);
}

/// The window messages the own windows handle alike: size, smallest size, DPI, the place kept,
/// the hand over a control, closing. None: the window's own procedure decides.
unsafe fn frame_message(hwnd: HWND, msg: u32, wparam: WPARAM, lparam: LPARAM, f: &Frame) -> Option<LRESULT> {
    Some(match msg {
        WM_ERASEBKGND => LRESULT(1),
        WM_SIZE => {
            with_app(|app| (f.invalidate)(app));
            LRESULT(0)
        }
        WM_SIZING => {
            with_app(|app| (f.user_sized)(app));
            DefWindowProcW(hwnd, msg, wparam, lparam)
        }
        WM_SETCURSOR => {
            let mut pt = POINT::default();
            let _ = GetCursorPos(&mut pt);
            let _ = ScreenToClient(hwnd, &mut pt);
            if with_app(|app| (f.over_control)(app, pt.x, pt.y)).unwrap_or(false) {
                if let Ok(c) = LoadCursorW(None, IDC_HAND) {
                    SetCursor(c);
                }
                return Some(LRESULT(1));
            }
            DefWindowProcW(hwnd, msg, wparam, lparam)
        }
        WM_GETMINMAXINFO => {
            let mmi = &mut *(lparam.0 as *mut MINMAXINFO);
            let s = util::dpi_for_window(hwnd).unwrap_or(96) as i32;
            // constants, not the App: this also comes while the App is busy resizing the window
            mmi.ptMinTrackSize = min_track_size(hwnd, f.min_dip.0 * s / 96, f.min_dip.1 * s / 96);
            LRESULT(0)
        }
        WM_DPICHANGED => {
            let r = &*(lparam.0 as *const RECT);
            let _ = SetWindowPos(hwnd, None, r.left, r.top, r.right - r.left, r.bottom - r.top, SWP_NOZORDER | SWP_NOACTIVATE);
            with_app(|app| (f.invalidate)(app));
            LRESULT(0)
        }
        WM_EXITSIZEMOVE => {
            // keep the place and size the user gave it
            with_app(|app| app.keep_window_rect(hwnd, hwnd == app.traffic.page.hwnd));
            DefWindowProcW(hwnd, msg, wparam, lparam)
        }
        WM_CLOSE => {
            with_app(|app| {
                app.keep_window_rect(hwnd, hwnd == app.traffic.page.hwnd);
                (f.hide)(app);
            });
            LRESULT(0)
        }
        _ => return None,
    })
}

/// The client coordinates of a mouse message (signed: left of or above a window on another monitor).
fn xy(lparam: LPARAM) -> (i32, i32) {
    ((lparam.0 & 0xFFFF) as i16 as i32, ((lparam.0 >> 16) & 0xFFFF) as i16 as i32)
}

/// The smallest size of a window, `w` × `h` px, no larger than the work area of the monitor it is
/// on (a small screen at a large scale: the window would not fit above the taskbar).
unsafe fn min_track_size(hwnd: HWND, w: i32, h: i32) -> POINT {
    use windows::Win32::Graphics::Gdi::{GetMonitorInfoW, MONITOR_DEFAULTTONEAREST, MONITORINFO, MonitorFromWindow};
    let mut mi = MONITORINFO { cbSize: std::mem::size_of::<MONITORINFO>() as u32, ..Default::default() };
    let _ = GetMonitorInfoW(MonitorFromWindow(hwnd, MONITOR_DEFAULTTONEAREST), &mut mi);
    let work = mi.rcWork;
    let (ww, wh) = (work.right - work.left, work.bottom - work.top);
    POINT { x: if ww > 0 { w.min(ww) } else { w }, y: if wh > 0 { h.min(wh) } else { h } }
}

/// The window messages the drives and the statistics window handle alike (`win` picks the
/// window, `paint` paints it); None: the window's own procedure decides.
unsafe fn page_message<W: pagewin::Page>(hwnd: HWND, msg: u32, wparam: WPARAM, lparam: LPARAM, win: fn(&mut App) -> &mut W, paint: fn(&mut App)) -> Option<LRESULT> {
    let (x, y) = xy(lparam);
    Some(match msg {
        WM_PAINT => {
            if with_app(paint).is_none() {
                unpainted(hwnd);
            }
            LRESULT(0)
        }
        WM_MOUSEMOVE => {
            let mut tme = TRACKMOUSEEVENT { cbSize: std::mem::size_of::<TRACKMOUSEEVENT>() as u32, dwFlags: TME_LEAVE, hwndTrack: hwnd, dwHoverTime: 0 };
            let _ = TrackMouseEvent(&mut tme);
            with_app(|app| win(app).mouse_move(x, y));
            LRESULT(0)
        }
        WM_MOUSELEAVE => {
            with_app(|app| win(app).mouse_leave());
            LRESULT(0)
        }
        WM_LBUTTONUP => {
            // (released first: letting go of the capture sends WM_CAPTURECHANGED, which cancels)
            with_app(|app| win(app).release());
            let _ = ReleaseCapture();
            LRESULT(0)
        }
        WM_CAPTURECHANGED => {
            with_app(|app| win(app).cancel());
            LRESULT(0)
        }
        WM_MOUSEWHEEL => {
            let delta = ((wparam.0 >> 16) & 0xFFFF) as i16 as i32;
            with_app(|app| win(app).page().wheel(delta));
            LRESULT(0)
        }
        WM_KEYDOWN => {
            if wparam.0 as u16 == VK_ESCAPE.0 {
                let _ = PostMessageW(hwnd, WM_CLOSE, WPARAM(0), LPARAM(0));
            } else {
                with_app(|app| win(app).page().key(wparam.0 as u16));
            }
            LRESULT(0)
        }
        _ => {
            let frame = Frame {
                min_dip: pagewin::min_dip(W::MIN),
                invalidate: &|app| win(app).page().invalidate(),
                user_sized: &|app| win(app).page().user_sized(),
                over_control: &|app, x, y| win(app).over_control(x, y),
                hide: &|app| win(app).hide(),
            };
            return frame_message(hwnd, msg, wparam, lparam, &frame);
        }
    })
}

unsafe extern "system" fn drivewin_wndproc(hwnd: HWND, msg: u32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
    if msg == WM_LBUTTONDOWN || msg == WM_LBUTTONDBLCLK {
        let (x, y) = xy(lparam);
        if with_app(|app| app.drives.press(x, y)).unwrap_or(false) {
            SetCapture(hwnd);
        }
        return LRESULT(0);
    }
    let paint = |app: &mut App| {
        let th = app.theme();
        app.drives.paint(&th, &app.cfg, &app.metrics);
    };
    page_message(hwnd, msg, wparam, lparam, |app| &mut app.drives, paint).unwrap_or_else(|| DefWindowProcW(hwnd, msg, wparam, lparam))
}

unsafe extern "system" fn trafficwin_wndproc(hwnd: HWND, msg: u32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
    match msg {
        WM_LBUTTONDOWN | WM_LBUTTONDBLCLK => {
            let (x, y) = xy(lparam);
            let Some((drag, effect)) = with_app(|app| app.traffic.press(x, y)) else { return LRESULT(0) };
            if drag {
                SetCapture(hwnd);
            }
            match effect {
                // menus, the save dialog and the question run their own message loops: outside
                // the borrow, so samples arriving meanwhile are still taken
                Some(trafficwin::Effect::Menu(menu)) => {
                    let Some(items) = with_app(|app| app.traffic.menu_items(menu, &app.cfg)) else { return LRESULT(0) };
                    let Some(id) = trafficwin::run_menu(hwnd, &items) else { return LRESULT(0) };
                    let label = items.iter().find(|i| i.id == id).map(|i| i.label.clone()).unwrap_or_default();
                    match with_app(|app| app.traffic.choose(menu, id, &label)) {
                        Some(trafficwin::Outcome::Cfg(f)) => {
                            with_app(|app| {
                                f(&mut app.cfg);
                                app.cfg.sanitize();
                                app.cfg.save();
                                app.traffic.page.invalidate();
                                app.settings.invalidate();
                            });
                        }
                        Some(trafficwin::Outcome::Reset(range, question)) => {
                            let text = wide(&question);
                            let title = wide(&t("traffic.title"));
                            if MessageBoxW(hwnd, pcwstr(&text), pcwstr(&title), MB_YESNO | MB_ICONWARNING | MB_DEFBUTTON2) == IDYES {
                                traffic::reset(range);
                                log!("traffic: reset {range:?}");
                                with_app(|app| {
                                    app.metrics.traffic = traffic::summary();
                                    app.traffic.page.invalidate();
                                });
                            }
                        }
                        _ => {}
                    }
                }
                Some(trafficwin::Effect::Export) => {
                    let Some((text, name)) = with_app(|app| app.traffic.export_csv()) else { return LRESULT(0) };
                    if let Some(path) = trafficwin::save_dialog(hwnd, &name) {
                        // with a BOM so a spreadsheet reads the adapter names as UTF-8
                        let mut bytes = vec![0xEF, 0xBB, 0xBF];
                        bytes.extend_from_slice(text.as_bytes());
                        if let Err(e) = std::fs::write(&path, bytes) {
                            log!("traffic: export to {} failed: {e}", path.display());
                            settings_message(hwnd, &i18n::tf("traffic.export_failed", &[("err", &e.to_string())]), MB_OK | MB_ICONWARNING);
                        }
                    }
                }
                _ => {}
            }
            LRESULT(0)
        }
        _ => {
            let paint = |app: &mut App| {
                let th = app.theme();
                app.traffic.paint(&th, &app.cfg);
            };
            page_message(hwnd, msg, wparam, lparam, |app| &mut app.traffic, paint).unwrap_or_else(|| DefWindowProcW(hwnd, msg, wparam, lparam))
        }
    }
}

fn open_taskmgr() {
    let verb = wide("open");
    // full path: a bare name goes through HKCU's App Paths, which any program of the user can set
    let exe = admin::system_exe("taskmgr.exe");
    if admin::is_elevated() {
        // elevated: no ShellExecute, which looks up how to open an .exe in HKCU\Software\Classes too
        let _ = std::process::Command::new(exe).spawn();
        return;
    }
    let file = wide(&exe.to_string_lossy());
    unsafe {
        ShellExecuteW(None, pcwstr(&verb), pcwstr(&file), PCWSTR::null(), PCWSTR::null(), SW_SHOWNORMAL);
    }
}

/// popup background opacity (settings > detail windows)
const POPUP_OPACITY: [(&str, &str); 4] =
    [("more", "menu.opacity_more"), ("system", "menu.opacity_system"), ("less", "menu.opacity_less"), ("solid", "menu.opacity_solid")];
const CHART_WIDTHS: &[(u32, &str)] = &[(34, "menu.small"), (48, "menu.medium"), (64, "menu.large"), (96, "menu.extra_large")];
const FONT_STEPS: &[f32] = &[0.8, 0.85, 0.9, 1.0, 1.1, 1.15, 1.2, 1.3, 1.4, 1.5, 1.6, 1.75, 1.85, 2.0];
/// Font families offered in the settings (those installed); "" = the default. config.toml
/// takes any installed family.
const FONT_FAMILIES: &[&str] = &["", "Segoe UI", "Bahnschrift", "Arial", "Calibri", "Cascadia Mono", "Consolas", "Tahoma", "Trebuchet MS", "Verdana"];

/// "130%" (or the locale's way of writing it) for a font scale.
fn font_size_label(scale: f32) -> String {
    i18n::tf("menu.percent", &[("value", &((scale * 100.0).round() as i32).to_string())])
}

/// The next (dir > 0) or previous font step from `scale`, with the steps up to `max` only
/// (titles and small print: up to 150 %).
fn font_step_max(scale: f32, dir: i32, max: f32) -> f32 {
    let steps: Vec<f32> = FONT_STEPS.iter().copied().filter(|s| *s <= max + 0.001).collect();
    let next = if dir > 0 { steps.iter().copied().find(|s| *s > scale + 0.001) } else { steps.iter().rev().copied().find(|s| *s < scale - 0.001) };
    // a value set by hand outside the steps (0.6) stays rather than jumping the wrong way
    next.unwrap_or(scale)
}
/// Text and dimmed text on the taskbar's dark or light background.
fn default_text_colors(light: bool) -> (Color, Color) {
    if light {
        (Color::rgb(0x1B, 0x1B, 0x1B), Color::rgba(0x1B, 0x1B, 0x1B, 160))
    } else {
        (WHITE, Color::rgba(255, 255, 255, 150))
    }
}

/// Update intervals as shown in the menu.
fn interval_title(ms: u32) -> String {
    let unit = t("settings.seconds_short");
    if ms % 1000 == 0 {
        format!("{} {unit}", ms / 1000)
    } else {
        // "0,5 s" in German, "0.5 s" in English
        format!("{} {unit}", util::format_decimal(ms as f64 / 1000.0, 1))
    }
}

unsafe fn menu_item(menu: HMENU, id: usize, text: &str, checked: bool) {
    let t = wide(text);
    let flags = if checked { MF_STRING | MF_CHECKED } else { MF_STRING };
    let _ = unsafe { AppendMenuW(menu, flags, id, pcwstr(&t)) };
}

/// The taskbar menu: actions only, every setting lives in the settings window.
unsafe fn build_menu(st: &MenuState) -> Option<HMENU> {
    unsafe {
        let menu = CreatePopupMenu().ok()?;
        menu_item(menu, MENU_SETTINGS, &t("menu.settings"), false);
        menu_item(menu, MENU_WIDGETS, &t("menu.widgets"), false);
        let _ = AppendMenuW(menu, MF_SEPARATOR, 0, PCWSTR::null());
        menu_item(menu, MENU_TRAFFIC, &t("menu.traffic_stats"), false);
        menu_item(menu, MENU_DRIVES, &t("menu.drives"), false);
        let _ = AppendMenuW(menu, MF_SEPARATOR, 0, PCWSTR::null());
        // a version found by the daily check (or by hand) waits for a click
        if let Some(v) = &st.update {
            menu_item(menu, MENU_UPDATE, &i18n::tf("menu.update_install", &[("v", v)]), false);
        }
        menu_item(menu, MENU_EXIT, &t("menu.exit"), false);
        Some(menu)
    }
}

/// Add `item` to the list when absent, remove it when present.
fn toggle(list: &mut Vec<String>, item: String) {
    if let Some(i) = list.iter().position(|s| *s == item) {
        list.remove(i);
    } else {
        list.push(item);
    }
}

/// `toggle` for an adapter or drive as it is shown (`shown`: name and on). When the list switches
/// off all there are, they count nevertheless: the list first says what is shown.
fn toggle_shown(list: &mut Vec<String>, shown: &[(String, bool)], item: String) {
    for (name, on) in shown {
        if *on {
            list.retain(|s| s != name);
        } else if !list.contains(name) {
            list.push(name.clone());
        }
    }
    toggle(list, item);
}

/// Everything the menu builder needs, snapshotted from the app so no borrow is held while
/// the menu runs its modal loop.
struct MenuState {
    hidden: HWND,
    /// where the menu opens and which corner of it sits there (see `App::menu_anchor`)
    anchor: POINT,
    align: TRACK_POPUP_MENU_FLAGS,
    /// a newer version is ready to install
    update: Option<String>,
}

fn menu_state() -> Option<MenuState> {
    with_app(|app| match app.menu_strip {
        // opened on another display's taskbar: anchored there
        Some(i) => app.with_strip(i, menu_state_of),
        None => Some(menu_state_of(app)),
    })
    .flatten()
}

fn menu_state_of(app: &mut App) -> MenuState {
    let (anchor, align) = app.menu_anchor();
    let update = match update::state() {
        update::State::Available(r) => Some(r.version.clone()),
        _ => None,
    };
    MenuState { hidden: app.hidden, anchor, align, update }
}

fn menu_command(cmd: u32) {
    match cmd as usize {
        0 => {}
        MENU_EXIT => unsafe { PostQuitMessage(0) },
        MENU_TRAFFIC => {
            with_app(|app| app.open_traffic());
        }
        MENU_WIDGETS => {
            with_app(|app| {
                app.settings.open_page(settings::PAGE_WIDGETS);
                app.open_settings();
            });
        }
        MENU_DRIVES => {
            with_app(|app| app.open_drives(None));
        }
        MENU_UPDATE => {
            // the page shows the progress, and why it fails
            with_app(|app| {
                app.settings.open_page(settings::PAGE_UPDATES);
                app.open_settings();
            });
            update::install();
        }
        MENU_SETTINGS => {
            with_app(|app| app.open_settings());
        }
        _ => {}
    }
}

fn show_menu() {
    let Some(st) = menu_state() else { return };
    let cmd = unsafe {
        let Some(menu) = build_menu(&st) else { return };
        let _ = SetForegroundWindow(st.hidden);
        let r = TrackPopupMenu(menu, TPM_RETURNCMD | TPM_RIGHTBUTTON | st.align, st.anchor.x, st.anchor.y, 0, st.hidden, None);
        let _ = PostMessageW(st.hidden, WM_NULL, WPARAM(0), LPARAM(0));
        let _ = DestroyMenu(menu);
        r.0 as u32
    };
    menu_command(cmd);
}

impl App {
    /// A click on a toggling row in the popup: flip the item in the config, save, re-render.
    fn popup_action(&mut self, action: popup::Action) {
        match &action {
            popup::Action::OpenTraffic => {
                self.open_traffic();
                return;
            }
            popup::Action::ResetStats => {
                self.send(Cmd::ResetStats);
                return;
            }
            popup::Action::Customize => {
                self.popup.editing = !self.popup.editing;
                self.render_popup(false);
                return;
            }
            popup::Action::MoreDisks => {
                self.popup.disks_open = !self.popup.disks_open;
                self.render_popup(false);
                return;
            }
            popup::Action::OpenDrives(index) => {
                self.open_drives(Some(*index));
                return;
            }
            popup::Action::ToggleItem(key) => {
                toggle(&mut self.cfg.hidden_items, key.clone());
                self.cfg.save();
                self.settings.invalidate();
                self.render_popup(false);
                return;
            }
            popup::Action::MoveItem(siblings, from, to) => {
                popup::move_item(&mut self.cfg.item_order, siblings, *from, *to);
                self.cfg.save();
                self.render_popup(false);
                return;
            }
            popup::Action::ResetOrder(prefix) => {
                self.cfg.item_order.retain(|k| !k.starts_with(prefix.as_str()));
                self.cfg.save();
                self.render_popup(false);
                return;
            }
            popup::Action::FetchExternalIp => {
                // the first click turns the option on (saved); later ones try again
                if !self.cfg.external_ip {
                    self.cfg.external_ip = true;
                    self.cfg.save();
                    self.settings.invalidate();
                }
                extip::invalidate();
                extip::clear_failed();
                self.render_popup(false);
                return;
            }
            popup::Action::Copy(text) => {
                if util::set_clipboard(text) {
                    self.popup.flash_copied(text);
                    self.render_popup(false);
                } else {
                    util::log("clipboard: copy failed");
                }
                return;
            }
            popup::Action::ToggleNetSeries(rx) => {
                // at least one series stays on
                if *rx {
                    if self.cfg.net_chart_tx {
                        self.cfg.net_chart_rx = !self.cfg.net_chart_rx;
                    }
                } else if self.cfg.net_chart_rx {
                    self.cfg.net_chart_tx = !self.cfg.net_chart_tx;
                }
                self.cfg.save();
                self.render_popup(false);
                return;
            }
            popup::Action::LockProc(row, p) => {
                self.popup.toggle_lock(*row, p.clone());
                self.render_popup(false);
                return;
            }
            popup::Action::KillProc(pid, created) => {
                if !metrics::processes::kill(*pid, *created) {
                    util::log(&format!("kill {pid}: refused or no longer running"));
                }
                self.popup.unlock(*pid);
                self.render_popup(false);
                return;
            }
            _ => {}
        }
        // at least one interface / disk must stay on, otherwise the widget shows nothing
        match action {
            popup::Action::ToggleNet(alias) => {
                let last = self.metrics.net_ifaces.iter().filter(|i| i.enabled).count() <= 1
                    && self.metrics.net_ifaces.iter().any(|i| i.enabled && i.alias == alias);
                if last {
                    return;
                }
                let shown: Vec<_> = self.metrics.net_ifaces.iter().map(|i| (i.alias.clone(), i.enabled)).collect();
                toggle_shown(&mut self.cfg.net_disabled, &shown, alias.clone());
                // show the change at once; the collector's next sample agrees
                let off = self.cfg.net_disabled.contains(&alias);
                for i in self.metrics.net_ifaces.iter_mut().filter(|i| i.alias == alias) {
                    i.enabled = !off;
                }
            }
            popup::Action::ToggleDisk(key) => {
                let last = self.metrics.disks.iter().filter(|d| d.enabled).count() <= 1
                    && self.metrics.disks.iter().any(|d| d.enabled && d.key == key);
                if last {
                    return;
                }
                let shown: Vec<_> = self.metrics.disks.iter().map(|d| (d.key.clone(), d.enabled)).collect();
                toggle_shown(&mut self.cfg.disks_disabled, &shown, key.clone());
                let off = self.cfg.disks_disabled.contains(&key);
                for d in self.metrics.disks.iter_mut().filter(|d| d.key == key) {
                    d.enabled = !off;
                }
            }
            _ => return,
        }
        self.cfg.save();
        self.reconfigure();
        self.render_popup(false);
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn a_drive_shown_as_on_is_the_one_switched_off() {
        let s = |v: &[&str]| v.iter().map(|s| s.to_string()).collect::<Vec<_>>();
        // all there are were switched off (the USB drive that was on is gone): both count
        let mut list = s(&["A", "B", "U"]);
        super::toggle_shown(&mut list, &[("A".into(), true), ("B".into(), true)], "A".into());
        assert_eq!(list, s(&["U", "A"]));
        // as shown: only the one clicked changes
        super::toggle_shown(&mut list, &[("A".into(), false), ("B".into(), true)], "A".into());
        assert_eq!(list, s(&["U"]));
    }

    #[test]
    fn the_task_view_neither_hides_the_strip_nor_shows_it() {
        for class in ["XamlExplorerHostIslandWindow", "MultitaskingViewFrame"] {
            assert!(super::see_through(class), "{class}");
        }
        assert!(!super::see_through("UnrealWindow"));
        // over the desktop or windows: the strip stays; over a full-screen video: it stays hidden
        assert!(!full_screen_there(front_of(false, true, false), false));
        assert!(full_screen_there(front_of(false, true, false), true));
        // notifications wait while it is open over the video, not while the desktop of another
        // monitor is in front, nor without a video
        assert!(holds_front(Front::Elsewhere, true, true));
        assert!(!holds_front(Front::Elsewhere, true, false));
        assert!(!holds_front(Front::Elsewhere, false, true));
    }

    #[test]
    #[ignore = "asks Windows; run by hand"]
    fn notification_mode_can_be_read() {
        use windows::UI::Notifications::ToastNotificationManager;
        let mode = ToastNotificationManager::GetDefault().and_then(|m| m.NotificationMode());
        println!("notification mode: {mode:?}");
        assert!(mode.is_ok());
    }

    use super::*;

    #[test]
    fn a_menu_of_our_own_does_not_end_a_full_screen_video() {
        // the menu's owner is an invisible window at 0,0: on the video's monitor by its place only
        assert!(full_screen_there(front_of(false, true, false), true));
        assert!(full_screen_there(front_of(false, false, true), true));
        assert!(full_screen_there(front_of(true, false, false), false));
        // a real window on the video's monitor
        assert!(!full_screen_there(front_of(false, false, false), true));
    }

    #[test]
    fn the_strip_stays_hidden_while_another_monitor_is_used() {
        assert!(full_screen_there(Front::Covers, false));
        // a click on the second monitor: the video still fills the first one
        assert!(full_screen_there(Front::Elsewhere, true));
        // it was closed or minimised, or a game runs on the other monitor only
        assert!(!full_screen_there(Front::Elsewhere, false));
        // another window over it on the same monitor: the taskbar is back
        assert!(!full_screen_there(Front::Beside, true));
    }

    #[test]
    fn font_steps_stay_in_range() {
        assert_eq!(font_step_max(1.0, 1, 2.0), 1.1);
        assert_eq!(font_step_max(1.0, -1, 2.0), 0.9);
        assert_eq!(font_step_max(2.0, 1, 2.0), 2.0);
        assert_eq!(font_step_max(0.8, -1, 2.0), 0.8);
        // a hand-edited value between steps moves to the neighbouring step
        assert_eq!(font_step_max(1.12, 1, 2.0), 1.15);
        assert_eq!(font_step_max(0.6, 1, 2.0), 0.8);
        // titles and small print stop at 150 %
        assert_eq!(font_step_max(1.5, 1, 1.5), 1.5);
        assert_eq!(font_step_max(1.4, 1, 1.5), 1.5);
        assert_eq!(font_step_max(1.0, -1, 1.5), 0.9);
    }
}

/// The gist of a TOML parse error for a notification: its first and last line, without the
/// quoted source lines.
fn parse_error_detail(msg: &str) -> String {
    let lines: Vec<&str> = msg.lines().map(str::trim).filter(|l| !l.is_empty() && !l.starts_with('|') && !l.chars().next().is_some_and(|c| c.is_ascii_digit())).collect();
    match (lines.first(), lines.last()) {
        (Some(a), Some(b)) if a != b => format!("{a}: {b}"),
        (Some(a), _) => a.to_string(),
        _ => String::new(),
    }
}
