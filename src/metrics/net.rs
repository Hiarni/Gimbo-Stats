//! Network throughput per physical adapter (GetIfTable2); the widget and the chart sum the
//! interfaces the user has not switched off.

use std::collections::HashMap;
use std::time::Instant;
use windows::core::GUID;
use windows::Win32::Foundation::{ERROR_SUCCESS, HANDLE, HWND, LPARAM, WPARAM};
use windows::Win32::NetworkManagement::IpHelper::*;
use windows::Win32::NetworkManagement::Ndis::{IfOperStatusNotPresent, IfOperStatusUp, MediaConnectStateUnknown, NdisPhysicalMediumBluetooth, NdisPhysicalMediumNative802_11, NdisPhysicalMediumWirelessWan};
use windows::Win32::NetworkManagement::WiFi::{
    wlan_intf_opcode_current_connection, WlanCloseHandle, WlanFreeMemory, WlanOpenHandle, WlanQueryInterface, WLAN_CONNECTION_ATTRIBUTES,
};
use windows::Win32::Networking::WinSock::{AF_INET, SOCKADDR_IN};

struct IfaceSample {
    guid: GUID,
    alias: String,
    description: String,
    kind: &'static str,
    up: bool,
    rx: u64,
    tx: u64,
    mac: String,
    /// bits/s while up
    speed: u64,
}

#[derive(Clone, Debug)]
pub struct NetIface {
    pub luid: u64,
    pub guid: GUID,
    /// user-visible name ("Ethernet", "Wi-Fi 2")
    pub alias: String,
    /// hardware name from the driver
    pub description: String,
    /// "Ethernet", "Wi-Fi", "Mobile", "Bluetooth" or ""
    pub kind: &'static str,
    pub up: bool,
    pub rx_bps: f64,
    pub tx_bps: f64,
    pub ip: String,
    /// IPv4 default gateway ("" when none)
    pub gateway: String,
    /// Wi-Fi: the network currently joined
    pub ssid: String,
    /// Wi-Fi: standard and band of the connection, "802.11ax, 5 GHz"
    pub wifi: String,
    /// physical address "AA:BB:CC:DD:EE:FF"
    pub mac: String,
    /// link speed in bits/s (0 when down or unknown)
    pub speed: u64,
    /// counted in the widget and the chart (Interfaces list in the popup toggles it)
    pub enabled: bool,
}

pub struct Net {
    prev: Option<(HashMap<u64, IfaceSample>, Instant)>,
    pub rx_bps: f64,
    pub tx_bps: f64,
    /// bytes since the app started, every adapter (as the statistics)
    pub total_rx: u64,
    pub total_tx: u64,
    /// (luid, alias) of the enabled interface carrying the most traffic in the last sample
    busiest: Option<(u64, String)>,
    pub iface_name: String,
    pub iface_ip: String,
    pub iface_gateway: String,
    /// bytes per hardware adapter (by hardware name) in the last sample, all adapters, for the
    /// all-time statistics; and the seconds that sample covered
    pub deltas: Vec<(String, u64, u64)>,
    pub dt: f64,
    /// every hardware interface, connected ones first
    pub ifaces: Vec<NetIface>,
    /// aliases the user switched off
    pub disabled: Vec<String>,
}

impl Net {
    pub fn new(disabled: &[String]) -> Self {
        let mut n = Self {
            prev: None,
            rx_bps: 0.0,
            tx_bps: 0.0,
            total_rx: 0,
            total_tx: 0,
            busiest: None,
            iface_name: String::new(),
            iface_ip: String::new(),
            iface_gateway: String::new(),
            deltas: Vec::new(),
            dt: 0.0,
            ifaces: Vec::new(),
            disabled: disabled.to_vec(),
        };
        n.update();
        n
    }

    pub fn set_disabled(&mut self, disabled: &[String]) {
        self.disabled = disabled.to_vec();
        for i in &mut self.ifaces {
            i.enabled = !self.disabled.contains(&i.alias);
        }
        super::all_if_none(&mut self.ifaces, |i| &mut i.enabled);
    }

