//! Premultiplied BGRA framebuffer with simple primitives, DirectWrite text (GDI as a fallback),
//! and presentation through UpdateLayeredWindow (per-pixel alpha).

use crate::util::{pcwstr, wide};
use std::collections::HashMap;
use windows::Win32::Foundation::{COLORREF, HWND, POINT, RECT, SIZE};
use windows::Win32::Graphics::Gdi::*;
use windows::Win32::UI::WindowsAndMessaging::{ULW_ALPHA, UpdateLayeredWindow};

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Color {
    pub r: u8,
    pub g: u8,
    pub b: u8,
    pub a: u8,
}

impl Color {
    pub const fn rgb(r: u8, g: u8, b: u8) -> Self {
        Self { r, g, b, a: 255 }
    }
    pub const fn rgba(r: u8, g: u8, b: u8, a: u8) -> Self {
        Self { r, g, b, a }
    }
    pub fn alpha(self, a: f32) -> Self {
        Self { a: (self.a as f32 * a.clamp(0.0, 1.0)).round() as u8, ..self }
    }
    /// `t` of the way from `self` to `other` (alpha included).
    pub fn mix(self, other: Color, t: f32) -> Color {
        let t = t.clamp(0.0, 1.0);
        let m = |a: u8, b: u8| (a as f32 + (b as f32 - a as f32) * t).round() as u8;
        Color { r: m(self.r, other.r), g: m(self.g, other.g), b: m(self.b, other.b), a: m(self.a, other.a) }
    }
    /// "#RRGGBB" (alpha left out).
    pub fn hex(self) -> String {
        format!("#{:02X}{:02X}{:02X}", self.r, self.g, self.b)
    }

    pub fn from_hex(s: &str) -> Option<Self> {
        let s = s.trim().trim_start_matches('#');
        if s.len() != 6 && s.len() != 8 {
            return None;
        }
        let v = u32::from_str_radix(s, 16).ok()?;
        if s.len() == 6 {
            Some(Self::rgb((v >> 16) as u8, (v >> 8) as u8, v as u8))
        } else {
            Some(Self::rgba((v >> 24) as u8, (v >> 16) as u8, (v >> 8) as u8, v as u8))
        }
    }
}

pub const WHITE: Color = Color::rgb(255, 255, 255);
pub const GREEN: Color = Color::rgb(0x4C, 0xAF, 0x50);
pub const YELLOW: Color = Color::rgb(0xFF, 0xC1, 0x07);
pub const ORANGE: Color = Color::rgb(0xFF, 0x98, 0x00);
pub const RED: Color = Color::rgb(0xF4, 0x43, 0x36);
/// The two warning levels of the windows: "warm / high" and "critical".
pub const WARM: Color = Color::rgb(0xE8, 0xA3, 0x3A);
pub const CRIT: Color = Color::rgb(0xE5, 0x4B, 0x4B);

/// A value in `base` until `warm`, then the warm colour, from `crit` on the critical one.
pub fn level_color(v: f32, warm: f32, crit: f32, base: Color) -> Color {
    if v >= crit {
        CRIT
    } else if v >= warm {
        WARM
    } else {
        base
    }
}

/// The colour at `v` on a ramp of (value, colour) stops in rising order: the first colour
/// below the first stop, the last above the last, blended in between.
pub fn ramp(v: f32, stops: &[(f32, Color)]) -> Color {
    let Some(&(first_v, first)) = stops.first() else { return WHITE };
    if v <= first_v {
        return first;
    }
    for w in stops.windows(2) {
        let ((a, ca), (b, cb)) = (w[0], w[1]);
        if v <= b {
            return ca.mix(cb, if b > a { (v - a) / (b - a) } else { 1.0 });
        }
    }
    stops[stops.len() - 1].1
}

/// Colour for a 0..1 utilisation value: `base` up to 0.5, then flowing to yellow at 0.6,
/// orange at 0.75 and red at 0.9.
pub fn usage_color(v: f32, base: Color) -> Color {
    ramp(v, &[(0.5, base), (0.6, YELLOW), (0.75, ORANGE), (0.9, RED)])
}

pub use crate::dwtext::FontSpec;
use std::cell::RefCell;

thread_local! {
    /// One DirectWrite engine (and glyph cache) for every canvas of the UI thread; None when
    /// DirectWrite is unavailable, then each canvas falls back to GDI.
    static DW: RefCell<Option<crate::dwtext::TextEngine>> = RefCell::new(crate::dwtext::TextEngine::new());
    /// Font family of the GDI fallback (Font setting, empty = Segoe UI).
    static GDI_FAMILY: RefCell<String> = const { RefCell::new(String::new()) };
}

/// Use `name` for all text of this thread (empty = the default). Returns false when the family
/// is not installed and the default is used instead.
pub fn set_font_family(name: &str) -> bool {
    GDI_FAMILY.with(|f| *f.borrow_mut() = name.to_string());
    DW.with(|e| e.borrow_mut().as_mut().map(|e| e.set_family(name))).unwrap_or(true)
}

/// Whether a font family is installed (DirectWrite; assumed true when it is unavailable).
pub fn font_installed(name: &str) -> bool {
    DW.with(|e| e.borrow().as_ref().map(|e| e.has_family(name))).unwrap_or(true)
}

pub const FW_NORMAL: i32 = 400;
pub const FW_SEMIBOLD: i32 = 600;

pub struct Canvas {
    pub w: i32,
    pub h: i32,
    /// premultiplied BGRA
    px: Vec<u32>,
    text: TextRenderer,
    dib: Option<Dib>,
    /// coverage -> alpha table of the last text colour (rebuilt only when the colour changes)
    lut: Option<((u8, u8, u8), Box<[f32; 256]>)>,
    /// columns text may ink while `draw_text_between` runs (left inclusive, right exclusive)
    text_clip: Option<(i32, i32)>,
}

impl Canvas {
    pub fn new() -> Self {
        Self { w: 0, h: 0, px: Vec::new(), text: TextRenderer::new(), dib: None, lut: None, text_clip: None }
    }

