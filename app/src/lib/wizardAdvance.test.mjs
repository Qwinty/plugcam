import assert from "node:assert/strict";
import test from "node:test";

import { initialAutoAdvance, observe, onPauseEnd } from "./wizardAdvance.ts";

/** Feeds a sequence of looks to `observe`, as the guide's effect does; returns the actions taken. */
function run(looks) {
  let state = initialAutoAdvance;
  return looks.map(look => {
    const out = observe(state, look);
    state = out.state;
    return out.action;
  });
}

const look = (connected, step) => ({ connected, step });

test("a phone that becomes usable on the cable step starts the pause", () => {
  assert.deepEqual(run([look(false, 3), look(true, 3)]), [null, "arm"]);
});

test("with no microphone step the pause ends by finishing, with one it goes to the next step", () => {
  assert.equal(onPauseEnd({ connected: true, step: 3, offersMic: false }), "finish");
  assert.equal(onPauseEnd({ connected: true, step: 3, offersMic: true }), "next");
});

test("a phone that left during the pause, or a step that was left, ends it with nothing", () => {
  assert.equal(onPauseEnd({ connected: false, step: 3, offersMic: true }), null);
  assert.equal(onPauseEnd({ connected: true, step: 2, offersMic: false }), null);
});

test("opening the cable step with the phone already connected does nothing", () => {
  assert.deepEqual(run([look(true, 3)]), [null]);
  assert.deepEqual(run([look(true, 1), look(true, 2), look(true, 3)]), [null, null, null]);
});

test("a phone that connects on an earlier step does not move the guide later", () => {
  assert.deepEqual(run([look(false, 1), look(true, 1), look(true, 2), look(true, 3)]), [null, null, null, null]);
});

test("leaving the cable step before the pause ends cancels it, and coming back connected does not restart it", () => {
  assert.deepEqual(
    run([look(false, 3), look(true, 3), look(true, 2), look(true, 3)]),
    [null, "arm", "cancel", null],
  );
});

test("the phone going away during the pause cancels it, and a later reconnect starts a new one", () => {
  assert.deepEqual(run([look(false, 3), look(true, 3), look(false, 3), look(true, 3)]), [null, "arm", "cancel", "arm"]);
});

test("no second pause starts while one is running", () => {
  assert.deepEqual(run([look(false, 3), look(true, 3), look(true, 3)]), [null, "arm", null]);
});

test("picking one of several USB devices on the cable step arms auto-advance", () => {
  // With 2+ USB devices in auto mode, snap.device is null (connected = false) until the user picks one.
  assert.deepEqual(run([look(false, 1), look(false, 2), look(false, 3), look(true, 3)]), [null, null, null, "arm"]);
});
