//! Per-user installation without administrator rights:
//!
//! * `--install`: copies the program (with the sensor helper and the licences) to
//!   %LOCALAPPDATA%\Programs\Gimbo Stats, adds a Start menu shortcut and an entry in
//!   Settings > Apps (HKCU), optionally starts it with Windows, and launches it;
//!   `--install --quiet` installs without questions (scripts); the installation is found again
//!   by the Apps entry (key `GimboStats`, `DisplayVersion`), which `refresh_entry` keeps current
//!   after an in-app update;
//! * `--uninstall` (what Settings > Apps runs): closes the running app, removes the autostart
//!   value, the shortcut, the Apps entry and the program folder; the settings folder only when
//!   the user says so. Nothing outside the user's profile is touched.

use crate::i18n::{t, tf};
use crate::util::{pcwstr, wide};
use std::path::{Path, PathBuf};
use windows::core::Interface;
use windows::Win32::System::Com::{CoCreateInstance, CoInitializeEx, IPersistFile, CLSCTX_INPROC_SERVER, COINIT_APARTMENTTHREADED};
use windows::Win32::System::Registry::{RegDeleteKeyValueW, RegDeleteTreeW, RegSetKeyValueW, HKEY_CURRENT_USER, REG_DWORD, REG_SZ};
use windows::Win32::UI::Shell::{IShellLinkW, SHChangeNotify, ShellLink, SHCNE_ASSOCCHANGED, SHCNF_IDLIST};
use windows::Win32::UI::WindowsAndMessaging::{MessageBoxW, IDYES, MB_ICONINFORMATION, MB_ICONQUESTION, MB_ICONWARNING, MB_OK, MB_YESNO};

const UNINSTALL_KEY: &str = r"Software\Microsoft\Windows\CurrentVersion\Uninstall\GimboStats";
/// Publisher in Settings > Apps.
const PUBLISHER: &str = "Hiarni";

pub fn install_dir() -> PathBuf {
    let base = std::env::var_os("LOCALAPPDATA").map(PathBuf::from).unwrap_or_else(|| PathBuf::from("."));
    base.join("Programs").join("Gimbo Stats")
}

/// A text value of a key under HKEY_CURRENT_USER.
pub fn reg_text(key: &str, name: &str) -> Option<String> {
    let k = wide(key);
    let n = wide(name);
    let mut buf = [0u16; 1024];
    let mut size = (buf.len() * 2) as u32;
    let found = unsafe {
        windows::Win32::System::Registry::RegGetValueW(HKEY_CURRENT_USER, pcwstr(&k), pcwstr(&n), windows::Win32::System::Registry::RRF_RT_REG_SZ, None, Some(buf.as_mut_ptr() as *mut _), Some(&mut size))
    } == windows::Win32::Foundation::ERROR_SUCCESS;
    if !found {
        return None;
    }
    let len = buf.iter().position(|&c| c == 0).unwrap_or(buf.len());
    Some(String::from_utf16_lossy(&buf[..len]))
}

/// The folder of the installed copy: where the Apps entry says (a Windows Stats 2.x installation
/// updated in place stays in its folder), else the default one.
fn installed_dir() -> PathBuf {
    reg_text(UNINSTALL_KEY, "InstallLocation").filter(|s| !s.is_empty()).map(PathBuf::from).unwrap_or_else(install_dir)
}

/// This copy is the installed one.
pub fn installed_here() -> bool {
    // Windows paths: the same folder whatever the case ("C:\Users\…\programs" from a shortcut)
    let norm = |p: &Path| p.to_string_lossy().trim_end_matches(['\\', '/']).to_lowercase();
    let same = |a: &Path, b: &Path| norm(a) == norm(b);
    let here = std::env::current_exe().ok().and_then(|e| e.parent().map(Path::to_path_buf));
    here.is_some_and(|h| same(&h, &install_dir()) || same(&h, &installed_dir()))
}

/// This copy is the installed one and its Start menu shortcut is there: Windows shows the
/// banners of its notifications (the shortcut carries their app id).
pub fn has_shortcut() -> bool {
    installed_here() && shortcut_path().exists()
}

