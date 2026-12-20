// Types and calls mirroring src-tauri/src/app (Snapshot and commands).

import { invoke, Channel } from "@tauri-apps/api/core";
import { listen, type UnlistenFn } from "@tauri-apps/api/event";
import { decodePreviewPacket, type PreviewPacket } from "./previewGate";

export { decodePreviewPacket, type PreviewPacket };

export interface Settings {
  onboardingDone: boolean;
  facing: "back" | "front";
  cameraId: string | null;
  /** 30 or 60; a lens without 60 runs at 30. */
  fps: 30 | 60;
  /** Let 60 fps come from the phone's slow-motion (high-speed) mode. */
  allowHighSpeed: boolean;
  mirror: boolean;
  rotation: 0 | 90 | 180 | 270;
  color: ColorAdjust;
  /** Percent cut off each side of the picture as shown; 0 everywhere = the whole picture. */
  crop: Crop;
  /** What the crop frame keeps: the camera frame's shape, or any shape. */
  cropAspect: CropAspect;
  bitrateMbps: number | null;
  /** The codec the phone encodes with. */
  codec: "h264" | "h265";
  /** The chosen resolution: the virtual camera's size, and the capture size when the lens has it. */
  vcamWidth: number;
  vcamHeight: number;
  launchAtLogin: boolean;
  closeToTray: boolean;
  autoStartCamera: boolean;
  onDemand: boolean;
  micEnabled: boolean;
  micDevice: string | null;
  micGain: number;
  micSource: MicSource;
  /** `null` = same as Windows. */
  language: string | null;
  checkUpdates: boolean;
  /** The version whose "What's new" was last shown; `null` on a fresh install. */
  lastSeenVersion: string | null;
  /** The picked phone's serial or Wi-Fi id; `null` = the first ready one, USB first. */
  phone: string | null;
  /** Human name of the picked phone, shown while it is away. */
  phoneName?: string | null;
  /** Write a detailed log to a file for bug reports. */
  detailedLog: boolean;
}

/** Picture adjustments made on the PC, each from -100 to 100. */
export interface ColorAdjust {
  brightness: number;
  contrast: number;
  saturation: number;
  warmth: number;
}

/** The shape of the crop: `frame` fills the camera frame without bars, `free` is any shape. */
export type CropAspect = "frame" | "free";

/** The shape of the camera frame. */
export type OutputAspect = "16:9" | "4:3" | "1:1" | "9:16";

/** A resolution step, at the chosen shape. */
export interface TierOption {
  tier: 720 | 1080 | 1440 | 2160;
  /** The camera frame's size for this step. */
  size: [number, number];
  /** The lens captures this size as it is. */
  available: boolean;
}

/** A shape, at the chosen resolution. */
export interface AspectOption {
  aspect: OutputAspect;
  size: [number, number];
}

/** Percent of the shown picture cut off each side; opposite sides add up to at most 90. */
export interface Crop {
  left: number;
  right: number;
  top: number;
  bottom: number;
}

export type Status =
  | { kind: "waitingForDevice" }
  | { kind: "connecting"; serial: string }
  | { kind: "streaming"; serial: string; device: string; width: number; height: number }
  | { kind: "listening"; serial: string; device: string }
  | { kind: "reconnecting"; serial: string; attempt: number; tries: number }
  | { kind: "noPicture"; serial: string }
  | { kind: "encoderFailed"; serial: string }
  | { kind: "error"; message: string }
  | { kind: "stopped" };

export type MicSource = "auto" | "mic" | "voice-recognition" | "unprocessed";
export type CableKind = "vbCable" | "voicemeeter" | "steamStreaming" | "other" | "plugcam";
export type Backend = "wasapi" | "pipeWire" | "pulseModule";
export type InstallOutcome = "installed" | "rebootRequired" | "cancelled" | "notNeeded";

