// Strings may hold trusted inline HTML. Placeholders: {version} {win} {zip} {deb} {rpm} {appImage} {date} {langs} {windowsGuide} {linuxGuide} {micGuide}.
export default {
  size: { unit: 'Mo', decimal: ',', sep: ' ' },
  months: ['janvier', 'février', 'mars', 'avril', 'mai', 'juin', 'juillet', 'août', 'septembre', 'octobre', 'novembre', 'décembre'],
  dateFormat: '{d} {m} {y}',

  title: "Android comme webcam et micro PC (Gratuit, Open Source) | Plugcam",
  description: "Appli bureau légère en Rust (GUI) pour Windows et Linux : Android en webcam et micro (USB/Wi-Fi). Alternative libre à DroidCam, Iriun et WO Mic sans APK.",
  ogTitle: 'Plugcam : votre téléphone Android comme webcam et micro pour Windows et Linux',
  ogDescription: "Appli Rust légère (USB/Wi-Fi) : webcam et micro sans appli mobile, OBS ni filigrane. Gratuit et open source.",
  ldDescription: "Appli bureau légère en Rust (GUI), gratuite et open source : Android en webcam et micro pour Windows et Linux en USB/Wi-Fi, sans APK, OBS ni filigrane.",

  langLabel: 'Langue',
  nav: { compare: 'Comparaison', faq: 'FAQ' },
  guides: {
    label: "Guides",
    windows: "Installation sous Windows",
    linux: "Installation sous Linux",
    mic: "Micro Android sur le PC",
    alt: "Alternative à DroidCam et WO Mic",
    trouble: "Dépannage",
    langNote: "(en anglais)",
  },

  h1: 'Votre téléphone Android comme webcam et micro pour Windows et Linux',
  lede: "Une application de bureau graphique légère en Rust (GUI) pour Windows et Linux : caméra, micro ou les deux, en USB ou Wi-Fi, en un clic. Sans appli sur le téléphone, sans ligne de commande, sans OBS ni filigrane. Alternative gratuite et open source à DroidCam, Iriun, iVCam et WO Mic.",
  download: 'Télécharger Plugcam',
  source: 'Code source sur GitHub',
  dl: {
    winExe: "Installateur Windows ({win})",
    winZip: "Zip portable ({zip})",
    linDeb: "Linux .deb ({deb})",
    linRpm: "Fedora .rpm ({rpm})",
    linAppImage: "AppImage ({appImage})",
    all: "Toutes les versions & SHA-256",
    note: "Binaire Windows non signé — <a href=\"https://github.com/Qwinty/plugcam/blob/main/SECURITY.md\">vérifiez d’abord le SHA-256</a> ; SmartScreen peut avertir au premier lancement (Informations complémentaires → Exécuter quand même).",
  },
  meta: 'Version {version} · {win} sous Windows, {deb} en .deb sous Linux · Android 12+ (micro : 11+) · Apache-2.0',
  shotAlt: 'La fenêtre principale de Plugcam avec la zone d’aperçu et, à droite, les réglages de caméra, de micro, d’objectif et de couleur',

  why: {
    h2: 'Pourquoi Plugcam',
    sub: '« Plugcam Camera » apparaît à côté de vos autres caméras dans Zoom, Discord, Telegram Desktop, OBS, Chrome, Edge et Firefox — et sur une version installée sous Windows 11, le mode optionnel Caméra Windows 11 la rend aussi accessible dans Caméra Windows, le nouveau Microsoft Teams et les applis du Microsoft Store.',
    cards: [
      ['Rien sur le téléphone', 'Le temps de la diffusion, Plugcam lance la partie caméra de scrcpy via le débogage USB, puis la retire quand vous arrêtez. Pas d’APK, pas de root.'],
      ['USB ou Wi-Fi', 'Associez le téléphone une fois par code QR ou avec un code à six chiffres, ou faites-le passer du câble au Wi-Fi d’un clic. Il se reconnecte tout seul et reste sur le téléphone que vous avez choisi.'],
      ['Jusqu’à 4K, 30 ou 60 i/s', 'La 4K si la caméra du téléphone la capte, 60 i/s sur les téléphones compatibles. H.264 matériel (plus H.265/HEVC en option sur les PC Windows compatibles) ; décodé par le GPU sous Windows et avec OpenH264 sous Linux.'],
      ['Le micro du téléphone aussi', 'Envoyez le <a href="{micGuide}">micro du téléphone</a> avec la caméra ou seul, en USB ou Wi-Fi, avec réglage du gain et limiteur doux. Passe par un câble virtuel (ou VB-CABLE en un clic) sous Windows et PipeWire ou PulseAudio sous Linux — sans APK, FFmpeg ni root.'],
      ['Léger pour votre PC', 'Sous Windows, 5 Mo de mémoire dans la zone de notification, moins de 1 % du processeur en diffusion et diffusion optionnelle à la demande (le téléphone attend qu’une app ouvre la caméra). Un installateur Windows de {win}, un <code>.deb</code> Linux de {deb} ou un <code>.rpm</code> Fedora de {rpm}.'],
      ['Gratuit pour de bon', 'Pas de filigrane, de publicité, de limite de durée, de compte ni de télémétrie. La vidéo ne quitte jamais votre PC ni votre réseau local.'],
      ['Tous les réglages de la caméra', 'Caméra avant ou arrière et chaque objectif, Mettre la vidéo en pause avec écran neutre, zoom, recadrage, formats de sortie 16:9 / 4:3 / 1:1 / 9:16, lampe torche, rotation, effet miroir et réglages de couleur.'],
      ['Windows et Linux', 'Windows 10 et 11 (DirectShow par défaut + caméra Media Foundation optionnelle sous Windows 11 ; installateur ou zip portable avec mises à jour signées en un clic) et Linux 64 bits (<code>.deb</code>, <code>.rpm</code> ou AppImage avec <code>v4l2loopback</code>).'],
      ['13 langues', '{langs}.'],
    ],
  },

  start: {
    h2: 'Démarrer',
    sub: 'La première fois, il y a trois étapes. Ensuite, il suffit de brancher le téléphone, ou d’être sur le même Wi-Fi, et d’appuyer sur un bouton.',
    steps: [
      ['Installer Plugcam', 'Depuis la <a href="https://github.com/Qwinty/plugcam/releases/latest">dernière version</a> : sous Windows, lancez l’installateur ou le zip portable (il demande une fois les droits d’administrateur, pour ajouter la caméra ; <a href="{windowsGuide}">installation sous Windows</a>). Sous Linux, installez le <code>.deb</code>, le <code>.rpm</code> (Fedora) ou l’AppImage avec <code>v4l2loopback</code>, puis cliquez sur « Ajouter la caméra » (<a href="{linuxGuide}">installation sous Linux</a>).'],
      ['Activer le débogage USB', 'Sur le téléphone : Paramètres → À propos du téléphone, appuyez sept fois sur Numéro de build, puis Options pour les développeurs → Débogage USB. Le guide de démarrage de Plugcam adapte les étapes selon la marque (Samsung, Xiaomi, Pixel et OnePlus).'],
      ['Brancher et diffuser', 'Appuyez sur Autoriser sur le téléphone, puis sur Allumer la caméra. Dans votre appli vidéo, choisissez Plugcam Camera. Pour le Wi-Fi, ouvrez Téléphones et Wi-Fi dans le panneau latéral et associez le téléphone par code QR ou code d’association, ou appuyez sur Par câble. Envie du <a href="{micGuide}">micro du téléphone</a> aussi ? Appuyez sur le bouton du micro à côté de celui de la caméra : sous Linux, cela fonctionne tel quel ; sous Windows, Plugcam utilise un câble virtuel existant ou installe VB-CABLE pour vous.'],
    ],
  },

  alpha: 'alpha',
  compare: {
    h2: 'Comparaison avec les autres applis',
    sub: 'Les applis que l’on essaie d’habitude en premier, en septembre 2026 (ligne du micro vérifiée en décembre 2026). Les offres gratuites changent souvent, chaque nom renvoie donc à la page de l’éditeur.',
    apps: [
      ['Appli sur le téléphone', 'aucune', 'oui', 'oui', 'oui', 'oui', 'Link to Windows'],
      ['Image gratuite', 'jusqu’à 4K, 30 ou 60 i/s', '640×480 ; filigrane en HD', 'jusqu’à 4K, avec filigrane', 'filigrane ; 640×480 après l’essai', 'jusqu’à 720p', '720p'],
      ['Publicité', 'aucune', 'oui', 'oui', 'oui', 'aucune', 'aucune'],
      ['Connexion', 'USB, Wi-Fi', 'USB, Wi-Fi', 'USB, Wi-Fi', 'USB, Wi-Fi', 'USB, Wi-Fi', 'Wi-Fi + Bluetooth'],
      ['Micro du téléphone', 'oui (USB ou Wi-Fi, sans pub ni limite de durée)', 'oui', 'oui', 'oui (limites de l’essai applicables)', 'oui (réglages audio : macOS uniquement)', 'non'],
      ['Open source', 'oui, Apache-2.0', 'client PC seulement', 'non', 'non', 'non', 'non'],
      ['Téléchargement Windows', '{win}', '98 Mo', '8,8 Mo, nécessite .NET Desktop Runtime', 'environ 43 Mo', 'environ 475 Mo', 'intégré à Windows 11'],
    ],
    note: 'Plugcam envoie le micro du téléphone (depuis la version 0.4.0) et propose une caméra Media Foundation optionnelle sous Windows 11 (depuis la version 0.5.0) pour Caméra Windows, le nouveau Microsoft Teams et les applis du Microsoft Store.',
    projectsH2: 'Autres projets open source',
    projectsSub: 'Plugcam offre sous Windows et Linux une appli de bureau simple à un bouton pour webcam et micro via ADB sans rien installer sur le téléphone ni passer par OBS (Telescope propose aussi un mode caméra via navigateur sans appli). Les autres couvrent d’anciennes versions d’Android, Google Play ou des effets audio. scrcpy, sur lequel Plugcam s’appuie, s’utilise en ligne de commande ; Plugcam en fait une interface graphique à un bouton avec aperçu et réglages. Vérifié d’après le README de chaque projet en décembre 2026.',
    projects: [
      ['Appli sur le téléphone', 'aucune', 'APK (ou caméra navigateur)', 'APK', 'APK', 'appli (Google Play)', 'APK', 'aucune'],
      ['Webcam virtuelle', 'oui : DirectShow (Win) + MF optionnelle (Win 11), v4l2loopback (Linux)', 'oui : MF (Win 11), DirectShow (Win 10), v4l2loopback (Linux)', 'oui : MF (Win 11), DirectShow (Win 10), v4l2loopback (Linux)', 'oui, DirectShow (Windows)', 'oui, DirectShow (Windows)', 'oui, Media Foundation (Windows 11 22H2+)', 'via OBS sous Windows ; v4l2loopback sous Linux'],
      ['Micro du téléphone', 'oui (VB-CABLE sous Win ; PipeWire/PulseAudio sous Linux)', 'oui', 'oui (WASAPI / PipeWire, RNNoise)', 'non', 'non', 'non', 'audio vers PC (câble virtuel requis)'],
      ['Connexion', 'USB, Wi-Fi', 'USB, Wi-Fi', 'USB, Wi-Fi, Bluetooth (audio, Windows)', 'USB, Wi-Fi', 'USB, Wi-Fi', 'USB', 'USB, Wi-Fi'],
      ['Android', '12+ (micro : 11+)', '8.0+ (ou iPhone via navigateur)', '8.0+', '7.0+', '8.0+', '8.0+', '12+ pour la caméra'],
      ['Sur le PC', 'GUI simple à un bouton avec aperçu, réglages et guide initial (Win + Linux)', 'GUI riche avec réglages Pro et plugins (Win + Linux)', 'panneau GUI sous Windows ; CLI et dialogues sous Linux', 'GUI basique (Windows)', 'GUI (Windows)', 'appli barre des tâches Windows (alpha)', 'ligne de commande ; fenêtre vidéo seule'],
      ['Installation', 'installeur ou zip Windows (màj auto) ; .deb, .rpm ou AppImage Linux', 'installeur ou zip Windows ; AppImage ou tar.gz Linux', 'installeur Windows ; .deb, .rpm ou AppImage Linux', 'zip, puis install.bat en administrateur', 'installeur Windows', 'zip, sans installeur', 'zip ou winget'],
      ['Licence', 'Apache-2.0', 'AGPL-3.0', 'MIT', 'MIT', 'GPL-3.0', 'GPL-2.0', 'Apache-2.0'],
    ],
  },

  faq: {
    h2: 'Questions fréquentes',
    sub: 'Des réponses courtes aux questions les plus posées.',
    items: [
      ['Peut-on utiliser son téléphone Android comme webcam sous Windows ou Linux sans installer d’appli dessus ?', 'Oui, c’est ce que fait Plugcam. Il lance la partie caméra de scrcpy sur le téléphone via le débogage USB le temps de la diffusion, et la retire quand vous arrêtez. Aucun APK n’est installé, et le téléphone n’a pas besoin d’être rooté, seulement d’Android 12 ou plus récent. Les téléphones sous Android 14 ou plus récent peuvent aussi avoir un mode webcam USB intégré, si le fabricant l’a activé (c’est le cas des Pixel).'],
      ['Existe-t-il une alternative gratuite et open source à DroidCam, Iriun, iVCam ou WO Mic ?', 'Plugcam en est une. Il est open source sous Apache-2.0 et offre jusqu’à la 4K à 30 i/s, ou 60 i/s sur les téléphones compatibles, en USB ou en Wi-Fi, sans filigrane, publicité, limite de durée ni compte. Depuis la version 0.4.0, il envoie aussi le micro du téléphone. Voir la <a href="#compare">comparaison</a>.'],
      ['Quelles applis peuvent utiliser Plugcam Camera ?', 'Sous Windows, DirectShow fonctionne d’emblée dans Zoom, Discord, Telegram Desktop, OBS, Chrome, Edge et Firefox (y compris Google Meet). Sous Windows 11, si Plugcam est installé dans <code>Program Files</code>, activez <b>Paramètres → Vidéo → Caméra Windows 11</b> (une demande administrateur) pour exposer aussi <b>Plugcam Camera</b> via Media Foundation dans Caméra Windows, l’aperçu des Paramètres Windows, le nouveau Microsoft Teams et d’autres applis du Microsoft Store. Sous Linux, Plugcam Camera est un périphérique V4L2 (<code>v4l2loopback</code>) : les applis qui lisent les caméras V4L2 la voient.'],
      ['Est-ce qu’il faut OBS ?', 'Non. Plugcam enregistre sa propre caméra, les logiciels de visio la voient donc directement. Avec scrcpy seul sous Windows, il faudrait capturer sa fenêtre dans OBS et lancer la caméra virtuelle d’OBS.'],
      ['Est-ce que Plugcam marche en Wi-Fi ?', 'Oui, depuis la version 0.2.0. Ouvrez Téléphones et Wi-Fi et associez le téléphone une fois par code QR ou avec un code à six chiffres, depuis Options pour les développeurs → Débogage sans fil, ou appuyez sur Par câble pour faire passer en Wi-Fi un téléphone branché au câble. Les téléphones associés se connectent tout seuls dès qu’ils apparaissent sur le réseau. En Wi-Fi, l’image n’a jamais plus d’une demi-seconde de retard environ : Plugcam saute en avant au lieu de laisser le retard s’accumuler, et baisse le débit si le réseau ne suit pas.'],
      ['Est-ce que Plugcam transmet le son ?', 'Oui, le micro du téléphone, depuis la version 0.4.0. Appuyez sur le bouton du micro à côté de celui de la caméra, ou activez-le depuis la zone de notification, pour envoyer la caméra seule (par défaut), la caméra et le micro, ou le micro seul, en USB ou en Wi-Fi. Il est désactivé par défaut et ne coûte alors aucun traitement audio. Sous Windows, le son passe dans un câble virtuel : Plugcam en trouve un que vous avez déjà ou installe à la demande le VB-CABLE officiel (1,3 Mo), et dans vos applis vous choisissez la sortie de ce câble comme micro (pour VB-CABLE, <code>CABLE Output</code>). Sous Linux, Plugcam ajoute un périphérique <code>Plugcam Microphone</code> via PipeWire ou PulseAudio, sans <code>sudo</code>. Il n’envoie que le micro du téléphone, pas les sons que le téléphone joue ; le mode micro seul fonctionne dès Android 11 (la caméra nécessite Android 12 ou plus récent). Voir le <a href="{micGuide}">guide de configuration du micro Android</a>.'],
      ['Est-ce que Plugcam marche sous Linux ?', 'Oui, depuis la version 0.3.0, sous Linux 64 bits, en paquet <code>.deb</code>, en paquet natif Fedora <code>.rpm</code> ou en AppImage (voir l’<a href="{linuxGuide}">installation sous Linux</a>). La caméra virtuelle utilise <code>v4l2loopback</code> et Plugcam peut le charger d’un clic, sans toucher à une configuration existante (comme la caméra virtuelle d’OBS). La vidéo est décodée par le processeur avec OpenH264. Sous Linux, les mises à jour ne s’installent pas toutes seules : Plugcam vous prévient et ouvre la page de la version. Le micro du téléphone apparaît comme <code>Plugcam Microphone</code> via PipeWire ou PulseAudio.'],
      ['Est-ce que Plugcam marche avec un iPhone ou sur macOS ?', 'Non, Plugcam a besoin d’un téléphone Android et d’un PC sous Windows ou Linux. Sur un Mac avec un iPhone, la Caméra de continuité est intégrée.'],
      ['Quels téléphones Android sont compatibles avec Plugcam ?', 'La caméra nécessite Android 12 ou plus récent, car scrcpy ne peut la capturer qu’à partir d’Android 12 ; le mode micro seul fonctionne dès Android 11. Il a été développé et testé avec un OnePlus 11R (Android 15) et Chrome ; les autres téléphones devraient fonctionner de la même façon. Certains téléphones listent des objectifs qu’ils ne diffusent pas aux applis tierces ; Plugcam s’en aperçoit, masque l’objectif et passe à la caméra principale. Si votre téléphone ou votre appli ne fonctionne pas, <a href="https://github.com/Qwinty/plugcam/issues">ouvrez une issue</a> en indiquant le modèle du téléphone et l’appli. Dans Plugcam, Paramètres → Diagnostic → Enregistrer le rapport crée un fichier à y joindre.'],
      ['Est-ce sûr ?', 'Oui. Plugcam n’a ni serveurs ni télémétrie : la vidéo et le son vont uniquement de votre téléphone à votre PC. Il ne se connecte à internet que pour chercher les mises à jour sur GitHub (désactivable) et, si vous le demandez, pour télécharger VB-CABLE depuis VB-Audio. Windows peut afficher « Windows a protégé votre ordinateur », car Plugcam n’est pas encore signé : cliquez sur <b>Informations complémentaires → Exécuter quand même</b>. Le code est ouvert sur <a href="https://github.com/Qwinty/plugcam">GitHub</a>, et la <a href="https://github.com/Qwinty/plugcam/blob/main/SECURITY.md">politique de sécurité</a> explique comment vérifier un téléchargement.'],
      ["Plugcam est-il une interface graphique (GUI) pour scrcpy ?", "Plugcam est une application de bureau graphique (GUI) autonome avec aperçu en direct, boutons caméra et micro, mise en pause de la vidéo, réglages d’objectif, zoom, recadrage et couleur, association Wi-Fi et icône dans la zone de notification — aucune ligne de commande n’est nécessaire au quotidien. En coulisses, il utilise <code>scrcpy-server</code> via ADB pour capturer sans APK, et ajoute son propre décodeur natif en Rust, sa caméra virtuelle DirectShow / Media Foundation Windows 11 / <code>v4l2loopback</code> et son micro virtuel."],
    ],
  },

  final: 'Essayez avec votre téléphone',
  footer: {
    license: 'Plugcam est un logiciel libre sous licence <a href="https://github.com/Qwinty/plugcam/blob/main/LICENSE">Apache-2.0</a>, par Maxim Esipov. Basé sur <a href="https://github.com/Genymobile/scrcpy">scrcpy</a>, <a href="https://github.com/tshino/softcam">Softcam</a> et <a href="https://github.com/cisco/openh264">OpenH264</a>.',
    updated: 'Mis à jour le {date}',
    codeSigning: "Politique de signature de code",
  },
};
