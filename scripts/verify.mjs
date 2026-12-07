#!/usr/bin/env node
// The upstream gate's phase execution and compact failure tails, driven by project config.
import { spawn, spawnSync } from 'node:child_process';
import { mkdirSync, writeFileSync } from 'node:fs';
import { join } from 'node:path';
import { captureVerification, config, recordPass } from './verify-cache.mjs';

const root = process.cwd(), logDir = join(root, '.cache', 'verify');
const verbose = process.argv.includes('--verbose');
function runStep(script, command) {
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
    const child = spawn(command, args, { cwd: root, shell, env: { ...process.env, FORCE_COLOR: '0' } });
    const chunks = [];
    child.stdout?.on('data', chunk => chunks.push(chunk)); child.stderr?.on('data', chunk => chunks.push(chunk));
    child.on('error', error => chunks.push(Buffer.from(error.message)));
    child.on('close', code => done(finish(code ?? 1, Buffer.concat(chunks).toString('utf8'))));
  });
}
try {
  const settings = config(root), started = Date.now(), snapshot = captureVerification(root), results = [];
  mkdirSync(logDir, { recursive: true });
  let failed = false;
  for (const phase of settings.phases) {
    if (failed) { for (const script of phase) console.log(`- ${script} skipped`); continue; }
    for (const result of await Promise.all(phase.map(script => runStep(script, settings.steps[script])))) {
      results.push(result);
      const ok = result.code === 0; if (!ok) failed = true;
      console.log(`${ok ? 'ok  ' : 'FAIL'} ${result.script} ${result.seconds.toFixed(1)}s${ok ? '' : ` (exit ${result.code})`}`);
      if (verbose || !ok) {
        const lines = result.output.trimEnd().split(/\r?\n/u);
        if (!verbose && lines.length > 60) console.log(`  ... ${lines.length - 60} earlier lines in ${result.log}`);
        for (const line of verbose ? lines : lines.slice(-60)) console.log(`  ${line}`);
      }
    }
  }
  const seconds = (Date.now() - started) / 1000;
  console.log(`verify ${failed ? 'FAILED' : 'passed'} in ${seconds.toFixed(1)}s; logs: ${logDir}`);
  if (!failed) {
    const record = recordPass({ root, snapshot, steps: results, seconds });
    console.log(record ? `verify cache: pass ${record.tree} ${record.date}` : 'verify cache: not recorded (dirty worktree or HEAD changed)');
  }
  process.exitCode = failed ? 1 : 0;
} catch (error) { console.error(`verify: ${error.message}`); process.exitCode = 1; }
