import { after, before, describe, it } from 'node:test';
import assert from 'node:assert/strict';
import { existsSync, mkdirSync, readFileSync, rmSync, writeFileSync } from 'node:fs';
import { join } from 'node:path';
import { captureVerification, config, git, lockHash, readStats, readVerification, recordPass, summarizeReceipts } from './verify-cache.mjs';
import { repoTemplate, runScript } from './verify-fixture.mjs';

const settings = { project: 'foundation-test', phases: [['diff:check', 'skills:check'], ['test']],
  steps: { 'diff:check': 'git diff --check', 'skills:check': 'node --version', test: 'node --version' }, lockfiles: ['package-lock.json'] };
const steps = settings.phases.flat().map(script => ({ script, code: 0, seconds: 1 }));
let template;
before(() => {
  template = repoTemplate({ '.gitignore': 'cache/\n.cache/\nignored/\n', 'package-lock.json': '{"lockfileVersion":3}\n', 'verify.config.json': JSON.stringify(settings) });
});
after(() => template.dispose());
// One repository per test, so the tests can run at the same time.
function fixture(t) {
  const root = template.clone(t), cacheDir = join(root, 'cache');
  const save = (snapshot = captureVerification(root), results = steps) => recordPass({ root, snapshot, steps: results, seconds: 2, cacheDir });
  const script = (name, ...flags) => runScript(name, flags, { cwd: root, localAppData: cacheDir });
  return { root, cacheDir, save, script };
}

describe('pass records (ported upstream cases)', { concurrency: 4 }, () => {
  it('stores exact tree/SHA/runtime/lock/results/time atomically', t => {
    const { root, cacheDir, save } = fixture(t);
    const record = save();
    assert.equal(record.tree, git(root, 'rev-parse', 'HEAD^{tree}'));
    assert.equal(record.sha, git(root, 'rev-parse', 'HEAD'));
    assert.equal(record.runtime, `node ${process.version}`);
    assert.equal(record.lockHash, lockHash(root, 'HEAD'));
    assert.equal(record.steps.length, 3); assert.equal(record.seconds, 2);
    assert.deepEqual(readVerification(root, 'HEAD', { cacheDir }), record);
    assert.deepEqual(JSON.parse(readFileSync(join(cacheDir, `${record.tree}.json`))), record);
  });
  for (const kind of ['tracked', 'staged', 'untracked']) it(`refuses ${kind} dirt`, t => {
    const { root, cacheDir, save } = fixture(t);
    writeFileSync(join(root, kind === 'untracked' ? 'new.txt' : 'package-lock.json'), 'dirty\n');
    if (kind === 'staged') git(root, 'add', '.');
    assert.equal(captureVerification(root), null); assert.equal(save(), null); assert.equal(existsSync(cacheDir), false);
  });
  it('permits ignored output', t => {
    const { root, save } = fixture(t);
    mkdirSync(join(root, 'ignored')); writeFileSync(join(root, 'ignored', 'output.log'), 'output');
    assert.ok(save());
  });
  it('refuses dirt after capture and changed HEAD even with identical tree', t => {
    const { root, save } = fixture(t);
    const snapshot = captureVerification(root);
    writeFileSync(join(root, 'new.txt'), 'dirty'); assert.equal(save(snapshot), null); rmSync(join(root, 'new.txt'));
    git(root, 'commit', '--allow-empty', '--quiet', '-m', 'changed HEAD'); assert.equal(save(snapshot), null);
  });
  it('refuses failures, missing/duplicate steps and skips', t => {
    const { save } = fixture(t);
    for (const results of [[], steps.slice(1), [steps[0], steps[0], steps[2]],
      steps.map(s => ({ ...s, code: 1 })), steps.map(s => ({ ...s, code: null, skipped: 'unavailable' }))]) assert.equal(save(undefined, results), null);
  });
  it('replaces a record and shares it only with identical trees', t => {
    const { root, cacheDir, save } = fixture(t);
    save(); const record = save(undefined, steps.map(s => ({ ...s, seconds: 3 })));
    git(root, 'commit', '--allow-empty', '--quiet', '-m', 'same tree');
    assert.deepEqual(readVerification(root, 'HEAD', { cacheDir }), record);
    writeFileSync(join(root, 'new.txt'), 'different'); git(root, 'add', '.'); git(root, 'commit', '--quiet', '-m', 'new tree');
    assert.equal(readVerification(root, 'HEAD', { cacheDir }), null);
    assert.deepEqual(readVerification(root, 'HEAD~1', { cacheDir }), record);
  });
  it('treats absent, malformed and mismatched cache entries as none', t => {
    const { root, cacheDir, save } = fixture(t);
    assert.equal(readVerification(root, 'HEAD', { cacheDir }), null);
    const record = save(), path = join(cacheDir, `${record.tree}.json`);
    for (const value of ['broken', 'null', JSON.stringify({ ...record, version: 1 }), JSON.stringify({ ...record, tree: 'wrong' }),
      JSON.stringify({ ...record, runtime: 'different' }), JSON.stringify({ ...record, lockHash: 'wrong' }),
      JSON.stringify({ ...record, steps: [] }), JSON.stringify({ ...record, steps: [null] }), JSON.stringify({ ...record, date: 'invalid' }),
      JSON.stringify({ ...record, steps: record.steps.map(s => ({ ...s, status: 'reused', from: { tree: record.tree, date: record.date } })) })]) {
      writeFileSync(path, value); assert.equal(readVerification(root, 'HEAD', { cacheDir }), null);
    }
  });
  it('accepts reuse only for steps of a scope group and keeps older receipts valid', t => {
    const { root, cacheDir, save } = fixture(t);
    writeFileSync(join(root, 'verify.config.json'), JSON.stringify({ ...settings, scope: [{ steps: ['skills:check'], unaffectedBy: ['docs/**'] }, { steps: ['test'], unaffectedBy: ['app/**'] }] }));
    git(root, 'add', '.'); git(root, 'commit', '--quiet', '-m', 'scope');
    const record = save(), from = { tree: record.tree, date: record.date };
    const reuse = (...names) => save(undefined, steps.map(s => (names.includes(s.script) ? { ...s, seconds: 0, from } : s)));
    assert.deepEqual(readVerification(root, 'HEAD', { cacheDir }), record);
    assert.ok(reuse('test')); assert.ok(reuse('skills:check', 'test')); assert.equal(reuse('diff:check'), null);
    // The format on disk before scope groups existed.
    const older = { version: 2, sha: record.sha, tree: record.tree, lockHash: record.lockHash, runtime: record.runtime, date: '2026-12-01T00:00:00.000Z', seconds: 3,
      steps: steps.map(({ script }) => ({ script, code: 0, seconds: 1, status: 'passed' })) };
    writeFileSync(join(cacheDir, `${record.tree}.json`), JSON.stringify(older));
    assert.deepEqual(readVerification(root, 'HEAD', { cacheDir }), older);
  });
  it('rejects invalid scope groups and budgets', t => {
    const { root } = fixture(t), group = { steps: ['test'], unaffectedBy: ['docs/**'] };
    const load = extra => { writeFileSync(join(root, 'verify.config.json'), JSON.stringify({ ...settings, ...extra })); return config(root); };
    assert.ok(load({ scope: [group], budgets: { test: 0.5, total: 9 } }));
    for (const scope of [group, [], [null], [{ ...group, steps: [] }], [{ ...group, steps: ['missing'] }], [{ steps: ['test'] }], [{ ...group, unaffectedBy: [] }], [group, group]])
      assert.throws(() => load({ scope }), /Invalid verify\.config\.json/u, JSON.stringify(scope));
    for (const budgets of [null, [], 5, { missing: 1 }, { test: 0 }, { test: -1 }, { test: '5' }, { total: null }])
      assert.throws(() => load({ budgets }), /Invalid verify\.config\.json/u, JSON.stringify(budgets));
  });
  it('status CLI exits 1 for none and 0 for pass', async t => {
    const { root, cacheDir, script } = fixture(t), cli = () => script('./verify-cache.mjs', 'status', 'HEAD');
    const none = await cli(); assert.equal(none.status, 1); assert.equal(none.stdout.trim(), 'none');
    recordPass({ root, snapshot: captureVerification(root), steps, seconds: 1, cacheDir: join(cacheDir, settings.project, 'verify-cache') });
    const pass = await cli(); assert.equal(pass.status, 0); assert.match(pass.stdout, /^pass [a-f0-9]+ /u);
  });
});

