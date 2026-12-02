import assert from "node:assert/strict";
import { spawn, type ChildProcess } from "node:child_process";
import { createHash } from "node:crypto";
import { once } from "node:events";
import { cpSync, mkdtempSync, readFileSync, realpathSync, rmSync } from "node:fs";
import { tmpdir } from "node:os";
import { createRequire } from "node:module";
import { join, resolve } from "node:path";
import { after, before, test } from "node:test";
import type { FontRegistryManifest } from "../src/registry-types.ts";

const root = resolve(process.env.FONT_REGISTRY_TEST_PACKAGE ?? "packages/font-registry");
const output = join(root, "dist");
const config = JSON.parse(readFileSync(join(root, "registry.config.json"), "utf8"));
const expected = readFileSync(join(output, "generated/index.json"));
const manifest: FontRegistryManifest = JSON.parse(expected.toString());
const provenance = JSON.parse(readFileSync(join(output, "generated/provenance.json"), "utf8"));
let deployment: string;
let child: ChildProcess;
let diagnostics = "";
let base: string;
const hash = (bytes: Uint8Array) => createHash("sha256").update(bytes).digest("hex");

before(async () => {
  deployment = realpathSync(mkdtempSync(join(tmpdir(), "oriha-registry-node-")));
  cpSync(output, deployment, { recursive: true });
  const permissions = ["--permission", `--allow-fs-read=${deployment}`];
  if (process.allowedNodeEnvironmentFlags.has("--allow-net")) permissions.push("--allow-net");
  child = spawn(process.execPath, [...permissions, join(deployment, "server/entry.mjs")], {
    cwd: deployment,
    env: {
      NODE_ENV: "production", TZ: "UTC", NO_COLOR: "1",
      HOST: "127.0.0.1", PORT: "0", FONT_REGISTRY_ROOT: join(deployment, "generated"),
    },
    stdio: ["ignore", "pipe", "pipe"],
  });
  await new Promise<void>((ready, reject) => {
    const timer = setTimeout(() => reject(new Error(`Node startup timed out: ${diagnostics}`)), 15000);
    const observe = (bytes: Buffer) => {
      diagnostics = (diagnostics + bytes).slice(-128000);
      const address = diagnostics.match(/http:\/\/127\.0\.0\.1:\d+/)?.[0];
      if (address) { base = address; clearTimeout(timer); ready(); }
    };
    child.stdout!.on("data", observe);
    child.stderr!.on("data", observe);
    child.once("error", (error) => { clearTimeout(timer); reject(error); });
    child.once("exit", () => { clearTimeout(timer); reject(new Error(`Node exited: ${diagnostics}`)); });
  });
});

after(async () => {
  if (child && child.exitCode === null && child.signalCode === null) {
    const exited = once(child, "exit");
    child.kill("SIGTERM");
    const timer = setTimeout(() => child.kill("SIGKILL"), 2000);
    await exited;
    clearTimeout(timer);
  }
  if (deployment) rmSync(deployment, { recursive: true, force: true });
});

const get = (path: string, headers?: Record<string, string>) => fetch(new URL(path, base), {
  headers, signal: AbortSignal.timeout(10000),
});

test("the copied Node deployment serves the complete registry without checkout access", async () => {
  const response = await get("/index.json", {
    "user-agent": "oriha-registry-acceptance", "x-forwarded-for": "192.0.2.9",
  });
  assert.equal(response.status, 200);
  assert.equal(response.headers.get("access-control-allow-origin"), "*");
  assert.equal(response.headers.get("cache-control"), "public, max-age=300, stale-while-revalidate=86400");
  assert.deepEqual(Buffer.from(await response.arrayBuffer()), expected);
  const page = await get("/");
  assert.equal(page.status, 200);
  const html = await page.text();
  for (const font of manifest.fonts) {
    assert.ok(html.includes(font.label), font.label);
    const configured = config.fonts.find((entry: { id: string }) => entry.id === font.id);
    assert.deepEqual(font.fontFamilySpec.fallbacks, [configured.genericFamily]);
    for (const file of font.files) {
      const bytes = readFileSync(join(deployment, "generated", file.url));
      assert.equal(bytes.length, file.size);
      assert.equal(hash(bytes), file.sha256);
    }
  }
  const logs = diagnostics.split("\n").filter(line => line.startsWith("{"))
    .map(line => JSON.parse(line));
  const entry = logs.find(log => log.userAgent === "oriha-registry-acceptance");
  assert.equal(entry?.status, 200);
  assert.equal(entry?.path, "/index.json");
  assert.ok(!JSON.stringify(logs).includes("192.0.2.9"), "Application logs must not record caller IPs");
});

