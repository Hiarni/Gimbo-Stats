//! Battery: power status, the driver's own figures (read while the popup is open) and a tracker
//! for level history, smoothed power and time on battery. No administrator rights needed; values
//! a driver does not report stay None.

use std::collections::VecDeque;
use std::time::{Duration, Instant};

use windows::Win32::Devices::DeviceAndDriverInstallation::{
    SetupDiDestroyDeviceInfoList, SetupDiEnumDeviceInterfaces, SetupDiGetClassDevsW, SetupDiGetDeviceInterfaceDetailW, DIGCF_DEVICEINTERFACE, DIGCF_PRESENT,
    GUID_DEVCLASS_BATTERY, SP_DEVICE_INTERFACE_DATA, SP_DEVICE_INTERFACE_DETAIL_DATA_W,
};
use windows::Win32::Foundation::{CloseHandle, GENERIC_READ, HANDLE, HWND};
use windows::Win32::Storage::FileSystem::{CreateFileW, FILE_ATTRIBUTE_NORMAL, FILE_SHARE_READ, FILE_SHARE_WRITE, OPEN_EXISTING};
use windows::Win32::System::IO::DeviceIoControl;
use windows::Win32::System::Power::{
    BatteryDeviceName, BatteryInformation, BatteryManufactureDate, BatteryManufactureName, BatteryTemperature, CallNtPowerInformation, GetSystemPowerStatus,
    SystemBatteryState, BATTERY_CAPACITY_RELATIVE, BATTERY_INFORMATION, BATTERY_MANUFACTURE_DATE, BATTERY_QUERY_INFORMATION, BATTERY_QUERY_INFORMATION_LEVEL,
    BATTERY_STATUS, BATTERY_WAIT_STATUS, IOCTL_BATTERY_QUERY_INFORMATION, IOCTL_BATTERY_QUERY_STATUS, IOCTL_BATTERY_QUERY_TAG, SYSTEM_BATTERY_STATE,
    SYSTEM_POWER_STATUS,
};
use windows::core::PCWSTR;

#[derive(Clone, Copy, Debug)]
pub struct Battery {
    /// 0..1
    pub level: f32,
    pub charging: bool,
    pub on_ac: bool,
    /// seconds of battery life left, if Windows knows
    pub remaining_secs: Option<u32>,
    pub saver: bool,
}

/// None when the machine has no battery.
pub fn read() -> Option<Battery> {
    if let Some(f) = fake() {
        return Some(f.battery());
    }
    let mut st = SYSTEM_POWER_STATUS::default();
    unsafe { GetSystemPowerStatus(&mut st).ok()? };
    // BatteryFlag 128 = no system battery, 255 = unknown
    if st.BatteryFlag == 128 || st.BatteryFlag == 255 || st.BatteryLifePercent == 255 {
        return None;
    }
    Some(Battery {
        level: st.BatteryLifePercent as f32 / 100.0,
        charging: st.BatteryFlag & 8 != 0,
        on_ac: st.ACLineStatus == 1,
        remaining_secs: if st.BatteryLifeTime == u32::MAX { None } else { Some(st.BatteryLifeTime) },
        saver: st.SystemStatusFlag == 1,
    })
}

#[derive(Clone, Copy, Debug, Default)]
pub struct BatteryDetail {
    /// mW; negative while discharging
    pub rate_mw: i32,
    pub remaining_mwh: u32,
    pub max_mwh: u32,
}

pub fn detail() -> Option<BatteryDetail> {
    if let Some(f) = fake() {
        return Some(f.detail());
    }
    let mut s = SYSTEM_BATTERY_STATE::default();
    let status = unsafe {
        CallNtPowerInformation(SystemBatteryState, None, 0, Some(&mut s as *mut _ as *mut _), std::mem::size_of::<SYSTEM_BATTERY_STATE>() as u32)
    };
    if status.is_err() || !s.BatteryPresent.as_bool() {
        return None;
    }
    Some(in_mwh(s.Rate, s.RemainingCapacity, s.MaxCapacity))
}

