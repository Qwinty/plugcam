// Run with `pnpm test` (Node strips the types of cropGeometry.ts itself).
import { test } from "node:test";
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import {
  MIN,
  rectOf,
  cropOf,
  lockK,
  locked,
  dragCorner,
  dragEdge,
  moveBy,
  resizeBy,
  inSource,
  bars,
  keptPixels,
  scaleUp,
  matchFrame,
  edgeHandleShown,
  cropReadout,
  cropShortcutAction,
  EDGE_MIN,
} from "./cropGeometry.ts";

const near = (a, b, msg) => assert.ok(Math.abs(a - b) < 1e-9, `${msg ?? ""} ${a} != ${b}`);
const rectNear = (r, e, msg) => {
  for (const key of ["x0", "y0", "x1", "y1"]) near(r[key], e[key], `${msg ?? ""} ${key}:`);
};
const width = (r) => r.x1 - r.x0;
const height = (r) => r.y1 - r.y0;
const inside = (r) => r.x0 >= 0 && r.y0 >= 0 && r.x1 <= 1 && r.y1 <= 1;

const FULL = { x0: 0, y0: 0, x1: 1, y1: 1 };
const WIDE = [1920, 1080];
const TALL = [1080, 1920];
// A 16:9 picture in a 16:9 frame: k = 1.
const K1 = lockK(WIDE, WIDE);
// A 16:9 picture in a 9:16 frame.
const K_PORTRAIT = lockK(WIDE, TALL);
const MID = { x0: 0.3, y0: 0.3, x1: 0.7, y1: 0.7 };

test("rectOf and cropOf are inverse", () => {
  const crop = { left: 10, right: 20, top: 5, bottom: 0 };
  rectNear(rectOf(crop), { x0: 0.1, y0: 0.05, x1: 0.8, y1: 1 });
  const back = cropOf(rectOf(crop));
  for (const side of Object.keys(crop)) near(back[side], crop[side], side);
  assert.deepEqual(cropOf(FULL), { left: 0, right: 0, top: 0, bottom: 0 });
});

test("lockK: height per unit of width", () => {
  near(K1, 1);
  near(lockK(WIDE, [1080, 1080]), 16 / 9);
  near(K_PORTRAIT, (16 * 16) / (9 * 9));
  near(lockK([0, 0], WIDE), 1);
  near(lockK(WIDE, [1920, 0]), 1);
});

test("locked keeps width and center and has the frame's shape", () => {
  const r = locked({ x0: 0.2, y0: 0.2, x1: 0.6, y1: 0.4 }, 16 / 9);
  near(width(r), 0.4);
  near(height(r), 0.4 * (16 / 9));
  near((r.x0 + r.x1) / 2, 0.4);
  assert.ok(inside(r));
});

test("locked fits the picture and keeps MIN", () => {
  // Whole 16:9 picture into a 9:16 frame: the width gives way, the height is all of it.
  const r = locked(FULL, K_PORTRAIT);
  near(height(r), 1);
  near(width(r), 1 / K_PORTRAIT);
  near(r.x0 + r.x1, 1);
  const tiny = locked({ x0: 0.5, y0: 0.5, x1: 0.51, y1: 0.51 }, 1);
  near(width(tiny), MIN);
  assert.ok(inside(tiny));
  // A frame wider than the picture: the height is under MIN unless the width grows.
  const flat = locked({ x0: 0.5, y0: 0.5, x1: 0.55, y1: 0.55 }, 0.2);
  assert.ok(height(flat) >= MIN - 1e-9);
});

