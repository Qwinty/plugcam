// Strings may hold trusted inline HTML. Placeholders: {version} {win} {zip} {deb} {rpm} {appImage} {date} {langs} {windowsGuide} {linuxGuide} {micGuide}.
export default {
  size: { unit: 'MB', decimal: ',', sep: ' ' },
  months: ['Januar', 'Februar', 'März', 'April', 'Mai', 'Juni', 'Juli', 'August', 'September', 'Oktober', 'November', 'Dezember'],
  dateFormat: '{d}. {m} {y}',

  title: "Android-Handy als PC-Webcam & Mikrofon (Open Source) | Plugcam",
  description: "Leichte Rust-Desktop-App (GUI) für Windows & Linux: Android-Handy als Webcam & Mikrofon per USB/WLAN. DroidCam-, Iriun- & WO-Mic-Alternative ohne Handy-App.",
  ogTitle: 'Plugcam: Dein Android-Smartphone als Webcam und Mikrofon für Windows und Linux',
  ogDescription: "Leichte Rust-App (USB/WLAN): Webcam & Mikrofon ohne Handy-App, OBS und Wasserzeichen. Kostenlos & Open Source.",
  ldDescription: "Kostenlose, leichte Rust-Desktop-App (GUI): Android-Handy als Webcam & Mikrofon für Windows/Linux per USB/WLAN — ohne Handy-App, OBS & Wasserzeichen.",

  langLabel: 'Sprache',
  nav: { compare: 'Vergleich', faq: 'FAQ' },
  guides: {
    label: "Anleitungen",
    windows: "Windows-Einrichtung",
    linux: "Linux-Einrichtung",
    mic: "Android-Mikrofon am PC",
    alt: "DroidCam- & WO-Mic-Alternative",
    trouble: "Fehlerbehebung",
    langNote: "(teils auf Englisch)",
  },

  h1: 'Dein Android-Handy als Webcam und Mikrofon für Windows und Linux',
  lede: "Eine leichte grafische Rust-Desktop-App (GUI) für Windows und Linux — Kamera, Mikrofon oder beides, per USB oder WLAN, ein Knopf. Keine App auf dem Smartphone, keine Kommandozeile, kein OBS, keine Wasserzeichen. Kostenlose Open-Source-Alternative zu DroidCam, Iriun, iVCam und WO Mic.",
  download: 'Plugcam herunterladen',
  source: 'Quellcode auf GitHub',
  dl: {
    winExe: "Windows-Installer ({win})",
    winZip: "Portables .zip ({zip})",
    linDeb: "Linux .deb ({deb})",
    linRpm: "Fedora .rpm ({rpm})",
    linAppImage: "AppImage ({appImage})",
    all: "Alle Releases & SHA-256",
    note: "Windows-Build ohne Codesignatur — zuerst <a href=\"https://github.com/Qwinty/plugcam/blob/main/SECURITY.md\">SHA-256 prüfen</a>; SmartScreen warnt evtl. beim ersten Start (Weitere Informationen → Trotzdem ausführen).",
  },
  meta: 'Version {version} · {win} unter Windows, {deb} als .deb unter Linux · Android 12+ (Mikrofon: 11+) · Apache-2.0',
  shotAlt: 'Das Plugcam-Hauptfenster mit Vorschaubereich und rechts den Reglern für Kamera, Mikrofon, Objektiv und Farbe',

  why: {
    h2: 'Warum Plugcam',
    sub: '„Plugcam Camera“ erscheint neben deinen anderen Kameras in Zoom, Discord, Telegram Desktop, OBS, Chrome, Edge und Firefox — und bei einer installierten Version unter Windows 11 macht der optionale Modus „Windows-11-Kamera“ sie auch für die Windows-Kamera-App, das neue Microsoft Teams und Microsoft-Store-Apps verfügbar.',
    cards: [
      ['Nichts auf dem Smartphone', 'Plugcam startet während der Übertragung per USB-Debugging den Kamerateil von scrcpy auf dem Smartphone und entfernt ihn wieder, wenn du aufhörst. Keine APK, kein Root.'],
      ['USB oder WLAN', 'Kopple das Smartphone einmal per QR-Code oder sechsstelligem Code, oder hol es mit einem Klick vom Kabel ins WLAN. Danach verbindet es sich von selbst und bleibt bei dem Smartphone, das du gewählt hast.'],
      ['Bis zu 4K, 30 oder 60 fps', '4K, sofern die Kamera des Smartphones das aufnimmt, 60 fps auf geeigneten Smartphones. H.264 per Hardware (plus optional H.265/HEVC auf unterstützten Windows-PCs); unter Windows wird auf dem Grafikchip dekodiert, unter Linux mit OpenH264.'],
      ['Auch das Handy-Mikrofon', 'Sende das <a href="{micGuide}">Handy-Mikrofon</a> zusammen mit der Kamera oder allein per USB oder WLAN, mit Verstärkungsregler und sanftem Limiter. Nutzt ein virtuelles Kabel (oder VB-CABLE mit einem Klick) unter Windows und PipeWire oder PulseAudio unter Linux — ohne APK, FFmpeg und Root.'],
      ['Leicht für deinen PC', 'Unter Windows 5 MB Arbeitsspeicher im Infobereich, unter 1 % CPU beim Streaming und optionales Streaming bei Bedarf (das Smartphone wartet, bis eine App die Kamera öffnet). Ein Windows-Installer mit {win}, ein Linux-<code>.deb</code> mit {deb} oder ein Fedora-<code>.rpm</code> mit {rpm}.'],
      ['Dauerhaft kostenlos', 'Keine Wasserzeichen, keine Werbung, kein Zeitlimit, kein Konto, keine Telemetrie. Das Video verlässt weder deinen PC noch dein lokales Netzwerk.'],
      ['Alle Kamera-Regler', 'Front- oder Rückkamera und jedes Objektiv, Video pausieren mit neutraler Pause-Tafel, Zoom, Zuschnitt, Ausgabeformate 16:9 / 4:3 / 1:1 / 9:16, Taschenlampe, Drehung, Spiegelbild und Farbregler.'],
      ['Windows und Linux', 'Windows 10 und 11 (DirectShow standardmäßig + optionale Windows-11-Media-Foundation-Kamera; Installer oder portables Zip mit signierten Updates per Klick) und 64-Bit-Linux (<code>.deb</code>, <code>.rpm</code> oder AppImage mit <code>v4l2loopback</code>).'],
      ['13 Sprachen', '{langs}.'],
    ],
  },

  start: {
    h2: 'Loslegen',
    sub: 'Beim ersten Mal sind es drei Schritte. Danach reicht es, das Smartphone anzustecken oder im selben WLAN zu sein und einen Knopf zu drücken.',
    steps: [
      ['Plugcam installieren', 'Aus dem <a href="https://github.com/Qwinty/plugcam/releases/latest">neuesten Release</a>: Unter Windows startest du den Installer oder das portable Zip (fragt einmal nach Administratorrechten, um die Kamera hinzuzufügen; <a href="{windowsGuide}">Windows-Einrichtung</a>). Unter Linux installierst du das <code>.deb</code>, <code>.rpm</code> (Fedora) oder das AppImage plus <code>v4l2loopback</code> und klickst dann auf „Kamera hinzufügen“ (<a href="{linuxGuide}">Linux-Einrichtung</a>).'],
      ['USB-Debugging einschalten', 'Auf dem Smartphone: Einstellungen → Über das Telefon, siebenmal auf Build-Nummer tippen, dann Entwickleroptionen → USB-Debugging. Die markenabhängige Ersteinrichtung von Plugcam passt die Schritte für Samsung, Xiaomi, Pixel und OnePlus an.'],
      ['Anschließen und streamen', 'Tippe auf dem Smartphone auf Zulassen und drücke Kamera einschalten. Wähle in deiner Video-App Plugcam Camera. Für WLAN öffnest du Smartphones und WLAN in der Seitenleiste und koppelst das Smartphone per QR-Code oder Kopplungscode, oder du drückst Über Kabel. Du willst auch das <a href="{micGuide}">Handy-Mikrofon</a>? Drücke die Mikrofon-Taste neben der Kamera-Taste: Unter Linux funktioniert es sofort, unter Windows nutzt Plugcam ein vorhandenes virtuelles Kabel oder installiert VB-CABLE für dich.'],
    ],
  },

  alpha: 'Alpha',
  compare: {
    h2: 'Plugcam im Vergleich',
    sub: 'Die Apps, die man meist zuerst ausprobiert, Stand September 2026 (Mikrofonzeile im Dezember 2026 geprüft). Kostenlose Varianten ändern sich oft, deshalb führt jeder Name zur Seite des Anbieters.',
    apps: [
      ['App auf dem Smartphone', 'keine', 'ja', 'ja', 'ja', 'ja', 'Link to Windows'],
      ['Kostenloses Bild', 'bis 4K, 30 oder 60 fps', '640×480; HD mit Wasserzeichen', 'bis 4K, mit Wasserzeichen', 'Wasserzeichen; 640×480 nach der Testphase', 'bis 720p', '720p'],
      ['Werbung', 'keine', 'ja', 'ja', 'ja', 'keine', 'keine'],
      ['Verbindung', 'USB, WLAN', 'USB, WLAN', 'USB, WLAN', 'USB, WLAN', 'USB, WLAN', 'WLAN + Bluetooth'],
      ['Handy-Mikrofon', 'ja (USB oder WLAN, ohne Werbung oder Zeitlimit)', 'ja', 'ja', 'ja (Testlimits gelten)', 'ja (Audio-Einstellungen: nur macOS)', 'nein'],
      ['Open Source', 'ja, Apache-2.0', 'nur der PC-Client', 'nein', 'nein', 'nein', 'nein'],
      ['Download für Windows', '{win}', '98 MB', '8,8 MB, braucht .NET Desktop Runtime', 'etwa 43 MB', 'etwa 475 MB', 'in Windows 11 enthalten'],
    ],
    note: 'Plugcam überträgt seit Version 0.4.0 auch das Mikrofon des Handys und bietet seit Version 0.5.0 eine optionale Windows-11-Media-Foundation-Kamera für die Windows-Kamera-App, das neue Microsoft Teams und Microsoft-Store-Apps.',
    projectsH2: 'Weitere Open-Source-Projekte',
    projectsSub: 'Plugcam bietet unter Windows und Linux eine schlichte Ein-Klick-Desktop-App für Webcam und Mikrofon über ADB ganz ohne Handy-App und ohne OBS (Telescope hat ebenfalls einen Browser-Kamera-Modus ohne Handy-App). Andere punkten mit älteren Android-Versionen, Google Play oder Audioeffekten. scrcpy, auf dem Plugcam aufbaut, ist ein Kommandozeilenwerkzeug; Plugcam verpackt Kamera und Mikrofon in eine Ein-Klick-GUI mit Vorschau und Reglern. Abgeglichen mit dem jeweiligen README, Stand Dezember 2026.',
    projects: [
      ['App auf dem Smartphone', 'keine', 'APK (oder Browser-Kamera)', 'APK', 'APK', 'App (Google Play)', 'APK', 'keine'],
      ['Virtuelle Webcam', 'ja: DirectShow (Win) + opt. MF (Win 11), v4l2loopback (Linux)', 'ja: MF (Win 11), DirectShow (Win 10), v4l2loopback (Linux)', 'ja: MF (Win 11), DirectShow (Win 10), v4l2loopback (Linux)', 'ja, DirectShow (Windows)', 'ja, DirectShow (Windows)', 'ja, Media Foundation (Windows 11 22H2+)', 'unter Windows über OBS; unter Linux via v4l2loopback'],
      ['Handy-Mikrofon', 'ja (VB-CABLE unter Win; PipeWire/PulseAudio unter Linux)', 'ja', 'ja (WASAPI / PipeWire, RNNoise)', 'nein', 'nein', 'nein', 'Ton an PC (virtuelles Kabel für Mikrofon nötig)'],
      ['Verbindung', 'USB, WLAN', 'USB, WLAN', 'USB, WLAN, Bluetooth (Audio, Windows)', 'USB, WLAN', 'USB, WLAN', 'USB', 'USB, WLAN'],
      ['Android', '12+ (Mikrofon: 11+)', '8.0+ (oder iPhone im Browser)', '8.0+', '7.0+', '8.0+', '8.0+', '12+ für die Kamera'],
      ['Auf dem PC', 'schlichte Ein-Klick-GUI mit Vorschau, Reglern und Assistent (Win + Linux)', 'umfangreiche GUI mit Pro-Reglern und Plugins (Win + Linux)', 'Windows-GUI-Flyout; Linux-CLI & Dialoge', 'einfache Windows-GUI', 'Windows-GUI', 'Windows-Tray-App (Alpha)', 'Kommandozeile, das Fenster zeigt nur das Video'],
      ['Installation', 'Windows-Installer oder Zip (Auto-Update); Linux-.deb, .rpm oder AppImage', 'Windows-Installer oder Zip; Linux-AppImage oder tar.gz', 'Windows-Installer; Linux-.deb, .rpm oder AppImage', 'Zip, dann install.bat als Administrator', 'Windows-Installer', 'Zip, kein Installer', 'Zip oder winget'],
      ['Lizenz', 'Apache-2.0', 'AGPL-3.0', 'MIT', 'MIT', 'GPL-3.0', 'GPL-2.0', 'Apache-2.0'],
    ],
  },

  faq: {
    h2: 'Häufige Fragen',
    sub: 'Kurze Antworten auf das, was am häufigsten gefragt wird.',
    items: [
      ['Kann ich mein Android-Handy als Webcam für Windows oder Linux nutzen, ohne eine App auf dem Handy zu installieren?', 'Ja, genau das macht Plugcam. Es startet per USB-Debugging für die Dauer der Übertragung den Kamerateil von scrcpy auf dem Smartphone und entfernt ihn wieder, wenn du aufhörst. Es wird keine APK installiert, und das Smartphone braucht kein Root, nur Android 12 oder neuer. Smartphones mit Android 14 oder neuer haben eventuell auch einen eingebauten USB-Webcam-Modus, wenn der Hersteller ihn freigeschaltet hat (bei Pixel-Geräten ist das so).'],
      ['Gibt es eine kostenlose Open-Source-Alternative zu DroidCam, Iriun, iVCam oder WO Mic?', 'Plugcam ist eine. Es ist Open Source unter Apache-2.0 und liefert bis zu 4K mit 30 fps, auf geeigneten Smartphones 60 fps, per USB oder WLAN, ohne Wasserzeichen, Werbung, Zeitlimit oder Konto. Seit Version 0.4.0 überträgt es auch das Mikrofon des Handys. Siehe <a href="#compare">Plugcam im Vergleich</a>.'],
      ['In welchen Programmen funktioniert Plugcam Camera?', 'Unter Windows funktioniert DirectShow direkt in Zoom, Discord, Telegram Desktop, OBS, Chrome, Edge und Firefox (inkl. Google Meet). Ist Plugcam unter Windows 11 in <code>Program Files</code> installiert, aktiviere <b>Einstellungen → Video → Windows-11-Kamera</b> (einmalige Administratorabfrage), um <b>Plugcam Camera</b> zusätzlich per Media Foundation in der Windows-Kamera-App, der Vorschau in den Windows-Einstellungen, dem neuen Microsoft Teams und weiteren Microsoft-Store-Apps verfügbar zu machen. Unter Linux ist Plugcam Camera ein V4L2-Gerät (<code>v4l2loopback</code>), sie erscheint also in allen Programmen, die V4L2-Kameras lesen.'],
      ['Brauche ich dafür OBS?', 'Nein. Plugcam registriert eine eigene Kamera, Video-Programme sehen sie also direkt. Mit scrcpy allein müsstest du unter Windows dessen Fenster in OBS aufnehmen und die virtuelle Kamera von OBS starten.'],
      ['Funktioniert Plugcam auch über WLAN?', 'Ja, seit Version 0.2.0. Öffne Smartphones und WLAN und kopple das Smartphone einmal per QR-Code oder sechsstelligem Code aus Entwickleroptionen → Kabelloses Debugging, oder drück Über Kabel, um ein Smartphone am Kabel ins WLAN zu holen. Gekoppelte Smartphones verbinden sich von selbst, sobald sie im Netzwerk auftauchen. Über WLAN hängt das Bild nie mehr als etwa eine halbe Sekunde hinterher: Plugcam springt nach vorn, statt die Verzögerung anwachsen zu lassen, und senkt die Bitrate, wenn das Netzwerk nicht mithält.'],
      ['Überträgt Plugcam auch den Ton?', 'Ja, das Mikrofon des Handys, seit Version 0.4.0. Drücke die Mikrofon-Taste neben der Kamera-Taste oder schalte es im Tray um, um nur die Kamera (Standard), Kamera und Mikrofon oder nur das Mikrofon zu senden, per USB oder WLAN. Standardmäßig ist es aus und verursacht dann keinen Audio-Aufwand. Unter Windows läuft der Ton in ein virtuelles Kabel: Plugcam findet ein vorhandenes oder installiert auf Wunsch das offizielle VB-CABLE (1,3 MB), und in deinen Apps wählst du den Ausgang dieses Kabels als Mikrofon (bei VB-CABLE: <code>CABLE Output</code>). Unter Linux legt Plugcam über PipeWire oder PulseAudio ein Gerät <code>Plugcam Microphone</code> an, ohne <code>sudo</code>. Übertragen wird nur das Mikrofon des Handys, nicht der Ton, den das Handy abspielt; der reine Mikrofonmodus funktioniert ab Android 11 (die Kamera braucht Android 12 oder neuer). Siehe die <a href="{micGuide}">Anleitung zum Android-Mikrofon</a>.'],
      ['Funktioniert Plugcam unter Linux?', 'Ja, seit Version 0.3.0, unter 64-Bit-Linux als <code>.deb</code>-Paket, natives Fedora-<code>.rpm</code>-Paket oder AppImage (siehe <a href="{linuxGuide}">Linux-Einrichtung</a>). Die virtuelle Kamera nutzt <code>v4l2loopback</code>, und Plugcam kann das Modul mit einem Klick laden, ohne eine bestehende Einrichtung (etwa die OBS-Virtual-Camera) anzutasten. Das Video wird auf der CPU mit OpenH264 dekodiert. Unter Linux installieren sich Updates nicht selbst: Plugcam weist darauf hin und öffnet die Release-Seite. Das Handy-Mikrofon erscheint als <code>Plugcam Microphone</code> über PipeWire oder PulseAudio.'],
      ['Funktioniert Plugcam mit dem iPhone oder unter macOS?', 'Nein, Plugcam braucht ein Android-Smartphone und einen PC mit Windows oder Linux. Auf dem Mac mit einem iPhone ist Continuity Camera schon eingebaut.'],
      ['Welche Android-Handys funktionieren mit Plugcam?', 'Für die Kamera braucht Plugcam Android 12 oder neuer, weil scrcpy die Kamera erst ab Android 12 aufnehmen kann; der reine Mikrofonmodus funktioniert ab Android 11. Entwickelt und getestet wurde es mit einem OnePlus 11R (Android 15) und Chrome; andere Smartphones sollten genauso funktionieren. Manche Smartphones listen Objektive, die sie an Drittprogramme nicht streamen; Plugcam merkt das, blendet das Objektiv aus und wechselt zur Hauptkamera. Wenn dein Smartphone oder deine App nicht funktioniert, <a href="https://github.com/Qwinty/plugcam/issues">eröffne bitte ein Issue</a> mit Smartphone-Modell und App. In Plugcam erstellt Einstellungen → Diagnose → Bericht speichern eine Datei, die du anhängen kannst.'],
      ['Ist das sicher?', 'Ja. Plugcam hat keine Server und keine Telemetrie: Video und Ton gehen nur von deinem Smartphone zu deinem PC. Online geht es nur, um auf GitHub nach Updates zu suchen (abschaltbar) und, auf deinen Wunsch, um VB-CABLE von VB-Audio herunterzuladen. Windows zeigt eventuell „Der Computer wurde durch Windows geschützt“, weil Plugcam noch nicht codesigniert ist: Klicke auf <b>Weitere Informationen → Trotzdem ausführen</b>. Der Code ist offen auf <a href="https://github.com/Qwinty/plugcam">GitHub</a>, und die <a href="https://github.com/Qwinty/plugcam/blob/main/SECURITY.md">Sicherheitsrichtlinie</a> erklärt, wie du einen Download überprüfst.'],
      ["Ist Plugcam eine GUI für scrcpy?", "Plugcam ist eine eigenständige grafische Desktop-App (GUI) mit Live-Vorschau, Kamera- und Mikrofon-Tasten, Video pausieren, Objektiv-, Zoom-, Zuschnitt- und Farbreglern, WLAN-Kopplung und Tray-Symbol — im Alltag ist keine Kommandozeile nötig. Unter der Haube nutzt es <code>scrcpy-server</code> per ADB, um ohne APK auf das Handy zuzugreifen, und bringt einen eigenen nativen Rust-Dekoder, eine virtuelle Kamera via DirectShow / Windows-11-Media-Foundation / <code>v4l2loopback</code> sowie das virtuelle Mikrofon mit."],
    ],
  },

  final: 'Probier es mit deinem Smartphone aus',
  footer: {
    license: 'Plugcam ist freie Software unter <a href="https://github.com/Qwinty/plugcam/blob/main/LICENSE">Apache-2.0</a>, von Maxim Esipov. Basiert auf <a href="https://github.com/Genymobile/scrcpy">scrcpy</a>, <a href="https://github.com/tshino/softcam">Softcam</a> und <a href="https://github.com/cisco/openh264">OpenH264</a>.',
    updated: 'Aktualisiert am {date}',
    codeSigning: "Code-Signing-Richtlinie",
  },
};
