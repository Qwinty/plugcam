<p align="center">
  <img src="../../src-tauri/icons/128x128@2x.png" width="112" height="112" alt="Логотип Plugcam">
</p>

<h1 align="center">Plugcam</h1>

<p align="center">
  <b>Графическое десктопное приложение (GUI): Android-телефон как веб-камера и микрофон для Windows и Linux.</b><br>
  USB или Wi-Fi, одна кнопка. Без приложения на телефоне, без командной строки, без OBS и водяных знаков.<br>
  Бесплатная альтернатива DroidCam, Iriun, iVCam и WO Mic с открытым кодом.
</p>

<p align="center">
  <a href="https://github.com/Qwinty/plugcam/releases/latest"><img src="https://img.shields.io/github/v/release/Qwinty/plugcam?include_prereleases&label=download&color=0a64c2" alt="Скачать"></a>
  <a href="https://qwinty.github.io/plugcam/ru/"><img src="https://img.shields.io/badge/website-qwinty.github.io-0a64c2" alt="Сайт"></a>
  <img src="https://img.shields.io/badge/Windows-10%20%7C%2011-0a64c2" alt="Windows 10 и 11">
  <img src="https://img.shields.io/badge/Linux-x86--64-0a64c2" alt="Linux, x86-64">
  <img src="https://img.shields.io/badge/Android-12%2B%20(mic%2011%2B)-3ddc84" alt="Android 12+ (микрофон 11+)">
  <a href="../../LICENSE"><img src="https://img.shields.io/github/license/Qwinty/plugcam?color=555" alt="Лицензия: Apache-2.0"></a>
</p>

<p align="center">
  <a href="#как-начать">Как начать</a> ·
  <a href="#документация">Документация</a> ·
  <a href="#сравнение-с-другими">Сравнение</a> ·
  <a href="#решение-проблем">Проблемы</a> ·
  <a href="../../README.md#build-from-source">Сборка и код</a>
</p>

<p align="center">
  <a href="../../README.md">English</a> ·
  <b>Русский</b> ·
  <a href="README.de.md">Deutsch</a> ·
  <a href="README.es.md">Español</a> ·
  <a href="README.fr.md">Français</a> ·
  <a href="README.pt-BR.md">Português</a> ·
  <a href="README.zh-CN.md">简体中文</a> ·
  <a href="README.ja.md">日本語</a>
</p>

<p align="center">
  <img src="https://github.com/user-attachments/assets/210a2276-381a-4d6c-aeb7-60f995049b4e" width="800" alt="Демо Plugcam: включение камеры, зум, кадрирование, соотношения сторон и микрофон телефона">
</p>

<details>
<summary>Смотреть полное демо в 30 fps (0:34)</summary>

https://github.com/user-attachments/assets/6d505b68-8ea7-4996-96c7-9bba302664ec

</details>

<table>
  <tr><td><b>На телефон ничего не ставится</b></td><td>Без APK и без root: Plugcam работает через отладку по USB, запускает на телефоне сервер камеры <a href="https://github.com/Genymobile/scrcpy">scrcpy</a> только на время трансляции и удаляет его после остановки.</td></tr>
  <tr><td><b>USB или Wi-Fi</b></td><td>Подключите телефон один раз по QR-коду или шестизначному коду либо нажмите <i>С кабеля</i> для перехода на Wi-Fi. Подключённые телефоны соединяются сами, остаются закреплёнными, держат задержку до ~0,5 с (снижая битрейт при слабой сети) и переподключаются на коротких обрывах с сохранением последнего кадра.</td></tr>
  <tr><td><b>Настоящая виртуальная камера</b></td><td>Регистрирует <b>Plugcam Camera</b> через DirectShow в Windows (Zoom, Discord, Telegram Desktop, OBS, Chrome, Edge, Firefox, Google Meet), опциональный режим <b>Windows 11 Media Foundation</b> («Камера» Windows, новый Microsoft Teams, приложения из Store) и V4L2 (<code>v4l2loopback</code>) в Linux.</td></tr>
  <tr><td><b>Микрофон телефона в комплекте</b></td><td>Только камера (по умолчанию, без нагрузки от звука), камера + микрофон или только микрофон, по USB или Wi-Fi. Обработка голоса в Rust с усилением и мягким лимитером; в Windows используется существующий виртуальный кабель или установка VB-CABLE в один клик, в Linux — PipeWire/PulseAudio без <code>sudo</code>.</td></tr>
  <tr><td><b>До 4K и все нужные настройки</b></td><td>До 4K, если камера телефона так снимает, при 30 кадрах/с (или 60 кадрах/с на подходящих телефонах). Аппаратное декодирование H.264 (и опциональный H.265/HEVC на поддерживаемых ПК с Windows) и OpenH264 в Linux. Пауза видео с нейтральной заставкой, выбор объектива, зум 1×/2×/5×, кадрирование, форматы 16:9 / 4:3 / 1:1 / 9:16, поворот, зеркало, фонарик и цвет.</td></tr>
  <tr><td><b>Лёгкий и бесплатно навсегда</b></td><td>6,6 МБ установщик для Windows (4,4 МБ <code>.deb</code> для Linux, 5,8 МБ <code>.rpm</code> для Fedora); в Windows — 5 МБ памяти в трее, меньше 1% ЦП при трансляции и опциональная трансляция по запросу (телефон ждёт в трее, пока камеру не откроет приложение). Apache-2.0, без рекламы, аккаунтов и телеметрии, 13 языков интерфейса.</td></tr>