export type AudioStatus =
  | { kind: "off" }
  | { kind: "starting" }
  | { kind: "live" }
  | { kind: "silent" }
  | { kind: "unsupported" }
  | { kind: "failed"; message: string }
  | { kind: "reconnecting" }
  | { kind: "deviceLost"; name: string }
  | { kind: "cableBusy"; app: string };

export type MicInstall =
  | { kind: "idle" }
  | { kind: "installing" }
  | { kind: "rebootRequired" }
  | { kind: "failed"; message: string };

export interface MicDevice {
  id: string;
  name: string;
  appName: string;
  kind: CableKind;
}

export interface MicView {
  supported: boolean;
  status: AudioStatus;
  device: MicDevice | null;
  devices: MicDevice[];
  backend: Backend | null;
  install: MicInstall;
}

export interface MicLevel {
  rms: number;
  peak: number;
  hot: boolean;
}

export interface DeviceView {
  serial: string;
  model: string;
  name: string | null;
  wifi: boolean;
  /** adb's own word: `device` when ready; also `unauthorized`, `offline`, `no permissions` (Linux, missing udev rules). */
  state: string;
  /** The phone's Android version when it is too old for camera capture (before 12). */
  oldAndroid: string | null;
}

/** A phone remembered for Wi-Fi. */
export interface WifiPhoneView {
  id: string;
  name: string | null;
  /** The serial it is connected under, when it is connected. */
  serial: string | null;
  /** Switched over from the cable: not encrypted, gone after the phone restarts. */
  plain: boolean;
  /** Whether the user's explicit phone pick (`settings.phone`) resolves to this Wi-Fi phone. */
  picked: boolean;
}

export interface CameraView {
  id: string;
  facing: string;
  megapixels: number;
  zoomMin: number | null;
  zoomMax: number | null;
}

export interface CaptureMode {
  size: [number, number];
  fps: number;
  highSpeed: boolean;
}

export interface FpsOption {
  /** The setting: 30 or 60. */
  value: number;
  /** What the phone is asked for (120 in high-speed). */
  fps: number;
  highSpeed: boolean;
}

export type Notice =
  | { kind: "lensHidden"; id: string }
  | { kind: "encoderFailed" }
  | { kind: "startFailed"; message: string }
  | { kind: "sizeChanged"; width: number; height: number };

/** The maker of a phone seen on the USB bus; a hint for the setup wizard. */
export type UsbPhoneBrand = "samsung" | "xiaomi" | "google" | "onePlus" | "motorola" | "huawei" | "sony";

/** The system Plugcam runs on; a few texts and setup steps differ. */
export type Os = "windows" | "linux";

/** Why the Windows 11 camera cannot be switched on from this copy of Plugcam. */
export type Win11CameraBlocked = "portable" | "userInstall";

/** What went wrong with the Windows 11 camera, until the next attempt. */
export type Win11CameraError =
  /** Windows refused the camera: its camera privacy setting is off. */
  | { kind: "privacyDenied" }
  | { kind: "activationFailed"; detail: string }
  | { kind: "switchFailed"; detail: string };

/** The Windows 11 camera setting. */
export interface Win11CameraState {
  /** The machine-wide camera mode is the Windows 11 (Media Foundation) camera. */
  on: boolean;
  /** The administrator prompt or the registration is in progress. */
  switching: boolean;
  blocked: Win11CameraBlocked | null;
  error: Win11CameraError | null;
}

