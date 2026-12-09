import { readdirSync, readFileSync } from "node:fs";
import { basename, join, resolve } from "node:path";
import { fileURLToPath } from "node:url";
import ts from "typescript";

const root = fileURLToPath(new URL("../", import.meta.url));
const lib = join(root, "app", "src", "lib");
const placeholders = /\{(\w+)\}/g;

// Fixed copy only. Dynamic names/numbers are checked with real values in ui:visual.
// Approximate advance widths leave room for padding and icons at the minimum window.
const COMPACT_GROUPS = [
  { max: 15, keys: ["wifi.method.qr", "wifi.method.code", "wifi.method.cable"] },
  { max: 20, keys: ["crop.mode.frame", "crop.mode.free", "crop.full", "crop.cancel", "crop.done", "upd.chip"] },
  { max: 22, keys: ["facing.back", "facing.front", "conn.usb", "conn.wifi", "app.back", "wiz.skip", "wiz.next", "wiz.done"] },
  { max: 28, keys: [
    "app.settings", "phones.title", "phones.list", "wifi.add", "sec.camera", "sec.picture", "sec.phone", "sec.quality",
    "set.video", "set.startup", "set.updates", "set.diag", "set.about", "live", "live.fps",
    "ctl.lens", "ctl.rotation", "ctl.mirror", "ctl.color", "ctl.color.brightness", "ctl.color.contrast",
    "ctl.color.saturation", "ctl.color.warmth", "ctl.color.reset", "ctl.crop", "ctl.torch", "ctl.zoom",
    "quality.shape", "quality.resolution", "quality.fps", "quality.fpsValue", "lens.main", "lens.front", "lens.wide",
  ] },
  { max: 32, keys: [
    "camera.on", "camera.off", "camera.starting", "camera.stopping", "portable.camera.add", "set.report.save",
    "upd.install", "upd.download", "upd.checkNow", "upd.retry", "upd.later", "wifi.qr.new", "wifi.pair",
    "wifi.pairing", "wifi.cable.go", "wifi.connect", "phones.forget",
  ] },
];
const COMPACT_BUDGETS = new Map(COMPACT_GROUPS.flatMap(({ max, keys }) => keys.map(key => [key, max])));

// Format: { locale: { "message.key": { max: 18, reason: "Why the wider label fits its rendered control" } } }.
// Use only after checking the rendered control at the minimum width in ui:visual.
const ALLOWANCES = {};

function parseTs(source, filename) {
  const file = ts.createSourceFile(filename, source, ts.ScriptTarget.Latest, true, ts.ScriptKind.TS);
  const diagnostic = file.parseDiagnostics[0];
  if (diagnostic) {
    const { line } = file.getLineAndCharacterOfPosition(diagnostic.start);
    throw new Error(`${filename}:${line + 1}: ${ts.flattenDiagnosticMessageText(diagnostic.messageText, "\n")}`);
  }
  return file;
}

function declaration(file, name) {
  return file.statements
    .filter(ts.isVariableStatement)
    .flatMap(statement => Array.from(statement.declarationList.declarations))
    .find(node => ts.isIdentifier(node.name) && node.name.text === name)?.initializer;
}

export function parseLocale(source, filename) {
  const file = parseTs(source, filename);
  const exported = file.statements.find(node => ts.isExportAssignment(node) && !node.isExportEquals)?.expression;
  const object = exported && ts.isIdentifier(exported) ? declaration(file, exported.text) : exported;
  if (!object || !ts.isObjectLiteralExpression(object)) {
    throw new Error(`${filename}: expected a default-exported message object`);
  }

  const messages = new Map();
  for (const property of object.properties) {
    if (!ts.isPropertyAssignment(property) ||
        !(ts.isStringLiteral(property.name) || ts.isIdentifier(property.name)) ||
        !ts.isStringLiteralLike(property.initializer)) {
      throw new Error(`${filename}: expected a literal message, got ${property.getText(file)}`);
    }
    const key = property.name.text;
    if (messages.has(key)) throw new Error(`${filename}: duplicate key ${key}`);
    messages.set(key, property.initializer.text);
  }
  return messages;
}

export function readFrontendLanguages() {
  const filename = join(lib, "i18n.ts");
  const file = parseTs(readFileSync(filename, "utf8"), filename);
  const registry = declaration(file, "LANGUAGES");
  if (!registry || !ts.isArrayLiteralExpression(registry)) {
    throw new Error("i18n.ts: expected LANGUAGES to be a literal array");
  }
  return registry.elements.map(entry => {
    const property = ts.isObjectLiteralExpression(entry) && entry.properties.find(node =>
      ts.isPropertyAssignment(node) && (ts.isIdentifier(node.name) || ts.isStringLiteral(node.name)) && node.name.text === "code");
    if (!property || !ts.isStringLiteral(property.initializer)) {
      throw new Error(`i18n.ts: expected a literal LANGUAGES code in ${entry.getText(file)}`);
    }
    return property.initializer.text;
  });
}

