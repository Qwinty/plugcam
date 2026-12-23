// Plans a run: which slow steps a diff cannot affect, and how parallel builds share the cores.
// A step is reused only from a valid receipt of the merge-base tree, so every recorded pass still
// covers every step. Anything uncertain runs in full.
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

export const isCargo = command => command.startsWith('cargo ');

/** Cores per `cargo` step of a phase, so parallel builds together load the machine like one build. */
export function cargoJobs(phase, { steps, cargoShares = {} }, cores) {
  const builds = phase.filter(script => isCargo(steps[script])), share = script => cargoShares[script] ?? 1;
  if (builds.length < 2) return {};
  const total = builds.reduce((sum, script) => sum + share(script), 0);
  return Object.fromEntries(builds.map(script => [script, Math.max(1, Math.floor(cores * share(script) / total))]));
}

/**
 * `{ reused: Map<step, origin>, groups: [{ steps, reused, reason }] }`, each group judged on its own.
 * `reason` is set as well when no group could be judged and every step must run.
 */
export function planScope(root) {
  const { scope = [] } = config(root);
  const full = reason => ({ reused: new Map(), groups: scope.map(({ steps }) => ({ steps, reused: false, reason })), reason });
  if (!scope.length) return full('no scope configured');
  let base;
  // Always origin/main, never the branch name, so a detached HEAD resolves the same way.
  try { base = git(root, 'merge-base', 'origin/main', 'HEAD'); } catch { return full('cannot resolve the origin/main merge-base'); }
  const record = readVerification(root, base);
  if (!record) return full(`no verify pass for the merge-base ${base.slice(0, 12)}`);
  const changed = changedPaths(root, base);
  const groups = scope.map(({ steps, unaffectedBy }) => {
    const names = steps.join(', '), affecting = changed.filter(path => !matches(path, unaffectedBy));
    return affecting.length
      ? { steps, reused: false, reason: `${affecting[0]}${affecting.length > 1 ? ` and ${affecting.length - 1} more` : ''} may affect ${names}` }
      : { steps, reused: true, reason: `no changed path can affect ${names}` };
  });
  // Keep the tree where the step really ran, even through a chain of reused passes.
  const origin = name => record.steps.find(step => step.script === name).from ?? { tree: record.tree, date: record.date };
  return { reused: new Map(groups.filter(group => group.reused).flatMap(({ steps }) => steps).map(name => [name, origin(name)])), groups };
}
