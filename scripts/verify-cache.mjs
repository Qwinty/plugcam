#!/usr/bin/env node
// Adapted from the tree-hash pass-record contract in scripts/verifyCache.mjs.
// A local guard rail, not proof: this is neither signed nor an installed-dependency fingerprint.
import { execFileSync } from 'node:child_process';
import { createHash, randomUUID } from 'node:crypto';
import { mkdirSync, readFileSync, renameSync, rmSync, writeFileSync } from 'node:fs';
import { homedir } from 'node:os';
import { join, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';

export const git = (root, ...args) => execFileSync('git', args, { cwd: root, encoding: 'utf8', stdio: ['ignore', 'pipe', 'pipe'] }).trim();
const strings = value => Array.isArray(value) && value.length > 0 && value.every(item => typeof item === 'string' && item.trim());
// `scope.steps` may be reused from the merge-base when every changed path matches `scope.unaffectedBy`.
const validScope = ({ scope, phases }) => scope === undefined ||
  (strings(scope?.steps) && scope.steps.every(step => phases.flat().includes(step)) && strings(scope.unaffectedBy));
// Relative core shares for `cargo` steps that run at the same time; a step without one counts as 1.
const validShares = ({ cargoShares, phases }) => cargoShares === undefined || (cargoShares && typeof cargoShares === 'object' && !Array.isArray(cargoShares) &&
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
      (value.toolchains !== undefined && !strings(value.toolchains)) || !validScope(value) || !validShares(value)) {
    throw new Error('Invalid verify.config.json; set project, unique nonempty phases including diff:check and skills:check, commands, committed lockfile paths, and optional toolchains, cargoShares and scope');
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
  const sha = git(root, 'rev-parse', 'HEAD');
  return { sha, tree: git(root, 'rev-parse', `${sha}^{tree}`), lockHash: lockHash(root, sha), runtime: runtime(root) };
}
function successfulSteps(root, steps) {
  const { phases, scope } = config(root), names = phases.flat();
  const passed = step => step.status === 'passed' && step.from === undefined;
  const reused = step => step.status === 'reused' && scope?.steps.includes(step.script) &&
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
      record.runtime !== runtime(root) || record.lockHash !== lockHash(root, sha) ||
      typeof record.date !== 'string' || !Number.isFinite(Date.parse(record.date)) ||
      !Number.isFinite(record.seconds) || record.seconds < 0 || !successfulSteps(root, record.steps)) return null;
  return record;
}
if (process.argv[1] && resolve(process.argv[1]) === fileURLToPath(import.meta.url)) {
  try {
    if (process.argv[2] !== 'status' || process.argv.length > 4) throw new Error('Usage: node scripts/verify-cache.mjs status [sha]');
    const record = readVerification(process.cwd(), process.argv[3] || 'HEAD');
    console.log(record ? `pass ${record.tree} ${record.date}` : 'none');
    process.exitCode = record ? 0 : 1;
  } catch (error) { console.error(`verify:status: ${error.message}`); process.exitCode = 1; }
}
