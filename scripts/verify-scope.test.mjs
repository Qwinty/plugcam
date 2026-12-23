import { after, before, describe, it } from 'node:test';
import assert from 'node:assert/strict';
import { existsSync, mkdirSync, readFileSync, readdirSync, rmSync, statSync, writeFileSync } from 'node:fs';
import { dirname, join, relative, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';
import { config, git, readVerification } from './verify-cache.mjs';
import { repoTemplate, runScript } from './verify-fixture.mjs';
import { matches } from './review-level.mjs';
import { cargoJobs } from './verify-scope.mjs';

const here = dirname(fileURLToPath(import.meta.url)), repo = join(here, '..');

describe('scoped and fail-fast runs', { concurrency: 4 }, () => {
  const settings = {
    project: 'scope-test', phases: [['diff:check', 'skills:check'], ['test', 'slow']],
    steps: { 'diff:check': 'git diff --check', 'skills:check': 'node --version', test: 'node step.cjs test', slow: 'node step.cjs slow' },
    lockfiles: ['package-lock.json'], scope: [{ steps: ['slow'], unaffectedBy: ['docs/**', '!docs/input.txt'] }],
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
  let template;
  before(() => {
    template = repoTemplate({ '.gitignore': 'ignored/\n.cache/\n', 'step.cjs': step, 'package-lock.json': '{}\n', 'verify.config.json': JSON.stringify(settings) });
  });
  after(() => template.dispose());
  // One repository per test, so the tests can run at the same time.
  function fixture(t) {
    const root = template.clone(t), local = join(root, 'ignored', 'local');
    mkdirSync(join(root, 'ignored'));
    const run = (...flags) => runScript('./verify.mjs', flags, { cwd: root, localAppData: local });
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
  it('judges each scope group on its own', async t => {
    const { root, run, receipt, ran, commit } = fixture(t);
    // `build` stands for the Rust group: a reused cargo step leaves the budgets of its phase in force.
    commit('verify.config.json', JSON.stringify({ ...settings, phases: [['diff:check', 'skills:check'], ['build', 'test', 'slow']],
      steps: { ...settings.steps, build: 'cargo --version' }, budgets: { test: 0.001, slow: 0.001 },
      scope: [{ steps: ['build', 'slow'], unaffectedBy: ['docs/**', 'app/**'] }, { steps: ['test'], unaffectedBy: ['docs/**', 'src/**'] }] }));
    git(root, 'update-ref', 'refs/remotes/origin/main', 'HEAD');
    const full = await run(); assert.equal(full.status, 0, full.stdout); assert.doesNotMatch(full.stdout, /^warn /mu);
    const base = receipt(); ran();

    commit('app/main.ts');
    const frontend = await run(); assert.equal(frontend.status, 0, frontend.stdout); assert.equal(ran(), 'test start\ntest end\n');
    assert.match(frontend.stdout, /^verify scope: reuse build, slow \(no changed path can affect build, slow\)$/mu);
    assert.match(frontend.stdout, /^verify scope: run test \(app\/main\.ts may affect test\)$/mu);
    assert.match(frontend.stdout, /^warn test .* over budget/mu); assert.doesNotMatch(frontend.stdout, /^warn slow/mu);
    assert.deepEqual(receipt().steps.map(({ script, status }) => [script, status]).filter(([, status]) => status === 'reused'), [['build', 'reused'], ['slow', 'reused']]);
    assert.deepEqual(receipt().steps.find(({ script }) => script === 'slow').from, { tree: base.tree, date: base.date });

    git(root, 'reset', '--quiet', '--hard', 'origin/main'); commit('src/lib.rs');
    const rust = await run(); assert.equal(rust.status, 0, rust.stdout); assert.equal(ran(), 'slow start\nslow end\n');
    assert.match(rust.stdout, /^verify scope: run build, slow /mu); assert.match(rust.stdout, /^verify scope: reuse test /mu);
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
    const result = await run(); assert.equal(result.status, 0, result.stdout); assert.match(result.stdout, /verify scope: run slow \(.* may affect slow\)/u); assert.match(ran(), /slow end/u);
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
  const { scope } = config(repo), rust = scope.find(({ steps }) => steps.includes('test')), types = scope.find(({ steps }) => steps.includes('typecheck'));
  const affects = (path, group = rust) => !matches(path, group.unaffectedBy);
  it('always runs the gate tests and reruns every group for shared configuration', () => {
    assert.deepEqual(scope.map(({ steps }) => steps), [['rust:lint', 'test'], ['typecheck']]);
    for (const path of ['verify.config.json', 'scripts/verify.mjs', 'scripts/verify-cache.mjs', 'scripts/verify-scope.mjs', 'scripts/review-level.mjs',
      'package.json', 'pnpm-lock.yaml', '.gitattributes', '.gitignore', 'new-folder/file']) for (const group of scope) assert.ok(affects(path, group), `${path}: ${group.steps}`);
  });
  it('runs the typecheck for frontend, compiler config and release note changes only', () => {
    for (const path of ['app/src/App.svelte', 'app/src/lib/api.ts', 'app/src/env.d.ts', 'app/index.html', 'tsconfig.json', 'vite.config.ts', 'svelte.config.js',
      'pnpm-workspace.yaml', 'docs/releases/v0.6.0.md']) assert.ok(affects(path, types), path);
    for (const path of ['src-tauri/src/frame.rs', 'vcam/mf/include/plugcam_mf_abi.h', 'tests/fixtures/oneplus11r-list-cameras.txt', 'docs/agents/release.md',
      'README.md', 'app/src/lib/status.test.mjs', 'app/src/lib/crop-cases.json', 'scripts/build-site.mjs']) assert.ok(!affects(path, types), path);
  });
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
  /** Files outside src-tauri that the crate reads. */
  function crateInputs() {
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
    return found;
  }
  /** Files the frontend refers to, with one new file for each glob. */
  function frontendInputs() {
    const app = join(repo, 'app', 'src'), found = new Set(), name = path => relative(repo, path).replaceAll('\\', '/');
    const isFile = path => existsSync(path) && statSync(path).isFile();
    for (const entry of readdirSync(app, { recursive: true })) {
      const file = join(app, entry);
      if (!/\.(?:ts|svelte|js)$/u.test(entry) || /\.test\./u.test(entry)) continue;
      const source = readFileSync(file, 'utf8'), at = path => resolve(dirname(file), path);
      for (const [, path] of source.matchAll(/\b(?:from|import)\s*\(?\s*["'](\.[^"'?]+)[^"']*["']/gu)) {
        const target = ['', '.ts', '.js', '.d.ts', '/index.ts', '/index.js'].map(suffix => at(path) + suffix).find(isFile);
        assert.ok(target, `${name(file)}: cannot resolve ${path}`); found.add(name(target));
      }
      for (const [, path] of source.matchAll(/\bnew URL\(\s*["'`](\.[^"'`?#]+)/gu)) found.add(name(at(path)));
      for (const [, patterns] of source.matchAll(/\bimport\.meta\.glob(?:<[^(]*>)?\(\s*(\[[^\]]*\]|["'`][^"'`]+["'`])/gu)) for (const [, path] of patterns.matchAll(/["'`](\.[^"'`]+)["'`]/gu)) {
        const pattern = name(at(path)), folder = pattern.slice(0, pattern.search(/[^/]*\*/u));
        // Files that match today, and one that somebody adds tomorrow.
        for (const child of readdirSync(join(repo, folder), { recursive: true })) { const target = name(join(repo, folder, child)); if (matches(target, [pattern])) found.add(target); }
        found.add(pattern.replace(/\*+/gu, 'new'));
      }
    }
    for (const known of ['app/src/lib/api.ts', 'app/src/lib/cropEdit.svelte.ts', 'docs/releases/v0.1.0.md', 'docs/releases/vnew.md']) assert.ok(found.has(known), `scan missed ${known}`);
    return found;
  }
  it('runs Rust for every file the crate reads from outside src-tauri', () => {
    for (const path of crateInputs()) assert.ok(affects(path), `${path} is read by the crate but listed in scope.unaffectedBy`);
  });
  it('runs the typecheck for every file the frontend refers to', () => {
    for (const path of frontendInputs()) assert.ok(affects(path, types), `${path} is used by the frontend but listed in unaffectedBy of typecheck`);
  });
  it('builds the installer in GitHub Actions for every file that can change it', () => {
    const workflow = readFileSync(join(repo, '.github', 'workflows', 'build.yml'), 'utf8').replaceAll('\r\n', '\n');
    const filter = event => {
      const block = workflow.match(new RegExp(`^  ${event}:\\n(?:    .*\\n)*?    paths:\\n((?:      - .*\\n)+)`, 'mu'));
      assert.ok(block, `${event} has no paths filter`);
      return block[1].trimEnd().split('\n').map(line => line.trim().replace(/^- '(.+)'$/u, '$1'));
    };
    const patterns = filter('push');
    assert.ok(patterns.length); assert.deepEqual(filter('pull_request'), patterns);
    // GitHub reads the patterns in order and the last match wins, unlike `matches`, where any `!` match excludes.
    const builds = path => patterns.reduce((included, pattern) => matches(path, [pattern.replace(/^!/u, '')]) ? !pattern.startsWith('!') : included, false);
    for (const path of [...crateInputs(), ...frontendInputs(), 'docs/releases/v0.6.0.md', 'LICENSE', 'THIRD_PARTY_NOTICES.md', 'app/src/lib/crop-cases.json',
      'src-tauri/src/main.rs', 'vcam/mf/include/plugcam_mf_abi.h', 'package.json', '.github/workflows/build.yml']) assert.ok(builds(path), `${path} must trigger build.yml`);
    for (const path of ['README.md', 'docs/index.html', 'docs/agents/release.md', 'docs/readme/README.ru.md', 'AGENTS.md', 'CODING_STANDARDS.md', 'CLAUDE.md',
      'CONTRIBUTING.md', 'SECURITY.md', '.agents/review-level.json']) assert.ok(!builds(path), `${path} must not trigger build.yml`);
  });
});