for (const [name, sx, sy] of [
  ["nw", -1, -1],
  ["ne", 1, -1],
  ["sw", -1, 1],
  ["se", 1, 1],
]) {
  test(`free corner drag ${name}: the opposite corner stays, the corner follows the pointer`, () => {
    const ax = sx > 0 ? MID.x0 : MID.x1;
    const ay = sy > 0 ? MID.y0 : MID.y1;
    const p = { x: ax + sx * 0.2, y: ay + sy * 0.15 };
    const r = dragCorner(MID, p, sx, sy, false, 1);
    const [fx, fy] = [sx > 0 ? r.x0 : r.x1, sy > 0 ? r.y0 : r.y1];
    near(fx, ax);
    near(fy, ay);
    near(sx > 0 ? r.x1 : r.x0, p.x);
    near(sy > 0 ? r.y1 : r.y0, p.y);
  });

  test(`free corner drag ${name}: MIN and the picture's border`, () => {
    const ax = sx > 0 ? MID.x0 : MID.x1;
    const ay = sy > 0 ? MID.y0 : MID.y1;
    const past = dragCorner(MID, { x: ax - sx * 0.5, y: ay - sy * 0.5 }, sx, sy, false, 1);
    near(width(past), MIN);
    near(height(past), MIN);
    const out = dragCorner(MID, { x: sx * 5 + 0.5, y: sy * 5 + 0.5 }, sx, sy, false, 1);
    assert.ok(inside(out));
    near(sx > 0 ? out.x1 : out.x0, sx > 0 ? 1 : 0);
    near(sy > 0 ? out.y1 : out.y0, sy > 0 ? 1 : 0);
  });

  test(`locked corner drag ${name}: keeps the shape, the opposite corner stays`, () => {
    const k = 16 / 9;
    const start = locked(MID, k);
    const ax = sx > 0 ? start.x0 : start.x1;
    const ay = sy > 0 ? start.y0 : start.y1;
    for (const p of [
      { x: ax + sx * 0.15, y: ay + sy * 0.1 },
      { x: ax + sx * 0.05, y: ay + sy * 0.3 },
      { x: ax + sx * 3, y: ay + sy * 3 },
      { x: ax - sx * 3, y: ay - sy * 3 },
    ]) {
      const r = dragCorner(start, p, sx, sy, true, k);
      near(height(r) / width(r), k, "shape");
      near(sx > 0 ? r.x0 : r.x1, ax, "fixed x");
      near(sy > 0 ? r.y0 : r.y1, ay, "fixed y");
      assert.ok(inside(r), JSON.stringify(r));
      assert.ok(width(r) >= MIN - 1e-9);
    }
  });
}

test("locked corner drag follows whichever way the pointer went further", () => {
  const start = { x0: 0.2, y0: 0.2, x1: 0.4, y1: 0.4 };
  // Only y moves: the width follows the height.
  const r = dragCorner(start, { x: 0.4, y: 0.6 }, 1, 1, true, 1);
  near(width(r), 0.4);
  near(height(r), 0.4);
});

const EDGES = ["n", "s", "e", "w"];

test("free edge drag moves only that edge", () => {
  rectNear(dragEdge(MID, { x: 0.5, y: 0.1 }, "n", false, 1), { ...MID, y0: 0.1 });
  rectNear(dragEdge(MID, { x: 0.5, y: 0.9 }, "s", false, 1), { ...MID, y1: 0.9 });
  rectNear(dragEdge(MID, { x: 0.1, y: 0.5 }, "w", false, 1), { ...MID, x0: 0.1 });
  rectNear(dragEdge(MID, { x: 0.9, y: 0.5 }, "e", false, 1), { ...MID, x1: 0.9 });
});

test("free edge drag keeps MIN and stays inside the picture", () => {
  rectNear(dragEdge(MID, { x: 0.5, y: 0.9 }, "n", false, 1), { ...MID, y0: MID.y1 - MIN });
  rectNear(dragEdge(MID, { x: 0.5, y: 0.1 }, "s", false, 1), { ...MID, y1: MID.y0 + MIN });
  rectNear(dragEdge(MID, { x: 0.9, y: 0.5 }, "w", false, 1), { ...MID, x0: MID.x1 - MIN });
  rectNear(dragEdge(MID, { x: 0.1, y: 0.5 }, "e", false, 1), { ...MID, x1: MID.x0 + MIN });
  rectNear(dragEdge(MID, { x: 0.5, y: -4 }, "n", false, 1), { ...MID, y0: 0 });
  rectNear(dragEdge(MID, { x: 0.5, y: 4 }, "s", false, 1), { ...MID, y1: 1 });
  rectNear(dragEdge(MID, { x: -4, y: 0.5 }, "w", false, 1), { ...MID, x0: 0 });
  rectNear(dragEdge(MID, { x: 4, y: 0.5 }, "e", false, 1), { ...MID, x1: 1 });
});

