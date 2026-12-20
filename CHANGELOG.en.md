<div align="center">

<img src="https://cdn.jsdelivr.net/gh/twitter/twemoji@14.0.2/assets/svg/1f1e9-1f1ea.svg" width="18" alt="DE"> <a href="CHANGELOG.md">Deutsch</a> &nbsp;·&nbsp; <img src="https://cdn.jsdelivr.net/gh/twitter/twemoji@14.0.2/assets/svg/1f1ec-1f1e7.svg" width="18" alt="GB"> <b>English</b>

<img src="docs/icon.png" width="72" alt="Gimbo Stats">

# Changelog

**Everything new in Gimbo Stats, newest version first.**

[Download](../../releases/latest) · [README](README.en.md)

</div>

## 3.5.5

- **Eighteenth review of the whole program**: 20 fixes, mainly for the administrator option, saving the settings, traffic at closing and the floating strip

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

- **Reset the figures**: below the figures since the start (avg, min and max of temperatures, clocks and power) the CPU, GPU and sensors panels now have "Reset". One click starts them again from now, without restarting Gimbo Stats.

## 3.5.3

- **Icon without the G**: the program, installer, Start menu, Windows notifications and README now show the Gimbo Stats icon without the small G, like the other Gimbo apps.

## 3.5.2

- **Changelog in the settings**: Updates and info now holds the whole changelog to fold open, as in Gimbo Wall: this version, below it the earlier ones with their new features and fixes. It is built into the program and readable offline too.
- **What's new with an update**: An update found shows its new features and the number of fixes right under the version line, without opening the page on GitHub first.

## 3.5.1

- **Signed updates**: Gimbo Stats installs an update only when it is signed with the Gimbo key, which stays on the developer's PC. A taken-over GitHub account alone cannot ship a false update to installed copies this way. An update without a valid signature reports "no valid Gimbo signature" and is left alone. The update to 3.5.1 itself still runs without this check, since 3.5.0 does not know it.

## 3.5.0

- **Fourth to seventeenth review of the whole program**: 157 fixes, mostly for sensor and app updates, installation, saving the settings, the taskbar on Windows 10, several monitors, full-screen games, values after sleep and the process lists
- **Keyboard in the large windows**: the drives, statistics and settings windows scroll with Page Up/Down, Home, End and the arrow keys and close with Esc
- **Drives and statistics window from one mould**: both now share their groundwork and behave alike with text size, mouse wheel and window size; together with an unused test tool removed, about 180 lines fewer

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

- **Apps entry without a comment**: 3.0.14 wrote “install.comments” there instead of the description; the field is gone again, as with the other Gimbo apps except Gimbo Wall

## 3.0.14

- **Apps entry like the other Gimbo apps**: Control Panel and Settings now show the support and help links and the updates page (after updating to this version)

## 3.0.13

- **Everything as before after sleep**: the sensor helper is no longer taken for hanging after waking and restarted (the sensors were missing for a while), and alerts already reported no longer come again after every wake
- **Third review of the whole program**: 16 fixes, mostly for reordering in the detail windows, the settings file and the sensor helper; duplicated code (word wrap, downloads, colours) is merged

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

- **Sensors show up sooner**: the drives are now opened beside the other sensors. A drive that does not answer at start no longer holds up the CPU, GPU and mainboard
- **Second check of the whole program**: 14 fixes and about 220 lines of duplicate or unused code less. Gimbo Stats now needs at least Windows 10 version 1607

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

- **No more stalls, also with a detail window open**: listing and finding the drives now always runs alongside. Until now every open detail window asked all drives in the sampling loop, and a hanging drive held up the taskbar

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

- **Process lists appear sooner**: opening a detail window shows the memory list at once, CPU and disk follow after half a second instead of the next sample. The network list comes after about half a second instead of two to three, and with admin rights it no longer briefly says that admin rights are missing

## 3.0.9

