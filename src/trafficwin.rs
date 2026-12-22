//! The traffic statistics window: what the adapters moved per hour, day, week, month and year
//! (`traffic`). Immediate mode on the canvas; menus and dialogs run outside the app borrow
//! (see `trafficwin_wndproc` in main.rs).

use crate::canvas::{Canvas, Color, FontSpec, FW_NORMAL, FW_SEMIBOLD};
use crate::config::Config;
use crate::i18n::{t, tf};
use crate::pagewin::{rect_has, Page, PageWin, Palette};
use crate::traffic::{self, Day};
use crate::util::{format_bytes_rate, format_volume as format_bytes, pcwstr, wide};
use crate::widgets::Theme;
use windows::Win32::Foundation::{HINSTANCE, HWND, POINT, RECT};
use windows::Win32::UI::WindowsAndMessaging::*;

const W_DIP: f32 = 920.0;
const H_DIP: f32 = 720.0;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Tab {
    Day,
    Week,
    Month,
    Year,
    All,
}

const TABS: [(Tab, &str); 5] = [(Tab::Day, "traffic.tab_day"), (Tab::Week, "traffic.tab_week"), (Tab::Month, "traffic.tab_month"), (Tab::Year, "traffic.tab_year"), (Tab::All, "traffic.tab_all")];

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum View {
    Bars,
    Line,
    Table,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Menu {
    Adapter,
    Direction,
    Range,
    View,
    Cap,
    Reset,
}

/// What a click does.
#[derive(Clone, Copy)]
pub enum Effect {
    Tab(Tab),
    /// one period back (-1) or forward (+1)
    Nav(i32),
    Menu(Menu),
    ClearFilters,
    Export,
}

/// One entry of a popup menu: id 0 is a separator.
pub struct Item {
    pub id: usize,
    pub label: String,
    pub checked: bool,
    pub enabled: bool,
}

fn item(id: usize, label: String, checked: bool) -> Item {
    Item { id, label, checked, enabled: true }
}

/// What a menu choice asks the app to do.
pub enum Outcome {
    None,
    /// change the config (data volume)
    Cfg(Box<dyn Fn(&mut Config)>),
    /// forget a range (None = everything) after the user confirmed `question`
    Reset(Option<(Day, Day)>, String),
}

struct Hit {
    rect: RECT,
    effect: Effect,
}

/// One bar of the chart.
struct Bucket {
    label: String,
    tip: String,
    rx: u64,
    tx: u64,
    from: Day,
}

/// Where the chart was drawn: its area and per bucket the x span and the day it stands for.
struct ChartGeom {
    top: i32,
    bottom: i32,
    slots: Vec<(i32, i32, Day)>,
    /// one bucket per day: a drag picks a range
    days: bool,
}

pub struct TrafficWin {
    pub page: PageWin,
    tab: Tab,
    /// periods back from the current one (0 = this day / week / month / year)
    offset: i32,
    /// a range picked in the Zeitraum menu or by dragging over the chart
    custom: Option<(Day, Day)>,
    /// one adapter (its name) or all
    adapter: Option<String>,
    /// 0 both directions, 1 received only, 2 sent only
    dir: u8,
    view: View,
    hits: Vec<Hit>,
    chart: Option<ChartGeom>,
    /// drag over the chart: first and current slot
    drag: Option<(usize, usize)>,
}

/// "Mo", "Di", … (0 = Monday)
fn weekday_name(d: Day) -> String {
    let w = traffic::weekday(d) as usize;
    t("traffic.weekdays").split(',').nth(w).map(|s| s.trim().to_string()).unwrap_or_default()
}

/// "03.11.–02.12.2026"
fn range_text(from: Day, to: Day) -> String {
    if from == to {
        return traffic::date_text(from);
    }
    format!("{} \u{2013} {}", traffic::date_text(from), traffic::date_text(to))
}

/// The list separator of the Windows region (Excel splits CSV columns by it): ";" where the
/// comma is the decimal sign (German format), "," elsewhere; the language of this program's
/// own texts has nothing to do with it.
fn list_separator() -> char {
    use windows::Win32::Globalization::{GetLocaleInfoEx, LOCALE_SLIST};
    let mut buf = [0u16; 8];
    let n = unsafe { GetLocaleInfoEx(windows::core::PCWSTR::null(), LOCALE_SLIST, Some(&mut buf)) };
    match String::from_utf16_lossy(&buf[..(n.max(1) as usize - 1).min(buf.len())]).as_str() {
        ";" => ';',
        "\t" => '\t',
        _ => ',',
    }
}

/// A rounded-up axis maximum in the units the volumes are shown in (1000 steps, as providers
/// count): 1, 4, 8, 20, 40, 100, 200, 400 of a unit, so the quarter lines read as round numbers
/// too in the precision shown ("2 MB" for a quarter of 8 MB, not "3 MB" for 2.5 of 10); at least
/// 4 KB, as smaller amounts would all read "0 KB".
fn nice_max(v: u64) -> u64 {
    if v == 0 {
        return 1000 * 1000;
    }
    let v = v.max(4000);
    let mut unit: u64 = 1;
    while v / unit >= 1000 {
        unit *= 1000;
    }
    let n = v.div_ceil(unit);
    let m = [1u64, 4, 8, 20, 40, 100, 200, 400, 1000].into_iter().find(|m| *m >= n).unwrap_or(1000);
    m * unit
}

/// "12,3 MB/s (98 Mbit/s) · 04.12.2026" without the part in brackets.
fn without_brackets(s: &str) -> String {
    match (s.find(" ("), s.find(')')) {
        (Some(a), Some(b)) if a < b => format!("{}{}", &s[..a], &s[b + 1..]),
        _ => s.to_string(),
    }
}

/// "12,3 MB/s · 04.12.2026 14:05" or, `date_first`, "05.11.2026 · 29,5 GB": the amount only.
fn without_date(s: &str, date_first: bool) -> String {
    match s.split_once(" \u{00B7} ") {
        Some((a, b)) => if date_first { b } else { a }.to_string(),
        None => s.to_string(),
    }
}

impl Page for TrafficWin {
    const MIN: (i32, i32) = (760, 480);
    fn page(&mut self) -> &mut PageWin {
        &mut self.page
    }
    /// Mouse moved: repainted when what is under the pointer changes (a button, a bar: its tip
    /// sits over the bar, not at the pointer; the scroll bar) or while dragging; not for every
    /// move.
    fn mouse_move(&mut self, x: i32, y: i32) {
        let under = |w: &Self, m: Option<(i32, i32)>| m.map(|(mx, my)| (w.hit_index(mx, my), w.slot_at(mx, my, false), w.page.bar.over(mx, my)));
        let before = under(self, self.page.mouse);
        self.page.mouse = Some((x, y));
        if let Some(s) = self.page.bar.drag_to(y) {
            self.page.scroll = s;
        }
        if let Some((a, _)) = self.drag {
            if let Some(b) = self.slot_at(x, y, true) {
                self.drag = Some((a, b));
            }
        }
        let now = under(self, self.page.mouse);
        if now != before || self.drag.is_some() || self.page.bar.dragging() {
            self.page.invalidate();
        }
    }
    fn mouse_leave(&mut self) {
        if self.drag.is_none() {
            self.page.mouse = None;
            self.page.invalidate();
        }
    }
    /// Button up after a drag: the days dragged over become the range.
    fn release(&mut self) {
        if self.page.bar.release() {
            self.page.invalidate();
        }
        let Some((a, b)) = self.drag.take() else { return };
        // let go outside the window: no move or leave follows, so no highlight may stay
        let mut rc = RECT::default();
        unsafe {
            let _ = GetClientRect(self.page.hwnd, &mut rc);
        }
        if self.page.mouse.is_some_and(|(x, y)| x < rc.left || y < rc.top || x >= rc.right || y >= rc.bottom) {
            self.page.mouse = None;
        }
        if a != b {
            if let Some(g) = &self.chart {
                let (a, b) = (a.min(b), a.max(b));
                if let (Some(from), Some(to)) = (g.slots.get(a), g.slots.get(b)) {
                    self.custom = Some((from.2, to.2));
                    self.page.scroll = 0;
                }
            }
        }
        self.page.invalidate();
    }
    fn cancel(&mut self) {
        if self.drag.take().is_some() {
            self.page.invalidate();
        }
        self.release();
    }
    fn over_control(&self, x: i32, y: i32) -> bool {
        self.hit_index(x, y).is_some()
    }
    fn hide(&mut self) {
        self.page.hide();
        self.drag = None;
    }
}

impl TrafficWin {
    pub fn new(hinstance: HINSTANCE, class: &str) -> Option<Self> {
        let page = PageWin::new(hinstance, class, &t("traffic.title"), (W_DIP, H_DIP), <Self as Page>::MIN)?;
        Some(Self { page, tab: Tab::Month, offset: 0, custom: None, adapter: None, dir: 0, view: View::Bars, hits: Vec::new(), chart: None, drag: None })
    }

    /// Bring the window up. A window that opens is laid out first, so it appears at the height
    /// of its page at once (no blank strip that only the first paint takes away).
    pub fn show(&mut self, light: bool, base: &Theme, cfg: &Config) {
        if self.page.open(&t("traffic.title"), light, cfg.traffic_font_scale, &cfg.traffic_window) {
            self.page.scroll = 0;
            self.render(base, cfg, false);
        }
        self.page.front();
    }


    fn hit_index(&self, x: i32, y: i32) -> Option<usize> {
        self.hits.iter().position(|h| rect_has(&h.rect, x, y))
    }


    fn slot_at(&self, x: i32, y: i32, clamp: bool) -> Option<usize> {
        let g = self.chart.as_ref()?;
        if !clamp && (y < g.top || y >= g.bottom) {
            return None;
        }
        let i = g.slots.iter().position(|(a, b, _)| x >= *a && x < *b);
        match i {
            Some(i) => Some(i),
            None if clamp && !g.slots.is_empty() => Some(if x < g.slots[0].0 { 0 } else { g.slots.len() - 1 }),
            None => None,
        }
    }



    /// Button down: starts a drag over a chart of days (true: the window takes the mouse), else
    /// the effect of the control under the pointer.
    pub fn press(&mut self, x: i32, y: i32) -> (bool, Option<Effect>) {
        let page = self.page.page_step();
        if self.page.bar.press(x, y, &mut self.page.scroll, page) {
            self.page.invalidate();
            return (self.page.bar.dragging(), None);
        }
        if let Some(i) = self.hit_index(x, y) {
            // kept: a menu closed with Esc does not paint again, the chip must stay clickable
            let effect = self.hits[i].effect;
            return (false, self.local(effect));
        }
        if self.chart.as_ref().is_some_and(|g| g.days) {
            if let Some(i) = self.slot_at(x, y, false) {
                self.drag = Some((i, i));
                return (true, None);
            }
        }
        (false, None)
    }


    /// Effects the window handles itself; the rest goes to the app.
    fn local(&mut self, e: Effect) -> Option<Effect> {
        match e {
            Effect::Tab(tab) => {
                self.tab = tab;
                self.offset = 0;
                self.custom = None;
            }
            Effect::Nav(d) => {
                if self.custom.is_some() {
                    // a custom range steps by its own length
                    let (a, b) = self.custom.unwrap_or_default();
                    let len = b - a + 1;
                    let today = traffic::now_local().0;
                    let (na, nb) = (a + d * len, b + d * len);
                    if nb <= today {
                        self.custom = Some((na, nb));
                    } else {
                        self.custom = Some((today - len + 1, today));
                    }
                } else {
                    self.offset = (self.offset + d).min(0);
                }
            }
            Effect::ClearFilters => {
                self.adapter = None;
                self.dir = 0;
                self.custom = None;
                self.view = View::Bars;
                self.offset = 0;
            }
            other => return Some(other),
        }
        self.page.invalidate();
        None
    }

    /// The adapter filter as the store's ids: by name, as the ids change when the file is read
    /// late (it was locked at the start) and its order wins.
    fn keep<'a>(&'a self, st: &'a traffic::Store) -> impl Fn(u16) -> bool + 'a {
        let only = self.adapter.as_ref().map(|n| st.adapters.iter().position(|a| a == n));
        move |a| match only {
            None => true,
            Some(id) => id == Some(a as usize),
        }
    }

    /// The period shown: (from, to, heading).
    fn period(&self, today: Day, since: Day) -> (Day, Day, String) {
        if let Some((a, b)) = self.custom {
            return (a, b, range_text(a, b));
        }
        match self.tab {
            Tab::Day => {
                let d = today + self.offset;
                let head = if self.offset == 0 { t("traffic.today") } else { format!("{}, {}", weekday_name(d), traffic::date_text(d)) };
                (d, d, head)
            }
            Tab::Week => {
                let monday = today - traffic::weekday(today) as Day + 7 * self.offset;
                (monday, monday + 6, range_text(monday, monday + 6))
            }
            Tab::Month => {
                let m = traffic::add_months(traffic::month_start(today), self.offset);
                let (y, mo, _) = traffic::date_of(m);
                (m, traffic::add_months(m, 1) - 1, format!("{} {y}", traffic::month_name(mo, false)))
            }
            Tab::Year => {
                let y = traffic::date_of(today).0 + self.offset;
                (traffic::day_of(y, 1, 1), traffic::day_of(y, 12, 31), y.to_string())
            }
            Tab::All => (since.min(today), today, t("traffic.all_time")),
        }
    }

    fn buckets(&self, st: &traffic::Store, from: Day, to: Day, today: Day) -> Vec<Bucket> {
        let keep = self.keep(st);
        if from == to && st.has_hours(from, today) {
            return st
                .per_hour(from, &keep)
                .into_iter()
                .map(|(h, rx, tx)| Bucket { label: h.to_string(), tip: tf("traffic.hour_tip", &[("h", &h.to_string()), ("h2", &(h + 1).to_string())]), rx, tx, from })
                .collect();
        }
        if to - from <= 62 {
            return st
                .per_day(from, to, &keep)
                .into_iter()
                .map(|(d, rx, tx)| {
                    let (_, _, dd) = traffic::date_of(d);
                    Bucket { label: tf("traffic.day_label", &[("d", &dd.to_string())]), tip: format!("{}, {}", weekday_name(d), traffic::date_text(d)), rx, tx, from: d }
                })
                .collect();
        }
        st.per_month(from, to, &keep)
            .into_iter()
            .map(|(m, rx, tx)| {
                let (y, mo, _) = traffic::date_of(m);
                let label = if self.tab == Tab::Year && self.custom.is_none() { traffic::month_name(mo, true) } else { format!("{} {}", traffic::month_name(mo, true), y % 100) };
                // a month cut by the period: its days, not the month's name (it holds only part of
                // it); the running month is whole so far
                let last = traffic::add_months(m, 1) - 1;
                let tip = if m < from || (last > to && to < today) { range_text(m.max(from), last.min(to)) } else { format!("{} {y}", traffic::month_name(mo, false)) };
                Bucket { label, tip, rx, tx, from: m }
            })
            .collect()
    }

    /// The amount the direction filter counts.
    fn amount(&self, rx: u64, tx: u64) -> u64 {
        match self.dir {
            1 => rx,
            2 => tx,
            _ => rx + tx,
        }
    }

    pub fn paint(&mut self, base: &Theme, cfg: &Config) {
        self.render(base, cfg, true);
    }

    /// Lay the page out on the canvas and fit the height when asked; `present` = paint it into
    /// the window (WM_PAINT), else only measure.
    fn render(&mut self, base: &Theme, cfg: &Config, present: bool) {
        // the window has its own text size: the whole page grows with it
        let Some(mut f) = self.page.begin(base, cfg.traffic_font_scale) else { return };
        let (w, h, pad) = (f.w, f.h, f.pad);
        self.hits.clear();
        let mut chart = None;
        let mut hits = Vec::new();
        // a copy: painting holds no lock the sampling waits on every second
        let st = traffic::with(|st| st.clone());
        let end = {
            let mut ui = Ui { c: &mut f.canvas, t: &f.th, pal: &f.pal, x: pad, w: w - pad * 2, y: f.th.s(18.0) - self.page.scroll, hits: &mut hits, mouse: self.page.mouse };
            draw(&mut ui, self, &st, cfg, &mut chart);
            ui.y + self.page.scroll
        };
        self.page.bar.draw(&mut f.canvas, f.th.scale, f.th.text, w, 0, h, end + pad, self.page.scroll, self.page.mouse);
        self.hits = hits;
        self.chart = chart;
        if let Some(dir) = crate::util::debug_dump().filter(|_| present) {
            let _ = f.canvas.save_bmp(&std::path::Path::new(&dir).join("traffic.bmp"));
        }
        self.page.finish(f, end, present);
    }

    /// The entries of a menu.
    pub fn menu_items(&self, menu: Menu, cfg: &Config) -> Vec<Item> {
        let sep = || Item { id: 0, label: String::new(), checked: false, enabled: true };
        match menu {
            Menu::Adapter => {
                let mut v = vec![item(1, t("traffic.all_adapters"), self.adapter.is_none()), sep()];
                let names = traffic::with(|st| st.adapters.clone());
                for (i, n) in names.iter().enumerate() {
                    v.push(item(10 + i, n.clone(), self.adapter.as_ref() == Some(n)));
                }
                v
            }
            Menu::Direction => vec![item(1, t("traffic.dir_both"), self.dir == 0), item(2, t("traffic.dir_rx"), self.dir == 1), item(3, t("traffic.dir_tx"), self.dir == 2)],
            Menu::View => vec![item(1, t("traffic.view_bars"), self.view == View::Bars), item(2, t("traffic.view_line"), self.view == View::Line), item(3, t("traffic.view_table"), self.view == View::Table)],
            Menu::Range => {
                let mut v = vec![
                    item(1, t("traffic.range_period"), self.custom.is_none()),
                    sep(),
                    item(2, tf("traffic.range_last", &[("n", "7")]), false),
                    item(3, tf("traffic.range_last", &[("n", "30")]), false),
                    item(4, tf("traffic.range_last", &[("n", "90")]), false),
                    item(5, tf("traffic.range_last", &[("n", "365")]), false),
                    sep(),
                ];
                v.push(Item { id: 6, label: t("traffic.range_drag"), checked: false, enabled: false });
                v
            }
            Menu::Cap => {
                let mut v = vec![item(1, t("traffic.cap_off"), cfg.traffic_cap_gb == 0), sep()];
                for (i, gb) in CAPS.iter().enumerate() {
                    v.push(item(10 + i, format!("{gb} GB"), cfg.traffic_cap_gb == *gb));
                }
                v.push(sep());
                for (i, d) in CAP_DAYS.iter().enumerate() {
                    v.push(item(100 + i, tf("traffic.cap_day", &[("d", &d.to_string())]), cfg.traffic_cap_day == *d));
                }
                v
            }
            Menu::Reset => vec![item(1, t("traffic.reset_period"), false), item(2, t("traffic.reset_month"), false), sep(), item(3, t("traffic.reset_all"), false)],
        }
    }

    /// Carry out a menu choice (`label`: the entry's text); returns what the app must do.
    pub fn choose(&mut self, menu: Menu, id: usize, label: &str) -> Outcome {
        let today = traffic::now_local().0;
        let out = match menu {
            Menu::Adapter => {
                // by the name shown: the file read late while the menu was open changes the order
                self.adapter = (id >= 10).then(|| label.to_string());
                Outcome::None
            }
            Menu::Direction => {
                self.dir = (id as u8).saturating_sub(1).min(2);
                Outcome::None
            }
            Menu::View => {
                self.view = match id {
                    2 => View::Line,
                    3 => View::Table,
                    _ => View::Bars,
                };
                Outcome::None
            }
            Menu::Range => {
                self.custom = match id {
                    2 => Some((today - 6, today)),
                    3 => Some((today - 29, today)),
                    4 => Some((today - 89, today)),
                    5 => Some((today - 364, today)),
                    _ => None,
                };
                Outcome::None
            }
            Menu::Cap => {
                if id == 1 {
                    Outcome::Cfg(Box::new(|c: &mut Config| c.traffic_cap_gb = 0))
                } else if (10..10 + CAPS.len()).contains(&id) {
                    let gb = CAPS[id - 10];
                    Outcome::Cfg(Box::new(move |c: &mut Config| c.traffic_cap_gb = gb))
                } else if id >= 100 {
                    let d = CAP_DAYS.get(id - 100).copied().unwrap_or(1);
                    Outcome::Cfg(Box::new(move |c: &mut Config| c.traffic_cap_day = d))
                } else {
                    Outcome::None
                }
            }
            Menu::Reset => {
                let since = traffic::with(|st| st.since).unwrap_or(today);
                let (from, to, head) = self.period(today, since);
                // a range goes for every adapter: said when the view shows only one
                let only: Option<String> = self.adapter.clone();
                let all = |q: String| match &only {
                    Some(name) => format!("{q}\n\n{}", tf("traffic.reset_all_adapters", &[("adapter", name.as_str())])),
                    None => q,
                };
                match id {
                    1 => Outcome::Reset(Some((from, to)), all(tf("traffic.reset_ask_range", &[("range", &head)]))),
                    2 => {
                        let m = traffic::month_start(today);
                        Outcome::Reset(Some((m, today)), all(t("traffic.reset_ask_month")))
                    }
                    3 => Outcome::Reset(None, t("traffic.reset_ask_all")),
                    _ => Outcome::None,
                }
            }
        };
        self.page.invalidate();
        out
    }

    /// The CSV of the period and adapter shown, and a file name for it.
    pub fn export_csv(&self) -> (String, String) {
        let today = traffic::now_local().0;
        let sep = list_separator();
        let header = [t("traffic.csv_date"), t("traffic.csv_adapter"), t("traffic.csv_rx"), t("traffic.csv_tx")];
        let header = [header[0].as_str(), header[1].as_str(), header[2].as_str(), header[3].as_str()];
        traffic::with(|st| {
            let since = st.since.unwrap_or(today);
            let (from, to, _) = self.period(today, since);
            let keep = self.keep(st);
            let text = st.csv(from, to.min(today), &keep, sep, header);
            (text, format!("traffic_{}_{}.csv", traffic::iso(from), traffic::iso(to.min(today))))
        })
    }
}

/// The data-volume choices in GB.
const CAPS: [u32; 8] = [10, 25, 50, 100, 250, 500, 1000, 2000];
/// The days of the month a data-volume period can start on.
const CAP_DAYS: [u32; 7] = [1, 5, 10, 15, 20, 25, 28];

struct Ui<'a> {
    c: &'a mut Canvas,
    t: &'a Theme,
    pal: &'a Palette,
    x: i32,
    w: i32,
    y: i32,
    hits: &'a mut Vec<Hit>,
    mouse: Option<(i32, i32)>,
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

    /// Dim upper-case heading at (x, y); returns its height.
    fn label(&mut self, text: &str, x: i32, y: i32) -> i32 {
        let f = self.f(10.0, FW_SEMIBOLD);
        self.c.draw_text(&text.to_uppercase(), x, y, f, self.t.dim).1
    }

    /// A chip "Name: Value ▾" at x; returns its width.
    fn chip_w(&mut self, name: &str, value: &str) -> i32 {
        let f = self.f(11.5, FW_NORMAL);
        let fb = self.f(11.5, FW_SEMIBOLD);
        let nw = self.c.measure_text(&format!("{name}: "), f).0;
        let vw = self.c.measure_text(value, fb).0;
        let aw = self.c.measure_text("\u{25BE}", f).0;
        self.t.s(10.0) * 2 + nw + vw + self.t.s(6.0) + aw
    }

    fn chip(&mut self, x: i32, y: i32, name: &str, value: &str, e: Effect) -> i32 {
        let f = self.f(11.5, FW_NORMAL);
        let fb = self.f(11.5, FW_SEMIBOLD);
        let pad = self.t.s(10.0);
        let h = self.t.s(28.0);
        let w = self.chip_w(name, value);
        let name = format!("{name}: ");
        let (nw, th) = self.c.measure_text(&name, f);
        let vw = self.c.measure_text(value, fb).0;
        let arrow = "\u{25BE}";
        let r = RECT { left: x, top: y, right: x + w, bottom: y + h };
        let rad = self.t.s(5.0) as f32;
        let hov = self.hovered(&r);
        self.c.fill_round_rect(x, y, w, h, rad, if hov { self.t.text.alpha(0.12) } else { self.pal.control });
        self.c.stroke_round_rect_r(x, y, w, h, rad, self.pal.border);
        let ty = y + (h - th) / 2;
        self.c.draw_text(&name, x + pad, ty, f, self.t.dim);
        self.c.draw_text(value, x + pad + nw, ty, fb, self.t.text);
        self.c.draw_text(arrow, x + pad + nw + vw + self.t.s(6.0), ty, f, self.t.dim);
        self.hits.push(Hit { rect: r, effect: e });
        w
    }

    /// A push button at (x, y); `danger` tints it red. Returns its width.
    fn button(&mut self, x: i32, y: i32, w: i32, label: &str, danger: bool, e: Effect) -> i32 {
        let f = self.f(12.0, FW_NORMAL);
        let (tw, th) = self.c.measure_text(label, f);
        let h = self.t.s(32.0);
        let w = w.max(tw + self.t.s(28.0));
        let r = RECT { left: x, top: y, right: x + w, bottom: y + h };
        let rad = self.t.s(5.0) as f32;
        let hov = self.hovered(&r);
        let red = Color::rgb(0xE5, 0x48, 0x48);
        let (bg, col) = if danger { (red.alpha(if hov { 0.30 } else { 0.18 }), if self.t.light { Color::rgb(0xB0, 0x20, 0x20) } else { Color::rgb(0xFF, 0x8A, 0x8A) }) } else { (if hov { self.t.text.alpha(0.14) } else { self.pal.control }, self.t.text) };
        self.c.fill_round_rect(x, y, w, h, rad, bg);
        self.c.stroke_round_rect_r(x, y, w, h, rad, if danger { red.alpha(0.5) } else { self.pal.border });
        self.c.draw_text(label, x + (w - tw) / 2, y + (h - th) / 2, f, col);
        self.hits.push(Hit { rect: r, effect: e });
        w
    }

    /// "↓ 6,4 GB  ↑ 702 MB" at (x, y) in the series colours, per the direction filter.
    fn down_up(&mut self, x: i32, y: i32, rx: u64, tx: u64, dir: u8, f: FontSpec) -> i32 {
        let mut cx = x;
        let mut h = 0;
        if dir != 2 {
            let (w, hh) = self.c.draw_text(&format!("\u{2193} {}", format_bytes(rx)), cx, y, f, self.t.down);
            cx += w + self.t.s(8.0);
            h = hh;
        }
        if dir != 1 {
            let (_, hh) = self.c.draw_text(&format!("\u{2191} {}", format_bytes(tx)), cx, y, f, self.t.up);
            h = hh;
        }
        h
    }
}

