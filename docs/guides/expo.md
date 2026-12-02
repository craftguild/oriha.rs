# Expo Oriha

Expo module wrapper for the Oriha Rust document engine.

The public JS API accepts typed rendering options.
All supported rendering, syntax themes and installed fonts are available to every caller.
Applications own their commercial policy and any optional watermark content.

```ts
import {
  AppearanceStyle,
  ColorScheme,
  OrihaPdfOrientation,
  OrihaPdfPaperSize,
  SyntaxTheme,
  TableBorderStyle,
  prepareMarkdownLayout,
  renderPreparedMarkdown,
} from "@craftguild/expo-oriha";

const layout = await prepareMarkdownLayout({
  markdown,
  renderingOptions: {
    colorScheme: ColorScheme.Dark,
    syntaxTheme: SyntaxTheme.TokyoNight,
  },
});
const output = await renderPreparedMarkdown(layout, []);
```

Use `nativeBridgeVersionInfo()` to inspect the bundled Rust bridge version and
build git hash.

Use `resolveRenderSettings()` for localized option catalogs and effective rendering settings.
No subscription information is required or accepted.

For React Native callers, `useOrihaRenderSettings()` wraps the default
settings draft, bridge resolution, localized options, control availability, and
installed-font selection mapping without imposing any UI. Build your own
controls from `settings.availableOptions` and `settings.controls`, then pass
`settings.previewInput` to `OrihaPreview`.

```tsx
const settings = useOrihaRenderSettings({ locale });

<OrihaPreview
  markdown={markdown}
  input={settings.previewInput}
/>;
```

Rendering appearance lives under `renderingOptions`. The same options are used
by preview rendering and by PDF export from a preview ref. PDF export-specific
settings such as paper size, orientation, margin, and watermark stay on the PDF
export options.

```tsx
<OrihaPreview
  markdown={markdown}
  input={{
    renderingOptions: {
      colorScheme: ColorScheme.Dark,
      appearanceStyle: AppearanceStyle.Rich,
      syntaxTheme: SyntaxTheme.TokyoNight,
      tableBorderStyle: TableBorderStyle.Inner,
      roundedCorners: true,
      shadows: true,
      fullTableData: false,
      blockBorders: false,
    },
  }}
/>
```

`fullTableData` is intended for export-friendly table rendering. It keeps table
width constrained to the document width and wraps cell text instead of relying
on horizontal scrolling.

```tsx
await previewRef.current?.exportPdf({
  paperSize: OrihaPdfPaperSize.A4,
  orientation: OrihaPdfOrientation.Portrait,
  margin: "12mm",
  renderingOptions: {
    fullTableData: true,
    shadows: true,
  },
});
```

### Explicit PDF watermarks

Oriha has no built-in branding, default QR payload, subscription state or automatic watermark.
The caller supplies `WatermarkOptions` through the preview handle's PDF export options:

```ts
import type { WatermarkOptions } from "@craftguild/expo-oriha";

const watermark: WatermarkOptions = {
  text: "Generated with Reader",
  opacity: 0.2,
};
await previewRef.current?.exportPdf({ watermark });
```

`text` is required; use an empty string for image-only output.
`imageSrc` is optional and accepts an image URI, including a data URI.
For a QR watermark, generate the QR image in the application and pass its SVG or PNG data URI as `imageSrc`; Oriha does not turn a URL into a QR code.
`opacity` is optional, with a supported range from 0 to 1.

```ts
const watermark: WatermarkOptions = {
  text: "Reader copy",
  imageSrc: `data:image/svg+xml,${encodeURIComponent(qrSvg)}`,
  opacity: 0.2,
};
await previewRef.current?.exportPdf({ watermark });
await previewRef.current?.exportPdf({ watermark: false });
```

Here `qrSvg` is the application's already-generated SVG string.
Omitting the PDF option inherits only an explicitly supplied base input watermark; without one there is no watermark.
Passing an object replaces the whole watermark, while `false` clears it regardless of any app entitlement.
The same content object can be passed as the top-level `watermark` field of `prepareMarkdownLayout` input or the native `RenderInput.watermark` field.
The CLI accepts explicit `--watermark-text`, `--watermark-image` and `--watermark-opacity` arguments.

### Local watermark images

