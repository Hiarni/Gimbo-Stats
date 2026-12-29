//! The temperature history window: CPU, GPU and drives over a day, week, month or year
//! (`temphist`). Immediate mode on the canvas like the statistics window.

use crate::canvas::{Canvas, Color, FontSpec, FW_NORMAL, FW_SEMIBOLD};
use crate::config::Config;
use crate::i18n::{t, tf};
use crate::metrics::MetricsData;
use crate::pagewin::{rect_has, Page, PageWin, Palette};
use crate::temphist::{self, Cell, Minute, Store, DAY};
use crate::traffic;
use crate::trafficwin::{calendar, weekday_name, Tab};
use crate::util::clock_text;
use crate::widgets::Theme;
use windows::Win32::Foundation::{HINSTANCE, RECT};

const SIZE: (f32, f32) = (920.0, 620.0);

const TABS: [(Tab, &str); 4] = [(Tab::Day, "traffic.tab_day"), (Tab::Week, "traffic.tab_week"), (Tab::Month, "traffic.tab_month"), (Tab::Year, "traffic.tab_year")];

/// Line colours on a dark and on a light card: CPU, GPU, then the drives.
const COLORS: [(u32, u32); 8] = [(0xFF9F5A, 0xC25A10), (0x7ED491, 0x2B8A46), (0x5FB8FF, 0x1769B5), (0xC79BFF, 0x7B45C9), (0xFF8FB3, 0xC23A6B), (0x5FD6D0, 0x0E837D), (0xE6CB5C, 0x8F7310), (0xB4B8C0, 0x5C616B)];

#[derive(Clone, Debug, PartialEq)]
pub enum Effect {
    Tab(Tab),
    Nav(i32),
    /// show or hide a line
    Series(String),
    /// forget everything recorded: the app asks first
    Clear,
}

pub struct TempWin {
    pub page: PageWin,
    pub tab: Tab,
    /// periods back from the current one
    offset: i32,
    /// lines switched off
    off: Vec<String>,
    hits: Vec<(RECT, Effect)>,
    /// where the lines are, for the tip under the pointer
    chart: RECT,
}

impl Page for TempWin {
    const MIN: (i32, i32) = (700, 420);
    fn page(&mut self) -> &mut PageWin {
        &mut self.page
    }
    fn mouse_move(&mut self, x: i32, y: i32) {
        let under = |w: &Self, m: Option<(i32, i32)>| m.map(|(mx, my)| (w.hit_index(mx, my), rect_has(&w.chart, mx, my).then_some(mx), w.page.bar.over(mx, my)));
        let before = under(self, self.page.mouse);
        self.page.mouse = Some((x, y));
        if let Some(s) = self.page.bar.drag_to(y) {
            self.page.scroll = s;
        }
        if under(self, self.page.mouse) != before || self.page.bar.dragging() {
            self.page.invalidate();
        }
    }
    fn mouse_leave(&mut self) {
        self.page.mouse = None;
        self.page.invalidate();
    }
    fn release(&mut self) {
        if self.page.bar.release() {
            self.page.invalidate();
        }
    }
    fn over_control(&self, x: i32, y: i32) -> bool {
        self.hit_index(x, y).is_some()
    }
}

/// A line of the chart.
struct Line {
    id: String,
    name: String,
    color: Color,
    /// measured now
    now: Option<f32>,
    on: bool,
    cells: Vec<(Minute, Cell)>,
}

impl TempWin {
    pub fn new(hinstance: HINSTANCE, class: &str) -> Option<Self> {
        let page = PageWin::new(hinstance, class, &t("temps.title"), SIZE, <Self as Page>::MIN)?;
        Some(Self { page, tab: Tab::Day, offset: 0, off: Vec::new(), hits: Vec::new(), chart: RECT::default() })
    }

    /// Bring the window up, laid out first so it appears at the height of its page.
    pub fn show(&mut self, light: bool, base: &Theme, cfg: &Config, m: &MetricsData) {
        if self.page.open(&t("temps.title"), light, cfg.traffic_font_scale, &cfg.temps_window) {
            self.page.scroll = 0;
            self.offset = 0;
            self.render(base, cfg, m, false);
        }
        self.page.front();
    }

    fn hit_index(&self, x: i32, y: i32) -> Option<usize> {
        self.hits.iter().position(|(r, _)| rect_has(r, x, y))
    }

