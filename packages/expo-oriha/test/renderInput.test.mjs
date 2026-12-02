import assert from "node:assert/strict";
import { execFileSync } from "node:child_process";
import { mkdtempSync, rmSync } from "node:fs";
import { createRequire } from "node:module";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { fileURLToPath } from "node:url";
import test, { after } from "node:test";

// Compile the actual pure TypeScript adapter with the project's existing compiler.
const packageRoot = fileURLToPath(new URL("../", import.meta.url));
const output = mkdtempSync(join(tmpdir(), "oriha-render-input-test-"));
after(() => rmSync(output, { recursive: true, force: true }));
execFileSync(process.execPath, [join(packageRoot, "node_modules/typescript/bin/tsc"),
  "src/bridge/renderInput.ts", "--module", "commonjs", "--target", "ES2020",
  "--strict", "--skipLibCheck", "--outDir", output], { cwd: packageRoot, stdio: "pipe" });
const { normalizeBridgeRenderInput } = createRequire(import.meta.url)(join(output, "src/bridge/renderInput.js"));

test("render drafts reject removed plan and legacy option containers", () => {
  for (const removed of [{ plan: "free" }, { plan: "premium" }, { mode: "styledHtml" },
    { exportOptions: { watermark: { text: "old" } } }, { renderingOptions: { plan: "premium" } }]) {
    assert.throws(() => normalizeBridgeRenderInput({ markdown: "# Current", ...removed }), /Unsupported render input field/);
  }
});

test("current defaults and explicit rendering options remain available", () => {
  const input = normalizeBridgeRenderInput({ markdown: "# Current", renderMode: "semanticHtml",
    renderingOptions: { syntaxTheme: "tokyo-night", bodyFont: "custom", customBodyFont: { family: "Reader Font", fallbacks: ["serif"] } },
    watermark: { text: "Reader copy", opacity: 0.2 }, print: { pageSize: "A4" } });
  assert.equal(input.renderMode, "semanticHtml");
  assert.equal(input.renderingOptions.syntaxTheme, "tokyo-night");
  assert.equal(input.renderingOptions.customBodyFont.family, "Reader Font");
  assert.deepEqual(input.watermark, { text: "Reader copy", opacity: 0.2 });
  assert.equal(normalizeBridgeRenderInput({markdown: "# Current"}).watermark, undefined);
});
