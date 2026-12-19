<script lang="ts">
  // Live copy of what "Plugcam Camera" shows. Frames come as JPEG over a Tauri channel,
  // and only while the window is visible.
  import { onMount } from "svelte";
  import { Video, VideoOff, LoaderCircle, Crop as CropIcon, Pause, Play } from "@lucide/svelte";
  import { subscribePreview, onPreviewClear, setPreviewActive, setPreviewWidth, setCropPreview, setVideoPaused } from "./api";
  import type { Crop, CropAspect } from "./api";
  import type { Rotation } from "./cropGeometry";
  import CropBar from "./CropBar.svelte";
  import CropOverlay from "./CropOverlay.svelte";
  import { cropEdit, startCropEdit, finishCropEdit } from "./cropEdit.svelte";
  import { t } from "./i18n";
  import { createPreviewGate } from "./previewGate";
  import type { MicMeter } from "./status";
  import MicGlyph from "./MicGlyph.svelte";

  let {
    streaming,
    cameraOn,
    paused,
    previewGeneration = 0,
    live,
    lag,
    apps,
    empty,
    waiting,
    crop,
    cropAspect,
    rotation = 0,
    mirror = false,
    frame,
    picture,
    mic,
  }: {
    streaming: boolean;
    cameraOn: boolean;
    /** The camera is on but its video is paused: apps and this stage show a neutral slate. */
    paused: boolean;
    /** Monotonic preview generation from the backend; advances on clear so delayed pre-pause JPEGs drop. */
    previewGeneration?: number;
    /** Chip over the picture while streaming, e.g. "30 fps". */
    live: string;
    /** Wi-Fi lag in the live chip, or `null` when it does not apply. */
    lag: string | null;
    /** Line below the stage telling apps which camera/microphone to pick. */
    apps: string;
    /** What the stage says with no picture and the camera off. */
    empty: { title: string; hint: string };
    /** What it says while the camera is on but no frame has come yet. */
    waiting: { title: string; hint: string };
    /** The saved crop, for the crop button. */
    crop: Crop;
    /** The shape the saved crop was drawn in. */
    cropAspect: CropAspect;
    /** Clockwise degrees applied to the picture. */
    rotation?: Rotation;
    /** Whether the picture is mirrored horizontally. */
    mirror?: boolean;
    /** The camera frame's size. */
    frame: [number, number];
    /** The phone's picture as shown (after rotation); `null` while not streaming. */
    picture: [number, number] | null;
    /** The phone microphone while it is live: the name apps pick and its voice level; `null` otherwise. */
    mic: { name: string; meter: MicMeter } | null;
  } = $props();

  let canvas: HTMLCanvasElement;
  let ctx: CanvasRenderingContext2D | null = null;
  let hasFrame = $state(false);
  const previewGate = createPreviewGate();

  function clearCanvas() {
    if (ctx) ctx.clearRect(0, 0, canvas.width, canvas.height);
    hasFrame = false;
  }

  onMount(() => {
    // A CPU-backed canvas: with GPU decoding of 40 JPEGs a second WebView2's GPU process holds
    // about 500 MB more memory for nothing.
    ctx = canvas.getContext("2d", { willReadFrequently: true })!;
    previewGate.advanceGen(previewGeneration);
    const subscribed = subscribePreview(async ({ gen, jpeg }) => {
      const token = previewGate.begin(gen, cameraOn && !paused);
      if (token === null) return; // drop rather than queue or decode while paused or stale
      try {
        const bitmap = await createImageBitmap(new Blob([jpeg], { type: "image/jpeg" }));
        try {
          if (!previewGate.finish(token, cameraOn && !paused)) return;
          if (canvas.width !== bitmap.width || canvas.height !== bitmap.height) {
            canvas.width = bitmap.width;
            canvas.height = bitmap.height;
          }
          ctx!.drawImage(bitmap, 0, 0);
          hasFrame = true;
        } finally {
          bitmap.close();
        }
      } finally {
        previewGate.end();
      }
    });
    // The window can be rebuilt (a language change) while the frame is open: the new stage
    // asks for the whole picture again.
    subscribed.then(() => {
      if (cropEdit.active) setCropPreview(true);
    });
    const unlisten = onPreviewClear((gen) => {
      if (previewGate.advanceGen(gen)) clearCanvas();
    });
    const onVisibility = () => setPreviewActive(!document.hidden);
    document.addEventListener("visibilitychange", onVisibility);

    // Ask for JPEGs as wide as the picture is on screen (it is letterboxed inside the canvas).
    let sentWidth = 0;
    const measure = () => {
      const aspect = canvas.width / canvas.height || 16 / 9;
      const shown = Math.min(canvas.clientWidth, canvas.clientHeight * aspect) * devicePixelRatio;
      const width = Math.ceil(shown / 16) * 16;
      if (width > 0 && width !== sentWidth) {
        sentWidth = width;
        setPreviewWidth(width);
      }
    };
    const sizer = new ResizeObserver(measure);
    sizer.observe(canvas);
    // Moving to a monitor with other scaling keeps the CSS size but changes the pixels.
    let scale = matchMedia(`(resolution: ${devicePixelRatio}dppx)`);
    const onScale = () => {
      scale.removeEventListener("change", onScale);
      scale = matchMedia(`(resolution: ${devicePixelRatio}dppx)`);
      scale.addEventListener("change", onScale);
      measure();
    };
    scale.addEventListener("change", onScale);
    return () => {
      previewGate.clear();
      ctx = null;
      sizer.disconnect();
      scale.removeEventListener("change", onScale);
      document.removeEventListener("visibilitychange", onVisibility);
      unlisten.then((f) => f());
    };
  });

  // A frame that was still on its way when pause started must not show, even after resume.
  $effect(() => {
    const advanced = previewGate.advanceGen(previewGeneration);
    if (advanced || !cameraOn || paused) {
      if (!advanced) previewGate.clear();
      clearCanvas();
    }
  });

  // Nothing to draw the frame on once the camera is off or paused.
  $effect(() => {
    if ((!cameraOn || paused) && cropEdit.active) finishCropEdit(false);
  });

  const togglePause = () =>
    setVideoPaused(!paused).catch((e) => console.error(paused ? "resuming the video:" : "pausing the video:", e));
