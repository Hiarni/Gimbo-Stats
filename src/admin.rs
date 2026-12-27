//! Option "Run as administrator": a non-elevated start restarts itself through UAC; starting with
//! Windows goes through a logon task with the highest privileges (the HKCU Run value would ask at
//! every sign-in or not start at all). The task needs administrator rights, so a non-elevated
//! copy asks once (`--autostart-task on|off`). Needs an administrator account: with a standard
//! one, another account would get the task.

use crate::util::{pcwstr, wide};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use windows::core::PWSTR;
use windows::Win32::Foundation::{CloseHandle, LocalFree, HANDLE, HLOCAL, HWND, WAIT_OBJECT_0};
use windows::Win32::Security::Authorization::ConvertSidToStringSidW;
use windows::Win32::Security::{GetTokenInformation, TokenElevation, TokenUser, TOKEN_ELEVATION, TOKEN_QUERY, TOKEN_USER};
use windows::Win32::System::Threading::{GetCurrentProcess, GetExitCodeProcess, OpenProcess, OpenProcessToken, WaitForSingleObject, PROCESS_SYNCHRONIZE};
use windows::Win32::UI::Shell::{ShellExecuteExW, SHELLEXECUTEINFOW};
use windows::Win32::UI::WindowsAndMessaging::SW_SHOWNORMAL;

/// The logon task exists (as far as this process could see; refreshed by `refresh_task`).
static TASK: AtomicBool = AtomicBool::new(false);

const SEE_MASK_NOCLOSEPROCESS: u32 = 0x40;
const SEE_MASK_NOASYNC: u32 = 0x100;

/// True when this process runs with full administrator rights (does not change while it runs).
pub fn is_elevated() -> bool {
    static ELEVATED: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *ELEVATED.get_or_init(query_elevated)
}

fn query_elevated() -> bool {
    unsafe {
        let mut token = HANDLE::default();
        if OpenProcessToken(GetCurrentProcess(), TOKEN_QUERY, &mut token).is_err() {
            return false;
        }
        let mut e = TOKEN_ELEVATION::default();
        let mut len = 0u32;
        let ok = GetTokenInformation(token, TokenElevation, Some(&mut e as *mut _ as *mut _), std::mem::size_of::<TOKEN_ELEVATION>() as u32, &mut len).is_ok();
        let _ = CloseHandle(token);
        ok && e.TokenIsElevated != 0
    }
}

/// SID of the user this process runs as ("S-1-5-21-..."), for the task's trigger and principal.
fn user_sid() -> Option<String> {
    unsafe {
        let mut token = HANDLE::default();
        OpenProcessToken(GetCurrentProcess(), TOKEN_QUERY, &mut token).ok()?;
        let mut buf = vec![0u64; 64]; // aligned room for TOKEN_USER and the SID behind it
        let mut len = 0u32;
        let ok = GetTokenInformation(token, TokenUser, Some(buf.as_mut_ptr() as *mut _), (buf.len() * 8) as u32, &mut len).is_ok();
        let _ = CloseHandle(token);
        if !ok {
            return None;
        }
        let tu = &*(buf.as_ptr() as *const TOKEN_USER);
        let mut s = PWSTR::null();
        ConvertSidToStringSidW(tu.User.Sid, &mut s).ok()?;
        let out = s.to_string().ok();
        let _ = LocalFree(HLOCAL(s.0 as *mut _));
        out
    }
}

/// Name of the logon task: "GimboStats"; a separate settings home (tests) gets its own.
pub fn task_name() -> String {
    match crate::util::instance_tag() {
        Some(tag) => format!("GimboStats-{tag}"),
        None => "GimboStats".to_string(),
    }
}

/// A program of System32, from Windows itself, not from %SystemRoot% or PATH: the user can set
/// those (HKCU\Environment) and an elevated copy would then start their program.
pub fn system_exe(name: &str) -> PathBuf {
    let mut buf = [0u16; 260];
    let n = unsafe { windows::Win32::System::SystemInformation::GetSystemDirectoryW(Some(&mut buf)) } as usize;
    let system = if n > 0 && n < buf.len() { PathBuf::from(String::from_utf16_lossy(&buf[..n])) } else { PathBuf::from(r"C:\Windows\System32") };
    system.join(name)
}

