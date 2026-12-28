//! What the detail windows show, one function per window (CPU, memory, GPU, network, drives,
//! battery, sensors). The building blocks and the window itself are in `popup`.

use super::*;

/// "Ø 1620 MHz · max. 2100 MHz": the running figures of a value as a small tag.
pub(super) fn stat_tag(s: Option<crate::metrics::sensorview::Stat>, f: impl Fn(f32) -> String) -> Option<String> {
    let s = s?;
    Some(format!("{} \u{00B7} {}", tf("popup.avg", &[("v", &f(s.avg()))]), tf("popup.peak", &[("v", &f(s.max))])))
}

pub(super) fn ghz_short(mhz: f32) -> String {
    format!("{} GHz", crate::util::format_decimal(mhz as f64 / 1000.0, 2))
}

pub(super) fn mhz_short(mhz: f32) -> String {
    format!("{mhz:.0} MHz")
}

/// A current value in the small-values colour with its average and peak as a tag in the
/// average/min/max colour.
pub(super) fn stat_row(ui: &mut Ui, label: &str, value: &str, tag: Option<String>) {
    let tc = ui.t.stat;
    let vc = ui.t.minor;
    ui.tag_row(label, tag.as_deref().map(|s| (s, tc)), value, vc);
}

/// A row of the sensors panel by key: `prefix` names the hardware, `ends` the value.
pub(super) fn sensor_row<'a>(groups: &'a [crate::metrics::sensorview::Group], prefix: &str, ends: &[&str]) -> Option<&'a crate::metrics::sensorview::Row> {
    groups.iter().flat_map(|g| g.rows.iter()).find(|r| r.key.starts_with(prefix) && ends.iter().any(|e| r.key.ends_with(e)))
}

/// Number formats of the usage and temperature tables: the current value in full, the running
/// figures short.
pub(super) fn deg_now(v: f32) -> String {
    format!("{v:.0} \u{00B0}C")
}
pub(super) fn deg(v: f32) -> String {
    format!("{v:.0}\u{00B0}")
}
pub(super) fn watt_now(v: f32) -> String {
    format!("{} W", crate::util::format_decimal(v as f64, 1))
}
pub(super) fn watt(v: f32) -> String {
    format!("{v:.0} W")
}
/// (three places, as in the sensors panel)
pub(super) fn volt(v: f32) -> String {
    format!("{} V", crate::util::format_decimal(v as f64, 3))
}

/// The table "Usage and temperature": one line per sensor row found (label, how the current
/// value and the running figures read, whether it is a temperature).
pub(super) fn usage_table(ui: &mut Ui, m: &MetricsData, rows: &[(String, &crate::metrics::sensorview::Row, fn(f32) -> String, fn(f32) -> String)]) {
    if rows.is_empty() {
        // without administrator rights the helper reads no CPU power or voltage (not while it still
        // starts, nor when it has the rights and only the PawnIO driver is missing)
        let why = if sensors_pending(m) {
            t("popup.collecting")
        } else if m.helper_enabled && m.helper.running && !m.helper.elevated {
            t("popup.needs_admin")
        } else {
            t("popup.not_available")
        };
        // one name for its three texts: hidden stays hidden when the reason changes
        ui.name_next("popup.usage_why");
        ui.row_lv(&why, "", ui.t.dim, ui.t.dim);
        // the clock above still has its average and peak
        ui.stats_since(m);
        return;
    }
    let heads = [t("popup.col_now"), t("popup.col_avg"), t("popup.col_min"), t("popup.col_max")];
    let dim = ui.t.stat;
    let table: Vec<TableRow> = rows
        .iter()
        .filter_map(|(label, r, now, short)| {
            let v = r.number()?;
            // a hot temperature keeps its warning colour
            let col = match r.value {
                crate::metrics::sensorview::Value::Temp(v) => sensor_temp_color(&r.key, v, ui.t.minor),
                _ => ui.t.minor,
            };
            let (a, lo, hi) = match m.sensor_stats.get(&r.key) {
                Some(s) => (short(s.avg()), short(s.min), short(s.max)),
                None => ("\u{2013}".into(), "\u{2013}".into(), "\u{2013}".into()),
            };
            Some(TableRow { label: label.clone(), label_color: None, cells: vec![(now(v), col, true), (a, dim, false), (lo, dim, false), (hi, dim, false)], part: None })
        })
        .collect();
    ui.table(&heads, &table);
    ui.stats_since(m);
}

pub(super) fn draw_cpu(ui: &mut Ui, m: &MetricsData) {
    let mut right = String::new();
    // cores, not threads (SMT siblings are threads)
    let cores = m.cpu_smt.iter().filter(|s| !**s).count().max(1);
    if !m.cpu_cores.is_empty() {
        let threads = m.cpu_cores.len();
        let c = if cores == 1 { t("popup.cores_one") } else { tf("popup.cores_only", &[("c", &cores.to_string())]) };
        right = if threads > cores { tf("popup.cores_threads", &[("cores", &c), ("t", &threads.to_string())]) } else { c };
    }
    // an own name ("Ryzen 7") becomes the title, the reported one stays below it
    let title = if ui.t.cpu_name.is_empty() { t("popup.cpu") } else { ui.t.cpu_name.clone() };
    ui.title_r(&title, &m.cpu_name, &right);
    let hist: Vec<f32> = m.cpu_history.iter().cloned().collect();
    ui.chart(&hist, 70.0, ui.t.accent);
    ui.group_begin();
    ui.row_colored(&t("popup.load"), &pct(m.cpu_total), load_color(m.cpu_total, ui.t.minor));
    let minor = ui.t.minor;
    ui.row_colored(&t("popup.system"), &pct(m.cpu_system), minor);
    ui.row_colored(&t("popup.user"), &pct(m.cpu_user), minor);
    ui.row_colored(&t("popup.idle"), &pct((1.0 - m.cpu_total).max(0.0)), minor);
    if m.cpu_sockets > 1 {
        ui.row(&t("popup.sockets"), &m.cpu_sockets.to_string());
    }
    let sockets = if m.cpu_sockets > 1 { tf("popup.sockets_suffix", &[("n", &m.cpu_sockets.to_string())]) } else { String::new() };
    let cores_title = if m.cpu_hybrid() {
        // load and current clock per core class
        let (pn, en, pl, el) = m.cpu_pe();
        let top = m.cpu_classes.iter().cloned().max().unwrap_or(0);
        // names of their own for "Customise": the labels carry numbers and the language
        ui.name_next("popup.p_cores");
        ui.row_colored(&tf("popup.p_cores", &[("n", &pn.to_string())]), &with_clock(pct(pl), m.cpu_clock(Some(top))), minor);
        ui.name_next("popup.e_cores");
        ui.row_colored(&tf("popup.e_cores", &[("n", &en.to_string())]), &with_clock(pct(el), m.cpu_clock_e()), minor);
        if let Some(mhz) = m.cpu_clock(Some(top)) {
            ui.name_next("popup.clock_p");
            stat_row(ui, &tf("popup.clock_of", &[("what", "P")]), &clock_text(mhz), stat_tag(m.sensor_stats.get(crate::metrics::CPU_CLOCK_P), ghz_short));
        }
        if let Some(mhz) = m.cpu_clock_e() {
            ui.name_next("popup.clock_e");
            stat_row(ui, &tf("popup.clock_of", &[("what", "E")]), &clock_text(mhz), stat_tag(m.sensor_stats.get(crate::metrics::CPU_CLOCK_E), ghz_short));
        }
        tf("popup.cores_pe", &[("p", &pn.to_string()), ("e", &en.to_string()), ("sockets", &sockets)])
    } else {
        if let Some(mhz) = m.cpu_clock(None) {
            stat_row(ui, &t("popup.clock"), &clock_text(mhz), stat_tag(m.sensor_stats.get(crate::metrics::CPU_CLOCK), ghz_short));
        }
        // cores, not threads (the bars below are threads, the title above counts both)
        tf("popup.cores", &[("n", &cores.to_string()), ("sockets", &sockets)])
    };
    // usage and temperature with the running figures since the start
    let groups = crate::metrics::sensorview::build(m);
    let mut rows: Vec<(String, &crate::metrics::sensorview::Row, fn(f32) -> String, fn(f32) -> String)> = Vec::new();
    if let Some(r) = sensor_row(&groups, "cpu|", &["|power"]) {
        rows.push((t("popup.consumption"), r, watt_now, watt));
    }
    if let Some(r) = sensor_row(&groups, "cpu|", &["|temp"]) {
        rows.push((t("popup.temperature"), r, deg_now, deg));
    }
    if let Some(r) = sensor_row(&groups, "cpu|", &["|voltage"]) {
        rows.push((t("popup.voltage"), r, volt, volt));
    }
    ui.group(&t("popup.usage_temp"));
    usage_table(ui, m, &rows);
    ui.section_k(&cores_title, "popup.cores");
    let breaks = m.cpu_breaks();
    ui.cores(&m.cpu_cores, &m.cpu_classes, &breaks, &m.cpu_smt, &m.cpu_ids);
    ui.group_k(&t("popup.top_processes"), "popup.top_processes");
    ui.processes(&m.top_cpu, ProcMode::Cpu, m.top_n);
    ui.group_end();
}

