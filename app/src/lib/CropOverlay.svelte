<script lang="ts">
  // The crop frame over the preview, as in OBS: drag it to move, drag a corner or an edge to
  // resize. In "Match frame" mode it keeps the camera frame's shape, so what is kept fills the
  // frame without bars; in "Free" mode it has any shape, and the bar under the picture says what
  // that costs. Shift does the other mode for one drag. Positions are fractions of the picture as
  // shown (the preview shows the whole picture while this is open). Opening it never reshapes the
  // saved crop: only a mode switch or a drag does.
  import { onMount } from "svelte";
  import { cropEdit, finishCropEdit, NO_CROP } from "./cropEdit.svelte";
  import type { CropAspect } from "./api";
  import { t } from "./i18n";
  import {
    bars,
    cropOf,
    dragCorner,
    dragEdge,
    edgeHandleShown,
    keptPixels,
    lockK,
    matchFrame,
    modeAfterKey,
    moveBy,
    rectOf,
    resizeBy,
    scaleUp,
  } from "./cropGeometry";
  import type { Rect, Rotation } from "./cropGeometry";

  let {
    frameWidth,
    frameHeight,
    pictureWidth,
    pictureHeight,
    rotation = 0,
    mirror = false,
  }: {
    /** The camera frame (the preview JPEG has its shape). */
    frameWidth: number;
    frameHeight: number;
    /** The phone's picture as shown, i.e. after rotation; 0 while unknown (reconnecting). */
    pictureWidth: number;
    pictureHeight: number;
    /** Clockwise degrees applied to the source picture. */
    rotation?: Rotation;
    /** Whether the shown picture is mirrored horizontally. */
    mirror?: boolean;
  } = $props();

  let boxWidth = $state(0);
  let boxHeight = $state(0);

  const known = $derived(pictureWidth > 0 && pictureHeight > 0);
  const picture = $derived<[number, number]>([pictureWidth, pictureHeight]);
  const frame = $derived<[number, number]>([frameWidth, frameHeight]);

  // Where the picture is on screen: the frame is letterboxed in the stage, and the picture
  // in the frame.
  const area = $derived.by(() => {
    if (!boxWidth || !boxHeight || !frameWidth || !frameHeight) return null;
    const scale = Math.min(boxWidth / frameWidth, boxHeight / frameHeight);
    const fx = (boxWidth - frameWidth * scale) / 2;
    const fy = (boxHeight - frameHeight * scale) / 2;
    const pw = pictureWidth || frameWidth;
    const ph = pictureHeight || frameHeight;
    const fit = Math.min(frameWidth / pw, frameHeight / ph);
    const w = pw * fit * scale;
    const h = ph * fit * scale;
    return { x: fx + (frameWidth * scale - w) / 2, y: fy + (frameHeight * scale - h) / 2, w, h };
  });

  const k = $derived(known ? lockK(picture, frame) : 1);
  const rect = $derived<Rect>(rectOf(cropEdit.draft));

  const barsKind = $derived(known ? bars(rect, picture, frame, rotation, mirror) : "none");
  const upscaled = $derived(known && barsKind === "none" && scaleUp(rect, picture, frame, rotation, mirror));
  const BARS_TEXT = { sides: "crop.bars.sides", topBottom: "crop.bars.topBottom" } as const;
  const info = $derived.by(() => {
    if (!known) return t("crop.waiting");
    const [w, h] = keptPixels(rect, picture, rotation, mirror);
    const size = t("crop.pixels", { w, h });
    if (barsKind !== "none") return `${size} · ${t(BARS_TEXT[barsKind])}`;
    return upscaled ? `${size} · ${t("crop.upscaled")}` : size;
  });

  // Edge handles only where the side is long enough on screen, and always the one being dragged:
  // it holds the pointer, so it must not go away under it.
  const edgeShown = (edge: "n" | "s" | "e" | "w", horizontal: boolean) =>
    area !== null &&
    edgeHandleShown(
      horizontal ? (rect.x1 - rect.x0) * area.w : (rect.y1 - rect.y0) * area.h,
      drag?.kind === "edge" && drag.edge === edge,
    );

  function save(r: Rect) {
    cropEdit.draft = cropOf(r);
  }

  /** Frame shape kept (Match frame), unless Shift turns it round. */
  const lockFor = (shift: boolean) => (cropEdit.aspect === "frame") !== shift;

  function setMode(mode: CropAspect) {
    if (!known || mode === cropEdit.aspect) return;
    cropEdit.aspect = mode;
    // Going back to the frame's shape reshapes the crop only when it would leave bars.
    if (mode === "frame") save(matchFrame(rect, picture, frame, rotation, mirror));
  }

  type Drag =
    | { kind: "move"; startX: number; startY: number; start: Rect }
    | { kind: "corner"; start: Rect; sx: -1 | 1; sy: -1 | 1 }
    | { kind: "edge"; start: Rect; edge: "n" | "s" | "e" | "w" };
  let drag = $state.raw<Drag | null>(null);

  /** Pointer position in picture fractions. */
  function at(e: PointerEvent) {
    const a = area!;
    const box = (e.currentTarget as HTMLElement).closest(".crop-overlay")!.getBoundingClientRect();
    return { x: (e.clientX - box.left - a.x) / a.w, y: (e.clientY - box.top - a.y) / a.h };
  }

  function down(e: PointerEvent, make: (p: { x: number; y: number }, start: Rect) => Drag) {
    if (!area || !known || e.button !== 0) return;
    e.preventDefault();
    e.stopPropagation();
    (e.currentTarget as HTMLElement).setPointerCapture(e.pointerId);
    drag = make(at(e), { ...rect });
  }

  function move(e: PointerEvent) {
    if (!drag || !area || !known) return;
    e.stopPropagation(); // a handle's move would reach the frame's handler too
    // The button was let go where no pointerup reached us: the drag is over.
    if (e.buttons === 0) {
      drag = null;
      return;
    }
    const p = at(e);
    const d = drag;
    // Checked on every move, so Shift can be pressed or let go in the middle of a drag.
    const lock = lockFor(e.shiftKey);
    if (d.kind === "move") save(moveBy(d.start, p.x - d.startX, p.y - d.startY));
    else if (d.kind === "corner") save(dragCorner(d.start, p, d.sx, d.sy, lock, k));
    else save(dragEdge(d.start, p, d.edge, lock, k));
  }

  function up() {
    drag = null;
  }

  let modeButtons: Partial<Record<CropAspect, HTMLButtonElement>> = {};

  /** Arrow keys inside the mode group switch the mode and move the focus along. */
  function modeKey(e: KeyboardEvent) {
    if (!known || e.ctrlKey || e.altKey || e.metaKey) return;
    const next = modeAfterKey(cropEdit.aspect, e.key);
    if (!next) return;
    e.preventDefault();
    setMode(next);
    modeButtons[next]?.focus();
  }

  function fullFrame() {
    cropEdit.draft = { ...NO_CROP };
  }

  onMount(() => {
    // Enter on a focused button presses that button (Cancel, Whole picture), and Esc in a list
    // closes the list: neither should end the editing.
    const OWN_ENTER = "button, a, input, select, textarea, [role=listbox], [role=option], [contenteditable]";
    const OWN_ESC = "input, select, textarea, [role=listbox], [role=option], [contenteditable]";
    const OWN_ARROWS =
      "input, select, textarea, [role=listbox], [role=option], [role=slider], [role=radiogroup], [role=radio], [contenteditable]";
    const STEP = 0.01;
    const ARROWS: Record<string, [number, number]> = {
      ArrowLeft: [-STEP, 0],
      ArrowRight: [STEP, 0],
      ArrowUp: [0, -STEP],
      ArrowDown: [0, STEP],
    };
    const key = (e: KeyboardEvent) => {
      const target = e.target instanceof Element ? e.target : null;
      if (e.defaultPrevented || e.ctrlKey || e.altKey || e.metaKey) return;
      if (e.key === "Escape" && !target?.closest(OWN_ESC)) finishCropEdit(false);
      else if (e.key === "Enter" && !target?.closest(OWN_ENTER)) finishCropEdit(true);
      else if (e.key in ARROWS && known && !target?.closest(OWN_ARROWS)) {
        const [dx, dy] = ARROWS[e.key];
        const r = rectOf(cropEdit.draft);
        save(e.shiftKey ? resizeBy(r, dx, dy, cropEdit.aspect === "frame", k) : moveBy(r, dx, dy));
        e.preventDefault();
      }
    };
    window.addEventListener("keydown", key);
    return () => window.removeEventListener("keydown", key);
  });

  const CORNERS: { sx: -1 | 1; sy: -1 | 1; name: string }[] = [
    { sx: -1, sy: -1, name: "nw" },
    { sx: 1, sy: -1, name: "ne" },
    { sx: -1, sy: 1, name: "sw" },
    { sx: 1, sy: 1, name: "se" },
  ];
  const EDGES: { edge: "n" | "s" | "e" | "w"; horizontal: boolean }[] = [
    { edge: "n", horizontal: true },
    { edge: "s", horizontal: true },
    { edge: "w", horizontal: false },
    { edge: "e", horizontal: false },
  ];
