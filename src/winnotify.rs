//! Notifications through Windows (same texts as `toast.rs`), so they stay in the notification
//! centre and follow its rules. An unpackaged app needs the app id `Hiarni.GimboStats` registered
//! under `HKCU\Software\Classes\AppUserModelId` and carried by the Start menu shortcut
//! (`install.rs`); without the shortcut Windows shows no banner, so a copy that is not installed
//! keeps the own card. A click posts the notification's launch-argument id to the hidden window.

use windows::core::{IInspectable, Interface, HSTRING};
use windows::Data::Xml::Dom::XmlDocument;
use windows::Foundation::TypedEventHandler;
use windows::UI::Notifications::{NotificationSetting, ToastActivatedEventArgs, ToastNotification, ToastNotificationManager};
use windows::Win32::Foundation::{HWND, LPARAM, WPARAM};
use windows::Win32::UI::WindowsAndMessaging::{PostMessageW, WM_APP};

pub const AUMID: &str = "Hiarni.GimboStats";
const AUMID_KEY: &str = r"Software\Classes\AppUserModelId\Hiarni.GimboStats";
/// posted to the hidden window when a notification was clicked; wparam is its id
pub const WM_APP_NOTIFY_CLICK: u32 = WM_APP + 10;

/// Icon file written into the settings folder; raise the number with every new icon
/// (docs/icon.png) and add the old name below.
const NOTIFY_ICON: &str = "notify-icon-v3.png";
const OLD_NOTIFY_ICONS: &[&str] = &["notify-icon.png", "notify-icon-v2.png"];

/// Registers the app id (display name and icon); cheap, done before every notification so a
/// moved settings folder or a renamed app heals itself.
fn register() {
    let dir = crate::util::config_dir();
    let icon = dir.join(NOTIFY_ICON);
    let user = crate::homedir::as_user();
    if let Err(e) = write_whole(&icon, include_bytes!("../docs/icon.png")) {
        crate::log!("notification icon not written: {e}");
    }
    // Windows keeps showing the picture it once read from a path: a new icon gets a new file
    // name, and the files of the older icons go
    for old in OLD_NOTIFY_ICONS {
        let _ = std::fs::remove_file(dir.join(old));
    }
    drop(user);
    set_sz("DisplayName", "Gimbo Stats");
    set_sz("IconUri", &icon.display().to_string());
}

/// Writes `bytes` to `path` unless they are there; a half written file (a full disk) is written anew.
fn write_whole(path: &std::path::Path, bytes: &[u8]) -> std::io::Result<()> {
    if std::fs::metadata(path).is_ok_and(|m| m.len() == bytes.len() as u64) {
        return Ok(());
    }
    if let Some(dir) = path.parent() {
        std::fs::create_dir_all(dir)?;
    }
    std::fs::write(path, bytes)
}

fn set_sz(name: &str, value: &str) {
    crate::util::set_reg_sz(AUMID_KEY, name, value);
}

/// Removes the app id (uninstall).
pub fn unregister() {
    crate::util::delete_reg_tree(AUMID_KEY);
}

/// The notification's XML: a title and one text line per body line.
fn xml(id: u32, title: &str, body: &str) -> String {
    let mut x = format!("<toast launch=\"{id}\"><visual><binding template=\"ToastGeneric\"><text>{}</text>", crate::util::xml_escape(title));
    for line in body.lines().filter(|l| !l.trim().is_empty()).take(2) {
        x.push_str(&format!("<text>{}</text>", crate::util::xml_escape(line)));
    }
    x.push_str("</binding></visual></toast>");
    x
}

/// Notifications are switched off in Windows, all or for this app: `show` would refuse. A setting
/// Windows cannot tell (never registered yet) counts as on.
pub fn switched_off() -> bool {
    ToastNotificationManager::CreateToastNotifierWithId(&HSTRING::from(AUMID)).and_then(|n| n.Setting()).is_ok_and(|s| s != NotificationSetting::Enabled)
}

/// Shows a notification; `id` comes back with `WM_APP_NOTIFY_CLICK` when it is clicked.
/// Returns the notification (kept alive by the caller, so its click still arrives from the
/// notification centre) or None when Windows refused it (the card is shown instead).
pub fn show(hidden: HWND, id: u32, title: &str, body: &str) -> Option<ToastNotification> {
    register();
    let result = (|| -> windows::core::Result<ToastNotification> {
        let doc = XmlDocument::new()?;
        doc.LoadXml(&HSTRING::from(xml(id, title, body)))?;
        let toast = ToastNotification::CreateToastNotification(&doc)?;
        let target = hidden.0 as isize;
        toast.Activated(&TypedEventHandler::<ToastNotification, IInspectable>::new(move |_, args: &Option<IInspectable>| {
            // the launch argument is the id; a click on the body has no other argument
            let id = args
                .as_ref()
                .and_then(|a| a.cast::<ToastActivatedEventArgs>().ok())
                .and_then(|a| a.Arguments().ok())
                .and_then(|s| s.to_string().parse::<usize>().ok())
                .unwrap_or(0);
            unsafe {
                let _ = PostMessageW(HWND(target as _), WM_APP_NOTIFY_CLICK, WPARAM(id), LPARAM(0));
            }
            Ok(())
        }))?;
        let notifier = ToastNotificationManager::CreateToastNotifierWithId(&HSTRING::from(AUMID))?;
        // switched off in Windows (all, or for this app): Show() still succeeds and nothing appears
        // (a setting Windows cannot tell is no reason to refuse)
        let setting = notifier.Setting().unwrap_or(NotificationSetting::Enabled);
        if setting != NotificationSetting::Enabled {
            return Err(windows::core::Error::new(windows::Win32::Foundation::E_FAIL, format!("notifications are off in Windows ({})", setting.0)));
        }
        notifier.Show(&toast)?;
        Ok(toast)
    })();
    match result {
        Ok(t) => {
            crate::log!("windows notification {id} shown");
            Some(t)
        }
        Err(e) => {
            crate::log!("windows notification failed: {e}");
            None
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_half_written_icon_is_written_anew() {
        let dir = std::env::temp_dir().join(format!("gimbo-notify-{}", std::process::id()));
        let file = dir.join("icon.png");
        write_whole(&file, b"whole").unwrap();
        std::fs::write(&file, b"wh").unwrap();
        write_whole(&file, b"whole").unwrap();
        assert_eq!(std::fs::read(&file).unwrap(), b"whole");
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn the_xml_escapes_text_and_keeps_two_lines() {
        let x = xml(7, "CPU <90 %> & mehr", "Zeile 1\n\nZeile 2\nZeile 3");
        assert!(x.starts_with("<toast launch=\"7\">"));
        assert!(x.contains("<text>CPU &lt;90 %&gt; &amp; mehr</text>"));
        assert!(x.contains("<text>Zeile 1</text><text>Zeile 2</text></binding>"));
        assert!(!x.contains("Zeile 3"));
    }
}
