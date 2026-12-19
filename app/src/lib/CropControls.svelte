<script lang="ts">
  // "Crop" row of the Picture card. The crop itself is drawn as a frame on the preview (see
  // CropOverlay); here it can be opened or taken off.
  import { RotateCcw, Crop as CropIcon } from "@lucide/svelte";
  import * as api from "./api";
  import type { Crop, CropAspect, OutputAspect } from "./api";
  import { t } from "./i18n";
  import { cropEdit, startCropEdit, NO_CROP } from "./cropEdit.svelte";

  let {
    value,
    aspect,
    outputAspect,
    streaming,
    disabled,
  }: { value: Crop; aspect: CropAspect; outputAspect: OutputAspect; streaming: boolean; disabled: boolean } = $props();

  // While the frame is open, say what the frame being drawn does.
  const shown = $derived(cropEdit.active ? cropEdit.draft : value);
  const shownAspect = $derived(cropEdit.active ? cropEdit.aspect : aspect);
  const cropped = $derived(shown.left !== 0 || shown.right !== 0 || shown.top !== 0 || shown.bottom !== 0);
</script>

<div class="row">
  <span class="row-text">
    <span>{t("ctl.crop")}</span>
    <span class="row-hint">{cropped
        ? t("ctl.crop.shape", { shape: shownAspect === "frame" ? outputAspect : t("ctl.crop.free") })
        : t("ctl.crop.none")}</span>
  </span>
  <div class="tools">
    <button
      class="icon-btn"
      data-testid="sidebar-crop-btn"
      title={t("crop.edit")}
      aria-label={t("crop.edit")}
      disabled={disabled || !streaming || cropEdit.active}
      onclick={(e) => startCropEdit(value, aspect, e.currentTarget)}>
      <CropIcon size={20} />
    </button>
    <button
      class="icon-btn"
      title={t("crop.reset")}
      aria-label={t("crop.reset")}
      disabled={disabled || !cropped || cropEdit.active}
      onclick={() => api.updateSettings({ crop: NO_CROP })}>
      <RotateCcw size={20} />
    </button>
  </div>
</div>

<style>
  .tools {
    display: flex;
    gap: 4px;
  }
</style>
