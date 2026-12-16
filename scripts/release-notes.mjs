#!/usr/bin/env node
// Generates the GitHub Release body (Variant C: OS-grouped Download table, note, changelog,
// collapsible SHA-256 checksums and Russian translation) and SHA256SUMS from real build artifacts
// while keeping docs/releases/v*.md plain enough for installed v0.2.x in-app updaters.
import { execFileSync } from 'node:child_process';
import { createHash } from 'node:crypto';
import { mkdirSync, readdirSync, readFileSync, writeFileSync } from 'node:fs';
import { basename, dirname, join, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';

export const DEFAULT_REPO = 'Qwinty/plugcam';

// Historical published release notes that predate generated GitHub Download tables.
const LEGACY_INSTALL_NOTES = new Set([
  'v0.1.0.md',
  'v0.1.1.md',
  'v0.2.0.md',
  'v0.2.1.md',
  'v0.2.2.md',
  'v0.2.3.md',
]);

export const ARTIFACT_SPECS = [
  {
    id: 'windows-installer',
    os: 'Windows',
    label: 'Installer (.exe)',
    detail: 'recommended',
    recommended: true,
    match: name => /-setup\.exe$/iu.test(name),
  },
  {
    id: 'windows-portable',
    os: 'Windows',
    label: 'Portable ZIP',
    detail: 'no install, run `Plugcam.exe`',
    recommended: false,
    match: name => /-portable\.zip$/iu.test(name),
  },
  {
    id: 'linux-deb',
    os: 'Linux',
    label: '.deb package',
    detail: 'Debian, Ubuntu, Mint',
    recommended: false,
    match: name => /\.deb$/iu.test(name),
  },
  {
    id: 'linux-rpm',
    os: 'Linux',
    label: '.rpm package',
    detail: 'Fedora',
    recommended: false,
    match: name => /\.rpm$/iu.test(name),
  },
  {
    id: 'linux-appimage',
    os: 'Linux',
    label: 'AppImage',
    detail: 'Fedora, Arch, other distros',
    recommended: false,
    match: name => /\.AppImage$/iu.test(name),
  },
];

export function compareVersions(a, b) {
  const split = v => {
    const clean = v.replace(/^v/u, '');
    const dash = clean.indexOf('-');
    const core = (dash === -1 ? clean : clean.slice(0, dash)).split('.').map(n => Number.parseInt(n, 10) || 0);
    const pre = dash === -1 ? [] : clean.slice(dash + 1).split('.');
    return { core, pre };
  };
  const [x, y] = [split(a), split(b)];
  for (let i = 0; i < Math.max(x.core.length, y.core.length); i++) {
    const diff = (x.core[i] ?? 0) - (y.core[i] ?? 0);
    if (diff !== 0) return diff;
  }
  if (!x.pre.length && !y.pre.length) return 0;
  if (!x.pre.length) return 1;
  if (!y.pre.length) return -1;
  for (let i = 0; i < Math.max(x.pre.length, y.pre.length); i++) {
    if (i >= x.pre.length) return -1;
    if (i >= y.pre.length) return 1;
    const [aPart, bPart] = [x.pre[i], y.pre[i]];
    if (aPart === bPart) continue;
    const [aNum, bNum] = [/^\d+$/u.test(aPart), /^\d+$/u.test(bPart)];
    if (aNum && bNum) return Number(aPart) - Number(bPart);
    if (aNum) return -1;
    if (bNum) return 1;
    return aPart < bPart ? -1 : 1;
  }
  return 0;
}

export function formatSize(bytes) {
  if (bytes >= 1024 * 1024) {
    const mb = bytes / (1024 * 1024);
    return `${mb >= 100 ? Math.round(mb) : Number(mb.toFixed(1))} MB`;
  }
  return `${Math.max(1, Math.round(bytes / 1024))} KB`;
}

export function classifyAsset(filePath) {
  const name = basename(filePath);
  const spec = ARTIFACT_SPECS.find(candidate => candidate.match(name));
  if (!spec) throw new Error(`Unknown release asset "${name}" (expected -setup.exe, -portable.zip, .deb, .rpm, or .AppImage)`);
  return spec;
}

export function inspectAssets(assetPaths) {
  if (!assetPaths.length) throw new Error('Pass at least one --asset <path>');
  const byId = new Map();
  for (const filePath of assetPaths) {
    const spec = classifyAsset(filePath);
    if (byId.has(spec.id)) throw new Error(`Duplicate release asset for ${spec.id}: ${basename(filePath)}`);
    const content = readFileSync(filePath);
    const sha256 = createHash('sha256').update(content).digest('hex');
    byId.set(spec.id, { spec, path: filePath, name: basename(filePath), sizeBytes: content.length, sha256 });
  }
  return ARTIFACT_SPECS.map(spec => byId.get(spec.id)).filter(Boolean);
}

/**
 * Single parser and validator for docs/releases/v*.md. Keeps source notes compatible with
 * already-shipped v0.2.x in-app releaseNotes.ts and markdown.ts: block 0 must be untagged
 * non-empty English, subsequent blocks must start with unique `<!-- lang: xx -->` markers
 * (no `## Install` inside tagged blocks), and no raw HTML, extra comments, tables, or alerts.
 */
export function parseSourceNotes(markdown, label = 'release notes') {
  const normalized = markdown.replace(/\r\n/gu, '\n');
  const blocks = normalized.split(/^---$/mu);
  const errors = [];
  const byLang = new Map();
  let hasHtml = false;
  let hasComment = false;
  let hasAlert = false;
  let hasTable = false;

  for (let i = 0; i < blocks.length; i++) {
    const raw = blocks[i];
    const langMatch = raw.match(/^\s*<!--\s*lang:\s*([\w-]+)\s*-->\s*\n/u);
    if (i === 0 && langMatch) {
      errors.push(`${label}: first section must be untagged English (remove <!-- lang: ${langMatch[1]} -->)`);
    } else if (i > 0 && !langMatch) {
      errors.push(`${label}: section after "---" #${i} must begin with <!-- lang: xx -->`);
    }
    const lang = i === 0 ? (langMatch ? null : 'en') : (langMatch ? langMatch[1] : null);
    const bodyAfterTag = langMatch ? raw.slice(langMatch[0].length) : raw;

    const withoutCode = bodyAfterTag.replace(/`+[^`\n]*`+/gu, '');
    if (/<!--|-->/u.test(withoutCode)) hasComment = true;
    if (/<\/?[a-z][\w-]*(?:\s[^>]*)?\/?>/iu.test(withoutCode)) hasHtml = true;
    if (/^[ \t]*>\s*\[!/mu.test(bodyAfterTag)) hasAlert = true;
    if (/^[ \t]*\|.*\|[ \t]*$/mu.test(bodyAfterTag)
        || /^[ \t]*\|?[ \t]*:?-{3,}:?[ \t]*(?:\|[ \t]*:?-{3,}:?[ \t]*)+\|?[ \t]*$/mu.test(bodyAfterTag)) {
      hasTable = true;
    }

    const allowLegacyInstall = i === 0 && !langMatch && LEGACY_INSTALL_NOTES.has(basename(label));
    const installLines = bodyAfterTag
      .split('\n')
      .filter(rawLine => {
        const heading = rawLine.trim().match(/^#{1,6}\s+(.*)$/u);
        if (!heading) return false;
        const plain = heading[1].replace(/[*_`~]/gu, '').trim();
        return /^install\b/iu.test(plain);
      });
    if (installLines.length) {
      const singleExactLegacy = allowLegacyInstall
        && installLines.length === 1
        && installLines[0] === '## Install';
      if (!singleExactLegacy) {
        errors.push(`${label}: "## Install" sections are generated automatically and are not allowed in new or tagged release notes`);
      }
    }

    if (!lang) continue;
    if (byLang.has(lang)) {
      errors.push(`${label}: duplicate language section "${lang}"`);
      continue;
    }

    const text = langMatch
      ? bodyAfterTag.replace(/^\s*#+ .*(?:\n|$)/u, '').trim()
      : bodyAfterTag.replace(/^## Install\b[\s\S]*?(?=^## |(?![\s\S]))/mu, '').trim();
    if (langMatch && !text) {
      errors.push(`${label}: language section "${lang}" must not be empty`);
    }
    byLang.set(lang, text);
  }

  if (!byLang.get('en')) {
    errors.push(`${label}: English changelog section must not be empty`);
  }
  if (hasComment) errors.push(`${label}: HTML comments (other than section <!-- lang: xx -->) are not supported by the in-app updater`);
  if (hasHtml) errors.push(`${label}: raw HTML (e.g. <details>, <br/>) is not supported by the in-app updater`);
  if (hasAlert) errors.push(`${label}: GitHub alerts (> [!NOTE]) are not supported by the in-app updater`);
  if (hasTable) errors.push(`${label}: Markdown tables are not supported by the in-app updater`);

  return {
    en: byLang.get('en') ?? '',
    ru: byLang.get('ru') ?? null,
    errors,
  };
}

