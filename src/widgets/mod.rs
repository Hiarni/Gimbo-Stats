//! Taskbar widgets; each draws into a horizontal strip of height `Theme::inner_h`.

use crate::canvas::{ramp, Canvas, Color, FontSpec, FW_NORMAL, FW_SEMIBOLD, usage_color};
use crate::metrics::MetricsData;
use crate::util::{format_bytes_rate, format_size};

/// How a module is coloured: accent, by utilisation, monochrome, or a fixed colour.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum ColorMode {
    /// charts in the accent colour, text values in the plain text colour
    Accent,
    /// green -> yellow -> orange -> red by value
    Utilization,
    /// everything in the text colour
    Mono,
    Fixed(Color),
}

impl ColorMode {
    pub fn parse(s: &str) -> ColorMode {
        match s {
            "accent" | "" => ColorMode::Accent,
            "utilization" => ColorMode::Utilization,
            "mono" => ColorMode::Mono,
            other => named_color(other).map(ColorMode::Fixed).unwrap_or(ColorMode::Accent),
        }
    }
}

#[derive(Clone)]
pub struct Theme {
    pub text: Color,
    pub dim: Color,
    /// small values next to the main ones (current readings in tables, temperatures, rates,
    /// watts, totals); the own colour of "small values", else dim
    pub minor: Color,
    /// averages, minimum and maximum (Ø, min., max.); their own colour, else the text colour
    pub stat: Color,
    pub accent: Color,
    pub light: bool,
    pub scale: f32,
    pub inner_h: i32,
    pub labels: bool,
    /// multiplier for widget text (Font size menu)
    pub font_scale: f32,
    /// extra multiplier for small print (labels, subtitles, table heads, notes)
    pub small_scale: f32,
    /// extra multiplier for titles
    pub title_scale: f32,
    /// colours of received and sent data
    pub down: Color,
    pub up: Color,
    /// own names for the CPU and GPU titles; empty = the reported name
    pub cpu_name: String,
    pub gpu_name: String,
    /// draw a gap + divider between P and E cores
    pub split_pe: bool,
    /// width of chart widgets in DIP
    pub chart_w: f32,
    /// width of one core bar in DIP (Bar width in the menu)
    pub bar_w: f32,
    /// colour mode per module, indexed like MODULES
    pub modes: [ColorMode; 7],
    /// series shown in the network popup chart
    pub net_rx: bool,
    pub net_tx: bool,
    /// the external IP row in the network popup fetches the address
    pub external_ip: bool,
}

impl Theme {
    /// DIP -> physical pixels
    pub fn s(&self, dip: f32) -> i32 {
        (dip * self.scale).round().max(1.0) as i32
    }
    /// Widget text font, scaled by the Font size setting (labels also by the small print size).
    fn font(&self, dip: f32, weight: i32) -> FontSpec {
        FontSpec { px: self.s(self.small(dip, 8.5) * self.font_scale), weight }
    }

    /// `dip` grown by the small print size when it is under `limit` DIP (small print there).
    pub fn small(&self, dip: f32, limit: f32) -> f32 {
        if dip < limit {
            dip * self.small_scale
        } else {
            dip
        }
    }

    /// The CPU name for titles: the own one, else the reported one.
    pub fn cpu_title<'a>(&'a self, reported: &'a str) -> &'a str {
        if self.cpu_name.is_empty() { reported } else { &self.cpu_name }
    }

    /// The GPU name for titles: the own one, else the reported one.
    pub fn gpu_title<'a>(&'a self, reported: &'a str) -> &'a str {
        if self.gpu_name.is_empty() { reported } else { &self.gpu_name }
    }
    /// Fixed-size font (vertical labels).
    fn font_fixed(&self, dip: f32, weight: i32) -> FontSpec {
        FontSpec { px: self.s(dip), weight }
    }

    /// Vertical label of a widget: the module's three letters.
    pub fn label(&self, k: Kind) -> String {
        short_label(k).to_string()
    }

    pub fn mode(&self, k: Kind) -> ColorMode {
        self.modes[MODULES.iter().position(|m| *m == k).unwrap_or(0)]
    }

    /// Utilisation colour flowing from `base` to yellow, orange and red (see `usage_color`),
    /// darker shades on a light taskbar so yellow/orange stay readable.
    pub fn usage(&self, v: f32, base: Color) -> Color {
        if self.light {
            ramp(v, &[(0.5, base), (0.6, Color::rgb(0xB8, 0x86, 0x00)), (0.75, Color::rgb(0xE0, 0x5A, 0x00)), (0.9, Color::rgb(0xD3, 0x2F, 0x2F))])
        } else {
            usage_color(v, base)
        }
    }

    /// Colour for chart geometry (bars, lines) of a module at value `v` (0..1).
    pub fn chart_color(&self, k: Kind, v: f32) -> Color {
        match self.mode(k) {
            ColorMode::Accent => self.accent,
            ColorMode::Utilization => self.usage(v, self.accent),
            ColorMode::Mono => self.text,
            ColorMode::Fixed(c) => c,
        }
    }

    /// Width of chart lines: a little over one pixel, crisp at every scale.
    pub fn line_w(&self) -> f32 {
        (1.25 * self.scale).max(1.0)
    }

