<div align="center">

<img src="https://cdn.jsdelivr.net/gh/twitter/twemoji@14.0.2/assets/svg/1f1e9-1f1ea.svg" width="18" alt="DE"> <b>Deutsch</b> &nbsp;·&nbsp; <img src="https://cdn.jsdelivr.net/gh/twitter/twemoji@14.0.2/assets/svg/1f1ec-1f1e7.svg" width="18" alt="GB"> <a href="CHANGELOG.en.md">English</a>

<img src="docs/icon.png" width="72" alt="Gimbo Stats">

# Änderungen

**Alle Neuerungen in Gimbo Stats, die neueste Version zuerst.**

[Download](../../releases/latest) · [README](README.md)

</div>

## 3.5.5

- **Achtzehnte Prüfung des ganzen Programms**: 20 Fehlerbehebungen, vor allem für die Administrator-Option, das Speichern der Einstellungen, den Datenverkehr beim Beenden und die schwebende Leiste

<details>
<summary><picture><img align="absmiddle" src="https://cdn.jsdelivr.net/gh/Hiarni/Gimbo-Stats@main/docs/badges/fix-de-20.svg" alt="20 Fehlerbehebungen – Liste anzeigen"></picture></summary>

<br>

| Bereich | Was jetzt besser ist |
|:--|:--|
| <picture><img src="https://img.shields.io/badge/Installation-0EA5E9?style=flat-square" alt="Installation"></picture> | Installieren und Deinstallieren lassen eine Anmeldeaufgabe für eine Kopie unter „Programme“ in Ruhe, statt sie auf die Kopie im Benutzerordner umzubiegen oder zu löschen |
| <picture><img src="https://img.shields.io/badge/Installation-0EA5E9?style=flat-square" alt="Installation"></picture> | Mit Administratorrechten vertraut Gimbo Stats nur noch Ordnern unter „Programme“, startet schtasks und den Editor aus dem Systemordner und legt die Aufgabendatei im Windows-Temp ab |
| <picture><img src="https://img.shields.io/badge/Installation-0EA5E9?style=flat-square" alt="Installation"></picture> | Mit Administratorrechten öffnen Links, Warnkarten und Textdateien über den normalen Explorer, also ohne Administratorrechte |
| <picture><img src="https://img.shields.io/badge/Updates-EF4444?style=flat-square" alt="Updates"></picture> | Der Build auf GitHub behält das Zugriffstoken nicht im ausgecheckten Repo |
| <picture><img src="https://img.shields.io/badge/Updates-EF4444?style=flat-square" alt="Updates"></picture> | Ohne .NET 4.8 bietet Windows nicht mehr bei jeder Update-Suche einen .NET-Download an |
| <picture><img src="https://img.shields.io/badge/Einstellungen-3B82F6?style=flat-square" alt="Einstellungen"></picture> | Eine von Hand geänderte config.toml, die noch nicht übernommen war, bleibt vor dem Speichern als config-Datum-Uhrzeit.bad erhalten; eine ältere config.toml.bad wird nicht mehr überschrieben |
| <picture><img src="https://img.shields.io/badge/Einstellungen-3B82F6?style=flat-square" alt="Einstellungen"></picture> | Wiederherstellen und Werkseinstellungen bewahren die bisherigen Einstellungen jedes Mal unter eigenem Namen auf (config-Datum-Uhrzeit.bak) |
| <picture><img src="https://img.shields.io/badge/Einstellungen-3B82F6?style=flat-square" alt="Einstellungen"></picture> | Die Werkseinstellungen lassen GPU- und Akku-Anzeigen weg, wenn der PC sie nicht liefern kann |
| <picture><img src="https://img.shields.io/badge/Sensoren-10B981?style=flat-square" alt="Sensoren"></picture> | Hängt der Sensor-Helfer, gelten seine letzten Werte nach spätestens 10 Sekunden nicht mehr als aktuell und lösen keine Warnungen aus |
| <picture><img src="https://img.shields.io/badge/Sensoren-10B981?style=flat-square" alt="Sensoren"></picture> | Die GPU-Temperatur kommt nicht mehr vom Grafikteil des Prozessors, wenn die Grafikkarte selbst keine meldet |
| <picture><img src="https://img.shields.io/badge/Laufwerke-14B8A6?style=flat-square" alt="Laufwerke"></picture> | Die Zeilen der Laufwerkstabelle springen nicht mehr unter der Maus; eine neue Warnung rückt trotzdem nach oben |
| <picture><img src="https://img.shields.io/badge/Datenverkehr-8B5CF6?style=flat-square" alt="Datenverkehr"></picture> | Die letzten Sekunden vor dem Beenden kommen noch in die Statistik |
| <picture><img src="https://img.shields.io/badge/Datenverkehr-8B5CF6?style=flat-square" alt="Datenverkehr"></picture> | Eine fehlgeschlagene Messung zählt die Bytes der vorigen nicht noch einmal |
| <picture><img src="https://img.shields.io/badge/Akku-22C55E?style=flat-square" alt="Akku"></picture> | Das Akku-Fenster hat jetzt auch „Zurücksetzen“, und der Knopf setzt den Entladeverbrauch mit neu an |
| <picture><img src="https://img.shields.io/badge/Detailfenster-EC4899?style=flat-square" alt="Detailfenster"></picture> | Nimmt die Taskleiste die Leiste nicht auf, erscheint sie im Modus „auto“ wieder schwebend, statt ganz zu fehlen |
| <picture><img src="https://img.shields.io/badge/Detailfenster-EC4899?style=flat-square" alt="Detailfenster"></picture> | Im Sensoren-Fenster gehört „Werte seit … Zurücksetzen“ nicht mehr zum letzten Kasten und verschwindet nicht mit ihm |
| <picture><img src="https://img.shields.io/badge/Detailfenster-EC4899?style=flat-square" alt="Detailfenster"></picture> | Ein Fenster wird nicht mehr breiter, sobald die Maus hineinkommt und „Anpassen“ erscheint |
| <picture><img src="https://img.shields.io/badge/Detailfenster-EC4899?style=flat-square" alt="Detailfenster"></picture> | Neben einer senkrechten Taskleiste bleibt ein breites Fenster auch auf schmalen Bildschirmen ganz sichtbar |
| <picture><img src="https://img.shields.io/badge/Kleinigkeiten-64748B?style=flat-square" alt="Kleinigkeiten"></picture> | Größen knapp unter 1 GB stehen als „1,00 GB“ statt „1024 MB“ |
| <picture><img src="https://img.shields.io/badge/Kleinigkeiten-64748B?style=flat-square" alt="Kleinigkeiten"></picture> | Aufgeräumt: ungenutzte Texte und ein toter Zweig entfernt, doppelte Helfer zusammengelegt |

</details>

## 3.5.4

- **Werte zurücksetzen**: Unter den Werten seit dem Start (Ø, Min. und Max. von Temperaturen, Takten und Verbrauch) steht in den Fenstern CPU, GPU und Sensoren jetzt „Zurücksetzen“. Ein Klick lässt sie ab sofort neu zählen, ohne Gimbo Stats neu zu starten.

## 3.5.3

- **Icon ohne G**: Programm, Installer, Startmenü, Windows-Benachrichtigungen und README zeigen das Gimbo-Stats-Icon jetzt ohne das kleine G, wie die übrigen Gimbo-Apps.

## 3.5.2

- **Changelog in den Einstellungen**: Unter Updates und Info steht jetzt der ganze Changelog zum Aufklappen, wie in Gimbo Wall: die eigene Version, darunter die früheren mit ihren Neuerungen und Fehlerbehebungen. Er steckt im Programm und ist auch offline lesbar.
- **Was ist neu beim Update**: Ein gefundenes Update zeigt gleich unter der Versionszeile seine Neuerungen und die Zahl der Fehlerbehebungen, ohne erst die Seite auf GitHub zu öffnen.

## 3.5.1

- **Signierte Updates**: Gimbo Stats installiert ein Update nur noch, wenn es mit dem Gimbo-Schlüssel signiert ist, der nur auf dem PC des Entwicklers liegt. Ein übernommenes GitHub-Konto allein kann so kein falsches Update an installierte Kopien verteilen. Ein Update ohne gültige Signatur meldet „keine gültige Gimbo-Signatur“ und bleibt liegen. Das Update auf 3.5.1 selbst läuft noch ohne diese Prüfung, weil 3.5.0 sie nicht kennt.

## 3.5.0

- **Vierte bis siebzehnte Prüfung des ganzen Programms**: 157 Fehlerbehebungen, vor allem für Sensor- und App-Updates, Installation, das Speichern der Einstellungen, die Taskleiste unter Windows 10, mehrere Monitore, Vollbildspiele, Werte nach dem Ruhezustand und die Prozesslisten
- **Tastatur in den großen Fenstern**: Laufwerk-, Statistik- und Einstellungsfenster blättern mit Bild auf/ab, Pos1, Ende und den Pfeiltasten und schließen mit Esc
- **Laufwerk- und Statistikfenster aus einem Guss**: beide teilen sich jetzt ihren Unterbau und verhalten sich bei Textgröße, Mausrad und Fenstergröße gleich; zusammen mit einem entfernten, ungenutzten Testwerkzeug rund 180 Zeilen weniger

<details>
<summary><picture><img align="absmiddle" src="https://cdn.jsdelivr.net/gh/Hiarni/Gimbo-Stats@main/docs/badges/fix-de-157.svg" alt="157 Fehlerbehebungen – Liste anzeigen"></picture></summary>

<br>