export function validateSourceNotes(markdown, label = 'release notes') {
  return parseSourceNotes(markdown, label).errors;
}

export function checkReleaseNotesDir(dir) {
  const files = readdirSync(dir).filter(name => /^v[\d.].*\.md$/u.test(name)).sort();
  if (!files.length) throw new Error(`No v*.md release notes found in ${dir}`);
  const errors = [];
  for (const name of files) {
    errors.push(...parseSourceNotes(readFileSync(join(dir, name), 'utf8'), join(dir, name)).errors);
  }
  return { files, errors };
}

function splitLead(text) {
  if (!text) return { lead: '', rest: '' };
  const sectionIndex = text.search(/^[ \t]*(?:#{1,6}|[-*]|\d+\.)\s+/mu);
  if (sectionIndex === 0) return { lead: '', rest: text };
  const blankIndex = text.indexOf('\n\n');
  const cut = [sectionIndex, blankIndex].filter(i => i > 0).sort((a, b) => a - b)[0];
  if (cut !== undefined) {
    return {
      lead: text.slice(0, cut).trim(),
      rest: text.slice(cut).trim(),
    };
  }
  return { lead: text, rest: '' };
}

export function findPreviousTag(tag, cwd = process.cwd()) {
  let output;
  try {
    output = execFileSync('git', ['tag', '--list', 'v*'], {
      cwd,
      encoding: 'utf8',
      stdio: ['ignore', 'pipe', 'pipe'],
    });
  } catch (error) {
    const detail = error.stderr?.trim() || error.message;
    throw new Error(`Failed to resolve previous git tag in ${cwd}: ${detail}`);
  }
  const tags = output
    .split(/\r?\n/u)
    .map(line => line.trim())
    .filter(candidate => /^v\d+(?:\.\d+)*(?:-[0-9A-Za-z.-]+)?$/u.test(candidate))
    .filter(candidate => compareVersions(candidate, tag) < 0)
    .sort(compareVersions);
  return tags.at(-1) ?? null;
}

export function formatChecksums(assets) {
  return `${assets.map(asset => `${asset.sha256}  ${asset.name}`).join('\n')}\n`;
}

export function renderReleaseBody({ tag, prevTag = null, repo = DEFAULT_REPO, notesMarkdown, notesLabel = 'release notes', parsedNotes = null, assets }) {
  const parsed = parsedNotes ?? parseSourceNotes(notesMarkdown, notesLabel);
  if (parsed.errors.length) throw new Error(parsed.errors.join('\n'));
  const { en, ru } = parsed;
  const { lead, rest } = splitLead(en);
  const hasWindows = assets.some(asset => asset.spec.os === 'Windows');
  const hasLinux = assets.some(asset => asset.spec.os === 'Linux');
  const baseDownloadUrl = `https://github.com/${repo}/releases/download/${encodeURIComponent(tag)}`;

  const sections = [];
  if (lead) sections.push(lead);

  // Download table grouped by OS.
  const rows = ['| OS | File | Size |', '|---|---|---|'];
  let lastOs = '';
  for (const asset of assets) {
    const osCell = asset.spec.os !== lastOs ? `**${asset.spec.os}**` : '';
    lastOs = asset.spec.os;
    const url = `${baseDownloadUrl}/${encodeURIComponent(asset.name)}`;
    const link = asset.spec.recommended ? `**[${asset.spec.label}](${url})**` : `[${asset.spec.label}](${url})`;
    rows.push(`| ${osCell} | ${link} · ${asset.spec.detail} | ${formatSize(asset.sizeBytes)} |`);
  }
  sections.push(`## Download\n\n${rows.join('\n')}`);

  if (hasWindows) {
    sections.push('Already have Plugcam on Windows? It offers the update by itself — click *Update* (to check right away: *Settings → Updates → Check now*, then *Update*).');
  }

  const noteLines = [];
  if (hasWindows) {
    noteLines.push('> **Windows:** files are not code-signed yet — if SmartScreen warns you, click *More info → Run anyway*.');
  }
  if (hasLinux) {
    noteLines.push(`> **Linux:** virtual camera requires \`v4l2loopback\` — see [Linux setup](https://github.com/${repo}#linux).`);
  }
  if (noteLines.length) {
    sections.push(`> [!NOTE]\n${noteLines.join('\n')}`);
  }

  if (rest) sections.push(rest);

  if (prevTag) {
    sections.push(`**Full changelog:** [${prevTag}...${tag}](https://github.com/${repo}/compare/${encodeURIComponent(prevTag)}...${encodeURIComponent(tag)})`);
  }

  // Collapsible SHA-256 checksums.
  const verifyCommands = [];
  if (hasLinux) verifyCommands.push('Linux: `sha256sum -c SHA256SUMS --ignore-missing`');
  const winPrimary = assets.find(asset => asset.spec.id === 'windows-installer') ?? assets.find(asset => asset.spec.os === 'Windows');
  if (winPrimary) verifyCommands.push(`Windows: \`Get-FileHash .\\${winPrimary.name}\``);

  sections.push([
    '<details>',
    '<summary>Checksums (SHA-256)</summary>',
    '',
    '```text',
    formatChecksums(assets).trimEnd(),
    '```',
    '',
    verifyCommands.join(' · '),
    '',
    '</details>',
  ].join('\n'));

  // Collapsible Russian notes.
  if (ru) {
    const ruSplit = splitLead(ru);
    const ruInstallParts = [];
    if (hasWindows) ruInstallParts.push('для Windows выберите «Installer (.exe)» в таблице выше (если Plugcam уже установлен, он предложит обновление сам — нажмите «Обновить», или «Настройки → Обновления → Проверить сейчас» и затем «Обновить»)');
    if (hasLinux) {
      const linuxFormats = [
        ['linux-deb', '`.deb` (Debian/Ubuntu/Mint)'],
        ['linux-rpm', '`.rpm` (Fedora)'],
        ['linux-appimage', 'AppImage'],
      ].filter(([id]) => assets.some(asset => asset.spec.id === id)).map(([, label]) => label);
      ruInstallParts.push(`для Linux — ${linuxFormats.join(', ')}; для виртуальной камеры нужен \`v4l2loopback\``);
    }
    const ruBlocks = [];
    if (ruSplit.lead) ruBlocks.push(ruSplit.lead);
    if (ruInstallParts.length) ruBlocks.push(`**Установка:** ${ruInstallParts.join('; ')}.`);
    if (ruSplit.rest) ruBlocks.push(ruSplit.rest);

    sections.push([
      '<details>',
      '<summary>По-русски: что нового и как установить</summary>',
      '',
      ruBlocks.join('\n\n'),
      '',
      '</details>',
    ].join('\n'));
  }

  return `${sections.join('\n\n')}\n`;
}

function parseArgs(argv) {
  const opts = { assets: [], check: false, repo: DEFAULT_REPO, releasesDir: 'docs/releases' };
  let i = 0;
  const take = flag => {
    const value = argv[++i];
    if (!value) throw new Error(`Missing value for ${flag}`);
    return value;
  };
  for (; i < argv.length; i++) {
    const arg = argv[i];
    if (arg === '--check') opts.check = true;
    else if (arg === '--tag') opts.tag = take(arg);
    else if (arg === '--prev-tag') opts.prevTag = take(arg);
    else if (arg === '--no-prev-tag') opts.noPrevTag = true;
    else if (arg === '--notes') opts.notes = take(arg);
    else if (arg === '--releases-dir') opts.releasesDir = take(arg);
    else if (arg === '--asset') opts.assets.push(take(arg));
    else if (arg === '--out') opts.out = take(arg);
    else if (arg === '--checksums') opts.checksums = take(arg);
    else if (arg === '--repo') opts.repo = take(arg);
    else throw new Error(`Unknown argument: ${arg}`);
  }
  return opts;
}

export function main(argv = process.argv.slice(2)) {
  try {
    const opts = parseArgs(argv);
    if (opts.check) {
      const { files, errors } = checkReleaseNotesDir(opts.releasesDir);
      if (errors.length) {
        for (const err of errors) console.error(`release-notes: ${err}`);
        return 1;
      }
      console.log(`release-notes:check pass (${files.length} file(s) in ${opts.releasesDir})`);
      return 0;
    }

    if (!opts.tag) throw new Error('Usage: release-notes.mjs --tag vX.Y.Z --asset <path> [--asset ...] [--out body.md] [--checksums SHA256SUMS]');
    const assets = inspectAssets(opts.assets);

    if (opts.checksums) {
      mkdirSync(dirname(resolve(opts.checksums)), { recursive: true });
      writeFileSync(opts.checksums, formatChecksums(assets), 'utf8');
    }

    if (opts.out || opts.notes || !opts.checksums) {
      const notesPath = opts.notes ?? join(opts.releasesDir, `${opts.tag}.md`);
      const notesMarkdown = readFileSync(notesPath, 'utf8');
      const parsedNotes = parseSourceNotes(notesMarkdown, notesPath);
      if (parsedNotes.errors.length) throw new Error(parsedNotes.errors.join('\n'));
      const prevTag = opts.noPrevTag ? null : (opts.prevTag ?? findPreviousTag(opts.tag));
      const body = renderReleaseBody({ tag: opts.tag, prevTag, repo: opts.repo, parsedNotes, assets });
      if (opts.out) {
        mkdirSync(dirname(resolve(opts.out)), { recursive: true });
        writeFileSync(opts.out, body, 'utf8');
      } else {
        process.stdout.write(body);
      }
    }
    return 0;
  } catch (error) {
    console.error(`release-notes: ${error.message}`);
    return 1;
  }
}

if (process.argv[1] && resolve(process.argv[1]) === fileURLToPath(import.meta.url)) {
  process.exitCode = main();
}