test("locked edge drag: the opposite edge stays, the other dimension follows, centered", () => {
  const k = 16 / 9;
  const start = locked({ x0: 0.4, y0: 0.4, x1: 0.6, y1: 0.6 }, k);
  const cx = (start.x0 + start.x1) / 2;
  const cy = (start.y0 + start.y1) / 2;
  const e = dragEdge(start, { x: start.x0 + 0.15, y: 0 }, "e", true, k);
  near(e.x0, start.x0);
  near(e.x1, start.x0 + 0.15);
  near(height(e) / width(e), k);
  near((e.y0 + e.y1) / 2, cy);
  const w = dragEdge(start, { x: start.x1 - 0.15, y: 0 }, "w", true, k);
  near(w.x1, start.x1);
  near(width(w), 0.15);
  near((w.y0 + w.y1) / 2, cy);
  const s = dragEdge(start, { x: 0, y: start.y0 + 0.2 }, "s", true, k);
  near(s.y0, start.y0);
  near(height(s), 0.2);
  near(width(s), 0.2 / k);
  near((s.x0 + s.x1) / 2, cx);
  const n = dragEdge(start, { x: 0, y: start.y1 - 0.2 }, "n", true, k);
  near(n.y1, start.y1);
  near(height(n), 0.2);
  near((n.x0 + n.x1) / 2, cx);
});

for (const edge of EDGES) {
  test(`locked edge drag ${edge}: MIN and the border keep the shape`, () => {
    const k = 16 / 9;
    const start = locked({ x0: 0.4, y0: 0.3, x1: 0.6, y1: 0.5 }, k);
    for (const far of [-6, 6]) {
      const r = dragEdge(start, { x: far, y: far }, edge, true, k);
      near(height(r) / width(r), k, `${edge} ${far}`);
      assert.ok(inside(r), JSON.stringify(r));
      assert.ok(width(r) >= MIN - 1e-9 && height(r) >= MIN - 1e-9);
    }
  });
}

test("locked edge drag: the perpendicular border limits the dragged dimension too", () => {
  const k = 1;
  // Near the top: centered on y = 0.15, the height can reach 0.3, so the width stops at 0.3.
  const start = { x0: 0.1, y0: 0.1, x1: 0.3, y1: 0.2 + 0.1 };
  const cy = (start.y0 + start.y1) / 2;
  const r = dragEdge(start, { x: 0.99, y: 0 }, "e", true, k);
  near(r.x0, start.x0);
  near(width(r), 2 * cy);
  near(height(r), width(r));
  near(r.y0, 0);
  const near1 = dragEdge({ x0: 0.1, y0: 0.7, x1: 0.3, y1: 0.9 }, { x: 0, y: 0.95 }, "s", true, k);
  near(height(near1) / width(near1), 1);
  assert.ok(inside(near1));
});

test("Shift inverts the lock: a free drag with Shift held in Match frame mode", () => {
  const k = 16 / 9;
  const start = locked(MID, k);
  const matchFrameMode = true;
  const shift = (e) => matchFrameMode !== e;
  const p = { x: 0.9, y: start.y1 };
  const keepShape = dragCorner(start, p, 1, 1, shift(false), k);
  near(height(keepShape) / width(keepShape), k);
  const freed = dragCorner(start, p, 1, 1, shift(true), k);
  near(freed.x1, 0.9);
  near(freed.y1, start.y1);
  assert.ok(Math.abs(height(freed) / width(freed) - k) > 0.01);
});

