//! Update from the GitHub releases, on a click or once a day. The sensor helper downloads and
//! checks the SHA-256 GitHub publishes; this module swaps the files (the running program is
//! renamed to `*.old` first, which Windows allows) and restarts. The next start cleans up.

use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicIsize, Ordering};
use std::sync::Mutex;
use windows::Win32::Foundation::{HWND, LPARAM, WPARAM};
use windows::Win32::UI::WindowsAndMessaging::PostMessageW;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Step {
    Stopping,
    Download,
    Verify,
    Install,
    Restart,
}

#[derive(Clone, Debug, PartialEq)]
pub enum State {
    Idle,
    Checking,
    /// this is the newest version
    Current,
    Available(Release),
    Busy(Step),
    /// error code of the helper: net, hash, access, other
    Failed(String),
}

#[derive(Clone, Debug, PartialEq)]
pub struct Release {
    pub version: String,
    url: String,
    sha256: String,
    /// the release on GitHub (what is new)
    pub page: String,
    /// its release notes (the highlights shown in the settings)
    pub notes: String,
}

static STATE: Mutex<State> = Mutex::new(State::Idle);
/// the settings window, repainted when the state changes
static WINDOW: AtomicIsize = AtomicIsize::new(0);
/// the app's hidden window: told to restart once the files are in place
static MAIN: AtomicIsize = AtomicIsize::new(0);
/// an automatic check found a version: the app installs it (or says so) when it suits
pub static FOUND_AUTO: AtomicBool = AtomicBool::new(false);
/// A check itself failed (no network yet), not an install: the daily check is due again sooner
/// (taken by the app's tick).
pub static CHECK_FAILED: AtomicBool = AtomicBool::new(false);

pub const PROJECT_PAGE: &str = "https://github.com/Hiarni/Gimbo-Stats";

/// Posted to the hidden window when the new version is in place.
pub const WM_APP_UPDATE_RESTART: u32 = windows::Win32::UI::WindowsAndMessaging::WM_APP + 9;

pub fn state() -> State {
    STATE.lock().map(|s| s.clone()).unwrap_or(State::Idle)
}

pub fn busy() -> bool {
    matches!(state(), State::Checking | State::Busy(_))
}

/// Files are being replaced right now (the other updater waits for it: both touch sensors\).
pub fn installing() -> bool {
    matches!(state(), State::Busy(_))
}

pub fn set_window(hwnd: HWND) {
    WINDOW.store(hwnd.0 as isize, Ordering::Relaxed);
}

pub fn set_main(hwnd: HWND) {
    MAIN.store(hwnd.0 as isize, Ordering::Relaxed);
}

fn set(s: State) {
    if let Ok(mut g) = STATE.lock() {
        *g = s;
    }
    let h = WINDOW.load(Ordering::Relaxed);
    if h != 0 {
        unsafe {
            let _ = windows::Win32::Graphics::Gdi::InvalidateRect(HWND(h as _), None, false);
        }
    }
}

/// The folder of the running program.
fn install_dir() -> Option<PathBuf> {
    std::env::current_exe().ok()?.parent().map(Path::to_path_buf)
}

/// Ask GitHub for the newest release; `auto`: from the daily check (the app decides what next).
pub fn check(auto: bool) {
    // without .NET 4.8 the helper would only bring up Windows' offer to download it, daily
    if busy() {
        return;
    }
    let missing = if crate::sensorhost::helper_path().is_none() {
        Some("helper")
    } else if !crate::sensorhost::dotnet48() {
        Some("dotnet")
    } else {
        None
    };
    if let Some(code) = missing {
        // asked for in the settings: say why nothing happens (the daily check stays quiet)
        if !auto {
            set(State::Failed(code.into()));
        }
        return;
    }
    set(State::Checking);
    spawn(move || {
        let mut found = None;
        let mut error = None;
        crate::lhm::run_helper(&["--app-check"], |parts| match parts {
            ["L", version, url, sha, page, ..] => {
                found = Some(Release { version: version.to_string(), url: url.to_string(), sha256: sha.to_string(), page: page.to_string(), notes: String::new() });
            }
            ["N", line @ ..] => {
                if let Some(r) = found.as_mut() {
                    r.notes.push_str(&line.join(" "));
                    r.notes.push('\n');
                }
            }
            ["ERR", code, rest @ ..] => {
                crate::log!("update check failed: {code} {}", rest.join(" "));
                error = Some(code.to_string());
            }
            _ => {}
        });
        CHECK_FAILED.store(error.is_some() || found.is_none(), Ordering::SeqCst);
        match (error, found) {
            (Some(code), _) => set(State::Failed(code)),
            (None, Some(r)) if crate::lhm::newer(&r.version, crate::util::VERSION) => {
                crate::log!("update: version {} available", r.version);
                set(State::Available(r));
                if auto {
                    FOUND_AUTO.store(true, Ordering::SeqCst);
                }
            }
            (None, Some(_)) => set(State::Current),
            (None, None) => set(State::Failed("other".into())),
        }
    });
}

