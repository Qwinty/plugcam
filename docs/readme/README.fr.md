<p align="center">
  <img src="../../src-tauri/icons/128x128@2x.png" width="112" height="112" alt="Logo Plugcam">
</p>

<h1 align="center">Plugcam</h1>

<p align="center">
  <b>Application de bureau graphique (GUI) : votre téléphone Android comme webcam et micro pour Windows et Linux.</b><br>
  USB ou Wi-Fi, un bouton. Aucune appli sur le téléphone, sans ligne de commande, pas d’OBS ni de filigrane.<br>
  Une alternative gratuite et open source à DroidCam, Iriun, iVCam et WO Mic.
</p>

<p align="center">
  <a href="https://github.com/Qwinty/plugcam/releases/latest"><img src="https://img.shields.io/github/v/release/Qwinty/plugcam?include_prereleases&label=download&color=0a64c2" alt="Télécharger"></a>
  <a href="https://qwinty.github.io/plugcam/fr/"><img src="https://img.shields.io/badge/website-qwinty.github.io-0a64c2" alt="Site web"></a>
  <img src="https://img.shields.io/badge/Windows-10%20%7C%2011-0a64c2" alt="Windows 10 et 11">
  <img src="https://img.shields.io/badge/Linux-x86--64-0a64c2" alt="Linux, x86-64">
  <img src="https://img.shields.io/badge/Android-12%2B%20(mic%2011%2B)-3ddc84" alt="Android 12+ (micro 11+)">
  <a href="../../LICENSE"><img src="https://img.shields.io/github/license/Qwinty/plugcam?color=555" alt="Licence : Apache-2.0"></a>
</p>

<p align="center">
  <a href="#démarrer">Démarrer</a> ·
  <a href="#documentation">Documentation</a> ·
  <a href="#comparaison">Comparaison</a> ·
  <a href="#dépannage">Dépannage</a> ·
  <a href="../../README.md#build-from-source">Code et compilation</a>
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

<table>
  <tr><td><b>Rien à installer sur le téléphone</b></td><td>Pas d’APK ni de root : communique avec Android via le débogage USB, lance le serveur caméra de <a href="https://github.com/Genymobile/scrcpy">scrcpy</a> le temps de la diffusion et le supprime à l’arrêt.</td></tr>
  <tr><td><b>USB ou Wi-Fi</b></td><td>Associez une fois par code QR ou code à 6 chiffres, ou cliquez sur <i>Par câble</i> pour passer en Wi-Fi. Les téléphones associés se reconnectent seuls, restent sélectionnés, gardent la latence sous ~0,5 s (avec débit adaptatif) et conservent la dernière image lors des microcoupures.</td></tr>
  <tr><td><b>Une vraie webcam virtuelle</b></td><td>Enregistre <b>Plugcam Camera</b> via DirectShow sous Windows (Zoom, Discord, Telegram Desktop, OBS, Chrome, Edge, Firefox, Google Meet), un mode optionnel <b>Media Foundation sous Windows 11</b> (Caméra de Windows, nouveau Microsoft Teams, applis du Store) et V4L2 (<code>v4l2loopback</code>) sous Linux.</td></tr>
  <tr><td><b>Micro du téléphone inclus</b></td><td>Caméra seule (par défaut, zéro charge audio), caméra + micro ou micro seul, en USB ou Wi-Fi. Traité en Rust avec gain et limiteur doux ; câble virtuel existant ou VB-CABLE en un clic sous Windows, PipeWire/PulseAudio (sans <code>sudo</code>) sous Linux.</td></tr>
  <tr><td><b>Jusqu’à 4K et réglages complets</b></td><td>Jusqu’à 4K si le capteur du téléphone le permet, à 30 i/s (ou 60 i/s si pris en charge). H.264 matériel (et H.265/HEVC optionnel sur les PC Windows compatibles), OpenH264 sous Linux. Pause vidéo avec écran neutre, objectifs, zoom 1×/2×/5×, recadrage, ratios 16:9 / 4:3 / 1:1 / 9:16, rotation, miroir, lampe torche et couleurs.</td></tr>
  <tr><td><b>Léger et gratuit pour de bon</b></td><td>Installateur de 6,6 Mo sous Windows (4,4 Mo en <code>.deb</code> sous Linux, 5,8 Mo en <code>.rpm</code> pour Fedora) ; sous Windows, 5 Mo de RAM dans la zone de notification, moins de 1 % de CPU en diffusion et diffusion optionnelle à la demande (le téléphone attend qu’une app ouvre la caméra). Apache-2.0, sans pub, compte ni télémétrie, 13 langues.</td></tr>