test("moveBy keeps the size and stays inside the picture", () => {
  const r = moveBy(MID, 0.01, -0.01);
  rectNear(r, { x0: 0.31, y0: 0.29, x1: 0.71, y1: 0.69 });
  rectNear(moveBy(MID, 5, 5), { x0: 0.6, y0: 0.6, x1: 1, y1: 1 });
  rectNear(moveBy(MID, -5, -5), { x0: 0, y0: 0, x1: 0.4, y1: 0.4 });
  rectNear(moveBy(FULL, 0.01, 0.01), FULL);
});

test("resizeBy free moves the bottom-right corner, the top-left stays", () => {
  rectNear(resizeBy(MID, 0.01, 0, false, 1), { ...MID, x1: 0.71 });
  rectNear(resizeBy(MID, 0, -0.01, false, 1), { ...MID, y1: 0.69 });
  rectNear(resizeBy(MID, -5, -5, false, 1), { ...MID, x1: MID.x0 + MIN, y1: MID.y0 + MIN });
  rectNear(resizeBy(MID, 5, 5, false, 1), { ...MID, x1: 1, y1: 1 });
});

test("resizeBy locked: the other dimension follows the shape", () => {
  const k = 16 / 9;
  const start = { x0: 0.1, y0: 0.1, x1: 0.3, y1: 0.1 + 0.2 * k };
  const wider = resizeBy(start, 0.01, 0, true, k);
  near(width(wider), 0.21);
  near(height(wider), 0.21 * k);
  near(wider.x0, 0.1);
  near(wider.y0, 0.1);
  const taller = resizeBy(start, 0, 0.01, true, k);
  near(height(taller), 0.2 * k + 0.01);
  near(width(taller), (0.2 * k + 0.01) / k);
  const huge = resizeBy(start, 9, 0, true, k);
  assert.ok(inside(huge));
  near(height(huge) / width(huge), k);
  const tiny = resizeBy(start, -9, 0, true, k);
  assert.ok(width(tiny) >= MIN - 1e-9 && height(tiny) >= MIN - 1e-9);
  near(height(tiny) / width(tiny), k);
});

test("bars: whole picture against the frame", () => {
  assert.equal(bars(FULL, WIDE, WIDE), "none");
  assert.equal(bars(FULL, WIDE, TALL), "topBottom");
  assert.equal(bars(FULL, TALL, WIDE), "sides");
  assert.equal(bars(FULL, WIDE, [1080, 1080]), "topBottom");
  assert.equal(bars(FULL, [4000, 3000], [1920, 1080]), "sides");
  // No tolerance for the whole picture: under 1% off is still bars.
  assert.equal(bars(FULL, [1920, 1080], [1920, 1090]), "topBottom");
  assert.equal(bars(FULL, [1920, 1080], [1930, 1080]), "sides");
});

test("bars: a square crop of a 16:9 picture in a 16:9 frame leaves bars at the sides", () => {
  const square = { x0: 0.3, x1: 0.3 + 0.5625, y0: 0, y1: 1 };
  assert.equal(bars(square, WIDE, WIDE), "sides");
  // A wide crop of a tall picture in a tall frame.
  const wide = { x0: 0, x1: 1, y0: 0.4, y1: 0.5 };
  assert.equal(bars(wide, TALL, TALL), "topBottom");
});

test("bars: within 1% the crop fills the frame", () => {
  // 1920 x 1080 picture, 20% off the left and right: 1152 x 1080; the frame 16:15 is exact.
  const crop = { x0: 0.2, y0: 0, x1: 0.8, y1: 1 };
  assert.deepEqual(keptPixels(crop, WIDE), [1152, 1080]);
  assert.equal(bars(crop, WIDE, [1152, 1080]), "none");
  assert.equal(bars(crop, WIDE, [1160, 1080]), "none");
  assert.equal(bars(crop, WIDE, [1200, 1080]), "sides");
  assert.equal(bars(crop, WIDE, [1100, 1080]), "topBottom");
  // A frame-shaped crop of any size.
  const r = locked(MID, K1);
  assert.equal(bars(r, WIDE, WIDE), "none");
});

