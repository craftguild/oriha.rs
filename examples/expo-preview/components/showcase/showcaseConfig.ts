// Sample-only network settings. Expo inlines these static property references.
import type { OrihaFontRegistryConfig } from '@craftguild/expo-oriha';

declare const process: {
  env: {
    EXPO_PUBLIC_FONT_REGISTRY_URL?: string;
  };
};

export function resolveFontRegistryConfig(): OrihaFontRegistryConfig | undefined {
  const baseUrl = process.env.EXPO_PUBLIC_FONT_REGISTRY_URL?.trim();
  return baseUrl ? { baseUrl, storageNamespace: 'expo-preview' } : undefined;
}
