import assert from 'node:assert/strict';
import { spawnSync } from 'node:child_process';
import { mkdtempSync, mkdirSync, rmSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { it } from 'node:test';
import { fileURLToPath } from 'node:url';

const check = fileURLToPath(new URL('./version-check.mjs', import.meta.url));
const version = '0.2.3-beta.1';

function run(t, { newline = '\r\n', tauriVersion = version, cargoPackage = `version = "${version}" # release version` } = {}) {
  const cwd = mkdtempSync(join(tmpdir(), 'plugcam-version-check-'));
  t.after(() => rmSync(cwd, { recursive: true, force: true }));
  mkdirSync(join(cwd, 'src-tauri'));
  writeFileSync(join(cwd, 'package.json'), `{${newline}  "version": "${version}"${newline}}${newline}`);
  writeFileSync(join(cwd, 'src-tauri/tauri.conf.json'), JSON.stringify({ version: tauriVersion }));
  writeFileSync(join(cwd, 'src-tauri/Cargo.toml'), `[package]\n${cargoPackage}\n\n[dependencies.example]\nversion = "${version}"\n`);
  return spawnSync(process.execPath, [check], { cwd, encoding: 'utf8' });
}

it('accepts equal versions and CRLF package.json', t => {
  const result = run(t);
  assert.equal(result.status, 0, result.stderr);
  assert.match(result.stdout, /version:check pass/u);
});

it('rejects LF-only package.json', t => {
  const result = run(t, { newline: '\n' });
  assert.equal(result.status, 1);
  assert.match(result.stderr, /package\.json must use CRLF/u);
});

it('rejects differing manifest versions', t => {
  const result = run(t, { tauriVersion: '0.2.4' });
  assert.equal(result.status, 1);
  assert.match(result.stderr, /src-tauri\/tauri\.conf\.json=0\.2\.4/u);
});

it('rejects a matching version found only in a dependency table', t => {
  const result = run(t, { cargoPackage: 'name = "plugcam"' });
  assert.equal(result.status, 1);
  assert.match(result.stderr, /src-tauri\/Cargo\.toml=missing/u);
});