test("keptPixels: even sizes like the converter", () => {
  assert.deepEqual(keptPixels(FULL, [1921, 1081]), [1921, 1081]);
  const [w, h] = keptPixels({ x0: 0.1234, y0: 0.0501, x1: 0.9, y1: 0.77 }, [1921, 1081]);
  assert.equal(w % 2, 0);
  assert.equal(h % 2, 0);
  // 12.34% of 1921 = 237.05 -> 237 -> even 236; right 10% = 192 -> to = 1729; len = 1493 -> 1492.
  assert.equal(w, 1492);
  // Never under 2 pixels.
  assert.deepEqual(keptPixels({ x0: 0.5, y0: 0.5, x1: 0.5, y1: 0.5 }, [1920, 1080]), [2, 2]);
  assert.deepEqual(keptPixels({ x0: 0.25, y0: 0, x1: 1, y1: 0.5 }, WIDE), [1440, 540]);
});

test("scaleUp: only when the kept pixels have to be stretched", () => {
  assert.equal(scaleUp(FULL, WIDE, WIDE), false);
  // 4K picture, 1080p frame: shrunk, not stretched.
  assert.equal(scaleUp(FULL, [3840, 2160], WIDE), false);
  // A 1080p picture in a 4K frame.
  assert.equal(scaleUp(FULL, WIDE, [3840, 2160]), true);
  // A small crop of a 1080p picture in a 1080p frame.
  assert.equal(scaleUp(locked(MID, K1), WIDE, WIDE), true);
  // With bars the picture is scaled to fit: a 16:9 picture in a 9:16 frame fills the width.
  assert.equal(scaleUp(FULL, WIDE, TALL), false);
  assert.equal(scaleUp(FULL, WIDE, [1620, 2880]), false);
  assert.equal(scaleUp(FULL, WIDE, [2160, 3840]), true);
  // Within 1% is not "scaled up".
  assert.equal(scaleUp(FULL, WIDE, [1930, 1086]), false);
});

test("Free to Match frame reshapes only when there would be bars", () => {
  const k = lockK(WIDE, WIDE);
  const free = { x0: 0.2, y0: 0.1, x1: 0.8, y1: 0.4 };
  const reshaped = matchFrame(free, WIDE, WIDE);
  assert.notDeepEqual(reshaped, free);
  near((height(reshaped) * 1080) / (width(reshaped) * 1920), 9 / 16);
  rectNear(reshaped, locked(free, k));
  // Already the frame's shape: untouched, not even re-centered.
  const fine = { x0: 0.1, y0: 0.2, x1: 0.5, y1: 0.2 + 0.4 };
  assert.equal(bars(fine, WIDE, WIDE), "none");
  assert.equal(matchFrame(fine, WIDE, WIDE), fine);
  // The whole picture in a frame of another shape reshapes too.
  assert.notEqual(matchFrame(FULL, WIDE, TALL), FULL);
  assert.equal(bars(matchFrame(FULL, WIDE, TALL), WIDE, TALL), "none");
});

// A rect that every edit must give back: inside the picture and at least MIN each way.
const valid = (r, msg = "") => {
  assert.ok(inside(r), `${msg} outside ${JSON.stringify(r)}`);
  assert.ok(width(r) >= MIN - 1e-9, `${msg} too narrow ${JSON.stringify(r)}`);
  assert.ok(height(r) >= MIN - 1e-9, `${msg} too short ${JSON.stringify(r)}`);
};

