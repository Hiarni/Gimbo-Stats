<div align="center">

<img src="https://cdn.jsdelivr.net/gh/twitter/twemoji@14.0.2/assets/svg/1f1e9-1f1ea.svg" width="18" alt="DE"> <b>Deutsch</b> &nbsp;·&nbsp; <img src="https://cdn.jsdelivr.net/gh/twitter/twemoji@14.0.2/assets/svg/1f1ec-1f1e7.svg" width="18" alt="GB"> <a href="README.en.md">English</a>

<img src="docs/images/de/banner.png" width="100%" alt="Gimbo Stats: schlanke Systemanzeige direkt in der Windows-Taskleiste. Rechts das CPU- und das Datenträger-Fenster über der Leiste">

**Systemanzeige direkt in der Windows-Taskleiste: CPU, GPU, RAM, Laufwerke, Netzwerk und Sensoren auf einen Blick.**

Leiste in der Taskleiste · Detailfenster mit Prozessen · Sensoren und SMART · Statistik zum Datenverkehr · Warnungen · signierte Updates

![Version](https://img.shields.io/github/v/release/Hiarni/Gimbo-Stats?label=Version&color=5b6cff)
![Windows](https://img.shields.io/badge/Windows-10%2F11-0078d4?logo=data:image/svg%2Bxml;base64,PHN2ZyB4bWxucz0naHR0cDovL3d3dy53My5vcmcvMjAwMC9zdmcnIHZpZXdCb3g9JzAgMCAyNCAyNCcgZmlsbD0nd2hpdGUnPjxwYXRoIGQ9J00zIDNoMThhMSAxIDAgMCAxIDEgMXYxMmExIDEgMCAwIDEtMSAxaC03djJoM3YySDd2LTJoM3YtMkgzYTEgMSAwIDAgMS0xLTFWNGExIDEgMCAwIDEgMS0xem0xIDJ2MTBoMTZWNXonLz48L3N2Zz4%3D&logoColor=white)
![Rust](https://img.shields.io/badge/Rust-Win32-ce422b?logo=rust&logoColor=white)
![Lizenz](https://img.shields.io/badge/Lizenz-MIT-f5a623)

[**Herunterladen**](../../releases/latest) · [**Alle Versionen**](../../releases) · [**Änderungen**](CHANGELOG.md)

<sub>Windows 10/11 (64 Bit) · Installer oder portable ZIP · ohne Konto und Telemetrie · Deutsch und Englisch</sub>

</div>

## Schnellstart

1. [Installer](../../releases/latest) `GimboStats-Setup-…-x64.exe` laden und starten. Er installiert für dein Konto, ohne Adminrechte (`--quiet` ohne Rückfragen). Portable: das ZIP entpacken und `GimboStats.exe` starten; mehr als diese eine Datei braucht es nicht (das Sensor-Hilfsprogramm legt sie unter `%LOCALAPPDATA%\GimboStats` ab).
2. Die Leiste erscheint in der Taskleiste. **Linksklick** auf ein Widget öffnet sein Detailfenster, **Doppelklick** den Task-Manager, **Rechtsklick** das Menü mit den Einstellungen, **Ziehen** sortiert die Widgets um.
3. Für CPU-Temperatur, Lüfter und SMART fragt Windows beim Start nach Adminrechten (**Als Administrator starten**, ab Werk an). Ein Nein lässt Gimbo Stats ohne sie laufen.

> SmartScreen-Warnung: *Weitere Informationen* → *Trotzdem ausführen*. Ob die Datei echt ist, zeigt die SHA-256-Prüfsumme in den Release-Notizen.

## Funktionen

| Bereich | Was es tut |
|---|---|
| **Taskleiste** | 17 Widgets für CPU, GPU, RAM, Laufwerke, Netzwerk, Akku und Temperatur, je nach Modul als Zahl, Verlauf, Ring oder Balken je Kern. Links oder rechts in der Taskleiste, auf Wunsch auf allen Bildschirmen. Schwebt darüber, wenn Windows das Einbetten nicht zulässt |
| **Detailfenster** | Ein Fenster je Modul mit Verlauf und Ø · Min. · Max. seit dem Start, per „Zurücksetzen“ neu gezählt. Jeder Teil lässt sich über „Anpassen“ ausblenden und per Ziehen oder Pfeil umordnen |
| **Programme** | Wer CPU, Arbeitsspeicher, GPU, Laufwerke oder Netzwerk am stärksten nutzt. Ein Klick auf ein Programm hält es fest und bietet „Prozess beenden“ |
| **CPU und GPU** | Last je Kern, Takt, Verbrauch und Temperatur; bei der Grafikkarte auch Hotspot, VRAM, jeder Lüfter und die Treiberversion |
| **Arbeitsspeicher** | Belegt, frei und zugesichert, dazu ein Diagramm, wohin der Speicher geht |
| **Netzwerk** | Raten, Schnittstellen, WLAN, interne und externe IP und Gateway, IP-Adressen per Klick kopiert. Auf Wunsch die Latenz zu Cloudflare oder Google |
| **Laufwerke** | Partitionen, Temperatur, Lesen/Schreiben und SMART. Ein eigenes Fenster zeigt Zustand, Lebensdauer und alle SMART-Werte samt Erklärung |
| **Sensoren** | Temperaturen, Takte, Lüfter, Spannungen und Leistung von CPU, GPU, Mainboard und Speichermodulen samt Timings |
| **Akku** | Ladestand mit Verlauf, Restlaufzeit, Lade- und Entladeleistung, Gesundheit, Verschleiß und Ladezyklen |
| **Temperaturverlauf** | CPU, GPU und Laufwerke nach Tag, Woche, Monat und Jahr mit Durchschnitt und Höchstwert, zu öffnen per Rechtsklick oder im Sensoren-Fenster. Schlafende Festplatten weckt er nicht, abschaltbar |
| **Datenverkehr** | Statistik nach Tag, Woche, Monat, Jahr und insgesamt als Balken, Linie oder Tabelle. Filter nach Adapter, Richtung und Zeitraum, Rekorde, CSV-Export, Warnung bei 80 und 100 % des Datenvolumens |
| **Aussehen** | Helles und dunkles Design, Schriftart, Textgrößen, Abstände, Transparenz, eigene Kurznamen für CPU und GPU. Farben je Modul und Wert mit Farbwähler |
| **Einstellungen** | Neun Seiten, jede mit einem Thema, dazu das Messintervall von 0,5 bis 5 Sekunden. Die Einstellungsdatei lässt sich sichern, wiederherstellen, zurücksetzen und von Hand bearbeiten |
| **Updates** | Einmal am Tag gesucht und von selbst installiert, sobald kein Fenster von Gimbo Stats und kein Vollbildprogramm offen ist; beides abschaltbar. Vorher wird die Signatur geprüft, der Changelog steht in den Einstellungen. LibreHardwareMonitor per Knopfdruck aktualisieren |

### Warnungen

Ab Werk sind alle aus. Einschalten und Grenzwerte einstellen geht unter **Einstellungen → Benachrichtigungen**.

- **Auslastung und Temperatur** von CPU, GPU, Arbeitsspeicher und Laufwerken. Bei hoher Auslastung nennt die Warnung auch das Programm, das am meisten braucht.
- **Zustand der Laufwerke:** Alle sechs Stunden liest Gimbo Stats die SMART-Werte und meldet Fehler oder eine niedrige Lebensdauer, bevor ein Laufwerk ausfällt (braucht Adminrechte).
- **Lüfter steht still:** meldet, wenn ein ausgewählter Lüfter stehen bleibt.
- **Außerdem:** wenig freier Speicherplatz, ein Programm mit wachsendem Speicher, Akku fast leer oder geladen, Mikrofon oder Kamera lange in Verwendung.
- **Letzte Warnungen:** Dieselbe Seite listet sie mit Zeit, Wert und Verursacher.
- **Pausieren** per Rechtsklick auf die Leiste: eine Stunde, vier Stunden oder bis 6 Uhr früh.
- **Als eigene Karte oder über Windows**, dann auch im Benachrichtigungscenter. Bei Vollbild warten sie; bei „Nicht stören“ legt Windows sie still ab oder sie warten auf der eigenen Karte.

## Was geht, was nicht

- **Voraussetzungen:** Windows 10 ab Version 1607 oder Windows 11, 64 Bit. Installer, Sensoren und Updates brauchen .NET Framework 4.8, das seit Windows 10 Version 1903 dabei ist.
- **CPU-Temperatur, Lüfter und Mainboard-Spannungen** brauchen Adminrechte und den Treiber [PawnIO](https://pawnio.eu), **SMART und das Netzwerk je Programm** nur Adminrechte. Gimbo Stats installiert nie selbst einen Treiber. Was die Hardware nicht liefert, bleibt leer.
- **Mit Adminrechten** startet Gimbo Stats bei der Anmeldung über die Aufgabe `GimboStats` ohne Nachfrage. Sicherer liegt es dann unter `C:\Program Files`, wo nur Administratoren etwas ändern dürfen. Liegt es woanders, warnt Gimbo Stats. Eine tragbare Kopie an einem Ort, den jeder ändern darf, startet nie mit Adminrechten.
- **Unter Windows 11** verdeckt die Leiste nie die Programmsymbole: Fehlt Platz, wechselt sie die Seite oder blendet hintere Widgets aus. Über Vollbildprogrammen blendet sie sich aus.
- **Auf allen Bildschirmen** nur, wenn Windows die Taskleiste dort zeigt. Widgets umordnen geht auf der Haupttaskleiste.
- **Kamera-Warnung:** Neuere Windows-11-Builds tragen die Kameranutzung nicht mehr ein. Dann steht bei der Regel „nicht gemessen“.
- **Entfernen** geht unter Windows-Einstellungen → Apps. Einstellungen und Statistik löscht es nur auf Nachfrage.
- **Von Windows Stats** (bis 2.3.5) übernimmt der erste Start Einstellungen, Statistik und Autostart.

## Darauf ist Verlass

- Gemessen wird in einem eigenen Thread: Die Leiste wartet nie darauf und kann den Explorer nicht blockieren. Startet der Explorer neu, hängt sie sich wieder ein.
- Ein hängendes Laufwerk oder ein hängender Sensor-Helfer hält die übrigen Werte nicht auf.
- Etwa 0,05 % der gesamten CPU und 43 MB Speicher (Ryzen 7 5700X, Fenster zu). Die CPU-Last weicht höchstens 2 Punkte vom Task-Manager ab.
- Ein Tippfehler in `config.toml` lässt die Einstellungen, wie sie sind. Vor jedem Wiederherstellen oder Zurücksetzen bleibt die bisherige Datei als `config-<Datum>-<Uhrzeit>.bak`.
- Updates werden nur mit gültiger Signatur des Gimbo-Schlüssels installiert ([CODE_SIGNING.md](CODE_SIGNING.md)).
- Kein Konto, keine Telemetrie, keine offenen Ports. Verbindet sich nur mit GitHub (Updates, einmal am Tag, abschaltbar), nuget.org (LibreHardwareMonitor-Update auf Knopfdruck) und Cloudflare `1.1.1.1` (externe IP, nur bei offenem Netzwerk-Fenster, abschaltbar). Die Latenzmessung (ab Werk aus) pingt nur die Adresse, die du auswählst. Statistik, Temperaturverlauf, Warnungen und Einstellungen bleiben in `%APPDATA%\GimboStats`.

## Screenshots

<sub>Testinstanz ohne Adminrechte; Prozessnamen, IP und MAC geschwärzt, Datenverkehr, Temperaturverlauf, SMART und Akku sind Beispieldaten.</sub>

**Leiste in der Taskleiste**

![Leiste mit GPU, CPU, Arbeitsspeicher, Datenträger und Netzwerk](docs/images/de/strip.png)

| CPU | Arbeitsspeicher |
|---|---|
| ![CPU-Fenster](docs/images/de/popup-cpu.png) | ![Arbeitsspeicher-Fenster](docs/images/de/popup-mem.png) |
| **Netzwerk** | **Datenträger** |
| ![Netzwerk-Fenster](docs/images/de/popup-net.png) | ![Datenträger-Fenster](docs/images/de/popup-disk.png) |
| **GPU** | **Sensoren** |
| ![GPU-Fenster](docs/images/de/popup-gpu.png) | ![Sensoren-Fenster](docs/images/de/popup-sensors.png) |
| **Akku beim Laden** | **Akku im Akkubetrieb** |
| ![Akku-Fenster beim Laden](docs/images/de/popup-battery-charging.png) | ![Akku-Fenster im Akkubetrieb](docs/images/de/popup-battery-discharging.png) |
| **Anpassen** | **Rechtsklickmenü und Warnung** |
| ![Sensoren-Fenster beim Anpassen](docs/images/de/popup-customize.png) | ![Rechtsklickmenü mit „Warnungen pausieren“](docs/images/de/menu.png)<br><br>![Warnung zum Zustand eines Laufwerks](docs/images/de/toast.png) |

**Statistik zum Datenverkehr**

![Statistikfenster für den Datenverkehr](docs/images/de/traffic.png)

**Temperaturverlauf**

![Fenster Temperaturverlauf mit CPU, GPU und Laufwerken](docs/images/de/temps.png)

**Laufwerke mit SMART-Werten**

![Fenster Laufwerke mit Zustand, Partitionen und SMART-Tabelle](docs/images/de/drives.png)

**Einstellungen**

![Allgemeine Einstellungen](docs/images/de/settings-0.png)

<details>
<summary>Weitere Einstellungsseiten</summary>

![Taskleiste](docs/images/de/settings-1.png)
![Widgets](docs/images/de/settings-2.png)
![Detailfenster](docs/images/de/settings-3.png)
![Darstellung](docs/images/de/settings-4.png)
![Farben mit offenem Farbwähler](docs/images/de/settings-5.png)
![Messung und Sensoren](docs/images/de/settings-6.png)
![Benachrichtigungen](docs/images/de/settings-7.png)
![Updates und Info](docs/images/de/settings-8.png)

</details>

<p align="center"><img src="docs/banner.png" width="760" alt="Gimbo Stats"></p>

## Lizenz

[MIT](LICENSE), ohne Gewähr. Weitergeführt von [windows-stats](https://github.com/husodrn46/windows-stats) und [winstats](https://github.com/mgvs/winstats) (beide MIT). Mitgeliefert werden LibreHardwareMonitor (MPL-2.0) und weitere Komponenten, siehe [THIRD-PARTY-NOTICES.md](THIRD-PARTY-NOTICES.md); ein per Knopf geladenes LibreHardwareMonitor-Update steht unter dessen Bedingungen. Nur auf eigenen PCs oder mit Erlaubnis verwenden.

## Bauen

Rust 1.99 (GNU) und für den Sensor-Helfer das .NET SDK 8 oder neuer:

```powershell
powershell -ExecutionPolicy Bypass -File scripts\build.ps1 -Test
```

ZIP und Installer liegen danach in `dist\`.
