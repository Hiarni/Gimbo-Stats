//! The settings window in the look of the Windows 11 Settings app, drawn in immediate mode: every
//! paint lays the page out again and records the clickable areas with their `Effect`, which
//! `App::apply_settings` carries out at once.

use crate::alerts::Metric;
use crate::canvas::{Canvas, Color, FontSpec, FW_NORMAL, FW_SEMIBOLD};
use crate::config::Config;
use crate::i18n::{t, tf};
use crate::pagewin::Palette;
use crate::metrics::MetricsData;
use crate::util::{pcwstr, wide};
use crate::widgets::{Kind, Theme};
use windows::Win32::Foundation::{HINSTANCE, HWND, RECT};
use windows::Win32::Graphics::Gdi::{BeginPaint, EndPaint, InvalidateRect, PAINTSTRUCT};
use windows::Win32::UI::WindowsAndMessaging::*;

const W_DIP: f32 = 900.0;
const H_DIP: f32 = 640.0;
const NAV_DIP: f32 = 200.0;
/// height the colour picker adds to a row
const PICKER_DIP: f32 = 146.0;

/// What a click on a control does.
/// Smallest window size in DIP: narrower, the alert rows overlap their labels; lower, the
/// navigation column on the left and its links do not fit.
pub const MIN_W_DIP: i32 = 820;
pub const MIN_H_DIP: i32 = 560;

pub enum Effect {
    Page(usize),
    /// change the config (saved and applied by the app)
    Cfg(Box<dyn Fn(&mut Config)>),
    Autostart(bool),
    /// option "Run as administrator"
    RunAsAdmin(bool),
    /// open a file, folder or URL with the shell
    Open(String),
    /// open a text file (settings, log, licence) in its program, Notepad when it has none
    OpenText(String),
    /// the settings file: save a copy, take one over, back to the factory settings (dialogs:
    /// handled by the settings window outside the app)
    ConfigExport,
    ConfigImport,
    ConfigReset,
    /// pick the language from a menu at the pointer
    LanguageMenu,
    /// look for a newer LibreHardwareMonitor / install it
    LhmCheck,
    LhmInstall,
    /// look for a newer Gimbo Stats / install it
    UpdateCheck,
    UpdateInstall,
    /// put the keyboard into a text field (handled by the window itself)
    Focus(Field),
    /// open the colour picker for a target (closes it when open for that one); with a colour to
    /// set at once ("Own" chosen for something that had none)
    OpenPicker(ColorTarget, Option<Color>),
    /// open the picker on the colour shown next to the button when no own colour is set (the
    /// automatic one), without setting it
    OpenPickerShown(ColorTarget, Color),
    ClosePicker,
    /// press on the saturation/brightness field or the hue bar of the picker (drags on)
    PickSv,
    PickHue,
    /// a colour of the "recent" row of the picker
    PickColor(Color),
    /// press on a slider: set the value there, dragging goes on setting it
    Slide(Slider),
    /// open or shut a part of the changelog
    Fold(String),
}

/// How a line under a row looks: a main point (✓), a small heading, a fix (•).
#[derive(Clone, Copy, PartialEq)]
enum Look {
    Point,
    Head,
    Fix,
}

/// A whole-number setting on a slider (min..=max).
#[derive(Clone, Copy)]
pub struct Slider {
    min: u32,
    max: u32,
    value: fn(&mut Config) -> &mut u32,
}

impl Slider {
    /// The value at window x on a slider drawn in `r` (the thumb's centre runs from one rounded
    /// end to the other).
    fn value_at(&self, r: RECT, x: i32) -> u32 {
        let rad = (r.bottom - r.top) / 2;
        let (a, b) = (r.left + rad, r.right - rad);
        let frac = ((x - a) as f32 / (b - a).max(1) as f32).clamp(0.0, 1.0);
        self.min + (frac * (self.max - self.min) as f32).round() as u32
    }

    fn effect(self, v: u32) -> Effect {
        cfg_fx(move |c| *(self.value)(c) = v)
    }
}

/// What a colour picker sets.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum ColorTarget {
    Accent,
    /// a module's colour (config key: cpu, gpu, mem, disk, net, sensors)
    Module(&'static str),
    /// values in the taskbar
    Text,
    /// small print and labels
    Small,
    /// averages, minimum and maximum
    Stats,
    /// received / sent data
    Rx,
    Tx,
}

impl ColorTarget {
    /// The own colour set now, if any.
    fn current(self, c: &Config) -> Option<Color> {
        match self {
            ColorTarget::Accent => crate::widgets::named_color(&c.accent),
            ColorTarget::Module(k) => c.colors.get(k).and_then(|v| crate::widgets::named_color(v)),
            ColorTarget::Text => Color::from_hex(&c.text_color),
            ColorTarget::Small => Color::from_hex(&c.small_text_color),
            ColorTarget::Stats => Color::from_hex(&c.stats_text_color),
            ColorTarget::Rx => Color::from_hex(&c.rx_color),
            ColorTarget::Tx => Color::from_hex(&c.tx_color),
        }
    }

    fn set(self, c: &mut Config, hex: &str) {
        let hex = hex.to_string();
        match self {
            ColorTarget::Accent => c.accent = hex,
            ColorTarget::Module(k) => {
                c.colors.insert(k.to_string(), hex);
            }
            ColorTarget::Text => c.text_color = hex,
            ColorTarget::Small => c.small_text_color = hex,
            ColorTarget::Stats => c.stats_text_color = hex,
            ColorTarget::Rx => c.rx_color = hex,
            ColorTarget::Tx => c.tx_color = hex,
        }
    }

    /// The setting as stored: a hex code, a palette name, "" for automatic.
    fn raw(self, c: &Config) -> String {
        match self {
            ColorTarget::Accent => c.accent.clone(),
            ColorTarget::Module(k) => c.colors.get(k).cloned().unwrap_or_default(),
            ColorTarget::Text => c.text_color.clone(),
            ColorTarget::Small => c.small_text_color.clone(),
            ColorTarget::Stats => c.stats_text_color.clone(),
            ColorTarget::Rx => c.rx_color.clone(),
            ColorTarget::Tx => c.tx_color.clone(),
        }
    }

