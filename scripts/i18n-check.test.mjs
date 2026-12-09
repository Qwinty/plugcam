import assert from "node:assert/strict";
import { it } from "node:test";
import { checkRepository, parseLocale, validateLocales } from "./i18n-check.mjs";

function validate(en, translated, allowances, frontend = ["en", "ja"], backend = frontend) {
  const locales = new Map([
    ["en", new Map(Object.entries(en))],
    ["ja", new Map(Object.entries(translated))],
  ]);
  return validateLocales(locales, frontend, backend, allowances);
}

it("reads the default dictionary and decodes escapes through the TypeScript AST", () => {
  const source = `const helper = { skip: "this" };
    const ja: Messages = { "message.value": "Text\\u00a0{name}", plain: \`a value\` };
    export default ja;`;
  assert.deepEqual([...parseLocale(source, "ja.ts")], [
    ["message.value", "Text\u00a0{name}"], ["plain", "a value"],
  ]);
  assert.throws(() => parseLocale('export default { text: "One", text: "Two" };', "ja.ts"), /duplicate key text/);
  assert.throws(() => parseLocale('export default { text: makeText() };', "ja.ts"), /expected a literal message/);
  assert.throws(() => parseLocale('export default { text: ', "ja.ts"), /ja\.ts:1:/);
});

it("finds missing keys, extra keys and whitespace-only messages", () => {
  const failures = validate({ missing: "Valid", blank: "Valid" }, { extra: "Extra", blank: " \t\u3000" });
  assert.deepEqual(failures.map(({ locale, key, kind }) => [locale, key, kind]), [
    ["ja", "missing", "missing"], ["ja", "extra", "extra"], ["ja", "blank", "empty"],
  ]);
});

it("compares placeholder names and counts while allowing reordered copy", () => {
  const en = { repeated: "{a} and {a}", reordered: "{a} then {b}", changed: "{first}" };
  const translation = { repeated: "{a}", reordered: "{b} before {a}", changed: "{last}" };
  assert.deepEqual(validate(en, translation).map(({ key, kind }) => [key, kind]), [
    ["repeated", "placeholder"], ["changed", "placeholder"],
  ]);
});

it("catches wide Japanese and Latin tabs at the same visual budget", () => {
  const en = { "wifi.method.code": "Pairing code" };
  assert.deepEqual(validate(en, { "wifi.method.code": "ＡＢ接続登録番号" }).map(({ kind }) => kind), ["width"]);
  assert.deepEqual(validate(en, { "wifi.method.code": "1234567890123456" }).map(({ kind }) => kind), ["width"]);
  assert.deepEqual(validate(en, { "wifi.method.code": "接続登録番号" }), []);
});

it("applies an allowance only to its locale and key and requires a reason", () => {
  const en = { "wifi.method.code": "Pairing code", "wifi.method.qr": "QR code" };
  const translation = { "wifi.method.code": "ＡＢ接続登録番号", "wifi.method.qr": "ＡＢ接続登録番号" };
  const allowances = { ja: { "wifi.method.code": { max: 16, reason: "The rendered button can fit this label." } } };
  assert.deepEqual(validate(en, translation, allowances).map(({ key }) => key), ["wifi.method.qr"]);
  allowances.ja["wifi.method.code"].reason = " ";
  assert.ok(validate(en, translation, allowances).some(({ kind }) => kind === "allowance"));
});

it("detects unlisted files, dangling codes and duplicate registry entries", () => {
  const failures = validate({ key: "English" }, { key: "Japanese" }, {}, ["en", "en"], ["en", "ja", "de"]);
  assert.deepEqual(failures.map(({ locale, key }) => [locale, key]), [
    ["en", "LANGUAGES"], ["ja", "LANGUAGES"], ["de", "SUPPORTED_LANGUAGES"],
  ]);
});

it("validates the real dictionaries and both language registries", () => {
  const { failures } = checkRepository();
  assert.deepEqual(failures, []);
});
