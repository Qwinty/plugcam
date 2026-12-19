// The geometry of the crop frame, kept apart from the components so it can be tested by Node
// directly: no imports, and only TypeScript that Node can strip. A `Rect` is the kept part of
// the picture as fractions of it (0..1); `picture` is the phone's picture as shown (after
// rotation) and `frame` the camera frame, both in pixels.

export type Rect = { x0: number; y0: number; x1: number; y1: number };
export type BarsKind = "none" | "sides" | "topBottom";
export type Rotation = 0 | 90 | 180 | 270;
export type CropAspectMode = "frame" | "free";
export type CropReadout =
  | { known: false; aspect: CropAspectMode; bars: "none"; upscaled: false; cropped: boolean }
  | { known: true; aspect: CropAspectMode; kept: Size; bars: BarsKind; upscaled: boolean; cropped: boolean };
type Point = { x: number; y: number };
type Size = [number, number];
type Sides = { left: number; right: number; top: number; bottom: number };

/** Smallest frame: a tenth of the picture each way. */
export const MIN = 0.1;

const clamp = (v: number, lo: number, hi: number) => Math.min(hi, Math.max(lo, v));
const unit = (v: number) => clamp(v, 0, 1);

/** From the saved percents. */
export function rectOf(crop: Sides): Rect {
  return { x0: crop.left / 100, y0: crop.top / 100, x1: 1 - crop.right / 100, y1: 1 - crop.bottom / 100 };
}

/** To percents. */
export function cropOf(r: Rect): Sides {
  const c = (v: number) => Math.min(100, Math.max(0, v * 100));
  return { left: c(r.x0), top: c(r.y0), right: c(1 - r.x1), bottom: c(1 - r.y1) };
}

/**
 * Height per unit of width, in picture fractions, of a frame with the camera frame's shape:
 * what is kept then fills the frame without bars.
 */
export function lockK(picture: Size, frame: Size): number {
  const [pw, ph] = picture;
  const [fw, fh] = frame;
  if (!(pw > 0 && ph > 0 && fw > 0 && fh > 0)) return 1;
  return (pw * fh) / (ph * fw);
}

/** Smallest width of the frame's shape, so that its height is not under `MIN` either. */
const minWidth = (k: number) => Math.max(MIN, MIN / k);

/** Where a side of `size` starting at `at` lies inside 0..1: moved only as far as it has to be. */
const placed = (at: number, size: number) => clamp(at, 0, Math.max(0, 1 - size));

/** The widest frame of the right shape that fits, keeping the old one's width and center. */
export function locked(r: Rect, k: number): Rect {
  const w = Math.min(Math.min(1, 1 / k), Math.max(minWidth(k), r.x1 - r.x0));
  const h = w * k;
  const cx = clamp((r.x0 + r.x1) / 2, w / 2, 1 - w / 2);
  const cy = clamp((r.y0 + r.y1) / 2, h / 2, 1 - h / 2);
  return { x0: unit(cx - w / 2), x1: unit(cx + w / 2), y0: unit(cy - h / 2), y1: unit(cy + h / 2) };
}

/** A corner dragged to `p`; the opposite one stays put. `sx`/`sy` say which corner (-1 = left/top). */
export function dragCorner(start: Rect, p: Point, sx: -1 | 1, sy: -1 | 1, lock: boolean, k: number): Rect {
  const ax = sx > 0 ? start.x0 : start.x1;
  const ay = sy > 0 ? start.y0 : start.y1;
  // Room from the fixed corner towards the dragged one.
  const roomX = sx > 0 ? 1 - ax : ax;
  const roomY = sy > 0 ? 1 - ay : ay;
  let w = Math.min(roomX, Math.max(MIN, (p.x - ax) * sx));
  let h = Math.min(roomY, Math.max(MIN, (p.y - ay) * sy));
  if (lock) {
    // Follow whichever way the pointer went further. Where the room next to the fixed corner is
    // too small for the shape at `MIN`, the shape wins and the corner gives way (see `placed`).
    w = Math.max(w, h / k);
    w = Math.max(minWidth(k), Math.min(w, roomX, roomY / k));
    h = w * k;
  }
  const x0 = placed(sx > 0 ? ax : ax - w, w);
  const y0 = placed(sy > 0 ? ay : ay - h, h);
  return { x0, y0, x1: x0 + w, y1: y0 + h };
}

