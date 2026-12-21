import assert from 'node:assert/strict';
import { spawnSync } from 'node:child_process';
import { cpSync, existsSync, mkdirSync, mkdtempSync, readFileSync, readdirSync, rmSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { dirname, join, posix } from 'node:path';
import { describe, it } from 'node:test';
import { fileURLToPath } from 'node:url';
import { guides } from './site-locales/guides.mjs';
import { localizedMicGuides } from './site-locales/mic-guides.mjs';
import { comparedProjects, locales, origin, release, repo } from './site-locales/shared.mjs';

const here = dirname(fileURLToPath(import.meta.url));
const docs = join(here, '..', 'docs');
const builder = join(here, 'build-site.mjs');
const pageFile = loc => join(docs, loc.slug, 'index.html');
const pageUrl = loc => origin + (loc.slug ? `${loc.slug}/` : '');
const readText = path => readFileSync(path, 'utf8').replace(/\r\n/g, '\n');
const read = loc => readText(pageFile(loc));
const guideFile = g => join(docs, g.slug, 'index.html');
const readGuide = g => readText(guideFile(g));
const localMicFile = g => join(docs, g.path, 'index.html');
const readLocalMic = g => readText(localMicFile(g));
const localizedMicSlugs = new Set(localizedMicGuides.map(g => g.slug));
const micCluster = [
  { hreflang: 'en', url: `${origin}android-microphone/`, ogLocale: 'en_US' },
  ...localizedMicGuides.map(g => ({ hreflang: g.hreflang, url: `${origin}${g.path}`, ogLocale: g.ogLocale })),
];
const jsonLdBlocks = html => [...html.matchAll(/<script type="application\/ld\+json">\s*([\s\S]*?)\s*<\/script>/gu)].map(m => m[1]);
const plainText = html => html
  .replace(/<[^>]*>/gu, '')
  .replace(/&(?:#(\d+)|#x([\da-f]+)|(\w+));/giu, (m, dec, hex, name) => {
    if (dec) return String.fromCodePoint(Number(dec));
    if (hex) return String.fromCodePoint(parseInt(hex, 16));
    return { amp: '&', lt: '<', gt: '>', quot: '"', apos: "'", nbsp: ' ' }[name.toLowerCase()] ?? m;
  })
  .replace(/\s+/gu, ' ')
  .trim();
/** The visible FAQ blocks of a page as [question, answer] pairs in plain text. */
const visibleFaq = html => [.../<div class="faq">([\s\S]*?)<\/section>/u.exec(html)[1].matchAll(/<h3>([\s\S]*?)<\/h3>\s*<p>([\s\S]*?)<\/p>/gu)].map(m => [plainText(m[1]), plainText(m[2])]);
const attrs = tag => Object.fromEntries([...tag.matchAll(/([\w:-]+)="([^"]*)"/g)].map(m => [m[1], m[2]]));
const tags = (html, name) => [...html.matchAll(new RegExp(`<${name}\\b[^>]*>`, 'g'))].map(m => attrs(m[0]));
const downloadFile = (key, v) => ({
  winExe: `Plugcam_${v}_x64-setup.exe`,
  winZip: `Plugcam_${v}_x64-portable.zip`,
  linDeb: `Plugcam_${v}_amd64.deb`,
  linRpm: `Plugcam-${v}-1.x86_64.rpm`,
  linAppImage: `Plugcam_${v}_amd64.AppImage`,
}[key]);
const defaultGuideDownloads = ['winExe', 'linDeb', 'linRpm', 'linAppImage'];

describe('site generator', () => {
  it('--check passes on the committed files', () => {
    const result = spawnSync(process.execPath, [builder, '--check'], { encoding: 'utf8' });
    assert.equal(result.status, 0, result.stderr);
    assert.match(result.stdout, /build-site --check pass/u);
  });

  it('declares the eleven expected locales', () => {
    assert.deepEqual(locales.map(l => [l.hreflang, l.slug, l.shot, l.ogLocale, l.endonym, l.code]), [
      ['en', '', 'en', 'en_US', 'English', 'EN'],
      ['ru', 'ru', 'ru', 'ru_RU', 'Русский', 'RU'],
      ['de', 'de', 'de', 'de_DE', 'Deutsch', 'DE'],
      ['es', 'es', 'es', 'es_ES', 'Español', 'ES'],
      ['fr', 'fr', 'fr', 'fr_FR', 'Français', 'FR'],
      ['pt-BR', 'pt-br', 'pt-BR', 'pt_BR', 'Português', 'PT'],
      ['ja', 'ja', 'ja', 'ja_JP', '日本語', 'JA'],
      ['zh-Hans', 'zh-cn', 'zh-CN', 'zh_CN', '简体中文', 'ZH'],
      ['id', 'id', 'en', 'id_ID', 'Bahasa Indonesia', 'ID'],
      ['tr', 'tr', 'en', 'tr_TR', 'Türkçe', 'TR'],
      ['pl', 'pl', 'en', 'pl_PL', 'Polski', 'PL'],
    ]);
  });

  it('pages without localized screenshots point at the English ones with a localized alt', () => {
    const english = /<img src="([^"]*screenshots\/[^"]*)"[^>]*alt="([^"]*)"/u.exec(read(locales[0]))[2];
    for (const loc of locales.filter(l => ['id', 'tr', 'pl'].includes(l.key))) {
      const html = read(loc);
      assert.match(html, /<source srcset="\.\.\/screenshots\/main-dark-en\.png"/u);
      const [, src, alt] = /<img src="([^"]*screenshots\/[^"]*)"[^>]*alt="([^"]*)"/u.exec(html);
      assert.equal(src, '../screenshots/main-light-en.png');
      assert.notEqual(alt, english);
      assert.ok(existsSync(join(docs, 'screenshots/main-light-en.png')) && existsSync(join(docs, 'screenshots/main-dark-en.png')));
    }
  });
});

