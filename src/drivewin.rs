//! The drives window: every physical drive with its volumes and full SMART data, one row per
//! attribute with its meaning on hover. Immediate mode on the canvas, like `trafficwin`.

use crate::canvas::{Canvas, Color, FontSpec, CRIT, FW_NORMAL, FW_SEMIBOLD, GREEN, WARM};
use crate::config::Config;
use crate::i18n::{t, tf};
use crate::metrics::disks::PhysicalDisk;
use crate::metrics::MetricsData;
use crate::pagewin::{rect_has, Page, PageWin, Palette};
use crate::sensorhost::{SmartAttr, SmartDrive};
use crate::util::{format_bytes, format_int};
use crate::widgets::{disk_temp_color, load_color, Theme, READ, WRITE};
use windows::Win32::Foundation::{HINSTANCE, RECT};

const W_DIP: f32 = 980.0;
const H_DIP: f32 = 680.0;
/// smallest window (DIP)
pub const MIN_W_DIP: i32 = 760;
pub const MIN_H_DIP: i32 = 440;
/// the drive list on the left
const LIST_DIP: f32 = 240.0;

/// SMART counters that should stay 0: anything above is worth a look.
const SMART_ZERO: [&str; 12] = [
    "ReallocatedSectorsCount",
    "PendingSectorCount",
    "UncorrectableSectorCount",
    "ReallocationEventCount",
    "MediaAndDataIntegrityErrors",
    "CriticalWarning",
    "ProgramFailCount",
    "EraseFailCount",
    "RuntimeBadBlock",
    "EndToEndError",
    "CriticalCompositeTemperatureTime",
    "UsedReservedBlockCount",
];

/// "Gut" in green, "Vorsicht" orange, "Schlecht" red, unknown dim.
pub fn status(th: &Theme, s: &SmartDrive) -> (String, Color) {
    match health(s) {
        1 => (t("smart.good"), GREEN),
        2 => (t("smart.caution"), WARM),
        3 => (t("smart.bad"), CRIT),
        4 => (t("smart.no_response"), WARM),
        _ => (t("smart.unknown"), th.dim),
    }
}

/// What the rating means, for its tooltip.
pub fn status_tip(s: &SmartDrive) -> String {
    match s.status {
        4 => t("smart.no_response_tip"),
        _ => t("smart.status_tip"),
    }
}

/// The drive's rating: the one the helper reports, else worked out from its values the way
/// CrystalDiskInfo does (many drives report none): an attribute at its threshold or under 10 %
/// life left is bad, a counter that should stay 0 or under 30 % life is a caution. An attribute
/// at its threshold is bad whatever the helper says (its condition is at most 10 % then too).
pub fn health(s: &SmartDrive) -> u8 {
    if s.status != 0 {
        if s.status < 3 && s.attrs.iter().any(|a| attr_level(a) >= 2) {
            return 3;
        }
        return s.status;
    }
    if s.attrs.is_empty() && s.life.is_none() {
        return 0;
    }
    let attrs = s.attrs.iter().map(attr_level).max().unwrap_or(0);
    let life = match s.life {
        Some(l) if l <= 10 => 2,
        Some(l) if l <= 30 => 1,
        _ => 0,
    };
    1 + attrs.max(life)
}

/// The rating comes from wear alone (little life left, no counter that should be 0 above it).
pub fn only_worn(s: &SmartDrive) -> bool {
    let limit = if health(s) >= 3 { 10 } else { 30 };
    s.life.is_some_and(|l| l <= limit) && s.attrs.iter().all(|a| attr_level(a) == 0)
}

/// The drive's condition in %, shown next to its rating: its own life figure (SSDs), lowered by
/// what makes it a caution or bad. Every counter that should stay 0 costs 20·log10(1 + n)
/// points (1 sector 6, 10 sectors 21, 100 sectors 40), reallocated, pending and uncorrectable
/// sectors fully, the other such counters half; a caution stays at most 95 %, a bad drive or an
/// attribute at its threshold at most 10 %. None without SMART values or while it does not answer.
pub fn condition(s: &SmartDrive) -> Option<u8> {
    let rating = health(s);
    if rating == 0 || rating == 4 || (s.attrs.is_empty() && s.life.is_none() && rating < 2) {
        return None;
    }
    let mut cost = 0.0f32;
    for a in &s.attrs {
        let n = a.raw & 0xFFFF_FFFF;
        if n == 0 || !SMART_ZERO.contains(&a.kind.as_str()) {
            continue;
        }
        let weight = match a.kind.as_str() {
            "ReallocatedSectorsCount" | "PendingSectorCount" | "UncorrectableSectorCount" => 1.0,
            _ => 0.5,
        };
        cost += weight * 20.0 * (1.0 + n as f32).log10();
    }
    let mut p = (100.0 - cost).min(s.life.map_or(100.0, f32::from));
    if rating >= 3 {
        p = p.min(10.0);
    } else if rating == 2 {
        p = p.min(95.0);
    }
    Some(p.round().clamp(1.0, 100.0) as u8)
}

/// " · 92 %" after the rating, or nothing.
pub fn condition_suffix(s: &SmartDrive) -> String {
    condition(s).map(|p| format!(" \u{00B7} {p} %")).unwrap_or_default()
}

/// Remaining life: orange from 30 %, red from 10 %.
fn life_color(th: &Theme, life: u8) -> Color {
    if life <= 10 {
        CRIT
    } else if life <= 30 {
        WARM
    } else {
        th.minor
    }
}