/// Download, check and install the version the last check found, then restart.
pub fn install() {
    let State::Available(rel) = state() else { return };
    if crate::lhm::installing() {
        return;
    }
    let Some(dir) = install_dir() else { return };
    if swap_marker(&dir).exists() {
        // an unfinished swap is finished at the next start: a new one would leave a mix of two versions
        set(State::Failed("pending".into()));
        return;
    }
    set(State::Busy(Step::Stopping));
    spawn(move || {
        // the sensor helper keeps its files open: stopped for the swap
        crate::sensorhost::pause_and_wait();
        let staging = dir.join(STAGING);
        let mut result: Result<(), String> = Err("other".into());
        crate::lhm::run_helper(&["--app-download", &rel.url, &rel.sha256, &staging.to_string_lossy()], |parts| match parts {
            ["P", "download", ..] => set(State::Busy(Step::Download)),
            ["P", ..] => set(State::Busy(Step::Verify)),
            ["OK", ..] => result = Ok(()),
            ["ERR", code, rest @ ..] => {
                crate::log!("update download failed: {code} {}", rest.join(" "));
                result = Err(code.to_string());
            }
            _ => {}
        });
        if result.is_ok() {
            set(State::Busy(Step::Install));
            // a portable copy only: an installed one is GimboStats.exe, and one still running under
            // the old name hands over to GimboStats.exe at its next start
            let me = std::env::current_exe().ok().and_then(|e| e.file_name().map(|n| n.to_owned()));
            let me = me.filter(|n| !crate::install::installed_here() && !n.eq_ignore_ascii_case(crate::migrate::OLD_EXE));
            result = take_my_name(&staging, me.as_deref()).and_then(|()| swap(&staging, &dir, &rel.version)).map_err(|e| {
                crate::log!("update: installing failed: {e}");
                if e.kind() == std::io::ErrorKind::PermissionDenied { "access".to_string() } else { "other".to_string() }
            });
        }
        match result {
            Ok(()) => {
                crate::log!("update: version {} installed, restarting", rel.version);
                set(State::Busy(Step::Restart));
                let h = MAIN.load(Ordering::Relaxed);
                unsafe {
                    let _ = PostMessageW(HWND(h as _), WM_APP_UPDATE_RESTART, WPARAM(0), LPARAM(0));
                }
            }
            Err(code) => {
                // a swap that could not be undone keeps the download: the next start finishes it
                // (and the settings say so, not "the previous version stays")
                let pending = swap_marker(&dir).exists();
                if !pending {
                    let _ = std::fs::remove_dir_all(&staging);
                }
                crate::sensorhost::PAUSED.store(false, Ordering::SeqCst);
                set(State::Failed(if pending { "restart".into() } else { code }));
            }
        }
    });
}

/// Move every file of `from` to the same place under `to`, the replaced one renamed to
/// `<name>.old` first. If one fails, all go back: half an update could leave an app that cannot start.
/// A copy renamed by the user ("Stats.exe") gets the new version under its own name: else the
/// swap puts GimboStats.exe beside it and the restart starts the old one again.
fn take_my_name(staging: &Path, me: Option<&std::ffi::OsStr>) -> std::io::Result<()> {
    let new = staging.join(EXE);
    match me {
        Some(me) if !me.eq_ignore_ascii_case(EXE) && new.is_file() => std::fs::rename(new, staging.join(me)),
        _ => Ok(()),
    }
}

