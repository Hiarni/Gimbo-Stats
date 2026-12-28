//! What the drives, the statistics and the temperature window share: a resizable window that draws one page on
//! a canvas, scrolls it with the wheel and its scroll bar, is as tall as the page and has the
//! text size of the statistics (its width follows that size).

use crate::canvas::{Canvas, Color, FontSpec, FW_NORMAL, FW_SEMIBOLD};
use crate::util::{pcwstr, wide};
use crate::widgets::Theme;
use windows::Win32::Foundation::{HINSTANCE, HWND, RECT};
use windows::Win32::Graphics::Gdi::{BeginPaint, EndPaint, GetMonitorInfoW, InvalidateRect, MonitorFromWindow, MONITORINFO, MONITOR_DEFAULTTONEAREST, PAINTSTRUCT};
use windows::Win32::UI::WindowsAndMessaging::*;

/// Text size both windows are laid out for, in percent: WM_GETMINMAXINFO also comes while the
/// app is busy resizing one, and must not ask it.
static ZOOM: std::sync::atomic::AtomicI32 = std::sync::atomic::AtomicI32::new(100);

fn percent(zoom: f32) -> i32 {
    (zoom * 100.0).round() as i32
}

/// The smallest size in DIP for the text size in use: `min` holds text up to 115 % (the
/// default), larger text needs more width.
pub fn min_dip(min: (i32, i32)) -> (i32, i32) {
    min_at(min, ZOOM.load(std::sync::atomic::Ordering::Relaxed))
}

fn min_at(min: (i32, i32), percent: i32) -> (i32, i32) {
    (min.0 * percent.max(115) / 115, min.1)
}

/// The place saved by `place` with the width the text size `percent` needs now, around its
/// middle; saved without a text size (3.7.0 and older) it stays.
fn rescaled(saved: &[i32], percent: i32) -> Vec<i32> {
    match *saved {
        [x, y, w, h, was, ..] if was > 0 && was != percent => {
            let now = (w as f32 * percent as f32 / was as f32) as i32;
            vec![x.saturating_sub(now.saturating_sub(w) / 2), y, now, h]
        }
        _ => saved.to_vec(),
    }
}

pub struct PageWin {
    pub hwnd: HWND,
    pub canvas: Option<Canvas>,
    pub visible: bool,
    pub scroll: i32,
    pub content_h: i32,
    /// the height follows the page
    pub fit: crate::util::AutoHeight,
    pub bar: crate::scrollbar::ScrollBar,
    pub mouse: Option<(i32, i32)>,
    /// text size the window was laid out for
    zoom: f32,
    /// text size its normal width belongs to (changed while maximized, that width is still the
    /// old one)
    width_zoom: f32,
    /// size when it first opens and smallest size (DIP)
    size: (f32, f32),
    pub min: (i32, i32),
}