/// The name of an attribute as people know it and what it means.
pub fn attr_name(a: &SmartAttr) -> (String, String) {
    let key = format!("smart.{}", a.kind);
    if !a.kind.is_empty() && crate::i18n::has(&key) {
        (t(&key), t(&format!("{key}_tip")))
    } else {
        (if a.name.is_empty() { format!("ID {:02X}", a.id) } else { a.name.clone() }, t("smart.vendor"))
    }
}

/// The value of a SMART attribute as people read it: hours, °C, %, or the count.
pub fn attr_value(a: &SmartAttr, nvme: bool) -> String {
    let low = a.raw & 0xFFFF_FFFF;
    match a.kind.as_str() {
        "PowerOnHours" => tf("smart.hours", &[("v", &format_int(low))]),
        "Temperature" | "AirflowTemperature" => format!("{} \u{00B0}C", a.raw & 0xFF),
        "CompositeTemperature" => format!("{} \u{00B0}C", if a.raw > 200 { a.raw.saturating_sub(273) } else { a.raw }),
        "PercentageUsed" | "AvailableSpare" | "AvailableSpareThreshold" => format!("{} %", a.raw),
        "RemainingLife" | "MediaWearoutIndicator" | "AvailableReservedSpace" if a.current > 0 => format!("{} %", a.current),
        "CriticalWarning" if a.raw == 0 => t("smart.none"),
        // NVMe counts data in units of 1000 sectors of 512 bytes; a SATA drive in the maker's own
        // (sectors, GB, 32 MB), so its raw count is shown
        "HostDataRead" | "HostDataWritten" if nvme => format_bytes(a.raw.saturating_mul(512_000)),
        "WarningCompositeTemperatureTime" | "CriticalCompositeTemperatureTime" | "ControllerBusyTime" => tf("units.minutes", &[("m", &format_int(a.raw))]),
        // three 16-bit counters in one value (Seagate): the first is the count
        "CommandTimeout" if a.raw > u32::MAX as u64 => format_int(a.raw & 0xFFFF),
        _ => format_int(if a.raw > u32::MAX as u64 && SMART_ZERO.contains(&a.kind.as_str()) { low } else { a.raw }),
    }
}

/// Critical when the normalised value reached its threshold, warm when a counter that should
/// stay 0 is not.
pub fn attr_color(th: &Theme, a: &SmartAttr) -> Color {
    match attr_level(a) {
        2 => CRIT,
        1 => WARM,
        _ => th.minor,
    }
}

/// 0 fine, 1 worth a look, 2 critical.
fn attr_level(a: &SmartAttr) -> u8 {
    // (a temperature counts down as the drive warms up, 100 minus °C: a hot day, no broken drive)
    let worn = !matches!(a.kind.as_str(), "Temperature" | "AirflowTemperature");
    if worn && a.threshold > 0 && a.current > 0 && a.current <= a.threshold {
        2
    } else if SMART_ZERO.contains(&a.kind.as_str()) && a.raw & 0xFFFF_FFFF > 0 {
        1
    } else {
        0
    }
}

/// "NVMe · SSD · 931,5 GB"
pub fn disk_kind(d: &PhysicalDisk) -> String {
    let mut parts: Vec<String> = Vec::new();
    if !d.bus.is_empty() {
        parts.push(d.bus.to_string());
    }
    match d.ssd {
        Some(true) if d.bus != "NVMe" => parts.push("SSD".into()),
        Some(false) => parts.push("HDD".into()),
        _ => {}
    }
    if d.size > 0 {
        parts.push(format_bytes(d.size));
    }
    parts.join(" \u{00B7} ")
}

/// The model of drive `selected` while it is the one shown before (`model`; None: just chosen).
fn still_there(disks: &[PhysicalDisk], selected: Option<u32>, model: Option<&str>) -> Option<String> {
    disks.iter().find(|d| Some(d.index) == selected).filter(|d| model.is_none_or(|m| m == d.model)).map(|d| d.model.clone())
}

pub struct DriveWin {
    pub page: PageWin,
    /// the drive shown on the right (PhysicalDrive number); None: the first one
    selected: Option<u32>,
    /// the model `selected` showed: another drive later given its number is not it (not its
    /// `key`, which changes when a second drive of the model comes or goes)
    selected_model: Option<String>,
    /// drive cards on the left
    hits: Vec<(RECT, u32)>,
    /// rows that explain themselves on hover
    tips: Vec<(RECT, String)>,
    /// since when the window waits for SMART values (None: opened anew, or the helper starts)
    awaited: Option<std::time::Instant>,
}

/// Why there are no SMART values to show for a drive. `awaited`: the drives are being read, one
/// after the other (a sleeping one answers long after the first).
fn no_values(m: &MetricsData, awaited: bool) -> String {
    if !m.helper_enabled || crate::popup::helper_failing(m) {
        crate::popup::helper_status(m, m.helper_enabled)
    } else if crate::popup::sensors_pending(m) {
        t("popup.collecting")
    } else if !m.helper.elevated {
        t("drives.needs_admin")
    } else if awaited {
        t("popup.collecting")
    } else {
        t("drives.no_smart")
    }
}

