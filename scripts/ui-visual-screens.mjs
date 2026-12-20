// @ts-check

export const VIEWPORTS = [
  { width: 760, height: 560 }, { width: 980, height: 700 }, { width: 640, height: 700 },
];

/** @typedef {keyof typeof FIXTURES | "base"} FixtureName */
/** @type {{
 *   name: string,
 *   click?: string | string[],
 *   viewportClick?: string | string[],
 *   leaveClick?: string | string[],
 *   ready: string | string[],
 *   scroll?: string,
 *   shots?: { name: string, selector: string, width: number }[],
 *   fixture?: FixtureName,
 *   afterClickFixture?: FixtureName,
 *   reveal?: boolean,
 * }[]} */
export const SCREENS = [
  { name: "main", click: ".color .head", ready: ".color .head[aria-expanded=true]",
    shots: [{ name: "main-color", selector: ".color", width: 980 }] },
  { name: "wifi-lag", fixture: "wifiLag", ready: [".chip-lag", ".chip .mic-glyph", ".crop-btn", ".stage .pause-btn"] },
  { name: "crop", fixture: "base", click: ".stage .crop-btn", ready: [".crop-overlay .frame", '[data-testid="crop-pane"]'] },
  { name: "settings", click: ['[data-testid="crop-cancel"]', '[data-testid="open-settings"]'], ready: 'aside .panel:has(header h1) [role="combobox"]',
    shots: [{ name: "settings-diagnostics", selector: "aside .section:has(button.link):has(.row button.btn)", width: 980 },
      { name: "settings-about", selector: "aside .section:has(button.link.first)", width: 980 }] },
  { name: "settings-select-open", viewportClick: 'aside [role="combobox"][aria-expanded="false"]',
    leaveClick: 'aside [role="combobox"][aria-expanded="true"]', ready: '[role="listbox"] [role="option"]' },
  { name: "settings-mic", fixture: "settingsMic", click: ["aside header .icon-btn", '[data-testid="open-settings"]'], ready: [
    '[data-testid="mic-gain"] input[type="range"]',
    'aside [role="combobox"][data-options*="unprocessed"]',
  ], scroll: '[data-testid="mic-gain"]',
    shots: [{ name: "settings-video-auto", selector: "aside .section:has(.card)", width: 980 }] },
  { name: "settings-video-win11-off", fixture: "win11Off", ready: "#set-win11:not(:disabled):not(:checked)",
    scroll: "aside .section:has(#set-win11)" },
  { name: "settings-video-win11-on", fixture: "win11On", ready: "#set-win11:not(:disabled):checked",
    scroll: "aside .section:has(#set-win11)" },
  { name: "settings-video-win11-portable", fixture: "win11Portable", ready: "#set-win11:disabled:not(:checked)",
    scroll: "aside .section:has(#set-win11)" },
  { name: "settings-on-demand", fixture: "onDemandOn", ready: "#set-on-demand:checked",
    scroll: "aside .section:has(#set-on-demand)" },
  { name: "settings-on-demand-mic", fixture: "onDemandMic", ready: "#set-on-demand:checked",
    scroll: "aside .section:has(#set-on-demand)" },
  { name: "settings-on-demand-linux", fixture: "onDemandLinux", ready: "aside .panel:not(:has(#set-on-demand))",
    scroll: "aside .section:has(input[role='switch'])" },
  { name: "phones-lazy", fixture: "base", click: ["aside header .icon-btn", "aside header .phone"],
    ready: ['[data-testid="show-qr"]', "aside .panel:not(:has(.qr svg))"], scroll: "aside .section:has(.seg)" },
  { name: "phones-qr", click: '[data-testid="show-qr"]', ready: ".qr svg", scroll: "aside .section:has(.seg)",
    shots: [{ name: "phones-list", selector: "aside header", width: 980 }] },
  { name: "phones-code", click: ".seg button:nth-child(2)", ready: "input.code", scroll: "aside .section:has(.seg)" },
  { name: "phones-cable", click: ".seg button:nth-child(3)", ready: ".warning", scroll: "aside .section:has(.seg)" },
  { name: "phones-forget", click: '[data-testid="forget-phone"]', ready: '[data-testid="forget-confirm"]', scroll: "aside header" },
  { name: "camera-off", fixture: "cameraOff", click: "aside header .icon-btn", ready: ".power.accent",
    shots: [{ name: "camera-off-controls", selector: "aside .section:has(.hint)", width: 980 }] },
  { name: "mic-only", fixture: "micOnly", ready: ".mic-btn[aria-pressed=true]",
    shots: [{ name: "mic-only-controls", selector: "aside .section:has(.hint)", width: 980 }] },
  { name: "notice-encoder-failed", fixture: "encoderFailed", ready: ".notice.error" },
  { name: "notice-start-failed", fixture: "startFailed", ready: [".notice.error", '[data-testid="notice-retry"]'] },
  { name: "mic-failed", fixture: "micFailed", ready: [".mic-notice.error", '[data-testid="notice-retry"]'] },
  { name: "main-win11-privacy-denied", fixture: "win11PrivacyDenied", ready: '[data-testid="win11-error"] .btn.accent' },
  { name: "main-win11-activation-failed", fixture: "win11ActivationFailed", ready: '[data-testid="win11-error"] .setup-detail' },
  { name: "video-paused", fixture: "videoPaused", ready: [".stage .paused", ".stage .pause-btn.paused"] },
  { name: "video-paused-mic", fixture: "videoPausedMic", ready: [".stage .paused .orb", ".stage .pause-btn.paused"] },
  { name: "camera-waiting", fixture: "cameraWaiting", ready: ".stage:not(:has(.pause-btn)) .empty" },
  { name: "camera-standby", fixture: "cameraStandby", ready: ".stage:not(:has(.pause-btn)) .empty" },
  { name: "slowmo-link", fixture: "cameraOff", click: ['[data-testid="format-toggle"]', ".hint-action .wifi-link"], ready: "#set-high-speed", reveal: true },
  { name: "phones-useOther", click: "aside header .icon-btn", afterClickFixture: "pickAway", ready: ".status-actions .wifi-link" },
  { name: "main-pick-usb", fixture: "usbChoice", ready: '.status-actions [data-testid="use-device"]' },
  { name: "onboarding-1", click: [".status-actions .wifi-link", '[data-testid="open-settings"]', "aside .link.first ~ button.link:last-child"],
    ready: "main .page" },
  { name: "onboarding-2", click: ".page .nav .accent", ready: ".page .nav button:not(.accent)" },
  { name: "onboarding-3", click: ".page .nav .accent", ready: [".page .live.ok", ".page .why"] },
  { name: "onboarding-3-pick", fixture: "usbChoice", ready: '.page [data-testid="use-device"]' },
  { name: "onboarding-3-seen", fixture: "samsungUsb", ready: ".page .live .spin" },
  { name: "onboarding-samsung-2", click: ".page .nav button:not(.accent)", ready: [".page .brands", ".page .detected"] },
  { name: "onboarding-samsung-1", click: ".page .nav button:not(.accent)", ready: [".page .brands", ".page .detected"] },
  { name: "onboarding-xiaomi-1", fixture: "xiaomiUsb", ready: [".page .brands", ".page .detected"] },
  { name: "onboarding-pixel-1", fixture: "pixelUsb", ready: [".page .brands", ".page .detected"] },
  { name: "onboarding-pixel-2", click: ".page .nav .accent", ready: [".page .detected", ".page p.why"] },
];

