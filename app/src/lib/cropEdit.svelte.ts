// Drawing the crop on the preview. While it is open the preview shows the whole picture with a
// frame over it (the backend does that on `set_crop_preview`; the saved crop and the camera stay
// as they are). Done saves the frame as the crop, Cancel saves nothing.

import * as api from "./api";
import type { Crop, CropAspect } from "./api";

export const NO_CROP: Crop = { left: 0, right: 0, top: 0, bottom: 0 };

export const cropEdit = $state<{ active: boolean; draft: Crop; aspect: CropAspect; saved: Crop; savedAspect: CropAspect }>({
  active: false,
  draft: { ...NO_CROP },
  aspect: "frame",
  saved: { ...NO_CROP },
  savedAspect: "frame",
});

export async function startCropEdit(crop: Crop, aspect: CropAspect) {
  if (cropEdit.active) return;
  cropEdit.saved = { ...crop };
  cropEdit.draft = { ...crop };
  cropEdit.savedAspect = aspect;
  cropEdit.aspect = aspect;
  cropEdit.active = true;
  try {
    await api.setCropPreview(true);
  } catch {
    cropEdit.active = false;
  }
}

export async function finishCropEdit(apply: boolean) {
  if (!cropEdit.active) return;
  cropEdit.active = false;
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
  }
}