    pub fn resize(&mut self, w: i32, h: i32) {
        let w = w.max(1);
        let h = h.max(1);
        if w != self.w || h != self.h {
            self.w = w;
            self.h = h;
            self.px = vec![0; (w * h) as usize];
            self.dib = None;
        }
    }

    pub fn clear(&mut self) {
        self.px.iter_mut().for_each(|p| *p = 0);
    }

    /// The pixels as a 32-bit BMP (premultiplied BGRA, alpha kept), for debugging.
    pub fn save_bmp(&self, path: &std::path::Path) -> std::io::Result<()> {
        let mut out = Vec::with_capacity(54 + self.px.len() * 4);
        let size = (self.px.len() * 4) as u32;
        out.extend_from_slice(b"BM");
        out.extend_from_slice(&(54 + size).to_le_bytes());
        out.extend_from_slice(&0u32.to_le_bytes());
        out.extend_from_slice(&54u32.to_le_bytes());
        out.extend_from_slice(&40u32.to_le_bytes());
        out.extend_from_slice(&self.w.to_le_bytes());
        out.extend_from_slice(&(-self.h).to_le_bytes());
        out.extend_from_slice(&1u16.to_le_bytes());
        out.extend_from_slice(&32u16.to_le_bytes());
        out.extend_from_slice(&0u32.to_le_bytes());
        out.extend_from_slice(&size.to_le_bytes());
        out.extend_from_slice(&[0u8; 16]);
        for p in &self.px {
            out.extend_from_slice(&p.to_le_bytes());
        }
        std::fs::write(path, out)
    }

    #[inline]
    fn blend_px(&mut self, x: i32, y: i32, c: Color, coverage: f32) {
        if x < 0 || y < 0 || x >= self.w || y >= self.h {
            return;
        }
        let a = (c.a as f32 / 255.0) * coverage;
        if a <= 0.0 {
            return;
        }
        let idx = (y * self.w + x) as usize;
        if a >= 1.0 {
            self.px[idx] = 0xFF00_0000 | (c.r as u32) << 16 | (c.g as u32) << 8 | c.b as u32;
            return;
        }
        let d = self.px[idx];
        let db = (d & 0xFF) as f32;
        let dg = ((d >> 8) & 0xFF) as f32;
        let dr = ((d >> 16) & 0xFF) as f32;
        let da = ((d >> 24) & 0xFF) as f32;
        let inv = 1.0 - a;
        let nb = c.b as f32 * a + db * inv;
        let ng = c.g as f32 * a + dg * inv;
        let nr = c.r as f32 * a + dr * inv;
        let na = 255.0 * a + da * inv;
        self.px[idx] = (na.round() as u32) << 24
            | (nr.round() as u32) << 16
            | (ng.round() as u32) << 8
            | (nb.round() as u32);
    }

    /// Make rows y0..y1 transparent again (what was drawn there is gone).
    pub fn clear_rows(&mut self, y0: i32, y1: i32) {
        let (a, b) = (y0.clamp(0, self.h) as usize, y1.clamp(0, self.h) as usize);
        let w = self.w as usize;
        if a < b {
            self.px[a * w..b * w].iter_mut().for_each(|p| *p = 0);
        }
    }

    /// Fade what is drawn in a rectangle to `f` (0..1) of its opacity.
    pub fn fade_rect(&mut self, x: i32, y: i32, w: i32, h: i32, f: f32) {
        let k = (f.clamp(0.0, 1.0) * 256.0) as u32;
        for yy in y.max(0)..(y + h).min(self.h) {
            for xx in x.max(0)..(x + w).min(self.w) {
                let p = &mut self.px[(yy * self.w + xx) as usize];
                // premultiplied: every channel scales alike
                let ch = |s: u32| (((*p >> s) & 0xFF) * k >> 8) << s;
                *p = ch(24) | ch(16) | ch(8) | ch(0);
            }
        }
    }

    pub fn fill_rect(&mut self, x: i32, y: i32, w: i32, h: i32, c: Color) {
        for yy in y.max(0)..(y + h).min(self.h) {
            for xx in x.max(0)..(x + w).min(self.w) {
                self.blend_px(xx, yy, c, 1.0);
            }
        }
    }

    /// Fill a bar growing up from `bottom` (exclusive) with fractional height:
    /// the top-most partial pixel row gets partial coverage.
    pub fn fill_bar(&mut self, x: i32, bottom: i32, w: i32, h: f32, c: Color) {
        if h <= 0.0 {
            return;
        }
        let full = h.floor() as i32;
        let frac = h - full as f32;
        self.fill_rect(x, bottom - full, w, full, c);
        if frac > 0.02 {
            let yy = bottom - full - 1;
            for xx in x.max(0)..(x + w).min(self.w) {
                self.blend_px(xx, yy, c, frac);
            }
        }
    }

    pub fn fill_circle(&mut self, cx: f32, cy: f32, r: f32, c: Color) {
        let x0 = (cx - r - 1.0).floor() as i32;
        let x1 = (cx + r + 1.0).ceil() as i32;
        let y0 = (cy - r - 1.0).floor() as i32;
        let y1 = (cy + r + 1.0).ceil() as i32;
        for y in y0..=y1 {
            for x in x0..=x1 {
                let dx = x as f32 + 0.5 - cx;
                let dy = y as f32 + 0.5 - cy;
                let d = (dx * dx + dy * dy).sqrt();
                let cov = (r - d + 0.5).clamp(0.0, 1.0);
                if cov > 0.0 {
                    self.blend_px(x, y, c, cov);
                }
            }
        }
    }