fn swap(from: &Path, to: &Path, version: &str) -> std::io::Result<()> {
    let marker = swap_marker(to);
    // the version being put in: a newer copy unpacked over it by hand meanwhile is not undone
    std::fs::write(&marker, version)?;
    let mut done = Vec::new();
    let result = swap_into(from, to, &mut done, !crate::install::installed_here());
    let mut back = true;
    if result.is_err() {
        for (src, dst, old) in done.into_iter().rev() {
            // back into the download, not deleted: what cannot go back is finished from there
            let ok = std::fs::rename(&dst, &src).is_ok()
                && old.is_none_or(|o| {
                    let back = std::fs::rename(&o, &dst).is_ok();
                    if !back {
                        // the old file stays away: the new one goes back, never no file at all
                        let _ = std::fs::rename(&src, &dst);
                    }
                    back
                });
            if !ok {
                crate::log!("update: {} could not be put back, finished at the next start", dst.display());
                back = false;
            }
        }
    }
    if back {
        let _ = std::fs::remove_file(&marker);
    }
    result
}

/// The installer put a newer version here: a pending in-app update is older and is dropped.
pub fn discard_pending(dir: &Path) {
    let _ = std::fs::remove_dir_all(dir.join(STAGING));
    let _ = std::fs::remove_file(swap_marker(dir));
}

/// Exists only during a swap: still there at a start, the swap was cut off and is finished then.
fn swap_marker(dir: &Path) -> PathBuf {
    dir.join(format!("{STAGING}.swapping"))
}

/// Puts the rest of a cut-off swap in place. True when `me` (the running program's file name)
/// was among it: the old version has to start the new one.
fn finish_swap(dir: &Path, me: Option<&std::ffi::OsStr>, portable: bool) -> bool {
    let marker = swap_marker(dir);
    if !marker.exists() {
        return false;
    }
    let staging = dir.join(STAGING);
    let version = std::fs::read_to_string(&marker).unwrap_or_default();
    let older = !version.trim().is_empty() && crate::lhm::newer(crate::util::VERSION, version.trim());
    if older {
        crate::log!("update: the swap to {} cut off last time is dropped, {} runs here", version.trim(), crate::util::VERSION);
        let _ = std::fs::remove_dir_all(&staging);
    }
    if older || !staging.is_dir() {
        let _ = std::fs::remove_file(&marker);
        return false;
    }
    let replaces_me = me.is_some_and(|n| staging.join(n).is_file());
    match swap_into(&staging, dir, &mut Vec::new(), portable) {
        Ok(()) => {
            crate::log!("update: the swap cut off last time is finished");
            let _ = std::fs::remove_file(&marker);
            replaces_me
        }
        Err(e) => {
            // download and marker stay: tried again at the next start
            crate::log!("update: finishing the swap cut off last time failed: {e}");
            false
        }
    }
}

/// `swap` for one folder. `portable`: the copy may sit in Downloads, so at its top level only
/// program files are replaced (a README or LICENSE.txt there may be someone else's).
fn swap_into(from: &Path, to: &Path, done: &mut Vec<(PathBuf, PathBuf, Option<PathBuf>)>, portable: bool) -> std::io::Result<()> {
    for entry in std::fs::read_dir(from)? {
        let entry = entry?;
        let src = entry.path();
        let dst = to.join(entry.file_name());
        if entry.file_type()?.is_dir() {
            std::fs::create_dir_all(&dst)?;
            swap_into(&src, &dst, done, false)?;
            continue;
        }
        if portable && !program_file(&dst) && dst.exists() {
            continue;
        }
        let old = if dst.exists() {
            // a ".old" still in use (this copy runs as one after a failed restart): one more ".old"
            let mut old = old_name(&dst);
            while std::fs::remove_file(&old).is_err() && old.exists() && old.as_os_str().len() < 400 {
                old = old_name(&old);
            }
            std::fs::rename(&dst, &old)?;
            Some(old)
        } else {
            None
        };
        if let Err(e) = std::fs::rename(&src, &dst) {
            if let Some(old) = &old {
                // a copy when it cannot move back: a program file must never be missing
                if std::fs::rename(old, &dst).is_err() {
                    let _ = std::fs::copy(old, &dst);
                }
            }
            return Err(e);
        }
        done.push((src, dst, old));
    }
    Ok(())
}

