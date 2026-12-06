# Real application screenshots

Capture on a Windows 10/11 machine. Linux cross-compilation cannot provide genuine taskbar or hardware screenshots. No screenshot placeholders are presented as application output.

Build the current source using the README instructions. For each capture use a new, absolute scratch directory under `.devtmp`; set `WINDOWS_STATS_HOME` to that exact path and `WINDOWS_STATS_DEBUG_DUMP` to an existing output directory. Never point either variable at the normal `%APPDATA%\WindowsStats` directory. Start only this test build; never close the user's installed copy.

`WINDOWS_STATS_DEBUG_POPUP=cpu|gpu|mem|disk|net|battery|sensors` opens the corresponding visible widget after the fourth collector sample when both scratch-home and dump variables are present; `traffic` opens the traffic statistics window instead, `toast` shows a sample notification (`toast.bmp`). Enable the desired widget in the scratch settings first. Wait for the detail data to arrive before choosing a dump. Dumps overwrite on redraw:

- `strip.bmp`: application strip only.
- `popup-<kind>.bmp`: application's own popup canvas only.
- `WINDOWS_STATS_DEBUG_BATTERY=charging|discharging` (only with the scratch home and dump variables) invents battery readings for machines without a battery; label such images as sample data.
- `traffic.bmp`: the traffic statistics window. It reads `traffic.csv` in the scratch home; for a published image fill it with made-up sample data and say so in the caption, never real usage.
- `settings-<n>.bmp`: settings page, selected with `WINDOWS_STATS_SETTINGS_PAGE=<0..6>` and `--settings`. `WINDOWS_STATS_SETTINGS_H=<DIP>` makes the window that tall so a long page fits on one image; `WINDOWS_STATS_SETTINGS_EDIT=cpu|gpu` shows that name field being edited, `WINDOWS_STATS_SETTINGS_PICKER=accent|cpu|text|rx` opens the colour picker of that row (all only with the dump variable).
- `WINDOWS_STATS_POPUP_EDIT=1` (with the dump variable) opens the detail window in its "Customise" mode: a check box on every part, hidden parts (`hidden_items` in the scratch configuration) faded.

Use `popup_opacity = "solid"` in the scratch configuration for a self-contained panel image. Do not enable elevated sensors or install drivers for a capture without the user's permission. Unsupported sensors must remain unavailable; do not invent readings.

Example in a dedicated PowerShell session (run from the repository root):

```powershell
$env:WINDOWS_STATS_HOME = Join-Path $PWD '.devtmp\capture-cpu-home'
$env:WINDOWS_STATS_DEBUG_DUMP = Join-Path $PWD '.devtmp\capture-cpu-dump'
New-Item -ItemType Directory -Force $env:WINDOWS_STATS_HOME, $env:WINDOWS_STATS_DEBUG_DUMP | Out-Null
$env:WINDOWS_STATS_DEBUG_POPUP = 'cpu'
Start-Process .\target\release\WindowsStats.exe
# Wait for readings and inspect the BMP before conversion.
# Close ONLY this isolated instance with the same exact scratch home:
.\target\release\WindowsStats.exe --quit
python -I tools/bmp32topng.py .devtmp/capture-cpu-dump/popup-cpu.bmp .devtmp/popup-cpu.png
```

Review even canvas-only dumps: panels can contain process names, network IP/MAC addresses, Wi-Fi names, hostnames and hardware identifiers. Do not publish those details without review. Prefer disabling relevant optional rows in the scratch configuration; otherwise redact the image and label it as redacted.

After review, copy the PNGs to `docs/images/de/` (German interface, for README.md) and `docs/images/en/` (English, for README.en.md): `banner.png` (README title image, built from `popup-cpu.png`, `popup-disk.png` and `strip.png`), `strip.png`, `popup-cpu.png`, `popup-mem.png`, `popup-net.png`, `popup-disk.png`, `popup-gpu.png`, `popup-sensors.png`, `popup-battery-charging.png`, `popup-battery-discharging.png`, `traffic.png`, `popup-customize.png` (sensors panel in the "Customise" mode), `settings-colors.png` and `settings-0.png` through `settings-5.png`. The configuration key `language = "de"` or `"en"` in the scratch configuration picks the language.

The social preview should be a 1280×640 PNG made from these approved captures and the title “Windows Stats”. With Pillow available (`python -m pip install Pillow` in your development Python environment), run:

```text
python tools/make-social-preview.py docs/images .devtmp/social-preview.png
```

The composer requires real `strip.png`, `popup-cpu.png`, `popup-net.png` and `settings-0.png` files; it stops if any are missing. Review the result and upload it manually using the repository's **Settings → Social preview**. Do not use an invented interface or synthetic hardware data.
