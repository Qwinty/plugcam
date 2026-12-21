// Strings may hold trusted inline HTML. Placeholders: {version} {win} {zip} {deb} {rpm} {appImage} {date} {langs} {windowsGuide} {linuxGuide} {micGuide}.
export default {
  size: { unit: 'MB', decimal: ',', sep: ' ' },
  months: ['janeiro', 'fevereiro', 'março', 'abril', 'maio', 'junho', 'julho', 'agosto', 'setembro', 'outubro', 'novembro', 'dezembro'],
  dateFormat: '{d} de {m} de {y}',

  title: "Celular Android como webcam e microfone no PC (Grátis) | Plugcam",
  description: "App desktop leve em Rust (GUI) para Windows e Linux: Android como webcam e microfone via USB/Wi-Fi. Alternativa grátis ao DroidCam, Iriun e WO Mic sem APK.",
  ogTitle: 'Plugcam: seu celular Android como webcam e microfone para Windows e Linux',
  ogDescription: "App leve em Rust (USB/Wi-Fi): webcam e microfone sem app no celular, OBS nem marca d’água. Grátis e open source.",
  ldDescription: "App desktop leve em Rust (GUI), grátis e open source: Android como webcam e microfone para Windows e Linux por USB/Wi-Fi, sem APK, OBS nem marca d’água.",

  langLabel: 'Idioma',
  nav: { compare: 'Comparação', faq: 'Perguntas' },
  guides: {
    label: "Guias",
    windows: "Configuração no Windows",
    linux: "Configuração no Linux",
    mic: "Microfone Android no PC",
    alt: "Alternativa ao DroidCam e WO Mic",
    trouble: "Solução de problemas",
    langNote: "(parte em inglês)",
  },

  h1: 'Seu celular Android como webcam e microfone no Windows e no Linux',
  lede: "Um aplicativo desktop gráfico leve em Rust (GUI) para Windows e Linux — câmera, microfone ou os dois, por USB ou Wi-Fi, com um botão. Sem app no celular, sem linha de comando, sem OBS nem marca d’água. Alternativa grátis e open source ao DroidCam, Iriun, iVCam e WO Mic.",
  download: 'Baixar o Plugcam',
  source: 'Código-fonte no GitHub',
  dl: {
    winExe: "Instalador Windows ({win})",
    winZip: "Zip portátil ({zip})",
    linDeb: "Linux .deb ({deb})",
    linRpm: "Fedora .rpm ({rpm})",
    linAppImage: "AppImage ({appImage})",
    all: "Todas as versões e SHA-256",
    note: "Executável do Windows sem assinatura digital — <a href=\"https://github.com/Qwinty/plugcam/blob/main/SECURITY.md\">verifique primeiro o SHA-256</a>; o SmartScreen pode avisar na primeira abertura (Mais informações → Executar assim mesmo).",
  },
  meta: 'Versão {version} · {win} no Windows, {deb} em .deb no Linux · Android 12+ (microfone: 11+) · Apache-2.0',
  shotAlt: 'A janela principal do Plugcam com a área de prévia e os controles de câmera, microfone, lente e cor à direita',

  why: {
    h2: 'Por que o Plugcam',
    sub: 'A “Plugcam Camera” aparece junto das suas outras câmeras no Zoom, Discord, Telegram Desktop, OBS, Chrome, Edge e Firefox — e em instalações no Windows 11, o modo opcional Câmera do Windows 11 também a deixa visível no app Câmera do Windows, no novo Microsoft Teams e em apps da Microsoft Store.',
    cards: [
      ['Nada no celular', 'Enquanto você transmite, o Plugcam roda a parte de câmera do scrcpy pela depuração USB e a remove quando você para. Sem APK e sem root.'],
      ['USB ou Wi-Fi', 'Pareie o celular uma vez por código QR ou por um código de seis dígitos, ou tire-o do cabo e passe para o Wi-Fi com um clique. Ele reconecta sozinho e continua no celular que você escolheu.'],
      ['Até 4K, 30 ou 60 fps', '4K se a câmera do celular captar e 60 fps em celulares compatíveis. H.264 por hardware (e H.265/HEVC opcional em PCs Windows compatíveis); decodificado na GPU no Windows e com OpenH264 no Linux.'],
      ['Microfone do celular também', 'Envie o <a href="{micGuide}">microfone do celular</a> junto com a câmera ou sozinho, por USB ou Wi-Fi, com ganho e limitador suave. Usa um cabo virtual (ou VB-CABLE em um clique) no Windows e PipeWire ou PulseAudio no Linux — sem APK, FFmpeg nem root.'],
      ['Leve para o seu PC', 'No Windows, 5 MB de memória na bandeja, menos de 1% da CPU transmitindo e transmissão opcional sob demanda (o celular aguarda um app abrir a câmera). Um instalador de {win} para Windows, um <code>.deb</code> de {deb} para Linux ou um <code>.rpm</code> de {rpm} para Fedora.'],
      ['Grátis para sempre', 'Sem marca d’água, anúncios, limite de tempo, conta nem telemetria. O vídeo nunca sai do seu PC e da sua rede local.'],
      ['Todos os controles da câmera', 'Câmera traseira ou frontal e cada lente, Pausar vídeo com tela neutra, zoom, corte, formatos de saída 16:9 / 4:3 / 1:1 / 9:16, lanterna, rotação, imagem espelhada e controles de cor.'],
      ['Windows e Linux', 'Windows 10 e 11 (DirectShow por padrão + câmera Media Foundation opcional no Windows 11; instalador ou zip portátil com atualizações assinadas em um clique) e Linux de 64 bits (<code>.deb</code>, <code>.rpm</code> ou AppImage com <code>v4l2loopback</code>).'],
      ['13 idiomas', '{langs}.'],
    ],
  },

  start: {
    h2: 'Como começar',
    sub: 'Na primeira vez são três passos. Depois disso, é só conectar o celular, ou estar na mesma rede Wi-Fi, e apertar um botão.',
    steps: [
      ['Instale o Plugcam', 'Na <a href="https://github.com/Qwinty/plugcam/releases/latest">versão mais recente</a>: no Windows, execute o instalador ou o zip portátil (pede permissão de administrador uma vez, para adicionar a câmera; <a href="{windowsGuide}">configuração no Windows</a>). No Linux, instale o <code>.deb</code>, o <code>.rpm</code> (Fedora) ou o AppImage, mais o <code>v4l2loopback</code>, e clique em “Adicionar câmera” (<a href="{linuxGuide}">configuração no Linux</a>).'],
      ['Ative a depuração USB', 'No celular: Configurações → Sobre o telefone, toque sete vezes em Número da versão e depois em Opções do desenvolvedor → Depuração USB. O guia inicial do Plugcam adapta os passos para Samsung, Xiaomi, Pixel e OnePlus.'],
      ['Conecte e transmita', 'Toque em Permitir no celular e clique em Ligar câmera. No seu app de vídeo, escolha Plugcam Camera. Para o Wi-Fi, abra Celulares e Wi-Fi no painel lateral e pareie o celular por código QR ou código de pareamento, ou clique em Pelo cabo. Quer também o <a href="{micGuide}">microfone do celular</a>? Clique no botão de microfone ao lado do botão da câmera: no Linux funciona de cara, e no Windows o Plugcam usa um cabo virtual que você já tenha ou instala o VB-CABLE para você.'],
    ],
  },

  alpha: 'alfa',
  compare: {
    h2: 'Comparação com outros apps',
    sub: 'Os apps que as pessoas costumam testar primeiro, em setembro de 2026 (linha do microfone verificada em dezembro de 2026). Os planos gratuitos mudam com frequência, então cada nome leva à página do próprio fabricante.',
    apps: [
      ['App no celular', 'nenhum', 'sim', 'sim', 'sim', 'sim', 'Link to Windows'],
      ['Imagem grátis', 'até 4K, 30 ou 60 fps', '640×480; HD com marca d’água', 'até 4K, com marca d’água', 'marca d’água; 640×480 após o teste', 'até 720p', '720p'],
      ['Anúncios', 'não', 'sim', 'sim', 'sim', 'não', 'não'],
      ['Conexão', 'USB, Wi-Fi', 'USB, Wi-Fi', 'USB, Wi-Fi', 'USB, Wi-Fi', 'USB, Wi-Fi', 'Wi-Fi + Bluetooth'],
      ['Microfone do celular', 'sim (USB ou Wi-Fi, sem anúncios nem limite de tempo)', 'sim', 'sim', 'sim (valem os limites do teste)', 'sim (controles de áudio: só macOS)', 'não'],
      ['Código aberto', 'sim, Apache-2.0', 'só o cliente para PC', 'não', 'não', 'não', 'não'],
      ['Download para Windows', '{win}', '98 MB', '8,8 MB, precisa do .NET Desktop Runtime', 'cerca de 43 MB', 'cerca de 475 MB', 'já vem no Windows 11'],
    ],
    note: 'O Plugcam envia o microfone do celular (desde a versão 0.4.0) e oferece uma câmera Media Foundation opcional no Windows 11 (desde a versão 0.5.0) para o app Câmera do Windows, o novo Microsoft Teams e apps da Microsoft Store.',
    projectsH2: 'Outros projetos de código aberto',
    projectsSub: 'O Plugcam entrega no Windows e no Linux um app de desktop simples de um botão para webcam e microfone via ADB sem instalar nada no celular e sem OBS (o Telescope também oferece um modo de câmera pelo navegador sem app). Os outros oferecem versões mais antigas do Android, Google Play ou efeitos de áudio. O scrcpy, base do Plugcam, é de linha de comando; o Plugcam transforma a captura de câmera e microfone em uma GUI de um botão com prévia e controles. Conferido no README de cada projeto em dezembro de 2026.',
    projects: [
      ['App no celular', 'nenhum', 'APK (ou câmera no navegador)', 'APK', 'APK', 'app (Google Play)', 'APK', 'nenhum'],
      ['Webcam virtual', 'sim: DirectShow (Win) + MF opcional (Win 11), v4l2loopback (Linux)', 'sim: MF (Win 11), DirectShow (Win 10), v4l2loopback (Linux)', 'sim: MF (Win 11), DirectShow (Win 10), v4l2loopback (Linux)', 'sim, DirectShow (Windows)', 'sim, DirectShow (Windows)', 'sim, Media Foundation (Windows 11 22H2+)', 'via OBS no Windows; v4l2loopback no Linux'],
      ['Microfone do celular', 'sim (VB-CABLE no Win; PipeWire/PulseAudio no Linux)', 'sim', 'sim (WASAPI / PipeWire, RNNoise)', 'não', 'não', 'não', 'áudio no PC (precisa de cabo virtual)'],
      ['Conexão', 'USB, Wi-Fi', 'USB, Wi-Fi', 'USB, Wi-Fi, Bluetooth (áudio, Windows)', 'USB, Wi-Fi', 'USB, Wi-Fi', 'USB', 'USB, Wi-Fi'],
      ['Android', '12+ (mic: 11+)', '8.0+ (ou iPhone no navegador)', '8.0+', '7.0+', '8.0+', '8.0+', '12+ para a câmera'],
      ['No PC', 'GUI simples de um botão com prévia, controles e guia inicial (Win + Linux)', 'GUI completa com controles Pro e plugins (Win + Linux)', 'GUI no Windows; CLI e diálogos no Linux', 'GUI básica (Windows)', 'GUI (Windows)', 'app na bandeja do Windows (alpha)', 'linha de comando; a janela só mostra o vídeo'],
      ['Instalação', 'instalador ou zip no Windows (autoatualiza); .deb, .rpm ou AppImage no Linux', 'instalador ou zip no Windows; AppImage ou tar.gz no Linux', 'instalador no Windows; .deb, .rpm ou AppImage no Linux', 'zip e depois install.bat como administrador', 'instalador Windows', 'zip, sem instalador', 'zip ou winget'],
      ['Licença', 'Apache-2.0', 'AGPL-3.0', 'MIT', 'MIT', 'GPL-3.0', 'GPL-2.0', 'Apache-2.0'],
    ],
  },

  faq: {
    h2: 'Perguntas frequentes',
    sub: 'Respostas curtas para o que mais perguntam.',
    items: [
      ['Dá para usar o celular Android como webcam no Windows ou no Linux sem instalar app no celular?', 'Sim, é isso que o Plugcam faz. Ele inicia a parte de câmera do scrcpy no celular pela depuração USB enquanto você transmite e a remove quando você para. Nenhum APK é instalado, e o celular não precisa de root, só de Android 12 ou mais novo. Celulares com Android 14 ou mais novo também podem ter um modo de webcam USB próprio, se o fabricante o ativou (os Pixel ativam).'],
      ['Existe alternativa grátis e de código aberto ao DroidCam, Iriun, iVCam ou WO Mic?', 'O Plugcam é uma. Ele é de código aberto, sob a Apache-2.0, e dá até 4K a 30 fps, ou 60 fps em celulares compatíveis, por USB ou Wi-Fi, sem marca d’água, anúncios, limite de tempo nem conta. Desde a versão 0.4.0, ele também envia o microfone do celular. Veja a <a href="#compare">comparação</a>.'],
      ['Quais apps conseguem usar a Plugcam Camera?', 'No Windows, o DirectShow funciona de imediato no Zoom, Discord, Telegram Desktop, OBS, Chrome, Edge e Firefox (incluindo o Google Meet). No Windows 11, com o Plugcam instalado em <code>Program Files</code>, ative <b>Configurações → Vídeo → Câmera do Windows 11</b> (uma confirmação de administrador) para expor a <b>Plugcam Camera</b> também via Media Foundation no app Câmera do Windows, na prévia das Configurações do Windows, no novo Microsoft Teams e em outros apps da Microsoft Store. No Linux, a Plugcam Camera é um dispositivo V4L2 (<code>v4l2loopback</code>), então os apps que leem câmeras V4L2 a enxergam.'],
      ['Preciso do OBS?', 'Não. O Plugcam registra a própria câmera, então os programas de vídeo de desktop a enxergam diretamente. Com o scrcpy puro no Windows, você teria que capturar a janela dele no OBS e ligar a câmera virtual do OBS.'],
      ['O Plugcam funciona pelo Wi-Fi?', 'Sim, desde a versão 0.2.0. Abra Celulares e Wi-Fi e pareie o celular uma vez por código QR ou por um código de seis dígitos de Opções do desenvolvedor → Depuração por Wi-Fi, ou clique em Pelo cabo para passar para o Wi-Fi um celular que está no cabo. Celulares pareados se conectam sozinhos quando aparecem na rede. Pelo Wi-Fi, a imagem nunca fica mais que cerca de meio segundo atrasada: o Plugcam pula para a frente em vez de deixar o atraso se acumular e reduz a taxa de bits se a rede não der conta.'],
      ['O Plugcam transmite o som?', 'Sim, o microfone do celular, desde a versão 0.4.0. Clique no botão de microfone ao lado do botão da câmera, ou ative-o na bandeja, para enviar só a câmera (o padrão), a câmera e o microfone, ou só o microfone, por USB ou Wi-Fi. Ele vem desligado e, desligado, não gera nenhum processamento de áudio. No Windows, o som vai para um cabo virtual: o Plugcam encontra um que você já tenha ou instala sob demanda o VB-CABLE oficial (1,3 MB), e nos seus apps você escolhe a saída desse cabo como microfone (no VB-CABLE, <code>CABLE Output</code>). No Linux, o Plugcam cria um dispositivo <code>Plugcam Microphone</code> via PipeWire ou PulseAudio, sem <code>sudo</code>. Ele envia só o microfone do celular, não o som que o celular toca; o modo só microfone funciona a partir do Android 11 (a câmera exige Android 12 ou mais recente). Veja o <a href="{micGuide}">guia de configuração do microfone Android</a>.'],
      ['O Plugcam funciona no Linux?', 'Sim, desde a versão 0.3.0, no Linux de 64 bits, como pacote <code>.deb</code>, pacote nativo <code>.rpm</code> para Fedora ou AppImage (veja a <a href="{linuxGuide}">configuração no Linux</a>). A câmera virtual usa o <code>v4l2loopback</code>, e o Plugcam consegue carregá-lo com um clique, sem mexer no que você já tem configurado (como a câmera virtual do OBS). O vídeo é decodificado na CPU com o OpenH264. No Linux, as atualizações não se instalam sozinhas: o Plugcam avisa e abre a página da versão. O microfone do celular aparece como <code>Plugcam Microphone</code> via PipeWire ou PulseAudio.'],
      ['O Plugcam funciona com iPhone ou no macOS?', 'Não, o Plugcam precisa de um celular Android e de um PC com Windows ou Linux. Num Mac com iPhone, a Câmera de Continuidade já vem no sistema.'],
      ['Quais celulares Android funcionam com o Plugcam?', 'Para a câmera é preciso Android 12 ou mais novo, porque o scrcpy só consegue capturar a câmera a partir do Android 12; o modo só microfone funciona a partir do Android 11. Ele foi feito e testado com um OnePlus 11R (Android 15) e o Chrome; outros celulares devem funcionar do mesmo jeito. Alguns celulares listam lentes que não transmitem para apps de terceiros; o Plugcam percebe, oculta a lente e troca para a câmera principal. Se o seu celular ou app não funcionar, <a href="https://github.com/Qwinty/plugcam/issues">abra uma issue</a> com o modelo do celular e o app. No Plugcam, Configurações → Diagnóstico → Salvar relatório cria um arquivo para anexar.'],
      ['É seguro?', 'Sim. O Plugcam não tem servidores nem telemetria: vídeo e som vão apenas do seu celular para o seu PC. Ele só se conecta à internet para verificar atualizações no GitHub (dá para desativar) e, se você pedir, para baixar o VB-CABLE da VB-Audio. O Windows pode mostrar “O Windows protegeu seu computador”, porque o Plugcam ainda não tem assinatura de código: clique em <b>Mais informações → Executar assim mesmo</b>. O código é aberto no <a href="https://github.com/Qwinty/plugcam">GitHub</a>, e a <a href="https://github.com/Qwinty/plugcam/blob/main/SECURITY.md">política de segurança</a> explica como verificar um download.'],
      ["O Plugcam é uma interface gráfica (GUI) para o scrcpy?", "O Plugcam é um aplicativo desktop gráfico (GUI) completo com prévia ao vivo, botões de câmera e microfone, Pausar vídeo, controles de lente, zoom, corte e cor, pareamento Wi-Fi e ícone na bandeja — sem precisar de terminal no dia a dia. Por baixo dos panos, ele usa o <code>scrcpy-server</code> via ADB para capturar sem APK e traz seu próprio decodificador nativo em Rust, câmera virtual DirectShow / Media Foundation do Windows 11 / <code>v4l2loopback</code> e microfone virtual."],
    ],
  },

  final: 'Experimente com o seu celular',
  footer: {
    license: 'O Plugcam é software livre sob a licença <a href="https://github.com/Qwinty/plugcam/blob/main/LICENSE">Apache-2.0</a>, de Maxim Esipov. Baseado no <a href="https://github.com/Genymobile/scrcpy">scrcpy</a>, no <a href="https://github.com/tshino/softcam">Softcam</a> e no <a href="https://github.com/cisco/openh264">OpenH264</a>.',
    updated: 'Atualizado em {date}',
    codeSigning: "Política de assinatura de código",
  },
};
