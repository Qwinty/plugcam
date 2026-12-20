<p align="center">
  <img src="../../src-tauri/icons/128x128@2x.png" width="112" height="112" alt="Logotipo de Plugcam">
</p>

<h1 align="center">Plugcam</h1>

<p align="center">
  <b>Aplicación de escritorio gráfica (GUI): tu teléfono Android como webcam y micrófono para Windows y Linux.</b><br>
  USB o Wi-Fi, un botón. Sin app en el teléfono, sin línea de comandos, sin OBS ni marcas de agua.<br>
  Una alternativa gratis y de código abierto a DroidCam, Iriun, iVCam y WO Mic.
</p>

<p align="center">
  <a href="https://github.com/Qwinty/plugcam/releases/latest"><img src="https://img.shields.io/github/v/release/Qwinty/plugcam?include_prereleases&label=download&color=0a64c2" alt="Descargar"></a>
  <a href="https://qwinty.github.io/plugcam/es/"><img src="https://img.shields.io/badge/website-qwinty.github.io-0a64c2" alt="Sitio web"></a>
  <img src="https://img.shields.io/badge/Windows-10%20%7C%2011-0a64c2" alt="Windows 10 y 11">
  <img src="https://img.shields.io/badge/Linux-x86--64-0a64c2" alt="Linux, x86-64">
  <img src="https://img.shields.io/badge/Android-12%2B%20(mic%2011%2B)-3ddc84" alt="Android 12+ (micrófono 11+)">
  <a href="../../LICENSE"><img src="https://img.shields.io/github/license/Qwinty/plugcam?color=555" alt="Licencia: Apache-2.0"></a>
</p>

<p align="center">
  <a href="#primeros-pasos">Primeros pasos</a> ·
  <a href="#documentación">Documentación</a> ·
  <a href="#comparación">Comparación</a> ·
  <a href="#solución-de-problemas">Problemas</a> ·
  <a href="../../README.md#build-from-source">Código y compilación</a>
</p>

<p align="center">
  <a href="../../README.md">English</a> ·
  <a href="README.ru.md">Русский</a> ·
  <a href="README.de.md">Deutsch</a> ·
  <b>Español</b> ·
  <a href="README.fr.md">Français</a> ·
  <a href="README.pt-BR.md">Português</a> ·
  <a href="README.zh-CN.md">简体中文</a> ·
  <a href="README.ja.md">日本語</a>
</p>

<p align="center">
  <img src="https://github.com/user-attachments/assets/210a2276-381a-4d6c-aeb7-60f995049b4e" width="800" alt="Demo de Plugcam: encender la cámara, zoom, recorte, relaciones de aspecto y micrófono del teléfono">
</p>

<details>
<summary>Ver demo completa a 30 fps (0:34)</summary>

https://github.com/user-attachments/assets/6d505b68-8ea7-4996-96c7-9bba302664ec

</details>

<table>
  <tr><td><b>Sin instalar nada en el teléfono</b></td><td>Sin APK ni root: se comunica con Android por depuración USB, ejecuta el servidor de cámara de <a href="https://github.com/Genymobile/scrcpy">scrcpy</a> solo mientras transmites y lo elimina al detenerte.</td></tr>
  <tr><td><b>USB o Wi-Fi</b></td><td>Vincula una vez con código QR o de 6 dígitos, o pulsa <i>Desde el cable</i> para pasar a Wi-Fi. Los teléfonos vinculados se conectan solos, se mantienen fijados, limitan el retraso a ~0,5 s (ajustando la tasa de bits) y reconectan tras cortes breves manteniendo la última imagen.</td></tr>
  <tr><td><b>Webcam virtual de verdad</b></td><td>Registra <b>Plugcam Camera</b> mediante DirectShow en Windows (Zoom, Discord, Telegram Desktop, OBS, Chrome, Edge, Firefox, Google Meet), modo opcional <b>Media Foundation en Windows 11</b> (Cámara de Windows, nuevo Microsoft Teams, apps de Microsoft Store) y V4L2 (<code>v4l2loopback</code>) en Linux.</td></tr>
  <tr><td><b>Micrófono del teléfono incluido</b></td><td>Solo cámara (por defecto, sin carga de audio), cámara + micrófono o solo micrófono, por USB o Wi-Fi. Procesado en Rust con ganancia y limitador suave; usa un cable virtual existente o VB-CABLE en un clic en Windows, y PipeWire/PulseAudio (sin <code>sudo</code>) en Linux.</td></tr>
  <tr><td><b>Hasta 4K y todos los controles</b></td><td>Hasta 4K si la cámara del teléfono lo capta, a 30 fps (o 60 fps si es compatible). H.264 por hardware (y H.265/HEVC opcional en PC Windows compatibles) y OpenH264 en Linux. Pausar vídeo con pantalla neutra, selección de lentes, zoom 1×/2×/5×, recorte, 16:9 / 4:3 / 1:1 / 9:16, rotación, espejo, linterna y color.</td></tr>
  <tr><td><b>Ligero y gratis para siempre</b></td><td>Instalador de 6,6 MB en Windows (4,4 MB <code>.deb</code> en Linux, 5,8 MB <code>.rpm</code> en Fedora); en Windows, 5 MB de RAM en bandeja, menos del 1 % de CPU transmitiendo y transmisión opcional bajo demanda (el teléfono espera hasta que una app abra la cámara). Apache-2.0, sin anuncios, cuenta ni telemetría, 13 idiomas.</td></tr>
