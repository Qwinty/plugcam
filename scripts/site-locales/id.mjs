// Strings may hold trusted inline HTML. Placeholders: {version} {win} {zip} {deb} {rpm} {appImage} {date} {langs} {windowsGuide} {linuxGuide} {micGuide}.
export default {
  size: { unit: 'MB', decimal: ',', sep: ' ' },
  months: ['Januari', 'Februari', 'Maret', 'April', 'Mei', 'Juni', 'Juli', 'Agustus', 'September', 'Oktober', 'November', 'Desember'],
  dateFormat: '{d} {m} {y}',

  title: "HP Android Jadi Webcam & Mikrofon PC (Gratis, FOSS) | Plugcam",
  description: "Aplikasi desktop Rust ringan (GUI) untuk Windows & Linux: HP Android jadi webcam & mikrofon via USB/Wi-Fi. Alternatif DroidCam, Iriun & WO Mic tanpa APK.",
  ogTitle: 'Plugcam: HP Android jadi webcam dan mikrofon untuk Windows dan Linux',
  ogDescription: "Aplikasi Rust ringan (USB/Wi-Fi): webcam & mikrofon tanpa APK, OBS, dan watermark. Gratis & open source.",
  ldDescription: "Aplikasi desktop Rust ringan (GUI), gratis & open source: HP Android jadi webcam & mikrofon Windows/Linux via USB/Wi-Fi, tanpa APK, OBS, dan watermark.",

  langLabel: 'Bahasa',
  nav: { compare: 'Perbandingan', faq: 'FAQ' },

  h1: 'HP Android jadi webcam dan mikrofon untuk Windows dan Linux',
  lede: "Aplikasi desktop grafis Rust ringan (GUI) untuk Windows dan Linux — kamera, mikrofon, atau keduanya, lewat USB atau Wi-Fi, satu tombol. Tanpa aplikasi di HP, tanpa baris perintah, tanpa OBS, tanpa watermark. Alternatif gratis dan open source untuk DroidCam, Iriun, iVCam, dan WO Mic.",
  download: 'Unduh Plugcam',
  source: 'Kode sumber di GitHub',
  dl: {
    winExe: "Installer Windows ({win})",
    winZip: "Portable .zip ({zip})",
    linDeb: "Linux .deb ({deb})",
    linRpm: "Fedora .rpm ({rpm})",
    linAppImage: "AppImage ({appImage})",
    all: "Semua rilis & SHA-256",
    note: "Biner Windows belum bertanda tangan kode — <a href=\"https://github.com/Qwinty/plugcam/blob/main/SECURITY.md\">verifikasi SHA-256 terlebih dahulu</a>; SmartScreen mungkin memberi peringatan saat pertama dibuka (More info → Run anyway).",
  },
  meta: 'Versi {version} · {win} di Windows, .deb {deb} di Linux · Android 12+ (mikrofon: 11+) · Apache-2.0',
  shotAlt: 'Jendela utama Plugcam dengan area pratinjau serta kontrol kamera, mikrofon, lensa, dan warna di sisi kanan',

  why: {
    h2: 'Kenapa Plugcam',
    sub: '"Plugcam Camera" muncul di samping kamera lain Anda di Zoom, Discord, Telegram Desktop, OBS, Chrome, Edge, dan Firefox — dan pada instalasi Windows 11, mode opsional kamera Windows 11 juga menampilkannya di Kamera Windows, Microsoft Teams baru, dan aplikasi Microsoft Store.',
    cards: [
      ['Tidak ada yang dipasang di HP', 'Selama Anda streaming, Plugcam menjalankan bagian kamera scrcpy lewat debugging USB, lalu menghapusnya saat Anda berhenti. Tanpa APK, tanpa root.'],
      ['USB atau Wi-Fi', 'Pasangkan HP sekali lewat kode QR atau kode enam digit, atau pindahkan dari kabel ke Wi-Fi dengan satu klik. HP tersambung lagi sendiri dan tetap memakai HP yang Anda pilih.'],
      ['Sampai 4K, 30 atau 60 fps', '4K jika kamera HP mampu merekamnya, 60 fps di HP yang mendukung. H.264 hardware (plus H.265/HEVC opsional di PC Windows yang mendukung); didekode di GPU pada Windows dan dengan OpenH264 di Linux.'],
      ['Mikrofon HP juga', 'Kirim <a href="{micGuide}">mikrofon HP</a> bersama kamera atau sendiri lewat USB atau Wi-Fi, dengan pengatur gain dan limiter lembut. Memakai kabel virtual (atau VB-CABLE sekali klik) di Windows dan PipeWire atau PulseAudio di Linux — tanpa APK, FFmpeg, atau root.'],
      ['Ringan untuk PC Anda', 'Di Windows, hanya 5 MB memori di tray, di bawah 1% CPU saat streaming, dan mode streaming sesuai permintaan opsional (HP menunggu sampai aplikasi membuka kamera). Installer Windows {win}, <code>.deb</code> Linux {deb}, atau <code>.rpm</code> Fedora {rpm}.'],
      ['Gratis selamanya', 'Tanpa watermark, iklan, batas waktu, akun, atau telemetri. Video tidak pernah keluar dari PC dan jaringan lokal Anda.'],
      ['Kontrol kamera lengkap', 'Kamera depan atau belakang beserta setiap lensa, Jeda video dengan layar netral, zoom, crop, rasio keluaran 16:9 / 4:3 / 1:1 / 9:16, senter, rotasi, mirror, dan pengaturan warna.'],
      ['Windows dan Linux', 'Windows 10 dan 11 (DirectShow secara bawaan + kamera Media Foundation Windows 11 opsional; installer atau zip portabel dengan pembaruan bertanda tangan satu klik) dan Linux 64-bit (<code>.deb</code>, <code>.rpm</code>, atau AppImage dengan <code>v4l2loopback</code>).'],
      ['13 bahasa', '{langs}.'],
    ],
  },

  start: {
    h2: 'Cara memulai',
    sub: 'Pertama kali hanya tiga langkah. Setelah itu, cukup colokkan HP, atau berada di Wi-Fi yang sama, lalu tekan satu tombol.',
    steps: [
      ['Pasang Plugcam', 'Dari <a href="https://github.com/Qwinty/plugcam/releases/latest">rilis terbaru</a>: di Windows, jalankan installer atau zip portabel (meminta izin administrator sekali untuk menambahkan kamera; <a href="{windowsGuide}">panduan Windows</a>). Di Linux, pasang <code>.deb</code>, <code>.rpm</code> (Fedora), atau AppImage beserta <code>v4l2loopback</code>, lalu klik Tambahkan kamera (<a href="{linuxGuide}">panduan Linux</a>).'],
      ['Aktifkan debugging USB', 'Di HP: Setelan → Tentang ponsel, ketuk Nomor build tujuh kali, lalu Opsi developer → Debugging USB. Panduan awal Plugcam menyesuaikan langkah untuk Samsung, Xiaomi, Pixel, dan OnePlus.'],
      ['Colokkan dan mulai streaming', 'Ketuk Izinkan di HP dan tekan Nyalakan kamera. Di aplikasi video Anda, pilih Plugcam Camera. Untuk Wi-Fi, buka Ponsel dan Wi-Fi di panel samping lalu pasangkan HP dengan kode QR atau kode pemasangan, atau tekan Dari kabel. Ingin <a href="{micGuide}">mikrofon HP</a> juga? Tekan tombol mikrofon di samping tombol kamera: di Linux langsung bekerja, di Windows Plugcam memakai kabel virtual yang sudah ada atau memasang VB-CABLE untuk Anda.'],
    ],
  },

  alpha: 'alfa',
  compare: {
    h2: 'Perbandingan dengan aplikasi lain',
    sub: 'Aplikasi yang biasanya dicoba lebih dulu, per September 2026 (baris mikrofon diperiksa Desember 2026). Paket gratis sering berubah, jadi setiap nama mengarah ke halaman resmi pengembangnya.',
    apps: [
      ['Aplikasi di HP', 'tidak ada', 'ya', 'ya', 'ya', 'ya', 'Link to Windows'],
      ['Gambar versi gratis', 'sampai 4K, 30 atau 60 fps', '640×480; HD ada watermark', 'sampai 4K, dengan watermark', 'watermark; 640×480 setelah masa percobaan', 'sampai 720p', '720p'],
      ['Iklan', 'tidak ada', 'ada', 'ada', 'ada', 'tidak ada', 'tidak ada'],
      ['Koneksi', 'USB, Wi-Fi', 'USB, Wi-Fi', 'USB, Wi-Fi', 'USB, Wi-Fi', 'USB, Wi-Fi', 'Wi-Fi + Bluetooth'],
      ['Mikrofon HP', 'ya (USB atau Wi-Fi, tanpa iklan atau batas waktu)', 'ya', 'ya', 'ya (ada batasan uji coba)', 'ya (kontrol audio: hanya macOS)', 'tidak'],
      ['Open source', 'ya, Apache-2.0', 'hanya klien PC', 'tidak', 'tidak', 'tidak', 'tidak'],
      ['Unduhan untuk Windows', '{win}', '98 MB', '8,8 MB, butuh .NET Desktop Runtime', 'sekitar 43 MB', 'sekitar 475 MB', 'bawaan Windows 11'],
    ],
    note: 'Plugcam mengirim mikrofon HP (sejak versi 0.4.0) dan menyediakan kamera Media Foundation Windows 11 opsional (sejak versi 0.5.0) untuk Kamera Windows, Microsoft Teams baru, dan aplikasi Microsoft Store.',
    projectsH2: 'Proyek open source lainnya',
    projectsSub: 'Plugcam memberi Windows dan Linux aplikasi desktop webcam dan mikrofon satu tombol lewat ADB tanpa menginstal apa pun di ponsel dan tanpa OBS (Telescope juga punya mode kamera browser tanpa aplikasi ponsel). Proyek lain unggul di Android versi lama, distribusi Google Play, atau efek audio. scrcpy yang menjadi dasar Plugcam adalah alat baris perintah; Plugcam membungkusnya menjadi GUI satu tombol dengan pratinjau dan kontrol. Diperiksa dari README tiap proyek pada Desember 2026.',
    projects: [
      ['Aplikasi di ponsel', 'tidak ada', 'APK (atau kamera browser)', 'APK', 'APK', 'aplikasi (Google Play)', 'APK', 'tidak ada'],
      ['Webcam virtual', 'ya: DirectShow (Win) + MF opsional (Win 11), v4l2loopback (Linux)', 'ya: MF (Win 11), DirectShow (Win 10), v4l2loopback (Linux)', 'ya: MF (Win 11), DirectShow (Win 10), v4l2loopback (Linux)', 'ya, DirectShow (Windows)', 'ya, DirectShow (Windows)', 'ya, Media Foundation (Windows 11 22H2+)', 'lewat OBS di Windows; v4l2loopback di Linux'],
      ['Mikrofon ponsel', 'ya (VB-CABLE di Win; PipeWire/PulseAudio di Linux)', 'ya', 'ya (WASAPI / PipeWire, RNNoise)', 'tidak', 'tidak', 'tidak', 'audio ke PC (butuh kabel virtual untuk mic)'],
      ['Koneksi', 'USB, Wi-Fi', 'USB, Wi-Fi', 'USB, Wi-Fi, Bluetooth (audio, Windows)', 'USB, Wi-Fi', 'USB, Wi-Fi', 'USB', 'USB, Wi-Fi'],
      ['Android', '12+ (mikrofon: 11+)', '8.0+ (atau iPhone lewat browser)', '8.0+', '7.0+', '8.0+', '8.0+', '12+ untuk kamera'],
      ['Di PC', 'GUI satu tombol yang simpel dengan pratinjau, kontrol, dan panduan awal (Win + Linux)', 'GUI kaya fitur dengan kontrol Pro dan plugin (Win + Linux)', 'GUI flyout Windows; CLI & dialog di Linux', 'GUI Windows dasar', 'GUI Windows', 'aplikasi tray Windows (alpha)', 'baris perintah; jendela hanya menampilkan video'],
      ['Pemasangan', 'installer atau zip Windows (pembaruan otomatis); .deb, .rpm, atau AppImage Linux', 'installer atau zip Windows; AppImage atau tar.gz Linux', 'installer Windows; .deb, .rpm, atau AppImage Linux', 'zip, lalu jalankan install.bat sebagai administrator', 'installer Windows', 'zip, tanpa installer', 'zip atau winget'],
      ['Lisensi', 'Apache-2.0', 'AGPL-3.0', 'MIT', 'MIT', 'GPL-3.0', 'GPL-2.0', 'Apache-2.0'],
    ],
  },

  faq: {
    h2: 'Pertanyaan umum',
    sub: 'Jawaban singkat untuk pertanyaan yang paling sering muncul.',
    items: [
      ['Bagaimana cara memakai HP Android sebagai webcam di Windows atau Linux tanpa memasang aplikasi di HP?', 'Itulah yang dilakukan Plugcam. Selama streaming, Plugcam menjalankan bagian kamera scrcpy di HP lewat debugging USB dan menghapusnya saat Anda berhenti. Tidak ada APK yang dipasang, dan HP tidak perlu di-root, cukup Android 12 atau lebih baru. HP dengan Android 14 atau lebih baru mungkin juga punya mode webcam USB bawaan, jika pembuatnya mengaktifkannya (Pixel punya).'],
      ['Apakah ada alternatif gratis dan open source untuk DroidCam, Iriun, iVCam, atau WO Mic?', 'Plugcam salah satunya. Plugcam open source di bawah Apache-2.0 dan memberi gambar sampai 4K pada 30 fps, atau 60 fps di HP yang mendukung, lewat USB atau Wi-Fi, tanpa watermark, iklan, batas waktu, atau akun. Sejak versi 0.4.0 Plugcam juga mengirim mikrofon HP. Lihat <a href="#compare">perbandingan</a>.'],
      ['Aplikasi apa saja yang bisa memakai Plugcam Camera?', 'Di Windows, DirectShow langsung bekerja di Zoom, Discord, Telegram Desktop, OBS, Chrome, Edge, dan Firefox (termasuk Google Meet). Di Windows 11 yang terpasang di <code>Program Files</code>, aktifkan <b>Pengaturan → Video → Kamera Windows 11</b> (satu permintaan izin administrator) untuk juga menampilkan <b>Plugcam Camera</b> lewat Media Foundation di Kamera Windows, pratinjau Pengaturan Windows, Microsoft Teams baru, dan aplikasi Microsoft Store lainnya. Di Linux, Plugcam Camera adalah perangkat V4L2 (<code>v4l2loopback</code>), jadi aplikasi yang membaca kamera V4L2 dapat melihatnya.'],
      ['Apakah saya butuh OBS?', 'Tidak. Plugcam mendaftarkan kameranya sendiri, jadi aplikasi video desktop langsung melihatnya. Dengan scrcpy saja di Windows, Anda harus menangkap jendelanya di OBS dan menyalakan kamera virtual OBS.'],
      ['Apakah Plugcam bisa lewat Wi-Fi?', 'Bisa, sejak versi 0.2.0. Buka Ponsel dan Wi-Fi, lalu pasangkan HP sekali dengan kode QR atau kode enam digit dari Opsi developer → Debugging nirkabel, atau tekan Dari kabel untuk memindahkan HP yang tersambung kabel ke Wi-Fi. HP yang sudah dipasangkan tersambung sendiri saat muncul di jaringan. Lewat Wi-Fi, gambar tidak pernah tertinggal lebih dari sekitar setengah detik: Plugcam melompat maju alih-alih membiarkan jeda menumpuk, dan menurunkan bitrate jika jaringan tidak sanggup.'],
      ['Apakah Plugcam mengirim suara?', 'Ya, mikrofon HP, sejak versi 0.4.0. Tekan tombol mikrofon di samping tombol kamera, atau ubah dari tray, untuk mengirim hanya kamera (bawaan), kamera dan mikrofon, atau hanya mikrofon, lewat USB atau Wi-Fi. Mikrofon mati secara bawaan, sehingga tidak ada beban audio. Di Windows, suara masuk ke kabel virtual: Plugcam mencari kabel yang sudah Anda punya atau memasang VB-CABLE resmi (1,3 MB) atas permintaan, lalu di aplikasi Anda memilih output kabel tersebut sebagai mikrofon (untuk VB-CABLE, <code>CABLE Output</code>). Di Linux, Plugcam menambahkan perangkat <code>Plugcam Microphone</code> lewat PipeWire atau PulseAudio, tanpa <code>sudo</code>. Yang dikirim hanya mikrofon HP, bukan suara yang diputar HP; mode mikrofon saja berjalan mulai Android 11 (kamera membutuhkan Android 12 atau lebih baru). Panduannya: <a href="{micGuide}">mikrofon Android di PC</a>.'],
      ['Apakah Plugcam bisa dipakai di Linux?', 'Bisa, sejak versi 0.3.0, di Linux 64-bit sebagai paket <code>.deb</code>, paket <code>.rpm</code> asli Fedora, atau AppImage (lihat <a href="{linuxGuide}">panduan Linux</a>). Kamera virtualnya memakai <code>v4l2loopback</code> dan Plugcam dapat memuatnya dengan satu klik, tanpa mengganggu pengaturan yang sudah ada (seperti OBS Virtual Camera). Video didekode di CPU dengan OpenH264. Di Linux, pembaruan hanya memberi tahu dan membuka halaman rilis, tidak memasang sendiri. Mikrofon HP muncul sebagai <code>Plugcam Microphone</code> lewat PipeWire atau PulseAudio.'],
      ['Apakah Plugcam bisa dipakai dengan iPhone atau di macOS?', 'Tidak, Plugcam membutuhkan HP Android dan PC Windows atau Linux. Di Mac dengan iPhone, Continuity Camera sudah tersedia bawaan.'],
      ['HP Android apa saja yang cocok dengan Plugcam?', 'Kamera membutuhkan Android 12 atau lebih baru, karena scrcpy baru bisa menangkap kamera mulai Android 12; mode mikrofon saja berjalan mulai Android 11. Plugcam dibuat dan diuji dengan OnePlus 11R (Android 15) dan Chrome; HP lain seharusnya bekerja dengan cara yang sama. Beberapa HP mencantumkan lensa yang tidak mau mengalirkan gambar ke aplikasi pihak ketiga; Plugcam menyadarinya, menyembunyikan lensa itu, dan beralih ke kamera utama. Jika HP atau aplikasi Anda tidak berfungsi, silakan <a href="https://github.com/Qwinty/plugcam/issues">buka issue</a> dengan menyebut model HP dan aplikasinya. Di Plugcam, Pengaturan → Diagnostik → Simpan laporan membuat berkas untuk dilampirkan.'],
      ['Apakah aman?', 'Ya. Plugcam tidak punya server dan tidak ada telemetri: video dan suara hanya berpindah dari HP ke PC Anda. Plugcam hanya online untuk memeriksa pembaruan di GitHub (bisa dimatikan) dan, jika Anda meminta, untuk mengunduh VB-CABLE dari VB-Audio. Windows mungkin menampilkan "Windows protected your PC" karena Plugcam belum ditandatangani kodenya: klik <b>More info → Run anyway</b>. Kodenya terbuka di <a href="https://github.com/Qwinty/plugcam">GitHub</a>, dan <a href="https://github.com/Qwinty/plugcam/blob/main/SECURITY.md">kebijakan keamanan</a> menjelaskan cara memverifikasi unduhan.'],
      ["Apakah Plugcam adalah GUI untuk scrcpy?", "Plugcam adalah aplikasi desktop grafis (GUI) mandiri dengan pratinjau langsung, tombol kamera dan mikrofon sekali klik, Jeda video, kontrol lensa/zoom/crop/warna, pemasangan Wi-Fi, dan ikon tray — tanpa perlu baris perintah untuk pemakaian sehari-hari. Di balik layar ia memakai <code>scrcpy-server</code> lewat ADB agar tidak perlu APK di HP, lalu menambahkan dekoder Rust bawaan, kamera virtual DirectShow / Media Foundation Windows 11 / <code>v4l2loopback</code>, dan mikrofon virtual."],
    ],
  },

  guides: {
    label: "Panduan",
    windows: "Penyiapan Windows",
    linux: "Penyiapan Linux",
    mic: "Mikrofon Android di PC",
    alt: "Alternatif DroidCam & WO Mic",
    trouble: "Pemecahan masalah",
    langNote: "(sebagian bahasa Inggris)",
  },

  final: 'Coba dengan HP Anda',
  footer: {
    license: 'Plugcam adalah perangkat lunak bebas berlisensi <a href="https://github.com/Qwinty/plugcam/blob/main/LICENSE">Apache-2.0</a>, oleh Maxim Esipov. Dibangun di atas <a href="https://github.com/Genymobile/scrcpy">scrcpy</a>, <a href="https://github.com/tshino/softcam">Softcam</a>, dan <a href="https://github.com/cisco/openh264">OpenH264</a>.',
    updated: 'Diperbarui {date}',
    codeSigning: "Kebijakan penandatanganan kode",
  },
};