    /// The frame of a chart or of the core bars: a faint rounded panel instead of a hard outline.
    pub fn chart_frame(&self, c: &mut Canvas, x: i32, y: i32, w: i32, h: i32) {
        let r = self.s(3.0) as f32;
        c.fill_round_rect(x, y, w, h, r, self.text.alpha(if self.light { 0.05 } else { 0.06 }));
        c.stroke_round_rect_r(x, y, w, h, r, self.text.alpha(if self.light { 0.22 } else { 0.20 }));
    }

    /// Colour for a text value of a module.
    pub fn value_color(&self, k: Kind, v: f32) -> Color {
        match self.mode(k) {
            ColorMode::Accent | ColorMode::Mono => self.text,
            ColorMode::Utilization => self.usage(v, self.text),
            ColorMode::Fixed(c) => c,
        }
    }
}


pub const BLUE: Color = Color::rgb(0x2E, 0x7C, 0xF6);

/// (config name, i18n key of the menu title, colour). "system" is resolved from the Windows accent colour.
pub const PALETTE: &[(&str, &str, Color)] = &[
    ("system", "colour.system", BLUE),
    ("blue", "colour.blue", BLUE),
    ("green", "colour.green", Color::rgb(0x34, 0xC7, 0x59)),
    ("red", "colour.red", Color::rgb(0xFF, 0x3B, 0x30)),
    ("orange", "colour.orange", Color::rgb(0xFF, 0x95, 0x00)),
    ("yellow", "colour.yellow", Color::rgb(0xFF, 0xCC, 0x00)),
    ("purple", "colour.purple", Color::rgb(0xAF, 0x52, 0xDE)),
    ("pink", "colour.pink", Color::rgb(0xFF, 0x2D, 0x55)),
    ("teal", "colour.teal", Color::rgb(0x30, 0xB0, 0xC7)),
    ("cyan", "colour.cyan", Color::rgb(0x32, 0xAD, 0xE6)),
    ("indigo", "colour.indigo", Color::rgb(0x58, 0x56, 0xD6)),
    ("white", "colour.white", Color::rgb(0xFF, 0xFF, 0xFF)),
    ("black", "colour.black", Color::rgb(0x00, 0x00, 0x00)),
];

/// Palette name or "#RRGGBB" -> colour.
pub fn named_color(name: &str) -> Option<Color> {
    if name == "system" {
        return Some(crate::util::system_accent_color().unwrap_or(BLUE));
    }
    if let Some((_, _, c)) = PALETTE.iter().find(|(n, _, _)| *n == name) {
        return Some(*c);
    }
    Color::from_hex(name)
}

/// Module a widget belongs to (one popup per kind).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Kind {
    Cpu,
    Gpu,
    Mem,
    Disk,
    Net,
    Battery,
    Sensors,
}

impl Kind {
    /// Name in the config and the window keys ("cpu", "net", …).
    pub fn key(self) -> &'static str {
        match self {
            Kind::Cpu => "cpu",
            Kind::Gpu => "gpu",
            Kind::Mem => "mem",
            Kind::Disk => "disk",
            Kind::Net => "net",
            Kind::Battery => "battery",
            Kind::Sensors => "sensors",
        }
    }

    /// Translated module name for the menu.
    pub fn title(self) -> String {
        crate::i18n::t(match self {
            Kind::Cpu => "module.cpu",
            Kind::Gpu => "module.gpu",
            Kind::Mem => "module.ram",
            Kind::Disk => "module.disk",
            Kind::Net => "module.network",
            Kind::Battery => "module.battery",
            Kind::Sensors => "module.sensors",
        })
    }
}

/// Every available widget, in module order. (kind, config name, i18n key of the menu title)
pub const CATALOG: &[(Kind, &str, &str)] = &[
    (Kind::Cpu, "cpu_bars", "widget.bar_chart"),
    (Kind::Cpu, "cpu_line", "widget.line_chart"),
    (Kind::Cpu, "cpu_mini", "widget.mini"),
    (Kind::Cpu, "cpu_ring", "widget.ring"),
    (Kind::Gpu, "gpu", "widget.mini"),
    (Kind::Gpu, "gpu_line", "widget.line_chart"),
    (Kind::Gpu, "gpu_ring", "widget.ring"),
    (Kind::Mem, "mem", "widget.mini"),
    (Kind::Mem, "mem_line", "widget.line_chart"),
    (Kind::Mem, "mem_ring", "widget.ring"),
    (Kind::Mem, "mem_text", "widget.used_free"),
    (Kind::Disk, "disk", "widget.speed"),
    (Kind::Disk, "disk_chart", "widget.chart"),
    (Kind::Net, "net", "widget.speed"),
    (Kind::Net, "net_chart", "widget.chart"),
    (Kind::Battery, "battery", "widget.battery"),
    (Kind::Sensors, "temp", "widget.temperature"),
];

pub const MODULES: &[Kind] = &[Kind::Cpu, Kind::Gpu, Kind::Mem, Kind::Disk, Kind::Net, Kind::Battery, Kind::Sensors];

/// True for the history-chart widgets (the ones that can be stretched on a vertical taskbar).
pub fn is_chart(name: &str) -> bool {
    let n = split_name(name).1;
    n.ends_with("_line") || n.ends_with("_chart")
}

/// "machine/cpu_line" -> ("machine", "cpu_line"); "cpu_line" -> ("", "cpu_line").
pub fn split_name(name: &str) -> (&str, &str) {
    match name.find('/') {
        Some(p) => (&name[..p], &name[p + 1..]),
        None => ("", name),
    }
}

