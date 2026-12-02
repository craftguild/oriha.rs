import ExpoOrihaModule from "./ExpoOrihaModule";
import {
  parseBridgePayload,
  stringifyBridgePayload,
  stringifyOptionalBridgePayload,
} from "./json";
import type {
  BridgeResolvedSettings,
  BridgeSettingsInput,
  ExportHtmlOutput,
  HtmlExportOptions,
  PreparedHtmlExport,
  PreparedMarkdownPatch,
  PreparedMarkdownLayout,
  RenderOutput,
  RenderPatchOutput,
  RenderSnapshot,
  TextMeasurementRequest,
  TextMeasurementResult,
} from "../types";

import { normalizeBridgeRenderInput } from "./renderInput";
import type { BridgeRenderInputDraft } from "./renderInput";
export { normalizeBridgeRenderInput, normalizeBridgeRenderingOptions } from "./renderInput";
export type { BridgeRenderInputDraft } from "./renderInput";

export type HtmlExportMeasureTextBatch = (
  requests: TextMeasurementRequest[],
) => Promise<TextMeasurementResult[]>;

export async function prepareMarkdownLayout(
  input: BridgeRenderInputDraft,
): Promise<PreparedMarkdownLayout> {
  return parseBridgePayload(
    await ExpoOrihaModule.prepareMarkdownLayout(
      stringifyBridgePayload(normalizeBridgeRenderInput(input)),
    ),
  );
}

export async function prepareMarkdownPatch(
  previousSnapshot: RenderSnapshot | null | undefined,
  input: BridgeRenderInputDraft,
): Promise<PreparedMarkdownPatch> {
  return parseBridgePayload(
    await ExpoOrihaModule.prepareMarkdownPatch(
      stringifyOptionalBridgePayload(previousSnapshot),
      stringifyBridgePayload(normalizeBridgeRenderInput(input)),
    ),
  );
}

export async function prepareHtmlExport(
  input: BridgeRenderInputDraft,
  options?: HtmlExportOptions,
): Promise<PreparedHtmlExport> {
  return parseBridgePayload(
    await ExpoOrihaModule.prepareHtmlExport(
      stringifyBridgePayload(normalizeBridgeRenderInput(input)),
      stringifyOptionalBridgePayload(options),
    ),
  );
}

export async function resolveRenderSettings(
  input: BridgeSettingsInput,
): Promise<BridgeResolvedSettings> {
  return parseBridgePayload(
    await ExpoOrihaModule.resolveRenderSettings(
      stringifyBridgePayload(input),
    ),
  );
}

export async function renderPreparedMarkdown(
  layout: PreparedMarkdownLayout,
  measureResults: TextMeasurementResult[],
): Promise<RenderOutput> {
  return parseBridgePayload(
    await ExpoOrihaModule.renderPreparedMarkdown(
      stringifyBridgePayload(layout),
      stringifyBridgePayload(measureResults),
    ),
  );
}

export async function renderPreparedMarkdownPatch(
  preparedPatch: PreparedMarkdownPatch,
  measureResults: TextMeasurementResult[],
): Promise<RenderPatchOutput> {
  return parseBridgePayload(
    await ExpoOrihaModule.renderPreparedMarkdownPatch(
      stringifyBridgePayload(preparedPatch),
      stringifyBridgePayload(measureResults),
    ),
  );
}

export async function renderPreparedHtmlExport(
  preparedExport: PreparedHtmlExport,
  measureResults: TextMeasurementResult[],
): Promise<ExportHtmlOutput> {
  return parseBridgePayload(
    await ExpoOrihaModule.renderPreparedHtmlExport(
      stringifyBridgePayload(preparedExport),
      stringifyBridgePayload(measureResults),
    ),
  );
}

export async function exportHtml(
  input: BridgeRenderInputDraft,
  options?: HtmlExportOptions,
  measureTextBatch?: HtmlExportMeasureTextBatch,
): Promise<ExportHtmlOutput> {
  const preparedExport = await prepareHtmlExport(input, options);
  const measureRequests = preparedExport.textMeasurements.requests;
  const measureResults =
    measureRequests.length > 0
      ? await measureRequiredHtmlExportText(preparedExport, measureTextBatch)
      : [];
  return renderPreparedHtmlExport(preparedExport, measureResults);
}

async function measureRequiredHtmlExportText(
  preparedExport: PreparedHtmlExport,
  measureTextBatch: HtmlExportMeasureTextBatch | undefined,
): Promise<TextMeasurementResult[]> {
  if (!measureTextBatch) {
    throw new Error(
      "exportHtml requires measureTextBatch when the prepared export has text measurement requests",
    );
  }
  return measureTextBatch(preparedExport.textMeasurements.requests);
}