describe('per-page SEO', () => {
  for (const loc of locales) {
    it(`${loc.hreflang}: lang, canonical, full hreflang mesh, direct downloads and Open Graph`, () => {
      const html = read(loc);
      assert.match(html, new RegExp(`<html lang="${loc.hreflang}">`, 'u'));

      const links = tags(html, 'link');
      const canonical = links.filter(l => l.rel === 'canonical');
      assert.deepEqual(canonical.map(l => l.href), [pageUrl(loc)], 'self-referencing canonical');

      const alternates = Object.fromEntries(links.filter(l => l.rel === 'alternate').map(l => [l.hreflang, l.href]));
      const expected = Object.fromEntries([...locales.map(l => [l.hreflang, pageUrl(l)]), ['x-default', origin]]);
      assert.deepEqual(alternates, expected);
      assert.equal(links.filter(l => l.rel === 'alternate').length, locales.length + 1);

      // Primary CTA stays platform-neutral (/releases/latest); direct package links sit in .dl-links
      const primaryBtns = [...html.matchAll(/<a class="btn primary" href="([^"]+)">/gu)].map(m => m[1]);
      assert.ok(primaryBtns.length === 2 && primaryBtns.every(h => h === `${repo}/releases/latest`), `${loc.hreflang} primary CTA must point to releases/latest`);
      const v = release.version;
      for (const file of [
        `Plugcam_${v}_x64-setup.exe`,
        `Plugcam_${v}_x64-portable.zip`,
        `Plugcam_${v}_amd64.deb`,
        `Plugcam-${v}-1.x86_64.rpm`,
        `Plugcam_${v}_amd64.AppImage`,
      ]) {
        assert.ok(html.includes(`${repo}/releases/download/v${v}/${file}`), `${loc.hreflang} missing ${file}`);
      }
      // SmartScreen note must link SECURITY.md before mentioning SmartScreen bypass
      const dlNote = /<p class="dl-note">([\s\S]*?)<\/p>/u.exec(html)?.[1] ?? '';
      assert.ok(dlNote.includes('SECURITY.md') && dlNote.includes('SmartScreen'), `${loc.hreflang} dl-note`);
      assert.ok(dlNote.indexOf('SECURITY.md') < dlNote.indexOf('SmartScreen'), `${loc.hreflang} verify before SmartScreen`);

      const meta = tags(html, 'meta');
      const og = key => meta.filter(m => m.property === key).map(m => m.content);
      assert.deepEqual(og('og:url'), [pageUrl(loc)]);
      assert.deepEqual(og('og:locale'), [loc.ogLocale]);
      assert.deepEqual(og('og:image'), [`${origin}screenshots/main-light-${loc.shot}.png`]);
      assert.ok(og('og:title')[0] && og('og:description')[0]);
      assert.ok(meta.some(m => m.name === 'description' && m.content.length > 80));
      assert.match(html, /<title>[^<]{10,}<\/title>/u);
    });
  }

  it('titles, descriptions and h1 differ between locales', () => {
    const titles = locales.map(l => /<title>([^<]*)<\/title>/u.exec(read(l))[1]);
    const h1s = locales.map(l => /<h1>([^<]*)<\/h1>/u.exec(read(l))[1]);
    assert.equal(new Set(titles).size, locales.length);
    assert.equal(new Set(h1s).size, locales.length);
  });

  it('only the root page carries google-site-verification', () => {
    const verification = '<meta name="google-site-verification" content="JsM0jPOwlgjejLhl3chcfUR6Yp575hIL9GSVrpSKo5g">';
    assert.ok(read(locales[0]).includes(verification));
    for (const loc of locales.slice(1)) assert.ok(!read(loc).includes('google-site-verification'), loc.hreflang);
  });
});