    /// Antialiased line over a fill that fades towards the baseline. `values` are 0..1, newest at
    /// the right edge, resampled like `line_chart`; at the baseline a fifth of `fill` is left.
    /// With `down` the chart hangs from the top edge (the lower half of a mirrored chart).
    pub fn area_chart(&mut self, x: i32, y: i32, w: i32, h: i32, values: &[f32], line: Color, fill: Color, line_w: f32, down: bool) {
        if w <= 1 || h <= 0 || values.is_empty() {
            return;
        }
        let pts = chart_points(x, y, w, h, values, down);
        if pts.is_empty() {
            return;
        }
        // the fade belongs to the chart, not the column: strong at the far edge, faint at the baseline
        let hf = h.max(1) as f32;
        for &(px, py) in &pts {
            let col = (px - 0.5).round() as i32;
            let (from, to) = if down { (y, py.ceil() as i32) } else { (py.floor() as i32, y + h) };
            for yy in from.max(y)..to.min(y + h) {
                let (top, bot) = (yy as f32, yy as f32 + 1.0);
                // part of the pixel on the filled side of the line
                let cov = if down { (py - top).clamp(0.0, 1.0) } else { (bot - py).clamp(0.0, 1.0) };
                // 0 at the far edge, 1 at the baseline
                let depth = if down { (y as f32 + hf - bot) / hf } else { (top - y as f32) / hf };
                let fade = 1.0 - 0.85 * depth.clamp(0.0, 1.0);
                if cov > 0.0 {
                    self.blend_px(col, yy, fill, cov * fade);
                }
            }
        }
        // a soft glow under the line, then the line
        self.polyline(&pts, line.alpha(0.22), line_w * 3.2, x, x + w, y, y + h);
        self.polyline(&pts, line, line_w, x, x + w, y, y + h);
    }

    /// Antialiased arc of a ring: centre (cx, cy), radius `r` to the middle of the stroke,
    /// `width` thick, from `start` over `sweep` radians (0 at 12 o'clock, clockwise) with round
    /// ends; a sweep of a full turn or more is a closed ring.
    pub fn stroke_arc(&mut self, cx: f32, cy: f32, r: f32, width: f32, start: f32, sweep: f32, c: Color) {
        let tau = std::f32::consts::PI * 2.0;
        if sweep <= 0.0 || r <= 0.0 || width <= 0.0 {
            return;
        }
        let hw = width / 2.0;
        let full = sweep >= tau;
        let end = start + sweep;
        let cap = |a: f32| (cx + r * a.sin(), cy - r * a.cos());
        let (c0, c1) = (cap(start), cap(end));
        let reach = r + hw + 1.0;
        for y in (cy - reach).floor() as i32..=(cy + reach).ceil() as i32 {
            for x in (cx - reach).floor() as i32..=(cx + reach).ceil() as i32 {
                let (dx, dy) = (x as f32 + 0.5 - cx, y as f32 + 0.5 - cy);
                let along = ((dx * dx + dy * dy).sqrt() - r).abs();
                let dist = if full {
                    along
                } else {
                    let mut a = dx.atan2(-dy);
                    if a < start {
                        a += tau;
                    }
                    if a <= end {
                        along
                    } else {
                        let d0 = (x as f32 + 0.5 - c0.0).hypot(y as f32 + 0.5 - c0.1);
                        let d1 = (x as f32 + 0.5 - c1.0).hypot(y as f32 + 0.5 - c1.1);
                        d0.min(d1)
                    }
                };
                let cov = (hw + 0.5 - dist).clamp(0.0, 1.0);
                if cov > 0.0 {
                    self.blend_px(x, y, c, cov);
                }
            }
        }
    }

    /// Mirrored chart for a pair of rates: `up` grows upwards from the middle, `down` downwards,
    /// each half scaled to its own maximum (at least `floor`).
    pub fn mirror_chart(&mut self, x: i32, y: i32, w: i32, h: i32, up: &[f32], down: &[f32], cu: Color, cd: Color, floor: f32, line_w: f32) {
        let mid = h / 2;
        let norm = |v: &[f32]| -> Vec<f32> {
            let max = v.iter().cloned().fold(floor, f32::max);
            v.iter().map(|x| x / max).collect()
        };
        self.area_chart(x, y, w, mid, &norm(up), cu, cu.alpha(0.45), line_w, false);
        self.area_chart(x, y + h - mid, w, mid, &norm(down), cd, cd.alpha(0.45), line_w, true);
    }

    /// Antialiased polyline through `pts` (pixel-centre x, y), clipped to columns `x0..x1` and
    /// rows `y0..y1` (the chart's own area: the glow under the line stays off its frame): each
    /// pixel takes its distance to the nearest segment, so joints are not drawn twice.
    #[allow(clippy::too_many_arguments)]
    fn polyline(&mut self, pts: &[(f32, f32)], c: Color, width: f32, x0: i32, x1: i32, y0: i32, y1: i32) {
        let hw = width / 2.0;
        let one;
        let pts = match pts {
            [] => return,
            // a single sample: a dot one pixel wide, clipped like the rest
            [(px, py)] => {
                one = [(px - 0.5, *py), (px + 0.5, *py)];
                &one[..]
            }
            _ => pts,
        };
        let x_min = ((pts[0].0 - hw - 1.0).floor() as i32).max(x0);
        let x_max = ((pts[pts.len() - 1].0 + hw + 1.0).ceil() as i32).min(x1 - 1);
        let mut seg = 0usize;
        for xx in x_min..=x_max {
            let cx = xx as f32 + 0.5;
            // segments that can reach this column
            while seg + 1 < pts.len() - 1 && pts[seg + 1].0 < cx - hw - 1.0 {
                seg += 1;
            }
            let mut lo = f32::MAX;
            let mut hi = f32::MIN;
            let mut k = seg;
            while k + 1 < pts.len() && pts[k].0 <= cx + hw + 1.0 {
                lo = lo.min(pts[k].1.min(pts[k + 1].1));
                hi = hi.max(pts[k].1.max(pts[k + 1].1));
                k += 1;
            }
            if lo > hi {
                continue;
            }
            for yy in ((lo - hw - 1.0).floor() as i32).max(y0)..=((hi + hw + 1.0).ceil() as i32).min(y1 - 1) {
                let cy = yy as f32 + 0.5;
                let mut d = f32::MAX;
                let mut k = seg;
                while k + 1 < pts.len() && pts[k].0 <= cx + hw + 1.0 {
                    let (ax, ay) = pts[k];
                    let (bx, by) = pts[k + 1];
                    let (dx, dy) = (bx - ax, by - ay);
                    let len2 = dx * dx + dy * dy;
                    let t = if len2 > 0.0 { (((cx - ax) * dx + (cy - ay) * dy) / len2).clamp(0.0, 1.0) } else { 0.0 };
                    let (qx, qy) = (ax + dx * t - cx, ay + dy * t - cy);
                    d = d.min((qx * qx + qy * qy).sqrt());
                    k += 1;
                }
                let cov = (hw + 0.5 - d).clamp(0.0, 1.0);
                if cov > 0.0 {
                    self.blend_px(xx, yy, c, cov);
                }
            }
        }
    }