fn shortcut_path() -> PathBuf {
    let base = std::env::var_os("APPDATA").map(PathBuf::from).unwrap_or_else(|| PathBuf::from("."));
    base.join(r"Microsoft\Windows\Start Menu\Programs").join("Gimbo Stats.lnk")
}

fn message(text: &str, flags: windows::Win32::UI::WindowsAndMessaging::MESSAGEBOX_STYLE) -> windows::Win32::UI::WindowsAndMessaging::MESSAGEBOX_RESULT {
    let title = wide("Gimbo Stats");
    let text = wide(text);
    unsafe { MessageBoxW(None, pcwstr(&text), pcwstr(&title), flags) }
}

pub(crate) fn copy_dir(from: &Path, to: &Path) -> std::io::Result<u64> {
    copy_dir_but(from, to, &|_, _| false)
}

/// `copy_dir`, leaving the files out for which `keep(source, target)` says the target stays.
fn copy_dir_but(from: &Path, to: &Path, keep: &dyn Fn(&Path, &Path) -> bool) -> std::io::Result<u64> {
    std::fs::create_dir_all(to)?;
    let mut size = 0;
    for e in std::fs::read_dir(from)? {
        let e = e?;
        let target = to.join(e.file_name());
        if e.file_type()?.is_dir() {
            size += copy_dir_but(&e.path(), &target, keep)?;
        } else if keep(&e.path(), &target) {
            continue;
        } else {
            // the old sensor helper may still hold its libraries for a moment after the app ended
            size += copy_retry(&e.path(), &target)?;
        }
    }
    Ok(size)
}

fn set_sz(name: &str, value: &str) {
    let k = wide(UNINSTALL_KEY);
    let n = wide(name);
    let v = wide(value);
    unsafe {
        let _ = RegSetKeyValueW(HKEY_CURRENT_USER, pcwstr(&k), pcwstr(&n), REG_SZ.0, Some(v.as_ptr() as *const _), (v.len() * 2) as u32);
    }
}

fn set_dword(name: &str, value: u32) {
    let k = wide(UNINSTALL_KEY);
    let n = wide(name);
    unsafe {
        let _ = RegSetKeyValueW(HKEY_CURRENT_USER, pcwstr(&k), pcwstr(&n), REG_DWORD.0, Some(&value as *const u32 as *const _), 4);
    }
}

fn create_shortcut(target: &Path, lnk: &Path) -> windows::core::Result<()> {
    // a fresh profile (or a test sandbox) may not have the Start menu folder yet
    if let Some(parent) = lnk.parent() {
        let _ = std::fs::create_dir_all(parent);
    }
    unsafe {
        let _ = CoInitializeEx(None, COINIT_APARTMENTTHREADED);
        let link: IShellLinkW = CoCreateInstance(&ShellLink, None, CLSCTX_INPROC_SERVER)?;
        let t = wide(&target.display().to_string());
        let dir = wide(&target.parent().map(|p| p.display().to_string()).unwrap_or_default());
        let desc = wide("Gimbo Stats");
        link.SetPath(pcwstr(&t))?;
        link.SetWorkingDirectory(pcwstr(&dir))?;
        link.SetDescription(pcwstr(&desc))?;
        link.SetIconLocation(pcwstr(&t), 0)?;
        // the app id of the Windows notifications: Windows shows their banners only for an app id
        // that a Start menu shortcut carries (without one they go silently to the notification centre)
        set_app_id(&link)?;
        let file: IPersistFile = link.cast()?;
        let l = wide(&lnk.display().to_string());
        file.Save(pcwstr(&l), true)?;
        Ok(())
    }
}

/// System.AppUserModel.ID of the shortcut (a string property, VT_LPWSTR).
unsafe fn set_app_id(link: &IShellLinkW) -> windows::core::Result<()> {
    use windows::Win32::System::Com::StructuredStorage::{PropVariantChangeType, PROPVAR_CHANGE_FLAGS};
    use windows::Win32::System::Variant::VT_LPWSTR;
    use windows::Win32::UI::Shell::PropertiesSystem::{IPropertyStore, PROPERTYKEY};
    let store: IPropertyStore = link.cast()?;
    let key = PROPERTYKEY { fmtid: windows::core::GUID::from_u128(0x9F4C2855_9F79_4B39_A8D0_E1D42DE1D5F3), pid: 5 };
    let src = windows::core::PROPVARIANT::from(crate::winnotify::AUMID);
    let mut value = windows::core::PROPVARIANT::default();
    PropVariantChangeType(&mut value, &src, PROPVAR_CHANGE_FLAGS(0), VT_LPWSTR)?;
    store.SetValue(&key, &value)?;
    store.Commit()
}