/** @satisfies {import("../app/src/lib/api.ts").DeviceView} */
const device = { serial: "usb-pixel", model: "Pixel 8 Pro", name: "Pixel 8 Pro", wifi: false, state: "device", oldAndroid: null };

/**
 * @param {string} language
 * @param {string} version
 * @returns {import("../app/src/lib/api.ts").Snapshot}
 */
export function createSnapshot(language, version) {
  return {
    settings: {
      onboardingDone: true, facing: "back", cameraId: null, fps: 30, allowHighSpeed: false,
      mirror: false, rotation: 0, color: { brightness: 12, contrast: 4, saturation: -6, warmth: 0 },
      crop: { left: 13, right: 12, top: 10, bottom: 23 }, cropAspect: "free",
      bitrateMbps: 12, vcamWidth: 1920, vcamHeight: 1080, launchAtLogin: false, closeToTray: true, codec: "h264",
      autoStartCamera: false, onDemand: false, micEnabled: false, micDevice: null, micGain: 100, micSource: "auto",
      language: null, checkUpdates: true, lastSeenVersion: version,
      phone: null, phoneName: null, detailedLog: false,
    },
    standby: false,
    onDemandSupported: true,
    videoPaused: false,
    previewGeneration: 0,
    micOn: false, mic: { supported: false, status: { kind: "unsupported" }, device: null, devices: [], backend: null, install: { kind: "idle" } },
    cameraOn: true, status: { kind: "streaming", serial: device.serial, device: device.name, width: 1920, height: 1080 },
    device, devices: [device], usbChoices: [], wifiPhones: [{ id: "wifi-galaxy", name: "Galaxy S24 Ultra", serial: null, plain: false, picked: false }],
    cameras: [
      { id: "0", facing: "back", megapixels: 50, zoomMin: 1, zoomMax: 8 },
      { id: "2", facing: "back", megapixels: 12, zoomMin: 0.5, zoomMax: 4 },
      { id: "1", facing: "front", megapixels: 10, zoomMin: null, zoomMax: null },
    ],
    hiddenCameras: ["3"], selectedCamera: "0", outputAspect: "16:9",
    tiers: [
      { tier: 720, size: [1280, 720], available: true }, { tier: 1080, size: [1920, 1080], available: true },
      { tier: 1440, size: [2560, 1440], available: false }, { tier: 2160, size: [3840, 2160], available: false },
    ],
    aspects: [
      { aspect: "16:9", size: [1920, 1080] }, { aspect: "4:3", size: [1440, 1080] },
      { aspect: "1:1", size: [1080, 1080] }, { aspect: "9:16", size: [1080, 1920] },
    ],
    upscaled: false, fpsOptions: [{ value: 30, fps: 30, highSpeed: false }],
    capture: { size: [1920, 1080], fps: 30, highSpeed: false }, highSpeedOffered: true,
    hevc: true,
    torch: false, fps: 30, bitrate: 12_000_000, pickedWifi: false, zoom: 1, zoomRange: [0.5, 5],
    lagMs: null,
    problem: null, notice: null, portable: true, cameraMissing: false, mica: false,
    os: "windows", usbVendor: null, language, systemLanguage: language,
  };
}

