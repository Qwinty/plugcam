<p align="center">
  <img src="../../src-tauri/icons/128x128@2x.png" width="112" height="112" alt="">
</p>

<h1 align="center">Plugcam</h1>

<p align="center">
  <b>把安卓手机变成 Windows 和 Linux 的摄像头和麦克风。</b><br>
  USB 或 Wi-Fi，一个按钮。手机上无需安装应用，不用 OBS，没有水印。<br>
  免费开源的 DroidCam、Iriun 和 iVCam 替代品。
</p>

<p align="center">
  <a href="../../README.md">English</a> ·
  <a href="README.ru.md">Русский</a> ·
  <a href="README.de.md">Deutsch</a> ·
  <a href="README.es.md">Español</a> ·
  <a href="README.fr.md">Français</a> ·
  <a href="README.pt-BR.md">Português</a> ·
  <b>简体中文</b> ·
  <a href="README.ja.md">日本語</a>
</p>

<p align="center">
  <img src="https://github.com/user-attachments/assets/210a2276-381a-4d6c-aeb7-60f995049b4e" width="800" alt="Plugcam 演示：开启摄像头、缩放、裁剪、画面比例与手机麦克风">
</p>

<details>
<summary>观看 30 fps 完整演示（0:34）</summary>

https://github.com/user-attachments/assets/6d505b68-8ea7-4996-96c7-9bba302664ec

</details>

## 为什么选择 Plugcam

