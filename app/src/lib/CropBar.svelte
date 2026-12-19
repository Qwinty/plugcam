<script lang="ts">
  // Dark crop action dock below the preview stage. Replaces `.apps` during crop mode inside a
  // fixed-height grid cell so the stage never resizes and zero controls collide with crop handles.
  import { TriangleAlert } from "@lucide/svelte";
  import type { Crop, CropAspect } from "./api";
  import { cropEdit, finishCropEdit, resetCropDraft, setCropMode } from "./cropEdit.svelte";
  import { cropReadout, type Rotation } from "./cropGeometry";
  import { t } from "./i18n";
  import { rovingTarget } from "./roving";

  let {
    active,
    savedCrop,
    savedAspect,
    frame,
    picture,
    rotation = 0,
    mirror = false,
  }: {
    active: boolean;
    savedCrop: Crop;
    savedAspect: CropAspect;
    frame: [number, number];
    picture: [number, number] | null;
    rotation?: Rotation;
    mirror?: boolean;
  } = $props();

  const MODES: readonly CropAspect[] = ["frame", "free"];
  const BARS_TEXT = { sides: "crop.bars.sides", topBottom: "crop.bars.topBottom" } as const;

  let modeButtons: Partial<Record<CropAspect, HTMLButtonElement>> = {};
  let dockEl: HTMLDivElement | undefined;

  const shownDraft = $derived(active ? cropEdit.draft : savedCrop);
  const shownAspect = $derived(active ? cropEdit.aspect : savedAspect);
  const readout = $derived(cropReadout(shownDraft, shownAspect, picture, frame, rotation, mirror));
  const showHint = $derived(
    readout.known && !cropEdit.edited && !readout.cropped && readout.bars === "none" && !readout.upscaled,
  );
  const infoText = $derived.by(() => {
    if (!readout.known) return t("crop.waiting");
    if (showHint) return t("crop.hint");
    const [w, h] = readout.kept;
    const size = t("crop.pixels", { w, h });
    if (readout.bars !== "none") return `${size} · ${t(BARS_TEXT[readout.bars])}`;
    return readout.upscaled ? `${size} · ${t("crop.upscaled")}` : size;
  });

  function chooseMode(mode: CropAspect) {
    setCropMode(mode, { picture, frame, rotation, mirror });
  }

  function onModeKey(e: KeyboardEvent) {
    if (!readout.known || e.ctrlKey || e.altKey || e.metaKey) return;
    const current = MODES.indexOf(cropEdit.aspect);
    const nextIndex = rovingTarget(e.key, current, [true, true], "both");
    if (nextIndex === null || nextIndex === current) return;
    e.preventDefault();
    const next = MODES[nextIndex];
    chooseMode(next);
    modeButtons[next]?.focus();
  }

  $effect(() => {
    if (!active) return;
    // Focus the dock container rather than a radio/button so Arrow nudge and Enter-to-Done work immediately.
    if (dockEl && !dockEl.closest("[inert]")) {
      dockEl.focus({ preventScroll: true });
    }
  });
</script>

