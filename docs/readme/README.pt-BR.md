<p align="center">
  <img src="../../src-tauri/icons/128x128@2x.png" width="112" height="112" alt="Logo do Plugcam">
</p>

<h1 align="center">Plugcam</h1>

<p align="center">
  <b>Aplicativo desktop gráfico (GUI): seu celular Android como webcam e microfone no Windows e no Linux.</b><br>
  USB ou Wi-Fi, um botão. Sem app no celular, sem linha de comando, sem OBS nem marca d’água.<br>
  Uma alternativa grátis e de código aberto ao DroidCam, Iriun, iVCam e WO Mic.
</p>

<p align="center">
  <a href="https://github.com/Qwinty/plugcam/releases/latest"><img src="https://img.shields.io/github/v/release/Qwinty/plugcam?include_prereleases&label=download&color=0a64c2" alt="Baixar"></a>
  <a href="https://qwinty.github.io/plugcam/pt-br/"><img src="https://img.shields.io/badge/website-qwinty.github.io-0a64c2" alt="Site"></a>
  <img src="https://img.shields.io/badge/Windows-10%20%7C%2011-0a64c2" alt="Windows 10 e 11">
  <img src="https://img.shields.io/badge/Linux-x86--64-0a64c2" alt="Linux, x86-64">
  <img src="https://img.shields.io/badge/Android-12%2B%20(mic%2011%2B)-3ddc84" alt="Android 12+ (microfone 11+)">
  <a href="../../LICENSE"><img src="https://img.shields.io/github/license/Qwinty/plugcam?color=555" alt="Licença: Apache-2.0"></a>
</p>

<p align="center">
  <a href="#como-começar">Como começar</a> ·
  <a href="#documentação">Documentação</a> ·
  <a href="#comparação">Comparação</a> ·
  <a href="#solução-de-problemas">Problemas</a> ·
  <a href="../../README.md#build-from-source">Código e compilação</a>
</p>

<p align="center">
  <a href="../../README.md">English</a> ·
  <a href="README.ru.md">Русский</a> ·
  <a href="README.de.md">Deutsch</a> ·
  <a href="README.es.md">Español</a> ·
  <a href="README.fr.md">Français</a> ·
  <b>Português</b> ·
  <a href="README.zh-CN.md">简体中文</a> ·
  <a href="README.ja.md">日本語</a>
</p>

<p align="center">
  <img src="https://github.com/user-attachments/assets/210a2276-381a-4d6c-aeb7-60f995049b4e" width="800" alt="Demo do Plugcam: ligar a câmera, zoom, recorte, proporções de tela e microfone do celular">
</p>

<details>
<summary>Assistir à demo completa em 30 fps (0:34)</summary>

https://github.com/user-attachments/assets/6d505b68-8ea7-4996-96c7-9bba302664ec

</details>

<table>
  <tr><td><b>Nada para instalar no celular</b></td><td>Sem APK e sem root: conversa com o Android pela depuração USB, executa o servidor de câmera do <a href="https://github.com/Genymobile/scrcpy">scrcpy</a> só durante a transmissão e o remove ao parar.</td></tr>
  <tr><td><b>USB ou Wi-Fi</b></td><td>Pareie uma vez por código QR ou código de 6 dígitos, ou clique em <i>Pelo cabo</i> para passar ao Wi-Fi. Celulares pareados conectam sozinhos, permanecem fixados, mantêm o atraso abaixo de ~0,5 s (ajustando a taxa de bits) e reconectam em quedas rápidas segurando o último quadro.</td></tr>
  <tr><td><b>Webcam virtual de verdade</b></td><td>Registra a <b>Plugcam Camera</b> via DirectShow no Windows (Zoom, Discord, Telegram Desktop, OBS, Chrome, Edge, Firefox, Google Meet), modo opcional <b>Media Foundation no Windows 11</b> (Câmera do Windows, novo Microsoft Teams, apps da Microsoft Store) e V4L2 (<code>v4l2loopback</code>) no Linux.</td></tr>
  <tr><td><b>Microfone do celular incluso</b></td><td>Só câmera (padrão, sem carga de áudio), câmera + microfone ou só microfone, por USB ou Wi-Fi. Processado em Rust com ganho e limitador suave; cabo virtual existente ou VB-CABLE em um clique no Windows, PipeWire/PulseAudio (sem <code>sudo</code>) no Linux.</td></tr>
  <tr><td><b>Até 4K e controles completos</b></td><td>Até 4K se a câmera do celular captar, a 30 fps (ou 60 fps onde suportado). H.264 por hardware (e H.265/HEVC opcional em PCs Windows compatíveis) e OpenH264 no Linux. Pausar vídeo com tela neutra, lentes, zoom 1×/2×/5×, corte, 16:9 / 4:3 / 1:1 / 9:16, rotação, espelho, lanterna e cores.</td></tr>
  <tr><td><b>Leve e grátis para sempre</b></td><td>Instalador de 6,6 MB no Windows (4,4 MB <code>.deb</code> no Linux, 5,8 MB <code>.rpm</code> no Fedora); no Windows, 5 MB de RAM na bandeja, menos de 1% de CPU transmitindo e transmissão opcional sob demanda (o celular aguarda um app abrir a câmera). Apache-2.0, sem anúncios, conta nem telemetria, 13 idiomas.</td></tr>