- **手机上什么都不用装。** Plugcam 通过 USB 调试与手机通信，只在传输期间在手机上运行 [scrcpy](https://github.com/Genymobile/scrcpy) 的摄像头部分。
- **USB 或 Wi-Fi。** 用二维码或六位配对码配对一次手机，或者一键把已用数据线连接的手机切换到 Wi-Fi。之后只要手机在网络中，Plugcam 就会自动连接并等待你选定的那部手机，不会擅自切到其他设备；网络短暂中断时会自动重连，其间各应用会一直显示最后一帧画面。
- **真正的 Windows 和 Linux 摄像头。** “Plugcam Camera”会和其他摄像头一起出现在软件和浏览器中：Windows 上通过 DirectShow（Zoom、Discord、Telegram Desktop、OBS、Chrome、Edge、Firefox 以及 Google Meet 等网页通话），Linux 上通过 V4L2（`v4l2loopback`）。
- **还有手机麦克风。** 手机麦克风可以和摄像头一起传输，也可以单独传输，支持 USB 或 Wi-Fi：仅摄像头（默认，没有音频开销）、摄像头 + 麦克风，或仅麦克风。语音在 Rust 中处理，带增益滑块和柔和限幅器，同样不需要手机应用和 FFmpeg。在 Windows 上，声音会送入你已有的虚拟线缆，或按需安装的官方 VB-CABLE；在 Linux 上，通过 PipeWire 或 PulseAudio 提供 `Plugcam Microphone` 设备，无需 `sudo`，也不需要 DKMS。
- **画质好。** 最高 4K（取决于手机摄像头能拍到的分辨率），30 帧/秒，支持的手机可达 60 帧/秒。手机用硬件编码 H.264；解码在 Windows 上由显卡芯片完成，在 Linux 上使用 OpenH264。
- **该有的控制都有。** 后置或前置摄像头及各个镜头、1×/2×/5× 变焦、裁剪和 16:9 / 4:3 / 1:1 / 9:16 输出比例、手电筒、竖放手机时的画面旋转、镜像，以及亮度、对比度、饱和度和色温。
- **永久免费。** 没有水印、没有时长限制、无需账号、没有遥测。Apache-2.0 许可。
- **轻巧。** Windows 安装程序仅 7.4 MB（Linux 的 `.deb` 包为 6.7 MB）。在 Windows 上，托盘中待命时只占 7 MB 内存，从托盘传输画面时 CPU 占用不到 1%。Windows 版更新一键即可自动安装。
- **支持你的语言。** 13 种语言，包括简体中文。

## 与同类软件对比

以下是大家通常最先尝试的几款应用，信息截至 2026 年 9 月（麦克风一行于 2026 年 12 月核对）。免费版的限制经常变化，所以每个名称都链接到厂商自己的页面。

| | Plugcam | [DroidCam](https://droidcam.app/) | [Iriun](https://iriun.com/) | [iVCam](https://www.e2esoft.com/ivcam/) | [Camo](https://camo.com/pricing) | [Phone Link](https://support.microsoft.com/en-us/windows/apps/phonelink/use-your-mobile-device-s-camera) |
|---|---|---|---|---|---|---|
| 手机端应用 | **不需要** | 需要 | 需要 | 需要 | 需要 | Link to Windows |
| 免费版画质 | **最高 4K，30 或 60 帧/秒** | 640×480；HD 有水印 | 最高 4K，有水印 | 有水印；试用期后 640×480 | 最高 720p | 720p |
| 广告 | **无** | 有 | 有 | 有 | 无 | 无 |
| 连接方式 | **USB、Wi-Fi** | USB、Wi-Fi | USB、Wi-Fi | USB、Wi-Fi | USB、Wi-Fi | Wi-Fi + 蓝牙 |
| 手机麦克风 | **有（USB 或 Wi-Fi，无广告、无时间限制）** | 有 | 有 | 有（受试用限制） | 有（音频控制：仅 macOS） | 无 |
| 开源 | **是，Apache-2.0** | 仅电脑客户端 | 否 | 否 | 否 | 否 |
| Windows 下载大小 | **7.4 MB** | 98 MB | 8.8 MB，需要 .NET Desktop Runtime | 约 43 MB | 约 475 MB | Windows 11 内置 |

你可能已经有两种无需安装应用的办法：Android 14 及更高版本的手机，如果厂商开启了这一模式（Pixel 已开启），本身就能当作 USB 摄像头；Plugcam 所基于的 [scrcpy](https://github.com/Genymobile/scrcpy) 也能在窗口中显示摄像头画面（在 Windows 上需要借助 OBS 才能把这个窗口变成摄像头）。从 0.4.0 版开始，Plugcam 也能传输手机麦克风。它在 Windows 上目前还缺少 Media Foundation 摄像头，因此 Windows 相机应用等 Microsoft Store 应用暂时看不到它。

### 其他开源项目

在这些项目中，只有 Plugcam 能在手机上什么都不装、中间也不经过 OBS 的情况下为 Windows 提供摄像头。其他项目也有 Plugcam 没有的功能：支持更旧的 Android 版本，或者（BestCam）Microsoft Store 应用也能看到的摄像头。信息于 2026 年 9 月依据各项目的 README 核对。Plugcam 所基于的 scrcpy 是命令行工具，Plugcam 把它的摄像头模式做成了带预览和控制项的应用。

| | Plugcam | [VCamdroid](https://github.com/darusc/VCamdroid) | [Android Webcam Project](https://github.com/soubhagyajit/Android-Webcam-Project) | [BestCam](https://github.com/OneLimeStudio/BestCam)（alpha） | [scrcpy](https://github.com/Genymobile/scrcpy) |
|---|---|---|---|---|---|
| 手机端应用 | 不需要 | 需要 | 需要 | 需要 | 不需要 |
| 虚拟摄像头 | 是：Windows 用 DirectShow，Linux 用 v4l2loopback | 是，DirectShow（Windows） | 是（Windows） | 是，Media Foundation（Windows 11 22H2+） | 在 Windows 上需借助 OBS 或其他窗口捕获工具；在 Linux 上可作为摄像头 |
| 连接方式 | USB、Wi-Fi | USB、Wi-Fi | USB、Wi-Fi | USB | USB、Wi-Fi |
| Android | 12+（仅麦克风 11+） | 7.0+ | 8.0+ | 8.0+ | 摄像头需要 12+ |
| 电脑端 | 带预览、控制项和初始设置向导的应用 | 应用 | 应用 | Python 脚本（应用尚未发布） | 命令行，窗口里只有画面 |
| 安装 | Windows 安装程序或 zip（自动更新）；Linux .deb 或 AppImage | zip，再以管理员身份运行 install.bat | 安装程序 | zip，没有安装程序 | zip 或 winget |
| 许可证 | Apache-2.0 | MIT | GPL-3.0 | GPL-2.0 | Apache-2.0 |

### 对电脑的负担很小

Plugcam 是一款原生 Rust 应用，配有一个小巧的 C++ 虚拟摄像头。窗口由 Windows 自带的 WebView2 绘制（通过 [Tauri](https://tauri.app)），因此不像 Electron 应用那样捆绑 Chromium。视频本身从不经过网页：解码（使用 Windows 自带的 H.264 解码器，在显卡芯片上完成）、旋转、缩放、色彩调整以及把画面交给摄像头，全部在 Rust 中完成，窗口打开时只接收一个小预览。WebView 绘制时不使用显卡芯片，对这样简单的窗口可节省约 80 MB。关闭到托盘后，Plugcam 会彻底关闭 WebView，因此在后台运行的摄像头 CPU 占用不到 1%。

测试环境为搭载 Ryzen 7 8845HS 的 Windows 11 笔记本，统计 Plugcam 及其所有 WebView2 进程，用 [`scripts/measure.ps1`](../../scripts/measure.ps1) 取一分钟的平均值：

| | 内存 | CPU |
|---|---|---|
| 在托盘中 | **7 MB** | 0% |
| 窗口打开，摄像头关闭 | 83 MB | 0% |
| 传输 1080p30 画面，在托盘中 | 99 MB | **0.6%** |
| 传输 1080p30 画面，窗口打开并显示预览 | 204 MB | 4.4% |

内存即“任务管理器”中“内存”列显示的值（专用工作集），因此可以在那里与其他任何应用比较。CPU 为占 8 核处理器全部 16 个线程的比例，同样与任务管理器一致。传输画面在 OnePlus 11R 上以 1080p、30 fps 测得。画面由处理器内置的 Radeon 780M 解码；它的显存就是普通内存，所以解码器的帧缓冲计入内存一栏。

Plugcam 通过 adb 与手机通信，adb 另占约 2 MB，并与你运行的其他 Android 工具共用。

## 快速开始

### Windows

1. **安装。** 从[最新版本](https://github.com/Qwinty/plugcam/releases/latest)下载 `Plugcam_x.y.z_x64-setup.exe` 并运行。Windows 会请求一次管理员权限，用于注册摄像头。安装后 Plugcam 会出现在开始菜单中。不想安装？可以下载 `Plugcam_x.y.z_x64-portable.zip`，解压到任意位置并运行 `Plugcam.exe`；首次启动时它会请求一次管理员权限，用于添加摄像头。
2. **在手机上开启 USB 调试**：*设置 → 关于手机*，连续点按 *版本号* 七次，然后 *设置 → 系统 → 开发者选项 → USB 调试*。Plugcam 的初始设置向导会一步步引导你。
3. **连接手机**，在手机上点按 *允许*，然后点击 **打开摄像头**。在视频软件中选择 **Plugcam Camera**。
4. **想摆脱数据线？** 在侧边栏中打开 *手机和 Wi-Fi*，通过二维码或配对码配对手机（*开发者选项 → 无线调试*），或者趁手机还连着数据线时点击 *通过数据线*。手机和电脑需要连接同一个网络。
5. **想同时用手机麦克风？（可选）** 点击摄像头按钮旁边的麦克风按钮（也可以在托盘中切换），选择摄像头 + 麦克风或仅麦克风。Plugcam 会使用你已有的虚拟线缆（VB-CABLE、Voicemeeter、Steam Streaming Microphone），或在校验 VB-Audio 的 Authenticode 签名后，一键安装官方 VB-CABLE（1.3 MB）。你在 Windows 中的默认扬声器和麦克风会保持不变，不过 Windows 可能会要求重启一次。在视频软件中，把线缆的输出选为麦克风，例如 **CABLE Output**。

安装程序暂未签名，SmartScreen 可能会提示“Windows 已保护你的电脑”。点击 *更多信息 → 仍要运行*，或用发布页中附带的 `SHA256SUMS`（或 `.sha256`）校验文件。

### Linux

1. **安装。** 从[最新版本](https://github.com/Qwinty/plugcam/releases/latest)选择 x86-64 安装包：
   - **`.deb`（6.7 MB）** 适用于 Debian、Ubuntu 及衍生发行版的轻量安装包：运行 `sudo apt install ./Plugcam_x.y.z_amd64.deb`，会一并安装 `adb` 和 udev 规则。
   - **`.AppImage`（81.6 MB）** 为其他发行版打包了 WebKitGTK：运行 `chmod +x Plugcam_*.AppImage` 后打开即可，并单独安装 `adb`（`sudo apt install adb`、`sudo dnf install android-tools` 或 `sudo pacman -S android-tools`）。
2. **安装虚拟摄像头驱动** `v4l2loopback`：`sudo apt install v4l2loopback-dkms`（Arch 请从 Extra 安装 `v4l2loopback-dkms` 及对应的内核头文件，如 `linux-headers`；Fedora 请从 RPM Fusion 安装 `v4l2loopback`）。如果尚未加载虚拟摄像头，Plugcam 会显示 **设置虚拟摄像头** 卡片，点击 **添加摄像头** 并输入密码。如果模块尚未加载，也可以手动运行 `sudo modprobe v4l2loopback devices=1 card_label="Plugcam Camera" exclusive_caps=1`。如果 `v4l2loopback` 已加载并存在虚拟摄像头设备（例如 `OBS Virtual Camera`），Plugcam 会保留该模块运行、隐藏设置卡片，并在该设备空闲时直接复用（如果 OBS 正在向该虚拟摄像头输出，请先停止 OBS 虚拟摄像头输出）。
3. **开启 USB 调试**并**打开摄像头**，步骤同上方的 Windows 第 2、3 步。在视频软件中选择 **Plugcam Camera**（如果 Plugcam 复用了已有虚拟摄像头，则选择其原有名称，例如 **OBS Virtual Camera**）。Wi-Fi 配对方式相同。
4. **想同时用手机麦克风？（可选）** 点击摄像头按钮旁边的麦克风按钮。无需安装任何东西：Plugcam 会通过 PipeWire（没有 PipeWire 时用 PulseAudio）在用户空间提供一个 **Plugcam Microphone** 设备，无需 `sudo` 和 DKMS。在视频软件中把它选为麦克风即可。

更多 Linux 说明（Secure Boot/MOK、`video` 用户组、GNOME 托盘图标、移除 AppImage 配置）请参阅[英文 README](../../README.md#linux)。在 Linux 上更新不会自动安装：点击 *更新* 会打开更新对话框，在其中点击 *下载* 即可打开 GitHub 发布页面。

- 如果 Plugcam 窗口打开后是空白的，或窗口无法显示（尤其是使用 NVIDIA 显卡和 Wayland 时），可以尝试设置 `WEBKIT_DISABLE_DMABUF_RENDERER=1` 后启动 Plugcam。

**Windows 版更新自动送达。** Plugcam 每天检查一次新版本；有新版本时会出现 *更新* 按钮。点一下即可下载、校验签名、安装并重启 Plugcam，随后显示更新内容。安装版和便携版都以这种方式更新，你也可以在设置中关闭每日检查。

## 截图

<table>
  <tr>
    <td><img src="../screenshots/main-dark-zh-CN.png" alt=""></td>
    <td><img src="../screenshots/settings-zh-CN.png" alt=""></td>
  </tr>
  <tr>
    <td align="center">深色主题跟随 Windows</td>
    <td align="center">设置</td>
  </tr>
  <tr>
    <td><img src="../screenshots/wizard-zh-CN.png" alt=""></td>
    <td><img src="../screenshots/settings-dark-zh-CN.png" alt=""></td>
  </tr>
  <tr>
    <td align="center">初始设置向导</td>
    <td align="center">设置，深色主题</td>
  </tr>
</table>

## 系统要求

- Windows 10 或 11（64 位，x86-64），或 64 位 x86-64 Linux（Ubuntu、Debian、Fedora、Arch 等），需配合 `v4l2loopback` 和 `adb`。使用手机麦克风还需要 PipeWire 或 PulseAudio。
- Android 12 或更高版本的手机用于摄像头（Android 11 或更高版本可用于仅麦克风模式），以及能传输数据的 USB 数据线，或与电脑相同的 Wi-Fi 网络。
- 在 Windows 上，手机的 USB 驱动通常会通过 Windows 更新自动安装。如果找不到手机，请安装 [Google USB 驱动](https://developer.android.com/studio/run/win-usb) 或手机厂商的驱动。

## 常见问题

### 手机不装软件，安卓手机能当 Windows 或 Linux 电脑的摄像头用吗？

可以，这正是 Plugcam 的用途。传输画面时，它通过 USB 调试在手机上启动 scrcpy 的摄像头部分，停止后再将其移除。手机上不会安装任何 APK，也不需要 root，只要 Android 12 或更高版本即可。Android 14 及更高版本的手机，如果厂商开启了这一模式（Pixel 已开启），可能还自带 USB 摄像头模式。

### 有没有免费开源的 DroidCam、Iriun 或 iVCam 替代品？

Plugcam 就是一个。它以 Apache-2.0 许可开源，提供最高 4K、30 帧/秒的画面，支持的手机可达 60 帧/秒，可通过 USB 或 Wi-Fi 连接，没有水印、没有广告、没有时长限制，也无需账号。从 0.4.0 版开始，它也能传输手机麦克风。参见[与同类软件对比](#与同类软件对比)。

### 哪些软件能用 Plugcam Camera？

在 Windows 上，是使用 DirectShow 摄像头的桌面软件和浏览器：Zoom、Discord、Telegram Desktop、OBS、Chrome、Edge 和 Firefox，因此 Google Meet 等网页通话也能用。Microsoft Store 应用（例如 Windows 相机应用）暂时看不到它；面向这些应用的 Media Foundation 摄像头已在计划中。Microsoft Teams 尚未测试。在 Linux 上，Plugcam Camera 是一个 V4L2 设备（`v4l2loopback`），所以能读取 V4L2 摄像头的软件都能看到它。

### 需要装 OBS 吗？

不需要。Plugcam 会注册自己的摄像头，桌面视频软件可以直接看到它。如果在 Windows 上只用 scrcpy，就得在 OBS 中捕获它的窗口，再开启 OBS 的虚拟摄像头。

### Plugcam 能用 Wi-Fi 无线连接吗？

可以，从 0.2.0 版开始支持。打开 *手机和 Wi-Fi*，用 *开发者选项 → 无线调试* 中的二维码或六位配对码配对一次手机；或者点击 *通过数据线*，把已用数据线连接的手机切换到 Wi-Fi。配对过的手机出现在网络中时会自动连接。通过 Wi-Fi 传输时，画面延迟始终不超过约半秒：Plugcam 会直接跳到最新画面，而不是让延迟不断累积；网络跟不上时还会降低码率。

### Plugcam 有声音吗？

有，从 0.4.0 版开始可以传输手机麦克风。点击摄像头按钮旁边的麦克风按钮，或在托盘中切换，就能通过 USB 或 Wi-Fi 只传摄像头（默认）、摄像头加麦克风，或只传麦克风。默认关闭，关闭时没有任何音频开销。在 Windows 上，声音会送入虚拟线缆：Plugcam 会找到你已有的线缆，或按需安装官方 VB-CABLE（1.3 MB），然后在应用里把该线缆的输出选为麦克风（VB-CABLE 对应 `CABLE Output`）。在 Linux 上，Plugcam 通过 PipeWire 或 PulseAudio 添加 `Plugcam Microphone` 设备，无需 `sudo`。它只传输手机麦克风，不传输手机播放的声音；仅麦克风模式支持 Android 11 及以上版本（摄像头采集需要 Android 12 及以上版本）。

### Plugcam 支持 iPhone 或 macOS 吗？

不支持，Plugcam 需要安卓手机和装有 Windows 或 Linux 的电脑。在 Mac 上搭配 iPhone，可以直接使用系统内置的连续互通相机。

### Plugcam 能在 Linux 上用吗？

能，从 0.3.0 版开始支持 64 位 x86-64 Linux，提供 `.deb` 包和 AppImage（参见[快速开始](#linux)）。虚拟摄像头使用 `v4l2loopback`，Plugcam 可以一键加载它，不会改动你已有的设置（比如 OBS 虚拟摄像头）。视频由 CPU 通过 OpenH264 解码。在 Linux 上，更新不会自动安装：点击 *更新* 会打开更新对话框，在其中点击 *下载* 即可打开 GitHub 发布页面。

### Plugcam 支持哪些安卓手机？

摄像头采集需要 Android 12 或更高版本（因为 scrcpy 从 Android 12 起才能采集摄像头）；仅麦克风模式支持 Android 11 及以上版本。它基于 OnePlus 11R（Android 15）和 Chrome 开发并测试，其他手机应该也能正常工作。有些手机会列出一些不向第三方应用输出画面的镜头；Plugcam 会发现这种情况，隐藏该镜头并切换到主摄。如果你的手机或软件无法正常工作，请[提交 issue](https://github.com/Qwinty/plugcam/issues)，并注明手机型号和软件。在 Plugcam 中，**设置 → 诊断 → 保存报告** 会生成一个可附加的文件。

### Plugcam 安全吗？

安全。Plugcam 没有服务器，也没有遥测：视频和声音只从手机传到电脑。它只会在检查 GitHub 更新时联网（可以关闭），以及在你要求时从 VB-Audio 下载 VB-CABLE。Windows 可能会提示“Windows 已保护你的电脑”，因为 Plugcam 暂未签名：点击 **更多信息 → 仍要运行**。代码在 [GitHub](https://github.com/Qwinty/plugcam) 上公开，[安全政策](../../SECURITY.md)说明了如何验证下载文件。

工作原理、从源码构建和许可证信息，请参阅[英文 README](../../README.md)。

## 隐私

Plugcam 没有服务器，不会向任何地方发送数据。视频通过数据线或你的局域网从手机传到电脑，只留在你的电脑上。它从网上获取的只有每天一次用于检查更新的 GitHub 版本列表（可在设置中关闭），以及在 Windows 上仅当你主动要求安装时才会从 VB-Audio 下载的官方 VB-CABLE 驱动包。设置在 Windows 上保存在 `%APPDATA%\io.github.plugcam` 中的 JSON 文件里（便携版保存在 `data` 文件夹中），在 Linux 上保存在你的用户配置目录中（通常为 `~/.config/io.github.plugcam`）。

许可证：[Apache-2.0](../../LICENSE)。第三方组件见 [THIRD_PARTY_NOTICES.md](../../THIRD_PARTY_NOTICES.md)。