/// Elevated: %SystemRoot% and %windir% from Windows itself. The user can set both
/// (HKCU\Environment), and COM builds the paths of system DLLs from them (WMI, audio, UI
/// Automation), in this process and in the helper it starts.
pub fn pin_windows_dir() {
    if !is_elevated() {
        return;
    }
    if let Some(windows) = system_exe("").components().as_path().parent() {
        std::env::set_var("SystemRoot", windows);
        std::env::set_var("windir", windows);
    }
}

fn schtasks() -> PathBuf {
    system_exe("schtasks.exe")
}

/// The folders only administrators can change by default (the two Program Files), from Windows
/// itself: %ProgramFiles% and the like can be set by the user. Not the Windows folder: users may
/// create folders in some of its subfolders (Temp, Tasks).
pub fn protected_dirs() -> Vec<PathBuf> {
    use windows::Win32::UI::Shell::{SHGetKnownFolderPath, FOLDERID_ProgramFiles, FOLDERID_ProgramFilesX86, KF_FLAG_DEFAULT};
    [FOLDERID_ProgramFiles, FOLDERID_ProgramFilesX86]
        .iter()
        .filter_map(|id| unsafe {
            let p = SHGetKnownFolderPath(id, KF_FLAG_DEFAULT, None).ok()?;
            let s = p.to_string().ok();
            windows::Win32::System::Com::CoTaskMemFree(Some(p.0 as *const _));
            s.map(PathBuf::from)
        })
        .collect()
}

/// `dir` lies in a folder only administrators can change (see `protected_dirs`).
fn is_protected(dir: &Path) -> bool {
    let lower = |p: &Path| {
        let mut s = p.display().to_string().to_lowercase();
        if !s.ends_with('\\') {
            s.push('\\');
        }
        s
    };
    let d = lower(dir);
    protected_dirs().iter().any(|base| d.starts_with(&lower(base)))
}

fn run_schtasks(args: &[&str]) -> bool {
    use std::os::windows::process::CommandExt;
    std::process::Command::new(schtasks())
        .args(args)
        .creation_flags(crate::util::CREATE_NO_WINDOW)
        .stdin(std::process::Stdio::null())
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .status()
        .is_ok_and(|s| s.success())
}

/// Whether the logon task is there (the cached answer; see `refresh_task`).
pub fn task_present() -> bool {
    TASK.load(Ordering::Relaxed)
}

/// Ask Task Scheduler whether the logon task exists. Takes a moment (a process): at start-up on
/// a thread of its own. Without administrator rights the task may not be visible.
pub fn refresh_task() {
    TASK.store(run_schtasks(&["/Query", "/TN", &task_name()]), Ordering::Relaxed);
}

/// Whether the logon task starts `exe` itself (false when unsure: no task, unreadable command).
pub fn task_starts(exe: &Path) -> bool {
    task_command().is_some_and(|c| same_command(&c, &exe.to_string_lossy()))
}

/// `cmd`, read back from schtasks, is `exe`.
fn same_command(cmd: &str, exe: &str) -> bool {
    cmd.eq_ignore_ascii_case(&oem_text(&oem_bytes(exe)))
}

/// The logon task that starts this copy gives way to the Run entry: it is elevated, and the
/// option is off (`unread`: the settings are only the defaults, so nobody turned it off) or
/// any program can change this folder.
pub fn task_gives_way(elevated: bool, run_as_admin: bool, unread: bool, unsafe_portable: bool) -> bool {
    elevated && ((!run_as_admin && !unread) || unsafe_portable)
}

/// The Run entry for starting without administrator rights. With the logon task still there
/// (`left`: its prompt declined) and starting this copy, that one start replaces it by the Run
/// entry itself (main.rs); both together would start it twice.
fn wants_run_entry(on: bool, left: bool, task_starts_this: bool) -> bool {
    on && !(left && task_starts_this)
}

/// Start the logon task now (it runs with administrator rights without asking); false when
/// there is none or Task Scheduler refused.
pub fn run_task() -> bool {
    run_schtasks(&["/Run", "/TN", &task_name()])
}

/// The command line arguments every copy started for this one gets: the settings home, when it
/// is not the default one (an elevated process does not inherit the environment).
pub fn home_args() -> Vec<String> {
    match std::env::var_os("GIMBO_STATS_HOME") {
        Some(h) => vec!["--home".into(), h.to_string_lossy().into_owned()],
        None => Vec::new(),
    }
}

