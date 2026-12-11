<p align="center">
  <img src="../../src-tauri/icons/128x128@2x.png" width="112" height="112" alt="">
</p>

<h1 align="center">Plugcam</h1>

<p align="center">
  <b>Android スマートフォンを Windows と Linux の Web カメラとマイクに。</b><br>
  USB でも Wi-Fi でも、ボタン 1 つ。スマートフォンにアプリは不要、OBS も透かしもなし。<br>
  DroidCam、Iriun、iVCam の代わりに使える、無料のオープンソース アプリです。
</p>

<p align="center">
  <a href="../../README.md">English</a> ·
  <a href="README.ru.md">Русский</a> ·
  <a href="README.de.md">Deutsch</a> ·
  <a href="README.es.md">Español</a> ·
  <a href="README.fr.md">Français</a> ·
  <a href="README.pt-BR.md">Português</a> ·
  <a href="README.zh-CN.md">简体中文</a> ·
  <b>日本語</b>
</p>

<p align="center">
  <img src="https://github.com/user-attachments/assets/210a2276-381a-4d6c-aeb7-60f995049b4e" width="800" alt="Plugcam のデモ：カメラの起動、ズーム、クロップ、アスペクト比、スマートフォンのマイク">
</p>

<details>
<summary>30 fps のフルデモを見る（0:34）</summary>

https://github.com/user-attachments/assets/6d505b68-8ea7-4996-96c7-9bba302664ec

</details>

## Plugcam の特長

