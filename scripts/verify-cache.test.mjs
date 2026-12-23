import { afterEach, beforeEach, describe, it } from 'node:test';
import assert from 'node:assert/strict';
import { spawnSync } from 'node:child_process';
import { existsSync, mkdtempSync, mkdirSync, readFileSync, rmSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { fileURLToPath } from 'node:url';
import { captureVerification, git, lockHash, readVerification, recordPass } from './verify-cache.mjs';

let root, cacheDir;
const settings = { project: 'foundation-test', phases: [['diff:check', 'skills:check'], ['test']],
  steps: { 'diff:check': 'git diff --check', 'skills:check': 'node --version', test: 'node --version' }, lockfiles: ['package-lock.json'] };
const steps = settings.phases.flat().map(script => ({ script, code: 0, seconds: 1 }));
const save = (snapshot = captureVerification(root), results = steps) => recordPass({ root, snapshot, steps: results, seconds: 2, cacheDir });
beforeEach(() => {
  root = mkdtempSync(join(tmpdir(), 'foundation-cache-')); cacheDir = join(root, 'cache');
  git(root, 'init', '--quiet', '-b', 'main');
  git(root, 'config', 'user.name', 'Gate Test'); git(root, 'config', 'user.email', 'gate@example.invalid');
  git(root, 'config', 'core.autocrlf', 'false');
  writeFileSync(join(root, '.gitignore'), 'cache/\n.cache/\nignored/\n');
  writeFileSync(join(root, 'package-lock.json'), '{"lockfileVersion":3}\n');
  writeFileSync(join(root, 'verify.config.json'), JSON.stringify(settings));
  git(root, 'add', '.'); git(root, 'commit', '--quiet', '-m', 'initial');
  git(root, 'update-ref', 'refs/remotes/origin/main', 'HEAD');
});
afterEach(() => rmSync(root, { recursive: true, force: true }));

describe('pass records (ported upstream cases)', () => {
  it('stores exact tree/SHA/runtime/lock/results/time atomically', () => {
    const record = save();
    assert.equal(record.tree, git(root, 'rev-parse', 'HEAD^{tree}'));
    assert.equal(record.sha, git(root, 'rev-parse', 'HEAD'));
    assert.equal(record.runtime, `node ${process.version}`);
    assert.equal(record.lockHash, lockHash(root, 'HEAD'));
    assert.equal(record.steps.length, 3); assert.equal(record.seconds, 2);
    assert.deepEqual(readVerification(root, 'HEAD', { cacheDir }), record);
    assert.deepEqual(JSON.parse(readFileSync(join(cacheDir, `${record.tree}.json`))), record);
  });
  for (const kind of ['tracked', 'staged', 'untracked']) it(`refuses ${kind} dirt`, () => {
    writeFileSync(join(root, kind === 'untracked' ? 'new.txt' : 'package-lock.json'), 'dirty\n');
    if (kind === 'staged') git(root, 'add', '.');
    assert.equal(captureVerification(root), null); assert.equal(save(), null); assert.equal(existsSync(cacheDir), false);
  });
  it('permits ignored output', () => {
    mkdirSync(join(root, 'ignored')); writeFileSync(join(root, 'ignored', 'output.log'), 'output');
    assert.ok(save());
  });
  it('refuses dirt after capture and changed HEAD even with identical tree', () => {
    const snapshot = captureVerification(root);
    writeFileSync(join(root, 'new.txt'), 'dirty'); assert.equal(save(snapshot), null); rmSync(join(root, 'new.txt'));
    git(root, 'commit', '--allow-empty', '--quiet', '-m', 'changed HEAD'); assert.equal(save(snapshot), null);
  });
  it('refuses failures, missing/duplicate steps and skips', () => {
    for (const results of [[], steps.slice(1), [steps[0], steps[0], steps[2]],
      steps.map(s => ({ ...s, code: 1 })), steps.map(s => ({ ...s, code: null, skipped: 'unavailable' }))]) assert.equal(save(undefined, results), null);
  });
  it('replaces a record and shares it only with identical trees', () => {
    save(); const record = save(undefined, steps.map(s => ({ ...s, seconds: 3 })));
    git(root, 'commit', '--allow-empty', '--quiet', '-m', 'same tree');
    assert.deepEqual(readVerification(root, 'HEAD', { cacheDir }), record);
    writeFileSync(join(root, 'new.txt'), 'different'); git(root, 'add', '.'); git(root, 'commit', '--quiet', '-m', 'new tree');
    assert.equal(readVerification(root, 'HEAD', { cacheDir }), null);
    assert.deepEqual(readVerification(root, 'HEAD~1', { cacheDir }), record);
  });
  it('treats absent, malformed and mismatched cache entries as none', () => {
    assert.equal(readVerification(root, 'HEAD', { cacheDir }), null);
    const record = save(), path = join(cacheDir, `${record.tree}.json`);
    for (const value of ['broken', 'null', JSON.stringify({ ...record, version: 1 }), JSON.stringify({ ...record, tree: 'wrong' }),
      JSON.stringify({ ...record, runtime: 'different' }), JSON.stringify({ ...record, lockHash: 'wrong' }),
      JSON.stringify({ ...record, steps: [] }), JSON.stringify({ ...record, steps: [null] }), JSON.stringify({ ...record, date: 'invalid' }),
      JSON.stringify({ ...record, steps: record.steps.map(s => ({ ...s, status: 'reused', from: { tree: record.tree, date: record.date } })) })]) {
      writeFileSync(path, value); assert.equal(readVerification(root, 'HEAD', { cacheDir }), null);
    }
  });
  it('status CLI exits 1 for none and 0 for pass', () => {
    const cli = () => spawnSync(process.execPath, [fileURLToPath(new URL('./verify-cache.mjs', import.meta.url)), 'status', 'HEAD'], {
      cwd: root, encoding: 'utf8', env: { ...process.env, LOCALAPPDATA: cacheDir } });
    assert.equal(cli().status, 1); assert.equal(cli().stdout.trim(), 'none');
    recordPass({ root, snapshot: captureVerification(root), steps, seconds: 1, cacheDir: join(cacheDir, settings.project, 'verify-cache') });
    assert.equal(cli().status, 0); assert.match(cli().stdout, /^pass [a-f0-9]+ /u);
  });
});

describe('phased gate', () => {
  const run = (...flags) => spawnSync(process.execPath, [fileURLToPath(new URL('./verify.mjs', import.meta.url)), ...flags], {
    cwd: root, encoding: 'utf8', env: { ...process.env, LOCALAPPDATA: cacheDir } });
  it('records a clean run, then answers from the receipt until forced', () => {
    const first = run(); assert.equal(first.status, 0); assert.match(first.stdout, /ok\s+test/u); assert.match(first.stdout, /verify cache: pass/u);
    const again = run(); assert.equal(again.status, 0); assert.match(again.stdout, /already passed/u); assert.doesNotMatch(again.stdout, /ok\s+test/u);
    for (const flag of ['--force', '--all']) { const forced = run(flag); assert.equal(forced.status, 0); assert.match(forced.stdout, /ok\s+test/u); }
    assert.ok(existsSync(join(root, '.cache', 'verify', 'test.log'))); assert.equal(git(root, 'status', '--porcelain'), '');
  });
  it('runs the steps again on a dirty tree and rejects unknown options', () => {
    assert.equal(run().status, 0);
    writeFileSync(join(root, 'new.txt'), 'dirty');
    const dirty = run(); assert.match(dirty.stdout, /ok\s+test/u); assert.match(dirty.stdout, /not recorded/u);
    const typo = run('--froce'); assert.equal(typo.status, 1); assert.match(typo.stderr, /Unknown option --froce/u);
  });
  it('fails closed without origin/main and skips later phases', () => {
    git(root, 'update-ref', '-d', 'refs/remotes/origin/main');
    const result = run(); assert.equal(result.status, 1); assert.match(result.stdout, /FAIL diff:check/u); assert.match(result.stdout, /- test skipped/u);
    assert.equal(readVerification(root, 'HEAD', { cacheDir }), null);
  });
  it('shows only the failed tail and never records a failed phase', () => {
    settings.steps['skills:check'] = 'node -e "for(let i=0;i<80;i++)console.log(i);process.exit(7)"';
    writeFileSync(join(root, 'verify.config.json'), JSON.stringify(settings));
    git(root, 'add', '.'); git(root, 'commit', '--quiet', '-m', 'failing command');
    const result = run(); assert.equal(result.status, 1); assert.match(result.stdout, /earlier lines/u); assert.match(result.stdout, /- test skipped/u);
    assert.equal(readVerification(root, 'HEAD', { cacheDir }), null);
    settings.steps['skills:check'] = 'node --version';
  });
});
