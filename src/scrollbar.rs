//! Slim scroll bar in the Windows 11 manner for the windows Gimbo Stats draws itself (settings,
//! data statistics, drives, popups): shown only when the page is taller than the window, a thin
//! thumb that widens under the mouse; dragging the thumb scrolls, a click on the track pages.

use crate::canvas::{Canvas, Color};
use windows::Win32::Foundation::RECT;

/// Pixels a wheel `delta` scrolls (120 per notch, 48 DIP each; touchpads send many small ones).
pub fn wheel_px(delta: i32, dpi: u32) -> i32 {
    (delta as f32 * 48.0 * dpi as f32 / 96.0 / 120.0).round() as i32
}

#[derive(Default)]
pub struct ScrollBar {
    /// where the bar is (window coords) when the page needs one
    track: Option<RECT>,
    /// thumb top and height within the window
    thumb: (i32, i32),
    /// the most the page can scroll
    max: i32,
    /// dragging the thumb: mouse y and scroll at the start
    drag: Option<(i32, i32)>,
    hover: bool,
}

impl ScrollBar {
    /// Lay the bar out for a page of `content` pixels in a view of `view` pixels (top `top`,
    /// right edge `right`), scrolled by `scroll`, and draw it. `s` = pixels per DIP, `text` =
    /// the window's text colour, `mouse` = pointer in window coords.
    #[allow(clippy::too_many_arguments)]
    pub fn draw(&mut self, c: &mut Canvas, s: f32, text: Color, right: i32, top: i32, view: i32, content: i32, scroll: i32, mouse: Option<(i32, i32)>) {
        let max = (content - view).max(0);
        self.max = max;
        if max == 0 || view <= 0 {
            self.track = None;
            self.drag = None;
            self.hover = false;
            return;
        }
        let d = |v: f32| (v * s).round() as i32;
        let margin = d(4.0);
        let (t0, t1) = (top + margin, top + view - margin);
        let len = (t1 - t0).max(1);
        let th = ((len as f32 * view as f32 / content as f32) as i32).max(d(28.0)).min(len);
        let ty = t0 + ((len - th) as f32 * scroll.clamp(0, max) as f32 / max as f32).round() as i32;
        let zone = d(14.0);
        self.track = Some(RECT { left: right - zone, top: t0, right, bottom: t1 });
        self.thumb = (ty, th);
        self.hover = mouse.is_some_and(|(x, y)| x >= right - zone && x < right && y >= t0 && y < t1);
        let wide = self.hover || self.drag.is_some();
        let w = if wide { d(6.0) } else { d(3.0) };
        let x = right - d(4.0) - w;
        if wide {
            // the track shows under the mouse, like the system bars
            c.fill_round_rect(x - d(1.0), t0, w + d(2.0), len, (w + d(2.0)) as f32 / 2.0, text.alpha(0.06));
        }
        let a = if self.drag.is_some() { 0.6 } else if wide { 0.5 } else { 0.32 };
        c.fill_round_rect(x, ty, w, th, w as f32 / 2.0, text.alpha(a));
    }

    /// The bar is under (x, y).
    pub fn over(&self, x: i32, y: i32) -> bool {
        self.track.is_some_and(|r| x >= r.left && x < r.right && y >= r.top && y < r.bottom)
    }

    /// Button down: on the thumb a drag starts, on the track the page moves by a view's height
    /// (`page`). True when the bar took the click (the window then captures the mouse).
    pub fn press(&mut self, x: i32, y: i32, scroll: &mut i32, page: i32) -> bool {
        if !self.over(x, y) {
            return false;
        }
        let (ty, th) = self.thumb;
        if y < ty {
            *scroll = (*scroll - page).max(0);
        } else if y >= ty + th {
            *scroll = (*scroll + page).min(self.max);
        } else {
            self.drag = Some((y, *scroll));
        }
        true
    }

    /// Mouse moved while the thumb is held: the new scroll (None when not dragging).
    pub fn drag_to(&self, y: i32) -> Option<i32> {
        let (y0, s0) = self.drag?;
        let r = self.track?;
        let free = ((r.bottom - r.top) - self.thumb.1).max(1);
        Some((s0 + ((y - y0) as f32 * self.max as f32 / free as f32).round() as i32).clamp(0, self.max))
    }

    pub fn dragging(&self) -> bool {
        self.drag.is_some()
    }

    /// Button up or capture lost; true when a drag ended.
    pub fn release(&mut self) -> bool {
        self.drag.take().is_some()
    }
}
