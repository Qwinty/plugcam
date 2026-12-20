import assert from "node:assert/strict";
import { existsSync } from "node:fs";
import { registerHooks } from "node:module";
import test from "node:test";
import { fileURLToPath, pathToFileURL } from "node:url";
import { dirname, resolve } from "node:path";

registerHooks({
  resolve(specifier, context, nextResolve) {
    if (specifier.startsWith(".") && context.parentURL && !specifier.endsWith(".ts") && !specifier.endsWith(".mjs")) {
      const candidate = resolve(dirname(fileURLToPath(context.parentURL)), `${specifier}.ts`);
      if (existsSync(candidate)) {
        return { url: pathToFileURL(candidate).href, shortCircuit: true };
      }
    }
    return nextResolve(specifier, context);
  },
});

const { setOs } = await import("./i18n.ts");
const { installedCameraMissing, stageCopy, statusInfo, usbChoiceLabels, wifiLagMs } = await import("./status.ts");

function makeSnapshot(overrides = {}) {
  return {
    settings: {
      onboardingDone: true,
      facing: "back",
      cameraId: null,
      fps: 30,
      allowHighSpeed: false,
      mirror: false,
      rotation: 0,
      color: { brightness: 0, contrast: 0, saturation: 0, warmth: 0 },
      crop: { left: 0, right: 0, top: 0, bottom: 0 },
      cropAspect: "frame",
      bitrateMbps: null,
      vcamWidth: 1920,
      vcamHeight: 1080,
      launchAtLogin: false,
      closeToTray: true,
      autoStartCamera: false,
      onDemand: false,
      micEnabled: false,
      micDevice: null,
      micGain: 100,
      micSource: "auto",
      language: "en",
      checkUpdates: true,
      lastSeenVersion: "0.3.0",
      phone: null,
      phoneName: null,
      detailedLog: false,
    },
    cameraOn: false,
    standby: false,
    onDemandSupported: true,
    micOn: false,
    mic: {
      supported: true,
      status: { kind: "off" },
      device: null,
      devices: [],
      backend: null,
      install: { kind: "idle" },
    },
    status: null,
    device: {
      serial: "834ee2d7",
      model: "PHK110",
      name: "OnePlus 11R",
      wifi: false,
      state: "device",
      oldAndroid: null,
    },
    cameras: [],
    hiddenCameras: [],
    selectedCamera: null,
    outputAspect: "16:9",
    tiers: [],
    aspects: [],
    upscaled: false,
    fpsOptions: [],
    capture: null,
    highSpeedOffered: false,
    torch: false,
    fps: 0,
    bitrate: 0,
    lagMs: null,
    devices: [],
    usbChoices: [],
    wifiPhones: [],
    pickedWifi: false,
    zoom: 1,
    zoomRange: null,
    problem: null,
    notice: null,
    portable: false,
    cameraMissing: false,
    mica: false,
    os: "windows",
    language: "en",
    systemLanguage: "en",
    ...overrides,
  };
}

const wifiDevice = { ...makeSnapshot().device, serial: "192.168.1.2:5555", wifi: true };
const wifiStream = makeSnapshot({
  cameraOn: true,
  device: wifiDevice,
  status: { kind: "streaming", serial: wifiDevice.serial, device: wifiDevice.name, width: 1920, height: 1080 },
  lagMs: 120,
});

test("Wi-Fi lag is rounded and clamped for the live chip", () => {
  assert.equal(wifiLagMs(wifiStream), 120);
  assert.equal(wifiLagMs({ ...wifiStream, lagMs: 0 }), 0);
  assert.equal(wifiLagMs({ ...wifiStream, lagMs: 120.5 }), 121);
  assert.equal(wifiLagMs({ ...wifiStream, lagMs: 4000 }), 999);
});

test("Wi-Fi lag is hidden without a live Wi-Fi camera measurement", () => {
  assert.equal(wifiLagMs({ ...wifiStream, device: { ...wifiDevice, wifi: false } }), null);
  assert.equal(wifiLagMs({ ...wifiStream, lagMs: null }), null);
  assert.equal(wifiLagMs({ ...wifiStream, status: { kind: "stopped" } }), null);
  assert.equal(wifiLagMs({ ...wifiStream, cameraOn: false }), null);
});

