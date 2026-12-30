<div align="center">

<img src="https://cdn.jsdelivr.net/gh/twitter/twemoji@14.0.2/assets/svg/1f1e9-1f1ea.svg" width="18" alt="DE"> <a href="CHANGELOG.md">Deutsch</a> &nbsp;·&nbsp; <img src="https://cdn.jsdelivr.net/gh/twitter/twemoji@14.0.2/assets/svg/1f1ec-1f1e7.svg" width="18" alt="GB"> <b>English</b>

<img src="docs/icon.png" width="72" alt="Gimbo Stats">

# Changelog

**Everything new in Gimbo Stats, newest version first.**

[Download](../../releases/latest) · [README](README.en.md)

</div>

## 4.0.1

- **A readable log**: `GimboStats.log` no longer fills up with lines about the free space in the taskbar, so what matters is kept longer

## 4.0.0

- **A warning before a drive fails**: if you like, Gimbo Stats reads the SMART data every six hours and reports errors or little life left
- **Temperature history**: a window of its own shows CPU, graphics card and drives over day, week, month and year with average and peak
- **Programs in the GPU window**: which program uses the graphics card and how much; the new alert for a high GPU load names it too
- **Last alerts**: the “Notifications” page lists them with time, value and cause
- **Pause the alerts**: with a right click for one hour, four hours or until 6 in the morning
- **Fan alert**: tells you when a chosen fan stands still
- **6 fixes**: protection of the settings folder with administrator rights, sensor values after long hibernation, detail windows when opened, and three notes

<details>
<summary><picture><img align="absmiddle" src="https://cdn.jsdelivr.net/gh/Hiarni/Gimbo-Stats@main/docs/badges/fix-en-6.svg" alt="6 bug fixes – Show list"></picture></summary>

<br>

| Area | What is better now |
|:--|:--|
| <picture><img src="https://img.shields.io/badge/Security-DC2626?style=flat-square" alt="Security"></picture> | With administrator rights Gimbo Stats accesses the settings folder only with the account's normal rights: a redirected folder no longer leads into protected places |
| <picture><img src="https://img.shields.io/badge/Installation-0EA5E9?style=flat-square" alt="Installation"></picture> | The question when uninstalling names everything that is deleted with the settings |
| <picture><img src="https://img.shields.io/badge/Network-14B8A6?style=flat-square" alt="Network"></picture> | The note on the external IP says when it is asked more often than every 5 minutes |
| <picture><img src="https://img.shields.io/badge/Drives-0EA5E9?style=flat-square" alt="Drives"></picture> | The note on data read and written is also right for NVMe drives |
| <picture><img src="https://img.shields.io/badge/Sensors-10B981?style=flat-square" alt="Sensors"></picture> | After several weeks of hibernation the sensor helper reads all values again right away |
| <picture><img src="https://img.shields.io/badge/Detail_windows-EC4899?style=flat-square" alt="Detail windows"></picture> | Until the first sample a window just opened says “collecting…”, not “nothing is sending or receiving” or “nothing is reading or writing” |

</details>

## 3.8.0

- **Settings rearranged**: each of the nine pages has one topic, all colours are on a page of their own, backup and reset are under "General", the texts are shorter
- **Portable means one file**: the ZIP holds only `GimboStats.exe` and the licence, the sensor helper is inside it
- **20 fixes**: among them process lists, drives, taskbar and uninstalling

<details>
<summary><picture><img align="absmiddle" src="https://cdn.jsdelivr.net/gh/Hiarni/Gimbo-Stats@main/docs/badges/fix-en-20.svg" alt="20 bug fixes – Show list"></picture></summary>

<br>

| Area | What is better now |
|:--|:--|
| <picture><img src="https://img.shields.io/badge/Processes-2563EB?style=flat-square" alt="Processes"></picture> | Apps with the same value no longer swap places in the CPU and memory lists |
| <picture><img src="https://img.shields.io/badge/Processes-2563EB?style=flat-square" alt="Processes"></picture> | A double click on an app icon no longer ends the app |
| <picture><img src="https://img.shields.io/badge/Processes-2563EB?style=flat-square" alt="Processes"></picture> | Apps on an unreachable network drive no longer freeze the strip |
| <picture><img src="https://img.shields.io/badge/Drives-0EA5E9?style=flat-square" alt="Drives"></picture> | Clicking a drive or network adapter always toggles the one clicked |
| <picture><img src="https://img.shields.io/badge/Drives-0EA5E9?style=flat-square" alt="Drives"></picture> | The only drive left stays visible |
| <picture><img src="https://img.shields.io/badge/Drives-0EA5E9?style=flat-square" alt="Drives"></picture> | A hot hard drive is no longer rated "Bad" |
| <picture><img src="https://img.shields.io/badge/Drives-0EA5E9?style=flat-square" alt="Drives"></picture> | The window says when SMART values are still being read or the sensors are off |
| <picture><img src="https://img.shields.io/badge/Drives-0EA5E9?style=flat-square" alt="Drives"></picture> | Command timeouts show the real count |
| <picture><img src="https://img.shields.io/badge/Taskbar-F59E0B?style=flat-square" alt="Taskbar"></picture> | Win+Tab no longer hides the floating strip |
| <picture><img src="https://img.shields.io/badge/Taskbar-F59E0B?style=flat-square" alt="Taskbar"></picture> | Full taskbar: no invisible area over the last button |
| <picture><img src="https://img.shields.io/badge/Taskbar-F59E0B?style=flat-square" alt="Taskbar"></picture> | The stand-in temperature says HDD when it comes from a hard drive |
| <picture><img src="https://img.shields.io/badge/Sensors-10B981?style=flat-square" alt="Sensors"></picture> | Total power no longer counts AMD integrated graphics such as the Radeon 780M twice |
| <picture><img src="https://img.shields.io/badge/Sensors-10B981?style=flat-square" alt="Sensors"></picture> | Memory temperature no longer shows the probe's limits |
| <picture><img src="https://img.shields.io/badge/Detail_windows-EC4899?style=flat-square" alt="Detail windows"></picture> | Moved sections can be hidden and dragged correctly |
| <picture><img src="https://img.shields.io/badge/Installation-0EA5E9?style=flat-square" alt="Installation"></picture> | If copying breaks off, the old version stays intact |
| <picture><img src="https://img.shields.io/badge/Installation-0EA5E9?style=flat-square" alt="Installation"></picture> | Uninstalling removes only its own files from a settings folder you chose |
| <picture><img src="https://img.shields.io/badge/Installation-0EA5E9?style=flat-square" alt="Installation"></picture> | Uninstalling keeps the autostart of a portable copy |
| <picture><img src="https://img.shields.io/badge/Updates-EF4444?style=flat-square" alt="Updates"></picture> | Sensor values keep running during the download, a stalled download ends |
| <picture><img src="https://img.shields.io/badge/Network-14B8A6?style=flat-square" alt="Network"></picture> | Internal IP and gateway also show when the network card is attached to an external Hyper-V switch |
| <picture><img src="https://img.shields.io/badge/Alerts-E5A00D?style=flat-square" alt="Alerts"></picture> | Windows notifications get their icon back when the image file is damaged |

</details>

## 3.7.1

- **41 fixes**: full screen on several monitors, alerts, drives, graphics cards, installation and more
- **Full screen and a second monitor**: the floating strip stays away from videos and games, even while you work next to them
- **Alerts**: every drive and program concerned gets its own, not only the first

<details>
<summary><picture><img align="absmiddle" src="https://cdn.jsdelivr.net/gh/Hiarni/Gimbo-Stats@main/docs/badges/fix-en-41.svg" alt="41 bug fixes – Show list"></picture></summary>

<br>

| Area | What is better now |
|:--|:--|
| <picture><img src="https://img.shields.io/badge/Taskbar-F59E0B?style=flat-square" alt="Taskbar"></picture> | The floating strip stays away from a full-screen window, even while you work or open a menu on the second screen |
| <picture><img src="https://img.shields.io/badge/Taskbar-F59E0B?style=flat-square" alt="Taskbar"></picture> | A full-screen video already running is also recognised after an update or an Explorer restart |
| <picture><img src="https://img.shields.io/badge/Taskbar-F59E0B?style=flat-square" alt="Taskbar"></picture> | After a game the strip shows current values at once |
| <picture><img src="https://img.shields.io/badge/Taskbar-F59E0B?style=flat-square" alt="Taskbar"></picture> | The second strip also moves at once when program buttons appear |
| <picture><img src="https://img.shields.io/badge/Taskbar-F59E0B?style=flat-square" alt="Taskbar"></picture> | Copilot between Start and the programs no longer takes space from the strip |
| <picture><img src="https://img.shields.io/badge/Alerts-E5A00D?style=flat-square" alt="Alerts"></picture> | After its limit is moved, an alert warns again |
| <picture><img src="https://img.shields.io/badge/Alerts-E5A00D?style=flat-square" alt="Alerts"></picture> | A second hot or full drive, or a second program using the microphone or camera, gets its own warning |
| <picture><img src="https://img.shields.io/badge/Alerts-E5A00D?style=flat-square" alt="Alerts"></picture> | “Memory growth” reports every growing program, not only the largest |
| <picture><img src="https://img.shields.io/badge/Alerts-E5A00D?style=flat-square" alt="Alerts"></picture> | Do not disturb also counts when notifications are off in Windows; data volume and update notes arrive through Windows |
| <picture><img src="https://img.shields.io/badge/Drives-0EA5E9?style=flat-square" alt="Drives"></picture> | Data read and written on SATA drives is no longer up to 1000 times too high |
| <picture><img src="https://img.shields.io/badge/Drives-0EA5E9?style=flat-square" alt="Drives"></picture> | The chosen drive stays chosen when another of the same model comes or goes |
| <picture><img src="https://img.shields.io/badge/Drives-0EA5E9?style=flat-square" alt="Drives"></picture> | A volume across several drives counts hidden ones too |
| <picture><img src="https://img.shields.io/badge/Drives-0EA5E9?style=flat-square" alt="Drives"></picture> | When a drive stops answering or after a long pause, no old SMART values appear |
| <picture><img src="https://img.shields.io/badge/GPU-D946EF?style=flat-square" alt="GPU"></picture> | A graphics card switched off or unplugged no longer shows an old temperature |
| <picture><img src="https://img.shields.io/badge/GPU-D946EF?style=flat-square" alt="GPU"></picture> | A graphics card missing at the start is found later |
| <picture><img src="https://img.shields.io/badge/GPU-D946EF?style=flat-square" alt="GPU"></picture> | Radeon Pro WX and Iris Xe MAX count as graphics cards of their own |
| <picture><img src="https://img.shields.io/badge/Sensors-10B981?style=flat-square" alt="Sensors"></picture> | DDR5: no wrong command rate any more, JEDEC timings rounded correctly |
| <picture><img src="https://img.shields.io/badge/Sensors-10B981?style=flat-square" alt="Sensors"></picture> | Mixed memory modules: each shows the values of its own chip |
| <picture><img src="https://img.shields.io/badge/Sensors-10B981?style=flat-square" alt="Sensors"></picture> | Two CPUs: the memory channels of both are counted |
| <picture><img src="https://img.shields.io/badge/Traffic-8B5CF6?style=flat-square" alt="Traffic"></picture> | “Busiest day” and the adapters follow the chosen direction |
| <picture><img src="https://img.shields.io/badge/Traffic-8B5CF6?style=flat-square" alt="Traffic"></picture> | Peaks also show with an adapter chosen when there is only one |
| <picture><img src="https://img.shields.io/badge/Traffic-8B5CF6?style=flat-square" alt="Traffic"></picture> | Records no longer overlap in a narrow window or with large text |
| <picture><img src="https://img.shields.io/badge/Traffic-8B5CF6?style=flat-square" alt="Traffic"></picture> | If saving fails at the last step, the previous file is kept |
| <picture><img src="https://img.shields.io/badge/Detail_windows-EC4899?style=flat-square" alt="Detail windows"></picture> | Detail windows no longer close when the strip of the other screen hides |
| <picture><img src="https://img.shields.io/badge/Detail_windows-EC4899?style=flat-square" alt="Detail windows"></picture> | The statistics and drives windows also get wider when you change the text size while they are closed |
| <picture><img src="https://img.shields.io/badge/Battery-22C55E?style=flat-square" alt="Battery"></picture> | UPS that counts in percent: no more wrong watt-hours and times |
| <picture><img src="https://img.shields.io/badge/Settings-3B82F6?style=flat-square" alt="Settings"></picture> | “Run as administrator” turned off also takes effect after a no to the Windows prompt |
| <picture><img src="https://img.shields.io/badge/Settings-3B82F6?style=flat-square" alt="Settings"></picture> | Restore and reset tell you when the settings file is in use |
| <picture><img src="https://img.shields.io/badge/Settings-3B82F6?style=flat-square" alt="Settings"></picture> | Files of another program are recognised when restoring |
| <picture><img src="https://img.shields.io/badge/Settings-3B82F6?style=flat-square" alt="Settings"></picture> | The file dialogs no longer keep a USB stick in use |
| <picture><img src="https://img.shields.io/badge/Settings-3B82F6?style=flat-square" alt="Settings"></picture> | The privacy text also names the latency check, the text size names the statistics and drives windows |
| <picture><img src="https://img.shields.io/badge/Updates-EF4444?style=flat-square" alt="Updates"></picture> | A notification tells you when the automatic installation fails |
| <picture><img src="https://img.shields.io/badge/Updates-EF4444?style=flat-square" alt="Updates"></picture> | “Install update” in the menu shows progress and errors |
| <picture><img src="https://img.shields.io/badge/Updates-EF4444?style=flat-square" alt="Updates"></picture> | The note after an update names the right page and opens it |
| <picture><img src="https://img.shields.io/badge/Updates-EF4444?style=flat-square" alt="Updates"></picture> | Sensor library: backup and restore survive a power cut |
| <picture><img src="https://img.shields.io/badge/Installation-0EA5E9?style=flat-square" alt="Installation"></picture> | Start with Windows stays on when the administrator prompt is declined |
| <picture><img src="https://img.shields.io/badge/Installation-0EA5E9?style=flat-square" alt="Installation"></picture> | After a no to administrator rights Windows no longer asks at every sign-in |
| <picture><img src="https://img.shields.io/badge/Installation-0EA5E9?style=flat-square" alt="Installation"></picture> | The setup with administrator rights does not write through redirected folders |
| <picture><img src="https://img.shields.io/badge/Installation-0EA5E9?style=flat-square" alt="Installation"></picture> | The setup says when starting with Windows could not be removed, and recognises its own folder in any spelling |
| <picture><img src="https://img.shields.io/badge/Installation-0EA5E9?style=flat-square" alt="Installation"></picture> | Moving from Windows Stats: settings and statistics come along even while old files are in use |
| <picture><img src="https://img.shields.io/badge/Installation-0EA5E9?style=flat-square" alt="Installation"></picture> | Moving from Windows Stats: starting with Windows is no longer lost |

</details>

## 3.7.0

- **159 fixes**: among others the settings file, alerts, the taskbar, sensors, drives and updates
- **Safer with administrator rights**: portable copies, setup, the sensor helper and the logon task can no longer be redirected through the user's folders, environment or registry
- **More reliable alerts**: one card per event, also across sleep, during Do not disturb and with two processors

<details>
<summary><picture><img align="absmiddle" src="https://cdn.jsdelivr.net/gh/Hiarni/Gimbo-Stats@main/docs/badges/fix-en-159.svg" alt="159 bug fixes – Show list"></picture></summary>

<br>

