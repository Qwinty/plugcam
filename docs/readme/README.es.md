<p align="center">
  <img src="../../src-tauri/icons/128x128@2x.png" width="112" height="112" alt="">
</p>

<h1 align="center">Plugcam</h1>

<p align="center">
  <b>Tu teléfono Android como webcam y micrófono para Windows y Linux.</b><br>
  USB o Wi-Fi, un botón. Sin app en el teléfono, sin OBS, sin marcas de agua.<br>
  Una alternativa gratis y de código abierto a DroidCam, Iriun e iVCam.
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

## Por qué Plugcam

- **No hay que instalar nada en el teléfono.** Plugcam habla con el teléfono mediante la depuración USB y ejecuta en él la parte de cámara de [scrcpy](https://github.com/Genymobile/scrcpy) mientras transmites.
- **USB o Wi-Fi.** Vincula el teléfono una vez con un código QR o un código de seis dígitos, o pasa a Wi-Fi con un clic un teléfono conectado por cable. Después, Plugcam se conecta solo cuando el teléfono está en la red, espera al teléfono que elegiste en lugar de cambiar a otro y vuelve a conectarse si la red cae un momento mientras las apps mantienen la última imagen.
- **Una webcam de verdad para Windows y Linux.** «Plugcam Camera» aparece junto a tus otras cámaras en los programas y navegadores: mediante DirectShow en Windows (Zoom, Discord, Telegram Desktop, OBS, Chrome, Edge, Firefox y llamadas web como Google Meet) y mediante V4L2 (`v4l2loopback`) en Linux.
- **También el micrófono del teléfono.** Envía el micrófono del teléfono con la cámara o solo, por USB o Wi-Fi: solo cámara (lo predeterminado, sin carga de audio), cámara + micrófono o solo micrófono. La voz se procesa en Rust, con control de ganancia y limitador suave, y sigue sin app en el teléfono ni FFmpeg. En Windows el sonido va a un cable virtual que ya tengas o al VB-CABLE oficial (se instala a petición); en Linux aparece un dispositivo `Plugcam Microphone` mediante PipeWire o PulseAudio, sin `sudo` ni DKMS.
- **Buena imagen.** Hasta 4K, si la cámara del teléfono lo capta, a 30 fps, o 60 fps en teléfonos compatibles. El teléfono codifica H.264 por hardware; en Windows lo decodifica el chip gráfico del PC y en Linux, OpenH264.
- **Todos los controles que esperas.** Cámara trasera o frontal y cada lente, zoom con 1×/2×/5×, recorte y formatos de salida 16:9 / 4:3 / 1:1 / 9:16, linterna, rotación para un teléfono en vertical, imagen en espejo, y brillo, contraste, saturación y calidez.
- **Gratis para siempre.** Sin marcas de agua, sin límite de tiempo, sin cuenta, sin telemetría. Apache-2.0.
- **Ligero.** Una descarga de 7,4 MB en Windows (6,7 MB el `.deb` en Linux). En Windows ocupa 7 MB de memoria en la bandeja; transmitiendo desde ahí, menos del 1 % de la CPU. En Windows las actualizaciones se instalan solas con un clic.
- **Habla tu idioma.** 13 idiomas, incluido el español.

## Comparación

Las apps que la gente suele probar primero, a septiembre de 2026 (fila del micrófono comprobada en diciembre de 2026). Los planes gratuitos cambian a menudo, así que cada nombre enlaza a la página del propio fabricante.

| | Plugcam | [DroidCam](https://droidcam.app/) | [Iriun](https://iriun.com/) | [iVCam](https://www.e2esoft.com/ivcam/) | [Camo](https://camo.com/pricing) | [Phone Link](https://support.microsoft.com/en-us/windows/apps/phonelink/use-your-mobile-device-s-camera) |
|---|---|---|---|---|---|---|
| App en el teléfono | **ninguna** | sí | sí | sí | sí | Link to Windows |
| Imagen gratis | **hasta 4K, 30 o 60 fps** | 640×480; HD con marca de agua | hasta 4K, con marca de agua | marca de agua; 640×480 tras la prueba | hasta 720p | 720p |
| Anuncios | **no** | sí | sí | sí | no | no |
| Conexión | **USB, Wi-Fi** | USB, Wi-Fi | USB, Wi-Fi | USB, Wi-Fi | USB, Wi-Fi | Wi-Fi + Bluetooth |
| Micrófono del móvil | **sí (USB o Wi-Fi, sin anuncios ni límite de tiempo)** | sí | sí | sí (con límites de prueba) | sí (controles de audio: solo macOS) | no |
| Código abierto | **sí, Apache-2.0** | solo el cliente de PC | no | no | no | no |
| Descarga para Windows | **7,4 MB** | 98 MB | 8,8 MB, necesita .NET Desktop Runtime | unos 43 MB | unos 475 MB | incluido en Windows 11 |

Dos opciones sin app que quizá ya tengas: los teléfonos con Android 14 o posterior pueden funcionar por sí solos como webcam USB si el fabricante activó ese modo (los Pixel lo hacen), y [scrcpy](https://github.com/Genymobile/scrcpy), en el que se basa Plugcam, muestra la cámara en una ventana (en Windows necesitas OBS para convertir esa ventana en una webcam). Plugcam también envía el micrófono del teléfono desde la versión 0.4.0. En Windows aún le falta una cámara Media Foundation, así que las apps de Microsoft Store, como la app Cámara de Windows, todavía no la ven.

### Otros proyectos de código abierto

De todos ellos, solo Plugcam le da a Windows una webcam sin instalar nada en el teléfono y sin OBS de por medio. Los demás tienen cosas que Plugcam no tiene: compatibilidad con versiones más antiguas de Android o (BestCam) una cámara que ven las apps de Microsoft Store. Comprobado con el README de cada proyecto en septiembre de 2026. scrcpy, en el que se basa Plugcam, se usa desde la línea de comandos; Plugcam convierte su modo de cámara en una app con vista previa y controles.

| | Plugcam | [VCamdroid](https://github.com/darusc/VCamdroid) | [Android Webcam Project](https://github.com/soubhagyajit/Android-Webcam-Project) | [BestCam](https://github.com/OneLimeStudio/BestCam) (alfa) | [scrcpy](https://github.com/Genymobile/scrcpy) |
|---|---|---|---|---|---|
| App en el teléfono | ninguna | sí | sí | sí | ninguna |
| Webcam virtual | sí: DirectShow en Windows, v4l2loopback en Linux | sí, DirectShow (Windows) | sí (Windows) | sí, Media Foundation (Windows 11 22H2+) | en Windows, a través de OBS u otra herramienta de captura de ventanas; webcam en Linux |
| Conexión | USB, Wi-Fi | USB, Wi-Fi | USB, Wi-Fi | USB | USB, Wi-Fi |
| Android | 12+ (micrófono: 11+) | 7.0+ | 8.0+ | 8.0+ | 12+ para la cámara |
| En el PC | app con vista previa, controles y guía de primer uso | app | app | script de Python; app anunciada | línea de comandos; la ventana solo muestra el vídeo |
| Instalación | instalador o zip para Windows (se actualiza solo); .deb o AppImage para Linux | zip y luego install.bat como administrador | instalador | zip, sin instalador | zip o winget |
| Licencia | Apache-2.0 | MIT | GPL-3.0 | GPL-2.0 | Apache-2.0 |

### Ligero para tu PC

Plugcam es una app nativa en Rust con una pequeña cámara virtual en C++. La ventana la dibuja el WebView2 que viene con Windows (a través de [Tauri](https://tauri.app)), así que no incluye su propio Chromium como las apps de Electron. El vídeo en sí nunca pasa por la página web: la decodificación (con el decodificador H.264 del propio Windows, en el chip gráfico), la rotación, el escalado, los ajustes de color y la entrega de fotogramas a la cámara ocurren en Rust, y la ventana solo recibe una pequeña vista previa mientras está abierta. El WebView dibuja sin el chip gráfico, lo que ahorra unos 80 MB en una ventana tan sencilla. Al cerrarse a la bandeja, Plugcam apaga el WebView por completo, así que una cámara funcionando en segundo plano usa menos del 1 % de la CPU.

Medido en un portátil con Ryzen 7 8845HS y Windows 11, contando Plugcam y todos sus procesos de WebView2, con la media de un minuto tomada con [`scripts/measure.ps1`](../../scripts/measure.ps1):

| | Memoria | CPU |
|---|---|---|
| En la bandeja | **7 MB** | 0 % |
| Ventana abierta, cámara apagada | 83 MB | 0 % |
| Transmitiendo 1080p30, en la bandeja | 99 MB | **0,6 %** |
| Transmitiendo 1080p30, ventana abierta con vista previa | 204 MB | 4,4 % |

La memoria es lo que muestra la columna «Memoria» del «Administrador de tareas» (el conjunto de trabajo privado), así que puedes compararla ahí con cualquier otra app. La CPU es la parte de los 16 hilos del procesador de 8 núcleos, también como en el Administrador de tareas. La transmisión se midió con un OnePlus 11R a 1080p y 30 fps. La imagen se decodifica en la Radeon 780M integrada en el procesador; su memoria de vídeo es RAM normal, así que los búferes de fotogramas del decodificador cuentan en la columna de memoria.

adb, a través del cual Plugcam habla con el teléfono, añade unos 2 MB; lo comparte con cualquier otra herramienta de Android que uses.

## Primeros pasos

### Windows

1. **Instala.** Descarga `Plugcam_x.y.z_x64-setup.exe` de la [última versión](https://github.com/Qwinty/plugcam/releases/latest) y ejecútalo. Windows pide permisos de administrador una vez, para registrar la cámara. Después, Plugcam aparece en el menú Inicio. ¿Prefieres no instalarlo? Toma `Plugcam_x.y.z_x64-portable.zip`, descomprímelo donde quieras y ejecuta `Plugcam.exe`; en el primer inicio pide permisos de administrador una vez, para añadir la cámara.
2. **Activa la depuración USB** en el teléfono: *Ajustes → Información del teléfono*, toca siete veces *Número de compilación* y luego *Ajustes → Sistema → Opciones para desarrolladores → Depuración USB*. La guía inicial de Plugcam te acompaña.
3. **Conecta el teléfono**, toca *Permitir* en él y pulsa **Encender cámara**. En tu app de vídeo, elige **Plugcam Camera**.
4. **¿Lo quieres sin cable?** Abre *Teléfonos y Wi-Fi* en el panel lateral y vincula el teléfono con código QR o código de sincronización (*Opciones para desarrolladores → Depuración inalámbrica*), o pulsa *Desde el cable* mientras siga conectado. El teléfono y el PC deben estar en la misma red.
5. **¿Quieres también el micrófono del teléfono? (opcional)** Pulsa el botón del micrófono junto al de la cámara (o actívalo en la bandeja) y elige cámara + micrófono o solo micrófono. Plugcam usa un cable virtual que ya tengas (VB-CABLE, Voicemeeter, Steam Streaming Microphone) o te ofrece instalar con un clic el VB-CABLE oficial (1,3 MB), tras comprobar la firma Authenticode de VB-Audio. Conserva tus altavoces y tu micrófono predeterminados de Windows, y Windows puede pedirte reiniciar una vez. En tu app de vídeo elige la salida del cable como micrófono, por ejemplo **CABLE Output**.

El instalador aún no está firmado, así que SmartScreen puede decir «Windows protegió su PC». Haz clic en *Más información → Ejecutar de todas formas*, o comprueba el archivo con `SHA256SUMS` (o `.sha256`) en la versión.

### Linux

1. **Instala.** Elige un paquete x86-64 de la [última versión](https://github.com/Qwinty/plugcam/releases/latest):
   - **`.deb` (6,7 MB)** es el paquete ligero para Debian, Ubuntu y derivadas: `sudo apt install ./Plugcam_x.y.z_amd64.deb` instala Plugcam junto con `adb` y sus reglas de udev.
   - **`.AppImage` (81,6 MB)** incluye WebKitGTK para otras distribuciones: ejecuta `chmod +x Plugcam_*.AppImage` y ábrelo. Instala `adb` aparte (`sudo apt install adb`, `sudo dnf install android-tools` o `sudo pacman -S android-tools`).
2. **Instala el controlador de cámara virtual** `v4l2loopback`: `sudo apt install v4l2loopback-dkms` (en Arch, `v4l2loopback-dkms` desde Extra junto con las cabeceras del kernel correspondiente, como `linux-headers`; en Fedora, `v4l2loopback` desde RPM Fusion). Si aún no hay ninguna cámara virtual cargada, Plugcam muestra la tarjeta **Configurar la cámara virtual** — pulsa **Añadir cámara** e introduce tu contraseña. Si el módulo todavía no está cargado, puedes cargarlo manualmente con `sudo modprobe v4l2loopback devices=1 card_label="Plugcam Camera" exclusive_caps=1`. Si `v4l2loopback` ya está cargado con un dispositivo virtual existente (por ejemplo, `OBS Virtual Camera`), Plugcam lo deja activo, oculta la tarjeta de configuración y reutiliza ese dispositivo cuando esté libre (detén primero la salida de OBS Virtual Camera si OBS está transmitiendo hacia él).
3. **Activa la depuración USB** y **enciende la cámara**, como en los pasos 2 y 3 de Windows. En tu app de vídeo elige **Plugcam Camera** (o el nombre de la cámara virtual existente, como **OBS Virtual Camera**, si Plugcam la reutilizó). La vinculación por Wi-Fi funciona igual.
4. **¿Quieres también el micrófono del teléfono? (opcional)** Pulsa el botón del micrófono junto al de la cámara. No hay nada que instalar: Plugcam muestra un dispositivo **Plugcam Microphone** en el espacio de usuario mediante PipeWire (o PulseAudio si no hay PipeWire), sin `sudo` ni DKMS. Elígelo como micrófono en tu app de vídeo.

Más detalles para Linux (Secure Boot/MOK, grupo `video`, icono de bandeja en GNOME, desinstalación del AppImage) en el [README en inglés](../../README.md#linux). En Linux las actualizaciones no se instalan solas: *Actualizar* abre el diálogo de actualización, donde *Descargar* abre la página de la versión en GitHub.

- Si la ventana de Plugcam se abre en blanco o no se muestra, sobre todo con NVIDIA y Wayland, prueba a iniciar Plugcam con `WEBKIT_DISABLE_DMABUF_RENDERER=1`.

**Las actualizaciones en Windows llegan solas.** Plugcam busca una versión nueva una vez al día; cuando la hay, aparece un botón *Actualizar*. Con un clic la descarga, comprueba su firma, la instala y reinicia Plugcam, que después muestra qué ha cambiado. Así se actualizan tanto la versión instalada como la portable, y puedes desactivar la comprobación diaria en Ajustes.

## Capturas

<table>
  <tr>
    <td><img src="../screenshots/main-dark-es.png" alt=""></td>
    <td><img src="../screenshots/settings-es.png" alt=""></td>
  </tr>
  <tr>
    <td align="center">Tema oscuro como Windows</td>
    <td align="center">Ajustes</td>
  </tr>
  <tr>
    <td><img src="../screenshots/wizard-es.png" alt=""></td>
    <td><img src="../screenshots/settings-dark-es.png" alt=""></td>
  </tr>
  <tr>
    <td align="center">Guía inicial</td>
    <td align="center">Ajustes, tema oscuro</td>
  </tr>
</table>

## Requisitos

- Windows 10 u 11 de 64 bits (x86-64), o Linux de 64 bits x86-64 (Ubuntu, Debian, Fedora, Arch y similares) con `v4l2loopback` y `adb`. Para el micrófono del teléfono: PipeWire o PulseAudio.
- Un teléfono con Android 12 o posterior para la cámara (Android 11 o posterior para el modo solo micrófono) y un cable USB que transmita datos o la misma red Wi-Fi que el PC.
- En Windows, el controlador USB suele llegar por Windows Update. Si no se encuentra el teléfono, instala el [controlador USB de Google](https://developer.android.com/studio/run/win-usb) o el del fabricante.

## Preguntas frecuentes

### ¿Cómo usar mi móvil Android como webcam en Windows o Linux sin instalar ninguna app en el móvil?

Eso es justo lo que hace Plugcam. Mientras transmites, ejecuta en el teléfono la parte de cámara de scrcpy mediante la depuración USB, y la quita cuando paras. No se instala ningún APK y el teléfono no necesita root, solo Android 12 o posterior. Los teléfonos con Android 14 o posterior quizá tengan además un modo de webcam USB integrado, si el fabricante lo activó (los Pixel lo tienen).

### ¿Hay alguna alternativa gratis y de código abierto a DroidCam, Iriun o iVCam?

Plugcam es una. Es de código abierto con licencia Apache-2.0 y da hasta 4K a 30 fps, o 60 fps en teléfonos compatibles, por USB o Wi-Fi, sin marca de agua, anuncios, límite de tiempo ni cuenta. Desde la versión 0.4.0 también envía el micrófono del teléfono. Consulta la [Comparación](#comparación).

### ¿Qué apps pueden usar Plugcam Camera?

En Windows, los programas de escritorio y navegadores que usan cámaras DirectShow: Zoom, Discord, Telegram Desktop, OBS, Chrome, Edge y Firefox, así que también funcionan las llamadas desde el navegador, como Google Meet. Las apps de Microsoft Store, como la app Cámara de Windows, aún no la ven; está prevista una cámara Media Foundation para ellas. Microsoft Teams aún no se ha probado. En Linux, Plugcam Camera es un dispositivo V4L2 (`v4l2loopback`), así que la ven las apps que leen cámaras V4L2.

### ¿Hace falta OBS?

No. Plugcam registra su propia cámara, así que los programas de vídeo la ven directamente. Con scrcpy a secas en Windows tendrías que capturar su ventana en OBS e iniciar la cámara virtual de OBS.

### ¿Plugcam funciona por Wi-Fi?

Sí, desde la versión 0.2.0. Abre *Teléfonos y Wi-Fi* y vincula el teléfono una vez con un código QR o un código de seis dígitos de *Opciones para desarrolladores → Depuración inalámbrica*, o pulsa *Desde el cable* para pasar a Wi-Fi un teléfono conectado por cable. Los teléfonos vinculados se conectan solos cuando aparecen en la red. Por Wi-Fi, la imagen nunca se queda más de medio segundo atrás, aproximadamente: Plugcam salta hacia delante en lugar de dejar que el retraso se acumule, y baja la tasa de bits si la red no da abasto.

### ¿Plugcam transmite el sonido?

Sí, el micrófono del teléfono, desde la versión 0.4.0. Pulsa el botón del micrófono junto al de la cámara, o actívalo en la bandeja, para enviar solo la cámara (lo predeterminado), la cámara y el micrófono, o solo el micrófono, por USB o Wi-Fi. Está desactivado por defecto y entonces no supone ninguna carga de audio. En Windows el sonido va a un cable virtual: Plugcam encuentra uno que ya tengas o instala a petición el VB-CABLE oficial (1,3 MB), y en tus apps eliges la salida de ese cable como micrófono (con VB-CABLE, `CABLE Output`). En Linux Plugcam añade un dispositivo `Plugcam Microphone` mediante PipeWire o PulseAudio, sin `sudo`. Solo envía el micrófono del teléfono, no el sonido que reproduce; el modo solo micrófono funciona desde Android 11 (la cámara requiere Android 12 o posterior).

### ¿Plugcam funciona con iPhone o en macOS?

No, Plugcam necesita un teléfono Android y un PC con Windows o Linux. En un Mac con iPhone, la Cámara de Continuidad viene incluida.

### ¿Plugcam funciona en Linux?

Sí, desde la versión 0.3.0, en Linux de 64 bits (x86-64) como paquete `.deb` o AppImage (consulta [Primeros pasos](#linux)). La cámara virtual usa `v4l2loopback` y Plugcam puede cargarlo con un clic, sin tocar lo que ya tengas configurado (por ejemplo, la cámara virtual de OBS). El vídeo se decodifica en la CPU con OpenH264. En Linux las actualizaciones no se instalan solas: *Actualizar* abre el diálogo de actualización, donde *Descargar* abre la página de la versión en GitHub.

### ¿Con qué móviles Android funciona Plugcam?

Para la cámara se necesita Android 12 o posterior, porque scrcpy solo puede capturar la cámara a partir de Android 12; el modo solo micrófono funciona desde Android 11. Se hizo y se probó con un OnePlus 11R (Android 15) y Chrome; otros teléfonos deberían funcionar igual. Algunos teléfonos listan lentes que no transmiten a apps de terceros; Plugcam lo detecta, oculta esa lente y cambia a la cámara principal. Si tu teléfono o tu app no funciona, [abre un issue](https://github.com/Qwinty/plugcam/issues) con el modelo del teléfono y la app. En Plugcam, **Ajustes → Diagnóstico → Guardar informe** crea un archivo para adjuntarlo.

### ¿Es seguro Plugcam?

Sí. Plugcam no tiene servidores ni telemetría: el vídeo y el sonido van solo de tu teléfono a tu PC. Solo se conecta a internet para consultar actualizaciones en GitHub (puedes desactivarlo) y, si lo pides, para descargar VB-CABLE de VB-Audio. Windows puede mostrar «Windows protegió su PC» porque Plugcam aún no está firmado: haz clic en **Más información → Ejecutar de todas formas**. El código es abierto en [GitHub](https://github.com/Qwinty/plugcam), y la [política de seguridad](../../SECURITY.md) explica cómo verificar una descarga.

Cómo funciona, cómo compilarlo y las licencias: en el [README en inglés](../../README.md).

## Privacidad

Plugcam no tiene servidores y no envía nada a ninguna parte. El vídeo va del teléfono al PC por el cable o por tu red local y se queda ahí. Lo único que descarga de internet es la lista de versiones en GitHub, una vez al día, para ver si hay una actualización (se puede desactivar en Ajustes) y, en Windows y solo cuando tú le pides instalarlo, el paquete oficial del controlador VB-CABLE desde VB-Audio. Los ajustes son un archivo JSON en `%APPDATA%\io.github.plugcam` en Windows (o en la carpeta `data` de la versión portable), o en tu carpeta de configuración de usuario en Linux (normalmente `~/.config/io.github.plugcam`).

Licencia: [Apache-2.0](../../LICENSE). Componentes de terceros: [THIRD_PARTY_NOTICES.md](../../THIRD_PARTY_NOTICES.md).