fn draw(ui: &mut Ui, win: &TrafficWin, st: &traffic::Store, cfg: &Config, geom: &mut Option<ChartGeom>) {
    let today = traffic::now_local().0;
    let since = st.since.unwrap_or(today);
    let keep = win.keep(st);
    let (x0, w) = (ui.x, ui.w);

    // heading, what is counted, the period tabs on the right
    let hf = FontSpec { px: ui.t.s(22.0 * ui.t.title_scale), weight: FW_SEMIBOLD };
    let (_, hh) = ui.c.draw_text(&t("traffic.title"), x0, ui.y, hf, ui.t.text);
    let adapter_name = win.adapter.clone().unwrap_or_else(|| t("traffic.all_adapters"));
    let sub = if st.since.is_some() { format!("{adapter_name} \u{00B7} {}", tf("traffic.counted_since", &[("date", &traffic::date_text(since))])) } else { t("traffic.nothing_yet") };
    let sf = ui.f(11.5, FW_NORMAL);
    let (_, sh) = ui.c.draw_text(&sub, x0, ui.y + hh, sf, ui.t.dim);
    {
        let f = ui.f(12.0, FW_NORMAL);
        let pad = ui.t.s(12.0);
        let bh = ui.t.s(30.0);
        let labels: Vec<String> = TABS.iter().map(|(_, k)| t(k)).collect();
        let widths: Vec<i32> = labels.iter().map(|l| ui.c.measure_text(l, f).0 + pad * 2).collect();
        let total: i32 = widths.iter().sum();
        let mut x = x0 + w - total;
        let y = ui.y + ui.t.s(4.0);
        let rad = ui.t.s(5.0) as f32;
        ui.c.fill_round_rect(x, y, total, bh, rad, ui.pal.control);
        for (i, (tab, _)) in TABS.iter().enumerate() {
            let r = RECT { left: x, top: y, right: x + widths[i], bottom: y + bh };
            let on = win.custom.is_none() && win.tab == *tab;
            if on {
                ui.c.fill_round_rect(x + 2, y + 2, widths[i] - 4, bh - 4, rad - 1.0, ui.t.accent);
            } else if ui.hovered(&r) {
                ui.c.fill_round_rect(x + 2, y + 2, widths[i] - 4, bh - 4, rad - 1.0, ui.t.text.alpha(0.1));
            }
            let (tw, th) = ui.c.measure_text(&labels[i], f);
            ui.c.draw_text(&labels[i], x + (widths[i] - tw) / 2, y + (bh - th) / 2, f, if on { Color::rgb(255, 255, 255) } else { ui.t.text });
            ui.hits.push(Hit { rect: r, effect: Effect::Tab(*tab) });
            x += widths[i];
        }
    }
    ui.y += hh + sh + ui.t.s(14.0);

    let (from, to, head) = win.period(today, since);
    {
        let mut y = ui.y;
        let f = ui.f(11.5, FW_NORMAL);
        let (lw, lh) = ui.c.measure_text(&t("traffic.filter"), f);
        let ch = ui.t.s(28.0);
        ui.c.draw_text(&t("traffic.filter"), x0, y + (ch - lh) / 2, f, ui.t.dim);
        let gap = ui.t.s(8.0);
        let row_x = x0 + lw + ui.t.s(10.0);
        let mut x = row_x;
        let dir = [t("traffic.dir_both"), t("traffic.dir_rx"), t("traffic.dir_tx")][win.dir as usize].clone();
        let view = match win.view {
            View::Bars => t("traffic.view_bars"),
            View::Line => t("traffic.view_line"),
            View::Table => t("traffic.view_table"),
        };
        let range = head.clone();
        let short_adapter = if adapter_name.chars().count() > 26 { format!("{}\u{2026}", adapter_name.chars().take(25).collect::<String>()) } else { adapter_name.clone() };
        // a field that no longer fits starts a new line (large text, long names)
        let chips = [
            (t("traffic.adapter"), short_adapter, Effect::Menu(Menu::Adapter)),
            (t("traffic.direction"), dir, Effect::Menu(Menu::Direction)),
            (t("traffic.range"), range, Effect::Menu(Menu::Range)),
            (t("traffic.view"), view, Effect::Menu(Menu::View)),
        ];
        for (name, value, e) in chips {
            if x > row_x && x + ui.chip_w(&name, &value) > x0 + w {
                x = row_x;
                y += ch + gap;
            }
            x += ui.chip(x, y, &name, &value, e) + gap;
        }
        let filtered = win.adapter.is_some() || win.dir != 0 || win.custom.is_some() || win.view != View::Bars;
        if filtered {
            let label = t("traffic.clear_filters");
            let (cw, chh) = ui.c.measure_text(&label, f);
            if x > row_x && x + cw > x0 + w {
                x = row_x;
                y += ch + gap;
            }
            let cx = (x0 + w - cw).max(x);
            let r = RECT { left: cx, top: y, right: cx + cw, bottom: y + ch };
            let col = if ui.hovered(&r) { ui.t.text } else { ui.t.accent };
            ui.c.draw_text(&label, cx, y + (ch - chh) / 2, f, col);
            ui.hits.push(Hit { rect: r, effect: Effect::ClearFilters });
        }
        ui.y = y + ch + ui.t.s(14.0);
    }

    // tiles: today, this month, average per day of the period, everything
    {
        let gap = ui.t.s(10.0);
        let tw = (w - gap * 3) / 4;
        let th = ui.t.s(78.0);
        let month = traffic::month_start(today);
        let to_c = to.min(today);
        let from_c = from.max(since);
        // a period before the first day counted has no days at all
        let span = to_c - from_c + 1;
        let days = span.max(1);
        let avg_note = match span {
            ..=0 => t("traffic.no_data"),
            1 => t("traffic.over_one_day"),
            n => tf("traffic.over_days", &[("n", &n.to_string())]),
        };
        let (prx, ptx) = st.sum(from_c, to_c, &keep);
        // all days counted, as the total without a filter (a day before "since" or ahead of
        // today after a wrong clock counts there too)
        let total = if win.adapter.is_some() { st.sum(Day::MIN, Day::MAX, &keep) } else { st.total() };
        let tiles = [
            (t("traffic.tile_today"), st.sum(today, today, &keep), String::new()),
            (t("traffic.tile_month"), st.sum(month, today, &keep), String::new()),
            (t("traffic.tile_avg"), ((prx as f64 / days as f64) as u64, (ptx as f64 / days as f64) as u64), avg_note),
            (t("traffic.tile_total"), total, String::new()),
        ];
        for (i, (label, (rx, tx), note)) in tiles.iter().enumerate() {
            let x = x0 + i as i32 * (tw + gap);
            ui.card(x, ui.y, tw, th);
            let p = ui.t.s(14.0);
            let lf = ui.f(11.0, FW_NORMAL);
            let (_, lh) = ui.c.draw_text(label, x + p, ui.y + ui.t.s(10.0), lf, ui.t.dim);
            let bf = ui.f(20.0, FW_SEMIBOLD);
            // amounts in the window-values colour, the average per day in that of averages
            let amount_c = if i == 2 { ui.t.stat } else { ui.t.minor };
            let (_, bh) = ui.c.draw_text(&format_bytes(win.amount(*rx, *tx)), x + p, ui.y + ui.t.s(10.0) + lh, bf, amount_c);
            let sf = ui.f(10.0, FW_NORMAL);
            let sy = ui.y + ui.t.s(10.0) + lh + bh + ui.t.s(1.0);
            if note.is_empty() {
                ui.down_up(x + p, sy, *rx, *tx, win.dir, sf);
            } else {
                ui.c.draw_text(note, x + p, sy, sf, ui.t.dim);
            }
        }
        ui.y += th + ui.t.s(18.0);
    }

    // the chart (or the table) of the period
    let buckets = win.buckets(st, from, to, today);
    {
        let y = ui.y;
        let lh = ui.label(&head, x0, y);
        // legend after the heading
        let lf = ui.f(10.5, FW_NORMAL);
        let mut lx = x0 + ui.c.measure_text(&head.to_uppercase(), ui.f(10.0, FW_SEMIBOLD)).0 + ui.t.s(16.0);
        for (on, label, col) in [(win.dir != 2, t("traffic.received"), ui.t.down), (win.dir != 1, t("traffic.sent"), ui.t.up)] {
            if !on {
                continue;
            }
            let r = ui.t.s(3.5) as f32;
            ui.c.fill_circle(lx as f32 + r, y as f32 + lh as f32 / 2.0, r, col);
            lx += ui.t.s(10.0);
            let (tw, _) = ui.c.draw_text(&label, lx, y, lf, ui.t.dim);
            lx += tw + ui.t.s(14.0);
        }
        // ‹ › through the periods
        let nf = ui.f(14.0, FW_SEMIBOLD);
        let bw = ui.t.s(28.0);
        let bh = ui.t.s(24.0);
        let ny = y + (lh - bh) / 2;
        let can_next = if win.custom.is_some() { win.custom.is_some_and(|(_, b)| b < today) } else { win.offset < 0 };
        let can_prev = win.tab != Tab::All || win.custom.is_some();
        for (i, (sym, d, ok)) in [("\u{2039}", -1, can_prev), ("\u{203A}", 1, can_next)].into_iter().enumerate() {
            let bx = x0 + w - (2 - i as i32) * (bw + ui.t.s(4.0));
            let r = RECT { left: bx, top: ny, right: bx + bw, bottom: ny + bh };
            let rad = ui.t.s(5.0) as f32;
            ui.c.fill_round_rect(bx, ny, bw, bh, rad, if ok && ui.hovered(&r) { ui.t.text.alpha(0.14) } else { ui.pal.control });
            let (sw, shh) = ui.c.measure_text(sym, nf);
            ui.c.draw_text(sym, bx + (bw - sw) / 2, ny + (bh - shh) / 2, nf, if ok { ui.t.text } else { ui.t.dim.alpha(0.5) });
            if ok {
                ui.hits.push(Hit { rect: r, effect: Effect::Nav(d) });
            }
        }
        ui.y += lh.max(bh) + ui.t.s(8.0);
    }
    match win.view {
        View::Table => draw_table(ui, win, &buckets),
        _ => *geom = Some(draw_chart(ui, win, &buckets)),
    }
    ui.y += ui.t.s(18.0);

    // two columns: months and records | adapters, data volume and the actions
    let gap = ui.t.s(16.0);
    let cw = (w - gap) / 2;
    let top = ui.y;
    let left_end = {
        let x = x0;
        let mut y = top;
        y += ui.label(&t("traffic.months_title"), x, y) + ui.t.s(6.0);
        let months: Vec<(Day, u64, u64)> = st.per_month(traffic::add_months(traffic::month_start(today), -5), today, &keep).into_iter().rev().collect();
        let rh = ui.t.s(24.0);
        let ch = rh * months.len() as i32 + ui.t.s(12.0);
        ui.card(x, y, cw, ch);
        let max = months.iter().map(|m| win.amount(m.1, m.2)).max().unwrap_or(1).max(1);
        let f = ui.f(11.5, FW_NORMAL);
        let mut ry = y + ui.t.s(6.0);
        let p = ui.t.s(14.0);
        for (m, rx, tx) in &months {
            let (yy, mo, _) = traffic::date_of(*m);
            let name = format!("{} {yy}", traffic::month_name(mo, false));
            let th = ui.c.measure_text("X", f).1;
            let ty = ry + (rh - th) / 2;
            ui.c.draw_text(&name, x + p, ty, f, ui.t.text);
            let bar_x = x + p + ui.t.s(110.0);
            let bar_w = (cw - p * 2 - ui.t.s(110.0) - ui.t.s(150.0)).max(ui.t.s(20.0));
            let bh = ui.t.s(5.0);
            let by = ry + (rh - bh) / 2;
            ui.c.fill_round_rect(bar_x, by, bar_w, bh, bh as f32 / 2.0, ui.t.dim.alpha(0.18));
            let fw = (bar_w as f64 * win.amount(*rx, *tx) as f64 / max as f64).round() as i32;
            if fw > 0 {
                ui.c.fill_round_rect(bar_x, by, fw.max(bh), bh, bh as f32 / 2.0, if win.dir == 2 { ui.t.up } else { ui.t.down });
            }
            // received and sent, right-aligned
            let sf = ui.f(11.0, FW_NORMAL);
            let mut rx_x = x + cw - p;
            if win.dir != 1 {
                let s = format_bytes(*tx);
                let sw = ui.c.measure_text(&s, sf).0;
                ui.c.draw_text(&s, rx_x - sw, ty, sf, ui.t.up);
                rx_x -= ui.t.s(70.0);
            }
            if win.dir != 2 {
                let s = format_bytes(*rx);
                let sw = ui.c.measure_text(&s, sf).0;
                ui.c.draw_text(&s, rx_x - sw, ty, sf, ui.t.down);
            }
            ry += rh;
        }
        y += ch + ui.t.s(16.0);

        y += ui.label(&t("traffic.records"), x, y) + ui.t.s(6.0);
        // the peaks are kept for all adapters together: with one of several chosen they would
        // show another one's
        let peak = |p: traffic::Peak| -> String {
            if p.bps <= 0.0 || (win.adapter.is_some() && st.adapters.len() > 1) {
                "\u{2013}".into()
            } else {
                // with the line speed in bits, the unit providers sell it in
                format!(
                    "{} ({}) \u{00B7} {} {:02}:{:02}",
                    format_bytes_rate(p.bps),
                    crate::util::format_bits_rate(p.bps),
                    traffic::date_text(p.day),
                    p.minute / 60,
                    p.minute % 60
                )
            }
        };
        let when_col = ui.t.dim;
        let top_day = st.top_day(since, today, &keep, &|rx, tx| win.amount(rx, tx)).map(|(d, v)| format!("{} \u{00B7} {}", traffic::date_text(d), format_bytes(v))).unwrap_or_else(|| "\u{2013}".into());
        let rows = [(t("traffic.record_day"), top_day, ui.t.minor), (t("traffic.record_rx"), peak(st.peak_rx), ui.t.down), (t("traffic.record_tx"), peak(st.peak_tx), ui.t.up)];
        let ch = rh * rows.len() as i32 + ui.t.s(12.0);
        ui.card(x, y, cw, ch);
        let mut ry = y + ui.t.s(6.0);
        for (label, value, col) in rows {
            let th = ui.c.measure_text("X", f).1;
            let ty = ry + (rh - th) / 2;
            let mut value = value;
            let mut vw = ui.c.measure_text(&value, f).0;
            // too narrow (a small window, large text): without the rate in bits, then the label cut
            let room = cw - 2 * p - ui.t.s(12.0);
            if vw + ui.c.measure_text(&label, f).0 > room {
                value = without_brackets(&value);
                vw = ui.c.measure_text(&value, f).0;
            }
            // still too wide: the amount alone, without the date
            if vw > room {
                value = without_date(&value, label == t("traffic.record_day"));
                vw = ui.c.measure_text(&value, f).0;
            }
            ui.c.draw_text_clipped(&label, x + p, ty, room - vw, f, ui.t.dim);
            let vx = x + cw - p - vw;
            // "12,3 MB/s (98 Mbit/s) · 04.12.2026 14:05": date and time after the dot in their own colour
            match value.rfind(" \u{00B7} ") {
                // the strongest day: "05.11.2026 · 29,5 GB", the date in the dim colour
                Some(i) if label == t("traffic.record_day") => {
                    let head = &value[..i + " \u{00B7} ".len()];
                    let (hw, _) = ui.c.draw_text(head, vx, ty, f, when_col);
                    ui.c.draw_text(&value[head.len()..], vx + hw, ty, f, col);
                }
                Some(i) if col != ui.t.text => {
                    let head = &value[..i + " \u{00B7} ".len()];
                    let (hw, _) = ui.c.draw_text(head, vx, ty, f, col);
                    ui.c.draw_text(&value[head.len()..], vx + hw, ty, f, when_col);
                }
                _ => {
                    ui.c.draw_text(&value, vx, ty, f, col);
                }
            }
            ry += rh;
        }
        y + ch
    };
    let right_end = {
        let x = x0 + cw + gap;
        let mut y = top;
        let p = ui.t.s(14.0);
        let f = ui.f(11.5, FW_NORMAL);
        let rh = ui.t.s(24.0);
        y += ui.label(&t("traffic.by_adapter"), x, y) + ui.t.s(6.0);
        let adapters = st.per_adapter(from, to.min(today), &|rx, tx| win.amount(rx, tx));
        let shown: Vec<&(u16, u64, u64)> = adapters.iter().take(6).collect();
        let ch = rh * shown.len().max(1) as i32 + ui.t.s(12.0);
        ui.card(x, y, cw, ch);
        let max = shown.iter().map(|a| win.amount(a.1, a.2)).max().unwrap_or(1).max(1);
        let mut ry = y + ui.t.s(6.0);
        if shown.is_empty() {
            let th = ui.c.measure_text("X", f).1;
            ui.c.draw_text(&t("traffic.no_data"), x + p, ry + (rh - th) / 2, f, ui.t.dim);
        }
        for (a, rx, tx) in shown {
            let name = st.adapters.get(*a as usize).cloned().unwrap_or_default();
            let th = ui.c.measure_text("X", f).1;
            let ty = ry + (rh - th) / 2;
            let name_w = ui.t.s(150.0);
            let col = if win.adapter.as_ref().is_none_or(|f| *f == name) { ui.t.text } else { ui.t.dim };
            ui.c.draw_text_clipped(&name, x + p, ty, name_w, f, col);
            let bar_x = x + p + name_w + ui.t.s(10.0);
            let bar_w = (cw - p * 2 - name_w - ui.t.s(10.0) - ui.t.s(80.0)).max(ui.t.s(20.0));
            let bh = ui.t.s(5.0);
            let by = ry + (rh - bh) / 2;
            ui.c.fill_round_rect(bar_x, by, bar_w, bh, bh as f32 / 2.0, ui.t.dim.alpha(0.18));
            let fw = (bar_w as f64 * win.amount(*rx, *tx) as f64 / max as f64).round() as i32;
            if fw > 0 {
                ui.c.fill_round_rect(bar_x, by, fw.max(bh), bh, bh as f32 / 2.0, ui.t.accent);
            }
            let s = format_bytes(win.amount(*rx, *tx));
            let sw = ui.c.measure_text(&s, f).0;
            let vc = if col == ui.t.text { ui.t.minor } else { ui.t.dim };
            ui.c.draw_text(&s, x + cw - p - sw, ty, f, vc);
            ry += rh;
        }
        y += ch + ui.t.s(16.0);

        // data volume: off, or this billing period against the limit; a click opens the menu
        y += ui.label(&t("traffic.cap_title"), x, y) + ui.t.s(6.0);
        let sf = ui.f(10.0, FW_NORMAL);
        let sl = ui.c.measure_text("X", sf).1;
        let ch = rh + sl * 2 + ui.t.s(18.0);
        let r = RECT { left: x, top: y, right: x + cw, bottom: y + ch };
        ui.card(x, y, cw, ch);
        if ui.hovered(&r) {
            ui.c.fill_round_rect(x, y, cw, ch, ui.t.s(7.0) as f32, ui.t.text.alpha(0.04));
        }
        let th = ui.c.measure_text("X", f).1;
        let ty = y + ui.t.s(6.0) + (rh - th) / 2;
        if cfg.traffic_cap_gb == 0 {
            ui.c.draw_text(&t("traffic.cap_off_title"), x + p, ty, f, ui.t.text);
            let s = t("traffic.cap_setup");
            let sw = ui.c.measure_text(&s, f).0;
            ui.c.draw_text(&s, x + cw - p - sw, ty, f, ui.t.accent);
        } else {
            let (start, used, level) = st.cap_use(today, cfg.traffic_cap_gb, cfg.traffic_cap_day);
            let frac = (used as f64 / traffic::cap_bytes(cfg.traffic_cap_gb) as f64) as f32;
            let head = tf("traffic.cap_period", &[("date", &traffic::date_text(start))]);
            ui.c.draw_text(&head, x + p, ty, f, ui.t.text);
            let value = format!("{} / {} GB", traffic::cap_gb_text(used), cfg.traffic_cap_gb);
            let vw = ui.c.measure_text(&value, f).0;
            ui.c.draw_text(&value, x + cw - p - vw, ty, f, ui.t.text);
            let hw = ui.c.measure_text(&head, f).0;
            let bar_x = x + p + hw + ui.t.s(12.0);
            let bar_w = (x + cw - p - vw - ui.t.s(12.0) - bar_x).max(ui.t.s(10.0));
            let bh = ui.t.s(5.0);
            let by = y + ui.t.s(6.0) + (rh - bh) / 2;
            ui.c.fill_round_rect(bar_x, by, bar_w, bh, bh as f32 / 2.0, ui.t.dim.alpha(0.18));
            let col = match level {
                100 => Color::rgb(0xE5, 0x48, 0x48),
                80 => Color::rgb(0xFF, 0xB9, 0x00),
                _ => Color::rgb(0x4C, 0xAF, 0x50),
            };
            let fw = (bar_w as f32 * frac.min(1.0)).round() as i32;
            if fw > 0 {
                ui.c.fill_round_rect(bar_x, by, fw.max(bh), bh, bh as f32 / 2.0, col);
            }
        }
        let mut ny = y + ui.t.s(6.0) + rh + ui.t.s(2.0);
        for line in [t("traffic.cap_note1"), t("traffic.cap_note2")] {
            ui.c.draw_text_clipped(&line, x + p, ny, cw - p * 2, sf, ui.t.dim);
            ny += sl;
        }
        ui.hits.push(Hit { rect: r, effect: Effect::Menu(Menu::Cap) });
        y += ch + ui.t.s(14.0);

        let bw = (cw - ui.t.s(10.0)) / 2;
        // (as wide as its text at least: the second one starts after it)
        let ew = ui.button(x, y, bw, &t("traffic.export"), false, Effect::Export);
        ui.button(x + ew + ui.t.s(10.0), y, bw.min(cw - ew - ui.t.s(10.0)), &t("traffic.reset"), true, Effect::Menu(Menu::Reset));
        y += ui.t.s(32.0) + ui.t.s(6.0);
        // word-wrapped to the column: larger small print may need a second line
        let nf = ui.f(10.0, FW_NORMAL);
        let mut ny = y;
        for line in ui.c.wrap(&t("traffic.reset_note"), nf, cw) {
            ny += ui.c.draw_text(&line, x, ny, nf, ui.t.dim).1;
        }
        ny
    };
    ui.y = left_end.max(right_end) + ui.t.s(20.0);
}