| Area | What is better now |
|:--|:--|
| <picture><img src="https://img.shields.io/badge/Security-DC2626?style=flat-square" alt="Security"></picture> | Running as administrator, Task Manager starts directly, not through the file association any program of the user can change |
| <picture><img src="https://img.shields.io/badge/Security-DC2626?style=flat-square" alt="Security"></picture> | The sensor helper with administrator rights looks for DLLs in Windows' own folders only, not in the user's PATH |
| <picture><img src="https://img.shields.io/badge/Security-DC2626?style=flat-square" alt="Security"></picture> | A portable copy in a writable folder never starts with administrator rights, even when the installed copy has the option on |
| <picture><img src="https://img.shields.io/badge/Security-DC2626?style=flat-square" alt="Security"></picture> | The sensor helper with administrator rights keeps its files in its own program folder instead of a redirectable user folder |
| <picture><img src="https://img.shields.io/badge/Security-DC2626?style=flat-square" alt="Security"></picture> | A portable copy in a writable folder starts with Windows through the Run entry instead of the logon task with administrator rights; an old task pointing at it is removed, and a later install keeps the option |
| <picture><img src="https://img.shields.io/badge/Security-DC2626?style=flat-square" alt="Security"></picture> | The LHM update with administrator rights uses no proxy and only the machine's root certificates |
| <picture><img src="https://img.shields.io/badge/Security-DC2626?style=flat-square" alt="Security"></picture> | Pictures and test states through GIMBO_STATS_DEBUG_DUMP only work without administrator rights |
| <picture><img src="https://img.shields.io/badge/Security-DC2626?style=flat-square" alt="Security"></picture> | With administrator rights, %SystemRoot% and %windir% come from Windows, not from values the user set |
| <picture><img src="https://img.shields.io/badge/Security-DC2626?style=flat-square" alt="Security"></picture> | In a portable copy "Run as administrator" can no longer be switched; the installed copy's option and autostart stay as they are |
| <picture><img src="https://img.shields.io/badge/Security-DC2626?style=flat-square" alt="Security"></picture> | Whether a folder is safe is decided by the same rule with and without admin rights (Program Files) |
| <picture><img src="https://img.shields.io/badge/Security-DC2626?style=flat-square" alt="Security"></picture> | A broken config.toml no longer turns off an existing administrator task |
| <picture><img src="https://img.shields.io/badge/Security-DC2626?style=flat-square" alt="Security"></picture> | Setup run as administrator no longer starts the app with its rights |
| <picture><img src="https://img.shields.io/badge/Security-DC2626?style=flat-square" alt="Security"></picture> | The task XML is never written to the user's Temp folder |
| <picture><img src="https://img.shields.io/badge/Security-DC2626?style=flat-square" alt="Security"></picture> | Setup run as administrator no longer starts the sensor helper from the user folder with its rights |
| <picture><img src="https://img.shields.io/badge/Security-DC2626?style=flat-square" alt="Security"></picture> | A missing or wrong "run as administrator" value in config.toml no longer turns the rights on |
| <picture><img src="https://img.shields.io/badge/Security-DC2626?style=flat-square" alt="Security"></picture> | Turning "run as administrator" off by hand in config.toml moves the logon task |
| <picture><img src="https://img.shields.io/badge/Security-DC2626?style=flat-square" alt="Security"></picture> | A broken or locked config.toml no longer turns administrator rights on, even when started elevated |
| <picture><img src="https://img.shields.io/badge/Security-DC2626?style=flat-square" alt="Security"></picture> | An elevated copy moves old settings only in one step and never through a junction |
| <picture><img src="https://img.shields.io/badge/Security-DC2626?style=flat-square" alt="Security"></picture> | An elevated copy no longer writes the Start menu shortcut through a junction or link |
| <picture><img src="https://img.shields.io/badge/Security-DC2626?style=flat-square" alt="Security"></picture> | The logon task is recognised in a user profile with non-ASCII letters too; setup no longer asks for admin rights twice |
| <picture><img src="https://img.shields.io/badge/Updates-EF4444?style=flat-square" alt="Updates"></picture> | A package with a missing sensor library is no longer published |
| <picture><img src="https://img.shields.io/badge/Updates-EF4444?style=flat-square" alt="Updates"></picture> | The backup of an interrupted library update stays until the install has copied everything |
| <picture><img src="https://img.shields.io/badge/Updates-EF4444?style=flat-square" alt="Updates"></picture> | A failed daily check (no network yet at start) is tried again an hour later instead of the next day |
| <picture><img src="https://img.shields.io/badge/Updates-EF4444?style=flat-square" alt="Updates"></picture> | Without .NET Framework 4.8 the updates page says so instead of the button doing nothing |
| <picture><img src="https://img.shields.io/badge/Updates-EF4444?style=flat-square" alt="Updates"></picture> | Without the helper the updates page says so instead of ".NET 4.8 missing" |
| <picture><img src="https://img.shields.io/badge/Updates-EF4444?style=flat-square" alt="Updates"></picture> | Retrying a failed check an hour later also holds across an app restart |
| <picture><img src="https://img.shields.io/badge/Updates-EF4444?style=flat-square" alt="Updates"></picture> | When the new version cannot start right away, the page says it runs from the next start |
| <picture><img src="https://img.shields.io/badge/Updates-EF4444?style=flat-square" alt="Updates"></picture> | With a swap still to finish it says "runs from the next start" instead of "no write access" |
| <picture><img src="https://img.shields.io/badge/Updates-EF4444?style=flat-square" alt="Updates"></picture> | A renamed portable copy gets the new version under its own name |
| <picture><img src="https://img.shields.io/badge/Updates-EF4444?style=flat-square" alt="Updates"></picture> | Only a renamed portable copy gets the new version under its name; with an earlier update still pending the page says so |
| <picture><img src="https://img.shields.io/badge/Updates-EF4444?style=flat-square" alt="Updates"></picture> | The installer only keeps a sensor library that is really newer |
| <picture><img src="https://img.shields.io/badge/Updates-EF4444?style=flat-square" alt="Updates"></picture> | A cut-off swap no longer puts an older version over a newer one unpacked by hand meanwhile |
| <picture><img src="https://img.shields.io/badge/Updates-EF4444?style=flat-square" alt="Updates"></picture> | A copy started as WindowsStats.exe keeps starting with Windows after the update |
| <picture><img src="https://img.shields.io/badge/Installation-0EA5E9?style=flat-square" alt="Installation"></picture> | Installing with autostart and admin rights asks through UAC only once |
| <picture><img src="https://img.shields.io/badge/Settings-3B82F6?style=flat-square" alt="Settings"></picture> | A broken config.toml no longer turns on administrator rights through the fallback values |
| <picture><img src="https://img.shields.io/badge/Settings-3B82F6?style=flat-square" alt="Settings"></picture> | Core group switches only for CPUs that have groups |
| <picture><img src="https://img.shields.io/badge/Settings-3B82F6?style=flat-square" alt="Settings"></picture> | An older version no longer drops settings of a newer one or reports an update |
| <picture><img src="https://img.shields.io/badge/Settings-3B82F6?style=flat-square" alt="Settings"></picture> | Text size 50 % also applies to the strip |
| <picture><img src="https://img.shields.io/badge/Settings-3B82F6?style=flat-square" alt="Settings"></picture> | A config.toml locked at the start and broken afterwards no longer lets a later hand-typed "run as administrator" through |
| <picture><img src="https://img.shields.io/badge/Settings-3B82F6?style=flat-square" alt="Settings"></picture> | "Settings file broken" after a change by hand does not show over full-screen games or replace a warning card |
| <picture><img src="https://img.shields.io/badge/Settings-3B82F6?style=flat-square" alt="Settings"></picture> | A text size out of range in the settings file falls back to the default |
| <picture><img src="https://img.shields.io/badge/Settings-3B82F6?style=flat-square" alt="Settings"></picture> | --settings brings the running app's settings window to the front |
| <picture><img src="https://img.shields.io/badge/Settings-3B82F6?style=flat-square" alt="Settings"></picture> | No more misleading count of hidden parts |
| <picture><img src="https://img.shields.io/badge/Settings-3B82F6?style=flat-square" alt="Settings"></picture> | A long font name is cut to its field |
| <picture><img src="https://img.shields.io/badge/Settings-3B82F6?style=flat-square" alt="Settings"></picture> | A settings folder on a drive not connected yet at start is read later instead of overwritten |
| <picture><img src="https://img.shields.io/badge/Settings-3B82F6?style=flat-square" alt="Settings"></picture> | With no valid widget the default ones come back; a newer version's widgets and alert rules survive a save |
| <picture><img src="https://img.shields.io/badge/Settings-3B82F6?style=flat-square" alt="Settings"></picture> | The same settings folder written another way no longer starts a second instance |
| <picture><img src="https://img.shields.io/badge/Settings-3B82F6?style=flat-square" alt="Settings"></picture> | Restore also offers the copy of a hand edit that was written over |
| <picture><img src="https://img.shields.io/badge/Settings-3B82F6?style=flat-square" alt="Settings"></picture> | After restoring or resetting, the administrator option no longer counts as guessed |
| <picture><img src="https://img.shields.io/badge/Settings-3B82F6?style=flat-square" alt="Settings"></picture> | If config.toml is locked while restoring, the previous settings are still backed up |
| <picture><img src="https://img.shields.io/badge/Settings-3B82F6?style=flat-square" alt="Settings"></picture> | A failed save is really retried every 30 seconds |
| <picture><img src="https://img.shields.io/badge/Settings-3B82F6?style=flat-square" alt="Settings"></picture> | An open settings window follows a switch to light or dark and a moved taskbar right away |
| <picture><img src="https://img.shields.io/badge/Taskbar-F59E0B?style=flat-square" alt="Taskbar"></picture> | Windows 10: switching between the embedded and the floating strip no longer leaves the task list shortened |
| <picture><img src="https://img.shields.io/badge/Taskbar-F59E0B?style=flat-square" alt="Taskbar"></picture> | Vertical taskbar: the strip no longer covers the clock and the task list |
| <picture><img src="https://img.shields.io/badge/Taskbar-F59E0B?style=flat-square" alt="Taskbar"></picture> | After reordering the highlight is on the right widget, RAM text keeps its width above 100 GB |
| <picture><img src="https://img.shields.io/badge/Taskbar-F59E0B?style=flat-square" alt="Taskbar"></picture> | The offset from config.toml applies exactly, also 0 and negative values |
| <picture><img src="https://img.shields.io/badge/Taskbar-F59E0B?style=flat-square" alt="Taskbar"></picture> | Floating strips on other taskbars follow an auto-hiding taskbar at once |
| <picture><img src="https://img.shields.io/badge/Taskbar-F59E0B?style=flat-square" alt="Taskbar"></picture> | When the taskbar refuses the strip, nothing is drawn for nothing and the log is not filled |
| <picture><img src="https://img.shields.io/badge/Taskbar-F59E0B?style=flat-square" alt="Taskbar"></picture> | Floating strips on other taskbars also follow at once after Explorer restarts |
| <picture><img src="https://img.shields.io/badge/Taskbar-F59E0B?style=flat-square" alt="Taskbar"></picture> | Switching to "automatic" after the taskbar refused the strip: it floats at once |
| <picture><img src="https://img.shields.io/badge/Taskbar-F59E0B?style=flat-square" alt="Taskbar"></picture> | Strips on other taskbars float only after two refusals, never in mode "embedded", and try again later |
| <picture><img src="https://img.shields.io/badge/Taskbar-F59E0B?style=flat-square" alt="Taskbar"></picture> | The floating strip hides at once when a full-screen game comes to the front |
| <picture><img src="https://img.shields.io/badge/Taskbar-F59E0B?style=flat-square" alt="Taskbar"></picture> | Vertical taskbar: widgets too wide wait instead of being cut off |
| <picture><img src="https://img.shields.io/badge/Taskbar-F59E0B?style=flat-square" alt="Taskbar"></picture> | The Copilot button right of the notification area leaves room for the bar again |
| <picture><img src="https://img.shields.io/badge/Alerts-E5A00D?style=flat-square" alt="Alerts"></picture> | The disk-space alert no longer shows as "not measured" while off, and works from the first minute again when on |
| <picture><img src="https://img.shields.io/badge/Alerts-E5A00D?style=flat-square" alt="Alerts"></picture> | Drive temperature (off) and battery charged (on battery) no longer show as "not measured" |
| <picture><img src="https://img.shields.io/badge/Alerts-E5A00D?style=flat-square" alt="Alerts"></picture> | "Charged to 80 %" no longer warns again after waking up |
| <picture><img src="https://img.shields.io/badge/Alerts-E5A00D?style=flat-square" alt="Alerts"></picture> | Battery and data cap notices no longer open Task Manager |
| <picture><img src="https://img.shields.io/badge/Alerts-E5A00D?style=flat-square" alt="Alerts"></picture> | An alert rule copied by hand no longer fires all the time |
| <picture><img src="https://img.shields.io/badge/Alerts-E5A00D?style=flat-square" alt="Alerts"></picture> | When another drive or program than the one named runs low, it gets its own card |
| <picture><img src="https://img.shields.io/badge/Alerts-E5A00D?style=flat-square" alt="Alerts"></picture> | Memory growth: a restart of the same program no longer counts as growth |
| <picture><img src="https://img.shields.io/badge/Alerts-E5A00D?style=flat-square" alt="Alerts"></picture> | A reported drive that had room again warns when it fills up next, also while another stays low |
| <picture><img src="https://img.shields.io/badge/Alerts-E5A00D?style=flat-square" alt="Alerts"></picture> | Memory growth: the same card no longer comes again after every wake-up |
| <picture><img src="https://img.shields.io/badge/Alerts-E5A00D?style=flat-square" alt="Alerts"></picture> | Memory growth: a slow leak gets no second card after waking |
| <picture><img src="https://img.shields.io/badge/Alerts-E5A00D?style=flat-square" alt="Alerts"></picture> | Update and settings cards wait until a shown warning card is gone |
| <picture><img src="https://img.shields.io/badge/Alerts-E5A00D?style=flat-square" alt="Alerts"></picture> | The battery card offers "Click: battery details" only when the strip shows the battery |
| <picture><img src="https://img.shields.io/badge/Alerts-E5A00D?style=flat-square" alt="Alerts"></picture> | Memory growth: a new run with the same process id is reported again |
| <picture><img src="https://img.shields.io/badge/Alerts-E5A00D?style=flat-square" alt="Alerts"></picture> | With notifications switched off in Windows, Gimbo Stats shows alerts on its own card instead of not at all |
| <picture><img src="https://img.shields.io/badge/Alerts-E5A00D?style=flat-square" alt="Alerts"></picture> | Machines with two CPUs: the taskbar and the CPU temperature alert use the warmer one |
| <picture><img src="https://img.shields.io/badge/Alerts-E5A00D?style=flat-square" alt="Alerts"></picture> | Stepping a limit past the current value brings one card instead of one per click |
| <picture><img src="https://img.shields.io/badge/Alerts-E5A00D?style=flat-square" alt="Alerts"></picture> | A load rule with a low limit (e.g. 5 %) fires again after the load went down |
| <picture><img src="https://img.shields.io/badge/Alerts-E5A00D?style=flat-square" alt="Alerts"></picture> | With Windows notifications, alerts no longer wait during Do not disturb; Windows files them silently |
| <picture><img src="https://img.shields.io/badge/Alerts-E5A00D?style=flat-square" alt="Alerts"></picture> | The camera rule shows "not measured" while Windows does not record camera use, instead of never firing |
| <picture><img src="https://img.shields.io/badge/Sensors-10B981?style=flat-square" alt="Sensors"></picture> | After sleep, the values from before it no longer count as current |
| <picture><img src="https://img.shields.io/badge/Sensors-10B981?style=flat-square" alt="Sensors"></picture> | After the update the sensor helper still knows the drives it crashed on before |
| <picture><img src="https://img.shields.io/badge/Sensors-10B981?style=flat-square" alt="Sensors"></picture> | "Collecting" instead of "not available" while the sensor helper starts or has sent nothing yet after waking up |
| <picture><img src="https://img.shields.io/badge/Sensors-10B981?style=flat-square" alt="Sensors"></picture> | When the sensor helper does not start (no .NET 4.8), the windows say so instead of "collecting" |
| <picture><img src="https://img.shields.io/badge/Sensors-10B981?style=flat-square" alt="Sensors"></picture> | Two drives of the same model are matched correctly in the sensors window |
| <picture><img src="https://img.shields.io/badge/Sensors-10B981?style=flat-square" alt="Sensors"></picture> | "Avg clock" is right on AMD and also shows with P- and E-cores |
| <picture><img src="https://img.shields.io/badge/Sensors-10B981?style=flat-square" alt="Sensors"></picture> | The sensor window names the main graphics card by the same rule as the GPU window |
| <picture><img src="https://img.shields.io/badge/Sensors-10B981?style=flat-square" alt="Sensors"></picture> | The sensor window shows the graphics memory at the same main card as the GPU window |
| <picture><img src="https://img.shields.io/badge/Sensors-10B981?style=flat-square" alt="Sensors"></picture> | A crash in a driver lands in the sensor helper's log, without a Windows error report, and the culprit drive is set aside |
| <picture><img src="https://img.shields.io/badge/Sensors-10B981?style=flat-square" alt="Sensors"></picture> | A USB stick plugged in during a reading no longer ends the sensor helper; no old drive values after sleep |
| <picture><img src="https://img.shields.io/badge/Sensors-10B981?style=flat-square" alt="Sensors"></picture> | Memory banks such as "P0 CHANNEL-A" show their channel |
| <picture><img src="https://img.shields.io/badge/Sensors-10B981?style=flat-square" alt="Sensors"></picture> | A drive plugged in or out at the wrong moment no longer interrupts the readings |
| <picture><img src="https://img.shields.io/badge/Sensors-10B981?style=flat-square" alt="Sensors"></picture> | Drive temperatures are not asked for needlessly |
| <picture><img src="https://img.shields.io/badge/Sensors-10B981?style=flat-square" alt="Sensors"></picture> | A planned restart of the sensor helper shows "starting" instead of "failing" |
| <picture><img src="https://img.shields.io/badge/Sensors-10B981?style=flat-square" alt="Sensors"></picture> | An interrupted LHM update in a read-only folder no longer slows every start |
| <picture><img src="https://img.shields.io/badge/GPU-D946EF?style=flat-square" alt="GPU"></picture> | When the graphics card comes back after a time without it (eco mode, eGPU), the strip shows it again instead of the iGPU |
| <picture><img src="https://img.shields.io/badge/GPU-D946EF?style=flat-square" alt="GPU"></picture> | When the graphics card is gone (eco mode, eGPU), the strip no longer shows the iGPU's values under its name |
| <picture><img src="https://img.shields.io/badge/GPU-D946EF?style=flat-square" alt="GPU"></picture> | Strip, alert rule, GPU and sensor windows take the figures of the same graphics card; the integrated graphics next to an Arc or Radeon card no longer count as the main card |
| <picture><img src="https://img.shields.io/badge/GPU-D946EF?style=flat-square" alt="GPU"></picture> | Two graphics cards of the same model: the GPU window shows only the main card's fans |
| <picture><img src="https://img.shields.io/badge/GPU-D946EF?style=flat-square" alt="GPU"></picture> | When the sensor helper reports only another graphics card, the GPU window shows the display driver's temperature |
| <picture><img src="https://img.shields.io/badge/GPU-D946EF?style=flat-square" alt="GPU"></picture> | Next to a second card the integrated graphics are not taken for the main card under another name either; shown themselves they keep their figures |
| <picture><img src="https://img.shields.io/badge/GPU-D946EF?style=flat-square" alt="GPU"></picture> | Total power: Radeon RX cards count, the Vega graphics of Ryzen APUs are not counted twice |
| <picture><img src="https://img.shields.io/badge/CPU-2563EB?style=flat-square" alt="CPU"></picture> | The E-core clock counts the same cores as the E-core row |
| <picture><img src="https://img.shields.io/badge/CPU-2563EB?style=flat-square" alt="CPU"></picture> | Over 64 threads the total load counts every processor group |
| <picture><img src="https://img.shields.io/badge/Drives-0EA5E9?style=flat-square" alt="Drives"></picture> | When arranging, the drive table is a block of its own; "Write" can no longer be moved below it |
| <picture><img src="https://img.shields.io/badge/Drives-0EA5E9?style=flat-square" alt="Drives"></picture> | A drive that does not answer no longer shows 0 power-on hours and 0 power cycles |
| <picture><img src="https://img.shields.io/badge/Drives-0EA5E9?style=flat-square" alt="Drives"></picture> | The drives window keeps temperatures and SMART beside another detail window |
| <picture><img src="https://img.shields.io/badge/Drives-0EA5E9?style=flat-square" alt="Drives"></picture> | After unplugging, the drive window no longer jumps to a new drive with the same number |
| <picture><img src="https://img.shields.io/badge/Drives-0EA5E9?style=flat-square" alt="Drives"></picture> | Impossible SMART temperatures (150 °C and up) no longer show in the drive window either |
| <picture><img src="https://img.shields.io/badge/Drives-0EA5E9?style=flat-square" alt="Drives"></picture> | The switch for made-up SMART data only works in a test setup |
| <picture><img src="https://img.shields.io/badge/Drives-0EA5E9?style=flat-square" alt="Drives"></picture> | No old drive values when opening after a long pause |
| <picture><img src="https://img.shields.io/badge/Drives-0EA5E9?style=flat-square" alt="Drives"></picture> | "No answer" no longer hits another drive with the same number |
| <picture><img src="https://img.shields.io/badge/Drives-0EA5E9?style=flat-square" alt="Drives"></picture> | The extra width for long names applies only to the single card or the table |
| <picture><img src="https://img.shields.io/badge/Drives-0EA5E9?style=flat-square" alt="Drives"></picture> | "1 day" instead of "1 days" |
| <picture><img src="https://img.shields.io/badge/Drives-0EA5E9?style=flat-square" alt="Drives"></picture> | A drive without counters (e.g. behind a USB adapter) no longer shows "0 h · 0 power-ons" |
| <picture><img src="https://img.shields.io/badge/Drives-0EA5E9?style=flat-square" alt="Drives"></picture> | A volume spanning several drives shows its fill level even when the first drive is hidden |
| <picture><img src="https://img.shields.io/badge/Battery-22C55E?style=flat-square" alt="Battery"></picture> | When the firmware briefly reports 0 mWh, the battery window no longer shows wrong usage figures |
| <picture><img src="https://img.shields.io/badge/Battery-22C55E?style=flat-square" alt="Battery"></picture> | "Since unplugged" shows the date when it was not today |
| <picture><img src="https://img.shields.io/badge/Battery-22C55E?style=flat-square" alt="Battery"></picture> | Charged asleep and unplugged before waking: "Since unplugged" starts over instead of the evening before |
| <picture><img src="https://img.shields.io/badge/Battery-22C55E?style=flat-square" alt="Battery"></picture> | Capacity now and new count the same batteries as the health; no clock time for more than a day left |
| <picture><img src="https://img.shields.io/badge/Battery-22C55E?style=flat-square" alt="Battery"></picture> | Battery temperature is coloured by battery limits (warm from 45 °C, critical from 55 °C) |
| <picture><img src="https://img.shields.io/badge/Battery-22C55E?style=flat-square" alt="Battery"></picture> | Full on AC shows "Fully charged" even with a small trickle charge |
| <picture><img src="https://img.shields.io/badge/Network-14B8A6?style=flat-square" alt="Network"></picture> | Speeds pick the unit after rounding (1.00 Gbit/s instead of 1000 Mbit/s) |
| <picture><img src="https://img.shields.io/badge/Network-14B8A6?style=flat-square" alt="Network"></picture> | Without counted traffic the "Total since" note is left out instead of standing there without a date |
| <picture><img src="https://img.shields.io/badge/Network-14B8A6?style=flat-square" alt="Network"></picture> | Addresses and Wi-Fi details are only queried while the network window is open |
| <picture><img src="https://img.shields.io/badge/Network-14B8A6?style=flat-square" alt="Network"></picture> | "Since start" counts switched-off adapters like Today, Month and Total |
| <picture><img src="https://img.shields.io/badge/Network-14B8A6?style=flat-square" alt="Network"></picture> | The link speed is rounded instead of cut off (6.5 instead of 6 Mbit/s) |
| <picture><img src="https://img.shields.io/badge/Traffic-8B5CF6?style=flat-square" alt="Traffic"></picture> | The statistics file is written every 10 minutes instead of every minute while counting |
| <picture><img src="https://img.shields.io/badge/Traffic-8B5CF6?style=flat-square" alt="Traffic"></picture> | The question before resetting a period says every adapter is affected when only one is shown |
| <picture><img src="https://img.shields.io/badge/Traffic-8B5CF6?style=flat-square" alt="Traffic"></picture> | The adapter filter no longer jumps to another adapter |
| <picture><img src="https://img.shields.io/badge/Traffic-8B5CF6?style=flat-square" alt="Traffic"></picture> | A month cut by the period shows its days, the filtered total counts all days, the adapter is chosen by name, a wrong clock at start no longer moves "counted since" |
| <picture><img src="https://img.shields.io/badge/Traffic-8B5CF6?style=flat-square" alt="Traffic"></picture> | A statistics file locked at start is read again after a minute |
| <picture><img src="https://img.shields.io/badge/Traffic-8B5CF6?style=flat-square" alt="Traffic"></picture> | Resetting days no longer repeats the 80 % data cap card |
| <picture><img src="https://img.shields.io/badge/Traffic-8B5CF6?style=flat-square" alt="Traffic"></picture> | Statistics and drive windows fit on small screens at a large scale |
| <picture><img src="https://img.shields.io/badge/Traffic-8B5CF6?style=flat-square" alt="Traffic"></picture> | "&" in adapter names shows in the statistics menu |
| <picture><img src="https://img.shields.io/badge/Traffic-8B5CF6?style=flat-square" alt="Traffic"></picture> | A traffic.csv restored after the start is kept as traffic.csv.bad instead of being written over |
| <picture><img src="https://img.shields.io/badge/Traffic-8B5CF6?style=flat-square" alt="Traffic"></picture> | After a menu closed with Esc the same button can be clicked again at once |
| <picture><img src="https://img.shields.io/badge/Traffic-8B5CF6?style=flat-square" alt="Traffic"></picture> | A deleted traffic.csv stays deleted; after a save cut short the newer copy counts |
| <picture><img src="https://img.shields.io/badge/Traffic-8B5CF6?style=flat-square" alt="Traffic"></picture> | With an adapter chosen, the peak values show "–" instead of another adapter's peak |
| <picture><img src="https://img.shields.io/badge/Detail_windows-EC4899?style=flat-square" alt="Detail windows"></picture> | GPU fans and note rows keep hidden state and order after a language switch |
| <picture><img src="https://img.shields.io/badge/Detail_windows-EC4899?style=flat-square" alt="Detail windows"></picture> | In customise mode a click without dragging works as usual (copy, fetch) |
| <picture><img src="https://img.shields.io/badge/Detail_windows-EC4899?style=flat-square" alt="Detail windows"></picture> | Clicking a warning card without a strip window opens Task Manager or the statistics instead of a window at the screen edge |
| <picture><img src="https://img.shields.io/badge/Detail_windows-EC4899?style=flat-square" alt="Detail windows"></picture> | A click on a warning card or Windows banner opens the detail window instead of closing an open one |
| <picture><img src="https://img.shields.io/badge/Detail_windows-EC4899?style=flat-square" alt="Detail windows"></picture> | "1 core" instead of "1 cores" |
| <picture><img src="https://img.shields.io/badge/Detail_windows-EC4899?style=flat-square" alt="Detail windows"></picture> | With hundreds of threads the core bars stay inside the chart |
| <picture><img src="https://img.shields.io/badge/Detail_windows-EC4899?style=flat-square" alt="Detail windows"></picture> | CPU window: the separators count when choosing the gaps between the core bars |
| <picture><img src="https://img.shields.io/badge/Detail_windows-EC4899?style=flat-square" alt="Detail windows"></picture> | Detail windows: a block with all its parts hidden stays in its place |
| <picture><img src="https://img.shields.io/badge/Detail_windows-EC4899?style=flat-square" alt="Detail windows"></picture> | Hidden parts no longer widen the window |
| <picture><img src="https://img.shields.io/badge/Detail_windows-EC4899?style=flat-square" alt="Detail windows"></picture> | A minimized settings, statistics or drives window no longer holds back automatic updates |
| <picture><img src="https://img.shields.io/badge/Widgets-6366F1?style=flat-square" alt="Widgets"></picture> | First start without a first sample: GPU and battery widgets without a device go with the first sample |
| <picture><img src="https://img.shields.io/badge/Widgets-6366F1?style=flat-square" alt="Widgets"></picture> | The temperature widget keeps its columns while a value is briefly missing; the strip no longer shifts |
| <picture><img src="https://img.shields.io/badge/Widgets-6366F1?style=flat-square" alt="Widgets"></picture> | The last widget visible in the strip can no longer be removed |
| <picture><img src="https://img.shields.io/badge/Widgets-6366F1?style=flat-square" alt="Widgets"></picture> | The first start with admin rights removes empty widgets like any first start |
| <picture><img src="https://img.shields.io/badge/Performance-14B8A6?style=flat-square" alt="Performance"></picture> | Drive list and battery packs are read only for the windows that show them |
| <picture><img src="https://img.shields.io/badge/Performance-14B8A6?style=flat-square" alt="Performance"></picture> | Process lists only for the windows that show them; no old processes on opening |
| <picture><img src="https://img.shields.io/badge/Small_things-64748B?style=flat-square" alt="Small things"></picture> | "1 drive" and "1 channel" instead of the plural |

