import { execFileSync } from "node:child_process";
import { createServer } from "node:http";
import { mkdir, readFile, writeFile } from "node:fs/promises";
import { extname, resolve, sep } from "node:path";
import { fileURLToPath } from "node:url";
import { launchHeadlessCdp } from "./screenshots/cdp.mjs";
import { readFrontendLanguages } from "./i18n-check.mjs";
import { createSnapshot, FIXTURES, QR_MATRIX, SCREENS, UPDATE, VIEWPORTS } from "./ui-visual-screens.mjs";

const ROOT = fileURLToPath(new URL("../", import.meta.url));
const THEMES = ["light", "dark"];
const DEFAULT_SHOTS = ["en", "de", "ru", "ja"];

const USAGE = "Usage: pnpm ui:visual [--no-build] [--out DIR] [--locales en,de,...] [--shots en,de,...|all|none]";

export function parseArgs(args, supported) {
  const options = { build: true, out: ".cache/ui-visual", locales: supported, shots: DEFAULT_SHOTS };
  const names = { "--out": "out", "--locales": "locales", "--shots": "shots" };
  for (let index = 0; index < args.length; index++) {
    const arg = args[index];
    if (arg === "--no-build") options.build = false;
    else if (arg === "--help") return { help: true };
    else if (Object.hasOwn(names, arg)) {
      const value = args[++index];
      if (!value || value.startsWith("--")) throw new Error(`${arg} requires a value`);
      options[names[arg]] = arg === "--out" ? value : value.split(",").map(code => code.trim());
    } else throw new Error(`Unknown option ${arg}`);
  }
  if (options.shots.length === 1 && options.shots[0] === "all") options.shots = options.locales;
  if (options.shots.length === 1 && options.shots[0] === "none") options.shots = [];
  for (const [label, codes] of [["--locales", options.locales], ["--shots", options.shots]]) {
    for (const code of codes) {
      if (!supported.includes(code)) throw new Error(`${label}: unknown locale ${JSON.stringify(code)}`);
    }
  }
  options.locales = [...new Set(options.locales)];
  options.shots = [...new Set(options.shots)].filter(code => options.locales.includes(code));
  return options;
}

const qrPath = QR_MATRIX.flatMap((row, y) => [...row].map((pixel, x) => pixel === "1" ? `M${x} ${y}h1v1h-1z` : "")).join("");
const QR_SVG = `<svg viewBox="-2 -2 33 33" shape-rendering="crispEdges"><path fill="white" d="M-2-2h33v33h-33z"/><path d="${qrPath}"/></svg>`;

async function previewJpeg() {
  const canvas = new OffscreenCanvas(960, 540);
  const ctx = canvas.getContext("2d");
  const sky = ctx.createLinearGradient(0, 0, 0, 540);
  sky.addColorStop(0, "#729aa5");
  sky.addColorStop(0.58, "#e9c59e");
  sky.addColorStop(1, "#f5dbc0");
  ctx.fillStyle = sky;
  ctx.fillRect(0, 0, 960, 540);
  ctx.fillStyle = "#fff0cd";
  ctx.beginPath();
  ctx.arc(700, 165, 54, 0, 2 * Math.PI);
  ctx.fill();
  const ridge = (color, y, amplitude, phase) => {
    ctx.fillStyle = color;
    ctx.beginPath();
    ctx.moveTo(0, 540);
    for (let x = 0; x <= 960; x += 8) ctx.lineTo(x, y + amplitude * (
      Math.sin(x / 113 + phase) + 0.35 * Math.sin(x / 39 + phase) + 0.18 * Math.sin(x / 17)));
    ctx.lineTo(960, 540);
    ctx.fill();
  };
  ridge("#927d86", 310, 54, 0.3);
  ridge("#616c76", 366, 53, 1.9);
  ridge("#39595c", 427, 36, 3.9);
  ridge("#23454a", 480, 25, 2.2);
  return (await canvas.convertToBlob({ type: "image/jpeg", quality: 0.92 })).arrayBuffer();
}

