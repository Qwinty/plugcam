// Generates the multilingual static site in docs/ from scripts/site-locales/.
//   node scripts/build-site.mjs          write docs/**/index.html, sitemap.xml and llms.txt
//   node scripts/build-site.mjs --check  exit 1 when a committed file differs from the output
import { existsSync, mkdirSync, readFileSync, writeFileSync } from 'node:fs';
import { dirname, join } from 'node:path';
import { fileURLToPath, pathToFileURL } from 'node:url';
import { appLanguages, comparedApps, comparedProjects, locales, origin, release as committedRelease, repo } from './site-locales/shared.mjs';
import { guides } from './site-locales/guides.mjs';
import { localizedMicGuides } from './site-locales/mic-guides.mjs';
import { llmsTxt } from './site-locales/llms.mjs';

const here = dirname(fileURLToPath(import.meta.url));
export const docsDir = join(here, '..', 'docs');
// A Windows checkout may convert text files to CRLF; the site is always generated with LF.
export const readText = path => readFileSync(path, 'utf8').replace(/\r\n/g, '\n');
const css = readText(join(here, 'site-locales', 'site.css')).trimEnd();
const googleVerification = 'JsM0jPOwlgjejLhl3chcfUR6Yp575hIL9GSVrpSKo5g';

const globe = '<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><circle cx="12" cy="12" r="9"/><path d="M3 12h18"/><path d="M12 3c2.6 2.6 3.9 5.6 3.9 9s-1.3 6.4-3.9 9c-2.6-2.6-3.9-5.6-3.9-9S9.4 5.6 12 3z"/></svg>';
const chevron = '<svg class="chev" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2.4" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><path d="m6 9 6 6 6-6"/></svg>';
// Progressive enhancement only: the menu is a plain <details> and every link works without this.
const closeMenuScript = `(function () {
  var menu = document.querySelector('.lang-switch');
  if (!menu) return;
  document.addEventListener('click', function (e) { if (menu.open && !menu.contains(e.target)) menu.open = false; });
  document.addEventListener('keydown', function (e) {
    if (e.key === 'Escape' && menu.open) { menu.open = false; menu.querySelector('summary').focus(); }
  });
})();`;