</details>

## 3.5.6

- **14 fixes**: mainly protecting the elevated copy, full screen, the graphics card after a driver update and an auto-hidden taskbar

<details>
<summary><picture><img align="absmiddle" src="https://cdn.jsdelivr.net/gh/Hiarni/Gimbo-Stats@main/docs/badges/fix-en-14.svg" alt="14 bug fixes – Show list"></picture></summary>

<br>

| Area | What is better now |
|:--|:--|
| <picture><img src="https://img.shields.io/badge/Security-DC2626?style=flat-square" alt="Security"></picture> | Running as administrator, Task Manager starts from System32, not through a registry entry any program of the user can change |
| <picture><img src="https://img.shields.io/badge/Security-DC2626?style=flat-square" alt="Security"></picture> | The sensor helper and the uninstaller run without the .NET variables that can load foreign code |
| <picture><img src="https://img.shields.io/badge/Security-DC2626?style=flat-square" alt="Security"></picture> | A portable copy in a writable folder (such as a ZIP opened in Explorer) no longer starts with administrator rights the first time |
| <picture><img src="https://img.shields.io/badge/Installation-0EA5E9?style=flat-square" alt="Installation"></picture> | Setup run as administrator unpacks into a protected folder instead of the user's temp folder |
| <picture><img src="https://img.shields.io/badge/Updates-EF4444?style=flat-square" alt="Updates"></picture> | Automatic updates and the "updated" card wait while a game or presentation runs in full screen |
| <picture><img src="https://img.shields.io/badge/Sensors-10B981?style=flat-square" alt="Sensors"></picture> | The graphics card is found again after a driver update even with no window open; load and temperature in the strip no longer come from every graphics chip |
| <picture><img src="https://img.shields.io/badge/Sensors-10B981?style=flat-square" alt="Sensors"></picture> | CPU cores and clocks assigned correctly on PCs with several NUMA nodes (two sockets, Threadripper) |
| <picture><img src="https://img.shields.io/badge/Detail_windows-EC4899?style=flat-square" alt="Detail windows"></picture> | A window no longer grows wider on every redraw when a label is too long |
| <picture><img src="https://img.shields.io/badge/Detail_windows-EC4899?style=flat-square" alt="Detail windows"></picture> | Customise mode ends when another detail window is opened instead |
| <picture><img src="https://img.shields.io/badge/Data_traffic-8B5CF6?style=flat-square" alt="Data traffic"></picture> | The filter row wraps with large text, "Clear filters" stays inside the window |
| <picture><img src="https://img.shields.io/badge/Settings-3B82F6?style=flat-square" alt="Settings"></picture> | The last widget can no longer be removed (without one, no click led back) |
| <picture><img src="https://img.shields.io/badge/Settings-3B82F6?style=flat-square" alt="Settings"></picture> | A first start without a first sample no longer drops the GPU and battery widgets |
| <picture><img src="https://img.shields.io/badge/Taskbar-F59E0B?style=flat-square" alt="Taskbar"></picture> | The floating strip no longer covers the edge of an auto-hidden taskbar |
| <picture><img src="https://img.shields.io/badge/Taskbar-F59E0B?style=flat-square" alt="Taskbar"></picture> | Windows 10: quitting no longer waits for a hanging Explorer |

</details>

## 3.5.5

- **20 fixes**: mainly the administrator option, the settings file, traffic and the floating strip

<details>
<summary><picture><img align="absmiddle" src="https://cdn.jsdelivr.net/gh/Hiarni/Gimbo-Stats@main/docs/badges/fix-en-20.svg" alt="20 bug fixes – Show list"></picture></summary>

<br>