- **スマートフォンに何もインストールしません。** Plugcam は USB デバッグでスマートフォンとやり取りし、配信中だけ [scrcpy](https://github.com/Genymobile/scrcpy) のカメラ部分をスマートフォンで動かします。
- **USB でも Wi-Fi でも使えます。** QR コードか 6 桁のコードで一度ペア設定するか、ケーブル接続中のスマートフォンをワンクリックで Wi-Fi に切り替えます。その後はネットワーク上にあれば Plugcam が自動で接続し、別の端末へ勝手に切り替えずに選んだスマートフォンを待ち続けます。ネットワークが一瞬途切れても再接続し、その間アプリには最後の映像が表示されたままです。
- **Windows と Linux の本物の Web カメラ。** 「Plugcam Camera」は、アプリやブラウザで他のカメラと並んで表示されます。Windows では DirectShow（Zoom、Discord、Telegram Desktop、OBS、Chrome、Edge、Firefox、そして Google Meet などの Web 通話）、Linux では V4L2（`v4l2loopback`）として認識されます。
- **スマートフォンのマイクも。** スマートフォンのマイクを、カメラと一緒に、またはマイクだけで、USB または Wi-Fi 経由で送れます。カメラのみ（既定。音声の負荷なし）、カメラ + マイク、マイクのみから選べます。音声は Rust で処理し、ゲイン調整とソフト リミッター付き。スマートフォンにアプリは不要で、FFmpeg も使いません。Windows ではすでにある仮想ケーブル、またはオンデマンドでインストールする公式の VB-CABLE に音声を流し、Linux では PipeWire または PulseAudio 経由で `Plugcam Microphone` デバイスが現れ、`sudo` も DKMS も不要です。
- **きれいな映像。** 最大 4K（スマートフォンのカメラが撮影できる範囲で）・30 fps、対応機種なら 60 fps。H.264 のエンコードはスマートフォンのハードウェアが行い、デコードは Windows ではグラフィックスチップ、Linux では OpenH264 が行います。
- **必要な操作はそろっています。** 背面・前面カメラと各レンズの切り替え、1×/2×/5× のズーム、クロップと 16:9 / 4:3 / 1:1 / 9:16 の出力比率、ライト、縦置き用の回転、左右反転、明るさ・コントラスト・彩度・暖かさの調整。
- **ずっと無料。** 透かし、時間制限、アカウント、テレメトリはありません。Apache-2.0 ライセンス。
- **軽量。** Windows 版のダウンロードは 7.4 MB（Linux 向け `.deb` は 6.7 MB）。Windows ではタスクトレイ待機中のメモリ使用量は 7 MB、そのまま配信しても CPU 使用率は 1% 未満です。Windows 版のアップデートはワンクリックで自動的にインストールされます。
- **多言語対応。** 日本語を含む 13 言語。

## 他のアプリとの比較

多くの人が最初に試すアプリです（2026 年 9 月時点。マイクの行は 2026 年 12 月に確認）。無料プランはよく変わるため、各名前は開発元のページにリンクしています。

| | Plugcam | [DroidCam](https://droidcam.app/) | [Iriun](https://iriun.com/) | [iVCam](https://www.e2esoft.com/ivcam/) | [Camo](https://camo.com/pricing) | [Phone Link](https://support.microsoft.com/en-us/windows/apps/phonelink/use-your-mobile-device-s-camera) |
|---|---|---|---|---|---|---|
| スマートフォンのアプリ | **不要** | 必要 | 必要 | 必要 | 必要 | Link to Windows |
| 無料版の映像 | **最大 4K、30 または 60 fps** | 640×480、HD は透かし入り | 最大 4K、透かし入り | 透かし入り、試用期間後は 640×480 | 最大 720p | 720p |
| 広告 | **なし** | あり | あり | あり | なし | なし |
| 接続 | **USB、Wi-Fi** | USB、Wi-Fi | USB、Wi-Fi | USB、Wi-Fi | USB、Wi-Fi | Wi-Fi + Bluetooth |
| スマホのマイク | **はい（USB または Wi-Fi、広告・時間制限なし）** | はい | はい | はい（試用版の制限あり） | はい（音声コントロールは macOS のみ） | いいえ |
| オープンソース | **はい、Apache-2.0** | PC 版クライアントのみ | いいえ | いいえ | いいえ | いいえ |
| Windows 版のダウンロード | **7.4 MB** | 98 MB | 8.8 MB、.NET Desktop Runtime が必要 | 約 43 MB | 約 475 MB | Windows 11 に標準搭載 |

アプリなしで使える方法が、すでに手元にあるかもしれません。Android 14 以降のスマートフォンは、メーカーがそのモードを有効にしていれば単体で USB Web カメラとして使えます（Pixel は対応）。また、Plugcam のベースである [scrcpy](https://github.com/Genymobile/scrcpy) はカメラ映像をウィンドウに表示できます（Windows でそのウィンドウを Web カメラにするには OBS が必要です）。Plugcam はバージョン 0.4.0 から、スマートフォンのマイクも送れます。Windows ではまだ Media Foundation カメラがないため、Windows のカメラ アプリのような Microsoft Store アプリには表示されません。

### 他のオープンソース プロジェクト

この中で、スマートフォンに何もインストールせず、間に OBS も挟まずに Windows に Web カメラを追加できるのは Plugcam だけです。ほかのプロジェクトには、古い Android への対応、（BestCam では）Microsoft Store のアプリからも見えるカメラなど、Plugcam にない機能があります。2026 年 9 月に各プロジェクトの README で確認しました。Plugcam のベースである scrcpy はコマンドラインのツールで、Plugcam はそのカメラ機能をプレビューとコントロール付きのアプリにしています。

| | Plugcam | [VCamdroid](https://github.com/darusc/VCamdroid) | [Android Webcam Project](https://github.com/soubhagyajit/Android-Webcam-Project) | [BestCam](https://github.com/OneLimeStudio/BestCam)（アルファ版） | [scrcpy](https://github.com/Genymobile/scrcpy) |
|---|---|---|---|---|---|
| スマートフォンのアプリ | 不要 | 必要 | 必要 | 必要 | 不要 |
| 仮想 Web カメラ | 対応: Windows は DirectShow、Linux は v4l2loopback | 対応、DirectShow（Windows） | 対応（Windows） | 対応、Media Foundation（Windows 11 22H2 以降） | Windows では OBS などのウィンドウ キャプチャ ツール経由。Linux では Web カメラになる |
| 接続 | USB、Wi-Fi | USB、Wi-Fi | USB、Wi-Fi | USB | USB、Wi-Fi |
| Android | 12 以降（マイクのみは 11 以降） | 7.0 以降 | 8.0 以降 | 8.0 以降 | カメラは 12 以降 |
| PC 側 | プレビュー、各種コントロール、初期設定ガイド付きのアプリ | アプリ | アプリ | Python スクリプト（アプリは公開予定） | コマンドライン（ウィンドウには映像のみ） |
| インストール | Windows はインストーラーまたは zip（自動アップデート）、Linux は .deb または AppImage | zip を展開し、install.bat を管理者として実行 | インストーラー | zip（インストーラーなし） | zip または winget |
| ライセンス | Apache-2.0 | MIT | GPL-3.0 | GPL-2.0 | Apache-2.0 |

### PC に軽い

Plugcam は、小さな C++ 製の仮想カメラを備えたネイティブの Rust アプリです。ウィンドウは Windows に付属する WebView2 で描画するため（[Tauri](https://tauri.app) 経由）、Electron アプリのように Chromium を同梱していません。映像そのものは Web ページを通りません。デコード（Windows 標準の H.264 デコーダーで、グラフィックスチップ上で実行）、回転、拡大縮小、色の調整、カメラへのフレームの受け渡しはすべて Rust で行い、ウィンドウには開いている間だけ小さなプレビューを送ります。WebView はグラフィックスチップを使わずに描画するので、これほど単純なウィンドウでは約 80 MB の節約になります。タスクトレイに閉じると Plugcam は WebView を完全に終了するので、バックグラウンドで動くカメラの CPU 使用率は 1% 未満です。

Ryzen 7 8845HS 搭載の Windows 11 ノート PC で、Plugcam とそのすべての WebView2 プロセスを合計し、[`scripts/measure.ps1`](../../scripts/measure.ps1) で 1 分間の平均を測定しました。

| | メモリ | CPU |
|---|---|---|
| タスクトレイ | **7 MB** | 0% |
| ウィンドウ表示中、カメラはオフ | 83 MB | 0% |
| 1080p30 で配信中、タスクトレイ | 99 MB | **0.6%** |
| 1080p30 で配信中、ウィンドウ表示・プレビューあり | 204 MB | 4.4% |

メモリは「タスク マネージャー」の「メモリ」列に表示される値（プライベート ワーキング セット）なので、そこで他のアプリと比べられます。CPU は 8 コア CPU の全 16 スレッドに対する割合で、これもタスク マネージャーと同じです。配信は OnePlus 11R で 1080p・30 fps で測定しました。映像のデコードは CPU 内蔵の Radeon 780M が行います。そのビデオメモリは通常の RAM なので、デコーダーのフレームバッファーもメモリの列に含まれます。

Plugcam がスマートフォンとの通信に使う adb がさらに約 2 MB 使いますが、これは他に実行している Android ツールと共有されます。

## 使い方

### Windows

1. **インストール。** [最新リリース](https://github.com/Qwinty/plugcam/releases/latest)から `Plugcam_x.y.z_x64-setup.exe` をダウンロードして実行します。カメラを登録するため、Windows が一度だけ管理者権限を求めます。インストール後、Plugcam はスタート メニューに表示されます。インストールしたくない場合は、`Plugcam_x.y.z_x64-portable.zip` を好きな場所に展開して `Plugcam.exe` を実行してください。初回起動時に、カメラを追加するため一度だけ管理者権限を求めます。
2. **スマートフォンで USB デバッグをオン**にします。*設定 → デバイス情報* で *ビルド番号* を 7 回タップし、*設定 → システム → 開発者向けオプション → USB デバッグ* をオンにします。Plugcam の初期設定ガイドが順に案内します。
3. **スマートフォンを接続**し、スマートフォンで *許可* をタップしてから **カメラをオン** を押します。ビデオ通話アプリで **Plugcam Camera** を選びます。
4. **ケーブルなしで使いたい場合**は、サイドパネルの *スマートフォンと Wi-Fi* を開き、QR コードかペア設定コード（*開発者向けオプション → ワイヤレス デバッグ*）でスマートフォンをペア設定します。ケーブルでつないでいるうちに *ケーブルから* を押す方法もあります。スマートフォンと PC は同じネットワークに接続している必要があります。
5. **スマートフォンのマイクも使うには（任意）** カメラ ボタンの隣のマイク ボタンを押し（トレイからも切り替えられます）、カメラ + マイクまたはマイクのみを選びます。Plugcam は、すでにある仮想ケーブル（VB-CABLE、Voicemeeter、Steam Streaming Microphone）を使うか、VB-Audio の Authenticode 署名を確認したうえで、公式の VB-CABLE（1.3 MB）をワンクリックでインストールできます。Windows の既定のスピーカーとマイクはそのまま保たれますが、Windows から再起動を求められることが一度あります。ビデオ通話アプリでは、ケーブルの出力（**CABLE Output** など）をマイクに選びます。

インストーラーはまだコード署名されていないため、SmartScreen が「Windows によって PC が保護されました」と表示することがあります。*詳細情報 → 実行* をクリックするか、リリースに添付された `SHA256SUMS`（または `.sha256`）でファイルを確認してください。

### Linux

1. **インストール。** [最新リリース](https://github.com/Qwinty/plugcam/releases/latest)から x86-64 用パッケージを選びます。
   - **`.deb`（6.7 MB）** は Debian、Ubuntu および派生ディストリビューション向けの軽量パッケージです。`sudo apt install ./Plugcam_x.y.z_amd64.deb` を実行すると、`adb` と udev ルールも含めてインストールされます。
   - **`.AppImage`（81.6 MB）** は他のディストリビューション向けに WebKitGTK を同梱しています。`chmod +x Plugcam_*.AppImage` を実行してから開いてください。`adb` は別途インストールします（`sudo apt install adb`、`sudo dnf install android-tools`、`sudo pacman -S android-tools`）。
2. **仮想カメラ ドライバーをインストール**します（`v4l2loopback`）。`sudo apt install v4l2loopback-dkms`（Arch は Extra の `v4l2loopback-dkms` と対応するカーネル ヘッダー、例: `linux-headers`。Fedora は RPM Fusion の `v4l2loopback`）。仮想カメラがまだ読み込まれていない場合、Plugcam に **仮想カメラをセットアップ** カードが表示されるので **カメラを追加** をクリックしてパスワードを入力します。モジュールがまだ読み込まれていない場合は、手動で `sudo modprobe v4l2loopback devices=1 card_label="Plugcam Camera" exclusive_caps=1` を実行して読み込むこともできます。`OBS Virtual Camera` などの既存仮想デバイス付きで `v4l2loopback` がすでに読み込まれている場合、Plugcam はモジュールをアンロードせず、設定カードを非表示にして、デバイスが空いていれば再利用します（OBS が仮想カメラへ出力中の場合は、先に OBS 側の仮想カメラ出力を止めてください）。
3. **USB デバッグをオン**にして **カメラをオン** にします（上記の Windows の手順 2・3 と同じです）。ビデオ通話アプリで **Plugcam Camera**（既存仮想カメラを再利用している場合は **OBS Virtual Camera** などその名前）を選びます。Wi-Fi ペア設定も同じ手順です。
4. **スマートフォンのマイクも使うには（任意）** カメラ ボタンの隣のマイク ボタンを押します。インストールは不要です。Plugcam が PipeWire（なければ PulseAudio）経由で、ユーザー空間に **Plugcam Microphone** デバイスを作り、`sudo` も DKMS も使いません。ビデオ通話アプリでこれをマイクに選びます。

Linux での補足事項（Secure Boot/MOK、`video` グループ、GNOME のトレイ アイコン、AppImage の削除）は[英語の README](../../README.md#linux) をご覧ください。Linux ではアップデートが自動でインストールされず、*更新* を押すとアップデート ダイアログが開き、その中の *ダウンロード* から GitHub のリリース ページを開けます。

- Plugcam のウィンドウが真っ白になったり表示されなかったりする場合（特に NVIDIA と Wayland の組み合わせ）、`WEBKIT_DISABLE_DMABUF_RENDERER=1` を設定して起動してみてください。

**Windows 版のアップデートは自動で届きます。** Plugcam は 1 日 1 回新しいバージョンを確認し、見つかると *更新* ボタンが表示されます。クリック 1 回でダウンロード、署名の確認、インストール、Plugcam の再起動まで行い、再起動後に変更点を表示します。インストール版もポータブル版も同じ方法でアップデートされ、毎日の確認は設定でオフにできます。

## スクリーンショット

<table>
  <tr>
    <td><img src="../screenshots/main-dark-ja.png" alt=""></td>
    <td><img src="../screenshots/settings-ja.png" alt=""></td>
  </tr>
  <tr>
    <td align="center">Windows に合わせたダークテーマ</td>
    <td align="center">設定</td>
  </tr>
  <tr>
    <td><img src="../screenshots/wizard-ja.png" alt=""></td>
    <td><img src="../screenshots/settings-dark-ja.png" alt=""></td>
  </tr>
  <tr>
    <td align="center">初期設定ガイド</td>
    <td align="center">設定（ダークテーマ）</td>
  </tr>
</table>

## 動作環境

- Windows 10 または 11（64 ビット、x86-64）、あるいは 64 ビット x86-64 Linux（Ubuntu、Debian、Fedora、Arch など、`v4l2loopback` と `adb` が必要）。スマートフォンのマイクを使う場合は PipeWire または PulseAudio が必要です。
- カメラには Android 12 以降（マイクのみのモードは Android 11 以降）のスマートフォンと、データ通信ができる USB ケーブル、または PC と同じ Wi-Fi ネットワーク。
- Windows ではスマートフォンの USB ドライバは通常 Windows Update で入ります。スマートフォンが見つからない場合は、[Google USB ドライバ](https://developer.android.com/studio/run/win-usb) かメーカーのドライバをインストールしてください。

## よくある質問

### スマホにアプリを入れずに Android を Windows や Linux の Web カメラにできますか？

はい、それが Plugcam の役割です。配信中だけ USB デバッグでスマートフォン上に scrcpy のカメラ部分を起動し、配信を止めると削除します。APK はインストールせず、root 化も不要で、必要なのは Android 12 以降だけです。Android 14 以降のスマートフォンには、メーカーが有効にしていれば USB Web カメラ モードが標準で備わっていることもあります（Pixel は対応）。

### DroidCam、Iriun、iVCam の代わりになる無料のオープンソース アプリはありますか？

Plugcam がその 1 つです。Apache-2.0 のオープンソースで、最大 4K・30 fps（対応機種なら 60 fps）の映像を USB でも Wi-Fi でも、透かし、広告、時間制限、アカウントなしで使えます。バージョン 0.4.0 からは、スマートフォンのマイクも送れます。詳しくは[他のアプリとの比較](#他のアプリとの比較)をご覧ください。

### Plugcam Camera はどのアプリで使えますか？

Windows では、DirectShow カメラを使うデスクトップ アプリとブラウザで使えます。Zoom、Discord、Telegram Desktop、OBS、Chrome、Edge、Firefox が対象で、Google Meet などのブラウザ通話でも使えます。Microsoft Store のアプリ（Windows のカメラ アプリなど）からはまだ見えません。これらのアプリ向けの Media Foundation カメラを予定しています。Microsoft Teams での動作はまだ確認していません。Linux では Plugcam Camera は V4L2 デバイス（`v4l2loopback`）なので、V4L2 カメラを読み取るアプリから見えます。

### OBS は必要ですか？

いいえ。Plugcam は独自のカメラを登録するので、デスクトップのビデオ アプリから直接見えます。Windows で scrcpy だけを使う場合は、そのウィンドウを OBS でキャプチャし、OBS の仮想カメラを起動する必要があります。

### Plugcam は Wi-Fi でも使えますか？

はい、バージョン 0.2.0 から使えます。*スマートフォンと Wi-Fi* を開き、*開発者向けオプション → ワイヤレス デバッグ* に表示される QR コードか 6 桁のコードで一度ペア設定するか、*ケーブルから* を押してケーブル接続中のスマートフォンを Wi-Fi に切り替えます。ペア設定済みのスマートフォンは、ネットワーク上に現れると自動で接続されます。Wi-Fi 経由でも映像の遅れは約 0.5 秒を超えません。Plugcam は遅延をためずに最新の映像まで一気に進め、ネットワークが追いつかないときはビットレートを下げます。

### Plugcam で音声も送れますか？

はい、スマートフォンのマイクをバージョン 0.4.0 から送れます。カメラ ボタンの隣のマイク ボタンを押すか、トレイから切り替えると、カメラのみ（既定）、カメラとマイク、マイクのみのいずれかを USB または Wi-Fi 経由で送れます。既定ではオフで、オフの間は音声処理の負荷はありません。Windows では音声が仮想ケーブルに流れます。Plugcam はすでにあるケーブルを探すか、必要に応じて公式の VB-CABLE（1.3 MB）をインストールし、アプリ側ではそのケーブルの出力をマイクとして選びます（VB-CABLE の場合は `CABLE Output`）。Linux では PipeWire または PulseAudio 経由で `Plugcam Microphone` デバイスを追加し、`sudo` は不要です。送るのはスマートフォンのマイクだけで、スマートフォンが再生する音は送りません。マイクのみのモードは Android 11 以降で動作します（カメラは Android 12 以降が必要です）。

### Plugcam は iPhone や Mac でも使えますか？

いいえ、Plugcam には Android スマートフォンと、Windows または Linux の PC が必要です。Mac と iPhone の組み合わせなら、連係カメラが標準で使えます。

### Plugcam は Linux でも使えますか？

はい、バージョン 0.3.0 から、64 ビット x86-64 Linux で `.deb` パッケージまたは AppImage として使えます（[使い方](#linux)を参照）。仮想カメラには `v4l2loopback` を使い、Plugcam はワンクリックで読み込めます。OBS 仮想カメラなど、すでにある設定には手を加えません。映像のデコードは OpenH264 を使って CPU で行います。Linux ではアップデートが自動でインストールされず、*更新* を押すとアップデート ダイアログが開き、その中の *ダウンロード* から GitHub のリリース ページを開けます。

### Plugcam に対応している Android スマホは？

カメラを使うには Android 12 以降が必要です（scrcpy がカメラを取り込めるのは Android 12 から）。マイクのみのモードは Android 11 以降で動作します。OnePlus 11R（Android 15）と Chrome で開発・テストしましたが、他のスマートフォンでも同じように動くはずです。スマートフォンによっては、他社アプリには映像を出さないレンズも一覧に含めます。Plugcam はそれを検出してそのレンズを隠し、メインカメラに切り替えます。お使いのスマートフォンやアプリで動かない場合は、機種名とアプリ名を添えて [issue を作成](https://github.com/Qwinty/plugcam/issues)してください。Plugcam の **設定 → 診断 → レポートを保存** で、添付用のファイルを作れます。

### Plugcam は安全ですか？

はい。Plugcam にサーバーもテレメトリーもなく、映像と音声はスマートフォンから PC へだけ送られます。インターネットに接続するのは、GitHub で更新を確認するとき（オフにできます）と、ご自身で操作したときに VB-Audio から VB-CABLE をダウンロードするときだけです。Plugcam はまだコード署名されていないため、Windows が「Windows によって PC が保護されました」と表示することがあります。その場合は **詳細情報 → 実行** をクリックしてください。コードは [GitHub](https://github.com/Qwinty/plugcam) で公開されており、ダウンロードの確認方法は[セキュリティポリシー](../../SECURITY.md)に書かれています。

仕組み、ソースからのビルド、ライセンスについては[英語の README](../../README.md) をご覧ください。

## プライバシー

Plugcam にはサーバーがなく、どこにも何も送信しません。映像はケーブルまたはローカルネットワーク経由でスマートフォンから PC に届き、PC の中だけにとどまります。インターネットから取得するのは、1 日 1 回のアップデート確認用の GitHub リリース一覧（設定でオフにできます）と、Windows でユーザーがインストールを求めた場合のみ VB-Audio の公式 VB-CABLE ドライバー パッケージだけです。設定は Windows では `%APPDATA%\io.github.plugcam` の JSON ファイル（ポータブル版では `data` フォルダー）、Linux ではユーザー設定フォルダー（通常は `~/.config/io.github.plugcam`）に保存されます。

ライセンス: [Apache-2.0](../../LICENSE)。サードパーティ製コンポーネント: [THIRD_PARTY_NOTICES.md](../../THIRD_PARTY_NOTICES.md)。
