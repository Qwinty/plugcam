<p align="center">
  <img src="../../src-tauri/icons/128x128@2x.png" width="112" height="112" alt="Plugcam-Logo">
</p>

<h1 align="center">Plugcam</h1>

<p align="center">
  <b>Grafische Desktop-App (GUI): Dein Android-Smartphone als Webcam und Mikrofon für Windows und Linux.</b><br>
  USB oder WLAN, ein Knopf. Keine App auf dem Smartphone, keine Kommandozeile, kein OBS, keine Wasserzeichen.<br>
  Eine kostenlose Open-Source-Alternative zu DroidCam, Iriun, iVCam und WO Mic.
</p>

<p align="center">
  <a href="https://github.com/Qwinty/plugcam/releases/latest"><img src="https://img.shields.io/github/v/release/Qwinty/plugcam?include_prereleases&label=download&color=0a64c2" alt="Download"></a>
  <a href="https://qwinty.github.io/plugcam/de/"><img src="https://img.shields.io/badge/website-qwinty.github.io-0a64c2" alt="Website"></a>
  <img src="https://img.shields.io/badge/Windows-10%20%7C%2011-0a64c2" alt="Windows 10 und 11">
  <img src="https://img.shields.io/badge/Linux-x86--64-0a64c2" alt="Linux, x86-64">
  <img src="https://img.shields.io/badge/Android-12%2B%20(mic%2011%2B)-3ddc84" alt="Android 12+ (Mikrofon 11+)">
  <a href="../../LICENSE"><img src="https://img.shields.io/github/license/Qwinty/plugcam?color=555" alt="Lizenz: Apache-2.0"></a>
</p>

<p align="center">
  <a href="#loslegen">Loslegen</a> ·
  <a href="#dokumentation">Dokumentation</a> ·
  <a href="#im-vergleich">Vergleich</a> ·
  <a href="#problembehebung">Hilfe</a> ·
  <a href="../../README.md#build-from-source">Quellcode &amp; Mitwirken</a>
</p>

<p align="center">
  <a href="../../README.md">English</a> ·
  <a href="README.ru.md">Русский</a> ·
  <b>Deutsch</b> ·
  <a href="README.es.md">Español</a> ·
  <a href="README.fr.md">Français</a> ·
  <a href="README.pt-BR.md">Português</a> ·
  <a href="README.zh-CN.md">简体中文</a> ·
  <a href="README.ja.md">日本語</a>
</p>

<p align="center">
  <img src="https://github.com/user-attachments/assets/210a2276-381a-4d6c-aeb7-60f995049b4e" width="800" alt="Plugcam-Demo: Kamera einschalten, Zoom, Zuschnitt, Seitenverhältnisse und Smartphone-Mikrofon">
</p>

<details>
<summary>Vollständige Demo mit 30 fps ansehen (0:34)</summary>

https://github.com/user-attachments/assets/6d505b68-8ea7-4996-96c7-9bba302664ec

</details>

