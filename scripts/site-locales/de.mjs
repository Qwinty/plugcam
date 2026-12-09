// Strings may hold trusted inline HTML. Placeholders: {version} {win} {deb} {date} {langs}.
export default {
  size: { unit: 'MB', decimal: ',', sep: ' ' },
  months: ['Januar', 'Februar', 'März', 'April', 'Mai', 'Juni', 'Juli', 'August', 'September', 'Oktober', 'November', 'Dezember'],
  dateFormat: '{d}. {m} {y}',

  title: 'Plugcam: Android-Handy als Webcam für Windows und Linux nutzen (kostenlos, Open Source)',
  description: 'Plugcam macht aus einem Android-Smartphone per USB oder WLAN eine Webcam für Windows und Linux. Keine App auf dem Smartphone, kein OBS, keine Wasserzeichen. Kostenlos und Open Source (Apache-2.0), auf Basis von scrcpy. Eine Alternative zu DroidCam, Iriun und iVCam.',
  ogTitle: 'Plugcam: Dein Android-Smartphone als Webcam für Windows und Linux',
  ogDescription: 'USB oder WLAN, ein Knopf. Keine App auf dem Smartphone, kein OBS, keine Wasserzeichen. Kostenlos und Open Source.',
  ldDescription: 'Macht aus einem Android-Smartphone per USB oder WLAN eine Webcam für Windows oder Linux, ohne App auf dem Smartphone, ohne OBS und ohne Wasserzeichen. Basiert auf scrcpy.',

  langLabel: 'Sprache',
  nav: { compare: 'Vergleich', faq: 'FAQ' },

  h1: 'Dein Android-Handy als Webcam für Windows und Linux',
  lede: 'USB-Kabel oder WLAN, ein Knopf. Keine App auf dem Smartphone, kein OBS, keine Wasserzeichen. Plugcam ist eine kostenlose Open-Source-Alternative zu DroidCam, Iriun und iVCam und basiert auf scrcpy.',
  download: 'Plugcam herunterladen',
  source: 'Quellcode auf GitHub',
  meta: 'Version {version} · {win} unter Windows, {deb} als .deb unter Linux · Android 12 oder neuer · Apache-2.0',
  shotAlt: 'Das Plugcam-Fenster mit dem Bild der Smartphone-Kamera und rechts den Reglern für Kamera, Zoom und Farbe',

  why: {
    h2: 'Warum Plugcam',
    sub: '„Plugcam Camera“ erscheint neben deinen anderen Kameras in Zoom, Discord, Telegram Desktop, OBS, Chrome, Edge und Firefox, also funktionieren auch Browser-Anrufe wie Google Meet.',
    cards: [
      ['Nichts auf dem Smartphone', 'Plugcam startet während der Übertragung per USB-Debugging den Kamerateil von scrcpy auf dem Smartphone und entfernt ihn wieder, wenn du aufhörst. Keine APK, kein Root.'],
      ['USB oder WLAN', 'Kopple das Smartphone einmal per QR-Code oder sechsstelligem Code, oder hol es mit einem Klick vom Kabel ins WLAN. Danach verbindet es sich von selbst und bleibt bei dem Smartphone, das du gewählt hast.'],
      ['Bis zu 4K, 30 oder 60 fps', '4K, sofern die Kamera des Smartphones das aufnimmt, 60 fps auf geeigneten Smartphones. H.264 per Hardware auf dem Smartphone; unter Windows wird auf dem Grafikchip dekodiert, unter Linux mit OpenH264.'],
      ['Leicht für deinen PC', 'Unter Windows 7 MB Arbeitsspeicher im Infobereich und beim Streaming von dort unter 1 % CPU. Ein Windows-Installer mit {win} oder ein Linux-<code>.deb</code> mit {deb}.'],
      ['Dauerhaft kostenlos', 'Keine Wasserzeichen, keine Werbung, kein Zeitlimit, kein Konto, keine Telemetrie. Das Video verlässt weder deinen PC noch dein lokales Netzwerk.'],
      ['Alle Kamera-Regler', 'Front- oder Rückkamera und jedes Objektiv, Zoom, Zuschnitt, Ausgabeformate 16:9 / 4:3 / 1:1 / 9:16, Taschenlampe, Drehung, Spiegelbild und Farbregler.'],
      ['Windows und Linux', 'Windows 10 und 11 (Installer oder portables Zip mit signierten Updates per Klick) und 64-Bit-Linux (<code>.deb</code> oder AppImage mit <code>v4l2loopback</code>).'],
      ['13 Sprachen', '{langs}.'],
    ],
  },

  start: {
    h2: 'Loslegen',
    sub: 'Beim ersten Mal sind es drei Schritte. Danach reicht es, das Smartphone anzustecken oder im selben WLAN zu sein und einen Knopf zu drücken.',
    steps: [
      ['Plugcam installieren', 'Aus dem <a href="https://github.com/Qwinty/plugcam/releases/latest">neuesten Release</a>: Unter Windows startest du den Installer oder das portable Zip (fragt einmal nach Administratorrechten, um die Kamera hinzuzufügen). Unter Linux installierst du das <code>.deb</code> oder das AppImage plus <code>v4l2loopback</code> und klickst dann auf „Kamera hinzufügen“ (<a href="https://github.com/Qwinty/plugcam#linux">Linux-Einrichtung</a>).'],
      ['USB-Debugging einschalten', 'Auf dem Smartphone: Einstellungen → Über das Telefon, siebenmal auf Build-Nummer tippen, dann Entwickleroptionen → USB-Debugging. Die Ersteinrichtung von Plugcam führt dich hindurch.'],
      ['Anschließen und streamen', 'Tippe auf dem Smartphone auf Zulassen und drücke Kamera einschalten. Wähle in deiner Video-App Plugcam Camera. Für WLAN öffnest du Smartphones und WLAN in der Seitenleiste und koppelst das Smartphone per QR-Code oder Kopplungscode, oder du drückst Über Kabel.'],
    ],
  },

  alpha: 'Alpha',
  compare: {
    h2: 'Plugcam im Vergleich',
    sub: 'Die Apps, die man meist zuerst ausprobiert, Stand September 2026. Kostenlose Varianten ändern sich oft, deshalb führt jeder Name zur Seite des Anbieters.',
    apps: [
      ['App auf dem Smartphone', 'keine', 'ja', 'ja', 'ja', 'ja', 'Link to Windows'],
      ['Kostenloses Bild', 'bis 4K, 30 oder 60 fps', '640×480; HD mit Wasserzeichen', 'bis 4K, mit Wasserzeichen', 'Wasserzeichen; 640×480 nach der Testphase', 'bis 720p', '720p'],
      ['Werbung', 'keine', 'ja', 'ja', 'ja', 'keine', 'keine'],
      ['Verbindung', 'USB, WLAN', 'USB, WLAN', 'USB, WLAN', 'USB, WLAN', 'USB, WLAN', 'WLAN + Bluetooth'],
      ['Open Source', 'ja, Apache-2.0', 'nur der PC-Client', 'nein', 'nein', 'nein', 'nein'],
      ['Download für Windows', '{win}', '98 MB', '8,8 MB, braucht .NET Desktop Runtime', 'etwa 43 MB', 'etwa 475 MB', 'in Windows 11 enthalten'],
    ],
    note: 'Was Plugcam im Vergleich zu den kostenpflichtigen Apps noch fehlt: Ton.',
    projectsH2: 'Weitere Open-Source-Projekte',
    projectsSub: 'Von diesen Projekten gibt nur Plugcam Windows eine Webcam, ohne dass auf dem Smartphone etwas installiert wird und ohne OBS dazwischen. Die anderen können dafür Dinge, die Plugcam nicht kann: ältere Android-Versionen oder (BestCam) eine Kamera, die auch Apps aus dem Microsoft Store sehen. scrcpy, auf dem Plugcam aufbaut, ist ein Kommandozeilenwerkzeug; Plugcam macht aus seinem Kameramodus eine App mit Vorschau und Reglern. Abgeglichen mit dem README des jeweiligen Projekts, Stand September 2026.',
    projects: [
      ['App auf dem Smartphone', 'keine', 'ja', 'ja', 'ja', 'keine'],
      ['Virtuelle Webcam', 'ja: DirectShow unter Windows, v4l2loopback unter Linux', 'ja, DirectShow (Windows)', 'ja (Windows)', 'ja, Media Foundation (Windows 11 22H2+)', 'unter Windows über OBS oder ein anderes Programm, das Fenster aufnimmt; unter Linux eine Webcam'],
      ['Verbindung', 'USB, WLAN', 'USB, WLAN', 'USB, WLAN', 'USB', 'USB, WLAN'],
      ['Android', '12+', '7.0+', '8.0+', '8.0+', '12+ für die Kamera'],
      ['Auf dem PC', 'App mit Vorschau, Reglern und Einrichtungsassistent', 'App', 'App', 'Python-Skript, App angekündigt', 'Kommandozeile, das Fenster zeigt nur das Video'],
      ['Installation', 'Windows-Installer oder Zip (aktualisiert sich selbst); Linux-.deb oder AppImage', 'Zip, dann install.bat als Administrator', 'Installer', 'Zip, kein Installer', 'Zip oder winget'],
      ['Lizenz', 'Apache-2.0', 'MIT', 'GPL-3.0', 'GPL-2.0', 'Apache-2.0'],
    ],
  },

  faq: {
    h2: 'Häufige Fragen',
    sub: 'Kurze Antworten auf das, was am häufigsten gefragt wird.',
    items: [
      ['Kann ich mein Android-Handy als Webcam für Windows oder Linux nutzen, ohne eine App auf dem Handy zu installieren?', 'Ja, genau das macht Plugcam. Es startet per USB-Debugging für die Dauer der Übertragung den Kamerateil von scrcpy auf dem Smartphone und entfernt ihn wieder, wenn du aufhörst. Es wird keine APK installiert, und das Smartphone braucht kein Root, nur Android 12 oder neuer. Smartphones mit Android 14 oder neuer haben eventuell auch einen eingebauten USB-Webcam-Modus, wenn der Hersteller ihn freigeschaltet hat (bei Pixel-Geräten ist das so).'],
      ['Gibt es eine kostenlose Open-Source-Alternative zu DroidCam, Iriun oder iVCam?', 'Plugcam ist eine. Es ist Open Source unter Apache-2.0 und liefert bis zu 4K mit 30 fps, auf geeigneten Smartphones 60 fps, per USB oder WLAN, ohne Wasserzeichen, Werbung, Zeitlimit oder Konto. Was diese Apps haben und Plugcam noch nicht: Ton. Siehe <a href="#compare">Plugcam im Vergleich</a>.'],
      ['In welchen Programmen funktioniert Plugcam Camera?', 'Unter Windows in Desktop-Programmen und Browsern, die DirectShow-Kameras nutzen: Zoom, Discord, Telegram Desktop, OBS, Chrome, Edge und Firefox, also funktionieren auch Browser-Anrufe wie Google Meet. Apps aus dem Microsoft Store, etwa die Windows-Kamera-App, sehen sie noch nicht; eine Media-Foundation-Kamera für sie ist geplant. Microsoft Teams wurde noch nicht getestet. Unter Linux ist Plugcam Camera ein V4L2-Gerät (<code>v4l2loopback</code>), sie erscheint also in allen Programmen, die V4L2-Kameras lesen.'],
      ['Brauche ich dafür OBS?', 'Nein. Plugcam registriert eine eigene Kamera, Video-Programme sehen sie also direkt. Mit scrcpy allein müsstest du unter Windows dessen Fenster in OBS aufnehmen und die virtuelle Kamera von OBS starten.'],
      ['Funktioniert Plugcam auch über WLAN?', 'Ja, seit Version 0.2.0. Öffne Smartphones und WLAN und kopple das Smartphone einmal per QR-Code oder sechsstelligem Code aus Entwickleroptionen → Kabelloses Debugging, oder drück Über Kabel, um ein Smartphone am Kabel ins WLAN zu holen. Gekoppelte Smartphones verbinden sich von selbst, sobald sie im Netzwerk auftauchen. Über WLAN hängt das Bild nie mehr als etwa eine halbe Sekunde hinterher: Plugcam springt nach vorn, statt die Verzögerung anwachsen zu lassen, und senkt die Bitrate, wenn das Netzwerk nicht mithält.'],
      ['Überträgt Plugcam auch den Ton?', 'Nein, Plugcam überträgt nur das Bild. Nutze das Mikrofon des PCs oder ein Headset.'],
      ['Funktioniert Plugcam unter Linux?', 'Ja, seit Version 0.3.0, unter 64-Bit-Linux als <code>.deb</code>-Paket oder AppImage (siehe <a href="https://github.com/Qwinty/plugcam#linux">Linux-Einrichtung</a>). Die virtuelle Kamera nutzt <code>v4l2loopback</code>, und Plugcam kann das Modul mit einem Klick laden, ohne eine bestehende Einrichtung (etwa die OBS-Virtual-Camera) anzutasten. Das Video wird auf der CPU mit OpenH264 dekodiert. Unter Linux installieren sich Updates nicht selbst: Plugcam weist darauf hin und öffnet die Release-Seite.'],
      ['Funktioniert Plugcam mit dem iPhone oder unter macOS?', 'Nein, Plugcam braucht ein Android-Smartphone und einen PC mit Windows oder Linux. Auf dem Mac mit einem iPhone ist Continuity Camera schon eingebaut.'],
      ['Welche Android-Handys funktionieren mit Plugcam?', 'Plugcam braucht Android 12 oder neuer, weil scrcpy die Kamera erst ab Android 12 aufnehmen kann. Entwickelt und getestet wurde es mit einem OnePlus 11R (Android 15) und Chrome; andere Smartphones sollten genauso funktionieren. Manche Smartphones listen Objektive, die sie an Drittprogramme nicht streamen; Plugcam merkt das, blendet das Objektiv aus und wechselt zur Hauptkamera. Wenn dein Smartphone oder deine App nicht funktioniert, <a href="https://github.com/Qwinty/plugcam/issues">eröffne bitte ein Issue</a> mit Smartphone-Modell und App. In Plugcam erstellt Einstellungen → Diagnose → Bericht speichern eine Datei, die du anhängen kannst.'],
      ['Ist das sicher?', 'Plugcam hat keine Server und sendet nichts irgendwohin: Das Video geht vom Smartphone über das Kabel oder dein lokales Netzwerk zum PC und bleibt dort. Das Einzige, was Plugcam abruft, ist einmal am Tag die Liste der Releases auf GitHub, um nach Updates zu suchen; das lässt sich abschalten. Der Quellcode liegt auf <a href="https://github.com/Qwinty/plugcam">GitHub</a>.'],
    ],
  },

  final: 'Probier es mit deinem Smartphone aus',
  footer: {
    license: 'Plugcam ist freie Software unter <a href="https://github.com/Qwinty/plugcam/blob/main/LICENSE">Apache-2.0</a>, von Maxim Esipov. Basiert auf <a href="https://github.com/Genymobile/scrcpy">scrcpy</a>, <a href="https://github.com/tshino/softcam">Softcam</a> und <a href="https://github.com/cisco/openh264">OpenH264</a>.',
    updated: 'Aktualisiert am {date}',
  },
};