/// The state as Windows reports it. A battery with relative capacity (many a USB UPS) counts in
/// percent, not mWh: a maximum of 100 is no real battery's, so its figures count as unknown (0).
fn in_mwh(rate: u32, remaining_mwh: u32, max_mwh: u32) -> BatteryDetail {
    if (1..=100).contains(&max_mwh) {
        return BatteryDetail::default();
    }
    // BATTERY_UNKNOWN_RATE (0x80000000): the firmware does not say; shown as no flow
    BatteryDetail { rate_mw: if rate == 0x8000_0000 { 0 } else { rate as i32 }, remaining_mwh, max_mwh }
}

/// One battery as its driver describes it (some laptops have two).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Pack {
    /// model name ("DELL 7FHHV")
    pub name: String,
    pub maker: String,
    /// "Li-Ion", "Li-Polymer", "NiMH", …
    pub chemistry: String,
    /// capacity when new and at the last full charge, mWh (0 when unknown)
    pub designed_mwh: u32,
    pub full_mwh: u32,
    pub cycles: Option<u32>,
    /// (year, month)
    pub made: Option<(u16, u8)>,
    pub temp_c: Option<f32>,
    pub voltage_mv: Option<u32>,
}

/// Every battery the driver lists (empty on desktops, or when the driver answers nothing).
pub fn packs() -> Vec<Pack> {
    if let Some(f) = fake() {
        return vec![f.pack()];
    }
    device_paths().iter().filter_map(|p| read_pack(p)).collect()
}

/// Health of all batteries together: the summed full-charge against the summed design capacity.
pub fn total_health(packs: &[Pack]) -> Option<f32> {
    let (d, f) = packs.iter().filter(|p| p.designed_mwh > 0 && p.full_mwh > 0).fold((0u64, 0u64), |a, p| (a.0 + p.designed_mwh as u64, a.1 + p.full_mwh as u64));
    health(d.min(u32::MAX as u64) as u32, f.min(u32::MAX as u64) as u32)
}

/// Full-charge against design capacity, 0..1 (a new battery can report a little more than its
/// design; that counts as 100 %). None when either is unknown.
pub fn health(designed_mwh: u32, full_mwh: u32) -> Option<f32> {
    (designed_mwh > 0 && full_mwh > 0).then(|| (full_mwh as f32 / designed_mwh as f32).min(1.0))
}

/// 0 good (80 % and more), 1 fair (60 % and more), 2 weak.
pub fn grade(health: f32) -> u8 {
    if health >= 0.8 {
        0
    } else if health >= 0.6 {
        1
    } else {
        2
    }
}

/// "LION" → "Li-Ion" and the other four-letter codes of BATTERY_INFORMATION.Chemistry.
pub fn chemistry_name(code: &[u8; 4]) -> String {
    let raw: String = code.iter().take_while(|b| **b != 0).map(|b| *b as char).collect::<String>().trim().to_string();
    match raw.to_ascii_uppercase().as_str() {
        "LION" | "LI-I" | "LI I" | "LIIO" => "Li-Ion".into(),
        "LIP" | "LIPO" | "LI-P" | "LIP0" => "Li-Polymer".into(),
        "NIMH" => "NiMH".into(),
        "NICD" => "NiCd".into(),
        "NIZN" => "NiZn".into(),
        "PBAC" => "Pb".into(),
        "RAM" => "RAM".into(),
        "" => String::new(),
        _ => raw,
    }
}

/// Device paths of the battery interfaces (\\?\ACPI#PNP0C0A#…).
fn device_paths() -> Vec<Vec<u16>> {
    let mut out = Vec::new();
    unsafe {
        let Ok(set) = SetupDiGetClassDevsW(Some(&GUID_DEVCLASS_BATTERY), PCWSTR::null(), HWND::default(), DIGCF_PRESENT | DIGCF_DEVICEINTERFACE) else {
            return out;
        };
        for i in 0..8u32 {
            let mut did = SP_DEVICE_INTERFACE_DATA { cbSize: std::mem::size_of::<SP_DEVICE_INTERFACE_DATA>() as u32, ..Default::default() };
            if SetupDiEnumDeviceInterfaces(set, None, &GUID_DEVCLASS_BATTERY, i, &mut did).is_err() {
                break;
            }
            let mut need = 0u32;
            let _ = SetupDiGetDeviceInterfaceDetailW(set, &did, None, 0, Some(&mut need), None);
            if !(8..=8192).contains(&need) {
                continue;
            }
            // u32 words keep the structure aligned
            let mut buf = vec![0u32; (need as usize).div_ceil(4)];
            let detail = buf.as_mut_ptr() as *mut SP_DEVICE_INTERFACE_DETAIL_DATA_W;
            (*detail).cbSize = std::mem::size_of::<SP_DEVICE_INTERFACE_DETAIL_DATA_W>() as u32;
            if SetupDiGetDeviceInterfaceDetailW(set, &did, Some(detail), need, None, None).is_ok() {
                let p = std::ptr::addr_of!((*detail).DevicePath) as *const u16;
                let max = (need as usize).saturating_sub(4) / 2;
                let len = (0..max).take_while(|&k| *p.add(k) != 0).count();
                let mut v = std::slice::from_raw_parts(p, len).to_vec();
                v.push(0);
                out.push(v);
            }
        }
        let _ = SetupDiDestroyDeviceInfoList(set);
    }
    out
}

