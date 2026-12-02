#!/usr/bin/env node
// Run the registry's TypeScript acceptance against the prepared Node deployment.
import { execFileSync } from "node:child_process";
import { resolve } from "node:path";

const args = process.argv.slice(2);
if (args.length && (args.length !== 2 || args[0] !== "--package")) {
  throw new Error("Use [--package DIRECTORY]");
}
execFileSync(process.execPath, [
  "--experimental-strip-types", "--test", "packages/font-registry/test/runtime.test.ts",
], {
  stdio: "inherit",
  env: { ...process.env, FONT_REGISTRY_TEST_PACKAGE: resolve(args[1] ?? "packages/font-registry") },
});