    /// Back to the automatic colour.
    fn reset(self, c: &mut Config) {
        match self {
            ColorTarget::Accent => {}
            ColorTarget::Module(k) => {
                c.colors.remove(k);
            }
            ColorTarget::Text => c.text_color.clear(),
            ColorTarget::Small => c.small_text_color.clear(),
            ColorTarget::Stats => c.stats_text_color.clear(),
            ColorTarget::Rx => c.rx_color.clear(),
            ColorTarget::Tx => c.tx_color.clear(),
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Field {
    CpuName,
    GpuName,
    /// the hex code in the colour picker
    Hex,
}

impl Field {
    /// Most characters the field takes.
    fn max(self) -> usize {
        match self {
            Field::Hex => 7,
            _ => crate::config::NAME_MAX,
        }
    }

    /// Store a name (cleaned) in the config.
    fn name_effect(self, v: String) -> Effect {
        cfg_fx(move |c| {
            let v = crate::config::clean_name(&v);
            match self {
                Field::CpuName => c.cpu_name = v,
                Field::GpuName => c.gpu_name = v,
                Field::Hex => {}
            }
        })
    }
}

/// The colour picker open below one row: hue (0..360), saturation and value (0..1).
struct Picker {
    target: ColorTarget,
    h: f32,
    s: f32,
    v: f32,
    /// pressed on the field or the bar: moving the mouse goes on picking
    drag: Option<Effect2>,
    /// where the field and the bar were on the last paint
    sv: RECT,
    hue: RECT,
    /// the colour this picker set last (the recent list keeps one entry per picking)
    last: Option<String>,
    /// the setting as it was when the hex field got the focus ("" automatic, a palette name):
    /// Esc puts it back
    before_hex: Option<String>,
}

/// The two drag areas of the picker.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Effect2 {
    Sv,
    Hue,
}

impl Picker {
    fn new(target: ColorTarget, c: Color) -> Self {
        let (h, s, v) = rgb_to_hsv(c);
        Picker { target, h, s, v, drag: None, sv: RECT::default(), hue: RECT::default(), last: None, before_hex: None }
    }

    fn color(&self) -> Color {
        hsv_to_rgb(self.h, self.s, self.v)
    }

    fn set_color(&mut self, c: Color) {
        let (h, s, v) = rgb_to_hsv(c);
        // a grey has no hue: keep the bar where it is
        if s > 0.0 && v > 0.0 {
            self.h = h;
        }
        (self.s, self.v) = (s, v);
    }

    /// Pick at window point (x, y) on the dragged part.
    fn pick_at(&mut self, part: Effect2, x: i32, y: i32) {
        let frac = |v: i32, a: i32, b: i32| ((v - a) as f32 / (b - a - 1).max(1) as f32).clamp(0.0, 1.0);
        match part {
            Effect2::Sv => {
                self.s = frac(x, self.sv.left, self.sv.right);
                self.v = 1.0 - frac(y, self.sv.top, self.sv.bottom);
            }
            Effect2::Hue => self.h = frac(x, self.hue.left, self.hue.right) * 360.0,
        }
    }

    /// The change to store for the colour picked now (None when it did not change).
    fn effect(&mut self) -> Option<Effect> {
        let hex = self.color().hex();
        if self.last.as_deref() == Some(hex.as_str()) {
            return None;
        }
        let replace = self.last.is_some();
        self.last = Some(hex.clone());
        let target = self.target;
        Some(cfg_fx(move |c| {
            target.set(c, &hex);
            crate::config::remember_color(&mut c.recent_colors, &hex, replace);
        }))
    }
}

/// HSV (h 0..360, s and v 0..1) -> colour.
fn hsv_to_rgb(h: f32, s: f32, v: f32) -> Color {
    let c = v * s;
    let hp = (h.rem_euclid(360.0)) / 60.0;
    let x = c * (1.0 - (hp % 2.0 - 1.0).abs());
    let (r, g, b) = match hp as i32 {
        0 => (c, x, 0.0),
        1 => (x, c, 0.0),
        2 => (0.0, c, x),
        3 => (0.0, x, c),
        4 => (x, 0.0, c),
        _ => (c, 0.0, x),
    };
    let m = v - c;
    let q = |f: f32| ((f + m) * 255.0).round().clamp(0.0, 255.0) as u8;
    Color::rgb(q(r), q(g), q(b))
}

/// Colour -> HSV (h 0..360, s and v 0..1).
fn rgb_to_hsv(c: Color) -> (f32, f32, f32) {
    let (r, g, b) = (c.r as f32 / 255.0, c.g as f32 / 255.0, c.b as f32 / 255.0);
    let max = r.max(g).max(b);
    let min = r.min(g).min(b);
    let d = max - min;
    let h = if d == 0.0 {
        0.0
    } else if max == r {
        60.0 * ((g - b) / d).rem_euclid(6.0)
    } else if max == g {
        60.0 * ((b - r) / d + 2.0)
    } else {
        60.0 * ((r - g) / d + 4.0)
    };
    let s = if max == 0.0 { 0.0 } else { d / max };
    (h, s, max)
}

/// Colour of a rainbow swatch at (fx, fy) inside a circle: the hue around the centre, paler to
/// the middle; None outside.
fn rainbow(fx: f32, fy: f32) -> Option<Color> {
    let (dx, dy) = (fx - 0.5, fy - 0.5);
    let r = (dx * dx + dy * dy).sqrt();
    if r > 0.5 {
        return None;
    }
    let h = dy.atan2(dx).to_degrees();
    Some(hsv_to_rgb(h, (r * 2.0).min(1.0) * 0.85 + 0.15, 1.0))
}

/// timer that blinks the caret of a text field
pub const CARET_TIMER: usize = 21;

/// A text field being typed into. Every change goes to the config at once (like every other
/// setting); Esc puts back the value it had before.
struct Edit {
    field: Field,
    text: Vec<char>,
    caret: usize,
    /// other end of the selection (== caret: none)
    anchor: usize,
    before: String,
    blink_on: bool,
    /// high surrogate of a character outside the BMP, waiting for its second half
    high: Option<u16>,
}

impl Edit {
    fn selection(&self) -> (usize, usize) {
        (self.caret.min(self.anchor), self.caret.max(self.anchor))
    }

    fn string(&self) -> String {
        self.text.iter().collect()
    }

    /// Replace the selection by `s` (as much as fits).
    fn insert(&mut self, s: &str) {
        let (a, b) = self.selection();
        self.text.drain(a..b);
        let room = self.field.max().saturating_sub(self.text.len());
        let add: Vec<char> = s.chars().map(|c| if c.is_control() { ' ' } else { c }).take(room).collect();
        let n = add.len();
        self.text.splice(a..a, add);
        self.caret = a + n;
        self.anchor = self.caret;
    }

    /// Start of the word left of `i` (Ctrl + Left, Ctrl + Backspace).
    fn word_left(&self, mut i: usize) -> usize {
        while i > 0 && self.text[i - 1] == ' ' {
            i -= 1;
        }
        while i > 0 && self.text[i - 1] != ' ' {
            i -= 1;
        }
        i
    }

    /// Start of the next word right of `i` (Ctrl + Right, Ctrl + Delete).
    fn word_right(&self, mut i: usize) -> usize {
        let n = self.text.len();
        while i < n && self.text[i] != ' ' {
            i += 1;
        }
        while i < n && self.text[i] == ' ' {
            i += 1;
        }
        i
    }
}

struct Hit {
    rect: RECT,
    effect: Effect,
    /// part of the open colour picker: a click here leaves it open
    keep_picker: bool,
}

pub struct Settings {
    pub hwnd: HWND,
    canvas: Canvas,
    pub visible: bool,
    pub page: usize,
    scroll: i32,
    /// content height of the last paint, for clamping the scroll
    content_h: i32,
    /// the height follows the page
    pub fit: crate::util::AutoHeight,
    bar: crate::scrollbar::ScrollBar,
    hits: Vec<Hit>,
    mouse: Option<(i32, i32)>,
    edit: Option<Edit>,
    picker: Option<Picker>,
    /// the slider held with the mouse: where it was drawn and the value set last
    slide: Option<(Slider, RECT, u32)>,
    /// where the text of the field being edited starts (x, scrolled) and its font, from the
    /// last paint: a click places the caret by it
    edit_origin: Option<(i32, FontSpec)>,
    /// heights of the group boxes of the last layout, in page order: a box is filled before its
    /// rows are drawn, so its height comes from the layout before (laid out again when it changed)
    group_h: Vec<i32>,
    /// the open parts of the changelog
    folds: Vec<String>,
    regrouping: bool,
}

pub const PAGES: &[&str] = &[
    "settings.page_general",
    "settings.page_taskbar",
    "settings.page_widgets",
    "settings.page_popups",
    "settings.page_appearance",
    "settings.page_colors",
    "settings.page_sensors",
    "settings.page_alerts",
    "settings.page_updates",
];
/// Pages with a thin line above them in the navigation: the strip and its windows, the look,
/// measuring and alerts, updates.
const NAV_BREAKS: &[usize] = &[1, 4, 6, 8];
/// Room a line in the navigation takes, in DIP.
const NAV_BREAK_DIP: f32 = 9.0;
/// The page of the widgets (the taskbar menu opens it).
pub const PAGE_WIDGETS: usize = 2;
/// The page of the app updates (a click on the update notification opens it).
pub const PAGE_UPDATES: usize = 8;

/// The taskbar is at a side of the screen (set by the app): the widget list offers stretching
/// a chart over the free height.
pub static VERTICAL: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

impl Settings {
    pub fn new(hinstance: HINSTANCE, class: &str) -> Option<Self> {
        let cls = wide(class);
        let title = wide(&t("settings.title"));
        let hwnd = unsafe {
            CreateWindowExW(
                WINDOW_EX_STYLE(0),
                pcwstr(&cls),
                pcwstr(&title),
                WS_OVERLAPPED | WS_CAPTION | WS_SYSMENU | WS_MINIMIZEBOX | WS_THICKFRAME,
                CW_USEDEFAULT,
                CW_USEDEFAULT,
                10,
                10,
                None,
                None,
                hinstance,
                None,
            )
            .ok()?
        };
        // tests open a given page: GIMBO_STATS_SETTINGS_PAGE=<0..8>
        let page = std::env::var("GIMBO_STATS_SETTINGS_PAGE").ok().and_then(|v| v.parse().ok()).unwrap_or(0).min(PAGES.len() - 1);
        Some(Self { hwnd, canvas: Canvas::new(), visible: false, page, scroll: 0, content_h: 0, fit: Default::default(), bar: Default::default(), hits: Vec::new(), mouse: None, edit: None, picker: None, slide: None, edit_origin: None, group_h: Vec::new(), folds: Vec::new(), regrouping: false })
    }

    fn dpi(&self) -> u32 {
        crate::util::dpi_for_window(self.hwnd).unwrap_or(96)
    }

    /// Switch to page `p` (from the nav, or from outside such as the update toast while the
    /// window is open): an edit on the old page ends, and the new one starts at the top.
    pub fn open_page(&mut self, p: usize) {
        self.end_edit();
        self.close_picker();
        self.slide = None;
        self.page = p.min(PAGES.len() - 1);
        self.scroll = 0;
        self.invalidate();
    }

    /// Bring the window up (centred on the primary work area the first time). A window that
    /// opens is laid out first, so it appears at the height of its page at once.
    pub fn show(&mut self, light: bool, saved: &[i32], base: &Theme, cfg: &Config, m: &MetricsData, autostart: bool) {
        let s = self.dpi() as f32 / 96.0;
        unsafe {
            let title = wide(&t("settings.title"));
            let _ = SetWindowTextW(self.hwnd, pcwstr(&title));
            crate::util::title_bar(self.hwnd, light);
            if !self.visible {
                let mut work = RECT::default();
                let _ = SystemParametersInfoW(SPI_GETWORKAREA, 0, Some(&mut work as *mut _ as *mut _), SYSTEM_PARAMETERS_INFO_UPDATE_FLAGS(0));
                // a small screen (1366 x 768 at 125 %) gets a smaller window, never one whose
                // title bar is off the screen
                let w = ((W_DIP * s) as i32).min(work.right - work.left);
                // screenshots of a whole page: GIMBO_STATS_SETTINGS_H=<DIP> (with the debug dump)
                let tall = crate::util::debug_dump().and(std::env::var("GIMBO_STATS_SETTINGS_H").ok()).and_then(|v| v.parse::<f32>().ok());
                let h = match tall {
                    Some(dip) => (dip * s) as i32,
                    None => ((H_DIP * s) as i32).min(work.bottom - work.top),
                };
                let x = work.left + (work.right - work.left - w) / 2;
                let y = work.top + (work.bottom - work.top - h) / 2;
                // where the user left it last time, else centred; either way as tall as its page
                let placed = crate::util::place_saved(self.hwnd, saved, (MIN_W_DIP, MIN_H_DIP));
                if !placed {
                    let _ = SetWindowPos(self.hwnd, None, x, y, w, h, SWP_NOZORDER);
                }
                if tall.is_none() {
                    self.fit.opened(placed);
                }
                self.scroll = 0;
                // still hidden: lay the page out and fit the height before it shows
                self.render(base, cfg, m, autostart, false);
            }
            // (open and maximized: it stays so; opened again after closing: at its normal size)
            let keep = IsWindowVisible(self.hwnd).as_bool() && IsZoomed(self.hwnd).as_bool();
            let _ = ShowWindow(self.hwnd, if keep { SW_SHOW } else { SW_SHOWNORMAL });
            let _ = SetForegroundWindow(self.hwnd);
            let _ = InvalidateRect(self.hwnd, None, false);
        }
        self.visible = true;
    }

    /// Open and not minimized: something the user can look at.
    pub fn shown(&self) -> bool {
        self.visible && !unsafe { IsIconic(self.hwnd) }.as_bool()
    }

    pub fn hide(&mut self) {
        self.end_edit();
        self.picker = None;
        unsafe {
            let _ = ShowWindow(self.hwnd, SW_HIDE);
        }
        self.visible = false;
    }

    /// A text field has the keyboard.
    pub fn editing(&self) -> bool {
        self.edit.is_some()
    }

    /// Leave the text field (its value is already stored).
    pub fn end_edit(&mut self) {
        if self.edit.take().is_some() {
            unsafe {
                let _ = KillTimer(self.hwnd, CARET_TIMER);
            }
            self.invalidate();
        }
    }

    /// Caret blink (CARET_TIMER).
    pub fn blink(&mut self) {
        if let Some(e) = &mut self.edit {
            e.blink_on = !e.blink_on;
            self.invalidate();
        }
    }

    /// Restart the blink with the caret shown (after a key or a click).
    fn caret_shown(&mut self) {
        if let Some(e) = &mut self.edit {
            e.blink_on = true;
            let ms = unsafe { GetCaretBlinkTime() };
            unsafe {
                SetTimer(self.hwnd, CARET_TIMER, ms.clamp(250, 1200), None);
            }
        }
        self.invalidate();
    }

    /// Character index in the edited text nearest to the window x.
    fn caret_at(&mut self, x: i32) -> usize {
        let (Some(e), Some((ox, f))) = (&self.edit, self.edit_origin) else { return 0 };
        let mut best = (0usize, i32::MAX);
        let mut prefix = String::new();
        for i in 0..=e.text.len() {
            let w = if i == 0 { 0 } else { self.canvas.measure_text(&prefix, f).0 };
            let d = (ox + w - x).abs();
            if d < best.1 {
                best = (i, d);
            }
            if let Some(c) = e.text.get(i) {
                prefix.push(*c);
            }
        }
        best.0
    }

    /// A click on a text field: the keyboard goes there (everything selected), or, in the field
    /// already being edited, the caret moves to the click (Shift: the selection grows).
    fn focus(&mut self, field: Field, cfg: &Config, x: i32, shift: bool) {
        if self.edit.as_ref().is_some_and(|e| e.field == field) {
            let i = self.caret_at(x);
            if let Some(e) = &mut self.edit {
                e.caret = i;
                if !shift {
                    e.anchor = i;
                }
            }
        } else {
            self.end_edit();
            let before = match field {
                Field::CpuName => cfg.cpu_name.clone(),
                Field::GpuName => cfg.gpu_name.clone(),
                Field::Hex => self.picker.as_ref().map(|p| p.color().hex()).unwrap_or_default(),
            };
            if let Some(p) = self.picker.as_mut().filter(|_| field == Field::Hex) {
                p.before_hex = Some(p.target.raw(cfg));
            }
            let text: Vec<char> = before.chars().collect();
            let n = text.len();
            self.edit = Some(Edit { field, text, caret: n, anchor: 0, before, blink_on: true, high: None });
            unsafe {
                let _ = windows::Win32::UI::Input::KeyboardAndMouse::SetFocus(self.hwnd);
            }
        }
        self.caret_shown();
    }

    /// WM_KEYDOWN while a field is edited: editing keys; returns the change to store, if any.
    pub fn key(&mut self, vk: u16, ctrl: bool, shift: bool) -> Option<Effect> {
        let e = self.edit.as_mut()?;
        let n = e.text.len();
        let mut changed = false;
        let moved = |e: &mut Edit, to: usize| {
            e.caret = to;
            if !shift {
                e.anchor = to;
            }
        };
        match vk {
            0x25 => {
                // Left: a selection collapses to its start, else one back
                let (a, b) = e.selection();
                let to = if ctrl { e.word_left(e.caret) } else if a != b && !shift { a } else { e.caret.saturating_sub(1) };
                moved(e, to);
            }
            0x27 => {
                let (a, b) = e.selection();
                let to = if ctrl { e.word_right(e.caret) } else if a != b && !shift { b } else { (e.caret + 1).min(n) };
                moved(e, to);
            }
            0x24 => moved(e, 0),
            0x23 => moved(e, n),
            0x08 | 0x2E => {
                // Backspace / Delete: the selection, else one character (a word with Ctrl)
                let (a, b) = e.selection();
                if a == b {
                    let (from, to) = if vk == 0x08 {
                        (if ctrl { e.word_left(a) } else { a.saturating_sub(1) }, a)
                    } else {
                        (a, if ctrl { e.word_right(a) } else { (a + 1).min(n) })
                    };
                    e.text.drain(from..to);
                    e.caret = from;
                } else {
                    e.text.drain(a..b);
                    e.caret = a;
                }
                e.anchor = e.caret;
                changed = true;
            }
            0x41 if ctrl => {
                e.anchor = 0;
                e.caret = n;
            }
            0x43 | 0x58 if ctrl => {
                let (a, b) = e.selection();
                if a < b {
                    crate::util::set_clipboard(&e.text[a..b].iter().collect::<String>());
                    if vk == 0x58 {
                        e.insert("");
                        changed = true;
                    }
                }
            }
            0x56 if ctrl => {
                if let Some(text) = crate::util::get_clipboard() {
                    // lines and tabs become single spaces ("a\r\nb" is "a b"); other spaces stay
                    e.insert(text.split(['\r', '\n', '\t']).filter(|s| !s.is_empty()).collect::<Vec<_>>().join(" ").trim());
                    changed = true;
                }
            }
            0x0D => {
                self.end_edit();
                return None;
            }
            0x1B => {
                let (field, before, typed) = (e.field, e.before.clone(), e.string() != e.before);
                self.end_edit();
                // (a hex code typed is stored as it goes: typed back to the old one, the setting
                // is still a fixed colour, so the hex field restores in any case)
                if field != Field::Hex {
                    return if typed { self.edited(field, before) } else { None };
                }
                // the setting as it was (automatic, a palette name), not only its colour
                let p = self.picker.as_mut()?;
                if let Some(c) = Color::from_hex(&before) {
                    p.set_color(c);
                }
                // (only a colour picked in this picker is replaced among the recent ones)
                if p.last.is_some() {
                    p.last = Some(before);
                }
                let (target, raw) = (p.target, p.before_hex.clone()?);
                self.invalidate();
                return Some(cfg_fx(move |c| if raw.is_empty() { target.reset(c) } else { target.set(c, &raw) }));
            }
            _ => return None,
        }
        let (field, text) = (e.field, e.string());
        self.caret_shown();
        if changed {
            self.edited(field, text)
        } else {
            None
        }
    }

    /// The text of `field` changed to `text`: the change to store (a hex code only once it is
    /// a whole colour, which the picker then shows).
    fn edited(&mut self, field: Field, text: String) -> Option<Effect> {
        match field {
            Field::CpuName | Field::GpuName => Some(field.name_effect(text)),
            Field::Hex => {
                let c = Color::from_hex(&text).filter(|_| text.trim_start_matches('#').len() == 6)?;
                let p = self.picker.as_mut()?;
                p.set_color(c);
                let e = p.effect();
                self.invalidate();
                e
            }
        }
    }

    /// The mouse is held on the picker's field or bar.
    pub fn dragging(&self) -> bool {
        self.slide.is_some() || self.bar.dragging() || self.picker.as_ref().is_some_and(|p| p.drag.is_some())
    }

    /// Mouse moved while held: go on picking or sliding; the change to store.
    pub fn drag_to(&mut self, x: i32, y: i32) -> Option<Effect> {
        if let Some(s) = self.bar.drag_to(y) {
            if s != self.scroll {
                self.scroll = s;
                self.invalidate();
            }
            return None;
        }
        if let Some((s, r, last)) = self.slide.as_mut() {
            let v = s.value_at(*r, x);
            if v == *last {
                return None;
            }
            *last = v;
            return Some(s.effect(v));
        }
        let p = self.picker.as_mut()?;
        let part = p.drag?;
        p.pick_at(part, x, y);
        let e = p.effect();
        self.invalidate();
        e
    }

    /// Pressed on the picker's field or bar: pick there, keep picking while the mouse moves.
    fn start_drag(&mut self, part: Effect2, x: i32, y: i32) -> Option<Effect> {
        self.end_edit();
        let p = self.picker.as_mut()?;
        p.drag = Some(part);
        p.pick_at(part, x, y);
        let e = p.effect();
        unsafe {
            let _ = windows::Win32::UI::Input::KeyboardAndMouse::SetCapture(self.hwnd);
        }
        self.invalidate();
        e
    }

    /// Mouse released.
    pub fn drag_end(&mut self) {
        if self.bar.release() {
            unsafe {
                let _ = windows::Win32::UI::Input::KeyboardAndMouse::ReleaseCapture();
            }
            self.invalidate();
        }
        if self.slide.take().is_some() {
            unsafe {
                let _ = windows::Win32::UI::Input::KeyboardAndMouse::ReleaseCapture();
            }
        }
        if let Some(p) = &mut self.picker {
            if p.drag.take().is_some() {
                unsafe {
                    let _ = windows::Win32::UI::Input::KeyboardAndMouse::ReleaseCapture();
                }
            }
        }
        // a scroll bar that went away mid-drag (the page got shorter) left no drag to end, but
        // the capture is still here: clicks on the taskbar would land in this window
        unsafe {
            use windows::Win32::UI::Input::KeyboardAndMouse::{GetCapture, ReleaseCapture};
            if GetCapture() == self.hwnd {
                let _ = ReleaseCapture();
            }
        }
    }

    /// Close the colour picker (and its hex field).
    fn close_picker(&mut self) {
        if self.edit.as_ref().is_some_and(|e| e.field == Field::Hex) {
            self.end_edit();
        }
        if self.picker.take().is_some() {
            self.invalidate();
        }
    }

    /// WM_CHAR while a field is edited: typed text; returns the change to store.
    pub fn char_in(&mut self, unit: u16) -> Option<Effect> {
        let e = self.edit.as_mut()?;
        // controls (Backspace, Enter, Esc, Ctrl + letters) come as keys
        if unit < 0x20 || unit == 0x7F {
            return None;
        }
        let c = if (0xD800..0xDC00).contains(&unit) {
            e.high = Some(unit);
            return None;
        } else if (0xDC00..0xE000).contains(&unit) {
            let hi = e.high.take()?;
            char::decode_utf16([hi, unit]).next()?.ok()?
        } else {
            char::from_u32(unit as u32)?
        };
        e.insert(&c.to_string());
        let (field, text) = (e.field, e.string());
        self.caret_shown();
        self.edited(field, text)
    }

    pub fn invalidate(&self) {
        if self.visible {
            unsafe {
                let _ = InvalidateRect(self.hwnd, None, false);
            }
        }
    }

    /// Scroll by a wheel delta (120 per notch; touchpads send many small ones).
    /// Page up/down, Home, End and the arrows while no text field is being edited.
    pub fn scroll_key(&mut self, vk: u16) {
        if let Some(s) = crate::pagewin::key_scroll(self.hwnd, self.scroll, vk) {
            self.scroll = s;
            self.invalidate();
        }
    }

    pub fn wheel(&mut self, delta: i32) {
        self.scroll = (self.scroll - crate::scrollbar::wheel_px(delta, self.dpi())).max(0);
        self.invalidate();
    }

    /// Mouse moved (client coords): true when the hover changed (the scroll bar widens under
    /// the mouse too).
    pub fn mouse_move(&mut self, x: i32, y: i32) -> bool {
        let before = self.hit_index(self.mouse);
        let bar_before = self.mouse.is_some_and(|(mx, my)| self.bar.over(mx, my));
        self.mouse = Some((x, y));
        before != self.hit_index(self.mouse) || bar_before != self.bar.over(x, y)
    }

    pub fn mouse_leave(&mut self) {
        self.mouse = None;
        self.invalidate();
    }

    fn hit_index(&self, at: Option<(i32, i32)>) -> Option<usize> {
        let (x, y) = at?;
        self.hits.iter().position(|h| x >= h.rect.left && x < h.rect.right && y >= h.rect.top && y < h.rect.bottom)
    }

    pub fn over_control(&self, x: i32, y: i32) -> bool {
        self.hit_index(Some((x, y))).is_some()
    }

    /// The effect of a click at (x, y), taken out of the hit list (it is rebuilt on the next paint).
    /// A click outside the text field being edited leaves it.
    pub fn click(&mut self, x: i32, y: i32, cfg: &Config, shift: bool) -> Option<Effect> {
        let page = crate::pagewin::page_step(self.hwnd);
        if self.bar.press(x, y, &mut self.scroll, page) {
            if self.bar.dragging() {
                unsafe {
                    let _ = windows::Win32::UI::Input::KeyboardAndMouse::SetCapture(self.hwnd);
                }
            }
            self.invalidate();
            return None;
        }
        let Some(i) = self.hit_index(Some((x, y))) else {
            self.end_edit();
            return None;
        };
        let hit = self.hits.swap_remove(i);
        // the hit list is built anew by the next paint: without one (opening a file, a dialog
        // cancelled) the button just clicked would not answer again
        self.invalidate();
        // the picker stays open while it is used; anything else closes it
        if !hit.keep_picker {
            self.close_picker();
        }
        match hit.effect {
            Effect::Focus(f) => {
                self.focus(f, cfg, x, shift);
                None
            }
            Effect::Page(p) => {
                self.open_page(p);
                None
            }
            e @ (Effect::OpenPicker(..) | Effect::OpenPickerShown(..)) => {
                let (target, start, shown) = match e {
                    Effect::OpenPicker(t, s) => (t, s, None),
                    Effect::OpenPickerShown(t, c) => (t, None, Some(c)),
                    _ => unreachable!(),
                };
                self.end_edit();
                if self.picker.as_ref().is_some_and(|p| p.target == target) {
                    self.close_picker();
                    return None;
                }
                let c = start.or_else(|| target.current(cfg)).or(shown).unwrap_or(cfg.accent_color());
                self.picker = Some(Picker::new(target, c));
                self.invalidate();
                // "Own" chosen: that colour at once
                start.map(|c| {
                    let hex = c.hex();
                    cfg_fx(move |cf| target.set(cf, &hex))
                })
            }
            Effect::ClosePicker => {
                self.close_picker();
                None
            }
            Effect::Fold(key) => {
                if let Some(i) = self.folds.iter().position(|k| *k == key) {
                    self.folds.remove(i);
                } else {
                    self.folds.push(key);
                }
                self.invalidate();
                None
            }
            Effect::PickSv => self.start_drag(Effect2::Sv, x, y),
            Effect::PickHue => self.start_drag(Effect2::Hue, x, y),
            Effect::Slide(s) => {
                self.end_edit();
                let v = s.value_at(hit.rect, x);
                self.slide = Some((s, hit.rect, v));
                unsafe {
                    let _ = windows::Win32::UI::Input::KeyboardAndMouse::SetCapture(self.hwnd);
                }
                Some(s.effect(v))
            }
            Effect::PickColor(c) => {
                self.end_edit();
                let p = self.picker.as_mut()?;
                p.set_color(c);
                // a recent colour taken is not a step of the drag before it (that colour stays in
                // the list), and adjusting it afterwards is a new one, not a replacement of it
                p.last = None;
                self.invalidate();
                let e = self.picker.as_mut()?.effect();
                self.picker.as_mut()?.last = None;
                e
            }
            e => {
                self.end_edit();
                Some(e)
            }
        }
    }

    /// WM_PAINT: lay the page out with the current config and data, then copy it to the window.
    pub fn paint(&mut self, base: &Theme, cfg: &Config, m: &MetricsData, autostart: bool) {
        self.render(base, cfg, m, autostart, true);
    }

    /// Lay the page out; `present` = paint it into the window, else only measure (and fit the
    /// height when due).
    fn render(&mut self, base: &Theme, cfg: &Config, m: &MetricsData, autostart: bool, present: bool) {
        // the design may have changed while the window is open
        crate::util::title_bar(self.hwnd, base.light);
        crate::lhm::set_window(self.hwnd);
        crate::update::set_window(self.hwnd);
        // screenshots of a field being edited: GIMBO_STATS_SETTINGS_EDIT=cpu|gpu (with the dump)
        if self.edit.is_none() && crate::util::debug_dump().is_some() {
            if let Ok(v) = std::env::var("GIMBO_STATS_SETTINGS_EDIT") {
                let field = if v == "gpu" { Field::GpuName } else { Field::CpuName };
                let text: Vec<char> = if field == Field::GpuName { cfg.gpu_name.chars().collect() } else { cfg.cpu_name.chars().collect() };
                let n = text.len();
                self.edit = Some(Edit { field, text, caret: n, anchor: n, before: String::new(), blink_on: true, high: None });
                std::env::remove_var("GIMBO_STATS_SETTINGS_EDIT");
            }
        }
        // screenshots of the end of a long page: GIMBO_STATS_SETTINGS_SCROLL=<px> (with the dump),
        // once the page has been measured
        if present && self.content_h > 0 && crate::util::debug_dump().is_some() {
            if let Some(px) = std::env::var("GIMBO_STATS_SETTINGS_SCROLL").ok().and_then(|v| v.parse::<i32>().ok()) {
                self.scroll = px;
                std::env::remove_var("GIMBO_STATS_SETTINGS_SCROLL");
            }
        }
        // screenshots of the changelog opened: GIMBO_STATS_SETTINGS_FOLDS=cl:<version>,cl:earlier
        if crate::util::debug_dump().is_some() {
            if let Ok(v) = std::env::var("GIMBO_STATS_SETTINGS_FOLDS") {
                self.folds = v.split(',').map(str::to_string).collect();
                std::env::remove_var("GIMBO_STATS_SETTINGS_FOLDS");
            }
        }
        // screenshots of the colour picker: GIMBO_STATS_SETTINGS_PICKER=accent|cpu|text|rx
        if self.picker.is_none() && crate::util::debug_dump().is_some() {
            if let Ok(v) = std::env::var("GIMBO_STATS_SETTINGS_PICKER") {
                let target = match v.as_str() {
                    "cpu" => ColorTarget::Module("cpu"),
                    "text" => ColorTarget::Text,
                    "rx" => ColorTarget::Rx,
                    _ => ColorTarget::Accent,
                };
                let c = target.current(cfg).unwrap_or(cfg.accent_color());
                self.picker = Some(Picker::new(target, c));
                std::env::remove_var("GIMBO_STATS_SETTINGS_PICKER");
            }
        }
        let mut rc = RECT::default();
        unsafe {
            let _ = GetClientRect(self.hwnd, &mut rc);
        }
        let (w, h) = ((rc.right - rc.left).max(1), (rc.bottom - rc.top).max(1));
        let mut th = base.clone();
        th.scale = self.dpi() as f32 / 96.0;
        self.canvas.resize(w, h);
        self.hits.clear();
        let light = th.light;
        let pal = Palette::new(light);
        self.canvas.fill_rect(0, 0, w, h, pal.bg);

        // page content, scrolled
        let nav = th.s(NAV_DIP);
        let bottom = th.s(24.0);
        let max_scroll = (self.content_h + bottom - h).max(0);
        self.scroll = self.scroll.min(max_scroll);
        let hover = self.mouse;
        let mut ui = Ui { c: &mut self.canvas, t: &th, pal: &pal, x: nav + th.s(24.0), w: w - nav - th.s(48.0), y: th.s(20.0) - self.scroll, hits: &mut self.hits, mouse: hover, edit: self.edit.as_ref(), edit_origin: None, picker: self.picker.as_mut(), recent: &cfg.recent_colors, groups_prev: &self.group_h, folds: &self.folds, groups: Vec::new(), group: None, sub: false, disabled: false };
        match self.page {
            0 => page_general(&mut ui, cfg, autostart),
            1 => page_taskbar(&mut ui, cfg),
            2 => page_widgets(&mut ui, cfg, m),
            3 => page_popups(&mut ui, cfg, m),
            4 => page_appearance(&mut ui, cfg),
            5 => page_colors(&mut ui, cfg),
            6 => page_sensors(&mut ui, cfg, m),
            7 => page_alerts(&mut ui, cfg, m),
            _ => page_updates(&mut ui, cfg),
        }
        ui.end_group();
        let groups = std::mem::take(&mut ui.groups);
        self.content_h = ui.y + self.scroll;
        self.edit_origin = ui.edit_origin;
        // a box changed its height (first paint of a page, a row that grew): lay out once more,
        // so every box is filled at its new height before anything is shown
        if groups != self.group_h {
            self.group_h = groups;
            if !self.regrouping {
                self.regrouping = true;
                self.render(base, cfg, m, autostart, present);
                self.regrouping = false;
                return;
            }
        }
        self.bar.draw(&mut self.canvas, th.scale, th.text, w, 0, h, self.content_h + bottom, self.scroll, hover);
        // never shorter than the navigation with the links under it (a short page like Updates)
        let nav_h = th.s(64.0 + PAGES.len() as f32 * 38.0 + NAV_BREAKS.len() as f32 * NAV_BREAK_DIP + 80.0);
        self.fit.apply(self.hwnd, (self.content_h + bottom).max(nav_h), h);
        if !present {
            return;
        }

        // navigation column on top of everything scrolled under it
        self.canvas.fill_rect(0, 0, nav, h, pal.nav);
        let nf = FontSpec { px: th.s(13.0), weight: FW_NORMAL };
        let tf = FontSpec { px: th.s(18.0), weight: FW_SEMIBOLD };
        self.canvas.draw_text("Gimbo Stats", th.s(20.0), th.s(18.0), tf, th.text);
        let mut y = th.s(64.0);
        let item_h = th.s(36.0);
        for (i, key) in PAGES.iter().enumerate() {
            if NAV_BREAKS.contains(&i) {
                self.canvas.fill_rect(th.s(22.0), y + th.s(3.0), nav - th.s(44.0), th.s(1.0).max(1), th.text.alpha(0.12));
                y += th.s(NAV_BREAK_DIP);
            }
            let r = RECT { left: th.s(8.0), top: y, right: nav - th.s(8.0), bottom: y + item_h };
            let hovered = hover.is_some_and(|(mx, my)| mx >= r.left && mx < r.right && my >= r.top && my < r.bottom);
            if i == self.page || hovered {
                let a = if i == self.page { 0.10 } else { 0.05 };
                self.canvas.fill_round_rect(r.left, r.top, r.right - r.left, item_h, th.s(5.0) as f32, th.text.alpha(a));
            }
            if i == self.page {
                self.canvas.fill_round_rect(r.left, y + th.s(10.0), th.s(3.0), item_h - th.s(20.0), th.s(1.5) as f32, th.accent);
            }
            let label = t(key);
            let lh = self.canvas.measure_text(&label, nf).1;
            self.canvas.draw_text(&label, r.left + th.s(14.0), y + (item_h - lh) / 2, nf, th.text);
            self.hits.push(Hit { rect: r, effect: Effect::Page(i), keep_picker: false });
            y += item_h + th.s(2.0);
        }
        // bottom of the navigation: the project on GitHub and the version (its release notes),
        // both links: underlined under the mouse
        let vf = FontSpec { px: th.s(11.0), weight: FW_NORMAL };
        let gf = FontSpec { px: th.s(12.0), weight: FW_SEMIBOLD };
        let ver = tf_ver();
        let github = format!("{} \u{2197}", t("settings.github"));
        let (vw, vh) = self.canvas.measure_text(&ver, vf);
        let (gw, gh) = self.canvas.measure_text(&github, gf);
        let lx = th.s(20.0);
        let vy = h - vh - th.s(14.0);
        let gy = vy - gh - th.s(6.0);
        let links = [
            (github, gf, gy, gw, gh, th.accent, crate::update::PROJECT_PAGE.to_string()),
            (ver, vf, vy, vw, vh, th.dim, format!("{}/releases/tag/v{}", crate::update::PROJECT_PAGE, crate::util::VERSION)),
        ];
        for (text, font, y, w_, h_, col, url) in links {
            let r = RECT { left: lx, top: y, right: lx + w_, bottom: y + h_ };
            let over = hover.is_some_and(|(mx, my)| mx >= r.left && mx < r.right && my >= r.top && my < r.bottom);
            let c = if over && col == th.dim { th.text } else { col };
            self.canvas.draw_text(&text, lx, y, font, c);
            if over {
                self.canvas.fill_rect(lx, y + h_ - th.s(1.0).max(1), w_, th.s(1.0).max(1), c);
            }
            self.hits.push(Hit { rect: r, effect: Effect::Open(url), keep_picker: false });
        }

        if let Some(dir) = crate::util::debug_dump() {
            let _ = self.canvas.save_bmp(&std::path::Path::new(&dir).join(format!("settings-{}.bmp", self.page)));
        }
        unsafe {
            let mut ps = PAINTSTRUCT::default();
            let hdc = BeginPaint(self.hwnd, &mut ps);
            self.canvas.paint_dc(hdc);
            let _ = EndPaint(self.hwnd, &ps);
        }
    }
}

fn tf_ver() -> String {
    tf("settings.version", &[("v", crate::util::VERSION)])
}

struct Ui<'a> {
    c: &'a mut Canvas,
    t: &'a Theme,
    pal: &'a Palette,
    /// left edge and width of the content column
    x: i32,
    w: i32,
    y: i32,
    hits: &'a mut Vec<Hit>,
    mouse: Option<(i32, i32)>,
    /// the text field being edited, and where its text started on this paint
    edit: Option<&'a Edit>,
    edit_origin: Option<(i32, FontSpec)>,
    /// the open colour picker (its areas are recorded on paint) and the colours picked last
    picker: Option<&'a mut Picker>,
    recent: &'a [String],
    /// group box heights of the last layout, and the ones of this one
    groups_prev: &'a [i32],
    /// the open parts of the changelog
    folds: &'a [String],
    groups: Vec<i32>,
    /// the open group box: its top, and whether no row is in it yet
    group: Option<(i32, bool)>,
    /// rows that belong to the row above: indented and a little lower
    sub: bool,
    /// rows of an option that is off: dimmed and without clicks
    disabled: bool,
}

impl Ui<'_> {
    fn f(&self, dip: f32, weight: i32) -> FontSpec {
        FontSpec { px: self.t.s(dip), weight }
    }