/// Buffered IOCTL; Some(bytes returned) on success.
unsafe fn ioctl<I, O>(h: HANDLE, code: u32, input: &I, out: &mut O) -> Option<u32> {
    let mut got = 0u32;
    unsafe {
        DeviceIoControl(
            h,
            code,
            Some(input as *const I as *const _),
            std::mem::size_of::<I>() as u32,
            Some(out as *mut O as *mut _),
            std::mem::size_of::<O>() as u32,
            Some(&mut got),
            None,
        )
        .ok()?;
    }
    Some(got)
}

unsafe fn query<O: Default>(h: HANDLE, tag: u32, level: BATTERY_QUERY_INFORMATION_LEVEL) -> Option<O> {
    let q = BATTERY_QUERY_INFORMATION { BatteryTag: tag, InformationLevel: level, AtRate: 0 };
    let mut out = O::default();
    let got = unsafe { ioctl(h, IOCTL_BATTERY_QUERY_INFORMATION, &q, &mut out)? };
    (got as usize >= std::mem::size_of::<O>().min(4)).then_some(out)
}

unsafe fn query_text(h: HANDLE, tag: u32, level: BATTERY_QUERY_INFORMATION_LEVEL) -> String {
    let q = BATTERY_QUERY_INFORMATION { BatteryTag: tag, InformationLevel: level, AtRate: 0 };
    let mut out = [0u16; 128];
    match unsafe { ioctl(h, IOCTL_BATTERY_QUERY_INFORMATION, &q, &mut out) } {
        Some(got) => {
            let n = (got as usize / 2).min(out.len());
            let len = out[..n].iter().position(|c| *c == 0).unwrap_or(n);
            String::from_utf16_lossy(&out[..len]).trim().to_string()
        }
        None => String::new(),
    }
}

fn read_pack(path: &[u16]) -> Option<Pack> {
    unsafe {
        let h = CreateFileW(PCWSTR(path.as_ptr()), GENERIC_READ.0, FILE_SHARE_READ | FILE_SHARE_WRITE, None, OPEN_EXISTING, FILE_ATTRIBUTE_NORMAL, None).ok()?;
        let pack = read_open(h);
        let _ = CloseHandle(h);
        pack
    }
}

unsafe fn read_open(h: HANDLE) -> Option<Pack> {
    unsafe {
        // the tag names the battery currently in the slot (0 wait: answer at once)
        let wait = 0u32;
        let mut tag = 0u32;
        ioctl(h, IOCTL_BATTERY_QUERY_TAG, &wait, &mut tag)?;
        if tag == 0 {
            return None;
        }
        let info: BATTERY_INFORMATION = query(h, tag, BatteryInformation)?;
        // relative capacities are not mWh: no Wh figures and no health from them
        let relative = info.Capabilities & BATTERY_CAPACITY_RELATIVE != 0;
        let mut p = Pack {
            name: query_text(h, tag, BatteryDeviceName),
            maker: query_text(h, tag, BatteryManufactureName),
            chemistry: chemistry_name(&info.Chemistry),
            designed_mwh: if relative { 0 } else { info.DesignedCapacity },
            full_mwh: if relative { 0 } else { info.FullChargedCapacity },
            cycles: (info.CycleCount > 0).then_some(info.CycleCount),
            ..Default::default()
        };
        if let Some(d) = query::<BATTERY_MANUFACTURE_DATE>(h, tag, BatteryManufactureDate) {
            if (1990..=2100).contains(&d.Year) && (1..=12).contains(&d.Month) {
                p.made = Some((d.Year, d.Month));
            }
        }
        // tenths of a kelvin
        if let Some(k) = query::<u32>(h, tag, BatteryTemperature) {
            let c = k as f32 / 10.0 - 273.15;
            if (-20.0..=90.0).contains(&c) {
                p.temp_c = Some(c);
            }
        }
        let ws = BATTERY_WAIT_STATUS { BatteryTag: tag, ..Default::default() };
        let mut st = BATTERY_STATUS::default();
        if ioctl(h, IOCTL_BATTERY_QUERY_STATUS, &ws, &mut st).is_some() && st.Voltage != u32::MAX && st.Voltage > 0 {
            p.voltage_mv = Some(st.Voltage);
        }
        Some(p)
    }
}

