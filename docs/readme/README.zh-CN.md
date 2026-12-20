<p align="center">
  <img src="../../src-tauri/icons/128x128@2x.png" width="112" height="112" alt="Plugcam 标志">
</p>

<h1 align="center">Plugcam</h1>

<p align="center">
  <b>图形界面桌面应用（GUI）：把安卓手机变成 Windows 和 Linux 的摄像头和麦克风。</b><br>
  USB 或 Wi-Fi，一个按钮。手机上无需安装应用，无需命令行，不用 OBS，没有水印。<br>
  免费开源的 DroidCam、Iriun、iVCam 和 WO Mic 替代品。
</p>

<p align="center">
  <a href="https://github.com/Qwinty/plugcam/releases/latest"><img src="https://img.shields.io/github/v/release/Qwinty/plugcam?include_prereleases&label=download&color=0a64c2" alt="下载"></a>
  <a href="https://qwinty.github.io/plugcam/zh-cn/"><img src="https://img.shields.io/badge/website-qwinty.github.io-0a64c2" alt="官网"></a>
  <img src="https://img.shields.io/badge/Windows-10%20%7C%2011-0a64c2" alt="Windows 10 和 11">
  <img src="https://img.shields.io/badge/Linux-x86--64-0a64c2" alt="Linux, x86-64">
  <img src="https://img.shields.io/badge/Android-12%2B%20(mic%2011%2B)-3ddc84" alt="Android 12+（仅麦克风 11+）">
  <a href="../../LICENSE"><img src="https://img.shields.io/github/license/Qwinty/plugcam?color=555" alt="许可证：Apache-2.0"></a>
</p>

<p align="center">
  <a href="#快速开始">快速开始</a> ·
  <a href="#文档与指南">文档</a> ·
  <a href="#与同类软件对比">对比</a> ·
  <a href="#故障排查">故障排查</a> ·
  <a href="../../README.md#build-from-source">源码与构建</a>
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

<table>
  <tr><td><b>手机上无需安装任何软件</b></td><td>无需 APK、无需 root：通过 USB 调试与安卓手机通信，只在传输期间运行 <a href="https://github.com/Genymobile/scrcpy">scrcpy</a> 摄像头服务端，停止后自动移除。</td></tr>
  <tr><td><b>USB 或 Wi-Fi</b></td><td>用二维码或 6 位配对码配对一次，或点击<i>通过数据线</i>一键切到 Wi-Fi。已配对手机会自动重连并保持锁定，延迟控制在 ~0.5 秒以内（按需降码率），短暂断网时保留最后一帧画面。</td></tr>
  <tr><td><b>真正的虚拟摄像头</b></td><td>在 Windows 上通过 DirectShow（Zoom、Discord、Telegram Desktop、OBS、Chrome、Edge、Firefox、Google Meet）、可选的 <b>Windows 11 Media Foundation</b> 模式（Windows 相机、新版 Microsoft Teams、Store 应用）以及在 Linux 上通过 V4L2（<code>v4l2loopback</code>）注册 <b>Plugcam Camera</b>。</td></tr>
  <tr><td><b>自带手机麦克风支持</b></td><td>仅摄像头（默认，零音频开销）、摄像头 + 麦克风或仅麦克风，支持 USB 或 Wi-Fi。音频在 Rust 中处理，带增益和柔和限幅器；Windows 复用现有虚拟线缆或一键安装 VB-CABLE，Linux 通过 PipeWire/PulseAudio（无需 <code>sudo</code>）。</td></tr>
  <tr><td><b>最高 4K 与完整控制</b></td><td>在手机摄像头支持的情况下最高 4K、30 fps（支持机型可达 60 fps）。Windows 硬件解码 H.264（在支持的 Windows 电脑上可选 H.265/HEVC），Linux 使用 OpenH264。支持中性画面暂停视频、多镜头切换、1×/2×/5× 变焦、裁剪、16:9 / 4:3 / 1:1 / 9:16 比例、旋转、镜像、手电筒与色彩调节。</td></tr>
  <tr><td><b>轻巧且永久免费</b></td><td>Windows 安装包 6.6 MB（Linux <code>.deb</code> 4.4 MB、Fedora <code>.rpm</code> 5.8 MB）；在 Windows 上托盘待机占 5 MB 内存、推流 CPU 占用不到 1%，并支持可选按需传输（仅在应用打开摄像头时推流）。Apache-2.0，无广告、无账号、无遥测，支持 13 种界面语言。</td></tr>
