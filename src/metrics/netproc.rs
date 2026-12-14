//! Network bytes per process from the kernel's network events (ETW provider
//! Microsoft-Windows-Kernel-Network), the way Resource Monitor counts them. A real-time session
//! runs only while the network window is open and only with administrator rights (Windows allows
//! trace sessions to administrators); without them the network window shows a hint instead.
//! Traffic to the machine itself (127.0.0.1, ::1) is left out, as the adapters do not see it.

use std::collections::HashMap;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::Mutex;
use windows::core::{GUID, PCWSTR, PWSTR};
use windows::Win32::System::Diagnostics::Etw::{
    CloseTrace, ControlTraceW, EnableTraceEx2, OpenTraceW, ProcessTrace, StartTraceW, CONTROLTRACE_HANDLE, EVENT_CONTROL_CODE_ENABLE_PROVIDER,
    EVENT_RECORD, EVENT_TRACE_CONTROL_STOP, EVENT_TRACE_LOGFILEW, EVENT_TRACE_PROPERTIES, EVENT_TRACE_REAL_TIME_MODE, PROCESS_TRACE_MODE_EVENT_RECORD,
    PROCESS_TRACE_MODE_REAL_TIME, TRACE_LEVEL_INFORMATION, WNODE_FLAG_TRACED_GUID,
};

/// Microsoft-Windows-Kernel-Network
const PROVIDER: GUID = GUID::from_u128(0x7dd42a49_5329_4832_8dfd_43d979153a88);
/// KERNEL_NETWORK_KEYWORD_IPV4 | _IPV6
const KEYWORDS: u64 = 0x10 | 0x20;

/// pid -> (bytes received, bytes sent) since the session started
static TOTALS: Mutex<Option<HashMap<u32, (u64, u64)>>> = Mutex::new(None);
static RUNNING: AtomicBool = AtomicBool::new(false);
/// Which start the reader thread belongs to: an old reader ending must not touch a newer session.
static GENERATION: AtomicU64 = AtomicU64::new(0);
/// After a failure the next try waits a minute (no attempt and log line every second).
static RETRY_AT: Mutex<Option<std::time::Instant>> = Mutex::new(None);

fn failed(what: &str) {
    crate::log!("network per process: {what}; trying again in a minute");
    *RETRY_AT.lock().unwrap_or_else(|e| e.into_inner()) = Some(std::time::Instant::now() + std::time::Duration::from_secs(60));
}

/// At start, with admin rights: a session left running by an instance that crashed or was
/// killed (it would go on collecting every packet until the next reboot).
pub fn stop_stale() {
    if crate::admin::is_elevated() {
        stop_session(&session_name());
    }
}

fn session_name() -> Vec<u16> {
    let name = match crate::util::instance_tag() {
        Some(tag) => format!("GimboStats-Net-{tag}"),
        None => "GimboStats-Net".to_string(),
    };
    crate::util::wide(&name)
}

/// EVENT_TRACE_PROPERTIES with room for the session name after it, as the API wants it.
/// evntrace.h: FlushTimer counts milliseconds (Windows 8 and later); not in the windows crate.
const EVENT_TRACE_USE_MS_FLUSH_TIMER: u32 = 0x10;

fn properties(name: &[u16]) -> Vec<u64> {
    let size = std::mem::size_of::<EVENT_TRACE_PROPERTIES>() + name.len() * 2;
    let mut buf = vec![0u64; size.div_ceil(8)];
    let p = buf.as_mut_ptr() as *mut EVENT_TRACE_PROPERTIES;
    unsafe {
        (*p).Wnode.BufferSize = size as u32;
        (*p).Wnode.Flags = WNODE_FLAG_TRACED_GUID;
        (*p).Wnode.ClientContext = 1; // QueryPerformanceCounter time stamps
        // events reach the reader every 250 ms, not once a second: the list fills soon after opening
        (*p).LogFileMode = EVENT_TRACE_REAL_TIME_MODE | EVENT_TRACE_USE_MS_FLUSH_TIMER;
        (*p).FlushTimer = 250;
        (*p).LoggerNameOffset = std::mem::size_of::<EVENT_TRACE_PROPERTIES>() as u32;
    }
    buf
}