test("locked edits near a border keep MIN each way: 1920x1080 picture in a 9:16 frame", () => {
  // A free crop along the bottom 10%: no room below it for the frame's shape at MIN.
  const k = K_PORTRAIT;
  const strip = { x0: 0.1, y0: 0.9, x1: 0.5, y1: 1 };
  // Shift-drag of the lower-right corner.
  const c = dragCorner(strip, { x: 0.12, y: 1 }, 1, 1, true, k);
  valid(c, "corner");
  near(height(c) / width(c), k, "corner shape");
  // The opposite (top-left) corner is kept where it can be: x yes, y only as far as it fits.
  near(c.x0, 0.1);
  near(width(c), MIN);
  // The other corners and the edges.
  for (const [sx, sy] of [[-1, -1], [1, -1], [-1, 1], [1, 1]]) {
    for (const p of [{ x: 0, y: 0 }, { x: 0.5, y: 0.95 }, { x: 1, y: 1 }, { x: 0.3, y: 0.3 }]) {
      const r = dragCorner(strip, p, sx, sy, true, k);
      valid(r, `corner ${sx},${sy}`);
      near(height(r) / width(r), k, `corner ${sx},${sy} shape`);
    }
  }
  for (const edge of EDGES) {
    for (const p of [{ x: 0, y: 0 }, { x: 0.5, y: 0.95 }, { x: 1, y: 1 }, { x: 0.3, y: 0.3 }]) {
      const r = dragEdge(strip, p, edge, true, k);
      valid(r, `edge ${edge}`);
      near(height(r) / width(r), k, `edge ${edge} shape`);
    }
  }
  // Keyboard: Shift+arrows.
  for (const [dw, dh] of [[0.01, 0], [-0.01, 0], [0, 0.01], [0, -0.01], [-5, 0], [0, -5]]) {
    const r = resizeBy(strip, dw, dh, true, k);
    valid(r, `resize ${dw},${dh}`);
    near(height(r) / width(r), k, `resize ${dw},${dh} shape`);
  }
  // The exact numbers of the failing case: 192 x 108 px at least, never 60 x 108.
  const [kw] = keptPixels(c, WIDE);
  assert.ok(kw >= 192, `kept ${kw}px wide`);
});

test("locked edits keep MIN each way for any start, pointer and shape", () => {
  let seed = 7;
  const rnd = () => (seed = (seed * 16807) % 2147483647) / 2147483647;
  for (const k of [K_PORTRAIT, 1, 9 / 16, lockK(TALL, WIDE), lockK(WIDE, [1440, 1080])]) {
    for (let i = 0; i < 400; i++) {
      const w = MIN + rnd() * (1 - MIN);
      const h = MIN + rnd() * (1 - MIN);
      const x0 = rnd() * (1 - w);
      const y0 = rnd() * (1 - h);
      const start = { x0, y0, x1: x0 + w, y1: y0 + h };
      const p = { x: rnd() * 1.4 - 0.2, y: rnd() * 1.4 - 0.2 };
      const msg = `k=${k} ${JSON.stringify(start)} ${JSON.stringify(p)}`;
      for (const [sx, sy] of [[-1, -1], [1, -1], [-1, 1], [1, 1]]) {
        const r = dragCorner(start, p, sx, sy, true, k);
        valid(r, msg);
        near(height(r) / width(r), k, msg);
      }
      for (const edge of EDGES) {
        const r = dragEdge(start, p, edge, true, k);
        valid(r, msg);
        near(height(r) / width(r), k, msg);
      }
      const r = resizeBy(start, (rnd() - 0.5) * 0.1, (rnd() - 0.5) * 0.1, true, k);
      valid(r, msg);
      near(height(r) / width(r), k, msg);
    }
  }
});

test("locked edits keep the fixed side and the shape where MIN fits (no regression)", () => {
  const k = 16 / 9;
  const start = locked({ x0: 0.2, y0: 0.2, x1: 0.5, y1: 0.4 }, k);
  const c = dragCorner(start, { x: 0.7, y: 0.5 }, 1, 1, true, k);
  near(c.x0, start.x0);
  near(c.y0, start.y0);
  near(height(c) / width(c), k);
  const e = dragEdge(start, { x: 0.6, y: 0 }, "e", true, k);
  near(e.x0, start.x0);
  near((e.y0 + e.y1) / 2, (start.y0 + start.y1) / 2);
  const r = resizeBy(start, 0.01, 0, true, k);
  near(r.x0, start.x0);
  near(r.y0, start.y0);
  near(width(r), width(start) + 0.01);
});

test("free resize near the bottom-right keeps MIN too", () => {
  const r = resizeBy({ x0: 0.95, y0: 0.95, x1: 1, y1: 1 }, 0.01, 0.01, false, 1);
  valid(r);
});

