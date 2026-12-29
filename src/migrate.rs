//! Moving over from the old name Windows Stats, so an update keeps settings, traffic statistics
//! and starting with Windows: a running Windows Stats is closed (both would show a strip), its
//! settings folder, Run value and logon task (by the elevated copy) are renamed, its program
//! files here deleted; `--install` also removes the old installation. Started as
//! `WindowsStats.exe` (what the old in-app update swaps in), the program hands over to
//! `GimboStats.exe` (`bridge`). Never runs for a separate settings home (`GIMBO_STATS_HOME`,
//! tests): it must not touch the real installation.

use std::path::{Path, PathBuf};

use crate::util::{pcwstr, wide};
use windows::Win32::Foundation::{LPARAM, WPARAM};
use windows::Win32::System::Registry::HKEY_CURRENT_USER;
use windows::Win32::UI::WindowsAndMessaging::{FindWindowW, PostMessageW, WM_CLOSE};

const OLD_DIR: &str = "WindowsStats";
pub const OLD_EXE: &str = "WindowsStats.exe";
const OLD_HELPER: &str = "WindowsStats.Sensors.exe";
const OLD_CLASS: &str = "WindowsStatsHidden";
const OLD_TITLE: &str = "Windows Stats";
const OLD_RUN_VALUE: &str = "WindowsStats";
const OLD_TASK: &str = "WindowsStats";
const OLD_UNINSTALL_KEY: &str = r"Software\Microsoft\Windows\CurrentVersion\Uninstall\WindowsStats";
use crate::util::RUN_KEY;

use crate::util::EXE as NEW_EXE;

/// Started as `WindowsStats.exe`: start `GimboStats.exe` next to it with the same arguments.
/// True when started (the caller ends at once); false runs on under the old name.
pub fn bridge(args: &[String]) -> bool {
    let Ok(exe) = std::env::current_exe() else { return false };
    if !is_old_name(&exe) {
        return false;
    }
    let new = exe.with_file_name(NEW_EXE);
    if !new.exists() {
        return false;
    }
    // the new one waits until this process is gone, so it can delete WindowsStats.exe
    match crate::util::spawn_after_me(&new, args) {
        Ok(_) => true,
        Err(e) => {
            crate::log!("moving over: {NEW_EXE} not started: {e}");
            false
        }
    }
}

fn is_old_name(exe: &Path) -> bool {
    exe.file_name().is_some_and(|n| n.to_string_lossy().eq_ignore_ascii_case(OLD_EXE))
}

fn real_home() -> bool {
    std::env::var_os("GIMBO_STATS_HOME").is_none()
}

/// Everything a normal start does: before the settings are loaded (and before anything is
/// logged, which would create the new settings folder first).
pub fn at_start() {
    if !real_home() {
        return;
    }
    let closed = close_old_instance();
    let moved = move_settings();
    if closed {
        crate::log!("moving over: Windows Stats was running and was closed");
    }
    if moved {
        crate::log!("moving over: settings moved from %APPDATA%\\{OLD_DIR}");
    }
    move_run_value(None);
    remove_old_files_here();
    adopt_old_install();
    // the logon task needs administrator rights and a process (schtasks): on a thread
    if crate::admin::is_elevated() {
        let _ = std::thread::Builder::new().name("move-task".into()).spawn(move_task);
    }
}

/// Ask a running Windows Stats to close, as its `--quit` would, and wait until it has (at most
/// 10 s). True when one was running.
fn close_old_instance() -> bool {
    let cls = wide(OLD_CLASS);
    let title = wide(OLD_TITLE);
    let find = || unsafe { FindWindowW(pcwstr(&cls), pcwstr(&title)).ok().filter(|h| !h.0.is_null()) };
    let Some(h) = find() else { return false };
    unsafe {
        let _ = PostMessageW(h, WM_CLOSE, WPARAM(0), LPARAM(0));
    }
    let t0 = std::time::Instant::now();
    while find().is_some() && t0.elapsed() < std::time::Duration::from_secs(10) {
        std::thread::sleep(std::time::Duration::from_millis(100));
    }
    // its files (log, statistics) are closed a moment after the window
    std::thread::sleep(std::time::Duration::from_millis(300));
    true
}

/// `%APPDATA%\WindowsStats` → `%APPDATA%\GimboStats`, when only the old one exists. Renamed in
/// one step; if that fails (a file still open), copied, and the old folder stays. True when moved.
/// Has to work at the first start: the new folder is there afterwards, and nothing moves again.
pub fn move_settings() -> bool {
    if !real_home() {
        return false;
    }
    let _user = crate::homedir::as_user();
    let new = crate::util::config_dir();
    let Some(old) = new.parent().map(|p| p.join(OLD_DIR)) else { return false };
    move_settings_in(&old, &new, crate::admin::is_elevated())
}