/// How often the level goes into the history: 360 points cover the last 3 hours.
pub const HISTORY_EVERY: Duration = Duration::from_secs(30);
const HISTORY_LEN: usize = 360;
/// Time constant of the smoothed power (seconds).
const SMOOTH_SECS: f32 = 60.0;

/// Average, lowest and highest of a series (the discharge power).
pub type Figures = super::sensorview::Stat;

/// Time since the plug was pulled (or since the start, if started on battery).
#[derive(Clone, Copy, Debug)]
pub struct Unplug {
    pub since: Instant,
    /// local day and minute then (`util::now_stamp`)
    pub stamp: (crate::traffic::Day, u32),
    pub level: f32,
    pub mwh: Option<u32>,
    /// started on battery: the real moment of unplugging is unknown
    pub from_start: bool,
}

#[derive(Clone, Debug, Default)]
pub struct Track {
    /// level 0..1 every 30 s, the last 3 hours
    pub history: VecDeque<f32>,
    /// charge (+) or discharge (−) power, smoothed over about a minute, mW
    pub rate_mw: Option<f32>,
    /// discharge power on battery since the start, W
    pub drain: Figures,
    pub unplug: Option<Unplug>,
    last_hist: Option<Instant>,
    last: Option<Instant>,
    last_ac: Option<bool>,
    /// level and remaining mWh (when known) of the last sample (what a sleep used, see `update`)
    prev: Option<(f32, Option<u32>)>,
}

impl Track {
    pub fn update(&mut self, b: Battery, d: Option<BatteryDetail>, now: Instant, stamp: (crate::traffic::Day, u32)) {
        if self.history.is_empty() && fake().is_some() {
            self.seed_fake(now, stamp);
        }
        // back from sleep: the points before would join those after as if no time had passed
        if self.last.is_some_and(|t| now.duration_since(t).as_secs_f32() > 60.0) {
            self.history.clear();
            self.last_hist = None;
        }
        if self.last_hist.is_none_or(|t| now.duration_since(t) >= HISTORY_EVERY) {
            if self.history.len() >= HISTORY_LEN {
                self.history.pop_front();
            }
            self.history.push_back(b.level.clamp(0.0, 1.0));
            self.last_hist = Some(now);
        }
        let dt = self.last.map_or(0.0, |t| now.duration_since(t).as_secs_f32());
        self.last = Some(now);
        // a gap of over a minute is sleep: not time on battery (the clock runs through it)
        // unknown after waking (a read failed, or 0): then only the level is corrected
        let mwh_now = d.map(|d| d.remaining_mwh).filter(|m| *m > 0);
        if dt > 60.0 {
            // charged while asleep (plugged in and pulled again before waking): a new time on
            // battery from now, not the one of the evening before
            if self.prev.is_some_and(|(level, _)| b.level > level + 0.01) {
                self.unplug = None;
            }
            if let Some(u) = self.unplug.as_mut() {
                u.since += Duration::from_secs_f32(dt - 1.0);
                // and what the sleep used is not use either
                if let Some((level, mwh)) = self.prev {
                    u.level -= (level - b.level).max(0.0);
                    if let (Some(before), Some(after)) = (mwh, mwh_now) {
                        u.mwh = u.mwh.map(|m| m.saturating_sub(before.saturating_sub(after)));
                    }
                }
            }
        }
        self.prev = Some((b.level, mwh_now));
        let rate = d.map(|d| d.rate_mw).filter(|r| *r != 0).map(|r| r as f32);
        self.rate_mw = match (self.rate_mw, rate) {
            // the direction changed (plugged in, pulled): start over
            (Some(old), Some(new)) if (old > 0.0) == (new > 0.0) && dt > 0.0 => {
                let a = 1.0 - (-dt / SMOOTH_SECS).exp();
                Some(old + (new - old) * a)
            }
            (_, new) => new,
        };
        if !b.on_ac {
            if let Some(r) = rate.filter(|r| *r < 0.0) {
                self.drain.add(-r / 1000.0);
            }
            if self.unplug.is_none() {
                let from_start = self.last_ac.is_none();
                self.unplug = Some(Unplug { since: now, stamp, level: b.level, mwh: d.map(|d| d.remaining_mwh).filter(|m| *m > 0), from_start });
            }
        } else {
            self.unplug = None;
        }
        self.last_ac = Some(b.on_ac);
    }

