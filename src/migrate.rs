//! Moving over from Windows Stats (the name until 2.3.5): the first start of Gimbo Stats takes
//! what the old name left behind, so an update keeps the settings, the traffic statistics and
//! starting with Windows:
//!
//! * a running Windows Stats is asked to close (both would show a strip otherwise);
//! * `%APPDATA%\WindowsStats` becomes `%APPDATA%\GimboStats` (its log files are renamed too);
//! * the HKCU Run value "WindowsStats" becomes "GimboStats" for this copy;
//! * the logon task "WindowsStats" of the administrator option becomes "GimboStats" (needs the
//!   rights: done by the copy that runs elevated);
//! * `WindowsStats.exe` and the old sensor helper next to this copy are deleted (a ZIP unpacked
//!   over the old folder);
//! * installing (`--install`) also removes the old installation: its folder under
//!   `%LOCALAPPDATA%\Programs\Windows Stats`, the Start menu shortcut and the Apps entry.
//!
//! The in-app update of Windows Stats 2.x looks for `WindowsStats-<v>-x64.zip` in the newest
//! release (GitHub forwards the old repository name). The releases 3.0.2 to 3.0.5 therefore also
//! carried that "bridge" package (no longer built: a 2.x now moves over with the installer, whose
//! `--install` replaces the old installation as above): the Gimbo Stats files plus a copy of `GimboStats.exe` named
//! `WindowsStats.exe`, which is what the old version swaps in and restarts. Started under the old
//! name, the program hands over to `GimboStats.exe` next to it (`bridge`), which waits for it to
//! end and then takes everything over as above, deleting `WindowsStats.exe`.
//!
//! Nothing here runs for a separate settings home (`GIMBO_STATS_HOME`, tests): it must never
//! touch the real installation.

use std::path::{Path, PathBuf};

use crate::util::{pcwstr, wide};
use windows::Win32::Foundation::{ERROR_SUCCESS, LPARAM, WPARAM};
use windows::Win32::System::Registry::{RegDeleteKeyValueW, RegDeleteTreeW, RegGetValueW, HKEY_CURRENT_USER, RRF_RT_REG_SZ};
use windows::Win32::UI::WindowsAndMessaging::{FindWindowW, PostMessageW, WM_CLOSE};

/// The old names.
const OLD_DIR: &str = "WindowsStats";
const OLD_EXE: &str = "WindowsStats.exe";
const OLD_HELPER: &str = "WindowsStats.Sensors.exe";
const OLD_CLASS: &str = "WindowsStatsHidden";
const OLD_TITLE: &str = "Windows Stats";
const OLD_RUN_VALUE: &str = "WindowsStats";
const OLD_TASK: &str = "WindowsStats";
const OLD_UNINSTALL_KEY: &str = r"Software\Microsoft\Windows\CurrentVersion\Uninstall\WindowsStats";
const RUN_KEY: &str = r"Software\Microsoft\Windows\CurrentVersion\Run";

/// The program file name since 3.0.0.
const NEW_EXE: &str = "GimboStats.exe";