fn catalog_index(name: &str) -> Option<usize> {
    let (_, base) = split_name(name);
    CATALOG.iter().position(|(_, n, _)| *n == base)
}

/// (source, module) a config name belongs to; None for unknown widgets.
fn block_key(name: &str) -> Option<(String, Kind)> {
    let (src, _) = split_name(name);
    catalog_index(name).map(|i| (src.to_string(), CATALOG[i].0))
}

/// Enable or disable a widget in the config list, keeping widgets of one module together.
pub fn toggle_widget(list: &mut Vec<String>, name: &str) {
    if let Some(i) = list.iter().position(|n| n == name) {
        list.remove(i);
        return;
    }
    let Some(idx) = catalog_index(name) else { return };
    let Some(key) = block_key(name) else { return };
    if let Some(pos) = list.iter().rposition(|n| block_key(n).as_ref() == Some(&key)) {
        list.insert(pos + 1, name.to_string());
        return;
    }
    // first widget of its module: in the module order of the catalog
    let pos = list.iter().position(|n| catalog_index(n).map(|j| j > idx).unwrap_or(false)).unwrap_or(list.len());
    list.insert(pos, name.to_string());
}

/// True for a name the builder understands.
pub fn is_known(name: &str) -> bool {
    split_name(name).0.is_empty() && catalog_index(name).is_some()
}

/// Drop unknown names (also the old "machine/widget" remote names) and duplicates, so config
/// indices line up with the built widget list.
pub fn normalize(list: &mut Vec<String>) {
    let mut seen: Vec<String> = Vec::new();
    list.retain(|n| {
        let ok = is_known(n) && !seen.contains(n);
        if ok {
            seen.push(n.clone());
        } else {
            crate::log!("unknown or repeated widget '{n}' in config, dropped");
        }
        ok
    });
}

pub trait Widget {
    fn kind(&self) -> Kind;
    fn width(&self, c: &mut Canvas, t: &Theme, m: &MetricsData) -> i32;
    fn draw(&self, c: &mut Canvas, x: i32, y: i32, t: &Theme, m: &MetricsData);
}

/// The widget a config name stands for; None for a name this version does not know.
pub fn make(name: &str) -> Option<Box<dyn Widget>> {
    let w: Box<dyn Widget> = match name {
        "cpu_bars" => Box::new(CpuBars),
        "cpu_line" => Box::new(Line(Kind::Cpu)),
        "cpu_mini" => Box::new(Mini(Kind::Cpu)),
        "cpu_ring" => Box::new(Ring(Kind::Cpu)),
        "gpu_ring" => Box::new(Ring(Kind::Gpu)),
        "mem_ring" => Box::new(Ring(Kind::Mem)),
        "gpu" => Box::new(Mini(Kind::Gpu)),
        "gpu_line" => Box::new(Line(Kind::Gpu)),
        "mem" => Box::new(Mini(Kind::Mem)),
        "mem_line" => Box::new(Line(Kind::Mem)),
        "mem_text" => Box::new(MemText),
        "disk" => Box::new(Speed(Kind::Disk)),
        "disk_chart" => Box::new(DualChart(Kind::Disk)),
        "net" => Box::new(Speed(Kind::Net)),
        "net_chart" => Box::new(DualChart(Kind::Net)),
        "battery" => Box::new(BatteryWidget),
        "temp" => Box::new(TempWidget),
        _ => return None,
    };
    Some(w)
}

pub fn build(names: &[String]) -> Vec<Box<dyn Widget>> {
    names
        .iter()
        .filter_map(|n| {
            let w = make(n);
            if w.is_none() {
                crate::log!("unknown widget '{n}' in config");
            }
            w
        })
        .collect()
}


const LABEL_DIP: f32 = 6.0;

pub fn label_width(t: &Theme) -> i32 {
    if t.labels { t.s(LABEL_DIP) + t.s(2.0) } else { 0 }
}

/// Three letters stacked vertically in a narrow column.
fn draw_label(c: &mut Canvas, x: i32, y: i32, t: &Theme, label: &str) {
    if !t.labels {
        return;
    }
    let f = t.font_fixed(7.0, FW_SEMIBOLD);
    let chars: Vec<char> = label.chars().take(3).collect();
    let slot = t.inner_h as f32 / chars.len().max(1) as f32;
    for (i, ch) in chars.iter().enumerate() {
        let s = ch.to_string();
        let (w, h) = c.measure_text(&s, f);
        let cx = x + (t.s(LABEL_DIP) - w) / 2;
        let cy = y + (slot * i as f32 + (slot - h as f32) / 2.0).round() as i32;
        c.draw_text(&s, cx, cy, f, t.dim);
    }
}

fn short_label(k: Kind) -> &'static str {
    match k {
        Kind::Cpu => "CPU",
        Kind::Gpu => "GPU",
        Kind::Mem => "RAM",
        Kind::Disk => "DSK",
        Kind::Net => "NET",
        Kind::Battery => "BAT",
        Kind::Sensors => "TMP",
    }
}

/// 0..1 value of a module, if it has one.
fn value(k: Kind, m: &MetricsData) -> Option<f32> {
    match k {
        Kind::Cpu => Some(m.cpu_total),
        Kind::Gpu => m.gpu,
        Kind::Mem => Some(m.mem.pct),
        _ => None,
    }
}

