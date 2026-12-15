//! Update of LibreHardwareMonitorLib, the library of the sensor helper, from nuget.org. Only a
//! click in the settings starts it (Gimbo Stats makes no connection by itself). The helper does
//! the work (`--lhm-check`, `--lhm-update`: download, SHA-512 check, swap, self-test, restore on
//! failure); this module runs it on a thread, stops the running sensor helper while its files are
//! replaced, and keeps the state the settings page shows.

use crate::util::{pcwstr, wide};
use std::io::BufRead;
use std::sync::atomic::{AtomicIsize, Ordering};
use std::sync::Mutex;
use windows::Win32::Foundation::HWND;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Step {
    /// the running sensor helper is being stopped
    Stopping,
    Download,
    Prepare,
    Install,
    Test,
}

#[derive(Clone, Debug, PartialEq)]
pub enum State {
    Idle,
    Checking,
    /// the installed version is the newest one
    Current,
    Available(String),
    Busy(Step),
    Done(String),
    /// error code of the helper: net, hash, access, test, other
    Failed(String),
}

static STATE: Mutex<State> = Mutex::new(State::Idle);
/// the settings window, repainted when the state changes
static WINDOW: AtomicIsize = AtomicIsize::new(0);
/// the installed version, read once (and again after an update)
static INSTALLED: Mutex<Option<Option<String>>> = Mutex::new(None);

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

/// The version of LibreHardwareMonitorLib next to the helper ("0.9.6"), None without the helper.
pub fn installed() -> Option<String> {
    let mut g = INSTALLED.lock().ok()?;
    if g.is_none() {
        let dll = crate::sensorhost::helper_path().and_then(|p| p.parent().map(|d| d.join("LibreHardwareMonitorLib.dll")));
        *g = Some(dll.filter(|p| p.is_file()).and_then(|p| product_version(&p)));
    }
    g.clone().flatten()
}

/// Look on nuget.org for a newer release.
pub fn check() {
    if busy() || installed().is_none() {
        return;
    }
    set(State::Checking);
    spawn(|| {
        let (mut current, mut latest, mut error) = (None, None, None);
        run_helper(&["--lhm-check"], |parts| match parts {
            ["I", v, ..] => current = Some(v.to_string()),
            ["L", v, ..] => latest = Some(v.to_string()),
            ["ERR", code, rest @ ..] => {
                crate::log!("LibreHardwareMonitor update check failed: {code} {}", rest.join(" "));
                error = Some(code.to_string());
            }
            _ => {}
        });
        // an update cut off during its test (sign-out, shutdown) left its backup without the
        // "done" mark: the new library is untested, so offer it again (installing undoes it first)
        let unfinished = crate::sensorhost::helper_path().and_then(|p| p.parent().map(|d| d.join("lhm-backup"))).is_some_and(|b| b.is_dir() && !b.join("done").exists());
        set(match (error, current, latest) {
            (Some(code), _, _) => State::Failed(code),
            (None, Some(c), Some(l)) if newer(&l, &c) || unfinished => State::Available(l),
            (None, Some(_), Some(_)) => State::Current,
            _ => State::Failed("other".into()),
        });
    });
}

/// Install the version the last check found.
pub fn install() {
    let State::Available(version) = state() else { return };
    if crate::update::installing() {
        return;
    }
    set(State::Busy(Step::Stopping));
    spawn(move || {
        // the helper keeps its libraries open: stopped for the swap, started again after it
        crate::sensorhost::PAUSED.store(true, Ordering::SeqCst);
        let t0 = std::time::Instant::now();
        while crate::sensorhost::RUNNING.load(Ordering::SeqCst) && t0.elapsed() < std::time::Duration::from_secs(30) {
            std::thread::sleep(std::time::Duration::from_millis(200));
        }
        let mut result = State::Failed("other".into());
        run_helper(&["--lhm-update", &version], |parts| match parts {
            ["P", step, ..] => {
                let step = match *step {
                    "download" => Step::Download,
                    "verify" => Step::Prepare,
                    "install" => Step::Install,
                    _ => Step::Test,
                };
                set(State::Busy(step));
            }
            ["OK", v, ..] => result = State::Done(v.to_string()),
            ["ERR", code, rest @ ..] => {
                crate::log!("LibreHardwareMonitor update failed: {code} {}", rest.join(" "));
                result = State::Failed(code.to_string());
            }
            _ => {}
        });
        if let State::Done(v) = &result {
            crate::log!("LibreHardwareMonitor updated to {v}");
        }
        if let Ok(mut g) = INSTALLED.lock() {
            *g = None;
        }
        crate::sensorhost::PAUSED.store(false, Ordering::SeqCst);
        set(result);
    });
}

fn spawn(f: impl FnOnce() + Send + 'static) {
    if std::thread::Builder::new().name("lhm-update".into()).spawn(f).is_err() {
        set(State::Failed("other".into()));
    }
}