impl PageWin {
    pub fn new(hinstance: HINSTANCE, class: &str, title: &str, size: (f32, f32), min: (i32, i32)) -> Option<Self> {
        let (cls, title) = (wide(class), wide(title));
        let hwnd = unsafe {
            CreateWindowExW(
                WINDOW_EX_STYLE(0),
                pcwstr(&cls),
                pcwstr(&title),
                WS_OVERLAPPED | WS_CAPTION | WS_SYSMENU | WS_MINIMIZEBOX | WS_MAXIMIZEBOX | WS_THICKFRAME,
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
        Some(Self { hwnd, canvas: Some(Canvas::new()), visible: false, scroll: 0, content_h: 0, fit: Default::default(), bar: Default::default(), mouse: None, zoom: 1.0, width_zoom: 1.0, size, min })
    }

    pub fn dpi(&self) -> u32 {
        crate::util::dpi_for_window(self.hwnd).unwrap_or(96)
    }

    /// Title and title bar; a hidden window is placed where the user left it (`saved`), else
    /// centred. True when it opens now: the caller lays the page out before `front` shows it,
    /// so it appears at the height of its page at once.
    pub fn open(&mut self, title: &str, light: bool, zoom: f32, saved: &[i32]) -> bool {
        let dpi = self.dpi() as i32;
        let s = dpi as f32 / 96.0 * zoom;
        unsafe {
            let title = wide(title);
            let _ = SetWindowTextW(self.hwnd, pcwstr(&title));
            crate::util::title_bar(self.hwnd, light);
            if self.visible {
                return false;
            }
            let mut work = RECT::default();
            let _ = SystemParametersInfoW(SPI_GETWORKAREA, 0, Some(&mut work as *mut _ as *mut _), SYSTEM_PARAMETERS_INFO_UPDATE_FLAGS(0));
            let w = ((self.size.0 * s) as i32).min(work.right - work.left);
            let h = ((self.size.1 * s) as i32).min(work.bottom - work.top);
            let x = work.left + (work.right - work.left - w) / 2;
            let y = work.top + (work.bottom - work.top - h) / 2;
            ZOOM.store(percent(zoom), std::sync::atomic::Ordering::Relaxed);
            let place = rescaled(saved, percent(zoom));
            let placed = crate::util::place_saved(self.hwnd, &place, min_dip(self.min));
            if !placed {
                let _ = SetWindowPos(self.hwnd, None, x, y, w, h, SWP_NOZORDER | SWP_NOACTIVATE);
            }
            self.fit.opened(placed);
            if placed && place.get(2) > saved.get(2) {
                self.fit.grow();
            }
        }
        self.zoom = zoom;
        self.width_zoom = zoom;
        true
    }

    pub fn front(&mut self) {
        unsafe {
            // (an open maximized window stays maximized; one closed maximized was just placed at
            // its normal size and opens normal, as SW_SHOWNORMAL makes it)
            let keep = IsWindowVisible(self.hwnd).as_bool() && IsZoomed(self.hwnd).as_bool();
            let cmd = if IsIconic(self.hwnd).as_bool() { SW_RESTORE } else if keep { SW_SHOW } else { SW_SHOWNORMAL };
            let _ = ShowWindow(self.hwnd, cmd);
            let _ = SetForegroundWindow(self.hwnd);
            let _ = InvalidateRect(self.hwnd, None, false);
        }
        self.visible = true;
    }

    /// The text size changed while the window is open: its width follows, around its own middle
    /// on its own monitor, and the height is fitted to the page again on this paint.
    pub fn follow_zoom(&mut self, zoom: f32) {
        if !self.visible || (zoom - self.zoom).abs() <= 0.001 {
            return;
        }
        ZOOM.store(percent(zoom), std::sync::atomic::Ordering::Relaxed);
        let s = self.dpi() as f32 / 96.0 * zoom;
        unsafe {
            if IsZoomed(self.hwnd).as_bool() {
                // maximized: it keeps the screen; the page is laid out again for the new size
                self.zoom = zoom;
                self.fit.refit();
                return;
            }
            let mut win = RECT::default();
            let _ = GetWindowRect(self.hwnd, &mut win);
            let mut mi = MONITORINFO { cbSize: std::mem::size_of::<MONITORINFO>() as u32, ..Default::default() };
            let _ = GetMonitorInfoW(MonitorFromWindow(self.hwnd, MONITOR_DEFAULTTONEAREST), &mut mi);
            let work = mi.rcWork;
            let w = ((self.size.0 * s) as i32).min(work.right - work.left);
            let x = ((win.left + win.right) / 2 - w / 2).clamp(work.left, (work.right - w).max(work.left));
            let _ = SetWindowPos(self.hwnd, None, x, win.top, w, win.bottom - win.top, SWP_NOZORDER | SWP_NOACTIVATE);
        }
        self.zoom = zoom;
        self.width_zoom = zoom;
        self.fit.refit();
    }

    /// WM_SIZING: the user drags the frame.
    pub fn user_sized(&mut self) {
        self.width_zoom = self.zoom;
        self.fit.user_sized();
    }

    /// Where the window is, to be saved: x, y, width, height in pixels, and its text size in
    /// percent (changed while it is closed, the width follows when it opens).
    pub fn place(&self) -> Vec<i32> {
        let mut r = crate::util::window_rect(self.hwnd);
        if r.len() == 4 {
            r.push(percent(self.width_zoom));
        }
        r
    }

    /// Open and not minimized: something the user can look at.
    pub fn shown(&self) -> bool {
        self.visible && !unsafe { IsIconic(self.hwnd) }.as_bool()
    }

    pub fn hide(&mut self) {
        unsafe {
            let _ = ShowWindow(self.hwnd, SW_HIDE);
        }
        self.visible = false;
        // opened again, it must not show the old hover or a scroll thumb still held
        self.mouse = None;
        self.bar.release();
    }

    pub fn invalidate(&self) {
        if self.visible {
            unsafe {
                let _ = InvalidateRect(self.hwnd, None, false);
            }
        }
    }

    pub fn wheel(&mut self, delta: i32) {
        self.scroll = (self.scroll - crate::scrollbar::wheel_px(delta, self.dpi())).max(0);
        self.invalidate();
    }

    pub fn key(&mut self, vk: u16) {
        if let Some(s) = key_scroll(self.hwnd, self.scroll, vk) {
            self.scroll = s;
            self.invalidate();
        }
    }

    pub fn page_step(&self) -> i32 {
        page_step(self.hwnd)
    }

    /// Start laying the page out: the canvas at the window's size on the background, the theme
    /// at the window's text size `zoom`, the scroll kept within the page. None while the canvas
    /// is out (a paint inside a paint).
    pub fn begin(&mut self, base: &Theme, zoom: f32) -> Option<Frame> {
        crate::util::title_bar(self.hwnd, base.light);
        self.follow_zoom(zoom);
        let mut rc = RECT::default();
        unsafe {
            let _ = GetClientRect(self.hwnd, &mut rc);
        }
        let (w, h) = ((rc.right - rc.left).max(1), (rc.bottom - rc.top).max(1));
        let mut th = base.clone();
        th.scale = self.dpi() as f32 / 96.0 * zoom;
        let mut canvas = self.canvas.take()?;
        canvas.resize(w, h);
        let pal = Palette::new(th.light);
        canvas.fill_rect(0, 0, w, h, pal.bg);
        let pad = th.s(24.0);
        self.scroll = self.scroll.min((self.content_h + pad - h).max(0));
        Some(Frame { canvas, th, pal, w, h, pad })
    }

    /// End it: the page ends at `end`; the window becomes as tall as the page (plus the bottom
    /// margin), no taller than the work area (the resize paints again); `present` = paint it
    /// into the window (WM_PAINT), else it was only measured.
    pub fn finish(&mut self, mut f: Frame, end: i32, present: bool) {
        self.content_h = end;
        self.fit.apply(self.hwnd, end + f.pad, f.h);
        if present {
            unsafe {
                let mut ps = PAINTSTRUCT::default();
                let hdc = BeginPaint(self.hwnd, &mut ps);
                f.canvas.paint_dc(hdc);
                let _ = EndPaint(self.hwnd, &ps);
                // it grew in this paint (text size raised): the strip it gained is painted too.
                // (its WM_SIZE came while the app was busy painting and could not ask for that)
                let mut rc = RECT::default();
                let _ = GetClientRect(self.hwnd, &mut rc);
                if (rc.bottom - rc.top).max(1) != f.h {
                    let _ = InvalidateRect(self.hwnd, None, false);
                }
            }
        }
        self.canvas = Some(f.canvas);
    }
}

/// A page being laid out (`PageWin::begin`): size, margin, theme and colours of this paint.
pub struct Frame {
    pub canvas: Canvas,
    pub th: Theme,
    pub pal: Palette,
    pub w: i32,
    pub h: i32,
    pub pad: i32,
}

/// Colours of the settings, drive and statistics windows, close to the Windows 11 Settings app.
pub struct Palette {
    pub bg: Color,
    /// the navigation column of the settings
    pub nav: Color,
    pub card: Color,
    pub border: Color,
    pub control: Color,
}

impl Palette {
    pub fn new(light: bool) -> Self {
        if light {
            Palette { bg: Color::rgb(0xF3, 0xF3, 0xF3), nav: Color::rgb(0xEE, 0xEE, 0xEE), card: Color::rgb(0xFF, 0xFF, 0xFF), border: Color::rgba(0, 0, 0, 22), control: Color::rgba(0, 0, 0, 14) }
        } else {
            Palette { bg: Color::rgb(0x20, 0x20, 0x20), nav: Color::rgb(0x1B, 0x1B, 0x1B), card: Color::rgb(0x2B, 0x2B, 0x2B), border: Color::rgba(255, 255, 255, 14), control: Color::rgba(255, 255, 255, 18) }
        }
    }
}


pub fn rect_has(r: &RECT, x: i32, y: i32) -> bool {
    x >= r.left && x < r.right && y >= r.top && y < r.bottom
}

/// Text font of both pages; small print (10 DIP and less) also grows with the small print size.
pub fn font(t: &Theme, dip: f32, weight: i32) -> FontSpec {
    FontSpec { px: t.s(t.small(dip, 10.25)), weight }
}

/// A card of both pages.
pub fn card(c: &mut Canvas, t: &Theme, pal: &Palette, x: i32, y: i32, w: i32, h: i32) {
    let r = t.s(7.0) as f32;
    c.fill_round_rect(x, y, w, h, r, pal.card);
    c.stroke_round_rect_r(x, y, w, h, r, pal.border);
}

fn over(mouse: Option<(i32, i32)>, r: &RECT) -> bool {
    mouse.is_some_and(|(x, y)| rect_has(r, x, y))
}

/// Tabs side by side, their right end at `right`; the area of each. `selected`: none stands out.
pub fn tabs(c: &mut Canvas, t: &Theme, pal: &Palette, mouse: Option<(i32, i32)>, right: i32, y: i32, labels: &[String], selected: Option<usize>) -> Vec<RECT> {
    let f = font(t, 12.0, FW_NORMAL);
    let pad = t.s(12.0);
    let h = t.s(30.0);
    let widths: Vec<i32> = labels.iter().map(|l| c.measure_text(l, f).0 + pad * 2).collect();
    let total: i32 = widths.iter().sum();
    let mut x = right - total;
    let rad = t.s(5.0) as f32;
    c.fill_round_rect(x, y, total, h, rad, pal.control);
    let mut out = Vec::new();
    for (i, label) in labels.iter().enumerate() {
        let r = RECT { left: x, top: y, right: x + widths[i], bottom: y + h };
        let on = selected == Some(i);
        if on {
            c.fill_round_rect(x + 2, y + 2, widths[i] - 4, h - 4, rad - 1.0, t.accent);
        } else if over(mouse, &r) {
            c.fill_round_rect(x + 2, y + 2, widths[i] - 4, h - 4, rad - 1.0, t.text.alpha(0.1));
        }
        let (tw, th) = c.measure_text(label, f);
        c.draw_text(label, x + (widths[i] - tw) / 2, y + (h - th) / 2, f, if on { Color::rgb(255, 255, 255) } else { t.text });
        out.push(r);
        x += widths[i];
    }
    out
}

/// "‹ ›" through the periods, right-aligned at `right` and centred on a line of `line_h` at `y`:
/// their height and the area of each that leads somewhere (`can`: back, forward).
pub fn nav(c: &mut Canvas, t: &Theme, pal: &Palette, mouse: Option<(i32, i32)>, right: i32, y: i32, line_h: i32, can: (bool, bool)) -> (i32, [Option<RECT>; 2]) {
    let f = font(t, 14.0, FW_SEMIBOLD);
    let (w, h) = (t.s(28.0), t.s(24.0));
    let top = y + (line_h - h) / 2;
    let one = |c: &mut Canvas, i: i32, sym: &str, ok: bool| {
        let x = right - (2 - i) * (w + t.s(4.0));
        let r = RECT { left: x, top, right: x + w, bottom: top + h };
        c.fill_round_rect(x, top, w, h, t.s(5.0) as f32, if ok && over(mouse, &r) { t.text.alpha(0.14) } else { pal.control });
        let (sw, sh) = c.measure_text(sym, f);
        c.draw_text(sym, x + (w - sw) / 2, top + (h - sh) / 2, f, if ok { t.text } else { t.dim.alpha(0.5) });
        ok.then_some(r)
    };
    (h, [one(c, 0, "\u{2039}", can.0), one(c, 1, "\u{203A}", can.1)])
}

/// A push button at (x, y), at least `w` wide; `danger` tints it red. Returns its area.
pub fn button(c: &mut Canvas, t: &Theme, pal: &Palette, mouse: Option<(i32, i32)>, x: i32, y: i32, w: i32, label: &str, danger: bool) -> RECT {
    let f = font(t, 12.0, FW_NORMAL);
    let (tw, th) = c.measure_text(label, f);
    let h = t.s(32.0);
    let w = w.max(tw + t.s(28.0));
    let r = RECT { left: x, top: y, right: x + w, bottom: y + h };
    let rad = t.s(5.0) as f32;
    let hov = over(mouse, &r);
    let red = Color::rgb(0xE5, 0x48, 0x48);
    let (bg, col) = if danger { (red.alpha(if hov { 0.30 } else { 0.18 }), if t.light { Color::rgb(0xB0, 0x20, 0x20) } else { Color::rgb(0xFF, 0x8A, 0x8A) }) } else { (if hov { t.text.alpha(0.14) } else { pal.control }, t.text) };
    c.fill_round_rect(x, y, w, h, rad, bg);
    c.stroke_round_rect_r(x, y, w, h, rad, if danger { red.alpha(0.5) } else { pal.border });
    c.draw_text(label, x + (w - tw) / 2, y + (h - th) / 2, f, col);
    r
}

/// A click on the scroll track moves the page by most of the window's height.
pub fn page_step(hwnd: HWND) -> i32 {
    let mut rc = RECT::default();
    unsafe {
        let _ = GetClientRect(hwnd, &mut rc);
    }
    ((rc.bottom - rc.top) as f32 * 0.85) as i32
}

/// The scroll position after Page up/down, Home, End or an arrow key (render caps it at the
/// end); None for other keys.
pub fn key_scroll(hwnd: HWND, scroll: i32, vk: u16) -> Option<i32> {
    use windows::Win32::UI::Input::KeyboardAndMouse::*;
    let line = crate::scrollbar::wheel_px(120, crate::util::dpi_for_window(hwnd).unwrap_or(96));
    let s = match VIRTUAL_KEY(vk) {
        VK_NEXT => scroll + page_step(hwnd),
        VK_PRIOR => scroll - page_step(hwnd),
        VK_DOWN => scroll + line,
        VK_UP => scroll - line,
        VK_HOME => 0,
        VK_END => i32::MAX / 2,
        _ => return None,
    };
    Some(s.max(0))
}

/// A window built on `PageWin`, for the window messages both handle alike.
pub trait Page {
    /// Smallest size in DIP the user can drag the window to.
    const MIN: (i32, i32);
    fn page(&mut self) -> &mut PageWin;
    fn mouse_move(&mut self, x: i32, y: i32);
    fn mouse_leave(&mut self);
    /// button up or capture lost
    fn release(&mut self);
    /// Capture taken away mid-drag (Alt+Tab, a message box): what the drag would choose is
    /// dropped; the button-up's `release` came before it otherwise.
    fn cancel(&mut self) {
        self.release()
    }
    fn over_control(&self, x: i32, y: i32) -> bool;
    fn hide(&mut self) {
        self.page().hide()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_saved_window_follows_the_text_size() {
        // closed at 115 %, opened at 200 %: wider around its middle
        assert_eq!(rescaled(&[500, 100, 1150, 700, 115], 200), vec![75, 100, 2000, 700]);
        assert_eq!(rescaled(&[500, 100, 1150, 700, 115], 115), vec![500, 100, 1150, 700, 115]);
        // from an older version, or nothing saved
        assert_eq!(rescaled(&[500, 100, 1150, 700], 200), vec![500, 100, 1150, 700]);
        assert!(rescaled(&[], 200).is_empty());
    }

    #[test]
    fn large_text_needs_a_wider_window() {
        assert_eq!(min_at((760, 440), 80), (760, 440));
        assert_eq!(min_at((760, 440), 115), (760, 440));
        assert_eq!(min_at((760, 440), 200), (1321, 440));
    }
}
