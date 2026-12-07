// What the phone card says: one line of status, a colored dot and what to do about it.

import type { DeviceView, Snapshot } from "./api";
import { t } from "./i18n";

export type Tone = "idle" | "ok" | "live" | "busy" | "warn" | "error";

export interface StatusInfo {
  tone: Tone;
  title: string;
  hint: string;
}

/** adb says "no permissions (...)" when udev rules are missing (Linux). */
export function isNoPermissions(state: string): boolean {
  return /^no[ _]permissions/.test(state);
}

/** Display name of the explicitly picked phone, if one is set. */
export function pickedPhoneName(s: Snapshot): string | null {
  const id = s.settings.phone;
  if (!id) return null;
  const wifi = s.wifiPhones.find((p) => p.picked);
  return wifi?.name ?? s.settings.phoneName ?? id;
}

/** Ready phones other than the currently active one. */
export function otherReadyPhones(s: Snapshot): DeviceView[] {
  const current = s.device?.serial ?? null;
  return s.devices.filter((d) => d.state === "device" && d.serial !== current);
}

export function statusInfo(s: Snapshot): StatusInfo {
  if (s.problem) {
    // Starts with ADB_MISSING in controller.rs; an antivirus usually took adb.exe away.
    const hint = /^adb(\.exe)? not found/.test(s.problem) ? t("status.adbMissing.hint") : t("status.problem.hint");
    return { tone: "error", title: `${t("status.error")}: ${s.problem}`, hint };
  }
  const d = s.device;
  if (!d) {
    const picked = pickedPhoneName(s);
    if (picked) {
      const hasOther = otherReadyPhones(s).length > 0;
      return {
        tone: s.cameraOn ? "warn" : "idle",
        title: t("status.waitingPicked", { name: picked }),
        hint: t(hasOther ? "status.waitingPicked.other" : "status.waitingPicked.hint"),
      };
    }
    return { tone: "idle", title: t("status.noPhone"), hint: t("status.noPhone.hint") };
  }
  if (d.state === "unauthorized") {
    return { tone: "warn", title: t("status.unauthorized"), hint: t("status.unauthorized.hint") };
  }
  if (isNoPermissions(d.state)) {
    return { tone: "warn", title: t("status.noPermissions"), hint: t("status.noPermissions.hint") };
  }
  if (d.state !== "device") return { tone: "warn", title: t("status.offline"), hint: t("status.offline.hint") };
  if (d.oldAndroid) {
    return { tone: "error", title: t("status.oldAndroid", { version: d.oldAndroid }), hint: t("status.oldAndroid.hint") };
  }
  if (!s.cameraOn || !s.status) return { tone: "ok", title: t("status.ready"), hint: "" };

  switch (s.status.kind) {
    case "streaming":
      // The frame rate is on the chip over the video.
      return { tone: "live", title: t("status.streaming"), hint: "" };
    case "connecting":
      return { tone: "busy", title: t("status.connecting"), hint: "" };
    case "reconnecting":
      return {
        tone: "busy",
        title: t("status.reconnecting", { attempt: s.status.attempt, tries: s.status.tries }),
        hint: t("status.reconnecting.hint"),
      };
    case "waitingForDevice":
    case "stopped":
      return { tone: "warn", title: t("status.waiting"), hint: t("status.noPhone.hint") };
    case "noPicture":
      return { tone: "warn", title: t("status.noPicture"), hint: t("status.retry.hint") };
    case "error": {
      const m = s.status.message;
      // The camera service refuses for a while after a lens failed (docs/stage2.md).
      const busy = /not found|Too many other clients|\(none\)/i.test(m);
      return { tone: "error", title: t("status.error"), hint: busy ? t("status.cameraBusy.hint") : `${m} — ${t("status.retry.hint")}` };
    }
  }
}