test("each family serves the exact licensed font bytes with public font headers", async () => {
  for (const family of manifest.fonts) {
    const file = family.files[0];
    const response = await get(`/${file.url}`);
    assert.equal(response.status, 200);
    assert.equal(response.headers.get("content-type"), "font/woff2");
    assert.equal(response.headers.get("access-control-allow-origin"), "*");
    assert.equal(response.headers.get("cache-control"), "public, max-age=31536000, immutable");
    assert.equal(hash(new Uint8Array(await response.arrayBuffer())), file.sha256);
    const license = provenance.fonts.find((entry: { id: string }) => entry.id === family.id).license;
    const text = await get(`/${license.url}`);
    assert.equal(text.status, 200);
    assert.equal(hash(new Uint8Array(await text.arrayBuffer())), license.sha256);
  }
});

test("unknown fonts and invalid paths cannot disclose other deployment files", async () => {
  assert.equal((await get("/fonts/missing.woff2")).status, 404);
  const traversal = await get("/fonts/%2e%2e%2findex.json");
  assert.ok([400, 404].includes(traversal.status));
  assert.equal((await get("/missing")).status, 404);
});

test("CJK reading families and regional monospace fonts contain the promised characters", () => {
  const require = createRequire(import.meta.url);
  const { create } = require("fontkit") as {
    create(bytes: Buffer): { characterSet: number[]; glyphForCodePoint(code: number): { advanceWidth: number } };
  };
  const regions = [
    ["jp", "j", "日本語の文章を読む"],
    ["sc", "sc", "简体中文阅读文字"],
    ["tc", "tc", "繁體中文閱讀文字"],
    ["kr", "k", "한국어 문장을 읽습니다"],
  ];
  const latin = "Read Français Español";
  const faces = new Map<string, ReturnType<typeof create>>();
  function face(file: { url: string; sha256: string }) {
    if (!faces.has(file.sha256)) faces.set(file.sha256, create(readFileSync(join(output, "generated", file.url))));
    return faces.get(file.sha256)!;
  }
  function contains(range: string | null | undefined, code: number) {
    return !range || range.split(",").some(part => {
      const [start, end = start] = part.trim().replace(/^U\+/, "").split("-").map(value => parseInt(value, 16));
      return code >= start && code <= end;
    });
  }
  for (const [notoRegion, sarasaRegion, sample] of regions) {
    for (const id of [`noto-sans-${notoRegion}`, `noto-serif-${notoRegion}`, `sarasa-mono-${sarasaRegion}`]) {
      const font = manifest.fonts.find(font => font.id === id);
      assert.ok(font, id);
      const files = font.files.filter(file => file.weight === "400" && file.style === "normal");
      for (const character of [...new Set(sample + latin)].filter(character => character !== " ")) {
        const code = character.codePointAt(0)!;
        const candidates = files.filter(file => contains(file.unicodeRange, code));
        assert.ok(candidates.some(file => face(file).characterSet.includes(code)), `${id}: ${character}`);
      }
      if (id.startsWith("sarasa-mono-")) {
        const parsed = face(files[0]);
        assert.equal(parsed.glyphForCodePoint(105).advanceWidth, parsed.glyphForCodePoint(87).advanceWidth);
        assert.equal(parsed.glyphForCodePoint(sample.codePointAt(0)!).advanceWidth, parsed.glyphForCodePoint(105).advanceWidth * 2);
      }
    }
  }
});