</table>

---

## 快速开始

### Windows

1. **安装。** 从[最新版本](https://github.com/Qwinty/plugcam/releases/latest)下载 `Plugcam_x.y.z_x64-setup.exe` 并运行（请求一次管理员权限用于注册虚拟摄像头）。不想安装？解压 `Plugcam_x.y.z_x64-portable.zip` 运行 `Plugcam.exe`（首次启动同样会请求一次管理员权限）。
2. **在手机上开启 USB 调试**：*设置 → 关于手机*，连点七次 *版本号*，然后 *设置 → 系统 → 开发者选项 → USB 调试*。Plugcam 的分品牌初始设置向导会针对三星（Samsung）、小米/Redmi/POCO、Google Pixel 和一加/OPPO/Realme 提供对应步骤。
3. **连接并开启。** 连接手机，在手机上点按 *允许*，然后点击 **打开摄像头**。在视频软件中选择 **Plugcam Camera**。在 Windows 11（安装到 `Program Files`）上，如还需在 Windows 相机、新版 Microsoft Teams 或 Microsoft Store 应用中使用，请开启 *设置 → 视频 → Windows 11 摄像头*（仅一次 UAC 提示）。
4. **可选 — Wi-Fi。** 在侧边栏打开 *手机和 Wi-Fi*，通过二维码或 6 位配对码（*开发者选项 → 无线调试*）配对，或在连线时点击 *通过数据线*。手机与电脑需在同一局域网。
5. **可选 — 手机麦克风。** 点击摄像头旁边的麦克风按钮（或在托盘切换），选择摄像头 + 麦克风或仅麦克风。Plugcam 会使用你已有的虚拟线缆（VB-CABLE、Voicemeeter、Steam Streaming Microphone），或在校验 VB-Audio 的 Authenticode 签名后按需一键安装官方 VB-CABLE（1.3 MB），不更改 Windows 默认音频设备（Windows 可能要求重启一次）。在通话软件中选择线缆输出（例如 **CABLE Output**）作为麦克风。详见 [Android 麦克风指南](https://qwinty.github.io/plugcam/android-microphone/)。

**SmartScreen 与更新：** Windows 安装程序暂未签名，SmartScreen 可能提示“Windows 已保护你的电脑”——点击 *更多信息 → 仍要运行*，或按 [SECURITY.md](../../SECURITY.md) 校验 `SHA256SUMS`。Plugcam 每天在 GitHub 检查一次更新（可在设置中关闭）；点击 *更新* 会自动下载、校验签名、安装并重启（安装版与便携版均支持）。

### Linux

1. **安装**来自[最新版本](https://github.com/Qwinty/plugcam/releases/latest)的 x86-64 安装包：
   - **`.deb`（4.4 MB）** 适用于 Debian/Ubuntu 及衍生版：`sudo apt install ./Plugcam_x.y.z_amd64.deb`（包含 `adb` 和 udev 规则）。
   - **`.rpm`（5.8 MB）** 适用于 Fedora：`sudo dnf install ./Plugcam-x.y.z-1.x86_64.rpm`（会自动安装 `android-tools` 和 udev 规则）。
   - **`.AppImage`（80.8 MB）** 为其他发行版打包了 WebKitGTK：`chmod +x Plugcam_*.AppImage` 后运行，并单独安装 `adb`（`sudo apt install adb`、`sudo dnf install android-tools` 或 `sudo pacman -S android-tools`）。
2. **安装 `v4l2loopback`：** `sudo apt install v4l2loopback-dkms`（Arch：从 Extra 安装 `v4l2loopback-dkms` 及对应内核头文件如 `linux-headers`；Fedora：从 RPM Fusion 安装 `v4l2loopback`）。若未加载虚拟摄像头，Plugcam 会显示 **设置虚拟摄像头 → 添加摄像头**；也可手动加载：`sudo modprobe v4l2loopback devices=1 card_label="Plugcam Camera" exclusive_caps=1`。如果 `v4l2loopback` 已加载（如 `OBS Virtual Camera`），Plugcam 会保持其运行并在空闲时直接复用。
3. **连接并开启。** 开启 USB 调试（*开发者选项 → USB 调试*），连接手机，点按 *允许* 并点击 **打开摄像头**。在视频软件中选择 **Plugcam Camera**（或被复用的虚拟摄像头名称）。Wi-Fi 配对与 Windows 相同。
4. **可选 — 手机麦克风。** 点击摄像头旁的麦克风按钮。无需额外安装：Plugcam 通过 PipeWire（或 PulseAudio）在用户空间提供 **Plugcam Microphone**，无需 `sudo` 或 DKMS。

在 Linux 上更新仅作提示：点击 *更新 → 下载* 会打开 GitHub 发布页，请自行安装新版 `.deb`/`.rpm` 或替换 AppImage。Linux 版较新，测试不如 Windows 版充分。完整教程：[Linux setup guide](https://qwinty.github.io/plugcam/linux/)；关于 Secure Boot/MOK、`video` 组、GNOME 托盘和移除 AppImage 配置的说明见[英文 README](../../README.md#linux)。

---

## 文档与指南

| 资源 | 适用场景 |
|---|---|
| [Plugcam 官网](https://qwinty.github.io/plugcam/zh-cn/) | 简体中文（及另外 10 种语言）完整功能介绍与常见问题。 |
| [Android 麦克风指南](https://qwinty.github.io/plugcam/android-microphone/) | Windows（VB-CABLE）与 Linux（PipeWire/PulseAudio）音频设置及与 WO Mic / AudioRelay 对比（英文）。 |
| [Linux 配置指南](https://qwinty.github.io/plugcam/linux/) | `.deb`、`.rpm` 与 AppImage 选择、`v4l2loopback`、Secure Boot/MOK、Wayland 与权限（英文）。 |
| [SECURITY.md](../../SECURITY.md) | `SHA256SUMS` 校验、网络请求说明与安全漏洞反馈流程。 |
| [英文 README](../../README.md#build-from-source) 与 [AGENTS.md](../../AGENTS.md) | 架构原理、从源码构建、模块导航与贡献指南（[CONTRIBUTING.md](../../CONTRIBUTING.md)）。 |

---

## 截图

<table>
  <tr>
    <td><img src="../screenshots/main-dark-zh-CN.png" alt="深色主题下的 Plugcam 主窗口"></td>
    <td><img src="../screenshots/settings-zh-CN.png" alt="浅色主题下的 Plugcam 设置窗口"></td>
  </tr>
  <tr>
    <td align="center">深色主题跟随系统</td>
    <td align="center">设置</td>
  </tr>
  <tr>
    <td><img src="../screenshots/wizard-zh-CN.png" alt="USB 调试初始设置向导界面"></td>
    <td><img src="../screenshots/settings-dark-zh-CN.png" alt="深色主题下的 Plugcam 设置窗口"></td>
  </tr>
  <tr>
    <td align="center">初始设置向导</td>
    <td align="center">设置，深色主题</td>
  </tr>
</table>

---

## 系统要求与配置文件

- **电脑：** Windows 10 或 11（64 位 x86-64），或 64 位 x86-64 Linux（Ubuntu、Debian、Fedora、Arch 等），需 `v4l2loopback`、`adb` 以及用于麦克风的 PipeWire 或 PulseAudio。
- **手机：** 摄像头需 Android 12+（仅麦克风模式支持 Android 11+），以及支持数据传输的 USB 线或与电脑同一 Wi-Fi 网络。
- **界面语言（13 种）：** English, Deutsch, Español, Français, Italiano, Polski, Português, Türkçe, Українська, Русский, 日本語, 한국어, 简体中文。
- **配置文件：** JSON 保存在 Windows 的 `%APPDATA%\io.github.plugcam\settings.json`（便携版为 `Plugcam.exe` 同级的 `data\settings.json`），或 Linux 的 `$XDG_CONFIG_HOME/io.github.plugcam/settings.json`（通常为 `~/.config/io.github.plugcam/settings.json`）。

---

## 故障排查

| 现象 | 解决方法 |
|---|---|
| **检测不到手机** | Windows 通常通过 Windows 更新自动安装驱动；若缺失，请安装 [Google USB 驱动](https://developer.android.com/studio/run/win-usb)或手机厂商驱动。Linux 请确认已安装 `adb`（`.deb` 包含 `adb` 和 udev 规则；AppImage 用户请单独安装 `adb`，详见 [Linux 配置指南](https://qwinty.github.io/plugcam/linux/)）。 |
| **“Windows 已保护你的电脑”（SmartScreen）** | 未签名构建——点击 *更多信息 → 仍要运行*，或按 [SECURITY.md](../../SECURITY.md) 校验 `SHA256SUMS`。 |
| **Linux 上与 OBS Virtual Camera 冲突** | 先停止 OBS 虚拟摄像头输出；Plugcam 会保持 `v4l2loopback` 加载，并在设备空闲后直接复用。 |
| **Linux 窗口空白（NVIDIA / Wayland）** | 使用 `WEBKIT_DISABLE_DMABUF_RENDERER=1` 启动 Plugcam。 |
| **某个镜头无画面或应用异常** | Plugcam 会隐藏不允许第三方读取的镜头并切回主摄。其他问题请通过 **设置 → 诊断 → 保存报告** 生成报告（自动隐藏序列号和用户目录路径），并附到 [issue](https://github.com/Qwinty/plugcam/issues/new/choose)。 |

---

## 与同类软件对比

大家最常先尝试的商业应用（2026 年 9 月核对；麦克风一行 2026 年 12 月核对）。免费版政策常变，每个名称均链接到厂商官网。

| | Plugcam | [DroidCam](https://droidcam.app/) | [Iriun](https://iriun.com/) | [iVCam](https://www.e2esoft.com/ivcam/) | [Camo](https://camo.com/pricing) | [Phone Link](https://support.microsoft.com/en-us/windows/apps/phonelink/use-your-mobile-device-s-camera) |
|---|---|---|---|---|---|---|
| 手机端应用 | **不需要** | 需要 | 需要 | 需要 | 需要 | Link to Windows |
| 免费版画质 | **最高 4K，30 或 60 fps** | 640×480；HD 有水印 | 最高 4K，有水印 | 有水印；试用后 640×480 | 最高 720p | 720p |
| 广告 | **无** | 有 | 有 | 有 | 无 | 无 |
| 连接方式 | **USB、Wi-Fi** | USB、Wi-Fi | USB、Wi-Fi | USB、Wi-Fi | USB、Wi-Fi | Wi-Fi + 蓝牙 |
| 手机麦克风 | **有（USB/Wi-Fi，无广告无限时）** | 有 | 有 | 有（受试用限制） | 有（音频控制仅 macOS） | 无 |
| 开源 | **是，Apache-2.0** | 仅 PC 客户端 | 否 | 否 | 否 | 否 |
| Windows 下载大小 | **6.6 MB** | 98 MB | 8.8 MB，需 .NET Desktop Runtime | 约 43 MB | 约 475 MB | Windows 11 内置 |

两种可能已具备的无应用方案：Android 14+ 手机若厂商开启了该模式（如 Pixel），本身可作 USB 摄像头；[scrcpy](https://github.com/Genymobile/scrcpy) 可在窗口中显示摄像头画面（Windows 上需借助 OBS 转为虚拟摄像头）。

<details>
<summary>与其他开源项目对比（Telescope、Owlmic、VCamdroid、Android Webcam Project、BestCam、scrcpy）</summary>

2026 年 12 月依据各项目 README 核对。其他项目覆盖更旧的 Android 版本、Google Play 分发或音频效果；Plugcam 专注为 Windows 和 Linux 提供简洁轻量的桌面 GUI，手机端零安装且无需 OBS。

| | Plugcam | [Telescope](https://github.com/LunarKittyy/Telescope) | [Owlmic](https://github.com/diveshpatil9104/owlmic) | [VCamdroid](https://github.com/darusc/VCamdroid) | [Android Webcam Project](https://github.com/soubhagyajit/Android-Webcam-Project) | [BestCam](https://github.com/OneLimeStudio/BestCam)（alpha） | [scrcpy](https://github.com/Genymobile/scrcpy) |
|---|---|---|---|---|---|---|---|
| 手机端应用 | **不需要** | APK（或浏览器摄像头） | APK | APK | 应用（Google Play） | APK | 不需要 |
| 虚拟摄像头 | DirectShow（Win）+ 可选 MF（Win 11），v4l2loopback（Linux） | MF（Win 11）、DirectShow（Win 10）、v4l2loopback（Linux） | MF（Win 11）、DirectShow（Win 10）、v4l2loopback（Linux） | DirectShow（Windows） | DirectShow（Windows） | Media Foundation（Win 11 22H2+） | Windows 需 OBS；Linux 为 v4l2loopback |
| 手机麦克风 | **支持**（VB-CABLE / PipeWire） | 支持 | 支持（WASAPI / PipeWire、RNNoise） | 不支持 | 不支持 | 不支持 | 声音传到电脑（作麦克风需虚拟线） |
| 连接方式 | USB、Wi-Fi | USB、Wi-Fi | USB、Wi-Fi、Bluetooth（音频，仅 Windows） | USB、Wi-Fi | USB、Wi-Fi | USB | USB、Wi-Fi |
| Android | 12+（麦克风 11+） | 8.0+（或通过浏览器用 iPhone） | 8.0+ | 7.0+ | 8.0+ | 8.0+ | 摄像头 12+ |
| 电脑端 | **简洁的一键式 GUI**（含预览、调节和新手向导，Win + Linux） | 功能丰富的 GUI（含专业控制与插件，Win + Linux） | Windows 为 GUI 浮窗；Linux 为 CLI 与弹窗 | 基础 Windows GUI | Windows GUI | Windows 托盘应用（alpha） | 命令行；仅视频窗口 |
| 安装 | Win 安装包/zip（自动更新）；Linux `.deb`/`.rpm`/AppImage | Win 安装包/zip；Linux AppImage/tar.gz | Win 安装包；Linux `.deb`/`.rpm`/AppImage | zip + 管理员运行 `install.bat` | Windows 安装程序 | zip，无安装程序 | zip 或 winget |
| 许可证 | Apache-2.0 | AGPL-3.0 | MIT | MIT | GPL-3.0 | GPL-2.0 | Apache-2.0 |

</details>

### 性能表现

Plugcam 是原生 Rust 应用，搭配轻量 C++ 虚拟摄像头和系统自带的 WebView2（[Tauri](https://tauri.app)，不捆绑 Chromium）。视频解码、缩放、裁剪、调色与摄像头输出全部在 Rust 中完成；关闭到托盘后 WebView2 会彻底退出。

在 Windows 11 笔记本（Ryzen 7 8845HS / Radeon 780M，OnePlus 11R 1080p30）上统计 Plugcam 及其所有 WebView2 进程，通过 [`scripts/measure.ps1`](../../scripts/measure.ps1) 取 1 分钟均值（专用工作集与 16 线程总 CPU 占比，与任务管理器一致；共享 `adb` 约另占 2 MB）：

| 状态 | 内存 | CPU |
|---|---|---|
| 在托盘中 | **5 MB** | 0% |
| 窗口打开，摄像头关闭 | 80 MB | 0% |
| 传输 1080p30，在托盘中 | 75 MB | **0.4%** |
| 传输 1080p30，窗口打开并预览 | 199 MB | 3.4% |

---

## 常见问题

### 手机不装软件，安卓手机能当 Windows 或 Linux 电脑的摄像头用吗？

可以。传输期间 Plugcam 通过 USB 调试在手机上运行 `scrcpy` 的摄像头服务端，停止后自动移除。无需安装 APK、无需 root，只要 Android 12+（Android 14+ 如 Pixel 等机型也可能自带 USB 摄像头模式）。参见[快速开始](#快速开始)。

### 有没有免费开源的 DroidCam、Iriun 或 iVCam 替代品？

有——Plugcam 以 Apache-2.0 开源，支持最高 4K 30 fps（支持机型 60 fps）及手机麦克风，支持 USB 或 Wi-Fi，无水印、无广告、无时长限制、无需账号。参见[与同类软件对比](#与同类软件对比)。

### 可以把安卓手机当作电脑麦克风吗？

可以。支持与摄像头同传或仅传麦克风（仅麦克风需 Android 11+），支持 USB 或 Wi-Fi。Windows 上复用已有虚拟线缆或按需安装 VB-CABLE（1.3 MB，在软件中选 **CABLE Output**）；Linux 上通过 PipeWire 或 PulseAudio 提供 **Plugcam Microphone**，无需 `sudo`。仅传输手机麦克风，不含手机播放音。详见 [Android 麦克风指南](https://qwinty.github.io/plugcam/android-microphone/)。

### 哪些软件能用 Plugcam Camera？

Windows 上，DirectShow 开箱即用，支持 Zoom、Discord、Telegram Desktop、OBS、Chrome、Edge、Firefox 及 Google Meet 等网页通话。在安装到 `Program Files` 的 Windows 11 上，开启 **设置 → 视频 → Windows 11 摄像头**（仅一次 UAC 提示），即可通过 Windows Media Foundation 让 Windows 相机、Windows 设置预览、新版 Microsoft Teams 及其他 Microsoft Store 应用识别 **Plugcam Camera**。Linux 上支持 V4L2（`v4l2loopback`）的应用均可使用。

### 需要装 OBS 吗？

不需要。Plugcam 直接注册自己的虚拟摄像头，视频软件可直接识别 **Plugcam Camera**，无需在 OBS 中捕获窗口。

### 支持 iPhone 或 macOS 吗？

不支持——Plugcam 面向安卓手机和 Windows/Linux 电脑。Mac 搭配 iPhone 可直接使用系统内置的连续互通相机。

### 支持哪些安卓手机？

摄像头需要 Android 12+（scrcpy 要求）；仅麦克风模式支持 Android 11+。主要在 OnePlus 11R（Android 15）与 Chrome 上开发测试，其他 Android 12+ 手机应可正常使用。如遇兼容问题，欢迎在 [Issues](https://github.com/Qwinty/plugcam/issues/new/choose) 反馈。

### Plugcam 是 scrcpy 的图形界面（GUI）吗？

Plugcam 是一款独立的图形界面桌面应用（GUI），带有实时预览、一键开关摄像头和麦克风、暂停视频、镜头/变焦/裁剪/色彩调节、Wi-Fi 配对与托盘图标，日常使用无需命令行。它在底层仅通过 ADB 运行 `scrcpy-server` 以实现手机免装 APK 采集，并内置原生 Rust 解码器、DirectShow / Windows 11 Media Foundation / `v4l2loopback` 虚拟摄像头与虚拟麦克风。

### Plugcam 安全吗？

安全：Plugcam 没有服务器也没有遥测，音视频只在手机和电脑之间传输。它仅在检查 GitHub 每日更新（可关闭）以及 Windows 上由你主动请求安装 VB-CABLE 时联网。由于 Windows 版暂未签名，SmartScreen 可能会提示；代码在 GitHub 开源，可在 [SECURITY.md](../../SECURITY.md) 查看 `SHA256SUMS` 校验方法。

---

## 隐私与安全

Plugcam 无服务器、无遥测：音视频不离开数据线或局域网。仅有的联网行为是可选的每日 GitHub 更新检查（可在设置中关闭）以及 Windows 上仅按你请求下载的官方 VB-CABLE 驱动。校验和验证、SmartScreen 说明与安全漏洞报告流程见 [SECURITY.md](../../SECURITY.md)。

## 许可证与开发

许可证：[Apache-2.0](../../LICENSE)。第三方组件：[THIRD_PARTY_NOTICES.md](../../THIRD_PARTY_NOTICES.md)。工作原理、源码构建与代码导航请参阅[英文 README](../../README.md#build-from-source) 和 [AGENTS.md](../../AGENTS.md)。
