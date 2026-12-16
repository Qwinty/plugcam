import assert from "node:assert/strict";
import test from "node:test";

import { createPreviewGate, decodePreviewPacket } from "./previewGate.ts";

function framePacket(gen, jpegBytes) {
  const buf = new ArrayBuffer(12 + jpegBytes.length);
  const out = new Uint8Array(buf);
  out.set([0x50, 0x47, 0x45, 0x4e], 0); // "PGEN"
  new DataView(buf).setBigUint64(4, BigInt(gen), true);
  out.set(jpegBytes, 12);
  return buf;
}

test("decodePreviewPacket parses framed PGEN packets and falls back to gen 0 for raw JPEGs", () => {
  const jpeg = new Uint8Array([0xff, 0xd8, 0xff, 0xe0, 0x00, 0x10]);
  const framed = decodePreviewPacket(framePacket(42, jpeg));
  assert.equal(framed.gen, 42);
  assert.deepEqual(new Uint8Array(framed.jpeg), jpeg);

  const largeGen = 0x0000_1234_5678_9abc;
  assert.equal(decodePreviewPacket(framePacket(largeGen, jpeg)).gen, largeGen);

  const rawBuf = jpeg.buffer.slice(0);
  const raw = decodePreviewPacket(rawBuf);
  assert.equal(raw.gen, 0);
  assert.equal(raw.jpeg, rawBuf);
});

test("delayed pre-pause JPEG arriving after resume is rejected before decode in both event orders", () => {
  for (const order of ["snapshot-then-clear", "clear-then-snapshot"]) {
    const gate = createPreviewGate();
    assert.equal(gate.advanceGen(10), true);

    if (order === "snapshot-then-clear") {
      // Resume snapshot advances minGen first, then the earlier preview-clear arrives.
      assert.equal(gate.advanceGen(12), true);
      assert.equal(gate.advanceGen(12), false);
    } else {
      // preview-clear arrives first, then the resume snapshot arrives with the same generation.
      assert.equal(gate.advanceGen(12), true);
      assert.equal(gate.advanceGen(12), false);
    }

    // Delayed pre-pause frame (gen 10) arrives while active (resumed): dropped before decode.
    assert.equal(gate.begin(10, true), null);

    // Fresh post-resume frame (gen 12) is accepted and drawn.
    const fresh = gate.begin(12, true);
    assert.notEqual(fresh, null);
    assert.equal(gate.finish(fresh, true), true);
    gate.end();
  }
});

test("fresh post-resume frame survives a late preview-clear, while an in-flight stale decode is discarded", () => {
  const gate = createPreviewGate();
  assert.equal(gate.advanceGen(10), true);

  // Start decoding a pre-pause frame (gen 10).
  const stale = gate.begin(10, true);
  assert.notEqual(stale, null);

  // Pause+resume bumps generation to 12 while gen 10 is still decoding.
  assert.equal(gate.advanceGen(12), true);
  assert.equal(gate.finish(stale, true), false);
  gate.end();

  // Fresh post-resume frame (gen 12) arrives and draws before the late preview-clear(12).
  const fresh = gate.begin(12, true);
  assert.notEqual(fresh, null);
  assert.equal(gate.finish(fresh, true), true);
  gate.end();

  // Late preview-clear(12) must not trigger a canvas clear and erase the fresh frame.
  assert.equal(gate.advanceGen(12), false);
});

test("frames arriving while paused or while another decode is running are dropped", () => {
  const gate = createPreviewGate();

  assert.equal(gate.begin(0, false), null);

  const inFlight = gate.begin(0, true);
  assert.notEqual(inFlight, null);
  assert.equal(gate.begin(0, true), null);

  // Even before clear() or advanceGen() runs, a decode finishing while paused must not draw.
  assert.equal(gate.finish(inFlight, false), false);
  gate.end();

  // clear() invalidates an in-flight decode even when generation did not advance.
  const sameGen = gate.begin(0, true);
  assert.notEqual(sameGen, null);
  gate.clear();
  assert.equal(gate.finish(sameGen, true), false);
  gate.end();

  const next = gate.begin(0, true);
  assert.notEqual(next, null);
  assert.equal(gate.finish(next, true), true);
  gate.end();
});