pub(super) fn draw_mem(ui: &mut Ui, m: &MetricsData) {
    let total = tf("popup.total", &[("size", &format_bytes(m.mem.total))]);
    let line = match &m.mem_summary {
        Some(s) => format!("{total} · {s}"),
        None => total,
    };
    let channels = m.mem_channels.map(|n| if n == 1 { t("popup.channels_one") } else { tf("popup.channels", &[("n", &n.to_string())]) }).unwrap_or_default();
    ui.title_r(&t("popup.memory"), &line, &channels);
    let hist: Vec<f32> = m.mem_history.iter().cloned().collect();
    ui.chart(&hist, 70.0, ui.t.accent);
    ui.group_begin();
    // the load in the small-values colour (warning colours when it is high), used red, free blue
    ui.row_colored(&t("popup.usage"), &pct(m.mem.pct), load_color(m.mem.pct, ui.t.minor));
    ui.row_colored(&t("popup.used"), &format_bytes(m.mem.used), ui.t.minor);
    ui.row_colored(&t("popup.free"), &format_bytes(m.mem.total.saturating_sub(m.mem.used)), ui.t.minor);
    let (used, limit) = (format_bytes(m.mem.commit_used), format_bytes(m.mem.commit_total));
    let minor = ui.t.minor;
    ui.row_parts(&t("popup.committed"), &[(used.as_str(), minor), (" / ", ui.t.dim), (limit.as_str(), minor)], ui.t.dim);
    if m.mem_processes > 0 {
        // where the physical memory goes: process private sets, kernel pools, the rest of "used"
        // (driver-locked pages such as VM memory, shared/mapped pages, hardware reserved) and
        // what is still available (the standby file cache lives in there)
        let kernel = m.mem_kernel_paged + m.mem_kernel_nonpaged;
        let other = m.mem.used.saturating_sub(m.mem_processes).saturating_sub(kernel);
        let available = m.mem.total.saturating_sub(m.mem.used);
        ui.group(&t("popup.where_it_goes"));
        ui.pie(&[
            (t("popup.processes_private"), m.mem_processes, ui.t.accent),
            (t("popup.kernel_pools"), kernel, Color::rgb(0xAF, 0x52, 0xDE)),
            (t("popup.other_memory"), other, Color::rgb(0xFF, 0x95, 0x00)),
            (t("popup.available_memory"), available, ui.t.dim.alpha(0.45)),
        ]);
        ui.row_colored(&t("popup.file_cache"), &format_bytes(m.mem_cache), ui.t.minor);
    }
    ui.group_k(&t("popup.top_processes"), "popup.top_processes");
    ui.processes(&m.top_mem, ProcMode::Mem, m.top_n);
    ui.group_end();
}

pub(super) fn draw_gpu(ui: &mut Ui, m: &MetricsData) {
    let size = if m.vram_total > 0 { format_bytes(m.vram_total) } else { String::new() };
    let title = if ui.t.gpu_name.is_empty() { t("popup.gpu") } else { ui.t.gpu_name.clone() };
    ui.title_r(&title, &m.gpu_name, &size);
    let hist: Vec<f32> = m.gpu_history.iter().cloned().collect();
    ui.chart(&hist, 70.0, ui.t.accent);
    let groups = crate::metrics::sensorview::build(m);
    let prefix = main_gpu_prefix(&groups, m);
    let prefix = prefix.as_str();
    ui.group_begin();
    match m.gpu {
        Some(v) => ui.row_colored(&t("popup.load"), &pct(v), load_color(v, ui.t.minor)),
        None => ui.row(&t("popup.load"), &t("popup.na")),
    }
    // current clocks with their average and peak since the start
    for (end, label) in [("|clock", "popup.clock"), ("|memory_clock", "popup.memory_clock")] {
        if let Some(r) = sensor_row(&groups, prefix, &[end]) {
            if let Some(v) = r.number() {
                stat_row(ui, &t(label), &mhz_short(v), stat_tag(m.sensor_stats.get(&r.key), mhz_short));
            }
        }
    }
    // every fan of the card ("Fan 1", "Fan 2"), also when it stands still at idle
    let fans: Vec<(&str, &str, f32, Option<f32>)> = groups
        .iter()
        .flat_map(|g| g.rows.iter())
        .filter_map(|r| match r.value {
            crate::metrics::sensorview::Value::Fan { rpm, control } if r.key.starts_with(prefix) => Some((r.key.as_str(), r.label.as_str(), rpm, control)),
            _ => None,
        })
        .collect();
    for (key, label, rpm, control) in &fans {
        // named by the sensor, not by "Lüfter 2" / "Fan 2": hidden and moved in every language
        ui.name_next(key);
        match control {
            Some(c) => ui.row_colored(label, &format!("{rpm:.0} RPM \u{00B7} {c:.0}%"), ui.t.minor),
            None => ui.row_colored(label, &format!("{rpm:.0} RPM"), ui.t.minor),
        }
    }
    if fans.is_empty() {
        if let Some(rpm) = m.gpu_fan_rpm {
            ui.row_colored(&t("popup.fan"), &format!("{rpm} RPM"), ui.t.minor);
        }
    }
    let mut rows: Vec<(String, &crate::metrics::sensorview::Row, fn(f32) -> String, fn(f32) -> String)> = Vec::new();
    if let Some(r) = sensor_row(&groups, prefix, &["|power"]) {
        rows.push((t("popup.consumption"), r, watt_now, watt));
    }
    if let Some(r) = sensor_row(&groups, prefix, &["|popup.temperature", "gpu|builtin|temp"]) {
        rows.push((t("popup.temperature"), r, deg_now, deg));
    }
    if let Some(r) = sensor_row(&groups, prefix, &["|popup.hotspot"]) {
        rows.push((t("popup.hotspot"), r, deg_now, deg));
    }
    if let Some(r) = sensor_row(&groups, prefix, &["|popup.vram_temp"]) {
        rows.push(("VRAM".into(), r, deg_now, deg));
    }
    ui.group(&t("popup.usage_temp"));
    usage_table(ui, m, &rows);
    if m.vram_budget > 0 || m.vram_total > 0 {
        ui.group(&t("popup.video_memory"));
        if m.vram_budget > 0 {
            // dedicated use against the dedicated memory, as Task Manager does (an integrated
            // GPU's budget is the shared memory too: its bar would look empty)
            let frac = m.vram_used as f32 / if m.vram_total > 0 { m.vram_total } else { m.vram_budget } as f32;
            // in use: a value of the moment; budget and dedicated memory are fixed sizes
            ui.bar_row_vc(&t("popup.used"), frac, &format_bytes(m.vram_used), ui.t.accent, load_color(frac, ui.t.minor));
            ui.row(&t("popup.budget"), &format_bytes(m.vram_budget));
        }
        if m.vram_total > 0 {
            ui.row(&t("popup.dedicated"), &format_bytes(m.vram_total));
        }
    }
    if let Some(a) = &m.gpu_primary {
        ui.group(&t("popup.adapter"));
        let vendor = a.vendor();
        let ids = format!("{:04X}:{:04X}", a.vendor_id, a.device_id);
        ui.row(&t("popup.vendor_device"), &if vendor.is_empty() { ids } else { format!("{vendor} {ids}") });
        if !a.driver.is_empty() {
            ui.row(&t("popup.driver"), &a.driver);
        }
    }
    if m.gpu_adapters.len() > 1 {
        ui.group(&t("popup.all_adapters"));
        for a in &m.gpu_adapters {
            ui.row(&a.name, &if a.dedicated > 0 { format_bytes(a.dedicated) } else { t("popup.shared") });
        }
    }
    // the apps on this card now, last like in the CPU and memory windows
    if m.gpu_available {
        ui.group_k(&t("popup.top_processes"), "popup.top_processes");
        ui.processes(&m.top_gpu, ProcMode::Gpu, m.top_n);
    }
    ui.group_end();
}