impl Page for DriveWin {
    const MIN: (i32, i32) = (MIN_W_DIP, MIN_H_DIP);
    fn page(&mut self) -> &mut PageWin {
        &mut self.page
    }
    /// Repainted only when what is under the pointer changes, while a tip follows it, or while
    /// the scroll bar is dragged or hovered (not for every move over the page).
    fn mouse_move(&mut self, x: i32, y: i32) {
        let before = self.hovered(self.page.mouse);
        let bar_before = self.page.mouse.is_some_and(|(mx, my)| self.page.bar.over(mx, my));
        self.page.mouse = Some((x, y));
        if let Some(s) = self.page.bar.drag_to(y) {
            self.page.scroll = s;
        }
        let now = self.hovered(self.page.mouse);
        if now != before || now.1.is_some() || self.page.bar.dragging() || bar_before != self.page.bar.over(x, y) {
            self.page.invalidate();
        }
    }
    fn mouse_leave(&mut self) {
        self.page.mouse = None;
        self.page.invalidate();
    }
    /// Button up or capture lost: a drag of the scroll bar ends.
    fn release(&mut self) {
        if self.page.bar.release() {
            self.page.invalidate();
        }
    }
    fn over_control(&self, x: i32, y: i32) -> bool {
        self.hits.iter().any(|(r, _)| rect_has(r, x, y))
    }
}

impl DriveWin {
    pub fn new(hinstance: HINSTANCE, class: &str) -> Option<Self> {
        let page = PageWin::new(hinstance, class, &t("drives.title"), (W_DIP, H_DIP), (MIN_W_DIP, MIN_H_DIP))?;
        Some(Self { page, selected: None, selected_model: None, hits: Vec::new(), tips: Vec::new(), awaited: None })
    }

    /// Bring the window up on drive `select` (None: keep the one shown).
    pub fn show(&mut self, light: bool, base: &Theme, cfg: &Config, m: &MetricsData, select: Option<u32>) {
        if select.is_some() {
            if select != self.selected {
                self.page.scroll = 0;
            }
            // chosen now: also when another drive has this number since the window was closed
            self.selected = select;
            self.selected_model = None;
        }
        if !self.page.visible {
            self.awaited = None;
        }
        if self.page.open(&t("drives.title"), light, cfg.traffic_font_scale, &cfg.drives_window) {
            self.render(base, cfg, m, false);
        }
        self.page.front();
    }


    /// What the pointer is over: a drive card or a row with a tip.
    fn hovered(&self, at: Option<(i32, i32)>) -> (Option<usize>, Option<usize>) {
        let Some((x, y)) = at else { return (None, None) };
        (self.hits.iter().position(|(r, _)| rect_has(r, x, y)), self.tips.iter().position(|(r, _)| rect_has(r, x, y)))
    }




    /// A click on a drive card shows that drive; true when the scroll bar took the mouse (the
    /// window captures it).
    pub fn press(&mut self, x: i32, y: i32) -> bool {
        let page = self.page.page_step();
        if self.page.bar.press(x, y, &mut self.page.scroll, page) {
            self.page.invalidate();
            return self.page.bar.dragging();
        }
        if let Some((_, i)) = self.hits.iter().find(|(r, _)| rect_has(r, x, y)) {
            if self.selected != Some(*i) {
                self.selected = Some(*i);
                self.selected_model = None;
                self.page.scroll = 0;
            }
            self.page.invalidate();
        }
        false
    }

    pub fn paint(&mut self, base: &Theme, cfg: &Config, m: &MetricsData) {
        self.render(base, cfg, m, true);
    }

    /// Lay the page out on the canvas and fit the height when asked; `present` = paint it into
    /// the window (WM_PAINT), else only measure.
    fn render(&mut self, base: &Theme, cfg: &Config, m: &MetricsData, present: bool) {
        // the same text size as the statistics window
        let Some(mut f) = self.page.begin(base, cfg.traffic_font_scale) else { return };
        // a drive that was unplugged: the first one is shown, also when another drive later gets
        // its number
        self.selected_model = still_there(&m.disks, self.selected, self.selected_model.as_deref());
        if self.selected_model.is_none() {
            self.selected = None;
        }
        // the helper reads the drives only once this window is open: that can take half a minute
        let awaited = if crate::popup::sensors_pending(m) {
            self.awaited = None;
            true
        } else {
            self.awaited.get_or_insert_with(std::time::Instant::now).elapsed().as_secs() < 60
        };
        let (w, h, pad) = (f.w, f.h, f.pad);
        let mut ui = Ui { c: &mut f.canvas, t: &f.th, pal: &f.pal, mouse: self.page.mouse, hits: Vec::new(), tips: Vec::new(), awaited };
        let end = draw(&mut ui, m, self.selected, pad, w - pad * 2, f.th.s(18.0) - self.page.scroll) + self.page.scroll;
        self.page.bar.draw(ui.c, f.th.scale, f.th.text, w, 0, h, end + pad, self.page.scroll, self.page.mouse);
        let (hits, tips) = (std::mem::take(&mut ui.hits), std::mem::take(&mut ui.tips));
        if let Some((mx, my)) = self.page.mouse {
            if let Some((_, text)) = tips.iter().find(|(r, _)| rect_has(r, mx, my)) {
                tooltip(&mut ui, text, mx, my, w, h);
            }
        }
        self.hits = hits;
        self.tips = tips;
        if let Some(dir) = crate::util::debug_dump().filter(|_| present) {
            // the whole page, however tall (the window stops at the screen edge)
            let full = end + pad;
            let mut page = Canvas::new();
            page.resize(w, full);
            page.fill_rect(0, 0, w, full, f.pal.bg);
            let mut ui = Ui { c: &mut page, t: &f.th, pal: &f.pal, mouse: None, hits: Vec::new(), tips: Vec::new(), awaited };
            draw(&mut ui, m, self.selected, pad, w - pad * 2, f.th.s(18.0));
            let _ = page.save_bmp(&std::path::Path::new(&dir).join("drives.bmp"));
        }
        self.page.finish(f, end, present);
    }
}

