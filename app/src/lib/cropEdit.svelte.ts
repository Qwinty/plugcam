// Drawing the crop on the preview. While it is open the preview shows the whole picture with a
// frame over it (the backend does that on `set_crop_preview`; the saved crop and the camera stay
// as they are). Done saves the frame as the crop, Cancel saves nothing.

import { tick } from "svelte";
import * as api from "./api";
import type { Crop, CropAspect } from "./api";
import { cropOf, matchFrame, rectOf, type Rect, type Rotation } from "./cropGeometry";

export const NO_CROP: Crop = { left: 0, right: 0, top: 0, bottom: 0 };

export interface CropModeGeometry {
  picture: [number, number] | null;
  frame: [number, number];
  rotation: Rotation;
  mirror: boolean;
}

export const cropEdit = $state<{
  active: boolean;
  draft: Crop;
  aspect: CropAspect;
  saved: Crop;
  savedAspect: CropAspect;
  edited: boolean;
}>({
  active: false,
  draft: { ...NO_CROP },
  aspect: "frame",
  saved: { ...NO_CROP },
  savedAspect: "frame",
  edited: false,
});

let openerEl: HTMLElement | null = null;

function canFocus(el: HTMLElement | null): el is HTMLElement {
  return !!el && el.isConnected && !el.hasAttribute("disabled") && !el.closest("[inert]");
}

export function updateCropDraft(rect: Rect) {
  cropEdit.draft = cropOf(rect);
  cropEdit.edited = true;
}

export function resetCropDraft() {
  cropEdit.draft = { ...NO_CROP };
  cropEdit.edited = true;
}

export function setCropMode(mode: CropAspect, geometry: CropModeGeometry) {
  const { picture, frame, rotation, mirror } = geometry;
  if (!picture || !(picture[0] > 0 && picture[1] > 0) || mode === cropEdit.aspect) return;
  cropEdit.aspect = mode;
  cropEdit.edited = true;
  // Going back to the frame's shape reshapes the crop only when it would leave bars.
  if (mode === "frame") {
    cropEdit.draft = cropOf(matchFrame(rectOf(cropEdit.draft), picture, frame, rotation, mirror));
  }
}

export async function startCropEdit(crop: Crop, aspect: CropAspect, opener?: HTMLElement | null) {
  if (cropEdit.active) return;
  openerEl = opener ?? (document.activeElement instanceof HTMLElement ? document.activeElement : null);
  cropEdit.saved = { ...crop };
  cropEdit.draft = { ...crop };
  cropEdit.savedAspect = aspect;
  cropEdit.aspect = aspect;
  cropEdit.edited = false;
  cropEdit.active = true;
  try {
    await api.setCropPreview(true);
  } catch {
    cropEdit.active = false;
    openerEl = null;
  }
}

export async function finishCropEdit(apply: boolean) {
  if (!cropEdit.active) return;
  const restore = openerEl;
  openerEl = null;
  cropEdit.active = false;
  const restoreFocus = tick().then(() => {
    if (cropEdit.active) return;
    const target = canFocus(restore) ? restore : document.querySelector<HTMLElement>('[data-testid="crop-btn"]');
    if (canFocus(target)) target.focus({ preventScroll: true });
  });
  try {
    if (apply) {
      const round = (v: number) => Math.round(v * 100) / 100;
      const d = cropEdit.draft;
      const crop = { left: round(d.left), right: round(d.right), top: round(d.top), bottom: round(d.bottom) };
      const s = cropEdit.saved;
      const changed =
        crop.left !== s.left ||
        crop.right !== s.right ||
        crop.top !== s.top ||
        crop.bottom !== s.bottom ||
        cropEdit.aspect !== cropEdit.savedAspect;
      if (changed) await api.updateSettings({ crop, cropAspect: cropEdit.aspect });
    }
  } finally {
    // The uncropped preview must never stay on, whatever happened above.
    await api.setCropPreview(false);
    await restoreFocus;
  }
}