fn history(k: Kind, m: &MetricsData) -> Vec<f32> {
    match k {
        Kind::Cpu => m.cpu_history.iter().cloned().collect(),
        Kind::Gpu => m.gpu_history.iter().cloned().collect(),
        Kind::Mem => m.mem_history.iter().cloned().collect(),
        _ => Vec::new(),
    }
}


pub struct CpuBars;

/// (config name, bar width in DIP, i18n key) for the Bar width menu; "small" is the default.
pub const BAR_WIDTHS: &[(&str, f32, &str)] = &[("small", 3.0, "menu.small"), ("medium", 4.0, "menu.medium"), ("large", 5.0, "menu.large")];

pub fn bar_width_dip(name: &str) -> f32 {
    BAR_WIDTHS.iter().find(|(n, _, _)| *n == name).map(|b| b.1).unwrap_or(3.0)
}

fn bar_geometry(t: &Theme, n: usize) -> (i32, i32, i32) {
    // (bar width, gap, padding) in px: one width for every machine so bars line up across the
    // strip; only very wide parts (more than 32 cores) get thinner bars
    let bw_dip = if n > 32 { 1.0 } else { t.bar_w };
    (t.s(bw_dip), t.s(1.0), t.s(2.0))
}


impl Widget for CpuBars {
    fn kind(&self) -> Kind {
        Kind::Cpu
    }
    fn width(&self, _c: &mut Canvas, t: &Theme, m: &MetricsData) -> i32 {
        let n = m.cpu_cores.len().max(1);
        let (bw, gap, pad) = bar_geometry(t, n);
        // each P|E boundary adds: extra space, 1px divider, extra space, plus a normal gap after it
        let extra = t.s(2.0);
        let breaks = if t.split_pe { m.cpu_breaks().iter().filter(|b| **b).count() as i32 } else { 0 };
        label_width(t) + pad * 2 + n as i32 * bw + (n as i32 - 1) * gap + breaks * (2 * extra + 1 + gap) + 2
    }

    fn draw(&self, c: &mut Canvas, x: i32, y: i32, t: &Theme, m: &MetricsData) {
        draw_label(c, x, y, t, &t.label(Kind::Cpu));
        let x = x + label_width(t);
        let n = m.cpu_cores.len().max(1);
        let (bw, gap, pad) = bar_geometry(t, n);
        let box_w = self.width(c, t, m) - label_width(t);
        t.chart_frame(c, x, y, box_w, t.inner_h);
        let bottom = y + t.inner_h - 1 - pad;
        let max_h = (t.inner_h - 2 - pad * 2) as f32;
        let top_class = m.cpu_classes.iter().cloned().max().unwrap_or(0);
        let breaks_at = m.cpu_breaks();
        let mut bx = x + 1 + pad;
        for (i, v) in m.cpu_cores.iter().enumerate() {
            let class = m.cpu_classes.get(i).cloned().unwrap_or(top_class);
            if t.split_pe && breaks_at.get(i).cloned().unwrap_or(false) {
                // P|E boundary: gap, extra, divider, extra, gap (symmetric around the line)
                let extra = t.s(2.0);
                c.fill_rect(bx + extra, y + 1 + pad, 1, max_h as i32, t.dim.alpha(0.35));
                bx += extra + 1 + extra + gap;
            }
            let mut col = t.chart_color(Kind::Cpu, *v);
            if class != top_class {
                col = col.alpha(0.6); // E-cores lighter
            }
            // faint track so idle cores stay visible
            c.fill_rect(bx, y + 1 + pad, bw, max_h as i32, t.dim.alpha(0.12));
            c.fill_bar(bx, bottom, bw, (v * max_h).max(1.0), col);
            bx += bw + gap;
        }
    }
}


pub struct Line(pub Kind);

impl Widget for Line {
    fn kind(&self) -> Kind {
        self.0
    }
    fn width(&self, _c: &mut Canvas, t: &Theme, _m: &MetricsData) -> i32 {
        label_width(t) + t.s(t.chart_w)
    }

    fn draw(&self, c: &mut Canvas, x: i32, y: i32, t: &Theme, m: &MetricsData) {
        draw_label(c, x, y, t, &t.label(self.0));
        let x = x + label_width(t);
        let w = t.s(t.chart_w);
        t.chart_frame(c, x, y, w, t.inner_h);
        let vals = history(self.0, m);
        let col = t.chart_color(self.0, vals.last().cloned().unwrap_or(0.0));
        let pad = t.s(1.0);
        c.area_chart(x + pad, y + pad, w - pad * 2, t.inner_h - pad * 2, &vals, col, col.alpha(0.45), t.line_w(), false);
    }
}


/// A ring that fills clockwise with the module's load, the percentage inside it and the
/// vertical label beside it (CPU, memory, GPU).
pub struct Ring(pub Kind);

impl Ring {
    /// A little more than the content row, so the number inside stays readable.
    fn diameter(t: &Theme) -> i32 {
        ((t.inner_h as f32) * 1.15).round() as i32
    }
}

