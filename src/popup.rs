//! Click popup: a top-level layered window anchored to the clicked widget
//! showing details for that module. Content is drawn with the same Canvas as the strip.

mod pages;
use pages::*;
pub use pages::helper_status;
pub(crate) use pages::{helper_failing, sensors_pending};

use crate::canvas::{CRIT, Canvas, Color, FW_NORMAL, FW_SEMIBOLD, FontSpec, GREEN, WARM};
use crate::metrics::MetricsData;
use crate::util::{format_bytes, format_bytes_rate, format_duration, pcwstr, wide};
use crate::i18n::{t, tf};
use crate::widgets::{Kind, Theme};
use std::time::Instant;
use windows::Win32::UI::WindowsAndMessaging::{KillTimer, SetTimer};
use windows::Win32::Foundation::{HINSTANCE, HWND, RECT};
use windows::Win32::Graphics::Gdi::{BeginPaint, EndPaint, GetDC, GetMonitorInfoW, MONITOR_DEFAULTTONEAREST, MONITORINFO, MonitorFromRect, PAINTSTRUCT, ReleaseDC};
use windows::Win32::UI::WindowsAndMessaging::*;

const WIDTH_DIP: f32 = 300.0;
/// How much wider than WIDTH_DIP a window may grow so that long names and large text fit.
const MAX_EXTRA_DIP: f32 = 160.0;
const PAD_DIP: f32 = 14.0;
const RADIUS_DIP: f32 = 10.0;
const SHADOW_DIP: f32 = 14.0;

use crate::widgets::{READ, WRITE};

/// timer id of the copy flash on the popup window
pub const COPY_TIMER: usize = 7;
/// timer id of the slide-in when the popup opens
pub const ANIM_TIMER: usize = 10;
const COPY_FLASH_SECS: f32 = 0.8;

/// Geometry of the last drawn pie chart, in window coordinates, for hover hit-testing.
#[derive(Clone, Default)]
pub struct PieGeom {
    cx: f32,
    cy: f32,
    r: f32,
    /// (start, end) angles per slice, radians from 12 o'clock clockwise
    slices: Vec<(f32, f32)>,
}

/// What a click on a popup row does.
#[derive(Clone, Debug)]
pub enum Action {
    /// include / exclude a network interface (by alias) in the widget and the chart
    ToggleNet(String),
    /// include / exclude a physical disk (by model)
    ToggleDisk(String),
    /// pin a process row (its icon becomes a kill button); the index is the row in the list
    LockProc(usize, crate::metrics::processes::ProcInfo),
    /// terminate the process
    /// pid and start time of the process
    KillProc(u32, i64),
    /// show / hide the download (true) or upload series in the network chart
    ToggleNetSeries(bool),
    /// put the text on the clipboard (IP, MAC)
    Copy(String),
    /// open the traffic statistics window
    OpenTraffic,
    /// open the temperature history
    OpenTemps,
    /// turn on the external IP (first click on "Abrufen") and fetch it
    FetchExternalIp,
    /// "Customise" / "Done": every part gets a check box to hide or show it
    Customize,
    /// the averages, lows and peaks since the start begin again from now
    ResetStats,
    /// hide / show a part of the window (its key in `hidden_items`)
    ToggleItem(String),
    /// the drives window on this drive (PhysicalDrive number)
    OpenDrives(u32),
    /// fold the drives beyond the set number away, or show them
    MoreDisks,
    /// put a part elsewhere among its siblings (their keys in shown order, from, to)
    MoveItem(Vec<String>, usize, usize),
    /// the window's parts back in their own order (the window's key prefix, "cpu/")
    ResetOrder(String),
}

/// A clickable row rectangle, in content coords.
#[derive(Clone)]
struct Hit {
    x: i32,
    y: i32,
    w: i32,
    h: i32,
    action: Action,
}

/// A label that did not fit and was drawn with an ellipsis; hovering it shows the full text.
#[derive(Clone)]
struct Tip {
    x: i32,
    y: i32,
    w: i32,
    h: i32,
    font: FontSpec,
    text: String,
}

/// A pinned process row: keeps showing this process (the last known values once it drops out of
/// the top list) and offers the kill button in place of the icon.
struct Lock {
    row: usize,
    snap: crate::metrics::processes::ProcInfo,
    /// message time of the click that pinned it, or of the last one too quick to count
    at: i32,
}

/// A kill button appears under the mouse with the click that pins its row: the second half of a
/// double click on the icon must not end the program, nor any click that follows as quickly.
fn meant_to_kill(last: i32, pressed: i32, double_click_ms: u32) -> bool {
    pressed.wrapping_sub(last) as u32 > double_click_ms
}

pub struct Popup {
    pub hwnd: HWND,
    /// hovered pie slice, highlighted on the next render
    pub hover: Option<usize>,
    pie: Option<PieGeom>,
    /// truncated labels of the last render, in content coords
    tips: Vec<Tip>,
    /// clickable rows of the last render, in content coords
    hits: Vec<Hit>,
    /// text just copied to the clipboard and when: its segment lights up for a moment
    copied: Option<(String, Instant)>,
    /// pinned process rows
    locks: Vec<Lock>,
    /// the process list as shown when the mouse entered it: rows keep their places while the
    /// mouse is over the list so a click lands on the row that was aimed at
    frozen: Option<Vec<crate::metrics::processes::ProcInfo>>,
    /// the order of the disk window's drive rows when last sorted: kept while the mouse is on the
    /// window (a drive around 60 °C would move under the click otherwise)
    disk_order: Vec<String>,
    /// index of the hit under the mouse; a change redraws (hover highlights)
    hit_hover: Option<usize>,
    /// mouse position in content coords while it is over the popup
    mouse: Option<(i32, i32)>,
    /// hovered truncated label, drawn as a tooltip on the next render
    tip: Option<usize>,
    /// content offset inside the window (set by render)
    pad: i32,
    canvas: Canvas,
    content: Canvas,
    /// executable icons for the process lists
    icons: crate::procicon::IconCache,
    /// layered window under the popup carrying its soft shadow (the non-layered modes cannot
    /// paint outside their own rectangle); transparent to the mouse, never activated
    shadow: HWND,
    shadow_canvas: Canvas,
    pub kind: Option<Kind>,
    /// index of the strip widget the popup belongs to: a click on it closes the popup, a click
    /// on another widget of the same module just hands the popup over
    widget: Option<usize>,
    pub visible: bool,
    pub hidden_at: Option<Instant>,
    anchor: RECT,
    tray: RECT,
    /// the best background this Windows offers (Layered when DWM refused)
    native: crate::backdrop::Mode,
    /// the background in use: `native`, or the accent policy for "more transparent"
    backdrop: crate::backdrop::Mode,
    /// the background the window was made for (Windows may have refused it: `backdrop` is the
    /// one it got); a new window only when the wish changes, not on every frame
    wanted: crate::backdrop::Mode,
    /// what the DWM background was last set up for: mode, dark theme, opacity
    applied: Option<(crate::backdrop::Mode, bool, crate::backdrop::Opacity)>,
    /// background opacity from the menu
    pub opacity: crate::backdrop::Opacity,
    /// for re-creating the window: DWM does not take a backdrop change on a window that has had one
    hinstance: HINSTANCE,
    class: String,
    /// slide in when opened (the app's "Animations" and Windows' animation effects)
    pub animate: bool,
    /// "Customise" mode: every part shows a check box; hidden parts are drawn faded
    pub editing: bool,
    /// where the parts went in the last render and their rows there (content coords + scroll)
    layout: Layout,
    bands: Vec<Band>,
    /// a part dragged while customising: its key and the mouse row (content coords + scroll)
    drag: Option<(String, i32)>,
    /// where that press was (window coords) and whether the mouse has moved off it since: a press
    /// that stays is a click (copying, "Abrufen", "Details")
    drag_press: ((i32, i32), bool),
    /// message time of that press
    drag_time: i32,
    /// right edge of the content column (the check boxes are to the right of it)
    col_right: i32,
    /// extra width (DIP) this opening needed so that no text is cut off; only grows while the
    /// window stays open, so it never jumps back and forth
    extra_dip: f32,
    /// the width (DIP) `extra_dip` was added to: the single drive and the table differ
    extra_for: f32,
    /// drives listed before the rest is folded away (config `disk_rows`)
    pub disk_rows: u32,
    /// drives not listed at all (config `disks_hidden`, by key)
    pub disks_hidden: Vec<String>,
    /// the folded drives are shown
    pub disks_open: bool,
    /// a card taller than the room beside the taskbar scrolls: how far, the page height and
    /// the most it can scroll (from the last render)
    scroll: i32,
    content_h: i32,
    max_scroll: i32,
    /// height of the visible part of the page (content coordinates 0..view_h): rows scrolled
    /// out above or below it lie under the padding and must not answer the mouse
    view_h: i32,
    bar: crate::scrollbar::ScrollBar,
    /// slide-in under way: when it began, where the window ends up (top-left, shadow margin
    /// included), the offset it starts from, and the halo of the shadow window to move along
    anim: Option<Instant>,
    anim_to: (i32, i32),
    anim_from: (i32, i32),
    anim_halo: Option<i32>,
}

/// The popup window with the background for `opacity`; returns it with the mode in use and the
/// native mode, which drops to Layered when DWM refuses every backdrop.
fn create_window(hinstance: HINSTANCE, class: &str, native: crate::backdrop::Mode, opacity: crate::backdrop::Opacity) -> Option<(HWND, crate::backdrop::Mode, crate::backdrop::Mode)> {
    use crate::backdrop::{Mode, apply, mode_for};
    let cls = wide(class);
    let title = wide("Gimbo Stats popup");
    let want = mode_for(native, opacity);
    let layered = if want == Mode::Layered { WS_EX_LAYERED } else { WINDOW_EX_STYLE(0) };
    // DWM gives a backdrop only to framed windows; the frame itself is cut away in WM_NCCALCSIZE
    let style = if want == Mode::Layered { WS_POPUP } else { WS_POPUP | WS_THICKFRAME };
    let hwnd = unsafe {
        CreateWindowExW(layered | WS_EX_TOOLWINDOW | WS_EX_TOPMOST, pcwstr(&cls), pcwstr(&title), style, 0, 0, 10, 10, None, None, hinstance, None).ok()?
    };
    if want == Mode::Layered || apply(hwnd, want, false, opacity) {
        return Some((hwnd, want, native));
    }
    if want != native && apply(hwnd, native, false, opacity) {
        crate::log!("popup backdrop {want:?} refused, using {native:?}");
        return Some((hwnd, native, native));
    }
    crate::log!("popup backdrop {want:?} refused, falling back to a layered window");
    unsafe {
        SetWindowLongPtrW(hwnd, GWL_STYLE, WS_POPUP.0 as _);
        SetWindowLongPtrW(hwnd, GWL_EXSTYLE, (WS_EX_LAYERED | WS_EX_TOOLWINDOW | WS_EX_TOPMOST).0 as _);
    }
    Some((hwnd, Mode::Layered, Mode::Layered))
}

impl Popup {
    pub fn new(hinstance: HINSTANCE, class: &str, opacity: crate::backdrop::Opacity) -> Option<Self> {
        let (hwnd, backdrop, native) = create_window(hinstance, class, crate::backdrop::mode(), opacity)?;
        let shadow = unsafe {
            let cls = wide(crate::CLASS_SHADOW);
            CreateWindowExW(
                WS_EX_LAYERED | WS_EX_TRANSPARENT | WS_EX_NOACTIVATE | WS_EX_TOOLWINDOW | WS_EX_TOPMOST,
                pcwstr(&cls),
                pcwstr(&cls),
                WS_POPUP,
                0,
                0,
                10,
                10,
                None,
                None,
                hinstance,
                None,
            )
            .unwrap_or_default()
        };
        Some(Self { hinstance, class: class.to_string(), ..Self::in_windows(hwnd, shadow, backdrop, native, opacity) })
    }

    fn in_windows(hwnd: HWND, shadow: HWND, backdrop: crate::backdrop::Mode, native: crate::backdrop::Mode, opacity: crate::backdrop::Opacity) -> Self {
        Self {
            hwnd,
            shadow,
            shadow_canvas: Canvas::new(),
            hinstance: HINSTANCE::default(),
            class: String::new(),
            animate: false,
            editing: false,
            layout: Layout::default(),
            bands: Vec::new(),
            drag: None,
            drag_press: ((0, 0), false),
            drag_time: 0,
            col_right: 0,
            extra_dip: 0.0,
            extra_for: 0.0,
            disk_rows: 6,
            disks_hidden: Vec::new(),
            disks_open: false,
            scroll: 0,
            content_h: 0,
            max_scroll: 0,
            bar: Default::default(),
            anim: None,
            anim_to: (0, 0),
            anim_from: (0, 0),
            anim_halo: None,
            native,
            backdrop,
            wanted: crate::backdrop::mode_for(native, opacity),
            applied: None,
            opacity,
            canvas: Canvas::new(),
            content: Canvas::new(),
            icons: Default::default(),
            kind: None,
            widget: None,
            hover: None,
            pie: None,
            tips: Vec::new(),
            hits: Vec::new(),
            copied: None,
            locks: Vec::new(),
            frozen: None,
            disk_order: Vec::new(),
            hit_hover: None,
            mouse: None,
            tip: None,
            pad: 0,
            view_h: 0,
            visible: false,
            hidden_at: None,
            anchor: RECT::default(),
            tray: RECT::default(),
        }
    }

    /// Called from the strip's click handler. `anchor` and `tray` are screen rects.
    pub fn toggle(&mut self, kind: Kind, widget: usize, anchor: RECT, tray: RECT) -> bool {
        let just_hidden = self.hidden_at.map(|t| t.elapsed().as_millis() < 300).unwrap_or(false);
        // "open" also covers the popup the click itself just deactivated (and so hid)
        let open = self.visible || just_hidden;
        let same = self.kind == Some(kind);
        if open && same && self.widget == Some(widget) {
            if self.visible {
                self.hide("toggle");
            }
            return false;
        }
        if open && same {
            // another widget of the same module: the popup stays where it is and now belongs
            // to that widget; re-shown in place when the click had deactivated it
            self.widget = Some(widget);
            if self.visible {
                return false;
            }
            self.visible = true;
            return true;
        }
        self.kind = Some(kind);
        self.widget = Some(widget);
        self.extra_dip = 0.0;
        self.disks_open = false;
        self.scroll = 0;
        self.bar.release();
        self.anchor = anchor;
        self.tray = tray;
        self.visible = true;
        self.hover = None;
        self.pie = None;
        self.tips.clear();
        self.hits.clear();
        self.tip = None;
        self.hit_hover = None;
        self.mouse = None;
        if !same {
            self.locks.clear();
            // another kind of window opens as it is shown, as after a click elsewhere
            self.editing = false;
            self.drag = None;
        }
        self.frozen = None;
        true
    }