/**
 * An edge dragged to `p`. Free: only that edge moves. Locked: the opposite edge stays put and
 * the other dimension follows, centered, so the shape is kept.
 */
export function dragEdge(start: Rect, p: Point, edge: "n" | "s" | "e" | "w", lock: boolean, k: number): Rect {
  const r = { ...start };
  if (!lock) {
    if (edge === "n") r.y0 = clamp(p.y, 0, start.y1 - MIN);
    else if (edge === "s") r.y1 = clamp(p.y, start.y0 + MIN, 1);
    else if (edge === "w") r.x0 = clamp(p.x, 0, start.x1 - MIN);
    else r.x1 = clamp(p.x, start.x0 + MIN, 1);
    return r;
  }
  if (edge === "e" || edge === "w") {
    const cy = (start.y0 + start.y1) / 2;
    const fixed = edge === "e" ? start.x0 : start.x1;
    const room = edge === "e" ? 1 - fixed : fixed;
    // The frame stays centered on the other axis, so it can grow only as far as the nearer border.
    const maxW = Math.min(room, (2 * Math.min(cy, 1 - cy)) / k);
    const want = edge === "e" ? p.x - fixed : fixed - p.x;
    const w = Math.max(minWidth(k), Math.min(maxW, want));
    const h = w * k;
    // Where even `MIN` does not fit, the frame is moved just enough to stay inside.
    const x0 = placed(edge === "e" ? fixed : fixed - w, w);
    const y0 = placed(cy - h / 2, h);
    return { x0, x1: x0 + w, y0, y1: y0 + h };
  }
  const cx = (start.x0 + start.x1) / 2;
  const fixed = edge === "s" ? start.y0 : start.y1;
  const room = edge === "s" ? 1 - fixed : fixed;
  const maxH = Math.min(room, 2 * Math.min(cx, 1 - cx) * k);
  const want = edge === "s" ? p.y - fixed : fixed - p.y;
  const h = Math.max(minWidth(k) * k, Math.min(maxH, want));
  const w = h / k;
  const x0 = placed(cx - w / 2, w);
  const y0 = placed(edge === "s" ? fixed : fixed - h, h);
  return { x0, x1: x0 + w, y0, y1: y0 + h };
}

/** The frame moved, with its size and inside the picture. */
export function moveBy(r: Rect, dx: number, dy: number): Rect {
  const w = r.x1 - r.x0;
  const h = r.y1 - r.y0;
  const x0 = clamp(r.x0 + dx, 0, 1 - w);
  const y0 = clamp(r.y0 + dy, 0, 1 - h);
  return { x0, y0, x1: x0 + w, y1: y0 + h };
}

/**
 * The frame resized by moving its bottom-right corner, the top-left one staying. Locked: a
 * change of width (or, when there is none, of height) takes the other dimension along.
 */
export function resizeBy(r: Rect, dw: number, dh: number, lock: boolean, k: number): Rect {
  const w = r.x1 - r.x0;
  const h = r.y1 - r.y0;
  if (!lock) {
    const x0 = Math.min(r.x0, 1 - MIN);
    const y0 = Math.min(r.y0, 1 - MIN);
    return { x0, y0, x1: clamp(r.x0 + w + dw, x0 + MIN, 1), y1: clamp(r.y0 + h + dh, y0 + MIN, 1) };
  }
  const maxW = Math.min(1 - r.x0, (1 - r.y0) / k);
  const nw = Math.max(minWidth(k), Math.min(maxW, dw !== 0 ? w + dw : (h + dh) / k));
  // Too close to the bottom or right border for `MIN` at this shape: the corner moves up or left.
  const x0 = placed(r.x0, nw);
  const y0 = placed(r.y0, nw * k);
  return { x0, y0, x1: x0 + nw, y1: y0 + nw * k };
}