<div
  class="crop-bar"
  data-testid="crop-dock"
  role="region"
  aria-label={t("crop.edit")}
  tabindex="-1"
  bind:this={dockEl}>
  <div class="modes" role="radiogroup" aria-label={t("crop.mode")}>
    <button
      type="button"
      role="radio"
      bind:this={modeButtons.frame}
      aria-checked={shownAspect === "frame"}
      tabindex={shownAspect === "frame" ? 0 : -1}
      disabled={!readout.known}
      onkeydown={onModeKey}
      onclick={() => chooseMode("frame")}>{t("crop.mode.frame")}</button>
    <button
      type="button"
      role="radio"
      bind:this={modeButtons.free}
      aria-checked={shownAspect === "free"}
      tabindex={shownAspect === "free" ? 0 : -1}
      disabled={!readout.known}
      onkeydown={onModeKey}
      onclick={() => chooseMode("free")}>{t("crop.mode.free")}</button>
  </div>

  <div
    class="info"
    class:warn={readout.bars !== "none"}
    class:upscaled={readout.upscaled}
    class:is-hint={showHint}
    aria-live="polite">
    {#if readout.bars !== "none"}
      <TriangleAlert size={13} class="warn-icon" aria-hidden="true" />
    {/if}
    <span>{infoText}</span>
  </div>

  <div class="actions">
    <button type="button" class="dock-btn" onclick={resetCropDraft}>{t("crop.full")}</button>
    <button
      type="button"
      class="dock-btn"
      data-testid="crop-cancel"
      onclick={() => finishCropEdit(false)}>{t("crop.cancel")}</button>
    <button type="button" class="dock-btn primary" onclick={() => finishCropEdit(true)}>{t("crop.done")}</button>
  </div>
</div>

<style>
  .crop-bar {
    box-sizing: border-box;
    height: 100%;
    padding: 6px 10px;
    border-radius: 8px;
    border: 1px solid rgb(255 255 255 / 0.1);
    background: #1b1b1b;
    color: #fff;
    display: grid;
    grid-template-columns: auto minmax(0, 1fr);
    grid-template-rows: minmax(28px, auto) auto;
    align-items: center;
    align-content: center;
    column-gap: 10px;
    row-gap: 6px;
  }

  .modes {
    display: inline-flex;
    align-items: center;
    padding: 2px;
    gap: 2px;
    border: 1px solid rgb(255 255 255 / 0.14);
    border-radius: 999px;
    background: rgb(255 255 255 / 0.06);
    flex: none;
  }
  .modes button {
    height: 24px;
    padding: 0 11px;
    border: 0;
    border-radius: 999px;
    background: transparent;
    color: rgb(255 255 255 / 0.8);
    font: inherit;
    font-size: 12.5px;
    line-height: 1;
    white-space: nowrap;
    cursor: pointer;
    transition:
      scale 160ms var(--ease-out),
      background-color var(--dur-fast) var(--ease-out),
      color var(--dur-fast) var(--ease-out);
  }
  .modes button:not(:disabled):active {
    scale: var(--press-scale);
  }
  .modes button[aria-checked="true"] {
    background: #fff;
    color: #111;
    font-weight: 600;
  }
  .modes button:disabled {
    opacity: 0.48;
    cursor: default;
  }

  .info {
    display: flex;
    align-items: center;
    gap: 5px;
    min-width: 0;
    font-size: 12px;
    line-height: 1.3;
    color: rgb(255 255 255 / 0.78);
    font-variant-numeric: tabular-nums;
    transition: color var(--dur-fast) var(--ease-out);
  }
  .info.is-hint {
    font-size: 11.5px;
    line-height: 1.25;
  }
  .info.warn,
  .info.upscaled {
    color: var(--stage-warn);
  }
  .info :global(.warn-icon) {
    flex: none;
  }

  .actions {
    grid-column: 1 / -1;
    justify-self: end;
    display: flex;
    align-items: center;
    gap: 6px;
    flex: none;
  }

  .dock-btn {
    height: 28px;
    padding: 0 12px;
    border: 1px solid rgb(255 255 255 / 0.14);
    border-radius: 999px;
    background: rgb(255 255 255 / 0.08);
    color: #fff;
    font: inherit;
    font-size: 12.5px;
    line-height: 1;
    white-space: nowrap;
    cursor: pointer;
    transition:
      scale 160ms var(--ease-out),
      background-color var(--dur-fast) var(--ease-out),
      border-color var(--dur-fast) var(--ease-out);
  }
  .dock-btn:not(:disabled):active {
    scale: var(--press-scale);
  }
  .dock-btn.primary {
    border-color: transparent;
    background: var(--accent);
    color: var(--on-accent);
    font-weight: 600;
  }

  .crop-bar:focus {
    outline: none;
  }

  .modes button:focus-visible,
  .dock-btn:focus-visible {
    outline: 2px solid #fff;
    outline-offset: 1px;
  }

  @media (hover: hover) {
    .modes button:hover:not(:disabled):not([aria-checked="true"]) {
      background: rgb(255 255 255 / 0.12);
      color: #fff;
    }
    .dock-btn:hover:not(:disabled) {
      background: rgb(255 255 255 / 0.15);
    }
    .dock-btn.primary:hover:not(:disabled) {
      background: var(--accent-hover);
    }
  }

  @container viewer (min-width: 780px) {
    .crop-bar {
      display: flex;
      align-items: center;
      gap: 10px;
      padding: 0 10px;
    }
    .info {
      flex: 1 1 0;
    }
    .actions {
      grid-column: auto;
      justify-self: auto;
      margin-inline-start: auto;
    }
  }

  @container viewer (max-width: 499px) {
    .crop-bar {
      display: flex;
      flex-direction: column;
      justify-content: center;
      align-items: stretch;
      gap: 4px;
      padding: 6px 10px;
    }
    .modes {
      align-self: flex-start;
    }
    .modes button {
      height: 22px;
      padding: 0 10px;
      font-size: 12px;
    }
    .info {
      font-size: 11.5px;
      line-height: 1.25;
    }
    .actions {
      align-self: flex-end;
    }
    .dock-btn {
      height: 26px;
      padding: 0 10px;
      font-size: 12px;
    }
  }
</style>
