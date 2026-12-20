// What the phone card says: one line of status, a colored dot and what to do about it.

import type { DeviceView, Snapshot } from "./api";
import { t } from "./i18n";

export type Tone = "idle" | "ok" | "live" | "busy" | "warn" | "error";

export interface StatusInfo {
  tone: Tone;
  title: string;
  hint: string;
}

/** The live voice level, smoothed for drawing: all 0..1. */
export interface MicMeter {
  level: number;
  peak: number;
  /** The limiter just caught a loud peak. */
  hot: boolean;
}

/** The gain slider's curve in dB, as `audio::gain_db` in the backend applies it. */
export function gainDb(percent: number): number {
  if (percent <= 0) return -Infinity;
  return percent <= 100 ? 40 * Math.log10(percent / 100) : (percent - 100) * 0.18;
}

/** Above this the limiter works hard on loud voices. */
export const LOUD_GAIN_DB = 12;

/** What apps pick as the microphone: the cable's capture side on Windows, Plugcam's own device on Linux. */
export function micAppName(s: Snapshot): string {
  return s.mic.device?.appName ?? (s.os === "linux" ? "Plugcam Microphone" : "CABLE Output");
}

/** The phone microphone is on and reaching the apps (not off, not stopped by a problem). */
export function micLive(s: Snapshot): boolean {
  if (!s.mic.supported || !s.micOn) return false;
  const kind = s.mic.status.kind;
  return kind === "live" || kind === "silent" || kind === "starting" || kind === "reconnecting";
}

/** The Wi-Fi frame lag to show in the live chip, clamped to a compact display range. */
export function wifiLagMs(s: Snapshot): number | null {
  if (!s.cameraOn || s.status?.kind !== "streaming" || !s.device?.wifi || s.lagMs == null) return null;
  return Math.min(999, Math.max(0, Math.round(s.lagMs)));
}

/** A problem the phone microphone has, to tell next to the on/off button; `null` when all is well. */
export function micNotice(s: Snapshot): { tone: "warn" | "error"; text: string } | null {
  if (!s.mic.supported) return null;
  const status = s.mic.status;
  switch (status.kind) {
    case "cableBusy":
      return { tone: "warn", text: t("mic.status.cableBusy", { app: status.app }) };
    case "deviceLost":
      return { tone: "warn", text: t("mic.status.deviceLost", { name: status.name }) };
    case "silent":
      return { tone: "warn", text: t("mic.status.silent") };
    case "unsupported":
      return { tone: "warn", text: t("mic.status.unsupported") };
    case "failed":
      return { tone: "error", text: t("mic.status.failed", { message: status.message }) };
    default:
      return null;
  }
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

/** Labels for USB device choice buttons, adding the last four serial characters when two share a name. */
export function usbChoiceLabels(choices: readonly DeviceView[]): { device: DeviceView; label: string }[] {
  const base = choices.map((d) => d.name ?? d.model);
  const counts = new Map<string, number>();
  for (const name of base) counts.set(name, (counts.get(name) ?? 0) + 1);
  return choices.map((device, i) => {
    const name = base[i];
    const label = (counts.get(name) ?? 0) > 1 ? `${name} (…${device.serial.slice(-4)})` : name;
    return { device, label };
  });
}

/** Installed Windows build whose virtual camera DLL is unregistered; mic-only still works. */
export function installedCameraMissing(s: Snapshot): boolean {
  return s.os === "windows" && !s.portable && s.cameraMissing;
}

export interface StageCopy {
  empty: { title: string; hint: string };
  waiting: { title: string; hint: string };
}

/** Empty and waiting copy for the video stage, avoiding verbatim duplication of the sidebar status. */
export function stageCopy(s: Snapshot): StageCopy {
  const ready =
    s.device?.state === "device" && !s.device.oldAndroid && !s.problem && !(installedCameraMissing(s) && !s.micOn);

  let empty: { title: string; hint: string };
  if (ready) {
    empty = { title: t("preview.off"), hint: t("preview.off.hint") };
  } else if (
    !s.device &&
    !s.problem &&
    !(installedCameraMissing(s) && !s.micOn) &&
    !s.usbChoices.length &&
    !pickedPhoneName(s)
  ) {
    empty = { title: t("preview.noPhone"), hint: t("preview.noPhone.hint") };
  } else {
    const info = statusInfo(s);
    empty = { title: info.title, hint: info.hint };
  }

  const kind = s.status?.kind;
  let waiting: { title: string; hint: string };
  if (s.cameraOn && s.standby) {
    const info = statusInfo(s);
    waiting = { title: info.title, hint: info.hint };
  } else if (ready && kind !== "error" && kind !== "noPicture" && kind !== "encoderFailed" && kind !== "reconnecting") {
    waiting = { title: t("preview.waiting"), hint: "" };
  } else {
    const info = statusInfo(s);
    waiting = { title: info.title, hint: info.hint };
  }

  return { empty, waiting };
}

export function statusInfo(s: Snapshot): StatusInfo {
  if (s.problem) {
    // Starts with ADB_MISSING in controller.rs; an antivirus usually took adb.exe away.
    const hint = /^adb(\.exe)? not found/.test(s.problem) ? t("status.adbMissing.hint") : t("status.problem.hint");
    return { tone: "error", title: `${t("status.error")}: ${s.problem}`, hint };
  }
  if (installedCameraMissing(s) && !s.micOn) {
    return {
      tone: "error",
      title: `${t("status.error")}: Plugcam Camera is not installed (camera DLL not registered)`,
      hint: t("status.problem.hint"),
    };
  }
  const d = s.device;
  if (!d) {
    if (s.usbChoices.length) return { tone: "warn", title: t("status.pickUsb"), hint: t("status.pickUsb.hint") };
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
  // Only the phone microphone is on: the phone is connected for sound alone.
  if (s.status?.kind === "listening") return { tone: "live", title: t("status.streaming"), hint: t("status.mic.only") };
  if (d.oldAndroid && (s.cameraOn || !s.micOn)) {
    return { tone: "error", title: t("status.oldAndroid", { version: d.oldAndroid }), hint: t("status.oldAndroid.hint") };
  }
  if (s.cameraOn && s.standby) {
    if (s.videoPaused) return { tone: "warn", title: t("video.paused"), hint: t("video.paused.hint") };
    return { tone: "ok", title: t("status.standby"), hint: t("status.standby.hint") };
  }
  if (!s.cameraOn || !s.status) return { tone: "ok", title: t("status.ready"), hint: "" };

  switch (s.status.kind) {
    case "streaming":
      if (s.videoPaused) return { tone: "warn", title: t("video.paused"), hint: t("video.paused.hint") };
      // The frame rate is on the chip over the video.
      return { tone: "live", title: t("status.streaming"), hint: micLive(s) ? t("status.mic.both") : "" };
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
    case "encoderFailed":
      return { tone: "error", title: t("status.encoderFailed"), hint: t("notice.encoderFailed") };
    case "error": {
      const m = s.status.message;
      // The camera service refuses for a while after a lens failed (docs/stage2.md).
      const busy = /not found|Too many other clients|\(none\)/i.test(m);
      return { tone: "error", title: t("status.error"), hint: busy ? t("status.cameraBusy.hint") : `${m} — ${t("status.retry.hint")}` };
    }
  }
}

/** Whether Phones should start QR pairing immediately instead of waiting for a click. */
export function autoStartQr(s: Snapshot, focus: "wifi" | null = null): boolean {
  return focus === "wifi" || (s.devices.length === 0 && s.wifiPhones.length === 0);
}