    /// Pie slice: angles in radians, 0 at 12 o'clock, clockwise; `start <= end`, end - start <= 2π.
    pub fn fill_pie(&mut self, cx: f32, cy: f32, r: f32, start: f32, end: f32, c: Color) {
        let x0 = (cx - r - 1.0).floor() as i32;
        let x1 = (cx + r + 1.0).ceil() as i32;
        let y0 = (cy - r - 1.0).floor() as i32;
        let y1 = (cy + r + 1.0).ceil() as i32;
        let tau = std::f32::consts::PI * 2.0;
        for y in y0..=y1 {
            for x in x0..=x1 {
                // 2x2 supersampling keeps the radial edges smooth
                let mut cov = 0.0;
                for (sx, sy) in [(0.25, 0.25), (0.75, 0.25), (0.25, 0.75), (0.75, 0.75)] {
                    let dx = x as f32 + sx - cx;
                    let dy = y as f32 + sy - cy;
                    let d = (dx * dx + dy * dy).sqrt();
                    if d > r {
                        continue;
                    }
                    let mut a = dx.atan2(-dy);
                    if a < 0.0 {
                        a += tau;
                    }
                    if a >= start && a < end {
                        cov += 0.25;
                    }
                }
                if cov > 0.0 {
                    self.blend_px(x, y, c, cov);
                }
            }
        }
    }

    /// Antialiased filled rounded rectangle.
    pub fn fill_round_rect(&mut self, x: i32, y: i32, w: i32, h: i32, r: f32, c: Color) {
        let r = r.min(w as f32 / 2.0).min(h as f32 / 2.0).max(0.0);
        for yy in y.max(0)..(y + h).min(self.h) {
            if straight_row(yy, y, h, r) {
                // between the corners every pixel of the row is inside
                for xx in x.max(0)..(x + w).min(self.w) {
                    self.blend_px(xx, yy, c, 1.0);
                }
                continue;
            }
            for xx in x.max(0)..(x + w).min(self.w) {
                let cov = round_rect_coverage(xx, yy, x, y, w, h, r);
                if cov > 0.0 {
                    self.blend_px(xx, yy, c, cov);
                }
            }
        }
    }

    /// Soft drop shadow of a rounded rectangle fading out over `blur` px; only painted outside
    /// the rectangle itself, so a translucent card drawn on top is not darkened.
    pub fn fill_shadow(&mut self, x: i32, y: i32, w: i32, h: i32, r: f32, blur: f32, dy: i32, c: Color) {
        let r = r.min(w as f32 / 2.0).min(h as f32 / 2.0).max(0.0);
        let (cx, cy) = (x as f32 + w as f32 / 2.0, (y + dy) as f32 + h as f32 / 2.0);
        let (hx, hy) = (w as f32 / 2.0 - r, h as f32 / 2.0 - r);
        let b = blur.ceil() as i32;
        let (sx0, sx1) = straight_cols(x, w, r);
        for yy in (y + dy - b).max(0)..(y + dy + h + b).min(self.h) {
            // the part of this row that lies fully inside the rectangle (no shadow there)
            let skip = if yy < y || yy >= y + h {
                (1, 0)
            } else if straight_row(yy, y, h, r) {
                (x, x + w - 1)
            } else {
                (sx0, sx1)
            };
            for xx in (x - b).max(0)..(x + w + b).min(self.w) {
                if xx >= skip.0 && xx <= skip.1 {
                    continue;
                }
                let qx = (xx as f32 + 0.5 - cx).abs() - hx;
                let qy = (yy as f32 + 0.5 - cy).abs() - hy;
                let d = (qx.max(0.0).hypot(qy.max(0.0)) + qx.max(qy).min(0.0) - r).max(0.0);
                let f = (1.0 - d / blur).clamp(0.0, 1.0);
                let cov = f * f * (1.0 - round_rect_coverage(xx, yy, x, y, w, h, r));
                if cov > 0.0 {
                    self.blend_px(xx, yy, c, cov);
                }
            }
        }
    }

    /// Antialiased 1px rounded outline.
    pub fn stroke_round_rect_r(&mut self, x: i32, y: i32, w: i32, h: i32, r: f32, c: Color) {
        let r = r.min(w as f32 / 2.0).min(h as f32 / 2.0).max(0.0);
        for yy in y.max(0)..(y + h).min(self.h) {
            // rows between the corners (and away from the top and bottom edge): only the left
            // and right edge pixels differ between the outer and the inner rectangle
            let edges_only = yy > y && yy < y + h - 1 && straight_row(yy, y, h, r) && straight_row(yy, y + 1, h - 2, (r - 1.0).max(0.0));
            for xx in x.max(0)..(x + w).min(self.w) {
                if edges_only && xx > x && xx < x + w - 1 {
                    continue;
                }
                let outer = round_rect_coverage(xx, yy, x, y, w, h, r);
                let inner = round_rect_coverage(xx, yy, x + 1, y + 1, w - 2, h - 2, (r - 1.0).max(0.0));
                let cov = (outer - inner).clamp(0.0, 1.0);
                if cov > 0.0 {
                    self.blend_px(xx, yy, c, cov);
                }
            }
        }
    }

    /// Composite another (premultiplied) canvas onto this one at (x, y).
    pub fn blit(&mut self, src: &Canvas, x: i32, y: i32) {
        for sy in 0..src.h {
            let dy = y + sy;
            if dy < 0 || dy >= self.h {
                continue;
            }
            for sx in 0..src.w {
                let dx = x + sx;
                if dx < 0 || dx >= self.w {
                    continue;
                }
                let s = src.px[(sy * src.w + sx) as usize];
                let sa = (s >> 24) & 0xFF;
                if sa == 0 {
                    continue;
                }
                let idx = (dy * self.w + dx) as usize;
                let d = self.px[idx];
                let inv = 255 - sa;
                let ch = |shift: u32| ((s >> shift) & 0xFF) + ((d >> shift) & 0xFF) * inv / 255;
                self.px[idx] = ch(24).min(255) << 24 | ch(16).min(255) << 16 | ch(8).min(255) << 8 | ch(0).min(255);
            }
        }
    }

