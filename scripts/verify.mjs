#!/usr/bin/env node
// The upstream gate's phase execution and compact failure tails, driven by project config.
import { spawn, spawnSync } from 'node:child_process';
import { mkdirSync, writeFileSync } from 'node:fs';
import { availableParallelism } from 'node:os';
import { join } from 'node:path';
import { captureVerification, config, readVerification, recordPass } from './verify-cache.mjs';
import { cargoJobs, isCargo, planScope } from './verify-scope.mjs';

const FLAGS = ['--verbose', '--force', '--all', '--no-fail-fast'];
const root = process.cwd(), logDir = join(root, '.cache', 'verify'), flags = process.argv.slice(2);
const verbose = flags.includes('--verbose'), failFast = !flags.includes('--no-fail-fast');
const everything = flags.includes('--force') || flags.includes('--all');
const windows = process.platform === 'win32', running = new Set();

/** Stops a step with everything it started: `cargo` and `rustc` outlive their shell otherwise. */
function killTree(child) {
  if (!child.pid) return;
  if (windows) spawnSync('taskkill', ['/pid', String(child.pid), '/T', '/F'], { stdio: 'ignore' });
  else try { process.kill(-child.pid, 'SIGKILL'); } catch (error) { if (error.code !== 'ESRCH') throw error; }
}
const killRunning = () => { for (const child of running) killTree(child); };
for (const [signal, code] of [['SIGINT', 130], ['SIGTERM', 143]]) process.on(signal, () => { killRunning(); process.exit(code); });

function runStep(script, command, env) {
  const started = Date.now();
  function finish(code, output) {
    const log = join(logDir, `${script.replace(/[^\w.-]/gu, '_')}.log`);
    writeFileSync(log, output);
    return { script, code, seconds: (Date.now() - started) / 1000, output, log };
  }
  let args = [], shell = true;
  if (script === 'diff:check') {
    const base = spawnSync('git', ['merge-base', 'origin/main', 'HEAD'], { cwd: root, encoding: 'utf8' });
    if (base.status !== 0) return Promise.resolve(finish(1, `Cannot resolve origin/main merge-base: ${base.error?.message || base.stderr}`));
    command = 'git'; args = ['diff', '--check', `${base.stdout.trim()}..HEAD`]; shell = false;
  }
  return new Promise(done => {
    const child = spawn(command, args, { cwd: root, shell, detached: !windows, env: { ...process.env, ...env, FORCE_COLOR: '0' } });
    running.add(child);
    const chunks = [];
    child.stdout?.on('data', chunk => chunks.push(chunk)); child.stderr?.on('data', chunk => chunks.push(chunk));
    child.on('error', error => chunks.push(Buffer.from(error.message)));
    child.on('exit', () => running.delete(child));
    child.on('close', code => done(finish(code ?? 1, Buffer.concat(chunks).toString('utf8'))));
  });
}
function report({ script, code, seconds, output, log }) {
  const ok = code === 0;
  console.log(`${ok ? 'ok  ' : 'FAIL'} ${script} ${seconds.toFixed(1)}s${ok ? '' : ` (exit ${code})`}`);
  if (!verbose && ok) return;
  const lines = output.trimEnd().split(/\r?\n/u);
  if (!verbose && lines.length > 60) console.log(`  ... ${lines.length - 60} earlier lines in ${log}`);
  for (const line of verbose ? lines : lines.slice(-60)) console.log(`  ${line}`);
}
/** Budgets only warn: a slow machine must not fail a correct change. */
function warnOverBudget(name, seconds, { budgets = {} }) {
  if (seconds > budgets[name]) console.log(`warn ${name} ${seconds.toFixed(1)}s over budget ${budgets[name]}s`);
}
/** Runs a phase in parallel. With fail-fast, the first failure cancels the steps still running. */
async function runPhase(phase, settings) {
  const jobs = process.env.CARGO_BUILD_JOBS ? {} : cargoJobs(phase, settings, availableParallelism());
  let cancelled = false;
  return Promise.all(phase.map(async script => {
    const result = await runStep(script, settings.steps[script], jobs[script] ? { CARGO_BUILD_JOBS: String(jobs[script]) } : {});
    if (cancelled) { console.log(`- ${script} cancelled`); return result; }
    report(result);
    if (result.code !== 0 && failFast) { cancelled = true; killRunning(); }
    return result;
  }));
}
async function main() {
  const unknown = flags.find(flag => !FLAGS.includes(flag));
  if (unknown) throw new Error(`Unknown option ${unknown}; use ${FLAGS.join(', ')}`);
  const settings = config(root), started = Date.now(), snapshot = captureVerification(root);
  const receipt = snapshot && !everything ? readVerification(root, snapshot.sha) : null;
  if (receipt) { console.log(`verify cache: already passed ${receipt.tree} ${receipt.date}; --force runs every step again`); return 0; }
  mkdirSync(logDir, { recursive: true });
  const { reused, groups, reason } = everything ? { reused: new Map(), groups: [], reason: 'requested' } : planScope(root);
  if (reason) console.log(`verify scope: every step (${reason})`);
  else for (const group of groups) console.log(`verify scope: ${group.reused ? 'reuse' : 'run'} ${group.steps.join(', ')} (${group.reason})`);
  const results = [];
  let failed = false, builtRust = false;
  for (const phase of settings.phases) {
    if (failed) { for (const script of phase) console.log(`- ${script} skipped`); continue; }
    for (const script of phase.filter(name => reused.has(name))) {
      const from = reused.get(script);
      console.log(`=    ${script} reused from tree ${from.tree} ${from.date}`);
      results.push({ script, code: 0, seconds: 0, from });
    }
    const ran = await runPhase(phase.filter(name => !reused.has(name)), settings);
    results.push(...ran);
    // A cold Rust build saturates the CPU, so timings beside it say nothing about the other steps.
    if (ran.some(({ script }) => isCargo(settings.steps[script]))) builtRust = true;
    else for (const { script, seconds } of ran) warnOverBudget(script, seconds, settings);
    failed = ran.some(({ code }) => code !== 0);
  }
  const seconds = (Date.now() - started) / 1000;
  if (!builtRust) warnOverBudget('total', seconds, settings);
  console.log(`verify ${failed ? 'FAILED' : 'passed'} in ${seconds.toFixed(1)}s; logs: ${logDir}`);
  if (failed) return 1;
  const record = recordPass({ root, snapshot, steps: results, seconds });
  console.log(record ? `verify cache: pass ${record.tree} ${record.date}` : 'verify cache: not recorded (dirty worktree or HEAD changed)');
  return 0;
}
try { process.exitCode = await main(); }
catch (error) { console.error(`verify: ${error.message}`); process.exitCode = 1; }