    /// Button down: true when the window takes the mouse (scroll bar); `Clear` goes to the app.
    pub fn press(&mut self, x: i32, y: i32) -> (bool, Option<Effect>) {
        let page = self.page.page_step();
        if self.page.bar.press(x, y, &mut self.page.scroll, page) {
            self.page.invalidate();
            return (self.page.bar.dragging(), None);
        }
        let Some(e) = self.hit_index(x, y).map(|i| self.hits[i].1.clone()) else { return (false, None) };
        match e {
            Effect::Tab(tab) => (self.tab, self.offset) = (tab, 0),
            Effect::Nav(d) => self.offset = (self.offset + d).min(0),
            Effect::Series(id) => match self.off.iter().position(|o| *o == id) {
                Some(i) => {
                    self.off.remove(i);
                }
                None => self.off.push(id),
            },
            Effect::Clear => return (false, Some(Effect::Clear)),
        }
        self.page.invalidate();
        (false, None)
    }

    /// CPU and GPU first, then the drives by name; those with something recorded in the period
    /// or measured now.
    fn lines(&self, st: &Store, m: &MetricsData, light: bool, span: (Minute, Minute), step: Minute) -> Vec<Line> {
        let mut ids: Vec<String> = ["cpu", "gpu"].iter().map(|s| s.to_string()).collect();
        let mut drives: Vec<String> = st.series.iter().cloned().chain(m.disks.iter().map(|d| d.key.clone())).filter(|s| !ids.contains(s)).collect();
        drives.sort();
        drives.dedup();
        ids.extend(drives);
        let mut out = Vec::new();
        for (i, id) in ids.into_iter().enumerate() {
            let now = match id.as_str() {
                "cpu" => m.cpu_temp,
                "gpu" => m.gpu_temp,
                _ => m.disks.iter().find(|d| d.key == id).and_then(|d| m.disk_temp(d)),
            };
            let cells = st.cells(&id, span.0, span.1, step);
            // (pictures: no measured value without administrator rights, the last recorded one)
            let now = now.or_else(|| cells.last().filter(|_| crate::util::capture_setup() && std::env::var_os("GIMBO_STATS_TEMPS_TAB").is_some()).map(|c| c.1.avg));
            if now.is_none() && cells.is_empty() {
                continue;
            }
            // by place in the whole list, so a line keeps its colour from period to period
            let c = COLORS[if i < 2 { i } else { 2 + (i - 2) % (COLORS.len() - 2) }];
            let c = if light { c.1 } else { c.0 };
            let name = match id.as_str() {
                "cpu" => t("popup.cpu"),
                "gpu" => t("popup.gpu"),
                _ => id.clone(),
            };
            out.push(Line { name, color: Color::rgb((c >> 16) as u8, (c >> 8) as u8, c as u8), now, on: !self.off.contains(&id), cells, id });
        }
        out
    }

    pub fn paint(&mut self, base: &Theme, cfg: &Config, m: &MetricsData) {
        self.render(base, cfg, m, true);
    }

    fn render(&mut self, base: &Theme, cfg: &Config, m: &MetricsData, present: bool) {
        let Some(mut f) = self.page.begin(base, cfg.traffic_font_scale) else { return };
        let (w, h, pad) = (f.w, f.h, f.pad);
        let today = traffic::now_local().0;
        let (from, to, head) = calendar(self.tab, self.offset, today);
        let span = (from * DAY, (to + 1) * DAY);
        let step = Store::step_for(span.0, span.1, temphist::now());
        let (lines, since) = temphist::with(|st| (self.lines(st, m, f.th.light, span, step), st.since()));
        let mut hits = Vec::new();
        let (end, chart) = {
            let mut ui = Ui { c: &mut f.canvas, t: &f.th, pal: &f.pal, x: pad, w: w - pad * 2, y: f.th.s(18.0) - self.page.scroll, hits: &mut hits, mouse: self.page.mouse };
            ui.head(self.tab, since, cfg.temp_history);
            ui.tiles(&lines, step);
            // the period, back and forward
            let lh = ui.label(&head);
            let can = (since.is_some_and(|s| s < from), self.offset < 0);
            let (bh, at) = crate::pagewin::nav(ui.c, ui.t, ui.pal, ui.mouse, ui.x + ui.w, ui.y, lh, can);
            for (r, d) in at.into_iter().zip([-1, 1]) {
                ui.hits.extend(r.map(|r| (r, Effect::Nav(d))));
            }
            ui.y += lh.max(bh) + ui.t.s(8.0);
            let chart = ui.chart(&lines, self.tab, span, step);
            ui.foot(since.is_some());
            (ui.y + self.page.scroll, chart)
        };
        self.page.bar.draw(&mut f.canvas, f.th.scale, f.th.text, w, 0, h, end + pad, self.page.scroll, self.page.mouse);
        self.hits = hits;
        self.chart = chart;
        if let Some(dir) = crate::util::debug_dump().filter(|_| present) {
            let _ = f.canvas.save_bmp(&std::path::Path::new(&dir).join("temps.bmp"));
        }
        self.page.finish(f, end, present);
    }
}