| Area | What is better now |
|:--|:--|
| <picture><img src="https://img.shields.io/badge/Installation-0EA5E9?style=flat-square" alt="Installation"></picture> | Installing and uninstalling leave a logon task for a copy in Program Files alone instead of pointing it at the copy in the user folder or deleting it |
| <picture><img src="https://img.shields.io/badge/Installation-0EA5E9?style=flat-square" alt="Installation"></picture> | With administrator rights Gimbo Stats only trusts folders under Program Files, starts schtasks and Notepad from the system folder and writes the task file to the Windows temp folder |
| <picture><img src="https://img.shields.io/badge/Installation-0EA5E9?style=flat-square" alt="Installation"></picture> | With administrator rights links, alert cards and text files open through the normal Explorer, so without administrator rights |
| <picture><img src="https://img.shields.io/badge/Updates-EF4444?style=flat-square" alt="Updates"></picture> | The build on GitHub does not keep its access token in the checked-out repo |
| <picture><img src="https://img.shields.io/badge/Updates-EF4444?style=flat-square" alt="Updates"></picture> | Without .NET 4.8 Windows no longer offers a .NET download at every update check |
| <picture><img src="https://img.shields.io/badge/Settings-3B82F6?style=flat-square" alt="Settings"></picture> | A config.toml changed by hand and not yet taken over is kept as config-date-time.bad before saving; an older config.toml.bad is no longer overwritten |
| <picture><img src="https://img.shields.io/badge/Settings-3B82F6?style=flat-square" alt="Settings"></picture> | Restore and factory settings keep the settings so far under a name of their own every time (config-date-time.bak) |
| <picture><img src="https://img.shields.io/badge/Settings-3B82F6?style=flat-square" alt="Settings"></picture> | The factory settings leave out GPU and battery widgets the PC cannot feed |
| <picture><img src="https://img.shields.io/badge/Sensors-10B981?style=flat-square" alt="Sensors"></picture> | When the sensor helper hangs, its last values stop counting as current after 10 seconds at most and raise no alerts |
| <picture><img src="https://img.shields.io/badge/Sensors-10B981?style=flat-square" alt="Sensors"></picture> | The GPU temperature no longer comes from the processor's graphics when the card itself reports none |
| <picture><img src="https://img.shields.io/badge/Drives-14B8A6?style=flat-square" alt="Drives"></picture> | The rows of the drive table no longer jump under the mouse; a new warning still moves up |
| <picture><img src="https://img.shields.io/badge/Traffic-8B5CF6?style=flat-square" alt="Traffic"></picture> | The last seconds before closing still go into the statistics |
| <picture><img src="https://img.shields.io/badge/Traffic-8B5CF6?style=flat-square" alt="Traffic"></picture> | A failed sample no longer counts the bytes of the one before again |
| <picture><img src="https://img.shields.io/badge/Battery-22C55E?style=flat-square" alt="Battery"></picture> | The battery window now has “Reset” too, and the button restarts its discharge figures as well |
| <picture><img src="https://img.shields.io/badge/Detail_windows-EC4899?style=flat-square" alt="Detail windows"></picture> | When the taskbar does not take the strip, mode “auto” shows it floating again instead of not at all |
| <picture><img src="https://img.shields.io/badge/Detail_windows-EC4899?style=flat-square" alt="Detail windows"></picture> | In the sensors window “Values since … Reset” no longer belongs to the last box and does not disappear with it |
| <picture><img src="https://img.shields.io/badge/Detail_windows-EC4899?style=flat-square" alt="Detail windows"></picture> | A window no longer widens when the mouse comes in and “Customise” appears |
| <picture><img src="https://img.shields.io/badge/Detail_windows-EC4899?style=flat-square" alt="Detail windows"></picture> | Beside a vertical taskbar a wide window stays fully visible on narrow screens too |
| <picture><img src="https://img.shields.io/badge/Small_things-64748B?style=flat-square" alt="Small things"></picture> | Sizes just under 1 GB read “1.00 GB” instead of “1024 MB” |
| <picture><img src="https://img.shields.io/badge/Small_things-64748B?style=flat-square" alt="Small things"></picture> | Tidied up: unused texts and a dead branch removed, duplicate helpers merged |

</details>

## 3.5.4

- **Reset the figures**: the CPU, GPU and sensors panels restart avg, min and max with one click, no restart

## 3.5.3

- **Icon without the G**: the program, installer and notifications show the icon without the small G

## 3.5.2

- **Changelog in the settings**: under Updates and info to fold open, readable offline too
- **What's new with an update**: an update found shows right away what is new and how much was fixed

## 3.5.1

- **Signed updates**: only with a valid Gimbo signature, a hijacked GitHub account alone is not enough

## 3.5.0

- **157 fixes**: among others updates, installation, settings, the taskbar and several monitors
- **Keyboard in the large windows**: scroll with Page Up/Down, arrows, Home and End, Esc closes
- **Drives and statistics windows from one mould**: same behaviour with text size, mouse wheel and size

<details>
<summary><picture><img align="absmiddle" src="https://cdn.jsdelivr.net/gh/Hiarni/Gimbo-Stats@main/docs/badges/fix-en-157.svg" alt="157 bug fixes – Show list"></picture></summary>

<br>

