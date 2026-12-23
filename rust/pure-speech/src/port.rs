//! The Rust port of `src/pure-speech.js`.

#![forbid(unsafe_code)]

use serde_json::{Map, Value};

fn utf16_slice(units: &[u16], start: usize, end: usize) -> Value {
    let start = start.min(units.len());
    let end = end.min(units.len()).max(start);
    crate::js::utf16_string(&units[start..end])
}

/// Port of `parseSSIPLine` (`src/pure-speech.js:7`).
pub fn parse_ssip_line(line: String) -> Result<serde_json::Value, String> {
    let units: Vec<u16> = line.encode_utf16().collect();
    let len = units.len();
    let end = units.get(3) == Some(&u16::from(b' '));
    let slice_end = len.saturating_sub(1);
    let mut out = Map::new();
    out.insert("code".into(), utf16_slice(&units, 0, 3));
    out.insert("end".into(), Value::Bool(end));
    out.insert(
        "text".into(),
        utf16_slice(&units, 4, if slice_end > 4 { slice_end } else { 4 }),
    );
    Ok(Value::Object(out))
}

/// Port of `formatSpeakPayload` (`src/pure-speech.js:19`).
pub fn format_speak_payload(str: String) -> Result<String, String> {
    Ok(format!("{}\r\n.", str.replacen("\r\n.", "\r\n..", 1)))
}

/// Port of `parseVoiceRow` (`src/pure-speech.js:27`).
pub fn parse_voice_row(row: String) -> Result<serde_json::Value, String> {
    let mut fields = row.split('\t');
    let name = fields.next().unwrap_or_default().to_string();
    let lang = fields.next();
    let variant = fields.next();
    let mut out = Map::new();
    out.insert("name".into(), Value::String(name));
    out.insert(
        "lang".into(),
        lang.map_or_else(crate::js::undefined, |s| Value::String(s.to_string())),
    );
    out.insert(
        "variant".into(),
        variant.map_or_else(crate::js::undefined, |s| Value::String(s.to_string())),
    );
    Ok(Value::Object(out))
}