/** @type {import("../app/src/lib/api.ts").MicDevice} */
const cable = { id: "cable", name: "CABLE Output", appName: "CABLE Output", kind: "vbCable" };

export const FIXTURES = {
  /**
   * @param {import("../app/src/lib/api.ts").Snapshot} base
   * @returns {import("../app/src/lib/api.ts").Snapshot}
   */
  cameraOff(base) {
    return { ...base, cameraOn: false, status: { kind: "stopped" } };
  },
  /**
   * @param {import("../app/src/lib/api.ts").Snapshot} base
   * @returns {import("../app/src/lib/api.ts").Snapshot}
   */
  settingsMic(base) {
    return {
      ...base,
      settings: { ...base.settings, bitrateMbps: null, micEnabled: true },
      micOn: true,
      mic: { ...base.mic, supported: true, status: { kind: "live" }, device: cable, devices: [cable], backend: "wasapi" },
    };
  },
  /**
   * An installed Windows 11 PC on the classic camera.
   * @param {import("../app/src/lib/api.ts").Snapshot} base
   * @returns {import("../app/src/lib/api.ts").Snapshot}
   */
  win11Off(base) {
    return { ...base, portable: false, win11Camera: { on: false, switching: false, blocked: null, error: null } };
  },
  /**
   * @param {import("../app/src/lib/api.ts").Snapshot} base
   * @returns {import("../app/src/lib/api.ts").Snapshot}
   */
  win11On(base) {
    return { ...FIXTURES.win11Off(base), win11Camera: { on: true, switching: false, blocked: null, error: null } };
  },
  /**
   * @param {import("../app/src/lib/api.ts").Snapshot} base
   * @returns {import("../app/src/lib/api.ts").Snapshot}
   */
  win11Portable(base) {
    return { ...base, portable: true, win11Camera: { on: false, switching: false, blocked: "portable", error: null } };
  },
  /**
   * Windows with on-demand streaming enabled in Settings.
   * @param {import("../app/src/lib/api.ts").Snapshot} base
   * @returns {import("../app/src/lib/api.ts").Snapshot}
   */
  onDemandOn(base) {
    return { ...base, onDemandSupported: true, settings: { ...base.settings, onDemand: true } };
  },
  /**
   * Windows with on-demand enabled while the phone microphone is active.
   * @param {import("../app/src/lib/api.ts").Snapshot} base
   * @returns {import("../app/src/lib/api.ts").Snapshot}
   */
  onDemandMic(base) {
    const micBase = FIXTURES.settingsMic(base);
    return { ...micBase, onDemandSupported: true, settings: { ...micBase.settings, onDemand: true } };
  },
  /**
   * Linux hides the on-demand toggle.
   * @param {import("../app/src/lib/api.ts").Snapshot} base
   * @returns {import("../app/src/lib/api.ts").Snapshot}
   */
  onDemandLinux(base) {
    return { ...base, os: "linux", onDemandSupported: false };
  },
  /**
   * Windows camera privacy blocks the Windows 11 camera.
   * @param {import("../app/src/lib/api.ts").Snapshot} base
   * @returns {import("../app/src/lib/api.ts").Snapshot}
   */
  win11PrivacyDenied(base) {
    return {
      ...FIXTURES.win11Off(base),
      win11Camera: { on: true, switching: false, blocked: null, error: { kind: "privacyDenied" } },
    };
  },
  /**
   * The Windows 11 camera could not start for another reason.
   * @param {import("../app/src/lib/api.ts").Snapshot} base
   * @returns {import("../app/src/lib/api.ts").Snapshot}
   */
  win11ActivationFailed(base) {
    return {
      ...FIXTURES.win11Off(base),
      win11Camera: { on: true, switching: false, blocked: null, error: { kind: "activationFailed", detail: "0x80040154" } },
    };
  },
  /**
   * @param {import("../app/src/lib/api.ts").Snapshot} base
   * @returns {import("../app/src/lib/api.ts").Snapshot}
   */
  wifiLag(base) {
    const wifi = { ...device, serial: "192.168.1.2:5555", wifi: true };
    return {
      ...FIXTURES.settingsMic(base),
      device: wifi,
      devices: [wifi],
      status: { kind: "streaming", serial: wifi.serial, device: wifi.name, width: 1920, height: 1080 },
      lagMs: 480,
    };
  },
  /**
   * @param {import("../app/src/lib/api.ts").Snapshot} base
   * @returns {import("../app/src/lib/api.ts").Snapshot}
   */
  micOnly(base) {
    return {
      ...FIXTURES.settingsMic(base),
      cameraOn: false,
      status: { kind: "listening", serial: device.serial, device: device.name },
    };
  },
  /**
   * @param {import("../app/src/lib/api.ts").Snapshot} base
   * @returns {import("../app/src/lib/api.ts").Snapshot}
   */
  encoderFailed(base) {
    return { ...FIXTURES.cameraOff(base), notice: { kind: "encoderFailed" } };
  },
  /**
   * @param {import("../app/src/lib/api.ts").Snapshot} base
   * @returns {import("../app/src/lib/api.ts").Snapshot}
   */
  startFailed(base) {
    return { ...FIXTURES.cameraOff(base), notice: { kind: "startFailed", message: "camera busy" } };
  },
  /**
   * @param {import("../app/src/lib/api.ts").Snapshot} base
   * @returns {import("../app/src/lib/api.ts").Snapshot}
   */
  micFailed(base) {
    const micBase = FIXTURES.settingsMic(base);
    return {
      ...micBase,
      mic: { ...micBase.mic, status: { kind: "failed", message: "device disconnected" } },
    };
  },
  /**
   * @param {import("../app/src/lib/api.ts").Snapshot} base
   * @returns {import("../app/src/lib/api.ts").Snapshot}
   */
  videoPaused(base) {
    return { ...base, videoPaused: true };
  },
  /**
   * @param {import("../app/src/lib/api.ts").Snapshot} base
   * @returns {import("../app/src/lib/api.ts").Snapshot}
   */
  videoPausedMic(base) {
    return { ...FIXTURES.settingsMic(base), videoPaused: true };
  },
  /**
   * Camera turned on and waiting for the first frame: no Pause button on the empty stage.
   * @param {import("../app/src/lib/api.ts").Snapshot} base
   * @returns {import("../app/src/lib/api.ts").Snapshot}
   */
  cameraWaiting(base) {
    return { ...base, cameraOn: true, previewGeneration: 1, status: { kind: "connecting", serial: device.serial } };
  },
  /**
   * Camera armed in on-demand standby: waiting for an app or window to wake the phone stream.
   * @param {import("../app/src/lib/api.ts").Snapshot} base
   * @returns {import("../app/src/lib/api.ts").Snapshot}
   */
  cameraStandby(base) {
    return {
      ...base,
      cameraOn: true,
      standby: true,
      previewGeneration: 1,
      status: null,
      settings: { ...base.settings, onDemand: true },
    };
  },
  /**
   * A Samsung phone plugged in with USB debugging still off: adb lists nothing yet.
   * @param {import("../app/src/lib/api.ts").Snapshot} base
   * @returns {import("../app/src/lib/api.ts").Snapshot}
   */
  samsungUsb(base) {
    return { ...base, device: null, devices: [], cameraOn: false, status: { kind: "waitingForDevice" }, usbVendor: "samsung" };
  },
  /**
   * @param {import("../app/src/lib/api.ts").Snapshot} base
   * @returns {import("../app/src/lib/api.ts").Snapshot}
   */
  xiaomiUsb(base) {
    return { ...FIXTURES.samsungUsb(base), usbVendor: "xiaomi" };
  },
  /**
   * @param {import("../app/src/lib/api.ts").Snapshot} base
   * @returns {import("../app/src/lib/api.ts").Snapshot}
   */
  pixelUsb(base) {
    return { ...FIXTURES.samsungUsb(base), usbVendor: "google" };
  },
  /**
   * @param {import("../app/src/lib/api.ts").Snapshot} base
   * @returns {import("../app/src/lib/api.ts").Snapshot}
   */
  pickAway(base) {
    const [phone, ...otherPhones] = base.wifiPhones;
    return {
      ...base,
      device: null,
      cameraOn: false,
      status: { kind: "waitingForDevice" },
      settings: { ...base.settings, phone: phone.id },
      wifiPhones: [{ ...phone, picked: true }, ...otherPhones],
      pickedWifi: true,
    };
  },
  /**
   * Two ready USB devices attached in automatic mode: the app waits for the user to pick one.
   * @param {import("../app/src/lib/api.ts").Snapshot} base
   * @returns {import("../app/src/lib/api.ts").Snapshot}
   */
  usbChoice(base) {
    /** @satisfies {import("../app/src/lib/api.ts").DeviceView} */
    const quest = { serial: "usb-quest", model: "Quest_3", name: null, wifi: false, state: "device", oldAndroid: null };
    return {
      ...base,
      device: null,
      cameraOn: false,
      status: { kind: "stopped" },
      devices: [device, quest],
      usbChoices: [device, quest],
    };
  },
};

/** @type {import("../app/src/lib/api.ts").UpdateView} */
export const UPDATE = {
  phase: "available", version: "9.0.0", notes: null, progress: null, error: null, portable: true, manual: false,
};

// A static QR encoding "Plugcam visual fixture". It cannot pair a real phone.
export const QR_MATRIX = `
00000000000000000000000000000
00000000000000000000000000000
00111111100111000000111111100
00100000100001100010100000100
00101110100111000100101110100
00101110101011010110101110100
00101110101010101010101110100
00100000100110001000100000100
00111111101010101010111111100
00000000000100100110000000000
00110001110110111100001100000
00000010000010000100011111000
00011111100101101100001001100
00101110011011001001110100100
00001010110110000110100100000
00100000000110101101010100000
00100100100000010100100011100
00101110011000101001001110100
00111011101100111011111110100
00000000001100000010001001100
00111111101010110010101000100
00100000101111001110001100000
00101110100011000111111111100
00101110100100111111100011100
00101110100010011101000000100
00100000101010110011110100100
00111111101011110010100100100
00000000000000000000000000000
00000000000000000000000000000`.trim().split("\n");