/// The Start menu shortcut of the installed copy carries the notifications' app id (shortcuts of
/// 3.0.0 and 3.0.1 do not): made again once after an update, only when it is still there.
fn refresh_shortcut() {
    let lnk = shortcut_path();
    if !lnk.exists() {
        return;
    }
    if let Err(e) = create_shortcut(&installed_dir().join("GimboStats.exe"), &lnk) {
        crate::log!("Start menu shortcut not renewed: {e}");
    }
}

/// Close a running instance and wait until its process has ended (its window goes first, the
/// executable and the sensor helper's files stay in use a moment longer); true when one was
/// running.
fn close_running() -> bool {
    use windows::Win32::Foundation::CloseHandle;
    use windows::Win32::System::Threading::{OpenProcess, WaitForSingleObject, PROCESS_SYNCHRONIZE};
    let pid = crate::cli::running_pid();
    if !crate::cli::post_running(windows::Win32::UI::WindowsAndMessaging::WM_CLOSE) {
        return false;
    }
    let waited = pid.is_some_and(|pid| unsafe {
        match OpenProcess(PROCESS_SYNCHRONIZE, false, pid) {
            Ok(h) => {
                // as long as a restart after an update waits (a drive spinning up to save)
                let _ = WaitForSingleObject(h, 60_000);
                let _ = CloseHandle(h);
                true
            }
            Err(_) => false,
        }
    });
    if !waited {
        for _ in 0..50 {
            std::thread::sleep(std::time::Duration::from_millis(100));
            if !crate::cli::post_running(windows::Win32::UI::WindowsAndMessaging::WM_NULL) {
                break;
            }
        }
    }
    true
}

/// `std::fs::copy`, tried again for a moment while the target is still in use (a closing copy
/// of the app, a virus scanner looking at the new file).
fn copy_retry(from: &Path, to: &Path) -> std::io::Result<u64> {
    let mut last = std::fs::copy(from, to);
    for _ in 0..6 {
        match &last {
            // ERROR_SHARING_VIOLATION, ERROR_LOCK_VIOLATION, ERROR_ACCESS_DENIED (being deleted)
            Err(e) if matches!(e.raw_os_error(), Some(32) | Some(33) | Some(5)) => {
                std::thread::sleep(std::time::Duration::from_millis(500));
                last = std::fs::copy(from, to);
            }
            _ => break,
        }
    }
    if last.is_ok() {
        // on the disk before the old version's files are gone: a power cut right after the
        // install must not leave a program file full of zeros
        if let Ok(f) = std::fs::OpenOptions::new().write(true).open(to) {
            let _ = f.sync_all();
        }
    }
    last
}

