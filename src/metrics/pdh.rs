//! Performance-counter based metrics: disk throughput, GPU utilisation (the same "GPU Engine"
//! counters Task Manager reads) and CPU utility (Task Manager's CPU figure on Windows 10/11:
//! busy time scaled by the current clock, so turbo and power saving are accounted for).

use crate::util::{pcwstr, wide};
use std::collections::HashMap;
use windows::Win32::System::Performance::*;

/// PDH_FMT_DOUBLE | PDH_FMT_NOCAP100 (0x8000, pdh.h; not in the windows crate): doubles,
/// percentages not capped at 100.
const FMT: PDH_FMT = PDH_FMT(PDH_FMT_DOUBLE.0 | 0x0000_8000);

pub struct Pdh {
    query: isize,
    disk_read: Option<isize>,
    disk_write: Option<isize>,
    gpu: Option<isize>,
    /// per-instance "PhysicalDisk(*)" counters for the popup
    disk_read_all: Option<isize>,
    disk_write_all: Option<isize>,
    /// "Processor Information(*)": current performance in % of the base clock, and the base clock
    cpu_perf: Option<isize>,
    cpu_base: Option<isize>,
    /// "% Processor Utility", total and per logical processor
    cpu_util_total: Option<isize>,
    cpu_util_all: Option<isize>,
    /// "GPU Adapter Memory(*)\Dedicated Usage": video memory in use on each adapter, by every
    /// program (DXGI only reports the asking program's own)
    gpu_mem: Option<isize>,
    pub disk_read_bps: f64,
    pub disk_write_bps: f64,
    /// None when GPU counters are unavailable (VMs, old drivers).
    pub gpu_pct: Option<f32>,
    /// The card the GPU windows name ("luid_0x…_0x…"): its load only, not an integrated GPU's
    /// playing a video beside it. Empty: every adapter.
    pub gpu_luid: String,
    /// `gpu_luid` was found in the memory counter (its name matches the counters')
    gpu_seen: Option<String>,
    /// load of each process on the card (0..1), filled while `per_process` is on
    pub gpu_procs: HashMap<u32, f32>,
    pub per_process: bool,
}

impl Pdh {
    pub fn new() -> Option<Self> {
        unsafe {
            let mut query = 0isize;
            if PdhOpenQueryW(None, 0, &mut query) != 0 {
                return None;
            }
            let add = |path: &str| -> Option<isize> {
                let mut c = 0isize;
                let p = wide(path);
                if PdhAddEnglishCounterW(query, pcwstr(&p), 0, &mut c) == 0 { Some(c) } else { None }
            };
            // each counter on its own: a machine without one object (a VM without PhysicalDisk,
            // damaged counter registry) still gets the others
            let disk_read = add(r"\PhysicalDisk(_Total)\Disk Read Bytes/sec");
            let disk_write = add(r"\PhysicalDisk(_Total)\Disk Write Bytes/sec");
            let disk_read_all = add(r"\PhysicalDisk(*)\Disk Read Bytes/sec");
            let disk_write_all = add(r"\PhysicalDisk(*)\Disk Write Bytes/sec");
            let cpu_perf = add(r"\Processor Information(*)\% Processor Performance");
            let cpu_base = add(r"\Processor Information(*)\Processor Frequency");
            let cpu_util_total = add(r"\Processor Information(_Total)\% Processor Utility");
            let cpu_util_all = add(r"\Processor Information(*)\% Processor Utility");
            let gpu = add(r"\GPU Engine(*)\Utilization Percentage");
            let gpu_mem = add(r"\GPU Adapter Memory(*)\Dedicated Usage");
            if gpu.is_none() {
                crate::log!("GPU Engine counters unavailable; gpu widget will show --");
            }
            if [disk_read, disk_write, disk_read_all, disk_write_all, cpu_perf, cpu_base, cpu_util_total, cpu_util_all, gpu].iter().all(|c| c.is_none()) {
                crate::log!("no performance counters available");
                PdhCloseQuery(query);
                return None;
            }
            let _ = PdhCollectQueryData(query);
            Some(Self { query, disk_read, disk_write, gpu, disk_read_all, disk_write_all, cpu_perf, cpu_base, cpu_util_total, cpu_util_all, gpu_mem, disk_read_bps: 0.0, disk_write_bps: 0.0, gpu_pct: None, gpu_luid: String::new(), gpu_seen: None, gpu_procs: HashMap::new(), per_process: false })
        }
    }

