//! Settings > Notifications: the rules, pausing them and the list of the last alerts.

use super::{cfg_fx, step_down, step_up, Effect, Ui};
use crate::alerts::{Metric, Rule, PAUSES};
use crate::canvas::FW_NORMAL;
use crate::config::Config;
use crate::i18n::{t, tf};
use crate::metrics::MetricsData;

/// Group and place of a rule on the page of the notifications.
fn alert_place(metric: Metric) -> (&'static str, u8) {
    const LOAD: &str = "settings.alerts_load";
    const STORAGE: &str = "settings.alerts_storage";
    const BATTERY: &str = "settings.alerts_battery";
    const CAPTURE: &str = "settings.alerts_capture";
    const FANS: &str = "settings.alerts_fans";
    match metric {
        Metric::CpuLoad => (LOAD, 0),
        Metric::CpuTemp => (LOAD, 1),
        Metric::GpuLoad => (LOAD, 2),
        Metric::GpuTemp => (LOAD, 3),
        Metric::MemUsage => (STORAGE, 4),
        Metric::MemGrowth => (STORAGE, 5),
        Metric::DiskTemp => (STORAGE, 6),
        Metric::DriveHealth => (STORAGE, 7),
        Metric::DiskFree => (STORAGE, 8),
        Metric::FanStopped => (FANS, 9),
        Metric::BatteryLevel => (BATTERY, 10),
        Metric::BatteryCharged => (BATTERY, 11),
        Metric::MicInUse => (CAPTURE, 12),
        Metric::CameraInUse => (CAPTURE, 13),
    }
}

