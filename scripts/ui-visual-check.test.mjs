import assert from "node:assert/strict";
import { it } from "node:test";
import { fileURLToPath } from "node:url";
import ts from "typescript";
import { decide, loadConfig } from "./review-level.mjs";
import { classifyBounds, parseArgs, sheetLayout } from "./ui-visual-check.mjs";

const locales = ["en", "de", "ru", "ja", "zh-CN"];

it("type-checks the visual fixtures against the frontend IPC contract", () => {
  const filename = fileURLToPath(new URL("./ui-visual-screens.mjs", import.meta.url));
  const program = ts.createProgram([filename], {
    allowJs: true,
    checkJs: true,
    strict: true,
    noEmit: true,
    skipLibCheck: true,
    allowImportingTsExtensions: true,
    module: ts.ModuleKind.ESNext,
    moduleResolution: ts.ModuleResolutionKind.Bundler,
  });
  const screens = program.getSourceFile(filename);
  assert.ok(screens, `Could not load ${filename}`);
  const diagnostics = ts.getPreEmitDiagnostics(program, screens).filter(diagnostic => diagnostic.file === screens);
  assert.equal(diagnostics.length, 0, ts.formatDiagnosticsWithColorAndContext(diagnostics, {
    getCanonicalFileName: filename => filename,
    getCurrentDirectory: () => program.getCurrentDirectory(),
    getNewLine: () => "\n",
  }));
});

it("allows agents to merge screen-only changes and reserves the assertion runner for Maxim", () => {
  const config = loadConfig(fileURLToPath(new URL("../", import.meta.url)));
  assert.equal(decide([{ path: "scripts/ui-visual-screens.mjs", status: "M", lines: 1 }], {}, config).agentMayMerge, true);
  assert.equal(decide([{ path: "scripts/ui-visual-check.mjs", status: "M", lines: 1 }], {}, config).agentMayMerge, false);
});

it("keeps all locales in the default matrix while limiting screenshot output", () => {
  const options = parseArgs([], locales);
  assert.deepEqual(options.locales, locales);
  assert.deepEqual(options.shots, ["en", "de", "ru", "ja"]);
});

it("supports reusing a build and selecting a case matrix and output directory", () => {
  const args = ["--no-build", "--locales", "ja, zh-CN,ja", "--shots", "all", "--out", "my screenshots"];
  assert.deepEqual(parseArgs(args, locales), {
    build: false, locales: ["ja", "zh-CN"], shots: ["ja", "zh-CN"], out: "my screenshots",
  });
  assert.deepEqual(parseArgs(["--shots", "none"], locales).shots, []);
  assert.throws(() => parseArgs(["--locales", "jd"], locales), /unknown locale "jd"/);
  assert.throws(() => parseArgs(["--out", "--no-build"], locales), /--out requires a value/);
  assert.throws(() => parseArgs(["--viewport"], locales), /Unknown option --viewport/);
});

it("reports text escaping either horizontal edge or a vertically clipped control", () => {
  const container = { left: 10, right: 80, top: 10, bottom: 40 };
  assert.deepEqual(classifyBounds({ left: 12, right: 92, top: 14, bottom: 41 }, container, { x: true, y: true }), ["horizontal"]);
  assert.deepEqual(classifyBounds({ left: 8, right: 70, top: 14, bottom: 44 }, container, { x: true, y: true }), ["horizontal", "vertical"]);
  assert.deepEqual(classifyBounds({ left: 10, right: 70, top: 14, bottom: 120 }, container, { x: true, y: true, scrollY: true }), []);
  assert.deepEqual(classifyBounds({ left: 10, right: 70, top: 5, bottom: 24 }, container, { x: true, y: true, scrollY: true }), ["vertical"]);
});

it("fits partial contact sheet rows and preserves the screenshot aspect ratio", () => {
  assert.deepEqual(sheetLayout(1, { width: 980, height: 700 }), {
    columns: 1, tileWidth: 420, tileHeight: 300, gap: 12, label: 23, width: 444, height: 347,
  });
  const wide = sheetLayout(7, { width: 760, height: 560 });
  assert.equal(wide.columns, 3);
  assert.equal(wide.width, 1308);
  assert.equal(wide.height, 1044);
});