    fn sample() -> Option<HashMap<u64, IfaceSample>> {
        let mut table: *mut MIB_IF_TABLE2 = std::ptr::null_mut();
        unsafe {
            if GetIfTable2(&mut table) != ERROR_SUCCESS || table.is_null() {
                return None;
            }
            let n = (*table).NumEntries as usize;
            let rows = std::slice::from_raw_parts((*table).Table.as_ptr(), n);
            let mut out = HashMap::new();
            for r in rows {
                if r.Type == IF_TYPE_SOFTWARE_LOOPBACK || r.Type == IF_TYPE_TUNNEL {
                    continue;
                }
                // bit 0 = HardwareInterface: skip virtual adapters (Hyper-V, VPN, WSL bridges)
                if r.InterfaceAndOperStatusFlags._bitfield & 1 == 0 {
                    continue;
                }
                // an unplugged or disabled USB adapter stays in the table as "not present"
                if r.OperStatus == IfOperStatusNotPresent {
                    continue;
                }
                // a pulled-out USB adapter keeps a row for a while: down with the media state
                // unknown. A NIC without a cable is down too, but reports "disconnected".
                if r.OperStatus != IfOperStatusUp && r.MediaConnectState == MediaConnectStateUnknown {
                    continue;
                }
                let kind = if r.Type == IF_TYPE_IEEE80211 || r.PhysicalMediumType == NdisPhysicalMediumNative802_11 {
                    "Wi-Fi"
                } else if r.Type == IF_TYPE_WWANPP || r.Type == IF_TYPE_WWANPP2 || r.PhysicalMediumType == NdisPhysicalMediumWirelessWan {
                    "Mobile"
                } else if r.PhysicalMediumType == NdisPhysicalMediumBluetooth {
                    "Bluetooth"
                } else if r.Type == IF_TYPE_ETHERNET_CSMACD {
                    "Ethernet"
                } else {
                    ""
                };
                let alias = String::from_utf16_lossy(&r.Alias).trim_end_matches('\0').to_string();
                let description = String::from_utf16_lossy(&r.Description).trim_end_matches('\0').to_string();
                let len = (r.PhysicalAddressLength as usize).min(r.PhysicalAddress.len());
                let mac = mac_text(&r.PhysicalAddress[..len]);
                let up = r.OperStatus == IfOperStatusUp;
                // (u64::MAX: the driver does not know, Bluetooth or some tethering)
                let speed = if up && r.TransmitLinkSpeed != u64::MAX { r.TransmitLinkSpeed } else { 0 };
                out.insert(
                    r.InterfaceLuid.Value,
                    IfaceSample { guid: r.InterfaceGuid, alias, description, kind, up, rx: r.InOctets, tx: r.OutOctets, mac, speed },
                );
            }
            FreeMibTable(table as *const _);
            Some(out)
        }
    }

    pub fn update(&mut self) {
        let Some(cur) = Self::sample() else {
            // no counters this time: the bytes of the last sample must not be counted again
            self.deltas.clear();
            self.dt = 0.0;
            return;
        };
        self.apply(cur, Instant::now());
    }