export interface Snapshot {
  settings: Settings;
  cameraOn: boolean;
  /** On-demand mode has parked the virtual camera while no app or preview window uses it. */
  standby: boolean;
  /** This platform can detect camera consumers, so Settings offers on-demand streaming. */
  onDemandSupported: boolean;
  /** The camera stays on but apps see a neutral slate instead of the picture; the microphone is untouched. */
  videoPaused: boolean;
  /** Monotonic preview generation; bumps on every preview clear so delayed pre-pause JPEGs are dropped. */
  previewGeneration: number;
  micOn: boolean;
  mic: MicView;
  status: Status | null;
  device: DeviceView | null;
  cameras: CameraView[];
  /** Ids of the active phone's lenses hidden after they gave no picture. */
  hiddenCameras: string[];
  selectedCamera: string | null;
  /** The chosen shape of the camera frame. */
  outputAspect: OutputAspect;
  /** The resolution steps at that shape. */
  tiers: TierOption[];
  /** The shapes at the chosen resolution. */
  aspects: AspectOption[];
  /** The lens captures less than the camera frame's size, so the picture is scaled up. */
  upscaled: boolean;
  /** Frame rates offered at the chosen resolution. */
  fpsOptions: FpsOption[];
  /** What the phone is asked for, once its lens list is known. */
  capture: CaptureMode | null;
  /** At the chosen resolution, 60 fps on this lens comes only from high-speed, behind a setting. */
  highSpeedOffered: boolean;
  /** This PC can decode H.265, so the settings show the codec picker. */
  hevc: boolean;
  torch: boolean;
  fps: number;
  /** Bits per second the phone streams at; 0 when not streaming. */
  bitrate: number;
  /** Peak relative Wi-Fi frame delay over 5 s, rounded to 10 ms. The best-frame baseline allows
   * 1 ms/s of clock drift, so this is not absolute glass-to-glass latency. Null over USB or
   * before the first period completes. */
  lagMs: number | null;
  /** Every phone adb lists. */
  devices: DeviceView[];
  /** Ready USB devices waiting for the user's pick in automatic mode (two or more on the cable). */
  usbChoices: DeviceView[];
  wifiPhones: WifiPhoneView[];
  /** Whether `settings.phone` refers to a Wi-Fi phone (`false` when automatic or USB). */
  pickedWifi: boolean;
  /** As the phone last reported it. */
  zoom: number;
  zoomRange: [number, number] | null;
  problem: string | null;
  notice: Notice | null;
  /** Running from a portable folder rather than installed. */
  portable: boolean;
  /** Portable only: "Plugcam Camera" still has to be added to Windows. */
  cameraMissing: boolean;
  /** The Windows 11 camera setting; absent on Windows 10 and Linux. */
  win11Camera?: Win11CameraState | null;
  mica: boolean;
  os: Os;
  /** A phone's maker seen over USB while no phone works yet; only looked up with the window open. */
  usbVendor: UsbPhoneBrand | null;
  /** The language in use. */
  language: string;
  /** What "same as the system" resolves to. */
  systemLanguage: string;
}

