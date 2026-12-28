//! Notifications: which alert or data-volume card comes, its text, and what a click on it opens.

use super::*;

/// What a click on a notification does.
#[derive(Clone, Copy)]
pub(super) enum ClickAction {
    None,
    /// the detail panel of this widget
    Panel(Kind),
    /// Settings > Updates
    Updates,
    /// the drives window
    Drives,
    /// a Windows settings page
    Uri(&'static str),
}

impl App {
    /// A click on a notification (card or Windows): opens the panel or the updates page; a
    /// Windows settings page is returned and opened by the caller, outside the app borrow.
    pub(super) fn run_click(&mut self, action: ClickAction) -> Option<&'static str> {
        match action {
            ClickAction::Panel(kind) => self.open_panel(kind),
            ClickAction::Updates => {
                self.settings.open_page(settings::PAGE_UPDATES);
                self.open_settings();
            }
            ClickAction::Drives => self.open_drives(None),
            ClickAction::Uri(uri) => return Some(uri),
            ClickAction::None => {}
        }
        None
    }

    /// A notification has to wait: for a full-screen app, and for the own card also for Do not
    /// disturb (Windows files its own ones silently then).
    pub(super) fn notes_held(&self) -> bool {
        let by_windows = self.cfg.windows_notifications && !WINDOWS_REFUSES.load(std::sync::atomic::Ordering::Relaxed) && install::has_shortcut();
        // (a video left running while the user works on another monitor holds nothing back)
        (self.fullscreen_hidden && self.fullscreen_front) || if by_windows { full_screen_app() } else { notifications_quiet() }
    }

    /// Shows a notification: by Windows when Settings > Notifications says so (and Windows
    /// accepts it), otherwise as the own card; `click` is what a click on it does.
    pub(super) fn notify(&mut self, title: &str, body: &str, click: ClickAction) {
        // only the installed copy: without its Start menu shortcut Windows shows no banner
        if self.cfg.windows_notifications && install::has_shortcut() {
            self.notify_seq += 1;
            let id = self.notify_seq;
            if let Some(n) = winnotify::show(self.hidden, id, title, body) {
                self.notified.push((id, click, n));
                // older ones are long gone from the notification centre
                if self.notified.len() > 20 {
                    self.notified.remove(0);
                }
                return;
            }
        }
        let theme = self.toast_theme();
        let light = self.is_light();
        self.toast_click = click;
        self.toast.show(&theme, light, title, body);
    }

    /// The theme of notifications: the whole card grows with their text size.
    pub(super) fn toast_theme(&self) -> Theme {
        let mut theme = self.theme();
        theme.scale *= self.cfg.toast_font_scale;
        theme
    }

    /// The data volume: one card at 80 % and one at 100 % of the limit per billing period.
    pub(super) fn check_traffic_cap(&mut self) {
        if self.cfg.traffic_cap_gb == 0 || self.cfg.alerts_paused().is_some() {
            return;
        }
        let today = traffic::now_local().0;
        let ((start, used, level), warned) = traffic::with(|st| (st.cap_use(today, self.cfg.traffic_cap_gb, self.cfg.traffic_cap_day), st.warned));
        let mut done = if warned.0 == start { warned.1 } else { 0 };
        if level < done {
            // the cap was raised (or the count reset): crossing the new marks warns again
            traffic::with(|st| st.warned = (start, level));
            traffic::changed();
            done = level;
        }
        if level == 0 || level <= done {
            return;
        }
        // once per period: during a game, a presentation or Focus the card waits until it can
        // be seen instead of being counted as given
        // (nor over a card still shown: the own card shows one message, a new one replaces it)
        if self.toast.visible || self.notes_held() {
            return;
        }
        traffic::with(|st| st.warned = (start, level));
        traffic::changed();
        let body = i18n::tf(
            if level >= 100 { "traffic.cap_reached" } else { "traffic.cap_80" },
            &[("used", &traffic::cap_gb_text(used)), ("cap", &self.cfg.traffic_cap_gb.to_string()), ("date", &traffic::date_text(start))],
        );
        log!("traffic: {}", body.replace('\n', " "));
        self.notify(&t("traffic.cap_title_toast"), &body, ClickAction::Panel(Kind::Net));
    }

