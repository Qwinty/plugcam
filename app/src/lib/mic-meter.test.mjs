import assert from "node:assert/strict";
import test from "node:test";

import { MAX_STEP_MS, SILENT_METER, stepMeter } from "./mic-meter.ts";

const FRAME = 1000 / 60;

/** The per-frame smoothing App.svelte used before the meter became time-based. */
function oldFrame(level, rms) {
  return level + (rms - level) * (rms > level ? 0.5 : 0.12);
}

/** Runs `stepMeter` every `dt` ms for `ms` ms of wall time and returns the last step. */
function run(start, rms, dt, ms, hotUntil = 0) {
  let state = start;
  let now = 0;
  while (now + dt <= ms + 1e-6) {
    now += dt;
    state = stepMeter(state, rms, hotUntil, now, dt);
  }
  return state;
}

test("at 60 Hz the fall follows the old per-frame curve and snaps on the same frame", () => {
  let old = 1;
  let oldSnapFrame = -1;
  let state = { ...SILENT_METER, level: 1, peak: 1 };
  for (let frame = 1; frame <= 200 && state.level !== 0; frame++) {
    old = oldFrame(old, 0);
    if (oldSnapFrame < 0 && old < 0.002) oldSnapFrame = frame;
    state = stepMeter(state, 0, 0, frame * FRAME, FRAME);
    if (state.level === 0) {
      assert.equal(frame, oldSnapFrame, "snaps on the frame the old curve drops below 0.002");
    } else {
      assert.ok(Math.abs(state.level - old) < 1e-9, `frame ${frame}: ${state.level} vs ${old}`);
    }
  }
  assert.equal(state.level, 0);
});

test("at 60 Hz the rise follows the old per-frame curve", () => {
  let old = 0;
  let state = SILENT_METER;
  for (let frame = 1; frame <= 20; frame++) {
    old = oldFrame(old, 0.7);
    state = stepMeter(state, 0.7, 0, frame * FRAME, FRAME);
    assert.ok(Math.abs(state.level - old) < 1e-9, `frame ${frame}`);
  }
});

test("30, 60 and 120 Hz agree over the same wall time", () => {
  for (const [from, rms] of [[0.9, 0.3], [0.1, 0.8], [1, 0]]) {
    const start = { ...SILENT_METER, level: from, peak: from };
    const at60 = run(start, rms, 1000 / 60, 500).level;
    for (const dt of [1000 / 30, 1000 / 120]) {
      assert.ok(Math.abs(run(start, rms, dt, 500).level - at60) < 1e-9, `dt ${dt}, from ${from} to ${rms}`);
    }
  }
});

test("a long pause counts as at most one capped step", () => {
  const start = { ...SILENT_METER, level: 0.5, peak: 0.5 };
  const afterPause = stepMeter(start, 0.9, 0, 10_000, 8_000);
  const capped = stepMeter(start, 0.9, 0, 10_000, MAX_STEP_MS);
  assert.equal(afterPause.level, capped.level);
  assert.ok(afterPause.level < 0.9);
});

test("silence snaps to 0, the peak holds 700 ms then falls, and the loop reports idle", () => {
  const dt = 1000 / 30;
  let state = { ...SILENT_METER, level: 0.8, peak: 0.8, peakAt: 0 };
  let now = 0;
  let level0At = -1;
  let idleAt = -1;
  while (now < 3000 && idleAt < 0) {
    now += dt;
    state = stepMeter(state, 0, 0, now, dt);
    if (level0At < 0 && state.level === 0) level0At = now;
    if (now <= 700) assert.equal(state.peak, 0.8, "held");
    if (state.idle) idleAt = now;
  }
  assert.ok(level0At > 0 && level0At < 1000, `level snaps at ${level0At}`);
  assert.ok(idleAt > 700, "the peak outlives the hold");
  // 0.8 falls 0.9 per second once the hold ends: gone within about 900 ms more.
  assert.ok(idleAt < 700 + 1000, `idle at ${idleAt}`);
  assert.ok(level0At < idleAt, "the level snaps before the peak is gone");
  assert.equal(state.peak, 0);
  assert.equal(state.hot, false);
});

test("hot keeps the meter busy until it expires, then it goes idle", () => {
  const dt = 1000 / 30;
  const quiet = SILENT_METER;
  const hotUntil = 350;
  const during = stepMeter(quiet, 0, hotUntil, 200, dt);
  assert.equal(during.hot, true);
  assert.equal(during.idle, false);
  const after = stepMeter(quiet, 0, hotUntil, 400, dt);
  assert.equal(after.hot, false);
  assert.equal(after.idle, true);
});

test("a held, barely audible level is not idle", () => {
  const state = run(SILENT_METER, 0.001, 1000 / 30, 2000);
  assert.ok(state.level > 0);
  assert.equal(state.idle, false);
});

test("the peak falls only for the time past the 700 ms hold", () => {
  const held = { level: 0, peak: 1, peakAt: 0 };
  assert.equal(stepMeter(held, 0, 0, 675, 30).peak, 1, "still holding");
  const crossing = stepMeter(held, 0, 0, 705, 30);
  assert.ok(Math.abs(crossing.peak - 0.9955) < 1e-9, `${crossing.peak}`);
  const next = stepMeter(crossing, 0, 0, 735, 30);
  assert.ok(Math.abs(next.peak - (0.9955 - 0.027)) < 1e-9, `${next.peak}`);
});

test("a long pause past the hold falls for at most the capped step and never below the level", () => {
  const held = { level: 0.2, peak: 1, peakAt: 0 };
  const paused = stepMeter(held, 0.2, 0, 10_000, 8_000);
  assert.ok(Math.abs(paused.peak - (1 - 0.09)) < 1e-9, `${paused.peak}`);
  const nearLevel = stepMeter({ level: 0.2, peak: 0.25, peakAt: 0 }, 0.2, 0, 10_000, 8_000);
  assert.equal(nearLevel.peak, 0.2);
});