</table>

---

## Primeros pasos

### Windows

1. **Instala.** Descarga `Plugcam_x.y.z_x64-setup.exe` de la [última versión](https://github.com/Qwinty/plugcam/releases/latest) y ejecútalo (pide permisos de administrador una vez para registrar la cámara). ¿Prefieres versión portable? Descomprime `Plugcam_x.y.z_x64-portable.zip` y ejecuta `Plugcam.exe` (también pide permisos de administrador una vez en el primer inicio).
2. **Activa la depuración USB** en el teléfono: *Ajustes → Información del teléfono*, toca siete veces *Número de compilación* y luego *Ajustes → Sistema → Opciones para desarrolladores → Depuración USB*. La guía inicial de Plugcam adapta las instrucciones por marca para Samsung, Xiaomi/Redmi/POCO, Google Pixel y OnePlus/OPPO/Realme.
3. **Conecta y enciende.** Conecta el teléfono, toca *Permitir* en él y pulsa **Encender cámara**. En tu app de vídeo elige **Plugcam Camera**. En Windows 11 (instalado en `Program Files`), activa *Ajustes → Vídeo → Cámara para Windows 11* (un aviso UAC) si también necesitas Cámara de Windows, el nuevo Microsoft Teams o apps de Microsoft Store.
4. **Opcional — Wi-Fi.** Abre *Teléfonos y Wi-Fi* en el panel lateral y vincula por código QR o código de 6 dígitos (*Opciones para desarrolladores → Depuración inalámbrica*), o pulsa *Desde el cable* mientras siga conectado. Ambos dispositivos deben estar en la misma red.
5. **Opcional — micrófono del teléfono.** Pulsa el botón del micrófono junto al de la cámara (o cámbialo en la bandeja) para cámara + micrófono o solo micrófono. Plugcam reutiliza un cable virtual que ya tengas (VB-CABLE, Voicemeeter, Steam Streaming Microphone) o instala con un clic el VB-CABLE oficial (1,3 MB) tras verificar la firma Authenticode de VB-Audio, conservando tus dispositivos de audio predeterminados (Windows puede pedir un reinicio una vez). En tu app elige la salida del cable (p. ej., **CABLE Output**). Consulta la [guía del micrófono Android](https://qwinty.github.io/plugcam/android-microphone/).

**SmartScreen y actualizaciones:** el binario de Windows aún no está firmado, así que SmartScreen puede mostrar «Windows protegió su PC» — haz clic en *Más información → Ejecutar de todas formas* o comprueba `SHA256SUMS` según [SECURITY.md](../../SECURITY.md). Plugcam busca actualizaciones en GitHub una vez al día (desactivable en Ajustes); pulsar *Actualizar* descarga, verifica la firma, instala y reinicia tanto la versión instalada como la portable.

### Linux

1. **Instala** un paquete x86-64 de la [última versión](https://github.com/Qwinty/plugcam/releases/latest):
   - **`.deb` (4,4 MB)** para Debian, Ubuntu y derivadas: `sudo apt install ./Plugcam_x.y.z_amd64.deb` (incluye `adb` y reglas de udev).
   - **`.rpm` (5,8 MB)** para Fedora: `sudo dnf install ./Plugcam-x.y.z-1.x86_64.rpm` (instala `android-tools` y reglas de udev).
   - **`.AppImage` (80,8 MB)** incluye WebKitGTK para otras distribuciones: `chmod +x Plugcam_*.AppImage` y ábrelo. Instala `adb` aparte (`sudo apt install adb`, `sudo dnf install android-tools` o `sudo pacman -S android-tools`).
2. **Instala `v4l2loopback`:** `sudo apt install v4l2loopback-dkms` (Arch: `v4l2loopback-dkms` desde Extra con las cabeceras del kernel como `linux-headers`; Fedora: `v4l2loopback` desde RPM Fusion). Si aún no hay cámara virtual cargada, Plugcam muestra **Configurar la cámara virtual → Añadir cámara**; manualmente se carga con `sudo modprobe v4l2loopback devices=1 card_label="Plugcam Camera" exclusive_caps=1`. Si `v4l2loopback` ya está cargado (p. ej., `OBS Virtual Camera`), Plugcam lo deja activo y reutiliza el dispositivo cuando quede libre.
3. **Conecta y enciende.** Activa la depuración USB (*Opciones para desarrolladores → Depuración USB*), conecta el teléfono, toca *Permitir* y pulsa **Encender cámara**. Elige **Plugcam Camera** (o la cámara reutilizada) en tu app de vídeo. La vinculación por Wi-Fi funciona igual que en Windows.
4. **Opcional — micrófono del teléfono.** Pulsa el botón del micrófono junto al de la cámara. No hace falta instalar nada: Plugcam expone **Plugcam Microphone** en espacio de usuario mediante PipeWire (o PulseAudio), sin `sudo` ni DKMS.

En Linux las actualizaciones solo avisan y *Actualizar → Descargar* abre GitHub Releases; instala el nuevo `.deb`/`.rpm` o reemplaza el AppImage tú mismo. La versión de Linux es más reciente y ha tenido menos pruebas que la de Windows. Guía completa: [Linux setup guide](https://qwinty.github.io/plugcam/linux/); notas sobre Secure Boot/MOK, grupo `video`, icono de GNOME y borrado del AppImage en el [README en inglés](../../README.md#linux).

---

## Documentación

| Recurso | Cuándo leerlo |
|---|---|
| [Sitio web de Plugcam](https://qwinty.github.io/plugcam/es/) | Resumen completo y preguntas frecuentes en español (y 10 idiomas más). |
| [Guía de micrófono Android](https://qwinty.github.io/plugcam/android-microphone/) | Configuración de audio en Windows (VB-CABLE) y Linux (PipeWire/PulseAudio) y comparativa con WO Mic / AudioRelay (inglés). |
| [Guía de Linux](https://qwinty.github.io/plugcam/linux/) | `.deb`, `.rpm` vs AppImage, `v4l2loopback`, Secure Boot/MOK, Wayland y permisos (inglés). |
| [SECURITY.md](../../SECURITY.md) | Verificación de sumas (`SHA256SUMS`), actividad de red y reporte de vulnerabilidades. |
| [README en inglés](../../README.md#build-from-source) y [AGENTS.md](../../AGENTS.md) | Arquitectura, compilación desde fuentes, mapa de módulos y contribuciones ([CONTRIBUTING.md](../../CONTRIBUTING.md)). |

---

## Capturas

<table>
  <tr>
    <td><img src="../screenshots/main-dark-es.png" alt="Ventana principal de Plugcam en tema oscuro"></td>
    <td><img src="../screenshots/settings-es.png" alt="Ventana de ajustes de Plugcam en tema claro"></td>
  </tr>
  <tr>
    <td align="center">El tema oscuro sigue al sistema</td>
    <td align="center">Ajustes</td>
  </tr>
  <tr>
    <td><img src="../screenshots/wizard-es.png" alt="Guía inicial de configuración de depuración USB"></td>
    <td><img src="../screenshots/settings-dark-es.png" alt="Ventana de ajustes de Plugcam en tema oscuro"></td>
  </tr>
  <tr>
    <td align="center">Guía inicial</td>
    <td align="center">Ajustes, tema oscuro</td>
  </tr>
</table>

---

## Requisitos y configuración

- **PC:** Windows 10 u 11 (64 bits x86-64) o Linux de 64 bits x86-64 (Ubuntu, Debian, Fedora, Arch y similares) con `v4l2loopback`, `adb` y PipeWire o PulseAudio para el micrófono.
- **Teléfono:** Android 12+ para la cámara (Android 11+ para modo solo micrófono) y cable USB de datos o la misma red Wi-Fi que el PC.
- **Idiomas de la interfaz (13):** English, Deutsch, Español, Français, Italiano, Polski, Português, Türkçe, Українська, Русский, 日本語, 한국어, 简体中文.
- **Archivo de ajustes:** JSON en `%APPDATA%\io.github.plugcam\settings.json` en Windows (`data\settings.json` junto a `Plugcam.exe` en la versión portable) o `$XDG_CONFIG_HOME/io.github.plugcam/settings.json` (normalmente `~/.config/io.github.plugcam/settings.json`) en Linux.

---

## Solución de problemas

| Síntoma | Solución |
|---|---|
| **Teléfono no detectado** | En Windows el controlador USB suele llegar por Windows Update; si falta, instala el [controlador USB de Google](https://developer.android.com/studio/run/win-usb) o el del fabricante. En Linux comprueba que `adb` esté instalado (el `.deb` incluye `adb` y reglas udev; con AppImage instala `adb` aparte — consulta la [guía de Linux](https://qwinty.github.io/plugcam/linux/)). |
| **«Windows protegió su PC» (SmartScreen)** | Compilación aún sin firmar — pulsa *Más información → Ejecutar de todas formas* o verifica `SHA256SUMS` según [SECURITY.md](../../SECURITY.md). |
| **Conflicto con OBS Virtual Camera en Linux** | Detén primero la salida de OBS Virtual Camera; Plugcam deja cargado `v4l2loopback` y reutiliza el dispositivo cuando quede libre. |
| **Ventana en blanco en Linux (NVIDIA / Wayland)** | Ejecuta Plugcam con `WEBKIT_DISABLE_DMABUF_RENDERER=1`. |
| **Una lente no transmite o falla una app** | Plugcam oculta las lentes bloqueadas para apps de terceros y usa la cámara principal. Para otros fallos guarda un informe en **Ajustes → Diagnóstico → Guardar informe** (oculta números de serie y tu carpeta de usuario) y adjúntalo en un [issue](https://github.com/Qwinty/plugcam/issues/new/choose). |

---

## Comparación

Apps comerciales que suelen probarse primero (septiembre de 2026; fila de micrófono verificada en diciembre de 2026). Los planes gratis cambian a menudo, así que cada nombre enlaza a la página oficial.

| | Plugcam | [DroidCam](https://droidcam.app/) | [Iriun](https://iriun.com/) | [iVCam](https://www.e2esoft.com/ivcam/) | [Camo](https://camo.com/pricing) | [Phone Link](https://support.microsoft.com/en-us/windows/apps/phonelink/use-your-mobile-device-s-camera) |
|---|---|---|---|---|---|---|
| App en el teléfono | **ninguna** | sí | sí | sí | sí | Link to Windows |
| Imagen gratis | **hasta 4K, 30 o 60 fps** | 640×480; HD con marca de agua | hasta 4K, con marca de agua | marca de agua; 640×480 tras prueba | hasta 720p | 720p |
| Anuncios | **no** | sí | sí | sí | no | no |
| Conexión | **USB, Wi-Fi** | USB, Wi-Fi | USB, Wi-Fi | USB, Wi-Fi | USB, Wi-Fi | Wi-Fi + Bluetooth |
| Micrófono del móvil | **sí (USB/Wi-Fi, sin anuncios ni límite)** | sí | sí | sí (límites de prueba) | sí (controles de audio: solo macOS) | no |
| Código abierto | **sí, Apache-2.0** | solo cliente de PC | no | no | no | no |
| Descarga Windows | **6,6 MB** | 98 MB | 8,8 MB, necesita .NET Desktop Runtime | ~43 MB | ~475 MB | incluido en Windows 11 |

Dos opciones sin app que quizá ya tengas: Android 14+ puede incluir modo webcam USB si el fabricante lo activó (los Pixel lo tienen), y [scrcpy](https://github.com/Genymobile/scrcpy) muestra la cámara en una ventana (en Windows requiere OBS para exponerla como webcam).

<details>
<summary>Comparación con otros proyectos de código abierto (Telescope, Owlmic, VCamdroid, Android Webcam Project, BestCam, scrcpy)</summary>

Comprobado con el README de cada proyecto en diciembre de 2026. Otros cubren versiones más antiguas de Android, Google Play o efectos de audio; Plugcam apuesta por una interfaz gráfica sencilla y ligera para Windows y Linux sin instalar nada en el teléfono ni usar OBS.

| | Plugcam | [Telescope](https://github.com/LunarKittyy/Telescope) | [Owlmic](https://github.com/diveshpatil9104/owlmic) | [VCamdroid](https://github.com/darusc/VCamdroid) | [Android Webcam Project](https://github.com/soubhagyajit/Android-Webcam-Project) | [BestCam](https://github.com/OneLimeStudio/BestCam) (alfa) | [scrcpy](https://github.com/Genymobile/scrcpy) |
|---|---|---|---|---|---|---|---|
| App en el teléfono | **ninguna** | APK (o cámara en navegador) | APK | APK | app (Google Play) | APK | ninguna |
| Webcam virtual | DirectShow (Win) + MF opcional (Win 11), v4l2loopback (Linux) | MF (Win 11), DirectShow (Win 10), v4l2loopback (Linux) | MF (Win 11), DirectShow (Win 10), v4l2loopback (Linux) | DirectShow (Windows) | DirectShow (Windows) | Media Foundation (Win 11 22H2+) | vía OBS (Win); v4l2loopback (Linux) |
| Micrófono del teléfono | **sí** (VB-CABLE / PipeWire) | sí | sí (WASAPI / PipeWire, RNNoise) | no | no | no | audio al PC (requiere cable virtual) |
| Conexión | USB, Wi-Fi | USB, Wi-Fi | USB, Wi-Fi, Bluetooth (audio, Windows) | USB, Wi-Fi | USB, Wi-Fi | USB | USB, Wi-Fi |
| Android | 12+ (micrófono: 11+) | 8.0+ (o iPhone en navegador) | 8.0+ | 7.0+ | 8.0+ | 8.0+ | 12+ para cámara |
| En el PC | **GUI sencilla de un botón** con vista previa, controles y guía inicial (Win + Linux) | GUI completa con controles Pro y plugins (Win + Linux) | GUI en Windows; CLI y diálogos en Linux | GUI básica (Windows) | GUI (Windows) | app de bandeja Windows (alfa) | CLI; solo ventana de vídeo |
| Instalación | instalador/zip Win (autoactualiza); `.deb`/`.rpm`/AppImage en Linux | instalador/zip Win; AppImage/tar.gz en Linux | instalador Win; `.deb`/`.rpm`/AppImage en Linux | zip + `install.bat` (admin) | instalador Windows | zip, sin instalador | zip o winget |
| Licencia | Apache-2.0 | AGPL-3.0 | MIT | MIT | GPL-3.0 | GPL-2.0 | Apache-2.0 |

</details>

### Rendimiento

Plugcam es una app nativa en Rust con una pequeña cámara virtual en C++ y WebView2 del sistema ([Tauri](https://tauri.app), sin Chromium integrado). La decodificación, recorte, color y salida de vídeo permanecen en Rust; al cerrar a la bandeja, WebView2 se apaga por completo.

Medido en Windows 11 (Ryzen 7 8845HS / Radeon 780M, OnePlus 11R a 1080p30), contando Plugcam y todos sus procesos de WebView2, media de un minuto con [`scripts/measure.ps1`](../../scripts/measure.ps1) (conjunto de trabajo privado y porcentaje de 16 hilos, como en el Administrador de tareas; el `adb` compartido suma ~2 MB):

| Estado | Memoria | CPU |
|---|---|---|
| En la bandeja | **5 MB** | 0 % |
| Ventana abierta, cámara apagada | 80 MB | 0 % |
| Transmitiendo 1080p30, en la bandeja | 75 MB | **0,4 %** |
| Transmitiendo 1080p30, ventana abierta con vista previa | 199 MB | 3,4 % |

---

## Preguntas frecuentes

### ¿Puedo usar mi móvil Android como webcam en Windows o Linux sin instalar ninguna app en el teléfono?

Sí. Plugcam inicia en el teléfono el servidor de cámara de `scrcpy` mediante depuración USB mientras transmites y lo elimina al detenerte. No se instala ningún APK ni hace falta root; solo necesitas Android 12+ (en Android 14+ algunos teléfonos como los Pixel incluyen también un modo webcam USB nativo). Consulta [Primeros pasos](#primeros-pasos).

### ¿Hay alguna alternativa gratis y de código abierto a DroidCam, Iriun o iVCam?

Sí: Plugcam es de código abierto bajo Apache-2.0 y ofrece hasta 4K a 30 fps (o 60 fps en teléfonos compatibles) más el micrófono del móvil, por USB o Wi-Fi, sin marcas de agua, anuncios, límite de tiempo ni cuenta. Consulta [Comparación](#comparación).

### ¿Puedo usar mi teléfono Android como micrófono para el PC?

Sí. Envía el micrófono del teléfono con la cámara o por separado (Android 11+ en modo solo micrófono), por USB o Wi-Fi. En Windows usa un cable virtual existente o instala VB-CABLE (1,3 MB; elige **CABLE Output** en tus apps); en Linux crea **Plugcam Microphone** vía PipeWire o PulseAudio sin `sudo`. Solo transmite el micrófono, no el audio que reproduce el móvil. Ver [guía de micrófono Android](https://qwinty.github.io/plugcam/android-microphone/).

### ¿Qué apps pueden usar Plugcam Camera?

En Windows, DirectShow funciona directamente en Zoom, Discord, Telegram Desktop, OBS, Chrome, Edge, Firefox y llamadas web como Google Meet. En Windows 11 instalado en `Program Files`, activa **Ajustes → Vídeo → Cámara para Windows 11** (un aviso UAC) para exponer **Plugcam Camera** mediante Windows Media Foundation en Cámara de Windows, la vista previa de Configuración de Windows, el nuevo Microsoft Teams y otras apps de Microsoft Store. En Linux la ven las apps compatibles con V4L2 (`v4l2loopback`).

### ¿Hace falta OBS?

No. Plugcam registra su propia cámara virtual, así que las apps de vídeo ven **Plugcam Camera** directamente sin capturar ninguna ventana en OBS.

### ¿Plugcam funciona con iPhone o en macOS?

No — Plugcam es para teléfonos Android con PC Windows o Linux. En un Mac con iPhone la Cámara de Continuidad ya viene integrada.

### ¿Con qué móviles Android funciona?

La cámara requiere Android 12+ (requisito de scrcpy); el modo solo micrófono funciona desde Android 11+. Desarrollado y probado principalmente en un OnePlus 11R (Android 15) con Chrome; otros móviles con Android 12+ deberían funcionar igual. Si el tuyo falla, abre un informe de compatibilidad en [Issues](https://github.com/Qwinty/plugcam/issues/new/choose).

### ¿Es Plugcam una interfaz gráfica (GUI) para scrcpy?

Plugcam es una aplicación de escritorio gráfica (GUI) independiente con vista previa en vivo, botones para cámara y micrófono, pausa de vídeo, controles de lente, zoom, recorte y color, vinculación Wi-Fi e icono en la bandeja: no hace falta usar la terminal en el día a día. Internamente usa `scrcpy-server` por ADB para capturar sin APK y añade su propio decodificador nativo en Rust, cámara virtual DirectShow / Windows 11 Media Foundation / `v4l2loopback` y micrófono virtual.

### ¿Es seguro Plugcam?

Sí: Plugcam no tiene servidores ni telemetría, así que el vídeo y el audio permanecen entre tu teléfono y tu PC. Solo accede a internet para la comprobación diaria opcional de actualizaciones en GitHub y, si lo pides en Windows, para descargar VB-CABLE de VB-Audio. Como la versión de Windows aún no está firmada, SmartScreen puede advertirlo; el código está abierto en GitHub y puedes verificar `SHA256SUMS` en [SECURITY.md](../../SECURITY.md).

---

## Privacidad y seguridad

Plugcam no tiene servidores ni telemetría: el vídeo y el sonido no salen del cable ni de tu red local. Sus únicas conexiones externas son la comprobación diaria opcional de versiones en GitHub (desactivable en Ajustes) y, en Windows solo cuando lo solicitas, la descarga oficial de VB-CABLE desde VB-Audio. Verificación de sumas, SmartScreen y reporte de vulnerabilidades en [SECURITY.md](../../SECURITY.md).

## Licencia y desarrollo

Licencia: [Apache-2.0](../../LICENSE). Componentes de terceros: [THIRD_PARTY_NOTICES.md](../../THIRD_PARTY_NOTICES.md). Cómo funciona, compilación desde el código fuente y mapa del repositorio en el [README en inglés](../../README.md#build-from-source) y [AGENTS.md](../../AGENTS.md).
