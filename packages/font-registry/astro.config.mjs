import { defineConfig } from "astro/config";
import node from "@astrojs/node";
import tailwindcss from "@tailwindcss/vite";
import { bundleEvidence } from "./scripts/bundle-evidence.mjs";

export default defineConfig({
  output: "server",
  compressHTML: true,
  publicDir: "./static",
  // Registry pages serve fonts; they do not transform images or ship host libvips.
  image: { service: { entrypoint: "astro/assets/services/noop" } },
  adapter: node({ mode: "standalone" }),
  vite: {
    ssr: { noExternal: true },
    plugins: [tailwindcss(), bundleEvidence()],
  },
});
