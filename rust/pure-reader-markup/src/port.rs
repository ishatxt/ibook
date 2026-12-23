//! The Rust port of `src/pure-reader-markup.js`.
//!
//! Replace each `unimplemented!` with the port of the source function. Return `Err` where
//! the source throws or raises: the caller gets an error there too. After changing a
//! signature, run `rust-anything refresh` to regenerate the bindings. `rust-anything diff` checks
//! behavior against what the source recorded.

#![forbid(unsafe_code)]

fn is_js_whitespace(c: char) -> bool {
    matches!(
        c,
        '\u{0009}'
            | '\u{000A}'
            | '\u{000B}'
            | '\u{000C}'
            | '\u{000D}'
            | '\u{0020}'
            | '\u{00A0}'
            | '\u{1680}'
            | '\u{2000}'
            ..='\u{200A}'
                | '\u{2028}'
                | '\u{2029}'
                | '\u{202F}'
                | '\u{205F}'
                | '\u{3000}'
                | '\u{FEFF}'
    )
}

fn trim_js(text: &str) -> &str {
    text.trim_matches(is_js_whitespace)
}

/// Port of `prepareHTML` (`src/pure-reader-markup.js:25`).
pub fn prepare_html(html: String) -> Result<String, String> {
    let compact = trim_js(&html);
    let chars: Vec<char> = compact.chars().collect();
    let mut no_newlines = Vec::with_capacity(chars.len());
    let mut i = 0;
    while i < chars.len() {
        let c = chars[i];
        if c == '\r' && chars.get(i + 1) == Some(&'\n') {
            no_newlines.push(' ');
            i += 2;
        } else if c == '\n' {
            no_newlines.push(' ');
            i += 1;
        } else {
            no_newlines.push(c);
            i += 1;
        }
    }

    let mut result = Vec::with_capacity(no_newlines.len());
    let mut i = 0;
    while i < no_newlines.len() {
        if !is_js_whitespace(no_newlines[i]) {
            result.push(no_newlines[i]);
            i += 1;
            continue;
        }
        let mut j = i + 1;
        while j < no_newlines.len() && is_js_whitespace(no_newlines[j]) {
            j += 1;
        }
        if j - i >= 2 {
            result.push(' ');
        } else {
            result.push(no_newlines[i]);
        }
        i = j;
    }
    Ok(result.into_iter().collect())
}

/// Port of `finalizePangoMarkup` (`src/pure-reader-markup.js:56`).
pub fn finalize_pango_markup(html: String) -> Result<String, String> {
    let trimmed = trim_js(&html);
    let chars: Vec<char> = trimmed.chars().collect();
    let mut compact = String::with_capacity(trimmed.len());
    let mut i = 0;
    while i < chars.len() {
        if chars[i] == '\n' {
            let mut j = i;
            while j < chars.len() && chars[j] == '\n' {
                j += 1;
            }
            if j - i >= 3 {
                compact.push('\n');
                compact.push('\n');
            } else {
                for _ in i..j {
                    compact.push('\n');
                }
            }
            i = j;
        } else {
            compact.push(chars[i]);
            i += 1;
        }
    }

    let mut result = String::with_capacity(compact.len());
    for (index, c) in compact.char_indices() {
        if c == '&' {
            let rest = &compact[index + 1..];
            if rest.starts_with("lt;") || rest.starts_with("gt;") || rest.starts_with("amp;") {
                result.push_str("&amp;");
            } else {
                result.push('&');
            }
        } else {
            result.push(c);
        }
    }
    Ok(result)
}