/// Bars or lines of the buckets; returns the geometry for hover and drag.
fn draw_chart(ui: &mut Ui, win: &TrafficWin, buckets: &[Bucket]) -> ChartGeom {
    let (x0, w) = (ui.x, ui.w);
    let h = ui.t.s(230.0);
    let y = ui.y;
    ui.card(x0, y, w, h);
    let axis_w = ui.t.s(64.0);
    let pad = ui.t.s(12.0);
    let label_h = ui.t.s(18.0);
    let (cx, cy, cw, ch) = (x0 + pad, y + pad, w - pad * 2 - axis_w, h - pad * 2 - label_h);
    let max = nice_max(buckets.iter().map(|b| win.amount(b.rx, b.tx)).max().unwrap_or(0));
    // grid and axis labels on the right
    let af = ui.f(9.5, FW_NORMAL);
    for q in 0..=4 {
        let gy = cy + ch - (ch as f32 * q as f32 / 4.0).round() as i32;
        ui.c.fill_rect(cx, gy, cw, 1, ui.t.dim.alpha(if q == 0 { 0.3 } else { 0.12 }));
        if q > 0 {
            let s = format_bytes(max / 4 * q);
            let th = ui.c.measure_text(&s, af).1;
            ui.c.draw_text(&s, cx + cw + ui.t.s(8.0), gy - th / 2, af, ui.t.dim);
        }
    }
    let n = buckets.len().max(1) as i32;
    let slot = cw as f32 / n as f32;
    let mut slots = Vec::new();
    let hover = ui.mouse.and_then(|(mx, my)| {
        if my < y || my >= y + h || mx < cx || mx >= cx + cw {
            return None;
        }
        // (the same rounding as the bars and the drag: a border pixel belongs to one slot)
        (0..buckets.len()).find(|&i| mx < cx + (slot * (i + 1) as f32).round() as i32)
    });
    let sel = win.drag.map(|(a, b)| (a.min(b), a.max(b)));
    let scale = |v: u64| ch as f32 * (v as f64 / max as f64) as f32;
    let bw = ((slot * 0.62).round() as i32).clamp(1, ui.t.s(28.0));
    for (i, b) in buckets.iter().enumerate() {
        let sx = cx + (slot * i as f32).round() as i32;
        let ex = cx + (slot * (i + 1) as f32).round() as i32;
        slots.push((sx, ex, b.from));
        if sel.is_some_and(|(a, z)| i >= a && i <= z) || hover == Some(i) {
            let a = if hover == Some(i) && sel.is_none() { 0.06 } else { 0.12 };
            ui.c.fill_rect(sx, cy, ex - sx, ch, ui.t.accent.alpha(a * 2.0));
        }
        if win.view == View::Bars {
            let bx = sx + (ex - sx - bw) / 2;
            let bottom = cy + ch;
            let (rx, tx) = (if win.dir == 2 { 0 } else { b.rx }, if win.dir == 1 { 0 } else { b.tx });
            let hr = scale(rx);
            let ht = scale(tx);
            if hr > 0.0 {
                ui.c.fill_bar(bx, bottom, bw, hr.max(1.0), ui.t.down);
            }
            if ht > 0.0 {
                ui.c.fill_bar(bx, bottom - hr.round() as i32, bw, ht.max(1.0), ui.t.up);
            }
        }
    }
    if win.view == View::Line {
        let lw = (2.0 * ui.t.scale).max(1.0);
        for (on, col, pick) in [(win.dir != 2, ui.t.down, 0u8), (win.dir != 1, ui.t.up, 1u8)] {
            if !on {
                continue;
            }
            let pts: Vec<(f32, f32)> = buckets
                .iter()
                .enumerate()
                .map(|(i, b)| {
                    let v = if pick == 0 { b.rx } else { b.tx };
                    (cx as f32 + slot * (i as f32 + 0.5), (cy + ch) as f32 - scale(v))
                })
                .collect();
            for p in pts.windows(2) {
                ui.c.draw_line(p[0].0, p[0].1, p[1].0, p[1].1, lw, col);
            }
            if pts.len() <= 62 {
                for (px, py) in &pts {
                    ui.c.fill_circle(*px, *py, lw * 1.4, col);
                }
            }
        }
    }
    // x labels: as many as fit
    let lf = ui.f(9.5, FW_NORMAL);
    let widest = buckets.iter().map(|b| ui.c.measure_text(&b.label, lf).0).max().unwrap_or(1) + ui.t.s(8.0);
    let every = ((widest as f32 / slot).ceil() as usize).max(1);
    for (i, b) in buckets.iter().enumerate() {
        if i % every != 0 {
            continue;
        }
        let (tw, _) = ui.c.measure_text(&b.label, lf);
        let lx = cx + (slot * (i as f32 + 0.5)).round() as i32 - tw / 2;
        ui.c.draw_text(&b.label, lx, cy + ch + ui.t.s(4.0), lf, ui.t.dim);
    }
    // tooltip of the hovered bucket
    if let (Some(i), None) = (hover, win.drag) {
        let b = &buckets[i];
        let tf_ = ui.f(10.5, FW_NORMAL);
        let tb = ui.f(10.5, FW_SEMIBOLD);
        let line2: Vec<(String, Color)> = [(win.dir != 2, format!("\u{2193} {}", format_bytes(b.rx)), ui.t.down), (win.dir != 1, format!("\u{2191} {}", format_bytes(b.tx)), ui.t.up)].into_iter().filter(|e| e.0).map(|e| (e.1, e.2)).collect();
        let (t1w, t1h) = ui.c.measure_text(&b.tip, tb);
        let l2w: i32 = line2.iter().map(|(s, _)| ui.c.measure_text(s, tf_).0).sum::<i32>() + ui.t.s(8.0) * (line2.len() as i32 - 1).max(0);
        let p = ui.t.s(8.0);
        let bw = t1w.max(l2w) + p * 2;
        let bh = t1h * 2 + p * 2;
        let center = cx + (slot * (i as f32 + 0.5)).round() as i32;
        let bx = (center - bw / 2).clamp(x0, x0 + w - bw);
        let by = (cy + ui.t.s(4.0)).max(y + ui.t.s(4.0));
        let bg = if ui.t.light { Color::rgb(0xFF, 0xFF, 0xFF) } else { Color::rgb(0x38, 0x38, 0x38) };
        ui.c.fill_round_rect(bx, by, bw, bh, ui.t.s(5.0) as f32, bg);
        ui.c.stroke_round_rect_r(bx, by, bw, bh, ui.t.s(5.0) as f32, ui.t.dim.alpha(0.5));
        ui.c.draw_text(&b.tip, bx + p, by + p, tb, ui.t.text);
        let mut lx = bx + p;
        for (s, col) in line2 {
            let (sw, _) = ui.c.draw_text(&s, lx, by + p + t1h, tf_, col);
            lx += sw + ui.t.s(8.0);
        }
    }
    // a drag shows the range it will pick
    if let Some((a, z)) = sel {
        if let (Some(fa), Some(fz)) = (buckets.get(a), buckets.get(z)) {
            let s = range_text(fa.from, fz.from);
            let f = ui.f(10.5, FW_SEMIBOLD);
            let (sw, sh) = ui.c.measure_text(&s, f);
            let p = ui.t.s(6.0);
            let bx = x0 + (w - sw) / 2 - p;
            ui.c.fill_round_rect(bx, cy, sw + p * 2, sh + p, ui.t.s(4.0) as f32, ui.t.accent);
            ui.c.draw_text(&s, bx + p, cy + p / 2, f, Color::rgb(255, 255, 255));
        }
    }
    ui.y += h;
    ChartGeom { top: y, bottom: y + h, slots, days: buckets.len() > 1 && buckets.windows(2).all(|p| p[1].from == p[0].from + 1) }
}