test("stageCopy deduplicates no-phone copy from sidebar status while keeping ready and error states", () => {
  const noPhone = makeSnapshot({ device: null });
  const sidebar = statusInfo(noPhone);
  const stage = stageCopy(noPhone);
  assert.equal(stage.empty.title, "No video yet");
  assert.notEqual(stage.empty.title, sidebar.title);
  assert.notEqual(stage.empty.hint, sidebar.hint);

  const readyOff = makeSnapshot({ cameraOn: false });
  assert.equal(stageCopy(readyOff).empty.title, "The camera is off");
  assert.deepEqual(stageCopy(readyOff).waiting, { title: "Waiting for the first frame…", hint: "" });

  const reconnecting = makeSnapshot({
    cameraOn: true,
    status: { kind: "reconnecting", attempt: 2, tries: 5 },
  });
  assert.equal(stageCopy(reconnecting).waiting.title, statusInfo(reconnecting).title);

  const pickUsb = makeSnapshot({
    device: null,
    usbChoices: [makeSnapshot().device],
  });
  assert.equal(stageCopy(pickUsb).empty.title, statusInfo(pickUsb).title);
});

test("installed Windows with unregistered camera shows reinstall error when mic is off", () => {
  setOs("windows");
  const snap = makeSnapshot({ os: "windows", portable: false, cameraMissing: true, micOn: false });
  assert.equal(installedCameraMissing(snap), true);
  const info = statusInfo(snap);
  assert.equal(info.tone, "error");
  assert.match(info.title, /Plugcam Camera is not installed/);
  assert.match(info.hint, /Reinstall Plugcam/);
});

test("installed Windows with unregistered camera still allows live mic-only status", () => {
  setOs("windows");
  const snap = makeSnapshot({
    os: "windows",
    portable: false,
    cameraMissing: true,
    micOn: true,
    status: { kind: "listening", serial: "834ee2d7", device: "OnePlus 11R" },
  });
  const info = statusInfo(snap);
  assert.equal(info.tone, "live");
  assert.equal(info.hint, "Phone microphone only");
});

test("portable Windows and Linux missing camera keep normal status instead of reinstall error", () => {
  setOs("windows");
  const portable = makeSnapshot({ os: "windows", portable: true, cameraMissing: true, micOn: false });
  assert.equal(installedCameraMissing(portable), false);
  assert.equal(statusInfo(portable).tone, "ok");

  setOs("linux");
  const linux = makeSnapshot({ os: "linux", portable: false, cameraMissing: true, micOn: false });
  assert.equal(installedCameraMissing(linux), false);
  assert.equal(statusInfo(linux).tone, "ok");
});

const android11 = { ...makeSnapshot().device, oldAndroid: "11" };

test("Android 11 shows live status while streaming only the microphone", () => {
  const snap = makeSnapshot({
    device: android11,
    micOn: true,
    status: { kind: "listening", serial: android11.serial, device: android11.name },
  });

  assert.deepEqual(statusInfo(snap), { tone: "live", title: "Streaming", hint: "Phone microphone only" });
});

test("Android 11 shows the camera compatibility error while idle with the mic off", () => {
  const info = statusInfo(makeSnapshot({ device: android11 }));

  assert.equal(info.tone, "error");
  assert.match(info.title, /Android 11/);
  assert.match(info.hint, /Android 12/);
});

test("Android 11 shows the camera compatibility error when connecting with the camera on", () => {
  const snap = makeSnapshot({
    device: android11,
    cameraOn: true,
    micOn: true,
    status: { kind: "connecting", serial: android11.serial },
  });

  assert.equal(statusInfo(snap).tone, "error");
});