    /// Dedicated video memory in use on the adapter `luid` ("luid_0x…_0x…"), bytes; None when
    /// the counter is missing or names no such adapter.
    pub fn gpu_dedicated(&self, luid: &str) -> Option<u64> {
        if luid.is_empty() {
            return None;
        }
        let items = Self::items(self.gpu_mem?)?;
        let luid = luid.to_ascii_lowercase();
        let mine: Vec<f64> = items.into_iter().filter(|(n, _)| n.to_ascii_lowercase().starts_with(&luid)).map(|(_, v)| v).collect();
        (!mine.is_empty()).then(|| mine.iter().sum::<f64>().max(0.0) as u64)
    }

    pub fn gpu_mem_available(&self) -> bool {
        self.gpu_mem.is_some()
    }

    pub fn gpu_available(&self) -> bool {
        self.gpu.is_some()
    }

    /// (instance name, value) of every valid item; None when the call fails. Values above 100
    /// are kept (performance and utility pass 100 while the clock is above base).
    fn items(counter: isize) -> Option<Vec<(String, f64)>> {
        let fmt = FMT;
        unsafe {
            let mut size = 0u32;
            let mut count = 0u32;
            let r = PdhGetFormattedCounterArrayW(counter, fmt, &mut size, &mut count, None);
            if r == 0 || (r == PDH_MORE_DATA && size == 0) {
                return Some(Vec::new());
            }
            if r != PDH_MORE_DATA {
                return None;
            }
            // u64 storage: the items hold doubles and pointers, so the buffer must be aligned
            let mut buf = vec![0u64; (size as usize).div_ceil(8)];
            let items = buf.as_mut_ptr() as *mut PDH_FMT_COUNTERVALUE_ITEM_W;
            if PdhGetFormattedCounterArrayW(counter, fmt, &mut size, &mut count, Some(items)) != 0 {
                return None;
            }
            Some(
                std::slice::from_raw_parts(items, count as usize)
                    .iter()
                    .filter(|it| it.FmtValue.CStatus == 0)
                    .map(|it| (it.szName.to_string().unwrap_or_default(), it.FmtValue.Anonymous.doubleValue))
                    .collect(),
            )
        }
    }

    /// `items`, empty when the call fails.
    fn array(counter: isize) -> Vec<(String, f64)> {
        Self::items(counter).unwrap_or_default()
    }

    /// Per physical disk (PhysicalDriveN index) read and write bytes/s, from instances like "0 C:".
    pub fn per_disk(&self) -> Vec<(u32, f64, f64)> {
        let (Some(r), Some(w)) = (self.disk_read_all, self.disk_write_all) else { return Vec::new() };
        let index_of = |name: &str| -> Option<u32> { name.split_whitespace().next()?.parse().ok() };
        let mut out: Vec<(u32, f64, f64)> = Vec::new();
        for (name, v) in Self::array(r) {
            if let Some(i) = index_of(&name) {
                out.push((i, v, 0.0));
            }
        }
        for (name, v) in Self::array(w) {
            if let Some(i) = index_of(&name) {
                if let Some(e) = out.iter_mut().find(|e| e.0 == i) {
                    e.2 = v;
                } else {
                    out.push((i, 0.0, v));
                }
            }
        }
        out.sort_by_key(|e| e.0);
        out
    }

    /// Current clock per logical processor in MHz (base clock x performance), the way Task
    /// Manager computes it, indexed by OS index (group * 64 + index; 0 where an instance gave
    /// no value); instances are "node,k" (see `numa_nodes`).
    pub fn core_freqs(&self) -> Vec<u32> {
        let (Some(p), Some(b)) = (self.cpu_perf, self.cpu_base) else { return Vec::new() };
        let index_of = cpu_index;
        let base: Vec<(usize, f64)> = Self::array(b).into_iter().filter_map(|(n, v)| index_of(&n).map(|i| (i, v))).collect();
        let perf: HashMap<usize, f64> = Self::array(p).into_iter().filter_map(|(n, v)| index_of(&n).map(|i| (i, v))).collect();
        let n = base.iter().map(|e| e.0 + 1).max().unwrap_or(0);
        let mut out = vec![0u32; n];
        for (i, mhz) in base {
            let pf = perf.get(&i).copied().unwrap_or(100.0);
            out[i] = (mhz * pf / 100.0).round().max(0.0) as u32;
        }
        out
    }

