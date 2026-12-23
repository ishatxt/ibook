//! The Rust port of `src/pure-format.js`.
//!
//! Replace each `unimplemented!` with the port of the source function. Return `Err` where
//! the source throws or raises: the caller gets an error there too. After changing a
//! signature, run `rust-anything refresh` to regenerate the bindings. `rust-anything diff` checks
//! behavior against what the source recorded.

#![forbid(unsafe_code)]

use serde_json::{Map, Value};

/// Port of `normalizeDateInput` (`src/pure-format.js:8`).
pub fn normalize_date_input(str: String) -> Result<serde_json::Value, String> {
    let is_bce = str.starts_with('-');
    let parts: Vec<&str> = str.split('-').filter(|part| !part.is_empty()).collect();
    let year_only = parts.len() == 1;
    let year_month_only = parts.len() == 2;
    let Some((year, rest)) = parts.split_first() else {
        return Err("TypeError: Cannot read properties of undefined (reading 'replace')".into());
    };

    let stripped = year.trim_start_matches('0');
    let width = stripped.encode_utf16().count();
    let mut padded = String::with_capacity(stripped.len() + 6);
    for _ in width..6 {
        padded.push('0');
    }
    padded.push_str(stripped);

    let mut date = String::with_capacity(padded.len() + 8);
    date.push(if is_bce { '-' } else { '+' });
    date.push_str(&padded);
    if !rest.is_empty() {
        date.push('-');
        date.push_str(&rest.join("-"));
    }

    let mut result = Map::new();
    result.insert("date".into(), Value::String(date));
    result.insert("isBCE".into(), Value::Bool(is_bce));
    result.insert("yearOnly".into(), Value::Bool(year_only));
    result.insert("yearMonthOnly".into(), Value::Bool(year_month_only));
    Ok(Value::Object(result))
}

/// Port of `getRegionEmoji` (`src/pure-format.js:29`).
pub fn get_region_emoji(code: String) -> Result<String, String> {
    if code.encode_utf16().count() != 2 {
        return Ok(String::new());
    }
    let upper = code.to_uppercase();
    let mut result = String::new();
    for c in upper.chars() {
        let point = c as u32;
        let unit = if point <= 0xFFFF {
            point
        } else {
            0xD800 + ((point - 0x10000) >> 10)
        };
        let emoji = char::from_u32(127_397 + unit)
            .ok_or_else(|| "RangeError: Invalid code point".to_string())?;
        result.push(emoji);
    }
    Ok(result)
}