// Stringified for Page.addScriptToEvaluateOnNewDocument, before any application code runs.
function installMock(snapshots, update, qrSvg, makePreview) {
  let snapshot = structuredClone(snapshots.base);
  const callbacks = new Map();
  const events = new Map();
  let callbackId = 0;
  let eventId = 0;
  let endQrWait;
  let channel;
  let frameIndex = 0;
  const jpeg = makePreview();
  const unregisterListener = (name, id) => {
    const event = events.get(id);
    if (event?.name === name) callbacks.delete(event.handler);
    events.delete(id);
  };
  const emit = (name, payload) => {
    for (const [id, event] of events) {
      if (event.name === name) callbacks.get(event.handler)({ event: name, id, payload: structuredClone(payload) });
    }
  };
  const sendFrame = async () => {
    const message = await jpeg;
    callbacks.get(channel)({ message, index: frameIndex++ });
  };
  const commands = {
    get_state: () => structuredClone(snapshot),
    update_state: () => update,
    update_settings: ({ patch }) => {
      Object.assign(snapshot.settings, patch);
      if ("language" in patch) snapshot.language = patch.language ?? snapshot.systemLanguage;
      emit("state", snapshot);
    },
    set_preview_width: () => {},
    set_preview_active: () => {},
    set_wizard_open: () => {},
    subscribe_mic_level: () => {},
    refresh_mic_devices: () => {},
    set_crop_preview: sendFrame,
    subscribe_preview: ({ channel: next }) => {
      channel = Number(next.toJSON().split(":")[1]);
      frameIndex = 0;
      return sendFrame();
    },
    select_phone: ({ serial }) => {
      snapshot.device = snapshot.devices.find(device => device.serial === serial) ?? null;
      snapshot.settings.phone = serial;
      snapshot.pickedWifi = false;
      snapshot.wifiPhones[0].picked = false;
      snapshot.status = { kind: "stopped" };
      emit("state", snapshot);
    },
    wifi_qr_start: () => qrSvg,
    wifi_qr_wait: () => new Promise((_resolve, reject) => { endQrWait = reject; }),
    wifi_qr_cancel: () => { endQrWait?.("cancelled"); endQrWait = undefined; },
    "plugin:event|listen": ({ event, handler }) => {
      events.set(++eventId, { name: event, handler });
      return eventId;
    },
    "plugin:event|unlisten": ({ event, eventId: id }) => unregisterListener(event, id),
  };
  window.__TAURI_EVENT_PLUGIN_INTERNALS__ = { unregisterListener };
  window.__TAURI_INTERNALS__ = {
    transformCallback(callback, once) {
      const id = ++callbackId;
      callbacks.set(id, value => {
        if (once) callbacks.delete(id);
        callback(value);
      });
      return id;
    },
    unregisterCallback: id => callbacks.delete(id),
    async invoke(command, args) {
      if (!Object.hasOwn(commands, command)) {
        console.error(`Unhandled visual fixture IPC: ${command}`);
        throw new Error(`Unhandled visual fixture IPC: ${command}`);
      }
      return commands[command](args);
    },
  };
  window.visualFixture = name => {
    snapshot = structuredClone(snapshots[name]);
    emit("state", snapshot);
  };
  document.addEventListener("DOMContentLoaded", () => {
    const style = document.createElement("style");
    style.textContent = "*, *::before, *::after { animation: none !important; transition: none !important; }";
    document.head.append(style);
  }, { once: true });
}

export function classifyBounds(rect, bounds, { x, y, scrollY = false }) {
  const axes = [];
  const slop = 1;
  if (x && (rect.left < bounds.left - slop || rect.right > bounds.right + slop)) axes.push("horizontal");
  if (y && (rect.top < bounds.top - slop || (!scrollY && rect.bottom > bounds.bottom + slop))) axes.push("vertical");
  return axes;
}

