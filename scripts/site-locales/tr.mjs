// Strings may hold trusted inline HTML. Placeholders: {version} {win} {zip} {deb} {rpm} {appImage} {date} {langs} {windowsGuide} {linuxGuide} {micGuide}.
// UI terms follow app/src/lib/locales/tr.ts.
export default {
  size: { unit: 'MB', decimal: ',', sep: ' ' },
  months: ['Ocak', 'Şubat', 'Mart', 'Nisan', 'Mayıs', 'Haziran', 'Temmuz', 'Ağustos', 'Eylül', 'Ekim', 'Kasım', 'Aralık'],
  dateFormat: '{d} {m} {y}',

  title: "Android Telefonu PC Webcam & Mikrofon Yap (Ücretsiz) | Plugcam",
  description: "Windows ve Linux için hafif Rust masaüstü uygulaması (GUI): Android telefonu USB/Wi-Fi ile webcam ve mikrofon yapın. DroidCam, Iriun & WO Mic alternatifi.",
  ogTitle: 'Plugcam: Android telefonunuz Windows ve Linux için web kamerası ve mikrofon',
  ogDescription: "Hafif Rust uygulaması (USB/Wi-Fi): telefona uygulama, OBS ve filigran olmadan webcam ve mikrofon. Ücretsiz, açık kaynak.",
  ldDescription: "Ücretsiz, açık kaynaklı hafif Rust masaüstü uygulaması (GUI): Android telefonu USB/Wi-Fi ile Windows ve Linux webcam/mikrofonu yapar; APK, OBS ve filigran yok.",

  langLabel: 'Dil',
  nav: { compare: 'Karşılaştırma', faq: 'SSS' },

  h1: 'Android telefonunuz Windows ve Linux için web kamerası ve mikrofon',
  lede: "Windows ve Linux için hafif Rust grafik masaüstü uygulaması (GUI) — kamera, mikrofon ya da ikisi birden, USB veya Wi-Fi ile tek düğme. Telefona uygulama yok, komut satırı yok, OBS ve filigran yok. DroidCam, Iriun, iVCam ve WO Mic için ücretsiz, açık kaynaklı alternatif.",
  download: 'Plugcam’i indir',
  source: 'Kaynak kodu GitHub’da',
  dl: {
    winExe: "Windows yükleyici ({win})",
    winZip: "Taşınabilir .zip ({zip})",
    linDeb: "Linux .deb ({deb})",
    linRpm: "Fedora .rpm ({rpm})",
    linAppImage: "AppImage ({appImage})",
    all: "Tüm sürümler ve SHA-256",
    note: "Windows paketi henüz kod imzalı değil — önce <a href=\"https://github.com/Qwinty/plugcam/blob/main/SECURITY.md\">SHA-256 doğrulayın</a>; ilk açılışta SmartScreen uyarısı çıkabilir (Daha fazla bilgi → Yine de çalıştır).",
  },
  meta: 'Sürüm {version} · Windows’ta {win}, Linux’ta {deb} .deb · Android 12+ (mikrofon: 11+) · Apache-2.0',
  shotAlt: 'Önizleme alanı ve sağda kamera, mikrofon, lens ve renk denetimleriyle Plugcam ana penceresi',

  why: {
    h2: 'Neden Plugcam',
    sub: '“Plugcam Camera”, Zoom, Discord, Telegram Desktop, OBS, Chrome, Edge ve Firefox’ta diğer kameralarınızın yanında görünür — kurulu Windows 11 sürümlerinde isteğe bağlı Windows 11 kamerası kipi onu Windows Kamera, yeni Microsoft Teams ve Microsoft Store uygulamalarına da sunar.',
    cards: [
      ['Telefona hiçbir şey kurulmaz', 'Plugcam, siz yayın yaparken scrcpy’nin kamera kısmını USB hata ayıklama üzerinden çalıştırır, durduğunuzda kaldırır. APK yok, root yok.'],
      ['USB veya Wi-Fi', 'Telefonu bir kez QR kodu veya altı haneli kodla eşleyin ya da tek tıkla kablodan Wi-Fi’ye geçirin. Kendiliğinden yeniden bağlanır ve seçtiğiniz telefonda kalır.'],
      ['4K’ya kadar, 30 veya 60 fps', 'Telefonun kamerası çekebiliyorsa 4K, destekleyen telefonlarda 60 fps. Donanım H.264 (desteklenen Windows bilgisayarlarda isteğe bağlı H.265/HEVC dahil); Windows’ta GPU’da, Linux’ta OpenH264 ile çözülür.'],
      ['Telefon mikrofonu da', '<a href="{micGuide}">Telefonun mikrofonunu</a> kamerayla birlikte veya tek başına USB ya da Wi-Fi üzerinden gönderin; kazanç ayarı ve yumuşak sınırlayıcı dahildir. Windows’ta sanal kablo (veya tek tıkla VB-CABLE), Linux’ta PipeWire veya PulseAudio kullanır — APK, FFmpeg ve root gerekmez.'],
      ['Bilgisayarınızı yormaz', 'Windows’ta bildirim alanında 5 MB bellek, yayın yaparken %1’in altında işlemci ve isteğe bağlı yalnızca gerektiğinde yayın (uygulama kamerayı açana kadar telefon bekler). {win} Windows yükleyicisi, {deb} Linux <code>.deb</code> paketi veya {rpm} Fedora <code>.rpm</code> paketi.'],
      ['Sonsuza dek ücretsiz', 'Filigran, reklam, süre sınırı, hesap ve telemetri yok. Video bilgisayarınızdan ve yerel ağınızdan hiç çıkmaz.'],
      ['Tam kamera denetimi', 'Ön veya arka kamera ve her lens, nötr ekranla Videoyu duraklat, yakınlaştırma, kırpma, 16:9 / 4:3 / 1:1 / 9:16 çıkış şekilleri, el feneri, döndürme, ayna görüntüsü ve renk ayarları.'],
      ['Windows ve Linux', 'Windows 10 ve 11 (varsayılan olarak DirectShow + isteğe bağlı Windows 11 Media Foundation kamerası; yükleyici veya tek tıkla imzalı güncellemeli taşınabilir zip) ile 64 bit Linux (<code>.deb</code>, <code>.rpm</code> veya <code>v4l2loopback</code> kullanan AppImage).'],
      ['13 dil', '{langs}.'],
    ],
  },

  start: {
    h2: 'Başlarken',
    sub: 'İlk seferde üç adım var. Sonrasında telefonu takın ya da aynı Wi-Fi’de olun ve tek düğmeye basın.',
    steps: [
      ['Plugcam’i kurun', '<a href="https://github.com/Qwinty/plugcam/releases/latest">Son sürümden</a>: Windows’ta yükleyiciyi veya taşınabilir zip’i çalıştırın (kamerayı eklemek için bir kez yönetici izni ister; <a href="{windowsGuide}">Windows kurulumu</a>). Linux’ta <code>.deb</code>, <code>.rpm</code> (Fedora) veya AppImage ile birlikte <code>v4l2loopback</code> kurun, sonra “Kamerayı ekle”ye tıklayın (<a href="{linuxGuide}">Linux kurulumu</a>).'],
      ['USB hata ayıklamayı açın', 'Telefonda: Ayarlar → Telefon hakkında, “Yapım numarası”na yedi kez dokunun, sonra Geliştirici seçenekleri → USB hata ayıklama. Plugcam’in markaya duyarlı ilk kurulum rehberi adımları Samsung, Xiaomi, Pixel ve OnePlus için uyarlar.'],
      ['Takın ve yayın yapın', 'Telefonda “İzin ver”e dokunun ve “Kamerayı aç”a basın. Görüntülü görüşme uygulamanızda Plugcam Camera’yı seçin. Wi-Fi için yan paneldeki “Telefonlar ve Wi-Fi”yi açıp telefonu QR kodu veya eşleme koduyla eşleyin ya da “Kablodan”a basın. <a href="{micGuide}">Telefonun mikrofonunu</a> da mı istiyorsunuz? Kamera düğmesinin yanındaki mikrofon düğmesine basın: Linux’ta olduğu gibi çalışır, Windows’ta Plugcam mevcut bir sanal kabloyu kullanır ya da sizin için VB-CABLE’ı kurar.'],
    ],
  },

  alpha: 'alfa',
  compare: {
    h2: 'Diğer uygulamalarla karşılaştırma',
    sub: 'İnsanların genellikle ilk denediği uygulamalar, Eylül 2026 itibarıyla (mikrofon satırı Aralık 2026’da denetlendi). Ücretsiz planlar sık değişir; bu yüzden her ad üreticinin kendi sayfasına bağlanır.',
    apps: [
      ['Telefondaki uygulama', 'yok', 'var', 'var', 'var', 'var', 'Link to Windows'],
      ['Ücretsiz görüntü', '4K’ya kadar, 30 veya 60 fps', '640×480; HD’de filigran var', '4K’ya kadar, filigranlı', 'filigran; deneme sonrası 640×480', '720p’ye kadar', '720p'],
      ['Reklam', 'yok', 'var', 'var', 'var', 'yok', 'yok'],
      ['Bağlantı', 'USB, Wi-Fi', 'USB, Wi-Fi', 'USB, Wi-Fi', 'USB, Wi-Fi', 'USB, Wi-Fi', 'Wi-Fi + Bluetooth'],
      ['Telefon mikrofonu', 'evet (USB veya Wi-Fi, reklamsız ve süre sınırsız)', 'evet', 'evet', 'evet (deneme sınırları geçerli)', 'evet (ses denetimleri: yalnızca macOS)', 'hayır'],
      ['Açık kaynak', 'evet, Apache-2.0', 'yalnızca PC istemcisi', 'hayır', 'hayır', 'hayır', 'hayır'],
      ['Windows için indirme', '{win}', '98 MB', '8,8 MB, .NET Desktop Runtime gerekir', 'yaklaşık 43 MB', 'yaklaşık 475 MB', 'Windows 11’de yerleşik'],
    ],
    note: 'Plugcam telefonun mikrofonunu gönderir (0.4.0 sürümünden beri) ve Windows Kamera, yeni Microsoft Teams ile Microsoft Store uygulamaları için isteğe bağlı bir Windows 11 Media Foundation kamerası sunar (0.5.0 sürümünden beri).',
    projectsH2: 'Diğer açık kaynak projeler',
    projectsSub: 'Plugcam, Windows ve Linux için telefona hiçbir şey kurmadan ve araya OBS sokmadan ADB üzerinden tek tuşlu sade bir masaüstü web kamerası ve mikrofon uygulaması sunar (Telescope da uygulama gerektirmeyen bir tarayıcı kamera modu sunar). Diğerleri daha eski Android sürümleri, Google Play dağıtımı veya ses efektleri sunar. Plugcam’in dayandığı scrcpy bir komut satırı aracıdır; Plugcam bunu önizleme ve denetimli tek tuşlu bir GUI’ye dönüştürür. Aralık 2026’da her projenin README’siyle karşılaştırıldı.',
    projects: [
      ['Telefondaki uygulama', 'yok', 'APK (veya tarayıcı kamerası)', 'APK', 'APK', 'uygulama (Google Play)', 'APK', 'yok'],
      ['Sanal web kamerası', 'evet: DirectShow (Win) + isteğe bağlı MF (Win 11), v4l2loopback (Linux)', 'evet: MF (Win 11), DirectShow (Win 10), v4l2loopback (Linux)', 'evet: MF (Win 11), DirectShow (Win 10), v4l2loopback (Linux)', 'evet, DirectShow (Windows)', 'evet, DirectShow (Windows)', 'evet, Media Foundation (Windows 11 22H2+)', 'Windows’ta OBS ile; Linux’ta v4l2loopback'],
      ['Telefon mikrofonu', 'evet (Win’de VB-CABLE; Linux’ta PipeWire/PulseAudio)', 'evet', 'evet (WASAPI / PipeWire, RNNoise)', 'hayır', 'hayır', 'hayır', 'PC’ye ses (mikrofon için sanal kablo gerekir)'],
      ['Bağlantı', 'USB, Wi-Fi', 'USB, Wi-Fi', 'USB, Wi-Fi, Bluetooth (ses, Windows)', 'USB, Wi-Fi', 'USB, Wi-Fi', 'USB', 'USB, Wi-Fi'],
      ['Android', '12+ (mikrofon: 11+)', '8.0+ (veya tarayıcıyla iPhone)', '8.0+', '7.0+', '8.0+', '8.0+', 'kamera için 12+'],
      ['Bilgisayarda', 'önizleme, denetimler ve ilk kurulum rehberli sade tek tuşlu GUI (Win + Linux)', 'Pro denetimli ve eklentili kapsamlı GUI (Win + Linux)', 'Windows GUI açılır penceresi; Linux’ta CLI ve pencereler', 'temel Windows GUI', 'Windows GUI', 'Windows sistem tepsisi uygulaması (alpha)', 'komut satırı; pencere yalnızca videoyu gösterir'],
      ['Kurulum', 'Windows yükleyicisi veya zip (kendini günceller); Linux .deb, .rpm veya AppImage', 'Windows yükleyicisi veya zip; Linux AppImage veya tar.gz', 'Windows yükleyicisi; Linux .deb, .rpm veya AppImage', 'zip, sonra install.bat’ı yönetici olarak çalıştırın', 'Windows yükleyicisi', 'zip, yükleyici yok', 'zip veya winget'],
      ['Lisans', 'Apache-2.0', 'AGPL-3.0', 'MIT', 'MIT', 'GPL-3.0', 'GPL-2.0', 'Apache-2.0'],
    ],
  },

  faq: {
    h2: 'Sık sorulan sorular',
    sub: 'En çok sorulanlara kısa yanıtlar.',
    items: [
      ['Android telefonu, telefona uygulama kurmadan Windows veya Linux’ta web kamerası olarak kullanabilir miyim?', 'Evet, Plugcam tam olarak bunu yapar. Siz yayın yaparken scrcpy’nin kamera kısmını telefonda USB hata ayıklama üzerinden başlatır, durduğunuzda kaldırır. Hiçbir APK kurulmaz; telefonun root olması gerekmez, yalnızca Android 12 veya daha yenisi yeterlidir. Android 14 veya daha yeni telefonlarda, üretici açtıysa yerleşik bir USB web kamerası kipi de olabilir (Pixel’lerde var).'],
      ['DroidCam, Iriun, iVCam veya WO Mic için ücretsiz, açık kaynaklı bir alternatif var mı?', 'Plugcam böyle bir alternatif. Apache-2.0 altında açık kaynaktır ve USB ya da Wi-Fi üzerinden 30 fps’te 4K’ya, destekleyen telefonlarda 60 fps’ye kadar görüntü verir; filigran, reklam, süre sınırı ve hesap yoktur. 0.4.0 sürümünden beri telefonun mikrofonunu da gönderir. <a href="#compare">Karşılaştırmaya</a> bakın.'],
      ['Plugcam Camera’yı hangi uygulamalar kullanabilir?', 'Windows’ta DirectShow; Zoom, Discord, Telegram Desktop, OBS, Chrome, Edge ve Firefox’ta (Google Meet dahil) doğrudan çalışır. <code>Program Files</code> içine kurulu Windows 11 sistemlerde <b>Ayarlar → Video → Windows 11 kamerası</b> seçeneğini açarak (tek yönetici onayı) <b>Plugcam Camera</b>’yı Media Foundation üzerinden Windows Kamera, Windows Ayarları önizlemesi, yeni Microsoft Teams ve diğer Microsoft Store uygulamalarına da sunabilirsiniz. Linux’ta Plugcam Camera bir V4L2 aygıtıdır (<code>v4l2loopback</code>), bu yüzden V4L2 kameralarını okuyan uygulamalar onu görür.'],
      ['OBS’ye ihtiyacım var mı?', 'Hayır. Plugcam kendi kamerasını kaydeder; masaüstü video uygulamaları onu doğrudan görür. Windows’ta yalın scrcpy ile penceresini OBS’de yakalayıp OBS’nin sanal kamerasını başlatmanız gerekirdi.'],
      ['Plugcam Wi-Fi üzerinden çalışır mı?', 'Evet, 0.2.0 sürümünden beri. “Telefonlar ve Wi-Fi”yi açın ve telefonu bir kez Geliştirici seçenekleri → Kablosuz hata ayıklama’daki QR koduyla veya altı haneli kodla eşleyin; ya da kabloya takılı bir telefonu Wi-Fi’ye geçirmek için “Kablodan”a basın. Eşlenen telefonlar ağda göründüklerinde kendiliğinden bağlanır. Wi-Fi üzerinde görüntü yarım saniyeden fazla geride kalmaz: Plugcam gecikmenin birikmesine izin vermek yerine öne atlar, ağ yetişemezse bit hızını düşürür.'],
      ['Plugcam ses gönderir mi?', 'Evet, telefonun mikrofonunu, 0.4.0 sürümünden beri. Kamera düğmesinin yanındaki mikrofon düğmesine basın ya da tepsiden değiştirin; USB veya Wi-Fi üzerinden yalnızca kamera (varsayılan), kamera ve mikrofon ya da yalnızca mikrofon gönderebilirsiniz. Varsayılan olarak kapalıdır ve kapalıyken ses işleme yükü yoktur. Windows’ta ses bir sanal kabloya gider: Plugcam sahip olduğunuz bir kabloyu bulur ya da istek üzerine resmi VB-CABLE’ı (1,3 MB) kurar; uygulamalarınızda mikrofon olarak bu kablonun çıkışını seçersiniz (VB-CABLE için <code>CABLE Output</code>). Linux’ta Plugcam, PipeWire veya PulseAudio üzerinden <code>Plugcam Microphone</code> aygıtını ekler, <code>sudo</code> gerekmez. Yalnızca telefonun mikrofonunu gönderir, telefonun çaldığı sesi göndermez; yalnızca mikrofon modu Android 11’den itibaren çalışır (kamera için Android 12 veya daha yenisi gerekir). Ayrıntılar için <a href="{micGuide}">bilgisayarda Android mikrofonu (İngilizce)</a> rehberine bakın.'],
      ['Plugcam Linux’ta çalışır mı?', 'Evet, 0.3.0 sürümünden beri, 64 bit Linux’ta <code>.deb</code> paketi, yerel Fedora <code>.rpm</code> paketi veya AppImage olarak (bkz. <a href="{linuxGuide}">Linux kurulumu</a>). Sanal kamera <code>v4l2loopback</code> kullanır; Plugcam onu tek tıkla yükleyebilir ve mevcut düzene (örneğin OBS Virtual Camera) dokunmaz. Video, OpenH264 ile işlemcide çözülür. Linux’ta güncellemeler kendiliğinden kurulmaz: Plugcam sizi uyarır ve sürüm sayfasını açar. Telefon mikrofonu, PipeWire veya PulseAudio üzerinden <code>Plugcam Microphone</code> olarak görünür.'],
      ['Plugcam iPhone ile veya macOS’ta çalışır mı?', 'Hayır, Plugcam için Android telefon ve Windows ya da Linux’lu bir bilgisayar gerekir. iPhone’lu bir Mac’te Sürekli Kamera zaten yerleşik.'],
      ['Plugcam hangi Android telefonlarla çalışır?', 'Kamera için Android 12 veya daha yenisi gerekir (scrcpy kamerayı ancak Android 12’den itibaren yakalayabilir); yalnızca mikrofon modu Android 11’den itibaren çalışır. OnePlus 11R (Android 15) ve Chrome ile geliştirilip denendi; diğer telefonlar da aynı şekilde çalışmalı. Bazı telefonlar üçüncü taraf uygulamalara görüntü vermeyen lensleri listeler; Plugcam bunu fark eder, o lensi gizler ve ana kameraya geçer. Telefonunuz ya da uygulamanız çalışmazsa telefon modeli ve uygulamayla birlikte <a href="https://github.com/Qwinty/plugcam/issues">bir issue açın</a>. Plugcam’de Ayarlar → Tanılama → Raporu kaydet, ekleyebileceğiniz bir dosya oluşturur.'],
      ['Güvenli mi?', 'Evet. Plugcam’in sunucusu ve telemetrisi yoktur: video ve ses yalnızca telefonunuzdan bilgisayarınıza gider. Yalnızca GitHub’da güncellemeleri denetlemek için (kapatabilirsiniz) ve siz isterseniz VB-Audio’dan VB-CABLE indirmek için internete bağlanır. Plugcam henüz kod imzalı olmadığından Windows “Windows bilgisayarınızı korudu” uyarısı gösterebilir: <b>Daha fazla bilgi → Yine de çalıştır</b> seçeneğine tıklayın. Kod <a href="https://github.com/Qwinty/plugcam">GitHub</a>’da açıktır; <a href="https://github.com/Qwinty/plugcam/blob/main/SECURITY.md">güvenlik politikası</a> indirmeyi nasıl doğrulayacağınızı açıklar.'],
      ["Plugcam, scrcpy için bir grafik arayüz (GUI) mü?", "Plugcam; canlı önizleme, tek düğmeli kamera ve mikrofon denetimleri, Videoyu duraklat, lens/yakınlaştırma/kırpma/renk ayarları, Wi-Fi eşleştirme ve sistem tepsisi simgesi sunan bağımsız bir grafik masaüstü uygulamasıdır (GUI) — günlük kullanımda komut satırı gerekmez. Arka planda APK kurmadan görüntü ve ses almak için ADB üzerinden <code>scrcpy-server</code> kullanır; yerel Rust çözücüsü, DirectShow / Windows 11 Media Foundation / <code>v4l2loopback</code> sanal kamerası ve sanal mikrofonunu kendisi sağlar."],
    ],
  },

  guides: {
    label: "Rehberler",
    windows: "Windows kurulumu",
    linux: "Linux kurulumu",
    mic: "Bilgisayarda Android mikrofonu",
    alt: "DroidCam ve WO Mic alternatifi",
    trouble: "Sorun giderme",
    langNote: "(İngilizce)",
  },

  final: 'Telefonunuzla deneyin',
  footer: {
    license: 'Plugcam, Maxim Esipov tarafından geliştirilen <a href="https://github.com/Qwinty/plugcam/blob/main/LICENSE">Apache-2.0</a> lisanslı özgür bir yazılımdır. <a href="https://github.com/Genymobile/scrcpy">scrcpy</a>, <a href="https://github.com/tshino/softcam">Softcam</a> ve <a href="https://github.com/cisco/openh264">OpenH264</a> üzerine kurulmuştur.',
    updated: 'Güncelleme: {date}',
    codeSigning: "Kod imzalama politikası",
  },
};