| Bereich | Was jetzt besser ist |
|:--|:--|
| <picture><img src="https://img.shields.io/badge/Updates-EF4444?style=flat-square" alt="Updates"></picture> | Ein Sensor-Update, dessen Aufräumen ein Virenscanner störte, kann beim nächsten Update die Sensor-Bibliothek nicht mehr löschen |
| <picture><img src="https://img.shields.io/badge/Updates-EF4444?style=flat-square" alt="Updates"></picture> | Der Probelauf nach einem Sensor-Update prüft auch das Öffnen der Laufwerke: eine neue Bibliothek, die dabei abstürzt, wird zurückgenommen |
| <picture><img src="https://img.shields.io/badge/Installation-0EA5E9?style=flat-square" alt="Installation"></picture> | Scheitert eine Installation oder ein Upgrade, startet die bisherige Version wieder, statt die Taskleiste leer zu lassen |
| <picture><img src="https://img.shields.io/badge/Einstellungen-3B82F6?style=flat-square" alt="Einstellungen"></picture> | Wiederherstellen und Werkseinstellungen werden auch gespeichert, wenn die alte Einstellungsdatei kaputt oder gesperrt war |
| <picture><img src="https://img.shields.io/badge/Netzwerk-14B8A6?style=flat-square" alt="Netzwerk"></picture> | Die externe IP zeigt nach einem Netzwerk- oder VPN-Wechsel nicht mehr die alte Adresse, wenn die neue nicht abgefragt werden kann |
| <picture><img src="https://img.shields.io/badge/Sensoren-10B981?style=flat-square" alt="Sensoren"></picture> | Zwei gleiche Laufwerke teilen sich den Absturzschutz nicht mehr: ein Absturz bei dem einen sperrt nicht auch das andere |
| <picture><img src="https://img.shields.io/badge/Sensoren-10B981?style=flat-square" alt="Sensoren"></picture> | Ein Absturz des Sensor-Helfers lange nach dem Öffnen der Laufwerke schaltet die Laufwerke nicht mehr für eine Woche ab |
| <picture><img src="https://img.shields.io/badge/Einstellungen-3B82F6?style=flat-square" alt="Einstellungen"></picture> | Tippen in den Textfeldern der Einstellungen schreibt die Datei nicht mehr bei jedem Zeichen, die Taskleiste stockt dabei nicht mehr |
| <picture><img src="https://img.shields.io/badge/Einstellungen-3B82F6?style=flat-square" alt="Einstellungen"></picture> | Kann die Einstellungsdatei gar nicht gespeichert werden (schreibgeschützt, Platte voll), wird es alle 30 Sekunden statt jede Sekunde neu versucht |
| <picture><img src="https://img.shields.io/badge/Installation-0EA5E9?style=flat-square" alt="Installation"></picture> | Deinstallieren mit „Einstellungen löschen“ lässt keinen Einstellungsordner mit Protokoll mehr zurück |
| <picture><img src="https://img.shields.io/badge/Laufwerke-0EA5E9?style=flat-square" alt="Laufwerke"></picture> | Das Laufwerk-Fenster folgt einer Änderung der Textgröße sofort und zeichnet nicht mehr bei jeder Mausbewegung neu |
| <picture><img src="https://img.shields.io/badge/Detailfenster-EC4899?style=flat-square" alt="Detailfenster"></picture> | Eine ausgeblendete Prozessliste kostet keine Rechenzeit mehr und öffnet keine Prozesse für Icons |
| <picture><img src="https://img.shields.io/badge/Laufwerke-0EA5E9?style=flat-square" alt="Laufwerke"></picture> | Beim Start wird kein Laufwerk mehr nach seiner Temperatur gefragt, wenn nichts sie anzeigt |
| <picture><img src="https://img.shields.io/badge/Einstellungen-3B82F6?style=flat-square" alt="Einstellungen"></picture> | Die Meldung bei einer fehlerhaften Handänderung sagt nicht mehr, es gälten die Standardeinstellungen, wenn die bisherigen bleiben |
| <picture><img src="https://img.shields.io/badge/Kleinigkeiten-64748B?style=flat-square" alt="Kleinigkeiten"></picture> | `--dump` meldet wieder SSD und Laufwerkstemperatur |
| <picture><img src="https://img.shields.io/badge/Taskleiste-F59E0B?style=flat-square" alt="Taskleiste"></picture> | Ein Vollbildspiel auf einem Monitor blendet die schwebende Leiste auf den anderen Monitoren nicht mehr aus |
| <picture><img src="https://img.shields.io/badge/Taskleiste-F59E0B?style=flat-square" alt="Taskleiste"></picture> | Mit automatisch ausgeblendeter Taskleiste gilt ein maximiertes Fenster nicht mehr als Vollbild, die schwebende Leiste bleibt da |
| <picture><img src="https://img.shields.io/badge/Taskleiste-F59E0B?style=flat-square" alt="Taskleiste"></picture> | Ein Widget, das man hinter das letzte sichtbare zieht, verschwindet nicht mehr, wenn nicht alle Widgets Platz haben |
| <picture><img src="https://img.shields.io/badge/Taskleiste-F59E0B?style=flat-square" alt="Taskleiste"></picture> | Windows 10: Taskleiste an einen anderen Rand gezogen oder andere Skalierung verformt die Programmliste nicht mehr |
| <picture><img src="https://img.shields.io/badge/Taskleiste-F59E0B?style=flat-square" alt="Taskleiste"></picture> | Windows 10: eine Änderung in den Einstellungen lässt die Programmliste der Taskleiste nicht mehr kurz aufspringen |
| <picture><img src="https://img.shields.io/badge/Kleinigkeiten-64748B?style=flat-square" alt="Kleinigkeiten"></picture> | Update- und Einstellungsmeldungen erscheinen nicht mehr über Vollbildspielen, sondern danach |
| <picture><img src="https://img.shields.io/badge/Einstellungen-3B82F6?style=flat-square" alt="Einstellungen"></picture> | Beim Abmelden oder Herunterfahren wird eine gerade getippte oder noch nicht gespeicherte Einstellung noch geschrieben |
| <picture><img src="https://img.shields.io/badge/Laufwerke-0EA5E9?style=flat-square" alt="Laufwerke"></picture> | Laufwerk- und Statistikfenster werden bei kleiner Textgröße nicht mehr schmaler als ihre Mindestgröße |
| <picture><img src="https://img.shields.io/badge/Sensoren-10B981?style=flat-square" alt="Sensoren"></picture> | Laufwerke, auf denen die Sensor-Bibliothek vor dem Update abgestürzt ist, bleiben auch nach dem Update geschützt |
| <picture><img src="https://img.shields.io/badge/Warnungen-E5A00D?style=flat-square" alt="Warnungen"></picture> | Nach dem Aufwachen kommt keine falsche Mikrofon-Warnung mehr, weil die Schlafzeit nicht mehr als Nutzung zählt |
| <picture><img src="https://img.shields.io/badge/Warnungen-E5A00D?style=flat-square" alt="Warnungen"></picture> | Ein Programm, das nach einem Absturz neu startet, gilt nicht mehr als Kamera-Nutzer seit dem Absturz |
| <picture><img src="https://img.shields.io/badge/Akku-22C55E?style=flat-square" alt="Akku"></picture> | Ein kurzer unklarer Akkuwert nach dem Aufwachen löscht den Akku-Verlauf und die Zeit am Akku nicht mehr |
| <picture><img src="https://img.shields.io/badge/Akku-22C55E?style=flat-square" alt="Akku"></picture> | Laufzeit, Verbrauch, Durchschnittsverbrauch und „voller Akku hält etwa“ zählen die Schlafzeit nicht mehr mit |
| <picture><img src="https://img.shields.io/badge/Detailfenster-EC4899?style=flat-square" alt="Detailfenster"></picture> | Die Standardgeschwindigkeit von DDR4- und DDR5-Modulen stimmt (2666 statt 2700, 7200 statt 7233) |
| <picture><img src="https://img.shields.io/badge/Netzwerk-14B8A6?style=flat-square" alt="Netzwerk"></picture> | Der Ping zu einem Namen (etwa fritz.box) fragt die Adresse bei jedem Öffnen neu ab und pingt nach einem Netzwechsel nicht mehr die alte |
| <picture><img src="https://img.shields.io/badge/Kleinigkeiten-64748B?style=flat-square" alt="Kleinigkeiten"></picture> | An Einheitsgrenzen steht „1 MB“ statt „1000 KB“ und „1,0 GB“ statt „1024 MB“ |
| <picture><img src="https://img.shields.io/badge/Datenverkehr-8B5CF6?style=flat-square" alt="Datenverkehr"></picture> | Der CSV-Export setzt Adapternamen in Anführungszeichen: Namen mit Anführungszeichen oder einem Minus am Anfang öffnen in Excel richtig |
| <picture><img src="https://img.shields.io/badge/Detailfenster-EC4899?style=flat-square" alt="Detailfenster"></picture> | Eine angeheftete Prozesszeile gilt für alle Prozesse ihres Namens; Zeilen mit mehreren Prozessen (etwa Browser) haben kein Beenden-Kreuz mehr, das nur einen davon beendet |
| <picture><img src="https://img.shields.io/badge/Detailfenster-EC4899?style=flat-square" alt="Detailfenster"></picture> | Die Prozessliste springt nicht mehr, wenn die Maus auf ihr liegt und gerade Prozesse enden |
| <picture><img src="https://img.shields.io/badge/Detailfenster-EC4899?style=flat-square" alt="Detailfenster"></picture> | Ausgeblendete oder verschobene Teile in Prozess-, Akku- und SMART-Abschnitten bleiben es auch auf Englisch und nach einem Sprachwechsel |
| <picture><img src="https://img.shields.io/badge/Detailfenster-EC4899?style=flat-square" alt="Detailfenster"></picture> | Im Anpassen-Modus ist unter „Ursprüngliche Reihenfolge“ keine Lücke mehr |
| <picture><img src="https://img.shields.io/badge/Netzwerk-14B8A6?style=flat-square" alt="Netzwerk"></picture> | Die externe IP bleibt ausgeblendet oder an ihrem Platz, wenn ihre Abfrage scheitert |
| <picture><img src="https://img.shields.io/badge/Laufwerke-0EA5E9?style=flat-square" alt="Laufwerke"></picture> | Eine aufwachende Festplatte zeigt beim Öffnen nicht mehr kurz „keine Antwort“, und ein Laufwerk ohne Antwort zeigt keine alten Betriebsstunden mehr |
| <picture><img src="https://img.shields.io/badge/Sensoren-10B981?style=flat-square" alt="Sensoren"></picture> | Später eingesteckte USB-Laufwerke bekommen Temperatur und SMART-Werte (der Sensor-Helfer startet dafür neu) |
| <picture><img src="https://img.shields.io/badge/Sensoren-10B981?style=flat-square" alt="Sensoren"></picture> | Ein Absturz des Sensor-Helfers wird keinem Laufwerk mehr angelastet, dessen letzter Lesevorgang lange zurückliegt |
| <picture><img src="https://img.shields.io/badge/Einstellungen-3B82F6?style=flat-square" alt="Einstellungen"></picture> | Das Einstellungsfenster wird nicht mehr so niedrig, dass die Navigation links abgeschnitten ist |
| <picture><img src="https://img.shields.io/badge/Einstellungen-3B82F6?style=flat-square" alt="Einstellungen"></picture> | Eine Farbe aus den zuletzt benutzten, danach angepasst, ersetzt die alte in der Liste nicht mehr |
| <picture><img src="https://img.shields.io/badge/Einstellungen-3B82F6?style=flat-square" alt="Einstellungen"></picture> | Eingefügter Text mit Zeilenumbrüchen bekommt keine doppelten Leerzeichen mehr, und AltGr-Buchstaben (etwa polnische) werden getippt statt als Kürzel genommen |
| <picture><img src="https://img.shields.io/badge/Einstellungen-3B82F6?style=flat-square" alt="Einstellungen"></picture> | Neue Einstellungen blenden keine Zeilen eines fremden Netzwerkadapters mehr aus |
| <picture><img src="https://img.shields.io/badge/Detailfenster-EC4899?style=flat-square" alt="Detailfenster"></picture> | Das CPU-Fenster zählt unter „Kerne“ und bei P- und E-Kernen Kerne statt Threads (8 statt 16 bei 8 Kernen mit 16 Threads) |
| <picture><img src="https://img.shields.io/badge/Detailfenster-EC4899?style=flat-square" alt="Detailfenster"></picture> | Bei sehr vielen Threads bleiben die Kern-Balken im Kasten, statt aus dem Fenster zu laufen |
| <picture><img src="https://img.shields.io/badge/Detailfenster-EC4899?style=flat-square" alt="Detailfenster"></picture> | Mit mehreren Grafikkarten zeigt das GPU-Fenster keine Werte einer anderen Karte mehr unter dem Namen der Hauptkarte |
| <picture><img src="https://img.shields.io/badge/Sensoren-10B981?style=flat-square" alt="Sensoren"></picture> | Die RAM-Timings stammen nicht mehr von einem leeren Speicherkanal (etwa bei einem einzelnen Riegel in B2) |
| <picture><img src="https://img.shields.io/badge/Einstellungen-3B82F6?style=flat-square" alt="Einstellungen"></picture> | Die Pfeile der Widget-Liste verschieben immer das Widget ihrer Zeile, auch nach einem Umsortieren auf der Leiste |
| <picture><img src="https://img.shields.io/badge/Einstellungen-3B82F6?style=flat-square" alt="Einstellungen"></picture> | Ein getippter Wert wird auch gespeichert, wenn man danach direkt auf die Leiste klickt |
| <picture><img src="https://img.shields.io/badge/Einstellungen-3B82F6?style=flat-square" alt="Einstellungen"></picture> | Während Windows nach Administratorrechten fragt, misst Gimbo Stats weiter und reagiert auf Abmelden und Herunterfahren |
| <picture><img src="https://img.shields.io/badge/Einstellungen-3B82F6?style=flat-square" alt="Einstellungen"></picture> | Die Mindestgröße der Einstellungen richtet sich nach dem Bildschirm, auf dem sie liegen, nicht nach dem Hauptbildschirm |
| <picture><img src="https://img.shields.io/badge/Laufwerke-0EA5E9?style=flat-square" alt="Laufwerke"></picture> | Einstellungen, Laufwerk- und Statistikfenster wachsen auf einem Bildschirm mit anderer Skalierung nicht mehr bei jedem Öffnen |
| <picture><img src="https://img.shields.io/badge/Taskleiste-F59E0B?style=flat-square" alt="Taskleiste"></picture> | Windows 10: Nach dem Wechsel von „Schwebend“ zurück auf „Automatisch“ bleibt die Programmliste der Taskleiste nicht mehr verkleinert, auch nicht nach dem Beenden |
| <picture><img src="https://img.shields.io/badge/Taskleiste-F59E0B?style=flat-square" alt="Taskleiste"></picture> | Windows 10: Eine lange Leiste auf einem kleinen Bildschirm zeigt nur so viele Widgets, wie Platz haben, statt Start zu überdecken und die Programmliste verschwinden zu lassen |
| <picture><img src="https://img.shields.io/badge/Taskleiste-F59E0B?style=flat-square" alt="Taskleiste"></picture> | Stürzt Explorer ab, verschwindet die schwebende Leiste, bis die Taskleiste zurück ist, statt eingefroren über allem zu stehen |
| <picture><img src="https://img.shields.io/badge/Taskleiste-F59E0B?style=flat-square" alt="Taskleiste"></picture> | Die schwebende Leiste folgt einer automatisch ausgeblendeten Taskleiste sofort statt bis zu 5 Sekunden später |
| <picture><img src="https://img.shields.io/badge/Taskleiste-F59E0B?style=flat-square" alt="Taskleiste"></picture> | Die schwebende Leiste wird nur noch neu platziert, wenn sie sich bewegt hat oder verdeckt ist, nicht bei jedem Zeichnen |
| <picture><img src="https://img.shields.io/badge/Updates-EF4444?style=flat-square" alt="Updates"></picture> | Ein Update in einem Ordner ohne Schreibrecht lädt das Paket nicht mehr jeden Tag herunter, bevor es scheitert |
| <picture><img src="https://img.shields.io/badge/Updates-EF4444?style=flat-square" alt="Updates"></picture> | Die tägliche Update-Prüfung läuft weiter, auch wenn die Uhr einmal in der Zukunft stand |
| <picture><img src="https://img.shields.io/badge/Updates-EF4444?style=flat-square" alt="Updates"></picture> | Nach einem Update oder dem Neustart mit Adminrechten wartet die neue Version bis zu einer Minute auf die alte, statt sich nach 15 Sekunden auch zu beenden |
| <picture><img src="https://img.shields.io/badge/Sensoren-10B981?style=flat-square" alt="Sensoren"></picture> | Ein Sensor-Update, das während seines Tests unterbrochen wurde (Abmelden, Herunterfahren), wird wieder angeboten und beim Installieren zuerst zurückgenommen |
| <picture><img src="https://img.shields.io/badge/Updates-EF4444?style=flat-square" alt="Updates"></picture> | Eine portable Kopie in Downloads oder auf dem Desktop lässt fremde Dateien daneben in Ruhe: keine gelöschten „.old“-Dateien beim Start, kein ersetztes README, LICENSE.txt oder Install.cmd beim Update |
| <picture><img src="https://img.shields.io/badge/Datenverkehr-8B5CF6?style=flat-square" alt="Datenverkehr"></picture> | Eine kurz falsch gehende Uhr verschiebt „gezählt seit“ nicht mehr dauerhaft und löscht keine Stundenwerte mehr |
| <picture><img src="https://img.shields.io/badge/Datenverkehr-8B5CF6?style=flat-square" alt="Datenverkehr"></picture> | Laufwerk- und Statistikfenster zeigen nach einem Ziehen bis außerhalb oder nach dem Schließen keine alte Hervorhebung mehr |
| <picture><img src="https://img.shields.io/badge/Warnungen-E5A00D?style=flat-square" alt="Warnungen"></picture> | Eine Warnung, die während eines Vollbildspiels, einer Präsentation oder im Fokus-Modus fällig wird, kommt danach, statt verloren zu gehen |
| <picture><img src="https://img.shields.io/badge/Warnungen-E5A00D?style=flat-square" alt="Warnungen"></picture> | Die Dauer einer CPU- oder RAM-Warnung lässt sich nicht mehr unter 10 Sekunden stellen, auch nicht von Hand in der Einstellungsdatei (die Karte sagte sonst „seit 0 s“ und nannte kein Programm) |
| <picture><img src="https://img.shields.io/badge/Warnungen-E5A00D?style=flat-square" alt="Warnungen"></picture> | Kamera- und Mikrofon-Warnungen sind sprachlich glatter |
| <picture><img src="https://img.shields.io/badge/Taskleiste-F59E0B?style=flat-square" alt="Taskleiste"></picture> | Bei links ausgerichteter Taskleiste legt sich die Leiste nicht mehr über den Wetter- bzw. Widgets-Knopf |
| <picture><img src="https://img.shields.io/badge/Taskleiste-F59E0B?style=flat-square" alt="Taskleiste"></picture> | Nach einem Wechsel von Auflösung, Skalierung oder Monitor liest die Leiste die Taskleistenknöpfe sofort neu statt bis zu 30 Sekunden später |
| <picture><img src="https://img.shields.io/badge/Einstellungen-3B82F6?style=flat-square" alt="Einstellungen"></picture> | Der Autostart-Schalter fragt bei einem zweiten Klick während der UAC-Abfrage nicht ein zweites Mal |
| <picture><img src="https://img.shields.io/badge/Detailfenster-EC4899?style=flat-square" alt="Detailfenster"></picture> | Ist eines von zwei Laufwerken im Anpassen-Modus ausgeblendet, zeigt das Datenträger-Fenster wieder die Karte des anderen statt einer Tabelle mit einer Zeile |
| <picture><img src="https://img.shields.io/badge/Laufwerke-0EA5E9?style=flat-square" alt="Laufwerke"></picture> | Ein USB-Laufwerk, das die Nummer eines eben abgezogenen bekommt, zeigt nicht mehr dessen SMART-Werte |
| <picture><img src="https://img.shields.io/badge/Datenverkehr-8B5CF6?style=flat-square" alt="Datenverkehr"></picture> | Ein von Hand riesig eingetragenes Datenlimit löst die Warnung nicht mehr zu früh aus |
| <picture><img src="https://img.shields.io/badge/Einstellungen-3B82F6?style=flat-square" alt="Einstellungen"></picture> | Ab dem 501. ausgeblendeten Teil bleibt der neueste ausgeblendet, statt nach dem Neustart wieder aufzutauchen |
| <picture><img src="https://img.shields.io/badge/Sensoren-10B981?style=flat-square" alt="Sensoren"></picture> | Fällt das Aufwachen aus dem Ruhezustand in einen Moment, in dem die App beschäftigt ist, misst sie trotzdem weiter, statt die Werte von vor dem Schlaf stehen zu lassen |
| <picture><img src="https://img.shields.io/badge/Updates-EF4444?style=flat-square" alt="Updates"></picture> | Ein Sensor-Update, dessen Probelauf nie fertig wurde (PC ausgeschaltet), wird vor einem App-Update oder einer Installation zurückgenommen und spielt später keine alten Bibliotheken über die neue Version |
| <picture><img src="https://img.shields.io/badge/Updates-EF4444?style=flat-square" alt="Updates"></picture> | Bricht das Sichern vor einem Sensor-Update ab, löscht das Zurückspielen keine intakten Bibliotheken mehr |
| <picture><img src="https://img.shields.io/badge/Updates-EF4444?style=flat-square" alt="Updates"></picture> | Ein zweites Update nach einem gescheiterten Neustart klappt, statt „Zugriff verweigert“ zu melden |
| <picture><img src="https://img.shields.io/badge/Updates-EF4444?style=flat-square" alt="Updates"></picture> | Nach einem App-Update laden Bibliotheken, die nur ein Sensor-Update mitbrachte, weiter richtig |
| <picture><img src="https://img.shields.io/badge/Installation-0EA5E9?style=flat-square" alt="Installation"></picture> | Wird die App während eines Downloads oder Sensor-Updates beendet, endet auch der Helfer: ein Update mit dem Installer scheitert nicht mehr an einer belegten Datei |
| <picture><img src="https://img.shields.io/badge/Einstellungen-3B82F6?style=flat-square" alt="Einstellungen"></picture> | Esc im Farbcode-Feld setzt die Farbe nicht mehr auf einen festen Wert: „Automatisch“ und Palettenfarben bleiben erhalten |
| <picture><img src="https://img.shields.io/badge/Warnungen-E5A00D?style=flat-square" alt="Warnungen"></picture> | Eine Store-App wie Teams, die mitten im Anruf abstürzt, gilt nach dem nächsten Start nicht mehr als Kamera- oder Mikrofon-Nutzer |
| <picture><img src="https://img.shields.io/badge/Datenverkehr-8B5CF6?style=flat-square" alt="Datenverkehr"></picture> | Ein hängendes Laufwerk hält das Speichern der Datenverkehr-Statistik nicht mehr auf |
| <picture><img src="https://img.shields.io/badge/Akku-22C55E?style=flat-square" alt="Akku"></picture> | Bei offenem Detailfenster liest das Programm die Akkudaten nicht mehr jede Sekunde komplett neu |
| <picture><img src="https://img.shields.io/badge/Netzwerk-14B8A6?style=flat-square" alt="Netzwerk"></picture> | Mehrere Netzwerkmeldungen kurz hintereinander (VPN, WSL, wackelnder Adapter) lösen nur noch eine Abfrage der externen IP aus |
| <picture><img src="https://img.shields.io/badge/Netzwerk-14B8A6?style=flat-square" alt="Netzwerk"></picture> | Ein Ping-Ziel mit nur IPv6-Adressen wird nicht mehr alle 5 Sekunden neu nachgeschlagen |
| <picture><img src="https://img.shields.io/badge/Detailfenster-EC4899?style=flat-square" alt="Detailfenster"></picture> | Lose Teile oben im Fenster bleiben beim Verschieben im grauen Kasten, statt ihn über den nächsten Abschnitt zu ziehen |
| <picture><img src="https://img.shields.io/badge/Installation-0EA5E9?style=flat-square" alt="Installation"></picture> | Ein Autostart, der auf eine portable Kopie zeigte, zeigt nach der Installation auf die installierte |
| <picture><img src="https://img.shields.io/badge/Installation-0EA5E9?style=flat-square" alt="Installation"></picture> | Der Installer wartet bis zu 60 Sekunden auf das Beenden der laufenden App, statt danach gar keine laufen zu lassen |
| <picture><img src="https://img.shields.io/badge/Installation-0EA5E9?style=flat-square" alt="Installation"></picture> | Scheitert das Kopieren, bleibt das alte Programm samt Version unter Apps, statt neuer App mit altem Sensor-Helfer |
| <picture><img src="https://img.shields.io/badge/Einstellungen-3B82F6?style=flat-square" alt="Einstellungen"></picture> | Neben einer Instanz mit Adminrechten startet keine zweite mehr |
| <picture><img src="https://img.shields.io/badge/Updates-EF4444?style=flat-square" alt="Updates"></picture> | Ein abgebrochenes Update der Sensor-Bibliothek wird beim nächsten Start zurückgespielt |
| <picture><img src="https://img.shields.io/badge/Sensoren-10B981?style=flat-square" alt="Sensoren"></picture> | Mehrere DDR5-Module zeigen jedes seine eigene Temperatur |
| <picture><img src="https://img.shields.io/badge/Sensoren-10B981?style=flat-square" alt="Sensoren"></picture> | Auf Core-Ultra-Laptops zählt die eingebaute GPU nicht doppelt zur Gesamtleistung |
| <picture><img src="https://img.shields.io/badge/Sensoren-10B981?style=flat-square" alt="Sensoren"></picture> | Zwei gleiche Laufwerke stehen in der Sensoransicht nicht mehr doppelt |
| <picture><img src="https://img.shields.io/badge/Detailfenster-EC4899?style=flat-square" alt="Detailfenster"></picture> | Das GPU-Fenster zeigt nach einem Treiber-Update die neue Treiberversion |
| <picture><img src="https://img.shields.io/badge/Detailfenster-EC4899?style=flat-square" alt="Detailfenster"></picture> | Ein Detailfenster schließt, wenn der Monitor seiner Taskleiste ausgesteckt wird |
| <picture><img src="https://img.shields.io/badge/Netzwerk-14B8A6?style=flat-square" alt="Netzwerk"></picture> | Eine unbekannte Verbindungsgeschwindigkeit (Bluetooth, Tethering) erscheint nicht mehr als riesige Zahl |
| <picture><img src="https://img.shields.io/badge/Taskleiste-F59E0B?style=flat-square" alt="Taskleiste"></picture> | Die schwebende Leiste auf weiteren Monitoren folgt einer automatisch ausgeblendeten Taskleiste sofort |
| <picture><img src="https://img.shields.io/badge/Taskleiste-F59E0B?style=flat-square" alt="Taskleiste"></picture> | Stürzt Explorer ab, bleibt keine schwebende Leiste eines weiteren Monitors über allem stehen |
| <picture><img src="https://img.shields.io/badge/Taskleiste-F59E0B?style=flat-square" alt="Taskleiste"></picture> | Windows 10: Neue Symbole im Infobereich oder ein umgestelltes Suchfeld schieben die Programmknöpfe nicht mehr unter andere |
| <picture><img src="https://img.shields.io/badge/Installation-0EA5E9?style=flat-square" alt="Installation"></picture> | Eine Admin-Startaufgabe, die eine portable Kopie startete, startet nach der Installation die installierte; „Nein“ bei der Autostart-Frage schaltet einen vorhandenen Autostart ab |
| <picture><img src="https://img.shields.io/badge/Sensoren-10B981?style=flat-square" alt="Sensoren"></picture> | Eine SSD, die keine SMART-Werte mehr liefert, zeigt „keine Antwort“ statt wochenlang ihrer alten Temperatur |
| <picture><img src="https://img.shields.io/badge/Sensoren-10B981?style=flat-square" alt="Sensoren"></picture> | Der Absturzschutz für Laufwerke übersteht das Aufräumen des Temp-Ordners |
| <picture><img src="https://img.shields.io/badge/Laufwerke-0EA5E9?style=flat-square" alt="Laufwerke"></picture> | SMART-Werte über Windows nennen ihr Laufwerk und gehen nach einem USB-Tausch nicht an das neue |
| <picture><img src="https://img.shields.io/badge/Datenverkehr-8B5CF6?style=flat-square" alt="Datenverkehr"></picture> | Wird das Ziehen über die Balken unterbrochen (Alt+Tab, eine Meldung), bleibt der Zeitraum, wie er war |
| <picture><img src="https://img.shields.io/badge/Datenverkehr-8B5CF6?style=flat-square" alt="Datenverkehr"></picture> | Das Statistikfenster zeichnet nur noch neu, wenn sich unter der Maus etwas ändert, und hält die Messung dabei nicht mehr auf |
| <picture><img src="https://img.shields.io/badge/Datenverkehr-8B5CF6?style=flat-square" alt="Datenverkehr"></picture> | Tooltip und Ziehen treffen an der Grenze zweier Balken denselben Balken |
| <picture><img src="https://img.shields.io/badge/Kleinigkeiten-64748B?style=flat-square" alt="Kleinigkeiten"></picture> | Ein liegengebliebener Kamera- oder Mikrofon-Eintrag einer Store-App kostet keine Rechenzeit mehr |
| <picture><img src="https://img.shields.io/badge/Akku-22C55E?style=flat-square" alt="Akku"></picture> | Die Ladekurve beginnt nach dem Ruhezustand neu, statt die Zeit davor anzuhängen |
| <picture><img src="https://img.shields.io/badge/Detailfenster-EC4899?style=flat-square" alt="Detailfenster"></picture> | Im Anpassen-Modus öffnet „weitere Laufwerke“ die übrigen Laufwerke |
| <picture><img src="https://img.shields.io/badge/Detailfenster-EC4899?style=flat-square" alt="Detailfenster"></picture> | Die CPU- und GPU-Tabelle verlangt keine Adminrechte mehr, solange der Sensor-Helfer startet oder nur der Treiber PawnIO fehlt |
| <picture><img src="https://img.shields.io/badge/Detailfenster-EC4899?style=flat-square" alt="Detailfenster"></picture> | Spannungen zeigen im CPU- und im Sensorfenster gleich viele Nachkommastellen |
| <picture><img src="https://img.shields.io/badge/Einstellungen-3B82F6?style=flat-square" alt="Einstellungen"></picture> | „−“ bei der Alarmdauer erhöht einen kürzeren, von Hand eingetragenen Wert nicht mehr |
| <picture><img src="https://img.shields.io/badge/Kleinigkeiten-64748B?style=flat-square" alt="Kleinigkeiten"></picture> | Die Zeit in sensors.log hängt nicht mehr von der Ländereinstellung ab |
| <picture><img src="https://img.shields.io/badge/Einstellungen-3B82F6?style=flat-square" alt="Einstellungen"></picture> | Ein Tippfehler bei einer Handänderung an config.toml kostet nach einem Neustart nicht mehr alle Einstellungen: die geltenden werden sofort gespeichert, die Fassung mit dem Tippfehler bleibt als config.toml.bad |
| <picture><img src="https://img.shields.io/badge/Einstellungen-3B82F6?style=flat-square" alt="Einstellungen"></picture> | Ersetzt ein Sync-Programm die Einstellungsdatei, während das Speichern scheitert, wird seine Fassung übernommen statt überschrieben; ebenso eine Handänderung im Moment der täglichen Update-Prüfung |
| <picture><img src="https://img.shields.io/badge/Einstellungen-3B82F6?style=flat-square" alt="Einstellungen"></picture> | Eine in Notepad als UTF-16 gespeicherte Einstellungsdatei wird gelesen, und config.toml.bad behält Umlaute einer ANSI-Datei |
| <picture><img src="https://img.shields.io/badge/Einstellungen-3B82F6?style=flat-square" alt="Einstellungen"></picture> | Eine während des Betriebs installierte Schrift erscheint in den Einstellungen ohne Neustart |
| <picture><img src="https://img.shields.io/badge/Installation-0EA5E9?style=flat-square" alt="Installation"></picture> | Ist die Einstellungsdatei unlesbar oder kaputt, legen Installer und Übernahme von Windows Stats keine Admin-Startaufgabe mehr an |
| <picture><img src="https://img.shields.io/badge/Warnungen-E5A00D?style=flat-square" alt="Warnungen"></picture> | Nach dem Aufwachen zählen Mikrofon-Warnung und erster Messwert die Nacht nicht mehr mit, auch wenn beim Einschlafen ein Menü oder eine Meldung offen war |
| <picture><img src="https://img.shields.io/badge/Warnungen-E5A00D?style=flat-square" alt="Warnungen"></picture> | Zwei Warnungen kurz nacheinander: die zweite Karte wartet, bis die erste weg ist, statt sie nach einer Sekunde zu ersetzen |
| <picture><img src="https://img.shields.io/badge/Warnungen-E5A00D?style=flat-square" alt="Warnungen"></picture> | Die eigene Karte wartet auch bei „Nicht stören“ und nennt die echte Dauer, ab 2 Minuten in Minuten |
| <picture><img src="https://img.shields.io/badge/Datenverkehr-8B5CF6?style=flat-square" alt="Datenverkehr"></picture> | Nach dem Erhöhen des Datenlimits kommen die Warnungen bei 80 % und 100 % im selben Abrechnungszeitraum wieder |
| <picture><img src="https://img.shields.io/badge/Datenverkehr-8B5CF6?style=flat-square" alt="Datenverkehr"></picture> | War traffic.csv beim Start gesperrt und ist danach beschädigt, wird die Sicherung traffic.csv.bak genommen statt eines Teilstands |
| <picture><img src="https://img.shields.io/badge/Datenverkehr-8B5CF6?style=flat-square" alt="Datenverkehr"></picture> | Eine von einem Sync-Programm oder von Hand ersetzte traffic.csv bleibt als traffic.csv.bad erhalten, bevor sie überschrieben wird |
| <picture><img src="https://img.shields.io/badge/Sensoren-10B981?style=flat-square" alt="Sensoren"></picture> | Die Konfiguration des Sensor-Helfers wird sicher geschrieben: ein Stromausfall genau dabei lässt den Helfer nicht mehr ohne Start zurück |
| <picture><img src="https://img.shields.io/badge/Updates-EF4444?style=flat-square" alt="Updates"></picture> | Ein beim Dateitausch unterbrochenes App-Update (Strom, Herunterfahren) wird beim nächsten Start zu Ende geführt, statt als Mischung zweier Versionen zu bleiben |
| <picture><img src="https://img.shields.io/badge/Updates-EF4444?style=flat-square" alt="Updates"></picture> | Bibliotheks-Updates lehnen eine Weiterleitung auf unverschlüsseltes HTTP ab |
| <picture><img src="https://img.shields.io/badge/Netzwerk-14B8A6?style=flat-square" alt="Netzwerk"></picture> | Die externe IP bleibt nicht mehr dauerhaft bei „wird abgefragt“ hängen |
| <picture><img src="https://img.shields.io/badge/Detailfenster-EC4899?style=flat-square" alt="Detailfenster"></picture> | Nach einem Treiber-Update übernimmt das GPU-Fenster keine Ersatz-Grafikkarte (Microsoft Basic Display Adapter, integrierte GPU) mehr |
| <picture><img src="https://img.shields.io/badge/Kleinigkeiten-64748B?style=flat-square" alt="Kleinigkeiten"></picture> | Die Datenschutzerklärung nennt jetzt die tägliche Update-Prüfung, die automatische Installation und die Abfrage der externen IP |
| <picture><img src="https://img.shields.io/badge/Updates-EF4444?style=flat-square" alt="Updates"></picture> | Ein Stromausfall direkt nach einem Update oder einer Installation lässt keine leere Programmdatei mehr zurück: die neuen Dateien werden fest geschrieben, bevor die alten verschwinden |
| <picture><img src="https://img.shields.io/badge/Installation-0EA5E9?style=flat-square" alt="Installation"></picture> | Wer das Programm für die Adminrechte nach C:\Program Files kopiert, bekommt die Startaufgabe auf diese Kopie umgestellt; bisher startete sie weiter die ungeschützte im Benutzerordner |
| <picture><img src="https://img.shields.io/badge/Laufwerke-0EA5E9?style=flat-square" alt="Laufwerke"></picture> | Hängt ein Laufwerk, frieren die Temperaturen der anderen nicht mehr ein: nach 30 s ohne Antwort verschwinden die alten Werte |
| <picture><img src="https://img.shields.io/badge/Sensoren-10B981?style=flat-square" alt="Sensoren"></picture> | Ein ab- und wieder angestecktes USB-Laufwerk bekommt wieder Temperatur und SMART-Werte, ohne Neustart des Sensor-Helfers |
| <picture><img src="https://img.shields.io/badge/Laufwerke-0EA5E9?style=flat-square" alt="Laufwerke"></picture> | Die Warn- und Grenztemperatur einer NVMe-SSD wird nicht mehr als ihre Temperatur angezeigt (falscher Alarm „zu heiß“) |
| <picture><img src="https://img.shields.io/badge/Sensoren-10B981?style=flat-square" alt="Sensoren"></picture> | Nach einem Grafiktreiber-Update startet der Sensor-Helfer neu, statt GPU-Hotspot, Leistung, Takt und Lüfter eingefroren weiterzumelden |
| <picture><img src="https://img.shields.io/badge/Detailfenster-EC4899?style=flat-square" alt="Detailfenster"></picture> | GPU-Last, Temperatur und Lüfter gehören zur angezeigten Grafikkarte: ein Video auf der Prozessorgrafik zählt nicht mehr als Last der NVIDIA- oder AMD-Karte |
| <picture><img src="https://img.shields.io/badge/Sensoren-10B981?style=flat-square" alt="Sensoren"></picture> | Eine NVMe-SSD steht nicht mehr doppelt im Sensorfenster, und ihre Temperatur vom Sensor-Helfer wird auch bei anders geschriebenem Namen gefunden |
| <picture><img src="https://img.shields.io/badge/Sensoren-10B981?style=flat-square" alt="Sensoren"></picture> | „Task beenden“ am Sensor-Helfer gilt nicht mehr als Absturz und sperrt keine Laufwerke für eine Woche |
| <picture><img src="https://img.shields.io/badge/Laufwerke-0EA5E9?style=flat-square" alt="Laufwerke"></picture> | Ein eingebundenes virtuelles Laufwerk (VHDX, Dev Drive) zählt in der Datenträger-Rate nicht mehr doppelt |
| <picture><img src="https://img.shields.io/badge/Laufwerke-0EA5E9?style=flat-square" alt="Laufwerke"></picture> | Ein abgezogener Datenträger zeigt nicht mehr bis zu einer Minute seine letzte Rate |
| <picture><img src="https://img.shields.io/badge/Detailfenster-EC4899?style=flat-square" alt="Detailfenster"></picture> | Ändert man die Deckkraft in config.toml bei offenem Detailfenster, schließt ein Klick daneben es weiterhin |
| <picture><img src="https://img.shields.io/badge/Akku-22C55E?style=flat-square" alt="Akku"></picture> | Meldet der Akku beim Windows-Start kurz „unbekannt“, lässt sich das Akku-Widget trotzdem hinzufügen und wird beim ersten Start nicht entfernt |
| <picture><img src="https://img.shields.io/badge/Laufwerke-0EA5E9?style=flat-square" alt="Laufwerke"></picture> | Im ganz schmalen Laufwerkfenster mit großer Schrift rutschen die Zeilen nicht mehr übereinander |
| <picture><img src="https://img.shields.io/badge/Sensoren-10B981?style=flat-square" alt="Sensoren"></picture> | Mainboards mit zwei Sensor-Chips (viele Gigabyte-Boards): gleich benannte Temperaturen und Lüfter beider Chips vermischen nicht mehr Durchschnitt, Höchstwert und Lüftersteuerung |
| <picture><img src="https://img.shields.io/badge/Sensoren-10B981?style=flat-square" alt="Sensoren"></picture> | Laufwerkstemperaturen werden im Sensorfenster und in der Taskleiste mit den Grenzen für Laufwerke (60/70 °C) eingefärbt statt mit denen der CPU |
| <picture><img src="https://img.shields.io/badge/Warnungen-E5A00D?style=flat-square" alt="Warnungen"></picture> | Eine Warnung knapp über dem Grenzwert zeigt den Wert mit Nachkommastelle („jetzt 85,3 °C“ statt „jetzt 85 °C“ bei Grenzwert 85 °C) |
| <picture><img src="https://img.shields.io/badge/Installation-0EA5E9?style=flat-square" alt="Installation"></picture> | Ein stilles Update mit dem Installer (--quiet) bei der Option „Als Administrator starten“ startet das Programm über die Startaufgabe neu, ohne UAC-Abfrage und mit Adminrechten |
| <picture><img src="https://img.shields.io/badge/Taskleiste-F59E0B?style=flat-square" alt="Taskleiste"></picture> | Ein von Hand gesetzter Abstand (offset in config.toml) zählt beim Einpassen in die Taskleiste mit; die Leiste ragt nicht mehr über die Programmknöpfe |
| <picture><img src="https://img.shields.io/badge/Laufwerke-0EA5E9?style=flat-square" alt="Laufwerke"></picture> | Leere Fächer eines Kartenlesers erscheinen nicht mehr als Datenträger mit 0 B; eine eingesteckte Karte kommt bei der nächsten Suche dazu |
| <picture><img src="https://img.shields.io/badge/Detailfenster-EC4899?style=flat-square" alt="Detailfenster"></picture> | Rechner mit mehr als 64 Threads: Kernbalken und CPU-Last kommen immer aus derselben Prozessorgruppe wie die Angaben zu Kernen und Sockeln |
| <picture><img src="https://img.shields.io/badge/Detailfenster-EC4899?style=flat-square" alt="Detailfenster"></picture> | Der Balken „Belegt“ beim Grafikspeicher misst gegen den dedizierten Speicher wie der Task-Manager; bei Prozessorgrafik sah er bisher fast leer aus |
| <picture><img src="https://img.shields.io/badge/Kleinigkeiten-64748B?style=flat-square" alt="Kleinigkeiten"></picture> | Ein maximiertes Statistik-, Laufwerk- oder Einstellungsfenster bleibt maximiert, wenn man es erneut öffnet oder die Textgröße ändert |
| <picture><img src="https://img.shields.io/badge/Netzwerk-14B8A6?style=flat-square" alt="Netzwerk"></picture> | Die externe IP wird auch gefunden, wenn die Proxy-Einstellung von Windows nicht funktioniert: dann fragt das Programm direkt |

