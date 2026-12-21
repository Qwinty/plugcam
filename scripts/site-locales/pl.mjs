// Strings may hold trusted inline HTML. Placeholders: {version} {win} {zip} {deb} {rpm} {appImage} {date} {langs} {windowsGuide} {linuxGuide} {micGuide}.
// UI terms follow app/src/lib/locales/pl.ts.
export default {
  size: { unit: 'MB', decimal: ',', sep: ' ' },
  months: ['stycznia', 'lutego', 'marca', 'kwietnia', 'maja', 'czerwca', 'lipca', 'sierpnia', 'września', 'października', 'listopada', 'grudnia'],
  dateFormat: '{d} {m} {y}',

  title: "Android jako kamera i mikrofon do PC (Open Source) | Plugcam",
  description: "Lekka aplikacja desktopowa w Rust (GUI) na Windows i Linux: Android jako kamera i mikrofon przez USB/Wi-Fi. Darmowa alternatywa DroidCam, Iriun i WO Mic.",
  ogTitle: 'Plugcam: telefon z Androidem jako kamera internetowa i mikrofon dla Windows i Linux',
  ogDescription: "Lekka aplikacja w Rust (USB/Wi-Fi): kamera i mikrofon bez APK, OBS i znaków wodnych. Za darmo, open source.",
  ldDescription: "Darmowa, lekka aplikacja desktopowa w Rust (GUI) open source: Android jako kamera i mikrofon dla Windows/Linux przez USB/Wi-Fi, bez APK, OBS i znaków wodnych.",

  langLabel: 'Język',
  nav: { compare: 'Porównanie', faq: 'FAQ' },

  h1: 'Telefon z Androidem jako kamera internetowa i mikrofon dla Windows i Linux',
  lede: "Lekka graficzna aplikacja desktopowa w Rust (GUI) dla Windows i Linux — kamera, mikrofon albo oba naraz, przez USB lub Wi-Fi, jednym przyciskiem. Bez aplikacji na telefonie, bez wiersza poleceń, bez OBS i znaków wodnych. Darmowa alternatywa open source dla DroidCam, Iriun, iVCam i WO Mic.",
  download: 'Pobierz Plugcam',
  source: 'Kod źródłowy na GitHubie',
  dl: {
    winExe: "Instalator Windows ({win})",
    winZip: "Przenośny .zip ({zip})",
    linDeb: "Linux .deb ({deb})",
    linRpm: "Fedora .rpm ({rpm})",
    linAppImage: "AppImage ({appImage})",
    all: "Wszystkie wydania i SHA-256",
    note: "Plik dla Windows nie jest jeszcze podpisany cyfrowo — najpierw <a href=\"https://github.com/Qwinty/plugcam/blob/main/SECURITY.md\">sprawdź SHA-256</a>; SmartScreen może ostrzec przy pierwszym uruchomieniu (Więcej informacji → Uruchom mimo to).",
  },
  meta: 'Wersja {version} · {win} na Windows, {deb} (.deb) na Linux · Android 12+ (mikrofon: 11+) · Apache-2.0',
  shotAlt: 'Główne okno Plugcam z obszarem podglądu; po prawej elementy sterowania kamerą, mikrofonem, obiektywem i kolorem',

  why: {
    h2: 'Dlaczego Plugcam',
    sub: '„Plugcam Camera” pojawia się obok innych kamer w Zoomie, Discordzie, Telegram Desktop, OBS, Chrome, Edge i Firefoksie — a w zainstalowanych wersjach na Windows 11 opcjonalny tryb kamery dla Windows 11 udostępnia ją też w aplikacji Aparat w Windows, nowym Microsoft Teams i aplikacjach z Microsoft Store.',
    cards: [
      ['Nic na telefonie', 'Na czas transmisji Plugcam uruchamia część kamerową scrcpy przez debugowanie USB, a po zatrzymaniu ją usuwa. Bez APK i bez roota.'],
      ['USB lub Wi-Fi', 'Sparuj telefon raz kodem QR lub sześciocyfrowym kodem albo przełącz go z kabla na Wi-Fi jednym kliknięciem. Łączy się sam i zostaje przy telefonie, który wybrałeś.'],
      ['Do 4K, 30 lub 60 kl./s', '4K, jeśli kamera telefonu to nagrywa, 60 kl./s na telefonach, które to obsługują. Sprzętowy H.264 (oraz opcjonalny H.265/HEVC na obsługujących go komputerach z Windows); dekodowanie na GPU w Windows i przez OpenH264 w Linuksie.'],
      ['Także mikrofon telefonu', 'Przesyłaj <a href="{micGuide}">mikrofon telefonu</a> razem z kamerą lub osobno przez USB albo Wi-Fi, z regulacją wzmocnienia i łagodnym limiterem. Korzysta z wirtualnego kabla (lub VB-CABLE jednym kliknięciem) w Windows oraz PipeWire lub PulseAudio w Linuksie — bez APK, FFmpeg i roota.'],
      ['Lekki dla komputera', 'W Windows 5 MB pamięci w zasobniku, poniżej 1% procesora podczas transmisji oraz opcjonalna transmisja na żądanie (telefon czeka, aż aplikacja otworzy kamerę). Instalator dla Windows ma {win}, pakiet <code>.deb</code> dla Linuksa {deb}, a pakiet <code>.rpm</code> dla Fedory {rpm}.'],
      ['Za darmo na stałe', 'Bez znaków wodnych, reklam, limitów czasu, konta i telemetrii. Obraz nigdy nie opuszcza komputera i sieci lokalnej.'],
      ['Pełna kontrola kamery', 'Kamera przednia lub tylna i każdy obiektyw, Wstrzymaj wideo z neutralną planszą, zoom, kadrowanie, proporcje 16:9 / 4:3 / 1:1 / 9:16, latarka, obrót, odbicie lustrzane i ustawienia koloru.'],
      ['Windows i Linux', 'Windows 10 i 11 (domyślnie DirectShow + opcjonalna kamera Media Foundation dla Windows 11; instalator lub przenośny zip z podpisanymi aktualizacjami jednym kliknięciem) oraz 64-bitowy Linux (<code>.deb</code>, <code>.rpm</code> lub AppImage z <code>v4l2loopback</code>).'],
      ['13 języków', '{langs}.'],
    ],
  },

  start: {
    h2: 'Jak zacząć',
    sub: 'Za pierwszym razem są trzy kroki. Potem wystarczy podłączyć telefon albo być w tej samej sieci Wi-Fi i nacisnąć jeden przycisk.',
    steps: [
      ['Zainstaluj Plugcam', 'Z <a href="https://github.com/Qwinty/plugcam/releases/latest">najnowszego wydania</a>: w Windows uruchom instalator lub przenośny zip (raz poprosi o uprawnienia administratora, żeby dodać kamerę; <a href="{windowsGuide}">instalacja w Windows</a>). W Linuksie zainstaluj <code>.deb</code>, <code>.rpm</code> (Fedora) lub AppImage razem z <code>v4l2loopback</code>, potem kliknij „Dodaj kamerę” (<a href="{linuxGuide}">instalacja w Linuksie</a>).'],
      ['Włącz debugowanie USB', 'Na telefonie: Ustawienia → Informacje o telefonie, stuknij siedem razy „Numer kompilacji”, potem Opcje programisty → Debugowanie USB. Przewodnik pierwszego uruchomienia w Plugcam dopasowuje kroki do marki telefonu (Samsung, Xiaomi, Pixel i OnePlus).'],
      ['Podłącz i nadawaj', 'Stuknij na telefonie „Zezwól” i naciśnij „Włącz kamerę”. W aplikacji do wideo wybierz Plugcam Camera. Dla Wi-Fi otwórz „Telefony i Wi-Fi” w panelu bocznym i sparuj telefon kodem QR lub kodem parowania albo naciśnij „Z kabla”. Chcesz też <a href="{micGuide}">mikrofon telefonu</a>? Naciśnij przycisk mikrofonu obok przycisku kamery: w Linuksie działa od razu, a w Windows Plugcam użyje istniejącego wirtualnego kabla albo zainstaluje VB-CABLE za ciebie.'],
    ],
  },

  alpha: 'alfa',
  compare: {
    h2: 'Porównanie z innymi aplikacjami',
    sub: 'Aplikacje, które ludzie zwykle wypróbowują najpierw, stan na wrzesień 2026 (wiersz mikrofonu sprawdzony w grudniu 2026). Darmowe plany często się zmieniają, więc każda nazwa prowadzi do strony producenta.',
    apps: [
      ['Aplikacja na telefonie', 'brak', 'tak', 'tak', 'tak', 'tak', 'Link to Windows'],
      ['Darmowy obraz', 'do 4K, 30 lub 60 kl./s', '640×480; HD ze znakiem wodnym', 'do 4K, ze znakiem wodnym', 'znak wodny; 640×480 po okresie próbnym', 'do 720p', '720p'],
      ['Reklamy', 'brak', 'są', 'są', 'są', 'brak', 'brak'],
      ['Połączenie', 'USB, Wi-Fi', 'USB, Wi-Fi', 'USB, Wi-Fi', 'USB, Wi-Fi', 'USB, Wi-Fi', 'Wi-Fi + Bluetooth'],
      ['Mikrofon telefonu', 'tak (USB lub Wi-Fi, bez reklam i limitu czasu)', 'tak', 'tak', 'tak (obowiązują limity wersji próbnej)', 'tak (sterowanie dźwiękiem: tylko macOS)', 'nie'],
      ['Open source', 'tak, Apache-2.0', 'tylko klient na PC', 'nie', 'nie', 'nie', 'nie'],
      ['Pobieranie dla Windows', '{win}', '98 MB', '8,8 MB, wymaga .NET Desktop Runtime', 'ok. 43 MB', 'ok. 475 MB', 'wbudowane w Windows 11'],
    ],
    note: 'Plugcam wysyła mikrofon telefonu (od wersji 0.4.0) i oferuje opcjonalną kamerę Media Foundation dla Windows 11 (od wersji 0.5.0) do aplikacji Aparat w Windows, nowego Microsoft Teams i aplikacji z Microsoft Store.',
    projectsH2: 'Inne projekty open source',
    projectsSub: 'Plugcam daje Windows i Linuxowi prostą jednoprzyciskową aplikację desktopową do kamery i mikrofonu przez ADB bez instalowania czegokolwiek na telefonie i bez OBS (Telescope oferuje też tryb kamery w przeglądarce bez aplikacji na telefonie). Pozostałe oferują starsze wersje Androida, Google Play lub efekty audio. scrcpy, na którym opiera się Plugcam, jest narzędziem wiersza poleceń; Plugcam zamyka jego tryb kamery i mikrofonu w jednoprzyciskowym GUI z podglądem i ustawieniami. Sprawdzone w README każdego projektu w grudniu 2026.',
    projects: [
      ['Aplikacja na telefonie', 'brak', 'APK (lub kamera w przeglądarce)', 'APK', 'APK', 'aplikacja (Google Play)', 'APK', 'brak'],
      ['Wirtualna kamera', 'tak: DirectShow (Win) + opcjonalnie MF (Win 11), v4l2loopback (Linux)', 'tak: MF (Win 11), DirectShow (Win 10), v4l2loopback (Linux)', 'tak: MF (Win 11), DirectShow (Win 10), v4l2loopback (Linux)', 'tak, DirectShow (Windows)', 'tak, DirectShow (Windows)', 'tak, Media Foundation (Windows 11 22H2+)', 'przez OBS w Windows; v4l2loopback w Linux'],
      ['Mikrofon telefonu', 'tak (VB-CABLE w Win; PipeWire/PulseAudio w Linux)', 'tak', 'tak (WASAPI / PipeWire, RNNoise)', 'nie', 'nie', 'nie', 'dźwięk na PC (do mikrofonu potrzebny wirtualny kabel)'],
      ['Połączenie', 'USB, Wi-Fi', 'USB, Wi-Fi', 'USB, Wi-Fi, Bluetooth (audio, Windows)', 'USB, Wi-Fi', 'USB, Wi-Fi', 'USB', 'USB, Wi-Fi'],
      ['Android', '12+ (mikrofon: 11+)', '8.0+ (lub iPhone w przeglądarce)', '8.0+', '7.0+', '8.0+', '8.0+', '12+ dla kamery'],
      ['Na komputerze', 'proste jednoprzyciskowe GUI z podglądem, kontrolkami i kreatorem (Win + Linux)', 'rozbudowane GUI z kontrolkami Pro i wtyczkami (Win + Linux)', 'panel GUI w Windows; CLI i okna dialogowe w Linux', 'podstawowe GUI (Windows)', 'GUI (Windows)', 'aplikacja w zasobniku Windows (alpha)', 'wiersz poleceń; okno pokazuje tylko obraz'],
      ['Instalacja', 'instalator lub zip Windows (autoaktualizacje); .deb, .rpm lub AppImage Linux', 'instalator lub zip Windows; AppImage lub tar.gz Linux', 'instalator Windows; .deb, .rpm lub AppImage Linux', 'zip, potem install.bat jako administrator', 'instalator Windows', 'zip, bez instalatora', 'zip lub winget'],
      ['Licencja', 'Apache-2.0', 'AGPL-3.0', 'MIT', 'MIT', 'GPL-3.0', 'GPL-2.0', 'Apache-2.0'],
    ],
  },

  faq: {
    h2: 'Najczęstsze pytania',
    sub: 'Krótkie odpowiedzi na to, o co pytają najczęściej.',
    items: [
      ['Czy mogę używać telefonu z Androidem jako kamery internetowej w Windows lub Linuksie bez instalowania aplikacji na telefonie?', 'Tak, właśnie to robi Plugcam. Na czas transmisji uruchamia na telefonie część kamerową scrcpy przez debugowanie USB, a po zatrzymaniu ją usuwa. Nie instaluje się żadne APK, telefon nie musi mieć roota, wystarczy Android 12 lub nowszy. Telefony z Androidem 14 lub nowszym mogą mieć też wbudowany tryb kamery internetowej USB, jeśli producent go włączył (Pixele mają).'],
      ['Czy jest darmowa alternatywa open source dla DroidCam, Iriun, iVCam lub WO Mic?', 'Plugcam jest jedną z nich. Jest open source na licencji Apache-2.0 i daje obraz do 4K przy 30 kl./s, a na telefonach, które to obsługują, 60 kl./s, przez USB lub Wi-Fi, bez znaku wodnego, reklam, limitu czasu i konta. Od wersji 0.4.0 wysyła też mikrofon telefonu. Zobacz <a href="#compare">porównanie</a>.'],
      ['Które aplikacje mogą używać Plugcam Camera?', 'W Windows DirectShow działa od razu w Zoomie, Discordzie, Telegram Desktop, OBS, Chrome, Edge i Firefoksie (w tym w Google Meet). Na Windows 11, gdy Plugcam jest zainstalowany w <code>Program Files</code>, włącz <b>Ustawienia → Wideo → Kamera dla Windows 11</b> (jedno okno uprawnień administratora), aby udostępnić <b>Plugcam Camera</b> także przez Media Foundation w aplikacji Aparat w Windows, podglądzie w Ustawieniach systemu Windows, nowym Microsoft Teams i innych aplikacjach z Microsoft Store. W Linuksie Plugcam Camera to urządzenie V4L2 (<code>v4l2loopback</code>), więc widzą je aplikacje czytające kamery V4L2.'],
      ['Czy potrzebuję OBS?', 'Nie. Plugcam rejestruje własną kamerę, więc desktopowe aplikacje do wideo widzą ją bezpośrednio. Z samym scrcpy w Windows musiałbyś przechwycić jego okno w OBS i uruchomić wirtualną kamerę OBS.'],
      ['Czy Plugcam działa przez Wi-Fi?', 'Tak, od wersji 0.2.0. Otwórz „Telefony i Wi-Fi” i sparuj telefon raz kodem QR lub sześciocyfrowym kodem z Opcje programisty → Debugowanie bezprzewodowe albo naciśnij „Z kabla”, żeby przełączyć na Wi-Fi telefon podłączony kablem. Sparowane telefony łączą się same, gdy pojawią się w sieci. Przez Wi-Fi obraz nigdy nie opóźnia się o więcej niż około pół sekundy: Plugcam przeskakuje do przodu zamiast pozwalać, by opóźnienie się kumulowało, i obniża przepływność, gdy sieć nie nadąża.'],
      ['Czy Plugcam przesyła dźwięk?', 'Tak, mikrofon telefonu, od wersji 0.4.0. Naciśnij przycisk mikrofonu obok przycisku kamery albo przełącz go w zasobniku, aby wysyłać tylko kamerę (domyślnie), kamerę i mikrofon albo sam mikrofon, przez USB lub Wi-Fi. Domyślnie jest wyłączony i wtedy nie ma żadnego narzutu na dźwięk. W Windows dźwięk trafia do wirtualnego kabla: Plugcam znajduje ten, który już masz, albo na życzenie instaluje oficjalny VB-CABLE (1,3 MB), a w aplikacjach jako mikrofon wybierasz wyjście tego kabla (w przypadku VB-CABLE — <code>CABLE Output</code>). W Linuksie Plugcam dodaje urządzenie <code>Plugcam Microphone</code> przez PipeWire lub PulseAudio, bez <code>sudo</code>. Wysyła tylko mikrofon telefonu, a nie dźwięk odtwarzany przez telefon; tryb samego mikrofonu działa od Androida 11 (kamera wymaga Androida 12 lub nowszego). Szczegóły: <a href="{micGuide}">mikrofon Androida na komputerze (po angielsku)</a>.'],
      ['Czy Plugcam działa w Linuksie?', 'Tak, od wersji 0.3.0, w 64-bitowym Linuksie jako pakiet <code>.deb</code>, natywny pakiet <code>.rpm</code> dla Fedory lub AppImage (zobacz <a href="{linuxGuide}">instalację w Linuksie</a>). Wirtualna kamera używa <code>v4l2loopback</code>, a Plugcam może go załadować jednym kliknięciem, nie ruszając istniejącej konfiguracji (np. OBS Virtual Camera). Obraz jest dekodowany na procesorze przez OpenH264. W Linuksie aktualizacje nie instalują się same: Plugcam powiadamia i otwiera stronę wydania. Mikrofon telefonu pojawia się jako <code>Plugcam Microphone</code> przez PipeWire lub PulseAudio.'],
      ['Czy Plugcam działa z iPhone’em lub na macOS?', 'Nie, Plugcam wymaga telefonu z Androidem i komputera z Windows lub Linuksem. Na Macu z iPhone’em Kamera ciągłości jest wbudowana.'],
      ['Jakie telefony z Androidem działają z Plugcam?', 'Kamera wymaga Androida 12 lub nowszego, bo scrcpy potrafi przechwytywać kamerę dopiero od Androida 12; tryb samego mikrofonu działa od Androida 11. Powstał i był testowany z OnePlus 11R (Android 15) i Chrome; inne telefony powinny działać tak samo. Niektóre telefony wymieniają obiektywy, z których nie nadają obrazu aplikacjom innych firm; Plugcam to zauważa, ukrywa taki obiektyw i przełącza na główną kamerę. Jeśli twój telefon lub aplikacja nie działa, <a href="https://github.com/Qwinty/plugcam/issues">zgłoś problem</a>, podając model telefonu i aplikację. W Plugcam Ustawienia → Diagnostyka → Zapisz raport tworzy plik do dołączenia.'],
      ['Czy to bezpieczne?', 'Tak. Plugcam nie ma serwerów ani telemetrii: obraz i dźwięk idą tylko z telefonu do komputera. Łączy się z internetem wyłącznie po to, by sprawdzić aktualizacje na GitHubie (można to wyłączyć) oraz, jeśli o to poprosisz, pobrać VB-CABLE od VB-Audio. Windows może pokazać „System Windows ochronił ten komputer”, ponieważ Plugcam nie jest jeszcze podpisany cyfrowo: kliknij <b>Więcej informacji → Uruchom mimo to</b>. Kod jest otwarty na <a href="https://github.com/Qwinty/plugcam">GitHub</a>, a <a href="https://github.com/Qwinty/plugcam/blob/main/SECURITY.md">polityka bezpieczeństwa</a> wyjaśnia, jak zweryfikować pobrany plik.'],
      ["Czy Plugcam to nakładka graficzna (GUI) na scrcpy?", "Plugcam to samodzielna graficzna aplikacja desktopowa (GUI) z podglądem na żywo, przyciskami kamery i mikrofonu, funkcją Wstrzymaj wideo, ustawieniami obiektywu, zoomu, kadrowania i koloru, parowaniem Wi-Fi oraz ikoną w zasobniku — w codziennym użyciu nie wymaga terminala. Pod spodem używa <code>scrcpy-server</code> przez ADB, by przesyłać obraz i dźwięk bez APK, i dodaje własny natywny dekoder w Rust, wirtualną kamerę DirectShow / Media Foundation dla Windows 11 / <code>v4l2loopback</code> oraz wirtualny mikrofon."],
    ],
  },

  guides: {
    label: "Poradniki",
    windows: "Konfiguracja w Windows",
    linux: "Konfiguracja w Linuksie",
    mic: "Mikrofon Androida na PC",
    alt: "Alternatywa dla DroidCam i WO Mic",
    trouble: "Rozwiązywanie problemów",
    langNote: "(po angielsku)",
  },

  final: 'Wypróbuj ze swoim telefonem',
  footer: {
    license: 'Plugcam to wolne oprogramowanie na licencji <a href="https://github.com/Qwinty/plugcam/blob/main/LICENSE">Apache-2.0</a>, autor: Maxim Esipov. Oparty na <a href="https://github.com/Genymobile/scrcpy">scrcpy</a>, <a href="https://github.com/tshino/softcam">Softcam</a> i <a href="https://github.com/cisco/openh264">OpenH264</a>.',
    updated: 'Zaktualizowano {date}',
    codeSigning: "Polityka podpisywania kodu",
  },
};
