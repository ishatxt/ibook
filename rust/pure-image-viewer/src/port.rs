//! The Rust port of `src/pure-image-viewer.js`.

#![forbid(unsafe_code)]

use serde_json::{Map, Value};

/// Port of `applyZoom` (`src/pure-image-viewer.js:8`).
pub fn apply_zoom(scale: f64, d: Option<f64>) -> Result<f64, String> {
    Ok(d.map_or(1.0, |d| scale + d))
}

/// Port of `applyRotation` (`src/pure-image-viewer.js:16`).
pub fn apply_rotation(rotation: f64, degree: f64) -> Result<f64, String> {
    Ok((rotation + degree) % 360.0)
}

/// Port of `actionAvailability` (`src/pure-image-viewer.js:23`).
pub fn action_availability(scale: f64) -> Result<serde_json::Value, String> {
    let mut out = Map::new();
    out.insert("zoomIn".into(), Value::Bool(scale < 3.0));
    out.insert("zoomOut".into(), Value::Bool(scale > 0.25));
    out.insert("zoomRestore".into(), Value::Bool(scale != 1.0));
    Ok(Value::Object(out))
}