/// The buckets as a table: period, received, sent, together.
fn draw_table(ui: &mut Ui, win: &TrafficWin, buckets: &[Bucket]) {
    let (x0, w) = (ui.x, ui.w);
    let f = ui.f(11.5, FW_NORMAL);
    let fh = ui.f(10.0, FW_SEMIBOLD);
    let rh = ui.t.s(24.0);
    let rows: Vec<&Bucket> = buckets.iter().filter(|b| b.rx + b.tx > 0).collect();
    let h = rh * (rows.len().max(1) as i32 + 1) + ui.t.s(12.0);
    ui.card(x0, ui.y, w, h);
    let p = ui.t.s(14.0);
    let col_w = ui.t.s(120.0);
    let cols = [(t("traffic.received"), ui.t.down, win.dir != 2), (t("traffic.sent"), ui.t.up, win.dir != 1), (t("traffic.together"), ui.t.text, true)];
    let mut y = ui.y + ui.t.s(6.0);
    let th = ui.c.measure_text("X", f).1;
    let mut right = x0 + w - p;
    let mut rights = [0; 3];
    for i in (0..3).rev() {
        rights[i] = right;
        if cols[i].2 {
            right -= col_w;
        }
    }
    ui.c.draw_text(&t("traffic.period").to_uppercase(), x0 + p, y + (rh - th) / 2, fh, ui.t.dim);
    for (i, (name, _, on)) in cols.iter().enumerate() {
        if *on {
            let s = name.to_uppercase();
            let sw = ui.c.measure_text(&s, fh).0;
            ui.c.draw_text(&s, rights[i] - sw, y + (rh - th) / 2, fh, ui.t.dim);
        }
    }
    y += rh;
    if rows.is_empty() {
        ui.c.draw_text(&t("traffic.no_data"), x0 + p, y + (rh - th) / 2, f, ui.t.dim);
    }
    for (n, b) in rows.iter().enumerate() {
        if n % 2 == 1 {
            ui.c.fill_rect(x0 + 1, y, w - 2, rh, ui.t.text.alpha(0.03));
        }
        let ty = y + (rh - th) / 2;
        ui.c.draw_text(&b.tip, x0 + p, ty, f, ui.t.text);
        let vals = [b.rx, b.tx, win.amount(b.rx, b.tx)];
        for (i, (_, col, on)) in cols.iter().enumerate() {
            if *on {
                let s = format_bytes(vals[i]);
                let sw = ui.c.measure_text(&s, f).0;
                ui.c.draw_text(&s, rights[i] - sw, ty, f, *col);
            }
        }
        y += rh;
    }
    ui.y += h;
}