    /// Rates, totals and statistics deltas from the counters read at `now`.
    fn apply(&mut self, cur: HashMap<u64, IfaceSample>, now: Instant) {
        // an extra pass right after a sample (interfaces changed, often several notices in a
        // row): its bytes count, but a rate over a few milliseconds would be a wild spike (64 KB
        // in 2 ms reads 32 MB/s), so the rates of the last sample stay
        let short = self.prev.as_ref().is_some_and(|(_, t)| now.duration_since(*t).as_secs_f64() < 0.2);
        // per-interface rates, keeping ip/ssid from the previous details pass
        let mut rates: HashMap<u64, (f64, f64, u64, u64)> = HashMap::new();
        if let Some((prev, t)) = &self.prev {
            let dt = now.duration_since(*t).as_secs_f64().max(0.001);
            for (luid, s) in &cur {
                let (prx, ptx) = prev.get(luid).map(|p| (p.rx, p.tx)).unwrap_or((s.rx, s.tx));
                let a = s.rx.saturating_sub(prx);
                let b = s.tx.saturating_sub(ptx);
                rates.insert(*luid, (a as f64 / dt, b as f64 / dt, a, b));
            }
        }
        let old: HashMap<u64, NetIface> = self.ifaces.drain(..).map(|i| (i.luid, i)).collect();
        let mut list: Vec<NetIface> = cur
            .iter()
            .map(|(luid, s)| {
                let o = old.get(luid);
                let (rx_bps, tx_bps) = match o {
                    Some(o) if short => (o.rx_bps, o.tx_bps),
                    _ => rates.get(luid).map(|r| (r.0, r.1)).unwrap_or_default(),
                };
                NetIface {
                    luid: *luid,
                    guid: s.guid,
                    alias: s.alias.clone(),
                    description: s.description.clone(),
                    kind: s.kind,
                    up: s.up,
                    rx_bps,
                    tx_bps,
                    ip: o.map(|o| o.ip.clone()).unwrap_or_default(),
                    gateway: o.map(|o| o.gateway.clone()).unwrap_or_default(),
                    ssid: o.map(|o| o.ssid.clone()).unwrap_or_default(),
                    wifi: o.map(|o| o.wifi.clone()).unwrap_or_default(),
                    mac: s.mac.clone(),
                    speed: s.speed,
                    enabled: !self.disabled.contains(&s.alias),
                }
            })
            .collect();
        list.sort_by(|a, b| b.up.cmp(&a.up).then_with(|| a.alias.cmp(&b.alias)));
        super::all_if_none(&mut list, |i| &mut i.enabled);
        // totals over the enabled interfaces
        let mut drx = 0u64;
        let mut dtx = 0u64;
        let mut best: Option<(u64, u64, String)> = None;
        for i in &list {
            if !i.enabled || !i.up {
                continue;
            }
            let (_, _, a, b) = rates.get(&i.luid).cloned().unwrap_or_default();
            drx += a;
            dtx += b;
            if best.as_ref().map(|(_, v, _)| a + b > *v).unwrap_or(true) {
                best = Some((i.luid, a + b, i.alias.clone()));
            }
        }
        // every adapter for the statistics, the switched-off ones too
        self.deltas = cur
            .iter()
            .filter_map(|(luid, s)| {
                let (_, _, a, b) = rates.get(luid).cloned()?;
                let name = if s.description.is_empty() { s.alias.clone() } else { s.description.clone() };
                (a + b > 0).then_some((name, a, b))
            })
            .collect();
        self.dt = 0.0;
        if self.prev.is_some() {
            let dt = now.duration_since(self.prev.as_ref().unwrap().1).as_secs_f64().max(0.001);
            self.dt = dt;
            if !short {
                self.rx_bps = drx as f64 / dt;
                self.tx_bps = dtx as f64 / dt;
            }
            // every adapter, as in the statistics shown next to it (Today, Month, Total)
            self.total_rx += self.deltas.iter().map(|d| d.1).sum::<u64>();
            self.total_tx += self.deltas.iter().map(|d| d.2).sum::<u64>();
        }
        if let Some((luid, v, alias)) = best {
            // keep the previous choice while nothing is flowing
            if v > 0 || self.busiest.as_ref().is_none_or(|(l, _)| !list.iter().any(|i| i.luid == *l && i.enabled && i.up)) {
                self.busiest = Some((luid, alias));
            }
        } else {
            self.busiest = None;
        }
        self.ifaces = list;
        self.prev = Some((cur, now));
    }

    /// Resolve IPv4 of every interface, the Wi-Fi network names, and the busiest interface for
    /// the title (slower calls; popup only).
    pub fn update_details(&mut self) {
        let ips = ipv4_table();
        let wifi = wifi_info();
        for i in &mut self.ifaces {
            (i.ip, i.gateway) = address_of(&ips, i.luid, &i.mac);
            let w = if i.kind == "Wi-Fi" { wifi.get(&i.guid).cloned().unwrap_or_default() } else { WifiInfo::default() };
            i.ssid = w.ssid;
            // "802.11ax, 5 GHz"
            i.wifi = [w.standard, w.band].into_iter().filter(|s| !s.is_empty()).collect::<Vec<_>>().join(", ");
        }
        match &self.busiest {
            Some((luid, alias)) => {
                self.iface_name = alias.clone();
                let mac = self.ifaces.iter().find(|i| i.luid == *luid).map_or("", |i| i.mac.as_str());
                (self.iface_ip, self.iface_gateway) = address_of(&ips, *luid, mac);
            }
            None => {
                self.iface_name.clear();
                self.iface_ip.clear();
                self.iface_gateway.clear();
            }
        }
    }
}

