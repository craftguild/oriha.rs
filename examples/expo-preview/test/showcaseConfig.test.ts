import assert from 'node:assert/strict';
import { test } from 'node:test';
import { resolveFontRegistryConfig } from '../components/showcase/showcaseConfig.ts';

test('sample networking requires explicit configuration and has no fallback', (t) => {
  const names = ['EXPO_PUBLIC_FONT_REGISTRY_URL'];
  const previous = names.map((name) => process.env[name]);
  t.after(() => names.forEach((name, i) => {
    if (previous[i] === undefined) delete process.env[name];
    else process.env[name] = previous[i];
  }));
  names.forEach((name) => delete process.env[name]);
  assert.equal(resolveFontRegistryConfig(), undefined);

  process.env.EXPO_PUBLIC_FONT_REGISTRY_URL = '  https://fonts.example.invalid/index.json  ';
  assert.deepEqual(resolveFontRegistryConfig(), {
    baseUrl: 'https://fonts.example.invalid/index.json', storageNamespace: 'expo-preview',
  });
  process.env.EXPO_PUBLIC_FONT_REGISTRY_URL = ' ';
  assert.equal(resolveFontRegistryConfig(), undefined);
});