describe('JSON-LD', () => {
  const appId = `${origin}#app`;
  for (const loc of locales) {
    it(`${loc.hreflang}: valid SoftwareApplication, SoftwareSourceCode and FAQPage graph`, () => {
      const html = read(loc);
      const blocks = jsonLdBlocks(html);
      assert.equal(blocks.length, 1);
      assert.ok(!blocks[0].includes('<'), 'no raw < inside JSON-LD');
      const ld = JSON.parse(blocks[0]);
      assert.equal(ld['@context'], 'https://schema.org');
      assert.deepEqual(ld['@graph'].map(n => n['@type']), ['SoftwareApplication', 'SoftwareSourceCode', 'FAQPage']);
      const [app, source, faq] = ld['@graph'];

      assert.equal(app['@id'], appId);
      assert.equal(app.url, pageUrl(loc));
      assert.equal(app.inLanguage, loc.hreflang);
      assert.equal(app.softwareVersion, release.version);
      assert.equal(app.releaseNotes, `${repo}/releases/tag/v${release.version}`);
      assert.ok(app.softwareRequirements.includes('Android 12+') && app.softwareRequirements.includes('Linux'));
      assert.ok(Array.isArray(app.featureList) && app.featureList.length > 0 && app.featureList.every(f => f && !/[<>]/u.test(f)));
      assert.equal(app.fileSize, `${release.windowsInstallerMB} MB`);
      assert.equal(app.screenshot, `${origin}screenshots/main-light-${loc.shot}.png`);
      assert.ok(app.description.length > 40);
      assert.ok(!('codeRepository' in app), 'codeRepository belongs to SoftwareSourceCode');
      assert.ok(!('aggregateRating' in app), 'no invented rating');

      assert.equal(source.codeRepository, repo);
      assert.equal(source.targetProduct['@id'], appId);

      assert.equal(faq.inLanguage, loc.hreflang);
      assert.equal(faq.mainEntity.length, 11);
      const visible = visibleFaq(html);
      assert.equal(visible.length, faq.mainEntity.length);
      for (const [i, entity] of faq.mainEntity.entries()) {
        assert.equal(entity['@type'], 'Question');
        assert.equal(entity.acceptedAnswer['@type'], 'Answer');
        assert.deepEqual([entity.name, entity.acceptedAnswer.text], visible[i]);
        assert.ok(!/[<>]/u.test(entity.name + entity.acceptedAnswer.text), 'no HTML tags in FAQ JSON-LD');
      }
    });
  }
});

