//! What the drives and the statistics window share: a resizable window that draws one page on
//! a canvas, scrolls it with the wheel and its scroll bar, is as tall as the page and has the
//! text size of the statistics (its width follows that size while it is open).

use crate::canvas::Canvas;
use crate::util::{pcwstr, wide};
use windows::Win32::Foundation::{HINSTANCE, HWND, RECT};
use windows::Win32::Graphics::Gdi::{GetMonitorInfoW, InvalidateRect, MonitorFromWindow, MONITORINFO, MONITOR_DEFAULTTONEAREST};
use windows::Win32::UI::WindowsAndMessaging::*;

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
        Some(Self { hwnd, canvas: Some(Canvas::new()), visible: false, scroll: 0, content_h: 0, fit: Default::default(), bar: Default::default(), mouse: None, zoom: 1.0, size, min })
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
            let placed = crate::util::place_saved(self.hwnd, saved, self.min.0 * dpi / 96, self.min.1 * dpi / 96);
            if !placed {
                let _ = SetWindowPos(self.hwnd, None, x, y, w, h, SWP_NOZORDER | SWP_NOACTIVATE);
            }
            self.fit.opened(placed);
        }
        self.zoom = zoom;
        true
    }

    /// Shown and brought to the front.
    pub fn front(&mut self) {
        unsafe {
            let _ = ShowWindow(self.hwnd, if IsIconic(self.hwnd).as_bool() { SW_RESTORE } else { SW_SHOWNORMAL });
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
        let s = self.dpi() as f32 / 96.0 * zoom;
        unsafe {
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
        self.fit.refit();
    }

    pub fn hide(&mut self) {
        unsafe {
            let _ = ShowWindow(self.hwnd, SW_HIDE);
        }
        self.visible = false;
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
    fn over_control(&self, x: i32, y: i32) -> bool;
    fn hide(&mut self);
}