pub(super) fn draw_net(ui: &mut Ui, m: &MetricsData) {
    let iface = m.net_ifaces.iter().find(|i| i.alias == m.net_iface);
    let desc = iface.map(|i| i.description.clone()).filter(|d| !d.is_empty() && *d != m.net_iface);
    let line = match desc {
        Some(d) => format!("{} · {d}", m.net_iface),
        None => m.net_iface.clone(),
    };
    // link speed of the interface in the title, on the right
    let speed = iface.map(|i| i.speed).filter(|s| *s > 0).map(link_speed).unwrap_or_default();
    ui.title_r(&t("popup.network"), &line, &speed);
    // the Download / Upload rows switch their series in the chart on and off
    let (show_rx, show_tx) = (ui.t.net_rx, ui.t.net_tx);
    let rx: Vec<f32> = if show_rx { m.net_history.iter().map(|v| v.0).collect() } else { Vec::new() };
    let tx: Vec<f32> = if show_tx { m.net_history.iter().map(|v| v.1).collect() } else { Vec::new() };
    let max = ui.chart2(&rx, &tx, 70.0, ui.t.down, ui.t.up, 10.0 * 1024.0);
    let (down, up) = (t("popup.download"), t("popup.upload"));
    ui.legend(&[(&down, ui.on_off(ui.t.down, show_rx)), (&up, ui.on_off(ui.t.up, show_tx)), (&tf("popup.scale", &[("rate", &format_bytes_rate(max as f64))]), ui.t.dim.alpha(0.0))]);
    ui.group_begin();
    let start = ui.here();
    ui.row_lv(&down, &format_bytes_rate(m.net_rx), ui.on_off(ui.t.dim, show_rx), ui.on_off(ui.t.down, show_rx));
    ui.clickable(start, Action::ToggleNetSeries(true));
    let start = ui.here();
    ui.row_lv(&up, &format_bytes_rate(m.net_tx), ui.on_off(ui.t.dim, show_tx), ui.on_off(ui.t.up, show_tx));
    ui.clickable(start, Action::ToggleNetSeries(false));

    // addresses: every one copies on a click; the external one only when the user wants it
    ui.group(&t("popup.addresses"));
    let internal = m.net_ip.split(", ").next().unwrap_or("").split('/').next().unwrap_or("").trim().to_string();
    if internal.is_empty() {
        ui.row_lv(&t("popup.internal_ip"), &t("popup.na"), ui.t.dim, ui.t.dim);
    } else {
        ui.copy_row(&t("popup.internal_ip"), &internal);
    }
    if !ui.t.external_ip {
        ui.pill_row(&t("popup.external_ip"), &t("popup.fetch"), Action::FetchExternalIp);
    } else {
        let st = crate::extip::status();
        match (&st.ip, st.fetching, st.failed) {
            (Some(ip), _, _) => ui.copy_row(&t("popup.external_ip"), ip),
            (None, true, _) => ui.row_lv(&t("popup.external_ip"), &t("popup.fetching"), ui.t.dim, ui.t.dim),
            (None, false, true) => {
                // the same part as the address: hidden or moved, it stays so when the fetch fails
                ui.name_next("popup.external_ip");
                ui.pill_row(&t("popup.external_ip_failed"), &t("popup.retry"), Action::FetchExternalIp)
            }
            (None, false, false) => ui.row_lv(&t("popup.external_ip"), &t("popup.fetching"), ui.t.dim, ui.t.dim),
        }
    }
    if !m.net_gateway.is_empty() {
        ui.copy_row(&t("popup.gateway"), &m.net_gateway);
    }
    if !m.net_ping_host.is_empty() {
        // ICMP probe to the configured host while the popup is open
        let ms = |v: Option<f32>| v.map(|v| format!("{} ms", crate::util::format_decimal(v as f64, 1))).unwrap_or_else(|| t("popup.na"));
        // a name of its own: hidden stays hidden whatever host is measured
        ui.group_k(&tf("popup.ping", &[("host", &m.net_ping_host)]), "popup.ping");
        ui.row_colored(&t("popup.latency"), &ms(m.net_latency), ui.t.minor);
        ui.row_colored(&t("popup.jitter"), &ms(m.net_jitter), ui.t.minor);
    }

    // traffic: since the start, today, this month and everything counted so far
    ui.group(&t("popup.traffic"));
    let tr = &m.traffic;
    let (text, down, up) = (ui.t.text, ui.t.down, ui.t.up);
    // counted like the statistics window and the data cap (1 GB = 10^9 bytes)
    let vol = crate::util::format_volume;
    let cells = |rx: u64, tx: u64, bold: bool| vec![(vol(rx), down, bold), (vol(tx), up, bold)];
    let rows = vec![
        TableRow { label: tf("popup.since_time", &[("when", &crate::util::start_text())]), label_color: None, cells: cells(m.net_total_rx, m.net_total_tx, false), part: Some("popup.since_start") },
        TableRow { label: t("popup.today"), label_color: None, cells: cells(tr.today.0, tr.today.1, false), part: None },
        TableRow { label: t("popup.this_month"), label_color: None, cells: cells(tr.month.0, tr.month.1, false), part: None },
        TableRow { label: t("popup.total_all"), label_color: Some(text), cells: cells(tr.total.0, tr.total.1, true), part: None },
    ];
    ui.table(&[t("popup.received"), t("popup.sent")], &rows);
    // (nothing counted yet, or all reset: no "since" without a date)
    if let Some(since) = tr.since.map(crate::traffic::date_text) {
        ui.note(&tf("popup.traffic_note", &[("date", &since)]));
    }
    ui.button(&t("popup.open_stats"), Action::OpenTraffic);

    // the apps on the network now (received / sent), like the CPU and memory lists
    ui.group_k(&t("popup.top_processes"), "popup.top_processes");
    match &m.top_net {
        Some(list) => ui.processes(list, ProcMode::Net, m.top_n),
        // with admin rights the trace is only just starting
        None if crate::admin::is_elevated() => ui.note(&t("popup.collecting")),
        None => ui.note(&t("popup.net_needs_admin")),
    }
    ui.group_end();

    if !m.net_ifaces.is_empty() {
        ui.group(&t("popup.interfaces"));
        for (n, i) in m.net_ifaces.iter().enumerate() {
            if n > 0 {
                ui.space(4.0);
            }
            let start = ui.here();
            // hardware name (the Windows alias when an agent sends none)
            let name = if i.description.is_empty() { i.alias.clone() } else { i.description.clone() };
            let lc = ui.on_off(ui.t.text, i.enabled);
            if i.up {
                let (rx, tx) = (format_bytes_rate(i.rx_bps), format_bytes_rate(i.tx_bps));
                let parts = [(rx.as_str(), ui.on_off(ui.t.down, i.enabled)), (" / ", ui.on_off(ui.t.dim, i.enabled)), (tx.as_str(), ui.on_off(ui.t.up, i.enabled))];
                ui.row_parts(&name, &parts, lc);
            } else {
                ui.row_lv(&name, &t("popup.disconnected"), lc, ui.on_off(ui.t.dim, i.enabled));
            }
            // one line each: IPv4 addresses (every one copies on click), MAC (copies), link speed;
            // named after the adapter, so hiding or moving one stays with it when others come
            let dc = ui.on_off(ui.t.minor, i.enabled);
            if !i.ssid.is_empty() {
                // Wi-Fi: the network joined
                ui.name_next(&format!("{name}|ssid"));
                ui.info_row(&[(i.ssid.clone(), None)], "", dc);
            }
            if !i.ip.is_empty() {
                // shown as "10.10.24.30/24", copied without the prefix length
                let ips: Vec<(String, Option<String>)> = i.ip.split(", ").map(|a| (a.to_string(), Some(a.split('/').next().unwrap_or(a).to_string()))).collect();
                ui.name_next(&format!("{name}|ip"));
                ui.info_row(&ips, ", ", dc);
            }
            if !i.mac.is_empty() {
                ui.name_next(&format!("{name}|mac"));
                ui.info_row(&[(i.mac.clone(), Some(i.mac.clone()))], "", dc);
            }
            if i.speed > 0 {
                // Wi-Fi: "150 Mbit/s (802.11n, 2.4 GHz)"
                ui.name_next(&format!("{name}|speed"));
                let link = link_speed(i.speed);
                let wifi = if i.wifi.is_empty() { String::new() } else { format!(" ({})", i.wifi) };
                if i.up {
                    // what the adapter carries now (received + sent) in the colour of received
                    // data, what it can carry in that of sent data
                    let now = crate::util::format_bits_rate(i.rx_bps + i.tx_bps);
                    let full = tf("popup.throughput_of", &[("now", &now), ("speed", &link)]);
                    let (down, up, plain) = (ui.on_off(ui.t.minor, i.enabled), ui.on_off(ui.t.text, i.enabled), ui.on_off(ui.t.dim, i.enabled));
                    let parts = match (full.find(&now), full.rfind(&link)) {
                        (Some(a), Some(b)) if a + now.len() <= b => vec![
                            (full[..a].to_string(), plain),
                            (now.clone(), down),
                            (full[a + now.len()..b].to_string(), plain),
                            (link.clone(), up),
                            (format!("{}{wifi}", &full[b + link.len()..]), dc),
                        ],
                        _ => vec![(format!("{full}{wifi}"), dc)],
                    };
                    ui.info_parts(&parts);
                } else {
                    ui.info_row(&[(format!("{link}{wifi}"), None)], "", dc);
                }
            }
            ui.clickable(start, Action::ToggleNet(i.alias.clone()));
        }
    }
    ui.group_end();
}