</details>

## 3.0.15

- **Eintrag unter Apps ohne Kommentar**: 3.0.14 schrieb dort statt der Beschreibung „install.comments“; das Feld ist wieder weg, wie bei den übrigen Gimbo-Apps außer Gimbo Wall

## 3.0.14

- **Eintrag unter Apps wie bei den anderen Gimbo-Apps**: Systemsteuerung und Einstellungen zeigen jetzt Support- und Hilfelink und die Seite mit den Updates (nach dem Update auf diese Version)

## 3.0.13

- **Nach dem Ruhezustand alles wie vorher**: Der Sensor-Helfer wird nach dem Aufwachen nicht mehr für hängend gehalten und neu gestartet (die Sensoren fehlten danach eine Weile), und schon gemeldete Alarme kommen nicht bei jedem Aufwachen erneut
- **Dritte Prüfung des ganzen Programms**: 16 Fehlerbehebungen, vor allem für das Umsortieren in den Detailfenstern, die Einstellungsdatei und den Sensor-Helfer; doppelter Code (Zeilenumbruch, Downloads, Farben) ist zusammengelegt

<details>
<summary><picture><img align="absmiddle" src="https://cdn.jsdelivr.net/gh/Hiarni/Gimbo-Stats@main/docs/badges/fix-de-16.svg" alt="16 Fehlerbehebungen – Liste anzeigen"></picture></summary>

