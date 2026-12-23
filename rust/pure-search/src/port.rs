//! The Rust port of `src/pure-search.js`.
//!
//! Replace each `unimplemented!` with the port of the source function. Return `Err` where
//! the source throws or raises: the caller gets an error there too. After changing a
//! signature, run `rust-anything refresh` to regenerate the bindings. `rust-anything diff` checks
//! behavior against what the source recorded.

#![forbid(unsafe_code)]

use serde_json::Value;

fn field(excerpt: &Value, name: &str) -> Value {
    match excerpt {
        Value::Object(object) => object
            .get(name)
            .cloned()
            .unwrap_or_else(crate::js::undefined),
        _ => crate::js::undefined(),
    }
}

fn as_js_string(value: &Value) -> Option<String> {
    if let Value::String(text) = value {
        return Some(text.clone());
    }
    let units = crate::js::string_units(value)?;
    String::from_utf16(&units).ok()
}

fn escape_markup_text(text: &str) -> String {
    let mut escaped = String::with_capacity(text.len());
    for c in text.chars() {
        match c {
            '&' => escaped.push_str("&amp;"),
            '<' => escaped.push_str("&lt;"),
            '>' => escaped.push_str("&gt;"),
            '"' => escaped.push_str("&quot;"),
            '\'' => escaped.push_str("&apos;"),
            _ => escaped.push(c),
        }
    }
    escaped
}

/// Port of `formatExcerpt` (`src/pure-search.js:15`).
pub fn format_excerpt(arg0: serde_json::Value) -> Result<String, String> {
    if arg0.is_null() || crate::js::is_undefined(&arg0) {
        return Err(
            "TypeError: Cannot destructure property 'pre' of 'excerpt' as it is null.".into(),
        );
    }
    let pre = as_js_string(&field(&arg0, "pre")).ok_or_else(|| {
        "TypeError: Cannot read properties of undefined (reading 'replace')".to_string()
    })?;
    let matched = as_js_string(&field(&arg0, "match")).ok_or_else(|| {
        "TypeError: Cannot read properties of undefined (reading 'replace')".to_string()
    })?;
    let post = as_js_string(&field(&arg0, "post")).ok_or_else(|| {
        "TypeError: Cannot read properties of undefined (reading 'replace')".to_string()
    })?;
    Ok(format!(
        "{}<b>{}</b>{}",
        escape_markup_text(&pre),
        escape_markup_text(&matched),
        escape_markup_text(&post)
    ))
}