/// "C: Windows", "D: Games, E: Data"; None for a disk without a drive letter.
pub(super) fn disk_label(d: &crate::metrics::disks::PhysicalDisk, drives: &[crate::metrics::drives::Drive]) -> Option<String> {
    if d.letters.is_empty() {
        return None;
    }
    let parts: Vec<String> = d
        .letters
        .iter()
        .map(|l| match drives.iter().find(|v| v.name == *l).map(|v| v.label.trim()).filter(|s| !s.is_empty()) {
            Some(label) => format!("{l} {label}"),
            None => l.clone(),
        })
        .collect();
    Some(parts.join(", "))
}

pub(super) fn draw_disk(ui: &mut Ui, m: &MetricsData) {
    let size: u64 = m.disks.iter().map(|d| d.size).sum();
    let line = match m.disks.len() {
        0 => String::new(),
        1 => disk_label(&m.disks[0], &m.drives).unwrap_or_else(|| m.disks[0].model.clone()),
        n => format!("{} \u{00B7} {}", tf("popup.physical_disks_n", &[("n", &n.to_string())]), format_bytes(size)),
    };
    ui.title(&t("popup.disk"), &line);
    let r: Vec<f32> = m.disk_history.iter().map(|v| v.0).collect();
    let w: Vec<f32> = m.disk_history.iter().map(|v| v.1).collect();
    let max = ui.chart2(&r, &w, 70.0, READ, WRITE, 1024.0 * 1024.0);
    let (read, write) = (t("popup.read"), t("popup.write"));
    ui.legend(&[(&read, READ), (&write, WRITE), (&tf("popup.scale", &[("rate", &format_bytes_rate(max as f64))]), ui.t.dim.alpha(0.0))]);
    ui.group_begin();
    ui.row_colored(&read, &format_bytes_rate(m.disk_read), READ);
    ui.row_colored(&write, &format_bytes_rate(m.disk_write), WRITE);
    // several drives: one table row each; a single drive keeps its card
    // (rows hidden while customising count too: one left keeps its card)
    let heading = t("smart.drives_heading");
    let listed = disks_listed(m, ui.disks_hidden, |d| ui.hides_in(&heading, &d.key));
    let shown = listed.len();
    let lists = |d: &crate::metrics::disks::PhysicalDisk| listed.iter().any(|l| l.key == d.key);
    if shown >= 2 {
        ui.group(&t("smart.drives_heading"));
        // a part of its own like every table: the loose rows above stay in their group
        let p = ui.begin("table");
        disk_table(ui, m);
        ui.end(p);
    }
    // one card per drive: its volumes, temperature, rates and SMART
    let cards: Vec<(usize, &crate::metrics::disks::PhysicalDisk)> = m.disks.iter().enumerate().filter(|(_, d)| shown < 2 && lists(d)).collect();
    for (n, d) in cards {
        let dc = ui.on_off(ui.t.dim, d.enabled);
        ui.group_r(&d.model, &d.model, &crate::drivewin::disk_kind(d), dc);
        let start = ui.here();
        for v in volume_cells(m, n, d, &lists) {
            match v.frac {
                _ if v.faded => ui.row_lv(&v.label, &v.value, dc, dc),
                None => ui.row(&v.label, &v.value),
                // nearly full: warm from 85 %, critical from 95 %
                Some(frac) => ui.bar_row(&v.label, frac, &v.value, load_color(frac, ui.t.accent)),
            }
        }
        if let Some(tc) = m.disk_temp(d) {
            let col = disk_temp_color(tc, ui.t.minor);
            ui.row_colored(&t("popup.temperature"), &format!("{tc:.0} \u{00B0}C"), ui.on_off(col, d.enabled));
        }
        let (r, w) = (format_bytes_rate(d.read_bps), format_bytes_rate(d.write_bps));
        let parts = [(r.as_str(), ui.on_off(READ, d.enabled)), (" / ", dc), (w.as_str(), ui.on_off(WRITE, d.enabled))];
        ui.row_parts(&t("popup.read_write"), &parts, dc);
        ui.clickable(start, Action::ToggleDisk(d.key.clone()));
        smart_rows(ui, m, d);
    }
    // drives on none of the listed disks: USB sticks, card readers, DVD, network
    let rest: Vec<&crate::metrics::drives::Drive> = m.drives.iter().filter(|v| !m.disks.iter().any(|d| d.letters.contains(&v.name))).collect();
    if !rest.is_empty() {
        ui.group(&t("smart.other_drives"));
        for d in rest {
            let used = d.total.saturating_sub(d.free);
            let frac = used as f32 / d.total.max(1) as f32;
            let mut label = if d.label.is_empty() { d.name.clone() } else { format!("{} {}", d.name, d.label) };
            // "(USB, exFAT)", "(NTFS)", "(DVD, UDF)"
            let tags: Vec<&str> = [d.kind, d.fs.as_str()].into_iter().filter(|s| !s.is_empty()).collect();
            if !tags.is_empty() {
                label.push_str(&format!(" ({})", tags.join(", ")));
            }
            if d.readonly {
                ui.row(&label, &tf("popup.total", &[("size", &format_bytes(d.total))]));
                continue;
            }
            ui.bar_row(&label, frac, &format_bytes(d.free), load_color(frac, ui.t.accent));
        }
    }
    ui.group_k(&t("popup.top_processes"), "popup.top_processes");
    ui.processes(&m.top_io, ProcMode::Io, m.top_n);
    ui.group_end();
}

/// The SMART part of a drive card: health and use at a glance; everything else in the drives
/// window.
pub(super) fn smart_rows(ui: &mut Ui, m: &MetricsData, d: &crate::metrics::disks::PhysicalDisk) {
    let Some(s) = m.smart_of(d) else {
        // without administrator rights the drives' SMART data cannot be read
        if m.helper_enabled && m.helper.running && !m.helper.elevated {
            ui.row_lv(&t("smart.title"), &t("popup.needs_admin"), ui.t.dim, ui.t.dim);
        }
        return;
    };
    let font = ui.font(9.5, FW_NORMAL);
    let (word, col) = crate::drivewin::status(ui.t, s);
    let life = match crate::drivewin::condition(s) {
        Some(p) if s.life == Some(p) => format!(" \u{00B7} {}", tf("smart.life", &[("v", &p.to_string())])),
        Some(p) => format!(" \u{00B7} {}", tf("smart.condition", &[("v", &p.to_string())])),
        None => String::new(),
    };
    let start = ui.here();
    let minor = ui.t.minor;
    ui.row_parts(&t("smart.status"), &[(&word, col), (&life, minor)], ui.t.dim);
    let tip = crate::drivewin::status_tip(s);
    for (y, h) in ui.spans(start) {
        ui.tips.push(Tip { x: ui.x0, y, w: ui.w, h, font, text: tip.clone() });
    }
    if s.has_counts() {
        let usage = format!("{} \u{00B7} {}", tf("smart.hours", &[("v", &crate::util::format_int(s.hours))]), tf("smart.cycles", &[("v", &crate::util::format_int(s.cycles))]));
        ui.row_colored(&t("smart.usage"), &usage, minor);
    }
    let start = ui.here();
    let accent = ui.t.accent;
    ui.name_next("smart.details");
    ui.row_lv(&format!("{} \u{203A}", t("smart.details")), "", accent, accent);
    ui.clickable(start, Action::OpenDrives(d.index));
}