describe('receipt statistics', { concurrency: 4 }, () => {
  const receipt = (index, seconds, status = 'passed') => ({ version: 2, date: new Date(Date.UTC(2026, 0, index)).toISOString(), seconds,
    steps: [{ script: 'lint', seconds: seconds / 10, status: 'passed' }, { script: 'test', seconds: status === 'reused' ? 0 : seconds / 2, status }] });
  it('computes nearest-rank percentiles without the reused steps', () => {
    const records = Array.from({ length: 20 }, (_, i) => receipt(i + 1, (20 - i) * 10, i < 5 ? 'reused' : 'passed'));
    assert.deepEqual(summarizeReceipts(records), { receipts: 20, withReuse: 5, total: { n: 20, p50: 100, p95: 190 }, steps: [
      { script: 'lint', n: 20, p50: 10, p95: 19, reused: 0 }, { script: 'test', n: 15, p50: 40, p95: 75, reused: 5 }] });
    assert.deepEqual(summarizeReceipts([receipt(1, 10, 'reused')]).steps[1], { script: 'test', n: 0, p50: null, p95: null, reused: 1 });
  });
  it('reads the latest valid receipts and prints them', async t => {
    const { root, cacheDir, script } = fixture(t), folder = join(cacheDir, settings.project, 'verify-cache'), stats = (...args) => script('./verify-cache.mjs', 'stats', ...args);
    const empty = await stats(); assert.equal(empty.status, 0); assert.match(empty.stdout, /no receipts yet/u);
    mkdirSync(folder, { recursive: true });
    const good = receipt(3, 30), write = (name, value) => writeFileSync(join(folder, name), typeof value === 'string' ? value : JSON.stringify(value));
    write('a.json', good); write('b.json', receipt(1, 10)); write('c.json', receipt(2, 20, 'reused'));
    write('broken.json', '{'); write('null.json', 'null'); write('v1.json', { ...good, version: 1 }); write('date.json', { ...good, date: 'invalid' });
    write('seconds.json', { ...good, seconds: null }); write('steps.json', { ...good, steps: [null] }); write('other.txt', good);
    assert.deepEqual(readStats(root, { limit: 2, cacheDir: folder }), summarizeReceipts([good, receipt(2, 20, 'reused')]));
    const all = await stats(); assert.equal(all.status, 0, all.stderr);
    assert.match(all.stdout, /^total +20\.0s +30\.0s  n=3$/mu); assert.match(all.stdout, /^test +5\.0s +15\.0s  n=2, reused 1$/mu);
    assert.match(all.stdout, /1\/3 receipts \(33%\)/u); assert.match(all.stdout, /passing runs only/u);
    assert.match((await stats('1')).stdout, /^total .* n=1$/mu);
    for (const count of ['0', '-1', '1.5', 'many']) { const bad = await stats(count); assert.equal(bad.status, 1, count); assert.match(bad.stderr, /positive whole number/u); }
  });
});

