// Strings may hold trusted inline HTML. Placeholders: {version} {win} {zip} {deb} {rpm} {appImage} {date} {langs} {windowsGuide} {linuxGuide} {micGuide}.
export default {
  size: { unit: 'MB', decimal: '.', sep: ' ' },
  months: ['1月', '2月', '3月', '4月', '5月', '6月', '7月', '8月', '9月', '10月', '11月', '12月'],
  dateFormat: '{y}年{M}月{d}日',

  title: "把安卓手机变成电脑摄像头和麦克风（免费开源）| Plugcam",
  description: "轻量级 Rust 图形桌面应用（Windows/Linux），USB 或 Wi-Fi 将安卓手机变摄像头和麦克风。无需手机装 App、不用 OBS、无水印，DroidCam、Iriun 与 WO Mic 免费开源替代。",
  ogTitle: 'Plugcam：把安卓手机变成 Windows 和 Linux 的摄像头和麦克风',
  ogDescription: "轻量 Rust 应用（USB/Wi-Fi）：免手机 App、免 OBS、无水印，免费开源。",
  ldDescription: "免费开源的轻量 Rust 桌面应用（GUI），USB/Wi-Fi 将安卓变 Windows/Linux 摄像头和麦克风，免 APK、免 OBS、无水印。",

  langLabel: '语言',
  nav: { compare: '对比', faq: '常见问题' },

  h1: '把安卓手机变成 Windows 和 Linux 的摄像头和麦克风',
  lede: "面向 Windows 和 Linux 的轻量级 Rust 图形界面桌面应用（GUI）——摄像头、麦克风或两者兼有，USB 或 Wi-Fi 一键开启。手机无需装 App，无需命令行，不用 OBS，没有水印。DroidCam、Iriun、iVCam 和 WO Mic 的免费开源替代品。",
  download: '下载 Plugcam',
  source: '在 GitHub 查看源码',
  dl: {
    winExe: "Windows 安装程序 ({win})",
    winZip: "便携版 .zip ({zip})",
    linDeb: "Linux .deb ({deb})",
    linRpm: "Fedora .rpm ({rpm})",
    linAppImage: "AppImage ({appImage})",
    all: "所有版本与 SHA-256",
    note: "Windows 安装包暂未签名 — 请先<a href=\"https://github.com/Qwinty/plugcam/blob/main/SECURITY.md\">校验 SHA-256</a>；首次运行可能出现 SmartScreen 提示（更多信息 → 仍要运行）。",
  },
  meta: '版本 {version} · Windows 版 {win}，Linux 版 .deb {deb} · Android 12+（仅麦克风 11+） · Apache-2.0',
  shotAlt: 'Plugcam 主窗口，左侧为预览区，右侧是摄像头、麦克风、镜头和色彩控制项',

  why: {
    h2: '为什么选择 Plugcam',
    sub: '“Plugcam Camera”会和其他摄像头一起出现在 Zoom、Discord、Telegram Desktop、OBS、Chrome、Edge 和 Firefox 中；在 Windows 11 的安装版中，开启可选的 Windows 11 摄像头模式后，它也会出现在 Windows 相机、新版 Microsoft Teams 和 Microsoft Store 应用中。',
    cards: [
      ['手机上什么都不用装', '传输期间，Plugcam 通过 USB 调试在手机上运行 scrcpy 的摄像头部分，停止后再将其移除。没有 APK，也不需要 root。'],
      ['USB 或 Wi-Fi', '用二维码或六位配对码配对一次手机，或者一键把已用数据线连接的手机切换到 Wi-Fi。之后会自动重连，并一直使用你选定的那部手机。'],
      ['最高 4K，30 或 60 帧/秒', '手机摄像头能拍到 4K 就支持 4K，支持的手机可达 60 帧/秒。硬件编码 H.264（在支持的 Windows 电脑上可选 H.265/HEVC）；解码在 Windows 上由显卡完成，在 Linux 上使用 OpenH264。'],
      ['还有手机麦克风', '支持通过 USB 或 Wi-Fi 将<a href="{micGuide}">手机麦克风</a>与摄像头一起或单独传输，内置增益调节与柔和限幅器。Windows 使用虚拟声卡线缆（或一键安装 VB-CABLE），Linux 使用 PipeWire 或 PulseAudio——同样无需 APK、FFmpeg 或 root。'],
      ['对电脑很轻', '在 Windows 上，托盘待命仅占 5 MB 内存、推流 CPU 不到 1%，还可选按需传输（应用打开摄像头时才开始推流）。Windows 安装程序 {win}，Linux 的 <code>.deb</code> 包 {deb}，Fedora 的 <code>.rpm</code> 包 {rpm}。'],
      ['永久免费', '没有水印、广告、时长限制、账号和遥测。视频不会离开你的电脑和局域网。'],
      ['完整的摄像头控制', '前置或后置摄像头及各个镜头、暂停视频（显示中性占位画面）、变焦、裁剪、16:9 / 4:3 / 1:1 / 9:16 输出比例、手电筒、旋转、镜像和色彩调节。'],
      ['支持 Windows 和 Linux', 'Windows 10 和 11（默认 DirectShow + 可选 Windows 11 Media Foundation 摄像头；安装程序或便携版 zip，一键完成签名更新）以及 64 位 Linux（<code>.deb</code>、<code>.rpm</code> 或使用 <code>v4l2loopback</code> 的 AppImage）。'],
      ['13 种语言', '{langs}。'],
    ],
  },

  start: {
    h2: '快速开始',
    sub: '第一次只需三步。之后插上手机，或者连上同一个 Wi-Fi，按一下按钮就行。',
    steps: [
      ['安装 Plugcam', '从<a href="https://github.com/Qwinty/plugcam/releases/latest">最新版本</a>获取：在 Windows 上运行安装程序或便携版 zip（会请求一次管理员权限，用于添加摄像头；<a href="{windowsGuide}">Windows 安装说明</a>）。在 Linux 上安装 <code>.deb</code>、<code>.rpm</code>（Fedora）或 AppImage，加上 <code>v4l2loopback</code>，然后点击“添加摄像头”（<a href="{linuxGuide}">Linux 安装说明</a>）。'],
      ['开启 USB 调试', '在手机上：设置 → 关于手机，连续点按版本号七次，然后进入开发者选项 → USB 调试。Plugcam 的分品牌初始设置向导会针对三星、小米、Pixel 和一加提供对应步骤。'],
      ['连接并开始传输', '在手机上点按“允许”，然后点击“打开摄像头”。在视频软件中选择 Plugcam Camera。想用 Wi-Fi，就在侧边栏打开“手机和 Wi-Fi”，通过二维码或配对码配对手机，或者点击“通过数据线”。想同时用<a href="{micGuide}">手机麦克风</a>？点击摄像头按钮旁边的麦克风按钮：Linux 上开箱即用，Windows 上 Plugcam 会使用你已有的虚拟线缆，或为你安装 VB-CABLE。'],
    ],
  },

  alpha: 'alpha',
  compare: {
    h2: '与同类软件对比',
    sub: '以下是大家通常最先尝试的几款应用，信息截至 2026 年 9 月（麦克风一行于 2026 年 12 月核对）。免费版的限制经常变化，所以每个名称都链接到厂商自己的页面。',
    apps: [
      ['手机端应用', '不需要', '需要', '需要', '需要', '需要', 'Link to Windows'],
      ['免费版画质', '最高 4K，30 或 60 帧/秒', '640×480；HD 有水印', '最高 4K，有水印', '有水印；试用期后 640×480', '最高 720p', '720p'],
      ['广告', '无', '有', '有', '有', '无', '无'],
      ['连接方式', 'USB、Wi-Fi', 'USB、Wi-Fi', 'USB、Wi-Fi', 'USB、Wi-Fi', 'USB、Wi-Fi', 'Wi-Fi + 蓝牙'],
      ['手机麦克风', '支持（USB 或 Wi-Fi，无广告、无时间限制）', '支持', '支持', '支持（有试用限制）', '支持（音频控制仅限 macOS）', '不支持'],
      ['开源', '是，<span class="nb">Apache-2.0</span>', '仅电脑客户端', '否', '否', '否', '否'],
      ['Windows 下载大小', '{win}', '98 MB', '8.8 MB，需要 .NET Desktop Runtime', '约 43 MB', '约 475 MB', 'Windows 11 内置'],
    ],
    note: 'Plugcam 支持传输手机麦克风（自 0.4.0 版起），并提供可选的 Windows 11 Media Foundation 摄像头（自 0.5.0 版起），适用于 Windows 相机、新版 Microsoft Teams 和 Microsoft Store 应用。',
    projectsH2: '其他开源项目',
    projectsSub: 'Plugcam 通过 ADB 在手机端零安装且不经过 OBS 的情况下，为 Windows 和 Linux 提供简洁的一键式桌面摄像头与麦克风应用（Telescope 也提供免装应用的浏览器摄像头模式）。其他项目各有侧重：旧版 Android 支持、Google Play 分发或音频处理效果。Plugcam 所基于的 scrcpy 是命令行工具，Plugcam 将其摄像头和麦克风模式封装成带预览与控制项的一键式 GUI。信息于 2026 年 12 月依据各项目 README 核对。',
    projects: [
      ['手机端应用', '不需要', 'APK（或浏览器摄像头）', 'APK', 'APK', '应用（Google Play）', 'APK', '不需要'],
      ['虚拟摄像头', '是：DirectShow（Win）+ 可选 MF（Win 11），v4l2loopback（Linux）', '是：MF（Win 11）、DirectShow（Win 10）、v4l2loopback（Linux）', '是：MF（Win 11）、DirectShow（Win 10）、v4l2loopback（Linux）', '是，DirectShow（Windows）', '是，DirectShow（Windows）', '是，Media Foundation（Windows 11 22H2+）', 'Windows 需 OBS；Linux 为 v4l2loopback'],
      ['手机麦克风', '支持（Win 用 VB-CABLE；Linux 用 PipeWire/PulseAudio）', '支持', '支持（WASAPI / PipeWire、RNNoise）', '不支持', '不支持', '不支持', '声音传到电脑（作麦克风需虚拟线）'],
      ['连接方式', 'USB、Wi-Fi', 'USB、Wi-Fi', 'USB、Wi-Fi、Bluetooth（音频，仅 Windows）', 'USB、Wi-Fi', 'USB、Wi-Fi', 'USB', 'USB、Wi-Fi'],
      ['Android', '12+（仅麦克风 11+）', '8.0+（或通过浏览器用 iPhone）', '8.0+', '7.0+', '8.0+', '8.0+', '摄像头需要 12+'],
      ['电脑端', '简洁的一键式 GUI（含预览、控制项和初始向导，Win + Linux）', '功能丰富的 GUI（含专业控制和插件，Win + Linux）', 'Windows 为 GUI 浮窗；Linux 为 CLI 与弹窗', '基础 Windows GUI', 'Windows GUI', 'Windows 托盘应用（alpha）', '命令行，窗口里只有画面'],
      ['安装', 'Windows 安装程序或 zip（自动更新）；Linux .deb、.rpm 或 AppImage', 'Windows 安装程序或 zip；Linux AppImage 或 tar.gz', 'Windows 安装程序；Linux .deb、.rpm 或 AppImage', 'zip，再以管理员身份运行 install.bat', 'Windows 安装程序', 'zip，没有安装程序', 'zip 或 winget'],
      ['许可证', 'Apache-2.0', 'AGPL-3.0', 'MIT', 'MIT', 'GPL-3.0', 'GPL-2.0', 'Apache-2.0'],
    ],
  },

  faq: {
    h2: '常见问题',
    sub: '简短回答大家最常问的问题。',
    items: [
      ['手机不装软件，安卓手机能当 Windows 或 Linux 电脑的摄像头用吗？', '可以，这正是 Plugcam 的用途。传输画面时，它通过 USB 调试在手机上启动 scrcpy 的摄像头部分，停止后再将其移除。手机上不会安装任何 APK，也不需要 root，只要 Android 12 或更高版本即可。Android 14 及更高版本的手机，如果厂商开启了这一模式（Pixel 已开启），可能还自带 USB 摄像头模式。'],
      ['有没有免费开源的 DroidCam、Iriun、iVCam 或 WO Mic 替代品？', 'Plugcam 就是一个。它以 Apache-2.0 许可开源，提供最高 4K、30 帧/秒的画面，支持的手机可达 60 帧/秒，可通过 USB 或 Wi-Fi 连接，没有水印、没有广告、没有时长限制，也无需账号。从 0.4.0 版开始，它也能传输手机麦克风。参见<a href="#compare">与同类软件对比</a>。'],
      ['哪些软件能用 Plugcam Camera？', '在 Windows 上，DirectShow 开箱即用，支持 Zoom、Discord、Telegram Desktop、OBS、Chrome、Edge 和 Firefox（包括 Google Meet）。在安装到 <code>Program Files</code> 的 Windows 11 电脑上，开启<b>设置 → 视频 → Windows 11 摄像头</b>（仅需一次管理员确认），即可同时通过 Media Foundation 向 Windows 相机、Windows 设置预览、新版 Microsoft Teams 以及其他 Microsoft Store 应用提供 <b>Plugcam Camera</b>。在 Linux 上，Plugcam Camera 是一个 V4L2 设备（<code>v4l2loopback</code>），所以能读取 V4L2 摄像头的软件都能看到它。'],
      ['需要装 OBS 吗？', '不需要。Plugcam 会注册自己的摄像头，桌面视频软件可以直接看到它。如果在 Windows 上只用 scrcpy，就得在 OBS 中捕获它的窗口，再开启 OBS 的虚拟摄像头。'],
      ['Plugcam 能用 Wi-Fi 无线连接吗？', '可以，从 0.2.0 版开始支持。打开“手机和 Wi-Fi”，用开发者选项 → 无线调试中的二维码或六位配对码配对一次手机；或者点击“通过数据线”，把已用数据线连接的手机切换到 Wi-Fi。配对过的手机出现在网络中时会自动连接。通过 Wi-Fi 传输时，画面延迟始终不超过约半秒：Plugcam 会直接跳到最新画面，而不是让延迟不断累积；网络跟不上时还会降低码率。'],
      ['Plugcam 有声音吗？', '有，从 0.4.0 版开始可以传输手机麦克风。点击摄像头按钮旁边的麦克风按钮，或在托盘中切换，就能通过 USB 或 Wi-Fi 只传摄像头（默认）、摄像头加麦克风，或只传麦克风。默认关闭，关闭时没有任何音频开销。在 Windows 上，声音会送入虚拟线缆：Plugcam 会找到你已有的线缆，或按需安装官方 VB-CABLE（1.3 MB），然后在应用里把该线缆的输出选为麦克风（VB-CABLE 对应 <code>CABLE Output</code>）。在 Linux 上，Plugcam 通过 PipeWire 或 PulseAudio 添加 <code>Plugcam Microphone</code> 设备，无需 <code>sudo</code>。它只传输手机麦克风，不传输手机播放的声音；仅麦克风模式支持 Android 11 及以上版本（摄像头采集需要 Android 12 及以上版本）。 详见<a href="{micGuide}">在电脑上使用 Android 手机麦克风（英文）</a>。'],
      ['Plugcam 能在 Linux 上用吗？', '能，从 0.3.0 版开始支持 64 位 Linux，提供 <code>.deb</code> 包、原生 Fedora <code>.rpm</code> 包和 AppImage（参见 <a href="{linuxGuide}">Linux 安装说明</a>）。虚拟摄像头使用 <code>v4l2loopback</code>，Plugcam 可以一键加载它，不会改动你已有的设置（比如 OBS 虚拟摄像头）。视频由 CPU 通过 OpenH264 解码。在 Linux 上，更新不会自动安装：Plugcam 会提醒你并打开发布页面。手机麦克风会通过 PipeWire 或 PulseAudio 显示为 <code>Plugcam Microphone</code>。'],
      ['Plugcam 支持 iPhone 或 macOS 吗？', '不支持，Plugcam 需要安卓手机和装有 Windows 或 Linux 的电脑。在 Mac 上搭配 iPhone，可以直接使用系统内置的连续互通相机。'],
      ['Plugcam 支持哪些安卓手机？', '摄像头采集需要 Android 12 或更高版本（因为 scrcpy 从 Android 12 起才能采集摄像头）；仅麦克风模式支持 Android 11 及以上版本。它基于 OnePlus 11R（Android 15）和 Chrome 开发并测试，其他手机应该也能正常工作。有些手机会列出一些不向第三方应用输出画面的镜头；Plugcam 会发现这种情况，隐藏该镜头并切换到主摄。如果你的手机或软件无法正常工作，请<a href="https://github.com/Qwinty/plugcam/issues">提交 issue</a>，并注明手机型号和软件。在 Plugcam 中，设置 → 诊断 → 保存报告会生成一个可附加的文件。'],
      ['安全吗？', '安全。Plugcam 没有服务器，也没有遥测：视频和声音只从你的手机传到你的电脑。它只会在检查 GitHub 更新时联网（可以关闭），以及在你要求时从 VB-Audio 下载 VB-CABLE。由于 Plugcam 尚未进行代码签名，Windows 可能会提示“Windows 已保护你的电脑”：点击<b>更多信息 → 仍要运行</b>即可。代码已在 <a href="https://github.com/Qwinty/plugcam">GitHub</a> 上开源，<a href="https://github.com/Qwinty/plugcam/blob/main/SECURITY.md">安全政策</a>说明了如何验证下载的文件。'],
      ["Plugcam 是 scrcpy 的图形界面（GUI）吗？", "Plugcam 是一款独立的图形界面桌面应用（GUI），带有实时预览、一键开关摄像头和麦克风、暂停视频、镜头/变焦/裁剪/色彩调节、Wi-Fi 配对与托盘图标，日常使用无需命令行。它在底层仅通过 ADB 运行 <code>scrcpy-server</code> 以实现手机免装 APK 采集，并内置原生 Rust 解码器、DirectShow / Windows 11 Media Foundation / <code>v4l2loopback</code> 虚拟摄像头与虚拟麦克风。"],
    ],
  },

  guides: {
    label: "指南",
    windows: "Windows 安装说明",
    linux: "Linux 安装说明",
    mic: "Android 手机麦克风指南",
    alt: "DroidCam 与 WO Mic 对比",
    trouble: "故障排查与兼容性",
    langNote: "（英文）",
  },

  final: '用你的手机试试看',
  footer: {
    license: 'Plugcam 是基于 <a href="https://github.com/Qwinty/plugcam/blob/main/LICENSE">Apache-2.0</a> 许可的自由软件，作者 Maxim Esipov。基于 <a href="https://github.com/Genymobile/scrcpy">scrcpy</a>、<a href="https://github.com/tshino/softcam">Softcam</a> 和 <a href="https://github.com/cisco/openh264">OpenH264</a> 构建。',
    updated: '更新于 {date}',
    codeSigning: "代码签名政策",
  },
};
