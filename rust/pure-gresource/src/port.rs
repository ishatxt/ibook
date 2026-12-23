//! The Rust port of `src/pure-gresource.js`.

#![forbid(unsafe_code)]

/// Port of `matchesFilter` (`src/pure-gresource.js:9`).
pub fn matches_filter(
    name: String,
    excludes: Vec<String>,
    ends_with: Vec<String>,
) -> Result<Option<bool>, String> {
    if excludes.iter().any(|x| x == &name) {
        return Ok(None);
    }
    Ok(ends_with.iter().any(|x| name.ends_with(x)).then_some(true))
}

/// Port of `formatFile` (`src/pure-gresource.js:20`).
pub fn format_file(path: String, compressed: bool) -> Result<String, String> {
    Ok(if compressed {
        format!("<file compressed=\"true\">{path}</file>")
    } else {
        format!("<file>{path}</file>")
    })
}

/// Port of `renderGResource` (`src/pure-gresource.js:29`).
pub fn render_g_resource(lines: Vec<String>) -> Result<String, String> {
    let entries = lines
        .iter()
        .map(|line| format!("    {line}"))
        .collect::<Vec<_>>()
        .join("\n");
    Ok(format!(
        "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<gresources>\n  <gresource prefix=\"/com/github/johnfactotum/Foliate\">\n{entries}\n  </gresource>\n</gresources>\n"
    ))
}