    fn hovered(&self, r: &RECT) -> bool {
        self.mouse.is_some_and(|(x, y)| x >= r.left && x < r.right && y >= r.top && y < r.bottom)
    }

    fn hit(&mut self, r: RECT, e: Effect) {
        if r.bottom > 0 && !self.disabled {
            self.hits.push(Hit { rect: r, effect: e, keep_picker: false });
        }
    }

    /// A hit that belongs to the open colour picker (a click there leaves it open).
    fn hit_keep(&mut self, r: RECT, e: Effect) {
        if r.bottom > 0 && !self.disabled {
            self.hits.push(Hit { rect: r, effect: e, keep_picker: true });
        }
    }

    /// The colour picker is open for `target`.
    fn picking(&self, target: ColorTarget) -> bool {
        self.picker.as_ref().is_some_and(|p| p.target == target)
    }

    /// Height the picker panel adds to a row.
    fn picker_h(&self) -> i32 {
        self.t.s(PICKER_DIP)
    }

    /// A row that grows by the picker panel while it is open for `target`: returns the part
    /// for the row's own controls, and draws the panel below them.
    fn color_row(&mut self, title: &str, desc: &str, target: ColorTarget, control_w: i32) -> (i32, i32) {
        if !self.picking(target) {
            return self.row_ex(title, desc, control_w, 0);
        }
        let extra = self.picker_h();
        // the text stays centred in the row's own part, the panel goes below
        let full = self.row_full(title, desc, control_w, extra, false);
        let top = (full.0, full.1 - extra);
        self.picker_panel(full.0 + full.1 - extra);
        top
    }

