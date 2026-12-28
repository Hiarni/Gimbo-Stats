//! The optional sensor helper (`GimboStats.Sensors.exe`, LibreHardwareMonitorLib): a hidden child
//! process, read line by line on its own thread. Pipes only (stdout: readings; stdin:
//! "N <letters>", see `needs`), no port, no shared files. A job object ends it with Gimbo Stats
//! (also after a crash), and it watches its parent (`--parent`) as well.

use std::os::windows::process::CommandExt;
use std::process::{Child, Command, Stdio};
use std::sync::{Arc, Mutex};

mod stream;
pub use stream::{sample_smart, HelperInfo, Reading, SmartAttr, SmartDrive};
use stream::Shared;

/// Set while the LibreHardwareMonitor update replaces the helper's files: the helper is stopped.
pub static PAUSED: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
/// A helper process is running (kept current by the supervisor).
pub static RUNNING: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

/// Always a same-user child with piped stdout: the unsigned per-user package must never elevate
/// executables the user can replace.
pub struct SensorHost {
    child: Child,
    shared: Arc<Mutex<Shared>>,
    /// kill-on-close job holding the helper: closing it (or this process ending) ends the helper
    job: Option<windows::Win32::Foundation::HANDLE>,
    spawned: std::time::Instant,
    /// the update interval the helper was started with, ms
    interval: u32,
    /// what the helper is told to read; written to its stdin when it changes
    stdin: Option<std::process::ChildStdin>,
    needs: String,
}

/// Which hardware the helper reads (letters as it takes them): the CPU always; the GPU every
/// interval while the GPU or sensors window is open, else about every 10 s (the driver query is the most
/// expensive); mainboard, memory modules and drives only with the sensors window, drives
/// also with the disk window; a drive-temperature alert reads the drives about once a minute.
pub fn needs(popup: Option<crate::widgets::Kind>, drives_window: bool, watch: Watch) -> String {
    use crate::widgets::Kind;
    let mut n = String::from("c");
    n.push(if matches!(popup, Some(Kind::Gpu | Kind::Sensors)) { 'g' } else { 'h' });
    match popup {
        Some(Kind::Sensors) => n.push_str("bms"),
        Some(Kind::Disk) => n.push_str("sd"),
        _ => {}
    }
    // the drives window beside another popup still shows its drives
    for c in ['s', 'd'] {
        if drives_window && !n.contains(c) {
            n.push(c);
        }
    }
    // the alerts: read now and then
    for (on, fast, slow) in [(watch.disk_temp, 's', 't'), (watch.drive_health, 'd', 'e'), (watch.fans, 'b', 'f')] {
        if on && !n.contains(fast) {
            n.push(slow);
        }
    }
    n
}

/// What the enabled alert rules need from the helper beside what is on screen.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Watch {
    pub disk_temp: bool,
    pub drive_health: bool,
    pub fans: bool,
}

/// A job object that kills its processes when its last handle closes.
pub(crate) fn kill_on_close_job(child: &Child) -> Option<windows::Win32::Foundation::HANDLE> {
    use std::os::windows::io::AsRawHandle;
    use windows::Win32::Foundation::{CloseHandle, HANDLE};
    use windows::Win32::System::JobObjects::*;
    unsafe {
        let job = CreateJobObjectW(None, None).ok()?;
        let mut li = JOBOBJECT_EXTENDED_LIMIT_INFORMATION::default();
        li.BasicLimitInformation.LimitFlags = JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE;
        let set = SetInformationJobObject(job, JobObjectExtendedLimitInformation, &li as *const _ as *const _, std::mem::size_of_val(&li) as u32);
        if set.is_err() || AssignProcessToJobObject(job, HANDLE(child.as_raw_handle() as _)).is_err() {
            crate::log!("sensor helper: no job object, it relies on watching its parent");
            let _ = CloseHandle(job);
            return None;
        }
        Some(job)
    }
}

