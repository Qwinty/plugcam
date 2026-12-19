// Run with `pnpm test` (Node strips the types of roving.ts itself).
import { test } from "node:test";
import assert from "node:assert/strict";
import { rovingTarget } from "./roving.ts";

test("horizontal orientation moves left/right and wraps around", () => {
  const all = [true, true, true];
  assert.equal(rovingTarget("ArrowRight", 0, all), 1);
  assert.equal(rovingTarget("ArrowRight", 2, all), 0);
  assert.equal(rovingTarget("ArrowLeft", 2, all), 1);
  assert.equal(rovingTarget("ArrowLeft", 0, all), 2);
});

test("horizontal orientation ignores vertical arrows", () => {
  const all = [true, true, true];
  assert.equal(rovingTarget("ArrowUp", 1, all, "horizontal"), null);
  assert.equal(rovingTarget("ArrowDown", 1, all, "horizontal"), null);
});

test("vertical orientation moves up/down, wraps, and ignores horizontal arrows", () => {
  const all = [true, true, true];
  assert.equal(rovingTarget("ArrowDown", 0, all, "vertical"), 1);
  assert.equal(rovingTarget("ArrowDown", 2, all, "vertical"), 0);
  assert.equal(rovingTarget("ArrowUp", 0, all, "vertical"), 2);
  assert.equal(rovingTarget("ArrowUp", 2, all, "vertical"), 1);
  assert.equal(rovingTarget("ArrowLeft", 1, all, "vertical"), null);
  assert.equal(rovingTarget("ArrowRight", 1, all, "vertical"), null);
});

test("both orientation accepts all four arrows", () => {
  const all = [true, true, true];
  assert.equal(rovingTarget("ArrowRight", 0, all, "both"), 1);
  assert.equal(rovingTarget("ArrowDown", 0, all, "both"), 1);
  assert.equal(rovingTarget("ArrowLeft", 0, all, "both"), 2);
  assert.equal(rovingTarget("ArrowUp", 0, all, "both"), 2);
});

test("skips disabled items when advancing and wrapping", () => {
  const enabled = [true, false, false, true, false];
  assert.equal(rovingTarget("ArrowRight", 0, enabled), 3);
  assert.equal(rovingTarget("ArrowRight", 3, enabled), 0);
  assert.equal(rovingTarget("ArrowLeft", 3, enabled), 0);
  assert.equal(rovingTarget("ArrowLeft", 0, enabled), 3);
});

test("single enabled item stays on itself", () => {
  const enabled = [false, true, false];
  assert.equal(rovingTarget("ArrowRight", 1, enabled), 1);
  assert.equal(rovingTarget("ArrowLeft", 1, enabled), 1);
  assert.equal(rovingTarget("Home", 1, enabled), 1);
  assert.equal(rovingTarget("End", 1, enabled), 1);
});

test("Home and End pick first and last enabled items regardless of orientation", () => {
  const enabled = [false, true, false, true, false];
  for (const orientation of ["horizontal", "vertical", "both"]) {
    assert.equal(rovingTarget("Home", 3, enabled, orientation), 1, orientation);
    assert.equal(rovingTarget("End", 1, enabled, orientation), 3, orientation);
    assert.equal(rovingTarget("Home", 1, enabled, orientation), 1, orientation);
    assert.equal(rovingTarget("End", 3, enabled, orientation), 3, orientation);
  }
});

test("all-disabled or empty list returns null", () => {
  for (const enabled of [[], [false], [false, false, false]]) {
    for (const key of ["ArrowLeft", "ArrowRight", "ArrowUp", "ArrowDown", "Home", "End"]) {
      assert.equal(rovingTarget(key, 0, enabled, "both"), null);
    }
  }
});

test("non-navigation keys return null", () => {
  const all = [true, true, true];
  for (const key of ["Enter", " ", "Tab", "Escape", "a", "PageUp", "PageDown"]) {
    assert.equal(rovingTarget(key, 1, all, "both"), null);
  }
});