    /// The panel of the open picker at `y` inside the current card: the saturation/brightness
    /// field, the hue bar, the colour with its hex code, the colours picked last, Default and
    /// Done.
    fn picker_panel(&mut self, y: i32) {
        let Some((h, s, v, target)) = self.picker.as_ref().map(|p| (p.h, p.s, p.v, p.target)) else { return };
        let pad = self.t.s(16.0);
        let x0 = self.x + pad;
        let line = self.t.text.alpha(0.08);
        self.c.fill_rect(x0, y, self.w - pad * 2, self.t.s(1.0), line);
        let top = y + self.t.s(14.0);
        // saturation (right) and brightness (up) at this hue
        let (fw, fh) = (self.t.s(196.0), self.t.s(112.0));
        let rad = self.t.s(4.0) as f32;
        let r = rad;
        let (fwf, fhf) = (fw as f32, fh as f32);
        self.c.fill_with(x0, top, fw, fh, |fx, fy| {
            // rounded corners
            let (px, py) = (fx * (fwf - 1.0), fy * (fhf - 1.0));
            let cx = px.clamp(r, fwf - 1.0 - r);
            let cy = py.clamp(r, fhf - 1.0 - r);
            if (px - cx).powi(2) + (py - cy).powi(2) > r * r {
                return None;
            }
            Some(hsv_to_rgb(h, fx, 1.0 - fy))
        });
        self.c.stroke_round_rect_r(x0, top, fw, fh, rad, self.pal.border);
        let sv = RECT { left: x0, top, right: x0 + fw, bottom: top + fh };
        let (mx, my) = (x0 as f32 + s * (fw - 1) as f32, top as f32 + (1.0 - v) * (fh - 1) as f32);
        let ring = self.t.s(6.0) as f32;
        self.c.fill_circle(mx, my, ring + 1.5, Color::rgba(0, 0, 0, 120));
        self.c.fill_circle(mx, my, ring, Color::rgb(255, 255, 255));
        self.c.fill_circle(mx, my, ring - 2.0 * self.t.scale, hsv_to_rgb(h, s, v));
        self.hit_keep(sv, Effect::PickSv);

        // right of the field: the hue bar, then colour, hex code and buttons, then the recent ones
        let rx = x0 + fw + self.t.s(20.0);
        let rw = self.x + self.w - pad - rx;
        let bh = self.t.s(14.0);
        let by = top + self.t.s(4.0);
        let br = bh as f32 / 2.0;
        let rwf = rw as f32;
        self.c.fill_with(rx, by, rw, bh, |fx, fy| {
            let (px, py) = (fx * (rwf - 1.0), fy * (bh as f32 - 1.0));
            // (a bar narrower than its height: no panic of clamp with min above max)
            let cx = px.clamp(br, (rwf - 1.0 - br).max(br));
            if (px - cx).powi(2) + (py - br + 0.5).powi(2) > br * br {
                return None;
            }
            Some(hsv_to_rgb(fx * 360.0, 1.0, 1.0))
        });
        let hue = RECT { left: rx, top: by - self.t.s(4.0), right: rx + rw, bottom: by + bh + self.t.s(4.0) };
        let hx = rx as f32 + h / 360.0 * (rw - 1) as f32;
        let (kw, kh) = (self.t.s(8.0), bh + self.t.s(6.0));
        let kx = (hx - kw as f32 / 2.0).round() as i32;
        self.c.fill_round_rect(kx - 1, by - self.t.s(3.0) - 1, kw + 2, kh + 2, self.t.s(3.0) as f32, Color::rgba(0, 0, 0, 120));
        self.c.fill_round_rect(kx, by - self.t.s(3.0), kw, kh, self.t.s(3.0) as f32, Color::rgb(255, 255, 255));
        self.hit_keep(hue, Effect::PickHue);

        let row_y = by + bh + self.t.s(16.0);
        let sw = self.t.s(32.0);
        let cur = hsv_to_rgb(h, s, v);
        self.c.fill_round_rect(rx, row_y, sw, sw, rad, cur);
        self.c.stroke_round_rect_r(rx, row_y, sw, sw, rad, self.t.dim.alpha(0.5));
        let hex_r = RECT { left: rx + sw + self.t.s(10.0), top: row_y, right: rx + sw + self.t.s(10.0) + self.t.s(96.0), bottom: row_y + sw };
        self.text_box(hex_r, Field::Hex, &cur.hex(), "", false);
        // Default (not for the accent: it has its palette) and Done, at the right
        let mut bx = self.x + self.w - pad;
        let done = t("settings.done");
        let f = self.f(12.5, FW_NORMAL);
        for (label, e) in [(done, Some(Effect::ClosePicker)), (t("settings.color_default"), (target != ColorTarget::Accent).then(|| cfg_fx(move |c| target.reset(c))))] {
            let Some(e) = e else { continue };
            let bw = self.c.measure_text(&label, f).0 + self.t.s(24.0);
            bx -= bw;
            let r = RECT { left: bx, top: row_y, right: bx + bw, bottom: row_y + sw };
            let hov = self.hovered(&r);
            self.c.fill_round_rect(r.left, r.top, bw, sw, self.t.s(5.0) as f32, if hov { self.t.text.alpha(0.14) } else { self.pal.control });
            self.c.stroke_round_rect_r(r.left, r.top, bw, sw, self.t.s(5.0) as f32, self.pal.border);
            let (tw, th) = self.c.measure_text(&label, f);
            self.c.draw_text(&label, r.left + (bw - tw) / 2, r.top + (sw - th) / 2, f, self.t.text);
            // Done keeps nothing open; Default closes it like any other change
            if matches!(e, Effect::ClosePicker) {
                self.hit_keep(r, e);
            } else {
                self.hit(r, e);
            }
            bx -= self.t.s(8.0);
        }

        let ry = row_y + sw + self.t.s(14.0);
        let lf = self.f(11.5, FW_NORMAL);
        let label = t("settings.color_recent");
        let (lw, lh) = self.c.measure_text(&label, lf);
        let rs = self.t.s(20.0);
        self.c.draw_text(&label, rx, ry + (rs - lh) / 2, lf, self.t.dim);
        let mut cx = rx + lw + self.t.s(10.0);
        if self.recent.is_empty() {
            let none = t("settings.color_recent_none");
            self.c.draw_text(&none, cx, ry + (rs - lh) / 2, lf, self.t.dim.alpha(0.7));
        }
        let recent: Vec<Color> = self.recent.iter().filter_map(|h| Color::from_hex(h)).collect();
        for c in recent {
            let r = RECT { left: cx, top: ry, right: cx + rs, bottom: ry + rs };
            self.c.fill_round_rect(cx, ry, rs, rs, rad, c);
            self.c.stroke_round_rect_r(cx, ry, rs, rs, rad, self.t.dim.alpha(0.5));
            if self.hovered(&r) {
                let o = self.t.s(2.0);
                self.c.stroke_round_rect_r(cx - o, ry - o, rs + o * 2, rs + o * 2, rad + 2.0, self.t.text);
            }
            self.hit_keep(r, Effect::PickColor(c));
            cx += rs + self.t.s(6.0);
        }
        if let Some(p) = self.picker.as_mut() {
            (p.sv, p.hue) = (sv, hue);
        }
    }

    fn heading(&mut self, text: &str) {
        let f = self.f(22.0, FW_SEMIBOLD);
        let (_, h) = self.c.draw_text(text, self.x, self.y, f, self.t.text);
        self.y += h + self.t.s(14.0);
    }

    fn section(&mut self, text: &str) {
        self.y += self.t.s(10.0);
        let f = self.f(13.0, FW_SEMIBOLD);
        let (_, h) = self.c.draw_text(text, self.x, self.y, f, self.t.text);
        self.y += h + self.t.s(8.0);
    }

    /// Starts a group box under the heading `title`: the rows after it share one box, divided by
    /// thin lines. `end_group` (or the next group) closes it.
    fn group(&mut self, title: &str) {
        self.group_with(title, "");
    }

    /// `group` with a dimmer text between the heading and the box.
    fn group_with(&mut self, title: &str, note: &str) {
        self.end_group();
        self.section(title);
        if !note.is_empty() {
            self.y -= self.t.s(2.0);
            self.note(note);
            self.y -= self.t.s(2.0);
        }
        let h = self.groups_prev.get(self.groups.len()).copied().unwrap_or(0);
        if h > 0 {
            let r = self.t.s(8.0) as f32;
            self.c.fill_round_rect(self.x, self.y, self.w, h, r, self.pal.card);
            self.c.stroke_round_rect_r(self.x, self.y, self.w, h, r, self.pal.border);
        }
        self.group = Some((self.y, true));
    }

    fn end_group(&mut self) {
        if let Some((top, _)) = self.group.take() {
            self.groups.push(self.y - top);
            self.y += self.t.s(8.0);
        }
        self.sub = false;
        self.disabled = false;
    }

    fn note(&mut self, text: &str) {
        let f = self.f(12.0, FW_NORMAL);
        for line in self.c.wrap(text, f, self.w) {
            let (_, h) = self.c.draw_text(&line, self.x, self.y, f, self.t.dim);
            self.y += h;
        }
        self.y += self.t.s(10.0);
    }

    /// A card row: title (and a dimmer description) on the left; returns the y of the row and
    /// its height so the caller can place a control on the right.
    fn row(&mut self, title: &str, desc: &str) -> (i32, i32) {
        let cw = self.t.s(250.0).min(self.w / 2);
        self.row_ex(title, desc, cw, 0)
    }

    /// A row with `control_w` px kept free on the right for the text, and `extra_h` px more
    /// height below the text (a second line of controls); the text sits at the top then.
    fn row_ex(&mut self, title: &str, desc: &str, control_w: i32, extra_h: i32) -> (i32, i32) {
        self.row_full(title, desc, control_w, extra_h, extra_h > 0)
    }

    /// `row_ex`; `text_top` = the text at the top, else centred in the part above `extra_h`.
    fn row_full(&mut self, title: &str, desc: &str, control_w: i32, extra_h: i32, text_top: bool) -> (i32, i32) {
        let tf = self.f(13.0, FW_NORMAL);
        let df = self.f(11.5, FW_NORMAL);
        let pad = self.t.s(16.0);
        // a row that belongs to the one above starts under its text
        let indent = if self.sub { self.t.s(22.0) } else { 0 };
        let text_w = self.w - pad * 2 - control_w - indent;
        let th = self.c.measure_text(title, tf).1;
        let dlines = if desc.is_empty() { Vec::new() } else { self.c.wrap(desc, df, text_w) };
        let dh = self.c.measure_text("X", df).1;
        let grouped = self.group.is_some();
        let min_h = self.t.s(if self.sub { 50.0 } else if grouped { 58.0 } else { 64.0 });
        let vpad = if grouped { self.t.s(12.0) } else { pad };
        let h = (vpad * 2 + th + dh * dlines.len() as i32).max(min_h) + extra_h;
        if let Some((_, first)) = self.group.as_mut() {
            // one box for the group: a thin line between its rows
            if !*first {
                let line = self.t.s(1.0).max(1);
                self.c.fill_rect(self.x + line, self.y, self.w - line * 2, line, self.pal.border);
            }
            *first = false;
        } else {
            let r = self.t.s(6.0) as f32;
            self.c.fill_round_rect(self.x, self.y, self.w, h, r, self.pal.card);
            self.c.stroke_round_rect_r(self.x, self.y, self.w, h, r, self.pal.border);
        }
        let text_h = th + dh * dlines.len() as i32;
        let mut ty = if text_top { self.y + vpad } else { self.y + (h - extra_h - text_h) / 2 };
        let (tc, dc) = if self.disabled { (self.t.dim, self.t.dim.alpha(0.6)) } else { (self.t.text, self.t.dim) };
        self.c.draw_text(title, self.x + pad + indent, ty, tf, tc);
        ty += th;
        for l in &dlines {
            self.c.draw_text(l, self.x + pad + indent, ty, df, dc);
            ty += dh;
        }
        let top = self.y;
        self.y += h + if grouped { 0 } else { self.t.s(4.0) };
        (top, h)
    }

    /// A row with lines under its text: the highlights of an update, a version of the changelog.
    /// `control_w` px stay free on the right; returns the row and the height of its head (for a
    /// button beside the title).
    fn row_lines(&mut self, title: &str, desc: &str, control_w: i32, lines: &[(Look, String)]) -> ((i32, i32), i32) {
        let pad = self.t.s(16.0);
        let indent = if self.sub { self.t.s(22.0) } else { 0 };
        let w = self.w - pad * 2 - indent - self.t.s(8.0);
        let mut laid = Vec::new();
        let mut h = 0;
        for (look, text) in lines {
            let (dip, weight, mark, gap) = match look {
                Look::Point => (12.5, FW_NORMAL, "✓  ", 3.0),
                Look::Head => (12.0, FW_SEMIBOLD, "", 10.0),
                Look::Fix => (12.0, FW_NORMAL, "•  ", 1.0),
            };
            let f = self.f(dip, weight);
            let hang = if mark.is_empty() { 0 } else { self.c.measure_text(mark, f).0 };
            h += self.t.s(gap);
            for (i, l) in self.c.wrap(text, f, w - hang).into_iter().enumerate() {
                let lh = self.c.measure_text("X", f).1;
                laid.push((h, if i == 0 { mark } else { "" }, hang, l, f, *look));
                h += lh;
            }
        }
        let extra = if laid.is_empty() { 0 } else { h + self.t.s(12.0) };
        let r = self.row_full(title, desc, control_w, extra, extra > 0);
        let head = r.1 - extra;
        let (x, top) = (self.x + pad + indent, r.0 + head - self.t.s(6.0));
        for (y, mark, hang, l, f, look) in laid {
            let c = if look == Look::Point { self.t.text } else { self.t.dim };
            if !mark.is_empty() {
                self.c.draw_text(mark, x, top + y, f, if look == Look::Point { self.t.accent } else { c });
            }
            self.c.draw_text(&l, x + hang, top + y, f, c);
        }
        (r, head)
    }

    /// A part of the changelog that opens and shuts with a click on its head (an arrow on the
    /// right); `teaser` stands under the title while it is shut. Returns whether it is open.
    fn fold_row(&mut self, key: &str, title: &str, teaser: &str, lines: &[(Look, String)]) -> bool {
        let open = self.folds.iter().any(|k| k == key);
        let arrow = self.t.s(28.0);
        // the teaser on one line, cut with "…"
        let df = self.f(11.5, FW_NORMAL);
        let indent = if self.sub { self.t.s(22.0) } else { 0 };
        let tw = self.w - self.t.s(32.0) - arrow - indent - self.c.measure_text("…", df).0;
        let teaser = match self.c.wrap(teaser, df, tw).as_slice() {
            [] => String::new(),
            [one] => one.clone(),
            [first, ..] => format!("{}…", first.trim_end()),
        };
        let (r, head) = self.row_lines(title, if open { "" } else { &teaser }, arrow, if open { lines } else { &[] });
        let f = self.f(16.0, FW_NORMAL);
        let mark = if open { "▾" } else { "▸" };
        let (mw, mh) = self.c.measure_text(mark, f);
        self.c.draw_text(mark, self.x + self.w - self.t.s(16.0) - mw, r.0 + (head - mh) / 2, f, self.t.dim);
        let hit = RECT { left: self.x, top: r.0, right: self.x + self.w, bottom: r.0 + head };
        if self.hovered(&hit) {
            self.c.fill_rect(self.x + 1, r.0 + 1, self.w - 2, head - 2, self.t.text.alpha(0.04));
        }
        self.hit(hit, Effect::Fold(key.to_string()));
        open
    }

