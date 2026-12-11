<p align="center">
  <img src="../../src-tauri/icons/128x128@2x.png" width="112" height="112" alt="">
</p>

<h1 align="center">Plugcam</h1>

<p align="center">
  <b>Dein Android-Smartphone als Webcam und Mikrofon für Windows und Linux.</b><br>
  USB oder WLAN, ein Knopf. Keine App auf dem Smartphone, kein OBS, keine Wasserzeichen.<br>
  Eine kostenlose Open-Source-Alternative zu DroidCam, Iriun und iVCam.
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

## Warum Plugcam

- **Nichts auf dem Smartphone installieren.** Plugcam spricht per USB-Debugging mit dem Smartphone und startet dort für die Dauer der Übertragung den Kamerateil von [scrcpy](https://github.com/Genymobile/scrcpy).
- **USB oder WLAN.** Kopple das Smartphone einmal per QR-Code oder sechsstelligem Code, oder hol ein Smartphone am Kabel mit einem Klick ins WLAN. Danach verbindet Plugcam sich von selbst, wartet auf das gewählte Smartphone statt zu einem anderen zu wechseln, und verbindet bei kurzen Aussetzern neu, während die Apps das letzte Bild weiter zeigen.
- **Eine echte Webcam für Windows und Linux.** „Plugcam Camera“ erscheint neben deinen anderen Kameras in Programmen und Browsern: unter Windows per DirectShow (Zoom, Discord, Telegram Desktop, OBS, Chrome, Edge, Firefox – und damit auch in Webanrufen wie Google Meet) und unter Linux per V4L2 (`v4l2loopback`).
- **Auch das Handy-Mikrofon.** Sende das Mikrofon des Handys zusammen mit der Kamera oder allein, per USB oder WLAN: nur Kamera (Standard, ohne Audio-Aufwand), Kamera + Mikrofon oder nur Mikrofon. Die Stimme wird in Rust aufbereitet, mit Verstärkungsregler und sanftem Limiter, weiterhin ohne App auf dem Handy und ohne FFmpeg. Unter Windows läuft der Ton in ein vorhandenes virtuelles Kabel oder das offizielle VB-CABLE (auf Wunsch installiert), unter Linux erscheint über PipeWire oder PulseAudio ein Gerät `Plugcam Microphone`, ohne `sudo` und DKMS.
- **Gutes Bild.** Bis zu 4K, sofern die Kamera des Smartphones das aufnimmt, mit 30 fps, auf geeigneten Smartphones 60 fps. Das Smartphone kodiert H.264 per Hardware; unter Windows dekodiert der Grafikchip des PCs, unter Linux OpenH264.
- **Alle Regler, die man erwartet.** Haupt- oder Frontkamera und jedes Objektiv, Zoom mit 1×/2×/5×, Zuschnitt und Ausgabeformate 16:9 / 4:3 / 1:1 / 9:16, Taschenlampe, Drehung für ein hochkant stehendes Smartphone, Spiegelbild sowie Helligkeit, Kontrast, Sättigung und Wärme.
- **Dauerhaft kostenlos.** Keine Wasserzeichen, kein Zeitlimit, kein Konto, keine Telemetrie. Apache-2.0.
- **Leicht.** 7,4 MB Download unter Windows (6,7 MB als `.deb` unter Linux). Im Infobereich unter Windows braucht Plugcam 7 MB Arbeitsspeicher, beim Streaming von dort aus unter 1 % der CPU. Updates unter Windows installieren sich mit einem Klick von selbst.
- **Spricht deine Sprache.** 13 Sprachen, darunter Deutsch.

## Im Vergleich

Die Apps, die man meist zuerst ausprobiert, Stand September 2026 (Mikrofonzeile im Dezember 2026 geprüft). Kostenlose Varianten ändern sich oft, deshalb führt jeder Name zur Seite des Anbieters.

| | Plugcam | [DroidCam](https://droidcam.app/) | [Iriun](https://iriun.com/) | [iVCam](https://www.e2esoft.com/ivcam/) | [Camo](https://camo.com/pricing) | [Phone Link](https://support.microsoft.com/en-us/windows/apps/phonelink/use-your-mobile-device-s-camera) |
|---|---|---|---|---|---|---|
| App auf dem Smartphone | **keine** | ja | ja | ja | ja | Link to Windows |
| Kostenloses Bild | **bis 4K, 30 oder 60 fps** | 640×480; HD mit Wasserzeichen | bis 4K, mit Wasserzeichen | Wasserzeichen; 640×480 nach der Testphase | bis 720p | 720p |
| Werbung | **keine** | ja | ja | ja | keine | keine |
| Verbindung | **USB, WLAN** | USB, WLAN | USB, WLAN | USB, WLAN | USB, WLAN | WLAN + Bluetooth |
| Handy-Mikrofon | **ja (USB oder WLAN, ohne Werbung oder Zeitlimit)** | ja | ja | ja (Testlimits gelten) | ja (Audio-Einstellungen: nur macOS) | nein |
| Open Source | **ja, Apache-2.0** | nur der PC-Client | nein | nein | nein | nein |
| Download für Windows | **7,4 MB** | 98 MB | 8,8 MB, braucht .NET Desktop Runtime | etwa 43 MB | etwa 475 MB | in Windows 11 enthalten |

Zwei Möglichkeiten ohne App, die du vielleicht schon hast: Smartphones mit Android 14 oder neuer können selbst als USB-Webcam arbeiten, wenn der Hersteller diesen Modus freigeschaltet hat (bei Pixel-Geräten ist das so), und [scrcpy](https://github.com/Genymobile/scrcpy), auf dem Plugcam aufbaut, zeigt die Kamera in einem Fenster (unter Windows brauchst du OBS, um aus diesem Fenster eine Webcam zu machen). Plugcam überträgt seit Version 0.4.0 auch das Mikrofon des Handys. Was unter Windows noch fehlt, ist eine Media-Foundation-Kamera, daher sehen Apps aus dem Microsoft Store wie die Windows-Kamera-App sie noch nicht.

### Weitere Open-Source-Projekte

Von diesen Projekten gibt nur Plugcam Windows eine Webcam, ohne dass auf dem Smartphone etwas installiert wird und ohne OBS dazwischen. Die anderen können dafür Dinge, die Plugcam nicht kann: ältere Android-Versionen oder (BestCam) eine Kamera, die auch Apps aus dem Microsoft Store sehen. Abgeglichen mit dem README des jeweiligen Projekts, Stand September 2026. scrcpy, auf dem Plugcam aufbaut, ist ein Kommandozeilenwerkzeug; Plugcam macht aus seinem Kameramodus eine App mit Vorschau und Reglern.

| | Plugcam | [VCamdroid](https://github.com/darusc/VCamdroid) | [Android Webcam Project](https://github.com/soubhagyajit/Android-Webcam-Project) | [BestCam](https://github.com/OneLimeStudio/BestCam) (Alpha) | [scrcpy](https://github.com/Genymobile/scrcpy) |
|---|---|---|---|---|---|
| App auf dem Smartphone | keine | ja | ja | ja | keine |
| Virtuelle Webcam | ja: DirectShow unter Windows, v4l2loopback unter Linux | ja, DirectShow (Windows) | ja (Windows) | ja, Media Foundation (Windows 11 22H2+) | unter Windows über OBS oder ein anderes Programm, das Fenster aufnimmt; unter Linux eine Webcam |
| Verbindung | USB, WLAN | USB, WLAN | USB, WLAN | USB | USB, WLAN |
| Android | 12+ (Mikrofon: 11+) | 7.0+ | 8.0+ | 8.0+ | 12+ für die Kamera |
| Auf dem PC | App mit Vorschau, Reglern und Einrichtungsassistent | App | App | Python-Skript, App angekündigt | Kommandozeile, das Fenster zeigt nur das Video |
| Installation | Windows-Installer oder Zip (aktualisiert sich selbst); Linux-.deb oder AppImage | Zip, dann install.bat als Administrator | Installer | Zip, kein Installer | Zip oder winget |
| Lizenz | Apache-2.0 | MIT | GPL-3.0 | GPL-2.0 | Apache-2.0 |

### Leicht für deinen PC

Plugcam ist eine native Rust-App mit einer kleinen virtuellen Kamera in C++. Das Fenster zeichnet das WebView2, das mit Windows mitkommt (über [Tauri](https://tauri.app)), es wird also kein eigenes Chromium mitgeliefert wie bei Electron-Apps. Das Video selbst läuft nie durch die Webseite: Dekodieren (mit dem H.264-Decoder von Windows, auf dem Grafikchip), Drehen, Skalieren, Farbanpassungen und die Übergabe der Bilder an die Kamera passieren in Rust, und das Fenster bekommt nur eine kleine Vorschau, solange es offen ist. Das WebView zeichnet ohne den Grafikchip, was bei einem so einfachen Fenster etwa 80 MB spart. In den Infobereich geschlossen, beendet Plugcam das WebView vollständig, eine Kamera im Hintergrund braucht also unter 1 % der CPU.

Gemessen auf einem Laptop mit Ryzen 7 8845HS und Windows 11, Plugcam samt aller WebView2-Prozesse, gemittelt über eine Minute mit [`scripts/measure.ps1`](../../scripts/measure.ps1):

| | Arbeitsspeicher | CPU |
|---|---|---|
| Im Infobereich | **7 MB** | 0 % |
| Fenster offen, Kamera aus | 83 MB | 0 % |
| Streaming 1080p30, im Infobereich | 99 MB | **0,6 %** |
| Streaming 1080p30, Fenster offen mit Vorschau | 204 MB | 4,4 % |

Arbeitsspeicher ist der Wert, den der „Task-Manager“ in der Spalte „Arbeitsspeicher“ zeigt (der private Arbeitssatz), so lässt er sich dort mit jeder anderen App vergleichen. CPU ist der Anteil an allen 16 Threads des 8-Kern-Prozessors, ebenfalls wie im Task-Manager. Das Streaming wurde mit einem OnePlus 11R bei 1080p und 30 fps gemessen. Das Bild dekodiert die im Prozessor eingebaute Radeon 780M; ihr Videospeicher ist normaler Arbeitsspeicher, deshalb zählen die Bildpuffer des Decoders in der Speicherspalte mit.

adb, über das Plugcam mit dem Smartphone spricht, kommt mit etwa 2 MB dazu; es wird mit allen anderen Android-Tools geteilt, die du nutzt.

## Loslegen

### Windows

1. **Installieren.** Lade `Plugcam_x.y.z_x64-setup.exe` aus dem [neuesten Release](https://github.com/Qwinty/plugcam/releases/latest) und starte sie. Windows fragt einmal nach Administratorrechten, um die Kamera zu registrieren. Danach findest du Plugcam im Startmenü. Lieber nicht installieren? Nimm `Plugcam_x.y.z_x64-portable.zip`, entpacke es an einen beliebigen Ort und starte `Plugcam.exe`; beim ersten Start fragt es einmal nach Administratorrechten, um die Kamera hinzuzufügen.
2. **USB-Debugging einschalten**: *Einstellungen → Über das Telefon*, siebenmal auf *Build-Nummer* tippen, dann *Einstellungen → System → Entwickleroptionen → USB-Debugging*. Die Ersteinrichtung von Plugcam führt dich hindurch.
3. **Smartphone anschließen**, dort auf *Zulassen* tippen und **Kamera einschalten** drücken. Wähle in deiner Video-App **Plugcam Camera**.
4. **Lieber ohne Kabel?** Öffne *Smartphones und WLAN* in der Seitenleiste und kopple das Smartphone per QR-Code oder Kopplungscode (*Entwickleroptionen → Kabelloses Debugging*), oder drück *Über Kabel*, solange es noch angesteckt ist. Smartphone und PC müssen im selben Netzwerk sein.
5. **Auch das Handy-Mikrofon? (optional)** Drücke die Mikrofon-Taste neben der Kamera-Taste (oder schalte es im Tray um) und wähle Kamera + Mikrofon oder nur Mikrofon. Plugcam nutzt ein vorhandenes virtuelles Kabel (VB-CABLE, Voicemeeter, Steam Streaming Microphone) oder bietet an, das offizielle VB-CABLE (1,3 MB) mit einem Klick zu installieren, nachdem die Authenticode-Signatur von VB-Audio geprüft wurde. Deine Standard-Lautsprecher und dein Standard-Mikrofon in Windows bleiben unverändert; einmalig kann Windows einen Neustart verlangen. Wähle in deiner Video-App den Ausgang des Kabels als Mikrofon, etwa **CABLE Output**.

Der Installer ist noch nicht signiert, daher meldet SmartScreen eventuell „Der Computer wurde durch Windows geschützt“. Klicke auf *Weitere Informationen → Trotzdem ausführen* oder prüfe die Datei mit `SHA256SUMS` (oder `.sha256`) im Release.

### Linux

1. **Installieren.** Wähle ein x86-64-Paket aus dem [neuesten Release](https://github.com/Qwinty/plugcam/releases/latest):
   - **`.deb` (6,7 MB)** ist das schlanke Paket für Debian, Ubuntu und verwandte Distributionen: `sudo apt install ./Plugcam_x.y.z_amd64.deb` installiert Plugcam samt `adb` und udev-Regeln.
   - **`.AppImage` (81,6 MB)** bringt WebKitGTK für andere Distributionen mit: `chmod +x Plugcam_*.AppImage` und starten. Installiere `adb` separat (`sudo apt install adb`, `sudo dnf install android-tools` oder `sudo pacman -S android-tools`).
2. **Treiber für die virtuelle Kamera installieren**, `v4l2loopback`: `sudo apt install v4l2loopback-dkms` (Arch: `v4l2loopback-dkms` aus Extra zusammen mit den passenden Kernel-Headern, z. B. `linux-headers`; Fedora: `v4l2loopback` aus RPM Fusion). Wenn noch keine virtuelle Kamera geladen ist, zeigt Plugcam die Karte **Virtuelle Kamera einrichten** — klicke auf **Kamera hinzufügen** und gib dein Passwort ein. Falls das Modul noch nicht geladen ist, kannst du es von Hand laden: `sudo modprobe v4l2loopback devices=1 card_label="Plugcam Camera" exclusive_caps=1`. Ist `v4l2loopback` bereits mit einem virtuellen Gerät geladen (etwa `OBS Virtual Camera`), lässt Plugcam das Modul weiterlaufen, blendet die Einrichtungskarte aus und nutzt dieses Gerät weiter, sobald es frei ist (stoppe die OBS-Virtual-Camera-Ausgabe zuerst, falls OBS gerade darauf streamt).
3. **USB-Debugging einschalten** und **Kamera einschalten**, wie in den Schritten 2 und 3 für Windows. Wähle in deiner Video-App **Plugcam Camera** (oder den Namen der vorhandenen virtuellen Kamera, z. B. **OBS Virtual Camera**, falls Plugcam sie weiterverwendet). WLAN-Kopplung funktioniert genauso.
4. **Auch das Handy-Mikrofon? (optional)** Drücke die Mikrofon-Taste neben der Kamera-Taste. Es gibt nichts zu installieren: Plugcam legt im Benutzerbereich über PipeWire (oder PulseAudio, falls PipeWire fehlt) ein Gerät **Plugcam Microphone** an, ohne `sudo` und DKMS. Wähle es in deiner Video-App als Mikrofon.

Weitere Hinweise zu Linux (Secure Boot/MOK, Gruppe `video`, GNOME-Infobereich, Entfernen des AppImage) stehen im [englischen README](../../README.md#linux). Unter Linux installieren sich Updates nicht selbst: *Update* öffnet den Update-Dialog, in dem *Herunterladen* die Release-Seite auf GitHub öffnet.

- Wenn das Plugcam-Fenster leer bleibt oder nicht angezeigt wird, vor allem bei NVIDIA mit Wayland, versuch, Plugcam mit `WEBKIT_DISABLE_DMABUF_RENDERER=1` zu starten.

**Updates unter Windows kommen von selbst.** Plugcam sucht einmal am Tag nach einer neuen Version; gibt es eine, erscheint die Schaltfläche *Update*. Ein Klick lädt sie herunter, prüft ihre Signatur, installiert sie und startet Plugcam neu, das dann zeigt, was sich geändert hat. So aktualisieren sich sowohl die installierte als auch die portable Version, und die tägliche Suche lässt sich in den Einstellungen abschalten.

## Screenshots

<table>
  <tr>
    <td><img src="../screenshots/main-dark-de.png" alt=""></td>
    <td><img src="../screenshots/settings-de.png" alt=""></td>
  </tr>
  <tr>
    <td align="center">Dunkles Design wie Windows</td>
    <td align="center">Einstellungen</td>
  </tr>
  <tr>
    <td><img src="../screenshots/wizard-de.png" alt=""></td>
    <td><img src="../screenshots/settings-dark-de.png" alt=""></td>
  </tr>
  <tr>
    <td align="center">Ersteinrichtung</td>
    <td align="center">Einstellungen, dunkel</td>
  </tr>
</table>

## Voraussetzungen

- Windows 10 oder 11 (64-Bit, x86-64) oder 64-Bit-Linux (x86-64: Ubuntu, Debian, Fedora, Arch und ähnliche) mit `v4l2loopback` und `adb`. Für das Handy-Mikrofon: PipeWire oder PulseAudio.
- Ein Smartphone mit Android 12 oder neuer für die Kamera (ab Android 11 für den reinen Mikrofonmodus) und ein USB-Kabel, das Daten überträgt, oder dasselbe WLAN wie der PC.
- Unter Windows liefert meist Windows Update den USB-Treiber. Wird das Smartphone nicht gefunden, installiere den [Google-USB-Treiber](https://developer.android.com/studio/run/win-usb) oder den Treiber des Herstellers.

## Häufige Fragen

### Kann ich mein Android-Handy als Webcam für Windows oder Linux nutzen, ohne eine App zu installieren?

Ja, genau das macht Plugcam. Es startet per USB-Debugging für die Dauer der Übertragung den Kamerateil von scrcpy auf dem Smartphone und entfernt ihn wieder, wenn du aufhörst. Es wird keine APK installiert, und das Smartphone braucht kein Root, nur Android 12 oder neuer. Smartphones mit Android 14 oder neuer haben eventuell auch einen eingebauten USB-Webcam-Modus, wenn der Hersteller ihn freigeschaltet hat (bei Pixel-Geräten ist das so).

### Gibt es eine kostenlose Open-Source-Alternative zu DroidCam, Iriun oder iVCam?

Plugcam ist eine. Es ist Open Source unter Apache-2.0 und liefert bis zu 4K mit 30 fps, auf geeigneten Smartphones 60 fps, per USB oder WLAN, ohne Wasserzeichen, Werbung, Zeitlimit oder Konto. Seit Version 0.4.0 überträgt es auch das Mikrofon des Handys. Siehe [Im Vergleich](#im-vergleich).

### In welchen Programmen funktioniert Plugcam Camera?

Unter Windows in Desktop-Programmen und Browsern, die DirectShow-Kameras nutzen: Zoom, Discord, Telegram Desktop, OBS, Chrome, Edge und Firefox, also funktionieren auch Webanrufe wie Google Meet. Apps aus dem Microsoft Store, etwa die Windows-Kamera-App, sehen sie noch nicht; eine Media-Foundation-Kamera für sie ist geplant. Microsoft Teams wurde noch nicht getestet. Unter Linux ist Plugcam Camera ein V4L2-Gerät (`v4l2loopback`), sie erscheint also in allen Programmen, die V4L2-Kameras lesen.

### Brauche ich dafür OBS?

Nein. Plugcam registriert eine eigene Kamera, Video-Programme sehen sie also direkt. Mit scrcpy allein müsstest du unter Windows dessen Fenster in OBS aufnehmen und die virtuelle Kamera von OBS starten.

### Funktioniert Plugcam auch über WLAN?

Ja, seit Version 0.2.0. Öffne *Smartphones und WLAN* und kopple das Smartphone einmal per QR-Code oder sechsstelligem Code aus *Entwickleroptionen → Kabelloses Debugging*, oder drück *Über Kabel*, um ein Smartphone am Kabel ins WLAN zu holen. Gekoppelte Smartphones verbinden sich von selbst, sobald sie im Netzwerk auftauchen. Über WLAN hängt das Bild nie mehr als etwa eine halbe Sekunde hinterher: Plugcam springt nach vorn, statt die Verzögerung anwachsen zu lassen, und senkt die Bitrate, wenn das Netzwerk nicht mithält.

### Überträgt Plugcam auch den Ton?

Ja, das Mikrofon des Handys, seit Version 0.4.0. Drücke die Mikrofon-Taste neben der Kamera-Taste oder schalte es im Tray um, um nur die Kamera (Standard), Kamera und Mikrofon oder nur das Mikrofon zu senden, per USB oder WLAN. Standardmäßig ist es aus und verursacht dann keinen Audio-Aufwand. Unter Windows läuft der Ton in ein virtuelles Kabel: Plugcam findet ein vorhandenes oder installiert auf Wunsch das offizielle VB-CABLE (1,3 MB), und in deinen Apps wählst du den Ausgang dieses Kabels als Mikrofon (bei VB-CABLE: `CABLE Output`). Unter Linux legt Plugcam über PipeWire oder PulseAudio ein Gerät `Plugcam Microphone` an, ohne `sudo`. Übertragen wird nur das Mikrofon des Handys, nicht der Ton, den das Handy abspielt; der reine Mikrofonmodus funktioniert ab Android 11 (die Kamera braucht Android 12 oder neuer).

### Funktioniert Plugcam mit dem iPhone oder unter macOS?

Nein, Plugcam braucht ein Android-Smartphone und einen PC mit Windows oder Linux. Auf dem Mac mit einem iPhone ist Continuity Camera schon eingebaut.

### Funktioniert Plugcam unter Linux?

Ja, seit Version 0.3.0, unter 64-Bit-Linux (x86-64) als `.deb`-Paket oder AppImage (siehe [Loslegen](#linux)). Die virtuelle Kamera nutzt `v4l2loopback`, und Plugcam kann das Modul mit einem Klick laden, ohne eine bestehende Einrichtung (etwa die OBS-Virtual-Camera) anzutasten. Das Video wird auf der CPU mit OpenH264 dekodiert. Unter Linux installieren sich Updates nicht selbst: *Update* öffnet den Update-Dialog, in dem *Herunterladen* die Release-Seite auf GitHub öffnet.

### Welche Android-Handys funktionieren mit Plugcam?

Für die Kamera braucht Plugcam Android 12 oder neuer, weil scrcpy die Kamera erst ab Android 12 aufnehmen kann; der reine Mikrofonmodus funktioniert ab Android 11. Entwickelt und getestet wurde es mit einem OnePlus 11R (Android 15) und Chrome; andere Smartphones sollten genauso funktionieren. Manche Smartphones listen Objektive, die sie an Drittprogramme nicht streamen; Plugcam merkt das, blendet das Objektiv aus und wechselt zur Hauptkamera. Wenn dein Smartphone oder deine App nicht funktioniert, [eröffne bitte ein Issue](https://github.com/Qwinty/plugcam/issues) mit Smartphone-Modell und App. In Plugcam erstellt **Einstellungen → Diagnose → Bericht speichern** eine Datei, die du anhängen kannst.

### Ist Plugcam sicher?

Ja. Plugcam hat keine Server und keine Telemetrie: Video und Ton gehen nur von deinem Handy an deinen PC. Es geht nur online, um GitHub nach Updates zu fragen (das lässt sich abschalten) und, auf Wunsch, um VB-CABLE von VB-Audio herunterzuladen. Windows zeigt eventuell „Der Computer wurde durch Windows geschützt“, weil Plugcam noch nicht signiert ist: Klicke auf **Weitere Informationen → Trotzdem ausführen**. Der Code ist auf [GitHub](https://github.com/Qwinty/plugcam) offen, und die [Sicherheitsrichtlinie](../../SECURITY.md) erklärt, wie du einen Download prüfst.

Funktionsweise, Bauen aus dem Quellcode und Lizenzen: siehe [englisches README](../../README.md).

## Datenschutz

Plugcam hat keine Server und sendet nichts. Das Video geht per Kabel oder über dein lokales Netzwerk vom Smartphone zum PC und bleibt dort. Aus dem Internet ruft es nur einmal am Tag die Liste der Releases auf GitHub ab, um nach Updates zu suchen (abschaltbar in den Einstellungen) — sowie unter Windows, nur auf deinen ausdrücklichen Wunsch, das offizielle VB-CABLE-Treiberpaket von VB-Audio. Die Einstellungen liegen als JSON-Datei in `%APPDATA%\io.github.plugcam` unter Windows (bei der portablen Version im Ordner `data`) oder in deinem Konfigurationsordner unter Linux (üblicherweise `~/.config/io.github.plugcam`).

Lizenz: [Apache-2.0](../../LICENSE). Komponenten von Dritten: [THIRD_PARTY_NOTICES.md](../../THIRD_PARTY_NOTICES.md).