    /// Light up the segment holding `text` (just copied); a timer redraws until the flash ends.
    pub fn flash_copied(&mut self, text: &str) {
        self.copied = Some((text.to_string(), Instant::now()));
        unsafe {
            SetTimer(self.hwnd, COPY_TIMER, 30, None);
        }
    }

    /// Progress of the copy flash in 0..1; ends it (and its timer) when over.
    fn copy_progress(&mut self) -> Option<(String, f32)> {
        let (text, at) = self.copied.clone()?;
        let p = at.elapsed().as_secs_f32() / COPY_FLASH_SECS;
        if p >= 1.0 {
            self.copied = None;
            unsafe {
                let _ = KillTimer(self.hwnd, COPY_TIMER);
            }
            return None;
        }
        Some((text, p))
    }

    /// Pin / unpin a process row (a click on the row).
    pub fn toggle_lock(&mut self, row: usize, p: crate::metrics::processes::ProcInfo) {
        if let Some(i) = self.locks.iter().position(|l| l.row == row) {
            self.locks.remove(i);
        } else {
            self.locks.retain(|l| l.snap.name != p.name);
            self.locks.push(Lock { row, snap: p, at: unsafe { GetMessageTime() } });
        }
    }

    pub fn unlock(&mut self, pid: u32) {
        self.locks.retain(|l| l.snap.pid != pid);
    }

    /// The mouse left the window: drop the hover state; true when a redraw is needed.
    pub fn mouse_leave(&mut self) -> bool {
        let changed = self.mouse.is_some() || self.tip.is_some() || self.hover.is_some();
        self.mouse = None;
        self.tip = None;
        self.hover = None;
        self.hit_hover = None;
        self.frozen = None;
        changed
    }

    fn hit_at(&self, x: i32, y: i32) -> Option<&Hit> {
        let (cx, cy) = (x - self.pad, y - self.pad);
        if !self.in_view(cy) {
            return None;
        }
        self.hits.iter().find(|h| cx >= h.x && cx < h.x + h.w && cy >= h.y && cy < h.y + h.h)
    }

    /// Content row `cy` is in the visible part of the page (not scrolled away under the padding).
    fn in_view(&self, cy: i32) -> bool {
        cy >= 0 && cy < self.view_h
    }

    /// The tooltip and the clickable thing under the content point (cx, cy).
    fn under(&self, cx: i32, cy: i32) -> (Option<usize>, Option<usize>) {
        if !self.in_view(cy) {
            return (None, None);
        }
        let tip = self.tips.iter().position(|t| cx >= t.x && cx < t.x + t.w && cy >= t.y && cy < t.y + t.h);
        let hit = self.hits.iter().position(|h| cx >= h.x && cx < h.x + h.w && cy >= h.y && cy < h.y + h.h);
        (tip, hit)
    }

    /// Something clickable under (x, y) in window coords.
    pub fn click_target(&self, x: i32, y: i32) -> bool {
        self.hit_at(x, y).is_some()
    }

    /// The action of the row under (x, y), if any.
    pub fn click(&mut self, x: i32, y: i32) -> Option<Action> {
        self.click_at(x, y, unsafe { GetMessageTime() })
    }

    /// `click` for a button that went down at `pressed` (message time).
    fn click_at(&mut self, x: i32, y: i32, pressed: i32) -> Option<Action> {
        let action = self.hit_at(x, y).map(|h| h.action.clone())?;
        if let Action::KillProc(pid, _) = action {
            let double = unsafe { windows::Win32::UI::Input::KeyboardAndMouse::GetDoubleClickTime() };
            if let Some(l) = self.locks.iter_mut().find(|l| l.snap.pid == pid && !meant_to_kill(l.at, pressed, double)) {
                l.at = pressed;
                return None;
            }
        }
        Some(action)
    }

    /// Where the slide-in has the window now, and how opaque (layered windows fade in too).
    fn anim_now(&self) -> (i32, i32, u8) {
        let (x, y) = self.anim_to;
        let Some(start) = self.anim else { return (x, y, 255) };
        let e = crate::anim::ease_out(crate::anim::progress(start, crate::anim::PANEL_MS));
        let left = 1.0 - e;
        let (ox, oy) = self.anim_from;
        ((x as f32 + ox as f32 * left).round() as i32, (y as f32 + oy as f32 * left).round() as i32, (255.0 * e).round().clamp(1.0, 255.0) as u8)
    }

    /// ANIM_TIMER: move the window one step of the slide-in; nothing is redrawn.
    pub fn anim_step(&mut self) {
        let (x, y, alpha) = self.anim_now();
        unsafe {
            if self.native == crate::backdrop::Mode::Layered {
                let _ = self.canvas.present_at_alpha(self.hwnd, x, y, alpha);
            } else {
                let flags = SWP_NOSIZE | SWP_NOZORDER | SWP_NOACTIVATE;
                let _ = SetWindowPos(self.hwnd, None, x, y, 0, 0, flags);
                if let Some(halo) = self.anim_halo {
                    let _ = SetWindowPos(self.shadow, None, x - halo, y - halo, 0, 0, flags);
                }
            }
        }
        let over = self.anim.is_none_or(|s| crate::anim::progress(s, crate::anim::PANEL_MS) >= 1.0);
        if over {
            self.stop_anim();
        }
    }

    fn stop_anim(&mut self) {
        self.anim = None;
        unsafe {
            let _ = KillTimer(self.hwnd, ANIM_TIMER);
        }
    }

    /// `_reason` names the caller (for reading the code; not logged, popups close often).
    pub fn hide(&mut self, _reason: &str) {
        if self.visible {
            self.stop_anim();
            unsafe {
                let _ = ShowWindow(self.hwnd, SW_HIDE);
                let _ = ShowWindow(self.shadow, SW_HIDE);
            }
            self.visible = false;
            self.editing = false;
            // a part being dragged when the window went (Esc, a click elsewhere) stays put
            self.drag = None;
            self.hidden_at = Some(Instant::now());
            // pids are reused while the window is closed: looked up afresh next time (the icons
            // themselves stay, kept by path)
            self.icons.retain_pids(&[]);
            // the "copied" tick ends with the window, and its timer with it
            self.copied = None;
            unsafe {
                let _ = KillTimer(self.hwnd, COPY_TIMER);
            }
        }
    }

    /// Wheel over the popup: true when it scrolled.
    pub fn wheel(&mut self, delta: i32) -> bool {
        if self.max_scroll == 0 {
            return false;
        }
        let s = (self.scroll - crate::scrollbar::wheel_px(delta, crate::util::dpi_for_window(self.hwnd).unwrap_or(96))).clamp(0, self.max_scroll);
        let moved = s != self.scroll;
        self.scroll = s;
        moved
    }

    /// Button down on the scroll bar (window coords): true when it took the click; then the
    /// window captures the mouse while the thumb is held.
    pub fn press_bar(&mut self, x: i32, y: i32) -> bool {
        let page = ((self.content_h - self.max_scroll) as f32 * 0.85) as i32;
        self.bar.press(x, y, &mut self.scroll, page)
    }

    pub fn bar_dragging(&self) -> bool {
        self.bar.dragging()
    }

    /// Button up or capture lost: true when a drag of the scroll bar or a part ended.
    pub fn release_bar(&mut self) -> bool {
        let dragged = self.drag.take().is_some();
        self.bar.release() || dragged
    }

    /// While customising, a press on a part (not on its check box) starts moving it.
    pub fn press_item(&mut self, x: i32, y: i32) -> bool {
        let (cx, cy) = (x - self.pad, y - self.pad);
        if !self.editing || !self.in_view(cy) || cx >= self.col_right {
            return false;
        }
        // (the link to the further drives opens them also while customising: their ticks too)
        if self.hit_at(x, y).is_some_and(|h| matches!(h.action, Action::MoreDisks)) {
            return false;
        }
        let ay = cy + self.scroll;
        // the innermost part under the mouse that has siblings to change places with
        let movable = |b: &&Band| ay >= b.y0 && ay < b.y1 && self.layout.places.get(&b.key).is_some_and(|p| p.0.len() > 1);
        let Some(b) = self.bands.iter().filter(movable).min_by_key(|b| b.y1 - b.y0) else { return false };
        self.drag = Some((b.key.clone(), ay));
        self.drag_press = ((x, y), false);
        self.drag_time = unsafe { GetMessageTime() };
        true
    }

    pub fn item_dragging(&self) -> bool {
        self.drag.is_some()
    }

    /// Button up after moving a part: where it goes.
    pub fn release_item(&mut self) -> Option<Action> {
        let ((px, py), moved) = self.drag_press;
        if self.drag.is_some() && !moved {
            self.drag = None;
            return self.click_at(px, py, self.drag_time);
        }
        let target = self.drop_target();
        self.drag = None;
        let (sib, from, to, _) = target?;
        (from != to).then_some(Action::MoveItem(sib, from, to))
    }

    /// The dragged part's siblings, its place, the place it would take and the row of the
    /// insertion line there.
    fn drop_target(&self) -> Option<(Vec<String>, usize, usize, i32)> {
        let (key, y) = self.drag.as_ref()?;
        let (sib, from) = self.layout.places.get(key)?;
        let rows: Vec<(i32, i32)> = sib.iter().filter_map(|k| self.bands.iter().find(|b| b.key == *k).map(|b| (b.y0, b.y1))).collect();
        if rows.len() != sib.len() {
            return None;
        }
        let others: Vec<(i32, i32)> = rows.iter().enumerate().filter(|(i, _)| i != from).map(|(_, r)| *r).collect();
        let to = others.iter().filter(|r| *y > (r.0 + r.1) / 2).count();
        let line = if to < others.len() { others[to].0 } else { others.last()?.1 };
        Some((sib.to_vec(), *from, to, line))
    }

    /// Mouse moved over the popup (window coords): returns true when the hovered slice or
    /// truncated label changed.
    pub fn mouse_move(&mut self, x: i32, y: i32) -> bool {
        if let Some((_, dy)) = &mut self.drag {
            *dy = y - self.pad + self.scroll;
            let ((px, py), moved) = &mut self.drag_press;
            *moved |= (x - *px).abs() > 3 || (y - *py).abs() > 3;
            return true;
        }
        if let Some(s) = self.bar.drag_to(y) {
            let moved = s != self.scroll;
            self.scroll = s;
            return moved;
        }
        let bar_before = self.mouse.is_some_and(|(mx, my)| self.bar.over(mx + self.pad, my + self.pad));
        let (cx, cy) = (x - self.pad, y - self.pad);
        let (tip, over) = self.under(cx, cy);
        // entering shows the "Customise" button; the scroll bar widens under the mouse
        let mut changed = self.mouse.is_none() || bar_before != self.bar.over(x, y);
        if tip != self.tip {
            self.tip = tip;
            changed = true;
        }
        self.mouse = Some((cx, cy));
        if over != self.hit_hover {
            self.hit_hover = over;
            changed = true;
        }
        let hit = self.pie.as_ref().and_then(|p| {
            let dx = x as f32 + 0.5 - p.cx;
            let dy = y as f32 + 0.5 - p.cy;
            if (dx * dx + dy * dy).sqrt() > p.r + 2.0 {
                return None;
            }
            let mut a = dx.atan2(-dy);
            if a < 0.0 {
                a += std::f32::consts::PI * 2.0;
            }
            p.slices.iter().position(|(s, e)| a >= *s && a < *e)
        });
        if hit != self.hover {
            self.hover = hit;
            changed = true;
        }
        changed
    }

    /// Full text of the hovered truncated label in a small box above it (below when there is no
    /// room), drawn onto the content canvas.
    fn draw_tooltip(&mut self, t: &Theme, light: bool, content_w: i32) {
        let Some(tip) = self.tip.and_then(|i| self.tips.get(i)).cloned() else { return };
        let px = t.s(7.0);
        let py = t.s(4.0);
        // word-wrap to the popup width: the window cannot grow for the tooltip
        let lines = self.content.wrap(&tip.text, tip.font, content_w - px * 2);
        let th = self.content.measure_text("X", tip.font).1;
        let tw = lines.iter().map(|l| self.content.measure_text(l, tip.font).0).max().unwrap_or(0);
        let w = (tw + px * 2).min(content_w);
        let h = th * lines.len() as i32 + py * 2;
        let gap = t.s(3.0);
        let x = tip.x.min(content_w - w).max(0);
        let y = if tip.y - h - gap >= 0 { tip.y - h - gap } else { tip.y + tip.h + gap };
        let bg = if light { Color::rgb(0xFF, 0xFF, 0xFF) } else { Color::rgb(0x2C, 0x2C, 0x2C) };
        let r = t.s(4.0) as f32;
        self.content.fill_round_rect(x, y, w, h, r, bg);
        self.content.stroke_round_rect_r(x, y, w, h, r, t.dim.alpha(0.5));
        for (i, l) in lines.iter().enumerate() {
            self.content.draw_text_clipped(l, x + px, y + py + th * i as i32, w - px * 2, tip.font, t.text);
        }
    }

    /// WM_PAINT of the DWM-backed window: put the last frame back.
    pub fn paint(&mut self) {
        unsafe {
            let mut ps = PAINTSTRUCT::default();
            let hdc = BeginPaint(self.hwnd, &mut ps);
            if self.backdrop != crate::backdrop::Mode::Layered {
                self.canvas.paint_dc(hdc);
            }
            let _ = EndPaint(self.hwnd, &ps);
        }
    }