impl Widget for Ring {
    fn kind(&self) -> Kind {
        self.0
    }
    fn width(&self, _c: &mut Canvas, t: &Theme, _m: &MetricsData) -> i32 {
        label_width(t) + Ring::diameter(t)
    }
    fn draw(&self, c: &mut Canvas, x: i32, y: i32, t: &Theme, m: &MetricsData) {
        draw_label(c, x, y, t, &t.label(self.0));
        let d = Ring::diameter(t) as f32;
        let stroke = (d * 0.11).max(2.0);
        let r = (d - stroke) / 2.0;
        let cx = (x + label_width(t)) as f32 + d / 2.0;
        let cy = y as f32 + t.inner_h as f32 / 2.0;
        let tau = std::f32::consts::PI * 2.0;
        c.stroke_arc(cx, cy, r, stroke, 0.0, tau, t.text.alpha(if t.light { 0.14 } else { 0.16 }));
        let v = value(self.0, m).map(|v| v.clamp(0.0, 1.0));
        if let Some(v) = v.filter(|v| *v > 0.005) {
            c.stroke_arc(cx, cy, r, stroke, 0.0, tau * v, t.chart_color(self.0, v));
        }
        let text = match v {
            Some(v) => format!("{}", (v * 100.0).round() as i32),
            None => "--".into(),
        };
        // sized to the ring, not to the Font size setting, so "100" always fits inside
        let f = FontSpec { px: (d * 0.37).round() as i32, weight: FW_SEMIBOLD };
        let (tw, th) = c.measure_text(&text, f);
        let col = match v {
            Some(v) => t.value_color(self.0, v),
            None => t.dim,
        };
        c.draw_text(&text, (cx - tw as f32 / 2.0).round() as i32, (cy - th as f32 / 2.0).round() as i32, f, col);
    }
}

pub struct Mini(pub Kind);

fn pct_text(v: Option<f32>) -> String {
    match v {
        Some(v) => format!("{}%", (v * 100.0).round() as i32),
        None => "--".into(),
    }
}

impl Widget for Mini {
    fn kind(&self) -> Kind {
        self.0
    }
    fn width(&self, c: &mut Canvas, t: &Theme, m: &MetricsData) -> i32 {
        let label = t.label(self.0);
        let v = value(self.0, m);
        let lw = c.measure_text(&label, t.font(7.5, FW_NORMAL)).0;
        let vw = c.measure_text(&pct_text(v), t.font(11.0, FW_SEMIBOLD)).0;
        let reserve = c.measure_text("100%", t.font(11.0, FW_SEMIBOLD)).0;
        lw.max(vw).max(reserve)
    }

    fn draw(&self, c: &mut Canvas, x: i32, y: i32, t: &Theme, m: &MetricsData) {
        let label = t.label(self.0);
        let v = value(self.0, m);
        let w = self.width(c, t, m);
        let lf = t.font(7.5, FW_NORMAL);
        let vf = t.font(11.0, FW_SEMIBOLD);
        let lw = c.measure_text(&label, lf).0;
        let text = pct_text(v);
        let vw = c.measure_text(&text, vf).0;
        let [(ly, _), (vy, _)] = stack_rows(c, t, y, [(lf, &label), (vf, DIGITS)]);
        c.draw_text(&label, x + (w - lw) / 2, ly, lf, t.dim);
        let col = match v {
            Some(v) => t.value_color(self.0, v),
            None => t.dim,
        };
        c.draw_text(&text, x + (w - vw) / 2, vy, vf, col);
    }
}


pub struct Speed(pub Kind);

pub const DOWN: Color = Color::rgb(0x2E, 0x9C, 0xF6);
pub const UP: Color = Color::rgb(0xF4, 0x43, 0x36);
pub const READ: Color = Color::rgb(0x9C, 0x6A, 0xF6);
pub const WRITE: Color = Color::rgb(0xFF, 0x98, 0x00);

/// Colours of the two series (download/upload, read/write) under the module colour mode.
fn pair_colors(k: Kind, t: &Theme) -> (Color, Color) {
    let default = if k == Kind::Disk { (READ, WRITE) } else { (t.down, t.up) };
    match t.mode(k) {
        ColorMode::Accent | ColorMode::Utilization => default,
        ColorMode::Mono => (t.text, t.dim),
        ColorMode::Fixed(c) => (c, default.1),
    }
}

fn pair_now(k: Kind, m: &MetricsData, t: &Theme) -> [(f64, Color); 2] {
    let (a, b) = pair_colors(k, t);
    match k {
        Kind::Disk => [(m.disk_read, a), (m.disk_write, b)],
        _ => [(m.net_rx, a), (m.net_tx, b)],
    }
}

fn pair_history(k: Kind, m: &MetricsData, t: &Theme) -> (Vec<f32>, Vec<f32>, Color, Color, f32) {
    let (a, b) = pair_colors(k, t);
    match k {
        Kind::Disk => (
            m.disk_history.iter().map(|v| v.0).collect(),
            m.disk_history.iter().map(|v| v.1).collect(),
            a,
            b,
            1024.0 * 1024.0,
        ),
        _ => (
            m.net_history.iter().map(|v| v.0).collect(),
            m.net_history.iter().map(|v| v.1).collect(),
            a,
            b,
            10.0 * 1024.0,
        ),
    }
}

impl Widget for Speed {
    fn kind(&self) -> Kind {
        self.0
    }
    fn width(&self, c: &mut Canvas, t: &Theme, m: &MetricsData) -> i32 {
        let f = t.font(9.0, FW_NORMAL);
        // room for the widest common value ("888,8 MB/s"): a drive reading at over 100 MB/s
        // otherwise widened the widget and moved the whole strip at every change
        let reserve = c.measure_text(&format_bytes_rate(888.8 * 1024.0 * 1024.0), f).0;
        let cur = pair_now(self.0, m, t).iter().map(|(v, _)| c.measure_text(&format_bytes_rate(*v), f).0).max().unwrap_or(0);
        label_width(t) + t.s(4.0) + t.s(3.0) + reserve.max(cur)
    }