    /// Simulated history for screenshots (GIMBO_STATS_DEBUG_BATTERY).
    fn seed_fake(&mut self, now: Instant, (day, minute): (crate::traffic::Day, u32)) {
        let Some(f) = fake() else { return };
        let charging = f == Fake::Charging;
        for i in 0..HISTORY_LEN {
            let x = i as f32 / (HISTORY_LEN - 1) as f32;
            let wobble = (x * 23.0).sin() * 0.004;
            let v = if charging { 0.22 + 0.42 * x.powf(0.9) } else { 0.79 - 0.38 * x };
            self.history.push_back((v + wobble).clamp(0.0, 1.0));
        }
        self.last_hist = Some(now);
        if !charging {
            for w in [6.1f32, 9.8, 11.4, 24.9, 10.2, 8.7, 12.6] {
                self.drain.add(w);
            }
            let ago = 72 * 60;
            self.unplug = Some(Unplug {
                since: now.checked_sub(Duration::from_secs(ago)).unwrap_or(now),
                stamp: if minute >= (ago / 60) as u32 { (day, minute - (ago / 60) as u32) } else { (day - 1, minute + 24 * 60 - (ago / 60) as u32) },
                level: 0.64,
                mwh: Some(32_870),
                from_start: false,
            });
            self.last_ac = Some(false);
        }
    }
}

/// Seconds until full while charging: the missing energy at the (smoothed) charge power.
/// None when not charging, already full or the power is unknown; capped at a day.
pub fn time_to_full(remaining_mwh: u32, full_mwh: u32, rate_mw: f32) -> Option<u32> {
    // (0 left is a firmware's "unknown" for a moment, not an empty battery)
    if rate_mw <= 0.0 || full_mwh == 0 || remaining_mwh == 0 || remaining_mwh >= full_mwh {
        return None;
    }
    let secs = (full_mwh - remaining_mwh) as f32 / rate_mw * 3600.0;
    (secs.is_finite() && secs < 86_400.0).then(|| secs.round() as u32)
}

/// Seconds left on battery: Windows' own estimate, else the remaining energy at the discharge power.
pub fn time_left(windows_secs: Option<u32>, remaining_mwh: u32, rate_mw: f32) -> Option<u32> {
    if let Some(s) = windows_secs.filter(|s| *s > 0 && *s < 7 * 86_400) {
        return Some(s);
    }
    if rate_mw >= 0.0 || remaining_mwh == 0 {
        return None;
    }
    let secs = remaining_mwh as f32 / -rate_mw * 3600.0;
    (secs.is_finite() && secs < 7.0 * 86_400.0).then(|| secs.round() as u32)
}