/// `elevated`: the folders belong to the user, who could swap in a junction mid-copy and have
/// this copy write files of theirs into Program Files: only the rename, of a real folder, or
/// the settings and the statistics as text (the files it writes there anyway).
fn move_settings_in(old: &Path, new: &Path, elevated: bool) -> bool {
    if new.exists() || !old.is_dir() {
        return false;
    }
    if elevated && crate::install::redirected(old) || std::fs::rename(old, new).is_err() {
        if elevated {
            return take_over_texts(old, new);
        }
        // copied next to it first and renamed when complete: a copy that broke off half-way
        // must not count as moved (a file held for long: at least the settings and statistics)
        let part = new.with_extension("moving");
        let _ = std::fs::remove_dir_all(&part);
        if crate::install::copy_dir(old, &part).is_err() || std::fs::rename(&part, new).is_err() {
            let _ = std::fs::remove_dir_all(&part);
            return take_over_texts(old, new);
        }
    }
    for (from, to) in [
        ("WindowsStats.log", "GimboStats.log"),
        ("WindowsStats.log.old", "GimboStats.log.old"),
    ] {
        let (from, to) = (new.join(from), new.join(to));
        if from.exists() && !to.exists() {
            let _ = std::fs::rename(&from, &to);
        }
    }
    true
}

/// The settings and the statistics alone, when they are what they are called (nothing else is
/// read from the old folder and passed on). True when one was taken over.
fn take_over_texts(old: &Path, new: &Path) -> bool {
    type IsOurs = fn(&str) -> bool;
    let files: [(&str, IsOurs); 2] = [("traffic.csv", |s| s.lines().any(|l| l.trim() == "v,1")), ("config.toml", crate::config::Config::is_ours)];
    let mut any = false;
    for (name, ours) in files {
        // held by a scanner or a backup: up to 10 s, as there is no second time (the new folder
        // is there afterwards)
        for i in 0..50 {
            match crate::config::read_text(&old.join(name)) {
                Ok(s) => {
                    if ours(&s) {
                        any |= std::fs::create_dir_all(new).and_then(|()| std::fs::write(new.join(name), s)).is_ok();
                    }
                    break;
                }
                Err(e) if e.kind() == std::io::ErrorKind::NotFound => break,
                Err(e) if i == 49 => crate::log!("moving over: {name} not taken over: {e}"),
                Err(_) => std::thread::sleep(std::time::Duration::from_millis(200)),
            }
        }
    }
    any
}

/// Before installing: a running Windows Stats closed and its settings moved (the installer reads
/// them). The rest follows in `installed`.
pub fn before_install() {
    if real_home() {
        close_old_instance();
        move_settings();
    }
}

/// After installing to `dir`: the old installation removed and the old Run value moved to the
/// installed copy `exe` (not to the unpacked download the installer runs from).
pub fn installed(dir: &Path, exe: &Path) {
    if real_home() {
        // a copy adopted in the old folder starts with Windows from there: switch before it goes
        if let (Some(old_dir), Some(target)) = (dir.parent().map(|b| b.join("Windows Stats")), crate::util::run_entry_target()) {
            if old_dir != dir && Path::new(&target).starts_with(&old_dir) {
                crate::util::set_run_entry(Some(exe), true);
                crate::log!("moving over: start with Windows from {}", exe.display());
            }
        }
        remove_old_install(dir);
        move_run_value(Some(exe));
    }
}

/// The old Run value: gone, and the new one (for `exe`, None: this copy) in its place, so
/// Windows keeps starting the app at sign-in.
fn move_run_value(exe: Option<&Path>) {
    if crate::util::reg_sz(HKEY_CURRENT_USER, RUN_KEY, OLD_RUN_VALUE).is_none() {
        return;
    }
    crate::util::delete_reg_value(RUN_KEY, OLD_RUN_VALUE);
    let task = || crate::admin::task_exists(OLD_TASK) || crate::admin::task_exists(&crate::admin::task_name());
    if needs_run_value(crate::util::run_entry_exists(), crate::config::Config::load_readonly().run_as_admin, task) {
        crate::util::set_run_entry(exe, true);
    }
    crate::log!("moving over: start with Windows now through the value \"GimboStats\"");
}

/// With the administrator option, the logon task starts the app instead (moved by the elevated
/// copy); a Run value would start a second, unelevated one. Without a task (its prompt was
/// always declined) the value is all there is.
fn needs_run_value(there: bool, run_as_admin: bool, task: impl Fn() -> bool) -> bool {
    !there && !(run_as_admin && task())
}