- **No more taskbar stalls**: with a hard disk busy or asleep, the readout sometimes stood still for several seconds, mostly once a minute. Finding the drives, their free space and saving the traffic statistics now run alongside and no longer hold up the measuring
- **Leaner**: the per-program network trace only runs while the network window is open, not with every detail window

## 3.0.8

- **Arrange the detail windows your way**: under “Customise” every part has up and down arrows next to its tick, and every part can be dragged to another place with the mouse, from a whole section to a single row. “Original order” puts a window back as it was
- **Network per program**: the network window lists under “Top processes” which programs are receiving and sending how much right now, like the CPU and memory lists. Windows only hands these figures out with administrator rights; without them a hint shows there
- **All graphics card fans**: the GPU window shows every fan of the card, also while it stands still when idle (0 RPM), instead of only the first spinning one

## 3.0.7

- **New icon everywhere**: Windows notifications still showed the old blue icon after the update to 3.0.6, because Windows remembers the picture by its file name; now the new green icon appears, and the Start menu and pinned taskbar buttons load it right after an update instead of at the next sign-in

## 3.0.6

- **New app icon**: its own colour and a large motif, easy to tell apart in the taskbar and the notification area. Gimbo Stats is now green with three rising bars, the small G at the top left marks the Gimbo family; in the taskbar and the notification area the bars fill the whole icon
- **Moving from Windows Stats 2.x with the installer**: the releases no longer carry `WindowsStats-…-x64.zip`. If you still use Windows Stats 2.x, run the Gimbo Stats installer once: it replaces the old installation and takes over the settings, statistics and autostart

## 3.0.5

- **Installer**: `GimboStats-Setup-3.0.5-x64.exe` is now the main download: download, run, done (for your account, no administrator rights, with Start menu and Apps entries). The portable ZIP stays available next to it, and winget will install through the same installer
- **Thorough bug hunt**: 19 fixes, among them traffic statistics that no longer lose a file that was locked for a moment or damaged, alerts that are no longer swallowed, and a start with Windows that no longer points nowhere after a new installation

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

- **Settings are no longer lost**: neither a second start, a typo in `config.toml` nor a file locked for a moment resets them to the factory settings or overwrites your changes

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

- Memory in the sensors window: modules whose slots Windows names alike on every channel (“DIMM 0” twice) are now named after their channel, such as “Channel A · 32 GB” and “Channel B · 32 GB”

## 3.0.2

- **Settings reorganised**: nine pages with groups as in the other Gimbo apps, with the new pages Taskbar, Detail windows, and Updates and info; options that depend on another sit indented below it and are dimmed while it is off
- **Settings file** under Updates and info: open it, back it up to a file, restore it from a backup or reset to the factory settings (the previous one stays as `config.toml.bak`); changes made by hand are taken over as soon as the file is saved, a file with a typo leaves the settings as they are and a notification names the spot
- **Right-click menu tidied up**: only Settings, Widgets, Traffic statistics, Drives and Exit, plus "Install update" when one is ready; what could be set in the menu before is in the settings (stretching a chart on a vertical taskbar is now on the Widgets page)
- The strip can appear on **all taskbars**: Settings > Taskbar > "Show on all taskbars" (this needs "Show my taskbar on all displays" turned on in Windows); each strip opens its panels on its own display, dragging and arranging works on the main taskbar
- Notifications can go **through Windows**: Settings > Notifications > "Windows notifications"; they stay in the notification centre and follow the Windows settings for sound and Do not disturb, and a click opens the matching window like the own card does (installed copy only, otherwise the own card stays)
- The update from the app now also reaches **Windows Stats 2.x**: it fetches Gimbo Stats and moves settings, statistics and autostart over, with no manual download

## 3.0.1

- Gimbo Stats can be installed with **winget**: `winget install Hiarni.GimboStats` installs for your account like `Install.cmd`, just without questions; updates come through `winget upgrade` or from the app as before (the package is being submitted to Microsoft and is available once it is approved)
- After an update from the app, Settings > Apps shows the new version, so winget and the Apps list show the right state; the publisher there is now Hiarni

