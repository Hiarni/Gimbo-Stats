# Real application screenshots

Capture on a Windows 10/11 machine. Linux cross-compilation cannot provide genuine taskbar or hardware screenshots. No screenshot placeholders are presented as application output.

Build the current source using the README instructions. For each capture use a new, absolute scratch directory under `.devtmp`; set `GIMBO_STATS_HOME` to that exact path and `GIMBO_STATS_DEBUG_DUMP` to an existing output directory. Never point either variable at the normal `%APPDATA%\GimboStats` directory. Start only this test build; never close the user's installed copy.

`GIMBO_STATS_DEBUG_POPUP=cpu|gpu|mem|disk|net|battery|sensors` opens the corresponding visible widget after the fourth collector sample when both scratch-home and dump variables are present; `traffic`, `temps` and `drives` open the traffic statistics, temperature history and drives windows instead, `toast` and `toast-drive` show a sample notification (`toast.bmp`). Enable the desired widget in the scratch settings first. Wait for the detail data to arrive before choosing a dump. Dumps overwrite on redraw:

- `strip.bmp`: application strip only.
- `popup-<kind>.bmp`: application's own popup canvas only.
- `GIMBO_STATS_DEBUG_BATTERY=charging|discharging` (only with the scratch home and dump variables) invents battery readings for machines without a battery; label such images as sample data.
- `traffic.bmp`: the traffic statistics window. It reads `traffic.csv` in the scratch home; for a published image fill it with made-up sample data and say so in the caption, never real usage.
- `temps.bmp`: the temperature history window, read from `temperatures.csv` in the scratch home; `GIMBO_STATS_TEMPS_TAB=week|month|year` picks the period (default: day). Made-up sample data as above.
- `drives.bmp`: the drives window. `GIMBO_STATS_DEBUG_SMART=1` (only with the scratch home and dump variables) invents SMART values; label such images as sample data.
- `settings-<n>.bmp`: settings page, selected with `GIMBO_STATS_SETTINGS_PAGE=<0..8>` and `--settings`. `GIMBO_STATS_SETTINGS_H=<DIP>` makes the window that tall so a long page fits on one image; `GIMBO_STATS_SETTINGS_EDIT=cpu|gpu` shows that name field being edited, `GIMBO_STATS_SETTINGS_PICKER=accent|cpu|text|rx` opens the colour picker of that row (all only with the dump variable).
- `GIMBO_STATS_POPUP_EDIT=1` (with the dump variable) opens the detail window in its "Customise" mode: a check box on every part, hidden parts (`hidden_items` in the scratch configuration) faded.

Use `popup_opacity = "solid"` in the scratch configuration for a self-contained panel image. Do not enable elevated sensors or install drivers for a capture without the user's permission. Unsupported sensors must remain unavailable; do not invent readings.

Example in a dedicated PowerShell session (run from the repository root):

```powershell
$env:GIMBO_STATS_HOME = Join-Path $PWD '.devtmp\capture-cpu-home'
$env:GIMBO_STATS_DEBUG_DUMP = Join-Path $PWD '.devtmp\capture-cpu-dump'
New-Item -ItemType Directory -Force $env:GIMBO_STATS_HOME, $env:GIMBO_STATS_DEBUG_DUMP | Out-Null
$env:GIMBO_STATS_DEBUG_POPUP = 'cpu'
Start-Process .\target\release\GimboStats.exe
# Wait for readings and inspect the BMP before conversion.
# Close ONLY this isolated instance with the same exact scratch home:
.\target\release\GimboStats.exe --quit
python -I tools/bmp32topng.py .devtmp/capture-cpu-dump/popup-cpu.bmp .devtmp/popup-cpu.png
```

Review even canvas-only dumps: panels can contain process names, network IP/MAC addresses, Wi-Fi names, hostnames and hardware identifiers. Do not publish those details without review. Prefer disabling relevant optional rows in the scratch configuration; otherwise redact the image and label it as redacted.

After review, copy the PNGs to `docs/images/de/` (German interface, for README.md) and `docs/images/en/` (English, for README.en.md): `banner.png` (README title image, built from `popup-cpu.png`, `popup-disk.png` and `strip.png`), `strip.png`, `popup-cpu.png`, `popup-mem.png`, `popup-net.png`, `popup-disk.png`, `popup-gpu.png`, `popup-sensors.png`, `popup-battery-charging.png`, `popup-battery-discharging.png`, `traffic.png`, `temps.png`, `drives.png`, `popup-customize.png` (sensors panel in the "Customise" mode), `menu.png` (right-click menu with the open "Pause alerts" submenu), `toast.png` (sample drive health alert), and `settings-0.png` through `settings-8.png`. The configuration key `language = "de"` or `"en"` in the scratch configuration picks the language.

The social preview should be a 1280×640 PNG made from these approved captures and the title “Gimbo Stats”. With Pillow available (`python -m pip install Pillow` in your development Python environment), run:

```text
python tools/make-social-preview.py docs/images .devtmp/social-preview.png
```

The composer requires real `strip.png`, `popup-cpu.png`, `popup-net.png` and `settings-0.png` files; it stops if any are missing. Review the result and upload it manually using the repository's **Settings → Social preview**. Do not use an invented interface or synthetic hardware data.
