#!/usr/bin/env node
import { execFileSync } from 'node:child_process';
import { chmodSync, readFileSync } from 'node:fs';
const hook = '.githooks/pre-push';
if (readFileSync(hook, 'utf8').includes('<')) throw new Error('Fill the pre-push STATUS command first');
chmodSync(hook, 0o755);
execFileSync('git', ['config', 'core.hooksPath', '.githooks']);
console.log('hooks: installed .githooks (shared by worktrees)');
