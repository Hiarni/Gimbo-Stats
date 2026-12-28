//! Settings > General: save the settings to a file, take one over, back to the factory settings.

use super::*;

/// Open or save dialog for a settings file (*.toml); the path picked.
pub(super) fn config_dialog(owner: HWND, save: bool) -> Option<std::path::PathBuf> {
    use windows::Win32::UI::Controls::Dialogs::{GetOpenFileNameW, GetSaveFileNameW, OFN_FILEMUSTEXIST, OFN_NOCHANGEDIR, OFN_OVERWRITEPROMPT, OFN_PATHMUSTEXIST, OPENFILENAMEW};
    let mut buf = [0u16; 1024];
    if save {
        let name: Vec<u16> = format!("{}.toml", t("settings.backup_name")).encode_utf16().collect();
        let n = name.len().min(1000);
        buf[..n].copy_from_slice(&name[..n]);
    }
    // restoring also offers the copies kept by a restore or reset (.bak) and of a change by hand
    // written over by the app (.bad)
    let filter = if save { format!("{} (*.toml)\0*.toml\0\0", t("settings.config_file")) } else { format!("{} (*.toml, *.bak, *.bad)\0*.toml;*.bak;config-*.bad\0\0", t("settings.config_file")) };
    let filter: Vec<u16> = filter.encode_utf16().collect();
    let ext = wide("toml");
    let mut ofn = OPENFILENAMEW {
        lStructSize: std::mem::size_of::<OPENFILENAMEW>() as u32,
        hwndOwner: owner,
        lpstrFilter: PCWSTR(filter.as_ptr()),
        lpstrFile: windows::core::PWSTR(buf.as_mut_ptr()),
        nMaxFile: buf.len() as u32,
        lpstrDefExt: pcwstr(&ext),
        Flags: OFN_NOCHANGEDIR | OFN_PATHMUSTEXIST | if save { OFN_OVERWRITEPROMPT } else { OFN_FILEMUSTEXIST },
        ..Default::default()
    };
    // the folder picked would stay in use: a USB stick could not be ejected (opening ignores
    // OFN_NOCHANGEDIR)
    let here = std::env::current_dir();
    let ok = unsafe { if save { GetSaveFileNameW(&mut ofn) } else { GetOpenFileNameW(&mut ofn) } };
    if let Ok(d) = here {
        let _ = std::env::set_current_dir(d);
    }
    if !ok.as_bool() {
        return None;
    }
    let len = buf.iter().position(|c| *c == 0).unwrap_or(buf.len());
    Some(std::path::PathBuf::from(String::from_utf16_lossy(&buf[..len])))
}

pub(super) fn settings_message(owner: HWND, text: &str, flags: MESSAGEBOX_STYLE) -> MESSAGEBOX_RESULT {
    let text = wide(text);
    let title = wide("Gimbo Stats");
    unsafe { MessageBoxW(owner, pcwstr(&text), pcwstr(&title), flags) }
}

/// Settings > General > Back up: the settings as they are into a file of the user's.
pub(super) fn config_export(owner: HWND) {
    let Some(path) = config_dialog(owner, true) else { return };
    let Some(doc) = with_app(|app| app.cfg.to_document().ok()).flatten() else { return };
    match std::fs::write(&path, doc) {
        Ok(()) => log!("config backed up to {}", path.display()),
        Err(e) => {
            log!("config backup failed: {e}");
            settings_message(owner, &i18n::tf("settings.backup_failed", &[("err", &e.to_string())]), MB_OK | MB_ICONWARNING);
        }
    }
}

/// Settings > General > Restore: a backup taken over (the old file kept as .bak). The
/// administrator option stays as it is: it belongs to the logon task, not to the file.
pub(super) fn config_import(owner: HWND) {
    let Some(path) = config_dialog(owner, false) else { return };
    let parsed = config::read_text(&path).map_err(|e| e.to_string()).and_then(|s| {
        if !Config::is_ours(&s) {
            return Err(t("settings.restore_not_ours"));
        }
        Config::parse(&s).map_err(|e| e.to_string())
    });
    match parsed {
        Ok(mut c) => {
            let done = with_app(|app| {
                // what belongs to this installation stays: the administrator option (the logon
                // task), the update bookkeeping (else an old backup shows "updated from" again)
                // and the window places of this screen
                let old = &app.cfg;
                c.run_as_admin = old.run_as_admin;
                c.update_last_check = old.update_last_check;
                c.update_told = old.update_told.clone();
                c.seen_version = old.seen_version.clone();
                c.traffic_window = old.traffic_window.clone();
                c.settings_window = old.settings_window.clone();
                c.drives_window = old.drives_window.clone();
                c.temps_window = old.temps_window.clone();
                c.alerts_paused_until = old.alerts_paused_until;
                app.replace_config(c, &format!("restored from {}", path.display()))
            });
            told_when_locked(owner, done);
        }
        Err(e) => {
            log!("config restore refused: {e}");
            settings_message(owner, &i18n::tf("settings.restore_failed", &[("err", &e)]), MB_OK | MB_ICONWARNING);
        }
    }
}

/// Leaves out the widgets this machine cannot feed (no GPU counter, no battery): at the first
/// start and after a reset to the factory settings.
pub(super) fn drop_unfed(list: &mut Vec<String>, m: &MetricsData) {
    if !m.gpu_available {
        list.retain(|w| widgets::CATALOG.iter().all(|(k, n, _)| *k != Kind::Gpu || *n != w));
    }
    if !m.battery_available {
        list.retain(|w| widgets::CATALOG.iter().all(|(k, n, _)| *k != Kind::Battery || *n != w));
    }
}

/// `replace_config` changed nothing: say so.
pub(super) fn told_when_locked(owner: HWND, done: Option<bool>) {
    if done == Some(false) {
        settings_message(owner, &t("settings.config_locked"), MB_OK | MB_ICONWARNING);
    }
}

/// Settings > General > Factory settings, after asking. Language, the administrator
/// option, window sizes and the update bookkeeping stay.
pub(super) fn config_reset(owner: HWND) {
    if settings_message(owner, &t("settings.reset_confirm"), MB_YESNO | MB_ICONQUESTION | MB_DEFBUTTON2) != IDYES {
        return;
    }
    let done = with_app(|app| {
        let old = &app.cfg;
        let mut c = Config {
            language: old.language.clone(),
            run_as_admin: old.run_as_admin,
            traffic_window: old.traffic_window.clone(),
            settings_window: old.settings_window.clone(),
            drives_window: old.drives_window.clone(),
            temps_window: old.temps_window.clone(),
            update_last_check: old.update_last_check,
            update_told: old.update_told.clone(),
            seen_version: old.seen_version.clone(),
            ..Config::default()
        };
        drop_unfed(&mut c.widgets, &app.metrics);
        app.replace_config(c, "reset to the factory settings")
    });
    told_when_locked(owner, done);
}