    /// Draw premultiplied BGRA pixels (`sw` x `sh`) scaled to `w` x `h` at (x, y): bilinear when
    /// shrinking or growing a little, which is what 32 px icons drawn at 24 px need.
    pub fn draw_image(&mut self, src: &[u32], sw: i32, sh: i32, x: i32, y: i32, w: i32, h: i32) {
        if sw <= 0 || sh <= 0 || w <= 0 || h <= 0 || src.len() < (sw * sh) as usize {
            return;
        }
        for dy in 0..h {
            let ty = y + dy;
            if ty < 0 || ty >= self.h {
                continue;
            }
            let fy = ((dy as f32 + 0.5) * sh as f32 / h as f32 - 0.5).clamp(0.0, (sh - 1) as f32);
            let y0 = fy.floor() as i32;
            let y1 = (y0 + 1).min(sh - 1);
            let wy = fy - y0 as f32;
            for dx in 0..w {
                let tx = x + dx;
                if tx < 0 || tx >= self.w {
                    continue;
                }
                let fx = ((dx as f32 + 0.5) * sw as f32 / w as f32 - 0.5).clamp(0.0, (sw - 1) as f32);
                let x0 = fx.floor() as i32;
                let x1 = (x0 + 1).min(sw - 1);
                let wx = fx - x0 as f32;
                let sample = |shift: u32| -> f32 {
                    let p = |xx: i32, yy: i32| ((src[(yy * sw + xx) as usize] >> shift) & 0xFF) as f32;
                    let top = p(x0, y0) * (1.0 - wx) + p(x1, y0) * wx;
                    let bot = p(x0, y1) * (1.0 - wx) + p(x1, y1) * wx;
                    top * (1.0 - wy) + bot * wy
                };
                let sa = sample(24);
                if sa <= 0.5 {
                    continue;
                }
                let (sr, sg, sb) = (sample(16), sample(8), sample(0));
                let idx = (ty * self.w + tx) as usize;
                let d = self.px[idx];
                let inv = 1.0 - sa / 255.0;
                let ch = |s: f32, shift: u32| (s + ((d >> shift) & 0xFF) as f32 * inv).round().min(255.0) as u32;
                self.px[idx] = ch(sa, 24) << 24 | ch(sr, 16) << 16 | ch(sg, 8) << 8 | ch(sb, 0);
            }
        }
    }

    /// Antialiased straight line of `width` px between two points.
    pub fn draw_line(&mut self, x0: f32, y0: f32, x1: f32, y1: f32, width: f32, c: Color) {
        let hw = width / 2.0;
        let (dx, dy) = (x1 - x0, y1 - y0);
        let len2 = dx * dx + dy * dy;
        let minx = (x0.min(x1) - hw - 1.0).floor() as i32;
        let maxx = (x0.max(x1) + hw + 1.0).ceil() as i32;
        let miny = (y0.min(y1) - hw - 1.0).floor() as i32;
        let maxy = (y0.max(y1) + hw + 1.0).ceil() as i32;
        for y in miny..=maxy {
            for x in minx..=maxx {
                let (px, py) = (x as f32 + 0.5, y as f32 + 0.5);
                let t = if len2 > 0.0 { (((px - x0) * dx + (py - y0) * dy) / len2).clamp(0.0, 1.0) } else { 0.0 };
                let (cx, cy) = (x0 + dx * t, y0 + dy * t);
                let d = ((px - cx) * (px - cx) + (py - cy) * (py - cy)).sqrt();
                let cov = (hw + 0.5 - d).clamp(0.0, 1.0);
                if cov > 0.0 {
                    self.blend_px(x, y, c, cov);
                }
            }
        }
    }

    /// Fill a w x h area pixel by pixel: `f(fx, fy)` with fx, fy in 0..1 gives the colour, or
    /// None to leave a pixel (rounded corners, a circle). Colour pickers.
    pub fn fill_with(&mut self, x: i32, y: i32, w: i32, h: i32, f: impl Fn(f32, f32) -> Option<Color>) {
        for py in y.max(0)..(y + h).min(self.h) {
            for px in x.max(0)..(x + w).min(self.w) {
                let fx = (px - x) as f32 / (w - 1).max(1) as f32;
                let fy = (py - y) as f32 / (h - 1).max(1) as f32;
                if let Some(c) = f(fx, fy) {
                    self.blend_px(px, py, c, 1.0);
                }
            }
        }
    }

    /// Draw text at (x, y), inked only between the columns `left` and `right` (a text field
    /// scrolled sideways).
    pub fn draw_text_between(&mut self, text: &str, x: i32, y: i32, font: FontSpec, c: Color, left: i32, right: i32) -> (i32, i32) {
        self.text_clip = Some((left, right));
        let r = self.draw_text(text, x, y, font, c);
        self.text_clip = None;
        r
    }

    /// Draw text truncated with an ellipsis to fit `max_w`.
    pub fn draw_text_clipped(&mut self, text: &str, x: i32, y: i32, max_w: i32, font: FontSpec, c: Color) -> (i32, i32) {
        // nothing fits: no text, but a line's height, or the lines after it move up onto it
        let empty = |c: &mut Self| (0, c.measure_text("X", font).1);
        if max_w <= 0 {
            return empty(self);
        }
        if self.measure_text(text, font).0 <= max_w {
            return self.draw_text(text, x, y, font, c);
        }
        // the longest prefix (in characters, at least one) that fits with the ellipsis: a
        // binary search, so a long name costs a handful of measurements, not one per character
        let ends: Vec<usize> = text.char_indices().map(|(i, _)| i).skip(1).collect();
        let clip = |n: usize| format!("{}\u{2026}", text[..ends[n - 1]].trim_end());
        let (mut lo, mut hi) = (0usize, ends.len());
        while lo < hi {
            let mid = (lo + hi).div_ceil(2);
            if self.measure_text(&clip(mid), font).0 <= max_w {
                lo = mid;
            } else {
                hi = mid - 1;
            }
        }
        if lo == 0 {
            return empty(self);
        }
        let s = clip(lo);
        self.draw_text(&s, x, y, font, c)
    }