/// Started as `WindowsStats.exe` (the bridge package of an update from 2.x): start
/// `GimboStats.exe` from the same folder with the same arguments and end. True when it was
/// started (the caller ends at once); false runs on under the old name (no `GimboStats.exe`
/// next to it, or it could not be started).
pub fn bridge(args: &[String]) -> bool {
    let Ok(exe) = std::env::current_exe() else { return false };
    if !is_old_name(&exe) {
        return false;
    }
    let new = exe.with_file_name(NEW_EXE);
    if !new.exists() {
        return false;
    }
    use std::os::windows::process::CommandExt;
    let mut cmd = std::process::Command::new(&new);
    // the new one waits until this process is gone, so it can delete WindowsStats.exe
    cmd.args(args).arg("--wait-pid").arg(std::process::id().to_string());
    if let Some(home) = std::env::var_os("GIMBO_STATS_HOME") {
        cmd.arg("--home").arg(home);
    }
    if let Some(dir) = new.parent() {
        cmd.current_dir(dir);
    }
    const DETACHED_PROCESS: u32 = 0x0000_0008;
    match cmd.creation_flags(DETACHED_PROCESS).spawn() {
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
pub fn move_settings() -> bool {
    if !real_home() {
        return false;
    }
    let new = crate::util::config_dir();
    let Some(old) = new.parent().map(|p| p.join(OLD_DIR)) else { return false };
    move_settings_in(&old, &new)
}

fn move_settings_in(old: &Path, new: &Path) -> bool {
    if new.exists() || !old.is_dir() {
        return false;
    }
    if std::fs::rename(old, new).is_err() {
        // copied next to it first and renamed when complete: a copy that broke off half-way
        // must not count as moved (the next start tries again)
        let part = new.with_extension("moving");
        let _ = std::fs::remove_dir_all(&part);
        if copy_dir(old, &part).is_err() || std::fs::rename(&part, new).is_err() {
            let _ = std::fs::remove_dir_all(&part);
            return false;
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

fn copy_dir(from: &Path, to: &Path) -> std::io::Result<()> {
    std::fs::create_dir_all(to)?;
    for e in std::fs::read_dir(from)? {
        let e = e?;
        let dst = to.join(e.file_name());
        if e.file_type()?.is_dir() {
            copy_dir(&e.path(), &dst)?;
        } else {
            std::fs::copy(e.path(), &dst)?;
        }
    }
    Ok(())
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
        // a copy adopted in the old folder starts with Windows from there: from the new one now,
        // before that folder goes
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
    let k = wide(RUN_KEY);
    let v = wide(OLD_RUN_VALUE);
    let mut buf = [0u16; 1024];
    let mut size = (buf.len() * 2) as u32;
    let had = unsafe { RegGetValueW(HKEY_CURRENT_USER, pcwstr(&k), pcwstr(&v), RRF_RT_REG_SZ, None, Some(buf.as_mut_ptr() as *mut _), Some(&mut size)) } == ERROR_SUCCESS;
    if !had {
        return;
    }
    unsafe {
        let _ = RegDeleteKeyValueW(HKEY_CURRENT_USER, pcwstr(&k), pcwstr(&v));
    }
    // with the administrator option, the logon task starts the app instead (moved by the
    // elevated copy); a Run value would start a second, unelevated one
    let admin = crate::config::Config::load_readonly().run_as_admin;
    if !admin && !crate::util::run_entry_exists() {
        crate::util::set_run_entry(exe, true);
    }
    crate::log!("moving over: start with Windows now through the value \"GimboStats\"");
}

/// The logon task "WindowsStats" → "GimboStats" for this copy (with administrator rights).
fn move_task() {
    if !crate::admin::task_exists(OLD_TASK) {
        return;
    }
    let exe = std::env::current_exe().ok();
    let created = exe.as_deref().is_some_and(crate::admin::create_task_for);
    if created && crate::admin::delete_task_named(OLD_TASK) {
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
}

/// This copy runs in the old default installation (`%LOCALAPPDATA%\Programs\Windows Stats`): a
/// Windows Stats 2.x that updated itself to Gimbo Stats there. Its Start menu shortcut and Apps
/// entry point at WindowsStats.exe, which is gone now: Gimbo Stats' own take their place.
fn adopt_old_install() {
    let Some(here) = std::env::current_exe().ok().and_then(|e| e.parent().map(Path::to_path_buf)) else { return };
    let Some(base) = std::env::var_os("LOCALAPPDATA").map(PathBuf::from) else { return };
    if here != base.join("Programs").join("Windows Stats") {
        return;
    }
    let old_lnk = std::env::var_os("APPDATA").map(|a| PathBuf::from(a).join(r"Microsoft\Windows\Start Menu\Programs\Windows Stats.lnk"));
    let had_entry = crate::install::reg_text(OLD_UNINSTALL_KEY, "UninstallString").is_some();
    let had_lnk = old_lnk.as_ref().is_some_and(|l| l.exists());
    if !had_entry && !had_lnk {
        return;
    }
    crate::install::adopt(&here);
    if let Some(l) = old_lnk {
        let _ = std::fs::remove_file(l);
    }
    let k = wide(OLD_UNINSTALL_KEY);
    unsafe {
        let _ = RegDeleteTreeW(HKEY_CURRENT_USER, pcwstr(&k));
    }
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
    let k = wide(OLD_UNINSTALL_KEY);
    unsafe {
        let _ = RegDeleteTreeW(HKEY_CURRENT_USER, pcwstr(&k));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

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
        assert!(move_settings_in(&old, &new));
        assert!(!old.exists());
        assert_eq!(std::fs::read_to_string(new.join("config.toml")).unwrap(), "theme = \"dark\"\n");
        assert_eq!(std::fs::read_to_string(new.join("GimboStats.log")).unwrap(), "old log");
        // a second start: the new folder is there, nothing happens
        std::fs::create_dir_all(&old).unwrap();
        std::fs::write(old.join("config.toml"), "theme = \"light\"\n").unwrap();
        assert!(!move_settings_in(&old, &new));
        assert_eq!(std::fs::read_to_string(new.join("config.toml")).unwrap(), "theme = \"dark\"\n");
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
