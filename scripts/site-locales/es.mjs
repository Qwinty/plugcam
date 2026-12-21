// Strings may hold trusted inline HTML. Placeholders: {version} {win} {zip} {deb} {rpm} {appImage} {date} {langs} {windowsGuide} {linuxGuide} {micGuide}.
export default {
  size: { unit: 'MB', decimal: ',', sep: ' ' },
  months: ['enero', 'febrero', 'marzo', 'abril', 'mayo', 'junio', 'julio', 'agosto', 'septiembre', 'octubre', 'noviembre', 'diciembre'],
  dateFormat: '{d} de {m} de {y}',

  title: "Móvil Android como webcam y micrófono para PC (Gratis) | Plugcam",
  description: "App de escritorio ligera en Rust (GUI) para Windows y Linux: usa tu Android como webcam y micrófono por USB/Wi-Fi. Alternativa a DroidCam, Iriun y WO Mic.",
  ogTitle: 'Plugcam: tu teléfono Android como webcam y micrófono para Windows y Linux',
  ogDescription: "App ligera en Rust (USB/Wi-Fi): webcam y micro sin app móvil, OBS ni marcas de agua. Gratis y open source.",
  ldDescription: "App de escritorio ligera en Rust (GUI), gratis y open source: Android como webcam y micro en Windows y Linux por USB/Wi-Fi, sin APK, OBS ni marcas de agua.",

  langLabel: 'Idioma',
  nav: { compare: 'Comparación', faq: 'Preguntas' },
  guides: {
    label: "Guías",
    windows: "Configuración en Windows",
    linux: "Configuración en Linux",
    mic: "Micrófono Android en el PC",
    alt: "Alternativa a DroidCam y WO Mic",
    trouble: "Solución de problemas",
    langNote: "(algunas en inglés)",
  },

  h1: 'Tu móvil Android como webcam y micrófono para Windows y Linux',
  lede: "Aplicación de escritorio gráfica ligera en Rust (GUI) para Windows y Linux: cámara, micrófono o ambos, por USB o Wi-Fi, con un botón. Sin app en el teléfono, sin línea de comandos, sin OBS ni marcas de agua. Alternativa gratis y open source a DroidCam, Iriun, iVCam y WO Mic.",
  download: 'Descargar Plugcam',
  source: 'Código en GitHub',
  dl: {
    winExe: "Instalador Windows ({win})",
    winZip: "Zip portátil ({zip})",
    linDeb: "Linux .deb ({deb})",
    linRpm: "Fedora .rpm ({rpm})",
    linAppImage: "AppImage ({appImage})",
    all: "Todas las versiones y SHA-256",
    note: "Binario de Windows sin firma digital — <a href=\"https://github.com/Qwinty/plugcam/blob/main/SECURITY.md\">verifica primero el SHA-256</a>; SmartScreen puede avisar al abrirlo (Más información → Ejecutar de todas formas).",
  },
  meta: 'Versión {version} · {win} en Windows, {deb} el .deb en Linux · Android 12+ (micrófono: 11+) · Apache-2.0',
  shotAlt: 'La ventana principal de Plugcam con el área de vista previa y, a la derecha, los controles de cámara, micrófono, lente y color',

  why: {
    h2: 'Por qué Plugcam',
    sub: '«Plugcam Camera» aparece junto a tus otras cámaras en Zoom, Discord, Telegram Desktop, OBS, Chrome, Edge y Firefox — y en versiones instaladas en Windows 11, el modo opcional de cámara para Windows 11 también la hace visible para Cámara de Windows, el nuevo Microsoft Teams y las apps de Microsoft Store.',
    cards: [
      ['Nada en el teléfono', 'Mientras transmites, Plugcam ejecuta la parte de cámara de scrcpy mediante la depuración USB y la quita cuando paras. Sin APK y sin root.'],
      ['USB o Wi-Fi', 'Vincula el teléfono una vez con un código QR o un código de seis dígitos, o pasa a Wi-Fi con un clic un teléfono conectado por cable. Se reconecta solo y se queda con el teléfono que elegiste.'],
      ['Hasta 4K, 30 o 60 fps', '4K si la cámara del teléfono lo capta y 60 fps en teléfonos compatibles. H.264 por hardware (más H.265/HEVC opcional en PCs con Windows compatibles); se decodifica en la GPU en Windows y con OpenH264 en Linux.'],
      ['También el micrófono del teléfono', 'Envía el <a href="{micGuide}">micrófono del teléfono</a> con la cámara o solo, por USB o Wi-Fi, con ganancia y limitador suave. Usa un cable virtual (o VB-CABLE en un clic) en Windows y PipeWire o PulseAudio en Linux: sin APK, sin FFmpeg y sin root.'],
      ['Ligero para tu PC', 'En Windows, 5 MB de memoria en la bandeja, menos del 1 % de la CPU al transmitir y transmisión opcional bajo demanda (el teléfono espera hasta que una app abra la cámara). Un instalador de Windows de {win}, un <code>.deb</code> para Linux de {deb} o un <code>.rpm</code> para Fedora de {rpm}.'],
      ['Gratis para siempre', 'Sin marcas de agua, anuncios, límite de tiempo, cuenta ni telemetría. El vídeo no sale de tu PC ni de tu red local.'],
      ['Todos los controles de la cámara', 'Cámara trasera o frontal y cada lente, Pausar vídeo con pantalla neutra, zoom, recorte, formatos de salida 16:9 / 4:3 / 1:1 / 9:16, linterna, rotación, imagen en espejo y controles de color.'],
      ['Windows y Linux', 'Windows 10 y 11 (DirectShow por defecto + cámara Media Foundation opcional para Windows 11; instalador o zip portátil con actualizaciones firmadas con un clic) y Linux de 64 bits (<code>.deb</code>, <code>.rpm</code> o AppImage con <code>v4l2loopback</code>).'],
      ['13 idiomas', '{langs}.'],
    ],
  },

  start: {
    h2: 'Primeros pasos',
    sub: 'La primera vez son tres pasos. Después, basta con conectar el teléfono, o estar en la misma red Wi-Fi, y pulsar un botón.',
    steps: [
      ['Instala Plugcam', 'Desde la <a href="https://github.com/Qwinty/plugcam/releases/latest">última versión</a>: en Windows, ejecuta el instalador o el zip portátil (pide permisos de administrador una vez, para añadir la cámara; <a href="{windowsGuide}">configuración en Windows</a>). En Linux, instala el <code>.deb</code>, <code>.rpm</code> (Fedora) o el AppImage junto con <code>v4l2loopback</code> y pulsa «Añadir cámara» (<a href="{linuxGuide}">configuración en Linux</a>).'],
      ['Activa la depuración USB', 'En el teléfono: Ajustes → Información del teléfono, toca siete veces Número de compilación y luego Opciones para desarrolladores → Depuración USB. La guía inicial de Plugcam adapta los pasos según la marca (Samsung, Xiaomi, Pixel y OnePlus).'],
      ['Conecta y transmite', 'Toca Permitir en el teléfono y pulsa Encender cámara. En tu app de vídeo, elige Plugcam Camera. Para Wi-Fi, abre Teléfonos y Wi-Fi en el panel lateral y vincula el teléfono con código QR o código de sincronización, o pulsa Desde el cable. ¿Quieres también el <a href="{micGuide}">micrófono del teléfono</a>? Pulsa el botón del micrófono junto al de la cámara: en Linux funciona tal cual, y en Windows Plugcam usa un cable virtual que ya tengas o instala VB-CABLE por ti.'],
    ],
  },

  alpha: 'alfa',
  compare: {
    h2: 'Comparación con otras apps',
    sub: 'Las apps que la gente suele probar primero, a septiembre de 2026 (la fila del micrófono se comprobó en diciembre de 2026). Los planes gratuitos cambian a menudo, así que cada nombre enlaza a la página del propio fabricante.',
    apps: [
      ['App en el teléfono', 'ninguna', 'sí', 'sí', 'sí', 'sí', 'Link to Windows'],
      ['Imagen gratis', 'hasta 4K, 30 o 60 fps', '640×480; HD con marca de agua', 'hasta 4K, con marca de agua', 'marca de agua; 640×480 tras la prueba', 'hasta 720p', '720p'],
      ['Anuncios', 'no', 'sí', 'sí', 'sí', 'no', 'no'],
      ['Conexión', 'USB, Wi-Fi', 'USB, Wi-Fi', 'USB, Wi-Fi', 'USB, Wi-Fi', 'USB, Wi-Fi', 'Wi-Fi + Bluetooth'],
      ['Micrófono del teléfono', 'sí (USB o Wi-Fi, sin anuncios ni límite de tiempo)', 'sí', 'sí', 'sí (se aplican los límites de la prueba)', 'sí (controles de audio: solo macOS)', 'no'],
      ['Código abierto', 'sí, Apache-2.0', 'solo el cliente de PC', 'no', 'no', 'no', 'no'],
      ['Descarga para Windows', '{win}', '98 MB', '8,8 MB, necesita .NET Desktop Runtime', 'unos 43 MB', 'unos 475 MB', 'incluido en Windows 11'],
    ],
    note: 'Plugcam envía el micrófono del teléfono (desde la versión 0.4.0) y ofrece una cámara Media Foundation opcional para Windows 11 (desde la versión 0.5.0) para Cámara de Windows, el nuevo Microsoft Teams y las apps de Microsoft Store.',
    projectsH2: 'Otros proyectos de código abierto',
    projectsSub: 'Plugcam ofrece en Windows y Linux una app de escritorio sencilla de un botón para webcam y micrófono por ADB sin instalar nada en el teléfono ni usar OBS (Telescope también incluye un modo de cámara en navegador sin app). Los demás aportan versiones más antiguas de Android, Google Play o efectos de audio. scrcpy, en el que se basa Plugcam, es de línea de comandos; Plugcam convierte su captura de cámara y micrófono en una GUI de un botón con vista previa y controles. Comprobado con el README de cada proyecto en diciembre de 2026.',
    projects: [
      ['App en el teléfono', 'ninguna', 'APK (o cámara en navegador)', 'APK', 'APK', 'app (Google Play)', 'APK', 'ninguna'],
      ['Webcam virtual', 'sí: DirectShow (Win) + MF opcional (Win 11), v4l2loopback (Linux)', 'sí: MF (Win 11), DirectShow (Win 10), v4l2loopback (Linux)', 'sí: MF (Win 11), DirectShow (Win 10), v4l2loopback (Linux)', 'sí, DirectShow (Windows)', 'sí, DirectShow (Windows)', 'sí, Media Foundation (Windows 11 22H2+)', 'vía OBS en Windows; v4l2loopback en Linux'],
      ['Micrófono del teléfono', 'sí (VB-CABLE en Win; PipeWire/PulseAudio en Linux)', 'sí', 'sí (WASAPI / PipeWire, RNNoise)', 'no', 'no', 'no', 'audio al PC (requiere cable virtual)'],
      ['Conexión', 'USB, Wi-Fi', 'USB, Wi-Fi', 'USB, Wi-Fi, Bluetooth (audio, Windows)', 'USB, Wi-Fi', 'USB, Wi-Fi', 'USB', 'USB, Wi-Fi'],
      ['Android', '12+ (micrófono: 11+)', '8.0+ (o iPhone en navegador)', '8.0+', '7.0+', '8.0+', '8.0+', '12+ para la cámara'],
      ['En el PC', 'GUI sencilla de un botón con vista previa, controles y guía inicial (Win + Linux)', 'GUI completa con controles Pro y plugins (Win + Linux)', 'GUI en Windows; CLI y diálogos en Linux', 'GUI básica (Windows)', 'GUI (Windows)', 'app de bandeja Windows (alfa)', 'línea de comandos; solo ventana de vídeo'],
      ['Instalación', 'instalador o zip para Windows (se actualiza solo); .deb, .rpm o AppImage para Linux', 'instalador o zip para Windows; AppImage o tar.gz para Linux', 'instalador para Windows; .deb, .rpm o AppImage para Linux', 'zip y luego install.bat como administrador', 'instalador Windows', 'zip, sin instalador', 'zip o winget'],
      ['Licencia', 'Apache-2.0', 'AGPL-3.0', 'MIT', 'MIT', 'GPL-3.0', 'GPL-2.0', 'Apache-2.0'],
    ],
  },

  faq: {
    h2: 'Preguntas frecuentes',
    sub: 'Respuestas breves a lo que más se pregunta.',
    items: [
      ['¿Cómo usar mi móvil Android como webcam en Windows o Linux sin instalar ninguna app en el móvil?', 'Eso es justo lo que hace Plugcam. Mientras transmites, ejecuta en el teléfono la parte de cámara de scrcpy mediante la depuración USB, y la quita cuando paras. No se instala ningún APK y el teléfono no necesita root, solo Android 12 o posterior. Los teléfonos con Android 14 o posterior quizá tengan además un modo de webcam USB integrado, si el fabricante lo activó (los Pixel lo tienen).'],
      ['¿Hay alguna alternativa gratis y de código abierto a DroidCam, Iriun, iVCam o WO Mic?', 'Plugcam es una. Es de código abierto con licencia Apache-2.0 y da hasta 4K a 30 fps, o 60 fps en teléfonos compatibles, por USB o Wi-Fi, sin marca de agua, anuncios, límite de tiempo ni cuenta. Desde la versión 0.4.0 también envía el micrófono del teléfono. Consulta la <a href="#compare">comparación</a>.'],
      ['¿Qué apps pueden usar Plugcam Camera?', 'En Windows, DirectShow funciona de serie en Zoom, Discord, Telegram Desktop, OBS, Chrome, Edge y Firefox (incluido Google Meet). En Windows 11 instalado en <code>Program Files</code>, activa <b>Ajustes → Vídeo → Cámara para Windows 11</b> (un aviso de administrador) para mostrar también <b>Plugcam Camera</b> mediante Media Foundation en Cámara de Windows, la vista previa de Configuración de Windows, el nuevo Microsoft Teams y otras apps de Microsoft Store. En Linux, Plugcam Camera es un dispositivo V4L2 (<code>v4l2loopback</code>), así que la ven las apps que leen cámaras V4L2.'],
      ['¿Hace falta OBS?', 'No. Plugcam registra su propia cámara, así que los programas de vídeo de escritorio la ven directamente. Con scrcpy a secas en Windows tendrías que capturar su ventana en OBS e iniciar la cámara virtual de OBS.'],
      ['¿Plugcam funciona por Wi-Fi?', 'Sí, desde la versión 0.2.0. Abre Teléfonos y Wi-Fi y vincula el teléfono una vez con un código QR o un código de seis dígitos de Opciones para desarrolladores → Depuración inalámbrica, o pulsa Desde el cable para pasar a Wi-Fi un teléfono conectado por cable. Los teléfonos vinculados se conectan solos cuando aparecen en la red. Por Wi-Fi, la imagen nunca se queda más de medio segundo atrás, aproximadamente: Plugcam salta hacia delante en lugar de dejar que el retraso se acumule, y baja la tasa de bits si la red no da abasto.'],
      ['¿Plugcam transmite el sonido?', 'Sí, el micrófono del teléfono, desde la versión 0.4.0. Pulsa el botón del micrófono junto al de la cámara, o actívalo en la bandeja, para enviar solo la cámara (lo predeterminado), la cámara y el micrófono, o solo el micrófono, por USB o Wi-Fi. Está desactivado por defecto y entonces no supone ninguna carga de audio. En Windows el sonido va a un cable virtual: Plugcam encuentra uno que ya tengas o instala a petición el VB-CABLE oficial (1,3 MB), y en tus apps eliges la salida de ese cable como micrófono (con VB-CABLE, <code>CABLE Output</code>). En Linux Plugcam añade un dispositivo <code>Plugcam Microphone</code> mediante PipeWire o PulseAudio, sin <code>sudo</code>. Solo envía el micrófono del teléfono, no el sonido que reproduce; el modo solo micrófono funciona desde Android 11 (la cámara requiere Android 12 o posterior). Consulta la <a href="{micGuide}">guía de configuración del micrófono de Android</a>.'],
      ['¿Plugcam funciona en Linux?', 'Sí, desde la versión 0.3.0, en Linux de 64 bits como paquete <code>.deb</code>, paquete nativo <code>.rpm</code> para Fedora o AppImage (consulta la <a href="{linuxGuide}">configuración en Linux</a>). La cámara virtual usa <code>v4l2loopback</code> y Plugcam puede cargarlo con un clic, sin tocar lo que ya tengas configurado (por ejemplo, la cámara virtual de OBS). El vídeo se decodifica en la CPU con OpenH264. En Linux las actualizaciones no se instalan solas: Plugcam te avisa y abre la página de la versión. El micrófono del teléfono aparece como <code>Plugcam Microphone</code> mediante PipeWire o PulseAudio.'],
      ['¿Plugcam funciona con iPhone o en macOS?', 'No, Plugcam necesita un teléfono Android y un PC con Windows o Linux. En un Mac con iPhone, la Cámara de Continuidad viene incluida.'],
      ['¿Con qué móviles Android funciona Plugcam?', 'Para la cámara se necesita Android 12 o posterior, porque scrcpy solo puede capturar la cámara a partir de Android 12; el modo solo micrófono funciona desde Android 11. Se hizo y se probó con un OnePlus 11R (Android 15) y Chrome; otros teléfonos deberían funcionar igual. Algunos teléfonos listan lentes que no transmiten a apps de terceros; Plugcam lo detecta, oculta esa lente y cambia a la cámara principal. Si tu teléfono o tu app no funciona, <a href="https://github.com/Qwinty/plugcam/issues">abre un issue</a> con el modelo del teléfono y la app. En Plugcam, Ajustes → Diagnóstico → Guardar informe crea un archivo para adjuntarlo.'],
      ['¿Es seguro?', 'Sí. Plugcam no tiene servidores ni telemetría: el vídeo y el sonido van solo de tu teléfono a tu PC. Solo se conecta a internet para buscar actualizaciones en GitHub (puedes desactivarlo) y, si tú lo pides, para descargar VB-CABLE desde VB-Audio. Windows puede mostrar «Windows protegió su PC» porque Plugcam aún no está firmado: haz clic en <b>Más información → Ejecutar de todas formas</b>. El código es abierto en <a href="https://github.com/Qwinty/plugcam">GitHub</a>, y la <a href="https://github.com/Qwinty/plugcam/blob/main/SECURITY.md">política de seguridad</a> explica cómo verificar una descarga.'],
      ["¿Es Plugcam una interfaz gráfica (GUI) para scrcpy?", "Plugcam es una aplicación de escritorio gráfica (GUI) independiente con vista previa en vivo, botones para cámara y micrófono, Pausar vídeo, controles de lente, zoom, recorte y color, vinculación Wi-Fi e icono en la bandeja: no hace falta usar la terminal en el día a día. Internamente usa <code>scrcpy-server</code> por ADB para capturar sin APK y añade su propio decodificador nativo en Rust, cámara virtual DirectShow / Media Foundation de Windows 11 / <code>v4l2loopback</code> y micrófono virtual."],
    ],
  },

  final: 'Pruébalo con tu teléfono',
  footer: {
    license: 'Plugcam es software libre con licencia <a href="https://github.com/Qwinty/plugcam/blob/main/LICENSE">Apache-2.0</a>, de Maxim Esipov. Basado en <a href="https://github.com/Genymobile/scrcpy">scrcpy</a>, <a href="https://github.com/tshino/softcam">Softcam</a> y <a href="https://github.com/cisco/openh264">OpenH264</a>.',
    updated: 'Actualizado el {date}',
    codeSigning: "Política de firma de código",
  },
};