    pub fn render(&mut self, t: &Theme, light: bool, m: &MetricsData, mut first: bool, hidden: &[String], order: &[String]) {
        let Some(kind) = self.kind else { return };
        if !self.visible {
            return;
        }
        let pad = t.s(PAD_DIP);
        // the layered window gets no DWM shadow: a soft one is painted around the card instead
        let layered = self.native == crate::backdrop::Mode::Layered;
        let blur = t.s(SHADOW_DIP);
        let sh_dy = t.s(2.0);
        let sh = if layered { blur + sh_dy } else { 0 };
        if !layered {
            // system material <-> accent policy: only a new window takes the other one
            if crate::backdrop::mode_for(self.native, self.opacity) != self.wanted {
                self.wanted = crate::backdrop::mode_for(self.native, self.opacity);
                if let Some((hwnd, backdrop, native)) = create_window(self.hinstance, &self.class, self.native, self.opacity) {
                    unsafe {
                        let _ = DestroyWindow(self.hwnd);
                    }
                    (self.hwnd, self.backdrop, self.native) = (hwnd, backdrop, native);
                    self.applied = None;
                    // shown and activated like a popup just opened: a click beside it closes it again
                    first = true;
                }
            }
            let key = (self.backdrop, !light, self.opacity);
            if self.applied != Some(key) {
                self.applied = Some(key);
                crate::backdrop::apply(self.hwnd, self.backdrop, !light, self.opacity);
            }
        }

        // the monitor of the clicked widget (the hidden popup may still sit on another one) and
        // the room it leaves beside the taskbar: the card never grows past the screen edge
        let mut mi = MONITORINFO { cbSize: std::mem::size_of::<MONITORINFO>() as u32, ..Default::default() };
        let mon = unsafe {
            let hm = MonitorFromRect(&self.anchor, MONITOR_DEFAULTTONEAREST);
            let _ = GetMonitorInfoW(hm, &mut mi);
            mi.rcMonitor
        };
        let margin = t.s(8.0);
        let tray_vertical = self.tray.bottom - self.tray.top > self.tray.right - self.tray.left;
        let room = if tray_vertical {
            mon.bottom - mon.top
        } else if self.tray.top > mon.top + 10 {
            self.tray.top - mon.top
        } else {
            mon.bottom - self.tray.bottom
        };
        let max_h = (room - margin * 2).max(t.s(120.0));

        // the window grows (up to MAX_EXTRA_DIP and the screen width) instead of cutting text off
        // several drives make the disk window a wide table
        let shown = disks_listed(m, &self.disks_hidden, |d| !self.editing && hidden.contains(&table_row_key(kind.key(), d))).len();
        let base = if kind == Kind::Disk && shown >= 2 { DISK_TABLE_DIP } else { WIDTH_DIP };
        // the table's long models do not widen the single drive, nor the other way round
        if self.extra_for != base {
            (self.extra_dip, self.extra_for) = (0.0, base);
        }
        let max_w = (t.s(base + MAX_EXTRA_DIP)).min(mon.right - mon.left - margin * 2).max(t.s(WIDTH_DIP));
        let mut w = t.s(base + self.extra_dip).min(max_w);
        let copied = self.copy_progress();
        let mut widened = false;
        let mut rescrolled = false;
        self.scroll = self.scroll.clamp(0, (self.content_h + pad * 2 - max_h).max(0));
        // parts the user moved: a first pass in drawing order finds their rows, the second draws
        // them in their places (while customising always, for the arrows)
        let mut layout: Option<Layout> = None;
        let mut scratch = None;
        // the measuring pass sorts the drives as the drawing pass will (same rows, same heights)
        let mut order_scratch = self.disk_order.clone();
        let (end_y, groups) = loop {
        // pass 1: content on a tall transparent canvas
        self.content.resize(w - pad * 2, (max_h - pad * 2).max(t.s(40.0)));
        self.content.clear();
        // while customising, a column on the right holds the arrows and check boxes
        let edit_w = if self.editing { t.s(60.0) } else { 0 };
        let kind_key = kind.key();
        let has_order = order.iter().any(|k| k.starts_with(kind_key) && k[kind_key.len()..].starts_with('/'));
        let measuring = layout.is_none() && (self.editing || has_order);
        let mut ui = Ui {
            c: &mut self.content,
            t,
            w: w - pad * 2 - edit_w,
            full_w: w - pad * 2,
            x0: 0,
            group_top: None,
            groups: Vec::new(),
            y: -self.scroll,
            hover: self.hover,
            pie: None,
            tips: Vec::new(),
            hits: Vec::new(),
            icons: &mut self.icons,
            indent: 0,
            locks: &mut self.locks,
            // the measuring pass leaves the frozen process list alone and sees no mouse
            measuring,
            frozen: if measuring { &mut scratch } else { &mut self.frozen },
            disk_order: if measuring { &mut order_scratch } else { &mut self.disk_order },
            hold_disks: self.mouse.is_some(),
            mouse: if measuring { None } else { self.mouse },
            copied: copied.clone(),
            kind: kind_key,
            hidden,
            disk_rows: self.disk_rows,
            disks_hidden: &self.disks_hidden,
            disks_open: self.disks_open,
            editing: self.editing,
            edit_w,
            scope: String::new(),
            seen: std::collections::HashMap::new(),
            depth: 0,
            block: None,
            next_part: None,
            overflow: 0,
            layout: layout.as_ref(),
            order,
            delta: 0,
            scroll: self.scroll,
            kids: Vec::new(),
            root: Vec::new(),
            placed: Vec::new(),
            has_order,
        };
        match kind {
            Kind::Cpu => draw_cpu(&mut ui, m),
            Kind::Mem => draw_mem(&mut ui, m),
            Kind::Gpu => draw_gpu(&mut ui, m),
            Kind::Net => draw_net(&mut ui, m),
            Kind::Disk => draw_disk(&mut ui, m),
            Kind::Battery => draw_battery(&mut ui, m),
            Kind::Sensors => draw_sensors(&mut ui, m),
        }
        ui.close_block();
        ui.root.extend(ui.kids.drain(..).map(|k| (k, Vec::new(), false)));
        if measuring {
            let l = Layout::new(&ui.root, order);
            layout = Some(l);
            continue;
        }
        // something did not fit: once more, as wide as it needs (a little air on top)
        if ui.overflow > 0 && !widened && w < max_w {
            widened = true;
            w = (w + ui.overflow + t.s(4.0)).min(max_w);
            // wider rows are other rows: measure again
            layout = None;
            self.extra_dip = (w as f32 / t.scale - base).max(self.extra_dip);
            continue;
        }
        // the page got shorter than the scroll: once more, scrolled less
        let full = ui.y + self.scroll;
        let most = (full.max(t.s(40.0)) + pad * 2 - max_h).max(0);
        if self.scroll > most && !rescrolled {
            rescrolled = true;
            self.scroll = most;
            continue;
        }
        // layout cursor: the height follows the content
        let end_y = ui.y;
        let groups = std::mem::take(&mut ui.groups);
        // pie geometry from content coords to window coords
        self.pie = ui.pie.take().map(|mut p| {
            p.cx += (sh + pad) as f32;
            p.cy += (sh + pad) as f32;
            p
        });
        self.tips = std::mem::take(&mut ui.tips);
        self.hits = std::mem::take(&mut ui.hits);
        self.bands = std::mem::take(&mut ui.placed);
        self.col_right = ui.w;
        self.layout = layout.take().unwrap_or_default();
        break (end_y, groups);
        };
        self.pad = sh + pad;
        // the height follows the content (no reserved rows): the card grows and shrinks with it,
        // anchored at the taskbar side
        let content_h = (end_y + self.scroll).max(t.s(40.0));
        self.content_h = content_h;
        let h = (content_h + pad * 2).min(max_h);
        self.max_scroll = (content_h + pad * 2 - h).max(0);
        self.view_h = h - pad * 2;
        // new values moved the rows and labels: the tooltip belongs to what is under the
        // mouse now, not to whatever took the old index
        (self.tip, self.hit_hover) = match self.mouse {
            Some((cx, cy)) => self.under(cx, cy),
            None => (None, None),
        };
        self.draw_tooltip(t, light, w - pad * 2);

        // pass 2: background + content
        self.canvas.resize(w + sh * 2, h + sh * 2);
        self.canvas.clear();
        let card = |a: u8| if light { Color::rgba(0xF9, 0xF9, 0xF9, a) } else { Color::rgba(0x20, 0x20, 0x20, a) };
        let bg = card(self.opacity.card_alpha());
        let r = t.s(RADIUS_DIP) as f32;
        let overlay = self.opacity.overlay();
        if self.backdrop == crate::backdrop::Mode::System && overlay > 0.0 {
            // the system material cannot be thickened: a theme fill over it does that
            self.canvas.fill_rect(0, 0, w, h, card((overlay * 255.0).round() as u8));
        }
        if layered {
            // like the DWM one: just a faint wide halo, no dark rim
            let shadow = Color::rgba(0, 0, 0, if light { 26 } else { 70 });
            self.canvas.fill_shadow(sh, sh, w, h, r, blur as f32, sh_dy, shadow);
            self.canvas.fill_round_rect(sh, sh, w, h, r, bg);
            self.canvas.stroke_round_rect_r(sh, sh, w, h, r, t.dim.alpha(0.35));
        }
        // the subtly tinted groups behind the content
        let gr = t.s(6.0) as f32;
        let tint = if light { Color::rgba(0, 0, 0, 10) } else { Color::rgba(0xFF, 0xFF, 0xFF, 13) };
        for (gx, gy, gw, gh) in groups {
            // scrolled: only the part in view (the content is cut at the same lines)
            let (top, bottom) = (gy.max(0), (gy + gh).min(h - pad * 2));
            if bottom > top {
                self.canvas.fill_round_rect(sh + pad + gx, sh + pad + top, gw, bottom - top, gr, tint);
            }
        }
        // where the dragged part would go
        if let Some((.., line)) = self.drop_target() {
            self.content.fill_round_rect(0, line - self.scroll - t.s(1.0), self.col_right, t.s(2.0), t.s(1.0) as f32, t.accent);
        }
        self.canvas.blit(&self.content, sh + pad, sh + pad);
        let mouse = self.mouse.map(|(mx, my)| (mx + sh + pad, my + sh + pad));
        self.bar.draw(&mut self.canvas, t.scale, t.text, sh + w, sh + pad, h - pad * 2, content_h, self.scroll, mouse);
        // Export only our rendered pixels; no desktop or other windows are captured.
        if let Some(dir) = crate::util::debug_dump() {
            let _ = self.canvas.save_bmp(&std::path::Path::new(&dir).join(format!("popup-{}.bmp", kind.key())));
        }

        // position: above (or below) the taskbar, centred on the clicked widget
        let (x, y) = if tray_vertical {
            // taskbar at the left or right edge: beside it, centred on the clicked widget
            let cy = (self.anchor.top + self.anchor.bottom) / 2;
            let y = (cy - h / 2).clamp(mon.top + margin, (mon.bottom - margin - h).max(mon.top + margin));
            let x = if self.tray.left > mon.left + 10 { self.tray.left - w - margin } else { self.tray.right + margin };
            // a wide window on a narrow (portrait) screen: rather over the taskbar than off the screen
            (x.clamp(mon.left + margin, (mon.right - margin - w).max(mon.left + margin)), y)
        } else {
            let cx = (self.anchor.left + self.anchor.right) / 2;
            let x = (cx - w / 2).clamp(mon.left + margin, (mon.right - margin - w).max(mon.left + margin));
            let y = if self.tray.top > mon.top + 10 { self.tray.top - h - margin } else { self.tray.bottom + margin };
            (x, y.max(mon.top))
        };

        // opening: slide in from the taskbar's side (and fade in where the window is layered);
        // samples arriving meanwhile redraw it at the same point of the slide
        self.anim_to = (x - sh, y - sh);
        if first {
            self.stop_anim();
            if self.animate {
                let slide = t.s(crate::anim::PANEL_SLIDE_DIP);
                self.anim_from = if tray_vertical {
                    (if self.tray.left > mon.left + 10 { slide } else { -slide }, 0)
                } else {
                    (0, if self.tray.top > mon.top + 10 { slide } else { -slide })
                };
                self.anim = Some(Instant::now());
                unsafe {
                    SetTimer(self.hwnd, ANIM_TIMER, crate::anim::PANEL_FRAME_MS, None);
                }
            }
        }
        let (ax, ay, alpha) = self.anim_now();

        unsafe {
            let flags = if first { SWP_SHOWWINDOW } else { SWP_SHOWWINDOW | SWP_NOACTIVATE };
            let (x, y) = (ax, ay);
            let _ = SetWindowPos(self.hwnd, HWND_TOPMOST, x, y, w + sh * 2, h + sh * 2, flags);
            if layered {
                if let Err(e) = self.canvas.present_at_alpha(self.hwnd, x, y, alpha) {
                    crate::log!("popup UpdateLayeredWindow failed: {e}");
                }
            } else {
                let hdc = GetDC(self.hwnd);
                self.canvas.paint_dc(hdc);
                ReleaseDC(self.hwnd, hdc);
                // the Windows 11 transient backdrop brings the faint flyout shadow of its own;
                // the Windows 10 accent policy does not, so a faint one goes into the layered
                // window underneath
                if self.backdrop == crate::backdrop::Mode::Accent {
                    let halo = blur + sh_dy;
                    let shadow = Color::rgba(0, 0, 0, if light { 16 } else { 48 });
                    self.shadow_canvas.resize(w + halo * 2, h + halo * 2);
                    self.shadow_canvas.clear();
                    self.shadow_canvas.fill_shadow(halo, halo, w, h, r, blur as f32, sh_dy, shadow);
                    let _ = SetWindowPos(self.shadow, self.hwnd, x - halo, y - halo, w + halo * 2, h + halo * 2, SWP_NOACTIVATE | SWP_SHOWWINDOW);
                    if let Err(e) = self.shadow_canvas.present_at(self.shadow, x - halo, y - halo) {
                        crate::log!("shadow UpdateLayeredWindow failed: {e}");
                    }
                    self.anim_halo = Some(halo);
                } else {
                    let _ = ShowWindow(self.shadow, SW_HIDE);
                    self.anim_halo = None;
                }
            }
            if first {
                let _ = SetForegroundWindow(self.hwnd);
            }
        }
    }
}

