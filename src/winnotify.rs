//! Notifications through Windows (Settings > Notifications > "Windows-Benachrichtigungen"):
//! the same texts as the own card (`toast.rs`), but shown by Windows, so they stay in the
//! notification centre and follow its rules (Focus, per-app switch, sound).
//!
//! An unpackaged app needs an app id for that: `Hiarni.GimboStats`, registered under
//! `HKCU\Software\Classes\AppUserModelId` with a display name and an icon (a PNG next to the
//! settings), and carried by the Start menu shortcut of the installed copy (`install.rs`). Without
//! that shortcut Windows files the notifications in the notification centre but shows no banner,
//! so a copy that is not installed keeps the own card (`install::has_shortcut`). A click on a
//! notification while Gimbo Stats runs does what a click on the card does: the notification's
//! launch argument carries an id, the click handler posts it to the hidden window.

use crate::util::{pcwstr, wide};
use windows::core::{IInspectable, Interface, HSTRING};
use windows::Data::Xml::Dom::XmlDocument;
use windows::Foundation::TypedEventHandler;
use windows::UI::Notifications::{ToastActivatedEventArgs, ToastNotification, ToastNotificationManager};
use windows::Win32::Foundation::{HWND, LPARAM, WPARAM};
use windows::Win32::System::Registry::{RegDeleteTreeW, RegSetKeyValueW, HKEY_CURRENT_USER, REG_SZ};
use windows::Win32::UI::WindowsAndMessaging::{PostMessageW, WM_APP};

/// The app id Windows files the notifications under.
pub const AUMID: &str = "Hiarni.GimboStats";
const AUMID_KEY: &str = r"Software\Classes\AppUserModelId\Hiarni.GimboStats";
/// posted to the hidden window when a notification was clicked; wparam is its id
pub const WM_APP_NOTIFY_CLICK: u32 = WM_APP + 10;

/// The app icon for the notifications, written once into the settings folder. Raise the number
/// with every new icon (docs/icon.png) and add the old name below.
const NOTIFY_ICON: &str = "notify-icon-v3.png";
/// earlier notification icons: notify-icon.png up to 3.0.6 (the blue Gimbo icon), -v2 up to 3.5.2 (with the G)
const OLD_NOTIFY_ICONS: &[&str] = &["notify-icon.png", "notify-icon-v2.png"];

/// Registers the app id (display name and icon); cheap, done before every notification so a
/// moved settings folder or a renamed app heals itself.
fn register() {
    let dir = crate::util::config_dir();
    let icon = dir.join(NOTIFY_ICON);
    if !icon.exists() {
        let _ = std::fs::create_dir_all(&dir);
        let _ = std::fs::write(&icon, include_bytes!("../docs/icon.png"));
    }
    // Windows keeps showing the picture it once read from a path: a new icon gets a new file
    // name, and the files of the older icons go
    for old in OLD_NOTIFY_ICONS {
        let _ = std::fs::remove_file(dir.join(old));
    }
    set_sz("DisplayName", "Gimbo Stats");
    set_sz("IconUri", &icon.display().to_string());
}

fn set_sz(name: &str, value: &str) {
    let k = wide(AUMID_KEY);
    let n = wide(name);
    let v = wide(value);
    unsafe {
        let _ = RegSetKeyValueW(HKEY_CURRENT_USER, pcwstr(&k), pcwstr(&n), REG_SZ.0, Some(v.as_ptr() as *const _), (v.len() * 2) as u32);
    }
}

/// Removes the app id (uninstall).
pub fn unregister() {
    let k = wide(AUMID_KEY);
    unsafe {
        let _ = RegDeleteTreeW(HKEY_CURRENT_USER, pcwstr(&k));
    }
}

fn escape(s: &str) -> String {
    s.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;").replace('"', "&quot;")
}

/// The notification's XML: a title and one text line per body line.
fn xml(id: u32, title: &str, body: &str) -> String {
    let mut x = format!("<toast launch=\"{id}\"><visual><binding template=\"ToastGeneric\"><text>{}</text>", escape(title));
    for line in body.lines().filter(|l| !l.trim().is_empty()).take(2) {
        x.push_str(&format!("<text>{}</text>", escape(line)));
    }
    x.push_str("</binding></visual></toast>");
    x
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
        ToastNotificationManager::CreateToastNotifierWithId(&HSTRING::from(AUMID))?.Show(&toast)?;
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
    fn the_xml_escapes_text_and_keeps_two_lines() {
        let x = xml(7, "CPU <90 %> & mehr", "Zeile 1\n\nZeile 2\nZeile 3");
        assert!(x.starts_with("<toast launch=\"7\">"));
        assert!(x.contains("<text>CPU &lt;90 %&gt; &amp; mehr</text>"));
        assert!(x.contains("<text>Zeile 1</text><text>Zeile 2</text></binding>"));
        assert!(!x.contains("Zeile 3"));
    }
}