    /// Toggle switch at the right end of a row.
    fn toggle(&mut self, row: (i32, i32), on: bool, e: Effect) {
        let (tw, thh) = (self.t.s(40.0), self.t.s(20.0));
        let x = self.x + self.w - self.t.s(16.0) - tw;
        let y = row.0 + (row.1 - thh) / 2;
        let rad = thh as f32 / 2.0;
        let r = RECT { left: x - self.t.s(8.0), top: row.0, right: self.x + self.w, bottom: row.0 + row.1 };
        let hov = self.hovered(&r) && !self.disabled;
        if on {
            let fill = if self.disabled { self.t.dim.alpha(0.5) } else if hov { lighten(self.t.accent) } else { self.t.accent };
            self.c.fill_round_rect(x, y, tw, thh, rad, fill);
            self.c.fill_circle((x + tw) as f32 - rad, y as f32 + rad, rad - self.t.s(4.0) as f32, Color::rgb(255, 255, 255));
        } else {
            self.c.stroke_round_rect_r(x, y, tw, thh, rad, self.t.dim);
            if hov {
                self.c.fill_round_rect(x, y, tw, thh, rad, self.pal.control);
            }
            self.c.fill_circle(x as f32 + rad, y as f32 + rad, rad - self.t.s(5.0) as f32, self.t.dim);
        }
        let label = t(if on { "settings.on" } else { "settings.off" });
        let f = self.f(12.5, FW_NORMAL);
        let (lw, lh) = self.c.measure_text(&label, f);
        self.c.draw_text(&label, x - self.t.s(10.0) - lw, y + (thh - lh) / 2, f, self.t.text);
        self.hit(r, e);
    }

    /// Segmented choice at the right end of a row; `effects[i]` runs when option i is clicked.
    fn segmented(&mut self, row: (i32, i32), options: &[String], selected: Option<usize>, effects: Vec<Effect>) {
        let f = self.f(12.5, FW_NORMAL);
        let pad = self.t.s(12.0);
        let hh = self.t.s(30.0);
        let widths: Vec<i32> = options.iter().map(|o| self.c.measure_text(o, f).0 + pad * 2).collect();
        let total: i32 = widths.iter().sum();
        let mut x = self.x + self.w - self.t.s(16.0) - total;
        let y = row.0 + (row.1 - hh) / 2;
        let rad = self.t.s(5.0) as f32;
        self.c.fill_round_rect(x, y, total, hh, rad, self.pal.control);
        for (i, (o, e)) in options.iter().zip(effects).enumerate() {
            let r = RECT { left: x, top: y, right: x + widths[i], bottom: y + hh };
            let on = selected == Some(i);
            if on {
                self.c.fill_round_rect(x + 2, y + 2, widths[i] - 4, hh - 4, rad - 1.0, self.t.accent);
            } else if self.hovered(&r) {
                self.c.fill_round_rect(x + 2, y + 2, widths[i] - 4, hh - 4, rad - 1.0, self.pal.control);
            }
            let (tw, th) = self.c.measure_text(o, f);
            self.c.draw_text(o, x + (widths[i] - tw) / 2, y + (hh - th) / 2, f, if on { Color::rgb(255, 255, 255) } else { self.t.text });
            self.hit(r, e);
            x += widths[i];
        }
    }

    /// A push button; `right` = at the right end of a row, else at the cursor (`self.y`) left.
    fn button(&mut self, row: Option<(i32, i32)>, label: &str, e: Effect) -> RECT {
        let f = self.f(12.5, FW_NORMAL);
        let (tw, th) = self.c.measure_text(label, f);
        let (bw, bh) = (tw + self.t.s(28.0), self.t.s(30.0));
        let (x, y) = match row {
            Some(r) => (self.x + self.w - self.t.s(16.0) - bw, r.0 + (r.1 - bh) / 2),
            None => (self.x, self.y),
        };
        let r = RECT { left: x, top: y, right: x + bw, bottom: y + bh };
        let rad = self.t.s(5.0) as f32;
        self.c.fill_round_rect(x, y, bw, bh, rad, if self.hovered(&r) { self.t.text.alpha(0.14) } else { self.pal.control });
        self.c.stroke_round_rect_r(x, y, bw, bh, rad, self.pal.border);
        self.c.draw_text(label, x + (bw - tw) / 2, y + (bh - th) / 2, f, self.t.text);
        self.hit(r, e);
        if row.is_none() {
            self.y += bh + self.t.s(8.0);
        }
        r
    }

    /// [−] value [+] at the right end of a row, `right_offset` px further left.
    fn stepper(&mut self, row: (i32, i32), right_offset: i32, value: &str, minus: Effect, plus: Effect) {
        self.stepper_w(row, right_offset, 76.0, ("\u{2212}", "+"), value, minus, plus);
    }

    /// `stepper` with a value field `value_dip` wide and its own button symbols.
    fn stepper_w(&mut self, row: (i32, i32), right_offset: i32, value_dip: f32, symbols: (&str, &str), value: &str, minus: Effect, plus: Effect) {
        let f = self.f(12.5, FW_NORMAL);
        let bw = self.t.s(30.0);
        let vw = self.t.s(value_dip);
        let total = bw * 2 + vw;
        let x = self.x + self.w - self.t.s(16.0) - total - right_offset;
        let y = row.0 + (row.1 - bw) / 2;
        let rad = self.t.s(5.0) as f32;
        self.c.fill_round_rect(x, y, total, bw, rad, self.pal.control);
        for (i, (sym, e)) in [(symbols.0, minus), (symbols.1, plus)].into_iter().enumerate() {
            let bx = if i == 0 { x } else { x + bw + vw };
            let r = RECT { left: bx, top: y, right: bx + bw, bottom: y + bw };
            if self.hovered(&r) {
                self.c.fill_round_rect(bx + 2, y + 2, bw - 4, bw - 4, rad - 1.0, self.t.text.alpha(0.12));
            }
            let (sw, sh) = self.c.measure_text(sym, f);
            self.c.draw_text(sym, bx + (bw - sw) / 2, y + (bw - sh) / 2, f, self.t.text);
            self.hit(r, e);
        }
        // a font name typed into config.toml can be wider than the field: cut, not over the arrows
        let pad = self.t.s(4.0);
        let (tw, th) = self.c.measure_text(value, f);
        let tw = tw.min(vw - 2 * pad);
        self.c.draw_text_clipped(value, x + bw + (vw - tw) / 2, y + (bw - th) / 2, vw - 2 * pad, f, self.t.text);
    }

    /// A slider `w_dip` wide at the right end of a row, `right_offset` px further left: a track
    /// filled in the accent colour up to the thumb; press or drag anywhere on it.
    fn slider(&mut self, row: (i32, i32), right_offset: i32, w_dip: f32, value: u32, s: Slider) {
        let (w, d) = (self.t.s(w_dip), self.t.s(20.0));
        let x = self.x + self.w - self.t.s(16.0) - right_offset - w;
        let y = row.0 + (row.1 - d) / 2;
        let rad = d / 2;
        let (a, b) = (x + rad, x + w - rad);
        let frac = (value.clamp(s.min, s.max) - s.min) as f32 / (s.max - s.min).max(1) as f32;
        let tx = a + ((b - a) as f32 * frac).round() as i32;
        let th = self.t.s(4.0);
        let ty = y + (d - th) / 2;
        self.c.fill_round_rect(a - th / 2, ty, b - a + th, th, th as f32 / 2.0, self.t.dim.alpha(0.45));
        self.c.fill_round_rect(a - th / 2, ty, tx - a + th, th, th as f32 / 2.0, self.t.accent);
        // the thumb: a ring in the card colour with an accent dot that grows under the pointer
        let r = RECT { left: x, top: y, right: x + w, bottom: y + d };
        let (cx, cy) = (tx as f32, (y + rad) as f32);
        self.c.fill_circle(cx, cy, rad as f32, self.t.dim.alpha(0.5));
        self.c.fill_circle(cx, cy, rad as f32 - 1.0, self.pal.card);
        let dot = if self.hovered(&r) { 0.6 } else { 0.48 };
        self.c.fill_circle(cx, cy, rad as f32 * dot, self.t.accent);
        self.hit(r, Effect::Slide(s));
    }

    /// A text field at the right end of a row: `value` (or `placeholder` dimmed while empty) and
    /// a clear button while it holds text; a click puts the keyboard there.
    fn text_field(&mut self, row: (i32, i32), field: Field, value: &str, placeholder: &str) {
        let (fw, fh) = (self.t.s(236.0), self.t.s(32.0));
        let x = self.x + self.w - self.t.s(16.0) - fw;
        let y = row.0 + (row.1 - fh) / 2;
        self.text_box(RECT { left: x, top: y, right: x + fw, bottom: y + fh }, field, value, placeholder, true);
    }

    /// A text field in `r`; `clearable` = a clear button while it holds text.
    fn text_box(&mut self, r: RECT, field: Field, value: &str, placeholder: &str, clearable: bool) {
        let f = self.f(12.5, FW_NORMAL);
        let (x, y, fw, fh) = (r.left, r.top, r.right - r.left, r.bottom - r.top);
        let rad = self.t.s(5.0) as f32;
        let edit = self.edit.filter(|e| e.field == field);
        // Windows 11 look: a light fill with a faint line at the bottom; in focus the card colour
        // and a thicker accent line
        let fill = if edit.is_some() {
            self.pal.card
        } else if self.hovered(&r) {
            self.t.text.alpha(0.10)
        } else {
            self.pal.control
        };
        self.c.fill_round_rect(x, y, fw, fh, rad, fill);
        self.c.stroke_round_rect_r(x, y, fw, fh, rad, self.pal.border);
        let line = if edit.is_some() { self.t.s(2.0) } else { self.t.s(1.0) };
        self.c.fill_rect(x + self.t.s(3.0), y + fh - line, fw - self.t.s(6.0), line, if edit.is_some() { self.t.accent } else { self.t.dim.alpha(0.6) });
        let pad = self.t.s(10.0);
        let clear_w = if clearable && edit.is_none() && !value.is_empty() { self.t.s(28.0) } else { 0 };
        let (left, right) = (x + pad, x + fw - pad - clear_w);
        let th = self.c.measure_text("Xg", f).1;
        let ty = y + (fh - th) / 2;
        if field == Field::Hex {
            self.hit_keep(RECT { right: r.right - clear_w, ..r }, Effect::Focus(field));
        } else {
            self.hit(RECT { right: r.right - clear_w, ..r }, Effect::Focus(field));
        }
        match edit {
            Some(e) => {
                let text = e.string();
                let upto = |c: &mut Canvas, i: usize| if i == 0 { 0 } else { c.measure_text(&e.text[..i].iter().collect::<String>(), f).0 };
                let caret_px = upto(self.c, e.caret);
                // the caret stays in view: long text scrolls left under the field
                let room = right - left - self.t.s(2.0);
                let ox = left - (caret_px - room).max(0);
                let (a, b) = e.selection();
                if a != b {
                    let (sx0, sx1) = ((ox + upto(self.c, a)).max(left), (ox + upto(self.c, b)).min(right));
                    if sx1 > sx0 {
                        self.c.fill_rect(sx0, ty, sx1 - sx0, th, self.t.accent.alpha(0.45));
                    }
                }
                self.c.draw_text_between(&text, ox, ty, f, self.t.text, left, right);
                if e.blink_on {
                    self.c.fill_rect(ox + caret_px, ty + self.t.s(2.0), self.t.s(1.0), th - self.t.s(4.0), self.t.text);
                }
                self.edit_origin = Some((ox, f));
            }
            None if value.is_empty() => {
                self.c.draw_text_clipped(placeholder, left, ty, right - left, f, self.t.dim);
            }
            None if clear_w == 0 => {
                self.c.draw_text_clipped(value, left, ty, right - left, f, self.t.text);
            }
            None => {
                self.c.draw_text_clipped(value, left, ty, right - left, f, self.t.text);
                // clear: back to the reported name
                let cx = x + fw - clear_w - self.t.s(3.0);
                let cr = RECT { left: cx, top: y + self.t.s(4.0), right: cx + clear_w, bottom: y + fh - self.t.s(4.0) };
                if self.hovered(&cr) {
                    self.c.fill_round_rect(cr.left, cr.top, clear_w, cr.bottom - cr.top, rad - 1.0, self.t.text.alpha(0.12));
                }
                let sf = self.f(10.5, FW_NORMAL);
                let (sw, sh) = self.c.measure_text("\u{2715}", sf);
                self.c.draw_text("\u{2715}", cr.left + (clear_w - sw) / 2, cr.top + (cr.bottom - cr.top - sh) / 2, sf, self.t.dim);
                self.hit(cr, field.name_effect(String::new()));
            }
        }
    }

    /// Colour squares at the right end of a row.
    fn swatches(&mut self, row: (i32, i32), current: &str) {
        let s = self.t.s(22.0);
        let gap = self.t.s(6.0);
        // room for the palette, then the own colour with its label
        let mut x = self.x + self.w - self.t.s(16.0) - self.swatches_w();
        let y = row.0 + (row.1 - s) / 2;
        for (name, _title, c) in crate::widgets::PALETTE {
            let col = crate::widgets::named_color(name).unwrap_or(*c);
            let r = RECT { left: x, top: y, right: x + s, bottom: y + s };
            self.c.fill_round_rect(x, y, s, s, self.t.s(5.0) as f32, col);
            self.c.stroke_round_rect_r(x, y, s, s, self.t.s(5.0) as f32, self.t.dim.alpha(0.5));
            if *name == current || self.hovered(&r) {
                let o = self.t.s(3.0);
                self.c.stroke_round_rect_r(x - o, y - o, s + o * 2, s + o * 2, self.t.s(7.0) as f32, self.t.text);
            }
            let n = name.to_string();
            self.hit(r, Effect::Cfg(Box::new(move |c: &mut Config| c.accent = n.clone())));
            x += s + gap;
        }
        // an own colour: the colour itself once picked, else a rainbow
        let own = crate::widgets::PALETTE.iter().all(|(n, _, _)| *n != current);
        let x = x + self.t.s(4.0);
        let r = RECT { left: x, top: y, right: x + s + self.t.s(6.0) + self.c.measure_text(&t("settings.color_own"), self.f(12.0, FW_NORMAL)).0, bottom: y + s };
        self.own_swatch(x, y, s, if own { crate::widgets::named_color(current) } else { None }, own || self.hovered(&r) || self.picking(ColorTarget::Accent));
        let f = self.f(12.0, FW_NORMAL);
        let (_, lh) = self.c.measure_text("X", f);
        self.c.draw_text(&t("settings.color_own"), x + s + self.t.s(6.0), y + (s - lh) / 2, f, self.t.text);
        self.hit_keep(r, Effect::OpenPicker(ColorTarget::Accent, None));
    }

    /// Room the accent swatches take, with the own colour and its label.
    fn swatches_w(&mut self) -> i32 {
        let n = crate::widgets::PALETTE.len() as i32;
        let label = self.c.measure_text(&t("settings.color_own"), self.f(12.0, FW_NORMAL)).0;
        (n + 1) * self.t.s(22.0) + n * self.t.s(6.0) + self.t.s(10.0) + label
    }

    /// The swatch of an own colour: `color`, or a rainbow while there is none; ringed when
    /// `ring`.
    fn own_swatch(&mut self, x: i32, y: i32, s: i32, color: Option<Color>, ring: bool) {
        let rad = self.t.s(5.0) as f32;
        match color {
            Some(c) => self.c.fill_round_rect(x, y, s, s, rad, c),
            None => self.c.fill_with(x, y, s, s, rainbow),
        }
        if color.is_some() {
            self.c.stroke_round_rect_r(x, y, s, s, rad, self.t.dim.alpha(0.5));
        }
        if ring {
            let o = self.t.s(3.0);
            self.c.stroke_round_rect_r(x - o, y - o, s + o * 2, s + o * 2, self.t.s(7.0) as f32, self.t.text);
        }
    }

