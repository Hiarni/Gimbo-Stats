//! Per-process figures through NtQuerySystemInformation(SystemProcessInformation).

use std::collections::HashMap;
use std::time::Instant;
use windows::Wdk::System::SystemInformation::{NtQuerySystemInformation, SystemProcessInformation};

#[repr(C)]
struct UnicodeString {
    length: u16,
    maximum_length: u16,
    buffer: *const u16,
}

/// Leading part of SYSTEM_PROCESS_INFORMATION (x64 layout); we never read past `write_transfer_count`.
#[repr(C)]
struct SystemProcessInformation {
    next_entry_offset: u32,
    number_of_threads: u32,
    working_set_private_size: i64,
    hard_fault_count: u32,
    number_of_threads_high_watermark: u32,
    cycle_time: u64,
    create_time: i64,
    user_time: i64,
    kernel_time: i64,
    image_name: UnicodeString,
    base_priority: i32,
    unique_process_id: usize,
    inherited_from_unique_process_id: usize,
    handle_count: u32,
    session_id: u32,
    unique_process_key: usize,
    peak_virtual_size: usize,
    virtual_size: usize,
    page_fault_count: u32,
    peak_working_set_size: usize,
    working_set_size: usize,
    quota_peak_paged_pool_usage: usize,
    quota_paged_pool_usage: usize,
    quota_peak_non_paged_pool_usage: usize,
    quota_non_paged_pool_usage: usize,
    pagefile_usage: usize,
    peak_pagefile_usage: usize,
    private_page_count: usize,
    read_operation_count: i64,
    write_operation_count: i64,
    other_operation_count: i64,
    read_transfer_count: i64,
    write_transfer_count: i64,
    other_transfer_count: i64,
}

/// One process of a snapshot (the memory-growth rule and the camera / microphone watch).
#[derive(Clone, Debug, PartialEq)]
pub struct Entry {
    pub pid: u32,
    pub name: String,
    /// committed private memory (Task Manager's "commit size"), bytes: grows with a leak even
    /// when Windows trims the working set
    pub commit: u64,
    /// start time, FILETIME (100 ns since 1601)
    pub created: i64,
}

fn query(buf: &mut Vec<u8>) -> bool {
    for _ in 0..4 {
        let mut ret = 0u32;
        let status = unsafe { NtQuerySystemInformation(SystemProcessInformation, buf.as_mut_ptr() as *mut _, buf.len() as u32, &mut ret) };
        if status.is_ok() {
            return true;
        }
        let Some(size) = next_size(status.0, ret as usize, buf.len()) else { return false };
        buf.resize(size, 0);
    }
    false
}

/// The size to try next; None when the buffer was not the problem (out of memory: a larger one
/// would only make it worse).
fn next_size(status: i32, needed: usize, len: usize) -> Option<usize> {
    const STATUS_INFO_LENGTH_MISMATCH: i32 = 0xC000_0004_u32 as i32;
    (status == STATUS_INFO_LENGTH_MISMATCH).then(|| needed.max(len * 2) + 64 * 1024)
}

/// The records of a filled `buf`, one per process, with its image name (None for the idle
/// process and System, which have none).
fn walk(buf: &[u8], mut f: impl FnMut(&SystemProcessInformation, Option<String>)) {
    let mut off = 0usize;
    while off + std::mem::size_of::<SystemProcessInformation>() <= buf.len() {
        let p = unsafe { &*(buf.as_ptr().add(off) as *const SystemProcessInformation) };
        let name = (!p.image_name.buffer.is_null() && p.image_name.length > 0)
            .then(|| String::from_utf16_lossy(unsafe { std::slice::from_raw_parts(p.image_name.buffer, (p.image_name.length / 2) as usize) }));
        f(p, name);
        if p.next_entry_offset == 0 {
            break;
        }
        off += p.next_entry_offset as usize;
    }
}