// Measure laid-out text ranges, including the full run hidden by CSS ellipsis.
function inspectDom(classify, required) {
  const failures = [];
  for (const selector of required) {
    if (!document.querySelector(selector)?.getClientRects().length) {
      failures.push(`Screen did not render ${selector}`);
    }
  }
  const root = document.documentElement;
  const aside = document.querySelector("aside");
  for (const [name, element] of [["page", root], ["aside", aside]]) {
    if (element && element.scrollWidth > element.clientWidth + 1) {
      failures.push(`${name} horizontal overflow (${element.scrollWidth}px > ${element.clientWidth}px)`);
    }
  }

  // Wide window: only the sidebar may bounce; narrow: the page scrolls as usual.
  if (aside && window.innerWidth >= 720) {
    if (getComputedStyle(aside).overscrollBehaviorY !== "contain") failures.push("aside overscroll chains to the window");
    if (getComputedStyle(root).overscrollBehaviorY !== "none") failures.push("page can bounce in the wide layout");
  } else if (aside && getComputedStyle(root).overflowY === "hidden") {
    failures.push("narrow page cannot scroll");
  }

  const cache = new Map();
  const styles = element => {
    if (!cache.has(element)) cache.set(element, getComputedStyle(element));
    return cache.get(element);
  };
  const describe = element => element.localName + [...element.classList].filter(name => !name.startsWith("svelte-"))
    .map(name => "." + name).join("");
  const inspectText = (element, text, rects, kind = "") => {
    const clipped = new Set();
    for (const rect of rects) {
      for (let ancestor = element; ancestor && ancestor !== root; ancestor = ancestor.parentElement) {
        const css = styles(ancestor);
        const control = ancestor.matches("button, h1, h2, h3, summary, .chip");
        const x = control || css.overflowX !== "visible";
        // Glyph bounds can extend beyond a heading's line box without being clipped.
        const y = css.overflowY !== "visible";
        if ((!x && !y) || !ancestor.getClientRects().length) continue;
        const box = ancestor.getBoundingClientRect();
        // Ellipsis uses the content box. Other overflow clips use the padding box.
        const ellipsis = css.textOverflow === "ellipsis";
        const left = box.left + ancestor.clientLeft;
        const top = box.top + ancestor.clientTop;
        const bounds = {
          left: left + (ellipsis ? parseFloat(css.paddingLeft) : 0),
          right: left + ancestor.clientWidth - (ellipsis ? parseFloat(css.paddingRight) : 0),
          top: top - ancestor.scrollTop,
          bottom: top + ancestor.clientHeight,
        };
        const scrollY = ["auto", "scroll"].includes(css.overflowY);
        for (const axis of classify(rect, bounds, { x, y, scrollY })) clipped.add(`${axis} by ${describe(ancestor)}`);
      }
      // The document can scroll down in the narrow layout. Negative coordinates are unreachable.
      const bounds = { left: 0, right: root.clientWidth, top: -window.scrollY };
      for (const axis of classify(rect, bounds, { x: true, y: true, scrollY: true })) clipped.add(`${axis} by page`);
    }
    if (clipped.size) failures.push(`${describe(element)}${kind}: ${[...clipped].join(", ")}: ${JSON.stringify(text.slice(0, 180))}`);
  };

  const textNodes = document.createTreeWalker(document.querySelector("main"), NodeFilter.SHOW_TEXT);
  const range = document.createRange();
  for (let node = textNodes.nextNode(); node; node = textNodes.nextNode()) {
    const parent = node.parentElement;
    const text = node.data.replace(/\s+/g, " ").trim();
    if (!text || parent.closest("svg, option, script, style") || styles(parent).visibility !== "visible") continue;
    // Leading/trailing whitespace has no ink, including spaces around inline icons.
    const start = node.data.length - node.data.trimStart().length;
    range.setStart(node, start);
    range.setEnd(node, node.data.trimEnd().length);
    inspectText(parent, text, range.getClientRects());
  }
  const canvas = document.createElement("canvas").getContext("2d");
  for (const combo of document.querySelectorAll('main [role="combobox"]')) {
    if (!combo.getClientRects().length) continue;
    const label = combo.querySelector(".label") ?? combo;
    const css = styles(label);
    canvas.font = `${css.fontWeight} ${css.fontSize} ${css.fontFamily}`;
    const available = label === combo
      ? combo.clientWidth - parseFloat(css.paddingLeft) - parseFloat(css.paddingRight)
      : label.clientWidth;
    for (const option of JSON.parse(combo.getAttribute("data-options") ?? "[]")) {
      const width = canvas.measureText(option.label).width;
      if (width > available + 1) {
        failures.push(`select ${combo.getAttribute("aria-label")}: option ${JSON.stringify(option.label)} ${Math.ceil(width)}px > ${Math.floor(available)}px`);
      }
    }
  }
  return [...new Set(failures)];
}

const TYPES = { ".html": "text/html", ".js": "text/javascript", ".css": "text/css", ".svg": "image/svg+xml",
  ".png": "image/png", ".jpg": "image/jpeg", ".webp": "image/webp", ".woff2": "font/woff2" };