    /// Rows that carry the ink of `text` (top, bottom), relative to the top of its line box; None
    /// without DirectWrite. Two stacked lines are spaced by this, not by the line box, which
    /// includes room for accents and descenders the digits never use.
    pub fn ink_rows(&mut self, text: &str, font: FontSpec) -> Option<(i32, i32)> {
        let (_, mask) = DW.with(|e| e.borrow_mut().as_mut().map(|e| e.measure_render(text, font)))?;
        let m = mask?;
        let inked = |gy: i32| (0..m.mw).any(|gx| m.cov[(gy * m.mw + gx) as usize] > 64);
        let first = (0..m.mh).find(|gy| inked(*gy))?;
        let last = (0..m.mh).rev().find(|gy| inked(*gy))?;
        Some((m.y0 + first, m.y0 + last + 1))
    }

    /// `text` word-wrapped to `max_w` pixels, a line break starting a new line; a word longer
    /// than the width gets a line of its own.
    pub fn wrap(&mut self, text: &str, font: FontSpec, max_w: i32) -> Vec<String> {
        let mut lines = Vec::new();
        for para in text.split('\n') {
            let mut line = String::new();
            for word in para.split(' ') {
                // a path too long for one line is broken after a folder
                let long = word.contains('\\') && self.measure_text(word, font).0 > max_w;
                let parts: Vec<&str> = if long { word.split_inclusive('\\').collect() } else { vec![word] };
                let mut gap = " ";
                for part in parts {
                    let cand = if line.is_empty() { part.to_string() } else { format!("{line}{gap}{part}") };
                    if line.is_empty() || self.measure_text(&cand, font).0 <= max_w {
                        line = cand;
                    } else {
                        lines.push(std::mem::replace(&mut line, part.to_string()));
                    }
                    gap = "";
                }
            }
            lines.push(line);
        }
        lines
    }

    pub fn measure_text(&mut self, text: &str, font: FontSpec) -> (i32, i32) {
        if let Some(m) = DW.with(|e| e.borrow_mut().as_mut().map(|e| e.measure(text, font))) {
            return m;
        }
        self.text.measure(text, font)
    }

    /// Draw text with its top-left corner at (x, y). Returns the layout size (advance width,
    /// line height), the same as `measure_text`.
    pub fn draw_text(&mut self, text: &str, x: i32, y: i32, font: FontSpec, c: Color) -> (i32, i32) {
        let dw = DW.with(|e| e.borrow_mut().as_mut().map(|e| e.measure_render(text, font)));
        if let Some((size, mask)) = dw {
            if let Some(m) = mask {
                // coverage -> alpha the way Direct2D shades grayscale text (contrast + gamma)
                let key = (c.r, c.g, c.b);
                if self.lut.as_ref().map(|l| l.0) != Some(key) {
                    let mut lut = Box::new([0f32; 256]);
                    for (i, v) in lut.iter_mut().enumerate() {
                        *v = crate::dwtext::text_alpha(i as f32 / 255.0, c.r, c.g, c.b);
                    }
                    self.lut = Some((key, lut));
                }
                let lut = self.lut.take().map(|l| l.1).unwrap_or_else(|| Box::new([0f32; 256]));
                let (cl, cr) = self.text_clip.unwrap_or((i32::MIN, i32::MAX));
                for gy in 0..m.mh {
                    for gx in 0..m.mw {
                        let cov = m.cov[(gy * m.mw + gx) as usize];
                        let px = x + m.x0 + gx;
                        if cov > 0 && px >= cl && px < cr {
                            self.blend_px(x + m.x0 + gx, y + m.y0 + gy, c, lut[cov as usize]);
                        }
                    }
                }
                self.lut = Some((key, lut));
            }
            return size;
        }
        let Some(g) = self.text.render(text, font) else { return (0, 0) };
        let (cl, cr) = self.text_clip.unwrap_or((i32::MIN, i32::MAX));
        for gy in 0..g.h {
            for gx in 0..g.w {
                let cov = g.cov[(gy * g.w + gx) as usize] as f32 / 255.0;
                if cov > 0.0 && x + gx >= cl && x + gx < cr {
                    self.blend_px(x + gx, y + gy, c, cov);
                }
            }
        }
        (g.w, g.h)
    }

    /// Push the framebuffer to a layered window (keeps the window position).
    pub fn present(&mut self, hwnd: HWND) -> windows::core::Result<()> {
        self.present_impl(hwnd, None, 255)
    }

    /// Push the framebuffer to a top-level layered window and move it to screen (x, y).
    pub fn present_at(&mut self, hwnd: HWND, x: i32, y: i32) -> windows::core::Result<()> {
        self.present_impl(hwnd, Some(POINT { x, y }), 255)
    }

    /// `present_at` with the whole window faded to `alpha` (255 = opaque), for animations.
    pub fn present_at_alpha(&mut self, hwnd: HWND, x: i32, y: i32, alpha: u8) -> windows::core::Result<()> {
        self.present_impl(hwnd, Some(POINT { x, y }), alpha)
    }

    /// Copy the framebuffer, alpha included, onto a window DC (a non-layered window whose
    /// client area DWM composites with that alpha over a backdrop).
    pub fn paint_dc(&mut self, hdc: HDC) {
        if self.dib.as_ref().map(|d| d.w != self.w || d.h != self.h).unwrap_or(true) {
            match Dib::new(self.w, self.h) {
                Ok(d) => self.dib = Some(d),
                Err(_) => return,
            }
        }
        let dib = self.dib.as_mut().unwrap();
        dib.copy_from(&self.px);
        unsafe {
            let _ = BitBlt(hdc, 0, 0, self.w, self.h, dib.hdc, 0, 0, SRCCOPY);
        }
    }