/// Every process now (`buf` is grown as needed).
pub fn entries(buf: &mut Vec<u8>) -> Vec<Entry> {
    if buf.is_empty() {
        buf.resize(512 * 1024, 0);
    }
    let mut out = Vec::new();
    if !query(buf) {
        return out;
    }
    walk(buf, |p, name| {
        let pid = p.unique_process_id as u32;
        if let (true, Some(name)) = (pid != 0, name) {
            out.push(Entry { pid, name, commit: p.private_page_count as u64, created: p.create_time });
        }
    });
    out
}

#[derive(Clone, Debug, Default)]
pub struct ProcInfo {
    pub pid: u32,
    pub name: String,
    /// 0..1 of the whole machine
    pub cpu: f32,
    /// private working set, bytes
    pub mem: u64,
    /// read + write transfer, bytes/s (all I/O the process does: files, pipes, sockets)
    pub io: f64,
    /// network bytes/s received and sent (only while the trace session runs, see netproc)
    pub rx: f64,
    pub tx: f64,
    /// 0..1 of the graphics card (only while something asks for it, see `Processes::gpu_load`)
    pub gpu: f32,
    /// when the process started (100 ns since 1601): with the pid it names this process, not a
    /// later one that was given the same pid
    pub created: i64,
    /// processes of this name merged into the row (pid and start time are the first one's)
    pub count: u32,
}

pub struct Processes {
    /// (pid, create time) -> (cpu time, read+write transfer bytes, network bytes received, sent)
    prev: HashMap<(u32, i64), (i64, i64, u64, u64)>,
    prev_at: Option<Instant>,
    buf: Vec<u8>,
    cores: usize,
    /// rows per list
    pub top_n: usize,
    pub top_cpu: Vec<ProcInfo>,
    pub top_mem: Vec<ProcInfo>,
    pub top_io: Vec<ProcInfo>,
    /// None while there are no network figures per process (no administrator rights)
    pub top_net: Option<Vec<ProcInfo>>,
    pub top_gpu: Vec<ProcInfo>,
    /// each process's load on the graphics card (`Pdh::gpu_procs`), set before `update`
    pub gpu_load: HashMap<u32, f32>,
    /// app name -> when it last read or wrote: it stays in the disk list a little longer
    io_seen: HashMap<String, Instant>,
    /// the same for the network list
    net_seen: HashMap<String, Instant>,
    gpu_seen: HashMap<String, Instant>,
    /// sum of every process's private working set, bytes
    pub mem_total: u64,
}

/// How long an app stays in the disk list after its last read or write (likewise network and GPU) (no rows that blink in
/// and out with every short burst).
const IO_HOLD: std::time::Duration = std::time::Duration::from_secs(6);

impl Processes {
    pub fn new(cores: usize, top_n: usize) -> Self {
        // the process times count every processor group, the core list only the first (at most
        // 64): over 64 threads a process share needs all of them as its whole
        let all = unsafe { windows::Win32::System::Threading::GetActiveProcessorCount(windows::Win32::System::Threading::ALL_PROCESSOR_GROUPS) } as usize;
        let cores = cores.max(all);
        Self {
            prev: HashMap::new(),
            prev_at: None,
            buf: vec![0; 512 * 1024],
            cores: cores.max(1),
            top_n: top_n.max(1),
            top_cpu: Vec::new(),
            top_mem: Vec::new(),
            top_io: Vec::new(),
            top_net: None,
            top_gpu: Vec::new(),
            gpu_load: HashMap::new(),
            io_seen: HashMap::new(),
            net_seen: HashMap::new(),
            gpu_seen: HashMap::new(),
            mem_total: 0,
        }
    }

    pub fn reset(&mut self) {
        self.prev.clear();
        self.prev_at = None;
        // (the window before this one: those programs may be done with the card)
        self.gpu_load.clear();
    }

