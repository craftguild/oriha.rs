import type {
  FontRegistryConfig as EngineRegistryConfig,
  FontRegistryConfigFont as EngineRegistryFont,
  FontRegistryManifest as EngineRegistryManifest,
} from "../../expo-oriha/src/fonts/fontRegistryTypes.js";
export type {
  FontRegistryFont,
  FontRegistryFontFamilySpec,
  FontRegistryFontFile,
  FontRegistryFontKind,
  FontRegistrySourcePolicy,
} from "../../expo-oriha/src/fonts/fontRegistryTypes.js";


export type SarasaReleaseSource = {
  provider: "sarasa-release";
  specimenUrl: string;
  version: string;
  licenseRevision: string;
  archive: { url: string; sha256: string };
  files: { member: string; weight: string; style: string }[];
};
export type FontRegistryConfigFont = Omit<EngineRegistryFont, "source"> & {
  genericFamily: "sans-serif" | "serif" | "monospace";
  source: (EngineRegistryFont["source"] & { provider?: "google-fonts-css2" }) | SarasaReleaseSource;
};
type RegistrySource = Omit<EngineRegistryConfig["source"], "provider"> & {
  provider: "curated-font-registry";
};
export type FontRegistryConfig = Omit<EngineRegistryConfig, "fonts" | "source"> & {
  source: RegistrySource;
  fonts: FontRegistryConfigFont[];
};
export type FontRegistryManifest = Omit<EngineRegistryManifest, "source"> & {
  source: Omit<EngineRegistryManifest["source"], "provider"> & { provider: "curated-font-registry" };
};