</table>

---

## Como começar

### Windows

1. **Instale.** Baixe `Plugcam_x.y.z_x64-setup.exe` na [versão mais recente](https://github.com/Qwinty/plugcam/releases/latest) e execute (pede permissão de administrador uma vez para registrar a câmera). Prefere portátil? Extraia `Plugcam_x.y.z_x64-portable.zip` e execute `Plugcam.exe` (também pede permissão de administrador uma vez na primeira execução).
2. **Ative a depuração USB** no celular: *Configurações → Sobre o telefone*, toque sete vezes em *Número da versão*, depois *Configurações → Sistema → Opções do desenvolvedor → Depuração USB*. O guia inicial do Plugcam adapta as instruções por marca para Samsung, Xiaomi/Redmi/POCO, Google Pixel e OnePlus/OPPO/Realme.
3. **Conecte e ligue.** Conecte o celular, toque em *Permitir* e clique em **Ligar câmera**. No seu app de vídeo, escolha **Plugcam Camera**. No Windows 11 (instalado em `Program Files`), ative *Configurações → Vídeo → Câmera do Windows 11* (um aviso UAC) se também precisar do app Câmera do Windows, do novo Microsoft Teams ou de apps da Microsoft Store.
4. **Opcional — Wi-Fi.** Abra *Celulares e Wi-Fi* no painel lateral e pareie por código QR ou código de 6 dígitos (*Opções do desenvolvedor → Depuração por Wi-Fi*), ou clique em *Pelo cabo* enquanto está conectado. Ambos devem estar na mesma rede.
5. **Opcional — microfone do celular.** Clique no botão de microfone ao lado do botão da câmera (ou pela bandeja) para câmera + microfone ou só microfone. O Plugcam reaproveita um cabo virtual existente (VB-CABLE, Voicemeeter, Steam Streaming Microphone) ou instala o VB-CABLE oficial (1,3 MB) em um clique após verificar a assinatura Authenticode da VB-Audio, preservando seus dispositivos padrão (o Windows pode pedir uma reinicialização uma vez). Escolha a saída do cabo (ex.: **CABLE Output**) como microfone no app de chamadas. Veja o [guia de microfone Android](https://qwinty.github.io/plugcam/android-microphone/).

**SmartScreen e atualizações:** o executável do Windows ainda não é assinado, então o SmartScreen pode avisar “O Windows protegeu o computador” — clique em *Mais informações → Executar assim mesmo* ou confira `SHA256SUMS` em [SECURITY.md](../../SECURITY.md). O Plugcam verifica atualizações no GitHub uma vez por dia (desligável nas Configurações); clicar em *Atualizar* baixa, verifica a assinatura, instala e reinicia tanto a versão instalada quanto a portátil.

### Linux

1. **Instale** um pacote x86-64 da [versão mais recente](https://github.com/Qwinty/plugcam/releases/latest):
   - **`.deb` (4,4 MB)** para Debian, Ubuntu e derivados: `sudo apt install ./Plugcam_x.y.z_amd64.deb` (inclui `adb` e regras udev).
   - **`.rpm` (5,8 MB)** para Fedora: `sudo dnf install ./Plugcam-x.y.z-1.x86_64.rpm` (instala `android-tools` e regras udev).
   - **`.AppImage` (80,8 MB)** traz o WebKitGTK para outras distros: `chmod +x Plugcam_*.AppImage` e abra. Instale o `adb` à parte (`sudo apt install adb`, `sudo dnf install android-tools` ou `sudo pacman -S android-tools`).
2. **Instale o `v4l2loopback`:** `sudo apt install v4l2loopback-dkms` (Arch: `v4l2loopback-dkms` no Extra com os cabeçalhos do kernel como `linux-headers`; Fedora: `v4l2loopback` no RPM Fusion). Se nenhuma câmera virtual estiver carregada, o Plugcam mostra **Configurar a câmera virtual → Adicionar câmera**; manualmente: `sudo modprobe v4l2loopback devices=1 card_label="Plugcam Camera" exclusive_caps=1`. Se o `v4l2loopback` já estiver carregado (ex.: `OBS Virtual Camera`), o Plugcam mantém o módulo rodando e reutiliza o dispositivo quando ficar livre.
3. **Conecte e ligue.** Ative a depuração USB (*Opções do desenvolvedor → Depuração USB*), conecte o celular, toque em *Permitir* e clique em **Ligar câmera**. Escolha **Plugcam Camera** (ou a câmera reutilizada) no seu app de vídeo. O Wi-Fi funciona igual ao Windows.
4. **Opcional — microfone do celular.** Clique no botão de microfone ao lado da câmera. Nada a instalar: o Plugcam expõe **Plugcam Microphone** no espaço do usuário via PipeWire (ou PulseAudio), sem `sudo` e sem DKMS.

No Linux, as atualizações apenas avisam e *Atualizar → Baixar* abre o GitHub Releases; instale o novo `.deb`/`.rpm` ou substitua o AppImage você mesmo. A versão para Linux é mais nova e teve menos testes que a de Windows. Guia completo: [Linux setup guide](https://qwinty.github.io/plugcam/linux/); notas sobre Secure Boot/MOK, grupo `video`, bandeja do GNOME e remoção do AppImage estão no [README em inglês](../../README.md#linux).

---

## Documentação

| Recurso | Quando abrir |
|---|---|
| [Site do Plugcam](https://qwinty.github.io/plugcam/pt-br/) | Visão geral completa e perguntas frequentes em português (e mais 10 idiomas). |
| [Guia de microfone Android](https://qwinty.github.io/plugcam/android-microphone/) | Configuração de áudio no Windows (VB-CABLE) e Linux (PipeWire/PulseAudio) e comparação com WO Mic / AudioRelay (em inglês). |
| [Guia de Linux](https://qwinty.github.io/plugcam/linux/) | `.deb`, `.rpm` vs AppImage, `v4l2loopback`, Secure Boot/MOK, Wayland e permissões (em inglês). |
| [SECURITY.md](../../SECURITY.md) | Verificação de checksums (`SHA256SUMS`), atividade de rede e relato de vulnerabilidades. |
| [README em inglês](../../README.md#build-from-source) e [AGENTS.md](../../AGENTS.md) | Arquitetura, compilação do código-fonte, mapa de módulos e contribuição ([CONTRIBUTING.md](../../CONTRIBUTING.md)). |

---

## Capturas de tela

<table>
  <tr>
    <td><img src="../screenshots/main-dark-pt-BR.png" alt="Janela principal do Plugcam no tema escuro"></td>
    <td><img src="../screenshots/settings-pt-BR.png" alt="Janela de configurações do Plugcam no tema claro"></td>
  </tr>
  <tr>
    <td align="center">Tema escuro segue o sistema</td>
    <td align="center">Configurações</td>
  </tr>
  <tr>
    <td><img src="../screenshots/wizard-pt-BR.png" alt="Guia inicial de configuração da depuração USB"></td>
    <td><img src="../screenshots/settings-dark-pt-BR.png" alt="Janela de configurações do Plugcam no tema escuro"></td>
  </tr>
  <tr>
    <td align="center">Guia inicial</td>
    <td align="center">Configurações, tema escuro</td>
  </tr>
</table>

---

## Requisitos e configurações

- **PC:** Windows 10 ou 11 (64 bits x86-64) ou Linux 64 bits x86-64 (Ubuntu, Debian, Fedora, Arch e semelhantes) com `v4l2loopback`, `adb` e PipeWire ou PulseAudio para o microfone.
- **Celular:** Android 12+ para a câmera (Android 11+ para modo só microfone) e cabo USB de dados ou a mesma rede Wi-Fi do PC.
- **Idiomas da interface (13):** English, Deutsch, Español, Français, Italiano, Polski, Português, Türkçe, Українська, Русский, 日本語, 한국어, 简体中文.
- **Arquivo de configurações:** JSON em `%APPDATA%\io.github.plugcam\settings.json` no Windows (`data\settings.json` ao lado de `Plugcam.exe` na versão portátil) ou `$XDG_CONFIG_HOME/io.github.plugcam/settings.json` (normalmente `~/.config/io.github.plugcam/settings.json`) no Linux.

---

## Solução de problemas

| Sintoma | Solução |
|---|---|
| **Celular não detectado** | No Windows o driver USB costuma vir pelo Windows Update; se faltar, instale o [driver USB do Google](https://developer.android.com/studio/run/win-usb) ou o do fabricante. No Linux confirme que o `adb` está instalado (vem com regras udev no `.deb`; no AppImage instale `adb` à parte — veja o [guia de Linux](https://qwinty.github.io/plugcam/linux/)). |
| **“O Windows protegeu o computador” (SmartScreen)** | Build ainda não assinado — clique em *Mais informações → Executar assim mesmo* ou verifique `SHA256SUMS` em [SECURITY.md](../../SECURITY.md). |
| **Conflito com OBS Virtual Camera no Linux** | Pare primeiro a saída da OBS Virtual Camera; o Plugcam mantém o `v4l2loopback` carregado e reutiliza o dispositivo quando ficar livre. |
| **Janela em branco no Linux (NVIDIA / Wayland)** | Inicie o Plugcam com `WEBKIT_DISABLE_DMABUF_RENDERER=1`. |
| **Lente não transmite ou app falha** | O Plugcam oculta lentes bloqueadas para apps de terceiros e volta à câmera principal. Para outros casos, salve um relatório em **Configurações → Diagnóstico → Salvar relatório** (oculta números de série e sua pasta de usuário) e anexe numa [issue](https://github.com/Qwinty/plugcam/issues/new/choose). |

---

## Comparação

Apps comerciais que as pessoas costumam testar primeiro (setembro de 2026; linha do microfone conferida em dezembro de 2026). Planos gratuitos mudam com frequência, então cada nome leva à página oficial.

| | Plugcam | [DroidCam](https://droidcam.app/) | [Iriun](https://iriun.com/) | [iVCam](https://www.e2esoft.com/ivcam/) | [Camo](https://camo.com/pricing) | [Phone Link](https://support.microsoft.com/en-us/windows/apps/phonelink/use-your-mobile-device-s-camera) |
|---|---|---|---|---|---|---|
| App no celular | **nenhum** | sim | sim | sim | sim | Link to Windows |
| Imagem grátis | **até 4K, 30 ou 60 fps** | 640×480; HD com marca d’água | até 4K, com marca d’água | marca d’água; 640×480 após teste | até 720p | 720p |
| Anúncios | **não** | sim | sim | sim | não | não |
| Conexão | **USB, Wi-Fi** | USB, Wi-Fi | USB, Wi-Fi | USB, Wi-Fi | USB, Wi-Fi | Wi-Fi + Bluetooth |
| Microfone do celular | **sim (USB/Wi-Fi, sem anúncios/limite)** | sim | sim | sim (limites de teste) | sim (controles de áudio: só macOS) | não |
| Código aberto | **sim, Apache-2.0** | só cliente PC | não | não | não | não |
| Download Windows | **6,6 MB** | 98 MB | 8,8 MB, precisa do .NET Desktop Runtime | ~43 MB | ~475 MB | vem no Windows 11 |

Duas opções sem app que você talvez já tenha: Android 14+ pode ter modo webcam USB nativo se ativado pelo fabricante (os Pixel têm), e o [scrcpy](https://github.com/Genymobile/scrcpy) mostra a câmera numa janela (exigindo OBS no Windows para virar webcam).

<details>
<summary>Comparação com outros projetos open source (Telescope, Owlmic, VCamdroid, Android Webcam Project, BestCam, scrcpy)</summary>

Conferido no README de cada projeto em dezembro de 2026. Os outros cobrem versões mais antigas do Android, Google Play ou efeitos de áudio; o Plugcam foca em uma interface gráfica simples e leve para Windows e Linux, sem instalar nada no celular e sem OBS.

| | Plugcam | [Telescope](https://github.com/LunarKittyy/Telescope) | [Owlmic](https://github.com/diveshpatil9104/owlmic) | [VCamdroid](https://github.com/darusc/VCamdroid) | [Android Webcam Project](https://github.com/soubhagyajit/Android-Webcam-Project) | [BestCam](https://github.com/OneLimeStudio/BestCam) (alpha) | [scrcpy](https://github.com/Genymobile/scrcpy) |
|---|---|---|---|---|---|---|---|
| App no celular | **nenhum** | APK (ou câmera no navegador) | APK | APK | app (Google Play) | APK | nenhum |
| Webcam virtual | DirectShow (Win) + MF opcional (Win 11), v4l2loopback (Linux) | MF (Win 11), DirectShow (Win 10), v4l2loopback (Linux) | MF (Win 11), DirectShow (Win 10), v4l2loopback (Linux) | DirectShow (Windows) | DirectShow (Windows) | Media Foundation (Win 11 22H2+) | via OBS (Win); v4l2loopback (Linux) |
| Microfone do celular | **sim** (VB-CABLE / PipeWire) | sim | sim (WASAPI / PipeWire, RNNoise) | não | não | não | áudio no PC (precisa de cabo virtual) |
| Conexão | USB, Wi-Fi | USB, Wi-Fi | USB, Wi-Fi, Bluetooth (áudio, Windows) | USB, Wi-Fi | USB, Wi-Fi | USB | USB, Wi-Fi |
| Android | 12+ (mic: 11+) | 8.0+ (ou iPhone no navegador) | 8.0+ | 7.0+ | 8.0+ | 8.0+ | 12+ para câmera |
| No PC | **GUI simples de um botão** com prévia, controles e guia inicial (Win + Linux) | GUI completa com controles Pro e plugins (Win + Linux) | GUI no Windows; CLI e diálogos no Linux | GUI básica (Windows) | GUI (Windows) | app na bandeja do Windows (alpha) | CLI; só janela de vídeo |
| Instalação | instalador/zip Win (autoatualiza); `.deb`/`.rpm`/AppImage no Linux | instalador/zip Win; AppImage/tar.gz no Linux | instalador Win; `.deb`/`.rpm`/AppImage no Linux | zip + `install.bat` (admin) | instalador Windows | zip, sem instalador | zip ou winget |
| Licença | Apache-2.0 | AGPL-3.0 | MIT | MIT | GPL-3.0 | GPL-2.0 | Apache-2.0 |

</details>

### Desempenho

O Plugcam é um app nativo em Rust com uma pequena câmera virtual em C++ e WebView2 do sistema ([Tauri](https://tauri.app), sem Chromium embutido). Decodificação, corte, cores e saída de vídeo ficam em Rust; fechado na bandeja, o WebView2 é encerrado por completo.

Medido no Windows 11 (Ryzen 7 8845HS / Radeon 780M, OnePlus 11R em 1080p30), contando o Plugcam e todos os seus processos do WebView2, média de um minuto com [`scripts/measure.ps1`](../../scripts/measure.ps1) (conjunto de trabalho privado e fatia dos 16 threads, como no Gerenciador de Tarefas; `adb` compartilhado soma ~2 MB):

| Estado | Memória | CPU |
|---|---|---|
| Na bandeja | **5 MB** | 0% |
| Janela aberta, câmera desligada | 80 MB | 0% |
| Transmitindo 1080p30, na bandeja | 75 MB | **0,4%** |
| Transmitindo 1080p30, janela aberta com prévia | 199 MB | 3,4% |

---

## Perguntas frequentes

### Dá para usar o celular Android como webcam no Windows ou no Linux sem instalar app no celular?

Sim. O Plugcam inicia o servidor de câmera do `scrcpy` no celular pela depuração USB enquanto você transmite e o remove ao parar. Nenhum APK é instalado, não precisa de root, apenas Android 12+ (no Android 14+ alguns modelos como os Pixel também trazem modo webcam USB nativo). Veja [Como começar](#como-começar).

### Existe alternativa grátis e de código aberto ao DroidCam, Iriun ou iVCam?

Sim — o Plugcam é código aberto sob Apache-2.0 e entrega até 4K a 30 fps (ou 60 fps onde suportado) mais o microfone do celular, por USB ou Wi-Fi, sem marca d’água, anúncios, limite de tempo nem conta. Veja [Comparação](#comparação).

### Posso usar meu celular Android como microfone para o PC?

Sim. Envie o microfone do celular junto com a câmera ou sozinho (Android 11+ para só microfone), por USB ou Wi-Fi. No Windows, usa um cabo virtual existente ou instala VB-CABLE (1,3 MB; escolha **CABLE Output** nos apps); no Linux, cria **Plugcam Microphone** via PipeWire ou PulseAudio sem `sudo`. Envia apenas o microfone, não o som que o celular toca. Veja o [guia de microfone Android](https://qwinty.github.io/plugcam/android-microphone/).

### Quais apps conseguem usar a Plugcam Camera?

No Windows, o DirectShow funciona direto em Zoom, Discord, Telegram Desktop, OBS, Chrome, Edge, Firefox e chamadas na web como o Google Meet. No Windows 11 instalado em `Program Files`, ative **Configurações → Vídeo → Câmera do Windows 11** (um aviso UAC) para expor a **Plugcam Camera** via Windows Media Foundation no app Câmera do Windows, na prévia das Configurações do Windows, no novo Microsoft Teams e em outros apps da Microsoft Store. No Linux, apps que leem V4L2 (`v4l2loopback`) a enxergam.

### Preciso do OBS?

Não. O Plugcam registra sua própria câmera virtual diretamente, então os apps de vídeo enxergam **Plugcam Camera** sem capturar janela no OBS.

### O Plugcam funciona com iPhone ou no macOS?

Não — o Plugcam é para celulares Android com PC Windows ou Linux. No Mac com iPhone, a Câmera de Continuidade já é nativa.

### Quais celulares Android funcionam?

A câmera exige Android 12+ (requisito do scrcpy); o modo só microfone funciona no Android 11+. Desenvolvido e testado principalmente num OnePlus 11R (Android 15) e Chrome; outros celulares Android 12+ devem funcionar igual. Se o seu não funcionar, relate em [Issues](https://github.com/Qwinty/plugcam/issues/new/choose).

### O Plugcam é uma interface gráfica (GUI) para o scrcpy?

O Plugcam é um aplicativo desktop gráfico (GUI) completo com prévia ao vivo, botões de câmera e microfone, pausa de vídeo, controles de lente, zoom, corte e cor, pareamento Wi-Fi e ícone na bandeja — sem precisar de terminal no dia a dia. Por baixo dos panos, ele usa o `scrcpy-server` via ADB para capturar sem APK e traz seu próprio decodificador nativo em Rust, câmera virtual DirectShow / Windows 11 Media Foundation / `v4l2loopback` e microfone virtual.

### O Plugcam é seguro?

Sim: o Plugcam não tem servidores nem telemetria, então vídeo e áudio ficam só entre seu celular e PC. Ele só acessa a internet para a checagem diária opcional de atualizações no GitHub e, se você pedir no Windows, para baixar o VB-CABLE da VB-Audio. Como a build do Windows ainda não é assinada, o SmartScreen pode avisar; o código está aberto no GitHub e você pode conferir `SHA256SUMS` em [SECURITY.md](../../SECURITY.md).

---

## Privacidade e segurança

O Plugcam não tem servidores nem telemetria: vídeo e som ficam no cabo ou na rede local. As únicas requisições externas são a checagem diária opcional no GitHub (desligável nas Configurações) e, no Windows somente quando solicitado, o download do VB-CABLE oficial da VB-Audio. Verificação de checksums, SmartScreen e relato de vulnerabilidades em [SECURITY.md](../../SECURITY.md).

## Licença e desenvolvimento

Licença: [Apache-2.0](../../LICENSE). Componentes de terceiros: [THIRD_PARTY_NOTICES.md](../../THIRD_PARTY_NOTICES.md). Como funciona, compilação a partir do código-fonte e mapa do repositório no [README em inglês](../../README.md#build-from-source) e [AGENTS.md](../../AGENTS.md).
