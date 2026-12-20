<div align="center">

<img src="https://cdn.jsdelivr.net/gh/twitter/twemoji@14.0.2/assets/svg/1f1e9-1f1ea.svg" width="18" alt="DE"> <a href="README.md">Deutsch</a> &nbsp;·&nbsp; <img src="https://cdn.jsdelivr.net/gh/twitter/twemoji@14.0.2/assets/svg/1f1ec-1f1e7.svg" width="18" alt="GB"> <b>English</b>

<img src="docs/images/en/banner.png" width="100%" alt="Gimbo Stats: a lean system monitor right in the Windows taskbar. For Windows 10 and 11, free, no telemetry, no account. On the right the CPU and disk panels above the strip">

[Download](../../releases/latest) · [Install](#install) · [Features](#features) · [Sensors](#sensors) · [Privacy](#privacy-and-security) · [Changelog](CHANGELOG.en.md)

</div>

## Features

- **A strip inside the taskbar**: CPU (a bar per core, P-core / E-core split, history chart), GPU,
  RAM, disk, network, battery and temperature widgets, and ring gauges for CPU, RAM and GPU. When
  Windows does not allow embedding, the strip floats over the taskbar in the same place.
- **Click a widget for a detail panel**, grouped and only as tall as its content (it scrolls when
  the screen is too small): history charts,
  top processes, cores and clocks, CPU and GPU with a table Now · Avg · Min · Max since start (load,
  temperature, power, clocks; "Reset" below starts them again, also in the sensors panel), network adapters (Wi-Fi
  network, IP, MAC, current throughput and link speed), battery.
- **Battery**: charge level with a chart of the last 3 hours, the time until full while charging and
  the time left on battery, each with the clock time. Charging and discharge power (Now · Avg · Min ·
  Max), voltage, battery saver, "Since unplugged" (running time, used, average draw, how long a full
  battery lasts). Condition: health, wear, capacity now and when new, charge cycles, plus maker,
  manufacturing date and temperature as far as the battery reports them.
- **Network**: internal IP and gateway, the external IP on request (see
  [Privacy](#privacy-and-security)), traffic since start, today, this month and in total, plus the
  programs receiving and sending the most right now (with administrator rights).
- **Traffic statistics** ("Open statistics" in the network panel): day, week, month, year or all
  time, a custom range by dragging over the chart, filters by adapter and direction, bars, line or
  table, monthly overview, records (peak rates also in Mbit/s), split by adapter and CSV export. Optionally Gimbo Stats warns at
  80 and 100 % of a monthly data cap (limit and reset day of your choice, off by default).
- **Disks with SMART**: in the detail panel a table with one row per drive (a card when there is
  only one): volumes with free space (including volumes spread over several drives), temperature,
  read/write and SMART with health in percent (life left, with “Caution” or “Bad” minus suspicious
  sectors) and use. Which drives it lists, and how many before
  the rest can be expanded, is set under Settings > Detail windows; drives with a warning always come
  first. **Details** shows the “Drives” window: health, life left, temperature with limits, power-on hours,
  data read and written, volumes and every SMART value as a table (such as reallocated, pending and
  uncorrectable sectors, wear, spare), each explained on hover; values worth a look in orange,
  critical ones in red. SMART needs administrator rights.
- **Colours with a meaning**: values in one colour, colour only where it says something
  (read/write, received/sent, health). Two-step warnings, orange first, then red: temperatures,
  load, nearly full drives, battery level, SMART.
- **Sensors panel**: CPU, GPU, motherboard, memory modules and drives in groups, each value with its
  average and peak since start (temperatures, clocks, fans, voltages, power). Memory modules with
  slot and channel, maker, active timings (CL-tRCD-tRP-tRAS, command rate), JEDEC standard values and
  temperature.
- **Make it your own**: the text size set separately for the taskbar, detail windows, the statistics
  window and notifications, plus titles and small text on their own. Own short names such as
  “Ryzen 7” or “RTX 4070” as the title. Own colours with a colour picker (colour field, hue, hex
  code, recently used colours) for the accent colour, every module, the values in the taskbar,
  every measured value in the windows (fixed details such as model or size stay neutral), average,
  minimum and maximum, and received and sent data. Spacing in the taskbar between the items and at the edges with a slider.
- **Customise the detail windows**: click “Customise” at the top right (it shows while the mouse is
  over the window) and hide or show every part with a tick, from a whole section to a single row.
  The arrows next to it, or dragging with the mouse, rearrange everything; “Original order” undoes it.
- **Settings window** (right click > Settings…) on nine pages with groups as in the other Gimbo
  apps: General (startup, language, measuring), Taskbar (placement, widgets in the strip, spacing),
  Widgets (choice, order, colours), Detail windows, Appearance (theme, text, text colours), Sensors,
  Notifications, Privacy, and Updates and info.
- **Settings file**: under Settings > Updates and info it can be opened, backed up to a file,
  restored from a backup or reset to the factory settings (the previous one stays as
  `config-<date>-<time>.bak`). What you change in `config.toml` by hand, Gimbo Stats takes over as soon as you
  save; a file with a typo leaves the settings as they are, a notification names the spot, and your
  version is kept as `config.toml.bad`.
- **Notifications**, e.g. "warn when CPU usage stays above 90% for 60 seconds". Values the device
  cannot measure never raise a notification. A CPU or memory warning names the program using the
  most; a click opens the matching panel, where it can be ended. Optional rules warn when one program
  has been using the microphone or the camera for longer than you set, when one program's memory
  keeps growing for hours, when a local drive is almost full, and when the battery reaches a level
  while charging (such as 80 %, to spare it). Notifications wait while a
  full-screen game or presentation runs or Focus is on. Instead of the own card they can come through
  Windows and then stay in the notification centre (Settings > Notifications; with the installed copy).
- **Updates**: Settings > Updates and info shows the version; a click looks for a new one on GitHub, a second
  one downloads it, checks it against the SHA-256 checksum GitHub publishes, replaces the files and
  restarts. Only a release with a valid Gimbo signature is installed: the checksum is signed with
  the Gimbo key, which stays on the developer's PC. A taken-over GitHub account alone cannot ship a
  false update this way. By default Gimbo Stats looks once a day by itself and installs an update when no
  window is open (both can be switched off). An update found shows at once what is new, and
  "Changes" holds the whole changelog of every version to fold open, offline too.
- **Windows sized to their content**: settings, statistics and drives remember the size you give
  them; the first time they fit their content, at most 70 % of the screen height, the rest scrolls
  with a slim scroll bar as in Windows 11.
- **LibreHardwareMonitor update on request**: Settings > Sensors shows the version of the sensor
  library; a click looks for a newer one, a second click installs it (details under [Sensors](#sensors)).
- **German and English.** The Windows display language is picked automatically; Settings > General
  changes it.

## Screenshots

Captures of the application's own canvas from an isolated test instance without administrator rights
(so without CPU temperature), dark theme. Process names and IP and MAC addresses are redacted, the
traffic figures, the SMART values and the battery values are made-up sample data (the machine has no battery).

| CPU | Memory |
|---|---|
| ![CPU detail panel](docs/images/en/popup-cpu.png) | ![Memory detail panel](docs/images/en/popup-mem.png) |
| **Network** | **Disk** |
| ![Network detail panel](docs/images/en/popup-net.png) | ![Disk detail panel](docs/images/en/popup-disk.png) |
| **GPU** | **Sensors** |
| ![GPU detail panel](docs/images/en/popup-gpu.png) | ![Sensors panel](docs/images/en/popup-sensors.png) |
| **Battery, charging** | **Battery, on battery** |
| ![Battery panel while charging](docs/images/en/popup-battery-charging.png) | ![Battery panel on battery](docs/images/en/popup-battery-discharging.png) |
| **Customise** (unticked = hidden) | |
| ![Sensors panel while customising](docs/images/en/popup-customize.png) | |

**Traffic statistics**

![Traffic statistics window](docs/images/en/traffic.png)

**Drives with SMART values**

![Drives window with health, volumes and the SMART table](docs/images/en/drives.png)

**Settings**

![General settings](docs/images/en/settings-0.png)

<details>
<summary>More settings pages</summary>

**Taskbar**

![Taskbar settings with placement, widgets in the strip and spacing](docs/images/en/settings-1.png)

**Widgets**

![Widgets on the taskbar, available widgets and module colours](docs/images/en/settings-2.png)

**Detail windows**

![Detail windows with transparency, process list, own names, CPU and drives](docs/images/en/settings-3.png)

**Appearance (with the colour picker open)**

![Appearance with theme, accent colour, text and text colours](docs/images/en/settings-4.png)

**Sensors**

![Sensor settings with the LibreHardwareMonitor update](docs/images/en/settings-5.png)

**Notifications**

![Notifications with Windows notifications and rules](docs/images/en/settings-6.png)

**Privacy**

![Privacy settings](docs/images/en/settings-7.png)

**Updates and info**

![Updates and info with the update, the settings file (back up, restore, reset), folder and licences](docs/images/en/settings-8.png)

</details>

The [capture guide](docs/screenshots.md) shows how these images are made.

## Install

**With the installer (recommended, no administrator rights):**

1. Download `GimboStats-Setup-<version>-x64.exe` from [Releases](../../releases/latest) and run it.
2. The program is installed for your user account to `%LOCALAPPDATA%\Programs\Gimbo Stats`, added to the
   Start menu and to Settings > Apps and, if you like, started with Windows.
   `GimboStats-Setup-<version>-x64.exe --quiet` installs without questions (for scripts).
3. **Uninstall:** Settings > Apps > Gimbo Stats > Uninstall. The taskbar is left as it was; you are
   asked whether to delete your settings as well.

**Portable (no installation):** download `GimboStats-<version>-x64.zip`, unzip it and run `GimboStats.exe`
straight from the folder, for example from a USB stick. In the unzipped folder, `Install.cmd` installs just like
the installer.

**Coming from Windows Stats:** Gimbo Stats was called *Windows Stats* up to version 2.3.5 and has been part of
the Gimbo family since 3.0.0. Its first start takes everything over: a running old version is closed, the settings
and statistics move from `%APPDATA%\WindowsStats` to `%APPDATA%\GimboStats`, and starting with Windows (also the
task of the "Run as administrator" option) then points to Gimbo Stats. If the ZIP was unzipped over an old folder,
Gimbo Stats removes `WindowsStats.exe` and the old sensor helper there; `Install.cmd` also replaces an old
installation and its Start menu entry. A folder you created yourself, such as `C:\Program Files\Windows Stats`,
keeps its name. From an installed Windows Stats 2.x, just run the Gimbo Stats installer: it replaces the old
installation, and the first start then moves everything over as described.

**With administrator rights (all sensors):** CPU temperature, power, fans and motherboard voltages
need the [PawnIO](https://pawnio.eu) driver and Gimbo Stats running with administrator rights. For
this, **Run as administrator** in Settings > General is on by default: Windows asks at start, then
Gimbo Stats runs with administrator rights. If you do not want that, switch the option off there.

- With **Start with Windows** on, a task in Task Scheduler starts it (`GimboStats`, at sign-in,
  highest privileges), so signing in brings no prompt; the normal autostart entry goes away.
- A normal start (Start menu, double-click) asks Windows for the rights every time. Saying no lets
  Gimbo Stats run without administrator rights.
- Turning it off brings the normal autostart back; the rights last until the next start.
- Your account needs administrator rights.

**Security:** a copy that starts with administrator rights belongs in a folder only administrators
can change. In your user profile (where `Install.cmd` puts it), a program running under your account
could swap the file, and it would run with administrator rights at your next sign-in. Gimbo Stats warns when the option is turned on in such a folder. Safer:
in an **administrator** PowerShell inside the unzipped folder, copy it to `C:\Program Files\Gimbo Stats`,
start it from there and turn the option on:

```powershell
$dir = 'C:\Program Files\Gimbo Stats'
New-Item -ItemType Directory -Force $dir | Out-Null
Copy-Item -Recurse -Force .\* $dir
```

> The executable has no code signing certificate (Authenticode). Some antivirus products flag new programs without one by
> heuristics; the source is here, and you can build it yourself (see [Build](#build)).

## Usage

- **Left click:** the widget's detail panel. **Right click:** a short menu with *Settings…*,
  *Widgets…*, *Traffic statistics…*, *Drives…* and *Exit*; when an update is ready, it can be
  installed from there too. Everything you can set is in the settings window.
- **Drag and drop:** reorder the widgets on the strip.
- **Double click:** Task Manager.
- **Keyboard:** the drives, statistics and settings windows scroll with Page Up/Down, Home, End and
  the arrow keys; Esc closes them.
- On Windows 11 the strip never covers the task list buttons: if the chosen side has no room it
  moves to the other side, and if that is not enough either, the trailing widgets are hidden until
  there is space again.

## Sensors

| Value | Source | Administrator rights / driver |
|---|---|---|
| Disk temperature, SSD/HDD | Windows storage queries | Not needed |
| SMART (health, life left, every value) | LibreHardwareMonitor helper | **Required** |
| Battery: capacity, cycles, voltage, manufacturing date | Windows battery driver | Not needed |
| GPU temperature, fan | Display driver (what Task Manager shows) | Not needed (dedicated GPUs) |
| GPU clock, voltage, hot spot, memory | LibreHardwareMonitor helper | Not needed |
| CPU temperature, power, fans, motherboard voltages | LibreHardwareMonitor + PawnIO driver | **Required** (see [Install](#install)) |
| Active memory timings | LibreHardwareMonitor + PawnIO driver (memory controller) | **Required**; JEDEC values and module temperature from the SPD chip |

Advanced sensors are on by default (they can be switched off in **Settings > Sensors**). A separate process,
`sensors\GimboStats.Sensors.exe`, runs with the rights of Gimbo Stats (about 60 MB of memory)
and ends together with it. It reads only what is on screen: the CPU all the time, the GPU every few
seconds in the background, and the motherboard, memory modules, drives and SMART only while their
window is open. The drives are read one after another on threads of their own: one that is asleep or hangs
does not hold up the CPU, GPU and other readings and shows “No answer”. Where the sensor library cannot handle a drive, the helper
reads its SMART values straight from Windows (SATA drives); why is noted in
`%APPDATA%\GimboStats\sensors.log`. Gimbo Stats **never installs a driver**. Unsupported readings stay empty
instead of showing made-up values.

**Updating LibreHardwareMonitor:** Settings > Sensors shows the installed version. **Check for
updates** asks nuget.org for the newest stable release; if there is one, **Update to …** installs it:
the sensor helper is stopped, every package is checked against the SHA-512 that nuget.org publishes,
the files are replaced, the helper is tested with them and started again. If the test fails, the
previous files are put back. Writing to the program folder needs the rights the folder demands (for
`C:\Program Files` an elevated Gimbo Stats).

## Privacy and security

- **No** telemetry. No network ports, no internet connection needed. Once a day Gimbo Stats asks
  GitHub for the newest version (can be switched off in Settings > Updates and info); it sends
  nothing beyond what every web request contains. **Check for updates** in Settings > Sensors asks
  nuget.org for a newer LibreHardwareMonitor.
- **The external IP is on by default** (it can be switched off in Settings > Privacy; once off, only a
  click on **Fetch** in the network panel turns it on again). Only while the network panel is open and about
  every 5 minutes and after a network change, Gimbo Stats asks Cloudflare's `https://1.1.1.1/cdn-cgi/trace` for the
  address; Cloudflare sees your IP doing so.
- The traffic statistics stay on the device: received and sent bytes per adapter and day (the last weeks also per
  hour) in
  `%APPDATA%\GimboStats\traffic.csv`, without destinations or content. The statistics window
  resets them in whole or in part.
- The network panel offers optional latency measurement. It is off by default. While the network
  panel is open, it sends ICMP echo requests only to the address you choose. Hostnames may require a
  DNS lookup. It never falls back to TCP or probes adapter DNS servers or gateways.
- **Microphone and camera warnings are off by default.** When switched on, Gimbo Stats looks, every
  few seconds, at which programs have a recording stream open on a microphone and at the usage
  records Windows keeps for its own privacy page. It never listens: no sound or image is read,
  recorded, stored or sent.
- Asks for administrator rights only with **Run as administrator** on (on by default; saying no to
  the Windows prompt lets it run without them; when off, `asInvoker`); its own
  settings use only per-user keys (`HKCU`), plus the `GimboStats` task in Task Scheduler with the
  option.
- Measuring runs on its own thread, so the window embedded in the taskbar never waits for it and
  cannot make Explorer hang. When Explorer restarts, the strip reattaches by itself.
- Settings live in `%APPDATA%\GimboStats\config.toml`, the log in `GimboStats.log`. A setting
  with an invalid value is dropped on its own; the rest of the file is kept. Changes made by hand
  are taken over as soon as the file is saved.

## Performance

Measured with version 2.0.0 on an AMD Ryzen 7 5700X (16 logical cores) with an RTX 4070 SUPER on
Windows 11, with administrator rights, ten widgets (temperature, CPU, GPU, RAM, disk, network),
updating every second, all windows closed, over two minutes each:

| Process | CPU | Private memory |
|---|---|---|
| `GimboStats.exe` | 0.6–0.8% of one core, about **0.05% of the machine's CPU** | about 43 MB |
| `GimboStats.Sensors.exe` (extended sensors) | about 0.4% of one core | about 55 MB |

Reading every value once takes about 1.8 ms. Since 2.0.0 the sensor helper reads only what is on
screen (before, about 1.3% of one core). CPU load matches Task Manager within 2 points
(`scripts\compare-taskmgr.ps1`, details in [REPORT.md](REPORT.md)).

Animations redraw the strip a few times after each update while the values glide; they can be turned
off in Settings > Appearance and stay off while animation effects are off in Windows.

## Build

- Rust 1.99, `x86_64-pc-windows-gnu` (`rust-toolchain.toml`); a project-local toolchain in
  `.toolchain` is used when present.
- .NET SDK 8 or newer, only for the optional sensor helper (.NET Framework 4.8).

```powershell
powershell -ExecutionPolicy Bypass -File scripts\build.ps1 -Test
```

Output: `target\release\GimboStats.exe` and `dist\GimboStats-<version>-x64.zip` (app, sensor
helper, licences, `Install.cmd`), plus the installer `dist\GimboStats-Setup-<version>-x64.exe` (`helpers\setup`:
carries the ZIP and installs it with `GimboStats.exe --install`). Icon, version information and manifest are
embedded by `build.rs`.

On GitHub, `.github/workflows/build.yml` builds and tests every push to `main`. With a new version in `Cargo.toml` and a
section for it in both changelogs it creates the release as a draft (tag `v<version>`, package, text from the changelogs through
`scripts\release-notes.py`, plus a table of SHA-256 checksums). It is published only once it is signed with the
Gimbo key; then it is the latest version, also for a beta.

## Command line

```
GimboStats.exe                   start
GimboStats.exe --settings        open the settings window
GimboStats.exe --install         install for this user (--quiet: no questions, for scripts)
GimboStats.exe --uninstall       uninstall (--quiet: no questions, settings kept)
GimboStats.exe --quit            close the running app cleanly
GimboStats.exe --dump 10 1000    print 10 samples as JSON lines
GimboStats.exe --taskbar-items   list the taskbar's items (diagnostics)
GimboStats.exe --version
```

## Tests

```powershell
cargo test --release                                                   # unit tests
powershell -ExecutionPolicy Bypass -File scripts\compare-taskmgr.ps1   # compare with Windows' own counters
```

Taskbar integration and real sensors can only be checked on Windows 10/11 hardware.

## FAQ and known limitations

**Why do SmartScreen or antivirus products warn about the download?** The executable has no code
signing certificate. SmartScreen can warn about an unrecognized publisher, and antivirus heuristics may flag a new
release. Download only from this repository's Releases page.

**Why is CPU temperature unavailable?** It needs the sensor helper, the PawnIO driver and Windows
Stats running with administrator rights (see [Install](#install)). Hardware support varies;
unavailable values stay unavailable.

**Can I show the strip on every monitor?** Yes, since 3.0.2: Settings > Taskbar > "Show on all
taskbars". This needs "Show my taskbar on all displays" turned on in Windows. Each strip opens its windows on its
own display; dragging and arranging widgets works on the main taskbar.

**Why does the strip float or hide some widgets?** When Windows refuses taskbar embedding, it floats
in the same area. On Windows 11 it may move sides or hide trailing widgets to avoid covering task
buttons. It hides over a full-screen application.

**Where do I report a problem?** Open an issue with the Windows version/build, the Gimbo Stats
version and steps to reproduce. Remove private information from
`%APPDATA%\GimboStats\GimboStats.log` before attaching it.

## Code signing policy

The executable has no code signing certificate (Authenticode). Every release since 3.5.1 carries the Gimbo
signature, though: the SHA-256 checksums of the packages are signed with the Gimbo key, and the updater installs
only packages with a valid signature. See the [code signing and privacy policy](CODE_SIGNING.md).

## Acknowledgements

Gimbo Stats stands on the work of others. Thank you:

- **[husodrn46](https://github.com/husodrn46)** for **[windows-stats](https://github.com/husodrn46/windows-stats)**
  (MIT), the project this one continues.
- **[Oleksandr Zhabotynskyi](https://github.com/mgvs)** for **[winstats](https://github.com/mgvs/winstats)**
  (MIT): the taskbar embedding, the collectors, the panels and the context menu started there.
- **[Serhiy Mytrovtsiy](https://github.com/exelban)** for **[Stats](https://github.com/exelban/stats)**
  (MIT), the model for the look and behaviour (no code from it is used).
- **The [LibreHardwareMonitor](https://github.com/LibreHardwareMonitor/LibreHardwareMonitor)
  contributors** (MPL-2.0) for the library behind the optional sensor helper, and
  **[Blacktempel](https://github.com/Blacktempel)** for DiskInfoToolkit, RAMSPDToolkit and
  BlackSharp.
- **[namazso](https://github.com/namazso)** for **[PawnIO](https://pawnio.eu)** and PawnIO.Modules.
- **James F. Bellinger** for [HidSharp](https://www.zer7.com/software/hidsharp) (Apache-2.0).
- **Microsoft and the [windows-rs](https://github.com/microsoft/windows-rs) contributors**, the
  **.NET Foundation**, the **[serde](https://serde.rs) and [toml](https://github.com/toml-rs/toml)
  maintainers** and **the Rust project**.

<p align="center"><img src="docs/banner.png" width="760" alt="Gimbo Stats"></p>

## Licence

MIT. Details and the third-party components used: [LICENSE](LICENSE),
[THIRD-PARTY-NOTICES.md](THIRD-PARTY-NOTICES.md), `licenses\`. In the app: Settings > Updates and info >
About Gimbo Stats.
