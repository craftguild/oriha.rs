# Changelog

## 0.4.0

Remove the watermark API, CLI flags, HTML/CSS generation and generated native/TypeScript types.
Removed render/PDF fields are rejected instead of ignored.
Prepared record versions change; re-prepare from Markdown and rebuild native apps with the matching 0.4.0 package.
See the [migration guide](https://github.com/craftguild/oriha.rs/blob/main/docs/guides/watermark-removal-0.4.md).

## 0.3.0

This release removes `Plan`, plan-based limits, implicit application watermarks and public telemetry delivery APIs/services.
Render input no longer accepts the `mode` / `exportOptions` compatibility aliases; unknown removed fields are rejected rather than ignored.
PDF watermark content must be explicit (`text`, optional `imageSrc` / `opacity`); the former `true` switch and partial objects without text are unsupported.
`RenderStats` uses schema 2 without locked-feature counts, and native prepared record versions change.
Update the caller and rebuild its native binary using the [migration guide](https://github.com/craftguild/oriha.rs/blob/main/docs/guides/rendering-only-0.3.md).

## 0.1.0

Initial source release of the Expo module, Rust rendering core and typed native
bridges. Release notes are available on the
[v0.1.0 GitHub Release](https://github.com/craftguild/oriha.rs/releases/tag/v0.1.0).

Build and integration instructions are in the [package README](README.md).
