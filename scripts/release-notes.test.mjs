import assert from 'node:assert/strict';
import { spawnSync } from 'node:child_process';
import { createHash } from 'node:crypto';
import { mkdtempSync, mkdirSync, readFileSync, rmSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { describe, it } from 'node:test';
import { fileURLToPath } from 'node:url';
import {
  checkReleaseNotesDir,
  compareVersions,
  findPreviousTag,
  formatSize,
  inspectAssets,
  renderReleaseBody,
  validateSourceNotes,
} from './release-notes.mjs';

const scriptPath = fileURLToPath(new URL('./release-notes.mjs', import.meta.url));
const repoRoot = fileURLToPath(new URL('..', import.meta.url));

function makeFixture(t, files, { gitTags = [] } = {}) {
  const dir = mkdtempSync(join(tmpdir(), 'plugcam-release-notes-'));
  t.after(() => rmSync(dir, { recursive: true, force: true }));
  const paths = {};
  for (const [rel, content] of Object.entries(files)) {
    const full = join(dir, rel);
    mkdirSync(join(full, '..'), { recursive: true });
    writeFileSync(full, content);
    paths[rel] = full;
  }
  if (gitTags.length) {
    const git = (...args) => {
      const res = spawnSync('git', args, { cwd: dir, encoding: 'utf8' });
      assert.equal(res.status, 0, res.stderr);
    };
    git('init', '-q');
    git('config', 'user.email', 'test@example.com');
    git('config', 'user.name', 'Test');
    git('add', '.');
    git('commit', '-q', '-m', 'fixture');
    for (const tag of gitTags) git('tag', tag);
  }
  return { dir, paths };
}

describe('release-notes generator', () => {
  it('generates Variant C body and SHA256SUMS for Windows + Linux assets', t => {
    const exeBytes = Buffer.alloc(1024, 0x41);
    const zipBytes = Buffer.alloc(2048, 0x42);
    const debBytes = Buffer.alloc(3072, 0x43);
    const rpmBytes = Buffer.alloc(4096, 0x45);
    const appImageBytes = Buffer.alloc(5120, 0x44);

    const { dir, paths } = makeFixture(t, {
      'docs/releases/v0.2.3.md': 'Previous release.\n',
      'docs/releases/v0.3.0.md': [
        'Plugcam now runs on Linux, and the Windows camera starts faster.',
        '',
        '## New',
        '',
        '- **Linux support.** Virtual camera and packages (#24).',
        '',
        '## Fixed',
        '',
        '- **Picked phone stayed selected** (#31).',
        '',
        '---',
        '<!-- lang: ru -->',
        '',
        '## По-русски',
        '',
        'Plugcam теперь работает на Linux.',
        '',
        '### Новое',
        '',
        '- **Поддержка Linux** (#24).',
        '',
      ].join('\n'),
      'dist/Plugcam_0.3.0_x64-setup.exe': exeBytes,
      'dist/Plugcam_0.3.0_x64-portable.zip': zipBytes,
      'dist/Plugcam_0.3.0_amd64.deb': debBytes,
      'dist/Plugcam-0.3.0-1.x86_64.rpm': rpmBytes,
      'dist/Plugcam_0.3.0_amd64.AppImage': appImageBytes,
    }, { gitTags: ['v0.2.3'] });

    const outBody = join(dir, 'out/release-body.md');
    const outSums = join(dir, 'out/SHA256SUMS');
    const result = spawnSync(process.execPath, [
      scriptPath,
      '--tag', 'v0.3.0',
      '--releases-dir', join(dir, 'docs/releases'),
      '--asset', paths['dist/Plugcam_0.3.0_amd64.AppImage'],
      '--asset', paths['dist/Plugcam_0.3.0_x64-portable.zip'],
      '--asset', paths['dist/Plugcam_0.3.0_amd64.deb'],
      '--asset', paths['dist/Plugcam-0.3.0-1.x86_64.rpm'],
      '--asset', paths['dist/Plugcam_0.3.0_x64-setup.exe'],
      '--out', outBody,
      '--checksums', outSums,
    ], { cwd: dir, encoding: 'utf8' });

    assert.equal(result.status, 0, result.stderr);

    const body = readFileSync(outBody, 'utf8');
    const sums = readFileSync(outSums, 'utf8');

    // Order in Download table is deterministic regardless of CLI argument order.
    const tableLines = body.split('\n').filter(line => line.startsWith('|'));
    assert.deepEqual(tableLines, [
      '| OS | File | Size |',
      '|---|---|---|',
      '| **Windows** | **[Installer (.exe)](https://github.com/Qwinty/plugcam/releases/download/v0.3.0/Plugcam_0.3.0_x64-setup.exe)** · recommended | 1 KB |',
      '|  | [Portable ZIP](https://github.com/Qwinty/plugcam/releases/download/v0.3.0/Plugcam_0.3.0_x64-portable.zip) · no install, run `Plugcam.exe` | 2 KB |',
      '| **Linux** | [.deb package](https://github.com/Qwinty/plugcam/releases/download/v0.3.0/Plugcam_0.3.0_amd64.deb) · Debian, Ubuntu, Mint | 3 KB |',
      '|  | [.rpm package](https://github.com/Qwinty/plugcam/releases/download/v0.3.0/Plugcam-0.3.0-1.x86_64.rpm) · Fedora | 4 KB |',
      '|  | [AppImage](https://github.com/Qwinty/plugcam/releases/download/v0.3.0/Plugcam_0.3.0_amd64.AppImage) · Fedora, Arch, other distros | 5 KB |',
    ]);

    assert.ok(body.indexOf('Plugcam now runs on Linux') < body.indexOf('## Download'));
    assert.ok(body.indexOf('## Download') < body.indexOf('## New'));
    assert.match(body, /Already have Plugcam on Windows\? It offers the update by itself — click \*Update\*/u);
    assert.match(body, /^> \[!NOTE\]\n> \*\*Windows:\*\* .+\n> \*\*Linux:\*\* .+/mu);
    assert.match(body, /\*\*Full changelog:\*\* \[v0\.2\.3\.\.\.v0\.3\.0\]\(https:\/\/github\.com\/Qwinty\/plugcam\/compare\/v0\.2\.3\.\.\.v0\.3\.0\)/u);
    assert.match(body, /<details>\n<summary>Checksums \(SHA-256\)<\/summary>\n\n```text\n/u);
    assert.match(body, /sha256sum -c SHA256SUMS --ignore-missing/u);
    assert.match(body, /Get-FileHash \.\\Plugcam_0\.3\.0_x64-setup\.exe/u);
    assert.doesNotMatch(body, /По-русски/u);
    assert.doesNotMatch(body, /Plugcam теперь работает на Linux/u);

    const expectedHashes = [
      ['Plugcam_0.3.0_x64-setup.exe', exeBytes],
      ['Plugcam_0.3.0_x64-portable.zip', zipBytes],
      ['Plugcam_0.3.0_amd64.deb', debBytes],
      ['Plugcam-0.3.0-1.x86_64.rpm', rpmBytes],
      ['Plugcam_0.3.0_amd64.AppImage', appImageBytes],
    ];
    assert.ok(!sums.includes('\r'), 'SHA256SUMS must use LF line endings');
    for (const [name, bytes] of expectedHashes) {
      const hash = createHash('sha256').update(bytes).digest('hex');
      const escapedName = name.replaceAll('.', '\\.');
      assert.match(sums, new RegExp(`^${hash}  ${escapedName}$`, 'mu'));
    }
    assert.ok(body.includes(sums.trimEnd()));
  });

  it('omits Linux sections for Windows-only releases and strips legacy ## Install', t => {
    const { paths } = makeFixture(t, {
      'Plugcam_0.2.3_x64-setup.exe': Buffer.from('setup'),
      'Plugcam_0.2.3_x64-portable.zip': Buffer.from('portable'),
    });
    const legacyNotes = readFileSync(join(repoRoot, 'docs/releases/v0.2.3.md'), 'utf8');
    const assets = inspectAssets([paths['Plugcam_0.2.3_x64-setup.exe'], paths['Plugcam_0.2.3_x64-portable.zip']]);
    const body = renderReleaseBody({
      tag: 'v0.2.3',
      prevTag: 'v0.2.2',
      notesMarkdown: legacyNotes,
      notesLabel: 'docs/releases/v0.2.3.md',
      assets,
    });

    assert.doesNotMatch(body, /## Install/u);
    assert.doesNotMatch(body, /\*\*Linux\*\*/u);
    assert.doesNotMatch(body, /v4l2loopback/u);
    assert.doesNotMatch(body, /sha256sum/u);
    assert.match(body, /Get-FileHash \.\\Plugcam_0\.2\.3_x64-setup\.exe/u);
    assert.match(body, /Crop the picture right on the preview/u);
    assert.doesNotMatch(body, /По-русски/u);
  });

  it('rejects unknown or duplicate assets at the CLI boundary', t => {
    const { paths } = makeFixture(t, {
      'latest.json': '{}',
      'a/Plugcam_0.3.0_x64-setup.exe': 'one',
      'b/Plugcam_0.3.0_x64-setup.exe': 'two',
    });
    assert.throws(() => inspectAssets([paths['latest.json']]), /Unknown release asset/u);
    assert.throws(
      () => inspectAssets([paths['a/Plugcam_0.3.0_x64-setup.exe'], paths['b/Plugcam_0.3.0_x64-setup.exe']]),
      /Duplicate release asset/u,
    );
  });

  it('resolves previous tag from real git tags, ignoring untagged draft notes and ordering prereleases', t => {
    const { dir } = makeFixture(t, {
      'docs/releases/v0.2.3.md': 'Stable.\n',
      'docs/releases/v0.3.0-rc.1.md': 'RC1.\n',
      'docs/releases/v0.3.0-rc.2.md': 'RC2 (unpublished draft note).\n',
      'docs/releases/v0.3.0-rc.10.md': 'RC10.\n',
      'docs/releases/v0.3.0.md': 'Stable 0.3.0.\n',
    }, { gitTags: ['v0.2.3', 'v0.3.0-rc.1', 'v0.3.0-rc.10'] });
    assert.ok(compareVersions('v0.3.0-rc.2', 'v0.3.0-rc.10') < 0);
    assert.ok(compareVersions('v0.3.0-rc.10', 'v0.3.0') < 0);
    assert.equal(findPreviousTag('v0.3.0', dir), 'v0.3.0-rc.10');
    // v0.3.0-rc.2 has a .md file but no git tag, so v0.3.0-rc.10 compares against v0.3.0-rc.1.
    assert.equal(findPreviousTag('v0.3.0-rc.10', dir), 'v0.3.0-rc.1');
    assert.equal(findPreviousTag('v0.3.0-rc.1', dir), 'v0.2.3');
  });

  it('resolves git tags from the checkout cwd even when --notes is outside it, and propagates git errors', t => {
    const repo = makeFixture(t, { 'README.md': 'repo\n' }, { gitTags: ['v0.2.3'] });
    const outside = makeFixture(t, {
      'external-notes.md': 'External notes summary.\n\n## New\n\n- Feature.\n',
      'Plugcam_0.3.0_x64-setup.exe': Buffer.from('setup'),
    });
    const outBody = join(outside.dir, 'body.md');

    // Running from the checkout resolves v0.2.3 even though --notes is outside the repo.
    const fromCheckout = spawnSync(process.execPath, [
      scriptPath,
      '--tag', 'v0.3.0',
      '--notes', outside.paths['external-notes.md'],
      '--asset', outside.paths['Plugcam_0.3.0_x64-setup.exe'],
      '--out', outBody,
    ], { cwd: repo.dir, encoding: 'utf8' });
    assert.equal(fromCheckout.status, 0, fromCheckout.stderr);
    assert.match(readFileSync(outBody, 'utf8'), /\[v0\.2\.3\.\.\.v0\.3\.0\]/u);

    // Running from a non-git directory fails instead of silently dropping Full changelog.
    const fromNonGit = spawnSync(process.execPath, [
      scriptPath,
      '--tag', 'v0.3.0',
      '--notes', outside.paths['external-notes.md'],
      '--asset', outside.paths['Plugcam_0.3.0_x64-setup.exe'],
      '--out', outBody,
    ], { cwd: outside.dir, encoding: 'utf8' });
    assert.equal(fromNonGit.status, 1);
    assert.match(fromNonGit.stderr, /Failed to resolve previous git tag/u);

    // Explicit --no-prev-tag skips git lookup and omits Full changelog.
    const noPrev = spawnSync(process.execPath, [
      scriptPath,
      '--tag', 'v0.3.0',
      '--no-prev-tag',
      '--notes', outside.paths['external-notes.md'],
      '--asset', outside.paths['Plugcam_0.3.0_x64-setup.exe'],
      '--out', outBody,
    ], { cwd: outside.dir, encoding: 'utf8' });
    assert.equal(noPrev.status, 0, noPrev.stderr);
    assert.doesNotMatch(readFileSync(outBody, 'utf8'), /Full changelog/u);

    // A git checkout with no earlier tags succeeds and omits Full changelog.
    const firstRelease = makeFixture(t, { 'README.md': 'first\n' }, { gitTags: ['v0.3.0'] });
    assert.equal(findPreviousTag('v0.3.0', firstRelease.dir), null);
  });

  it('rejects ## Install in new notes, indented/duplicate ## Install, tagged English, and missing English changelogs', t => {
    const taggedInstall = [
      '<!-- lang: en -->',
      '## Install',
      '',
      'Old manual instructions.',
      '',
      '## New',
      '',
      '- **Linux support** (#24).',
    ].join('\n');
    const taggedErrors = validateSourceNotes(taggedInstall, 'v0.3.0.md');
    assert.ok(taggedErrors.some(e => /first section must be untagged English/u.test(e)), taggedErrors.join('\n'));
    assert.ok(taggedErrors.some(e => /"## Install" sections are generated automatically/u.test(e)), taggedErrors.join('\n'));

    const newInstall = 'Summary.\n\n## Install\n\nDownload setup.exe.\n';
    assert.ok(validateSourceNotes(newInstall, 'v0.3.0.md').some(e => /"## Install" sections are generated automatically/u.test(e)));

    const indentedInstall = 'Summary.\n\n ## Install\n\nDownload setup.exe.\n';
    assert.ok(validateSourceNotes(indentedInstall, 'v0.2.3.md').some(e => /"## Install" sections are generated automatically/u.test(e)));

    const duplicateInstall = 'Summary.\n\n## Install\n\nFirst.\n\n## Install\n\nSecond.\n';
    assert.ok(validateSourceNotes(duplicateInstall, 'v0.2.3.md').some(e => /"## Install" sections are generated automatically/u.test(e)));

    for (const [label, sample] of [
      ['v0.3.0.md', 'Summary.\n\n## **Install**\n\nSteps.\n'],
      ['v0.3.0.md', 'Summary.\n\n##\u00A0Install\n\nSteps.\n'],
      ['v0.2.3.md', 'Summary.\n\n## Install fixes\n\nSteps.\n'],
    ]) {
      assert.ok(
        validateSourceNotes(sample, label).some(e => /"## Install" sections are generated automatically/u.test(e)),
        `expected rejection for ${JSON.stringify(sample)}`,
      );
    }

    const ruOnly = [
      '<!-- lang: ru -->',
      '## По-русски',
      '',
      'Только русский текст.',
    ].join('\n');
    const ruOnlyErrors = validateSourceNotes(ruOnly, 'v0.3.0.md');
    assert.ok(ruOnlyErrors.some(e => /first section must be untagged English/u.test(e)), ruOnlyErrors.join('\n'));
    assert.ok(ruOnlyErrors.some(e => /English changelog section must not be empty/u.test(e)), ruOnlyErrors.join('\n'));

    const installOnly = '## Install\n\nDownload setup.exe.\n';
    const installOnlyErrors = validateSourceNotes(installOnly, 'v0.2.3.md');
    assert.ok(installOnlyErrors.some(e => /English changelog section must not be empty/u.test(e)), installOnlyErrors.join('\n'));

    const emptyRu = 'Short summary.\n\n---\n<!-- lang: ru -->\n## По-русски\n';
    const emptyRuErrors = validateSourceNotes(emptyRu, 'v0.3.0.md');
    assert.ok(emptyRuErrors.some(e => /language section "ru" must not be empty/u.test(e)), emptyRuErrors.join('\n'));

    // Omitting the translation section completely remains valid.
    assert.deepEqual(validateSourceNotes('Short summary.\n\n## Fixed\n\n- Bug fix.\n', 'v0.3.0.md'), []);

    const { dir, paths } = makeFixture(t, {
      'v0.3.0.md': newInstall,
      'Plugcam_0.3.0_x64-setup.exe': Buffer.from('setup'),
    });
    const cli = spawnSync(process.execPath, [
      scriptPath,
      '--tag', 'v0.3.0',
      '--no-prev-tag',
      '--notes', paths['v0.3.0.md'],
      '--asset', paths['Plugcam_0.3.0_x64-setup.exe'],
      '--out', join(dir, 'out.md'),
    ], { encoding: 'utf8' });
    assert.equal(cli.status, 1);
    assert.match(cli.stderr, /"## Install" sections are generated automatically/u);
  });

  it('keeps only the opening paragraph above Download for multi-paragraph prose changelogs', t => {
    const { paths } = makeFixture(t, { 'Plugcam_0.3.0_x64-setup.exe': Buffer.from('setup') });
    const assets = inspectAssets([paths['Plugcam_0.3.0_x64-setup.exe']]);
    const body = renderReleaseBody({
      tag: 'v0.3.0',
      notesMarkdown: 'Opening intro.\n\nSecond prose paragraph.\n\nThird prose paragraph.\n',
      assets,
    });
    assert.ok(body.indexOf('Opening intro.') < body.indexOf('## Download'));
    assert.ok(body.indexOf('## Download') < body.indexOf('Second prose paragraph.'));
    assert.ok(body.indexOf('Second prose paragraph.') < body.indexOf('Third prose paragraph.'));
  });

  it('keeps tab-delimited heading-first and list-first changelogs intact below Download', t => {
    const { paths } = makeFixture(t, { 'Plugcam_0.3.0_x64-setup.exe': Buffer.from('setup') });
    const assets = inspectAssets([paths['Plugcam_0.3.0_x64-setup.exe']]);
    const tabHeading = renderReleaseBody({
      tag: 'v0.3.0',
      notesMarkdown: '##\tFixed\n\n-\tKeep heading and list together.\n',
      assets,
    });
    assert.ok(tabHeading.startsWith('## Download\n'));
    assert.ok(tabHeading.indexOf('## Download') < tabHeading.indexOf('##\tFixed'));

    const tabList = renderReleaseBody({
      tag: 'v0.3.0',
      notesMarkdown: '-\tFirst fix.\n-\tSecond fix.\n',
      assets,
    });
    assert.ok(tabList.startsWith('## Download\n'));
    assert.ok(tabList.indexOf('## Download') < tabList.indexOf('-\tFirst fix.'));
  });

  it('formats binary MB and KB sizes cleanly', () => {
    assert.equal(formatSize(512), '1 KB');
    assert.equal(formatSize(5_242_880), '5 MB');
    assert.equal(formatSize(6_815_744), '6.5 MB');
    assert.equal(formatSize(7_622_659), '7.3 MB');
    assert.equal(formatSize(10_133_203), '9.7 MB');
    assert.equal(formatSize(84_934_656), '81 MB');
    assert.equal(formatSize(85_144_371), '81.2 MB');
    assert.equal(formatSize(110_719_920), '106 MB');
  });
});

describe('docs/releases/v*.md in-app updater compatibility', () => {
  it('accepts every committed release note in docs/releases/', () => {
    const { files, errors } = checkReleaseNotesDir(join(repoRoot, 'docs/releases'));
    assert.ok(files.length >= 1);
    assert.deepEqual(errors, []);
  });

  it('rejects HTML comments, raw HTML, tables, GitHub alerts, untagged rules, and duplicate languages', () => {
    const bad = [
      'Lead line.<br/>Second line.',
      '<!-- Internal reminder -->',
      '',
      'OS | File',
      '---|---',
      'Windows | Installer',
      '',
      ' > [!NOTE]',
      ' > Indented alert.',
      '',
      '---',
      'Untagged section after rule.',
      '',
      '---',
      '<!-- lang: ru -->',
      'Первый.',
      '',
      '---',
      '<!-- lang: ru -->',
      'Второй.',
    ].join('\n');
    const errors = validateSourceNotes(bad, 'bad.md');
    assert.equal(errors.length, 6, errors.join('\n'));
    assert.ok(errors.some(e => /<!-- lang: xx -->/u.test(e)));
    assert.ok(errors.some(e => /duplicate language section "ru"/u.test(e)));
    assert.ok(errors.some(e => /HTML comments/u.test(e)));
    assert.ok(errors.some(e => /raw HTML/u.test(e)));
    assert.ok(errors.some(e => /GitHub alerts/u.test(e)));
    assert.ok(errors.some(e => /Markdown tables/u.test(e)));
  });

  it('supports --checksums-only mode without a docs/releases/<tag>.md file', t => {
    const { dir, paths } = makeFixture(t, {
      'Plugcam_0.3.0_x64-setup.exe': Buffer.from('installer-bytes'),
    });
    const outSums = join(dir, 'SHA256SUMS');
    const result = spawnSync(process.execPath, [
      scriptPath,
      '--tag', 'v0.3.0',
      '--releases-dir', join(dir, 'missing-dir'),
      '--asset', paths['Plugcam_0.3.0_x64-setup.exe'],
      '--checksums', outSums,
    ], { encoding: 'utf8' });
    assert.equal(result.status, 0, result.stderr);
    const expected = createHash('sha256').update('installer-bytes').digest('hex');
    assert.equal(readFileSync(outSums, 'utf8'), `${expected}  Plugcam_0.3.0_x64-setup.exe\n`);
  });

  it('allows angle brackets and comment syntax inside inline code spans', () => {
    assert.deepEqual(validateSourceNotes('Fixed `<device>` and `<!-- marker -->` handling.\n', 'ok.md'), []);
  });

  it('passes CLI --check against the repository', () => {
    const result = spawnSync(process.execPath, [scriptPath, '--check'], { cwd: repoRoot, encoding: 'utf8' });
    assert.equal(result.status, 0, result.stderr);
    assert.match(result.stdout, /release-notes:check pass/u);
  });
});