<table>
  <tr><td><b>Nichts auf dem Smartphone installieren</b></td><td>Keine APK, kein Root: spricht per USB-Debugging mit Android, startet den Kameraserver von <a href="https://github.com/Genymobile/scrcpy">scrcpy</a> nur während der Übertragung und entfernt ihn danach.</td></tr>
  <tr><td><b>USB oder WLAN</b></td><td>Einmal per QR-Code oder sechsstelligem Code koppeln oder per Klick auf <i>Über Kabel</i> ins WLAN wechseln. Gekoppelte Geräte verbinden sich selbst, bleiben fixiert, halten die Verzögerung unter ~0,5 s (mit adaptiver Bitrate) und verbinden bei kurzen Aussetzern neu.</td></tr>
  <tr><td><b>Echte virtuelle Kamera</b></td><td>Registriert <b>Plugcam Camera</b> via DirectShow unter Windows (Zoom, Discord, Telegram Desktop, OBS, Chrome, Edge, Firefox, Google Meet), optionalen <b>Windows-11-Media-Foundation</b>-Modus (Windows-Kamera, neues Microsoft Teams, Store-Apps) und V4L2 (<code>v4l2loopback</code>) unter Linux.</td></tr>
  <tr><td><b>Handy-Mikrofon inklusive</b></td><td>Nur Kamera (Standard, null Audio-Last), Kamera + Mikrofon oder nur Mikrofon, per USB oder WLAN. Verarbeitung in Rust mit Verstärkung und sanftem Limiter; unter Windows über vorhandenes virtuelles Kabel oder 1-Klick-VB-CABLE, unter Linux über PipeWire/PulseAudio ohne <code>sudo</code>.</td></tr>
  <tr><td><b>Bis zu 4K + volle Kontrolle</b></td><td>Bis zu 4K, sofern die Handykamera das aufnimmt, mit 30 fps (oder 60 fps wo unterstützt). Hardware-H.264 (und optional H.265/HEVC auf unterstützten Windows-PCs), OpenH264 unter Linux. Video pausieren mit neutralem Bild, Objektivwahl, 1×/2×/5×-Zoom, Zuschnitt, 16:9 / 4:3 / 1:1 / 9:16, Drehung, Spiegelung, Taschenlampe und Farbregler.</td></tr>
  <tr><td><b>Leicht und dauerhaft kostenlos</b></td><td>6,6 MB Windows-Installer (4,4 MB Linux-<code>.deb</code>, 5,8 MB Fedora-<code>.rpm</code>); unter Windows 5 MB RAM im Infobereich, unter 1 % CPU beim Streaming und optionales Streaming bei Bedarf (das Smartphone wartet, bis eine App die Kamera öffnet). Apache-2.0, ohne Werbung, Konto oder Telemetrie, 13 Sprachen.</td></tr>
</table>

---

## Loslegen

### Windows

