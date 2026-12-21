// Strings may hold trusted inline HTML. Placeholders: {version} {win} {zip} {deb} {rpm} {appImage} {date} {langs} {windowsGuide} {linuxGuide} {micGuide}.
export default {
  size: { unit: 'MB', decimal: '.', sep: ' ' },
  months: ['1月', '2月', '3月', '4月', '5月', '6月', '7月', '8月', '9月', '10月', '11月', '12月'],
  dateFormat: '{y}年{M}月{d}日',

  title: "AndroidスマホをPCのWebカメラ・マイクにする無料アプリ | Plugcam",
  description: "軽量なRust製GUIデスクトップアプリ（Windows・Linux対応）。USB/Wi-FiでAndroidをWebカメラとマイクに。スマホアプリ・OBS・透かし不要のDroidCam・Iriun・WO Mic代替。",
  ogTitle: 'Plugcam: Android スマホを Windows・Linux の Web カメラとマイクに',
  ogDescription: "軽量 Rust 製アプリ（USB/Wi-Fi）：APK・OBS・透かし不要の Web カメラ＆マイク。無料オープンソース。",
  ldDescription: "軽量 Rust 製 GUI デスクトップアプリ（無料・オープンソース）。USB/Wi-Fi で Android を Windows/Linux のカメラとマイクに（APK・OBS・透かし不要）。",

  langLabel: '言語',
  nav: { compare: '比較', faq: 'よくある質問' },

  h1: 'Android スマホを Windows と Linux の Web カメラとマイクに',
  lede: "Windows と Linux 向けの軽量な Rust 製グラフィカルデスクトップアプリ（GUI）。USB でも Wi-Fi でもボタン 1 つでカメラ・マイクの両方に対応します。スマホにアプリ不要、コマンドライン不要、OBS や透かしもなし。DroidCam、Iriun、iVCam、WO Mic の無料オープンソース代替です。",
  download: 'Plugcam をダウンロード',
  source: 'GitHub でソースを見る',
  dl: {
    winExe: "Windows インストーラー ({win})",
    winZip: "ポータブル .zip ({zip})",
    linDeb: "Linux .deb ({deb})",
    linRpm: "Fedora .rpm ({rpm})",
    linAppImage: "AppImage ({appImage})",
    all: "全リリースと SHA-256",
    note: "Windows 版はコード未署名です — まず <a href=\"https://github.com/Qwinty/plugcam/blob/main/SECURITY.md\">SHA-256 を検証</a>してください。初回起動時に SmartScreen が表示されることがあります（詳細情報 → 実行）。",
  },
  meta: 'バージョン {version} · Windows 版 {win}、Linux 向け .deb {deb} · Android 12 以降（マイクのみは 11 以降） · Apache-2.0',
  shotAlt: 'プレビュー領域と右側のカメラ・マイク・レンズ・色の調整コントロールを備えた Plugcam のメインウィンドウ',

  why: {
    h2: 'Plugcam の特長',
    sub: '「Plugcam Camera」は、Zoom、Discord、Telegram Desktop、OBS、Chrome、Edge、Firefox で他のカメラと並んで表示されます。さらに Windows 11 にインストールした版では、オプションの Windows 11 カメラモードを有効にすると、Windows のカメラアプリ、新しい Microsoft Teams、Microsoft Store アプリでも利用できます。',
    cards: [
      ['スマートフォンには何も入れません', '配信中だけ USB デバッグ経由で scrcpy のカメラ部分をスマートフォンで動かし、止めると削除します。APK も root 化も不要です。'],
      ['USB でも Wi-Fi でも', 'QR コードか 6 桁のコードで一度ペア設定するか、ケーブル接続中のスマートフォンをワンクリックで Wi-Fi に切り替えます。その後は自動で再接続し、選んだスマートフォンを使い続けます。'],
      ['最大 4K、30 または 60 fps', 'スマートフォンのカメラが撮影できれば 4K、対応機種なら 60 fps。ハードウェア H.264（対応する Windows PC ではオプションで H.265/HEVC も利用可能）でエンコードし、デコードは Windows では GPU、Linux では OpenH264 で行います。'],
      ['スマートフォンのマイクも', '<a href="{micGuide}">スマートフォンのマイク</a>をカメラと一緒にも単独でも USB・Wi-Fi 経由で送信でき、ゲイン調整とソフト リミッターも備えます。Windows は仮想ケーブル（またはワンクリック導入の VB-CABLE）、Linux は PipeWire / PulseAudio を利用し、APK・FFmpeg・root は不要です。'],
      ['PC に軽い', 'Windows ではタスクトレイ待機時 5 MB、配信中も CPU 1% 未満で、アプリがカメラを開いたときだけ配信するオンデマンド機能も選べます。Windows 用インストーラーは {win}、Linux 用の <code>.deb</code> は {deb}、Fedora 用の <code>.rpm</code> は {rpm} です。'],
      ['ずっと無料', '透かし、広告、時間制限、アカウント、テレメトリはありません。映像が PC とローカル ネットワークの外に出ることもありません。'],
      ['カメラの操作がひととおりそろう', '前面・背面カメラと各レンズの切り替え、ニュートラル画面でビデオを一時停止、ズーム、クロップ、16:9 / 4:3 / 1:1 / 9:16 の出力比率、ライト、回転、左右反転、色の調整。'],
      ['Windows と Linux に対応', 'Windows 10 / 11（既定で DirectShow ＋ オプションの Windows 11 Media Foundation カメラ、インストーラーまたはポータブル版 zip、署名付きアップデートはワンクリック）と、64 ビット Linux（<code>.deb</code>、<code>.rpm</code>、または AppImage、<code>v4l2loopback</code> を使用）。'],
      ['13 言語に対応', '{langs}。'],
    ],
  },

  start: {
    h2: '使い方',
    sub: '初回は 3 ステップです。2 回目以降は、スマートフォンをつなぐか同じ Wi-Fi に入って、ボタンを 1 つ押すだけです。',
    steps: [
      ['Plugcam をインストール', '<a href="https://github.com/Qwinty/plugcam/releases/latest">最新リリース</a>から入手します。Windows ではインストーラーまたはポータブル版 zip を実行します（カメラを追加するため、一度だけ管理者権限を求めます。<a href="{windowsGuide}">Windows のセットアップ</a>）。Linux では <code>.deb</code>、<code>.rpm</code>（Fedora）、または AppImage と <code>v4l2loopback</code> をインストールし、「カメラを追加」をクリックします（<a href="{linuxGuide}">Linux のセットアップ</a>）。'],
      ['USB デバッグをオンにする', 'スマートフォンで 設定 → デバイス情報 を開き、ビルド番号を 7 回タップして、開発者向けオプション → USB デバッグ をオンにします。Plugcam の初回ガイドは、Samsung、Xiaomi、Pixel、OnePlus の各メーカーに合わせて手順を案内します。'],
      ['つないで配信', 'スマートフォンで「許可」をタップし、カメラをオン を押します。ビデオ通話アプリで Plugcam Camera を選びます。Wi-Fi で使うには、サイドパネルの スマートフォンと Wi-Fi を開いて QR コードかペア設定コードでペア設定するか、ケーブルから を押します。<a href="{micGuide}">スマートフォンのマイク</a>も使うには、カメラ ボタンの隣にあるマイク ボタンを押します。Linux ではそのまま使え、Windows では Plugcam が既存の仮想ケーブルを使うか、VB-CABLE を導入します。'],
    ],
  },

  alpha: 'アルファ版',
  compare: {
    h2: '他のアプリとの比較',
    sub: '多くの人が最初に試すアプリです（2026 年 9 月時点。マイクの行のみ 2026 年 12 月に確認）。無料プランはよく変わるため、各名前は開発元のページにリンクしています。',
    apps: [
      ['スマートフォンのアプリ', '不要', '必要', '必要', '必要', '必要', 'Link to Windows'],
      ['無料版の映像', '最大 4K、30 または 60 fps', '640×480、HD は透かし入り', '最大 4K、透かし入り', '透かし入り、試用期間後は 640×480', '最大 720p', '720p'],
      ['広告', 'なし', 'あり', 'あり', 'あり', 'なし', 'なし'],
      ['接続', 'USB、Wi-Fi', 'USB、Wi-Fi', 'USB、Wi-Fi', 'USB、Wi-Fi', 'USB、Wi-Fi', 'Wi-Fi + Bluetooth'],
      ['スマートフォンのマイク', 'はい（USB または Wi-Fi、広告・時間制限なし）', 'はい', 'はい', 'はい（試用版の制限あり）', 'はい（音声コントロールは macOS のみ）', 'いいえ'],
      ['オープンソース', 'はい、<span class="nb">Apache-2.0</span>', 'PC 版クライアントのみ', 'いいえ', 'いいえ', 'いいえ', 'いいえ'],
      ['Windows 版のダウンロード', '{win}', '98 MB', '8.8 MB、.NET Desktop Runtime が必要', '約 43 MB', '約 475 MB', 'Windows 11 に標準搭載'],
    ],
    note: 'Plugcam はスマートフォンのマイクを送信でき（バージョン 0.4.0 から）、Windows のカメラアプリ、新しい Microsoft Teams、Microsoft Store アプリ向けのオプション Windows 11 Media Foundation カメラも備えています（バージョン 0.5.0 から）。',
    projectsH2: '他のオープンソース プロジェクト',
    projectsSub: 'Plugcam は、スマホにアプリを入れず OBS も使わずに ADB 経由で Windows と Linux へシンプルなワンボタン Web カメラ＆マイクアプリを提供します（Telescope もアプリ不要のブラウザカメラに対応しています）。ほかのプロジェクトには古い Android 対応、Google Play 配布、音声エフェクトなどの強みがあります。ベースとなっている scrcpy はコマンドラインツールで、Plugcam はそれをプレビューと調整機能付きのワンボタン GUI にまとめています。2026 年 12 月に各プロジェクトの README で確認しました。',
    projects: [
      ['スマホ側アプリ', '不要', 'APK（またはブラウザカメラ）', 'APK', 'APK', 'アプリ（Google Play）', 'APK', '不要'],
      ['仮想 Web カメラ', '対応：DirectShow（Win）＋オプション MF（Win 11）、v4l2loopback（Linux）', '対応：MF（Win 11）、DirectShow（Win 10）、v4l2loopback（Linux）', '対応：MF（Win 11）、DirectShow（Win 10）、v4l2loopback（Linux）', '対応、DirectShow（Windows）', '対応、DirectShow（Windows）', '対応、Media Foundation（Windows 11 22H2+）', 'Windows は OBS 経由、Linux は v4l2loopback'],
      ['スマホのマイク', '対応（Win は VB-CABLE、Linux は PipeWire/PulseAudio）', '対応', '対応（WASAPI / PipeWire、RNNoise）', '非対応', '非対応', '非対応', 'PC へ音声出力（マイク用途は仮想ケーブルが必要）'],
      ['接続方法', 'USB、Wi-Fi', 'USB、Wi-Fi', 'USB、Wi-Fi、Bluetooth（音声・Windows のみ）', 'USB、Wi-Fi', 'USB、Wi-Fi', 'USB', 'USB、Wi-Fi'],
      ['Android', '12+（マイクのみ 11+）', '8.0+（ブラウザで iPhone も可）', '8.0+', '7.0+', '8.0+', '8.0+', 'カメラは 12+'],
      ['PC 側', 'シンプルなワンボタン GUI（プレビュー・調整・初回ガイド付き、Win + Linux）', '多機能 GUI（Pro 設定・プラグイン対応、Win + Linux）', 'Windows は GUI、Linux は CLI とダイアログ', '基本的な Windows GUI', 'Windows GUI', 'Windows トレイアプリ（アルファ）', 'コマンドライン（映像のみのウィンドウ）'],
      ['インストール', 'Windows インストーラーまたは zip（自動更新）、Linux .deb / .rpm / AppImage', 'Windows インストーラーまたは zip、Linux AppImage または tar.gz', 'Windows インストーラー、Linux .deb / .rpm / AppImage', 'zip を展開して管理者として install.bat を実行', 'Windows インストーラー', 'zip（インストーラーなし）', 'zip または winget'],
      ['ライセンス', 'Apache-2.0', 'AGPL-3.0', 'MIT', 'MIT', 'GPL-3.0', 'GPL-2.0', 'Apache-2.0'],
    ],
  },

  faq: {
    h2: 'よくある質問',
    sub: 'よく聞かれることに、短くお答えします。',
    items: [
      ['スマホにアプリを入れずに Android を Windows や Linux の Web カメラにできますか？', 'はい、それが Plugcam の役割です。配信中だけ USB デバッグでスマートフォン上に scrcpy のカメラ部分を起動し、配信を止めると削除します。APK はインストールせず、root 化も不要で、必要なのは Android 12 以降だけです。Android 14 以降のスマートフォンには、メーカーが有効にしていれば USB Web カメラ モードが標準で備わっていることもあります（Pixel は対応）。'],
      ['DroidCam、Iriun、iVCam、WO Mic の代わりになる無料のオープンソース アプリはありますか？', 'Plugcam がその 1 つです。Apache-2.0 のオープンソースで、最大 4K・30 fps（対応機種なら 60 fps）の映像を USB でも Wi-Fi でも、透かし、広告、時間制限、アカウントなしで使えます。バージョン 0.4.0 からは、スマートフォンのマイクも送れます。詳しくは<a href="#compare">他のアプリとの比較</a>をご覧ください。'],
      ['Plugcam Camera はどのアプリで使えますか？', 'Windows では、DirectShow がそのまま Zoom、Discord、Telegram Desktop、OBS、Chrome、Edge、Firefox（Google Meet を含む）で動作します。Windows 11 で <code>Program Files</code> にインストールしている場合は、<b>設定 → ビデオ → Windows 11 カメラ</b>（管理者権限の確認が一度入ります）をオンにすると、Media Foundation 経由でも <b>Plugcam Camera</b> が公開され、Windows のカメラアプリ、Windows 設定のプレビュー、新しい Microsoft Teams、その他の Microsoft Store アプリでも使えます。Linux では Plugcam Camera は V4L2 デバイス（<code>v4l2loopback</code>）なので、V4L2 カメラを読み取るアプリから見えます。'],
      ['OBS は必要ですか？', 'いいえ。Plugcam は独自のカメラを登録するので、デスクトップのビデオ アプリから直接見えます。Windows で scrcpy だけを使う場合は、そのウィンドウを OBS でキャプチャし、OBS の仮想カメラを起動する必要があります。'],
      ['Plugcam は Wi-Fi でも使えますか？', 'はい、バージョン 0.2.0 から使えます。スマートフォンと Wi-Fi を開き、開発者向けオプション → ワイヤレス デバッグ に表示される QR コードか 6 桁のコードで一度ペア設定するか、ケーブルから を押してケーブル接続中のスマートフォンを Wi-Fi に切り替えます。ペア設定済みのスマートフォンは、ネットワーク上に現れると自動で接続されます。Wi-Fi 経由でも映像の遅れは約 0.5 秒を超えません。Plugcam は遅延をためずに最新の映像まで一気に進め、ネットワークが追いつかないときはビットレートを下げます。'],
      ['Plugcam で音声も送れますか？', 'はい、スマートフォンのマイクをバージョン 0.4.0 から送れます。カメラ ボタンの隣のマイク ボタンを押すか、トレイから切り替えると、カメラのみ（既定）、カメラとマイク、マイクのみのいずれかを USB または Wi-Fi 経由で送れます。既定ではオフで、オフの間は音声処理の負荷はありません。Windows では音声が仮想ケーブルに流れます。Plugcam はすでにあるケーブルを探すか、必要に応じて公式の VB-CABLE（1.3 MB）をインストールし、アプリ側ではそのケーブルの出力をマイクとして選びます（VB-CABLE の場合は <code>CABLE Output</code>）。Linux では PipeWire または PulseAudio 経由で <code>Plugcam Microphone</code> デバイスを追加し、<code>sudo</code> は不要です。送るのはスマートフォンのマイクだけで、スマートフォンが再生する音は送りません。マイクのみのモードは Android 11 以降で動作します（カメラは Android 12 以降が必要です）。 詳しくは <a href="{micGuide}">PC で使う Android スマートフォンのマイク（英語）</a>のガイドをご覧ください。'],
      ['Plugcam は Linux でも使えますか？', 'はい、バージョン 0.3.0 から、64 ビット Linux で <code>.deb</code> パッケージ、ネイティブな Fedora <code>.rpm</code> パッケージ、または AppImage として使えます（<a href="{linuxGuide}">Linux のセットアップ</a>を参照）。仮想カメラには <code>v4l2loopback</code> を使い、Plugcam はワンクリックで読み込めます。OBS 仮想カメラなど、すでにある設定には手を加えません。映像のデコードは OpenH264 を使って CPU で行います。Linux ではアップデートが自動でインストールされず、通知とリリース ページの表示だけを行います。スマートフォンのマイクは、PipeWire または PulseAudio 経由で <code>Plugcam Microphone</code> として表示されます。'],
      ['Plugcam は iPhone や Mac でも使えますか？', 'いいえ、Plugcam には Android スマートフォンと、Windows または Linux の PC が必要です。Mac と iPhone の組み合わせなら、連係カメラが標準で使えます。'],
      ['Plugcam に対応している Android スマホは？', 'カメラを使うには Android 12 以降が必要です（scrcpy がカメラを取り込めるのは Android 12 から）。マイクのみのモードは Android 11 以降で動作します。OnePlus 11R（Android 15）と Chrome で開発・テストしましたが、他のスマートフォンでも同じように動くはずです。スマートフォンによっては、他社アプリには映像を出さないレンズも一覧に含めます。Plugcam はそれを検出してそのレンズを隠し、メインカメラに切り替えます。お使いのスマートフォンやアプリで動かない場合は、機種名とアプリ名を添えて <a href="https://github.com/Qwinty/plugcam/issues">issue を作成</a>してください。Plugcam の 設定 → 診断 → レポートを保存 で、添付用のファイルを作れます。'],
      ['安全ですか？', 'はい。Plugcam にサーバーもテレメトリもなく、映像と音声はスマートフォンから PC へ直接送られるだけです。インターネットに接続するのは、GitHub でアップデートを確認するとき（オフにできます）と、ご希望の場合に VB-Audio から VB-CABLE をダウンロードするときだけです。Plugcam はまだコード署名されていないため、Windows に「Windows によって PC が保護されました」と表示されることがあります。その場合は <b>詳細情報 → 実行</b> をクリックしてください。コードは <a href="https://github.com/Qwinty/plugcam">GitHub</a> で公開されており、ダウンロードの確認方法は<a href="https://github.com/Qwinty/plugcam/blob/main/SECURITY.md">セキュリティ ポリシー</a>で説明しています。'],
      ["Plugcam は scrcpy の GUI 版ですか？", "Plugcam は、ライブプレビュー、カメラ・マイクのワンボタン切り替え、ビデオを一時停止、レンズ・ズーム・クロップ・色調整、Wi-Fi ペアリング、トレイ常駐を備えた独立した GUI デスクトップアプリです。普段使いにコマンドラインは不要です。内部では APK なしで映像と音声を取得するためだけに ADB 経由で <code>scrcpy-server</code> を使い、Rust 製デコーダー、DirectShow / Windows 11 Media Foundation / <code>v4l2loopback</code> 仮想カメラ、仮想マイクを独自に備えています。"],
    ],
  },

  guides: {
    label: "ガイド",
    windows: "Windows のセットアップ",
    linux: "Linux のセットアップ",
    mic: "PC で使う Android マイク",
    alt: "DroidCam・WO Mic との比較",
    trouble: "トラブルシューティング",
    langNote: "（英語）",
  },

  final: 'お手持ちのスマートフォンで試してみてください',
  footer: {
    license: 'Plugcam は <a href="https://github.com/Qwinty/plugcam/blob/main/LICENSE">Apache-2.0</a> のフリーソフトウェアです（作者: Maxim Esipov）。<a href="https://github.com/Genymobile/scrcpy">scrcpy</a>、<a href="https://github.com/tshino/softcam">Softcam</a>、<a href="https://github.com/cisco/openh264">OpenH264</a> をベースにしています。',
    updated: '更新: {date}',
    codeSigning: "コード署名ポリシー",
  },
};