/// Task Scheduler XML: at the user's sign-in (after a short delay, so the taskbar is there),
/// start `exe` with the highest privileges, without a time limit, also on battery.
pub fn task_xml(exe: &Path, sid: &str, args: &[String]) -> String {
    let dir = exe.parent().map(|p| p.display().to_string()).unwrap_or_default();
    let args = args.iter().map(|a| quote(a)).collect::<Vec<_>>().join(" ");
    format!(
        r#"<?xml version="1.0" encoding="UTF-16"?>
<Task version="1.2" xmlns="http://schemas.microsoft.com/windows/2004/02/mit/task">
  <RegistrationInfo>
    <Description>Gimbo Stats: starts with administrator rights at sign-in (Settings &gt; General).</Description>
  </RegistrationInfo>
  <Triggers>
    <LogonTrigger>
      <Enabled>true</Enabled>
      <UserId>{sid}</UserId>
      <Delay>PT10S</Delay>
    </LogonTrigger>
  </Triggers>
  <Principals>
    <Principal id="Author">
      <UserId>{sid}</UserId>
      <LogonType>InteractiveToken</LogonType>
      <RunLevel>HighestAvailable</RunLevel>
    </Principal>
  </Principals>
  <Settings>
    <MultipleInstancesPolicy>IgnoreNew</MultipleInstancesPolicy>
    <DisallowStartIfOnBatteries>false</DisallowStartIfOnBatteries>
    <StopIfGoingOnBatteries>false</StopIfGoingOnBatteries>
    <AllowHardTerminate>true</AllowHardTerminate>
    <StartWhenAvailable>false</StartWhenAvailable>
    <RunOnlyIfNetworkAvailable>false</RunOnlyIfNetworkAvailable>
    <IdleSettings>
      <StopOnIdleEnd>false</StopOnIdleEnd>
      <RestartOnIdle>false</RestartOnIdle>
    </IdleSettings>
    <AllowStartOnDemand>true</AllowStartOnDemand>
    <Enabled>true</Enabled>
    <Hidden>false</Hidden>
    <RunOnlyIfIdle>false</RunOnlyIfIdle>
    <ExecutionTimeLimit>PT0S</ExecutionTimeLimit>
    <Priority>5</Priority>
  </Settings>
  <Actions Context="Author">
    <Exec>
      <Command>{}</Command>
      <Arguments>{}</Arguments>
      <WorkingDirectory>{}</WorkingDirectory>
    </Exec>
  </Actions>
</Task>
"#,
        crate::util::xml_escape(&exe.display().to_string()),
        crate::util::xml_escape(&args),
        crate::util::xml_escape(&dir),
        sid = crate::util::xml_escape(sid),
    )
}

/// Create (or replace) the logon task for `exe`. Needs administrator rights.
pub fn create_task(exe: &Path) -> bool {
    if unsafe_portable() && std::env::current_exe().ok().as_deref() == Some(exe) {
        crate::log!("autostart task: not pointed at a copy in a folder any program can change");
        return false;
    }
    // a task that starts a copy only administrators can change is never pointed at one any
    // program can swap (an installer or a portable copy turning the option on)
    if task_starts_protected_other(exe) && !exe.parent().is_some_and(is_protected) {
        crate::log!("autostart task: starts a copy in a protected folder; not pointed at {}", exe.display());
        return false;
    }
    let Some(sid) = user_sid() else {
        crate::log!("autostart task: no user SID");
        return false;
    };
    let xml = task_xml(exe, &sid, &home_args());
    // schtasks reads the file as UTF-16 (with byte order mark), as the declaration says
    let mut bytes = vec![0xFF, 0xFE];
    for u in xml.encode_utf16() {
        bytes.extend_from_slice(&u.to_le_bytes());
    }
    // a name of its own per call (two threads may create a task at once) and a file that must
    // be new: nothing put there beforehand is read by schtasks
    static N: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);
    let n = N.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    // in Windows' own Temp: a file the elevated copy makes there belongs to the administrators,
    // so no program of the user can rewrite it before schtasks reads it (in %TEMP% it could)
    let name = format!("GimboStats-task-{}-{n}.xml", std::process::id());
    let mut win = [0u16; 260];
    let len = unsafe { windows::Win32::System::SystemInformation::GetSystemWindowsDirectoryW(Some(&mut win)) } as usize;
    // (every caller runs elevated: without the rights or Windows' folder, no task)
    if len == 0 || len >= win.len() || !is_elevated() {
        return false;
    }
    let file = PathBuf::from(String::from_utf16_lossy(&win[..len])).join("Temp").join(&name);
    let written = std::fs::OpenOptions::new().write(true).create_new(true).open(&file).and_then(|mut f| {
        use std::io::Write;
        f.write_all(&bytes)
    });
    if let Err(e) = written {
        crate::log!("autostart task: {e}");
        let _ = std::fs::remove_file(&file);
        return false;
    }
    let ok = run_schtasks(&["/Create", "/TN", &task_name(), "/XML", &file.to_string_lossy(), "/F"]);
    let _ = std::fs::remove_file(&file);
    crate::log!("autostart task for {}: {}", exe.display(), if ok { "created" } else { "failed" });
    ok
}