<details>
<summary><picture><img align="absmiddle" src="docs/badges/fix-en-2.svg" alt="2 bug fixes – Show list"></picture></summary>

<br>

| Area | What is better now |
|:--|:--|
| <picture><img src="https://img.shields.io/badge/Install-0EA5E9?style=flat-square" alt="Install"></picture> | When `--install --quiet` failed, it still ended with exit code 0; now with 1, so scripts and winget see the failure |
| <picture><img src="https://img.shields.io/badge/Install-0EA5E9?style=flat-square" alt="Install"></picture> | If the Start menu folder was missing (a new user profile), installing created no shortcut; the folder is now created |

</details>

## 3.0.0

- Windows Stats is now called **Gimbo Stats** and part of the Gimbo family: new icon, new name in the app, its windows, the installation and on GitHub (`Hiarni/Gimbo-Stats`)
- The first start takes everything over from Windows Stats: settings and statistics move to `%APPDATA%\GimboStats`, starting with Windows and the task for "Run as administrator" point to Gimbo Stats, a running old version is closed and old program files in the same folder are removed
- `Install.cmd` replaces an old installation of Windows Stats together with its Start menu entry and its entry under "Apps"

## 2.3.5

- Drives the sensor library has no SMART values for show Windows' values again: since 2.3.3 they never arrived, nor did the note that a drive does not answer
- When the sensor helper ends, the reason is now always in `sensors.log`, also when it ended itself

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

- New defaults for new installs: the hint “Why some values are missing” in the sensors panel is shown, and a new set of recently used colours; existing settings stay as they are

## 2.3.3

- The sensor helper reads the drives one after another instead of all at once: reading them at once ended it after a few minutes on some PCs
- Disks: “Caution” and “Bad” now come with a percentage too, worked out from the life left and suspicious sectors (the tooltip explains the calculation)
- Settings: updates have their own page in the sidebar; a slider sets how many processes the detail panels list (1–20, 5 by default)
- Battery panel and battery widget in the colours of the other panels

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

- The sensor helper no longer quits unnoticed: a driver or the library can no longer close its connection to Gimbo Stats, and every unexpected stop is in `sensors.log` with its reason
- README with a new title image: the CPU and disk panels above the strip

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

- Drives Windows cannot access (such as a locked BitLocker drive) no longer end the sensor helper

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

- Disks: Settings > Appearance sets which drives the window lists and how many (1–16); more can be expanded, drives with a warning always come first
- The sensor helper reads each drive on its own: a drive that is asleep or hangs no longer holds up the other readings and shows “No answer”
- SMART also where the sensor library fails: the values of SATA drives then come straight from Windows; `sensors.log` names the reason

<details>
<summary><picture><img align="absmiddle" src="docs/badges/fix-en-1.svg" alt="1 bug fix – Show list"></picture></summary>

<br>

| Area | What is better now |
|:--|:--|
| <picture><img src="https://img.shields.io/badge/Sensors-F59E0B?style=flat-square" alt="Sensors"></picture> | The sensor helper hung or crashed while reading some drives (such as a WD10EZEX) and was restarted again and again; every advanced sensor reading dropped out meanwhile |

</details>

## 2.2.0

- Disks with several drives as a wide table: per drive the volumes with their fill, temperature, read/write and a SMART column of its own with health, life left, power-on hours and “Details ›” to the drives window
- Settings, statistics and drives open more compactly: the size you give them is kept, without one at most 70 % of the screen height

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

- Updates: Settings > General shows the version, looks for a new one on GitHub and installs it with a click (checked against the SHA-256 checksum, then a restart); by default once a day by itself when no window is open (can be switched off)
- Settings, statistics and drives open as tall as their content; when the screen is too small a slim scroll bar shows, in the detail windows too
- Own text colours now apply consistently: “Values in the windows” to every measured value, average/min/max to every average and extreme, received/sent everywhere in the network window
- New “About” section under Settings > General with the licence, third-party notices and the project page; at the bottom of the settings navigation a link to GitHub, a click on the version opens its release notes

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