pub fn page_alerts(ui: &mut Ui, cfg: &Config, m: &MetricsData) {
    ui.heading(&t("settings.page_alerts"));
    ui.note(&t("settings.alerts_desc"));
    ui.group(&t("settings.delivery"));
    let desc = if crate::install::has_shortcut() { t("settings.windows_notifications_desc") } else { format!("{} {}", t("settings.windows_notifications_desc"), t("settings.windows_notifications_portable")) };
    let r = ui.row(&t("settings.windows_notifications"), &desc);
    let on = cfg.windows_notifications;
    ui.toggle(r, on, cfg_fx(move |c| c.windows_notifications = !on));
    pause_row(ui, cfg);
    // by subject, whatever the order in the file; `i` stays the index there
    let mut rules: Vec<_> = cfg.alerts.iter().enumerate().collect();
    rules.sort_by_key(|(_, rule)| alert_place(rule.metric).1);
    let mut shown = "";
    for (i, rule) in rules {
        let group = alert_place(rule.metric).0;
        if group != shown {
            ui.group(&t(group));
            shown = group;
        }
        if rule.metric == Metric::FanStopped {
            fan_rows(ui, i, rule, m);
            continue;
        }
        // "not measured" only where the machine cannot give the value: drive temperatures are
        // read only while the rule is on, and "charged" counts only while plugged in
        let health = if rule.metric == Metric::DriveHealth { no_health(m, crate::admin::is_elevated()) } else { None };
        let measured = match rule.metric {
            Metric::DiskTemp if !rule.enabled => !m.disks.is_empty(),
            Metric::BatteryCharged => m.battery.is_some(),
            // read every few hours, and only while the rule is on
            Metric::DriveHealth => health.is_none(),
            // no value while nothing grows: always measurable
            Metric::MemGrowth => true,
            _ => rule.metric.value(m).is_some(),
        };
        let cond = if rule.metric == Metric::DriveHealth {
            tf("settings.alert_drive", &[("limit", &rule.metric.format(rule.threshold))])
        } else if rule.metric.is_capture() {
            tf("settings.alert_capture", &[("limit", &rule.metric.format(rule.threshold))])
        } else if rule.metric == Metric::MemGrowth {
            tf("settings.alert_growth", &[("limit", &rule.metric.format(rule.threshold))])
        } else if rule.metric == Metric::BatteryCharged {
            tf("settings.alert_charged", &[("limit", &rule.metric.format(rule.threshold))])
        } else if rule.above { tf("settings.alert_above", &[("limit", &rule.metric.format(rule.threshold)), ("seconds", &rule.seconds.to_string())]) } else { tf("settings.alert_below", &[("limit", &rule.metric.format(rule.threshold))]) };
        let desc = if measured { cond } else { format!("{cond} \u{00B7} {}", t(health.unwrap_or("settings.not_measured"))) };
        let second = ui.t.s(46.0);
        let full = ui.row_ex(&t(rule.metric.key()), &desc, ui.t.s(150.0), second);
        // first line: the switch; second line: limit and duration
        let top = (full.0, full.1 - second);
        let r = (full.0 + full.1 - second - ui.t.s(8.0), second);
        let on = rule.enabled;
        ui.toggle(top, on, cfg_fx(move |c| if let Some(x) = c.alerts.get_mut(i) { x.enabled = !on }));
        let lf = ui.f(12.0, FW_NORMAL);
        let lw = ui.c.measure_text(&t("settings.limit"), lf);
        let lx = ui.x + ui.w - ui.t.s(16.0) - ui.t.s(136.0) - ui.t.s(10.0) - lw.0;
        ui.c.draw_text(&t("settings.limit"), lx, r.0 + (r.1 - lw.1) / 2, lf, ui.t.dim);
        let step = if rule.metric == Metric::MemGrowth { 0.5 } else { 5.0 };
        // disk space: 1 GB steps up to 10 GB, 5 GB above
        let disk = rule.metric == Metric::DiskFree;
        let (lo, hi) = if rule.metric == Metric::MemGrowth {
            (0.5, 8.0)
        } else if disk {
            (1.0, 200.0)
        } else if rule.metric.is_capture() {
            (5.0, 240.0)
        } else if rule.metric.is_temperature() {
            (30.0, 110.0)
        } else if rule.metric == Metric::BatteryCharged {
            (50.0, 100.0)
        } else if rule.metric == Metric::DriveHealth {
            (5.0, 50.0)
        } else {
            (5.0, 100.0)
        };
        ui.stepper(
            r,
            0,
            &rule.metric.format(rule.threshold),
            cfg_fx(move |c| if let Some(x) = c.alerts.get_mut(i) { x.threshold = step_down(x.threshold, if disk && x.threshold <= 10.0 { 1.0 } else { step }, lo) }),
            cfg_fx(move |c| if let Some(x) = c.alerts.get_mut(i) { x.threshold = step_up(x.threshold, if disk && x.threshold < 10.0 { 1.0 } else { step }, hi) }),
        );
        if rule.above && !rule.metric.own_duration() {
            // the duration block sits left of the limit label, however long it is in this
            // language ("Limit", "Grenzwert"); 190 px for a short one
            let off2 = ui.t.s(162.0) + lw.0.max(ui.t.s(28.0));
            let dw = ui.c.measure_text(&t("settings.duration"), lf);
            let dx = ui.x + ui.w - ui.t.s(16.0) - off2 - ui.t.s(136.0) - ui.t.s(10.0) - dw.0;
            ui.c.draw_text(&t("settings.duration"), dx, r.0 + (r.1 - dw.1) / 2, lf, ui.t.dim);
            ui.stepper(
                r,
                off2,
                &format!("{} {}", rule.seconds, t("settings.seconds_short")),
                cfg_fx(move |c| if let Some(x) = c.alerts.get_mut(i) { x.seconds = step_down(x.seconds as f32, 10.0, 10.0) as u32 }),
                cfg_fx(move |c| if let Some(x) = c.alerts.get_mut(i) { x.seconds = step_up(x.seconds as f32, 10.0, 600.0) as u32 }),
            );
        }
    }
    last_alerts(ui);
}