struct Ui<'a> {
    c: &'a mut Canvas,
    t: &'a Theme,
    pal: &'a Palette,
    x: i32,
    w: i32,
    y: i32,
    hits: &'a mut Vec<(RECT, Effect)>,
    mouse: Option<(i32, i32)>,
}

fn deg(v: f32) -> String {
    format!("{v:.0} \u{00B0}C")
}

/// When a step began: "14:20" in the day shown, "Mi, 03.12.2026 14:00", "Mi, 03.12.2026".
fn when(at: Minute, step: Minute, day_shown: bool) -> String {
    let (day, minute) = (at.div_euclid(DAY), at.rem_euclid(DAY) as u32);
    let date = || format!("{}, {}", weekday_name(day), traffic::date_text(day));
    match (step >= DAY, day_shown) {
        (true, _) => date(),
        (false, true) => clock_text(minute),
        (false, false) => format!("{} {}", date(), clock_text(minute)),
    }
}

/// The axis: whole tens around the values, at least 30 degrees.
fn axis(lines: &[Line]) -> (f32, f32) {
    let cells = || lines.iter().filter(|l| l.on).flat_map(|l| l.cells.iter());
    let lo = cells().map(|(_, c)| c.min).fold(f32::MAX, f32::min);
    let hi = cells().map(|(_, c)| c.max).fold(f32::MIN, f32::max);
    if lo > hi {
        return (20.0, 80.0);
    }
    let (lo, hi) = ((lo / 10.0).floor() * 10.0, (hi / 10.0).ceil() * 10.0);
    (lo, hi.max(lo + 30.0))
}

