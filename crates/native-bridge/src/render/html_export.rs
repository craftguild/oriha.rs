//! Prepared HTML export core operations; exported FFI entry points retain their stable parent namespace.
use super::*;

pub(super) fn prepare_html_export_inner(
    input: RenderInput,
    options: Option<HtmlExportOptions>,
) -> PreparedHtmlExport {
    let options = options.unwrap_or_default();
    let core_input = input_to_core(input.clone());
    let mut diagnostics = Vec::new();
    let prepared = oriha_core::prepare_html_export(oriha_core::ExportHtmlInput {
        input: core_input,
        options: options.clone().into(),
    });
    diagnostics.extend(prepared.diagnostics.into_iter().map(RenderDiagnostic::from));

    PreparedHtmlExport {
        version: PREPARED_HTML_EXPORT_VERSION,
        input,
        options,
        text_measurements: prepared.text_measurements.into(),
        diagnostics,
    }
}

pub(super) fn render_prepared_html_export_inner(
    prepared: PreparedHtmlExport,
    text_metrics: TextMeasurementResults,
) -> ExportHtmlOutput {
    if prepared.version != PREPARED_HTML_EXPORT_VERSION {
        return invalid_export_html_output(
            "prepared.unsupported_version",
            format!("PreparedHtmlExport version {} is unsupported; expected {}. Prepare again from Markdown.", prepared.version, PREPARED_HTML_EXPORT_VERSION),
        );
    }
    if let Some(diagnostic) = prepared
        .diagnostics
        .iter()
        .find(|diagnostic| matches!(diagnostic.severity, Severity::Error))
    {
        return invalid_export_html_output(&diagnostic.code, diagnostic.message.clone());
    }

    let diagnostics = prepared.diagnostics;
    let core_prepared = oriha_core::PreparedHtmlExport {
        version: prepared.version,
        input: oriha_core::ExportHtmlInput {
            input: input_to_core(prepared.input),
            options: prepared.options.into(),
        },
        text_measurements: prepared.text_measurements.into(),
        diagnostics: Vec::new(),
    };
    let mut output: ExportHtmlOutput = oriha_core::render_prepared_html_export(
        core_prepared,
        oriha_core::TextMeasurementResults::from(text_metrics),
    )
    .into();
    output.diagnostics = merged_diagnostics(diagnostics, output.diagnostics);
    output
}
