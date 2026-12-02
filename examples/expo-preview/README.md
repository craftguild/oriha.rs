# oriha.rs Preview

Minimal Expo showcase for
`@craftguild/expo-oriha`.

The app intentionally keeps the React Native side small. The important pieces
are:

- `OrihaProvider` wrapping the preview surface
- `OrihaPreview` rendering a Markdown string
- a typed `BridgeRenderInput` built from package enums/catalog options
- `resolveRenderSettings` supplying localized rendering options
- `useOrihaFonts` refreshing, installing, uninstalling, and selecting
  local fonts
- a compact progress-gauge button used by the font installer
- `nativeBridgeVersionInfo` showing the bundled Rust bridge version
- `onRendered` / `onRenderError` callbacks for render state

## Quick start

The example depends on the local `packages/expo-oriha` package. From the
repository root, build that package and run the iOS example:

```bash
cd packages/expo-oriha
npm ci --ignore-scripts
node scripts/generate-heroicons.mjs
node scripts/generate-bridge-types.mjs
node scripts/generate-uniffi-bindings.mjs
npx --no-install tsdown
node scripts/build-rust-ios.mjs
cd ../../examples/expo-preview
npm ci --ignore-scripts
npm run ios
```

For Android, use `build-rust-android.mjs` and `npm run android` in place of the
iOS commands. Native builds require Rust and the platform SDK; see the
[package README](../../packages/expo-oriha/README.md) for build details. No npm
publication or registry login is needed to use this local dependency.

Because the package contains a native Expo module, use a development build or a
simulator/device build for runtime verification. Expo Go does not include this
native module.

## Optional network services

Copy [.env.example](.env.example) to `.env.local` in this app directory. Leave
values empty to render without sample-service connections.

- Set `EXPO_PUBLIC_FONT_REGISTRY_URL` to your registry index URL to refresh and
  install font packs. Without it, ordinary rendering and local fonts still work.

[Expo environment variables](https://docs.expo.dev/guides/environment-variables/)
use static `process.env.EXPO_PUBLIC_*` references and are embedded in the client
bundle. Use only public registry URLs.
Reload the app after changing values. There are no default service URLs.

## Files To Read

- `components/showcase/OrihaShowcase.tsx` contains the sample app: settings on top, rendered
  Markdown below.
- `index.js` registers the sample app with Expo.
- `lib/sample-markdown.ts` and `lib/field-notes-markdown.ts` contain sample
  Markdown documents.


## System requirements

Use an Expo development build containing the Oriha native module, rather than
Expo Go. Analytics is optional and sends render statistics without document text.

## Build requirements

Use the committed Node lockfiles plus Rust and the applicable Xcode/Android SDK.
The [development guide](../../docs/guides/development.md) lists native targets.

## Known limitations

Device execution is separate from typechecks and package builds. This app is a
local showcase and is not published as an npm package.

## Community

Report ordinary issues in [Oriha](https://github.com/craftguild/oriha.rs/issues).

## License

First-party example code is [MIT](../../LICENSE-MIT) OR
[Apache-2.0](../../LICENSE-APACHE); retained third-party terms still apply.