for (const status of [
  { kind: "connecting", serial: android11.serial },
  { kind: "reconnecting", serial: android11.serial, attempt: 1, tries: 5 },
]) {
  test(`Android 11 shows ready status while the mic-only session is ${status.kind}`, () => {
    const snap = makeSnapshot({ device: android11, micOn: true, status });

    assert.equal(statusInfo(snap).tone, "ok");
  });
}

test("multiple USB devices in auto mode ask the user to pick one", () => {
  const pixel = makeSnapshot().device;
  const quest = { serial: "usb-quest", model: "Quest 3", name: null, wifi: false, state: "device", oldAndroid: null };
  const snap = makeSnapshot({
    device: null,
    devices: [pixel, quest],
    usbChoices: [pixel, quest],
  });

  assert.deepEqual(statusInfo(snap), {
    tone: "warn",
    title: "Several devices are connected",
    hint: "Choose the phone to use as the camera",
  });
});

test("usbChoiceLabels disambiguates duplicate device names with the last four serial characters", () => {
  const dev = (serial, model, name) => ({ serial, model, name, wifi: false, state: "device", oldAndroid: null });
  const distinct = usbChoiceLabels([
    dev("usb-pixel", "Pixel 8 Pro", "Pixel 8 Pro"),
    dev("usb-quest", "Quest_3", null),
  ]);
  assert.deepEqual(distinct.map((c) => c.label), ["Pixel 8 Pro", "Quest_3"]);

  const duplicates = usbChoiceLabels([
    dev("R58N1234ABCD", "Pixel 8", "Pixel 8"),
    dev("R58N9999WXYZ", "Pixel 8", null),
    dev("usb-quest", "Quest 3", "Quest 3"),
  ]);
  assert.deepEqual(duplicates.map((c) => c.label), ["Pixel 8 (…ABCD)", "Pixel 8 (…WXYZ)", "Quest 3"]);
});

test("encoderFailed maps to an error status with the actionable resolution hint", () => {
  const snap = makeSnapshot({
    cameraOn: true,
    status: { kind: "encoderFailed", serial: "834ee2d7" },
  });

  assert.deepEqual(statusInfo(snap), {
    tone: "error",
    title: "The phone can't stream at this resolution",
    hint: "The phone could not encode video at this resolution. The lens works: choose a lower resolution or frame rate, then turn the camera on.",
  });
});

const { autoStartQr } = await import("./status.ts");

test("autoStartQr starts immediately only for wifi focus or when no phones exist yet", () => {
  const empty = makeSnapshot({ device: null, devices: [], wifiPhones: [] });
  assert.equal(autoStartQr(empty), true);
  assert.equal(autoStartQr(empty, null), true);
  assert.equal(autoStartQr(empty, "wifi"), true);

  const withUsb = makeSnapshot({ devices: [makeSnapshot().device], wifiPhones: [] });
  assert.equal(autoStartQr(withUsb), false);
  assert.equal(autoStartQr(withUsb, null), false);
  assert.equal(autoStartQr(withUsb, "wifi"), true);

  const withSavedWifi = makeSnapshot({
    device: null,
    devices: [],
    wifiPhones: [{ id: "wifi-1", name: "Pixel 8", serial: null, plain: false, picked: false }],
  });
  assert.equal(autoStartQr(withSavedWifi), false);
  assert.equal(autoStartQr(withSavedWifi, "wifi"), true);
});

test("on-demand standby maps to a calm waiting status and keeps paused video visible", () => {
  const standby = makeSnapshot({
    cameraOn: true,
    standby: true,
    status: null,
  });
  assert.deepEqual(statusInfo(standby), {
    tone: "ok",
    title: "Waiting for an app",
    hint: "Phone starts when a video app uses Plugcam Camera",
  });
  assert.deepEqual(stageCopy(standby).waiting, {
    title: "Waiting for an app",
    hint: "Phone starts when a video app uses Plugcam Camera",
  });

  const standbyPaused = makeSnapshot({
    cameraOn: true,
    standby: true,
    videoPaused: true,
    status: null,
  });
  assert.deepEqual(statusInfo(standbyPaused), {
    tone: "warn",
    title: "Video paused",
    hint: "Apps see a neutral screen instead of your picture",
  });
});