/// The logon task "WindowsStats" → "GimboStats" for this copy (with administrator rights).
fn move_task() {
    if !crate::admin::task_exists(OLD_TASK) {
        return;
    }
    let exe = std::env::current_exe().ok();
    let created = exe.as_deref().is_some_and(crate::admin::create_task);
    if created && crate::admin::delete_task(OLD_TASK) {
        crate::log!("moving over: logon task \"{OLD_TASK}\" replaced by \"{}\"", crate::admin::task_name());
        crate::util::set_run_entry(None, false);
    }
    crate::admin::refresh_task();
}

/// The old program files next to this copy (a ZIP of Gimbo Stats unpacked over a Windows Stats
/// folder). A file still in use stays; only the known names are touched.
fn remove_old_files_here() {
    let Some(dir) = std::env::current_exe().ok().and_then(|e| e.parent().map(Path::to_path_buf)) else { return };
    remove_old_files_in(&dir);
}

fn remove_old_files_in(dir: &Path) {
    let sensors = dir.join("sensors");
    let files = [
        dir.join(OLD_EXE),
        dir.join(format!("{OLD_EXE}.old")),
        sensors.join(OLD_HELPER),
        sensors.join(format!("{OLD_HELPER}.config")),
        sensors.join(format!("{OLD_HELPER}.old")),
        sensors.join(format!("{OLD_HELPER}.config.old")),
    ];
    for f in files {
        if f.exists() && std::fs::remove_file(&f).is_ok() {
            crate::log!("moving over: removed {}", f.display());
        }
    }
    // a copy started as WindowsStats.exe at sign-in: the entry follows to GimboStats.exe
    let (old, new) = (dir.join(OLD_EXE), dir.join(NEW_EXE));
    if !old.exists() && new.is_file() && crate::util::run_entry_target().is_some_and(|t| Path::new(&t) == old || t.eq_ignore_ascii_case(&old.to_string_lossy())) {
        crate::util::set_run_entry(Some(&new), true);
        crate::log!("moving over: sign-in start now {}", new.display());
    }
}

/// This copy runs in the old default installation (`%LOCALAPPDATA%\Programs\Windows Stats`),
/// updated in place: its Start menu shortcut and Apps entry point at the gone WindowsStats.exe.
fn adopt_old_install() {
    let Some(here) = std::env::current_exe().ok().and_then(|e| e.parent().map(Path::to_path_buf)) else { return };
    let Some(base) = std::env::var_os("LOCALAPPDATA").map(PathBuf::from) else { return };
    if here != base.join("Programs").join("Windows Stats") {
        return;
    }
    let old_lnk = std::env::var_os("APPDATA").map(|a| PathBuf::from(a).join(r"Microsoft\Windows\Start Menu\Programs\Windows Stats.lnk"));
    let had_entry = crate::util::reg_sz(HKEY_CURRENT_USER, OLD_UNINSTALL_KEY, "UninstallString").is_some();
    let had_lnk = old_lnk.as_ref().is_some_and(|l| l.exists());
    if !had_entry && !had_lnk {
        return;
    }
    crate::install::adopt(&here);
    if let Some(l) = old_lnk {
        let _ = std::fs::remove_file(l);
    }
    crate::util::delete_reg_tree(OLD_UNINSTALL_KEY);
    crate::log!("moving over: Start menu shortcut and Apps entry now Gimbo Stats in {}", here.display());
}

