// Facts shared by every page of the site. A release bump edits `release` and
// then `node scripts/build-site.mjs` rewrites all pages, sitemap.xml and llms.txt.

export const origin = 'https://qwinty.github.io/plugcam/';

export const release = {
  version: '0.5.0',
  windowsInstallerMB: '6.5',
  portableZipMB: '8.2',
  debMB: '4.4',
  rpmMB: '5.8',
  appImageMB: '80.7',
  updated: '2026-12-17',
};

// `hreflang` is the BCP 47 tag used for <html lang>, hreflang links and JSON-LD.
// `slug` is the folder under docs/ ("" is the site root); `shot` is the suffix of
// docs/screenshots/main-{light,dark}-<shot>.png; `file` is the module in this folder.
export const locales = [
  { key: 'en', file: 'en', slug: '', hreflang: 'en', code: 'EN', endonym: 'English', english: 'English', shot: 'en', ogLocale: 'en_US' },
  { key: 'ru', file: 'ru', slug: 'ru', hreflang: 'ru', code: 'RU', endonym: 'Русский', english: 'Russian', shot: 'ru', ogLocale: 'ru_RU' },
  { key: 'de', file: 'de', slug: 'de', hreflang: 'de', code: 'DE', endonym: 'Deutsch', english: 'German', shot: 'de', ogLocale: 'de_DE' },
  { key: 'es', file: 'es', slug: 'es', hreflang: 'es', code: 'ES', endonym: 'Español', english: 'Spanish', shot: 'es', ogLocale: 'es_ES' },
  { key: 'fr', file: 'fr', slug: 'fr', hreflang: 'fr', code: 'FR', endonym: 'Français', english: 'French', shot: 'fr', ogLocale: 'fr_FR' },
  { key: 'pt-BR', file: 'pt-br', slug: 'pt-br', hreflang: 'pt-BR', code: 'PT', endonym: 'Português', english: 'Brazilian Portuguese', shot: 'pt-BR', ogLocale: 'pt_BR' },
  { key: 'ja', file: 'ja', slug: 'ja', hreflang: 'ja', code: 'JA', endonym: '日本語', english: 'Japanese', shot: 'ja', ogLocale: 'ja_JP' },
  { key: 'zh-Hans', file: 'zh-cn', slug: 'zh-cn', hreflang: 'zh-Hans', code: 'ZH', endonym: '简体中文', english: 'Simplified Chinese', shot: 'zh-CN', ogLocale: 'zh_CN' },
  // No localized screenshots yet for these three: they reuse the English app window.
  { key: 'id', file: 'id', slug: 'id', hreflang: 'id', code: 'ID', endonym: 'Bahasa Indonesia', english: 'Indonesian', shot: 'en', ogLocale: 'id_ID' },
  { key: 'tr', file: 'tr', slug: 'tr', hreflang: 'tr', code: 'TR', endonym: 'Türkçe', english: 'Turkish', shot: 'en', ogLocale: 'tr_TR' },
  { key: 'pl', file: 'pl', slug: 'pl', hreflang: 'pl', code: 'PL', endonym: 'Polski', english: 'Polish', shot: 'en', ogLocale: 'pl_PL' },
];

export const repo = 'https://github.com/Qwinty/plugcam';

// Product names stay in English on every page.
export const comparedApps = [
  ['DroidCam', 'https://droidcam.app/'],
  ['Iriun', 'https://iriun.com/'],
  ['iVCam', 'https://www.e2esoft.com/ivcam/'],
  ['Camo', 'https://camo.com/pricing'],
  ['Phone Link', 'https://support.microsoft.com/en-us/windows/apps/phonelink/use-your-mobile-device-s-camera'],
];

export const comparedProjects = [
  ['Telescope', 'https://github.com/LunarKittyy/Telescope'],
  ['Owlmic', 'https://github.com/diveshpatil9104/owlmic'],
  ['VCamdroid', 'https://github.com/darusc/VCamdroid'],
  ['Android Webcam Project', 'https://github.com/soubhagyajit/Android-Webcam-Project'],
  ['BestCam', 'https://github.com/OneLimeStudio/BestCam'],
  ['scrcpy', 'https://github.com/Genymobile/scrcpy'],
];

// Languages the app itself speaks, written in their own names.
export const appLanguages = 'English, Deutsch, Español, Français, Italiano, Polski, Português, Türkçe, Українська, Русский, 日本語, 한국어, 简体中文';