/// "AA:BB:CC:DD:EE:FF"
fn mac_text(b: &[u8]) -> String {
    b.iter().map(|b| format!("{b:02X}")).collect::<Vec<_>>().join(":")
}

/// The IPv4 configuration of an adapter.
#[derive(Default)]
struct Ipv4 {
    mac: String,
    /// comma separated
    ip: String,
    gateway: String,
}

/// IP and gateway of the card `luid`. Behind an external Hyper-V switch the card itself has none:
/// they are on the virtual adapter that took over its MAC address.
fn address_of(table: &HashMap<u64, Ipv4>, luid: u64, mac: &str) -> (String, String) {
    let own = table.get(&luid).filter(|a| !a.ip.is_empty());
    let found = own.or_else(|| table.values().find(|a| !mac.is_empty() && a.mac == mac && !a.ip.is_empty()));
    found.map(|a| (a.ip.clone(), a.gateway.clone())).unwrap_or_default()
}

/// luid -> the IPv4 configuration of every adapter.
fn ipv4_table() -> HashMap<u64, Ipv4> {
    let mut out: HashMap<u64, Ipv4> = HashMap::new();
    unsafe {
        let flags = GAA_FLAG_SKIP_ANYCAST | GAA_FLAG_SKIP_MULTICAST | GAA_FLAG_SKIP_DNS_SERVER | GAA_FLAG_INCLUDE_GATEWAYS;
        let mut size = 16 * 1024u32;
        let mut buf = vec![0u8; size as usize];
        let mut r = GetAdaptersAddresses(AF_INET.0 as u32, flags, None, Some(buf.as_mut_ptr() as *mut _), &mut size);
        if r == 111 {
            buf.resize(size as usize, 0);
            r = GetAdaptersAddresses(AF_INET.0 as u32, flags, None, Some(buf.as_mut_ptr() as *mut _), &mut size);
        }
        if r != ERROR_SUCCESS.0 {
            return out;
        }
        let mut p = buf.as_ptr() as *const IP_ADAPTER_ADDRESSES_LH;
        while !p.is_null() {
            let a = &*p;
            let len = (a.PhysicalAddressLength as usize).min(a.PhysicalAddress.len());
            let entry = out.entry(a.Luid.Value).or_default();
            entry.mac = mac_text(&a.PhysicalAddress[..len]);
            let mut u = a.FirstUnicastAddress;
            while !u.is_null() {
                let sa = (*u).Address.lpSockaddr;
                if !sa.is_null() && (*sa).sa_family == AF_INET {
                    let sin = &*(sa as *const SOCKADDR_IN);
                    let b = sin.sin_addr.S_un.S_un_b;
                    let e = &mut entry.ip;
                    if !e.is_empty() {
                        e.push_str(", ");
                    }
                    // with the prefix length: "10.10.24.30/24"
                    e.push_str(&format!("{}.{}.{}.{}/{}", b.s_b1, b.s_b2, b.s_b3, b.s_b4, (*u).OnLinkPrefixLength));
                }
                u = (*u).Next;
            }
            let mut g = a.FirstGatewayAddress;
            while !g.is_null() {
                let sa = (*g).Address.lpSockaddr;
                if !sa.is_null() && (*sa).sa_family == AF_INET {
                    let b = (*(sa as *const SOCKADDR_IN)).sin_addr.S_un.S_un_b;
                    entry.gateway = format!("{}.{}.{}.{}", b.s_b1, b.s_b2, b.s_b3, b.s_b4);
                    break;
                }
                g = (*g).Next;
            }
            p = a.Next;
        }
    }
    out
}

