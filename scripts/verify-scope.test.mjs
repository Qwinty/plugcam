import { describe, it } from 'node:test';
import assert from 'node:assert/strict';
import { spawn } from 'node:child_process';
import { existsSync, mkdtempSync, mkdirSync, readFileSync, readdirSync, rmSync, statSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { dirname, join, relative, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';
import { config, git, readVerification } from './verify-cache.mjs';
import { matches } from './review-level.mjs';
import { cargoJobs } from './verify-scope.mjs';

const here = dirname(fileURLToPath(import.meta.url)), repo = join(here, '..');

describe('scoped and fail-fast runs', { concurrency: 4 }, () => {
  const settings = {
    project: 'scope-test', phases: [['diff:check', 'skills:check'], ['test', 'slow']],
    steps: { 'diff:check': 'git diff --check', 'skills:check': 'node --version', test: 'node step.cjs test', slow: 'node step.cjs slow' },
    lockfiles: ['package-lock.json'], scope: { steps: ['slow'], unaffectedBy: ['docs/**', '!docs/input.txt'] },
  };
  // Each step logs its start and end, so a test sees what ran and what was stopped: a step that
  // outlived its cancellation would hold the gate's pipe open until it logged its end.
  const step = `const fs = require('node:fs'), name = process.argv[2], log = text => fs.appendFileSync('ignored/ran.log', name + text + '\\n');
log(' start');
const wait = fs.existsSync('ignored/' + name + '.wait') ? 120000 : 0;
if (fs.existsSync('ignored/' + name + '.fail')) {
  const poll = setInterval(() => { if (fs.readFileSync('ignored/ran.log', 'utf8').includes('slow start')) { clearInterval(poll); process.exit(3); } }, 20);
} else setTimeout(() => log(' end'), wait);
`;
  // One repository per test, so the tests can run at the same time.
  function fixture(t) {
    const root = mkdtempSync(join(tmpdir(), 'plugcam-scope-')), local = join(root, 'ignored', 'local');
    t.after(() => rmSync(root, { recursive: true, force: true, maxRetries: 10, retryDelay: 100 }));
    git(root, 'init', '--quiet', '-b', 'main');
    git(root, 'config', 'user.name', 'Gate Test'); git(root, 'config', 'user.email', 'gate@example.invalid');
    git(root, 'config', 'core.autocrlf', 'false');
    mkdirSync(join(root, 'ignored'));
    writeFileSync(join(root, '.gitignore'), 'ignored/\n.cache/\n'); writeFileSync(join(root, 'step.cjs'), step);
    writeFileSync(join(root, 'package-lock.json'), '{}\n'); writeFileSync(join(root, 'verify.config.json'), JSON.stringify(settings));
    git(root, 'add', '.'); git(root, 'commit', '--quiet', '-m', 'initial');
    git(root, 'update-ref', 'refs/remotes/origin/main', 'HEAD');
    const run = (...flags) => new Promise((done, fail) => {
      const child = spawn(process.execPath, [join(here, 'verify.mjs'), ...flags], { cwd: root, env: { ...process.env, LOCALAPPDATA: local } });
      let stdout = '';
      child.stdout.setEncoding('utf8').on('data', chunk => { stdout += chunk; }); child.stderr.resume();
      child.on('error', fail); child.on('close', status => done({ status, stdout }));
    });
    const receipt = () => readVerification(root, 'HEAD', { cacheDir: join(local, settings.project, 'verify-cache') });
    const ran = () => { const log = join(root, 'ignored', 'ran.log'), text = existsSync(log) ? readFileSync(log, 'utf8') : ''; rmSync(log, { force: true }); return text; };
    const commit = (path, text = 'changed\n') => {
      mkdirSync(dirname(join(root, path)), { recursive: true }); writeFileSync(join(root, path), text);
      git(root, 'add', '.'); git(root, 'commit', '--quiet', '-m', path);
    };
    return { root, run, receipt, ran, commit };
  }
  it('reuses an unaffected step from the merge-base and records where it ran', async t => {
    const { root, run, receipt, ran, commit } = fixture(t);
    assert.equal((await run()).status, 0);
    const base = receipt(); ran();
    git(root, 'checkout', '--quiet', '--detach'); commit('docs/guide.md');
    const result = await run(); assert.equal(result.status, 0, result.stdout); assert.match(result.stdout, /slow reused from tree/u);
    assert.equal(ran(), 'test start\ntest end\n');
    const { status, from } = receipt().steps.find(({ script }) => script === 'slow');
    assert.equal(status, 'reused'); assert.deepEqual(from, { tree: base.tree, date: base.date });

    // A merged docs change becomes the next base; the origin stays the tree where the step ran.
    git(root, 'update-ref', 'refs/remotes/origin/main', 'HEAD'); commit('docs/second.md');
    assert.equal((await run()).status, 0); assert.deepEqual(receipt().steps.find(({ script }) => script === 'slow').from, from);
    ran(); assert.equal((await run('--all')).status, 0); assert.match(ran(), /slow end/u);
    assert.equal(receipt().steps.find(({ script }) => script === 'slow').status, 'passed');
  });
  for (const [name, change] of [
    ['an affecting path', ({ commit }) => commit('src/lib.rs')],
    ['an excluded path in an unaffected folder', ({ commit }) => commit('docs/input.txt')],
    ['a file moved out of an affecting folder', async ({ root, commit, run, ran }) => {
      commit('src/lib.rs'); git(root, 'update-ref', 'refs/remotes/origin/main', 'HEAD'); assert.equal((await run()).status, 0); ran();
      mkdirSync(join(root, 'docs')); git(root, 'mv', 'src/lib.rs', 'docs/lib.rs'); git(root, 'commit', '--quiet', '-m', 'move');
    }],
    ['an untracked affecting file', ({ root, commit }) => { commit('docs/guide.md'); writeFileSync(join(root, 'new.rs'), ''); }],
  ]) it(`runs every step for ${name}`, async t => {
    const repository = fixture(t), { run, ran } = repository;
    assert.equal((await run()).status, 0); ran();
    await change(repository);
    const result = await run(); assert.equal(result.status, 0, result.stdout); assert.match(result.stdout, /every step \(.* may affect slow\)/u); assert.match(ran(), /slow end/u);
  });
  it('runs every step when the merge-base has no pass', async t => {
    const { run, ran, commit } = fixture(t);
    commit('docs/guide.md');
    const result = await run(); assert.equal(result.status, 0); assert.match(result.stdout, /no verify pass for the merge-base/u); assert.match(ran(), /slow end/u);
  });
  it('runs every step and fails when origin/main is missing', async t => {
    const { root, run, receipt, commit } = fixture(t);
    assert.equal((await run()).status, 0); commit('docs/guide.md'); git(root, 'update-ref', '-d', 'refs/remotes/origin/main');
    const result = await run('--no-fail-fast'); assert.equal(result.status, 1);
    assert.match(result.stdout, /every step \(cannot resolve/u); assert.match(result.stdout, /FAIL diff:check/u); assert.equal(receipt(), null);
  });
  it('stops running siblings on the first failure', async t => {
    const { root, run, receipt, ran } = fixture(t);
    writeFileSync(join(root, 'ignored', 'test.fail'), ''); writeFileSync(join(root, 'ignored', 'slow.wait'), '');
    const result = await run(); assert.equal(result.status, 1);
    assert.match(result.stdout, /FAIL test .*\(exit 3\)/u); assert.match(result.stdout, /- slow cancelled/u);
    assert.doesNotMatch(ran(), /slow end/u); assert.equal(receipt(), null);
  });
  it('lets siblings finish with --no-fail-fast', async t => {
    const { root, run, receipt, ran } = fixture(t);
    writeFileSync(join(root, 'ignored', 'test.fail'), '');
    const result = await run('--no-fail-fast'); assert.equal(result.status, 1); assert.match(result.stdout, /ok\s+slow/u); assert.match(ran(), /slow end/u); assert.equal(receipt(), null);
  });
});

it('splits the cores between parallel cargo steps by share', () => {
  const settings = { steps: { lint: 'cargo clippy', test: 'cargo test', gate: 'node --test' }, cargoShares: { test: 3 } };
  assert.deepEqual(cargoJobs(['lint', 'test', 'gate'], settings, 16), { lint: 4, test: 12 });
  assert.deepEqual(cargoJobs(['lint', 'test'], { steps: settings.steps }, 16), { lint: 8, test: 8 });
  assert.deepEqual(cargoJobs(['lint', 'test'], settings, 2), { lint: 1, test: 1 });
  assert.deepEqual(cargoJobs(['test', 'gate'], settings, 16), {});
});

describe('Plugcam scope', () => {
  const { scope } = config(repo), affects = path => !matches(path, scope.unaffectedBy);
  it('runs Rust for Rust, Tauri, fixtures, native camera and gate changes', () => {
    for (const path of ['src-tauri/src/frame.rs', 'src-tauri/Cargo.lock', 'src-tauri/tauri.conf.json', 'src-tauri/capabilities/default.json',
      'tests/fixtures/oneplus11r-list-cameras.txt', 'vcam/mf/include/plugcam_mf_abi.h', 'app/src/lib/crop-cases.json', 'package.json', 'pnpm-lock.yaml',
      'verify.config.json', 'scripts/verify.mjs', 'scripts/verify-scope.mjs', 'scripts/review-level.mjs', '.githooks/pre-push', '.gitattributes',
      'rust-toolchain.toml', '.cargo/config.toml', 'LICENSE', 'THIRD_PARTY_NOTICES.md', 'new-folder/file']) assert.ok(affects(path), path);
  });
  it('skips Rust for docs, site, frontend and other script changes', () => {
    for (const path of ['docs/agents/linux-wsl.md', 'docs/de/index.html', 'README.md', 'app/src/lib/locales/de.ts', 'app/src/App.svelte',
      'scripts/release-notes.mjs', 'scripts/site-locales/en.mjs']) assert.ok(!affects(path), path);
  });
  it('runs Rust for every file the crate reads from outside src-tauri', () => {
    const crate = join(repo, 'src-tauri'), found = new Set();
    const add = path => { const name = relative(repo, path).replaceAll('\\', '/'); if (!name.startsWith('src-tauri/')) found.add(existsSync(path) && statSync(path).isDirectory() ? `${name}/file` : name); };
    const sources = ['src', 'tests', 'examples'].flatMap(folder => readdirSync(join(crate, folder), { recursive: true }).map(name => join(crate, folder, name)));
    for (const file of [join(crate, 'build.rs'), ...sources]) {
      if (!file.endsWith('.rs')) continue;
      const source = readFileSync(file, 'utf8');
      for (const [, path] of source.matchAll(/include(?:_str|_bytes)?!\(\s*"([^"]+)"/gu)) add(resolve(dirname(file), path));
      for (const line of source.split('\n').filter(text => text.includes('CARGO_MANIFEST_DIR')))
        for (const [, path] of line.matchAll(/"[\\/]?(\.\.[\\/][^"]+)"/gu)) add(resolve(crate, path.replaceAll('\\', '/')));
    }
    for (const path of Object.keys(JSON.parse(readFileSync(join(crate, 'tauri.conf.json'), 'utf8')).bundle.resources)) add(resolve(crate, path));
    for (const known of ['app/src/lib/crop-cases.json', 'vcam/mf/include/plugcam_mf_abi.h', 'tests/fixtures/file']) assert.ok(found.has(known), `scan missed ${known}`);
    for (const path of found) assert.ok(affects(path), `${path} is read by the crate but listed in scope.unaffectedBy`);
  });
});
