//! Update of the sensor helper's LibreHardwareMonitorLib from nuget.org, only on a click in the
//! settings. The helper does the work (download, SHA-512 check, swap, self-test, restore on
//! failure); this module stops the running sensor helper meanwhile and keeps the shown state.

use crate::util::{pcwstr, wide};
use std::io::BufRead;
use std::path::Path;
use std::sync::atomic::Ordering;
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

static JOB: crate::util::Job<State> = crate::util::Job::new(State::Idle, "lhm-update");
/// the installed version, read once (and again after an update)
static INSTALLED: Mutex<Option<Option<String>>> = Mutex::new(None);

pub fn state() -> State {
    JOB.get()
}

pub fn busy() -> bool {
    matches!(state(), State::Checking | State::Busy(_))
}

/// Files are being replaced right now (the other updater waits for it: both touch sensors\).
pub fn installing() -> bool {
    matches!(state(), State::Busy(_))
}

pub fn set_window(hwnd: HWND) {
    JOB.set_window(hwnd);
}

fn set(s: State) {
    JOB.set(s);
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
    if !crate::sensorhost::dotnet48() {
        set(State::Failed("dotnet".into()));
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
        // a backup without "done" mark: an update cut off during its test, so offer it again
        let unfinished = crate::sensorhost::helper_path().and_then(|p| p.parent().map(unfinished_backup)).unwrap_or(false);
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
        crate::sensorhost::pause_and_wait();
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
    JOB.spawn(f, State::Failed("other".into()));
}

/// The library update's backup in the helper's folder; "done" in it once the new libraries passed.
pub(crate) const BACKUP: &str = "lhm-backup";

/// An update in `sensors` that was cut off: a backup without its "done" mark (old and new libraries mixed).
pub(crate) fn unfinished_backup(sensors: &Path) -> bool {
    let b = sensors.join(BACKUP);
    b.is_dir() && !b.join("done").exists()
}

/// Undoes a library update cut short (backup without "done" mark, a mix of old and new
/// libraries) before the sensors start.
pub fn finish_interrupted() {
    let Some(dir) = crate::sensorhost::helper_path().and_then(|p| p.parent().map(|d| d.to_path_buf())) else { return };
    // failed once (admin-only folder, file in use): not on every start again. Beside the backup,
    // not inside it (undoing would copy it to the libraries) and not in the settings (per copy)
    let tried = dir.join("lhm-backup.undo-tried");
    if !unfinished_backup(&dir) {
        let _ = std::fs::remove_file(&tried);
        return;
    }
    // without the rights for the folder (Program Files, a start without them) neither the undo
    // nor its "tried" mark can be written: the next start with rights does it
    if tried.exists() || !crate::admin::writable(&dir) {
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
    // (without .NET 4.8 it would not run, only bring up Windows' offer to download it)
    let Some(path) = crate::sensorhost::helper_path().filter(|_| crate::sensorhost::dotnet48()) else { return };
    let child = crate::sensorhost::dotnet_command(&path)
        .args(args)
        .stdin(std::process::Stdio::null())
        .stdout(std::process::Stdio::piped())
        .stderr(std::process::Stdio::null())
        .current_dir(path.parent().unwrap_or(std::path::Path::new(".")))
        .creation_flags(crate::util::CREATE_NO_WINDOW)
        .spawn();
    let mut child = match child {
        Ok(c) => c,
        Err(e) => {
            crate::log!("LibreHardwareMonitor update: helper not started: {e}");
            return;
        }
    };
    // ends with the app: one left running would hold its files or copy while the sensors run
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

/// The file version (VS_FIXEDFILEINFO) as one number that compares like the version, as the
/// helper compares DLLs; the product version text of older .NET DLLs is not comparable
/// ("4.6.28619.01 @BuiltBy: dlab14-…").
pub(crate) fn file_version(path: &std::path::Path) -> Option<u64> {
    use windows::Win32::Storage::FileSystem::{GetFileVersionInfoSizeW, GetFileVersionInfoW, VerQueryValueW, VS_FIXEDFILEINFO};
    let file = wide(&path.to_string_lossy());
    unsafe {
        let size = GetFileVersionInfoSizeW(pcwstr(&file), None);
        if size == 0 {
            return None;
        }
        let mut buf = vec![0u8; size as usize];
        GetFileVersionInfoW(pcwstr(&file), 0, size, buf.as_mut_ptr() as *mut _).ok()?;
        let root = wide("\\");
        let mut p: *mut std::ffi::c_void = std::ptr::null_mut();
        let mut len = 0u32;
        if !VerQueryValueW(buf.as_ptr() as *const _, pcwstr(&root), &mut p, &mut len).as_bool() || p.is_null() || (len as usize) < std::mem::size_of::<VS_FIXEDFILEINFO>() {
            return None;
        }
        let f = &*(p as *const VS_FIXEDFILEINFO);
        Some((f.dwFileVersionMS as u64) << 32 | f.dwFileVersionLS as u64)
    }
}

#[cfg(test)]
mod tests {
    use super::newer;

    #[test]
    fn file_version_reads_the_fixed_info() {
        let sys = std::env::var("SystemRoot").unwrap_or_else(|_| r"C:\Windows".into());
        let v = super::file_version(&std::path::Path::new(&sys).join(r"System32\kernel32.dll")).unwrap();
        assert!(v >> 48 >= 10, "{v:x}");
        assert_eq!(super::file_version(std::path::Path::new(r"C:\no\such.dll")), None);
    }

    #[test]
    fn versions_compare_numerically() {
        assert!(newer("0.9.10", "0.9.6"));
        assert!(newer("0.9.7", "0.9.7-pre785"));
        assert!(newer("0.9.7-pre785", "0.9.6"));
        assert!(!newer("0.9.6", "0.9.6"));
        assert!(!newer("0.9.5", "0.9.6"));
    }
}
