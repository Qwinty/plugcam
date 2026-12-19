// Pure keyboard navigation, typeahead, and viewport placement for the WinUI 3 ComboBox popover.

export const LISTBOX_GAP = 4;
export const LISTBOX_MARGIN = 8;
export const LISTBOX_ROW_HEIGHT = 34;
export const LISTBOX_PAD_Y = 10;
export const LISTBOX_MAX_HEIGHT = 320;
export const TYPEAHEAD_TIMEOUT_MS = 500;

export interface ListboxRect {
  left: number;
  top: number;
  bottom: number;
  width: number;
}

export interface ListboxPlacement {
  left: number;
  top: number | null;
  bottom: number | null;
  width: number;
  maxHeight: number;
  placement: "below" | "above";
}

export interface TypeaheadState {
  query: string;
  lastAt: number;
}

/** Target option index when opening a closed combobox via keyboard, or `null` for other keys. */
export function openListboxIndex(key: string, selectedIndex: number, count: number): number | null {
  if (count <= 0) return null;
  if (key !== "Enter" && key !== " " && key !== "ArrowDown" && key !== "ArrowUp") return null;
  if (selectedIndex >= 0 && selectedIndex < count) return selectedIndex;
  return key === "ArrowUp" ? count - 1 : 0;
}

/** Next active option index for vertical listbox navigation, or `null` for non-navigation keys. */
export function nextListboxIndex(key: string, activeIndex: number, count: number): number | null {
  if (count <= 0) return null;
  if (key === "Home") return 0;
  if (key === "End") return count - 1;
  if (key === "ArrowDown") return activeIndex < 0 ? 0 : (activeIndex + 1) % count;
  if (key === "ArrowUp") return activeIndex < 0 ? count - 1 : (activeIndex - 1 + count) % count;
  return null;
}

function findPrefix(labels: readonly string[], prefix: string, start: number): number | null {
  const n = labels.length;
  for (let step = 0; step < n; step++) {
    const index = (start + step) % n;
    if (labels[index].toLocaleLowerCase().startsWith(prefix)) return index;
  }
  return null;
}

/**
 * Typeahead prefix match against option labels with a reset window.
 * Pressing the same letter repeatedly cycles through options starting with that letter.
 */
export function typeaheadMatch(
  labels: readonly string[],
  activeIndex: number,
  state: TypeaheadState,
  char: string,
  now: number,
  timeoutMs = TYPEAHEAD_TIMEOUT_MS,
): { index: number | null; state: TypeaheadState } {
  const n = labels.length;
  const letter = char.toLocaleLowerCase();
  const base = state.query && now - state.lastAt <= timeoutMs ? state.query : "";
  const query = base + letter;
  if (n === 0) return { index: null, state: { query, lastAt: now } };

  const start = query.length === 1 ? (activeIndex + 1 + n) % n : Math.max(activeIndex, 0);
  const direct = findPrefix(labels, query, start);
  if (direct !== null) return { index: direct, state: { query, lastAt: now } };

  // Repeated single letter (e.g. "e", "e") cycles options starting with that letter.
  if (query.length > 1 && [...query].every((c) => c === letter)) {
    const cycled = findPrefix(labels, letter, (activeIndex + 1 + n) % n);
    return { index: cycled, state: { query: letter, lastAt: now } };
  }

  return { index: null, state: { query, lastAt: now } };
}

/**
 * Fixed-viewport geometry for the combobox flyout: aligns to trigger width, opens downward by
 * default, flips upward when space below is tight and space above is larger, and clamps height.
 */
export function computeListboxPosition(
  trigger: ListboxRect,
  viewport: { width: number; height: number },
  optionCount: number,
  opts?: { gap?: number; margin?: number; rowHeight?: number; padY?: number; maxHeight?: number },
): ListboxPlacement {
  const gap = opts?.gap ?? LISTBOX_GAP;
  const margin = opts?.margin ?? LISTBOX_MARGIN;
  const rowHeight = opts?.rowHeight ?? LISTBOX_ROW_HEIGHT;
  const padY = opts?.padY ?? LISTBOX_PAD_Y;
  const capHeight = opts?.maxHeight ?? LISTBOX_MAX_HEIGHT;

  const neededHeight = Math.min(capHeight, Math.max(1, optionCount) * rowHeight + padY);
  const spaceBelow = Math.max(0, viewport.height - trigger.bottom - gap - margin);
  const spaceAbove = Math.max(0, trigger.top - gap - margin);
  const flipUp = spaceBelow < neededHeight && spaceAbove > spaceBelow;

  const maxWidth = Math.max(0, viewport.width - margin * 2);
  const width = Math.min(trigger.width, maxWidth);
  const left = Math.max(margin, Math.min(trigger.left, viewport.width - margin - width));

  if (flipUp) {
    return {
      left,
      top: null,
      bottom: viewport.height - trigger.top + gap,
      width,
      maxHeight: Math.floor(Math.min(capHeight, spaceAbove)),
      placement: "above",
    };
  }

  return {
    left,
    top: trigger.bottom + gap,
    bottom: null,
    width,
    maxHeight: Math.floor(Math.min(capHeight, spaceBelow)),
    placement: "below",
  };
}