    fn draw(&self, c: &mut Canvas, x: i32, y: i32, t: &Theme, m: &MetricsData) {
        draw_label(c, x, y, t, &t.label(self.0));
        let x = x + label_width(t);
        let f = t.font(9.0, FW_NORMAL);
        let rows = pair_now(self.0, m, t);
        let dot_r = t.s(4.0) as f32 / 2.0;
        let text_x = x + t.s(4.0) + t.s(3.0);
        let (tops, ink) = two_rows(c, t, y, f);
        for (i, (v, col)) in rows.iter().enumerate() {
            let cy = (tops[i] + ink.0) as f32 + (ink.1 - ink.0) as f32 / 2.0;
            let active = *v > 1024.0;
            c.fill_circle(x as f32 + dot_r, cy, dot_r, if active { *col } else { t.dim.alpha(0.35) });
            let s = format_bytes_rate(*v);
            c.draw_text(&s, text_x, tops[i], f, t.text);
        }
    }
}

/// Where two stacked lines go (the `y` to draw each at): placed by the height of their ink, not
/// by their line boxes (which hold room for accents and descenders figures never use), with a clear
/// gap between them and the pair centred on the widget row. On a small taskbar the pair may reach
/// 2 DIP past the row (still well inside the taskbar) before the gap shrinks. `samples` are the
/// texts whose ink counts: the label itself, all digits for a changing value (so it never jumps).
fn stack_rows(c: &mut Canvas, t: &Theme, y: i32, rows: [(FontSpec, &str); 2]) -> [(i32, (i32, i32)); 2] {
    let ink = rows.map(|(f, sample)| {
        let lh = c.measure_text("0", f).1;
        c.ink_rows(sample, f).unwrap_or(((lh as f32 * 0.22).round() as i32, (lh as f32 * 0.78).round() as i32))
    });
    let (h0, h1) = ((ink[0].1 - ink[0].0).max(1), (ink[1].1 - ink[1].0).max(1));
    let want = t.s(3.0).max(((h0.min(h1)) as f32 * 0.4).round() as i32);
    let room = t.inner_h + 2 * t.s(2.0);
    let gap = want.min(room - h0 - h1).max(t.s(1.0));
    let top = y + (t.inner_h - (h0 + gap + h1)) / 2;
    [(top - ink[0].0, ink[0]), (top + h0 + gap - ink[1].0, ink[1])]
}

/// Two lines of figures in the same font (used / free, download / upload): their `y` and the ink
/// rows of a digit inside the line box.
fn two_rows(c: &mut Canvas, t: &Theme, y: i32, f: FontSpec) -> ([i32; 2], (i32, i32)) {
    let r = stack_rows(c, t, y, [(f, DIGITS), (f, DIGITS)]);
    ([r[0].0, r[1].0], r[0].1)
}

/// The ink of a changing figure: every digit, so the line never moves with the value.
const DIGITS: &str = "0123456789";


pub struct MemText;

impl MemText {
    fn rows(m: &MetricsData) -> [String; 2] {
        [format_size(m.mem.used), format_size(m.mem.total.saturating_sub(m.mem.used))]
    }
}

impl Widget for MemText {
    fn kind(&self) -> Kind {
        Kind::Mem
    }
    fn width(&self, c: &mut Canvas, t: &Theme, m: &MetricsData) -> i32 {
        let f = t.font(10.0, FW_SEMIBOLD);
        // no value is wider than the total (over 100 GB the figures gain a digit)
        let reserve = c.measure_text(&format_size(88 * 1024 * 1024 * 1024 + 900 * 1024 * 1024), f).0.max(c.measure_text(&format_size(m.mem.total), f).0);
        let cur = Self::rows(m).iter().map(|v| c.measure_text(v, f).0).max().unwrap_or(0);
        label_width(t) + reserve.max(cur)
    }

    fn draw(&self, c: &mut Canvas, x: i32, y: i32, t: &Theme, m: &MetricsData) {
        draw_label(c, x, y, t, "RAM");
        let x = x + label_width(t);
        let f = t.font(10.0, FW_SEMIBOLD);
        let w = self.width(c, t, m) - label_width(t);
        let (tops, _) = two_rows(c, t, y, f);
        for (i, v) in Self::rows(m).iter().enumerate() {
            let vw = c.measure_text(v, f).0;
            let col = if i == 0 { t.value_color(Kind::Mem, m.mem.pct) } else { t.text };
            c.draw_text(v, x + (w - vw), tops[i], f, col);
        }
    }
}


pub struct DualChart(pub Kind);

impl Widget for DualChart {
    fn kind(&self) -> Kind {
        self.0
    }
    fn width(&self, _c: &mut Canvas, t: &Theme, _m: &MetricsData) -> i32 {
        label_width(t) + t.s(t.chart_w)
    }

    fn draw(&self, c: &mut Canvas, x: i32, y: i32, t: &Theme, m: &MetricsData) {
        draw_label(c, x, y, t, &t.label(self.0));
        let x = x + label_width(t);
        let w = t.s(t.chart_w);
        t.chart_frame(c, x, y, w, t.inner_h);
        // upload / write above the middle, download / read below, each half scaled to its own peak
        let (a, b, ca, cb, floor) = pair_history(self.0, m, t);
        let pad = t.s(1.0);
        c.mirror_chart(x + pad, y + pad, w - pad * 2, t.inner_h - pad * 2, &b, &a, cb, ca, floor, t.line_w());
    }
}