struct Ui<'a> {
    c: &'a mut Canvas,
    t: &'a Theme,
    /// width of the current column: the content, or the inside of a group
    w: i32,
    /// the whole content width
    full_w: i32,
    /// left edge of the current column (inset inside a group)
    x0: i32,
    /// top of the open group
    group_top: Option<i32>,
    /// the groups drawn so far (x, y, w, h), filled behind the content
    groups: Vec<(i32, i32, i32, i32)>,
    y: i32,
    hover: Option<usize>,
    pie: Option<PieGeom>,
    tips: Vec<Tip>,
    hits: Vec<Hit>,
    icons: &'a mut crate::procicon::IconCache,
    /// left offset of row labels (room for an icon in the process lists)
    indent: i32,
    locks: &'a mut Vec<Lock>,
    /// the first of two passes (it only measures): leaves the icon cache alone
    measuring: bool,
    frozen: &'a mut Option<Vec<crate::metrics::processes::ProcInfo>>,
    disk_order: &'a mut Vec<String>,
    /// the mouse is on the window (in both passes, unlike `mouse`): the drive rows keep their order
    hold_disks: bool,
    /// mouse position in content coords, when over the popup
    mouse: Option<(i32, i32)>,
    /// text just copied and the flash progress 0..1
    copied: Option<(String, f32)>,
    /// the window's part of the keys of hideable parts ("cpu", "net", ...)
    kind: &'static str,
    /// keys of the parts the user hid
    hidden: &'a [String],
    /// drives listed before the rest is folded away
    disk_rows: u32,
    /// drives not listed (by key)
    disks_hidden: &'a [String],
    /// the folded drives are shown
    disks_open: bool,
    /// "Customise" mode: check boxes on the right, hidden parts faded
    editing: bool,
    /// width of the check box column while customising (else 0)
    edit_w: i32,
    /// stable name of the heading the parts below belong to
    scope: String,
    /// keys handed out in this render: a repeated one gets "#2", "#3"
    seen: std::collections::HashMap<String, u32>,
    /// nesting of parts (a row drawn by the process list is no part of its own)
    depth: u32,
    /// the open block: a heading with everything up to the next one
    block: Option<Mark>,
    /// stable name for the next part in place of its label (sensor keys)
    next_part: Option<String>,
    /// how many pixels the widest cut-off text was missing
    overflow: i32,
    /// where the parts go (from the measuring pass); None while measuring or nothing moved
    layout: Option<&'a Layout>,
    /// keys of the parts the user moved, in their order
    order: &'a [String],
    /// how far the rows drawn now are moved from their place in drawing order
    delta: i32,
    scroll: i32,
    /// the shown parts of the open block (or before the first one) in drawing order
    kids: Vec<Band>,
    /// the shown blocks and parts outside blocks, each with its parts
    /// (part, its parts, is a block): a block with all its parts hidden is still one
    root: Vec<(Band, Vec<Band>, bool)>,
    /// every shown part where it was drawn (content coords + scroll)
    placed: Vec<Band>,
    /// the user moved parts of this window ("Reset order" is offered)
    has_order: bool,
}

/// A shown part: its key and rows [y0, y1) (content coords + scroll).
#[derive(Clone, Debug, PartialEq)]
struct Band {
    key: String,
    y0: i32,
    y1: i32,
}

/// Where the parts go when the user ordered them, from a pass in drawing order.
#[derive(Default)]
struct Layout {
    /// rows [y0, y1) in drawing order and how far they move
    segs: Vec<(i32, i32, i32)>,
    /// a part's siblings in shown order and its place among them
    places: std::collections::HashMap<String, (std::rc::Rc<Vec<String>>, usize)>,
}

impl Layout {
    fn new(root: &[(Band, Vec<Band>, bool)], order: &[String]) -> Layout {
        let mut l = Layout::default();
        // the loose parts before the first block (in the window's first tinted group) trade
        // places only among themselves: one moved below a block would end that group there
        let split = root.iter().position(|r| r.2).unwrap_or(root.len());
        let tops: Vec<Band> = root.iter().map(|r| r.0.clone()).collect();
        let mut shifts = l.place(&tops[..split], order, 0);
        shifts.extend(l.place(&tops[split..], order, 0));
        for ((b, kids, _), d) in root.iter().zip(shifts) {
            let inner = l.place(kids, order, d);
            match (kids.first(), kids.last()) {
                // the heading above the parts and what follows the last one move with the block
                (Some(f), Some(z)) => {
                    l.segs.push((b.y0, f.y0, d));
                    l.segs.push((z.y1, b.y1, d));
                }
                _ => l.segs.push((b.y0, b.y1, d)),
            }
            for (k, kd) in kids.iter().zip(inner) {
                l.segs.push((k.y0, k.y1, d + kd));
            }
        }
        l
    }

    /// Sibling parts in their shown order, the space between them kept where it is; returns how
    /// far each part moves (the space between them is recorded here, moved by `shift` too).
    fn place(&mut self, bands: &[Band], order: &[String], shift: i32) -> Vec<i32> {
        let keys: Vec<String> = bands.iter().map(|b| b.key.clone()).collect();
        let perm = arranged(&keys, order);
        let shown = std::rc::Rc::new(perm.iter().map(|&i| keys[i].clone()).collect::<Vec<_>>());
        let mut moved = vec![0; bands.len()];
        let Some(first) = bands.first() else { return moved };
        let mut pos = first.y0;
        for (slot, &i) in perm.iter().enumerate() {
            let b = &bands[i];
            moved[i] = pos - b.y0;
            self.places.insert(b.key.clone(), (shown.clone(), slot));
            pos += b.y1 - b.y0;
            if let Some(next) = bands.get(slot + 1) {
                let gap = (bands[slot].y1, next.y0);
                self.segs.push((gap.0, gap.1, shift + pos - gap.0));
                pos += gap.1 - gap.0;
            }
        }
        moved
    }

    fn shift_at(&self, y: i32) -> i32 {
        self.segs.iter().find(|s| y >= s.0 && y < s.1).map_or(0, |s| s.2)
    }
}

/// Shown order of the `natural` keys: those the user ordered (in `order`) take the places such
/// keys have, in the saved order; the others stay where they are.
fn arranged(natural: &[String], order: &[String]) -> Vec<usize> {
    let pos = |i: usize| order.iter().position(|o| *o == natural[i]);
    let slots: Vec<usize> = (0..natural.len()).filter(|&i| pos(i).is_some()).collect();
    let mut known = slots.clone();
    known.sort_by_key(|&i| pos(i));
    let mut out: Vec<usize> = (0..natural.len()).collect();
    for (&s, k) in slots.iter().zip(known) {
        out[s] = k;
    }
    out
}

/// Far above the page: hidden parts are drawn here while others are moved, so clearing them
/// never wipes a moved part.
const PARK: i32 = -(1 << 28);

/// `order` with `siblings[from]` moved to `to`: the siblings go to the end in their new order.
pub fn move_item(order: &mut Vec<String>, siblings: &[String], from: usize, to: usize) {
    if from >= siblings.len() || to >= siblings.len() {
        return;
    }
    let mut s = siblings.to_vec();
    let k = s.remove(from);
    s.insert(to, k);
    order.retain(|o| !s.contains(o));
    order.extend(s);
    // the config keeps 500 keys: the oldest moves go first
    if order.len() > 500 {
        order.drain(..order.len() - 500);
    }
}

/// Where a hideable part began: its key and the lengths of the lists it may add to.
struct Mark {
    key: String,
    /// where drawing goes on after a hidden part that was drawn far away (y, delta)
    park: Option<(i32, i32)>,
    y: i32,
    /// how far it is moved from its place in drawing order
    delta: i32,
    /// where its check box goes (its first line)
    check_y: i32,
    hits: usize,
    tips: usize,
    groups: usize,
    pie: bool,
    /// the width wanted beyond the window before it: a hidden part must not widen the window
    overflow: i32,
}

/// A stable name for a text on screen: the locale key of a translated text, else the text.
fn key_part(text: &str) -> String {
    let s = text.trim();
    crate::i18n::key_of(s).unwrap_or_else(|| s.to_string())
}

