use super::*;

fn custom_input() -> RenderInput {
    RenderInput {
        markdown:
            ":::note\nCallout\n:::\n\n```plantuml\n@startuml\nAlice -> Bob: Hello\n@enduml\n```\n"
                .to_string(),

        rendering_options: RenderingOptions {
            syntax_theme: SyntaxTheme::Custom,
            custom_syntax_theme: Some("monokai".to_string()),
            heading_font: HeadingFont::Custom,
            custom_heading_font: Some(FontFamilySpec {
                family: "\"Bridge Heading\"".to_string(),
                fallbacks: vec!["serif".to_string()],
            }),
            body_font: BodyFont::Custom,
            custom_body_font: Some(FontFamilySpec {
                family: "\"Bridge Body\"".to_string(),
                fallbacks: vec!["sans-serif".to_string()],
            }),
            code_font: CodeFont::Custom,
            custom_code_font: Some(FontFamilySpec {
                family: "\"Bridge Code\"".to_string(),
                fallbacks: vec!["monospace".to_string()],
            }),
            ..RenderingOptions::default()
        },
        ..RenderInput::default()
    }
}

fn render_input(input: RenderInput) -> RenderOutput {
    let prepared = prepare_markdown_layout(input);
    render_prepared_markdown(prepared, TextMeasurementResults::default())
}

#[test]
fn exposes_native_bridge_version_info() {
    let info = native_bridge_version_info();

    assert_eq!(info.version, env!("CARGO_PKG_VERSION"));
    assert!(!info.git_short_hash.is_empty());
}

#[test]
fn json_bridge_prepare_and_render_round_trips() {
    let input = RenderInput {
        markdown: "# JSON bridge\n\nBody\n".to_string(),
        ..RenderInput::default()
    };
    let input_json = serde_json::to_string(&input).expect("input should serialize");

    let prepared_json = prepare_markdown_layout_json(input_json);
    let prepared: PreparedMarkdownLayout =
        serde_json::from_str(&prepared_json).expect("prepared layout should deserialize");
    assert_eq!(prepared.input.markdown, input.markdown);

    let output_json = render_prepared_markdown_json(prepared_json, "[]".to_string());
    let output: RenderOutput =
        serde_json::from_str(&output_json).expect("render output should deserialize");
    assert!(output.html.contains("JSON bridge"), "{}", output.html);
}

#[test]
fn json_bridge_resolves_settings() {
    let input = BridgeSettingsInput {
        locale: Some("ja".to_string()),
        ..BridgeSettingsInput::default()
    };
    let input_json = serde_json::to_string(&input).expect("settings input should serialize");

    let settings_json = resolve_render_settings_json(input_json);
    let settings: BridgeResolvedSettings =
        serde_json::from_str(&settings_json).expect("settings should deserialize");

    assert_eq!(settings.resolved_locale, "ja");
    assert_eq!(settings.effective_input.locale, "ja");
}

#[test]
fn render_stats_json_contract_is_bridge_stable() {
    let stats = RenderStats {
        schema_version: 2,
        total_blocks: 3,
        blocks_by_kind: vec![KindCount {
            kind: "heading".to_string(),
            count: 1,
        }],
        headings_by_level: vec![KindCount {
            kind: "h1".to_string(),
            count: 1,
        }],
        code_blocks_by_language_kind: vec![KindCount {
            kind: "rust".to_string(),
            count: 1,
        }],
        callouts_by_kind: vec![KindCount {
            kind: "note".to_string(),
            count: 1,
        }],
        unsupported_by_kind: vec![KindCount {
            kind: "plantumlDiagram".to_string(),
            count: 1,
        }],
        issues_by_kind: vec![KindCount {
            kind: "unknownError".to_string(),
            count: 1,
        }],
    };

    let value = serde_json::to_value(&stats).expect("bridge stats should serialize");

    assert_eq!(
        value,
        serde_json::json!({
            "schemaVersion": 2,
            "totalBlocks": 3,
            "blocksByKind": [{ "kind": "heading", "count": 1 }],
            "headingsByLevel": [{ "kind": "h1", "count": 1 }],
            "codeBlocksByLanguageKind": [{ "kind": "rust", "count": 1 }],
            "calloutsByKind": [{ "kind": "note", "count": 1 }],
            "unsupportedByKind": [{ "kind": "plantumlDiagram", "count": 1 }],
            "issuesByKind": [{ "kind": "unknownError", "count": 1 }]
        })
    );

    let decoded: RenderStats =
        serde_json::from_value(value).expect("bridge stats JSON should deserialize");
    assert_eq!(decoded.schema_version, 2);
}

