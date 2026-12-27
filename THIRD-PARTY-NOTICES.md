# Third-party notices

Gimbo Stats uses or is inspired by the open-source work below; the licence terms of every
component are kept.

## 1. windows-stats and winstats (code base)

Gimbo Stats continues **windows-stats** by husodrn46, itself a fork of **winstats**. The taskbar
embedding, the collectors, the detail panels and the menu come from there and are used in modified
form.

- Projects: https://github.com/husodrn46/windows-stats, https://github.com/mgvs/winstats
- Author of winstats: Oleksandr Zhabotynskyi <alexlp@mgvs.org>
- Licence: MIT

```
MIT License

Copyright (c) 2026 Oleksandr Zhabotynskyi

Permission is hereby granted, free of charge, to any person obtaining a copy
of this software and associated documentation files (the "Software"), to deal
in the Software without restriction, including without limitation the rights
to use, copy, modify, merge, publish, distribute, sublicense, and/or sell
copies of the Software, and to permit persons to whom the Software is
furnished to do so, subject to the following conditions:

The above copyright notice and this permission notice shall be included in all
copies or substantial portions of the Software.

THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE
AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER
LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM,
OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE
SOFTWARE.
```

## 2. Stats (design inspiration only)

The visual language and module layout are inspired by the macOS app **Stats**. No source code of
Stats is used (Swift/macOS; Gimbo Stats is Rust/Win32).

- Project: https://github.com/exelban/stats
- Author: Serhiy Mytrovtsiy
- Licence: MIT, Copyright (c) 2019 Serhiy Mytrovtsiy

## 3. Rust libraries (linked into the executable)

| Crate | Version | Licence |
|---|---|---|
| serde, serde_core, serde_derive | 1.0.229 | MIT OR Apache-2.0 |
| toml | 0.9.12 | MIT OR Apache-2.0 |
| toml_datetime, toml_parser, toml_writer, serde_spanned | 0.7 / 1.1 | MIT OR Apache-2.0 |
| winnow | 0.7 / 1.0 | MIT |
| windows, windows-core, windows-result, windows-strings, windows-implement, windows-interface | 0.58 / 0.2 / 0.1 | MIT OR Apache-2.0 |
| windows-targets, windows_x86_64_gnu | 0.52.6 | MIT OR Apache-2.0 |
| Rust standard library (std) | 1.99.0 | MIT OR Apache-2.0 |

Used only while compiling: proc-macro2, quote, syn (MIT OR Apache-2.0), unicode-ident
((MIT OR Apache-2.0) AND Unicode-3.0).

Dual-licensed (MIT OR Apache-2.0) libraries are used under the MIT terms in this distribution. The
MIT licence text is above; the copyright holders of each library are listed in its repository.

## 4. MinGW-w64 runtime and libgcc

Gimbo Stats is built for the `x86_64-pc-windows-gnu` target. The MinGW-w64 start-up code (crt) and
parts of libgcc that come with the Rust toolchain are linked statically into the executable.

- mingw-w64 runtime: mostly public domain / ZPL 2.1 / MIT-style permissive licences
  (https://www.mingw-w64.org).
- libgcc: GPL-3.0 with the **GCC Runtime Library Exception 3.1**, which allows programs linked with
  libgcc to be distributed under any licence.

## 5. Build tools (not distributed)

- Rust toolchain (rustc, cargo), MIT OR Apache-2.0
- .NET SDK (for the sensor helper), MIT

## 6. Optional sensor helper (GimboStats.Sensors.exe)

Advanced sensors (on by default, can be switched off) are read by a separate process, `sensors\GimboStats.Sensors.exe`.
`GimboStats.exe` carries it and unpacks it at the first start: next to itself when installed, under
`%LOCALAPPDATA%\GimboStats` for a portable copy.
It uses the libraries below **unmodified**. The source code of the MPL-2.0 files, in the versions
listed, is available at the addresses given (MPL-2.0 §3.2). Gimbo Stats' own code is not covered
by the MPL; together with these libraries it forms a "Larger Work" (MPL-2.0 §3.3).

| Component | Version | Licence | Source |
|---|---|---|---|
| LibreHardwareMonitorLib | 0.9.6 | MPL-2.0 | https://github.com/LibreHardwareMonitor/LibreHardwareMonitor |
| DiskInfoToolkit | 1.1.2 | MPL-2.0 | https://github.com/Blacktempel/DiskInfoToolkit |
| BlackSharp.Core | 1.0.7 | MPL-2.0 | https://github.com/Blacktempel/BlackSharp |
| RAMSPDToolkit-NDD | 1.4.2 | MPL-2.0 | https://github.com/Blacktempel/RAMSPDToolkit |
| PawnIO.Modules (embedded in LibreHardwareMonitorLib.dll) | 0.2.x | LGPL-2.1 | https://github.com/namazso/PawnIO.Modules |
| HidSharp | 2.6.4 | Apache-2.0, Copyright 2010-2025 James F. Bellinger | https://www.zer7.com/software/hidsharp |
| System.Memory, System.Buffers, System.CodeDom, System.Numerics.Vectors, System.Runtime.CompilerServices.Unsafe, System.Security.AccessControl, System.Security.Principal.Windows, System.Threading.AccessControl | 4.x–10.x | MIT, .NET Foundation | https://github.com/dotnet/runtime |

The versions above are the ones shipped. After an update in Settings > Measuring and sensors the files in the
`sensors` folder can be newer releases of the same packages, under the same licences.

The licence texts are unpacked with it into the `licenses\` folder: `MPL-2.0.txt`, `LGPL-2.1.txt`,
`Apache-2.0-HidSharp.txt`, `MIT-dotnet.txt`.

**Driver:** the PawnIO kernel driver (GPL-2.0) is **not** distributed with Gimbo Stats and is never
installed by it. Users who want it install it themselves from https://pawnio.eu.

## 7. Windows components

The Segoe UI fonts, DirectWrite, PDH, DXGI and the other system APIs are part of Windows and are not
distributed with Gimbo Stats.