async function serveDist() {
  const dist = resolve(ROOT, "dist");
  await readFile(resolve(dist, "index.html"));
  const server = createServer(async (req, res) => {
    try {
      const path = decodeURIComponent(new URL(req.url, "http://127.0.0.1").pathname);
      const file = resolve(dist, path === "/" ? "index.html" : "." + path);
      if (!file.startsWith(dist + sep)) {
        res.writeHead(404).end();
        return;
      }
      const body = await readFile(file);
      res.writeHead(200, { "Content-Type": TYPES[extname(file)] ?? "application/octet-stream" }).end(body);
    } catch (error) {
      res.writeHead(error.code === "ENOENT" ? 404 : 500).end();
    }
  });
  await new Promise((done, reject) => {
    server.once("error", reject);
    server.listen(0, "127.0.0.1", done);
  });
  return { url: `http://127.0.0.1:${server.address().port}/`, close: () => new Promise(done => server.close(done)) };
}

async function resize(cdp, viewport) {
  await cdp.send("Emulation.setDeviceMetricsOverride", { ...viewport, deviceScaleFactor: 1, mobile: false });
}

async function settled(cdp) {
  await cdp.evalJs("document.fonts.ready.then(() => new Promise(requestAnimationFrame))");
}

// The shortcut must work from a scrolled sidebar at every size: focus on the switch and its whole row in view.
const revealCycle = `(async () => {
  const frame = () => new Promise(requestAnimationFrame);
  window.visualFixture("cameraOff");
  await frame();
  const toggle = document.querySelector('[data-testid="format-toggle"]');
  if (!toggle) throw new Error("missing format toggle");
  if (toggle.getAttribute("aria-expanded") !== "true") {
    toggle.click();
    await frame();
  }
  const aside = document.querySelector("aside");
  const scrolls = getComputedStyle(aside).overflowY !== "visible";
  if (scrolls) aside.scrollTop = 320;
  else window.scrollTo(0, 320);
  await frame();
  if ((scrolls ? aside.scrollTop : window.scrollY) === 0) throw new Error("the sidebar did not scroll before the shortcut");
  const link = document.querySelector(".hint-action .wifi-link");
  if (!link || !link.checkVisibility()) throw new Error("the slow-motion link is not visible");
  link.click();
  await frame();
  await frame();
  const input = document.querySelector("#set-high-speed");
  if (!input) throw new Error("the shortcut did not open the slow-motion switch");
  if (document.activeElement !== input) throw new Error("focus is not on the slow-motion switch");
  const row = input.closest(".row").getBoundingClientRect();
  const view = scrolls ? aside.getBoundingClientRect() : { top: 0, bottom: window.innerHeight };
  if (row.top < view.top - 1 || row.bottom > view.bottom + 1) {
    throw new Error("the slow-motion row is out of view (" + Math.round(row.top) + ".." + Math.round(row.bottom) + " in " + Math.round(view.top) + ".." + Math.round(view.bottom) + ")");
  }
  document.querySelector("aside header .icon-btn").click();
  await frame();
})()`;

async function clickSelectors(cdp, selectors) {
  const list = [selectors ?? []].flat();
  if (!list.length) return;
  await cdp.evalJs(`(async () => {
    for (const selector of ${JSON.stringify(list)}) {
      const control = document.querySelector(selector);
      if (!control || control.disabled) throw new Error("Cannot click " + selector);
      control.click();
      await new Promise(requestAnimationFrame);
    }
  })()`);
}

async function enterScreen(cdp, screen) {
  if (screen.reveal) {
    for (const viewport of VIEWPORTS) {
      await resize(cdp, viewport);
      await settled(cdp);
      await cdp.evalJs(revealCycle).catch(error => {
        throw new Error(`${viewport.width}x${viewport.height}: ${error.message}`);
      });
    }
    await resize(cdp, VIEWPORTS[1]);
    await settled(cdp);
  }
  const clicks = [screen.click ?? []].flat();
  await cdp.evalJs(`(async () => {
    const applyFixture = async name => {
      if (!name) return;
      window.visualFixture(name);
      await new Promise(requestAnimationFrame);
    };
    await applyFixture(${JSON.stringify(screen.fixture ?? null)});
    for (const selector of ${JSON.stringify(clicks)}) {
      const control = document.querySelector(selector);
      if (!control || control.disabled) throw new Error("Cannot click " + selector);
      control.click();
      await new Promise(requestAnimationFrame);
    }
    await applyFixture(${JSON.stringify(screen.afterClickFixture ?? null)});
  })()`);
}

function caseErrors(events) {
  return events.flatMap(({ method, params }) => {
    if (method === "Runtime.exceptionThrown") {
      const details = params.exceptionDetails;
      return [details.exception?.description ?? details.text];
    }
    if (method === "Runtime.consoleAPICalled" && params.type === "error") {
      return [params.args.map(arg => arg.value ?? arg.description).join(" ")];
    }
    if (method === "Log.entryAdded" && params.entry.level === "error") {
      return [`${params.entry.text} ${params.entry.url ?? ""}`.trim()];
    }
    return [];
  });
}