/// A file only the program has (beside a portable copy, other files may be anyone's).
fn program_file(p: &Path) -> bool {
    p.extension().and_then(|x| x.to_str()).is_some_and(|x| ["exe", "dll", "config"].iter().any(|e| x.eq_ignore_ascii_case(e)))
}

fn old_name(p: &Path) -> PathBuf {
    let mut s = p.as_os_str().to_owned();
    s.push(".old");
    PathBuf::from(s)
}

/// Start the new version (it waits until this one has ended) and say so; the caller quits.
pub fn start_new_version() -> bool {
    let Ok(exe) = std::env::current_exe() else { return false };
    match crate::util::spawn_after_me::<&str>(&exe, &[]) {
        Ok(_) => true,
        Err(e) => {
            crate::log!("update: new version not started: {e}");
            false
        }
    }
}

/// The unpacked download, next to the program (a name no other program's folder has).
const STAGING: &str = "GimboStats-update";
use crate::util::EXE;

/// Removes the leftovers of an update: the download and "x.old" next to its "x" (other files
/// beside a portable copy are never touched). True when the caller must start the new version.
pub fn cleanup() -> bool {
    let Some(dir) = install_dir() else { return false };
    let portable = !crate::install::installed_here();
    let me = std::env::current_exe().ok().and_then(|e| e.file_name().map(|n| n.to_owned()));
    let restart = finish_swap(&dir, me.as_deref(), portable);
    cleanup_in(&dir, portable, me.as_deref());
    restart
}

/// `portable`: in the program folder itself only the program files' "x.old" (beside a portable
/// copy in Downloads a "Letter.docx.old" is the user's).
fn cleanup_in(dir: &Path, portable: bool, me: Option<&std::ffi::OsStr>) {
    // a swap still to finish needs its download
    if !swap_marker(dir).exists() {
        let _ = std::fs::remove_dir_all(dir.join(STAGING));
    }
    // older versions unpacked to "update", portable copies too: only removed when it holds
    // our program
    let legacy = dir.join("update");
    if legacy.join(EXE).is_file() {
        let _ = std::fs::remove_dir_all(&legacy);
    }
    for (n, d) in [dir.to_path_buf(), dir.join("sensors"), dir.join("licenses")].into_iter().enumerate() {
        let Ok(entries) = std::fs::read_dir(&d) else { continue };
        for e in entries.flatten() {
            let p = e.path();
            // "x.old.old" (an update while this copy ran as "x.old") belongs to "x" as well
            let mut root = p.clone();
            while root.extension().is_some_and(|x| x == "old") {
                root = root.with_extension("");
            }
            // beside a portable copy "tool.exe.old" is someone else's backup
            let ours = n > 0 || !portable || root.file_name().is_some_and(|f| f.eq_ignore_ascii_case(EXE) || me.is_some_and(|m| f.eq_ignore_ascii_case(m)));
            if ours && root != p && e.file_type().is_ok_and(|t| t.is_file()) && root.is_file() {
                let _ = std::fs::remove_file(&p);
            }
        }
    }
}

/// The new version could not be started after an update was put in place: the sensors run on
/// and the settings say so, instead of "restarting" for good.
pub fn restart_failed() {
    crate::sensorhost::PAUSED.store(false, Ordering::SeqCst);
    // the new version is in place already: it runs from the next start
    set(State::Failed("restart".into()));
}

