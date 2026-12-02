# JSON contract versioning

The `oriha-core` JSON entry points (`render_json`,
`prepare_markdown_layout_json`, `render_prepared_markdown_json`) are stable
contracts shared by Wasm and external JSON callers. Prefer the
[typed native contract](native-bridge-contract.md) at native FFI boundaries. Add a
JSON interface only when persistence, transport or an external protocol needs it.

`crates/core/tests/json_contract.rs` fixes response shapes with insta snapshots.
Review intentional differences as contract changes; repair accidental changes in
the implementation. Never silently update snapshots. `RenderInput::default()`
also defines omitted-field semantics, fixed by `render_input_defaults`.

Removing/renaming fields, changing types or changing existing meanings is breaking.
Increment the affected schema/version and use a `BREAKING CHANGE:` commit footer, including for `PREPARED_MARKDOWN_LAYOUT_VERSION` and `render_stats_schema_version()`.
Version 0.3.0 deliberately removes the former plan/policy contract without adapters or aliases; see the [migration guide](../guides/rendering-only-0.3.md).

Native render/settings/prepared records, rendering options and watermark records reject unknown fields.
The core render input, render options and watermark input also reject unknown fields.
This prevents a removed field from being silently ignored as if the caller had supplied a supported current input.
Ordinary supported defaults remain valid; adding a new field does not mean an older input consumer will accept it.
Response consumers should inspect schema versions and diagnostics instead of assuming a previous record layout.

Snapshots redact `assets[].content` as `[asset content]`. They fix counts, kinds,
MIME types, IDs and other metadata, rather than font or SVG payload bytes.