</script>

<div class="crop-overlay" bind:clientWidth={boxWidth} bind:clientHeight={boxHeight}>
  {#if area}
    <div class="picture" style:left="{area.x}px" style:top="{area.y}px" style:width="{area.w}px" style:height="{area.h}px">
      <div class="shade">
        <div
          class="hole"
          style:left="{rect.x0 * 100}%"
          style:top="{rect.y0 * 100}%"
          style:width="{(rect.x1 - rect.x0) * 100}%"
          style:height="{(rect.y1 - rect.y0) * 100}%">
        </div>
      </div>
      <div
        class="frame"
        class:warn={barsKind !== "none"}
        class:idle={!known}
        role="presentation"
        style:left="{rect.x0 * 100}%"
        style:top="{rect.y0 * 100}%"
        style:width="{(rect.x1 - rect.x0) * 100}%"
        style:height="{(rect.y1 - rect.y0) * 100}%"
        onpointerdown={(e) => down(e, (p, start) => ({ kind: "move", startX: p.x, startY: p.y, start }))}
        onpointermove={move}
        onpointerup={up}
        onpointercancel={up}>
        <span class="third v1"></span><span class="third v2"></span>
        <span class="third h1"></span><span class="third h2"></span>
        {#each EDGES as c (c.edge)}
          {#if edgeShown(c.edge, c.horizontal)}
            <span
              class="edge {c.edge}"
              role="presentation"
              onpointerdown={(e) => down(e, (_, start) => ({ kind: "edge", start, edge: c.edge }))}
              onpointermove={move}
              onpointerup={up}
              onpointercancel={up}></span>
          {/if}
        {/each}
        {#each CORNERS as c (c.name)}
          <span
            class="handle {c.name}"
            role="presentation"
            onpointerdown={(e) => down(e, (_, start) => ({ kind: "corner", start, sx: c.sx, sy: c.sy }))}
            onpointermove={move}
            onpointerup={up}
            onpointercancel={up}></span>
        {/each}
      </div>
    </div>
  {/if}

  <span class="chip hint">{t("crop.hint")}</span>

  <div class="bar">
    <div class="modes" role="radiogroup" aria-label={t("crop.mode")}>
      <button
        type="button"
        role="radio"
        bind:this={modeButtons.frame}
        aria-checked={cropEdit.aspect === "frame"}
        tabindex={cropEdit.aspect === "frame" ? 0 : -1}
        disabled={!known}
        onkeydown={modeKey}
        onclick={() => setMode("frame")}>{t("crop.mode.frame")}</button>
      <button
        type="button"
        role="radio"
        bind:this={modeButtons.free}
        aria-checked={cropEdit.aspect === "free"}
        tabindex={cropEdit.aspect === "free" ? 0 : -1}
        disabled={!known}
        onkeydown={modeKey}
        onclick={() => setMode("free")}>{t("crop.mode.free")}</button>
    </div>
    <span class="chip info" class:warn={barsKind !== "none"} aria-live="polite">{info}</span>
    <div class="actions">
      <button class="btn" onclick={fullFrame}>{t("crop.full")}</button>
      <button class="btn" data-testid="crop-cancel" onclick={() => finishCropEdit(false)}>{t("crop.cancel")}</button>
      <button class="btn primary" onclick={() => finishCropEdit(true)}>{t("crop.done")}</button>
    </div>
  </div>
</div>

<style>
  .crop-overlay {
    position: absolute;
    inset: 0;
    z-index: 2;
    touch-action: none;
    user-select: none;
  }
  .picture {
    position: absolute;
  }
  /* Darkens the picture outside the frame; the frame itself is not clipped, so its handles
     stay whole at the picture's edges. */
  .shade {
    position: absolute;
    inset: 0;
    overflow: hidden;
    pointer-events: none;
  }
  .hole {
    position: absolute;
    box-shadow: 0 0 0 9999px rgb(0 0 0 / 0.55);
  }
  .frame {
    position: absolute;
    box-sizing: border-box;
    border: 2px solid #fff;
    box-shadow: 0 0 0 1px rgb(0 0 0 / 0.5);
    cursor: move;
    transition-property: border-color;
    transition-duration: 150ms;
  }
  .frame.warn {
    border-color: var(--warn);
  }
  .frame.idle {
    cursor: default;
  }
  .third {
    position: absolute;
    background: rgb(255 255 255 / 0.35);
    pointer-events: none;
  }
  .v1,
  .v2 {
    top: 0;
    bottom: 0;
    width: 1px;
  }
  .v1 {
    left: 33.333%;
  }
  .v2 {
    left: 66.667%;
  }
  .h1,
  .h2 {
    left: 0;
    right: 0;
    height: 1px;
  }
  .h1 {
    top: 33.333%;
  }
  .h2 {
    top: 66.667%;
  }
  .handle,
  .edge {
    position: absolute;
    /* Above the buttons, which are above the frame. */
    z-index: 2;
    border: 2px solid var(--accent);
    border-radius: 3px;
    background: #fff;
    box-shadow: 0 1px 3px rgb(0 0 0 / 0.5);
  }
  .idle .handle,
  .idle .edge {
    opacity: 0.5;
  }
  .handle {
    width: 14px;
    height: 14px;
  }
  /* A bigger invisible target than the shape shown. */
  .handle::after {
    content: "";
    position: absolute;
    inset: -10px;
  }
  .edge {
    box-sizing: border-box;
    z-index: 1;
  }
  .edge::after {
    content: "";
    position: absolute;
    inset: -8px;
  }
  .edge.n,
  .edge.s {
    left: calc(50% - 9px);
    width: 18px;
    height: 6px;
    cursor: ns-resize;
  }
  .edge.e,
  .edge.w {
    top: calc(50% - 9px);
    width: 6px;
    height: 18px;
    cursor: ew-resize;
  }
  /* Centered on the border: it is 2px wide, so the bar's middle is 1px outside the padding box. */
  .edge.n {
    top: -4px;
  }
  .edge.s {
    bottom: -4px;
  }
  .edge.w {
    left: -4px;
  }
  .edge.e {
    right: -4px;
  }
  .nw {
    left: -2px;
    top: -2px;
    cursor: nwse-resize;
  }
  .se {
    right: -2px;
    bottom: -2px;
    cursor: nwse-resize;
  }
  .ne {
    right: -2px;
    top: -2px;
    cursor: nesw-resize;
  }
  .sw {
    left: -2px;
    bottom: -2px;
    cursor: nesw-resize;
  }

  .chip {
    padding: 4px 10px;
    border-radius: 12px;
    background: rgb(0 0 0 / 0.55);
    backdrop-filter: blur(8px);
    color: #fff;
    font-size: 12px;
    font-variant-numeric: tabular-nums;
    text-wrap: pretty;
    pointer-events: none;
  }
  .hint {
    position: absolute;
    z-index: 1;
    inset-block-start: 12px;
    inset-inline-start: 12px;
    max-width: calc(100% - 24px);
  }
  .bar {
    position: absolute;
    z-index: 1;
    inset-inline: 12px;
    inset-block-end: 12px;
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 8px;
    pointer-events: none;
  }
  .info {
    flex: 1 1 140px;
    min-width: 0;
    transition-property: color, background-color;
    transition-duration: 150ms;
  }
  .info.warn {
    background: color-mix(in srgb, var(--warn) 28%, rgb(0 0 0 / 0.65));
    color: #fff;
    box-shadow: inset 0 0 0 1px color-mix(in srgb, var(--warn) 70%, transparent);
  }
  .actions {
    display: flex;
    flex-wrap: wrap;
    gap: 8px;
    margin-inline-start: auto;
  }
  .modes {
    display: flex;
    padding: 2px;
    gap: 2px;
    border: 1px solid rgb(255 255 255 / 0.25);
    border-radius: 15px;
    background: rgb(0 0 0 / 0.6);
    backdrop-filter: blur(8px);
    pointer-events: auto;
  }
  .modes button {
    height: 26px;
    padding: 0 12px;
    border: 0;
    border-radius: 13px;
    background: transparent;
    color: rgb(255 255 255 / 0.8);
    font: inherit;
    font-size: 13px;
    white-space: nowrap;
    cursor: pointer;
    transition-property: background-color, color;
    transition-duration: 150ms;
  }
  .modes button:hover:not(:disabled):not([aria-checked="true"]) {
    background: rgb(255 255 255 / 0.12);
  }
  .modes button[aria-checked="true"] {
    background: rgb(255 255 255 / 0.9);
    color: #111;
    font-weight: 600;
  }
  .modes button:disabled {
    opacity: 0.5;
    cursor: default;
  }
  .modes button:focus-visible,
  .btn:focus-visible {
    outline: 2px solid #fff;
    outline-offset: 1px;
  }
  .btn {
    pointer-events: auto;
    height: 30px;
    padding: 0 14px;
    border: 1px solid rgb(255 255 255 / 0.25);
    border-radius: 15px;
    background: rgb(0 0 0 / 0.6);
    backdrop-filter: blur(8px);
    color: #fff;
    font: inherit;
    font-size: 13px;
    cursor: pointer;
    transition-property: scale, background-color;
    transition-duration: 150ms;
  }
  .btn:hover {
    background: rgb(40 40 40 / 0.8);
  }
  .btn:active {
    scale: 0.96;
  }
  .btn.primary {
    border-color: transparent;
    background: var(--accent);
    color: var(--on-accent);
    font-weight: 600;
  }
</style>
