<p align="center">
  <img src="../../src-tauri/icons/128x128@2x.png" width="112" height="112" alt="">
</p>

<h1 align="center">Plugcam</h1>

<p align="center">
  <b>Votre téléphone Android comme webcam et micro pour Windows et Linux.</b><br>
  USB ou Wi-Fi, un bouton. Aucune appli sur le téléphone, pas d’OBS, pas de filigrane.<br>
  Une alternative gratuite et open source à DroidCam, Iriun et iVCam.
</p>

<p align="center">
  <a href="../../README.md">English</a> ·
  <a href="README.ru.md">Русский</a> ·
  <a href="README.de.md">Deutsch</a> ·
  <a href="README.es.md">Español</a> ·
  <b>Français</b> ·
  <a href="README.pt-BR.md">Português</a> ·
  <a href="README.zh-CN.md">简体中文</a> ·
  <a href="README.ja.md">日本語</a>
</p>

<p align="center">
  <img src="https://github.com/user-attachments/assets/210a2276-381a-4d6c-aeb7-60f995049b4e" width="800" alt="Démo de Plugcam : allumage de la caméra, zoom, recadrage, ratios d’image et micro du téléphone">
</p>

<details>
<summary>Voir la démo complète à 30 ips (0:34)</summary>

https://github.com/user-attachments/assets/6d505b68-8ea7-4996-96c7-9bba302664ec

</details>

## Pourquoi Plugcam

