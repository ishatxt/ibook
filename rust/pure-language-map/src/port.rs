//! The Rust port of `src/pure-language-map.js`.

#![forbid(unsafe_code)]

use serde_json::Value;

fn truthy(v: &Value) -> bool {
    if crate::js::is_undefined(v) {
        return false;
    }
    if let Some(u) = crate::js::string_units(v) {
        return !u.is_empty();
    }
    if let Some(n) = crate::js::as_number(v) {
        return n != 0.0 && !n.is_nan();
    }
    !matches!(v, Value::Null) && !matches!(v, Value::Bool(false))
}

fn index(k: &str) -> Option<u32> {
    let digits = !k.is_empty()
        && !(k.len() > 1 && k.starts_with('0'))
        && k.bytes().all(|b| b.is_ascii_digit());
    digits
        .then(|| k.parse::<u64>().ok())
        .flatten()
        .filter(|n| *n < u64::from(u32::MAX))
        .map(|n| n as u32)
}

/// Port of `formatLanguageMap` (`src/pure-language-map.js:7`).
pub fn format_language_map(value: Value) -> Result<Value, String> {
    if !truthy(&value) {
        return Ok(Value::String(String::new()));
    }
    if crate::js::string_units(&value).is_some() {
        return Ok(value);
    }
    if crate::js::as_number(&value).is_some() {
        return Ok(crate::js::undefined());
    }
    let out = match &value {
        Value::Array(a) => a.first().cloned(),
        Value::Object(o) => {
            let key = o.keys().min_by_key(|k| index(k).unwrap_or(u32::MAX));
            key.and_then(|k| o.get(k)).cloned()
        }
        _ => None,
    };
    Ok(out.unwrap_or_else(crate::js::undefined))
}
