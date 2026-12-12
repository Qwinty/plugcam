// A tiny Chrome DevTools Protocol client for Plugcam's WebView2, started with
// WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS="--remote-debugging-port=9222 ..." (see README.md here).
//   node cdp.mjs eval "<js expression>"     prints the value; promises are awaited
//   node cdp.mjs shot out.png               light theme
//   node cdp.mjs shotdark out.png           dark theme
//   node cdp.mjs console [seconds]          reloads and prints console messages and exceptions
// SIZE=980x668 DPR=2 renders the shot at that CSS size and pixel ratio, whatever the window size.
// CDP_PORT picks another port than 9222.
import { spawn } from "node:child_process";
import { existsSync, writeFileSync } from "node:fs";
import { mkdtemp, readFile, rm } from "node:fs/promises";
import { tmpdir } from "node:os";
import { delimiter, join, resolve } from "node:path";
import { setTimeout as delay } from "node:timers/promises";
import { fileURLToPath } from "node:url";

export async function connectCdp(port = Number(process.env.CDP_PORT || 9222), timeoutMs = 0) {
  const targets = await (await fetch(`http://127.0.0.1:${port}/json`)).json();
  const page = targets.find((t) => t.type === "page");
  if (!page) throw new Error("no page target: " + JSON.stringify(targets));

  const ws = new WebSocket(page.webSocketDebuggerUrl);
  await new Promise((open, reject) => {
    ws.addEventListener("open", open, { once: true });
    ws.addEventListener("error", () => reject(new Error("Could not open the CDP WebSocket")), { once: true });
  });
  let id = 0;
  const pending = new Map();
  const events = [];
  ws.addEventListener("close", () => {
    for (const { reject, timer } of pending.values()) {
      clearTimeout(timer);
      reject(new Error("CDP WebSocket closed"));
    }
    pending.clear();
  });
  ws.addEventListener("message", (m) => {
    const msg = JSON.parse(m.data);
    if (msg.id && pending.has(msg.id)) {
      const { resolve, reject, timer } = pending.get(msg.id);
      clearTimeout(timer);
      pending.delete(msg.id);
      if (msg.error) reject(new Error(msg.error.message));
      else resolve(msg);
    } else if (msg.method) events.push(msg);
  });
  const send = (method, params = {}) =>
    new Promise((resolveMsg, rejectMsg) => {
      const i = ++id;
      if (ws.readyState !== WebSocket.OPEN) {
        rejectMsg(new Error("CDP WebSocket is not open"));
        return;
      }
      const timer = timeoutMs ? setTimeout(() => {
        pending.delete(i);
        rejectMsg(new Error(`CDP ${method} timed out`));
      }, timeoutMs) : undefined;
      pending.set(i, { resolve: resolveMsg, reject: rejectMsg, timer });
      ws.send(JSON.stringify({ id: i, method, params }));
    });
  const evalJs = async (expression) => {
    const r = await send("Runtime.evaluate", { expression, awaitPromise: true, returnByValue: true });
    if (r.result?.exceptionDetails) {
      throw new Error(r.result.exceptionDetails.exception?.description ?? r.result.exceptionDetails.text);
    }
    return r.result?.result?.value;
  };
  return { send, evalJs, events, close: () => ws.close() };
}

function findBrowser() {
  if (process.env.UI_VISUAL_BROWSER) return process.env.UI_VISUAL_BROWSER;
  const windows = process.platform === "win32";
  const names = windows ? ["msedge.exe", "chrome.exe"] : ["chromium", "chromium-browser", "google-chrome"];
  const candidates = (process.env.PATH ?? "").split(delimiter).flatMap(dir => names.map(name => join(dir, name)));
  if (windows) {
    for (const dir of [process.env["ProgramFiles(x86)"], process.env.ProgramFiles, process.env.LOCALAPPDATA].filter(Boolean)) {
      candidates.push(join(dir, "Microsoft", "Edge", "Application", "msedge.exe"));
      candidates.push(join(dir, "Google", "Chrome", "Application", "chrome.exe"));
    }
  }
  const browser = candidates.find(path => existsSync(path));
  if (!browser) throw new Error("Install Edge, Chrome or Chromium, or set UI_VISUAL_BROWSER to its executable");
  return browser;
}

