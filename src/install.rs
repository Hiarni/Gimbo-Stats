//! Per-user installation without administrator rights: `--install [--quiet]` copies the program
//! to %LOCALAPPDATA%\Programs\Gimbo Stats with a Start menu shortcut and a Settings > Apps entry
//! (HKCU); `--uninstall` removes them, the settings folder only when the user says so. Nothing
//! outside the user's profile is touched.

use crate::i18n::{t, tf};
use crate::util::{pcwstr, wide};
use std::path::{Path, PathBuf};
use windows::core::Interface;
use windows::Win32::System::Com::{CoCreateInstance, CoInitializeEx, IPersistFile, CLSCTX_INPROC_SERVER, COINIT_APARTMENTTHREADED};
use windows::Win32::System::Registry::{RegSetKeyValueW, HKEY_CURRENT_USER, REG_DWORD};
use windows::Win32::UI::Shell::{IShellLinkW, SHChangeNotify, ShellLink, SHCNE_ASSOCCHANGED, SHCNF_IDLIST};
use windows::Win32::UI::WindowsAndMessaging::{MessageBoxW, IDYES, MB_ICONINFORMATION, MB_ICONQUESTION, MB_ICONWARNING, MB_OK, MB_YESNO};

const UNINSTALL_KEY: &str = r"Software\Microsoft\Windows\CurrentVersion\Uninstall\GimboStats";
const PUBLISHER: &str = "Hiarni";

pub fn install_dir() -> PathBuf {
    let base = std::env::var_os("LOCALAPPDATA").map(PathBuf::from).unwrap_or_else(|| PathBuf::from("."));
    base.join("Programs").join("Gimbo Stats")
}

/// The folder of the installed copy: where the Apps entry says (an old Windows Stats folder
/// updated in place), else the default one.
fn installed_dir() -> PathBuf {
    crate::util::reg_sz(HKEY_CURRENT_USER, UNINSTALL_KEY, "InstallLocation").filter(|s| !s.is_empty()).map(PathBuf::from).unwrap_or_else(install_dir)
}

/// The same folder, whatever the case ("C:\Users\…\programs" from a shortcut).
fn same_dir(a: &Path, b: &Path) -> bool {
    let norm = |p: &Path| p.to_string_lossy().trim_end_matches(['\\', '/']).to_lowercase();
    norm(a) == norm(b)
}