    /// Advance the threshold rules by one sample; a rule that fires shows the card.
    pub(super) fn check_alerts(&mut self) {
        // the time since the last sample, not the interval: a snapshot published in between
        // (popup opened, settings changed, network changed) must not count as a whole one
        let now = std::time::Instant::now();
        let most = (self.cfg.update_ms.max(250) as f32 * 2.0) / 1000.0;
        let dt = now.duration_since(self.alerts_at).as_secs_f32().min(most);
        self.alerts_at = now;
        // the card waits during a full-screen game or presentation (a topmost window may cost the
        // game its fast presentation path) and while a card is shown (it would be replaced)
        // and while the user paused the alerts: what still holds then comes afterwards
        let quiet = self.toast.visible || (self.cfg.alerts.iter().any(|r| r.enabled) && (self.cfg.alerts_paused().is_some() || self.notes_held()));
        let fired = self.alerts.evaluate(&self.cfg.alerts, &self.metrics, dt, quiet);
        // one rule fires per sample (the others follow with the next ones): every card is seen
        let stamp = util::now_stamp();
        if let Some(f) = fired.first().filter(|f| !alertlog::told_lately(f, stamp.0)) {
            let (body, click) = self.alert_card(f);
            log!("alert: {}", body.replace('\n', " "));
            self.notify(&t("alerts.title"), &body, click);
            let who = f.who.clone().or_else(|| alerts::culprit(f.rule.metric, &self.metrics).map(|c| c.0));
            alertlog::add(alertlog::Entry::new(f, who.unwrap_or_default(), stamp));
            self.settings.invalidate();
        }
        // sample the process lists only while a CPU / GPU / memory rule is counting towards firing
        // (paused: only in the last minute, no card comes before)
        let want = self.cfg.pause_left().is_none_or(|s| s <= 60) && self.alerts.wants_processes(&self.cfg.alerts);
        if want != self.watching_processes {
            self.watching_processes = want;
            self.send(Cmd::WatchProcesses(want));
        }
    }

