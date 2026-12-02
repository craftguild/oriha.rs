import {
  AppearanceStyle, BodyFont, CodeFont, ColorScheme, HeadingFont, RenderMode, SyntaxTheme, TableBorderStyle,
} from "../../generated/generatedBridgeEnums";
import type { BridgeRenderingOptions, BridgeRenderInput } from "../../generated/generatedBridgeTypes";

export type BridgeRenderInputDraft = Partial<
  Omit<BridgeRenderInput, "markdown" | "renderingOptions">
> & {
  markdown: string;
  renderingOptions?: Partial<BridgeRenderingOptions>;
};

export function normalizeBridgeRenderInput(
  input: BridgeRenderInputDraft,
): BridgeRenderInput {
  const normalized: BridgeRenderInput = {
    markdown: input.markdown,
    locale: input.locale,
    renderingOptions: normalizeBridgeRenderingOptions(input.renderingOptions),
    print: input.print,
    renderMode: input.renderMode ?? RenderMode.StyledHtml,
    watermark: input.watermark,
    sourceAttributes:
      input.sourceAttributes ?? false,
    tableOfContents:
      input.tableOfContents ?? false,
    viewport: input.viewport,
  };
  assertKnownFields(input, normalized);
  return normalized;
}

export function normalizeBridgeRenderingOptions(
  options?: Partial<BridgeRenderingOptions>,
): BridgeRenderingOptions {
  const normalized: BridgeRenderingOptions = {
    colorScheme: options?.colorScheme ?? ColorScheme.Light,
    appearanceStyle: options?.appearanceStyle ?? AppearanceStyle.Rich,
    syntaxTheme: options?.syntaxTheme ?? SyntaxTheme.GitHubLight,
    customSyntaxTheme: options?.customSyntaxTheme,
    headingFont: options?.headingFont ?? HeadingFont.SystemDefault,
    customHeadingFont: options?.customHeadingFont,
    bodyFont: options?.bodyFont ?? BodyFont.SystemDefault,
    customBodyFont: options?.customBodyFont,
    bodyFontSizePx: options?.bodyFontSizePx,
    codeFont: options?.codeFont ?? CodeFont.SystemDefault,
    customCodeFont: options?.customCodeFont,
    tableBorderStyle: options?.tableBorderStyle ?? TableBorderStyle.Inner,
    roundedCorners: options?.roundedCorners ?? true,
    shadows: options?.shadows ?? true,
    fullTableData: options?.fullTableData ?? false,
    blockBorders: options?.blockBorders ?? false,
  };
  assertKnownFields(options ?? {}, normalized);
  return normalized;
}

function assertKnownFields(input: object, normalized: object): void {
  for (const key of Object.keys(input)) {
    if (!Object.prototype.hasOwnProperty.call(normalized, key)) {
      throw new TypeError(`Unsupported render input field: ${key}`);
    }
  }
}