/// .NET Framework 4.8 is installed (the helper is built for it). Older Windows 10 releases
/// ship 4.7.2: the helper would only make Windows offer a .NET download on every start.
pub fn dotnet48() -> bool {
    crate::util::reg_dword(windows::Win32::System::Registry::HKEY_LOCAL_MACHINE, r"SOFTWARE\Microsoft\NET Framework Setup\NDP\v4\Full", "Release").is_some_and(|r| r >= 528_040)
}

/// Production builds use only the packaged helper. Development builds can also use the
/// separate sensor build output. Never search parent or sibling paths in a release.
fn helper_candidates(dir: &std::path::Path, development: bool) -> Vec<std::path::PathBuf> {
    let mut candidates = vec![dir.join("sensors").join(crate::pack::HELPER)];
    if development {
        candidates.push(dir.join("..").join("sensors").join("bin").join("Release").join("net48").join("GimboStats.Sensors.exe"));
    }
    candidates
}

pub fn helper_path() -> Option<std::path::PathBuf> {
    helper_candidates(&crate::pack::base()?, cfg!(debug_assertions)).into_iter().find(|p| p.is_file())
}

fn spawn_reader(reader: impl std::io::Read + Send + 'static, shared: Arc<Mutex<Shared>>) {
    let _ = std::thread::Builder::new().name("sensor-helper".into()).spawn(move || {
        stream::read_stream(reader, shared, |message| crate::log!("{message}"));
    });
}

/// A command for a .NET Framework program without the variables that make .NET load other
/// code (profiler, CLR folder, AppDomain manager): any program of the user can set them in
/// HKCU\Environment, and an elevated copy would hand them on.
pub fn dotnet_command(exe: &std::path::Path) -> Command {
    let mut cmd = Command::new(exe);
    for (name, _) in std::env::vars_os() {
        if is_dotnet_hook(&name.to_string_lossy()) {
            cmd.env_remove(&name);
        }
    }
    if crate::admin::is_elevated() {
        // the library loads nvml.dll by name (PATH) or from %ProgramW6432%: both from Windows,
        // not from HKCU\Environment
        cmd.env("PATH", system_path(&crate::admin::system_exe("")));
        if let Some(pf) = crate::admin::protected_dirs().into_iter().next() {
            cmd.env("ProgramW6432", &pf).env("ProgramFiles", &pf);
        }
    }
    cmd
}

/// Windows' own PATH, from the System32 folder.
fn system_path(system32: &std::path::Path) -> std::ffi::OsString {
    let system32 = system32.components().as_path();
    let windows = system32.parent().unwrap_or(system32);
    std::env::join_paths([system32.to_path_buf(), windows.to_path_buf(), system32.join("Wbem"), system32.join(r"WindowsPowerShell\v1.0")]).unwrap_or_default()
}

fn is_dotnet_hook(name: &str) -> bool {
    let n = name.to_ascii_uppercase();
    ["COR_", "COMPLUS_", "CORECLR_", "APPDOMAIN_MANAGER_"].iter().any(|p| n.starts_with(p))
}

impl SensorHost {
    /// Runs with the caller's privileges: no UAC elevation without a protected, authenticated
    /// deployment. `after_crash`: when the helper before crashed (Unix seconds); the drive it was
    /// reading is then the suspect.
    pub fn start(interval_ms: u32, needs: &str, after_crash: Option<u64>) -> Option<SensorHost> {
        let path = helper_path()?;
        if !dotnet48() {
            crate::log!("sensor helper not started: it needs .NET Framework 4.8");
            return None;
        }
        // x64 code: Windows 10 on ARM cannot run it (Windows 11 on ARM emulates x64)
        if cfg!(target_arch = "aarch64") && !crate::util::is_windows11() {
            crate::log!("sensor helper not started: x64 helper on Windows 10 on ARM");
            return None;
        }
        let interval = interval_ms.clamp(1000, 10_000);
        let mut args = vec!["--interval".to_string(), interval.to_string(), "--parent".into(), std::process::id().to_string(), "--needs".into(), needs.to_string()];
        if let Some(at) = after_crash {
            args.push("--after-crash".into());
            args.push(at.to_string());
        }
        let mut child = dotnet_command(&path)
            .args(&args)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .creation_flags(crate::util::CREATE_NO_WINDOW)
            .current_dir(path.parent().unwrap_or(std::path::Path::new(".")))
            .spawn()
            .map_err(|e| crate::log!("sensor helper failed to start: {e}"))
            .ok()?;
        let job = kill_on_close_job(&child);
        let Some(stdout) = child.stdout.take() else {
            let _ = child.kill();
            let _ = child.wait();
            return None;
        };
        let stdin = child.stdin.take();
        let shared: Arc<Mutex<Shared>> = Arc::default();
        spawn_reader(stdout, shared.clone());
        crate::log!("sensor helper started: {}", path.display());
        Some(SensorHost { child, shared, job, spawned: std::time::Instant::now(), interval, stdin, needs: needs.to_string() })
    }