</table>

---

## Démarrer

### Windows

1. **Installez.** Téléchargez `Plugcam_x.y.z_x64-setup.exe` depuis la [dernière version](https://github.com/Qwinty/plugcam/releases/latest) et lancez-le (demande une fois les droits administrateur pour enregistrer la caméra). Vous préférez la version portable ? Extrayez `Plugcam_x.y.z_x64-portable.zip` et lancez `Plugcam.exe` (demande aussi une fois les droits administrateur au premier démarrage).
2. **Activez le débogage USB** sur le téléphone : *Paramètres → À propos du téléphone*, appuyez sept fois sur *Numéro de build*, puis *Paramètres → Système → Options pour les développeurs → Débogage USB*. Le guide de démarrage de Plugcam adapte les étapes selon la marque pour Samsung, Xiaomi/Redmi/POCO, Google Pixel et OnePlus/OPPO/Realme.
3. **Branchez et démarrez.** Branchez le téléphone, appuyez sur *Autoriser* puis sur **Allumer la caméra**. Dans votre appli vidéo, choisissez **Plugcam Camera**. Sous Windows 11 (installé dans `Program Files`), activez *Paramètres → Vidéo → Caméra Windows 11* (une invite UAC) si vous avez aussi besoin de Caméra de Windows, du nouveau Microsoft Teams ou d’applis du Microsoft Store.
4. **Facultatif — Wi-Fi.** Ouvrez *Téléphones et Wi-Fi* dans le panneau latéral et associez par code QR ou code à 6 chiffres (*Options pour les développeurs → Débogage sans fil*), ou cliquez sur *Par câble* tant qu’il est branché. Les deux appareils doivent être sur le même réseau.
5. **Facultatif — micro du téléphone.** Cliquez sur le bouton micro à côté de la caméra (ou depuis la zone de notification) pour caméra + micro ou micro seul. Plugcam réutilise un câble virtuel existant (VB-CABLE, Voicemeeter, Steam Streaming Microphone) ou installe le VB-CABLE officiel (1,3 Mo) en un clic après vérification de la signature Authenticode de VB-Audio, sans changer vos périphériques par défaut (Windows peut demander un redémarrage une fois). Choisissez la sortie du câble (ex. **CABLE Output**) comme micro dans vos applis. Voir le [guide micro Android](https://qwinty.github.io/plugcam/android-microphone/).

**SmartScreen et mises à jour :** le binaire Windows n’est pas encore signé, SmartScreen peut donc afficher « Windows a protégé votre ordinateur » — cliquez sur *Informations complémentaires → Exécuter quand même* ou vérifiez `SHA256SUMS` selon [SECURITY.md](../../SECURITY.md). Plugcam vérifie GitHub une fois par jour (désactivable dans les Paramètres) ; un clic sur *Mise à jour* télécharge, vérifie la signature, installe et redémarre les versions installée et portable.

### Linux

1. **Installez** un paquet x86-64 depuis la [dernière version](https://github.com/Qwinty/plugcam/releases/latest) :
   - **`.deb` (4,4 Mo)** pour Debian, Ubuntu et dérivées : `sudo apt install ./Plugcam_x.y.z_amd64.deb` (inclut `adb` et les règles udev).
   - **`.rpm` (5,8 Mo)** pour Fedora : `sudo dnf install ./Plugcam-x.y.z-1.x86_64.rpm` (installe `android-tools` et les règles udev).
   - **`.AppImage` (80,8 Mo)** embarque WebKitGTK pour les autres distributions : `chmod +x Plugcam_*.AppImage` puis lancez-le. Installez `adb` séparément (`sudo apt install adb`, `sudo dnf install android-tools` ou `sudo pacman -S android-tools`).
2. **Installez `v4l2loopback` :** `sudo apt install v4l2loopback-dkms` (Arch : `v4l2loopback-dkms` depuis Extra avec les en-têtes du noyau tels que `linux-headers` ; Fedora : `v4l2loopback` depuis RPM Fusion). Si aucune caméra virtuelle n’est chargée, Plugcam affiche **Configurer la caméra virtuelle → Ajouter la caméra** ; manuellement : `sudo modprobe v4l2loopback devices=1 card_label="Plugcam Camera" exclusive_caps=1`. Si `v4l2loopback` est déjà chargé (ex. `OBS Virtual Camera`), Plugcam le laisse actif et réutilise le périphérique dès qu’il est libre.
3. **Branchez et démarrez.** Activez le débogage USB (*Options pour les développeurs → Débogage USB*), branchez le téléphone, appuyez sur *Autoriser* et cliquez sur **Allumer la caméra**. Choisissez **Plugcam Camera** (ou la caméra réutilisée) dans votre appli vidéo. L’association Wi-Fi fonctionne comme sous Windows.
4. **Facultatif — micro du téléphone.** Cliquez sur le bouton micro à côté de la caméra. Rien à installer : Plugcam expose **Plugcam Microphone** en espace utilisateur via PipeWire (ou PulseAudio), sans `sudo` ni DKMS.

Sous Linux, les mises à jour vous avertissent et *Mise à jour → Télécharger* ouvre GitHub Releases ; installez le nouveau `.deb`/`.rpm` ou remplacez l’AppImage vous-même. La version Linux est plus récente et moins testée que la version Windows. Guide complet : [Linux setup guide](https://qwinty.github.io/plugcam/linux/) ; notes sur Secure Boot/MOK, groupe `video`, icône GNOME et suppression de l’AppImage dans le [README en anglais](../../README.md#linux).

---

## Documentation

| Ressource | Quand la consulter |
|---|---|
| [Site web Plugcam](https://qwinty.github.io/plugcam/fr/) | Présentation complète et FAQ en français (et 10 autres langues). |
| [Guide micro Android](https://qwinty.github.io/plugcam/android-microphone/) | Configuration audio sous Windows (VB-CABLE) et Linux (PipeWire/PulseAudio) et comparaison avec WO Mic / AudioRelay (en anglais). |
| [Guide Linux](https://qwinty.github.io/plugcam/linux/) | `.deb`, `.rpm` vs AppImage, `v4l2loopback`, Secure Boot/MOK, Wayland et permissions (en anglais). |
| [SECURITY.md](../../SECURITY.md) | Vérification des sommes (`SHA256SUMS`), activité réseau et signalement de vulnérabilités. |
| [README en anglais](../../README.md#build-from-source) & [AGENTS.md](../../AGENTS.md) | Architecture, compilation depuis les sources, carte des modules et contribution ([CONTRIBUTING.md](../../CONTRIBUTING.md)). |

---

## Captures d’écran

<table>
  <tr>
    <td><img src="../screenshots/main-dark-fr.png" alt="Fenêtre principale de Plugcam en thème sombre"></td>
    <td><img src="../screenshots/settings-fr.png" alt="Fenêtre des paramètres de Plugcam en thème clair"></td>
  </tr>
  <tr>
    <td align="center">Le thème sombre suit le système</td>
    <td align="center">Paramètres</td>
  </tr>
  <tr>
    <td><img src="../screenshots/wizard-fr.png" alt="Guide de démarrage pour activer le débogage USB"></td>
    <td><img src="../screenshots/settings-dark-fr.png" alt="Fenêtre des paramètres de Plugcam en thème sombre"></td>
  </tr>
  <tr>
    <td align="center">Guide de démarrage</td>
    <td align="center">Paramètres, thème sombre</td>
  </tr>
</table>

---

## Configuration requise et paramètres

- **PC :** Windows 10 ou 11 (64 bits x86-64) ou Linux 64 bits x86-64 (Ubuntu, Debian, Fedora, Arch et similaires) avec `v4l2loopback`, `adb`, et PipeWire ou PulseAudio pour le micro.
- **Téléphone :** Android 12+ pour la caméra (Android 11+ pour le mode micro seul) et câble USB de données ou même réseau Wi-Fi que le PC.
- **Langues de l’interface (13) :** English, Deutsch, Español, Français, Italiano, Polski, Português, Türkçe, Українська, Русский, 日本語, 한국어, 简体中文.
- **Fichier de paramètres :** JSON dans `%APPDATA%\io.github.plugcam\settings.json` sous Windows (`data\settings.json` à côté de `Plugcam.exe` en version portable) ou `$XDG_CONFIG_HOME/io.github.plugcam/settings.json` (en général `~/.config/io.github.plugcam/settings.json`) sous Linux.

---

## Dépannage

| Symptôme | Solution |
|---|---|
| **Téléphone non détecté** | Sous Windows, Windows Update installe généralement le pilote USB ; sinon installez le [pilote USB de Google](https://developer.android.com/studio/run/win-usb) ou celui du fabricant. Sous Linux, vérifiez qu’`adb` est installé (inclus avec les règles udev dans le `.deb` ; séparément pour l’AppImage — voir le [guide Linux](https://qwinty.github.io/plugcam/linux/)). |
| **« Windows a protégé votre ordinateur » (SmartScreen)** | Binaire non signé — cliquez sur *Informations complémentaires → Exécuter quand même* ou vérifiez `SHA256SUMS` selon [SECURITY.md](../../SECURITY.md). |
| **Conflit avec OBS Virtual Camera sous Linux** | Arrêtez d’abord la sortie OBS Virtual Camera ; Plugcam laisse `v4l2loopback` chargé et réutilise le périphérique dès qu’il est libre. |
| **Fenêtre vide sous Linux (NVIDIA / Wayland)** | Lancez Plugcam avec `WEBKIT_DISABLE_DMABUF_RENDERER=1`. |
| **Un objectif ne diffuse pas ou une appli échoue** | Plugcam masque les objectifs bloqués aux applis tierces et bascule sur la caméra principale. Pour tout autre souci, enregistrez un rapport via **Paramètres → Diagnostic → Enregistrer le rapport** (masque les numéros de série et votre dossier utilisateur) et joignez-le à une [issue](https://github.com/Qwinty/plugcam/issues/new/choose). |

---

## Comparaison

Applis commerciales généralement essayées en premier (septembre 2026 ; ligne micro vérifiée en décembre 2026). Les offres gratuites changent souvent, chaque nom renvoie vers la page de l’éditeur.

| | Plugcam | [DroidCam](https://droidcam.app/) | [Iriun](https://iriun.com/) | [iVCam](https://www.e2esoft.com/ivcam/) | [Camo](https://camo.com/pricing) | [Phone Link](https://support.microsoft.com/en-us/windows/apps/phonelink/use-your-mobile-device-s-camera) |
|---|---|---|---|---|---|---|
| Appli sur le téléphone | **aucune** | oui | oui | oui | oui | Link to Windows |
| Image gratuite | **jusqu’à 4K, 30 ou 60 i/s** | 640×480 ; filigrane en HD | jusqu’à 4K, avec filigrane | filigrane ; 640×480 après essai | jusqu’à 720p | 720p |
| Publicité | **aucune** | oui | oui | oui | aucune | aucune |
| Connexion | **USB, Wi-Fi** | USB, Wi-Fi | USB, Wi-Fi | USB, Wi-Fi | USB, Wi-Fi | Wi-Fi + Bluetooth |
| Micro du téléphone | **oui (USB/Wi-Fi, sans pub ni limite)** | oui | oui | oui (limites d’essai) | oui (réglages audio : macOS seul) | non |
| Open source | **oui, Apache-2.0** | client PC seul | non | non | non | non |
| Téléchargement Windows | **6,6 Mo** | 98 Mo | 8,8 Mo, nécessite .NET Desktop Runtime | ~43 Mo | ~475 Mo | intégré à Windows 11 |

Deux options sans appli peut-être déjà disponibles : Android 14+ peut inclure un mode webcam USB natif si activé par le fabricant (les Pixel l’ont), et [scrcpy](https://github.com/Genymobile/scrcpy) affiche la caméra dans une fenêtre (OBS requis sous Windows pour en faire une webcam).

<details>
<summary>Comparaison avec d’autres projets open source (Telescope, Owlmic, VCamdroid, Android Webcam Project, BestCam, scrcpy)</summary>

Vérifié d’après le README de chaque projet en décembre 2026. Les autres proposent des versions plus anciennes d’Android, Google Play ou des effets audio ; Plugcam mise sur une interface graphique simple et légère pour Windows et Linux, sans appli sur le téléphone ni OBS.

| | Plugcam | [Telescope](https://github.com/LunarKittyy/Telescope) | [Owlmic](https://github.com/diveshpatil9104/owlmic) | [VCamdroid](https://github.com/darusc/VCamdroid) | [Android Webcam Project](https://github.com/soubhagyajit/Android-Webcam-Project) | [BestCam](https://github.com/OneLimeStudio/BestCam) (alpha) | [scrcpy](https://github.com/Genymobile/scrcpy) |
|---|---|---|---|---|---|---|---|
| Appli sur le téléphone | **aucune** | APK (ou caméra navigateur) | APK | APK | appli (Google Play) | APK | aucune |
| Webcam virtuelle | DirectShow (Win) + MF optionnel (Win 11), v4l2loopback (Linux) | MF (Win 11), DirectShow (Win 10), v4l2loopback (Linux) | MF (Win 11), DirectShow (Win 10), v4l2loopback (Linux) | DirectShow (Windows) | DirectShow (Windows) | Media Foundation (Win 11 22H2+) | via OBS (Win) ; v4l2loopback (Linux) |
| Micro du téléphone | **oui** (VB-CABLE / PipeWire) | oui | oui (WASAPI / PipeWire, RNNoise) | non | non | non | audio vers PC (câble virtuel requis) |
| Connexion | USB, Wi-Fi | USB, Wi-Fi | USB, Wi-Fi, Bluetooth (audio, Windows) | USB, Wi-Fi | USB, Wi-Fi | USB | USB, Wi-Fi |
| Android | 12+ (micro : 11+) | 8.0+ (ou iPhone via navigateur) | 8.0+ | 7.0+ | 8.0+ | 8.0+ | 12+ pour caméra |
| Sur le PC | **GUI simple à un bouton** avec aperçu, réglages et guide initial (Win + Linux) | GUI riche avec réglages Pro et plugins (Win + Linux) | panneau GUI sous Windows ; CLI et dialogues sous Linux | GUI basique (Windows) | GUI (Windows) | appli barre des tâches Windows (alpha) | CLI ; fenêtre vidéo seule |
| Installation | installeur/zip Win (màj auto) ; `.deb`/`.rpm`/AppImage Linux | installeur/zip Win ; AppImage/tar.gz Linux | installeur Win ; `.deb`/`.rpm`/AppImage Linux | zip + `install.bat` (admin) | installeur Windows | zip, sans installeur | zip ou winget |
| Licence | Apache-2.0 | AGPL-3.0 | MIT | MIT | GPL-3.0 | GPL-2.0 | Apache-2.0 |

</details>

### Performances

Plugcam est une appli native en Rust avec une petite caméra virtuelle C++ et le WebView2 du système ([Tauri](https://tauri.app), sans Chromium embarqué). Décodage, recadrage, couleurs et sortie caméra restent en Rust ; fermé dans la zone de notification, WebView2 est totalement arrêté.

Mesuré sous Windows 11 (Ryzen 7 8845HS / Radeon 780M, OnePlus 11R en 1080p30), en comptant Plugcam et tous ses processus WebView2, en moyenne sur une minute avec [`scripts/measure.ps1`](../../scripts/measure.ps1) (plage de travail privée et part des 16 threads, comme dans le Gestionnaire des tâches ; `adb` partagé ajoute ~2 Mo) :

| État | Mémoire | CPU |
|---|---|---|
| Dans la zone de notification | **5 Mo** | 0 % |
| Fenêtre ouverte, caméra éteinte | 80 Mo | 0 % |
| Diffusion 1080p30, dans la zone de notification | 75 Mo | **0,4 %** |
| Diffusion 1080p30, fenêtre ouverte avec aperçu | 199 Mo | 3,4 % |

---

## Questions fréquentes

### Peut-on utiliser son téléphone Android comme webcam sous Windows ou Linux sans installer d’appli dessus ?

Oui. Plugcam lance le serveur caméra de `scrcpy` sur le téléphone via le débogage USB le temps de la diffusion et le retire à l’arrêt. Aucun APK ni root n’est nécessaire, seulement Android 12+ (Android 14+ peut aussi inclure un mode webcam USB natif, comme sur les Pixel). Voir [Démarrer](#démarrer).

### Existe-t-il une alternative gratuite et open source à DroidCam, Iriun ou iVCam ?

Oui : Plugcam est open source sous licence Apache-2.0 et diffuse jusqu’à la 4K à 30 i/s (ou 60 i/s si pris en charge) ainsi que le micro du téléphone, en USB ou Wi-Fi, sans filigrane, pub, limite de durée ni compte. Voir [Comparaison](#comparaison).

### Puis-je utiliser mon téléphone Android comme micro pour mon PC ?

Oui. Envoyez le micro du téléphone avec la caméra ou seul (dès Android 11 en mode micro seul), en USB ou Wi-Fi. Sous Windows, Plugcam utilise un câble virtuel existant ou installe VB-CABLE (1,3 Mo ; choisissez **CABLE Output** dans vos applis) ; sous Linux, il expose **Plugcam Microphone** via PipeWire ou PulseAudio sans `sudo`. Seul le micro est transmis, pas l’audio lu par le téléphone. Voir le [guide micro Android](https://qwinty.github.io/plugcam/android-microphone/).

### Quelles applis peuvent utiliser Plugcam Camera ?

Sous Windows, DirectShow fonctionne d’emblée dans Zoom, Discord, Telegram Desktop, OBS, Chrome, Edge, Firefox et les appels web comme Google Meet. Sous Windows 11 installé dans `Program Files`, activez **Paramètres → Vidéo → Caméra Windows 11** (une invite UAC) pour exposer **Plugcam Camera** via Windows Media Foundation dans Caméra de Windows, l’aperçu des Paramètres Windows, le nouveau Microsoft Teams et les autres applis du Microsoft Store. Sous Linux, toutes les applis lisant V4L2 (`v4l2loopback`) la voient.

### Est-ce qu’il faut OBS ?

Non. Plugcam enregistre sa propre caméra virtuelle directement, les logiciels de visio voient donc **Plugcam Camera** sans capturer de fenêtre dans OBS.

### Plugcam fonctionne-t-il avec un iPhone ou sur macOS ?

Non — Plugcam est conçu pour les téléphones Android avec un PC Windows ou Linux. Sur Mac avec iPhone, la Caméra de continuité est intégrée.

### Quels téléphones Android sont compatibles ?

La caméra requiert Android 12+ (exigence de scrcpy) ; le mode micro seul fonctionne dès Android 11+. Développé et testé principalement sur un OnePlus 11R (Android 15) et Chrome ; les autres téléphones Android 12+ devraient fonctionner pareil. En cas de souci, signalez-le sur [Issues](https://github.com/Qwinty/plugcam/issues/new/choose).

### Plugcam est-il une interface graphique (GUI) pour scrcpy ?

Plugcam est une application de bureau graphique (GUI) autonome avec aperçu en direct, boutons caméra et micro, mise en pause de la vidéo, réglages d’objectif, zoom, recadrage et couleur, association Wi-Fi et icône dans la zone de notification — aucune ligne de commande n’est nécessaire au quotidien. En coulisses, il utilise `scrcpy-server` via ADB pour capturer sans APK, et ajoute son propre décodeur natif en Rust, sa caméra virtuelle DirectShow / Windows 11 Media Foundation / `v4l2loopback` et son micro virtuel.

### Plugcam est-il sûr ?

Oui : Plugcam n’a aucun serveur ni télémétrie, vidéo et son restent entre votre téléphone et votre PC. Les seules connexions sortantes sont la vérification quotidienne facultative des mises à jour sur GitHub et, à votre demande sous Windows, le téléchargement de VB-CABLE depuis VB-Audio. Le binaire Windows n’étant pas encore signé, SmartScreen peut avertir ; le code est ouvert sur GitHub et la vérification `SHA256SUMS` est détaillée dans [SECURITY.md](../../SECURITY.md).

---

## Confidentialité et sécurité

Plugcam n’a ni serveur ni télémétrie : vidéo et audio restent sur le câble ou votre réseau local. Les seules requêtes réseau sont la vérification quotidienne optionnelle sur GitHub (désactivable dans les Paramètres) et, sous Windows uniquement à votre demande, le téléchargement du pilote officiel VB-CABLE depuis VB-Audio. Vérification des sommes, SmartScreen et signalement de failles : [SECURITY.md](../../SECURITY.md).

## Licence et développement

Licence : [Apache-2.0](../../LICENSE). Composants tiers : [THIRD_PARTY_NOTICES.md](../../THIRD_PARTY_NOTICES.md). Fonctionnement interne, compilation depuis les sources et carte du code : [README en anglais](../../README.md#build-from-source) et [AGENTS.md](../../AGENTS.md).