    fn present_impl(&mut self, hwnd: HWND, dst: Option<POINT>, alpha: u8) -> windows::core::Result<()> {
        if self.dib.as_ref().map(|d| d.w != self.w || d.h != self.h).unwrap_or(true) {
            self.dib = Some(Dib::new(self.w, self.h)?);
        }
        let dib = self.dib.as_mut().unwrap();
        dib.copy_from(&self.px);
        let size = SIZE { cx: self.w, cy: self.h };
        let src = POINT { x: 0, y: 0 };
        // AC_SRC_OVER = 0, AC_SRC_ALPHA = 1
        let blend = BLENDFUNCTION { BlendOp: 0, BlendFlags: 0, SourceConstantAlpha: alpha, AlphaFormat: 1 };
        unsafe {
            UpdateLayeredWindow(
                hwnd,
                None,
                dst.as_ref().map(|p| p as *const POINT),
                Some(&size),
                dib.hdc,
                Some(&src),
                COLORREF(0),
                Some(&blend),
                ULW_ALPHA,
            )
        }
    }
}

/// Points of a chart: one per column, at the column centre, newest at the right edge. Fewer
/// samples than columns are stretched across the width (linear interpolation); more are cut to
/// the last `w`. y is the line's height for the value (from the bottom, or from the top `down`).
fn chart_points(x: i32, y: i32, w: i32, h: i32, values: &[f32], down: bool) -> Vec<(f32, f32)> {
    let n = values.len();
    let col_y = |v: f32| {
        let v = v.clamp(0.0, 1.0) * h as f32;
        if down { y as f32 + v } else { (y + h) as f32 - v }
    };
    if n >= 2 && (n as i32) < w {
        return (0..w)
            .map(|i| {
                let pos = i as f32 * (n - 1) as f32 / (w - 1).max(1) as f32;
                let a = pos.floor() as usize;
                let b = (a + 1).min(n - 1);
                let t = pos - a as f32;
                ((x + i) as f32 + 0.5, col_y(values[a] * (1.0 - t) + values[b] * t))
            })
            .collect();
    }
    let take = n.min(w as usize);
    let x0 = x + w - take as i32;
    values[n - take..].iter().enumerate().map(|(i, v)| ((x0 + i as i32) as f32 + 0.5, col_y(*v))).collect()
}

/// Pixel coverage (0..1) of a rounded rectangle, evaluated at the pixel centre with a 1px-wide AA ramp.
/// Row `py` of a rounded rectangle lies between its corner bands: every pixel of the row
/// that is inside horizontally has coverage 1 (see `round_rect_coverage`).
fn straight_row(py: i32, y: i32, h: i32, r: f32) -> bool {
    let cy = py as f32 + 0.5;
    h > 0 && cy >= y as f32 + r && cy <= (y + h) as f32 - r
}

/// The columns of a rounded rectangle between its corner bands (inclusive; empty when
/// first > last): inside the rectangle vertically they have coverage 1.
fn straight_cols(x: i32, w: i32, r: f32) -> (i32, i32) {
    ((x as f32 + r - 0.5).ceil() as i32, ((x + w) as f32 - r - 0.5).floor() as i32)
}

fn round_rect_coverage(px: i32, py: i32, x: i32, y: i32, w: i32, h: i32, r: f32) -> f32 {
    if w <= 0 || h <= 0 {
        return 0.0;
    }
    let cx = px as f32 + 0.5;
    let cy = py as f32 + 0.5;
    let left = x as f32;
    let top = y as f32;
    let right = (x + w) as f32;
    let bottom = (y + h) as f32;
    if cx < left || cx > right || cy < top || cy > bottom {
        return 0.0;
    }
    // distance to the nearest corner circle centre, only matters inside the corner squares
    let qx = if cx < left + r { left + r } else if cx > right - r { right - r } else { cx };
    let qy = if cy < top + r { top + r } else if cy > bottom - r { bottom - r } else { cy };
    let dx = cx - qx;
    let dy = cy - qy;
    if dx == 0.0 || dy == 0.0 {
        return 1.0;
    }
    let d = (dx * dx + dy * dy).sqrt();
    (r - d + 0.5).clamp(0.0, 1.0)
}

/// A 32bpp top-down DIB section selected into a memory DC.
struct Dib {
    w: i32,
    h: i32,
    hdc: HDC,
    hbm: HBITMAP,
    old: HGDIOBJ,
    bits: *mut u32,
}

impl Dib {
    fn new(w: i32, h: i32) -> windows::core::Result<Self> {
        unsafe {
            let hdc = CreateCompatibleDC(None);
            if hdc.is_invalid() {
                return Err(windows::core::Error::from_win32());
            }
            let bmi = BITMAPINFO {
                bmiHeader: BITMAPINFOHEADER {
                    biSize: std::mem::size_of::<BITMAPINFOHEADER>() as u32,
                    biWidth: w,
                    biHeight: -h,
                    biPlanes: 1,
                    biBitCount: 32,
                    biCompression: BI_RGB.0,
                    ..Default::default()
                },
                ..Default::default()
            };
            let mut bits: *mut core::ffi::c_void = std::ptr::null_mut();
            let hbm = match CreateDIBSection(hdc, &bmi, DIB_RGB_COLORS, &mut bits, None, 0) {
                Ok(h) if !bits.is_null() => h,
                Ok(h) => {
                    let _ = DeleteObject(h);
                    let _ = DeleteDC(hdc);
                    return Err(windows::Win32::Foundation::E_OUTOFMEMORY.into());
                }
                Err(e) => {
                    let _ = DeleteDC(hdc);
                    return Err(e);
                }
            };
            let old = SelectObject(hdc, hbm);
            Ok(Self { w, h, hdc, hbm, old, bits: bits as *mut u32 })
        }
    }
    fn copy_from(&mut self, px: &[u32]) {
        unsafe {
            std::ptr::copy_nonoverlapping(px.as_ptr(), self.bits, ((self.w * self.h) as usize).min(px.len()));
        }
    }
}

impl Drop for Dib {
    fn drop(&mut self) {
        unsafe {
            SelectObject(self.hdc, self.old);
            let _ = DeleteObject(self.hbm);
            let _ = DeleteDC(self.hdc);
        }
    }
}