| Area | What is better now |
|:--|:--|
| <picture><img src="https://img.shields.io/badge/Updates-EF4444?style=flat-square" alt="Updates"></picture> | A sensor update whose clean-up a virus scanner got in the way of can no longer delete the sensor library at the next update |
| <picture><img src="https://img.shields.io/badge/Updates-EF4444?style=flat-square" alt="Updates"></picture> | The trial run after a sensor update also opens the drives: a new library that crashes there is taken back |
| <picture><img src="https://img.shields.io/badge/Installation-0EA5E9?style=flat-square" alt="Installation"></picture> | When an install or upgrade fails, the previous version starts again instead of leaving the taskbar empty |
| <picture><img src="https://img.shields.io/badge/Settings-3B82F6?style=flat-square" alt="Settings"></picture> | Restore and factory settings are saved too when the old settings file was broken or locked |
| <picture><img src="https://img.shields.io/badge/Network-14B8A6?style=flat-square" alt="Network"></picture> | After a network or VPN change the external IP no longer shows the old address when the new one cannot be fetched |
| <picture><img src="https://img.shields.io/badge/Sensors-10B981?style=flat-square" alt="Sensors"></picture> | Two drives of the same model no longer share the crash guard: a crash on one does not lock out the other |
| <picture><img src="https://img.shields.io/badge/Sensors-10B981?style=flat-square" alt="Sensors"></picture> | A sensor helper crash long after the drives were opened no longer switches the drives off for a week |
| <picture><img src="https://img.shields.io/badge/Settings-3B82F6?style=flat-square" alt="Settings"></picture> | Typing in the text fields of the settings no longer writes the file with every key, so the taskbar no longer stutters |
| <picture><img src="https://img.shields.io/badge/Settings-3B82F6?style=flat-square" alt="Settings"></picture> | When the settings file cannot be saved at all (read-only, disk full), it is tried again every 30 seconds instead of every second |
| <picture><img src="https://img.shields.io/badge/Installation-0EA5E9?style=flat-square" alt="Installation"></picture> | Uninstalling with “remove settings” no longer leaves a settings folder with the log behind |
| <picture><img src="https://img.shields.io/badge/Drives-0EA5E9?style=flat-square" alt="Drives"></picture> | The drives window follows a change of the text size at once and no longer redraws with every mouse move |
| <picture><img src="https://img.shields.io/badge/Detail_window-EC4899?style=flat-square" alt="Detail window"></picture> | A hidden process list no longer costs processing time or opens processes for their icons |
| <picture><img src="https://img.shields.io/badge/Drives-0EA5E9?style=flat-square" alt="Drives"></picture> | At start no drive is asked for its temperature any more when nothing shows it |
| <picture><img src="https://img.shields.io/badge/Settings-3B82F6?style=flat-square" alt="Settings"></picture> | The notice about a faulty edit by hand no longer says the default settings apply when the previous ones stay |
| <picture><img src="https://img.shields.io/badge/Small_things-64748B?style=flat-square" alt="Small things"></picture> | `--dump` reports SSD and drive temperature again |
| <picture><img src="https://img.shields.io/badge/Taskbar-F59E0B?style=flat-square" alt="Taskbar"></picture> | A full-screen game on one monitor no longer hides the floating strip on the other monitors |
| <picture><img src="https://img.shields.io/badge/Taskbar-F59E0B?style=flat-square" alt="Taskbar"></picture> | With an auto-hiding taskbar a maximised window no longer counts as full screen, so the floating strip stays |
| <picture><img src="https://img.shields.io/badge/Taskbar-F59E0B?style=flat-square" alt="Taskbar"></picture> | A widget dragged behind the last one shown no longer disappears when not all widgets fit |
| <picture><img src="https://img.shields.io/badge/Taskbar-F59E0B?style=flat-square" alt="Taskbar"></picture> | Windows 10: moving the taskbar to another edge or changing the scaling no longer squashes the task list |
| <picture><img src="https://img.shields.io/badge/Taskbar-F59E0B?style=flat-square" alt="Taskbar"></picture> | Windows 10: a change in the settings no longer makes the taskbar's task list jump for a moment |
| <picture><img src="https://img.shields.io/badge/Small_things-64748B?style=flat-square" alt="Small things"></picture> | Update and settings notices no longer appear over full-screen games but afterwards |
| <picture><img src="https://img.shields.io/badge/Settings-3B82F6?style=flat-square" alt="Settings"></picture> | On sign-out or shutdown a setting just typed or not yet saved is still written |
| <picture><img src="https://img.shields.io/badge/Drives-0EA5E9?style=flat-square" alt="Drives"></picture> | The drives and statistics windows no longer get narrower than their minimum at a small text size |
| <picture><img src="https://img.shields.io/badge/Sensors-10B981?style=flat-square" alt="Sensors"></picture> | Drives the sensor library crashed on before the update stay protected after it |
| <picture><img src="https://img.shields.io/badge/Alerts-E5A00D?style=flat-square" alt="Alerts"></picture> | No more false microphone alert after waking: the time asleep no longer counts as use |
| <picture><img src="https://img.shields.io/badge/Alerts-E5A00D?style=flat-square" alt="Alerts"></picture> | A program started again after a crash no longer counts as using the camera since the crash |
| <picture><img src="https://img.shields.io/badge/Battery-22C55E?style=flat-square" alt="Battery"></picture> | A brief unknown battery reading after waking no longer wipes the battery history and the time on battery |
| <picture><img src="https://img.shields.io/badge/Battery-22C55E?style=flat-square" alt="Battery"></picture> | Runtime, energy used, average drain and “full battery lasts about” no longer count the time asleep |
| <picture><img src="https://img.shields.io/badge/Detail_window-EC4899?style=flat-square" alt="Detail window"></picture> | The standard speed of DDR4 and DDR5 modules is right (2666 instead of 2700, 7200 instead of 7233) |
| <picture><img src="https://img.shields.io/badge/Network-14B8A6?style=flat-square" alt="Network"></picture> | The ping to a name (such as fritz.box) looks the address up at every opening and no longer pings the old one after a network change |
| <picture><img src="https://img.shields.io/badge/Small_things-64748B?style=flat-square" alt="Small things"></picture> | At unit boundaries it says “1 MB” instead of “1000 KB” and “1.0 GB” instead of “1024 MB” |
| <picture><img src="https://img.shields.io/badge/Traffic-8B5CF6?style=flat-square" alt="Traffic"></picture> | The CSV export quotes adapter names: names with quotes or a leading minus open correctly in Excel |
| <picture><img src="https://img.shields.io/badge/Detail_window-EC4899?style=flat-square" alt="Detail window"></picture> | A pinned process row stands for all processes of its name; rows of several processes (such as browsers) no longer have a kill cross that ends only one of them |
| <picture><img src="https://img.shields.io/badge/Detail_window-EC4899?style=flat-square" alt="Detail window"></picture> | The process list no longer jumps while the mouse is on it and processes end |
| <picture><img src="https://img.shields.io/badge/Detail_window-EC4899?style=flat-square" alt="Detail window"></picture> | Hidden or moved parts in the process, battery and SMART sections stay so in English too and after a language change |
| <picture><img src="https://img.shields.io/badge/Detail_window-EC4899?style=flat-square" alt="Detail window"></picture> | In customise mode there is no longer a gap under “Original order” |
| <picture><img src="https://img.shields.io/badge/Network-14B8A6?style=flat-square" alt="Network"></picture> | The external IP stays hidden or in its place when fetching it fails |
| <picture><img src="https://img.shields.io/badge/Drives-0EA5E9?style=flat-square" alt="Drives"></picture> | A hard disk spinning up no longer shows “no response” for a moment when opened, and a drive without an answer no longer shows old power-on hours |
| <picture><img src="https://img.shields.io/badge/Sensors-10B981?style=flat-square" alt="Sensors"></picture> | USB drives plugged in later get temperature and SMART values (the sensor helper starts again for them) |
| <picture><img src="https://img.shields.io/badge/Sensors-10B981?style=flat-square" alt="Sensors"></picture> | A sensor helper crash is no longer blamed on a drive whose last read was long before |
| <picture><img src="https://img.shields.io/badge/Settings-3B82F6?style=flat-square" alt="Settings"></picture> | The settings window no longer gets so low that the navigation on the left is cut off |
| <picture><img src="https://img.shields.io/badge/Settings-3B82F6?style=flat-square" alt="Settings"></picture> | A colour taken from the recent ones and then adjusted no longer replaces the old one in the list |
| <picture><img src="https://img.shields.io/badge/Settings-3B82F6?style=flat-square" alt="Settings"></picture> | Pasted text with line breaks no longer gets double spaces, and AltGr letters (such as Polish ones) are typed instead of taken as shortcuts |
| <picture><img src="https://img.shields.io/badge/Settings-3B82F6?style=flat-square" alt="Settings"></picture> | New settings no longer hide rows of someone else's network adapter |
| <picture><img src="https://img.shields.io/badge/Detail_window-EC4899?style=flat-square" alt="Detail window"></picture> | The CPU window counts cores, not threads, under “Cores” and for P- and E-cores (8 instead of 16 for 8 cores with 16 threads) |
| <picture><img src="https://img.shields.io/badge/Detail_window-EC4899?style=flat-square" alt="Detail window"></picture> | With very many threads the core bars stay inside their box instead of running out of the window |
| <picture><img src="https://img.shields.io/badge/Detail_window-EC4899?style=flat-square" alt="Detail window"></picture> | With several graphics cards the GPU window no longer shows another card's values under the main card's name |
| <picture><img src="https://img.shields.io/badge/Sensors-10B981?style=flat-square" alt="Sensors"></picture> | The RAM timings no longer come from an empty memory channel (such as with a single module in B2) |
| <picture><img src="https://img.shields.io/badge/Settings-3B82F6?style=flat-square" alt="Settings"></picture> | The arrows of the widget list always move the widget of their row, also after reordering on the strip |
| <picture><img src="https://img.shields.io/badge/Settings-3B82F6?style=flat-square" alt="Settings"></picture> | A typed value is saved too when the strip is clicked right after |
| <picture><img src="https://img.shields.io/badge/Settings-3B82F6?style=flat-square" alt="Settings"></picture> | While Windows asks for administrator rights, Gimbo Stats keeps measuring and still handles sign-out and shutdown |
| <picture><img src="https://img.shields.io/badge/Settings-3B82F6?style=flat-square" alt="Settings"></picture> | The minimum size of the settings follows the screen they are on, not the main screen |
| <picture><img src="https://img.shields.io/badge/Drives-0EA5E9?style=flat-square" alt="Drives"></picture> | Settings, drives and statistics windows no longer grow at every opening on a screen with another scaling |
| <picture><img src="https://img.shields.io/badge/Taskbar-F59E0B?style=flat-square" alt="Taskbar"></picture> | Windows 10: after switching from “Floating” back to “Automatic”, the taskbar’s task list no longer stays shrunk, also not after quitting |
| <picture><img src="https://img.shields.io/badge/Taskbar-F59E0B?style=flat-square" alt="Taskbar"></picture> | Windows 10: a long strip on a small screen shows only as many widgets as fit, instead of covering Start and making the task list vanish |
| <picture><img src="https://img.shields.io/badge/Taskbar-F59E0B?style=flat-square" alt="Taskbar"></picture> | When Explorer crashes, the floating strip goes away until the taskbar is back, instead of staying frozen on top of everything |
| <picture><img src="https://img.shields.io/badge/Taskbar-F59E0B?style=flat-square" alt="Taskbar"></picture> | The floating strip follows an auto-hiding taskbar at once instead of up to 5 seconds later |
| <picture><img src="https://img.shields.io/badge/Taskbar-F59E0B?style=flat-square" alt="Taskbar"></picture> | The floating strip is only placed again when it moved or is covered, not at every repaint |
| <picture><img src="https://img.shields.io/badge/Updates-EF4444?style=flat-square" alt="Updates"></picture> | An update in a folder without write access no longer downloads the package every day before it fails |
| <picture><img src="https://img.shields.io/badge/Updates-EF4444?style=flat-square" alt="Updates"></picture> | The daily update check keeps running even if the clock was once set in the future |
| <picture><img src="https://img.shields.io/badge/Updates-EF4444?style=flat-square" alt="Updates"></picture> | After an update or a restart with administrator rights, the new version waits up to a minute for the old one instead of quitting as well after 15 seconds |
| <picture><img src="https://img.shields.io/badge/Sensors-10B981?style=flat-square" alt="Sensors"></picture> | A sensor update cut off during its test (sign-out, shutdown) is offered again and undone first when installing |
| <picture><img src="https://img.shields.io/badge/Updates-EF4444?style=flat-square" alt="Updates"></picture> | A portable copy in Downloads or on the desktop leaves other files beside it alone: no “.old” files deleted at start, no README, LICENSE.txt or Install.cmd replaced by an update |
| <picture><img src="https://img.shields.io/badge/Traffic-8B5CF6?style=flat-square" alt="Traffic"></picture> | A clock that is wrong for a moment no longer moves “counted since” for good and no longer deletes hourly values |
| <picture><img src="https://img.shields.io/badge/Traffic-8B5CF6?style=flat-square" alt="Traffic"></picture> | The drives and statistics windows no longer show an old highlight after a drag that ends outside or after closing |
| <picture><img src="https://img.shields.io/badge/Alerts-E5A00D?style=flat-square" alt="Alerts"></picture> | An alert due during a full-screen game, a presentation or Focus comes afterwards instead of being lost |
| <picture><img src="https://img.shields.io/badge/Alerts-E5A00D?style=flat-square" alt="Alerts"></picture> | A CPU or RAM alert’s duration can no longer be set below 10 seconds, not even by hand in the settings file (the card said “for 0 s” and named no program) |
| <picture><img src="https://img.shields.io/badge/Alerts-E5A00D?style=flat-square" alt="Alerts"></picture> | Camera and microphone alerts read more naturally |
| <picture><img src="https://img.shields.io/badge/Taskbar-F59E0B?style=flat-square" alt="Taskbar"></picture> | With a left-aligned taskbar the strip no longer covers the weather / widgets button |
| <picture><img src="https://img.shields.io/badge/Taskbar-F59E0B?style=flat-square" alt="Taskbar"></picture> | After a change of resolution, scaling or monitor the strip reads the taskbar buttons again at once instead of up to 30 seconds later |
| <picture><img src="https://img.shields.io/badge/Settings-3B82F6?style=flat-square" alt="Settings"></picture> | The autostart switch no longer asks a second time when clicked again during the UAC prompt |
| <picture><img src="https://img.shields.io/badge/Detail_window-EC4899?style=flat-square" alt="Detail window"></picture> | With one of two drives hidden while customising, the disk window shows the other one’s card again instead of a one-row table |
| <picture><img src="https://img.shields.io/badge/Drives-0EA5E9?style=flat-square" alt="Drives"></picture> | A USB drive that gets the number of one just pulled no longer shows that one’s SMART values |
| <picture><img src="https://img.shields.io/badge/Traffic-8B5CF6?style=flat-square" alt="Traffic"></picture> | A huge data cap entered by hand no longer triggers the warning too early |
| <picture><img src="https://img.shields.io/badge/Settings-3B82F6?style=flat-square" alt="Settings"></picture> | From the 501st hidden part on, the newest one stays hidden instead of coming back after a restart |
| <picture><img src="https://img.shields.io/badge/Sensors-10B981?style=flat-square" alt="Sensors"></picture> | Waking from sleep while the app is busy no longer leaves the strip frozen on the values from before sleep |
| <picture><img src="https://img.shields.io/badge/Updates-EF4444?style=flat-square" alt="Updates"></picture> | A sensor update whose test never finished (PC switched off) is undone before an app update or an install, and no longer puts old libraries over the new version later |
| <picture><img src="https://img.shields.io/badge/Updates-EF4444?style=flat-square" alt="Updates"></picture> | A backup cut short before a sensor update no longer deletes intact libraries when it is put back |
| <picture><img src="https://img.shields.io/badge/Updates-EF4444?style=flat-square" alt="Updates"></picture> | A second update after a failed restart works instead of reporting “access denied” |
| <picture><img src="https://img.shields.io/badge/Updates-EF4444?style=flat-square" alt="Updates"></picture> | After an app update, libraries only a sensor update brought still load correctly |
| <picture><img src="https://img.shields.io/badge/Installation-0EA5E9?style=flat-square" alt="Installation"></picture> | Quitting the app during a download or sensor update ends the helper too: an update with the installer no longer fails on a file in use |
| <picture><img src="https://img.shields.io/badge/Settings-3B82F6?style=flat-square" alt="Settings"></picture> | Esc in the colour code field no longer fixes the colour: “Automatic” and palette colours stay |
| <picture><img src="https://img.shields.io/badge/Alerts-E5A00D?style=flat-square" alt="Alerts"></picture> | A Store app like Teams that crashes mid-call no longer counts as using the camera or microphone after its next start |
| <picture><img src="https://img.shields.io/badge/Traffic-8B5CF6?style=flat-square" alt="Traffic"></picture> | A hanging drive no longer holds up saving the traffic statistics |
| <picture><img src="https://img.shields.io/badge/Battery-22C55E?style=flat-square" alt="Battery"></picture> | With a detail window open, the program no longer reads all battery data anew every second |
| <picture><img src="https://img.shields.io/badge/Network-14B8A6?style=flat-square" alt="Network"></picture> | Several network changes in a row (VPN, WSL, a wobbly adapter) trigger just one external IP lookup |
| <picture><img src="https://img.shields.io/badge/Network-14B8A6?style=flat-square" alt="Network"></picture> | A ping target with only IPv6 addresses is no longer looked up again every 5 seconds |
| <picture><img src="https://img.shields.io/badge/Detail_window-EC4899?style=flat-square" alt="Detail window"></picture> | Loose parts at the top of a window stay in their grey box when moved instead of stretching it over the next section |
| <picture><img src="https://img.shields.io/badge/Installation-0EA5E9?style=flat-square" alt="Installation"></picture> | An autostart that pointed at a portable copy points at the installed one after installing |
| <picture><img src="https://img.shields.io/badge/Installation-0EA5E9?style=flat-square" alt="Installation"></picture> | The installer waits up to 60 seconds for the running app to quit instead of ending with none running |
| <picture><img src="https://img.shields.io/badge/Installation-0EA5E9?style=flat-square" alt="Installation"></picture> | A failed copy keeps the old program and its version in Apps instead of a new app with the old sensor helper |
| <picture><img src="https://img.shields.io/badge/Settings-3B82F6?style=flat-square" alt="Settings"></picture> | No second instance starts next to one running with administrator rights |
| <picture><img src="https://img.shields.io/badge/Updates-EF4444?style=flat-square" alt="Updates"></picture> | An interrupted update of the sensor library is undone at the next start |
| <picture><img src="https://img.shields.io/badge/Sensors-10B981?style=flat-square" alt="Sensors"></picture> | Several DDR5 modules each show their own temperature |
| <picture><img src="https://img.shields.io/badge/Sensors-10B981?style=flat-square" alt="Sensors"></picture> | On Core Ultra laptops the built-in GPU is no longer counted twice in the total power |
| <picture><img src="https://img.shields.io/badge/Sensors-10B981?style=flat-square" alt="Sensors"></picture> | Two identical drives no longer appear twice in the sensor view |
| <picture><img src="https://img.shields.io/badge/Detail_window-EC4899?style=flat-square" alt="Detail window"></picture> | The GPU window shows the new driver version after a driver update |
| <picture><img src="https://img.shields.io/badge/Detail_window-EC4899?style=flat-square" alt="Detail window"></picture> | A detail window closes when the monitor of its taskbar is unplugged |
| <picture><img src="https://img.shields.io/badge/Network-14B8A6?style=flat-square" alt="Network"></picture> | An unknown link speed (Bluetooth, tethering) no longer shows as a huge number |
| <picture><img src="https://img.shields.io/badge/Taskbar-F59E0B?style=flat-square" alt="Taskbar"></picture> | The floating strip on other monitors follows an auto-hiding taskbar at once |
| <picture><img src="https://img.shields.io/badge/Taskbar-F59E0B?style=flat-square" alt="Taskbar"></picture> | When Explorer crashes, no floating strip of another monitor stays on top of everything |
| <picture><img src="https://img.shields.io/badge/Taskbar-F59E0B?style=flat-square" alt="Taskbar"></picture> | Windows 10: new notification icons or a changed search box no longer push the task buttons under others |
| <picture><img src="https://img.shields.io/badge/Installation-0EA5E9?style=flat-square" alt="Installation"></picture> | An administrator logon task that started a portable copy starts the installed one after installing; “No” to the autostart question turns an existing autostart off |
| <picture><img src="https://img.shields.io/badge/Sensors-10B981?style=flat-square" alt="Sensors"></picture> | A drive that no longer reports SMART values shows “no response” instead of its old temperature for weeks |
| <picture><img src="https://img.shields.io/badge/Sensors-10B981?style=flat-square" alt="Sensors"></picture> | The crash protection for drives survives a clean-up of the temp folder |
| <picture><img src="https://img.shields.io/badge/Drives-0EA5E9?style=flat-square" alt="Drives"></picture> | SMART values read through Windows name their drive and do not go to a new one after a USB swap |
| <picture><img src="https://img.shields.io/badge/Traffic-8B5CF6?style=flat-square" alt="Traffic"></picture> | When a drag over the bars is cut off (Alt+Tab, a message box), the period stays as it was |
| <picture><img src="https://img.shields.io/badge/Traffic-8B5CF6?style=flat-square" alt="Traffic"></picture> | The statistics window repaints only when something under the mouse changes and no longer holds up the sampling meanwhile |
| <picture><img src="https://img.shields.io/badge/Traffic-8B5CF6?style=flat-square" alt="Traffic"></picture> | The tip and the drag pick the same bar at the border of two bars |
| <picture><img src="https://img.shields.io/badge/Small_things-64748B?style=flat-square" alt="Small things"></picture> | A camera or microphone record a Store app left open no longer costs processor time |
| <picture><img src="https://img.shields.io/badge/Battery-22C55E?style=flat-square" alt="Battery"></picture> | The charge curve starts afresh after sleep instead of joining the time before |
| <picture><img src="https://img.shields.io/badge/Detail_window-EC4899?style=flat-square" alt="Detail window"></picture> | In customise mode “more drives” opens the other drives |
| <picture><img src="https://img.shields.io/badge/Detail_window-EC4899?style=flat-square" alt="Detail window"></picture> | The CPU and GPU table no longer asks for administrator rights while the sensor helper starts or when only the PawnIO driver is missing |
| <picture><img src="https://img.shields.io/badge/Detail_window-EC4899?style=flat-square" alt="Detail window"></picture> | Voltages show the same number of decimals in the CPU and the sensors window |
| <picture><img src="https://img.shields.io/badge/Settings-3B82F6?style=flat-square" alt="Settings"></picture> | “−” at an alert's duration no longer raises a shorter value set by hand |
| <picture><img src="https://img.shields.io/badge/Small_things-64748B?style=flat-square" alt="Small things"></picture> | The time in sensors.log no longer depends on the regional settings |
| <picture><img src="https://img.shields.io/badge/Settings-3B82F6?style=flat-square" alt="Settings"></picture> | A typo in a hand edit of config.toml no longer costs every setting after a restart: the settings in use are saved at once, the edited version stays as config.toml.bad |
| <picture><img src="https://img.shields.io/badge/Settings-3B82F6?style=flat-square" alt="Settings"></picture> | When a sync tool replaces the settings file while a save fails, its version is taken over instead of written over; so is a hand edit made just as the daily update check runs |
| <picture><img src="https://img.shields.io/badge/Settings-3B82F6?style=flat-square" alt="Settings"></picture> | A settings file saved as UTF-16 in Notepad is read, and config.toml.bad keeps the accented letters of an ANSI file |
| <picture><img src="https://img.shields.io/badge/Settings-3B82F6?style=flat-square" alt="Settings"></picture> | A font installed while the program runs appears in the settings without a restart |
| <picture><img src="https://img.shields.io/badge/Installation-0EA5E9?style=flat-square" alt="Installation"></picture> | When the settings file cannot be read or is broken, the installer and the move from Windows Stats no longer create the administrator logon task |
| <picture><img src="https://img.shields.io/badge/Alerts-E5A00D?style=flat-square" alt="Alerts"></picture> | After waking up, the microphone alert and the first sample no longer count the night, also when a menu or message box was open as the PC went to sleep |
| <picture><img src="https://img.shields.io/badge/Alerts-E5A00D?style=flat-square" alt="Alerts"></picture> | Two alerts in quick succession: the second card waits until the first is gone instead of replacing it after a second |
| <picture><img src="https://img.shields.io/badge/Alerts-E5A00D?style=flat-square" alt="Alerts"></picture> | The own card also waits during Do not disturb and gives the real duration, in minutes from 2 minutes on |
| <picture><img src="https://img.shields.io/badge/Traffic-8B5CF6?style=flat-square" alt="Traffic"></picture> | After raising the data cap, the 80 % and 100 % warnings come again within the same billing period |
| <picture><img src="https://img.shields.io/badge/Traffic-8B5CF6?style=flat-square" alt="Traffic"></picture> | When traffic.csv was locked at start and is damaged later, the backup traffic.csv.bak is used instead of a partial count |
| <picture><img src="https://img.shields.io/badge/Traffic-8B5CF6?style=flat-square" alt="Traffic"></picture> | A traffic.csv replaced by a sync tool or by hand is kept as traffic.csv.bad before it is written over |
| <picture><img src="https://img.shields.io/badge/Sensors-10B981?style=flat-square" alt="Sensors"></picture> | The sensor helper's configuration is written safely: a power cut at that moment no longer leaves a helper that cannot start |
| <picture><img src="https://img.shields.io/badge/Updates-EF4444?style=flat-square" alt="Updates"></picture> | An app update cut off while swapping files (power, shutdown) is finished at the next start instead of staying a mix of two versions |
| <picture><img src="https://img.shields.io/badge/Updates-EF4444?style=flat-square" alt="Updates"></picture> | Library updates refuse a redirect to unencrypted HTTP |
| <picture><img src="https://img.shields.io/badge/Network-14B8A6?style=flat-square" alt="Network"></picture> | The external IP no longer stays at “asking” for good |
| <picture><img src="https://img.shields.io/badge/Detail_window-EC4899?style=flat-square" alt="Detail window"></picture> | After a driver update, the GPU window no longer takes a stand-in adapter (Microsoft Basic Display Adapter, integrated GPU) |
| <picture><img src="https://img.shields.io/badge/Small_things-64748B?style=flat-square" alt="Small things"></picture> | The privacy policy now names the daily update check, the automatic install and the external IP lookup |
| <picture><img src="https://img.shields.io/badge/Updates-EF4444?style=flat-square" alt="Updates"></picture> | A power cut right after an update or install no longer leaves an empty program file: the new files are written through before the old ones go |
| <picture><img src="https://img.shields.io/badge/Installation-0EA5E9?style=flat-square" alt="Installation"></picture> | Copying the program to C:\Program Files for the administrator option now moves the logon task to that copy; it kept starting the unprotected one in the user folder |
| <picture><img src="https://img.shields.io/badge/Drives-0EA5E9?style=flat-square" alt="Drives"></picture> | A hanging drive no longer freezes the other drives' temperatures: after 30 s without an answer the old values go |
| <picture><img src="https://img.shields.io/badge/Sensors-10B981?style=flat-square" alt="Sensors"></picture> | A USB drive unplugged and plugged in again gets its temperature and SMART values back without a restart of the sensor helper |
| <picture><img src="https://img.shields.io/badge/Drives-0EA5E9?style=flat-square" alt="Drives"></picture> | An NVMe SSD's warning and critical limit is no longer shown as its temperature (a false “too hot” alert) |
| <picture><img src="https://img.shields.io/badge/Sensors-10B981?style=flat-square" alt="Sensors"></picture> | After a graphics driver update the sensor helper starts anew instead of reporting frozen GPU hotspot, power, clocks and fans |
| <picture><img src="https://img.shields.io/badge/Detail_window-EC4899?style=flat-square" alt="Detail window"></picture> | GPU load, temperature and fans belong to the card shown: a video on the integrated graphics no longer counts as load of the NVIDIA or AMD card |
| <picture><img src="https://img.shields.io/badge/Sensors-10B981?style=flat-square" alt="Sensors"></picture> | An NVMe SSD no longer appears twice in the sensors window, and its temperature from the sensor helper is found even when the name is written differently |
| <picture><img src="https://img.shields.io/badge/Sensors-10B981?style=flat-square" alt="Sensors"></picture> | “End task” on the sensor helper no longer counts as a crash and blocks no drives for a week |
| <picture><img src="https://img.shields.io/badge/Drives-0EA5E9?style=flat-square" alt="Drives"></picture> | A mounted virtual drive (VHDX, Dev Drive) no longer counts twice in the disk rate |
| <picture><img src="https://img.shields.io/badge/Drives-0EA5E9?style=flat-square" alt="Drives"></picture> | An unplugged drive no longer shows its last rate for up to a minute |
| <picture><img src="https://img.shields.io/badge/Detail_window-EC4899?style=flat-square" alt="Detail window"></picture> | Changing the opacity in config.toml while a detail window is open, a click beside it still closes it |
| <picture><img src="https://img.shields.io/badge/Battery-22C55E?style=flat-square" alt="Battery"></picture> | When the battery reports “unknown” for a moment as Windows starts, the battery widget can still be added and is not removed at the first start |
| <picture><img src="https://img.shields.io/badge/Drives-0EA5E9?style=flat-square" alt="Drives"></picture> | In a very narrow drives window with large text the lines no longer slide over each other |
| <picture><img src="https://img.shields.io/badge/Sensors-10B981?style=flat-square" alt="Sensors"></picture> | Mainboards with two sensor chips (many Gigabyte boards): alike-named temperatures and fans of both chips no longer mix average, peak and fan control |
| <picture><img src="https://img.shields.io/badge/Sensors-10B981?style=flat-square" alt="Sensors"></picture> | Drive temperatures in the sensors window and the taskbar are coloured by the drive limits (60/70 °C) instead of the CPU's |
| <picture><img src="https://img.shields.io/badge/Alerts-E5A00D?style=flat-square" alt="Alerts"></picture> | An alert just past its limit shows the value with a decimal (“now 85.3 °C” instead of “now 85 °C” at a limit of 85 °C) |
| <picture><img src="https://img.shields.io/badge/Installation-0EA5E9?style=flat-square" alt="Installation"></picture> | A silent update with the installer (--quiet) with the administrator option starts the program again through the logon task, without a UAC prompt and with administrator rights |
| <picture><img src="https://img.shields.io/badge/Taskbar-F59E0B?style=flat-square" alt="Taskbar"></picture> | An offset set by hand in config.toml counts when fitting into the taskbar; the strip no longer reaches over the program buttons |
| <picture><img src="https://img.shields.io/badge/Drives-0EA5E9?style=flat-square" alt="Drives"></picture> | Empty card reader slots no longer appear as drives with 0 B; a card put in shows up at the next search |
| <picture><img src="https://img.shields.io/badge/Detail_window-EC4899?style=flat-square" alt="Detail window"></picture> | PCs with more than 64 threads: core bars and CPU load always come from the same processor group as the core and socket details |
| <picture><img src="https://img.shields.io/badge/Detail_window-EC4899?style=flat-square" alt="Detail window"></picture> | The “In use” bar of the video memory measures against the dedicated memory like Task Manager; with integrated graphics it looked almost empty |
| <picture><img src="https://img.shields.io/badge/Small_things-64748B?style=flat-square" alt="Small things"></picture> | A maximized statistics, drives or settings window stays maximized when it is opened again or the text size changes |
| <picture><img src="https://img.shields.io/badge/Network-14B8A6?style=flat-square" alt="Network"></picture> | The external IP is found even when Windows' proxy setting does not work: then the program asks directly |

