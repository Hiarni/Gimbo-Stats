//! The public (external) IPv4 address. On by default (the settings turn it off); it is asked from
//! Cloudflare (https://1.1.1.1/cdn-cgi/trace, the line `ip=…`) only while the network popup is
//! open, at most every few minutes and again after the network changed. Nothing else is sent.

use crate::util::{pcwstr, wide};
use std::sync::Mutex;
use std::time::{Duration, Instant};
use windows::Win32::Networking::WinHttp::*;

/// how long a fetched address counts as current
const MAX_AGE: Duration = Duration::from_secs(5 * 60);
/// after a failed attempt: wait this long before the next one
const RETRY: Duration = Duration::from_secs(60);

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Status {
    /// the last address fetched
    pub ip: Option<String>,
    /// a request is under way
    pub fetching: bool,
    /// the last request failed (no connection, blocked)
    pub failed: bool,
}

struct State {
    status: Status,
    /// when the last request finished (successful or not)
    at: Option<Instant>,
    /// counts network changes and resets: a request started before one is not taken over
    gen: u32,
}

static STATE: Mutex<State> = Mutex::new(State { status: Status { ip: None, fetching: false, failed: false }, at: None, gen: 0 });

pub fn status() -> Status {
    STATE.lock().map(|s| s.status.clone()).unwrap_or_default()
}

/// The network changed (another adapter, another address): the next look asks again.
pub fn invalidate() {
    if let Ok(mut s) = STATE.lock() {
        s.at = None;
        s.gen = s.gen.wrapping_add(1);
        // the address of the network before must not stay on screen as the current one
        s.status.ip = None;
    }
}

/// A click on "try again": the failure no longer holds the next request back.
pub fn clear_failed() {
    if let Ok(mut s) = STATE.lock() {
        if s.status.failed {
            s.status.failed = false;
            s.at = None;
        }
    }
}

/// Forget the address (the option was turned off).
pub fn clear() {
    if let Ok(mut s) = STATE.lock() {
        s.status.ip = None;
        s.status.failed = false;
        s.at = None;
        s.gen = s.gen.wrapping_add(1);
    }
}

/// Called while the network popup is open and the option is on: starts a request on a worker
/// thread when the address is missing or old. `done` runs on that thread when it finished (to
/// redraw the popup).
pub fn refresh(done: impl FnOnce() + Send + 'static) {
    let gen = {
        let Ok(mut s) = STATE.lock() else { return };
        if s.status.fetching {
            return;
        }
        let wait = if s.status.failed { RETRY } else { MAX_AGE };
        if s.at.is_some_and(|at| at.elapsed() < wait) {
            return;
        }
        s.status.fetching = true;
        s.gen
    };
    let started = std::thread::Builder::new().name("extip".into()).spawn(move || {
        let ip = fetch();
        if let Ok(mut s) = STATE.lock() {
            s.status.fetching = false;
            // the network changed (a VPN came up) or the option went off meanwhile: the answer
            // may be the old address, the next look asks again
            if s.gen == gen {
                s.status.failed = ip.is_none();
                if ip.is_some() {
                    s.status.ip = ip;
                }
                s.at = Some(Instant::now());
            }
        }
        done();
    });
    if started.is_err() {
        // no thread, no answer: "fetching" would stay on for the whole session
        if let Ok(mut s) = STATE.lock() {
            s.status.fetching = false;
        }
    }
}

/// The `ip=` line of Cloudflare's trace page.
fn parse(body: &str) -> Option<String> {
    let ip = body.lines().find_map(|l| l.strip_prefix("ip="))?.trim();
    ip.parse::<std::net::IpAddr>().ok().map(|a| a.to_string())
}

struct Handle(*mut core::ffi::c_void);

impl Drop for Handle {
    fn drop(&mut self) {
        if !self.0.is_null() {
            unsafe {
                let _ = WinHttpCloseHandle(self.0);
            }
        }
    }
}

/// Through the proxy Windows finds, else directly: a proxy setting that does not work (a PAC
/// script of an old network, a security tool's) would leave the address "not reachable".
fn fetch() -> Option<String> {
    fetch_via(WINHTTP_ACCESS_TYPE_AUTOMATIC_PROXY).or_else(|| fetch_via(WINHTTP_ACCESS_TYPE_NO_PROXY))
}

fn fetch_via(access: WINHTTP_ACCESS_TYPE) -> Option<String> {
    unsafe {
        let agent = wide("Gimbo Stats");
        let session = Handle(WinHttpOpen(pcwstr(&agent), access, None, None, 0));
        if session.0.is_null() {
            return None;
        }
        let _ = WinHttpSetTimeouts(session.0, 5000, 5000, 5000, 5000);
        let host = wide("1.1.1.1");
        let connect = Handle(WinHttpConnect(session.0, pcwstr(&host), 443, 0));
        if connect.0.is_null() {
            return None;
        }
        let verb = wide("GET");
        let path = wide("/cdn-cgi/trace");
        let request = Handle(WinHttpOpenRequest(connect.0, pcwstr(&verb), pcwstr(&path), None, None, std::ptr::null(), WINHTTP_FLAG_SECURE));
        if request.0.is_null() {
            return None;
        }
        WinHttpSendRequest(request.0, None, None, 0, 0, 0).ok()?;
        WinHttpReceiveResponse(request.0, std::ptr::null_mut()).ok()?;
        let mut code = 0u32;
        let mut len = 4u32;
        let mut index = 0u32;
        WinHttpQueryHeaders(request.0, WINHTTP_QUERY_STATUS_CODE | WINHTTP_QUERY_FLAG_NUMBER, None, Some(&mut code as *mut u32 as *mut _), &mut len, &mut index).ok()?;
        if code != 200 {
            return None;
        }
        let mut body = Vec::new();
        // the 5 s limits hold per call: a server that sends a byte every few seconds would keep
        // the address at "asking" for hours
        let until = Instant::now() + std::time::Duration::from_secs(20);
        loop {
            if Instant::now() > until {
                return None;
            }
            let mut avail = 0u32;
            WinHttpQueryDataAvailable(request.0, &mut avail).ok()?;
            if avail == 0 || body.len() > 64 * 1024 {
                break;
            }
            let mut buf = vec![0u8; avail as usize];
            let mut read = 0u32;
            WinHttpReadData(request.0, buf.as_mut_ptr() as *mut _, avail, &mut read).ok()?;
            if read == 0 {
                break;
            }
            body.extend_from_slice(&buf[..read as usize]);
        }
        parse(&String::from_utf8_lossy(&body))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_the_trace() {
        let body = "fl=123\nh=1.1.1.1\nip=203.0.113.47\nts=1.2\nvisit_scheme=https\n";
        assert_eq!(parse(body).as_deref(), Some("203.0.113.47"));
        assert_eq!(parse("ip=not an ip\n"), None);
        assert_eq!(parse("h=x\n"), None);
    }

    #[test]
    #[ignore = "asks Cloudflare over the network"]
    fn fetches_the_address() {
        assert!(fetch().is_some());
    }
}