/// A popup menu at the pointer; the id of the chosen entry.
pub fn run_menu(owner: HWND, items: &[Item]) -> Option<usize> {
    unsafe {
        let menu = CreatePopupMenu().ok()?;
        for it in items {
            if it.id == 0 {
                let _ = AppendMenuW(menu, MF_SEPARATOR, 0, windows::core::PCWSTR::null());
                continue;
            }
            // "&" marks the access key in a menu: "LAN & WLAN" would show as "LAN  WLAN"
            let label = wide(&it.label.replace('&', "&&"));
            let mut flags = MF_STRING;
            if it.checked {
                flags |= MF_CHECKED;
            }
            if !it.enabled {
                flags |= MF_GRAYED;
            }
            let _ = AppendMenuW(menu, flags, it.id, pcwstr(&label));
        }
        let mut pt = POINT::default();
        let _ = windows::Win32::UI::WindowsAndMessaging::GetCursorPos(&mut pt);
        let cmd = TrackPopupMenu(menu, TPM_RETURNCMD | TPM_NONOTIFY, pt.x, pt.y, 0, owner, None).0 as usize;
        let _ = DestroyMenu(menu);
        (cmd != 0).then_some(cmd)
    }
}

/// The save dialog for the CSV; the path picked.
pub fn save_dialog(owner: HWND, name: &str) -> Option<std::path::PathBuf> {
    use windows::Win32::UI::Controls::Dialogs::{GetSaveFileNameW, OFN_NOCHANGEDIR, OFN_OVERWRITEPROMPT, OFN_PATHMUSTEXIST, OPENFILENAMEW};
    let mut buf = [0u16; 1024];
    let n: Vec<u16> = name.encode_utf16().collect();
    buf[..n.len().min(1000)].copy_from_slice(&n[..n.len().min(1000)]);
    let filter: Vec<u16> = format!("{} (*.csv)\0*.csv\0\0", t("traffic.csv_file")).encode_utf16().collect();
    let ext = wide("csv");
    let mut ofn = OPENFILENAMEW {
        lStructSize: std::mem::size_of::<OPENFILENAMEW>() as u32,
        hwndOwner: owner,
        lpstrFilter: windows::core::PCWSTR(filter.as_ptr()),
        lpstrFile: windows::core::PWSTR(buf.as_mut_ptr()),
        nMaxFile: buf.len() as u32,
        lpstrDefExt: pcwstr(&ext),
        // (the folder picked would stay in use: a USB stick could not be ejected)
        Flags: OFN_OVERWRITEPROMPT | OFN_PATHMUSTEXIST | OFN_NOCHANGEDIR,
        ..Default::default()
    };
    unsafe {
        if !GetSaveFileNameW(&mut ofn).as_bool() {
            return None;
        }
    }
    let len = buf.iter().position(|c| *c == 0).unwrap_or(buf.len());
    Some(std::path::PathBuf::from(String::from_utf16_lossy(&buf[..len])))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_narrow_record_loses_the_rate_in_bits() {
        assert_eq!(without_brackets("12,3 MB/s (98 Mbit/s) \u{00B7} 04.12.2026 14:05"), "12,3 MB/s \u{00B7} 04.12.2026 14:05");
        assert_eq!(without_brackets("05.11.2026 \u{00B7} 29,5 GB"), "05.11.2026 \u{00B7} 29,5 GB");
        assert_eq!(without_brackets("\u{2013}"), "\u{2013}");
        assert_eq!(without_date("12,3 MB/s \u{00B7} 04.12.2026 14:05", false), "12,3 MB/s");
        assert_eq!(without_date("05.11.2026 \u{00B7} 29,5 GB", true), "29,5 GB");
    }

    #[test]
    fn axis_maximum_is_round() {
        const G: u64 = 1_000_000_000;
        assert_eq!(nice_max(0), 1000 * 1000);
        assert_eq!(nice_max(7), 4000);
        assert_eq!(nice_max(G + G / 3), 4 * G);
        assert_eq!(nice_max(9 * 1000 * 1000), 20 * 1000 * 1000);
        // every quarter line of every step reads exactly in the precision shown
        for unit in [1000u64, 1000 * 1000] {
            for m in [4u64, 8, 20, 40, 100, 200, 400] {
                assert_eq!((m * unit / 4) % unit, 0, "{m}");
            }
        }
        assert_eq!(nice_max(20 * G), 20 * G);
        assert_eq!(nice_max(23 * G), 40 * G);
    }
}