const esc = s => s.replace(/&/g, '&amp;').replace(/</g, '&lt;').replace(/>/g, '&gt;').replace(/"/g, '&quot;');
const pageUrl = loc => origin + (loc.slug ? `${loc.slug}/` : '');
const jsonLd = obj => JSON.stringify(obj, null, 2).replace(/</g, '\\u003c');
const entities = { amp: '&', lt: '<', gt: '>', quot: '"', apos: "'", nbsp: ' ' };
/** Visible text of an inline HTML string: no tags, entities decoded, whitespace collapsed. */
const plainText = html => html
  .replace(/<[^>]*>/g, '')
  .replace(/&(?:#(\d+)|#x([\da-f]+)|(\w+));/gi, (m, dec, hex, name) => {
    if (dec) return String.fromCodePoint(Number(dec));
    if (hex) return String.fromCodePoint(parseInt(hex, 16));
    return entities[name.toLowerCase()] ?? m;
  })
  .replace(/\s+/g, ' ')
  .trim();
const englishMonths = ['January', 'February', 'March', 'April', 'May', 'June', 'July', 'August', 'September', 'October', 'November', 'December'];
const englishDate = iso => {
  const [y, m, d] = iso.split('-').map(Number);
  return `${d} ${englishMonths[m - 1]} ${y}`;
};
const faqEntities = items => items.map(([q, a]) => ({
  '@type': 'Question',
  name: plainText(q),
  acceptedAnswer: { '@type': 'Answer', text: plainText(a) },
}));
const screenshot = (suffix, scheme) => `screenshots/main-${scheme}-${suffix}.png`;

const releaseDownloads = release => {
  const v = release.version;
  const base = `${repo}/releases/download/v${v}`;
  return {
    winExe: `${base}/Plugcam_${v}_x64-setup.exe`,
    winZip: `${base}/Plugcam_${v}_x64-portable.zip`,
    linDeb: `${base}/Plugcam_${v}_amd64.deb`,
    linRpm: `${base}/Plugcam-${v}-1.x86_64.rpm`,
    linAppImage: `${base}/Plugcam_${v}_amd64.AppImage`,
    tagUrl: `${repo}/releases/tag/v${v}`,
  };
};

const allDownloadKeys = ['winExe', 'winZip', 'linDeb', 'linRpm', 'linAppImage'];
const renderDirectLinks = (dl, labels, keys = allDownloadKeys) => [
  ...keys.map(key => `<a href="${dl[key]}">${labels[key]}</a>`),
  `<a href="${dl.tagUrl}">${labels.all}</a>`,
].join('<span class="sep" aria-hidden="true">·</span>');

// All 6 language variants of the /android-microphone/ guide (EN + 5 localized).
const micGuideLocales = [
  { key: 'en', slug: '', path: 'android-microphone/', hreflang: 'en', code: 'EN', endonym: 'English', ogLocale: 'en_US' },
  ...localizedMicGuides.map(g => ({
    key: g.key, slug: g.slug, path: g.path, hreflang: g.hreflang, code: g.code, endonym: g.endonym, ogLocale: g.ogLocale,
  })),
];
const localizedMicBySlug = new Map(localizedMicGuides.map(g => [g.slug, g]));

function pngSize(path) {
  const b = readFileSync(path);
  return { width: b.readUInt32BE(16), height: b.readUInt32BE(20) };
}

function fillDeep(value, ctx) {
  if (typeof value === 'string') {
    return value.replace(/\{(\w+)\}/g, (m, key) => {
      if (!(key in ctx)) throw new Error(`Unknown placeholder ${m} in: ${value}`);
      return ctx[key];
    });
  }
  if (Array.isArray(value)) return value.map(v => fillDeep(v, ctx));
  if (value && typeof value === 'object') return Object.fromEntries(Object.entries(value).map(([k, v]) => [k, fillDeep(v, ctx)]));
  return value;
}

function formatDate(iso, c) {
  const [y, m, d] = iso.split('-').map(Number);
  return c.dateFormat.replace('{y}', y).replace('{M}', m).replace('{m}', c.months[m - 1]).replace('{d}', d);
}

function formatSize(mb, c) {
  return `${mb.replace('.', c.size.decimal)}${c.size.sep}${c.size.unit}`;
}

async function loadContent(loc, release) {
  const { default: raw } = await import(`./site-locales/${loc.file}.mjs`);
  const prefix = loc.slug ? '../' : '';
  const hasLocalMic = localizedMicBySlug.has(loc.slug);
  const ctx = {
    windowsGuide: `${prefix}windows/`,
    linuxGuide: `${prefix}linux/`,
    micGuide: hasLocalMic ? 'android-microphone/' : `${prefix}android-microphone/`,
    version: release.version,
    win: formatSize(release.windowsInstallerMB, raw),
    zip: formatSize(release.portableZipMB, raw),
    deb: formatSize(release.debMB, raw),
    rpm: formatSize(release.rpmMB, raw),
    appImage: formatSize(release.appImageMB, raw),
    date: formatDate(release.updated, raw),
    langs: appLanguages,
  };
  const { size, months, dateFormat, ...text } = raw;
  return fillDeep(text, ctx);
}

const row = cells => {
  const [label, us, ...rest] = cells;
  return `            <tr><th>${label}</th><td class="us">${us}</td>${rest.map(c => `<td>${c}</td>`).join('')}</tr>`;
};
const headLinks = list => list.map(([name, url]) => `<th><a href="${url}">${name}</a></th>`);

function renderPage(loc, c, release) {
  const prefix = loc.slug ? '../' : '';
  const url = pageUrl(loc);
  const shot = pngSize(join(docsDir, screenshot(loc.shot, 'light')));
  const shotLight = `${prefix}${screenshot(loc.shot, 'light')}`;
  const shotDark = `${prefix}${screenshot(loc.shot, 'dark')}`;
  const ogImage = `${origin}${screenshot(loc.shot, 'light')}`;
  const dl = releaseDownloads(release);
  const hasLocalMic = localizedMicBySlug.has(loc.slug);
  const micHref = hasLocalMic ? 'android-microphone/' : `${prefix}android-microphone/`;
  const micHreflang = hasLocalMic ? loc.hreflang : 'en';

  const appNode = {
    '@type': 'SoftwareApplication',
    '@id': `${origin}#app`,
    name: 'Plugcam',
    description: c.ldDescription,
    inLanguage: loc.hreflang,
    applicationCategory: 'MultimediaApplication',
    operatingSystem: 'Windows 10, Windows 11, Linux',
    softwareVersion: release.version,
    releaseNotes: `${repo}/releases/tag/v${release.version}`,
    softwareRequirements: 'Windows 10/11 (64-bit) or Linux (64-bit); Android 12+ for camera (Android 11+ for microphone only)',
    featureList: c.why.cards.map(([heading]) => plainText(heading)),
    fileSize: `${release.windowsInstallerMB} MB`,
    downloadUrl: `${repo}/releases/latest`,
    url,
    sameAs: repo,
    license: 'https://www.apache.org/licenses/LICENSE-2.0',
    isAccessibleForFree: true,
    offers: { '@type': 'Offer', price: '0', priceCurrency: 'USD' },
    author: { '@type': 'Person', name: 'Maxim Esipov' },
    screenshot: ogImage,
  };
  const sourceNode = {
    '@type': 'SoftwareSourceCode',
    name: 'Plugcam',
    codeRepository: repo,
    programmingLanguage: ['Rust', 'TypeScript', 'Svelte', 'C++'],
    license: 'https://www.apache.org/licenses/LICENSE-2.0',
    targetProduct: { '@id': `${origin}#app` },
  };
  const faqNode = { '@type': 'FAQPage', inLanguage: loc.hreflang, mainEntity: faqEntities(c.faq.items) };
  const ldJson = jsonLd({ '@context': 'https://schema.org', '@graph': [appNode, sourceNode, faqNode] });

  const alternates = [
    ...locales.map(l => `<link rel="alternate" hreflang="${l.hreflang}" href="${pageUrl(l)}">`),
    `<link rel="alternate" hreflang="x-default" href="${origin}">`,
  ];
  const ogAlternates = locales.filter(l => l !== loc).map(l => `<meta property="og:locale:alternate" content="${l.ogLocale}">`);

  const hrefTo = l => {
    if (l === loc) return './';
    if (!loc.slug) return `${l.slug}/`;
    return l.slug ? `../${l.slug}/` : '../';
  };
  const switcher = [
    '    <details class="lang-switch">',
    `      <summary>${globe}<span class="sr-only">${esc(c.langLabel)}: </span><span>${loc.code}</span>${chevron}</summary>`,
    '      <ul class="lang-menu">',
    ...locales.map(l => `        <li><a href="${hrefTo(l)}" hreflang="${l.hreflang}" lang="${l.hreflang}"${l === loc ? ' aria-current="page"' : ''}>${l.endonym}</a></li>`),
    '      </ul>',
    '    </details>',
  ].join('\n');

  const directLinks = renderDirectLinks(dl, c.dl);

  const faq = c.faq.items.map(([q, a]) => `        <div>\n          <h3>${q}</h3>\n          <p>${a}</p>\n        </div>`).join('\n');
  const projectHeads = comparedProjects.map(([name, u]) => (name === 'BestCam'
    ? `<th><a href="${u}">${name}</a> (${c.alpha})</th>`
    : `<th><a href="${u}">${name}</a></th>`));

  return `<!doctype html>
<html lang="${loc.hreflang}">
<head>
<meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1">
<title>${esc(c.title)}</title>
<meta name="description" content="${esc(c.description)}">
<link rel="canonical" href="${url}">
${alternates.join('\n')}
${loc.slug ? '' : `<meta name="google-site-verification" content="${googleVerification}">\n`}<link rel="icon" href="${prefix}assets/icon.svg" type="image/svg+xml">
<link rel="apple-touch-icon" href="${prefix}assets/icon-256.png">
<meta name="color-scheme" content="light dark">
<meta name="theme-color" content="#f7f7f8" media="(prefers-color-scheme: light)">
<meta name="theme-color" content="#131417" media="(prefers-color-scheme: dark)">
<meta property="og:type" content="website">
<meta property="og:title" content="${esc(c.ogTitle)}">
<meta property="og:description" content="${esc(c.ogDescription)}">
<meta property="og:url" content="${url}">
<meta property="og:image" content="${ogImage}">
<meta property="og:locale" content="${loc.ogLocale}">
${ogAlternates.join('\n')}
<meta name="twitter:card" content="summary_large_image">
<script type="application/ld+json">
${ldJson}
</script>
<style>
${css}
</style>
</head>
<body>
<div class="wrap">
  <header class="top">
    <a class="brand" href="./"><img src="${prefix}assets/icon.svg" alt="" width="28" height="28">Plugcam</a>
    <div class="top-end">
      <nav>
        <a class="opt" href="#compare">${c.nav.compare}</a>
        <a class="opt" href="#faq">${c.nav.faq}</a>
        <a class="opt" href="#guides">${esc(c.guides.label)}</a>
        <a href="${repo}">GitHub</a>
      </nav>
${switcher.replace(/^/gm, '  ')}
    </div>
  </header>

  <main>
    <div class="hero">
      <img class="logo" src="${prefix}assets/icon.svg" alt="" width="88" height="88">
      <h1>${c.h1}</h1>
      <p class="lede">${c.lede}</p>
      <div class="cta">
        <a class="btn primary" href="${repo}/releases/latest">${c.download}</a>
        <a class="btn" href="${repo}">${c.source}</a>
      </div>
      <div class="dl-links">${directLinks}</div>
      <p class="meta">${c.meta}</p>
      <p class="dl-note">${c.dl.note}</p>
    </div>

    <div class="shot">
      <picture>
        <source srcset="${shotDark}" media="(prefers-color-scheme: dark)">
        <img src="${shotLight}" width="${shot.width}" height="${shot.height}" alt="${esc(c.shotAlt)}">
      </picture>
    </div>

    <section id="why">
      <h2>${c.why.h2}</h2>
      <p class="sub">${c.why.sub}</p>
      <div class="facts">
${c.why.cards.map(([b, s]) => `        <div class="fact"><b>${b}</b><span>${s}</span></div>`).join('\n')}
      </div>
    </section>

    <section id="start">
      <h2>${c.start.h2}</h2>
      <p class="sub">${c.start.sub}</p>
      <ol class="steps">
${c.start.steps.map(([b, s]) => `        <li><b>${b}</b><span>${s}</span></li>`).join('\n')}
      </ol>
    </section>

    <section id="compare">
      <h2>${c.compare.h2}</h2>
      <p class="sub">${c.compare.sub}</p>
      <div class="table">
        <table>
          <thead>
            <tr><th></th><th class="us">Plugcam</th>${headLinks(comparedApps).join('')}</tr>
          </thead>
          <tbody>
${c.compare.apps.map(r => row(r)).join('\n')}
          </tbody>
        </table>
      </div>
      <p class="note">${c.compare.note} <a href="${prefix}droidcam-alternative/" hreflang="en">${c.guides.alt} →</a></p>

      <h2 style="margin-top:40px">${c.compare.projectsH2}</h2>
      <p class="sub">${c.compare.projectsSub}</p>
      <div class="table">
        <table>
          <thead>
            <tr><th></th><th class="us">Plugcam</th>${projectHeads.join('')}</tr>
          </thead>
          <tbody>
${c.compare.projects.map(r => row(r)).join('\n')}
          </tbody>
        </table>
      </div>
    </section>

    <section id="faq">
      <h2>${c.faq.h2}</h2>
      <p class="sub">${c.faq.sub} <a href="${prefix}troubleshooting/" hreflang="en">${c.guides.trouble} →</a></p>
      <div class="faq">
${faq}
      </div>
    </section>

    <div class="final">
      <h2>${c.final}</h2>
      <div class="cta">
        <a class="btn primary" href="${repo}/releases/latest">${c.download}</a>
      </div>
      <div class="dl-links">${directLinks}</div>
    </div>
  </main>

  <footer>
    <div id="guides" class="footer-guides">${c.guides.label}: <a href="${prefix}windows/" hreflang="en">${c.guides.windows}</a> · <a href="${prefix}linux/" hreflang="en">${c.guides.linux}</a> · <a href="${micHref}" hreflang="${micHreflang}">${c.guides.mic}</a> · <a href="${prefix}droidcam-alternative/" hreflang="en">${c.guides.alt}</a> · <a href="${prefix}troubleshooting/" hreflang="en">${c.guides.trouble}</a>${c.guides.langNote ? ` <span class="lang-note">${c.guides.langNote}</span>` : ''}</div>
    <div class="footer-meta">
      <span>${c.footer.license}</span>
      <span>${c.footer.updated} · <a href="${repo}">GitHub</a> · <a href="${repo}/blob/main/SECURITY.md#code-signing-policy">${c.footer.codeSigning}</a></span>
    </div>
  </footer>
</div>
<script>
${closeMenuScript}
</script>
</body>
</html>
`;
}

function renderMicSwitcher(currentKey, depthPrefix, langLabel) {
  const cur = micGuideLocales.find(m => m.key === currentKey);
  const hrefTo = m => (m.key === currentKey ? './' : `${depthPrefix}${m.path}`);
  return [
    '    <details class="lang-switch">',
    `      <summary>${globe}<span class="sr-only">${esc(langLabel)}: </span><span>${cur.code}</span>${chevron}</summary>`,
    '      <ul class="lang-menu">',
    ...micGuideLocales.map(m => `        <li><a href="${hrefTo(m)}" hreflang="${m.hreflang}" lang="${m.hreflang}"${m.key === currentKey ? ' aria-current="page"' : ''}>${m.endonym}</a></li>`),
    '      </ul>',
    '    </details>',
  ].join('\n');
}

function renderGuide(g, enDl, release) {
  const url = `${origin}${g.slug}/`;
  const ogImage = `${origin}${screenshot('en', 'light')}`;
  const dl = releaseDownloads(release);
  const directLinks = renderDirectLinks(dl, enDl, g.downloads ?? allDownloadKeys);
  const isMicCluster = g.slug === 'android-microphone';
  const alternates = isMicCluster
    ? [
        ...micGuideLocales.map(m => `<link rel="alternate" hreflang="${m.hreflang}" href="${origin}${m.path}">`),
        `<link rel="alternate" hreflang="x-default" href="${origin}android-microphone/">`,
      ]
    : [];
  const ogAlternates = isMicCluster
    ? micGuideLocales.filter(m => m.key !== 'en').map(m => `<meta property="og:locale:alternate" content="${m.ogLocale}">`)
    : [];
  const switcher = isMicCluster ? `\n${renderMicSwitcher('en', '../', 'Language').replace(/^/gm, '  ')}` : '';

  const ldJson = jsonLd({
    '@context': 'https://schema.org',
    '@graph': [
      {
        '@type': 'TechArticle',
        headline: plainText(g.h1),
        description: g.description,
        inLanguage: 'en',
        image: ogImage,
        datePublished: g.published,
        dateModified: g.updated,
        url,
        author: { '@type': 'Person', name: 'Maxim Esipov' },
        publisher: { '@type': 'Person', name: 'Maxim Esipov' },
        about: { '@id': `${origin}#app` },
      },
      {
        '@type': 'BreadcrumbList',
        itemListElement: [
          { '@type': 'ListItem', position: 1, name: 'Plugcam', item: origin },
          { '@type': 'ListItem', position: 2, name: g.breadcrumb, item: url },
        ],
      },
      ...(g.faq?.length ? [{ '@type': 'FAQPage', inLanguage: 'en', mainEntity: faqEntities(g.faq) }] : []),
    ],
  });
  const sections = g.sections.map(s => `      <section id="${esc(s.id)}">\n        <h2>${s.h2}</h2>\n${fillDeep(s.html, dl)}\n      </section>`);
  if (g.faq?.length) {
    const items = g.faq.map(([q, a]) => `            <div>\n              <h3>${esc(q)}</h3>\n              <p>${esc(a)}</p>\n            </div>`).join('\n');
    sections.push(`      <section id="faq">\n        <h2>FAQ</h2>\n        <div class="faq">\n${items}\n        </div>\n      </section>`);
  }
  const guideLink = (slug, label) => `<a href="../${slug}/" hreflang="en"${slug === g.slug ? ' aria-current="page"' : ''}>${label}</a>`;

  return `<!doctype html>
<html lang="en">
<head>
<meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1">
<title>${esc(g.title)}</title>
<meta name="description" content="${esc(g.description)}">
<link rel="canonical" href="${url}">
${alternates.length ? `${alternates.join('\n')}\n` : ''}<link rel="icon" href="../assets/icon.svg" type="image/svg+xml">
<link rel="apple-touch-icon" href="../assets/icon-256.png">
<meta name="color-scheme" content="light dark">
<meta name="theme-color" content="#f7f7f8" media="(prefers-color-scheme: light)">
<meta name="theme-color" content="#131417" media="(prefers-color-scheme: dark)">
<meta property="og:type" content="article">
<meta property="og:title" content="${esc(g.ogTitle)}">
<meta property="og:description" content="${esc(g.description)}">
<meta property="og:url" content="${url}">
<meta property="og:image" content="${ogImage}">
<meta property="og:locale" content="en_US">
${ogAlternates.length ? `${ogAlternates.join('\n')}\n` : ''}<meta name="twitter:card" content="summary_large_image">
<script type="application/ld+json">
${ldJson}
</script>
<style>
${css}
</style>
</head>
<body>
<div class="wrap">
  <header class="top">
    <a class="brand" href="../"><img src="../assets/icon.svg" alt="" width="28" height="28">Plugcam</a>
    <div class="top-end">
      <nav>
        <a class="opt" href="../#compare">Compare</a>
        <a class="opt" href="../#faq">FAQ</a>
        <a class="opt" href="#guides">Guides</a>
        <a href="${repo}">GitHub</a>
      </nav>${switcher}
    </div>
  </header>

  <main>
    <nav class="breadcrumb" aria-label="Breadcrumb"><a href="../">Plugcam</a><span class="sep" aria-hidden="true">/</span><span aria-current="page">${esc(g.breadcrumb)}</span></nav>

    <div class="guide-head">
      <h1>${g.h1}</h1>
      <p class="lede">${g.lead}</p>
      <div class="cta">
        <a class="btn primary" href="${repo}/releases/latest">Download Plugcam</a>
        <a class="btn" href="../">Overview</a>
      </div>
      <div class="dl-links">${directLinks}</div>
    </div>

    <div class="guide-body">
${sections.join('\n')}
    </div>

    <div class="final">
      <h2>Try it with your phone</h2>
      <div class="cta">
        <a class="btn primary" href="${repo}/releases/latest">Download Plugcam</a>
      </div>
      <div class="dl-links">${directLinks}</div>
    </div>
  </main>

  <footer>
    <div id="guides" class="footer-guides">Guides: ${guideLink('windows', 'Windows setup')} · ${guideLink('linux', 'Linux setup')} · ${guideLink('android-microphone', 'Android microphone on PC')} · ${guideLink('droidcam-alternative', 'DroidCam & WO Mic alternative')} · ${guideLink('troubleshooting', 'Troubleshooting')}</div>
    <div class="footer-meta">
      <span>Plugcam is free software under <a href="${repo}/blob/main/LICENSE">Apache-2.0</a>, by Maxim Esipov.</span>
      <span>Updated ${englishDate(g.updated)} · <a href="${repo}">GitHub</a></span>
    </div>
  </footer>
</div>${isMicCluster ? `\n<script>\n${closeMenuScript}\n</script>` : ''}
</body>
</html>
`;
}

function renderLocalizedMicGuide(g, locDl, release) {
  const url = `${origin}${g.path}`;
  const homeUrl = `${origin}${g.slug}/`;
  const locMeta = locales.find(l => l.slug === g.slug);
  const ogImage = `${origin}${screenshot(locMeta?.shot ?? 'en', 'light')}`;
  const dl = releaseDownloads(release);
  const directLinks = renderDirectLinks(dl, locDl, g.downloads ?? ['winExe', 'linDeb', 'linRpm', 'linAppImage']);
  const alternates = [
    ...micGuideLocales.map(m => `<link rel="alternate" hreflang="${m.hreflang}" href="${origin}${m.path}">`),
    `<link rel="alternate" hreflang="x-default" href="${origin}android-microphone/">`,
  ];
  const ogAlternates = micGuideLocales.filter(m => m.key !== g.key).map(m => `<meta property="og:locale:alternate" content="${m.ogLocale}">`);
  const switcher = renderMicSwitcher(g.key, '../../', g.langLabel).replace(/^/gm, '  ');
  const formattedDate = formatDate(g.updated, g);
  const updatedLine = g.footerUpdated.replace('{date}', formattedDate);

  const ldJson = jsonLd({
    '@context': 'https://schema.org',
    '@graph': [
      {
        '@type': 'TechArticle',
        headline: plainText(g.h1),
        description: g.description,
        inLanguage: g.hreflang,
        image: ogImage,
        datePublished: g.published,
        dateModified: g.updated,
        url,
        author: { '@type': 'Person', name: 'Maxim Esipov' },
        publisher: { '@type': 'Person', name: 'Maxim Esipov' },
        about: { '@id': `${origin}#app` },
      },
      {
        '@type': 'BreadcrumbList',
        itemListElement: [
          { '@type': 'ListItem', position: 1, name: 'Plugcam', item: homeUrl },
          { '@type': 'ListItem', position: 2, name: g.breadcrumb, item: url },
        ],
      },
      ...(g.faq?.length ? [{ '@type': 'FAQPage', inLanguage: g.hreflang, mainEntity: faqEntities(g.faq) }] : []),
    ],
  });
  const sections = g.sections.map(s => `      <section id="${esc(s.id)}">\n        <h2>${s.h2}</h2>\n${fillDeep(s.html, dl)}\n      </section>`);
  if (g.faq?.length) {
    const items = g.faq.map(([q, a]) => `            <div>\n              <h3>${esc(q)}</h3>\n              <p>${esc(a)}</p>\n            </div>`).join('\n');
    sections.push(`      <section id="faq">\n        <h2>${esc(g.faqHeading)}</h2>\n        <div class="faq">\n${items}\n        </div>\n      </section>`);
  }

  return `<!doctype html>
<html lang="${g.hreflang}">
<head>
<meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1">
<title>${esc(g.title)}</title>
<meta name="description" content="${esc(g.description)}">
<link rel="canonical" href="${url}">
${alternates.join('\n')}
<link rel="icon" href="../../assets/icon.svg" type="image/svg+xml">
<link rel="apple-touch-icon" href="../../assets/icon-256.png">
<meta name="color-scheme" content="light dark">
<meta name="theme-color" content="#f7f7f8" media="(prefers-color-scheme: light)">
<meta name="theme-color" content="#131417" media="(prefers-color-scheme: dark)">
<meta property="og:type" content="article">
<meta property="og:title" content="${esc(g.ogTitle)}">
<meta property="og:description" content="${esc(g.description)}">
<meta property="og:url" content="${url}">
<meta property="og:image" content="${ogImage}">
<meta property="og:locale" content="${g.ogLocale}">
${ogAlternates.join('\n')}
<meta name="twitter:card" content="summary_large_image">
<script type="application/ld+json">
${ldJson}
</script>
<style>
${css}
</style>
</head>
<body>
<div class="wrap">
  <header class="top">
    <a class="brand" href="../"><img src="../../assets/icon.svg" alt="" width="28" height="28">Plugcam</a>
    <div class="top-end">
      <nav>
        <a class="opt" href="../#compare">${esc(g.nav.compare)}</a>
        <a class="opt" href="../#faq">${esc(g.nav.faq)}</a>
        <a class="opt" href="#guides">${esc(g.guidesLabel)}</a>
        <a href="${repo}">GitHub</a>
      </nav>
${switcher}
    </div>
  </header>

  <main>
    <nav class="breadcrumb" aria-label="Breadcrumb"><a href="../">Plugcam</a><span class="sep" aria-hidden="true">/</span><span aria-current="page">${esc(g.breadcrumb)}</span></nav>

    <div class="guide-head">
      <h1>${g.h1}</h1>
      <p class="lede">${g.lead}</p>
      <div class="cta">
        <a class="btn primary" href="${repo}/releases/latest">${esc(g.download)}</a>
        <a class="btn" href="../">${esc(g.overview)}</a>
      </div>
      <div class="dl-links">${directLinks}</div>
    </div>

    <div class="guide-body">
${sections.join('\n')}
    </div>

    <div class="final">
      <h2>${esc(g.final)}</h2>
      <div class="cta">
        <a class="btn primary" href="${repo}/releases/latest">${esc(g.download)}</a>
      </div>
      <div class="dl-links">${directLinks}</div>
    </div>
  </main>

  <footer>
    <div id="guides" class="footer-guides">${esc(g.guidesLabel)}: <a href="../../windows/" hreflang="en">${esc(g.guideLinks.windows)}</a> · <a href="../../linux/" hreflang="en">${esc(g.guideLinks.linux)}</a> · <a href="./" hreflang="${g.hreflang}" aria-current="page">${esc(g.guideLinks.mic)}</a> · <a href="../../droidcam-alternative/" hreflang="en">${esc(g.guideLinks.alt)}</a> · <a href="../../troubleshooting/" hreflang="en">${esc(g.guideLinks.trouble)}</a>${g.langNote ? ` <span class="lang-note">${esc(g.langNote)}</span>` : ''}</div>
    <div class="footer-meta">
      <span>${g.footerLicense}</span>
      <span>${updatedLine} · <a href="${repo}">GitHub</a></span>
    </div>
  </footer>
</div>
<script>
${closeMenuScript}
</script>
</body>
</html>
`;
}

function renderSitemap(release) {
  const homeMesh = [
    ...locales.map(l => `    <xhtml:link rel="alternate" hreflang="${l.hreflang}" href="${pageUrl(l)}"/>`),
    `    <xhtml:link rel="alternate" hreflang="x-default" href="${origin}"/>`,
  ].join('\n');
  const micMesh = [
    ...micGuideLocales.map(m => `    <xhtml:link rel="alternate" hreflang="${m.hreflang}" href="${origin}${m.path}"/>`),
    `    <xhtml:link rel="alternate" hreflang="x-default" href="${origin}android-microphone/"/>`,
  ].join('\n');
  const urls = locales.map(l => `  <url>\n    <loc>${pageUrl(l)}</loc>\n    <lastmod>${release.updated}</lastmod>\n${homeMesh}\n  </url>`);
  const guideUrls = guides.map(g => (g.slug === 'android-microphone'
    ? `  <url>\n    <loc>${origin}${g.slug}/</loc>\n    <lastmod>${g.updated}</lastmod>\n${micMesh}\n  </url>`
    : `  <url>\n    <loc>${origin}${g.slug}/</loc>\n    <lastmod>${g.updated}</lastmod>\n  </url>`));
  const localMicUrls = localizedMicGuides.map(g => `  <url>\n    <loc>${origin}${g.path}</loc>\n    <lastmod>${g.updated}</lastmod>\n${micMesh}\n  </url>`);
  return `<?xml version="1.0" encoding="UTF-8"?>\n<urlset xmlns="http://www.sitemaps.org/schemas/sitemap/0.9" xmlns:xhtml="http://www.w3.org/1999/xhtml">\n${[...urls, ...guideUrls, ...localMicUrls].join('\n')}\n</urlset>\n`;
}

/** Returns Map<path relative to docs/, file text> for everything this script owns. */
export async function buildSite({ release = committedRelease } = {}) {
  const files = new Map();
  const dlLabelsBySlug = new Map();
  for (const loc of locales) {
    const content = await loadContent(loc, release);
    dlLabelsBySlug.set(loc.slug, content.dl);
    files.set(loc.slug ? `${loc.slug}/index.html` : 'index.html', renderPage(loc, content, release));
  }
  const enDl = dlLabelsBySlug.get('');
  for (const g of guides) files.set(`${g.slug}/index.html`, renderGuide(g, enDl, release));
  for (const g of localizedMicGuides) files.set(`${g.path}index.html`, renderLocalizedMicGuide(g, dlLabelsBySlug.get(g.slug), release));
  files.set('sitemap.xml', renderSitemap(release));
  files.set('llms.txt', llmsTxt({ release, locales, origin, pageUrl, guides, localizedGuides: localizedMicGuides }));
  return files;
}

/** Compares the generated files with `docsDir` and, unless `check` is set, writes those that differ. */
export async function syncSite({ docsDir: targetDocsDir = docsDir, check = false, release = committedRelease } = {}) {
  const files = await buildSite({ release });
  const drift = [], wrote = [];
  for (const [rel, text] of files) {
    const path = join(targetDocsDir, rel);
    const current = existsSync(path) ? readText(path) : null;
    if (current === text) continue;
    if (check) {
      drift.push(rel);
    } else {
      mkdirSync(dirname(path), { recursive: true });
      writeFileSync(path, text);
      wrote.push(rel);
    }
  }
  return { files, drift, wrote };
}

async function main() {
  const check = process.argv.includes('--check');
  const { files, drift, wrote } = await syncSite({ check });
  for (const rel of wrote) console.log(`wrote docs/${rel}`);
  if (drift.length) {
    console.error(`site drift: ${drift.map(f => `docs/${f}`).join(', ')}\nrun: node scripts/build-site.mjs`);
    process.exitCode = 1;
  } else if (check) {
    console.log(`build-site --check pass (${files.size} files)`);
  }
}

if (import.meta.url === pathToFileURL(process.argv[1]).href) await main();