    /// Task Manager's CPU load: (total, per logical processor by OS index), 0..1 each, capped at
    /// 100% like Task Manager does (utility can pass 100% while the clock is above base).
    pub fn cpu_utility(&self) -> Option<(f32, Vec<f32>)> {
        let total = Self::value(self.cpu_util_total?)?;
        let index_of = cpu_index;
        let mut per: Vec<(usize, f64)> = self.cpu_util_all.map(Self::array).unwrap_or_default().into_iter().filter_map(|(n, v)| index_of(&n).map(|i| (i, v))).collect();
        per.sort_by_key(|e| e.0);
        let n = per.last().map(|e| e.0 + 1).unwrap_or(0);
        let mut cores = vec![0f32; n];
        for (i, v) in per {
            cores[i] = (v / 100.0).clamp(0.0, 1.0) as f32;
        }
        Some(((total / 100.0).clamp(0.0, 1.0) as f32, cores))
    }

    fn value(counter: isize) -> Option<f64> {
        let mut v = PDH_FMT_COUNTERVALUE::default();
        let r = unsafe { PdhGetFormattedCounterValue(counter, FMT, None, &mut v) };
        if r == 0 { Some(unsafe { v.Anonymous.doubleValue }) } else { None }
    }

    pub fn update(&mut self) {
        unsafe {
            if PdhCollectQueryData(self.query) != 0 {
                return;
            }
        }
        if let Some(v) = self.disk_read.and_then(Self::value) {
            self.disk_read_bps = v;
        }
        if let Some(v) = self.disk_write.and_then(Self::value) {
            self.disk_write_bps = v;
        }
        if let Some(g) = self.gpu {
            // the card's own engines: asleep (a laptop's dedicated GPU) it has none, and gone (eco
            // mode, an eGPU unplugged) neither, and then its load is 0, not the integrated GPU's
            // (all adapters only until the card was found in the memory counter: a VM has none)
            if self.gpu_dedicated(&self.gpu_luid).is_some() {
                self.gpu_seen = Some(self.gpu_luid.clone());
            }
            let seen = self.gpu_seen.as_ref() == Some(&self.gpu_luid);
            let luid = if seen { self.gpu_luid.clone() } else { String::new() };
            // None when the counter cannot be read; 0 when nothing runs
            if let Some(items) = Self::items(g) {
                self.gpu_procs = if self.per_process { engine_per_process(&items, &luid) } else { HashMap::new() };
                self.gpu_pct = Some(busiest_engine(&items, &luid));
            }
        }
    }
}

/// The items of the adapter `luid` ("luid_0x…_0x…", any case); empty: every adapter's.
fn of_adapter<'a>(items: &'a [(String, f64)], luid: &str) -> impl Iterator<Item = (&'a str, f64)> {
    let luid = luid.to_ascii_lowercase();
    items.iter().filter(move |(n, _)| luid.is_empty() || n.to_ascii_lowercase().contains(&luid)).map(|(n, v)| (n.as_str(), *v))
}

/// Each process's load on the adapter, 0..1: its busiest engine, as Task Manager shows it.
fn engine_per_process(items: &[(String, f64)], luid: &str) -> HashMap<u32, f32> {
    let mut out: HashMap<u32, f32> = HashMap::new();
    for (name, v) in of_adapter(items, luid) {
        let pid = name.strip_prefix("pid_").and_then(|n| n.split('_').next()).and_then(|n| n.parse().ok());
        if let (Some(pid), true) = (pid, v > 0.0) {
            let e = out.entry(pid).or_default();
            *e = e.max((v / 100.0).min(1.0) as f32);
        }
    }
    out
}

/// The adapter's load, 0..1, Task Manager style: summed over processes per engine, the busiest
/// engine is the load. Instances: "pid_1234_luid_0x00000000_0x0000C7A3_phys_0_eng_3_engtype_3D".
/// Engines of one type are not added up.
fn busiest_engine(items: &[(String, f64)], luid: &str) -> f32 {
    let mut per_engine: HashMap<String, f64> = HashMap::new();
    for (name, v) in of_adapter(items, luid) {
        let engine = name.find("luid_").map(|i| &name[i..]).unwrap_or(name);
        let engine = engine.split("_engtype_").next().unwrap_or(engine);
        match per_engine.get_mut(engine) {
            Some(e) => *e += v,
            None => {
                per_engine.insert(engine.to_string(), v);
            }
        }
    }
    let busiest = per_engine.values().copied().fold(0.0f64, f64::max);
    (busiest / 100.0).clamp(0.0, 1.0) as f32
}

impl Drop for Pdh {
    fn drop(&mut self) {
        unsafe {
            PdhCloseQuery(self.query);
        }
    }
}