pub struct BatteryWidget;

impl Widget for BatteryWidget {
    fn kind(&self) -> Kind {
        Kind::Battery
    }
    fn width(&self, c: &mut Canvas, t: &Theme, m: &MetricsData) -> i32 {
        if m.battery.is_none() {
            return 0;
        }
        let f = t.font(9.5, FW_NORMAL);
        c.measure_text("100%", f).0 + t.s(3.0) + t.s(22.0)
    }

    fn draw(&self, c: &mut Canvas, x: i32, y: i32, t: &Theme, m: &MetricsData) {
        let Some(b) = m.battery else { return };
        let f = t.font(9.5, FW_NORMAL);
        let text = format!("{}%", (b.level * 100.0).round() as i32);
        let (tw, th) = c.measure_text(&text, f);
        c.draw_text(&text, x, y + (t.inner_h - th) / 2, f, t.text);
        let bx = x + tw + t.s(3.0);
        let bw = t.s(20.0);
        let bh = t.s(10.0);
        let by = y + (t.inner_h - bh) / 2;
        c.stroke_round_rect_r(bx, by, bw, bh, 1.0, t.dim);
        c.fill_rect(bx + bw, by + bh / 2 - t.s(1.5), t.s(1.5), t.s(3.0), t.dim); // nub
        // plugged in: the accent colour; on battery white, warm under 30 %, critical under 15 %
        // (the two warning levels of every other widget)
        let fill_col = if b.charging || b.on_ac {
            t.accent
        } else if b.level < 0.15 {
            crate::canvas::CRIT
        } else if b.level < 0.3 {
            crate::canvas::WARM
        } else {
            t.text
        };
        // inset as the outline, at every DPI
        let pad = t.s(2.0);
        let inner = bw - 2 * pad;
        let fw = ((inner as f32) * b.level).round().max(1.0) as i32;
        c.fill_rect(bx + pad, by + pad, fw, bh - 2 * pad, fill_col);
    }
}


/// The CPU and GPU temperatures side by side, each with where it comes from above it, like the
/// Mini widget (a lone SSD value when neither reports); takes no room on a machine that reports
/// no temperature at all.
pub struct TempWidget;

/// CPU (1) and GPU (2) shown once since the start: their columns stay while a value is briefly
/// missing (after waking up, a laptop GPU asleep), so the widgets beside them do not shift. Not
/// in the widget: a settings change builds the widgets anew.
static TEMP_SEEN: std::sync::atomic::AtomicU8 = std::sync::atomic::AtomicU8::new(0);

impl TempWidget {
    fn columns(&self, m: &MetricsData) -> Vec<(&'static str, Option<f32>)> {
        self.columns_with(m, &TEMP_SEEN)
    }

    fn columns_with(&self, m: &MetricsData, seen: &std::sync::atomic::AtomicU8) -> Vec<(&'static str, Option<f32>)> {
        let (cpu, gpu) = (m.cpu_temp, m.gpu_temp);
        // the CPU's comes only from the sensor helper: turned off, its column goes
        if !m.helper_enabled {
            seen.fetch_and(!1, std::sync::atomic::Ordering::Relaxed);
        }
        let now = u8::from(cpu.is_some()) | (u8::from(gpu.is_some()) << 1);
        let seen = seen.fetch_or(now, std::sync::atomic::Ordering::Relaxed) | now;
        // never a CPU or GPU value, but another one standing in: that one (once they were
        // there, their columns stay)
        if seen == 0 {
            if let Some(h) = m.headline_temp() {
                return vec![(h.0, Some(h.1))];
            }
        }
        let mut out = Vec::with_capacity(2);
        if seen & 1 != 0 {
            out.push(("CPU", cpu));
        }
        if seen & 2 != 0 {
            out.push(("GPU", gpu));
        }
        out
    }

    /// Width of one label-over-value column; the same for every column so the strip stays
    /// steady as values change.
    fn column_w(&self, c: &mut Canvas, t: &Theme) -> i32 {
        let reserve = c.measure_text("100\u{00B0}", t.font(11.0, FW_SEMIBOLD)).0;
        let lw = c.measure_text("CPU", t.font(7.5, FW_NORMAL)).0;
        reserve.max(lw)
    }
}

fn temp_text(v: f32) -> String {
    format!("{v:.0}\u{00B0}")
}

/// Temperatures: normal up to 80 °C, warm from there, critical from 90 °C.
pub fn temp_color(c: f32, base: Color) -> Color {
    crate::canvas::level_color(c, 80.0, 90.0, base)
}

/// Drives get hot sooner: warm from 60 °C, critical from 70 °C.
pub fn disk_temp_color(c: f32, base: Color) -> Color {
    crate::canvas::level_color(c, 60.0, 70.0, base)
}

/// Load and usage (0..1) as text in the windows: warm from 85 %, critical from 95 %.
pub fn load_color(v: f32, base: Color) -> Color {
    crate::canvas::level_color(v, 0.85, 0.95, base)
}

