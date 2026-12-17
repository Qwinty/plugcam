import assert from 'node:assert/strict';
import { execFileSync, spawnSync } from 'node:child_process';
import { existsSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join, resolve } from 'node:path';
import test from 'node:test';

const root = resolve(import.meta.dirname, '..');
const scriptPath = join(root, 'scripts', 'check-authenticode.ps1');
const workflowPath = join(root, '.github', 'workflows', 'release.yml');

function runCheck(policy, paths) {
  return spawnSync(
    'pwsh',
    ['-NoProfile', '-File', scriptPath, '-Policy', policy, '-Paths', ...paths],
    { encoding: 'utf8' },
  );
}

test('release.yml never interpolates GitHub expressions directly inside PowerShell run blocks', () => {
  const lines = readFileSync(workflowPath, 'utf8').split(/\r?\n/u);
  let inRunBlock = false;
  let runIndent = 0;
  const violations = [];

  for (let i = 0; i < lines.length; i++) {
    const line = lines[i];
    const runMatch = /^(\s*)(?:-\s+)?run:\s*(\|[-+]?|>[-+]?)?(.*)$/u.exec(line);
    if (runMatch) {
      runIndent = runMatch[1].length + (line.trimStart().startsWith('- ') ? 2 : 0);
      const inlineBody = (runMatch[3] || '').trim();
      if (inlineBody && inlineBody.includes('${{')) {
        violations.push(`line ${i + 1}: ${line.trim()}`);
      }
      inRunBlock = Boolean(runMatch[2]);
      continue;
    }
    if (inRunBlock) {
      if (line.trim() === '') continue;
      const indent = line.length - line.trimStart().length;
      if (indent <= runIndent) {
        inRunBlock = false;
      } else if (line.includes('${{')) {
        violations.push(`line ${i + 1}: ${line.trim()}`);
      }
    }
  }

  assert.deepEqual(
    violations,
    [],
    `Found unsafe \${{ ... }} interpolation in release.yml run blocks:\n${violations.join('\n')}`,
  );
});

test('check-authenticode.ps1 enforces RFC 3161 timestamps and rejects unsigned/legacy signatures', {
  skip: process.platform !== 'win32',
}, () => {
  const pwshPath = execFileSync('pwsh', ['-NoProfile', '-Command', '(Get-Command pwsh).Source'], {
    encoding: 'utf8',
  }).trim();

  // 1. Trusted binary with an RFC 3161 timestamp passes release-signing and test-signing.
  const validRelease = runCheck('release-signing', [pwshPath]);
  assert.equal(validRelease.status, 0, `Expected pwsh.exe to pass release-signing:\n${validRelease.stdout}\n${validRelease.stderr}`);
  const validTest = runCheck('test-signing', [pwshPath]);
  assert.equal(validTest.status, 0, `Expected pwsh.exe to pass test-signing:\n${validTest.stdout}\n${validTest.stderr}`);

  // 2. Unsigned file fails under both policies.
  const dir = mkdtempSync(join(tmpdir(), 'plugcam-auth-test-'));
  try {
    const unsignedPs1 = join(dir, 'unsigned.ps1');
    writeFileSync(unsignedPs1, 'Write-Output "hello"\r\n');
    const unsignedTest = runCheck('test-signing', [unsignedPs1]);
    assert.notEqual(unsignedTest.status, 0, 'Expected unsigned script to fail test-signing');
    const unsignedRelease = runCheck('release-signing', [unsignedPs1]);
    assert.notEqual(unsignedRelease.status, 0, 'Expected unsigned script to fail release-signing');
  } finally {
    rmSync(dir, { recursive: true, force: true });
  }

  // 3. Legacy Authenticode timestamp (1.2.840.113549.1.9.6, non-RFC 3161) must fail release-signing.
  const adbPath = join(root, 'src-tauri', 'resources', 'adb.exe');
  if (existsSync(adbPath)) {
    const legacyRelease = runCheck('release-signing', [adbPath]);
    assert.notEqual(
      legacyRelease.status,
      0,
      `Expected legacy-timestamped adb.exe to fail RFC 3161 release-signing check:\n${legacyRelease.stdout}\n${legacyRelease.stderr}`,
    );
    assert.match(
      `${legacyRelease.stdout}\n${legacyRelease.stderr}`,
      /RFC 3161/i,
      'Failure message should state RFC 3161 requirement',
    );
  }
});