<br>

| Bereich | Was jetzt besser ist |
|:--|:--|
| <picture><img src="https://img.shields.io/badge/Detailfenster-EC4899?style=flat-square" alt="Detailfenster"></picture> | Nach dem Umsortieren reagieren Klicks und Hinweise auf die Zeile, auf die man zeigt: Download, Upload, Adapter und Laufwerkskarte schalten nicht mehr die Nachbarzeile |
| <picture><img src="https://img.shields.io/badge/Netzwerk-14B8A6?style=flat-square" alt="Netzwerk"></picture> | Ausgeblendete oder verschobene Infozeilen der Schnittstellen (SSID, IP, MAC, Geschwindigkeit) bleiben beim richtigen Adapter, auch wenn ein WLAN oder VPN dazukommt (einmal neu ausblenden) |
| <picture><img src="https://img.shields.io/badge/Detailfenster-EC4899?style=flat-square" alt="Detailfenster"></picture> | Icon, 32-bit-Hinweis und Beenden-Knopf eines Prozesses stammen nach dem Wiederöffnen nicht mehr von einem beendeten Prozess mit derselben Nummer |
| <picture><img src="https://img.shields.io/badge/Laufwerke-0EA5E9?style=flat-square" alt="Laufwerke"></picture> | Die Laufwerkstemperatur wird neben der Messung gelesen: ein hängendes Laufwerk hält die Taskleiste nicht mehr alle 10 Sekunden an, und eine schlafende Festplatte wird nicht geweckt |
| <picture><img src="https://img.shields.io/badge/Kleinigkeiten-64748B?style=flat-square" alt="Kleinigkeiten"></picture> | Eine nirgends angezeigte Abfrage des freien Speichers von C: jede Sekunde entfällt |
| <picture><img src="https://img.shields.io/badge/Netzwerk-14B8A6?style=flat-square" alt="Netzwerk"></picture> | Die externe IP zeigt nach dem Verbinden eines VPN nicht mehr fünf Minuten lang die alte Adresse |
| <picture><img src="https://img.shields.io/badge/Datenverkehr-8B5CF6?style=flat-square" alt="Datenverkehr"></picture> | Datenmengen in Statistik und Netzwerk-Fenster zählen wie das Datenlimit und der Anbieter (1 GB = 1000 MB) statt zwei verschiedene Zahlen für dieselben Bytes |
| <picture><img src="https://img.shields.io/badge/Sensoren-10B981?style=flat-square" alt="Sensoren"></picture> | Zwei gleiche Grafikkarten oder CPUs haben eigene Durchschnitte und Spitzen, und den Grafikspeicher von Windows zeigt nur die Hauptkarte |
| <picture><img src="https://img.shields.io/badge/Einstellungen-3B82F6?style=flat-square" alt="Einstellungen"></picture> | „Als Administrator ausführen“ friert die Taskleiste beim Verlegen des Autostarts nicht mehr ein |
| <picture><img src="https://img.shields.io/badge/Einstellungen-3B82F6?style=flat-square" alt="Einstellungen"></picture> | Hält ein Backup- oder Virenscanner die Einstellungsdatei offen, wird die Änderung eine Sekunde später gespeichert statt beim nächsten Start zu fehlen |
| <picture><img src="https://img.shields.io/badge/Einstellungen-3B82F6?style=flat-square" alt="Einstellungen"></picture> | Eine fehlerhafte Handänderung wird nicht überschrieben, wenn keine Sicherung als .bad angelegt werden kann, und die Meldung sagt das |
| <picture><img src="https://img.shields.io/badge/Einstellungen-3B82F6?style=flat-square" alt="Einstellungen"></picture> | Zwei gleichzeitige Änderungen am Autostart kommen sich bei der Aufgabendatei nicht mehr in die Quere |
| <picture><img src="https://img.shields.io/badge/Sensoren-10B981?style=flat-square" alt="Sensoren"></picture> | Stürzt der Sensor-Helfer zweimal beim Öffnen der Laufwerke ab, bleiben die Laufwerke eine Woche aus, CPU, GPU und Mainboard laufen weiter |
| <picture><img src="https://img.shields.io/badge/Laufwerke-0EA5E9?style=flat-square" alt="Laufwerke"></picture> | Ein nach Abstürzen gesperrtes Laufwerk bleibt gesperrt, auch wenn es durch einen USB-Stick eine andere Nummer bekommt |
| <picture><img src="https://img.shields.io/badge/Updates-EF4444?style=flat-square" alt="Updates"></picture> | Ein gescheitertes Sensor-Update, das nicht ganz zurückgenommen werden konnte, wird vor dem nächsten erst zu Ende zurückgenommen |
| <picture><img src="https://img.shields.io/badge/Updates-EF4444?style=flat-square" alt="Updates"></picture> | Installer und winget-Upgrade behalten eine neuere Sensor-Bibliothek, wie das Update in der App |

</details>

## 3.0.12

- **Sensoren schneller da**: Die Laufwerke werden jetzt neben den anderen Sensoren geöffnet. Ein Laufwerk, das beim Start nicht antwortet, hält CPU, GPU und Mainboard nicht mehr auf
- **Zweite Prüfung des ganzen Programms**: 14 Fehlerbehebungen und rund 220 Zeilen doppelter oder ungenutzter Code weniger. Gimbo Stats braucht jetzt mindestens Windows 10 Version 1607

<details>
<summary><picture><img align="absmiddle" src="https://cdn.jsdelivr.net/gh/Hiarni/Gimbo-Stats@main/docs/badges/fix-de-14.svg" alt="14 Fehlerbehebungen – Liste anzeigen"></picture></summary>

<br>

| Bereich | Was jetzt besser ist |
|:--|:--|
| <picture><img src="https://img.shields.io/badge/Einstellungen-3B82F6?style=flat-square" alt="Einstellungen"></picture> | Das Ein- und Ausschalten des Autostarts mit Adminrechten friert die Taskleiste nicht mehr ein, solange die Windows-Abfrage offen ist, und der Schalter zeigt danach den richtigen Stand |
| <picture><img src="https://img.shields.io/badge/Laufwerke-0EA5E9?style=flat-square" alt="Laufwerke"></picture> | Hängt ein Laufwerk, gelten die alten SMART-Werte und Temperaturen der anderen nach einer Minute nicht mehr als aktuell, sondern zeigen „keine Antwort“ |
| <picture><img src="https://img.shields.io/badge/Laufwerke-0EA5E9?style=flat-square" alt="Laufwerke"></picture> | Eine gescheiterte SMART-Abfrage über Windows wird erst nach einer Minute wiederholt statt alle zwei Sekunden, und hält die anderen Laufwerke nicht mehr auf |
| <picture><img src="https://img.shields.io/badge/Sensoren-10B981?style=flat-square" alt="Sensoren"></picture> | Zwei gleiche Laufwerke oder Grafikkarten werden getrennt angezeigt, statt zu einer Zeile zusammenzufallen |
| <picture><img src="https://img.shields.io/badge/Einstellungen-3B82F6?style=flat-square" alt="Einstellungen"></picture> | Eine fehlerhafte Einstellungsdatei, die sich nicht als config.toml.bad sichern lässt, wird nicht mehr mit den Standardwerten überschrieben |
| <picture><img src="https://img.shields.io/badge/Detailfenster-EC4899?style=flat-square" alt="Detailfenster"></picture> | Die Laufwerke stehen beim ersten Öffnen eines Detailfensters sofort da, statt bis zum nächsten Messtakt zu fehlen |
| <picture><img src="https://img.shields.io/badge/Kleinigkeiten-64748B?style=flat-square" alt="Kleinigkeiten"></picture> | Die Titelleiste von Einstellungen, Statistik und Laufwerksfenster wechselt beim Wechsel zwischen Hell und Dunkel mit |
| <picture><img src="https://img.shields.io/badge/Datenverkehr-8B5CF6?style=flat-square" alt="Datenverkehr"></picture> | Eine neue Textgröße schiebt das Statistikfenster nicht mehr auf den Hauptbildschirm, es bleibt, wo es ist |
| <picture><img src="https://img.shields.io/badge/Netzwerk-14B8A6?style=flat-square" alt="Netzwerk"></picture> | Scheitert die Netzwerk-Mitschrift beim Öffnen, wird die Windows-Sitzung beendet, statt bis zum Neustart weiterzulaufen |
| <picture><img src="https://img.shields.io/badge/Netzwerk-14B8A6?style=flat-square" alt="Netzwerk"></picture> | Schnelles Schließen und Öffnen des Netzwerk-Fensters lässt die Programmliste nicht mehr eine Minute lang leer |
| <picture><img src="https://img.shields.io/badge/Datenverkehr-8B5CF6?style=flat-square" alt="Datenverkehr"></picture> | Ein Zurücksetzen der Statistik geht nicht mehr verloren, wenn die Datei beim Start gesperrt war |
| <picture><img src="https://img.shields.io/badge/Einstellungen-3B82F6?style=flat-square" alt="Einstellungen"></picture> | Verschwindet die Bildlaufleiste der Einstellungen beim Ziehen, kommen Klicks auf die Taskleiste wieder an |
| <picture><img src="https://img.shields.io/badge/Einstellungen-3B82F6?style=flat-square" alt="Einstellungen"></picture> | „−“ bei der Textgröße vergrößert einen von Hand gesetzten kleinen Wert nicht mehr |
| <picture><img src="https://img.shields.io/badge/Laufwerke-0EA5E9?style=flat-square" alt="Laufwerke"></picture> | Die Sperre nach einem Absturz beim Lesen eines Laufwerks trifft das richtige Laufwerk, auch wenn sich die Nummern durch einen USB-Stick verschieben |

</details>

## 3.0.11

- **Keine Hänger mehr, auch bei offenem Detailfenster**: Liste und Suche der Laufwerke laufen jetzt immer nebenher. Bisher fragte jedes offene Detailfenster alle Laufwerke im Messtakt ab, und ein hängendes Laufwerk hielt die Taskleiste an

<details>
<summary><picture><img align="absmiddle" src="https://cdn.jsdelivr.net/gh/Hiarni/Gimbo-Stats@main/docs/badges/fix-de-21.svg" alt="21 Fehlerbehebungen – Liste anzeigen"></picture></summary>

<br>

