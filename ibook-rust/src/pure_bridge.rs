//! Bridge to our verified pure Rust kernels

pub use pure_format_rs::port::{normalize_date_input, get_region_emoji};
pub use pure_utils_rs::port::camel;
pub use pure_themes_rs::port::theme_from_json;
pub use pure_language_map_rs::port::format_language_map;
pub use pure_reader_markup_rs::port::{prepare_html, finalize_pango_markup};
pub use pure_search_rs::port::format_excerpt;
pub use pure_speech_rs::port::{parse_ssip_line, format_speak_payload, parse_voice_row};
pub use pure_toc_rs::port::toc_parent_ids;
pub use pure_image_viewer_rs::port::{apply_zoom, apply_rotation, action_availability};
pub use pure_gresource_rs::port::{matches_filter, format_file, render_g_resource};

use serde_json::Value;

/// Unified error type for pure kernel calls
#[derive(Debug, thiserror::Error)]
pub enum PureError {
    #[error("Format error: {0}")]
    Format(String),
    #[error("Utils error: {0}")]
    Utils(String),
    #[error("Themes error: {0}")]
    Themes(String),
    #[error("LanguageMap error: {0}")]
    LanguageMap(String),
    #[error("ReaderMarkup error: {0}")]
    ReaderMarkup(String),
    #[error("Search error: {0}")]
    Search(String),
    #[error("Speech error: {0}")]
    Speech(String),
    #[error("TOC error: {0}")]
    Toc(String),
    #[error("ImageViewer error: {0}")]
    ImageViewer(String),
    #[error("GResource error: {0}")]
    GResource(String),
}