1. **Installieren.** Lade `Plugcam_x.y.z_x64-setup.exe` aus dem [neuesten Release](https://github.com/Qwinty/plugcam/releases/latest) herunter und starte sie (fragt einmal nach Administratorrechten zur Kameraregistrierung). Lieber portabel? Entpacke `Plugcam_x.y.z_x64-portable.zip` und starte `Plugcam.exe` (fragt beim ersten Start ebenfalls einmal nach Administratorrechten).
2. **USB-Debugging einschalten:** *Einstellungen → Über das Telefon*, siebenmal auf *Build-Nummer* tippen, dann *Einstellungen → System → Entwickleroptionen → USB-Debugging*. Die markenspezifische Ersteinrichtung von Plugcam passt die Schritte für Samsung, Xiaomi/Redmi/POCO, Google Pixel und OnePlus/OPPO/Realme an.
3. **Verbinden und starten.** Smartphone anschließen, *Zulassen* tippen und **Kamera einschalten** drücken. In deiner Video-App **Plugcam Camera** wählen. Unter Windows 11 (bei Installation in `Program Files`) aktiviere *Einstellungen → Video → Windows-11-Kamera* (eine UAC-Abfrage), falls du auch Windows-Kamera, das neue Microsoft Teams oder Microsoft-Store-Apps nutzt.
4. **Optional — WLAN.** Öffne *Smartphones und WLAN* in der Seitenleiste und kopple per QR-Code oder Kopplungscode (*Entwickleroptionen → Kabelloses Debugging*) oder klicke im angeschlossenen Zustand auf *Über Kabel*. Smartphone und PC müssen im selben Netzwerk sein.
5. **Optional — Handy-Mikrofon.** Klicke auf die Mikrofon-Taste neben der Kamera-Taste (oder im Tray) für Kamera + Mikrofon oder nur Mikrofon. Plugcam nutzt ein vorhandenes virtuelles Kabel (VB-CABLE, Voicemeeter, Steam Streaming Microphone) oder installiert auf Wunsch das offizielle VB-CABLE (1,3 MB) nach Prüfung der VB-Audio-Authenticode-Signatur, ohne deine Windows-Standardgeräte zu ändern (einmalig kann ein Neustart nötig sein). Wähle in deiner App den Kabelausgang (z. B. **CABLE Output**). Mehr im [Android-Mikrofon-Guide](https://qwinty.github.io/plugcam/android-microphone/).

**SmartScreen & Updates:** Der Windows-Installer ist noch nicht signiert, daher meldet SmartScreen eventuell „Der Computer wurde durch Windows geschützt“ — klicke *Weitere Informationen → Trotzdem ausführen* oder prüfe `SHA256SUMS` laut [SECURITY.md](../../SECURITY.md). Plugcam prüft einmal täglich auf GitHub nach Updates (in den Einstellungen abschaltbar); ein Klick auf *Update* lädt, prüft die Signatur, installiert und startet sowohl die installierte als auch die portable Version neu.

### Linux

1. **Installieren** eines x86-64-Pakets aus dem [neuesten Release](https://github.com/Qwinty/plugcam/releases/latest):
   - **`.deb` (4,4 MB)** für Debian/Ubuntu und Ableger: `sudo apt install ./Plugcam_x.y.z_amd64.deb` (enthält `adb` und udev-Regeln).
   - **`.rpm` (5,8 MB)** für Fedora: `sudo dnf install ./Plugcam-x.y.z-1.x86_64.rpm` (zieht `android-tools` und udev-Regeln mit).
   - **`.AppImage` (80,8 MB)** bündelt WebKitGTK für andere Distributionen: `chmod +x Plugcam_*.AppImage` und starten. Installiere `adb` separat (`sudo apt install adb`, `sudo dnf install android-tools` oder `sudo pacman -S android-tools`).
2. **`v4l2loopback` installieren:** `sudo apt install v4l2loopback-dkms` (Arch: `v4l2loopback-dkms` aus Extra samt passenden Kernel-Headern wie `linux-headers`; Fedora: `v4l2loopback` aus RPM Fusion). Ist noch keine virtuelle Kamera geladen, zeigt Plugcam **Virtuelle Kamera einrichten → Kamera hinzufügen**; manuell lädst du es per `sudo modprobe v4l2loopback devices=1 card_label="Plugcam Camera" exclusive_caps=1`. Ist `v4l2loopback` bereits geladen (z. B. `OBS Virtual Camera`), lässt Plugcam es laufen und nutzt das Gerät mit, sobald es frei ist.
3. **Verbinden und starten.** Aktiviere USB-Debugging (*Entwickleroptionen → USB-Debugging*), schließe das Smartphone an, tippe *Zulassen* und drücke **Kamera einschalten**. Wähle **Plugcam Camera** (oder das wiederverwendete Gerät) in deiner Video-App. WLAN funktioniert genauso wie unter Windows.
4. **Optional — Handy-Mikrofon.** Klicke auf die Mikrofon-Taste neben der Kamera-Taste. Keine Zusatzinstallation nötig: Plugcam stellt im Benutzerbereich **Plugcam Microphone** über PipeWire (oder PulseAudio) bereit, ohne `sudo` und ohne DKMS.

Updates unter Linux benachrichtigen dich und öffnen über *Update → Herunterladen* GitHub Releases; installiere das neue `.deb`/`.rpm` oder ersetze das AppImage selbst. Die Linux-Version ist neuer und weniger intensiv getestet als die Windows-Version. Ausführliche Anleitung: [Linux-Guide](https://qwinty.github.io/plugcam/linux/); Hinweise zu Secure Boot/MOK, Gruppe `video`, GNOME-Tray und AppImage-Entfernung stehen im [englischen README](../../README.md#linux).

---

## Dokumentation

| Ressource | Wann lesen |
|---|---|
| [Plugcam-Website](https://qwinty.github.io/plugcam/de/) | Vollständige Funktionsübersicht und FAQ auf Deutsch (und 10 weiteren Sprachen). |
| [Android-Mikrofon-Guide](https://qwinty.github.io/plugcam/android-microphone/) | Einrichtung unter Windows (VB-CABLE) und Linux (PipeWire/PulseAudio) sowie Vergleich mit WO Mic / AudioRelay (Englisch). |
| [Linux-Guide](https://qwinty.github.io/plugcam/linux/) | `.deb`, `.rpm` vs. AppImage, `v4l2loopback`, Secure Boot/MOK, Wayland und Berechtigungen (Englisch). |
| [SECURITY.md](../../SECURITY.md) | Prüfsummen (`SHA256SUMS`), Netzwerkzugriffe und Melden von Sicherheitslücken. |
| [Englisches README](../../README.md#build-from-source) & [AGENTS.md](../../AGENTS.md) | Architektur, Bauen aus dem Quellcode, Modulkarte und Mitwirken ([CONTRIBUTING.md](../../CONTRIBUTING.md)). |

---

## Screenshots

<table>
  <tr>
    <td><img src="../screenshots/main-dark-de.png" alt="Plugcam-Hauptfenster im dunklen Design"></td>
    <td><img src="../screenshots/settings-de.png" alt="Plugcam-Einstellungen im hellen Design"></td>
  </tr>
  <tr>
    <td align="center">Dunkles Design folgt dem System</td>
    <td align="center">Einstellungen</td>
  </tr>
  <tr>
    <td><img src="../screenshots/wizard-de.png" alt="Einrichtungsassistent für USB-Debugging"></td>
    <td><img src="../screenshots/settings-dark-de.png" alt="Plugcam-Einstellungen im dunklen Design"></td>
  </tr>
  <tr>
    <td align="center">Ersteinrichtung</td>
    <td align="center">Einstellungen, dunkel</td>
  </tr>
</table>

---

## Voraussetzungen & Einstellungen

- **PC:** Windows 10 oder 11 (64-Bit x86-64) oder 64-Bit-Linux (x86-64: Ubuntu, Debian, Fedora, Arch und ähnliche) mit `v4l2loopback`, `adb` sowie PipeWire oder PulseAudio für das Mikrofon.
- **Smartphone:** Android 12+ für die Kamera (ab Android 11 für den reinen Mikrofonmodus) und ein datenfähiges USB-Kabel oder dasselbe WLAN wie der PC.
- **Sprachen der Oberfläche (13):** English, Deutsch, Español, Français, Italiano, Polski, Português, Türkçe, Українська, Русский, 日本語, 한국어, 简体中文.
- **Einstellungsdatei:** JSON unter `%APPDATA%\io.github.plugcam\settings.json` unter Windows (`data\settings.json` neben `Plugcam.exe` in der portablen Version) bzw. `$XDG_CONFIG_HOME/io.github.plugcam/settings.json` (üblicherweise `~/.config/io.github.plugcam/settings.json`) unter Linux.

---

## Problembehebung

| Symptom | Lösung |
|---|---|
| **Smartphone nicht erkannt** | Unter Windows liefert meist Windows Update den USB-Treiber; sonst den [Google-USB-Treiber](https://developer.android.com/studio/run/win-usb) oder Herstellertreiber installieren. Unter Linux prüfen, ob `adb` installiert ist (im `.deb` inkl. udev-Regeln; beim AppImage `adb` separat installieren — siehe [Linux-Guide](https://qwinty.github.io/plugcam/linux/)). |
| **„Der Computer wurde durch Windows geschützt“ (SmartScreen)** | Unsignierter Build — *Weitere Informationen → Trotzdem ausführen* klicken oder `SHA256SUMS` laut [SECURITY.md](../../SECURITY.md) prüfen. |
| **Konflikt mit OBS Virtual Camera unter Linux** | OBS-Virtual-Camera-Ausgabe zuerst stoppen; Plugcam lässt `v4l2loopback` laufen und nutzt das Gerät, sobald es frei ist. |
| **Leeres Fenster unter Linux (NVIDIA / Wayland)** | Plugcam mit `WEBKIT_DISABLE_DMABUF_RENDERER=1` starten. |
| **Objektiv streamt nicht oder App streikt** | Plugcam blendet von Dritt-Apps gesperrte Objektive aus und wechselt zur Hauptkamera. Bei anderen Fehlern unter **Einstellungen → Diagnose → Bericht speichern** einen Bericht erstellen (blendet Seriennummern und Benutzerordner aus) und an ein [Issue](https://github.com/Qwinty/plugcam/issues/new/choose) anhängen. |

---

## Im Vergleich

Apps, die man meist zuerst ausprobiert (Stand September 2026; Mikrofonzeile Dezember 2026). Kostenlose Tarife ändern sich oft, daher führt jeder Name direkt zum Anbieter.

| | Plugcam | [DroidCam](https://droidcam.app/) | [Iriun](https://iriun.com/) | [iVCam](https://www.e2esoft.com/ivcam/) | [Camo](https://camo.com/pricing) | [Phone Link](https://support.microsoft.com/en-us/windows/apps/phonelink/use-your-mobile-device-s-camera) |
|---|---|---|---|---|---|---|
| App auf dem Smartphone | **keine** | ja | ja | ja | ja | Link to Windows |
| Kostenloses Bild | **bis 4K, 30 oder 60 fps** | 640×480; HD mit Wasserzeichen | bis 4K, mit Wasserzeichen | Wasserzeichen; 640×480 nach Testphase | bis 720p | 720p |
| Werbung | **keine** | ja | ja | ja | keine | keine |
| Verbindung | **USB, WLAN** | USB, WLAN | USB, WLAN | USB, WLAN | USB, WLAN | WLAN + Bluetooth |
| Handy-Mikrofon | **ja (USB/WLAN, ohne Werbung/Limit)** | ja | ja | ja (Testlimits gelten) | ja (Audio-Regler: nur macOS) | nein |
| Open Source | **ja, Apache-2.0** | nur PC-Client | nein | nein | nein | nein |
| Download für Windows | **6,6 MB** | 98 MB | 8,8 MB, braucht .NET Desktop Runtime | ca. 43 MB | ca. 475 MB | in Windows 11 enthalten |

Zwei app-freie Optionen, die du vielleicht schon hast: Android 14+ bietet teils einen eigenen USB-Webcam-Modus (bei Pixel-Geräten aktiv), und [scrcpy](https://github.com/Genymobile/scrcpy) zeigt die Kamera in einem Fenster (unter Windows braucht es OBS als Webcam-Brücke).

<details>
<summary>Vergleich mit weiteren Open-Source-Projekten (Telescope, Owlmic, VCamdroid, Android Webcam Project, BestCam, scrcpy)</summary>

Abgeglichen mit dem jeweiligen README im Dezember 2026. Andere Projekte bieten ältere Android-Versionen, Google Play oder Audioeffekte; Plugcam setzt auf eine schlichte, leichte GUI für Windows und Linux ganz ohne Handy-App und ohne OBS.

| | Plugcam | [Telescope](https://github.com/LunarKittyy/Telescope) | [Owlmic](https://github.com/diveshpatil9104/owlmic) | [VCamdroid](https://github.com/darusc/VCamdroid) | [Android Webcam Project](https://github.com/soubhagyajit/Android-Webcam-Project) | [BestCam](https://github.com/OneLimeStudio/BestCam) (Alpha) | [scrcpy](https://github.com/Genymobile/scrcpy) |
|---|---|---|---|---|---|---|---|
| App auf dem Smartphone | **keine** | APK (oder Browser-Kamera) | APK | APK | App (Google Play) | APK | keine |
| Virtuelle Webcam | DirectShow (Win) + optional MF (Win 11), v4l2loopback (Linux) | MF (Win 11), DirectShow (Win 10), v4l2loopback (Linux) | MF (Win 11), DirectShow (Win 10), v4l2loopback (Linux) | DirectShow (Windows) | DirectShow (Windows) | Media Foundation (Win 11 22H2+) | via OBS (Win); v4l2loopback (Linux) |
| Handy-Mikrofon | **ja** (VB-CABLE / PipeWire) | ja | ja (WASAPI / PipeWire, RNNoise) | nein | nein | nein | Ton an PC (virtuelles Kabel nötig) |
| Verbindung | USB, WLAN | USB, WLAN | USB, WLAN, Bluetooth (Audio, Windows) | USB, WLAN | USB, WLAN | USB | USB, WLAN |
| Android | 12+ (Mikrofon: 11+) | 8.0+ (oder iPhone im Browser) | 8.0+ | 7.0+ | 8.0+ | 8.0+ | 12+ für Kamera |
| Auf dem PC | **schlichte Ein-Klick-GUI** mit Vorschau, Reglern & Assistent (Win + Linux) | umfangreiche GUI mit Pro-Reglern & Plugins (Win + Linux) | Windows-GUI-Flyout; Linux-CLI & Dialoge | einfache Windows-GUI | Windows-GUI | Windows-Tray-App (Alpha) | CLI; nur Videofenster |
| Installation | Win-Installer/Zip (Auto-Update); Linux `.deb`/`.rpm`/AppImage | Win-Installer/Zip; Linux AppImage/tar.gz | Win-Installer; Linux `.deb`/`.rpm`/AppImage | Zip + `install.bat` (Admin) | Windows-Installer | Zip, kein Installer | Zip oder winget |
| Lizenz | Apache-2.0 | AGPL-3.0 | MIT | MIT | GPL-3.0 | GPL-2.0 | Apache-2.0 |

</details>

### Leistung

Plugcam ist eine native Rust-App mit kleiner C++-Kamera und System-WebView2 ([Tauri](https://tauri.app), kein gebündeltes Chromium). Videodekodierung, Skalierung, Zuschnitt, Farbe und Kameraausgabe bleiben in Rust; im Infobereich wird das WebView2 vollständig beendet.

Gemessen unter Windows 11 (Ryzen 7 8845HS / Radeon 780M, OnePlus 11R bei 1080p30), inkl. Plugcam und aller WebView2-Prozesse, 1-Minuten-Schnitt mit [`scripts/measure.ps1`](../../scripts/measure.ps1) (privater Arbeitssatz und Anteil an 16 Threads wie im Task-Manager; geteiltes `adb` addiert ~2 MB):

| Zustand | Arbeitsspeicher | CPU |
|---|---|---|
| Im Infobereich | **5 MB** | 0 % |
| Fenster offen, Kamera aus | 80 MB | 0 % |
| Streaming 1080p30, im Infobereich | 75 MB | **0,4 %** |
| Streaming 1080p30, Fenster offen mit Vorschau | 199 MB | 3,4 % |

---

## Häufige Fragen

### Kann ich mein Android-Handy als Webcam für Windows oder Linux nutzen, ohne eine App zu installieren?

Ja. Plugcam startet den Kameraserver von `scrcpy` während der Übertragung per USB-Debugging und entfernt ihn beim Stoppen wieder. Es wird keine APK installiert, Root ist nicht nötig, nur Android 12+ (Android 14+ bringt teils einen eigenen USB-Webcam-Modus mit, etwa auf Pixel-Geräten). Siehe [Loslegen](#loslegen).

### Gibt es eine kostenlose Open-Source-Alternative zu DroidCam, Iriun oder iVCam?

Ja — Plugcam ist Open Source unter Apache-2.0 und liefert bis zu 4K mit 30 fps (oder 60 fps wo unterstützt) samt Handy-Mikrofon, per USB oder WLAN, ohne Wasserzeichen, Werbung, Zeitlimit oder Konto. Siehe [Im Vergleich](#im-vergleich).

### Kann ich mein Android-Handy als PC-Mikrofon nutzen?

Ja. Sende das Handy-Mikrofon zusammen mit der Kamera oder allein (ab Android 11 für Nur-Mikrofon), per USB oder WLAN. Unter Windows nutzt Plugcam ein vorhandenes virtuelles Kabel oder installiert VB-CABLE (1,3 MB, in Apps **CABLE Output** wählen); unter Linux erscheint **Plugcam Microphone** über PipeWire oder PulseAudio ohne `sudo`. Übertragen wird nur das Mikrofon, nicht die Handy-Wiedergabe. Siehe [Android-Mikrofon-Guide](https://qwinty.github.io/plugcam/android-microphone/).

### In welchen Programmen funktioniert Plugcam Camera?

Unter Windows funktioniert DirectShow direkt in Zoom, Discord, Telegram Desktop, OBS, Chrome, Edge, Firefox und Web-Calls wie Google Meet. Unter Windows 11 (bei Installation in `Program Files`) aktiviere **Einstellungen → Video → Windows-11-Kamera** (eine UAC-Abfrage), um **Plugcam Camera** über Windows Media Foundation auch in der Windows-Kamera, der Vorschau in den Windows-Einstellungen, dem neuen Microsoft Teams und anderen Microsoft-Store-Apps bereitzustellen. Unter Linux sehen alle V4L2-Apps (`v4l2loopback`) die Kamera.

### Brauche ich dafür OBS?

Nein. Plugcam registriert eine eigene virtuelle Kamera, sodass Video-Apps **Plugcam Camera** direkt erkennen, ohne ein Fenster in OBS aufzunehmen.

### Funktioniert Plugcam mit dem iPhone oder unter macOS?

Nein — Plugcam ist für Android-Smartphones mit Windows- oder Linux-PCs gedacht. Auf dem Mac mit iPhone ist Continuity Camera bereits eingebaut.

### Welche Android-Handys funktionieren?

Die Kamera braucht Android 12+ (Anforderung von scrcpy); Nur-Mikrofon läuft ab Android 11+. Entwickelt und getestet vor allem auf einem OnePlus 11R (Android 15) mit Chrome; andere Android-12+-Geräte sollten genauso laufen. Falls nicht, melde es über [Issues](https://github.com/Qwinty/plugcam/issues/new/choose).

### Ist Plugcam eine GUI für scrcpy?

Plugcam ist eine eigenständige grafische Desktop-App (GUI) mit Live-Vorschau, Kamera- und Mikrofon-Tasten, Video pausieren, Objektiv-, Zoom-, Zuschnitt- und Farbreglern, WLAN-Kopplung und Tray-Symbol — im Alltag ist keine Kommandozeile nötig. Unter der Haube nutzt es `scrcpy-server` per ADB nur für die Aufnahme ohne APK und bringt einen eigenen nativen Rust-Dekoder, DirectShow- / Windows-11-Media-Foundation- / `v4l2loopback`-Kamera sowie das virtuelle Mikrofon mit.

### Ist Plugcam sicher?

Ja: Plugcam hat keine Server und keine Telemetrie, Video und Ton bleiben zwischen Smartphone und PC. Online geht es nur für die optionale tägliche Update-Prüfung auf GitHub und — auf Wunsch unter Windows — zum Download von VB-CABLE von VB-Audio. Da der Windows-Build noch nicht signiert ist, kann SmartScreen warnen; Quellcode auf GitHub einsehen oder `SHA256SUMS` laut [SECURITY.md](../../SECURITY.md) prüfen.

---

## Datenschutz & Sicherheit

Plugcam betreibt keine Server und sendet keine Telemetrie: Video und Ton bleiben auf dem Kabel oder im lokalen Netzwerk. Einzige Netzwerkzugriffe sind die optionale tägliche Update-Prüfung auf GitHub (abschaltbar in den Einstellungen) sowie unter Windows, nur auf Anfrage, der Download des offiziellen VB-CABLE-Pakets von VB-Audio. Prüfsummen, SmartScreen-Details und das Melden von Sicherheitslücken stehen in [SECURITY.md](../../SECURITY.md).

## Lizenz & Entwicklung

Lizenz: [Apache-2.0](../../LICENSE). Drittkomponenten: [THIRD_PARTY_NOTICES.md](../../THIRD_PARTY_NOTICES.md). Funktionsweise, Bauen aus dem Quellcode und Codebase-Karte: [englisches README](../../README.md#build-from-source) und [AGENTS.md](../../AGENTS.md).
