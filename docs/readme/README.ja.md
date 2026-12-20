<p align="center">
  <img src="../../src-tauri/icons/128x128@2x.png" width="112" height="112" alt="Plugcam ロゴ">
</p>

<h1 align="center">Plugcam</h1>

<p align="center">
  <b>GUI デスクトップアプリ：Android スマートフォンを Windows と Linux の Web カメラとマイクに。</b><br>
  USB でも Wi-Fi でも、ボタン 1 つ。スマートフォンにアプリ不要、コマンドライン不要、OBS も透かしもなし。<br>
  DroidCam、Iriun、iVCam、WO Mic の代わりに使える、無料のオープンソース アプリです。
</p>

<p align="center">
  <a href="https://github.com/Qwinty/plugcam/releases/latest"><img src="https://img.shields.io/github/v/release/Qwinty/plugcam?include_prereleases&label=download&color=0a64c2" alt="ダウンロード"></a>
  <a href="https://qwinty.github.io/plugcam/ja/"><img src="https://img.shields.io/badge/website-qwinty.github.io-0a64c2" alt="公式サイト"></a>
  <img src="https://img.shields.io/badge/Windows-10%20%7C%2011-0a64c2" alt="Windows 10 / 11">
  <img src="https://img.shields.io/badge/Linux-x86--64-0a64c2" alt="Linux, x86-64">
  <img src="https://img.shields.io/badge/Android-12%2B%20(mic%2011%2B)-3ddc84" alt="Android 12+（マイク 11+）">
  <a href="../../LICENSE"><img src="https://img.shields.io/github/license/Qwinty/plugcam?color=555" alt="ライセンス: Apache-2.0"></a>
</p>

<p align="center">
  <a href="#使い方">使い方</a> ·
  <a href="#ドキュメント">ドキュメント</a> ·
  <a href="#他のアプリとの比較">比較</a> ·
  <a href="#トラブルシューティング">トラブル対処</a> ·
  <a href="../../README.md#build-from-source">ビルドと開発</a>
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

<table>
  <tr><td><b>スマホにアプリ不要</b></td><td>APK も root も不要。USB デバッグ経由で配信中だけ <a href="https://github.com/Genymobile/scrcpy">scrcpy</a> のカメラ サーバーを動かし、停止すると自動削除します。</td></tr>
  <tr><td><b>USB または Wi-Fi</b></td><td>QR コードや 6 桁コードで一度ペア設定するか、<i>ケーブルから</i> を 1 クリックして Wi-Fi へ切り替え。ペア済みの端末は自動接続して固定され、遅延を約 0.5 秒以内に抑え（必要に応じてビットレート調整）、瞬断時も最後の映像を保ったまま再接続します。</td></tr>
  <tr><td><b>本物の仮想 Web カメラ</b></td><td>Windows では DirectShow（Zoom、Discord、Telegram Desktop、OBS、Chrome、Edge、Firefox、Google Meet）および任意の <b>Windows 11 Media Foundation</b> モード（Windows カメラ、新しい Microsoft Teams、Store アプリ）、Linux では V4L2（<code>v4l2loopback</code>）として <b>Plugcam Camera</b> を登録します。</td></tr>
  <tr><td><b>スマホのマイクにも対応</b></td><td>カメラのみ（既定・音声負荷ゼロ）、カメラ + マイク、マイクのみを USB/Wi-Fi で送信。Rust でゲインとソフト リミッターを処理し、Windows は既存仮想ケーブルまたは 1 クリック VB-CABLE、Linux は PipeWire/PulseAudio（<code>sudo</code> 不要）で動作します。</td></tr>
  <tr><td><b>最大 4K・豊富なコントロール</b></td><td>スマホのカメラが対応していれば最大 4K・30 fps（対応機種は 60 fps）。Windows は GPU の H.264（対応 Windows PC では任意で H.265/HEVC）、Linux は OpenH264。無地画面でのビデオ一時停止、レンズ切替、1×/2×/5× ズーム、クロップ、16:9 / 4:3 / 1:1 / 9:16、回転、左右反転、ライト、色調整に対応。</td></tr>
  <tr><td><b>軽量・ずっと無料</b></td><td>Windows インストーラー 6.6 MB（Linux <code>.deb</code> 4.4 MB、Fedora <code>.rpm</code> 5.8 MB）。Windows ではトレイ待機 5 MB RAM・トレイ配信 CPU 1% 未満、さらにアプリがカメラを開いたときだけ配信するオンデマンド機能も選択可能。Apache-2.0、広告・アカウント・テレメトリなし、13 言語対応。</td></tr>