/// A library update cut short (the app quit while it copied, the PC went off): its backup has
/// no "done" mark, the folder a mix of old and new libraries. Put back before the sensors start
/// (the helper's update to the version there does only that, and writes the config).
pub fn finish_interrupted() {
    let Some(dir) = crate::sensorhost::helper_path().and_then(|p| p.parent().map(|d| d.to_path_buf())) else { return };
    let backup = dir.join("lhm-backup");
    // tried once and failed (a folder only administrators can change, a file in use): not on
    // every start again, the library update offered as before does it. Beside the backup, not
    // in the settings: a portable and an installed copy each have their own (and not inside it,
    // where undoing would copy it to the libraries)
    let tried = dir.join("lhm-backup.undo-tried");
    if !backup.is_dir() || backup.join("done").exists() {
        let _ = std::fs::remove_file(&tried);
        return;
    }
    if tried.exists() {
        return;
    }
    let mut ok = false;
    run_helper(&["--lhm-update", "0"], |parts| ok |= parts.first() == Some(&"OK"));
    crate::log!("LibreHardwareMonitor: an update cut short {}", if ok { "was undone" } else { "could not be undone yet" });
    if !ok {
        let _ = std::fs::write(&tried, b"");
    }
}

/// Run the helper with `args`, handing each output line (split at tabs) to `on_line`.
pub fn run_helper(args: &[&str], mut on_line: impl FnMut(&[&str])) {
    use std::os::windows::process::CommandExt;
    const CREATE_NO_WINDOW: u32 = 0x0800_0000;
    let Some(path) = crate::sensorhost::helper_path() else { return };
    let child = std::process::Command::new(&path)
        .args(args)
        .stdin(std::process::Stdio::null())
        .stdout(std::process::Stdio::piped())
        .stderr(std::process::Stdio::null())
        .current_dir(path.parent().unwrap_or(std::path::Path::new(".")))
        .creation_flags(CREATE_NO_WINDOW)
        .spawn();
    let mut child = match child {
        Ok(c) => c,
        Err(e) => {
            crate::log!("LibreHardwareMonitor update: helper not started: {e}");
            return;
        }
    };
    // ends with the app: one left running holds its files (an installer gives up) or copies
    // libraries while the next start already runs the sensors
    let job = crate::sensorhost::kill_on_close_job(&child);
    if let Some(out) = child.stdout.take() {
        let mut reader = std::io::BufReader::new(out);
        let mut raw = Vec::new();
        loop {
            raw.clear();
            match reader.read_until(b'\n', &mut raw) {
                Ok(0) | Err(_) => break,
                Ok(_) => {}
            }
            let line = String::from_utf8_lossy(&raw);
            let parts: Vec<&str> = line.trim_end().split('\t').collect();
            on_line(&parts);
        }
    }
    let _ = child.wait();
    if let Some(j) = job {
        let _ = unsafe { windows::Win32::Foundation::CloseHandle(j) };
    }
}

/// `a` is a later release than `b` (numeric parts; a pre-release before its release).
pub fn newer(a: &str, b: &str) -> bool {
    let parse = |s: &str| {
        let core = s.split('+').next().unwrap_or("");
        let pre = core.contains('-');
        let mut n: Vec<u32> = core.split('-').next().unwrap_or("").split('.').map(|p| p.parse().unwrap_or(0)).collect();
        n.resize(4, 0);
        (n, !pre)
    };
    parse(a) > parse(b)
}

/// ProductVersion of a file without build metadata ("0.9.6+3d33..." -> "0.9.6").
pub(crate) fn product_version(path: &std::path::Path) -> Option<String> {
    use windows::Win32::Storage::FileSystem::{GetFileVersionInfoSizeW, GetFileVersionInfoW, VerQueryValueW};
    let file = wide(&path.to_string_lossy());
    unsafe {
        let size = GetFileVersionInfoSizeW(pcwstr(&file), None);
        if size == 0 {
            return None;
        }
        let mut buf = vec![0u8; size as usize];
        GetFileVersionInfoW(pcwstr(&file), 0, size, buf.as_mut_ptr() as *mut _).ok()?;
        let query = |sub: &str| -> Option<(*const u8, u32)> {
            let s = wide(sub);
            let mut p: *mut std::ffi::c_void = std::ptr::null_mut();
            let mut len = 0u32;
            VerQueryValueW(buf.as_ptr() as *const _, pcwstr(&s), &mut p, &mut len).as_bool().then_some((p as *const u8, len)).filter(|(p, l)| !p.is_null() && *l > 0)
        };
        let (tp, tl) = query(r"\VarFileInfo\Translation")?;
        if tl < 4 {
            return None;
        }
        let lang = u16::from_le_bytes([*tp, *tp.add(1)]);
        let cp = u16::from_le_bytes([*tp.add(2), *tp.add(3)]);
        let (vp, vl) = query(&format!(r"\StringFileInfo\{lang:04x}{cp:04x}\ProductVersion"))?;
        let chars = std::slice::from_raw_parts(vp as *const u16, vl as usize);
        let s = String::from_utf16_lossy(chars);
        let v = s.trim_end_matches('\0').split('+').next().unwrap_or("").trim().to_string();
        (!v.is_empty()).then_some(v)
    }
}

#[cfg(test)]
mod tests {
    use super::newer;

    #[test]
    fn versions_compare_numerically() {
        assert!(newer("0.9.10", "0.9.6"));
        assert!(newer("0.9.7", "0.9.7-pre785"));
        assert!(newer("0.9.7-pre785", "0.9.6"));
        assert!(!newer("0.9.6", "0.9.6"));
        assert!(!newer("0.9.5", "0.9.6"));
    }
}