    /// Tell the helper what to read from now on (it wakes up and reads it at once).
    fn set_needs(&mut self, needs: &str) {
        if self.needs == needs {
            return;
        }
        use std::io::Write;
        if let Some(w) = self.stdin.as_mut() {
            if writeln!(w, "N {needs}").and_then(|_| w.flush()).is_err() {
                self.stdin = None;
            }
        }
        self.needs = needs.to_string();
    }

    /// The last batch, while it is current: a helper stuck in a driver call sends none, and its
    /// last values must not count as live (shown, averaged, alerted on) until `exited` gives up.
    pub fn readings(&self) -> (Vec<Reading>, HelperInfo) {
        let max_age = std::time::Duration::from_millis(self.interval as u64 * 3).max(std::time::Duration::from_secs(10));
        self.shared
            .lock()
            .map(|g| {
                let stale = g.last_batch.is_some_and(|t| t.elapsed() > max_age);
                let info = HelperInfo { waiting: g.last_batch.is_none() || g.resumed, ..g.info };
                (if stale { Vec::new() } else { g.readings.clone() }, info)
            })
            .unwrap_or_default()
    }

    /// The last SMART data the helper sent, while it is current: the helper sends it with every
    /// batch while the disk popup or the Drives window is open, and no longer once both close.
    pub fn smart(&self) -> Vec<SmartDrive> {
        let max_age = std::time::Duration::from_millis(self.interval as u64 * 10).max(std::time::Duration::from_secs(60));
        self.shared
            .lock()
            .map(|g| if g.smart_at.is_some_and(|t| t.elapsed() <= max_age) { g.smart.clone() } else { Vec::new() })
            .unwrap_or_default()
    }

    /// The helper is no longer useful: the process or its output ended, or it stopped sending
    /// batches (hanging in a driver call). Old readings must not pass as live.
    pub fn exited(&mut self) -> bool {
        if matches!(self.child.try_wait(), Ok(Some(_))) {
            return true;
        }
        // the first batch can take a while (hardware detection); later ones come every interval
        let max_age = std::time::Duration::from_millis(self.interval as u64 * 10).max(std::time::Duration::from_secs(30));
        let first = std::time::Duration::from_secs(120);
        self.shared.lock().map_or(true, |g| {
            g.ended
                || match g.last_batch {
                    Some(t) => t.elapsed() > max_age,
                    None => self.spawned.elapsed() > first,
                }
        })
    }
}

/// How long to wait before starting the helper again after its `n`th stop in a row (1-based):
/// 10 s, 20 s, 40 s … at most 10 minutes, so a helper that keeps failing costs next to nothing.
pub fn restart_delay(n: u32) -> std::time::Duration {
    let shift = n.saturating_sub(1).min(6);
    std::time::Duration::from_secs((10u64 << shift).min(600))
}

/// A helper that ran this long before stopping counts as a fresh failure, not a repeated one.
const STABLE: std::time::Duration = std::time::Duration::from_secs(600);