/**
 * The same cut in the coordinates of the decoded picture, before rotation and mirroring.
 * Exact port of `Crop::in_source` in `src-tauri/src/frame.rs`.
 */
export function inSource(c: Sides, rotation: Rotation, mirror: boolean): Sides {
  const { left, right, top, bottom } = mirror
    ? { left: c.right, right: c.left, top: c.top, bottom: c.bottom }
    : c;
  if (rotation === 90) return { left: top, top: right, right: bottom, bottom: left };
  if (rotation === 180) return { left: right, right: left, top: bottom, bottom: top };
  if (rotation === 270) return { left: bottom, top: left, right: top, bottom: right };
  return { left, right, top, bottom };
}

/** Exact inverse of `inSource`, matching `Crop::from_source` in `src-tauri/src/frame.rs`. */
function fromSource(src: Sides, rotation: Rotation, mirror: boolean): Sides {
  const unrotated =
    rotation === 90
      ? { left: src.bottom, top: src.left, right: src.top, bottom: src.right }
      : rotation === 180
        ? { left: src.right, right: src.left, top: src.bottom, bottom: src.top }
        : rotation === 270
          ? { left: src.top, top: src.right, right: src.bottom, bottom: src.left }
          : { ...src };
  return mirror
    ? { left: unrotated.right, right: unrotated.left, top: unrotated.top, bottom: unrotated.bottom }
    : unrotated;
}

/**
 * The part of the picture that is kept, in displayed pixels: what `Crop::in_source` followed by
 * `Crop::rect` in the frame converter makes of it (sides in hundredths of a percent, cut on even
 * source pixels, at least 2, then turned into display orientation).
 */
export function keptPixels(r: Rect, picture: Size, rotation: Rotation = 0, mirror = false): Size {
  const rawSides: Sides = {
    left: Math.round(unit(r.x0) * 10000),
    right: Math.round(unit(1 - r.x1) * 10000),
    top: Math.round(unit(r.y0) * 10000),
    bottom: Math.round(unit(1 - r.y1) * 10000),
  };
  if (rawSides.left === 0 && rawSides.right === 0 && rawSides.top === 0 && rawSides.bottom === 0) {
    return [picture[0], picture[1]];
  }
  const src = inSource(rawSides, rotation, mirror);
  const turned = rotation === 90 || rotation === 270;
  const [srcW, srcH] = turned ? [picture[1], picture[0]] : [picture[0], picture[1]];
  const span = (size: number, start: number, end: number): number => {
    if (start === 0 && end === 0) return size;
    const a = Math.floor((size * start) / 10000) & ~1;
    const b = size - Math.floor((size * end) / 10000);
    return Math.min(Math.max(Math.max(b - a, 0) & ~1, 2), size - a);
  };
  const cw = span(srcW, src.left, src.right);
  const ch = span(srcH, src.top, src.bottom);
  return turned ? [ch, cw] : [cw, ch];
}

/** What the kept part does inside the frame: fills it, or leaves bars at the sides or top and bottom. */
export function bars(r: Rect, picture: Size, frame: Size, rotation: Rotation = 0, mirror = false): BarsKind {
  const [fw, fh] = frame;
  const side = (a: number, b: number): BarsKind => (a > b ? "topBottom" : a < b ? "sides" : "none");
  if (r.x0 <= 0 && r.y0 <= 0 && r.x1 >= 1 && r.y1 >= 1) {
    return side(picture[0] * fh, picture[1] * fw);
  }
  const [cw, ch] = keptPixels(r, picture, rotation, mirror);
  const a = cw * fh;
  const b = ch * fw;
  // The converter stretches a shape within 1% of the frame's to fill it.
  if (Math.abs(a - b) * 100 <= Math.max(a, b)) return "none";
  return side(a, b);
}

