mod distribution;
uniffi::setup_scaffolding!();

mod conversions;
mod diagnostics;
mod render;
mod render_input;
mod settings;
mod stats;
mod types;

pub use render::{
    native_bridge_version_info, prepare_html_export, prepare_html_export_json,
    prepare_markdown_layout, prepare_markdown_layout_json, prepare_markdown_patch,
    prepare_markdown_patch_json, render_prepared_html_export, render_prepared_html_export_json,
    render_prepared_markdown, render_prepared_markdown_json, render_prepared_markdown_patch,
    render_prepared_markdown_patch_json,
};
pub use settings::{resolve_render_settings, resolve_render_settings_json};
pub use types::*;

pub(crate) const PREPARED_MARKDOWN_LAYOUT_VERSION: u32 = 4;
pub(crate) const PREPARED_MARKDOWN_PATCH_VERSION: u32 = 3;
pub(crate) const PREPARED_HTML_EXPORT_VERSION: u32 = 4;

#[cfg(test)]
mod tests;
