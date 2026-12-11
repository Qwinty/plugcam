<p align="center">
  <img src="../../src-tauri/icons/128x128@2x.png" width="112" height="112" alt="">
</p>

<h1 align="center">Plugcam</h1>

<p align="center">
  <b>Seu celular Android como webcam e microfone no Windows e no Linux.</b><br>
  USB ou Wi-Fi, um botão. Sem app no celular, sem OBS, sem marca d’água.<br>
  Uma alternativa grátis e de código aberto ao DroidCam, Iriun e iVCam.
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

## Por que o Plugcam

- **Nada para instalar no celular.** O Plugcam conversa com o celular pela depuração USB e roda nele a parte de câmera do [scrcpy](https://github.com/Genymobile/scrcpy) enquanto você transmite.
- **USB ou Wi-Fi.** Pareie o celular uma vez por código QR ou por um código de seis dígitos, ou passe para o Wi-Fi, com um clique, um celular que está no cabo. Depois disso, o Plugcam conecta sozinho quando o celular está na rede, espera pelo celular escolhido em vez de trocar para outro e reconecta se a rede cair por um instante enquanto os apps continuam mostrando a última imagem.
- **Uma webcam de verdade no Windows e no Linux.** A “Plugcam Camera” aparece junto das outras câmeras nos programas e navegadores: via DirectShow no Windows (Zoom, Discord, Telegram Desktop, OBS, Chrome, Edge, Firefox e chamadas pela web como o Google Meet) e via V4L2 (`v4l2loopback`) no Linux.
- **Microfone do celular também.** Envie o microfone do celular junto com a câmera ou sozinho, por USB ou Wi-Fi: só câmera (o padrão, sem carga de áudio), câmera + microfone ou só microfone. A voz é tratada em Rust, com controle de ganho e limitador suave, ainda sem app no celular e sem FFmpeg. No Windows, o som vai para um cabo virtual que você já tenha ou para o VB-CABLE oficial (instalado sob demanda); no Linux, aparece um dispositivo `Plugcam Microphone` via PipeWire ou PulseAudio, sem `sudo` e sem DKMS.
- **Imagem boa.** Até 4K, se a câmera do celular captar, a 30 fps, ou 60 fps em celulares compatíveis. O celular codifica H.264 por hardware; no Windows o chip gráfico do PC decodifica, e no Linux a decodificação usa o OpenH264.
- **Todos os controles que você espera.** Câmera traseira ou frontal e cada lente, zoom com 1×/2×/5×, corte e formatos de saída 16:9 / 4:3 / 1:1 / 9:16, lanterna, rotação para celular em pé, imagem espelhada, além de brilho, contraste, saturação e temperatura.
- **Grátis para sempre.** Sem marca d’água, sem limite de tempo, sem conta, sem telemetria. Apache-2.0.
- **Leve.** Um download de 7,4 MB no Windows (6,7 MB em `.deb` no Linux). No Windows, na bandeja, ocupa 7 MB de memória; transmitindo de lá, menos de 1% da CPU. No Windows, as atualizações se instalam sozinhas com um clique.
- **Fala a sua língua.** 13 idiomas, incluindo o português.

## Comparação

Os apps que as pessoas costumam testar primeiro, em setembro de 2026 (linha do microfone conferida em dezembro de 2026). Os planos gratuitos mudam com frequência, então cada nome leva à página do próprio fabricante.

| | Plugcam | [DroidCam](https://droidcam.app/) | [Iriun](https://iriun.com/) | [iVCam](https://www.e2esoft.com/ivcam/) | [Camo](https://camo.com/pricing) | [Phone Link](https://support.microsoft.com/en-us/windows/apps/phonelink/use-your-mobile-device-s-camera) |
|---|---|---|---|---|---|---|
| App no celular | **nenhum** | sim | sim | sim | sim | Link to Windows |
| Imagem grátis | **até 4K, 30 ou 60 fps** | 640×480; HD com marca d’água | até 4K, com marca d’água | marca d’água; 640×480 após o teste | até 720p | 720p |
| Anúncios | **não** | sim | sim | sim | não | não |
| Conexão | **USB, Wi-Fi** | USB, Wi-Fi | USB, Wi-Fi | USB, Wi-Fi | USB, Wi-Fi | Wi-Fi + Bluetooth |
| Microfone do celular | **sim (USB ou Wi-Fi, sem anúncios nem limite de tempo)** | sim | sim | sim (com limites do teste) | sim (controles de áudio: só no macOS) | não |
| Código aberto | **sim, Apache-2.0** | só o cliente para PC | não | não | não | não |
| Download para Windows | **7,4 MB** | 98 MB | 8,8 MB, precisa do .NET Desktop Runtime | cerca de 43 MB | cerca de 475 MB | já vem no Windows 11 |

Duas opções sem app que você talvez já tenha: celulares com Android 14 ou mais novo podem funcionar sozinhos como webcam USB se o fabricante ativou esse modo (os Pixel ativam), e o [scrcpy](https://github.com/Genymobile/scrcpy), no qual o Plugcam se baseia, mostra a câmera numa janela (no Windows, é preciso o OBS para transformar essa janela em webcam). O Plugcam também envia o microfone do celular desde a versão 0.4.0. No Windows, ainda falta uma câmera Media Foundation, então apps da Microsoft Store, como o app Câmera do Windows, ainda não a enxergam.

### Outros projetos de código aberto

Destes, só o Plugcam dá ao Windows uma webcam sem nada instalado no celular e sem o OBS no meio. Os outros têm coisas que o Plugcam não tem: suporte a versões mais antigas do Android ou (no caso do BestCam) uma câmera que os apps da Microsoft Store enxergam. Conferido no README de cada projeto em setembro de 2026. O scrcpy, base do Plugcam, é uma ferramenta de linha de comando; o Plugcam transforma o modo câmera dele em um app com prévia e controles.

| | Plugcam | [VCamdroid](https://github.com/darusc/VCamdroid) | [Android Webcam Project](https://github.com/soubhagyajit/Android-Webcam-Project) | [BestCam](https://github.com/OneLimeStudio/BestCam) (alfa) | [scrcpy](https://github.com/Genymobile/scrcpy) |
|---|---|---|---|---|---|
| App no celular | nenhum | sim | sim | sim | nenhum |
| Webcam virtual | sim: DirectShow no Windows, v4l2loopback no Linux | sim, DirectShow (Windows) | sim (Windows) | sim, Media Foundation (Windows 11 22H2+) | no Windows, pelo OBS ou outra ferramenta de captura de janela; webcam no Linux |
| Conexão | USB, Wi-Fi | USB, Wi-Fi | USB, Wi-Fi | USB | USB, Wi-Fi |
| Android | 12+ (microfone: 11+) | 7.0+ | 8.0+ | 8.0+ | 12+ para a câmera |
| No PC | app com prévia, controles e guia inicial | app | app | script em Python; app anunciado | linha de comando; a janela mostra só o vídeo |
| Instalação | instalador ou zip para Windows (atualiza sozinho); .deb ou AppImage para Linux | zip e depois install.bat como administrador | instalador | zip, sem instalador | zip ou winget |
| Licença | Apache-2.0 | MIT | GPL-3.0 | GPL-2.0 | Apache-2.0 |

### Leve para o seu PC

O Plugcam é um app nativo em Rust com uma pequena câmera virtual em C++. A janela é desenhada pelo WebView2 que já vem com o Windows (via [Tauri](https://tauri.app)), então não há um Chromium embutido como nos apps Electron. O vídeo em si nunca passa pela página web: a decodificação (com o decodificador H.264 do próprio Windows, no chip gráfico), a rotação, o redimensionamento, os ajustes de cor e a entrega dos quadros à câmera acontecem em Rust, e a janela só recebe uma pequena prévia enquanto está aberta. O WebView desenha sem o chip gráfico, o que economiza cerca de 80 MB numa janela tão simples. Fechado na bandeja, o Plugcam desliga o WebView por completo, então uma câmera rodando em segundo plano usa menos de 1% da CPU.

Medido num notebook com Ryzen 7 8845HS e Windows 11, contando o Plugcam e todos os seus processos do WebView2, com a média de um minuto feita pelo [`scripts/measure.ps1`](../../scripts/measure.ps1):

| | Memória | CPU |
|---|---|---|
| Na bandeja | **7 MB** | 0% |
| Janela aberta, câmera desligada | 83 MB | 0% |
| Transmitindo 1080p30, na bandeja | 99 MB | **0,6%** |
| Transmitindo 1080p30, janela aberta com prévia | 204 MB | 4,4% |

A memória é o que mostra a coluna “Memória” do “Gerenciador de Tarefas” (o conjunto de trabalho privado), então dá para comparar ali com qualquer outro app. A CPU é a fatia dos 16 threads do processador de 8 núcleos, também como no Gerenciador de Tarefas. A transmissão foi medida com um OnePlus 11R em 1080p a 30 fps. A imagem é decodificada na Radeon 780M integrada ao processador; a memória de vídeo dela é a RAM comum, então os buffers de quadros do decodificador entram na coluna de memória.

O adb, pelo qual o Plugcam conversa com o celular, soma cerca de 2 MB; ele é compartilhado com qualquer outra ferramenta Android que você usar.

## Como começar

### Windows

1. **Instale.** Baixe `Plugcam_x.y.z_x64-setup.exe` na [versão mais recente](https://github.com/Qwinty/plugcam/releases/latest) e execute. O Windows pede permissão de administrador uma vez, para registrar a câmera. Depois disso, o Plugcam aparece no menu Iniciar. Prefere não instalar? Pegue `Plugcam_x.y.z_x64-portable.zip`, extraia onde quiser e execute `Plugcam.exe`; na primeira execução ele pede permissão de administrador uma vez, para adicionar a câmera.
2. **Ative a depuração USB** no celular: *Configurações → Sobre o telefone*, toque sete vezes em *Número da versão* e depois *Configurações → Sistema → Opções do desenvolvedor → Depuração USB*. O guia inicial do Plugcam mostra o caminho.
3. **Conecte o celular**, toque em *Permitir* nele e clique em **Ligar câmera**. No seu app de vídeo, escolha **Plugcam Camera**.
4. **Quer sem cabo?** Abra *Celulares e Wi-Fi* no painel lateral e pareie o celular por código QR ou código de pareamento (*Opções do desenvolvedor → Depuração por Wi-Fi*), ou clique em *Pelo cabo* enquanto ele ainda está conectado. O celular e o PC precisam estar na mesma rede.
5. **Quer também o microfone do celular? (opcional)** Clique no botão de microfone ao lado do botão da câmera (ou ative-o na bandeja) e escolha câmera + microfone ou só microfone. O Plugcam usa um cabo virtual que você já tenha (VB-CABLE, Voicemeeter, Steam Streaming Microphone) ou oferece instalar com um clique o VB-CABLE oficial (1,3 MB), depois de verificar a assinatura Authenticode da VB-Audio. Seus alto-falantes e microfone padrão do Windows são mantidos, e o Windows pode pedir uma reinicialização uma vez. No seu app de vídeo, escolha a saída do cabo como microfone, por exemplo **CABLE Output**.

O instalador ainda não é assinado, então o SmartScreen pode dizer “O Windows protegeu o computador”. Clique em *Mais informações → Executar assim mesmo*, ou confira o arquivo com `SHA256SUMS` (ou `.sha256`) na versão.

### Linux

1. **Instale.** Escolha um pacote x86-64 na [versão mais recente](https://github.com/Qwinty/plugcam/releases/latest):
   - **`.deb` (6,7 MB)** é o pacote leve para Debian, Ubuntu e derivados: `sudo apt install ./Plugcam_x.y.z_amd64.deb` instala o Plugcam junto com o `adb` e suas regras de udev.
   - **`.AppImage` (81,6 MB)** inclui o WebKitGTK para outras distribuições: rode `chmod +x Plugcam_*.AppImage` e abra o arquivo. Instale o `adb` à parte (`sudo apt install adb`, `sudo dnf install android-tools` ou `sudo pacman -S android-tools`).
2. **Instale o driver da câmera virtual** `v4l2loopback`: `sudo apt install v4l2loopback-dkms` (no Arch, `v4l2loopback-dkms` no Extra junto com os cabeçalhos do kernel correspondente, como `linux-headers`; no Fedora, `v4l2loopback` no RPM Fusion). Se nenhuma câmera virtual estiver carregada ainda, o Plugcam mostra o cartão **Configurar a câmera virtual** — clique em **Adicionar câmera** e digite sua senha. Se o módulo ainda não estiver carregado, você pode carregá-lo manualmente com `sudo modprobe v4l2loopback devices=1 card_label="Plugcam Camera" exclusive_caps=1`. Se o `v4l2loopback` já estiver carregado com um dispositivo virtual existente (por exemplo, `OBS Virtual Camera`), o Plugcam mantém o módulo em execução, oculta o cartão de configuração e reutiliza esse dispositivo quando estiver livre (pare primeiro a saída da OBS Virtual Camera se o OBS estiver transmitindo para ela).
3. **Ative a depuração USB** e **ligue a câmera**, como nos passos 2 e 3 do Windows. No seu app de vídeo, escolha **Plugcam Camera** (ou o nome da câmera virtual existente, como **OBS Virtual Camera**, caso o Plugcam a tenha reutilizado). O pareamento por Wi-Fi funciona do mesmo jeito.
4. **Quer também o microfone do celular? (opcional)** Clique no botão de microfone ao lado do botão da câmera. Não há nada para instalar: o Plugcam mostra um dispositivo **Plugcam Microphone** no espaço do usuário via PipeWire (ou PulseAudio, se não houver PipeWire), sem `sudo` e sem DKMS. Escolha-o como microfone no seu app de vídeo.

Mais detalhes para Linux (Secure Boot/MOK, grupo `video`, ícone na bandeja do GNOME, remoção do AppImage) estão no [README em inglês](../../README.md#linux). No Linux, as atualizações não se instalam sozinhas: *Atualizar* abre a janela de atualização, onde *Baixar* abre a página da versão no GitHub.

- Se a janela do Plugcam abrir em branco ou não aparecer, especialmente com NVIDIA e Wayland, tente iniciar o Plugcam com `WEBKIT_DISABLE_DMABUF_RENDERER=1`.

**As atualizações no Windows chegam sozinhas.** O Plugcam procura uma versão nova uma vez por dia; quando há uma, aparece o botão *Atualizar*. Um clique baixa a versão, confere a assinatura, instala e reinicia o Plugcam, que então mostra o que mudou. Tanto a versão instalada quanto a portátil se atualizam assim, e você pode desligar a verificação diária nas Configurações.

## Capturas de tela

<table>
  <tr>
    <td><img src="../screenshots/main-dark-pt-BR.png" alt=""></td>
    <td><img src="../screenshots/settings-pt-BR.png" alt=""></td>
  </tr>
  <tr>
    <td align="center">Tema escuro igual ao Windows</td>
    <td align="center">Configurações</td>
  </tr>
  <tr>
    <td><img src="../screenshots/wizard-pt-BR.png" alt=""></td>
    <td><img src="../screenshots/settings-dark-pt-BR.png" alt=""></td>
  </tr>
  <tr>
    <td align="center">Guia inicial</td>
    <td align="center">Configurações, tema escuro</td>
  </tr>
</table>

## Requisitos

- Windows 10 ou 11 (64 bits, x86-64) ou Linux de 64 bits x86-64 (Ubuntu, Debian, Fedora, Arch e semelhantes) com `v4l2loopback` e `adb`. Para o microfone do celular: PipeWire ou PulseAudio.
- Um celular com Android 12 ou mais novo para a câmera (Android 11 ou mais novo para o modo só microfone) e um cabo USB que transfira dados ou a mesma rede Wi-Fi do PC.
- No Windows, o driver USB costuma vir pelo Windows Update. Se o celular não for encontrado, instale o [driver USB do Google](https://developer.android.com/studio/run/win-usb) ou o do fabricante.

## Perguntas frequentes

### Dá para usar o celular Android como webcam no Windows ou no Linux sem instalar app no celular?

Sim, é isso que o Plugcam faz. Ele inicia a parte de câmera do scrcpy no celular pela depuração USB enquanto você transmite e a remove quando você para. Nenhum APK é instalado, e o celular não precisa de root, só de Android 12 ou mais novo. Celulares com Android 14 ou mais novo também podem ter um modo de webcam USB próprio, se o fabricante o ativou (os Pixel ativam).

### Existe alternativa grátis e de código aberto ao DroidCam, Iriun ou iVCam?

O Plugcam é uma. Ele é de código aberto, sob a Apache-2.0, e dá até 4K a 30 fps, ou 60 fps em celulares compatíveis, por USB ou Wi-Fi, sem marca d’água, anúncios, limite de tempo nem conta. Desde a versão 0.4.0, ele também envia o microfone do celular. Veja a [Comparação](#comparação).

### Quais apps conseguem usar a Plugcam Camera?

No Windows, programas de desktop e navegadores que usam câmeras DirectShow: Zoom, Discord, Telegram Desktop, OBS, Chrome, Edge e Firefox, então chamadas pelo navegador, como o Google Meet, também funcionam. Apps da Microsoft Store, como o app Câmera do Windows, ainda não a enxergam; uma câmera Media Foundation para eles está planejada. O Microsoft Teams ainda não foi testado. No Linux, a Plugcam Camera é um dispositivo V4L2 (`v4l2loopback`), então os apps que leem câmeras V4L2 a enxergam.

### Preciso do OBS?

Não. O Plugcam registra a própria câmera, então os programas de vídeo a enxergam diretamente. Com o scrcpy puro no Windows, você teria que capturar a janela dele no OBS e ligar a câmera virtual do OBS.

### O Plugcam funciona pelo Wi-Fi?

Sim, desde a versão 0.2.0. Abra *Celulares e Wi-Fi* e pareie o celular uma vez por código QR ou por um código de seis dígitos de *Opções do desenvolvedor → Depuração por Wi-Fi*, ou clique em *Pelo cabo* para passar para o Wi-Fi um celular que está no cabo. Celulares pareados se conectam sozinhos quando aparecem na rede. Pelo Wi-Fi, a imagem nunca fica mais que cerca de meio segundo atrasada: o Plugcam pula para a frente em vez de deixar o atraso se acumular e reduz a taxa de bits se a rede não der conta.

### O Plugcam transmite o som?

Sim, o microfone do celular, desde a versão 0.4.0. Clique no botão de microfone ao lado do botão da câmera, ou ative-o na bandeja, para enviar só a câmera (o padrão), a câmera e o microfone, ou só o microfone, por USB ou Wi-Fi. Ele vem desligado e, desligado, não gera nenhum processamento de áudio. No Windows, o som vai para um cabo virtual: o Plugcam encontra um que você já tenha ou instala sob demanda o VB-CABLE oficial (1,3 MB), e nos seus apps você escolhe a saída desse cabo como microfone (no VB-CABLE, `CABLE Output`). No Linux, o Plugcam cria um dispositivo `Plugcam Microphone` via PipeWire ou PulseAudio, sem `sudo`. Ele envia só o microfone do celular, não o som que o celular toca; o modo só microfone funciona a partir do Android 11 (a câmera exige Android 12 ou mais recente).

### O Plugcam funciona com iPhone ou no macOS?

Não, o Plugcam precisa de um celular Android e de um PC com Windows ou Linux. Num Mac com iPhone, a Câmera de Continuidade já vem no sistema.

### O Plugcam funciona no Linux?

Sim, desde a versão 0.3.0, no Linux de 64 bits (x86-64), como pacote `.deb` ou AppImage (veja [Como começar](#linux)). A câmera virtual usa o `v4l2loopback`, e o Plugcam consegue carregá-lo com um clique, sem mexer no que você já tem configurado (como a câmera virtual do OBS). O vídeo é decodificado na CPU com o OpenH264. No Linux, as atualizações não se instalam sozinhas: *Atualizar* abre a janela de atualização, onde *Baixar* abre a página da versão no GitHub.

### Quais celulares Android funcionam com o Plugcam?

Para a câmera é preciso Android 12 ou mais novo, porque o scrcpy só consegue capturar a câmera a partir do Android 12; o modo só microfone funciona a partir do Android 11. Ele foi feito e testado com um OnePlus 11R (Android 15) e o Chrome; outros celulares devem funcionar do mesmo jeito. Alguns celulares listam lentes que não transmitem para apps de terceiros; o Plugcam percebe, oculta a lente e troca para a câmera principal. Se o seu celular ou app não funcionar, [abra uma issue](https://github.com/Qwinty/plugcam/issues) com o modelo do celular e o app. No Plugcam, **Configurações → Diagnóstico → Salvar relatório** cria um arquivo para anexar.

### O Plugcam é seguro?

Sim. O Plugcam não tem servidores nem telemetria: vídeo e som vão só do seu celular para o seu PC. Ele só se conecta à internet para checar atualizações no GitHub (você pode desativar) e, se você pedir, para baixar o VB-CABLE da VB-Audio. O Windows pode mostrar “O Windows protegeu o computador” porque o Plugcam ainda não é assinado: clique em **Mais informações → Executar assim mesmo**. O código é aberto no [GitHub](https://github.com/Qwinty/plugcam), e a [política de segurança](../../SECURITY.md) explica como verificar um download.

Como funciona, como compilar e licenças: veja o [README em inglês](../../README.md).

## Privacidade

O Plugcam não tem servidores e não envia nada para lugar nenhum. O vídeo vai do celular para o PC pelo cabo ou pela sua rede local e fica lá. As únicas coisas que ele busca na internet são a lista de versões no GitHub, uma vez por dia, para ver se há atualização (dá para desligar nas Configurações), e — no Windows, só quando você pede para instalar — o pacote oficial do driver VB-CABLE da VB-Audio. As configurações ficam num arquivo JSON em `%APPDATA%\io.github.plugcam` no Windows (ou na pasta `data` da versão portátil), ou na sua pasta de configuração de usuário no Linux (normalmente `~/.config/io.github.plugcam`).

Licença: [Apache-2.0](../../LICENSE). Componentes de terceiros: [THIRD_PARTY_NOTICES.md](../../THIRD_PARTY_NOTICES.md).