| Bereich | Was jetzt besser ist |
|:--|:--|
| <picture><img src="https://img.shields.io/badge/Einstellungen-3B82F6?style=flat-square" alt="Einstellungen"></picture> | Eine Einstellungsdatei mit Fehler wird beim Start nicht mehr still durch die Standardwerte ersetzt: eine Meldung sagt, was los ist, und die eigene Fassung bleibt als config.toml.bad erhalten |
| <picture><img src="https://img.shields.io/badge/Updates-EF4444?style=flat-square" alt="Updates"></picture> | Das Aufräumen nach einem Update löscht neben einer portablen Kopie (etwa in Downloads) keinen eigenen Ordner „update“ und keine fremden .old-Dateien mehr |
| <picture><img src="https://img.shields.io/badge/Datenverkehr-8B5CF6?style=flat-square" alt="Datenverkehr"></picture> | Die Warnung zum Datenvolumen und das Zurücksetzen der Statistik schreiben nicht mehr auf dem Faden der Oberfläche: kein kurzer Hänger bei langsamer Platte |
| <picture><img src="https://img.shields.io/badge/Updates-EF4444?style=flat-square" alt="Updates"></picture> | App-Update und Update der Sensor-Bibliothek warten aufeinander, statt gleichzeitig Dateien im Sensor-Ordner zu tauschen |
| <picture><img src="https://img.shields.io/badge/Installation-0EA5E9?style=flat-square" alt="Installation"></picture> | Ein Update über winget oder den Installer bei laufender App bricht nicht mehr an einer noch geöffneten Datei des Sensor-Helfers ab |
| <picture><img src="https://img.shields.io/badge/Updates-EF4444?style=flat-square" alt="Updates"></picture> | Das Update der Sensor-Bibliothek entpackt die geprüften Dateien neben dem Programm statt im Temp-Ordner, wo andere Programme sie hätten austauschen können |
| <picture><img src="https://img.shields.io/badge/Warnungen-E5A00D?style=flat-square" alt="Warnungen"></picture> | Die Warnung zu stetig wachsendem Speicher kommt nach dem Aufwachen aus dem Ruhezustand nicht mehr erneut |
| <picture><img src="https://img.shields.io/badge/Taskleiste-F59E0B?style=flat-square" alt="Taskleiste"></picture> | Unbekannte Widget-Namen in der Einstellungsdatei (Tippfehler, neuere Version) verschieben beim Ziehen nicht mehr das falsche Widget |
| <picture><img src="https://img.shields.io/badge/Detailfenster-EC4899?style=flat-square" alt="Detailfenster"></picture> | Lehnt Windows den durchsichtigeren Hintergrund ab, wird das Detailfenster nicht mehr bei jedem Zeichnen neu angelegt und schließt wieder per Klick daneben |
| <picture><img src="https://img.shields.io/badge/Netzwerk-14B8A6?style=flat-square" alt="Netzwerk"></picture> | Nach einem Absturz läuft die Netzwerk-Mitschrift nicht mehr bis zum Neustart des PCs weiter: der nächste Start beendet sie |
| <picture><img src="https://img.shields.io/badge/Netzwerk-14B8A6?style=flat-square" alt="Netzwerk"></picture> | Scheitert die Netzwerk-Mitschrift, versucht Gimbo Stats es nach einer Minute erneut, statt jede Sekunde mit einer Zeile im Protokoll |
| <picture><img src="https://img.shields.io/badge/Sensoren-10B981?style=flat-square" alt="Sensoren"></picture> | Ein Neustart des Sensor-Helfers hält die Messung nicht mehr bis zu zwei Sekunden an |
| <picture><img src="https://img.shields.io/badge/Detailfenster-EC4899?style=flat-square" alt="Detailfenster"></picture> | Esc oder ein Klick daneben während des Ziehens eines Teils speichert die Reihenfolge nicht mehr unbemerkt |
| <picture><img src="https://img.shields.io/badge/Datenverkehr-8B5CF6?style=flat-square" alt="Datenverkehr"></picture> | Scheitert das Speichern der Statistik (Datei kurz gesperrt), wird es wiederholt statt vergessen |
| <picture><img src="https://img.shields.io/badge/Datenverkehr-8B5CF6?style=flat-square" alt="Datenverkehr"></picture> | Das Datenlimit rechnet wie die Anbieter mit 1 GB = 1000 MB: die Warnung bei 100 % kam vorher rund 7 % zu spät |
| <picture><img src="https://img.shields.io/badge/Installation-0EA5E9?style=flat-square" alt="Installation"></picture> | Bleibt die Admin-Aufgabe nach der Deinstallation stehen (Abfrage abgelehnt), sagt eine Meldung das |
| <picture><img src="https://img.shields.io/badge/Einstellungen-3B82F6?style=flat-square" alt="Einstellungen"></picture> | Eine Sicherung der Einstellungen, die ein Editor als ANSI gespeichert hat, lässt sich wiederherstellen |
| <picture><img src="https://img.shields.io/badge/GPU-D946EF?style=flat-square" alt="GPU"></picture> | Der belegte Grafikspeicher stimmt nach einem Treiber-Update wieder, ohne Gimbo Stats neu zu starten |
| <picture><img src="https://img.shields.io/badge/Datenverkehr-8B5CF6?style=flat-square" alt="Datenverkehr"></picture> | Ein Zurücksetzen der Statistik, während traffic.csv gesperrt war, wird nicht mehr rückgängig gemacht |
| <picture><img src="https://img.shields.io/badge/Detailfenster-EC4899?style=flat-square" alt="Detailfenster"></picture> | Leere Teile bekommen im Anpassen-Modus keine Kästchen und Pfeile mehr, die auf dem nächsten Teil lagen |
| <picture><img src="https://img.shields.io/badge/Kleinigkeiten-64748B?style=flat-square" alt="Kleinigkeiten"></picture> | Prozesslisten laden Programmsymbole bei einer gespeicherten Reihenfolge nicht mehr bei jeder Mausbewegung neu; die Deinstallation entfernt den Ordner auch bei Benutzernamen mit typografischem Apostroph |

</details>

## 3.0.10

- **Prozesslisten schneller da**: Beim Öffnen eines Detailfensters steht die RAM-Liste sofort, CPU und Datenträger folgen nach einer halben Sekunde statt erst mit dem nächsten Messtakt. Die Netzwerk-Liste kommt nach etwa einer halben Sekunde statt nach zwei bis drei, und mit Adminrechten steht dort bis dahin nicht mehr kurz der Hinweis, es fehlten Adminrechte

## 3.0.9

- **Keine Hänger der Taskleiste mehr**: War eine Festplatte ausgelastet oder im Ruhezustand, blieb die Anzeige manchmal mehrere Sekunden stehen, meist im Minutentakt. Die Suche nach Laufwerken, der freie Speicherplatz und das Speichern der Datenverkehr-Statistik laufen jetzt nebenher und halten die Messung nicht mehr auf
- **Sparsamer**: Die Mitschrift des Netzwerkverkehrs je Programm läuft nur noch, solange das Netzwerk-Fenster offen ist, nicht bei jedem Detailfenster

## 3.0.8

- **Detailfenster nach Wunsch ordnen**: Unter „Anpassen“ hat jeder Teil neben seinem Häkchen Pfeile nach oben und unten, und jeder Teil lässt sich mit der Maus an eine andere Stelle ziehen, vom ganzen Abschnitt bis zur einzelnen Zeile. „Ursprüngliche Reihenfolge“ stellt ein Fenster wieder her
- **Netzwerk je Programm**: Das Netzwerk-Fenster zeigt unter „Prozesse“, welche Programme gerade wie viel empfangen und senden, wie die Listen bei CPU und RAM. Windows gibt diese Werte nur mit Administratorrechten heraus, ohne sie steht dort ein Hinweis
- **Alle Grafikkarten-Lüfter**: Das GPU-Fenster zeigt jeden Lüfter der Karte, auch wenn er im Leerlauf steht (0 RPM), statt nur des ersten drehenden

## 3.0.7

- **Neues Icon überall**: Windows-Benachrichtigungen zeigten nach dem Update auf 3.0.6 noch das alte blaue Symbol, weil Windows sich das Bild unter seinem Dateinamen merkt; jetzt kommt das neue grüne Icon, und Startmenü und angeheftete Taskleisten-Symbole laden es nach einem Update sofort statt erst nach der nächsten Anmeldung

## 3.0.6

- **Neues App-Icon**: eigene Farbe und großes Motiv, in Taskleiste und Infobereich klar zu unterscheiden. Gimbo Stats ist jetzt grün mit drei steigenden Balken, das kleine G oben links zeigt die Gimbo-Familie; in Taskleiste und Infobereich füllen die Balken das ganze Symbol
- **Umstieg von Windows Stats 2.x über den Installer**: Die Releases enthalten kein `WindowsStats-…-x64.zip` mehr. Wer noch Windows Stats 2.x nutzt, startet einmal den Installer von Gimbo Stats: Er ersetzt die alte Installation, Einstellungen, Statistik und Autostart werden übernommen

## 3.0.5

- **Installer**: `GimboStats-Setup-3.0.5-x64.exe` ist jetzt der Hauptdownload: herunterladen, starten, fertig (für dein Konto, ohne Administratorrechte, mit Startmenü- und Apps-Eintrag). Die portable ZIP gibt es weiter daneben, und winget installiert künftig über denselben Installer
- **Gründliche Fehlersuche**: 19 Fehlerbehebungen, darunter eine Datenverkehr-Statistik, die eine kurz gesperrte oder beschädigte Datei nicht mehr verliert, Warnungen, die nicht mehr verschluckt werden, und ein Autostart, der nach einer Neuinstallation nicht mehr ins Leere zeigt

<details>
<summary><picture><img align="absmiddle" src="https://cdn.jsdelivr.net/gh/Hiarni/Gimbo-Stats@main/docs/badges/fix-de-19.svg" alt="19 Fehlerbehebungen – Liste anzeigen"></picture></summary>

<br>

| Bereich | Was jetzt besser ist |
|:--|:--|
| <picture><img src="https://img.shields.io/badge/Datenverkehr-8B5CF6?style=flat-square" alt="Datenverkehr"></picture> | War `traffic.csv` beim Start kurz gesperrt (Sicherung, Virenscanner) oder nach einem Stromausfall beschädigt, überschrieb die nächste Speicherung den ganzen Verlauf; jetzt wird nachgelesen und zusammengeführt, sicher auf die Platte geschrieben und die vorige Fassung als `traffic.csv.bak` behalten |
| <picture><img src="https://img.shields.io/badge/Datenverkehr-8B5CF6?style=flat-square" alt="Datenverkehr"></picture> | Erreichte der Verbrauch die Volumengrenze in der ersten Minute nach dem Rechnerstart, stürzte das Programm ab |
| <picture><img src="https://img.shields.io/badge/Datenverkehr-8B5CF6?style=flat-square" alt="Datenverkehr"></picture> | Die Volumenwarnung ging während eines Spiels im Vollbild oder bei „Nicht stören“ verloren und kam nach „Zeitraum zurücksetzen“ nicht wieder; jetzt wartet sie, bis sie zu sehen ist |
| <picture><img src="https://img.shields.io/badge/Datenverkehr-8B5CF6?style=flat-square" alt="Datenverkehr"></picture> | Das Diagramm beschriftet seine Linien mit runden Werten (statt „3 MB“ für 2,5 MB), englische Tage ohne deutschen Punkt; die CSV nimmt das Trennzeichen der Windows-Region, und ein fehlgeschlagener Export sagt es |
| <picture><img src="https://img.shields.io/badge/Warnungen-E5A00D?style=flat-square" alt="Warnungen"></picture> | Lösten zwei Regeln gleichzeitig aus (Mikrofon und Kamera in einem Anruf), erschien nur eine Karte; jetzt kommen beide nacheinander |
| <picture><img src="https://img.shields.io/badge/Warnungen-E5A00D?style=flat-square" alt="Warnungen"></picture> | Jeder Klick auf Plus oder Minus einer Regel brachte die Karten aller noch überschrittenen Regeln erneut; jetzt beginnt nur die geänderte Regel von vorn |
| <picture><img src="https://img.shields.io/badge/Warnungen-E5A00D?style=flat-square" alt="Warnungen"></picture> | „Akku geladen“ und „Akkustand unter“ meldeten sich nach kurzem Abstecken bzw. Laden nicht mehr; während des Ladens gibt es keine Warnung „Akku fast leer“ |
| <picture><img src="https://img.shields.io/badge/Warnungen-E5A00D?style=flat-square" alt="Warnungen"></picture> | Ein Klick auf eine Karte öffnete manchmal das Ziel einer früheren Karte; Öffnen eines Fensters oder Ändern der Einstellungen ließ die Wartezeit einer Regel schneller ablaufen |
| <picture><img src="https://img.shields.io/badge/Einstellungen-3B82F6?style=flat-square" alt="Einstellungen"></picture> | Eine in Notepad als ANSI gespeicherte `config.toml` verlor alle Einstellungen, eine beim Start gesperrte startete mit Administratorrechten trotz abgeschalteter Option; ein Tippfehler bei Position oder Deckkraft fällt auf den Standard zurück statt auf die andere Seite |
| <picture><img src="https://img.shields.io/badge/Einstellungen-3B82F6?style=flat-square" alt="Einstellungen"></picture> | Fenstertitel folgen sofort der Sprache, ein alter Sprachcode zeigt den Namen der Sprache; Ziehen an Farbe oder Regler schreibt die Datei einmal statt dutzendfach pro Sekunde; Plus/Minus ziehen einen von Hand gesetzten Wert nicht mehr in die falsche Richtung; der Farbwähler für Empfangen/Gesendet beginnt bei der angezeigten Farbe |
| <picture><img src="https://img.shields.io/badge/Detailfenster-EC4899?style=flat-square" alt="Detailfenster"></picture> | Der Beenden-Knopf einer angehefteten Zeile konnte nach dem Ende des Programms ein anderes beenden, das dieselbe Prozess-ID bekommen hatte; jetzt wird die Startzeit geprüft |
| <picture><img src="https://img.shields.io/badge/Detailfenster-EC4899?style=flat-square" alt="Detailfenster"></picture> | Im gescrollten Fenster waren unsichtbare Zeilen im Rand klickbar; Tooltips gehören nach einem neuen Messwert zur Zeile unter der Maus; ausgeblendete Kern-, Takt- und Ping-Teile bleiben bei Sprach- oder Hostwechsel ausgeblendet; Dezimalkomma bei Prozess-CPU, Link und Ping |
| <picture><img src="https://img.shields.io/badge/Sensoren-F59E0B?style=flat-square" alt="Sensoren"></picture> | Zwei gleiche RAM-Riegel zeigten beide Temperatur und Timings des ersten |
| <picture><img src="https://img.shields.io/badge/Sensoren-F59E0B?style=flat-square" alt="Sensoren"></picture> | Nach einem LibreHardwareMonitor-Update und einem späteren App-Update startete der Sensor-Helfer nicht mehr; ein erfolgreiches Update wurde rückgängig gemacht, wenn ein Virenscanner die Sicherung kurz sperrte; Laufwerke für die Temperaturwarnung werden nach Zeit statt nach Runden gelesen |
| <picture><img src="https://img.shields.io/badge/Datentr%C3%A4ger-10B981?style=flat-square" alt="Datenträger"></picture> | Nach dem Start angesteckte Laufwerke fehlten in Fenster, Liste und Summe; eine schlafende Festplatte und ein nicht mehr gezeigter Wert hielten eine alte Temperatur stundenlang fest und verfälschten den Durchschnitt |
| <picture><img src="https://img.shields.io/badge/Installation-0EA5E9?style=flat-square" alt="Installation"></picture> | Wurde eine übernommene Windows-Stats-Kopie neu installiert, zeigten Autostart und Anmeldeaufgabe auf den gelöschten alten Ordner |
| <picture><img src="https://img.shields.io/badge/Updates-EF4444?style=flat-square" alt="Updates"></picture> | Das Aufräumen nach einem Update löschte `.old`-Dateien im ganzen Ordner einer portablen Kopie, ein zweiter Start löschte den Download eines laufenden Updates, und ein fehlgeschlagener Neustart ließ Sensoren und Updates stehen |
| <picture><img src="https://img.shields.io/badge/Kleinigkeiten-64748B?style=flat-square" alt="Kleinigkeiten"></picture> | Laufwerk- und Netz-Widget wechseln bei vierstelligen Werten rechtzeitig die Einheit (keine springende Breite); kurze Netz-Ausreißer je Adapter, Prozess-CPU auf Rechnern mit über 64 Threads und ein Messpunkt beim Laufwerkswechsel sind behoben |
| <picture><img src="https://img.shields.io/badge/Kleinigkeiten-64748B?style=flat-square" alt="Kleinigkeiten"></picture> | Der Schein der Diagrammlinie läuft nicht mehr über den Rahmen; Protokollzeilen mehrerer Threads vermischen sich nicht mehr |

</details>

## 3.0.4

- **Einstellungen gehen nicht mehr verloren**: Weder ein zweiter Start, ein Tippfehler in `config.toml` noch eine kurz gesperrte Datei setzen sie auf Werkseinstellungen zurück oder überschreiben deine Änderungen

<details>
<summary><picture><img align="absmiddle" src="https://cdn.jsdelivr.net/gh/Hiarni/Gimbo-Stats@main/docs/badges/fix-de-11.svg" alt="11 Fehlerbehebungen – Liste anzeigen"></picture></summary>