struct Ui<'a> {
    c: &'a mut Canvas,
    t: &'a Theme,
    pal: &'a Palette,
    mouse: Option<(i32, i32)>,
    hits: Vec<(RECT, u32)>,
    tips: Vec<(RECT, String)>,
    awaited: bool,
}

impl Ui<'_> {
    fn f(&self, dip: f32, weight: i32) -> FontSpec {
        crate::pagewin::font(self.t, dip, weight)
    }

    fn hovered(&self, r: &RECT) -> bool {
        self.mouse.is_some_and(|(x, y)| rect_has(r, x, y))
    }

    fn card(&mut self, x: i32, y: i32, w: i32, h: i32) {
        crate::pagewin::card(self.c, self.t, self.pal, x, y, w, h);
    }

    /// Dim upper-case heading at (x, y); returns its height plus the air below it.
    fn label(&mut self, text: &str, x: i32, y: i32) -> i32 {
        let f = self.f(10.0, FW_SEMIBOLD);
        self.c.draw_text(&text.to_uppercase(), x, y, f, self.t.dim).1 + self.t.s(8.0)
    }
}

/// Explanation box next to the pointer, word-wrapped, kept inside the window.
fn tooltip(ui: &mut Ui, text: &str, mx: i32, my: i32, win_w: i32, win_h: i32) {
    let f = ui.f(11.0, FW_NORMAL);
    let (px, py) = (ui.t.s(10.0), ui.t.s(7.0));
    let max_w = ui.t.s(380.0).min(win_w - px * 4);
    // (line, part of the first paragraph: the explanation; the rest is raw data, dim)
    let mut lines: Vec<(String, bool)> = Vec::new();
    for (k, para) in text.split('\n').enumerate() {
        lines.extend(ui.c.wrap(para, f, max_w).into_iter().map(|l| (l, k == 0)));
    }
    let lh = ui.c.measure_text("X", f).1;
    let tw = lines.iter().map(|(l, _)| ui.c.measure_text(l, f).0).max().unwrap_or(0);
    let (w, h) = (tw + px * 2, lh * lines.len() as i32 + py * 2);
    let gap = ui.t.s(14.0);
    let x = (mx + gap).min(win_w - w - ui.t.s(8.0)).max(ui.t.s(8.0));
    let y = if my + gap + h < win_h { my + gap } else { (my - gap - h).max(0) };
    let r = ui.t.s(6.0) as f32;
    let bg = if ui.t.light { Color::rgb(0xFF, 0xFF, 0xFF) } else { Color::rgb(0x33, 0x33, 0x33) };
    ui.c.fill_round_rect(x, y, w, h, r, bg);
    ui.c.stroke_round_rect_r(x, y, w, h, r, ui.t.dim.alpha(0.5));
    for (i, (l, first)) in lines.iter().enumerate() {
        ui.c.draw_text(l, x + px, y + py + lh * i as i32, f, if *first { ui.t.text } else { ui.t.dim });
    }
}