test("an edge handle stays while it is dragged, even on a side under 64px", () => {
  assert.equal(edgeHandleShown(EDGE_MIN, false), true);
  assert.equal(edgeHandleShown(EDGE_MIN - 1, false), false);
  assert.equal(edgeHandleShown(EDGE_MIN - 1, true), true);
  assert.equal(edgeHandleShown(10, true), true);
});

test("cropReadout reports unknown picture, clean full frame, bars, upscaled, and mirrored cases", () => {
  const noCrop = { left: 0, right: 0, top: 0, bottom: 0 };
  assert.deepEqual(cropReadout(noCrop, "frame", null, WIDE, 0, false), {
    known: false,
    aspect: "frame",
    bars: "none",
    upscaled: false,
    cropped: false,
  });
  assert.deepEqual(cropReadout({ left: 10, right: 10, top: 0, bottom: 0 }, "free", [0, 0], WIDE, 0, false), {
    known: false,
    aspect: "free",
    bars: "none",
    upscaled: false,
    cropped: true,
  });
  assert.deepEqual(cropReadout(noCrop, "frame", WIDE, WIDE, 0, false), {
    known: true,
    aspect: "frame",
    kept: WIDE,
    bars: "none",
    upscaled: false,
    cropped: false,
  });
  assert.deepEqual(cropReadout({ left: 13, right: 12, top: 10, bottom: 23 }, "free", WIDE, WIDE, 0, false), {
    known: true,
    aspect: "free",
    kept: [1442, 724],
    bars: "topBottom",
    upscaled: false,
    cropped: true,
  });
  assert.deepEqual(cropReadout({ left: 25, right: 25, top: 25, bottom: 25 }, "frame", WIDE, WIDE, 0, false), {
    known: true,
    aspect: "frame",
    kept: [960, 540],
    bars: "none",
    upscaled: true,
    cropped: true,
  });
  assert.deepEqual(cropReadout({ left: 10.01, right: 79.99, top: 10, bottom: 80 }, "free", WIDE, WIDE, 0, true), {
    known: true,
    aspect: "free",
    kept: [194, 108],
    bars: "topBottom",
    upscaled: false,
    cropped: true,
  });
});

test("cropShortcutAction honors crop dock container vs radio and button focus", () => {
  const el = (tokens) => ({
    closest(selector) {
      return selector
        .split(",")
        .map((s) => s.trim())
        .some((part) => tokens.includes(part))
        ? true
        : null;
    },
  });
  // Programmatic focus on the non-interactive crop dock container (div[role=region][tabindex=-1]).
  const dock = el(["div", "[role=region]"]);
  assert.deepEqual(cropShortcutAction("ArrowRight", { shiftKey: false, known: true, target: dock }), {
    kind: "nudge",
    dx: 0.01,
    dy: 0,
    resize: false,
  });
  assert.deepEqual(cropShortcutAction("ArrowDown", { shiftKey: true, known: true, target: dock }), {
    kind: "nudge",
    dx: 0,
    dy: 0.01,
    resize: true,
  });
  assert.deepEqual(cropShortcutAction("Enter", { shiftKey: false, known: true, target: dock }), { kind: "done" });
  assert.deepEqual(cropShortcutAction("Escape", { shiftKey: false, known: true, target: dock }), { kind: "cancel" });

  // Adjacent branch: user-focused mode radio (<button role="radio">) owns arrows & Enter, Esc still cancels.
  const radio = el(["button", "[role=radio]", "[role=radiogroup]"]);
  assert.equal(cropShortcutAction("ArrowLeft", { shiftKey: false, known: true, target: radio }), null);
  assert.equal(cropShortcutAction("ArrowRight", { shiftKey: false, known: true, target: radio }), null);
  assert.equal(cropShortcutAction("Enter", { shiftKey: false, known: true, target: radio }), null);
  assert.deepEqual(cropShortcutAction("Escape", { shiftKey: false, known: true, target: radio }), { kind: "cancel" });

  // Adjacent branch: focused Cancel / Whole picture / Done button owns Enter, Esc still cancels.
  const button = el(["button"]);
  assert.equal(cropShortcutAction("Enter", { shiftKey: false, known: true, target: button }), null);
  assert.deepEqual(cropShortcutAction("Escape", { shiftKey: false, known: true, target: button }), { kind: "cancel" });

  // Listbox owns Escape, Enter, and arrows; unknown picture disables arrow nudge.
  const listbox = el(["[role=listbox]"]);
  assert.equal(cropShortcutAction("Escape", { shiftKey: false, known: true, target: listbox }), null);
  assert.equal(cropShortcutAction("ArrowRight", { shiftKey: false, known: false, target: dock }), null);
  assert.deepEqual(cropShortcutAction("Enter", { shiftKey: false, known: false, target: dock }), { kind: "done" });
});

