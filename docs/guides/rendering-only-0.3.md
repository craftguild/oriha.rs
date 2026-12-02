# Rendering-only 0.3.0 migration

The next Oriha 0.3.0 release deliberately breaks the previous rendering-policy API.
This guide describes the implemented source contract; it does not mean that 0.3.0 has been published.
Workspace version metadata stays at the previous version until the release engine prepares the actual release.

## Ownership

Oriha renders all supported Markdown, diagrams and math, exposes every supported theme/font option, and returns technical diagnostics and counts.
The embedding application owns its entitlements, effective customization, purchase UI, watermark content and telemetry delivery.
No plan identity is accepted or interpreted by the renderer.

## Removed interfaces

| Previous interface | Current contract |
| --- | --- |
| `Plan`, `plan` in native render/settings input and hook types | Removed; pass only effective rendering settings |
| Plan controls/catalog, `RemovePdfWatermark`, `PrioritySupport` | Removed |
| Native render draft's `mode` alias | Use `renderMode`; the separate settings resolver still uses its declared `mode` field |
| Native render draft's `exportOptions` container and Expo `ExportOptions` type | Use top-level `print`, `watermark`, `sourceAttributes`, `tableOfContents` |
| `watermark: true` and partial watermark objects without `text` | Pass a complete explicit content object, or `false` on PDF export |
| Default branding/QR helper, `MARKUP_WATERMARK_URL`, CLI `--watermark` switch | Removed; supply explicit text/image/opacity |
| Usage analytics reporters, outbox/transport APIs, stats collector/schema/viewer crates | Removed from public Oriha; delivery belongs to the application |
| `RenderStats.lockedFeaturesByKind` | Removed; technical stats use schema 2 |
| Prepared records' `policyDiagnostics` and `policyStats` | Removed; preparation diagnostics use `diagnostics` |

The JS render adapter rejects unknown draft fields rather than dropping them or mapping old keys.
Native JSON render/settings/prepared inputs reject removed fields and return error diagnostics.
The typed TypeScript/Swift/Kotlin APIs do not declare the removed members.
There is no old-plan-to-new-plan conversion or behavior-preserving legacy rendering route.

## Watermark content

```ts
import type { WatermarkOptions } from "@craftguild/expo-oriha";

const watermark: WatermarkOptions = {
  text: "Reader copy",
  imageSrc: `data:image/svg+xml,${encodeURIComponent(qrSvg)}`,
  opacity: 0.2,
};
await previewRef.current?.exportPdf({ watermark });
```

The app generates `qrSvg`; Oriha accepts its image URI and does not generate the QR payload.
For text-only output, omit `imageSrc`; for image-only output, pass `text: ""`.
Omitted PDF watermark options inherit only a caller-supplied base input watermark.
An explicit object replaces the entire watermark; `false` clears it without consulting a plan.
See the [Expo guide](expo.md#explicit-pdf-watermarks) for the equivalent native render input and CLI options.

Local images must be read by the app and embedded as data URIs for portable PDF output; see the [local image example](expo.md#local-watermark-images).

## Schema and native rebuild

| Native bridge record | Previous version | Current version |
| --- | ---: | ---: |
| `PreparedMarkdownLayout` | 2 | 3 |
| `PreparedMarkdownPatch` | 1 | 2 |
| `PreparedHtmlExport` | 2 | 3 |
| `RenderStats` | 1 | 2 |

Discard old prepared records and re-prepare from Markdown; old policy fields and previous prepared versions are rejected.
Regenerate TypeScript, Swift and Kotlin bindings from the same source and pair them with that source's native binaries.
Rebuild and redistribute the native application; an Expo JavaScript-only OTA cannot replace the native module.
Select the released 0.3.0 package and matching native artifacts once available, then repeat app type checks and native integration checks.

Ordinary Markdown syntax, source mapping and supported rendering subsets keep their existing contracts.
Published release notes describe their original versions and are retained as history.