/// Keeps the helper running while advanced sensors are on: starts it, notices when it stops by
/// itself and starts it again, waiting longer while it keeps failing. Lives on the collector
/// thread; `sync` is called on every configuration change and every sample.
#[derive(Default)]
pub struct Supervisor {
    host: Option<SensorHost>,
    started: Option<std::time::Instant>,
    retry_at: Option<std::time::Instant>,
    failures: u32,
    /// the helper stopped by itself and is waiting to be started again
    stopped: bool,
    /// the last helper crashed: the next one is told so
    after_crash: Option<u64>,
    /// the drives changed: start the helper afresh once it has run two minutes
    restart_due: bool,
}

impl SensorHost {
    /// Wait up to `max` for the process to end; true once it has.
    fn wait_exit(&mut self, max: std::time::Duration) -> bool {
        let until = std::time::Instant::now() + max;
        loop {
            if !matches!(self.child.try_wait(), Ok(None)) {
                return true;
            }
            if std::time::Instant::now() >= until {
                return false;
            }
            std::thread::sleep(std::time::Duration::from_millis(25));
        }
    }

    /// The helper crashed (not: ended itself on purpose, was ended, or hangs). Its own ends have
    /// exit codes 0 (Gimbo Stats gone), 2 (an error it logged) and 4 (its output failed); 1 is
    /// "End task" in Task Manager or the end button of the process list. Only after a real crash
    /// may a drive it was reading be blamed (`--after-crash`).
    fn crashed(&mut self) -> bool {
        matches!(self.child.try_wait(), Ok(Some(st)) if !matches!(st.code(), Some(0 | 1 | 2 | 4)))
    }

    /// How the process ended, for the log: its exit code, or that it still ran (hung).
    fn end_reason(&mut self) -> String {
        match self.child.try_wait() {
            Ok(Some(st)) => match st.code() {
                Some(c) => format!("exit code {c} (0x{:08X})", c as u32),
                None => "ended".into(),
            },
            _ => "no batch for too long".into(),
        }
    }
}

/// Stops the sensor helper and waits (up to 30 s) until it ended: it keeps its files open, so
/// an update swaps them only after this.
pub fn pause_and_wait() {
    PAUSED.store(true, std::sync::atomic::Ordering::SeqCst);
    let t0 = std::time::Instant::now();
    while RUNNING.load(std::sync::atomic::Ordering::SeqCst) && t0.elapsed() < std::time::Duration::from_secs(30) {
        std::thread::sleep(std::time::Duration::from_millis(200));
    }
}

impl Supervisor {
    /// Back from sleep: the clock ran on while nothing could be sent, so the helper gets its
    /// full time again instead of being taken for hanging.
    pub fn resumed(&mut self) {
        if let Some(h) = self.host.as_mut() {
            let now = std::time::Instant::now();
            h.spawned = now;
            if let Ok(mut g) = h.shared.lock() {
                if g.last_batch.is_some() {
                    g.last_batch = Some(now);
                }
                // the values from before the sleep are not live: none until the next batch
                g.readings.clear();
                g.resumed = true;
            }
        }
    }

    /// Start the helper afresh (it reads the drives only at its start). Not while none runs; in its
    /// first two minutes only once those end (a drive that comes and goes would never let it finish
    /// finding the hardware).
    pub fn restart(&mut self) {
        self.restart_due = self.host.is_some();
    }

    pub fn sync(&mut self, on: bool, interval_ms: u32, needs: &str) {
        use std::sync::atomic::Ordering;
        self.sync_inner(on && !PAUSED.load(Ordering::SeqCst), interval_ms, needs);
        RUNNING.store(self.host.is_some(), Ordering::SeqCst);
    }

