export type RovingOrientation = "horizontal" | "vertical" | "both";

/**
 * Next enabled item index for a roving-tabindex group (radiogroup, list, toolbar).
 * Returns `null` when the key is not a navigation key for `orientation` or no item is enabled.
 */
export function rovingTarget(
  key: string,
  index: number,
  enabled: boolean[],
  orientation: RovingOrientation = "horizontal",
): number | null {
  const n = enabled.length;
  if (n === 0) return null;

  if (key === "Home") {
    const first = enabled.indexOf(true);
    return first === -1 ? null : first;
  }
  if (key === "End") {
    const last = enabled.lastIndexOf(true);
    return last === -1 ? null : last;
  }

  const allowH = orientation === "horizontal" || orientation === "both";
  const allowV = orientation === "vertical" || orientation === "both";
  let dir: -1 | 1 | 0 = 0;
  if ((allowH && key === "ArrowRight") || (allowV && key === "ArrowDown")) dir = 1;
  else if ((allowH && key === "ArrowLeft") || (allowV && key === "ArrowUp")) dir = -1;
  if (dir === 0) return null;

  for (let step = 1; step <= n; step++) {
    const candidate = (((index + dir * step) % n) + n) % n;
    if (enabled[candidate]) return candidate;
  }
  return null;
}