</table>

---

## 使い方

### Windows

1. **インストール。** [最新リリース](https://github.com/Qwinty/plugcam/releases/latest)から `Plugcam_x.y.z_x64-setup.exe` をダウンロードして実行します（カメラ登録のため一度だけ管理者権限を求めます）。ポータブル版は `Plugcam_x.y.z_x64-portable.zip` を展開して `Plugcam.exe` を実行（初回起動時に同じく一度だけ管理者権限を求めます）。
2. **USB デバッグを有効化：** *設定 → デバイス情報* で *ビルド番号* を 7 回タップし、*設定 → システム → 開発者向けオプション → USB デバッグ* をオンにします。Plugcam のメーカー別初期設定ガイドが Samsung、Xiaomi/Redmi/POCO、Google Pixel、OnePlus/OPPO/Realme それぞれの手順を案内します。
3. **接続して開始。** スマホをつなぎ、スマホ側で *許可* をタップして **カメラをオン** を押します。ビデオ通話アプリで **Plugcam Camera** を選びます。Windows 11（`Program Files` にインストール済み）で Windows カメラ、新しい Microsoft Teams、Microsoft Store アプリでも使いたい場合は、*設定 → ビデオ → Windows 11 カメラ* をオンにします（UAC 確認が 1 回表示されます）。
4. **任意 — Wi-Fi。** サイドパネルの *スマートフォンと Wi-Fi* を開き、QR コードまたは 6 桁コード（*開発者向けオプション → ワイヤレス デバッグ*）でペア設定するか、ケーブル接続中に *ケーブルから* を押します。スマホと PC は同じネットワークに接続してください。
5. **任意 — スマホのマイク。** カメラ隣のマイク ボタン（またはトレイ）からカメラ + マイクまたはマイクのみを選びます。既存の仮想ケーブル（VB-CABLE、Voicemeeter、Steam Streaming Microphone）を使うか、VB-Audio の Authenticode 署名を検証したうえで公式 VB-CABLE（1.3 MB）をワンクリック導入でき、Windows の既定オーディオ機器は変わりません（一度だけ再起動を求められる場合があります）。通話アプリで **CABLE Output** などのケーブル出力をマイクに選びます。詳しくは [Android マイク ガイド](https://qwinty.github.io/plugcam/android-microphone/) をご覧ください。

**SmartScreen と更新：** Windows 版は未署名のため SmartScreen が「Windows によって PC が保護されました」と表示することがあります。*詳細情報 → 実行* をクリックするか、[SECURITY.md](../../SECURITY.md) に沿って `SHA256SUMS` を検証してください。Plugcam は 1 日 1 回 GitHub で更新を確認します（設定でオフ可）。*更新* を押すとダウンロード、署名確認、インストール、再起動まで自動で行います（インストール版・ポータブル版共通）。

### Linux

1. **インストール。** [最新リリース](https://github.com/Qwinty/plugcam/releases/latest)から x86-64 パッケージを選びます：
   - **`.deb`（4.4 MB）** Debian/Ubuntu 系向け：`sudo apt install ./Plugcam_x.y.z_amd64.deb`（`adb` と udev ルールを含む）。
   - **`.rpm`（5.8 MB）** Fedora 向け：`sudo dnf install ./Plugcam-x.y.z-1.x86_64.rpm`（`android-tools` と udev ルールを自動導入）。
   - **`.AppImage`（80.8 MB）** 他ディストリビューション向けに WebKitGTK を同梱：`chmod +x Plugcam_*.AppImage` して起動。`adb` は別途導入してください（`sudo apt install adb`、`sudo dnf install android-tools`、`sudo pacman -S android-tools`）。
2. **`v4l2loopback` を導入：** `sudo apt install v4l2loopback-dkms`（Arch は Extra の `v4l2loopback-dkms` と `linux-headers` 等のカーネルヘッダー、Fedora は RPM Fusion の `v4l2loopback`）。仮想カメラ未読み込み時は **仮想カメラをセットアップ → カメラを追加** が表示されます。手動読み込みは `sudo modprobe v4l2loopback devices=1 card_label="Plugcam Camera" exclusive_caps=1`。既に `v4l2loopback` が読み込み済み（例：`OBS Virtual Camera`）ならそのまま維持し、空き次第再利用します。
3. **接続して開始。** USB デバッグ（*開発者向けオプション → USB デバッグ*）をオンにしてスマホをつなぎ、*許可* をタップして **カメラをオン** を押します。ビデオ通話アプリで **Plugcam Camera**（または再利用されたカメラ名）を選びます。Wi-Fi も Windows と同様です。
4. **任意 — スマホのマイク。** カメラ隣のマイク ボタンを押します。追加インストール不要で、PipeWire（または PulseAudio）経由のユーザー空間に **Plugcam Microphone** を作成します（`sudo`・DKMS 不要）。

Linux では更新は通知のみで、*更新 → ダウンロード* から GitHub リリース ページを開きます（新しい `.deb`/`.rpm` のインストールや AppImage の差し替えは手動で行います）。Linux 版は新しく、Windows 版よりテスト期間が短めです。手順の詳細：[Linux setup guide](https://qwinty.github.io/plugcam/linux/)。Secure Boot/MOK、`video` グループ、GNOME トレイ、AppImage 削除の補足は[英語の README](../../README.md#linux) にあります。

---

## ドキュメント

| リソース | 読むタイミング |
|---|---|
| [Plugcam 公式サイト](https://qwinty.github.io/plugcam/ja/) | 日本語（ほか 10 言語）での機能紹介と FAQ 全体を見たいとき。 |
| [Android マイク ガイド](https://qwinty.github.io/plugcam/android-microphone/) | Windows（VB-CABLE）・Linux（PipeWire/PulseAudio）での音声設定や WO Mic / AudioRelay との比較（英語）。 |
| [Linux セットアップ ガイド](https://qwinty.github.io/plugcam/linux/) | `.deb`・`.rpm` と AppImage の選び方、`v4l2loopback`、Secure Boot/MOK、Wayland、権限設定（英語）。 |
| [SECURITY.md](../../SECURITY.md) | `SHA256SUMS` の検証、通信内容、脆弱性の報告手順。 |
| [英語の README](../../README.md#build-from-source) / [AGENTS.md](../../AGENTS.md) | 仕組み、ソースからのビルド、モジュール構成、コントリビュート手順（[CONTRIBUTING.md](../../CONTRIBUTING.md)）。 |

---

## スクリーンショット

<table>
  <tr>
    <td><img src="../screenshots/main-dark-ja.png" alt="ダークテーマの Plugcam メインウィンドウ"></td>
    <td><img src="../screenshots/settings-ja.png" alt="ライトテーマの Plugcam 設定画面"></td>
  </tr>
  <tr>
    <td align="center">ダークテーマはシステムに連動</td>
    <td align="center">設定</td>
  </tr>
  <tr>
    <td><img src="../screenshots/wizard-ja.png" alt="USB デバッグ設定を案内する初期設定ガイド"></td>
    <td><img src="../screenshots/settings-dark-ja.png" alt="ダークテーマの Plugcam 設定画面"></td>
  </tr>
  <tr>
    <td align="center">初期設定ガイド</td>
    <td align="center">設定（ダークテーマ）</td>
  </tr>
</table>

---

## 動作環境と設定ファイル

- **PC：** Windows 10/11（64 ビット x86-64）または 64 ビット x86-64 Linux（Ubuntu、Debian、Fedora、Arch など、`v4l2loopback`・`adb` およびマイク用の PipeWire/PulseAudio）。
- **スマホ：** カメラは Android 12+（マイクのみは Android 11+）、データ通信対応 USB ケーブルまたは PC と同じ Wi-Fi ネットワーク。
- **UI 言語（13 言語）：** English, Deutsch, Español, Français, Italiano, Polski, Português, Türkçe, Українська, Русский, 日本語, 한국어, 简体中文。
- **設定ファイル：** Windows は `%APPDATA%\io.github.plugcam\settings.json`（ポータブル版は `Plugcam.exe` と同じ場所の `data\settings.json`）、Linux は `$XDG_CONFIG_HOME/io.github.plugcam/settings.json`（通常 `~/.config/io.github.plugcam/settings.json`）。

---

## トラブルシューティング

| 症状 | 対処法 |
|---|---|
| **スマホが認識されない** | Windows では通常 Windows Update で USB ドライバが入ります。認識されない場合は [Google USB ドライバ](https://developer.android.com/studio/run/win-usb) かメーカー製ドライバを導入してください。Linux では `adb` が入っているか確認してください（`.deb` には `adb` と udev ルールを同梱。AppImage 版は別途 `adb` を導入 — [Linux ガイド](https://qwinty.github.io/plugcam/linux/)参照）。 |
| **「Windows によって PC が保護されました」（SmartScreen）** | 未署名ビルドのため表示されます。*詳細情報 → 実行* を選ぶか、[SECURITY.md](../../SECURITY.md) に沿って `SHA256SUMS` を確認してください。 |
| **Linux で OBS Virtual Camera と競合する** | 先に OBS 側の仮想カメラ出力を止めてください。Plugcam は `v4l2loopback` をそのまま維持し、空き次第デバイスを再利用します。 |
| **Linux でウィンドウが真っ白になる（NVIDIA / Wayland）** | `WEBKIT_DISABLE_DMABUF_RENDERER=1` を付けて起動してください。 |
| **特定レンズが映らない・アプリで動かない** | 他社アプリに非公開のレンズは Plugcam が自動で隠してメインカメラへ切り替えます。その他の不具合は **設定 → 診断 → レポートを保存** でレポートを作成し（シリアル番号とユーザー フォルダーは自動マスク）、[issue](https://github.com/Qwinty/plugcam/issues/new/choose) に添付してください。 |

---

## 他のアプリとの比較

よく最初に試される商用アプリ（2026 年 9 月時点、マイク行は 2026 年 12 月確認）。無料枠は変わりやすいため、各アプリ名は公式サイトへリンクしています。

| | Plugcam | [DroidCam](https://droidcam.app/) | [Iriun](https://iriun.com/) | [iVCam](https://www.e2esoft.com/ivcam/) | [Camo](https://camo.com/pricing) | [Phone Link](https://support.microsoft.com/en-us/windows/apps/phonelink/use-your-mobile-device-s-camera) |
|---|---|---|---|---|---|---|
| スマホのアプリ | **不要** | 必要 | 必要 | 必要 | 必要 | Link to Windows |
| 無料版の映像 | **最大 4K・30/60 fps** | 640×480、HD は透かし | 最大 4K、透かし入り | 透かし、試用後 640×480 | 最大 720p | 720p |
| 広告 | **なし** | あり | あり | あり | なし | なし |
| 接続 | **USB、Wi-Fi** | USB、Wi-Fi | USB、Wi-Fi | USB、Wi-Fi | USB、Wi-Fi | Wi-Fi + Bluetooth |
| スマホのマイク | **はい（USB/Wi-Fi、広告・制限なし）** | はい | はい | はい（試用制限あり） | はい（音声調整は macOS のみ） | いいえ |
| オープンソース | **はい、Apache-2.0** | PC クライアントのみ | いいえ | いいえ | いいえ | いいえ |
| Windows ダウンロード | **6.6 MB** | 98 MB | 8.8 MB（.NET Desktop Runtime 要） | 約 43 MB | 約 475 MB | Windows 11 に標準搭載 |

すでに手元にあるかもしれないアプリ不要の方法：Android 14+ ではメーカーが有効にしていれば単体 USB Web カメラ モードが使えます（Pixel は対応）。また [scrcpy](https://github.com/Genymobile/scrcpy) はカメラ映像をウィンドウ表示できます（Windows で Web カメラ化するには OBS が必要）。

<details>
<summary>ほかのオープンソースプロジェクトとの比較（Telescope、Owlmic、VCamdroid、Android Webcam Project、BestCam、scrcpy）</summary>

2026 年 12 月時点の各プロジェクトの README で確認。他のプロジェクトは古い Android バージョン、Google Play 配布、音声エフェクトなどを備えています。Plugcam はスマホにアプリを入れず OBS も不要な、Windows・Linux 向けのシンプルで軽量な GUI に特化しています。

| | Plugcam | [Telescope](https://github.com/LunarKittyy/Telescope) | [Owlmic](https://github.com/diveshpatil9104/owlmic) | [VCamdroid](https://github.com/darusc/VCamdroid) | [Android Webcam Project](https://github.com/soubhagyajit/Android-Webcam-Project) | [BestCam](https://github.com/OneLimeStudio/BestCam)（アルファ） | [scrcpy](https://github.com/Genymobile/scrcpy) |
|---|---|---|---|---|---|---|---|
| スマホ側アプリ | **不要** | APK（またはブラウザカメラ） | APK | APK | アプリ（Google Play） | APK | 不要 |
| 仮想 Web カメラ | DirectShow（Win）+ 任意 MF（Win 11）、v4l2loopback（Linux） | MF（Win 11）、DirectShow（Win 10）、v4l2loopback（Linux） | MF（Win 11）、DirectShow（Win 10）、v4l2loopback（Linux） | DirectShow（Windows） | DirectShow（Windows） | Media Foundation（Win 11 22H2+） | Windows は OBS 経由、Linux は v4l2loopback |
| スマホのマイク | **対応**（VB-CABLE / PipeWire） | 対応 | 対応（WASAPI / PipeWire、RNNoise） | 非対応 | 非対応 | 非対応 | PC へ音声出力（マイク用途は仮想ケーブルが必要） |
| 接続方法 | USB、Wi-Fi | USB、Wi-Fi | USB、Wi-Fi、Bluetooth（音声・Windows のみ） | USB、Wi-Fi | USB、Wi-Fi | USB | USB、Wi-Fi |
| Android | 12+（マイクのみ 11+） | 8.0+（ブラウザで iPhone も可） | 8.0+ | 7.0+ | 8.0+ | 8.0+ | カメラは 12+ |
| PC 側 | **シンプルなワンボタン GUI**（プレビュー・調整・初回ガイド付き、Win + Linux） | 多機能 GUI（Pro 設定・プラグイン対応、Win + Linux） | Windows は GUI、Linux は CLI とダイアログ | 基本的な Windows GUI | Windows GUI | Windows トレイアプリ（アルファ） | CLI（映像のみのウィンドウ） |
| インストール | Win インストーラー/zip（自動更新）、Linux `.deb`/`.rpm`/AppImage | Win インストーラー/zip、Linux AppImage/tar.gz | Win インストーラー、Linux `.deb`/`.rpm`/AppImage | zip + 管理者で `install.bat` | Windows インストーラー | zip（インストーラーなし） | zip または winget |
| ライセンス | Apache-2.0 | AGPL-3.0 | MIT | MIT | GPL-3.0 | GPL-2.0 | Apache-2.0 |

</details>

### パフォーマンス

Plugcam は小型 C++ 仮想カメラとシステム標準 WebView2（[Tauri](https://tauri.app)、Chromium 同梱なし）を使うネイティブ Rust アプリです。デコード、クロップ、色調整、カメラ出力はすべて Rust 側で行い、トレイへ閉じると WebView2 を完全終了します。

Windows 11（Ryzen 7 8845HS / Radeon 780M、OnePlus 11R・1080p30）で Plugcam とすべての WebView2 プロセスを合計し、[`scripts/measure.ps1`](../../scripts/measure.ps1) で 1 分平均を測定（タスク マネージャーと同じプライベート ワーキング セットと全 16 スレッド比。共有 `adb` が別途約 2 MB）：

| 状態 | メモリ | CPU |
|---|---|---|
| タスクトレイ | **5 MB** | 0% |
| ウィンドウ表示中、カメラオフ | 80 MB | 0% |
| 1080p30 配信中、タスクトレイ | 75 MB | **0.4%** |
| 1080p30 配信中、ウィンドウ表示・プレビューあり | 199 MB | 3.4% |

---

## よくある質問

### スマホにアプリを入れずに Android を Windows や Linux の Web カメラにできますか？

はい。Plugcam は配信中だけ USB デバッグ経由で `scrcpy` のカメラ サーバーを動かし、停止時に削除します。APK のインストールも root 化も不要で、Android 12+ があれば動作します（Android 14+ の Pixel などでは標準 USB Web カメラ モードもあります）。詳しくは[使い方](#使い方)をご覧ください。

### DroidCam、Iriun、iVCam の代わりになる無料のオープンソース アプリはありますか？

はい。Plugcam は Apache-2.0 のオープンソースで、最大 4K・30 fps（対応機種は 60 fps）の映像とスマホのマイクを USB または Wi-Fi で、透かし・広告・時間制限・アカウントなしで使えます。詳しくは[他のアプリとの比較](#他のアプリとの比較)をご覧ください。

### Android スマホを PC のマイクとして使えますか？

はい。カメラと同時、またはマイクのみ（マイクのみは Android 11+）を USB/Wi-Fi で送信できます。Windows では既存仮想ケーブルまたは公式 VB-CABLE（1.3 MB、アプリ側で **CABLE Output** を選択）を使い、Linux では `sudo` 不要で PipeWire/PulseAudio に **Plugcam Microphone** を作成します。送るのはスマホのマイクのみで、端末の再生音は送りません。詳しくは [Android マイク ガイド](https://qwinty.github.io/plugcam/android-microphone/) をご覧ください。

### Plugcam Camera はどのアプリで使えますか？

Windows では DirectShow が標準で Zoom、Discord、Telegram Desktop、OBS、Chrome、Edge、Firefox、Google Meet などの Web 通話で使えます。`Program Files` にインストールした Windows 11 では、**設定 → ビデオ → Windows 11 カメラ**（UAC 確認 1 回）をオンにすると、Windows Media Foundation 経由で Windows カメラ、Windows 設定のプレビュー、新しい Microsoft Teams、その他の Microsoft Store アプリからも **Plugcam Camera** が見えます。Linux では V4L2（`v4l2loopback`）対応アプリから見えます。

### OBS は必要ですか？

いいえ。Plugcam は独自の仮想カメラを直接登録するため、OBS でウィンドウをキャプチャせずに **Plugcam Camera** を利用できます。

### Plugcam は iPhone や macOS でも使えますか？

いいえ。Plugcam は Android スマホと Windows/Linux PC 向けです。Mac と iPhone なら標準の連係カメラが使えます。

### どの Android スマホに対応していますか？

カメラには Android 12+（scrcpy の要件）、マイクのみモードは Android 11+ が必要です。主に OnePlus 11R（Android 15）と Chrome で開発・テストしており、他の Android 12+ 端末でも同様に動作するはずです。不具合があれば [Issues](https://github.com/Qwinty/plugcam/issues/new/choose) へご報告ください。

### Plugcam は scrcpy の GUI 版ですか？

Plugcam は、ライブプレビュー、カメラ・マイクのワンボタン切り替え、ビデオの一時停止、レンズ・ズーム・クロップ・色調整、Wi-Fi ペアリング、トレイ常駐を備えた独立した GUI デスクトップアプリです。普段使いにコマンドラインは不要です。内部では APK なしで映像と音声を取得するためだけに ADB 経由で `scrcpy-server` を使い、Rust 製デコーダー、DirectShow / Windows 11 Media Foundation / `v4l2loopback` 仮想カメラ、仮想マイクを独自に備えています。

### Plugcam は安全ですか？

はい。サーバーもテレメトリもなく、映像と音声はスマホと PC の間だけにとどまります。通信するのは任意の 1 日 1 回の GitHub 更新確認と、Windows でユーザーが要求したときの VB-CABLE ダウンロードのみです。Windows 版は未署名のため SmartScreen の警告が出る場合がありますが、ソースは GitHub で公開されており、[SECURITY.md](../../SECURITY.md) で `SHA256SUMS` の検証手順を確認できます。

---

## プライバシーとセキュリティ

Plugcam にサーバーやテレメトリはなく、映像と音声はケーブルまたはローカル ネットワーク外へ出ません。外部通信は設定でオフにできる GitHub の更新確認と、Windows でユーザーが明示的に要求したときの公式 VB-CABLE ダウンロードのみです。チェックサム検証、SmartScreen、脆弱性報告は [SECURITY.md](../../SECURITY.md) をご覧ください。

## ライセンスと開発

ライセンス：[Apache-2.0](../../LICENSE)。サードパーティ製コンポーネント：[THIRD_PARTY_NOTICES.md](../../THIRD_PARTY_NOTICES.md)。仕組み、ソースからのビルド、コードベースの構成は[英語の README](../../README.md#build-from-source) および [AGENTS.md](../../AGENTS.md) をご覧ください。
