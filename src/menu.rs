//! The menu of the strip (right click).

use super::*;

const MENU_EXIT: usize = 1;
/// open the traffic statistics window
const MENU_TRAFFIC: usize = 4;
/// open the settings at the widget list
const MENU_WIDGETS: usize = 5;
/// open the drives window
const MENU_DRIVES: usize = 6;
/// install the version the update check found
const MENU_UPDATE: usize = 7;
const MENU_SETTINGS: usize = 8;
/// open the temperature history
const MENU_TEMPS: usize = 9;
/// no alerts for an hour, four hours, until early morning; and the way back
const MENU_PAUSE: [usize; 3] = [10, 11, 12];
const MENU_RESUME: usize = 13;

pub unsafe fn menu_item(menu: HMENU, id: usize, text: &str, checked: bool) {
    let t = wide(text);
    let flags = if checked { MF_STRING | MF_CHECKED } else { MF_STRING };
    let _ = unsafe { AppendMenuW(menu, flags, id, pcwstr(&t)) };
}

/// The taskbar menu: actions only, every setting lives in the settings window.
unsafe fn build_menu(st: &MenuState) -> Option<HMENU> {
    unsafe {
        let menu = CreatePopupMenu().ok()?;
        menu_item(menu, MENU_SETTINGS, &t("menu.settings"), false);
        menu_item(menu, MENU_WIDGETS, &t("menu.widgets"), false);
        let _ = AppendMenuW(menu, MF_SEPARATOR, 0, PCWSTR::null());
        menu_item(menu, MENU_TRAFFIC, &t("menu.traffic_stats"), false);
        menu_item(menu, MENU_TEMPS, &t("menu.temps"), false);
        menu_item(menu, MENU_DRIVES, &t("menu.drives"), false);
        let _ = AppendMenuW(menu, MF_SEPARATOR, 0, PCWSTR::null());
        if let Some(until) = &st.paused {
            menu_item(menu, MENU_RESUME, &i18n::tf("menu.resume_alerts", &[("time", until)]), false);
        } else if st.alerts {
            // (destroyed with the menu it hangs in)
            if let Ok(sub) = CreatePopupMenu() {
                for (id, pause) in MENU_PAUSE.into_iter().zip(alerts::PAUSES) {
                    menu_item(sub, id, &pause.label(), false);
                }
                let label = wide(&t("menu.pause_alerts"));
                let _ = AppendMenuW(menu, MF_POPUP, sub.0 as usize, pcwstr(&label));
            }
        }
        // a version found by the daily check (or by hand) waits for a click
        if let Some(v) = &st.update {
            menu_item(menu, MENU_UPDATE, &i18n::tf("menu.update_install", &[("v", v)]), false);
        }
        menu_item(menu, MENU_EXIT, &t("menu.exit"), false);
        Some(menu)
    }
}

/// Everything the menu builder needs, snapshotted from the app so no borrow is held while
/// the menu runs its modal loop.
struct MenuState {
    hidden: HWND,
    /// where the menu opens and which corner of it sits there (see `App::menu_anchor`)
    anchor: POINT,
    align: TRACK_POPUP_MENU_FLAGS,
    /// a newer version is ready to install
    update: Option<String>,
    /// an alert is switched on
    alerts: bool,
    /// the alerts are paused until this time
    paused: Option<String>,
}

fn menu_state() -> Option<MenuState> {
    with_app(|app| match app.menu_strip {
        // opened on another display's taskbar: anchored there
        Some(i) => app.with_strip(i, menu_state_of),
        None => Some(menu_state_of(app)),
    })
    .flatten()
}

fn menu_state_of(app: &mut App) -> MenuState {
    let (anchor, align) = app.menu_anchor();
    let update = match update::state() {
        update::State::Available(r) => Some(r.version.clone()),
        _ => None,
    };
    let alerts = app.cfg.traffic_cap_gb > 0 || app.cfg.alerts.iter().any(|r| r.enabled);
    MenuState { hidden: app.hidden, anchor, align, update, alerts, paused: app.cfg.alerts_paused() }
}

fn menu_command(cmd: u32) {
    match cmd as usize {
        0 => {}
        MENU_EXIT => unsafe { PostQuitMessage(0) },
        MENU_TRAFFIC => {
            with_app(|app| app.open_traffic());
        }
        MENU_WIDGETS => {
            with_app(|app| {
                app.settings.open_page(settings::PAGE_WIDGETS);
                app.open_settings();
            });
        }
        MENU_DRIVES => {
            with_app(|app| app.open_drives(None));
        }
        MENU_TEMPS => {
            with_app(|app| app.open_temps());
        }
        id if id == MENU_RESUME || MENU_PAUSE.contains(&id) => {
            let pause = MENU_PAUSE.iter().position(|p| *p == id).map(|i| alerts::PAUSES[i]);
            with_app(|app| {
                app.cfg.alerts_paused_until = pause.map_or(0, |p| p.until());
                app.cfg.save();
                app.settings.invalidate();
            });
        }
        MENU_UPDATE => {
            // the page shows the progress, and why it fails
            with_app(|app| {
                app.settings.open_page(settings::PAGE_UPDATES);
                app.open_settings();
            });
            update::install();
        }
        MENU_SETTINGS => {
            with_app(|app| app.open_settings());
        }
        _ => {}
    }
}

pub fn show_menu() {
    let Some(st) = menu_state() else { return };
    let cmd = unsafe {
        let Some(menu) = build_menu(&st) else { return };
        let _ = SetForegroundWindow(st.hidden);
        let r = TrackPopupMenu(menu, TPM_RETURNCMD | TPM_RIGHTBUTTON | st.align, st.anchor.x, st.anchor.y, 0, st.hidden, None);
        let _ = PostMessageW(st.hidden, WM_NULL, WPARAM(0), LPARAM(0));
        let _ = DestroyMenu(menu);
        r.0 as u32
    };
    menu_command(cmd);
}