</details>

## 3.0.15

- **Apps entry fixed**: Apps shows the description again instead of “install.comments”

## 3.0.14

- **Apps entry with links**: Control Panel and Settings show the support, help and updates links

## 3.0.13

- **Everything as before after sleep**: sensors no longer go missing, alerts do not come again
- **16 fixes**: mainly reordering in the detail windows, the settings file and the sensor helper

<details>
<summary><picture><img align="absmiddle" src="https://cdn.jsdelivr.net/gh/Hiarni/Gimbo-Stats@main/docs/badges/fix-en-16.svg" alt="16 bug fixes – Show list"></picture></summary>

<br>

| Area | What is better now |
|:--|:--|
| <picture><img src="https://img.shields.io/badge/Detail_window-EC4899?style=flat-square" alt="Detail window"></picture> | After reordering, clicks and hints go to the row under the pointer: Download, Upload, adapters and the drive card no longer switch the row next to them |
| <picture><img src="https://img.shields.io/badge/Network-14B8A6?style=flat-square" alt="Network"></picture> | Hidden or moved info lines of the interfaces (SSID, IP, MAC, speed) stay with the right adapter when a Wi-Fi or VPN comes up (hide them once more) |
| <picture><img src="https://img.shields.io/badge/Detail_window-EC4899?style=flat-square" alt="Detail window"></picture> | A process's icon, 32-bit hint and end button no longer come from an ended process with the same number after reopening |
| <picture><img src="https://img.shields.io/badge/Drives-0EA5E9?style=flat-square" alt="Drives"></picture> | Drive temperatures are read beside the sampling: a hanging drive no longer stops the taskbar every 10 seconds, and a sleeping hard disk is not woken |
| <picture><img src="https://img.shields.io/badge/Small_things-64748B?style=flat-square" alt="Small things"></picture> | A free-space query of C: every second that nothing showed is gone |
| <picture><img src="https://img.shields.io/badge/Network-14B8A6?style=flat-square" alt="Network"></picture> | The external IP no longer shows the old address for five minutes after a VPN connects |
| <picture><img src="https://img.shields.io/badge/Traffic-8B5CF6?style=flat-square" alt="Traffic"></picture> | Data amounts in the statistics and the network window count like the data cap and the provider (1 GB = 1000 MB) instead of two figures for the same bytes |
| <picture><img src="https://img.shields.io/badge/Sensors-10B981?style=flat-square" alt="Sensors"></picture> | Two identical graphics cards or CPUs keep their own averages and peaks, and only the main card shows Windows' video memory |
| <picture><img src="https://img.shields.io/badge/Settings-3B82F6?style=flat-square" alt="Settings"></picture> | “Run as administrator” no longer freezes the taskbar while it moves the autostart |
| <picture><img src="https://img.shields.io/badge/Settings-3B82F6?style=flat-square" alt="Settings"></picture> | When a backup tool or virus scanner holds the settings file, the change is saved a second later instead of being missing at the next start |
| <picture><img src="https://img.shields.io/badge/Settings-3B82F6?style=flat-square" alt="Settings"></picture> | A faulty edit by hand is not overwritten when no .bad copy can be made, and the notification says so |
| <picture><img src="https://img.shields.io/badge/Settings-3B82F6?style=flat-square" alt="Settings"></picture> | Two autostart changes at once no longer get in each other's way over the task file |
| <picture><img src="https://img.shields.io/badge/Sensors-10B981?style=flat-square" alt="Sensors"></picture> | If the sensor helper crashes twice while opening the drives, the drives stay out for a week and CPU, GPU and board go on |
| <picture><img src="https://img.shields.io/badge/Drives-0EA5E9?style=flat-square" alt="Drives"></picture> | A drive locked out after crashes stays locked out when a USB stick gives it another number |
| <picture><img src="https://img.shields.io/badge/Updates-EF4444?style=flat-square" alt="Updates"></picture> | A failed sensor update that could not be fully undone is undone before the next one starts |
| <picture><img src="https://img.shields.io/badge/Updates-EF4444?style=flat-square" alt="Updates"></picture> | Installer and winget upgrade keep a newer sensor library, like the in-app update |

</details>

## 3.0.12

- **Sensors show up sooner**: a drive that does not answer no longer holds up CPU, GPU and mainboard
- **14 fixes**: plus less duplicate code; now needs at least Windows 10 version 1607

<details>
<summary><picture><img align="absmiddle" src="https://cdn.jsdelivr.net/gh/Hiarni/Gimbo-Stats@main/docs/badges/fix-en-14.svg" alt="14 bug fixes – Show list"></picture></summary>

<br>

| Area | What is better now |
|:--|:--|
| <picture><img src="https://img.shields.io/badge/Settings-3B82F6?style=flat-square" alt="Settings"></picture> | Turning autostart on or off with admin rights no longer freezes the taskbar while the Windows prompt is open, and the switch shows the right state afterwards |
| <picture><img src="https://img.shields.io/badge/Drives-0EA5E9?style=flat-square" alt="Drives"></picture> | When one drive hangs, the old SMART values and temperatures of the others no longer pass for current after a minute; they show “no answer” instead |
| <picture><img src="https://img.shields.io/badge/Drives-0EA5E9?style=flat-square" alt="Drives"></picture> | A failed SMART query through Windows is repeated after a minute instead of every two seconds, and no longer holds up the other drives |
| <picture><img src="https://img.shields.io/badge/Sensors-10B981?style=flat-square" alt="Sensors"></picture> | Two drives or graphics cards of the same model are shown apart instead of merging into one row |
| <picture><img src="https://img.shields.io/badge/Settings-3B82F6?style=flat-square" alt="Settings"></picture> | A broken settings file that cannot be kept as config.toml.bad is no longer overwritten with the defaults |
| <picture><img src="https://img.shields.io/badge/Detail_window-EC4899?style=flat-square" alt="Detail window"></picture> | The drives are there at once when a detail window opens for the first time, instead of missing until the next sample |
| <picture><img src="https://img.shields.io/badge/Small_things-64748B?style=flat-square" alt="Small things"></picture> | The title bar of the settings, statistics and drives windows follows a switch between light and dark |
| <picture><img src="https://img.shields.io/badge/Traffic-8B5CF6?style=flat-square" alt="Traffic"></picture> | A new text size no longer moves the statistics window to the main screen; it stays where it is |
| <picture><img src="https://img.shields.io/badge/Network-14B8A6?style=flat-square" alt="Network"></picture> | When the network capture fails to open, its Windows session is ended instead of running on until a restart |
| <picture><img src="https://img.shields.io/badge/Network-14B8A6?style=flat-square" alt="Network"></picture> | Closing and reopening the network window quickly no longer leaves the program list empty for a minute |
| <picture><img src="https://img.shields.io/badge/Traffic-8B5CF6?style=flat-square" alt="Traffic"></picture> | Resetting the statistics is no longer lost when the file was locked at start |
| <picture><img src="https://img.shields.io/badge/Settings-3B82F6?style=flat-square" alt="Settings"></picture> | When the settings scroll bar goes away while dragging it, clicks on the taskbar arrive again |
| <picture><img src="https://img.shields.io/badge/Settings-3B82F6?style=flat-square" alt="Settings"></picture> | “−” for the text size no longer enlarges a small value set by hand |
| <picture><img src="https://img.shields.io/badge/Drives-0EA5E9?style=flat-square" alt="Drives"></picture> | The block after a crash while reading a drive hits the right drive, also when a USB stick shifts the numbers |

</details>

## 3.0.11

- **No more stalls with a detail window open**: a hanging drive no longer holds up the taskbar

<details>
<summary><picture><img align="absmiddle" src="https://cdn.jsdelivr.net/gh/Hiarni/Gimbo-Stats@main/docs/badges/fix-en-21.svg" alt="21 bug fixes – Show list"></picture></summary>

<br>

| Area | What is better now |
|:--|:--|
| <picture><img src="https://img.shields.io/badge/Settings-3B82F6?style=flat-square" alt="Settings"></picture> | A settings file with a mistake is no longer silently replaced by the defaults at start: a notification says what happened, and your version is kept as config.toml.bad |
| <picture><img src="https://img.shields.io/badge/Updates-EF4444?style=flat-square" alt="Updates"></picture> | Cleaning up after an update no longer deletes a folder of your own named "update" or other programs' .old files next to a portable copy (e.g. in Downloads) |
| <picture><img src="https://img.shields.io/badge/Traffic-8B5CF6?style=flat-square" alt="Traffic"></picture> | The data cap warning and resetting the statistics no longer write on the UI thread: no short stall with a slow disk |
| <picture><img src="https://img.shields.io/badge/Updates-EF4444?style=flat-square" alt="Updates"></picture> | The app update and the sensor library update wait for each other instead of swapping files in the sensor folder at the same time |
| <picture><img src="https://img.shields.io/badge/Installation-0EA5E9?style=flat-square" alt="Installation"></picture> | An update through winget or the installer while the app runs no longer stops halfway on a file the sensor helper still holds |
| <picture><img src="https://img.shields.io/badge/Updates-EF4444?style=flat-square" alt="Updates"></picture> | The sensor library update unpacks the checked files next to the program instead of the temp folder, where other programs could have swapped them |
| <picture><img src="https://img.shields.io/badge/Alerts-E5A00D?style=flat-square" alt="Alerts"></picture> | The steadily growing memory alert no longer comes again after waking from sleep |
| <picture><img src="https://img.shields.io/badge/Taskbar-F59E0B?style=flat-square" alt="Taskbar"></picture> | Unknown widget names in the settings file (a typo, a newer version) no longer make dragging move the wrong widget |
| <picture><img src="https://img.shields.io/badge/Detail_window-EC4899?style=flat-square" alt="Detail window"></picture> | When Windows refuses the more transparent background, the detail window is no longer created anew on every frame and closes again with a click outside |
| <picture><img src="https://img.shields.io/badge/Network-14B8A6?style=flat-square" alt="Network"></picture> | After a crash the network trace no longer runs on until the PC restarts: the next start ends it |
| <picture><img src="https://img.shields.io/badge/Network-14B8A6?style=flat-square" alt="Network"></picture> | When the network trace fails, Gimbo Stats tries again after a minute instead of every second with a log line |
| <picture><img src="https://img.shields.io/badge/Sensors-10B981?style=flat-square" alt="Sensors"></picture> | Restarting the sensor helper no longer holds up the measuring for up to two seconds |
| <picture><img src="https://img.shields.io/badge/Detail_window-EC4899?style=flat-square" alt="Detail window"></picture> | Esc or a click outside while dragging a part no longer saves the order unnoticed |
| <picture><img src="https://img.shields.io/badge/Traffic-8B5CF6?style=flat-square" alt="Traffic"></picture> | When saving the statistics fails (file locked for a moment), it is tried again instead of forgotten |
| <picture><img src="https://img.shields.io/badge/Traffic-8B5CF6?style=flat-square" alt="Traffic"></picture> | The data cap counts like providers do, 1 GB = 1000 MB: the 100 % warning came about 7 % too late before |
| <picture><img src="https://img.shields.io/badge/Installation-0EA5E9?style=flat-square" alt="Installation"></picture> | If the admin task stays after uninstalling (prompt declined), a message says so |
| <picture><img src="https://img.shields.io/badge/Settings-3B82F6?style=flat-square" alt="Settings"></picture> | A settings backup saved as ANSI by an editor can be restored |
| <picture><img src="https://img.shields.io/badge/GPU-D946EF?style=flat-square" alt="GPU"></picture> | Used video memory is right again after a driver update without restarting Gimbo Stats |
| <picture><img src="https://img.shields.io/badge/Traffic-8B5CF6?style=flat-square" alt="Traffic"></picture> | Resetting the statistics while traffic.csv was locked is no longer undone |
| <picture><img src="https://img.shields.io/badge/Detail_window-EC4899?style=flat-square" alt="Detail window"></picture> | Empty parts no longer get check boxes and arrows in customise mode that sat on the next part |
| <picture><img src="https://img.shields.io/badge/Small_things-64748B?style=flat-square" alt="Small things"></picture> | Process lists no longer reload program icons on every mouse move with a saved order; uninstalling removes the folder also for user names with a typographic apostrophe |

</details>

## 3.0.10

- **Process lists appear sooner**: memory at once, CPU, disk and network after about half a second

## 3.0.9

- **No more taskbar stalls**: busy or sleeping hard disks no longer freeze the readout
- **Leaner**: network traffic per program is only traced while the network window is open

## 3.0.8

- **Arrange the detail windows your way**: move every part by arrow or drag, down to a single row
- **Network per program**: the network window shows which programs send and receive how much
- **All graphics card fans**: the GPU window shows every fan, also while it stands still

## 3.0.7

- **New icon everywhere**: notifications and the Start menu show the green icon right away too

## 3.0.6

- **New app icon**: green with three rising bars, easy to spot in the taskbar and notification area
- **Moving from Windows Stats with the installer**: it replaces the old installation and takes everything over

## 3.0.5

- **Installer**: now the main download, for your account without administrator rights; the ZIP stays
- **19 fixes**: among others the traffic statistics no longer lose anything when the file is locked