/// Copy the program next to `exe` (with the helper, licences and notices) into `dir`.
fn copy_files(exe: &Path, dir: &Path) -> std::io::Result<u64> {
    let src = exe.parent().map(Path::to_path_buf).unwrap_or_default();
    let mut size: u64 = 0;
    std::fs::create_dir_all(dir)?;
    for f in ["LICENSE.txt", "THIRD-PARTY-NOTICES.txt", "README.md", "README.en.md"] {
        if src.join(f).exists() {
            size += copy_retry(&src.join(f), &dir.join(f))?;
        }
    }
    // a sensor library its own update made newer than the one here stays, as with an in-app
    // update (an upgrade with the installer must not take the user back to an older one)
    let kept = std::cell::Cell::new(false);
    // the rest of a library update its test never passed (the PC went off): the package's
    // libraries replace it whole, and its backup would later put old ones over the new files
    let backup = dir.join("sensors").join("lhm-backup");
    let unfinished = backup.is_dir() && !backup.join("done").exists();
    if unfinished {
        let _ = std::fs::remove_dir_all(&backup);
    }
    let newer_there = |from: &Path, to: &Path| {
        let dll = !unfinished && from.extension().is_some_and(|e| e.eq_ignore_ascii_case("dll"));
        let stays = dll && matches!((crate::lhm::product_version(to), crate::lhm::product_version(from)), (Some(a), Some(b)) if crate::lhm::newer(&a, &b));
        kept.set(kept.get() || stays);
        stays
    };
    if src.join("sensors").is_dir() {
        size += copy_dir_but(&src.join("sensors"), &dir.join("sensors"), &newer_there)?;
    }
    if src.join("licenses").is_dir() {
        size += copy_dir(&src.join("licenses"), &dir.join("licenses"))?;
    }
    // the program last: a copy that failed before keeps the old one (and its version in Apps),
    // not a new program with the old sensor helper
    size += copy_retry(exe, &dir.join("GimboStats.exe"))?;
    if kept.get() {
        keep_library_config(&dir.join("sensors"));
    }
    Ok(size)
}

/// The helper's config from the package knows only the package's library versions: written anew
/// for the ones kept (the helper's "update" to the version already there does only that).
fn keep_library_config(sensors: &Path) {
    use std::os::windows::process::CommandExt;
    const CREATE_NO_WINDOW: u32 = 0x0800_0000;
    let Some(v) = crate::lhm::product_version(&sensors.join("LibreHardwareMonitorLib.dll")) else { return };
    let ok = std::process::Command::new(sensors.join("GimboStats.Sensors.exe"))
        .args(["--lhm-update", &v])
        .current_dir(sensors)
        .creation_flags(CREATE_NO_WINDOW)
        .output()
        .is_ok_and(|o| String::from_utf8_lossy(&o.stdout).lines().any(|l| l.starts_with("OK")));
    crate::log!("install: kept the newer sensor library {v}{}", if ok { "" } else { ", its config could not be written" });
}

/// Install for this user; false when the files could not be copied (the exit code of
/// `--install` then says so: a script sees the failure instead of a success).
pub fn install(quiet: bool) -> bool {
    let Ok(exe) = std::env::current_exe() else { return false };
    let src = exe.parent().map(Path::to_path_buf).unwrap_or_default();
    let dir = install_dir();
    if src == dir {
        if !quiet {
            message(&t("install.already"), MB_OK | MB_ICONINFORMATION);
        }
        return true;
    }
    // Windows Stats, the name until 2.3.5: closed, its settings taken over
    crate::migrate::before_install();
    let was_running = close_running();
    let size = match copy_files(&exe, &dir) {
        Ok(size) => {
            // a newer version is in place: an in-app update still waiting would put an older one over it
            crate::update::discard_pending(&dir);
            size
        }
        Err(e) => {
            crate::log!("install failed: {e}");
            if !quiet {
                message(&tf("install.failed", &[("err", &e.to_string())]), MB_OK | MB_ICONWARNING);
            }
            if was_running {
                // bring back whatever is installed rather than leave the user without it
                start_again(&dir.join("GimboStats.exe"), &dir);
            }
            return false;
        }
    };
    let installed = register(&dir, size);
    crate::log!("installed to {}", dir.display());
    crate::migrate::installed(&dir, &installed);
    // an autostart there already (a portable copy's): the installed copy starts from now on
    if crate::util::run_entry_exists() {
        crate::util::set_run_entry(Some(&installed), true);
    }
    // the same for the logon task of the administrator option (rights needed: asked below
    // when not scripted); a task of a copy in Program Files stays: it is the safer one
    let protected_other = crate::admin::task_starts_protected_other(&installed);
    if protected_other {
        crate::log!("install: the logon task starts a copy only administrators can change; left alone");
    } else if crate::admin::task_starts_other(&installed) {
        let done = crate::admin::is_elevated() && crate::admin::create_task(&installed);
        crate::log!("install: the logon task started another copy{}", if done { "; now this one" } else { "" });
    }
    if quiet {
        // scripted: no questions, no autostart; started again only if the install closed a
        // running copy, so an upgrade does not leave the taskbar without it. (A caller that
        // waits for every process it started, PowerShell's Start-Process -Wait, keeps waiting
        // while the app runs.)
        if was_running {
            start_again(&installed, &dir);
        }
        return true;
    }
    // with the administrator option through the logon task (Windows asks once); "no" turns an
    // autostart there already off (a portable copy's, now pointing here)
    let yes = message(&t("install.autostart"), MB_YESNO | MB_ICONQUESTION) == IDYES;
    crate::admin::refresh_task();
    if !protected_other && (yes || crate::admin::autostart_enabled()) {
        let as_admin = crate::config::Config::load_readonly().run_as_admin;
        crate::admin::set_autostart(yes, as_admin, Some(&installed), windows::Win32::Foundation::HWND::default());
    }
    // started in its own folder: it must not keep the unpacked download folder in use
    let _ = std::process::Command::new(&installed).current_dir(&dir).spawn();
    message(&tf("install.done", &[("dir", &dir.display().to_string())]), MB_OK | MB_ICONINFORMATION);
    true
}