impl Ui<'_> {
    fn f(&self, dip: f32, weight: i32) -> FontSpec {
        crate::pagewin::font(self.t, dip, weight)
    }

    fn card(&mut self, x: i32, y: i32, w: i32, h: i32) {
        crate::pagewin::card(self.c, self.t, self.pal, x, y, w, h);
    }

    fn label(&mut self, text: &str) -> i32 {
        let f = self.f(10.0, FW_SEMIBOLD);
        self.c.draw_text(&text.to_uppercase(), self.x, self.y, f, self.t.dim).1
    }

    /// Heading, since when it records, the tabs on the right.
    fn head(&mut self, tab: Tab, since: Option<traffic::Day>, recording: bool) {
        let hf = FontSpec { px: self.t.s(22.0 * self.t.title_scale), weight: FW_SEMIBOLD };
        let (_, hh) = self.c.draw_text(&t("temps.title"), self.x, self.y, hf, self.t.text);
        let mut sub = since.map_or_else(|| t("temps.nothing_yet"), |d| tf("temps.since", &[("date", &traffic::date_text(d))]));
        if !recording {
            sub = format!("{sub} \u{00B7} {}", t("temps.paused"));
        }
        let (_, sh) = self.c.draw_text(&sub, self.x, self.y + hh, self.f(11.5, FW_NORMAL), self.t.dim);
        let labels: Vec<String> = TABS.iter().map(|(_, k)| t(k)).collect();
        let selected = TABS.iter().position(|x| x.0 == tab);
        for (r, (tab, _)) in crate::pagewin::tabs(self.c, self.t, self.pal, self.mouse, self.x + self.w, self.y + self.t.s(4.0), &labels, selected).into_iter().zip(TABS) {
            self.hits.push((r, Effect::Tab(tab)));
        }
        self.y += hh + sh + self.t.s(14.0);
    }

    /// One tile per line: now, average and highest of the period; a click shows or hides it.
    fn tiles(&mut self, lines: &[Line], step: Minute) {
        if lines.is_empty() {
            return;
        }
        let gap = self.t.s(10.0);
        let cols = lines.len().clamp(3, 4) as i32;
        let tw = (self.w - gap * (cols - 1)) / cols;
        let (lf, bf, sf) = (self.f(11.0, FW_NORMAL), self.f(18.0, FW_SEMIBOLD), self.f(10.0, FW_NORMAL));
        let h_of = |c: &mut Canvas, f| c.measure_text("X", f).1;
        let (lh, bh, sh) = (h_of(self.c, lf), h_of(self.c, bf), h_of(self.c, sf));
        let p = self.t.s(14.0);
        let th = lh + bh + sh * 2 + self.t.s(20.0);
        for (i, l) in lines.iter().enumerate() {
            let x = self.x + (i as i32 % cols) * (tw + gap);
            let y = self.y + (i as i32 / cols) * (th + gap);
            let r = RECT { left: x, top: y, right: x + tw, bottom: y + th };
            self.card(x, y, tw, th);
            if self.mouse.is_some_and(|(mx, my)| rect_has(&r, mx, my)) {
                self.c.fill_round_rect(x, y, tw, th, self.t.s(7.0) as f32, self.t.text.alpha(0.04));
            }
            let fade = |c: Color| if l.on { c } else { c.alpha(0.45) };
            let mut ty = y + self.t.s(10.0);
            let dot = self.t.s(4.0);
            self.c.fill_circle((x + p + dot) as f32, ty as f32 + lh as f32 / 2.0, dot as f32, fade(l.color));
            let nx = x + p + dot * 2 + self.t.s(7.0);
            self.c.draw_text_clipped(&l.name, nx, ty, x + tw - p - nx, lf, fade(self.t.dim));
            ty += lh;
            self.c.draw_text(&l.now.map_or("\u{2013}".into(), deg), x + p, ty, bf, fade(self.t.minor));
            ty += bh;
            let top = l.cells.iter().max_by(|a, b| a.1.max.total_cmp(&b.1.max));
            let notes = match top {
                Some((at, c)) => {
                    let (sum, n) = l.cells.iter().fold((0.0f64, 0.0f64), |(s, n), (_, c)| (s + c.avg as f64 * c.n as f64, n + c.n as f64));
                    [tf("temps.avg_max", &[("avg", &format!("{:.0}", sum / n.max(1.0))), ("max", &deg(c.max))]), when(*at, step, step == 10)]
                }
                None => [t("temps.no_data"), String::new()],
            };
            for note in notes {
                self.c.draw_text_clipped(&note, x + p, ty, tw - p * 2, sf, fade(self.t.dim));
                ty += sh;
            }
            self.hits.push((r, Effect::Series(l.id.clone())));
        }
        let rows = (lines.len() as i32 + cols - 1) / cols;
        self.y += rows * (th + gap) - gap + self.t.s(18.0);
    }

    /// The lines; where they are, for the pointer.
    fn chart(&mut self, lines: &[Line], tab: Tab, span: (Minute, Minute), step: Minute) -> RECT {
        let (x0, y, w, h) = (self.x, self.y, self.w, self.t.s(280.0));
        self.card(x0, y, w, h);
        self.y += h;
        let pad = self.t.s(12.0);
        let (cx, cy) = (x0 + pad, y + pad);
        let (cw, ch) = (w - pad * 2 - self.t.s(44.0), h - pad * 2 - self.t.s(18.0));
        let area = RECT { left: cx, top: cy, right: cx + cw, bottom: cy + ch };
        let (lo, hi) = axis(lines);
        let af = self.f(9.5, FW_NORMAL);
        let y_of = |v: f32| (cy + ch) as f32 - ch as f32 * (v - lo) / (hi - lo);
        let x_of = |at: f32| cx as f32 + cw as f32 * (at - span.0 as f32) / (span.1 - span.0) as f32;
        let tick = if hi - lo > 60.0 { 20 } else { 10 };
        for v in (lo as i32..=hi as i32).step_by(tick) {
            let gy = y_of(v as f32).round() as i32;
            self.c.fill_rect(cx, gy, cw, 1, self.t.dim.alpha(if v == lo as i32 { 0.3 } else { 0.12 }));
            let s = format!("{v}\u{00B0}");
            let th = self.c.measure_text(&s, af).1;
            self.c.draw_text(&s, cx + cw + self.t.s(8.0), gy - th / 2, af, self.t.dim);
        }
        self.time_axis(tab, span, area, &x_of);
        let shown: Vec<&Line> = lines.iter().filter(|l| l.on && !l.cells.is_empty()).collect();
        if shown.is_empty() {
            // (values there, but every line switched off: only the grid)
            if lines.iter().any(|l| !l.cells.is_empty()) {
                return area;
            }
            let f = self.f(12.0, FW_NORMAL);
            let text = t("temps.no_data");
            let (tw, th) = self.c.measure_text(&text, f);
            self.c.draw_text(&text, cx + (cw - tw) / 2, cy + (ch - th) / 2, f, self.t.dim);
            return area;
        }
        // the middle of the step
        let mid = |at: Minute| x_of(at as f32 + step as f32 / 2.0);
        let lw = (1.6 * self.t.scale).max(1.0);
        for l in &shown {
            // from the lowest to the highest, faint behind few lines only
            if shown.len() <= 3 {
                for p in l.cells.windows(2).filter(|p| p[1].0 - p[0].0 == step) {
                    let (a, b) = (mid(p[0].0), mid(p[1].0));
                    for px in a.round() as i32..b.round() as i32 {
                        let k = ((px as f32 - a) / (b - a).max(1.0)).clamp(0.0, 1.0);
                        let at = |f: fn(&Cell) -> f32| f(&p[0].1) + (f(&p[1].1) - f(&p[0].1)) * k;
                        let (top, bottom) = (y_of(at(|c| c.max)).round() as i32, y_of(at(|c| c.min)).round() as i32);
                        self.c.fill_rect(px, top, 1, (bottom - top).max(0), l.color.alpha(0.14));
                    }
                }
            }
            for (i, (at, c)) in l.cells.iter().enumerate() {
                let (px, py) = (mid(*at), y_of(c.avg));
                // (a gap: the PC was off)
                let next = l.cells.get(i + 1).filter(|n| n.0 - at == step);
                let joined = i > 0 && at - l.cells[i - 1].0 == step;
                match next {
                    Some((n, c)) => self.c.draw_line(px, py, mid(*n), y_of(c.avg), lw, l.color),
                    None if !joined => self.c.fill_circle(px, py, lw * 1.3, l.color),
                    None => {}
                }
            }
        }
        if let Some((mx, _)) = self.mouse.filter(|(mx, my)| rect_has(&area, *mx, *my)) {
            let at = span.0 + ((mx - cx) as i64 * (span.1 - span.0) as i64 / cw.max(1) as i64) as Minute;
            self.tip(&shown, at.div_euclid(step) * step, step, tab, area, mid(at.div_euclid(step) * step).round() as i32);
        }
        area
    }

    /// Hours, weekdays, days or months under the chart, a faint line where each begins.
    fn time_axis(&mut self, tab: Tab, span: (Minute, Minute), area: RECT, x_of: &dyn Fn(f32) -> f32) {
        let (from, to) = (span.0 / DAY, span.1 / DAY);
        let marks: Vec<(Minute, Minute, String)> = match tab {
            Tab::Day => (0..8).map(|i| (span.0 + i * 180, span.0 + i * 180, clock_text(i as u32 * 180))).collect(),
            Tab::Week => (from..to).map(|d| (d * DAY, d * DAY + DAY / 2, weekday_name(d))).collect(),
            Tab::Year => (0..12).map(|i| traffic::add_months(from, i)).map(|m| (m * DAY, (m + traffic::add_months(m, 1)) * DAY / 2, traffic::month_name(traffic::date_of(m).1, true))).collect(),
            _ => (from..to).map(|d| (d * DAY, d * DAY + DAY / 2, traffic::date_of(d).2.to_string())).collect(),
        };
        let f = self.f(9.5, FW_NORMAL);
        let widest = marks.iter().map(|m| self.c.measure_text(&m.2, f).0).max().unwrap_or(1) + self.t.s(8.0);
        let slot = (area.right - area.left) as f32 / marks.len().max(1) as f32;
        let every = ((widest as f32 / slot).ceil() as usize).max(1);
        for (start, middle, text) in marks.iter().step_by(every) {
            let gx = x_of(*start as f32).round() as i32;
            self.c.fill_rect(gx, area.top, 1, area.bottom - area.top, self.t.dim.alpha(0.08));
            let tw = self.c.measure_text(text, f).0;
            let lx = (x_of(*middle as f32).round() as i32 - tw / 2).max(area.left);
            self.c.draw_text(text, lx, area.bottom + self.t.s(4.0), f, self.t.dim);
        }
    }

    /// The values under the pointer: average, lowest to highest.
    fn tip(&mut self, lines: &[&Line], at: Minute, step: Minute, tab: Tab, area: RECT, gx: i32) {
        self.c.fill_rect(gx, area.top, 1, area.bottom - area.top, self.t.text.alpha(0.35));
        let rows: Vec<(Color, &str, String)> = lines
            .iter()
            .filter_map(|l| l.cells.iter().find(|c| c.0 == at).map(|(_, c)| (l.color, l.name.as_str(), format!("{} ({:.0}\u{2013}{:.0})", deg(c.avg), c.min, c.max))))
            .collect();
        let (f, fb) = (self.f(10.5, FW_NORMAL), self.f(10.5, FW_SEMIBOLD));
        let head = when(at, step, tab == Tab::Day);
        let (hw, lh) = self.c.measure_text(&head, fb);
        let (p, dot) = (self.t.s(8.0), self.t.s(12.0));
        let name_w = rows.iter().map(|r| self.c.measure_text(r.1, f).0).max().unwrap_or(0).min(self.t.s(200.0));
        let value_w = rows.iter().map(|r| self.c.measure_text(&r.2, f).0).max().unwrap_or(0);
        let w = hw.max(if rows.is_empty() { 0 } else { dot + name_w + self.t.s(12.0) + value_w }) + p * 2;
        let h = lh * (rows.len() as i32 + 1) + p * 2;
        // beside the line, on the side with room
        let x = if gx + self.t.s(10.0) + w <= area.right { gx + self.t.s(10.0) } else { (gx - self.t.s(10.0) - w).max(area.left) };
        let y = area.top + self.t.s(4.0);
        let bg = if self.t.light { Color::rgb(0xFF, 0xFF, 0xFF) } else { Color::rgb(0x38, 0x38, 0x38) };
        self.c.fill_round_rect(x, y, w, h, self.t.s(5.0) as f32, bg);
        self.c.stroke_round_rect_r(x, y, w, h, self.t.s(5.0) as f32, self.t.dim.alpha(0.5));
        self.c.draw_text(&head, x + p, y + p, fb, self.t.text);
        for (i, (color, name, value)) in rows.iter().enumerate() {
            let ty = y + p + lh * (i as i32 + 1);
            self.c.fill_circle((x + p) as f32 + self.t.s(4.0) as f32, ty as f32 + lh as f32 / 2.0, self.t.s(3.5) as f32, *color);
            self.c.draw_text_clipped(name, x + p + dot, ty, name_w, f, self.t.dim);
            let vw = self.c.measure_text(value, f).0;
            self.c.draw_text(value, x + w - p - vw, ty, f, self.t.text);
        }
    }

    /// What is recorded, and the button to forget it.
    fn foot(&mut self, something: bool) {
        self.y += self.t.s(12.0);
        let label = t("temps.clear");
        let bw = if something { self.c.measure_text(&label, self.f(12.0, FW_NORMAL)).0 + self.t.s(28.0) } else { 0 };
        let f = self.f(10.5, FW_NORMAL);
        let top = self.y;
        for line in self.c.wrap(&t("temps.note"), f, self.w - bw - self.t.s(24.0)) {
            self.y += self.c.draw_text(&line, self.x, self.y, f, self.t.dim).1;
        }
        if something {
            let r = crate::pagewin::button(self.c, self.t, self.pal, self.mouse, self.x + self.w - bw, top, bw, &label, true);
            self.y = self.y.max(r.bottom);
            self.hits.push((r, Effect::Clear));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn line(on: bool, cells: &[(f32, f32)]) -> Line {
        let cells = cells.iter().enumerate().map(|(i, (min, max))| (i as i32 * 10, Cell { min: *min, max: *max, avg: *min, n: 1 })).collect();
        Line { id: String::new(), name: String::new(), color: Color::rgb(0, 0, 0), now: None, on, cells }
    }

    #[test]
    fn the_axis_holds_every_line_shown() {
        assert_eq!(axis(&[line(true, &[(38.0, 71.0)]), line(true, &[(31.0, 44.0)])]), (30.0, 80.0));
        // a line switched off does not stretch it; a flat one keeps some height
        assert_eq!(axis(&[line(true, &[(41.0, 42.0)]), line(false, &[(20.0, 99.0)])]), (40.0, 70.0));
        assert_eq!(axis(&[]), (20.0, 80.0));
    }

    #[test]
    fn a_step_is_named_by_its_length() {
        let at = 20_000 * DAY + 860;
        assert_eq!(when(at, 10, true), clock_text(860));
        assert!(when(at, 60, false).ends_with(&clock_text(860)));
        assert!(!when(at, DAY, false).contains(&clock_text(860)));
    }
}