- **Rien à installer sur le téléphone.** Plugcam communique avec le téléphone via le débogage USB et y lance la partie caméra de [scrcpy](https://github.com/Genymobile/scrcpy) le temps de la diffusion.
- **USB ou Wi-Fi.** Associez le téléphone une fois par code QR ou avec un code à six chiffres, ou faites passer en Wi-Fi d’un clic un téléphone branché au câble. Ensuite, Plugcam s’y connecte tout seul dès qu’il est sur le réseau, attend le téléphone que vous avez choisi au lieu de basculer sur un autre, et se reconnecte en cas de brève coupure pendant que les applis gardent la dernière image.
- **Une vraie webcam pour Windows et Linux.** « Plugcam Camera » apparaît à côté de vos autres caméras dans les logiciels et navigateurs : via DirectShow sous Windows (Zoom, Discord, Telegram Desktop, OBS, Chrome, Edge, Firefox, et les appels web comme Google Meet) et via V4L2 (`v4l2loopback`) sous Linux.
- **Le micro du téléphone aussi.** Envoyez le micro du téléphone avec la caméra ou seul, en USB ou en Wi-Fi : caméra seule (par défaut, sans charge audio), caméra + micro, ou micro seul. La voix est traitée en Rust, avec un réglage du gain et un limiteur doux, toujours sans appli sur le téléphone ni FFmpeg. Sous Windows, le son passe dans un câble virtuel existant ou dans le VB-CABLE officiel (installé à la demande) ; sous Linux, un périphérique `Plugcam Microphone` apparaît via PipeWire ou PulseAudio, sans `sudo` ni DKMS.
- **Une bonne image.** Jusqu’à la 4K si la caméra du téléphone la capte, à 30 i/s, ou 60 i/s sur les téléphones compatibles. Le téléphone encode en H.264 matériel ; le décodage se fait sur la puce graphique sous Windows et avec OpenH264 sous Linux.
- **Tous les réglages attendus.** Caméra arrière ou avant et chaque objectif, zoom avec 1×/2×/5×, recadrage et formats de sortie 16:9 / 4:3 / 1:1 / 9:16, lampe torche, rotation pour un téléphone posé à la verticale, effet miroir, ainsi que luminosité, contraste, saturation et chaleur.
- **Gratuit pour de bon.** Pas de filigrane, pas de limite de durée, pas de compte, pas de télémétrie. Apache-2.0.
- **Léger.** Un téléchargement de 7,4 Mo sous Windows (6,7 Mo en `.deb` sous Linux). Sous Windows, dans la zone de notification, il occupe 7 Mo de mémoire ; en diffusant depuis là, moins de 1 % du processeur. Sous Windows, les mises à jour s’installent d’elles-mêmes en un clic.
- **Parle votre langue.** 13 langues, dont le français.

## Comparaison

Les applis que l’on essaie d’habitude en premier, en septembre 2026 (ligne du micro vérifiée en décembre 2026). Les offres gratuites changent souvent, chaque nom renvoie donc à la page de l’éditeur.

| | Plugcam | [DroidCam](https://droidcam.app/) | [Iriun](https://iriun.com/) | [iVCam](https://www.e2esoft.com/ivcam/) | [Camo](https://camo.com/pricing) | [Phone Link](https://support.microsoft.com/en-us/windows/apps/phonelink/use-your-mobile-device-s-camera) |
|---|---|---|---|---|---|---|
| Appli sur le téléphone | **aucune** | oui | oui | oui | oui | Link to Windows |
| Image gratuite | **jusqu’à 4K, 30 ou 60 i/s** | 640×480 ; filigrane en HD | jusqu’à 4K, avec filigrane | filigrane ; 640×480 après l’essai | jusqu’à 720p | 720p |
| Publicité | **aucune** | oui | oui | oui | aucune | aucune |
| Connexion | **USB, Wi-Fi** | USB, Wi-Fi | USB, Wi-Fi | USB, Wi-Fi | USB, Wi-Fi | Wi-Fi + Bluetooth |
| Micro du téléphone | **oui (USB ou Wi-Fi, sans pub ni limite de durée)** | oui | oui | oui (limites de l’essai) | oui (réglages audio : macOS uniquement) | non |
| Open source | **oui, Apache-2.0** | client PC seulement | non | non | non | non |
| Téléchargement Windows | **7,4 Mo** | 98 Mo | 8,8 Mo, nécessite .NET Desktop Runtime | environ 43 Mo | environ 475 Mo | intégré à Windows 11 |

Deux options sans appli que vous avez peut-être déjà : les téléphones sous Android 14 ou plus récent peuvent servir eux-mêmes de webcam USB si le fabricant a activé ce mode (c’est le cas des Pixel), et [scrcpy](https://github.com/Genymobile/scrcpy), sur lequel Plugcam s’appuie, affiche la caméra dans une fenêtre (sous Windows, il faut OBS pour faire de cette fenêtre une webcam). Plugcam envoie aussi le micro du téléphone depuis la version 0.4.0. Sous Windows, il lui manque encore une caméra Media Foundation : les applis du Microsoft Store, comme l’appli Caméra de Windows, ne la voient donc pas encore.

### Autres projets open source

Parmi eux, seul Plugcam offre une webcam à Windows sans rien installer sur le téléphone ni passer par OBS. Les autres ont des choses que Plugcam n’a pas : la prise en charge d’anciennes versions d’Android ou (pour BestCam) une caméra visible par les applis du Microsoft Store. Vérifié d’après le README de chaque projet en septembre 2026. scrcpy, sur lequel repose Plugcam, s’utilise en ligne de commande, et Plugcam fait de son mode caméra une appli avec aperçu et réglages.

| | Plugcam | [VCamdroid](https://github.com/darusc/VCamdroid) | [Android Webcam Project](https://github.com/soubhagyajit/Android-Webcam-Project) | [BestCam](https://github.com/OneLimeStudio/BestCam) (alpha) | [scrcpy](https://github.com/Genymobile/scrcpy) |
|---|---|---|---|---|---|
| Appli sur le téléphone | aucune | oui | oui | oui | aucune |
| Webcam virtuelle | oui : DirectShow sous Windows, v4l2loopback sous Linux | oui, DirectShow (Windows) | oui (Windows) | oui, Media Foundation (Windows 11 22H2+) | sous Windows, via OBS ou un autre outil de capture de fenêtre ; une webcam sous Linux |
| Connexion | USB, Wi-Fi | USB, Wi-Fi | USB, Wi-Fi | USB | USB, Wi-Fi |
| Android | 12+ (micro : 11+) | 7.0+ | 8.0+ | 8.0+ | 12+ pour la caméra |
| Sur le PC | appli avec aperçu, réglages et guide de démarrage | appli | appli | script Python, appli annoncée | ligne de commande, la fenêtre n’affiche que la vidéo |
| Installation | installateur ou zip pour Windows (se met à jour tout seul) ; .deb ou AppImage pour Linux | zip, puis install.bat en administrateur | installateur | zip, sans installateur | zip ou winget |
| Licence | Apache-2.0 | MIT | GPL-3.0 | GPL-2.0 | Apache-2.0 |

### Léger pour votre PC

Plugcam est une appli native en Rust avec une petite caméra virtuelle en C++. La fenêtre est dessinée par le WebView2 fourni avec Windows (via [Tauri](https://tauri.app)), il n’y a donc pas de Chromium embarqué comme dans les applis Electron. La vidéo elle-même ne passe jamais par la page web : le décodage (avec le décodeur H.264 de Windows, sur la puce graphique), la rotation, la mise à l’échelle, les réglages de couleur et la remise des images à la caméra se font en Rust, et la fenêtre ne reçoit qu’un petit aperçu tant qu’elle est ouverte. Le WebView dessine sans la puce graphique, ce qui économise environ 80 Mo pour une fenêtre aussi simple. Fermé dans la zone de notification, Plugcam arrête complètement le WebView : une caméra qui tourne en arrière-plan utilise moins de 1 % du processeur.

Mesuré sur un portable Ryzen 7 8845HS sous Windows 11, en comptant Plugcam et tous ses processus WebView2, en moyenne sur une minute avec [`scripts/measure.ps1`](../../scripts/measure.ps1) :

| | Mémoire | CPU |
|---|---|---|
| Dans la zone de notification | **7 Mo** | 0 % |
| Fenêtre ouverte, caméra éteinte | 83 Mo | 0 % |
| Diffusion 1080p30, dans la zone de notification | 99 Mo | **0,6 %** |
| Diffusion 1080p30, fenêtre ouverte avec aperçu | 204 Mo | 4,4 % |

La mémoire est ce qu’affiche la colonne « Mémoire » du « Gestionnaire des tâches » (la plage de travail privée) : vous pouvez donc la comparer là avec n’importe quelle autre appli. Le processeur est compté sur ses 16 threads (8 cœurs), comme dans le Gestionnaire des tâches. La diffusion a été mesurée avec un OnePlus 11R en 1080p à 30 i/s. L’image est décodée par la Radeon 780M intégrée au processeur ; sa mémoire vidéo est de la RAM ordinaire, donc les tampons d’images du décodeur comptent dans la colonne mémoire.

adb, par lequel Plugcam communique avec le téléphone, ajoute environ 2 Mo ; il est partagé avec les autres outils Android que vous utilisez.

## Démarrer

### Windows

1. **Installez.** Téléchargez `Plugcam_x.y.z_x64-setup.exe` depuis la [dernière version](https://github.com/Qwinty/plugcam/releases/latest) et lancez-le. Windows demande une fois les droits d’administrateur, pour enregistrer la caméra. Plugcam apparaît ensuite dans le menu Démarrer. Vous préférez ne pas installer ? Prenez `Plugcam_x.y.z_x64-portable.zip`, extrayez-le où vous voulez et lancez `Plugcam.exe` ; au premier démarrage, il demande une fois les droits d’administrateur, pour ajouter la caméra.
2. **Activez le débogage USB** sur le téléphone : *Paramètres → À propos du téléphone*, appuyez sept fois sur *Numéro de build*, puis *Paramètres → Système → Options pour les développeurs → Débogage USB*. Le guide de démarrage de Plugcam vous accompagne.
3. **Branchez le téléphone**, appuyez sur *Autoriser* dessus puis sur **Allumer la caméra**. Dans votre appli vidéo, choisissez **Plugcam Camera**.
4. **Envie de vous passer du câble ?** Ouvrez *Téléphones et Wi-Fi* dans le panneau latéral et associez le téléphone par code QR ou code d’association (*Options pour les développeurs → Débogage sans fil*), ou appuyez sur *Par câble* tant qu’il est encore branché. Le téléphone et le PC doivent être sur le même réseau.
5. **Envie du micro du téléphone aussi ? (facultatif)** Appuyez sur le bouton du micro à côté de celui de la caméra (ou activez-le depuis la zone de notification) et choisissez caméra + micro ou micro seul. Plugcam utilise un câble virtuel que vous avez déjà (VB-CABLE, Voicemeeter, Steam Streaming Microphone) ou propose d’installer en un clic le VB-CABLE officiel (1,3 Mo), après vérification de la signature Authenticode de VB-Audio. Vos haut-parleurs et votre micro par défaut dans Windows sont conservés, et Windows peut demander un redémarrage une fois. Dans votre appli vidéo, choisissez la sortie du câble comme micro, par exemple **CABLE Output**.

L’installateur n’est pas encore signé, SmartScreen peut donc afficher « Windows a protégé votre ordinateur ». Cliquez sur *Informations complémentaires → Exécuter quand même*, ou vérifiez le fichier avec `SHA256SUMS` (ou `.sha256`) fourni dans la version.

### Linux

1. **Installez.** Choisissez un paquet x86-64 depuis la [dernière version](https://github.com/Qwinty/plugcam/releases/latest) :
   - **`.deb` (6,7 Mo)** est le paquet léger pour Debian, Ubuntu et distributions dérivées : `sudo apt install ./Plugcam_x.y.z_amd64.deb` installe Plugcam avec `adb` et ses règles udev.
   - **`.AppImage` (81,6 Mo)** embarque WebKitGTK pour les autres distributions : exécutez `chmod +x Plugcam_*.AppImage` puis lancez-le. Installez `adb` séparément (`sudo apt install adb`, `sudo dnf install android-tools` ou `sudo pacman -S android-tools`).
2. **Installez le pilote de caméra virtuelle** `v4l2loopback` : `sudo apt install v4l2loopback-dkms` (sous Arch, `v4l2loopback-dkms` depuis Extra avec les en-têtes du noyau correspondant, par exemple `linux-headers` ; sous Fedora, `v4l2loopback` depuis RPM Fusion). Si aucune caméra virtuelle n’est encore chargée, Plugcam affiche la carte **Configurer la caméra virtuelle** : cliquez sur **Ajouter la caméra** et saisissez votre mot de passe. Si le module n’est pas encore chargé, vous pouvez le charger à la main : `sudo modprobe v4l2loopback devices=1 card_label="Plugcam Camera" exclusive_caps=1`. Si `v4l2loopback` est déjà chargé avec un périphérique virtuel existant (par exemple `OBS Virtual Camera`), Plugcam le laisse actif, masque la carte de configuration et réutilise ce périphérique dès qu’il est libre (arrêtez d’abord la sortie OBS Virtual Camera si OBS diffuse dessus).
3. **Activez le débogage USB** et **allumez la caméra**, comme aux étapes 2 et 3 sous Windows. Dans votre appli vidéo, choisissez **Plugcam Camera** (ou le nom de la caméra virtuelle existante, comme **OBS Virtual Camera**, si Plugcam la réutilise). L’association Wi-Fi fonctionne de la même façon.
4. **Envie du micro du téléphone aussi ? (facultatif)** Appuyez sur le bouton du micro à côté de celui de la caméra. Rien à installer : Plugcam présente un périphérique **Plugcam Microphone** dans l’espace utilisateur via PipeWire (ou PulseAudio si PipeWire est absent), sans `sudo` ni DKMS. Choisissez-le comme micro dans votre appli vidéo.

Détails supplémentaires pour Linux (Secure Boot/MOK, groupe `video`, icône GNOME, suppression de l’AppImage) dans le [README en anglais](../../README.md#linux). Sous Linux, les mises à jour ne s’installent pas toutes seules : *Mise à jour* ouvre la fenêtre de mise à jour, où *Télécharger* ouvre la page de la version sur GitHub.

- Si la fenêtre de Plugcam s’ouvre vide ou ne s’affiche pas, surtout avec NVIDIA et Wayland, essayez de lancer Plugcam avec `WEBKIT_DISABLE_DMABUF_RENDERER=1`.

**Les mises à jour sous Windows arrivent toutes seules.** Plugcam cherche une nouvelle version une fois par jour ; s’il y en a une, un bouton *Mise à jour* apparaît. Un clic la télécharge, vérifie sa signature, l’installe et redémarre Plugcam, qui montre ensuite ce qui a changé. La version installée comme la version portable se mettent à jour ainsi, et vous pouvez désactiver la vérification quotidienne dans les Paramètres.

## Captures d’écran

<table>
  <tr>
    <td><img src="../screenshots/main-dark-fr.png" alt=""></td>
    <td><img src="../screenshots/settings-fr.png" alt=""></td>
  </tr>
  <tr>
    <td align="center">Thème sombre comme Windows</td>
    <td align="center">Paramètres</td>
  </tr>
  <tr>
    <td><img src="../screenshots/wizard-fr.png" alt=""></td>
    <td><img src="../screenshots/settings-dark-fr.png" alt=""></td>
  </tr>
  <tr>
    <td align="center">Guide de démarrage</td>
    <td align="center">Paramètres, thème sombre</td>
  </tr>
</table>

## Configuration requise

- Windows 10 ou 11 (64 bits, x86-64), ou Linux 64 bits x86-64 (Ubuntu, Debian, Fedora, Arch et similaires) avec `v4l2loopback` et `adb`. Pour le micro du téléphone : PipeWire ou PulseAudio.
- Un téléphone sous Android 12 ou plus récent pour la caméra (Android 11 ou plus récent pour le mode micro seul) et un câble USB qui transmet les données, ou le même réseau Wi-Fi que le PC.
- Sous Windows, le pilote USB arrive en général par Windows Update. Si le téléphone n’est pas trouvé, installez le [pilote USB de Google](https://developer.android.com/studio/run/win-usb) ou celui du fabricant.

## Questions fréquentes

### Peut-on utiliser son téléphone Android comme webcam sous Windows ou Linux sans installer d’appli dessus ?

Oui, c’est ce que fait Plugcam. Il lance la partie caméra de scrcpy sur le téléphone via le débogage USB le temps de la diffusion, et la retire quand vous arrêtez. Aucun APK n’est installé, et le téléphone n’a pas besoin d’être rooté, seulement d’Android 12 ou plus récent. Les téléphones sous Android 14 ou plus récent peuvent aussi avoir un mode webcam USB intégré, si le fabricant l’a activé (c’est le cas des Pixel).

### Existe-t-il une alternative gratuite et open source à DroidCam, Iriun ou iVCam ?

Plugcam en est une. Il est open source sous Apache-2.0 et offre jusqu’à la 4K à 30 i/s, ou 60 i/s sur les téléphones compatibles, en USB ou en Wi-Fi, sans filigrane, publicité, limite de durée ni compte. Depuis la version 0.4.0, il envoie aussi le micro du téléphone. Voir la [comparaison](#comparaison).

### Quelles applis peuvent utiliser Plugcam Camera ?

Sous Windows, les logiciels de bureau et navigateurs qui utilisent les caméras DirectShow : Zoom, Discord, Telegram Desktop, OBS, Chrome, Edge et Firefox, donc les appels dans le navigateur comme Google Meet fonctionnent aussi. Les applis du Microsoft Store, comme l’appli Caméra de Windows, ne la voient pas encore ; une caméra Media Foundation pour elles est prévue. Microsoft Teams n’a pas encore été testé. Sous Linux, Plugcam Camera est un périphérique V4L2 (`v4l2loopback`) : les applis qui lisent les caméras V4L2 la voient.

### Est-ce qu’il faut OBS ?

Non. Plugcam enregistre sa propre caméra, les logiciels de visio la voient donc directement. Avec scrcpy seul sous Windows, il faudrait capturer sa fenêtre dans OBS et lancer la caméra virtuelle d’OBS.

### Est-ce que Plugcam marche en Wi-Fi ?

Oui, depuis la version 0.2.0. Ouvrez *Téléphones et Wi-Fi* et associez le téléphone une fois par code QR ou avec un code à six chiffres, depuis *Options pour les développeurs → Débogage sans fil*, ou appuyez sur *Par câble* pour faire passer en Wi-Fi un téléphone branché au câble. Les téléphones associés se connectent tout seuls dès qu’ils apparaissent sur le réseau. En Wi-Fi, l’image n’a jamais plus d’une demi-seconde de retard environ : Plugcam saute en avant au lieu de laisser le retard s’accumuler, et baisse le débit si le réseau ne suit pas.

### Est-ce que Plugcam transmet le son ?

Oui, le micro du téléphone, depuis la version 0.4.0. Appuyez sur le bouton du micro à côté de celui de la caméra, ou activez-le depuis la zone de notification, pour envoyer la caméra seule (par défaut), la caméra et le micro, ou le micro seul, en USB ou en Wi-Fi. Il est désactivé par défaut et ne coûte alors aucun traitement audio. Sous Windows, le son passe dans un câble virtuel : Plugcam en trouve un que vous avez déjà ou installe à la demande le VB-CABLE officiel (1,3 Mo), et dans vos applis vous choisissez la sortie de ce câble comme micro (pour VB-CABLE, `CABLE Output`). Sous Linux, Plugcam ajoute un périphérique `Plugcam Microphone` via PipeWire ou PulseAudio, sans `sudo`. Il n’envoie que le micro du téléphone, pas les sons que le téléphone joue ; le mode micro seul fonctionne dès Android 11 (la caméra nécessite Android 12 ou plus récent).

### Est-ce que Plugcam marche avec un iPhone ou sur macOS ?

Non, Plugcam a besoin d’un téléphone Android et d’un PC sous Windows ou Linux. Sur un Mac avec un iPhone, la Caméra de continuité est intégrée.

### Est-ce que Plugcam marche sous Linux ?

Oui, depuis la version 0.3.0, sous Linux 64 bits (x86-64), en paquet `.deb` ou en AppImage (voir [Démarrer](#linux)). La caméra virtuelle utilise `v4l2loopback` et Plugcam peut le charger d’un clic, sans toucher à une configuration existante (comme la caméra virtuelle d’OBS). La vidéo est décodée par le processeur avec OpenH264. Sous Linux, les mises à jour ne s’installent pas toutes seules : *Mise à jour* ouvre la fenêtre de mise à jour, où *Télécharger* ouvre la page de la version sur GitHub.

### Quels téléphones Android sont compatibles avec Plugcam ?

La caméra nécessite Android 12 ou plus récent, car scrcpy ne peut la capturer qu’à partir d’Android 12 ; le mode micro seul fonctionne dès Android 11. Il a été développé et testé avec un OnePlus 11R (Android 15) et Chrome ; les autres téléphones devraient fonctionner de la même façon. Certains téléphones listent des objectifs qu’ils ne diffusent pas aux applis tierces ; Plugcam s’en aperçoit, masque l’objectif et passe à la caméra principale. Si votre téléphone ou votre appli ne fonctionne pas, [ouvrez une issue](https://github.com/Qwinty/plugcam/issues) en indiquant le modèle du téléphone et l’appli. Dans Plugcam, **Paramètres → Diagnostic → Enregistrer le rapport** crée un fichier à y joindre.

### Plugcam est-il sûr ?

Oui. Plugcam n’a aucun serveur et aucune télémétrie : la vidéo et le son vont uniquement de votre téléphone à votre PC. Il ne se connecte à internet que pour vérifier les mises à jour sur GitHub (vous pouvez le désactiver) et, à votre demande, pour télécharger VB-CABLE depuis VB-Audio. Windows peut afficher « Windows a protégé votre ordinateur » parce que Plugcam n’est pas encore signé : cliquez sur **Informations complémentaires → Exécuter quand même**. Le code est ouvert sur [GitHub](https://github.com/Qwinty/plugcam), et la [politique de sécurité](../../SECURITY.md) explique comment vérifier un téléchargement.

Fonctionnement, compilation et licences : voir le [README en anglais](../../README.md).

## Confidentialité

Plugcam n’a pas de serveur et n’envoie rien nulle part. La vidéo passe du téléphone au PC par le câble ou votre réseau local et y reste. Les seules choses qu’il récupère sur Internet sont la liste des versions sur GitHub, une fois par jour, pour savoir s’il existe une mise à jour (désactivable dans les Paramètres), ainsi que — sous Windows, uniquement si vous lui demandez de l’installer — le pilote officiel VB-CABLE depuis VB-Audio. Les paramètres sont un fichier JSON dans `%APPDATA%\io.github.plugcam` sous Windows (ou dans le dossier `data` de la version portable), ou dans votre dossier de configuration utilisateur sous Linux (en général `~/.config/io.github.plugcam`).

Licence : [Apache-2.0](../../LICENSE). Composants tiers : [THIRD_PARTY_NOTICES.md](../../THIRD_PARTY_NOTICES.md).