/// At every start of the installed copy: the version in Settings > Apps follows the program
/// after an in-app update.
pub fn refresh_entry() {
    if !installed_here() {
        return;
    }
    let Some(version) = reg_text(UNINSTALL_KEY, "DisplayVersion") else { return };
    if version != crate::util::VERSION {
        set_sz("DisplayVersion", crate::util::VERSION);
        set_details();
        refresh_shortcut();
        // a new version may bring a new icon: Explorer reloads the icons it has cached (Start
        // menu, pinned taskbar button) instead of showing the old one until the next sign-in
        unsafe { SHChangeNotify(SHCNE_ASSOCCHANGED, SHCNF_IDLIST, None, None) };
        crate::log!("Apps entry: version {}", crate::util::VERSION);
    }
}

/// An installed Windows Stats 2.x that updated itself in place (its folder now holds Gimbo Stats):
/// the Start menu shortcut and the Apps entry of Gimbo Stats for that folder.
pub fn adopt(dir: &Path) {
    fn size_of(dir: &Path) -> u64 {
        std::fs::read_dir(dir)
            .map(|rd| rd.flatten().map(|e| if e.path().is_dir() { size_of(&e.path()) } else { e.metadata().map(|m| m.len()).unwrap_or(0) }).sum())
            .unwrap_or(0)
    }
    register(dir, size_of(dir));
}

/// Publisher and links in the Apps entry, as the other Gimbo apps show them.
fn set_details() {
    use crate::update::PROJECT_PAGE;
    set_sz("Publisher", PUBLISHER);
    set_sz("URLInfoAbout", PROJECT_PAGE);
    set_sz("HelpLink", &format!("{PROJECT_PAGE}/issues"));
    set_sz("URLUpdateInfo", &format!("{PROJECT_PAGE}/releases"));
    // 3.0.14 wrote one (as the untranslated key: the texts load after this): only Gimbo Wall has one
    let (k, n) = (wide(UNINSTALL_KEY), wide("Comments"));
    unsafe {
        let _ = RegDeleteKeyValueW(HKEY_CURRENT_USER, pcwstr(&k), pcwstr(&n));
    }
}

/// The Start menu shortcut and the Settings > Apps entry for the copy in `dir`.
fn register(dir: &Path, size: u64) -> PathBuf {
    let installed = dir.join("GimboStats.exe");
    if let Err(e) = create_shortcut(&installed, &shortcut_path()) {
        crate::log!("install: shortcut failed: {e}");
    }
    let quoted = format!("\"{}\"", installed.display());
    set_sz("DisplayName", "Gimbo Stats");
    set_sz("DisplayVersion", crate::util::VERSION);
    set_details();
    set_sz("DisplayIcon", &installed.display().to_string());
    set_sz("InstallLocation", &dir.display().to_string());
    set_sz("UninstallString", &format!("{quoted} --uninstall"));
    set_sz("QuietUninstallString", &format!("{quoted} --uninstall --quiet"));
    set_dword("NoModify", 1);
    set_dword("NoRepair", 1);
    set_dword("EstimatedSize", (size / 1024) as u32);
    installed
}