describe('guide pages', () => {
  const expectedMicAlternates = Object.fromEntries([
    ...micCluster.map(m => [m.hreflang, m.url]),
    ['x-default', `${origin}android-microphone/`],
  ]);

  for (const g of guides) {
    const isMic = g.slug === 'android-microphone';
    it(`${g.slug}: English page with self canonical, ${isMic ? '6-locale mic hreflang mesh' : 'no hreflang mesh'}, no site verification`, () => {
      assert.ok(existsSync(guideFile(g)));
      const html = readGuide(g);
      assert.match(html, /<html lang="en">/u);
      const links = tags(html, 'link');
      assert.deepEqual(links.filter(l => l.rel === 'canonical').map(l => l.href), [`${origin}${g.slug}/`]);
      if (isMic) {
        const alternates = Object.fromEntries(links.filter(l => l.rel === 'alternate').map(l => [l.hreflang, l.href]));
        assert.deepEqual(alternates, expectedMicAlternates);
        assert.equal(links.filter(l => l.rel === 'alternate').length, micCluster.length + 1);
        assert.doesNotMatch(html, /google-site-verification/u);
      } else {
        assert.equal(links.filter(l => l.rel === 'alternate').length, 0);
        assert.doesNotMatch(html.replace(/<style[\s\S]*?<\/style>/u, ''), /hreflang="x-default"|google-site-verification|og:locale:alternate|lang-switch/u);
        assert.doesNotMatch(html.replace(/<script type="application\/ld\+json">[\s\S]*?<\/script>/u, ''), /<script/u, 'no JavaScript on EN-only guides');
      }
      const meta = tags(html, 'meta');
      const og = key => meta.filter(m => m.property === key).map(m => m.content);
      assert.deepEqual(og('og:type'), ['article']);
      assert.deepEqual(og('og:url'), [`${origin}${g.slug}/`]);
      assert.deepEqual(og('og:image'), [`${origin}screenshots/main-light-en.png`]);
      assert.deepEqual(og('og:locale'), ['en_US']);
      assert.ok(meta.some(m => m.name === 'twitter:card' && m.content === 'summary_large_image'));
      assert.ok(meta.some(m => m.name === 'description' && m.content.length > 80));
      assert.equal(html.match(/<h1>/gu).length, 1);
      assert.match(html, /<nav class="breadcrumb" aria-label="Breadcrumb">/u);
    });

    it(`${g.slug}: TechArticle, BreadcrumbList and FAQPage JSON-LD`, () => {
      const html = readGuide(g);
      const blocks = jsonLdBlocks(html);
      assert.equal(blocks.length, 1);
      assert.ok(!blocks[0].includes('<'), 'no raw < inside JSON-LD');
      const ld = JSON.parse(blocks[0]);
      assert.equal(ld['@context'], 'https://schema.org');
      assert.equal(ld['@graph'].length, 3);
      const [article, crumbs, faq] = ld['@graph'];
      assert.equal(article['@type'], 'TechArticle');
      assert.equal(article.headline, plainText(g.h1));
      assert.equal(article.inLanguage, 'en');
      assert.equal(article.image, `${origin}screenshots/main-light-en.png`);
      assert.equal(article.datePublished, g.published);
      assert.equal(article.dateModified, g.updated);
      assert.equal(article.url, `${origin}${g.slug}/`);
      assert.match(html, /<title>[^<]*Plugcam[^<]*<\/title>/u, `${g.slug} title includes Plugcam`);
      assert.equal(article.about['@id'], `${origin}#app`);
      assert.equal(article.author.name, 'Maxim Esipov');
      assert.equal(crumbs['@type'], 'BreadcrumbList');
      assert.deepEqual(crumbs.itemListElement.map(i => [i.position, i.name, i.item]), [
        [1, 'Plugcam', origin],
        [2, g.breadcrumb, `${origin}${g.slug}/`],
      ]);
      assert.equal(faq['@type'], 'FAQPage');
      const visible = visibleFaq(html);
      assert.equal(visible.length, g.faq.length);
      assert.equal(faq.mainEntity.length, g.faq.length);
      for (const [i, entity] of faq.mainEntity.entries()) {
        assert.deepEqual([entity.name, entity.acceptedAnswer.text], visible[i]);
      }
    });

    it(`${g.slug}: links SECURITY.md next to the download`, () => {
      const html = readGuide(g);
      assert.ok(html.includes('href="https://github.com/Qwinty/plugcam/blob/main/SECURITY.md"'));
      if (g.slug === 'troubleshooting' || g.slug === 'windows') {
        assert.doesNotMatch(html, /disable Secure Boot/iu, 'must not advise disabling Secure Boot');
        const ssIdx = html.indexOf('Windows SmartScreen');
        const secIdx = html.indexOf('SECURITY.md', ssIdx);
        const runIdx = html.indexOf('Run anyway', ssIdx);
        assert.ok(secIdx > ssIdx && runIdx > secIdx, 'verify SHA256SUMS before Run anyway');
      }
    });

    it(`${g.slug}: resolves direct package links via shared release and links to all other guides`, () => {
      const html = readGuide(g);
      const v = release.version;
      const primaryBtns = [...html.matchAll(/<a class="btn primary" href="([^"]+)">/gu)].map(m => m[1]);
      assert.ok(primaryBtns.length === 2 && primaryBtns.every(h => h === `${repo}/releases/latest`), `${g.slug} primary CTA must point to releases/latest`);
      const dlBlocks = [...html.matchAll(/<div class="dl-links">([\s\S]*?)<\/div>/gu)].map(m => m[1]);
      assert.equal(dlBlocks.length, 2, `${g.slug} should render .dl-links in header and final CTA`);
      for (const block of dlBlocks) {
        for (const key of g.downloads ?? defaultGuideDownloads) {
          assert.ok(block.includes(`${repo}/releases/download/v${v}/${downloadFile(key, v)}`), `${g.slug} missing ${key}`);
        }
        assert.ok(block.includes(`${repo}/releases/tag/v${v}`), `${g.slug} missing all releases link`);
      }
      for (const other of guides) {
        if (other === g) {
          assert.ok(html.includes(`<a href="../${g.slug}/" hreflang="en" aria-current="page">`));
        } else {
          assert.ok(html.includes(`<a href="../${other.slug}/" hreflang="en">`));
        }
      }
    });
  }

  it('guide source modules hold no hardcoded release version or package sizes', () => {
    for (const file of ['guides.mjs', 'mic-guides.mjs']) {
      const src = readText(join(here, 'site-locales', file));
      assert.ok(!src.includes(release.version), `${file} must not hardcode release version`);
      for (const mb of [release.windowsInstallerMB, release.portableZipMB, release.debMB, release.rpmMB, release.appImageMB]) {
        assert.ok(!src.includes(`${mb} MB`), `${file} must not hardcode ${mb} MB`);
      }
    }
  });

  for (const g of localizedMicGuides) {
    it(`${g.path}: localized Android microphone guide with 6-locale hreflang cluster, direct downloads and JSON-LD`, () => {
      assert.ok(existsSync(localMicFile(g)));
      const html = readLocalMic(g);
      const v = release.version;
      assert.match(html, new RegExp(`<html lang="${g.hreflang}">`, 'u'));
      const links = tags(html, 'link');
      assert.deepEqual(links.filter(l => l.rel === 'canonical').map(l => l.href), [`${origin}${g.path}`]);
      const alternates = Object.fromEntries(links.filter(l => l.rel === 'alternate').map(l => [l.hreflang, l.href]));
      assert.deepEqual(alternates, expectedMicAlternates);
      assert.equal(links.filter(l => l.rel === 'alternate').length, micCluster.length + 1);
      assert.ok(html.includes('href="https://github.com/Qwinty/plugcam/blob/main/SECURITY.md"'));
      const primaryBtns = [...html.matchAll(/<a class="btn primary" href="([^"]+)">/gu)].map(m => m[1]);
      assert.ok(primaryBtns.length === 2 && primaryBtns.every(h => h === `${repo}/releases/latest`), `${g.path} primary CTA must point to releases/latest`);
      const dlBlocks = [...html.matchAll(/<div class="dl-links">([\s\S]*?)<\/div>/gu)].map(m => m[1]);
      assert.equal(dlBlocks.length, 2, `${g.path} should render .dl-links in header and final CTA`);
      for (const block of dlBlocks) {
        for (const key of g.downloads ?? defaultGuideDownloads) {
          assert.ok(block.includes(`${repo}/releases/download/v${v}/${downloadFile(key, v)}`), `${g.path} missing ${key}`);
        }
        assert.ok(block.includes(`${repo}/releases/tag/v${v}`), `${g.path} missing all releases link`);
      }

      const blocks = jsonLdBlocks(html);
      assert.equal(blocks.length, 1);
      const ld = JSON.parse(blocks[0]);
      const [article, crumbs, faq] = ld['@graph'];
      assert.equal(article['@type'], 'TechArticle');
      assert.equal(article.inLanguage, g.hreflang);
      const locMeta = locales.find(l => l.slug === g.slug);
      assert.equal(article.image, `${origin}screenshots/main-light-${locMeta?.shot ?? 'en'}.png`);
      assert.equal(article.datePublished, g.published);
      assert.equal(article.dateModified, g.updated);
      assert.equal(article.url, `${origin}${g.path}`);
      assert.ok(html.includes(`<span class="lang-note">${g.langNote}</span>`), `${g.path} footer shows langNote`);
      const mainBody = /<main>([\s\S]*?)<\/main>/u.exec(html)?.[1] ?? '';
      assert.ok(mainBody.includes('href="../../windows/"'), `${g.path} <main> links to windows guide`);
      assert.ok(mainBody.includes('href="../../linux/"'), `${g.path} <main> links to linux guide`);
      assert.ok(mainBody.includes('href="../../droidcam-alternative/#mic-apps"'), `${g.path} <main> links to mic comparison`);
      assert.ok(mainBody.includes('href="../../troubleshooting/#no-audio-discord"'), `${g.path} <main> links to troubleshooting`);
      assert.deepEqual(crumbs.itemListElement.map(i => [i.position, i.item]), [
        [1, `${origin}${g.slug}/`],
        [2, `${origin}${g.path}`],
      ]);
      assert.equal(faq.inLanguage, g.hreflang);
      const visible = visibleFaq(html);
      assert.equal(visible.length, g.faq.length);
      assert.equal(faq.mainEntity.length, g.faq.length);
    });
  }

  it('every homepage links to all five guides inside <main> and in the footer (localized mic guide where available)', () => {
    for (const loc of locales) {
      const prefix = loc.slug ? '../' : '';
      const html = read(loc);
      const mainBody = /<main>([\s\S]*?)<\/main>/u.exec(html)?.[1] ?? '';
      const whySec = /<section id="why">([\s\S]*?)<\/section>/u.exec(html)?.[1] ?? '';
      const startSec = /<section id="start">([\s\S]*?)<\/section>/u.exec(html)?.[1] ?? '';
      const hasLocalMic = localizedMicSlugs.has(loc.slug);
      const expectedMicHref = hasLocalMic ? 'android-microphone/' : `${prefix}android-microphone/`;
      assert.ok(html.includes(`<a href="${prefix}windows/" hreflang="en">`), `${loc.hreflang} -> windows`);
      assert.ok(html.includes(`<a href="${prefix}linux/" hreflang="en">`), `${loc.hreflang} -> linux`);
      assert.ok(html.includes(`<a href="${prefix}droidcam-alternative/" hreflang="en">`), `${loc.hreflang} -> droidcam-alternative`);
      assert.ok(html.includes(`<a href="${prefix}troubleshooting/" hreflang="en">`), `${loc.hreflang} -> troubleshooting`);
      assert.ok(mainBody.includes(`href="${prefix}windows/"`), `${loc.hreflang} <main> -> windows`);
      assert.ok(mainBody.includes(`href="${prefix}linux/"`), `${loc.hreflang} <main> -> linux`);
      assert.ok(mainBody.includes(`href="${prefix}droidcam-alternative/"`), `${loc.hreflang} <main> -> droidcam-alternative`);
      assert.ok(mainBody.includes(`href="${prefix}troubleshooting/"`), `${loc.hreflang} <main> -> troubleshooting`);
      assert.ok(whySec.includes(`href="${expectedMicHref}"`), `${loc.hreflang} #why -> mic guide`);
      assert.ok(startSec.includes(`href="${expectedMicHref}"`), `${loc.hreflang} #start -> mic guide`);
      if (hasLocalMic) {
        assert.ok(html.includes(`<a href="android-microphone/" hreflang="${loc.hreflang}">`), `${loc.hreflang} -> localized mic`);
        assert.ok(mainBody.includes('href="android-microphone/"'), `${loc.hreflang} <main> -> localized mic`);
      } else {
        assert.ok(html.includes(`<a href="${prefix}android-microphone/" hreflang="en">`), `${loc.hreflang} -> en mic`);
        assert.ok(mainBody.includes(`href="${prefix}android-microphone/"`), `${loc.hreflang} <main> -> en mic`);
      }
    }
  });

  it('EN guides cross-link inside <main>', () => {
    const mainOf = slug => /<main>([\s\S]*?)<\/main>/u.exec(readGuide(guides.find(g => g.slug === slug)))?.[1] ?? '';
    assert.ok(mainOf('windows').includes('href="../#start"'));
    assert.ok(mainOf('windows').includes('href="../android-microphone/"'));
    assert.ok(mainOf('windows').includes('href="../linux/"'));
    assert.ok(mainOf('windows').includes('href="../droidcam-alternative/"'));
    assert.ok(mainOf('windows').includes('href="../troubleshooting/"'));
    assert.ok(mainOf('android-microphone').includes('href="../windows/"'));
    assert.ok(mainOf('android-microphone').includes('href="../linux/"'));
    assert.ok(mainOf('android-microphone').includes('href="../droidcam-alternative/#mic-apps"'));
    assert.ok(mainOf('android-microphone').includes('href="../troubleshooting/#no-audio-discord"'));
    assert.ok(mainOf('linux').includes('href="../#start"'));
    assert.ok(mainOf('linux').includes('href="../windows/"'));
    assert.ok(mainOf('linux').includes('href="../android-microphone/"'));
    assert.ok(mainOf('linux').includes('href="../troubleshooting/#linux-secure-boot"'));
    assert.ok(mainOf('droidcam-alternative').includes('href="../windows/"'));
    assert.ok(mainOf('droidcam-alternative').includes('href="../android-microphone/"'));
    assert.ok(mainOf('droidcam-alternative').includes('href="../linux/"'));
    assert.ok(mainOf('droidcam-alternative').includes('href="../troubleshooting/"'));
    assert.ok(mainOf('troubleshooting').includes('href="../windows/#windows-11-camera"'));
    assert.ok(mainOf('troubleshooting').includes('href="../android-microphone/"'));
    assert.ok(mainOf('troubleshooting').includes('href="../linux/"'));
  });
});

