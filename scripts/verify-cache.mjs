#!/usr/bin/env node
// Adapted from the tree-hash pass-record contract in scripts/verifyCache.mjs.
// A local guard rail, not proof: this is neither signed nor an installed-dependency fingerprint.
import { execFileSync } from 'node:child_process';
import { createHash, randomUUID } from 'node:crypto';
import { mkdirSync, readFileSync, readdirSync, renameSync, rmSync, writeFileSync } from 'node:fs';
import { homedir } from 'node:os';
import { join, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';

export const git = (root, ...args) => execFileSync('git', args, { cwd: root, encoding: 'utf8', stdio: ['ignore', 'pipe', 'pipe'] }).trim();
const strings = value => Array.isArray(value) && value.length > 0 && value.every(item => typeof item === 'string' && item.trim());
const plainObject = value => value !== null && typeof value === 'object' && !Array.isArray(value);
const scopedSteps = scope => (scope ?? []).flatMap(({ steps }) => steps);
// A group's `steps` may be reused from the merge-base when every changed path matches its `unaffectedBy`.
const validScope = ({ scope, phases }) => scope === undefined || (Array.isArray(scope) && scope.length > 0 &&
  scope.every(group => strings(group?.steps) && group.steps.every(step => phases.flat().includes(step)) && strings(group.unaffectedBy)) &&
  new Set(scopedSteps(scope)).size === scopedSteps(scope).length);
// Seconds a step, or the whole run as `total`, may take before the gate prints a warning.
const validBudgets = ({ budgets, phases }) => budgets === undefined || (plainObject(budgets) &&
  Object.entries(budgets).every(([step, limit]) => (step === 'total' || phases.flat().includes(step)) && Number.isFinite(limit) && limit > 0));
// Relative core shares for `cargo` steps that run at the same time; a step without one counts as 1.
const validShares = ({ cargoShares, phases }) => cargoShares === undefined || (plainObject(cargoShares) &&
  Object.entries(cargoShares).every(([step, share]) => phases.flat().includes(step) && Number.isInteger(share) && share > 0));
export function config(root) {
  const value = JSON.parse(readFileSync(join(root, 'verify.config.json'), 'utf8'));
  if (!value || typeof value.project !== 'string' || !/^[a-zA-Z0-9][a-zA-Z0-9._-]*$/u.test(value.project) ||
      !Array.isArray(value.phases) || !value.phases.length ||
      !value.phases.every(phase => Array.isArray(phase) && phase.length && phase.every(step =>
        typeof step === 'string' && /^[\w:.-]+$/u.test(step) && typeof value.steps?.[step] === 'string' && value.steps[step].trim())) ||
      new Set(value.phases.flat()).size !== value.phases.flat().length ||
      !value.phases.flat().includes('diff:check') || !value.phases.flat().includes('skills:check') ||
      !Array.isArray(value.lockfiles) || !value.lockfiles.every(path => typeof path === 'string' && path && !path.startsWith('-') && !path.includes('..') && !/[:\\*?<>]/u.test(path) && !path.startsWith('/')) ||
      (value.toolchains !== undefined && !strings(value.toolchains)) || !validScope(value) || !validShares(value) || !validBudgets(value)) {
    throw new Error('Invalid verify.config.json; set project, unique nonempty phases including diff:check and skills:check, commands, committed lockfile paths, and optional toolchains, cargoShares, budgets and scope groups');
  }
  return value;
}
export const cacheDirectory = root => join(process.env.LOCALAPPDATA || join(homedir(), '.cache'), config(root).project, 'verify-cache');
export function lockHash(root, sha) {
  const hash = createHash('sha256');
  for (const path of [...config(root).lockfiles].sort()) {
    hash.update(path).update('\0').update(execFileSync('git', ['show', `${sha}:${path}`], { cwd: root, stdio: ['ignore', 'pipe', 'pipe'] })).update('\0');
  }
  return hash.digest('hex');
}
/** Node and the configured toolchains: a pass under another compiler proves nothing about this one. */
export function runtime(root) {
  return [`node ${process.version}`, ...(config(root).toolchains ?? []).map(command => {
    const [program, ...args] = command.split(' ');
    return execFileSync(program, args, { cwd: root, encoding: 'utf8', stdio: ['ignore', 'pipe', 'pipe'] }).trim();
  })].join('; ');
}
export function captureVerification(root) {
  if (git(root, 'status', '--porcelain=v1', '-z', '--untracked-files=all')) return null;
  const [sha, tree] = git(root, 'rev-parse', 'HEAD', 'HEAD^{tree}').split('\n');
  return { sha, tree, lockHash: lockHash(root, sha), runtime: runtime(root) };
}
function successfulSteps(root, steps) {
  const { phases, scope } = config(root), names = phases.flat(), reusable = scopedSteps(scope);
  const passed = step => step.status === 'passed' && step.from === undefined;
  const reused = step => step.status === 'reused' && reusable.includes(step.script) &&
    /^[a-f0-9]{40,64}$/u.test(step.from?.tree) && Number.isFinite(Date.parse(step.from.date));
  return Array.isArray(steps) && steps.length === names.length && names.every(name =>
    steps.filter(step => step?.script === name).length === 1) && steps.every(step =>
    step && (passed(step) || reused(step)) && step.code === 0 && Number.isFinite(step.seconds) && step.seconds >= 0);
}
export function recordPass({ root, snapshot, steps, seconds, cacheDir = cacheDirectory(root) }) {
  const recordedSteps = steps.map(({ script, code, seconds, from }) => ({ script, code, seconds, ...(from ? { status: 'reused', from } : { status: 'passed' }) }));
  if (!snapshot || !successfulSteps(root, recordedSteps) || !Number.isFinite(seconds) || seconds < 0) return null;
  const current = captureVerification(root);
  if (!current || current.sha !== snapshot.sha || current.tree !== snapshot.tree || current.lockHash !== snapshot.lockHash || current.runtime !== snapshot.runtime) return null;
  const record = { version: 2, ...snapshot, date: new Date().toISOString(), seconds, steps: recordedSteps };
  mkdirSync(cacheDir, { recursive: true });
  const target = join(cacheDir, `${record.tree}.json`), temporary = `${target}.${randomUUID()}.tmp`;
  try {
    writeFileSync(temporary, `${JSON.stringify(record, null, 2)}\n`, { flag: 'wx' });
    renameSync(temporary, target);
  } finally { rmSync(temporary, { force: true }); }
  return record;
}
export function readVerification(root, ref = 'HEAD', { cacheDir = cacheDirectory(root) } = {}) {
  const sha = git(root, 'rev-parse', '--verify', '--end-of-options', `${ref}^{commit}`);
  const tree = git(root, 'rev-parse', `${sha}^{tree}`);
  let record;
  try { record = JSON.parse(readFileSync(join(cacheDir, `${tree}.json`), 'utf8')); }
  catch (error) { if (error.code === 'ENOENT' || error instanceof SyntaxError) return null; throw error; }
  if (!record || record.version !== 2 || record.tree !== tree || !/^[a-f0-9]{40,64}$/u.test(record.sha) ||
      typeof record.date !== 'string' || !Number.isFinite(Date.parse(record.date)) ||
      !Number.isFinite(record.seconds) || record.seconds < 0 || !successfulSteps(root, record.steps) ||
      record.runtime !== runtime(root) || record.lockHash !== lockHash(root, sha)) return null;
  return record;
}

const duration = value => Number.isFinite(value) && value >= 0;
const readable = record => record?.version === 2 && typeof record.date === 'string' && Number.isFinite(Date.parse(record.date)) && duration(record.seconds) &&
  Array.isArray(record.steps) && record.steps.length > 0 &&
  record.steps.every(step => typeof step?.script === 'string' && duration(step.seconds) && ['passed', 'reused'].includes(step.status));
/** Nearest-rank percentiles, `null` without samples. */
function percentiles(values) {
  const sorted = [...values].sort((a, b) => a - b), rank = p => sorted[Math.ceil(p * sorted.length) - 1] ?? null;
  return { n: sorted.length, p50: rank(0.5), p95: rank(0.95) };
}
/** Timings and reuse over receipts; a reused step did not run, so it adds no timing sample. */
export function summarizeReceipts(records) {
  const all = records.flatMap(({ steps }) => steps);
  return {
    receipts: records.length,
    withReuse: records.filter(({ steps }) => steps.some(({ status }) => status === 'reused')).length,
    total: percentiles(records.map(({ seconds }) => seconds)),
    steps: [...new Set(all.map(({ script }) => script))].map(script => {
      const runs = all.filter(step => step.script === script), passed = runs.filter(({ status }) => status === 'passed');
      return { script, ...percentiles(passed.map(({ seconds }) => seconds)), reused: runs.length - passed.length };
    }),
  };
}
/** Summary of the latest `limit` readable receipts, from any tree and toolchain. */
export function readStats(root, { limit = 30, cacheDir = cacheDirectory(root) } = {}) {
  let names;
  try { names = readdirSync(cacheDir).filter(name => name.endsWith('.json')); }
  catch (error) { if (error.code !== 'ENOENT') throw error; names = []; }
  const records = names.flatMap(name => {
    try { return [JSON.parse(readFileSync(join(cacheDir, name), 'utf8'))]; }
    catch (error) { if (error instanceof SyntaxError) return []; throw error; }
  }).filter(readable);
  return summarizeReceipts(records.sort((a, b) => Date.parse(b.date) - Date.parse(a.date)).slice(0, limit));
}
function formatStats({ receipts, withReuse, total, steps }) {
  if (!receipts) return 'verify stats: no receipts yet';
  const seconds = value => (value === null ? '-' : `${value.toFixed(1)}s`).padStart(8);
  const row = ({ script, n, p50, p95, reused }) => `${script.padEnd(14)}${seconds(p50)}${seconds(p95)}  n=${n}${reused ? `, reused ${reused}` : ''}`;
  return [
    `verify stats: latest ${receipts} receipts`,
    `${''.padEnd(14)}${'p50'.padStart(8)}${'p95'.padStart(8)}`,
    ...[{ script: 'total', ...total }, ...steps].map(row),
    `scope reuse: ${withReuse}/${receipts} receipts (${Math.round(100 * withReuse / receipts)}%)`,
    'Receipts record passing runs only, the latest per tree; failures and cache hits are not counted.',
  ].join('\n');
}
function main([command, value, ...rest]) {
  if (rest.length || !['status', 'stats'].includes(command)) throw new Error('Usage: node scripts/verify-cache.mjs status [sha] | stats [count]');
  if (command === 'stats') {
    if (value !== undefined && !/^[1-9]\d*$/u.test(value)) throw new Error(`stats needs a positive whole number of receipts, not ${value}`);
    console.log(formatStats(readStats(process.cwd(), value ? { limit: Number(value) } : {})));
    return 0;
  }
  const record = readVerification(process.cwd(), value || 'HEAD');
  console.log(record ? `pass ${record.tree} ${record.date}` : 'none');
  return record ? 0 : 1;
}
if (process.argv[1] && resolve(process.argv[1]) === fileURLToPath(import.meta.url)) {
  try { process.exitCode = main(process.argv.slice(2)); }
  catch (error) { console.error(`verify-cache: ${error.message}`); process.exitCode = 1; }
}