    fn sync_inner(&mut self, on: bool, interval_ms: u32, needs: &str) {
        if !on {
            *self = Supervisor::default();
            return;
        }
        let now = std::time::Instant::now();
        if self.host.as_ref().is_some_and(|h| h.interval != interval_ms.clamp(1000, 10_000)) {
            // a new update interval: the helper takes it only at start
            self.host = None;
            self.retry_at = None;
        }
        if self.restart_due && self.started.is_some_and(|t| now.duration_since(t) >= std::time::Duration::from_secs(120)) {
            self.restart_due = false;
            self.host = None;
            self.retry_at = None;
        }
        if let Some(h) = self.host.as_mut() {
            if !h.exited() {
                // running long: the failed starts before are over (a planned restart later, for a
                // new interval or drive, is not "failing" while it starts)
                if self.started.is_some_and(|t| now.duration_since(t) >= STABLE) {
                    self.failures = 0;
                }
                h.set_needs(needs);
                return;
            }
            let long_run = self.started.is_some_and(|t| now.duration_since(t) >= STABLE);
            self.failures = if long_run { 1 } else { self.failures + 1 };
            let wait = restart_delay(self.failures);
            // its output can end a moment before the process does: wait for the exit code,
            // or a crash would be taken for a hang (and the drive it was reading not checked)
            if h.shared.lock().map_or(true, |g| g.ended) {
                h.wait_exit(std::time::Duration::from_millis(500));
            }
            let why = h.end_reason();
            crate::log!("sensor helper stopped or stopped answering ({why}); starting it again in {} s", wait.as_secs());
            // when it crashed: the next start may be minutes away, its marker files are not
            self.after_crash = h.crashed().then(|| std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_secs()));
            self.host = None;
            self.stopped = true;
            self.retry_at = Some(now + wait);
            return;
        }
        if self.retry_at.is_some_and(|t| now < t) {
            return;
        }
        self.host = SensorHost::start(interval_ms, needs, self.after_crash);
        self.started = Some(now);
        self.restart_due = false;
        if self.host.is_some() {
            // told to the helper that started (a start that failed tells the next one)
            self.after_crash = None;
            self.stopped = false;
            self.retry_at = None;
        } else {
            // missing or failing to start: try again later instead of on every sample
            self.failures += 1;
            self.retry_at = Some(now + restart_delay(self.failures));
        }
    }

    pub fn host(&self) -> Option<&SensorHost> {
        self.host.as_ref()
    }

    /// Switched on, but the helper stopped and is waiting to be started again.
    pub fn restarting(&self) -> bool {
        self.stopped && self.host.is_none()
    }

    /// Three starts in a row failed or stopped before running long (no .NET 4.8, the file
    /// removed, a crash at every start): its values are not on the way, they are missing.
    pub fn failing(&self) -> bool {
        self.failures >= 3
    }
}