/// Width of a text.
pub(super) fn wm(ui: &mut Ui, text: &str, font: FontSpec) -> i32 {
    ui.c.measure_text(text, font).0
}

/// Width of the disk window while it shows its drives as a table.
pub(super) const DISK_TABLE_DIP: f32 = 600.0;

/// One volume in a drive's row: label, fill (none: read-only or a part of another volume's
/// bar), the value on the right, faded.
pub(super) struct VolCell {
    pub(super) label: String,
    pub(super) frac: Option<f32>,
    pub(super) value: String,
    pub(super) faded: bool,
}

/// The volumes of disk `n`: a bar with the free space each; a volume over several drives
/// (spanned, striped) has its bar on the first one and a faded "part i of n" on the others.
/// `shown`: the drives listed (a volume over several shows its bar on the first one listed, not
/// on a hidden one).
pub(super) fn volume_cells(m: &MetricsData, n: usize, d: &crate::metrics::disks::PhysicalDisk, shown: &dyn Fn(&crate::metrics::disks::PhysicalDisk) -> bool) -> Vec<VolCell> {
    let mut vols = Vec::new();
    for l in &d.letters {
        let Some(v) = m.drives.iter().find(|v| v.name == *l) else { continue };
        let label = if v.label.is_empty() { v.name.clone() } else { format!("{} {}", v.name, v.label) };
        // counted over all its drives, hidden ones too
        let on: Vec<usize> = m.disks.iter().enumerate().filter(|(_, x)| x.letters.contains(l)).map(|(i, _)| i).collect();
        if on.iter().find(|i| **i == n || shown(&m.disks[**i])).is_some_and(|i| *i != n) {
            let i = on.iter().position(|x| *x == n).unwrap_or(0) + 1;
            vols.push(VolCell { label, frac: None, value: tf("smart.part_of", &[("i", &i.to_string()), ("n", &on.len().to_string())]), faded: true });
            continue;
        }
        let label = if on.len() > 1 { tf("smart.spans", &[("label", &label), ("n", &on.len().to_string())]) } else { label };
        if v.readonly {
            vols.push(VolCell { label, frac: None, value: tf("popup.total", &[("size", &format_bytes(v.total))]), faded: false });
            continue;
        }
        let frac = v.total.saturating_sub(v.free) as f32 / v.total.max(1) as f32;
        vols.push(VolCell { label, frac: Some(frac), value: format_bytes(v.free), faded: false });
    }
    vols
}

