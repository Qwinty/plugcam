#!/usr/bin/env node
import { createHash } from 'node:crypto';
import { existsSync, lstatSync, mkdirSync, readFileSync, readdirSync, realpathSync, symlinkSync, writeFileSync } from 'node:fs';
import { join, relative, resolve } from 'node:path';

function hashFolder(folder) {
  const hash = createHash('sha256');
  function visit(dir) {
    for (const item of readdirSync(dir).sort()) {
      const path = join(dir, item), stat = lstatSync(path);
      if (stat.isSymbolicLink()) throw new Error(`Vendored resource must be a regular file: ${path}`);
      if (stat.isDirectory()) visit(path);
      else hash.update(relative(folder, path).replaceAll('\\', '/')).update('\0').update(readFileSync(path)).update('\0');
    }
  }
  visit(folder); return hash.digest('hex');
}
try {
  const args = process.argv.slice(2);
  if (!(args.length === 0 || (args.length === 1 && args[0] === '--check') || (args.length === 2 && args[0] === '--update' && /^[\w-]+$/u.test(args[1])))) throw new Error('Usage: skills-sync [--check | --update name]');
  const lock = JSON.parse(readFileSync('skills-lock.json', 'utf8'));
  if (lock.version !== 1 || !lock.skills || typeof lock.skills !== 'object' || Array.isArray(lock.skills)) throw new Error('Invalid skills-lock.json');
  const source = resolve('.agents/skills'), mirror = resolve('.claude/skills');
  const names = readdirSync(source).sort();
  if (args[0] === '--update') {
    if (!names.includes(args[1])) throw new Error(`Unknown vendored skill: ${args[1]}`);
    lock.skills[args[1]] = { sha256: hashFolder(join(source, args[1])) };
    writeFileSync('skills-lock.json', `${JSON.stringify(lock, null, 2)}\n`);
  }
  if (JSON.stringify(names) !== JSON.stringify(Object.keys(lock.skills).sort())) throw new Error('Skill set differs from lock; use --update name for each intentional addition');
  for (const name of names) {
    if (!/^[\w-]+$/u.test(name) || !existsSync(join(source, name, 'SKILL.md'))) throw new Error(`Invalid skill folder: ${name}`);
    if (lock.skills[name]?.sha256 !== hashFolder(join(source, name))) throw new Error(`Vendored bytes changed: ${name}; review them, then run skills:sync --update ${name}`);
    const target = join(source, name), link = join(mirror, name);
    if (!existsSync(link)) {
      if (args[0] === '--check') throw new Error(`Missing mirror: ${name}; run skills:sync`);
      mkdirSync(mirror, { recursive: true }); symlinkSync(target, link, process.platform === 'win32' ? 'junction' : 'dir');
    }
    if (!lstatSync(link).isSymbolicLink() || realpathSync(link) !== realpathSync(target)) throw new Error(`Mirror collision: ${link}; inspect it manually`);
  }
  console.log(`skills:${args[0] === '--check' ? 'check' : 'sync'} pass (${names.length} skill(s))`);
} catch (error) { console.error(`skills: ${error.message}`); process.exitCode = 1; }