impl Ui<'_> {
    /// Text font; small print (under 10 DIP) also grows with the small print size.
    fn font(&self, dip: f32, weight: i32) -> FontSpec {
        FontSpec { px: self.t.s(self.t.small(dip, 10.0)), weight }
    }

    /// Text clipped to `max_w` with an ellipsis; a clipped label is remembered so hovering it
    /// shows the full text.
    fn clipped(&mut self, text: &str, x: i32, y: i32, max_w: i32, font: FontSpec, c: Color) -> (i32, i32) {
        let (tw, th) = self.c.measure_text(text, font);
        if tw > max_w {
            self.overflow = self.overflow.max(tw - max_w);
            self.tips.push(Tip { x, y, w: max_w.max(1), h: th, font, text: text.to_string() });
        }
        self.c.draw_text_clipped(text, x, y, max_w, font, c)
    }

    /// Remember how much wider the window would have to be for `text` to fit in `max_w`.
    fn note_overflow(&mut self, text: &str, max_w: i32, font: FontSpec) {
        let tw = self.c.measure_text(text, font).0;
        if tw > max_w {
            self.overflow = self.overflow.max(tw - max_w);
        }
    }

    fn space(&mut self, dip: f32) {
        self.y += self.t.s(dip);
    }

    /// Start a subtly tinted group: the rows until `group_end` sit inset on a rounded field.
    fn group_begin(&mut self) {
        self.group_end();
        self.group_top = Some(self.y);
        self.x0 = self.t.s(8.0);
        self.w = self.full_w - self.x0 * 2 - self.edit_w;
        self.y += self.t.s(6.0);
    }

    fn group_end(&mut self) {
        let Some(top) = self.group_top.take() else { return };
        // rows leave 3 DIP below them; the group closes with the same air as on top
        self.y += self.t.s(6.0) - self.t.s(3.0);
        self.groups.push((0, top, self.full_w, self.y - top));
        self.x0 = 0;
        self.w = self.full_w - self.edit_w;
        self.y += self.t.s(2.0);
    }

    /// Right edge of the current column.
    fn right(&self) -> i32 {
        self.x0 + self.w
    }

    fn title(&mut self, title: &str, subtitle: &str) {
        self.title_r(title, subtitle, "");
    }

    /// Title with a subtitle line that also carries a short right-aligned text.
    fn title_r(&mut self, title: &str, subtitle: &str, right: &str) {
        let f = FontSpec { px: self.t.s(15.0 * self.t.title_scale), weight: FW_SEMIBOLD };
        let th = self.c.measure_text(title, f).1;
        // "Customise" / "Done" at the right while the mouse is over the window (or customising);
        // its room is kept free always, or the window would widen as the mouse comes in
        let fp = self.font(9.5, FW_SEMIBOLD);
        let label = if self.editing { t("popup.done") } else { t("popup.customize") };
        let (bw, bh) = self.c.measure_text(&label, fp);
        let px = self.t.s(8.0);
        let (pw, ph) = (bw + px * 2, bh + self.t.s(4.0));
        let title_w = self.full_w - pw - self.t.s(8.0);
        if self.editing || self.mouse.is_some() {
            let x = self.full_w - pw;
            let y = self.y + (th - ph) / 2;
            let hovered = self.mouse.is_some_and(|(mx, my)| mx >= x && mx < x + pw && my >= y && my < y + ph);
            let a = if self.editing { if hovered { 0.85 } else { 0.7 } } else if hovered { 0.35 } else { 0.18 };
            self.c.fill_round_rect(x, y, pw, ph, ph as f32 / 2.0, self.t.accent.alpha(a));
            self.c.draw_text(&label, x + px, y + (ph - bh) / 2, fp, self.t.text);
            self.hits.push(Hit { x, y, w: pw, h: ph, action: Action::Customize });
        }
        let (_, h) = self.clipped(title, self.x0, self.y, title_w, f, self.t.text);
        self.y += h;
        if !subtitle.is_empty() || !right.is_empty() {
            let f = self.font(9.5, FW_NORMAL);
            let mut max_w = self.w;
            if !right.is_empty() {
                let (rw, _) = self.c.measure_text(right, f);
                self.c.draw_text(right, self.right() - rw, self.y, f, self.t.dim);
                max_w -= rw + self.t.s(8.0);
            }
            let (_, h) = self.clipped(subtitle, self.x0, self.y, max_w, f, self.t.dim);
            self.y += h;
        }
        if self.editing {
            self.space(4.0);
            let hint = t("popup.customize_hint");
            self.note_raw(&hint, self.t.accent);
            if self.has_order {
                self.space(4.0);
                self.button_raw(&t("popup.reset_order"), Action::ResetOrder(format!("{}/", self.kind)));
            }
        }
        self.space(10.0);
    }

    /// A key for the part about to be drawn: window / heading / label, numbered on repeats.
    fn part_key(&mut self, part: &str) -> String {
        let part = self.next_part.take().unwrap_or_else(|| key_part(part));
        let base = self.base_key(&part);
        let n = self.seen.entry(base.clone()).or_insert(0);
        *n += 1;
        if *n == 1 { base } else { format!("{base}#{n}") }
    }

    fn base_key(&self, part: &str) -> String {
        if part.is_empty() { format!("{}/{}", self.kind, self.scope) } else { format!("{}/{}/{}", self.kind, self.scope, part) }
    }

    /// A part named `part`, drawn once here, is hidden (not while customising).
    fn hides(&self, part: &str) -> bool {
        !self.editing && self.is_hidden(&self.base_key(&key_part(part)))
    }

    /// `hides` for a part of the section headed `heading`, asked before that section is drawn.
    fn hides_in(&self, heading: &str, part: &str) -> bool {
        !self.editing && self.is_hidden(&format!("{}/{}/{}", self.kind, key_part(heading), key_part(part)))
    }

    fn mark(&mut self, key: String) -> Mark {
        let mut m = Mark { key, park: None, y: self.y, delta: self.delta, check_y: self.y, hits: self.hits.len(), tips: self.tips.len(), groups: self.groups.len(), pie: self.pie.is_some(), overflow: self.overflow };
        if self.layout.is_some() && !self.editing && self.is_hidden(&m.key) {
            m.park = Some((self.y, self.delta));
            (self.y, m.y, m.check_y) = (PARK, PARK, PARK);
        }
        m
    }

    /// At the start or end of a part: go on where the rows here were moved to.
    fn sync(&mut self) {
        if let Some(l) = self.layout {
            let nat = self.y - self.delta;
            self.delta = l.shift_at(nat + self.scroll);
            self.y = nat + self.delta;
        }
    }

    /// A shown part (its rows `y0` to here).
    fn band(&self, key: String, y0: i32) -> Band {
        Band { key, y0: y0 + self.scroll, y1: self.y + self.scroll }
    }

    /// Start a part (a row, a chart, a table ...); parts drawn inside it belong to it.
    fn begin(&mut self, part: &str) -> Option<Mark> {
        self.depth += 1;
        if self.depth > 1 {
            self.next_part = None;
            return None;
        }
        let key = self.part_key(part);
        self.sync();
        Some(self.mark(key))
    }

    /// A part of its own inside another one (a table row).
    fn begin_in(&mut self, part: &str) -> Mark {
        let key = self.part_key(part);
        self.mark(key)
    }

    fn end(&mut self, m: Option<Mark>) {
        self.depth = self.depth.saturating_sub(1);
        if let Some(m) = m {
            let (key, y0) = (m.key.clone(), m.y);
            if self.finish(m) {
                let b = self.band(key, y0);
                // drawn in its place: the rows of the drawing order while measuring
                self.placed.push(b.clone());
                self.kids.push(b);
            }
            self.sync();
        }
    }

    fn is_hidden(&self, key: &str) -> bool {
        self.hidden.iter().any(|h| h == key)
    }

    /// The part drawn from `m.y` to here: a hidden one goes again (or fades while
    /// customising); while customising a check box at its first line. True when it stays.
    fn finish(&mut self, m: Mark) -> bool {
        let hidden = self.is_hidden(&m.key);
        if self.editing {
            // nothing drawn (a table without rows): no controls, they would sit on the next part's
            if self.y == m.y {
                return false;
            }
            if hidden {
                self.c.fade_rect(0, m.y, self.full_w - self.edit_w, self.y - m.y, 0.3);
            }
            self.arrows(m.check_y, &m.key);
            self.check_box(m.check_y, !hidden, m.key);
            return true;
        } else if hidden {
            self.c.clear_rows(m.y, self.y);
            self.hits.truncate(m.hits);
            self.tips.truncate(m.tips);
            self.overflow = m.overflow;
            if !m.pie {
                self.pie = None;
            }
            self.y = m.y;
            if let Some((y, d)) = m.park {
                (self.y, self.delta) = (y, d);
            }
            return false;
        }
        true
    }

    /// While customising: arrows to move a part up or down among its siblings.
    fn arrows(&mut self, y: i32, key: &str) {
        let Some((sib, i)) = self.layout.and_then(|l| l.places.get(key)).cloned() else { return };
        if sib.len() < 2 {
            return;
        }
        let s = self.t.s(14.0);
        let gap = self.t.s(4.0);
        let y = y + self.t.s(1.0);
        let f = FontSpec { px: self.t.s(8.0), weight: FW_NORMAL };
        let targets = [("\u{25B2}", i.checked_sub(1), "popup.move_up"), ("\u{25BC}", (i + 1 < sib.len()).then_some(i + 1), "popup.move_down")];
        for (n, (glyph, to, tip)) in targets.into_iter().enumerate() {
            let x = self.right() + self.edit_w - s - (s + gap) * (2 - n as i32);
            let (gw, gh) = self.c.measure_text(glyph, f);
            let Some(to) = to else {
                self.c.draw_text(glyph, x + (s - gw) / 2, y + (s - gh) / 2, f, self.t.dim.alpha(0.3));
                continue;
            };
            let hovered = self.mouse.is_some_and(|(mx, my)| mx >= x && mx < x + s && my >= y && my < y + s);
            if hovered {
                self.c.fill_round_rect(x, y, s, s, self.t.s(3.0) as f32, self.t.text.alpha(0.12));
            }
            self.c.draw_text(glyph, x + (s - gw) / 2, y + (s - gh) / 2, f, self.t.text.alpha(0.8));
            let ft = self.font(9.5, FW_NORMAL);
            self.tips.push(Tip { x, y, w: s, h: s, font: ft, text: t(tip) });
            self.hits.push(Hit { x, y, w: s, h: s, action: Action::MoveItem(sib.to_vec(), i, to) });
        }
    }

    /// Close the open block (heading and its parts), hiding it if it is hidden.
    fn close_block(&mut self) {
        self.group_end();
        if let Some(m) = self.block.take() {
            let (groups, key, y0) = (m.groups, m.key.clone(), m.y);
            let kids = std::mem::take(&mut self.kids);
            // after its last part the rows count as the next block's already, which may have been
            // moved elsewhere: this one ends where its own rows do
            if m.park.is_none() {
                self.y += m.delta - self.delta;
                self.delta = m.delta;
            }
            if self.finish(m) {
                let b = self.band(key, y0);
                self.placed.push(b.clone());
                self.root.push((b, kids, true));
            } else {
                // its tinted field goes too
                self.groups.truncate(groups);
            }
            self.sync();
        }
    }

    /// Open a block for a heading named `key`: the heading and what follows up to the next one.
    fn open_block(&mut self, key: &str) {
        self.close_block();
        // parts before the first heading stand on their own
        self.root.extend(self.kids.drain(..).map(|k| (k, Vec::new(), false)));
        self.scope = key_part(key);
        let k = self.part_key("");
        self.sync();
        self.block = Some(self.mark(k));
    }

    /// The check box of a part while customising: ticked = shown.
    fn check_box(&mut self, y: i32, on: bool, key: String) {
        let s = self.t.s(14.0);
        let x = self.right() + self.edit_w - s;
        let y = y + self.t.s(1.0);
        let r = self.t.s(3.0) as f32;
        let hovered = self.mouse.is_some_and(|(mx, my)| mx >= x - 3 && mx < x + s + 3 && my >= y - 3 && my < y + s + 3);
        if on {
            self.c.fill_round_rect(x, y, s, s, r, if hovered { lighten(self.t.accent) } else { self.t.accent });
            let f = FontSpec { px: self.t.s(10.0), weight: FW_SEMIBOLD };
            let (cw, ch) = self.c.measure_text("\u{2713}", f);
            self.c.draw_text("\u{2713}", x + (s - cw) / 2, y + (s - ch) / 2, f, Color::rgb(255, 255, 255));
        } else {
            if hovered {
                self.c.fill_round_rect(x, y, s, s, r, self.t.text.alpha(0.12));
            }
            self.c.stroke_round_rect_r(x, y, s, s, r, self.t.dim);
        }
        self.hits.push(Hit { x: x - 3, y: y - 3, w: s + 6, h: s + 6, action: Action::ToggleItem(key) });
    }

    /// The next part takes `part` as its name instead of its label.
    fn name_next(&mut self, part: &str) {
        self.next_part = Some(part.to_string());
    }

    /// Section heading (closes an open group).
    fn section(&mut self, name: &str) {
        self.section_k(name, name);
    }

    /// `section` with its own stable name `key` (a heading the user may rename).
    fn section_k(&mut self, name: &str, key: &str) {
        self.open_block(key);
        self.space(8.0);
        if let Some(b) = &mut self.block {
            b.check_y = self.y;
        }
        let f = self.font(9.5, FW_SEMIBOLD);
        let (_, h) = self.clipped(&name.to_uppercase(), self.x0, self.y, self.w, f, self.t.dim);
        self.y += h + self.t.s(4.0);
    }

    /// Section heading with a tinted group for the rows after it.
    fn group(&mut self, name: &str) {
        self.section(name);
        self.group_begin();
    }

    /// `group` with its own stable name.
    fn group_k(&mut self, name: &str, key: &str) {
        self.section_k(name, key);
        self.group_begin();
    }

    fn row(&mut self, label: &str, value: &str) {
        self.row_colored(label, value, self.t.text);
    }

    fn row_colored(&mut self, label: &str, value: &str, color: Color) {
        self.row_lv(label, value, self.t.dim, color);
    }

    /// Row with explicit label and value colours.
    fn row_lv(&mut self, label: &str, value: &str, label_color: Color, color: Color) {
        let m = self.begin(label);
        let f = self.font(11.0, FW_NORMAL);
        let (vw, mut h) = self.c.measure_text(value, f);
        if value.is_empty() {
            // label-only row: take the height from the label, an empty string measures 0
            h = self.c.measure_text(label, f).1;
        }
        self.clipped(label, self.x0 + self.indent, self.y, self.w - self.indent - vw - self.t.s(8.0), f, label_color);
        self.c.draw_text(value, self.right() - vw, self.y, f, color);
        self.y += h + self.t.s(3.0);
        self.end(m);
    }

    /// Row whose value is made of parts in their own colours: "SATA · SSD · 931,5 GB" + " · 37 °C",
    /// "12 KB/s" + " / " + "3 KB/s".
    fn row_parts(&mut self, label: &str, parts: &[(&str, Color)], label_color: Color) {
        let m = self.begin(label);
        let f = self.font(11.0, FW_NORMAL);
        let widths: Vec<i32> = parts.iter().map(|(s, _)| self.c.measure_text(s, f).0).collect();
        let all: i32 = widths.iter().sum();
        let h = self.c.measure_text(label, f).1;
        self.clipped(label, self.x0 + self.indent, self.y, self.w - self.indent - all - self.t.s(8.0), f, label_color);
        let mut x = self.right() - all;
        for ((s, c), w) in parts.iter().zip(widths) {
            self.c.draw_text(s, x, self.y, f, *c);
            x += w;
        }
        self.y += h + self.t.s(3.0);
        self.end(m);
    }

    /// Process row: name, an optional small dim tag in front of the value, the value.
    fn proc_row(&mut self, label: &str, tag: Option<&str>, value: &str) {
        let tc = self.t.dim;
        self.tag_row(label, tag.map(|s| (s, tc)), value, self.t.minor);
    }

    /// Row with a small dim tag in front of a coloured value (processes, sensor averages).
    fn tag_row(&mut self, label: &str, tag: Option<(&str, Color)>, value: &str, color: Color) {
        let m = self.begin(label);
        self.tag_row_parts_raw(label, tag, &[(value, color)]);
        self.end(m);
    }

    /// Like `tag_row`, the value made of parts in their own colours ("1,4 GB" / "12,0 GB").
    fn tag_row_parts(&mut self, label: &str, tag: Option<(&str, Color)>, parts: &[(&str, Color)]) {
        let m = self.begin(label);
        self.tag_row_parts_raw(label, tag, parts);
        self.end(m);
    }

    fn tag_row_parts_raw(&mut self, label: &str, tag: Option<(&str, Color)>, parts: &[(&str, Color)]) {
        let f = self.font(11.0, FW_NORMAL);
        let widths: Vec<i32> = parts.iter().map(|(s, _)| self.c.measure_text(s, f).0).collect();
        let vw: i32 = widths.iter().sum();
        let h = self.c.measure_text("X", f).1;
        let mut right = self.right() - vw - self.t.s(8.0);
        if let Some((tag, tc)) = tag {
            let ft = self.font(9.0, FW_NORMAL);
            let (tw, th) = self.c.measure_text(tag, ft);
            right -= tw;
            self.c.draw_text(tag, right, self.y + (h - th) / 2, ft, tc);
            right -= self.t.s(6.0);
        }
        let lx = self.x0 + self.indent;
        self.clipped(label, lx, self.y, right - lx, f, self.t.dim);
        let mut x = self.right() - vw;
        for ((s, c), w) in parts.iter().zip(widths) {
            self.c.draw_text(s, x, self.y, f, *c);
            x += w;
        }
        self.y += h + self.t.s(3.0);
    }

    /// Dim line of segments joined with `sep`; a segment with a copy text is a click-to-copy
    /// target with its own hit and a "Copy" tooltip.
    fn info_row(&mut self, segs: &[(String, Option<String>)], sep: &str, color: Color) {
        let m = self.begin("info");
        let f = self.font(11.0, FW_NORMAL);
        let h = self.c.measure_text("X", f).1;
        // flush left, right under the interface name
        let mut x = self.x0;
        let ft = self.font(9.5, FW_NORMAL);
        for (i, (text, copy)) in segs.iter().enumerate() {
            if i > 0 {
                let (w, _) = self.c.draw_text(sep, x, self.y, f, color);
                x += w;
            }
            let flash = match (&self.copied, copy) {
                (Some((ct, p)), Some(c)) if ct == c => Some(*p),
                _ => None,
            };
            let mut col = color;
            if let Some(p) = flash {
                // accent glow behind the text that fades out
                let (tw, _) = self.c.measure_text(text, f);
                let pad = self.t.s(3.0);
                self.c.fill_round_rect(x - pad, self.y, tw + pad * 2, h, pad as f32, self.t.accent.alpha(0.4 * (1.0 - p)));
                col = self.t.text;
            }
            self.note_overflow(text, (self.right() - x).max(1), f);
            let (w, _) = self.c.draw_text_clipped(text, x, self.y, (self.right() - x).max(1), f, col);
            if let Some(c) = copy {
                self.hits.push(Hit { x, y: self.y, w, h, action: Action::Copy(c.clone()) });
                let tip = if flash.is_some() { t("popup.copied") } else { t("popup.copy") };
                self.tips.push(Tip { x, y: self.y, w, h, font: ft, text: tip });
            }
            x += w;
            if x >= self.right() {
                break;
            }
        }
        self.y += h + self.t.s(3.0);
        self.end(m);
    }

    /// Flush-left line of parts in their own colours ("101 kbit/s von 1 Gbit/s").
    fn info_parts(&mut self, parts: &[(String, Color)]) {
        let m = self.begin("info");
        let f = self.font(11.0, FW_NORMAL);
        let h = self.c.measure_text("X", f).1;
        let mut x = self.x0;
        for (text, col) in parts {
            if x >= self.right() {
                break;
            }
            self.note_overflow(text, (self.right() - x).max(1), f);
            let (w, _) = self.c.draw_text_clipped(text, x, self.y, (self.right() - x).max(1), f, *col);
            x += w;
        }
        self.y += h + self.t.s(3.0);
        self.end(m);
    }

    /// Where the rows about to be drawn start, for `clickable` and `spans`.
    fn here(&self) -> (i32, usize) {
        (self.y, self.placed.len())
    }

    /// The rows drawn since `from` as (y, height), each where it really went (the user may have
    /// moved them); none when all of them are hidden. Inside another part nothing moves.
    fn spans(&self, from: (i32, usize)) -> Vec<(i32, i32)> {
        if self.depth > 0 {
            return vec![(from.0, self.y - from.0)];
        }
        self.placed[from.1..].iter().map(|b| (b.y0 - self.scroll, b.y1 - b.y0)).collect()
    }

    /// Make the rows drawn since `from` react to a click.
    fn clickable(&mut self, from: (i32, usize), action: Action) {
        for (y, h) in self.spans(from) {
            self.hits.push(Hit { x: self.x0, y, w: self.w, h, action: action.clone() });
        }
    }

    /// Text colour for a row that can be switched off: full when on, faded when off.
    fn on_off(&self, base: Color, on: bool) -> Color {
        if on {
            base
        } else {
            base.alpha(0.45)
        }
    }

    /// The battery level: a large coloured figure, a short text on the right ("Voll in 48 Min."),
    /// and a full-width bar under them.
    fn level_row(&mut self, big: &str, color: Color, side: &str, frac: f32) {
        let m = self.begin("level");
        let fb = self.font(20.0, FW_SEMIBOLD);
        let (bw, bh) = self.c.draw_text(big, self.x0, self.y, fb, color);
        if !side.is_empty() {
            let f = self.font(10.5, FW_NORMAL);
            let (sw, sh) = self.c.measure_text(side, f);
            let max_w = self.w - bw - self.t.s(10.0);
            let x = self.right() - sw.min(max_w);
            let y = self.y + bh - sh - self.t.s(4.0);
            self.clipped(side, x, y, max_w, f, self.t.minor);
        }
        self.y += bh + self.t.s(2.0);
        let bar_h = self.t.s(6.0);
        let r = bar_h as f32 / 2.0;
        self.c.fill_round_rect(self.x0, self.y, self.w, bar_h, r, self.t.dim.alpha(0.18));
        let fw = (self.w as f32 * frac.clamp(0.0, 1.0)).round() as i32;
        if fw > 0 {
            self.c.fill_round_rect(self.x0, self.y, fw.max(bar_h), bar_h, r, color);
        }
        self.y += bar_h + self.t.s(8.0);
        self.end(m);
    }

    /// Section heading with a short coloured text on its right ("ZUSTAND … Gut") and a group.
    /// `key`: the block's stable name (the heading may change with the language or the data).
    fn group_r(&mut self, name: &str, key: &str, right: &str, color: Color) {
        self.open_block(key);
        self.space(8.0);
        if let Some(b) = &mut self.block {
            b.check_y = self.y;
        }
        let f = self.font(9.5, FW_SEMIBOLD);
        // the name takes what the text on the right leaves (the window widens if it can)
        let rw = if right.is_empty() { 0 } else { self.c.measure_text(right, f).0 + self.t.s(12.0) };
        let (_, h) = self.clipped(&name.to_uppercase(), self.x0, self.y, self.w - rw, f, self.t.dim);
        if !right.is_empty() {
            let (rw, _) = self.c.measure_text(right, f);
            self.c.draw_text(right, self.right() - rw, self.y, f, color);
        }
        self.y += h + self.t.s(4.0);
        self.group_begin();
    }

    /// label | bar | value
    fn bar_row(&mut self, label: &str, frac: f32, value: &str, color: Color) {
        let vc = self.t.minor;
        self.bar_row_vc(label, frac, value, color, vc);
    }

    /// `bar_row` with the value in its own colour.
    fn bar_row_vc(&mut self, label: &str, frac: f32, value: &str, color: Color, value_color: Color) {
        let m = self.begin(label);
        let f = self.font(10.5, FW_NORMAL);
        let (vw, h) = self.c.measure_text(value, f);
        let label_w = self.t.s(110.0);
        let value_w = self.t.s(64.0).max(vw);
        let bar_x = self.x0 + label_w + self.t.s(6.0);
        let bar_w = self.right() - bar_x - value_w - self.t.s(8.0);
        let bar_h = self.t.s(6.0);
        let by = self.y + (h - bar_h) / 2;
        // a fixed column: a wider window would not show more of the label (only the tooltip)
        let before = self.overflow;
        self.clipped(label, self.x0 + self.indent, self.y, label_w - self.indent, f, self.t.text);
        self.overflow = before;
        self.c.fill_round_rect(bar_x, by, bar_w, bar_h, bar_h as f32 / 2.0, self.t.dim.alpha(0.18));
        let fw = (bar_w as f32 * frac.clamp(0.0, 1.0)).round() as i32;
        if fw > 0 {
            self.c.fill_round_rect(bar_x, by, fw.max(bar_h), bar_h, bar_h as f32 / 2.0, color);
        }
        self.c.draw_text(value, self.right() - vw, self.y, f, value_color);
        self.y += h + self.t.s(4.0);
        self.end(m);
    }

    fn chart_box(&mut self, h_dip: f32) -> (i32, i32, i32, i32) {
        let h = self.t.s(h_dip);
        let r = self.t.s(4.0) as f32;
        let x = self.x0;
        self.c.fill_round_rect(x, self.y, self.w, h, r, self.t.dim.alpha(0.08));
        self.c.stroke_round_rect_r(x, self.y, self.w, h, r, self.t.dim.alpha(0.25));
        for q in [0.25f32, 0.5, 0.75] {
            let gy = self.y + (h as f32 * q).round() as i32;
            self.c.fill_rect(x + 1, gy, self.w - 2, 1, self.t.dim.alpha(0.12));
        }
        let rect = (x + 1, self.y + 1, self.w - 2, h - 2);
        self.y += h + self.t.s(6.0);
        rect
    }

    /// Single 0..1 series.
    fn chart(&mut self, values: &[f32], h_dip: f32, color: Color) {
        let m = self.begin("chart");
        let (x, y, w, h) = self.chart_box(h_dip);
        let lw = (1.5 * self.t.scale).max(1.0);
        self.c.area_chart(x, y, w, h, values, color, color.alpha(0.4), lw, false);
        self.end(m);
    }

    /// Two series sharing an automatic scale (bytes/s etc).
    fn chart2(&mut self, a: &[f32], b: &[f32], h_dip: f32, ca: Color, cb: Color, floor: f32) -> f32 {
        let m = self.begin("chart");
        let r = self.chart2_raw(a, b, h_dip, ca, cb, floor);
        self.end(m);
        r
    }

    fn chart2_raw(&mut self, a: &[f32], b: &[f32], h_dip: f32, ca: Color, cb: Color, floor: f32) -> f32 {
        let max = a.iter().chain(b.iter()).cloned().fold(floor, f32::max);
        let na: Vec<f32> = a.iter().map(|v| v / max).collect();
        let nb: Vec<f32> = b.iter().map(|v| v / max).collect();
        let (x, y, w, h) = self.chart_box(h_dip);
        let lw = (1.5 * self.t.scale).max(1.0);
        self.c.area_chart(x, y, w, h, &na, ca, ca.alpha(0.3), lw, false);
        self.c.area_chart(x, y, w, h, &nb, cb, cb.alpha(0.3), lw, false);
        max
    }

    fn legend(&mut self, items: &[(&str, Color)]) {
        let m = self.begin("legend");
        let f = self.font(9.5, FW_NORMAL);
        let mut x = self.x0;
        let mut h = 0;
        for (label, col) in items {
            let r = self.t.s(3.0) as f32;
            let (_, th) = self.c.measure_text(label, f);
            h = th;
            self.c.fill_circle(x as f32 + r, self.y as f32 + th as f32 / 2.0, r, *col);
            x += self.t.s(9.0);
            let (tw, _) = self.c.draw_text(label, x, self.y, f, self.t.dim);
            x += tw + self.t.s(12.0);
        }
        self.y += h + self.t.s(4.0);
        self.end(m);
    }

    /// Per-core bars. The two threads of an SMT core sit close together with the virtual one
    /// drawn lighter; hovering a bar names the core and shows its load.
    fn cores(&mut self, cores: &[f32], classes: &[u8], breaks_at: &[bool], smt: &[bool], ids: &[u16]) {
        let m = self.begin("cores");
        let n = cores.len().max(1) as i32;
        let (x, y, w, h) = self.chart_box(56.0);
        let pad = self.t.s(4.0);
        let has_smt = smt.iter().any(|s| *s);
        // many threads (a workstation): thin gaps, or the bars would run out of the box
        let normal_gap = if has_smt { self.t.s(4.0) } else { self.t.s(2.0) };
        let tight = n * (1 + normal_gap) > w - pad * 2;
        // hundreds of threads: one-pixel bars without gaps (two 128-thread CPUs)
        let core_gaps = (1..cores.len()).filter(|i| !smt.get(*i).cloned().unwrap_or(false)).count() as i32;
        let breaks = if self.t.split_pe { breaks_at.iter().filter(|b| **b).count() as i32 } else { 0 };
        let extra = self.t.s(4.0);
        let gap_core = if !tight { normal_gap } else if n + core_gaps + breaks * (2 * extra + 2) <= w - pad * 2 { 1 } else { 0 };
        let gap_thread = if tight { 0 } else { self.t.s(1.0) };
        let gap_at = |i: usize| -> i32 {
            if i == 0 {
                0
            } else if smt.get(i).cloned().unwrap_or(false) {
                gap_thread
            } else {
                gap_core
            }
        };
        let gaps: i32 = (0..cores.len()).map(gap_at).sum();
        let per_break = 2 * extra + 1 + gap_core;
        let bw = ((w - pad * 2 - gaps - breaks * per_break) / n).max(1);
        let total = bw * n + gaps + breaks * per_break;
        // still wider than the box: the window grows (up to its largest width)
        self.overflow = self.overflow.max(total - (w - pad * 2));
        let mut bx = x + (w - total) / 2;
        let max_h = (h - pad * 2) as f32;
        let top = classes.iter().cloned().max().unwrap_or(0);
        let hybrid = classes.iter().any(|c| *c != top);
        let f = self.font(9.5, FW_NORMAL);
        for (i, v) in cores.iter().enumerate() {
            let class = classes.get(i).cloned().unwrap_or(top);
            let is_smt = smt.get(i).cloned().unwrap_or(false);
            bx += gap_at(i);
            if self.t.split_pe && breaks_at.get(i).cloned().unwrap_or(false) {
                bx += extra;
                self.c.fill_rect(bx, y + pad, 1, max_h as i32, self.t.dim.alpha(0.35));
                bx += 1 + extra + gap_core;
            }
            let mut col = self.t.chart_color(Kind::Cpu, *v);
            if class != top {
                col = col.alpha(0.6);
            }
            if is_smt {
                col = col.alpha(0.55);
            }
            self.c.fill_rect(bx, y + pad, bw, max_h as i32, self.t.dim.alpha(0.1));
            self.c.fill_bar(bx, y + h - pad, bw, (v * max_h).max(1.0), col);
            let id = ids.get(i).map(|d| d.to_string()).unwrap_or_else(|| i.to_string());
            let mut name = tf("popup.cpu_n", &[("n", &id)]);
            let mut tags: Vec<&str> = Vec::new();
            if hybrid {
                tags.push(if class == top { "P" } else { "E" });
            }
            if is_smt {
                tags.push("SMT");
            }
            if !tags.is_empty() {
                name = format!("{name} ({})", tags.join(", "));
            }
            self.tips.push(Tip { x: bx, y: y + pad, w: bw, h: max_h as i32, font: f, text: format!("{name}: {}", pct(*v)) });
            bx += bw;
        }
        self.end(m);
    }

    /// Pie chart on the left, colour legend with values on the right. The hovered slice is
    /// drawn lighter and slightly larger, its legend row in the text colour.
    fn pie(&mut self, slices: &[(String, u64, Color)]) {
        let m = self.begin("pie");
        self.pie_raw(slices);
        self.end(m);
    }

    fn pie_raw(&mut self, slices: &[(String, u64, Color)]) {
        let total: u64 = slices.iter().map(|s| s.1).sum();
        if total == 0 {
            return;
        }
        let d = self.t.s(84.0);
        let r = d as f32 / 2.0;
        let cx = self.x0 as f32 + r + self.t.s(2.0) as f32;
        let cy = self.y as f32 + r + self.t.s(2.0) as f32;
        let tau = std::f32::consts::PI * 2.0;
        let mut a = 0.0f32;
        let mut geom = PieGeom { cx, cy, r, slices: Vec::new() };
        for (i, (_, v, col)) in slices.iter().enumerate() {
            let span = tau * (*v as f32 / total as f32);
            let end = if i + 1 == slices.len() { tau } else { a + span };
            let hovered = self.hover == Some(i);
            let (rr, c) = if hovered { (r + self.t.s(3.0) as f32, lighten(*col)) } else { (r, *col) };
            if end > a {
                self.c.fill_pie(cx, cy, rr, a, end, c);
            }
            geom.slices.push((a, end));
            a = end;
        }
        // thin separators between slices
        for (s, _) in geom.slices.iter().skip(1) {
            let ex = cx + s.sin() * r;
            let ey = cy - s.cos() * r;
            let steps = (r as i32).max(1);
            for k in 0..=steps {
                let f = k as f32 / steps as f32;
                self.c.fill_rect((cx + (ex - cx) * f) as i32, (cy + (ey - cy) * f) as i32, 1, 1, self.t.dim.alpha(0.25));
            }
        }
        let lf = self.font(10.0, FW_NORMAL);
        let lx = self.x0 + d + self.t.s(16.0);
        let mut ly = self.y + self.t.s(2.0);
        let sw = self.t.s(8.0);
        for (i, (label, v, col)) in slices.iter().enumerate() {
            let (_, th) = self.c.measure_text(label, lf);
            self.c.fill_round_rect(lx, ly + (th - sw) / 2, sw, sw, 2.0, *col);
            let pct = (*v as f64 / total as f64 * 100.0).round() as i32;
            let value = format!("{} ({pct}%)", format_bytes(*v));
            let (vw, _) = self.c.measure_text(&value, lf);
            let colour = if self.hover == Some(i) { self.t.text } else { self.t.dim };
            self.clipped(label, lx + sw + self.t.s(6.0), ly, self.right() - lx - sw - self.t.s(6.0) - vw - self.t.s(6.0), lf, colour);
            self.c.draw_text(&value, self.right() - vw, ly, lf, self.t.minor);
            ly += th + self.t.s(4.0);
        }
        self.y = (self.y + d + self.t.s(6.0)).max(ly + self.t.s(2.0));
        self.pie = Some(geom);
    }

    /// Process list of `n` rows; it always takes the height of all of them, so the popup does not
    /// jump when fewer processes are listed (the disk list changes with every burst). Each row
    /// has the executable's icon in front of the name; a click pins the row (by name: one row
    /// is every process of that name) and turns the icon of a single process into a kill button.
    fn processes(&mut self, list: &[crate::metrics::processes::ProcInfo], mode: ProcMode, data: &MetricsData) {
        let m = self.begin("processes");
        // a hidden list (or its hidden section) is not drawn: its processes are not opened for
        // icons and bitness either
        let off = |ui: &Self, m: &Mark| m.park.is_some() || (!ui.editing && ui.is_hidden(&m.key));
        let hidden = m.as_ref().is_some_and(|m| off(self, m)) || self.block.as_ref().is_some_and(|b| off(self, b));
        if !hidden {
            self.processes_raw(list, mode, data);
        }
        self.end(m);
    }

    fn processes_raw(&mut self, list: &[crate::metrics::processes::ProcInfo], mode: ProcMode, data: &MetricsData) {
        let n = data.top_n;
        let text_h = self.c.measure_text("X", self.font(11.0, FW_NORMAL)).1;
        let icon = self.t.s(16.0);
        // at 100% scaling the text is barely taller than an icon, so keep some air between icons
        let gap = self.t.s(3.0).max(icon + self.t.s(7.0) - text_h);
        let row_h = text_h + gap;
        let inset = self.t.s(2.0);
        // the height of all `n` rows, kept whatever is listed
        let full_end = self.y + row_h * n.max(1) as i32 - (gap - self.t.s(3.0));
        // the measuring pass only needs the height: no processes opened for rows thrown away
        if self.measuring {
            self.y = full_end;
            return;
        }
        // a pin on a row this list no longer has (fewer rows than before) would hide its process
        self.locks.retain(|l| l.row < n);
        // while the mouse is over the list its rows stay where they are (values still update)
        let list_top = self.y - gap / 2;
        let (x0, right) = (self.x0, self.right());
        // (the frozen rows while the mouse is on them: the live list may have fewer)
        let rows_shown = (self.frozen.as_ref().map_or(list.len(), |f| f.len()) + self.locks.len()).min(n).max(1) as i32;
        let over_list = self.mouse.is_some_and(|(mx, my)| mx >= x0 && mx < right && my >= list_top && my < list_top + row_h * rows_shown);
        let shown: Vec<crate::metrics::processes::ProcInfo> = if over_list {
            let mut shown = self.frozen.clone().unwrap_or_else(|| list.to_vec());
            for p in shown.iter_mut() {
                if let Some(q) = list.iter().find(|q| q.name == p.name) {
                    *p = q.clone();
                }
            }
            *self.frozen = Some(shown.clone());
            shown
        } else {
            *self.frozen = None;
            list.to_vec()
        };
        let list = &shown[..];
        let pinned: Vec<String> = self.locks.iter().map(|l| l.snap.name.clone()).collect();
        let alive: Vec<u32> = list.iter().map(|p| p.pid).chain(self.locks.iter().map(|l| l.snap.pid)).collect();
        self.icons.retain_pids(&alive);
        if list.is_empty() && self.locks.is_empty() {
            let f = self.font(10.5, FW_NORMAL);
            let text = match mode {
                _ if !data.procs_sampled => t("popup.collecting"),
                ProcMode::Io => t("popup.nothing_io"),
                ProcMode::Net => t("popup.nothing_net"),
                ProcMode::Gpu => t("popup.nothing_gpu"),
                _ => t("popup.collecting"),
            };
            let (_, th) = self.c.draw_text(&text, x0, self.y, f, self.t.dim);
            self.y = (self.y + th + self.t.s(3.0)).max(full_end);
            return;
        }
        let mut rest = list.iter().filter(|p| !pinned.contains(&p.name));
        for row in 0..n {
            let lock = self.locks.iter().position(|l| l.row == row);
            let p = match lock {
                Some(li) => {
                    // fresh values while the process is still listed, else the last known ones
                    if let Some(p) = list.iter().find(|p| p.name == self.locks[li].snap.name) {
                        self.locks[li].snap = p.clone();
                    }
                    self.locks[li].snap.clone()
                }
                None => match rest.next() {
                    Some(p) => p.clone(),
                    // a pinned row further down still gets its place
                    None if self.locks.iter().any(|l| l.row > row) => {
                        self.y += row_h;
                        continue;
                    }
                    None => break,
                },
            };
            let top = self.y - gap / 2;
            let locked = lock.is_some();
            let hovered = self.mouse.is_some_and(|(mx, my)| mx >= x0 && mx < right && my >= top && my < top + row_h);
            if locked || hovered {
                let bg = self.t.text.alpha(if locked { 0.10 } else { 0.05 });
                // a little wider than the column inside a group, so the highlight has air
                let ex = if self.group_top.is_some() { self.t.s(4.0) } else { 0 };
                self.c.fill_round_rect(x0 - ex, top, self.w + ex * 2, row_h, self.t.s(3.0) as f32, bg);
            }
            {
                let iy = self.y + (text_h - icon) / 2;
                let box_w = inset * 2 + icon;
                // a row of several processes (browser tabs) has no single one to end
                if locked && p.count <= 1 && self.icons.can_kill(p.pid) {
                    // kill button in place of the icon
                    let over = self.mouse.is_some_and(|(mx, my)| mx >= x0 && mx < x0 + box_w && my >= iy && my < iy + icon);
                    let col = if over { Color::rgb(0xE5, 0x48, 0x48) } else { self.t.text.alpha(0.75) };
                    let (cx, cy) = ((x0 + inset + icon / 2) as f32, (iy + icon / 2) as f32);
                    let r = icon as f32 * 0.24;
                    let lw = (self.t.scale * 1.5).max(1.0);
                    self.c.draw_line(cx - r, cy - r, cx + r, cy + r, lw, col);
                    self.c.draw_line(cx - r, cy + r, cx + r, cy - r, lw, col);
                    let f = self.font(9.5, FW_NORMAL);
                    self.tips.push(Tip { x: x0, y: iy, w: box_w, h: icon, font: f, text: t("popup.kill_process") });
                    self.hits.push(Hit { x: x0, y: iy, w: box_w, h: icon, action: Action::KillProc(p.pid, p.created) });
                } else if let Some(img) = self.icons.get(p.pid, icon) {
                    self.c.draw_image(&img.px, img.w, img.h, x0 + inset, iy, icon, icon);
                }
                self.indent = box_w + self.t.s(4.0);
            }
            let value = match mode {
                ProcMode::Cpu => format!("{}%", crate::util::format_decimal(p.cpu as f64 * 100.0, 1)),
                ProcMode::Gpu => format!("{}%", crate::util::format_decimal(p.gpu as f64 * 100.0, 1)),
                ProcMode::Mem => format_bytes(p.mem),
                ProcMode::Io => format_bytes_rate(p.io),
                ProcMode::Net => String::new(),
            };
            // a 32-bit process on 64-bit Windows is marked
            let tag = if self.icons.is_32bit(p.pid) { Some(t("popup.bits32")) } else { None };
            if mode == ProcMode::Net {
                // received / sent in the colours of the chart
                let (rx, tx) = (format_bytes_rate(p.rx), format_bytes_rate(p.tx));
                let tc = self.t.dim;
                self.tag_row_parts(&p.name, tag.as_deref().map(|s| (s, tc)), &[(&rx, self.t.down), (" / ", self.t.dim), (&tx, self.t.up)]);
            } else {
                self.proc_row(&p.name, tag.as_deref(), &value);
            }
            // proc_row steps by the text height alone; rows here are taller to fit the icons
            self.y = top + gap / 2 + row_h;
            self.indent = 0;
            self.hits.push(Hit { x: x0, y: top, w: self.w, h: row_h, action: Action::LockProc(row, p) });
        }
        // the extra air between icon rows is not wanted below the last one
        self.y -= gap - self.t.s(3.0);
        self.y = self.y.max(full_end);
    }
}