/// OS indexes of each NUMA node's processors: "Processor Information" names its instances
/// "node,k" (also within one processor group, e.g. two sockets), k counting the node's own.
fn numa_nodes() -> &'static [Vec<usize>] {
    static NODES: std::sync::OnceLock<Vec<Vec<usize>>> = std::sync::OnceLock::new();
    NODES.get_or_init(|| {
        use windows::Win32::System::SystemInformation::GROUP_AFFINITY;
        use windows::Win32::System::Threading::{GetNumaHighestNodeNumber, GetNumaNodeProcessorMaskEx};
        let mut highest = 0u32;
        if unsafe { GetNumaHighestNodeNumber(&mut highest) }.is_err() {
            return Vec::new();
        }
        (0..=highest.min(1023))
            .map(|node| {
                let mut a = GROUP_AFFINITY::default();
                if !unsafe { GetNumaNodeProcessorMaskEx(node as u16, &mut a) }.as_bool() {
                    return Vec::new();
                }
                (0..usize::BITS as usize).filter(|b| (a.Mask >> b) & 1 == 1).map(|b| a.Group as usize * 64 + b).collect()
            })
            .collect()
    })
}

/// OS index (group * 64 + bit) of a processor instance; None for "_Total".
fn cpu_index(name: &str) -> Option<usize> {
    cpu_index_in(name, numa_nodes())
}

/// `nodes`: each node's processors; without them node * 64 + k (right for one node per group).
fn cpu_index_in(name: &str, nodes: &[Vec<usize>]) -> Option<usize> {
    let (n, k) = name.split_once(',')?;
    let (n, k) = (n.parse::<usize>().ok()?, k.parse::<usize>().ok()?);
    nodes.get(n).and_then(|list| list.get(k)).copied().or(Some(n * 64 + k))
}

#[cfg(test)]
mod tests {
    #[test]
    fn gpu_load_is_the_named_cards_own() {
        let items = || {
            vec![
                ("pid_1_luid_0x00000000_0x0000AAAA_phys_0_eng_0_engtype_VideoDecode".to_string(), 40.0),
                ("pid_2_luid_0x00000000_0x0000BBBB_phys_0_eng_0_engtype_3D".to_string(), 5.0),
                ("pid_3_luid_0x00000000_0x0000BBBB_phys_0_eng_0_engtype_3D".to_string(), 2.0),
            ]
        };
        // the integrated GPU decoding a video does not count for the dedicated card
        assert!((super::busiest_engine(&items(), "LUID_0x00000000_0x0000bbbb") - 0.07).abs() < 1e-6);
        // no card known: every adapter; the card asleep (no engine of it in use): 0
        assert!((super::busiest_engine(&items(), "") - 0.40).abs() < 1e-6);
        assert_eq!(super::busiest_engine(&items(), "luid_0x00000000_0x0000CCCC"), 0.0);
    }

    #[test]
    fn a_program_counts_with_its_busiest_engine_on_the_card_shown() {
        let e = |pid: u32, luid: &str, engine: u32, v: f64| (format!("pid_{pid}_luid_0x00000000_0x0000{luid}_phys_0_eng_{engine}_engtype_3D"), v);
        let items = [e(7, "BBBB", 0, 30.0), e(7, "BBBB", 1, 45.0), e(7, "AAAA", 0, 90.0), e(8, "BBBB", 0, 0.0), e(9, "BBBB", 0, 140.0), ("_Total".to_string(), 99.0)];
        let got = super::engine_per_process(&items, "luid_0x00000000_0x0000bbbb");
        assert_eq!(got.len(), 2);
        assert!((got[&7] - 0.45).abs() < 1e-6 && got[&9] == 1.0);
    }

    #[test]
    fn processor_instances_map_to_os_indexes_and_totals_to_none() {
        let none: &[Vec<usize>] = &[];
        assert_eq!(super::cpu_index_in("0,5", none), Some(5));
        assert_eq!(super::cpu_index_in("1,3", none), Some(67));
        assert_eq!(super::cpu_index_in("0,_Total", none), None);
        assert_eq!(super::cpu_index_in("_Total", none), None);
        // two sockets in one processor group: node 1 holds processors 12..23
        let two = [(0..12).collect::<Vec<_>>(), (12..24).collect()];
        assert_eq!(super::cpu_index_in("0,5", &two), Some(5));
        assert_eq!(super::cpu_index_in("1,3", &two), Some(15));
        assert_eq!(super::cpu_index_in("1,_Total", &two), None);
        // this PC: every processor of node 0 under its own number
        let here = super::numa_nodes();
        if here.len() == 1 {
            assert!(here[0].iter().enumerate().all(|(k, &i)| k == i));
        }
    }
}