#[derive(Clone, Default)]
struct WifiInfo {
    ssid: String,
    /// "802.11ax" etc., from the PHY type of the association; "" when unknown
    standard: String,
    /// "2.4 GHz", "5 GHz", "6 GHz" from the channel centre frequency of the joined BSS
    band: String,
}

/// Interface GUID -> network, standard and band of the joined Wi-Fi (wlanapi).
fn wifi_info() -> HashMap<GUID, WifiInfo> {
    use windows::Win32::NetworkManagement::WiFi::{dot11_BSS_type_any, WlanGetNetworkBssList, DOT11_PHY_TYPE};
    let mut out = HashMap::new();
    unsafe {
        let mut version = 0u32;
        let mut client = HANDLE::default();
        if WlanOpenHandle(2, None, &mut version, &mut client) != 0 {
            return out;
        }
        let mut list = std::ptr::null_mut();
        if windows::Win32::NetworkManagement::WiFi::WlanEnumInterfaces(client, None, &mut list) == 0 && !list.is_null() {
            let n = (*list).dwNumberOfItems as usize;
            let items = std::slice::from_raw_parts((*list).InterfaceInfo.as_ptr(), n);
            for it in items {
                let mut size = 0u32;
                let mut data: *mut core::ffi::c_void = std::ptr::null_mut();
                if WlanQueryInterface(client, &it.InterfaceGuid, wlan_intf_opcode_current_connection, None, &mut size, &mut data, None) == 0 && !data.is_null() {
                    let attrs = &*(data as *const WLAN_CONNECTION_ATTRIBUTES);
                    let assoc = &attrs.wlanAssociationAttributes;
                    let ssid = &assoc.dot11Ssid;
                    let len = (ssid.uSSIDLength as usize).min(ssid.ucSSID.len());
                    let name = String::from_utf8_lossy(&ssid.ucSSID[..len]).to_string();
                    let bssid = assoc.dot11Bssid;
                    let standard = phy_name(assoc.dot11PhyType);
                    WlanFreeMemory(data);
                    if name.is_empty() {
                        continue;
                    }
                    // the joined BSS tells the channel centre frequency, hence the band
                    let mut band = String::new();
                    let mut bss = std::ptr::null_mut();
                    if WlanGetNetworkBssList(client, &it.InterfaceGuid, None, dot11_BSS_type_any, false, None, &mut bss) == 0 && !bss.is_null() {
                        let m = (*bss).dwNumberOfItems as usize;
                        let entries = std::slice::from_raw_parts((*bss).wlanBssEntries.as_ptr(), m);
                        if let Some(e) = entries.iter().find(|e| e.dot11Bssid == bssid) {
                            band = band_name(e.ulChCenterFrequency);
                        }
                        WlanFreeMemory(bss as *const _);
                    }
                    out.insert(it.InterfaceGuid, WifiInfo { ssid: name, standard, band });
                }
            }
            WlanFreeMemory(list as *const _);
        }
        let _ = WlanCloseHandle(client, None);
    }
    return out;

    fn phy_name(t: DOT11_PHY_TYPE) -> String {
        match t.0 {
            4 => "802.11a",
            5 => "802.11b",
            6 => "802.11g",
            7 => "802.11n",
            8 => "802.11ac",
            9 => "802.11ad",
            10 => "802.11ax",
            11 => "802.11be",
            _ => "",
        }
        .to_string()
    }

    /// centre frequency in kHz -> band
    fn band_name(khz: u32) -> String {
        let mhz = khz / 1000;
        match mhz {
            2400..=2500 => "2.4 GHz",
            5150..=5925 => "5 GHz",
            5926..=7125 => "6 GHz",
            57000..=71000 => "60 GHz",
            _ => "",
        }
        .to_string()
    }
}

/// Posted to the hidden window on every interface change (see `watch`).
pub const WM_APP_NET: u32 = windows::Win32::UI::WindowsAndMessaging::WM_APP + 2;

static WATCH_HWND: std::sync::atomic::AtomicIsize = std::sync::atomic::AtomicIsize::new(0);