<br>

| Bereich | Was jetzt besser ist |
|:--|:--|
| <picture><img src="https://img.shields.io/badge/Einstellungen-3B82F6?style=flat-square" alt="Einstellungen"></picture> | Ein zweiter Start bei einer Einstellungsdatei mit Tippfehler setzte alle Einstellungen auf Werkseinstellungen zurück; jetzt bleibt die Datei unangetastet |
| <picture><img src="https://img.shields.io/badge/Einstellungen-3B82F6?style=flat-square" alt="Einstellungen"></picture> | Eine von Hand fehlerhaft geänderte Datei wurde beim nächsten Speichern ohne Kopie überschrieben; deine Fassung bleibt jetzt als `config.toml.bad` |
| <picture><img src="https://img.shields.io/badge/Einstellungen-3B82F6?style=flat-square" alt="Einstellungen"></picture> | Konnte die Datei kurz nicht gelesen werden (Sicherung, Sync, Virenscanner), ging die Änderung verloren oder wurde beim Start sogar mit Werkseinstellungen überschrieben; jetzt wird erneut gelesen und bis dahin nichts gespeichert |
| <picture><img src="https://img.shields.io/badge/Einstellungen-3B82F6?style=flat-square" alt="Einstellungen"></picture> | Wiederherstellen übernimmt nicht mehr Update-Stand und Fensterplätze der Sicherung (eine alte Sicherung zeigte sonst „aktualisiert von …“ erneut), lehnt fremde TOML-Dateien ab und zeigt auch `config.toml.bak` zur Auswahl |
| <picture><img src="https://img.shields.io/badge/Einstellungen-3B82F6?style=flat-square" alt="Einstellungen"></picture> | „Was ist neu?“ unter Updates und Info steht als eigene Zeile im Kasten statt am Rand; ein Knopf reagiert nach einem abgebrochenen Dialog sofort wieder |
| <picture><img src="https://img.shields.io/badge/Taskleiste-F59E0B?style=flat-square" alt="Taskleiste"></picture> | Das Laufwerk-Widget wechselte bei über 100 MB/s ständig seine Breite und verschob dabei die ganze Leiste |
| <picture><img src="https://img.shields.io/badge/Detailfenster-EC4899?style=flat-square" alt="Detailfenster"></picture> | Mit Leisten auf mehreren Taskleisten schloss ein Klick auf der zweiten Leiste das Fenster der ersten, statt es dort zu öffnen, oder zeichnete es mit der Skalierung des falschen Bildschirms |
| <picture><img src="https://img.shields.io/badge/Installation-0EA5E9?style=flat-square" alt="Installation"></picture> | Eine installierte Windows Stats 2.x, die sich auf Gimbo Stats aktualisiert hat, behielt einen toten Startmenü-Eintrag und einen Apps-Eintrag, der nicht deinstallieren konnte; jetzt übernimmt Gimbo Stats beide |
| <picture><img src="https://img.shields.io/badge/Installation-0EA5E9?style=flat-square" alt="Installation"></picture> | Brach der Umzug der Einstellungen von Windows Stats mittendrin ab, galt er trotzdem als erledigt; jetzt versucht es der nächste Start erneut |
| <picture><img src="https://img.shields.io/badge/Updates-EF4444?style=flat-square" alt="Updates"></picture> | Ein Update wird erst angeboten, wenn seine Datei vollständig hochgeladen ist (vorher scheiterte es an der Prüfsumme) |
| <picture><img src="https://img.shields.io/badge/Kleinigkeiten-64748B?style=flat-square" alt="Kleinigkeiten"></picture> | Die Taskleisten-Erkennung gibt ihre UI-Automation-Objekte in der richtigen Reihenfolge frei, wenn eine Taskleiste verschwindet; im Protokoll keine Leerzeilen mehr |

</details>

## 3.0.3

- Arbeitsspeicher im Sensoren-Fenster: Riegel, deren Steckplätze Windows auf jedem Kanal gleich nennt (zweimal „DIMM 0“), heißen jetzt nach ihrem Kanal, etwa „Kanal A · 32 GB“ und „Kanal B · 32 GB“

## 3.0.2

- **Einstellungen neu geordnet**: neun Seiten mit Gruppen wie in den anderen Gimbo-Apps, neu sind die Seiten Taskleiste, Detailfenster sowie Updates und Info; abhängige Optionen stehen eingerückt darunter und sind ausgegraut, solange die übergeordnete aus ist
- **Einstellungsdatei** unter Updates und Info: öffnen, in eine Datei sichern, aus einer Sicherung wiederherstellen oder auf Werkseinstellungen zurücksetzen (die bisherige bleibt als `config.toml.bak`); Änderungen von Hand übernimmt Gimbo Stats beim Speichern, eine Datei mit Tippfehler lässt die Einstellungen, wie sie sind, und eine Benachrichtigung nennt die Stelle
- **Rechtsklickmenü aufgeräumt**: nur noch Einstellungen, Widgets, Datenstatistik, Laufwerke und Beenden, dazu „Update installieren“, wenn eines bereitliegt; was vorher im Menü einstellbar war, steht in den Einstellungen (Diagramm strecken bei senkrechter Taskleiste jetzt auf der Seite Widgets)
- Die Leiste erscheint auf Wunsch auf **allen Taskleisten**: Einstellungen > Taskleiste > „Auf allen Taskleisten anzeigen“ (dafür muss in Windows „Taskleiste auf allen Bildschirmen anzeigen“ an sein); jede Leiste öffnet ihre Popups auf ihrem Bildschirm, Ziehen und Anordnen geht auf der Haupttaskleiste
- Benachrichtigungen auf Wunsch **über Windows**: Einstellungen > Benachrichtigungen > „Windows-Benachrichtigungen“; sie bleiben im Benachrichtigungscenter und folgen den Windows-Einstellungen für Ton und „Nicht stören“, ein Klick öffnet wie bei der eigenen Karte das passende Fenster (nur mit der installierten Kopie, sonst bleibt es bei der eigenen Karte)
- Das Update aus der App kommt jetzt auch bei **Windows Stats 2.x** an: es holt Gimbo Stats und zieht dabei Einstellungen, Statistik und Autostart um, ohne Download von Hand

## 3.0.1

- Gimbo Stats lässt sich mit **winget** installieren: `winget install Hiarni.GimboStats` installiert für dein Konto wie `Install.cmd`, nur ohne Rückfragen; Updates kommen über `winget upgrade` oder wie bisher aus der App (das Paket wird bei Microsoft eingereicht und ist verfügbar, sobald es freigegeben ist)
- Unter Einstellungen > Apps steht nach einem Update aus der App die neue Version, damit winget und die Apps-Liste den richtigen Stand zeigen; als Herausgeber steht dort jetzt Hiarni

<details>
<summary><picture><img align="absmiddle" src="docs/badges/fix-de-2.svg" alt="2 Fehlerbehebungen – Liste anzeigen"></picture></summary>

<br>

| Bereich | Was jetzt besser ist |
|:--|:--|
| <picture><img src="https://img.shields.io/badge/Installation-0EA5E9?style=flat-square" alt="Installation"></picture> | Schlug die Installation mit `--install --quiet` fehl, endete sie trotzdem mit Exit-Code 0; jetzt mit 1, damit Skripte und winget den Fehler sehen |
| <picture><img src="https://img.shields.io/badge/Installation-0EA5E9?style=flat-square" alt="Installation"></picture> | Fehlte der Startmenü-Ordner (neues Benutzerprofil), entstand bei der Installation keine Verknüpfung; jetzt wird der Ordner angelegt |

</details>

## 3.0.0

- Windows Stats heißt jetzt **Gimbo Stats** und gehört zur Gimbo-Familie: neues Icon, neuer Name im Programm, in den Fenstern, bei der Installation und auf GitHub (`Hiarni/Gimbo-Stats`)
- Der erste Start übernimmt alles von Windows Stats: Einstellungen und Statistik ziehen nach `%APPDATA%\GimboStats` um, der Autostart und die Aufgabe für „Als Administrator starten“ zeigen auf Gimbo Stats, eine laufende alte Version wird beendet und alte Programmdateien im selben Ordner werden entfernt
- `Install.cmd` ersetzt eine alte Installation von Windows Stats samt Startmenü-Eintrag und Eintrag unter „Apps“

## 2.3.5

- Laufwerke, für die die Sensor-Bibliothek keine SMART-Werte hat, zeigen wieder die von Windows: seit 2.3.3 kamen sie nicht an, ebenso wenig der Hinweis, dass ein Laufwerk nicht antwortet
- Endet das Sensor-Hilfsprogramm, steht der Grund jetzt immer in `sensors.log`, auch wenn es sich selbst beendet hat

<details>
<summary><picture><img align="absmiddle" src="docs/badges/fix-de-16.svg" alt="16 Fehlerbehebungen – Liste anzeigen"></picture></summary>

<br>

| Bereich | Was jetzt besser ist |
|:--|:--|
| <picture><img src="https://img.shields.io/badge/Sensoren-F59E0B?style=flat-square" alt="Sensoren"></picture> | Die SMART-Abfrage über Windows lief an der Sperre vorbei und fragte alle Laufwerke gleichzeitig ab; jetzt kommt sie nacheinander mit den übrigen Lesevorgängen dran, mit Zeitlimit und höchstens einmal pro Minute |
| <picture><img src="https://img.shields.io/badge/Datentr%C3%A4ger-10B981?style=flat-square" alt="Datenträger"></picture> | Hing ein Laufwerk, zeigten die übrigen ihre alten Temperaturen weiter, als wären sie aktuell; jetzt verschwinden sie nach einer Minute ohne neue Messung |
| <picture><img src="https://img.shields.io/badge/Datentr%C3%A4ger-10B981?style=flat-square" alt="Datenträger"></picture> | Alte SMART-Werte blieben nach dem Schließen des Datenträger-Fensters gespeichert und galten weiter für Temperatur und Warnung; jetzt verfallen sie nach einer Minute |
| <picture><img src="https://img.shields.io/badge/Sensoren-F59E0B?style=flat-square" alt="Sensoren"></picture> | Ein Laufwerk konnte 7 Tage lang nur über Windows gelesen werden, obwohl gleichzeitig CPU oder Grafikkarte das Sensor-Hilfsprogramm beendet hatten; jetzt erst nach einem zweiten Absturz beim selben Laufwerk |
| <picture><img src="https://img.shields.io/badge/Sensoren-F59E0B?style=flat-square" alt="Sensoren"></picture> | Ein einzelner Fehler der SMART-Abfrage über Windows schaltete sie für das Laufwerk bis zum Neustart ab; jetzt wird beim nächsten Mal wieder gefragt |
| <picture><img src="https://img.shields.io/badge/Sensoren-F59E0B?style=flat-square" alt="Sensoren"></picture> | Die SMART-Werte von Windows konnten einem Laufwerk mit ähnlicher Geräte-ID zugeordnet werden |
| <picture><img src="https://img.shields.io/badge/Sensoren-F59E0B?style=flat-square" alt="Sensoren"></picture> | Das Sensor-Hilfsprogramm konnte beim Beenden abstürzen, wenn gerade ein Laufwerk gelesen wurde |
| <picture><img src="https://img.shields.io/badge/Sensoren-F59E0B?style=flat-square" alt="Sensoren"></picture> | Ein Absturz des Sensor-Hilfsprogramms wurde manchmal als Hänger gewertet, weil Gimbo Stats nicht auf seinen Exit-Code wartete |
| <picture><img src="https://img.shields.io/badge/Sensoren-F59E0B?style=flat-square" alt="Sensoren"></picture> | Beim Beenden konnte Gimbo Stats ohne Zeitlimit auf ein hängendes Sensor-Hilfsprogramm warten; jetzt höchstens 2 Sekunden |
| <picture><img src="https://img.shields.io/badge/Updates-EF4444?style=flat-square" alt="Updates"></picture> | Scheiterte beim Update das Ersetzen einer Datei, konnte die Programmdatei fehlen und Gimbo Stats nicht mehr starten; jetzt kommen die alten Dateien zurück |
| <picture><img src="https://img.shields.io/badge/Einstellungen-3B82F6?style=flat-square" alt="Einstellungen"></picture> | Eine alte Konfiguration mit einem ungültigen Wert übersprang ihre Umstellung (der alte Ping auf 1.1.1.1 blieb) |
| <picture><img src="https://img.shields.io/badge/Einstellungen-3B82F6?style=flat-square" alt="Einstellungen"></picture> | Ein Klick auf die Update-Meldung bei schon offenen Einstellungen ließ eine laufende Eingabe auf der vorigen Seite aktiv und zeigte die Updates-Seite verrutscht |
| <picture><img src="https://img.shields.io/badge/Detailfenster-EC4899?style=flat-square" alt="Detailfenster"></picture> | Datenträger-Tabelle: bei zwei gleichen Laufwerken wechselte das ausgeblendete, sobald eines warm wurde, und ausgeblendete Zeilen zählten bei „weitere Laufwerke“ mit |
| <picture><img src="https://img.shields.io/badge/Laufwerke-14B8A6?style=flat-square" alt="Laufwerke"></picture> | Statt eines Widerspruchs wie „Gut · 10 %“ gilt ein Attribut auf seinem Grenzwert jetzt als „Schlecht“, wie bei CrystalDiskInfo |
| <picture><img src="https://img.shields.io/badge/Laufwerke-14B8A6?style=flat-square" alt="Laufwerke"></picture> | Popup und Laufwerke-Fenster zeigten für dasselbe Laufwerk teils verschiedene Temperaturen |
| <picture><img src="https://img.shields.io/badge/Kleinigkeiten-64748B?style=flat-square" alt="Kleinigkeiten"></picture> | Akku-Widget: die Füllung passt sich der Anzeigeskalierung an, und die Farbe beim Laden ist dieselbe wie im Akku-Fenster |

</details>

## 2.3.4

- Neue Werkseinstellungen für neue Installationen: der Hinweis „Warum manche Werte fehlen“ im Sensoren-Fenster ist sichtbar, dazu eine neue Auswahl zuletzt benutzter Farben; bestehende Einstellungen bleiben, wie sie sind

## 2.3.3

- Das Sensor-Hilfsprogramm liest die Laufwerke nacheinander statt gleichzeitig: das gleichzeitige Lesen beendete es auf manchen PCs nach einigen Minuten
- Datenträger: neben „Vorsicht“ und „Schlecht“ steht jetzt auch ein Prozentwert, berechnet aus der Lebensdauer und auffälligen Sektoren (der Tooltip erklärt die Rechnung)
- Einstellungen: Updates haben eine eigene Seite in der Seitenleiste; wie viele Prozesse die Detailfenster zeigen, stellt ein Schieberegler ein (1–20, ab Werk 5)
- Akku-Fenster und Akku-Widget in den Farben der übrigen Fenster

<details>
<summary><picture><img align="absmiddle" src="docs/badges/fix-de-6.svg" alt="6 Fehlerbehebungen – Liste anzeigen"></picture></summary>

<br>

| Bereich | Was jetzt besser ist |
|:--|:--|
| <picture><img src="https://img.shields.io/badge/Datentr%C3%A4ger-10B981?style=flat-square" alt="Datenträger"></picture> | Seit 2.3.0 fehlte die Temperatur vieler Laufwerke: Laufwerke, die gerade gelesen wurden, ließ das Sensor-Hilfsprogramm aus |
| <picture><img src="https://img.shields.io/badge/Sensoren-F59E0B?style=flat-square" alt="Sensoren"></picture> | Ein Laufwerk galt als Absturzursache und wurde 7 Tage nur über Windows gelesen, auch wenn das Sensor-Hilfsprogramm gar nicht abgestürzt war; jetzt zählen nur echte Abstürze, alte Markierungen werden verworfen |
| <picture><img src="https://img.shields.io/badge/Sensoren-F59E0B?style=flat-square" alt="Sensoren"></picture> | Lieferte die Sensor-Bibliothek einmal keine SMART-Werte, blieb das Laufwerk für immer bei Windows und zeigte oft gar keine; jetzt wird jedes Mal zuerst die Bibliothek gefragt |
| <picture><img src="https://img.shields.io/badge/Datentr%C3%A4ger-10B981?style=flat-square" alt="Datenträger"></picture> | Laufwerke, die nur über Windows gelesen werden, zeigen ihre Temperatur aus den SMART-Werten |
| <picture><img src="https://img.shields.io/badge/Sensoren-F59E0B?style=flat-square" alt="Sensoren"></picture> | Ein Absturz des Sensor-Hilfsprogramms steht jetzt mit Grund in `sensors.log` |
| <picture><img src="https://img.shields.io/badge/Einstellungen-3B82F6?style=flat-square" alt="Einstellungen"></picture> | Auf kurzen Einstellungsseiten lag der GitHub-Link über den Menüpunkten |

