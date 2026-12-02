// Prepare only the selected TTF members of a hash-pinned official release.
import { execFileSync } from "node:child_process";
import { createHash } from "node:crypto";
import { mkdir, readFile, writeFile } from "node:fs/promises";
import { createRequire } from "node:module";
import path from "node:path";
import { pathToFileURL } from "node:url";
import type { SarasaReleaseSource } from "../src/registry-types.js";

const require = createRequire(import.meta.url);
const { compress } = require("wawoff2") as { compress(bytes: Uint8Array): Promise<Uint8Array> };
const converterVersion: string = require("wawoff2/package.json").version;
const digest = (bytes: Uint8Array) => createHash("sha256").update(bytes).digest("hex");

export async function prepareSarasa(root: string, source: SarasaReleaseSource) {
  if (!/^https:\/\/github\.com\/be5invis\/Sarasa-Gothic\/releases\/download\/v[0-9.]+\/SarasaMono[A-Za-z]+-TTF-[0-9.]+\.7z$/.test(source.archive.url) ||
      !/^[a-f0-9]{64}$/.test(source.archive.sha256)) {
    throw new Error("Sarasa assets require a pinned official release archive and SHA-256");
  }
  const cache = path.join(root, ".tmp/sarasa");
  await mkdir(cache, { recursive: true });
  const archive = path.join(cache, path.basename(new URL(source.archive.url).pathname));
  let bytes: Buffer;
  try { bytes = await readFile(archive); } catch { bytes = Buffer.alloc(0); }
  if (digest(bytes) !== source.archive.sha256) {
    const response = await fetch(source.archive.url, { signal: AbortSignal.timeout(120000) });
    if (!response.ok) throw new Error(`Sarasa release download failed: ${response.status}`);
    bytes = Buffer.from(await response.arrayBuffer());
    if (digest(bytes) !== source.archive.sha256) throw new Error("Sarasa archive hash mismatch");
    await writeFile(archive, bytes);
  }
  const files = [];
  const faces = [];
  const sources = [];
  for (const file of source.files) {
    if (!/^SarasaMono[A-Za-z]+-(?:Regular|Bold|Italic|BoldItalic)\.ttf$/.test(file.member)) {
      throw new Error("Invalid Sarasa release member");
    }
    const original = execFileSync(process.env.SEVEN_ZIP ?? "7z", ["e", "-so", archive, file.member], {
      maxBuffer: 64 * 1024 * 1024, stdio: ["ignore", "pipe", "pipe"],
    });
    const output = path.join(cache, file.member.replace(/\.ttf$/, ".woff2"));
    const recipe = `${source.archive.sha256}:${digest(original)}:${converterVersion}`;
    let converted = Buffer.alloc(0);
    try {
      const saved = JSON.parse(await readFile(output + ".json", "utf8"));
      const cached = await readFile(output);
      if (saved.recipe === recipe && saved.sha256 === digest(cached)) converted = cached;
    } catch { /* A missing or invalid cache is rebuilt from the verified archive. */ }
    if (!converted.length) converted = Buffer.from(await compress(original));
    if (converted.subarray(0, 4).toString() !== "wOF2") throw new Error("Invalid converted WOFF2 font");
    await writeFile(output, converted);
    await writeFile(output + ".json", JSON.stringify({ recipe, sha256: digest(converted) }) + "\n");
    const publicSource = `${source.archive.url}#${file.member}`;
    sources.push(publicSource);
    faces.push({ url: pathToFileURL(output).href, weight: file.weight, style: file.style, unicodeRange: null });
    files.push({ member: file.member, ttfSha256: digest(original), woff2Sha256: digest(converted) });
    console.log(`Prepared Sarasa ${file.member}: ${converted.length} WOFF2 bytes`);
  }
  return {
    faces, sources,
    evidence: {
      provider: "sarasa-release", version: source.version,
      archive: source.archive,
      conversion: { tool: "wawoff2", version: converterVersion },
      files,
    },
  };
}