- Disks reorganised: one card per drive with its drive letters, temperature, read/write and SMART health
- New “Drives” window (Open drive details): health, life left, temperature with limits, power-on hours, data read and written, volumes and every SMART value as a table (such as reallocated sectors), each explained on hover
- Detail panels grow wider instead of cutting text off with “…”, also with large text; hints such as “Why are values missing?” are hidden by default (shown again under “Customise”)
- Calmer colours: values in one colour, colour only where it matters, two-step warnings (orange, then red) for temperatures, load, full drives, battery and SMART
- CPU and GPU clock and memory clock with average and maximum, also under Sensors
- Much lighter: the sensor helper reads only what is on screen (mainboard, memory, drives and SMART only while their window is open); the main program stays below 1 % of a core
- The statistics and settings windows keep their size and position
- “Since Gimbo Stats started” now reads “Since” with the start date and time

<details>
<summary><picture><img align="absmiddle" src="docs/badges/fix-en-2.svg" alt="2 bug fixes – Show list"></picture></summary>

<br>

| Area | What is better now |
|:--|:--|
| <picture><img src="https://img.shields.io/badge/Sensors-F59E0B?style=flat-square" alt="Sensors"></picture> | VRAM shows the same video memory in use as the GPU panel and Task Manager instead of a higher figure including driver reserves |
| <picture><img src="https://img.shields.io/badge/Statistics-8B5CF6?style=flat-square" alt="Statistics"></picture> | Only the overall total at the top is highlighted; Today, This month and Average use the normal text colour |

</details>

## 1.4.7

- Memory in the same colours: the load in the secondary-values colour (still in the warning colours when it is high), used red, free blue
- Traffic statistics: the large amounts in the tiles at the top and the date and time of the highest receive and send rates in the secondary-values colour

## 1.4.6

- Colours as in the charts: read and write per disk, the overall traffic total, the interface throughput, and VRAM and video memory (in use blue, budget or total red); current watts red everywhere
- Interfaces show the current throughput in front of the link speed, such as “12.5 Mbit/s of 1 Gbit/s”
- Sensors: current temperatures and memory timings in the secondary-values colour, “1T” in the normal colour
- The battery in the same colours: time to full and time left in the secondary-values colour with the clock time in red, charge and discharge power and the average draw red, energy used in the average/min/max colour, capacity now blue and design capacity red

<details>
<summary><picture><img align="absmiddle" src="docs/badges/fix-en-1.svg" alt="1 bug fix – Show list"></picture></summary>

<br>

| Area | What is better now |
|:--|:--|
| <picture><img src="https://img.shields.io/badge/GPU-3B82F6?style=flat-square" alt="GPU"></picture> | Video memory “Used” shows the memory of all programs (like “Dedicated GPU memory” in Task Manager) instead of always 0 KB |

</details>

## 1.4.5

- Own colour for average, minimum and maximum (Settings > Appearance > Text colours), used by every average, minimum and maximum; by default the normal text colour
- The secondary-values colour now marks the current values in the tables, the temperature and read/write rates in the disk panel and only the overall total in the network panel; descriptions, Today and This month keep the normal colour
- Traffic statistics: the highest receive and send rates also in Mbit/s, such as “69.3 MB/s (581 Mbit/s)”

<details>
<summary><picture><img align="absmiddle" src="docs/badges/fix-en-2.svg" alt="2 bug fixes – Show list"></picture></summary>

<br>

