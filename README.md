<div align="center">

<img src="https://cdn.jsdelivr.net/gh/twitter/twemoji@14.0.2/assets/svg/1f1e9-1f1ea.svg" width="18" alt="DE"> <b>Deutsch</b> &nbsp;·&nbsp; <img src="https://cdn.jsdelivr.net/gh/twitter/twemoji@14.0.2/assets/svg/1f1ec-1f1e7.svg" width="18" alt="GB"> <a href="README.en.md">English</a>

<img src="docs/images/de/banner.png" width="100%" alt="Gimbo Stats: schlanke Systemanzeige direkt in der Windows-Taskleiste. Für Windows 10 und 11, kostenlos, ohne Telemetrie und Konto. Rechts das CPU- und das Datenträger-Fenster über der Leiste">

[Download](../../releases/latest) · [Installation](#installation) · [Funktionen](#funktionen) · [Sensoren](#sensoren) · [Datenschutz](#datenschutz-und-sicherheit) · [Änderungen](CHANGELOG.md)

</div>

## Funktionen

- **Eine Leiste in der Taskleiste**: CPU (ein Balken je Kern, P-/E-Kerne getrennt, Verlauf), GPU,
  RAM, Datenträger, Netzwerk, Akku und Temperatur, dazu Ringanzeigen für CPU, RAM und GPU. Lässt
  Windows das Einbetten nicht zu, schwebt die Leiste an derselben Stelle über der Taskleiste.
- **Ein Klick auf ein Widget öffnet ein Detailfenster**, in Gruppen gegliedert und nur so hoch wie
  sein Inhalt (reicht der Bildschirm nicht, lässt es sich scrollen): Verläufe, Prozesse mit der höchsten Last, Kerne und Takte, CPU und GPU mit einer
  Tabelle Aktuell · Ø · Min. · Max. seit dem Start (Last, Temperatur, Verbrauch, Takte; „Zurücksetzen“ darunter beginnt sie neu, auch im Sensoren-Fenster), Netzwerkadapter (WLAN, IP, MAC, aktueller Durchsatz
  und Verbindungsgeschwindigkeit), Akku.
- **Akku**: Ladestand mit Verlauf der letzten 3 Stunden, beim Laden die Zeit bis voll, im
  Akkubetrieb die Restlaufzeit, jeweils mit Uhrzeit. Lade- und Entladeleistung (Aktuell · Ø · Min. ·
  Max.), Spannung, Energiesparmodus, „Seit dem Ausstecken“ (Laufzeit, verbraucht, Ø-Verbrauch, wie
  lange ein voller Akku reicht). Zustand: Gesundheit, Verschleiß, Kapazität jetzt und neu,
  Ladezyklen, dazu Hersteller, Herstellungsdatum und Temperatur, soweit der Akku sie meldet.
- **Netzwerk**: interne IP und Gateway, die externe IP auf Wunsch (siehe
  [Datenschutz](#datenschutz-und-sicherheit)), Datenverkehr seit dem Start, heute, diesen Monat und
  insgesamt, dazu die Programme, die gerade am meisten empfangen und senden (mit Administratorrechten).
- **Statistik zum Datenverkehr** („Statistik öffnen“ im Netzwerk-Fenster): Tag, Woche, Monat, Jahr
  oder gesamt, eigener Zeitraum per Ziehen im Diagramm, Filter nach Adapter und Richtung, Balken,
  Linie oder Tabelle, Monatsübersicht, Rekorde (Höchstraten auch in Mbit/s), Verteilung nach Adapter und CSV-Export. Optional
  warnt Gimbo Stats bei 80 und 100 % eines monatlichen Datenvolumens (Grenze und Stichtag frei
  wählbar, ab Werk aus).
- **Datenträger mit SMART**: im Detailfenster eine Tabelle mit einer Zeile je Laufwerk (bei nur einem
  eine Karte): Partitionen mit freiem Platz (auch über mehrere Laufwerke verteilte), Temperatur,
  Lesen/Schreiben und SMART mit Zustand in Prozent (Lebensdauer, bei „Vorsicht“ oder „Schlecht“ abzüglich
  auffälliger Sektoren) und Betrieb. Welche Laufwerke es zeigt und wie
  viele, bevor sich der Rest aufklappen lässt, stellen Sie unter Einstellungen > Detailfenster ein;
  Laufwerke mit Warnung stehen immer oben. **Details** zeigt das Fenster „Laufwerke“: Zustand, Lebensdauer,
  Temperatur mit Grenzen, Betriebsstunden, gelesene und geschriebene Daten, Partitionen und alle
  SMART-Werte als Tabelle (etwa neu zugewiesene, schwebende und nicht korrigierbare Sektoren,
  Verschleiß, Reserve), jeder mit Erklärung beim Darüberfahren; auffällige Werte orange, kritische
  rot. SMART braucht Administratorrechte.
- **Farben mit Bedeutung**: Werte einheitlich, Farbe nur, wo sie etwas sagt (Lesen/Schreiben,
  Empfangen/Gesendet, Zustand). Warnungen zweistufig, erst orange, dann rot: Temperaturen,
  Auslastung, fast volle Laufwerke, Akkustand, SMART.
- **Sensoren-Fenster**: CPU, GPU, Mainboard, Speichermodule und Laufwerke in Gruppen, jeder Wert mit
  Durchschnitt und Höchstwert seit dem Start (Temperaturen, Takte, Lüfter, Spannungen, Leistung).
  Speichermodule mit Steckplatz und Kanal, Hersteller, aktiven Timings (CL-tRCD-tRP-tRAS, Command
  Rate), JEDEC-Standardwerten und Temperatur.
- **Aussehen nach Wunsch**: die Textgröße getrennt für Taskleiste, Detailfenster, Statistikfenster
  und Benachrichtigungen, dazu Überschriften und kleine Texte für sich. Eigene Kurznamen wie
  „Ryzen 7“ oder „RTX 4070“ als Überschrift. Eigene Farben per Farbwähler (Farbfeld, Farbton,
  Hex-Code, zuletzt benutzte Farben) für die Akzentfarbe, jedes Modul, die Werte der Taskleiste,
  alle Messwerte in den Fenstern (feste Angaben wie Modell oder Größe bleiben neutral),
  Durchschnitt, Min. und Max. sowie Empfangen und Gesendet. Abstände in der Taskleiste zwischen den Anzeigen und am Rand per Schieberegler.
- **Detailfenster anpassen**: oben rechts auf „Anpassen“ klicken (erscheint, wenn die Maus über dem
  Fenster ist) und jeden Teil per Häkchen aus- oder wieder einblenden, vom ganzen Abschnitt bis zur
  einzelnen Zeile. Mit den Pfeilen daneben oder durch Ziehen mit der Maus ordnest du alles um,
  „Ursprüngliche Reihenfolge“ macht das wieder rückgängig.
- **Einstellungen** (Rechtsklick > Einstellungen…) auf neun Seiten mit Gruppen wie in den anderen
  Gimbo-Apps: Allgemein (Start, Sprache, Messung), Taskleiste (Platzierung, Widgets in der Leiste,
  Abstände), Widgets (Auswahl, Reihenfolge, Farben), Detailfenster, Darstellung (Design, Schrift,
  Textfarben), Sensoren, Benachrichtigungen, Datenschutz sowie Updates und Info.
- **Einstellungsdatei**: Unter Einstellungen > Updates und Info lässt sie sich öffnen, in eine Datei
  sichern, aus einer Sicherung wiederherstellen oder auf Werkseinstellungen zurücksetzen (die
  bisherige bleibt als `config-<Datum>-<Uhrzeit>.bak`). Was du in `config.toml` von Hand änderst, übernimmt Gimbo
  Stats beim Speichern sofort; eine Datei mit Tippfehler lässt die Einstellungen, wie sie sind, eine
  Benachrichtigung nennt die Stelle, und deine Fassung bleibt als `config.toml.bad` erhalten.
- **Benachrichtigungen**, z. B. „warnen, wenn die CPU-Last 60 Sekunden über 90 % liegt“. Werte, die
  das Gerät nicht messen kann, lösen nie eine Warnung aus. Eine CPU- oder Speicherwarnung nennt das
  Programm mit der höchsten Last; ein Klick öffnet das passende Fenster, wo es sich beenden lässt.
  Optional warnen Regeln, wenn ein Programm Mikrofon oder Kamera länger als eingestellt benutzt, wenn
  der Speicher eines Programms stundenlang wächst, wenn ein lokales Laufwerk fast voll ist und wenn
  der Akku beim Laden einen Stand erreicht (z. B. 80 %, um ihn zu schonen).
  Während ein Vollbildspiel oder eine Präsentation läuft oder „Nicht stören“ an ist, warten die
  Benachrichtigungen. Statt als eigene Karte kommen sie auf Wunsch über Windows und bleiben dann im
  Benachrichtigungscenter (Einstellungen > Benachrichtigungen; mit der installierten Kopie).
- **Updates**: Einstellungen > Updates und Info zeigt die Version; ein Klick sucht auf GitHub nach einer
  neuen, ein zweiter lädt sie, prüft sie gegen die SHA-256-Prüfsumme von GitHub, ersetzt die Dateien
  und startet neu. Installiert wird nur ein Release mit gültiger Gimbo-Signatur: Die Prüfsumme ist
  mit dem Gimbo-Schlüssel signiert, der nur auf dem PC des Entwicklers liegt. Ein übernommenes
  GitHub-Konto allein kann so kein falsches Update verteilen. Ab Werk sucht Gimbo Stats einmal am Tag selbst und installiert ein Update, sobald
  kein Fenster offen ist (beides abschaltbar). Ein gefundenes Update zeigt gleich, was neu ist, und
  unter „Änderungen“ steht der ganze Changelog aller Versionen zum Aufklappen, auch offline.
- **Fenster nach Inhalt**: Einstellungen, Statistik und Laufwerke merken sich die Größe, die Sie
  ihnen geben; beim ersten Öffnen richten sie sich nach dem Inhalt, höchstens 70 % der
  Bildschirmhöhe, der Rest scrollt mit einer schmalen Bildlaufleiste wie in Windows 11.
- **LibreHardwareMonitor-Update auf Knopfdruck**: Einstellungen > Sensoren zeigt die Version der
  Sensor-Bibliothek; ein Klick sucht nach einer neueren, ein zweiter installiert sie (Details unter
  [Sensoren](#sensoren)).
- **Deutsch und Englisch.** Die Anzeigesprache von Windows wird automatisch übernommen;
  Einstellungen > Allgemein ändert sie.

## Screenshots

Aufnahmen der Programmoberfläche aus einer isolierten Testinstanz ohne Administratorrechte (daher
ohne CPU-Temperatur), dunkles Design. Prozessnamen sowie IP- und MAC-Adressen sind geschwärzt,
die Zahlen zum Datenverkehr, die SMART-Werte und die Akkuwerte sind erfundene Beispieldaten (der Rechner hat keinen
Akku).

| CPU | Arbeitsspeicher |
|---|---|
| ![CPU-Fenster](docs/images/de/popup-cpu.png) | ![Arbeitsspeicher-Fenster](docs/images/de/popup-mem.png) |
| **Netzwerk** | **Datenträger** |
| ![Netzwerk-Fenster](docs/images/de/popup-net.png) | ![Datenträger-Fenster](docs/images/de/popup-disk.png) |
| **GPU** | **Sensoren** |
| ![GPU-Fenster](docs/images/de/popup-gpu.png) | ![Sensoren-Fenster](docs/images/de/popup-sensors.png) |
| **Akku beim Laden** | **Akku im Akkubetrieb** |
| ![Akku-Fenster beim Laden](docs/images/de/popup-battery-charging.png) | ![Akku-Fenster im Akkubetrieb](docs/images/de/popup-battery-discharging.png) |
| **Anpassen** (Häkchen entfernt = ausgeblendet) | |
| ![Sensoren-Fenster beim Anpassen](docs/images/de/popup-customize.png) | |

**Statistik zum Datenverkehr**

![Statistikfenster für den Datenverkehr](docs/images/de/traffic.png)

**Laufwerke mit SMART-Werten**

![Fenster Laufwerke mit Zustand, Partitionen und SMART-Tabelle](docs/images/de/drives.png)

**Einstellungen**

![Allgemeine Einstellungen](docs/images/de/settings-0.png)

<details>
<summary>Weitere Einstellungsseiten</summary>

**Taskleiste**

![Taskleiste mit Platzierung, Widgets in der Leiste und Abständen](docs/images/de/settings-1.png)

**Widgets**

![Widgets in der Taskleiste, verfügbare Widgets und Farben der Module](docs/images/de/settings-2.png)

**Detailfenster**

![Detailfenster mit Transparenz, Prozessliste, eigenen Namen, CPU und Laufwerken](docs/images/de/settings-3.png)

**Darstellung (mit offenem Farbwähler)**

![Darstellung mit Design, Akzentfarbe, Schrift und Textfarben](docs/images/de/settings-4.png)

**Sensoren**

![Sensoren mit LibreHardwareMonitor-Update](docs/images/de/settings-5.png)

**Benachrichtigungen**

![Benachrichtigungen mit Windows-Benachrichtigungen und Regeln](docs/images/de/settings-6.png)

**Datenschutz**

![Datenschutz](docs/images/de/settings-7.png)

**Updates und Info**

![Updates und Info mit Update, Einstellungsdatei (sichern, wiederherstellen, zurücksetzen), Ordner und Lizenzen](docs/images/de/settings-8.png)

</details>

Wie die Bilder entstehen, steht in der [Anleitung für Screenshots](docs/screenshots.md) (Englisch).

## Installation

**Mit dem Installer (empfohlen, ohne Administratorrechte):**

1. `GimboStats-Setup-<version>-x64.exe` unter [Releases](../../releases/latest) herunterladen und starten.
2. Das Programm wird für dein Benutzerkonto nach `%LOCALAPPDATA%\Programs\Gimbo Stats` installiert,
   ins Startmenü und unter Einstellungen > Apps eingetragen und auf Wunsch mit Windows gestartet.
   `GimboStats-Setup-<version>-x64.exe --quiet` installiert ohne Rückfragen (für Skripte).
3. **Deinstallieren:** Einstellungen > Apps > Gimbo Stats > Deinstallieren. Die Taskleiste bleibt,
   wie sie war; gefragt wird, ob auch die Einstellungen gelöscht werden sollen.

**Portable (ohne Installation):** `GimboStats-<version>-x64.zip` herunterladen, entpacken und `GimboStats.exe`
direkt aus dem Ordner starten, etwa von einem USB-Stick. Aus dem entpackten Ordner installiert `Install.cmd`
genauso wie der Installer.

**Umstieg von Windows Stats:** Gimbo Stats hieß bis Version 2.3.5 *Windows Stats* und gehört seit 3.0.0
zur Gimbo-Familie. Der erste Start übernimmt alles: Eine laufende alte Version wird beendet, die Einstellungen
und die Statistik ziehen von `%APPDATA%\WindowsStats` nach `%APPDATA%\GimboStats` um, und der Autostart (auch die
Aufgabe der Option „Als Administrator starten“) zeigt danach auf Gimbo Stats. Wurde das ZIP über einen alten Ordner
entpackt, entfernt Gimbo Stats dort `WindowsStats.exe` und das alte Sensor-Hilfsprogramm; `Install.cmd` ersetzt
auch eine alte Installation samt Startmenü-Eintrag. Ein selbst angelegter Ordner wie `C:\Program Files\Windows Stats`
behält seinen Namen. Von einem installierten Windows Stats 2.x aus einfach den Installer von Gimbo Stats starten:
Er ersetzt die alte Installation, danach zieht der erste Start wie beschrieben um.

**Mit Administratorrechten (alle Sensoren):** CPU-Temperatur, Leistung, Lüfter und
Mainboard-Spannungen brauchen den Treiber [PawnIO](https://pawnio.eu) und ein mit
Administratorrechten laufendes Gimbo Stats. Dafür ist unter Einstellungen > Allgemein **Als
Administrator starten** ab Werk an: Windows fragt beim Start nach, dann läuft Gimbo Stats mit
Administratorrechten. Wer das nicht will, schaltet die Option dort aus.

- Ist **Mit Windows starten** an, startet es über eine Aufgabe in der Aufgabenplanung
  (`GimboStats`, bei der Anmeldung, höchste Rechte), damit beim Anmelden keine Nachfrage kommt; der
  normale Autostart-Eintrag entfällt dann.
- Ein normaler Start (Startmenü, Doppelklick) fragt Windows jedes Mal nach den Rechten. Ein Nein
  lässt Gimbo Stats ohne Administratorrechte laufen.
- Ausschalten stellt den normalen Autostart wieder her; die Rechte gelten noch bis zum nächsten Start.
- Dein Konto braucht Administratorrechte.

**Sicherheit:** Eine Kopie, die mit Administratorrechten startet, gehört in einen Ordner, den nur
Administratoren ändern dürfen. Liegt sie in deinem Benutzerprofil (wie nach `Install.cmd`), könnte ein
Programm, das unter deinem Konto läuft, die Datei austauschen; sie liefe beim nächsten Anmelden mit
Administratorrechten. Gimbo Stats warnt beim Einschalten, wenn es in so einem Ordner liegt. Sicherer: in einer PowerShell **als Administrator** im entpackten Ordner nach
`C:\Program Files\Gimbo Stats` kopieren, von dort starten und die Option einschalten:

```powershell
$dir = 'C:\Program Files\Gimbo Stats'
New-Item -ItemType Directory -Force $dir | Out-Null
Copy-Item -Recurse -Force .\* $dir
```

> Die exe hat kein Code-Signing-Zertifikat (Authenticode). Manche Virenscanner melden neue Programme ohne
> Zertifikat heuristisch; der Quellcode liegt hier, und du kannst es selbst bauen (siehe [Selbst bauen](#selbst-bauen)).

## Bedienung

- **Linksklick:** Detailfenster des Widgets. **Rechtsklick:** kurzes Menü mit *Einstellungen…*,
  *Widgets…*, *Datenstatistik…*, *Laufwerke…* und *Beenden*; liegt ein Update bereit, steht es dort
  auch zum Installieren. Alles Einstellbare ist im Einstellungsfenster.
- **Ziehen und Ablegen:** Widgets in der Leiste umsortieren.
- **Doppelklick:** Task-Manager.
- **Tastatur:** Laufwerk-, Statistik- und Einstellungsfenster blättern mit Bild auf/ab, Pos1, Ende und
  den Pfeiltasten; Esc schließt sie.
- Unter Windows 11 verdeckt die Leiste nie die Programmsymbole: Ist auf der gewählten Seite kein
  Platz, wechselt sie die Seite; reicht auch das nicht, werden die hinteren Widgets ausgeblendet, bis
  wieder Platz ist.

## Sensoren

| Wert | Quelle | Administratorrechte / Treiber |
|---|---|---|
| Datenträgertemperatur, SSD/HDD | Speicherabfragen von Windows | Nicht nötig |
| SMART (Zustand, Lebensdauer, alle Werte) | LibreHardwareMonitor-Hilfsprogramm | **Nötig** |
| Akku: Kapazität, Zyklen, Spannung, Herstellungsdatum | Akku-Treiber von Windows | Nicht nötig |
| GPU-Temperatur, Lüfter | Grafiktreiber (wie im Task-Manager) | Nicht nötig (dedizierte GPUs) |
| GPU-Takt, Spannung, Hotspot, Speicher | LibreHardwareMonitor-Hilfsprogramm | Nicht nötig |
| CPU-Temperatur, Leistung, Lüfter, Mainboard-Spannungen | LibreHardwareMonitor + PawnIO-Treiber | **Nötig** (siehe [Installation](#installation)) |
| Aktive Speicher-Timings | LibreHardwareMonitor + PawnIO-Treiber (Speichercontroller) | **Nötig**; JEDEC-Werte und Modultemperatur aus dem SPD-Chip |

Erweiterte Sensoren sind ab Werk an (abschaltbar unter **Einstellungen > Sensoren**). Dafür läuft ein
eigener Prozess, `sensors\GimboStats.Sensors.exe`, mit denselben Rechten wie Gimbo Stats (etwa 60 MB
Speicher) und endet zusammen mit ihm. Er liest nur, was gerade zu sehen ist: ständig CPU, die GPU
im Hintergrund nur alle paar Sekunden, Mainboard, Speichermodule, Laufwerke und SMART nur bei
offenem Fenster. Die Laufwerke werden nacheinander auf eigenen Threads gelesen: Ein schlafendes oder
hängendes hält CPU, GPU und die übrigen Werte nicht auf und zeigt „Keine Antwort“. Kommt die Sensor-Bibliothek mit einem Laufwerk
nicht zurecht, liest der Helfer dessen SMART-Werte direkt über Windows (SATA-Laufwerke); warum, steht
in `%APPDATA%\GimboStats\sensors.log`. Gimbo Stats **installiert nie einen Treiber**. Nicht
unterstützte Werte bleiben leer, statt erfundene Zahlen zu zeigen.

**LibreHardwareMonitor aktualisieren:** Einstellungen > Sensoren zeigt die installierte Version.
**Nach Updates suchen** fragt nuget.org nach der neuesten stabilen Version; gibt es eine, installiert
**Auf … aktualisieren** sie: Das Sensor-Hilfsprogramm wird angehalten, jedes Paket gegen die SHA-512-
Prüfsumme von nuget.org geprüft, die Dateien werden ersetzt, das Hilfsprogramm damit getestet und
wieder gestartet. Schlägt der Test fehl, kommen die bisherigen Dateien zurück. Für das Schreiben in
den Programmordner braucht es die Rechte, die der Ordner verlangt (bei `C:\Program Files` ein mit
Administratorrechten laufendes Gimbo Stats).

## Datenschutz und Sicherheit

- **Keine** Telemetrie. Keine offenen Netzwerkports, keine Internetverbindung nötig. Einmal am Tag
  fragt Gimbo Stats GitHub nach der neuesten Version (abschaltbar unter Einstellungen >
  Updates und Info); mitgeschickt wird nur, was jede Webanfrage enthält. **Nach Updates suchen** unter
  Einstellungen > Sensoren fragt nuget.org nach einer neueren LibreHardwareMonitor-Version.
- **Die externe IP ist ab Werk an** (abschaltbar unter Einstellungen > Datenschutz; ausgeschaltet
  schaltet sie erst ein Klick auf **Abrufen** im Netzwerk-Fenster wieder ein). Gimbo Stats fragt, nur solange das
  Netzwerk-Fenster offen ist und etwa alle 5 Minuten sowie nach einem Netzwechsel, `https://1.1.1.1/cdn-cgi/trace` von
  Cloudflare nach der Adresse; dabei sieht Cloudflare deine IP.
- Die Statistik zum Datenverkehr bleibt auf dem Gerät: empfangene und gesendete Bytes je Adapter und Tag (die letzten Wochen
  auch je Stunde) in
  `%APPDATA%\GimboStats\traffic.csv`, ohne Ziele oder Inhalte. Das Statistikfenster setzt sie
  ganz oder teilweise zurück.
- Das Netzwerk-Fenster bietet eine optionale Latenzmessung, ab Werk aus. Solange das Fenster offen
  ist, sendet sie ICMP-Echo-Anfragen nur an die Adresse, die du einträgst (ein Hostname braucht
  eventuell eine DNS-Abfrage). Sie weicht nie auf TCP aus und fragt keine DNS-Server oder Gateways ab.
- **Mikrofon- und Kamerawarnungen sind ab Werk aus.** Eingeschaltet schaut Gimbo Stats alle paar
  Sekunden, welche Programme einen Aufnahmekanal am Mikrofon offen haben, und liest die
  Nutzungseinträge, die Windows für seine eigene Datenschutzseite führt. Es hört nie mit: Kein Ton und
  kein Bild wird gelesen, aufgenommen, gespeichert oder gesendet.
- Fordert Administratorrechte nur an, wenn **Als Administrator starten** an ist (ab Werk an; ein Nein
  bei der Nachfrage von Windows lässt es ohne laufen; ausgeschaltet `asInvoker`);
  die eigenen Einstellungen nutzen nur Benutzerschlüssel (`HKCU`), dazu mit der Option die Aufgabe
  `GimboStats` in der Aufgabenplanung.
- Gemessen wird in einem eigenen Thread: Das in die Taskleiste eingebettete Fenster wartet nie darauf
  und kann den Explorer nicht blockieren. Startet der Explorer neu, hängt sich die Leiste von selbst
  wieder ein.
- Einstellungen liegen in `%APPDATA%\GimboStats\config.toml`, das Protokoll in `GimboStats.log`.
  Ein ungültiger Wert wird einzeln verworfen; der Rest der Datei bleibt erhalten. Änderungen von Hand
  übernimmt Gimbo Stats beim Speichern.

## Leistung

Gemessen mit Version 2.0.0 auf einem AMD Ryzen 7 5700X (16 logische Kerne) mit RTX 4070 SUPER unter
Windows 11, mit Administratorrechten, zehn Widgets (Temperatur, CPU, GPU, RAM, Datenträger,
Netzwerk), Aktualisierung jede Sekunde, alle Fenster zu, über je zwei Minuten:

| Prozess | CPU | Privater Speicher |
|---|---|---|
| `GimboStats.exe` | 0,6–0,8 % eines Kerns, etwa **0,05 % der gesamten CPU** | etwa 43 MB |
| `GimboStats.Sensors.exe` (erweiterte Sensoren) | etwa 0,4 % eines Kerns | etwa 55 MB |

Eine Messung aller Werte dauert etwa 1,8 ms. Der Sensor-Helfer liest seit 2.0.0 nur, was gerade zu
sehen ist (vorher etwa 1,3 % eines Kerns). Die CPU-Last weicht höchstens 2 Punkte vom Task-Manager
ab (`scripts\compare-taskmgr.ps1`, Details in [REPORT.md](REPORT.md), Englisch).

Animationen zeichnen die Leiste nach jedem Messwert ein paar Mal neu; sie lassen sich unter
Einstellungen > Darstellung abschalten und bleiben aus, solange Windows Animationseffekte
abgeschaltet hat.

## Selbst bauen

- Rust 1.99, `x86_64-pc-windows-gnu` (`rust-toolchain.toml`); eine projekteigene Toolchain in
  `.toolchain` wird genutzt, wenn vorhanden.
- .NET SDK 8 oder neuer, nur für das optionale Sensor-Hilfsprogramm (.NET Framework 4.8).

```powershell
powershell -ExecutionPolicy Bypass -File scripts\build.ps1 -Test
```

Ergebnis: `target\release\GimboStats.exe` und `dist\GimboStats-<version>-x64.zip` (Programm,
Sensor-Hilfsprogramm, Lizenzen, `Install.cmd`), dazu der Installer `dist\GimboStats-Setup-<version>-x64.exe`
(`helpers\setup`: trägt das ZIP in sich und installiert es mit `GimboStats.exe --install`). Icon, Versionsinfo
und Manifest bettet `build.rs` ein.

Auf GitHub baut und testet `.github/workflows/build.yml` jeden Push auf `main`. Steht in `Cargo.toml` eine neue Version und in
beiden Changelogs ein Abschnitt dazu, legt er das Release als Entwurf an (Tag `v<version>`, Paket, Text aus den Changelogs über
`scripts\release-notes.py`, dazu eine Tabelle der SHA-256-Prüfsummen). Veröffentlicht wird es erst, wenn es mit dem
Gimbo-Schlüssel signiert ist; dann ist es die neueste Version, auch bei einer Beta.

## Kommandozeile

```
GimboStats.exe                   starten
GimboStats.exe --settings        Einstellungen öffnen
GimboStats.exe --install         für dieses Konto installieren (--quiet: ohne Rückfragen, für Skripte)
GimboStats.exe --uninstall       deinstallieren (--quiet: ohne Rückfragen, Einstellungen bleiben)
GimboStats.exe --quit            laufende Instanz sauber beenden
GimboStats.exe --dump 10 1000    10 Messwerte als JSON-Zeilen ausgeben
GimboStats.exe --taskbar-items   Elemente der Taskleiste auflisten (Diagnose)
GimboStats.exe --version
```

## Tests

```powershell
cargo test --release                                                   # Unit-Tests
powershell -ExecutionPolicy Bypass -File scripts\compare-taskmgr.ps1   # Vergleich mit den Zählern von Windows
```

Taskleisten-Einbindung und echte Sensoren lassen sich nur auf Windows-10/11-Hardware prüfen.

## Fragen und bekannte Grenzen

**Warum warnen SmartScreen oder Virenscanner beim Download?** Die exe hat kein Code-Signing-Zertifikat. SmartScreen
kann vor einem unbekannten Herausgeber warnen, und Virenscanner melden neue Versionen manchmal
heuristisch. Lade nur von der Releases-Seite dieses Repos.

**Warum fehlt die CPU-Temperatur?** Sie braucht das Sensor-Hilfsprogramm, den PawnIO-Treiber und ein
mit Administratorrechten laufendes Gimbo Stats (siehe [Installation](#installation)). Was die
Hardware nicht liefert, bleibt leer.

**Kann die Leiste auf jedem Monitor erscheinen?** Ja, seit 3.0.2: Einstellungen > Taskleiste >
„Auf allen Taskleisten anzeigen“. Dafür muss in Windows „Taskleiste auf allen Bildschirmen anzeigen“ eingeschaltet
sein. Jede Leiste öffnet ihre Fenster auf ihrem Bildschirm; Widgets ziehen und anordnen geht auf der Haupttaskleiste.

**Warum schwebt die Leiste oder blendet Widgets aus?** Verweigert Windows das Einbetten, schwebt sie
an derselben Stelle. Unter Windows 11 wechselt sie eventuell die Seite oder blendet hintere Widgets
aus, um keine Programmsymbole zu verdecken. Über einer Vollbildanwendung blendet sie sich aus.

**Wo melde ich einen Fehler?** Als Issue mit Windows-Version/Build, Version von Gimbo Stats und den
Schritten zum Nachstellen. Private Angaben aus `%APPDATA%\GimboStats\GimboStats.log` vor dem
Anhängen entfernen.

## Code-Signatur

Die exe hat kein Code-Signing-Zertifikat (Authenticode). Jedes Release seit 3.5.1 trägt aber die Gimbo-Signatur:
Die SHA-256-Prüfsummen der Pakete sind mit dem Gimbo-Schlüssel signiert, und die Update-Funktion installiert nur
Pakete mit gültiger Signatur. Siehe [Richtlinie zu Code-Signatur und Datenschutz](CODE_SIGNING.md) (Englisch).

## Danke

Gimbo Stats baut auf der Arbeit anderer auf. Danke an:

- **[husodrn46](https://github.com/husodrn46)** für **[windows-stats](https://github.com/husodrn46/windows-stats)**
  (MIT), das Projekt, das hier weitergeführt wird.
- **[Oleksandr Zhabotynskyi](https://github.com/mgvs)** für **[winstats](https://github.com/mgvs/winstats)**
  (MIT): Einbettung in die Taskleiste, Messung, Detailfenster und Kontextmenü stammen ursprünglich daher.
- **[Serhiy Mytrovtsiy](https://github.com/exelban)** für **[Stats](https://github.com/exelban/stats)**
  (MIT), das Vorbild für Aussehen und Verhalten (ohne Code daraus).
- **Die Mitwirkenden an [LibreHardwareMonitor](https://github.com/LibreHardwareMonitor/LibreHardwareMonitor)**
  (MPL-2.0) für die Bibliothek hinter dem Sensor-Hilfsprogramm, und
  **[Blacktempel](https://github.com/Blacktempel)** für DiskInfoToolkit, RAMSPDToolkit und BlackSharp.
- **[namazso](https://github.com/namazso)** für **[PawnIO](https://pawnio.eu)** und PawnIO.Modules.
- **James F. Bellinger** für [HidSharp](https://www.zer7.com/software/hidsharp) (Apache-2.0).
- **Microsoft und die Mitwirkenden an [windows-rs](https://github.com/microsoft/windows-rs)**, die
  **.NET Foundation**, die Betreuer von **[serde](https://serde.rs) und [toml](https://github.com/toml-rs/toml)**
  und **das Rust-Projekt**.

<p align="center"><img src="docs/banner.png" width="760" alt="Gimbo Stats"></p>

## Lizenz

MIT. Details und die verwendeten Fremdkomponenten: [LICENSE](LICENSE),
[THIRD-PARTY-NOTICES.md](THIRD-PARTY-NOTICES.md), `licenses\`. Im Programm unter Einstellungen >
Updates und Info > Über Gimbo Stats.