/// This copy is the installed one.
pub fn installed_here() -> bool {
    let here = std::env::current_exe().ok().and_then(|e| e.parent().map(Path::to_path_buf));
    here.is_some_and(|h| same_dir(&h, &install_dir()) || same_dir(&h, &installed_dir()))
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

/// `p` or a folder above it is a junction or link (a missing part counts as plain).
pub(crate) fn redirected(p: &Path) -> bool {
    p.ancestors().any(is_link)
}

fn is_link(p: &Path) -> bool {
    use std::os::windows::fs::MetadataExt;
    const REPARSE_POINT: u32 = 0x400;
    std::fs::symlink_metadata(p).is_ok_and(|m| m.file_attributes() & REPARSE_POINT != 0)
}

/// The first junction or link among `dir`, the folders above it up to `base` (a profile moved to
/// another drive as a whole is fine) and what is in it.
pub(crate) fn link_within(base: &Path, dir: &Path) -> Option<PathBuf> {
    fn inside(d: &Path) -> Option<PathBuf> {
        std::fs::read_dir(d).ok()?.flatten().map(|e| e.path()).find_map(|p| if is_link(&p) { Some(p) } else if p.is_dir() { inside(&p) } else { None })
    }
    dir.ancestors().take_while(|a| *a != base).find(|a| is_link(a)).map(Path::to_path_buf).or_else(|| inside(dir))
}

fn message(text: &str, flags: windows::Win32::UI::WindowsAndMessaging::MESSAGEBOX_STYLE) -> windows::Win32::UI::WindowsAndMessaging::MESSAGEBOX_RESULT {
    let title = wide("Gimbo Stats");
    let text = wide(text);
    unsafe { MessageBoxW(None, pcwstr(&text), pcwstr(&title), flags) }
}

pub(crate) fn copy_dir(from: &Path, to: &Path) -> std::io::Result<u64> {
    std::fs::create_dir_all(to)?;
    let mut size = 0;
    for e in std::fs::read_dir(from)? {
        let e = e?;
        let target = to.join(e.file_name());
        if e.file_type()?.is_dir() {
            size += copy_dir(&e.path(), &target)?;
        } else {
            // the old sensor helper may still hold its libraries for a moment after the app ended
            size += copy_retry(&e.path(), &target)?;
        }
    }
    Ok(size)
}

fn set_sz(name: &str, value: &str) {
    crate::util::set_reg_sz(UNINSTALL_KEY, name, value);
}

fn set_dword(name: &str, value: u32) {
    let k = wide(UNINSTALL_KEY);
    let n = wide(name);
    unsafe {
        let _ = RegSetKeyValueW(HKEY_CURRENT_USER, pcwstr(&k), pcwstr(&n), REG_DWORD.0, Some(&value as *const u32 as *const _), 4);
    }
}

fn create_shortcut(target: &Path, lnk: &Path) -> windows::core::Result<()> {
    // the Start menu belongs to the user: a junction there would let an elevated copy overwrite
    // any file with a shortcut
    if crate::admin::is_elevated() && redirected(lnk) {
        return Err(windows::Win32::Foundation::E_ACCESSDENIED.into());
    }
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
        // Windows shows notification banners only for an app id a Start menu shortcut carries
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

/// Renews the Start menu shortcut after an update (older ones lack the notifications' app id),
/// only when it is still there.
fn refresh_shortcut() {
    let lnk = shortcut_path();
    if !lnk.exists() {
        return;
    }
    if let Err(e) = create_shortcut(&installed_dir().join(crate::util::EXE), &lnk) {
        crate::log!("Start menu shortcut not renewed: {e}");
    }
}

/// Close a running instance and wait for its process, not just its window (its files stay in
/// use a moment longer); true when one was running.
fn close_running() -> bool {
    let pid = crate::cli::running_pid();
    if !crate::cli::post_running(windows::Win32::UI::WindowsAndMessaging::WM_CLOSE) {
        return false;
    }
    // as long as a restart after an update waits (a drive spinning up to save)
    let waited = pid.is_some_and(crate::admin::wait_for_pid);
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
        // a power cut right after the install must not leave a program file full of zeros
        if let Ok(f) = std::fs::OpenOptions::new().write(true).open(to) {
            let _ = f.sync_all();
        }
    }
    last
}

/// Copy the program `exe` into `dir`, with what it carries (helper, licences and notices).
fn copy_files(exe: &Path, dir: &Path) -> std::io::Result<u64> {
    let mut size: u64 = 0;
    // the folder belongs to the user: a junction there would let an elevated setup write over the
    // files of another program
    if crate::admin::is_elevated() {
        let base = std::env::var_os("LOCALAPPDATA").map(PathBuf::from).unwrap_or_default();
        if let Some(l) = link_within(&base, dir) {
            return Err(std::io::Error::new(std::io::ErrorKind::PermissionDenied, tf("install.redirected", &[("dir", &l.display().to_string())])));
        }
    }
    std::fs::create_dir_all(dir)?;
    // a sensor library its own update made newer stays: the installer must not downgrade it.
    // Not when run as administrator: its config would be rewritten by running the helper from
    // this user-writable folder with those rights; the update can be repeated in the settings
    size += crate::pack::install_into(dir, !crate::admin::is_elevated())?;
    // the program last: a failed copy keeps the old one, not a new program with an old helper
    size += put_program(exe, &dir.join(crate::util::EXE))?;
    Ok(size)
}

/// Copied beside `to` first and then renamed: a full disk or a power cut leaves the old program whole.
fn put_program(exe: &Path, to: &Path) -> std::io::Result<u64> {
    let new = to.with_extension("exe.new");
    let done = copy_retry(exe, &new).and_then(|size| crate::pack::replace_retry(&new, to).map(|old| (size, old)));
    match done {
        Ok((size, old)) => {
            // (one still in use goes with the cleanup of the next start)
            drop(old.map(std::fs::remove_file));
            Ok(size)
        }
        Err(e) => {
            let _ = std::fs::remove_file(&new);
            Err(e)
        }
    }
}

/// The Run entry starts another copy that is still there (a portable one): not this one's to remove.
fn autostart_of_other(target: &Path, installed: &Path) -> bool {
    target.is_file() && !target.parent().is_some_and(|p| same_dir(p, installed))
}

/// The user agreed to lose settings, log and statistics. `chosen`: the folder is one the user
/// picked (`GIMBO_STATS_HOME`), which may hold anything else: only our files go.
fn remove_settings(dir: &Path, chosen: bool) {
    let _user = crate::homedir::as_user();
    if !chosen {
        let _ = std::fs::remove_dir_all(dir);
        return;
    }
    crate::pack::remove_from(dir);
    for e in std::fs::read_dir(dir).into_iter().flatten().flatten() {
        let name = e.file_name().to_string_lossy().to_lowercase();
        // config-20261227-101500.bak (`config::kept_copy`), nothing that only looks like it
        let digits = |s: &str, n: usize| s.len() == n && s.bytes().all(|b| b.is_ascii_digit());
        let stamp = name.strip_prefix("config-").and_then(|n| n.strip_suffix(".bak").or(n.strip_suffix(".bad")));
        let kept_aside = stamp.and_then(|s| s.split_once('-')).is_some_and(|(day, time)| digits(day, 8) && digits(time, 6));
        let ours = ["config.toml", "config.toml.bad", "config.toml.tmp", "gimbostats.log", "gimbostats.log.old"].contains(&name.as_str())
            || ["traffic", "temperatures", "alerts"].iter().any(|f| name.strip_prefix(f).is_some_and(|end| [".csv", ".csv.tmp", ".csv.bak", ".csv.bad"].contains(&end)))
            || name.starts_with("notify-icon") && name.ends_with(".png")
            // the sensor helper's log and markers (without administrator rights they are here)
            || name == "sensors.log" || name.starts_with("gimbostats.sensors.drive") || name.starts_with("gimbostats.sensors.opening");
        if ours || kept_aside {
            let _ = std::fs::remove_file(e.path());
        }
    }
    // only when nothing else is in it
    let _ = std::fs::remove_dir(dir);
}

/// The package's helper config names only its own library versions: rewritten for the kept ones.
pub(crate) fn keep_library_config(sensors: &Path) -> bool {
    use std::os::windows::process::CommandExt;
    let Some(v) = crate::lhm::product_version(&sensors.join("LibreHardwareMonitorLib.dll")) else { return false };
    let ok = crate::sensorhost::dotnet_command(&sensors.join("GimboStats.Sensors.exe"))
        .args(["--lhm-update", &v])
        .current_dir(sensors)
        .creation_flags(crate::util::CREATE_NO_WINDOW)
        .output()
        .is_ok_and(|o| String::from_utf8_lossy(&o.stdout).lines().any(|l| l.starts_with("OK")));
    crate::log!("install: kept the newer sensor library {v}{}", if ok { "" } else { ", its config could not be written" });
    ok
}

/// Install for this user; false when the files could not be copied (exit code for scripts).
pub fn install(quiet: bool) -> bool {
    let Ok(exe) = std::env::current_exe() else { return false };
    let src = exe.parent().map(Path::to_path_buf).unwrap_or_default();
    let dir = install_dir();
    if same_dir(&src, &dir) {
        if !quiet {
            message(&t("install.already"), MB_OK | MB_ICONINFORMATION);
        }
        return true;
    }
    // Windows Stats, the old name: closed, its settings taken over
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
                start_again(&dir.join(crate::util::EXE), &dir);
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
    // the same for the logon task; one of a copy in Program Files stays: it is the safer one
    let protected_other = crate::admin::task_starts_protected_other(&installed);
    if protected_other {
        crate::log!("install: the logon task starts a copy only administrators can change; left alone");
    } else if crate::admin::task_starts_other(&installed) {
        let done = crate::admin::is_elevated() && crate::admin::create_task(&installed);
        crate::log!("install: the logon task started another copy{}", if done { "; now this one" } else { "" });
    }
    if quiet {
        // scripted: no questions, no autostart; started again only if a running copy was closed
        // (Start-Process -Wait would otherwise keep waiting while the app runs)
        if was_running {
            start_again(&installed, &dir);
        }
        return true;
    }
    // "no" turns off an autostart already there (a portable copy's, now pointing here)
    let yes = message(&t("install.autostart"), MB_YESNO | MB_ICONQUESTION) == IDYES;
    crate::admin::refresh_task();
    if !protected_other && (yes || crate::admin::autostart_enabled()) {
        let as_admin = crate::config::Config::load_readonly().run_as_admin;
        let ok = crate::admin::set_autostart(yes, as_admin, Some(&installed), windows::Win32::Foundation::HWND::default());
        // the UAC prompt declined: it starts with Windows all the same, without the rights, and
        // the option goes off as in the settings, or Windows would ask at every sign-in
        if yes && !ok && (!crate::admin::task_present() || crate::admin::task_starts_other(&installed)) {
            crate::util::set_run_entry(Some(&installed), true);
            let mut c = crate::config::Config::load();
            c.run_as_admin = false;
            c.save();
            crate::log!("install: no administrator rights given, the option is off");
        }
        // "no", and the prompt to remove the logon task declined
        if !yes && crate::admin::task_present() {
            message(&t("install.task_stays"), MB_OK | MB_ICONWARNING);
        }
    }
    // started in its own folder: it must not keep the unpacked download folder in use (through
    // the logon task when it starts this copy: already elevated, no second prompt)
    start_again(&installed, &dir);
    message(&tf("install.done", &[("dir", &dir.display().to_string())]), MB_OK | MB_ICONINFORMATION);
    true
}

/// Keeps the version in Settings > Apps current after an in-app update.
pub fn refresh_entry() {
    if !installed_here() {
        return;
    }
    let Some(version) = crate::util::reg_sz(HKEY_CURRENT_USER, UNINSTALL_KEY, "DisplayVersion") else { return };
    if version != crate::util::VERSION {
        set_sz("DisplayVersion", crate::util::VERSION);
        set_details();
        refresh_shortcut();
        // Explorer would show a cached old icon until the next sign-in
        unsafe { SHChangeNotify(SHCNE_ASSOCCHANGED, SHCNF_IDLIST, None, None) };
        crate::log!("Apps entry: version {}", crate::util::VERSION);
    }
}

/// Shortcut and Apps entry for an old Windows Stats folder that updated itself in place.
pub fn adopt(dir: &Path) {
    fn size_of(dir: &Path) -> u64 {
        std::fs::read_dir(dir)
            .map(|rd| rd.flatten().map(|e| if e.path().is_dir() { size_of(&e.path()) } else { e.metadata().map(|m| m.len()).unwrap_or(0) }).sum())
            .unwrap_or(0)
    }
    register(dir, size_of(dir));
}

/// Publisher and links in the Apps entry.
fn set_details() {
    use crate::update::PROJECT_PAGE;
    set_sz("Publisher", PUBLISHER);
    set_sz("URLInfoAbout", PROJECT_PAGE);
    set_sz("HelpLink", &format!("{PROJECT_PAGE}/issues"));
    set_sz("URLUpdateInfo", &format!("{PROJECT_PAGE}/releases"));
    // an older version wrote an untranslated key here
    crate::util::delete_reg_value(UNINSTALL_KEY, "Comments");
}

/// The Start menu shortcut and the Settings > Apps entry for the copy in `dir`.
fn register(dir: &Path, size: u64) -> PathBuf {
    let installed = dir.join(crate::util::EXE);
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
    let other = crate::util::run_entry_target().map(PathBuf::from).filter(|p| autostart_of_other(p, &installed_dir()));
    // the Run entry, and the logon task of the administrator option (Windows asks once)
    crate::admin::refresh_task();
    // the logon task of another copy in Program Files is that copy's, not this one's
    let keep_task = std::env::current_exe().is_ok_and(|exe| crate::admin::task_starts_protected_other(&exe));
    if keep_task {
        crate::util::set_run_entry(None, false);
    } else {
        crate::admin::set_autostart(false, crate::config::Config::load_readonly().run_as_admin, None, windows::Win32::Foundation::HWND::default());
    }
    if let Some(exe) = other {
        crate::log!("uninstall: {} keeps starting with Windows", exe.display());
        crate::util::set_run_entry(Some(&exe), true);
    }
    // prompt declined: the task would start whatever is put at this path later, elevated
    if !keep_task && crate::admin::task_present() {
        crate::log!("uninstall: the logon task GimboStats is still there");
        if !quiet {
            message(&t("install.task_left"), MB_OK | MB_ICONWARNING);
        }
    }
    // the folder before the Apps entry that names it goes
    let dir = installed_dir();
    let _ = std::fs::remove_file(shortcut_path());
    crate::util::delete_reg_tree(UNINSTALL_KEY);
    // the app id of the Windows notifications
    crate::winnotify::unregister();
    // the sensor helper a portable copy unpacked (it does so again when it is used on)
    if let Some(l) = std::env::var_os("LOCALAPPDATA").filter(|_| !crate::admin::is_elevated()) {
        let _ = std::fs::remove_dir_all(PathBuf::from(l).join("GimboStats"));
    }
    // logged before: the log lives in the settings folder and would bring it back
    crate::log!("uninstalled");
    if !quiet && message(&t("install.remove_settings"), MB_YESNO | MB_ICONQUESTION) == IDYES {
        remove_settings(&crate::util::config_dir(), std::env::var_os("GIMBO_STATS_HOME").is_some());
    }
    if !quiet {
        message(&t("install.removed"), MB_OK | MB_ICONINFORMATION);
    }
    // the running executable cannot delete its own folder: a hidden PowerShell does it afterwards
    if dir.exists() {
        use std::os::windows::process::CommandExt;
        let script = format!(
            "Wait-Process -Id {} -Timeout 60 -ErrorAction SilentlyContinue; Remove-Item -LiteralPath '{}' -Recurse -Force -ErrorAction SilentlyContinue",
            std::process::id(),
            ps_quote(&dir.display().to_string())
        );
        let ps = crate::admin::system_exe(r"WindowsPowerShell\v1.0\powershell.exe");
        let _ = crate::sensorhost::dotnet_command(&ps)
            .args(["-NoProfile", "-NonInteractive", "-WindowStyle", "Hidden", "-Command", &script])
            .current_dir(std::env::temp_dir())
            .creation_flags(crate::util::CREATE_NO_WINDOW)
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


/// Start the copy again: through the logon task when it starts this copy (elevated without a
/// prompt), else directly; never with this process's rights (setup run as administrator: the
/// copy in the user's folder must not run elevated without the option), Explorer starts it then.
fn start_again(exe: &Path, dir: &Path) {
    if crate::admin::task_starts(exe) && crate::admin::run_task() {
        return;
    }
    if crate::open_unelevated(&exe.to_string_lossy()) {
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

#[cfg(test)]
mod redirect_tests {
    #[test]
    fn an_installation_gets_the_program_and_all_it_carries() {
        let d = std::env::temp_dir().join(format!("gs-install-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).unwrap();
        let exe = d.join("downloaded.exe");
        std::fs::write(&exe, "program").unwrap();
        let to = d.join("app");
        super::copy_files(&exe, &to).unwrap();
        assert_eq!(std::fs::read_to_string(to.join(crate::util::EXE)).unwrap(), "program");
        // (scripts/build.ps1 tests with the helper inside, cargo alone without)
        for (name, data) in crate::pack::FILES {
            assert!(std::fs::read(to.join(name)).is_ok_and(|f| f == *data), "{name}");
        }
        let _ = std::fs::remove_dir_all(&d);
    }

    #[test]
    fn a_program_that_cannot_be_copied_leaves_the_old_one() {
        let d = std::env::temp_dir().join(format!("gs-program-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).unwrap();
        let (from, to) = (d.join("new.exe"), d.join(crate::util::EXE));
        std::fs::write(&to, "old").unwrap();
        let names = || std::fs::read_dir(&d).unwrap().flatten().map(|e| e.file_name().to_string_lossy().into_owned()).collect::<Vec<_>>();
        // the copy breaks off while reading (a locked file): the target is open for writing by then
        std::fs::write(&from, "program").unwrap();
        let held = std::fs::File::open(&from).unwrap();
        held.lock().unwrap();
        assert!(super::put_program(&from, &to).is_err());
        assert_eq!(std::fs::read_to_string(&to).unwrap(), "old");
        drop(held);
        std::fs::remove_file(&from).unwrap();
        // nothing to read there
        assert!(super::put_program(&from, &to).is_err());
        assert_eq!(std::fs::read_to_string(&to).unwrap(), "old");
        assert_eq!(names(), [crate::util::EXE]);
        std::fs::write(&from, "program").unwrap();
        assert_eq!(super::put_program(&from, &to).unwrap(), 7);
        assert_eq!(std::fs::read_to_string(&to).unwrap(), "program");
        assert_eq!(names().len(), 2);
        let _ = std::fs::remove_dir_all(&d);
    }

    #[test]
    fn only_our_files_leave_a_folder_the_user_chose() {
        let d = std::env::temp_dir().join(format!("gs-settings-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(d.join("sensors")).unwrap();
        let foreign = ["Brief.docx", "config.json", "config-alt.bak", "config-2.bak", "config-2025-server.bak", "LICENSE.txt", "sensors/plan.txt", "alerts-alt.csv", "temperatures-2025.csv"];
        let ours = ["config.toml", "config.toml.bad", "config-20261227-101500.bak", "traffic.csv", "traffic.csv.bak", "alerts.csv", "temperatures.csv", "temperatures.csv.bak", "GimboStats.log", "GimboStats.log.old", "notify-icon-v3.png", "sensors.log", "GimboStats.Sensors.drive0.suspect", "GimboStats.Sensors.opening"];
        for f in foreign.iter().chain(&ours) {
            std::fs::write(d.join(f), "x").unwrap();
        }
        super::remove_settings(&d, true);
        for f in foreign {
            assert!(d.join(f).exists(), "{f}");
        }
        for f in ours {
            assert!(!d.join(f).exists(), "{f}");
        }
        // the own folder goes with everything
        super::remove_settings(&d, false);
        assert!(!d.exists());
    }

    #[test]
    fn a_portable_copy_keeps_its_autostart() {
        let d = std::env::temp_dir().join(format!("gs-autostart-{}", std::process::id()));
        std::fs::create_dir_all(d.join("Tools")).unwrap();
        let exe = d.join("Tools").join(crate::util::EXE);
        assert!(!super::autostart_of_other(&exe, &d.join("App")), "gone");
        std::fs::write(&exe, "x").unwrap();
        assert!(super::autostart_of_other(&exe, &d.join("App")));
        assert!(!super::autostart_of_other(&exe, &d.join("tools")));
        let _ = std::fs::remove_dir_all(&d);
    }

    #[test]
    fn a_folder_is_the_same_in_any_case() {
        use std::path::Path;
        assert!(super::same_dir(Path::new(r"C:\Users\a\AppData\Local\programs\gimbo stats\"), Path::new(r"C:\Users\a\AppData\Local\Programs\Gimbo Stats")));
        assert!(!super::same_dir(Path::new(r"C:\Programs\Gimbo Stats 2"), Path::new(r"C:\Programs\Gimbo Stats")));
    }

    #[test]
    fn a_junction_on_the_way_is_seen() {
        let base = std::env::temp_dir().join(format!("gs-junction-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&base);
        std::fs::create_dir_all(base.join("real")).unwrap();
        assert!(!super::redirected(&base.join("real").join("x.lnk")));
        let ok = std::process::Command::new("cmd").args(["/c", "mklink", "/J"]).arg(base.join("via")).arg(base.join("real")).output().is_ok_and(|o| o.status.success());
        if ok {
            assert!(super::redirected(&base.join("via").join("x.lnk")));
            // an installation: below the base only, and what lies in it
            assert_eq!(super::link_within(&base, &base.join("via").join("app")), Some(base.join("via")));
            assert_eq!(super::link_within(&base.join("via"), &base.join("via").join("app")), None);
            assert_eq!(super::link_within(&base.join("real"), &base.join("real")), None);
            std::fs::create_dir_all(base.join("app")).unwrap();
            let sensors = base.join("app").join("sensors");
            assert!(std::process::Command::new("cmd").args(["/c", "mklink", "/J"]).arg(&sensors).arg(base.join("real")).output().is_ok_and(|o| o.status.success()));
            assert_eq!(super::link_within(&base, &base.join("app")), Some(sensors.clone()));
            let _ = std::fs::remove_dir(&sensors);
        }
        let _ = std::fs::remove_dir(base.join("via"));
        let _ = std::fs::remove_dir_all(&base);
    }
}
