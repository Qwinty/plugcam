// Shared by the gate's own tests: one committed repository per suite, copied for each test.
import { spawn } from 'node:child_process';
import { cpSync, mkdtempSync, rmSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { fileURLToPath } from 'node:url';
import { git } from './verify-cache.mjs';

const tempDir = () => mkdtempSync(join(tmpdir(), 'plugcam-gate-'));
const remove = path => rmSync(path, { recursive: true, force: true, maxRetries: 10, retryDelay: 100 });

/** Commits `files` ({ name: text }) once on main; `clone(t)` returns a private copy that lives as long as the test. */
export function repoTemplate(files) {
  const template = tempDir();
  git(template, 'init', '--template=', '--quiet', '-b', 'main');
  git(template, 'config', 'user.name', 'Gate Test'); git(template, 'config', 'user.email', 'gate@example.invalid');
  git(template, 'config', 'core.autocrlf', 'false');
  for (const [name, text] of Object.entries(files)) writeFileSync(join(template, name), text);
  git(template, 'add', '.'); git(template, 'commit', '--quiet', '-m', 'initial');
  git(template, 'update-ref', 'refs/remotes/origin/main', 'HEAD');
  return {
    clone(t) {
      const root = tempDir();
      t.after(() => remove(root));
      cpSync(template, root, { recursive: true });
      return root;
    },
    dispose: () => remove(template),
  };
}

/** Runs a gate script without blocking the event loop, so concurrent tests really overlap. */
export const runScript = (name, flags, { cwd, localAppData }) => new Promise((done, fail) => {
  const child = spawn(process.execPath, [fileURLToPath(new URL(name, import.meta.url)), ...flags], { cwd, env: { ...process.env, LOCALAPPDATA: localAppData } });
  let stdout = '', stderr = '';
  child.stdout.setEncoding('utf8').on('data', chunk => { stdout += chunk; });
  child.stderr.setEncoding('utf8').on('data', chunk => { stderr += chunk; });
  child.on('error', fail); child.on('close', status => done({ status, stdout, stderr }));
});