| Area | What is better now |
|:--|:--|
| <picture><img src="https://img.shields.io/badge/Disks-10B981?style=flat-square" alt="Disks"></picture> | The disk panel shows the temperature of every drive that has one under Sensors (the sensor helper's SMART value, matched by drive number) |
| <picture><img src="https://img.shields.io/badge/Disks-10B981?style=flat-square" alt="Disks"></picture> | A single missed reading no longer makes the temperature disappear for a while |

</details>

## 1.4.4

- Calmer disk panel: like CPU and memory, the process list has a fixed number of rows, and programs stay listed for a few seconds after their last read or write

## 1.4.3

- More reliable traffic statistics: paging back before the first counted day is safe, and the window opens without flicker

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

- Tidier right-click menu: only Settings, the new traffic statistics entry, the widgets per module, open or reload the configuration, and Exit; everything else is in the settings

## 1.4.1

- New default settings for fresh installs: larger text (taskbar 120 %, detail and statistics windows 115 %), more spacing in the taskbar, wider charts and secondary values in orange
- “Run as administrator” and the external IP are on by default; both can be switched off in the settings

## 1.4.0

- Customise the detail windows: with “Customise” at the top right, hide and show every part on its own, be it a section, row, chart, table row or note
- Spacing in the taskbar can be set: between the items and the left and right margins, with a slider or exactly with − and +
- The own colour for secondary values now only colours values such as average, minimum and maximum, temperatures, read and write rates or watts; labels and notes stay grey

## 1.3.0

- Text size set separately for the taskbar, detail windows, the statistics window and notifications, plus titles and small text on their own
- Detail windows, the statistics window and notifications grow as a whole with their text size, so nothing gets cramped
- Own short names for the processor and graphics card, such as “Ryzen 7” or “RTX 4070”, as the title; the full name stays below
- Own colours with a colour picker (colour field, hue, hex code, recently used colours) for the accent colour and every module
- New text colours for the values in the taskbar and for small text and labels, plus own colours for received and sent data

## 1.2.0

- New battery panel: charge level with a chart of the last 3 hours, time until full while charging and time left on battery, each with the clock time
- Charging and discharge power with a table Now · Avg · Min · Max, plus voltage and battery saver
- "Since unplugged": running time, percent and Wh used, average draw and how long a full battery lasts
- Battery condition: health with a rating, wear, capacity now and when new, charge cycles, maker, manufacturing date and temperature
- New "Battery charged" notification: tells you when charging reaches a level of your choice (such as 80 %), off by default

## 1.1.0

- No longer a beta: the first final version
- Network panel with internal IP and gateway; the external IP only on request (one click on "Fetch", asks Cloudflare 1.1.1.1, only while the panel is open)
- Traffic since start, today, this month and in total, stored locally
- New traffic statistics window: day, week, month, year or all time, a custom range by dragging over the chart, filters by adapter and direction, bars, line or table, monthly overview, records, split by adapter and CSV export
- Optional data cap warning: monthly limit and reset day of your choice, notice at 80 and 100 %
- CPU and GPU panels with a table Now · Avg · Min · Max since start for load, temperature, power and more
- Memory modules under Sensors: slot and channel, maker, active timings (CL, tRCD, tRP, tRAS, command rate), JEDEC standard values and temperature
- All detail panels regrouped and only as tall as their content
- Disk panel named by drive letter, the model is in the tooltip
- Two-line widgets in the taskbar have the same, calmer line spacing everywhere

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

- First own version, built on windows-stats 0.1.8 by husodrn46
- New sensors panel: CPU, GPU, motherboard, memory modules and drives in groups, each value with its average and peak since start
- LibreHardwareMonitor can be updated in the settings: only on a click, with SHA-512 check, self-test and automatic rollback
- Leaner: update check, AI features and the About window are removed, German and English only
- New option "Run as administrator" for all sensors; it then starts with Windows through Task Scheduler, without a prompt; it warns first when it sits in a folder the account can write to
- New defaults: widgets on the left with temperature, CPU, GPU, memory, disk and network, purple accent, larger text and bars, advanced sensors on
- New program icon and own version information
- Notifications wait while a full-screen game, a presentation or Focus is on
- Started with administrator rights through Task Scheduler, the sensor helper delivers CPU temperature, power and motherboard values; the hints now explain this correctly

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