struct Glyphs {
    w: i32,
    h: i32,
    cov: Vec<u8>,
}

/// Renders text through GDI (grayscale antialiasing) into a coverage mask.
struct TextRenderer {
    hdc: HDC,
    fonts: HashMap<(FontSpec, String), HFONT>,
}

impl TextRenderer {
    fn new() -> Self {
        Self { hdc: unsafe { CreateCompatibleDC(None) }, fonts: HashMap::new() }
    }

    fn font(&mut self, spec: FontSpec) -> HFONT {
        let family = GDI_FAMILY.with(|f| f.borrow().clone());
        *self.fonts.entry((spec, family.clone())).or_insert_with(|| unsafe {
            let face = wide(if family.is_empty() { "Segoe UI" } else { &family });
            CreateFontW(
                -spec.px,
                0,
                0,
                0,
                spec.weight,
                0,
                0,
                0,
                DEFAULT_CHARSET.0 as u32,
                OUT_TT_PRECIS.0 as u32,
                CLIP_DEFAULT_PRECIS.0 as u32,
                // Segoe UI's gasp table forbids grayscale AA at small sizes (text came out jagged);
                // ClearType is allowed at every size, and we average its RGB coverage below.
                CLEARTYPE_QUALITY.0 as u32,
                (DEFAULT_PITCH.0 | FF_DONTCARE.0) as u32,
                pcwstr(&face),
            )
        })
    }

    fn measure(&mut self, text: &str, spec: FontSpec) -> (i32, i32) {
        let font = self.font(spec);
        let t: Vec<u16> = text.encode_utf16().collect();
        let mut sz = SIZE::default();
        unsafe {
            let old = SelectObject(self.hdc, font);
            let _ = GetTextExtentPoint32W(self.hdc, &t, &mut sz);
            SelectObject(self.hdc, old);
        }
        (sz.cx, sz.cy)
    }

    fn render(&mut self, text: &str, spec: FontSpec) -> Option<Glyphs> {
        let (w, h) = self.measure(text, spec);
        if w <= 0 || h <= 0 {
            return None;
        }
        let font = self.font(spec);
        let dib = Dib::new(w, h).ok()?;
        let mut t: Vec<u16> = text.encode_utf16().collect();
        unsafe {
            std::ptr::write_bytes(dib.bits, 0, (w * h) as usize);
            let old = SelectObject(dib.hdc, font);
            SetTextColor(dib.hdc, COLORREF(0x00FF_FFFF));
            SetBkMode(dib.hdc, TRANSPARENT);
            let mut rc = RECT { left: 0, top: 0, right: w, bottom: h };
            DrawTextW(dib.hdc, &mut t, &mut rc, DT_LEFT | DT_TOP | DT_SINGLELINE | DT_NOPREFIX);
            SelectObject(dib.hdc, old);
            let src = std::slice::from_raw_parts(dib.bits, (w * h) as usize);
            let cov = src
                .iter()
                .map(|p| {
                    let b = *p & 0xFF;
                    let g = (*p >> 8) & 0xFF;
                    let r = (*p >> 16) & 0xFF;
                    ((r + g + b) / 3) as u8
                })
                .collect();
            Some(Glyphs { w, h, cov })
        }
    }
}

impl Drop for TextRenderer {
    fn drop(&mut self) {
        unsafe {
            for (_, f) in self.fonts.drain() {
                let _ = DeleteObject(f);
            }
            let _ = DeleteDC(self.hdc);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_path_too_long_for_a_line_is_broken_after_a_folder() {
        let mut c = Canvas::new();
        let font = FontSpec { px: 12, weight: FW_NORMAL };
        let text = r"No access to C:\Users\somebody\AppData\Local\Temp\another\folder\still\deeper now";
        let lines = c.wrap(text, font, 160);
        assert!(lines.len() > 2 && lines.iter().all(|l| c.measure_text(l, font).0 <= 160), "{lines:?}");
        assert!(lines[1].ends_with('\\'), "{lines:?}");
        // one that fits stays whole
        let whole = c.measure_text(r"C:\Users\me", font).0;
        assert_eq!(c.wrap(r"at C:\Users\me", font, whole), ["at", r"C:\Users\me"]);
    }

    #[test]
    fn colours_flow_through_the_old_thresholds() {
        let base = Color::rgb(10, 20, 30);
        assert_eq!(usage_color(0.3, base), base);
        assert_eq!(usage_color(0.5, base), base);
        assert_eq!(usage_color(0.6, base), YELLOW);
        assert_eq!(usage_color(0.75, base), ORANGE);
        assert_eq!(usage_color(0.9, base), RED);
        assert_eq!(usage_color(1.0, base), RED);
        // half way from yellow to orange
        assert_eq!(usage_color(0.675, base), YELLOW.mix(ORANGE, 0.5));
        assert_ne!(usage_color(0.55, base), base);
        assert_ne!(usage_color(0.55, base), YELLOW);
    }

    fn painted(c: &Canvas, x: i32, y: i32) -> bool {
        (c.px[(y * c.w + x) as usize] >> 24) & 0xFF > 128
    }

    #[test]
    fn rings_and_arcs() {
        let tau = std::f32::consts::PI * 2.0;
        let mut c = Canvas::new();
        c.resize(40, 40);
        c.clear();
        c.stroke_arc(20.0, 20.0, 12.0, 4.0, 0.0, tau, WHITE);
        for (x, y) in [(20, 7), (32, 20), (20, 32), (7, 20)] {
            assert!(painted(&c, x, y), "ring at {x},{y}");
        }
        assert!(!painted(&c, 20, 20), "the middle stays empty");
        // a quarter from 12 o'clock clockwise reaches 3 o'clock only
        c.clear();
        c.stroke_arc(20.0, 20.0, 12.0, 4.0, 0.0, tau / 4.0, WHITE);
        assert!(painted(&c, 20, 7));
        assert!(painted(&c, 28, 11), "half way along the quarter");
        assert!(painted(&c, 32, 20), "round end at 3 o'clock");
        assert!(!painted(&c, 20, 32), "no 6 o'clock");
        assert!(!painted(&c, 7, 20), "no 9 o'clock");
    }
}