    /// Choice of "automatic" modes and an own colour at the right of a row: segments like
    /// `segmented`, the last one ("Own") with a dot of the colour (a rainbow while none).
    fn color_choice(&mut self, row: (i32, i32), options: &[String], selected: Option<usize>, own: Option<Color>, target: ColorTarget, start: Color, effects: Vec<Effect>) {
        let f = self.f(12.5, FW_NORMAL);
        let pad = self.t.s(12.0);
        let hh = self.t.s(30.0);
        let dot = self.t.s(12.0);
        let own_label = t("settings.color_own");
        let mut labels: Vec<String> = options.to_vec();
        labels.push(own_label);
        let n = labels.len();
        let widths: Vec<i32> = labels.iter().enumerate().map(|(i, o)| self.c.measure_text(o, f).0 + pad * 2 + if i == n - 1 { dot + self.t.s(6.0) } else { 0 }).collect();
        let total: i32 = widths.iter().sum();
        let mut x = self.x + self.w - self.t.s(16.0) - total;
        let y = row.0 + (row.1 - hh) / 2;
        let rad = self.t.s(5.0) as f32;
        self.c.fill_round_rect(x, y, total, hh, rad, self.pal.control);
        let own_on = selected.is_none();
        let mut effects = effects.into_iter();
        for (i, o) in labels.iter().enumerate() {
            let r = RECT { left: x, top: y, right: x + widths[i], bottom: y + hh };
            let last = i == n - 1;
            let on = if last { own_on } else { selected == Some(i) };
            if on {
                self.c.fill_round_rect(x + 2, y + 2, widths[i] - 4, hh - 4, rad - 1.0, self.t.accent);
            } else if self.hovered(&r) {
                self.c.fill_round_rect(x + 2, y + 2, widths[i] - 4, hh - 4, rad - 1.0, self.pal.control);
            }
            let (tw, th) = self.c.measure_text(o, f);
            let mut tx = x + (widths[i] - tw) / 2;
            if last {
                tx += (dot + self.t.s(6.0)) / 2;
                let dx = tx - self.t.s(6.0) - dot;
                let dy = y + (hh - dot) / 2;
                match own {
                    Some(c) => {
                        // a faint ring keeps a dark colour visible on the dark control
                        let (cx, cy, r) = ((dx as f32 + dot as f32 / 2.0), (dy as f32 + dot as f32 / 2.0), dot as f32 / 2.0);
                        self.c.fill_circle(cx, cy, r + self.t.scale, self.t.text.alpha(0.5));
                        self.c.fill_circle(cx, cy, r, c);
                    }
                    None => self.c.fill_with(dx, dy, dot, dot, rainbow),
                }
                // "Own": open the picker (setting a first colour when there is none yet)
                self.hit_keep(r, Effect::OpenPicker(target, if own.is_some() { None } else { Some(start) }));
            } else if let Some(e) = effects.next() {
                self.hit(r, e);
            }
            self.c.draw_text(o, tx, y + (hh - th) / 2, f, if on { Color::rgb(255, 255, 255) } else { self.t.text });
            x += widths[i];
        }
    }
}

fn lighten(c: Color) -> Color {
    Color::rgba(c.r + (255 - c.r) / 5, c.g + (255 - c.g) / 5, c.b + (255 - c.b) / 5, c.a)
}

fn cfg_fx(f: impl Fn(&mut Config) + 'static) -> Effect {
    Effect::Cfg(Box::new(f))
}

/// Start, language, the backup of the settings and their files.
fn page_general(ui: &mut Ui, cfg: &Config, autostart: bool) {
    ui.heading(&t("settings.page_general"));
    ui.group(&t("settings.start"));
    let desc = if cfg.run_as_admin { t("settings.autostart_desc_admin") } else { t("settings.autostart_desc") };
    let r = ui.row(&t("menu.start_with_windows"), &desc);
    ui.toggle(r, autostart, Effect::Autostart(!autostart));

    let mut desc = t("settings.run_as_admin_desc");
    if cfg.run_as_admin && !crate::admin::is_elevated() {
        desc.push(' ');
        desc.push_str(&t("settings.run_as_admin_not_now"));
    }
    if cfg.run_as_admin && crate::admin::unsafe_location().is_some() {
        desc.push(' ');
        desc.push_str(&t("settings.run_as_admin_unsafe"));
    }
    let r = ui.row(&t("settings.run_as_admin"), &desc);
    let on = cfg.run_as_admin;
    ui.toggle(r, on, Effect::RunAsAdmin(!on));

    ui.group(&t("menu.language"));
    let r = ui.row(&t("settings.language_row"), &t("settings.language_desc"));
    let current = if cfg.language == "auto" { t("menu.lang_system") } else { crate::i18n::LOCALES.iter().find(|l| l.0 == cfg.language).map(|l| l.1.to_string()).unwrap_or_default() };
    ui.button(Some(r), &format!("{current}  \u{25BE}"), Effect::LanguageMenu);

    ui.group(&t("settings.backup_group"));
    let r = ui.row(&t("settings.backup"), &t("settings.backup_desc"));
    ui.button(Some(r), &t("settings.backup_button"), Effect::ConfigExport);
    let r = ui.row(&t("settings.restore"), &t("settings.restore_desc"));
    ui.button(Some(r), &t("settings.restore_button"), Effect::ConfigImport);
    let r = ui.row(&t("settings.reset"), &t("settings.reset_desc"));
    ui.button(Some(r), &t("settings.reset_button"), Effect::ConfigReset);

    ui.group(&t("settings.files"));
    let r = ui.row(&t("settings.config_edit"), &t("settings.config_file_desc"));
    ui.button(Some(r), &t("settings.open"), Effect::OpenText(Config::path().display().to_string()));
    let dir = crate::util::config_dir();
    let r = ui.row(&t("settings.config_folder"), &dir.display().to_string());
    ui.button(Some(r), &t("settings.open"), Effect::Open(dir.display().to_string()));
    let r = ui.row(&t("settings.log"), &t("settings.log_desc"));
    ui.button(Some(r), &t("settings.open"), Effect::OpenText(crate::util::log_path().display().to_string()));
}

/// Where the strip sits, how its widgets look and the room around them.
fn page_taskbar(ui: &mut Ui, cfg: &Config) {
    ui.heading(&t("settings.page_taskbar"));
    ui.group(&t("settings.placement"));
    let r = ui.row(&t("menu.position"), &t("settings.position_desc"));
    let sel = Some(if cfg.position == "left" { 0 } else { 1 });
    ui.segmented(r, &[t("settings.left"), t("settings.right")], sel, vec![cfg_fx(|c| c.position = "left".into()), cfg_fx(|c| c.position = "right".into())]);

    let r = ui.row(&t("settings.mode"), &t("settings.mode_desc"));
    let sel = Some(if cfg.mode == "floating" { 1 } else { 0 });
    ui.segmented(r, &[t("settings.mode_auto"), t("settings.mode_floating")], sel, vec![cfg_fx(|c| c.mode = "auto".into()), cfg_fx(|c| c.mode = "floating".into())]);

    // the strip on every monitor needs Windows' own "show my taskbar on all displays"
    let all_on = crate::taskbar::all_displays_enabled();
    let desc = if all_on { t("settings.all_taskbars_desc") } else { format!("{} {}", t("settings.all_taskbars_desc"), t("settings.all_taskbars_windows_off")) };
    let r = ui.row(&t("settings.all_taskbars"), &desc);
    let on = cfg.all_taskbars;
    ui.toggle(r, on, cfg_fx(move |c| c.all_taskbars = !on));

    ui.group(&t("settings.strip"));
    let r = ui.row(&t("menu.chart_width"), "");
    let sel = crate::CHART_WIDTHS.iter().position(|c| c.0 == cfg.chart_width);
    ui.segmented(r, &crate::CHART_WIDTHS.iter().map(|c| t(c.1)).collect::<Vec<_>>(), sel, crate::CHART_WIDTHS.iter().map(|c| {
        let v = c.0;
        cfg_fx(move |cf| cf.chart_width = v)
    }).collect());

    let r = ui.row(&t("menu.bar_width"), "");
    let sel = crate::widgets::BAR_WIDTHS.iter().position(|b| b.0 == cfg.bar_width);
    ui.segmented(r, &crate::widgets::BAR_WIDTHS.iter().map(|b| t(b.2)).collect::<Vec<_>>(), sel, crate::widgets::BAR_WIDTHS.iter().map(|b| {
        let v = b.0.to_string();
        cfg_fx(move |c| c.bar_width = v.clone())
    }).collect());

    let r = ui.row(&t("menu.labels"), &t("settings.labels_desc"));
    let on = cfg.labels;
    ui.toggle(r, on, cfg_fx(move |c| c.labels = !on));

    // spacing of the taskbar strip: between the widgets and at both ends
    ui.group(&t("settings.spacing"));
    gap_row(ui, &t("settings.gap_between"), &t("settings.gap_between_desc"), cfg.widget_gap, crate::config::GAP_MAX, |c| &mut c.widget_gap);
    gap_row(ui, &t("settings.edge_left"), &t("settings.edge_left_desc"), cfg.edge_left, crate::config::EDGE_MAX, |c| &mut c.edge_left);
    gap_row(ui, &t("settings.edge_right"), &t("settings.edge_right_desc"), cfg.edge_right, crate::config::EDGE_MAX, |c| &mut c.edge_right);
}

/// Updates of Gimbo Stats, what changed, every connection it makes, and the licences.
fn page_updates(ui: &mut Ui, cfg: &Config) {
    ui.heading(&t("settings.page_updates"));
    ui.group(&t("settings.updates"));
    app_update(ui);
    let r = ui.row(&t("settings.update_check"), &t("settings.update_check_desc"));
    let on = cfg.update_check;
    ui.toggle(r, on, cfg_fx(move |c| c.update_check = !on));
    // installing needs the daily check: dimmed while that is off
    ui.sub = true;
    ui.disabled = !cfg.update_check;
    let r = ui.row(&t("settings.update_auto"), &t("settings.update_auto_desc"));
    let on = cfg.update_auto;
    ui.toggle(r, on, cfg_fx(move |c| c.update_auto = !on));
    ui.sub = false;
    ui.disabled = false;
    changelog(ui);

    ui.group_with(&t("settings.privacy"), &t("settings.privacy_desc"));
    for (title, desc) in [("settings.net_updates", "settings.net_updates_desc"), ("settings.net_lhm", "settings.net_lhm_desc"), ("settings.net_ip", "settings.net_ip_desc"), ("settings.net_ping", "settings.net_ping_desc")] {
        ui.row_ex(&t(title), &t(desc), 0, 0);
    }

    ui.group_with(&t("settings.about"), &tf("settings.about_text", &[("v", crate::util::VERSION)]));
    let dir = std::env::current_exe().ok().and_then(|p| p.parent().map(|d| d.to_path_buf()));
    if let Some(license) = dir.as_ref().map(|d| d.join("LICENSE.txt")).filter(|p| p.is_file()) {
        let r = ui.row(&t("settings.license"), "");
        ui.button(Some(r), &t("settings.open"), Effect::OpenText(license.display().to_string()));
    }
    if let Some(notices) = dir.as_ref().map(|d| d.join("THIRD-PARTY-NOTICES.txt")).filter(|p| p.is_file()) {
        let r = ui.row(&t("settings.licenses"), "");
        ui.button(Some(r), &t("settings.open"), Effect::OpenText(notices.display().to_string()));
    }
    let r = ui.row(&t("settings.project_page"), crate::update::PROJECT_PAGE);
    ui.button(Some(r), &t("settings.open"), Effect::Open(crate::update::PROJECT_PAGE.to_string()));
}

/// "12 fixes"; `more` = after main points ("and 12 fixes").
fn fixes_text(n: usize, more: bool) -> String {
    let key = match (more, n) {
        (false, 1) => "settings.changelog_fix",
        (false, _) => "settings.changelog_fixes",
        (true, 1) => "settings.update_more_fix",
        (true, _) => "settings.update_more_fixes",
    };
    tf(key, &[("n", &n.to_string())])
}

/// The built-in changelog: this version, then the earlier ones folded under one head (five,
/// the rest on request), each with its main points and fixes.
fn changelog(ui: &mut Ui) {
    const SHOWN_EARLIER: usize = 5;
    // shortcut: parsed on every paint (about 0.1 MB, well under a millisecond); cache it if the page grows slow
    let entries = crate::changelog::load(crate::i18n::current() == "de");
    let lines = |e: &crate::changelog::Entry| {
        let mut l: Vec<(Look, String)> = e.points.iter().map(|p| (Look::Point, p.clone())).collect();
        if !e.fixes.is_empty() {
            l.push((Look::Head, fixes_text(e.fixes.len(), false)));
            l.extend(e.fixes.iter().map(|f| (Look::Fix, f.clone())));
        }
        l
    };
    ui.group(&t("settings.changelog"));
    for (i, e) in entries.iter().enumerate() {
        if i == 0 {
            ui.fold_row(&format!("cl:{}", e.version), &tf("settings.changelog_current", &[("v", &e.version)]), "", &lines(e));
            continue;
        }
        if i == 1 {
            let n = entries.len() - 1;
            if !ui.fold_row("cl:earlier", &t("settings.changelog_earlier"), &tf("settings.changelog_earlier_desc", &[("n", &n.to_string())]), &[]) {
                break;
            }
            ui.sub = true;
        }
        if i == 1 + SHOWN_EARLIER {
            let rest = entries.len() - i;
            let key = if rest == 1 { "settings.changelog_show_older_one" } else { "settings.changelog_show_older" };
            if !ui.fold_row("cl:older", &tf(key, &[("n", &rest.to_string())]), "", &[]) {
                break;
            }
        }
        ui.fold_row(&format!("cl:{}", e.version), &e.version, e.points.first().map_or("", |p| p.as_str()), &lines(e));
    }
    ui.sub = false;
}

/// The installed version and its update (a click, or the daily check when it is on).
fn app_update(ui: &mut Ui) {
    use crate::update::{State, Step};
    let state = crate::update::state();
    let desc = match &state {
        State::Idle => t("settings.update_desc"),
        State::Checking => t("settings.update_checking"),
        State::Current => t("settings.update_current"),
        State::Available(r) => tf("settings.update_available", &[("v", &r.version)]),
        State::Busy(Step::Stopping) => t("settings.lhm_stopping"),
        State::Busy(Step::Download) => t("settings.lhm_downloading"),
        State::Busy(Step::Verify) => t("settings.update_verifying"),
        State::Busy(Step::Install) => t("settings.lhm_installing"),
        State::Busy(Step::Restart) => t("settings.update_restarting"),
        State::Failed(code) => t(match code.as_str() {
            "net" => "settings.update_err_net",
            "hash" => "settings.update_err_hash",
            "sign" => "settings.update_err_sign",
            "access" => "settings.update_err_access",
            "dotnet" => "settings.err_dotnet",
            "helper" => "settings.helper_missing",
            "restart" => "settings.update_err_restart",
            "pending" => "settings.update_err_pending",
            _ => "settings.lhm_err_other",
        }),
    };
    let r = ui.row(&tf("settings.update_version", &[("v", crate::util::VERSION)]), &desc);
    match &state {
        State::Available(rel) => {
            ui.button(Some(r), &tf("settings.lhm_install", &[("v", &rel.version)]), Effect::UpdateInstall);
            let (points, fixes) = crate::changelog::highlights(&rel.notes, crate::i18n::current() == "de");
            let mut lines: Vec<(Look, String)> = points.into_iter().map(|p| (Look::Point, p)).collect();
            if fixes > 0 {
                lines.push((Look::Head, fixes_text(fixes, !lines.is_empty())));
            }
            if !rel.page.is_empty() || !lines.is_empty() {
                // a row of its own in the group, like every other button
                let open = t("settings.open");
                let cw = ui.c.measure_text(&open, ui.f(12.5, FW_NORMAL)).0 + ui.t.s(44.0);
                let (r, head) = ui.row_lines(&tf("settings.update_highlights", &[("v", &rel.version)]), "", cw, &lines);
                if !rel.page.is_empty() {
                    ui.button(Some((r.0, head)), &open, Effect::Open(rel.page.clone()));
                }
            }
        }
        State::Checking | State::Busy(_) => {}
        _ => {
            ui.button(Some(r), &t("settings.lhm_check"), Effect::UpdateCheck);
        }
    }
}

