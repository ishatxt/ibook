//! The Rust port of `src/pure-utils.js`.
//!
//! Replace each `unimplemented!` with the port of the source function. Return `Err` where
//! the source throws or raises: the caller gets an error there too. After changing a
//! signature, run `rust-anything refresh` to regenerate the bindings. `rust-anything diff` checks
//! behavior against what the source recorded.

#![forbid(unsafe_code)]

fn is_line_terminator(unit: u16) -> bool {
    matches!(unit, 0x000A | 0x000D | 0x2028 | 0x2029)
}

fn uppercase_unit(unit: u16) -> Vec<u16> {
    if (0xD800..=0xDFFF).contains(&unit) {
        return vec![unit];
    }
    char::from_u32(u32::from(unit))
        .map(|c| {
            c.to_uppercase()
                .collect::<String>()
                .encode_utf16()
                .collect()
        })
        .unwrap_or_else(|| vec![unit])
}

/// Port of `camel` (`src/pure-utils.js:7`).
pub fn camel(x: String) -> Result<String, String> {
    let lowered = x.to_lowercase();
    let units: Vec<u16> = lowered.encode_utf16().collect();
    let mut result: Vec<u16> = Vec::with_capacity(units.len());
    let mut i = 0;
    while i < units.len() {
        let unit = units[i];
        if (unit == u16::from(b'-') || unit == u16::from(b':'))
            && i + 1 < units.len()
            && !is_line_terminator(units[i + 1])
        {
            result.extend(uppercase_unit(units[i + 1]));
            i += 2;
        } else {
            result.push(unit);
            i += 1;
        }
    }
    String::from_utf16(&result).map_err(|e| format!("TypeError: {e}"))
}