impl Drop for SensorHost {
    fn drop(&mut self) {
        let _ = self.child.kill();
        // a helper stuck in a driver call may not end at once: the collector waits for it only
        // when an update is about to replace its files (closing the job below ends it anyway)
        if PAUSED.load(std::sync::atomic::Ordering::SeqCst) {
            self.wait_exit(std::time::Duration::from_secs(2));
        }
        if let Some(job) = self.job.take() {
            unsafe {
                let _ = windows::Win32::Foundation::CloseHandle(job);
            }
        }
        crate::log!("sensor helper stopped");
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn dotnet_hooks_are_recognised() {
        for n in ["COR_ENABLE_PROFILING", "cor_profiler_path", "COMPlus_Version", "COMPLUS_INSTALLROOT", "CORECLR_PROFILER", "APPDOMAIN_MANAGER_ASM", "AppDomain_Manager_Type"] {
            assert!(super::is_dotnet_hook(n), "{n}");
        }
        for n in ["PATH", "CORE_COUNT", "COMPUTERNAME", "APPDATA", "GIMBO_STATS_HOME"] {
            assert!(!super::is_dotnet_hook(n), "{n}");
        }
        assert_eq!(
            super::system_path(std::path::Path::new(r"C:\Windows\System32\")),
            std::ffi::OsString::from(r"C:\Windows\System32;C:\Windows;C:\Windows\System32\Wbem;C:\Windows\System32\WindowsPowerShell\v1.0")
        );
    }

    use super::*;

    #[test]
    fn restarts_back_off_up_to_ten_minutes() {
        let secs: Vec<u64> = (0..=9).map(|n| restart_delay(n).as_secs()).collect();
        assert_eq!(secs, vec![10, 10, 20, 40, 80, 160, 320, 600, 600, 600]);
        assert_eq!(restart_delay(u32::MAX).as_secs(), 600);
    }

    #[test]
    fn smart_lines_become_drives() {
        let d = sample_smart(1, true);
        assert_eq!((d.index, d.status, d.life, d.hours, d.nvme), (1, 1, Some(97), 3412, true));
        assert_eq!(d.firmware, "4B2QGXA7");
        assert_eq!(d.attrs.len(), 17);
        assert_eq!(sample_smart(1, false).hours, 9418);
        let s = sample_smart(0, false);
        let r = &s.attrs[0];
        assert_eq!((r.id, r.kind.as_str(), r.current, r.threshold, r.raw), (5, "ReallocatedSectorsCount", 100, 10, 0));
        assert!(!s.nvme && s.temp_warn.is_none());
    }

    #[test]
    fn the_helper_reads_what_is_on_screen() {
        use crate::widgets::Kind;
        let off = Watch::default();
        let temp = Watch { disk_temp: true, ..off };
        assert_eq!(needs(None, false, off), "ch");
        assert_eq!(needs(Some(Kind::Gpu), false, off), "cg");
        assert_eq!(needs(Some(Kind::Sensors), false, off), "cgbms");
        assert_eq!(needs(Some(Kind::Disk), false, off), "chsd");
        assert_eq!(needs(Some(Kind::Net), false, temp), "cht");
        assert_eq!(needs(Some(Kind::Disk), false, temp), "chsd");
        // the drives window open beside the CPU popup: its temperatures and SMART stay
        assert_eq!(needs(Some(Kind::Cpu), true, off), "chsd");
        assert_eq!(needs(Some(Kind::Sensors), true, temp), "cgbmsd");
        assert_eq!(needs(None, true, off), "chsd");
        // the alerts alone: the slow reads, unless a window reads the same anyway
        let all = Watch { disk_temp: true, drive_health: true, fans: true };
        assert_eq!(needs(None, false, all), "chtef");
        assert_eq!(needs(Some(Kind::Sensors), false, all), "cgbmse");
        assert_eq!(needs(None, true, all), "chsdf");
    }

    #[test]
    fn drive_lines_without_firmware_are_kept() {
        // SMART from Windows and "no answer" end with an empty firmware field (a trailing tab)
        let out = "H\t2.3.5\t1\t0\r\nB\nD\t2\tUnknown\t\t18733\t2964\t\t\t36\t\t\t0\t\r\n\
                   A\t2\t5\tReallocatedSectorsCount\t\t100\t100\t10\t0\n\
                   D\t3\tNoResponse\t\t\t\t\t\t\t\t\t0\t\n\
                   D\t4\tNoResponse\t\t\t\t\t\t\t\t\t0\t\tSanDisk Ultra\nE\n";
        let mut smart = Vec::new();
        for l in out.split_inclusive('\n') {
            stream::parse_smart(stream::line_text(l), &mut smart);
        }
        assert_eq!(smart.len(), 3);
        // the drive's name on a "no answer" line: not taken for another drive under that number
        assert_eq!((smart[2].status, smart[2].model.as_str()), (4, "SanDisk Ultra"));
        assert_eq!((smart[0].index, smart[0].hours, smart[0].temp, smart[0].firmware.as_str()), (2, 18733, Some(36), ""));
        assert_eq!(smart[0].attrs.len(), 1);
        assert_eq!(smart[1].status, 4);
    }

    #[test]
    fn switched_off_helper_is_not_restarting() {
        let mut s = Supervisor::default();
        s.sync(false, 2000, "ch");
        assert!(s.host().is_none());
        assert!(!s.restarting());
    }

    #[test]
    fn release_only_uses_packaged_sensor_helper() {
        let dir = std::path::Path::new(r"C:\Gimbo Stats");
        let expected = dir.join("sensors").join("GimboStats.Sensors.exe");
        assert_eq!(helper_candidates(dir, false), vec![expected.clone()]);
        let debug = helper_candidates(dir, true);
        assert_eq!(debug[0], expected);
        assert_eq!(debug.len(), 2);
        assert!(debug[1].ends_with(std::path::Path::new(r"sensors\bin\Release\net48\GimboStats.Sensors.exe")));
    }
}