<details>
<summary><picture><img align="absmiddle" src="https://cdn.jsdelivr.net/gh/Hiarni/Gimbo-Stats@main/docs/badges/fix-en-19.svg" alt="19 bug fixes – Show list"></picture></summary>

<br>

| Area | What is better now |
|:--|:--|
| <picture><img src="https://img.shields.io/badge/Data_traffic-8B5CF6?style=flat-square" alt="Data traffic"></picture> | When `traffic.csv` was locked for a moment at start (backup, virus scanner) or damaged by a power failure, the next save overwrote the whole history; it is now read again and merged, written safely to the disk, and the previous version is kept as `traffic.csv.bak` |
| <picture><img src="https://img.shields.io/badge/Data_traffic-8B5CF6?style=flat-square" alt="Data traffic"></picture> | When the usage reached the data cap in the first minute after the computer started, the app crashed |
| <picture><img src="https://img.shields.io/badge/Data_traffic-8B5CF6?style=flat-square" alt="Data traffic"></picture> | The data cap warning got lost during a full-screen game or Do not disturb and did not come again after resetting the period; it now waits until it can be seen |
| <picture><img src="https://img.shields.io/badge/Data_traffic-8B5CF6?style=flat-square" alt="Data traffic"></picture> | The chart labels its lines with round values (not “3 MB” for 2.5 MB), English days without a German full stop; the CSV uses the list separator of the Windows region, and a failed export says so |
| <picture><img src="https://img.shields.io/badge/Alerts-E5A00D?style=flat-square" alt="Alerts"></picture> | When two rules fired together (microphone and camera in a call), only one card appeared; now both come, one after the other |
| <picture><img src="https://img.shields.io/badge/Alerts-E5A00D?style=flat-square" alt="Alerts"></picture> | Every click on plus or minus of a rule brought back the cards of all rules still past their limit; now only the changed rule starts over |
| <picture><img src="https://img.shields.io/badge/Alerts-E5A00D?style=flat-square" alt="Alerts"></picture> | “Battery charged” and “Battery below” stayed silent after a short unplugging or charging; no “battery low” warning comes while charging |
| <picture><img src="https://img.shields.io/badge/Alerts-E5A00D?style=flat-square" alt="Alerts"></picture> | A click on a card sometimes opened the target of an earlier card; opening a window or changing settings made the waiting time of a rule run out faster |
| <picture><img src="https://img.shields.io/badge/Settings-3B82F6?style=flat-square" alt="Settings"></picture> | A `config.toml` saved as ANSI in Notepad lost all settings, one locked at start restarted with administrator rights although the option was off; a typo in position or opacity falls back to the default instead of the other side |
| <picture><img src="https://img.shields.io/badge/Settings-3B82F6?style=flat-square" alt="Settings"></picture> | Window titles follow the language at once, an old language code shows the language's name; dragging a colour or slider writes the file once instead of dozens of times a second; plus/minus no longer pull a value set by hand the wrong way; the colour picker for received/sent starts at the colour shown |
| <picture><img src="https://img.shields.io/badge/Detail_windows-EC4899?style=flat-square" alt="Detail windows"></picture> | The end button of a pinned row could, after the program had ended, end another one that got the same process ID; the start time is now checked |
| <picture><img src="https://img.shields.io/badge/Detail_windows-EC4899?style=flat-square" alt="Detail windows"></picture> | In a scrolled window, hidden rows were clickable in the margin; tooltips belong to the row under the mouse after a new reading; hidden core, clock and ping parts stay hidden when the language or host changes; decimal comma for process CPU, link and ping in German |
| <picture><img src="https://img.shields.io/badge/Sensors-F59E0B?style=flat-square" alt="Sensors"></picture> | Two identical RAM modules both showed the temperature and timings of the first |
| <picture><img src="https://img.shields.io/badge/Sensors-F59E0B?style=flat-square" alt="Sensors"></picture> | After a LibreHardwareMonitor update and a later app update the sensor helper no longer started; a successful update was undone when a virus scanner locked the backup for a moment; drives for the temperature alert are read by time instead of by rounds |
| <picture><img src="https://img.shields.io/badge/Drives-10B981?style=flat-square" alt="Drives"></picture> | Drives plugged in after the start were missing from the window, list and sum; a sleeping hard disk and a value no longer shown kept an old temperature for hours and skewed the average |
| <picture><img src="https://img.shields.io/badge/Install-0EA5E9?style=flat-square" alt="Install"></picture> | When an adopted Windows Stats copy was installed again, starting with Windows and the logon task pointed to the deleted old folder |
| <picture><img src="https://img.shields.io/badge/Updates-EF4444?style=flat-square" alt="Updates"></picture> | The clean-up after an update deleted `.old` files anywhere in the folder of a portable copy, a second start deleted the download of an update in progress, and a failed restart left sensors and updates stuck |
| <picture><img src="https://img.shields.io/badge/Minor-64748B?style=flat-square" alt="Minor"></picture> | Drive and network widgets switch the unit in time at four-digit values (no jumping width); short network spikes per adapter, process CPU on machines with over 64 threads and an extra sample when changing the drive are fixed |
| <picture><img src="https://img.shields.io/badge/Minor-64748B?style=flat-square" alt="Minor"></picture> | The glow of the chart line no longer runs over its frame; log lines of several threads no longer get mixed |

</details>

## 3.0.4

- **Settings are no longer lost**: not even with a second start or a typo in `config.toml`

<details>
<summary><picture><img align="absmiddle" src="https://cdn.jsdelivr.net/gh/Hiarni/Gimbo-Stats@main/docs/badges/fix-en-11.svg" alt="11 bug fixes – Show list"></picture></summary>

<br>

| Area | What is better now |
|:--|:--|
| <picture><img src="https://img.shields.io/badge/Settings-3B82F6?style=flat-square" alt="Settings"></picture> | Starting the app a second time while the settings file had a typo reset all settings to the factory ones; the file is now left alone |
| <picture><img src="https://img.shields.io/badge/Settings-3B82F6?style=flat-square" alt="Settings"></picture> | A file edited by hand with a mistake was overwritten without a copy at the next save; your version is now kept as `config.toml.bad` |
| <picture><img src="https://img.shields.io/badge/Settings-3B82F6?style=flat-square" alt="Settings"></picture> | When the file could not be read for a moment (backup, sync, virus scanner), the change was lost or at start-up even overwritten with the factory settings; it is now read again and nothing is saved until then |
| <picture><img src="https://img.shields.io/badge/Settings-3B82F6?style=flat-square" alt="Settings"></picture> | Restore no longer takes over the update state and window places of the backup (an old backup showed “updated from …” again), refuses other TOML files and also lists `config.toml.bak` |
| <picture><img src="https://img.shields.io/badge/Settings-3B82F6?style=flat-square" alt="Settings"></picture> | “What's new?” under Updates and info is a row of its own in the box instead of sitting on its edge; a button answers again right after a cancelled dialog |
| <picture><img src="https://img.shields.io/badge/Taskbar-F59E0B?style=flat-square" alt="Taskbar"></picture> | The drive widget kept changing its width above 100 MB/s and moved the whole strip with it |
| <picture><img src="https://img.shields.io/badge/Detail_windows-EC4899?style=flat-square" alt="Detail windows"></picture> | With strips on several taskbars, a click on the second one closed the window of the first instead of opening it there, or drew it with the scaling of the wrong display |
| <picture><img src="https://img.shields.io/badge/Install-0EA5E9?style=flat-square" alt="Install"></picture> | An installed Windows Stats 2.x that updated itself to Gimbo Stats kept a dead Start menu shortcut and an Apps entry that could not uninstall; Gimbo Stats now takes both over |
| <picture><img src="https://img.shields.io/badge/Install-0EA5E9?style=flat-square" alt="Install"></picture> | When moving the settings over from Windows Stats broke off half-way, it still counted as done; the next start now tries again |
| <picture><img src="https://img.shields.io/badge/Updates-EF4444?style=flat-square" alt="Updates"></picture> | An update is only offered once its file is completely uploaded (before, it failed on the checksum) |
| <picture><img src="https://img.shields.io/badge/Minor-64748B?style=flat-square" alt="Minor"></picture> | The taskbar detection releases its UI Automation objects in the right order when a taskbar goes away; no more empty lines in the log |

</details>

## 3.0.3

- **Memory by channel**: modules with the same slot name are now named like “Channel A · 32 GB”

## 3.0.2

- **Settings reorganised**: nine pages with groups, back up and restore the settings file
- **On all taskbars**: the strip can appear on every display
- **Windows notifications**: optionally through Windows, with notification centre and Do not disturb

## 3.0.1

- **Apps entry up to date**: after an update from the app, Settings > Apps shows the new version

<details>
<summary><picture><img align="absmiddle" src="docs/badges/fix-en-2.svg" alt="2 bug fixes – Show list"></picture></summary>

<br>

| Area | What is better now |
|:--|:--|
| <picture><img src="https://img.shields.io/badge/Install-0EA5E9?style=flat-square" alt="Install"></picture> | When `--install --quiet` failed, it still ended with exit code 0; now with 1, so scripts and winget see the failure |
| <picture><img src="https://img.shields.io/badge/Install-0EA5E9?style=flat-square" alt="Install"></picture> | If the Start menu folder was missing (a new user profile), installing created no shortcut; the folder is now created |

</details>

## 3.0.0

- **Windows Stats is now Gimbo Stats**: new name and icon, part of the Gimbo family
- **Move at first start**: settings, statistics and autostart are taken over from Windows Stats

## 2.3.5

- **SMART from Windows**: drives without values from the sensor library show Windows' values again
- **Reason in the log**: when the sensor helper ends, the reason is always in `sensors.log`

<details>
<summary><picture><img align="absmiddle" src="docs/badges/fix-en-16.svg" alt="16 bug fixes – Show list"></picture></summary>

<br>

| Area | What is better now |
|:--|:--|
| <picture><img src="https://img.shields.io/badge/Sensors-F59E0B?style=flat-square" alt="Sensors"></picture> | The SMART query through Windows bypassed the lock and asked every drive at once; it now waits its turn with the other reads, has a time limit and runs at most once a minute |
| <picture><img src="https://img.shields.io/badge/Disks-10B981?style=flat-square" alt="Disks"></picture> | When one drive hung, the others kept showing their old temperatures as if they were current; they now disappear after a minute without a new reading |
| <picture><img src="https://img.shields.io/badge/Disks-10B981?style=flat-square" alt="Disks"></picture> | Old SMART values stayed after the disk panel closed and still counted for the temperature and its alert; they now expire after a minute |
| <picture><img src="https://img.shields.io/badge/Sensors-F59E0B?style=flat-square" alt="Sensors"></picture> | A drive could be read only through Windows for 7 days although the CPU or graphics card had ended the sensor helper at the same time; this now takes a second crash on the same drive |
| <picture><img src="https://img.shields.io/badge/Sensors-F59E0B?style=flat-square" alt="Sensors"></picture> | A single failed SMART query through Windows switched it off for that drive until the next start; it is now asked again next time |
| <picture><img src="https://img.shields.io/badge/Sensors-F59E0B?style=flat-square" alt="Sensors"></picture> | Windows' SMART values could be matched to a drive with a similar device ID |
| <picture><img src="https://img.shields.io/badge/Sensors-F59E0B?style=flat-square" alt="Sensors"></picture> | The sensor helper could crash while ending if a drive was being read |
| <picture><img src="https://img.shields.io/badge/Sensors-F59E0B?style=flat-square" alt="Sensors"></picture> | A crash of the sensor helper was sometimes taken for a hang because Gimbo Stats did not wait for its exit code |
| <picture><img src="https://img.shields.io/badge/Sensors-F59E0B?style=flat-square" alt="Sensors"></picture> | When ending, Gimbo Stats could wait without limit for a hanging sensor helper; now at most 2 seconds |
| <picture><img src="https://img.shields.io/badge/Updates-EF4444?style=flat-square" alt="Updates"></picture> | When replacing a file failed during an update, the program file could be missing and Gimbo Stats no longer start; the old files now go back in place |
| <picture><img src="https://img.shields.io/badge/Settings-3B82F6?style=flat-square" alt="Settings"></picture> | An old configuration with an invalid value skipped its migration (the old ping to 1.1.1.1 stayed) |
| <picture><img src="https://img.shields.io/badge/Settings-3B82F6?style=flat-square" alt="Settings"></picture> | Clicking the update notice while the settings were open left an edit on the previous page active and showed the Updates page scrolled out of place |
| <picture><img src="https://img.shields.io/badge/Detail_panels-EC4899?style=flat-square" alt="Detail panels"></picture> | Disk table: with two identical drives the hidden one switched as soon as one got warm, and hidden rows still counted towards “more drives” |
| <picture><img src="https://img.shields.io/badge/Drives-14B8A6?style=flat-square" alt="Drives"></picture> | Instead of a contradiction such as “Good · 10 %”, an attribute at its threshold now counts as “Bad”, as in CrystalDiskInfo |
| <picture><img src="https://img.shields.io/badge/Drives-14B8A6?style=flat-square" alt="Drives"></picture> | The popup and the Drives window sometimes showed different temperatures for the same drive |
| <picture><img src="https://img.shields.io/badge/Minor-64748B?style=flat-square" alt="Minor"></picture> | Battery widget: the fill follows the display scaling, and its colour while charging matches the battery panel |

</details>

## 2.3.4

- **New defaults**: the hint on missing values is shown, a new set of recently used colours

## 2.3.3

- **Steadier sensor helper**: reads the drives one after another, reading at once ended it on some PCs
- **SMART as a percentage**: “Caution” and “Bad” come with a percentage, explained in the tooltip
- **Own page for updates**: plus a slider for the number of processes in the detail windows

<details>
<summary><picture><img align="absmiddle" src="docs/badges/fix-en-6.svg" alt="6 bug fixes – Show list"></picture></summary>

<br>

| Area | What is better now |
|:--|:--|
| <picture><img src="https://img.shields.io/badge/Disks-10B981?style=flat-square" alt="Disks"></picture> | Since 2.3.0 many drives showed no temperature: the sensor helper left out drives it was reading at that moment |
| <picture><img src="https://img.shields.io/badge/Sensors-F59E0B?style=flat-square" alt="Sensors"></picture> | A drive was blamed for a crash and read only through Windows for 7 days even when the sensor helper had not crashed; only real crashes count now, old marks are dropped |
| <picture><img src="https://img.shields.io/badge/Sensors-F59E0B?style=flat-square" alt="Sensors"></picture> | When the sensor library once gave no SMART values, the drive stayed with Windows for good and often showed none; now the library is asked first every time |
| <picture><img src="https://img.shields.io/badge/Disks-10B981?style=flat-square" alt="Disks"></picture> | Drives read only through Windows show their temperature from their SMART values |
| <picture><img src="https://img.shields.io/badge/Sensors-F59E0B?style=flat-square" alt="Sensors"></picture> | A crash of the sensor helper is now in `sensors.log` with its reason |
| <picture><img src="https://img.shields.io/badge/Settings-3B82F6?style=flat-square" alt="Settings"></picture> | On short settings pages the GitHub link sat on top of the menu items |

</details>

## 2.3.2

- **Sensor helper no longer quits unnoticed**: every stop is in `sensors.log` with its reason

<details>
<summary><picture><img align="absmiddle" src="docs/badges/fix-en-3.svg" alt="3 bug fixes – Show list"></picture></summary>

<br>

| Area | What is better now |
|:--|:--|
| <picture><img src="https://img.shields.io/badge/Sensors-F59E0B?style=flat-square" alt="Sensors"></picture> | On some PCs (for example with a locked BitLocker drive) the sensor helper ended with exit code 0 shortly after starting and kept restarting |
| <picture><img src="https://img.shields.io/badge/Sensors-F59E0B?style=flat-square" alt="Sensors"></picture> | A false “Gimbo Stats ended” signal no longer stops the sensor helper: it first checks whether Gimbo Stats still runs |
| <picture><img src="https://img.shields.io/badge/Sensors-F59E0B?style=flat-square" alt="Sensors"></picture> | A read error of one device now costs only that one round and is written once to `sensors.log` |

</details>

## 2.3.1

- **Locked drives**: a locked BitLocker drive, for example, no longer ends the sensor helper

<details>
<summary><picture><img align="absmiddle" src="docs/badges/fix-en-3.svg" alt="3 bug fixes – Show list"></picture></summary>

<br>

