// Run with `pnpm test` (Node strips the types of listbox.ts itself).
import { test } from "node:test";
import assert from "node:assert/strict";
import {
  computeListboxPosition,
  LISTBOX_GAP,
  LISTBOX_MARGIN,
  LISTBOX_MAX_HEIGHT,
  LISTBOX_PAD_Y,
  LISTBOX_ROW_HEIGHT,
  nextListboxIndex,
  openListboxIndex,
  typeaheadMatch,
} from "./listbox.ts";

test("openListboxIndex opens on current selection, or falls back to first/last", () => {
  assert.equal(openListboxIndex("Enter", 2, 5), 2);
  assert.equal(openListboxIndex(" ", 2, 5), 2);
  assert.equal(openListboxIndex("ArrowDown", 2, 5), 2);
  assert.equal(openListboxIndex("ArrowUp", 2, 5), 2);

  assert.equal(openListboxIndex("Enter", -1, 5), 0);
  assert.equal(openListboxIndex(" ", -1, 5), 0);
  assert.equal(openListboxIndex("ArrowDown", -1, 5), 0);
  assert.equal(openListboxIndex("ArrowUp", -1, 5), 4);

  assert.equal(openListboxIndex("ArrowDown", 0, 0), null);
  assert.equal(openListboxIndex("Escape", 0, 5), null);
  assert.equal(openListboxIndex("a", 0, 5), null);
});

test("nextListboxIndex wraps ArrowDown/ArrowUp and jumps Home/End", () => {
  assert.equal(nextListboxIndex("ArrowDown", 0, 4), 1);
  assert.equal(nextListboxIndex("ArrowDown", 3, 4), 0);
  assert.equal(nextListboxIndex("ArrowDown", -1, 4), 0);

  assert.equal(nextListboxIndex("ArrowUp", 2, 4), 1);
  assert.equal(nextListboxIndex("ArrowUp", 0, 4), 3);
  assert.equal(nextListboxIndex("ArrowUp", -1, 4), 3);

  assert.equal(nextListboxIndex("Home", 2, 4), 0);
  assert.equal(nextListboxIndex("End", 1, 4), 3);

  assert.equal(nextListboxIndex("ArrowDown", 0, 1), 0);
  assert.equal(nextListboxIndex("ArrowUp", 0, 1), 0);
  assert.equal(nextListboxIndex("ArrowDown", 0, 0), null);
  assert.equal(nextListboxIndex("ArrowLeft", 1, 4), null);
  assert.equal(nextListboxIndex("Tab", 1, 4), null);
});

test("typeaheadMatch matches prefixes, buffers within 500ms, resets after timeout, and cycles repeated letters", () => {
  const labels = ["System · English", "Deutsch", "English", "Español", "Français"];
  const empty = { query: "", lastAt: 0 };

  // Single key jumps to matching item after activeIndex.
  const r1 = typeaheadMatch(labels, 0, empty, "e", 1000);
  assert.equal(r1.index, 2);
  assert.equal(r1.state.query, "e");

  // Multi-character query within 500ms refines to "Español".
  const r2 = typeaheadMatch(labels, 2, r1.state, "s", 1200);
  assert.equal(r2.index, 3);
  assert.equal(r2.state.query, "es");

  // Buffer resets after >500ms timeout.
  const r3 = typeaheadMatch(labels, 3, r2.state, "d", 1800);
  assert.equal(r3.index, 1);
  assert.equal(r3.state.query, "d");

  // Repeated same letter cycles through items starting with that letter.
  const r4 = typeaheadMatch(labels, 1, { query: "", lastAt: 0 }, "e", 2000);
  assert.equal(r4.index, 2);
  const r5 = typeaheadMatch(labels, 2, r4.state, "e", 2150);
  assert.equal(r5.index, 3);
  assert.equal(r5.state.query, "e");
  const r6 = typeaheadMatch(labels, 3, r5.state, "e", 2300);
  assert.equal(r6.index, 2);

  // Unmatched character returns null index while keeping updated state.
  const miss = typeaheadMatch(labels, 0, empty, "z", 3000);
  assert.equal(miss.index, null);
  assert.equal(miss.state.query, "z");

  // Empty list returns null safely.
  assert.equal(typeaheadMatch([], -1, empty, "e", 4000).index, null);
});