function readBackendLanguages() {
  const source = readFileSync(join(root, "src-tauri", "src", "app", "i18n.rs"), "utf8");
  const list = source.match(/^\s*pub const SUPPORTED_LANGUAGES: &\[&str\]\s*=\s*&\[([^\]]*)\];/m)?.[1];
  if (!list || !/^\s*"[A-Za-z0-9-]+"(?:\s*,\s*"[A-Za-z0-9-]+")*\s*,?\s*$/.test(list)) {
    throw new Error("i18n.rs: expected SUPPORTED_LANGUAGES to be a literal array of locale codes");
  }
  return [...list.matchAll(/"([^"]+)"/g)].map(([, code]) => code);
}

// Full-width forms, East Asian punctuation and CJK/Hangul/Kana scripts, with zero-width combining marks.
const wide = /[\u3000-\u303f\uff01-\uff60\uffe0-\uffe6]|\p{Script=Han}|\p{Script=Hangul}|\p{Script=Hiragana}|\p{Script=Katakana}/u;
function visualWidth(value) {
  let width = 0;
  for (const char of value.replace(placeholders, "")) {
    if (/\p{Mark}|\p{Cf}/u.test(char)) continue;
    if (/[\uff61-\uff9f]/u.test(char)) width += 1;
    else if (wide.test(char)) width += 2;
    else width += 1;
  }
  return width;
}

function placeholderSignature(value) {
  return Array.from(value.matchAll(placeholders), ([match]) => match).sort().join(" ");
}

export function validateLocales(locales, frontend, backend, allowances = ALLOWANCES) {
  const failures = [];
  const fail = (locale, key, kind, detail) => failures.push({ locale, key, kind, detail });
  const expected = locales.get("en");
  for (const [source, codes] of [["LANGUAGES", frontend], ["SUPPORTED_LANGUAGES", backend]]) {
    const seen = new Set();
    for (const code of codes) {
      if (seen.has(code)) fail(code, source, "locale", "listed more than once");
      if (!locales.has(code)) fail(code, source, "locale", "missing locale file");
      seen.add(code);
    }
    for (const code of locales.keys()) {
      if (!seen.has(code)) fail(code, source, "locale", "locale file is not listed");
    }
  }
  if (!expected) {
    fail("en", "", "locale", "English source dictionary is missing");
    return failures;
  }

  for (const [locale, messages] of locales) {
    for (const key of expected.keys()) {
      if (!messages.has(key)) fail(locale, key, "missing", "key exists in English");
    }
    for (const [key, value] of messages) {
      if (!expected.has(key)) {
        fail(locale, key, "extra", "key does not exist in English");
        continue;
      }
      if (!value.trim()) fail(locale, key, "empty", "no visible text");
      const signature = placeholderSignature(value);
      const original = placeholderSignature(expected.get(key));
      if (signature !== original) fail(locale, key, "placeholder", `expected [${original}], found [${signature}]`);

      const budget = COMPACT_BUDGETS.get(key);
      if (budget === undefined) continue;
      const max = allowances[locale]?.[key]?.max ?? budget;
      const width = visualWidth(value);
      if (width > max) fail(locale, key, "width", `${width} visual units exceeds ${max}: ${JSON.stringify(value)}`);
    }
  }

  for (const [locale, keys] of Object.entries(allowances)) {
    for (const [key, { max, reason }] of Object.entries(keys)) {
      const budget = COMPACT_BUDGETS.get(key);
      const value = locales.get(locale)?.get(key);
      if (value === undefined || budget === undefined || !Number.isFinite(max) || max <= budget || !reason?.trim()) {
        fail(locale, key, "allowance", "expected an existing compact key, a larger finite limit and a reason");
      } else if (visualWidth(value) <= budget) {
        fail(locale, key, "allowance", "remove the unused allowance");
      }
    }
  }
  return failures;
}

export function checkRepository() {
  const directory = join(lib, "locales");
  const files = readdirSync(directory).filter(name => name.endsWith(".ts"));
  const locales = new Map(files.map(name => [
    basename(name, ".ts"), parseLocale(readFileSync(join(directory, name), "utf8"), name),
  ]));
  const failures = validateLocales(locales, readFrontendLanguages(), readBackendLanguages());
  return { failures, locales: locales.size, keys: locales.get("en")?.size ?? 0 };
}

if (process.argv[1] && resolve(process.argv[1]) === fileURLToPath(import.meta.url)) {
  try {
    const { failures, locales, keys } = checkRepository();
    for (const { locale, key, kind, detail } of failures) {
      console.error(`${locale} ${key}: ${kind}: ${detail}`);
    }
    console.log(`i18n:check: ${locales} locales, ${keys} English keys, ${failures.length} violations`);
    if (failures.length) process.exitCode = 1;
  } catch (error) {
    console.error(`i18n:check: ${error.message}`);
    process.exitCode = 1;
  }
}
