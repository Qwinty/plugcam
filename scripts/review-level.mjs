#!/usr/bin/env node
// Generalized decide(), changedFiles() and format() from cli/reviewLevel.ts.
import { execFileSync } from 'node:child_process';
import { readFileSync } from 'node:fs';
import { join, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';

function glob(pattern) {
  let source = '^';
  for (let i = 0; i < pattern.length; i++) {
    const c = pattern[i];
    if (c === '*' && pattern[i + 1] === '*') {
      i++;
      if (pattern[i + 1] === '/') { i++; source += '(?:.*/)?'; } else source += '.*';
    } else if (c === '*') source += '[^/]*';
    else if (c === '?') source += '[^/]';
    else source += c.replace(/[.*+?^${}()|[\]\\]/gu, '\\$&');
  }
  return new RegExp(`${source}$`, 'u');
}
export const matches = (path, patterns) => patterns.some(p => !p.startsWith('!') && glob(p).test(path)) &&
  !patterns.some(p => p.startsWith('!') && glob(p.slice(1)).test(path));
export function loadConfig(root) {
  const c = JSON.parse(readFileSync(join(root, '.agents', 'review-level.json'), 'utf8'));
  const patterns = value => Array.isArray(value) && value.every(p => typeof p === 'string' && p.length && !/[<>]/u.test(p));
  if (!Number.isInteger(c.smallCodeLines) || c.smallCodeLines < 0 || !['inert', 'tests', 'generated', 'maximOnly'].every(k => patterns(c[k])) ||
      !patterns(c.deletedPaths?.paths) || typeof c.deletedPaths.focus !== 'string' || !c.triggers || typeof c.triggers !== 'object' || Array.isArray(c.triggers)) throw new Error('Invalid .agents/review-level.json');
  for (const trigger of Object.values(c.triggers)) {
    if (!trigger || (trigger.paths !== undefined && !patterns(trigger.paths)) ||
        (trigger.addedLine !== undefined && typeof trigger.addedLine !== 'string') ||
        (!trigger.paths && !trigger.addedLine) || typeof trigger.focus !== 'string') throw new Error('Invalid review trigger');
    if (trigger.addedLine) new RegExp(trigger.addedLine, 'u');
  }
  return c;
}
export function decide(files, addedLines = {}, c) {
  const isTest = p => matches(p, c.tests), triggers = [];
  for (const [id, trigger] of Object.entries(c.triggers)) {
    const paths = files.filter(f => matches(f.path, trigger.paths || []) ||
      (!isTest(f.path) && trigger.addedLine && !matches(f.path, c.generated) && (addedLines[f.path] || []).some(line => new RegExp(trigger.addedLine, 'u').test(line)))).map(f => f.path);
    if (paths.length) triggers.push({ id, paths, focus: trigger.focus });
  }
  const deleted = files.filter(f => f.status === 'D' && matches(f.path, c.deletedPaths.paths)).map(f => f.path);
  if (deleted.length) triggers.push({ id: 'evidence-deletion', paths: deleted, focus: c.deletedPaths.focus });
  const code = files.filter(f => !matches(f.path, c.inert) && !isTest(f.path) && !matches(f.path, c.generated));
  const tests = files.filter(f => isTest(f.path)), codeLines = code.reduce((sum, f) => sum + f.lines, 0);
  const small = codeLines <= c.smallCodeLines && code.every(f => f.status === 'M') && tests.every(f => f.status !== 'D');
  const maximReasons = files.filter(f => matches(f.path, c.maximOnly)).map(f => f.path);
  return { level: triggers.length || !small ? 'review' : 'verify', triggers, focus: [...new Set(triggers.map(t => t.focus))],
    codeFiles: code.length, codeLines, testFiles: tests.length, agentMayMerge: !maximReasons.length, maximReasons };
}
const git = (root, ...args) => execFileSync('git', args, { cwd: root, encoding: 'utf8', stdio: ['ignore', 'pipe', 'pipe'], maxBuffer: 256 * 1024 * 1024 });
export function changedFiles(range, root) {
  const status = new Map(), parts = git(root, 'diff', '--name-status', '-z', '--no-renames', range).split('\0');
  for (let i = 0; i + 1 < parts.length; i += 2) status.set(parts[i + 1], parts[i][0]);
  return git(root, 'diff', '--numstat', '-z', '--no-renames', range).split('\0').filter(Boolean).map(row => {
    const [added, deleted, ...path] = row.split('\t'), name = path.join('\t');
    return { path: name, status: status.get(name), lines: added === '-' ? 0 : Number(added) + Number(deleted) };
  });
}
export function format(d, base, candidate) {
  const lines = [d.level, `range: ${base}...${candidate}`, `size: ${d.codeFiles} code file(s), ${d.codeLines} code line(s), ${d.testFiles} test file(s)`];
  if (!d.triggers.length) lines.push('triggers: none');
  for (const hit of d.triggers) lines.push(`trigger ${hit.id}: ${hit.paths.join(', ')}`);
  if (d.focus.length) lines.push(`focus: ${d.focus.join('; ')}`);
  lines.push(d.agentMayMerge ? 'merge: agent' : `merge: maxim (${d.maximReasons.join(', ')})`);
  return lines;
}
export function main(argv = process.argv.slice(2), root = process.cwd()) {
  try {
    if (!argv.length || argv.length > 2 || argv.some(a => a.startsWith('-'))) throw new Error('Usage: review-level <base> [candidate]');
    const [base, candidate] = [argv[0], argv[1] || 'HEAD'].map(ref => git(root, 'rev-parse', '--verify', '--end-of-options', `${ref}^{commit}`).trim());
    const range = `${base}...${candidate}`, c = loadConfig(root), files = changedFiles(range, root), added = {};
    for (const file of files.filter(f => f.status !== 'D' && !matches(f.path, c.tests) && !matches(f.path, c.generated))) {
      added[file.path] = git(root, 'diff', '-U0', '--no-renames', range, '--', file.path).split('\n').filter(l => l.startsWith('+') && !l.startsWith('+++')).map(l => l.slice(1));
    }
    for (const line of format(decide(files, added, c), base, candidate)) console.log(line);
    return 0;
  } catch (error) { console.error(`review:level: ${error.message.split('\n')[0]}`); return 2; }
}
if (process.argv[1] && resolve(process.argv[1]) === fileURLToPath(import.meta.url)) process.exitCode = main();