/// "Pause the alerts": for how long, or until when they are paused and the way back.
fn pause_row(ui: &mut Ui, cfg: &Config) {
    if let Some(until) = cfg.alerts_paused() {
        let r = ui.row(&t("menu.pause_alerts"), &tf("settings.paused_until", &[("time", &until)]));
        ui.button(Some(r), &t("settings.resume_alerts"), cfg_fx(|c| c.alerts_paused_until = 0));
        return;
    }
    let r = ui.row_ex(&t("menu.pause_alerts"), &t("settings.pause_desc"), ui.t.s(300.0), 0);
    ui.segmented(r, &PAUSES.map(|p| p.label()), None, PAUSES.iter().map(|p| {
        let p = *p;
        cfg_fx(move |c| c.alerts_paused_until = p.until())
    }).collect());
}

/// The sensor helper is there to read (only it has the drives' SMART values and the board's fans).
fn helper_on(m: &MetricsData) -> bool {
    m.helper_enabled && !crate::popup::helper_failing(m)
}

/// Why the condition of the drives cannot be watched; None: it is.
fn no_health(m: &MetricsData, elevated: bool) -> Option<&'static str> {
    if !elevated {
        Some("settings.needs_admin")
    } else if !helper_on(m) {
        Some("settings.needs_helper")
    } else if m.disks.is_empty() {
        Some("settings.not_measured")
    } else {
        None
    }
}

/// The switch of the fan alert and, while it is on, one for every fan reported: many stop on
/// purpose while the PC idles, so each is chosen by hand.
fn fan_rows(ui: &mut Ui, i: usize, rule: &Rule, m: &MetricsData) {
    let r = ui.row(&t(rule.metric.key()), &tf("settings.alert_fan", &[("seconds", &rule.seconds.to_string())]));
    let on = rule.enabled;
    ui.toggle(r, on, cfg_fx(move |c| if let Some(x) = c.alerts.get_mut(i) { x.enabled = !on }));
    if !on {
        return;
    }
    ui.sub = true;
    let fans = m.fans();
    if fans.is_empty() {
        // the board is read every few seconds; without administrator rights not at all
        ui.row(&t("settings.no_fans"), &t(if !crate::admin::is_elevated() { "settings.no_fans_admin" } else if helper_on(m) { "settings.no_fans_yet" } else { "settings.no_fans_helper" }));
    }
    for f in fans {
        let r = ui.row(&f.label, &format!("{:.0} RPM", f.rpm));
        let on = f.chosen(&rule.fans);
        ui.toggle(r, on, cfg_fx(move |c| if let Some(x) = c.alerts.get_mut(i) {
            x.fans.retain(|k| !f.is(k));
            if !on {
                x.fans.push(f.key.clone());
            }
        }));
    }
}

/// The last alerts, newest first.
fn last_alerts(ui: &mut Ui) {
    const SHOWN: usize = 10;
    let list = crate::alertlog::list();
    ui.group(&t("settings.last_alerts"));
    if list.is_empty() {
        ui.row(&t("settings.no_alerts"), &t("settings.no_alerts_desc"));
        return;
    }
    let today = crate::util::now_stamp().0;
    for e in list.iter().take(SHOWN) {
        let mut desc = format!("{} \u{00B7} {}", e.when(today), e.metric.format(e.value));
        if !e.who.is_empty() {
            desc = format!("{desc} \u{00B7} {}", e.who);
        }
        ui.row_ex(&e.title(), &desc, ui.t.s(16.0), 0);
    }
    let r = ui.row(&t("settings.clear_alerts"), &tf("settings.clear_alerts_desc", &[("n", &list.len().to_string())]));
    ui.button(Some(r), &t("settings.clear_button"), Effect::ClearAlerts);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_drive_alert_says_what_it_lacks() {
        let m = |on: bool, failing: bool, drives: usize| MetricsData {
            helper_enabled: on,
            helper_failing: failing,
            disks: (0..drives).map(|_| Default::default()).collect(),
            ..Default::default()
        };
        assert_eq!(no_health(&m(true, false, 1), false), Some("settings.needs_admin"));
        assert_eq!(no_health(&m(false, false, 1), true), Some("settings.needs_helper"));
        assert_eq!(no_health(&m(true, true, 1), true), Some("settings.needs_helper"));
        assert_eq!(no_health(&m(true, false, 0), true), Some("settings.not_measured"));
        assert_eq!(no_health(&m(true, false, 1), true), None);
    }
}
