# Watermark removal in 0.4.0

Oriha 0.4.0 removes watermark rendering entirely from the Rust core, native bridge, CLI and Expo package.
Markdown images, diagrams, print CSS and PDF export remain available.
There is no replacement watermark hook or compatibility alias.

## Update callers

Remove `WatermarkOptions`, render input/render-options `watermark`, and `OrihaPdfExportOptions.watermark` from callers.
PDF export accepts `paperSize`, `orientation`, `margin` and `renderingOptions` only.
The former `false` value is also unsupported; omit the removed field.
Old JSON render fields and JavaScript PDF options are rejected as unknown input.
The CLI no longer accepts `--watermark-text`, `--watermark-image` or `--watermark-opacity`.
Theme watermark variables and HTML nodes are removed.

## Rebuild native applications

Use the matching JavaScript/types and generated Swift/Kotlin bindings with the 0.4.0 native binary.
A JavaScript-only Expo OTA cannot replace the native module.
Discard previous prepared records and prepare again from Markdown.

| Record | Core version | Native bridge version |
| --- | ---: | ---: |
| PreparedMarkdownLayout | 4 | 4 |
| PreparedMarkdownPatch | 2 | 3 |
| PreparedHtmlExport | 3 | 4 |

Native bridge entry points reject previous prepared versions.
Technical `RenderStats` stays at schema 2; parser, source mapping and renderer feature availability retain their contracts.
The [0.3.0 migration guide](rendering-only-0.3.md) describes the historical contract of that release, including its now-removed watermark API.