/**
 * Snaps a frame-shaped rectangle to even source pixels so Rust's `in_source` + even-pixel `rect`
 * alignment satisfies the 1% `fills` rule even on tight (~10%) crops.
 */
function snapToPixels(r: Rect, picture: Size, frame: Size, rotation: Rotation, mirror: boolean): Rect {
  const turned = rotation === 90 || rotation === 270;
  const [srcW, srcH] = turned ? [picture[1], picture[0]] : [picture[0], picture[1]];
  const [tw, th] = turned ? [frame[1], frame[0]] : [frame[0], frame[1]];
  if (!(srcW >= 2 && srcH >= 2 && tw > 0 && th > 0)) return r;

  const src = inSource({ left: r.x0, right: 1 - r.x1, top: r.y0, bottom: 1 - r.y1 }, rotation, mirror);
  const evenFloor = (v: number) => Math.max(2, Math.floor(v) & ~1);
  const evenCeil = (v: number) => Math.ceil(v / 2) * 2;
  const maxW = evenFloor(srcW);
  const maxH = evenFloor(srcH);
  const minW = Math.min(maxW, Math.max(2, evenCeil(srcW * MIN)));
  const minH = Math.min(maxH, Math.max(2, evenCeil(srcH * MIN)));

  const fillsRatio = (w: number, h: number) => {
    const a = w * th;
    const b = h * tw;
    return Math.abs(a - b) * 100 <= Math.max(a, b);
  };

  let cw = clamp(Math.round(((1 - src.left - src.right) * srcW) / 2) * 2, minW, maxW);
  let ch = clamp(Math.round(((cw * th) / tw) / 2) * 2, minH, maxH);
  cw = clamp(Math.round(((ch * tw) / th) / 2) * 2, minW, maxW);

  // If rounding to even pixels still misses 1% (tiny crops), nudge to the nearest filling even pair.
  if (!fillsRatio(cw, ch)) {
    let best: [number, number] | null = null;
    let bestDist = Infinity;
    for (let dw = -6; dw <= 6; dw += 2) {
      const w = cw + dw;
      if (w < minW || w > maxW) continue;
      const idealH = (w * th) / tw;
      for (const h of [Math.floor(idealH / 2) * 2, Math.ceil(idealH / 2) * 2]) {
        if (h < minH || h > maxH || !fillsRatio(w, h)) continue;
        const dist = Math.abs(w - cw) + Math.abs(h - ch);
        if (dist < bestDist) {
          bestDist = dist;
          best = [w, h];
        }
      }
    }
    if (best) [cw, ch] = best;
  }

  const cx = (src.left + (1 - src.right)) / 2;
  const cy = (src.top + (1 - src.bottom)) / 2;
  const fromX = clamp(Math.round((cx * srcW - cw / 2) / 2) * 2, 0, srcW - cw);
  const fromY = clamp(Math.round((cy * srcH - ch / 2) / 2) * 2, 0, srcH - ch);

  // `Math.ceil(px * 10000 / size)` is the exact inverse of Rust's `floor(size * u / 10000)` for size <= 10000.
  const toFrac = (cutPx: number, size: number) => (cutPx <= 0 ? 0 : Math.ceil((cutPx * 10000) / size) / 10000);
  const snappedSrc: Sides = {
    left: toFrac(fromX, srcW),
    right: toFrac(srcW - (fromX + cw), srcW),
    top: toFrac(fromY, srcH),
    bottom: toFrac(srcH - (fromY + ch), srcH),
  };
  const disp = fromSource(snappedSrc, rotation, mirror);
  return { x0: unit(disp.left), x1: unit(1 - disp.right), y0: unit(disp.top), y1: unit(1 - disp.bottom) };
}

/** Frame switched from Free to Match frame: reshaped only when the bars would show. */
export function matchFrame(r: Rect, picture: Size, frame: Size, rotation: Rotation = 0, mirror = false): Rect {
  if (bars(r, picture, frame, rotation, mirror) === "none") return r;
  const fit = locked(r, lockK(picture, frame));
  return bars(fit, picture, frame, rotation, mirror) === "none"
    ? fit
    : snapToPixels(fit, picture, frame, rotation, mirror);
}

