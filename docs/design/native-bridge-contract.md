# Typed native bridge contract

Expose records, enums, options and lists as native language types at renderer/FFI
boundaries. Use JSON only for an explicitly required stable persistence,
transport or external JSON contract. Testing or compatibility alone does not
justify duplicate typed/JSON interfaces for the same operation.

- Use UniFFI `Record` / `Enum` for representable inputs and outputs.
- Pass prepared values, snapshots, patches and exports as typed records, including
  values spanning renderer internal state.
- Export HTML returns only artifact-processing output. It does not return preview
  source maps or patch snapshots.
- Document and test why a new JSON interface needs a JSON protocol instead of
  native types.

[Distribution design](distribution.md#stable-native-interface) records the Rust
namespace requirements that preserve the generated UniFFI ABI.

## Rendering ownership

The bridge accepts no subscription identity or entitlement. Every supported renderer and every catalog option is available. Applications resolve their own effective appearance before calling Oriha and supply any watermark explicitly. Preview and print output have no implicit application branding.

`RenderStats` schema 2 contains technical counts and diagnostics only. Network telemetry, persisted queues and collection services belong to the embedding application, outside the Oriha distribution. Prepared layout, patch and HTML export contracts carry preparation diagnostics, without commercial policy state. Their bridge versions are 3, 2 and 3 respectively; regenerate native bindings and rebuild native applications when changing these records.