    pub fn update(&mut self) {
        if !query(&mut self.buf) {
            return;
        }
        let now = Instant::now();
        let dt = self.prev_at.map(|t| now.duration_since(t).as_secs_f64()).unwrap_or(0.0);
        let net = super::netproc::totals();
        let mut cur: HashMap<(u32, i64), (i64, i64, u64, u64)> = HashMap::new();
        let mut all: Vec<ProcInfo> = Vec::new();
        let (prev, cores, gpu) = (&self.prev, self.cores, &self.gpu_load);
        walk(&self.buf, |p, name| {
            let pid = p.unique_process_id as u32;
            let name = name.unwrap_or_else(|| if pid == 0 { "System Idle".into() } else { "System".into() });
            let t = p.kernel_time + p.user_time;
            let xfer = p.read_transfer_count.saturating_add(p.write_transfer_count);
            let key = (pid, p.create_time);
            let (nrx, ntx) = net.as_ref().and_then(|n| n.get(&pid)).copied().unwrap_or((0, 0));
            let (cpu, io, rx, tx) = match (prev.get(&key), dt > 0.0) {
                (Some((pt, px, prx, ptx)), true) => (
                    ((t - pt) as f64 / 1e7 / dt / cores as f64).clamp(0.0, 1.0) as f32,
                    ((xfer - px).max(0) as f64 / dt),
                    nrx.saturating_sub(*prx) as f64 / dt,
                    ntx.saturating_sub(*ptx) as f64 / dt,
                ),
                _ => (0.0, 0.0, 0.0, 0.0),
            };
            cur.insert(key, (t, xfer, nrx, ntx));
            if pid != 0 {
                all.push(ProcInfo { pid, name, cpu, mem: p.working_set_private_size.max(0) as u64, io, rx, tx, gpu: gpu.get(&pid).copied().unwrap_or(0.0), created: p.create_time, count: 1 });
            }
        });
        if net.is_some() {
            super::netproc::retain(&cur.keys().map(|k| k.0).collect());
        }
        self.prev = cur;
        self.prev_at = Some(now);

        self.mem_total = all.iter().map(|p| p.mem).sum();
        // merge same-name processes (browser tabs etc.) into one row per app
        let mut merged: HashMap<String, ProcInfo> = HashMap::new();
        for p in all {
            let e = merged.entry(p.name.clone()).or_insert(ProcInfo { pid: p.pid, name: p.name.clone(), created: p.created, ..Default::default() });
            e.count += 1;
            e.cpu += p.cpu;
            e.mem += p.mem;
            e.io += p.io;
            e.rx += p.rx;
            e.tx += p.tx;
            e.gpu = (e.gpu + p.gpu).min(1.0);
        }
        let n = self.top_n;
        let mut v: Vec<ProcInfo> = merged.into_values().collect();
        sort_steady(&mut v, |a, b| b.cpu.partial_cmp(&a.cpu).unwrap_or(std::cmp::Ordering::Equal));
        self.top_cpu = v.iter().take(n).cloned().collect();
        sort_steady(&mut v, |a, b| b.mem.cmp(&a.mem));
        self.top_mem = v.iter().take(n).cloned().collect();
        self.top_io = top_active(&v, &mut self.io_seen, now, n, |p| p.io);
        self.top_net = net.map(|_| top_active(&v, &mut self.net_seen, now, n, |p| p.rx + p.tx));
        self.top_gpu = top_active(&v, &mut self.gpu_seen, now, n, |p| p.gpu as f64);
    }
}

/// Sorted by `by`, equal ones by name: they come out of a hash map in another order each time and
/// would swap places in the list with every sample.
fn sort_steady(v: &mut [ProcInfo], by: impl Fn(&ProcInfo, &ProcInfo) -> std::cmp::Ordering) {
    v.sort_by(|a, b| by(a, b).then_with(|| a.name.cmp(&b.name)));
}

/// The busiest apps on the disks, the network or the graphics card (`rate`): those busy now, by rate, then those that
/// were in the last seconds (most recent first, at their current rate), so a list does not blink.
fn top_active(v: &[ProcInfo], seen: &mut HashMap<String, Instant>, now: Instant, n: usize, rate: fn(&ProcInfo) -> f64) -> Vec<ProcInfo> {
    for p in v.iter().filter(|p| rate(p) > 0.0) {
        seen.insert(p.name.clone(), now);
    }
    seen.retain(|_, t| now.duration_since(*t) < IO_HOLD);
    let mut out: Vec<ProcInfo> = v.iter().filter(|p| seen.contains_key(&p.name)).cloned().collect();
    out.sort_by(|a, b| {
        rate(b).partial_cmp(&rate(a))
            .unwrap_or(std::cmp::Ordering::Equal)
            .then_with(|| seen[&b.name].cmp(&seen[&a.name]))
            .then_with(|| a.name.cmp(&b.name))
    });
    out.truncate(n);
    out
}

