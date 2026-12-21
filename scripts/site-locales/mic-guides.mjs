// Localized versions of the /android-microphone/ guide for top non-English GSC geos.
// Keep hardcoded release versions and installer MB sizes out of guides: direct package links
// resolve centrally from scripts/site-locales/shared.mjs via releaseDownloads().
const RELEASES = 'https://github.com/Qwinty/plugcam/releases/latest';
const SECURITY = 'https://github.com/Qwinty/plugcam/blob/main/SECURITY.md';

export const localizedMicGuides = [
  {
    key: 'ru',
    slug: 'ru',
    guideSlug: 'android-microphone',
    path: 'ru/android-microphone/',
    hreflang: 'ru',
    code: 'RU',
    endonym: 'Русский',
    english: 'Russian',
    ogLocale: 'ru_RU',
    published: '2026-12-16',
    updated: '2026-12-21',
    langNote: '(часть на английском)',
    months: ['января', 'февраля', 'марта', 'апреля', 'мая', 'июня', 'июля', 'августа', 'сентября', 'октября', 'ноября', 'декабря'],
    dateFormat: '{d} {m} {y}',
    langLabel: 'Язык',
    nav: { compare: 'Сравнение', faq: 'Вопросы' },
    download: 'Скачать Plugcam',
    overview: 'Обзор',
    final: 'Попробуйте со своим телефоном',
    footerLicense: 'Plugcam — свободная программа под лицензией <a href="https://github.com/Qwinty/plugcam/blob/main/LICENSE">Apache-2.0</a>, автор Максим Есипов.',
    footerUpdated: 'Обновлено {date}',
    guidesLabel: 'Руководства',
    guideLinks: { windows: 'Настройка Windows', linux: 'Настройка Linux', mic: 'Микрофон Android на ПК', alt: 'Сравнение с DroidCam и WO Mic', trouble: 'Решение проблем' },
    title: 'Android-телефон как микрофон для ПК без APK | Plugcam',
    description: 'Android-телефон как микрофон для Windows и Linux по USB/Wi-Fi через Plugcam. Без APK, рекламы и лимитов — open-source альтернатива WO Mic и AudioRelay.',
    ogTitle: 'Android-телефон как микрофон для ПК без приложения на телефоне',
    h1: 'Android-телефон как микрофон для ПК — без приложения на телефоне',
    lead: 'Plugcam — графическое десктопное приложение (GUI), которое передаёт микрофон Android-телефона на Windows или Linux по USB или Wi-Fi: отдельно или вместе с веб-камерой. На телефон ничего не устанавливается. Режим "только микрофон" работает с Android 11, вместе с камерой — с Android 12.',
    llmsSummary: 'Russian guide: how to use an Android phone as a Windows or Linux PC microphone with Plugcam (no phone app, comparison with WO Mic and AudioRelay).',
    breadcrumb: 'Микрофон Android на ПК',
    faqHeading: 'Частые вопросы',
    sections: [
      {
        id: 'how-it-works',
        h2: 'Как это работает',
        html: `
<p>В окне и в трее Plugcam есть отдельные кнопки камеры и микрофона. Можно включить только микрофон, только камеру или оба сразу; когда микрофон выключен, нагрузка на звук нулевая. Встроен ползунок усиления с мягким лимитером от клиппинга и выбор профиля микрофона телефона. Передаётся только микрофон телефона, а не системные звуки телефона.</p>`,
      },
      {
        id: 'windows',
        h2: 'Настройка в Windows',
        html: `
<p>В Windows нет встроенного виртуального микрофона, поэтому Plugcam отправляет голос в виртуальный аудиокабель.</p>
<ol>
  <li><a href="{winExe}">Установите Plugcam для Windows</a> (или откройте <a href="${RELEASES}">все сборки</a>; <a href="${SECURITY}">проверка загрузки</a>) и подключите телефон по USB или Wi-Fi. Подробности про установщик, portable и Windows 11 см. в <a href="../../windows/" hreflang="en">руководстве по Windows (EN)</a>.</li>
  <li>Нажмите кнопку микрофона. Если у вас уже установлен VB-CABLE, Voicemeeter или Steam Streaming Microphone, Plugcam использует его. Если нет — предложит в один клик установить официальный бесплатный драйвер VB-CABLE (с проверкой цифровой подписи). Ваши колонки и основной микрофон не собьются; Windows может попросить перезагрузку.</li>
  <li>Оставьте камеру выключенной для режима "только микрофон" или включите оба устройства.</li>
  <li>В Zoom, Discord, OBS или браузере выберите <b>CABLE Output</b> (или ваш виртуальный кабель) в качестве микрофона.</li>
  <li>Поговорите и проверьте уровень сигнала в "Настройки → Микрофон", при необходимости подстройте усиление.</li>
</ol>
<p>Если кабель уже занят другой программой, Plugcam предупредит, а не пустит голос в колонки. Если Discord или Zoom по-прежнему не слышат микрофон, см. <a href="../../troubleshooting/#no-audio-discord" hreflang="en">решение проблем со звуком (EN)</a>.</p>`,
      },
      {
        id: 'linux',
        h2: 'Настройка в Linux',
        html: `
<p>В Linux микрофон не требует <code>sudo</code> и DKMS: Plugcam сам создаёт устройство <code>Plugcam Microphone</code> через PipeWire или PulseAudio. Просто нажмите кнопку микрофона и выберите его в программе звонков.</p>
<p>Подробная установка пакетов <code>.deb</code>, <code>.rpm</code> и AppImage описана в <a href="../../linux/" hreflang="en">руководстве по Linux (EN)</a>.</p>`,
      },
      {
        id: 'connection',
        h2: 'USB или Wi-Fi',
        html: `
<ul>
  <li><b>Кабель USB:</b> включите "Для разработчиков → Отладка по USB" на телефоне, подключите кабель передачи данных и нажмите <b>Разрешить</b>.</li>
  <li><b>Wi-Fi:</b> в той же сети откройте <b>Телефоны и Wi-Fi</b> в Plugcam и один раз привяжите телефон по QR-коду или 6-значному коду ("Отладка по Wi-Fi"). Дальше он подключается сам.</li>
</ul>
<p>USB стабильнее для длинной записи, Wi-Fi удобнее для быстрых созвонов без провода.</p>`,
      },
      {
        id: 'compare',
        h2: 'Сравнение с WO Mic и AudioRelay',
        html: `
<p>Две самые частые программы для микрофона с телефона (проверено в декабре 2026). Условия бесплатных версий меняются, поэтому названия ведут на сайты разработчиков.</p>
<div class="table compact">
<table>
  <thead>
    <tr><th></th><th class="us">Plugcam</th><th><a href="https://wolicheng.com/womic/">WO Mic</a></th><th><a href="https://audiorelay.net/">AudioRelay</a></th></tr>
  </thead>
  <tbody>
    <tr><th scope="row">Приложение на телефоне</th><td class="us">не нужно</td><td>нужно (Android / iOS)</td><td>нужно (Android 5+)</td></tr>
    <tr><th scope="row">ПК</th><td class="us">Windows 10/11, Linux (x64)</td><td>только Windows (Linux убрали)</td><td>Windows, Linux, macOS</td></tr>
    <tr><th scope="row">Подключение</th><td class="us">USB, Wi-Fi</td><td>USB, Wi-Fi, Wi-Fi Direct, Bluetooth</td><td>Wi-Fi, USB-модем</td></tr>
    <tr><th scope="row">Виртуальный микрофон</th><td class="us">ваш кабель или VB-CABLE; в Linux встроен, без <code>sudo</code></td><td>свой закрытый драйвер ядра</td><td>встроен в Windows; в Linux ручная настройка PulseAudio</td></tr>
    <tr><th scope="row">Ограничения и реклама</th><td class="us">нет рекламы, нет лимита времени</td><td>freeware</td><td>реклама и лимит времени в бесплатной версии</td></tr>
    <tr><th scope="row">Открытый код</th><td class="us">да, Apache-2.0</td><td>нет</td><td>нет</td></tr>
  </tbody>
</table>
</div>
<p class="note">Где сильнее конкуренты: WO Mic работает по Bluetooth и на старых Android, а AudioRelay умеет передавать звук с ПК на телефон и работает на macOS. Выбирайте Plugcam, если нужен бесплатный open-source микрофон (и камера) без APK на телефоне, без рекламы и без root на Linux. Подробнее о сравнении микрофона и камеры — в <a href="../../droidcam-alternative/#mic-apps" hreflang="en">полном сравнении с DroidCam и WO Mic (EN)</a>.</p>`,
      },
    ],
    faq: [
      ['Нужно ли ставить приложение на Android-телефон?', 'Нет. Во время работы Plugcam запускает на телефоне временный сервер через отладку по USB и удаляет его после остановки. APK и root не нужны.'],
      ['Нужен ли VB-CABLE, если уже стоит Voicemeeter или Steam Streaming Microphone?', 'Нет. Plugcam найдёт существующий виртуальный кабель и направит звук в него; установка VB-CABLE предлагается только если кабеля ещё нет.'],
      ['Это действительно бесплатно, без рекламы и лимита времени?', 'Да, Plugcam распространяется под лицензией Apache-2.0 без рекламы, ограничений по времени, аккаунта и телеметрии.'],
    ],
  },
  {
    key: 'es',
    slug: 'es',
    guideSlug: 'android-microphone',
    path: 'es/android-microphone/',
    hreflang: 'es',
    code: 'ES',
    endonym: 'Español',
    english: 'Spanish',
    ogLocale: 'es_ES',
    published: '2026-12-16',
    updated: '2026-12-21',
    langNote: '(algunas en inglés)',
    months: ['enero', 'febrero', 'marzo', 'abril', 'mayo', 'junio', 'julio', 'agosto', 'septiembre', 'octubre', 'noviembre', 'diciembre'],
    dateFormat: '{d} de {m} de {y}',
    langLabel: 'Idioma',
    nav: { compare: 'Comparación', faq: 'Preguntas' },
    download: 'Descargar Plugcam',
    overview: 'Resumen',
    final: 'Pruébalo con tu teléfono',
    footerLicense: 'Plugcam es software libre con licencia <a href="https://github.com/Qwinty/plugcam/blob/main/LICENSE">Apache-2.0</a>, de Maxim Esipov.',
    footerUpdated: 'Actualizado el {date}',
    guidesLabel: 'Guías',
    guideLinks: { windows: 'Configuración en Windows', linux: 'Configuración en Linux', mic: 'Micrófono Android en el PC', alt: 'Alternativa a DroidCam y WO Mic', trouble: 'Solución de problemas' },
    title: 'Android como micrófono para PC sin instalar app | Plugcam',
    description: 'Usa tu Android como micrófono para Windows o Linux por USB/Wi-Fi con Plugcam. Sin app ni anuncios: alternativa gratis y open source a WO Mic y AudioRelay.',
    ogTitle: 'Usar el celular Android como micrófono para PC sin instalar app',
    h1: 'Usa tu móvil Android como micrófono para PC, sin instalar app en el teléfono',
    lead: 'Plugcam es una app de escritorio gráfica (GUI) que envía el micrófono de tu Android a Windows o Linux por USB o Wi-Fi, solo o junto con la cámara. No instala nada en el teléfono. El modo solo micrófono funciona desde Android 11 (con cámara, desde Android 12).',
    llmsSummary: 'Spanish guide: how to use an Android phone as a Windows or Linux PC microphone with Plugcam (no phone app, comparison with WO Mic and AudioRelay).',
    breadcrumb: 'Micrófono Android en el PC',
    faqHeading: 'Preguntas frecuentes',
    sections: [
      {
        id: 'how-it-works',
        h2: 'Cómo funciona',
        html: `
<p>Plugcam tiene botones independientes para cámara y micrófono, en la ventana y en la bandeja del sistema. Usa uno o ambos; con el micrófono apagado no hay carga de audio. Incluye control de ganancia con limitador suave y perfiles de micrófono. Solo transmite el micrófono del teléfono, no el audio que reproduce el móvil.</p>`,
      },
      {
        id: 'windows',
        h2: 'Configuración en Windows',
        html: `
<p>Windows no trae un micrófono virtual integrado, así que Plugcam envía tu voz a un cable de audio virtual.</p>
<ol>
  <li><a href="{winExe}">Instala Plugcam para Windows</a> (o elige otro paquete en la <a href="${RELEASES}">última versión</a>; <a href="${SECURITY}">verificar descarga</a>) y conecta el teléfono por USB o Wi-Fi. Más detalles en la <a href="../../windows/" hreflang="en">guía de Windows (EN)</a>.</li>
  <li>Pulsa el botón del micrófono. Si ya tienes VB-CABLE, Voicemeeter o Steam Streaming Microphone, Plugcam lo usa. Si no, te ofrece instalar el controlador gratuito oficial VB-CABLE (verificando su firma y sin cambiar tus altavoces predeterminados; Windows puede pedir reiniciar).</li>
  <li>Deja la cámara apagada si solo quieres micrófono, o enciende ambos.</li>
  <li>En Zoom, Discord, OBS o tu navegador, elige <b>CABLE Output</b> (o tu cable virtual) como micrófono de entrada.</li>
  <li>Habla y comprueba el nivel en Ajustes → Micrófono.</li>
</ol>
<p>Si Discord o Zoom siguen sin recibir audio, consulta la <a href="../../troubleshooting/#no-audio-discord" hreflang="en">guía de solución de problemas (EN)</a>.</p>`,
      },
      {
        id: 'linux',
        h2: 'Configuración en Linux',
        html: `
<p>En Linux el micrófono no necesita <code>sudo</code> ni DKMS: aparece como <code>Plugcam Microphone</code> mediante PipeWire o PulseAudio. Pulsa el botón de micrófono y selecciónalo en tu app de llamadas. Para instalar el <code>.deb</code>, <code>.rpm</code> o AppImage, mira la <a href="../../linux/" hreflang="en">guía de Linux (EN)</a>.</p>`,
      },
      {
        id: 'connection',
        h2: 'USB o Wi-Fi',
        html: `
<ul>
  <li><b>Cable USB:</b> activa Opciones para desarrolladores → Depuración USB, conecta un cable de datos y toca <b>Permitir</b>.</li>
  <li><b>Wi-Fi:</b> en la misma red, abre <b>Teléfonos y Wi-Fi</b> en Plugcam y vincula una vez por código QR o código de 6 dígitos (Depuración inalámbrica). Después se reconecta solo.</li>
</ul>`,
      },
      {
        id: 'compare',
        h2: 'Plugcam frente a WO Mic y AudioRelay',
        html: `
<p>Comparativa comprobada en diciembre de 2026 con enlaces a cada fabricante.</p>
<div class="table compact">
<table>
  <thead>
    <tr><th></th><th class="us">Plugcam</th><th><a href="https://wolicheng.com/womic/">WO Mic</a></th><th><a href="https://audiorelay.net/">AudioRelay</a></th></tr>
  </thead>
  <tbody>
    <tr><th scope="row">App en el teléfono</th><td class="us">ninguna</td><td>sí</td><td>sí (Android 5+)</td></tr>
    <tr><th scope="row">PC</th><td class="us">Windows 10/11, Linux (x64)</td><td>solo Windows (Linux retirado)</td><td>Windows, Linux, macOS</td></tr>
    <tr><th scope="row">Límites y anuncios</th><td class="us">sin anuncios ni límite de tiempo</td><td>freeware</td><td>anuncios y límite de tiempo gratis</td></tr>
    <tr><th scope="row">Código abierto</th><td class="us">sí, Apache-2.0</td><td>no</td><td>no</td></tr>
  </tbody>
</table>
</div>
<p class="note">WO Mic funciona por Bluetooth y en Android más antiguos; AudioRelay también envía sonido del PC al teléfono y soporta macOS. Elige Plugcam si no quieres instalar ningún APK en el teléfono, buscas código abierto sin límites o quieres webcam y micrófono en una sola app. Consulta también la <a href="../../droidcam-alternative/#mic-apps" hreflang="en">comparativa completa con DroidCam y WO Mic (EN)</a>.</p>`,
      },
    ],
    faq: [
      ['¿Necesito instalar una app en mi teléfono Android?', 'No. Plugcam ejecuta temporalmente el servidor por depuración USB mientras transmites y lo borra al detenerte. Sin APK ni root.'],
      ['¿Necesito VB-CABLE si ya uso Voicemeeter o Steam Streaming Microphone?', 'No. Plugcam detecta y usa el cable virtual que ya tengas instalado.'],
      ['¿Es gratis y sin anuncios ni límite de tiempo?', 'Sí, es libre y de código abierto (Apache-2.0), sin anuncios, sin límite de tiempo, sin cuenta ni telemetría.'],
    ],
  },
  {
    key: 'pt-BR',
    slug: 'pt-br',
    guideSlug: 'android-microphone',
    path: 'pt-br/android-microphone/',
    hreflang: 'pt-BR',
    code: 'PT',
    endonym: 'Português',
    english: 'Brazilian Portuguese',
    ogLocale: 'pt_BR',
    published: '2026-12-16',
    updated: '2026-12-21',
    langNote: '(parte em inglês)',
    months: ['janeiro', 'fevereiro', 'março', 'abril', 'maio', 'junho', 'julho', 'agosto', 'setembro', 'outubro', 'novembro', 'dezembro'],
    dateFormat: '{d} de {m} de {y}',
    langLabel: 'Idioma',
    nav: { compare: 'Comparação', faq: 'Perguntas' },
    download: 'Baixar o Plugcam',
    overview: 'Visão geral',
    final: 'Experimente com o seu celular',
    footerLicense: 'O Plugcam é software livre sob a licença <a href="https://github.com/Qwinty/plugcam/blob/main/LICENSE">Apache-2.0</a>, de Maxim Esipov.',
    footerUpdated: 'Atualizado em {date}',
    guidesLabel: 'Guias',
    guideLinks: { windows: 'Configuração no Windows', linux: 'Configuração no Linux', mic: 'Microfone Android no PC', alt: 'Alternativa ao DroidCam e WO Mic', trouble: 'Solução de problemas' },
    title: 'Android como microfone no PC sem instalar app | Plugcam',
    description: 'Use seu Android como microfone no Windows ou Linux por USB/Wi-Fi com o Plugcam. Sem app nem anúncios: alternativa open source ao WO Mic e AudioRelay.',
    ogTitle: 'Usar celular Android como microfone no PC sem app no celular',
    h1: 'Use seu celular Android como microfone no PC, sem instalar app no celular',
    lead: 'O Plugcam é um aplicativo desktop gráfico (GUI) que envia o microfone do seu Android para Windows ou Linux por USB ou Wi-Fi, sozinho ou junto com a webcam. Nada é instalado no celular. O modo só microfone funciona no Android 11+ (com câmera, Android 12+).',
    llmsSummary: 'Brazilian Portuguese guide: how to use an Android phone as a Windows or Linux PC microphone with Plugcam (no phone app, comparison with WO Mic and AudioRelay).',
    breadcrumb: 'Microfone Android no PC',
    faqHeading: 'Perguntas frequentes',
    sections: [
      {
        id: 'how-it-works',
        h2: 'Como funciona',
        html: `
<p>O Plugcam tem botões separados para câmera e microfone na janela e na bandeja. Use um ou os dois; com o microfone desligado não há consumo extra de áudio. Há controle de ganho com limitador suave e perfis de microfone. Ele transmite apenas o microfone do celular, não o som que o celular reproduz.</p>`,
      },
      {
        id: 'windows',
        h2: 'Configuração no Windows',
        html: `
<p>Como o Windows não tem microfone virtual nativo, o Plugcam envia sua voz para um cabo de áudio virtual.</p>
<ol>
  <li><a href="{winExe}">Instale o Plugcam para Windows</a> (ou veja outros pacotes na <a href="${RELEASES}">versão mais recente</a>; <a href="${SECURITY}">verificar download</a>) e conecte o celular por USB ou Wi-Fi. Mais detalhes no <a href="../../windows/" hreflang="en">guia de Windows (EN)</a>.</li>
  <li>Clique no botão de microfone. Se você já tem VB-CABLE, Voicemeeter ou Steam Streaming Microphone, o Plugcam o utiliza. Caso contrário, oferece instalar o driver gratuito oficial VB-CABLE com verificação de assinatura e sem alterar seus alto-falantes padrão (o Windows pode pedir reinicialização).</li>
  <li>Deixe a câmera desligada para usar só o microfone, ou ligue os dois.</li>
  <li>No Discord, Zoom, OBS ou navegador, escolha <b>CABLE Output</b> (ou seu cabo virtual) como microfone.</li>
  <li>Fale e ajuste o ganho em Configurações → Microfone.</li>
</ol>
<p>Se o Discord ou o Zoom continuarem sem captar áudio, veja a <a href="../../troubleshooting/#no-audio-discord" hreflang="en">solução de problemas de áudio (EN)</a>.</p>`,
      },
      {
        id: 'linux',
        h2: 'Configuração no Linux',
        html: `
<p>No Linux, o microfone não precisa de <code>sudo</code> nem DKMS: ele aparece como <code>Plugcam Microphone</code> via PipeWire ou PulseAudio. Clique no botão de microfone e escolha o dispositivo no seu app. Veja também o <a href="../../linux/" hreflang="en">guia de Linux (EN)</a>.</p>`,
      },
      {
        id: 'connection',
        h2: 'USB ou Wi-Fi',
        html: `
<ul>
  <li><b>Cabo USB:</b> ative Opções do desenvolvedor → Depuração USB, conecte um cabo de dados e toque em <b>Permitir</b>.</li>
  <li><b>Wi-Fi:</b> na mesma rede, abra <b>Celulares e Wi-Fi</b> no Plugcam e pareie uma vez por código QR ou código de 6 dígitos (Depuração por Wi-Fi). Depois ele reconecta sozinho.</li>
</ul>`,
      },
      {
        id: 'compare',
        h2: 'Plugcam vs WO Mic e AudioRelay',
        html: `
<p>Comparação conferida em dezembro de 2026 com links para as páginas oficiais.</p>
<div class="table compact">
<table>
  <thead>
    <tr><th></th><th class="us">Plugcam</th><th><a href="https://wolicheng.com/womic/">WO Mic</a></th><th><a href="https://audiorelay.net/">AudioRelay</a></th></tr>
  </thead>
  <tbody>
    <tr><th scope="row">App no celular</th><td class="us">nenhum</td><td>sim</td><td>sim (Android 5+)</td></tr>
    <tr><th scope="row">PC</th><td class="us">Windows 10/11, Linux (x64)</td><td>só Windows (Linux descontinuado)</td><td>Windows, Linux, macOS</td></tr>
    <tr><th scope="row">Limites e anúncios</th><td class="us">sem anúncios nem limite de tempo</td><td>freeware</td><td>anúncios e limite de tempo no grátis</td></tr>
    <tr><th scope="row">Código aberto</th><td class="us">sim, Apache-2.0</td><td>não</td><td>não</td></tr>
  </tbody>
</table>
</div>
<p class="note">WO Mic funciona por Bluetooth e em Androids antigos; o AudioRelay também envia áudio do PC para o celular e roda no macOS. Escolha o Plugcam se você quer zero APK no celular, código aberto sem anúncios ou câmera e microfone no mesmo app. Veja também o <a href="../../droidcam-alternative/#mic-apps" hreflang="en">comparativo completo com DroidCam e WO Mic (EN)</a>.</p>`,
      },
    ],
    faq: [
      ['Preciso instalar algum app no celular Android?', 'Não. O Plugcam roda um servidor temporário via depuração USB durante o uso e o remove quando você para. Sem APK e sem root.'],
      ['Preciso do VB-CABLE se já uso Voicemeeter ou Steam Streaming Microphone?', 'Não. O Plugcam detecta e usa o cabo virtual que você já possui.'],
      ['É realmente grátis, sem anúncios e sem limite de tempo?', 'Sim, código aberto (Apache-2.0), sem anúncios, sem limite de tempo, sem conta e sem telemetria.'],
    ],
  },
  {
    key: 'id',
    slug: 'id',
    guideSlug: 'android-microphone',
    path: 'id/android-microphone/',
    hreflang: 'id',
    code: 'ID',
    endonym: 'Bahasa Indonesia',
    english: 'Indonesian',
    ogLocale: 'id_ID',
    published: '2026-12-16',
    updated: '2026-12-21',
    langNote: '(sebagian bahasa Inggris)',
    months: ['Januari', 'Februari', 'Maret', 'April', 'Mei', 'Juni', 'Juli', 'Agustus', 'September', 'Oktober', 'November', 'Desember'],
    dateFormat: '{d} {m} {y}',
    langLabel: 'Bahasa',
    nav: { compare: 'Perbandingan', faq: 'FAQ' },
    download: 'Unduh Plugcam',
    overview: 'Ringkasan',
    final: 'Coba dengan HP Anda',
    footerLicense: 'Plugcam adalah perangkat lunak bebas berlisensi <a href="https://github.com/Qwinty/plugcam/blob/main/LICENSE">Apache-2.0</a>, oleh Maxim Esipov.',
    footerUpdated: 'Diperbarui {date}',
    guidesLabel: 'Panduan',
    guideLinks: { windows: 'Penyiapan Windows', linux: 'Penyiapan Linux', mic: 'Mikrofon Android di PC', alt: 'Alternatif DroidCam & WO Mic', trouble: 'Pemecahan masalah' },
    title: 'HP Android Jadi Mikrofon PC Tanpa Aplikasi di HP | Plugcam',
    description: 'Gunakan HP Android sebagai mikrofon Windows/Linux lewat USB atau Wi-Fi dengan Plugcam. Tanpa APK & iklan: alternatif open source WO Mic dan AudioRelay.',
    ogTitle: 'Cara menjadikan HP Android sebagai mikrofon PC tanpa aplikasi di HP',
    h1: 'Cara menjadikan HP Android sebagai mikrofon PC, tanpa aplikasi di HP',
    lead: 'Plugcam adalah aplikasi desktop grafis (GUI) yang mengirim mikrofon HP Android ke Windows atau Linux lewat USB atau Wi-Fi, sendiri atau bersama kamera. Tidak ada aplikasi yang dipasang di HP. Mode mikrofon saja berjalan di Android 11+ (dengan kamera: Android 12+).',
    llmsSummary: 'Indonesian guide: how to use an Android phone as a Windows or Linux PC microphone with Plugcam (no phone app, comparison with WO Mic and AudioRelay).',
    breadcrumb: 'Mikrofon Android di PC',
    faqHeading: 'Pertanyaan umum',
    sections: [
      {
        id: 'how-it-works',
        h2: 'Cara kerjanya',
        html: `
<p>Plugcam punya tombol kamera dan mikrofon terpisah di jendela aplikasi dan di tray. Pakai salah satu atau keduanya; saat mikrofon mati, tidak ada beban audio sama sekali. Dilengkapi pengatur gain dengan limiter lembut dan pilihan preset mikrofon HP. Hanya mikrofon HP yang dikirim, bukan suara yang diputar di HP.</p>`,
      },
      {
        id: 'windows',
        h2: 'Penyiapan di Windows',
        html: `
<p>Windows belum punya mikrofon virtual bawaan, jadi Plugcam mengirim suara Anda ke kabel audio virtual.</p>
<ol>
  <li><a href="{winExe}">Pasang Plugcam untuk Windows</a> (atau pilih paket lain di <a href="${RELEASES}">rilis terbaru</a>; <a href="${SECURITY}">verifikasi unduhan</a>) lalu sambungkan HP lewat USB atau Wi-Fi. Detail lengkapnya ada di <a href="../../windows/" hreflang="en">panduan Windows (EN)</a>.</li>
  <li>Klik tombol mikrofon. Jika sudah ada VB-CABLE, Voicemeeter, atau Steam Streaming Microphone, Plugcam langsung memakainya. Jika belum, Plugcam menawarkan pemasangan VB-CABLE gratis resmi (tanda tangan diverifikasi dan speaker bawaan tetap aman; Windows mungkin meminta restart).</li>
  <li>Biarkan kamera mati untuk mikrofon saja, atau nyalakan keduanya.</li>
  <li>Di Discord, Zoom, OBS, atau browser, pilih <b>CABLE Output</b> (atau kabel virtual Anda) sebagai mikrofon.</li>
  <li>Bicara dan atur gain di Pengaturan → Mikrofon.</li>
</ol>
<p>Jika Discord atau Zoom tetap tidak menangkap suara, lihat <a href="../../troubleshooting/#no-audio-discord" hreflang="en">panduan pemecahan masalah audio (EN)</a>.</p>`,
      },
      {
        id: 'linux',
        h2: 'Penyiapan di Linux',
        html: `
<p>Di Linux mikrofon tidak butuh <code>sudo</code> atau DKMS: perangkat <code>Plugcam Microphone</code> langsung muncul lewat PipeWire atau PulseAudio. Lihat juga <a href="../../linux/" hreflang="en">panduan Linux (EN)</a>.</p>`,
      },
      {
        id: 'connection',
        h2: 'USB atau Wi-Fi',
        html: `
<ul>
  <li><b>Kabel USB:</b> aktifkan Opsi developer → Debugging USB di HP, colokkan kabel data, lalu ketuk <b>Izinkan</b>.</li>
  <li><b>Wi-Fi:</b> di jaringan yang sama, buka <b>Ponsel dan Wi-Fi</b> di Plugcam lalu pasangkan sekali dengan kode QR atau kode 6 digit (Debugging nirkabel). Setelah itu tersambung otomatis.</li>
</ul>`,
      },
      {
        id: 'compare',
        h2: 'Perbandingan Plugcam dengan WO Mic dan AudioRelay',
        html: `
<p>Diperiksa pada Desember 2026 dengan tautan ke situs resmi masing-masing.</p>
<div class="table compact">
<table>
  <thead>
    <tr><th></th><th class="us">Plugcam</th><th><a href="https://wolicheng.com/womic/">WO Mic</a></th><th><a href="https://audiorelay.net/">AudioRelay</a></th></tr>
  </thead>
  <tbody>
    <tr><th scope="row">Aplikasi di HP</th><td class="us">tidak ada</td><td>ada</td><td>ada (Android 5+)</td></tr>
    <tr><th scope="row">PC</th><td class="us">Windows 10/11, Linux (x64)</td><td>hanya Windows (Linux dihentikan)</td><td>Windows, Linux, macOS</td></tr>
    <tr><th scope="row">Batas &amp; iklan</th><td class="us">tanpa iklan &amp; tanpa batas waktu</td><td>freeware</td><td>ada iklan &amp; batas waktu di versi gratis</td></tr>
    <tr><th scope="row">Open source</th><td class="us">ya, Apache-2.0</td><td>tidak</td><td>tidak</td></tr>
  </tbody>
</table>
</div>
<p class="note">WO Mic mendukung Bluetooth dan Android versi lama; AudioRelay juga bisa memutar suara PC ke HP dan mendukung macOS. Pilih Plugcam jika Anda tidak ingin memasang APK di HP, butuh open source tanpa iklan, atau ingin webcam dan mikrofon sekaligus. Lihat juga <a href="../../droidcam-alternative/#mic-apps" hreflang="en">perbandingan lengkap DroidCam &amp; WO Mic (EN)</a>.</p>`,
      },
    ],
    faq: [
      ['Apakah perlu memasang aplikasi di HP Android?', 'Tidak. Plugcam menjalankan server sementara lewat debugging USB selama streaming dan menghapusnya saat berhenti. Tanpa APK dan tanpa root.'],
      ['Apakah perlu VB-CABLE jika sudah pakai Voicemeeter atau Steam Streaming Microphone?', 'Tidak. Plugcam langsung memakai kabel virtual yang sudah terpasang.'],
      ['Apakah benar-benar gratis tanpa iklan dan batas waktu?', 'Ya, gratis dan open source (Apache-2.0), tanpa iklan, tanpa batas waktu, tanpa akun, dan tanpa telemetri.'],
    ],
  },
  {
    key: 'de',
    slug: 'de',
    guideSlug: 'android-microphone',
    path: 'de/android-microphone/',
    hreflang: 'de',
    code: 'DE',
    endonym: 'Deutsch',
    english: 'German',
    ogLocale: 'de_DE',
    published: '2026-12-16',
    updated: '2026-12-21',
    langNote: '(teils auf Englisch)',
    months: ['Januar', 'Februar', 'März', 'April', 'Mai', 'Juni', 'Juli', 'August', 'September', 'Oktober', 'November', 'Dezember'],
    dateFormat: '{d}. {m} {y}',
    langLabel: 'Sprache',
    nav: { compare: 'Vergleich', faq: 'FAQ' },
    download: 'Plugcam herunterladen',
    overview: 'Übersicht',
    final: 'Probier es mit deinem Smartphone aus',
    footerLicense: 'Plugcam ist freie Software unter <a href="https://github.com/Qwinty/plugcam/blob/main/LICENSE">Apache-2.0</a>, von Maxim Esipov.',
    footerUpdated: 'Aktualisiert am {date}',
    guidesLabel: 'Anleitungen',
    guideLinks: { windows: 'Windows-Einrichtung', linux: 'Linux-Einrichtung', mic: 'Android-Mikrofon am PC', alt: 'DroidCam- & WO-Mic-Alternative', trouble: 'Fehlerbehebung' },
    title: 'Android-Handy als PC-Mikrofon ohne Handy-App | Plugcam',
    description: 'Android-Handy per USB/WLAN als Mikrofon für Windows & Linux mit Plugcam. Ohne Handy-App, Werbung & Zeitlimit — Open-Source-Alternative zu WO Mic & AudioRelay.',
    ogTitle: 'Android-Handy als PC-Mikrofon nutzen – ohne App auf dem Smartphone',
    h1: 'Android-Handy als PC-Mikrofon nutzen – ohne App auf dem Smartphone',
    lead: 'Plugcam ist eine grafische Desktop-App (GUI), die das Mikrofon deines Android-Handys per USB oder WLAN an Windows oder Linux überträgt – allein oder zusammen mit der Webcam. Auf dem Smartphone wird nichts installiert. Reiner Mikrofonmodus ab Android 11, mit Kamera ab Android 12.',
    llmsSummary: 'German guide: how to use an Android phone as a Windows or Linux PC microphone with Plugcam (no phone app, comparison with WO Mic and AudioRelay).',
    breadcrumb: 'Android-Mikrofon am PC',
    faqHeading: 'Häufige Fragen',
    sections: [
      {
        id: 'how-it-works',
        h2: 'So funktioniert es',
        html: `
<p>Plugcam hat getrennte Schaltflächen für Kamera und Mikrofon im Fenster und im Infobereich. Du kannst beides einzeln oder zusammen nutzen; ist das Mikrofon aus, entsteht keinerlei Audio-Last. Ein Verstärkungsregler mit sanftem Limiter und Mikrofon-Presets sind eingebaut. Übertragen wird nur das Handy-Mikrofon, nicht die Medienwiedergabe des Smartphones.</p>`,
      },
      {
        id: 'windows',
        h2: 'Einrichtung unter Windows',
        html: `
<p>Windows hat kein eingebautes virtuelles Mikrofon, daher leitet Plugcam deine Stimme in ein virtuelles Audiokabel.</p>
<ol>
  <li><a href="{winExe}">Plugcam für Windows installieren</a> (oder ein anderes Paket im <a href="${RELEASES}">aktuellen Release</a> wählen; <a href="${SECURITY}">Download prüfen</a>) und das Smartphone per USB oder WLAN verbinden. Details gibt es in der <a href="../../windows/" hreflang="en">Windows-Anleitung (EN)</a>.</li>
  <li>Auf die Mikrofon-Taste klicken. Falls VB-CABLE, Voicemeeter oder Steam Streaming Microphone bereits installiert ist, nutzt Plugcam dieses Kabel. Sonst bietet es an, den kostenlosen offiziellen VB-CABLE-Treiber zu installieren (Signatur wird geprüft, deine Standard-Ausgabegeräte bleiben erhalten; eventuell ist ein Neustart nötig).</li>
  <li>Kamera ausgeschaltet lassen für reinen Mikrofonbetrieb oder beides aktivieren.</li>
  <li>In Discord, Zoom, OBS oder im Browser <b>CABLE Output</b> (bzw. dein Kabel) als Mikrofon wählen.</li>
  <li>Sprechen und den Pegel unter Einstellungen → Mikrofon prüfen.</li>
</ol>
<p>Falls Discord oder Zoom trotzdem keinen Ton erhalten, hilft die <a href="../../troubleshooting/#no-audio-discord" hreflang="en">Fehlerbehebung für Mikrofon-Audio (EN)</a>.</p>`,
      },
      {
        id: 'linux',
        h2: 'Einrichtung unter Linux',
        html: `
<p>Unter Linux braucht das Mikrofon weder <code>sudo</code> noch DKMS: es erscheint über PipeWire oder PulseAudio direkt als <code>Plugcam Microphone</code>. Für die Paketinstallation siehe die <a href="../../linux/" hreflang="en">Linux-Anleitung (EN)</a>.</p>`,
      },
      {
        id: 'connection',
        h2: 'USB oder WLAN',
        html: `
<ul>
  <li><b>USB-Kabel:</b> Entwickleroptionen → USB-Debugging aktivieren, Datenkabel anschließen und auf <b>Zulassen</b> tippen.</li>
  <li><b>WLAN:</b> im selben Netzwerk in Plugcam <b>Smartphones und WLAN</b> öffnen und einmal per QR-Code oder 6-stelligem Code (Kabelloses Debugging) koppeln. Danach verbindet es sich automatisch.</li>
</ul>`,
      },
      {
        id: 'compare',
        h2: 'Plugcam im Vergleich zu WO Mic und AudioRelay',
        html: `
<p>Stand Dezember 2026 mit Links zu den jeweiligen Herstellerseiten.</p>
<div class="table compact">
<table>
  <thead>
    <tr><th></th><th class="us">Plugcam</th><th><a href="https://wolicheng.com/womic/">WO Mic</a></th><th><a href="https://audiorelay.net/">AudioRelay</a></th></tr>
  </thead>
  <tbody>
    <tr><th scope="row">App auf dem Handy</th><td class="us">keine</td><td>ja</td><td>ja (Android 5+)</td></tr>
    <tr><th scope="row">PC</th><td class="us">Windows 10/11, Linux (x64)</td><td>nur Windows (Linux eingestellt)</td><td>Windows, Linux, macOS</td></tr>
    <tr><th scope="row">Limits &amp; Werbung</th><td class="us">keine Werbung, kein Zeitlimit</td><td>Freeware</td><td>Werbung und Zeitlimit in der Gratis-Version</td></tr>
    <tr><th scope="row">Open Source</th><td class="us">ja, Apache-2.0</td><td>nein</td><td>nein</td></tr>
  </tbody>
</table>
</div>
<p class="note">WO Mic unterstützt Bluetooth und ältere Android-Geräte; AudioRelay überträgt auch PC-Ton aufs Handy und läuft unter macOS. Wähle Plugcam, wenn du keine APK installieren möchtest, eine werbefreie Open-Source-Lösung suchst oder Kamera und Mikrofon in einer App willst. Siehe auch den <a href="../../droidcam-alternative/#mic-apps" hreflang="en">vollständigen Vergleich mit DroidCam &amp; WO Mic (EN)</a>.</p>`,
      },
    ],
    faq: [
      ['Muss ich eine App auf meinem Android-Handy installieren?', 'Nein. Plugcam startet während der Übertragung einen temporären Server per USB-Debugging und entfernt ihn beim Beenden. Keine APK, kein Root.'],
      ['Brauche ich VB-CABLE, wenn ich schon Voicemeeter oder Steam Streaming Microphone habe?', 'Nein. Plugcam erkennt und nutzt vorhandene virtuelle Kabel automatisch.'],
      ['Ist Plugcam wirklich kostenlos, ohne Werbung und Zeitlimit?', 'Ja, Open Source unter Apache-2.0, ohne Werbung, ohne Zeitlimit, ohne Konto und ohne Telemetrie.'],
    ],
  },
];