describe('local assets', () => {
  const pages = [
    ...locales.map(loc => ({ name: loc.hreflang, source: read(loc), base: loc.slug ? `/${loc.slug}/` : '/' })),
    ...guides.map(g => ({ name: g.slug, source: readGuide(g), base: `/${g.slug}/`, minLinks: 8 })),
    ...localizedMicGuides.map(g => ({ name: g.path, source: readLocalMic(g), base: `/${g.path}`, minLinks: 10 })),
  ];
  for (const { name, source, base, minLinks = 12 } of pages) {
    it(`${name}: every local href, src and srcset resolves under docs/`, () => {
      const html = source.replace(/<script[\s\S]*?<\/script>/gu, '').replace(/<style[\s\S]*?<\/style>/gu, '');
      const refs = [];
      for (const m of html.matchAll(/\b(?:href|src|srcset)="([^"]*)"/gu)) refs.push(m[1]);
      let checked = 0;
      for (const ref of refs) {
        if (/^(?:[a-z][a-z0-9+.-]*:|#|\/\/)/iu.test(ref)) continue;
        const path = ref.split('#')[0];
        if (!path) continue;
        const resolved = posix.normalize(posix.join(base, path));
        const file = join(docs, resolved);
        assert.ok(existsSync(file) || (resolved.endsWith('/') && existsSync(join(file, 'index.html'))), `${ref} -> ${resolved}`);
        checked += 1;
      }
      assert.ok(checked >= minLinks, `expected at least ${minLinks} local links, checked ${checked}`);
    });
  }
});

describe('language switcher', () => {
  for (const loc of locales) {
    it(`${loc.hreflang}: crawlable links to all locales, no JS redirect`, () => {
      const html = read(loc);
      const menu = /<details class="lang-switch">([\s\S]*?)<\/details>/u.exec(html);
      assert.ok(menu, 'details.lang-switch in the header');
      assert.ok(/<header class="top">[\s\S]*<details class="lang-switch">/u.test(html));

      const anchors = [...menu[1].matchAll(/<a\b[^>]*>([^<]*)<\/a>/gu)].map(m => ({ ...attrs(m[0]), text: m[1] }));
      assert.equal(anchors.length, locales.length);
      const base = loc.slug ? `/${loc.slug}/` : '/';
      for (const [i, target] of locales.entries()) {
        const a = anchors[i];
        assert.equal(a.hreflang, target.hreflang);
        assert.equal(a.lang, target.hreflang);
        assert.equal(a.text, target.endonym);
        const resolved = posix.normalize(posix.join(base, a.href));
        assert.equal(resolved === '/' ? '/' : resolved, target.slug ? `/${target.slug}/` : '/');
        assert.equal(a['aria-current'], target === loc ? 'page' : undefined);
      }

      const scripts = [...html.matchAll(/<script(?![^>]*ld\+json)[^>]*>([\s\S]*?)<\/script>/gu)].map(m => m[1]).join('\n');
      assert.doesNotMatch(scripts, /location\s*(?:\.|=)|navigator\.language|Accept-Language|\.replace\(|\.assign\(/u);
      assert.doesNotMatch(html, /http-equiv="refresh"/iu);
    });
  }
});

describe('sitemap.xml', () => {
  const xml = readFileSync(join(docs, 'sitemap.xml'), 'utf8');
  const urls = [...xml.matchAll(/<url>([\s\S]*?)<\/url>/gu)].map(m => m[1]);

  it('lists every canonical URL with correct xhtml:link meshes and lastmod', () => {
    assert.match(xml, /xmlns:xhtml="http:\/\/www\.w3\.org\/1999\/xhtml"/u);
    assert.equal(urls.length, locales.length + guides.length + localizedMicGuides.length);
    const expectedHome = Object.fromEntries([...locales.map(l => [l.hreflang, pageUrl(l)]), ['x-default', origin]]);
    for (const [i, loc] of locales.entries()) {
      assert.equal(/<loc>([^<]*)<\/loc>/u.exec(urls[i])[1], pageUrl(loc));
      assert.equal(/<lastmod>([^<]*)<\/lastmod>/u.exec(urls[i])[1], release.updated);
      const mesh = [...urls[i].matchAll(/<xhtml:link\b[^>]*\/>/gu)].map(m => attrs(m[0]));
      assert.ok(mesh.every(l => l.rel === 'alternate'));
      assert.deepEqual(Object.fromEntries(mesh.map(l => [l.hreflang, l.href])), expectedHome);
      assert.equal(mesh.length, locales.length + 1);
    }
  });

  it('lists EN-only guides without hreflang mesh and the 6-locale android-microphone cluster with full mesh', () => {
    const expectedMic = Object.fromEntries([...micCluster.map(m => [m.hreflang, m.url]), ['x-default', `${origin}android-microphone/`]]);
    for (const [i, g] of guides.entries()) {
      const entry = urls[locales.length + i];
      assert.equal(/<loc>([^<]*)<\/loc>/u.exec(entry)[1], `${origin}${g.slug}/`);
      assert.equal(/<lastmod>([^<]*)<\/lastmod>/u.exec(entry)[1], g.updated);
      if (g.slug === 'android-microphone') {
        const mesh = [...entry.matchAll(/<xhtml:link\b[^>]*\/>/gu)].map(m => attrs(m[0]));
        assert.deepEqual(Object.fromEntries(mesh.map(l => [l.hreflang, l.href])), expectedMic);
      } else {
        assert.doesNotMatch(entry, /xhtml:link/u);
      }
    }
    for (const [i, g] of localizedMicGuides.entries()) {
      const entry = urls[locales.length + guides.length + i];
      assert.equal(/<loc>([^<]*)<\/loc>/u.exec(entry)[1], `${origin}${g.path}`);
      assert.equal(/<lastmod>([^<]*)<\/lastmod>/u.exec(entry)[1], g.updated);
      const mesh = [...entry.matchAll(/<xhtml:link\b[^>]*\/>/gu)].map(m => attrs(m[0]));
      assert.deepEqual(Object.fromEntries(mesh.map(l => [l.hreflang, l.href])), expectedMic);
    }
  });
});

describe('llms.txt', () => {
  it('links every localized page, all guides and keeps the facts', () => {
    const txt = readFileSync(join(docs, 'llms.txt'), 'utf8');
    for (const loc of locales) assert.ok(txt.includes(`](${pageUrl(loc)})`), loc.hreflang);
    assert.ok(txt.includes(`Latest version: ${release.version} (released ${release.updated})`));
    assert.ok(txt.includes('graphical desktop app (GUI)'));
    assert.ok(txt.includes('latest-windows.json') && txt.includes('latest-linux.json'));
    assert.ok(!txt.includes('signed per-platform manifest'), 'manifest JSON itself is not signed');
    assert.ok(txt.indexOf('## Links') < txt.indexOf(pageUrl(locales[1])));
    for (const g of guides) assert.ok(txt.includes(`](${origin}${g.slug}/): ${g.llmsSummary}`), g.slug);
    for (const g of localizedMicGuides) assert.ok(txt.includes(`](${origin}${g.path}): ${g.llmsSummary}`), g.path);
    assert.ok(txt.includes('## Security and verification') && txt.includes('SECURITY.md'));
  });
});

describe('release ratchet', () => {
  /** Copies the generator and the files it owns into a temp repo so tests can edit them. */
  function sandbox(t) {
    const root = mkdtempSync(join(tmpdir(), 'plugcam-site-'));
    t.after(() => rmSync(root, { recursive: true, force: true }));
    cpSync(here, join(root, 'scripts'), { recursive: true, filter: src => !src.endsWith('.test.mjs') });
    const allGenerated = [
      'index.html',
      'sitemap.xml',
      'llms.txt',
      ...locales.filter(l => l.slug).map(l => `${l.slug}/index.html`),
      ...guides.map(g => `${g.slug}/index.html`),
      ...localizedMicGuides.map(g => `${g.path}index.html`),
    ];
    for (const name of allGenerated) {
      mkdirSync(dirname(join(root, 'docs', name)), { recursive: true });
      cpSync(join(docs, name), join(root, 'docs', name));
    }
    mkdirSync(join(root, 'docs', 'screenshots'));
    for (const file of readdirSync(join(docs, 'screenshots')).filter(f => f.startsWith('main-light-'))) {
      cpSync(join(docs, 'screenshots', file), join(root, 'docs', 'screenshots', file));
    }
    const run = (...args) => spawnSync(process.execPath, [join(root, 'scripts', 'build-site.mjs'), ...args], { encoding: 'utf8' });
    return { root, run };
  }

  it('--check fails when one page is edited by hand', t => {
    const { root, run } = sandbox(t);
    assert.equal(run('--check').status, 0);
    const index = join(root, 'docs', 'index.html');
    const original = readFileSync(index, 'utf8');
    const mutated = original.replace('</title>', ' x</title>');
    assert.notEqual(mutated, original);
    writeFileSync(index, mutated);
    const result = run('--check');
    assert.equal(result.status, 1);
    assert.match(result.stderr, /site drift: docs\/index\.html\b/u);
    assert.doesNotMatch(result.stderr, /docs\/ru\/index\.html/u);
  });

  it('one edit of shared.mjs release rewrites every homepage, guide direct downloads, sitemap and llms.txt', t => {
    const { root, run } = sandbox(t);
    const shared = join(root, 'scripts', 'site-locales', 'shared.mjs');
    const original = readFileSync(shared, 'utf8');
    const nextVersion = release.version === '9.9.9' ? '9.9.8' : '9.9.9';
    const nextDate = release.updated === '2027-01-02' ? '2027-01-03' : '2027-01-02';
    const mutated = original
      .replace(`version: '${release.version}'`, `version: '${nextVersion}'`)
      .replace(`updated: '${release.updated}'`, `updated: '${nextDate}'`);
    assert.ok(mutated.includes(`version: '${nextVersion}'`) && mutated.includes(`updated: '${nextDate}'`));
    assert.notEqual(mutated, original);
    writeFileSync(shared, mutated);
    const stale = run('--check');
    assert.equal(stale.status, 1);
    for (const g of guides) assert.ok(stale.stderr.includes(`docs/${g.slug}/index.html`), `${g.slug} direct downloads update on release bump`);
    for (const g of localizedMicGuides) assert.ok(stale.stderr.includes(`docs/${g.path}index.html`), `${g.path} direct downloads update on release bump`);
    for (const loc of locales) assert.ok(stale.stderr.includes(`docs/${loc.slug ? `${loc.slug}/` : ''}index.html`), loc.hreflang);
    assert.ok(stale.stderr.includes('docs/sitemap.xml'), 'sitemap.xml');
    assert.ok(stale.stderr.includes('docs/llms.txt'), 'llms.txt');
    assert.equal(run().status, 0);
    assert.equal(run('--check').status, 0);
    for (const loc of locales) {
      const html = readFileSync(join(root, 'docs', loc.slug, 'index.html'), 'utf8');
      assert.ok(html.includes(`"softwareVersion": "${nextVersion}"`) && !html.includes(`"softwareVersion": "${release.version}"`), loc.hreflang);
      assert.ok(html.includes(`Plugcam_${nextVersion}_x64-setup.exe`), `${loc.hreflang} direct download bumped`);
    }
    assert.equal((readFileSync(join(root, 'docs', 'sitemap.xml'), 'utf8').match(new RegExp(`<lastmod>${nextDate}</lastmod>`, 'gu')) ?? []).length, locales.length);
    for (const g of guides) {
      const html = readFileSync(join(root, 'docs', g.slug, 'index.html'), 'utf8');
      assert.ok(html.includes(`${repo}/releases/tag/v${nextVersion}`), `${g.slug} tag URL bumped`);
      assert.ok(!html.includes(`${repo}/releases/download/v${release.version}/`), `${g.slug} old download URL removed`);
    }
    for (const g of localizedMicGuides) {
      const html = readFileSync(join(root, 'docs', g.path, 'index.html'), 'utf8');
      assert.ok(html.includes(`${repo}/releases/tag/v${nextVersion}`), `${g.path} tag URL bumped`);
      assert.ok(!html.includes(`${repo}/releases/download/v${release.version}/`), `${g.path} old download URL removed`);
    }
    assert.ok(readFileSync(join(root, 'docs', 'llms.txt'), 'utf8').includes(`Latest version: ${nextVersion} (released ${nextDate})`));
  });

  it('a CRLF checkout has no false drift, is a no-op to regenerate, and still catches a real edit', t => {
    const { root, run } = sandbox(t);
    const files = [
      'sitemap.xml',
      'llms.txt',
      ...locales.map(l => `${l.slug ? `${l.slug}/` : ''}index.html`),
      ...guides.map(g => `${g.slug}/index.html`),
      ...localizedMicGuides.map(g => `${g.path}index.html`),
    ].map(f => join(root, 'docs', f));
    files.push(join(root, 'scripts', 'site-locales', 'site.css'));
    assert.equal(files.length, locales.length + guides.length + localizedMicGuides.length + 3);
    for (const file of files) {
      const lf = readText(file);
      const crlf = lf.replace(/\r?\n/g, '\r\n');
      assert.notEqual(crlf, lf);
      assert.ok(!crlf.includes('\r\r'));
      writeFileSync(file, crlf);
    }
    const check = run('--check');
    assert.equal(check.status, 0, check.stderr);
    const generate = run();
    assert.equal(generate.status, 0, generate.stderr);
    assert.doesNotMatch(generate.stdout, /wrote/u);
    assert.ok(readFileSync(join(root, 'docs', 'index.html'), 'utf8').includes('\r\n'), 'unchanged files are left alone');

    const index = join(root, 'docs', 'index.html');
    const original = readFileSync(index, 'utf8');
    const mutated = original.replace('</title>', ' x</title>');
    assert.notEqual(mutated, original);
    writeFileSync(index, mutated);
    const drift = run('--check');
    assert.equal(drift.status, 1);
    assert.match(drift.stderr, /site drift: docs\/index\.html\b/u);
    assert.doesNotMatch(drift.stderr, /docs\/ru\/index\.html/u);
  });

  it('every homepage OSS comparison table lists all comparedProjects with aligned columns', () => {
    const expectedCols = comparedProjects.length + 2; // row label + Plugcam + each compared project
    for (const loc of locales) {
      const html = read(loc);
      const tables = [...html.matchAll(/<table>([\s\S]*?)<\/table>/gu)].map(m => m[1]);
      assert.equal(tables.length, 2, `${loc.hreflang} should have 2 comparison tables`);
      const ossTable = tables[1];
      for (const [name, url] of comparedProjects) {
        assert.ok(ossTable.includes(`href="${url}"`) && ossTable.includes(name), `${loc.hreflang} OSS table missing ${name}`);
      }
      const rows = [...ossTable.matchAll(/<tr>([\s\S]*?)<\/tr>/gu)].map(m => m[1]);
      assert.equal(rows.length, 9, `${loc.hreflang} OSS table should have header + 8 rows`);
      for (const r of rows) {
        const cells = r.match(/<t[hd]\b/gu) ?? [];
        assert.equal(cells.length, expectedCols, `${loc.hreflang} OSS table row cell count mismatch`);
      }
    }
  });

  it('verify.config.json runs the site check and this test suite', () => {
    const config = JSON.parse(readFileSync(join(here, '..', 'verify.config.json'), 'utf8'));
    assert.ok(config.phases.flat().includes('site:check'));
    assert.equal(config.steps['site:check'], 'node scripts/build-site.mjs --check');
    assert.ok(config.phases.flat().includes('gate:test'));
    assert.match(config.steps['gate:test'], /(?:^|\s)scripts\/build-site\.test\.mjs(?:\s|$)/u);
  });
});
