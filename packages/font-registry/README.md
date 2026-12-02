<h1 align="center">Font Registry</h1>

A reading-oriented font catalog for explicit local installation in Oriha and markup.
The standalone Astro/Node service serves a human-readable catalog, registry metadata, font files and retained licenses at `https://font-registry.progressiveworks.co`.
It is distributed separately from the Expo npm package.

## Quick start

Use Node.js 24.11 or later and npm, then run these commands in this directory:

```sh
npm ci --ignore-scripts
npm run test:fixtures
```

This writes `.tmp/fixture-dist/index.json` with local fixture bytes.
Fixtures are never accepted as production assets.

## System requirements

Production needs Node.js 24.11 or later and the prepared `dist` directory.
The copied deployment runs without the source checkout or `node_modules`.
Runtime requests need no connection to Google Fonts or GitHub.
No document content is sent to font providers.

## Build requirements

Production asset generation needs network access and the `7z` command for selected members of official Sarasa release archives.
`SEVEN_ZIP` can select an explicit 7-Zip executable.
The locked `wawoff2` dependency converts the selected TTF files to WOFF2.
Existing generated assets can be reused after their configuration, licenses, inventory and hashes are verified.

From the repository root:

```sh
npm ci --prefix packages/font-registry --ignore-scripts
npm run build:registry:server --prefix packages/font-registry
make build-font-registry
make acceptance-font-registry
```

The fixed Craftguild engine seals the actual Node output and its independent SBOM.
The build bundles runtime dependencies, copies verified assets to `dist/generated` and retains licenses and runtime notices.
See [VPS deployment](deployment.md) for pm9 and Cloudflare configuration.

## Usage

- `/` lists the catalog and its font sources.
- `/index.json` serves the catalog with public CORS and a five-minute cache policy.
- `/fonts/...` serves font and license files with public CORS and immutable cache headers.

`registry.config.json` owns the families, styles and explicit generic fallback class.
The [catalog guide](catalog.md) explains the reading and language choices.
Catalog version 2 replaces decorative/display choices with 27 families: 10 sans-serif, 8 serif and 9 monospace families.
Japanese, Simplified Chinese, Traditional Chinese and Korean each have dedicated Noto Sans, Noto Serif and Sarasa Mono variants.
IBM Plex, M PLUS and JetBrains families remain available.

To add a Google Fonts family:

```sh
npm run font:add -- --url https://fonts.google.com/specimen/Source+Serif+4 --kind body --generic-family serif
```

Retain its original license and pin its source before regenerating assets.
Sarasa families use pinned official release URLs, archive SHA-256 values and exact selected TTF members.
`generated/provenance.json` records CSS or archive/conversion evidence, final font hashes and license associations.
`licenses/manifest.json` pins the original upstream license text.

Application logs contain method, path, status, duration, user agent, referer, response length and cache policy.
The application does not log IP addresses or inspect document content.

## Known limitations

- Updating the service does not update an installed app's registry URL; the app must receive a compatible update or a new binary.
- Old Vercel URLs and removed font families have no compatibility path.
- CJK families are large; downloads happen only when the user selects a font.
- Glyph coverage and regional forms differ by family; select the matching JP, SC, TC or KR/K variant.
- This migration does not publish the Expo npm package.

## Community

Report ordinary issues in [Oriha](https://github.com/craftguild/oriha.rs/issues).

## License

First-party code is [MIT](../../LICENSE-MIT) OR [Apache-2.0](../../LICENSE-APACHE).
Each font retains its original OFL-1.1 terms in [licenses/manifest.json](licenses/manifest.json).
