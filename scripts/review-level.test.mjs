import { it } from 'node:test';
import assert from 'node:assert/strict';
import { existsSync, readFileSync } from 'node:fs';
import { dirname, join } from 'node:path';
import { fileURLToPath } from 'node:url';
import { decide, format, loadConfig, matches } from './review-level.mjs';

let root = dirname(fileURLToPath(import.meta.url));
while (!existsSync(join(root, '.agents', 'review-level.json'))) root = dirname(root);
const config = loadConfig(root);
const file = (path, status = 'M', lines = 2) => ({ path, status, lines });
const cases = [
  ['small modification', [file('src/logic.js')], {}, 'verify', true],
  ['threshold inclusive', [file('src/logic.js', 'M', 30)], {}, 'verify', true],
  ['over threshold', [file('src/logic.js', 'M', 31)], {}, 'review', true],
  ['added code', [file('src/new.py', 'A')], {}, 'review', true],
  ['deleted code', [file('src/old.py', 'D')], {}, 'review', true],
  ['deleted test', [file('src/logic.test.js', 'D')], {}, 'review', true],
  ['added tests only', [file('test_logic.py', 'A', 100)], {}, 'verify', true],
  ['inert docs', [file('docs/help.md', 'M', 100)], {}, 'verify', true],
  ['root Markdown is inert', [file('README.md', 'M', 100)], {}, 'verify', true],
  ['instructions excluded from inert', [file('AGENTS.md', 'M', 31)], {}, 'review', false],
  ['nested instructions Maxim-owned', [file('packages/a/AGENTS.md')], {}, 'verify', false],
  ['small instructions still Maxim', [file('AGENTS.md')], {}, 'verify', false],
  ['governance paths', [file('.agents/skills/delivery/SKILL.md')], {}, 'verify', false],
  ['linter config Maxim-owned', [file('.oxlintrc.json')], {}, 'verify', false],
  ['tsconfig Maxim-owned', [file('tsconfig.json')], {}, 'review', false],
  ['hook ownership', [file('.githooks/pre-push')], {}, 'verify', false],
  ['Node classifier ownership', [file('scripts/review-level.mjs')], {}, 'verify', false],
  ['Python classifier ownership', [file('scripts/review_level.py')], {}, 'verify', false],
  ['i18n gate ownership', [file('scripts/i18n-check.mjs')], {}, 'verify', false],
  ['i18n gate test ownership', [file('scripts/i18n-check.test.mjs')], {}, 'verify', false],
  ['visual gate ownership', [file('scripts/ui-visual-check.mjs')], {}, 'verify', false],
  ['visual gate test ownership', [file('scripts/ui-visual-check.test.mjs')], {}, 'verify', false],
  ['release config', [file('package.json')], {}, 'review', false],
  ['generated lock still release', [file('pnpm-lock.yaml', 'M', 999)], {}, 'review', false],
  ['Cargo manifest', [file('src-tauri/Cargo.toml')], {}, 'review', false],
  ['generated Cargo lock still release', [file('src-tauri/Cargo.lock', 'M', 999)], {}, 'review', false],
  ['verify config excluded from release', [file('verify.config.json')], {}, 'verify', false],
  ['Linux decoder', [file('src-tauri/src/decode_linux.rs')], {}, 'review', true],
  ['persisted settings', [file('src-tauri/src/settings.rs')], {}, 'review', true],
  ['secrets', [file('.env.example')], {}, 'review', false],
  ['test under risk path still triggers', [file('auth/fixture.test.js')], {}, 'review', true],
  ['persisted data', [file('migrations/001.sql')], {}, 'review', true],
  ['public contract', [file('app/src/lib/api.ts')], {}, 'review', true],
  ['network added code', [file('src/logic.js')], { 'src/logic.js': ['fetch("/api")'] }, 'review', true],
  ['Python network', [file('src/logic.py')], { 'src/logic.py': ['requests.get(url)'] }, 'review', true],
  ['test network ignored', [file('src/logic.test.js')], { 'src/logic.test.js': ['fetch("/api")'] }, 'verify', true],
  ['removed network ignored', [file('src/logic.js')], {}, 'verify', true],
  ['localhost URL', [file('src/logic.js')], { 'src/logic.js': ['// http://localhost:9000'] }, 'verify', true],
  ['localhost lookalike is external', [file('src/logic.js')], { 'src/logic.js': ['// http://localhost.evil.test'] }, 'review', true],
  ['python noqa suppression', [file('src/logic.py')], { 'src/logic.py': ['x = 1  # noqa: F401'] }, 'review', true],
  ['python whole-file ruff noqa', [file('src/logic.py')], { 'src/logic.py': ['# ruff: noqa'] }, 'review', true],
  ['ts oxlint suppression', [file('src/logic.ts')], { 'src/logic.ts': ['// oxlint-disable-next-line no-explicit-any'] }, 'review', true],
  ['ts-nocheck whole-file suppression', [file('src/logic.ts')], { 'src/logic.ts': ['// @ts-nocheck'] }, 'review', true],
  ['plain comment stays verify', [file('src/logic.ts')], { 'src/logic.ts': ['// normal explanation'] }, 'verify', true],
  ['deleted evidence even inert', [file('docs/results/proof.md', 'D')], {}, 'review', true],
];
for (const [name, files, added, level, agent] of cases) it(name, () => {
  const result = decide(files, added, config); assert.equal(result.level, level); assert.equal(result.agentMayMerge, agent);
});
it('flags outer and inner Rust lint suppressions for review', () => {
  const path = 'src-tauri/src/resources.rs';
  for (const line of ['#[allow(dead_code)]', '#![allow(dead_code)]']) {
    const result = decide([file(path)], { [path]: [line] }, config);
    assert.equal(result.level, 'review');
    assert.deepEqual(result.triggers.map(trigger => trigger.id), ['suppression']);
  }
});
it('requires visual review even for small UI and translation edits', () => {
  for (const path of ['app/src/lib/Segmented.svelte', 'app/src/app.css', 'app/src/lib/locales/ja.ts', 'app/src/lib/i18n.ts']) {
    const result = decide([file(path)], {}, config);
    assert.equal(result.level, 'review');
    assert.deepEqual(result.triggers.map(trigger => trigger.id), ['ui-visual']);
    assert.ok(format(result, 'base', 'head').some(line => line.includes('pnpm ui:visual')));
  }
});
for (const path of [
  'src-tauri/src/audio.rs',
  'src-tauri/src/vmic.rs',
  'src-tauri/src/vmic/vbcable.rs',
  'src-tauri/src/vmic_linux.rs',
  'src-tauri/src/vmic_linux/pulse.rs',
  'src-tauri/src/vmic_linux/pw.rs',
]) {
  it(`requires core pipeline review for ${path}`, () => {
    const result = decide([file(path)], {}, config);
    assert.equal(result.level, 'review');
    assert.deepEqual(result.triggers.map(trigger => trigger.id), ['core-pipeline']);
    assert.equal(result.agentMayMerge, true);
  });
}
it('keeps a similarly named non-Rust file outside core pipeline review', () => {
  const result = decide([file('src-tauri/src/vmicro.ts')], {}, config);
  assert.ok(!result.triggers.some(trigger => trigger.id === 'core-pipeline'));
});
it('canonical modules in AGENTS.md resolve to existing repo paths', () => {
  const agents = readFileSync(join(root, 'AGENTS.md'), 'utf8');
  const section = agents.match(/## Canonical modules[^\n]*\n([\s\S]*?)(?=\n## |\s*$)/u)?.[1] || '';
  const targets = [...section.matchAll(/→\s*`([^`\n]+)`/gu)].map(m => m[1]);
  assert.ok(targets.length >= 1, 'AGENTS.md must list at least one canonical module');
  for (const target of targets) assert.ok(existsSync(join(root, target)), `missing canonical module path: ${target}`);
});
it('glob exclusions override positive matches and **/ matches root', () => {
  assert.equal(matches('AGENTS.md', ['**/*.md', '!AGENTS.md']), false);
  assert.equal(matches('test_logic.py', ['**/test_*.py']), true);
  assert.equal(matches('src/logic.py', ['src/*.py']), true);
  assert.equal(matches('src/deep/logic.py', ['src/*.py']), false);
});
it('outputs the portable verdict format with trigger focus', () => {
  const lines = format(decide([file('.env.example')], {}, config), 'base', 'head');
  assert.equal(lines[0], 'review'); assert.equal(lines[1], 'range: base...head');
  assert.ok(lines.includes('focus: security review')); assert.match(lines.at(-1), /^merge: maxim/u);
});