impl Widget for TempWidget {
    fn kind(&self) -> Kind {
        Kind::Sensors
    }
    fn width(&self, c: &mut Canvas, t: &Theme, m: &MetricsData) -> i32 {
        let n = self.columns(m).len() as i32;
        if n == 0 {
            return 0;
        }
        n * self.column_w(c, t) + (n - 1) * t.s(4.0)
    }
    fn draw(&self, c: &mut Canvas, x: i32, y: i32, t: &Theme, m: &MetricsData) {
        let temps = self.columns(m);
        if temps.is_empty() {
            return;
        }
        let w = self.column_w(c, t);
        let gap = t.s(4.0);
        let lf = t.font(7.5, FW_NORMAL);
        let vf = t.font(11.0, FW_SEMIBOLD);
        let mut cx = x;
        for (src, v) in temps {
            let lw = c.measure_text(src, lf).0;
            let Some(v) = v else {
                let text = "--\u{00B0}";
                let vw = c.measure_text(text, vf).0;
                let [(ly, _), (vy, _)] = stack_rows(c, t, y, [(lf, src), (vf, DIGITS)]);
                c.draw_text(src, cx + (w - lw) / 2, ly, lf, t.dim);
                c.draw_text(text, cx + (w - vw) / 2, vy, vf, t.dim);
                cx += w + gap;
                continue;
            };
            let text = temp_text(v);
            let vw = c.measure_text(&text, vf).0;
            let [(ly, _), (vy, _)] = stack_rows(c, t, y, [(lf, src), (vf, DIGITS)]);
            c.draw_text(src, cx + (w - lw) / 2, ly, lf, t.dim);
            let col = match t.mode(Kind::Sensors) {
                ColorMode::Mono => t.text,
                ColorMode::Fixed(f) => f,
                // a drive standing in for the CPU and GPU: the drive limits, as in its windows
                _ if src == "SSD" => disk_temp_color(v, t.text),
                _ => temp_color(v, t.text),
            };
            c.draw_text(&text, cx + (w - vw) / 2, vy, vf, col);
            cx += w + gap;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn theme() -> Theme {
        Theme {
            text: Color::rgb(240, 240, 240),
            dim: Color::rgb(150, 150, 150),
            minor: Color::rgb(150, 150, 150),
            stat: Color::rgb(240, 240, 240),
            accent: BLUE,
            light: false,
            scale: 1.0,
            inner_h: 26,
            labels: true,
            font_scale: 1.0,
            small_scale: 1.0,
            title_scale: 1.0,
            down: DOWN,
            up: UP,
            cpu_name: String::new(),
            gpu_name: String::new(),
            split_pe: true,
            chart_w: 34.0,
            bar_w: 3.0,
            modes: [ColorMode::Accent; 7],
            net_rx: true,
            net_tx: true,
            external_ip: false,
        }
    }

    #[test]
    fn temperatures_have_two_warning_levels() {
        use crate::canvas::{CRIT, WARM};
        let t = theme();
        assert_eq!(temp_color(40.0, t.text), t.text);
        assert_eq!(temp_color(79.0, t.text), t.text);
        assert_eq!(temp_color(80.0, t.text), WARM);
        assert_eq!(temp_color(89.0, t.text), WARM);
        assert_eq!(temp_color(90.0, t.text), CRIT);
        assert_eq!(disk_temp_color(59.0, t.text), t.text);
        assert_eq!(disk_temp_color(60.0, t.text), WARM);
        assert_eq!(disk_temp_color(70.0, t.text), CRIT);
        assert_eq!(load_color(0.5, t.text), t.text);
        assert_eq!(load_color(0.85, t.text), WARM);
        assert_eq!(load_color(0.95, t.text), CRIT);
    }

    #[test]
    fn ring_widgets_exist_for_cpu_memory_and_gpu() {
        for name in ["cpu_ring", "mem_ring", "gpu_ring"] {
            assert!(CATALOG.iter().any(|(_, n, label)| *n == name && *label == "widget.ring"), "{name}");
            assert_eq!(build(&[name.to_string()]).len(), 1, "{name}");
        }
        let t = theme();
        let mut c = Canvas::new();
        let w = Ring(Kind::Mem).width(&mut c, &t, &MetricsData::default());
        assert_eq!(w, label_width(&t) + 30, "a 26 px row gets a 30 px ring");
    }

    #[test]
    fn temperature_columns_stay_while_a_value_is_missing() {
        use std::sync::atomic::AtomicU8;
        let seen = AtomicU8::new(0);
        let both = MetricsData { cpu_temp: Some(48.0), gpu_temp: Some(41.0), helper_enabled: true, ..Default::default() };
        assert_eq!(TempWidget.columns_with(&both, &seen), vec![("CPU", Some(48.0)), ("GPU", Some(41.0))]);
        // a new widget (a settings change) still knows them
        let gpu_asleep = MetricsData { cpu_temp: Some(50.0), helper_enabled: true, ..Default::default() };
        assert_eq!(TempWidget.columns_with(&gpu_asleep, &seen), vec![("CPU", Some(50.0)), ("GPU", None)]);
        let waking = MetricsData { helper_enabled: true, ..Default::default() };
        assert_eq!(TempWidget.columns_with(&waking, &seen).len(), 2, "after waking up");
        // advanced sensors turned off: no CPU value comes any more, its column goes
        let off = MetricsData { gpu_temp: Some(40.0), ..Default::default() };
        assert_eq!(TempWidget.columns_with(&off, &seen), vec![("GPU", Some(40.0))]);
        // never had a GPU: one column only
        assert_eq!(TempWidget.columns_with(&gpu_asleep, &AtomicU8::new(0)), vec![("CPU", Some(50.0))]);
    }
}