/// The page; returns where it ends.
fn draw(ui: &mut Ui, m: &MetricsData, selected: Option<u32>, x0: i32, w: i32, y0: i32) -> i32 {
    let mut y = y0;
    let hf = FontSpec { px: ui.t.s(22.0 * ui.t.title_scale), weight: FW_SEMIBOLD };
    let (_, hh) = ui.c.draw_text(&t("drives.title"), x0, y, hf, ui.t.text);
    let size: u64 = m.disks.iter().map(|d| d.size).sum();
    let key = if m.disks.len() == 1 { "drives.subtitle_one" } else { "drives.subtitle" };
    let sub = tf(key, &[("n", &m.disks.len().to_string()), ("size", &format_bytes(size))]);
    let sf = ui.f(11.5, FW_NORMAL);
    let (_, sh) = ui.c.draw_text(&sub, x0, y + hh, sf, ui.t.dim);
    y += hh + sh + ui.t.s(16.0);
    if m.disks.is_empty() {
        return y;
    }

    let list_w = ui.t.s(LIST_DIP).min(w / 3);
    let gap = ui.t.s(16.0);
    let sel = m.disks.iter().find(|d| Some(d.index) == selected).unwrap_or(&m.disks[0]);

    // left: one card per drive
    let mut ly = y;
    let inner = ui.t.s(14.0);
    for d in &m.disks {
        let smart = m.smart_of(d);
        let f1 = ui.f(12.5, FW_SEMIBOLD);
        let f2 = ui.f(11.0, FW_NORMAL);
        let l1 = ui.c.measure_text("X", f1).1;
        let l2 = ui.c.measure_text("X", f2).1;
        let ch = inner * 2 + l1 + l2 * 2 + ui.t.s(4.0);
        let r = RECT { left: x0, top: ly, right: x0 + list_w, bottom: ly + ch };
        let on = d.index == sel.index;
        let rad = ui.t.s(7.0) as f32;
        ui.card(x0, ly, list_w, ch);
        if on {
            ui.c.fill_round_rect(x0, ly, list_w, ch, rad, ui.t.accent.alpha(0.14));
            ui.c.fill_round_rect(x0 + ui.t.s(4.0), ly + inner, ui.t.s(3.0), ch - inner * 2, ui.t.s(1.5) as f32, ui.t.accent);
        } else if ui.hovered(&r) {
            ui.c.fill_round_rect(x0, ly, list_w, ch, rad, ui.t.text.alpha(0.06));
        }
        let tx = x0 + inner;
        let tw = list_w - inner * 2;
        ui.c.draw_text_clipped(&d.model, tx, ly + inner, tw, f1, ui.t.text);
        ui.c.draw_text_clipped(&disk_kind(d), tx, ly + inner + l1 + ui.t.s(2.0), tw, f2, ui.t.dim);
        let y3 = ly + inner + l1 + l2 + ui.t.s(4.0);
        match smart {
            Some(s) => {
                let (word, col) = status(ui.t, s);
                let (ww, _) = ui.c.draw_text(&word, tx, y3, f2, col);
                let mut rest = String::new();
                rest.push_str(&condition_suffix(s));
                if let Some(tc) = m.disk_temp(d) {
                    rest.push_str(&format!(" \u{00B7} {tc:.0} \u{00B0}C"));
                }
                ui.c.draw_text_clipped(&rest, tx + ww, y3, tw - ww, f2, ui.t.minor);
            }
            None => {
                let letters = d.letters.join(" ");
                ui.c.draw_text_clipped(&letters, tx, y3, tw, f2, ui.t.minor);
            }
        }
        ui.hits.push((r, d.index));
        ly += ch + ui.t.s(8.0);
    }

    // right: the chosen drive
    let rx = x0 + list_w + gap;
    let rw = w - list_w - gap;
    let mut ry = y;
    let mf = ui.f(16.0, FW_SEMIBOLD);
    let (_, mh) = ui.c.draw_text_clipped(&sel.model, rx, ry, rw, mf, ui.t.text);
    ry += mh;
    let smart = m.smart_of(sel);
    let mut line = disk_kind(sel);
    if let Some(s) = smart.filter(|s| !s.firmware.is_empty()) {
        line.push_str(&format!(" \u{00B7} {} {}", t("smart.firmware"), s.firmware));
    }
    let (_, lh) = ui.c.draw_text_clipped(&line, rx, ry, rw, sf, ui.t.dim);
    ry += lh + ui.t.s(14.0);

    match smart {
        Some(s) => ry = tiles(ui, m, sel, s, rx, rw, ry),
        None => {
            let text = no_values(m, ui.awaited);
            let f = ui.f(12.0, FW_NORMAL);
            let ch = ui.t.s(52.0);
            ui.card(rx, ry, rw, ch);
            let th = ui.c.measure_text("X", f).1;
            ui.c.draw_text_clipped(&text, rx + inner, ry + (ch - th) / 2, rw - inner * 2, f, ui.t.dim);
            ry += ch + ui.t.s(16.0);
        }
    }
    ry = volumes(ui, m, sel, rx, rw, ry);
    if let Some(s) = smart.filter(|s| !s.attrs.is_empty()) {
        ry = table(ui, s, rx, rw, ry);
    }
    ry.max(ly)
}

/// The overview tiles: health, life, temperature, power-on time; cycles, data read and written.
fn tiles(ui: &mut Ui, m: &MetricsData, d: &PhysicalDisk, s: &SmartDrive, x0: i32, w: i32, y: i32) -> i32 {
    let mut items: Vec<(String, String, Color, String, Option<String>)> = Vec::new();
    let (word, col) = status(ui.t, s);
    items.push((t("smart.status"), word, col, String::new(), Some(status_tip(s))));
    if let Some(l) = s.life {
        items.push((t("drives.life"), format!("{l} %"), life_color(ui.t, l), String::new(), Some(t("drives.life_tip"))));
    }
    // the condition where it says more than the life figure (a caution, an HDD without one)
    if let Some(p) = condition(s).filter(|p| s.life != Some(*p)) {
        let pc = if health(s) >= 2 { col } else { ui.t.minor };
        items.push((t("drives.condition"), format!("{p} %"), pc, String::new(), Some(t("drives.condition_tip"))));
    }
    if let Some(tc) = m.disk_temp(d) {
        let col = disk_temp_color(tc, ui.t.minor);
        let sub = match (s.temp_warn, s.temp_crit) {
            (Some(a), Some(b)) => tf("drives.limits", &[("warn", &a.to_string()), ("crit", &b.to_string())]),
            _ => String::new(),
        };
        items.push((t("popup.temperature"), format!("{tc:.0} \u{00B0}C"), col, sub, None));
    }
    if s.has_counts() {
        items.push((t("drives.hours"), format_int(s.hours), ui.t.minor, if s.hours / 24 == 1 { t("drives.day_one") } else { tf("drives.days", &[("v", &format_int(s.hours / 24))]) }, None));
        items.push((t("drives.cycles"), format_int(s.cycles), ui.t.minor, String::new(), None));
    }
    const GB: u64 = 1024 * 1024 * 1024;
    if let Some(r) = s.read_gb {
        items.push((t("popup.read"), format_bytes(r.saturating_mul(GB)), READ, String::new(), None));
    }
    if let Some(wr) = s.written_gb {
        items.push((t("popup.write"), format_bytes(wr.saturating_mul(GB)), WRITE, String::new(), None));
    }
    let per_row = 4usize;
    let gap = ui.t.s(8.0);
    let tw = (w - gap * (per_row as i32 - 1)) / per_row as i32;
    let fl = ui.f(10.5, FW_NORMAL);
    let fv = ui.f(17.0, FW_SEMIBOLD);
    let fs = ui.f(10.0, FW_NORMAL);
    let (ll, lv, ls) = (ui.c.measure_text("X", fl).1, ui.c.measure_text("X", fv).1, ui.c.measure_text("X", fs).1);
    let pad = ui.t.s(12.0);
    let th = pad * 2 + ll + lv + ls + ui.t.s(4.0);
    let mut y = y;
    for (i, (label, value, col, sub, tip)) in items.iter().enumerate() {
        let (cx, cy) = (x0 + (i % per_row) as i32 * (tw + gap), y + (i / per_row) as i32 * (th + gap));
        ui.card(cx, cy, tw, th);
        ui.c.draw_text_clipped(label, cx + pad, cy + pad, tw - pad * 2, fl, ui.t.dim);
        ui.c.draw_text_clipped(value, cx + pad, cy + pad + ll + ui.t.s(2.0), tw - pad * 2, fv, *col);
        if !sub.is_empty() {
            ui.c.draw_text_clipped(sub, cx + pad, cy + pad + ll + lv + ui.t.s(4.0), tw - pad * 2, fs, ui.t.dim);
        }
        if let Some(tip) = tip {
            ui.tips.push((RECT { left: cx, top: cy, right: cx + tw, bottom: cy + th }, tip.clone()));
        }
    }
    let rows = items.len().div_ceil(per_row) as i32;
    y += rows * (th + gap) + ui.t.s(10.0);
    y
}