#[test]
fn body_font_size_reaches_core_css() {
    let output = render_input(RenderInput {
        markdown: "# Sized\n\nBody\n".to_string(),

        rendering_options: RenderingOptions {
            body_font_size_px: Some(20.0),
            ..RenderingOptions::default()
        },
        ..RenderInput::default()
    });

    let css = output.css.expect("css output");
    assert!(css.contains("--oriha-font-size-body: 20px;"));
}

#[test]
fn emoji_shortcodes_render() {
    let output = render_input(RenderInput {
        markdown: "Hello :+1: :thumbs_up_light_skin_tone: :rocket:
"
        .to_string(),
        ..RenderInput::default()
    });
    assert!(output.html.contains("Hello 👍 👍🏻 🚀"), "{}", output.html);
}

#[test]
fn default_input_enables_callouts_and_plantuml() {
    let input = RenderInput {
        markdown:
            ":::note\nCallout\n:::\n\n```plantuml\n@startuml\nAlice -> Bob: Hello\n@enduml\n```\n"
                .to_string(),

        render_mode: RenderMode::SemanticHtml,
        ..RenderInput::default()
    };
    let output = render_input(input.clone());
    assert!(output.html.contains(r#"data-oriha-block-kind="callout""#));
    assert!(output.html.contains(r#"data-oriha-callout-kind="note""#));
    assert!(output.html.contains(r#"class="oriha-plantuml""#));
}

#[test]
fn raw_html_is_available() {
    let resolved = resolve_render_settings(BridgeSettingsInput {
        ..BridgeSettingsInput::default()
    });
    assert!(resolved
        .features
        .iter()
        .any(|feature| matches!(feature, BridgeFeature::RawHtml)));

    let output = render_input(RenderInput {
        markdown: "<div data-sample=\"raw-html\"><span>raw</span></div>\n".to_string(),

        render_mode: RenderMode::SemanticHtml,
        ..RenderInput::default()
    });

    assert!(output.html.contains(r#"<div data-sample="raw-html">"#));
    assert!(output.html.contains(r#"<span>raw</span>"#));
    assert!(!output.html.contains("&lt;div"));
}

#[test]
fn preserves_custom_theme_fonts_and_plantuml() {
    let output = render_input(custom_input());

    assert!(output.html.contains(r#"class="oriha-plantuml""#));
    let css = output.css.unwrap_or_default();
    assert!(css.contains("Bridge Heading"));
    assert!(css.contains("Bridge Body"));
    assert!(css.contains("Bridge Code"));
}

#[test]
fn prepared_layout_preserves_custom_selection_and_measurements() {
    let prepared = prepare_markdown_layout(custom_input());

    assert_eq!(
        prepared.input.rendering_options.syntax_theme,
        SyntaxTheme::Custom
    );
    assert_eq!(
        prepared
            .input
            .rendering_options
            .custom_syntax_theme
            .as_deref(),
        Some("monokai")
    );
    assert_eq!(
        prepared.input.rendering_options.heading_font,
        HeadingFont::Custom
    );
    assert!(!prepared.text_measurements.requests.is_empty());
}

#[test]
fn print_options_are_forwarded_to_core_html() {
    let output = render_input(RenderInput {
        markdown: "# Print\n".to_string(),
        print: Some(PrintOptions {
            page_size: Some("A4".to_string()),
            margin: Some("12mm".to_string()),
        }),
        ..RenderInput::default()
    });

    let css = output.css.unwrap_or_default();
    assert!(css.contains("@page"));
    assert!(css.contains("size: A4"));
    assert!(css.contains("margin: 12mm"));
}

#[test]
fn print_export_without_explicit_watermark_stays_unwatermarked() {
    let output = render_input(RenderInput {
        markdown: "# PDF\n".to_string(),

        print: Some(PrintOptions {
            page_size: Some("A4".to_string()),
            margin: Some("12mm".to_string()),
        }),
        ..RenderInput::default()
    });

    assert!(!output.html.contains(r#"class="oriha-watermark""#));
}

#[test]
fn print_export_preserves_explicit_watermark() {
    let output = render_input(RenderInput {
        markdown: "# Branded PDF\n".to_string(),

        print: Some(PrintOptions {
            page_size: Some("A4".to_string()),
            margin: Some("12mm".to_string()),
        }),
        watermark: Some(WatermarkOptions {
            text: "Team Preview <internal>".to_string(),
            image_src: Some("https://example.com/watermark.png?draft=1&size=small".to_string()),
            opacity: Some(0.42),
        }),
        ..RenderInput::default()
    });

    assert!(output.html.contains(r#"class="oriha-watermark""#));
    assert!(output.html.contains("Team Preview &lt;internal&gt;"));
    assert!(output
        .html
        .contains(r#"src="https://example.com/watermark.png?draft=1&amp;size=small""#));
    assert!(output
        .css
        .unwrap_or_default()
        .contains("--oriha-watermark-opacity: 0.42;"));
}

#[test]
fn typed_bridge_round_trips_prepared_layout_and_render_output() {
    let prepared = prepare_markdown_layout(RenderInput {
        markdown: "```plantuml\n@startuml\nAlice -> Bob: 日本語 mixed label\n@enduml\n```\n"
            .to_string(),

        rendering_options: RenderingOptions {
            color_scheme: ColorScheme::Dark,
            syntax_theme: SyntaxTheme::TokyoNight,
            heading_font: HeadingFont::Custom,
            custom_heading_font: Some(FontFamilySpec {
                family: "\"Bridge Heading\"".to_string(),
                fallbacks: vec!["serif".to_string()],
            }),
            body_font: BodyFont::Custom,
            custom_body_font: Some(FontFamilySpec {
                family: "\"Bridge Body\"".to_string(),
                fallbacks: vec!["sans-serif".to_string()],
            }),
            code_font: CodeFont::Custom,
            custom_code_font: Some(FontFamilySpec {
                family: "\"Bridge Code\"".to_string(),
                fallbacks: vec!["monospace".to_string()],
            }),
            rounded_corners: false,
            shadows: false,
            full_table_data: true,
            block_borders: true,
            ..RenderingOptions::default()
        },
        ..RenderInput::default()
    });
    assert!(!prepared.text_measurements.requests.is_empty());

    let output = render_prepared_markdown(prepared, TextMeasurementResults::default());
    assert!(output.html.contains("oriha-plantuml"));
    let css = output.css.unwrap_or_default();
    assert!(css.contains("Bridge Heading"));
    assert!(css.contains("Bridge Body"));
    assert!(css.contains("Bridge Code"));
    assert!(!css.contains("fonts.googleapis.com"));
}

#[test]
fn typed_bridge_round_trips_prepared_patch_and_render_output() {
    let input = RenderInput {
        markdown: "Alpha\n\nBeta\n".to_string(),

        rendering_options: RenderingOptions {
            color_scheme: ColorScheme::Light,
            ..RenderingOptions::default()
        },
        ..RenderInput::default()
    };
    let prepared = prepare_markdown_patch(None, input);
    assert_eq!(prepared.version, PREPARED_MARKDOWN_PATCH_VERSION);
    assert!(prepared.previous_snapshot.is_none());
    assert!(prepared.text_measurements.requests.is_empty());

    let output = render_prepared_markdown_patch(prepared, TextMeasurementResults::default());
    assert_eq!(output.strategy, RenderPatchStrategy::ReplaceAll);
    assert!(output.output.html.contains("Alpha"));
    assert!(output.output.html.contains("Beta"));

    let input = RenderInput {
        markdown: "Alpha edited\n\nBeta\n".to_string(),

        rendering_options: RenderingOptions {
            color_scheme: ColorScheme::Light,
            ..RenderingOptions::default()
        },
        ..RenderInput::default()
    };
    let prepared = prepare_markdown_patch(Some(output.snapshot.clone()), input);
    assert!(prepared.previous_snapshot.is_some());

    let output = render_prepared_markdown_patch(prepared, TextMeasurementResults::default());
    assert_eq!(output.strategy, RenderPatchStrategy::Incremental);
    assert!(output
        .patches
        .iter()
        .any(|patch| patch.op == RenderPatchOperationKind::ReplaceBlocks));
    assert!(output.output.html.contains("Alpha edited"));
}

#[test]
fn typed_bridge_round_trips_prepared_html_export_and_output() {
    let prepared = prepare_html_export(
        RenderInput {
            markdown: "# Export\n\nParagraph\n".to_string(),

            rendering_options: RenderingOptions {
                color_scheme: ColorScheme::Light,
                ..RenderingOptions::default()
            },
            ..RenderInput::default()
        },
        Some(HtmlExportOptions {
            minify: false,
            obfuscate: false,
            preserve_heading_anchors: true,
            strip_oriha_data_attributes: true,
        }),
    );
    assert_eq!(prepared.version, PREPARED_HTML_EXPORT_VERSION);
    assert!(!prepared.options.minify);
    assert!(!prepared.options.obfuscate);
    assert!(prepared.text_measurements.requests.is_empty());

    let output = render_prepared_html_export(prepared, TextMeasurementResults::default());
    assert!(output.html.contains("Export"));
    assert!(output.html.contains("Paragraph"));
    assert_eq!(
        output.stats.schema_version,
        crate::types::render_stats_schema_version()
    );
    assert!(output.diagnostics.is_empty());
}

#[test]
fn typed_html_export_uses_default_options_when_omitted() {
    let prepared = prepare_html_export(
        RenderInput {
            markdown: "# Export\n\nParagraph\n".to_string(),

            rendering_options: RenderingOptions {
                color_scheme: ColorScheme::Light,
                ..RenderingOptions::default()
            },
            ..RenderInput::default()
        },
        None,
    );
    assert!(prepared.options.minify);
    assert!(prepared.options.obfuscate);
    assert!(prepared.options.preserve_heading_anchors);
    assert!(prepared.options.strip_oriha_data_attributes);

    let output = render_prepared_html_export(prepared, TextMeasurementResults::default());
    assert!(output.html.contains("Export"));
    assert!(!output.html.contains("data-oriha-"));
    assert!(output.diagnostics.is_empty());
}

#[test]
fn typed_prepared_layout_forwards_export_options() {
    let prepared = prepare_markdown_layout(RenderInput {
        markdown: "# Print\n".to_string(),

        rendering_options: RenderingOptions {
            color_scheme: ColorScheme::Light,
            ..RenderingOptions::default()
        },
        print: Some(PrintOptions {
            page_size: Some("A4".to_string()),
            margin: Some("12mm".to_string()),
        }),
        ..RenderInput::default()
    });
    let output = render_prepared_markdown(prepared, TextMeasurementResults::default());
    let css = output.css.unwrap_or_default();
    assert!(css.contains("@page"));
    assert!(css.contains("size: A4"));
    assert!(css.contains("margin: 12mm"));
}

#[test]
fn settings_resolver_preserves_look_and_feel_options() {
    let settings = settings_value(BridgeSettingsInput {
        rendering_options: RenderingOptions {
            color_scheme: ColorScheme::Light,
            syntax_theme: SyntaxTheme::TokyoNight,
            heading_font: HeadingFont::Custom,
            custom_heading_font: Some(FontFamilySpec {
                family: "\"Bridge Heading\"".to_string(),
                fallbacks: vec!["serif".to_string()],
            }),
            body_font: BodyFont::Custom,
            custom_body_font: Some(FontFamilySpec {
                family: "\"Bridge Body\"".to_string(),
                fallbacks: vec!["sans-serif".to_string()],
            }),
            code_font: CodeFont::Custom,
            custom_code_font: Some(FontFamilySpec {
                family: "\"Bridge Code\"".to_string(),
                fallbacks: vec!["monospace".to_string()],
            }),
            table_border_style: TableBorderStyle::Vertical,
            ..RenderingOptions::default()
        },
        ..BridgeSettingsInput::default()
    });

    assert_eq!(
        settings["effectiveInput"]["renderingOptions"]["syntaxTheme"],
        "tokyo-night"
    );
    assert_eq!(
        settings["effectiveInput"]["renderingOptions"]["headingFont"],
        "custom"
    );
    assert_eq!(
        settings["effectiveInput"]["renderingOptions"]["bodyFont"],
        "custom"
    );
    assert_eq!(
        settings["effectiveInput"]["renderingOptions"]["codeFont"],
        "custom"
    );
    assert_eq!(
        settings["effectiveInput"]["renderingOptions"]["tableBorderStyle"],
        "vertical"
    );
    assert_eq!(
        settings["effectiveInput"]["renderingOptions"]["customHeadingFont"]["family"],
        "\"Bridge Heading\""
    );
    assert_eq!(
        settings["effectiveInput"]["renderingOptions"]["customBodyFont"]["family"],
        "\"Bridge Body\""
    );
    assert_eq!(
        settings["effectiveInput"]["renderingOptions"]["customCodeFont"]["family"],
        "\"Bridge Code\""
    );
    assert_eq!(settings["controls"]["syntaxTheme"]["enabled"], true);
    assert!(option_ids(&settings["availableOptions"]["syntaxTheme"])
        .contains(&"tokyo-night".to_string()));
    assert_eq!(
        option_ids(&settings["availableOptions"]["headingFont"]),
        expected_ids(&["system-default", "custom"])
    );
    assert_eq!(
        option_ids(&settings["availableOptions"]["codeFont"]),
        expected_ids(&["system-default", "custom"])
    );
    assert!(settings["availableOptions"]["syntaxTheme"]
        .as_array()
        .expect("syntax theme options should be an array")
        .iter()
        .all(|option| option["id"].as_str().is_some()
            && option["label"]
                .as_str()
                .is_some_and(|label| !label.is_empty())));
    assert!(settings["features"]
        .as_array()
        .expect("features should be an array")
        .contains(&serde_json::Value::String("plantuml".to_string())));
}

#[test]
fn settings_resolver_falls_back_to_english_locale_options() {
    let settings = settings_value(BridgeSettingsInput {
        locale: Some("pt-BR".to_string()),

        rendering_options: RenderingOptions {
            color_scheme: ColorScheme::Light,
            ..RenderingOptions::default()
        },
        ..BridgeSettingsInput::default()
    });

    assert_eq!(settings["resolvedLocale"], "en");
    assert_eq!(settings["effectiveInput"]["locale"], "en");
    assert_eq!(
        option_ids(&settings["availableOptions"]["locale"]),
        expected_ids(&["en", "es", "fr", "ja", "ko", "zh-Hans", "zh-Hant"])
    );
    assert!(settings["availableOptions"]["locale"]
        .as_array()
        .expect("locale options should be an array")
        .iter()
        .all(|option| option["id"].as_str().is_some()
            && option["label"]
                .as_str()
                .is_some_and(|label| !label.is_empty())));
}

#[test]
fn settings_resolver_preserves_system_default_fonts() {
    let settings = settings_value(BridgeSettingsInput {
        rendering_options: RenderingOptions {
            color_scheme: ColorScheme::Light,
            heading_font: HeadingFont::SystemDefault,
            body_font: BodyFont::SystemDefault,
            code_font: CodeFont::SystemDefault,
            ..RenderingOptions::default()
        },
        ..BridgeSettingsInput::default()
    });

    assert_eq!(
        settings["effectiveInput"]["renderingOptions"]["headingFont"],
        "system-default"
    );
    assert_eq!(
        settings["effectiveInput"]["renderingOptions"]["bodyFont"],
        "system-default"
    );
    assert_eq!(
        settings["effectiveInput"]["renderingOptions"]["codeFont"],
        "system-default"
    );
}

fn settings_value(input: BridgeSettingsInput) -> serde_json::Value {
    serde_json::to_value(resolve_render_settings(input)).expect("settings should serialize")
}

fn option_ids(options: &serde_json::Value) -> Vec<String> {
    options
        .as_array()
        .expect("options should be an array")
        .iter()
        .map(|option| {
            option["id"]
                .as_str()
                .expect("option id should be a string")
                .to_string()
        })
        .collect()
}

fn expected_ids(ids: &[&str]) -> Vec<String> {
    ids.iter().map(|id| (*id).to_string()).collect()
}

#[test]
fn json_render_and_settings_reject_removed_inputs() {
    for (field, value) in [
        ("plan", serde_json::json!("free")),
        ("plan", serde_json::json!("premium")),
        ("mode", serde_json::json!("styledHtml")),
        (
            "exportOptions",
            serde_json::json!({"watermark": {"text": "old"}}),
        ),
    ] {
        let mut input = serde_json::json!({"markdown": "# Current"});
        input[field] = value;
        for json in [
            prepare_markdown_layout_json(input.to_string()),
            prepare_markdown_patch_json(None, input.to_string()),
            prepare_html_export_json(input.to_string(), None),
        ] {
            let prepared: serde_json::Value = serde_json::from_str(&json).unwrap();
            assert_eq!(prepared["diagnostics"][0]["code"], "input.invalid_json");
            assert!(prepared["diagnostics"][0]["message"]
                .as_str()
                .unwrap()
                .contains(field));
        }
    }
    for value in ["free", "premium"] {
        let json = resolve_render_settings_json(serde_json::json!({"plan": value}).to_string());
        let settings: serde_json::Value = serde_json::from_str(&json).unwrap();
        assert_eq!(settings["diagnostics"][0]["code"], "input.invalid_json");
        assert!(settings["effectiveInput"].get("plan").is_none());
    }
}

#[test]
fn json_watermark_requires_explicit_content_and_rejects_old_switch() {
    for watermark in [
        serde_json::json!(true),
        serde_json::json!({"opacity": 0.2}),
        serde_json::json!({"text": "x", "enabled": true}),
    ] {
        let input = serde_json::json!({"markdown": "# Current", "watermark": watermark});
        let prepared: serde_json::Value =
            serde_json::from_str(&prepare_markdown_layout_json(input.to_string())).unwrap();
        assert_eq!(prepared["diagnostics"][0]["code"], "input.invalid_json");
    }
    let input = serde_json::json!({"markdown": "# Current", "watermark": {"text": "", "imageSrc": "data:image/png;base64,AA==", "opacity": 0.2}});
    let prepared: serde_json::Value =
        serde_json::from_str(&prepare_markdown_layout_json(input.to_string())).unwrap();
    assert_eq!(prepared["diagnostics"], serde_json::json!([]));
    assert_eq!(prepared["input"]["watermark"]["text"], "");
}

#[test]
fn prepared_records_reject_policy_fields_and_previous_versions() {
    let input = RenderInput {
        markdown: "# Current".to_string(),
        ..RenderInput::default()
    };
    let metrics = serde_json::to_string(&TextMeasurementResults::default()).unwrap();
    let layout = serde_json::to_value(prepare_markdown_layout(input.clone())).unwrap();
    let patch = serde_json::to_value(prepare_markdown_patch(None, input.clone())).unwrap();
    let export = serde_json::to_value(prepare_html_export(input, None)).unwrap();
    let renderers: [fn(String, String) -> String; 3] = [
        render_prepared_markdown_json,
        render_prepared_markdown_patch_json,
        render_prepared_html_export_json,
    ];
    for (prepared, render) in [layout, patch, export].into_iter().zip(renderers) {
        let mut old = prepared.clone();
        old["policyDiagnostics"] = serde_json::json!([]);
        old["policyStats"] = serde_json::json!({"schemaVersion": 1});
        let output: serde_json::Value =
            serde_json::from_str(&render(old.to_string(), metrics.clone())).unwrap();
        let output = output.get("output").unwrap_or(&output);
        assert_eq!(output["diagnostics"][0]["code"], "prepared.invalid_json");
        assert_eq!(output["html"], "");
        let mut old = prepared;
        old["version"] = serde_json::json!(old["version"].as_u64().unwrap() - 1);
        let output: serde_json::Value =
            serde_json::from_str(&render(old.to_string(), metrics.clone())).unwrap();
        let output = output.get("output").unwrap_or(&output);
        assert_eq!(output["html"], "");
        assert_eq!(
            output["diagnostics"][0]["code"],
            "prepared.unsupported_version"
        );
        assert_eq!(output["diagnostics"][0]["severity"], "error");
    }
}