fn spawn(f: impl FnOnce() + Send + 'static) {
    if std::thread::Builder::new().name("update".into()).spawn(f).is_err() {
        set(State::Failed("other".into()));
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn cleanup_leaves_files_of_other_programs_alone() {
        let d = std::env::temp_dir().join(format!("gs-cleanup-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        let put = |rel: &str| {
            let p = d.join(rel);
            std::fs::create_dir_all(p.parent().unwrap()).unwrap();
            std::fs::write(p, "x").unwrap();
        };
        for f in ["GimboStats.exe", "GimboStats.exe.old", "GimboStats.exe.old.old", "sensors/a.dll", "sensors/a.dll.old", "update/notes.txt", "Projekt/b.ini", "Projekt/b.ini.old", "GimboStats-update/GimboStats.exe", "Brief.docx", "Brief.docx.old", "tool.exe", "tool.exe.old"] {
            put(f);
        }
        super::cleanup_in(&d, true, None);
        assert!(!d.join("GimboStats.exe.old").exists() && !d.join("GimboStats.exe.old.old").exists() && !d.join("sensors/a.dll.old").exists());
        assert!(!d.join("GimboStats-update").exists());
        // the user's "update" folder, other folders and ".old" files beside a portable copy stay
        assert!(d.join("update/notes.txt").exists() && d.join("Projekt/b.ini.old").exists() && d.join("Brief.docx.old").exists() && d.join("tool.exe.old").exists());
        put("update/GimboStats.exe");
        super::cleanup_in(&d, true, None);
        assert!(!d.join("update").exists());
        let _ = std::fs::remove_dir_all(&d);
    }

    use super::*;

    #[test]
    fn files_in_use_are_moved_aside() {
        let base = std::env::temp_dir().join(format!("ws-update-test-{}", std::process::id()));
        let (from, to) = (base.join("new"), base.join("app"));
        std::fs::create_dir_all(from.join("sensors")).unwrap();
        std::fs::create_dir_all(&to).unwrap();
        std::fs::write(from.join("a.exe"), "new").unwrap();
        std::fs::write(from.join("sensors").join("b.dll"), "new").unwrap();
        std::fs::write(to.join("a.exe"), "old").unwrap();
        // a portable copy (as in tests): a README and a LICENSE.txt beside it may be anyone's
        for f in ["README.md", "LICENSE.txt"] {
            std::fs::write(from.join(f), "new").unwrap();
            std::fs::write(to.join(f), "mine").unwrap();
        }
        // this copy running as "a.exe.old" after a failed restart: moved aside once more
        std::fs::write(to.join("a.exe.old"), "running").unwrap();
        let running = {
            use std::os::windows::fs::OpenOptionsExt;
            std::fs::OpenOptions::new().read(true).share_mode(0).open(to.join("a.exe.old")).unwrap()
        };
        swap(&from, &to, "1.0.0").unwrap();
        drop(running);
        assert_eq!(std::fs::read_to_string(to.join("a.exe.old")).unwrap(), "running");
        assert_eq!(std::fs::read_to_string(to.join("a.exe.old.old")).unwrap(), "old");
        assert_eq!(std::fs::read_to_string(to.join("README.md")).unwrap(), "mine");
        assert_eq!(std::fs::read_to_string(to.join("LICENSE.txt")).unwrap(), "mine");

        assert_eq!(std::fs::read_to_string(to.join("a.exe")).unwrap(), "new");
        assert_eq!(std::fs::read_to_string(to.join("sensors").join("b.dll")).unwrap(), "new");
        assert_eq!(old_name(&to.join("a.exe")), to.join("a.exe.old"));
        let _ = std::fs::remove_dir_all(&base);
    }

    #[test]
    fn a_failed_swap_puts_the_old_files_back() {
        let base = std::env::temp_dir().join(format!("ws-update-rollback-{}", std::process::id()));
        let (from, to) = (base.join("new"), base.join("app"));
        std::fs::create_dir_all(from.join("sub")).unwrap();
        std::fs::create_dir_all(&to).unwrap();
        std::fs::write(from.join("a.exe"), "new").unwrap();
        std::fs::write(from.join("sub").join("b.dll"), "new").unwrap();
        std::fs::write(to.join("a.exe"), "old").unwrap();
        // a file where the new version has a folder: the swap fails after a.exe
        std::fs::write(to.join("sub"), "file").unwrap();
        assert!(swap(&from, &to, "1.0.0").is_err());
        assert_eq!(std::fs::read_to_string(to.join("a.exe")).unwrap(), "old");
        assert!(!to.join("a.exe.old").exists());
        // the new file went back into the download, and nothing is left to finish
        assert_eq!(std::fs::read_to_string(from.join("a.exe")).unwrap(), "new");
        assert!(!swap_marker(&to).exists());
        let _ = std::fs::remove_dir_all(&base);
    }

    #[test]
    fn a_swap_cut_off_is_finished_at_the_next_start() {
        let d = std::env::temp_dir().join(format!("gs-finish-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        let staging = d.join(STAGING);
        std::fs::create_dir_all(staging.join("sensors")).unwrap();
        std::fs::create_dir_all(d.join("sensors")).unwrap();
        // the power went off after the first file: the program is new, the helper still old
        std::fs::write(d.join("GimboStats.exe"), "new").unwrap();
        std::fs::write(d.join("GimboStats.exe.old"), "old").unwrap();
        std::fs::write(d.join("sensors/h.exe"), "old").unwrap();
        std::fs::write(staging.join("sensors/h.exe"), "new").unwrap();
        std::fs::write(swap_marker(&d), "").unwrap();
        // the new program runs: no restart needed
        assert!(!finish_swap(&d, Some(std::ffi::OsStr::new("GimboStats.exe")), false));
        assert_eq!(std::fs::read_to_string(d.join("sensors/h.exe")).unwrap(), "new");
        assert!(!swap_marker(&d).exists());
        cleanup_in(&d, false, None);
        assert!(!staging.exists() && !d.join("sensors/h.exe.old").exists());

        // cut off before the program itself: the old one runs and has to start the new one
        std::fs::create_dir_all(&staging).unwrap();
        std::fs::write(staging.join("GimboStats.exe"), "newer").unwrap();
        std::fs::write(swap_marker(&d), "").unwrap();
        assert!(finish_swap(&d, Some(std::ffi::OsStr::new("GimboStats.exe")), false));
        assert_eq!(std::fs::read_to_string(d.join("GimboStats.exe")).unwrap(), "newer");

        // finishing fails (a file where a folder goes): download and marker stay for next time
        std::fs::create_dir_all(staging.join("sub")).unwrap();
        std::fs::write(staging.join("sub/x.dll"), "new").unwrap();
        std::fs::write(d.join("sub"), "file").unwrap();
        std::fs::write(swap_marker(&d), "").unwrap();
        assert!(!finish_swap(&d, None, false));
        cleanup_in(&d, false, None);
        assert!(swap_marker(&d).exists() && staging.join("sub/x.dll").exists());

        // a newer version unpacked over it by hand meanwhile: the old download is dropped
        std::fs::write(swap_marker(&d), "0.0.1").unwrap();
        std::fs::write(d.join("GimboStats.exe"), "by hand").unwrap();
        std::fs::write(staging.join("GimboStats.exe"), "older").unwrap();
        assert!(!finish_swap(&d, Some(std::ffi::OsStr::new("GimboStats.exe")), false));
        assert_eq!(std::fs::read_to_string(d.join("GimboStats.exe")).unwrap(), "by hand");
        assert!(!swap_marker(&d).exists() && !staging.exists());
        let _ = std::fs::remove_dir_all(&d);
    }

    #[test]
    fn a_renamed_copy_is_updated_under_its_own_name() {
        let d = std::env::temp_dir().join(format!("gs-rename-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        let staging = d.join(STAGING);
        std::fs::create_dir_all(&staging).unwrap();
        std::fs::write(d.join("Stats.exe"), "old").unwrap();
        std::fs::write(staging.join(EXE), "new").unwrap();
        let me = Some(std::ffi::OsStr::new("Stats.exe"));
        take_my_name(&staging, me).unwrap();
        swap(&staging, &d, "1.0.0").unwrap();
        assert_eq!(std::fs::read_to_string(d.join("Stats.exe")).unwrap(), "new");
        assert!(!d.join(EXE).exists());
        // its backup goes, beside a portable copy too
        cleanup_in(&d, true, me);
        assert!(!d.join("Stats.exe.old").exists());
        let _ = std::fs::remove_dir_all(&d);
    }
}