/// The drive letters on this drive with how full they are.
fn volumes(ui: &mut Ui, m: &MetricsData, d: &PhysicalDisk, x0: i32, w: i32, y: i32) -> i32 {
    let vols: Vec<&crate::metrics::drives::Drive> = d.letters.iter().filter_map(|l| m.drives.iter().find(|v| v.name == *l)).collect();
    if vols.is_empty() {
        return y;
    }
    let mut y = y + ui.label(&t("drives.volumes"), x0, y);
    let f = ui.f(12.0, FW_NORMAL);
    let fs = ui.f(11.0, FW_NORMAL);
    let lh = ui.c.measure_text("X", f).1;
    let pad = ui.t.s(14.0);
    let row = lh + ui.t.s(14.0);
    let ch = pad * 2 + row * vols.len() as i32 - ui.t.s(14.0);
    ui.card(x0, y, w, ch);
    let mut ry = y + pad;
    let name_w = vols.iter().map(|v| ui.c.measure_text(&vol_name(v), f).0).max().unwrap_or(0).min(w / 3);
    for v in vols {
        let name = vol_name(v);
        let x = x0 + pad;
        ui.c.draw_text_clipped(&name, x, ry, name_w, f, ui.t.text);
        // spread over several drives (spanned, striped)
        let on = m.disks.iter().filter(|x| x.letters.contains(&v.name)).count();
        // "1,23 TB frei von 1,82 TB · über 2 Laufwerke": the free space is the measured value,
        // the size a fixed one, the words dim
        let mut parts: Vec<(String, Color)> = Vec::new();
        if v.readonly {
            parts.push((tf("popup.total", &[("size", &format_bytes(v.total))]), ui.t.text));
        } else {
            let mut word = String::new();
            for ch in tf("drives.free_of", &[("free", "\u{1}"), ("total", "\u{2}")]).chars() {
                if ch == '\u{1}' || ch == '\u{2}' {
                    parts.push((std::mem::take(&mut word), ui.t.dim));
                    parts.push(if ch == '\u{1}' { (format_bytes(v.free), ui.t.minor) } else { (format_bytes(v.total), ui.t.text) });
                } else {
                    word.push(ch);
                }
            }
            parts.push((word, ui.t.dim));
        }
        if on > 1 {
            parts.push((format!(" \u{00B7} {}", tf("drives.spans", &[("n", &on.to_string())])), ui.t.dim));
        }
        parts.retain(|(s, _)| !s.is_empty());
        let rw_: i32 = parts.iter().map(|(s, _)| ui.c.measure_text(s, fs).0).sum();
        let rx = x0 + w - pad - rw_;
        let sh = ui.c.measure_text("X", fs).1;
        let mut px = rx;
        for (s, c) in &parts {
            px += ui.c.draw_text(s, px, ry + (lh - sh) / 2, fs, *c).0;
        }
        let bx = x + name_w + ui.t.s(14.0);
        let bw = rx - ui.t.s(14.0) - bx;
        if bw > ui.t.s(40.0) && !v.readonly {
            let frac = v.total.saturating_sub(v.free) as f32 / v.total.max(1) as f32;
            let bh = ui.t.s(6.0);
            let by = ry + (lh - bh) / 2;
            ui.c.fill_round_rect(bx, by, bw, bh, bh as f32 / 2.0, ui.t.text.alpha(0.1));
            ui.c.fill_round_rect(bx, by, ((bw as f32 * frac) as i32).max(bh), bh, bh as f32 / 2.0, load_color(frac, ui.t.accent));
        }
        ry += row;
    }
    y += ch + ui.t.s(18.0);
    y
}

/// "C: Windows (NTFS)"
fn vol_name(v: &crate::metrics::drives::Drive) -> String {
    let mut s = if v.label.is_empty() { v.name.clone() } else { format!("{} {}", v.name, v.label) };
    if !v.fs.is_empty() {
        s.push_str(&format!(" ({})", v.fs));
    }
    s
}