</script>

{#snippet voiceOrb(m: { name: string; meter: MicMeter })}
  <div class="chip"><span class="dot"></span>{t("live.mic")}</div>
  <div class="orb" aria-hidden="true">
    <span class="ring" style:scale={1 + m.meter.level * 0.5} style:opacity={0.2 + m.meter.level * 0.8}></span>
    <span class="ring outline" style:scale={1.08 + m.meter.peak * 0.6} style:opacity={m.meter.peak * 0.9}></span>
    <span class="orb-icon"><MicGlyph size={30} level={m.meter.level} hot={m.meter.hot} stage /></span>
  </div>
{/snippet}

<div class="viewer">
  <div class="stage" class:dim={cameraOn && !streaming && hasFrame}>
    <canvas bind:this={canvas} width="960" height="540" class:hidden={!hasFrame || paused}></canvas>

    {#if paused}
      <div class="empty paused" class:voice={!!mic}>
        {#if mic}
          {@render voiceOrb(mic)}
        {:else}
          <VideoOff size={32} aria-hidden="true" />
        {/if}
        <span class="title">{t("video.paused")}</span>
        <span class="hint">{mic ? t("video.paused.mic", { name: mic.name }) : t("video.paused.hint")}</span>
      </div>
    {:else if !hasFrame && !cameraOn && mic}
      <div class="empty voice">
        {@render voiceOrb(mic)}
        <span class="title">{t("preview.mic.title")}</span>
        <span class="hint">{t("preview.mic.hint", { name: mic.name })}</span>
        <span class="sub">{t("preview.mic.sub")}</span>
      </div>
    {:else if !hasFrame}
      <div class="empty">
        {#if cameraOn}
          <LoaderCircle size={28} class="spin" aria-hidden="true" />
          <span class="title">{waiting.title}</span>
          {#if waiting.hint}<span class="hint">{waiting.hint}</span>{/if}
        {:else}
          <Video size={32} aria-hidden="true" />
          <span class="title">{empty.title}</span>
          {#if empty.hint}<span class="hint">{empty.hint}</span>{/if}
        {/if}
      </div>
    {/if}

    {#if streaming && hasFrame && !paused}
      <div class="chip" class:crop-hidden={cropEdit.active} aria-hidden="true">
        <span class="dot"></span>{live}
        {#if lag}<span class="chip-sep"></span><span class="chip-lag">{lag}</span>{/if}
        {#if mic}<span class="chip-sep"></span><MicGlyph size={14} level={mic.meter.level} hot={mic.meter.hot} stage />{/if}
      </div>
    {/if}

    {#if cameraOn && (hasFrame || paused)}
      <div class="stage-actions" class:crop-hidden={cropEdit.active} inert={cropEdit.active}>
        {#if streaming && hasFrame && !paused}
          <button
            type="button"
            class="stage-btn crop-btn"
            data-testid="crop-btn"
            title={t("crop.edit")}
            aria-label={t("crop.edit")}
            onclick={(e) => startCropEdit(crop, cropAspect, e.currentTarget)}>
            <CropIcon size={18} aria-hidden="true" />
          </button>
        {/if}
        <button
          type="button"
          class="stage-btn pause-btn"
          class:paused
          title={t(paused ? "video.resume" : "video.pause")}
          aria-label={t(paused ? "video.resume" : "video.pause")}
          onclick={togglePause}>
          {#if paused}
            <Play size={16} class="play-icon" aria-hidden="true" />
          {:else}
            <Pause size={16} aria-hidden="true" />
          {/if}
        </button>
      </div>
    {/if}

    {#if cropEdit.active}
      <CropOverlay
        frameWidth={frame[0]}
        frameHeight={frame[1]}
        pictureWidth={picture?.[0] ?? 0}
        pictureHeight={picture?.[1] ?? 0}
        {rotation}
        {mirror} />
    {/if}
  </div>

  <div class="dock" data-testid="dock" class:cropping={cropEdit.active}>
    <p class="apps dock-layer" inert={cropEdit.active}>{apps}</p>
    <div class="dock-crop dock-layer" inert={!cropEdit.active}>
      <CropBar active={cropEdit.active} savedCrop={crop} savedAspect={cropAspect} {frame} {picture} {rotation} {mirror} />
    </div>
  </div>
</div>

<style>
  .viewer {
    flex: 1;
    min-height: 0;
    display: flex;
    flex-direction: column;
    gap: 8px;
    container: viewer / inline-size;
  }
  .stage {
    flex: 1;
    position: relative;
    min-height: 0;
    border-radius: 8px;
    overflow: hidden;
    background: var(--stage);
    outline: 1px solid var(--stage-outline);
    outline-offset: -1px;
  }
  /* Fixed-height dock cell stacking `.apps` and `<CropBar>` in the same grid area so entering or
     leaving crop mode never resizes `.stage` or `<canvas>` by even 1px. */
  .dock {
    flex: none;
    display: grid;
    align-items: stretch;
    block-size: 80px;
    overflow: hidden;
  }
  @container viewer (min-width: 780px) {
    .dock {
      block-size: 46px;
    }
  }
  @container viewer (max-width: 499px) {
    .dock {
      block-size: 106px;
    }
  }
  .dock-layer {
    grid-area: 1 / 1;
    min-width: 0;
    min-height: 0;
  }
  .apps {
    margin: 0;
    align-self: center;
    font-size: 12px;
    color: var(--text-2);
    text-align: center;
    text-wrap: balance;
    opacity: 1;
    translate: 0 0;
    visibility: visible;
    transition:
      opacity 180ms var(--ease-out),
      translate 180ms var(--ease-out),
      visibility 0s linear 0s;
  }
  .dock.cropping .apps {
    opacity: 0;
    translate: 0 4px;
    visibility: hidden;
    pointer-events: none;
    transition:
      opacity 140ms var(--ease-out),
      translate 140ms var(--ease-out),
      visibility 0s linear 140ms;
  }
  .dock-crop {
    height: 100%;
    opacity: 0;
    translate: 0 6px;
    scale: 0.99;
    visibility: hidden;
    pointer-events: none;
    transition:
      opacity var(--dur-fast) var(--ease-out),
      translate var(--dur-fast) var(--ease-out),
      scale var(--dur-fast) var(--ease-out),
      visibility 0s linear var(--dur-fast);
  }
  .dock.cropping .dock-crop {
    opacity: 1;
    translate: 0 0;
    scale: 1;
    visibility: visible;
    pointer-events: auto;
    transition:
      opacity var(--dur-base) var(--ease-out),
      translate var(--dur-base) var(--ease-out),
      scale var(--dur-base) var(--ease-out),
      visibility 0s linear 0s;
  }

  canvas {
    position: absolute;
    inset: 0;
    width: 100%;
    height: 100%;
    object-fit: contain;
    display: block;
    opacity: 1;
    transition: opacity 160ms var(--ease-out);
  }
  canvas.hidden {
    opacity: 0;
    pointer-events: none;
  }
  .dim canvas:not(.hidden) {
    opacity: 0.35;
  }
  .empty {
    position: absolute;
    inset: 0;
    display: flex;
    flex-direction: column;
    align-items: center;
    justify-content: center;
    gap: 8px;
    padding: 24px;
    text-align: center;
    color: var(--stage-text);
  }
  .title {
    margin-top: 4px;
    font-size: 16px;
    font-weight: 600;
    color: #fff;
    text-wrap: balance;
  }
  .hint {
    max-width: 36ch;
    font-size: 13px;
    text-wrap: pretty;
  }
  .chip {
    position: absolute;
    inset-block-start: 12px;
    inset-inline-start: 12px;
    display: flex;
    align-items: center;
    gap: 6px;
    height: 24px;
    padding: 0 10px 0 8px;
    border-radius: 12px;
    background: rgb(0 0 0 / 0.62);
    color: #fff;
    font-size: 12px;
    font-weight: 600;
    font-variant-numeric: tabular-nums;
    white-space: nowrap;
    opacity: 1;
    scale: 1;
    visibility: visible;
    transition:
      opacity 180ms var(--ease-out),
      scale 180ms var(--ease-out),
      visibility 0s linear 0s;
  }
  .stage-actions {
    position: absolute;
    z-index: 1;
    inset-block-start: 12px;
    inset-inline-end: 12px;
    display: flex;
    align-items: center;
    gap: 8px;
    opacity: 1;
    scale: 1;
    visibility: visible;
    transition:
      opacity 180ms var(--ease-out),
      scale 180ms var(--ease-out),
      visibility 0s linear 0s;
  }
  .chip.crop-hidden,
  .stage-actions.crop-hidden {
    opacity: 0;
    scale: 0.96;
    visibility: hidden;
    pointer-events: none;
    transition:
      opacity var(--dur-fast) var(--ease-out),
      scale var(--dur-fast) var(--ease-out),
      visibility 0s linear var(--dur-fast);
  }
  .stage-btn {
    display: grid;
    place-items: center;
    width: 32px;
    height: 32px;
    border: 0;
    border-radius: 16px;
    background: rgb(0 0 0 / 0.62);
    color: #fff;
    cursor: pointer;
    -webkit-tap-highlight-color: transparent;
    transition:
      opacity var(--dur-fast) var(--ease-out),
      scale 160ms var(--ease-out),
      background-color var(--dur-fast) var(--ease-out),
      color var(--dur-fast) var(--ease-out);
  }
  .stage-btn:not(:disabled):active {
    scale: var(--press-scale);
  }
  .stage-btn:focus-visible {
    outline: 2px solid #fff;
    outline-offset: 2px;
  }
  .pause-btn.paused {
    background: var(--stage-accent);
    color: var(--stage-on-accent);
  }
  .pause-btn :global(.play-icon) {
    translate: 1px 0;
  }
  .crop-btn {
    opacity: 0.82;
  }
  .crop-btn:focus-visible {
    opacity: 1;
  }
  @media (hover: none) {
    .crop-btn {
      opacity: 1;
    }
  }
  @media (hover: hover) {
    .stage-btn:hover {
      background: rgb(0 0 0 / 0.8);
    }
    .pause-btn.paused:hover {
      background: color-mix(in srgb, var(--stage-accent) 88%, #000);
    }
    .stage:hover .crop-btn,
    .crop-btn:hover {
      opacity: 1;
    }
  }
  .dot {
    width: 8px;
    height: 8px;
    border-radius: 50%;
    background: #f03a2e;
  }
  .chip-sep {
    width: 1px;
    height: 12px;
    background: rgb(255 255 255 / 0.3);
  }
  /* Microphone only: a calm stage whose rings breathe with the voice. */
  .voice {
    background: radial-gradient(120% 90% at 50% 45%, rgb(96 205 255 / 0.07), transparent 60%);
  }
  .orb {
    position: relative;
    display: grid;
    place-items: center;
    width: 96px;
    height: 96px;
    margin-bottom: 6px;
  }
  .ring {
    position: absolute;
    inset: 0;
    border-radius: 50%;
    background: rgb(96 205 255 / 0.14);
    will-change: scale, opacity;
  }
  .ring.outline {
    border: 1px solid rgb(96 205 255 / 0.32);
    background: transparent;
  }
  .orb-icon {
    position: relative;
    display: grid;
    place-items: center;
    width: 68px;
    height: 68px;
    border-radius: 50%;
    background: #2a2a2a;
    border: 1px solid rgb(255 255 255 / 0.1);
    color: #fff;
  }
  .sub {
    font-size: 12px;
    color: rgb(255 255 255 / 0.5);
  }
  @media (max-width: 719px) {
    .viewer {
      flex: none;
    }
    /* The stage has the shape of the camera frame, so a 9:16 one is not squeezed into 16:9. */
    .stage {
      flex: none;
      aspect-ratio: var(--frame-aspect, 16 / 9);
      height: auto;
      /* At most 70vh tall: the width is what that height allows at this shape. */
      width: min(100%, calc(70vh * var(--frame-ratio, 1.7778)));
      margin-inline: auto;
    }
  }
  @media (prefers-reduced-motion: reduce) {
    .ring {
      display: none;
    }
    .dock.cropping .apps,
    .dock-crop,
    .chip.crop-hidden,
    .stage-actions.crop-hidden {
      translate: none;
      scale: none;
    }
  }
</style>
