<h1 align="center">oriha.rs meets Expo</h1>

`@craftguild/expo-oriha` embeds the Oriha Rust Markdown engine in Expo applications. It provides a measured preview WebView, typed renderer settings, PDF export and optional local font installation.

The upcoming 0.3.0 contract removes subscription policy, automatic application branding and telemetry delivery. It is a breaking source update; see the [migration guide](https://github.com/craftguild/oriha.rs/blob/main/docs/guides/rendering-only-0.3.md) before upgrading. Publication is separate from this source preparation.

## Quick start

Build this source package with `make build-expo` from the repository root, then use it from an Expo development build. The local [showcase](https://github.com/craftguild/oriha.rs/tree/main/examples/expo-preview) demonstrates the integration.

```tsx
import { OrihaPreview, OrihaProvider } from "@craftguild/expo-oriha";

export function Document() {
  return (
    <OrihaProvider>
      <OrihaPreview markdown={"# Hello\n\nRendered by Oriha."} />
    </OrihaProvider>
  );
}
```

## System requirements

Use an iOS/Android app build containing the native Expo module; Expo Go cannot load it. Install the peer dependencies declared in `package.json`, including React, React Native, Expo, WebView, SVG and the required Expo file/print/share modules. Peer ranges do not promise that every upstream version is compatible; the showcase locks the development versions.

## Build requirements

Source packaging uses Node 24+, Rust/Cargo, Python 3, full Xcode, Android NDK and cargo-ndk. Install the committed lockfile with `npm ci --ignore-scripts` first. The root [development guide](https://github.com/craftguild/oriha.rs/blob/main/docs/guides/development.md) lists platform targets and repository checks.

`npm run build` generates bindings, builds JavaScript/declarations and the native payload, composes SBOMs and inspects a local npm tarball. It does not increment versions, commit, tag or publish. Optional macOS Swift output uses `node scripts/build-rust-macos.mjs` separately.

## Public API

`prepareMarkdownLayout` and `renderPreparedMarkdown` expose the two-step typed pipeline. `resolveRenderSettings` provides localized controls and complete option catalogs. `nativeBridgeVersionInfo` reports the embedded bridge version and build identity. All supported rendering, themes and fonts are available without a plan argument.

PDF export accepts `watermark?: false | WatermarkOptions`. The content object has required `text`, optional `imageSrc` and optional `opacity`; image-only output uses an empty text string. No implicit watermark or QR content is supplied. See the [API guide](https://github.com/craftguild/oriha.rs/blob/main/docs/guides/expo.md) for explicit content and removal examples.

`useOrihaFonts` installs/removes optional local fonts, and `useOrihaOverlay` provides caller overlays and toasts. Downloaded fonts are checked against registry SHA-256 values. Rendering uses local font files and never sends document content to a font provider.

Applications own purchase/entitlement rules, effective paid appearance, explicit branding and opt-in telemetry delivery. Technical `RenderStats` remains part of render output; no analytics reporter or network outbox is included.

## Known limitations

Math and diagrams implement tested subsets. Native device execution must be tested separately from package builds. API/ABI changes require matching regenerated bindings and rebuilt native app binaries. The included `sbom/bom.cdx.json` describes bundled bytes and selected native runtime graphs; external app peers and system SDKs are outside that graph.

## Community

Report ordinary bugs in [Oriha issues](https://github.com/craftguild/oriha.rs/issues). The repository documentation explains source contributions and release preparation.

## License

First-party code is [MIT](LICENSE-MIT) OR [Apache-2.0](LICENSE-APACHE). See [third-party notices](THIRD_PARTY_NOTICES.md) and `licenses/` for retained font, data, icon, helper and native dependency license text.
