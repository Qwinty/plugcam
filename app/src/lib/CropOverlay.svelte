<script lang="ts">
  // The crop frame over the preview, as in OBS: drag it to move, drag a corner or an edge to
  // resize. In "Match frame" mode it keeps the camera frame's shape, so what is kept fills the
  // frame without bars; in "Free" mode it has any shape, and the dock bar below the picture says
  // what that costs. Shift does the other mode for one drag. Positions are fractions of the
  // picture as shown (the preview shows the whole picture while this is open). Opening it never
  // reshapes the saved crop: only a mode switch or a drag does.
  import { onMount } from "svelte";
  import { cropEdit, finishCropEdit, updateCropDraft } from "./cropEdit.svelte";
  import {
    cropReadout,
    cropShortcutAction,
    dragCorner,
    dragEdge,
    edgeHandleShown,
    lockK,
    moveBy,
    rectOf,
    resizeBy,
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
  const picture = $derived<[number, number] | null>(known ? [pictureWidth, pictureHeight] : null);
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

  const k = $derived(picture ? lockK(picture, frame) : 1);
  const rect = $derived<Rect>(rectOf(cropEdit.draft));
  const readout = $derived(cropReadout(cropEdit.draft, cropEdit.aspect, picture, frame, rotation, mirror));

  // Edge handles only where the side is long enough on screen, and always the one being dragged:
  // it holds the pointer, so it must not go away under it.
  const edgeShown = (edge: "n" | "s" | "e" | "w", horizontal: boolean) =>
    area !== null &&
    edgeHandleShown(
      horizontal ? (rect.x1 - rect.x0) * area.w : (rect.y1 - rect.y0) * area.h,
      drag?.kind === "edge" && drag.edge === edge,
    );

  /** Frame shape kept (Match frame), unless Shift turns it round. */
  const lockFor = (shift: boolean) => (cropEdit.aspect === "frame") !== shift;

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
    if (d.kind === "move") updateCropDraft(moveBy(d.start, p.x - d.startX, p.y - d.startY));
    else if (d.kind === "corner") updateCropDraft(dragCorner(d.start, p, d.sx, d.sy, lock, k));
    else updateCropDraft(dragEdge(d.start, p, d.edge, lock, k));
  }

  function up() {
    drag = null;
  }

  onMount(() => {
    // Enter on a focused button presses that button (Cancel, Whole picture), and Esc in a list
    // closes the list: neither should end the editing.
    const key = (e: KeyboardEvent) => {
      const target = e.target instanceof Element ? e.target : null;
      if (e.defaultPrevented || e.ctrlKey || e.altKey || e.metaKey) return;
      const action = cropShortcutAction(e.key, { shiftKey: e.shiftKey, known, target });
      if (!action) return;
      e.preventDefault();
      if (action.kind === "cancel") finishCropEdit(false);
      else if (action.kind === "done") finishCropEdit(true);
      else {
        const r = rectOf(cropEdit.draft);
        updateCropDraft(
          action.resize ? resizeBy(r, action.dx, action.dy, cropEdit.aspect === "frame", k) : moveBy(r, action.dx, action.dy),
        );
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
        class:warn={readout.bars !== "none"}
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
    opacity: 1;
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
    opacity: 1;
    scale: 1;
    transition: border-color var(--dur-fast) var(--ease-out);
  }
  .frame.warn {
    border-color: var(--stage-warn);
  }
  .frame.idle {
    cursor: default;
  }
  @media (prefers-reduced-motion: no-preference) {
    .shade {
      transition: opacity 180ms var(--ease-out);
    }
    .frame {
      transition:
        opacity 180ms var(--ease-out),
        scale 180ms var(--ease-out),
        border-color var(--dur-fast) var(--ease-out);
    }
    @starting-style {
      .shade {
        opacity: 0;
      }
      .frame {
        opacity: 0;
        scale: 0.985;
      }
    }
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
    z-index: 2;
    border: 2px solid var(--stage-accent);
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
</style>