/// The old default installation (`%LOCALAPPDATA%\Programs\Windows Stats`): its folder, Start
/// menu shortcut and Apps entry. Called when Gimbo Stats is installed, which takes its place.
fn remove_old_install(new_dir: &Path) {
    let Some(base) = new_dir.parent() else { return };
    let old_dir = base.join("Windows Stats");
    // still Windows Stats, or a Windows Stats updated in place to Gimbo Stats
    if old_dir != new_dir && (old_dir.join(OLD_EXE).exists() || old_dir.join(NEW_EXE).exists()) {
        match std::fs::remove_dir_all(&old_dir) {
            Ok(()) => crate::log!("moving over: removed the old installation {}", old_dir.display()),
            Err(e) => crate::log!("moving over: old installation not removed: {e}"),
        }
    }
    if let Some(programs) = std::env::var_os("APPDATA").map(PathBuf::from) {
        let _ = std::fs::remove_file(programs.join(r"Microsoft\Windows\Start Menu\Programs\Windows Stats.lnk"));
    }
    crate::util::delete_reg_tree(OLD_UNINSTALL_KEY);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn starting_with_windows_survives_the_move() {
        assert!(needs_run_value(false, false, || true));
        assert!(!needs_run_value(false, true, || true));
        // the option is on, but no task was ever made
        assert!(needs_run_value(false, true, || false));
        assert!(!needs_run_value(true, false, || false));
    }

    #[test]
    fn only_the_old_file_name_is_a_bridge() {
        assert!(is_old_name(Path::new(r"C:\Program Files\Windows Stats\WindowsStats.exe")));
        assert!(is_old_name(Path::new(r"C:\x\windowsstats.EXE")));
        assert!(!is_old_name(Path::new(r"C:\x\GimboStats.exe")));
        assert!(!is_old_name(Path::new(r"C:\WindowsStats.exe\GimboStats.exe")));
    }

    #[test]
    fn settings_move_once_with_their_logs() {
        let base = std::env::temp_dir().join(format!("gs-move-test-{}", std::process::id()));
        let (old, new) = (base.join("WindowsStats"), base.join("GimboStats"));
        std::fs::create_dir_all(&old).unwrap();
        std::fs::write(old.join("config.toml"), "theme = \"dark\"\n").unwrap();
        std::fs::write(old.join("WindowsStats.log"), "old log").unwrap();
        assert!(move_settings_in(&old, &new, false));
        assert!(!old.exists());
        assert_eq!(std::fs::read_to_string(new.join("config.toml")).unwrap(), "theme = \"dark\"\n");
        assert_eq!(std::fs::read_to_string(new.join("GimboStats.log")).unwrap(), "old log");
        // a second start: the new folder is there, nothing happens
        std::fs::create_dir_all(&old).unwrap();
        std::fs::write(old.join("config.toml"), "theme = \"light\"\n").unwrap();
        assert!(!move_settings_in(&old, &new, false));
        assert_eq!(std::fs::read_to_string(new.join("config.toml")).unwrap(), "theme = \"dark\"\n");
        let _ = std::fs::remove_dir_all(&base);
    }

    #[test]
    fn with_rights_a_folder_in_use_gives_only_settings_and_statistics() {
        let base = std::env::temp_dir().join(format!("gs-move-elevated-{}", std::process::id()));
        let (old, new) = (base.join("WindowsStats"), base.join("GimboStats"));
        std::fs::create_dir_all(&old).unwrap();
        std::fs::write(old.join("config.toml"), "widgets = [\"cpu_bars\"]\n").unwrap();
        std::fs::write(old.join("traffic.csv"), "v,1\n").unwrap();
        std::fs::write(old.join("x.dll"), "x").unwrap();
        // an open file keeps the folder from being renamed
        let held = std::fs::File::open(old.join("x.dll")).unwrap();
        assert!(move_settings_in(&old, &new, true));
        drop(held);
        assert_eq!(std::fs::read_to_string(new.join("config.toml")).unwrap(), "widgets = [\"cpu_bars\"]\n");
        assert_eq!(std::fs::read_to_string(new.join("traffic.csv")).unwrap(), "v,1\n");
        assert!(!new.join("x.dll").exists() && old.join("x.dll").exists());
        // without rights: a file held for long stops the copy, not the settings
        std::fs::remove_dir_all(&new).unwrap();
        let held = std::os::windows::fs::OpenOptionsExt::share_mode(std::fs::OpenOptions::new().read(true), 0).open(old.join("x.dll")).unwrap();
        assert!(move_settings_in(&old, &new, false));
        drop(held);
        assert!(new.join("config.toml").exists() && new.join("traffic.csv").exists() && !new.join("x.dll").exists());
        // free: renamed as a whole; a file of another kind is not passed on
        std::fs::remove_dir_all(&new).unwrap();
        assert!(move_settings_in(&old, &new, true) && !old.exists());
        std::fs::create_dir_all(&old).unwrap();
        std::fs::write(old.join("config.toml"), "secret = 1\n").unwrap();
        assert!(!take_over_texts(&old, &base.join("other")));
        let _ = std::fs::remove_dir_all(&base);
    }

    #[test]
    fn old_program_files_next_to_the_new_ones_go() {
        let dir = std::env::temp_dir().join(format!("gs-old-files-{}", std::process::id()));
        std::fs::create_dir_all(dir.join("sensors")).unwrap();
        for f in ["WindowsStats.exe", "GimboStats.exe", r"sensors\WindowsStats.Sensors.exe", r"sensors\LibreHardwareMonitorLib.dll"] {
            std::fs::write(dir.join(f), "x").unwrap();
        }
        remove_old_files_in(&dir);
        assert!(!dir.join("WindowsStats.exe").exists());
        assert!(!dir.join(r"sensors\WindowsStats.Sensors.exe").exists());
        assert!(dir.join("GimboStats.exe").exists());
        assert!(dir.join(r"sensors\LibreHardwareMonitorLib.dll").exists());
        let _ = std::fs::remove_dir_all(&dir);
    }
}