/// Terminate `pid` started at `created`. False when Windows refuses (system and other users'
/// processes need elevation) or the process ended: its pid may belong to another program by now.
pub fn kill(pid: u32, created: i64) -> bool {
    use windows::Win32::Foundation::{CloseHandle, FILETIME};
    use windows::Win32::System::Threading::{GetProcessTimes, OpenProcess, TerminateProcess, PROCESS_QUERY_LIMITED_INFORMATION, PROCESS_TERMINATE};
    unsafe {
        let Ok(h) = OpenProcess(PROCESS_TERMINATE | PROCESS_QUERY_LIMITED_INFORMATION, false, pid) else { return false };
        let (mut start, mut exit, mut kernel, mut user) = (FILETIME::default(), FILETIME::default(), FILETIME::default(), FILETIME::default());
        let same = GetProcessTimes(h, &mut start, &mut exit, &mut kernel, &mut user).is_ok() && ((start.dwHighDateTime as i64) << 32 | start.dwLowDateTime as i64) == created;
        let ok = same && TerminateProcess(h, 1).is_ok();
        let _ = CloseHandle(h);
        ok
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::Duration;

    fn p(name: &str, io: f64) -> ProcInfo {
        ProcInfo { pid: name.len() as u32, name: name.to_string(), io, ..Default::default() }
    }

    #[test]
    fn equal_apps_keep_their_places() {
        let by = |a: &ProcInfo, b: &ProcInfo| b.io.partial_cmp(&a.io).unwrap();
        for order in [["c", "a", "top", "b"], ["b", "top", "c", "a"]] {
            let mut v: Vec<ProcInfo> = order.iter().map(|n| p(n, if *n == "top" { 5.0 } else { 0.0 })).collect();
            sort_steady(&mut v, by);
            assert_eq!(v.iter().map(|p| p.name.as_str()).collect::<Vec<_>>(), ["top", "a", "b", "c"]);
        }
    }

    #[test]
    fn the_buffer_grows_only_when_it_is_too_small() {
        assert_eq!(next_size(0xC000_0004_u32 as i32, 900_000, 100_000), Some(900_000 + 64 * 1024));
        assert_eq!(next_size(0xC000_0004_u32 as i32, 0, 100_000), Some(200_000 + 64 * 1024));
        // STATUS_INSUFFICIENT_RESOURCES
        assert_eq!(next_size(0xC000_009A_u32 as i32, 0, 100_000), None);
    }

    #[test]
    fn disk_list_holds_apps_for_a_few_seconds() {
        let mut seen = HashMap::new();
        let t0 = Instant::now();
        let v = vec![p("a", 0.0), p("b", 500.0), p("c", 100.0)];
        let names = |l: &[ProcInfo]| l.iter().map(|p| p.name.clone()).collect::<Vec<_>>();
        assert_eq!(names(&top_active(&v, &mut seen, t0, 5, |p| p.io)), ["b", "c"]);
        // b goes quiet: it stays, below the app that is busy now
        let v = vec![p("a", 0.0), p("b", 0.0), p("c", 50.0)];
        assert_eq!(names(&top_active(&v, &mut seen, t0 + Duration::from_secs(2), 5, |p| p.io)), ["c", "b"]);
        // past the hold it leaves; the row count is capped
        let v = vec![p("a", 10.0), p("b", 0.0), p("c", 50.0)];
        assert_eq!(names(&top_active(&v, &mut seen, t0 + Duration::from_secs(9), 1, |p| p.io)), ["c"]);
        assert_eq!(names(&top_active(&v, &mut seen, t0 + Duration::from_secs(9), 5, |p| p.io)), ["c", "a"]);
    }
}
