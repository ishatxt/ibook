// Pure helper extracted from search.js for the Rust port.
// Matches g_markup_escape_text() for the five GMarkup entities.
const escapeMarkupText = text => text.replace(/[&<>'"]/g, x =>
    x === '&' ? '&amp;'
    : x === '<' ? '&lt;'
    : x === '>' ? '&gt;'
    : x === '"' ? '&quot;'
    : '&apos;')

/**
 * Format a search excerpt as Pango markup.
 * @param {{pre: string, match: string, post: string}} excerpt
 * @returns {string}
 */
export function formatExcerpt({ pre, match, post }) {
    const [a, b, c] = [pre, match, post].map(escapeMarkupText)
    return `${a}<b>${b}</b>${c}`
}