Read a local image into a data URI before passing it to Oriha.
The renderer writes `imageSrc` into HTML and does not read filesystem paths or convert React Native asset handles.
In particular, iOS HTML printing does not support local asset URLs; the [Expo Print documentation](https://docs.expo.dev/versions/latest/sdk/print/) recommends embedded Base64 content.
For a PNG file already accessible to the app, the [Expo FileSystem API](https://docs.expo.dev/versions/latest/sdk/filesystem/#base64) can read its bytes:

```ts
import { File } from "expo-file-system";

const base64 = await new File(localPngUri).base64();
await previewRef.current?.exportPdf({
  watermark: {
    text: "",
    imageSrc: `data:image/png;base64,${base64}`,
    opacity: 0.2,
  },
});
```

`localPngUri` is the app-accessible URI of the PNG file.
Use the actual image MIME type for JPEG, SVG or other supported image content.
For a bundled asset, first resolve it to a readable local URI using the app's asset loader.
A remote URL is not required, and passing a raw path does not make Oriha embed the file.

The former `watermark: true`, partial watermark objects without `text`, `plan`, and native render-input `mode` / `exportOptions` aliases are unsupported in the 0.3.0 contract.
See the [breaking migration guide](rendering-only-0.3.md) for exact field and rebuild requirements.

`OrihaProvider` owns one hidden offscreen measurement WebView shared by
`OrihaPreview` instances, and also installs a root overlay host for package
toasts and caller-provided overlays. `OrihaPreview` prepares the Markdown
layout, measures text internally when measurements are requested, finalizes the
rendered HTML, and displays it in a visible `react-native-webview`.

```tsx
<OrihaProvider>
  <OrihaPreview
    markdown={markdown}
    loadingFallback={<Loading />}
  />
</OrihaProvider>
```

`loadingFallback` is optional; the default is `ActivityIndicator`.

Local font installers are storage APIs only; the package does not provide font
picker UI. Configure an optional registry endpoint on the provider, then build
your own controls from `useOrihaFonts()`.

```tsx
<OrihaProvider
  fontRegistry={{
    baseUrl: "https://example.com/markdown-fonts/",
    storageNamespace: "my-app",
  }}
>
  <App />
</OrihaProvider>
```

```ts
const {
  installedFonts,
  installableFonts,
  refreshFontRegistry,
  installFont,
  uninstallFont,
} = useOrihaFonts();
```

Installed fonts are stored under the package-owned Expo document directory.
Downloaded files are verified with SHA-256 before they are added to the local
installed index. The index stores file paths relative to that package-owned
storage root, and runtime APIs rebuild absolute file URIs from the current Expo
document directory. If an installed-index entry exists but one of its font files
is missing, the entry is pruned and treated as not installed. `installFont(fontId,
{ onProgress })` reports per-file download/write progress so callers can decide
how much detail to display. To render with an installed font, pass
`HeadingFont.Custom`, `BodyFont.Custom`, or `CodeFont.Custom` with the installed
font's `fontFamilySpec`.

Code-block copy actions show a top toast through the provider instead of
mutating the copy button label. Apps can also use `useOrihaOverlay()`
to present custom overlay content from the provider host.

```tsx
import {
  OrihaToastPosition,
  OrihaToastVariant,
  useOrihaOverlay,
} from "@craftguild/expo-oriha";

const { showToast } = useOrihaOverlay();

showToast("Saved", {
  position: OrihaToastPosition.Top,
  variant: OrihaToastVariant.Success,
});
```

Toast variants are `Neutral` (the default when `variant` is omitted), `Info`,
`Note`, `Success`, `Warn`, and `Err`. `Warning` and `Error` are aliases for
`Warn` and `Err`.


## Building and release preparation

The root `make build-expo` builds actual JavaScript/declarations and native
payloads, composes their SBOMs and inspects a local tarball. See
[development](development.md) for native target requirements. Optional macOS
Swift builds are separate from the Expo npm payload.

[Release preparation](releases.md) owns versions and notes through the pinned
standards tool. It is separate from artifact building and npm publication.

Heroicons and typed bridge catalogs follow their canonical generators and
ownership manifests. UniFFI Swift/Kotlin outputs retain the original Rust type
and function namespaces. Never edit generated output to conceal an ABI change.