fn stop_session(name: &[u16]) {
    let mut props = properties(name);
    unsafe {
        let _ = ControlTraceW(CONTROLTRACE_HANDLE { Value: 0 }, PCWSTR(name.as_ptr()), props.as_mut_ptr() as *mut _, EVENT_TRACE_CONTROL_STOP);
    }
}

/// Run the session while `on` (and the process is elevated), stop it otherwise. Cheap to call on
/// every tick.
pub fn set_active(on: bool) {
    let on = on && crate::admin::is_elevated();
    if on == RUNNING.load(Ordering::Relaxed) {
        return;
    }
    if on && RETRY_AT.lock().unwrap_or_else(|e| e.into_inner()).is_some_and(|t| std::time::Instant::now() < t) {
        return;
    }
    let name = session_name();
    if !on {
        // ProcessTrace on the reader thread returns once the session is gone
        RUNNING.store(false, Ordering::Relaxed);
        stop_session(&name);
        *TOTALS.lock().unwrap_or_else(|e| e.into_inner()) = None;
        return;
    }
    // a session of the same name left by an instance that did not end cleanly
    stop_session(&name);
    let mut props = properties(&name);
    let mut handle = CONTROLTRACE_HANDLE::default();
    let err = unsafe { StartTraceW(&mut handle, PCWSTR(name.as_ptr()), props.as_mut_ptr() as *mut _) };
    if err.is_err() {
        failed(&format!("no trace session ({})", err.0));
        return;
    }
    let err = unsafe { EnableTraceEx2(handle, &PROVIDER, EVENT_CONTROL_CODE_ENABLE_PROVIDER.0, TRACE_LEVEL_INFORMATION as u8, KEYWORDS, 0, 0, None) };
    if err.is_err() {
        failed(&format!("provider not enabled ({})", err.0));
        stop_session(&name);
        return;
    }
    *TOTALS.lock().unwrap_or_else(|e| e.into_inner()) = Some(HashMap::new());
    // the new number first: a reader of the old session that ends right now no longer counts
    let generation = GENERATION.fetch_add(1, Ordering::SeqCst) + 1;
    RUNNING.store(true, Ordering::Relaxed);
    std::thread::spawn(move || {
        // the reader ended while the session should still run (opening failed, stopped from
        // outside): marked as stopped, tried again a minute later
        let ended = |what: &str| {
            if GENERATION.load(Ordering::SeqCst) == generation && RUNNING.swap(false, Ordering::Relaxed) {
                *TOTALS.lock().unwrap_or_else(|e| e.into_inner()) = None;
                // the session itself may still run without a reader: nothing else would stop it
                stop_session(&session_name());
                failed(what);
            }
        };
        let mut name = name;
        let mut log = EVENT_TRACE_LOGFILEW { LoggerName: PWSTR(name.as_mut_ptr()), ..Default::default() };
        log.Anonymous1.ProcessTraceMode = PROCESS_TRACE_MODE_REAL_TIME | PROCESS_TRACE_MODE_EVENT_RECORD;
        log.Anonymous2.EventRecordCallback = Some(on_event);
        unsafe {
            let h = OpenTraceW(&mut log);
            if h.Value == u64::MAX {
                ended("session not opened");
                return;
            }
            let _ = ProcessTrace(&[h], None, None);
            let _ = CloseTrace(h);
            ended("session ended");
        }
    });
}

/// Stop the session for good (at exit: a real-time session would outlive the process).
pub fn stop() {
    set_active(false);
}

/// Bytes per pid since the session started; None while it does not run (no rights, closed).
pub fn totals() -> Option<HashMap<u32, (u64, u64)>> {
    TOTALS.lock().unwrap_or_else(|e| e.into_inner()).clone()
}

/// Forget processes that have ended.
pub fn retain(alive: &std::collections::HashSet<u32>) {
    if let Some(t) = TOTALS.lock().unwrap_or_else(|e| e.into_inner()).as_mut() {
        t.retain(|pid, _| alive.contains(pid));
    }
}