/// How long a full battery lasts at `watts`.
pub fn full_runtime(full_mwh: u32, watts: f32) -> Option<u32> {
    if full_mwh == 0 || watts <= 0.1 {
        return None;
    }
    let secs = full_mwh as f32 / 1000.0 / watts * 3600.0;
    (secs.is_finite() && secs < 7.0 * 86_400.0).then(|| secs.round() as u32)
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum Fake {
    Charging,
    Discharging,
}

/// GIMBO_STATS_DEBUG_BATTERY=charging|discharging, together with a scratch home and dump folder
/// (the capture setup): invented values for README screenshots on machines without a battery.
fn fake() -> Option<Fake> {
    static F: std::sync::OnceLock<Option<Fake>> = std::sync::OnceLock::new();
    *F.get_or_init(|| {
        if !crate::util::capture_setup() {
            return None;
        }
        match std::env::var("GIMBO_STATS_DEBUG_BATTERY").ok()?.as_str() {
            "charging" => Some(Fake::Charging),
            "discharging" => Some(Fake::Discharging),
            _ => None,
        }
    })
}

impl Fake {
    fn battery(self) -> Battery {
        match self {
            Fake::Charging => Battery { level: 0.64, charging: true, on_ac: true, remaining_secs: None, saver: false },
            Fake::Discharging => Battery { level: 0.41, charging: false, on_ac: false, remaining_secs: Some(9300), saver: false },
        }
    }
    fn detail(self) -> BatteryDetail {
        match self {
            Fake::Charging => BatteryDetail { rate_mw: 23_400, remaining_mwh: 31_170, max_mwh: 48_700 },
            Fake::Discharging => BatteryDetail { rate_mw: -9_800, remaining_mwh: 19_970, max_mwh: 48_700 },
        }
    }
    fn pack(self) -> Pack {
        Pack {
            name: "SAMPLE 4C".into(),
            maker: "Sample".into(),
            chemistry: "Li-Polymer".into(),
            designed_mwh: 56_000,
            full_mwh: 48_700,
            cycles: Some(214),
            made: Some((2023, 3)),
            temp_c: Some(31.0),
            voltage_mv: Some(if self == Fake::Charging { 12_610 } else { 11_840 }),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_ups_that_counts_in_percent_gives_no_energy() {
        let d = in_mwh(-5i32 as u32, 80, 100);
        assert_eq!((d.rate_mw, d.remaining_mwh, d.max_mwh), (0, 0, 0));
        let d = in_mwh(-9_800i32 as u32, 19_970, 48_700);
        assert_eq!((d.rate_mw, d.remaining_mwh, d.max_mwh), (-9_800, 19_970, 48_700));
        assert_eq!(in_mwh(0x8000_0000, 19_970, 48_700).rate_mw, 0);
    }

    #[test]
    fn health_and_grade() {
        assert!((health(56_000, 48_720).unwrap() - 0.87).abs() < 1e-4);
        assert_eq!(health(50_000, 51_000), Some(1.0));
        assert_eq!(health(0, 40_000), None);
        assert_eq!(grade(0.87), 0);
        assert_eq!(grade(0.7), 1);
        assert_eq!(grade(0.5), 2);
        let two = [
            Pack { designed_mwh: 40_000, full_mwh: 36_000, ..Default::default() },
            Pack { designed_mwh: 20_000, full_mwh: 12_000, ..Default::default() },
        ];
        assert!((total_health(&two).unwrap() - 0.8).abs() < 1e-4);
    }

    #[test]
    fn chemistry_codes() {
        assert_eq!(chemistry_name(b"LION"), "Li-Ion");
        assert_eq!(chemistry_name(b"LiP\0"), "Li-Polymer");
        assert_eq!(chemistry_name(b"NiMH"), "NiMH");
        assert_eq!(chemistry_name(b"\0\0\0\0"), "");
        assert_eq!(chemistry_name(b"XYZ1"), "XYZ1");
    }

    #[test]
    fn times() {
        // 17.5 Wh missing at 23.4 W: 45 minutes
        assert_eq!(time_to_full(31_170, 48_700, 23_400.0), Some(2697));
        assert_eq!(time_to_full(48_700, 48_700, 23_400.0), None);
        assert_eq!(time_to_full(31_170, 48_700, -5_000.0), None);
        assert_eq!(time_to_full(0, 48_700, 23_400.0), None, "0 left is unknown, not empty");
        // Windows' estimate first, else remaining energy at the drain
        assert_eq!(time_left(Some(9300), 19_970, -9_800.0), Some(9300));
        assert_eq!(time_left(None, 19_600, -9_800.0), Some(7200));
        assert_eq!(time_left(None, 19_600, 2_000.0), None);
        assert_eq!(full_runtime(48_700, 10.7), Some(16385));
        assert_eq!(full_runtime(48_700, 0.0), None);
    }

    #[test]
    fn tracker_smooths_and_follows_the_plug() {
        let t0 = Instant::now();
        let on_ac = Battery { level: 0.5, charging: true, on_ac: true, remaining_secs: None, saver: false };
        let on_bat = Battery { level: 0.5, charging: false, on_ac: false, remaining_secs: None, saver: false };
        let det = |r| Some(BatteryDetail { rate_mw: r, remaining_mwh: 20_000, max_mwh: 40_000 });
        let mut tr = Track::default();
        tr.update(on_ac, det(20_000), t0, (0, 600));
        assert_eq!(tr.rate_mw, Some(20_000.0));
        assert!(tr.unplug.is_none());
        // smoothing: one second moves the average only a little
        tr.update(on_ac, det(30_000), t0 + Duration::from_secs(1), (0, 600));
        let r = tr.rate_mw.unwrap();
        assert!(r > 20_000.0 && r < 21_000.0, "{r}");
        // pulled: the sign flips, the average starts over, the time on battery begins
        tr.update(on_bat, det(-8_000), t0 + Duration::from_secs(2), (0, 601));
        assert_eq!(tr.rate_mw, Some(-8_000.0));
        let u = tr.unplug.unwrap();
        assert!(!u.from_start);
        assert_eq!(u.stamp, (0, 601));
        assert_eq!(tr.drain.mean(), Some(8.0));
        // plugged in again: over
        tr.update(on_ac, det(15_000), t0 + Duration::from_secs(3), (0, 602));
        assert!(tr.unplug.is_none());
        // one history point per 30 s
        assert_eq!(tr.history.len(), 1);
        tr.update(on_ac, det(15_000), t0 + Duration::from_secs(31), (0, 602));
        assert_eq!(tr.history.len(), 2);
        // started on battery: the unplug moment is unknown
        let mut tr = Track::default();
        tr.update(on_bat, det(-8_000), t0, (0, 600));
        assert!(tr.unplug.unwrap().from_start);
        // an hour asleep on battery does not count as time on battery
        tr.update(on_bat, det(-8_000), t0 + Duration::from_secs(10), (0, 600));
        let slept = Battery { level: 0.45, ..on_bat };
        let after = Some(BatteryDetail { rate_mw: -8_000, remaining_mwh: 18_000, max_mwh: 40_000 });
        tr.update(slept, after, t0 + Duration::from_secs(3610), (0, 660));
        // the curve starts afresh after the sleep, with the level now
        assert_eq!(tr.history.iter().copied().collect::<Vec<_>>(), vec![0.45]);
        let u = tr.unplug.unwrap();
        assert_eq!(u.since, t0 + Duration::from_secs(3599));
        // the 5 % and 2 Wh lost asleep are taken off the start too
        assert!((u.level - 0.45).abs() < 1e-6);
        assert_eq!(u.mwh, Some(18_000));
        // another sleep whose energy reading fails at waking: the energy is left alone
        let slept2 = Battery { level: 0.40, ..on_bat };
        tr.update(slept2, None, t0 + Duration::from_secs(7300), (0, 720));
        let u = tr.unplug.unwrap();
        assert!((u.level - 0.40).abs() < 1e-6);
        assert_eq!(u.mwh, Some(18_000));
        // charged asleep and pulled before waking: the time on battery starts now, at 100 %
        let full = Battery { level: 1.0, ..on_bat };
        let full_det = Some(BatteryDetail { rate_mw: -8_000, remaining_mwh: 40_000, max_mwh: 40_000 });
        tr.update(full, full_det, t0 + Duration::from_secs(40_000), (1, 480));
        let u = tr.unplug.unwrap();
        assert_eq!((u.since, u.stamp, u.mwh), (t0 + Duration::from_secs(40_000), (1, 480), Some(40_000)));
        assert!((u.level - 1.0).abs() < 1e-6 && !u.from_start);
    }

    #[test]
    fn figures() {
        let mut f = Figures::default();
        assert_eq!(f.mean(), None);
        for v in [6.0, 10.0, 8.0] {
            f.add(v);
        }
        assert_eq!((f.mean(), f.min, f.max), (Some(8.0), 6.0, 10.0));
    }
}