| Area | What is better now |
|:--|:--|
| <picture><img src="https://img.shields.io/badge/Sensors-F59E0B?style=flat-square" alt="Sensors"></picture> | A read error of a drive counted as a lost connection: the sensor helper quit and started again and again |
| <picture><img src="https://img.shields.io/badge/Sensors-F59E0B?style=flat-square" alt="Sensors"></picture> | When the sensor helper was ended normally (such as on the restart with administrator rights) while reading drives, all of them counted as the cause of a crash and were read only through Windows for 7 days; these marks are dropped |
| <picture><img src="https://img.shields.io/badge/Sensors-F59E0B?style=flat-square" alt="Sensors"></picture> | After a real crash the drive that caused it is pinned down: the first read of every drive runs on its own; reason and exit code are in the log |

</details>

## 2.3.0

- **Choose the drives**: which and how many the disk window lists, drives with a warning first
- **Each drive on its own**: one asleep or hanging no longer holds up the other readings
- **SMART straight from Windows**: for SATA drives when the sensor library fails

<details>
<summary><picture><img align="absmiddle" src="docs/badges/fix-en-1.svg" alt="1 bug fix – Show list"></picture></summary>

<br>

| Area | What is better now |
|:--|:--|
| <picture><img src="https://img.shields.io/badge/Sensors-F59E0B?style=flat-square" alt="Sensors"></picture> | The sensor helper hung or crashed while reading some drives (such as a WD10EZEX) and was restarted again and again; every advanced sensor reading dropped out meanwhile |

</details>

## 2.2.0

- **Disks as a table**: per drive the volumes, temperature, read/write and SMART health
- **More compact windows**: settings, statistics and drives keep their size, otherwise at most 70 % high

<details>
<summary><picture><img align="absmiddle" src="docs/badges/fix-en-3.svg" alt="3 bug fixes – Show list"></picture></summary>

<br>

| Area | What is better now |
|:--|:--|
| <picture><img src="https://img.shields.io/badge/Windows-0EA5E9?style=flat-square" alt="Windows"></picture> | Settings, statistics and drives took the whole screen height on opening and forgot the size you gave them; sizes saved by 2.1.0 are reset once |
| <picture><img src="https://img.shields.io/badge/Settings-3B82F6?style=flat-square" alt="Settings"></picture> | Switching to a longer page no longer makes the window taller, it scrolls instead |
| <picture><img src="https://img.shields.io/badge/Drives-14B8A6?style=flat-square" alt="Drives"></picture> | SMART health “Unknown” on drives that give no rating of their own: now worked out from the values (good, caution on suspicious sectors or little life left, bad once a limit is reached) |

</details>

## 2.1.0

- **Updates from the app**: looks on GitHub and installs with a click, checked by SHA-256
- **Windows as tall as their content**: with a slim scroll bar when the screen is too small
- **“About” section**: licence, third-party notices and project page in the settings

<details>
<summary><picture><img align="absmiddle" src="docs/badges/fix-en-7.svg" alt="7 bug fixes – Show list"></picture></summary>

<br>

| Area | What is better now |
|:--|:--|
| <picture><img src="https://img.shields.io/badge/Detail_windows-EC4899?style=flat-square" alt="Detail windows"></picture> | A detail window taller than the room above the taskbar (large text, many drives) is no longer cut off at the bottom; it scrolls |
| <picture><img src="https://img.shields.io/badge/Detail_windows-EC4899?style=flat-square" alt="Detail windows"></picture> | System, user, idle, committed, file cache, process values, addresses, fans, latency and the clocks under Sensors take the “Values in the windows” colour like the other measured values |
| <picture><img src="https://img.shields.io/badge/Detail_windows-EC4899?style=flat-square" alt="Detail windows"></picture> | Data traffic and interface rates in the network window in the received and sent colours; the video memory budget, a fixed size, stays neutral |
| <picture><img src="https://img.shields.io/badge/Data_statistics-8B5CF6?style=flat-square" alt="Data statistics"></picture> | Today, this month and total in the same colour, average per day in the colour of averages; strongest day and the split by adapter coloured too |
| <picture><img src="https://img.shields.io/badge/Drives-14B8A6?style=flat-square" alt="Drives"></picture> | Partitions: only the free space in the value colour instead of the whole line; SMART table with “Worst” in the min/max colour and the threshold in grey |
| <picture><img src="https://img.shields.io/badge/Settings-3B82F6?style=flat-square" alt="Settings"></picture> | The colour picker starts at the colour “Automatic” shows (for values and for average/min/max they were swapped) |
| <picture><img src="https://img.shields.io/badge/Windows-0EA5E9?style=flat-square" alt="Windows"></picture> | Statistics, drives and settings open where they were left but as tall as their page, and stay on the screen they are on |

</details>

## 2.0.0

- **New “Drives” window**: health, life left, temperature and every SMART value with an explanation
- **Calmer colours**: colour only where it matters, two-step warnings in orange and red
- **Much lighter**: the sensor helper reads only what is on screen

<details>
<summary><picture><img align="absmiddle" src="docs/badges/fix-en-2.svg" alt="2 bug fixes – Show list"></picture></summary>

<br>

| Area | What is better now |
|:--|:--|
| <picture><img src="https://img.shields.io/badge/Sensors-F59E0B?style=flat-square" alt="Sensors"></picture> | VRAM shows the same video memory in use as the GPU panel and Task Manager instead of a higher figure including driver reserves |
| <picture><img src="https://img.shields.io/badge/Statistics-8B5CF6?style=flat-square" alt="Statistics"></picture> | Only the overall total at the top is highlighted; Today, This month and Average use the normal text colour |

</details>

## 1.4.7

- **Consistent colours**: memory and traffic statistics in the colours of the other windows

## 1.4.6

- **Colours as in the charts**: drives, traffic, interfaces, VRAM, sensors and battery
- **Interface throughput**: in front of the link speed, such as “12.5 Mbit/s of 1 Gbit/s”

<details>
<summary><picture><img align="absmiddle" src="docs/badges/fix-en-1.svg" alt="1 bug fix – Show list"></picture></summary>

<br>

| Area | What is better now |
|:--|:--|
| <picture><img src="https://img.shields.io/badge/GPU-3B82F6?style=flat-square" alt="GPU"></picture> | Video memory “Used” shows the memory of all programs (like “Dedicated GPU memory” in Task Manager) instead of always 0 KB |

</details>

## 1.4.5

- **Own colour for avg, min and max**: under Settings > Appearance > Text colours
- **Highest rate also in Mbit/s**: in the traffic statistics, such as “69.3 MB/s (581 Mbit/s)”

<details>
<summary><picture><img align="absmiddle" src="docs/badges/fix-en-2.svg" alt="2 bug fixes – Show list"></picture></summary>

<br>

| Area | What is better now |
|:--|:--|
| <picture><img src="https://img.shields.io/badge/Disks-10B981?style=flat-square" alt="Disks"></picture> | The disk panel shows the temperature of every drive that has one under Sensors (the sensor helper's SMART value, matched by drive number) |
| <picture><img src="https://img.shields.io/badge/Disks-10B981?style=flat-square" alt="Disks"></picture> | A single missed reading no longer makes the temperature disappear for a while |

</details>

## 1.4.4

- **Calmer disk panel**: a fixed number of process rows, programs stay listed for a few seconds

## 1.4.3

- **More reliable traffic statistics**: safe paging before the first day, opens without flicker

<details>
<summary><picture><img align="absmiddle" src="docs/badges/fix-en-3.svg" alt="3 bug fixes – Show list"></picture></summary>

<br>

| Area | What is better now |
|:--|:--|
| <picture><img src="https://img.shields.io/badge/Traffic_statistics-F59E0B?style=flat-square" alt="Traffic statistics"></picture> | The ‹ arrow before the first counted day no longer crashes the program; the period simply shows empty |
| <picture><img src="https://img.shields.io/badge/Traffic_statistics-F59E0B?style=flat-square" alt="Traffic statistics"></picture> | The window opens at the right height at once, without a white or black area at the bottom |
| <picture><img src="https://img.shields.io/badge/Traffic_statistics-F59E0B?style=flat-square" alt="Traffic statistics"></picture> | “Avg per day” shows “No data” before the first counted day and “over 1 day” instead of “over 1 days” |

</details>

## 1.4.2

- **Tidier right-click menu**: only the essentials, everything else is in the settings

## 1.4.1

- **New defaults**: larger text, more spacing and wider charts in the taskbar
- **On by default**: “Run as administrator” and the external IP, both can be switched off

## 1.4.0

- **Customise the detail windows**: hide and show every part, from a section to a note
- **Taskbar spacing can be set**: between the items and at the edges
- **Secondary-values colour more focused**: colours only values, labels stay grey

## 1.3.0

- **Text size set separately**: for the taskbar, detail and statistics windows and notifications
- **Own short names**: for the processor and graphics card, such as “Ryzen 7” or “RTX 4070”
- **Own colours with a colour picker**: for the accent, every module and the text

## 1.2.0

- **New battery panel**: charge level with history, time until full and time left
- **Battery condition**: health, wear, capacity and charge cycles
- **“Battery charged” notification**: at a level of your choice, off by default

## 1.1.0

- **First final version**: no longer a beta
- **Traffic**: counted locally, with a statistics window, CSV export and an optional data cap warning
- **More details**: network with IP and gateway, CPU and GPU with avg, min and max, memory timings

<details>
<summary><picture><img align="absmiddle" src="docs/badges/fix-en-7.svg" alt="7 bug fixes – Show list"></picture></summary>

<br>

| Area | What is better now |
|:--|:--|
| <picture><img src="https://img.shields.io/badge/Disks-10B981?style=flat-square" alt="Disks"></picture> | A volume that spans several disks (spanned or striped) appears on each of its disks instead of on none |
| <picture><img src="https://img.shields.io/badge/Sensors-8B5CF6?style=flat-square" alt="Sensors"></picture> | Slots with the same name ("DIMM 0") on several channels are told apart by their channel |
| <picture><img src="https://img.shields.io/badge/Sensors-8B5CF6?style=flat-square" alt="Sensors"></picture> | Module sizes in whole gigabytes show as "32 GB" instead of "32.0 GB" |
| <picture><img src="https://img.shields.io/badge/Sensors-8B5CF6?style=flat-square" alt="Sensors"></picture> | When the firmware gives no maker, it comes from the module's SPD chip |
| <picture><img src="https://img.shields.io/badge/Detail_panels-EC4899?style=flat-square" alt="Detail panels"></picture> | Process lists no longer leave empty rows when fewer processes run |
| <picture><img src="https://img.shields.io/badge/Detail_panels-EC4899?style=flat-square" alt="Detail panels"></picture> | Values that need administrator rights say so instead of staying empty |
| <picture><img src="https://img.shields.io/badge/Windows-3B82F6?style=flat-square" alt="Windows"></picture> | The settings and statistics windows show the program icon in the title bar, in Alt+Tab and on the taskbar |

</details>

## 1.0.0-beta

- **First own version**: built on windows-stats by husodrn46
- **New sensors panel**: CPU, GPU, motherboard, memory and drives with average and peak
- **Run as administrator**: for all sensors, starting with Windows through Task Scheduler without a prompt

<details>
<summary><picture><img align="absmiddle" src="docs/badges/fix-en-30.svg" alt="30 bug fixes – Show list"></picture></summary>

<br>

| Area | What is better now |
|:--|:--|
| <picture><img src="https://img.shields.io/badge/Sensors-8B5CF6?style=flat-square" alt="Sensors"></picture> | The sensor helper always ends together with Gimbo Stats, also after a crash |
| <picture><img src="https://img.shields.io/badge/Sensors-8B5CF6?style=flat-square" alt="Sensors"></picture> | A hanging sensor helper is detected and restarted instead of showing old values as current |
| <picture><img src="https://img.shields.io/badge/Sensors-8B5CF6?style=flat-square" alt="Sensors"></picture> | When one device fails, the other sensors keep reporting |
| <picture><img src="https://img.shields.io/badge/Sensors-8B5CF6?style=flat-square" alt="Sensors"></picture> | The sensor helper takes a new update interval right away |
| <picture><img src="https://img.shields.io/badge/Sensors-8B5CF6?style=flat-square" alt="Sensors"></picture> | Without .NET Framework 4.8 the helper is not started, instead of offering a download on every start |
| <picture><img src="https://img.shields.io/badge/Sensors-8B5CF6?style=flat-square" alt="Sensors"></picture> | Taskbar and sensors panel show the same CPU sensor; the counting-down distance to TjMax is never taken as a temperature |
| <picture><img src="https://img.shields.io/badge/Sensors-8B5CF6?style=flat-square" alt="Sensors"></picture> | When the helper reports no core temperature for the GPU, the display driver's one is shown |
| <picture><img src="https://img.shields.io/badge/Panels-EC4899?style=flat-square" alt="Panels"></picture> | Detail panels are never taller than the screen and open on the monitor of the clicked widget |
| <picture><img src="https://img.shields.io/badge/Panels-EC4899?style=flat-square" alt="Panels"></picture> | Pinned processes no longer vanish when the process list gets shorter |
| <picture><img src="https://img.shields.io/badge/Panels-EC4899?style=flat-square" alt="Panels"></picture> | Core clocks are shown at the right cores |
| <picture><img src="https://img.shields.io/badge/Taskbar-F59E0B?style=flat-square" alt="Taskbar"></picture> | After Explorer restarts no old strip is left behind, hovering and dragging start clean |
| <picture><img src="https://img.shields.io/badge/Taskbar-F59E0B?style=flat-square" alt="Taskbar"></picture> | A full-screen program on another monitor no longer hides the strip |
| <picture><img src="https://img.shields.io/badge/Taskbar-F59E0B?style=flat-square" alt="Taskbar"></picture> | Windows 10: the strip on the left side sits in the right place again |
| <picture><img src="https://img.shields.io/badge/Disks-10B981?style=flat-square" alt="Disks"></picture> | Two identical drives can be switched on and off separately |
| <picture><img src="https://img.shields.io/badge/Disks-10B981?style=flat-square" alt="Disks"></picture> | Sleeping hard disks are no longer woken up for their temperature |
| <picture><img src="https://img.shields.io/badge/Disks-10B981?style=flat-square" alt="Disks"></picture> | A removed drive shows no old figures, switching drives keeps measuring without a rebuild |
| <picture><img src="https://img.shields.io/badge/GPU-D946EF?style=flat-square" alt="GPU"></picture> | GPU load is added up correctly per engine |
| <picture><img src="https://img.shields.io/badge/Settings-3B82F6?style=flat-square" alt="Settings"></picture> | An invalid value in the configuration drops only itself, not all settings; a file locked at the moment is not overwritten |
| <picture><img src="https://img.shields.io/badge/Settings-3B82F6?style=flat-square" alt="Settings"></picture> | The configuration survives a power cut while saving |
| <picture><img src="https://img.shields.io/badge/Settings-3B82F6?style=flat-square" alt="Settings"></picture> | The settings window fits small screens, and narrowed down the notification rows no longer overlap |
| <picture><img src="https://img.shields.io/badge/Settings-3B82F6?style=flat-square" alt="Settings"></picture> | Touchpads scroll the settings smoothly |
| <picture><img src="https://img.shields.io/badge/Settings-3B82F6?style=flat-square" alt="Settings"></picture> | Readings keep coming while the language menu is open |
| <picture><img src="https://img.shields.io/badge/Notifications-E5A00D?style=flat-square" alt="Notifications"></picture> | A warning already shown does not come again just because a value was missing for a moment |
| <picture><img src="https://img.shields.io/badge/Install-0EA5E9?style=flat-square" alt="Install"></picture> | Installing waits until the running instance has really ended and retries locked files |
| <picture><img src="https://img.shields.io/badge/Install-0EA5E9?style=flat-square" alt="Install"></picture> | Uninstalling removes the program folder reliably, also when its message stays open for a while |
| <picture><img src="https://img.shields.io/badge/Performance-14B8A6?style=flat-square" alt="Performance"></picture> | Text, shapes and program icons are cached: less CPU for drawing |
| <picture><img src="https://img.shields.io/badge/Performance-14B8A6?style=flat-square" alt="Performance"></picture> | The log file stays small also when the app runs for weeks |
| <picture><img src="https://img.shields.io/badge/Minor-64748B?style=flat-square" alt="Minor"></picture> | Battery: an unknown charge or discharge rate no longer shows nonsense |
| <picture><img src="https://img.shields.io/badge/Minor-64748B?style=flat-square" alt="Minor"></picture> | Latency: a host that could not be resolved at first is looked up again regularly |
| <picture><img src="https://img.shields.io/badge/Minor-64748B?style=flat-square" alt="Minor"></picture> | After sleep the measurement restarts only once |

</details>