/// Whether a logon task of this name exists (`refresh_task` for the current one).
pub fn task_exists(name: &str) -> bool {
    run_schtasks(&["/Query", "/TN", name])
}

/// The program the logon task starts, from its definition; None without a task (or rights).
fn task_command() -> Option<String> {
    use std::os::windows::process::CommandExt;
    let out = std::process::Command::new(schtasks())
        .args(["/Query", "/TN", &task_name(), "/XML"])
        .creation_flags(crate::util::CREATE_NO_WINDOW)
        .stdin(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .output()
        .ok()
        .filter(|o| o.status.success())?;
    let xml = oem_text(&out.stdout);
    let cmd = xml.split("<Command>").nth(1)?.split("</Command>").next()?;
    Some(cmd.trim().trim_matches('"').replace("&amp;", "&").replace("&quot;", "\""))
}

/// Console output of a program (schtasks writes in the OEM code page: "ü" in a profile path).
fn oem_text(bytes: &[u8]) -> String {
    use windows::Win32::Globalization::{MultiByteToWideChar, CP_OEMCP, MULTI_BYTE_TO_WIDE_CHAR_FLAGS};
    if bytes.is_empty() {
        return String::new();
    }
    let flags = MULTI_BYTE_TO_WIDE_CHAR_FLAGS(0);
    let n = unsafe { MultiByteToWideChar(CP_OEMCP, flags, bytes, None) };
    let mut wide = vec![0u16; n.max(0) as usize];
    let n = unsafe { MultiByteToWideChar(CP_OEMCP, flags, bytes, Some(&mut wide)) };
    String::from_utf16_lossy(&wide[..n.max(0) as usize])
}

/// `s` as schtasks writes it: letters outside the code page changed the same way.
fn oem_bytes(s: &str) -> Vec<u8> {
    use windows::Win32::Globalization::{WideCharToMultiByte, CP_OEMCP};
    let wide: Vec<u16> = s.encode_utf16().collect();
    if wide.is_empty() {
        return Vec::new();
    }
    let n = unsafe { WideCharToMultiByte(CP_OEMCP, 0, &wide, None, windows::core::PCSTR::null(), None) };
    let mut out = vec![0u8; n.max(0) as usize];
    let n = unsafe { WideCharToMultiByte(CP_OEMCP, 0, &wide, Some(&mut out), windows::core::PCSTR::null(), None) };
    out.truncate(n.max(0) as usize);
    out
}

/// A path read back from schtasks for sure: a character outside the code page comes back as
/// "?", which no path contains.
fn read_for_sure(cmd: &str) -> bool {
    !cmd.is_empty() && !cmd.contains(['?', '\u{FFFD}'])
}

/// The logon task starts a program that is gone: point it at this copy. Administrator rights needed.
pub fn repair_task() {
    let Some(cmd) = task_command() else { return };
    if !read_for_sure(&cmd) || Path::new(&cmd).exists() {
        return;
    }
    let Ok(exe) = std::env::current_exe() else { return };
    let ok = create_task(&exe);
    crate::log!("autostart task: started {cmd}, which is gone; now {} ({})", exe.display(), if ok { "done" } else { "failed" });
}

/// The logon task starts another copy than `exe` where only administrators can change it
/// (Program Files): an installer in the profile leaves that task alone.
pub fn task_starts_protected_other(exe: &Path) -> bool {
    task_starts_other(exe) && task_command().is_some_and(|c| Path::new(&c).parent().is_some_and(is_protected))
}

/// The logon task starts another copy than `exe` (a portable one), which is still there.
pub fn task_starts_other(exe: &Path) -> bool {
    task_command().is_some_and(|c| read_for_sure(&c) && Path::new(&c).exists() && !c.eq_ignore_ascii_case(&exe.to_string_lossy()))
}

/// Remove the logon task `name` (this one's, or an old one; administrator rights needed).
pub fn delete_task(name: &str) -> bool {
    let ok = run_schtasks(&["/Delete", "/TN", name, "/F"]);
    crate::log!("autostart task {name}: {}", if ok { "removed" } else { "remove failed" });
    ok
}

/// Windows quotes for one command-line argument (the parser of `std::env::args`).
fn quote(a: &str) -> String {
    if !a.is_empty() && !a.contains([' ', '\t', '"']) {
        return a.to_string();
    }
    let mut out = String::from("\"");
    let mut slashes = 0;
    for c in a.chars() {
        if c == '\\' {
            slashes += 1;
            continue;
        }
        if c == '"' {
            // backslashes before a quote are doubled, the quote escaped
            out.push_str(&"\\".repeat(slashes * 2 + 1));
        } else {
            out.push_str(&"\\".repeat(slashes));
        }
        out.push(c);
        slashes = 0;
    }
    out.push_str(&"\\".repeat(slashes * 2));
    out.push('"');
    out
}

/// Why starting with administrator rights did not happen.
#[derive(Debug, PartialEq)]
pub enum Refused {
    /// the user said no in the UAC prompt
    Cancelled,
    Failed,
}

/// Start `exe` with administrator rights (UAC prompt). The process handle, if `wait` wants it.
fn runas(exe: &Path, args: &[String], hwnd: HWND, wait: bool) -> Result<Option<HANDLE>, Refused> {
    let file = wide(&exe.display().to_string());
    let params = wide(&args.iter().map(|a| quote(a)).collect::<Vec<_>>().join(" "));
    let dir = wide(&exe.parent().map(|p| p.display().to_string()).unwrap_or_default());
    let verb = wide("runas");
    let mut info = SHELLEXECUTEINFOW {
        cbSize: std::mem::size_of::<SHELLEXECUTEINFOW>() as u32,
        fMask: SEE_MASK_NOASYNC | if wait { SEE_MASK_NOCLOSEPROCESS } else { 0 },
        hwnd,
        lpVerb: pcwstr(&verb),
        lpFile: pcwstr(&file),
        lpParameters: pcwstr(&params),
        lpDirectory: pcwstr(&dir),
        nShow: SW_SHOWNORMAL.0,
        ..Default::default()
    };
    match unsafe { ShellExecuteExW(&mut info) } {
        Ok(()) => Ok((wait && !info.hProcess.is_invalid()).then_some(info.hProcess)),
        // ERROR_CANCELLED
        Err(e) if e.code().0 as u32 == 0x8007_04C7 => Err(Refused::Cancelled),
        Err(e) => {
            crate::log!("runas failed: {e}");
            Err(Refused::Failed)
        }
    }
}

/// Start this program again with administrator rights; `extra` are its arguments (the settings
/// home is added). Ok when the elevated copy runs: this one should then end.
pub fn restart_elevated(extra: &[&str], hwnd: HWND) -> Result<(), Refused> {
    let exe = std::env::current_exe().map_err(|_| Refused::Failed)?;
    let mut args = home_args();
    args.extend(extra.iter().map(|s| s.to_string()));
    runas(&exe, &args, hwnd, false).map(|_| ())
}

/// Run `exe --autostart-task on|off` with administrator rights and wait for it.
fn task_through_uac(exe: &Path, on: bool, hwnd: HWND) -> bool {
    let mut args = home_args();
    args.push("--autostart-task".into());
    args.push(if on { "on" } else { "off" }.into());
    match runas(exe, &args, hwnd, true) {
        Ok(Some(h)) => unsafe {
            let mut code = 1u32;
            if WaitForSingleObject(h, 60_000) == WAIT_OBJECT_0 {
                let _ = GetExitCodeProcess(h, &mut code);
            }
            let _ = CloseHandle(h);
            code == 0
        },
        Ok(None) => false,
        Err(r) => {
            crate::log!("autostart task: elevation {:?}", r);
            false
        }
    }
}

/// `--autostart-task on|off` (started elevated by `task_through_uac`): exit code 0 on success.
pub fn autostart_task_cli(on: bool) -> i32 {
    if !is_elevated() {
        return 2;
    }
    let ok = if on {
        let ok = std::env::current_exe().is_ok_and(|exe| create_task(&exe));
        if ok {
            // one way of starting with Windows only
            crate::util::set_run_entry(None, false);
        }
        ok
    } else {
        delete_task(&task_name())
    };
    if ok {
        0
    } else {
        1
    }
}

/// Turn starting with Windows on or off. With `admin` (the option is on) through the logon task,
/// otherwise through the HKCU Run value; whatever the other way left behind is removed. `exe`:
/// the copy to start (None: this one). Without administrator rights Windows asks once.
pub fn set_autostart(on: bool, admin: bool, exe: Option<&Path>, hwnd: HWND) -> bool {
    let current = std::env::current_exe().ok();
    let Some(exe) = exe.map(Path::to_path_buf).or(current.clone()) else { return false };
    let this = current.as_deref() == Some(exe.as_path());
    // a copy that never runs elevated starts through the Run entry; the logon task (the
    // installed copy's) is neither pointed at it nor removed
    if admin && this && unsafe_portable() {
        let ok = crate::util::set_run_entry(Some(&exe), on);
        refresh_task();
        return ok;
    }
    let elevated = is_elevated();
    // the task part, directly when allowed, otherwise through a UAC prompt
    let task = |want: bool| -> bool {
        if elevated && this {
            if want {
                create_task(&exe)
            } else {
                delete_task(&task_name())
            }
        } else {
            task_through_uac(&exe, want, hwnd)
        }
    };
    let ok = if admin {
        if on {
            let ok = task(true);
            if ok {
                crate::util::set_run_entry(None, false);
            }
            ok
        } else {
            let ok = !task_present() || task(false);
            crate::util::set_run_entry(None, false);
            ok
        }
    } else {
        let left = task_present() && !task(false);
        if left {
            crate::log!("autostart: the logon task could not be removed");
        }
        crate::util::set_run_entry(Some(&exe), wants_run_entry(on, left, left && task_starts(&exe)))
    };
    if admin && ok {
        TASK.store(on, Ordering::Relaxed);
    } else if !admin {
        refresh_task();
    }
    ok
}

/// Starting with Windows is on: the Run value or the logon task.
pub fn autostart_enabled() -> bool {
    crate::util::run_entry_exists() || task_present()
}

/// A copy that is not installed, in a folder any program can change (a ZIP opened in Explorer
/// runs from %TEMP%): it never runs with administrator rights.
pub fn unsafe_portable() -> bool {
    !crate::install::installed_here() && unsafe_location().is_some()
}

/// A file can be made in `dir` (tried, not read from the rights).
pub(crate) fn writable(dir: &Path) -> bool {
    let probe = dir.join(format!(".write-test-{}", std::process::id()));
    match std::fs::OpenOptions::new().write(true).create_new(true).open(&probe) {
        Ok(f) => {
            drop(f);
            let _ = std::fs::remove_file(&probe);
            true
        }
        Err(_) => false,
    }
}

/// The program folder when it is not one only administrators can change (any program could
/// swap the elevated copy), else None.
pub fn unsafe_location() -> Option<PathBuf> {
    static UNSAFE: std::sync::OnceLock<Option<PathBuf>> = std::sync::OnceLock::new();
    UNSAFE
        .get_or_init(|| {
            // outside Program Files always (with and without the rights alike: a folder of the
            // user's own with an administrators-only ACL is not told apart); inside it also when
            // this account can write there (a subfolder with loosened rights), seen only without them
            let dir = std::env::current_exe().ok()?.parent()?.to_path_buf();
            (!is_protected(&dir) || (!is_elevated() && writable(&dir))).then_some(dir)
        })
        .clone()
}

/// Wait (up to a minute) for process `pid` to end: the copy that restarted this one holds the
/// single-instance lock while it quits, which can take a while; given up sooner, none would run.
/// False when the process could not be opened (gone already, or no right to wait for it).
pub fn wait_for_pid(pid: u32) -> bool {
    unsafe {
        match OpenProcess(PROCESS_SYNCHRONIZE, false, pid) {
            Ok(h) => {
                let _ = WaitForSingleObject(h, 60_000);
                let _ = CloseHandle(h);
                true
            }
            Err(_) => false,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_logon_task_goes_only_when_the_option_is_off_for_sure() {
        // (elevated, run_as_admin, unread, unsafe_portable)
        assert!(task_gives_way(true, false, false, false));
        // the settings could not be read: the task the user wanted stays
        assert!(!task_gives_way(true, false, true, false));
        assert!(!task_gives_way(true, true, false, false));
        assert!(task_gives_way(true, true, false, true));
        assert!(!task_gives_way(false, false, false, true));
    }

    #[test]
    fn without_rights_it_starts_once_and_not_never() {
        assert!(wants_run_entry(true, false, false));
        // the task stayed and starts this copy: it does the start
        assert!(!wants_run_entry(true, true, true));
        // it starts another copy
        assert!(wants_run_entry(true, true, false));
        assert!(!wants_run_entry(false, true, false));
    }

    #[test]
    fn protected_folders_come_from_windows() {
        let pf = protected_dirs();
        assert!(pf.len() >= 2, "{pf:?}");
        assert!(is_protected(&pf[0].join("Gimbo Stats")));
        assert!(!is_protected(&std::env::temp_dir()));
        // a folder that only starts like Program Files is not inside it
        assert!(!is_protected(Path::new(&format!("{}x", pf[0].display()))));
        assert!(schtasks().is_file());
    }

    #[test]
    fn arguments_are_quoted_like_the_parser_expects() {
        assert_eq!(quote("--settings"), "--settings");
        assert_eq!(quote(r"C:\Users\a b\x"), r#""C:\Users\a b\x""#);
        assert_eq!(quote(r"C:\a b\"), r#""C:\a b\\""#);
        assert_eq!(quote(r#"say "hi""#), r#""say \"hi\"""#);
        assert_eq!(quote(""), r#""""#);
    }

    #[test]
    fn task_xml_escapes_and_runs_with_highest_privileges() {
        let x = task_xml(Path::new(r"C:\Program Files\A&B\GimboStats.exe"), "S-1-5-21-1", &["--home".into(), r"C:\t m".into()]);
        assert!(x.contains(r"<Command>C:\Program Files\A&amp;B\GimboStats.exe</Command>"));
        assert!(x.contains(r"<WorkingDirectory>C:\Program Files\A&amp;B</WorkingDirectory>"));
        assert!(x.contains(r#"<Arguments>--home &quot;C:\t m&quot;</Arguments>"#));
        assert!(x.contains("<RunLevel>HighestAvailable</RunLevel>"));
        assert!(x.contains("<ExecutionTimeLimit>PT0S</ExecutionTimeLimit>"));
        assert_eq!(x.matches("<UserId>S-1-5-21-1</UserId>").count(), 2);
    }
}

#[cfg(test)]
mod oem_tests {
    #[test]
    fn task_paths_with_garbled_characters_are_not_judged() {
        assert_eq!(super::oem_text(b"<Command>C:\\Apps\\x.exe</Command>"), "<Command>C:\\Apps\\x.exe</Command>");
        // (what schtasks writes for a path, read back twice, stays the same)
        let seen = |s: &str| super::oem_text(&super::oem_bytes(s));
        assert_eq!(seen(r"C:\Users\a\x.exe"), r"C:\Users\a\x.exe");
        assert_eq!(seen(&seen("C:\\Users\\\u{0141}ukasz \u{65E5}\\x.exe")), seen("C:\\Users\\\u{0141}ukasz \u{65E5}\\x.exe"));
        assert_eq!(seen(""), "");
        // the task of a user whose name the code page cannot write
        let exe = "C:\\Users\\\u{65E5}\u{672C}\\x.exe";
        assert!(super::same_command(&seen(exe), exe));
        assert!(super::same_command(r"c:\users\a\X.EXE", r"C:\Users\a\x.exe"));
        assert!(!super::same_command(r"C:\Users\b\x.exe", r"C:\Users\a\x.exe"));
        assert!(super::read_for_sure(r"C:\Users\Jürgen\x.exe"));
        assert!(!super::read_for_sure(r"C:\Users\J?rgen\x.exe"));
        assert!(!super::read_for_sure(""));
    }
}