/// All SMART attributes as a table; hovering a row explains it.
fn table(ui: &mut Ui, s: &SmartDrive, x0: i32, w: i32, y: i32) -> i32 {
    let mut y = y + ui.label(&t("drives.smart"), x0, y);
    let f = ui.f(11.5, FW_NORMAL);
    let fh = ui.f(10.5, FW_SEMIBOLD);
    // NVMe drives have no normalised values: their columns stay away
    let norm = s.attrs.iter().any(|a| a.current > 0 || a.worst > 0 || a.threshold > 0);
    let heads: Vec<String> = if norm {
        vec![t("drives.col_id"), t("drives.col_name"), t("drives.col_cur"), t("drives.col_worst"), t("drives.col_thr"), t("drives.col_value")]
    } else {
        vec![t("drives.col_id"), t("drives.col_name"), t("drives.col_value")]
    };
    let cells: Vec<Vec<String>> = s
        .attrs
        .iter()
        .map(|a| {
            let id = format!("{:02X}", a.id);
            let name = attr_name(a).0;
            if norm {
                let n = |v: u8| if v == 0 && a.current == 0 { "\u{2013}".to_string() } else { v.to_string() };
                vec![id, name, n(a.current), n(a.worst), n(a.threshold), attr_value(a, s.nvme)]
            } else {
                vec![id, name, attr_value(a, s.nvme)]
            }
        })
        .collect();
    let pad = ui.t.s(14.0);
    let colgap = ui.t.s(18.0);
    // every column as wide as its widest text; the name takes what is left
    let mut widths: Vec<i32> = heads.iter().map(|h| ui.c.measure_text(&h.to_uppercase(), fh).0).collect();
    for row in &cells {
        for (i, c) in row.iter().enumerate() {
            widths[i] = widths[i].max(ui.c.measure_text(c, f).0);
        }
    }
    let fixed: i32 = widths.iter().enumerate().filter(|(i, _)| *i != 1).map(|(_, w)| *w).sum::<i32>() + colgap * (widths.len() as i32 - 1);
    widths[1] = (w - pad * 2 - fixed).max(ui.t.s(80.0));
    let lh = ui.c.measure_text("X", f).1;
    let row_h = lh + ui.t.s(10.0);
    let hh = ui.c.measure_text("X", fh).1 + ui.t.s(12.0);
    let ch = pad + hh + row_h * cells.len() as i32 + pad / 2;
    ui.card(x0, y, w, ch);
    let mut x = x0 + pad;
    let last = widths.len() - 1;
    for (i, h) in heads.iter().enumerate() {
        let h = h.to_uppercase();
        // numbers right-aligned under their heading
        let hx = if i >= 2 { x + widths[i] - ui.c.measure_text(&h, fh).0 } else { x };
        ui.c.draw_text(&h, hx, y + pad, fh, ui.t.dim);
        x += widths[i] + colgap;
    }
    let mut ry = y + pad + hh;
    ui.c.fill_rect(x0 + pad, ry - ui.t.s(5.0), w - pad * 2, ui.t.s(1.0).max(1), ui.pal.border);
    for (k, (row, a)) in cells.iter().zip(&s.attrs).enumerate() {
        let r = RECT { left: x0 + ui.t.s(4.0), top: ry, right: x0 + w - ui.t.s(4.0), bottom: ry + row_h };
        let rad = ui.t.s(4.0) as f32;
        if ui.hovered(&r) {
            ui.c.fill_round_rect(r.left, r.top, r.right - r.left, row_h, rad, ui.t.text.alpha(0.08));
        } else if k % 2 == 1 {
            ui.c.fill_round_rect(r.left, r.top, r.right - r.left, row_h, rad, ui.t.text.alpha(0.03));
        }
        let ty = ry + (row_h - lh) / 2;
        let mut x = x0 + pad;
        let vcol = attr_color(ui.t, a);
        for (i, c) in row.iter().enumerate() {
            // current normalised value, the worst one so far (like a minimum), the threshold
            // (fixed by the maker) and the raw value
            let col = match i {
                0 => ui.t.dim,
                1 => ui.t.text,
                _ if i == last => vcol,
                3 => ui.t.stat,
                4 => ui.t.dim,
                _ => ui.t.minor,
            };
            if i >= 2 {
                let cw = ui.c.measure_text(c, f).0;
                ui.c.draw_text(c, x + widths[i] - cw, ty, f, col);
            } else {
                ui.c.draw_text_clipped(c, x, ty, widths[i], f, col);
            }
            x += widths[i] + colgap;
        }
        let (_, tip) = attr_name(a);
        let raw = tf("drives.raw", &[("raw", &format_int(a.raw)), ("hex", &format!("{:X}", a.raw))]);
        ui.tips.push((r, format!("{tip}\n{raw}")));
        ry += row_h;
    }
    y += ch + ui.t.s(18.0);
    y
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_drive_chosen_stays_when_a_twin_comes_or_goes() {
        let disks = |v: &[(u32, &str)]| {
            let mut d: Vec<PhysicalDisk> = v.iter().map(|(i, m)| PhysicalDisk { index: *i, model: (*m).into(), ..Default::default() }).collect();
            crate::metrics::disks::set_keys(&mut d);
            d
        };
        let shown = still_there(&disks(&[(1, "X"), (2, "X")]), Some(2), None);
        assert_eq!(still_there(&disks(&[(2, "X")]), Some(2), shown.as_deref()), shown);
        // gone, or its number given to another model: the first drive
        assert_eq!(still_there(&disks(&[(1, "X")]), Some(2), shown.as_deref()), None);
        assert_eq!(still_there(&disks(&[(2, "Y")]), Some(2), shown.as_deref()), None);
        // chosen anew by its card: whatever has the number now
        assert_eq!(still_there(&disks(&[(2, "Y")]), Some(2), None).as_deref(), Some("Y"));
    }

    #[test]
    fn a_drive_not_read_yet_is_not_called_one_without_values() {
        use crate::sensorhost::HelperInfo;
        let m = |on: bool, helper: HelperInfo, smart: usize| MetricsData { helper_enabled: on, helper, smart: vec![SmartDrive::default(); smart], ..Default::default() };
        let full = || HelperInfo { running: true, elevated: true, pawnio: true, waiting: false };
        assert_eq!(no_values(&m(false, HelperInfo::default(), 0), true), t("popup.helper_off"));
        assert_eq!(no_values(&m(true, HelperInfo::default(), 0), true), t("popup.collecting"));
        assert_eq!(no_values(&m(true, HelperInfo { elevated: false, ..full() }, 0), true), t("drives.needs_admin"));
        assert_eq!(no_values(&m(true, full(), 0), true), t("popup.collecting"));
        // others have answered: this one may still be waking up
        assert_eq!(no_values(&m(true, full(), 1), true), t("popup.collecting"));
        // nothing for a minute: it has none
        assert_eq!(no_values(&m(true, full(), 0), false), t("drives.no_smart"));
        assert_eq!(no_values(&m(true, full(), 1), false), t("drives.no_smart"));
    }

    #[test]
    fn smart_values_read_like_people_say_them() {
        let attr_value = |a: &SmartAttr| super::attr_value(a, true);
        let a = |kind: &str, cur: u8, thr: u8, raw: u64| SmartAttr { id: 1, kind: kind.into(), name: String::new(), current: cur, worst: cur, threshold: thr, raw };
        assert_eq!(attr_value(&a("CompositeTemperature", 0, 0, 314)), "41 \u{00B0}C");
        assert_eq!(attr_value(&a("AirflowTemperature", 64, 0, 0x2A_0024)), "36 \u{00B0}C");
        assert_eq!(attr_value(&a("PercentageUsed", 0, 0, 3)), "3 %");
        assert_eq!(attr_value(&a("HostDataWritten", 0, 0, 2000)), format_bytes(1_024_000_000));
        // a SATA drive's own unit (sectors, GB): the raw count, not 1000 times too much
        assert_eq!(super::attr_value(&a("HostDataWritten", 99, 0, 19_531_250_000), false), format_int(19_531_250_000));
        assert_eq!(attr_level(&a("ReallocatedSectorsCount", 100, 10, 0)), 0);
        assert_eq!(attr_level(&a("ReallocatedSectorsCount", 100, 10, 8)), 1);
        assert_eq!(attr_level(&a("ReallocatedSectorsCount", 9, 10, 300)), 2);
        assert_eq!(attr_level(&a("PowerOnHours", 96, 0, 18733)), 0);
        let d = |status: u8, life: Option<u8>, attrs: Vec<SmartAttr>| SmartDrive { status, life, attrs, ..Default::default() };
        assert_eq!(health(&d(0, None, vec![])), 0);
        assert_eq!(health(&d(0, Some(97), vec![a("PowerOnHours", 96, 0, 18733)])), 1);
        assert_eq!(health(&d(0, Some(25), vec![])), 2);
        assert_eq!(health(&d(0, None, vec![a("PendingSectorCount", 100, 0, 2)])), 2);
        assert_eq!(health(&d(0, Some(90), vec![a("ReallocatedSectorsCount", 9, 10, 300)])), 3);
        assert_eq!(health(&d(2, Some(100), vec![])), 2);
        // at its threshold: bad, even if the helper says good (and the condition agrees)
        assert_eq!(health(&d(1, Some(90), vec![a("ReallocatedSectorsCount", 9, 10, 300)])), 3);
        assert_eq!(condition(&d(1, Some(90), vec![a("ReallocatedSectorsCount", 9, 10, 300)])), Some(10));
        // a hot drive is no broken one (Seagate: 100 minus 56 °C under the threshold of 45)
        let hot = || vec![a("AirflowTemperature", 44, 45, 56)];
        assert_eq!((health(&d(1, None, hot())), condition(&d(1, None, hot()))), (1, Some(100)));
        assert_eq!(attr_value(&a("CommandTimeout", 100, 0, 0x1_0001_0001)), "1");
        assert_eq!(attr_value(&a("CommandTimeout", 100, 0, 70_000)), format_int(70_000));
        assert_eq!(health(&d(4, None, vec![])), 4);
        // condition: life as it is for a good drive, lowered by bad sectors, capped by the rating
        assert_eq!(condition(&d(0, None, vec![])), None);
        assert_eq!(condition(&d(0, Some(92), vec![a("PowerOnHours", 96, 0, 18733)])), Some(92));
        assert_eq!(condition(&d(0, None, vec![a("PowerOnHours", 96, 0, 18733)])), Some(100));
        assert_eq!(condition(&d(0, None, vec![a("PendingSectorCount", 100, 0, 9)])), Some(80));
        assert_eq!(condition(&d(0, Some(97), vec![a("ReallocatedSectorsCount", 100, 10, 1)])), Some(94));
        assert_eq!(condition(&d(2, Some(100), vec![])), Some(95));
        assert_eq!(condition(&d(0, Some(90), vec![a("ReallocatedSectorsCount", 9, 10, 300)])), Some(10));
        assert_eq!(condition(&d(4, None, vec![])), None);
    }
}