/// A text size row: title, description, [−] 115 % [+] walking the steps up to `max`.
fn size_row(ui: &mut Ui, title: &str, desc: &str, value: f32, max: f32, set: fn(&mut Config) -> &mut f32) {
    let r = ui.row(title, desc);
    ui.stepper(
        r,
        0,
        &crate::font_size_label(value),
        cfg_fx(move |c| {
            let v = set(c);
            *v = crate::font_step_max(*v, -1, max);
        }),
        cfg_fx(move |c| {
            let v = set(c);
            *v = crate::font_step_max(*v, 1, max);
        }),
    );
}

/// A number row: slider and [−] label [+] for a value between `min` and `max`.
#[allow(clippy::too_many_arguments)]
fn slider_row(ui: &mut Ui, title: &str, desc: &str, label: &str, value: u32, min: u32, max: u32, field: fn(&mut Config) -> &mut u32) {
    let step_w = ui.t.s(30.0) * 2 + ui.t.s(64.0);
    let r = ui.row_ex(title, desc, step_w + ui.t.s(12.0 + 170.0), 0);
    ui.stepper_w(
        r,
        0,
        64.0,
        ("\u{2212}", "+"),
        label,
        cfg_fx(move |c| {
            let v = field(c);
            *v = v.saturating_sub(1).max(min);
        }),
        cfg_fx(move |c| {
            let v = field(c);
            *v = (*v + 1).min(max);
        }),
    );
    ui.slider(r, step_w + ui.t.s(12.0), 170.0, value, Slider { min, max, value: field });
}

/// A spacing row of the taskbar strip, in DIP.
fn gap_row(ui: &mut Ui, title: &str, desc: &str, value: u32, max: u32, field: fn(&mut Config) -> &mut u32) {
    slider_row(ui, title, desc, &format!("{value} px"), value, 0, max, field);
}

/// Theme, animations, the font and the text sizes.
fn page_appearance(ui: &mut Ui, cfg: &Config) {
    ui.heading(&t("settings.page_appearance"));
    ui.group(&t("settings.design"));
    let r = ui.row(&t("menu.theme"), "");
    let opts = [("auto", "menu.theme_auto"), ("dark", "menu.theme_dark"), ("light", "menu.theme_light")];
    let sel = opts.iter().position(|o| o.0 == cfg.theme);
    ui.segmented(r, &opts.iter().map(|o| t(o.1)).collect::<Vec<_>>(), sel, opts.iter().map(|o| {
        let v = o.0.to_string();
        cfg_fx(move |c| c.theme = v.clone())
    }).collect());

    // Windows' own switch wins: say so instead of showing a setting that does nothing
    let desc = if crate::anim::system_enabled() { t("settings.animations_desc") } else { format!("{} {}", t("settings.animations_desc"), t("settings.animations_windows_off")) };
    let r = ui.row(&t("settings.animations"), &desc);
    let on = cfg.animations;
    ui.toggle(r, on, cfg_fx(move |c| c.animations = !on));

    ui.group(&t("settings.font"));
    // installed families of the list, plus a family set in config.toml
    let mut families: Vec<String> = crate::FONT_FAMILIES.iter().filter(|f| f.is_empty() || crate::canvas::font_installed(f)).map(|f| f.to_string()).collect();
    if !families.contains(&cfg.font_family) {
        families.push(cfg.font_family.clone());
    }
    let cur = families.iter().position(|f| *f == cfg.font_family).unwrap_or(0);
    let pick = |i: usize| {
        let v = families[i % families.len()].clone();
        cfg_fx(move |c| c.font_family = v.clone())
    };
    let shown = if cfg.font_family.is_empty() { t("settings.font_default") } else { cfg.font_family.clone() };
    let r = ui.row(&t("settings.font_family"), "");
    ui.stepper_w(r, 0, 150.0, ("\u{2039}", "\u{203A}"), &shown, pick(cur + families.len() - 1), pick(cur + 1));
    // every area on its own, titles and small print on top of that
    ui.group(&t("settings.font_sizes"));
    size_row(ui, &t("settings.size_taskbar"), &t("settings.font_size_desc"), cfg.font_scale, 2.0, |c| &mut c.font_scale);
    size_row(ui, &t("settings.size_popup"), &t("settings.size_popup_desc"), cfg.popup_font_scale, 2.0, |c| &mut c.popup_font_scale);
    size_row(ui, &t("settings.size_traffic"), &t("settings.size_traffic_desc"), cfg.traffic_font_scale, 2.0, |c| &mut c.traffic_font_scale);
    size_row(ui, &t("settings.size_toast"), &t("settings.size_toast_desc"), cfg.toast_font_scale, 2.0, |c| &mut c.toast_font_scale);
    size_row(ui, &t("settings.size_titles"), &t("settings.size_titles_desc"), cfg.title_font_scale, 1.5, |c| &mut c.title_font_scale);
    size_row(ui, &t("settings.size_small"), &t("settings.size_small_desc"), cfg.small_font_scale, 1.5, |c| &mut c.small_font_scale);

}

/// The windows that open from the strip: what all of them share, then one group per window.
fn page_popups(ui: &mut Ui, cfg: &Config, m: &MetricsData) {
    ui.heading(&t("settings.page_popups"));
    ui.group(&t("settings.window"));
    let r = ui.row(&t("menu.popup_opacity"), "");
    let sel = crate::POPUP_OPACITY.iter().position(|o| o.0 == cfg.popup_opacity);
    ui.segmented(r, &crate::POPUP_OPACITY.iter().map(|o| t(o.1)).collect::<Vec<_>>(), sel, crate::POPUP_OPACITY.iter().map(|o| {
        let v = o.0.to_string();
        cfg_fx(move |c| c.popup_opacity = v.clone())
    }).collect());
    top_rows_row(ui, cfg.top_processes);
    // parts of the detail windows hidden with "Customise"; no count: the list keeps the standard
    // keys and those of parts no longer there (a drive taken out), which no window shows
    let n = cfg.hidden_items.len();
    let desc = if n == 0 { t("settings.popup_parts_none") } else { t("settings.popup_parts_some") };
    let r = ui.row(&t("settings.popup_parts_title"), &desc);
    if n > 0 {
        ui.button(Some(r), &t("settings.show_all"), cfg_fx(|c| c.hidden_items.clear()));
    }

    // own short names in the titles; empty = what Windows reports (shown as the placeholder)
    ui.group_with(&t("settings.cpu_gpu"), &t("settings.names_desc"));
    let r = ui.row(&t("settings.name_cpu"), "");
    let cpu = if m.cpu_name.is_empty() { t("popup.cpu") } else { m.cpu_name.clone() };
    ui.text_field(r, Field::CpuName, &cfg.cpu_name, &cpu);
    let r = ui.row(&t("settings.name_gpu"), "");
    let gpu = if m.gpu_name.is_empty() { t("popup.gpu") } else { m.gpu_name.clone() };
    ui.text_field(r, Field::GpuName, &cfg.gpu_name, &gpu);

    // only where the cores fall into groups (P/E cores, several sockets): else they do nothing
    if m.cpu_breaks().contains(&true) {
        let hybrid = m.cpu_hybrid();
        let r = ui.row(&t(if hybrid { "menu.show_pe_splitter" } else { "menu.show_splitter" }), "");
        let on = cfg.split_pe_cores;
        ui.toggle(r, on, cfg_fx(move |c| c.split_pe_cores = !on));
        if hybrid {
            let r = ui.row(&t("menu.group_pe_cores"), "");
            let on = cfg.group_pe_cores;
            ui.toggle(r, on, cfg_fx(move |c| c.group_pe_cores = !on));
        }
    }

    // both connect to the internet, and only while the network window is open
    ui.group(&t("module.network"));
    let r = ui.row(&t("settings.ping"), &t("settings.ping_desc"));
    let hosts = ["", "1.1.1.1", "8.8.8.8"];
    let sel = hosts.iter().position(|h| *h == cfg.ping_host);
    ui.segmented(r, &[t("settings.off"), "1.1.1.1".into(), "8.8.8.8".into()], sel, hosts.iter().map(|h| {
        let v = h.to_string();
        cfg_fx(move |c| c.ping_host = v.clone())
    }).collect());
    let r = ui.row(&t("settings.external_ip"), &t("settings.external_ip_desc"));
    let on = cfg.external_ip;
    ui.toggle(r, on, cfg_fx(move |c| c.external_ip = !on));

    // the disk window: how many drives it lists before folding, and which ones
    ui.group(&t("module.disk"));
    disk_rows_row(ui, cfg.disk_rows);
    ui.sub = true;
    for d in &m.disks {
        let r = ui.row(&d.model, &crate::drivewin::disk_kind(d));
        let on = !cfg.disks_hidden.contains(&d.key);
        let key = d.key.clone();
        ui.toggle(
            r,
            on,
            cfg_fx(move |c| {
                if on {
                    c.disks_hidden.push(key.clone());
                } else {
                    c.disks_hidden.retain(|k| *k != key);
                }
            }),
        );
    }
    ui.end_group();
    ui.note(&t("settings.disks_shown_note"));
}

/// How many processes the lists of the detail windows show.
fn top_rows_row(ui: &mut Ui, value: u32) {
    slider_row(ui, &t("menu.top_processes"), &t("settings.top_desc"), &value.to_string(), value, 1, crate::config::TOP_MAX, |c| &mut c.top_processes);
}

/// How many drives the disk window lists.
fn disk_rows_row(ui: &mut Ui, value: u32) {
    let label = tf("settings.disk_rows_value", &[("n", &value.to_string())]);
    slider_row(ui, &t("settings.disk_rows"), &t("settings.disk_rows_desc"), &label, value, 1, crate::config::DISK_ROWS_MAX, |c| &mut c.disk_rows);
}

/// Which widgets the strip shows, and their order.
fn page_widgets(ui: &mut Ui, cfg: &Config, m: &MetricsData) {
    ui.heading(&t("settings.page_widgets"));
    ui.note(&t("settings.widgets_desc"));
    ui.group(&t("settings.shown"));
    let n = cfg.widgets.len();
    // drawn in the bar at all: a widget without values (no GPU, no temperatures) takes no room
    let visible = |name: &str| match crate::widgets::CATALOG.iter().find(|(_, n, _)| *n == name).map(|w| w.0) {
        Some(Kind::Battery) => m.battery.is_some(),
        Some(Kind::Sensors) => m.headline_temp().is_some(),
        _ => true,
    };
    let vertical = VERTICAL.load(std::sync::atomic::Ordering::Relaxed);
    for (i, name) in cfg.widgets.iter().enumerate() {
        let Some((kind, _, title)) = crate::widgets::CATALOG.iter().find(|(_, n, _)| n == name) else { continue };
        let r = ui.row(&format!("{}  \u{00B7}  {}", kind.title(), t(title)), "");
        let bw = ui.t.s(34.0);
        let (y, h) = r;
        // remove, down, up from the right; on a taskbar at the side of the screen a chart can
        // also take the free height (stretch)
        let mut x = ui.x + ui.w - ui.t.s(16.0) - bw;
        // (the last one shown stays: without a widget nothing is left to click to get back here)
        let others = cfg.widgets.iter().any(|w| w != name && visible(w));
        let mut buttons = vec![
            ("\u{2715}", others, false, {
                let nm = name.clone();
                cfg_fx(move |c| c.widgets.retain(|w| *w != nm))
            }),
            // by name like the remove button: the list may have changed since it was drawn
            ("\u{2193}", i + 1 < n, false, {
                let nm = name.clone();
                cfg_fx(move |c| match c.widgets.iter().position(|w| *w == nm) {
                    Some(i) if i + 1 < c.widgets.len() => c.widgets.swap(i, i + 1),
                    _ => {}
                })
            }),
            ("\u{2191}", i > 0, false, {
                let nm = name.clone();
                cfg_fx(move |c| match c.widgets.iter().position(|w| *w == nm) {
                    Some(i) if i > 0 => c.widgets.swap(i, i - 1),
                    _ => {}
                })
            }),
        ];
        if vertical && crate::widgets::is_chart(name) {
            let nm = name.clone();
            let on = cfg.stretched.iter().any(|w| *w == nm);
            buttons.push(("\u{21D5}", true, on, cfg_fx(move |c| crate::toggle(&mut c.stretched, nm.clone()))));
        }
        for (sym, enabled, active, e) in buttons {
            let rr = RECT { left: x, top: y + (h - bw) / 2, right: x + bw, bottom: y + (h + bw) / 2 };
            let rad = ui.t.s(5.0) as f32;
            let hov = ui.hovered(&rr) && enabled;
            ui.c.fill_round_rect(rr.left, rr.top, bw, bw, rad, if hov { ui.t.text.alpha(0.14) } else { ui.pal.control });
            if active {
                ui.c.stroke_round_rect_r(rr.left, rr.top, bw, bw, rad, ui.t.accent);
            }
            let f = ui.f(13.0, FW_NORMAL);
            let (sw, sh) = ui.c.measure_text(sym, f);
            ui.c.draw_text(sym, x + (bw - sw) / 2, rr.top + (bw - sh) / 2, f, if enabled { ui.t.text } else { ui.t.dim.alpha(0.4) });
            if enabled {
                ui.hit(rr, e);
            }
            x -= bw + ui.t.s(6.0);
        }
    }
    if vertical {
        ui.end_group();
        ui.note(&t("settings.stretch_note"));
    }
    if crate::widgets::CATALOG.iter().any(|(_, name, _)| !cfg.widgets.iter().any(|w| w == name)) {
        ui.group(&t("settings.available"));
    }
    for (kind, name, title) in crate::widgets::CATALOG {
        if cfg.widgets.iter().any(|w| w == name) {
            continue;
        }
        let available = match kind {
            Kind::Gpu => m.gpu_available,
            Kind::Battery => m.battery_available,
            _ => true,
        };
        let desc = if available { String::new() } else { t("popup.not_available") };
        let r = ui.row(&format!("{}  \u{00B7}  {}", kind.title(), t(title)), &desc);
        if available {
            let nm = name.to_string();
            ui.button(Some(r), &t("settings.add"), cfg_fx(move |c| crate::widgets::toggle_widget(&mut c.widgets, &nm)));
        }
    }
}