</table>

---

## Как начать

### Windows

1. **Установите.** Скачайте `Plugcam_x.y.z_x64-setup.exe` со [страницы последнего выпуска](https://github.com/Qwinty/plugcam/releases/latest) и запустите (один раз запросит права администратора для регистрации камеры). Не хотите устанавливать? Распакуйте `Plugcam_x.y.z_x64-portable.zip` и запустите `Plugcam.exe` (при первом запуске также один раз запросит права администратора).
2. **Включите отладку по USB** на телефоне: *Настройки → О телефоне*, семь раз нажмите *Номер сборки*, затем *Настройки → Система → Для разработчиков → Отладка по USB*. Мастер первого запуска подстраивает подсказки под марку телефона (Samsung, Xiaomi/Redmi/POCO, Google Pixel, OnePlus/OPPO/Realme).
3. **Подключите и запустите.** Подключите телефон, нажмите на нём *Разрешить* и нажмите **Включить камеру**. В программе видеосвязи выберите **Plugcam Camera**. В Windows 11 (при установке в `Program Files`) включите *Настройки → Видео → Камера для Windows 11* (один запрос UAC), если камера нужна также в «Камере» Windows, новом Microsoft Teams или приложениях Microsoft Store.
4. **По желанию — Wi-Fi.** Откройте *Телефоны и Wi-Fi* в боковой панели и подключите телефон по QR-коду или коду подключения (*Для разработчиков → Отладка по Wi-Fi*) либо нажмите *С кабеля*, пока телефон подключён. Телефон и ПК должны быть в одной сети.
5. **По желанию — микрофон телефона.** Нажмите кнопку микрофона рядом с кнопкой камеры (или переключите его в трее) и выберите «камера и микрофон» или «только микрофон». Plugcam использует уже установленный виртуальный кабель (VB-CABLE, Voicemeeter, Steam Streaming Microphone) или по запросу ставит официальный VB-CABLE (1,3 МБ) после проверки цифровой подписи Authenticode от VB-Audio, не меняя устройства по умолчанию (Windows может один раз попросить перезагрузку). В программе видеосвязи выберите выход кабеля, например **CABLE Output**. Подробнее — в [гайде по микрофону Android](https://qwinty.github.io/plugcam/android-microphone/).

**SmartScreen и обновления:** установщик пока не подписан, поэтому SmartScreen может показать «Система Windows защитила ваш компьютер» — нажмите *Подробнее → Выполнить в любом случае* или проверьте `SHA256SUMS` по [SECURITY.md](../../SECURITY.md). Раз в день Plugcam проверяет обновления на GitHub (отключается в настройках); нажатие *Обновить* скачивает выпуск, проверяет подпись, устанавливает и перезапускает как установленную, так и портативную версию.

### Linux

1. **Установите** пакет x86-64 со [страницы последнего выпуска](https://github.com/Qwinty/plugcam/releases/latest):
   - **`.deb` (4,4 МБ)** для Debian, Ubuntu и родственных систем: `sudo apt install ./Plugcam_x.y.z_amd64.deb` (поставит Plugcam вместе с `adb` и правилами udev).
   - **`.rpm` (5,8 МБ)** для Fedora: `sudo dnf install ./Plugcam-x.y.z-1.x86_64.rpm` (подтянет `android-tools` и правила udev).
   - **`.AppImage` (80,8 МБ)** включает WebKitGTK для остальных дистрибутивов: `chmod +x Plugcam_*.AppImage` и запустите. Установите `adb` отдельно (`sudo apt install adb`, `sudo dnf install android-tools` или `sudo pacman -S android-tools`).
2. **Установите `v4l2loopback`:** `sudo apt install v4l2loopback-dkms` (в Arch — `v4l2loopback-dkms` из Extra вместе с заголовками ядра, например `linux-headers`; в Fedora — `v4l2loopback` из RPM Fusion). Если виртуальной камеры ещё нет, Plugcam покажет карточку **Настроить виртуальную камеру → Добавить камеру**; вручную модуль загружается командой `sudo modprobe v4l2loopback devices=1 card_label="Plugcam Camera" exclusive_caps=1`. Если `v4l2loopback` уже загружен (например, `OBS Virtual Camera`), Plugcam оставляет его работать и использует это устройство, когда оно свободно.
3. **Подключите и запустите.** Включите отладку по USB (*Для разработчиков → Отладка по USB*), подключите телефон, нажмите *Разрешить* и нажмите **Включить камеру**. Выберите **Plugcam Camera** (или переиспользованную виртуальную камеру) в программе видеосвязи. Wi-Fi работает так же, как в Windows.
4. **По желанию — микрофон телефона.** Нажмите кнопку микрофона рядом с кнопкой камеры. Ставить ничего не нужно: Plugcam создаёт устройство **Plugcam Microphone** в пространстве пользователя через PipeWire (или PulseAudio) без `sudo` и DKMS.

В Linux обновления только уведомляют: *Обновить → Скачать* открывает страницу выпуска на GitHub; установите новый `.deb`/`.rpm` или замените AppImage вручную. Версия для Linux новее и тестировалась меньше, чем версия для Windows. Подробное руководство: [Linux setup guide](https://qwinty.github.io/plugcam/linux/), а замечания по Secure Boot/MOK, группе `video`, значку GNOME и удалению AppImage — в [английском README](../../README.md#linux).

---

## Документация

| Раздел | Когда открывать |
|---|---|
| [Сайт Plugcam](https://qwinty.github.io/plugcam/ru/) | Полный обзор возможностей и FAQ на русском (и ещё 10 языках). |
| [Гайд по микрофону Android](https://qwinty.github.io/plugcam/android-microphone/) | Настройка микрофона телефона в Windows (VB-CABLE) и Linux (PipeWire/PulseAudio), сравнение с WO Mic и AudioRelay (на английском). |
| [Гайд по Linux](https://qwinty.github.io/plugcam/linux/) | `.deb`, `.rpm` и AppImage, `v4l2loopback`, Secure Boot/MOK, Wayland и права доступа (на английском). |
| [SECURITY.md](../../SECURITY.md) | Проверка контрольных сумм (`SHA256SUMS`), сетевая активность и сообщения об уязвимостях. |
| [Английский README](../../README.md#build-from-source) и [AGENTS.md](../../AGENTS.md) | Устройство программы, сборка из исходников, карта модулей и участие в разработке ([CONTRIBUTING.md](../../CONTRIBUTING.md)). |

---

## Скриншоты

<table>
  <tr>
    <td><img src="../screenshots/main-dark-ru.png" alt="Главное окно Plugcam в тёмной теме"></td>
    <td><img src="../screenshots/settings-ru.png" alt="Окно настроек Plugcam в светлой теме"></td>
  </tr>
  <tr>
    <td align="center">Тёмная тема следует за системой</td>
    <td align="center">Настройки</td>
  </tr>
  <tr>
    <td><img src="../screenshots/wizard-ru.png" alt="Мастер первого запуска с инструкцией по отладке по USB"></td>
    <td><img src="../screenshots/settings-dark-ru.png" alt="Окно настроек Plugcam в тёмной теме"></td>
  </tr>
  <tr>
    <td align="center">Мастер первого запуска</td>
    <td align="center">Настройки, тёмная тема</td>
  </tr>
</table>

---

## Что нужно и где настройки

- **ПК:** Windows 10 или 11 (64-бит, x86-64) либо 64-битный Linux (x86-64: Ubuntu, Debian, Fedora, Arch и аналоги) с `v4l2loopback`, `adb` и PipeWire или PulseAudio для микрофона.
- **Телефон:** Android 12+ для камеры (Android 11+ для режима «только микрофон»), USB-кабель с передачей данных или общая с ПК сеть Wi-Fi.
- **Языки интерфейса (13):** English, Deutsch, Español, Français, Italiano, Polski, Português, Türkçe, Українська, Русский, 日本語, 한국어, 简体中文.
- **Файл настроек:** JSON в `%APPDATA%\io.github.plugcam\settings.json` в Windows (`data\settings.json` рядом с `Plugcam.exe` в портативной версии) или `$XDG_CONFIG_HOME/io.github.plugcam/settings.json` (обычно `~/.config/io.github.plugcam/settings.json`) в Linux.

---

## Решение проблем

| Симптом | Что делать |
|---|---|
| **Телефон не обнаруживается** | В Windows драйвер USB обычно приходит через Центр обновления Windows; если нет, установите [USB-драйвер Google](https://developer.android.com/studio/run/win-usb) или драйвер производителя. В Linux убедитесь, что установлен `adb` (в `.deb` он включён с правилами udev; для AppImage ставьте `adb` отдельно — см. [гайд по Linux](https://qwinty.github.io/plugcam/linux/)). |
| **«Система Windows защитила ваш компьютер» (SmartScreen)** | Сборка пока без подписи кода — нажмите *Подробнее → Выполнить в любом случае* или проверьте `SHA256SUMS` по [SECURITY.md](../../SECURITY.md). |
| **Конфликт с OBS Virtual Camera в Linux** | Сначала остановите вывод OBS Virtual Camera: Plugcam оставляет `v4l2loopback` загруженным и подхватывает устройство, когда оно свободно. |
| **Пустое окно в Linux (NVIDIA / Wayland)** | Запустите Plugcam с переменной `WEBKIT_DISABLE_DMABUF_RENDERER=1`. |
| **Объектив не отдаёт видео или программа не работает** | Plugcam сам скрывает недоступные сторонним программам объективы и переключается на основной. Для остальных проблем сохраните отчёт через **Настройки → Диагностика → Сохранить отчёт** (скрывает серийники и папку пользователя) и приложите к [issue](https://github.com/Qwinty/plugcam/issues/new/choose). |

---

## Сравнение с другими

Приложения, которые обычно пробуют первыми (сентябрь 2026; строка про микрофон проверена в декабре 2026). Бесплатные тарифы часто меняются, поэтому каждое название ведёт на сайт разработчика.

| | Plugcam | [DroidCam](https://droidcam.app/) | [Iriun](https://iriun.com/) | [iVCam](https://www.e2esoft.com/ivcam/) | [Camo](https://camo.com/pricing) | [Phone Link](https://support.microsoft.com/en-us/windows/apps/phonelink/use-your-mobile-device-s-camera) |
|---|---|---|---|---|---|---|
| Приложение на телефоне | **не нужно** | да | да | да | да | Link to Windows |
| Бесплатная картинка | **до 4K, 30 или 60 кадров/с** | 640×480; в HD водяной знак | до 4K, с водяным знаком | водяной знак; 640×480 после пробного периода | до 720p | 720p |
| Реклама | **нет** | есть | есть | есть | нет | нет |
| Подключение | **USB, Wi-Fi** | USB, Wi-Fi | USB, Wi-Fi | USB, Wi-Fi | USB, Wi-Fi | Wi-Fi + Bluetooth |
| Микрофон телефона | **да (USB или Wi-Fi, без рекламы и лимитов)** | да | да | да (лимиты пробного периода) | да (настройки звука: только macOS) | нет |
| Открытый код | **да, Apache-2.0** | только клиент для ПК | нет | нет | нет | нет |
| Загрузка для Windows | **6,6 МБ** | 98 МБ | 8,8 МБ, нужен .NET Desktop Runtime | около 43 МБ | около 475 МБ | встроено в Windows 11 |

Два варианта без приложения, которые уже могут быть у вас: Android 14+ иногда умеет работать как USB-веб-камера сам (на Pixel этот режим включён), а [scrcpy](https://github.com/Genymobile/scrcpy) показывает камеру в окне (в Windows для превращения окна в веб-камеру нужен OBS).

<details>
<summary>Сравнение с другими открытыми проектами (Telescope, Owlmic, VCamdroid, Android Webcam Project, BestCam, scrcpy)</summary>

Сверено с README каждого проекта в декабре 2026 года. Другие проекты поддерживают более старые версии Android, публикацию в Google Play или аудиоэффекты; Plugcam делает ставку на простой, лёгкий GUI для Windows и Linux без приложения на телефоне и без OBS.

| | Plugcam | [Telescope](https://github.com/LunarKittyy/Telescope) | [Owlmic](https://github.com/diveshpatil9104/owlmic) | [VCamdroid](https://github.com/darusc/VCamdroid) | [Android Webcam Project](https://github.com/soubhagyajit/Android-Webcam-Project) | [BestCam](https://github.com/OneLimeStudio/BestCam) (альфа) | [scrcpy](https://github.com/Genymobile/scrcpy) |
|---|---|---|---|---|---|---|---|
| Приложение на телефоне | **не нужно** | APK (или камера в браузере) | APK | APK | приложение (Google Play) | APK | не нужно |
| Виртуальная веб-камера | DirectShow (Win) + опционально MF (Win 11), v4l2loopback (Linux) | MF (Win 11), DirectShow (Win 10), v4l2loopback (Linux) | MF (Win 11), DirectShow (Win 10), v4l2loopback (Linux) | DirectShow (Windows) | DirectShow (Windows) | Media Foundation (Win 11 22H2+) | через OBS в Windows; v4l2loopback в Linux |
| Микрофон телефона | **да** (VB-CABLE / PipeWire) | да | да (WASAPI / PipeWire, RNNoise) | нет | нет | нет | звук на ПК (для микрофона нужен кабель) |
| Подключение | USB, Wi-Fi | USB, Wi-Fi | USB, Wi-Fi, Bluetooth (аудио, Windows) | USB, Wi-Fi | USB, Wi-Fi | USB | USB, Wi-Fi |
| Android | 12+ (микрофон: 11+) | 8.0+ (или iPhone через браузер) | 8.0+ | 7.0+ | 8.0+ | 8.0+ | 12+ для камеры |
| На компьютере | **простой GUI с одной кнопкой**, превью, настройками и мастером запуска (Win + Linux) | расширенный GUI с Pro-настройками и плагинами (Win + Linux) | GUI-окно в Windows; CLI и диалоги в Linux | базовый GUI (Windows) | GUI (Windows) | трей-приложение Windows (альфа) | CLI; окно только с видео |
| Установка | установщик/архив Win (автообновления); `.deb`/`.rpm`/AppImage для Linux | установщик/архив Win; AppImage/tar.gz для Linux | установщик Win; `.deb`/`.rpm`/AppImage для Linux | архив + `install.bat` (админ) | установщик Windows | архив без установщика | архив или winget |
| Лицензия | Apache-2.0 | AGPL-3.0 | MIT | MIT | GPL-3.0 | GPL-2.0 | Apache-2.0 |

</details>

### Производительность

Plugcam — нативное приложение на Rust с небольшой виртуальной камерой на C++ и системным WebView2 ([Tauri](https://tauri.app), без встроенного Chromium). Декодирование, кадрирование, цвет и вывод в камеру работают в Rust; при сворачивании в трей WebView2 полностью закрывается.

Замеры в Windows 11 (Ryzen 7 8845HS / Radeon 780M, OnePlus 11R в 1080p30), с учётом Plugcam и всех его процессов WebView2, среднее за минуту по [`scripts/measure.ps1`](../../scripts/measure.ps1) (частный рабочий набор и доля всех 16 потоков, как в Диспетчере задач; общий `adb` добавляет ~2 МБ):

| Состояние | Память | ЦП |
|---|---|---|
| В трее | **5 МБ** | 0% |
| Окно открыто, камера выключена | 80 МБ | 0% |
| Трансляция 1080p30, в трее | 75 МБ | **0,4%** |
| Трансляция 1080p30, окно открыто с превью | 199 МБ | 3,4% |

---

## Частые вопросы

### Можно ли использовать Android-телефон как веб-камеру на Windows или Linux без приложения на телефоне?

Да. На время трансляции Plugcam запускает на телефоне сервер камеры `scrcpy` через отладку по USB, а после остановки удаляет его. APK не ставится, root не нужен, требуется Android 12+ (на Android 14+ также бывает встроенный режим USB-веб-камеры, например на Pixel). См. [Как начать](#как-начать).

### Есть ли бесплатный аналог DroidCam, Iriun или iVCam с открытым кодом?

Да — Plugcam открыт под лицензией Apache-2.0, даёт до 4K при 30 кадрах/с (или 60 кадрах/с на подходящих телефонах) и микрофон телефона, по USB или Wi-Fi, без водяных знаков, рекламы, лимитов и аккаунта. См. [Сравнение с другими](#сравнение-с-другими).

### Можно ли использовать Android-телефон как микрофон для ПК?

Да. Передавайте микрофон телефона вместе с камерой или отдельно (Android 11+ для режима «только микрофон»), по USB или Wi-Fi. В Windows звук идёт в существующий виртуальный кабель или официальный VB-CABLE (1,3 МБ, выбирайте **CABLE Output** в приложениях); в Linux создаётся **Plugcam Microphone** через PipeWire или PulseAudio без `sudo`. Передаётся только микрофон, не звук с телефона. Подробнее: [гайд по микрофону Android](https://qwinty.github.io/plugcam/android-microphone/).

### В каких программах работает Plugcam Camera?

В Windows камера через DirectShow сразу работает в Zoom, Discord, Telegram Desktop, OBS, Chrome, Edge, Firefox и веб-звонках вроде Google Meet. В Windows 11 при установке в `Program Files` включите **Настройки → Видео → Камера для Windows 11** (один запрос UAC), чтобы **Plugcam Camera** была доступна через Windows Media Foundation в «Камере» Windows, предпросмотре Параметров Windows, новом Microsoft Teams и других приложениях Microsoft Store. В Linux камеру видят программы, читающие V4L2 (`v4l2loopback`).

### Нужен ли OBS?

Нет. Plugcam регистрирует собственную виртуальную камеру, и программы видеосвязи видят **Plugcam Camera** напрямую, без захвата окна в OBS.

### Работает ли Plugcam с iPhone или на macOS?

Нет — Plugcam работает с Android-телефонами и ПК на Windows или Linux. На Mac с iPhone встроена «Камера Continuity».

### Какие Android-телефоны подходят?

Для камеры нужен Android 12+ (требование scrcpy), режим «только микрофон» работает с Android 11+. Программа разработана и проверена в основном на OnePlus 11R (Android 15) и Chrome; другие телефоны с Android 12+ должны работать так же. Если ваш не работает — создайте отчёт о совместимости в [Issues](https://github.com/Qwinty/plugcam/issues/new/choose).

### Plugcam — это графическая оболочка (GUI) для scrcpy?

Plugcam — самостоятельное графическое десктопное приложение (GUI) с окном предпросмотра, одной кнопкой для камеры и микрофона, паузой видео, настройками объектива, зума, кропа и цвета, Wi-Fi-подключением и иконкой в трее — командная строка в работе не нужна. Под капотом он запускает `scrcpy-server` по ADB только для захвата без APK и добавляет собственный декодер на Rust, виртуальную камеру DirectShow / Windows 11 Media Foundation / `v4l2loopback` и виртуальный микрофон.

### Безопасен ли Plugcam?

Да: у Plugcam нет серверов и телеметрии, видео и звук идут только между вашим телефоном и ПК. В сеть он выходит лишь для необязательной ежедневной проверки обновлений на GitHub и, только по вашему запросу в Windows, для загрузки VB-CABLE с сайта VB-Audio. Из-за отсутствия подписи кода Windows может показать предупреждение SmartScreen; исходный код открыт на GitHub, а проверка `SHA256SUMS` описана в [SECURITY.md](../../SECURITY.md).

---

## Конфиденциальность и безопасность

Plugcam не использует серверы и не собирает телеметрию: видео и звук не покидают кабель или вашу локальную сеть. Единственные сетевые запросы — опциональная ежедневная проверка выпусков на GitHub (отключается в настройках) и загрузка официального VB-CABLE в Windows только по вашему запросу. Проверка контрольных сумм, подробности про SmartScreen и порядок сообщения об уязвимостях — в [SECURITY.md](../../SECURITY.md).

## Лицензия и разработка

Лицензия: [Apache-2.0](../../LICENSE). Сторонние компоненты: [THIRD_PARTY_NOTICES.md](../../THIRD_PARTY_NOTICES.md). Устройство программы, сборка из исходников и карта кода — в [английском README](../../README.md#build-from-source) и [AGENTS.md](../../AGENTS.md).