describe('phased gate', { concurrency: 4 }, () => {
  function gate(t) {
    const repository = fixture(t);
    return { ...repository, run: (...flags) => repository.script('./verify.mjs', ...flags) };
  }
  it('records a clean run, then answers from the receipt until forced', async t => {
    const { root, run } = gate(t);
    const first = await run(); assert.equal(first.status, 0); assert.match(first.stdout, /ok\s+test/u); assert.match(first.stdout, /verify cache: pass/u);
    const again = await run(); assert.equal(again.status, 0); assert.match(again.stdout, /already passed/u); assert.doesNotMatch(again.stdout, /ok\s+test/u);
    for (const flag of ['--force', '--all']) { const forced = await run(flag); assert.equal(forced.status, 0); assert.match(forced.stdout, /ok\s+test/u); }
    assert.ok(existsSync(join(root, '.cache', 'verify', 'test.log'))); assert.equal(git(root, 'status', '--porcelain'), '');
  });
  it('runs the steps again on a dirty tree and rejects unknown options', async t => {
    const { root, run } = gate(t);
    assert.equal((await run()).status, 0);
    writeFileSync(join(root, 'new.txt'), 'dirty');
    const dirty = await run(); assert.match(dirty.stdout, /ok\s+test/u); assert.match(dirty.stdout, /not recorded/u);
    const typo = await run('--froce'); assert.equal(typo.status, 1); assert.match(typo.stderr, /Unknown option --froce/u);
  });
  it('warns over budget without failing, except beside a cargo step', async t => {
    const { root, run } = gate(t), commit = extra => {
      writeFileSync(join(root, 'verify.config.json'), JSON.stringify({ ...settings, ...extra }));
      git(root, 'add', '.'); git(root, 'commit', '--quiet', '-m', 'budgets');
    };
    const budgets = { 'skills:check': 0.001, test: 0.001, 'diff:check': 600, total: 0.001 };
    commit({ budgets });
    const slow = await run(); assert.equal(slow.status, 0, slow.stdout); assert.match(slow.stdout, /verify cache: pass/u);
    assert.deepEqual([...slow.stdout.matchAll(/^warn (\S+) \d+\.\ds over budget 0\.001s$/gmu)].map(([, name]) => name), ['skills:check', 'test', 'total']);
    commit({ budgets, phases: [['diff:check', 'skills:check'], ['test', 'build']], steps: { ...settings.steps, build: 'cargo --version' } });
    const rust = await run(); assert.equal(rust.status, 0, rust.stdout);
    assert.deepEqual([...rust.stdout.matchAll(/^warn (\S+)/gmu)].map(([, name]) => name), ['skills:check']);
  });
  it('fails closed without origin/main and skips later phases', async t => {
    const { root, cacheDir, run } = gate(t);
    git(root, 'update-ref', '-d', 'refs/remotes/origin/main');
    const result = await run(); assert.equal(result.status, 1); assert.match(result.stdout, /FAIL diff:check/u); assert.match(result.stdout, /- test skipped/u);
    assert.equal(readVerification(root, 'HEAD', { cacheDir }), null);
  });
  it('shows only the failed tail and never records a failed phase', async t => {
    const { root, cacheDir, run } = gate(t), failing = structuredClone(settings);
    failing.steps['skills:check'] = 'node -e "for(let i=0;i<80;i++)console.log(i);process.exit(7)"';
    writeFileSync(join(root, 'verify.config.json'), JSON.stringify(failing));
    git(root, 'add', '.'); git(root, 'commit', '--quiet', '-m', 'failing command');
    const result = await run(); assert.equal(result.status, 1); assert.match(result.stdout, /earlier lines/u); assert.match(result.stdout, /- test skipped/u);
    assert.equal(readVerification(root, 'HEAD', { cacheDir }), null);
  });
});
