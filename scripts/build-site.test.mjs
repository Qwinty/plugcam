import assert from 'node:assert/strict';
import { spawnSync } from 'node:child_process';
import { cpSync, existsSync, mkdirSync, mkdtempSync, readFileSync, readdirSync, rmSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { dirname, join, posix } from 'node:path';
import { describe, it } from 'node:test';
import { fileURLToPath } from 'node:url';
import { locales, origin, release } from './site-locales/shared.mjs';

const here = dirname(fileURLToPath(import.meta.url));
const docs = join(here, '..', 'docs');
const builder = join(here, 'build-site.mjs');
const pageFile = loc => join(docs, loc.slug, 'index.html');
const pageUrl = loc => origin + (loc.slug ? `${loc.slug}/` : '');
const readText = path => readFileSync(path, 'utf8').replace(/\r\n/g, '\n');
const read = loc => readText(pageFile(loc));
const attrs = tag => Object.fromEntries([...tag.matchAll(/([\w:-]+)="([^"]*)"/g)].map(m => [m[1], m[2]]));
const tags = (html, name) => [...html.matchAll(new RegExp(`<${name}\\b[^>]*>`, 'g'))].map(m => attrs(m[0]));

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
    it(`${loc.hreflang}: lang, canonical, full hreflang mesh and Open Graph`, () => {
      const html = read(loc);
      assert.match(html, new RegExp(`<html lang="${loc.hreflang}">`, 'u'));

      const links = tags(html, 'link');
      const canonical = links.filter(l => l.rel === 'canonical');
      assert.deepEqual(canonical.map(l => l.href), [pageUrl(loc)], 'self-referencing canonical');

      const alternates = Object.fromEntries(links.filter(l => l.rel === 'alternate').map(l => [l.hreflang, l.href]));
      const expected = Object.fromEntries([...locales.map(l => [l.hreflang, pageUrl(l)]), ['x-default', origin]]);
      assert.deepEqual(alternates, expected);
      assert.equal(links.filter(l => l.rel === 'alternate').length, locales.length + 1);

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
  for (const loc of locales) {
    it(`${loc.hreflang}: valid SoftwareApplication`, () => {
      const blocks = [...read(loc).matchAll(/<script type="application\/ld\+json">\s*([\s\S]*?)\s*<\/script>/gu)];
      assert.equal(blocks.length, 1);
      const ld = JSON.parse(blocks[0][1]);
      assert.equal(ld['@context'], 'https://schema.org');
      assert.equal(ld['@type'], 'SoftwareApplication');
      assert.equal(ld.url, pageUrl(loc));
      assert.equal(ld.inLanguage, loc.hreflang);
      assert.equal(ld.softwareVersion, release.version);
      assert.equal(ld.fileSize, `${release.windowsInstallerMB} MB`);
      assert.equal(ld.screenshot, `${origin}screenshots/main-light-${loc.shot}.png`);
      assert.ok(ld.description.length > 40);
    });
  }
});

describe('local assets', () => {
  for (const loc of locales) {
    it(`${loc.hreflang}: every local href, src and srcset resolves under docs/`, () => {
      const html = read(loc).replace(/<script[\s\S]*?<\/script>/gu, '').replace(/<style[\s\S]*?<\/style>/gu, '');
      const base = loc.slug ? `/${loc.slug}/` : '/';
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
      assert.ok(checked >= 12, `expected assets and language links, checked ${checked}`);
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

  it('lists every canonical URL with a full xhtml:link mesh and lastmod', () => {
    assert.match(xml, /xmlns:xhtml="http:\/\/www\.w3\.org\/1999\/xhtml"/u);
    const urls = [...xml.matchAll(/<url>([\s\S]*?)<\/url>/gu)].map(m => m[1]);
    assert.equal(urls.length, locales.length);
    const expected = Object.fromEntries([...locales.map(l => [l.hreflang, pageUrl(l)]), ['x-default', origin]]);
    for (const [i, loc] of locales.entries()) {
      assert.equal(/<loc>([^<]*)<\/loc>/u.exec(urls[i])[1], pageUrl(loc));
      assert.equal(/<lastmod>([^<]*)<\/lastmod>/u.exec(urls[i])[1], release.updated);
      const mesh = [...urls[i].matchAll(/<xhtml:link\b[^>]*\/>/gu)].map(m => attrs(m[0]));
      assert.ok(mesh.every(l => l.rel === 'alternate'));
      assert.deepEqual(Object.fromEntries(mesh.map(l => [l.hreflang, l.href])), expected);
      assert.equal(mesh.length, locales.length + 1);
    }
  });
});

describe('llms.txt', () => {
  it('links every localized page and keeps the facts', () => {
    const txt = readFileSync(join(docs, 'llms.txt'), 'utf8');
    for (const loc of locales) assert.ok(txt.includes(`](${pageUrl(loc)})`), loc.hreflang);
    assert.ok(txt.includes(`Latest version: ${release.version} (released ${release.updated})`));
    assert.ok(txt.indexOf('## Links') < txt.indexOf(pageUrl(locales[1])));
  });
});

describe('release ratchet', () => {
  /** Copies the generator and the files it owns into a temp repo so tests can edit them. */
  function sandbox(t) {
    const root = mkdtempSync(join(tmpdir(), 'plugcam-site-'));
    t.after(() => rmSync(root, { recursive: true, force: true }));
    cpSync(here, join(root, 'scripts'), { recursive: true, filter: src => !src.endsWith('.test.mjs') });
    for (const name of ['index.html', 'sitemap.xml', 'llms.txt', ...locales.filter(l => l.slug).map(l => `${l.slug}/index.html`)]) {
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

  it('one edit of shared.mjs release rewrites every page, the sitemap and llms.txt', t => {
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
    for (const loc of locales) assert.ok(stale.stderr.includes(`docs/${loc.slug ? `${loc.slug}/` : ''}index.html`), loc.hreflang);
    assert.ok(stale.stderr.includes('docs/sitemap.xml'), 'sitemap.xml');
    assert.ok(stale.stderr.includes('docs/llms.txt'), 'llms.txt');
    assert.equal(run().status, 0);
    assert.equal(run('--check').status, 0);
    for (const loc of locales) {
      const html = readFileSync(join(root, 'docs', loc.slug, 'index.html'), 'utf8');
      assert.ok(html.includes(`"softwareVersion": "${nextVersion}"`) && !html.includes(`"softwareVersion": "${release.version}"`), loc.hreflang);
    }
    assert.equal((readFileSync(join(root, 'docs', 'sitemap.xml'), 'utf8').match(new RegExp(`<lastmod>${nextDate}</lastmod>`, 'gu')) ?? []).length, locales.length);
    assert.ok(readFileSync(join(root, 'docs', 'llms.txt'), 'utf8').includes(`Latest version: ${nextVersion} (released ${nextDate})`));
  });

  it('a CRLF checkout has no false drift, is a no-op to regenerate, and still catches a real edit', t => {
    const { root, run } = sandbox(t);
    const files = ['sitemap.xml', 'llms.txt', ...locales.map(l => `${l.slug ? `${l.slug}/` : ''}index.html`)].map(f => join(root, 'docs', f));
    files.push(join(root, 'scripts', 'site-locales', 'site.css'));
    assert.equal(files.length, locales.length + 3);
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

  it('verify.config.json runs the site check and this test suite', () => {
    const config = JSON.parse(readFileSync(join(here, '..', 'verify.config.json'), 'utf8'));
    assert.ok(config.phases.flat().includes('site:check'));
    assert.equal(config.steps['site:check'], 'node scripts/build-site.mjs --check');
    assert.ok(config.phases.flat().includes('gate:test'));
    assert.match(config.steps['gate:test'], /(?:^|\s)scripts\/build-site\.test\.mjs(?:\s|$)/u);
  });
});
