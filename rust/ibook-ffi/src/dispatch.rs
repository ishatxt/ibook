//! Safe operation dispatch over the ten verified `pure-*` Rust kernels.

#![forbid(unsafe_code)]

use serde_json::{Value, json};

pub fn error_envelope(message: &str) -> String {
    json!({ "ok": false, "error": message }).to_string()
}

pub fn call(namespace: &str, method: &str, arguments_json: &str) -> String {
    let args: Vec<Value> = match serde_json::from_str(arguments_json) {
        Ok(args) => args,
        Err(error) => {
            return error_envelope(&format!("TypeError: invalid arguments JSON: {error}"));
        }
    };
    match dispatch(namespace, method, &args) {
        Ok(value) => json!({ "ok": true, "value": value }).to_string(),
        Err(error) => error_envelope(&error),
    }
}

fn arg<'a>(args: &'a [Value], index: usize) -> Result<&'a Value, String> {
    args.get(index)
        .ok_or_else(|| format!("TypeError: missing argument {index}"))
}

fn is_undefined(value: &Value) -> bool {
    value.as_object().is_some_and(|object| {
        object.len() == 1 && object.get("$undefined") == Some(&Value::Bool(true))
    })
}

fn js_string(value: &Value) -> Result<String, String> {
    match value {
        Value::String(text) => Ok(text.clone()),
        Value::Object(object) if object.len() == 1 => {
            if let Some(Value::Array(units)) = object.get("$utf16") {
                let units = units
                    .iter()
                    .map(|unit| {
                        unit.as_u64()
                            .and_then(|n| u16::try_from(n).ok())
                            .ok_or_else(|| "TypeError: invalid UTF-16 code unit".to_string())
                    })
                    .collect::<Result<Vec<u16>, _>>()?;
                return String::from_utf16(&units)
                    .map_err(|_| "TypeError: string argument has a lone surrogate".to_string());
            }
            Err("TypeError: expected a string argument".to_string())
        }
        _ => Err("TypeError: expected a string argument".to_string()),
    }
}

fn js_number(value: &Value) -> Result<f64, String> {
    match value {
        Value::Number(number) => number
            .as_f64()
            .ok_or_else(|| "TypeError: expected a number argument".to_string()),
        Value::Object(object) if object.len() == 1 => {
            match object.get("$num").and_then(Value::as_str) {
                Some("NaN") => Ok(f64::NAN),
                Some("Infinity") => Ok(f64::INFINITY),
                Some("-Infinity") => Ok(f64::NEG_INFINITY),
                Some("-0") => Ok(-0.0),
                _ => Err("TypeError: expected a number argument".to_string()),
            }
        }
        _ => Err("TypeError: expected a number argument".to_string()),
    }
}

fn opt_number(value: Option<&Value>) -> Result<Option<f64>, String> {
    match value {
        None => Ok(None),
        Some(value) if matches!(value, Value::Null) || is_undefined(value) => Ok(None),
        Some(value) => Ok(Some(js_number(value)?)),
    }
}

fn js_bool(value: &Value) -> Result<bool, String> {
    value
        .as_bool()
        .ok_or_else(|| "TypeError: expected a boolean argument".to_string())
}

fn js_string_array(value: &Value) -> Result<Vec<String>, String> {
    let array = value
        .as_array()
        .ok_or_else(|| "TypeError: expected an array of strings".to_string())?;
    array.iter().map(js_string).collect()
}

fn unwrap_marker_objects(value: Value) -> Value {
    match value {
        Value::Array(items) => Value::Array(
            items
                .into_iter()
                .map(unwrap_marker_objects)
                .collect::<Vec<_>>(),
        ),
        Value::Object(mut object) => {
            if object.len() == 1
                && let Some(Value::Object(inner)) = object.remove("$object")
            {
                return Value::Object(
                    inner
                        .into_iter()
                        .map(|(key, value)| (key, unwrap_marker_objects(value)))
                        .collect(),
                );
            }
            Value::Object(
                object
                    .into_iter()
                    .map(|(key, value)| (key, unwrap_marker_objects(value)))
                    .collect(),
            )
        }
        other => other,
    }
}

fn structured(value: &Value) -> Value {
    unwrap_marker_objects(value.clone())
}

