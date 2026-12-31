<div align="center">

<img src="https://cdn.jsdelivr.net/gh/twitter/twemoji@14.0.2/assets/svg/1f1e9-1f1ea.svg" width="18" alt="DE"> <a href="README.md">Deutsch</a> &nbsp;·&nbsp; <img src="https://cdn.jsdelivr.net/gh/twitter/twemoji@14.0.2/assets/svg/1f1ec-1f1e7.svg" width="18" alt="GB"> <b>English</b>

<img src="docs/images/en/banner.png" width="100%" alt="Gimbo Stats: a lean system monitor right in the Windows taskbar. On the right the CPU and disk panels above the strip">

**A system monitor right in the Windows taskbar: CPU, GPU, RAM, drives, network and sensors at a glance.**

Strip in the taskbar · detail panels with processes · sensors and SMART · traffic statistics · alerts · signed updates

![Version](https://img.shields.io/github/v/release/Hiarni/Gimbo-Stats?label=Version&color=5b6cff)
![Windows](https://img.shields.io/badge/Windows-10%2F11-0078d4?logo=data:image/svg%2Bxml;base64,PHN2ZyB4bWxucz0naHR0cDovL3d3dy53My5vcmcvMjAwMC9zdmcnIHZpZXdCb3g9JzAgMCAyNCAyNCcgZmlsbD0nd2hpdGUnPjxwYXRoIGQ9J00zIDNoMThhMSAxIDAgMCAxIDEgMXYxMmExIDEgMCAwIDEtMSAxaC03djJoM3YySDd2LTJoM3YtMkgzYTEgMSAwIDAgMS0xLTFWNGExIDEgMCAwIDEgMS0xem0xIDJ2MTBoMTZWNXonLz48L3N2Zz4%3D&logoColor=white)
![Rust](https://img.shields.io/badge/Rust-Win32-ce422b?logo=rust&logoColor=white)
![License](https://img.shields.io/badge/License-MIT-f5a623)

[**Download**](../../releases/latest) · [**All versions**](../../releases) · [**Changelog**](CHANGELOG.en.md)

<sub>Windows 10/11 (64-bit) · installer or portable ZIP · no account, no telemetry · English and German</sub>

</div>

## Quick start

1. Download and run the [installer](../../releases/latest) `GimboStats-Setup-…-x64.exe`. It installs for your account without admin rights (`--quiet` asks nothing). Portable: unzip the ZIP and run `GimboStats.exe`; this one file is all it needs (it unpacks the sensor helper to `%LOCALAPPDATA%\GimboStats`).
2. The strip appears in the taskbar. **Left-click** a widget for its detail panel, **double-click** for Task Manager, **right-click** for the menu with the settings, **drag** to reorder the widgets.
3. For the CPU temperature, fans and SMART, Windows asks for admin rights at start (**Run as administrator**, on by default). Saying no runs Gimbo Stats without them.

> SmartScreen warning: *More info* → *Run anyway*. The SHA-256 checksum in the release notes shows whether the file is genuine.

## Features

| Area | What it does |
|---|---|
| **Taskbar** | 17 widgets for CPU, GPU, RAM, drives, network, battery and temperature, depending on the module as a number, history, ring or bars per core. On the left or right of the taskbar, on every screen if you like. Floats over it when Windows does not allow embedding |
| **Detail panels** | One panel per module with its history and avg · min · max since the start, counted anew with "Reset". "Customise" hides any part and reorders it by dragging or with arrows |
| **Programs** | What uses the CPU, memory, GPU, drives or network the most. A click on a program keeps it in place and offers "Kill process" |
| **CPU and GPU** | Load per core, clock, power and temperature; for the graphics card also hotspot, VRAM, every fan and the driver version |
| **Memory** | Used, free and committed, with a chart of where the memory goes |
| **Network** | Rates, interfaces, Wi-Fi, internal and external IP and gateway, IP addresses copied with a click. The latency to Cloudflare or Google if you like |
| **Drives** | Partitions, temperature, read/write and SMART. A window of its own shows health, life and every SMART value explained |
| **Sensors** | Temperatures, clocks, fans, voltages and power of CPU, GPU, mainboard and memory modules including timings |
| **Battery** | Charge with history, time left, charge and discharge power, health, wear and cycle count |
| **Temperature history** | CPU, GPU and drives by day, week, month and year with average and peak, opened with a right click or from the sensors panel. It never wakes a sleeping hard disk and can be turned off |
| **Traffic** | Statistics by day, week, month, year and in total as bars, line or table. Filter by adapter, direction and period, records, CSV export, alert at 80 and 100 % of the data cap |
| **Look** | Light and dark theme, font, text sizes, spacing, transparency, your own short names for CPU and GPU. Colours per module and value with a colour picker |
| **Settings** | Nine pages, one topic each, including the update interval from 0.5 to 5 seconds. The settings file can be backed up, restored, reset and edited by hand |
| **Updates** | Looked for once a day and installed by themselves as soon as no window of Gimbo Stats and no full-screen program is open; both can be turned off. The signature is checked first, the changelog is in the settings. LibreHardwareMonitor updated at the push of a button |

### Alerts

All of them are off by default. Turn them on and set the limits under **Settings → Notifications**.

- **Load and temperature** of CPU, GPU, memory and drives. When the load is high, the alert also names the program that takes the most.
- **Drive health:** every six hours Gimbo Stats reads the SMART values and reports errors or a low remaining life before a drive fails (needs admin rights).
- **Fan standing still:** tells you when a fan you picked stops.
- **Also:** little free space, a program whose memory keeps growing, battery almost empty or charged, microphone or camera in use for long.
- **Last alerts:** the same page lists them with time, value and cause.
- **Pause** them with a right click on the strip: one hour, four hours or until 6 in the morning.
- **As an own card or through Windows**, then in the notification centre too. They wait during full screen; during "Do not disturb" Windows files them silently or they wait on the own card.

## What works, what doesn't

- **Requirements:** Windows 10 version 1607 or later, or Windows 11, 64-bit. Installer, sensors and updates need .NET Framework 4.8, part of Windows since Windows 10 version 1903.
- **CPU temperature, fans and mainboard voltages** need admin rights and the [PawnIO](https://pawnio.eu) driver, **SMART and the network per program** only admin rights. Gimbo Stats never installs a driver itself. What the hardware does not report stays empty.
- **With admin rights** Gimbo Stats starts at sign-in through the `GimboStats` task without a prompt. It is safer under `C:\Program Files`, where only administrators can change anything. Gimbo Stats warns when it is elsewhere. A portable copy in a place anyone may change never starts with admin rights.
- **On Windows 11** the strip never covers the program icons: short of room, it changes sides or hides the last widgets. It hides over full-screen programs.
- **On every screen** only where Windows shows the taskbar. Reordering widgets works on the main taskbar.
- **Camera alert:** newer Windows 11 builds no longer record camera use. The rule then shows "not measured".
- **Remove** it under Windows Settings → Apps. It deletes settings and statistics only after asking.
- **From Windows Stats** (up to 2.3.5) the first start takes over settings, statistics and autostart.

## What you can rely on

- Measuring runs on a thread of its own: the strip never waits for it and cannot block Explorer. When Explorer restarts, the strip attaches again.
- A hanging drive or sensor helper does not hold up the other values.
- About 0.05 % of the whole CPU and 43 MB of memory (Ryzen 7 5700X, panels closed). The CPU load differs from Task Manager by 2 points at most.
- A typo in `config.toml` leaves the settings as they are. Before every restore or reset the file so far is kept as `config-<date>-<time>.bak`.
- Updates install only with a valid signature of the Gimbo key ([CODE_SIGNING.md](CODE_SIGNING.md)).
- No account, no telemetry, no open ports. Connects only to GitHub (updates, once a day, can be turned off), nuget.org (LibreHardwareMonitor update at the push of a button) and Cloudflare `1.1.1.1` (external IP, only while the network panel is open, can be turned off). The latency check (off by default) pings only the address you choose. Statistics, temperature history, alerts and settings stay in `%APPDATA%\GimboStats`.

## Screenshots

<sub>Test instance without admin rights; process names, IP and MAC blacked out, traffic, temperature history, SMART and battery are sample data.</sub>

**Strip in the taskbar**

![Strip with GPU, CPU, memory, drives and network](docs/images/en/strip.png)

| CPU | Memory |
|---|---|
| ![CPU panel](docs/images/en/popup-cpu.png) | ![Memory panel](docs/images/en/popup-mem.png) |
| **Network** | **Disks** |
| ![Network panel](docs/images/en/popup-net.png) | ![Disk panel](docs/images/en/popup-disk.png) |
| **GPU** | **Sensors** |
| ![GPU panel](docs/images/en/popup-gpu.png) | ![Sensors panel](docs/images/en/popup-sensors.png) |
| **Battery charging** | **Battery discharging** |
| ![Battery panel while charging](docs/images/en/popup-battery-charging.png) | ![Battery panel on battery](docs/images/en/popup-battery-discharging.png) |
| **Customise** | **Right-click menu and alert** |
| ![Sensors panel while customising](docs/images/en/popup-customize.png) | ![Right-click menu with "Pause alerts"](docs/images/en/menu.png)<br><br>![Alert about the health of a drive](docs/images/en/toast.png) |

**Traffic statistics**

![Traffic statistics window](docs/images/en/traffic.png)

**Temperature history**

![Temperature history window with CPU, GPU and drives](docs/images/en/temps.png)

**Drives with SMART values**

![Drives window with health, partitions and SMART table](docs/images/en/drives.png)

**Settings**

![General settings](docs/images/en/settings-0.png)

<details>
<summary>More settings pages</summary>

![Taskbar](docs/images/en/settings-1.png)
![Widgets](docs/images/en/settings-2.png)
![Detail windows](docs/images/en/settings-3.png)
![Appearance](docs/images/en/settings-4.png)
![Colours with the colour picker open](docs/images/en/settings-5.png)
![Measuring and sensors](docs/images/en/settings-6.png)
![Notifications](docs/images/en/settings-7.png)
![Updates and info](docs/images/en/settings-8.png)

</details>

<p align="center"><img src="docs/banner.png" width="760" alt="Gimbo Stats"></p>

## License

[MIT](LICENSE), without warranty. Continued from [windows-stats](https://github.com/husodrn46/windows-stats) and [winstats](https://github.com/mgvs/winstats) (both MIT). LibreHardwareMonitor (MPL-2.0) and other components ship with it, see [THIRD-PARTY-NOTICES.md](THIRD-PARTY-NOTICES.md); a LibreHardwareMonitor update fetched with the button comes under its terms. Use only on your own PCs or with permission.

## Building

Rust 1.99 (GNU) and, for the sensor helper, the .NET SDK 8 or later:

```powershell
powershell -ExecutionPolicy Bypass -File scripts\build.ps1 -Test
```

The ZIP and the installer end up in `dist\`.
