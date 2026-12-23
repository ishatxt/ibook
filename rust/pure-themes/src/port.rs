//! The Rust port of `src/pure-themes.js`.
//!
//! Replace each `unimplemented!` with the port of the source function. Return `Err` where
//! the source throws or raises: the caller gets an error there too. After changing a
//! signature, run `rust-anything refresh` to regenerate the bindings. `rust-anything diff` checks
//! behavior against what the source recorded.

#![forbid(unsafe_code)]

use serde_json::{Map, Value};

fn is_nullish(value: &Value) -> bool {
    matches!(value, Value::Null) || crate::js::is_undefined(value)
}

fn is_primitive_marker(value: &Value) -> bool {
    value
        .as_object()
        .is_some_and(|o| o.len() == 1 && (o.contains_key("$num") || o.contains_key("$utf16")))
}

fn reading_error(value: &Value, property: &str) -> String {
    let kind = if matches!(value, Value::Null) {
        "null"
    } else {
        "undefined"
    };
    format!("TypeError: Cannot read properties of {kind} (reading '{property}')")
}

fn property(value: &Value, name: &str) -> Result<Value, String> {
    if is_nullish(value) {
        return Err(reading_error(value, name));
    }
    match value {
        Value::Object(object) => {
            if is_primitive_marker(value) {
                Ok(crate::js::undefined())
            } else {
                Ok(object
                    .get(name)
                    .cloned()
                    .unwrap_or_else(crate::js::undefined))
            }
        }
        Value::Array(_) | Value::String(_) | Value::Number(_) | Value::Bool(_) => {
            Ok(crate::js::undefined())
        }
        Value::Null => Err(reading_error(value, name)),
    }
}

/// Port of `themeFromJSON` (`src/pure-themes.js:8`).
pub fn theme_from_json(
    file_name: String,
    theme: serde_json::Value,
) -> Result<serde_json::Value, String> {
    let label_value = property(&theme, "label")?;
    let label = if is_nullish(&label_value) {
        Value::String(
            file_name
                .strip_suffix(".json")
                .map(str::to_owned)
                .unwrap_or_else(|| file_name.clone()),
        )
    } else {
        label_value
    };

    let light = property(&theme, "light")?;
    let dark = property(&theme, "dark")?;

    let light_fg = property(&light, "fg")?;
    let light_bg = property(&light, "bg")?;
    let light_link = property(&light, "link")?;
    let dark_fg = property(&dark, "fg")?;
    let dark_bg = property(&dark, "bg")?;
    let dark_link = property(&dark, "link")?;

    let mut light_object = Map::new();
    light_object.insert("fg".into(), light_fg);
    light_object.insert("bg".into(), light_bg);
    light_object.insert("link".into(), light_link);

    let mut dark_object = Map::new();
    dark_object.insert("fg".into(), dark_fg);
    dark_object.insert("bg".into(), dark_bg);
    dark_object.insert("link".into(), dark_link);

    let mut result = Map::new();
    result.insert("name".into(), Value::String(file_name));
    result.insert("label".into(), label);
    result.insert("light".into(), Value::Object(light_object));
    result.insert("dark".into(), Value::Object(dark_object));
    Ok(Value::Object(result))
}