export const getState = () => invoke<Snapshot>("get_state");
export const setCamera = (on: boolean) => invoke<void>("set_camera", { on });
export const setVideoPaused = (paused: boolean) => invoke<void>("set_video_paused", { paused });
export const setMic = (on: boolean) => invoke<void>("set_mic", { on });
export const refreshMicDevices = () => invoke<void>("refresh_mic_devices");
export const installVbCable = (): Promise<InstallOutcome> => invoke("install_vb_cable");
export const openSoundSettings = () => invoke<void>("open_sound_settings");
export const updateSettings = (patch: Partial<Settings>) => invoke<void>("update_settings", { patch });
/** While the crop frame is open the preview shows the whole picture; the camera is not touched. */
export const setCropPreview = (active: boolean) => invoke<void>("set_crop_preview", { active });
export const setTorch = (on: boolean) => invoke<void>("set_torch", { on });
export const zoom = (zoomIn: boolean) => invoke<void>("zoom", { zoomIn });
export const setZoom = (value: number) => invoke<void>("set_zoom", { value });
export const dismissNotice = () => invoke<void>("dismiss_notice");
export const showHiddenLenses = () => invoke<void>("show_hidden_lenses");
export const REPO_URL = "https://github.com/Qwinty/plugcam";
export const openUrl = (url: string) => invoke<void>("open_url", { url });
export const setPreviewActive = (active: boolean) => invoke<void>("set_preview_active", { active });
/** The first-run guide is on screen: only then does the app look at the USB bus for the phone's maker. */
export const setWizardOpen = (open: boolean) => invoke<void>("set_wizard_open", { open });
/** How wide the picture is shown, in physical pixels, so no wider JPEGs are made. */
export const setPreviewWidth = (width: number) => invoke<void>("set_preview_width", { width });
export const setCameraRegistered = (on: boolean) => invoke<void>("set_camera_registered", { on });
/** One administrator prompt; resolves when the camera mode changed or the prompt was declined. */
export const setWin11Camera = (on: boolean) => invoke<void>("set_win11_camera", { on });
/** Creates the Windows 11 camera again after it failed to start. */
export const retryWin11Camera = () => invoke<void>("retry_win11_camera");
export const openCameraPrivacySettings = () => invoke<void>("open_camera_privacy_settings");
export const selectPhone = (serial: string | null) => invoke<void>("select_phone", { serial });
/** A new QR code for pairing over Wi-Fi, as SVG. */
export const wifiQrStart = () => invoke<string>("wifi_qr_start");
/** Resolves with the phone's serial once it scanned the code and paired; rejects with an error code. */
export const wifiQrWait = () => invoke<string>("wifi_qr_wait");
export const wifiQrCancel = () => invoke<void>("wifi_qr_cancel");
export const wifiPairCode = (code: string, address: string | null) => invoke<string>("wifi_pair_code", { code, address });
export const wifiConnect = (address: string) => invoke<string>("wifi_connect", { address });
export const wifiFromCable = () => invoke<string>("wifi_from_cable");
export const wifiForget = (id: string) => invoke<void>("wifi_forget", { id });
/** Saves a bug report to Downloads and opens the new-issue form; returns the file's path. */
export const saveReport = () => invoke<string>("save_report");
export const openLogFolder = () => invoke<void>("open_log_folder");

export type UpdatePhase = "idle" | "checking" | "upToDate" | "available" | "downloading" | "installing" | "error";

export interface UpdateView {
  phase: UpdatePhase;
  /** The newer version, once one was found. */
  version: string | null;
  /** Its release notes (Markdown). */
  notes: string | null;
  /** 0..1 while downloading, when the size is known. */
  progress: number | null;
  error: string | null;
  portable: boolean;
  /** Notify-only (Linux): "Download" opens the releases page instead of installing. */
  manual: boolean;
}

export const updateState = () => invoke<UpdateView>("update_state");
export const checkForUpdates = () => invoke<void>("check_for_updates");
/** Resolves only on failure: on success the app restarts as the new version. */
export const installUpdate = () => invoke<void>("install_update");

export function onUpdate(cb: (u: UpdateView) => void): Promise<UnlistenFn> {
  return listen<UpdateView>("update", (e) => cb(e.payload));
}

export function onState(cb: (s: Snapshot) => void): Promise<UnlistenFn> {
  return listen<Snapshot>("state", (e) => cb(e.payload));
}

export function onPreviewClear(cb: (gen: number) => void): Promise<UnlistenFn> {
  return listen<number>("preview-clear", (e) => {
    cb(typeof e.payload === "number" && Number.isFinite(e.payload) ? e.payload : 0);
  });
}

/** Generation-tagged JPEG frames of the preview, as raw bytes. */
export function subscribePreview(cb: (frame: PreviewPacket) => void): Promise<void> {
  const channel = new Channel<ArrayBuffer>();
  channel.onmessage = (raw) => cb(decodePreviewPacket(raw));
  return invoke("subscribe_preview", { channel });
}

export function subscribeMicLevel(cb: (level: MicLevel) => void): () => void {
  const channel = new Channel<MicLevel>(cb);
  void invoke("subscribe_mic_level", { channel }).catch((error: unknown) => {
    console.error("Could not subscribe to the microphone level", error);
  });
  return () => { channel.onmessage = () => {}; };
}