</details>

## 2.3.2

- Das Sensor-Hilfsprogramm beendet sich nicht mehr unbemerkt: Treiber oder Bibliothek können seine Verbindung zu Gimbo Stats nicht mehr schließen, jeder unerwartete Abbruch steht mit Grund in `sensors.log`
- README mit neuem Titelbild: CPU- und Datenträger-Fenster über der Leiste

<details>
<summary><picture><img align="absmiddle" src="docs/badges/fix-de-3.svg" alt="3 Fehlerbehebungen – Liste anzeigen"></picture></summary>

<br>

| Bereich | Was jetzt besser ist |
|:--|:--|
| <picture><img src="https://img.shields.io/badge/Sensoren-F59E0B?style=flat-square" alt="Sensoren"></picture> | Auf manchen PCs (etwa mit gesperrtem BitLocker-Laufwerk) endete das Sensor-Hilfsprogramm kurz nach dem Start mit Exit-Code 0 und startete immer wieder neu |
| <picture><img src="https://img.shields.io/badge/Sensoren-F59E0B?style=flat-square" alt="Sensoren"></picture> | Ein falsches Signal „Gimbo Stats beendet“ beendet das Sensor-Hilfsprogramm nicht mehr: es prüft zuerst, ob Gimbo Stats noch läuft |
| <picture><img src="https://img.shields.io/badge/Sensoren-F59E0B?style=flat-square" alt="Sensoren"></picture> | Ein Lesefehler eines Geräts kostet nur noch diese eine Runde und steht einmal in `sensors.log` |

</details>

## 2.3.1

- Laufwerke, auf die Windows nicht zugreifen kann (etwa ein gesperrtes BitLocker-Laufwerk), beenden das Sensor-Hilfsprogramm nicht mehr

<details>
<summary><picture><img align="absmiddle" src="docs/badges/fix-de-3.svg" alt="3 Fehlerbehebungen – Liste anzeigen"></picture></summary>

<br>

| Bereich | Was jetzt besser ist |
|:--|:--|
| <picture><img src="https://img.shields.io/badge/Sensoren-F59E0B?style=flat-square" alt="Sensoren"></picture> | Ein Lesefehler eines Laufwerks galt als Verbindungsabbruch: das Sensor-Hilfsprogramm beendete sich und startete immer wieder neu |
| <picture><img src="https://img.shields.io/badge/Sensoren-F59E0B?style=flat-square" alt="Sensoren"></picture> | Wurde das Sensor-Hilfsprogramm normal beendet (etwa beim Neustart mit Administratorrechten), während es Laufwerke las, galten alle als Absturzursache und wurden 7 Tage nur über Windows gelesen; diese Markierungen werden verworfen |
| <picture><img src="https://img.shields.io/badge/Sensoren-F59E0B?style=flat-square" alt="Sensoren"></picture> | Nach einem echten Absturz wird das Laufwerk, das ihn auslöste, genau bestimmt: das erste Lesen jedes Laufwerks läuft einzeln; Grund und Exit-Code stehen im Log |

</details>

## 2.3.0

- Datenträger: unter Einstellungen > Darstellung wählbar, welche Laufwerke das Fenster zeigt und wie viele (1–16); weitere lassen sich aufklappen, Laufwerke mit Warnung stehen immer oben
- Das Sensor-Hilfsprogramm liest jedes Laufwerk für sich: ein schlafendes oder hängendes Laufwerk hält die übrigen Werte nicht mehr auf und zeigt „Keine Antwort“
- SMART auch dort, wo die Sensor-Bibliothek scheitert: die Werte von SATA-Laufwerken kommen dann direkt von Windows; den Grund nennt `sensors.log`

<details>
<summary><picture><img align="absmiddle" src="docs/badges/fix-de-1.svg" alt="1 Fehlerbehebung – Liste anzeigen"></picture></summary>

<br>

| Bereich | Was jetzt besser ist |
|:--|:--|
| <picture><img src="https://img.shields.io/badge/Sensoren-F59E0B?style=flat-square" alt="Sensoren"></picture> | Das Sensor-Hilfsprogramm blieb beim Lesen mancher Laufwerke hängen oder stürzte ab (etwa bei einer WD10EZEX) und wurde immer wieder neu gestartet; alle erweiterten Sensorwerte fielen dabei kurz aus |

</details>

## 2.2.0

- Datenträger mit mehreren Laufwerken als breite Tabelle: je Laufwerk Partitionen mit Füllstand, Temperatur, Lesen/Schreiben und eine eigene SMART-Spalte mit Zustand, Lebensdauer, Betriebsstunden und „Details ›“ zum Laufwerke-Fenster
- Einstellungen, Statistik und Laufwerke öffnen kompakter: Ihre eigene Fenstergröße bleibt gespeichert, ohne sie höchstens 70 % der Bildschirmhöhe

<details>
<summary><picture><img align="absmiddle" src="docs/badges/fix-de-3.svg" alt="3 Fehlerbehebungen – Liste anzeigen"></picture></summary>

<br>

| Bereich | Was jetzt besser ist |
|:--|:--|
| <picture><img src="https://img.shields.io/badge/Fenster-0EA5E9?style=flat-square" alt="Fenster"></picture> | Einstellungen, Statistik und Laufwerke nahmen beim Öffnen die ganze Bildschirmhöhe ein und vergaßen die selbst eingestellte Größe; Größen aus 2.1.0 werden einmal zurückgesetzt |
| <picture><img src="https://img.shields.io/badge/Einstellungen-3B82F6?style=flat-square" alt="Einstellungen"></picture> | Der Wechsel zu einer längeren Seite vergrößert das Fenster nicht mehr, sie scrollt stattdessen |
| <picture><img src="https://img.shields.io/badge/Laufwerke-14B8A6?style=flat-square" alt="Laufwerke"></picture> | SMART-Zustand „Unbekannt“ bei Laufwerken ohne eigene Bewertung: jetzt aus den Werten ermittelt (Gut, Vorsicht bei auffälligen Sektoren oder wenig Lebensdauer, Schlecht bei erreichter Grenze) |

</details>

## 2.1.0

- Updates: Einstellungen > Allgemein zeigt die Version, sucht auf GitHub nach einer neuen und installiert sie per Klick (gegen die SHA-256-Prüfsumme geprüft, danach Neustart); ab Werk einmal am Tag automatisch, sobald kein Fenster offen ist (abschaltbar)
- Einstellungen, Statistik und Laufwerke öffnen so hoch wie ihr Inhalt; reicht der Bildschirm nicht, erscheint eine schmale Bildlaufleiste, auch in den Detailfenstern
- Eigene Textfarben greifen jetzt einheitlich: „Werte in den Fenstern“ für alle Messwerte, Ø/Min/Max für alle Durchschnitte und Extremwerte, Empfangen/Gesendet überall im Netzwerk
- Neuer Abschnitt „Über“ unter Einstellungen > Allgemein mit Lizenz, Drittanbieter-Hinweisen und Projektseite; unten in der Navigation der Einstellungen ein Link zu GitHub, ein Klick auf die Version öffnet ihre Neuerungen

<details>
<summary><picture><img align="absmiddle" src="docs/badges/fix-de-7.svg" alt="7 Fehlerbehebungen – Liste anzeigen"></picture></summary>

<br>

| Bereich | Was jetzt besser ist |
|:--|:--|
| <picture><img src="https://img.shields.io/badge/Detailfenster-EC4899?style=flat-square" alt="Detailfenster"></picture> | Ein Detailfenster, das höher als der Platz über der Taskleiste ist (große Schrift, viele Laufwerke), wird nicht mehr unten abgeschnitten, sondern lässt sich scrollen |
| <picture><img src="https://img.shields.io/badge/Detailfenster-EC4899?style=flat-square" alt="Detailfenster"></picture> | System, Benutzer, Leerlauf, Zugesichert, Dateicache, Prozesswerte, Adressen, Lüfter, Latenz und Takte unter Sensoren nehmen die Farbe „Werte in den Fenstern“ an wie die übrigen Messwerte |
| <picture><img src="https://img.shields.io/badge/Detailfenster-EC4899?style=flat-square" alt="Detailfenster"></picture> | Datenverkehr und Raten der Schnittstellen im Netzwerk-Fenster in den Farben für Empfangen und Gesendet; Grafikspeicher-Budget als feste Größe neutral |
| <picture><img src="https://img.shields.io/badge/Datenstatistik-8B5CF6?style=flat-square" alt="Datenstatistik"></picture> | Heute, Diesen Monat und Gesamt in derselben Farbe, Ø pro Tag in der Farbe der Durchschnitte; Stärkster Tag und Verteilung nach Adapter ebenfalls eingefärbt |
| <picture><img src="https://img.shields.io/badge/Laufwerke-14B8A6?style=flat-square" alt="Laufwerke"></picture> | Partitionen: nur der freie Platz in der Wertfarbe statt der ganzen Zeile; SMART-Tabelle mit „Schlechtester“ in der Farbe für Min./Max. und der Grenze in Grau |
| <picture><img src="https://img.shields.io/badge/Einstellungen-3B82F6?style=flat-square" alt="Einstellungen"></picture> | Der Farbwähler beginnt bei der Farbe, die „Automatisch“ zeigt (bei den Werten und bei Ø/Min/Max waren sie vertauscht) |
| <picture><img src="https://img.shields.io/badge/Fenster-0EA5E9?style=flat-square" alt="Fenster"></picture> | Statistik, Laufwerke und Einstellungen öffnen an der gespeicherten Stelle, aber so hoch wie ihre Seite, und bleiben auf dem Bildschirm, auf dem sie liegen |

</details>

## 2.0.0

- Datenträger neu geordnet: eine Karte je Laufwerk mit seinen Laufwerksbuchstaben, Temperatur, Lesen/Schreiben und SMART-Zustand
- Neues Fenster „Laufwerke“ (Laufwerksdetails öffnen): Zustand, Lebensdauer, Temperatur mit Grenzen, Betriebsstunden, gelesene und geschriebene Daten, Partitionen und alle SMART-Werte als Tabelle (etwa neu zugewiesene Sektoren), jeder mit Erklärung beim Darüberfahren
- Detailfenster werden breiter statt Texte mit „…“ abzuschneiden, auch bei großer Schrift; Hinweise wie „Warum fehlen Werte?“ sind ab Werk ausgeblendet (unter „Anpassen“ wieder einblendbar)
- Ruhigere Farben: Werte einheitlich, Farbe nur für Wichtiges, Warnungen zweistufig (orange, dann rot) für Temperaturen, Auslastung, volle Laufwerke, Akku und SMART
- CPU- und GPU-Takt sowie Speichertakt mit Durchschnitt und Höchstwert, auch unter Sensoren
- Deutlich sparsamer: das Sensor-Hilfsprogramm liest nur, was gerade zu sehen ist (Mainboard, Speicher, Laufwerke und SMART nur bei offenem Fenster); Hauptprogramm unter 1 % eines Kerns
- Fenstergröße und -position von Statistik und Einstellungen bleiben gespeichert
- „Seit Gimbo Stats läuft“ heißt jetzt „Seit“ mit Datum und Uhrzeit des Starts

<details>
<summary><picture><img align="absmiddle" src="docs/badges/fix-de-2.svg" alt="2 Fehlerbehebungen – Liste anzeigen"></picture></summary>

<br>

| Bereich | Was jetzt besser ist |
|:--|:--|
| <picture><img src="https://img.shields.io/badge/Sensoren-F59E0B?style=flat-square" alt="Sensoren"></picture> | VRAM zeigt denselben belegten Grafikspeicher wie das GPU-Fenster und der Task-Manager statt eines höheren Werts mit Treiber-Reserven |
| <picture><img src="https://img.shields.io/badge/Datenstatistik-8B5CF6?style=flat-square" alt="Datenstatistik"></picture> | Nur die Gesamtsumme oben ist hervorgehoben; Heute, Diesen Monat und Durchschnitt stehen in normaler Textfarbe |

</details>

## 1.4.7

- Arbeitsspeicher in denselben Farben: Belegung in der Farbe der Nebenwerte (bei hoher Last weiter in den Warnfarben), Belegt rot, Frei blau
- Datenstatistik: die großen Mengen in den Kacheln oben sowie Datum und Uhrzeit der höchsten Empfangs- und Senderate in der Farbe der Nebenwerte

## 1.4.6

- Farben wie in den Diagrammen: Lesen und Schreiben je Laufwerk, die Gesamtsumme im Datenverkehr, der Durchsatz der Schnittstellen sowie VRAM und Grafikspeicher (belegt blau, Budget bzw. gesamt rot); aktuelle Watt überall rot
- Schnittstellen zeigen den aktuellen Durchsatz vor der Verbindungsgeschwindigkeit, etwa „12,5 Mbit/s von 1 Gbit/s“
- Sensoren: aktuelle Temperaturen und Speicher-Timings in der Farbe der Nebenwerte, „1T“ in normaler Farbe
- Akku in denselben Farben: Lade- und Restzeit in der Farbe der Nebenwerte mit der Uhrzeit in Rot, Lade- und Entladeleistung sowie Ø Verbrauch rot, Verbraucht in der Farbe für Ø/Min/Max, Kapazität jetzt blau und neu rot

<details>
<summary><picture><img align="absmiddle" src="docs/badges/fix-de-1.svg" alt="1 Fehlerbehebung – Liste anzeigen"></picture></summary>

<br>

| Bereich | Was jetzt besser ist |
|:--|:--|
| <picture><img src="https://img.shields.io/badge/GPU-3B82F6?style=flat-square" alt="GPU"></picture> | Grafikspeicher „Belegt“ zeigt den Speicher aller Programme (wie „Dedizierter GPU-Speicher“ im Task-Manager) statt ständig 0 KB |

</details>

## 1.4.5

- Eigene Farbe für Durchschnitt, Min. und Max. (Einstellungen > Darstellung > Textfarben), gilt für alle Ø-, Min.- und Max.-Werte; ab Werk die normale Textfarbe
- Die Farbe der Nebenwerte färbt jetzt die aktuellen Werte in den Tabellen, im Datenträger-Fenster Temperatur und Lese-/Schreibrate und im Netzwerk-Fenster nur noch die Gesamtsumme; Beschreibungen, Heute und Dieser Monat bleiben in normaler Farbe
- Datenstatistik: höchste Rate empfangen und gesendet zusätzlich in Mbit/s, etwa „69,3 MB/s (581 Mbit/s)“

<details>
<summary><picture><img align="absmiddle" src="docs/badges/fix-de-2.svg" alt="2 Fehlerbehebungen – Liste anzeigen"></picture></summary>

<br>

| Bereich | Was jetzt besser ist |
|:--|:--|
| <picture><img src="https://img.shields.io/badge/Datentr%C3%A4ger-10B981?style=flat-square" alt="Datenträger"></picture> | Das Datenträger-Fenster zeigt die Temperatur jedes Laufwerks, das auch unter Sensoren eine hat (SMART-Wert des Sensor-Helfers, zugeordnet nach Laufwerksnummer) |
| <picture><img src="https://img.shields.io/badge/Datentr%C3%A4ger-10B981?style=flat-square" alt="Datenträger"></picture> | Eine einzelne ausgelassene Messung lässt die Temperatur nicht mehr kurz verschwinden |

</details>

## 1.4.4

- Datenträger-Fenster ruhiger: die Prozessliste hat wie bei CPU und Arbeitsspeicher eine feste Anzahl Zeilen, und Programme bleiben nach dem letzten Lesen oder Schreiben noch einige Sekunden stehen

## 1.4.3

- Datenstatistik zuverlässiger: Blättern vor den ersten gezählten Tag ist sicher, und das Fenster öffnet ohne Flackern