    /// The text of an alert's card and what a click on it opens.
    pub(super) fn alert_card(&self, f: &alerts::Fired) -> (String, ClickAction) {
        let metric = t(f.rule.metric.key());
        let (mut value, limit) = (f.rule.metric.format(f.value), f.rule.metric.format(f.rule.threshold));
        // "over 85 °C (now 85 °C)": one decimal, rounded away from the limit, shows it is past it
        // (not the battery's whole percent, which fires at the limit itself)
        let tied = value == limit && f.rule.metric != alerts::Metric::BatteryCharged;
        if tied {
            let unit = limit.trim_start_matches(|c: char| c.is_ascii_digit() || c == ',' || c == '.');
            let v = f.value as f64 * 10.0;
            let v = if f.rule.above { v.ceil() } else { v.floor() } / 10.0;
            value = format!("{}{unit}", crate::util::format_decimal(v, 1));
        }
        // "45 s", "12 Min.": how long it really held, not the rule's minimum
        let held = f.held.max(f.rule.seconds as f32).round() as u32;
        let time = if held < 120 { format!("{held} s") } else { crate::util::format_duration(held) };
        let key = if f.rule.above { "alerts.fired_above" } else { "alerts.fired_below" };
        let mut body = i18n::tf(key, &[("metric", &metric), ("limit", &limit), ("value", &value), ("time", &time)]);
        let mut click = f.rule.metric.settings_uri().map_or(ClickAction::None, ClickAction::Uri);
        if f.rule.metric.is_capture() {
            // "The microphone has been in use for 34 min" / "In use by: Zoom"
            // (the program past the limit first; the others only when it is the longest)
            let all = alerts::culprit(f.rule.metric, &self.metrics).map(|c| c.0).unwrap_or_default();
            let names = f.who.clone().filter(|w| !all.starts_with(w.as_str())).unwrap_or(all);
            body = i18n::tf("alerts.fired_capture", &[("metric", &metric), ("minutes", &format!("{:.0}", f.value))]);
            if !names.is_empty() {
                body.push('\n');
                body.push_str(&i18n::tf("alerts.used_by", &[("name", &names)]));
            }
            body.push('\n');
            body.push_str(&t("alerts.click_privacy"));
        } else if f.rule.metric == alerts::Metric::DiskFree {
            // "Only 4.2 GB free left on C: (limit 10 GB)"
            if let Some(drive) = &f.who {
                // ("10,0 GB" left of a 10 GB limit reads as no alert: then the limit's rounding)
                let free = if tied { value.clone() } else { util::format_bytes((f.value as f64 * (1u64 << 30) as f64) as u64) };
                body = i18n::tf("alerts.fired_disk", &[("drive", drive), ("free", &free), ("limit", &limit)]);
            }
            body.push('\n');
            body.push_str(&t("alerts.click_storage"));
        } else if f.rule.metric == alerts::Metric::BatteryCharged {
            // "The battery is charged to 80 % … unplug now"
            body = i18n::tf("alerts.fired_charged", &[("value", &value), ("limit", &limit)]);
            // the battery details only open from its widget
            if self.on_strip(Kind::Battery) {
                body.push('\n');
                body.push_str(&t("alerts.click_battery"));
                click = ClickAction::Panel(Kind::Battery);
            }
        } else if f.rule.metric == alerts::Metric::MemGrowth {
            // "chrome.exe keeps growing in memory: up 1.2 GB in 2 h, now 3.4 GB"
            if let Some(g) = self.metrics.mem_growth.iter().find(|g| f.who.as_ref() == Some(&g.name)) {
                let hours = g.secs as f64 / 3600.0;
                let hours = if hours < 10.0 { util::format_decimal(hours, 1) } else { format!("{hours:.0}") };
                body = i18n::tf(
                    "alerts.fired_growth",
                    &[("name", &g.name), ("grown", &util::format_bytes(g.grown)), ("hours", &hours), ("now", &util::format_bytes(g.now))],
                );
            }
            body.push('\n');
            body.push_str(&t("alerts.click_details"));
            click = ClickAction::Panel(Kind::Mem);
        } else if f.rule.metric == alerts::Metric::DriveHealth {
            // "Samsung SSD 860 reports a bad state. Back up your data now."
            let key = if f.value <= alerts::BAD {
                "alerts.fired_drive_bad"
            } else if f.value < 0.0 {
                "alerts.fired_drive_caution"
            } else {
                "alerts.fired_drive_life"
            };
            body = i18n::tf(key, &[("name", f.who.as_deref().unwrap_or_default()), ("value", &value), ("limit", &limit)]);
            body.push('\n');
            body.push_str(&t("alerts.click_drives"));
            click = ClickAction::Drives;
        } else if f.rule.metric == alerts::Metric::FanStopped {
            body = i18n::tf("alerts.fired_fan", &[("name", f.who.as_deref().unwrap_or_default()), ("time", &time)]);
            // the sensors only open from their widget
            if self.on_strip(Kind::Sensors) {
                body.push('\n');
                body.push_str(&t("alerts.click_sensors"));
                click = ClickAction::Panel(Kind::Sensors);
            }
        } else if f.rule.metric == alerts::Metric::DiskTemp {
            if let Some(drive) = &f.who {
                body.push('\n');
                body.push_str(drive);
            }
        } else if f.rule.metric.names_culprit() {
            if let Some((name, amount)) = alerts::culprit(f.rule.metric, &self.metrics) {
                body.push('\n');
                body.push_str(&i18n::tf("alerts.culprit", &[("name", &name), ("value", &amount)]));
            }
            body.push('\n');
            body.push_str(&t("alerts.click_details"));
            click = ClickAction::Panel(match f.rule.metric {
                alerts::Metric::CpuLoad => Kind::Cpu,
                alerts::Metric::GpuLoad => Kind::Gpu,
                _ => Kind::Mem,
            });
        }
        (body, click)
    }
}