pub fn uninstall(quiet: bool) {
    if !quiet && message(&t("install.confirm_uninstall"), MB_YESNO | MB_ICONQUESTION) != IDYES {
        return;
    }
    close_running();
    // the Run entry, and the logon task of the administrator option (Windows asks once)
    crate::admin::refresh_task();
    // the logon task of another copy in Program Files is that copy's, not this one's
    let keep_task = std::env::current_exe().is_ok_and(|exe| crate::admin::task_starts_protected_other(&exe));
    if keep_task {
        crate::util::set_run_entry(None, false);
    } else {
        crate::admin::set_autostart(false, crate::config::Config::load_readonly().run_as_admin, None, windows::Win32::Foundation::HWND::default());
    }
    // the admin prompt was declined: the task would start whatever is put at this path later,
    // with administrator rights; the user has to know it is still there
    if !keep_task && crate::admin::task_present() {
        crate::log!("uninstall: the logon task GimboStats is still there");
        if !quiet {
            message(&t("install.task_left"), MB_OK | MB_ICONWARNING);
        }
    }
    // the folder before the Apps entry that names it goes
    let dir = installed_dir();
    let _ = std::fs::remove_file(shortcut_path());
    let k = wide(UNINSTALL_KEY);
    unsafe {
        let _ = RegDeleteTreeW(HKEY_CURRENT_USER, pcwstr(&k));
    }
    // the app id of the Windows notifications
    crate::winnotify::unregister();
    // logged before: the log lives in the settings folder and would bring it back
    crate::log!("uninstalled");
    if !quiet && message(&t("install.remove_settings"), MB_YESNO | MB_ICONQUESTION) == IDYES {
        let _ = std::fs::remove_dir_all(crate::util::config_dir());
    }
    if !quiet {
        message(&t("install.removed"), MB_OK | MB_ICONINFORMATION);
    }
    // the running executable cannot delete its own folder: a hidden PowerShell waits until
    // this process has ended (however long the message above stayed open), then removes it
    if dir.exists() {
        use std::os::windows::process::CommandExt;
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;
        let script = format!(
            "Wait-Process -Id {} -Timeout 60 -ErrorAction SilentlyContinue; Remove-Item -LiteralPath '{}' -Recurse -Force -ErrorAction SilentlyContinue",
            std::process::id(),
            ps_quote(&dir.display().to_string())
        );
        let system = std::env::var_os("SystemRoot").map(PathBuf::from).unwrap_or_else(|| PathBuf::from(r"C:\Windows"));
        let ps = system.join(r"System32\WindowsPowerShell\v1.0\powershell.exe");
        let _ = std::process::Command::new(ps)
            .args(["-NoProfile", "-NonInteractive", "-WindowStyle", "Hidden", "-Command", &script])
            .current_dir(std::env::temp_dir())
            .creation_flags(CREATE_NO_WINDOW)
            .spawn();
    }
}

/// Text for a single-quoted PowerShell string: PowerShell also takes the typographic quotes
/// (‘ ’ ‚ ‛) as quotes, so they are doubled like '.
fn ps_quote(s: &str) -> String {
    s.chars().fold(String::new(), |mut out, c| {
        if matches!(c, '\'' | '\u{2018}' | '\u{2019}' | '\u{201A}' | '\u{201B}') {
            out.push(c);
        }
        out.push(c);
        out
    })
}


/// Start the copy that was running again: through the logon task when it starts this copy (the
/// administrator option: with its rights, no question in a scripted upgrade), else directly.
fn start_again(exe: &Path, dir: &Path) {
    if crate::admin::task_starts(exe) && crate::admin::run_task() {
        return;
    }
    let _ = std::process::Command::new(exe).current_dir(dir).spawn();
}

#[cfg(test)]
mod ps_quote_tests {
    #[test]
    fn every_kind_of_single_quote_is_doubled() {
        assert_eq!(super::ps_quote(r"C:\Users\O’Neill\it's"), r"C:\Users\O’’Neill\it''s");
        assert_eq!(super::ps_quote("a‘b‚c‛d"), "a‘‘b‚‚c‛‛d");
    }
}