/// The drives as a table, one row each: model, volumes with their bars, temperature, rates
/// and SMART (rating, life, use and the way to all values in the drives window).
pub(super) fn disk_table(ui: &mut Ui, m: &MetricsData) {
    let f = ui.font(11.0, FW_NORMAL);
    let fv = ui.font(10.5, FW_NORMAL);
    let fs = ui.font(9.5, FW_NORMAL);
    let fh = ui.font(9.0, FW_NORMAL);
    let gap = ui.t.s(12.0);
    let lh = ui.c.measure_text("X", f).1;
    let lv = ui.c.measure_text("X", fv).1;
    let ls = ui.c.measure_text("X", fs).1;
    let bar_h = ui.t.s(4.0);
    let heads = [t("smart.col_drive"), t("smart.col_volumes"), t("smart.col_temp"), t("popup.read_write"), t("smart.col_smart")];
    let details = format!("{} \u{203A}", t("smart.details_short"));
    let heading = t("smart.drives_heading");

    // what each row shows, measured before anything is drawn
    struct Row<'a> {
        d: &'a crate::metrics::disks::PhysicalDisk,
        kind: String,
        vols: Vec<VolCell>,
        temp: Option<(String, Color)>,
        read: String,
        write: String,
        smart: Option<&'a crate::sensorhost::SmartDrive>,
    }
    let mut rows: Vec<Row> = m
        .disks
        .iter()
        .enumerate()
        .filter(|(_, d)| !ui.disks_hidden.contains(&d.key))
        .map(|(n, d)| {
            let vols = volume_cells(m, n, d, &|x| !ui.disks_hidden.contains(&x.key) && !ui.hides_in(&heading, &x.key));
            let temp = m.disk_temp(d).map(|tc| {
                let col = disk_temp_color(tc, ui.t.minor);
                (format!("{tc:.0} \u{00B0}C"), col)
            });
            Row {
                d,
                kind: crate::drivewin::disk_kind(d),
                vols,
                temp,
                read: format_bytes_rate(d.read_bps),
                write: format_bytes_rate(d.write_bps),
                smart: m.smart_of(d),
            }
        })
        .collect();
    // drives with a warning first (SMART caution, bad or no answer, warm), then in their order;
    // past the set number the rest is folded away
    let warn = |r: &Row| r.smart.is_some_and(|s| crate::drivewin::health(s) >= 2) || r.temp.as_ref().is_some_and(|(_, c)| *c != ui.t.minor);
    // the mouse is on the window: the rows keep their places, so a click lands where aimed;
    // a drive that turns to a warning (or one not in the list before) still moves up
    let order = &*ui.disk_order;
    let pos = |r: &Row| order.iter().position(|k| *k == r.d.key);
    let held = ui.hold_disks && !order.is_empty() && rows.iter().all(|r| pos(r).is_some_and(|i| !warn(r) || i < ui.disk_rows.max(1) as usize));
    if held {
        rows.sort_by_key(|r| pos(r).unwrap_or(usize::MAX));
    } else {
        rows.sort_by_key(|r| !warn(r));
        *ui.disk_order = rows.iter().map(|r| r.d.key.clone()).collect();
    }
    // a row the user hid takes no place among the shown ones
    rows.retain(|r| !ui.hides(&r.d.key));
    let limit = (ui.disk_rows.max(1) as usize).max(rows.iter().filter(|r| warn(r)).count());
    let folded = rows.len().saturating_sub(limit);
    if folded > 0 && !ui.disks_open {
        rows.truncate(limit);
    }
    let admin = m.helper_enabled && m.helper.running && !m.helper.elevated;
    let smart_lines = |s: &crate::sensorhost::SmartDrive| {
        let (word, col) = crate::drivewin::status(ui.t, s);
        let life = crate::drivewin::condition_suffix(s);
        let usage = tf("smart.usage_short", &[("h", &crate::util::format_int(s.hours)), ("c", &crate::util::format_int(s.cycles))]);
        (word, col, life, usage)
    };

    // columns: drive, volumes (takes the rest), temperature, rates, SMART
    let mut w_drive = wm(ui, &heads[0], fh);
    let mut w_temp = wm(ui, &heads[2], fh);
    let mut w_rw = wm(ui, &heads[3], fh);
    let mut w_smart = wm(ui, &heads[4], fh).max(wm(ui, &details, fs));
    for r in &rows {
        w_drive = w_drive.max(wm(ui, &r.d.model, f)).max(wm(ui, &r.kind, fs));
        if let Some((s, _)) = &r.temp {
            w_temp = w_temp.max(wm(ui, s, f));
        }
        w_rw = w_rw.max(wm(ui, &r.read, f)).max(wm(ui, &r.write, f));
        match r.smart {
            Some(s) => {
                let (word, _, life, usage) = smart_lines(s);
                w_smart = w_smart.max(wm(ui, &format!("{word}{life}"), f)).max(wm(ui, &usage, fs));
            }
            None if admin => w_smart = w_smart.max(wm(ui, &t("smart.admin_short"), fs)),
            None => {}
        }
    }
    let cap = ui.w * 3 / 10;
    if w_drive > cap {
        // the column gets only 3/10 of a wider window: ask for all of it at once
        ui.overflow = ui.overflow.max((w_drive - cap) * 10 / 3 + 1);
        w_drive = cap;
    }
    let min_vol = ui.t.s(170.0);
    let mut w_vol = ui.w - w_drive - w_temp - w_rw - w_smart - gap * 4;
    if w_vol < min_vol {
        ui.overflow = ui.overflow.max(min_vol - w_vol);
        w_vol = min_vol;
    }
    let x_drive = ui.x0;
    let x_vol = x_drive + w_drive + gap;
    let x_temp = x_vol + w_vol + gap;
    let x_rw = x_temp + w_temp + gap;
    let x_smart = x_rw + w_rw + gap;

    let head_c = ui.t.dim.alpha(0.85);
    ui.c.draw_text(&heads[0], x_drive, ui.y, fh, head_c);
    ui.c.draw_text(&heads[1], x_vol, ui.y, fh, head_c);
    let (h2, h3) = (wm(ui, &heads[2], fh), wm(ui, &heads[3], fh));
    ui.c.draw_text(&heads[2], x_temp + w_temp - h2, ui.y, fh, head_c);
    ui.c.draw_text(&heads[3], x_rw + w_rw - h3, ui.y, fh, head_c);
    ui.c.draw_text(&heads[4], x_smart, ui.y, fh, head_c);
    ui.y += ui.c.measure_text("X", fh).1 + ui.t.s(4.0);

    let line_c = ui.t.dim.alpha(0.15);
    for (i, r) in rows.iter().enumerate() {
        let d = r.d;
        let on = |c: Color| if d.enabled { c } else { c.alpha(0.45) };
        // its own key (the model, numbered when two drives share it), not the place in the
        // order: that changes when a drive gets warm or a caution
        let part = ui.begin_in(&d.key);
        if i > 0 {
            ui.c.fill_rect(ui.x0, ui.y, ui.w, 1, line_c);
            ui.y += ui.t.s(5.0);
        }
        let y0 = ui.y;
        // drive: model and kind; a click takes it out of the totals (or back in)
        ui.clipped(&d.model, x_drive, y0, w_drive, f, on(ui.t.text));
        ui.clipped(&r.kind, x_drive, y0 + lh, w_drive, fs, on(ui.t.dim));
        let mut bottom = y0 + lh + ls;
        // volumes: label and free space, the bar under them
        let mut y = y0;
        for v in &r.vols {
            let vw = wm(ui, &v.value, fv);
            let lc = if v.faded { ui.t.dim } else { ui.t.text };
            let vc = if v.faded { ui.t.dim } else { ui.t.minor };
            ui.clipped(&v.label, x_vol, y, w_vol - vw - ui.t.s(8.0), fv, on(lc));
            ui.c.draw_text(&v.value, x_vol + w_vol - vw, y, fv, on(vc));
            y += lv + ui.t.s(1.0);
            if let Some(frac) = v.frac {
                ui.c.fill_round_rect(x_vol, y, w_vol, bar_h, bar_h as f32 / 2.0, ui.t.dim.alpha(0.18));
                let fw = (w_vol as f32 * frac.clamp(0.0, 1.0)).round() as i32;
                if fw > 0 {
                    ui.c.fill_round_rect(x_vol, y, fw.max(bar_h), bar_h, bar_h as f32 / 2.0, on(load_color(frac, ui.t.accent)));
                }
                y += bar_h;
            }
            y += ui.t.s(4.0);
        }
        bottom = bottom.max(y - ui.t.s(4.0));
        // temperature and rates, right-aligned
        if let Some((s, c)) = &r.temp {
            let sw = wm(ui, s, f);
            ui.c.draw_text(s, x_temp + w_temp - sw, y0, f, on(*c));
        }
        let (rw, ww) = (wm(ui, &r.read, f), wm(ui, &r.write, f));
        ui.c.draw_text(&r.read, x_rw + w_rw - rw, y0, f, on(READ));
        ui.c.draw_text(&r.write, x_rw + w_rw - ww, y0 + lh, f, on(WRITE));
        bottom = bottom.max(y0 + lh * 2);
        // SMART: rating and life, use, and all values in the drives window
        match r.smart {
            Some(s) => {
                let (word, col, life, usage) = smart_lines(s);
                let (ww, _) = ui.c.draw_text(&word, x_smart, y0, f, on(col));
                ui.c.draw_text(&life, x_smart + ww, y0, f, on(ui.t.minor));
                let tip = ui.font(9.5, FW_NORMAL);
                let silent = !s.has_counts();
                let tip_text = crate::drivewin::status_tip(s);
                ui.tips.push(Tip { x: x_smart, y: y0, w: w_smart, h: lh, font: tip, text: tip_text });
                let mut sy = y0 + lh;
                if !silent {
                    ui.c.draw_text(&usage, x_smart, sy, fs, on(ui.t.minor));
                    sy += ls + ui.t.s(1.0);
                }
                let (dw, dh) = ui.c.measure_text(&details, fs);
                let hovered = ui.mouse.is_some_and(|(mx, my)| mx >= x_smart && mx < x_smart + dw && my >= sy && my < sy + dh);
                ui.c.draw_text(&details, x_smart, sy, fs, ui.t.accent);
                if hovered {
                    ui.c.fill_rect(x_smart, sy + dh - ui.t.s(1.0).max(1), dw, ui.t.s(1.0).max(1), ui.t.accent);
                }
                ui.hits.push(Hit { x: x_smart, y: sy, w: dw, h: dh, action: Action::OpenDrives(d.index) });
                bottom = bottom.max(sy + dh);
            }
            None if admin => {
                let note = t("smart.admin_short");
                ui.c.draw_text(&note, x_smart, y0, fs, ui.t.dim);
                let tip = ui.font(9.5, FW_NORMAL);
                ui.tips.push(Tip { x: x_smart, y: y0, w: w_smart, h: ls, font: tip, text: t("popup.needs_admin") });
            }
            None => {}
        }
        ui.hits.push(Hit { x: x_drive, y: y0, w: w_drive, h: bottom - y0, action: Action::ToggleDisk(d.key.clone()) });
        ui.y = bottom + ui.t.s(5.0);
        ui.finish(part);
    }
    if folded > 0 {
        // "▾ 2 more drives" / "▴ Show fewer"
        ui.c.fill_rect(ui.x0, ui.y, ui.w, 1, line_c);
        ui.y += ui.t.s(5.0);
        let text = if ui.disks_open {
            t("popup.fewer_disks")
        } else if folded == 1 {
            t("popup.more_disk_one")
        } else {
            tf("popup.more_disks", &[("n", &folded.to_string())])
        };
        let (tw, th) = ui.c.measure_text(&text, fs);
        let y = ui.y;
        let hovered = ui.mouse.is_some_and(|(mx, my)| mx >= ui.x0 && mx < ui.x0 + ui.w && my >= y && my < y + th);
        ui.c.draw_text(&text, ui.x0, y, fs, ui.t.accent);
        if hovered {
            ui.c.fill_rect(ui.x0, y + th - ui.t.s(1.0).max(1), tw, ui.t.s(1.0).max(1), ui.t.accent);
        }
        ui.hits.push(Hit { x: ui.x0, y, w: ui.w, h: th, action: Action::MoreDisks });
        ui.y += th + ui.t.s(3.0);
    }
}