/// Every colour: the accent, the widgets and charts by module, the text.
fn page_colors(ui: &mut Ui, cfg: &Config) {
    ui.heading(&t("settings.page_colors"));
    ui.group(&t("menu.accent"));
    let sw = ui.swatches_w();
    let r = ui.color_row(&t("menu.accent_colour"), "", ColorTarget::Accent, sw);
    ui.swatches(r, &cfg.accent);

    ui.group(&t("settings.widget_colors"));
    for k in crate::widgets::MODULES {
        if *k == Kind::Battery {
            continue;
        }
        let key = k.key();
        let current = cfg.colors.get(key).map(String::as_str).unwrap_or("accent");
        let target = ColorTarget::Module(key);
        let r = ui.color_row(&k.title(), "", target, ui.t.s(420.0));
        let modes = [("accent", "menu.accent"), ("utilization", "menu.by_utilisation"), ("mono", "menu.monochrome")];
        let sel = modes.iter().position(|m| m.0 == current);
        // a palette name or hex code: an own colour
        let own = if sel.is_none() { crate::widgets::named_color(current) } else { None };
        let effects = modes.iter().map(|md| {
            let (v, k) = (md.0.to_string(), key.to_string());
            cfg_fx(move |c| {
                if v == "accent" {
                    c.colors.remove(&k);
                } else {
                    c.colors.insert(k.clone(), v.clone());
                }
            })
        }).collect();
        let start = cfg.accent_color();
        ui.color_choice(r, &modes.iter().map(|m| t(m.1)).collect::<Vec<_>>(), sel.or(if own.is_some() { None } else { Some(0) }), own, target, start, effects);
    }

    // received and sent data: two colours, each with its own picker
    let picking = ui.picking(ColorTarget::Rx) || ui.picking(ColorTarget::Tx);
    let target = if ui.picking(ColorTarget::Tx) { ColorTarget::Tx } else { ColorTarget::Rx };
    let r = if picking { ui.color_row(&t("settings.color_rx_tx"), &t("settings.color_rx_tx_desc"), target, ui.t.s(300.0)) } else { ui.row_ex(&t("settings.color_rx_tx"), &t("settings.color_rx_tx_desc"), ui.t.s(300.0), 0) };
    let f = ui.f(12.5, FW_NORMAL);
    let s = ui.t.s(20.0);
    let mut x = ui.x + ui.w - ui.t.s(16.0);
    for (label, target, col) in [(t("traffic.sent"), ColorTarget::Tx, ui.t.up), (t("traffic.received"), ColorTarget::Rx, ui.t.down)] {
        let (tw, th) = ui.c.measure_text(&label, f);
        let bw = s + ui.t.s(8.0) + tw + ui.t.s(20.0);
        x -= bw;
        let hh = ui.t.s(32.0);
        let y = r.0 + (r.1 - hh) / 2;
        let rr = RECT { left: x, top: y, right: x + bw, bottom: y + hh };
        let on = ui.picking(target);
        let rad = ui.t.s(5.0) as f32;
        ui.c.fill_round_rect(x, y, bw, hh, rad, if on || ui.hovered(&rr) { ui.t.text.alpha(0.12) } else { ui.pal.control });
        if on {
            ui.c.stroke_round_rect_r(x, y, bw, hh, rad, ui.t.accent);
        }
        let sx = x + ui.t.s(10.0);
        let sy = y + (hh - s) / 2;
        ui.c.fill_round_rect(sx, sy, s, s, ui.t.s(4.0) as f32, col);
        ui.c.draw_text(&label, sx + s + ui.t.s(8.0), y + (hh - th) / 2, f, ui.t.text);
        ui.hit_keep(rr, Effect::OpenPickerShown(target, col));
        x -= ui.t.s(8.0);
    }

    // own text colours: automatic follows the light or dark taskbar
    ui.group(&t("settings.text_colors"));
    let auto = vec![t("settings.color_auto")];
    for (title, desc, target, value, start) in [
        (t("settings.color_values"), t("settings.color_values_desc"), ColorTarget::Text, &cfg.text_color, ui.t.text),
        // the picker starts at what "Automatic" shows: values in the text colour, averages grey
        (t("settings.color_small"), t("settings.color_small_desc"), ColorTarget::Small, &cfg.small_text_color, ui.t.text),
        (t("settings.color_stats"), t("settings.color_stats_desc"), ColorTarget::Stats, &cfg.stats_text_color, if ui.t.light { Color::rgb(0x6B, 0x6B, 0x6B) } else { Color::rgb(0xA0, 0xA0, 0xA0) }),
    ] {
        let own = Color::from_hex(value);
        let r = ui.color_row(&title, &desc, target, ui.t.s(260.0));
        ui.color_choice(r, &auto, own.is_none().then_some(0), own, target, start, vec![cfg_fx(move |c| target.reset(c))]);
    }
}

/// Group and place of a rule on the page of the notifications.
fn alert_place(metric: Metric) -> (&'static str, u8) {
    const LOAD: &str = "settings.alerts_load";
    const STORAGE: &str = "settings.alerts_storage";
    const BATTERY: &str = "settings.alerts_battery";
    const CAPTURE: &str = "settings.alerts_capture";
    match metric {
        Metric::CpuLoad => (LOAD, 0),
        Metric::CpuTemp => (LOAD, 1),
        Metric::GpuLoad => (LOAD, 2),
        Metric::GpuTemp => (LOAD, 3),
        Metric::MemUsage => (STORAGE, 4),
        Metric::MemGrowth => (STORAGE, 5),
        Metric::DiskTemp => (STORAGE, 6),
        Metric::DiskFree => (STORAGE, 7),
        Metric::BatteryLevel => (BATTERY, 8),
        Metric::BatteryCharged => (BATTERY, 9),
        Metric::MicInUse => (CAPTURE, 10),
        Metric::CameraInUse => (CAPTURE, 11),
    }
}

fn page_alerts(ui: &mut Ui, cfg: &Config, m: &MetricsData) {
    ui.heading(&t("settings.page_alerts"));
    ui.note(&t("settings.alerts_desc"));
    ui.group(&t("settings.delivery"));
    let desc = if crate::install::has_shortcut() { t("settings.windows_notifications_desc") } else { format!("{} {}", t("settings.windows_notifications_desc"), t("settings.windows_notifications_portable")) };
    let r = ui.row(&t("settings.windows_notifications"), &desc);
    let on = cfg.windows_notifications;
    ui.toggle(r, on, cfg_fx(move |c| c.windows_notifications = !on));
    // by subject, whatever the order in the file; `i` stays the index there
    let mut rules: Vec<_> = cfg.alerts.iter().enumerate().collect();
    rules.sort_by_key(|(_, rule)| alert_place(rule.metric).1);
    let mut shown = "";
    for (i, rule) in rules {
        let group = alert_place(rule.metric).0;
        if group != shown {
            ui.group(&t(group));
            shown = group;
        }
        // "not measured" only where the machine cannot give the value: drive temperatures are
        // read only while the rule is on, and "charged" counts only while plugged in
        let measured = match rule.metric {
            Metric::DiskTemp if !rule.enabled => !m.disks.is_empty(),
            Metric::BatteryCharged => m.battery.is_some(),
            // no value while nothing grows: always measurable
            Metric::MemGrowth => true,
            _ => rule.metric.value(m).is_some(),
        };
        let cond = if rule.metric.is_capture() {
            tf("settings.alert_capture", &[("limit", &rule.metric.format(rule.threshold))])
        } else if rule.metric == Metric::MemGrowth {
            tf("settings.alert_growth", &[("limit", &rule.metric.format(rule.threshold))])
        } else if rule.metric == Metric::BatteryCharged {
            tf("settings.alert_charged", &[("limit", &rule.metric.format(rule.threshold))])
        } else if rule.above { tf("settings.alert_above", &[("limit", &rule.metric.format(rule.threshold)), ("seconds", &rule.seconds.to_string())]) } else { tf("settings.alert_below", &[("limit", &rule.metric.format(rule.threshold))]) };
        let desc = if measured { cond } else { format!("{cond} \u{00B7} {}", t("settings.not_measured")) };
        let second = ui.t.s(46.0);
        let full = ui.row_ex(&t(rule.metric.key()), &desc, ui.t.s(150.0), second);
        // first line: the switch; second line: limit and duration
        let top = (full.0, full.1 - second);
        let r = (full.0 + full.1 - second - ui.t.s(8.0), second);
        let on = rule.enabled;
        ui.toggle(top, on, cfg_fx(move |c| if let Some(x) = c.alerts.get_mut(i) { x.enabled = !on }));
        let lf = ui.f(12.0, FW_NORMAL);
        let lw = ui.c.measure_text(&t("settings.limit"), lf);
        let lx = ui.x + ui.w - ui.t.s(16.0) - ui.t.s(136.0) - ui.t.s(10.0) - lw.0;
        ui.c.draw_text(&t("settings.limit"), lx, r.0 + (r.1 - lw.1) / 2, lf, ui.t.dim);
        let step = if rule.metric == Metric::MemGrowth { 0.5 } else { 5.0 };
        // disk space: 1 GB steps up to 10 GB, 5 GB above
        let disk = rule.metric == Metric::DiskFree;
        let (lo, hi) = if rule.metric == Metric::MemGrowth {
            (0.5, 8.0)
        } else if disk {
            (1.0, 200.0)
        } else if rule.metric.is_capture() {
            (5.0, 240.0)
        } else if rule.metric.is_temperature() {
            (30.0, 110.0)
        } else if rule.metric == Metric::BatteryCharged {
            (50.0, 100.0)
        } else {
            (5.0, 100.0)
        };
        ui.stepper(
            r,
            0,
            &rule.metric.format(rule.threshold),
            cfg_fx(move |c| if let Some(x) = c.alerts.get_mut(i) { x.threshold = step_down(x.threshold, if disk && x.threshold <= 10.0 { 1.0 } else { step }, lo) }),
            cfg_fx(move |c| if let Some(x) = c.alerts.get_mut(i) { x.threshold = step_up(x.threshold, if disk && x.threshold < 10.0 { 1.0 } else { step }, hi) }),
        );
        if rule.above && !rule.metric.own_duration() {
            // the duration block sits left of the limit label, however long it is in this
            // language ("Limit", "Grenzwert"); 190 px for a short one
            let off2 = ui.t.s(162.0) + lw.0.max(ui.t.s(28.0));
            let dw = ui.c.measure_text(&t("settings.duration"), lf);
            let dx = ui.x + ui.w - ui.t.s(16.0) - off2 - ui.t.s(136.0) - ui.t.s(10.0) - dw.0;
            ui.c.draw_text(&t("settings.duration"), dx, r.0 + (r.1 - dw.1) / 2, lf, ui.t.dim);
            ui.stepper(
                r,
                off2,
                &format!("{} {}", rule.seconds, t("settings.seconds_short")),
                cfg_fx(move |c| if let Some(x) = c.alerts.get_mut(i) { x.seconds = step_down(x.seconds as f32, 10.0, 10.0) as u32 }),
                cfg_fx(move |c| if let Some(x) = c.alerts.get_mut(i) { x.seconds = step_up(x.seconds as f32, 10.0, 600.0) as u32 }),
            );
        }
    }
}

/// "+" of a stepper: up to `hi`; a value set above it by hand (in the file) stays as it is
/// instead of being pulled down.
fn step_up(v: f32, step: f32, hi: f32) -> f32 {
    if v >= hi { v } else { (v + step).min(hi) }
}

/// "-" of a stepper: down to `lo`; a value set below it by hand stays as it is.
fn step_down(v: f32, step: f32, lo: f32) -> f32 {
    if v <= lo { v } else { (v - step).max(lo) }
}

/// Version of LibreHardwareMonitor and its update (only on a click).
fn lhm_update(ui: &mut Ui) {
    use crate::lhm::{State, Step};
    let Some(version) = crate::lhm::installed() else { return };
    let state = crate::lhm::state();
    let desc = match &state {
        State::Idle => t("settings.lhm_update_desc"),
        State::Checking => t("settings.lhm_checking"),
        State::Current => t("settings.lhm_current"),
        State::Available(v) => tf("settings.lhm_available", &[("v", v)]),
        State::Busy(Step::Stopping) => t("settings.lhm_stopping"),
        State::Busy(Step::Download) => t("settings.lhm_downloading"),
        State::Busy(Step::Prepare) => t("settings.lhm_preparing"),
        State::Busy(Step::Install) => t("settings.lhm_installing"),
        State::Busy(Step::Test) => t("settings.lhm_testing"),
        State::Done(v) => tf("settings.lhm_done", &[("v", v)]),
        State::Failed(code) => t(match code.as_str() {
            "net" => "settings.lhm_err_net",
            "hash" => "settings.lhm_err_hash",
            "access" => "settings.lhm_err_access",
            "test" => "settings.lhm_err_test",
            "dotnet" => "settings.err_dotnet",
            _ => "settings.lhm_err_other",
        }),
    };
    let r = ui.row(&tf("settings.lhm_version", &[("v", &version)]), &desc);
    match &state {
        State::Available(v) => {
            ui.button(Some(r), &tf("settings.lhm_install", &[("v", v)]), Effect::LhmInstall);
        }
        State::Checking | State::Busy(_) => {}
        _ => {
            ui.button(Some(r), &t("settings.lhm_check"), Effect::LhmCheck);
        }
    }
}

/// How the values are measured, the sensor helper, and what missing values need.
fn page_sensors(ui: &mut Ui, cfg: &Config, m: &MetricsData) {
    ui.heading(&t("settings.page_sensors"));
    ui.group(&t("settings.measuring"));
    let r = ui.row(&t("menu.update_interval"), &t("settings.interval_desc"));
    let sel = crate::config::INTERVALS.iter().position(|v| *v == cfg.update_ms);
    ui.segmented(r, &crate::config::INTERVALS.iter().map(|ms| crate::interval_title(*ms)).collect::<Vec<_>>(), sel, crate::config::INTERVALS.iter().map(|ms| {
        let v = *ms;
        cfg_fx(move |c| c.update_ms = v)
    }).collect());
    let r = ui.row(&t("settings.cpu_utility"), &t("settings.cpu_utility_desc"));
    let on = cfg.cpu_utility;
    ui.toggle(r, on, cfg_fx(move |c| c.cpu_utility = !on));

    ui.group_with(&t("settings.helper"), &t("settings.sensors_desc"));
    let available = crate::sensorhost::helper_path().is_some();
    let desc = if available { t("settings.lhm_desc") } else { format!("{} {}", t("settings.lhm_desc"), t("settings.helper_missing")) };
    let r = ui.row(&t("settings.lhm"), &desc);
    let on = cfg.lhm_sensors;
    if available || on {
        ui.toggle(r, on, cfg_fx(move |c| c.lhm_sensors = !on));
    }
    let status = crate::popup::helper_status(m, on);
    // the driver state is only known while the helper runs
    let text = if m.helper.running {
        let pawn = if m.helper.pawnio { t("settings.pawnio_yes") } else { t("settings.pawnio_no") };
        format!("{status} \u{00B7} {pawn}")
    } else {
        status
    };
    ui.row(&t("settings.status"), &text);
    lhm_update(ui);
    ui.group_with(&t("popup.why_missing"), &t("settings.pawnio_long"));
    let r = ui.row("PawnIO", &t("settings.pawnio_what"));
    ui.button(Some(r), &t("settings.open_site"), Effect::Open("https://pawnio.eu".to_string()));
    let r = ui.row("LibreHardwareMonitor", &t("settings.lhm_what"));
    ui.button(Some(r), &t("settings.open_site"), Effect::Open("https://github.com/LibreHardwareMonitor/LibreHardwareMonitor".to_string()));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn steppers_never_pull_a_value_the_wrong_way() {
        // in range: one step, up to the end
        assert_eq!(step_up(80.0, 5.0, 100.0), 85.0);
        assert_eq!(step_up(98.0, 5.0, 100.0), 100.0);
        assert_eq!(step_down(32.0, 5.0, 30.0), 30.0);
        // set by hand beyond the range: "+" does not lower it, "-" does not raise it
        assert_eq!(step_up(500.0, 10.0, 200.0), 500.0);
        assert_eq!(step_down(500.0, 10.0, 5.0), 490.0);
        assert_eq!(step_down(25.0, 5.0, 30.0), 25.0);
        assert_eq!(step_up(25.0, 5.0, 100.0), 30.0);
        assert_eq!(step_up(900.0, 10.0, 600.0), 900.0);
    }

    #[test]
    fn hsv_round_trips() {
        for c in [Color::rgb(0x3F, 0xA9, 0xF5), Color::rgb(255, 0, 0), Color::rgb(0, 0, 0), Color::rgb(128, 128, 128), Color::rgb(0xAF, 0x52, 0xDE)] {
            let (h, s, v) = rgb_to_hsv(c);
            assert_eq!(hsv_to_rgb(h, s, v).hex(), c.hex());
        }
        assert_eq!(hsv_to_rgb(120.0, 1.0, 1.0).hex(), "#00FF00");
    }

    #[test]
    fn slider_value_follows_the_thumb() {
        let s = Slider { min: 0, max: 40, value: |c| &mut c.widget_gap };
        // 20 px tall: the thumb centre runs from 110 to 290
        let r = RECT { left: 100, top: 0, right: 300, bottom: 20 };
        assert_eq!(s.value_at(r, 0), 0);
        assert_eq!(s.value_at(r, 110), 0);
        assert_eq!(s.value_at(r, 200), 20);
        assert_eq!(s.value_at(r, 290), 40);
        assert_eq!(s.value_at(r, 999), 40);
    }

    #[test]
    fn hex_field_takes_seven_characters() {
        let mut e = Edit { field: Field::Hex, text: Vec::new(), caret: 0, anchor: 0, before: String::new(), blink_on: true, high: None };
        e.insert("#3fa9f5ff");
        assert_eq!(e.string(), "#3fa9f5");
    }
}
