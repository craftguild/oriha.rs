//! Neutral conversion of the typed native input into core rendering options.
use crate::types::*;

pub(crate) fn input_to_core(input: RenderInput) -> oriha_core::RenderInput {
    let rendering_options = input.rendering_options;
    let color_scheme = rendering_options.color_scheme.clone().into();
    let style = rendering_options
        .appearance_style
        .as_core_style()
        .to_string();
    let syntax_theme = syntax_theme_id(&rendering_options);
    let heading_font_family = heading_font_spec(&rendering_options);
    let body_font_family = body_font_spec(&rendering_options);
    let code_font_family = code_font_spec(&rendering_options);
    oriha_core::RenderInput {
        markdown: input.markdown,
        locale: input.locale,
        appearance: oriha_core::AppearanceOptions {
            color_scheme,
            style,
            syntax_theme,
            heading_font_family,
            body_font_family,
            body_font_size_px: rendering_options.body_font_size_px,
            code_font_family,
            table_border_style: rendering_options.table_border_style.into(),
            print: input.print.map(Into::into),
            rounded_corners: rendering_options.rounded_corners,
            shadows: rendering_options.shadows,
            full_table_data: rendering_options.full_table_data,
            block_borders: rendering_options.block_borders,
        },
        render_options: oriha_core::RenderOptions {
            watermark: input.watermark.map(Into::into),
            source_attributes: input.source_attributes,
            table_of_contents: input.table_of_contents,
            ..Default::default()
        },
        mode: input.render_mode.into(),
        features: oriha_core::FeatureFlags {
            gfm: true,
            callouts: true,
            syntax_highlight: true,
            raw_html: true,
            math: true,
            mermaid: true,
            plantuml: true,
        },
        viewport: input.viewport.map(Into::into),
    }
}

fn syntax_theme_id(input: &RenderingOptions) -> String {
    match input.syntax_theme {
        SyntaxTheme::GitHubLight => "github-light",
        SyntaxTheme::GitHubDark => "github-dark",
        SyntaxTheme::SolarizedLight => "solarized-light",
        SyntaxTheme::SolarizedDark => "solarized-dark",
        SyntaxTheme::GruvboxLight => "gruvbox-light",
        SyntaxTheme::GruvboxDark => "gruvbox-dark",
        SyntaxTheme::CatppuccinLatte => "catppuccin-latte",
        SyntaxTheme::CatppuccinMocha => "catppuccin-mocha",
        SyntaxTheme::AyuLight => "ayu-light",
        SyntaxTheme::AyuDark => "ayu-dark",
        SyntaxTheme::TokyoNightDay => "tokyo-night-day",
        SyntaxTheme::TokyoNight => "tokyo-night",
        SyntaxTheme::RosePineDawn => "rose-pine-dawn",
        SyntaxTheme::RosePine => "rose-pine",
        SyntaxTheme::HighContrastLight => "high-contrast-light",
        SyntaxTheme::HighContrastDark => "high-contrast-dark",
        SyntaxTheme::Custom => input
            .custom_syntax_theme
            .as_deref()
            .map(str::trim)
            .filter(|value| !value.is_empty())
            .unwrap_or("github-light"),
    }
    .to_string()
}

fn heading_font_spec(input: &RenderingOptions) -> oriha_core::FontFamilySpec {
    match input.heading_font {
        HeadingFont::SystemDefault => FontFamilySpec::system(),
        HeadingFont::Custom => input
            .custom_heading_font
            .clone()
            .filter(non_empty_font)
            .unwrap_or_else(FontFamilySpec::system),
    }
    .into()
}

fn body_font_spec(input: &RenderingOptions) -> oriha_core::FontFamilySpec {
    match input.body_font {
        BodyFont::SystemDefault => FontFamilySpec::system(),
        BodyFont::Custom => input
            .custom_body_font
            .clone()
            .filter(non_empty_font)
            .unwrap_or_else(FontFamilySpec::system),
    }
    .into()
}

fn code_font_spec(input: &RenderingOptions) -> oriha_core::FontFamilySpec {
    match input.code_font {
        CodeFont::SystemDefault => FontFamilySpec::system_mono(),
        CodeFont::Custom => input
            .custom_code_font
            .clone()
            .filter(non_empty_font)
            .unwrap_or_else(FontFamilySpec::system_mono),
    }
    .into()
}

fn non_empty_font(value: &FontFamilySpec) -> bool {
    !value.family.trim().is_empty()
}