fn number_value(number: f64) -> Value {
    if number.is_nan() {
        json!({ "$num": "NaN" })
    } else if number.is_infinite() {
        json!({ "$num": if number > 0.0 { "Infinity" } else { "-Infinity" } })
    } else if number == 0.0 && number.is_sign_negative() {
        json!({ "$num": "-0" })
    } else {
        Value::from(number)
    }
}

fn string_value(value: String) -> Value {
    Value::String(value)
}

fn dispatch(namespace: &str, method: &str, args: &[Value]) -> Result<Value, String> {
    match (namespace, method) {
        ("format", "normalizeDateInput") => {
            let input = js_string(arg(args, 0)?)?;
            pure_format_rs::port::normalize_date_input(input)
        }
        ("format", "getRegionEmoji") => {
            let code = js_string(arg(args, 0)?)?;
            pure_format_rs::port::get_region_emoji(code).map(string_value)
        }
        ("gresource", "matchesFilter") => {
            let name = js_string(arg(args, 0)?)?;
            let excludes = js_string_array(arg(args, 1)?)?;
            let ends_with = js_string_array(arg(args, 2)?)?;
            Ok(
                match pure_gresource_rs::port::matches_filter(name, excludes, ends_with)? {
                    Some(value) => Value::Bool(value),
                    None => json!({ "$undefined": true }),
                },
            )
        }
        ("gresource", "formatFile") => {
            let path = js_string(arg(args, 0)?)?;
            let compressed = js_bool(arg(args, 1)?)?;
            pure_gresource_rs::port::format_file(path, compressed).map(string_value)
        }
        ("gresource", "renderGResource") => {
            let lines = js_string_array(arg(args, 0)?)?;
            pure_gresource_rs::port::render_g_resource(lines).map(string_value)
        }
        ("image-viewer", "applyZoom") => {
            let scale = js_number(arg(args, 0)?)?;
            let delta = opt_number(args.get(1))?;
            pure_image_viewer_rs::port::apply_zoom(scale, delta).map(number_value)
        }
        ("image-viewer", "applyRotation") => {
            let rotation = js_number(arg(args, 0)?)?;
            let degree = js_number(arg(args, 1)?)?;
            pure_image_viewer_rs::port::apply_rotation(rotation, degree).map(number_value)
        }
        ("image-viewer", "actionAvailability") => {
            let scale = js_number(arg(args, 0)?)?;
            pure_image_viewer_rs::port::action_availability(scale)
        }
        ("language-map", "formatLanguageMap") => {
            let value = structured(arg(args, 0)?);
            pure_language_map_rs::port::format_language_map(value)
        }
        ("reader-markup", "prepareHTML") => {
            let html = js_string(arg(args, 0)?)?;
            pure_reader_markup_rs::port::prepare_html(html).map(string_value)
        }
        ("reader-markup", "finalizePangoMarkup") => {
            let html = js_string(arg(args, 0)?)?;
            pure_reader_markup_rs::port::finalize_pango_markup(html).map(string_value)
        }
        ("search", "formatExcerpt") => {
            let excerpt = structured(arg(args, 0)?);
            pure_search_rs::port::format_excerpt(excerpt).map(string_value)
        }
        ("speech", "parseSSIPLine") => {
            let line = js_string(arg(args, 0)?)?;
            pure_speech_rs::port::parse_ssip_line(line)
        }
        ("speech", "formatSpeakPayload") => {
            let text = js_string(arg(args, 0)?)?;
            pure_speech_rs::port::format_speak_payload(text).map(string_value)
        }
        ("speech", "parseVoiceRow") => {
            let row = js_string(arg(args, 0)?)?;
            pure_speech_rs::port::parse_voice_row(row)
        }
        ("themes", "themeFromJSON") => {
            let file_name = js_string(arg(args, 0)?)?;
            let theme = structured(arg(args, 1)?);
            pure_themes_rs::port::theme_from_json(file_name, theme)
        }
        ("toc", "tocParentIds") => {
            let toc = structured(arg(args, 0)?);
            let id = structured(arg(args, 1)?);
            pure_toc_rs::port::toc_parent_ids(toc, id)
        }
        ("utils", "camel") => {
            let input = js_string(arg(args, 0)?)?;
            pure_utils_rs::port::camel(input).map(string_value)
        }
        _ => Err(format!(
            "Error: unknown ibook FFI operation {namespace}.{method}"
        )),
    }
}