#[derive(Clone, Copy, PartialEq)]
enum ProcMode {
    Cpu,
    Mem,
    Io,
    Net,
    Gpu,
}

fn lighten(c: Color) -> Color {
    Color::rgba(
        c.r as u16 as u8 + ((255 - c.r as u16) * 3 / 10) as u8,
        c.g as u16 as u8 + ((255 - c.g as u16) * 3 / 10) as u8,
        c.b as u16 as u8 + ((255 - c.b as u16) * 3 / 10) as u8,
        c.a,
    )
}

/// "1 Gbit/s", "2.5 Gbit/s", "100 Mbit/s"
fn link_speed(bps: u64) -> String {
    let g = bps as f64 / 1e9;
    if g >= 1.0 {
        if (g - g.round()).abs() < 0.05 {
            format!("{} Gbit/s", g.round())
        } else {
            format!("{} Gbit/s", crate::util::format_decimal(g, 1))
        }
    } else if bps >= 1_000_000 {
        // rounded, not cut: 866.7 is "867", Wi-Fi's 6.5 keeps its half
        let m = bps as f64 / 1e6;
        if m < 100.0 && (m - m.round()).abs() >= 0.05 {
            format!("{} Mbit/s", crate::util::format_decimal(m, 1))
        } else {
            format!("{} Mbit/s", m.round())
        }
    } else {
        format!("{} kbit/s", (bps as f64 / 1e3).round())
    }
}