export async function launchHeadlessCdp() {
  const browser = findBrowser();
  const profile = await mkdtemp(join(tmpdir(), "plugcam-visual-"));
  const child = spawn(browser, [
    "--headless", "--no-first-run", "--no-default-browser-check", "--disable-extensions",
    "--disable-backgrounding-occluded-windows", "--disable-renderer-backgrounding",
    "--remote-debugging-port=0", `--user-data-dir=${profile}`, "about:blank",
  ], { stdio: ["ignore", "ignore", "pipe"], windowsHide: true });
  let spawnError;
  let stderr = "";
  child.stderr.setEncoding("utf8").on("data", chunk => { stderr = (stderr + chunk).slice(-2000); });
  const exited = new Promise(done => {
    child.once("exit", done);
    child.once("error", error => {
      spawnError = error;
      done();
    });
  });
  let cdp;
  const close = async () => {
    cdp?.close();
    child.kill();
    await exited;
    child.stderr.destroy();
    await rm(profile, { recursive: true, force: true, maxRetries: 8, retryDelay: 100 });
  };
  try {
    const portFile = join(profile, "DevToolsActivePort");
    const deadline = Date.now() + 10_000;
    while (Date.now() < deadline && !spawnError && child.exitCode === null) {
      const port = await readFile(portFile, "utf8").catch(error => {
        if (error.code !== "ENOENT") throw error;
        return "";
      });
      if (port) {
        cdp = await connectCdp(Number(port.split("\n")[0]), 10_000);
        return { ...cdp, close };
      }
      await delay(50);
    }
    throw new Error(`Could not start headless Chromium: ${spawnError?.message ?? stderr.trim()}`);
  } catch (error) {
    await close();
    throw error;
  }
}

if (process.argv[1] && resolve(process.argv[1]) === fileURLToPath(import.meta.url)) {
  const [action, arg] = process.argv.slice(2);
  const cdp = await connectCdp();
  try {
    if (action === "eval") {
      const r = await cdp.send("Runtime.evaluate", { expression: arg, awaitPromise: true, returnByValue: true });
      console.log(JSON.stringify(r.result?.result?.value ?? r.result, null, 2));
    } else if (action === "shot" || action === "shotdark") {
      if (process.env.SIZE) {
        const [width, height] = process.env.SIZE.split("x").map(Number);
        await cdp.send("Emulation.setDeviceMetricsOverride", {
          width,
          height,
          deviceScaleFactor: Number(process.env.DPR || 1),
          mobile: false,
        });
        await new Promise((r) => setTimeout(r, 300));
      }
      const scheme = action === "shotdark" ? "dark" : "light";
      await cdp.send("Emulation.setEmulatedMedia", { features: [{ name: "prefers-color-scheme", value: scheme }] });
      await new Promise((r) => setTimeout(r, 250));
      const r = await cdp.send("Page.captureScreenshot", { format: "png" });
      writeFileSync(arg, Buffer.from(r.result.data, "base64"));
      if (process.env.SIZE) await cdp.send("Emulation.clearDeviceMetricsOverride");
      await cdp.send("Emulation.setEmulatedMedia", { features: [] });
      console.log("saved", arg);
    } else if (action === "console") {
      await cdp.send("Runtime.enable");
      await cdp.send("Log.enable");
      await cdp.send("Page.enable");
      await cdp.send("Page.reload");
      await new Promise((r) => setTimeout(r, (Number(arg) || 4) * 1000));
      for (const e of cdp.events) {
        if (e.method === "Runtime.consoleAPICalled")
          console.log(e.params.type, e.params.args.map((a) => a.value ?? a.description).join(" "));
        if (e.method === "Runtime.exceptionThrown")
          console.log("EXCEPTION", e.params.exceptionDetails.exception?.description ?? e.params.exceptionDetails.text);
        if (e.method === "Log.entryAdded") console.log("log", e.params.entry.level, e.params.entry.text, e.params.entry.url ?? "");
      }
    } else {
      console.error("usage: node cdp.mjs eval <js> | shot <out.png> | shotdark <out.png> | console [seconds]");
      process.exit(2);
    }
  } finally {
    cdp.close();
  }
}
