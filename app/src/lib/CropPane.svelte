<script lang="ts">
  // Contextual crop inspector in the right sidebar while cropping on the preview.
  import { onMount } from "svelte";
  import { Crop as CropIcon, RotateCcw, TriangleAlert } from "@lucide/svelte";
  import type { CropAspect } from "./api";
  import { cropEdit, finishCropEdit, resetCropDraft, setCropMode } from "./cropEdit.svelte";
  import { cropReadout, type Rotation } from "./cropGeometry";
  import { t } from "./i18n";
  import Segmented from "./Segmented.svelte";

  let {
    frame,
    picture,
    rotation = 0,
    mirror = false,
    language,
  }: {
    frame: [number, number];
    picture: [number, number] | null;
    rotation?: Rotation;
    mirror?: boolean;
    language: string;
  } = $props();

  const BARS_TEXT = { sides: "crop.bars.sides", topBottom: "crop.bars.topBottom" } as const;

  let paneEl = $state<HTMLDivElement>();

  const readout = $derived(cropReadout(cropEdit.draft, cropEdit.aspect, picture, frame, rotation, mirror));

  function sentenceCase(text: string, lang: string): string {
    const [first] = text;
    return first ? first.toLocaleUpperCase(lang) + text.slice(first.length) : text;
  }

  const sizeText = $derived.by(() => {
    if (!readout.known) return t("crop.waiting");
    const [w, h] = readout.kept;
    return t("crop.pixels", { w, h });
  });

  const warningText = $derived.by(() => {
    if (!readout.known) return null;
    if (readout.bars !== "none") return sentenceCase(t(BARS_TEXT[readout.bars]), language);
    if (readout.upscaled) return sentenceCase(t("crop.upscaled"), language);
    return null;
  });

  function chooseMode(mode: CropAspect) {
    setCropMode(mode, { picture, frame, rotation, mirror });
  }

  function onReset() {
    resetCropDraft();
    // Clearing the crop disables this button; return focus to the inspector so keyboard navigation stays inside it.
    paneEl?.focus({ preventScroll: true });
  }

  onMount(() => {
    const aside = paneEl?.closest("aside");
    if (aside && getComputedStyle(aside).overflowY !== "visible") {
      aside.scrollTop = 0;
    }
    // Focus the inspector container rather than a button/radio so Arrow nudge and Enter-to-Done work immediately.
    paneEl?.focus({ preventScroll: true });
  });
</script>

<div
  class="panel crop-pane"
  data-testid="crop-pane"
  role="region"
  aria-label={t("crop.edit")}
  tabindex="-1"
  bind:this={paneEl}>
  <header>
    <div class="badge" aria-hidden="true"><CropIcon size={20} /></div>
    <h1>{t("ctl.crop")}</h1>
  </header>

  <section class="section">
    <h2>{t("crop.mode")}</h2>
    <Segmented
      label={t("crop.mode")}
      value={cropEdit.aspect}
      onchange={chooseMode}
      options={[
        { value: "frame", label: t("crop.mode.frame"), disabled: !readout.known },
        { value: "free", label: t("crop.mode.free"), disabled: !readout.known },
      ]} />
  </section>

  <div class="card readout-card">
    <div class="row readout-row">
      <span class="readout-label">{t("crop.size")}</span>
      <span class="readout-value" class:waiting={!readout.known} data-testid="crop-readout" aria-live="polite">
        {sizeText}
      </span>
    </div>
    {#if warningText}
      <div class="readout-warn" class:warn={readout.bars !== "none"} class:upscaled={readout.upscaled} role="status">
        <TriangleAlert size={15} aria-hidden="true" />
        <span>{warningText}</span>
      </div>
    {/if}
  </div>

  <button
    type="button"
    class="text-btn reset-btn"
    onclick={onReset}
    disabled={!readout.known || !readout.cropped}>
    <RotateCcw size={15} aria-hidden="true" />
    <span>{t("crop.full")}</span>
  </button>

  <p class="hint">{t("crop.hint")}</p>

  <footer>
    <button type="button" class="btn accent" data-testid="crop-done" onclick={() => finishCropEdit(true)}>
      {t("crop.done")}
    </button>
    <button type="button" class="btn" data-testid="crop-cancel" onclick={() => finishCropEdit(false)}>
      {t("crop.cancel")}
    </button>
  </footer>
</div>

<style>
  .crop-pane {
    display: flex;
    flex-direction: column;
    gap: 16px;
    min-height: 100%;
    box-sizing: border-box;
    opacity: 1;
    translate: 0 0;
  }
  .crop-pane:focus {
    outline: none;
  }
  @media (prefers-reduced-motion: no-preference) {
    .crop-pane {
      transition:
        opacity var(--dur-base) var(--ease-out),
        translate var(--dur-base) var(--ease-out);
    }
    @starting-style {
      .crop-pane {
        opacity: 0;
        translate: 10px 0;
      }
    }
  }

  header {
    display: flex;
    align-items: center;
    gap: 10px;
  }
  .badge {
    flex: none;
    display: grid;
    place-items: center;
    width: 36px;
    height: 36px;
    border-radius: 8px;
    background: var(--accent-soft);
    color: var(--accent-text);
  }
  h1 {
    margin: 0;
    font-size: 16px;
    font-weight: 600;
    line-height: 1.25;
  }

  .readout-card {
    overflow: hidden;
  }
  .readout-row {
    padding: 8px 12px;
  }
  .readout-label {
    flex: none;
    color: var(--text-2);
  }
  .readout-value {
    min-width: 0;
    text-align: end;
    font-weight: 600;
    font-variant-numeric: tabular-nums;
  }
  .readout-value.waiting {
    font-weight: 400;
    color: var(--text-3);
  }
  .readout-warn {
    display: flex;
    align-items: flex-start;
    gap: 8px;
    padding: 9px 12px;
    border-top: 1px solid var(--divider);
    background: var(--warn-soft);
    color: var(--warn);
    font-size: 12.5px;
    line-height: 1.35;
  }
  .readout-warn > :global(svg.lucide) {
    margin-top: 1px;
  }
  .readout-warn > span {
    min-width: 0;
    text-wrap: pretty;
  }

  .reset-btn {
    align-self: flex-start;
    gap: 6px;
    margin-inline-start: -6px;
  }
  .reset-btn:disabled {
    color: var(--text-3);
    background: transparent;
    cursor: default;
  }

  .hint {
    margin: 0 2px;
    font-size: 12px;
    color: var(--text-2);
    text-wrap: pretty;
  }

  footer {
    margin-top: auto;
    padding-top: 12px;
    border-top: 1px solid var(--divider);
    display: grid;
    grid-template-columns: 1fr 1fr;
    gap: 8px;
  }
  footer .btn {
    padding: 0 12px;
  }
</style>