test("computeListboxPosition opens downward when space below fits", () => {
  const trigger = { left: 460, top: 80, bottom: 112, width: 280 };
  const viewport = { width: 760, height: 560 };
  const pos = computeListboxPosition(trigger, viewport, 4);

  assert.equal(pos.placement, "below");
  assert.equal(pos.left, 460);
  assert.equal(pos.width, 280);
  assert.equal(pos.top, 112 + LISTBOX_GAP);
  assert.equal(pos.bottom, null);
  assert.equal(pos.maxHeight, LISTBOX_MAX_HEIGHT);
});

test("computeListboxPosition clamps maxHeight downward when space below is larger than space above", () => {
  const trigger = { left: 460, top: 200, bottom: 232, width: 280 };
  const viewport = { width: 760, height: 500 };
  // spaceBelow = 500 - 232 - 4 - 8 = 256; spaceAbove = 200 - 4 - 8 = 188
  // needed for 14 items = min(320, 14*32+10) = 320; spaceBelow > spaceAbove so stays below, clamped to 256.
  const pos = computeListboxPosition(trigger, viewport, 14);

  assert.equal(pos.placement, "below");
  assert.equal(pos.top, 232 + LISTBOX_GAP);
  assert.equal(pos.bottom, null);
  assert.equal(pos.maxHeight, 500 - 232 - LISTBOX_GAP - LISTBOX_MARGIN);
});

test("computeListboxPosition flips upward when space below is insufficient and space above is larger", () => {
  const trigger = { left: 12, top: 430, bottom: 462, width: 616 };
  const viewport = { width: 640, height: 700 };
  // spaceBelow = 700 - 462 - 4 - 8 = 226; spaceAbove = 430 - 4 - 8 = 418; needed = 320
  const pos = computeListboxPosition(trigger, viewport, 14);

  assert.equal(pos.placement, "above");
  assert.equal(pos.top, null);
  assert.equal(pos.bottom, 700 - 430 + LISTBOX_GAP);
  assert.equal(pos.maxHeight, LISTBOX_MAX_HEIGHT);
  assert.equal(pos.left, 12);
  assert.equal(pos.width, 616);
});

test("computeListboxPosition flips upward and clamps maxHeight when even space above is tighter than max", () => {
  const trigger = { left: 40, top: 240, bottom: 272, width: 240 };
  const viewport = { width: 640, height: 340 };
  // spaceBelow = 340 - 272 - 4 - 8 = 56; spaceAbove = 240 - 4 - 8 = 228; needed for 10 = 320
  const pos = computeListboxPosition(trigger, viewport, 10);

  assert.equal(pos.placement, "above");
  assert.equal(pos.top, null);
  assert.equal(pos.bottom, 340 - 240 + LISTBOX_GAP);
  assert.equal(pos.maxHeight, 240 - LISTBOX_GAP - LISTBOX_MARGIN);
});

test("computeListboxPosition stays below for short lists near the bottom when they still fit", () => {
  const trigger = { left: 460, top: 420, bottom: 452, width: 280 };
  const viewport = { width: 760, height: 560 };
  // spaceBelow = 560 - 452 - 4 - 8 = 96; needed for 2 options = 2*32 + 10 = 74 <= 96
  const pos = computeListboxPosition(trigger, viewport, 2);

  assert.equal(pos.placement, "below");
  assert.equal(pos.top, 452 + LISTBOX_GAP);
  assert.ok(pos.maxHeight >= 2 * LISTBOX_ROW_HEIGHT + LISTBOX_PAD_Y);
});

test("computeListboxPosition clamps horizontal bounds inside viewport margins", () => {
  const trigger = { left: 2, top: 100, bottom: 132, width: 500 };
  const viewport = { width: 320, height: 600 };
  const pos = computeListboxPosition(trigger, viewport, 3);

  assert.equal(pos.left, LISTBOX_MARGIN);
  assert.equal(pos.width, 320 - LISTBOX_MARGIN * 2);
});