pub(super) fn draw_battery(ui: &mut Ui, m: &MetricsData) {
    use crate::metrics::battery;
    let Some(b) = m.battery else {
        ui.title(&t("popup.battery"), &t("popup.no_battery"));
        return;
    };
    let tr = &m.battery_track;
    let packs = &m.battery_packs;
    let state = if b.charging {
        t("popup.charging")
    } else if b.on_ac {
        t("popup.plugged_in")
    } else {
        t("popup.discharging")
    };
    // model · chemistry, or the count when there are two
    let sub = match packs.as_slice() {
        [] => String::new(),
        [p] => [p.name.as_str(), p.chemistry.as_str()].iter().filter(|s| !s.is_empty()).cloned().collect::<Vec<_>>().join(" \u{00B7} "),
        more => tf("popup.batteries_n", &[("n", &more.len().to_string())]),
    };
    ui.title_r(&t("popup.battery"), &sub, &state);
    // like every other chart and level: the accent colour, warm and critical only when it runs low
    // as the taskbar widget: charging counts as plugged in
    let col = if b.charging || b.on_ac {
        ui.t.accent
    } else if b.level < 0.15 {
        CRIT
    } else if b.level < 0.3 {
        WARM
    } else {
        ui.t.accent
    };
    let hist: Vec<f32> = tr.history.iter().cloned().collect();
    if hist.len() > 1 {
        ui.chart(&hist, 52.0, col);
        ui.legend(&[(&t("popup.battery_history"), col)]);
    }
    let det = m.battery_detail.unwrap_or_default();
    let rate = tr.rate_mw.unwrap_or(det.rate_mw as f32);
    // the figure next to the level: until full, time left, or why nothing moves
    let full_mwh = if det.max_mwh > 0 { det.max_mwh } else { packs.iter().map(|p| p.full_mwh).sum() };
    let now = crate::util::local_minutes();
    // full on AC is full, even while the firmware still reports a trickle charge
    let side = if b.on_ac && b.level >= 0.995 {
        t("popup.charged_full")
    } else if b.charging || (b.on_ac && rate > 0.0) {
        battery::time_to_full(det.remaining_mwh, full_mwh, rate)
            .map(|s| tf("popup.full_in", &[("t", &format_duration(s)), ("clock", &crate::util::clock_text(now + (s + 30) / 60))]))
            .unwrap_or_default()
    } else if b.on_ac {
        t("popup.on_ac_idle")
    } else {
        battery::time_left(b.remaining_secs, det.remaining_mwh, rate)
            .map(|s| {
                // a clock time a day or more ahead would read as today
                if s >= 86_400 {
                    tf("popup.time_left_long", &[("t", &format_duration(s))])
                } else {
                    tf("popup.time_left", &[("t", &format_duration(s)), ("clock", &crate::util::clock_text(now + (s + 30) / 60))])
                }
            })
            .unwrap_or_default()
    };
    ui.group_begin();
    ui.level_row(&pct(b.level), col, &side, b.level);
    if b.on_ac && rate > 0.0 {
        ui.row_colored(&t("popup.charge_power"), &format!("+{}", watt_now(rate / 1000.0)), ui.t.minor);
    }
    if let Some(mv) = packs.iter().find_map(|p| p.voltage_mv) {
        ui.row_colored(&t("popup.voltage"), &format!("{} V", crate::util::format_decimal(mv as f64 / 1000.0, 2)), ui.t.minor);
    }
    ui.row(&t("popup.battery_saver"), &t(if b.saver { "popup.on" } else { "popup.off" }));
    if !b.on_ac {
        // discharge power: now, and since the start
        ui.group(&t("popup.consumption"));
        let dim = ui.t.stat;
        let now_w = (rate < 0.0).then(|| watt_now(-rate / 1000.0)).unwrap_or_else(|| "\u{2013}".into());
        let (a, lo, hi) = match tr.drain.mean() {
            Some(avg) => (watt(avg), watt(tr.drain.min), watt(tr.drain.max)),
            None => ("\u{2013}".into(), "\u{2013}".into(), "\u{2013}".into()),
        };
        let heads = [t("popup.col_now"), t("popup.col_avg"), t("popup.col_min"), t("popup.col_max")];
        // measured values white, average / min / max grey (as in every table)
        let now_c = ui.t.minor;
        ui.table(&heads, &[TableRow { label: t("popup.discharge"), label_color: None, cells: vec![(now_w, now_c, true), (a, dim, false), (lo, dim, false), (hi, dim, false)], part: None }]);
        ui.stats_since(m);
        if let Some(u) = tr.unplug {
            let (head, right) = if u.from_start { (t("popup.on_battery_since_start"), crate::util::start_text()) } else { (t("popup.since_unplug"), crate::util::stamp_text(u.stamp)) };
            ui.group_r(&head, "popup.since_unplug", &right, ui.t.dim);
            let secs = u.since.elapsed().as_secs().min(u32::MAX as u64) as u32;
            ui.row_colored(&t("popup.runtime"), &format_duration(secs), ui.t.minor);
            let used_pct = (u.level - b.level).max(0.0);
            // (0 left is a firmware's "unknown" for a moment: not all of it used)
            let used_mwh = u.mwh.filter(|_| det.remaining_mwh > 0).map(|w| w.saturating_sub(det.remaining_mwh)).filter(|w| *w > 0);
            let used = match used_mwh {
                Some(w) => format!("{} \u{00B7} {} Wh", pct(used_pct), crate::util::format_decimal(w as f64 / 1000.0, 1)),
                None => pct(used_pct),
            };
            ui.name_next("popup.used_energy");
            ui.row_colored(&t("popup.used_energy"), &used, ui.t.minor);
            // the average over this time on battery: energy used per hour, else the sampled power
            let avg_w = used_mwh.filter(|_| secs >= 120).map(|w| w as f32 / 1000.0 / (secs as f32 / 3600.0)).or(tr.drain.mean());
            if let Some(w) = avg_w {
                ui.row_colored(&t("popup.avg_drain"), &watt_now(w), ui.t.stat);
                if let Some(s) = battery::full_runtime(full_mwh, w) {
                    ui.row_colored(&t("popup.full_lasts"), &tf("popup.about", &[("t", &format_duration(s))]), ui.t.minor);
                }
            }
        }
    }
    if let Some(h) = battery::total_health(packs) {
        let g = battery::grade(h);
        let (gt, gc) = match g {
            0 => (t("popup.grade_good"), GREEN),
            1 => (t("popup.grade_fair"), WARM),
            _ => (t("popup.grade_weak"), CRIT),
        };
        ui.group_r(&t("popup.health_group"), "popup.health_group", &gt, gc);
        ui.name_next("popup.health");
        ui.bar_row(&t("popup.health"), h, &pct(h), gc);
        // the packs the health above counts (both figures known)
        let known = || packs.iter().filter(|p| p.designed_mwh > 0 && p.full_mwh > 0);
        let (designed, full): (u32, u32) = (known().map(|p| p.designed_mwh).sum(), known().map(|p| p.full_mwh).sum());
        let wh = |mwh: u32| format!("{} Wh", crate::util::format_decimal(mwh as f64 / 1000.0, 1));
        ui.row_colored(&t("popup.capacity_now"), &wh(full), ui.t.minor);
        ui.row(&t("popup.capacity_new"), &wh(designed));
        ui.row_colored(&t("popup.wear"), &pct(1.0 - h), ui.t.minor);
        if let Some(c) = packs.iter().filter_map(|p| p.cycles).max() {
            ui.row_colored(&t("popup.cycles"), &crate::util::format_int(c as u64), ui.t.minor);
        }
    } else if let Some(c) = packs.iter().filter_map(|p| p.cycles).max() {
        ui.group_k(&t("popup.health_group"), "popup.health_group");
        ui.row_colored(&t("popup.cycles"), &crate::util::format_int(c as u64), ui.t.minor);
    }
    for p in packs {
        let made = p.made.map(|(y, mo)| format!("{} {y}", crate::traffic::month_name(mo as u32, false)));
        if p.maker.is_empty() && made.is_none() && p.temp_c.is_none() {
            continue;
        }
        // two batteries: each under its own name
        let head = if packs.len() > 1 && !p.name.is_empty() { p.name.clone() } else { t("popup.battery") };
        ui.group(&head);
        if !p.maker.is_empty() {
            ui.row(&t("popup.manufacturer"), &p.maker);
        }
        if let Some(md) = made {
            ui.row(&t("popup.made"), &md);
        }
        if let Some(c) = p.temp_c {
            let tc = crate::widgets::battery_temp_color(c, ui.t.minor);
            ui.row_colored(&t("popup.temperature"), &format!("{c:.0} \u{00B0}C"), tc);
        }
    }
    ui.group_end();
}