async function saveJpeg(cdp, filename) {
  const { result } = await cdp.send("Page.captureScreenshot", { format: "jpeg", quality: 92, optimizeForSpeed: true });
  await writeFile(filename, Buffer.from(result.data, "base64"));
}

async function scrollTo(cdp, selector) {
  await cdp.evalJs(`(() => {
    const element = document.querySelector(${JSON.stringify(selector)});
    if (!element) throw new Error("Cannot find screenshot anchor " + ${JSON.stringify(selector)});
    const scrollable = element.closest("aside");
    element.scrollIntoView({ block: "start" });
    if (scrollable?.scrollTop) scrollable.scrollTop -= 12;
    if (window.scrollY) window.scrollBy(0, -12);
  })()`);
  await settled(cdp);
}

export function sheetLayout(count, viewport) {
  const columns = Math.min(3, count);
  const tileWidth = Math.min(420, viewport.width);
  const tileHeight = Math.round(tileWidth * viewport.height / viewport.width);
  const gap = 12;
  const label = 23;
  return {
    columns, tileWidth, tileHeight, gap, label,
    width: columns * tileWidth + (columns + 1) * gap,
    height: Math.ceil(count / columns) * (tileHeight + label + gap) + gap,
  };
}

async function saveSheet(cdp, directory, shots, viewport) {
  const { columns, tileWidth, tileHeight, gap, label, width, height } = sheetLayout(shots.length, viewport);
  const cards = await Promise.all(shots.map(async ({ name, file }) => ({
    name, src: "data:image/jpeg;base64," + (await readFile(file)).toString("base64"),
  })));
  await resize(cdp, { width, height });
  // Navigate away from the app before rendering and measuring the contact sheet.
  await cdp.send("Page.navigate", { url: "about:blank" });
  await cdp.evalJs(`(async () => {
    document.body.style.cssText = "box-sizing:border-box;margin:0;padding:${gap}px;display:grid;grid-template-columns:repeat(${columns},${tileWidth}px);gap:${gap}px;background:#202428;color:#fff;font:14px system-ui";
    document.body.replaceChildren();
    for (const { name, src } of ${JSON.stringify(cards)}) {
      const tile = document.createElement("div");
      const caption = document.createElement("div");
      caption.textContent = name;
      caption.style.height = "${label}px";
      const img = new Image(${tileWidth}, ${tileHeight});
      img.style.display = "block";
      img.src = src;
      tile.append(caption,img);
      document.body.append(tile);
    }
    await Promise.all([...document.images].map(img => img.decode()));
    await document.fonts.ready;
  })()`);
  await saveJpeg(cdp, resolve(directory, `contact-${viewport.width}x${viewport.height}.jpg`));
}

async function loadApp(cdp, url, snapshots, theme) {
  await cdp.send("Emulation.setEmulatedMedia", {
    features: [{ name: "prefers-color-scheme", value: theme }, { name: "prefers-reduced-motion", value: "reduce" }],
  });
  const { result: { identifier } } = await cdp.send("Page.addScriptToEvaluateOnNewDocument", {
    source: `(${installMock})(${JSON.stringify(snapshots)}, ${JSON.stringify(UPDATE)}, ${JSON.stringify(QR_SVG)}, ${previewJpeg})`,
  });
  try {
    const { result } = await cdp.send("Page.navigate", { url });
    if (result.errorText) throw new Error(result.errorText);
    await cdp.evalJs(`new Promise((resolve, reject) => {
      const deadline = performance.now() + 5000;
      function ready() {
        if (document.documentElement?.lang === ${JSON.stringify(snapshots.base.language)} &&
            document.querySelector(".stage canvas:not(.hidden)") && document.querySelector('[data-testid="update"]')) resolve();
        else if (performance.now() > deadline) reject(new Error("Timed out waiting for the localized streaming UI"));
        else requestAnimationFrame(ready);
      }
      ready();
    })`);
  } finally {
    await cdp.send("Page.removeScriptToEvaluateOnNewDocument", { identifier });
  }
}