use crate::widgets::{disk_temp_color, load_color, temp_color};

/// A sensor row's temperature colour: a drive's by the drive limits (60/70 °C, as in the drives
/// window), everything else's by the CPU and GPU ones.
fn sensor_temp_color(key: &str, v: f32, base: crate::canvas::Color) -> crate::canvas::Color {
    if key.starts_with("storage|") || key.starts_with("builtin|") {
        disk_temp_color(v, base)
    } else {
        temp_color(v, base)
    }
}

fn pct(v: f32) -> String {
    format!("{}%", (v * 100.0).round() as i32)
}

/// "3.9 GHz" or "800 MHz".
fn clock_text(mhz: u32) -> String {
    if mhz >= 1000 {
        // same decimals and separator as the average and peak next to it
        format!("{} GHz", crate::util::format_decimal(mhz as f64 / 1000.0, 2))
    } else {
        format!("{mhz} MHz")
    }
}

/// "31% · 3.9 GHz" when the clock is known.
fn with_clock(value: String, mhz: Option<u32>) -> String {
    match mhz {
        Some(m) => format!("{value} · {}", clock_text(m)),
        None => value,
    }
}

/// One row of a small table: a label and right-aligned cells (text, colour, semibold).
struct TableRow {
    label: String,
    label_color: Option<Color>,
    cells: Vec<(String, Color, bool)>,
    /// the row's name for "Customise" when its label changes ("Seit 14:05"); else the label
    part: Option<&'static str>,
}

impl Ui<'_> {
    /// Table with a dim header line and right-aligned columns sized to their widest cell.
    fn table(&mut self, heads: &[String], rows: &[TableRow]) {
        let m = self.begin("table");
        self.table_raw(heads, rows);
        self.end(m);
    }

    fn table_raw(&mut self, heads: &[String], rows: &[TableRow]) {
        if rows.is_empty() {
            return;
        }
        let f = self.font(11.0, FW_NORMAL);
        let fb = self.font(11.0, FW_SEMIBOLD);
        let fh = self.font(9.0, FW_NORMAL);
        let n = heads.len();
        let mut widths = vec![0i32; n];
        for (c, h) in heads.iter().enumerate() {
            widths[c] = self.c.measure_text(h, fh).0;
        }
        for r in rows {
            for (c, (text, _, bold)) in r.cells.iter().enumerate().take(n) {
                widths[c] = widths[c].max(self.c.measure_text(text, if *bold { fb } else { f }).0);
            }
        }
        let gap = self.t.s(9.0);
        let mut rights = vec![0i32; n];
        let mut x = self.right();
        for c in (0..n).rev() {
            rights[c] = x;
            x -= widths[c] + gap;
        }
        let label_w = (x - self.x0).max(self.t.s(20.0));
        let hh = self.c.measure_text("X", fh).1;
        for (c, h) in heads.iter().enumerate() {
            let w = self.c.measure_text(h, fh).0;
            self.c.draw_text(h, rights[c] - w, self.y, fh, self.t.dim.alpha(0.85));
        }
        self.y += hh + self.t.s(3.0);
        for r in rows {
            let m = self.begin_in(r.part.unwrap_or(&r.label));
            let h = self.c.measure_text("X", f).1;
            let lc = r.label_color.unwrap_or(self.t.dim);
            self.clipped(&r.label, self.x0, self.y, label_w, f, lc);
            for (c, (text, col, bold)) in r.cells.iter().enumerate().take(n) {
                let font = if *bold { fb } else { f };
                let w = self.c.measure_text(text, font).0;
                self.c.draw_text(text, rights[c] - w, self.y, font, *col);
            }
            self.y += h + self.t.s(3.0);
            self.finish(m);
        }
    }

    /// Small dim note line (wrapped to the column).
    fn note(&mut self, text: &str) {
        let m = self.begin("note");
        self.note_raw(text, self.t.dim.alpha(0.85));
        self.end(m);
    }

    /// "Werte seit 14:05" with a small "Zurücksetzen" on its right.
    fn stats_since(&mut self, m: &MetricsData) {
        let mk = self.begin("note");
        let text = tf("popup.since_app_start", &[("when", &m.sensor_stats.since_text())]);
        self.y += self.t.s(2.0);
        self.pill_line(&text, &t("popup.reset_stats"), Action::ResetStats, 9.0, 9.0);
        self.end(mk);
    }

    fn note_raw(&mut self, text: &str, color: Color) {
        let f = self.font(9.0, FW_NORMAL);
        let lines = self.c.wrap(text, f, self.w);
        self.y += self.t.s(1.0);
        for l in lines {
            let (_, h) = self.c.draw_text(&l, self.x0, self.y, f, color);
            self.y += h + self.t.s(1.0);
        }
        self.y += self.t.s(2.0);
    }

    /// Label and a value that goes to the clipboard on a click (dotted underline, flashes).
    fn copy_row(&mut self, label: &str, value: &str) {
        let m = self.begin(label);
        let f = self.font(11.0, FW_NORMAL);
        let (vw, h) = self.c.measure_text(value, f);
        let vx = self.right() - vw;
        let flash = match &self.copied {
            Some((ct, p)) if ct == value => Some(*p),
            _ => None,
        };
        if let Some(p) = flash {
            let pad = self.t.s(3.0);
            self.c.fill_round_rect(vx - pad, self.y, vw + pad * 2, h, pad as f32, self.t.accent.alpha(0.4 * (1.0 - p)));
        }
        self.clipped(label, self.x0, self.y, vx - self.x0 - self.t.s(8.0), f, self.t.dim);
        self.c.draw_text(value, vx, self.y, f, self.t.minor);
        // dotted underline: it can be clicked
        let uy = self.y + h - self.t.s(1.0).max(1);
        let step = self.t.s(3.0).max(2);
        let mut x = vx;
        while x < vx + vw {
            self.c.fill_rect(x, uy, self.t.s(1.0).max(1), 1, self.t.dim.alpha(0.7));
            x += step;
        }
        let ft = self.font(9.5, FW_NORMAL);
        let tip = if flash.is_some() { t("popup.copied") } else { t("popup.copy") };
        self.hits.push(Hit { x: vx, y: self.y, w: vw, h, action: Action::Copy(value.to_string()) });
        self.tips.push(Tip { x: vx, y: self.y, w: vw, h, font: ft, text: tip });
        self.y += h + self.t.s(3.0);
        self.end(m);
    }

    /// Label and a small pill button on the right.
    fn pill_row(&mut self, label: &str, button: &str, action: Action) {
        let m = self.begin(label);
        self.pill_line(label, button, action, 11.0, 9.5);
        self.end(m);
    }

    /// A dim text with a small button at the right end of the line (sizes in points).
    fn pill_line(&mut self, label: &str, button: &str, action: Action, label_pt: f32, button_pt: f32) {
        let f = self.font(label_pt, FW_NORMAL);
        let fp = self.font(button_pt, FW_SEMIBOLD);
        let h = self.c.measure_text("X", f).1;
        let (bw, bh) = self.c.measure_text(button, fp);
        let px = self.t.s(7.0);
        let pw = bw + px * 2;
        let ph = bh + self.t.s(2.0);
        let x = self.right() - pw;
        let y = self.y + (h - ph) / 2;
        let hovered = self.mouse.is_some_and(|(mx, my)| mx >= x && mx < x + pw && my >= y && my < y + ph);
        self.c.fill_round_rect(x, y, pw, ph, ph as f32 / 2.0, self.t.accent.alpha(if hovered { 0.35 } else { 0.2 }));
        self.c.draw_text(button, x + px, y + (ph - bh) / 2, fp, self.t.text);
        self.clipped(label, self.x0, self.y, x - self.x0 - self.t.s(8.0), f, self.t.dim);
        self.hits.push(Hit { x, y, w: pw, h: ph, action });
        self.y += h + self.t.s(3.0);
    }

    /// A button over the whole column: tinted field, text on the left, a chevron on the right.
    fn button(&mut self, text: &str, action: Action) {
        // a button closes the tinted field above it; in a block the user ordered it stays inside,
        // or rows moved below it would fall out of the field (the same in both passes)
        let ordered = self.block.as_ref().is_some_and(|b| self.order.iter().any(|k| k.len() > b.key.len() && k.starts_with(&b.key) && k[b.key.len()..].starts_with('/')));
        if !ordered {
            self.group_end();
        }
        // the space above goes with the button when it is moved
        let mut m = self.begin(text);
        self.space(6.0);
        if let Some(m) = &mut m {
            m.check_y = self.y;
        }
        self.button_raw(text, action);
        self.end(m);
    }

    fn button_raw(&mut self, text: &str, action: Action) {
        let f = self.font(11.0, FW_NORMAL);
        let th = self.c.measure_text("X", f).1;
        let h = th + self.t.s(12.0);
        let (x, y, w) = (self.x0, self.y, self.w);
        let hovered = self.mouse.is_some_and(|(mx, my)| mx >= x && mx < x + w && my >= y && my < y + h);
        let r = self.t.s(6.0) as f32;
        self.c.fill_round_rect(x, y, w, h, r, self.t.accent.alpha(if hovered { 0.32 } else { 0.2 }));
        self.c.stroke_round_rect_r(x, y, w, h, r, self.t.accent.alpha(0.5));
        let pad = self.t.s(10.0);
        self.c.draw_text(text, x + pad, y + (h - th) / 2, f, self.t.text);
        let chev = "\u{203A}";
        let cw = self.c.measure_text(chev, f).0;
        self.c.draw_text(chev, x + w - pad - cw, y + (h - th) / 2, f, self.t.text);
        self.hits.push(Hit { x, y, w, h, action });
        self.y += h + self.t.s(2.0);
    }
}