test("keptPixels and bars match Rust in_source + rect across all 8 (rotation, mirror) combos", () => {
  const cases = JSON.parse(readFileSync(new URL("./crop-cases.json", import.meta.url), "utf8"));
  for (const c of cases) {
    const turned = c.rotation === 90 || c.rotation === 270;
    const shown = turned ? [c.source[1], c.source[0]] : [c.source[0], c.source[1]];
    const rect = rectOf(c.crop);
    const snapshot = { ...rect };
    assert.deepEqual(keptPixels(rect, shown, c.rotation, c.mirror), c.kept, c.name);
    assert.equal(bars(rect, shown, c.frame, c.rotation, c.mirror), c.bars, c.name);
    // Display rectangle is never mutated by readout or mode-switch calculations.
    assert.deepEqual(rect, snapshot, `${c.name}: rect unchanged`);
  }
  // Exact R2/R3 repro: mirror on flips 192x108 (fills) into 194x108 (topBottom bars),
  // and Free -> Match frame snaps to even source pixels so the warning clears (192x108, bars="none"),
  // without mutating the input rect or reshaping already-fitting crops.
  const r2 = rectOf({ left: 10.01, right: 79.99, top: 10, bottom: 80 });
  const r2Copy = { ...r2 };
  assert.equal(matchFrame(r2, WIDE, WIDE, 0, false), r2);
  const reshaped = matchFrame(r2, WIDE, WIDE, 0, true);
  assert.notEqual(reshaped, r2);
  assert.deepEqual(r2, r2Copy);
  assert.equal(bars(reshaped, WIDE, WIDE, 0, true), "none");
  assert.deepEqual(keptPixels(reshaped, WIDE, 0, true), [192, 108]);
  // Sweep all 8 (rotation, mirror) combos x 4 output frames on tight ~10% crops: matchFrame always clears bars.
  for (const rotation of [0, 90, 180, 270]) {
    const shown = rotation === 90 || rotation === 270 ? [1080, 1920] : [1920, 1080];
    for (const mirror of [false, true]) {
      for (const frame of [WIDE, [1440, 1080], [1080, 1080], TALL]) {
        const tight = rectOf({ left: 10.01, right: 79.99, top: 10.01, bottom: 79.99 });
        const matched = matchFrame(tight, shown, frame, rotation, mirror);
        assert.equal(bars(matched, shown, frame, rotation, mirror), "none", `rot=${rotation} mirror=${mirror} frame=${frame}`);
        assert.ok(inside(matched), `inside rot=${rotation} mirror=${mirror} frame=${frame}`);
        assert.ok(width(matched) >= MIN - 1e-4 && height(matched) >= MIN - 1e-4, `MIN rot=${rotation} mirror=${mirror} frame=${frame}`);
      }
    }
  }
  // inSource is pure and handles all 8 (rotation, mirror) combinations.
  assert.deepEqual(inSource({ left: 1, right: 2, top: 3, bottom: 4 }, 0, true), { left: 2, right: 1, top: 3, bottom: 4 });
  assert.deepEqual(inSource({ left: 1, right: 2, top: 3, bottom: 4 }, 90, false), { left: 3, top: 2, right: 4, bottom: 1 });
});
