// Decides which slow steps a diff cannot affect. A step is reused only from a valid receipt of the
// merge-base tree, so every recorded pass still covers every step. Anything uncertain runs in full.
import { git, config, readVerification } from './verify-cache.mjs';
import { matches } from './review-level.mjs';

const paths = output => output.split('\0').filter(Boolean);

/** Tracked, staged and untracked paths that differ from the commit `base`. */
export function changedPaths(root, base) {
  return [...new Set([
    ...paths(git(root, 'diff', '--name-only', '-z', '--no-renames', base)),
    ...paths(git(root, 'ls-files', '--others', '--exclude-standard', '-z')),
  ])];
}

/** `{ reused: Map<step, origin>, reason }`; `reused` is empty when every step must run. */
export function planScope(root) {
  const { scope } = config(root), full = reason => ({ reused: new Map(), reason });
  if (!scope) return full('no scope configured');
  let base;
  // Always origin/main, never the branch name, so a detached HEAD resolves the same way.
  try { base = git(root, 'merge-base', 'origin/main', 'HEAD'); } catch { return full('cannot resolve the origin/main merge-base'); }
  const names = scope.steps.join(', '), affecting = changedPaths(root, base).filter(path => !matches(path, scope.unaffectedBy));
  if (affecting.length) return full(`${affecting[0]}${affecting.length > 1 ? ` and ${affecting.length - 1} more` : ''} may affect ${names}`);
  const record = readVerification(root, base);
  if (!record) return full(`no verify pass for the merge-base ${base.slice(0, 12)}`);
  // Keep the tree where the step really ran, even through a chain of reused passes.
  const origin = name => record.steps.find(step => step.script === name).from ?? { tree: record.tree, date: record.date };
  return { reused: new Map(scope.steps.map(name => [name, origin(name)])), reason: `no changed path can affect ${names}` };
}