#[cfg(test)]
mod tests {
    use super::{arranged, move_item, Band, Layout};

    #[test]
    fn a_double_click_on_a_process_icon_ends_nothing() {
        assert!(!super::meant_to_kill(1000, 1000, 500));
        assert!(!super::meant_to_kill(1000, 1500, 500));
        assert!(super::meant_to_kill(1000, 1501, 500));
        // the message time starts over after 49 days
        assert!(!super::meant_to_kill(i32::MAX, i32::MIN + 100, 500));
        assert!(super::meant_to_kill(i32::MAX, i32::MIN + 900, 500));
        // through the window's own ways: a click, and (customising) a press let go again
        use super::{Action, Hit, Popup};
        let double = unsafe { windows::Win32::UI::Input::KeyboardAndMouse::GetDoubleClickTime() } as i32;
        let pinned = || {
            let mode = crate::backdrop::Mode::Layered;
            let mut p = Popup::in_windows(Default::default(), Default::default(), mode, mode, crate::backdrop::Opacity::from_config(""));
            p.view_h = 100;
            p.toggle_lock(0, crate::metrics::processes::ProcInfo { pid: 7, ..Default::default() });
            p.hits = vec![Hit { x: 0, y: 0, w: 20, h: 20, action: Action::KillProc(7, 1) }];
            let at = p.locks[0].at;
            (p, at)
        };
        let kills = |a: Option<Action>| matches!(a, Some(Action::KillProc(7, 1)));
        let (mut p, at) = pinned();
        // second and third click of a quick row, the third long after the first
        assert!(!kills(p.click_at(5, 5, at + double * 6 / 10)));
        assert!(!kills(p.click_at(5, 5, at + double * 12 / 10)));
        assert!(kills(p.click_at(5, 5, at + double * 3)));
        let (mut p, at) = pinned();
        let mut press = |time: i32| {
            (p.drag, p.drag_press, p.drag_time) = (Some((String::new(), 5)), ((5, 5), false), time);
            p.release_item()
        };
        assert!(!kills(press(at + double / 2)));
        assert!(kills(press(at + double * 3)));
    }

    #[test]
    fn link_speeds_are_rounded() {
        let s = |bps| super::link_speed(bps).replace(',', ".");
        assert_eq!(s(866_700_000), "867 Mbit/s");
        assert_eq!(s(6_500_000), "6.5 Mbit/s");
        assert_eq!(s(100_000_000), "100 Mbit/s");
        assert_eq!(s(2_500_000_000), "2.5 Gbit/s");
    }

    #[test]
    fn the_only_drive_left_shows_although_its_row_was_hidden() {
        use crate::metrics::{disks::PhysicalDisk, MetricsData};
        let of = |keys: &[&str]| MetricsData { disks: keys.iter().map(|k| PhysicalDisk { key: k.to_string(), ..Default::default() }).collect(), ..Default::default() };
        let listed = |m: &MetricsData, off: &[String]| super::disks_listed(m, off, |d| d.key == "A").iter().map(|d| d.key.clone()).collect::<Vec<_>>();
        assert_eq!(listed(&of(&["A", "B"]), &[]), ["B"]);
        assert_eq!(listed(&of(&["A"]), &[]), ["A"]);
        // the other one is off in the settings
        assert_eq!(listed(&of(&["A", "B"]), &["B".to_string()]), ["A"]);
    }

    /// Draws three blocks (the middle one ends with its last row) as `render` does: measured,
    /// then in `order`. The rows of every block in both passes.
    fn blocks(order: &[String]) -> (Vec<Band>, Vec<Band>) {
        let theme = crate::widgets::tests::theme();
        let mut canvas = crate::canvas::Canvas::new();
        canvas.resize(400, 600);
        let (mut icons, mut locks, mut frozen, mut disk_order) = (Default::default(), Vec::new(), None, Vec::new());
        let mut layout: Option<Layout> = None;
        let mut passes = Vec::new();
        for _ in 0..2 {
            let mut ui = super::Ui {
                c: &mut canvas,
                t: &theme,
                w: 340,
                full_w: 400,
                x0: 0,
                group_top: None,
                groups: Vec::new(),
                y: 0,
                hover: None,
                pie: None,
                tips: Vec::new(),
                hits: Vec::new(),
                icons: &mut icons,
                indent: 0,
                locks: &mut locks,
                measuring: layout.is_none(),
                frozen: &mut frozen,
                disk_order: &mut disk_order,
                hold_disks: false,
                mouse: None,
                copied: None,
                kind: "t",
                hidden: &[],
                disk_rows: 0,
                disks_hidden: &[],
                disks_open: false,
                editing: true,
                edit_w: 60,
                scope: String::new(),
                seen: Default::default(),
                depth: 0,
                block: None,
                next_part: None,
                overflow: 0,
                layout: layout.as_ref(),
                order,
                delta: 0,
                scroll: 0,
                kids: Vec::new(),
                root: Vec::new(),
                placed: Vec::new(),
                has_order: true,
            };
            ui.group("a");
            ui.row("a1", "1");
            ui.row("a2", "2");
            ui.section_k("b", "b");
            ui.row("b1", "1");
            ui.group("c");
            ui.row("c1", "1");
            ui.row("c2", "2");
            ui.row("c3", "3");
            ui.close_block();
            let mut top: Vec<Band> = ui.root.iter().map(|r| r.0.clone()).collect();
            top.sort_by_key(|b| b.key.clone());
            let next = Layout::new(&ui.root, order);
            passes.push(top);
            layout = Some(next);
        }
        let shown = passes.pop().unwrap();
        (passes.pop().unwrap(), shown)
    }

    #[test]
    fn a_moved_block_ends_with_its_own_rows() {
        for order in [["t/b", "t/a", "t/c"], ["t/a", "t/c", "t/b"], ["t/c", "t/b", "t/a"]] {
            let (natural, mut shown) = blocks(&keys(&order));
            assert_eq!(natural.iter().map(|b| b.key.as_str()).collect::<Vec<_>>(), ["t/a", "t/b", "t/c"]);
            for (n, s) in natural.iter().zip(&shown) {
                assert_eq!(n.y1 - n.y0, s.y1 - s.y0, "{order:?} {}", n.key);
            }
            shown.sort_by_key(|b| b.y0);
            assert_eq!(shown.iter().map(|b| b.key.as_str()).collect::<Vec<_>>(), order);
            assert!(shown.windows(2).all(|w| w[0].y1 <= w[1].y0), "{shown:?}");
        }
    }

    #[test]
    fn a_volume_over_several_drives_counts_the_hidden_ones() {
        use crate::metrics::{disks::PhysicalDisk, drives::Drive, MetricsData};
        crate::i18n::set_language("en");
        let disk = |i: u32| PhysicalDisk { index: i, key: i.to_string(), letters: vec!["D:".into()], ..Default::default() };
        let m = MetricsData {
            disks: vec![disk(0), disk(1), disk(2)],
            drives: vec![Drive { name: "D:".into(), label: String::new(), kind: "", fs: String::new(), readonly: false, free: 1, total: 2 }],
            ..Default::default()
        };
        // the first drive hidden: the bar is on the second, and it is still over 3 drives
        let cell = |n: usize| super::volume_cells(&m, n, &m.disks[n], &|x| x.key != "0").remove(0);
        assert!(cell(1).frac.is_some() && cell(1).label.contains('3'), "{}", cell(1).label);
        assert!(cell(2).frac.is_none());
        assert_eq!(cell(2).value, crate::i18n::tf("smart.part_of", &[("i", "3"), ("n", "3")]));
    }

    fn keys(v: &[&str]) -> Vec<String> {
        v.iter().map(|s| s.to_string()).collect()
    }

    #[test]
    fn saved_keys_take_their_order_others_stay() {
        // b and d were swapped; c is new and keeps its place
        assert_eq!(arranged(&keys(&["a", "b", "c", "d"]), &keys(&["d", "b"])), [0, 3, 2, 1]);
        assert_eq!(arranged(&keys(&["a", "b"]), &[]), [0, 1]);
    }

    #[test]
    fn moving_puts_the_siblings_last_in_their_new_order() {
        let mut order = keys(&["x", "b", "y"]);
        move_item(&mut order, &keys(&["a", "b", "c"]), 2, 0);
        assert_eq!(order, keys(&["x", "y", "c", "a", "b"]));
        // out of range: nothing happens
        move_item(&mut order, &keys(&["a"]), 0, 3);
        assert_eq!(order.len(), 5);
    }

    #[test]
    fn parts_change_places_and_the_space_between_stays() {
        let b = |k: &str, y0, y1| Band { key: k.into(), y0, y1 };
        // block "s" (10..60): heading 10..20, parts 20..30 and 34..50, tail 50..60
        let root = vec![(b("s", 10, 60), vec![b("p", 20, 30), b("q", 34, 50)], true)];
        let l = Layout::new(&root, &keys(&["q", "p"]));
        // q moves up to 20, the 4-pixel gap follows it, p goes below
        assert_eq!(l.shift_at(34), -14);
        assert_eq!(l.shift_at(20), 20);
        assert_eq!(l.shift_at(30), 6);
        assert_eq!(l.shift_at(12), 0);
        assert_eq!(l.shift_at(55), 0);
        assert_eq!(l.places["p"].1, 1);
        assert_eq!(*l.places["p"].0, keys(&["q", "p"]));
    }

    #[test]
    fn loose_parts_before_the_first_block_stay_among_themselves() {
        let b = |k: &str, y0, y1| Band { key: k.into(), y0, y1 };
        // loose "load" 0..20, then block "s" 30..60: "load" saved below "s" stays above it
        let root = vec![(b("load", 0, 20), vec![], false), (b("s", 30, 60), vec![b("p", 40, 50)], true)];
        let l = Layout::new(&root, &keys(&["s", "load"]));
        assert_eq!((l.shift_at(5), l.shift_at(35)), (0, 0));
        assert_eq!(*l.places["load"].0, keys(&["load"]));
        // a block with all its parts hidden ("t" 0..10) still is one: not moved before "load"
        let root = vec![(b("load", 20, 40), vec![], false), (b("t", 50, 60), vec![], true), (b("s", 70, 90), vec![b("p", 75, 85)], true)];
        let l = Layout::new(&root, &keys(&["t", "s", "load"]));
        assert_eq!(l.shift_at(25), 0);
        assert_eq!(*l.places["load"].0, keys(&["load"]));
    }
}