unsafe extern "system" fn on_event(rec: *mut EVENT_RECORD) {
    let rec = &*rec;
    if rec.EventHeader.ProviderId != PROVIDER || rec.UserData.is_null() {
        return;
    }
    let data = std::slice::from_raw_parts(rec.UserData as *const u8, rec.UserDataLength as usize);
    if let Some((pid, rx, tx)) = parse(rec.EventHeader.EventDescriptor.Id, data) {
        if let Some(t) = TOTALS.lock().unwrap_or_else(|e| e.into_inner()).as_mut() {
            let e = t.entry(pid).or_insert((0, 0));
            e.0 += rx;
            e.1 += tx;
        }
    }
}

/// (pid, bytes received, bytes sent) of a TCP / UDP send or receive event. The payload starts
/// with PID and size (both u32), then the destination address (IPv4: 4 bytes, IPv6: 16).
fn parse(id: u16, data: &[u8]) -> Option<(u32, u64, u64)> {
    let (send, v6) = match id {
        10 | 42 => (true, false),  // TCP / UDP send, IPv4
        11 | 43 => (false, false), // TCP / UDP receive, IPv4
        26 | 58 => (true, true),
        27 | 59 => (false, true),
        _ => return None,
    };
    let u32_at = |o: usize| data.get(o..o + 4).map(|b| u32::from_le_bytes([b[0], b[1], b[2], b[3]]));
    let (pid, size) = (u32_at(0)?, u32_at(4)? as u64);
    let loopback = if v6 { data.get(8..24)? == [0u8, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1] } else { *data.get(8)? == 127 };
    if loopback || pid == 0 {
        return None;
    }
    Some(if send { (pid, 0, size) } else { (pid, size, 0) })
}

#[cfg(test)]
mod tests {
    use super::parse;

    /// Needs administrator rights: `GimboStats-….exe live_trace --ignored --nocapture` elevated.
    #[test]
    #[ignore]
    fn live_trace_counts_own_traffic() {
        assert!(crate::admin::is_elevated(), "run elevated");
        super::set_active(true);
        std::thread::sleep(std::time::Duration::from_millis(300));
        // 192.0.2.1 is a documentation address: the packets leave through the gateway and vanish
        let sock = std::net::UdpSocket::bind("0.0.0.0:0").unwrap();
        for _ in 0..20 {
            let _ = sock.send_to(&[0u8; 1000], "192.0.2.1:9");
        }
        // shortly after: the session hands events over every 250 ms
        std::thread::sleep(std::time::Duration::from_millis(600));
        let t = super::totals().expect("session runs");
        super::stop();
        let own = t.get(&std::process::id()).copied().unwrap_or_default();
        println!("processes seen: {}, own (rx, tx): {own:?}", t.len());
        assert!(own.1 >= 20_000, "own bytes sent: {own:?}");
        assert!(super::totals().is_none());
    }

    fn payload(pid: u32, size: u32, addr: &[u8]) -> Vec<u8> {
        let mut v = pid.to_le_bytes().to_vec();
        v.extend(size.to_le_bytes());
        v.extend(addr);
        v.extend([0u8; 12]);
        v
    }

    #[test]
    fn send_and_receive_count_per_direction_without_loopback() {
        assert_eq!(parse(10, &payload(42, 1500, &[8, 8, 8, 8])), Some((42, 0, 1500)));
        assert_eq!(parse(43, &payload(42, 512, &[192, 168, 1, 2])), Some((42, 512, 0)));
        assert_eq!(parse(11, &payload(42, 512, &[127, 0, 0, 1])), None);
        let mut v6 = [0u8; 16];
        v6[0] = 0x20;
        assert_eq!(parse(27, &payload(7, 100, &v6)), Some((7, 100, 0)));
        v6 = [0; 16];
        v6[15] = 1;
        assert_eq!(parse(26, &payload(7, 100, &v6)), None);
        // other events and short payloads are ignored
        assert_eq!(parse(12, &payload(42, 1, &[1, 1, 1, 1])), None);
        assert_eq!(parse(10, &[1, 0, 0]), None);
    }
}