/// Value text and the short figure in front of it ("Ø 49° · max. 74°", "13%", "71%") of one
/// row of the sensors panel; true when the tag is the average / maximum.
pub(super) fn sensor_texts(r: &crate::metrics::sensorview::Row, stats: &crate::metrics::sensorview::SensorStats) -> (String, Option<String>, bool) {
    use crate::metrics::sensorview::{Track, Value};
    // the short form of a tracked number: degrees without the unit letter, whole watts
    let short = |v: f32| match r.value {
        Value::Temp(_) => deg(v),
        Value::Power(_) => watt(v),
        Value::ClockGhz(_) => ghz_short(v),
        Value::ClockMhz(_) => mhz_short(v),
        Value::Voltage(_) => volt(v),
        _ => String::new(),
    };
    let (value, tag) = match &r.value {
        Value::Temp(v) => (deg_now(*v), None),
        Value::Power(v) => (watt_now(*v), None),
        Value::Voltage(v) => (volt(*v), None),
        Value::ClockGhz(v) => (ghz_short(*v), None),
        Value::ClockMhz(v) => (mhz_short(*v), None),
        Value::Vram { used_mb, total_mb } => {
            const MB: f64 = 1024.0 * 1024.0;
            let used = format_bytes((*used_mb as f64 * MB) as u64);
            let total = format_bytes((*total_mb as f64 * MB) as u64);
            (format!("{used} / {total}"), Some(pct((used_mb / total_mb).clamp(0.0, 1.0))))
        }
        Value::Fan { rpm, control } => (format!("{rpm:.0} RPM"), control.map(|c| format!("{c:.0}%"))),
        Value::Text(s) => (s.clone(), None),
    };
    if tag.is_some() {
        return (value, tag, false);
    }
    let tag = (|| {
        let s = stats.get(&r.key)?;
        match r.track {
            Track::AvgPeak => Some(format!("{} \u{00B7} {}", tf("popup.avg", &[("v", &short(s.avg()))]), tf("popup.peak", &[("v", &short(s.max))]))),
            Track::None | Track::Quiet => None,
        }
    })();
    let stats = tag.is_some();
    (value, tag, stats)
}

/// Key prefix of the main GPU's sensors (`sensorview::main_gpu`): the first card of its name,
/// a second one of the same model keeps its own ("gpu|<name> #2|"); None: the driver's readings.
pub(super) fn main_gpu_prefix(groups: &[crate::metrics::sensorview::Group], m: &MetricsData) -> String {
    // the card names of the keys ("gpu|<name>|…", "gpu|<name> #2|…" for a second of its name)
    let cards: Vec<&str> = groups
        .iter()
        .flat_map(|g| g.rows.iter())
        .filter_map(|r| r.key.strip_prefix("gpu|")?.split('|').next())
        .filter(|n| *n != "builtin")
        .map(|n| n.rsplit_once(" #").filter(|(_, d)| d.parse::<u32>().is_ok()).map_or(n, |(a, _)| a))
        .collect();
    match crate::metrics::sensorview::main_gpu(&cards, m) {
        Some(n) => format!("gpu|{n}|"),
        None => "gpu|builtin|".into(),
    }
}

pub(super) fn draw_sensors(ui: &mut Ui, m: &MetricsData) {
    use crate::metrics::sensorview::{Style, Value};
    let status = helper_status(m, m.helper_enabled);
    ui.title(&t("popup.sensors"), &status);
    // per hardware: translated rows with their average and peak since the start
    let groups = crate::metrics::sensorview::build(m);
    if groups.is_empty() {
        ui.row_lv(&t(if sensors_pending(m) { "popup.collecting" } else { "popup.not_available" }), "", ui.t.dim, ui.t.dim);
    }
    // own names for the CPU and the main GPU (the sensors the GPU window shows as its own)
    let main_gpu = main_gpu_prefix(&groups, m);
    for g in &groups {
        let key = g.rows.first().map(|r| r.key.as_str()).unwrap_or("");
        let title = if key.starts_with("cpu|") {
            ui.t.cpu_title(&g.title).to_string()
        } else if key.starts_with(&main_gpu) || key.starts_with("gpu|builtin|") {
            ui.t.gpu_title(&g.title).to_string()
        } else {
            g.title.clone()
        };
        ui.group_k(&title, &g.title);
        for (i, r) in g.rows.iter().enumerate() {
            ui.name_next(&r.key);
            match r.style {
                Style::Head => {
                    // a memory module: a little air above every one but the first
                    if i > 0 {
                        ui.space(6.0);
                    }
                    let value = match &r.value {
                        Value::Text(s) => s.clone(),
                        _ => String::new(),
                    };
                    ui.row_lv(&r.label, &value, ui.t.text, ui.t.text);
                }
                Style::Info => {
                    let dim = ui.t.dim;
                    ui.info_row(&[(r.label.clone(), None)], "", dim);
                }
                Style::Normal => {
                    let (value, tag, stats) = sensor_texts(r, &m.sensor_stats);
                    // "Timings (aktiv)\t1T": the part after the tab is the small tag
                    let (label, own_tag) = match r.label.split_once('\t') {
                        Some((l, tag)) => (l.to_string(), Some(tag.to_string())),
                        None => (r.label.clone(), None),
                    };
                    let col = match r.value {
                        Value::Temp(v) => sensor_temp_color(&r.key, v, ui.t.minor),
                        // module details (type, speed) are no measurement
                        Value::Text(_) if !(r.key.ends_with("|temp") || own_tag.is_some()) => ui.t.text,
                        _ => ui.t.minor,
                    };
                    let tc = if own_tag.is_some() {
                        ui.t.text
                    } else if stats {
                        ui.t.stat
                    } else {
                        ui.t.dim
                    };
                    let tag = own_tag.as_deref().or(tag.as_deref()).map(|s| (s, tc));
                    match r.value {
                        // video memory: used in the colour of received data, the total in that of sent
                        Value::Vram { .. } => match value.split_once(" / ") {
                            Some((used, total)) => ui.tag_row_parts(&label, tag, &[(used, ui.t.minor), (" / ", ui.t.dim), (total, ui.t.minor)]),
                            None => ui.tag_row(&label, tag, &value, col),
                        },
                        _ => ui.tag_row(&label, tag, &value, col),
                    }
                }
            }
        }
    }
    if m.helper_enabled && m.helper.running && !(m.helper.elevated && m.helper.pawnio) {
        ui.section(&t("popup.why_missing"));
        // one part, however many lines
        let m = ui.begin("note");
        let f = ui.font(11.0, FW_NORMAL);
        // a row keeps a little room on the right of its label
        let w = ui.w - ui.t.s(10.0);
        for line in ui.c.wrap(&t("popup.pawnio_note"), f, w) {
            ui.row_lv(&line, "", ui.t.dim, ui.t.dim);
        }
        ui.end(m);
    }
    ui.group_end();
    if !groups.is_empty() {
        // a part of its own, not one of the last block: hiding or moving that block leaves it be
        ui.close_block();
        ui.scope = key_part("popup.since_app_start");
        ui.stats_since(m);
        ui.button(&t("popup.open_temps"), Action::OpenTemps);
    }
}

/// The sensor helper is on but has sent nothing yet (starting, restarting, just woken up): its
/// values are on the way, not missing.
pub(crate) fn sensors_pending(m: &MetricsData) -> bool {
    m.helper_enabled && !helper_failing(m) && (m.helper_restarting || !m.helper.running || m.helper.waiting)
}

/// The helper keeps failing and is not running now (one that runs after all is waited for).
pub(crate) fn helper_failing(m: &MetricsData) -> bool {
    m.helper_failing && !m.helper.running
}

/// What the sensor helper is doing, for the sensors window and the settings; `on`: the option.
pub fn helper_status(m: &MetricsData, on: bool) -> String {
    if !on {
        t("popup.helper_off")
    } else if helper_failing(m) {
        t("popup.helper_failing")
    } else if m.helper_restarting {
        t("popup.helper_restarting")
    } else if !m.helper.running {
        t("popup.helper_starting")
    } else if m.helper.elevated && m.helper.pawnio {
        t("popup.helper_full")
    } else if m.helper.elevated {
        t("popup.helper_no_driver")
    } else {
        t("popup.helper_limited")
    }
}

/// Drives the disk window lists: not hidden in the settings nor (`row_hidden`) as a table row.
pub(super) fn disks_listed<'a>(m: &'a MetricsData, disks_hidden: &[String], row_hidden: impl Fn(&crate::metrics::disks::PhysicalDisk) -> bool) -> Vec<&'a crate::metrics::disks::PhysicalDisk> {
    let mut on: Vec<_> = m.disks.iter().filter(|d| !disks_hidden.contains(&d.key)).collect();
    // the only one there has no row but its card, with a check box of its own
    if on.len() > 1 {
        on.retain(|d| !row_hidden(d));
    }
    on
}

/// The key of a drive's row in the disk window's table (as `Ui::hides_in` builds it: the
/// heading's text stands for several keys, the section takes the one `key_part` finds).
pub(super) fn table_row_key(kind: &str, d: &crate::metrics::disks::PhysicalDisk) -> String {
    format!("{kind}/{}/{}", key_part(&t("smart.drives_heading")), key_part(&d.key))
}