async function runMatrix(cdp, server, options, output) {
  const version = JSON.parse(await readFile(resolve(ROOT, "package.json"), "utf8")).version;
  const failures = [];
  let checked = 0;
  let screenshots = 0;
  let sheets = 0;
  for (const locale of options.locales) {
    const base = createSnapshot(locale, version);
    const snapshots = { base, ...Object.fromEntries(
      Object.entries(FIXTURES).map(([name, build]) => [name, build(base)]),
    ) };
    for (const theme of THEMES) {
      const directory = resolve(output, locale, theme);
      const shots = new Map(VIEWPORTS.map(viewport => [viewport, []]));
      let context = `${locale} / ${theme} / mount`;
      try {
        cdp.events.length = 0;
        await resize(cdp, VIEWPORTS[1]);
        await loadApp(cdp, server.url, snapshots, theme);
        for (const screen of SCREENS) {
          context = `${locale} / ${theme} / ${screen.name}`;
          await enterScreen(cdp, screen);
          const inspect = `(${inspectDom})(${classifyBounds}, ${JSON.stringify([screen.ready].flat())})`;
          for (const viewport of VIEWPORTS) {
            const size = `${viewport.width}x${viewport.height}`;
            context = `${locale} / ${theme} / ${screen.name} / ${size}`;
            await resize(cdp, viewport);
            await cdp.evalJs("window.scrollTo(0, 0); for (const el of document.querySelectorAll('aside, .page')) el.scrollTop = 0");
            await settled(cdp);
            if (screen.viewportClick) {
              await clickSelectors(cdp, screen.viewportClick);
              await settled(cdp);
            }
            const issues = [...await cdp.evalJs(inspect), ...caseErrors(cdp.events.splice(0))];
            for (const detail of new Set(issues)) failures.push({ case: context, detail });
            checked++;
            if (issues.length || options.shots.includes(locale)) {
              await mkdir(directory, { recursive: true });
              if (screen.scroll) await scrollTo(cdp, screen.scroll);
              const capture = async name => {
                const file = resolve(directory, `${size}-${name}.jpg`);
                await saveJpeg(cdp, file);
                shots.get(viewport).push({ file, name: `${locale} · ${theme} · ${size} · ${name}` });
                screenshots++;
              };
              await capture(screen.name);
              for (const shot of screen.shots ?? []) {
                if (shot.width !== viewport.width) continue;
                await scrollTo(cdp, shot.selector);
                await capture(shot.name);
              }
            }
          }
          if (screen.leaveClick) {
            await clickSelectors(cdp, screen.leaveClick);
            await settled(cdp);
          }
        }
        for (const detail of caseErrors(cdp.events.splice(0))) failures.push({ case: `${locale} / ${theme} / final render`, detail });
        for (const [viewport, captures] of shots) {
          if (!captures.length) continue;
          await saveSheet(cdp, directory, captures, viewport);
          sheets++;
        }
      } catch (error) {
        failures.push({ case: context, detail: error.message });
        for (const detail of caseErrors(cdp.events.splice(0))) failures.push({ case: context, detail });
      }
    }
  }
  return { checked, failures, screenshots, sheets };
}

async function main() {
  const options = parseArgs(process.argv.slice(2), readFrontendLanguages());
  if (options.help) {
    console.log(USAGE);
    return;
  }
  if (options.build) {
    execFileSync(process.execPath, [resolve(ROOT, "node_modules/vite/bin/vite.js"), "build"], { cwd: ROOT, stdio: "inherit" });
  }
  const output = resolve(ROOT, options.out);
  await mkdir(output, { recursive: true });
  const server = await serveDist();
  let cdp;
  try {
    cdp = await launchHeadlessCdp();
    await cdp.send("Runtime.enable");
    await cdp.send("Log.enable");
    await cdp.send("Page.enable");
    const report = await runMatrix(cdp, server, options, output);
    await writeFile(resolve(output, "report.json"), JSON.stringify(report, null, 2) + "\n");
    for (const failure of report.failures) console.error(`${failure.case}: ${failure.detail}`);
    console.log(`ui:visual: ${report.checked} cases (${options.locales.length} locales × ${THEMES.length} themes × ${SCREENS.length} screens × ${VIEWPORTS.length} viewports), ${report.failures.length} failures`);
    console.log(`ui:visual: ${report.screenshots} JPEG screenshots, ${report.sheets} contact sheets and report.json in ${output}`);
    if (report.failures.length) process.exitCode = 1;
  } finally {
    try { await cdp?.close(); }
    finally { await server.close(); }
  }
}

if (process.argv[1] && resolve(process.argv[1]) === fileURLToPath(import.meta.url)) {
  main().catch(error => {
    console.error(`ui:visual: ${error.message}`);
    process.exitCode = 1;
  });
}