<details>
<summary><picture><img align="absmiddle" src="docs/badges/fix-de-3.svg" alt="3 Fehlerbehebungen – Liste anzeigen"></picture></summary>

<br>

| Bereich | Was jetzt besser ist |
|:--|:--|
| <picture><img src="https://img.shields.io/badge/Datenstatistik-F59E0B?style=flat-square" alt="Datenstatistik"></picture> | Der Pfeil ‹ vor den ersten gezählten Tag lässt das Programm nicht mehr abstürzen; der Zeitraum erscheint einfach leer |
| <picture><img src="https://img.shields.io/badge/Datenstatistik-F59E0B?style=flat-square" alt="Datenstatistik"></picture> | Das Fenster öffnet gleich in der passenden Höhe, ohne weiße oder schwarze Fläche am unteren Rand |
| <picture><img src="https://img.shields.io/badge/Datenstatistik-F59E0B?style=flat-square" alt="Datenstatistik"></picture> | „Ø pro Tag“ zeigt vor dem ersten gezählten Tag „Keine Daten“ und bei einem Tag „über 1 Tag“ statt „über 1 Tage“ |

</details>

## 1.4.2

- Aufgeräumtes Rechtsklick-Menü: nur noch Einstellungen, die neue Datenstatistik, die Widgets je Modul, Konfiguration öffnen oder neu laden und Beenden; alles andere steht in den Einstellungen

## 1.4.1

- Neue Standardeinstellungen für frische Installationen: größere Texte (Taskleiste 120 %, Detail- und Statistikfenster 115 %), mehr Abstand in der Taskleiste, breitere Diagramme und Nebenwerte in Orange
- „Als Administrator starten“ und die externe IP sind ab Werk an; beides lässt sich in den Einstellungen abschalten

## 1.4.0

- Detailfenster anpassen: über „Anpassen“ oben rechts jeden Teil einzeln aus- und wieder einblenden, ob Abschnitt, Zeile, Diagramm, Tabellenzeile oder Hinweis
- Abstände in der Taskleiste einstellbar: zwischen den Anzeigen sowie Rand links und rechts, per Schieberegler oder genau mit − und +
- Die eigene Farbe für Nebenwerte färbt nur noch Werte wie Ø, Min. und Max., Temperaturen, Lese- und Schreibraten oder Watt; Beschriftungen und Hinweise bleiben grau

## 1.3.0

- Textgröße getrennt einstellbar: Taskleiste, Detailfenster, Statistikfenster und Benachrichtigungen, dazu Überschriften und kleine Texte für sich
- Detailfenster, Statistikfenster und Benachrichtigungen wachsen mit ihrer Textgröße als Ganzes, damit nichts gequetscht wird
- Eigene Kurznamen für Prozessor und Grafikkarte, etwa „Ryzen 7“ oder „RTX 4070“, als Überschrift; die volle Bezeichnung bleibt darunter
- Eigene Farben mit Farbwähler (Farbfeld, Farbton, Hex-Code, zuletzt benutzte Farben) für die Akzentfarbe und für jedes Modul
- Neue Textfarben für die Werte in der Taskleiste und für kleine Texte und Beschriftungen, dazu eigene Farben für Empfangen und Gesendet

## 1.2.0

- Akku-Fenster neu: Ladestand mit Verlauf der letzten 3 Stunden, Zeit bis voll beim Laden und Restlaufzeit im Akkubetrieb, jeweils mit Uhrzeit
- Lade- und Entladeleistung mit Tabelle Aktuell · Ø · Min. · Max., dazu Spannung und Energiesparmodus
- „Seit dem Ausstecken“: Laufzeit, verbrauchte Prozent und Wh, Ø-Verbrauch und wie lange ein voller Akku reicht
- Akku-Zustand: Gesundheit mit Bewertung, Verschleiß, Kapazität jetzt und neu, Ladezyklen, Hersteller, Herstellungsdatum und Temperatur
- Neue Benachrichtigung „Akku geladen“: meldet beim Laden einen frei wählbaren Stand (z. B. 80 %), ab Werk aus

## 1.1.0

- Keine Beta mehr: die erste fertige Version
- Netzwerk-Fenster mit interner IP und Gateway; die externe IP nur auf Wunsch (ein Klick auf „Abrufen“, fragt Cloudflare 1.1.1.1, nur solange das Fenster offen ist)
- Datenverkehr seit dem Start, heute, diesen Monat und insgesamt, lokal gespeichert
- Neues Statistikfenster für den Datenverkehr: Tag, Woche, Monat, Jahr oder gesamt, eigener Zeitraum per Ziehen im Diagramm, Filter nach Adapter und Richtung, Balken, Linie oder Tabelle, Monatsübersicht, Rekorde, Verteilung nach Adapter und CSV-Export
- Optionale Datenvolumen-Warnung: Monatsgrenze und Stichtag frei wählbar, Hinweis bei 80 und 100 %
- CPU- und GPU-Fenster mit Tabelle Aktuell · Ø · Min. · Max. seit dem Start für Last, Temperatur, Verbrauch und mehr
- Speichermodule unter Sensoren: Steckplatz und Kanal, Hersteller, aktive Timings (CL, tRCD, tRP, tRAS, Command Rate), JEDEC-Standardwerte und Temperatur
- Alle Detailfenster neu gegliedert in Gruppen und nur so hoch wie ihr Inhalt
- Datenträger-Fenster nach Laufwerksbuchstaben benannt, das Modell steht im Tooltip
- Zweizeilige Widgets in der Taskleiste haben überall den gleichen, ruhigeren Zeilenabstand

<details>
<summary><picture><img align="absmiddle" src="docs/badges/fix-de-7.svg" alt="7 Fehlerbehebungen – Liste anzeigen"></picture></summary>

<br>

| Bereich | Was jetzt besser ist |
|:--|:--|
| <picture><img src="https://img.shields.io/badge/Datentr%C3%A4ger-10B981?style=flat-square" alt="Datenträger"></picture> | Ein Laufwerk, das über mehrere Datenträger reicht (übergreifendes oder Stripeset-Volume), erscheint bei jedem seiner Datenträger statt gar nicht |
| <picture><img src="https://img.shields.io/badge/Sensoren-8B5CF6?style=flat-square" alt="Sensoren"></picture> | Gleich benannte Steckplätze („DIMM 0“) auf mehreren Kanälen sind durch den Kanal unterscheidbar |
| <picture><img src="https://img.shields.io/badge/Sensoren-8B5CF6?style=flat-square" alt="Sensoren"></picture> | Speichergrößen ganzer Gigabyte erscheinen als „32 GB“ statt „32.0 GB“ |
| <picture><img src="https://img.shields.io/badge/Sensoren-8B5CF6?style=flat-square" alt="Sensoren"></picture> | Trägt die Firmware keinen Hersteller ein, kommt er aus dem SPD-Chip des Moduls |
| <picture><img src="https://img.shields.io/badge/Detailfenster-EC4899?style=flat-square" alt="Detailfenster"></picture> | Prozesslisten lassen keine leeren Zeilen mehr frei, wenn weniger Prozesse laufen |
| <picture><img src="https://img.shields.io/badge/Detailfenster-EC4899?style=flat-square" alt="Detailfenster"></picture> | Werte, die Administratorrechte brauchen, sagen das, statt leer zu bleiben |
| <picture><img src="https://img.shields.io/badge/Fenster-3B82F6?style=flat-square" alt="Fenster"></picture> | Einstellungs- und Statistikfenster zeigen das Programmsymbol in der Titelleiste, bei Alt+Tab und in der Taskleiste |

</details>

## 1.0.0-beta

- Erste eigene Version, aufgebaut auf windows-stats 0.1.8 von husodrn46
- Neues Sensoren-Fenster: CPU, GPU, Mainboard, Speichermodule und Laufwerke in Gruppen, jeder Wert mit Durchschnitt und Höchstwert seit dem Start
- LibreHardwareMonitor lässt sich in den Einstellungen aktualisieren: nur auf Knopfdruck, mit SHA-512-Prüfung, Selbsttest und automatischem Zurückrollen
- Schlanker: Update-Prüfung, KI-Funktionen und das Über-Fenster sind entfernt, nur noch Deutsch und Englisch
- Neue Option „Als Administrator starten“ für alle Sensoren; mit Windows startet es dann über die Aufgabenplanung, ohne Nachfrage; liegt es in einem für das Konto beschreibbaren Ordner, warnt es vorher
- Neue Grundeinstellung: Widgets links mit Temperatur, CPU, GPU, Arbeitsspeicher, Datenträger und Netzwerk, Akzent Lila, größere Schrift und Balken, erweiterte Sensoren an
- Neues Programmsymbol und eigene Versionsinfo
- Benachrichtigungen warten, solange ein Vollbildspiel, eine Präsentation oder „Nicht stören“ läuft
- Mit Administratorrechten über die Aufgabenplanung gestartet, liefert das Sensor-Hilfsprogramm CPU-Temperatur, Leistung und Mainboard-Werte; die Hinweistexte erklären das jetzt richtig

<details>
<summary><picture><img align="absmiddle" src="docs/badges/fix-de-30.svg" alt="30 Fehlerbehebungen – Liste anzeigen"></picture></summary>

<br>

| Bereich | Was jetzt besser ist |
|:--|:--|
| <picture><img src="https://img.shields.io/badge/Sensoren-8B5CF6?style=flat-square" alt="Sensoren"></picture> | Das Sensor-Hilfsprogramm endet immer zusammen mit Gimbo Stats, auch nach einem Absturz |
| <picture><img src="https://img.shields.io/badge/Sensoren-8B5CF6?style=flat-square" alt="Sensoren"></picture> | Ein hängendes Sensor-Hilfsprogramm wird erkannt und neu gestartet, statt alte Werte als aktuell zu zeigen |
| <picture><img src="https://img.shields.io/badge/Sensoren-8B5CF6?style=flat-square" alt="Sensoren"></picture> | Fällt ein einzelnes Gerät aus, liefern die übrigen Sensoren weiter |
| <picture><img src="https://img.shields.io/badge/Sensoren-8B5CF6?style=flat-square" alt="Sensoren"></picture> | Ein neues Aktualisierungsintervall übernimmt das Sensor-Hilfsprogramm sofort |
| <picture><img src="https://img.shields.io/badge/Sensoren-8B5CF6?style=flat-square" alt="Sensoren"></picture> | Ohne .NET Framework 4.8 wird das Hilfsprogramm nicht gestartet, statt bei jedem Start einen Download anzubieten |
| <picture><img src="https://img.shields.io/badge/Sensoren-8B5CF6?style=flat-square" alt="Sensoren"></picture> | Taskleiste und Sensoren-Fenster zeigen denselben CPU-Fühler; der rückwärts zählende Abstand zu TjMax gilt nie als Temperatur |
| <picture><img src="https://img.shields.io/badge/Sensoren-8B5CF6?style=flat-square" alt="Sensoren"></picture> | Fehlt der GPU im Hilfsprogramm die Kerntemperatur, erscheint die des Grafiktreibers |
| <picture><img src="https://img.shields.io/badge/Detailfenster-EC4899?style=flat-square" alt="Detailfenster"></picture> | Detailfenster werden nie höher als der Bildschirm und öffnen auf dem Monitor des angeklickten Widgets |
| <picture><img src="https://img.shields.io/badge/Detailfenster-EC4899?style=flat-square" alt="Detailfenster"></picture> | Angeheftete Prozesse verschwinden nicht mehr, wenn die Prozessliste kürzer wird |
| <picture><img src="https://img.shields.io/badge/Detailfenster-EC4899?style=flat-square" alt="Detailfenster"></picture> | Die Kerntakte stehen bei den richtigen Kernen |
| <picture><img src="https://img.shields.io/badge/Taskleiste-F59E0B?style=flat-square" alt="Taskleiste"></picture> | Nach einem Neustart des Explorers bleibt keine alte Leiste zurück, Zeigen und Ziehen beginnen sauber |
| <picture><img src="https://img.shields.io/badge/Taskleiste-F59E0B?style=flat-square" alt="Taskleiste"></picture> | Ein Vollbildprogramm auf einem anderen Monitor blendet die Leiste nicht mehr aus |
| <picture><img src="https://img.shields.io/badge/Taskleiste-F59E0B?style=flat-square" alt="Taskleiste"></picture> | Windows 10: Die Leiste auf der linken Seite sitzt wieder an der richtigen Stelle |
| <picture><img src="https://img.shields.io/badge/Datentr%C3%A4ger-10B981?style=flat-square" alt="Datenträger"></picture> | Zwei baugleiche Laufwerke lassen sich getrennt ein- und ausschalten |
| <picture><img src="https://img.shields.io/badge/Datentr%C3%A4ger-10B981?style=flat-square" alt="Datenträger"></picture> | Festplatten im Ruhezustand werden für die Temperatur nicht mehr aufgeweckt |
| <picture><img src="https://img.shields.io/badge/Datentr%C3%A4ger-10B981?style=flat-square" alt="Datenträger"></picture> | Ein entferntes Laufwerk zeigt keine alten Zahlen, ein Laufwerkswechsel misst ohne Neuaufbau weiter |
| <picture><img src="https://img.shields.io/badge/GPU-D946EF?style=flat-square" alt="GPU"></picture> | Die GPU-Last wird je Engine richtig zusammengezählt |
| <picture><img src="https://img.shields.io/badge/Einstellungen-3B82F6?style=flat-square" alt="Einstellungen"></picture> | Ein ungültiger Wert in der Konfiguration verwirft nur sich selbst, nicht alle Einstellungen; eine gerade gesperrte Datei wird nicht überschrieben |
| <picture><img src="https://img.shields.io/badge/Einstellungen-3B82F6?style=flat-square" alt="Einstellungen"></picture> | Die Konfiguration übersteht einen Stromausfall beim Speichern |
| <picture><img src="https://img.shields.io/badge/Einstellungen-3B82F6?style=flat-square" alt="Einstellungen"></picture> | Das Einstellungsfenster passt auf kleine Bildschirme, und zu schmal gezogen überlappen die Benachrichtigungs-Zeilen nicht mehr |
| <picture><img src="https://img.shields.io/badge/Einstellungen-3B82F6?style=flat-square" alt="Einstellungen"></picture> | Touchpads scrollen in den Einstellungen gleichmäßig |
| <picture><img src="https://img.shields.io/badge/Einstellungen-3B82F6?style=flat-square" alt="Einstellungen"></picture> | Während das Sprachmenü offen ist, laufen die Messwerte weiter |
| <picture><img src="https://img.shields.io/badge/Benachrichtigungen-E5A00D?style=flat-square" alt="Benachrichtigungen"></picture> | Eine gemeldete Warnung kommt nicht erneut, nur weil ein Wert kurz fehlte |
| <picture><img src="https://img.shields.io/badge/Installation-0EA5E9?style=flat-square" alt="Installation"></picture> | Installieren wartet, bis die laufende Instanz wirklich beendet ist, und versucht gesperrte Dateien erneut |
| <picture><img src="https://img.shields.io/badge/Installation-0EA5E9?style=flat-square" alt="Installation"></picture> | Deinstallieren entfernt den Programmordner zuverlässig, auch wenn die Meldung länger offen bleibt |
| <picture><img src="https://img.shields.io/badge/Leistung-14B8A6?style=flat-square" alt="Leistung"></picture> | Texte, Formen und Programmsymbole werden zwischengespeichert: weniger CPU beim Zeichnen |
| <picture><img src="https://img.shields.io/badge/Leistung-14B8A6?style=flat-square" alt="Leistung"></picture> | Die Protokolldatei bleibt auch im Dauerbetrieb klein |
| <picture><img src="https://img.shields.io/badge/Kleinigkeiten-64748B?style=flat-square" alt="Kleinigkeiten"></picture> | Akku: Eine unbekannte Lade- oder Entladerate zeigt keinen Unsinn mehr |
| <picture><img src="https://img.shields.io/badge/Kleinigkeiten-64748B?style=flat-square" alt="Kleinigkeiten"></picture> | Latenzmessung: Ein Host, der anfangs nicht auflösbar war, wird regelmäßig neu gesucht |
| <picture><img src="https://img.shields.io/badge/Kleinigkeiten-64748B?style=flat-square" alt="Kleinigkeiten"></picture> | Nach dem Standby wird nur einmal neu gemessen |

</details>