/// Post WM_APP_NET to `hwnd` on every interface change (adapter plugged or pulled, link up or
/// down). The first notification fires at once.
pub fn watch(hwnd: HWND) {
    use std::sync::atomic::Ordering;
    use windows::Win32::Networking::WinSock::AF_UNSPEC;
    use windows::Win32::UI::WindowsAndMessaging::PostMessageW;
    unsafe extern "system" fn changed(_ctx: *const core::ffi::c_void, _row: *const MIB_IPINTERFACE_ROW, _kind: MIB_NOTIFICATION_TYPE) {
        let h = WATCH_HWND.load(Ordering::Relaxed);
        if h != 0 {
            let _ = PostMessageW(HWND(h as *mut _), WM_APP_NET, WPARAM(0), LPARAM(0));
        }
    }
    WATCH_HWND.store(hwnd.0 as isize, Ordering::Relaxed);
    let mut handle = HANDLE::default();
    let r = unsafe { NotifyIpInterfaceChange(AF_UNSPEC, Some(changed), None, true, &mut handle) };
    if r != ERROR_SUCCESS {
        crate::util::log(&format!("net: NotifyIpInterfaceChange failed: {}", r.0));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::Duration;

    #[test]
    fn a_card_behind_a_virtual_switch_shows_the_address_of_its_twin() {
        let of = |mac: &str, ip: &str, gateway: &str| Ipv4 { mac: mac.into(), ip: ip.into(), gateway: gateway.into() };
        let table = HashMap::from([(1, of("AA:01", "", "")), (2, of("AA:01", "10.0.0.2/24", "10.0.0.1")), (3, of("BB:02", "172.16.0.1/20", "")), (4, of("", "10.8.0.2/24", ""))]);
        assert_eq!(address_of(&table, 1, "AA:01"), ("10.0.0.2/24".to_string(), "10.0.0.1".to_string()));
        // its own address first; no address of an adapter that has nothing to do with it
        assert_eq!(address_of(&table, 3, "BB:02").0, "172.16.0.1/20");
        assert_eq!(address_of(&table, 5, "CC:03"), Default::default());
        assert_eq!(address_of(&table, 5, ""), Default::default());
    }

    #[test]
    fn this_pc_has_an_address() {
        // (a build machine without a network has none; the loopback address is always there)
        assert!(ipv4_table().values().any(|a| a.ip.starts_with("127.0.0.1")));
    }

    fn one(rx: u64) -> HashMap<u64, IfaceSample> {
        let s = IfaceSample { guid: GUID::zeroed(), alias: "eth".into(), description: "NIC".into(), kind: "Ethernet", up: true, rx, tx: 0, mac: String::new(), speed: 0 };
        HashMap::from([(7, s)])
    }

    #[test]
    fn a_new_or_restarted_counter_adds_nothing() {
        let mut n = Net::new(&[]);
        (n.prev, n.total_rx) = (None, 0);
        let t0 = Instant::now();
        // first seen with a huge count (up for days): only the baseline
        n.apply(one(1_000_000_000_000), t0);
        assert_eq!(n.total_rx, 0);
        n.apply(one(1_000_000_003_000), t0 + Duration::from_secs(1));
        assert_eq!(n.total_rx, 3000);
        assert!((n.rx_bps - 3000.0).abs() < 1.0);
        assert_eq!(n.deltas, vec![("NIC".to_string(), 3000, 0)]);
        // the adapter restarted its counter (after waking): no wrap to 18 EB
        n.apply(one(500), t0 + Duration::from_secs(2));
        assert_eq!(n.total_rx, 3000);
        assert!(n.deltas.is_empty());
    }

    #[test]
    fn the_total_since_start_counts_a_switched_off_adapter_as_the_statistics_do() {
        let mut n = Net::new(&[]);
        (n.prev, n.total_rx) = (None, 0);
        let t0 = Instant::now();
        let down = |rx| HashMap::from([(7, IfaceSample { up: false, ..one(rx).remove(&7).unwrap() })]);
        n.apply(down(1000), t0);
        n.apply(down(4000), t0 + Duration::from_secs(1));
        assert_eq!(n.deltas, vec![("NIC".to_string(), 3000, 0)]);
        assert_eq!(n.total_rx, 3000);
    }
}