/// Helper to call pure kernels with JSON serialization
pub fn call_pure_kernel(namespace: &str, method: &str, args: Vec<Value>) -> Result<Value, PureError> {
    match (namespace, method) {
        ("format", "normalizeDateInput") => {
            let input = args.get(0).and_then(|v| v.as_str()).ok_or(PureError::Format("Missing string arg".into()))?;
            normalize_date_input(input.to_string())
                .map_err(|e| PureError::Format(e))
                .map(|v| serde_json::to_value(v).unwrap())
        }
        ("format", "getRegionEmoji") => {
            let code = args.get(0).and_then(|v| v.as_str()).ok_or(PureError::Format("Missing string arg".into()))?;
            get_region_emoji(code.to_string())
                .map_err(|e| PureError::Format(e))
                .map(|v| serde_json::to_value(v).unwrap())
        }
        ("utils", "camel") => {
            let input = args.get(0).and_then(|v| v.as_str()).ok_or(PureError::Utils("Missing string arg".into()))?;
            camel(input.to_string())
                .map_err(|e| PureError::Utils(e))
                .map(|v| serde_json::to_value(v).unwrap())
        }
        ("themes", "themeFromJSON") => {
            let file_name = args.get(0).and_then(|v| v.as_str()).ok_or(PureError::Themes("Missing file_name".into()))?;
            let theme = args.get(1).cloned().ok_or(PureError::Themes("Missing theme object".into()))?;
            theme_from_json(file_name.to_string(), theme)
                .map_err(|e| PureError::Themes(e))
                .map(|v| serde_json::to_value(v).unwrap())
        }
        ("language-map", "formatLanguageMap") => {
            let value = args.get(0).cloned().unwrap_or(Value::Null);
            format_language_map(value)
                .map_err(|e| PureError::LanguageMap(e))
                .map(|v| serde_json::to_value(v).unwrap())
        }
        ("reader-markup", "prepareHTML") => {
            let html = args.get(0).and_then(|v| v.as_str()).ok_or(PureError::ReaderMarkup("Missing HTML".into()))?;
            prepare_html(html.to_string())
                .map_err(|e| PureError::ReaderMarkup(e))
                .map(|v| serde_json::to_value(v).unwrap())
        }
        ("reader-markup", "finalizePangoMarkup") => {
            let html = args.get(0).and_then(|v| v.as_str()).ok_or(PureError::ReaderMarkup("Missing HTML".into()))?;
            finalize_pango_markup(html.to_string())
                .map_err(|e| PureError::ReaderMarkup(e))
                .map(|v| serde_json::to_value(v).unwrap())
        }
        ("search", "formatExcerpt") => {
            let excerpt = args.get(0).cloned().unwrap_or(Value::Null);
            format_excerpt(excerpt)
                .map_err(|e| PureError::Search(e))
                .map(|v| serde_json::to_value(v).unwrap())
        }
        ("speech", "parseSSIPLine") => {
            let line = args.get(0).and_then(|v| v.as_str()).ok_or(PureError::Speech("Missing line".into()))?;
            parse_ssip_line(line.to_string())
                .map_err(|e| PureError::Speech(e))
                .map(|v| serde_json::to_value(v).unwrap())
        }
        ("speech", "formatSpeakPayload") => {
            let text = args.get(0).and_then(|v| v.as_str()).ok_or(PureError::Speech("Missing text".into()))?;
            format_speak_payload(text.to_string())
                .map_err(|e| PureError::Speech(e))
                .map(|v| serde_json::to_value(v).unwrap())
        }
        ("speech", "parseVoiceRow") => {
            let row = args.get(0).and_then(|v| v.as_str()).ok_or(PureError::Speech("Missing row".into()))?;
            parse_voice_row(row.to_string())
                .map_err(|e| PureError::Speech(e))
                .map(|v| serde_json::to_value(v).unwrap())
        }
        ("toc", "tocParentIds") => {
            let toc = args.get(0).cloned().unwrap_or(Value::Null);
            let id = args.get(1).cloned().unwrap_or(Value::Null);
            toc_parent_ids(toc, id)
                .map_err(|e| PureError::Toc(e))
                .map(|v| serde_json::to_value(v).unwrap())
        }
        ("image-viewer", "applyZoom") => {
            let scale = args.get(0).and_then(|v| v.as_f64()).ok_or(PureError::ImageViewer("Missing scale".into()))?;
            let delta = args.get(1).and_then(|v| v.as_f64());
            apply_zoom(scale, delta)
                .map_err(|e| PureError::ImageViewer(e))
                .map(|v| serde_json::to_value(v).unwrap())
        }
        ("image-viewer", "applyRotation") => {
            let rotation = args.get(0).and_then(|v| v.as_f64()).ok_or(PureError::ImageViewer("Missing rotation".into()))?;
            let degree = args.get(1).and_then(|v| v.as_f64()).ok_or(PureError::ImageViewer("Missing degree".into()))?;
            apply_rotation(rotation, degree)
                .map_err(|e| PureError::ImageViewer(e))
                .map(|v| serde_json::to_value(v).unwrap())
        }
        ("image-viewer", "actionAvailability") => {
            let scale = args.get(0).and_then(|v| v.as_f64()).ok_or(PureError::ImageViewer("Missing scale".into()))?;
            action_availability(scale)
                .map_err(|e| PureError::ImageViewer(e))
                .map(|v| serde_json::to_value(v).unwrap())
        }
        ("gresource", "matchesFilter") => {
            let name = args.get(0).and_then(|v| v.as_str()).ok_or(PureError::GResource("Missing name".into()))?;
            let excludes = args.get(1).and_then(|v| v.as_array()).ok_or(PureError::GResource("Missing excludes".into()))?
                .iter().filter_map(|v| v.as_str()).map(|s| s.to_string()).collect();
            let ends_with = args.get(2).and_then(|v| v.as_array()).ok_or(PureError::GResource("Missing ends_with".into()))?
                .iter().filter_map(|v| v.as_str()).map(|s| s.to_string()).collect();
            matches_filter(name.to_string(), excludes, ends_with)
                .map_err(|e| PureError::GResource(e))
                .map(|v| serde_json::to_value(v).unwrap())
        }
        ("gresource", "formatFile") => {
            let path = args.get(0).and_then(|v| v.as_str()).ok_or(PureError::GResource("Missing path".into()))?;
            let compressed = args.get(1).and_then(|v| v.as_bool()).ok_or(PureError::GResource("Missing compressed".into()))?;
            format_file(path.to_string(), compressed)
                .map_err(|e| PureError::GResource(e))
                .map(|v| serde_json::to_value(v).unwrap())
        }
        ("gresource", "renderGResource") => {
            let lines = args.get(0).and_then(|v| v.as_array()).ok_or(PureError::GResource("Missing lines".into()))?
                .iter().filter_map(|v| v.as_str()).map(|s| s.to_string()).collect();
            render_g_resource(lines)
                .map_err(|e| PureError::GResource(e))
                .map(|v| serde_json::to_value(v).unwrap())
        }
        _ => Err(PureError::Format(format!("Unknown kernel: {}.{}", namespace, method))),
    }
}