/** Shortest side of the frame, in CSS pixels, that still shows an idle edge handle. */
export const EDGE_MIN = 64;

/** An edge handle is shown on a long enough side, and always while it is the one being dragged. */
export function edgeHandleShown(sidePx: number, dragging: boolean): boolean {
  return dragging || sidePx >= EDGE_MIN;
}

/** Shared pixel/bars/upscaled readout for both the crop overlay and the crop dock bar. */
export function cropReadout(
  draft: Sides,
  aspect: CropAspectMode,
  picture: Size | null,
  frame: Size,
  rotation: Rotation = 0,
  mirror = false,
): CropReadout {
  const cropped = draft.left !== 0 || draft.right !== 0 || draft.top !== 0 || draft.bottom !== 0;
  if (!picture || !(picture[0] > 0 && picture[1] > 0)) {
    return { known: false, aspect, bars: "none", upscaled: false, cropped };
  }
  const r = rectOf(draft);
  const kept = keptPixels(r, picture, rotation, mirror);
  const barsKind = bars(r, picture, frame, rotation, mirror);
  const upscaled = barsKind === "none" && scaleUp(r, picture, frame, rotation, mirror);
  return { known: true, aspect, kept, bars: barsKind, upscaled, cropped };
}

/** Whether the kept part has to be scaled up (by more than 1%) to fill its place in the frame. */
export function scaleUp(r: Rect, picture: Size, frame: Size, rotation: Rotation = 0, mirror = false): boolean {
  const [cw, ch] = keptPixels(r, picture, rotation, mirror);
  const [fw, fh] = frame;
  let outW = fw;
  let outH = fh;
  if (bars(r, picture, frame, rotation, mirror) !== "none") {
    // As `fit` in the frame converter: the largest rectangle of the kept shape that fits.
    if (cw * fh > ch * fw) {
      outW = fw;
      outH = Math.min(fh, Math.max(1, Math.floor((ch * fw + cw / 2) / cw)));
    } else {
      outW = Math.min(fw, Math.max(1, Math.floor((cw * fh + ch / 2) / ch)));
      outH = fh;
    }
  }
  return Math.min(outW / cw, outH / ch) > 1.01;
}

export const CROP_OWN_ENTER = "button, a, input, select, textarea, [role=listbox], [role=option], [contenteditable]";
export const CROP_OWN_ESC = "input, select, textarea, [role=listbox], [role=option], [contenteditable]";
export const CROP_OWN_ARROWS =
  "input, select, textarea, [role=listbox], [role=option], [role=slider], [role=radiogroup], [role=radio], [contenteditable]";
export const CROP_NUDGE_STEP = 0.01;

export type CropShortcutAction =
  | { kind: "cancel" }
  | { kind: "done" }
  | { kind: "nudge"; dx: number; dy: number; resize: boolean };

const CROP_ARROWS: Record<string, [number, number]> = {
  ArrowLeft: [-CROP_NUDGE_STEP, 0],
  ArrowRight: [CROP_NUDGE_STEP, 0],
  ArrowUp: [0, -CROP_NUDGE_STEP],
  ArrowDown: [0, CROP_NUDGE_STEP],
};

/** Maps a window keydown during crop mode to a crop-level shortcut, respecting focused controls. */
export function cropShortcutAction(
  key: string,
  opts: { shiftKey: boolean; known: boolean; target: { closest(selector: string): unknown } | null },
): CropShortcutAction | null {
  if (key === "Escape" && !opts.target?.closest(CROP_OWN_ESC)) return { kind: "cancel" };
  if (key === "Enter" && !opts.target?.closest(CROP_OWN_ENTER)) return { kind: "done" };
  if (key in CROP_ARROWS && opts.known && !opts.target?.closest(CROP_OWN_ARROWS)) {
    const [dx, dy] = CROP_ARROWS[key];
    return { kind: "nudge", dx, dy, resize: opts.shiftKey };
  }
  return null;
}
